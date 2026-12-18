//! The `unsafe` inventory (spec
//! `docs/superpowers/specs/2026-12-13-phase-6-6-hardening-design.md` §3.2,
//! §3.3): every `unsafe` in the repository's Rust, found by a scanner blind
//! to comments and literals, file by file and kind by kind, against
//! `docs/security/unsafe.md`'s tables; every native source against its
//! list; each crate root's `unsafe_code` lint against its table of
//! crates; and `nova-lexer`'s `logos` feature. The files are read when the
//! test runs, never by `include_str!`, so packaging sees nothing new;
//! nothing here uses the network.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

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

/// What the outside-tests table counts, in its columns' order: the six
/// forms an `unsafe` keyword takes, then four marks beside them.
const KINDS: [&str; 10] = [
    "block",
    "fn",
    "impl",
    "fn type",
    "trait",
    "extern unsafe",
    "#[no_mangle]",
    "extern {}",
    "transmute",
    "allow(unsafe_code)",
];

/// How many of [`KINDS`], from the first, are forms of the keyword: the
/// tests' table counts them as one, `unsafe`.
const FORMS: usize = 6;

/// One mark the scanner found: its kind, one of [`KINDS`]; its line; and
/// whether it is in test code inside its file.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Mark {
    kind: &'static str,
    line: usize,
    test: bool,
}

/// One file's marks, and the modules a `#[cfg(test)] mod x;` in it names.
struct Scan {
    marks: Vec<Mark>,
    test_mods: Vec<String>,
    /// Whether the file is `#![cfg(test)]`.
    test_file: bool,
}

