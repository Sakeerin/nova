//! `std/regex` against its oracle, the `regex` crate 1.13.1, a
//! dev-dependency for this test alone (spec
//! `docs/superpowers/specs/2026-12-05-phase-6-4-std-regex-design.md` §4,
//! §5 item 2; the user's R2).
//!
//! A splitmix64 generator, the selfhost fuzzer's, on fixed seeds, draws
//! patterns from the grammar of the spec's §3.2 and ASCII texts to match
//! them against; on ASCII text the crate's Unicode classes and folding
//! equal Nova's ASCII ones (R5). The generator never writes a form the two
//! read differently (a quantifier after a quantifier, `a{ 2}`, `(?x)`,
//! `(?R)`, `\<`, `[[:alpha:]]`, `[a&&b]`, `\pL`): Nova refuses each of them,
//! and the crate gives it a meaning. Nor does it write an alternation whose
//! branches share a first part that can match in more than one way, where
//! the crate departs from leftmost-first in Perl's order, which Nova keeps
//! (the user's ruling P1; [`Gen::alternation`] says how). Beside the
//! corpus: a fixed set of
//! non-ASCII texts, without `(?i)`, Perl classes or `\b`, where the crate's
//! byte offsets are turned into characters (R6); invalid patterns, which
//! both must refuse, compared as "both error", never by message; and a soup
//! of random ASCII patterns, where Nova must not panic and, where it accepts
//! one, the crate must too, with the same answers.
//!
//! Per text, the answers compared: `is_match`, `find`, each group of
//! `captures` up to Nova's `len()` (the crate's `get` past its own count is
//! `None`), every `find_all` span, each match's groups from `captures_all`,
//! `split`'s pieces, `Regex::escape` of the text, and `replace` and
//! `replace_all` with two replacements in Rust's own syntax, one from a
//! fixed list and one drawn from `$`, `{`, `}`, digits, letters and `+`
//! (§3.5). Every case goes into one Nova program, run by
//! `nova run` and, built with `--target wasm`, under Node (skipped without
//! Node unless `NOVA_REQUIRE_NODE=1`); each output must equal the crate's,
//! line for line.

use assert_cmd::Command;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// The seeds, each naming the same corpus on every system.
const SEEDS: [u64; 2] = [0x0006_0004_5EED_0001, 0x0006_0004_5EED_0002];

/// Patterns drawn from the grammar per seed, each matched against
/// [`TEXTS_PER_PATTERN`] texts.
const PATTERNS: usize = 1000;

/// Texts per pattern of the corpus.
const TEXTS_PER_PATTERN: usize = 4;

/// Patterns of the soup per seed, each matched against two texts.
const SOUP: usize = 500;

/// A backslash, so that no escape spelled with one is written in this file
/// as a Rust escape by mistake.
const BS: &str = "\\";

/// splitmix64 (Steele, Lea and Flood, 2014), copied from the selfhost
/// fuzzer (`tests/selfhost/fuzz.rs`): one `u64` of state, no crate.
struct SplitMix64(u64);

impl SplitMix64 {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A number in `0..n`; `n` must not be 0.
    fn below(&mut self, n: usize) -> usize {
        (self.next_u64() % n as u64) as usize
    }

    /// `true` once in `n` times, on average.
    fn one_in(&mut self, n: usize) -> bool {
        self.below(n) == 0
    }

    fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.below(items.len())]
    }
}

/// The literal characters of the corpus's patterns and texts (§5 item 2),
/// `.` and `\n` written as escapes in a pattern.
const LITERALS: [&str; 11] = ["a", "b", "c", "x", "A", "B", "0", "1", "_", " ", "-"];

/// The characters of the corpus's texts.
const TEXT_CHARS: [char; 15] = [
    'a', 'b', 'c', 'x', 'A', 'B', '0', '1', '_', ' ', '-', '.', '\n', 'a', 'b',
];

/// Replacements in Rust's syntax (spec §3.5), each case taking one: group
/// numbers and names, braced or not, `$$`, a name run on past a number,
/// `${+1}`, an unclosed `${`, a `$` before another character or at the
/// end, an empty braced name, a group that may not exist.
const TEMPLATES: [&str; 20] = [
    "$0",
    "[$1]",
    "<${1}>",
    "$2$1",
    "${n1}|$n2",
    "$$",
    "$1a",
    "${1}a",
    "${+1}",
    "${",
    "x$",
    "$-$ $é",
    "${}",
    "$01",
    "${n1",
    "$$1",
    "$0$0",
    "",
    "-",
    "$3${4}$9",
];

