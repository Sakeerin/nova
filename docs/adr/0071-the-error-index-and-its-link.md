# ADR 0071 — The error index, and the link in each diagnostic

## Status

Accepted (2026-12-22). Branch `claude/loving-archimedes-frtf5q-67b`
(`docs/superpowers/specs/2026-12-20-phase-6-7b-the-error-index-design.md`,
which the user approved on 2026-12-20 with R1 to R22, as drafted; plan
`docs/superpowers/plans/2026-12-20-phase-6-7b-the-error-index.md`), from
`main` at `7931762d`, where 6.7a is merged (ADR 0070). It carries out the
part of the plan's 6.7 that ADR 0070 §1 gave 6.7b and that the user's M1
leaves it: the error index, `docs/errors/`, a page per code; the link
each rendered diagnostic ends with; and the language server's
`codeDescription`, the parts of the plan's gate item 3 that say "every
code a diagnostic can carry has an error-index entry, and each rendered
diagnostic its link, both held by tests" (`docs/phase-6-plan.md:56-57`).
It records M1's split of 6.7 into four pull requests. There was no draft
pull request, by the spec's R20; the figures here are local, measured in
the prototype on one Linux machine on 2026-12-20, and name no CI run of
this pull request: CI's figures come with the pull request (§13). It
names `main`'s commits only.