fn is_ident(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// `src` with every comment (line, block, nested, doc), string (plain,
/// byte, raw with any number of `#`) and character or byte literal made
/// spaces, newlines kept: an `unsafe` in prose or in a literal is not
/// counted, and every index keeps its line.
fn blank(src: &str) -> Vec<char> {
    let s: Vec<char> = src.chars().collect();
    let mut out = s.clone();
    let at = |i: usize, pat: &str| {
        pat.chars()
            .enumerate()
            .all(|(k, c)| s.get(i + k) == Some(&c))
    };
    let mut i = 0;
    while i < s.len() {
        let start = i;
        if at(i, "//") {
            while i < s.len() && s[i] != '\n' {
                i += 1;
            }
        } else if at(i, "/*") {
            let mut depth = 0;
            while i < s.len() {
                if at(i, "/*") {
                    depth += 1;
                    i += 2;
                } else if at(i, "*/") {
                    depth -= 1;
                    i += 2;
                    if depth == 0 {
                        break;
                    }
                } else {
                    i += 1;
                }
            }
        } else if let Some(end) = raw_string(&s, i)
            .or_else(|| string(&s, i))
            .or_else(|| char_literal(&s, i))
        {
            i = end;
        } else {
            i += 1;
            continue;
        }
        for c in &mut out[start..i.min(s.len())] {
            if *c != '\n' {
                *c = ' ';
            }
        }
    }
    out
}

/// Where a raw string that starts at `i` ends: `r"…"`, `br#"…"#`, `cr"…"`,
/// any number of `#`.
fn raw_string(s: &[char], i: usize) -> Option<usize> {
    if i > 0 && is_ident(s[i - 1]) {
        return None;
    }
    let mut j = i;
    if matches!(s[j], 'b' | 'c') {
        j += 1;
    }
    if s.get(j) != Some(&'r') {
        return None;
    }
    j += 1;
    let hashes = s[j..].iter().take_while(|&&c| c == '#').count();
    j += hashes;
    if s.get(j) != Some(&'"') {
        return None;
    }
    j += 1;
    while j < s.len() {
        let closes = s
            .get(j + 1..j + 1 + hashes)
            .is_some_and(|h| h.iter().all(|&c| c == '#'));
        if s[j] == '"' && closes {
            return Some(j + 1 + hashes);
        }
        j += 1;
    }
    Some(s.len())
}

/// Where a string or byte string that starts at `i` ends, its escapes
/// skipped.
fn string(s: &[char], i: usize) -> Option<usize> {
    let mut j = i;
    if matches!(s[i], 'b' | 'c') && s.get(i + 1) == Some(&'"') && (i == 0 || !is_ident(s[i - 1])) {
        j += 1;
    }
    if s[j] != '"' {
        return None;
    }
    j += 1;
    while j < s.len() && s[j] != '"' {
        j += if s[j] == '\\' { 2 } else { 1 };
    }
    Some(j + 1)
}

/// Where a character or byte literal that starts at `i` ends, told from a
/// lifetime or a label by its closing quote; `None` for those.
fn char_literal(s: &[char], i: usize) -> Option<usize> {
    if s[i] != '\'' {
        return None;
    }
    let end = match s.get(i + 1)? {
        '\\' => match s.get(i + 2)? {
            'u' => i + 3 + s.get(i + 3..)?.iter().take(10).position(|&c| c == '}')? + 1,
            'x' => i + 5,
            _ => i + 3,
        },
        '\'' | '\n' => return None,
        _ => i + 2,
    };
    (s.get(end) == Some(&'\'')).then_some(end + 1)
}

fn skip_ws(b: &[char], mut i: usize) -> usize {
    while b.get(i).is_some_and(|c| c.is_whitespace()) {
        i += 1;
    }
    i
}

/// The index after the tokens `toks`, matched from `i` with whitespace
/// allowed before each, a word whole; or `None`.
fn tokens(b: &[char], mut i: usize, toks: &[&str]) -> Option<usize> {
    for tok in toks {
        i = skip_ws(b, i);
        let t: Vec<char> = tok.chars().collect();
        if b.get(i..i + t.len())? != t.as_slice() {
            return None;
        }
        i += t.len();
        if t.last().is_some_and(|&c| is_ident(c)) && b.get(i).is_some_and(|&c| is_ident(c)) {
            return None;
        }
    }
    Some(i)
}

/// The index of the bracket that closes the one at `open`.
fn closing(b: &[char], open: usize) -> usize {
    let (up, down) = match b[open] {
        '(' => ('(', ')'),
        '[' => ('[', ']'),
        _ => ('{', '}'),
    };
    let mut depth = 0;
    for (k, &c) in b.iter().enumerate().skip(open) {
        if c == up {
            depth += 1;
        } else if c == down {
            depth -= 1;
            if depth == 0 {
                return k;
            }
        }
    }
    b.len()
}

/// The test code in blanked text: the spans of the items after each
/// `#[cfg(test)]` or `#[test]`, to the `}` that closes the item's first `{`
/// (or to its `;`); the modules a `#[cfg(test)] mod x;` names; and whether
/// the file is `#![cfg(test)]`.
fn test_code(b: &[char]) -> (Vec<(usize, usize)>, Vec<String>, bool) {
    let (mut spans, mut mods, mut whole) = (Vec::new(), Vec::new(), false);
    for i in (0..b.len()).filter(|&i| b[i] == '#') {
        if tokens(b, i, &["#", "!", "[", "cfg", "(", "test", ")", "]"]).is_some() {
            whole = true;
            continue;
        }
        let Some(mut j) = tokens(b, i, &["#", "[", "cfg", "(", "test", ")", "]"])
            .or_else(|| tokens(b, i, &["#", "[", "test", "]"]))
        else {
            continue;
        };
        while let Some(k) = tokens(b, j, &["#", "["]) {
            j = closing(b, k - 1) + 1;
        }
        let mut k = tokens(b, j, &["pub"]).unwrap_or(j);
        if let Some(open) = tokens(b, k, &["("]) {
            k = closing(b, open - 1) + 1;
        }
        if let Some(m) = tokens(b, k, &["mod"]) {
            let start = skip_ws(b, m);
            let end = start + b[start..].iter().take_while(|&&c| is_ident(c)).count();
            if tokens(b, end, &[";"]).is_some() {
                mods.push(b[start..end].iter().collect());
                continue;
            }
        }
        let mut depth = 0;
        let mut k = j;
        while k < b.len() {
            match b[k] {
                '(' | '[' => depth += 1,
                ')' | ']' => depth -= 1,
                '{' if depth == 0 => {
                    k = closing(b, k);
                    break;
                }
                ';' if depth == 0 => break,
                _ => {}
            }
            k += 1;
        }
        spans.push((i, k + 1));
    }
    (spans, mods, whole)
}

/// The form of an `unsafe` whose keyword ends at `after`, by what follows
/// it: `{`; `fn` and a name, or `extern "abi" fn` and a name; `fn(` or
/// `extern "abi" fn(`; `impl`; `trait`; `extern "abi" {`. In blanked text
/// the ABI's string is spaces.
fn unsafe_form(b: &[char], after: usize) -> Option<&'static str> {
    if tokens(b, after, &["{"]).is_some() {
        return Some("block");
    }
    let function = |j: usize| {
        tokens(b, j, &["fn"]).map(|k| {
            if tokens(b, k, &["("]).is_some() {
                "fn type"
            } else {
                "fn"
            }
        })
    };
    if let Some(form) = function(after) {
        return Some(form);
    }
    if tokens(b, after, &["impl"]).is_some() {
        return Some("impl");
    }
    if tokens(b, after, &["trait"]).is_some() {
        return Some("trait");
    }
    let abi = tokens(b, after, &["extern"])?;
    function(abi).or_else(|| tokens(b, abi, &["{"]).map(|_| "extern unsafe"))
}