/// The characters of a drawn replacement.
const TEMPLATE_CHARS: [char; 13] = [
    '$', '$', '{', '}', '0', '1', '2', 'n', 'a', '+', '-', '_', 'é',
];

/// The generator's state: the seed's stream, the next group name, and a
/// second stream for the replacements, so that drawing them leaves the
/// patterns and texts as they were.
struct Gen {
    rng: SplitMix64,
    names: usize,
    templates: SplitMix64,
}

impl Gen {
    fn new(seed: u64) -> Self {
        Self {
            rng: SplitMix64(seed),
            names: 0,
            templates: SplitMix64(!seed),
        }
    }

    /// Two replacements: one of [`TEMPLATES`] and one of 0 to 6 characters
    /// drawn from [`TEMPLATE_CHARS`].
    fn templates(&mut self) -> Vec<String> {
        let fixed = TEMPLATES[self.templates.below(TEMPLATES.len())].to_string();
        let n = self.templates.below(7);
        let drawn = (0..n)
            .map(|_| TEMPLATE_CHARS[self.templates.below(TEMPLATE_CHARS.len())])
            .collect();
        vec![fixed, drawn]
    }

    /// A pattern: an alternation at depth 0, groups nested at most 4 deep.
    fn pattern(&mut self) -> String {
        self.names = 0;
        self.alternation(0)
    }

    /// One to three branches. Of two or more, one at least is plain
    /// ([`Gen::concat`]): the last is drawn again until one is (P1).
    ///
    /// The crate's `Hir::alternation` factors a prefix common to every
    /// branch out of the alternation (regex-syntax `src/hir/mod.rs:3027`,
    /// `lift_common_prefix`), reading `a?ab|a?bc` as `a?(?:ab|bc)`, which
    /// tries the prefix's ways with both branches before its next way: where
    /// the prefix holds an item that can match in more than one way, the
    /// crate's priorities are not Perl's, which Nova keeps (`a?ab|a?bc` on
    /// `abc`: the crate 0..3, Nova 0..2). The prefix is common to a plain
    /// branch, so each of its items matches in one way, or the plain branch
    /// is empty or a single item, which the crate lifts nothing from; either
    /// way the two agree.
    fn alternation(&mut self, depth: usize) -> String {
        let n = if self.rng.one_in(4) {
            2 + self.rng.below(2)
        } else {
            1
        };
        let mut branches: Vec<(String, bool)> = (0..n).map(|_| self.concat(depth)).collect();
        while n > 1 && !branches.iter().any(|(_, plain)| *plain) {
            branches[n - 1] = self.concat(depth);
        }
        let branches: Vec<String> = branches.into_iter().map(|(b, _)| b).collect();
        branches.join("|")
    }

    /// A concatenation, and whether it is plain: empty, or of pieces that
    /// are each plain ([`Gen::piece`]).
    fn concat(&mut self, depth: usize) -> (String, bool) {
        let n = self.rng.below(4) + usize::from(depth == 0);
        let mut out = String::new();
        let mut plain = true;
        for _ in 0..n {
            let (piece, p) = self.piece(depth);
            out.push_str(&piece);
            plain &= p;
        }
        (out, plain)
    }

    /// An atom, a quantifier after it a third of the time, or a flag group,
    /// which takes none; and whether it is plain, matching in one way: a
    /// flag group, or an atom without a quantifier that is not a group
    /// without a capture ([`Gen::atom`]).
    fn piece(&mut self, depth: usize) -> (String, bool) {
        if self.rng.one_in(14) {
            return (format!("(?{})", self.flags()), true);
        }
        let (atom, plain) = self.atom(depth);
        if self.rng.one_in(3) {
            (format!("{atom}{}", self.quantifier()), false)
        } else {
            (atom, plain)
        }
    }

