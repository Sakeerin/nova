# Phase 6.4: `std/regex`

- **Date:** 2026-12-05. **Status:** approved by the user (2026-12-05), as
  drafted.
- **The user's decisions** of 2026-12-05, R1 to R12, are quoted in §11,
  with the spec's own. By R3 this spec carries the full new text of
  `docs/stability.md`'s paragraphs on additions and imported modules
  (§3.7.4): approving the spec approves the words, as 6.2's and 6.3's
  specs did.
- **Branch:** `claude/loving-archimedes-frtf5q-64`, from `main` at
  `594bed59` (6.3 merged, ADR 0065). Nothing is pushed without the
  user's word.
- **The records' rule:** every record this pull request writes names
  `main`'s commits only, by 8 characters; pull request numbers are
  allowed; no local or scratch path, no person's name or email, no model
  identifier; the user is "the user".
- **Inputs:** `docs/phase-6-plan.md` §1's P9 (`:115-119`), §3 decisions
  5, 11 and 12 (`:326-330`, `:360-378`), §4's 6.4 (`:578-596`), §5's CI
  time (`:764-769`), risks 2, 6 and 7 (`:799-803`, `:816-822`); ADR 0062
  decisions 5, 10 and 12; ADR 0064 and `docs/stability.md`; ADR 0065
  §12 and §14; `nova-spec/20-STDLIB.md` §1 and §18; `std/json/lib.nova`;
  the research of 2026-12-05 at `594bed59`; the 6.1 and 6.3 specs.
  Facts about the `regex` crate were read from its 1.13.1 sources
  (`regex-syntax` 0.8.11, `regex-automata` 0.4.18), the versions
  `Cargo.lock` holds (`:1530-1556`), and are cited "crate", with the
  file and line in that crate.

## 1. What 6.4 delivers

The plan's 6.4 is "the std module P9 adds beside the client"
(`docs/phase-6-plan.md:579`). 6.4 delivers:
1. **`std/regex/lib.nova`,** written in Nova (R1): a parser, a compiler
   and a Pike VM, on both targets and in the playground, with no
   runtime function, builtin or crate. A program reaches it with
   `import regex` (R3); the name `regex` becomes std's.
2. **A documented syntax,** a subset of Perl's as Rust's `regex` crate
   reads it (R9), each left-out form an error that names it; ASCII
   classes and ASCII `(?i)` (R5); matching in time linear in the text
   (R12), within three declared limits (R11).
3. **A compact API** (R7): `Regex::new`, `Regex::escape`, `as_str`,
   `is_match`, `find`, `find_all`, `captures`, `captures_all`,
   `replace`, `replace_all`, `split`; `Match` and `Captures` with
   private fields; `RegexError { message, at }`. Offsets count
   characters (R6); replacements take Rust's `$` forms (R10).
4. **Tests** under `run`, `build`, `--release` and `--target wasm`; the
   `regex` crate 1.13.1 as an oracle on a fixed-seed corpus, natively
   and under Node (R2); a hostile-pattern test (R12).
5. **Docs:** the module's, with an example that runs; `20-STDLIB.md`
   §20 and a dated note; the playground's ninth example (R8);
   `docs/stability.md`'s amendment (R3). **The check cost measured**
   (R4); **ADR 0066** and the notes (§8).

No new CI job, tool or rustup target; one `Cargo.toml` edit and one
`Cargo.lock` line, for the oracle (R2, §4); no error code, a pattern's
error being a value, `RegexError`.

## 2. The starting point

Read at `594bed59`; nothing built. S0 is the Rust compiler under
`crates/`, N the Nova compiler under `selfhost/`, std `std/`.

### 2.1 Nothing regex exists

`git grep -i regex` at `594bed59` finds no Nova regex code, test, golden
or example, only logos's `#[regex]` attributes
(`crates/nova-lexer/src/lib.rs:825-845`), comments and records. "PCRE-compatible" is one index line, `std/regex
PCRE-compatible` (`nova-spec/20-STDLIB.md:25`); no section defines it,
and four dated notes say `std/regex` has none and is not built (`:33`,
`:39`, `:48`, `:2728`). No file, module or package in the repository is
named `regex` (`git ls-files`, `git grep 'name = "regex"'`).

### 2.2 How a std module is embedded, registered, imported and checked

- **Embedded:** one `pub const` per file (`std/lib.rs:10-74`); `ALL`,
  the 21 documented modules (`:76-100`); a test holds every `.nova` file
  embedded, 25 (`:107-150`), and the crate's docs say "all 25 files"
  (`:5`).
- **Registered:** `STD_MODULES`, 21 entries named `$std.*` so no
  `import` can name them (`crates/nova-resolver/src/lib.rs:2821-2857`);
  `WASM_STD_MODULES`, 16, in native's order (`:2891-2916`);
  `IMPORTED_STD`, `dom`, `ui`, `ui::html`, `ui::router`, `ui::ssr`
  (`:2918-2929`); `RESERVED_MODULE_NAMES`, `["dom", "ui"]`
  (`:2931-2933`); `STD_INTERNAL` (`:2935-2938`). N mirrors all five
  (`selfhost/src/builtins.nova:442-510`); the package manager mirrors the
  reserved names (`crates/nova-pm/src/name.rs:12-16`), held equal by
  `crates/nova-driver/src/program.rs:845-858`. A test reads
  `STD_MODULES[10]` as `std/time` (`crates/nova-driver/src/lib.rs:2441-2455`).
- **Imported:** every std module but the imported and internal ones is
  glob-imported into every module, last, so a program's own item wins
  (`crates/nova-resolver/src/lib.rs:2276-2296`); an imported module
  globs into none. `import ui` binds every public name, `import
  ui::{signal}` some (`:3857-3920`). A module or dependency named for a
  reserved name is E0093 (`crates/nova-driver/src/program.rs:625-648`;
  N `selfhost/src/loader.nova:526`); a package of that name is refused,
  "`ui` is the name of a std module, which `import ui` names"
  (`crates/nova-pm/src/name.rs:46-51`).
- **A glob import does not let a program's item win:** a module that
  defines `Match` and writes `import lib`, where `lib` exports `Match`,
  gets E0002, "type `Match` is already defined or imported in this
  module" (`crates/nova-resolver/src/lib.rs:4092-4110`; test
  `:4491-4520`). `docs/stability.md` exempts only new prelude names
  (`:114-117`) and method reach (`:117-119`).
- **Checked, imported or not (the research's finding, re-verified):**
  the resolver merges every parsed std module of the target into the
  program (`crates/nova-resolver/src/lib.rs:2119-2150`); `check_with`
  builds its checker with nothing shared
  (`crates/nova-typeck/src/check.rs:162-166`), and `check_bodies` checks
  the program's bodies, then std's, all of them, stopping before std's
  only when std's tables are shared (`:3268-3300`). `nova check`, `run`,
  `build` and `test` call `check_with`
  (`crates/nova-driver/src/lib.rs:1576-1583`), and so does the playground
  (`crates/nova-playground/src/lib.rs:182-189`); only the hidden dumps
  share std's check (`crates/nova-driver/src/lib.rs:330-345`, `:440-450`).
  N's driver checks std's bodies with every program too
  (`selfhost/src/driver.nova:352-357`; `selfhost/src/typeck_body.nova:141-152`).
  So `ui::ssr`, imported by name, is type-checked in every native
  program today.
- **Emitted only if reached:** MIR instantiates what is "reachable from
  `main`", from a worklist seeded there (`crates/nova-mir/src/mono.rs:1-2`,
  `:98-121`, `:179`); every backend takes that MIR. **So only code
  generation skips an unused module;** its parse, resolution and full
  body check are paid by every program, imported or prelude. The plan's
  "imported ... so a program that does not use it pays nothing"
  (`docs/phase-6-plan.md:584-585`) holds for binaries, not for compile
  time, and §5's "if regex joins the prelude" (`:765`) is the same cost
  either way.
- **For scale:** native std is 13,661 lines, 4,920 of them code; WASM's
  11,137 and 4,984; `std/json/lib.nova` 1,639 lines, 85,833 bytes (awk
  count of lines neither blank nor `//`, at `594bed59`); a module of
  900 to 1,400 code lines, the research's estimate, adds 18% to 28% to
  the code every program checks. "S0 checks hello world, with all of
  std, in 0.13 s as a debug build" (`docs/phase-5-plan.md:182-183`).

### 2.3 Strings and patterns in Nova's literals

- **Normal strings** know `\n \t \r \" \\ \0 \u{...}` and no other
  escape: any other is a lex error (`crates/nova-lexer/src/lib.rs:337-400`),
  so `"\d+"` does not compile. `${` opens interpolation (`:317-330`,
  `:333-336`); a `$` not before `{` is literal, and there is no `\$`.
- **Raw strings** `r"..."`, `r#"..."#` and more `#`s take every
  character as written, with no escape and no interpolation
  (`:279-286`, `:423-466`); N lexes them alike
  (`selfhost/src/lexer.nova:443-447`, `:575-611`); S0's parser makes one
  a plain string literal (`crates/nova-parser/src/grammar.rs:2555-2559`);
  the formatter prints a literal as written
  (`crates/nova-fmt/src/print/expr.rs:63`). Raw strings appear in the
  selfhost cases only (`crates/nova-cli/tests/selfhost/cases/raw_strings_and_holes.nova:3`),
  never in std, examples or goldens. So `Regex::new(r"(\d{4})-(\d{2})")`
  compiles in both compilers, and a replacement `"${1}"` in a normal
  string silently becomes `"1"`.
- **Char literals** admit only `\n \t \r \\ \' \0`
  (`std/json/lib.nova:1326-1331`; `std/core/lib.nova:728-732`).

### 2.4 The oracle crate

`regex` 1.13.1 is in `Cargo.lock` (`:1530-1539`) with `regex-automata`
0.4.18, `regex-syntax` 0.8.11 (`:1541-1556`), `aho-corasick` and
`memchr`, reached only through `criterion` (`:467-490`, `"regex"` at
`:484`), a dev-dependency of `nova-lexer` alone
(`crates/nova-lexer/Cargo.toml:23-26`). Its `rust-version` is 1.65
(crate `Cargo.toml:14`), under the MSRV, 1.78 (`Cargo.toml:13`).
`nova-cli`'s list in `Cargo.lock` is `:962-988`. The MSRV job runs
`cargo check --locked --workspace` without `--all-targets`
(`.github/workflows/ci.yml:525`), compiling no dev-dependency. The
Release workflow runs, all but its publish, on a pull request that
changes `crates/nova-cli/Cargo.toml` or `Cargo.lock`
(`.github/workflows/release.yml:15-26`).

### 2.5 The playground

`tools/playground/examples.txt:7-14` holds eight examples, 6.1's B8,
each `name | label | source | expected`; `build.mjs` writes
`examples.json` from it (`:78-93`), prints "8 files, 8 examples"
(`:96`) and fails at 5,000,000 bytes gzipped (`:24`, `:102-104`). Node
runs every example (`tests/playground/node.mjs:63-80`), Chromium every
console example, failing if hello world's first compile takes 2 s
(`tests/browser/playground.mjs:169`, `:177-181`). The names are
asserted by `the_fixed_list_holds_eight_examples_each_path_there`, and
each example is compiled by the playground and by `nova build --target
wasm`, byte for byte (`crates/nova-playground/tests/the_same_as_nova_driver.rs:146-209`).
In CI the compiler was 657,316 bytes gzipped
(`docs/adr/0063-the-playground.md:241-243`); hello world compiled in
62.9 ms, median of five under Node (`:222-226`). The playground checks
with `WASM_STD_MODULES` and embeds every native std text
(`crates/nova-resolver/src/lib.rs:2778-2795`).

### 2.6 What std already does, and what Nova offers an engine

- **json's shapes:** `JsonError { pub msg, pub at }`, `at` a character
  index (`std/json/lib.nova:58-74`); a recursive parser whose nesting is
  capped at 128 as "a declared contract" (`:76-114`); the failure carried
  in a field, the first one winning (`:654-665`, `:703-705`); module docs with an
  example that runs (`:1-33`) and item docs with their own (`:604-641`).
  No std error implements `Display` or `Debug` (`grep 'impl Display
  for'`: primitives and `StringBuilder` only).
