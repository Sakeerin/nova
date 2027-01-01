//! `nova lsp`, driven over stdio (spec
//! `docs/superpowers/specs/2026-10-08-phase-3-2-lsp-core-design.md` §9.3).

mod lsp_client;

use lsp_client::{
    app_and_library, file_uri, fresh_dir, lock_and_cache, project, registry_app, same_uri, Client,
    APP_MAIN, MANIFEST,
};
use serde_json::{json, Value};

/// Thai and an emoji before the planted error, so a byte column and a
/// UTF-16 column differ (gate item 1).
const PLANTED_LINE: &str = "    let s = \"ก😀\"; let x: Int = \"s\"";

fn planted() -> String {
    format!("fn main() {{\n{PLANTED_LINE}\n}}\n")
}

/// The UTF-16 range of the planted `"s"`, on line 1.
fn planted_range() -> Value {
    let at = PLANTED_LINE.rfind("\"s\"").unwrap();
    let start = PLANTED_LINE[..at].encode_utf16().count();
    json!({
        "start": { "line": 1, "character": start },
        "end": { "line": 1, "character": start + 3 },
    })
}

fn open(client: &mut Client, uri: &str, text: &str) {
    client.notify(
        "textDocument/didOpen",
        json!({ "textDocument": { "uri": uri, "languageId": "nova", "version": 1, "text": text } }),
    );
}

/// Each published diagnostic's code; each with a code also carries its
/// page as `codeDescription.href`, and none without one (6.7b spec §3.5.8).
fn codes(params: &Value) -> Vec<String> {
    params["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| {
            let code = d["code"].as_str().unwrap_or("").to_string();
            match nova_diagnostics::code_url(&code) {
                Some(url) => assert_eq!(d["codeDescription"]["href"], url.as_str(), "{d}"),
                None => assert!(d.get("codeDescription").is_none(), "{d}"),
            }
            code
        })
        .collect()
}

fn nonempty(params: &Value) -> bool {
    !params["diagnostics"].as_array().unwrap().is_empty()
}

#[test]
fn a_planted_error_gets_its_diagnostic_with_an_exact_utf16_range() {
    let dir = fresh_dir("planted");
    let file = dir.join("main.nova");
    std::fs::write(&file, planted()).unwrap();
    let uri = file_uri(&file);
    let mut client = Client::start(&dir, false);
    open(&mut client, &uri, &planted());
    let params = client.diagnostics(&uri, nonempty);
    assert_eq!(codes(&params), ["E0010"]);
    assert_eq!(params["diagnostics"][0]["range"], planted_range());
    assert_eq!(params["version"], 1);
    // An open document's diagnostics come back under the client's own URI.
    assert_eq!(params["uri"], uri);
    assert_eq!(client.shutdown_and_exit().code(), Some(0));
}

/// The checker reads a file the parser refused: a method's second `self` is
/// the parser's error alone, not a parameter's name used twice as well.
#[test]
fn a_second_self_is_one_error() {
    let dir = fresh_dir("second-self");
    let file = dir.join("main.nova");
    let text = "record R { v: Int }\nimpl R { fn m(self, self, a: Int, a: Int) -> Int { a } }\n\
                trait T { fn n(self, x: Int, self) -> Int { x } }\nfn main() {}\n";
    std::fs::write(&file, text).unwrap();
    let uri = file_uri(&file);
    let mut client = Client::start(&dir, false);
    open(&mut client, &uri, text);
    let params = client.diagnostics(&uri, nonempty);
    let mut got: Vec<(u64, u64, &str)> = params["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| {
            let at = &d["range"]["start"];
            let place = (at["line"].as_u64(), at["character"].as_u64());
            (
                place.0.unwrap(),
                place.1.unwrap(),
                d["code"].as_str().unwrap(),
            )
        })
        .collect();
    got.sort_unstable();
    assert_eq!(
        got,
        [(1, 20, "P0001"), (1, 34, "E0403"), (2, 29, "P0001")],
        "{params}"
    );
}

#[test]
fn a_crlf_document_gets_exact_ranges() {
    let dir = fresh_dir("crlf");
    let file = dir.join("main.nova");
    let text = planted().replace('\n', "\r\n");
    std::fs::write(&file, &text).unwrap();
    let uri = file_uri(&file);
    let mut client = Client::start(&dir, false);
    open(&mut client, &uri, &text);
    let params = client.diagnostics(&uri, nonempty);
    assert_eq!(params["diagnostics"][0]["range"], planted_range());
}

#[test]
fn an_untitled_buffer_gets_diagnostics() {
    let dir = fresh_dir("untitled");
    let mut client = Client::start(&dir, false);
    open(&mut client, "untitled:Untitled-1", &planted());
    let params = client.diagnostics("untitled:Untitled-1", nonempty);
    assert_eq!(codes(&params), ["E0010"]);
}

#[test]
fn shutdown_then_exit_is_code_0_and_exit_alone_is_code_1() {
    let dir = fresh_dir("exit");
    assert_eq!(
        Client::start(&dir, false).shutdown_and_exit().code(),
        Some(0)
    );
    assert_eq!(
        Client::start(&dir, false).exit_without_shutdown().code(),
        Some(1)
    );
}

#[test]
fn an_unknown_request_gets_method_not_found() {
    let dir = fresh_dir("unknown");
    let mut client = Client::start(&dir, false);
    // Hover was this test's unknown request until 3.4a answered it; neither
    // 3.4a nor 3.4b answers document symbols.
    let response = client.request(
        "textDocument/documentSymbol",
        json!({ "textDocument": { "uri": file_uri(&dir.join("x.nova")) } }),
    );
    assert_eq!(response["error"]["code"], -32601);
}

// === Task 11: projects, ownership, watched files, stale results ===

