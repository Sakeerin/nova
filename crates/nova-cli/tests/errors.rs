//! The error index, `docs/errors/` (spec
//! `docs/superpowers/specs/2026-12-20-phase-6-7b-the-error-index-design.md`
//! §3.1, §3.5.3, §3.5.4): every page's title, status and sections, and the
//! index page's table; and every page's examples, compiled by the Rust
//! compiler: the failing one gives the page's code and no other, the fixed
//! one no diagnostic at all, and each rendered diagnostic ends with its
//! link. The pages are read when the tests run, never by `include_str!`;
//! nothing here uses the network: the binary's runs read a local index
//! this test makes, and a `NOVA_HOME` of their own.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;

use nova_diagnostics::{code_url, render::render_to_string, Severity};
use nova_doc::{classify, code_blocks, hidden, Block, Example};
use nova_driver::{analyze_program, DiskSources, Options, Program, Roots};
use nova_pm::Offline;

const ERRORS: &str = "docs/errors";

/// The codes whose pages have no example, each with its reason (6.7b spec
/// §3.5.4, decision E0091). Only a page that is not retired and holds no
/// example block may be here.
const NO_EXAMPLE: &[(&str, &str)] = &[(
    "E0091",
    "no program gives it: WASM's std has every runtime function a program can reach \
     (crates/nova-mir/tests/lower_tests.rs:1976-1994)",
)];

/// The pages that a page links to before they are written, sorted (6.7b
/// spec §3.5.3, §7): a relative link to one of these is allowed while it
/// has no page, and one with a page is a problem. The pages' commits
/// shorten the list; the last removes it.
const LINKED_TO_COME: &[&str] = &["E0900", "M0003"];

/// The words that say how an example is compiled (6.7b spec §3.5.4).
const ROUTES: &[&str] = &["test", "run", "package", "index", "target=wasm"];

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
}

/// A file's text, `\r\n` read as `\n`, as a Windows checkout has it.
fn read(path: &Path) -> String {
    std::fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
        .replace("\r\n", "\n")
}

/// A fresh, empty directory with a fixed name, so each run replaces the
/// last.
fn fresh(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("nova-errors-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create the test directory");
    dir
}

/// Whether `text` has an error code's form.
fn is_code(text: &str) -> bool {
    let b = text.as_bytes();
    b.len() == 5 && b"EMPLW".contains(&b[0]) && b[1..].iter().all(u8::is_ascii_digit)
}

/// What a page's status line says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Status {
    Error,
    Warning,
    Retired,
}

/// An example block: what it expects, and its text.
struct ExampleBlock {
    example: Example,
    text: String,
}

/// A page of the index.
struct Page {
    code: String,
    /// Its title, from its title line; empty when the line is malformed.
    title: String,
    status: Option<Status>,
    blocks: Vec<ExampleBlock>,
    text: String,
}

/// Every page in `docs/errors/` but `README.md`, by code, and each file
/// there that is neither, as a problem.
fn pages(problems: &mut Vec<String>) -> BTreeMap<String, Page> {
    let dir = root().join(ERRORS);
    let mut pages = BTreeMap::new();
    let mut names: Vec<String> = std::fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("{ERRORS}: {e}"))
        .map(|e| e.expect("a directory entry"))
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    for name in names {
        let stem = name.strip_suffix(".md").unwrap_or("");
        if name == "README.md" {
            continue;
        }
        if !is_code(stem) || !dir.join(&name).is_file() {
            problems.push(format!(
                "{ERRORS}/{name}: only README.md and a page per code, <CODE>.md, belong here"
            ));
            continue;
        }
        let text = read(&dir.join(&name));
        let first = text.lines().next().unwrap_or("");
        let title = first
            .strip_prefix(&format!("# {stem}: "))
            .unwrap_or("")
            .to_string();
        let status = text
            .lines()
            .skip(1)
            .find(|l| !l.trim().is_empty())
            .and_then(|l| {
                [
                    ("**Error.**", Status::Error),
                    ("**Warning.**", Status::Warning),
                    ("**Retired.**", Status::Retired),
                ]
                .into_iter()
                .find(|(mark, _)| l.starts_with(mark))
                .map(|(_, status)| status)
            });
        let blocks = code_blocks(&text)
            .into_iter()
            .filter_map(|b| match b.block {
                Block::Example(example) => Some(ExampleBlock {
                    example,
                    text: b.lines.iter().map(|l| format!("{}\n", l.text)).collect(),
                }),
                _ => None,
            })
            .collect();
        pages.insert(
            stem.to_string(),
            Page {
                code: stem.to_string(),
                title,
                status,
                blocks,
                text,
            },
        );
    }
    pages
}

