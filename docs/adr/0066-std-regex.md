# ADR 0066 — `std/regex`

## Status

Accepted (2026-12-06). Branch `claude/loving-archimedes-frtf5q-64`
(`docs/superpowers/specs/2026-12-05-phase-6-4-std-regex-design.md`,
which the user approved on 2026-12-05 as drafted, with its dated
amendment, and its plan
`docs/superpowers/plans/2026-12-05-phase-6-4-std-regex.md`), written as 6.4's
prototype was built, from `main` at `594bed59` (6.3). It carries out
the plan's 6.4, the std module P9 adds beside the client
(`docs/phase-6-plan.md:578-596`). There was no draft pull request, by
the spec's own recommendation; the figures here are local (§12), each
labelled with the part of the prototype that took it, and name no CI
run of this pull request (§13). It names `main`'s commits only.

The user's decisions of 2026-12-05, after "เริ่ม 6.4 ได้เลย" ("start 6.4"),
quoted in the spec's §11; each option's name ends "(แนะนำ)",
"recommended", and the words after it say what was chosen:
- **R1** "เขียนด้วย Nova (แนะนำ)": the engine is a Pike VM in `std/regex/lib.nova`, on
  both targets and in the playground, with no runtime function, builtin
  or crate (§1, §4). **R2** "crate regex เป็น dev-dependency (แนะนำ)": the `regex` crate 1.13.1 as a
  dev-dependency of `nova-cli`, one `Cargo.toml` edit and one
  `Cargo.lock` line, an oracle on a seeded corpus run natively and under
  Node (§7). **R3** "import regex + โน้ตใน stability (แนะนำ)": `import regex`, reserving the name, and
  `docs/stability.md` saying that a name added to an imported std module
  is an addition the CHANGELOG names (§1, §5, §6). **R4**
  "ยอมรับและวัดใน prototype (แนะนำ)": no compiler change; the check cost every program pays,
  measured (§12).
- **R5** "ASCII ทั้ง class และ (?i) (แนะนำ)": `\d \w \s \b` ASCII, `(?i)` folding `A-Z` and `a-z`
  alone, `\p{...}` a reserved error (§2, §3). **R6** "นับเป็นตัวอักษร (แนะนำ)": offsets
  are character indices, as std's string API gives them, and a `Match`
  holds its text (§3). **R7** "ชุดกะทัดรัด (แนะนำ)": `Regex::new` returning
  `Result<Regex, RegexError>` and ten methods, arrays, `Match` and
  `Captures` with private fields, `RegexError { message, at }` (§3).
  **R8** "doc example + golden + playground (แนะนำ)": the module's example a doc test, the goldens, and the
  playground's ninth example (§8).
- **R9** "subset แบบที่แนะนำ (แนะนำ)": a documented subset of Perl's syntax as Rust's crate
  reads it, each left-out form a reserved error, in place of
  "PCRE-compatible" (§2, §10). **R10** "แบบ Rust + เตือนใน docs (แนะนำ)": `$1 $name ${1}
  ${name} $$`, the docs steering a braced form to a raw string (§3).
  **R11** "128 / 1,000 / ~10,000 ประกาศใน docs (แนะนำ)": nesting 128, counts 1,000 and a program-size cap
  near 10,000, fixed at 10,000, all documented (§4). **R12** "บอกเป็นพฤติกรรมของ engine (แนะนำ)":
  the docs state that matching time is linear in the text times the
  pattern's size, with no speed promised; a test shows hostile patterns
  finishing (§4).
- **The spec,** "อนุมัติตามร่าง (แนะนำ)", approved as drafted with its 14
  recommendations and the words of `docs/stability.md`'s amendment.

The user's rulings of 2026-12-05 on the prototype's second part:
- **P1,** "ตามลำดับ Perl/PCRE (แนะนำ)" ("in Perl's and PCRE's order", recommended):
  leftmost-first is the order an engine that backtracks tries the paths,
  as the spec's §3.3 says, where the `regex` crate departs from it; the
  oracle's generator never writes the class where they differ, and a
  golden states Nova's results there (§3, §7).
- **P2,** "เดินทีละ byte (แนะนำ)" ("walk byte by byte", recommended): the text is walked
  by its UTF-8 bytes, allocating nothing that grows with it, though it
  is about a fifth slower natively on multibyte text (§4).

The prototype was built in four parts on one Linux machine: part 1 the
base's figures, the module's registration and the parser with every
error; part 2 the compiler, the Pike VM, `is_match`, `find`, `captures`,
`find_all`, `captures_all`, `split`, the oracle and the measurements of
the text walk and the cap; part 3 the replacements, P1 and P2, the
limits and linear time, the playground's example and the docs; part 4
these records, the final figures, the bootstrap and the mutants.

## Context

The plan's P9 puts `std/regex` before the freeze, beside the HTTP
client (`docs/phase-6-plan.md:115-119`); its 6.4 entry asks for a
module written in Nova, so it runs on both targets and in the
playground, a linear-time engine, a documented syntax recorded as a
departure from "PCRE-compatible", and an import, "so a program that
does not use it pays nothing" (`:578-596`). At `594bed59` nothing regex
existed: one index line of `nova-spec/20-STDLIB.md`, "`std/regex`
PCRE-compatible", which no section defined, and four dated notes saying
it was not built. The research of 2026-12-05 found that every program
parses and type-checks every std module of its target, imported or
not, and that only code generation skips an unused one, so the plan's
premise held for binaries alone (§10).