fn change(client: &mut Client, uri: &str, version: i32, text: &str) {
    client.notify(
        "textDocument/didChange",
        json!({
            "textDocument": { "uri": uri, "version": version },
            "contentChanges": [{ "text": text }],
        }),
    );
}

const MAIN_IMPORTS_GEOMETRY: &str = "import geometry\nfn main() {}\n";
const GEOMETRY_BROKEN: &str = "pub fn area() -> Int { \"s\" }\n";
const GEOMETRY_FIXED: &str = "pub fn area() -> Int { 1 }\n";

#[test]
fn a_module_fixed_on_disk_clears_its_diagnostic() {
    let dir = project(
        "watched",
        &[
            ("main.nova", MAIN_IMPORTS_GEOMETRY),
            ("geometry.nova", GEOMETRY_BROKEN),
        ],
    );
    let main = dir.join("src").join("main.nova");
    let geometry = dir.join("src").join("geometry.nova");
    let mut client = Client::start(&dir, true);
    open(&mut client, &file_uri(&main), MAIN_IMPORTS_GEOMETRY);
    // The project's analysis owns geometry.nova, which is not open.
    let before = client.diagnostics(&file_uri(&geometry), nonempty);
    assert_eq!(codes(&before), ["E0010"]);
    // The server registered its watcher.
    client.wait_for(|m| m["method"] == "client/registerCapability");
    std::fs::write(&geometry, GEOMETRY_FIXED).unwrap();
    client.notify(
        "workspace/didChangeWatchedFiles",
        json!({ "changes": [{ "uri": file_uri(&geometry), "type": 2 }] }),
    );
    client.diagnostics(&file_uri(&geometry), |p| !nonempty(p));
}

#[test]
fn a_burst_of_edits_ends_with_the_last_edits_diagnostics() {
    let dir = fresh_dir("burst");
    let file = dir.join("main.nova");
    std::fs::write(&file, "fn main() {}\n").unwrap();
    let uri = file_uri(&file);
    let mut client = Client::start(&dir, false);
    open(&mut client, &uri, "fn main() {}\n");
    client.diagnostics(&uri, |p| p["version"] == 1);
    // Odd versions hold the planted error; the last, 20, does not.
    for version in 2..=20 {
        let text = if version % 2 == 1 {
            planted()
        } else {
            "fn main() {}\n".to_string()
        };
        change(&mut client, &uri, version, &text);
    }
    // Version 2's check starts at once and is stale before it ends, and
    // versions 3 to 19 collapse unchecked. So the next publish is version
    // 20's: a stale one would come first.
    let next = client.diagnostics(&uri, |_| true);
    assert_eq!(next["version"], 20, "{next}");
    assert!(!nonempty(&next), "{next}");
}

#[test]
fn closing_an_unsaved_buffer_rechecks_from_disk() {
    let dir = project(
        "close",
        &[
            ("main.nova", MAIN_IMPORTS_GEOMETRY),
            ("geometry.nova", GEOMETRY_BROKEN),
        ],
    );
    let main = dir.join("src").join("main.nova");
    let geometry = dir.join("src").join("geometry.nova");
    let geometry_uri = file_uri(&geometry);
    let mut client = Client::start(&dir, false);
    open(&mut client, &file_uri(&main), MAIN_IMPORTS_GEOMETRY);
    // An unsaved buffer that fixes what the disk still has wrong.
    open(&mut client, &geometry_uri, GEOMETRY_FIXED);
    client.diagnostics(&geometry_uri, |p| p["version"] == 1 && !nonempty(p));
    client.clear_unread();
    client.notify(
        "textDocument/didClose",
        json!({ "textDocument": { "uri": geometry_uri } }),
    );
    // main.nova is still open, so the project is re-checked, reading
    // geometry.nova from disk. What the editor ends with is the last
    // publish for geometry.nova under any spelling of its URI.
    let sentinel = sentinel(&mut client, "close");
    let after = client
        .last_diagnostics_before(&geometry_uri, &sentinel)
        .expect("a publish for geometry.nova");
    assert_eq!(codes(&after), ["E0010"], "{after}");
}

#[test]
fn closing_the_last_file_clears_the_project() {
    let dir = project(
        "last",
        &[
            ("main.nova", MAIN_IMPORTS_GEOMETRY),
            ("geometry.nova", GEOMETRY_BROKEN),
        ],
    );
    let main_uri = file_uri(&dir.join("src").join("main.nova"));
    let geometry_uri = file_uri(&dir.join("src").join("geometry.nova"));
    let mut client = Client::start(&dir, false);
    open(&mut client, &main_uri, MAIN_IMPORTS_GEOMETRY);
    client.diagnostics(&geometry_uri, nonempty);
    client.clear_unread();
    client.notify(
        "textDocument/didClose",
        json!({ "textDocument": { "uri": main_uri } }),
    );
    client.diagnostics(&geometry_uri, |p| !nonempty(p));
}

#[test]
fn an_unreached_project_file_is_checked_as_a_module() {
    // A guard more than a new behaviour: Task 10 already checked a file
    // with no `main` as a module. Here the file is in a project whose entry
    // does not import it, which is the ownership rule's case (spec §6.2).
    let dir = project(
        "unreached",
        &[
            ("main.nova", "fn main() {}\n"),
            ("extra.nova", "fn helper() -> Int { 1 }\n"),
        ],
    );
    let extra = dir.join("src").join("extra.nova");
    let mut client = Client::start(&dir, false);
    open(
        &mut client,
        &file_uri(&dir.join("src").join("main.nova")),
        "fn main() {}\n",
    );
    open(&mut client, &file_uri(&extra), "fn helper() -> Int { 1 }\n");
    let params = client.diagnostics(&file_uri(&extra), |p| p["version"] == 1);
    assert!(!nonempty(&params), "no E0601 for a module: {params}");
}