/// Each line of `text` outside its fenced code blocks, with its number;
/// and each fence's info string, with its line.
#[allow(clippy::type_complexity)]
fn outside_fences(text: &str) -> (Vec<(usize, &str)>, Vec<(usize, &str)>) {
    let (mut prose, mut fences) = (Vec::new(), Vec::new());
    let mut open: Option<&str> = None;
    for (n, line) in text.lines().enumerate() {
        let trimmed = line.trim_start();
        match open {
            Some(fence) if trimmed.starts_with(fence) && trimmed.trim_end() == fence => open = None,
            Some(_) => {}
            None if trimmed.starts_with("```") || trimmed.starts_with("~~~") => {
                let mark = &trimmed[..3];
                let len = trimmed
                    .chars()
                    .take_while(|&c| c == mark.as_bytes()[0] as char)
                    .count();
                open = Some(&trimmed[..len]);
                fences.push((n + 1, trimmed[len..].trim()));
            }
            None => prose.push((n + 1, line)),
        }
    }
    (prose, fences)
}

/// Each relative link target in `line`'s `](target)`s.
fn relative_links(line: &str) -> Vec<&str> {
    line.match_indices("](")
        .filter_map(|(at, _)| {
            let rest = &line[at + 2..];
            let target = &rest[..rest.find(')')?];
            let relative = !target.contains("://")
                && !target.starts_with('#')
                && !target.starts_with("mailto:");
            relative.then_some(target)
        })
        .collect()
}

/// Whether `path`, an example block's `file=`, is a relative path, `/`
/// between its parts, to a `.nova` file, a `nova.toml` or a `nova.lock`.
fn good_file(path: &str, nova: bool) -> bool {
    let parts: Vec<&str> = path.split('/').collect();
    let name = parts.last().copied().unwrap_or("");
    let kind = if nova {
        name.ends_with(".nova") && name.len() > ".nova".len()
    } else {
        name == "nova.toml" || name == "nova.lock"
    };
    kind && !path.contains('\\')
        && parts
            .iter()
            .all(|p| !p.is_empty() && *p != "." && *p != "..")
}