    /// An atom, and whether it is plain: a literal, `.`, a class, a Perl
    /// class, an anchor or an escape, each matching one character or none in
    /// one way, or a group that captures, which no other branch's item ever
    /// equals (its number is its own); not a group without a capture, whose
    /// inside the crate reads as items of the concatenation, or as an
    /// alternation.
    fn atom(&mut self, depth: usize) -> (String, bool) {
        let kinds = if depth < 4 { 13 } else { 10 };
        match self.rng.below(kinds) {
            0..=3 => (self.rng.pick(&LITERALS).to_string(), true),
            4 => (".".to_string(), true),
            5 => (self.class(), true),
            6 => (self.perl().to_string(), true),
            7 => (
                self.rng
                    .pick(&["^", "$", "\\A", "\\z", "\\b", "\\B"])
                    .to_string(),
                true,
            ),
            8 | 9 => (self.escape(), true),
            _ => self.group(depth + 1),
        }
    }

    fn perl(&mut self) -> &'static str {
        self.rng.pick(&["\\d", "\\D", "\\w", "\\W", "\\s", "\\S"])
    }

    fn escape(&mut self) -> String {
        let forms = [
            ".", "n", "t", "*", "+", "?", "(", ")", "[", "]", "{", "}", "|", "^", "$", "\\", "-",
            "#", " ", "&", "~", "x61", "x{62}", "x41",
        ];
        format!("{BS}{}", self.rng.pick(&forms))
    }

    /// A class: never a `[` inside, `&&`, `--` or `~~`, a `-` only first or
    /// last.
    fn class(&mut self) -> String {
        let mut s = String::from("[");
        if self.rng.one_in(3) {
            s.push('^');
        }
        if self.rng.one_in(8) {
            s.push('-');
        } else if self.rng.one_in(12) {
            s.push(']');
        }
        let n = 1 + self.rng.below(3);
        for _ in 0..n {
            match self.rng.below(6) {
                0 | 1 => s.push_str(
                    self.rng
                        .pick(&["a", "b", "c", "x", "A", "B", "0", "1", "_", " ", ".", "^"]),
                ),
                2 => s.push_str(self.rng.pick(&["a-c", "a-x", "A-B", "0-1", "b-x", "A-c"])),
                3 => s.push_str(self.perl()),
                _ => {
                    let e = self.rng.pick(&["n", "-", "]", "[", "^", "\\", "x61"]);
                    s.push_str(BS);
                    s.push_str(e);
                }
            }
        }
        if self.rng.one_in(8) {
            s.push('-');
        }
        s.push(']');
        s
    }

    /// A group, and whether it captures.
    fn group(&mut self, depth: usize) -> (String, bool) {
        let inside = self.alternation(depth);
        match self.rng.below(6) {
            0 | 1 => (format!("({inside})"), true),
            2 => (format!("(?:{inside})"), false),
            3 => {
                self.names += 1;
                (format!("(?P<n{}>{inside})", self.names), true)
            }
            4 => {
                self.names += 1;
                (format!("(?<n{}>{inside})", self.names), true)
            }
            _ => (format!("(?{}:{inside})", self.flags()), false),
        }
    }

    /// Flags to set and to clear, each once, never a dangling `-`.
    fn flags(&mut self) -> String {
        let mut on = String::new();
        let mut off = String::new();
        for f in ['i', 'm', 's'] {
            match self.rng.below(3) {
                0 => on.push(f),
                1 => off.push(f),
                _ => {}
            }
        }
        if on.is_empty() && off.is_empty() {
            on.push('i');
        }
        if off.is_empty() {
            on
        } else {
            format!("{on}-{off}")
        }
    }

    /// A quantifier, its counts at most 3, lazy a third of the time.
    fn quantifier(&mut self) -> String {
        let n = self.rng.below(4);
        let m = n + self.rng.below(4 - n);
        let q = match self.rng.below(6) {
            0 => "*".to_string(),
            1 => "+".to_string(),
            2 => "?".to_string(),
            3 => format!("{{{n}}}"),
            4 => format!("{{{n},}}"),
            _ => format!("{{{n},{m}}}"),
        };
        if self.rng.one_in(3) {
            format!("{q}?")
        } else {
            q
        }
    }

    /// An ASCII text of 0 to 12 characters.
    fn text(&mut self) -> String {
        let n = self.rng.below(13);
        (0..n).map(|_| *self.rng.pick(&TEXT_CHARS)).collect()
    }

    /// A pattern of the soup: 1 to 10 characters, metacharacters among
    /// them. One that holds a `|` and any of `*`, `+`, `?` and `{` is drawn
    /// again (P1): without them no item can match in more than one way but
    /// a group that captures, which no other branch's item equals, so no
    /// prefix the crate lifts out of an alternation changes its priorities
    /// ([`Gen::alternation`]).
    fn soup(&mut self) -> String {
        loop {
            let p = self.soup_draw();
            if !(p.contains('|') && p.contains(['*', '+', '?', '{'])) {
                return p;
            }
        }
    }

    /// A pattern of the soup, as drawn.
    fn soup_draw(&mut self) -> String {
        const SOUP_CHARS: [char; 36] = [
            'a', 'b', 'x', '(', ')', '[', ']', '{', '}', '|', '*', '+', '?', '.', '^', '$', '\\',
            '-', ',', ':', '<', '>', '=', '!', 'P', '0', '1', '2', 'i', 's', 'm', 'd', 'w', '#',
            '&', '~',
        ];
        let n = 1 + self.rng.below(10);
        (0..n).map(|_| *self.rng.pick(&SOUP_CHARS)).collect()
    }
}