/// The level (`allow`, `warn`, `deny` or `forbid`) an attribute at `i`
/// sets for `unsafe_code`, if it names that lint, and whether the
/// attribute is inner (`#![...]`).
fn unsafe_code_level(b: &[char], i: usize) -> Option<(&'static str, bool)> {
    let (j, inner) = match tokens(b, i, &["#", "!", "["]) {
        Some(j) => (j, true),
        None => (tokens(b, i, &["#", "["])?, false),
    };
    for level in ["allow", "warn", "deny", "forbid"] {
        if let Some(open) = tokens(b, j, &[level, "("]) {
            let close = closing(b, open - 1);
            let lints: String = b[open..close].iter().collect();
            return lints
                .split(',')
                .any(|lint| lint.trim() == "unsafe_code")
                .then_some((level, inner));
        }
    }
    None
}

/// Whether the word that ends just before `i`, whitespace aside, is
/// `unsafe`.
fn after_unsafe(b: &[char], i: usize) -> bool {
    let mut k = i;
    while k > 0 && b[k - 1].is_whitespace() {
        k -= 1;
    }
    let start = k - b[..k].iter().rev().take_while(|&&c| is_ident(c)).count();
    b[start..k].iter().collect::<String>() == "unsafe"
}

/// Scan one file's text. `Err` names an `unsafe` the scanner does not know.
fn scan(path: &str, src: &str) -> Result<Scan, String> {
    let b = blank(src);
    let (spans, test_mods, test_file) = test_code(&b);
    let newlines: Vec<usize> = (0..b.len()).filter(|&i| b[i] == '\n').collect();
    let line = |i: usize| newlines.partition_point(|&n| n < i) + 1;
    let mut marks = Vec::new();
    let mut mark = |kind: &'static str, i: usize| {
        marks.push(Mark {
            kind,
            line: line(i),
            test: spans.iter().any(|&(start, end)| start <= i && i < end),
        })
    };
    let mut i = 0;
    while i < b.len() {
        if b[i] == '#' {
            if tokens(&b, i, &["#", "[", "no_mangle", "]"]).is_some() {
                mark("#[no_mangle]", i);
            }
            if let Some(("allow", _)) = unsafe_code_level(&b, i) {
                mark("allow(unsafe_code)", i);
            }
        }
        if !is_ident(b[i]) {
            i += 1;
            continue;
        }
        let end = i + b[i..].iter().take_while(|&&c| is_ident(c)).count();
        let word: String = b[i..end].iter().collect();
        match word.as_str() {
            "unsafe" => match unsafe_form(&b, end) {
                Some(form) => mark(form, i),
                None => {
                    let rest: String = b[i..b.len().min(i + 40)].iter().collect();
                    return Err(format!(
                        "{path}:{}: an `unsafe` the scanner does not know: `{}`",
                        line(i),
                        rest.split_whitespace().collect::<Vec<_>>().join(" ")
                    ));
                }
            },
            "extern" if !after_unsafe(&b, i) && tokens(&b, end, &["{"]).is_some() => {
                mark("extern {}", i)
            }
            "transmute" => mark("transmute", i),
            _ => {}
        }
        i = end;
    }
    Ok(Scan {
        marks,
        test_mods,
        test_file,
    })
}

/// Whether a file, given from the repository's root with `/` between its
/// parts, is test code as a whole: under a crate's `tests/`, `benches/` or
/// `examples/` (`crates/<crate>/tests/...`, or `std/tests/...`).
fn under_tests(rel: &str) -> bool {
    let parts: Vec<&str> = rel.split('/').collect();
    let at = if parts[0] == "crates" { 2 } else { 1 };
    parts.len() > at + 1 && matches!(parts[at], "tests" | "benches" | "examples")
}