The user's decisions, quoted in the user's words, as the spec's §11
quotes them; where an option's name ends "(แนะนำ)", "recommended", the
words after it say what was chosen:
- **From 6.7's brainstorm of 2026-12-19,** recorded in ADR 0070 as
  6.7b's: **L2** "หน้าละ code (แนะนำ)" ("a page per code"): the link is
  `https://sakeerin.github.io/nova/errors/E0001.html`, its source
  `docs/errors/E0001.md`. **L3** "ไม่ใส่ใน 1.0 (แนะนำ)" ("not in 1.0"): no
  `nova explain` in 1.0. **L4** "Renderer เติมเองจาก code (แนะนำ)" ("the
  renderer adds it from the code"): the renderer adds the link from the
  diagnostic's code, not a note at each site.
- **From 6.7b's brainstorm of 2026-12-20:** **M1** "แยก std/dom เป็น
  6.7b2 (แนะนำ)" ("split `std/dom` off as 6.7b2"): 6.7b is the error index,
  the renderer's link and the language server's `codeDescription`;
  `std/dom` moves to a fourth pull request, 6.7b2, after 6.7b; 6.7c stays
  the references (§1). **M2** "บรรทัดสุดท้าย 'see <url>' (แนะนำ)" ("the
  last line, `see <url>`"): the link is the last note, after every note
  and every fix's `help:` line; a diagnostic whose code is empty gets no
  link (§7). **M3** "แสดงลิงก์ด้วย (แนะนำ)" ("show the link too"): the
  playground prints the link, through the same renderer (§8). **M4**
  "block ชนิดใหม่ใน nova-doc (แนะนำ)" ("a new kind of block in
  nova-doc"): a code block kind for an example that must fail with a
  given code, which `classify` knows and `nova test --doc` neither runs
  nor warns about (§3). **M5** "75 code ที่ใช้อยู่ + E0088 retired
  (แนะนำ)" ("the 75 codes in use, and E0088 retired"): a page per emitted
  code and E0088's, marked retired; none for the five catalog-only codes
  (§2). **M6** "6.8 (แนะนำ)": 6.7b writes the Markdown and its tests;
  6.8's site builder renders `errors/<CODE>.html` (§2). **M7** "S0
  อย่างเดียว (แนะนำ)" ("S0 alone"): the examples are compiled by the Rust
  compiler alone; none becomes a differential case (§4). **E0091**
  "หน้าไม่มีตัวอย่างที่ test (แนะนำ)" ("a page with no tested example")
  (§6). **Fix** "test ว่า compile ผ่าน (แนะนำ)" ("test that it
  compiles"): each page's fixed example is compiled too (§5). **URL
  promise** "ไม่ promise แต่บันทึกเจตนา (แนะนำ)" ("not promised, but the
  intent recorded") (§11).
- **On the spec:** "อนุมัติครับ", with R1 to R22 as drafted.

The prototype was built in three parts on one Linux machine, on a local
branch from the spec's commit, never pushed, offline: part 1 the code,
the tests and 14 pages, with the rendered shapes, the language server's
JSON and the timing; part 2 the other 62 pages; part 3 the inventory's
last form, the mutants, the run with the network cut, the suite and
these records. Before it, the research made one network request: a
probe of `nova check` in a project with a registry dependency, run
without a local index, synced with the default index on GitHub. Later,
the main session fetched two packages from registry.npmjs.org to read
them, never installing them in the repository: vscode-languageclient
10.1.2, whose protocol converter §9's smoke test follows, and
`@types/vscode` 1.91.0, against which it type-checked that test's
expression (§9).

## Context

The plan's 6.7 (`docs/phase-6-plan.md:808-864`), as ADR 0070 §1 amended
it, was three pull requests; its 6.7b held "the error index
(`docs/errors/`, name per spec), an entry per code with its title,
explanation, example and fix; the link in each rendered diagnostic and
the language server's, from one base address" and `std/dom` in std's
documentation. Decision 6 (`docs/phase-6-plan.md:334-337`) holds the
index "by tests that every emitted code has an entry whose example gives
it, and that each rendered diagnostic and the language server's
`codeDescription` link to it". `docs/stability.md:80-89` already said a
retired code's entry "the error index keeps, marked retired", for an
index that did not exist. The master spec's §5.3
(`nova-spec/00-MASTER-SPEC.md:1112-1120`) asks each error for a code, a
title, a span, an explanation, a suggestion and a "Link to docs"; the
type system's catalog (`nova-spec/12-TYPESYSTEM.md:289-324`) was a
sample of 30 rows, five of them codes never emitted, and promised a
`nova-diagnostics::messages` module never written. At `7931762d`, 75
codes were emitted outside test code: 55 E, 1 L, 17 M and 2 P, seven of
them warnings.

## Decision

### 1. 6.7 in four pull requests (M1)

In order: **6.7a**, Rust's `missing_docs` and rustdoc in CI, merged (ADR
0070); **6.7b**, this record: the error index, the link in each rendered
diagnostic and the language server's `codeDescription`; **6.7b2**,
`std/dom` in std's documentation: its examples built for WASM, its page
on std's site, its outline snapshot, the two READMEs' "Web" lines, and
ADR 0047's and ADR 0064's notes; **6.7c**, the references. Gate item 3's
"std's documentation tests cover every public module, `std/dom`
included" (`docs/phase-6-plan.md:54-55`) is 6.7b2's. ADR 0070 §1's
6.7b is amended by this record, and dated notes say so under it and
under ADR 0062's note for 6.7a, which gave 6.7b `std/dom`; 6.7b2 and
6.7c each have a spec of their own, on the user's word.

**Amended 2026-12-23 (branch `claude/loving-archimedes-frtf5q-67b2`, ADR
0072):** 6.7b2 is done: `std/dom`'s examples built for WASM, its page on
std's site, its outline snapshot, the two READMEs' "Web" lines, and ADR
0047's and ADR 0064's notes, with gate item 3's `std/dom` part.

**Amended 2027-01-01 (branch `claude/loving-archimedes-frtf5q-67c0`, ADR
0073):** 6.7 is six pull requests: 6.7a, 6.7b and 6.7b2, merged;
**6.7c0,** ADR 0073, what Nova accepted or computed that a reference could
not have described; **6.7c,** the command and `nova.toml` references; and
**6.7c2,** the language reference, by the user's Q4 of 2026-12-24.

### 2. The pages (L2, M5, M6)

`docs/errors/<CODE>.md` for each of the 75 emitted codes, and for E0088:
76 pages, and `docs/errors/README.md`, the index page, a table of every
page in code order with its title (GitHub shows a directory's README
under its listing; 6.8 renders it as `errors/index.html`). Nothing else
is in the directory. A page, in English, is: the title line `# <CODE>:
<Title>`, the title one line in sentence case, naming the family of
messages for an umbrella code (E0010, E0014, E0016, E0900, L0001,
P0001); a status paragraph beginning `**Error.**`, `**Warning.**` or
`**Retired.**` (a warning's says the program still builds); the
explanation, one to four paragraphs and lists, linking other pages
relatively; `## Example`, the failing example; `## Fix`, prose and the
fixed example. No other heading, no copy of a rendered diagnostic (its
words are not promised), no Nova or TOML block that is not an example.

**E0088, retired** (M5): an `async fn` the compiler could not yet lower,
given during Phase 2.3a and replaced by the state-machine transform in
the same phase; no local release tag's sources hold it. Its page says
so, with no example, and keeps the number used. **The five catalog-only
codes,** E0003, E0030, E0031, E0040 and E0050, were never emitted by any
release and have no page; the catalog says so (§12).

6.8's site builder renders each `<CODE>.md` to `errors/<CODE>.html`, a
link to `X.md` becoming `X.html` (M6). Until 6.8 deploys the site, the
printed links answer nothing; meanwhile the pages are read in the
repository.

### 3. The example block (M4, R7)

`nova-doc`'s public `Block` gains `Example(Example)`: a block whose first
word is `nova` or `toml` and a later word `fixed` or `error=CODE`, and,
for `nova`, no `ignore` (which keeps its precedence). `Example` holds
`nova` (else TOML), `error` (the code the example must give; `None` for
a fix), `file` (`file=PATH`, relative to the example's root) and `words`,
the rest in order, which the index's test reads. A TOML block without one
of those words stays `Other`. `is_nova` is the example's language. `nova
test --doc` takes `Block::Test` alone, so an example in a doc comment is
neither run nor warned about; the site highlights a Nova example as any
Nova block. Held by `blocks_are_classified_by_their_first_word`'s new
cases, `an_example_reads_its_expectation_file_and_words` and
`an_error_example_block_is_neither_run_nor_warned`.

### 4. The routes and the local index (M7, R9, R21)

`every_example_gives_its_code_and_every_fix_none`, in the new
`crates/nova-cli/tests/errors.rs`, compiles each page's failing and
fixed example with the Rust compiler alone, each in a fresh directory
under the system's temporary directory. In process where `nova_driver`
allows: `analyze_program` with `Options::default()`, or `tests: true`
under the `test` word (E0084, E0085), on a loose program or a project
read offline. By the binary where it does not: `target=wasm`, `nova
check --target wasm` (E0090; E0092's fix); `run`, `nova run` (E0902);
`package`, `nova package` (M0017); `index`, `nova check` in the root,
which syncs with the test's local index (M0014, M0015, M0016; M0005's
fix). Every binary run sets `NOVA_INDEX` to a local index the test makes
once per run, `geom` 1.0.0 with an empty library published by `nova
publish`, and `NOVA_HOME` to a fresh directory, so no example reaches the
default index. A failing example passes when it gives at least one
diagnostic, each with exactly the page's code and the page's severity,
and an error's binary exits non-zero; a fix passes when it gives no
diagnostic at all and the binary exits 0 (R10). The examples run on
`std::thread::scope` threads, as many as the machine has, and every
failure is reported, page by page (R19). No example is a differential
case (M7).

### 5. The fixes (Fix)

Every page with an example has a fixed example, tested as above: stricter
than the decision's "no error, and not the page's code", by R10, so that
a fix does not carry a warning the reader would copy. Where the fix is a
command (M0005: a command that fetches; M0016: a lock written again), the
prose says so, and the blocks are the project after it, checked by the
route that runs that command.

### 6. E0091 (its decision)

No source gives E0091 today: std for WASM has every runtime function a
program can reach (`crates/nova-mir/tests/lower_tests.rs:1976-1994`
removes one by hand). Its page explains when it would arise, that seeing
it means a bug in `nova` or a change to std, and, under `## Fix` alone,
to report it. `errors.rs`'s `NO_EXAMPLE` holds E0091 with that reason;
the shape test allows on it only a page that is not retired and holds no
example block, and, since the prototype's part 3, only a code that has a
page (§10). `a_runtime_function_wasm_lacks_is_e0091` keeps holding the
code itself.

### 7. The link (L4, M2, R2, R3)

`nova-diagnostics` has one `pub const ERROR_INDEX`,
`https://sakeerin.github.io/nova/errors/`, and one `pub fn code_url`,
`Some` of `<ERROR_INDEX><CODE>.html`, `None` for an empty code; their
docs hold the address in backticks, for rustdoc's `bare_urls`. The
renderer's shared `notes` ends with `see <url>`, after every note and
every fix's `help:` line, so `emit_all` and `render_to_string` both
print it, at the note gutter: with labels and no notes, codespan adds
its border `│` and the link, two lines; with notes or fixes, one line;
with no label, ` = see …` straight after the header. An empty code gets
no link and no border (R3; no site emits one). The two renderer bodies
stay as they were (R4). No `NOVA_` override (R2). Every command prints
it, `nova dev`'s forwarded errors and `nova fmt`'s internal-error text
included. Held by `a_code_s_url_is_its_page_on_the_site` (the address
written out), `the_renderer_ends_each_diagnostic_with_its_link` (the
four shapes' exact text), `a_diagnostic_with_no_code_has_no_link`, the
help test's `see` after `help:`, `check_reports_type_errors_with_code`
(`emit_all` through the binary), `doc_test.rs`'s exact stderr, and, in
the examples test, the last note line of every diagnostic the 74 failing
examples render (R11).

### 8. The playground (M3)

The playground renders through `render_to_string`, so its text gains the
link; `tools/playground/examples/type_error.txt` gains the border and the
link line, 9 lines, and its three comparisons (`the_same_as_nova_driver.rs`,
`tests/playground/node.mjs`, `tests/browser/playground.mjs`) read the one
file. The page shows the address as text.

### 9. The language server (R5)

One helper, `convert::code_description`, gives `codeDescription.href`,
the same address, by `crate::uri::parse`, `None` for an empty code, no
`unwrap()`; both constructors use it, `diagnostics_for` (the published
list) and `lsp_diagnostic` (the copy a quick fix names), so a client
matching the two sees the same fields. No capability check: the server
reads none for diagnostics and sends `relatedInformation` and `tags`
unconditionally already. A published diagnostic reads `{"code": "E0002",
"codeDescription": {"href":
"https://sakeerin.github.io/nova/errors/E0002.html"}, …}`. Held by
`both_constructors_link_the_code_s_page`, `lsp.rs`'s `codes`, which
every diagnostics test calls, and `lsp_fixes.rs`. The VS Code
extension's smoke test (`tools/vscode-nova/test/suite/smoke.test.ts`)
holds it in the editor: vscode-languageclient turns a code with a
`codeDescription` into `{ value, target }`, the code shown as a link, so
the test reads E0010's value and its page. Its expression was
type-checked here with the machine's `tsc` 6.0.2 against `@types/vscode`
1.91.0, the version the extension's lock pins; the lock pins typescript
5.9.3, so CI's compile is its first check at that version. Its red is
never seen here (§12).

### 10. The inventory (R12, R13)

`every_emitted_code_has_a_page_and_every_page_a_code`, in
`crates/nova-cli/tests/security.rs` beside 6.6's and 6.7a's scans, on
their readers: `lexed` also returns each string literal's span. It
reads every `.rs` file under `crates/*/src`, test files and test code
aside as the `unsafe` scan finds them, and keeps each plain or raw
string literal outside comments whose text is exactly a code, `[EMPLW]`
and four digits; each code keeps its first file and line. **Rule 1:**
every scanned code has a page ("E0108 is emitted at <file>:<line> but
docs/errors/E0108.md is missing"). **Rule 2:** a page that is not
retired names a scanned code; a retired page names none. Retired is the
page's status line, not a list in Rust (R13), so a code that stops being
emitted fails rule 2 until its page says retired, which is
`docs/stability.md`'s rule held. The plan lands the test before the pages
with `NOT_YET`, the codes whose pages were still to come, each pages'
commit shortening it and the last removing it, as 6.7a's. So did
`errors.rs`'s `LINKED_TO_COME`: E0090, E0092, E0900 and M0003, pages a
later commit added, to which a relative link was allowed while each had
none; and `NO_EXAMPLE` was empty until E0091's page. N is not
scanned: its codes are the Rust compiler's, and a code only N gave would
fail the differential first. **Heuristic:** a code built at run time
would escape the scan; none is. Its unit:
`the_code_scan_reads_literals_outside_comments_and_tests`.

`every_page_has_its_title_status_and_sections`, in `errors.rs`, holds
§2's shape: the title line, the status, the headings, the blocks (an
example, or another language; no plain `nova` block, no `ignore`, no
hidden line, a TOML example names its file, a `file=` a relative path to
a `.nova` file, a `nova.toml` or a `nova.lock`, every word a route word,
an `error=` the page's code), every relative link naming a page, the
index's table one row per page in code order with its title, and
`NO_EXAMPLE`'s rules (§6). The prototype's part 3 found that a code on
`NO_EXAMPLE` with no page passed once `NOT_YET` was gone (a probe beyond
the spec's mutants, §12), and closed it: such a code is a problem of the
shape test.

### 11. N, `CONTRIBUTING.md`, and the address not promised (R15, URL promise)

N is untouched: the link is the renderer's, which N does not have; N
prints the header and loci alone, and the differential's
`extracted_stderr` drops the border and the `see` lines, so it stays
equal. `CONTRIBUTING.md` names the renderer and its link among what
exists once, and says a new code needs its page in the same pull
request, a code no longer emitted keeping its page, marked retired.

`docs/stability.md` says what the index is: a page per code, a retired
code's kept and marked retired; and puts "the link to the error index
each diagnostic ends with" among the words for people outside the
promise. The address is not promised. The intent is recorded here: once
6.8 deploys the site, `errors/<CODE>.html` does not move, since every
binary from this pull request on prints it for as long as it is used.

### 12. Departures

From the plan and from the spec, each the user's or the main session's
ruling:
1. **Four pull requests, not three** (M1, §1): `std/dom` leaves 6.7b for
   6.7b2, with gate item 3's `std/dom` part; ADR 0070 §1 and the plan's
   6.7a amendment are amended.
2. **The index is Markdown in 6.7b, pages in 6.8** (M6): until 6.8's
   deploy, the printed links answer nothing.
3. **One exception to "every emitted code has an entry whose example
   gives it"** (decision 6): E0091 (§6).
4. **The five catalog-only codes get no page** (M5), and the catalog is
   amended (`nova-spec/12-TYPESYSTEM.md`); E0088, in no tagged release,
   gets a retired page. Its status line names the release it preceded,
   v0.2.0-alpha.1, where the spec had "before any tagged release": v0.1.0
   predates Phase 2.3a.
5. **Each fix is a tested example too** (Fix), beyond decision 6.
6. **A new kind of block in `nova-doc`'s public `Block`** (M4).
7. **The playground prints the link** (M3).
8. **The master spec's §5.3 and the catalog's `nova-diagnostics::messages`**
   are met by the pages, not by a module or the terminal: the terminal
   shows the code, title, span and caret, notes, fixes and the link; the
   page the explanation, the example and the fix.
9. **`CONTRIBUTING.md`'s rule names the renderer** (R15).
10. **The index's URLs are not promised** (URL promise); §11 records the
    intent never to move them.
11. **M0016's failing example runs by the binary** (the `index` route),
    not in process as the spec's table had it: in process an unreadable
    lock leaves its registry dependency unfound, so it gives M0016 and
    M0005; `nova check` reads the lock first and stops at M0016 alone.
    So 134 examples run in process and 14 by the binary, where the spec
    estimated 135 and 13.
12. **`check_reports_type_errors_with_code` looks for ` see <url>`,**
    not `= see <url>`: that test does not turn colour off, and `emit_all`
    colours the `=` where the terminal allows.
13. **The shape test** reads the fences' info strings itself as well, to
    refuse a plain `toml` block (`Other` to `classify`), and refuses any
    heading but the title and the two `##`; `NO_EXAMPLE`'s rules are in
    it, where the spec put the exception under the examples test; and it
    refuses a code on `NO_EXAMPLE` with no page (§10). The index page
    names `docs/stability.md` in backticks, not as a link, since the
    pages link only pages.
14. **Sizes** beyond the spec's estimates (§13): `errors.rs`, the
    inventory, and the pages.
15. **The VS Code smoke test's red is never seen** (the spec's §5): the
    test needs VS Code, so it runs on CI alone, where only its green can
    show; its red is reasoned from vscode-languageclient's converter, and
    no mutant shows it. Its file lies under `tools/vscode-nova/`, a path
    of `release.yml`'s pull request list, so the Release workflow runs on
    this pull request too, publishing nothing, where the spec had
    `ci.yml` alone.

### 13. The figures

All local, on one Linux machine with four CPUs, stable Rust, debug
builds; CI's figures, Windows' and macOS's among them, come with the
pull request:
- **The pages:** 76, of which 56 E (55 emitted and E0088), 1 L, 17 M
  and 2 P; 68 errors, 7 warnings (E0021, E0102 to E0106, M0006) and 1
  retired. 4,136 lines of Markdown, 54 a page on average, where the
  spec estimated 25 to 40 (multi-file and manifest examples, M0001 to
  M0017 the longest); `README.md` 100.
- **The examples:** 231 blocks in 148 examples on 74 pages (all but
  E0088 and E0091): 134 in process, 4 of them under `test`, and 14 by the
  binary: 3 `target=wasm`, 2 `run`, 7 `index`, 2 `package`; one `nova
  publish` for the local index. Every failing example gives its code
  alone, at its severity; every fix gives nothing. Run once by the
  binary, part 1's in-process examples, 11 on 6 of its 14 pages, gave
  the same codes, but M0005's failing example, which `nova check`
  fetches past (the page says the language server shows it); the other
  62 pages were written against the binary and then passed the test in
  process. The routes agree on every in-process example but
  M0005's failing one; M0016's runs by the binary, as in process it
  gives M0005 too; the 14 binary examples are the binary's alone.
- **Time:** the examples test, threaded, 3.24 s to 3.26 s, median
  3.25 s, in three runs; on one CPU, 12.16 s to 12.24 s, median 12.21 s;
  the whole `errors` binary 3.29 s.
- **The rendered link:** the four shapes by `render_to_string` matched
  the spec's projection exactly, and `emit_all`'s by the binary with
  colour off.
- **The suite,** in three runs (`--lib --bins`, `--doc`, and the
  integration tests by three globs): 3,022 passed, 1 failed, 9 ignored,
  in 120 binaries and doc-test sets, against 3,012, 1 and 9 in 119 at
  6.7a: ten tests and one binary (`errors`) more, the spec's count. The
  one failure, on this machine alone, is an IPv6 test, red at the base
  too. `selfhost.rs`: 73 passed, 3 ignored.
- **fmt, both Clippy commands, rustdoc under `-D warnings`, `nova fmt
  --check` over `std`, `examples` and `selfhost`, and Rust 1.78's check
  of the workspace under `-D warnings`:** clean. The playground for
  wasm32 and its wasm32 Clippy: clean; its module 2,370,983 bytes raw,
  733,800 gzipped (wasm-opt not run), against the 5,000,000 limit;
  `node tests/playground/node.mjs` passed on the new `type_error.txt`,
  and `tests/browser/playground.mjs` too, with the machine's Playwright
  and Chromium rather than CI's pinned version. 1.78 has no wasm32 target here, so
  the MSRV job's playground check is CI's alone. `Cargo.lock` unchanged.
- **No network:** the `errors` binary passed with the network cut (a
  network namespace holding only an unconfigured loopback, a connect to
  a documentation address failing at once).
- **The size,** from `7931762d`, `docs/superpowers` aside, after the
  review's fixes: the Rust and the test texts add 1,290 lines and remove
  19, the VS Code smoke test's 9 and 1 among them: the link and its units
  131 and 2 (the spec: 80 to 120), the block kind and its units 137 and
  5 (80 to 120), the doc-test integration test 25 (25 to 40), the
  language server and its tests 78 and 1 (50 to 80), the inventory and
  its unit 180 and 10 (120 to 200), `errors.rs` 730 (400 to 600 for its
  two tests). The pages by the plan's five groups: E0001 to E0022, 13
  pages, 684 lines; E0060 to E0089, 21, 1,031; E0090 to E0107, 18, 917;
  E0403 to P0002, 7, 368; M0001 to M0017, 17, 1,136; `README.md` 100.
  These records: this ADR, 502 lines (the spec: 250 to 400); the notes,
  110 lines added and 2 removed (60 to 100): the plan's 6.7b note 35,
  `docs/stability.md` 5 and 1, `CONTRIBUTING.md` 7 and 1, the master
  spec's two 18, the catalog 12, ADR 0062's 5, ADR 0064's 5, ADR 0065's
  4, ADR 0070's 7, the tooling spec's 5 and the CHANGELOG 7.

### 14. The mutants

Each run once in the prototype's part 3 by a script that applies it,
runs the check named, and restores the tree, clean after each; each red
as expected, naming what it should:
- **The inventory:** E0010's page removed (rule 1, and the index's row
  naming no page); `Diagnostic::error("E0108", "x")` in a non-test
  function of `nova-typeck` (rule 1, naming its file and line; the crate
  still builds); E0012's page renamed E0112, its title left (rule 1 for
  E0012, rule 2 for E0112, and the shape test's title line); E0010's
  page marked retired (rule 2); E0010 left on `NOT_YET` after its page,
  in the plan's form of the test (the stale-list check).
- **The examples:** E0012's failing block given E0010's program; E0010's
  fix given `let s: String = 1`; E0103's fix keeping `n * 2` as a
  statement (a warning in a fix); E0021's page, a warning, saying
  `**Error.**`; E0084's failing block without `test`.
- **The link:** `notes` without its last `chain` (the units, `doc_test.rs`,
  `the_same_as_nova_driver.rs`, `node.mjs` on the playground built for
  wasm32, `run_tests.rs` and the examples' link check); `code_url`
  returning `Some` for an empty code; the two `chain`s swapped; the
  address changed to `http://`, and to `/nova/error/`; a bare `https://`
  address in `code_url`'s doc (red under `RUSTDOCFLAGS=-D warnings`, a
  warning without it).
- **The language server:** `codeDescription` dropped from
  `lsp_diagnostic` (the unit, `lsp_fixes.rs`), and from
  `diagnostics_for` (the unit, `lsp.rs`'s `codes`).
- **The block kind:** `error=` read as an unknown word (the `classify`
  units, the doc-test integration test, and the shape test, which finds
  a plain `nova` block on every page).
- **The shape:** a row missing from the index, and two rows out of
  order; a `file=../x.nova`; a hidden line in an example; a plain `nova`
  block in an explanation.
- **E0091:** its page given an example block (the shape test's
  exception rules; the examples test, which skips it, still green);
  E0010 put on `NO_EXAMPLE`.
- **A probe beyond the spec's list:** a code with no page, E0999, on
  `NO_EXAMPLE`: green at first, red since §10's fix.
- **A binary route without `NOVA_INDEX`** (the spec's mutant 21): no
  check names it, and with the network up it would reach the default
  index, so it was run once with the network cut alone: the examples
  test failed on seven of the nine examples of the `index` and `package`
  routes, each "cannot reach the index at" the default address; the
  shape test passed. It stays uncaught by a check, held by
  the review: every binary run sets `NOVA_INDEX` and `NOVA_HOME`.

26 mutants of the spec's twenty, its 10, 11, 14, 17 and 19 in parts, and
the probe; mutant 21 as above. A page whose prose is wrong is the
review's alone (R18): the tests hold its examples, not its words.

### 15. The rule

Every code a diagnostic carries has a page in `docs/errors/`, with an
example that gives it and a fix that compiles clean, both compiled by the
Rust compiler in the Test job; a code no longer emitted keeps its page,
marked retired; E0091 alone has no example. Every rendered diagnostic
with a code ends with `see <url>`, its code's page, and the language
server sends the same address as `codeDescription`. The records name
`main`'s commits only, by 8 characters, and pull request numbers; no
local path, no person's name or email, no model identifier.

## Consequences

- **Every binary from this pull request prints an address that answers
  nothing until 6.8 deploys the site,** and none ever if Pages is not
  turned on; the CHANGELOG says so, and the pages are in the repository
  meanwhile.
- **A new code needs its page** in the same pull request, with an
  example and a fix the test compiles; `CONTRIBUTING.md` says so.
- **Every diagnostic's text gains one or two lines,** on every command
  and in the playground; a tool reading `nova`'s output for people sees
  them (no output is meant for machines yet).
- **A page can still be wrong:** the review reads every page once, and
  later a page rots as a doc comment does.
- **6.7b2, 6.7c and 6.8 follow,** each on the user's word.

## References

- Spec: `docs/superpowers/specs/2026-12-20-phase-6-7b-the-error-index-design.md`
- Plan: `docs/superpowers/plans/2026-12-20-phase-6-7b-the-error-index.md`
- `docs/phase-6-plan.md` §4's 6.7 and 6.8, gate item 3, §3 decisions 6
  and 8
- `docs/errors/`, `docs/stability.md`, `CONTRIBUTING.md`,
  `nova-spec/00-MASTER-SPEC.md` §5.3, `nova-spec/12-TYPESYSTEM.md` §8
- `crates/nova-diagnostics/src/lib.rs`, `crates/nova-diagnostics/src/render.rs`,
  `crates/nova-doc/src/markdown.rs`, `crates/nova-lsp/src/convert.rs`,
  `crates/nova-cli/tests/errors.rs`, `crates/nova-cli/tests/security.rs`
- ADRs 0047 (std's documentation), 0062 (decision 6), 0064 (the stability
  promise), 0065 (E0106 and E0107), 0070 (6.7 in three, now four)
