# ADR 0072 — `std/dom` in std's documentation

## Status

Accepted (2026-12-23). Branch `claude/loving-archimedes-frtf5q-67b2`
(`docs/superpowers/specs/2026-12-23-phase-6-7b2-std-dom-design.md`,
which the user approved on 2026-12-23 with R1 to R20, as drafted; plan
`docs/superpowers/plans/2026-12-23-phase-6-7b2-std-dom.md`), from `main`
at `2e754929`, where 6.7b is merged (ADR 0071). It carries out the part
of the plan's 6.7 that ADR 0071 §1 gives 6.7b2: `std/dom` in std's
documentation, its examples built for WASM, its page on std's site, its
outline snapshot, the two READMEs' "Web" lines, and ADR 0047's and ADR
0064's notes; and the part of the plan's gate item 3 that says "std's
documentation tests cover every public module, `std/dom` included"
(`docs/phase-6-plan.md:54-55`). There was no draft pull request, by the
spec's R18; the figures here are local, measured in the prototype on one
Linux machine on 2026-12-23, and name no CI run of this pull request:
CI's figures come with the pull request (§9). It names `main`'s commits
only.

The user's decisions, quoted in the user's words, as the spec's §11
quotes them; where an option's name ends "(แนะนำ)", "recommended", the
words after it say what was chosen:
- **From 6.7b's brainstorm of 2026-12-20,** recorded in ADR 0071: **M1**
  "แยก std/dom เป็น 6.7b2 (แนะนำ)" ("split `std/dom` off as 6.7b2"): `std/dom` in
  std's documentation is its own pull request, after 6.7b and before
  6.7c.