#[test]
fn a_secondary_label_becomes_related_information() {
    let dir = fresh_dir("related");
    let file = dir.join("main.nova");
    let text = "fn a() {}\nfn a() {}\nfn main() {}\n";
    std::fs::write(&file, text).unwrap();
    let uri = file_uri(&file);
    let mut client = Client::start(&dir, false);
    open(&mut client, &uri, text);
    let params = client.diagnostics(&uri, nonempty);
    let d = &params["diagnostics"][0];
    assert_eq!(d["code"], "E0002", "{params}");
    let related = &d["relatedInformation"][0];
    assert_eq!(related["message"], "first defined here");
    assert_eq!(
        related["location"]["range"]["start"],
        json!({ "line": 0, "character": 3 })
    );
}

/// A two-file program's E0106 is published tagged `DEPRECATED`, and hover
/// on the use shows the declaration, then the note (6.3).
#[test]
fn an_e0106_is_tagged_and_its_hover_shows_the_note() {
    let dir = std::env::temp_dir().join("nova-deprecated-test-lsp");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let text = "import old::{old_add}\n\nfn main() {\n    println(\"${old_add(1, 2)}\")\n}\n";
    std::fs::write(dir.join("main.nova"), text).unwrap();
    std::fs::write(
        dir.join("old.nova"),
        "/// Adds.\n@deprecated(\"use `add` instead\")\npub fn old_add(a: Int, b: Int) -> Int { a + b }\n",
    )
    .unwrap();
    let uri = file_uri(&dir.join("main.nova"));
    let mut client = Client::start(&dir, false);
    open(&mut client, &uri, text);
    let params = client.diagnostics(&uri, nonempty);
    assert_eq!(codes(&params), ["E0106"], "{params}");
    let d = &params["diagnostics"][0];
    assert_eq!(d["tags"], json!([2]), "{params}");
    assert_eq!(d["severity"], 2, "{params}");
    let at = text.find("old_add(1").unwrap();
    let line = text[..at].matches('\n').count();
    let character = at - text[..at].rfind('\n').map_or(0, |i| i + 1);
    let hover = client.request(
        "textDocument/hover",
        json!({ "textDocument": { "uri": uri }, "position": { "line": line, "character": character } }),
    );
    assert_eq!(
        hover["result"]["contents"]["value"],
        "```nova\npub fn old_add(a: Int, b: Int) -> Int\n```\n\n**Deprecated:** use `add` instead\n\nAdds.",
        "{hover}"
    );
}

#[test]
fn a_diagnostic_with_no_place_goes_on_the_entrys_first_line() {
    // MIR's E0601 has no label (spec §6.3's fallback). A project's entry is a
    // program, so a `src/main.nova` with no `main` gets it.
    let dir = project("no-main", &[("main.nova", "fn helper() {}\n")]);
    let uri = file_uri(&dir.join("src").join("main.nova"));
    let mut client = Client::start(&dir, false);
    open(&mut client, &uri, "fn helper() {}\n");
    let params = client.diagnostics(&uri, nonempty);
    assert_eq!(codes(&params), ["E0601"], "{params}");
    assert_eq!(
        params["diagnostics"][0]["range"],
        json!({ "start": { "line": 0, "character": 0 }, "end": { "line": 0, "character": 0 } })
    );
}

// === Task 12: completion ===

/// The labels of a completion response.
fn labels(response: &Value) -> Vec<String> {
    response["result"]
        .as_array()
        .unwrap_or_else(|| panic!("no items: {response}"))
        .iter()
        .map(|i| i["label"].as_str().unwrap().to_string())
        .collect()
}

/// The LSP position just after the first `marker` in `text`.
fn after(text: &str, marker: &str) -> Value {
    let at = text.find(marker).unwrap() + marker.len();
    let line = text[..at].matches('\n').count();
    let line_start = text[..at].rfind('\n').map_or(0, |i| i + 1);
    json!({ "line": line, "character": text[line_start..at].encode_utf16().count() })
}

fn complete(client: &mut Client, uri: &str, position: Value) -> Value {
    client.request(
        "textDocument/completion",
        json!({ "textDocument": { "uri": uri }, "position": position }),
    )
}

/// Start a server on a loose file holding `text`, opened.
fn loose(name: &str, text: &str) -> (Client, String) {
    let dir = fresh_dir(name);
    let file = dir.join("main.nova");
    std::fs::write(&file, text).unwrap();
    let uri = file_uri(&file);
    let mut client = Client::start(&dir, false);
    open(&mut client, &uri, text);
    (client, uri)
}

/// A file nested past the parser's limit gets one diagnostic, P0002, from
/// the server's analysis, which runs on the pipeline's stack (spec
/// `docs/superpowers/specs/2026-10-30-phase-5-1-the-lexer-the-parser-and-the-ast-design.md`
/// §6.2); and the server goes on.
#[test]
fn a_file_nested_too_deeply_gets_one_p0002() {
    let text = format!(
        "fn main() {{\n    let x = {}1{}\n}}\n",
        "(".repeat(300),
        ")".repeat(300)
    );
    let (mut client, uri) = loose("too-deep", &text);
    let diagnostics = client.diagnostics(&uri, nonempty);
    assert_eq!(codes(&diagnostics), ["P0002"], "{diagnostics}");
    // A fix clears it.
    change(&mut client, &uri, 2, "fn main() {}\n");
    client.diagnostics(&uri, |p| !nonempty(p));
}

const BROKEN_WITH_DOTS: &str = "record Point { x: Int, y: Int }\n\
fn broken( {\n}\n\
fn main() {\n    let p = Point { x: 1, y: 2 }\n    let v: Vec<Int> = Vec::new()\n    p.\n    let n = 1\n    v.\n}\n";