/// The two files a `mod name;` in the file `rel` may name.
fn module_files(rel: &str, name: &str) -> [String; 2] {
    let (dir, file) = rel.rsplit_once('/').unwrap_or(("", rel));
    let stem = file.trim_end_matches(".rs");
    let base = if matches!(stem, "lib" | "main" | "mod") {
        dir.to_string()
    } else {
        format!("{dir}/{stem}")
    };
    [format!("{base}/{name}.rs"), format!("{base}/{name}/mod.rs")]
}

/// Every file under `dir` (from the repository's root), `/`-separated and
/// sorted, skipping any directory named `target` or `node_modules`.
fn files(root: &Path, dir: &str, out: &mut Vec<String>) {
    let mut entries: Vec<_> = std::fs::read_dir(root.join(dir))
        .unwrap_or_else(|e| panic!("{dir}: {e}"))
        .map(|e| e.unwrap_or_else(|e| panic!("{dir}: {e}")))
        .collect();
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let name = entry.file_name().to_string_lossy().into_owned();
        let rel = format!("{dir}/{name}");
        let kind = entry.file_type().unwrap_or_else(|e| panic!("{rel}: {e}"));
        if kind.is_dir() {
            if name != "target" && name != "node_modules" {
                files(root, &rel, out);
            }
        } else {
            out.push(rel);
        }
    }
}

/// Each file's marks, by kind, each with its lines.
type Counts = BTreeMap<String, BTreeMap<&'static str, Vec<usize>>>;

/// Every `.rs` file under `crates/` and `std/`, scanned: the marks outside
/// tests, and the marks in tests; or the `unsafe`s the scanner does not
/// know.
fn scan_repository(root: &Path) -> Result<(Counts, Counts), Vec<String>> {
    let mut all = Vec::new();
    files(root, "crates", &mut all);
    files(root, "std", &mut all);
    let mut scans = BTreeMap::new();
    let mut unknown = Vec::new();
    for rel in all.iter().filter(|f| f.ends_with(".rs")) {
        match scan(rel, &read(&root.join(rel))) {
            Ok(found) => {
                scans.insert(rel.clone(), found);
            }
            Err(e) => unknown.push(e),
        }
    }
    if !unknown.is_empty() {
        return Err(unknown);
    }
    let named: BTreeSet<String> = scans
        .iter()
        .flat_map(|(rel, found)| {
            found
                .test_mods
                .iter()
                .flat_map(move |name| module_files(rel, name))
        })
        .collect();
    let (mut outside, mut tests) = (Counts::new(), Counts::new());
    for (rel, found) in &scans {
        let whole = under_tests(rel) || named.contains(rel) || found.test_file;
        for mark in &found.marks {
            let side = if whole || mark.test {
                &mut tests
            } else {
                &mut outside
            };
            side.entry(rel.clone())
                .or_default()
                .entry(mark.kind)
                .or_default()
                .push(mark.line);
        }
    }
    Ok((outside, tests))
}

/// The text of `page` between `marker` and the next `<!-- end -->`.
fn section<'a>(page: &'a str, marker: &str) -> &'a str {
    let start = page
        .find(marker)
        .unwrap_or_else(|| panic!("docs/security/unsafe.md has no `{marker}`"))
        + marker.len();
    let len = page[start..]
        .find("<!-- end -->")
        .unwrap_or_else(|| panic!("docs/security/unsafe.md: no `<!-- end -->` after `{marker}`"));
    &page[start..start + len]
}

/// A Markdown table row's cells, trimmed, backticks removed.
fn cells(line: &str) -> Vec<String> {
    let line = line.trim();
    let line = line.strip_prefix('|').unwrap_or(line);
    let line = line.strip_suffix('|').unwrap_or(line);
    line.split('|')
        .map(|cell| cell.trim().replace('`', ""))
        .collect()
}

/// The rows of the table after `marker`, its header held to `columns`.
fn table(page: &str, marker: &str, columns: &[&str]) -> Vec<Vec<String>> {
    let mut rows = section(page, marker)
        .lines()
        .filter(|line| line.trim_start().starts_with('|'))
        .map(cells);
    let header = rows
        .next()
        .unwrap_or_else(|| panic!("docs/security/unsafe.md: no table after `{marker}`"));
    assert_eq!(
        header, columns,
        "docs/security/unsafe.md: the columns of the table after `{marker}`"
    );
    rows.filter(|row| {
        !row.iter()
            .all(|cell| !cell.is_empty() && cell.chars().all(|c| matches!(c, '-' | ':')))
    })
    .inspect(|row| {
        assert!(
            row.len() >= columns.len(),
            "docs/security/unsafe.md: a row with too few cells after `{marker}`: {row:?}"
        )
    })
    .collect()
}

