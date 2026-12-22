# Phase 6.7b: the error index, and the link in each diagnostic

- **Date:** 2026-12-20. **Status:** approved by the user on 2026-12-20,
  with R1 to R22 (§11), as drafted.
- **The user's decisions** that bind 6.7b: L2, L3 and L4 of 6.7's
  brainstorm of 2026-12-19, recorded in ADR 0070 as 6.7b's; and M1 to
  M7, E0091, Fix and URL promise, of 6.7b's brainstorm of 2026-12-20.
  Each is quoted in §11, with this spec's own recommendations, R1 to
  R22, for the user to approve or change.
- **What 6.7 now is** (M1): four pull requests, in order, where ADR
  0070 has three: **6.7a**, Rust's `missing_docs`, merged; **6.7b**,
  this spec: the error index, the link in each rendered diagnostic, and
  the language server's `codeDescription`; **6.7b2**, `std/dom` in
  std's documentation (its examples built for WASM, std's site, its
  outline snapshot, the two READMEs, ADR 0047's and ADR 0064's notes);
  **6.7c**, the references. ADR 0071 records the fourth (§8).
- **Branch:** `claude/loving-archimedes-frtf5q-67b` (R1), from `main` at
  `7931762d` (6.7a merged, ADR 0070). Nothing is pushed without the
  user's word.
- **The records' rule:** every record this pull request writes names
  `main`'s commits only, by 8 characters; pull requests as
  `Sakeerin/nova#N`; no local or scratch path, no person's name or
  email, no model identifier; the user is "the user".
- **Inputs:** `docs/phase-6-plan.md`'s 6.7 and its 6.7a amendment
  (`:806-864`), gate item 3 (`:54-58`), §3 decision 6 (`:331-338`),
  decision 8, the site (`:344-353`), 6.8's entry (`:866-887`); ADR 0070
  §1 (`docs/adr/0070-rust-docs-and-6-7-in-three.md:83-94`); ADR 0064
  (`:427-428`, `:656-658`); ADR 0065 (`:533`); `docs/stability.md:60-89`;
  `CONTRIBUTING.md:52-69`; the master spec's §5.3
  (`nova-spec/00-MASTER-SPEC.md:1112-1120`); the catalog
  (`nova-spec/12-TYPESYSTEM.md:289-324`); 6.7a's spec and ADR 0070,
  whose shape this one keeps; and the research of 2026-12-20 at
  `7931762d`, read-only, with probes of the already built debug `nova`
  on scratch files. No build or test was run for it. What it could not
  check is marked "unverified here", and §6 says who checks it, when,
  and with what.

## 1. What 6.7b delivers

The plan's 6.7a, as ADR 0070 §1 and M1 cut it, leaves 6.7b "the error
index (`docs/errors/`, name per spec), an entry per code with its
title, explanation, example and fix; the link in each rendered
diagnostic and the language server's, from one base address; the tests
of §3 decision 6" (`docs/phase-6-plan.md:812-816`), and gate item 3's
"every code a diagnostic can carry has an error-index entry, and each
rendered diagnostic its link, both held by tests" (`:56-57`). With L2 to
L4 and M1 to M7, 6.7b delivers:
1. **The error index, as Markdown** (L2, M5, M6): `docs/errors/`, one
   page per code a diagnostic carries, 75, each `docs/errors/<CODE>.md`,
   plus E0088's, marked retired; and `docs/errors/README.md`, listing
   every page with its title (§3.1). Each page has the code's title, a
   line saying error, warning or retired, the explanation, an example
   that gives the code, and the fix with an example that compiles clean,
   in English. 6.8's site builder renders them to `errors/<CODE>.html`
   (M6).
2. **A new kind of code block in `nova-doc`** (M4): an info string such
   as `nova,error=E0010` or `nova,fixed` makes a block an example of the
   index, which `classify` knows, the site highlights, and `nova test
   --doc` neither runs nor warns about (§3.2).
3. **The link in each rendered diagnostic** (L4, M2, M3): the renderer
   ends every diagnostic whose code is not empty with the note `see
   https://sakeerin.github.io/nova/errors/<CODE>.html`, after every note
   and every fix's `help:` line, from one constant and one function in
   `nova-diagnostics` (§3.3). Every command prints it, and the
   playground, through the same renderer.
4. **The language server's `codeDescription`** (§3.4): the same address
   as `codeDescription.href` on every diagnostic the server publishes
   and on the copy a quick fix names.
5. **The tests** (§3.5): every code emitted outside tests has a page,
   and every page's code is emitted or retired; every example gives its
   code and every fix compiles clean, through S0 (M7, Fix), E0091 the
   one exception (decision E0091); the link in the renderer's output and
   the language server's; `classify`'s new kind.
6. **The records** (§3.6, §8): ADR 0071; the plan's 6.7 entry amended
   for 6.7b2 (M1); `docs/stability.md` (URL promise); `CONTRIBUTING.md`;
   the catalog's amendment (M5); dated notes in the master spec and ADRs
   0064 and 0065; the CHANGELOG.
7. **The review:** a fresh reviewer reads every page against the code
   that emits its code (R18, §5).

**What changes, and what does not.** Every diagnostic `nova` prints
gains one or two lines at its end (§3.3), on every command, in `nova
dev`'s forwarded errors and in the playground; nothing else of the
language, std, the CLI's flags or the dumps changes. A diagnostic's
words and the link are outside the promise (`docs/stability.md:60-64`;
URL promise, §3.6). N, in `selfhost/`, is untouched: it prints no note
(`selfhost/src/driver.nova:373-393`), and the differential drops every
line the link adds (§2.6). `nova-doc`'s public `Block` gains a variant,
an API change the promise leaves out (`docs/stability.md:65-66`). No new
crate, tool, action, target or lock line; no change of the network any
test may reach (§3.5.6).

## 2. The starting point

Read at `7931762d`. "S0" is the Rust compiler under `crates/`, "N" the
Nova compiler under `selfhost/`.

### 2.1 The codes

A literal scan of `crates/*/src/**/*.rs` for strings exactly
`[EMPLW]` and four digits gives 77; E0000 and W0000 are test-only
(`crates/nova-driver/src/lib.rs:2430-2431`, inside `#[cfg(test)] mod
doc_test_builds`, `:2411-2412`; `crates/nova-cli/src/cmd/test.rs:753`,
after `#[cfg(test)]` at `:701`). **75 codes are emitted: 55 E, 1 L, 17
M, 2 P;** every one has a site outside test code. By the crates whose
sources name each (outside `*_tests.rs`; a name may be a comparison):