#[test]
fn completion_works_in_a_file_with_a_syntax_error() {
    let (mut client, uri) = loose("complete", BROKEN_WITH_DOTS);
    let diagnostics = client.diagnostics(&uri, nonempty);
    assert!(
        codes(&diagnostics).contains(&"P0001".to_string()),
        "{diagnostics}"
    );
    // A record field, after `p.` (gate item 3)...
    let fields = complete(&mut client, &uri, after(BROKEN_WITH_DOTS, "    p."));
    let names = labels(&fields);
    assert!(
        names.contains(&"x".to_string()) && names.contains(&"y".to_string()),
        "{names:?}"
    );
    let x = fields["result"]
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["label"] == "x")
        .unwrap();
    assert_eq!(x["detail"], "Int");
    // ...and a std method, after `v.`, with its declaration as its detail.
    let methods = complete(&mut client, &uri, after(BROKEN_WITH_DOTS, "    v."));
    let names = labels(&methods);
    assert!(names.contains(&"push".to_string()), "{names:?}");
    assert!(
        !names.contains(&"data".to_string()),
        "std's private field: {names:?}"
    );
    let push = methods["result"]
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["label"] == "push")
        .unwrap();
    assert_eq!(push["detail"], "fn push(mut self, x: T)");
}

/// A path being typed, `Shape::`, is a P0001 (6.7c0 spec §3.7), and the tree
/// keeps the path before it, so its completions are there all the same.
#[test]
fn completion_after_a_path_with_no_name_yet_offers_the_variants() {
    let text = "type Shape = | Circle(Int) | Empty\n\nfn main() {\n    let s = Shape::\n}\n";
    let (mut client, uri) = loose("path-typed", text);
    let names = labels(&complete(&mut client, &uri, after(text, "Shape::")));
    for want in ["Circle", "Empty"] {
        assert!(names.contains(&want.to_string()), "{want}: {names:?}");
    }
    let diagnostics = client.diagnostics(&uri, nonempty);
    let codes = codes(&diagnostics);
    assert_eq!(
        codes.iter().filter(|c| *c == "P0001").count(),
        1,
        "{diagnostics}"
    );
}

#[test]
fn completion_after_a_dot_followed_by_a_name_on_the_next_line() {
    let text = "fn main() {\n    let s = \"a\"\n    s.\n    println(\"x\")\n}\n";
    let (mut client, uri) = loose("next-line", text);
    let names = labels(&complete(&mut client, &uri, after(text, "    s.")));
    assert!(names.contains(&"len".to_string()), "{names:?}");
}

#[test]
fn completion_offers_locals_names_types_and_keywords() {
    let text = "fn helper() {}\nfn main() {\n    let count = 1\n    \n}\n";
    let (mut client, uri) = loose("names", text);
    let names = labels(&complete(
        &mut client,
        &uri,
        after(text, "let count = 1\n    "),
    ));
    for want in [
        "count", "helper", "main", "println", "Vec", "Int", "let", "match",
    ] {
        assert!(
            names.contains(&want.to_string()),
            "{want} missing from {names:?}"
        );
    }
}

#[test]
fn no_completion_inside_a_string_or_a_comment() {
    let text = "fn main() {\n    let s = \"in a string\" // in a comment\n}\n";
    let (mut client, uri) = loose("literal", text);
    assert!(labels(&complete(&mut client, &uri, after(text, "in a"))).is_empty());
    assert!(labels(&complete(&mut client, &uri, after(text, "// in"))).is_empty());
}

#[test]
fn completion_in_a_file_main_does_not_import_yet() {
    // Review Focus 3: a new module, before `main.nova` imports it.
    let extra = "fn helper() {\n    let s = \"a\"\n    s.\n}\n";
    let dir = project(
        "not-yet",
        &[("main.nova", "fn main() {}\n"), ("extra.nova", extra)],
    );
    let uri = file_uri(&dir.join("src").join("extra.nova"));
    let mut client = Client::start(&dir, false);
    open(&mut client, &uri, extra);
    let names = labels(&complete(&mut client, &uri, after(extra, "    s.")));
    assert!(names.contains(&"len".to_string()), "{names:?}");
}

// === Task 13: formatting ===

/// Format the open document `uri`, and return the response.
fn format(client: &mut Client, uri: &str) -> Value {
    client.request(
        "textDocument/formatting",
        json!({ "textDocument": { "uri": uri }, "options": { "tabSize": 4, "insertSpaces": true } }),
    )
}

/// A loose file holding `text`, opened, in a directory whose `.editorconfig`
/// says `root = true`, so none above it can change line endings.
fn formattable(name: &str, text: &str) -> (Client, String) {
    let dir = fresh_dir(name);
    std::fs::write(dir.join(".editorconfig"), "root = true\n").unwrap();
    let file = dir.join("main.nova");
    std::fs::write(&file, text).unwrap();
    let uri = file_uri(&file);
    let mut client = Client::start(&dir, false);
    open(&mut client, &uri, text);
    (client, uri)
}

#[test]
fn the_document_is_formatted() {
    let text = "fn main() {\nprintln(\"hi\")\n}\n";
    let (mut client, uri) = formattable("format", text);
    let response = format(&mut client, &uri);
    let edits = response["result"]
        .as_array()
        .unwrap_or_else(|| panic!("{response}"));
    assert_eq!(edits.len(), 1, "{response}");
    assert_eq!(edits[0]["newText"], "fn main() { println(\"hi\") }\n");
    assert_eq!(
        edits[0]["range"],
        json!({ "start": { "line": 0, "character": 0 }, "end": { "line": 3, "character": 0 } })
    );
}

#[test]
fn a_formatted_or_broken_buffer_gets_no_edit() {
    let (mut client, uri) = formattable("format-none", "fn main() { println(\"hi\") }\n");
    assert_eq!(format(&mut client, &uri)["result"], json!([]));
    let (mut client, uri) = formattable("format-broken", "fn main( {\n");
    assert_eq!(format(&mut client, &uri)["result"], json!([]));
}