- **From 6.7b2's brainstorm of 2026-12-23:** **N1** "วิเคราะห์ std แบบ WASM เพิ่ม (แนะนำ)"
  ("analyse std for WASM as well"): `nova_driver::Options` gains a
  target, and nova-doc analyses std a second time for WASM and adds its
  WASM-only module, `dom`, to std's site, with typed signatures linked to
  the native pages (§1, §2). **N2** "block nova ธรรมดา + test เฉพาะ (แนะนำ)" ("plain nova
  blocks and a test of their own"): dom's examples are plain ` ```nova `
  blocks; dom stays out of the native doc tests; a nova-cli test wraps
  each block in `fn main` unless it declares one and builds it for WASM,
  with no diagnostic (§4, §5). **N3** "build เต็ม (แนะนำ)" ("a full build"): the test
  runs `nova build --target wasm`, not `nova check` (§5). **N4**
  "module + 8–12 item หลัก (แนะนำ)" ("the module and 8 to 12 main items"): one
  example in dom's `//!` docs and ten on its main items (§4). **N5**
  "ใส่ + แก้ test helper (แนะนำ)" ("put it in, and fix the test helper"): `dom`
  joins `nova_std::ALL`, and the tests' `common::anchors` keeps dom's
  `Response` and http's on their own pages (§3). **N6** "เพิ่ม snapshot (แนะนำ)" ("add
  a snapshot"): `stability__std_dom.snap` (§6).
- **On the spec:** "อนุมัติครับ", with R1 to R20 as drafted.

The prototype was built on one Linux machine, on a local branch from the
spec's commit, never pushed, offline: the code, the eleven examples and
their test, the site's page, the snapshot, the mutants, the run with the
network cut, the suite, and these records. Nothing in this pull request
used the network.

## Context

The plan's 6.7 (`docs/phase-6-plan.md:808-832`), as ADRs 0070 §1 and
0071 §1 amend it, is four pull requests; 6.7b2 is the third. ADR 0047
left `std/dom` off std's documentation site (`:86`, `:170-184`): only a
WASM build compiles it, the site documented native std, and the READMEs
pointed at its source; the site's place for it went to the backlog
(`:466`). ADR 0062's decision 6 took it off that backlog (`:157-159`),
and the plan's decision 6 amends ADR 0047 (`docs/phase-6-plan.md:331-332`).
ADR 0064 promises std's public API on both targets, `std/dom` included
(`:104-110`; `docs/stability.md:12-15`), while its outline did not hold
`std/dom` (`:427-428`).

At `2e754929`, `std/dom/lib.nova` had 444 lines and 67 public items, each
with a `///` doc, and no code block anywhere; `nova_std::ALL` listed 22
modules, dom not among them; `nova doc --std` wrote 35 files from one
native analysis of std, and `nova_driver::Options` had no target, so the
analysis the site reads could not hold dom (`import dom` is E0092
natively, and its `extern "js"` block E0900).

## Decision

### 1. A target in `nova_driver::Options` (N1, R2, R3)

`Options` gains `pub target: Target`, the crate's
`nova_resolver::CompileTarget`, native by default, so
`Options::default()` and every literal ending in `..` keep their
behaviour. `analyze_program` analyses against that target's std modules
(`target.std_modules()`), resolves with `resolve_program_for(target, …)`,
the target's rules, and, when MIR runs, lowers with `std/rt`'s functions
for WASM (`runtime_impls`, then `lower_module_with` and `mir_options`),
`check_program_counted_for`'s order; natively the runtime is `None`,
which is `lower_module`. The language server's two literals name
`target: Target::Native`, written out (R3): it checks natively, as
before. Held by `a_target_s_std_is_the_one_analysed` (`import dom`:
E0092 alone natively, nothing for WASM, MIR run) and
`a_wasm_analysis_lowers_mir` (a WASM program with no `main`: E0601 unless
`module_only`), in `crates/nova-driver/tests/analyze.rs`.

### 2. `std/dom` on std's site (N1, R4 to R7)

**Which modules, by rule** (R4): a module of WASM's std that is not in
native std's list and not internal: in `WASM_STD_MODULES`, not in
`STD_MODULES`, not in `STD_INTERNAL`. Today that is `$std.dom` alone. A
later WASM-only module joins the site the same way.

**The analysis** (R6): `std_analysis_for(target)` replaces
`std_analysis()`, with `index` and `module_only` on, and `tests` on for
native std alone (`std/test` is native std's to document). An error in
the WASM analysis is a `Failure`, as in the native one: std must check
clean for both targets, or `nova doc` fails.

**The modules** (R7): `Ctx::wasm_only_modules` builds each such module of
the WASM analysis and places its impls among those modules; dom's five
are on its own records. No primitive page is touched.

**The merge** (R5): `std_site_package()` takes native std's package and
adds the WASM-only modules, sorted by name; `document_std` and
`document_package` read it, so `nova doc --std` and every project's
`nova doc` carry the page. `std_package()`, which `nova test --doc
--std` reads, stays native std's alone: dom's examples never reach the
native doc tests, whose `FileDb` no WASM doc text shares.

**The page:** `std/dom/index.html`, its 67 anchors (8 records, 9 fields,
20 functions, 30 methods), its `//!` and `///` docs rendered, the eleven
examples highlighted as Nova, and every signature linked: `Option` and
`Result` to `../../std/core/index.html#type.Option` and `#type.Result`,
`String`, `Int` and `Bool` to the primitives' pages, dom's own records
within the page. The sidebar of every std page lists `dom` between
`crypto` and `fmt`; the search index gains 68 entries, `std::dom::Response`
beside `std::http::Response`. Held by `gate.rs`'s two tests (std's site
and `examples/05-geometry`'s, every anchor present, `check_links` empty)
and by the model's unit test
`a_wasm_only_module_is_on_the_site_and_not_in_the_doc_tests`, which also
holds that the doc tests' package has no `dom`.

### 3. `ALL` and the anchors (N5, R8, R9)

`nova_std::ALL` is 23 modules, `("dom", DOM)` between `crypto` and
`fmt`, in the order its names sort (R8). `DOM`'s and `ALL`'s docs say
that std's site documents dom from a WASM analysis, and that `ALL` leaves
out `std/rt` and `std/ui`'s backend alone; `std/lib.rs`'s two tests lose
dom from their extras, the 26 files on disk unchanged. So
`std_is_documented` holds dom's `//!` docs and its 67 items' docs,
`every_std_module_has_an_example` its `//!` example, and `gate.rs` its
page, anchors and links. `common::anchors`, in nova-doc's tests, finds an
impl's type on the impl's own page first, then anywhere in its package
(R9), so http's `impl Response` methods are expected on http's page and
dom's records' on dom's. That change landed first, changing no expected
anchor while no two std types shared a name.

### 4. The examples (N2, N4, R10)

Eleven plain ` ```nova ` blocks in `std/dom/lib.nova`'s doc comments, no
new syntax, comments only: dom's code does not change. Each is a whole
program, with `fn main` (or `async fn main` where it awaits) and its
import written out: `import dom` in the `//!` example, `import dom::{…}`
naming each item used in the others, as `std/regex`'s docs do. The `//!`
docs say "Each example here is a program, which `nova build --target
wasm` builds", then a counter, the 4.2 gate's program shortened. Ten
item examples: `create_element` (a list built off the page, then added),
`query_selector` (a `match` on its `Option`, `console_error` for
`None`), `query_selector_all` (a `while` over the matches),
`element_by_id` (an input's `value` read and cleared), `Element`'s
`add_event_listener` (a link's click, `modified`, `prevent_default`,
`history_push`), `Listener`'s `remove` (`let mut`, a rule E0060 holds),
`set_timeout` (and a timer cleared before it runs), `set_interval`
(cleared from inside on the third tick, the state in a record),
`fetch` (`async fn main`, `ok`, `status`, `body`, `message`) and
`fetch_with` (a POST with a header and a body). The examples are built,
never run: what dom does is held by the browser suites
(`crates/nova-cli/tests/wasm_tests.rs`, CI's `browser` job), and what
each example shows by the review (R19).

### 5. The test (N2, N3, R11 to R14)

`every_example_in_dom_s_docs_builds_for_wasm`, in the new
`crates/nova-cli/tests/dom_docs.rs`, reads `std/dom/lib.nova` when it
runs, `\r\n` as `\n`. A text scan (R12): each run of `//!` or `///` lines
is a doc text, its owner the next line that is not blank, cut at its
first `(`, `{` or `=`; its blocks are `nova_doc::code_blocks`. Its rules,
each failure naming `std/dom/lib.nova:<line> (<owner>)`: every block is
plain `nova`, so an `ignore` block, another language or an error-index
example is refused; no `@test` line, since a WASM build does not check an
`@test` body; the program is the block with its hidden lines' `# ` cut,
its leading imports first, then the rest as written if it declares
`main`, else inside `fn main() { … }`; `nova build --target wasm -o out
main.nova` runs in a fresh directory with a fixed name under the system's
temporary directory, with a fresh `NOVA_HOME`, an empty `NOVA_INDEX` of
its own, `NO_COLOR` and `RUST_BACKTRACE=0`, 6.7b's environment; it must
exit 0, print nothing on stderr and write `app.wasm`. A floor of one
example in the `//!` docs and eight on items fails a scan that reads
nothing. The builds run on threads, every failure collected and
reported once. `doc_test.rs`'s std test also asserts that no `std::dom`
doc test runs natively (R13).

### 6. The snapshot (N6)

`crates/nova-cli/tests/snapshots/stability__std_dom.snap`, written from
the site's outline once the site held dom: 80 lines, the eight records,
four of them `(private fields)`, each impl's methods sorted, then the 20
functions. It matched the spec's projection, written by a script from
dom's source, line for line. `std_public_signatures_match_their_snapshots`
now holds dom's signatures; `stability__std.snap` is unchanged; std has
24 snapshots. The outline still holds no docs, so it does not say that
dom is WASM's alone; dom's `//!` docs say it.

### 7. The records (R15, R16)

The two READMEs' sentences that said dom is not on the site are
rewritten in place, since they describe what is (R15). Dated notes:
ADR 0047 under its decision on `std/dom` and the site, ADR 0064 under
"What the outline does not hold" and under its note for 6.7, ADR 0062's
decision 6, ADR 0070 §1, ADR 0071 §1, the plan's 6.7 entry and the master
spec. `docs/stability.md` is unchanged (R16): it already promises
`std/dom` on WebAssembly, and its "one snapshot per module" now holds
for dom too. The CHANGELOG gains one line under **Added**; its 6.2 line's
"(22)" is left as written then.

### 8. Departures

From the plan, the earlier records and the spec:
1. **std's site is no longer native std's alone** (N1): ADR 0047
   (`:170-184`), the 4.2 spec's §3.2 and `std/lib.rs`'s words said it
   was; one module comes from a WASM analysis.
2. **dom's examples are built, not run as doc tests** (N2, N3), unlike
   every other std module's: the plan's own words for them, "built for
   WASM, not run" (`docs/phase-6-plan.md:811-812`), and gate item 3's
   `std/dom` part are met by `std_docs.rs`, `gate.rs` and `dom_docs.rs`,
   not by `nova test --doc --std`, which stays native.
3. **`every_std_module_has_an_example`** counts a block that a test
   builds for WASM as dom's example (R20); its doc says so, where it said
   "an example that runs" (3.5b §9.2).
4. **`nova_driver::Options` gains a field,** a public API change of a
   crate the promise leaves out (`docs/stability.md:66-67`): a literal
   outside the workspace without `..` stops compiling.
5. **The READMEs are rewritten,** not given dated notes (R15).
6. **The scan's runs are by prefix,** found in the prototype: a change
   from `//!` to `///` starts a new doc text, and `////`, a plain comment
   as the lexer reads it, is not a doc line; the spec said a run of lines
   starting `//!` or `///`. No effect on dom's file.
7. **`nova doc` takes about 0.15 s more,** where the spec estimated 0.1 s
   (§9).
8. **Sizes** beyond the spec's estimates: `dom_docs.rs`, 241 lines (120
   to 180), and dom's docs, 185 (120 to 180) (§9).

### 9. The figures

All local, on one Linux machine with four CPUs, stable Rust, debug
builds; CI's figures, Windows' and macOS's among them, come with the
pull request:
- **The examples:** eleven, each built for WASM with no diagnostic on its
  first draft, in 111 to 119 ms each through the binary; `app.wasm` of
  5,105 to 6,690 bytes for the four without a closure or a future, about
  22,300 to 22,600 for those with a listener or a timer, 28,250 and
  28,377 for `fetch` and `fetch_with`. The test, threaded, 0.33 s to
  0.37 s; on one CPU, 1.19 s to 1.30 s; its binary built and linked in
  about 6 s.
- **The site:** `nova doc --std` writes 36 files where it wrote 35,
  988 KB where it wrote 928, in a median of 401 ms where it took 251, in
  three runs each: the WASM analysis costs about 0.15 s. A project's
  `nova doc` (`examples/05-geometry`) writes the dom page too, in a median
  of 606 ms. `gate.rs` takes 0.69 s where it took 0.46 s, the model's
  unit tests 2.9 s where they took 1.8 s, `stability.rs` 0.43 s where its
  three tests took 0.24 s.
- **The suite,** in three runs (`--lib --bins`, `--doc`, and the
  integration tests by three globs): 3,026 passed, 1 failed, 9 ignored,
  in 121 binaries and doc-test sets, against 3,022, 1 and 9 in 120 at
  6.7b: four tests and one binary (`dom_docs`) more, the spec's count.
  The one failure, on this machine alone, is an IPv6 test, red at the
  base too. `selfhost.rs`: 73 passed, 3 ignored.
- **fmt, both Clippy commands, rustdoc under `-D warnings`, `nova fmt
  --check` over `std`, `examples` and `selfhost`, and Rust 1.78's check
  of the workspace under `-D warnings`:** clean. The playground for
  wasm32 and its wasm32 Clippy: clean; its module 2,381,223 bytes raw,
  736,257 gzipped (wasm-opt not run), 10,240 and 2,457 more than at
  6.7b, dom's new comments embedded with WASM's std, against the
  5,000,000 limit; `node tests/playground/node.mjs` passed.
  `Cargo.lock` unchanged.
- **No network:** `dom_docs` passed with the network cut (a network
  namespace holding only an unconfigured loopback, a connect to a
  documentation address and one to the loopback failing at once).
- **The size,** from `2e754929`, `docs/superpowers` aside, before the
  review: nova-driver 19 lines added and 4 removed, its tests 39 and 1;
  nova-lsp 4 and 2; `model.rs` 41 and 9, its unit tests 34; `std/lib.rs`
  10 and 10; `common/mod.rs` 10 and 2; `std_docs.rs` 3 and 1;
  `dom_docs.rs` 241; `doc_test.rs` 3; dom's docs 185, comments all; the
  snapshot 80.

### 10. The mutants

Each run once in the prototype by a script that applies it, runs the
check named, and restores the tree, clean after each; each red as
expected, naming what it should:
- **The examples:** `create_element(3)` in an example (`dom_docs`, its
  line and owner, E0010); a block inside an `@test` function with `fn
  main() {}` beside it (the `@test` rule); `dom::create_element` (E0900);
  `import dom` dropped from the `//!` example (E0001); `Listener`'s
  `remove` on a `let` (E0060); a `nova,ignore` block, and a
  `nova,fixed,target=wasm` one (the plain-block rule); the scan reading
  `//!` alone (the floor). **A probe:** with the `@test` rule dropped, a
  wrapped block holding `create_element(3)` builds clean, the rule's
  reason.
- **The site:** `document_std` back to native std's package (`gate.rs`,
  67 missing; the model's unit tests; `stability.rs`, the dom snapshot
  belonging to no page); the target ignored by `analyze_program`'s std
  and resolver (nova-driver's first test, E0092 on WASM; the unit tests,
  `gate.rs`, `stability.rs`); dom merged into the doc tests' package
  (`doc_test.rs`'s std test: `nova test --doc --std` fails with 14 E0092,
  each pointing into another std file, the doc texts read against the
  wrong `FileDb`, before the new `std::dom` line is reached).