## Decision

### 1. The module and its tables (R1, R3)

`std/regex/lib.nova`, 2,244 lines, 1,572 of code (the count of lines
neither blank nor `//`), is std's 22nd documented module and its 26th
file. `import regex` brings `Regex`, `Match`, `Captures` and
`RegexError`; `import regex::{Regex}` brings those it lists; it is
glob-imported into no module. Every list the spec's §3.1 names changed,
S0's and N's in one commit: `std/lib.rs`'s `REGEX` and `ALL`; S0's
`STD_MODULES` (22, the entry last, so every index stays),
`WASM_STD_MODULES` (17, before `$std.rt`), `IMPORTED_STD` (6) and
`RESERVED_MODULE_NAMES` (`["dom", "ui", "regex"]`), and N's same four in
`selfhost/src/builtins.nova` (its `STD_INTERNAL` does not change);
`nova-pm`'s `STD_MODULE_NAMES`; the doc-test list; `nova-doc`'s unit
test; the differential's apart list; the stability snapshot
`stability__std_regex.snap`, 33 lines. The suite
found four more counts the spec's list misses, each a std part's head
or a corpus's size: `crates/nova-cli/tests/selfhost.rs:3150-3153` and
`:3205-3207` (21, 16 and 22 modules to 22, 17 and 23),
`crates/nova-resolver/src/dump.rs:960`, `:998` and `:1002`, and
`crates/nova-driver/tests/index_complete.rs:257-261` and `:293-297`
(188 programs and 222 files to 196 and 231, by each commit's goldens).
N accepted the module unchanged: it uses only constructs both compilers
check alike.

### 2. The syntax, its reserved forms and their words (R9)

A pattern is read character by character, each a Unicode scalar value,
by the grammar of the spec's §3.2: literals and escapes (`\a \f \t \n
\r \v`, `\xHH`, `\x{...}`, a `\` before ASCII punctuation, a space or
a control character), `.`, classes with Rust's rules for `-`, `]` and
`^`, the Perl classes, the anchors `^ $ \A \z \b \B`, the quantifiers
greedy and lazy, groups by number and by name, and the flags `i`, `m`
and `s`, which hold to the end of their group across later `|`
branches. `nova-spec/20-STDLIB.md` §20 gives it as a table.

`Regex::new` stops at the first problem, its failure carried in a field
with the first one winning, as `std/json`'s parser does, and returns
`RegexError { message, at }`, `at` in characters. The spec's table has
43 rows, every one held by the golden `regex_errors`, three of them
after a non-ASCII prefix: Rust's words for the mistakes the two share,
Nova's own for the reserved forms (backreferences, look-around, atomic
groups, possessive quantifiers, a quantifier after a quantifier,
recursion, conditionals, comments, verbose mode, other flags, Unicode
classes, special word boundaries, POSIX classes, nested classes, set
operations and every other escape) and for the three limits. The words
are outside the promise (`docs/stability.md:60-64`). Its stdout was
written by hand from the table before the module, and matched at the
first run: part 1's 42 rows at part 1's, and the 43rd, the program
size, which came with the compiler, at part 2's.

### 3. The semantics, the API and replacements (R5, R6, R7, R10, P1)

**Leftmost-first in Perl's order (P1):** of the matches that start
leftmost, the one the pattern prefers, an alternation's first branch
that matches, a greedy quantifier's longest and a lazy one's shortest,
in the order an engine that backtracks tries them. The `regex` crate
departs from that order in one class: its `Hir::alternation` factors a
prefix common to every branch out of the alternation
(`lift_common_prefix`, crate `regex-syntax/src/hir/mod.rs:3027`), so
when that prefix can match in more than one way it tries the prefix's
ways with every branch before the next way: `a?ab|a?bc` on `abc` gives
`0..3` in the crate and `0..2` here; `a?(a)b|a?(b)` on `ab` gives the
crate group 1 unset and group 2 at `1..2`, and Nova group 1 at `0..1`;
`a?\A|a?.+` on `a1a` gives `0..3` there and `0..0` here.
`regex_semantics` states the three, with a comment saying why the crate
differs. The prototype's part 2 found 14 such cases with a targeted
generator and none in the plain grammar.

**Perl's order but for one class (P3):** where an iteration of a
repetition matches the empty text, Nova skips it and tries the next
alternative, as the `regex` crate and RE2 do, where Perl and PCRE end
the repetition: `(a*|b)*` on `aab` gives `0..3` here and in the crate,
`0..2` in Perl and PCRE; in `(a|)*` on `aa` group 1 is `1..2` here and
`2..2` in Perl. It departs from "PCRE-compatible" (§10). The review
found that the docs and these records said "as Perl and PCRE do"
without it; by the user's ruling of 2026-12-06 on the review, **P3,**
"แก้ถ้อยคำให้ตรงจริง (แนะนำ)" ("correct the wording to the facts", recommended), the
engine stays, and §20, the module's docs and these records say so,
`regex_semantics` stating both examples.

**ASCII (R5):** `\d` is `[0-9]`, `\w` `[0-9A-Za-z_]`, `\s` `[\t\n\v\f\r
]`, each complement over every character; `\b` asks about ASCII word
characters; `(?i)` folds the ASCII letters, a class folded before it is
negated, so `(?i)[^a]` matches neither `a` nor `A`; `(?i)é` does not
match `É`. **Without `m`, `$` matches only at the text's end,** not
before a final `\n`. Successive matches follow the crate's rule: each
search starts where the last match ended, and an empty match where the
last one ended is dropped, the search going on one character later.
`split` keeps every piece, empty ones too, as the crate's does, unlike
`String::split` on an empty separator.

**The API (R6, R7):** `Regex::new`, `Regex::escape`, `as_str`,
`is_match`, `find`, `find_all`, `captures`, `captures_all`, `replace`,
`replace_all` and `split`; `Match` with `start`, `end` and `text`;
`Captures` with `get`, `name` and `len`, which counts every group, one
under `{0}` too, where the crate can count fewer; `RegexError` with its
two public fields. Offsets count characters, and a `Match` holds its
text, so a caller needs no `String::slice`. No `Display`, `Debug`, `Eq`
or `Clone`, no public sum, free function or constant. The parameter is
`replacement`, `with` being a keyword.

**Replacements (R10):** the crate's rules
(`regex-automata/src/util/interpolate.rs`): `$$`; `$name`, the longest
run of ASCII letters, digits and `_`, so `$1a` names a group `1a`;
`${name}` up to the next `}`; a number with one `+` before it read as a
number, so `${+1}` is group 1; an unknown group, one that took no part
and a name no group has give the empty text; an unclosed `${`, and a
`$` before any other character or at the end, stand for themselves. No
replacement is an error. The docs warn that `"${1}"` in a normal string
is an interpolation, with a raw-string example that runs.

### 4. The engine, its shapes and limits (R1, R11, R12, P2)

The parse is lowered to a private `RxIr`, normalised as the crate's HIR
is (an operand that can match only the empty text has its counts cut to
at most 1, `x{0}` compiles to nothing, its groups keeping their
numbers, `x{1}` is `x`), each node sized bottom up, saturating just
past the cap; a pattern past the cap is refused before anything is
emitted. The program is three `[Int]` arrays, the classes' ranges a
fourth, with nine instructions; repetitions take the crate's Thompson
shapes, `x*` as `(x+)?` when `x` can match the empty text (Rust's issue
779) and `x{n,m}` with its optional copies nested. The Pike VM keeps two
sparse sets with a row of slots per program counter, follows `JMP`,
`SPLIT`, `SAVE` and `ASSERT` with an explicit stack, cuts every
lower-priority thread at a `MATCH`, and allocates nothing in its step
loop. `captures` keeps at most 64 slots a run, group 0 and 31 more;
each further 32 groups take one more run anchored at the match's start.

**The text's walk (P2):** by the text's UTF-8 bytes, one character
decoded at each step, byte offsets turned into characters only for a
`Match`. In the prototype's part 2, on a search of 1 MB, it was 9% and
8% slower than `chars()` on ASCII text natively (debug and release
runtime) and 5% faster on WASM, 20% and 24% slower on multibyte text
natively and equal on WASM, 7% slower summed over the six; `chars()`
costs 8 bytes a character on each call, which WASM's synchronous `main`
never collects.

**The limits (R11):** groups nest at most 128 deep (the 129th open `(`
refused at its index), a count is at most 1,000 (refused at its first
digit, however many digits follow, no `Int` overflowing), and a pattern
compiles to at most 10,000 instructions, past it refused at the start
of the smallest part past the cap. In the prototype's part 2 realistic
patterns compiled to 8 to 167 instructions and only counted forms
reached thousands (`.{0,1000}x.{0,1000}` 4,001, `(?:\d{1,3}\.){1,1000}`
6,999); `Regex::new` at the cap took 0 ms natively and 1 ms on WASM;
one `find` with every state alive at the cap, on 10,000 characters,
2.1 s debug, 1.4 s release and 2.6 s on WASM; `captures` with 32 groups
at 9,664 instructions 25.5 s, 13.8 s and 27.5 s, so up to about 12
times a `find`, as the docs say; the slot tables 10.2 MB at the cap.
`regex_limits` holds each limit met and passed by one, and
`(?:(?:(?:a{1000}){1000}){1000})` refused at once.

**Linear time (R12):** the docs say that one search takes time
proportional to the pattern's compiled size times the text's length,
whatever the pattern, since no path is tried twice; that `find_all`,
`captures_all`, `split` and `replace_all` run one search per match and
so can take time proportional to the matches times the text (the
crate's own caveat); and that no speed is promised. `regex_linear` runs
`(a+)+$`, `(a|a)*b`, `(a|aa)*b`, `(a*)*b`, `(?:a?){30}a{30}`,
`^(\w+\s?)*$` and `(x+x+)+y` on texts of 100,000 characters under a
60 s bound (`REGEX_LINEAR_BOUND`), each with its answer: 0.85 s under
`nova run`, 0.4 s built and 0.5 s under Node in the prototype's part 3.
`regex_searches_a_long_text_in_a_synchronous_main_within_memory` runs a
synchronous `main` on WASM, one search of 2,000,000 characters with 61
threads alive at each step and 200 searches after it: 67 MB at its peak
and about 9 s in the prototype's part 4.

### 5. The reserved name, weighed (R3)

`docs/stability.md:126-129` asks that a new std module programs import,
which reserves its name, have an RFC that weighs it. Before `1.0.0` an
approved design spec and its ADR stand in for an RFC
(`docs/stability.md:199-202`; `docs/rfcs/README.md:28-30`; ADR 0062
decision 5, `docs/adr/0062-phase-6-scope.md:146-156`), so the spec's
§3.1 and this section are that weighing.
- **What it costs:** a project module named `regex` that an `import`
  reaches is E0093, "`regex` is the name of a std module, so no module
  may take it"; `nova new regex` and a manifest named `regex` are
  refused, as `ui`'s are; a dependency named `regex` is refused by the
  package manager, M0003 on the manifest, as it is for `ui` (the spec
  said E0093, which is the module's error alone). A library wrapping
  another engine takes another name. Nothing in the repository is named
  `regex`; the package index was not checked, there being no network.
- **What it buys:** `Regex`, `Match`, `Captures` and `RegexError` stay
  out of every other module's scope, where the prelude would put them,
  and `Match` is a name programs use. The compile cost is the same
  either way (§10).
- **The glob import's exposure:** a module that writes `import regex`
  and has its own `Match` gets E0002, held by the differential's case
  `a_glob_import_of_regex_beside_a_programs_match_is_e0002`; the docs
  show `import regex::{Regex}` first, and §6's amendment makes a later
  name added to the module an addition the CHANGELOG names.

### 6. The stability page's edit (R3)

`docs/stability.md`'s "Semantic versioning" gains, after "counts as an
addition, and the CHANGELOG names it.", the sentence on a new public
name in a std module that programs `import`, which breaks a module that
imports all of it and has an item of that name, with E0002, and not one
that imports only the names it uses; and its next paragraph names
`regex` beside `dom` and `ui` among the modules that reserve their
names. Both passages are the spec's §3.7.4, copied by script from the
spec's file and checked byte for byte; the rest of the page is
unchanged. A promise text approved in 6.2, edited by the user's word,
as ADR 0065 §5 recorded 6.3's; ADR 0064, which wrote the page, carries
a dated note saying so.

### 7. The oracle (R2, P1)

`crates/nova-cli/tests/regex_oracle.rs` compares every operation with
the `regex` crate 1.13.1 (`regex-syntax` 0.8.11, `regex-automata`
0.4.18), a dev-dependency of `nova-cli` pinned `=1.13.1` with default
features: `Cargo.lock` gains one line, `"regex",` in `nova-cli`'s list,
no package. On seeds `0x0006_0004_5EED_0001` and `0x0006_0004_5EED_0002`,
splitmix64 draws per seed 1,000 patterns from the spec's §3.2 (depth at
most 4, counts at most 3) and four ASCII texts of 0 to 12 characters
each; 16 non-ASCII patterns on four non-ASCII texts, without `(?i)`,
Perl classes or `\b`, where the crate's byte offsets become characters;
invalid patterns, which both must refuse, never compared by message;
and 500 soup patterns of random ASCII on two texts, where Nova must not
panic and, where it accepts, the crate must too, with the same answers.
Per text: `is_match`, `find`, every group of `captures` to Nova's
`len()`, every `find_all` span, `captures_all`'s groups, `split`'s
pieces, `Regex::escape` of the text, and `replace` and `replace_all`
with two replacements in Rust's syntax, one of a fixed list of twenty
and one drawn from `$`, `{`, `}`, digits, letters, `+` and `é`. One Nova
program holds the cases, `async fn main` yielding after each hundred,
since a synchronous one ran WASM out of memory at 20,000 patterns; it
runs under `nova run` and, built for WASM, under Node, each output equal
to the crate's.

**The generator's rule (P1):** an alternation of two or more branches
has at least one plain branch, empty or made of pieces that each match
in one way (a literal, an escape, `.`, a class, a Perl class, an anchor,
a capturing group or a flag group, none with a quantifier), its last
branch drawn again until one is; a prefix the crate lifts is common to
that branch, so each of its items matches in one way, or the branch is
empty or one item and nothing is lifted. A soup pattern holding `|` and
any of `*`, `+`, `?` and `{` is drawn again. In the prototype's part 3
a targeted run, half of the alternations given a shared prefix that
matches in more than one way, found 33 disagreements without the rule,
all of that class, and none with it.

**Agreement:** none at the fixed seeds, natively and under Node; 9.81 s
in the suite (the prototype's part 4). Beyond them, not committed:
3 seeds of 20,000 patterns and 18,000 soup patterns in part 2, and 4
seeds of 5,000 and 2,000 soup patterns with the replacements in part 3,
none, WASM's output equal to the native one.

**The dependency's features:** `nova` links `regex-automata` through
`tracing-subscriber`; with the dev-dependency's default features a
`cargo test` build unifies eighteen more of its features into it, so
the test build's `nova` grew by 4.3 MB (198,514,176 to 202,800,712
bytes), while the shipped binary did not change by it (§12). The MSRV
job compiles no dev-dependency; the crate's floor is 1.65.

### 8. The playground (R8)

The ninth example, after `iterator` and before `counter`: `regex |
Regular expressions | tests/runtime/regex_tour.nova |
tests/runtime/regex_tour.stdout`, a golden with a synchronous `main`
and WASM's std alone: a log's lines matched by one pattern with named
groups, each date with its offsets, the dates rewritten with `${d}/${m}`
in a raw string, a list split on `\s*,\s*`, and a refused pattern's
`at` and `message`. The list's test is
`the_fixed_list_holds_nine_examples_each_path_there`; `build.mjs`
prints "8 files, 9 examples"; the Node and Chromium tests take it
unedited. 6.1's CHANGELOG line, "eight examples", stays as history.

### 9. N and the differential

N checks std with every program, so it checks the module: std's three
HIR parts, check, WASM and test, dump every std body on both sides,
equal byte for byte; P4's `n_checks_stds_bodies_beside_a_programs_impls_as_s0_does`
runs N's full `check` with the larger std; `s1_builds_the_golden_suite`
builds each regex golden with N, equal to S0's `--release` byte for
byte. The differential's cases: `cases/resolve/`
`regex_is_seen_only_through_an_import.nova`, `a_list_import_of_regex.nova`,
`a_glob_import_of_regex_beside_a_programs_match_is_e0002.nova` and
`a_sibling_named_regex_is_e0093/`; `cases/resolve-wasm/regex_is_imported_on_wasm.nova`;
`cases/check/` and `cases/check-wasm/` `regex_api.nova`, calling every
public item; `cases/mir/regex_find.nova`. **The bootstrap** holds, S1 ==
S2 == S3. **N's `.ll`** is not `594bed59`'s, where the spec said it would
be: N's own tables in `selfhost/src/builtins.nova` gained the module's
entries, so N's `.ll` grew by 2,946 bytes, the same 2,107 functions,
`STD_MODULES`'s body and the string constants' numbering after it. The
module itself adds nothing to it: the base's S0 and the tip's give the
same `.ll` for each of the two N sources, byte for byte (§12).

### 10. Departures

From the spec's §3.10, each as the spec records it:
1. **From "PCRE-compatible" (R9)** (`nova-spec/20-STDLIB.md:25`;
   `docs/phase-6-plan.md:256`): a documented subset of Perl's syntax as
   Rust's crate reads it, without backreferences, look-around, atomic
   groups, possessive quantifiers, recursion, conditionals, `\K \G \Z
   \R \X`, Unicode classes, verbose mode, POSIX classes or set
   operations, each a reserved error; `$` without `m` only at the end;
   a malformed `{` an error, where PCRE reads a literal; `\0` a
   backreference's error, not NUL. The plan foresaw "a subset recorded
   as a departure" (`:582-584`). `20-STDLIB.md`'s dated note under its
   index says so, the index line left as history. Leftmost-first departs
   from PCRE's in one class: an iteration of a repetition that matches
   the empty text is skipped for the next alternative, as in the crate
   and RE2, where Perl and PCRE end the repetition (P3, §3).
2. **From the plan's "a program that does not use it pays nothing"
   (R4):** true of binaries alone. Every program, the playground and
   N's differential check the module, imported or not, since the
   resolver merges every std module of the target and the checker
   checks every std body; only code generation skips an unused module.
   The cost, measured in the prototype's part 4: S0's check of hello
   world 0.080 s to 0.105 s (+31%) as a debug build and 0.034 s to
   0.044 s as a release build, N's 0.436 s to 0.565 s (+30%), the
   playground's compile of it 37.8 ms to 47.5 ms (median of five), in
   step with std's code, which grew 32% (4,920 to 6,492 lines). No
   compiler change (R4); compiling an imported module only when
   imported goes to the backlog.
3. **`docs/stability.md`'s amendment (R3):** §6.
4. **A dev-dependency under plan decision 12 (R2):** the table's
   "test-only oracle" (`docs/phase-6-plan.md:371`; ADR 0062 decision
   12), one `Cargo.toml` edit and one `Cargo.lock` line, which the
   plan's §5 allows only on the user's word (`:800-803`).
5. **From Rust's crate, the oracle:** ASCII classes and folding (R5);
   offsets in characters (R6); a quantifier after a quantifier and
   spaces in a count, which the crate accepts, errors (R9); ASCII
   names; nesting to 128, not 250; and leftmost-first in Perl's order
   where the crate lifts a common prefix (P1, §3), though an iteration
   that matches the empty text is skipped here as in the crate, not
   ended as in Perl (P3, §3). The oracle compares only where the two
   agree.
6. **The playground's fixed list (R8):** 6.1's B8 chose a small set; it
   grows from eight to nine.

**From the prototype,** each in the spec's dated amendment:
- **The size:** the module 2,244 lines, 1,572 of code, against the
  spec's 1,400 to 2,200 and 900 to 1,400; the goldens 876 lines of Nova
  and 442 of expected output, against 300 to 600; the Rust tests about
  1,070 lines, the oracle 858 of them, against 300 to 600; 3,120 lines
  of Nova with the goldens, against the plan's 1,500 to 3,000.
- **P1 and P2,** the user's rulings (§3, §4, §7).
- **Facts the spec had wrong:** a dependency named `regex` is M0003,
  not E0093 (§5); four counts beyond the spec's §3.1 (§1); N's `.ll` changes
  by N's tables (§9); the WASM memory test, at its first size, 31
  threads, did not catch one 16-byte allocation per thread per step,
  which took 0.96 GB and fitted in WASM's 1 GiB: it holds 61 (§12, the
  mutants); no test escaped a `#`, so `escape` without it passed every
  test until `regex_api`'s line escaped `#`, `&`, `-` and `~` (§12);
  the spec's §5 mutant "the second capture run not anchored" is
  equivalent as written (§12); the other text walk is caught by the WASM memory test,
  not "must pass" (§12); `cargo metadata --offline` wants every
  platform's packages, so the lock was updated by one offline
  `cargo build`; the spec's §5 counts 22 other std snapshots, which
  are 21 (§12); and its mutants hold none of N's `IMPORTED_STD` and
  `STD_MODULES` entries, so nothing showed the differential's native new
  cases failing, the E0093 one aside, until the plan added two (§12).

### 11. Decisions the spec does not settle

Each cheap to change: an `RxChar`'s flag says its other case matches
too, resolved at parse; the parser's state holds the flags in force and
a group restores its own at its `)`; the size error's `at` is the start
of the first part past the cap none of whose own parts is; `find_all`
carries a byte offset and its character index from match to match;
`replace` reads its replacement once into pieces and keeps only the
slots they name; the cap is exactly 10,000 instructions, the program's
`SAVE 0`, `SAVE 1` and `MATCH` aside; `regex_linear` uses 100,000
characters and a 60 s bound, about 70 times what it takes here, where
the spec's §5 named 20,000; the WASM memory test uses `a{0,60}!`, 61
threads, about 9 s under Node; the golden `regex_api`, which the spec's §5 lists
and its §7 gives no commit, is the replacements' commit's; each dated note,
and this record's Status, takes the day of the commit that writes it;
the generator's P1 rule and the soup's.

### 12. The figures

Locally, on one Linux machine (glibc 2.39, `clang-18` 18.1.3, Node
v22.23.4, no `wasm-opt`), at `594bed59` and at the tip; each figure's
source, a part of the prototype or the plan's replay, is named:

| Measure | Figure |
|---|---|
| The suite, `cargo test --workspace` | 2,903 passed, 1 failed, 9 ignored at `594bed59`, 116 result lines, 316.91 s (part 1); 2,922, 1, 9 at the tip, 117 lines, 354.44 s (part 4); the failure the IPv6 test, no IPv6 on this machine |
| `selfhost.rs` | 73 passed, 3 ignored, at both: 154.97 s at `594bed59`, its one run (part 1); 165.67 s and 183.62 s at the tip, its measurement and its final verification (part 4); on one day, 198.91 s at `594bed59`'s code and 204.18 s at the tip's (+2.65%), the like-for-like pair (the plan's replay); 139.63 s, 152.82 s and 179.5 s in the final verifications of parts 1, 2 and 3, and 146.68 s at part 1's parser commit |
| S0's check of hello world, median of five | debug 0.080 s to 0.105 s (+31%), release 0.034 s to 0.044 s, the base's binaries re-run beside the tip's (part 4); +11% after the parser, part 1, and +29% after the VM, part 2 |
| N's check of hello world, median of five | 0.436 s to 0.565 s (+30%) (part 4) |
| The playground's compile of hello world | first 76.8 ms to 90.1 ms, median of five 37.8 ms to 47.5 ms (part 4), against its 2 s line |
| `nova_playground.wasm` | 2,136,874 to 2,303,530 bytes raw, 673,710 to 715,930 gzipped (+6.3%), no `wasm-opt` here (part 4), against 5,000,000 |
| `nova` | `cargo build`'s 197,017,568 to 197,354,976 bytes; release 27,803,648 to 28,137,296; the test build's 198,514,176 to 202,800,712, by the dev-dependency's features (§7) (part 4) |
| std's code | 4,920 to 6,492 lines natively (+32%), WASM's 4,984 to 6,556 |
| The oracle | 2 seeds, every operation, no disagreement, natively and under Node, 9.81 s in the suite (part 4); exploration in parts 2 and 3, none (§7) |
| The limits | the cap 10,000; realistic patterns 8 to 167 instructions; a `find` at the cap 1.4 to 2.6 s on 10,000 characters, `captures` up to about 12 times that (part 2) |
| Linear time | `regex_linear`, 100,000 characters: 0.85 s run, 0.4 s built, 0.5 s on WASM, against 60 s (part 3) |
| The WASM memory test | 67 MB at its peak, about 9 s, 61 threads on 2,000,000 characters (part 4); one `Some` per thread per step runs it out of memory, as does `chars()` on each call (3.2 GB) |
| The text walk | §4 (part 2) |
| The playground's tests | Node passes in 4,011.3 ms, `regex` compiling in 54.9 ms; Chromium passes, 102 Runs, hello world's first compile 120.3 ms (part 4) |
| The bootstrap | S1 == S2 == S3, 14,341,152 bytes each on the debug runtime; N's `.ll` 13,026,170 bytes from S0, S1 and S2, 13,023,224 at `594bed59` (§9) (part 4) |
| S1's build of the goldens | 158 passed, 9 excluded, 150 at `594bed59`: the eight regex goldens, each S1 binary equal to S0 `--release`'s (part 4) |
| The release walk | 158 passed, 9 excluded, with `clang-18` (part 4) |
| The size | §10 |

**The mutants,** the spec's §5 revised by the prototype, 28, each a
throwaway edit at the tip, `nova` rebuilt after applying it and after
restoring it, the tree clean after each (part 4); and two more on N's
tables, `IMPORTED_STD` and `STD_MODULES`, which the plan's fact-check
added to show the differential's native new cases failing, run the
same way on the plan's split, whose code is the tip's (the plan's
replay): 30. Those of std ran the
regex tests of `run_tests`, `wasm_tests`, `regex_oracle`, `doc_test`
and `stability` under `CI=1`, `NOVA_REQUIRE_NODE=1` and
`NOVA_REQUIRE_CLANG=1` with `clang-18`, so the release walk too; N's
the whole of `selfhost.rs`. A golden named below failed under `nova
run` and `nova build` (and GC stress where marked) and in the WASM gate,
and the release walk failed with it. 28 are caught, each by exactly its
expected tests; one is equivalent; the one that may pass passes:

| Mutant | Caught by | Time |
|---|---|---|
| Greedy `SPLIT`s swapped, each quantifier's preference reversed | `regex_syntax`, `regex_semantics`, `regex_api`, `regex_replace`, `regex_linear`, `regex_tour`; the oracle; std's doc tests | 64 s |
| The `(x+)?` shape dropped for an operand that can match the empty text | `regex_semantics`; the oracle | 71 s |
| The empty-match rule dropped: an empty match where the last one ended kept, the search moving on (as the spec words it, the search never moves) | `regex_semantics`, `regex_replace`, `regex_linear`; the oracle; the doc tests | 67 s |
| The lower-priority threads kept after a `MATCH` | `regex_syntax`, `regex_semantics`, `regex_replace`, `regex_linear`; the oracle; the doc tests | 64 s |
| `$` without `m` matching before a final `\n` | `regex_semantics`; the oracle | 71 s |
| `(?i)` folding a literal by `to_upper` and `to_lower` | `regex_semantics` (`(?i)é` on `É`) | 78 s |
| `\w` taking non-ASCII letters | `regex_semantics` (`\w` on `é`) | 78 s |
| A class folded after it is negated | `regex_syntax`, `regex_semantics`; the oracle | 77 s |
| The flags reset at each `|` | `regex_semantics`; the oracle | 74 s |
| `find`'s offsets in bytes | `regex_syntax`, `regex_semantics`; the oracle; the doc tests | 67 s |
| `RegexError`'s `at` in bytes | `regex_errors`; the doc tests | 78 s |
| The nesting cap at 129; the count cap at 1,001; the size check removed; one of the parser's `Err`s a panic | `regex_errors`, `regex_limits` | 71, 72, 76 and 81 s |
| The size computed only after emitting | `regex_limits` | 78 s |
| A `Some` made in the step loop, one per thread per character | the WASM memory test, after its fix (below) | 81 s, then 83 s |
| `$1a` read as group 1; an unclosed `${` made a panic | `regex_replace`; the oracle | 76 and 68 s |
| `escape` without `#` | `regex_api`, after its fix (below) | 78 s, then 76 s |
| `split` dropping its last piece when empty | `regex_semantics`, `regex_api`; the oracle; the doc tests | 67 s |
| The further capture runs anchored at the text's start, not the match's (in place of the spec's, below) | `regex_semantics`, `regex_replace`, `regex_limits` | 73 s, then 78 s |
| The spec's: the further capture runs not anchored at the match's start | none: equivalent (below) | 77 s |
| P1: the crate's order, an alternation whose branches each start with the same greedy `c?` read as `c?` before the alternation of the rests | `regex_semantics`, its three P1 lines, which then give the crate's answers | 79 s |
| The other text walk: the text decoded with `chars()` on each call | the WASM memory test | 80 s |
| `{n,m}`'s optional copies chained flat (may pass) | none: passes (below) | 81 s |
| N's `WASM_STD_MODULES` without the module | the HIR and resolution differentials over std, their copies with Windows line endings, `both_sides_take_test_in_every_position_alike` | 105 s, then 107 s |
| N's `RESERVED_MODULE_NAMES` without `regex` | the resolution differential, on `a_sibling_named_regex_is_e0093`, and its copy with Windows line endings | 159 s, then 165 s |
| N's `IMPORTED_STD` without `regex` (the plan's) | 20 tests of `selfhost.rs`: the resolution, HIR and MIR differentials and their copies with Windows line endings, the four fuzzers and every other test that compares N's dump of a program with S0's, since `regex` is then glob-imported into every program, as std's other modules are; of the new cases, the reports name the check cases `regex_api.nova`, native and WASM (the MIR dumps' comparison names the golden `regex_api.nova` first), and the three no report names differ when run alone (below) | 232 s, then 172 s |
| N's `STD_MODULES` without the module (the plan's) | 14 tests of `selfhost.rs`: the resolution, HIR and MIR differentials and their copies with Windows line endings, the four fuzzers and four more that compare native dumps, since the native std part then lacks the module; of the new cases, the reports name the check case `regex_api.nova` and `a_glob_import_of_regex_beside_a_programs_match_is_e0002`, and the three no report names differ when run alone (below) | 135 s, then 111 s |

**The two survivors, and their fixes:** the `Some` in the step loop
passed the WASM memory test at its first size, `a{0,30}!`, whose 30
threads taking each character asked about 0.96 GB of 16-byte objects,
under WASM's 1 GiB (1,007.5 MiB at its peak under Node); at `a{0,60}!`
it asks about 1.9 GB and runs out of memory, while the engine keeps to
67 MB. `escape` without `#` passed every test, no text of the goldens,
the doc tests or the oracle holding a `#`; `regex_api` now escapes
`a.b*c (d) #&-~`. Both mutants were run again after the fix, caught.
**The first expectations missed three tests' reach,** each then read
and the expectation corrected before a second run: `regex_limits`
reads group 128 of 128 nested groups, from the further capture runs;
the CRLF copies of both differentials and
`both_sides_take_test_in_every_position_alike` dump N's WASM std part
and run the E0093 case too. **The plan's two** ran first on its split
with no expected set, which their failing tests then became (232 s and
135 s), then by the plan's own command on a later commit of the split
with the same code, each caught by exactly that set (172 s and 111 s). A
report names only the first file whose dumps differ, so the three new
cases no report names, `a_list_import_of_regex.nova`,
`regex_is_seen_only_through_an_import.nova` and `regex_find.nova`, were
each run alone after the plan's second fact-check, through S0 and
through N built as `selfhost.rs` builds it from a copy of `selfhost/`
with each edit, and compared as the resolution and the MIR differentials
compare them: each differs under both edits, and agrees with N built
from a copy without them. Every new case is so shown failing: S23's
reports name the two WASM ones, S24's the E0093 one, S28's and S29's the
check case, S29's the glob import, and these runs the other three. **The
equivalent:** the spec's "second capture
run not anchored at the match's start", as `search(start, false)`: the
match the first run found starts at `start` and is the leftmost, and
every thread from a later start has a lower priority than every thread
from `start`, so the run ends on the same thread, only later; the
replacement mutant, the run anchored at the text's start, is caught.
**The text walk:** the other walk, decoding the text with `chars()` on
each call, is caught by the WASM memory test (16 MB a call, 201 calls),
not "must pass" as the spec's §5 had it. **The one that may pass,** `{n,m}`'s
optional copies chained flat, passes: the flat chain's extra paths have
a lower priority and reach the same program counters, so the matches
and groups stay. **The size computed after emitting** asks gigabytes
for `(?:(?:(?:a{1000}){1000}){1000})`: it ran natively under a 4 GiB
address-space limit, failing at once, and on WASM, out of memory.

**Verification** at the tip (part 4): `cargo fmt`, both of CI's Clippy
commands on Rust 1.97 and 1.100 and the Playground job's on 1.97,
`nova fmt --check std examples selfhost`, 1.78's `cargo check --locked
--workspace` under `-D warnings`, the stability snapshots (22 of std's,
one new) and std's doc tests clean; no workflow step and no
`Cargo.toml` but `nova-cli`'s dev-dependency changed.

### 13. What this pull request's CI runs first

No draft pull request ran, so this pull request's own CI is the first
run of 6.4 on macOS and Windows: the goldens and the WASM gate, the
oracle natively and under Node, `regex_linear` within its bound, the
WASM memory test, and the Selfhost job's lines with the larger std,
which the spec's §4 puts to the user if one is crossed (R4); and the
first run of the Release workflow's builds on this change, which runs
on a pull request that changes `crates/nova-cli/Cargo.toml` and
`Cargo.lock` (`.github/workflows/release.yml:15-26`). Its figures are
the pull request's, not this record's: they are in its body and its
checks, and this record keeps §12's local ones.

### 14. The rule

A std module written in Nova changes N's tables alone, in the same
commit as S0's; N checks it with every program, held by the HIR
differential over std's three parts and P4's check. An imported std
module's name is std's from its first release, weighed by an RFC, or
before `1.0.0` by its spec and ADR. A name added to an imported module
is an addition the CHANGELOG names. The records name `main`'s commits
only, by 8 characters, and pull request numbers; no local path, no
person's name or email, no model identifier.

## Consequences

- **6.6 fuzzes regex through Nova programs** (`docs/phase-6-plan.md:671-674`),
  the oracle's generator and its P1 rule its starting point.
  **Amended 2026-12-18 (branch `claude/loving-archimedes-frtf5q-66`, ADR
  0069):** it does, the oracle's soup and the research's
  hostile atoms through one generated program,
  `std_regex_survives_its_fuzz_inputs` in `crates/nova-cli/tests/fuzz.rs`;
  P1 does not arise, since only `is_match` is compared. The lines this
  cites in the plan now read `docs/phase-6-plan.md:754-758`.
- **Compiling an imported std module only when imported,** in both
  compilers, goes to the backlog: the check cost is every program's
  until then (§10).
- **The spec's §10 items are additions:** byte offsets, `replace_with`,
  `splitn`, `replacen`, a builder with its own limits, `capture_names`,
  pattern sets, anchored or shortest-match searches, Unicode classes,
  Unicode `\w` and folding, verbose mode, POSIX classes, set operations
  and `\u` escapes, each a reserved error now; backreferences,
  look-around, atomic groups, possessive quantifiers, recursion and
  conditionals stay reserved errors, outside a linear engine.
- **Frozen at `1.0.0`:** ASCII classes, character offsets and the
  syntax; widening `\w` or `(?i)` later breaks, while each reserved form
  can be added.
- **The name `regex` is std's,** as `dom` and `ui` are.

## References

- Spec: `docs/superpowers/specs/2026-12-05-phase-6-4-std-regex-design.md`,
  with its dated amendment, and its plan,
  `docs/superpowers/plans/2026-12-05-phase-6-4-std-regex.md`
- `docs/phase-6-plan.md` §1's P9, §3 decisions 5, 11 and 12, §4's 6.4,
  §5's CI time
- ADRs 0025 (the backlog), 0039 and 0040 (WASM's stack and collector),
  0062 (decisions 5 and 12), 0063 (§8, the fixed list), 0064 and 0065
  (§5, the stability page)
- `nova-spec/20-STDLIB.md` §20; `docs/stability.md`'s "Semantic
  versioning"
- The `regex` crate 1.13.1, `regex-syntax` 0.8.11, `regex-automata`
  0.4.18
