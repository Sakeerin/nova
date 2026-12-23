# ADR 0070 — Rust's docs, and 6.7 in three pull requests

## Status

Accepted (2026-12-20). Branch `claude/loving-archimedes-frtf5q-67a`
(`docs/superpowers/specs/2026-12-19-phase-6-7a-missing-docs-design.md`,
which the user approved on 2026-12-19 with R1 to R15), written as 6.7a's
prototype was built, from `main` at `07027df9`: 6.6 merged at `e5901d9c`
(Sakeerin/nova#161, ADR 0069), then five Dependabot updates of
`tools/vscode-nova`, Sakeerin/nova#162 to #166, and their inventory line.
It carries out the plan's 6.7a as the user's L1 cuts it, "`missing_docs`
on every library crate, its gaps filled", the Rust part of the plan's
gate item 3 (`docs/phase-6-plan.md:55-56`), and records L1's split of 6.7
into three pull requests. There was no draft pull request, by the spec's
R12; the figures here are local, measured in the prototype on one Linux
machine on 2026-12-19, and name no CI run of this pull request (§12). It
names `main`'s commits only.

The user's decisions, all of 2026-12-19, quoted in the user's words, as
the spec's §11 quotes L1 to L8; where an option's name ends "(แนะนำ)",
"recommended", the words after it say what was chosen, a Thai name given
in English:
- **From 6.7's brainstorm, L1 to L8:** **L1** "แยกเป็น 6.7a และ 6.7b (แนะนำ)"
  ("split into 6.7a and 6.7b"): the plan's 6.7a, which held both the
  Rust docs and the error index, splits in two, so 6.7 is three pull
  requests (§1). **L2** "หน้าละ code (แนะนำ)" ("a page per code"): the
  error index's link names a page per code on the project site. **L3**
  "ไม่ใส่ใน 1.0 (แนะนำ)" ("not in 1.0"): no `nova explain` in 1.0. **L4**
  "Renderer เติมเองจาก code (แนะนำ)" ("the renderer adds it from the
  code"): the link is added by the renderer from the diagnostic's code,
  not as a note at each site. L2 to L4 are 6.7b's, recorded here. **L5**
  "ทุก lib crate, deny ที่ root (แนะนำ)" ("every lib crate, deny at the
  root"): `#![deny(missing_docs)]` at the root of all 22 library crates,
  the three unpublished ones included, held by a test; `nova-cli`
  untouched (§2, §3, §5). **L6** "บรรทัดเดียว บอกสิ่งที่เก็บ (แนะนำ)"
  ("one line, saying what it holds") (§4). **L7**
  "Review อ่านทุกบรรทัด + rustdoc ผ่าน (แนะนำ)" ("the review reads every
  line, and rustdoc passes") (§6, §7). **L8**
  "เขียน doc ไม่เปลี่ยน visibility (แนะนำ)" ("write the doc, do not change
  visibility") (§8).
- **On the spec's draft:** on R10,
  "แก้ใน commit แยก ถ้าเกิน ~100 จุดนำมาถาม (แนะนำ)"
  ("fixed in a commit of their own; past about 100, brought to the
  user"): today's rustdoc warnings (§6). On R7,
  "ตรวจทั้ง workspace รวม binary (แนะนำ)" ("check the whole workspace,
  the binaries included") (§6). And the spec, "อนุมัติ (แนะนำ)"
  ("approve"), with R1 to R15.
- **On the prototype's findings:** on the seven rustdoc warnings in
  `nova build`'s help text, "ใช้ allow เฉพาะ BuildCmd ไม่แก้ข้อความ help"
  ("an allow on `BuildCmd` alone; the help text unchanged") (§6). On two
  slips no check caught, an empty doc and `#[doc(hidden)]`,
  "เพิ่ม rule ให้ test จับทั้งสอง (แนะนำ)" ("add a rule so the test
  catches both") (§5).

The prototype was built in four parts on one Linux machine, on a local
branch from the spec's commit, never pushed, offline: part 1 the 22
attributes and the counts (the lint's, rustdoc's on `07027df9`, the
binaries', wasm32's); part 2 the docs, crate by crate, and rustdoc's
fixes; part 3 the test, the CI step and its rule, the suite, MSRV and
the mutants; part 4 the three slips part 3's mutants found, and these
records.

## Context

The plan's 6.7 (`docs/phase-6-plan.md:808-832`) had two pull requests:
6.7a, the measurable parts, Rust's `missing_docs`, `std/dom` in std's
documentation, the error index and the link in each diagnostic; 6.7b,
the references. Its gate is gate item 3 but for the book
(`docs/phase-6-plan.md:54-58`); its decision 6 held Rust's part "by
`missing_docs`, denied through clippy's `-D warnings`"
(`docs/phase-6-plan.md:333-334`), and ADR 0062's decision 6 named
"`missing_docs` on the Rust library crates"
(`docs/adr/0062-phase-6-scope.md:159-160`). Risk 5 allows a prose
sub-phase to split (`docs/phase-6-plan.md:1008-1011`). At `07027df9`
`CONTRIBUTING.md` said "All public items have rustdoc", which nothing
enforced: no manifest or attribute named `missing_docs`, the lint is
allow-by-default, and with it on rustc reported 755 undocumented public
items in 14 of the 22 libraries. No workflow ran `cargo doc`. The Rust
crates' API is not promised (`docs/stability.md:65-66`).

## Decision

### 1. 6.7 in three pull requests (L1, L2 to L4)

In order: **6.7a**, Rust's `missing_docs` and rustdoc in CI, this record;
**6.7b**, the error index (a page per code, L2), the link in each
rendered diagnostic, added by the renderer from the code (L4), and the
language server's, and `std/dom` in std's documentation tests and on its
site; **6.7c**, the language, CLI and `nova.toml` references, the plan's
6.7b. Gate item 3 splits with them: 6.7a holds "`missing_docs` denied on
every library crate"; 6.7b std's documentation tests with `std/dom`, and
every code's entry and link; 6.7c the references' doc tests; the book's
is 6.8's. No `nova explain` in 1.0 (L3). 6.7b and 6.7c each have a spec
of their own, on the user's word.

**Amended 2026-12-22 (branch `claude/loving-archimedes-frtf5q-67b`, ADR
0071):** the plan's 6.7 is four pull requests, by the user's M1: 6.7b is
the error index, the link in each rendered diagnostic and the language
server's, with every code's entry and link; `std/dom` in std's
documentation tests and on its site moves to 6.7b2, before 6.7c, the
references.

**Amended 2026-12-23 (branch `claude/loving-archimedes-frtf5q-67b2`, ADR 0072):** `std/dom` in
std's documentation is done, by 6.7b2: on std's site, from a WASM
analysis of std; its docs and its `//!` example held by std's
documentation tests; its examples built for WASM by a test.

### 2. The attribute and its place (L5)

`#![deny(missing_docs)]` at the root of the 22 library crates: the 21
`src/lib.rs` under `crates/` with a library and `std/lib.rs`, the
unpublished `nova-bundler`, `nova-test` and `nova-playground` among them.
It stands after the `unsafe_code` attribute (in `nova-runtime`, which has
none, after its crate doc), with the comment "Every public item has a doc
comment (ADR 0070).", 45 lines. `deny`, not `warn`: a plain `cargo build`
and the MSRV job's check fail on a gap, not CI's `-D warnings` alone, so
decision 6's "through clippy's `-D warnings`" is the root's `deny`, which
CI's `-D warnings` keeps as before. `forbid` would add nothing that the
test's rule 2 (§5) does not. No `[lints]` table: it would reach the
tests, benches and binaries. A root's attribute covers its library and
that library's `cfg(test)` build, so the Test job and Clippy's
`--all-targets` hold it on three systems, MSRV under 1.78, and the
Playground job on wasm32.

### 3. `nova-cli` and `nova-bench-http` (L5)

Untouched. Both are binaries with no library, so "every library crate"
does not name them, and the lint reaches no item in them: their modules
are private. Checked with `-W missing_docs`: 0 in each.

### 4. The doc style (L6)

Say what the item holds or does, in the code's terms, in one line where
one line does it; name a spec or ADR where the rule is not plain from
the code. A field: what it holds, its unit, order or who sets it if the
type does not say. A variant: what it stands for, a tuple variant's line
naming its payload. A method or function: what it returns or does, a
line more for errors or panics, at most three. No code block or indented
block, so the doc tests do not change (2 before and after). The 755 took
830 lines added, 767 of them `///`, the rest §8's layout, in 14 crates:
`nova-ast` 244, `nova-hir` 149, `nova-lexer` 101, `nova-mir` 97,
`nova-resolver` 65, `nova-diagnostics` 36, `nova-pm` 30, `nova-parser`
29, `nova-index` 27, `nova-playground` 14, `nova-runtime` 13,
`nova-driver` 9, `nova-typeck` 9, `nova-fmt` 7.

### 5. The test (L5)

`every_library_denies_missing_docs`, in
`crates/nova-cli/tests/security.rs`, on 6.6's reader of crate roots,
which now gives each root's kind, library or binary; the readers of a
root's lint and of a `cfg_attr` take the lint's name. **Rule 1:** each
library root's inner attributes naming `missing_docs` are exactly
`deny`. **Rule 2:** in a library's sources (its root's directory's `.rs`
files, test code aside as the `unsafe` scan finds it), nothing else
names the lint or slips past it:
- no `allow`, `warn`, `deny` or `forbid` naming it on an item or a
  module, inner or outer;
- no `cfg_attr` setting it, at any level: the spec's §3.5 says so, and
  the first reader took `allow` alone (U1, §11);
- no empty doc, which the lint takes as a doc: a run of `///` lines on
  their own, each holding only whitespace, or `#[doc = ""]`; a blank
  `///` line inside a longer doc is not one (U2, the user's word);
- no `#[doc(hidden)]`, inner or outer, which the lint does not read past
  (U3, the user's word);
- neither `doc(hidden)` nor an empty `doc = ""` under a `cfg_attr`, inner
  or outer, at any depth (the review's R3).

None of the last four is in the tree. A library added later is found
as the others are and must deny the lint. The binaries are not read.
The plan lands the test before the docs with a list, `NOT_YET`, of the
14 libraries still to document, each crate commit taking its crates off
and the last removing it; a library on the list must not deny the lint
yet, so the list cannot go stale. Its units:
`a_root_lint_is_read_from_its_inner_attributes`, with `missing_docs`
cases, and `rule_2_reads_the_lint_s_attributes_and_empty_or_hidden_docs`.

Rule 2 does not read, and the tree holds none of: an empty run of `//!`
lines; an empty doc written `#[doc = r""]` or `#[doc = "\n"]`, or built
by `concat!` or `include_str!`; `#[expect(missing_docs)]`, which only the
MSRV job's 1.78 refuses today. Nor does rule 9 read
`CARGO_ENCODED_RUSTDOCFLAGS` at the job's or the workflow's level, which
cargo prefers to the step's `RUSTDOCFLAGS`.

### 6. The rustdoc check (L7, R7, R10)

A step of the Clippy job, after its two Clippy runs, on ubuntu, windows
and macos (R6): `cargo doc --locked --workspace --no-deps` with
`RUSTDOCFLAGS: -D warnings` in its `env:`. It reads each system's `cfg`
regions as Clippy does and shares its cache; no new job, action or tool.
The whole workspace, the binaries' docs included (R7). Rustdoc 1.97.0's
warn-by-default lints, from `rustdoc -W help`: `bare_urls`,
`broken_intra_doc_links`, `invalid_codeblock_attributes`,
`invalid_html_tags`, `invalid_rust_codeblocks`,
`private_intra_doc_links`, `redundant_explicit_links`; none is
deny-by-default, and the allow-by-default ones stay off. Not under 1.78
(R8). **Held by** rule 9 of `the_workflows_are_pinned_read_only_and_wired`:
the `clippy` job runs the command once, with the variable in its step's
`env:`, after both Clippy runs.

**Today's warnings** (R10): on `07027df9`, 71 warnings on 69 doc lines,
under R10's line, so no question went to the user:
`private_intra_doc_links` 41, `broken_intra_doc_links` 22,
`invalid_html_tags` 8; `nova-runtime` 57 (its crate doc's links to the
private `gc`, and module docs written as `//!` whose links resolve in the
parent's scope), `nova-cli` 8, `nova-resolver` 2, and one each in
`nova-codegen-wasm`, `nova-driver`, `nova-index` and `nova-typeck`;
`nova-bench-http` none. 64 are fixed in a commit of their own, each a
doc-comment change in 61 lines of 14 files: a link to a private or
unresolved item keeps its backticks and loses its brackets, a
placeholder or an address goes in backticks, and `nova-cli`'s link names
the function that exists. The other 7, `invalid_html_tags` on
`<name>`, `<profile>` and `<path>`, are in `BuildCmd`'s flag docs in
`crates/nova-cli/src/cmd/run.rs`, which are `nova build --help`'s text,
held by `crates/nova-cli/tests/snapshots/stability__help_build.snap`: by
the user's word, `#[allow(rustdoc::invalid_html_tags)]` on `BuildCmd`
alone, with a two-line comment, and the help text unchanged. These
counts are Linux's: rustdoc there reads no doc of an item gated to Windows
or macOS (§12). The review's fixes made twelve of the dropped links in
`nova-runtime`'s module docs, which name public items, links again, each
by a `crate::` path, which resolves in either scope.

### 7. The review (L7)

The plan's one fresh review reads every new and changed doc line against
the code it documents, crate by crate (R15): that it says what the item
holds or does, is true of the code (type, unit, order, who sets it),
cites a spec or ADR where the rule is not plain, has no code block, and
§8's diff rule. Its findings are fixed in one pass. The lint and rustdoc
see that a doc exists and that its links resolve, not that it is true.

### 8. Visibility (L8)

No item's visibility changes, even where a `pub` item has no user
outside its crate. **Held by** the review's diff rule (R11): outside
`security.rs`, the pull request's `.rs` diff adds or changes comment
lines and the 22 attributes alone, and `BuildCmd`'s allow (§6).
**The layout ruling** (the main session's, part 2): the rule reads modulo
layout. Thirteen struct-like variants written on one line had their
fields laid one per line, rustfmt's form with a trailing comma, so each
field carries its doc (in `nova-ast` 1, `nova-parser` 4,
`nova-playground` 2, `nova-resolver` 6); rustfmt re-aligned the trailing
comments of `nova-ast`'s `BinOp` and `UnOp` (20 lines, whitespace alone).
`git diff -w` shows those layouts and nothing else; the token stream is
otherwise unchanged.

### 9. Departures

From the plan, and from the spec, each the user's or the main session's
ruling:
1. **Three pull requests, not two** (L1, §1): the plan's 6.7a splits into
   6.7a and 6.7b; its 6.7b becomes 6.7c; its gate splits with them.
2. **The lint denied at the root,** not "through clippy's `-D warnings`"
   (L5, §2).
3. **rustdoc in CI** (L7), a check the plan does not name, with the fixes
   to today's warnings in the libraries' and the binaries' docs (R7,
   R10, §6).
4. **The workflows' test gains rule 9** (R9), beyond 6.6's eight.
5. **The count:** rustc's 755 in place of the plan's heuristic of 113
   item-level declarations, fields and variants uncounted
   (`docs/phase-6-plan.md:200-202`).
6. **The unpublished libraries included** (L5): 22 libraries, not the 20
   crates a release publishes, which hold 19 of them and `nova-cli`.
7. **The layout ruling** (§8): thirteen variants' fields laid one per
   line, where the spec's diff rule allowed comment lines alone.
8. **`BuildCmd`'s allow** (§6): a line of code outside the attributes
   and the test, where the spec's §10 had none, so that `nova build
   --help` does not change.
9. **Three rules in the test beyond the spec's** (§5): a `cfg_attr` at
   any level (the spec's own words, which the first reader missed), no
   empty doc and no `#[doc(hidden)]` (the user's word), and either under
   a `cfg_attr` (the review's).
10. **The test's size:** 365 lines added and 44 removed in
    `security.rs`, rule 9 and the three rules included, against the
    spec's 80 to 120 and 30 to 40 (§10).

### 10. The figures

All local, on one Linux machine, stable 1.97.0, debug builds:
- **The lint:** with the 22 attributes, rustc's 755 errors, by crate,
  kind, file and line the research's list exactly: 468 fields, 243
  variants, 19 methods, 11 constants, 10 associated functions, 2
  functions, an enum and a struct. `--all-targets`: 1,510, each of the
  755 twice (the library and its `cfg(test)` build), nothing else. The
  binaries under `-W missing_docs`: 0. wasm32, the 9 crates the
  playground builds: 672, the same as Linux's for those crates.
- **The size,** from `07027df9`, `docs/superpowers` aside: the code,
  tests and CI add 1,312 lines and remove 138: the attributes 45, the
  docs 830 and 33 (§4, §8), rustdoc's fixes 61 and 61, `BuildCmd`'s
  allow 3, the test 365 and 44, the CI step 8. With this record and the
  notes, within the plan's 1,000 to 2,000 for its 6.7a.
- **`cargo doc`,** under `-D warnings` at the end: 24 crates documented,
  0 warnings; after a `cargo check`, 3.07 s to 3.17 s, median 3.12 s, in
  three runs; cold, with the dependencies' check builds, a median of
  17.7 s on `07027df9` (without `-D`); a run with nothing to do, 0.16 s.
- **The suite,** in three runs (`--lib --bins`, `--doc`, and the
  integration tests by three globs): 3,011 passed, 1 failed, 9 ignored
  in 119 binaries with the test, against 3,010, 1 and 9 at `e5901d9c`;
  the unit of rule 2 makes it 3,012, the other binaries unchanged. The
  one failure, on this machine alone, is an IPv6 test, red at the base
  too. The doc tests: 2 before and after. `selfhost.rs`: 73 passed, 3
  ignored. The `security` binary: 20 tests, about 1.2 s.
- **fmt, both Clippy commands, CI's wasm32 Clippy, `nova fmt --check`
  over `std`, `examples` and `selfhost`, and Rust 1.78's check of the
  workspace under `-D warnings`** (28.5 s cold): clean. 1.78 has no
  wasm32 target here, so the MSRV job's playground check is CI's alone.

### 11. The mutants

Each run once in the prototype, each restored, the tree clean after;
red unless named:
- **Rule 1:** the attribute removed from `nova-hir`'s root and from
  `std/lib.rs`, a root outside `src/` (each crate's `cargo check`
  passing); turned into `warn` in `nova-lsp`; written in a comment in
  `nova-pm`'s root.
- **Rule 2:** `#[allow(missing_docs)]` on a field of `nova-ast`;
  `#![allow(missing_docs)]` at the top of a module of `nova-mir`;
  `#[cfg_attr(test, allow(missing_docs))]` on a struct of
  `nova-diagnostics`.
- **The compiler:** an undocumented `pub fn` in `nova-ast`; an
  undocumented field of a public struct of `nova-runtime`; an
  undocumented `pub fn` under `#[allow(warnings)]`, which does not lower
  the root's `deny`.
- **`NOT_YET`,** in the plan's form: green on the test's tree (the
  prototype's part 3), the 14 off their attribute; a crate taken off the
  list without its attribute (rule 1); with it, before its docs (its
  build); one left on the list after its attribute (the stale-list check).
- **rustdoc,** each red under `-D warnings` and a warning without it:
  `` [`NoSuchItem`] `` in a doc of `nova-hir`; a public doc of
  `nova-diagnostics` linking a private function; a bare `Vec<T>`; a bare
  `https` address.
- **Rule 9:** `RUSTDOCFLAGS` out of the step; the step moved to the
  `fmt` job; the step before the Clippy runs.
- **Survived, then closed** (§5): `#![cfg_attr(test, warn(missing_docs))]`
  at `nova-ast`'s root, and `#![cfg_attr(not(test), warn(missing_docs))]`
  in a module of `nova-mir` (U1); a field's doc emptied to `///`, and
  written as `#[doc = ""]` (U2); an undocumented `#[doc(hidden)] pub fn`
  (U3). The three passed the compiler and the first form of the test;
  with rule 2 extended, each is red, naming its file, line and form.
- **The review's** (R3), run at its fixes: an undocumented `pub fn` under
  `#[cfg_attr(test, doc(hidden))]`, and a field's doc written as
  `#[cfg_attr(test, doc = "")]`, in `nova-ast`. Each passed the test
  until rule 2 read a `cfg_attr`'s `doc`, and is red since; the library's
  own build reports each item undocumented as well. 28 mutants in all.

A doc that is wrong, or says nothing the name and type do not, is the
review's alone (L7).

### 12. What this pull request's CI runs first

The prototype could not run Windows, macOS or the workflow. This pull
request's CI runs first: the lint on Clippy's windows and macos legs,
the first build of the 22 `deny`s there, expected to add nothing (their
platform-gated public items carry docs by text); the `cargo doc` step on
the three systems, with its time in each leg's log; the MSRV job's
playground check for wasm32 under 1.78; and the Test job's counts on
three systems. What windows or macos report is fixed in the review's
fixes, with the count recorded here. This pull request's review found two
before CI, by reading the code: `signal::console_handler`, a public
function on Windows alone, whose doc linked the private `install` and
`SHUTDOWN`, two `private_intra_doc_links` that only Windows' rustdoc
reads; the review's fixes keep the two names in backticks without the
links. The figures in §4, §9 and §10 are the prototype's, before those
fixes.

### 13. The rule

Every public item of a library crate has a doc comment that says what it
holds or does, and the build requires one: each library root denies
`missing_docs`, a test holds the attribute, and nothing in a library's
sources, in the forms rule 2 reads (§5), lowers, excuses, empties or
hides it. rustdoc checks the workspace's docs in CI, warnings denied, on
three systems. The records name `main`'s commits only, by 8 characters,
and pull request numbers; no local path, no person's name or email, no
model identifier.

## Consequences

- **A new public item in a library needs its doc,** or `cargo build`
  fails; `CONTRIBUTING.md` says so, and the one-line style.
- **rustdoc's lints move with stable,** as Clippy's do: a new
  warn-by-default lint can fail the step on an unrelated pull request,
  fixed then, as for Clippy.
- **A doc can still be wrong:** the review reads each line once; later
  a doc rots as any comment does.
- **6.7b and 6.7c follow,** each with its spec, on the user's word; 6.7b
  changes `nova-diagnostics`' renderer and `nova-lsp`, where 6.7a added
  docs.

## References

- Spec: `docs/superpowers/specs/2026-12-19-phase-6-7a-missing-docs-design.md`
- Plan: `docs/superpowers/plans/2026-12-19-phase-6-7a-missing-docs.md`
- `docs/phase-6-plan.md` §4's 6.7, gate item 3, §3 decision 6, risk 5
- `CONTRIBUTING.md`, `docs/stability.md`,
  `crates/nova-cli/tests/security.rs`, `.github/workflows/ci.yml`
- ADRs 0047 (std's documentation), 0062 (decision 6), 0069 (the
  inventories' test and the workflows' rules)