/// A table's rows as each file's counts, by the columns named.
fn table_counts(
    rows: &[Vec<String>],
    columns: &[&'static str],
    what: &str,
) -> BTreeMap<String, BTreeMap<&'static str, usize>> {
    let mut out = BTreeMap::new();
    for row in rows {
        let counts = columns
            .iter()
            .enumerate()
            .map(|(k, &kind)| {
                let cell = &row[k + 1];
                let n = cell.parse().unwrap_or_else(|_| {
                    panic!(
                        "docs/security/unsafe.md, {what}: {}: `{cell}` is no count",
                        row[0]
                    )
                });
                (kind, n)
            })
            .collect();
        let again = out.insert(row[0].clone(), counts);
        assert!(
            again.is_none(),
            "docs/security/unsafe.md, {what}: {} has two rows",
            row[0]
        );
    }
    out
}

/// Compare a table with the code, file by file and kind by kind, both
/// ways, adding a line to `problems` for each difference.
fn compare(
    what: &str,
    table: &BTreeMap<String, BTreeMap<&'static str, usize>>,
    code: &BTreeMap<String, BTreeMap<&'static str, Vec<usize>>>,
    problems: &mut Vec<String>,
) {
    let files: BTreeSet<&String> = table.keys().chain(code.keys()).collect();
    for file in files {
        let none = BTreeMap::new();
        let lines = code.get(file).unwrap_or(&none);
        let Some(said) = table.get(file) else {
            let found: Vec<String> = lines
                .iter()
                .map(|(kind, at)| format!("{kind} {} (lines {})", at.len(), list(at)))
                .collect();
            problems.push(format!(
                "{file}: no row {what}, the code has {}",
                found.join(", ")
            ));
            continue;
        };
        if lines.is_empty() {
            problems.push(format!("{file}: a row {what}, and the code has none there"));
            continue;
        }
        for (&kind, &n) in said {
            let at = lines.get(kind).map_or(&[][..], Vec::as_slice);
            if at.len() != n {
                problems.push(format!(
                    "{file}: {kind}, the table says {n}, the code has {} (lines {})",
                    at.len(),
                    list(at)
                ));
            }
        }
    }
}

fn list(lines: &[usize]) -> String {
    if lines.is_empty() {
        return "none".to_string();
    }
    lines
        .iter()
        .map(usize::to_string)
        .collect::<Vec<_>>()
        .join(", ")
}

/// The native sources under `crates/` and `std/`.
fn native_sources(root: &Path) -> BTreeSet<String> {
    let mut all = Vec::new();
    files(root, "crates", &mut all);
    files(root, "std", &mut all);
    all.into_iter()
        .filter(|f| {
            [".c", ".h", ".cc", ".cpp", ".S", ".s", ".asm"]
                .iter()
                .any(|ext| f.ends_with(ext))
        })
        .collect()
}