/// Every page has its title, status and sections, its blocks are examples
/// or another language, its relative links name pages, and the index page
/// lists every page in code order with its title (6.7b spec §3.1, §3.5.3).
#[test]
fn every_page_has_its_title_status_and_sections() {
    let mut problems = Vec::new();
    let pages = pages(&mut problems);
    let dir = root().join(ERRORS);
    let no_example: BTreeSet<&str> = NO_EXAMPLE.iter().map(|(code, _)| *code).collect();
    for page in pages.values() {
        let file = format!("{ERRORS}/{}.md", page.code);
        let mut problem = |what: String| problems.push(format!("{file}: {what}"));
        if page.title.trim().is_empty() || page.title.trim() != page.title {
            problem(format!("the first line is not `# {}: <Title>`", page.code));
        } else if page.title.ends_with('.') {
            problem("the title ends with a full stop".to_string());
        }
        let Some(status) = page.status else {
            problem(
                "the paragraph after the title does not begin `**Error.**`, `**Warning.**` \
                 or `**Retired.**`"
                    .to_string(),
            );
            continue;
        };
        let (prose, fences) = outside_fences(&page.text);
        let headings: Vec<&str> = prose
            .iter()
            .skip(1)
            .filter(|(_, l)| l.starts_with('#'))
            .map(|(_, l)| *l)
            .collect();
        let want: &[&str] = if status == Status::Retired {
            &[]
        } else if no_example.contains(page.code.as_str()) {
            &["## Fix"]
        } else {
            &["## Example", "## Fix"]
        };
        if headings != want {
            problem(format!("its headings are {headings:?}, not {want:?}"));
        }
        for (line, info) in &fences {
            match classify(Some(info)) {
                Block::Example(e) => {
                    if !e.nova && e.file.is_none() {
                        problem(format!("line {line}: a TOML example names its file="));
                    }
                    if let Some(path) = &e.file {
                        if !good_file(path, e.nova) {
                            problem(format!("line {line}: file={path} is not a relative path to a .nova file, a nova.toml or a nova.lock"));
                        }
                    }
                    if let Some(code) = &e.error {
                        if code != &page.code {
                            problem(format!("line {line}: error={code} is not the page's code"));
                        }
                    }
                    for word in &e.words {
                        if !ROUTES.contains(&word.as_str()) {
                            problem(format!("line {line}: `{word}` is not a route word"));
                        }
                    }
                }
                Block::Other if info.split([',', ' ']).next() != Some("toml") => {}
                other => problem(format!(
                    "line {line}: a `{info}` block is {other:?}; a Nova or TOML block on a page \
                     is an example, `error=<CODE>` or `fixed`"
                )),
            }
        }
        for b in &page.blocks {
            if b.example.nova && b.text.lines().any(|l| hidden(l).is_some()) {
                problem("an example has a hidden line".to_string());
            }
        }
        if (status == Status::Retired || no_example.contains(page.code.as_str()))
            && !page.blocks.is_empty()
        {
            problem("it is retired or on NO_EXAMPLE, yet has an example block".to_string());
        }
        for (line, text) in &prose {
            for target in relative_links(text) {
                let path = target.split('#').next().unwrap_or("");
                let to_come = path
                    .strip_suffix(".md")
                    .is_some_and(|code| LINKED_TO_COME.contains(&code));
                if !(dir.join(path).is_file() || to_come) || path.contains('/') {
                    problem(format!(
                        "line {line}: the link `{target}` names no page here"
                    ));
                }
            }
        }
    }
    // A page linked to before it was written leaves LINKED_TO_COME with
    // its page.
    for code in LINKED_TO_COME {
        if pages.contains_key(*code) {
            problems.push(format!(
                "{ERRORS}/{code}.md exists; take {code} off LINKED_TO_COME"
            ));
        }
    }
    // A code on NO_EXAMPLE has a page that is neither retired nor holds an
    // example; a page that is not retired names a scanned code (rule 2,
    // `security.rs`), so the list holds scanned codes alone.
    for (code, _) in NO_EXAMPLE {
        match pages.get(*code) {
            Some(page) if page.status == Some(Status::Retired) || !page.blocks.is_empty() => {
                problems.push(format!(
                    "NO_EXAMPLE holds {code}, whose page is retired or has an example"
                ))
            }
            Some(_) => {}
            None => problems.push(format!(
                "NO_EXAMPLE holds {code}, which has no page in {ERRORS}"
            )),
        }
    }

    // The index page: one row per page, in code order, each linking it
    // with its title.
    let readme = read(&dir.join("README.md"));
    let rows: Vec<Vec<String>> = readme
        .lines()
        .filter(|l| l.starts_with('|'))
        .skip(2)
        .map(|l| {
            l.trim_matches('|')
                .split('|')
                .map(|c| c.trim().to_string())
                .collect()
        })
        .collect();
    let want: Vec<Vec<String>> = pages
        .values()
        .map(|p| vec![format!("[{0}]({0}.md)", p.code), p.title.clone()])
        .collect();
    if rows != want {
        problems.push(format!(
            "{ERRORS}/README.md: its table's rows are\n{rows:?}\nnot\n{want:?}"
        ));
    }
    let (prose, _) = outside_fences(&readme);
    for (line, text) in &prose {
        for target in relative_links(text) {
            if !dir.join(target).is_file() || target.contains('/') {
                problems.push(format!(
                    "{ERRORS}/README.md: line {line}: the link `{target}` names no page here"
                ));
            }
        }
    }
    assert!(
        problems.is_empty(),
        "the error index's pages are not as 6.7b spec §3.1 lays them out:\n{}",
        problems.join("\n")
    );
}

/// One diagnostic as an example's route read it.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Seen {
    code: String,
    warning: bool,
}