| Prefix | Codes | Crates |
|---|---|---|
| E, the type checker alone (30) | E0010, E0012, E0014–E0016, E0020, E0022, E0070–E0074, E0076, E0077, E0080, E0081, E0086, E0087, E0094–E0101, E0103–E0105, E0403 | `nova-typeck` |
| E, shared (14) | E0001 (with cli, driver, resolver); E0011, E0013, E0078 (with mir); E0021, E0060 (with diagnostics' tests, lsp); E0082–E0085, E0089, E0092, E0900 (with resolver); E0106 (with lsp) | `nova-typeck` and the others named |
| E, the resolver (4) | E0002, E0090, E0102, E0107 | `nova-resolver` |
| E, MIR (4) | E0075, E0079, E0091, E0601 | `nova-mir` |
| E, the driver (3) | E0004, E0093, E0902 | `nova-driver` |
| L (1) | L0001, any lexical error | driver, resolver, fmt, playground, cli's `parse` |
| P (2) | P0001, any syntax error but depth; P0002, nested too deeply | `nova-parser` (`src/error.rs:79-85`) |
| M (17) | M0001–M0013 (the manifest and the graph), M0014–M0015 (resolution), M0016 (the lock), M0017 (a path dependency where none may be) | `nova-pm`; M0016 also `nova-index`; M0017 also `nova-cli`'s `package` |

- **Warnings:** E0021, E0102, E0103, E0104, E0105, E0106 and M0006.
- **Through helpers:** `Builder::error`
  (`crates/nova-pm/src/graph.rs:282-285`), `Checker::error`
  (`crates/nova-pm/src/manifest.rs:119-123`), the checker's `error`
  (`crates/nova-typeck/src/check.rs:8594-8597`) and the E0107 closure
  (`crates/nova-resolver/src/lib.rs:3590`) take literals at every call;
  `ParseError::code` returns the literals P0001 and P0002. So a literal
  scan finds every code (heuristic; §9 risk 6).
- **No site emits an empty code** in S0
  (`Diagnostic::(error|warning|new)("")` finds only N's test
  `selfhost/src/driver_tests.nova:190`), but `docs/stability.md:87-88`
  allows a fix to give a program "another code, or none".
- **N's codes:** `"[EMPLW]\d{4}"` literals in `selfhost/` give 56, all
  S0's. The 19 S0-only: E0091, E0902, M0001–M0017.
- **E0088, retired:** an `async fn` the compiler could not yet lower,
  rejected during Phase 2.3a until its Tasks 5 and 6 replaced the
  rejection with the state-machine transform
  (`crates/nova-cli/tests/run_tests.rs:1024-1028`, `:1119-1122`); two
  tests assert it is gone (`:1079`, `:1158`); the 6.3 spec records it
  "used and retired in Phase 2"
  (`docs/superpowers/specs/2026-12-01-phase-6-3-before-the-freeze-design.md:117`).
  No local release tag holds it in `crates/*/src` (v0.1.0 has 24 codes,
  v0.2.0-alpha.1 38; there is no local v0.4.0), and no tag holds a code
  `7931762d` lacks.
- **The catalog** (`nova-spec/12-TYPESYSTEM.md:289-324`) is a "sample",
  30 rows, of which five were never emitted: E0003, private item
  access; E0030, a recursive type without indirection; E0031, a cycle
  in trait inheritance; E0040, a returned reference to a local; E0050,
  an async/await mismatch. It lacks 50 emitted codes, and its `:324`
  promises a `nova-diagnostics::messages` module that was never written.
- E0207 and E0428, listed as "in use" in three Phase-2 plans, are
  Rust's codes in those lists, not Nova's: no tag's source holds either.

### 2.2 The renderer and its callers

- `crates/nova-diagnostics/src/render.rs` has two public functions with
  one body each, written twice: `emit_all` (`:16-69`, to stderr, colour
  `Auto`) and `render_to_string` (`:72-129`, no colour). Each builds a
  `codespan_reporting` diagnostic with `.with_code(&diag.code)`, the
  message, the labels whose files the `FileDb` holds, and
  `.with_notes(notes(diag))`; `notes` (`:131-138`) is shared: the
  notes, then `help: <title>` for each fix.
- **22 Rust files call them** (four more name `render_to_string`, std's
  `ui` function, in Nova sources inside Rust strings). In production,
  ten: `crates/nova-cli/src/cmd/{deps,doc,package,parse,test}.rs`,
  `crates/nova-cli/src/project.rs`, `crates/nova-driver/src/lib.rs`
  (`:806`, E0902 against an empty `FileDb`, so no label; `:1462`,
  `FrontendContext::render`, every `check`, `run`, `build` and `test`),
  `crates/nova-fmt/src/source.rs:48`, `crates/nova-playground/src/lib.rs:169`,
  and `render.rs` itself. In tests, twelve, of which only the
  comparisons of §2.6 read the whole text.
- `nova dev` runs a child `nova build --target wasm` and forwards its
  stderr as server-sent `error` events
  (`crates/nova-cli/src/cmd/dev.rs:147-198`,
  `crates/nova-cli/src/dev/server.rs:634-655`); the link rides along.

### 2.3 How a note prints (codespan-reporting 0.11.1)

The workspace locks `codespan-reporting` 0.11.1. From its source
(`src/term/renderer.rs`, `src/term/views.rs`), not run:
- **The header:** `severity[CODE]: message`; an empty code prints no
  brackets (`renderer.rs:174-176`, `code.filter(|code| !code.is_empty())`).
- **A note:** the outer gutter (the widest line number's width in
  spaces, then a space), `=`, a space, the note's first line; further
  lines indented (`renderer.rs:640-660`, `:702-705`). Then, after the
  last note, one empty line (`views.rs:397`).
- **The border before the notes:** after the last snippet, codespan
  draws a trailing `│` line unless the diagnostic has no notes
  (`views.rs:371-386`). So a diagnostic with labels and no notes gains
  **two** lines from a note, the border and the note; one with notes or
  fixes gains **one**.
- **No label:** the outer padding stays 0 (`views.rs:86`), so a note
  prints as ` = …`, one space, straight after the header.
- `codespan_reporting::diagnostic::Diagnostic` has a code, a message,
  labels and notes, and no field for a URL: a link is a note or nothing.

### 2.4 The language server

- **Two constructors** build an `lsp_types::Diagnostic` from a
  `nova_diagnostics::Diagnostic`: `diagnostics_for`, the published list
  (`crates/nova-lsp/src/convert.rs:88-97`, `code` at `:91`,
  `..Default::default()` at `:96`), and `lsp_diagnostic`, the copy a
  quick fix names (`crates/nova-lsp/src/code_action.rs:115-126`, `code`
  at `:120`). Both share `convert::severity`, `convert::message` and
  `convert::tags` (`convert.rs:201-229`).
- **The type:** `code_description: Option<CodeDescription>`, skipped
  when `None`, "@since 3.16.0"; `CodeDescription { href: Uri }`,
  camelCase (lsp-types 0.97.0, `src/lib.rs:369-373`, `:400-404`). `Uri`
  wraps `fluent_uri::Uri<String>`, parsed by `FromStr` under RFC 3986
  and serialised as its text (`src/uri.rs:5-53`); a relative reference
  parses too, so the type does not stop one. nova-lsp's one parser is
  `crate::uri::parse(s) -> Option<lsp_types::Uri>`
  (`crates/nova-lsp/src/uri.rs:77-80`).
- **Client capabilities:** the server reads one,
  `workspace.didChangeWatchedFiles.dynamicRegistration`
  (`crates/nova-lsp/src/lib.rs:64-70`), none for diagnostics; it sends
  `relatedInformation` and `tags` unconditionally.
- **The message** joins the notes (`convert.rs:216-229`); the link is
  not a note of the `Diagnostic`, so the message does not change.
- **Tests that read `publishDiagnostics`:** `crates/nova-cli/tests/lsp.rs`'s
  `codes` (`:37-44`), `:272`; `crates/nova-cli/tests/lsp_fixes.rs:109`;
  nova-lsp's unit test of both constructors' `tags`
  (`an_e0106_is_tagged_deprecated_in_both_conversions`,
  `crates/nova-lsp/src/code_action.rs:165-200`). None compares a whole
  diagnostic.

### 2.5 nova-doc's code blocks

- `classify` (`crates/nova-doc/src/markdown.rs:46-72`) splits an info
  string at commas and whitespace: none, or `nova`, gives
  `Block::Test { unknown }`; `ignore` first, or after `nova`, gives
  `Block::Ignored`; any other first word `Block::Other`
  (`:21-34`). `nova,error=E0010` would be `Test { unknown:
  ["error=E0010"] }`, and `nova test --doc` would run it and warn
  (`crates/nova-cli/src/cmd/test.rs:451-462`;
  `crates/nova-cli/tests/doc_test.rs:160-173`).
- Public: `classify`, `code_blocks`, `hidden`, `hide_lines`, `Block`,
  `CodeBlock`, `CodeLine` (`crates/nova-doc/src/lib.rs:23`). A
  `CodeBlock` keeps its `Block` and lines, not the raw info string
  (`markdown.rs:101-111`).
- Who reads the kind: the doc tests take `Block::Test` alone
  (`crates/nova-doc/src/doctest.rs:195-197`); the site highlights a
  block when `is_nova()` (`markdown.rs:324-327`), as `hide_lines` and
  hover read it (`:191`); `crates/nova-doc/tests/std_docs.rs:36` wants a
  `Block::Test` in each std module. Nothing reads the blocks of a `.md`
  file: doc tests come from doc comments alone (`doctest.rs:84-107`).
- Its unit test, `blocks_are_classified_by_their_first_word`
  (`markdown.rs:543-571`), lists the info strings and their kinds.

### 2.6 What pins a diagnostic's exact text today

- **`crates/nova-cli/tests/doc_test.rs:148-157`:** `nova test`'s stderr
  for a doc test's E0001, compared whole.
- **`tools/playground/examples/type_error.txt`** (7 lines), compared
  whole by three tests: `crates/nova-playground/tests/the_same_as_nova_driver.rs:186-201`
  (Test job), `tests/playground/node.mjs:68-72` and
  `tests/browser/playground.mjs:182-186` (Playground job,
  `.github/workflows/ci.yml:417-420`, Linux).
- `crates/nova-playground/tests/the_same_as_nova_driver.rs:94-108`
  compares the playground's text with `render_to_string` over
  `nova_driver::analyze`'s diagnostics: equal while both use the one
  renderer.
- **Not affected:** 230 `contains`/`starts_with`/`ends_with`/`matches`
  on a code across the tests; the header-line filters
  (`run_tests.rs:728-740`, `:9988-9991`; `wasm_tests.rs:1969-1980`;
  `doc_test.rs:361-362`), since the link's lines begin with spaces; the
  count of `┌─` lines (`run_tests.rs:734-735`); no snapshot holds a
  diagnostic; `crates/nova-cli/src/dev/server.rs:1261-1272` is
  synthetic text.
- **The differential:** `extracted_stderr`
  (`crates/nova-cli/tests/selfhost.rs:7566-7603`) keeps the header
  lines, the `┌─ ` loci and everything from the first `Error: `; the
  border and ` = see …` lines are dropped, so N, which prints neither
  (`selfhost/src/driver.nova:373-393`), stays equal.

### 2.7 What the records say

- **Decision 6** (`docs/phase-6-plan.md:334-337`): "the error index, by
  tests that every emitted code has an entry whose example gives it, and
  that each rendered diagnostic and the language server's
  `codeDescription` link to it".
- **Decision 8** (`:344-353`): the site under `/nova/` on GitHub Pages,
  built by `nova-doc`; 6.8 builds and deploys it (`:866-887`), and the
  user turns Pages on (`:880`).
- **`docs/stability.md:80-89`:** a retired code's entry "the error index
  keeps, marked retired"; `:60-64` leaves a diagnostic's words outside
  the promise, `:72-73` `nova doc`'s URLs.
- **ADR 0064** `:656-658`: "6.7a's error index keeps retired codes,
  marked retired, and puts `std/dom` on the site and in the snapshots";
  `:427-428`, "`std/dom` until 6.7a documents it". **ADR 0065** `:533`:
  "6.7a's error index gains E0106 and E0107". Since ADR 0070's split
  these are 6.7b's, and with M1 the `std/dom` parts 6.7b2's.
- **The master spec's §5.3** (`nova-spec/00-MASTER-SPEC.md:1112-1120`):
  every error has a code, a title, a span with a caret, an explanation,
  a suggestion where one applies, and a "Link to docs", through
  `nova-diagnostics` "using `codespan-reporting` + custom renderer".
- **`CONTRIBUTING.md:57-69`:** N has the lexer, parser, resolver, type
  checker, MIR and LLVM emitter; a change to one of those, "a
  diagnostic's words, order, notes, labels or fixes included", changes
  both compilers; the formatter, the language server, the WebAssembly
  backend, the package manager and `nova doc` exist once. Neither it
  nor ADR 0056 §16 names the renderer.
- **The address:** "GitHub Pages (`sakeerin.github.io/nova`)" (plan
  P4, `:95-98`), a project site under `/nova/` (`:344-346`). No code
  names it today (`git grep -i 'github\.io'` in `crates/`).

## 3. The design

### 3.1 The pages (L2, M5, M6)

**The files.** `docs/errors/<CODE>.md` for each of the 75 emitted codes
and for E0088: 76 pages. `docs/errors/README.md`, the index page (R6:
GitHub shows a directory's `README.md` beneath its listing, so the
index reads in the repository as on the site; mdBook's convention, which
decision 8 keeps open, renders `README.md` as the directory's
`index.html`). No other file in `docs/errors/`. No page for E0003,
E0030, E0031, E0040 or E0050 (M5).

**A page's layout** (R6), in this order, in English:

````markdown
# E0010: Type mismatch

**Error.** A value's type is not the one its place needs.

Nova checks each value against the type its place asks for: a `let`
with a type, an argument, a return, a field, an operator's operand. ...
(the explanation: what the code means, its usual causes, and for an
umbrella code its cases; one to four paragraphs.)

## Example

```nova,error=E0010
fn main() {
    let s: String = 1
}
```

## Fix

Give the place a value of its type, or change the type it asks for.

```nova,fixed
fn main() {
    let s: String = "1"
}
```
````

1. **The title line,** the first line: `# <CODE>: <Title>`, the code the
   file's name, the title one line in sentence case, no full stop, as
   the catalog's rows are (`12-TYPESYSTEM.md:291-322`); for an umbrella
   code (L0001, P0001, E0010, E0014, E0016, E0900) the title names the
   family, not one message. The title is the page's; a diagnostic's
   message stays the code's (§10).
2. **The status line,** the next paragraph, begins with exactly one of
   `**Error.**`, `**Warning.**` or `**Retired.**`, then words. A warning's
   says the program still builds; a retired page's says when and why
   the code stopped, and that no release gives it.
3. **The explanation,** paragraphs and lists; it may link another page
   by a relative link, `[E0011](E0011.md)`, and the repository's
   records by an absolute URL.
4. **`## Example`:** the example, one or more example blocks (§3.2)
   that together give the code; prose between them allowed.
5. **`## Fix`:** prose saying what to change, then the fixed example,
   one or more `fixed` blocks that together compile clean. Where the fix
   is a command (M0005: `nova fetch`, or any command that syncs; M0016:
   delete `nova.lock`), the prose says so, and the blocks are the
   project as it stands after it, checked by the route that runs that
   command (§3.5.4).
6. **Nothing else:** no other `##` heading (R6). No copy of the rendered
   diagnostic: its words are not promised and change with releases; a
   copy no test holds would go stale (R6). A `text` block is allowed in
   the explanation; a Nova or TOML block that is not an example is not
   (R8).

**E0091's page** (decision E0091): the title, `**Error.**`, an
explanation: a program for WASM needs a runtime function WASM's std
lacks; since 4.1 none can (`crates/nova-mir/tests/lower_tests.rs:1976-1994`),
so seeing it means a bug in `nova` or a change to std; `## Fix` says to
report it, with the repository's issues page. No `## Example` and no
example block.

**A retired page** (M5; E0088 alone): the title line
`# E0088: An async function the compiler could not lower`, then
`**Retired.** Given during Phase 2, before any tagged release, to an
async function the compiler could not yet lower; since Phase 2.3a every
such function compiles, and no release gives E0088.`, then a paragraph
of history. No `## Example` or `## Fix`, no example block. It is kept
because `docs/stability.md:84-87` keeps a retired code's entry; with no
tagged release ever giving it, the page records the number as used, so
that no later diagnostic takes it.

**The index page,** `docs/errors/README.md`:

```markdown
# The error index

Every diagnostic `nova` prints carries a code, such as `E0010`, and ends
with a link to the code's page here. ... (E codes: the compiler; L: the
lexer; P: the parser; M: the package manager; a retired code's page is
kept, marked retired; `docs/stability.md` says how codes change.)

| Code | Title |
|---|---|
| [E0001](E0001.md) | Cannot find a name |
| ... |
| [P0002](P0002.md) | Nested too deeply |
```

One row per page, sorted by code (E, L, M, P), each the page's code
linking `<CODE>.md` and its title as the page's title line has it; a
retired row the same, the page saying it is retired.

**How 6.8 finds them** (M6): every `docs/errors/*.md`; `README.md`
becomes `errors/index.html`, `<CODE>.md` becomes `errors/<CODE>.html`,
and a link to `X.md` in them a link to `X.html`, as mdBook does. The
example blocks render as the site renders Nova blocks today, highlighted
(§3.2); 6.8's `check_links` (`crates/nova-doc/src/links.rs:19`) then
holds the pages' relative links. Until 6.8 deploys, every printed link
points at a page that does not exist yet (§9 risk 1). 6.7b's test holds
the pages' relative links meanwhile (§3.5.3).

### 3.2 The example block (M4)

**The info string** (R7). Split at commas and whitespace, empty words
dropped, as `classify` splits today:

```
info     = lang *( sep word )
lang     = "nova" / "toml"
expect   = "error=" CODE / "fixed"
word     = expect / "file=" PATH / route / other
route    = "test" / "run" / "package" / "index" / "target=wasm"
```

- A block is an **example** when its first word is `nova` or `toml`
  and a later word is `fixed` or begins `error=`, and, for `nova`, no
  word is `ignore` (`ignore` keeps its precedence, `markdown.rs:62-63`).
  Otherwise a block is classified as today: `toml` without one of those
  words stays `Other`, so every existing TOML block is unchanged.
- **`error=CODE`:** the example must give `CODE`; **`fixed`:** it is a
  fix and must compile clean (Fix). The first such word is the block's
  expectation; a second goes to the block's other words, which the test
  refuses.
- **`file=PATH`:** the file the block is, relative to the example's
  root, `/`-separated. A single Nova block may leave it out
  (`main.nova`); a TOML block names it, `nova.toml` or `nova.lock`,
  under a directory where the example has several packages
  (`app/nova.toml`).
- **The route words** say how the test compiles the example (§3.5.4);
  `classify` keeps them, in order, without reading them: the grammar's
  meaning beyond the expectation and the file is the test's.

**The type** (R7), in `crates/nova-doc/src/markdown.rs`:

```rust
pub enum Block {
    Test { unknown: Vec<String> },
    Ignored,
    /// An example of the error index (`docs/errors/`, 6.7b spec §3.2):
    /// shown as its language, highlighted when Nova; never a doc test.
    Example(Example),
    Other,
}

/// An error index example's info string: `nova,error=E0010`,
/// `toml,fixed,file=nova.toml`.
pub struct Example {
    /// Whether it is Nova; else TOML.
    pub nova: bool,
    /// `error=CODE`'s code: the example must give it; `None` for
    /// `fixed`, a fix, which must give none.
    pub error: Option<String>,
    /// `file=PATH`'s path, if it has one.
    pub file: Option<String>,
    /// Its other words, in order, which the error index's test reads.
    pub words: Vec<String>,
}
```

`is_nova` becomes `Block::Example(e) => e.nova`, `Block::Other =>
false`, the rest `true`. `Example` derives as `Block` does (`Debug,
Clone, PartialEq, Eq`), and `lib.rs:23` exports it.

**Who sees it, and how** (no code change beyond `classify` and
`is_nova`):
- **`nova test --doc` and `--std`:** `doc_tests_of` takes `Block::Test`
  alone (`doctest.rs:195-197`), so an example block in a doc comment is
  neither run nor warned about (M4); a test holds it (§3.5.5).
- **The site and hover:** a Nova example is highlighted and its hidden
  lines hidden, through `is_nova` (`markdown.rs:191`, `:324-327`); a
  TOML example is shown as written, as `Other` is. The pages refuse
  hidden lines anyway (R8), so what is shown is what is compiled.
- **`std_docs.rs:36`** still wants a `Block::Test` in each std module:
  an example block does not count, and none is in std.

**Alternatives** (§11, R7): separate example files beside the pages,
which the Markdown repeats and a test compares (two copies of each
example); a test that reads the raw info strings itself (`CodeBlock`
keeps none, so `code_blocks` would need a field; M4 chose the kind); a
fully parsed `Example` with a route enum (more public API in `nova-doc`
for a test's needs).

### 3.3 The link (L4, M2, M3)

**The address** (R2), in `crates/nova-diagnostics/src/lib.rs`, after
`impl Diagnostic`:

```rust
/// The error index on the project site, `https://sakeerin.github.io/nova/errors/`:
/// a page per code, `<CODE>.html`, from `docs/errors/<CODE>.md` (ADR 0071).
pub const ERROR_INDEX: &str = "https://sakeerin.github.io/nova/errors/";

/// The page of `code` in the error index, such as
/// `https://sakeerin.github.io/nova/errors/E0010.html` for `E0010`; `None`
/// for an empty code, which has no page.
pub fn code_url(code: &str) -> Option<String> {
    (!code.is_empty()).then(|| format!("{ERROR_INDEX}{code}.html"))
}
```

- The docs hold the address in backticks, so rustdoc's `bare_urls`,
  denied by the Clippy job's `cargo doc` step (ADR 0070 §6), does not
  fire; `#![deny(missing_docs)]` (`lib.rs:10`) wants both docs.
- **No environment override** (R2): a `NOVA_` variable would be outside
  the promise (`docs/stability.md:77-78`), would let a binary print an
  address the documentation does not give, and serves no test: the
  tests read the constant, and the link is not one of the site's own
  links, which 6.8's `check_links` checks.
- **An empty code** (R3) has no page, so no link and no
  `codeDescription`. No code's form is checked beyond that: every code
  emitted is a literal of the index's form (§2.1), held by §3.5.2.

**The renderer** (L4, M2): `notes` gains the link as its last item, so
both `emit_all` and `render_to_string` print it:

```rust
/// The notes, then each fix's title as `help: …` (spec 3.4b §3.3), then
/// `see <url>`, the code's page in the error index (6.7b spec §3.3).
fn notes(diag: &Diagnostic) -> Vec<String> {
    diag.notes
        .iter()
        .cloned()
        .chain(diag.fixes.iter().map(|f| format!("help: {}", f.title)))
        .chain(crate::code_url(&diag.code).map(|url| format!("see {url}")))
        .collect()
}
```

**The two bodies stay as they are** (R4): the link needs only `notes`,
which both already share; merging the two bodies into one (about 40
lines fewer) is a refactor of its own, with no test of `emit_all`'s
colour path, that 6.7b does not need. The alternative, and its cost, in
§11.

**The exact lines,** projected from §2.3's source (§6 item 3 renders
each):

- **Labels, no notes** (E0010, `type_error.txt`): two lines added, the
  border and the link:
  ```
  error[E0010]: type mismatch: expected `String`, found `Int`
    ┌─ main.nova:5:21
    │
  5 │     let s: String = add(1, 2)
    │                     ^^^^^^^^^ here
    │
    = see https://sakeerin.github.io/nova/errors/E0010.html

  ```
- **A two-digit line** (`doc_test.rs:148-157`): the gutter is three
  spaces, `   │` and `   = see https://sakeerin.github.io/nova/errors/E0001.html`.
- **Notes and fixes** (E0060 with a note and a fix): one line added,
  after the last `help:`:
  ```
    = a note
    = help: make `x` mutable
    = see https://sakeerin.github.io/nova/errors/E0060.html
  ```
- **No label** (E0902 against an empty `FileDb`; a manifest that cannot
  be read): one line added, ` = see …`, one space, straight after the
  header.
- **An empty code:** `error: message`, as today, nothing added.
- **Colour:** in `emit_all`, `=` takes the note bullet's colour, the
  text none, as every note today.

**Who prints it** (M3): every caller of §2.2, so `nova check`, `run`,
`build`, `test`, `fmt`, `doc`, `package`, `add` and `parse`, `nova
dev`'s error events, `nova fmt`'s internal-error text, and the
playground, whose page shows it as text, not a link
(`tools/playground/page.js:66-74`, `:167-173`). The playground's
`type_error.txt` gains the two lines once; its three comparisons agree
(§3.5.7).

**N** (R15): unchanged. The link is the renderer's, which N does not
have; N prints the header and loci alone, and the differential drops
the rest (§2.6). `CONTRIBUTING.md`'s rule gains a line saying so (§3.6).

### 3.4 The language server

**One helper** (R5), in `crates/nova-lsp/src/convert.rs` beside `tags`:

```rust
/// `d`'s page in the error index, as `codeDescription` (6.7b spec §3.4);
/// `None` for an empty code.
pub(crate) fn code_description(d: &Diagnostic) -> Option<lsp::CodeDescription> {
    let href = crate::uri::parse(&nova_diagnostics::code_url(&d.code)?)?;
    Some(lsp::CodeDescription { href })
}
```

**Both constructors** set `code_description: convert::code_description(d)`:
`diagnostics_for` (`convert.rs:88-97`) and `lsp_diagnostic`
(`code_action.rs:115-126`), so a client matching a quick fix's
diagnostic with the published one sees the same fields.
- **No capability check** (R5): the server reads none for diagnostics
  and already sends `relatedInformation` and `tags` unconditionally
  (§2.4); a client without `codeDescriptionSupport` is expected to
  ignore the field, as one without tag support does `tags` today (client
  behaviour, unverified here; how VS Code shows it, §6 item 9).
- **No `unwrap()`** (`CONTRIBUTING.md:52`): an address that does not
  parse gives `None`, which the unit test of §3.5.8 catches, since it
  requires `Some` with the exact `href`.
- **The JSON:**
  `{"range": …, "severity": 1, "code": "E0002", "codeDescription":
  {"href": "https://sakeerin.github.io/nova/errors/E0002.html"},
  "source": "nova", "message": …}`.

### 3.5 The tests

Each test reads its files when it runs, never by `include_str!`, so
packaging sees nothing new; none uses the network.

#### 3.5.1 What holds what

| Rule | Test | File |
|---|---|---|
| Every code emitted outside tests has a page; every page's code is emitted or retired | `every_emitted_code_has_a_page_and_every_page_a_code` | `crates/nova-cli/tests/security.rs` |
| The scan reads string literals outside comments and test code | `the_code_scan_reads_literals_outside_comments_and_tests` | `security.rs` |
| Every page has its title, status and sections, and the index lists it | `every_page_has_its_title_status_and_sections` | `crates/nova-cli/tests/errors.rs` (new) |
| Every example gives its code, every fix none, every rendered diagnostic its link | `every_example_gives_its_code_and_every_fix_none` | `errors.rs` |
| The link's place and form; none for an empty code | three units | `crates/nova-diagnostics/src/lib.rs` |
| `classify` knows the example | units | `crates/nova-doc/src/markdown.rs` |
| `nova test --doc` neither runs nor warns about an example | `an_error_example_block_is_neither_run_nor_warned` | `crates/nova-cli/tests/doc_test.rs` |
| `codeDescription` in both constructors | `both_constructors_link_the_code_s_page` | `crates/nova-lsp/src/code_action.rs` |
| Every published diagnostic carries its href | `codes` | `crates/nova-cli/tests/lsp.rs`, `lsp_fixes.rs` |
| The exact text | updated expectations | `doc_test.rs`, `type_error.txt` |

#### 3.5.2 The inventory (R12, R13)

**`every_emitted_code_has_a_page_and_every_page_a_code`,** in
`security.rs` beside 6.6's and 6.7a's scans of the repository's Rust,
whose readers it reuses (R12):
- **The scan:** every `.rs` file under `crates/*/src`, test files aside
  as the `unsafe` scan finds them (`under_tests`, `module_files`); in
  each, the string literals outside comments and outside test code
  (`test_code`), plain or raw, whose text is exactly a code
  (`[EMPLW]` and four digits). `lexed` (`security.rs:88-139`), which
  blanks literals, also returns each literal's span, its callers
  unchanged otherwise. Each code keeps its first file and line, for the
  message. Today: the 75; E0000 and W0000 fall in test code.
- **The pages:** `docs/errors/*.md` but `README.md`; each file's stem
  must be a code; the status line (§3.1 item 2) says whether it is
  retired.
- **Rule 1:** every scanned code has a page; the message names the
  code's first site and the missing file (for example, "E0108 is
  emitted at <file>:<line> but docs/errors/E0108.md is missing").
- **Rule 2:** every page whose status is not retired names a scanned
  code; a retired page names none: "docs/errors/E0110.md: E0110 is not
  emitted; mark it retired"
  and "docs/errors/E0088.md is retired, but E0088 is emitted at …".
- **Retired is the page's word,** not a list in Rust (R13): when a code
  stops being emitted, rule 2 fails until its page says retired, which
  is `docs/stability.md:84-87`'s rule held.
- **`NOT_YET`** (R12): during the cut (§7) a sorted list of the codes
  whose pages are still to come; a code on it must have no page (so the
  list cannot go stale) and must be scanned; the pages' commits shorten
  it and the last removes it, as 6.7a's.
- **N is not scanned:** its 56 codes are S0's, and a code only N gave
  would fail the differential first.
- **Heuristic, named:** a code built at run time (`format!`) would
  escape the scan; none exists (§2.1). A comparison naming a code no
  site emits would demand a page; none exists, and the failure names
  its line.

**Its unit,** `the_code_scan_reads_literals_outside_comments_and_tests`:
`"E0010"` read; in a `//` or `/* */` comment, in a `#[cfg(test)]`
module, in `#[test]` fn, not read; `"E00100"`, `"E0010 "`, `"e0010"`
not codes; `r"M0003"` read.

Size: about 120 to 200 lines with the unit.

#### 3.5.3 The pages' shape

**`every_page_has_its_title_status_and_sections`,** in the new
`crates/nova-cli/tests/errors.rs` (R12), over `docs/errors/`:
- `README.md` and code-named `.md` files only;
- each page: the title line `# <CODE>: <Title>`, `<CODE>` its file's
  stem, a non-empty title of one line with no full stop at its end;
- the status paragraph begins `**Error.**`, `**Warning.**` or
  `**Retired.**`;
- its `##` headings exactly `## Example` then `## Fix`, but a retired
  page (none) and E0091's (`## Fix` alone);
- its code blocks, by `nova_doc::code_blocks`: `Example` or `Other`
  only (R8): no plain `nova` block, which nothing would test, and no
  `ignore`; no hidden line in an example (R8); every example block's
  expectation and other words well formed (§3.5.4), its `file=` a
  relative path without `..`, `\` or a leading `/`, ending `.nova`,
  `nova.toml` or `nova.lock`;
- every relative link in a page names an existing page;
- `README.md`'s table: one row per page, in code order, each
  `[<CODE>](<CODE>.md)` with the page's title; no other row.

Its red is §5's mutants. Size: about 100 to 150 lines.

#### 3.5.4 The examples (M7, Fix, E0091, R9, R10, R11)

**`every_example_gives_its_code_and_every_fix_none`,** in `errors.rs`:
for each page but the retired ones and E0091, its examples, compiled by
S0 alone (M7):
- **The examples:** the page's blocks with `error=`, all naming the
  page's code, are the failing example; its `fixed` blocks the fixed
  one. Each is at least one block (R8: one failing and one fixed
  example per page; several blocks are several files of one example).
  All blocks of one example carry the same route words. A block
  without `file=` is `main.nova` and must be the example's only block;
  two blocks never name one file.
- **Where it is written:** a fresh directory per example, under
  `std::env::temp_dir()`, named for the page and the example, as the
  suite's `fresh` helpers do (`doc_test.rs:16-21`), removed first.
- **Its root and entry:** a project when one of its files is a
  `nova.toml`: the directory of the first `nova.toml` block in the
  page's order (E0004's `app/`, M0008's `app/`); else a loose program,
  whose entry is the first `.nova` block.
- **The routes** (R9: in-process where the API allows, the binary
  where it does not, the main session's default):

| Words | How | Codes (failing; fixed alike) |
|---|---|---|
| none | in-process: `nova_driver::analyze_program` with `DiskSources` and `Options::default()`; a loose program by `Program::for_file(entry)`, a project by `Program::for_package_in(root, Roots::Check, &offline)`, `offline` an `Offline` whose registry is an empty directory of the test's, `lock: None`, `dev: true` | 67 codes, M0005 and M0016 among them |
| `test` | in-process, `Options { tests: true, .. }`; a project with `Roots::Test` | E0084, E0085 |
| `target=wasm` | the binary: `nova check --target wasm <entry>` (`analyze` has no target, `crates/nova-driver/src/analyze.rs:46-62`) | E0090; E0092's fix |
| `run` | the binary: `nova run <entry>`; its fix must exit 0 | E0902 |
| `package` | the binary: `nova package` in the root | M0017 |
| `index` | the binary: `nova check` in the root, which syncs with the test's local index | M0014, M0015; M0005's and M0016's fixes |

- **The binary's environment** (R9): every run sets `NOVA_INDEX` to the
  test's local index and `NOVA_HOME` to a fresh directory, so no
  example reaches the default index
  (`crates/nova-index/src/location.rs:6`), which `nova check` syncs with
  first when a project has a registry dependency (the research saw
  it). The local index (R21) is made once per run, as `registry.rs`'s
  `Fixture` makes one (`crates/nova-cli/tests/registry.rs:59-101`): a `config.json` and one
  package, `geom` 1.0.0 with an empty library, published by `nova
  publish`. Its pages say so in prose: M0014 asks for `http`, which it
  lacks; M0015 for `geom = "2"`, which no version meets.
- **The codes read:** in-process, `Analysis.diagnostics`'s codes and
  severities, and the text `render_to_string(&a.db, &a.diagnostics)`;
  by the binary, its stderr's header lines, `error[CODE]` or
  `warning[CODE]`, and the stderr itself.
- **A failing example passes** when it gives at least one diagnostic,
  every one of them carries the page's code (R10: exactly the code, not
  "contains"; E0011's twice and P0001's three are one code), and each
  has the page's severity, error or warning by its status line; an
  error example's binary exits non-zero.
- **A fix passes** when it gives no diagnostic at all (R10: stricter
  than Fix's "no error, and not the page's code", which it implies) and
  the binary exits 0.
- **The link** (R11): in every example's rendered text, each
  diagnostic's last note line is `= see <code_url(code)>`, at its
  gutter; the test splits the text at its header lines. So the 74
  codes' real diagnostics, every shape the renderer meets in them, hold
  M2.
- **The exception** (decision E0091): a `NO_EXAMPLE` list in
  `errors.rs` holds E0091, with its reason, "no program gives it: WASM's
  std has every runtime function a program can reach
  (crates/nova-mir/tests/lower_tests.rs:1976-1994)"; its page has no
  example block, and the list may hold only scanned codes whose pages
  have none. `a_runtime_function_wasm_lacks_is_e0091` keeps holding the
  code itself.
- **Every failure is collected,** page by page, and reported together,
  not at the first (R19).
- **Parallel** (R19): the examples run on `std::thread::scope` threads,
  as many as `std::thread::available_parallelism`, each with its own
  directories; the binary's runs are separate processes.
- **Cost** (estimate, §6 item 2 measures): 74 pages, 148 examples, 135
  in process and 13 by the binary, plus one `nova publish`; about 0.1 to
  0.15 s each on Linux debug (the research's 57 `nova check` runs in
  6.69 s), so 15 to 25 s serial and about 5 s on four threads; Windows
  slower, unmeasured.

Size: about 300 to 450 lines.

#### 3.5.5 The block kind

- `blocks_are_classified_by_their_first_word` gains cases:
  `nova,error=E0010` and `nova error=E0010` an example; `nova,fixed`;
  `toml,fixed,file=nova.toml` an example that is not Nova; `toml` and
  `toml,file=nova.toml` still `Other`; `nova,ignore,error=E0010`
  `Ignored`; `is_nova` of each.
- **New,** `an_example_reads_its_expectation_file_and_words`:
  `nova,error=E0084,test,file=src/main.nova` gives `error: E0084`,
  `file: src/main.nova`, `words: ["test"]`; a second expectation and a
  second `file=` go to `words`, in order.
- **New,** `an_error_example_block_is_neither_run_nor_warned`, in
  `doc_test.rs` beside `an_unknown_word_warns_and_its_block_runs`
  (`:160-173`): the calculator library with one doc block turned to
  `nova,error=E0010`; `nova test` passes, its doc section one test
  fewer, its stderr empty.

#### 3.5.6 The link

- **Units in `crates/nova-diagnostics/src/lib.rs`** (R11):
  `a_code_s_url_is_its_page_on_the_site`: `code_url("E0010")` is
  `Some("https://sakeerin.github.io/nova/errors/E0010.html")`, the
  address written out in the test so that a change to the constant
  shows; `code_url("")` is `None`.
  `the_renderer_ends_each_diagnostic_with_its_link`: by
  `render_to_string`, the exact text of four shapes: labels without
  notes (the border and the link), a two-digit line, notes and a fix
  (the link after `help:`), and no label (` = see …` after the header).
  `a_diagnostic_with_no_code_has_no_link`: no `see`, no border.
  `the_renderer_prints_each_fix_as_a_help_line_after_the_notes`
  (`:336-352`) also finds `= see` after `= help:`.
- **Integration:** `check_reports_type_errors_with_code`
  (`crates/nova-cli/tests/run_tests.rs:958-966`) also requires
  `nova_diagnostics::code_url("E0010")`'s address in `nova check`'s
  stderr: `emit_all`'s path, through the binary.
- **The examples' text** (§3.5.4) holds it for every code.

#### 3.5.7 The exact text

- `doc_test.rs:148-157`'s expected stderr gains `   │` and
  `   = see https://sakeerin.github.io/nova/errors/E0001.html` after the
  caret line.
- `tools/playground/examples/type_error.txt` gains `  │` and
  `  = see https://sakeerin.github.io/nova/errors/E0010.html` after the
  caret line, before the blank line (M3): 9 lines. The Rust comparison,
  `node.mjs` and `playground.mjs` read the one file and agree.

#### 3.5.8 The language server

- **New unit,** `both_constructors_link_the_code_s_page`, in
  `code_action.rs`'s tests beside the `tags` test (`:165-200`), on its
  E0106 and E0021 program: each published diagnostic's and each quick
  fix copy's `code_description` has `href` the text of `code_url` of its
  code; a `Diagnostic` with an empty code gives `None`.
- **`lsp.rs`'s `codes`** (`:37-44`), which every diagnostics test calls,
  also requires each item with a code to carry
  `codeDescription.href == code_url(code)`, and none without one; so
  every `publishDiagnostics` the suite reads holds it.
- **`lsp_fixes.rs:109`:** the action's diagnostic's
  `codeDescription.href` is E0060's page.

### 3.6 The records

- **ADR 0071,** `docs/adr/0071-the-error-index-and-its-link.md` (R1):
  §8.
- **The plan** (M1): a dated amendment after 6.7a's (`:834-864`): 6.7 is
  four pull requests, 6.7b2 holding `std/dom` (its WASM-built examples,
  std's site, its snapshot, the READMEs, ADR 0047's and 0064's notes);
  gate item 3's "std's documentation tests cover every public module,
  `std/dom` included" (`:54-55`) is 6.7b2's; decision 6's index part is
  6.7b's, with E0091's exception; 6.8's entry renders `docs/errors/` at
  `errors/<CODE>.html` (M6, URL promise); and the note that 6.7b is
  done, with its figures. "This plan's `path:line`s stay `4fe11d55`'s."
- **`docs/stability.md`** (URL promise): "Error codes" gains: "The
  error index, `docs/errors/`, has a page per code, a retired code's
  kept and marked retired." The list of words outside the promise
  (`:60-62`) gains "the link to the error index each diagnostic ends
  with": its address is words for people, as the message is.
- **`CONTRIBUTING.md`** (R15): the two-compilers paragraph's last
  sentence (`:67-69`) adds "the renderer, with the link it adds to each
  diagnostic, which N does not print and the differential does not read"
  among what exists once; and a line under it: "A new code needs its
  page in `docs/errors/` in the same pull request, with an example that
  gives it and a fix that compiles clean; a code no longer emitted keeps
  its page, marked retired (ADR 0071)."
- **`nova-spec/12-TYPESYSTEM.md`** (M5): a dated paragraph after the
  catalog's (`:324`): the full list is the error index, `docs/errors/`,
  a page per emitted code and E0088's, retired; the
  `nova-diagnostics::messages` module `:324` names was never written, and the pages hold what it
  would have; E0003, E0030, E0031, E0040 and E0050 were never emitted
  by any release, so they have no page.
- **The master spec:** under §5.3 (`:1112-1120`) a dated note: the
  "Link to docs" is the last note a diagnostic prints, `see <url>`, its
  code's page, the explanation and the fix on the page; and a Phase-6
  note after 6.7a's (`:1052-1060`).
- **ADR 0064** (`:656-658`) and **ADR 0065** (`:533`): dated notes, the
  index and its retired E0088 done by 6.7b, `std/dom` 6.7b2's; ADR 0064
  `:427-428`, ADR 0047's note and the READMEs are 6.7b2's.
- **The CHANGELOG:** §8.

### 3.7 Departures, in one place

Each recorded in ADR 0071 (§8):
1. **Four pull requests, not three** (M1): `std/dom` leaves 6.7b for
   6.7b2, with gate item 3's `std/dom` part; ADR 0070 §1 and the plan's
   6.7a amendment (`:839-844`) amended.
2. **The index is Markdown in 6.7b, pages in 6.8** (M6): the plan's
   "the error index (`docs/errors/`, name per spec)" is the sources and
   their tests; the HTML and the deploy are 6.8's, and until then the
   printed links answer nothing.
3. **One exception to "every emitted code has an entry whose example
   gives it"** (decision 6, `:334-336`): E0091 (decision E0091).
4. **The five catalog-only codes get no page** (M5), and the catalog is
   amended; E0088, never in a tagged release, gets a retired page.
5. **Each fix is a tested example too** (Fix), beyond decision 6.
6. **A new kind of block in `nova-doc`'s public `Block`** (M4).
7. **The playground prints the link** (M3): its text changes, with
   `type_error.txt`.
8. **The master spec's §5.3 and the catalog's `:324`** are met by the
   pages, not by a `nova-diagnostics::messages` module or by the
   terminal: the terminal shows the code, title, span and caret, notes,
   fixes and the link; the page the explanation, example and fix.
9. **`CONTRIBUTING.md`'s rule names the renderer** (R15).
10. **The index's URLs are not promised** (URL promise); ADR 0071
    records the intent never to move them.

## 4. CI

**What runs on this pull request:** `ci.yml` alone. No path of
`release.yml`'s pull request list (`release.yml:15-27`) or of
`advisories.yml`'s changes: no manifest, lock, build script, script or
workflow.

**Each job's expected result:**
- **Test** (three systems, `cargo test --locked --workspace
  --all-features`, `ci.yml:83-88`): green; one new test binary,
  `errors`; the workspace's tests up by ten (§3.5.1: three in
  `nova-diagnostics`, one in `nova-doc`, one in `nova-lsp`, one in
  `doc_test.rs`, two in `security.rs`, two in `errors.rs`); the changed
  expectations (`doc_test.rs`, `type_error.txt` through
  `the_same_as_nova_driver.rs`, `lsp.rs`, `lsp_fixes.rs`,
  `run_tests.rs`) green. **Added time:** the examples, about 5 s on
  Linux on four threads (§3.5.4), Windows and macOS read from their
  logs; the rest under a second.
- **Playground** (Linux): the compiler built for wasm32 renders the
  link; `node tests/playground/node.mjs` and `tests/browser/playground.mjs`
  compare its text with the new `type_error.txt` (§3.5.7). Its size
  budget (ADR 0063, 5,000,000 bytes gzipped) is untouched by a constant
  and a `format!`.
- **Clippy and rustdoc** (three systems): Clippy under `-D warnings` on
  the new code and tests; the `cargo doc` step under `RUSTDOCFLAGS=-D
  warnings` reads `ERROR_INDEX`'s and `code_url`'s docs (`bare_urls`,
  §3.3) and `Example`'s.
- **MSRV (1.78):** `cargo check --locked --workspace` builds the
  libraries and binaries, not the tests: `bool::then`, inline format
  arguments and `Option`'s `?` are older than 1.78. The tests use
  `std::thread::scope` (1.63) and `available_parallelism` (1.59), and no
  `LazyLock` (1.80) or `Option::is_none_or` (1.82), so a later MSRV test
  build would hold too.
- **Selfhost** (three systems): unchanged; N prints no note and the
  differential drops every line the link adds (§2.6). No case is added
  (M7).
- **Browser, Installed nova, Packaged nova, Rustfmt, Dependencies, VS
  Code extension:** as before; no test of theirs compares a diagnostic's
  whole text (§2.6). The browser job's `dev.mjs` names no code.

**The network:** none. The binary's examples run against the test's
local index and home (§3.5.4); the prototype is offline. No draft pull
request (R20): Windows and macOS first run on this pull request.

## 5. Testing

Test first: each test seen to fail before its code; where it cannot,
a mutant shows its red. No test touches the network.

**New tests and their reds:**
1. **`classify`'s cases and `an_example_reads_its_expectation_file_and_words`:**
   red before `Block::Example` (the cases are `Test { unknown }` today).
2. **`an_error_example_block_is_neither_run_nor_warned`:** red before
   `classify` (the block runs and warns today, §2.5).
3. **The link's three units, and the help test's `see`:** red before
   `notes` adds it; `a_diagnostic_with_no_code_has_no_link` green before
   and after, red under mutant 8 below.
4. **`doc_test.rs`, `type_error.txt`, `run_tests.rs`:** red after
   `notes` adds the link and before the expectations follow, which the
   one commit does together (§7); seen in the prototype.
5. **`both_constructors_link_the_code_s_page` and `codes`':** red before
   the helper.
6. **The inventory:** red with `NOT_YET` empty, naming the 75; green
   with the 75 listed and no page; each pages' commit green with its
   codes off the list.
7. **The shape and the examples:** green on no page (vacuous); each
   pages' commit green; their reds are the mutants.

**Mutants,** once in the prototype, in the style of 6.7a's (a script
that applies each, runs the named check, and restores the tree),
recorded in ADR 0071, each caught by the check named:
1. **A page removed** (`docs/errors/E0010.md`): the inventory's rule 1;
   the index's row then names no page (the shape test).