/// Patterns over non-ASCII texts: no `(?i)`, Perl class or `\b`, where the
/// crate's Unicode readings differ from Nova's ASCII ones.
const NON_ASCII_PATTERNS: [&str; 16] = [
    "é",
    "中.",
    ".",
    "a.b",
    "[é-ü]+",
    "[^a]",
    "x*",
    "",
    "😀|中",
    "(?s).+",
    "é$",
    "^.",
    "[a-zé]{2}",
    ".{2,3}?",
    "(?m)^.",
    "[^é中]+",
];

/// The non-ASCII texts.
const NON_ASCII_TEXTS: [&str; 4] = ["aé中😀x", "ééé\n中文", "😀😀b", "xé"];

/// Patterns both must refuse, beside the generated ones made invalid.
const INVALID: [&str; 16] = [
    "(a",
    "a)",
    "[b-a]",
    "a{3,2}",
    "a\\",
    "(?=a)",
    "(?!a)",
    "(?<=a)",
    "(?<!a)",
    "\\1",
    "[a",
    "*a",
    "a{",
    "(?P<n>a)(?P<n>b)",
    "(?<>a)",
    "\\x{110000}",
];

/// The defects that make a generated pattern invalid: a prefix and a
/// suffix.
const DEFECTS: [(&str, &str); 7] = [
    ("(", ""),
    ("", ")"),
    ("", "\\"),
    ("(?=", ")"),
    ("", "\\1"),
    ("", "[b-a]"),
    ("", "x{3,2}"),
];

/// One case: a tag, a pattern, the texts it is matched against and the
/// replacements given to `replace` and `replace_all` on each.
struct Case {
    tag: String,
    pattern: String,
    texts: Vec<String>,
    templates: Vec<String>,
}

/// Every case of a seed: the corpus, the non-ASCII set, the invalid
/// patterns, then the soup.
fn cases(seed: u64) -> (Vec<Case>, Vec<Case>) {
    let mut g = Gen::new(seed);
    let mut fixed = Vec::new();
    for i in 0..PATTERNS {
        let pattern = g.pattern();
        let texts = (0..TEXTS_PER_PATTERN).map(|_| g.text()).collect();
        fixed.push(Case {
            tag: format!("c{i}"),
            pattern,
            texts,
            templates: g.templates(),
        });
    }
    for (i, p) in NON_ASCII_PATTERNS.iter().enumerate() {
        fixed.push(Case {
            tag: format!("u{i}"),
            pattern: (*p).to_string(),
            texts: NON_ASCII_TEXTS.iter().map(|t| (*t).to_string()).collect(),
            templates: g.templates(),
        });
    }
    for (i, p) in INVALID.iter().enumerate() {
        fixed.push(Case {
            tag: format!("e{i}"),
            pattern: (*p).to_string(),
            texts: vec![String::new()],
            templates: g.templates(),
        });
    }
    for i in 0..DEFECTS.len() * 4 {
        let (before, after) = DEFECTS[i % DEFECTS.len()];
        let pattern = format!("{before}{}{after}", g.pattern());
        fixed.push(Case {
            tag: format!("d{i}"),
            pattern,
            texts: vec![String::new()],
            templates: g.templates(),
        });
    }
    let mut soup = Vec::new();
    for i in 0..SOUP {
        let pattern = g.soup();
        let texts = (0..2).map(|_| g.text()).collect();
        soup.push(Case {
            tag: format!("s{i}"),
            pattern,
            texts,
            templates: g.templates(),
        });
    }
    (fixed, soup)
}