/// What compiling an example gave.
struct Outcome {
    diagnostics: Vec<Seen>,
    /// The rendered text: `render_to_string`'s, or the binary's stderr.
    text: String,
    /// The binary's success; `None` in process.
    success: Option<bool>,
}

/// The local index the binary's runs read (6.7b spec §3.5.4, R21): a
/// `config.json`, and `geom` 1.0.0, an empty library, published by
/// `nova publish`.
struct LocalIndex {
    index: PathBuf,
}

impl LocalIndex {
    fn new() -> LocalIndex {
        let dir = fresh("index");
        let index = dir.join("index");
        std::fs::create_dir_all(&index).expect("the index directory");
        std::fs::write(
            index.join("config.json"),
            r#"{"dl":"dl/{name}-{version}.nova-pkg"}"#,
        )
        .expect("config.json");
        let geom = dir.join("geom");
        std::fs::create_dir_all(geom.join("src")).expect("geom's directory");
        std::fs::write(
            geom.join("nova.toml"),
            "[package]\nname = \"geom\"\nversion = \"1.0.0\"\nedition = \"2026\"\n",
        )
        .expect("geom's manifest");
        std::fs::write(geom.join("src/lib.nova"), "").expect("geom's library");
        let out = Command::new(assert_cmd::cargo::cargo_bin("nova"))
            .current_dir(&geom)
            .env("NOVA_INDEX", &index)
            .env("NOVA_HOME", dir.join("home"))
            .env("NO_COLOR", "1")
            .env("RUST_BACKTRACE", "0")
            .arg("publish")
            .output()
            .expect("nova publish runs");
        assert!(
            out.status.success(),
            "publishing geom 1.0.0 to the local index failed:\n{}",
            String::from_utf8_lossy(&out.stderr)
        );
        LocalIndex { index }
    }
}

/// The header lines of rendered text, as diagnostics.
fn headers(text: &str) -> Vec<Seen> {
    text.lines()
        .filter_map(|l| {
            let (warning, rest) = if let Some(rest) = l.strip_prefix("error") {
                (false, rest)
            } else {
                (true, l.strip_prefix("warning")?)
            };
            if rest.starts_with(": ") {
                return Some(Seen {
                    code: String::new(),
                    warning,
                });
            }
            let code = rest.strip_prefix('[')?.split(']').next()?;
            Some(Seen {
                code: code.to_string(),
                warning,
            })
        })
        .collect()
}

/// Whether `line` begins a diagnostic: `error[`, `warning[`, `error: ` or
/// `warning: `.
fn is_header(line: &str) -> bool {
    ["error[", "warning[", "error: ", "warning: "]
        .iter()
        .any(|p| line.starts_with(p))
}

/// The link check (6.7b spec §3.5.4, R11): in `text`, each diagnostic's
/// last note line is `= see <its code's page>` at its gutter, and one with
/// no code has none.
fn link_problems(text: &str) -> Vec<String> {
    let mut problems = Vec::new();
    let lines: Vec<&str> = text.lines().collect();
    let starts: Vec<usize> = (0..lines.len()).filter(|&i| is_header(lines[i])).collect();
    for (k, &start) in starts.iter().enumerate() {
        let end = starts.get(k + 1).copied().unwrap_or(lines.len());
        let chunk = &lines[start..end];
        let code = headers(chunk[0]).pop().map(|s| s.code).unwrap_or_default();
        let gutter = chunk
            .iter()
            .find_map(|l| l.find("┌─").map(|at| l[..at].chars().count()))
            .unwrap_or(1);
        let last_note = chunk
            .iter()
            .rev()
            .find(|l| l.trim_start().starts_with("= "));
        match (code_url(&code), last_note) {
            (Some(url), Some(note)) if *note == format!("{}= see {url}", " ".repeat(gutter)) => {}
            (None, None) => {}
            (None, Some(note)) if !note.contains("= see ") => {}
            (url, note) => problems.push(format!(
                "`{}` ends with {note:?}, not the link {url:?} at a gutter of {gutter}",
                chunk[0]
            )),
        }
    }
    problems
}