/// Each workspace member's library and binary roots, with its name:
/// `[lib]`'s `path` or `src/lib.rs`, each `[[bin]]`'s `path` or
/// `src/main.rs`, and `src/bin/*.rs`.
fn crate_roots(root: &Path) -> BTreeSet<(String, String)> {
    let workspace: toml_edit::DocumentMut = read(&root.join("Cargo.toml"))
        .parse()
        .expect("the root Cargo.toml parses");
    let members = workspace["workspace"]["members"]
        .as_array()
        .expect("[workspace] members");
    let mut dirs = Vec::new();
    for member in members {
        let member = member.as_str().expect("a member is a path");
        if let Some(parent) = member.strip_suffix("/*") {
            let mut all = Vec::new();
            files(root, parent, &mut all);
            dirs.extend(
                all.iter()
                    .filter_map(|f| f.strip_suffix("/Cargo.toml"))
                    .filter(|d| d.matches('/').count() == 1)
                    .map(str::to_string),
            );
        } else {
            dirs.push(member.to_string());
        }
    }
    let mut roots = BTreeSet::new();
    for dir in dirs {
        let manifest: toml_edit::DocumentMut = read(&root.join(&dir).join("Cargo.toml"))
            .parse()
            .unwrap_or_else(|e| panic!("{dir}/Cargo.toml: {e}"));
        let name = manifest["package"]["name"]
            .as_str()
            .expect("a package name")
            .to_string();
        let mut add = |path: &str| roots.insert((name.clone(), format!("{dir}/{path}")));
        let exists = |path: &str| root.join(&dir).join(path).is_file();
        match manifest.get("lib").and_then(|lib| lib.get("path")) {
            Some(path) => {
                add(path.as_str().expect("[lib] path"));
            }
            None if exists("src/lib.rs") => {
                add("src/lib.rs");
            }
            None => {}
        }
        match manifest.get("bin").and_then(|bin| bin.as_array_of_tables()) {
            Some(bins) => {
                for bin in bins {
                    add(bin
                        .get("path")
                        .and_then(|p| p.as_str())
                        .unwrap_or("src/main.rs"));
                }
            }
            None if exists("src/main.rs") => {
                add("src/main.rs");
            }
            None => {}
        }
        if let Ok(entries) = std::fs::read_dir(root.join(&dir).join("src/bin")) {
            for entry in entries {
                let file = entry.expect("src/bin").file_name();
                let file = file.to_string_lossy();
                if file.ends_with(".rs") {
                    add(&format!("src/bin/{file}"));
                }
            }
        }
    }
    roots
}

/// The level each inner attribute of `src` that names `unsafe_code` sets,
/// in order, joined by `, `; or `none`.
fn root_lint(src: &str) -> String {
    let b = blank(src);
    let levels: Vec<&str> = (0..b.len())
        .filter(|&i| b[i] == '#')
        .filter_map(|i| unsafe_code_level(&b, i))
        .filter(|&(_, inner)| inner)
        .map(|(level, _)| level)
        .collect();
    if levels.is_empty() {
        "none".to_string()
    } else {
        levels.join(", ")
    }
}

#[test]
fn every_unsafe_is_in_the_inventory() {
    let root = root();
    let page = read(&root.join("docs/security/unsafe.md"));
    let mut problems = Vec::new();

    let (outside, tests) = match scan_repository(&root) {
        Ok(counts) => counts,
        Err(unknown) => panic!(
            "forms of `unsafe` the scanner does not know; teach it (and \
             docs/security/unsafe.md) each:\n{}",
            unknown.join("\n")
        ),
    };

    let mut columns = vec!["file"];
    columns.extend(KINDS);
    columns.push("for");
    let rows = table(&page, "<!-- inventory: unsafe outside tests -->", &columns);
    let said = table_counts(&rows, &KINDS, "outside tests");
    compare("outside tests", &said, &outside, &mut problems);

    let test_kinds = ["unsafe", "extern {}", "transmute"];
    let mut columns = vec!["file"];
    columns.extend(test_kinds);
    let rows = table(&page, "<!-- inventory: unsafe in tests -->", &columns);
    let said = table_counts(&rows, &test_kinds, "in tests");
    let tests: Counts = tests
        .into_iter()
        .map(|(file, by_kind)| {
            let mut merged: BTreeMap<&'static str, Vec<usize>> = BTreeMap::new();
            for (kind, lines) in by_kind {
                let column = if KINDS[..FORMS].contains(&kind) {
                    "unsafe"
                } else {
                    kind
                };
                if test_kinds.contains(&column) {
                    merged.entry(column).or_default().extend(lines);
                }
            }
            for lines in merged.values_mut() {
                lines.sort_unstable();
            }
            (file, merged)
        })
        .filter(|(_, merged)| !merged.is_empty())
        .collect();
    compare("in tests", &said, &tests, &mut problems);

    let listed: BTreeSet<String> = section(&page, "<!-- inventory: native sources -->")
        .lines()
        .filter_map(|line| line.trim().strip_prefix("- "))
        .map(|item| match item.split('`').nth(1) {
            Some(path) => path.to_string(),
            None => item.trim().to_string(),
        })
        .collect();
    let found = native_sources(&root);
    for file in found.difference(&listed) {
        problems.push(format!("{file}: a native source not in the list"));
    }
    for file in listed.difference(&found) {
        problems.push(format!(
            "{file}: in the native sources' list, and not there"
        ));
    }

    let rows = table(
        &page,
        "<!-- inventory: crate lints -->",
        &["crate", "root", "lint", "why"],
    );
    let mut said = BTreeMap::new();
    for row in &rows {
        let again = said.insert((row[0].clone(), row[1].clone()), row[2].clone());
        assert!(
            again.is_none(),
            "docs/security/unsafe.md, crate lints: {} {} has two rows",
            row[0],
            row[1]
        );
    }
    let roots = crate_roots(&root);
    for (name, file) in &roots {
        let lint = root_lint(&read(&root.join(file)));
        match said.get(&(name.clone(), file.clone())) {
            None => problems.push(format!(
                "{name} ({file}): a root with no row in the crates' table, its lint {lint}"
            )),
            Some(want) if *want != lint => problems.push(format!(
                "{name} ({file}): the table says {want}, the root has {lint}"
            )),
            Some(_) => {}
        }
    }
    for (name, file) in said.keys() {
        if !roots.contains(&(name.clone(), file.clone())) {
            problems.push(format!(
                "{name} ({file}): a row in the crates' table, and no such root"
            ));
        }
    }

    assert!(
        problems.is_empty(),
        "the `unsafe` inventory differs from the code:\n{}\nupdate \
         docs/security/unsafe.md, with what the new `unsafe` is for",
        problems.join("\n")
    );
}