- **Strings:** every index std gives counts characters; `chars()`
  decodes once; `byte_at` and `byte_slice` are constant time;
  `StringBuilder` builds linearly (`nova-spec/20-STDLIB.md:2957-3131`).
- **Costs** (`docs/phase-5-plan.md:168-183`): every `Ok`, `Some` and
  record is boxed; allocation is 60 to 70% of a Nova lexer's
  instructions; string literals allocate on each evaluation; Nova runs
  about 5x slower than Rust. **On WASM a long computation within one
  turn does not collect,** and only an `async fn main` has turns
  (`docs/adr/0040-the-wasm-collector-and-executor.md:40-43`): a
  synchronous `main` never collects. Recursion on WASM is bounded by
  V8's stack, about 1 MB (`docs/adr/0039-the-wasm-backend.md:104-106`).
- **Language:** `Int` is i64; neither compiler has `loop`, `if let`,
  `while let`, record or array patterns, `as` casts or generic traits
  (`docs/adr/0061-phase-5-boundary.md:377-386`); `with`, `is` and `as`
  are keywords (S0's lexer's token list).

## 3. The design, part by part

### 3.1 The module and every place that lists it (R1, R3)

`std/regex/lib.nova`, imported: `import regex` brings `Regex`, `Match`,
`Captures` and `RegexError`; `import regex::{Regex}` brings some. Each
list that must change:

1. **`std/lib.rs`:** `pub const REGEX: &str = include_str!("regex/lib.nova");`
   between `PROCESS` and `STRINGS`, documented "`std/regex/lib.nova`:
   regular expressions, which a program imports"; `ALL` becomes
   `[(&str, &str); 22]` with `("regex", REGEX)` after `process`
   (`:78`); the test's 25 becomes 26 (`:149`), and "all 25 files" "all
   26 files" (`:5`).
2. **S0's resolver** (`crates/nova-resolver/src/lib.rs`):
   `STD_MODULES` `[_; 22]`, `("$std.regex", nova_std::REGEX)` appended
   last, so every module index and `STD_MODULES[10]` stay; its doc
   comment names `std/regex` among the imported (`:2821-2834`).
   `WASM_STD_MODULES` `[_; 17]`, the same entry after `$std.ui.router`
   and before `$std.rt`, keeping native's relative order; its doc
   comment says so (`:2891-2898`). `IMPORTED_STD` `[_; 6]`, `("regex",
   "$std.regex")` appended. `RESERVED_MODULE_NAMES` `[&str; 3] = ["dom",
   "ui", "regex"]`. The unit test `a_wasm_build_compiles_wasms_std_modules`
   gains `"$std.regex"` before `"$std.rt"` (`:4692-4727`).
3. **`nova-pm`:** `STD_MODULE_NAMES: [&str; 3] = ["dom", "ui", "regex"]`
   (`crates/nova-pm/src/name.rs:16`); `crates/nova-pm/tests/manifest.rs:113-114`
   gains `("name", "\"regex\"", "is the name of a std module")`;
   `crates/nova-cli/tests/project.rs:424`'s refused names gain `"regex"`.
4. **N** (`selfhost/src/builtins.nova`): `("$std.regex",
   "regex/lib.nova")` appended to `STD_MODULES` (`:444-466`) and placed
   before `$std.rt` in `WASM_STD_MODULES` (`:469-486`); `("regex",
   "$std.regex")` appended to `IMPORTED_STD` (`:498-504`);
   `RESERVED_MODULE_NAMES` `["dom", "ui", "regex"]` (`:507`).
5. **`nova-doc`'s unit test** `std_is_one_package_of_modules_primitives_and_builtins`:
   `"regex"` after `"process"` (`crates/nova-doc/src/model.rs:1480-1505`).
6. **The doc-test list:** `MODULES` `[&str; 19]` with `"regex"` after
   `"process"` (`crates/nova-cli/tests/doc_test.rs:371-390`).
7. **The stability snapshot** `crates/nova-cli/tests/snapshots/stability__std_regex.snap`,
   new (§5); until it exists the suite fails, "a page added" (ADR 0064
   `:404-410`).
8. **The differential's apart list:** `["dom", "ui", "regex"]`
   (`crates/nova-cli/tests/selfhost.rs:2660`) and its comment
   (`:2606-2612`), for §5's E0093 case.
9. **The playground's list** is §3.8's, **the gate's** §5's.
   **Automatic:** `nova doc` (std's analysis covers `STD_MODULES`,
   `crates/nova-doc/src/model.rs:340-386`), the language server's std
   cache (`crates/nova-lsp/src/std_cache.rs:15-23`), the selfhost corpus
   (`crates/nova-cli/tests/selfhost.rs:548-565`), the release and S1
   golden walks (`crates/nova-cli/tests/golden/shared.rs:170-205`), the
   `nova-std` package (`std/Cargo.toml` lists no `include`), and the
   playground's embedded text.

**The counts that change in `std/lib.rs`:** 21 to 22 modules in `ALL`,
25 to 26 files twice. In the resolver and N: 21 to 22, 16 to 17, 5 to
6, 2 to 3; in `nova-pm`, 2 to 3.

**The reserved name, weighed** (`docs/stability.md:121-123` asks an
RFC that weighs it; before `1.0.0` "an approved design spec and ADR ...
stand in for an RFC", `docs/stability.md:192-197`, ADR 0062 decision 5,
`docs/adr/0062-phase-6-scope.md:146-156`, and
`docs/rfcs/README.md:28-30`; so this section and ADR 0066 are that
weighing):
- **What it costs:** a project module `regex.nova` that an `import`
  reaches, or a dependency named `regex`, is E0093, "`regex` is the name
  of a std module, so no module may take it: rename ..."; `nova new
  regex` and a manifest named `regex` are refused, as `ui` is. A
  library wrapping another engine takes another name. In the repository
  nothing is named `regex` (§2.1); outside it, the package index was not
  checked (no network).
- **What it buys:** `Regex`, `Match`, `Captures` and `RegexError` stay
  out of every other module's scope, where the prelude would put them
  (and `Match` is a name programs use); the plan's choice
  (`docs/phase-6-plan.md:584-585`) and `dom`'s and `ui`'s precedent. The
  compile cost is the same either way (§2.2).
- **The glob import's exposure:** a module that writes `import regex`
  and has its own `Match` gets E0002; the docs show `import
  regex::{Regex}` first, and §3.7.4's amendment makes a later name added
  to `regex` an addition the CHANGELOG names, as method reach is.

### 3.2 The syntax (R9)

A pattern is read character by character, every character a Unicode
scalar value. Whitespace and `#` are literal (there is no verbose mode).
The grammar, where `char` is any character:

```ebnf
pattern     = alternation ;
alternation = concat , { "|" , concat } ;          (* empty branches allowed *)
concat      = { piece } ;
piece       = atom , [ quantifier ] ;
quantifier  = ( "*" | "+" | "?" | counted ) , [ "?" ] ;   (* "?" makes it lazy *)
counted     = "{" , count , [ "," , [ count ] ] , "}" ;
count       = digit , { digit } ;                  (* 0 to 1,000; no spaces *)
atom        = literal | "." | class | perl | anchor | group | setflags ;
group       = "(" , [ "?:" | "?P<" name ">" | "?<" name ">" | "?" flags ":" ] ,
              alternation , ")" ;
setflags    = "(?" , flags , ")" ;
flags       = flag , { flag } , [ "-" , flag , { flag } ] | "-" , flag , { flag } ;
flag        = "i" | "m" | "s" ;
name        = ( letter | "_" ) , { letter | digit | "_" } ;   (* ASCII *)
anchor      = "^" | "$" | "\A" | "\z" | "\b" | "\B" ;
perl        = "\d" | "\D" | "\w" | "\W" | "\s" | "\S" ;
literal     = char - ( "\" | "." | "+" | "*" | "?" | "(" | ")" | "|" | "[" | "{" | "^" | "$" )
            | escape ;
escape      = "\" , punct | "\a" | "\f" | "\t" | "\n" | "\r" | "\v"
            | "\x" , hex , hex | "\x{" , hex , { hex } , "}" ;
punct       = any ASCII character but a letter, a digit, "<" or ">" ;
class       = "[" , [ "^" ] , { "-" } , [ "]" ] , { item } , "]" ;
item        = range | member ;
range       = cchar , "-" , cchar ;
member      = cchar | perl ;
cchar       = char - ( "\" | "[" | "]" ) | escape ;
```