2. **A code emitted with no page:** `Diagnostic::error("E0108", "x")`
   in a non-test function of `nova-typeck`: rule 1, naming its line.
3. **A page's code changed:** `E0012.md` renamed `E0112.md`: rule 1 for
   E0012 and rule 2 for E0112; its title line left `# E0012: …`: the
   shape test.
4. **An example giving another code:** E0012's failing block replaced
   by E0010's: the examples test, "E0012.md: the example gave E0010".
5. **A fix that still fails:** E0010's `fixed` block given
   `let s: String = 1`: the examples test.
6. **A fix that warns:** E0103's fixed block keeping `1 + 2` as a
   statement: the examples test (R10).
7. **The link dropped:** `notes` without its last `chain`: the units,
   `doc_test.rs`, the three `type_error.txt` comparisons, `run_tests.rs`
   and the examples' link check.
8. **The link on an empty code:** `code_url` returning `Some` for `""`:
   `a_diagnostic_with_no_code_has_no_link`.
9. **The link moved before a `help:`:** the two `chain`s swapped: the
   help test and the shapes' exact text.
10. **The address changed** (`http://`, or `/nova/error/`): the unit's
    written-out address, and the exact texts.
11. **`codeDescription` dropped from one constructor:** from
    `lsp_diagnostic`: `both_constructors_link_the_code_s_page` and
    `lsp_fixes.rs`; from `diagnostics_for`: the unit and `lsp.rs`'s
    `codes`.