/// `nova-lexer` takes `logos` with its `forbid_unsafe` feature. Its derive
/// writes no `unsafe` for this grammar, so the crate's `forbid` builds
/// without it; the feature keeps `logos`'s own unchecked reads, which its
/// generic code would compile into the crate, out of it.
#[test]
fn nova_lexer_takes_logos_with_forbid_unsafe() {
    let file = "crates/nova-lexer/Cargo.toml";
    let manifest: toml_edit::DocumentMut = read(&root().join(file))
        .parse()
        .unwrap_or_else(|e| panic!("{file}: {e}"));
    let features: Vec<&str> = manifest["dependencies"]["logos"]
        .get("features")
        .and_then(|f| f.as_array())
        .map(|f| f.iter().filter_map(|v| v.as_str()).collect())
        .unwrap_or_default();
    assert!(
        features.contains(&"forbid_unsafe"),
        "{file}: the `logos` dependency must turn on `logos`'s `forbid_unsafe` \
         feature (it has {features:?}): it keeps `logos`'s unchecked reads \
         (`Source::slice_unchecked`, the token's `ManuallyDrop` take) out of the \
         code `nova-lexer` compiles from its grammar, so that the crate's \
         `#![forbid(unsafe_code)]` covers all of it; see docs/security/unsafe.md"
    );
}

/// The kinds, lines and test flags `scan` finds in `src`.
fn marks(src: &str) -> Vec<(&'static str, usize, bool)> {
    let found = scan("snippet.rs", src).unwrap_or_else(|e| panic!("{e}"));
    found
        .marks
        .iter()
        .map(|m| (m.kind, m.line, m.test))
        .collect()
}

#[test]
fn the_scanner_counts_no_unsafe_in_a_comment_or_a_literal() {
    let src = r###"// unsafe { a() }
/// unsafe fn b() {}
//! unsafe impl
/* one /* nested */ unsafe { c() } */
let s = "unsafe { d() } \" unsafe { e() }";
let t = b"unsafe { f() }";
let u = r#"a "quoted" unsafe { g() } "#;
let v = r##"# unsafe "# unsafe { h() }"##;
let w = br#"unsafe"#;
"###;
    assert_eq!(marks(src), []);
}

#[test]
fn the_scanner_tells_a_char_from_a_lifetime_and_keeps_lines() {
    let src = concat!(
        "let a = '{'; unsafe { a() }\n",
        "let q = '\"'; unsafe { b() }\n",
        "fn f<'a>(x: &'a u8) { unsafe { c() } }\n",
        "fn g() -> char { 'x' }\n",
        "let e = ['\\'', '\\\\', '\\x7f', '\\",
        "u{7f}']; unsafe { d() }\n",
        "let url = \"http://x\"; unsafe { e() }\n",
        "// a \"quote\n",
        "unsafe { f() }\n",
        "let s = \"two\n",
        "lines\"; unsafe { g() }\n",
    );
    assert_eq!(
        marks(src),
        [
            ("block", 1, false),
            ("block", 2, false),
            ("block", 3, false),
            ("block", 5, false),
            ("block", 6, false),
            ("block", 8, false),
            ("block", 10, false),
        ]
    );
}

