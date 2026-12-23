//! `std/dom`'s examples, built for WASM (spec
//! `docs/superpowers/specs/2026-12-23-phase-6-7b2-std-dom-design.md` §3.6):
//! every code block of `std/dom/lib.nova`'s doc comments is a program, which
//! `nova build --target wasm` builds with no diagnostic. They are built, not
//! run: `nova test --doc --std` is native and never sees them, and the
//! browser suites hold what dom does. The file is read when the test runs,
//! never by `include_str!`; nothing here uses the network: each build reads
//! a local empty index and a `NOVA_HOME` of its own.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;

use nova_doc::{code_blocks, hidden, Block};

const DOM: &str = "std/dom/lib.nova";

/// At least one block in the `//!` docs and eight on items (spec §3.6 rule
/// 6), so that a scan that reads nothing fails.
const FLOOR: (usize, usize) = (1, 8);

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
    let dir = std::env::temp_dir().join(format!("nova-dom-docs-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create the test directory");
    dir
}

/// A code block of dom's docs: where it is, whose docs hold it, and its
/// lines.
struct Example {
    /// Its opening fence's line in the file, from 1.
    line: usize,
    /// The item whose docs hold it, as its declaration starts, or "the
    /// module".
    owner: String,
    block: Block,
    lines: Vec<String>,
}

impl Example {
    fn place(&self) -> String {
        format!("{DOM}:{} ({})", self.line, self.owner)
    }
}

/// The doc comment's prefix of `line`, `//!` or `///` (not `////`, a plain
/// comment), and the text after it.
fn doc_line(line: &str) -> Option<(&str, &str)> {
    let rest = line.trim_start();
    if let Some(text) = rest.strip_prefix("//!") {
        Some(("//!", text))
    } else if rest.starts_with("////") {
        None
    } else {
        rest.strip_prefix("///").map(|text| ("///", text))
    }
}

/// Every code block of `text`'s doc comments, by a scan of its lines: each
/// run of doc lines of one prefix is one doc text, whose owner is the first
/// line after it that is not blank (spec §3.6).
fn examples(text: &str) -> Vec<Example> {
    let lines: Vec<&str> = text.lines().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let Some((prefix, _)) = doc_line(lines[i]) else {
            i += 1;
            continue;
        };
        let first = i;
        let mut doc = Vec::new();
        while let Some((p, line)) = lines.get(i).and_then(|l| doc_line(l)) {
            if p != prefix {
                break;
            }
            doc.push(line);
            i += 1;
        }
        let owner = if prefix == "//!" {
            "the module".to_string()
        } else {
            let decl = lines[i..]
                .iter()
                .map(|l| l.trim())
                .find(|l| !l.is_empty())
                .unwrap_or("");
            decl[..decl.find(['(', '{', '=']).unwrap_or(decl.len())]
                .trim_end()
                .to_string()
        };
        let joined = doc.join("\n");
        for b in code_blocks(&joined) {
            out.push(Example {
                line: first + 1 + joined[..b.start].matches('\n').count(),
                owner: owner.clone(),
                block: b.block,
                lines: b.lines.into_iter().map(|l| l.text).collect(),
            });
        }
    }
    out
}

/// The program an example builds, or why it is refused (spec §3.6 rules 1
/// to 3): its hidden lines' `# ` cut, its leading imports first, then the
/// rest as written if it declares `main`, else inside `fn main() { … }`.
fn program(example: &Example) -> Result<String, String> {
    match &example.block {
        Block::Test { unknown } if unknown.is_empty() => {}
        other => {
            return Err(format!(
                "not a plain `nova` block, which this test builds: {other:?}"
            ))
        }
    }
    if example
        .lines
        .iter()
        .any(|l| l.trim_start().starts_with("@test"))
    {
        return Err("an `@test` function, whose body a WASM build does not check".to_string());
    }
    let lines: Vec<String> = example
        .lines
        .iter()
        .map(|l| match hidden(l) {
            Some((cut, len)) => format!("{}{}", &l[..cut], &l[cut + len..]),
            None => l.clone(),
        })
        .collect();
    let imports = lines
        .iter()
        .take_while(|l| l.trim().is_empty() || l.starts_with("import "))
        .count();
    let (head, rest) = lines.split_at(imports);
    let main = rest
        .iter()
        .any(|l| l.starts_with("fn main(") || l.starts_with("async fn main("));
    let mut out: Vec<String> = head.to_vec();
    if main {
        out.extend(rest.iter().cloned());
    } else {
        out.push("fn main() {".to_string());
        out.extend(rest.iter().cloned());
        out.push("}".to_string());
    }
    Ok(out.join("\n") + "\n")
}

/// What is wrong with example `k`'s build: nothing when `nova build
/// --target wasm` succeeds, prints nothing on stderr and writes `app.wasm`
/// (spec §3.6 rules 4 and 5).
fn build(k: usize, example: &Example) -> Option<String> {
    let program = match program(example) {
        Ok(p) => p,
        Err(why) => return Some(format!("{}: {why}", example.place())),
    };
    let dir = fresh(&k.to_string());
    let home = fresh(&format!("{k}-home"));
    let index = fresh(&format!("{k}-index"));
    std::fs::write(dir.join("main.nova"), &program).expect("write main.nova");
    let out = Command::new(assert_cmd::cargo::cargo_bin("nova"))
        .current_dir(&dir)
        .env("NOVA_INDEX", &index)
        .env("NOVA_HOME", &home)
        .env("NO_COLOR", "1")
        .env("RUST_BACKTRACE", "0")
        .args(["build", "--target", "wasm", "-o", "out", "main.nova"])
        .output()
        .expect("nova runs");
    let stderr = String::from_utf8_lossy(&out.stderr).replace("\r\n", "\n");
    let wasm = dir.join("out").join("app.wasm").is_file();
    if out.status.success() && stderr.is_empty() && wasm {
        return None;
    }
    Some(format!(
        "{}: `nova build --target wasm` {}{}; the program:\n{program}stderr:\n{stderr}",
        example.place(),
        if out.status.success() {
            "succeeded"
        } else {
            "failed"
        },
        if wasm { "" } else { ", no app.wasm" },
    ))
}

#[test]
fn every_example_in_dom_s_docs_builds_for_wasm() {
    let examples = examples(&read(&root().join(DOM)));
    let module = examples.iter().filter(|e| e.owner == "the module").count();
    let items = examples.len() - module;
    assert!(
        module >= FLOOR.0 && items >= FLOOR.1,
        "{DOM}: {module} example(s) in its `//!` docs and {items} on its items, where at \
         least {} and {} are expected",
        FLOOR.0,
        FLOOR.1
    );
    let queue = Mutex::new(examples.iter().enumerate());
    let found = Mutex::new(Vec::new());
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| loop {
                let Some((k, example)) = queue.lock().expect("the queue").next() else {
                    break;
                };
                if let Some(problem) = build(k, example) {
                    found.lock().expect("the problems").push(problem);
                }
            });
        }
    });
    let mut found = found.into_inner().expect("the problems");
    found.sort();
    assert!(
        found.is_empty(),
        "{} of std/dom's {} examples do not build for WASM:\n{}",
        found.len(),
        examples.len(),
        found.join("\n")
    );
}