12. **`classify` losing the kind** (`error=` read as an unknown word):
    the classify units, `an_error_example_block_is_neither_run_nor_warned`,
    and the shape test (a plain `nova` block on every page).
13. **E0010's page marked retired:** rule 2.
14. **A page missing from the index, or out of order:** the shape test.
15. **A warning's page saying `**Error.**`** (E0021): the examples
    test's severity rule.
16. **E0084's failing block without `test`:** it compiles clean in
    plain mode; the examples test.
17. **A `file=../x.nova`, a hidden line, a plain `nova` block on a
    page:** the shape test.
18. **A code left on `NOT_YET` after its page:** the stale-list check.
19. **E0091's page given an example, or another code put on
    `NO_EXAMPLE`:** the examples test's exception rules.
20. **A bare `https://` in `code_url`'s doc:** the `cargo doc` step,
    red under `RUSTDOCFLAGS=-D warnings`.
21. **A binary route without `NOVA_INDEX`:** not caught by a check (the
    run would reach the default index); the prototype runs this one
    with the network cut, and it is named in ADR 0071 as uncaught, held
    by the review (§9 risk 9).

A page whose prose is wrong is the review's alone: the tests hold its
examples, not its words.

**The review** (R18): the plan's one fresh review reads every page
against the code that emits its code (its sites by `git grep`, its
messages, its notes and fixes): that the title names the family of its
messages; that the explanation is true and covers the code's cases for
an umbrella code; that the example is the smallest the reviewer can
see and the fix the change a user would make; that the status line is
right; and that nothing promises what `docs/stability.md` does not. It
also reads the Rust against §3. Its findings are fixed in one pass.

