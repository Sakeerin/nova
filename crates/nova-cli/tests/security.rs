//! The inventories (spec
//! `docs/superpowers/specs/2026-12-13-phase-6-6-hardening-design.md`
//! §3.2 to §3.5). The `unsafe` inventory: every `unsafe` in the
//! repository's Rust, found by a scanner blind to comments and literals,
//! file by file and kind by kind, against `docs/security/unsafe.md`'s
//! tables; every native source against its list; each crate root's
//! `unsafe_code` lint against its table of crates; and `nova-lexer`'s
//! `logos` feature. Every library's `missing_docs`, denied at its root
//! alone, with no empty or hidden doc (6.7a's spec, §3.5). Every code the
//! compiler emits against its page in the error index (6.7b's spec,
//! §3.5.2).
//! The dependency inventory:
//! `docs/security/dependencies.md`'s tables against `Cargo.lock`,
//! `deny.toml`'s licences and the VS Code extension's lock, and
//! `THIRD-PARTY-NOTICES` against the crates in `nova`. The workflows
//! (§3.8 to §3.12): read-only, every action pinned by its commit, and the
//! dependency check, the advisories and the attestations wired. The pages
//! (§3.1): every file, line and function the security pages cite. The files
//! are read when the tests run, never by `include_str!`, so packaging sees
//! nothing new; nothing here uses the network.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

const UNSAFE_MD: &str = "docs/security/unsafe.md";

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
    lexed(src).0
}