**Escapes.** `\a` is U+0007, `\f` U+000C, `\t` U+0009, `\n` U+000A,
`\r` U+000D, `\v` U+000B. `\x7F` takes exactly two hex digits; `\x{...}`
one or more, the value a scalar value (not U+D800 to U+DFFF, not past
U+10FFFF). A `\` before an ASCII character that is not a letter, a
digit, `<` or `>` stands for that character (`\.`, `\\`, `\ `, `\#`).
Every other `\` sequence is an error, so a new escape can come later as
an addition (`docs/stability.md:106-112`). `]` and `}` outside a class
are literal; `{` is always a quantifier's start, as in Rust.

**Classes.** After `[` and an optional `^`, any number of `-` are
literal; then, if none was, a first `]` is literal. A `-` makes a range
when an item stands before it and the next character is neither `]`
nor `-`; otherwise it is literal (`[a-]`, `[-a]`). Inside, the escapes
above and the Perl classes may appear; a range's ends must be single
characters, the first not after the second. `[` inside a class, and the
pairs `&&`, `--` (after the leading run) and `~~`, are errors: Rust
reads them as nested classes and set operations (crate
`regex-syntax/src/ast/parse.rs:1877-1990`), so an error keeps the two
from disagreeing in silence. A class matching nothing (`[^\x00-\x{10FFFF}]`)
is allowed and never matches.

**Perl classes, ASCII (R5):** `\d` is `[0-9]`, `\w` `[0-9A-Za-z_]`,
`\s` `[\t\n\v\f\r ]`, and `\D \W \S` their complements over every
character: Rust's ASCII definitions (crate
`regex-syntax/src/hir/translate.rs:1319-1345`).

**Anchors:** `^` matches at the text's start, or with `m` also after
each `\n`; `$` at the text's end, or with `m` also before each `\n`.
**Without `m`, `$` does not match before a final `\n`:** Rust's and
RE2's reading, a departure from PCRE's (§3.10). `\A` and `\z` match at
the start and the end whatever the flags. `\b` matches where one side
is an ASCII word character and the other is not (the text's ends count
as not); `\B` where both sides agree.

**Quantifiers:** `*`, `+`, `?`, `{n}`, `{n,}`, `{n,m}`, greedy, and each
lazy with a `?` after it. A quantifier may follow any atom but a flag
group, an anchor included (`^*`, as Rust). After a quantifier and its
optional `?`, a `+` after a greedy one is the possessive error, and any
other quantifier the stacked one. Counts are at most 1,000 (§3.6).

**Groups:** `(...)` captures, numbered from 1 by its `(` in the
pattern; `(?P<name>...)` and `(?<name>...)` capture with a name too,
each name once; `(?:...)` groups without capturing.

**Flags:** `i` (ASCII case-insensitive, §3.3), `m` (multi-line anchors),
`s` (`.` matches `\n`). `(?flags)` sets and clears them from there to
the end of the enclosing group, across later `|` branches, as Rust and
PCRE do; `(?flags:...)` for the group alone; `(?i-s)` sets `i` and
clears `s`.

**Errors.** `Regex::new` stops at the first problem and returns
`RegexError { message, at }`, `at` the index, in characters, of the
character named below. The words are outside the promise
(`docs/stability.md:60-64`): §5's golden holds them. The shared
mistakes take Rust's words (crate `regex-syntax/src/ast/mod.rs`, the
`Display` of `ErrorKind`); the reserved forms take Nova's own:

| Pattern | `message` | `at` |
|---|---|---|
| `a)` | `unopened group` | the `)` |
| `(a`, `((a)` | `unclosed group` | the innermost unclosed `(` |
| `[a` | `unclosed character class` | the `[` |
| `*a`, `a\|*`, `(+)`, `(?i)*` | `repetition operator missing expression` | the operator |
| `a{`, `a{2`, `a{2,3` | `unclosed counted repetition` | the `{` |
| `a{x}`, `a{,2}`, `a{ 2}`, `a{2,x}` | `repetition quantifier expects a valid decimal` | the character where a digit was due |
| `a{3,2}` | `invalid repetition count range, the start must be <= the end` | the `{` |
| `a{1001}` | `repetition count too large: the limit is 1,000` | the count's first digit |
| `a**`, `a+?*`, `a*{2}`, `a??+` | `a quantifier cannot follow another quantifier` | the second quantifier |
| `a*+`, `a++`, `a?+`, `a{2}+` | `possessive quantifiers are not supported` | the `+` |
| `[b-a]` | `invalid character class range, the start must be <= the end` | the range's first character |
| `[\d-z]`, `[a-\w]` | `invalid range boundary, must be a literal` | the boundary's `\` |
| `[\b]`, `[\A]` | `invalid escape sequence found in character class` | the `\` |
| `[a[b]]`, `[[a]]` | `nested classes are not supported; escape the [ as \[` | the inner `[` |
| `[[:alpha:]]` | `POSIX classes such as [:alpha:] are not supported` | the inner `[` |
| `[a&&b]`, `[a--b]`, `[a~~b]` | `class set operations (&&, --, ~~) are not supported` | the pair's first character |
| `a\` | `incomplete escape sequence, reached end of pattern prematurely` | the `\` |
| `\xZ0`, `\x{4G}` | `invalid hexadecimal digit` | that character |
| `\x{}` | `hexadecimal literal empty` | the `{` |
| `\x{D800}`, `\x{110000}` | `hexadecimal literal is not a Unicode scalar value` | the `\` |
| `\q`, `\G`, `\Z`, `\K`, `\R`, `\X`, `\h`, `\e`, `\u`, `\<`, `\>`, `\é` | `unrecognized escape sequence` | the `\` |
| `\0` to `\9`, `\k<n>`, `\g1` | `backreferences are not supported` | the `\` |
| `\pL`, `\p{Greek}`, `\P{L}` | `Unicode classes are not supported` | the `\` |
| `\b{start}` | `special word boundaries are not supported` | the `\` |
| `(?=a)`, `(?!a)`, `(?<=a)`, `(?<!a)` | `look-around, including look-ahead and look-behind, is not supported` | the `(` |
| `(?P=n)` | `backreferences are not supported` | the `(` |
| `(?>a)` | `atomic groups are not supported` | the `(` |
| `(?R)`, `(?1)`, `(?+1)`, `(?-1)`, `(?&n)`, `(?P>n)` | `recursion is not supported` | the `(` |
| `(?(1)a)` | `conditionals are not supported` | the `(` |
| `(?#note)` | `comments (?#...) are not supported` | the `(` |
| `(?x)`, `(?x:a)` | `verbose mode (?x) is not supported` | the `x` |
| `(?U)`, `(?u)`, `(?iR)` | `the flag U is not supported; the flags are i, m and s` (its letter) | the letter |
| `(?q)`, `(?\|a)`, `(?Pa)` | `unrecognized flag` | the first character that is not a flag |
| `(?)` | `empty flag group` | the `(` |
| `(?i-)`, `(?-)` | `dangling flag negation operator` | the `-` |
| `(?--i)`, `(?i-m-s)` | `flag negation operator repeated` | the second `-` |
| `(?ii)`, `(?i-i)` | `duplicate flag` | the second letter |
| `(?<>a)` | `empty capture group name` | the `>` |
| `(?<1a>x)`, `(?<a.b>x)` | `invalid capture group character` | that character |
| `(?<a` | `unclosed capture group name` | the `<` |
| `(?<a>x)(?<a>y)` | `duplicate capture group name` | the second name's first character |
| 129 nested `(` | `groups nest too deeply: the limit is 128` | the 129th `(` |
| a program past the cap | `the pattern is too large: it compiles to more than 10,000 instructions` | the start of the smallest part whose program passes it (§3.6) |

`(?R)` alone is read as PCRE's recursion; `R` among other flags as an
unsupported flag. Every form in the table that Rust's crate also
refuses is "both error" for the oracle; those Rust accepts with another
meaning (`a**`, `a*+`, `(?x)`, `(?R)`, `[[:alpha:]]`, `[a&&b]`, `\pL`,
`\<`, `a{ 2}`, depth 129 to 250) are never generated (§5).

### 3.3 The semantics (R5, R6)

- **Leftmost-first:** of the matches starting leftmost, the one the
  pattern prefers: an alternation's first branch, a greedy quantifier's
  longest and a lazy one's shortest, in the order a backtracking engine
  would try them. Perl's, RE2's and Rust's rule (crate
  `regex/src/lib.rs:713-733`), not POSIX's leftmost-longest.
- **`(?i)`, ASCII (R5):** an ASCII letter matches either case, in
  literals and in classes; a class is folded before it is negated, so
  `(?i)[^a]` matches neither `a` nor `A` (crate
  `regex-syntax/src/hir/translate.rs:1153-1173`). Every other character
  matches only itself: `(?i)é` does not match `É`, and `(?i)k` does not
  match U+212A, where Rust's Unicode folding would (§3.10).
- **`.`** matches one character, never `\n` unless `s`.
- **Offsets count characters (R6):** `Match::start` and `end` are
  character indices into the text, as every index std's string API
  gives (`std/strings/lib.nova:3-9`) and as `JsonError.at` is; `end` is
  exclusive. A `Match` holds its text, so a caller needs no `slice`,
  which decodes the whole string each call. Rust's are byte offsets.
- **Captures:** a group that took part holds where it last matched (in
  `(a)*` on `aa`, group 1 is `1..2`); a group that did not is `None`.
- **Successive matches** (`find_all`, `captures_all`, `split`,
  `replace_all`), Rust's rule (crate
  `regex-automata/src/util/iter.rs:422-443`, `:644-680`): each search
  starts where the last match ended; an empty match ending where the
  last match ended is dropped, and the search runs again one character
  later. So `a*` on `baaa` gives `0..0` and `1..4`, and `""` on `ab`
  gives `0..0`, `1..1` and `2..2`. Assertions see the whole text, so a
  later search's `^` does not match at its start.
- **`split`'s pieces** (crate `regex-automata/src/meta/regex.rs:2234-2256`):
  the text before the first match, between each two, and after the
  last, each kept even when empty: `\s*,\s*` on `a , b,` gives `["a",
  "b", ""]`, `,` on `""` gives `[""]`, and `""` on `ab` gives `["", "a",
  "b", ""]`. **It differs from `String::split`,** whose empty separator
  gives the characters alone and `"".split("")` `[]`
  (`nova-spec/20-STDLIB.md:3054-3057`); the docs say so.
- **A `String` is always UTF-8** (`std/bytes/lib.nova:3-5`): no match
  splits a character (crate `regex/src/lib.rs:765-773` needs a rule).

### 3.4 The API (R7)

Every public item, its signature and its doc comment's first line:

```nova
/// A compiled pattern, checked once, then matched against any number of texts.
pub record Regex { /* private: the pattern, the program, the group names */ }
impl Regex {
    /// Compiles `pattern`, or returns a `RegexError` saying what is wrong and where.
    pub fn new(pattern: String) -> Result<Regex, RegexError>
    /// `text` with every character a pattern gives a meaning escaped.
    pub fn escape(text: String) -> String
    /// The pattern this `Regex` was compiled from, as given.
    pub fn as_str(self) -> String
    /// Whether the pattern matches anywhere in `text`.
    pub fn is_match(self, text: String) -> Bool
    /// The first match in `text`, or `None`.
    pub fn find(self, text: String) -> Option<Match>
    /// Every match in `text`, left to right, none overlapping another.
    pub fn find_all(self, text: String) -> [Match]
    /// The first match in `text` with its groups, or `None`.
    pub fn captures(self, text: String) -> Option<Captures>
    /// Every match in `text` with its groups, left to right.
    pub fn captures_all(self, text: String) -> [Captures]
    /// `text` with its first match replaced by `replacement`, its `$` forms expanded.
    pub fn replace(self, text: String, replacement: String) -> String
    /// `text` with every match replaced by `replacement`, as `replace` does one.
    pub fn replace_all(self, text: String, replacement: String) -> String
    /// The pieces of `text` between the matches, left to right.
    pub fn split(self, text: String) -> [String]
}
/// A match: where it starts and ends, in characters, and the text it covers.
pub record Match { /* private: start, end, text */ }
impl Match {
    /// The index of the match's first character in the text, from 0.
    pub fn start(self) -> Int
    /// The index just past the match's last character.
    pub fn end(self) -> Int
    /// The text the match covers.
    pub fn text(self) -> String
}
/// A match with its groups: group 0 is the whole match, then each `(` in order.
pub record Captures { /* private: each group's match, the names */ }
impl Captures {
    /// Group `i`'s match, or `None` if it did not take part or does not exist.
    pub fn get(self, i: Int) -> Option<Match>
    /// The match of the group named `name`, or `None`, as `get`.
    pub fn name(self, name: String) -> Option<Match>
    /// The number of groups, group 0 included.
    pub fn len(self) -> Int
}
/// The error `Regex::new` returns for a pattern it does not accept.
pub record RegexError {
    /// What is wrong, such as `unclosed group`; the words may change in any release.
    pub message: String,
    /// Where in the pattern the problem was found, in characters from 0.
    pub at: Int,
}
```

- **`Regex::new` returns `Result<Regex, RegexError>`** and is total
  (§3.6). **`escape` is associated,** `Regex::escape(text)`, so `import
  regex` globs no free `escape`; it puts `\` before each of `\ . + * ?
  ( ) | [ ] { } ^ $ # & - ~`, as the crate's `escape` (crate
  `regex-syntax/src/lib.rs:213-221`, `:262-268`), which the oracle
  compares.
- **Sequences are arrays,** as `String::split` gives. The research's
  `with` is a keyword: the parameter is `replacement`.
- **Private fields on `Regex`, `Match` and `Captures`,** so fields can
  be added (`docs/stability.md:108-111`). `Regex` holds no mutable
  state: every method takes `self`, and a `Regex` can be shared.
  `Captures::len` counts every group, so `get(i)` for `i` below it is
  each group, and any other `i` `None`.
- **`RegexError { message, at }`** is `JsonError`'s shape with std's
  usual `message`; no `kind` sum, since a variant added later breaks
  (`docs/stability.md:110`); the words outside the promise, said in the
  field's docs.
- **No `Display`, `Debug`, `Eq` or `Clone` impl,** as no std error has
  one; one can be added later (`docs/stability.md:98-100`). No public
  sum, free function or constant.

### 3.5 Replacements (R10)

`replace` and `replace_all` copy `replacement`, reading each `$`
(crate `regex-automata/src/util/interpolate.rs:94-134`, `:260-326`):
- `$$` is one `$`.
- `${ref}`: the characters up to the next `}` are a reference. With no
  `}` after it, the `$` is literal and the rest is read on.
- `$ref`: the longest run of ASCII letters, digits and `_` after the
  `$` is the reference, so `$1a` names a group `1a`, not group 1 then
  `a`.
- A `$` before any other character, or at the end, is literal.
- A reference of ASCII digits is a group number (Rust also reads one
  `+` before the digits of a braced one as a number, so `${+1}` is
  group 1, and Nova does too); any other is a name. A group that does
  not exist, or did not take part, and a name no group has, give the
  empty text. No `$` form is an error.

The docs warn, with an example: in a normal string `"${1}"` is
interpolation, the string `1`, and `"${name}"` interpolates `name` or
fails with E0001; write the braced forms in a raw string:

```nova
let re = Regex::new(r"(?<y>\d{4})-(?<m>\d{2})").unwrap()
assert_eq(re.replace_all("2026-12", r"${m}/${y}"), "12/2026")  // raw: kept as written
assert_eq(re.replace_all("2026-12", "$2/$1"), "12/2026")        // no brace: either string
```

### 3.6 The engine and its limits (R11, R12)

**The parser:** recursive descent over the pattern's characters, its
failure carried in a field with the first one winning, as json's
(`std/json/lib.nova:654-665`, `:703-705`). Flags are resolved as it reads: each
literal, class, `.` and anchor is stored with the flags in force, and a
group restores the flags it began with at its `)`. A class is resolved
to sorted, merged ranges of scalar values, folded (with `i`), then
negated. The AST is a private sum whose variant names are none of the
prelude's (`Array`, `Bool`, `Number`, `Object`, `String`, `Null` are in
every module's scope, `std/json/lib.nova:43-58`), each node keeping its
start index. **Nesting:** each `(` deepens one level; the 129th open
level is an error, the cap json declares (`std/json/lib.nova:76-114`)
and the source parser's P0002 line (`crates/nova-parser/src/lib.rs:39`),
known to survive V8's stack at 128 (`crates/nova-cli/tests/wasm_tests.rs:2068-2069`).
Rust's own cap is 250 (crate `regex-syntax/src/ast/parse.rs:141`).

**Normalising, as Rust's HIR does** (crate
`regex-syntax/src/hir/mod.rs:378-397`): a repetition whose operand can
match only the empty text has its minimum and maximum cut to at most 1;
`x{0}` and `x{0,0}` compile to nothing (the groups inside keep their
numbers and never take part); `x{1}` and `x{1,1}` are `x`.

**The compiler:** a flat program in three `[Int]` arrays, `op`, `x` and
`y`, and the classes' ranges in a fourth with a start and end per
class. The instructions:

| `op` | Meaning |
|---|---|
| `CHAR c` | the character `c` |
| `CLASS k` | a character in class `k` (sorted ranges, searched by halves) |
| `ANY` | any character (`.` with `s`) |
| `ANY_NL` | any character but `\n` |
| `SPLIT x y` | try `x`, then `y` |
| `JMP x` | go to `x` |
| `SAVE k` | record the position in slot `k` |
| `ASSERT a` | `\A`, `\z`, line start, line end, `\b` or `\B` holds here |
| `MATCH` | a match |

A literal under `i` that is an ASCII letter compiles to a two-character
`CLASS`. Repetitions take Rust's shapes (crate
`regex-automata/src/nfa/thompson/compiler.rs:1166-1360`), so the threads'
priorities, and with them the matches and groups, are Rust's: `x?` is
`SPLIT x, next` (lazy: `next, x`); `x+` is `x` then `SPLIT back, next`;
`x*` is `L: SPLIT x, next` with `x` jumping to `L` when `x` cannot match
the empty text, and `(x+)?` when it can (Rust's issue 779); `x{n}` is
`n` copies; `x{n,}` is `n - 1` copies then `x+` (`x{0,}` is `x*`);
`x{n,m}` is `n` copies, then `m - n` optional copies nested, each one's
skip going to one shared end; an alternation's branches are `SPLIT`s in
order. Before emitting, the compiler computes each node's size bottom up,
saturating just past the cap, and fails if the whole passes it; so no
array is allocated for a program too large. **The program-size cap is
about 10,000 instructions,** its exact figure fixed in the prototype
(§6) and written in the docs and the error's words; it bounds memory
and time when counts are stacked through groups
(`(?:(?:a{1000}){1000}){1000}`). **Counts:** each at most 1,000, parsed
with a digit cap, so no `Int` overflows.

**The Pike VM** (Russ Cox's design, as Rust's PikeVM): two thread lists,
each a sparse set over the program (a `dense` and a `sparse` `[Int]`,
cleared by a count), and per list a table of capture slots, a row per
program counter. A step takes the threads in priority order; a
consuming instruction that matches the character adds its successor to
the next list, following `JMP`, `SPLIT`, `SAVE` and `ASSERT` at once
with an explicit stack in an `[Int]` (no recursion), each program
counter at most once per position. A `MATCH` records the match and
drops every lower-priority thread. A new thread starts at each position
until a match is found. `-1` marks an unset slot.
- **Slots per run:** `is_match` and `find` keep 2; `captures` keeps at
  most 64 per run (group 0 and 31 others). A pattern with more groups
  runs again over the match, anchored at its start, for each further 32
  groups: a thread's priority never depends on its slots, so each run
  ends on the same thread. Memory per run is at most the program's size
  times 64 slots, twice, about 10 MB at the cap.
- **No allocation in the step loop:** every array is allocated once per
  call, before the first step; no `Some`, `Ok`, tuple, record, closure
  or string literal is made inside it. **Why:** each of those is boxed
  (`docs/phase-5-plan.md:175-180`), and on WASM a synchronous `main`
  never collects (`docs/adr/0040-the-wasm-collector-and-executor.md:40-43`),
  so per-step garbage would grow with the text's length times the
  threads, up to "out of memory" at 1 GB, not merely cost time.
- **The text's walk:** either `chars()` once per call (8 bytes a
  character) or `byte_at` with UTF-8 decoded in Nova, byte offsets
  turned into character offsets for a `Match`, chosen by the
  prototype's measurement (§6). The match's text comes from
  `string_from_chars` or `byte_slice`, never `String::slice`.
- **Group names** are kept in an array, never a `Map`, whose iteration
  order is seeded per run (`std/json/lib.nova:9-13`).

**Linear time, stated as the engine's behaviour (R12):** the docs say
that one search takes time proportional to the pattern's compiled size
times the text's length, whatever the pattern, since no thread is ever
retried (no backtracking); that `find_all`, `captures_all`, `split` and
`replace_all` run one search per match (Rust's own caveat, crate
`regex/src/lib.rs:1093-1124`); and that speed is not promised
(`docs/stability.md:74`). A test shows it: `(a+)+$`, `(a|aa)*b` and
`(?:a?){30}a{30}` on long runs of `a` finish, natively and on WASM
(§5).

**Total:** `Regex::new` returns `Err` for every pattern it refuses,
indexes no array outside its bounds and stops at the three limits, so
it never panics or runs out of memory on a pattern; every iteration
ends, each search starting later than the last.

### 3.7 The docs

#### 3.7.1 The module's `//!` docs (R8)

As `std/ui/lib.nova:1-41` and `std/json/lib.nova:1-33`: what it is; how
to import it (`import regex::{Regex}` first, and why); the syntax in
brief, pointing to `20-STDLIB.md` §20; raw strings; offsets in
characters; linear time and the limits; then the example, a doc test:

```nova
//! ```
//! import regex
//!
//! // A date, its parts named. A raw string keeps each `\` as written.
//! let re = Regex::new(r"(?<y>\d{4})-(?<m>\d{2})-(?<d>\d{2})").unwrap()
//! let text = "from 2026-12-05 to 2027-01-31"
//!
//! let first = re.find(text).unwrap()
//! assert_eq(first.start(), 5) // counted in characters
//! assert_eq(first.text(), "2026-12-05")
//! assert_eq(re.captures(text).unwrap().name("m").unwrap().text(), "12")
//! assert_eq(re.find_all(text).len(), 2)
//! assert_eq(re.replace_all(text, r"${d}/${m}/${y}"), "from 05/12/2026 to 31/01/2027")
//!
//! // A pattern Regex::new refuses: what is wrong, and where.
//! match Regex::new(r"(\d+") {
//!     Ok(_) => panic("an unclosed group is an error")
//!     Err(e) => assert_eq(e.at, 0)
//! }
//! ```
```

#### 3.7.2 Every public item documented

`std_is_documented` fails on a module without `//!` docs and on any
public item, inherent method or public field without `///` docs
(`crates/nova-doc/tests/std_docs.rs:7-27`; the rule,
`docs/superpowers/specs/2026-10-11-phase-3-5a-the-documentation-site-design.md`
§12.2; plan §3 decision 6, `docs/phase-6-plan.md:331-338`);
`every_std_module_has_an_example` needs a running example in the `//!`
docs (`std_docs.rs:29-46`); `std_has_every_anchor_and_no_broken_link`
writes the site (`crates/nova-doc/tests/gate.rs:45-75`); and
`doc_std_runs_stds_doc_tests_inside_a_project_or_not` runs std's
examples, one per module in `MODULES` at least
(`crates/nova-cli/tests/doc_test.rs:367-418`). All four take `regex`
through `nova_std::ALL` and §3.1's list. std's examples get no
automatic import (`crates/nova-doc/src/doctest.rs:248-266`), so each
writes `import regex`. `new`, `escape`, `find_all`, `replace_all` and
`split` carry examples too; `replace` carries §3.5's warning.

#### 3.7.3 `20-STDLIB.md`: §20 and a dated note

**§20, `std/regex`,** appended after §19 (`nova-spec/20-STDLIB.md:3133`),
shaped as §18 (`:2957-3131`): an opening "Added 2026-12-..., numbered
out of the module-index order for the reason §16's opening note gives";
a `nova` block of §3.4's signatures, each with a one-line comment; then
bullets: **Importing** (both forms, the reserved name, E0093);
**Syntax** (§3.2's grammar as a table: literals and escapes, classes,
Perl classes, anchors, quantifiers, groups, flags); **Reserved forms**
(each, with its message); **Semantics** (leftmost-first, `$` without
`m`, successive matches); **Unicode** (ASCII classes and `(?i)`, other
characters exact); **Offsets** (characters; `Match` holds its text);
**`split`** (beside `String::split`); **Replacement** (§3.5, the
warning); **Errors** (`message`, `at`, the words open); **Limits** (128,
1,000, the program cap); **Time and memory** (linear, per call, WASM's
synchronous `main`); **Targets** (both, the playground); **Tests**.

**A dated note under §1's index,** after the last (`:88-100`), the index
line `:25` left as history, as earlier notes did:

> **Amended 2026-12-.. (branch `claude/loving-archimedes-frtf5q-64`,
> ADR 0066): `std/regex`**, on both targets, is built and imported, with
> `import regex` or `import regex::{Regex}`. In place of
> "PCRE-compatible" it takes a documented subset, §20: Perl's syntax as
> Rust's `regex` crate reads it, without backreferences, look-around,
> atomic groups, possessive quantifiers, recursion, conditionals,
> Unicode classes, verbose mode or POSIX classes, each an error that
> names it; `\d`, `\w`, `\s`, `\b` and `(?i)` are ASCII; without `m`,
> `$` matches only at the end, not before a final newline as PCRE's
> does; and matching takes time linear in the text. The name `regex` is
> std's, as `dom` and `ui` are.

The notes at `:48` and `:2728` ("`std/regex` alone has none") get one
line each: "now §20 (2026-12-.., ADR 0066)".

#### 3.7.4 `docs/stability.md`'s amendment (R3)

After "... counts as an addition, and the CHANGELOG names it."
(`docs/stability.md:117-119`), the paragraph gains, the rest of
"Semantic versioning" unchanged:

```markdown
So does a new public name in a std module that programs `import`: a
module that imports all of it (`import regex`) and has an item or
another import of that name stops building, with E0002, while a module
that imports only the names it uses (`import regex::{Regex}`) is not
affected, and std's documentation shows that form first.
```

and the next paragraph (`:121-124`) becomes:

```markdown
A new std module that programs `import`, as they import `dom`, `ui` and
`regex`, reserves its name: a project module or dependency of that name
stops building, so such a module needs an RFC that weighs it. A new
keyword comes only with a new edition.
```

ADR 0066 records the edit, as ADR 0065 §5 recorded 6.3's.

### 3.8 The playground (R8)

A ninth example, after `iterator` and before `counter`:

```text
regex | Regular expressions | tests/runtime/regex_tour.nova | tests/runtime/regex_tour.stdout
```

`regex_tour.nova` is a golden (§5) with a synchronous `main`: one
pattern with named groups, each match of a log line with its offsets,
the dates rewritten with `${name}` in a raw string, a list split on
`\s*,\s*`, and a refused pattern's `message` and `at`; WASM's std only.
What changes: `tools/playground/examples.txt` (the line);
`crates/nova-playground/tests/the_same_as_nova_driver.rs:146-184`, its
test renamed `the_fixed_list_holds_nine_examples_each_path_there`, with
`"regex"` between `"iterator"` and `"counter"`; `build.mjs`'s printed
"8 files, 9 examples" (`:96`, not asserted). The Node test's loop
(`tests/playground/node.mjs:63-80`), Chromium's
(`tests/browser/playground.mjs:177-181`) and
`every_example_is_compiled_as_nova_compiles_it` (`:186-209`) take it
unedited. 6.1's CHANGELOG line, "eight examples", stays as history.

### 3.9 N and the differential

- **N checks std** with every program (§2.2), so the module must check
  the same under N. **The HIR differential over std** holds it: std's
  three parts, check, WASM and test, dump every std body on both sides,
  byte for byte (`crates/nova-cli/tests/selfhost.rs:56-75`, `:4105-4109`).
  ADR 0065 §14's shared check, P4's
  `n_checks_stds_bodies_beside_a_programs_impls_as_s0_does` (`:8199`),
  runs N's full `check` with std; `s1_builds_the_golden_suite`
  (`:7013`, Linux) builds each regex golden with N, equal to S0's
  `--release` byte for byte; the token and AST dumps take the module
  and the goldens as corpus files (`:548-565`).
- **The language:** the constructs std's modules already use, which
  both compilers check alike (records with private fields, impls,
  associated functions, `match`, `while`, `for i in a..b`, arrays,
  `Vec`, `const` `Int`s, the `STD_ONLY` builtins std's strings use).
  **To avoid:** §2.6's missing constructs; `Map`, its order seeded;
  `to_upper` and `to_lower`, the runtime's natively and the JS host's
  on WASM (`crates/nova-mir/src/lib.rs:1000-1001`); closures, tuples and
  `?` in the VM, which allocate; char literals beyond `\n \t \r \\ \'
  \0` (§2.3).
- **The bootstrap** (`the_bootstrap_holds_s1_s2_s3`, `selfhost.rs:8696`)
  **is unaffected:** N imports no regex, and MIR emits only what `main`
  reaches, so N's `.ll` does not change and S1 == S2 == S3 holds; each
  stage checks the larger std, which costs time only.
- **No part both compilers have changes:** a std module in Nova changes
  N's tables alone (§3.1), in the same commit as S0's (ADR 0065 §14,
  `docs/adr/0065-before-the-freeze.md:509-518`).

### 3.10 Departures, in one place

Each is recorded in ADR 0066 (§8):
1. **From "PCRE-compatible" (R9)** (`nova-spec/20-STDLIB.md:25`;
   `docs/phase-6-plan.md:256`): a documented subset of Perl's syntax as
   Rust's crate reads it, without backreferences, look-around, atomic
   groups, possessive quantifiers, recursion, conditionals, `\K \G \Z
   \R \X`, Unicode classes, verbose mode, POSIX classes or set
   operations, each a reserved error; `$` without `m` only at the end
   (PCRE's also before a final `\n`); a malformed `{` an error (PCRE's
   a literal); `\0` a backreference error, not NUL. The plan's scope
   foresaw "a subset recorded as a departure" (`:582-584`).
2. **From the plan's "a program that does not use it pays nothing"
   (R4):** true of binaries only (§2.2); every program, the playground
   and N's differential check the module. No compiler change; the cost
   measured (§6).
3. **`docs/stability.md`'s amendment (R3):** promise text approved in
   6.2, edited by the user's word (§3.7.4).
4. **A dev-dependency under plan decision 12 (R2):** the table's
   "test-only oracle" (`docs/phase-6-plan.md:371`; ADR 0062 decision
   12, `docs/adr/0062-phase-6-scope.md:184-191`), one `Cargo.toml` edit
   and one `Cargo.lock` line, which the plan's §5 allows only on the
   user's word (`:760-763`).
5. **From Rust's crate, the oracle:** ASCII `\d \w \s \b` and `(?i)`
   (R5) and character offsets (R6); a quantifier after a quantifier and
   spaces in a count, which the crate accepts (crate
   `regex-syntax/src/ast/parse.rs:1048-1101`, `:1843-1870`), errors
   (R9); ASCII names; nesting to 128, not 250. The oracle compares only
   where the two agree (§5).
6. **The playground's fixed list (R8):** 6.1's B8 chose a small set,
   about six; it grows from eight to nine.

## 4. CI

**No new job, step, tool or rustup target.** One `Cargo.toml` edit and
one `Cargo.lock` line, the user's R2:
- `crates/nova-cli/Cargo.toml`'s `[dev-dependencies]` gains, with a
  comment naming the spec:
  `regex = "=1.13.1"`, pinned exactly as `ureq` is
  (`crates/nova-index/Cargo.toml:37`), so no update moves the oracle;
  default features, which need no package `Cargo.lock` lacks.
- `Cargo.lock`'s `nova-cli` list (`:962-988`) gains `"regex",` between
  `"nova-runtime",` and `"semver",`. No package is added; all five are
  locked at these versions already. The prototype shows the delta is
  that one line (§6), or the user is asked.
- **Why the MSRV job is unaffected:** it checks `--workspace` without
  `--all-targets` (`.github/workflows/ci.yml:510-527`), so no
  dev-dependency is compiled; the crate's floor, 1.65, is under 1.78
  anyway.

**What each job runs newly:**
- **Test** (three systems; `ci.yml:24-121`): in `cargo test` (`:73-78`,
  `NOVA_REQUIRE_NODE=1`), the goldens under `run` and `build`, the WASM
  gate's new entries under Node, the oracle natively and under Node,
  the hostile tests, the snapshot, std's doc tests and the unit tests
  of §5; on Linux the release walk builds the goldens with `clang-18`;
  `nova fmt --check std examples selfhost` (`:84-85`) checks the module.
- **Selfhost** (three systems; `:164-280`): the corpus with the module
  and the goldens, std's three HIR parts, the new cases, P4's check over
  the larger std; on Linux S1 builds the regex goldens (`:210-215`) and
  the bootstrap checks the larger std. The crate is compiled here too,
  a dev-dependency of the `selfhost` target's crate.
- **Playground** (`:375-412`): the ninth example, under Node and in
  Chromium; size and hello world's time with the larger std.
- **Clippy** (`:434-453`): the oracle's Rust (`--all-targets`).
  **Packaged nova** (`:602-621`): `nova-std` carries the file, and
  `nova-cli`'s packaged `Cargo.lock` names only the workspace's
  packages (`.github/scripts/package-gate.sh:82-100`).
- **Release** (`.github/workflows/release.yml:15-26`) **runs on this
  pull request,** which changes `crates/nova-cli/Cargo.toml` and
  `Cargo.lock`: the four builds and smoke tests, the `.vsix` and std's
  documentation site, all but the publish.
- **Browser, VS Code, MSRV, Installed nova:** as before. **Benchmarks**
  run on `main` after the merge.

**The Selfhost job's lines (R4):** 80, 100 and 110 s on Linux, macOS
and Windows (`docs/adr/0061-phase-5-boundary.md:204-205`); Linux was
over once, 83.04 s on #154, ruled the runner's
(`docs/adr/0063-the-playground.md:838-842`). The module adds about 18%
to 28% of std's code to every check (§2.2), N's among them. The
prototype measures `selfhost.rs` before and after (§6); if this pull
request's run is over a line, the user is asked with the merge
question, as 6.1's R5 and 6.3's §9 have it.

## 5. Testing

Test first: each test seen to fail before its code. No test touches the
internet. Fixed temporary names, `nova-regex-test-<name>` and
`nova-regex-oracle-<seed>`; 1.78's forms in the Rust; no `unwrap()`
outside tests.

1. **Goldens,** `tests/runtime/regex_*.nova` with `.stdout`, each under
   `nova run`, `nova build` and, for those marked, `NOVA_GC_STRESS=1`,
   through `golden_three_ways` (`crates/nova-cli/tests/run_tests.rs:12888-12914`);
   under `--release` through the walk (`:1899-1909`) and S1's build;
   under `--target wasm` and Node through the gate's list
   (`crates/nova-cli/tests/wasm_tests.rs:2027-2164`), which
   `every_runtime_program_is_in_the_gate_or_left_out` forces
   (`:3053-3075`):
   - `regex_syntax`: every accepted form of §3.2, one line each (GC
     stress);
   - `regex_semantics`: leftmost-first, lazy and greedy, captures in
     loops, successive empty matches, `$` with and without `m` before a
     final `\n`, ASCII `(?i)` (`(?i)é` against `É`, `(?i)[^a]` against
     `A`), `\w` and `\b` on `é`, `.` and `s`, character offsets on
     `é`, `中` and an astral character, flags across `|`
     (`a(?i)b|c` on `C`), `(?:|a)*` on `aaa` (its expected line the
     oracle's), a pattern of 40 groups (the second run);
   - `regex_api`: every public item, `split` beside `String::split`
     (GC stress);
   - `regex_replace`: §3.5's every rule: `$$`, `$1a`, `${1}a`, `${+1}`,
     an unclosed `${`, a trailing `$`, an unknown group and name, a
     group that did not take part (GC stress);
   - `regex_errors`: every row of §3.2's table, `message` and `at`, one
     with a non-ASCII prefix so `at` is seen to count characters;
   - `regex_limits`: 128 levels accepted and 129 refused, `{1000}` and
     `{1001}`, a program just under the cap and one past it, and
     `(?:(?:(?:a{1000}){1000}){1000})` refused at once;
   - `regex_linear` (R12): `(a+)+$` on 20,000 `a`s and a `!`,
     `(a|aa)*b` and `(?:a?){30}a{30}` on long runs, each finishing with
     its answer, sizes fixed in the prototype;
   - `regex_tour`: the playground's example (§3.8).
2. **The oracle** (R2), `crates/nova-cli/tests/regex_oracle.rs`, in the
   Test job on three systems:
   - splitmix64, the selfhost fuzzer's (`crates/nova-cli/tests/selfhost/fuzz.rs:1-5`,
     `:57-75`), copied, on fixed seeds, draws patterns from §3.2's
     grammar (depth at most 4, counts at most 3, literals from
     `abcxAB01_ -.` and `\n`, unique names) and ASCII inputs of 0 to 12
     characters, on which the crate's Unicode classes and folding equal
     the ASCII ones; a fixed non-ASCII set without `(?i)`, Perl classes
     or `\b` holds character offsets, the crate's bytes turned into
     characters;
   - invalid patterns (unclosed and unopened groups, bad ranges and
     counts, a trailing `\`, look-around, backreferences) compare as
     "both error", never by message; on a soup of random ASCII
     patterns Nova must not panic and, where it accepts, the crate must
     accept and agree;
   - per case: `is_match`, `find`, each group of `captures` up to Nova's
     `len()` (the crate's `get` past its own count is `None`), every
     `find_all` span, `split`'s pieces, `replace_all` with fixed
     templates, `escape` of each input;
   - one Nova program holds the cases, strings escaped with `\\`, `\"`,
     `\n`, `\t`, `\r` and `\u{24}` for `$`; it runs under `nova run` and,
     built with `--target wasm`, under `node` (skipped without Node
     unless `NOVA_REQUIRE_NODE=1`, as `wasm_tests.rs:563-581`); each
     output must equal the crate's, whole. Seeds, size and time are
     fixed in the prototype and recorded in ADR 0066.
3. **The hostile tests** (R12): `regex_linear` (1); and on WASM, in
   `wasm_tests.rs`, a synchronous `main` that searches a text of about
   2,000,000 characters, sized in the prototype so that one allocation
   per thread per step would run out of memory and the engine does not.
4. **std's doc tests** (§3.7.2). **The stability snapshot,** `stability__std_regex.snap`, written by
   `INSTA_UPDATE=always cargo test -p nova-cli --test stability`
   (`crates/nova-cli/tests/stability.rs:1-7`): §3.4's items as the
   outline prints them (as `stability__std_strings.snap:5-16` prints
   `StringBuilder`), `Captures`, `Match`, `Regex` and `RegexError` in
   that order, each of the first three `(private fields)` then its
   impl's methods sorted by name, and `RegexError`'s two fields, about
   27 lines. The other 22 std snapshots and the help snapshots do not
   change.
5. **Unit tests and cases:** S0's resolver: `regex_is_seen_only_through_an_import`
   on both targets, the WASM list (§3.1); `nova-pm`'s name; the
   playground's list. The differential's cases: `cases/resolve/`
   `regex_is_seen_only_through_an_import.nova`, `a_list_import_of_regex.nova`,
   `a_glob_import_of_regex_beside_a_programs_match_is_e0002.nova`, and
   `a_sibling_named_regex_is_e0093/` (`main.nova`, `regex.nova`, apart);
   `cases/resolve-wasm/regex_is_imported_on_wasm.nova`; `cases/check/`
   and `cases/check-wasm/` `regex_api.nova`, calling every public item;
   `cases/mir/regex_find.nova`. `wasm_tests.rs:318-326`'s E0093 check
   gains a `regex.nova` beside its `ui.nova`.

**Mutants,** once in the prototype, recorded in ADR 0066, each caught:
greedy `SPLIT`s swapped (lazy for greedy); the `(x+)?` shape dropped
for an operand that can match empty; the empty-match rule dropped (an
empty match at the last end kept); the lower-priority threads kept
after a `MATCH`; `$` matching before a final `\n`; `(?i)` folding by
`to_lower`; `\w` taking non-ASCII letters; folding after negation;
flags reset at `|`; offsets in bytes; `at` in bytes; the 128 cap at
129; the 1,000 cap at 1,001; the size check removed; the size computed
only after emitting (the `{1000}` triple runs out of memory or time); a
`Some` made in the step loop (the 2,000,000-character WASM test); one
`Err` of the parser turned into a panic; `$1a` read as group 1; an
unclosed `${` made an error; `escape` without `#`; `split` dropping its
last empty piece; the second capture run not anchored at the match's
start; N's `WASM_STD_MODULES` without the module (the WASM HIR part);
N's `RESERVED_MODULE_NAMES` without `regex` (the E0093 case). **One must
pass:** the other text walk of §3.6, same outputs. **One may pass,**
recorded if it does: `{n,m}`'s optional copies chained flat rather than
nested, which keeps the same matches and groups.

## 6. The prototype

A local branch from the spec's commit, never pushed, before the plan,
as 6.2's and 6.3's. It finds out, first:
1. **The engine on every backend:** the goldens under `run`, `build`,
   `--release` with `clang-18` and `--target wasm` under Node; the tour
   in the playground's module under Node, and in Chromium if the
   machine has it (else the Playground job runs it first).
2. **The check cost (R4),** at `594bed59` and with the module:
   `cargo test --workspace`'s time; `selfhost.rs`'s; `nova check` of
   hello world, debug and release S0, and N's `check` of it, median of
   five; the playground's compile of hello world under Node, first and
   median of five; `nova_playground.wasm` gzipped after `wasm-opt`;
   `nova`'s size. Each figure goes to ADR 0066 and the plan's note.
3. **`chars()` against a `byte_at` walk:** time and peak memory of a
   fixed search over about 1 MB, natively (debug and release runtime)
   and on WASM; the faster taken, or the byte walk within 10%.
4. **The program-size cap:** real patterns' sizes, `Regex::new` and one
   search at the cap, the slot tables' memory, WASM's stack at 128
   levels; the figure fixed, about 10,000.
5. **The oracle's agreement:** each disagreement fixed or, if it is a
   semantic choice this spec did not make, put to the user before the
   plan; seeds and size fixed.
6. **The `Cargo.lock` delta** is one line; `cargo check --locked
   --workspace` on 1.78 under `RUSTFLAGS=-D warnings`, as the MSRV job;
   the package gate's script if it runs offline.
7. **N:** std's three HIR parts equal; P4's check; S1 builds the regex
   goldens byte for byte; S1 == S2 == S3, N's `.ll` equal to
   `594bed59`'s.
8. **The snapshots** (one new page), the doc tests, `nova fmt --check`,
   and §5's mutants.

**No draft pull request** (recommended): every part runs locally on
Linux; macOS and Windows first run in the pull request's CI, fixed in
the review's fixes if they differ, as 6.3 did. If a decision cannot
hold (a Selfhost line crossed by far, the oracle at odds with an R), the
user is asked before the plan.

## 7. The cut

One pull request, "Phase 6.4: `std/regex`", in tasks, test first, each
a commit, merged by rebase on the user's word:
1. `docs: the Phase 6.4 spec is approved`;
2. `Plan Phase 6.4: std/regex, and the spec's dated amendment`;
3. `std/regex: the module, imported as regex, in S0's and N's tables`
   (§3.1; the parser and every error of §3.2; `Regex::new`, `as_str`,
   `escape`, `RegexError`; `regex_errors`; the resolution cases; the
   snapshot; the doc lists);
4. `std/regex: the compiler and the Pike VM, is_match and find, and the
   oracle` (§3.3, §3.6; `regex_syntax`, `regex_semantics`'s first part;
   the dev-dependency, `Cargo.lock`'s line, `regex_oracle.rs` for these
   two);
5. `std/regex: captures, find_all, captures_all and split` (the
   oracle's next operations; the check and MIR cases);
6. `std/regex: replace and replace_all` (§3.5; `regex_replace`);
7. `std/regex: the limits, and linear time held by the hostile tests`
   (§3.6's caps; `regex_limits`, `regex_linear`, the WASM memory test);
8. `playground: a ninth example, regular expressions` (§3.8;
   `regex_tour`);
9. `docs: std/regex in 20-STDLIB.md, and the stability page's imported
   names` (§3.7.3, §3.7.4);
10. `docs: ADR 0066, std/regex, and the notes for 6.4` (§8), before
    the review, so the review reads the records too (as 6.3's did);
11. `6.4: the review's fixes`.

Each commit leaves the workspace's tests, the differential and `nova
fmt --check` passing, the module documented (its example growing with
the API) and its snapshot current.
About 1,400 to 2,200 lines in the module (900 to 1,400 code), 300 to
600 of goldens and 300 to 600 of Rust tests, the research's estimate,
against the plan's 1,500 to 3,000 (`docs/phase-6-plan.md:592`); ADR
0066 and the notes besides.

## 8. Records

- **ADR 0066, `docs/adr/0066-std-regex.md`:** R1 to R12 quoted; the
  module and its tables; the syntax, its reserved forms and their
  words; the semantics, the API and replacements; the engine, its
  shapes and limits, with the cap's figure; the reserved name's
  weighing (§3.1); the stability page's edit; the check cost before and
  after; the oracle's seeds, corpus and agreement; the text walk
  chosen; the mutants; §3.10's departures. Consequences: 6.6 fuzzes
  regex through Nova programs (`docs/phase-6-plan.md:631-634`);
  compiling an imported std module only when imported goes to the
  backlog; §10's items are additions.
- **`CHANGELOG.md`'s `[Unreleased]`,** after 6.3's lines, ending "(6.4,
  ADR 0066)". **Added:** `std/regex`, imported with `import regex`:
  `Regex::new` and `RegexError`, what is wrong and where; `is_match`,
  `find`, `find_all`, `captures`, `captures_all`, `replace` and
  `replace_all` with `$1`, `$name`, `${1}`, `${name}` and `$$`, `split`
  and `Regex::escape`; a documented subset of Perl's syntax without
  backreferences or look-around, ASCII `\d \w \s \b` and `(?i)`, offsets
  in characters, time linear in the text; both targets and the
  playground's ninth example; the name `regex` std's. **Changed:**
  `docs/stability.md`, on names added to an imported std module.
- **`nova-spec/20-STDLIB.md`** §20 and its notes (§3.7.3);
  **`docs/stability.md`** (§3.7.4).
- **The plan:** a dated note after 6.4's entry (`:596`), as 6.3's
  (`:550-576`): what was built, the figures, the departures, and **the
  premise corrected,** "pays nothing" true of binaries alone, every
  program checking every std module; one after §5's CI time
  (`:764-769`): "if regex joins the prelude" is so either way. "This
  plan's `path:line`s stay `4fe11d55`'s."
- **The master spec:** a dated note under Phase 6, after 6.3's
  (`nova-spec/00-MASTER-SPEC.md:995-1005`): P9's `std/regex` is built.
  **Dated notes, not edits:** ADR 0025's backlog row and lists
  (`docs/adr/0025-phase-2-boundary.md:104`, `:296-298`, `:338`); ADR
  0063 §8 (`:408`), the fixed list at nine.

Each note and the ADR take the day of the commit that writes them; the
user's decisions stay 2026-12-05.

## 9. Risks

1. **Speed.** Nova runs about 5x slower than Rust, and a Pike VM is
   slower than the crate's DFAs: long texts may be slow, in the
   playground most. No speed is promised (R12); the prototype measures;
   an engine in the runtime, native only, stays possible later.
2. **The check cost** (R4): every program checks the module (§2.2), N's
   differential among them; a Selfhost line crossed goes to the user.
3. **The oracle and the shapes:** agreement on groups rests on copying
   the crate's shapes and normalisation (§3.6); a miss shows in the
   prototype and is fixed there.
4. **Memory on WASM:** each call allocates its scratch and, with
   `chars()`, the text's decode, so a synchronous `main` calling `find`
   in a long loop grows toward 1 GB, as with any std call that
   allocates; the docs say so.
5. **Frozen at `1.0.0`:** ASCII classes, character offsets and the
   syntax; widening `\w` or `(?i)` later breaks
   (`docs/stability.md:112`), while each reserved form, an error now,
   can be added.
6. **The reserved name and the glob:** a project or package named
   `regex` stops building at upgrade, none known (§3.1); `import regex`
   beside a program's own `Match` is E0002, so the docs lead with the
   list import.
7. **The playground:** a larger module and a slower first compile,
   against 5 MB and 2 s; measured.
8. **CI:** the Release workflow runs on this pull request (§4); two
   compilers check the module, the differential the guard.

## 10. Not in 6.4

- Byte offsets; `replace_with`; `splitn`, `replacen`; a builder with its
  own limits; `capture_names`; pattern sets; anchored or shortest-match
  searches; `Display`, `Debug`, `Eq` or `Clone` on the records.
- Unicode classes, Unicode `\w` or folding, verbose mode, POSIX classes,
  set operations, `\u` escapes: reserved errors now, additions later.
  Backreferences, look-around, atomic groups, possessive quantifiers,
  recursion, conditionals: reserved errors, outside a linear engine.
- Compiling an imported std module only when imported, in both
  compilers (R4: later, separate work). Fuzzing regex through programs:
  6.6 (`docs/phase-6-plan.md:631-634`).
- An engine in the runtime over the crate; any new crate, CI job or
  tool.

## 11. Decisions

The user's, of 2026-12-05, after "เริ่ม 6.4 ได้เลย" ("start 6.4"), quoted as
given: each option's name in Thai ends "(แนะนำ)", "recommended"; the text
after it says what was chosen.

- **R1** "เขียนด้วย Nova (แนะนำ)": the engine is a Pike VM in
  `std/regex/lib.nova`, on both targets and in the playground; no
  runtime function, builtin or crate (§1, §3.6).
- **R2** "crate regex เป็น dev-dependency (แนะนำ)": `regex` 1.13.1 as a
  dev-dependency of `nova-cli`, one `Cargo.toml` edit and one
  `Cargo.lock` line, no new package; a seeded ASCII corpus run
  natively and under Node (§4, §5).
- **R3** "import regex + โน้ตใน stability (แนะนำ)": `import regex`, reserving the
  name (E0093, the package-name refusal); `docs/stability.md` says a
  name added to an imported std module counts as an addition the
  CHANGELOG names (§3.1, §3.7.4).
- **R4** "ยอมรับและวัดใน prototype (แนะนำ)": no compiler change; the check
  cost every program pays measured in the prototype; a Selfhost line
  crossed goes to the user (§2.2, §4, §6).
- **R5** "ASCII ทั้ง class และ (?i) (แนะนำ)": `\d \w \s \b` ASCII; `(?i)`
  folds `A-Z` and `a-z` only; `\p{...}` a reserved error; other
  characters match exactly (§3.2, §3.3).
- **R6** "นับเป็นตัวอักษร (แนะนำ)": offsets are character indices, as std's
  string API; `Match` holds its text; byte offsets a later addition
  (§3.3, §3.4).
- **R7** "ชุดกะทัดรัด (แนะนำ)": `Regex::new -> Result<Regex,
  RegexError>`; `escape`, `as_str`, `is_match`, `find`, `find_all`,
  `captures`, `captures_all`, `replace`, `replace_all`, `split`;
  arrays; `Match` and `Captures` with private fields; `RegexError {
  message, at }`, no kind enum (§3.4).
- **R8** "doc example + golden + playground (แนะนำ)": the module's `//!` example,
  a doc test; a golden; the playground's ninth example (§3.7.1, §3.8).
- **R9** "subset แบบที่แนะนำ (แนะนำ)": the research's subset without
  `(?x)` and POSIX classes, each a reserved error, as are
  backreferences, look-around, atomic groups, possessive quantifiers and
  recursion; "PCRE-compatible" becomes a documented subset, a departure
  in ADR 0066 and a dated note (§3.2, §3.10).
- **R10** "แบบ Rust + เตือนใน docs (แนะนำ)": `$1 $name ${1} ${name} $$`; the
  docs steer `${...}` to raw strings (§3.5).
- **R11** "128 / 1,000 / ~10,000 ประกาศใน docs (แนะนำ)": nesting 128, counts
  1,000, a program-size cap near 10,000 fixed in the prototype, all
  documented (§3.6).
- **R12** "บอกเป็นพฤติกรรมของ engine (แนะนำ)": the docs state that matching
  time is linear in the text times the pattern's size, with no
  backtracking; no speed figure promised; a test shows `(a+)+$` on a
  hostile input finishes (§3.6, §5).

**Made in this spec, each (recommended, not asked), approved with it:**

1. The file names: `...-phase-6-4-std-regex-design.md`, ADR 0066
   `std-regex`.
2. The tables' places: `STD_MODULES` and `IMPORTED_STD` last,
   `WASM_STD_MODULES` before `$std.rt`, the reserved names `["dom",
   "ui", "regex"]` in S0, N and `nova-pm` (§3.1).
3. The grammar's details: `]` and `}` literal, `{` always a quantifier;
   Rust's class rules; `\` before ASCII punctuation, space or a control
   character literal; `\a \f \t \n \r \v`, `\xHH`, `\x{...}`; `\u`,
   `\<` and `\>` reserved; ASCII names; flags to the group's end across
   `|`; a quantifier after an anchor allowed (§3.2).
4. A quantifier after a quantifier an error, possessive forms named
   apart; spaces in a count an error (§3.2, §3.10).
5. Rust's words for the shared errors, Nova's for the reserved forms and
   limits; each `at` as §3.2's table; `(?R)` alone as recursion (§3.2).
6. Rust's normalisation and compile shapes (§3.6).
7. `Match`'s and `Captures`' methods; `Captures::len` counting every
   group; the parameter `replacement`; no `Display`, `Debug`, `Eq` or
   `Clone`; no mutable state; no public sum, free function or constant
   (§3.4).
8. `escape`'s set, Rust's; `${+1}` as Rust reads it; no `$` form an
   error (§3.4, §3.5).
9. The flat program, the size checked before emitting, 64 slots a run
   with anchored further runs, names in an array; the text's walk by
   measurement, the byte walk within 10% (§3.6, §6).
10. `regex = "=1.13.1"`, default features; the oracle's file, alphabet,
    operations and soup, its seeds and size from the prototype (§4,
    §5).
11. The goldens, the WASM memory test, the differential's cases and the
    mutants (§5).
12. The playground's entry after `iterator`; 6.1's CHANGELOG line kept
    (§3.8).
13. §20's outline, the dated notes and the stability text (§3.7).
14. No draft pull request; the eleven commits in their order; §8's
    records, dated notes where history stands (§6 to §8).

## 12. Gate

6.4 is done when its pull request is merged by rebase on the user's word,
CI green on it and on `main`'s merged commit, and:
- **the plan's gate** (`docs/phase-6-plan.md:589-590`): the tests pass
  natively and on WASM: the regex goldens under `run`, `build`,
  `--release` on Linux with `clang-18`, and `--target wasm` under Node;
  std's documentation tests cover it: `std_is_documented`,
  `every_std_module_has_an_example`, `std_has_every_anchor_and_no_broken_link`
  and `doc_std_runs_stds_doc_tests_inside_a_project_or_not`, with
  `regex` in `ALL` and `MODULES`; its matches equal the oracle's on a
  fixed-seed corpus, natively and under Node;
- **what R1 to R12 add:** the engine in Nova, no runtime or compiler
  change (R1); the oracle, one `Cargo.toml` edit and one `Cargo.lock`
  line (R2); `import regex`, E0093 and the package refusal, §3.7.4's
  text merged (R3); the check cost measured and recorded, the Selfhost
  job within its lines or as the user rules (R4); ASCII classes and
  `(?i)` (R5); character offsets, `Match`'s text (R6); §3.4's API as
  the snapshot holds it (R7); the `//!` example, the golden and the
  ninth example passing in Node and Chromium (R8); every reserved form
  an error, `regex_errors` holding them (R9); §3.5's replacements and
  the warning (R10); the three limits documented (R11); linear time
  stated, `regex_linear` and the WASM memory test passing (R12);
- no new CI job, tool or rustup target; fmt, Clippy, MSRV 1.78, the
  package gate and the Release workflow's run on the pull request pass;
  the differential holds on three systems and the bootstrap holds,
  S1 == S2 == S3;
- **ADR 0066 and §8's notes are merged.** Then 6.5 waits for the user's
  word.

## Amendment (2026-12-06)

Dated, with the plan
`docs/superpowers/plans/2026-12-05-phase-6-4-std-regex.md`, after the
prototype's four parts, of 2026-12-05; the user's rulings P1 and P2 on
its second part, of 2026-12-05; the main session's rulings (a) to (f) on
the records and the split, of 2026-12-05, which the plan carries out
(items 25 to 29); the plan's split, replay and rehearsal, of
2026-12-05 (items 30 and 31); the plan's fact-check, of 2026-12-05,
with its fixes, of 2026-12-05 and 2026-12-06 (items 32 to 34); and its
second fact-check, with its fixes, of 2026-12-06 (item 35). Where
this section and the text above
differ, this section holds; ADR 0066 records each point. It names
`main`'s commits only. Line numbers are this spec's own, as approved.

### Wrong

1. **A dependency named `regex`** (§3.1, :274-277: "a project module
   `regex.nova` that an `import` reaches, or a dependency named `regex`,
   is E0093"). Holds for a module only. A dependency named `regex` is
   refused by the package manager on the manifest, M0003, as for `ui`
   today; a path dependency whose package is named otherwise is M0008.
   ADR 0066 §5 and `20-STDLIB.md` §20 say "refused".
2. **N's `.ll`** (§3.9, :839-842, and §6 item 7, :1063-1065: "N's `.ll`
   does not change", "equal to `594bed59`'s"): the main session's ruling
   (e). N's `.ll` changes, because §3.1 item 4 changes N's own source,
   `selfhost/src/builtins.nova`'s tables: 13,023,224 bytes at `594bed59`,
   13,026,170 with the module's entries (+2,946), the same 2,107
   functions, `STD_MODULES`'s body and the string constants' numbering
   after it. What holds: the module adds nothing to N's `.ll`, the base's
   S0 and the tip's giving byte-identical `.ll`s for each of N's two
   sources; and S1 == S2 == S3. Read: "N's `.ll` changes by its tables
   alone; the module adds nothing to it". The plan's Expected is the
   replay's figure, 13,026,170 bytes.
3. **Leftmost-first: the user's ruling P1,** "ตามลำดับ Perl/PCRE (แนะนำ)" ("in Perl's
   and PCRE's order", recommended) (§3.3, :437-441: "in the order a
   backtracking engine would try them. Perl's, RE2's and Rust's rule").
   Rust's crate departs from that order: `Hir::alternation` lifts a prefix
   common to every branch (`lift_common_prefix`, regex-syntax
   `src/hir/mod.rs:3027`), so `a?ab|a?bc` on `abc` is `0..3` there and
   `0..2` in Perl's order. Nova keeps Perl's and PCRE's order; the oracle's
   generator never writes an alternation whose branches share a first part
   that can match in more than one way (item 10); `regex_semantics` states
   Nova's results for three such patterns; §3.10 item 5 gains the
   difference; mutant S25 emulates the crate's lift and is caught by those
   three lines.
4. **The WASM memory test's size** (§5 item 3, :994-997: "sized in the
   prototype so that one allocation per thread per step would run out of
   memory"). At its first size, `a{0,30}!` (31 threads, 30 taking each
   character) on 2,000,000 `a`s, one `Some` of an `Int` (16 bytes) per
   thread per step asked 0.96 GB and fitted in WASM's 1 GiB: the mutant
   survived. The test now uses `a{0,60}!` (61 threads): the engine stays
   at 67 MB, about 9 s under Node, and the mutant runs out of memory. Read:
   sized for the smallest allocation, 16 bytes, with a margin.
5. **Five of §5's mutants** (:1018-1035), as the prototype ran them:
   "the empty-match rule dropped" literally loops forever, so it ran as
   the empty match kept and the next search one character later, and is
   caught; "`(?i)` folding by `to_lower`" folds nothing alone, so it ran
   with `to_upper` and `to_lower`, caught by `(?i)é` on `É`; "`escape`
   without `#`" survived every test until `regex_api` escaped `a.b*c (d)
   #&-~`, caught after; "the second capture run not anchored at the
   match's start" is equivalent as `search(start, false)`, the first
   run's match starting at `start` and every thread from a later start
   having a lower priority, so it is replaced by the run anchored at the
   text's start, caught; and "**One must pass:** the other text walk" is
   caught by the WASM memory test (`chars()` on each call takes 16 MB on
   2,000,000 characters, 201 calls). "The size computed only after
   emitting" needs a bound to run safely: natively under a 4 GiB
   address-space limit, the allocation fails at once; on WASM it runs out
   of memory. N's two table mutants are caught by more tests than §5
   names: the CRLF copies of the differentials and
   `both_sides_take_test_in_every_position_alike`, which dumps the WASM
   std part.

### Incomplete

6. **The counts that change** (§3.1, :218-266). Four more counts change:
   `crates/nova-cli/tests/selfhost.rs`'s std heads (21, 16 and 22
   modules to 22, 17 and 23, two places), `crates/nova-resolver/src/dump.rs`'s
   (the same, and `$std.test` Module 21 to 22) and
   `crates/nova-driver/tests/index_complete.rs`'s corpus (188 programs and
   222 files to 196 and 231, each task that adds a golden moving them).
7. **The error table** (§3.2, :383-427) has 43 rows; the spec states no
   count. `regex_errors` holds all 43, the 43rd, the program size, from
   the compiler's task.
8. **`regex_api`** (§5 item 1, :955) has no commit in §7 (:1075-1100):
   it is the replacements' (Task 4). `Regex::new("").split("")` is `["",
   ""]`, the crate's and Nova's (the empty match's piece, then the last):
   §3.3's `split` examples gain it.
9. **`regex_linear`'s sizes** (§5, :965-967: "`(a+)+$` on 20,000 `a`s
   ... sizes fixed in the prototype"): 100,000 characters; `(a|a)*b`,
   `(a*)*b`, `^(\w+\s?)*$`, `(x+x+)+y`, a `captures` and a `replace_all`
   line added; a 60 s bound, `REGEX_LINEAR_BOUND`, about 70 times what
   `nova run` takes on the prototype's machine; the WASM gate's Node run
   killed after a minute.
10. **The oracle's generator** (§5 item 2, :969-993: "draws patterns from
    §3.2's grammar") follows P1's rule: an alternation of two or more
    branches has at least one plain branch (empty, or pieces each
    matching one way: a literal, an escape, `.`, a class, a Perl class,
    an anchor, a capturing group or a flag group, none quantified), its
    last branch drawn again until one is; a soup pattern holding `|` and
    any of `* + ? {` is drawn again. Without the rule a targeted run found
    33 disagreements, all of the lifted class; with it, none. The program
    is an `async fn main` that yields (a synchronous one ran WASM out of
    memory at 20,000 patterns); a replacement's `$` is written as a
    backslash-u escape in the Nova text; the seeds are
    `0x0006_0004_5EED_0001` and `_0002`, 1,000 patterns and 4 texts each,
    16 non-ASCII patterns on 4 texts, 500 soup patterns on 2, two
    replacements a case (one of twenty fixed, one drawn from a second
    stream); about 10 s in the suite.
11. **The `Cargo.lock` delta** (§4, :886-891, and §6 item 6,
    :1060-1062) is the one line, `"regex",`; but `cargo metadata
    --offline` fails before any edit (it wants every platform's
    packages), so the prototype made the line with one offline `cargo
    build`, and the plan applies it as a patch with the dev-dependency,
    checking the lock's sha256. The package gate's script fetches, so it
    did not run offline; the oracle's own Rust on 1.78 is not checkable
    offline (the MSRV job compiles no dev-dependency).
12. **The dev-dependency's features** (§4, :887: "default features, which
    need no package `Cargo.lock` lacks"): true, and in a `cargo test`
    build its default features unify into `regex-automata`, which `nova`
    links through `tracing-subscriber`, so the test build's `nova` grew
    by 4.3 MB; the shipped binary did not change by it (release +333,648
    bytes, the module).
13. **"gzipped after `wasm-opt`"** (§6 item 2, :1049): `wasm-opt` is not
    on the machines that built and replayed the prototype; their figures
    are raw and gzipped, and CI's Playground job gives the optimised one.
14. **The text's walk: the user's ruling P2,** "เดินทีละ byte (แนะนำ)" ("walk byte
    by byte", recommended) (§3.6, :663-667, and §6 item 3, :1053, with
    recommendation 9, :1265: "the byte walk within 10%", which was
    ambiguous: 7% summed over six configurations, 20 to 24% slower
    natively on multibyte text, equal on WASM). The byte walk, allocating
    nothing that grows with the text.
15. **The cap** (§3.6, :633-635: "about 10,000 ... fixed in the
    prototype"): exactly 10,000 instructions, the program's `SAVE 0`,
    `SAVE 1` and `MATCH` aside.
16. **The snapshot** (§5 item 4, :998-1006: "about 27 lines") has 33.
17. **No mutant held P1's order** (§5, :1018-1035): mutant S25 does.
18. **The records' days** (§8, :1110-1147): each own date, ADR 0066's
    Status and every dated note, in the records and in `20-STDLIB.md`,
    takes the day of the commit that writes it, as :1146 says, set and
    checked in that commit's task by the plan's script (item 26); ADR
    0025's three notes stand after the inventory table, inside the rows'
    bullet and under the backlog item.

### Decisions the spec did not make, taken in the prototype's third part

19. The text-walk mutant is caught by the WASM memory test, not "must
    pass" (item 5).
20. `regex_api` is the replacements' commit's, every public item once,
    its `split("")` line the crate's (item 8).
21. P1's generator rule (item 10) and three golden lines in
    `regex_semantics`, with a comment saying why the crate differs.
22. `regex_linear`'s sizes, patterns and bound (item 9).
23. The WASM memory test's shape: 2,000,000 `a`s, one wide search then 200
    `is_match` that end at once, a fixed directory
    `nova-regex-test-wasm-memory` (resized in the fourth part, item 4).
24. `docs/stability.md`'s words copied by script from the spec and checked
    byte for byte; `index_complete`'s counts in each commit (item 6).

### The main session's rulings, and the plan's cut

25. **ADR 0064's note:** the main session's ruling (a). §3.7.4 edits the
    page ADR 0064 wrote, so ADR 0064 gains a short dated note, what
    changed and where (ADR 0066, §3.7.4), as 6.3 added one there for its
    bullet; §8's list of dated notes gains ADR 0064's, in the records'
    commit.
26. **The records' own dates:** ruling (b). The prototype's records held a
    placeholder day; each place now holds its commit's day, set and
    checked with `--check` against that day by the plan's script, found
    by its words, never by the date alone: four places of `20-STDLIB.md`
    in the docs' task (Task 7), nine in the records' (Task 8). History
    keeps its dates: R1 to R12, this spec's approval, P1 and P2 and the
    research, of 2026-12-05.
27. **The plan's path:** ruling (c). ADR 0066 names the plan's path in its
    Status and its References, as this section's opening does.
28. **No pending CI section:** ruling (d), as 6.3's. ADR 0066 §13 keeps
    what this pull request's CI is the first run of (macOS and Windows;
    the Release workflow's run on a pull request that changes
    `crates/nova-cli/Cargo.toml` and `Cargo.lock`; the Selfhost job's
    lines with the module) and says its figures are the pull request's,
    not the record's.
29. **The cut** (§7, :1075-1110): ruling (f). Items 3 to 10 are the
    plan's Tasks 1 to 8, each test first, one commit each. P1's generator
    rule and P2's comment are the oracle's and the VM's item (4); P1's
    three golden lines the semantics' last part (5), since they call
    `captures`; `regex_api`, with its escape line, the replacements' item
    (6); the memory test at `a{0,60}!` the limits' item (7); each item's
    `index_complete` counts and snapshot its own. Where a test cannot
    fail before its code in a meaningful way, the task says so and a
    mutant shows its red: the differential's new cases (items 3, 5 and
    6, both compilers refusing alike before the module, mutants S23, S24,
    S28 and S29, item 33), P1's lines (S25), and item 7's tests, which
    pass at their tests commit, the limits being the parser's and the
    compiler's of items 3 and 4 and the engine linear from item 4, item
    7's code adding the module's words on linear time (S12 to S16, S26).
    The dev-dependency
    and `Cargo.lock`'s line come in item 4's tests, applied as a patch.

### The replay

30. **What the plan's replay found** (the split of the fixed prototype,
    replayed commit by commit on one Linux machine): the suite at the
    base `2903 1 9` and after each item `2906 1 9` (3), `2911 1 9` (4
    and 5), `2915 1 9` (6), `2920 1 9` (7) and `2922 1 9` (8, 9 and at
    the last commit), the IPv6 test the one failure; `selfhost.rs` 73 passed each
    time, its time varying from 166 to 212 s on one machine; S1's golden
    suite 158 passed, 9 excluded; the bootstrap S1 == S2 == S3 with N's
    `.ll` 13,026,170 bytes; the 28 mutants as the prototype found them (26
    caught, one equivalent, one that may pass passing), and the two of
    item 33 caught. Two of ADR 0066's
    citations of the Phase 6 plan, of 6.6's fuzzing and of §5's rule on
    dependencies, gave the lines those passages have at `594bed59`, which
    the plan's own 6.4 note, in the same commit, moves by 36 lines: they
    give the merged lines. The check cost measured again beside the base's
    own binaries: S0's check of hello world 0.085 s to 0.117 s (the tip's
    `nova` the one a test build left; with `cargo build`'s, as the base's
    was built, 0.100 s to 0.113 s, then 0.101 s to 0.123 s), N's 0.467 s
    to 0.663 s, the playground's compile of it 47.5 ms to 53.4 ms (median
    of five), on a busier machine than the prototype's part 4,
    whose +31%, +30% and 37.8 ms to 47.5 ms ADR 0066 keeps. The disk's
    rule before the suite's third run is 8,950 MiB free, since that run
    takes up to 2,464 MiB here.
31. **CI** (§4, :879-930): each Test job counts 19 tests and one result
    line more (`2923/0/9`, `2920/0/9` and `2897/0/9` expected, from
    #157's); the Selfhost job's times, scaled from #157's by the local
    ratio, stay under the 80, 100 and 110 s lines; the Playground job's
    sizes grow by about 7.8% raw and 6.1% gzipped, far under 5,000,000
    bytes; and the Release workflow runs on the pull request, its four
    builds, the `.vsix`, std's documentation site and `prepare` expected
    green, `publish` skipped, since it runs only on a tag's push, so
    nothing is published.

### The plan's fact-check

32. **The other std snapshots** (§5 item 4, :1005-1006: "The other 22
    std snapshots and the help snapshots do not change"): `594bed59`
    has 21 `stability__std_*.snap`, 22 with `std_regex`. Read: "The
    other 21 std snapshots". ADR 0066 §12 says 22 of std's, one new.
33. **Two mutants on N's tables** (§5, :1018-1035): no mutant of §5's
    touches N's `IMPORTED_STD` or `STD_MODULES` entries, so nothing
    showed the differential's native new cases but the E0093 one (the
    check, MIR and three resolution cases) failing, since they pass on
    both sides alike before the module (item 29). The list gains two:
    N's `IMPORTED_STD` without `regex`, which then is glob-imported into
    every program, so 20 tests of `selfhost.rs` fail, the resolution, HIR
    and MIR differentials and their copies with Windows line endings
    among them; and N's `STD_MODULES` without the module, the native std
    part then lacking it, 14 failing, the same six differentials among
    them. Each is caught by exactly the tests its first run found: 30
    mutants, 28 caught, one equivalent and one that may pass passing. A
    failing test's report names only the first file whose dumps differ:
    of the five, both mutants' reports name the check case, and the
    second's the glob import's E0002 case (the first's MIR comparison
    names the golden `regex_api` first); the other three, item 35.
34. **The Release workflow's smoke tests** (§4, :915-918: "the four
    builds and smoke tests"): three of the four builds are smoke-tested;
    `x86_64-apple-darwin` is cross-built on an Apple Silicon runner with
    `smoke: false` (`.github/workflows/release.yml:50-52`), so it is
    built but not run.

### The plan's second fact-check

35. **The three new cases no mutant's report names** (§5, :1018-1035,
    and item 33): `cases/resolve/a_list_import_of_regex.nova`,
    `cases/resolve/regex_is_seen_only_through_an_import.nova` and
    `cases/mir/regex_find.nova`. Each was run alone through S0 and
    through N built, as `selfhost.rs` builds it, from a copy of
    `selfhost/` with item 33's first edit, then with its second, and
    compared as the resolution and the MIR differentials compare them,
    the dumps byte for byte and both sides exiting 0: each differs
    under both edits (N refuses `import regex`, E0001 under the first
    and E0092 under the second, so its MIR dump of `regex_find` stops
    at `checked=false`), and agrees with N built from an unedited copy,
    with Windows line endings too. So every new case of the
    differential is shown failing by a mutant: the WASM ones by S23's
    reports, the E0093 one by S24's, the check case and the glob
    import's by item 33's, and these three by these runs. ADR 0066 §12
    says so.

36. **The review's V2: an iteration that matches the empty text** (§3.3,
    :437-441: "in the order a backtracking engine would try them. Perl's,
    RE2's and Rust's rule"; item 3), of 2026-12-06. Where an iteration of
    a repetition matches the empty text, Nova, like Rust's crate and RE2,
    skips it and tries the next alternative, where Perl and PCRE end the
    repetition: `(a*|b)*` on `aab` is `0..3` here and in the crate, `0..2`
    in Perl and PCRE; in `(a|)*` on `aa` group 1 is `1..2` here, `2..2` in
    Perl. The docs and the records said "as Perl and PCRE do" without it.
    The user's ruling P3, of 2026-12-06, "แก้ถ้อยคำให้ตรงจริง (แนะนำ)" ("correct the
    wording to the facts", recommended): no engine change; §20, the
    module's docs, ADR 0066 (§3, §10) and the Phase 6 plan's note say so,
    and `regex_semantics` states both. Item 3's "Perl's and PCRE's order"
    holds but for this class, which §3.10 item 1 gains as a departure
    from "PCRE-compatible".