#[test]
fn the_scanner_tells_each_kind() {
    let src = r#"unsafe { a() }
unsafe fn b() {}
pub unsafe extern "C" fn c() {}
type D = unsafe fn(u8);
type E = unsafe extern "C" fn();
unsafe impl Send for F {}
unsafe trait G {}
unsafe extern "C" { fn h(); }
#[no_mangle]
extern "C" { fn i(); }
extern { fn j(); }
let k: u32 = std::mem::transmute(l);
#[allow(unsafe_code)]
#![allow(dead_code, unsafe_code)]
#![deny(unsafe_code)]
fn is_unsafe(unsafe_code: u8) {}
"#;
    assert_eq!(
        marks(src),
        [
            ("block", 1, false),
            ("fn", 2, false),
            ("fn", 3, false),
            ("fn type", 4, false),
            ("fn type", 5, false),
            ("impl", 6, false),
            ("trait", 7, false),
            ("extern unsafe", 8, false),
            ("#[no_mangle]", 9, false),
            ("extern {}", 10, false),
            ("extern {}", 11, false),
            ("transmute", 12, false),
            ("allow(unsafe_code)", 13, false),
            ("allow(unsafe_code)", 14, false),
        ]
    );
}

#[test]
fn the_scanner_refuses_an_unsafe_it_does_not_know() {
    let err = scan("snippet.rs", "macro_rules! m {\n    () => { unsafe };\n}\n")
        .err()
        .expect("an `unsafe` followed by `}` is refused");
    assert!(err.starts_with("snippet.rs:2: "), "{err}");
}

#[test]
fn the_scanner_finds_test_code() {
    let src = r#"unsafe fn a() {}
#[cfg(test)]
mod tests {
    unsafe fn b() {}
    #[test]
    fn t() { unsafe { c() } }
}
#[test]
fn u() { let c = '}'; unsafe { d() } }
unsafe fn e() {}
#[cfg(test)]
mod more;
#[cfg(test)]
#[allow(dead_code)]
fn helper(x: [u8; 2]) { unsafe { f() } }
unsafe fn g() {}
"#;
    assert_eq!(
        marks(src),
        [
            ("fn", 1, false),
            ("fn", 4, true),
            ("block", 6, true),
            ("block", 9, true),
            ("fn", 10, false),
            ("block", 15, true),
            ("fn", 16, false),
        ]
    );
    let found = scan("snippet.rs", src).unwrap();
    assert_eq!(found.test_mods, ["more"]);
    assert!(!found.test_file);
    assert!(
        scan("x.rs", "#![cfg(test)]\nunsafe fn a() {}\n")
            .unwrap()
            .test_file
    );
}

#[test]
fn test_files_and_modules_are_found_by_their_paths() {
    assert!(under_tests("crates/nova-cli/tests/run_tests.rs"));
    assert!(under_tests("crates/nova-cli/tests/selfhost/fuzz.rs"));
    assert!(under_tests("crates/nova-lexer/benches/lex.rs"));
    assert!(!under_tests("crates/nova-runtime/src/net.rs"));
    assert!(!under_tests("crates/nova-cli/build_support.rs"));
    assert!(!under_tests("crates/nova-runtime/src/tests.rs"));
    assert!(!under_tests("std/lib.rs"));
    assert_eq!(
        module_files("crates/nova-typeck/src/check.rs", "std_tests"),
        [
            "crates/nova-typeck/src/check/std_tests.rs",
            "crates/nova-typeck/src/check/std_tests/mod.rs"
        ]
    );
    assert_eq!(
        module_files("crates/nova-mir/src/lib.rs", "tests"),
        [
            "crates/nova-mir/src/tests.rs",
            "crates/nova-mir/src/tests/mod.rs"
        ]
    );
}

#[test]
fn a_root_lint_is_read_from_its_inner_attributes() {
    assert_eq!(
        root_lint("//! Docs.\n\n// Why.\n#![forbid(unsafe_code)]\n\nmod a;\n"),
        "forbid"
    );
    assert_eq!(
        root_lint("#![deny(unsafe_code)]\n#[allow(unsafe_code)]\nfn f() {}\n"),
        "deny"
    );
    assert_eq!(root_lint("// #![forbid(unsafe_code)]\nmod a;\n"), "none");
    assert_eq!(
        root_lint("#![forbid(missing_docs)]\n#![warn(unsafe_code)]\n"),
        "warn"
    );
}