/// [`blank`]'s text, where each line comment (`//`, `///`, `//!`)
/// starts in it, and each string literal's span, plain, byte or raw, its
/// prefix and quotes included (6.7b spec §3.5.2).
fn lexed(src: &str) -> (Vec<char>, Vec<usize>, Vec<(usize, usize)>) {
    let s: Vec<char> = src.chars().collect();
    let mut out = s.clone();
    let mut line_comments = Vec::new();
    let mut literals = Vec::new();
    let at = |i: usize, pat: &str| {
        pat.chars()
            .enumerate()
            .all(|(k, c)| s.get(i + k) == Some(&c))
    };
    let mut i = 0;
    while i < s.len() {
        let start = i;
        if at(i, "//") {
            line_comments.push(i);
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
        } else if let Some(end) = raw_string(&s, i).or_else(|| string(&s, i)) {
            literals.push((i, end.min(s.len())));
            i = end;
        } else if let Some(end) = char_literal(&s, i) {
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
    (out, line_comments, literals)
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

/// The index of the first character of the line that holds `i`.
fn newline_before(s: &[char], i: usize) -> usize {
    s[..i].iter().rposition(|&c| c == '\n').map_or(0, |n| n + 1)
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
/// (or to its `;`, or, for a field or an argument, to the `}`, `)` or `]`
/// that closes its list); the modules a `#[cfg(test)] mod x;` names; and
/// whether the file is `#![cfg(test)]`, at its top, outside every `{`.
fn test_code(b: &[char]) -> (Vec<(usize, usize)>, Vec<String>, bool) {
    let (mut spans, mut mods, mut whole) = (Vec::new(), Vec::new(), false);
    for i in (0..b.len()).filter(|&i| b[i] == '#') {
        if tokens(b, i, &["#", "!", "[", "cfg", "(", "test", ")", "]"]).is_some() {
            let depth = |c: char| b[..i].iter().filter(|&&x| x == c).count();
            whole |= depth('{') == depth('}');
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
                ')' | ']' if depth == 0 => break,
                ')' | ']' => depth -= 1,
                '{' if depth == 0 => {
                    k = closing(b, k);
                    break;
                }
                ';' | '}' if depth == 0 => break,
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
/// sets for `lint` (`unsafe_code`, `missing_docs`), if it names that lint,
/// and whether the attribute is inner (`#![...]`).
fn lint_level(b: &[char], i: usize, lint: &str) -> Option<(&'static str, bool)> {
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
                .any(|named| named.trim() == lint)
                .then_some((level, inner));
        }
    }
    None
}

/// The levels (`allow`, `warn`, `deny`, `forbid`) an attribute at `i`
/// sets for `lint` under a condition, in order, if it is a `cfg_attr`,
/// inner or outer, whose attributes name that lint.
fn levels_under_a_condition(b: &[char], i: usize, lint: &str) -> Vec<&'static str> {
    let Some(j) = tokens(b, i, &["#", "!", "["]).or_else(|| tokens(b, i, &["#", "["])) else {
        return Vec::new();
    };
    let Some(open) = tokens(b, j, &["cfg_attr", "("]) else {
        return Vec::new();
    };
    let mut levels = Vec::new();
    for k in (open..closing(b, open - 1)).filter(|&k| is_ident(b[k]) && !is_ident(b[k - 1])) {
        for level in ["allow", "warn", "deny", "forbid"] {
            if let Some(at) = tokens(b, k, &[level, "("]) {
                let lints: String = b[at..closing(b, at - 1)].iter().collect();
                if lints.split(',').any(|named| named.trim() == lint) {
                    levels.push(level);
                }
            }
        }
    }
    levels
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
            if tokens(&b, i, &["#", "[", "no_mangle", "]"]).is_some()
                || tokens(&b, i, &["#", "[", "export_name", "="]).is_some()
                || tokens(&b, i, &["#", "[", "link_section", "="]).is_some()
            {
                mark("#[no_mangle]", i);
            }
            if matches!(lint_level(&b, i, "unsafe_code"), Some(("allow", _)))
                || levels_under_a_condition(&b, i, "unsafe_code").contains(&"allow")
            {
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

/// The text of `page` (the file `path`) between `marker` and the next
/// `<!-- end -->`.
fn section<'a>(path: &str, page: &'a str, marker: &str) -> &'a str {
    let start = page
        .find(marker)
        .unwrap_or_else(|| panic!("{path} has no `{marker}`"))
        + marker.len();
    let len = page[start..]
        .find("<!-- end -->")
        .unwrap_or_else(|| panic!("{path}: no `<!-- end -->` after `{marker}`"));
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

/// The rows of the table after `marker` in `page` (the file `path`), its
/// header held to `columns`.
fn table(path: &str, page: &str, marker: &str, columns: &[&str]) -> Vec<Vec<String>> {
    let mut rows = section(path, page, marker)
        .lines()
        .filter(|line| line.trim_start().starts_with('|'))
        .map(cells);
    let header = rows
        .next()
        .unwrap_or_else(|| panic!("{path}: no table after `{marker}`"));
    assert_eq!(
        header, columns,
        "{path}: the columns of the table after `{marker}`"
    );
    rows.filter(|row| {
        !row.iter()
            .all(|cell| !cell.is_empty() && cell.chars().all(|c| matches!(c, '-' | ':')))
    })
    .inspect(|row| {
        assert!(
            row.len() >= columns.len(),
            "{path}: a row with too few cells after `{marker}`: {row:?}"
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

/// What a crate root builds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Kind {
    Library,
    Binary,
}

/// Each workspace member's library and binary roots, with its name and
/// kind: `[lib]`'s `path` or `src/lib.rs`, a library; each `[[bin]]`'s
/// `path` or `src/main.rs`, and `src/bin/*.rs`, a binary.
fn crate_roots(root: &Path) -> BTreeSet<(String, String, Kind)> {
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
        let mut add =
            |path: &str, kind| roots.insert((name.clone(), format!("{dir}/{path}"), kind));
        let exists = |path: &str| root.join(&dir).join(path).is_file();
        match manifest.get("lib").and_then(|lib| lib.get("path")) {
            Some(path) => {
                add(path.as_str().expect("[lib] path"), Kind::Library);
            }
            None if exists("src/lib.rs") => {
                add("src/lib.rs", Kind::Library);
            }
            None => {}
        }
        match manifest.get("bin").and_then(|bin| bin.as_array_of_tables()) {
            Some(bins) => {
                for bin in bins {
                    add(
                        bin.get("path")
                            .and_then(|p| p.as_str())
                            .unwrap_or("src/main.rs"),
                        Kind::Binary,
                    );
                }
            }
            None if exists("src/main.rs") => {
                add("src/main.rs", Kind::Binary);
            }
            None => {}
        }
        if let Ok(entries) = std::fs::read_dir(root.join(&dir).join("src/bin")) {
            for entry in entries {
                let file = entry.expect("src/bin").file_name();
                let file = file.to_string_lossy();
                if file.ends_with(".rs") {
                    add(&format!("src/bin/{file}"), Kind::Binary);
                }
            }
        }
    }
    roots
}

/// The level each inner attribute of `src` that names `lint` sets, in
/// order, joined by `, `; or `none`.
fn root_lint(src: &str, lint: &str) -> String {
    let b = blank(src);
    let levels: Vec<&str> = (0..b.len())
        .filter(|&i| b[i] == '#')
        .filter_map(|i| lint_level(&b, i, lint))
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
    let page = read(&root.join(UNSAFE_MD));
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
    let rows = table(
        UNSAFE_MD,
        &page,
        "<!-- inventory: unsafe outside tests -->",
        &columns,
    );
    let said = table_counts(&rows, &KINDS, "outside tests");
    compare("outside tests", &said, &outside, &mut problems);

    let test_kinds = ["unsafe", "extern {}", "transmute"];
    let mut columns = vec!["file"];
    columns.extend(test_kinds);
    let rows = table(
        UNSAFE_MD,
        &page,
        "<!-- inventory: unsafe in tests -->",
        &columns,
    );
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

    let listed: BTreeSet<String> = section(UNSAFE_MD, &page, "<!-- inventory: native sources -->")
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
        UNSAFE_MD,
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
    let roots: BTreeSet<(String, String)> = crate_roots(&root)
        .into_iter()
        .map(|(name, file, _)| (name, file))
        .collect();
    for (name, file) in &roots {
        let lint = root_lint(&read(&root.join(file)), "unsafe_code");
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

/// What in the file `rel` (text `src`), outside its test code, names
/// `missing_docs` or slips past it, each as `rel:line: what`: a level,
/// inner or outer, or a `cfg_attr` that sets one; an empty doc, a run of
/// `///` lines on their own that hold only whitespace, or `#[doc = ""]`;
/// and `#[doc(hidden)]`, which the lint does not read past; and either of
/// the last two under a `cfg_attr`. The root's own inner attributes are
/// rule 1's, and left out when `root` is set.
fn missing_docs_attributes(rel: &str, src: &str, root: bool) -> Vec<String> {
    let (b, line_comments, _) = lexed(src);
    let s: Vec<char> = src.chars().collect();
    let (spans, _, _) = test_code(&b);
    let newlines: Vec<usize> = (0..b.len()).filter(|&i| b[i] == '\n').collect();
    let line = |i: usize| newlines.partition_point(|&n| n < i) + 1;
    let in_tests = |i: usize| spans.iter().any(|&(start, end)| start <= i && i < end);
    let mut found = Vec::new();
    // `///` lines on their own, outside test code, by line: whether each
    // holds only whitespace. A run of them all blank is an empty doc.
    let mut docs: Vec<(usize, bool)> = line_comments
        .iter()
        .filter(|&&i| s[i..].starts_with(&['/', '/', '/']) && s.get(i + 3) != Some(&'/'))
        .filter(|&&i| (newline_before(&s, i)..i).all(|k| s[k].is_whitespace()) && !in_tests(i))
        .map(|&i| {
            let end = s[i..]
                .iter()
                .position(|&c| c == '\n')
                .map_or(s.len(), |n| i + n);
            (line(i), s[i + 3..end].iter().all(|c| c.is_whitespace()))
        })
        .collect();
    docs.push((usize::MAX, false));
    let mut run_start = 0;
    for k in 1..docs.len() {
        if docs[k].0 != docs[k - 1].0 + 1 {
            if docs[run_start..k].iter().all(|&(_, empty)| empty) {
                found.push(format!("{rel}:{}: an empty doc comment", docs[run_start].0));
            }
            run_start = k;
        }
    }
    for i in (0..b.len()).filter(|&i| b[i] == '#') {
        if in_tests(i) {
            continue;
        }
        if let Some(j) = tokens(&b, i, &["#", "[", "doc", "="]) {
            let at = skip_ws(&s, j);
            if let Some(end) = string(&s, at) {
                if s[at + 1..end - 1].iter().all(|c| c.is_whitespace()) {
                    found.push(format!("{rel}:{}: #[doc = \"\"], an empty doc", line(i)));
                }
            }
        }
        let inner = tokens(&b, i, &["#", "!", "["]);
        if let Some(open) = inner
            .or_else(|| tokens(&b, i, &["#", "["]))
            .and_then(|j| tokens(&b, j, &["doc", "("]))
        {
            let words: String = b[open..closing(&b, open - 1)].iter().collect();
            if words.split(',').any(|word| word.trim() == "hidden") {
                let bang = if inner.is_some() { "!" } else { "" };
                found.push(format!(
                    "{rel}:{}: #{bang}[doc(hidden)], which hides an item from missing_docs",
                    line(i)
                ));
            }
        }
        // The same two under a `cfg_attr`, inner or outer, at any depth.
        if let Some(open) = inner
            .or_else(|| tokens(&b, i, &["#", "["]))
            .and_then(|j| tokens(&b, j, &["cfg_attr", "("]))
        {
            let starts =
                (open..closing(&b, open - 1)).filter(|&k| is_ident(b[k]) && !is_ident(b[k - 1]));
            for k in starts {
                if let Some(at) = tokens(&b, k, &["doc", "("]) {
                    let words: String = b[at..closing(&b, at - 1)].iter().collect();
                    if words.split(',').any(|word| word.trim() == "hidden") {
                        found.push(format!(
                            "{rel}:{}: a cfg_attr sets doc(hidden), which hides an item from \
                             missing_docs",
                            line(i)
                        ));
                    }
                }
                if let Some(j) = tokens(&b, k, &["doc", "="]) {
                    let at = skip_ws(&s, j);
                    if let Some(end) = string(&s, at) {
                        if s[at + 1..end - 1].iter().all(|c| c.is_whitespace()) {
                            found.push(format!(
                                "{rel}:{}: a cfg_attr sets doc = \"\", an empty doc",
                                line(i)
                            ));
                        }
                    }
                }
            }
        }
        match lint_level(&b, i, "missing_docs") {
            Some((_, true)) if root => {}
            Some((level, inner)) => {
                let bang = if inner { "!" } else { "" };
                found.push(format!("{rel}:{}: #{bang}[{level}(missing_docs)]", line(i)));
            }
            None => {
                for level in levels_under_a_condition(&b, i, "missing_docs") {
                    found.push(format!(
                        "{rel}:{}: a cfg_attr sets missing_docs to {level}",
                        line(i)
                    ));
                }
            }
        }
    }
    found
}

/// Every library denies `missing_docs` at its root, and nothing else in
/// its sources names the lint (spec
/// `docs/superpowers/specs/2026-12-19-phase-6-7a-missing-docs-design.md`
/// §3.5). Rule 1: each library root's inner attributes naming the lint
/// are exactly `deny`. Rule 2: no other attribute in the `.rs` files
/// under the root's directory, test code aside as the `unsafe` scan finds
/// it, names it: no `allow`, `warn` or `forbid` on an item or a module,
/// and no `cfg_attr` that sets it, at any level. Nor is a doc there empty,
/// or an item hidden by `#[doc(hidden)]`, either under a `cfg_attr` too:
/// the lint takes either as documented (ADR 0070). The binaries are not
/// read.
#[test]
fn every_library_denies_missing_docs() {
    let root = root();
    let mut problems = Vec::new();
    let libraries: Vec<(String, String)> = crate_roots(&root)
        .into_iter()
        .filter(|&(_, _, kind)| kind == Kind::Library)
        .map(|(name, file, _)| (name, file))
        .collect();
    assert!(!libraries.is_empty(), "no library found in the workspace");
    for (name, file) in &libraries {
        let lint = root_lint(&read(&root.join(file)), "missing_docs");
        if lint != "deny" {
            problems.push(format!(
                "{name} ({file}): the root's missing_docs is {lint}; a library has \
                 `#![deny(missing_docs)]`, and no other level"
            ));
        }

        let dir = file.rsplit_once('/').map_or("", |(dir, _)| dir);
        let mut all = Vec::new();
        files(&root, dir, &mut all);
        let sources: Vec<(String, String)> = all
            .into_iter()
            .filter(|rel| rel.ends_with(".rs") && !under_tests(rel))
            .map(|rel| {
                let src = read(&root.join(&rel));
                (rel, src)
            })
            .collect();
        let named: BTreeSet<String> = sources
            .iter()
            .flat_map(|(rel, src)| {
                test_code(&blank(src))
                    .1
                    .into_iter()
                    .flat_map(move |m| module_files(rel, &m))
            })
            .collect();
        for (rel, src) in &sources {
            if named.contains(rel) || test_code(&blank(src)).2 {
                continue;
            }
            problems.extend(missing_docs_attributes(rel, src, rel == file));
        }
    }
    assert!(
        problems.is_empty(),
        "a library that does not deny missing_docs, an attribute that \
         names it beside the root's, or an empty or hidden doc:\n{}\nevery \
         public item of a library has a doc comment (ADR 0070)",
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

// The error index's inventory (6.7b spec §3.5.2): every code a string
// literal in `crates/*/src` names, outside comments and test code, has a
// page in `docs/errors/`, and every page's code is emitted or the page
// says it is retired.

const ERRORS: &str = "docs/errors";

/// The emitted codes whose pages are still to come, sorted (6.7b spec
/// §3.5.2, §7): a code here has no page yet, and is emitted. The pages'
/// commits shorten the list; the last removes it.
const NOT_YET: &[&str] = &[
    "E0001", "E0002", "E0004", "E0010", "E0011", "E0012", "E0013", "E0014", "E0015", "E0016",
    "E0020", "E0021", "E0022", "E0060", "E0070", "E0071", "E0072", "E0073", "E0074", "E0075",
    "E0076", "E0077", "E0078", "E0079", "E0080", "E0081", "E0082", "E0083", "E0084", "E0085",
    "E0086", "E0087", "E0089", "E0090", "E0091", "E0092", "E0093", "E0094", "E0095", "E0096",
    "E0097", "E0098", "E0099", "E0100", "E0101", "E0102", "E0103", "E0104", "E0105", "E0106",
    "E0107", "E0403", "E0601", "E0900", "E0902", "L0001", "M0001", "M0002", "M0003", "M0004",
    "M0005", "M0006", "M0007", "M0008", "M0009", "M0010", "M0011", "M0012", "M0013", "M0014",
    "M0015", "M0016", "M0017", "P0001", "P0002",
];

/// Whether `text` has an error code's form: `E`, `M`, `P`, `L` or `W`,
/// then four digits.
fn is_code(text: &str) -> bool {
    let b = text.as_bytes();
    b.len() == 5 && b"EMPLW".contains(&b[0]) && b[1..].iter().all(u8::is_ascii_digit)
}

/// The codes the Rust source `src` names, each with its line: its string
/// literals, plain or raw, outside comments and test code, whose text is
/// exactly a code.
fn codes_in(src: &str) -> Vec<(String, usize)> {
    let (b, _, literals) = lexed(src);
    let (spans, _, whole) = test_code(&b);
    if whole {
        return Vec::new();
    }
    let s: Vec<char> = src.chars().collect();
    let newlines: Vec<usize> = (0..s.len()).filter(|&i| s[i] == '\n').collect();
    let line = |i: usize| newlines.partition_point(|&n| n < i) + 1;
    let mut found = Vec::new();
    for (start, end) in literals {
        if spans.iter().any(|&(a, z)| a <= start && start < z) {
            continue;
        }
        let literal: String = s[start..end].iter().collect();
        let Some(open) = literal.find('"') else {
            continue;
        };
        if !matches!(literal[..open].trim_end_matches('#'), "" | "r") {
            continue;
        }
        let text = literal[open + 1..].trim_end_matches('#');
        if let Some(code) = text.strip_suffix('"').filter(|t| is_code(t)) {
            found.push((code.to_string(), line(start)));
        }
    }
    found
}

/// Every code named in `crates/*/src`'s `.rs` files, test files aside as
/// the `unsafe` scan finds them, each with its first site, `file:line`.
fn emitted_codes(root: &Path) -> BTreeMap<String, String> {
    let mut all = Vec::new();
    files(root, "crates", &mut all);
    let sources: Vec<(String, String)> = all
        .into_iter()
        .filter(|rel| rel.ends_with(".rs") && rel.split('/').nth(2) == Some("src"))
        .map(|rel| {
            let src = read(&root.join(&rel));
            (rel, src)
        })
        .collect();
    let named: BTreeSet<String> = sources
        .iter()
        .flat_map(|(rel, src)| {
            test_code(&blank(src))
                .1
                .into_iter()
                .flat_map(move |m| module_files(rel, &m))
        })
        .collect();
    let mut codes = BTreeMap::new();
    for (rel, src) in sources.iter().filter(|(rel, _)| !named.contains(rel)) {
        for (code, line) in codes_in(src) {
            codes.entry(code).or_insert_with(|| format!("{rel}:{line}"));
        }
    }
    codes
}

/// Each page in `docs/errors/` but `README.md`, by its file's stem, and
/// whether its status line says it is retired.
fn error_pages(root: &Path) -> BTreeMap<String, bool> {
    let mut all = Vec::new();
    if root.join(ERRORS).is_dir() {
        files(root, ERRORS, &mut all);
    }
    all.iter()
        .filter_map(|rel| rel.strip_prefix(&format!("{ERRORS}/")))
        .filter(|name| *name != "README.md")
        .map(|name| {
            let text = read(&root.join(ERRORS).join(name));
            let status = text.lines().skip(1).find(|l| !l.trim().is_empty());
            let retired = status.is_some_and(|l| l.starts_with("**Retired.**"));
            (name.trim_end_matches(".md").to_string(), retired)
        })
        .collect()
}

#[test]
fn the_code_scan_reads_literals_outside_comments_and_tests() {
    // 6.7b spec §3.5.2's unit.
    let src = [
        "fn a() { d(\"E0010\"); let r = r\"M0003\"; let h = r#\"P0002\"#; }",
        "// d(\"E0011\")",
        "/* d(\"E0012\") */ fn b() {}",
        "fn c() { x(\"E00100\"); x(\"E0010 \"); x(\"e0010\"); x(b\"E0013\"); }",
        "#[cfg(test)]",
        "mod tests { fn t() { x(\"E0014\") } }",
        "#[test]",
        "fn t() { x(\"E0015\") }",
        "fn e() { x(\"L0001\"); let c = '\"'; x(\"W0000\") }",
    ]
    .join("\n");
    let codes: Vec<(String, usize)> = codes_in(&src);
    let want: Vec<(String, usize)> = [
        ("E0010", 1),
        ("M0003", 1),
        ("P0002", 1),
        ("L0001", 9),
        ("W0000", 9),
    ]
    .iter()
    .map(|&(c, l)| (c.to_string(), l))
    .collect();
    assert_eq!(codes, want);
    assert!(codes_in("#![cfg(test)]\nfn f() { x(\"E0010\") }\n").is_empty());
}

/// Every code emitted outside tests has a page in `docs/errors/`, and
/// every page's code is emitted, or the page says it is retired (6.7b
/// spec §3.5.2; `docs/stability.md`'s retired codes). Rule 1: a scanned
/// code has a page. Rule 2: a page that is not retired names a scanned
/// code; a retired one names none. `NOT_YET` holds the codes whose pages
/// are still to come.
#[test]
fn every_emitted_code_has_a_page_and_every_page_a_code() {
    let root = root();
    let emitted = emitted_codes(&root);
    let pages = error_pages(&root);
    let mut problems = Vec::new();
    let mut sorted = NOT_YET.to_vec();
    sorted.sort_unstable();
    sorted.dedup();
    if sorted != NOT_YET {
        problems.push("NOT_YET is not sorted, or holds a code twice".to_string());
    }
    for code in NOT_YET {
        if pages.contains_key(*code) {
            problems.push(format!(
                "{ERRORS}/{code}.md exists; take {code} off NOT_YET"
            ));
        }
        if !emitted.contains_key(*code) {
            problems.push(format!("{code} is on NOT_YET but is not emitted"));
        }
    }
    for (code, site) in &emitted {
        if !pages.contains_key(code) && !NOT_YET.contains(&code.as_str()) {
            problems.push(format!(
                "{code} is emitted at {site} but {ERRORS}/{code}.md is missing"
            ));
        }
    }
    for (code, &retired) in &pages {
        if !is_code(code) {
            problems.push(format!("{ERRORS}/{code}.md: its name is not a code"));
        } else if let (true, Some(site)) = (retired, emitted.get(code)) {
            problems.push(format!(
                "{ERRORS}/{code}.md is retired, but {code} is emitted at {site}"
            ));
        } else if !retired && !emitted.contains_key(code) {
            problems.push(format!(
                "{ERRORS}/{code}.md: {code} is not emitted; mark it retired"
            ));
        }
    }
    assert!(
        problems.is_empty(),
        "the error index and the codes the compiler emits disagree:\n{}\na new \
         code needs its page in docs/errors/, and a code no longer emitted keeps its \
         page, marked retired (6.7b spec §3.5.2)",
        problems.join("\n")
    );
}

// The dependency inventory (spec §3.4, §3.5):
// `docs/security/dependencies.md`'s tables against `Cargo.lock`,
// `deny.toml` and the VS Code extension's lock, and `THIRD-PARTY-NOTICES`
// against the table. Where each package goes needs `cargo tree`, so every
// package's manifest: that half is `.github/scripts/inventory.sh
// --check`'s, in CI.

const DEPENDENCIES_MD: &str = "docs/security/dependencies.md";
const NOTICES: &str = "THIRD-PARTY-NOTICES";
const CRATES_IO: &str = "registry+https://github.com/rust-lang/crates.io-index";
const CRATE_COLUMNS: [&str; 6] = [
    "crate",
    "version",
    "licence",
    "where",
    "runtime",
    "playground",
];
/// Where a crates.io package goes, as the script sorts them: the first
/// that reaches it.
const WHERE: [&str; 5] = ["nova", "build", "other", "dev", "none"];
const RUN_THE_SCRIPT: &str = "run .github/scripts/inventory.sh";

/// A licence expression: SPDX's, with the old `/` read as `OR`, as
/// cargo-deny reads it; `A WITH B` one licence.
#[derive(Debug, PartialEq)]
enum Licence {
    Id(String),
    And(Box<Licence>, Box<Licence>),
    Or(Box<Licence>, Box<Licence>),
}

impl Licence {
    fn read(expr: &str) -> Result<Licence, String> {
        let spaced = expr
            .replace('/', " OR ")
            .replace('(', " ( ")
            .replace(')', " ) ");
        let words: Vec<&str> = spaced.split_whitespace().collect();
        let mut at = 0;
        let read = Licence::any(&words, &mut at).map_err(|e| format!("`{expr}`: {e}"))?;
        match words.get(at) {
            None => Ok(read),
            Some(word) => Err(format!("`{expr}`: `{word}` after the whole expression")),
        }
    }

    fn any(words: &[&str], at: &mut usize) -> Result<Licence, String> {
        let mut read = Licence::all(words, at)?;
        while words.get(*at) == Some(&"OR") {
            *at += 1;
            read = Licence::Or(Box::new(read), Box::new(Licence::all(words, at)?));
        }
        Ok(read)
    }

    fn all(words: &[&str], at: &mut usize) -> Result<Licence, String> {
        let mut read = Licence::one(words, at)?;
        while words.get(*at) == Some(&"AND") {
            *at += 1;
            read = Licence::And(Box::new(read), Box::new(Licence::one(words, at)?));
        }
        Ok(read)
    }

    fn one(words: &[&str], at: &mut usize) -> Result<Licence, String> {
        match words.get(*at) {
            Some(&"(") => {
                *at += 1;
                let read = Licence::any(words, at)?;
                if words.get(*at) != Some(&")") {
                    return Err("a `(` not closed".to_string());
                }
                *at += 1;
                Ok(read)
            }
            Some(&id) if !matches!(id, "AND" | "OR" | "WITH" | ")") => {
                *at += 1;
                if words.get(*at) != Some(&"WITH") {
                    return Ok(Licence::Id(id.to_string()));
                }
                let exception = words.get(*at + 1).ok_or("`WITH` and no exception")?;
                *at += 2;
                Ok(Licence::Id(format!("{id} WITH {exception}")))
            }
            Some(word) => Err(format!("`{word}` where a licence should be")),
            None => Err("a licence missing at the end".to_string()),
        }
    }

    fn allowed_by(&self, allowed: &BTreeSet<String>) -> bool {
        match self {
            Licence::Id(id) => allowed.contains(id),
            Licence::And(a, b) => a.allowed_by(allowed) && b.allowed_by(allowed),
            Licence::Or(a, b) => a.allowed_by(allowed) || b.allowed_by(allowed),
        }
    }
}

/// `deny.toml`'s `[licenses]`: the allow-list, and each exception's crate
/// and the licences it allows that crate alone.
fn deny_licences(root: &Path) -> (BTreeSet<String>, Vec<(String, BTreeSet<String>)>) {
    let deny: toml_edit::DocumentMut = read(&root.join("deny.toml"))
        .parse()
        .unwrap_or_else(|e| panic!("deny.toml: {e}"));
    let licenses = deny
        .get("licenses")
        .and_then(|item| item.as_table())
        .expect("deny.toml has no [licenses]");
    let strings = |value: Option<&toml_edit::Value>, what: &str| -> BTreeSet<String> {
        value
            .and_then(|v| v.as_array())
            .unwrap_or_else(|| panic!("deny.toml: {what} is no array"))
            .iter()
            .map(|v| {
                v.as_str()
                    .unwrap_or_else(|| panic!("deny.toml: {what} holds a value that is no string"))
                    .to_string()
            })
            .collect()
    };
    let allow = strings(
        licenses.get("allow").and_then(|item| item.as_value()),
        "[licenses] allow",
    );
    let mut exceptions = Vec::new();
    if let Some(item) = licenses.get("exceptions") {
        let list = item
            .as_array()
            .expect("deny.toml: [licenses] exceptions is no array of inline tables");
        for exception in list {
            let exception = exception
                .as_inline_table()
                .expect("deny.toml: an exception is no inline table");
            let krate = exception
                .get("crate")
                .and_then(|v| v.as_str())
                .expect("deny.toml: an exception names no `crate`");
            let krate = krate.split('@').next().unwrap_or(krate).to_string();
            let allowed = strings(exception.get("allow"), "an exception's allow");
            exceptions.push((krate, allowed));
        }
    }
    (allow, exceptions)
}

/// The crates table's rows, by crate and version: licence, where, runtime,
/// playground.
fn inventory_rows(page: &str) -> BTreeMap<(String, String), [String; 4]> {
    let mut rows = BTreeMap::new();
    for row in table(
        DEPENDENCIES_MD,
        page,
        "<!-- inventory: crates -->",
        &CRATE_COLUMNS,
    ) {
        let again = rows.insert(
            (row[0].clone(), row[1].clone()),
            [
                row[2].clone(),
                row[3].clone(),
                row[4].clone(),
                row[5].clone(),
            ],
        );
        assert!(
            again.is_none(),
            "{DEPENDENCIES_MD}: {} {} has two rows; {RUN_THE_SCRIPT}",
            row[0],
            row[1]
        );
    }
    rows
}

/// A summary table's rows: its first cell, and its counts.
fn summary(page: &str, marker: &str, columns: &[&str]) -> BTreeMap<String, Vec<usize>> {
    let mut out = BTreeMap::new();
    for row in table(DEPENDENCIES_MD, page, marker, columns) {
        let counts = row[1..columns.len()]
            .iter()
            .filter(|cell| cell.chars().all(|c| c.is_ascii_digit()) && !cell.is_empty())
            .map(|cell| cell.parse().expect("digits"))
            .collect();
        out.insert(row[0].clone(), counts);
    }
    out
}

/// A line for each row of a summary whose counts are not the table's.
fn summary_differences(
    what: &str,
    said: &BTreeMap<String, Vec<usize>>,
    counted: &BTreeMap<String, Vec<usize>>,
    problems: &mut Vec<String>,
) {
    let keys: BTreeSet<&String> = said.keys().chain(counted.keys()).collect();
    for key in keys {
        let (says, counts) = (said.get(key), counted.get(key));
        if says != counts {
            let show =
                |v: Option<&Vec<usize>>| v.map_or("nothing".to_string(), |v| format!("{v:?}"));
            problems.push(format!(
                "the summary by {what}: `{key}` says {}, the table counts {}",
                show(says),
                show(counts)
            ));
        }
    }
}

#[test]
fn the_dependency_inventory_matches_the_lock() {
    let root = root();
    let page = read(&root.join(DEPENDENCIES_MD));
    let mut problems = Vec::new();

    // 1. The table's packages are the lock's crates.io packages, each
    //    once; the lock has no other source but the workspace's members.
    let members: BTreeSet<String> = crate_roots(&root)
        .into_iter()
        .map(|(name, _, _)| name)
        .collect();
    let lock: toml_edit::DocumentMut = read(&root.join("Cargo.lock"))
        .parse()
        .unwrap_or_else(|e| panic!("Cargo.lock: {e}"));
    let mut locked = BTreeSet::new();
    for package in lock["package"]
        .as_array_of_tables()
        .expect("Cargo.lock has [[package]]s")
    {
        let field = |key: &str| package.get(key).and_then(|v| v.as_str());
        let (name, version) = (
            field("name").expect("a package's name").to_string(),
            field("version").expect("a package's version").to_string(),
        );
        match field("source") {
            Some(CRATES_IO) => {
                if !locked.insert((name.clone(), version.clone())) {
                    problems.push(format!("Cargo.lock: {name} {version} twice"));
                }
            }
            None if members.contains(&name) => {}
            None => problems.push(format!(
                "Cargo.lock: {name} {version} has no source and is no workspace member"
            )),
            Some(source) => problems.push(format!(
                "Cargo.lock: {name} {version} is from {source}, not crates.io"
            )),
        }
    }
    let rows = inventory_rows(&page);
    for (name, version) in locked.iter().filter(|key| !rows.contains_key(*key)) {
        problems.push(format!("{name} {version}: in Cargo.lock, and no row"));
    }
    for (name, version) in rows.keys().filter(|key| !locked.contains(*key)) {
        problems.push(format!("{name} {version}: a row, and not in Cargo.lock"));
    }
    for ((name, version), [_, place, runtime, playground]) in &rows {
        if !WHERE.contains(&place.as_str()) {
            problems.push(format!(
                "{name} {version}: where `{place}`, not one of {WHERE:?}"
            ));
        }
        for (column, cell) in [("runtime", runtime), ("playground", playground)] {
            if cell != "yes" && cell != "no" {
                problems.push(format!(
                    "{name} {version}: {column} `{cell}`, not yes or no"
                ));
            } else if cell == "yes" && place != "nova" {
                problems.push(format!(
                    "{name} {version}: in the {column} and not in `nova`, where both are"
                ));
            }
        }
    }

    // 2. Each row's licence is allowed by deny.toml, or by its crate's
    //    exception; each exception serves a row that needs it.
    let (allow, exceptions) = deny_licences(&root);
    for ((name, version), [licence, ..]) in &rows {
        let mut allowed = allow.clone();
        for (krate, extra) in &exceptions {
            if krate == name {
                allowed.extend(extra.iter().cloned());
            }
        }
        match Licence::read(licence) {
            Ok(read) if read.allowed_by(&allowed) => {}
            Ok(_) => problems.push(format!(
                "{name} {version}: its licence `{licence}` is not allowed by deny.toml's \
                 allow-list or an exception for the crate"
            )),
            Err(e) => problems.push(format!("{name} {version}: its licence {e}")),
        }
    }
    for (krate, extra) in &exceptions {
        let mut with = allow.clone();
        with.extend(extra.iter().cloned());
        let serves = rows.iter().any(|((name, _), [licence, ..])| {
            name == krate
                && Licence::read(licence)
                    .map(|read| !read.allowed_by(&allow) && read.allowed_by(&with))
                    .unwrap_or(false)
        });
        if !serves {
            problems.push(format!(
                "deny.toml: the exception for {krate} ({extra:?}) serves no row of the table"
            ));
        }
    }

    // 3. The npm table is what the .vsix ships: package-lock.json's
    //    packages but the root and those marked `dev`.
    let npm: serde_json::Value =
        serde_json::from_str(&read(&root.join("tools/vscode-nova/package-lock.json")))
            .expect("tools/vscode-nova/package-lock.json parses");
    let shipped: BTreeSet<(String, String, String)> = npm["packages"]
        .as_object()
        .expect("package-lock.json has `packages`")
        .iter()
        .filter(|(path, package)| !path.is_empty() && package["dev"] != serde_json::json!(true))
        .map(|(path, package)| {
            let name = path.rsplit("node_modules/").next().unwrap_or(path);
            let text = |key: &str| package[key].as_str().unwrap_or("").to_string();
            (name.to_string(), text("version"), text("license"))
        })
        .collect();
    let listed: BTreeSet<(String, String, String)> = table(
        DEPENDENCIES_MD,
        &page,
        "<!-- inventory: npm -->",
        &["package", "version", "licence"],
    )
    .into_iter()
    .map(|row| (row[0].clone(), row[1].clone(), row[2].clone()))
    .collect();
    for (name, version, licence) in shipped.difference(&listed) {
        problems.push(format!(
            "npm: {name} {version} ({licence}) ships in the .vsix, and has no row"
        ));
    }
    for (name, version, licence) in listed.difference(&shipped) {
        problems.push(format!(
            "npm: {name} {version} ({licence}): a row, and not what the .vsix ships"
        ));
    }

    // 4. The summaries count the table.
    let mut counts: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    let mut count = |key: &str| counts.entry(key.to_string()).or_insert_with(|| vec![0])[0] += 1;
    for [_, place, runtime, playground] in rows.values() {
        count(place);
        count("all");
        if runtime == "yes" {
            count("runtime");
        }
        if playground == "yes" {
            count("playground");
        }
    }
    for key in WHERE.iter().chain(&["runtime", "playground"]) {
        counts.entry(key.to_string()).or_insert_with(|| vec![0]);
    }
    let said = summary(
        &page,
        "<!-- inventory: where -->",
        &["where", "crates", "what it is"],
    );
    summary_differences("where", &said, &counts, &mut problems);
    let mut counts: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for [licence, place, ..] in rows.values() {
        for key in [licence.as_str(), "all"] {
            let entry = counts.entry(key.to_string()).or_insert_with(|| vec![0, 0]);
            entry[0] += 1;
            entry[1] += usize::from(place == "nova");
        }
    }
    let said = summary(
        &page,
        "<!-- inventory: licences -->",
        &["licence", "crates", "in nova"],
    );
    summary_differences("licence", &said, &counts, &mut problems);

    assert!(
        problems.is_empty(),
        "{DEPENDENCIES_MD} differs from Cargo.lock, deny.toml or the extension's lock:\n{}\n\
         {RUN_THE_SCRIPT} (a licence or a source deny.toml does not allow is the user's to allow)",
        problems.join("\n")
    );
}

#[test]
fn every_crate_in_nova_is_in_the_notices() {
    let root = root();
    let rows = inventory_rows(&read(&root.join(DEPENDENCIES_MD)));
    let want: BTreeMap<(String, String), (String, bool)> = rows
        .into_iter()
        .filter(|(_, [_, place, ..])| place == "nova")
        .map(|(key, [licence, _, runtime, _])| (key, (licence, runtime == "yes")))
        .collect();
    let notices = read(&root.join(NOTICES));
    let lines: Vec<&str> = notices.lines().collect();
    let crates_at = lines
        .iter()
        .position(|line| line.starts_with("Crates ("))
        .unwrap_or_else(|| panic!("{NOTICES} has no `Crates (` line; {RUN_THE_SCRIPT}"));
    let texts_at = lines
        .iter()
        .position(|line| line.starts_with("Texts ("))
        .unwrap_or_else(|| panic!("{NOTICES} has no `Texts (` line; {RUN_THE_SCRIPT}"));
    let count = |line: &str, head: &str| -> usize {
        line[head.len()..]
            .trim_end_matches(')')
            .parse()
            .unwrap_or_else(|_| panic!("{NOTICES}: `{line}` gives no count"))
    };
    let rule = "=".repeat(80);
    let texts: BTreeSet<usize> = (texts_at + 1..lines.len())
        .filter(|&i| lines[i - 1] == rule)
        .filter_map(|i| lines[i].strip_prefix("Text "))
        .filter_map(|rest| rest.split(':').next()?.parse().ok())
        .collect();

    let mut problems = Vec::new();
    let mut listed = BTreeMap::new();
    let mut used = BTreeSet::new();
    for line in &lines[crates_at + 1..texts_at] {
        let Some(entry) = line.strip_prefix("- ") else {
            continue;
        };
        let Some((head, rest)) = entry.split_once(": ") else {
            problems.push(format!("`{line}`: no `: `"));
            continue;
        };
        let (head, runtime) = match head.strip_suffix(" (runtime)") {
            Some(head) => (head, true),
            None => (head, false),
        };
        let Some((name, version)) = head.split_once(' ') else {
            problems.push(format!("`{line}`: no crate and version"));
            continue;
        };
        let parts: Vec<&str> = rest.split("; ").collect();
        if parts.len() < 3 {
            problems.push(format!("`{line}`: no licence, repository and texts"));
            continue;
        }
        for reference in parts[2].split(", ") {
            match reference.strip_prefix("text ").map(str::parse::<usize>) {
                Some(Ok(n)) if texts.contains(&n) => {
                    used.insert(n);
                }
                Some(_) => {
                    problems.push(format!("{name} {version}: no `{reference}` in {NOTICES}"))
                }
                None if root.join(reference).is_file() => {}
                None => problems.push(format!(
                    "{name} {version}: its text `{reference}` is no file of the repository"
                )),
            }
        }
        listed.insert(
            (name.to_string(), version.to_string()),
            (parts[0].to_string(), runtime),
        );
    }
    if count(lines[crates_at], "Crates (") != listed.len() {
        problems.push(format!(
            "`{}`, and {} listed",
            lines[crates_at],
            listed.len()
        ));
    }
    if count(lines[texts_at], "Texts (") != texts.len() {
        problems.push(format!("`{}`, and {} headed", lines[texts_at], texts.len()));
    }
    for n in texts.difference(&used) {
        problems.push(format!("text {n}: headed, and no crate points to it"));
    }
    for ((name, version), (licence, runtime)) in &want {
        match listed.get(&(name.clone(), version.clone())) {
            None => problems.push(format!("{name} {version}: in `nova`, and not in {NOTICES}")),
            Some((said, marked)) => {
                if said != licence {
                    problems.push(format!(
                        "{name} {version}: {NOTICES} says `{said}`, the table `{licence}`"
                    ));
                }
                if marked != runtime {
                    problems.push(format!(
                        "{name} {version}: (runtime) {}, and the table's runtime {}",
                        if *marked { "marked" } else { "not marked" },
                        if *runtime { "yes" } else { "no" }
                    ));
                }
            }
        }
    }
    for (name, version) in listed.keys().filter(|key| !want.contains_key(*key)) {
        problems.push(format!("{name} {version}: in {NOTICES}, and not in `nova`"));
    }
    assert!(
        problems.is_empty(),
        "{NOTICES} differs from {DEPENDENCIES_MD}'s crates in `nova`:\n{}\n{RUN_THE_SCRIPT}",
        problems.join("\n")
    );
}

#[test]
fn a_licence_is_read_as_spdx_with_the_old_slash() {
    let allowed: BTreeSet<String> = ["MIT", "ISC", "Apache-2.0 WITH LLVM-exception"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    let allows = |expr: &str| Licence::read(expr).unwrap().allowed_by(&allowed);
    assert!(allows("MIT"));
    assert!(allows("Apache-2.0/MIT"));
    assert!(allows("Unlicense OR MIT"));
    assert!(allows("Apache-2.0 WITH LLVM-exception"));
    assert!(allows("(MIT OR Apache-2.0) AND ISC"));
    assert!(!allows("Apache-2.0"));
    assert!(!allows("Apache-2.0 AND ISC"));
    assert!(!allows("MIT AND Unicode-3.0"));
    assert!(!allows("GPL-3.0-only"));
    assert_eq!(
        Licence::read("A OR B AND C"),
        Ok(Licence::Or(
            Box::new(Licence::Id("A".into())),
            Box::new(Licence::And(
                Box::new(Licence::Id("B".into())),
                Box::new(Licence::Id("C".into()))
            ))
        ))
    );
    for bad in [
        "",
        "MIT OR",
        "(MIT",
        "MIT)",
        "MIT WITH",
        "AND MIT",
        "MIT Apache-2.0",
    ] {
        assert!(Licence::read(bad).is_err(), "`{bad}` read");
    }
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

/// A `#[cfg(test)]` on a field ends at the `}` around it, and one on an
/// argument where its `)` takes the depth below the attribute's: neither
/// carries the code after it into the tests' table.
#[test]
fn the_scanner_ends_a_test_field_or_argument_with_its_list() {
    let src = r#"struct S {
    #[cfg(test)]
    a: u8,
}
unsafe impl Send for S {}
fn f() {
    g(#[cfg(test)] 1, 2);
    unsafe { h() }
}
unsafe fn i() {}
"#;
    assert_eq!(
        marks(src),
        [("impl", 5, false), ("block", 8, false), ("fn", 10, false)]
    );
}

/// `#![cfg(test)]` makes a file test code at the file's top alone: inside
/// an inline module it would hide the file's other `unsafe`.
#[test]
fn a_nested_cfg_test_leaves_the_file_outside_tests() {
    let found = scan(
        "snippet.rs",
        "mod m {\n    #![cfg(test)]\n    fn t() {}\n}\nunsafe fn a() {}\n",
    )
    .unwrap();
    assert!(
        !found.test_file,
        "a `#![cfg(test)]` inside a module made the whole file test code"
    );
}

/// `#[export_name]` and `#[link_section]`, which the `unsafe_code` lint
/// flags as it flags `#[no_mangle]`, are counted in `#[no_mangle]`'s
/// column, and an `allow(unsafe_code)` under a `cfg_attr` is an allow.
#[test]
fn the_scanner_counts_export_name_link_section_and_a_conditional_allow() {
    let src = r#"#[export_name = "a"]
pub extern "C" fn a() {}
#[link_section = ".b"]
static B: u8 = 0;
#[cfg_attr(test, allow(unsafe_code))]
#![cfg_attr(not(test), allow(dead_code, unsafe_code))]
#[cfg_attr(test, allow(dead_code))]
#[cfg_attr(test, deny(unsafe_code))]
"#;
    assert_eq!(
        marks(src),
        [
            ("#[no_mangle]", 1, false),
            ("#[no_mangle]", 3, false),
            ("allow(unsafe_code)", 5, false),
            ("allow(unsafe_code)", 6, false),
        ]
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
    let unsafe_code = |src| root_lint(src, "unsafe_code");
    assert_eq!(
        unsafe_code("//! Docs.\n\n// Why.\n#![forbid(unsafe_code)]\n\nmod a;\n"),
        "forbid"
    );
    assert_eq!(
        unsafe_code("#![deny(unsafe_code)]\n#[allow(unsafe_code)]\nfn f() {}\n"),
        "deny"
    );
    assert_eq!(unsafe_code("// #![forbid(unsafe_code)]\nmod a;\n"), "none");
    assert_eq!(
        unsafe_code("#![forbid(missing_docs)]\n#![warn(unsafe_code)]\n"),
        "warn"
    );
    let missing_docs = |src| root_lint(src, "missing_docs");
    let root = "//! Docs.\n\n// Why.\n#![forbid(unsafe_code)]\n#![deny(missing_docs)]\n\nmod a;\n";
    assert_eq!(missing_docs(root), "deny");
    assert_eq!(unsafe_code(root), "forbid");
    assert_eq!(missing_docs("#![forbid(unsafe_code)]\nmod a;\n"), "none");
    assert_eq!(
        missing_docs("// #![deny(missing_docs)]\n#![forbid(unsafe_code)]\n"),
        "none"
    );
    assert_eq!(
        missing_docs("#![warn(missing_docs, unsafe_code)]\n#[allow(missing_docs)]\nfn f() {}\n"),
        "warn"
    );
}

/// Rule 2 reads, outside test code: an attribute naming `missing_docs`
/// beside the root's, under a `cfg_attr` at any level (U1); an empty doc,
/// a run of `///` lines that hold only whitespace, or `#[doc = ""]` (U2),
/// and not a blank `///` line inside a longer doc; and `#[doc(hidden)]`,
/// which hides an item from the lint (U3); and `doc(hidden)` or an empty
/// `doc = ""` under a `cfg_attr`, inner or outer (the review's R3).
#[test]
fn rule_2_reads_the_lint_s_attributes_and_empty_or_hidden_docs() {
    let read = |src, root| missing_docs_attributes("x.rs", src, root);
    let none: [&str; 0] = [];
    assert_eq!(read("#![deny(missing_docs)]\n", true), none);
    assert_eq!(
        read(
            "#![deny(missing_docs)]\n#[allow(missing_docs)]\nfn f() {}\n",
            true
        ),
        ["x.rs:2: #[allow(missing_docs)]"]
    );
    assert_eq!(
        read("#![warn(missing_docs)]\n", false),
        ["x.rs:1: #![warn(missing_docs)]"]
    );
    assert_eq!(
        read(
            "#![deny(missing_docs)]\n#![cfg_attr(test, warn(missing_docs))]\n\
             #[cfg_attr(not(test), deny(dead_code, missing_docs))]\n\
             #[cfg_attr(test, allow(missing_docs))]\n#[cfg_attr(test, allow(dead_code))]\n",
            true
        ),
        [
            "x.rs:2: a cfg_attr sets missing_docs to warn",
            "x.rs:3: a cfg_attr sets missing_docs to deny",
            "x.rs:4: a cfg_attr sets missing_docs to allow",
        ]
    );
    assert_eq!(
        read(
            "///\npub struct A {\n    ///   \n    ///\n    pub a: u8,\n}\n\
             #[doc = \"\"]\npub fn f() {}\n#[doc = \" \"]\npub fn g() {}\n",
            false
        ),
        [
            "x.rs:1: an empty doc comment",
            "x.rs:3: an empty doc comment",
            "x.rs:7: #[doc = \"\"], an empty doc",
            "x.rs:9: #[doc = \"\"], an empty doc",
        ]
    );
    assert_eq!(
        read(
            "/// One.\n///\n/// Two.\npub fn f() {}\n/// Three.\n///\npub fn g() {}\n\
             //// Not a doc.\n///// Nor this.\n#[doc = \"Four.\"]\npub fn h() {}\n\
             const S: &str = \"\n///\n\";\n// ///\n",
            false
        ),
        none
    );
    assert_eq!(
        read(
            "#[doc(hidden)]\npub fn f() {}\n#![doc(hidden)]\n#[doc(alias = \"g\", hidden)]\n\
             pub fn g() {}\n#[doc(alias = \"hidden\")]\npub fn h() {}\n",
            false
        ),
        [
            "x.rs:1: #[doc(hidden)], which hides an item from missing_docs",
            "x.rs:3: #![doc(hidden)], which hides an item from missing_docs",
            "x.rs:4: #[doc(hidden)], which hides an item from missing_docs",
        ]
    );
    assert_eq!(
        read(
            "#[cfg_attr(test, doc(hidden))]\npub fn f() {}\n\
             #![cfg_attr(not(test), doc(alias = \"g\", hidden))]\n#[cfg_attr(test, doc = \"\")]\n\
             pub fn g() {}\n#![cfg_attr(unix, cfg_attr(test, doc = \" \"))]\n\
             #[cfg_attr(test, doc = \"Four.\", doc(alias = \"hidden\"))]\npub fn h() {}\n",
            false
        ),
        [
            "x.rs:1: a cfg_attr sets doc(hidden), which hides an item from missing_docs",
            "x.rs:3: a cfg_attr sets doc(hidden), which hides an item from missing_docs",
            "x.rs:4: a cfg_attr sets doc = \"\", an empty doc",
            "x.rs:6: a cfg_attr sets doc = \"\", an empty doc",
        ]
    );
    assert_eq!(
        read(
            "#[cfg(test)]\nmod tests {\n    ///\n    #[doc(hidden)]\n    #[allow(missing_docs)]\n    \
             #[cfg_attr(test, doc(hidden), doc = \"\")]\n    pub fn t() {}\n}\n",
            false
        ),
        none
    );
}

// The workflows (spec §3.8 to §3.12, R30): each file in
// `.github/workflows/` read as text, by lines, as `release_manifests.rs`
// reads `release-gate.yml`, since no YAML crate is in the lock. The rules
// are numbered as the spec numbers them; rule 7, the files the pack step
// copies, is `install_scripts.rs`'s `pack_copies_what_release_yml_packs`,
// which holds that test's own `pack` to the same step.

const WORKFLOWS: &str = ".github/workflows";

/// The condition of `release.yml`'s jobs that run on a `v*` tag alone.
const ON_A_TAG: &str = "github.event_name == 'push' && startsWith(github.ref, 'refs/tags/v')";

/// The jobs that raise the token's permissions above the workflow's
/// `contents: read`, each with exactly these entries (K6, K8, R15).
const RAISED: [(&str, &str, &[&str]); 3] = [
    ("release.yml", "publish", &["contents: write"]),
    (
        "release.yml",
        "attest",
        &["contents: read", "id-token: write", "attestations: write"],
    ),
    ("release.yml", "advisories", &["contents: read"]),
];

/// `advisories.yml`'s triggers (K14, §3.8).
const ADVISORIES_ON: [&str; 7] = [
    "on:",
    "  schedule:",
    "    - cron: \"41 5 * * *\"",
    "  pull_request:",
    "    paths: [Cargo.lock, deny.toml, .github/workflows/advisories.yml]",
    "  workflow_dispatch:",
    "  workflow_call:",
];

/// `cargo-deny`'s install, from its cache or by `cargo install --locked`
/// at the pinned version (K2), and its place on `PATH`.
const INSTALL: &str =
    "cargo install --locked --root ~/.cargo-deny cargo-deny@\"$CARGO_DENY_VERSION\"";
const ON_PATH: &str = "echo \"$HOME/.cargo-deny/bin\" >> \"$GITHUB_PATH\"";
const CACHE_KEY: &str =
    "key: cargo-deny-${{ env.CARGO_DENY_VERSION }}-${{ runner.os }}-${{ runner.arch }}";

/// The two jobs that check, and the commands each runs, in order (K1,
/// K14, §3.8): licences, bans and sources and the inventory's `--check`
/// on every pull request; advisories in their own workflow.
const CHECKS: [(&str, &str, &[&str]); 2] = [
    (
        "ci.yml",
        "dependencies",
        &[
            INSTALL,
            ON_PATH,
            "cargo deny --locked check licenses bans sources",
            "cargo fetch --locked",
            "bash .github/scripts/inventory.sh --check",
        ],
    ),
    (
        "advisories.yml",
        "advisories",
        &[INSTALL, ON_PATH, "cargo deny --locked check advisories"],
    ),
];

fn indent(line: &str) -> usize {
    line.len() - line.trim_start().len()
}

/// Whether a line holds YAML: neither blank nor a comment.
fn is_yaml(line: &str) -> bool {
    let text = line.trim();
    !text.is_empty() && !text.starts_with('#')
}

/// A line's key and value, a list item's `- ` aside.
fn key_value(line: &str) -> Option<(&str, &str)> {
    let text = line.trim_start();
    let text = text.strip_prefix("- ").unwrap_or(text);
    text.split_once(':').map(|(k, v)| (k.trim(), v.trim()))
}

/// The YAML lines under line `at`: those after it, indented further, up
/// to the first that is not.
fn under(lines: &[&str], at: usize) -> Vec<usize> {
    let mut out = Vec::new();
    for (i, line) in lines.iter().enumerate().skip(at + 1) {
        if is_yaml(line) {
            if indent(line) <= indent(lines[at]) {
                break;
            }
            out.push(i);
        }
    }
    out
}

/// The line of the key `name` directly under line `at` (or at the top,
/// for `None`).
fn child(lines: &[&str], at: Option<usize>, name: &str) -> Option<usize> {
    let (depth, candidates) = match at {
        Some(at) => (indent(lines[at]) + 2, under(lines, at)),
        None => (0, (0..lines.len()).filter(|&i| is_yaml(lines[i])).collect()),
    };
    candidates
        .into_iter()
        .find(|&i| indent(lines[i]) == depth && key_value(lines[i]).map(|kv| kv.0) == Some(name))
}

/// A `permissions:` block's entries: its value when inline, or its lines.
fn entries(lines: &[&str], at: usize) -> Vec<String> {
    match key_value(lines[at]) {
        Some((_, value)) if !value.is_empty() => vec![value.to_string()],
        _ => under(lines, at)
            .into_iter()
            .map(|i| lines[i].trim().to_string())
            .collect(),
    }
}

/// A workflow's jobs: each one's id and line.
fn jobs<'a>(lines: &[&'a str]) -> Vec<(&'a str, usize)> {
    let Some(at) = child(lines, None, "jobs") else {
        return Vec::new();
    };
    under(lines, at)
        .into_iter()
        .filter(|&i| indent(lines[i]) == 2)
        .filter_map(|i| key_value(lines[i]).map(|(k, _)| (k, i)))
        .collect()
}

/// The commands a job runs, in order: each `run:`'s line, or the lines of
/// its block.
fn commands(lines: &[&str], job: usize) -> Vec<String> {
    let mut out = Vec::new();
    for i in under(lines, job) {
        if let Some(("run", value)) = key_value(lines[i]) {
            if value == "|" {
                out.extend(
                    under(lines, i)
                        .into_iter()
                        .map(|j| lines[j].trim().to_string()),
                );
            } else {
                out.push(value.to_string());
            }
        }
    }
    out
}

/// The `with:` entries of each step in the job at line `job` whose action
/// is `action`, step by step: `["name: release", "path: release"]`.
fn step_inputs(lines: &[&str], job: usize, action: &str) -> Vec<Vec<String>> {
    under(lines, job)
        .into_iter()
        .filter(|&i| {
            matches!(key_value(lines[i]), Some(("uses", v))
                if v.split('@').next() == Some(action))
        })
        .map(|i| {
            child(lines, Some(i), "with")
                .map(|w| {
                    under(lines, w)
                        .into_iter()
                        .map(|j| lines[j].trim().to_string())
                        .collect()
                })
                .unwrap_or_default()
        })
        .collect()
}

/// The files the job at line `job` releases: the last word of its `gh
/// release create` command, its lines joined where they end in `\`.
fn released(lines: &[&str], job: usize) -> Option<String> {
    let mut joined: Vec<String> = Vec::new();
    let mut continued = false;
    for command in commands(lines, job) {
        let (text, more) = match command.strip_suffix('\\') {
            Some(text) => (text.trim_end().to_string(), true),
            None => (command, false),
        };
        match joined.last_mut() {
            Some(last) if continued => {
                last.push(' ');
                last.push_str(&text);
            }
            _ => joined.push(text),
        }
        continued = more;
    }
    joined
        .iter()
        .find(|c| c.starts_with("gh release create "))
        .and_then(|c| c.split_whitespace().last())
        .map(str::to_string)
}

/// A tag comment: `v4` to `v4.2.2`, or a branch and the day its commit was
/// read, `stable, read 2026-12-13`.
fn is_tag_comment(tag: &str) -> bool {
    let version = |s: &str| {
        let parts: Vec<&str> = s.split('.').collect();
        parts.len() <= 3
            && parts
                .iter()
                .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
    };
    match tag.split_once(", read ") {
        Some((branch, day)) => {
            !branch.is_empty()
                && branch
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'.')
                && day.len() == 10
                && day.bytes().enumerate().all(|(i, b)| match i {
                    4 | 7 => b == b'-',
                    _ => b.is_ascii_digit(),
                })
        }
        None => tag.strip_prefix('v').is_some_and(version),
    }
}

/// Every rule's breaches in `workflows`, each file's name and text, each
/// naming the file, the line and the rule.
fn workflow_problems(root: &Path, workflows: &BTreeMap<String, String>) -> Vec<String> {
    let mut problems = Vec::new();
    let mut pins: BTreeMap<(String, String), (String, String)> = BTreeMap::new();
    for (file, text) in workflows {
        let lines: Vec<&str> = text.lines().collect();
        let mut problem = |line: usize, rule: u8, what: String| {
            problems.push(format!("{file}:{}: rule {rule}: {what}", line + 1));
        };
        // 1. The token reads, and no more, unless a job raises it.
        match child(&lines, None, "permissions") {
            Some(at) if entries(&lines, at) == ["contents: read"] => {}
            Some(at) => problem(
                at,
                1,
                format!(
                    "the top-level permissions are {:?}, not `contents: read` alone",
                    entries(&lines, at)
                ),
            ),
            None => problem(
                0,
                1,
                String::from("no top-level `permissions: contents: read`"),
            ),
        }
        // 2. Only the jobs that write raise it, by exactly their entries.
        for (job, at) in jobs(&lines) {
            let want = RAISED
                .iter()
                .find(|(f, j, _)| f == file && *j == job)
                .map(|(_, _, want)| want.iter().map(|e| e.to_string()).collect::<BTreeSet<_>>());
            let have = child(&lines, Some(at), "permissions")
                .map(|p| entries(&lines, p).into_iter().collect::<BTreeSet<_>>());
            if have != want {
                problem(
                    at,
                    2,
                    format!(
                        "the job `{job}` has the permissions {have:?}, and the spec allows \
                         it {want:?}"
                    ),
                );
            }
        }
        for (_, job, _) in RAISED.iter().filter(|(f, _, _)| f == file) {
            if !jobs(&lines).iter().any(|(j, _)| j == job) {
                problem(
                    0,
                    2,
                    format!("no job `{job}`, which the spec gives its own permissions"),
                );
            }
        }
        // 3. Every action by its full commit, its tag in a comment;
        // dtolnay/rust-toolchain's toolchain written out.
        for (i, line) in lines.iter().enumerate().filter(|(_, l)| is_yaml(l)) {
            let Some(("uses", value)) = key_value(line) else {
                continue;
            };
            if let Some(local) = value.strip_prefix("./") {
                if !(local.starts_with(".github/workflows/") && local.ends_with(".yml"))
                    || !root.join(local).is_file()
                {
                    problem(
                        i,
                        3,
                        format!("`{value}`: not a workflow of this repository"),
                    );
                }
                continue;
            }
            let (reference, tag) = value.split_once(" # ").unwrap_or((value, ""));
            let (action, commit) = reference.split_once('@').unwrap_or((reference, ""));
            let hex = |b: u8| matches!(b, b'0'..=b'9' | b'a'..=b'f');
            if commit.len() != 40 || !commit.bytes().all(hex) {
                problem(
                    i,
                    3,
                    format!("`{reference}`: not pinned by a full commit, 40 lowercase hex digits"),
                );
                continue;
            }
            if !is_tag_comment(tag) {
                problem(
                    i,
                    3,
                    format!(
                        "`{reference}`: no tag in a comment (`# v4`, or `# stable, read \
                         <day>`), found {tag:?}"
                    ),
                );
                continue;
            }
            let here = format!("{file}:{}", i + 1);
            let pinned = pins
                .entry((action.to_string(), tag.to_string()))
                .or_insert_with(|| (commit.to_string(), here));
            if pinned.0 != commit {
                problem(
                    i,
                    3,
                    format!(
                        "`{action}` at `{tag}` is pinned to {commit} here and to {} at {}",
                        pinned.0, pinned.1
                    ),
                );
            }
            if action == "dtolnay/rust-toolchain" {
                let branch = tag.split(',').next().unwrap_or("");
                let toolchain =
                    under(&lines, i)
                        .into_iter()
                        .find_map(|j| match key_value(lines[j]) {
                            Some(("toolchain", v)) => Some(v.trim_matches('"').to_string()),
                            _ => None,
                        });
                if toolchain.as_deref() != Some(branch) {
                    problem(
                        i,
                        3,
                        format!(
                            "`{action}` pinned at `{branch}` gives the toolchain \
                             {toolchain:?}, not `{branch}`"
                        ),
                    );
                }
            }
        }
    }
    let lines_of =
        |file: &str| -> Option<Vec<&str>> { workflows.get(file).map(|t| t.lines().collect()) };
    let job_of = |lines: &[&str], job: &str| {
        jobs(lines)
            .into_iter()
            .find(|(j, _)| *j == job)
            .map(|(_, at)| at)
    };
    // 4. One version of cargo-deny, in both workflows that install it.
    let mut versions = BTreeSet::new();
    for file in ["ci.yml", "advisories.yml"] {
        let found: Vec<String> = lines_of(file)
            .unwrap_or_default()
            .iter()
            .filter(|l| is_yaml(l))
            .filter_map(|l| match key_value(l) {
                Some(("CARGO_DENY_VERSION", v)) => Some(v.trim_matches('"').to_string()),
                _ => None,
            })
            .collect();
        let is_version = |v: &String| {
            let parts: Vec<&str> = v.split('.').collect();
            parts.len() == 3
                && parts
                    .iter()
                    .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
        };
        if found.len() != 1 || !found.iter().all(is_version) {
            problems.push(format!(
                "{file}: rule 4: CARGO_DENY_VERSION set {found:?}, not once to a version"
            ));
        }
        versions.extend(found);
    }
    if versions.len() > 1 {
        problems.push(format!(
            "ci.yml, advisories.yml: rule 4: CARGO_DENY_VERSION differs: {versions:?}"
        ));
    }
    // 5. Advisories on their own triggers, in their own workflow alone; and
    // each check's commands, the inventory's among them.
    match lines_of("advisories.yml") {
        None => problems.push(String::from("advisories.yml: rule 5: no such workflow")),
        Some(lines) => {
            let on: Vec<&str> = child(&lines, None, "on")
                .map(|at| {
                    std::iter::once(at)
                        .chain(under(&lines, at))
                        .map(|i| lines[i].trim_end())
                        .collect()
                })
                .unwrap_or_default();
            if on != ADVISORIES_ON {
                problems.push(format!(
                    "advisories.yml: rule 5: its triggers are {on:#?}, not {ADVISORIES_ON:#?}"
                ));
            }
        }
    }
    for (i, line) in lines_of("ci.yml").unwrap_or_default().iter().enumerate() {
        if is_yaml(line) && line.to_lowercase().contains("advisories") {
            problems.push(format!(
                "ci.yml:{}: rule 5: an advisory check in ci.yml: {}",
                i + 1,
                line.trim()
            ));
        }
    }
    for (file, job, want) in CHECKS {
        let lines = lines_of(file).unwrap_or_default();
        let Some(at) = job_of(&lines, job) else {
            problems.push(format!("{file}: rule 5: no job `{job}`"));
            continue;
        };
        let have = commands(&lines, at);
        if have != want {
            problems.push(format!(
                "{file}:{}: rule 5: the job `{job}` runs {have:#?}, not {want:#?}",
                at + 1
            ));
        }
        if !under(&lines, at)
            .iter()
            .any(|&i| lines[i].trim() == CACHE_KEY)
        {
            problems.push(format!(
                "{file}:{}: rule 5: the job `{job}` caches cargo-deny by no `{CACHE_KEY}`",
                at + 1
            ));
        }
        let runs_on = child(&lines, Some(at), "runs-on")
            .and_then(|i| key_value(lines[i]))
            .map(|kv| kv.1);
        if !runs_on.is_some_and(|r| r.starts_with("ubuntu-")) {
            problems.push(format!(
                "{file}:{}: rule 5: the job `{job}` runs on {runs_on:?}, not Ubuntu",
                at + 1
            ));
        }
    }
    // 6. The release calls the advisories and attests, on a tag alone, and
    // waits for both before it publishes.
    let release = lines_of("release.yml").unwrap_or_default();
    let value = |job: &str, name: &str| -> Option<String> {
        let at = job_of(&release, job)?;
        let line = child(&release, Some(at), name)?;
        key_value(release[line]).map(|kv| kv.1.to_string())
    };
    for job in ["advisories", "attest", "publish"] {
        if value(job, "if").as_deref() != Some(ON_A_TAG) {
            problems.push(format!(
                "release.yml: rule 6: the job `{job}` runs on {:?}, not on a tag alone \
                 (`{ON_A_TAG}`)",
                value(job, "if")
            ));
        }
    }
    if value("advisories", "uses").as_deref() != Some("./.github/workflows/advisories.yml") {
        problems.push(format!(
            "release.yml: rule 6: the job `advisories` calls {:?}, not \
             ./.github/workflows/advisories.yml",
            value("advisories", "uses")
        ));
    }
    let needs = |job: &str| -> BTreeSet<String> {
        value(job, "needs")
            .unwrap_or_default()
            .trim_matches(|c| c == '[' || c == ']')
            .split(',')
            .map(|n| n.trim().to_string())
            .filter(|n| !n.is_empty())
            .collect()
    };
    for (job, wanted) in [
        ("attest", &["prepare"][..]),
        ("publish", &["prepare", "advisories", "attest"][..]),
    ] {
        let have = needs(job);
        if !wanted.iter().all(|w| have.contains(*w)) {
            problems.push(format!(
                "release.yml: rule 6: the job `{job}` needs {have:?}, not all of {wanted:?}"
            ));
        }
    }
    // And `attest` attests what `publish` releases: the artifact `publish`
    // downloads, to the same path, and the files its `gh release create`
    // names, read from that command rather than written here again.
    const DOWNLOAD: &str = "actions/download-artifact";
    const ATTEST: &str = "actions/attest-build-provenance";
    if let (Some(attest), Some(publish)) = (job_of(&release, "attest"), job_of(&release, "publish"))
    {
        let fetched = step_inputs(&release, publish, DOWNLOAD);
        let attested = step_inputs(&release, attest, DOWNLOAD);
        if fetched.is_empty() || attested != fetched {
            problems.push(format!(
                "release.yml:{}: rule 6: the job `attest` downloads {attested:?}, not what \
                 `publish` downloads, {fetched:?}",
                attest + 1
            ));
        }
        let files = released(&release, publish);
        let subjects: Vec<String> = step_inputs(&release, attest, ATTEST)
            .into_iter()
            .flatten()
            .filter_map(|e| {
                e.strip_prefix("subject-path:")
                    .map(|v| v.trim().to_string())
            })
            .collect();
        match files {
            None => problems.push(format!(
                "release.yml:{}: rule 6: the job `publish` runs no `gh release create` that \
                 names its files",
                publish + 1
            )),
            Some(files) if subjects != [files.clone()] => problems.push(format!(
                "release.yml:{}: rule 6: the job `attest` attests {subjects:?}, not `{files}`, \
                 the files `publish` releases",
                attest + 1
            )),
            Some(_) => {}
        }
    }
    // 8. The MSRV job without rust-cache (K15).
    let ci = lines_of("ci.yml").unwrap_or_default();
    match job_of(&ci, "msrv") {
        None => problems.push(String::from("ci.yml: rule 8: no job `msrv`")),
        Some(at) => {
            for i in under(&ci, at) {
                if matches!(key_value(ci[i]), Some(("uses", v)) if v.contains("rust-cache")) {
                    problems.push(format!(
                        "ci.yml:{}: rule 8: rust-cache in the MSRV job",
                        i + 1
                    ));
                }
            }
        }
    }
    // 9. The Clippy job documents the workspace with rustdoc's warnings
    // denied, in a step after its two Clippy runs (6.7a's spec
    // `docs/superpowers/specs/2026-12-19-phase-6-7a-missing-docs-design.md`,
    // §3.6).
    const RUSTDOC: &str = "cargo doc --locked --workspace --no-deps";
    const DENIED: &str = "RUSTDOCFLAGS: -D warnings";
    match job_of(&ci, "clippy") {
        None => problems.push(String::from("ci.yml: rule 9: no job `clippy`")),
        Some(at) => {
            let runs = |what: &dyn Fn(&str) -> bool| -> Vec<usize> {
                under(&ci, at)
                    .into_iter()
                    .filter(|&i| matches!(key_value(ci[i]), Some(("run", v)) if what(v)))
                    .collect()
            };
            let clippy = runs(&|v| v.starts_with("cargo clippy "));
            match runs(&|v| v == RUSTDOC)[..] {
                [step] => {
                    let env: Vec<&str> = child(&ci, Some(step), "env")
                        .map(|e| under(&ci, e).into_iter().map(|j| ci[j].trim()).collect())
                        .unwrap_or_default();
                    if !env.contains(&DENIED) {
                        problems.push(format!(
                            "ci.yml:{}: rule 9: the Clippy job's `{RUSTDOC}` has the env \
                             {env:?}, without `{DENIED}`",
                            step + 1
                        ));
                    }
                    if clippy.len() != 2 || clippy.iter().any(|&c| c > step) {
                        problems.push(format!(
                            "ci.yml:{}: rule 9: the Clippy job's `{RUSTDOC}` is not after \
                             its two Clippy runs (at lines {})",
                            step + 1,
                            list(&clippy.iter().map(|c| c + 1).collect::<Vec<_>>())
                        ));
                    }
                }
                ref steps => problems.push(format!(
                    "ci.yml:{}: rule 9: the job `clippy` runs `{RUSTDOC}` {} times, not \
                     once, with `{DENIED}` in its step's `env:`",
                    at + 1,
                    steps.len()
                )),
            }
        }
    }
    problems
}

/// The workflows are read-only but where a job writes, every action is
/// pinned by its commit, and the dependency check, the advisories and the
/// attestations are wired as the spec has them (§3.8 to §3.12, R30); and
/// the Clippy job runs rustdoc with its warnings denied (6.7a's spec,
/// §3.6).
#[test]
fn the_workflows_are_pinned_read_only_and_wired() {
    let root = root();
    let dir = root.join(WORKFLOWS);
    let mut workflows = BTreeMap::new();
    for entry in std::fs::read_dir(&dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display())) {
        let path = entry.expect("a workflow's entry").path();
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        if name.ends_with(".yml") || name.ends_with(".yaml") {
            workflows.insert(name, read(&path));
        }
    }
    let problems = workflow_problems(&root, &workflows);
    assert!(
        problems.is_empty(),
        "{} breach(es) of the workflows' rules (spec §3.9):\n{}",
        problems.len(),
        problems.join("\n")
    );
}

// The pages' citations (spec §3.1, R2): every claim in the security pages
// ends in the test or the file that holds it, and this test holds the
// citations themselves to the repository, so that a test renamed or a file
// moved leaves no page citing nothing.

/// The pages whose citations are held: the three in `docs/security/`, and
/// `SECURITY.md`, which points an auditor to them.
const PAGES: [&str; 4] = [
    "docs/security/threat-model.md",
    "docs/security/unsafe.md",
    "docs/security/dependencies.md",
    "SECURITY.md",
];

/// The extensions of the files a page names by their paths.
const CITED: [&str; 16] = [
    "rs", "nova", "md", "toml", "lock", "yml", "yaml", "sh", "ps1", "c", "js", "mjs", "ts", "json",
    "html", "txt",
];

/// What a backticked span of a page cites.
#[derive(Debug, PartialEq)]
enum Cite {
    /// A file or a directory, by its path from the repository's root.
    Path(String),
    /// Lines of a file, `path:12` or `path:12-34`, the first and the last.
    Lines(String, usize, usize),
    /// A function a file defines, `path::name`.
    Fn(String, String),
}

/// Each backticked span of a page outside its fenced code blocks, with
/// the line it starts on. A span may run over a line's end; it then holds
/// whitespace and cites nothing.
fn spans(page: &str) -> Vec<(usize, String)> {
    let mut fenced = false;
    let text: Vec<&str> = page
        .lines()
        .map(|line| {
            if line.trim_start().starts_with("```") {
                fenced = !fenced;
                ""
            } else if fenced {
                ""
            } else {
                line
            }
        })
        .collect();
    let text = text.join("\n");
    let mut out = Vec::new();
    let mut line = 1;
    for (i, part) in text.split('`').enumerate() {
        if i % 2 == 1 {
            out.push((line, part.to_string()));
        }
        line += part.matches('\n').count();
    }
    out
}

/// What a span cites, if it is a citation: a span made of path characters
/// whose path either holds a `/` and starts with an entry of the
/// repository's root, or is a bare name with a cited extension, or carries
/// a line or a function. Anything else (a command, a Rust path, a licence
/// such as `MIT/Apache-2.0`, a glob) is not one.
fn citation(span: &str, root_entries: &BTreeSet<String>) -> Option<Cite> {
    let path_char = |c: char| c.is_ascii_alphanumeric() || "._-/:".contains(c);
    if span.is_empty() || !span.chars().all(path_char) || span.starts_with([':', '/']) {
        return None;
    }
    let extension = |p: &str| {
        p.rsplit('/')
            .next()
            .and_then(|name| name.rsplit_once('.'))
            .is_some_and(|(stem, ext)| !stem.is_empty() && CITED.contains(&ext))
    };
    let rooted = |p: &str| match p.split_once('/') {
        Some((first, _)) => root_entries.contains(first),
        None => extension(p),
    };
    if let Some((path, name)) = span.split_once("::") {
        let ident = !name.is_empty()
            && !name.starts_with(|c: char| c.is_ascii_digit())
            && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
        return (extension(path) && rooted(path) && ident)
            .then(|| Cite::Fn(path.to_string(), name.to_string()));
    }
    if let Some((path, lines)) = span.rsplit_once(':') {
        let number = |s: &str| {
            (!s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
                .then(|| s.parse::<usize>().ok())
                .flatten()
        };
        let (first, last) = match lines.split_once('-') {
            Some((a, b)) => (number(a)?, number(b)?),
            None => (number(lines)?, number(lines)?),
        };
        return rooted(path).then(|| Cite::Lines(path.to_string(), first, last));
    }
    rooted(span).then(|| Cite::Path(span.trim_end_matches('/').to_string()))
}

/// Whether `src` defines `fn name`, read with its comments and literals
/// blanked for Rust, as the inventory reads it, and as written for Nova.
fn defines(path: &str, src: &str, name: &str) -> bool {
    let text: Vec<char> = if path.ends_with(".rs") {
        blank(src)
    } else {
        src.chars().collect()
    };
    let name: Vec<char> = name.chars().collect();
    (0..text.len()).any(|i| {
        let at_word = i == 0 || !is_ident(text[i - 1]);
        if !at_word || text.get(i..i + 2) != Some(&['f', 'n'][..]) {
            return false;
        }
        let mut j = i + 2;
        if !text.get(j).is_some_and(|c| c.is_whitespace()) {
            return false;
        }
        while text.get(j).is_some_and(|c| c.is_whitespace()) {
            j += 1;
        }
        text.get(j..j + name.len()) == Some(&name[..])
            && !text.get(j + name.len()).is_some_and(|&c| is_ident(c))
    })
}

/// Every citation of `page`, at `path`, that does not hold, each naming
/// the page's line and what it cites.
fn citation_problems(root: &Path, path: &str, page: &str) -> Vec<String> {
    let root_entries: BTreeSet<String> = std::fs::read_dir(root)
        .map(|dir| {
            dir.filter_map(|e| e.ok())
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default();
    let mut problems = Vec::new();
    for (line, span) in spans(page) {
        let Some(cite) = citation(&span, &root_entries) else {
            continue;
        };
        let file = match &cite {
            Cite::Path(p) | Cite::Lines(p, _, _) | Cite::Fn(p, _) => root.join(p),
        };
        let at = format!("{path}:{line}: `{span}`");
        if !file.exists() {
            problems.push(format!("{at}: no such file or directory"));
            continue;
        }
        match &cite {
            Cite::Path(_) => {}
            Cite::Lines(_, first, last) => {
                let count = std::fs::read_to_string(&file)
                    .map(|t| t.lines().count())
                    .unwrap_or(0);
                if *first == 0 || first > last || *last > count {
                    problems.push(format!(
                        "{at}: lines {first} to {last}, and the file has {count}"
                    ));
                }
            }
            Cite::Fn(p, name) => {
                if !std::fs::read_to_string(&file).is_ok_and(|t| defines(p, &t, name)) {
                    problems.push(format!("{at}: the file defines no `fn {name}`"));
                }
            }
        }
    }
    problems
}

#[test]
fn a_span_is_read_as_what_it_cites() {
    let roots: BTreeSet<String> = ["crates", "docs", ".github", ".cargo", "SECURITY.md"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    let path = |s: &str| Some(Cite::Path(s.to_string()));
    assert_eq!(
        citation("crates/a/src/lib.rs", &roots),
        path("crates/a/src/lib.rs")
    );
    assert_eq!(citation("docs/security/", &roots), path("docs/security"));
    assert_eq!(
        citation(".github/workflows/ci.yml", &roots),
        path(".github/workflows/ci.yml")
    );
    assert_eq!(citation("deny.toml", &roots), path("deny.toml"));
    assert_eq!(
        citation(".cargo/config.toml", &roots),
        path(".cargo/config.toml")
    );
    assert_eq!(
        citation("crates/a/src/lib.rs:12-34", &roots),
        Some(Cite::Lines("crates/a/src/lib.rs".into(), 12, 34))
    );
    assert_eq!(
        citation("SECURITY.md:65", &roots),
        Some(Cite::Lines("SECURITY.md".into(), 65, 65))
    );
    assert_eq!(
        citation("crates/a/tests/t.rs::a_test", &roots),
        Some(Cite::Fn("crates/a/tests/t.rs".into(), "a_test".into()))
    );
    for not_one in [
        "std::panic::catch_unwind",
        "MIT/Apache-2.0",
        "release/dist/*",
        "refs/tags/v",
        "contents: read",
        "#[no_mangle]",
        "$NOVA_HOME/std/",
        "~/.cargo-deny",
        ":166",
        "nova_lexer::lex",
        "crates/a/src/lib.rs:x",
        "wasm32-unknown-unknown",
        "SHA256SUMS",
        ".vsix",
        "./x.rs",
        "target-dir/x.rs",
    ] {
        assert_eq!(citation(not_one, &roots), None, "{not_one}");
    }
    let src = "// fn hidden() {}\nconst S: &str = \"fn quoted()\";\npub fn found(x: u8) {}\nfn foundling() {}\n";
    assert!(defines("x.rs", src, "found"));
    assert!(defines("x.rs", src, "foundling"));
    assert!(!defines("x.rs", src, "hidden"));
    assert!(!defines("x.rs", src, "quoted"));
    assert!(!defines("x.rs", src, "foun"));
    let problems = citation_problems(
        &root(),
        "page.md",
        "`Cargo.toml:1` `Cargo.toml:1-99999` `Cargo.toml:0` `crates/nope.rs`\n\
         `crates/nova-cli/tests/security.rs::a_span_is_read_as_what_it_cites`\n\
         `crates/nova-cli/tests/security.rs::a_span_is_read`\n",
    );
    let count = read(&root().join("Cargo.toml")).lines().count();
    assert_eq!(
        problems,
        [
            format!("page.md:1: `Cargo.toml:1-99999`: lines 1 to 99999, and the file has {count}"),
            format!("page.md:1: `Cargo.toml:0`: lines 0 to 0, and the file has {count}"),
            String::from("page.md:1: `crates/nope.rs`: no such file or directory"),
            String::from(
                "page.md:3: `crates/nova-cli/tests/security.rs::a_span_is_read`: the file \
                 defines no `fn a_span_is_read`"
            ),
        ]
    );
    let page = "a `crates/x.rs:1` b\n```\n`fenced.rs`\n```\nc `d\ne` `deny.toml`\n";
    assert_eq!(
        spans(page),
        vec![
            (1, "crates/x.rs:1".to_string()),
            (5, "d\ne".to_string()),
            (6, "deny.toml".to_string())
        ]
    );
}

/// Every file, line and function the security pages cite exists: a
/// backticked path from the repository's root names a file or directory
/// that is there, `path:12-34` lines within it, and `path::name` a file
/// that defines `fn name` outside its comments and strings (spec §3.1, R2).
#[test]
fn the_security_pages_cite_what_exists() {
    let root = root();
    let mut problems = Vec::new();
    for page in PAGES {
        match std::fs::read_to_string(root.join(page)) {
            Ok(text) => {
                problems.extend(citation_problems(&root, page, &text.replace("\r\n", "\n")))
            }
            Err(e) => problems.push(format!("{page}: {e}")),
        }
    }
    assert!(
        problems.is_empty(),
        "{} citation(s) in the security pages cite nothing (spec §3.1): cite a file by its \
         path from the repository's root, and keep each line and function cited there:\n{}",
        problems.len(),
        problems.join("\n")
    );
}