## 6. The prototype

A local branch from the spec's commit, never pushed, offline, before
the plan, as 6.7a's was. It finds out, in this order:
1. **Every page's examples,** all 76 pages written by §3.1 and run by
   §3.5.4: each failing example's codes, severities and exit status;
   each fix's clean compile; recorded per page. Where an example from
   the research (its verified inputs: 72 codes by `nova check`, `nova
   test`, `--target wasm`, `nova run` or `nova package`) gives a second
   code, it is narrowed until it gives its code alone (R10), or the
   page and the figure go to the user. The prototype also checks each in-process
   example once by the binary, and records any code the two routes
   disagree on. Unverified until then:
   - **M0005** by the in-process project route, offline (the research
     saw it only in `nova-pm`'s tests, `crates/nova-pm/tests/graph.rs:118-123`);
   - **M0015** from one requirement no version meets, `geom = "2"`
     (`nova add json@9` gives M0015, `crates/nova-cli/tests/registry.rs:375`);
   - **M0016** by the in-process route (the graph reads `nova.lock`,
     `crates/nova-pm/src/graph.rs:726-756`);
   - **E0084 and E0085** in process with `tests: true` on a loose
     `src/main.nova`;
   - **M0017's fix,** `nova package` of a library depending on `geom =
     "1.0"` against the local index;
   - every fix (the research verified none);
   - the manifest-only M examples, with or without a `src/main.nova`
     (M0013's own code may join an example that has none).
2. **The examples test's time:** cold and warm, serial and threaded,
   three runs, median; and the whole `errors` binary.
3. **The rendered link, exactly,** by `render_to_string` in each shape of
   §3.3 (labels, a two-digit line, notes and fixes, no label, an empty
   code), and `emit_all`'s by the binary, colour off; and the
   language server's JSON for one diagnostic.
4. **Green on Linux:** `cargo build`, `cargo test --workspace` (its
   counts before and after: ten tests and one binary more), both Clippy
   commands, `cargo fmt --check`, `cargo doc` under `-D warnings`, `nova
   fmt --check` over `std`, `examples` and `selfhost`, the differential
   (`--test selfhost`); the playground for wasm32 and `node.mjs`, where
   Node is installed.
5. **MSRV:** `cargo +1.78 check --locked --workspace` under
   `RUSTFLAGS=-D warnings`, where the machine has 1.78.
6. **The mutants of §5,** each seen red, the tree clean after each.
7. **The lines per part** (`git diff --numstat`): the link and its
   units; the block kind; the language server; the inventory; the
   shape and examples tests; the pages by group; the records.
8. **No network:** the examples test run once with the network cut, as
   6.6's tests are, green.
9. **What it cannot run:** Windows and macOS (this pull request's Test
   and Clippy legs; E0902's lookup there, which `run_tests.rs:524-537`
   already runs on three systems); how VS Code shows `codeDescription`
   (protocol, not run; the language server's tests hold the JSON).

## 7. The cut

One pull request, "Phase 6.7b: the error index, and the link in each
diagnostic", in tasks, test first, each a commit that leaves the
workspace's tests, the differential, `nova fmt --check`, Clippy, rustdoc
and the snapshots passing, merged by rebase on the user's word (R17):
1. `docs: the Phase 6.7b spec is approved`;
2. `Plan Phase 6.7b: the error index and the link, and the spec's dated
   amendment`;
3. `feat: the error index's example blocks in nova-doc` (§3.2, §3.5.5:
   `Block::Example`, `classify`, `is_nova`, the units, the doc-test
   integration test);
4. `feat: each diagnostic ends with its code's page` (§3.3, §3.5.6,
   §3.5.7: `ERROR_INDEX`, `code_url`, `notes`, the units, `run_tests.rs`'s
   assertion, `doc_test.rs` and `type_error.txt`);
5. `feat: the language server's codeDescription` (§3.4, §3.5.8);
6. `test: the error index's inventory, pages and examples` (§3.5.2 to
   §3.5.4: the scan and its unit, `NOT_YET` with the 75, `errors.rs`
   with `NO_EXAMPLE`, the local index, and `docs/errors/README.md` with
   its introduction and an empty table);