// === Task 14: the latency budget (spec §6.8, §9.5) ===

use std::time::Instant;

/// The largest example, which the budget is measured on.
fn json_api() -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("examples")
        .join("05-json-api")
        .join("src")
        .join("main.nova")
}

/// Each request's times in milliseconds, sorted.
struct Figures {
    edits: Vec<u128>,
    completions: Vec<u128>,
    hovers: Vec<u128>,
    definitions: Vec<u128>,
    references: Vec<u128>,
    renames: Vec<u128>,
    code_actions: Vec<u128>,
    tokens: Vec<u128>,
}

/// `n` requests of `method`, each timed to its response, sorted.
fn timed(client: &mut Client, n: usize, method: &str, params: Value) -> Vec<u128> {
    let mut ms: Vec<u128> = (0..n)
        .map(|_| {
            let started = Instant::now();
            let response = client.request(method, params.clone());
            assert!(
                response["error"].is_null() && !response["result"].is_null(),
                "{method}: {response}"
            );
            started.elapsed().as_millis()
        })
        .collect();
    ms.sort_unstable();
    ms
}

/// Time `n` edits, each sent when no check is running, and `n` of each
/// request, on `05-json-api` (ADR 0029; 3.4a spec §8.6).
fn measure(n: usize) -> Figures {
    let path = json_api();
    let text = std::fs::read_to_string(&path).unwrap();
    let uri = file_uri(&path);
    let home = fresh_dir("latency-home");
    let mut client = Client::start_with_env(path.parent().unwrap(), false, &[("NOVA_HOME", &home)]);
    open(&mut client, &uri, &text);
    client.diagnostics(&uri, |p| p["version"] == 1);
    let mut edits = Vec::new();
    for k in 0..n {
        let version = 2 + k as i32;
        let edited = format!("{text}// edit {k}\n");
        let started = Instant::now();
        change(&mut client, &uri, version, &edited);
        client.diagnostics(&uri, |p| p["version"] == version);
        edits.push(started.elapsed().as_millis());
    }
    // `self.users.` holds a `Map`: completion after it lists std's members.
    let position = after(&text, "        self.users.");
    let mut completions = Vec::new();
    for _ in 0..n {
        let started = Instant::now();
        let response = complete(&mut client, &uri, position.clone());
        completions.push(started.elapsed().as_millis());
        assert!(
            labels(&response).contains(&"insert".to_string()),
            "{response}"
        );
    }
    edits.sort_unstable();
    completions.sort_unstable();
    // `user_json(u)` in `users_json`: a function main.nova declares. The
    // edits above only appended, so its position is unchanged.
    let call = after(&text, "parts[n] = ");
    let at = json!({ "textDocument": { "uri": uri }, "position": call });
    let hovers = timed(&mut client, n, "textDocument/hover", at.clone());
    let definitions = timed(&mut client, n, "textDocument/definition", at.clone());
    let mut with_context = at.clone();
    with_context["context"] = json!({ "includeDeclaration": true });
    let references = timed(&mut client, n, "textDocument/references", with_context);
    let mut renaming = at;
    renaming["newName"] = json!("user_to_json");
    let renames = timed(&mut client, n, "textDocument/rename", renaming);
    // 3.4b spec §9.8: code actions at a place without a diagnostic, and
    // the whole document's tokens.
    let acting = json!({
        "textDocument": { "uri": uri },
        "range": { "start": call, "end": call },
        "context": { "diagnostics": [] },
    });
    let code_actions = timed(&mut client, n, "textDocument/codeAction", acting);
    let tokens = timed(
        &mut client,
        n,
        "textDocument/semanticTokens/full",
        json!({ "textDocument": { "uri": uri } }),
    );
    Figures {
        edits,
        completions,
        hovers,
        definitions,
        references,
        renames,
        code_actions,
        tokens,
    }
}

fn summary(name: &str, ms: &[u128]) -> String {
    format!(
        "{name}: median {} ms, max {} ms, of {}",
        ms[ms.len() / 2],
        ms[ms.len() - 1],
        ms.len()
    )
}

#[test]
fn requests_stay_within_the_ci_bound() {
    // Gate item 8, 3.4a's and 3.4b's: 2 s each with the debug binary, 4 s
    // for a rename, which analyses twice.
    let f = measure(3);
    let within = |ms: &[u128], bound: u128| ms.iter().all(|&m| m <= bound);
    assert!(
        within(&f.edits, 2000)
            && within(&f.completions, 2000)
            && within(&f.hovers, 2000)
            && within(&f.definitions, 2000)
            && within(&f.references, 2000)
            && within(&f.renames, 4000)
            && within(&f.code_actions, 2000)
            && within(&f.tokens, 2000),
        "{}; {}; {}; {}; {}; {}; {}; {}",
        summary("edits", &f.edits),
        summary("completions", &f.completions),
        summary("hovers", &f.hovers),
        summary("definitions", &f.definitions),
        summary("references", &f.references),
        summary("renames", &f.renames),
        summary("code actions", &f.code_actions),
        summary("tokens", &f.tokens)
    );
}