- **The anchors:** the lookup reverted with dom in `ALL`: `gate.rs` finds
  all nine of http's `Response` methods missing on dom's page.
- **The snapshot** edited, and deleted (`stability.rs`).
- **`ALL`:** dom dropped (`every_std_module_is_embedded`); the `//!`
  example removed (`every_std_module_has_an_example`).

**Two uncaught, as the spec allows:**
- **MIR's target ignored** (`lower_module`, no runtime, for WASM): no
  test is red. A probe beyond the list analysed three dom programs for
  WASM with MIR on, a counter, `fetch_with` and a timer cleared: no
  diagnostic, with the mutant and without it, so native lowering of a
  WASM-resolved program gives none that a program shows today, as E0091
  has no example (ADR 0071 §6). Held by the review, which reads
  `analyze_program` against `check_program_counted_for`.
- **`dom_docs` without its `NOVA_INDEX`:** run once with the network cut
  and `NOVA_INDEX` unset, it passes: a loose file syncs nothing either
  way. Held by the review: every build sets `NOVA_INDEX` and `NOVA_HOME`.

21 runs: the spec's sixteen mutants, its 9 and 12 in two forms each, 2
with its probe, 7 with its probe and control, and 16 in the cut. An example or doc line that
says what dom does not do is the review's alone (R19): the test holds
that each example builds, not what it shows.