7. `docs: the error index, E0001 to E0022` (13 pages: E0001, E0002,
   E0004, E0010 to E0016, E0020 to E0022);
8. `docs: the error index, E0060 to E0089` (21: E0060, E0070 to E0087,
   E0088 retired, E0089);
9. `docs: the error index, E0090 to E0107` (18, E0091 without an
   example);
10. `docs: the error index, E0403 to P0002` (7: E0403, E0601, E0900,
    E0902, L0001, P0001, P0002);
11. `docs: the error index, M0001 to M0017` (17), `NOT_YET` removed;
12. `docs: ADR 0071, the plan's 6.7 in four, stability, CONTRIBUTING, the
    catalog and the notes for 6.7b` (§8), before the review, so that the
    review reads the records too;
13. `6.7b: the review's fixes`.

Each of tasks 7 to 11 adds its pages and their rows in `README.md`, and
takes its codes off `NOT_YET`; the shape and examples tests then hold
them. 13 + 21 + 18 + 7 + 17 = 76.

**Size** (estimate; §6 item 7 measures): the Rust 700 to 1,000 lines:
the link and its units 80 to 120, the block kind and its units 80 to
120, the doc-test integration test 25 to 40, the language server and its
tests 50 to 80, the inventory and its unit 120 to 200, `errors.rs` 300
to 450, the changed expectations about 10; the pages 1,900 to 3,000
lines of Markdown (76 at 25 to 40) and `README.md` about 100; ADR 0071
250 to 400; the notes, `stability.md`, `CONTRIBUTING.md`, the catalog
and the CHANGELOG 60 to 100. Within the plan's 1,000 to 2,000 lines of
code for its 6.7a with about 75 entries (`:825-826`), the Markdown
apart.

## 8. Records

- **ADR 0071, `docs/adr/0071-the-error-index-and-its-link.md`** (R1):
  Status, with L2 to L4 and M1 to M7, E0091, Fix and URL promise quoted,
  and the spec's approval; Context (the plan's 6.7, gate item 3,
  decision 6, ADR 0070 §1, `docs/stability.md:80-89`, the master
  spec's §5.3); Decision, in numbered sections tagged with the labels:
  6.7 in four pull requests (M1); the pages, their layout and the index
  page (L2, M5, M6); the block kind and its grammar (M4); the routes and
  the local index (M7, R9, R21); the fix examples (Fix); E0091 (its
  decision); the link, its address, its place and its absence for an
  empty code (L4, M2, R2, R3); the playground (M3); the language server
  (R5); N and `CONTRIBUTING.md` (R15); the address not promised, and the
  intent never to move `errors/<CODE>.html` once 6.8 deploys it (URL
  promise); §3.7's departures; the figures (the prototype's counts and
  times); the mutants; the rule. Consequences: every binary from this
  pull request prints an address that answers nothing until 6.8 deploys
  the site; a new code needs its page; 6.7b2, 6.7c and 6.8 follow, on
  the user's word. References.
- **`CHANGELOG.md`'s `[Unreleased]`,** after 6.7a's lines (R16), under
  **Added:** "**The error index,** `docs/errors/`: a page for each code
  a diagnostic carries, with its explanation, an example that gives it
  and the fix, held by tests; 6.8 publishes it on the project site (6.7b,
  ADR 0071)." and "**Each diagnostic ends with a link to its code's
  page,** `see https://sakeerin.github.io/nova/errors/E0010.html`, and
  the language server sends it as `codeDescription`; the link answers
  once the site is published (6.7b, ADR 0071)."
- **The plan, `docs/stability.md`, `CONTRIBUTING.md`, the catalog, the
  master spec, ADRs 0064 and 0065:** §3.6.
- **Not 6.7b's:** ADR 0047's note, ADR 0064's `:427-428`, the two
  READMEs' "Web" lines (6.7b2's).

Each note and the ADR take the day of the commit that writes them, by
the plan's `redate.sh`; the user's decisions keep theirs.

## 9. Risks