#[test]
#[ignore = "the development host's figure (spec §9.5): cargo test --release -p nova-cli --test lsp -- --ignored --nocapture latency"]
fn latency_on_05_json_api() {
    let f = measure(20);
    // In a release build, the budgets: 200 ms, and 400 ms for a rename.
    // CI's advisory `--ignored` step runs this in a debug build, where only
    // the CI bounds apply.
    let (bound, rename_bound) = if cfg!(debug_assertions) {
        (2000, 4000)
    } else {
        (200, 400)
    };
    let binary = assert_cmd::cargo::cargo_bin("nova");
    let meta = std::fs::metadata(&binary).unwrap();
    println!("{}", summary("edit to diagnostics", &f.edits));
    println!("{}", summary("completion", &f.completions));
    println!("{}", summary("hover", &f.hovers));
    println!("{}", summary("definition", &f.definitions));
    println!("{}", summary("references", &f.references));
    println!("{}", summary("rename", &f.renames));
    println!("{}", summary("code actions", &f.code_actions));
    println!("{}", summary("semantic tokens", &f.tokens));
    println!(
        "binary {} ({} bytes, modified {:?})",
        binary.display(),
        meta.len(),
        meta.modified().ok()
    );
    let within = |ms: &[u128], b: u128| ms.iter().all(|&m| m <= b);
    assert!(
        [
            &f.edits,
            &f.completions,
            &f.hovers,
            &f.definitions,
            &f.references,
            &f.code_actions,
            &f.tokens
        ]
        .iter()
        .all(|ms| within(ms, bound))
            && within(&f.renames, rename_bound),
        "the budget is {bound} ms, {rename_bound} ms for a rename, for the median and the maximum"
    );
}

// === The final review's fixes ===

/// Open a loose file in a directory of its own, and return its URI. Its
/// publish comes after every publish of a job submitted before it.
fn sentinel(client: &mut Client, name: &str) -> String {
    let dir = fresh_dir(&format!("{name}-sentinel"));
    let file = dir.join("main.nova");
    std::fs::write(&file, "fn main() {}\n").unwrap();
    let uri = file_uri(&file);
    open(client, &uri, "fn main() {}\n");
    uri
}

#[test]
fn opening_a_reached_module_keeps_its_diagnostics() {
    // geometry.nova is published under the server's spelling of its URI
    // until it is opened, then under the client's. On Windows the two differ
    // (`C:` and `c%3A`) while naming one file, so the old one's clear must
    // not come after the new diagnostics.
    let dir = project(
        "open-reached",
        &[
            ("main.nova", MAIN_IMPORTS_GEOMETRY),
            ("geometry.nova", GEOMETRY_BROKEN),
        ],
    );
    let geometry_uri = file_uri(&dir.join("src").join("geometry.nova"));
    let mut client = Client::start(&dir, false);
    open(
        &mut client,
        &file_uri(&dir.join("src").join("main.nova")),
        MAIN_IMPORTS_GEOMETRY,
    );
    client.diagnostics(&geometry_uri, nonempty);
    client.clear_unread();
    open(&mut client, &geometry_uri, GEOMETRY_BROKEN);
    let sentinel = sentinel(&mut client, "open-reached");
    let last = client
        .last_diagnostics_before(&geometry_uri, &sentinel)
        .expect("a publish for geometry.nova");
    assert_eq!(codes(&last), ["E0010"], "{last}");
}

#[test]
fn a_nested_project_owns_its_own_files() {
    // `outer/nova.toml` and `outer/sub/nova.toml`: a file of `sub` belongs
    // to `sub` alone, so `outer`'s analysis never publishes for it.
    let outer = project("nested", &[("main.nova", "fn main() {}\n")]);
    let sub = outer.join("sub");
    std::fs::create_dir_all(sub.join("src")).unwrap();
    std::fs::write(sub.join("nova.toml"), MANIFEST).unwrap();
    let sub_main = sub.join("src").join("main.nova");
    // No `fn main`: as its project's entry, it gets MIR's E0601.
    std::fs::write(&sub_main, "fn helper() {}\n").unwrap();
    let sub_uri = file_uri(&sub_main);
    let mut client = Client::start(&outer, false);
    open(&mut client, &sub_uri, "fn helper() {}\n");
    client.diagnostics(&sub_uri, nonempty);
    client.clear_unread();
    open(
        &mut client,
        &file_uri(&outer.join("src").join("main.nova")),
        "fn main() {}\n",
    );
    let sentinel = sentinel(&mut client, "nested");
    // Opening the outer project's file need not publish for sub's at all;
    // whatever is published for it must be sub's own E0601.
    if let Some(last) = client.last_diagnostics_before(&sub_uri, &sentinel) {
        assert_eq!(codes(&last), ["E0601"], "outer overwrote sub: {last}");
    }
}

#[test]
fn a_loose_file_is_rechecked_when_a_sibling_it_imports_changes() {
    // No `nova.toml`, as in examples/: main.nova imports geometry.nova from
    // beside it, and each is its own loose project.
    let dir = fresh_dir("loose-siblings");
    let main = dir.join("main.nova");
    let geometry = dir.join("geometry.nova");
    let main_text = "import geometry::{area}\nfn main() {\n    let x: Int = area()\n}\n";
    std::fs::write(&main, main_text).unwrap();
    std::fs::write(&geometry, GEOMETRY_FIXED).unwrap();
    let main_uri = file_uri(&main);
    let geometry_uri = file_uri(&geometry);
    let mut client = Client::start(&dir, false);
    open(&mut client, &main_uri, main_text);
    client.diagnostics(&main_uri, |p| p["version"] == 1 && !nonempty(p));
    open(&mut client, &geometry_uri, GEOMETRY_FIXED);
    // `area` now returns a String, which main.nova's `let x: Int` rejects.
    change(
        &mut client,
        &geometry_uri,
        2,
        "pub fn area() -> String { \"s\" }\n",
    );
    let after = client.diagnostics(&main_uri, nonempty);
    assert_eq!(codes(&after), ["E0010"], "{after}");
}

// === Phase 3.3a: packages (spec
// docs/superpowers/specs/2026-10-08-phase-3-3a-local-packages-design.md §6, §7.4) ===