/// An example's blocks, written under `dir`: its root (the directory of
/// its first `nova.toml`, if any), and its entry (its first `.nova` file).
fn write_example(dir: &Path, blocks: &[&ExampleBlock]) -> (Option<PathBuf>, Option<PathBuf>) {
    let (mut root, mut entry) = (None, None);
    for b in blocks {
        let file = b
            .example
            .file
            .clone()
            .unwrap_or_else(|| "main.nova".to_string());
        let path = file
            .split('/')
            .fold(dir.to_path_buf(), |p, part| p.join(part));
        std::fs::create_dir_all(path.parent().expect("a parent")).expect("the example's directory");
        std::fs::write(&path, &b.text).expect("the example's file");
        if root.is_none() && file.rsplit('/').next() == Some("nova.toml") {
            root = Some(path.parent().expect("a parent").to_path_buf());
        }
        if entry.is_none() && file.ends_with(".nova") {
            entry = Some(path);
        }
    }
    (root, entry)
}

/// Compile one example by its route (6.7b spec §3.5.4's table).
fn compile(name: &str, blocks: &[&ExampleBlock], index: &LocalIndex) -> Result<Outcome, String> {
    let dir = fresh(name);
    let (root, entry) = write_example(&dir, blocks);
    let words = &blocks[0].example.words;
    let route = words.first().map(String::as_str).unwrap_or("");
    if matches!(route, "" | "test") {
        let options = Options {
            tests: route == "test",
            ..Options::default()
        };
        let program = match (&root, &entry) {
            (Some(root), _) => {
                let registry = fresh(&format!("{name}-registry"));
                let offline = Offline {
                    registry: Some(registry),
                    lock: None,
                    dev: true,
                };
                let roots = if route == "test" {
                    Roots::Test
                } else {
                    Roots::Check
                };
                Program::for_package_in(root, roots, &offline)
            }
            (None, Some(entry)) => Program::for_file(entry),
            (None, None) => return Err("it has neither a nova.toml nor a .nova file".to_string()),
        };
        let a = analyze_program(program, &DiskSources, &options)
            .map_err(|e| format!("it could not be read: {e}"))?;
        return Ok(Outcome {
            diagnostics: a
                .diagnostics
                .iter()
                .map(|d| Seen {
                    code: d.code.clone(),
                    warning: d.severity == Severity::Warning,
                })
                .collect(),
            text: render_to_string(&a.db, &a.diagnostics),
            success: None,
        });
    }
    let mut args: Vec<String> = match route {
        "target=wasm" => vec!["check".into(), "--target".into(), "wasm".into()],
        "run" => vec!["run".into()],
        "package" => vec!["package".into()],
        "index" => vec!["check".into()],
        other => return Err(format!("`{other}` is not a route")),
    };
    let cwd = match (&root, &entry) {
        (Some(root), _) => root.clone(),
        (None, Some(entry)) if matches!(route, "target=wasm" | "run") => {
            args.push(entry.to_string_lossy().into_owned());
            dir.clone()
        }
        _ => return Err(format!("the route `{route}` needs a project")),
    };
    let home = fresh(&format!("{name}-home"));
    let out = Command::new(assert_cmd::cargo::cargo_bin("nova"))
        .current_dir(&cwd)
        .env("NOVA_INDEX", &index.index)
        .env("NOVA_HOME", &home)
        .env("NO_COLOR", "1")
        .env("RUST_BACKTRACE", "0")
        .args(&args)
        .output()
        .map_err(|e| format!("nova did not run: {e}"))?;
    let text = String::from_utf8_lossy(&out.stderr).replace("\r\n", "\n");
    Ok(Outcome {
        diagnostics: headers(&text),
        text,
        success: Some(out.status.success()),
    })
}

/// One example of a page: the page's code and status, which example, and
/// its blocks.
struct Job<'a> {
    page: &'a Page,
    fixed: bool,
    blocks: Vec<&'a ExampleBlock>,
}