/// `s` as a Nova string literal: `\\`, `\"`, `\n`, `\t`, `\r`, and `$` as
/// its scalar value's escape, since a normal string reads `${`.
fn nova_string(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            '$' => {
                out.push_str(BS);
                out.push_str("u{24}");
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// The Nova program that runs every case, a function per hundred cases.
/// Each text's line holds `is_match`, `find`, every group of `captures`
/// up to its `len()`, every `find_all` span, each match's groups from
/// `captures_all`, `split`'s pieces, `Regex::escape` of the text, and
/// `replace` and `replace_all` with each replacement; a `!` after a match
/// marks a `text()` that is not the text between its offsets.
fn program(cases: &[&Case]) -> String {
    let mut s = String::from(
        "// Generated by crates/nova-cli/tests/regex_oracle.rs.\n\
         import regex::{Captures, Match, Regex}\n\
         \n\
         fn span(m: Match, t: String) -> String {\n\
         \x20   let same = if m.text() == t.slice(m.start(), m.end()) { \"\" } else { \"!\" }\n\
         \x20   \"${m.start()}..${m.end()}${same}\"\n\
         }\n\
         \n\
         fn groups(c: Captures, t: String) -> String {\n\
         \x20   let mut out = \"\"\n\
         \x20   for i in 0..c.len() {\n\
         \x20       let g = match c.get(i) {\n\
         \x20           Some(m) => span(m, t)\n\
         \x20           None => \"-\"\n\
         \x20       }\n\
         \x20       out = out + \" \" + g\n\
         \x20   }\n\
         \x20   out\n\
         }\n\
         \n\
         fn piece(s: String) -> String {\n\
         \x20   let mut out = \"\"\n\
         \x20   for c in s.chars() {\n\
         \x20       if c == '\\n' { out = out + \"\\\\n\" } else { out = out + string_from_chars([c]) }\n\
         \x20   }\n\
         \x20   out\n\
         }\n\
         \n\
         fn run(tag: String, p: String, ts: [String], rs: [String]) {\n\
         \x20   match Regex::new(p) {\n\
         \x20       Err(_) => println(\"${tag} err\")\n\
         \x20       Ok(re) => {\n\
         \x20           for j in 0..ts.len() {\n\
         \x20               let t = ts[j]\n\
         \x20               let f = match re.find(t) {\n\
         \x20                   Some(m) => span(m, t)\n\
         \x20                   None => \"-\"\n\
         \x20               }\n\
         \x20               let c = match re.captures(t) {\n\
         \x20                   Some(x) => \"${x.len()}${groups(x, t)}\"\n\
         \x20                   None => \"-\"\n\
         \x20               }\n\
         \x20               let mut a = \"\"\n\
         \x20               for m in re.find_all(t) { a = a + \" \" + span(m, t) }\n\
         \x20               let mut k = \"\"\n\
         \x20               for x in re.captures_all(t) { k = k + \" [\" + groups(x, t) + \"]\" }\n\
         \x20               let mut sp = \"\"\n\
         \x20               for x in re.split(t) { sp = sp + \"|\" + piece(x) }\n\
         \x20               let mut rp = \"\"\n\
         \x20               for r in rs {\n\
         \x20                   rp = rp + \" r=\" + piece(re.replace(t, r)) + \" R=\" + piece(re.replace_all(t, r))\n\
         \x20               }\n\
         \x20               let e = piece(Regex::escape(t))\n\
         \x20               println(\"${tag}.${j} ${re.is_match(t)} ${f} c=${c} a=${a} k=${k} s=${sp} e=${e}${rp}\")\n\
         \x20           }\n\
         \x20       }\n\
         \x20   }\n\
         }\n",
    );
    let chunks: Vec<&[&Case]> = cases.chunks(100).collect();
    for (k, chunk) in chunks.iter().enumerate() {
        let _ = writeln!(s, "\nfn part{k}() {{");
        for c in chunk.iter() {
            let texts: Vec<String> = c.texts.iter().map(|t| nova_string(t)).collect();
            let templates: Vec<String> = c.templates.iter().map(|t| nova_string(t)).collect();
            let _ = writeln!(
                s,
                "    run(\"{}\", {}, [{}], [{}])",
                c.tag,
                nova_string(&c.pattern),
                texts.join(", "),
                templates.join(", ")
            );
        }
        s.push_str("}\n");
    }
    // `main` yields after each part: on WASM only an `async fn main` has
    // turns, and the collector runs between them (ADR 0040), so a corpus
    // of any size stays within memory.
    s.push_str("\nasync fn main() {\n");
    for k in 0..chunks.len() {
        let _ = writeln!(s, "    part{k}()\n    yield_now().await");
    }
    s.push_str("}\n");
    s
}

/// The character index of byte `b` of `t`.
fn chars(t: &str, b: usize) -> usize {
    t[..b].chars().count()
}

/// The groups Nova counts in a pattern the crate accepts, group 0 among
/// them: each `(` that captures, outside a class and an escape. The
/// crate's own count drops a last group that sits under `{0}`, which is
/// why the comparison runs to Nova's (spec §3.4).
fn nova_groups(p: &str) -> usize {
    let cs: Vec<char> = p.chars().collect();
    let (mut i, mut n, mut class) = (0, 1, false);
    while i < cs.len() {
        let c = cs[i];
        if c == '\\' {
            i += 2;
            continue;
        }
        if class {
            if c == ']' {
                class = false;
            }
            i += 1;
            continue;
        }
        if c == '[' {
            class = true;
            i += 1;
            if i < cs.len() && cs[i] == '^' {
                i += 1;
            }
            if i < cs.len() && cs[i] == ']' {
                i += 1;
            }
            continue;
        }
        if c == '(' {
            let named =
                i + 2 < cs.len() && cs[i + 1] == '?' && (cs[i + 2] == '<' || cs[i + 2] == 'P');
            if named || (i + 1 < cs.len() && cs[i + 1] != '?') || i + 1 == cs.len() {
                n += 1;
            }
        }
        i += 1;
    }
    n
}

/// A match's offsets in characters, as the program prints them.
fn span(t: &str, m: regex::Match) -> String {
    format!("{}..{}", chars(t, m.start()), chars(t, m.end()))
}

/// Each group up to Nova's count, as the program prints them.
fn groups(t: &str, c: &regex::Captures, n: usize) -> String {
    let mut out = String::new();
    for i in 0..n {
        out.push(' ');
        match c.get(i) {
            Some(m) => out.push_str(&span(t, m)),
            None => out.push('-'),
        }
    }
    out
}

/// `s` with each `\n` written as `\` and `n`, as the program's `piece`
/// writes it, so a line stays one line.
fn escaped(s: &str) -> String {
    s.replace('\n', "\\n")
}

/// The crate's lines for `case`, as the program prints Nova's.
fn expected(case: &Case) -> Vec<String> {
    let re = match regex::Regex::new(&case.pattern) {
        Ok(re) => re,
        Err(_) => return vec![format!("{} err", case.tag)],
    };
    let n = nova_groups(&case.pattern);
    let mut lines = Vec::new();
    for (j, t) in case.texts.iter().enumerate() {
        let f = match re.find(t) {
            Some(m) => span(t, m),
            None => "-".to_string(),
        };
        let c = match re.captures(t) {
            Some(x) => format!("{n}{}", groups(t, &x, n)),
            None => "-".to_string(),
        };
        let a: String = re
            .find_iter(t)
            .map(|m| format!(" {}", span(t, m)))
            .collect();
        let k: String = re
            .captures_iter(t)
            .map(|x| format!(" [{}]", groups(t, &x, n)))
            .collect();
        let sp: String = re.split(t).map(|x| format!("|{}", escaped(x))).collect();
        let rp: String = case
            .templates
            .iter()
            .map(|r| {
                format!(
                    " r={} R={}",
                    escaped(&re.replace(t, r.as_str())),
                    escaped(&re.replace_all(t, r.as_str()))
                )
            })
            .collect();
        let e = escaped(&regex::escape(t));
        lines.push(format!(
            "{}.{j} {} {f} c={c} a={a} k={k} s={sp} e={e}{rp}",
            case.tag,
            re.is_match(t)
        ));
    }
    lines
}

/// A fresh directory under the system's temporary one.
fn fresh(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create the test directory");
    dir
}

/// `nova ARGS` in `dir`, with a fresh `NOVA_HOME` beside it; its stdout.
fn nova_in(dir: &Path, args: &[&str]) -> String {
    let home = dir.with_file_name(format!(
        "{}-home",
        dir.file_name().expect("a name").to_string_lossy()
    ));
    let _ = std::fs::remove_dir_all(&home);
    let out = Command::cargo_bin("nova")
        .expect("nova builds")
        .current_dir(dir)
        .env("NOVA_HOME", &home)
        .env("NO_COLOR", "1")
        .env("RUST_BACKTRACE", "0")
        .args(args)
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    String::from_utf8(out)
        .expect("UTF-8 output")
        .replace("\r\n", "\n")
}

/// `node`, or `None` when it is not on `PATH`; under `NOVA_REQUIRE_NODE=1`,
/// as in CI, a missing `node` fails instead (as `wasm_tests.rs` does).
fn node() -> Option<std::process::Command> {
    let found = std::process::Command::new("node")
        .arg("--version")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);
    if found {
        return Some(std::process::Command::new("node"));
    }
    assert_ne!(
        std::env::var("NOVA_REQUIRE_NODE").as_deref(),
        Ok("1"),
        "NOVA_REQUIRE_NODE=1, but `node` is not on PATH"
    );
    eprintln!("skipped: `node` is not on PATH");
    None
}

/// Nova's lines, by the tag of the case that printed them.
fn by_tag(got: &str) -> std::collections::HashMap<String, Vec<String>> {
    let mut map: std::collections::HashMap<String, Vec<String>> = std::collections::HashMap::new();
    for line in got.lines() {
        let head = line.split(' ').next().unwrap_or("");
        let tag = head.split('.').next().unwrap_or("").to_string();
        map.entry(tag).or_default().push(line.to_string());
    }
    map
}

/// Compares Nova's output with the crate's: every fixed case's lines
/// whole, and each soup case's where Nova accepted the pattern (a pattern
/// the crate refuses Nova must refuse too). Returns the disagreements.
fn compare(got: &str, fixed: &[Case], soup: &[Case]) -> Vec<String> {
    let map = by_tag(got);
    let mut bad = Vec::new();
    for case in fixed.iter().chain(soup.iter()) {
        let want = expected(case);
        let have = map.get(&case.tag).cloned().unwrap_or_default();
        let refused = have.len() == 1 && have[0] == format!("{} err", case.tag);
        // The soup allows Nova to refuse what the crate accepts: Nova's
        // syntax is a subset of the crate's.
        if case.tag.starts_with('s') && refused {
            continue;
        }
        if have != want {
            bad.push(format!(
                "{}: /{}/ on {:?}\n  nova:  {:?}\n  crate: {:?}",
                case.tag, case.pattern, case.texts, have, want
            ));
        }
    }
    bad
}

/// The corpus of each seed, under `nova run` and on WASM under Node: every
/// answer the crate's.
#[test]
fn std_regex_agrees_with_the_regex_crate() {
    for seed in SEEDS {
        let (fixed, soup) = cases(seed);
        let all: Vec<&Case> = fixed.iter().chain(soup.iter()).collect();
        let dir = fresh(&format!("nova-regex-oracle-{seed}"));
        std::fs::write(dir.join("main.nova"), program(&all)).expect("write the program");
        let native = nova_in(&dir, &["run", "main.nova"]);
        let bad = compare(&native, &fixed, &soup);
        assert!(
            bad.is_empty(),
            "seed {seed}: {} disagreements natively:\n{}",
            bad.len(),
            bad.join("\n")
        );
        if let Some(mut node) = node() {
            nova_in(
                &dir,
                &["build", "--target", "wasm", "main.nova", "-o", "dist"],
            );
            let out = node
                .arg(dir.join("dist").join("app.js"))
                .output()
                .expect("node runs");
            assert!(out.status.success(), "node failed: {out:?}");
            let wasm = String::from_utf8(out.stdout)
                .expect("UTF-8 output")
                .replace("\r\n", "\n");
            assert_eq!(
                wasm, native,
                "seed {seed}: WASM's output differs from native's"
            );
        }
    }
}