#[test]
fn the_apps_analysis_publishes_nothing_for_its_dependency() {
    let (app, _geom) = app_and_library("dependency-owner", GEOMETRY_BROKEN);
    let main_uri = file_uri(&app.join("src").join("main.nova"));
    let mut client = Client::start(&app, false);
    open(&mut client, &main_uri, APP_MAIN);
    client.diagnostics(&main_uri, |_| true);
    // The first publish for one of geom's files, under any spelling (the
    // app reads them as `app/../geom/...`), or for the sentinel, whose
    // publish comes after everything the app's check sent.
    let sentinel = sentinel(&mut client, "dependency-owner");
    let first = client.wait_for(|m| {
        m["method"] == "textDocument/publishDiagnostics"
            && m["params"]["uri"].as_str().is_some_and(|u| {
                same_uri(u, &sentinel)
                    || u.ends_with("/geom/src/lib.nova")
                    || u.ends_with("/geom/nova.toml")
            })
    });
    let uri = first["params"]["uri"].as_str().unwrap();
    assert!(
        same_uri(uri, &sentinel),
        "the app published for its dependency: {first}"
    );
}

#[test]
fn a_tests_file_gets_its_diagnostics() {
    // A guard: the server already checked an unreached file on its own, and
    // the driver finds a tests/ file's package (Task 4).
    let dir = project("tests-file", &[("lib.nova", GEOMETRY_FIXED)]);
    let text = "import demo\n\n@test\nfn area_is_text() {\n    let s: String = area()\n}\n";
    std::fs::create_dir_all(dir.join("tests")).unwrap();
    let file = dir.join("tests").join("api.nova");
    std::fs::write(&file, text).unwrap();
    let uri = file_uri(&file);
    let mut client = Client::start(&dir, false);
    open(&mut client, &uri, text);
    let params = client.diagnostics(&uri, nonempty);
    assert_eq!(codes(&params), ["E0010"], "{params}");
}

#[test]
fn a_library_without_a_program_is_checked_as_a_module() {
    // A guard: a library gets its own errors, and no E0601.
    let dir = project("library-only", &[("lib.nova", GEOMETRY_BROKEN)]);
    let uri = file_uri(&dir.join("src").join("lib.nova"));
    let mut client = Client::start(&dir, false);
    open(&mut client, &uri, GEOMETRY_BROKEN);
    let params = client.diagnostics(&uri, nonempty);
    assert_eq!(codes(&params), ["E0010"], "{params}");
}

#[test]
fn a_dependency_error_shows_on_the_apps_manifest_entry() {
    let (app, _geom) = app_and_library("dependency-error", GEOMETRY_BROKEN);
    let mut client = Client::start(&app, false);
    open(
        &mut client,
        &file_uri(&app.join("src").join("main.nova")),
        APP_MAIN,
    );
    let params = client.diagnostics(&file_uri(&app.join("nova.toml")), nonempty);
    assert_eq!(codes(&params), ["E0010"], "{params}");
    let d = &params["diagnostics"][0];
    assert_eq!(d["range"]["start"]["line"], 6, "the `geom` entry: {params}");
    let message = d["message"].as_str().unwrap();
    assert!(
        message.contains("(in geom: ") && message.contains("lib.nova:1:"),
        "{message}"
    );
}

#[test]
fn editing_a_dependency_rechecks_its_dependent() {
    let (app, geom) = app_and_library("dependency-edit", GEOMETRY_FIXED);
    let toml = file_uri(&app.join("nova.toml"));
    let lib = file_uri(&geom.join("src").join("lib.nova"));
    let mut client = Client::start(&app, false);
    open(
        &mut client,
        &file_uri(&app.join("src").join("main.nova")),
        APP_MAIN,
    );
    client.diagnostics(&toml, |p| !nonempty(p));
    open(&mut client, &lib, GEOMETRY_FIXED);
    client.diagnostics(&lib, |p| !nonempty(p));
    // geom's buffer, never saved: the app reads it through the overlay.
    change(&mut client, &lib, 2, GEOMETRY_BROKEN);
    let params = client.diagnostics(&toml, nonempty);
    assert_eq!(codes(&params), ["E0010"], "{params}");
}

#[test]
fn a_manifest_error_is_published_under_its_nova_toml() {
    let dir = project("manifest-error", &[("main.nova", "fn main() {}\n")]);
    std::fs::write(dir.join("nova.toml"), MANIFEST.replace("2026", "2021")).unwrap();
    let mut client = Client::start(&dir, false);
    open(
        &mut client,
        &file_uri(&dir.join("src").join("main.nova")),
        "fn main() {}\n",
    );
    let params = client.diagnostics(&file_uri(&dir.join("nova.toml")), nonempty);
    assert_eq!(codes(&params), ["M0003"], "{params}");
    assert_eq!(
        params["diagnostics"][0]["range"]["start"]["line"], 3,
        "{params}"
    );
}

#[test]
fn a_dependencys_manifest_is_published_by_its_own_project_only() {
    let (app, geom) = app_and_library("dependency-manifest", GEOMETRY_FIXED);
    let warned = format!(
        "{}\n[features]\ndefault = []\n",
        MANIFEST.replace("demo", "geom")
    );
    std::fs::write(geom.join("nova.toml"), warned).unwrap();
    let geom_toml = file_uri(&geom.join("nova.toml"));
    let mut client = Client::start(&app, false);
    open(
        &mut client,
        &file_uri(&app.join("src").join("main.nova")),
        APP_MAIN,
    );
    // geom's manifest under any spelling (Task 10's ruling), or the
    // sentinel's publish, which comes after everything the app's check sent.
    let sentinel = sentinel(&mut client, "dependency-manifest");
    let first = client.wait_for(|m| {
        m["method"] == "textDocument/publishDiagnostics"
            && m["params"]["uri"]
                .as_str()
                .is_some_and(|u| same_uri(u, &sentinel) || u.ends_with("/geom/nova.toml"))
    });
    let uri = first["params"]["uri"].as_str().unwrap();
    assert!(
        same_uri(uri, &sentinel),
        "the app published geom's nova.toml: {first}"
    );
    client.clear_unread();
    open(
        &mut client,
        &file_uri(&geom.join("src").join("lib.nova")),
        GEOMETRY_FIXED,
    );
    let params = client.diagnostics(&geom_toml, nonempty);
    assert_eq!(codes(&params), ["M0006"], "{params}");
}