/// What is wrong with one example, as lines for its page.
fn check(job: &Job, index: &LocalIndex) -> Vec<String> {
    let page = job.page;
    let kind = if job.fixed { "fixed" } else { "error" };
    let mut problems = Vec::new();
    let words = &job.blocks[0].example.words;
    if job.blocks.iter().any(|b| &b.example.words != words) {
        problems.push(format!("the {kind} example's blocks carry different words"));
    }
    if words.len() > 1 {
        problems.push(format!(
            "the {kind} example has more than one route word: {words:?}"
        ));
    }
    let files: Vec<String> = job
        .blocks
        .iter()
        .map(|b| b.example.file.clone().unwrap_or_default())
        .collect();
    if files.iter().any(String::is_empty) && files.len() > 1 {
        problems.push(format!(
            "the {kind} example has a block without file= beside another block"
        ));
    }
    if files.iter().collect::<BTreeSet<_>>().len() != files.len() {
        problems.push(format!("two of the {kind} example's blocks name one file"));
    }
    if !problems.is_empty() {
        return problems;
    }
    let outcome = match compile(&format!("{}-{kind}", page.code), &job.blocks, index) {
        Ok(outcome) => outcome,
        Err(e) => return vec![format!("the {kind} example: {e}")],
    };
    let seen: Vec<String> = outcome
        .diagnostics
        .iter()
        .map(|s| format!("{}{}", if s.warning { "warning " } else { "" }, s.code))
        .collect();
    if job.fixed {
        if !outcome.diagnostics.is_empty() || outcome.success == Some(false) {
            problems.push(format!(
                "the fixed example gave {seen:?}, not nothing{}:\n{}",
                if outcome.success == Some(false) {
                    ", and failed"
                } else {
                    ""
                },
                outcome.text
            ));
        }
    } else {
        let warning = page.status == Some(Status::Warning);
        let right = |s: &Seen| s.code == page.code && s.warning == warning;
        if outcome.diagnostics.is_empty() || !outcome.diagnostics.iter().all(right) {
            problems.push(format!(
                "the example gave {seen:?}, not {} alone, as {}:\n{}",
                page.code,
                if warning { "a warning" } else { "an error" },
                outcome.text
            ));
        }
        if !warning && outcome.success == Some(true) {
            problems.push("the example's run succeeded".to_string());
        }
        if warning && outcome.success == Some(false) {
            problems.push(format!("the example's run failed:\n{}", outcome.text));
        }
    }
    problems.extend(
        link_problems(&outcome.text)
            .into_iter()
            .map(|p| format!("the {kind} example's text: {p}")),
    );
    problems
}

/// Every page's failing example gives its code, at its status's severity,
/// and nothing else; every fixed example gives no diagnostic; and every
/// rendered diagnostic ends with its link (6.7b spec §3.5.4). Run on
/// threads; every failure is reported, page by page.
#[test]
fn every_example_gives_its_code_and_every_fix_none() {
    let mut problems = Vec::new();
    let pages = pages(&mut problems);
    let no_example: BTreeSet<&str> = NO_EXAMPLE.iter().map(|(code, _)| *code).collect();
    let mut jobs = Vec::new();
    for page in pages.values() {
        if page.status == Some(Status::Retired) || no_example.contains(page.code.as_str()) {
            continue;
        }
        for fixed in [false, true] {
            let blocks: Vec<&ExampleBlock> = page
                .blocks
                .iter()
                .filter(|b| b.example.error.is_none() == fixed)
                .collect();
            if blocks.is_empty() {
                problems.push(format!(
                    "{ERRORS}/{}.md: no {} example",
                    page.code,
                    if fixed { "fixed" } else { "failing" }
                ));
            } else {
                jobs.push(Job {
                    page,
                    fixed,
                    blocks,
                });
            }
        }
    }
    let index = LocalIndex::new();
    let queue = Mutex::new(jobs.iter());
    let found = Mutex::new(Vec::new());
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| loop {
                let Some(job) = queue.lock().expect("the queue").next() else {
                    break;
                };
                let lines = check(job, &index);
                found.lock().expect("the problems").extend(
                    lines
                        .into_iter()
                        .map(|l| format!("{ERRORS}/{}.md: {l}", job.page.code)),
                );
            });
        }
    });
    let mut found = found.into_inner().expect("the problems");
    found.sort();
    problems.extend(found);
    assert!(
        problems.is_empty(),
        "the error index's examples do not give what their pages say:\n{}",
        problems.join("\n")
    );
}