1. **Links that answer nothing:** every binary built from this pull
   request until 6.8's deploy prints an address with no page behind it,
   and if Pages is never turned on (6.8's user part, `:880`), none ever
   answers (M6). The CHANGELOG says so; a user meanwhile has
   `docs/errors/` in the repository.
2. **An address printed for ever:** a release's binaries print the
   address as long as they are used, so moving the site (a custom
   domain, which P4 allows later, `:97-98`; a repository rename, whose
   effect on Pages' old addresses is unverified here) breaks their
   links. Not promised (URL promise); ADR 0071 records the intent not
   to move `errors/<CODE>.html`.
3. **Pages that say what the code does not:** the tests hold each
   example and fix, not the explanation or the title; the review reads
   every page (R18); a page rots later as a doc comment does.
4. **Umbrella codes:** one example cannot show every message of E0010
   (31 distinct), E0014 (9), E0016 (7), E0900 (8), L0001 (6 lexer
   errors) or P0001; the explanation lists the cases, the example shows
   one.
5. **The examples' cost** on Windows and macOS: unmeasured; threads
   bound it; the Test job's logs give it, and a slow leg goes to the
   user with the figure.
6. **The scan's heuristic:** a code built at run time would escape; a
   comparison naming a code no site emits would demand a page (§3.5.2).
7. **In process and the binary differ:** `analyze` runs what `nova
   check` runs (`analyze.rs:4-11`) but not by the same entry point; the
   prototype compares both once (§6 item 1). A code only `nova check`
   gives would show as a failing page.
8. **E0902 is the host's:** it needs a symbol no loaded library has;
   `run_tests.rs:524-537` already relies on it on three systems.
9. **The network:** a binary route without the test's `NOVA_INDEX`
   would sync with the default index (the research saw `nova check` do
   it). Every run sets it; the prototype runs the test with the network
   cut; mutant 21 is uncaught by a check.
10. **`nova-doc`'s `Block` changes shape:** a match outside the
    workspace on its variants breaks; the crates' API is not promised.
    6.7b2 may add a WASM kind beside it; 6.7b lands first.
11. **The playground's text** is held on Linux alone (the Playground
    job); `the_same_as_nova_driver.rs` holds it in the Test job on three
    systems.
12. **The review's size:** 76 pages, about 2,000 to 3,000 lines of
    prose, read against the code; split among readers by the five
    groups if its size needs it (R18).
13. **rustdoc's `bare_urls`** on the new docs: the addresses in
    backticks (§3.3); mutant 20.

## 10. Not in 6.7b

- **`std/dom`** (M1): its examples built for WASM, its page on std's
  site, its outline snapshot, `nova_std::ALL`, the READMEs and ADRs
  0047's and 0064's notes: **6.7b2's**, after 6.7b.
- **The HTML pages and their deploy** (M6): 6.8 renders `docs/errors/`
  and deploys the site.
- **The references** (the language, the CLI, `nova.toml`): 6.7c's.
- **`nova explain`** (L3: not in 1.0).
- **Examples through N** (M7): no differential case is added.
- **Pages for E0003, E0030, E0031, E0040, E0050** (M5); E0207 and
  E0428, Rust's codes in old plans.
- **A diagnostic's message changed to the page's title,** or any
  diagnostic's words, notes, labels or fixes: unchanged.
- **The rendered diagnostic copied into a page** (R6).
- **A clickable link in the playground or `nova dev`'s overlay:** both
  show text.
- **A `NOVA_` override of the address** (R2), and the address in N.
- **A client-capability check** for `codeDescription` (R5).
- **The renderer's two bodies merged** (R4).

## 11. Decisions

The user's, quoted as given: each option's name in Thai ends "(แนะนำ)",
"recommended"; the words after it say what was chosen.

**From 6.7's brainstorm of 2026-12-19,** recorded in ADR 0070 as
6.7b's:
- **L2** "หน้าละ code (แนะนำ)" ("a page per code"): the link is
  `https://sakeerin.github.io/nova/errors/E0001.html`, its source
  `docs/errors/E0001.md` (§3.1, §3.3).
- **L3** "ไม่ใส่ใน 1.0 (แนะนำ)" ("not in 1.0"): no `nova explain` in 1.0
  (§10).
- **L4** "Renderer เติมเองจาก code (แนะนำ)" ("the renderer adds it from
  the code"): the renderer adds the link from the diagnostic's code, not
  a note at each site (§3.3).

**From 6.7b's brainstorm of 2026-12-20:**
- **M1** "แยก std/dom เป็น 6.7b2 (แนะนำ)" ("split `std/dom` off as
  6.7b2"): 6.7b is the error index, the renderer's link and the language
  server's `codeDescription`; `std/dom` (its WASM-built examples, std's
  site, its snapshot, the READMEs, ADR 0047's and 0064's notes) moves to
  a fourth pull request, 6.7b2, after 6.7b; 6.7c stays the references.
  The plan's 6.7 entry is amended and ADR 0071 says so; gate item 3's
  `std/dom` part moves to 6.7b2 (§3.6, §3.7 item 1).
- **M2** "บรรทัดสุดท้าย 'see <url>' (แนะนำ)" ("the last line, `see
  <url>`"): the link is the last note, after every note and every fix's
  `help:` line, worded `see <url>`; a diagnostic whose code is empty
  gets no link (§3.3).
- **M3** "แสดงลิงก์ด้วย (แนะนำ)" ("show the link too"): the playground
  prints the link, through the same renderer; `type_error.txt` is
  updated once, and its three comparisons agree (§3.5.7).
- **M4** "block ชนิดใหม่ใน nova-doc (แนะนำ)" ("a new kind of block in
  nova-doc"): a new code-block kind for an example that must fail with a
  given code, such as `nova,error=E0010`; `classify` knows it; `nova test
  --doc` neither runs it as a plain test nor warns about it; a nova-cli
  test compiles each such block and requires the code; a multi-file
  example is several blocks, each naming its file (§3.2, §3.5.4).
- **M5** "75 code ที่ใช้อยู่ + E0088 retired (แนะนำ)" ("the 75 codes in
  use, and E0088 retired"): a page per emitted code and E0088's, marked
  retired; no page for the five catalog-only codes; the catalog gains a
  dated amendment pointing at the index and saying those five were
  never emitted (§3.1, §3.6).
- **M6** "6.8 (แนะนำ)": 6.7b writes the Markdown sources
  `docs/errors/*.md` and their tests; 6.8's site builder renders them to
  `errors/<CODE>.html`; until 6.8 deploys, the printed links point at a
  page that does not exist yet (§3.1, §9 risk 1).
- **M7** "S0 อย่างเดียว (แนะนำ)" ("S0 alone"): the examples are
  compiled by S0 alone, in the Test job; none becomes a differential
  case (§3.5.4).
- **E0091** "หน้าไม่มีตัวอย่างที่ test (แนะนำ)" ("a page with no tested
  example"): E0091's page explains when it arises and has no tested
  example, since no source gives it today
  (`crates/nova-mir/tests/lower_tests.rs:1976-1994`); the test lists it
  as the one exception, with the reason (§3.1, §3.5.4).
- **Fix** "test ว่า compile ผ่าน (แนะนำ)" ("test that it compiles"):
  each page's fixed example is a block the test compiles, requiring no
  error and not the page's code (§3.5.4; R10 asks for no diagnostic at
  all).
- **URL promise** "ไม่ promise แต่บันทึกเจตนา (แนะนำ)" ("not promised,
  but the intent recorded"): `docs/stability.md` gains that the index
  has a page per code, retired ones kept and marked, and that the link
  in a diagnostic is words for people, outside the promise; ADR 0071
  records the intent never to move `errors/<CODE>.html` (§3.6).

**Made in this spec, each a recommendation for the user to approve or
change,** with its alternatives and their costs:

- **R1. Names:** this spec,
  `docs/superpowers/specs/2026-12-20-phase-6-7b-the-error-index-design.md`;
  the plan, `docs/superpowers/plans/2026-12-20-phase-6-7b-the-error-index.md`;
  ADR 0071, `the-error-index-and-its-link`; the branch
  `claude/loving-archimedes-frtf5q-67b`; the labels M and R.
  *Alternatives:* any; no cost.
- **R2. One `pub const ERROR_INDEX` and one `pub fn code_url`** in
  `nova-diagnostics`' root, their docs holding the address in
  backticks; no `NOVA_` override. *Alternatives:* a method
  `Diagnostic::url` (the same, on the type; an empty code still needs
  `Option`); the constant in `nova-lsp` and the renderer separately (two
  copies of the address); an override (an unpromised variable, an
  address the docs do not give, no test needing it).
- **R3. An empty code gets neither the link nor `codeDescription`.**
  *Alternatives:* a link to the index page, `errors/` (a page that
  exists, but says nothing about this diagnostic); a check of the
  code's form as well (nothing emits another form; the inventory holds
  the literals).
- **R4. The link through the shared `notes`; the two renderer bodies
  left duplicated.** *Alternative:* merge them into one private function
  that both call (about 40 lines fewer and one place to change later; a
  refactor 6.7b does not need, of `emit_all`, whose colour path no test
  reads; it could be its own commit).
- **R5. `codeDescription` from one helper in both constructors,** by
  `crate::uri::parse`, no capability check, no `unwrap()`.
  *Alternatives:* in the published list alone (a quick fix's copy
  differs from the published diagnostic); a check of
  `codeDescriptionSupport` (state the server does not keep, for a field
  clients ignore when they do not know it).
- **R6. The page's layout** of §3.1: `# <CODE>: <Title>`, the status
  line, the explanation, `## Example`, `## Fix`; English; no rendered
  diagnostic; relative `.md` links; the index as `docs/errors/README.md`,
  sorted by code. *Alternatives:* `index.md` (6.8 maps either; GitHub
  shows only a README under the listing); a copy of the rendered
  diagnostic under the example, held by a test against the binary's
  stderr (the words would be pinned twice and change with every
  message's edit); headings per prefix in the index (more structure to
  hold; the sorted table groups them already).
- **R7. The block kind of §3.2:** `Block::Example(Example)` with `nova`,
  `error`, `file` and the other words; `toml` examples for manifests and
  locks; `ignore` still wins. *Alternatives:* §3.2's three (separate
  files; the raw info string kept on `CodeBlock`; a parsed route enum
  in the public type); a `nova` block for TOML text (it would be
  highlighted as Nova).
- **R8. One failing and one fixed example per page,** each one or more
  blocks; every Nova or TOML block on a page an example; no hidden
  lines in an example. *Alternatives:* several examples per page, by an
  `example=N` word (umbrella codes could show more cases; a grammar and
  a test to match); plain blocks allowed (untested Nova on the page).
- **R9. The routes of §3.5.4:** in process where `nova_driver` allows,
  the binary for `target=wasm`, `run`, `package` and `index`, every
  binary run under the test's `NOVA_INDEX` and `NOVA_HOME` (the main
  session's default). *Alternatives:* the binary for all (what users run, one
  route, the stderr read for the link on all 148; about 135 more
  processes, Windows' process start unmeasured); in process for all (no
  WASM, run or package route exists, `analyze.rs:46-62`).
- **R10. An example's diagnostics all carry the page's code, at the
  page's severity; a fix gives no diagnostic at all.** *Alternatives:*
  "contains the code" (an example may then show three codes, the
  reader unsure which is the page's); the Fix decision's minimum, no
  error and not the page's code (a fix may carry an unrelated warning
  the reader copies).
- **R11. The link held on every example's rendered text,** besides the
  units and one integration assertion. *Alternative:* the units and the
  exact texts alone (the real diagnostics' shapes, notes and fixes held
  by four samples).
- **R12. The inventory in `security.rs`,** on its readers, with
  `NOT_YET`; the shape and examples in a new `errors.rs`.
  *Alternatives:* all in `errors.rs` (the scan's readers copied, about
  150 lines, or moved to a shared module, churn in 6.6's file); all in
  `security.rs` (a file of 2,955 lines about inventories gains a
  compiler harness).
- **R13. Retired is the page's status line,** not a list in Rust.
  *Alternative:* a `RETIRED` list in the test (two places to say it).
- **R14. E0091's exception as `NO_EXAMPLE`** in `errors.rs`, with its
  reason, allowed only for a scanned code whose page has no example.
  *Alternative:* an `ignore` block on its page showing a made-up program
  (a program that does not give it, shown as if it did).
- **R15. `CONTRIBUTING.md`:** the renderer and its link among what
  exists once (N prints no note, `extracted_stderr` drops it); a new
  code needs its page in the same pull request (the main session's
  default).
  *Alternative:* ADR 0071 alone (a contributor reads `CONTRIBUTING.md`).
- **R16. The CHANGELOG under Added,** two bullets. *Alternative:* the
  link under Changed (every diagnostic's text changes; the link is new).
- **R17. The cut of §7,** test first, the pages in five groups by code.
  *Alternatives:* a commit per prefix (E's 56 in one); a commit per page
  (76).
- **R18. The review** reads every page against the code that emits its
  code, as 6.7a's L7 read every doc line (the main session's default),
  split by the five groups if its size needs it, one fix pass.
- **R19. The examples test collects every failure and runs on
  threads.** *Alternatives:* serial (15 to 25 s on Linux, more on
  Windows); a test per page (76 tests, each its own name in the report;
  a macro or a generated file to keep).
- **R20. No draft pull request,** as 6.7a's R12. *Alternative:* a draft
  for Windows and macOS first (one more CI round).
- **R21. The local index** made per run by `nova publish` of `geom`
  1.0.0, as `registry.rs` does. *Alternatives:* an index committed under
  `crates/nova-cli/tests/` (a tarball and a checksum to keep); M0014 and
  M0015 in process through `nova_pm::resolve` and an in-memory index
  (`crates/nova-pm/tests/resolve.rs:13-20`), not the page's manifest as
  `nova` reads it.
- **R22. The doc-test check as an integration test** in `doc_test.rs`.
  *Alternative:* a unit of `doc_tests_of` (no process, but not what
  `nova test` prints).

**The user's answer on this draft, 2026-12-20, verbatim:**
- **On the spec:** "อนุมัติครับ", with R1 to R22 as drafted.

## 12. Gate

6.7b is done when its pull request is merged by rebase on the user's
word, CI green on it and on `main`'s merged commit, and:
- **the plan's gate item 3, its parts that are 6.7b's**
  (`docs/phase-6-plan.md:56-57`): **every code a diagnostic can carry
  has an error-index entry,** the 75 emitted codes' pages in
  `docs/errors/`, and E0088's retired, held by
  `every_emitted_code_has_a_page_and_every_page_a_code`; **each
  rendered diagnostic its link,** held by the renderer's units, the
  exact texts, the examples' rendered text and `run_tests.rs`'s
  assertion; **the language server's `codeDescription`** (decision 6),
  held by `both_constructors_link_the_code_s_page` and `lsp.rs`'s
  `codes`;
- **what the decisions add:** every page's example gives its code and
  its fix compiles clean, through S0 (M7, Fix), E0091 the one exception
  (decision E0091), held by `every_example_gives_its_code_and_every_fix_none`;
  the pages' shape and the index page held by
  `every_page_has_its_title_status_and_sections`; the block kind known
  to `classify` and neither run nor warned about by `nova test --doc`
  (M4); the link last, `see <url>`, none for an empty code (M2); the
  playground's text with it (M3); every page read against its code by
  the fresh review (R18);
- **CI green on three systems:** Test, Clippy with rustdoc, Selfhost,
  Installed nova; Playground and Browser; MSRV 1.78; fmt and the
  package gate; the differential holds, and the bootstrap, S1 == S2 ==
  S3;
- **ADR 0071 and §3.6's notes are merged,** the plan's 6.7 amended into
  four pull requests (M1), `docs/stability.md` saying what the index is
  and that its address is not promised (URL promise).

Gate item 3's other parts are 6.7b2's (std's documentation tests with
`std/dom`) and 6.7c's (the references' doc tests); the book's is 6.8's,
as is gate item 4's error index on the site.

## Amendment (2026-12-21)

Dated, with the plan
`docs/superpowers/plans/2026-12-20-phase-6-7b-the-error-index.md`, after
the prototype's three parts of 2026-12-20, the main session's check of
each part and its rulings, of the same day, the plan's split, of the
same day, and the main session's fix of the VS Code extension's smoke
test and the split cut again with it, then once more for ADR 0071's
sentences on the two routes, of 2026-12-21 (items 17 and 19). Where this
section and the text above differ, this section holds; ADR 0071 records each point. It names `main`'s commits only, and
the plan's tasks where it names where a change lands. Line numbers are
this spec's own, as approved. The user made no decision after this spec's
approval; each item below is the prototype's finding, the split's, or the
main session's ruling.

### Where the spec is wrong, incomplete, or departed from

1. **M0016's failing example runs by the `index` route** (§3.5.4,
   :739-744, whose table puts M0016 among the in-process codes; §6,
   :1066-1067, "M0016 by the in-process route", unverified there). In
   process, M0016's example gives M0016 and M0005: the graph reads the lock
   lazily, for a registry dependency, and a lock it cannot read then
   leaves that dependency unfound. `nova check`'s sync reads the lock
   first and stops at M0016 alone. So its failing example carries
   `index`, and runs by the binary against the test's local index. With
   it, 134 examples run in process and 14 by the binary, where §3.5.4
   (:785-786) estimated 135 and 13. **M0005's failing example** stays in
   process, as §6 (:1062-1063) asked: by the binary, `nova check` fetches
   `geom` from the local index first and gives no diagnostic, so the page
   says the language server shows it. That is the one code the two routes
   disagreed on in the prototype's cross-check (§6, :1059-1061), an
   expected one.
2. **E0088's status line** (§3.1, :382-390, "Given during Phase 2, before
   any tagged release"). v0.1.0 (2026-07-23) predates Phase 2.3a, so
   "before any tagged release" is false: Phase 2.3a's plan (2026-08-07)
   calls E0088 free, a spec of 2026-08-09 calls it allocated, and the release
   v0.2.0-alpha.1 (2026-08-16) holds only the tests' comments that it was
   replaced; no tag's `crates/*/src` holds it (§2.1, :133-142, as read
   there). The page's
   status line reads "**Retired.** Given during Phase 2.3a, before the
   release v0.2.0-alpha.1, to an `async fn` the compiler could not yet
   lower; since Phase 2.3a every such function compiles, and no tagged
   release of `nova` gives E0088." Its reason to be kept (§3.1, :388-390)
   stands.
3. **`check_reports_type_errors_with_code` looks for ` see <url>`,** not
   `= see <url>` (§3.5.6, :824-827). That test sets no `NO_COLOR`, and
   `emit_all` renders with `ColorChoice::Auto`, so the note's `=` may carry
   colour codes where the terminal allows; the address after one space is
   the same either way. The exact `= see` at its gutter is held by the
   units, the exact texts and every example's rendered text (§3.5.4, R11).
4. **The shape test reads the fences' info strings itself** (§3.5.3,
   :692-713; §3.2, :496-501, whose second alternative was "a test that
   reads the raw info strings itself"). `Block` is R7's, unchanged:
   `classify` gives a plain `toml` block `Other`, as it gives `text`, so the
   shape test, to refuse a TOML block that is not an example (R8), reads
   each fence's info string from the page's text as well
   (`outside_fences`). It also refuses any heading line but the title and
   the two `##`, and it holds `NO_EXAMPLE`'s rules (item 6), which §3.5.4
   (:773-779) put under the examples test.
5. **The index page names `docs/stability.md` in backticks,** not as a
   link (§3.1, :392-411; :358-360 allows "the repository's records by an
   absolute URL"). The shape test allows relative links to pages in
   `docs/errors/` alone, absolute URLs aside; a relative link out of the
   directory would break once 6.8 renders the pages under `errors/`.
6. **`NO_EXAMPLE` holds only codes with a page** (§3.5.4, :773-779, "the
   list may hold only scanned codes whose pages have none"). The
   prototype's first form skipped a code with no page, leaving it to the
   inventory; a probe beyond §5's list, E0999 (no page, not emitted) put
   on `NO_EXAMPLE`, passed. Fixed within §3.5.4's words: a code on the list
   with no page is the shape test's problem; one with a page that is not
   retired names a scanned code by the inventory's rule 2, so the list
   holds scanned codes alone. The probe is caught since, and is the plan's
   mutant 19c.
7. **Task 4's form of the test: `LINKED_TO_COME`, and `NO_EXAMPLE` empty**
   (§3.5.3, :709, "every relative link in a page names an existing page";
   §7, :1116-1119, item 6, `errors.rs` "with `NO_EXAMPLE`"). Four pages
   link to a page a later commit adds: E0001 (item 7) to E0092 (item 9),
   E0075 (item 8) to E0090 (item 9), E0080 (item 8) to E0900 (item 10),
   and E0093 (item 9) to M0003 (item 11). So item 6's `errors.rs` holds
   `LINKED_TO_COME`, those four, sorted: a relative link to one of them is
   allowed while it has no page, and one with a page is a problem; items
   9 and 10 shorten it, and item 11 removes it with its readers.
   `NO_EXAMPLE` is empty at item 6, since its rule (item 6 above) refuses
   a code with no page, and E0091 joins it with its page in item 9. The
   pages are the same at every commit; the tests' final form is reached in
   item 11. The plan's Task 4 to Task 9.
8. **The first reds of the new API are compile errors** (§5, :965-985).
   §5 item 3 (:973-975) has the link's units red "before `notes` adds
   it": `a_code_s_url_is_its_page_on_the_site` tests `code_url`, not
   `notes`, so its red is the missing function (E0425), and it passes as
   soon as `code_url` exists; mutants 10a and 10b are its runtime reds.
   Likewise items 1 and 5 (:969-970, :979-980): the units name
   `Block::Example`, `Example` and `convert::code_description` before they
   exist, so each tests block's first red is the build's (E0422 and E0599;
   E0425), then the runtime reds where a test can show one. Hence §7's
   items 3 to 5 each land as one commit after both their tests and their
   code, so that every commit builds. The plan applies item 4's code in
   three steps, `code_url`, then `notes`' link, then the two exact texts,
   so that the renderer's units and the two exact texts each show red.
9. **`NOT_YET` leaves with item 11** (§7, :1128), as the spec says, and
   with it `LINKED_TO_COME` and its two readers (item 7 above); the
   prototype removed `NOT_YET` in a commit of its own, which the split
   folds into item 11.
10. **The mutants, as run** (§5, :987-1035). Each of §5's twenty was run
    once in the prototype's part 3, by a script that applies it, runs the
    named check and restores the tree, clean after each: 26 forms (10, 11,
    14, 17 and 19 in parts), every one caught as named, 0.2 to 27.8 s
    each. Adapted to the pages as written: **4,** E0012's failing block
    given E0010's program, `let s: String = 1`, its info string kept, so
    the examples test names the code it gave; **6,** E0103's fix keeping
    the page's own `n * 2` as a statement (the page has no `1 + 2`);
    **18,** the stale list shown on the plan's form of the inventory,
    `NOT_YET` holding E0010 alone (the prototype read it from its own
    commit, the plan from its Task 8 commit: the same bytes); **19,** in
    three: 19a, E0091's page given an example block, caught by the shape
    test's exception rules (item 4), the examples test, which skips the
    page, green; 19b, E0010 on `NO_EXAMPLE`; and 19c, item 6's probe.
    **Mutant 21** (:1032-1035) ran once inside a network cut,
    `unshare -rn`, a user and network namespace whose only interface is an
    unconfigured loopback (ADR 0069's `NOVA_TEST_LOOPBACK_ONLY` is the
    runtime's, for compiled programs, not a namespace), proven by
    `/proc/net/dev` listing `lo` alone and a connect to 192.0.2.1:443
    failing at once (`ENETUNREACH`): there the committed `errors` binary
    passed (§6 item 8, :1093-1094), and mutant 21's failed on the seven
    examples of the `index` and `package` routes that need a package from
    the index, each "cannot reach the index at" the default address. It
    was never run with the network up; no check catches it, as §5 and §9
    risk 9 (:1215-1218) say, and the review holds it. The plan's run of it
    proves the cut also by a connect to 127.0.0.1:443, the loopback, where
    a session's HTTPS proxy listens on the host, and stops before mutant 21
    at any part of the proof that fails (its replay's finding); and it
    fails unless, inside the cut, the committed binary passes and mutant
    21's fails, each of its failing examples an `index` or `package` one
    (the plan's fact-check's finding).
11. **The sizes** (§7, :1138-1147; §3.5.2, :690; §3.5.3, :713; §3.5.4,
    :791). From `7931762d`, `docs/superpowers` aside: the Rust and the
    test texts 1,290 lines added and 19 removed, over §7's 700 to 1,000:
    the link and its units 131 and 2 (80 to 120), the block kind and its
    units 137 and 5 (80 to 120), the doc-test integration test 25 (25 to
    40), the language server and its tests 78 and 1 (50 to 80) and the VS
    Code extension's smoke test 9 and 1 (item 19), the inventory and its unit 180 and 10 (120 to 200), `errors.rs` 730 lines
    (§3.5.3's and §3.5.4's 400 to 600: the collected failures' messages,
    the fences' reader of item 4, the link's check and the binary route);
    the pages 4,113 lines, 54 a page on average (76 at 25 to 40, 1,900 to
    3,000: the multi-file and manifest examples, M0001 to M0017 1,132 of
    them), `README.md` 100; ADR 0071 477 lines (250 to 400); the notes,
    `docs/stability.md`, `CONTRIBUTING.md`, the catalog and the CHANGELOG
    96 lines added and 2 removed (60 to 100), ADR 0062's note (item 14)
    among them. In all 101 files, 6,076 lines added and 21 removed. The
    review reads about 4,200 lines of pages (item 16).
12. **The examples test's cost and counts** (§3.5.4, :785-789, an
    estimate; §6 item 2, :1075-1076). 231 blocks make 148 examples on 74
    pages (all but E0088 and E0091): 134 in process, 4 of them under
    `test`, and 14 by the binary, 3 `target=wasm`, 2 `run`, 7 `index` and 2
    `package`; one `nova publish` makes the local index. On this machine,
    four CPUs, debug builds, three runs each: threaded 3.24 to 3.26 s,
    median 3.25 s; on one CPU 12.16 to 12.24 s, median 12.21 s (§3.5.4's
    "15 to 25 s serial and about 5 s on four threads"); the whole `errors`
    binary 3.29 s; warm or cold the same, since each run makes its
    directories afresh. Windows' and macOS' times stay this pull request's
    CI's.
13. **The suite, and the spec's own citation** (§4, :927-936; the header,
    :24-25). The workspace's tests go from 3,012 passed, 1 failed and 9
    ignored in 119 result lines at `7931762d` to 3,022, 1 and 9 in 120:
    ten tests and one binary (`errors`) more, §4's count, the one failure
    an IPv6 test this machine cannot run; `selfhost.rs` 73 passed, 3
    ignored. The header's input `docs/phase-6-plan.md` `:806-864` should
    read `:808-864`: line 806 is 6.6's entry's last, and 6.7's heading is
    line 808, as ADR 0071 cites it.
14. **ADR 0062's note** (§3.6, :854-891, and §8, which do not list it).
    ADR 0062's dated note for 6.7a says 6.7b holds `std/dom`, which M1
    moved to 6.7b2; a dated note under it says so, a record of §7's item
    12 like §3.6's.
15. **The scan reads plain and raw literals, not byte strings** (§3.5.2,
    :653-660 and :685-688). `codes_in` keeps a literal whose prefix is
    empty or `r`; a byte string, `b"E0013"`, is not a code site, and the
    unit holds that it is not read, with §3.5.2's cases. A `#![cfg(test)]`
    file and a `#[cfg(test)] mod x;` file are test code, as the `unsafe`
    scan finds them.
16. **The review's readers** (R18, :1407-1409, "split by the five groups
    if its size needs it"; §5, :1040-1047). The pages are about 4,200
    lines, so the plan's review is three fresh readers in parallel: the
    Rust and the records; pages E0001 to E0089 (§7's items 7 and 8); pages
    E0090 to P0002 and M0001 to M0017 (items 9 to 11); then one fix pass,
    the main session's ruling. Each page is still read against the code
    that emits its code.
17. **What the prototype confirmed** (§2.3, §3.3, §6 items 3 to 5, all
    "unverified here" or projected): the four shapes of §3.3 (:555-584), by
    `render_to_string`, exactly as projected, and `emit_all`'s by the
    binary with colour off; the language server's JSON, `"codeDescription":
    {"href": "https://sakeerin.github.io/nova/errors/E0002.html"}`; the
    workspace green on Linux, both Clippy commands, `cargo fmt`, `cargo
    doc` under `-D warnings`, `nova fmt --check` and the differential; the
    playground built for wasm32 and `node.mjs` on the new
    `type_error.txt`, and, beyond §6, `tests/browser/playground.mjs` with
    the machine's own Playwright, nothing installed; Rust 1.78's check
    under `-D warnings`. Every in-process example of the prototype's first
    14 pages was also run once by the binary, the same codes but M0005's
    (item 1); the other 62 pages were each written and checked by the
    built binary, and then passed the test. So the two routes agree on
    every in-process example but M0005's failing one; M0016's runs by the
    binary, as in process it gives M0005 too (item 1); and the 14 examples
    the binary runs never ran in process, so the routes were not compared
    on them (ADR 0071 §13). The cut's figures and the mutants are items 10
    and 12.
18. **One network request in the research** (the header, :32-36, "with
    probes of the already built debug `nova` on scratch files"). One probe
    ran `nova check` in a scratch project with a registry dependency
    without `NOVA_INDEX`, and it synced with the default index on GitHub:
    one HTTPS request, its "not found" read as M0014. Later probes used a
    local index, as §3.5.4's binary environment does; the prototype, the
    split and the plan reach no network (§4, :959-961), the main
    session's two reads from npm aside (item 19).
19. **The VS Code extension's smoke test** (§2.4, :218-223, and §3.5.8,
    :840-853, which name the language server's tests that read
    `publishDiagnostics` and not the extension's; §4, :955-957, "VS Code
    extension: as before; no test of theirs compares a diagnostic's whole
    text"). `tools/vscode-nova/test/suite/smoke.test.ts:61` asked for
    `d.code === "E0010"` on the planted error's diagnostic. The
    extension's lock pins vscode-languageclient 10.1.2
    (`tools/vscode-nova/package-lock.json:3182-3184`), whose protocol
    converter (`lib/common/protocolConverter.js:113-118` of the published
    package, read on 2026-12-21 from its tarball,
    `vscode-languageclient-10.1.2.tgz`, which the main session fetched
    from registry.npmjs.org to read, never installing it in the
    repository) gives a diagnostic that carries a
    `codeDescription` its code as `{ value, target }`, the code shown as a
    link: with §3.4's field the old assertion fails, and the VS Code
    extension job with it. Fixed in the test, with the language server's
    other tests (the plan's Task 3, §7 item 5): it now asks that
    `d.code` be an object whose `value` is `"E0010"` and whose
    `target.toString()` is E0010's page, under a two-line comment; ADR
    0071 §9 names it among the tests that hold `codeDescription`. The
    expression was type-checked with the machine's preinstalled `tsc`
    6.0.2 against `@types/vscode` 1.91.0, the version the extension's
    lock pins, from its tarball, `@types/vscode-1.91.0.tgz`, which the
    main session fetched from registry.npmjs.org the same day, the same
    way: exit 0, and a deliberately broken copy exit 2. No package was
    added and no lock changed. The lock pins typescript 5.9.3
    (`tools/vscode-nova/package-lock.json:3118-3119`), so CI's `npm run
    compile` is the first check of the expression at that version. The
    test needs VS Code, so it runs on CI alone: its red and its green are
    the VS Code extension job's, and only the green can show, on this pull
    request's head. **A departure from §5** (:965-966, "each test seen to
    fail before its code; where it cannot, a mutant shows its red"): its
    red is reasoned from the client, never seen here, and no mutant shows
    it. The file rule's tests are
    §3.5.1's six and this one: 101 files in all (item 11). How VS Code
    draws the link stays unrun (§6 item 9, :1095-1098). And §4's "`ci.yml`
    alone" (:921-924) no longer holds: the file lies under
    `tools/vscode-nova/**`, a path of `release.yml`'s pull request list
    (`release.yml:26`), so the Release workflow runs on this pull request
    too, every job but the three a tag starts (the four builds, the VS Code
    extension's package, std's documentation site and the preparation),
    publishing nothing.