#[test]
fn an_unreached_file_does_not_repeat_the_manifests_diagnostics() {
    // Final review, Important 2: the project's own analysis publishes the
    // graph's problems under nova.toml; a file nothing imports yet must not
    // get them again on its first line.
    let dir = project(
        "unreached-manifest",
        &[
            ("main.nova", "fn main() {}\n"),
            ("shapes.nova", "pub fn area() -> Int { 1 }\n"),
        ],
    );
    std::fs::write(
        dir.join("nova.toml"),
        format!("{MANIFEST}\n[features]\ndefault = []\n"),
    )
    .unwrap();
    let mut client = Client::start(&dir, false);
    open(
        &mut client,
        &file_uri(&dir.join("src").join("main.nova")),
        "fn main() {}\n",
    );
    let toml = client.diagnostics(&file_uri(&dir.join("nova.toml")), nonempty);
    assert_eq!(codes(&toml), ["M0006"], "{toml}");
    let shapes = file_uri(&dir.join("src").join("shapes.nova"));
    open(&mut client, &shapes, "pub fn area() -> Int { 1 }\n");
    let params = client.diagnostics(&shapes, |p| p["version"] == 1);
    assert!(
        !nonempty(&params),
        "the manifest's warning repeated on an unreached file: {params}"
    );
}
// === Phase 3.3b: registry packages (spec
// docs/superpowers/specs/2026-10-09-phase-3-3b-index-and-publishing-design.md
// §5.5, §10.6) ===

#[test]
fn an_entry_not_downloaded_is_m0005_on_its_manifest_entry() {
    // A guard: Task 4's graph, through the server.
    let (app, home) = registry_app("registry-unfetched", "0.1");
    let mut client = Client::start_with_env(&app, false, &[("NOVA_HOME", &home)]);
    open(
        &mut client,
        &file_uri(&app.join("src").join("main.nova")),
        APP_MAIN,
    );
    let params = client.diagnostics(&file_uri(&app.join("nova.toml")), nonempty);
    assert_eq!(codes(&params), ["M0005"], "{params}");
    let message = params["diagnostics"][0]["message"].as_str().unwrap();
    assert!(message.contains("run `nova fetch`"), "{message}");
}

#[test]
fn a_locked_version_that_no_longer_fits_is_m0005() {
    // A guard, as above.
    let (app, home) = registry_app("registry-no-fit", "0.2");
    lock_and_cache(&app, &home, GEOMETRY_FIXED);
    let mut client = Client::start_with_env(&app, false, &[("NOVA_HOME", &home)]);
    open(
        &mut client,
        &file_uri(&app.join("src").join("main.nova")),
        APP_MAIN,
    );
    let params = client.diagnostics(&file_uri(&app.join("nova.toml")), nonempty);
    assert_eq!(codes(&params), ["M0005"], "{params}");
    let message = params["diagnostics"][0]["message"].as_str().unwrap();
    assert!(
        message.contains("is locked at 0.1.0, which does not meet `^0.2`"),
        "{message}"
    );
}

#[test]
fn a_changed_lock_rechecks_the_project() {
    let (app, home) = registry_app("registry-relock", "0.1");
    let toml = file_uri(&app.join("nova.toml"));
    let mut client = Client::start_with_env(&app, true, &[("NOVA_HOME", &home)]);
    open(
        &mut client,
        &file_uri(&app.join("src").join("main.nova")),
        APP_MAIN,
    );
    client.diagnostics(&toml, nonempty);
    let registration = client.wait_for(|m| m["method"] == "client/registerCapability");
    let globs: Vec<String> = registration["params"]["registrations"][0]["registerOptions"]
        ["watchers"]
        .as_array()
        .unwrap()
        .iter()
        .map(|w| w["globPattern"].as_str().unwrap().to_string())
        .collect();
    assert!(globs.iter().any(|g| g == "**/nova.lock"), "{globs:?}");
    // What `nova fetch` leaves: the package unpacked, then the lock.
    lock_and_cache(&app, &home, GEOMETRY_FIXED);
    client.notify(
        "workspace/didChangeWatchedFiles",
        json!({ "changes": [{ "uri": file_uri(&app.join("nova.lock")), "type": 1 }] }),
    );
    client.diagnostics(&toml, |p| !nonempty(p));
}

#[test]
fn a_file_in_the_cache_gets_nothing_published() {
    let (app, home) = registry_app("registry-cached-file", "0.1");
    let geom = lock_and_cache(&app, &home, GEOMETRY_BROKEN);
    let mut client = Client::start_with_env(&app, false, &[("NOVA_HOME", &home)]);
    client.clear_unread();
    let lib = file_uri(&geom.join("src").join("lib.nova"));
    open(&mut client, &lib, GEOMETRY_BROKEN);
    let sentinel = sentinel(&mut client, "registry-cached-file");
    assert_eq!(client.last_diagnostics_before(&lib, &sentinel), None);
}

#[test]
fn a_dependencys_warning_is_not_shown() {
    // A guard: Task 5's dropping, through the server.
    let (app, home) = registry_app("registry-warning", "0.1");
    lock_and_cache(
        &app,
        &home,
        "pub fn area() -> Int {\n    match 1 { _ => 1, 0 => 2 }\n}\n",
    );
    let mut client = Client::start_with_env(&app, false, &[("NOVA_HOME", &home)]);
    let main = file_uri(&app.join("src").join("main.nova"));
    open(&mut client, &main, APP_MAIN);
    let params = client.diagnostics(&main, |_| true);
    assert!(!nonempty(&params), "{params}");
    let params = client.diagnostics(&file_uri(&app.join("nova.toml")), |_| true);
    assert!(!nonempty(&params), "{params}");
}