### 11. The rule

Every module of std's public API is on std's site: native std's from a
native analysis, and each module only WASM's std has from a WASM
analysis, by the rule of §2. Every code block of dom's docs is a whole
program that `nova build --target wasm` builds with no diagnostic, held
in the Test job; dom's examples never reach `nova test --doc --std`.
dom's signatures are held by `stability__std_dom.snap`. The records name
`main`'s commits only, by 8 characters; no local path, no person's name
or email, no model identifier.

## Consequences

- **std's site is documented from two analyses,** and `nova doc` takes
  one std analysis more, about 0.15 s, for a project too.
- **A WASM std that does not check clean breaks every `nova doc`,** a
  project's included: `gate.rs` and `doc.rs`'s tests show it at once.
- **A WASM-only module joins the site by the rule,** with its own page;
  one with an impl on a primitive or on another module's type would lose
  that impl's entries (none exists), and `common::anchors` would show it.
- **dom's examples are held by a build, not a run;** what they show is
  the review's, and later a doc comment's, to keep true.
- **The editor is unchanged:** the language server checks natively, so
  `import dom` is E0092 there (`docs/errors/E0092.md`).
- **6.7c and 6.8 follow,** each on the user's word.

## References

- Spec: `docs/superpowers/specs/2026-12-23-phase-6-7b2-std-dom-design.md`
- Plan: `docs/superpowers/plans/2026-12-23-phase-6-7b2-std-dom.md`
- `docs/phase-6-plan.md` §4's 6.7, gate item 3, §3 decision 6
- `std/dom/lib.nova`, `std/lib.rs`, `crates/nova-driver/src/analyze.rs`,
  `crates/nova-doc/src/model.rs`, `crates/nova-cli/tests/dom_docs.rs`,
  `crates/nova-cli/tests/stability.rs`, `crates/nova-doc/tests/`
- `docs/stability.md`, the two READMEs
- ADRs 0047 (std's documentation, `std/dom` left off), 0062 (decision 6),
  0064 (the stability promise), 0070 and 0071 (6.7 in four)
