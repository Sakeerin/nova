# Phase 6.7b, the error index and the link, Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use
superpowers:subagent-driven-development (recommended) or
superpowers:executing-plans to implement this plan task-by-task. Steps use
checkbox (`- [ ]`) syntax for tracking.

**Goal:** the plan's 6.7b as ADR 0070 §1 and the user's M1 cut it, "the
error index (`docs/errors/`, name per spec), an entry per code with its
title, explanation, example and fix; the link in each rendered diagnostic
and the language server's, from one base address; the tests of §3 decision
6" (`docs/phase-6-plan.md:812-816`), the parts of gate item 3 that say
"every code a diagnostic can carry has an error-index entry, and each
rendered diagnostic its link, both held by tests" (`:56-57`), as the spec
has it on the user's L2 to L4, M1 to M7, E0091, Fix and URL promise:
`docs/errors/`, a page per code a diagnostic carries, 75, and E0088's,
marked retired, each with its title, its status line, its explanation, an
example the Rust compiler gives the code from and a fix it compiles clean,
and `docs/errors/README.md` listing every page (L2, M5, M6, Fix); a new kind
of code block in `nova-doc`, `nova,error=E0010` or `nova,fixed`, which
`classify` knows and `nova test --doc` neither runs nor warns about (M4);
every rendered diagnostic whose code is not empty ending with the note `see
https://sakeerin.github.io/nova/errors/<CODE>.html`, after every note and
every fix's `help:` line, from one constant and one function in
`nova-diagnostics`, on every command and in the playground (L4, M2, M3); the
same address as the language server's `codeDescription.href` on every
diagnostic it publishes and on the copy a quick fix names; the tests that
hold them: the inventory in `crates/nova-cli/tests/security.rs` (every code
emitted outside tests has a page, every page's code is emitted or retired),
the pages' shape and every example in the new
`crates/nova-cli/tests/errors.rs` (S0 alone, M7; E0091 the one exception),
the block kind's units and the doc-test integration test, the link's units
and the exact texts, the language server's unit and `codes`, and the VS Code
extension's smoke test, which reads the code as the link the client makes of
it (CI's alone); the review reading every page against the code that emits
its code (R18); ADR 0071, the plan's 6.7 in four pull requests (M1),
`docs/stability.md` (URL promise), `CONTRIBUTING.md`, the catalog's
amendment (M5), the CHANGELOG and the dated notes. One pull request. N, in
`selfhost/`, is untouched: it prints no note, and the differential drops
every line the link adds. No change to the language, std, a command's flags,
any dump or any snapshot; no crate, tool, action, target or lock line. After
the merge, on the user's word: `main`'s CI, the checks on `main` and spec
§12's gate; then 6.7b2 (`std/dom`) waits for the user's word.

**Architecture** (S0 is the Rust compiler under `crates/`, N the Nova
compiler under `selfhost/`; one task a commit of spec §7's cut, items 3 to
12, with the review's fixes, item 13, in Task 11):
- **Task 1, the block kind:** `classify`'s cases and the new unit
  `an_example_reads_its_expectation_file_and_words` in
  `crates/nova-doc/src/markdown.rs`, and
  `an_error_example_block_is_neither_run_nor_warned` in
  `crates/nova-cli/tests/doc_test.rs` (the tests block);
  `Block::Example(Example)`, `classify` and `is_nova`, and `Example`
  exported from `nova-doc`'s root (the code block).
- **Task 2, the link:** the three units in
  `crates/nova-diagnostics/src/lib.rs`, the help test's `see`, and
  `check_reports_type_errors_with_code`'s assertion in
  `crates/nova-cli/tests/run_tests.rs` (the tests block); `ERROR_INDEX` and
  `code_url`, `notes`' last `chain`, and the two exact texts that follow,
  `doc_test.rs`'s and `tools/playground/examples/type_error.txt` (the code
  block, applied in three steps, so that each red shows).
- **Task 3, the language server:** `both_constructors_link_the_code_s_page`
  in `crates/nova-lsp/src/code_action.rs`, `lsp.rs`'s `codes`,
  `lsp_fixes.rs`' assertion and the VS Code extension's smoke test
  (`tools/vscode-nova/test/suite/smoke.test.ts`: the code read as `{ value,
  target }`, its red and green CI's alone): the tests block;
  `convert::code_description` and its use in both constructors (the code
  block); the whole suite.
- **Task 4, the inventory, the shape and the examples:** the scan and its
  unit and `every_emitted_code_has_a_page_and_every_page_a_code` with
  `NOT_YET`, the 75, in `security.rs`; `errors.rs`, its two tests, the
  local index, `NO_EXAMPLE` empty and `LINKED_TO_COME`, the four pages a
  page links to before they are written (decision 25); and
  `docs/errors/README.md`, its introduction and an empty table. One
  tests block; its red a throwaway, `NOT_YET` emptied.
- **Task 5, E0001 to E0022:** 13 pages and their rows, their codes off
  `NOT_YET`.
- **Task 6, E0060 to E0089:** 21, E0088 retired among them.
- **Task 7, E0090 to E0107:** 18; E0091 without an example, onto
  `NO_EXAMPLE`; `LINKED_TO_COME` shortened to two.
- **Task 8, E0403 to P0002:** 7; `LINKED_TO_COME` to one.
- **Task 9, M0001 to M0017:** 17; `NOT_YET` removed with its checks,
  `LINKED_TO_COME` with its readers: the tests' final form; the whole
  suite.
- **Task 10, the records:** ADR 0071 (new), `CHANGELOG.md`,
  `CONTRIBUTING.md`, `docs/stability.md`, and dated notes in the Phase 6
  plan, the master spec (two), the catalog and ADRs 0062, 0064 and 0065;
  their own days by `redate.sh`.
- **Task 11, the verification, the mutants, the network cut, the review,
  the pull request and the merge:** the suite as CI's jobs run it,
  `selfhost.rs`, fmt, both Clippy commands, the wasm32 Clippy, `cargo doc`
  with warnings denied, `nova fmt --check`, the playground built for
  wasm32 and `node tests/playground/node.mjs`, Rust 1.78, the file rule and
  the records' checks at the last commit; the 27 mutants; the `errors`
  binary and mutant 21 inside a proven network cut; three fresh reviewers
  in parallel and one fix pass; the push and the pull request on the
  user's word; CI on it; the merge by rebase on the user's word.
- **After the merge, Task 12:** `main`'s CI, the checks on `main`, and
  spec §12's gate for the user.

**Tech Stack:**
- Rust (MSRV 1.78, edition 2021) for the block kind, the link, the
  language server's field and the tests; Markdown for the pages and the
  records; Node 22 for the playground's page and `node.mjs`; Python 3 and
  bash for this plan's checks, the standard library alone (no PyYAML or
  other module).
- **No new crate, and no lock change:** no manifest changes, and
  `Cargo.lock`'s sha256 is
  `b21f30d13219b7313eed2c08d60796d84afaffa8b292b7d70fc5ccc1813043d7` at
  `fa4acd56`, at every task and at the last commit, 6.7a's lock as merged.
- **No new tool or action:** the tests use `std::thread::scope` and
  `available_parallelism`, `assert_cmd` (already a dev-dependency of
  `nova-cli`) and `nova_pm::Offline`; the network cut is `unshare`
  (util-linux, here), a check of this plan's, never a test's.

**Spec:**
`docs/superpowers/specs/2026-12-20-phase-6-7b-the-error-index-design.md`,
approved by the user on 2026-12-20 with R1 to R22 (`fa4acd56`), with its
dated amendment, which this plan's commit appends, dated that commit's day
(decision 30).
- Read its header, §1 to §12, and the amendment, before Task 1.
- The user's decisions are decisions 1 to 14 here: L2 to L4, M1 to M7,
  E0091, Fix, URL promise and the answer on the spec; the main session's
  rulings and checks on the prototype and the split, of 2026-12-20, are
  decisions 15 to 21.

**Base:** `fa4acd56` ("docs: the Phase 6.7b spec is approved"), on `main`
`7931762d` (6.7a merged, #167, ADR 0070). The whole suite there gives
`3012 1 9 119` (`1376 1 8` in 24 result lines, `2 0 0` in 22 and `1634 0
1` in 73, the IPv6 test the only failure): 6.7a's last runs at
`6b493a65`, whose tree `7931762d` is, and `fa4acd56` adds the spec alone;
`selfhost.rs` 73 passed and 3 ignored (`SH`, apart; 174.27 and 178.33 s at
6.7a's last runs). The third run of `S` takes three globs from Task 0 on
(`security.rs` exists at the base). `Cargo.lock`'s sha256 is
`b21f30d1...`. The branch is `claude/loving-archimedes-frtf5q-67b`,
local, never pushed, at `fa4acd56`, then this plan's commit (decision 30).

**Checked on 2026-12-20, the rehearsal and the replay the same day, and
the split cut again on 2026-12-21, before execution:**
- **The prototype** (spec §6), on a local branch, `proto/6-7b`, from
  `fa4acd56`, never pushed, offline, in three parts and the main session's
  steps, each checked by the main session against its logs:
  - **Part 1** `c1c5fd9f` (the block kind), `780c9d00` (the link),
    `531fc6d9` (the language server), `220a843f` (the inventory),
    `3aba15f6` (the shape and the examples), `de0fca78` (14 pages, one per
    route and the special pages) and `9fff5bbc` (the tests under Clippy):
    28 files, +2,030 -18.
  - **Part 2,** three agents writing 20, 21 and 21 pages to scratch
    directories of their own, the repository read-only, each page checked
    by the built `nova` alone (no cargo), then integrated by the main
    session as `824dd60d` (62 pages, `README.md`'s table rebuilt from the
    titles, 76 rows, `NOT_YET` emptied): `errors` 2 passed in 3.56 s, the
    in-process routes agreeing with the agents' binary checks, `security`
    22.
  - **Part 3** `ea3a2b76` (`NOT_YET` removed), `b35ad61b` (`NO_EXAMPLE`
    holds only codes with a page, the mutants' finding) and `9c120998`
    (the records); then the main session's `798abcf6` (ADR 0062's note for
    M1, decision 16), the split agent's `f1f64877` (the records' own dates
    as `2026-12-..`, decision 15) and the main session's `697b1bf8` (ADR
    0071 cites the plan's 6.7 as `:808-864`, decision 17), `191cdd60` (ADR
    0071 §13 on the other 62 pages, decision 17) and, on 2026-12-21,
    `31056a13` (the VS Code extension's smoke test reads the code as a
    link; ADR 0071 §9 names it, §13 on the two routes reworded; decision 17)
    and `b8949b9a` (§13 says where the two routes differ, in the same four
    lines: "The routes agree on every in-process example but M0005's
    failing one; M0016's runs by the binary, as in process it gives M0005
    too; the 14 binary examples are the binary's alone"; decision 17): the
    fixed tip, tree `99db5db2`. Against `fa4acd56`, 101
    files, 6,076 lines added and 21 removed (`docs/superpowers`
    unchanged): the Rust and the test texts 1,290 and 19 (the smoke test's
    9 and 1 among them), the pages 4,113, `README.md` 100, the records 573
    and 2 (ADR 0071 477 lines).
- **The prototype's figures** (each the record's, on this machine, stable
  1.97.0, debug builds, four CPUs):
  - **The link,** by `render_to_string`, in the four shapes the spec
    projected (labels without notes: the border and the link; a two-digit
    line; notes and a fix, the link after `help:`; no label, ` = see …`
    straight after the header): exactly the projection; `emit_all`'s by
    the binary, colour off, the same; an empty code: the unit alone (no S0
    path emits one). The language server's JSON for one diagnostic:
    `"codeDescription": {"href":
    "https://sakeerin.github.io/nova/errors/E0002.html"}`.
  - **The examples:** 231 blocks, 148 examples on 74 pages (all but E0088
    and E0091): 134 in process, 4 of them under `test`, and 14 by the
    binary, 3 `target=wasm`, 2 `run`, 7 `index` and 2 `package`; one
    `nova publish` for the local index. The examples test, threaded, 3.24,
    3.25 and 3.26 s (median 3.25); on one CPU (`taskset -c 0`), 12.16,
    12.21 and 12.24 s (median 12.21); the whole `errors` binary 3.29 s.
  - **The suite** (part 3, at `b35ad61b`): `1381 1 8` (24), `2 0 0` (22)
    and `1639 0 1` (74): `3022 1 9 120`, ten tests and one binary
    (`errors`) more than the base, the IPv6 test the one failure; `SH` 73
    passed, 3 ignored, 162 s. Both Clippy commands, `cargo fmt`, `cargo
    doc` under `-D warnings` (7 s), `nova fmt --check` over `std`,
    `examples` and `selfhost`: clean. The playground for wasm32
    (`--profile playground`) and its wasm32 Clippy: clean; its module
    2,370,983 bytes raw, 733,800 gzipped (`build.mjs` without
    `--wasm-opt`: binaryen is not here); `node tests/playground/node.mjs`
    passed on the new `type_error.txt` (Node 22.23.5); beyond the spec,
    `tests/browser/playground.mjs` passed too with the machine's
    Playwright 1.63.0 and its Chromium, nothing installed (102 runs, 27.95
    s; CI pins 1.56.1). Rust 1.78's check of the workspace under `-D
    warnings`: clean (32 s in part 1; 3 s from its cache in part 3).
    `Cargo.lock` unchanged.
  - **The mutants** (spec §5; decision 34): part 3's, by `mutants71.py`,
    26 forms of the spec's twenty (its 10, 11, 14, 17 and 19 in parts) and
    a probe beyond them, 19c, a code with no page on `NO_EXAMPLE`, which
    passed: fixed in `b35ad61b` (§3.5.4's "the list may hold only scanned
    codes whose pages have none"), then all 27 re-run on the final tree,
    each caught as expected, the tree clean after each, 0.2 to 27.8 s each
    (`$P/proto67b/p3/mutants.txt`).
  - **The network cut** (spec §6 item 8; mutant 21): `unshare -rn`, a
    namespace whose `/proc/net/dev` lists `lo` alone, a connect to
    192.0.2.1:443 failing at once (`ENETUNREACH`, 0.0001 s); the `errors`
    binary inside it 2 passed, 3.37 s; mutant 21 (a binary route without
    `NOVA_INDEX`) inside it, exit 101 in 3 s, the examples test failing on
    seven lines, each an `index` or `package` example, "cannot reach the
    index at" the default address, "Network is unreachable (os error
    101)"; never run with the network up.
- **The split** (decision 23): a local branch, `split/6-7b-p`, from
  `fa4acd56`, one commit a patch, thirteen patches: Task 1 `f73eccf3`
  (`t1-tests`) and `535c8c5b` (`t1-code`); Task 2 `f60058da` (`t2-tests`)
  and `0a38e005` (`t2-code`); Task 3 `001cfc3d` (`t3-tests`) and `635393dd`
  (`t3-code`); Task 4 `0c7da51f` (`t4-tests`); Tasks 5 to 9 `7e145c27`,
  `ad2ee3d0`, `b5204c30`, `cfcacadc` and `4a5376c0` (`t5-docs` to
  `t9-docs`); Task 10 `41979b36` (`t10-records`), its tree `99db5db2`, the
  prototype's. Tasks 3 to 10's commits are the re-cut of 2026-12-21
  (decision 17): `t3-tests` gained the smoke test's change (+9 -1), and
  the commits it replaced, `912dc004`, `12859d57`, `28d7ef65`, `d1d6a010`,
  `6b5d9bf9`, `b472321b`, `a5d414e6` and `d3b53daa`, each differ from
  their new ones by that change alone; `53e2e544` (`t10-records`, itself
  cut from `f7513448` after `697b1bf8` and `191cdd60`) by that and ADR
  0071's five lines. Then `t10-records` was cut once more the same day,
  `41979b36` for `c0574ae9` (the old patch kept as
  `t10-records.c0574ae9.patch.old`; thirteen `OK`), ADR 0071 §13's four
  lines on the two routes alone, the line counts unchanged.
  Every patch applies with plain `git apply`, in order, on `fa4acd56`,
  printing nothing (`$P/split67b/patches/SHA256SUMS.txt`, thirteen `OK`);
  7,250 lines in all (7,223 before the re-cut: `t3-tests` 128 lines for
  106, `t10-records` 694 for 689); no added line holds a CR, trailing
  whitespace or a backslash-u escape (`$P/split67b/textchk.log`, on the
  patches before the re-cut; the two new ones read so by this plan's fix
  pass, their blank context lines and non-ASCII characters as before).
  The lock `b21f30d1...` at `fa4acd56` and at the tip.
- **The reds and the greens,** at each commit of the split, detached, on
  2026-12-20 (`$P/split67b/runs/`; decision 24), from Task 3 on at the
  commits before the re-cut, named here as run: their trees differ from
  the split's now by the smoke test alone (and Task 10's by ADR 0071's
  five lines), which no cargo command reads:
  - **Task 1's tests** `f73eccf3`: `cargo test --workspace --no-run` exit
    101, "could not compile `nova-doc` (lib test) due to 10 previous
    errors", five E0422 (`Example`) and five E0599 (`Block::Example`);
    `doc_test` 17 passed, 1 failed,
    `an_error_example_block_is_neither_run_nor_warned`, its stderr
    "warning: src/lib.nova:11: unknown word `error=E0010` in a code
    block's info string; the block runs as a plain test". **Its code**
    `535c8c5b`: `nova-doc`'s units 69 passed; `doc_test` 18.
  - **Task 2's tests** `f60058da`: the build red by E0425, `code_url`, in
    `nova-diagnostics`' units (2) and `run_tests.rs` (1). With
    `code_url`'s hunk alone (a throwaway): `nova-diagnostics`' units 23
    passed, 2 failed, `the_renderer_ends_each_diagnostic_with_its_link` and
    `the_renderer_prints_each_fix_as_a_help_line_after_the_notes`;
    `a_code_s_url_is_its_page_on_the_site` and
    `a_diagnostic_with_no_code_has_no_link` passed. **Its code**
    `0a38e005`: the units 25; `check_reports_type_errors_with_code` 1;
    `doc_test` 18; the playground's comparison green; with the two exact
    texts as before (a throwaway): `doc_test`'s
    `a_compile_error_in_an_example_points_at_its_doc_line` and
    `the_same_as_nova_driver`'s
    `every_example_is_compiled_as_nova_compiles_it` red, each left with
    `│` and `= see …` at its gutter.
  - **Task 3's tests** `912dc004`: the build red by E0425,
    `convert::code_description`, in `nova-lsp`'s units (2); `lsp` 19
    passed, 19 failed, 1 ignored (each failure `codes`' assertion, left
    `Null`); `lsp_fixes` 15 passed, 1 failed, `make_mutable_at_a_cursor`,
    left `Null`, right E0060's page. The smoke test's change runs on no
    machine here (it needs VS Code): its red and green are CI's VS Code
    extension job's alone (decision 24). **Its code** `12859d57`: the units 37,
    `lsp` 38 and 1 ignored, `lsp_fixes` 16; `S` `1381 1 8` (24), `2 0 0`
    (22) and `1635 0 1` (73): `3018 1 9 119`; `SH` 73 passed, 3 ignored,
    157.17 s.
  - **Task 4** `28d7ef65`: the build clean; `security` 22 passed; `errors`
    2 passed, 0.11 s, on no page (vacuous); with `NOT_YET` emptied (a
    throwaway), rule 1 names 75 codes, the research's 75 exactly.
  - **Tasks 5 to 9:** each red at its block's parent with the block's
    `security.rs` alone (a throwaway), rule 1 naming exactly the codes of
    the pages the block adds, 13, 20 (E0088, retired, aside), 18 (E0091
    among them), 7 and 17; then each green, `security` 22 and `errors` 2
    (0.77, 1.70, 2.53, 2.73 and 3.22 s). At Task 5, with `LINKED_TO_COME`
    emptied (a throwaway), the shape test red, "docs/errors/E0001.md:
    line 31: the link `E0092.md` names no page here". At Task 9 `S`
    `3022 1 9 120` (`1381 1 8` (24), `2 0 0` (22), `1639 0 1` (74)) and
    `SH` 73, 3, 158 s.
  - **Task 10** `f7513448`, as first cut: the checks clean; `S` `3022 1 9
    120` (111 and 234 s for the first and third runs); `SH` 73, 3, 158 s;
    Rust 1.78 `exit 0` (3.6 s, from its cache); the wasm32 Clippy clean;
    `cargo doc -D warnings` `exit 0`, 7 s, no warning; the playground
    built for wasm32 and `node.mjs` passed; `recchk: ok` (569 lines, 8 date
    placeholders, the split's form), `cites: ok 10, paths 22`, `thai: ok
    14`, `redate: ok 8 places, 6 history`, the file rule `ok 100 files`.
    Its cuts again, `1c9f6fe8` then `53e2e544`, change ADR 0071's one
    citation and one sentence of its §13, checked by
    the main session (`cites: ok 10, paths 22`, `recchk: ok`, `thai: ok`,
    `redate: ok`); and `c0574ae9` (2026-12-21), ADR 0071 §9's sentence on
    the smoke test and §13's on the two routes, 477 lines: `recchk: ok`,
    `cites: ok 10, paths 23` (the smoke test's path the new one), `thai: ok
    14`, `redate: ok 8 places, 6 history`, and the file rule as it then
    stood `FAILED (1)`, the smoke test outside it, which this plan's
    `diffrule71.py` now holds (`ok 101 files`; decision 40); and
    `41979b36` (2026-12-21), §13's four lines on the two routes again,
    ADR 0071 still 477 lines: `recchk: ok`, `cites: ok 10, paths 23`,
    `thai: ok 14`, `redate: ok 8 places, 6 history`, `diffrule: ok 101
    files` (the main session's).
  - Every code and records commit's checks: `cargo fmt` clean, both Clippy
    commands clean, the lock `b21f30d1...`, no `.snap.new`; at a tests
    commit the first Clippy command fails, by the same compile errors as
    the build (Task 1, 2 and 3's tests blocks), which is why a task is
    committed after both its blocks (decision 22).
  - The split's lowest disk reading 7,856 MiB (its start, before the
    prototype's temporary files were cleared), and 8,358 to 8,362 MiB
    right after each third run of `S`; this machine read 10,541 MiB on
    2026-12-20 as this plan was written, the replay's lowest 8,065 MiB,
    right after `S`'s third run in Task 11, and 9,918 MiB on 2026-12-21
    (the first fact-check's reading; that day's readings ran from 9,903
    to 9,918; decision 31).
- **The rehearsal and the replay** (decision 26), this plan's text, its
  patches inlined (`$P/plan67b/plan-inlined.md` as it was then, kept as
  `plan-inlined.pre-replay.md`, the text the replay's `96eaa8d0` committed;
  decision 26 says what changed since), followed on a local branch from
  `fa4acd56`, `replay/6-7b`, in place of this plan's branch, the rehearsal
  before it in detached worktrees (removed after; no build there):
  - **The rehearsal,** two runs on 2026-12-20
    (`$P/plan67b/rehearsal-same.log` and `$P/plan67b/rehearsal-turn.log`,
    the tools in `$P/plan67b/rehearsal/`): 158 of the plan's commands and 27
    of the rehearsal's own, each checked against the plan's text, the 13
    blocks each used once, in order, Task 2's in its three `--include`
    steps, every `patch_block` silent. Every day 2026-12-20: the plan's
    commit and its heading on that day; Tasks 1 to 9's trees `535c8c5b`'s to
    `d3b53daa`'s exactly, `docs/superpowers` aside; Task 10's `53e2e544`'s
    but for the eight dated lines, 2026-12-20 (the split before the
    re-cut). Across a turned day: the
    plan's heading dated at 23:59 on 2026-12-20 and committed after
    midnight, the count `0` and the two days apart, set right by the step
    before Task 0's turned-day commands (the heading 2026-12-21, `1`, then
    the commit's day twice); Task 10's records dated and checked at 23:58
    and 23:59 and committed at 00:00:30, `redate: FAILED`, then Step 5's
    turned-day commands as written: `redate: ok 8 places, 6 history`, seven
    `M`, the amended commit, `redate: ok`, `recchk: ok` and ` 7 files
    changed, 8 insertions(+), 8 deletions(-)`, the eight lines 2026-12-21.
    Each run's last line `treecheck: ok`; both printed findings 1 and 2.
  - **The replay's commits:** `replay/6-7b`, made by `git branch replay/6-7b
    fa4acd56` and then checked out; the plan's `96eaa8d0` at 13:23:09 UTC on
    2026-12-20, its heading `## Amendment (2026-12-20)`, count `1`; Tasks 1
    to 10 the same day: `a769a8c6`, `80241b47`, `e62c6477`, `4977373e`,
    `00b66b7b`, `86a5329d`, `af735935`, `3a3b0ad6`, `5790273a` and
    `ce6da595` (14:01:31 UTC), no amend. Each tree its split commit's
    outside `docs/superpowers`, `git diff --stat` empty, Task 10's but for
    the eight placeholders, written 2026-12-20, its commit's day (decision
    27); the split's commits as they were before the re-cut.
  - **Every red and green** as the tasks give them, on this machine, each
    step's figures and times in its Expected ("The replay printed"): `S`
    `3012 1 9 119` at Task 0, `3018 1 9 119` at Task 3 and `3022 1 9 120` at
    Tasks 9 and 11, the IPv6 test the one failure; `SH` 73 passed and 3
    ignored, 165.97 to 175.53 s; Tasks 1 to 3's build reds and runtime reds
    line for line; Tasks 4 to 9's rule 1 naming exactly 75, 13, 20, 18, 7
    and 17 codes, and Task 5's link red; every check clean, the file rule's
    figures each task's; no test or code differed, and no task stopped. The
    lowest disk reading 8,065 MiB (Task 11, right after `S`'s third run).
  - **Task 11, Steps 1 to 8,** at `ce6da595` on 2026-12-20, under
    `RUST_BACKTRACE=1`: `S` `3022 1 9 120`, `stack backtrace` `1`; `SH` 73,
    3, 166.68 s; the check, fmt, both Clippy commands, the wasm32 Clippy,
    `cargo doc` with warnings denied and `nova fmt` clean; the file rule `ok
    100 files`; the playground 2,370,983 bytes raw and 733,800 gzipped,
    `node.mjs` `exit 0`, `type_error 49.3 ms`; Rust 1.78 offline `exit 0`,
    21.91 s cold; the records' checks ok; the 27 mutants `27 27 27`, 0.1 to
    29.2 s each, the tree clean after each; the cut proven by the replay
    first (interfaces `lo`, 192.0.2.1:443 and 127.0.0.1:443 `ENETUNREACH`),
    then `errors-final` 2 passed inside it, 3.39 s, and mutant 21's binary
    red there on its seven lines; ` 100 files changed, 6062 insertions(+),
    20 deletions(-)`, `check 0`, the eight dated lines and `11`. Steps 9 to
    13 and Task 12 are the main session's and the user's, and were not
    replayed.
  - **Since the replay,** the split was cut again (2026-12-21, decision
    17): the trees the replay made differ from the split's commits now by
    the smoke test's change alone (Tasks 3 to 9) and by it and ADR 0071's
    §9 and §13 (nine lines in, four out; Task 10). No cargo command,
    `nova fmt`, the playground or a test reads either file, so every red,
    green, count and time of a run stands; what counts files or lines is
    the new split's in each step (the file rule's lines, Task 3's `git
    status`, the tree's count, `recchk`'s and `cites`' figures, Task 3's
    and Task 10's commits), the replay's kept as the replay's. This plan's
    fix passes found nothing that needs the replay run again.
  - **What it found,** four points, this plan's text and one script, none
    the code, each fixed here (decision 26): `recchk`'s count with the
    message, 572 (finding 1); the tree's count, 6,062, ADR 0071 being 472
    lines (finding 2; 577, 6,076 and 477 since the re-cut); the playground's
    line cut at 40 characters (finding 3); and `netcut.sh`, whose proof
    neither stopped it before mutant 21 nor tried the loopback (finding 4).
- **What the checks leave standing,** each handed on: Windows and macOS
  (the examples test's 148 examples there, `nova run`'s E0902 and its fix,
  `target=wasm`, the local index's `nova publish`, and their times; spec
  §9 risk 5); the MSRV job's wasm32 check of the playground (1.78 has no
  wasm32 target here); the Playground job's `wasm-opt` and its pinned
  Playwright; the VS Code extension's smoke test, which now reads the code
  as the client gives it with `codeDescription`, `{ value, target }`
  (type-checked by the main session with `tsc` 6.0.2 against
  `@types/vscode` 1.91.0, the lock's; the lock pins typescript 5.9.3, so
  CI's `npm run compile` is its first check at that version; not run: it
  needs VS Code), and how VS Code draws
  that link (not run); and whether each page is true, which is the
  review's alone (R18).

## Global Constraints

- **The workspace's minimum Rust stays 1.78,** edition 2021. CI's MSRV job
  runs `cargo check --locked --workspace` under `RUSTUP_TOOLCHAIN=1.78.0`
  with `RUSTFLAGS=-D warnings`, which checks the libraries and binaries, not
  the tests. **Here that toolchain is named `1.78`,** and every command
  names it so, `RUSTUP_TOOLCHAIN=1.78`: the name `1.78.0` makes rustup
  install a toolchain from the network, as it did in 6.5b's and 6.6's
  prototypes (6.6's ruling (ab)), and the env file's `RUSTUP_AUTO_INSTALL=0`
  makes such a slip fail, "not installed", instead. The libraries' new code
  uses `bool::then`, inline format arguments and `Option`'s `?`, all older
  than 1.78; the tests use `std::thread::scope` (1.63) and
  `available_parallelism` (1.59), `let ... else` and `is_some_and` (both
  before 1.78), and no `LazyLock` (1.80) or `Option::is_none_or` (1.82)
  (spec §4). Rust 1.78's check ran clean in part 1 (32 s) and from its cache
  in part 3 and at the split's last commit (3 and 3.6 s); Task 11 runs it
  at the last commit, offline, in a target of its own.
- **No dependency or lock change.** No manifest changes; `Cargo.lock`'s
  sha256 is `b21f30d13219b7313eed2c08d60796d84afaffa8b292b7d70fc5ccc1813043d7`
  at `fa4acd56` (`git show fa4acd56:Cargo.lock | sha256sum`) and stays so to
  the end. Every cargo command passes `--locked`, so none can rewrite it;
  each task checks the sha256 after its blocks, and Task 11 checks that no
  manifest, lock or workflow line differs from `7931762d`. If a step seems
  to need a dependency, a lock line, a tool or an action, stop that task
  and ask the user, through the main session.
- **No network in any step.** Nothing here installs, fetches or updates:
  no `cargo update`, `cargo fetch`, `cargo install`, `rustup` download, npm
  install, Playwright or binaryen install, or `nova login`; the env file
  exports `CARGO_NET_OFFLINE=true`, so no cargo command reaches the network,
  Task 11's Rust 1.78 check among them, every crate of the lock being in
  cargo's cache here (the prototype's and the split's runs). **Every `nova`
  run that could sync with an index has a local `NOVA_INDEX` and a fresh
  `NOVA_HOME`:** `nova check` of a project with a registry dependency
  syncs with the index first, and a `NOVA_INDEX` unset or empty names the
  default one on GitHub (`crates/nova-index/src/location.rs:6`,
  `Index::from_setting`); the research's one slip did just that (decision
  20). The examples test sets both on every binary run, the local index's
  `nova publish` among them (spec §3.5.4, R9, R21). The env file unsets
  `NOVA_INDEX`, so that the test binaries inherit none (mutant 21 is a
  route without it), and sets `NOVA_HOME` to `$P/exec67b/home`: so a run
  by hand with the env file alone would sync with the default index.
  **One rule for every run of `nova` by hand,** the executor's and each
  reviewer's alike: through the env file's `NV`, which, for that one
  command and before it starts, sets `NOVA_INDEX` to
  `$P/exec67b/index-empty`, a local empty directory, and `NOVA_HOME` to a
  fresh directory, `$P/exec67b/nv-home` (a fixed name, removed and made
  again), or `$P/exec67b/nv-home-R`, `-A` or `-B` for a reviewer whose
  shell sets `NVTAG` to its letter (Task 11, Step 9: three reviewers run
  at once, each with a home of its own), as in `NV ./target/debug/nova
  fmt --check std examples selfhost`; a sync against the empty index fails
  on this machine instead of reaching GitHub. Its home's path starts with
  `"${P:?}"`, so with `P` unset `NV` stops before it removes anything.
  Never a bare `nova` or `./target/debug/nova`, and never `NOVA_INDEX`
  exported in a shell that runs cargo (the tests and mutant 21 need it
  unset). This plan runs `nova` by hand only as `nova fmt --check`,
  which reads files; a reviewer who runs a page's example uses `NV` too
  (Task 11, Step 9).
  The only network use while this plan is executed is the main session's
  GitHub steps (the push, the pull request, CI, the merge; decision 33),
  each on the user's word. Before it, the research made one request (the
  spec's amendment, item 18), and the main session fetched two tarballs
  from registry.npmjs.org on 2026-12-21 to read them, never installed in
  the repository (item 19).
- **Tests never touch the internet.** The new tests read files (the
  crates' sources, `docs/errors/`) and run `nova` against the test's own
  local index and home; mutant 21, the one form that would reach the
  default index, runs only inside the network cut, once `netcut.sh` has
  proven it (Task 11, decision 34).
  The suite's other tests are 6.7a's, as 6.7a left them.
- **The disk: keep `df -m /` at 6,451 MiB or more at every reading,** so
  that no build comes near 6,144 MiB (6 GiB), the floor 5.6a's and 5.6c's
  plans set for this machine. `cleantmp` (the env file's) removes the
  tests' fixed directories under `TMPDIR` before each of `S`'s three runs,
  before `SH` and before each examples run; the disk check (Conventions)
  runs before every build and run and right after each of `S`'s runs and
  each `SH`. **Before `S`'s third run it must read at least 9,000 MiB**
  (6.5a's decision 34; that run takes about 2,280 MiB while it runs, the
  split's 10,639 before and 8,358 right after): under it, first `rm -rf
  "${P:?}/exec67b/msrv-target"` if it is there, then the check again;
  still under 9,000, stop and ask the main session. **Any reading under
  6,451 MiB,** before or after anything, is a stop: `cleantmp`, the reading
  in the ledger, and the main session asks the user. Never `cargo clean`,
  and never remove what `target/` holds: `target/debug/deps` keeps stale
  artifacts of earlier builds (the prototype's part 1 counted about 35
  GiB, from builds under other `RUSTFLAGS` and toolchains), and this plan
  leaves them; a smaller disk is the user's to free. The split read 7,856
  MiB at its start and 8,358 at its lowest after a third run; this machine
  read 10,541 MiB on 2026-12-20 and 9,918 on 2026-12-21 (that day's
  readings ran from 9,903 to 9,918), and the replay's lowest was 8,065,
  right after `S`'s third run in Task 11 (decision 31).
- **The process limit.** Every test, mutant and suite runs under the cap of
  the Conventions (600 tasks, the pids control group `nova-limit`); the
  examples test's threads, one per CPU, and its binary runs, one at a time
  a thread, are within it, as the prototype and the split ran it.
- **The toolchains here,** and nothing new: Rust 1.97.0 (stable, from
  `rust-toolchain.toml`) with the `wasm32-unknown-unknown` target, and 1.78
  (`x86_64` alone, no wasm32 target, so the MSRV job's wasm32 check is CI's
  alone); Node 22, which `S` requires (`NOVA_REQUIRE_NODE=1`) and the
  playground's page needs; Python 3, its standard library alone; `unshare`
  (util-linux), for the network cut. No rustup target or toolchain is
  added, no npm package is installed, and no clang command runs (decision
  40).
- **Host builds select the whole workspace,** `--workspace`, with `--test
  NAME`, `--lib` or `--doc` to narrow it, never `-p`, but these, each as
  the split or CI ran it: `cargo test --locked -p nova-doc --lib`, `-p
  nova-diagnostics --lib` and `-p nova-lsp --lib` (a library's units
  alone, Tasks 1 to 3, as the split's runs; the mutants' `test` runs too);
  the mutants' `cargo check --locked -p nova-typeck --lib` and `cargo doc
  --locked -p nova-diagnostics --no-deps`; `cargo build --locked -p
  nova-cli --bin nova` (the mutants' `errs` runs); and the Playground job's
  two commands, `cargo build --locked -p nova-playground --profile
  playground --target wasm32-unknown-unknown` and its wasm32 Clippy, as
  `ci.yml` writes them. `cargo fmt --all` is written as CI writes it, and
  the Clippy commands as CI writes them with `--workspace` added.
- **insta writes nothing here.** No snapshot changes in 6.7b (no
  diagnostic is in a snapshot, spec §2.6); the env file unsets `CI`,
  `TF_BUILD` and every `INSTA_` variable insta reads, so no run updates
  one. Each task's checks count the `.snap.new` files, `0`.
- **`RUST_BACKTRACE` is `0` in every shell here** (Conventions), and `1`
  for Task 11's runs at the last commit, as CI's workflow sets it for every
  job.
- **Work in one tree.** Never build in another worktree, and never run two
  suites, or a suite and `SH`, or a suite and the mutants, at once: the
  tests' fixed directories (the examples' `nova-errors-*` among them) are
  shared.
- **The file rule** (decision 40): the pull request changes only the
  files spec §3 to §8 name: the six source files of the link, the block
  kind and the language server; the six test files of §3.5.1, and the VS
  Code extension's smoke test, `tools/vscode-nova/test/suite/smoke.test.ts`
  (the amendment's item 19); `tools/playground/examples/type_error.txt`;
  `docs/errors/README.md` and
  one page a code, 76, none of the five catalog-only codes (M5); the ten
  records; and `docs/superpowers/`, the spec's amendment and this plan.
  `diffrule71.py` (Task 0) holds it at every task.
- **The plan's removals, each by a literal path or a `"${VAR:?}"` one:**
  `cleantmp`'s `find "${TMPDIR:?}" ...` (the env file, and `invred.sh` and
  `netcut.sh`, which run it themselves); Rust 1.78's target,
  `"${P:?}/exec67b/msrv-target"`, removed by the step that made it (Task
  11); the playground's page directory, `"${P:?}/exec67b/playground"`,
  before `build.mjs` writes it (Task 11) and the mutants' own
  (`$P/exec67b/mut/playground-page`, by `mutants71.py`);
  `netcut.sh`'s two old binaries, `"${OUT:?}/errors-final"` and
  `"${OUT:?}/errors-mutant21"`, before it builds them again; and `NV`'s
  home, `"${P:?}/exec67b/nv-home${NVTAG:+-$NVTAG}"` (the env file), before
  each command it runs, made again at once. Nothing else is removed, and
  nothing under `$P/proto67b/`, `$P/split67b/`, `$P/r67b/`,
  `$P/s67b/` or `$P/plan67b/` is written or removed. No prototype commit
  is read by a step: every throwaway takes its text from this plan's
  blocks or from this branch's own commits (decisions 24 and 34).
- **Never use the Write or Edit tool for text that holds a backslash-u
  escape,** a backslash and `u` followed by four hex digits or by a code in
  braces: they decode the escape into the character. None of this plan's
  blocks or scripts holds one (`thai71.py` writes its Thai range as its
  characters, as 6.7a's `thai70.py` did); copy the blocks by
  `patch_block`, from the committed plan, and never retype a block or edit
  this plan with those tools.
- **No patch adds a CR, a NUL or trailing whitespace,** and none ends a
  file with a blank line, so `git apply` prints nothing.
- **Nothing writes into the repository but this plan's commit** (the step
  before Task 0: the plan and the spec's amendment), **the patches** (each
  whole by `patch_block`, or Task 2's code block in three `git apply`
  steps), **`redate.sh` (Task 10), the throwaways** of `invred.sh` (one
  test file at a time, copied aside first and restored from the copy,
  checked by `cmp`), **the mutants' script,** whose `--build` writes
  `security.rs`' `NOT_YET` form for a build and whose mutants each edit
  files for the length of a run, each restored with `git checkout --`, the
  tree checked clean before and after, **`netcut.sh`** (mutant 21's one
  line, for a build, restored with `git checkout --`), **and the fixes of
  Task 11: the review's, and what this pull request's CI calls for, on the
  user's word,** each committed as its step says.
- **The records' rule** (the spec's header): every record names `main`'s
  commits only, by 8 characters; pull requests as `<owner>/nova#N`; no
  `proto/` or `split/` branch or commit, no local or scratch path, no
  person's name or email, no model identifier; no record names a CI run of
  its own pull request; the user's words quoted as given, in Thai. The
  records name `7931762d` and `4fe11d55`; Task 10's checks hold the rule.
- **Push and open the pull request on the user's word only.** Task 11 stops
  before any push, and the main session asks the user. **After the push,
  nothing is amended or force-pushed without the user's word.**
- **Merge by rebase, on the user's word only,** pinned to the head (`sha`,
  the full 40 hex digits), after checking that `main` has not moved
  (`7931762d`). Never enable auto-merge. Nothing is published, no tag is
  made, and the site is not deployed (6.8's).
- **The main session, not a subagent, does every GitHub action and asks the
  user each question:** how to execute this plan (the step before Task 0),
  what Windows and macOS report (spec §4), a rerun of a job GitHub
  cancelled with no runner, the push and the pull request, and the merge
  (Task 11). It pushes and fetches with git (`git push -u origin
  claude/loving-archimedes-frtf5q-67b`, `git fetch origin main`, each retried
  with backoff on a network error) and does everything else with `gh api`
  REST: GraphQL is refused, so `gh pr`, `gh issue` and the other porcelain
  fail, and none is used. A push, fetch or write refused by a permission or
  safety rule, or by the proxy (an HTTP 403 on a write), stops that action:
  the main session tells the user and never works around it. A helper agent
  that reads CI's logs is read-only and writes nothing to GitHub.
- **This machine is Linux.** macOS and Windows results come from CI; what
  differs there is reasoned from the code (Review Focus 9).

## Conventions

- **Scratch directory:** `$P` is the session's scratch directory, outside
  the repository, exported by the env file below: the plan's scripts read
  it from the environment.
- **The executor's directory:** `$P/exec67b/`. Every script this plan
  writes, every commit's message, every output and every log goes there:
  the mutants' `mut/`, the network cut's `netcut/`, the playground's page
  `playground/`, the temporary files' `tmp/`, the fresh `home/`, the empty
  index `index-empty/` and the homes of `NV`'s runs, `nv-home/` (the
  executor's) and `nv-home-R/`, `nv-home-A/` and `nv-home-B/` (the three
  reviewers', Task 11, Step 9), the disk
  checks' `logs/df.log`, CI's summaries `ci-<run>.txt` and their logs
  `ci/`. Two things are kept outside it: the ledger, `$P/ledger-67b.md`,
  and the env file, `$P/env67b-exec.sh`. `$P/r67b/` (the research),
  `$P/s67b/` (the spec's drafts), `$P/proto67b/` (the prototype),
  `$P/split67b/` (the split) and `$P/plan67b/` (this plan's drafts) hold
  the evidence this plan cites, and `$P/s65-answers.md` the main session's
  record of the user's answers, which `thai71.py` reads: nothing here
  writes into them.
- **The ledger:** `$P/ledger-67b.md`. Every ruling made while executing
  goes there, with its cost if wrong; so do each task's figures, and each
  of the user's words in the step before Task 0, Task 11 and Task 12, in
  their words.
- **The env file:** `$P/env67b-exec.sh`, sourced at the start of every tool
  call (`source "$P/env67b-exec.sh"`): each tool call is a fresh shell. Its
  text, with `P` the scratch directory's path and the repository's own
  (the prototype's `$P/env67b.sh` with `exec67b` for `proto67b`, its disk
  log under `logs/`, `NOVA_INDEX` unset, this plan's `PLAN`, `block`
  and `patch_block`, as 6.7a's `$P/env67-exec.sh` has them, and `NV`, the
  one way to run `nova` by hand, Global Constraints):

  ```sh
  # Phase 6.7b execution shell setup: the plan's Conventions (root, cgroup v1), with PLAN the committed plan.
  P=<the scratch directory>; export P; cd <the repository>
  CG=/sys/fs/cgroup/pids/nova-limit; mkdir -p "$CG" && echo 600 > "$CG/pids.max" && echo $$ > "$CG/cgroup.procs"
  grep -q nova-limit /proc/self/cgroup || { echo "NOT IN nova-limit: stop"; return 1 2>/dev/null || exit 1; }
  mkdir -p "$P/exec67b/logs" "$P/exec67b/tmp" "$P/exec67b/home"
  export CARGO_INCREMENTAL=0 NO_COLOR=1 RUST_BACKTRACE=0 NOVA_HOME="$P/exec67b/home" CARGO_NET_OFFLINE=true RUSTUP_AUTO_INSTALL=0
  export PYTHONUTF8=1 GIT_PAGER=cat TMPDIR="$P/exec67b/tmp"
  unset NOVA_RUNTIME_LIB NOVA_REQUIRE_NODE NOVA_REQUIRE_CLANG NOVA_CLANG NOVA_EMBED_RUNTIME CARGO_PROFILE_DEV_OPT_LEVEL RUSTFLAGS RUSTDOCFLAGS
  unset NOVA_TEST_TLS_ROOTS NOVA_TEST_LOOPBACK_ONLY NOVA_FUZZ NOVA_SELFHOST_FUZZ NOVA_GC_STRESS RUSTUP_TOOLCHAIN NOVA_INDEX
  unset CI TF_BUILD INSTA_UPDATE INSTA_FORCE_UPDATE INSTA_FORCE_UPDATE_SNAPSHOTS INSTA_FORCE_PASS INSTA_REQUIRE_FULL_MATCH INSTA_OUTPUT
  unset INSTA_WORKSPACE_ROOT INSTA_PENDING_DIR INSTA_GLOB_FAIL_FAST INSTA_GLOB_FILTER INSTA_TEST_RUNNER INSTA_TEST_RUNNER_FALLBACK
  unset INSTA_SNAPSHOT_REFERENCES_FILE INSTA_WARNINGS_FILE INSTA_DIFF_TOOL INSTA_CARGO_INSTA INSTA_YAML_BLOCK_STYLE
  export PLAN=docs/superpowers/plans/2026-12-20-phase-6-7b-the-error-index.md
  SH() { cargo test --locked --workspace --test selfhost -- "$@"; }
  S() { NOVA_REQUIRE_NODE=1 cargo test --locked --workspace --no-fail-fast "$@"; }
  NV() { local h="${P:?}/exec67b/nv-home${NVTAG:+-$NVTAG}"; rm -rf -- "${h:?}"; mkdir -p "$P/exec67b/index-empty" "$h" && NOVA_INDEX="$P/exec67b/index-empty" NOVA_HOME="$h" "$@"; }
  cleantmp() { find "${TMPDIR:?}" -mindepth 1 -maxdepth 1 -exec rm -rf {} +; }
  dfchk() { { echo "$1"; df -m / | tail -1; } >> "$P/exec67b/logs/df.log"; tail -n 1 "$P/exec67b/logs/df.log"; }
  block() {
    awk -v name="$1" '
      $0 == "<!-- patch " name " -->" { grab = 1; next }
      grab && /^````diff$/ { inside = 1; next }
      inside && /^````$/ { exit }
      inside { print }
    ' "$PLAN" > "$P/exec67b/$1.patch"
  }
  patch_block() {
    block "$1" && git apply --check "$P/exec67b/$1.patch" && git apply "$P/exec67b/$1.patch"
  }
  ```

  So `S` runs the whole suite without `selfhost.rs`, as the Test job runs
  it; `SH` runs `selfhost.rs`, as the Selfhost job does; `cleantmp` removes
  the tests' fixed directories and files under `TMPDIR` (the examples'
  `nova-errors-*` among them; nothing else is kept there); `dfchk LABEL`
  is the disk check (below); `block NAME` writes a block of this plan to
  `$P/exec67b/NAME.patch`, and `patch_block NAME` applies it with plain
  `git apply`. `TMPDIR` keeps every temporary file, the examples'
  directories and local index among them, under `$P/exec67b/`;
  `NOVA_HOME` keeps a stray run off `~/.nova`; `NOVA_INDEX` is unset so
  that the test binaries inherit none, the tests setting their own and
  mutant 21 being a route without it, which for a run by hand would mean
  the default index on GitHub (`crates/nova-index/src/location.rs:6`); so
  `NV CMD...` runs `CMD` with `NOVA_INDEX` the empty local directory
  `$P/exec67b/index-empty` and `NOVA_HOME` `$P/exec67b/nv-home`, or
  `$P/exec67b/nv-home-$NVTAG` when the shell sets `NVTAG` (each of Task
  11's three reviewers its own, `R`, `A` or `B`, so that reviewers
  running at once never remove each other's home), made afresh, for that
  command alone, and every run of `nova` by hand goes through it (Global
  Constraints); its `${P:?}` stops it, removing nothing, in a shell where
  `P` is unset or empty;
  `CARGO_NET_OFFLINE` keeps cargo off the network; `RUSTUP_AUTO_INSTALL=0`
  keeps rustup from installing a toolchain a command names that is not
  here, which then fails, "not installed"; `RUSTDOCFLAGS` is unset so that
  only the commands that set it deny rustdoc's warnings; `PLAN` is
  exported, so a script started from the shell reads it.
- **The process limit.** The env file joins the pids control group
  `nova-limit` (root, cgroup v1, as the prototype and the split ran)
  capped at 600 tasks, threads as well as processes, and stops if the shell
  is not in it. The 5.6a plan's Conventions
  (`docs/superpowers/plans/2026-11-22-phase-5-6a-the-bootstrap-gate.md`)
  give the forms for cgroup v2 and for a user other than root. A container
  that restarts loses the group: the env file makes it again. `unshare
  -rn` (Task 11) keeps the group: a namespace's processes stay in it.
- **The disk check,** logged, one line, its label naming the task, the step
  and what comes next: `dfchk "Task 2 Step 6, before the check"`. It prints
  the line just logged; its fourth field is the MiB free. It runs before
  every build (`cargo build`, `cargo test`, `cargo check`, `cargo clippy`,
  `cargo doc`; a `cargo build --locked --workspace` and the `cargo test
  --locked --workspace --no-run` that follows it at once take one reading,
  before the pair; `invred.sh`, `netcut.sh` and the mutants' script log
  their own) and before each of `S`'s three runs and `SH`, each after
  `cleantmp`; and again right after each of `S`'s runs and each `SH`.
  Every reading must be at least 6,451 MiB, and before `S`'s third run at
  least 9,000 (Global Constraints).
- **Commits.** Each task's message is written to
  `$P/exec67b/msg-67b-<task>.txt` by its here-document: the subject the
  task names (spec §7's), a blank line, and these two trailer lines,
  exactly:

  ```
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
  ```

  Then `git add -A`; `git status --short` lists only the task's files; and
  `git commit -F "$P/exec67b/msg-67b-<task>.txt"`. **A task with a tests
  block and a code block makes one commit, after both** (Tasks 1, 2 and 3;
  decision 22); the split's commits are one a patch so that each can be
  applied and checked, and `main`'s history keeps one green commit a task.
  Every commit of this plan ends with those two lines: the plan's own, each
  task's and the fixes' (Task 11). The pull request's body ends as Task 11
  gives it. No model's name or identifier goes in any artifact but those
  two trailer lines, wherever this plan writes them (each commit's message,
  the here-document that writes it, the block above, and the records'
  check's list of the two lines it skips in the message it reads, Task
  10), and the pull request body's last three lines, its attribution (Task
  11): no other line of a commit, file, pull request, comment or the
  ledger names one.
- **Timeouts, and nothing in the background.**
  - **A tool's timeout is in milliseconds:** at least the command's stated
    time plus half again, never under 120000 (120 s) and at most 600000
    (600 s). A command whose stated time, with half again, passes 600 s is
    split into runs that each fit.
  - Run every command in the foreground: never with `&`, `nohup` or a
    tool's background mode; never `sleep`. A block of several commands runs
    one command at a time. Long runs write their output to a log under
    `$P/exec67b/`, read after. Never put backticks inside a double-quoted
    `echo` (the prototype's slip, decision 20): a note goes to a file by a
    here-document with a quoted delimiter.
  - If a command is killed by its timeout, or the shell or the container
    restarts, restore what it left: after a killed `invred.sh`, `cp` its
    copy back (`$P/exec67b/<NAME>-saved` over the file it names, then `cmp`);
    after a killed mutant, `--build` or `netcut.sh`, `git checkout --` of
    the files the script names (`crates/nova-cli/tests/security.rs` for
    `--build`, `crates/nova-cli/tests/errors.rs` for `netcut.sh`); after a
    killed Task 2 step, the step's `git status --short` again, and the
    block's remaining `git apply` from where it stood (Task 2 says how);
    then `git status --short` must list only the task's applied patches'
    files before anything goes on, and the build runs again, so that no
    stale `nova` is left in `target/debug`.
  - **Nothing is left running.** No step starts a server or a browser of
    its own. After a killed command, `ps -eo stat=,args= | grep -v '^ *Z' |
    grep -c '[t]arget/debug/nova'` prints 0 (a zombie, state `Z`, is left
    out) before anything goes on.
- **`S` in three runs,** wherever the whole suite runs (Tasks 0, 3, 9 and
  11), as CI's Test job counts it and the prototype ran it, each run a tool
  call of its own, holding three lines of this block: `cleantmp` and the
  disk check before the run (at least 9,000 MiB before the third), the run,
  and the check again right after it; each step's own label in place of
  `Task 3 Step 5`, and its own prefix in place of `s3`; then the count:

  ```sh
  cleantmp; dfchk "Task 3 Step 5, before S's first run"
  S --lib --bins > "$P/exec67b/s3-a.txt" 2>&1                                      # the libraries' and binaries' tests
  dfchk "Task 3 Step 5, right after S's first run"
  cleantmp; dfchk "Task 3 Step 5, before S's second run"
  S --doc > "$P/exec67b/s3-b.txt" 2>&1                                             # the doc tests
  dfchk "Task 3 Step 5, right after S's second run"
  cleantmp; dfchk "Task 3 Step 5, before S's third run"
  S --test '[!s]*' --test 's[!e]*' --test 'se[!l]*' > "$P/exec67b/s3-c.txt" 2>&1   # every integration test but selfhost.rs
  dfchk "Task 3 Step 5, right after S's third run"
  cat "$P/exec67b/s3-a.txt" "$P/exec67b/s3-b.txt" "$P/exec67b/s3-c.txt" | grep '^test result' | awk '{p += $4; f += $6; i += $8; n += 1} END {print p, f, i, n}'
  grep -c 'Running tests/selfhost.rs' "$P/exec67b/s3-c.txt"                         # 0
  grep -c 'Running tests/security.rs' "$P/exec67b/s3-c.txt"                         # 1
  grep -c 'Running tests/errors.rs' "$P/exec67b/s3-c.txt"                           # 0 before Task 4, 1 from it on
  grep '^test .* FAILED$' "$P/exec67b/s3-a.txt" "$P/exec67b/s3-c.txt" | sed 's/^[^:]*://'
  ```

  The third glob, `'se[!l]*'`, is `security.rs`', which `'s[!e]*'` leaves
  out (6.6's ruling (b)); `errors.rs` falls under `'[!s]*'`. The count
  prints the passed, failed and ignored tests and the `test result:`
  lines; the last line, the failures: on this machine
  `net::tests::an_ipv6_connect_parks_on_its_first_poll_and_then_establishes`
  alone (it has no IPv6), **the one failure allowed.** A difference from an
  Expected is recorded in the ledger; a failure of any other test is
  decision 36's, which re-runs it alone (the TLS tickets test of 6.5b once
  flaked so under load). A time is a record, not a check: each step gives
  the split's, on this machine.
- **The build.** Each step that runs the whole suite starts with the disk
  check, then `cargo build --locked --workspace`, which ends with `Finished`
  and no warning, then `cargo test --locked --workspace --no-run`, each a
  command of its own, so that none of `S`'s three runs holds a build. A
  narrower run after them (`S --test security`, `S --test errors`) may
  first compile `nova-cli` again for a few seconds: expected, not a
  difference. **`SH`** has a build of its own and runs as the prototype ran
  it, each line a command of its own, each step's own label and log in
  place of `Task 3 Step 5` and `sh-3.txt`:

  ```sh
  dfchk "Task 3 Step 5, before the selfhost build"
  cargo test --locked --workspace --test selfhost --no-run
  cleantmp; dfchk "Task 3 Step 5, before SH"
  SH > "$P/exec67b/sh-3.txt" 2>&1
  dfchk "Task 3 Step 5, right after SH"
  grep '^test result' "$P/exec67b/sh-3.txt"
  ```

- **The checks,** at the end of every task from 1 to 9, each a command of
  its own, with the task's labels and its prefix in place of `1`:

  ```sh
  dfchk "Task 1 Step 5, before the check"
  cargo check --locked --workspace --all-targets > "$P/exec67b/check-1.txt" 2>&1; echo "exit $?"; grep -c '^warning\|^error' "$P/exec67b/check-1.txt"
  cargo fmt --all -- --check; echo "exit $?"
  dfchk "Task 1 Step 5, before clippy"
  cargo clippy --locked --workspace --all-targets --all-features -- -D warnings > "$P/exec67b/clippy-1.txt" 2>&1; echo "exit $?"; grep -c '^warning\|^error' "$P/exec67b/clippy-1.txt"
  cargo clippy --locked --workspace --all-features --test selfhost -- -D warnings > "$P/exec67b/clippy-1-sh.txt" 2>&1; echo "exit $?"; grep -c '^warning\|^error' "$P/exec67b/clippy-1-sh.txt"
  dfchk "Task 1 Step 5, before cargo doc"
  RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps > "$P/exec67b/doc-1.txt" 2>&1; echo "exit $?"; grep -c '^warning\|^error' "$P/exec67b/doc-1.txt"
  python3 -I "$P/exec67b/diffrule71.py" | tail -n 2
  sha256sum Cargo.lock
  find . -name '*.snap.new' -not -path './target/*' | wc -l
  ```

  Expected: `exit 0` and `0`; `exit 0` from `cargo fmt`, which prints
  nothing; each Clippy command `exit 0` and `0`; `cargo doc` `exit 0` and
  `0` (the Clippy job's step since 6.7a; the new docs hold their addresses
  in backticks, spec §3.3); `diffrule: fa4acd56..the working tree: N files:
  ...` with the task's figures (the split's, each task giving them), then
  `diffrule: ok N files` (decision 40); `b21f30d1...  Cargo.lock`; `0`.
  Where a task runs `S` it also runs `NV ./target/debug/nova fmt --check std
  examples selfhost; echo "exit $?"`, as the Test job's step does (by hand,
  so through `NV`), which prints `exit 0` alone. A difference from an
  `Expected:` is fixed in the smallest way and recorded in the ledger as a
  ruling, with its cost if wrong; a failure outside a task's blocks is
  decision 36's.
- **The patches.** Each task's code is in patch blocks below, each marked
  `<!-- patch NAME -->` and fenced with four backticks, thirteen in all:
  `t1-tests`, `t1-code`; `t2-tests`, `t2-code`; `t3-tests`, `t3-code`;
  `t4-tests`; `t5-docs` to `t9-docs`; `t10-records`. They are the split's
  commits, so apply them; do not retype them: `patch_block NAME`, which
  prints nothing, or, for Task 2's code block alone, `block t2-code` and
  three `git apply --include` steps of the same file (Task 2). A blank line
  of a file's context is a line holding one space in a patch, as `git diff`
  writes it (2, 4, 1, 3, 2, 1, 3, 2, 0, 3, 2, 4 and 13 in the thirteen
  blocks, in order): expected, not trailing whitespace an added line holds.
  No block ends a file without a final newline, and none holds a line of
  four backticks (a page's own code fences are three). The non-ASCII
  characters the patches add are `§` (4, 4, 5, 2, 3, 1 and 23 in the
  first seven blocks, 35 in `t10-records`), the renderer's `┌`, `─` and `│`
  in the exact texts (`t2-tests` 4, 4 and 15; `t2-code` 3 `│`; `t4-tests`
  one `┌` and one `─`; `t10-records` one `│`), `…` (one each in `t2-tests`
  and `t2-code`, two in `t10-records`), `—` (one, `t10-records`) and the
  Thai of the user's decisions (212 characters, `t10-records`, ADR 0071's
  quotes); the five pages' blocks add none (`$P/split67b/textchk.log`); no
  block holds a backslash-u escape (Global Constraints). A block that does
  not apply means the tree differs from the plan's: stop, and record why
  in the ledger.
- **The scripts.** Every script, and every commit's message, is written by
  a here-document at column 0, each in its own fenced block, into
  `$P/exec67b/`: copy each block out by script, its line range checked at
  both ends, or run it as it stands; never retype it. Eight scripts:
  `diffrule71.py` and `invred.sh` (Task 0), `redate.sh`, `cites71.py`,
  `recchk71.py` and `thai71.py` (Task 10), and `mutants71.py` and
  `netcut.sh` (Task 11).
- **Each task** is test first (decision 24): Tasks 1 to 3 by their tests
  blocks, each run and its expected failure (a compile error where the API
  does not exist yet, then the runtime reds), then the code block and the
  pass; Task 2's code block in three steps, so that the renderer's red and
  the exact texts' red each show; Task 4 by its throwaway, `NOT_YET`
  emptied, rule 1 naming the 75; Tasks 5 to 9 by `invred.sh`, the block's
  `security.rs` alone before its pages, rule 1 naming exactly the block's
  codes; Task 10 by its records' checks. Tasks 1 to 9 then run the checks
  above.
- **GitHub, as it is now** (the main session's steps, decision 33). The
  GitHub MCP tools are retired; every call is `gh api` REST, never GraphQL
  and never `gh pr` or `gh issue` (refused here). `gh api` fills `{owner}`
  and `{repo}` from this repository's `origin`, so the calls below are
  written with them.
  - **Waiting.** For the pull request, the main session subscribes to its
    activity (`subscribe_pr_activity`) once it is open, and CI's results
    wake the session. For `main`'s run after the merge, it arms one
    scheduled check-in in this session (`send_later`) for about the run's
    time, reads the run when it fires, and arms another if its `status` is
    not `completed`; or the user says when it is done. It never waits with
    a foreground `sleep`.
  - **Finding the runs and their jobs.** `gh api
    'repos/{owner}/{repo}/actions/workflows/ci.yml/runs?branch=claude/loving-archimedes-frtf5q-67b&event=pull_request'`
    (for `main` after the merge, `branch=main&event=push`) lists CI's runs;
    the one whose `head_sha` is the head's full 40 hex digits (`git
    rev-parse HEAD`, or `main`'s merged head) is the head's, the newest if
    there are more. `gh api
    'repos/{owner}/{repo}/actions/runs/<run>/jobs?per_page=100'` gives a
    run's jobs, each with its id, name and conclusion; `gh api
    repos/{owner}/{repo}/actions/runs/<run>` its `status` and `conclusion`;
    `gh api 'repos/{owner}/{repo}/commits/<sha>/check-runs?per_page=100'`
    the head's checks; `gh api
    'repos/{owner}/{repo}/actions/runs?head_sha=<sha>'` every workflow's
    runs for the head (CI's and the Release workflow's pull-request run
    are expected, decision 32).
  - **Reading the logs.** The main session does not pull whole job logs
    into its own context. A read-only helper agent, given the run's id and
    its jobs' ids, fetches each job log a check needs with `gh api
    repos/{owner}/{repo}/actions/jobs/<job>/logs`, into
    `$P/exec67b/ci/<job>.log`, and writes a summary,
    `$P/exec67b/ci-<run>.txt`: each log's length; each job's conclusion;
    the `test result:` counts summed for each Test job's main `cargo test`
    step and, apart, its advisory `--ignored` step's; the `errors` binary's
    `test result:` line and time on each system, and any failing page's
    lines; each Clippy leg's three steps, the `cargo doc` step's
    `Documenting` and `Generated` lines, any `warning:` or `error:` line,
    and its time; the MSRV job's steps and its time; the Selfhost job's
    passed counts, `finished in` lines and the bootstrap's lines; the
    Playground job's printed figures (the module's size, `node.mjs`'s
    `type_error` line, the browser's runs); and the step lines Task 11's
    Expected names. It writes nothing to GitHub. A check that reads a log is
    made against that summary.
  - **Writes.** The pull request is opened with `gh api -X POST
    repos/{owner}/{repo}/pulls` (`-f title=... -f head=... -f base=main -F
    body=@<file>`), its body re-sent with `gh api -X PATCH
    repos/{owner}/{repo}/pulls/<n> -F body=@<file>`; its review threads and
    draft state are under `repos/{owner}/{repo}/pulls/<n>/ccr/`; a job
    GitHub cancelled with no runner is re-run, on the user's word, with `gh
    api -X POST repos/{owner}/{repo}/actions/runs/<run>/rerun-failed-jobs`;
    the merge is `gh api -X PUT repos/{owner}/{repo}/pulls/<n>/merge -f
    merge_method=rebase -f sha=<the head's 40 hex digits>` (Task 11). A
    write the proxy refuses (HTTP 403, "Write access to this GitHub API
    path is not permitted through this proxy") is a denial: the main
    session tells the user and does not retry it another way.

## Review Focus

The inputs most likely to bite, most likely first. Each has its check in
the task that owns it; mutants are decision 34's; line numbers are the last
commit's. The review (Task 11, Step 9; decision 37) is three fresh
read-only reviewers in parallel, their parts named in each item: **R**
(the Rust and the records), **A** (pages E0001 to E0089, Tasks 5 and 6:
34 pages, 1,706 lines) and **B** (pages E0090 to P0002 and M0001 to M0017,
Tasks 7 to 9: 42 pages, 2,407 lines, and `docs/errors/README.md`, 100);
then one fix pass.

1. **Every one of the 76 pages against the code that emits its code**
   (R18, spec §5's review; A and B): about 4,213 lines of Markdown, the
   pages 4,113 and the index 100. The pages average 54 lines (4,113 over
   76, 54.1; 54.7 with the index, 4,213 over 77 files), above the spec's
   25 to 40 a page for the multi-file and manifest examples; M0011, 122
   lines, the longest, is about three times the spec's 40 (M0001 to
   M0017 1,132 in all). For each page: its code's sites by `git grep -n
   '"<CODE>"' -- 'crates/*/src/*'` (the pathspec ends in `/*`: a bare
   `'crates/*/src'` matches no file; the first site is the one the
   inventory's message names, which may be a comparison, as M0013's
   `crates/nova-cli/src/cmd/deps.rs:159`), each emitting site's message,
   labels, notes and fixes; then
   - **the title** names the family of its messages, in sentence case, no
     full stop; for an umbrella code (L0001, P0001, E0010, E0014, E0016,
     E0900) the family, not one message (spec §3.1 item 1);
   - **the status line** is right: `**Error.**`, or `**Warning.**` for
     E0021, E0102 to E0106 and M0006, saying the program still builds;
     `**Retired.**` for E0088 alone;
   - **the explanation** is true of the code, and for an umbrella code
     covers its cases (spec §9 risk 4: E0010's 31 messages, E0014's 9,
     E0016's 7, E0900's 8, L0001's 6 lexer errors, P0001's syntax errors);
     its relative links name the right pages;
   - **the example** is the smallest the reviewer can see, and gives the
     code for the reason the explanation gives (the test holds that it
     gives the code, not why); **the fix** is the change a user would
     make; the prose before a fix that is a command (M0005, M0016) says
     the command;
   - **nothing is promised** beyond `docs/stability.md`: not the message's
     words, not which code a program gets, not the page's address.
   **The doubts the part-2 agents named, first** (their reports, as the
   main session took them): E0013's bound case and E0075 are found only
   when the program is compiled from `main`, so a call `main` cannot reach
   gives neither (`docs/errors/E0013.md`'s "bounds" item,
   `docs/errors/E0075.md`'s second paragraph): read against
   `crates/nova-mir/src/mono.rs` (E0075 at `:214`, E0013 at
   `crates/nova-mir/src/lower.rs:978` and the type checker's sites); E0601's
   and M0013's routes, both on the in-process route with no route word
   (E0601 from `mono.rs:105`, "found when `nova` prepares the program to
   run", and M0013 emitted at `crates/nova-pm/src/graph.rs:293`, which
   `crates/nova-cli/src/cmd/deps.rs:159` and `:220` compare against): that
   `nova check` gives each as the in-process route does, and that the
   pages' "when" sentences hold for `nova check`, `run` and `build`; and
   E0088's wording, "Given during Phase 2.3a, before the release
   v0.2.0-alpha.1" (the spec had "before any tagged release"; the
   prototype's evidence, the spec's amendment item 2). **Also:** M0005's
   page, whose failing example runs in process and which `nova check`
   fetches past (the prototype's one binary disagreement: the page says
   the language server shows it); M0016's, whose failing example runs by
   the `index` route (amendment item 1); E0091's, with no example and the
   issues page as its fix; E0902's, the host's (spec §9 risk 8). → the
   review (Task 11, Step 9) alone: the tests hold each example and fix,
   not the words (spec §9 risk 3).
2. **The Rust against spec §3** (R): **the block kind**, `Block::Example`
   and `Example` (`crates/nova-doc/src/markdown.rs:22-55`), `is_nova`
   (`:56`), `classify` and `is_expectation` (`:68-105`), `Example`
   exported (`crates/nova-doc/src/lib.rs:23`), `ignore` still first;
   **the link**, `ERROR_INDEX` and `code_url`
   (`crates/nova-diagnostics/src/lib.rs:277-286`, the addresses in
   backticks for rustdoc's `bare_urls`), `notes`' last `chain`
   (`crates/nova-diagnostics/src/render.rs:133-140`), both renderer bodies
   through it, the empty code without a link (R3); **the language
   server**, `convert::code_description`
   (`crates/nova-lsp/src/convert.rs:208-213`, `crate::uri::parse`, no
   `unwrap()`), in `diagnostics_for` (`:92`) and `lsp_diagnostic`
   (`crates/nova-lsp/src/code_action.rs:121`), no capability check (R5);
   **the VS Code extension's smoke test**
   (`tools/vscode-nova/test/suite/smoke.test.ts:60-71`), whose assertion
   reads the code as vscode-languageclient 10.1.2 gives one with a
   `codeDescription`, `{ value, target }`, the target's `toString()` against
   E0010's page (amendment item 19: the converter's lines, the lock's
   version and the `tsc` check; no machine here runs it, CI's VS Code
   extension job alone);
   **the inventory's scan**, `lexed`'s literal spans
   (`crates/nova-cli/tests/security.rs:91`), `codes_in` (`:1152`: plain
   and raw literals only, a byte string not read), `emitted_codes`
   (`:1183`: `crates/*/src`, test files and `#[cfg(test)] mod x;` files
   aside), `error_pages` and the two rules
   (`every_emitted_code_has_a_page_and_every_page_a_code`, `:1267`), the
   unit (`:1232`); **`errors.rs`' routes** (`compile`,
   `crates/nova-cli/tests/errors.rs:507-581`: in process with
   `Options::default()` or `tests: true`, a project by
   `Program::for_package_in` with an `Offline` whose registry is an empty
   directory, `lock: None`, `dev: true`; the binary for `target=wasm`,
   `run`, `package` and `index`), the root and entry of an example
   (`write_example`, `:483`), the severity and "exactly the code" rules
   (`check`, `:592`), the link's check on every example's text
   (`link_problems`, `:452`, at the gutter of `┌─`), every failure
   collected (R19), the threads (`:706`); **the local index**
   (`LocalIndex`, `:377-416`: `config.json` and `geom` 1.0.0 by `nova
   publish`); **the shape test** (`:213`), which reads the fences' info
   strings itself and holds `NO_EXAMPLE`'s rules (amendment items 4 and
   6). The departures the amendment lists, each against its reason. → the
   units, the tests and their mutants; the review.
3. **`NOVA_INDEX` on every binary route** (R9, spec §9 risk 9; R): both
   `Command::new` of `errors.rs`, the local index's `nova publish`
   (`:399-406`) and `compile`'s (`:566-573`), set `NOVA_INDEX`, `NOVA_HOME`,
   `NO_COLOR` and `RUST_BACKTRACE`; no other process starts there. **No
   check catches a route without `NOVA_INDEX`** (mutant 21): with the
   network up it would reach the default index; inside the cut it fails
   seven examples (Task 11, Step 7). → `netcut.sh`; the review.
4. **The three lists' life** (R12, decision 25; R): `NOT_YET`, the 75 at
   Task 4, each pages' task taking its codes off in the commit that adds
   their pages, a code left on it with a page failing (mutant 18), removed
   with its checks at Task 9; `LINKED_TO_COME`, the four pages a page
   links to before they are written (E0090, E0092, E0900, M0003: E0001
   links E0092, E0075 E0090, E0080 E0900, E0093 M0003), two at Task 7, one
   at Task 8, removed with its readers at Task 9, a page on it that exists
   failing; `NO_EXAMPLE`, empty at Task 4, E0091 with its reason from Task
   7, a code on it with no page or with an example failing (mutants 19b
   and 19c). → each task's `S --test security` and `S --test errors`;
   `invred.sh`.
5. **The exact texts and the playground** (M3, spec §3.5.7; R):
   `crates/nova-cli/tests/doc_test.rs:148-159` (`   │` and the E0001
   link after the caret line), `tools/playground/examples/type_error.txt`
   (9 lines), read by `the_same_as_nova_driver.rs` (the Test job),
   `tests/playground/node.mjs` and `tests/browser/playground.mjs` (the
   Playground job, Linux); the playground's page shows the link as text
   (`tools/playground/page.js`). `check_reports_type_errors_with_code`
   (`crates/nova-cli/tests/run_tests.rs:958-974`) looks for ` see <url>`,
   not `= see <url>`: that test leaves colour on where the terminal allows
   (amendment item 3). → Task 2's reds; Task 11's `node.mjs`; mutants 7,
   9, 10a and 10b.
6. **The differential and N** (R15; R): N prints no note
   (`selfhost/src/driver.nova:373-393`), and `extracted_stderr`
   (`crates/nova-cli/tests/selfhost.rs:7566-7603`) drops the border and
   the ` = see …` lines, so `SH` stays 73 passed; `CONTRIBUTING.md` says
   the renderer and its link exist once. → `SH` at Tasks 3, 9 and 11.
7. **What the scan cannot see** (spec §3.5.2, §9 risk 6; R), none in the
   tree today: a code built at run time (`format!`); a code in a byte
   string (`b"E0013"`, which the unit shows is not read); a source file
   outside `crates/*/src`, or one a `#[path]` or `include!` brings in; a
   comparison naming a code no site emits would demand a page, its line
   named. → the unit; mutants 1 to 3 and 13.
8. **The new block kind's reach** (M4, spec §3.2, §9 risk 10; R):
   `nova-doc`'s public `Block` gains a variant (outside the promise,
   `docs/stability.md:66-67`); `nova test --doc` and `--std` take
   `Block::Test` alone, so an example in a doc comment is neither run nor
   warned about; the site highlights a Nova example through `is_nova`;
   `std_docs.rs` still wants a `Block::Test` in each std module. → Task
   1's tests; mutant 12.
9. **What differs by system** (spec §4, §9 risks 5, 8 and 11; R): only
   Linux ran here. On Windows and macOS the examples test runs its 148
   examples, `nova run`'s E0902 (a symbol no loaded library has, as
   `run_tests.rs:524-537` already relies on, on three systems) and its
   fix, which must build natively and exit 0, the three `target=wasm`
   examples, the seven `index` and two `package` examples against the
   local index made by `nova publish`, each in a temporary directory of
   its own; the pages read with `\r\n` as `\n` (`errors.rs:41-46`), the
   binary's stderr likewise (`:575`). Its time there is unmeasured (3.25 s
   threaded here). None of the ten new tests is limited to a system. →
   the Test jobs on this pull request; what they report goes to the user
   (Task 11, Step 12; decision 42).
10. **The records** (spec §8; R): ADR 0071 (477 lines; the spec estimated
    250 to 400) against spec §8's list; the user's words quoted in Thai,
    byte for byte (`thai71.py`); each own date the commit's, history kept
    (`redate.sh`); this plan's path in ADR 0071's Status and References;
    `main`'s commits alone (`7931762d`, `4fe11d55`); no CI run named; the
    figures the prototype's. **Weigh in particular:** ADR 0071 §13's
    sentences on the two routes, as they now read (decision 17, its third
    cut): "By the binary once, the in-process examples gave the same
    codes, but M0005's failing example, which `nova check` fetches past
    (the page says the language server shows it). That check covers part
    1's 14 pages; the other 62 were written against the binary and then
    passed the test in process. The routes agree on every in-process
    example but M0005's failing one; M0016's runs by the binary, as in
    process it gives M0005 too; the 14 binary examples are the binary's
    alone." Read them against M0005's failing example
    (`docs/errors/M0005.md`, in process, no route word); M0016's
    (`docs/errors/M0016.md`, the `index` route: in process it gives M0016
    and M0005, amendment item 1); the 14 examples the binary alone runs (3
    `target=wasm`, 2 `run`, 7 `index`, 2 `package`), which never ran in
    process, so the two routes were never compared on them; the two pages
    with no example, E0088 (retired) and E0091 (`NO_EXAMPLE`), which leave
    74 of the 76; and the record (decision 18); ADR 0071
    §9's sentence on the smoke test (amendment item 19); ADR 0062's note
    (decision 16), which spec §3.6 did not list; `docs/stability.md`'s two
    changes and the URL promise's words; `CONTRIBUTING.md`'s two (R15); the
    catalog's note (M5); the master spec's two notes. → Task 10's checks;
    the review.
11. **CI green with the Expected counts** (decision 32): the Test jobs at
    `main`'s counts plus ten and one result line more, the `errors` binary
    on three systems and its time, the Playground job on the new
    `type_error.txt`, the Clippy legs' `cargo doc` step on the new docs,
    and the VS Code extension job green with the smoke test's new
    assertion, which no machine here can run; and the Release workflow's
    pull-request run, which the smoke test's path starts (7 jobs green, 3
    tag-only skipped). → Task 11, Step 12; a difference goes to the
    user.
12. **The user's parts and the merge, each on the user's word:** how to
    execute, what Windows and macOS report, a rerun, the push and the pull
    request, the merge. → the step before Task 0; Task 11.

## Decisions

The user's first (1 to 14), quoted as given. Each is the name of the
option the user chose, which ends "(แนะนำ)", "recommended", the option the
question recommended, but the answer on the spec, the user's own words,
typed. The text after each quote says what was chosen, as the spec's §11
has them. 6.7b began on 2026-12-20 with the user's
"เริ่ม 6.7b (error index, link และ std/dom) ต่อได้เลย" ("go on with 6.7b:
the error index, the link and `std/dom`"), which M1 then cut. Then the main session's
rulings and checks on the prototype and the split (15 to 21), then the
plan's (22 to 42), each departure from the spec or from the model plan
(6.7a's) marked **(differs)**.

1. **L2** (2026-12-19, 6.7's brainstorm, recorded in ADR 0070 as 6.7b's),
   "หน้าละ code (แนะนำ)": a page per code; the link is
   `https://sakeerin.github.io/nova/errors/E0001.html`, its source
   `docs/errors/E0001.md` (spec §3.1, §3.3; Tasks 2 and 5 to 9).
2. **L3,** "ไม่ใส่ใน 1.0 (แนะนำ)": no `nova explain` in 1.0 (spec §10).
3. **L4,** "Renderer เติมเองจาก code (แนะนำ)": the renderer adds the link
   from the diagnostic's code, not a note at each site (spec §3.3; Task 2).
4. **M1** (2026-12-20, 6.7b's brainstorm),
   "แยก std/dom เป็น 6.7b2 (แนะนำ)": 6.7b is the error index, the renderer's link and the language
   server's `codeDescription`; `std/dom` moves to a fourth pull request,
   6.7b2, after 6.7b; 6.7c stays the references. The plan's 6.7 entry is
   amended and ADR 0071 says so; gate item 3's `std/dom` part moves to
   6.7b2 (spec §3.6, §3.7 item 1; Task 10).
5. **M2,** "บรรทัดสุดท้าย 'see <url>' (แนะนำ)": the link is the last note,
   after every note and every fix's `help:` line, worded `see <url>`; a
   diagnostic whose code is empty gets none (spec §3.3; Task 2).
6. **M3,** "แสดงลิงก์ด้วย (แนะนำ)": the playground prints the link, through
   the same renderer; `type_error.txt` is updated once, and its three
   comparisons agree (spec §3.5.7; Tasks 2 and 11).
7. **M4,** "block ชนิดใหม่ใน nova-doc (แนะนำ)": a new code-block kind for an
   example that must fail with a given code, such as `nova,error=E0010`;
   `classify` knows it; `nova test --doc` neither runs it nor warns about
   it; a nova-cli test compiles each such block; a multi-file example is
   several blocks, each naming its file (spec §3.2, §3.5.4; Tasks 1 and 4).
8. **M5,** "75 code ที่ใช้อยู่ + E0088 retired (แนะนำ)": a page per emitted
   code and E0088's, marked retired; no page for the five catalog-only
   codes; the catalog gains a dated amendment (spec §3.1, §3.6; Tasks 5 to
   10).
9. **M6,** "6.8 (แนะนำ)": 6.7b writes the Markdown sources and their tests;
   6.8's site builder renders them to `errors/<CODE>.html`; until 6.8
   deploys, the printed links point at a page that does not exist yet
   (spec §3.1, §9 risk 1).
10. **M7,** "S0 อย่างเดียว (แนะนำ)": the examples are compiled by S0 alone,
    in the Test job; none becomes a differential case (spec §3.5.4; Task
    4).
11. **E0091,** "หน้าไม่มีตัวอย่างที่ test (แนะนำ)": E0091's page explains when
    it arises and has no tested example; the test lists it as the one
    exception, with the reason (spec §3.1, §3.5.4; Task 7).
12. **Fix,** "test ว่า compile ผ่าน (แนะนำ)": each page's fixed example is a
    block the test compiles; R10 asks for no diagnostic at all (spec
    §3.5.4; Task 4).
13. **URL promise,** "ไม่ promise แต่บันทึกเจตนา (แนะนำ)": `docs/stability.md`
    gains that the index has a page per code, retired ones kept and
    marked, and that the link is words for people, outside the promise;
    ADR 0071 records the intent never to move `errors/<CODE>.html` (spec
    §3.6; Task 10).
14. **The spec,** "อนุมัติครับ" (2026-12-20): approved with R1 to R22, as
    drafted (`fa4acd56`).
15. **The records' own dates** (the main session, 6.5b's ruling (a) of
    2026-12-12, as 6.6's (u) and 6.7a's decision 24 applied it): each
    record's own date is the placeholder `2026-12-..` in the split,
    written by `redate.sh` as the day of the commit that writes it; history
    keeps its days. The split agent's forward commit on the prototype,
    `f1f64877`, set the eight places (decision 27), its `redate.sh` (6.7a's,
    adapted: eight places in seven files, six lines of history, base
    `fa4acd56`) checking `ok 8 places, 6 history`.
16. **ADR 0062's note** (the main session, 2026-12-20, `798abcf6`): ADR
    0062's 6.7a note says 6.7b holds `std/dom`, which M1 moved to 6.7b2;
    spec §3.6 did not list that note, and part 3's agent left it as §3.6
    asked. The main session added a dated note under it, a record in
    `t10-records` (amendment item 14).
17. **The plan's 6.7 cited from its heading, and the re-cut** (the main
    session, 2026-12-20): the split found ADR 0071 citing
    `docs/phase-6-plan.md:806-864` for the plan's 6.7, whose line 806 is
    6.6's last ("`4fe11d55`'s."), the heading being `:808`. The main session
    fixed it on the prototype (`697b1bf8`, `:808-864`), cut `t10-records`
    again (`1c9f6fe8` for `f7513448`, its tree `a186fe14`, the
    prototype's; the old patch kept beside it as
    `t10-records.f7513448.patch.old`; `SHA256SUMS.txt` thirteen `OK`), and
    brought `cites71.py`'s rows up to date (`cites: ok 10, paths 22`). The
    spec's own header cites `:806-864` too: the amendment fixes it (item
    13). Then, on the plan agent's note, ADR 0071 §13's "the other 62
    pages' are not among these figures" became that the other 62 were
    written against the binary and passed the test in process, and that
    the two routes agree "on all 76" (`191cdd60`); `t10-records` was cut
    again (`53e2e544` for `1c9f6fe8`, its tree `c977a2e5`, the
    prototype's; the old patch kept as `t10-records.1c9f6fe8.patch.old`;
    thirteen `OK`; `recchk: ok`, `cites: ok 10, paths 22`, `thai: ok 14`,
    `redate: ok`). **Then the re-cut of 2026-12-21,** on the plan's
    fact-check (the main session, its finding 1 verified by reading the
    published vscode-languageclient 10.1.2): the VS Code extension's smoke
    test asked for `d.code === "E0010"`, and the client the extension's
    lock pins gives a code with a `codeDescription` as `{ value, target }`,
    so Task 3's code would have turned CI's VS Code extension job red
    (amendment item 19). And "on all 76" was not true: M0005's failing
    example disagrees between the routes (Review Focus 1), and E0088 and
    E0091 have no example (its finding 3). The main session's `31056a13`
    on the prototype: the smoke test's assertion reads `typeof d.code ===
    "object"`, its `value` `"E0010"` and its `target.toString()` E0010's
    page, under a two-line comment (type-checked with `tsc` 6.0.2 against
    `@types/vscode` 1.91.0, the lock's: exit 0, a broken copy exit 2;
    decision 24); ADR 0071 §9 names the test, and §13 then said the two
    routes agree "on every example of the 74 pages that have one, but
    M0005's failing example" (477 lines; the third cut below rewrote it).
    The split rebuilt from `t3-tests`: `001cfc3d`
    (the old block and the smoke test's change: 4 files, +78 -2, 128 patch
    lines), `635393dd`, `0c7da51f`, `7e145c27`, `ad2ee3d0`, `b5204c30`,
    `cfcacadc` and `4a5376c0` (the old blocks, unchanged), `c0574ae9`
    (`t10-records`: 10 files, +573 -2, 694 patch lines); its tree
    `7f79d7c3`, the prototype's; only `t3-tests.patch` and
    `t10-records.patch` changed, the old ones kept as
    `t3-tests.912dc004.patch.old` and `t10-records.53e2e544.patch.old`;
    `SHA256SUMS.txt` thirteen `OK`; `recchk: ok`, `cites: ok 10, paths 23`,
    `thai: ok 14`, `redate: ok 8 places, 6 history`; and `diffrule71.py`
    `FAILED (1)`, the smoke test outside its rule, which this plan's fix
    pass added to the rule's tests (decision 40). Against `fa4acd56`, 101
    files, 6,076 lines added and 21 removed. **Then the third cut, the
    same day,** on the plan's second fact-check (its finding 1, verified
    by the main session): §13's "on every example of the 74 pages that
    have one, but M0005's failing example" still claimed too much. M0016's
    failing example disagrees too (in process it gives M0016 and M0005,
    which is why it runs by the `index` route; amendment item 1), and the
    14 examples run by the binary never ran in process, so the two routes
    were never compared on them. The main session's `b8949b9a` on the
    prototype (after `31056a13`) rewrote the same four lines: "pages; the
    other 62 were written against the binary and then passed / the test
    in process. The routes agree on every in-process example but /
    M0005's failing one; M0016's runs by the binary, as in process it /
    gives M0005 too; the 14 binary examples are the binary's alone." ADR
    0071 stays 477 lines. `t10-records` cut again, `41979b36` for
    `c0574ae9` (10 files, +573 -2, 694 patch lines, as before), its tree
    `99db5db2`, the prototype's; the old patch kept as
    `t10-records.c0574ae9.patch.old`; `SHA256SUMS.txt` thirteen `OK`;
    `recchk: ok`, `cites: ok 10, paths 23`, `thai: ok 14`, `redate: ok 8
    places, 6 history`, `diffrule: ok 101 files`; the totals unchanged,
    101 files, +6,076 -21. The reds, greens and replay figures this plan
    cites from before the re-cuts stand: no cargo command reads either
    changed file (decision 26).
18. **The prototype's parts, accepted** (the main session's checks, each
    part against its logs, 2026-12-20): part 1, seven commits, no local
    path, its six departures (amendment items 1 to 6) and its sizes (item
    11); part 2, three agents each writing its pages to a scratch directory
    of its own,
    the repository read-only, each page checked by the built `nova` alone,
    no cargo (group a 20 pages, E0011 three times, E0021 a warning, E0075
    three files; group b 21, E0081 and E0101 their code twice, E0102 a
    warning, E0085 under `test`, E0092's fix under `target=wasm`; group c
    21, the warnings E0103 to E0105, M0006 exit 0), integrated as
    `824dd60d`: `errors` 2 passed in 3.56 s, all 76 pages, the in-process
    routes agreeing with the part-2 agents' binary checks (the one
    disagreement among the in-process examples, M0005's failing example,
    being part 1's; M0016's failing example, part 1's too, runs by the
    binary, as in process it gives M0005 too; decision 17);
    part 3, `NOT_YET` removed, the
    mutants and their one finding (`b35ad61b`, amendment item 6), the
    network cut proven, the records (`9c120998`, amended once by its agent
    before anything left the machine: a sentence that claimed part 2 had
    not checked by the binary, which it could not know, reworded), the
    suite and the playground; no added line holds a local path, a model
    identifier or a prototype hash; no node process left.
19. **The split, accepted** (the main session, 2026-12-20): thirteen
    commits, each tree its stage's, the tip's the prototype's;
    `SHA256SUMS.txt` thirteen `OK`; the reds and greens of each block
    (Checked); Task 4's choice, `LINKED_TO_COME` (decision 25), the
    split agent's, read and kept: the smallest honest form of the test at
    Task 4, the pages exactly the tip's at every task.
20. **The slips, owned** (the record, 2026-12-20), none touching the
    repository or the evidence:
    - **The research's one network request:** a probe ran `nova check` in a
      scratch project without `NOVA_INDEX`, which synced with the default
      index on GitHub (one HTTPS request through the proxy, its 404 read
      as M0014); later probes used a local index. Told to the user on
      2026-12-20 (the main session's ruling (4) on this plan's draft);
      it is why every binary run here has a local `NOVA_INDEX` (Global
      Constraints; spec §9 risk 9).
    - **Part 2, group a:** some probe runs of `nova check` without the env
      file (outside the pids group, no `TMPDIR`; `NOVA_HOME` and
      `NOVA_INDEX` set); the main session found no new entry under the
      system's temporary directory.
    - **Part 3:** a mutant's argument taken by the shell (mutant 2 ran in
      the next batch); the script's summary crashing after mutant 7's runs,
      the tree already clean (fixed, 7 run again); and backticks in a
      double-quoted `echo` that ran `node` as a waiting REPL, stopped. This
      plan writes notes by quoted here-documents (Conventions).
    - **The split:** `S -p nova-playground` ran the whole workspace (`S`
      holds `--workspace`): `3017 1 9 119`, the IPv6 test the one failure,
      kept as a figure of Task 2's tree.
21. **The review's form** (the main session, 2026-12-20): the pages are
    about 4,200 lines, so the review is three fresh read-only reviewers in
    parallel, the Rust and the records (R), pages E0001 to E0089 (A),
    pages E0090 to P0002 and M0001 to M0017 (B), then one fix pass (R18's
    "split by the five groups if its size needs it"; decision 37).
22. **One task a cut item, one commit a task** (spec §7, items 3 to 12):
    Tasks 1 to 10, each committed once, after its blocks, with spec §7's
    subject: Task 1 `feat: the error index's example blocks in nova-doc`;
    Task 2 `feat: each diagnostic ends with its code's page`; Task 3 `feat:
    the language server's codeDescription`; Task 4 `test: the error
    index's inventory, pages and examples`; Task 5 `docs: the error index,
    E0001 to E0022`; Task 6 `docs: the error index, E0060 to E0089`; Task
    7 `docs: the error index, E0090 to E0107`; Task 8 `docs: the error
    index, E0403 to P0002`; Task 9 `docs: the error index, M0001 to
    M0017`; Task 10 `docs: ADR 0071, the plan's 6.7 in four, stability,
    CONTRIBUTING, the catalog and the notes for 6.7b`. Items 1 and 2 are
    the spec's commit and this plan's, item 13 the review's fixes, `6.7b:
    the review's fixes` (Task 11). Tasks 1 to 3 are a tests block and a
    code block, committed together after both: at a tests block alone the
    workspace's tests do not build (the API they call does not exist yet),
    so a commit there would break §7's rule that each commit leaves the
    tests passing; the others one block each. The prototype's commits that
    `NOT_YET` and the shape test's lists cross (`ea3a2b76`, `b35ad61b`) are
    folded into Tasks 4, 7 and 9's blocks (decision 23).
23. **The split** (6.7a's decision 21) is of the fixed tip's tree
    (`b8949b9a`, `99db5db2`, since the re-cuts of decision 17) against
    `fa4acd56`, not a replay of the
    prototype's history, in stages built as detached commits
    (`$P/split67b/stages.txt`, `build_stages.sh`), each patch the diff
    between two stages. **Files two tasks share:** the tests blocks of
    Tasks 1 to 3 take their file's test hunks alone, the code blocks the
    rest (`hunks.py`: `markdown.rs` and `doc_test.rs`; `nova-diagnostics`'
    `lib.rs` and `run_tests.rs`; `code_action.rs`, `lsp.rs` and
    `lsp_fixes.rs`; the smoke test, a test file alone, whole in Task 3's
    tests block), and Task 2's code block the two exact texts with the
    link that changes them; `security.rs` at each stage written by
    `mk_sec.py` from the tip's with `NOT_YET` (byte for byte `824dd60d`'s
    machinery, Task 4's list part 1's 75), each pages' task taking its
    codes off, Task 9's the tip's; `errors.rs` by `mk_err.py`, Task 4's the
    tip's with `NO_EXAMPLE` empty and `LINKED_TO_COME` (decision 25);
    `README.md` by `mk_readme.py`, the tip's introduction and the rows of
    the pages present. The patches, lines, files, added and removed:
    `t1-tests` 126, 2, +98, -0; `t1-code` 116, 2, +64, -5; `t2-tests` 133,
    2, +112, -0; `t2-code` 68, 4, +19, -2; `t3-tests` 128, 4, +78, -2;
    `t3-code` 38, 2, +9, -0; `t4-tests` 1,050, 3, +979, -10; `t5-docs` 802,
    15, +697, -8; `t6-docs` 1,197, 23, +1,050, -2; `t7-docs` 1,085, 21,
    +935, -7; `t8-docs` 453, 10, +377, -4; `t9-docs` 1,360, 20, +1,152,
    -46; `t10-records` 694, 10, +573, -2: 7,250 lines; as commits 6,143
    added and 88 removed, where the fixed tip's net diff is 6,076 and 21:
    67 lines a task adds and a later one removes, `NOT_YET`'s,
    `LINKED_TO_COME`'s and their checks. (Before the re-cut, `t3-tests`
    106, 3, +69, -1 and `t10-records` 689, 10, +568, -2: 7,223 lines, 6,129
    and 87, the net 100 files, 6,062 and 20; the replay's.) The split's check
    (`$P/split67b/textchk.log`): no added line holds a CR, a NUL, trailing
    whitespace, a backslash-u escape, a local path, a `proto/` or `split/`
    commit, an email or a model identifier; no `\ No newline` marker.
24. **Test first, and where a test cannot fail first** **(differs: spec §5
    asks that each test be seen to fail before its code, or a mutant show
    its red):**
    - **Compile errors first, where the API does not exist yet:** Task 1's
      units name `Block::Example` and `Example` (E0422, E0599); Task 2's
      units and `run_tests.rs` name `code_url` (E0425); Task 3's unit names
      `convert::code_description` (E0425). Each build is red first, its
      lines the split's. Then the runtime reds where a test can show one:
      Task 1's `an_error_example_block_is_neither_run_nor_warned` (the
      block runs and warns today); Task 2's renderer units with `code_url`
      alone, then the two exact texts with the link but their old
      expectations (the code block in three steps); Task 3's `lsp.rs` and
      `lsp_fixes.rs` (`codeDescription` `Null`).
    - **A red and a green no machine here shows:** the VS Code extension's
      smoke test, whose new assertion is in Task 3's tests block, needs VS
      Code, so only CI's VS Code extension job runs it, and only on the
      pull request's head, where its green alone can show. Its red is
      reasoned from the client, not seen: with the tests block alone the
      server sends no `codeDescription` and the client gives the code as a
      string, so `typeof d.code === "object"` fails; with the code and the
      old assertion, `d.code === "E0010"` fails (amendment item 19). Here
      the expression was only type-checked, with `tsc` 6.0.2 against
      `@types/vscode` 1.91.0; the extension's lock pins typescript 5.9.3
      (`tools/vscode-nova/package-lock.json:3118-3119`), so CI's `npm run
      compile` is the first check at that version. Task 3 says so; a red
      on CI, the compile's or the test's, is decision 32's.
    - **Green before their code, and why:** `a_code_s_url_is_its_page_on_the_site`
      passes as soon as `code_url` exists, its red the missing function
      and mutants 10a and 10b (spec §5 item 3 had it red "before `notes`
      adds it", which a test of `code_url` cannot be: amendment item 8);
      `a_diagnostic_with_no_code_has_no_link` passes before and after, its
      red mutant 8; the 17 tests of `doc_test.rs` and the 19 of `lsp.rs`
      that read no diagnostic with a code pass throughout; Task 4's three
      error-index tests pass on no page (the inventory with `NOT_YET` the
      75; the shape and examples tests vacuous), their reds the throwaway
      (`NOT_YET` emptied: rule 1 names the 75) and the mutants; the scan's
      unit, written with `codes_in` (part 1's slip), seen red against a
      stub `codes_in` returning nothing (left `[]`) in part 1.
    - **Tasks 5 to 9:** each red at its block's parent with the block's
      `security.rs` alone (`invred.sh`, a throwaway, restored from its
      copy), rule 1 naming exactly the codes of the pages the block adds
      (E0088 aside, retired and not emitted); then the block, and
      `security` and `errors` green with the pages. At Task 5, also
      `LINKED_TO_COME` emptied (a throwaway): the shape test names E0001's
      link to E0092, a page to come (decision 25).
    - **Task 10** by its checks (decision 28).
    The examples test's reds are the mutants (decision 34): it has no
    throwaway of its own, since every page the tasks add is meant to pass
    it.
25. **Task 4's form of the test** **(differs from spec §3.5.3's "every
    relative link in a page names an existing page" at Task 4, and from
    §7 item 6's `NO_EXAMPLE` with E0091):** four pages link to a page a
    later task adds: E0001 (Task 5) links E0092 (Task 7), E0075 (Task 6)
    E0090 (Task 7), E0080 (Task 6) E0900 (Task 8), and E0093 (Task 7)
    M0003 (Task 9). So Task 4's `errors.rs` is the tip's with
    `LINKED_TO_COME = ["E0090", "E0092", "E0900", "M0003"]`: a relative link
    to one of these is allowed while it has no page, and one with a page is
    a problem ("take X off LINKED_TO_COME"); Task 7 shortens it to E0900
    and M0003, Task 8 to M0003, and Task 9 removes it and its two readers.
    `NO_EXAMPLE` is empty at Task 4, since its rule refuses a code with no
    page (`b35ad61b`), and E0091 joins it at Task 7 with its page. The
    pages are exactly the tip's at every task; the test's final form is
    the tip's from Task 9 on. The split agent's choice, kept by the main
    session (decision 19); the amendment's item 7.
26. **The rehearsal and the replay** (6.7a's decision 23): before
    execution, this plan's own text, its patches inlined, is applied in a
    detached tree on `fa4acd56` (removed after; no build there): the plan's
    commit, every block by `patch_block` (Task 2's in its three steps), the
    dates by `redate.sh`, Task 10's checks and each commit; every tree its
    split commit's but for `docs/superpowers` and the eight dated lines,
    which hold the day where the split holds the placeholder; once on one
    day and once across a turned day (the plan's commit and Task 10 dated
    before midnight and checked or committed after). Then the replay: the
    plan followed step by step on a local branch from `fa4acd56`, every
    red, green and figure as the tasks give them, from the step before
    Task 0 to Task 11, Step 8. What they find is this plan's text, each
    point fixed here and named. The rehearsal, on 2026-12-20, on this plan's
    text as the replay followed it, in detached worktrees of `fa4acd56`
    under `$P/plan67b/rehearsal/` (removed after; no build there): one run
    with every day 2026-12-20, one across a turned day (the plan's heading
    dated at 23:59 on 2026-12-20 and committed on 2026-12-21; Task 10's
    records dated and checked at 23:58 and 23:59 and committed at 00:00:30),
    each turn set right by this plan's own commands as written, each run's
    last line `treecheck: ok` (Checked; `$P/plan67b/rehearsal-same.log` and
    `$P/plan67b/rehearsal-turn.log`). Both runs printed findings 1 and 2
    below. The replay, on `replay/6-7b` from `fa4acd56`
    (`$P/plan67b/replay/`: the ledger, the env file and `exec67b/`): the
    plan's commit `96eaa8d0` and Tasks 1 to 10, `a769a8c6` to `ce6da595`,
    all on 2026-12-20 (UTC), no amend needed; the user's question of the
    step before Task 0 reached and not asked, the subagent-driven default
    taken; each task's tree its split commit's outside `docs/superpowers`,
    Task 10's but for the eight dated lines; every red, green and check as
    the tasks give them, to Task 11, Step 8; each step's figures in its
    Expected ("The replay printed"). The replay followed the text of
    `96eaa8d0`, this plan as its branch committed it; of the commands in the
    steps it ran, the only changes since are Task 11, Step 4's `cut`
    (finding 3) and Step 7's command and `netcut.sh` (finding 4), then,
    after the re-cut and the fact-check of 2026-12-21: `netcut.sh`'s
    inside checks (decision 34), `NV` before each `nova fmt --check` and
    its line in the env file (Global Constraints), the split's new
    commits in the commands that name them (Task 0, Step 1; each task's
    `git diff --stat`; Task 10, Step 5; Task 11, Step 8) and
    `diffrule71.py`'s rule (decision 40); the rest is wording and the
    replay's figures. The replay ran on the split before the re-cut
    (decision 17): Tasks 3 to 9's trees lack the smoke test's change and
    Task 10's ADR 0071's five lines besides, which no cargo command, test,
    `nova fmt` or playground build reads; so its reds, greens, counts and
    times stand, and the figures that count files or lines (the file
    rule's, Task 3's `git status`, `recchk`'s, `cites`', the commits' and
    the tree's) are the new split's in each step, the replay's kept beside
    them as the replay's. The fix pass found no reason to replay again.
    Its departures, none touching a
    tree or a figure: a runner of its own for each task's checks,
    `$P/exec67b/checks.sh`, each command as the Conventions write it, timed
    by the shell's `SECONDS` (`/usr/bin/time` is not on this machine); its
    branch made by `git branch replay/6-7b fa4acd56` before the checkout, in
    place of this plan's branch; the rehearsal's commits made with commit
    signing turned off through `GIT_CONFIG_*` variables in its own
    environment, the repository's config untouched; and, for `thai71.py`, a
    copy of the record in the rehearsal's scratch directory, as its
    `$P/s65-answers.md`. What it found was this plan's text and one script,
    none the code, each point now fixed here:
    - **`recchk`'s count with the message** (finding 1; Task 10, Step 4):
      `recchk: 572 lines read`, not 569: the records' 569 (the nine tracked
      records' 96 added lines and ADR 0071, untracked, read whole, its 472
      lines and the empty element after its last newline) and the message's
      three (its subject, the blank line and the empty element, its two
      trailers skipped). The check printed `recchk: ok`; the step now
      expects 572.
    - **The tree, counted** (finding 2; Task 11, Step 8): ` 100 files
      changed, 6062 insertions(+), 20 deletions(-)`, not 6060. ADR 0071 is
      472 lines since the main session's `191cdd60` added two to its §13
      (decision 17), so the records add 568 lines and remove 2 (Task 10's
      commit printed ` 10 files changed, 568 insertions(+), 2
      deletions(-)`), the patch `t10-records` is 689 lines and the thirteen
      7,223. Task 10's Files, the Base's breakdown, decision 23's table,
      Review Focus 10 and amendment item 11 said so, and since the re-cut
      say its figures: 573 and 2, 694, 7,250, ADR 0071 477 lines, the tree
      101 files, 6,076 and 21 (decision 17).
    - **The playground's last line** (finding 3; Task 11, Step 4): `cut
      -c1-40` printed `playground (Node v22.23.5): loaded in 5.`, the prefix
      being 37 characters, its space and the load time's first digits after
      it; the command now cuts to 37, the prefix's own length, and expects
      the prefix alone. The step passed (`exit 0`, `type_error 49.3 ms`).
    - **`netcut.sh`'s proof did not stop it** (finding 4, a safety defect;
      Task 11, Step 7, and decision 34): its `--inside` branch printed the
      interfaces and the connect's verdict, `succeeded: stop` among its
      forms, then ran `errors-final` and mutant 21 whatever it had printed;
      and it tried 192.0.2.1 alone, not the loopback, where the session's
      HTTPS proxy listens on the host. The replay read the script before
      running it, proved the cut first by itself in a fresh `unshare -rn`
      (interfaces `lo`; 192.0.2.1:443 and 127.0.0.1:443 both `ENETUNREACH`
      at once), then ran the script as it stood. The script now proves the
      cut before anything else runs, in a namespace of its own, and again
      first inside the namespace where the binaries run: the interfaces `lo`
      alone, and connects to 192.0.2.1:443 and 127.0.0.1:443, each failing
      at once, under a second; any part failing prints its line ending
      `stop` and exits 1 there, before the builds, the edit and either
      binary, and the script exits with the namespace's status (since the
      fact-check, 1 unless the namespace exited 0 having seen
      `errors-final` green and mutant 21 caught; decision 34).
27. **The records' days** (decision 15): the split carries the placeholder
    `2026-12-..` in the eight own dates, seven lines: ADR 0071's Status
    (`docs/adr/0071-the-error-index-and-its-link.md:5`); the plan's 6.7b
    note (`docs/phase-6-plan.md:866`); the master spec's two notes, the
    Phase-6 note and the item under §5.3
    (`nova-spec/00-MASTER-SPEC.md:1062` and `:1133`); the catalog's
    (`nova-spec/12-TYPESYSTEM.md:477`); and ADR 0062's, 0064's and 0065's
    (`docs/adr/0062-phase-6-scope.md:169`,
    `docs/adr/0064-the-stability-promise.md:659`,
    `docs/adr/0065-before-the-freeze.md:534`). `redate.sh`, written in
    Task 10, writes the commit's day there, checks each by its words, and
    leaves the six lines of history as they are: ADR 0071's spec approval
    (`:7`, 2026-12-20), the prototype's measures (`:18`, 2026-12-20), 6.7's
    brainstorm (`:25`, 2026-12-19) and 6.7b's (`:32`, 2026-12-20); and the
    plan note's M1 (`:869`, 2026-12-20) and the prototype's measures
    (`:897`, 2026-12-20). File names that hold a day (the spec's and this
    plan's, `2026-12-20-phase-...`) are names. On 2026-12-20 history and an
    own day could be one: only the words tell them apart. A day that turns
    between `redate.sh` and the task's checks shows as `redate: FAILED` on
    the new day, and `redate.sh` runs again first; a commit that falls on a
    later day than its `redate.sh` takes its own day, which an amend keeps,
    by `redate.sh` again, and is amended before Task 11, `git status
    --short` empty after. The CHANGELOG's entry, `CONTRIBUTING.md` and
    `docs/stability.md` carry no day. The split's `redate.sh` is this
    plan's, byte for byte (it also takes the placeholder as DATE, the
    split's own use).
28. **What Task 10 runs:** no build or test reads `docs/adr/*`, the Phase 6
    plan, the master spec, the catalog, `CHANGELOG.md`, `CONTRIBUTING.md`
    or `docs/stability.md`, so **Task 10 runs no suite** (6.7a's decision
    25): its checks are `redate.sh`, the records' citations (`cites71.py`),
    the records' rule (`recchk71.py`), the Thai quotes against the spec's
    §11 and the main session's record (`thai71.py`, `RECORD` the record),
    the file rule, and `release-notes.sh`, whose 0.5.0 output does not
    change. Task 11's suite at the last commit holds it. **(differs from
    the split,** which ran `S` and `SH` at `f7513448`: `3022 1 9 120` and
    73 passed, 3 ignored.)
29. **The toolchains:** both Clippy commands, `cargo doc` with warnings
    denied and the checks on the local stable (1.97.0) at each of Tasks 1
    to 9, as CI writes them with `--workspace` added; there is no other
    stable here, so CI's Clippy job is the first on CI's. The Playground
    job's wasm32 Clippy, as `ci.yml` writes it, at Task 2 (the renderer
    the playground builds) and Task 11; the playground built for wasm32
    with its profile, its page by `tools/playground/build.mjs` without
    `--wasm-opt` (binaryen is not here, and nothing is installed), and
    `node tests/playground/node.mjs` on it, at Task 11, as part 3 and the
    split ran them; `tests/browser/playground.mjs` is CI's (part 3 ran it
    with the machine's Playwright, beyond the spec; this plan does not,
    since it would read a browser this plan does not name). Rust 1.78's
    `cargo check --locked --workspace --offline` under
    `RUSTUP_TOOLCHAIN=1.78` and `RUSTFLAGS="-D warnings"` once, at the last
    commit, its own target directory `$P/exec67b/msrv-target`, removed
    after; if 1.78 cannot read the index offline, the executor stops that
    line, records it, and CI's MSRV job settles it; no step goes online.
    Task 0 checks that `1.78.0` is not there, that `RUSTUP_AUTO_INSTALL`
    is `0`, and that `unshare -rn` runs.
30. **This plan's commit and its day:** the file
    `docs/superpowers/plans/2026-12-20-phase-6-7b-the-error-index.md`, the
    name ADR 0071 gives it (spec R1); its text `$P/plan67b/plan-inlined.md`,
    the draft with its thirteen patch blocks inlined, which the main
    session writes and checks before that step (each block taken back out
    by the env file's `block`, byte for byte its patch); the spec's
    amendment appended in the same commit, headed `## Amendment (DAY)`, DAY
    the commit's UTC day, set by `sed` at the commit from the draft's `##
    Amendment (2026-12-..)` and checked (the step before Task 0); its items
    hold no day that a later step would make false. Its subject is spec
    §7's item 2: `Plan Phase 6.7b: the error index and the link, and the
    spec's dated amendment`.
31. **The disk:** 6.5a's rule, a reading of at least 6,451 MiB everywhere
    and 9,000 before `S`'s third run, kept so that a smaller disk stops in
    time; under 9,000, after `msrv-target`'s removal, the executor stops
    and asks. The stale artifacts in `target/debug/deps` are left (Global
    Constraints): removing them is a decision for the user, not a step of
    this plan. The split read 7,856 MiB at its start and 10,639 before
    each third run of `S`, 8,358 right after it; this machine read 10,541
    MiB on 2026-12-20 and 9,918 on 2026-12-21 (the first fact-check's
    reading; that day's readings ran from 9,903 to 9,918), and the
    replay's lowest was 8,065, right after `S`'s third run in Task 11; so
    the floors and the 9,000 MiB rule before the third run stand as they
    are.
32. **The new tests, counted, and CI's Expected:** ten in the workspace,
    the spec's count: in `nova-diagnostics`' units
    `a_code_s_url_is_its_page_on_the_site`,
    `the_renderer_ends_each_diagnostic_with_its_link` and
    `a_diagnostic_with_no_code_has_no_link` (Task 2); in `nova-doc`'s
    `an_example_reads_its_expectation_file_and_words` (Task 1); in
    `nova-lsp`'s `both_constructors_link_the_code_s_page` (Task 3); in
    `doc_test.rs` `an_error_example_block_is_neither_run_nor_warned` (Task
    1); in `security.rs` `the_code_scan_reads_literals_outside_comments_and_tests`
    and `every_emitted_code_has_a_page_and_every_page_a_code` (Task 4); and
    in the new `errors.rs`, one more result line,
    `every_page_has_its_title_status_and_sections` and
    `every_example_gives_its_code_and_every_fix_none` (Task 4). So `S` goes
    from `3012 1 9 119` at Task 0 to `3018 1 9 119` at Task 3 and `3022 1 9
    120` from Task 4 on. The smoke test's change adds no test: it changes
    one assertion of a test cargo does not run. **None is limited to a
    system:** no `cfg(unix)`,
    `cfg(windows)`, `cfg(target_os)` or `#[ignore]` on any of them, and no
    file-level gate in their files (the two `cfg` strings `t4-tests` adds
    are test data in the scan's unit); no Node. **The workflows on this
    pull request** **(differs from spec §4's "`ci.yml` alone"):** `ci.yml`,
    and the Release workflow's pull-request run, since the smoke test lies
    under `tools/vscode-nova/**`, a path of `release.yml`'s pull request
    list (`release.yml:26`; amendment item 19): every job but the three
    tag-only ones, so Build on its four targets, Package the VS Code
    extension, Write std's documentation site and Prepare the release, 7
    green, and Advisories, Attest and Publish skipped; nothing published
    (as on #161, whose three workflows, CI, Advisories and Release, gave
    29 jobs green and 3 tag-only skipped). `advisories.yml` does
    not run (no `Cargo.lock` or `deny.toml` change). CI from `main`'s run
    at `7931762d` (21
    jobs, all green: Test `3013/0/9`, `3010/0/9` and `2984/0/9` on Linux,
    macOS and Windows, 119 result lines each; the advisory `--ignored`
    step's macOS three known GC and task-root failures; Clippy's `cargo
    doc` step 7.71, 11.76 and 16.83 s; MSRV 49 s; the bootstrap S1 == S2
    == S3 7,792,288 bytes, N's `.ll` 13,046,383):
    - **21 jobs, all green.** Test `3023/0/9`, `3020/0/9` and `2994/0/9`,
      120 result lines each (the IPv6 test passes there), the `errors`
      binary's `2 passed` on each, its time read from each log (3.29 s
      here, unmeasured there: spec §9 risk 5); the advisory step as on
      `main`. **Clippy,** three legs: both Clippy runs clean on the new
      code and tests, the `cargo doc` step clean on `ERROR_INDEX`'s,
      `code_url`'s and `Example`'s docs. **MSRV (1.78):** clean, about
      `main`'s 49 s. **Selfhost:** as on `main` (N prints no note; no case
      added, M7); the bootstrap's sizes unchanged (S0's renderer is no
      part of N's code). **Playground:** the compiler built for wasm32
      renders the link; `node.mjs` and `playground.mjs` agree with the new
      `type_error.txt`; its size within ADR 0063's 5,000,000 bytes
      gzipped, about `main`'s. **VS Code extension:** green with the smoke
      test's new assertion, the client giving E0010's code as `{ value,
      target }` with its page; a red there on that test means the client
      gives the code otherwise than as read from vscode-languageclient
      10.1.2, or the server sent that diagnostic no `codeDescription`, and
      goes to the user with the job's lines (amendment item 19; Task 11,
      Step 12). Its `npm run compile` is the first check of the new
      expression with typescript 5.9.3, the version the lock pins (the
      main session's check was `tsc` 6.0.2; decision 24): a type error
      there goes to the user the same way. **Browser, Installed nova,
      Packaged nova, Rustfmt, Dependencies:** as on `main` (no test of
      theirs compares a diagnostic's whole text, spec §2.6; the smoke test
      compares the code alone, its form changed by `codeDescription`).
    - **Release (its pull-request run):** 7 jobs green, 3 skipped, as
      above; its Prepare writes the notes of 0.5.0, the workspace's
      version, which this branch leaves as they were (Task 10, Step 4).
    - **What goes to the user:** a page whose example behaves otherwise on
      Windows or macOS (decision 42); the `errors` binary's times there;
      a Release job that is not green; any other difference from the
      figures above; a job GitHub cancels
      with no runner, its rerun on the user's word. `main`'s ruleset is
      strict, the branch up to date with `main`: if `main` moves before the
      merge, the user decides (Task 11, Step 13).
33. **GitHub, as it is now:** the main session does every push and GitHub
    action, `gh api` REST only (GraphQL and the porcelain refused): review
    threads and draft state under `repos/{owner}/{repo}/pulls/{n}/ccr/`;
    CI's runs and jobs by the actions endpoints and
    `commits/{sha}/check-runs`; a job's log by a read-only helper into
    `$P/exec67b/ci/`; the merge by `gh api -X PUT .../pulls/<n>/merge` with
    `merge_method=rebase` and the full head, after checking `main` has not
    moved; `subscribe_pr_activity` and `send_later` for waiting; a proxy
    403 on a write a denial, told to the user, never worked around. The
    server rewrote a pull request body's last lines and every `#![` as `#[`
    on #161 and #167: this body holds no `#![`, its last lines are
    expected to come back rewritten, and the body is sent once as Task 11
    gives it, re-sent once if it came back changed, read back, and the
    user told what it says; no loop.
34. **The mutants and the network cut:** 27, part 3's set
    (`mutants71.py`): the spec's 1 to 20, its 10, 11, 14, 17 and 19 in
    parts, and 19c, part 3's probe, now a mutant like the others (the test
    has caught it since `b35ad61b`); each a throwaway edit run at the last
    commit by this plan's `mutants71.py`, the tree clean after each, each
    run under a time limit of 590 s. Its `--build` first builds the
    `security` and `errors` binaries as committed, and the `security`
    binary with Task 8's form of the inventory, `NOT_YET` holding E0010
    alone (mutant 18), read from this branch's own Task 8 commit by its
    subject and written into `security.rs` for the build, then restored
    **(differs from part 3,** which read the prototype's `824dd60d`: this
    plan's draft checked that Task 8's form, `a5d414e6`'s in the split, so
    edited, is `824dd60d`'s so edited, byte for byte; the re-cut's
    `cfcacadc` holds the same `security.rs`); then `nova`. By
    kind, each with what part 3 saw:
    - **The inventory:** 1 E0010's page removed (rule 1, and the index's
      row naming no page); 2 `Diagnostic::error("E0108", "x")` in a
      non-test function of `nova-typeck` (rule 1, naming
      `crates/nova-typeck/src/check.rs:8588`; the crate still checks); 3
      E0012's page renamed E0112, its title left (rule 1 for E0012, rule 2
      for E0112, the shape test's title line); 13 E0010's page marked
      retired (rule 2); 18 E0010 left on `NOT_YET` after its page (the
      stale-list check).
    - **The examples:** 4 E0012's failing block given E0010's program; 5
      E0010's fix given `let s: String = 1`; 6 E0103's fix keeping `n * 2`
      as a statement (a warning in a fix); 15 E0021's page, a warning,
      saying `**Error.**`; 16 E0084's failing block without `test`.
    - **The link:** 7 `notes` without its last `chain` (the units,
      `doc_test.rs`, `the_same_as_nova_driver.rs`, `run_tests.rs`, the
      examples' link check, and `node.mjs` on the playground built for
      wasm32); 8 `code_url` returning `Some` for `""`; 9 the two `chain`s
      swapped; 10a the address `http://`, 10b `/nova/error/`; 20 a bare
      `https://` address in `code_url`'s doc (red under `RUSTDOCFLAGS=-D
      warnings`, a warning without it).
    - **The language server:** 11a `codeDescription` dropped from
      `lsp_diagnostic` (the unit, `lsp_fixes.rs`); 11b from
      `diagnostics_for` (the unit, `lsp.rs`).
    - **The block kind:** 12 `error=` read as an unknown word (the
      `classify` units, the doc-test integration test, the shape test).
    - **The shape:** 14a a row missing from the index, 14b two rows out of
      order; 17a a `file=../x.nova`, 17b a hidden line in an example, 17c a
      plain `nova` block in an explanation.
    - **E0091 and `NO_EXAMPLE`:** 19a E0091's page given an example block
      (the shape test's exception rules; the examples test, which skips
      it, still green); 19b E0010 put on `NO_EXAMPLE`; 19c E0999, a code
      with no page, put on it.
    Part 3 ran all 27 as expected on the final tree, 0.2 to 27.8 s each
    (`$P/proto67b/p3/mutants.txt`). **Mutant 21** (a binary route without
    `NOVA_INDEX`) and **the `errors` binary with the network cut** are
    `netcut.sh`'s (spec §6 item 8): `unshare -rn`, the namespace proven (its
    interfaces `lo` alone, and a connect to 192.0.2.1:443 and one to
    127.0.0.1:443, the loopback where a session's HTTPS proxy listens, each
    failing at once), first in a namespace of its own before anything else
    runs and again first inside the one where the binaries run, the script
    exiting 1 at any part that fails, before mutant 21 (the replay's finding
    4, decision 26); the committed binary inside it green, and mutant 21's
    binary inside it red on seven `index` and `package` examples; mutant 21
    never runs with the network up. **The script exits 0 only when all of
    that holds** (the fact-check's finding, 2026-12-21): inside, a
    `errors-final` that does not exit 0 with its two tests passed exits 1
    before mutant 21 runs; a mutant 21 that exits 0, or names no failing
    example, or one that is not an `index` or `package` example (its
    page's fence carrying neither word), exits 1; outside, any status but
    0 from the namespace exits 1. Before it, the script exited with the
    namespace's status, and the namespace ended `exit 0` whatever the two
    binaries gave. The main session ran the proof alone on 2026-12-20,
    after the replay: `netcut.sh --prove` inside `unshare -rn` printed
    `interfaces: lo` and both connects `ENETUNREACH`, `exit 0`; outside a
    namespace, its first check alone, evaluated with no connect, reads `lo
    ifb0 ifb1 eth0` and stops. The inside's new checks were tried on the
    replay's own outputs with the proof stubbed and stand-in binaries
    (Task 11, Step 7); the whole script runs first at execution. Task 11,
    Steps 6 and 7 expect `27 27 27` and netcut's lines.
35. **What no test holds, and what is left to CI:** whether a page is true
    (the review's, R18); mutant 21's form, a binary route without
    `NOVA_INDEX` (the review's; `netcut.sh` once); the scan's blind spots
    (Review Focus 7); Windows' and macOS' runs of the examples and their
    times; the MSRV job's wasm32 check under 1.78; the Playground job's
    `wasm-opt` build and its pinned Playwright; the VS Code extension's
    smoke test, which now holds what the client makes of `codeDescription`
    (`{ value, target }`, E0010's page) but runs on CI alone (decision 24);
    how VS Code draws that link, which no test runs; whether the address
    answers, which is 6.8's deploy (M6).
36. **A failure outside a block:** a failure of any test outside the
    task's blocks, the IPv6 test aside (6.6's decision 86): that run of `S`
    once more; then the test alone five times, `S --lib -- <name> --exact`
    for a library's test or `S --test <target> -- <name> --exact` for an
    integration test's, each logged; passing each time, it goes in the
    ledger as a flake (6.5b's TLS tickets test flaked once so under load,
    6.6's ruling (aa)), and the task goes on; failing again, stop for the
    main session. No code changes for it.
37. **The review and its fixes:** the records come before the review (spec
    §7), so three fresh read-only reviewers read the branch's diff from
    `fa4acd56`, the spec with its amendment, this plan and the records, the
    Review Focus first, in parallel (decision 21): **R** the Rust against
    spec §3 and the records against §8 (Review Focus 2 to 8 and 10); **A**
    pages E0001 to E0089; **B** pages E0090 to P0002 and M0001 to M0017
    and `README.md` (Review Focus 1, each with the doubts of its pages).
    No reviewer runs cargo or a test: the examples test's result is read
    from Step 2's log; a reviewer's `nova` runs go through `NV` with its
    own `NVTAG`, so its home is its own (Task 11, Step 9). Then one fix
    pass. A fix is test first where a test can show it (a
    page's example or fix by the examples test, a mutant for a rule); a
    page's prose fix runs the examples test again; a fix that changes what
    a record says, or moves a line one cites, brings it and `cites71.py`'s
    rows up to date in the same commit, `6.7b: the review's fixes`, each
    keeping the day Task 10 gave it; a fix that adds a dated line adds its
    row to `redate.sh`'s history. If a reviewer's report file is refused,
    its final message carries the report.
38. **The pull request:** its title spec §7's, "Phase 6.7b: the error
    index, and the link in each diagnostic"; not a draft (R20); its body
    as 6.7a's (Summary, Changes, Testing, Stability, Phase Gate Criteria),
    from the ledger, naming the spec with its amendment's day, this plan
    and ADR 0071, no local path, no person (the user is "the
    maintainer"), no model identifier outside its last three lines, no
    `#![`; it says what this pull request's CI shows first (decision 35);
    it ends as Task 11 gives it; sent once, re-sent once if the server
    changed it, read back (decision 33).
39. **The merge:** by rebase, on the user's word, pinned to the head's full
    40 hex digits, after `git fetch origin main` shows `main` at
    `7931762d`, the spec commit's parent; if it moved, stop and ask the
    user (`main`'s ruleset asks for the branch up to date). Never
    auto-merge. `main`'s new hashes go in the ledger; Task 12 follows.
40. **What this plan leaves out of 6.7a's, and what it adds**
    **(differs from 6.7a's plan):** no `docsred.sh` per crate and no
    compiler count (6.7b's docs tasks add pages, and their red is the
    inventory's rule 1, `invred.sh`); no rustdoc fixes, rule 9 or CI step
    (6.7a's; no workflow changes here); no `BuildCmd` allow; **the diff
    rule becomes a file rule:** 6.7a's `diffrule70.py` held L8 (comment
    lines alone), which has no 6.7b counterpart, so `diffrule71.py` holds
    that the pull request changes only the files spec §3 to §8 name and
    the VS Code extension's smoke test (amendment item 19; this plan's fix
    pass added it to the rule's tests, which the re-cut's diff had
    failed), 101 (the split's, with the working tree read when no commit
    is given); no
    PyYAML; no `clang-18` command, release walk, `dedup.py` or network
    step. **It adds** `invred.sh` (the inventory's and the links' reds),
    `netcut.sh` (the network cut and mutant 21), Task 2's code block in
    three steps, the playground built for wasm32 and `node.mjs` (Task 11),
    the wasm32 Clippy at Task 2, and `cargo doc` with warnings denied in
    every task's checks (the Clippy job's step since 6.7a). What stays is
    6.7a's form: the env file, the ledger, `S` in three runs and `SH`, the
    checks at each task, the records' scripts, the mutants at the last
    commit, the review, the user's word for the push and the merge.
41. **The gate** (spec §12), after `main`'s CI and the checks on `main`
    (Task 12), for the user, item by item, from the ledger: merged by
    rebase on their word, CI green on the pull request and on `main`'s
    merged commit; the plan's gate item 3, its 6.7b parts
    (`docs/phase-6-plan.md:56-57`): every code a diagnostic can carry has
    an error-index entry, the 75 emitted codes' pages and E0088's retired,
    held by `every_emitted_code_has_a_page_and_every_page_a_code`; each
    rendered diagnostic its link, held by the renderer's units, the exact
    texts, the examples' rendered text and `run_tests.rs`' assertion; the
    language server's `codeDescription` (decision 6 of the plan), held by
    `both_constructors_link_the_code_s_page` and `lsp.rs`' `codes`, and in
    the editor by the VS Code extension's smoke test, CI's; what
    the decisions add: every page's example gives its code and its fix
    compiles clean, through S0 (M7, Fix), E0091 the one exception, held
    by `every_example_gives_its_code_and_every_fix_none`; the pages' shape
    and the index page held by `every_page_has_its_title_status_and_sections`;
    the block kind (M4); the link last, none for an empty code (M2); the
    playground's text (M3); every page read by the fresh review (R18); CI
    green on three systems; ADR 0071 and §3.6's notes merged, the plan's
    6.7 in four (M1), `docs/stability.md` saying what the index is and
    that its address is not promised (URL promise). Gate item 3's other
    parts are 6.7b2's (std's documentation tests with `std/dom`) and
    6.7c's; the book's and the site's are 6.8's. Then 6.7b2 waits for the
    user's word.
42. **A failure Windows or macOS finds** (spec §4, §9 risk 5): those legs
    first run on this pull request's CI, after the review's fixes are
    pushed (no draft, R20). A page whose example gives another code, a
    second code or another severity there, or a fix that does not compile
    clean there, is reported to the user with the job's lines; a fix waits
    for their word and comes in a forward commit (Task 11, Step 12):
    narrowing the example, as part 1 narrowed those that gave a second
    code (spec §6 item 1), never a system gate on the test; the records
    brought up to date in the same commit if they state the figure (ADR
    0071 §13 says its figures are local and that CI's come with the pull
    request, so CI's times go to the ledger and the gate's report, not into
    the ADR, as 6.7a's decision 39 did).

### Before Task 0: the plan's commit and the user's answer (the main session's step)

The main session does this itself, before any task runs; it is no
subagent's step.

- [ ] **Step 1: This plan's commit** (decision 30), on
  `claude/loving-archimedes-frtf5q-67b` at `fa4acd56`, `git status --short`
  empty: the plan at the path `PLAN` names (the env file's, Conventions);
  the amendment appended to the spec, a blank line before it, its heading
  dated with the commit's UTC day; then the check that the heading carries
  that day, and the commit with its two trailer lines, its subject §7's
  item 2. The env file comes in Task 0, so every tool call of this step
  starts with `P=<the scratch directory>; export P; cd <the repository>`,
  the two paths the main session's own. First the branch, each a command
  of its own:

  ```sh
  git status --short
  git checkout claude/loving-archimedes-frtf5q-67b
  git rev-parse --short=8 HEAD; git log --oneline -1
  ```

  Expected: nothing; the checkout; `fa4acd56` and `fa4acd56 docs: the Phase
  6.7b spec is approved`. Another head, or a tree that is not clean: stop,
  and nothing is committed. Then the message:

```sh
mkdir -p "$P/exec67b"
cat > "$P/exec67b/msg-67b-plan.txt" <<'EOF'
Plan Phase 6.7b: the error index and the link, and the spec's dated amendment

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  Then, each a command of its own (the plan's and the amendment's drafts
  are the main session's, in `$P/plan67b/`. The plan committed is
  `$P/plan67b/plan-inlined.md`, not `plan-draft.md`, whose thirteen patch
  blocks each hold a one-line placeholder: before this step the main
  session writes `plan-inlined.md` from the draft, each placeholder line
  replaced by its patch's text, `$P/split67b/patches/<name>.patch`, and
  checks that the env file's `block` takes each patch out of it byte for
  byte, so that the committed plan holds no placeholder. `cp` copies the
  plan byte for byte; the amendment's draft heading reads `## Amendment
  (2026-12-..)`, which the `sed` matches with its dots):

  ```sh
  mkdir -p docs/superpowers/plans; cp "$P/plan67b/plan-inlined.md" docs/superpowers/plans/2026-12-20-phase-6-7b-the-error-index.md
  sed -n '1p' "$P/plan67b/spec-amendment.md"
  { printf '\n'; sed "1s/^## Amendment ([0-9.-]*)$/## Amendment ($(date -u +%F))/" "$P/plan67b/spec-amendment.md"; } >> docs/superpowers/specs/2026-12-20-phase-6-7b-the-error-index-design.md
  grep -c "^## Amendment ($(date -u +%F))$" docs/superpowers/specs/2026-12-20-phase-6-7b-the-error-index-design.md
  git add docs/superpowers; git status --short
  git commit -F "$P/exec67b/msg-67b-plan.txt"
  TZ=UTC git log -1 --date=format-local:%Y-%m-%d --format=%ad; sed -n 's/^## Amendment (\([0-9-]*\))$/\1/p' docs/superpowers/specs/2026-12-20-phase-6-7b-the-error-index-design.md
  ```

  Expected: `## Amendment (2026-12-..)`; then `1`, or `0` if the day turned
  between the `sed` and the count, the heading holding the day before: not
  a stop, and the append is not run again; the steps go on, the last line
  shows the two days, and the turn's commands below set the heading right
  (decision 26); `A` the plan and `M` the spec, alone; the commit, ` 2
  files changed, 12898 insertions(+)`: the committed plan's lines plus 1
  (the blank line before the amendment) plus the amendment's, `wc -l` of
  `$P/plan67b/plan-inlined.md`, 12,649 (this draft's 5,412 lines, less its
  thirteen placeholder lines, plus the patches' 7,250), and of
  `$P/plan67b/spec-amendment.md`, 248: 12,649 + 1 + 248; then the same
  day twice (the commit's and the heading's). **If the day turned
  between the heading and the commit** (the two days differ), the heading
  takes the commit's own day, which an amend keeps, and the commit is
  amended, before Task 0, each a command of its own. The `sed` rewrites the
  one heading in place; running the append again would add a second
  amendment:

  ```sh
  sed -i "s/^## Amendment ([0-9]\{4\}-[0-9][0-9]-[0-9][0-9])$/## Amendment ($(TZ=UTC git log -1 --date=format-local:%Y-%m-%d --format=%ad))/" docs/superpowers/specs/2026-12-20-phase-6-7b-the-error-index-design.md
  git add docs/superpowers; git status --short
  git commit --amend -F "$P/exec67b/msg-67b-plan.txt"
  git status --short; grep -c '^## Amendment (' docs/superpowers/specs/2026-12-20-phase-6-7b-the-error-index-design.md
  TZ=UTC git log -1 --date=format-local:%Y-%m-%d --format=%ad; sed -n 's/^## Amendment (\([0-9-]*\))$/\1/p' docs/superpowers/specs/2026-12-20-phase-6-7b-the-error-index-design.md
  ```

  Expected: nothing; `M` the spec alone; the amended commit, its `Date:`
  the first commit's; nothing and `1` (one amendment: the spec, as
  approved, has none); then the commit's day twice. The replay printed each
  line as here on 2026-12-20, on its own branch, `replay/6-7b`, made by `git
  branch replay/6-7b fa4acd56` before its checkout, in place of this plan's
  branch (decision 26): nothing; `fa4acd56` and `fa4acd56 docs: the Phase
  6.7b spec is approved`; `## Amendment (2026-12-..)`; `1`; `A` the plan and
  `M` the spec; its commit `96eaa8d0` (` 2 files changed, 12078
  insertions(+)`) at 13:23:09 UTC; and `2026-12-20` twice. The day did not
  turn, so no amend (the rehearsal ran the turn, decision 26).
- [ ] **Step 2: One question.** The main session asks the user how to
  execute this plan: subagent-driven, which its header recommends, or
  inline. Nothing starts until the user has answered. The answer goes in the
  ledger (Task 0, Step 5). The replay reached the question and did not ask
  it, taking the default, subagent-driven (decision 26).

### Task 0: The baseline

**Files:** none in the repository. `$P/env67b-exec.sh`, `$P/exec67b/`,
`$P/ledger-67b.md`.

- [ ] **Step 1: The env file, and the scripts every task uses.** Write
  `$P/env67b-exec.sh` with the Conventions' text, `P` and the repository's
  path filled in; `bash -n` it; then, in every tool call from here on,
  `source "$P/env67b-exec.sh"` first. It prints nothing; `grep nova-limit
  /proc/self/cgroup` prints `N:pids:/nova-limit`. Then `diffrule71.py`, the
  file rule (decision 40):

```sh
cat > "$P/exec67b/diffrule71.py" <<'NOVA_67B_EOF'
#!/usr/bin/env python3
"""diffrule71.py [BASE [TIP]]: 6.7b's file rule (the split's diffrule71.py,
its copy adapted: the working tree when no TIP is given, and no SPLIT
form), in place of 6.7a's diffrule70.py, whose rule, comments and
attributes alone, was 6.7a's spec's §3.8 and has no 6.7b counterpart.

The files that differ between BASE (default fa4acd56, the spec's commit)
and TIP (a commit; when no TIP is given, the working tree, its untracked
files included) are only the spec's (§3.3 to §3.6, §7, §8): the six
source files of the link, the block kind and the language server; the six
test files of §3.5.1 and the VS Code extension's smoke test, which reads
the code as the link the client makes of it (the spec's amendment);
`tools/playground/examples/type_error.txt` (§3.5.7);
`docs/errors/`, its README.md and a page per code, `<CODE>.md`, none of
the five catalog-only codes (M5); and the ten records. No Cargo.toml or
Cargo.lock, nothing under std/, selfhost/, .github/ or another crate.
`docs/superpowers/` (the spec and this plan) is left out. Prints each
group's count and `diffrule: ok N files` or `diffrule: FAILED (N)`; it
reads with `git diff` and `git ls-files`, and writes nothing."""
import re
import subprocess
import sys

args = sys.argv[1:]
BASE = args[0] if args else "fa4acd56"
TIP = args[1] if len(args) > 1 else None
CODE = {"crates/nova-diagnostics/src/lib.rs", "crates/nova-diagnostics/src/render.rs", "crates/nova-doc/src/lib.rs",
        "crates/nova-doc/src/markdown.rs", "crates/nova-lsp/src/code_action.rs", "crates/nova-lsp/src/convert.rs"}
TESTS = {f"crates/nova-cli/tests/{n}.rs" for n in ("doc_test", "errors", "lsp", "lsp_fixes", "run_tests", "security")}
TESTS.add("tools/vscode-nova/test/suite/smoke.test.ts")
TEXT = {"tools/playground/examples/type_error.txt"}
RECORDS = {"docs/adr/0071-the-error-index-and-its-link.md", "CHANGELOG.md", "CONTRIBUTING.md", "docs/stability.md",
           "docs/phase-6-plan.md", "nova-spec/00-MASTER-SPEC.md", "nova-spec/12-TYPESYSTEM.md",
           "docs/adr/0062-phase-6-scope.md", "docs/adr/0064-the-stability-promise.md",
           "docs/adr/0065-before-the-freeze.md"}
NEVER = {"E0003", "E0030", "E0031", "E0040", "E0050"}
PAGE = re.compile(r"^docs/errors/([EMLPW]\d{4})\.md$")


def git(*a):
    return subprocess.run(["git", "-c", "core.quotepath=off", *a], capture_output=True, text=True,
                          encoding="utf-8", check=True).stdout


def files():
    if TIP:
        out = git("diff", "--name-only", BASE, TIP)
    else:
        out = git("diff", "--name-only", BASE) + git("ls-files", "--others", "--exclude-standard")
    return sorted({f for f in out.split("\n") if f and not f.startswith("docs/superpowers/")})


def group(f):
    if f in CODE:
        return "code"
    if f in TESTS:
        return "tests"
    if f in TEXT:
        return "text"
    if f in RECORDS:
        return "records"
    if f == "docs/errors/README.md":
        return "index"
    m = PAGE.match(f)
    if m and m.group(1) not in NEVER:
        return "pages"
    return None


bad = 0
counts = {}
fs = files()
for f in fs:
    g = group(f)
    counts[g] = counts.get(g, 0) + 1
    if g is None:
        print(f"diffrule: FAIL {f}: not a file 6.7b's spec changes")
        bad += 1
print(f"diffrule: {BASE}..{TIP or 'the working tree'}: {len(fs)} files"
      + "".join(f"{', ' if i else ': '}{g} {n}" for i, (g, n) in enumerate(sorted(counts.items(), key=str))))
print(f"diffrule: ok {len(fs)} files" if not bad else f"diffrule: FAILED ({bad})")
sys.exit(1 if bad else 0)
NOVA_67B_EOF
```

  and `invred.sh`, the reds of Tasks 4 to 9 (decision 24): the inventory's
  rule 1 with `NOT_YET` emptied, or with a pages' block's `security.rs`
  alone before its pages, and the shape test with `LINKED_TO_COME` emptied,
  each a throwaway of one test file, copied aside first and restored from
  the copy:

```sh
cat > "$P/exec67b/invred.sh" <<'NOVA_67B_EOF'
#!/usr/bin/env bash
# invred.sh NAME: a red of the error index's tests, by a throwaway of one
# test file, restored after (the plan's decision on test first), as the
# split's docs_red.sh and its throwaways ran them. Three forms:
#   t4-tests  `NOT_YET` emptied in crates/nova-cli/tests/security.rs: rule 1
#             of the inventory must name exactly the codes `NOT_YET` held.
#   tN-docs   the block's crates/nova-cli/tests/security.rs alone, from
#             $P/exec67b/tN-docs.patch (which `block tN-docs` wrote), applied
#             by `git apply --include`: its codes off `NOT_YET` (at Task 9 the
#             list gone) before their pages; rule 1 must name exactly the
#             codes of the pages the block adds, E0088 (retired) aside.
#   linked    `LINKED_TO_COME` emptied in crates/nova-cli/tests/errors.rs, at
#             Task 5's tree: the shape test names the link to a page to come.
# Each: the file copied to $P/exec67b/NAME-saved first; the throwaway; the
# disk read and logged; the test run alone (`cargo test --locked --workspace
# --no-fail-fast --test X NAME`, as the env file's S runs it), its log
# $P/exec67b/NAME-red.txt; what it names printed; the file restored from its
# copy, byte for byte (`cmp`), so that a task's uncommitted block stays as
# it was; and `git status --short` printed, which must list the task's own
# files alone, as its step says. Run from the repository's root with the
# env file sourced (it reads P and TMPDIR); it writes nothing else.
set -uo pipefail
name=${1:?usage: invred.sh t4-tests | tN-docs | linked}
log="$P/exec67b/$name-red.txt"
sec=crates/nova-cli/tests/security.rs
errs=crates/nova-cli/tests/errors.rs
disk() { { echo "$name red: $1"; df -m / | tail -1; } >> "$P/exec67b/logs/df.log"; tail -n 1 "$P/exec67b/logs/df.log"; }
clean() { find "${TMPDIR:?}" -mindepth 1 -maxdepth 1 -exec rm -rf {} +; }
run() { NOVA_REQUIRE_NODE=1 cargo test --locked --workspace --no-fail-fast --test "$1" "$2" > "$log" 2>&1; echo "invred: $name: exit $?; $(grep '^test result' "$log")"; }
named() { grep -o '^[EMLPW][0-9]\{4\} is emitted at .* is missing$' "$log" | cut -c1-5 | LC_ALL=C sort | paste -sd' ' -; }
others() { awk '/disagree:$/ {f = 1; next} /^a new code needs its page/ {f = 0} f' "$log" | grep -vc ' is emitted at .* is missing$'; }
save() { cp "$1" "$P/exec67b/$name-saved"; }
case "$name" in
  t4-tests)
    file=$sec; save "$file"
    want=$(python3 -I -c 'import re, sys; t = open(sys.argv[1], encoding="utf-8").read(); m = re.findall(r"const NOT_YET: &\[&str\] = &\[([^\]]*)\];", t); print(" ".join(sorted(re.findall(r"\"([EMLPW]\d{4})\"", m[0]))) if len(m) == 1 else "NOT FOUND")' "$file")
    python3 -I -c 'import re, sys; p = sys.argv[1]; t = open(p, encoding="utf-8").read(); n = re.subn(r"const NOT_YET: &\[&str\] = &\[[^\]]*\];", "const NOT_YET: &[&str] = &[];", t); open(p, "w", encoding="utf-8").write(n[0]); print(f"invred: NOT_YET emptied ({n[1]} list)")' "$file"
    ;;
  t[5-9]-docs)
    file=$sec
    patch="$P/exec67b/$name.patch"
    [ -s "$patch" ] || { echo "invred: $patch is missing: run block $name first"; exit 1; }
    want=$(grep -o '^+++ b/docs/errors/[EMLPW][0-9]\{4\}\.md$' "$patch" | sed 's#^+++ b/docs/errors/##; s#\.md$##' | grep -v '^E0088$' | LC_ALL=C sort | paste -sd' ' -)
    git diff --quiet -- "$file" || { echo "invred: $file differs from HEAD: stop"; exit 1; }
    save "$file"
    git apply --include="$file" "$patch" || { echo "invred: the block's $file does not apply: stop"; exit 1; }
    echo "invred: $name: $file $(git diff --numstat -- "$file" | awk '{print "+" $1 " -" $2}')"
    ;;
  linked)
    file=$errs; save "$file"
    python3 -I -c 'import re, sys; p = sys.argv[1]; t = open(p, encoding="utf-8").read(); n = re.subn(r"const LINKED_TO_COME: &\[&str\] = &\[[^\]]*\];", "const LINKED_TO_COME: &[&str] = &[];", t); open(p, "w", encoding="utf-8").write(n[0]); print(f"invred: LINKED_TO_COME emptied ({n[1]} list)")' "$file"
    ;;
  *) echo "invred: not a form: $name"; exit 1 ;;
esac
clean; disk "before the test"
if [ "$name" = linked ]; then
  run errors every_page_has_its_title_status_and_sections
  sed -n '/^the error index.s pages are not as/,/^note: run with/p' "$log" | sed '$d'
else
  run security every_emitted_code
  got=$(named)
  echo "invred: rule 1 names $(echo "$got" | wc -w): $got"
  [ "$got" = "$want" ] && echo "invred: exactly the codes asked" || echo "invred: NOT the codes asked: [$want]"
  echo "invred: other lines in the message: $(others)"
fi
cp "$P/exec67b/$name-saved" "$file"
cmp -s "$P/exec67b/$name-saved" "$file" && echo "invred: $file restored, the same bytes" || echo "invred: $file NOT restored: stop"
echo "invred: status after restore: [$(git status --short | tr '\n' ' ')]"
NOVA_67B_EOF
```

  Then, each a command of its own:

  ```sh
  bash -n "$P/exec67b/invred.sh"; echo "exit $?"
  python3 -I -m py_compile "$P/exec67b/diffrule71.py"; echo "exit $?"
  git cat-file -t 41979b36; git rev-parse --short=8 '41979b36^{tree}'
  python3 -I "$P/exec67b/diffrule71.py" fa4acd56 41979b36 | tail -n 2
  python3 -I "$P/exec67b/diffrule71.py" 07027df9 7931762d | tail -n 1
  python3 -I "$P/exec67b/diffrule71.py" | tail -n 2
  ```

  Expected: `exit 0` twice; `commit` and `99db5db2` (the split's last
  commit, the prototype's tree); `diffrule: fa4acd56..41979b36: 101 files:
  code 6, index 1, pages 76, records 10, tests 7, text 1` and `diffrule:
  ok 101 files` (the tests the six of spec §3.5.1 and the VS Code
  extension's smoke test); `diffrule: FAILED (57)` (6.7a's diff, its `.rs` files
  among them, the rule's red); `diffrule: fa4acd56..the working tree: 0
  files` and `diffrule: ok 0 files` (the working tree at the base, this
  plan and the amendment under `docs/superpowers`, which the rule leaves
  out). This plan's draft ran the first three `diffrule71.py` forms so on
  2026-12-20 (the working tree's form on the split's last commit, clean:
  its 100 files then), and the rule at each split commit (each task's
  Expected below); `invred.sh`'s readers on the split's logs (each task's
  codes, exactly); its fix pass ran the commit forms again on 2026-12-21,
  the smoke test in the rule, on the re-cut split (`ok 101 files` at
  `c0574ae9`, `FAILED (57)` on 6.7a's diff, and each task's figures
  below), and the main session's and its second fix pass's at `41979b36`,
  the third cut, `ok 101 files`. The replay printed each line as here (2026-12-20), on the split
  before the re-cut: the env file written from this plan's text, 28 lines
  (29 now, with `NV`), `bash -n` clean, `8:pids:/nova-limit`; `exit 0`
  twice; `commit` and `c977a2e5`, the tree then; and the three
  `diffrule71.py` forms' lines, the first `fa4acd56..53e2e544: 100 files`
  with `tests 6` and `ok 100 files`, the rule then not holding the smoke
  test, which that split did not change.
- [ ] **Step 2: The branch, the tools and the disk.** Each a command of
  its own: `git log --oneline -2` shows this plan's commit on `fa4acd56`;
  `git status --short` prints nothing; `rustup toolchain list` lists
  `stable-x86_64-unknown-linux-gnu` and `1.78-x86_64-unknown-linux-gnu`,
  and no `1.78.0-x86_64-unknown-linux-gnu`, and `echo
  "$RUSTUP_AUTO_INSTALL"` prints `0` (the env file's; decision 29); `rustup
  target list --installed` lists `wasm32-unknown-unknown` and
  `x86_64-unknown-linux-gnu`; `rustc -V` is `rustc 1.97.0 (2d8144b78
  2026-07-07)` and `RUSTUP_TOOLCHAIN=1.78 rustc -V` is `rustc 1.78.0
  (9b00956e5 2024-04-29)`; `node -v` is `v22.23.5`; `unshare -rn true;
  echo "exit $?"` prints `exit 0` (a namespace can be made: Task 11's
  network cut); `echo "${NOVA_INDEX-unset}"` prints `unset`; `sha256sum
  Cargo.lock` prints
  `b21f30d13219b7313eed2c08d60796d84afaffa8b292b7d70fc5ccc1813043d7`;
  `nproc` prints 4. The disk check, the log's first line: `dfchk "Task 0
  Step 2, the start"`. Expected: at least 6,451 MiB (10,541 on
  2026-12-20, 9,918 on 2026-12-21, that day's readings 9,903 to 9,918;
  decision 31). Any other toolchain, Node
  or `nproc`: record
  it in the ledger; the times below then differ, the counts not.
  The replay printed each line as here (2026-12-20): `96eaa8d0` on
  `fa4acd56`; nothing; the two toolchains, no `1.78.0`; `0`; the two
  targets; `rustc 1.97.0 (2d8144b78 2026-07-07)` and `rustc 1.78.0
  (9b00956e5 2024-04-29)`; `v22.23.5`; `exit 0`; `unset`; the lock's
  `b21f30d1...`; `4`; and 10,536 MiB.
- [ ] **Step 3: The build.** Each a command of its own:

  ```sh
  dfchk "Task 0 Step 3, before the baseline's build"
  cargo build --locked --workspace
  cargo test --locked --workspace --no-run
  dfchk "Task 0 Step 3, after the build"
  ```

  Expected: each build `Finished`, with no warning; each reading at least
  6,451 MiB. The replay printed so (2026-12-20): 8.8 and 26.2 s, no warning;
  10,536 and 10,540 MiB.
- [ ] **Step 4: The suite at the base.** `S` in three runs (prefix `s0`),
  all three globs, then `SH > "$P/exec67b/sh-0.txt" 2>&1` with its build,
  each as the Conventions' blocks write them, with this step's labels; then
  `NV ./target/debug/nova fmt --check std examples selfhost; echo "exit $?"`
  and `awk '/Running tests\/security.rs/ {f = 1} f && /^test result/
  {print; exit}' "$P/exec67b/s0-c.txt"`. Expected: `1376 1 8` (24 result
  lines), `2 0 0` (22) and `1634 0 1` (73): `3012 1 9 119`, the IPv6 test
  the one failure, as 6.7a's last runs gave it (Base); `grep -c 'Running
  tests/selfhost.rs'` prints `0`, `grep -c 'Running tests/security.rs'`
  `1` and `grep -c 'Running tests/errors.rs'` `0`; `SH`: `73 passed; 0
  failed; 3 ignored`, `finished in` about 155 to 180 s (157 to 162 s in the
  split and part 3, 174 and 178 s at 6.7a's last runs: a time is a record,
  not a check); `exit 0`; `test result: ok. 20 passed; ...`; the disk at
  least 9,000 MiB before the third run. The replay printed each line as here
  (2026-12-20): `S`'s runs in 123, 1 and 248 s (wall), `security`'s `20
  passed` in 1.21 s, `SH`'s build 10 s and `SH` 175.53 s, `nova fmt` `exit
  0`; 10,540 MiB before the third run, 8,282 right after it and 10,354 after
  `cleantmp`. Then
  `cleantmp`.
- [ ] **Step 5: The ledger.** Start `$P/ledger-67b.md` with the date, the
  branch's head, the toolchains (`rustc -V` of stable and of 1.78, `rustup
  toolchain list`, and the stable's targets), `node -v`, the lock's sha256,
  the CPUs (`nproc`), the disk, Steps 1, 3 and 4's figures, and the
  execution style the user chose.

### Task 1: The error index's example blocks in nova-doc

**Files:** the tests block, `t1-tests`: `crates/nova-doc/src/markdown.rs`
(+73: `blocks_are_classified_by_their_first_word`'s new cases,
`nova,error=E0010` and `nova error=E0010`, `nova,fixed`,
`toml,fixed,file=nova.toml`, `toml` and `toml,file=nova.toml` still
`Other`, `nova,ignore,error=E0010` `Ignored`, each one's `is_nova`; and
the new unit `an_example_reads_its_expectation_file_and_words`) and
`crates/nova-cli/tests/doc_test.rs` (+25:
`an_error_example_block_is_neither_run_nor_warned`, the calculator library
with one doc block turned to `nova,error=E0010`); the code block,
`t1-code`: `crates/nova-doc/src/markdown.rs` (+61 -4: `Block::Example`,
the public `Example` with its `nova`, `error`, `file` and `words`,
`classify` reading an expectation after `nova` or `toml`, `ignore` still
first, and `is_nova`) and `crates/nova-doc/src/lib.rs` (+3 -1: `Example`
exported).

- [ ] **Step 1: The tests.** `patch_block t1-tests` (the block below), then
  `git status --short`. Expected: nothing from `patch_block`; ` M
  crates/nova-cli/tests/doc_test.rs` and ` M crates/nova-doc/src/markdown.rs`.

<!-- patch t1-tests -->
````diff
diff --git a/crates/nova-cli/tests/doc_test.rs b/crates/nova-cli/tests/doc_test.rs
index b7223827..a30b47f2 100644
--- a/crates/nova-cli/tests/doc_test.rs
+++ b/crates/nova-cli/tests/doc_test.rs
@@ -173,6 +173,31 @@ fn an_unknown_word_warns_and_its_block_runs() {
     assert_eq!(stdout(&a), format!("{UNIT_SECTION}\n{DOC_SECTION}"));
 }
 
+#[test]
+fn an_error_example_block_is_neither_run_nor_warned() {
+    // 6.7b spec §3.5.5 (M4): an error index example in a doc comment is
+    // not a doc test, so the doc section has one test fewer and nothing
+    // warns about its words.
+    let lib = LIB.replace(
+        "/// ```\n/// assert_eq(twice(3), 6)",
+        "/// ```nova,error=E0010\n/// assert_eq(twice(3), 6)",
+    );
+    let dir = calc("error-example", &lib);
+    let a = nova_test(&dir, &[]).success();
+    assert_eq!(stderr(&a), "");
+    assert_eq!(
+        stdout(&a),
+        format!(
+            "{UNIT_SECTION}\n\
+             running 2 doc tests\n\
+             test calc (src/lib.nova:3) ... ok\n\
+             test calc::units (src/units.nova:3) ... ok\n\
+             \n\
+             test result: ok. 2 passed; 0 failed; 0 trapped; 2 total\n"
+        )
+    );
+}
+
 #[test]
 fn doc_alone_runs_only_the_doc_tests() {
     let dir = calc("doc-alone", LIB);
diff --git a/crates/nova-doc/src/markdown.rs b/crates/nova-doc/src/markdown.rs
index 5db9fe13..3e110fb1 100644
--- a/crates/nova-doc/src/markdown.rs
+++ b/crates/nova-doc/src/markdown.rs
@@ -562,12 +562,85 @@ mod tests {
                 Some("nova,,no_run  compile_fail"),
                 test(&["no_run", "compile_fail"]),
             ),
+            // The error index's examples (6.7b spec §3.2, §3.5.5).
+            (
+                Some("nova,error=E0010"),
+                an_example(true, Some("E0010"), &[]),
+            ),
+            (
+                Some("nova error=E0010"),
+                an_example(true, Some("E0010"), &[]),
+            ),
+            (Some("nova,fixed"), an_example(true, None, &[])),
+            (Some("nova,ignore,error=E0010"), Block::Ignored),
+            (Some("toml"), Block::Other),
+            (Some("toml,file=nova.toml"), Block::Other),
         ] {
             assert_eq!(classify(info), block, "{info:?}");
         }
+        assert_eq!(
+            classify(Some("toml,fixed,file=nova.toml")),
+            Block::Example(Example {
+                nova: false,
+                error: None,
+                file: Some("nova.toml".to_string()),
+                words: Vec::new(),
+            })
+        );
         assert!(test(&[]).is_nova());
         assert!(Block::Ignored.is_nova());
         assert!(!Block::Other.is_nova());
+        assert!(classify(Some("nova,error=E0010")).is_nova());
+        assert!(classify(Some("nova,fixed")).is_nova());
+        assert!(!classify(Some("toml,fixed,file=nova.toml")).is_nova());
+        assert!(!classify(Some("toml,error=M0001")).is_nova());
+    }
+
+    /// An example with `error`, no file, and `words`.
+    fn an_example(nova: bool, error: Option<&str>, words: &[&str]) -> Block {
+        Block::Example(Example {
+            nova,
+            error: error.map(str::to_string),
+            file: None,
+            words: words.iter().map(|w| w.to_string()).collect(),
+        })
+    }
+
+    #[test]
+    fn an_example_reads_its_expectation_file_and_words() {
+        // 6.7b spec §3.5.5: the route words kept in order; a second
+        // expectation and a second `file=` go to the words.
+        assert_eq!(
+            classify(Some("nova,error=E0084,test,file=src/main.nova")),
+            Block::Example(Example {
+                nova: true,
+                error: Some("E0084".to_string()),
+                file: Some("src/main.nova".to_string()),
+                words: vec!["test".to_string()],
+            })
+        );
+        assert_eq!(
+            classify(Some("toml error=M0014 index fixed file=a.toml file=b.toml")),
+            Block::Example(Example {
+                nova: false,
+                error: Some("M0014".to_string()),
+                file: Some("a.toml".to_string()),
+                words: vec![
+                    "index".to_string(),
+                    "fixed".to_string(),
+                    "file=b.toml".to_string()
+                ],
+            })
+        );
+        assert_eq!(
+            classify(Some("nova,fixed,error=E0010,target=wasm")),
+            Block::Example(Example {
+                nova: true,
+                error: None,
+                file: None,
+                words: vec!["error=E0010".to_string(), "target=wasm".to_string()],
+            })
+        );
     }
 
     #[test]
````

- [ ] **Step 2: Their failure** (decision 24). Each a command of its own:

  ```sh
  dfchk "Task 1 Step 2, before the build"
  cargo build --locked --workspace
  cargo test --locked --workspace --no-run > "$P/exec67b/t1-build.txt" 2>&1; echo "exit $?"; grep '^error' "$P/exec67b/t1-build.txt" | LC_ALL=C sort | uniq -c
  cleantmp; dfchk "Task 1 Step 2, before doc_test"
  S --test doc_test > "$P/exec67b/t1-red.txt" 2>&1; echo "exit $?"
  grep '^test result\|^test .* FAILED$' "$P/exec67b/t1-red.txt"
  grep -A3 'panicked at' "$P/exec67b/t1-red.txt" | sed 's/^thread .* panicked at/panicked at/'
  ```

  Expected: the build `Finished`, no warning (the libraries build: the
  units are test code); then `exit 101` and, as the split's at `f73eccf3`
  (`$P/split67b/runs/t1-tests/norun.log`):

  ```
        1 error: could not compile `nova-doc` (lib test) due to 10 previous errors
        5 error[E0422]: cannot find struct, variant or union type `Example` in this scope
        5 error[E0599]: no variant, associated function, or constant named `Example` found for enum `markdown::Block` in the current scope
  ```

  the units naming an API that does not exist yet; then `exit 101`; `test
  an_error_example_block_is_neither_run_nor_warned ... FAILED` and `test
  result: FAILED. 17 passed; 1 failed; 0 ignored; 0 measured; 0 filtered
  out; finished in ...`; and these four lines, as the split's
  (`$P/split67b/runs/t1-tests/doc_test.log`):

  ```
  panicked at crates/nova-cli/tests/doc_test.rs:187:5:
  assertion `left == right` failed
    left: "warning: src/lib.nova:11: unknown word `error=E0010` in a code block's info string; the block runs as a plain test\n"
   right: ""
  ```

  the block run as a plain test and warned about, as `classify` reads it
  today (spec §2.5). **The 17 that pass** are `doc_test.rs`' own, which
  hold no example block. Any other output: stop, record it in the ledger,
  and ask the main session before going on; a test failing outside the
  task's blocks is decision 36's. The replay printed each line as here
  (2026-12-20): the build in 4.0 s, no warning; the three error lines;
  `doc_test` in 9.66 s, its four lines exactly. Then `cleantmp`.
- [ ] **Step 3: The code.** `patch_block t1-code` (the block below), then
  `git status --short`. Expected: nothing; ` M
  crates/nova-cli/tests/doc_test.rs`, ` M crates/nova-doc/src/lib.rs` and `
  M crates/nova-doc/src/markdown.rs`.

<!-- patch t1-code -->
````diff
diff --git a/crates/nova-doc/src/lib.rs b/crates/nova-doc/src/lib.rs
index 17b1c45c..5d023d3a 100644
--- a/crates/nova-doc/src/lib.rs
+++ b/crates/nova-doc/src/lib.rs
@@ -20,7 +20,9 @@ mod write;
 
 pub use doctest::{package_doc_tests, std_doc_tests, DocTest, Origin};
 pub use links::{check_links, BrokenLink};
-pub use markdown::{classify, code_blocks, hidden, hide_lines, Block, CodeBlock, CodeLine};
+pub use markdown::{
+    classify, code_blocks, hidden, hide_lines, Block, CodeBlock, CodeLine, Example,
+};
 pub use model::{document_package, document_std, Documented, Failure, Site};
 pub use outline::Outline;
 pub use write::{write_site, WriteError, MARKER};
diff --git a/crates/nova-doc/src/markdown.rs b/crates/nova-doc/src/markdown.rs
index 3e110fb1..64457a69 100644
--- a/crates/nova-doc/src/markdown.rs
+++ b/crates/nova-doc/src/markdown.rs
@@ -29,14 +29,36 @@ pub enum Block {
     /// Nova, highlighted, not run: its first word is `ignore`, or a word
     /// after `nova` is.
     Ignored,
+    /// An example of the error index (`docs/errors/`, 6.7b spec §3.2):
+    /// shown as its language, highlighted when Nova; never a doc test.
+    Example(Example),
     /// Another language, shown as written.
     Other,
 }
 
+/// An error index example's info string: `nova,error=E0010`,
+/// `toml,fixed,file=nova.toml` (6.7b spec §3.2).
+#[derive(Debug, Clone, PartialEq, Eq)]
+pub struct Example {
+    /// Whether it is Nova; else TOML.
+    pub nova: bool,
+    /// `error=CODE`'s code: the example must give it; `None` for
+    /// `fixed`, a fix, which must give none.
+    pub error: Option<String>,
+    /// `file=PATH`'s path, if it has one.
+    pub file: Option<String>,
+    /// Its other words, in order, which the error index's test reads.
+    pub words: Vec<String>,
+}
+
 impl Block {
     /// Whether it is Nova: highlighted, its hidden lines left out.
     pub fn is_nova(&self) -> bool {
-        !matches!(self, Block::Other)
+        match self {
+            Block::Example(e) => e.nova,
+            Block::Other => false,
+            Block::Test { .. } | Block::Ignored => true,
+        }
     }
 }
 
@@ -57,20 +79,55 @@ pub fn classify(info: Option<&str>) -> Block {
             unknown: Vec::new(),
         },
         Some("ignore") => Block::Ignored,
-        Some("nova") => {
+        Some(lang @ ("nova" | "toml")) => {
+            let nova = lang == "nova";
             let rest: Vec<&str> = words.collect();
-            if rest.contains(&"ignore") {
+            if nova && rest.contains(&"ignore") {
                 Block::Ignored
-            } else {
+            } else if rest.iter().any(|w| is_expectation(w)) {
+                Block::Example(example(nova, &rest))
+            } else if nova {
                 Block::Test {
                     unknown: rest.iter().map(|w| w.to_string()).collect(),
                 }
+            } else {
+                Block::Other
             }
         }
         Some(_) => Block::Other,
     }
 }
 
+/// Whether `word` says what an error index example gives: `fixed`, or
+/// `error=CODE` (6.7b spec §3.2).
+fn is_expectation(word: &str) -> bool {
+    word == "fixed" || word.starts_with("error=")
+}
+
+/// The example whose words after its language are `rest`: the first
+/// expectation and the first `file=` are read, every other word kept in
+/// order (6.7b spec §3.2).
+fn example(nova: bool, rest: &[&str]) -> Example {
+    let mut expectation: Option<Option<String>> = None;
+    let mut file = None;
+    let mut words = Vec::new();
+    for &word in rest {
+        if expectation.is_none() && is_expectation(word) {
+            expectation = Some(word.strip_prefix("error=").map(str::to_string));
+        } else if let (None, Some(path)) = (&file, word.strip_prefix("file=")) {
+            file = Some(path.to_string());
+        } else {
+            words.push(word.to_string());
+        }
+    }
+    Example {
+        nova,
+        error: expectation.flatten(),
+        file,
+        words,
+    }
+}
+
 /// For a hidden line of a Nova block (3.5b spec §4.3), where its `# `, or
 /// its lone `#`, starts and how many bytes it is; `None` for a line that
 /// shows. It runs less that mark.
````

- [ ] **Step 4: The green.** Each a command of its own:

  ```sh
  dfchk "Task 1 Step 4, before the build"
  cargo build --locked --workspace
  cargo test --locked --workspace --no-run > "$P/exec67b/t1-build2.txt" 2>&1; echo "exit $?"; grep -c '^warning\|^error' "$P/exec67b/t1-build2.txt"
  cargo test --locked -p nova-doc --lib > "$P/exec67b/t1-nova-doc.txt" 2>&1; echo "exit $?"; grep '^test result' "$P/exec67b/t1-nova-doc.txt"
  cleantmp; dfchk "Task 1 Step 4, before doc_test"
  S --test doc_test > "$P/exec67b/t1-green.txt" 2>&1; echo "exit $?"; grep '^test result' "$P/exec67b/t1-green.txt"
  ```

  Expected: the build `Finished`, no warning; `exit 0` and `0`; `exit 0`
  and `test result: ok. 69 passed; 0 failed; 0 ignored; 0 measured; 0
  filtered out; finished in ...` (`nova-doc`'s units, the new unit among
  them); `exit 0` and `test result: ok. 18 passed; ...` (8.59 s at the
  split's `535c8c5b`). Any other output: stop, record it in the ledger,
  and ask the main session before going on. The replay printed each line as
  here (2026-12-20): the build in 4.9 s, `--no-run` 13 s; `nova-doc`'s units
  in 1.93 s; `doc_test` in 9.21 s. Then `cleantmp`.
- [ ] **Step 5: The checks** (Conventions), with this step's labels and
  prefix `1`. Expected: as the Conventions give them, the file rule
  `diffrule: fa4acd56..the working tree: 3 files: code 2, tests 1` and
  `diffrule: ok 3 files`, as the split's at `535c8c5b` (its Clippy commands
  3.39 and 1.46 s there). The replay printed so (2026-12-20), each command
  timed by its own runner as the Conventions write it (decision 26): `cargo
  check` 5 s, `cargo fmt` 2 s, the two Clippy commands 8 and 2 s, `cargo
  doc` 9 s, each `exit 0` and `0`; the file rule's two lines; the lock; `0`;
  10,353 MiB.
- [ ] **Step 6: Commit.** The message:

```sh
cat > "$P/exec67b/msg-67b-t1.txt" <<'EOF'
feat: the error index's example blocks in nova-doc

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  Then `git add -A`; `git status --short` lists 3 `M` (the files above);
  `git commit -F "$P/exec67b/msg-67b-t1.txt"`; then `git diff --stat
  535c8c5b HEAD -- . ':(exclude)docs/superpowers'`, which prints nothing:
  the split's tree, but for `docs/superpowers`, where this plan and the
  spec's amendment are the branch's own. The replay's commit `a769a8c6` (` 3
  files changed, 162 insertions(+), 5 deletions(-)`), the diff empty
  (2026-12-20).

### Task 2: Each diagnostic ends with its code's page

**Files:** the tests block, `t2-tests`: `crates/nova-diagnostics/src/lib.rs`
(+105: `a_code_s_url_is_its_page_on_the_site`, the address written out;
`the_renderer_ends_each_diagnostic_with_its_link`, the exact text of the
four shapes by `render_to_string`; `a_diagnostic_with_no_code_has_no_link`;
and `the_renderer_prints_each_fix_as_a_help_line_after_the_notes` finding
`= see` after `= help:`) and `crates/nova-cli/tests/run_tests.rs` (+7:
`check_reports_type_errors_with_code` also wants ` see <url>` in `nova
check`'s stderr, `emit_all`'s path; amendment item 3); the code block,
`t2-code`: `crates/nova-diagnostics/src/lib.rs` (+11: `ERROR_INDEX` and
`code_url`, their docs holding the addresses in backticks),
`crates/nova-diagnostics/src/render.rs` (+3 -1: `notes`' last `chain`, `see
<url>`, and its doc), and the two exact texts the link changes:
`crates/nova-cli/tests/doc_test.rs` (+3 -1: `   │` and the E0001 link after
the caret line) and `tools/playground/examples/type_error.txt` (+2: `  │`
and the E0010 link, 9 lines). The code block goes in in three steps,
`git apply --include` of the same block, so that each red shows (decision
24): `lib.rs` alone (the renderer's units red), then `render.rs` (the two
exact texts red), then the two texts (green). If a step of this task is
killed between them, `git status --short` shows how far the block came
(two ` M` after Step 1, the same two after Step 3 with `lib.rs` grown,
three after Step 4, five after Step 5), and the step goes on from there
with the includes not yet applied; `git apply --check --include=<file>`
fails on a file already applied, which tells them apart.

- [ ] **Step 1: The tests.** `patch_block t2-tests` (the block below), then
  `git status --short`. Expected: nothing; ` M
  crates/nova-cli/tests/run_tests.rs` and ` M
  crates/nova-diagnostics/src/lib.rs`.

<!-- patch t2-tests -->
````diff
diff --git a/crates/nova-cli/tests/run_tests.rs b/crates/nova-cli/tests/run_tests.rs
index 6da57b9c..cc4741dc 100644
--- a/crates/nova-cli/tests/run_tests.rs
+++ b/crates/nova-cli/tests/run_tests.rs
@@ -964,6 +964,13 @@ fn check_reports_type_errors_with_code() {
     let assert = nova().arg("check").arg(&file).assert().failure();
     let stderr = String::from_utf8_lossy(&assert.get_output().stderr).to_string();
     assert!(stderr.contains("E0010"), "stderr was: {stderr}");
+    // 6.7b spec §3.5.6: `emit_all` ends the diagnostic with its page,
+    // whether or not the note's `=` is coloured.
+    let url = nova_diagnostics::code_url("E0010").expect("E0010 has a page");
+    assert!(
+        stderr.contains(&format!(" see {url}\n")),
+        "stderr was: {stderr}"
+    );
 }
 
 #[test]
diff --git a/crates/nova-diagnostics/src/lib.rs b/crates/nova-diagnostics/src/lib.rs
index 93c9d699..46d84194 100644
--- a/crates/nova-diagnostics/src/lib.rs
+++ b/crates/nova-diagnostics/src/lib.rs
@@ -349,5 +349,110 @@ mod tests {
             .find("= help: make `x` mutable")
             .unwrap_or_else(|| panic!("{out}"));
         assert!(note < help, "{out}");
+        // 6.7b spec §3.3 (M2): the link after every `help:` line.
+        let see = out
+            .find("= see https://sakeerin.github.io/nova/errors/E0060.html")
+            .unwrap_or_else(|| panic!("{out}"));
+        assert!(help < see, "{out}");
+    }
+
+    #[test]
+    fn a_code_s_url_is_its_page_on_the_site() {
+        // 6.7b spec §3.5.6: the address written out, so that a change to
+        // the constant shows.
+        assert_eq!(
+            code_url("E0010").as_deref(),
+            Some("https://sakeerin.github.io/nova/errors/E0010.html")
+        );
+        assert_eq!(code_url(""), None);
+    }
+
+    #[test]
+    fn the_renderer_ends_each_diagnostic_with_its_link() {
+        // 6.7b spec §3.3's shapes, by `render_to_string`.
+        let mut db = FileDb::new();
+        let a = db.add("a.nova", "let x = 1\n");
+        let long = db.add("long.nova", format!("{}let y = 2\n", "\n".repeat(11)));
+        let render = |d: Diagnostic| render::render_to_string(&db, &[d]);
+        // Labels without notes: the border and the link.
+        assert_eq!(
+            render(
+                Diagnostic::error("E0010", "type mismatch")
+                    .with_primary_label(Span::new(8, 9, a), "here")
+            ),
+            "error[E0010]: type mismatch\n  \
+             ┌─ a.nova:1:9\n  \
+             │\n\
+             1 │ let x = 1\n  \
+             │         ^ here\n  \
+             │\n  \
+             = see https://sakeerin.github.io/nova/errors/E0010.html\n\
+             \n"
+        );
+        // A two-digit line: the gutter is three spaces.
+        assert_eq!(
+            render(
+                Diagnostic::error("E0001", "cannot find `y`")
+                    .with_primary_label(Span::new(15, 16, long), "here")
+            ),
+            "error[E0001]: cannot find `y`\n   \
+             ┌─ long.nova:12:5\n   \
+             │\n\
+             12 │ let y = 2\n   \
+             │     ^ here\n   \
+             │\n   \
+             = see https://sakeerin.github.io/nova/errors/E0001.html\n\
+             \n"
+        );
+        // Notes and a fix: one line, after the last `help:`.
+        assert_eq!(
+            render(
+                Diagnostic::error("E0060", "cannot assign")
+                    .with_primary_label(Span::new(4, 5, a), "here")
+                    .with_note("a note")
+                    .with_fix(Fix::new(
+                        "make `x` mutable",
+                        vec![Edit::insert(4, a, "mut ")]
+                    ))
+            ),
+            "error[E0060]: cannot assign\n  \
+             ┌─ a.nova:1:5\n  \
+             │\n\
+             1 │ let x = 1\n  \
+             │     ^ here\n  \
+             │\n  \
+             = a note\n  \
+             = help: make `x` mutable\n  \
+             = see https://sakeerin.github.io/nova/errors/E0060.html\n\
+             \n"
+        );
+        // No label: ` = see …`, one space, after the header.
+        assert_eq!(
+            render(Diagnostic::error("E0902", "cannot find `f`")),
+            "error[E0902]: cannot find `f`\n \
+             = see https://sakeerin.github.io/nova/errors/E0902.html\n\
+             \n"
+        );
+    }
+
+    #[test]
+    fn a_diagnostic_with_no_code_has_no_link() {
+        // 6.7b spec §3.3 (R3): no page, so no `see` and no border.
+        let (db, a, _) = two_files();
+        let out = render::render_to_string(
+            &db,
+            &[Diagnostic::error("", "something").with_primary_label(Span::new(4, 5, a), "here")],
+        );
+        assert_eq!(
+            out,
+            "error: something\n  \
+             ┌─ a.nova:1:5\n  \
+             │\n\
+             1 │ let x = 1\n  \
+             │     ^ here\n\
+             \n"
+        );
+        let out = render::render_to_string(&db, &[Diagnostic::error("", "something")]);
+        assert_eq!(out, "error: something\n\n");
     }
 }
````

- [ ] **Step 2: Their failure, the build** (decision 24). Each a command of
  its own:

  ```sh
  dfchk "Task 2 Step 2, before the build"
  cargo build --locked --workspace
  cargo test --locked --workspace --no-run > "$P/exec67b/t2-build.txt" 2>&1; echo "exit $?"; grep '^error' "$P/exec67b/t2-build.txt" | LC_ALL=C sort | uniq -c
  cleantmp; dfchk "Task 2 Step 2, before run_tests"
  S --test run_tests check_reports_type_errors_with_code > "$P/exec67b/t2-red-run.txt" 2>&1; echo "exit $?"; grep '^error' "$P/exec67b/t2-red-run.txt" | LC_ALL=C sort | uniq -c
  ```

  Expected: the build `Finished`, no warning; `exit 101` and, as the
  split's at `f60058da` (`$P/split67b/runs/t2-tests/norun.log`):

  ```
        1 error: could not compile `nova-diagnostics` (lib test) due to 2 previous errors
        2 error[E0425]: cannot find function `code_url` in this scope
  ```

  (cargo stops the other test builds at the first failure: if it reached
  `run_tests` first, that target's two lines below show here too); then
  `exit 101` and, as the split's (`run_tests.log`):

  ```
        1 error: could not compile `nova-cli` (test "run_tests") due to 1 previous error
        1 error[E0425]: cannot find function `code_url` in crate `nova_diagnostics`
  ```

  Any other output: stop, record it in the ledger, and ask the main session
  before going on. The replay printed each line as here (2026-12-20): the
  build in 7.9 s, no warning; `nova-diagnostics`' two lines alone, cargo
  stopping there; then `run_tests`' two.
  The code block, which Steps 3 to 5 apply in three parts, `block t2-code`
  writing it to `$P/exec67b/t2-code.patch` first:

<!-- patch t2-code -->
````diff
diff --git a/crates/nova-cli/tests/doc_test.rs b/crates/nova-cli/tests/doc_test.rs
index a30b47f2..e1c8a5c0 100644
--- a/crates/nova-cli/tests/doc_test.rs
+++ b/crates/nova-cli/tests/doc_test.rs
@@ -151,7 +151,9 @@ fn a_compile_error_in_an_example_points_at_its_doc_line() {
          ┌─ src/lib.nova:12:25\n   \
          │\n\
          12 │ /// assert_eq(twice(3), nope)\n   \
-         │                         ^^^^ here\n\
+         │                         ^^^^ here\n   \
+         │\n   \
+         = see https://sakeerin.github.io/nova/errors/E0001.html\n\
          \n\
          Error: could not compile due to 1 previous error\n"
     );
diff --git a/crates/nova-diagnostics/src/lib.rs b/crates/nova-diagnostics/src/lib.rs
index 46d84194..7b66d4a2 100644
--- a/crates/nova-diagnostics/src/lib.rs
+++ b/crates/nova-diagnostics/src/lib.rs
@@ -274,6 +274,17 @@ impl Diagnostic {
     }
 }
 
+/// The error index on the project site, `https://sakeerin.github.io/nova/errors/`:
+/// a page per code, `<CODE>.html`, from `docs/errors/<CODE>.md` (ADR 0071).
+pub const ERROR_INDEX: &str = "https://sakeerin.github.io/nova/errors/";
+
+/// The page of `code` in the error index, such as
+/// `https://sakeerin.github.io/nova/errors/E0010.html` for `E0010`; `None`
+/// for an empty code, which has no page.
+pub fn code_url(code: &str) -> Option<String> {
+    (!code.is_empty()).then(|| format!("{ERROR_INDEX}{code}.html"))
+}
+
 #[cfg(test)]
 mod tests {
     use super::*;
diff --git a/crates/nova-diagnostics/src/render.rs b/crates/nova-diagnostics/src/render.rs
index ce124886..5095b7e9 100644
--- a/crates/nova-diagnostics/src/render.rs
+++ b/crates/nova-diagnostics/src/render.rs
@@ -128,11 +128,13 @@ pub fn render_to_string(db: &FileDb, diagnostics: &[Diagnostic]) -> String {
     String::from_utf8(buf).expect("diagnostic output is not valid UTF-8")
 }
 
-/// The notes, then each fix's title as `help: …` (spec 3.4b §3.3).
+/// The notes, then each fix's title as `help: …` (spec 3.4b §3.3), then
+/// `see <url>`, the code's page in the error index (6.7b spec §3.3).
 fn notes(diag: &Diagnostic) -> Vec<String> {
     diag.notes
         .iter()
         .cloned()
         .chain(diag.fixes.iter().map(|f| format!("help: {}", f.title)))
+        .chain(crate::code_url(&diag.code).map(|url| format!("see {url}")))
         .collect()
 }
diff --git a/tools/playground/examples/type_error.txt b/tools/playground/examples/type_error.txt
index 32e0308a..acdadf97 100644
--- a/tools/playground/examples/type_error.txt
+++ b/tools/playground/examples/type_error.txt
@@ -3,5 +3,7 @@ error[E0010]: type mismatch: expected `String`, found `Int`
   │
 5 │     let s: String = add(1, 2)
   │                     ^^^^^^^^^ here
+  │
+  = see https://sakeerin.github.io/nova/errors/E0010.html
 
 Error: could not compile due to 1 previous error
````

- [ ] **Step 3: The renderer's red: `code_url` alone.** Each a command of
  its own:

  ```sh
  block t2-code; git apply --check --include=crates/nova-diagnostics/src/lib.rs "$P/exec67b/t2-code.patch" && git apply --include=crates/nova-diagnostics/src/lib.rs "$P/exec67b/t2-code.patch"; git diff --numstat
  dfchk "Task 2 Step 3, before the units"
  cargo test --locked -p nova-diagnostics --lib > "$P/exec67b/t2-red-render.txt" 2>&1; echo "exit $?"; grep '^test result\|^test .* FAILED$' "$P/exec67b/t2-red-render.txt"
  grep -A3 'the_renderer_ends_each_diagnostic_with_its_link.* panicked at' "$P/exec67b/t2-red-render.txt" | sed 's/^thread .* panicked at/panicked at/'
  cleantmp; dfchk "Task 2 Step 3, before run_tests"
  S --test run_tests check_reports_type_errors_with_code > "$P/exec67b/t2-red-run2.txt" 2>&1; echo "exit $?"; grep '^test result' "$P/exec67b/t2-red-run2.txt"
  ```

  Expected: nothing from `block` and `git apply`, then `7`, `0` and
  `crates/nova-cli/tests/run_tests.rs`, and `116`, `0` and
  `crates/nova-diagnostics/src/lib.rs`, tab-separated (the tests block's
  105 lines and `code_url`'s 11); `exit 101`; `test
  tests::the_renderer_ends_each_diagnostic_with_its_link ... FAILED`, `test
  tests::the_renderer_prints_each_fix_as_a_help_line_after_the_notes ...
  FAILED` and `test result: FAILED. 23 passed; 2 failed; 0 ignored; 0
  measured; 0 filtered out; finished in ...`, the two `FAILED` lines in
  the order the threads finish; and, as the split's throwaway with
  `code_url`'s hunk alone (`$P/split67b/runs/t2-tests/throwaway-code_url-only.log`):

  ```
  panicked at crates/nova-diagnostics/src/lib.rs:389:9:
  assertion `left == right` failed
    left: "error[E0010]: type mismatch\n  ┌─ a.nova:1:9\n  │\n1 │ let x = 1\n  │         ^ here\n\n"
   right: "error[E0010]: type mismatch\n  ┌─ a.nova:1:9\n  │\n1 │ let x = 1\n  │         ^ here\n  │\n  = see https://sakeerin.github.io/nova/errors/E0010.html\n\n"
  ```

  the first shape without its border and link; the help test, at
  `lib.rs:366:32`, finding no `= see` after its `= help:` line. **The 23
  that pass:** the crate's 21 others and the two new units
  `a_code_s_url_is_its_page_on_the_site` and
  `a_diagnostic_with_no_code_has_no_link`, which pass as soon as `code_url`
  exists (decision 24). Then `exit 101` and `test result:
  FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 386 filtered out;
  finished in ...`: `nova check`'s stderr holds no link yet (this run is
  this plan's own, not the split's, which saw this test red with the
  `chain` removed in part 1). Any other output: stop, record it in the
  ledger, and ask the main session before going on. The replay printed each
  line as here (2026-12-20): `7 0` and `116 0`;
  `the_renderer_ends_each_diagnostic_with_its_link` failing first; the four
  lines exactly, the help test's panic at `lib.rs:366:32`; `run_tests` in
  0.12 s. Then `cleantmp`.
- [ ] **Step 4: The exact texts' red: `notes`' link, the old expectations.**
  Each a command of its own:

  ```sh
  git apply --check --include=crates/nova-diagnostics/src/render.rs "$P/exec67b/t2-code.patch" && git apply --include=crates/nova-diagnostics/src/render.rs "$P/exec67b/t2-code.patch"; git status --short
  dfchk "Task 2 Step 4, before the units"
  cargo test --locked -p nova-diagnostics --lib > "$P/exec67b/t2-render.txt" 2>&1; echo "exit $?"; grep '^test result' "$P/exec67b/t2-render.txt"
  cleantmp; dfchk "Task 2 Step 4, before run_tests"
  S --test run_tests check_reports_type_errors_with_code > "$P/exec67b/t2-run.txt" 2>&1; echo "exit $?"; grep '^test result' "$P/exec67b/t2-run.txt"
  cleantmp; dfchk "Task 2 Step 4, before doc_test"
  S --test doc_test a_compile_error_in_an_example_points_at_its_doc_line > "$P/exec67b/t2-red-doc.txt" 2>&1; echo "exit $?"; grep '^test result' "$P/exec67b/t2-red-doc.txt"; grep -A3 'panicked at' "$P/exec67b/t2-red-doc.txt" | sed 's/^thread .* panicked at/panicked at/'
  cleantmp; dfchk "Task 2 Step 4, before the playground's comparison"
  S --test the_same_as_nova_driver > "$P/exec67b/t2-red-pg.txt" 2>&1; echo "exit $?"; grep '^test result\|^test .* FAILED$' "$P/exec67b/t2-red-pg.txt"; grep -A3 'panicked at' "$P/exec67b/t2-red-pg.txt" | sed 's/^thread .* panicked at/panicked at/'
  ```

  Expected: nothing from `git apply`, then ` M
  crates/nova-cli/tests/run_tests.rs`, ` M
  crates/nova-diagnostics/src/lib.rs` and ` M
  crates/nova-diagnostics/src/render.rs`; `exit 0` and `test result: ok.
  25 passed; ...` (the renderer's units green, `render_to_string`'s four
  shapes exactly the spec's projection); `exit 0` and `test result: ok. 1
  passed; 0 failed; 0 ignored; 0 measured; 386 filtered out; ...`
  (`emit_all`'s link in `nova check`'s stderr); then the two exact texts
  red, as the split's throwaway at `0a38e005` with the two files as before
  (`$P/split67b/runs/t2-code/throwaway-doc_test.log` and
  `throwaway-playground.log`): `exit 101`, `test result: FAILED. 0 passed;
  1 failed; 0 ignored; 0 measured; 17 filtered out; ...` and

  ```
  panicked at crates/nova-cli/tests/doc_test.rs:148:5:
  assertion `left == right` failed
    left: "error[E0001]: cannot find `nope` in this scope\n   ┌─ src/lib.nova:12:25\n   │\n12 │ /// assert_eq(twice(3), nope)\n   │                         ^^^^ here\n   │\n   = see https://sakeerin.github.io/nova/errors/E0001.html\n\nError: could not compile due to 1 previous error\n"
   right: "error[E0001]: cannot find `nope` in this scope\n   ┌─ src/lib.nova:12:25\n   │\n12 │ /// assert_eq(twice(3), nope)\n   │                         ^^^^ here\n\nError: could not compile due to 1 previous error\n"
  ```

  (a two-digit line, its gutter three spaces); then `exit 101`, `test
  every_example_is_compiled_as_nova_compiles_it ... FAILED`, `test result:
  FAILED. 7 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; ...`
  and

  ```
  panicked at crates/nova-playground/tests/the_same_as_nova_driver.rs:196:17:
  assertion `left == right` failed: type_error.txt
    left: "error[E0010]: type mismatch: expected `String`, found `Int`\n  ┌─ main.nova:5:21\n  │\n5 │     let s: String = add(1, 2)\n  │                     ^^^^^^^^^ here\n  │\n  = see https://sakeerin.github.io/nova/errors/E0010.html\n\nError: could not compile due to 1 previous error\n"
   right: "error[E0010]: type mismatch: expected `String`, found `Int`\n  ┌─ main.nova:5:21\n  │\n5 │     let s: String = add(1, 2)\n  │                     ^^^^^^^^^ here\n\nError: could not compile due to 1 previous error\n"
  ```

  (labels and no notes: the border and the link, two lines). The
  comparison prints each example's first line to its output as it goes
  (`error[P0001]: ...` and others): expected. Any other output: stop,
  record it in the ledger, and ask the main session before going on.
  The replay printed each line as here (2026-12-20): the units `25 passed`,
  `run_tests` `1 passed`, and the two reds, each four lines exactly. Then
  `cleantmp`.
- [ ] **Step 5: The expectations.** Each a command of its own:

  ```sh
  git apply --check --include=crates/nova-cli/tests/doc_test.rs --include=tools/playground/examples/type_error.txt "$P/exec67b/t2-code.patch" && git apply --include=crates/nova-cli/tests/doc_test.rs --include=tools/playground/examples/type_error.txt "$P/exec67b/t2-code.patch"; git status --short
  git diff --stat 0a38e005 -- . ':(exclude)docs/superpowers'
  wc -l < tools/playground/examples/type_error.txt
  ```

  Expected: nothing from `git apply`; five ` M` lines, the files above;
  nothing from `git diff --stat` (the working tree is the split's
  `0a38e005`, the block whole, as `patch_block` would have left it); `9`.
  The replay printed so (2026-12-20).
  This plan's draft applied the three steps so, on `f60058da`'s files, and
  found each of the four files `0a38e005`'s, byte for byte.
- [ ] **Step 6: The green.** Each a command of its own:

  ```sh
  dfchk "Task 2 Step 6, before the build"
  cargo build --locked --workspace
  cargo test --locked --workspace --no-run > "$P/exec67b/t2-build2.txt" 2>&1; echo "exit $?"; grep -c '^warning\|^error' "$P/exec67b/t2-build2.txt"
  cleantmp; dfchk "Task 2 Step 6, before doc_test"
  S --test doc_test > "$P/exec67b/t2-doc.txt" 2>&1; echo "exit $?"; grep '^test result' "$P/exec67b/t2-doc.txt"
  cleantmp; dfchk "Task 2 Step 6, before the playground's comparison"
  S --test the_same_as_nova_driver > "$P/exec67b/t2-pg.txt" 2>&1; echo "exit $?"; grep '^test result' "$P/exec67b/t2-pg.txt"
  dfchk "Task 2 Step 6, before the wasm32 clippy"
  cargo clippy --locked -p nova-playground --target wasm32-unknown-unknown -- -D warnings > "$P/exec67b/clippy-wasm32-2.txt" 2>&1; echo "exit $?"; grep -c '^warning\|^error' "$P/exec67b/clippy-wasm32-2.txt"; tail -n 1 "$P/exec67b/clippy-wasm32-2.txt"
  ```

  Expected: the build `Finished`, no warning; `exit 0` and `0`; `exit 0`
  and `test result: ok. 18 passed; ...`; `exit 0` and `test result: ok. 8
  passed; ...`, as the split's at `0a38e005`; the wasm32 Clippy `exit 0`,
  `0` and `Finished` (the renderer as the playground builds it). The
  split's run of the whole workspace at `0a38e005` (its slip, decision
  20) gave `3017 1 9 119`, the IPv6 test the one failure: five tests more
  than the base, none failing. Any other output: stop, record it in the
  ledger, and ask the main session before going on. The replay printed each
  line as here (2026-12-20): the build in 8.1 s; `doc_test` in 10.58 s, the
  comparison in 2.29 s; the wasm32 Clippy in 3 s. Then `cleantmp`.
- [ ] **Step 7: The checks** (Conventions), with this step's labels and
  prefix `2`. Expected: as the Conventions give them, the file rule
  `diffrule: fa4acd56..the working tree: 7 files: code 4, tests 2, text 1`
  and `diffrule: ok 7 files`, as the split's at `0a38e005`. The replay
  printed so (2026-12-20), each command timed by its own runner as the
  Conventions write it (decision 26): `cargo check` 5 s, `cargo fmt` 2 s,
  the two Clippy commands 8 and 2 s, `cargo doc` 9 s, each `exit 0` and `0`;
  the file rule's two lines; the lock; `0`.
- [ ] **Step 8: Commit.** The message:

```sh
cat > "$P/exec67b/msg-67b-t2.txt" <<'EOF'
feat: each diagnostic ends with its code's page

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  Then `git add -A`; `git status --short` lists 5 `M`; `git commit -F
  "$P/exec67b/msg-67b-t2.txt"`; `git diff --stat 0a38e005 HEAD -- .
  ':(exclude)docs/superpowers'` prints nothing. The replay's commit
  `80241b47` (` 5 files changed, 131 insertions(+), 2 deletions(-)`), the
  diff empty (2026-12-20).

### Task 3: The language server's codeDescription

**Files:** the tests block, `t3-tests`: `crates/nova-lsp/src/code_action.rs`
(+55: `both_constructors_link_the_code_s_page`, on the `tags` test's E0106
and E0021 program: each published diagnostic's and each quick fix copy's
`code_description` has `href` the text of `code_url` of its code; a
`Diagnostic` with an empty code gives `None`),
`crates/nova-cli/tests/lsp.rs` (+10 -1: `codes`, which every diagnostics
test calls, wants each item with a code to carry `codeDescription.href ==
code_url(code)`, and none without one),
`crates/nova-cli/tests/lsp_fixes.rs` (+4: the action's diagnostic's `href`
is E0060's page) and `tools/vscode-nova/test/suite/smoke.test.ts` (+9 -1:
the planted error's diagnostic read as vscode-languageclient 10.1.2 gives
a code with a `codeDescription`, `{ value, target }`, its `value` `"E0010"`
and its `target` E0010's page, under a two-line comment; the amendment's
item 19; its red and green CI's VS Code extension job's alone); the code
block, `t3-code`: `crates/nova-lsp/src/convert.rs`
(+8: `code_description`, by `crate::uri::parse`, no `unwrap()`, and its use
in `diagnostics_for`) and `crates/nova-lsp/src/code_action.rs` (+1: in
`lsp_diagnostic`).

- [ ] **Step 1: The tests.** `patch_block t3-tests` (the block below), then
  `git status --short`. Expected: nothing; ` M crates/nova-cli/tests/lsp.rs`,
  ` M crates/nova-cli/tests/lsp_fixes.rs`, ` M
  crates/nova-lsp/src/code_action.rs` and ` M
  tools/vscode-nova/test/suite/smoke.test.ts`.

<!-- patch t3-tests -->
````diff
diff --git a/crates/nova-cli/tests/lsp.rs b/crates/nova-cli/tests/lsp.rs
index 0a02dbd2..989d7fe7 100644
--- a/crates/nova-cli/tests/lsp.rs
+++ b/crates/nova-cli/tests/lsp.rs
@@ -34,12 +34,21 @@ fn open(client: &mut Client, uri: &str, text: &str) {
     );
 }
 
+/// Each published diagnostic's code; each with a code also carries its
+/// page as `codeDescription.href`, and none without one (6.7b spec §3.5.8).
 fn codes(params: &Value) -> Vec<String> {
     params["diagnostics"]
         .as_array()
         .unwrap()
         .iter()
-        .map(|d| d["code"].as_str().unwrap_or("").to_string())
+        .map(|d| {
+            let code = d["code"].as_str().unwrap_or("").to_string();
+            match nova_diagnostics::code_url(&code) {
+                Some(url) => assert_eq!(d["codeDescription"]["href"], url.as_str(), "{d}"),
+                None => assert!(d.get("codeDescription").is_none(), "{d}"),
+            }
+            code
+        })
         .collect()
 }
 
diff --git a/crates/nova-cli/tests/lsp_fixes.rs b/crates/nova-cli/tests/lsp_fixes.rs
index c4cd94a8..f8000aaa 100644
--- a/crates/nova-cli/tests/lsp_fixes.rs
+++ b/crates/nova-cli/tests/lsp_fixes.rs
@@ -107,6 +107,10 @@ fn make_mutable_at_a_cursor() {
     assert_eq!(action["kind"], "quickfix");
     assert_eq!(action["isPreferred"], true);
     assert_eq!(action["diagnostics"][0]["code"], "E0060");
+    assert_eq!(
+        action["diagnostics"][0]["codeDescription"]["href"],
+        "https://sakeerin.github.io/nova/errors/E0060.html"
+    );
     let point = json!({ "line": 1, "character": 8 });
     assert_eq!(
         edits_in(action, &uri),
diff --git a/crates/nova-lsp/src/code_action.rs b/crates/nova-lsp/src/code_action.rs
index 351e204d..969c6065 100644
--- a/crates/nova-lsp/src/code_action.rs
+++ b/crates/nova-lsp/src/code_action.rs
@@ -196,4 +196,59 @@ mod tests {
         let tags: Vec<_> = published.iter().map(|d| d.tags.clone()).collect();
         assert_eq!(tags, [deprecated, None]);
     }
+
+    /// Both conversions give each diagnostic its code's page as
+    /// `codeDescription`, through one `convert::code_description`; an
+    /// empty code has none (6.7b spec §3.4, §3.5.8).
+    #[test]
+    fn both_constructors_link_the_code_s_page() {
+        let dir = std::env::temp_dir().join("nova-deprecated-test-links");
+        let main = dir.join("main.nova");
+        let overlay = crate::workspace::Overlay::default()
+            .with(
+                &main,
+                "import old::{old_add}\n\nfn main() {\n    let v = old_add(1, 2)\n    match v {\n        \
+                 _ => println(\"a\")\n        1 => println(\"b\")\n    }\n}\n"
+                    .to_string(),
+            )
+            .with(
+                &dir.join("old.nova"),
+                "@deprecated(\"use add\")\npub fn old_add(a: Int, b: Int) -> Int { a + b }\n"
+                    .to_string(),
+            );
+        let options = crate::analysis::options(None, false);
+        let answer = crate::analysis::answering(&main, &overlay, &options).expect("an answer");
+        let a = &answer.analysis;
+        let codes: Vec<&str> = a.diagnostics.iter().map(|d| d.code.as_str()).collect();
+        assert_eq!(codes, ["E0106", "E0021"]);
+        let href = |d: &lsp::Diagnostic| {
+            d.code_description
+                .as_ref()
+                .map(|c| c.href.as_str().to_string())
+        };
+        let pages = [
+            Some("https://sakeerin.github.io/nova/errors/E0106.html".to_string()),
+            Some("https://sakeerin.github.io/nova/errors/E0021.html".to_string()),
+        ];
+        let uri_of = |p: &std::path::Path| format!("file://{}", p.display());
+        let locator = Locator::new(a, &uri_of);
+        let copies: Vec<_> = a
+            .diagnostics
+            .iter()
+            .map(|d| href(&lsp_diagnostic(&locator, d).expect("placed")))
+            .collect();
+        assert_eq!(copies, pages);
+        let published = convert::diagnostics_for(a, answer.file, answer.file, None, &uri_of);
+        let published: Vec<_> = published.iter().map(href).collect();
+        assert_eq!(published, pages);
+        for d in &a.diagnostics {
+            let url = nova_diagnostics::code_url(&d.code).expect("a code");
+            let got = convert::code_description(d).expect("a page");
+            assert_eq!(got.href.as_str(), url);
+        }
+        assert_eq!(
+            convert::code_description(&Diagnostic::error("", "no code")),
+            None
+        );
+    }
 }
diff --git a/tools/vscode-nova/test/suite/smoke.test.ts b/tools/vscode-nova/test/suite/smoke.test.ts
index 8c614207..31237c8b 100644
--- a/tools/vscode-nova/test/suite/smoke.test.ts
+++ b/tools/vscode-nova/test/suite/smoke.test.ts
@@ -57,8 +57,16 @@ describe("the Nova extension", () => {
       const found = vscode.languages.getDiagnostics(uri);
       return found.length > 0 ? found : undefined;
     });
+    // With `codeDescription`, the client gives the code as a link to its
+    // page in the error index (6.7b): `{ value, target }`.
+    const page = "https://sakeerin.github.io/nova/errors/E0010.html";
     assert.ok(
-      diagnostics.some((d) => d.code === "E0010"),
+      diagnostics.some(
+        (d) =>
+          typeof d.code === "object" &&
+          d.code.value === "E0010" &&
+          d.code.target.toString() === page,
+      ),
       JSON.stringify(diagnostics),
     );
   });
````

- [ ] **Step 2: Their failure** (decision 24). Each a command of its own:

  ```sh
  dfchk "Task 3 Step 2, before the build"
  cargo build --locked --workspace
  cargo test --locked --workspace --no-run > "$P/exec67b/t3-build.txt" 2>&1; echo "exit $?"; grep '^error' "$P/exec67b/t3-build.txt" | LC_ALL=C sort | uniq -c
  cleantmp; dfchk "Task 3 Step 2, before lsp"
  S --test lsp > "$P/exec67b/t3-red-lsp.txt" 2>&1; echo "exit $?"; grep '^test result' "$P/exec67b/t3-red-lsp.txt"; grep -c '^test .* FAILED$' "$P/exec67b/t3-red-lsp.txt"; grep -c '^  left: Null$' "$P/exec67b/t3-red-lsp.txt"
  grep '^test .* FAILED$' "$P/exec67b/t3-red-lsp.txt" | sed 's/^test //; s/ \.\.\. FAILED$//' | LC_ALL=C sort | paste -sd' ' -
  cleantmp; dfchk "Task 3 Step 2, before lsp_fixes"
  S --test lsp_fixes > "$P/exec67b/t3-red-fixes.txt" 2>&1; echo "exit $?"; grep '^test result' "$P/exec67b/t3-red-fixes.txt"; grep -A3 'panicked at' "$P/exec67b/t3-red-fixes.txt" | sed 's/^thread .* panicked at/panicked at/'
  ```

  Expected: the build `Finished`, no warning; `exit 101` and, as the
  split's at `912dc004` (`$P/split67b/runs/t3-tests/norun.log`; the tests
  block before the re-cut, its tree `001cfc3d`'s but for the smoke test,
  which no cargo command reads):

  ```
        1 error: could not compile `nova-lsp` (lib test) due to 2 previous errors
        2 error[E0425]: cannot find function `code_description` in module `convert`
  ```

  then `exit 101`, `test result: FAILED. 19 passed; 19 failed; 1 ignored;
  0 measured; 0 filtered out; ...`, `19` and `19` (each failure `codes`'
  assertion at `crates/nova-cli/tests/lsp.rs:47:30`, `left: Null`, its
  right the code's page), and the nineteen, as the split's
  (`$P/split67b/runs/t3-tests/lsp.log`):

  ```
  a_dependency_error_shows_on_the_apps_manifest_entry a_dependencys_manifest_is_published_by_its_own_project_only a_diagnostic_with_no_place_goes_on_the_entrys_first_line a_file_nested_too_deeply_gets_one_p0002 a_library_without_a_program_is_checked_as_a_module a_locked_version_that_no_longer_fits_is_m0005 a_loose_file_is_rechecked_when_a_sibling_it_imports_changes a_manifest_error_is_published_under_its_nova_toml a_module_fixed_on_disk_clears_its_diagnostic a_planted_error_gets_its_diagnostic_with_an_exact_utf16_range a_tests_file_gets_its_diagnostics an_e0106_is_tagged_and_its_hover_shows_the_note an_entry_not_downloaded_is_m0005_on_its_manifest_entry an_unreached_file_does_not_repeat_the_manifests_diagnostics an_untitled_buffer_gets_diagnostics closing_an_unsaved_buffer_rechecks_from_disk completion_works_in_a_file_with_a_syntax_error editing_a_dependency_rechecks_its_dependent opening_a_reached_module_keeps_its_diagnostics
  ```

  (**the 19 that pass** publish no diagnostic with a code, or none at
  all); then `exit 101`, `test result: FAILED. 15 passed; 1 failed; 0
  ignored; 0 measured; 0 filtered out; ...` and

  ```
  panicked at crates/nova-cli/tests/lsp_fixes.rs:110:5:
  assertion `left == right` failed
    left: Null
   right: "https://sakeerin.github.io/nova/errors/E0060.html"
  ```

  as the split's (`lsp_fixes.log`). The language server's tests print the
  diagnostics it checks to their output (`error[P0001]: ...` and others):
  expected. Any other output: stop, record it in the ledger, and ask the
  main session before going on. The replay printed each line as here
  (2026-12-20): the build in 3.8 s, no warning; the two error lines; `lsp`
  in 5.48 s, `19` and `19`, the nineteen names exactly these (compared by
  script), each panic at `lsp.rs:47:30`; `lsp_fixes`' four lines exactly.
  Then `cleantmp`. **The smoke test's red is not run here** (decision 24):
  it needs VS Code, and only CI's VS Code extension job runs it, on the
  pull request's head, where its green alone can show. Its red is read
  from the client, not seen: with this block alone the server sends no
  `codeDescription`, the client gives the code as the string `"E0010"`,
  and `typeof d.code === "object"` is false; with Step 3's code and the old
  assertion, `d.code === "E0010"` would be false, the code an object. The
  main session type-checked the new expression with `tsc` 6.0.2 against
  `@types/vscode` 1.91.0, the extension's lock's: exit 0, a broken copy
  exit 2 (amendment item 19). The lock pins typescript 5.9.3
  (`tools/vscode-nova/package-lock.json:3118-3119`), so CI's `npm run
  compile` is the first check of the expression at that version
  (decisions 24 and 32).
- [ ] **Step 3: The code.** `patch_block t3-code` (the block below), then
  `git status --short`. Expected: nothing; ` M
  crates/nova-cli/tests/lsp.rs`, ` M crates/nova-cli/tests/lsp_fixes.rs`, `
  M crates/nova-lsp/src/code_action.rs`, ` M
  crates/nova-lsp/src/convert.rs` and ` M
  tools/vscode-nova/test/suite/smoke.test.ts`.

<!-- patch t3-code -->
````diff
diff --git a/crates/nova-lsp/src/code_action.rs b/crates/nova-lsp/src/code_action.rs
index 969c6065..dbd499b6 100644
--- a/crates/nova-lsp/src/code_action.rs
+++ b/crates/nova-lsp/src/code_action.rs
@@ -118,6 +118,7 @@ fn lsp_diagnostic(locator: &Locator, d: &Diagnostic) -> Option<lsp::Diagnostic>
         range: locator.range(label.span)?,
         severity: Some(convert::severity(d.severity)),
         code: Some(lsp::NumberOrString::String(d.code.clone())),
+        code_description: convert::code_description(d),
         source: Some("nova".to_string()),
         message: convert::message(d, None),
         tags: convert::tags(d),
diff --git a/crates/nova-lsp/src/convert.rs b/crates/nova-lsp/src/convert.rs
index c130ab1f..da3d265f 100644
--- a/crates/nova-lsp/src/convert.rs
+++ b/crates/nova-lsp/src/convert.rs
@@ -89,6 +89,7 @@ pub fn diagnostics_for(
             range: at,
             severity: Some(severity(d.severity)),
             code: Some(lsp::NumberOrString::String(d.code.clone())),
+            code_description: code_description(d),
             source: Some("nova".to_string()),
             message: message(d, shown.suffix.as_deref()),
             related_information: (!related.is_empty()).then_some(related),
@@ -204,6 +205,13 @@ pub(crate) fn tags(d: &Diagnostic) -> Option<Vec<lsp::DiagnosticTag>> {
     (d.code == "E0106").then(|| vec![lsp::DiagnosticTag::DEPRECATED])
 }
 
+/// `d`'s page in the error index, as `codeDescription` (6.7b spec §3.4);
+/// `None` for an empty code.
+pub(crate) fn code_description(d: &Diagnostic) -> Option<lsp::CodeDescription> {
+    let href = crate::uri::parse(&nova_diagnostics::code_url(&d.code)?)?;
+    Some(lsp::CodeDescription { href })
+}
+
 pub(crate) fn severity(s: Severity) -> lsp::DiagnosticSeverity {
     match s {
         Severity::Error => lsp::DiagnosticSeverity::ERROR,
````

- [ ] **Step 4: The green.** Each a command of its own:

  ```sh
  dfchk "Task 3 Step 4, before the units"
  cargo test --locked -p nova-lsp --lib > "$P/exec67b/t3-nova-lsp.txt" 2>&1; echo "exit $?"; grep '^test result' "$P/exec67b/t3-nova-lsp.txt"
  cleantmp; dfchk "Task 3 Step 4, before lsp and lsp_fixes"
  S --test lsp --test lsp_fixes > "$P/exec67b/t3-green.txt" 2>&1; echo "exit $?"; grep '^test result' "$P/exec67b/t3-green.txt"
  ```

  Expected: `exit 0` and `test result: ok. 37 passed; ...` (the new unit
  among them); `exit 0`, then `test result: ok. 38 passed; 0 failed; 1
  ignored; ...` (`lsp`) and `test result: ok. 16 passed; ...`
  (`lsp_fixes`), in that order (cargo runs the targets by name), as the
  split's at `12859d57`. Any other output: stop, record it in the ledger,
  and ask the main session before going on. The replay printed each line as
  here (2026-12-20): the units in 1.13 s; `lsp` in 5.81 s and `lsp_fixes` in
  1.49 s. Then `cleantmp`.
- [ ] **Step 5: The whole suite,** the link and the language server both
  in: the build (Conventions), `S` in three runs (prefix `s3`) and `SH >
  "$P/exec67b/sh-3.txt" 2>&1` with its build, as the Conventions write
  them, with this step's labels; then the checks (Conventions) with this
  step's labels and prefix `3`, and `nova fmt --check`. Expected: each
  build `Finished`, no warning; `S` `3018 1 9 119`, its runs `1381 1 8`
  (24), `2 0 0` (22) and `1635 0 1` (73), the IPv6 test the one failure,
  as the split's at `12859d57`; `0`, `1` and `0` from the three `Running`
  counts; `SH` `73 passed; 0 failed; 3 ignored` (157.17 s at the split:
  the differential drops the border and ` = see …` lines, N printing
  neither); the checks as the Conventions give them, the file rule
  `diffrule: fa4acd56..the working tree: 12 files: code 6, tests 5, text
  1` and `diffrule: ok 12 files`, as at the split's `635393dd` (the smoke
  test among the tests; 11 files and `tests 4` at `12859d57`, before the
  re-cut); `nova fmt` `exit 0`. Any other output:
  stop, record it in the ledger, and ask the main session before going
  on; a test failing outside the task's blocks is decision 36's.
  The replay printed each line as here (2026-12-20): the build 4 s and
  `--no-run` 10 s; `S`'s runs in 127, 1 and 243 s, 10,350 MiB before the
  third and 8,071 right after it; `SH` 169.14 s (10,260 MiB after); the
  checks by its own runner, `cargo check` 2 s, `cargo fmt` 1 s, the Clippy
  commands 2 and 2 s, `cargo doc` 2 s, each clean; `nova fmt` `exit 0`; the
  file rule's `11 files`, its tree without the smoke test. Then
  `cleantmp`.
- [ ] **Step 6: Commit.** The message:

```sh
cat > "$P/exec67b/msg-67b-t3.txt" <<'EOF'
feat: the language server's codeDescription

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  Then `git add -A`; `git status --short` lists 5 `M`; `git commit -F
  "$P/exec67b/msg-67b-t3.txt"`, which prints ` 5 files changed, 87
  insertions(+), 2 deletions(-)`; `git diff --stat 635393dd HEAD -- .
  ':(exclude)docs/superpowers'` prints nothing. The replay's commit
  `e62c6477` (` 4 files changed, 78 insertions(+), 1 deletion(-)`, without
  the smoke test), its diff against `12859d57`, the split's commit then,
  empty (2026-12-20).

### Task 4: The error index's inventory, pages and examples

**Files:** one block, `t4-tests`: `crates/nova-cli/tests/security.rs`
(+211 -10: `lexed` also returning each string literal's span, its callers
otherwise unchanged; `is_code`, `codes_in` (plain and raw literals outside
comments and test code), `emitted_codes` (`crates/*/src`, test files
aside as the `unsafe` scan finds them) and `error_pages`; `NOT_YET`, the
75, sorted, each emitted and with no page; the unit
`the_code_scan_reads_literals_outside_comments_and_tests`; and
`every_emitted_code_has_a_page_and_every_page_a_code`, rules 1 and 2);
`crates/nova-cli/tests/errors.rs` (new, 744 lines: the shape test
`every_page_has_its_title_status_and_sections`, the examples test
`every_example_gives_its_code_and_every_fix_none` on threads, the routes,
the local index, `NO_EXAMPLE` empty and `LINKED_TO_COME` the four pages to
come, decision 25); `docs/errors/README.md` (new, 24 lines: the index's
introduction and its table's header, no row). No page yet: the shape and
examples tests pass on none, the inventory with the 75 on `NOT_YET`.

- [ ] **Step 1: The block.** `patch_block t4-tests` (the block below), then
  `git status --short`. Expected: nothing; ` M
  crates/nova-cli/tests/security.rs`, `?? crates/nova-cli/tests/errors.rs`
  and `?? docs/errors/`.

<!-- patch t4-tests -->
````diff
diff --git a/crates/nova-cli/tests/errors.rs b/crates/nova-cli/tests/errors.rs
new file mode 100644
index 00000000..9bc5dd09
--- /dev/null
+++ b/crates/nova-cli/tests/errors.rs
@@ -0,0 +1,744 @@
+//! The error index, `docs/errors/` (spec
+//! `docs/superpowers/specs/2026-12-20-phase-6-7b-the-error-index-design.md`
+//! §3.1, §3.5.3, §3.5.4): every page's title, status and sections, and the
+//! index page's table; and every page's examples, compiled by the Rust
+//! compiler: the failing one gives the page's code and no other, the fixed
+//! one no diagnostic at all, and each rendered diagnostic ends with its
+//! link. The pages are read when the tests run, never by `include_str!`;
+//! nothing here uses the network: the binary's runs read a local index
+//! this test makes, and a `NOVA_HOME` of their own.
+
+use std::collections::{BTreeMap, BTreeSet};
+use std::path::{Path, PathBuf};
+use std::process::Command;
+use std::sync::Mutex;
+
+use nova_diagnostics::{code_url, render::render_to_string, Severity};
+use nova_doc::{classify, code_blocks, hidden, Block, Example};
+use nova_driver::{analyze_program, DiskSources, Options, Program, Roots};
+use nova_pm::Offline;
+
+const ERRORS: &str = "docs/errors";
+
+/// The codes whose pages have no example, each with its reason (6.7b spec
+/// §3.5.4, decision E0091). Only a page that is not retired and holds no
+/// example block may be here.
+const NO_EXAMPLE: &[(&str, &str)] = &[];
+
+/// The pages that a page links to before they are written, sorted (6.7b
+/// spec §3.5.3, §7): a relative link to one of these is allowed while it
+/// has no page, and one with a page is a problem. The pages' commits
+/// shorten the list; the last removes it.
+const LINKED_TO_COME: &[&str] = &["E0090", "E0092", "E0900", "M0003"];
+
+/// The words that say how an example is compiled (6.7b spec §3.5.4).
+const ROUTES: &[&str] = &["test", "run", "package", "index", "target=wasm"];
+
+fn root() -> PathBuf {
+    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
+        .join("..")
+        .join("..")
+}
+
+/// A file's text, `\r\n` read as `\n`, as a Windows checkout has it.
+fn read(path: &Path) -> String {
+    std::fs::read_to_string(path)
+        .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
+        .replace("\r\n", "\n")
+}
+
+/// A fresh, empty directory with a fixed name, so each run replaces the
+/// last.
+fn fresh(name: &str) -> PathBuf {
+    let dir = std::env::temp_dir().join(format!("nova-errors-{name}"));
+    let _ = std::fs::remove_dir_all(&dir);
+    std::fs::create_dir_all(&dir).expect("create the test directory");
+    dir
+}
+
+/// Whether `text` has an error code's form.
+fn is_code(text: &str) -> bool {
+    let b = text.as_bytes();
+    b.len() == 5 && b"EMPLW".contains(&b[0]) && b[1..].iter().all(u8::is_ascii_digit)
+}
+
+/// What a page's status line says.
+#[derive(Debug, Clone, Copy, PartialEq, Eq)]
+enum Status {
+    Error,
+    Warning,
+    Retired,
+}
+
+/// An example block: what it expects, and its text.
+struct ExampleBlock {
+    example: Example,
+    text: String,
+}
+
+/// A page of the index.
+struct Page {
+    code: String,
+    /// Its title, from its title line; empty when the line is malformed.
+    title: String,
+    status: Option<Status>,
+    blocks: Vec<ExampleBlock>,
+    text: String,
+}
+
+/// Every page in `docs/errors/` but `README.md`, by code, and each file
+/// there that is neither, as a problem.
+fn pages(problems: &mut Vec<String>) -> BTreeMap<String, Page> {
+    let dir = root().join(ERRORS);
+    let mut pages = BTreeMap::new();
+    let mut names: Vec<String> = std::fs::read_dir(&dir)
+        .unwrap_or_else(|e| panic!("{ERRORS}: {e}"))
+        .map(|e| e.expect("a directory entry"))
+        .map(|e| e.file_name().to_string_lossy().into_owned())
+        .collect();
+    names.sort();
+    for name in names {
+        let stem = name.strip_suffix(".md").unwrap_or("");
+        if name == "README.md" {
+            continue;
+        }
+        if !is_code(stem) || !dir.join(&name).is_file() {
+            problems.push(format!(
+                "{ERRORS}/{name}: only README.md and a page per code, <CODE>.md, belong here"
+            ));
+            continue;
+        }
+        let text = read(&dir.join(&name));
+        let first = text.lines().next().unwrap_or("");
+        let title = first
+            .strip_prefix(&format!("# {stem}: "))
+            .unwrap_or("")
+            .to_string();
+        let status = text
+            .lines()
+            .skip(1)
+            .find(|l| !l.trim().is_empty())
+            .and_then(|l| {
+                [
+                    ("**Error.**", Status::Error),
+                    ("**Warning.**", Status::Warning),
+                    ("**Retired.**", Status::Retired),
+                ]
+                .into_iter()
+                .find(|(mark, _)| l.starts_with(mark))
+                .map(|(_, status)| status)
+            });
+        let blocks = code_blocks(&text)
+            .into_iter()
+            .filter_map(|b| match b.block {
+                Block::Example(example) => Some(ExampleBlock {
+                    example,
+                    text: b.lines.iter().map(|l| format!("{}\n", l.text)).collect(),
+                }),
+                _ => None,
+            })
+            .collect();
+        pages.insert(
+            stem.to_string(),
+            Page {
+                code: stem.to_string(),
+                title,
+                status,
+                blocks,
+                text,
+            },
+        );
+    }
+    pages
+}
+
+/// Each line of `text` outside its fenced code blocks, with its number;
+/// and each fence's info string, with its line.
+#[allow(clippy::type_complexity)]
+fn outside_fences(text: &str) -> (Vec<(usize, &str)>, Vec<(usize, &str)>) {
+    let (mut prose, mut fences) = (Vec::new(), Vec::new());
+    let mut open: Option<&str> = None;
+    for (n, line) in text.lines().enumerate() {
+        let trimmed = line.trim_start();
+        match open {
+            Some(fence) if trimmed.starts_with(fence) && trimmed.trim_end() == fence => open = None,
+            Some(_) => {}
+            None if trimmed.starts_with("```") || trimmed.starts_with("~~~") => {
+                let mark = &trimmed[..3];
+                let len = trimmed
+                    .chars()
+                    .take_while(|&c| c == mark.as_bytes()[0] as char)
+                    .count();
+                open = Some(&trimmed[..len]);
+                fences.push((n + 1, trimmed[len..].trim()));
+            }
+            None => prose.push((n + 1, line)),
+        }
+    }
+    (prose, fences)
+}
+
+/// Each relative link target in `line`'s `](target)`s.
+fn relative_links(line: &str) -> Vec<&str> {
+    line.match_indices("](")
+        .filter_map(|(at, _)| {
+            let rest = &line[at + 2..];
+            let target = &rest[..rest.find(')')?];
+            let relative = !target.contains("://")
+                && !target.starts_with('#')
+                && !target.starts_with("mailto:");
+            relative.then_some(target)
+        })
+        .collect()
+}
+
+/// Whether `path`, an example block's `file=`, is a relative path, `/`
+/// between its parts, to a `.nova` file, a `nova.toml` or a `nova.lock`.
+fn good_file(path: &str, nova: bool) -> bool {
+    let parts: Vec<&str> = path.split('/').collect();
+    let name = parts.last().copied().unwrap_or("");
+    let kind = if nova {
+        name.ends_with(".nova") && name.len() > ".nova".len()
+    } else {
+        name == "nova.toml" || name == "nova.lock"
+    };
+    kind && !path.contains('\\')
+        && parts
+            .iter()
+            .all(|p| !p.is_empty() && *p != "." && *p != "..")
+}
+
+/// Every page has its title, status and sections, its blocks are examples
+/// or another language, its relative links name pages, and the index page
+/// lists every page in code order with its title (6.7b spec §3.1, §3.5.3).
+#[test]
+fn every_page_has_its_title_status_and_sections() {
+    let mut problems = Vec::new();
+    let pages = pages(&mut problems);
+    let dir = root().join(ERRORS);
+    let no_example: BTreeSet<&str> = NO_EXAMPLE.iter().map(|(code, _)| *code).collect();
+    for page in pages.values() {
+        let file = format!("{ERRORS}/{}.md", page.code);
+        let mut problem = |what: String| problems.push(format!("{file}: {what}"));
+        if page.title.trim().is_empty() || page.title.trim() != page.title {
+            problem(format!("the first line is not `# {}: <Title>`", page.code));
+        } else if page.title.ends_with('.') {
+            problem("the title ends with a full stop".to_string());
+        }
+        let Some(status) = page.status else {
+            problem(
+                "the paragraph after the title does not begin `**Error.**`, `**Warning.**` \
+                 or `**Retired.**`"
+                    .to_string(),
+            );
+            continue;
+        };
+        let (prose, fences) = outside_fences(&page.text);
+        let headings: Vec<&str> = prose
+            .iter()
+            .skip(1)
+            .filter(|(_, l)| l.starts_with('#'))
+            .map(|(_, l)| *l)
+            .collect();
+        let want: &[&str] = if status == Status::Retired {
+            &[]
+        } else if no_example.contains(page.code.as_str()) {
+            &["## Fix"]
+        } else {
+            &["## Example", "## Fix"]
+        };
+        if headings != want {
+            problem(format!("its headings are {headings:?}, not {want:?}"));
+        }
+        for (line, info) in &fences {
+            match classify(Some(info)) {
+                Block::Example(e) => {
+                    if !e.nova && e.file.is_none() {
+                        problem(format!("line {line}: a TOML example names its file="));
+                    }
+                    if let Some(path) = &e.file {
+                        if !good_file(path, e.nova) {
+                            problem(format!("line {line}: file={path} is not a relative path to a .nova file, a nova.toml or a nova.lock"));
+                        }
+                    }
+                    if let Some(code) = &e.error {
+                        if code != &page.code {
+                            problem(format!("line {line}: error={code} is not the page's code"));
+                        }
+                    }
+                    for word in &e.words {
+                        if !ROUTES.contains(&word.as_str()) {
+                            problem(format!("line {line}: `{word}` is not a route word"));
+                        }
+                    }
+                }
+                Block::Other if info.split([',', ' ']).next() != Some("toml") => {}
+                other => problem(format!(
+                    "line {line}: a `{info}` block is {other:?}; a Nova or TOML block on a page \
+                     is an example, `error=<CODE>` or `fixed`"
+                )),
+            }
+        }
+        for b in &page.blocks {
+            if b.example.nova && b.text.lines().any(|l| hidden(l).is_some()) {
+                problem("an example has a hidden line".to_string());
+            }
+        }
+        if (status == Status::Retired || no_example.contains(page.code.as_str()))
+            && !page.blocks.is_empty()
+        {
+            problem("it is retired or on NO_EXAMPLE, yet has an example block".to_string());
+        }
+        for (line, text) in &prose {
+            for target in relative_links(text) {
+                let path = target.split('#').next().unwrap_or("");
+                let to_come = path
+                    .strip_suffix(".md")
+                    .is_some_and(|code| LINKED_TO_COME.contains(&code));
+                if !(dir.join(path).is_file() || to_come) || path.contains('/') {
+                    problem(format!(
+                        "line {line}: the link `{target}` names no page here"
+                    ));
+                }
+            }
+        }
+    }
+    // A page linked to before it was written leaves LINKED_TO_COME with
+    // its page.
+    for code in LINKED_TO_COME {
+        if pages.contains_key(*code) {
+            problems.push(format!(
+                "{ERRORS}/{code}.md exists; take {code} off LINKED_TO_COME"
+            ));
+        }
+    }
+    // A code on NO_EXAMPLE has a page that is neither retired nor holds an
+    // example; a page that is not retired names a scanned code (rule 2,
+    // `security.rs`), so the list holds scanned codes alone.
+    for (code, _) in NO_EXAMPLE {
+        match pages.get(*code) {
+            Some(page) if page.status == Some(Status::Retired) || !page.blocks.is_empty() => {
+                problems.push(format!(
+                    "NO_EXAMPLE holds {code}, whose page is retired or has an example"
+                ))
+            }
+            Some(_) => {}
+            None => problems.push(format!(
+                "NO_EXAMPLE holds {code}, which has no page in {ERRORS}"
+            )),
+        }
+    }
+
+    // The index page: one row per page, in code order, each linking it
+    // with its title.
+    let readme = read(&dir.join("README.md"));
+    let rows: Vec<Vec<String>> = readme
+        .lines()
+        .filter(|l| l.starts_with('|'))
+        .skip(2)
+        .map(|l| {
+            l.trim_matches('|')
+                .split('|')
+                .map(|c| c.trim().to_string())
+                .collect()
+        })
+        .collect();
+    let want: Vec<Vec<String>> = pages
+        .values()
+        .map(|p| vec![format!("[{0}]({0}.md)", p.code), p.title.clone()])
+        .collect();
+    if rows != want {
+        problems.push(format!(
+            "{ERRORS}/README.md: its table's rows are\n{rows:?}\nnot\n{want:?}"
+        ));
+    }
+    let (prose, _) = outside_fences(&readme);
+    for (line, text) in &prose {
+        for target in relative_links(text) {
+            if !dir.join(target).is_file() || target.contains('/') {
+                problems.push(format!(
+                    "{ERRORS}/README.md: line {line}: the link `{target}` names no page here"
+                ));
+            }
+        }
+    }
+    assert!(
+        problems.is_empty(),
+        "the error index's pages are not as 6.7b spec §3.1 lays them out:\n{}",
+        problems.join("\n")
+    );
+}
+
+/// One diagnostic as an example's route read it.
+#[derive(Debug, Clone, PartialEq, Eq)]
+struct Seen {
+    code: String,
+    warning: bool,
+}
+
+/// What compiling an example gave.
+struct Outcome {
+    diagnostics: Vec<Seen>,
+    /// The rendered text: `render_to_string`'s, or the binary's stderr.
+    text: String,
+    /// The binary's success; `None` in process.
+    success: Option<bool>,
+}
+
+/// The local index the binary's runs read (6.7b spec §3.5.4, R21): a
+/// `config.json`, and `geom` 1.0.0, an empty library, published by
+/// `nova publish`.
+struct LocalIndex {
+    index: PathBuf,
+}
+
+impl LocalIndex {
+    fn new() -> LocalIndex {
+        let dir = fresh("index");
+        let index = dir.join("index");
+        std::fs::create_dir_all(&index).expect("the index directory");
+        std::fs::write(
+            index.join("config.json"),
+            r#"{"dl":"dl/{name}-{version}.nova-pkg"}"#,
+        )
+        .expect("config.json");
+        let geom = dir.join("geom");
+        std::fs::create_dir_all(geom.join("src")).expect("geom's directory");
+        std::fs::write(
+            geom.join("nova.toml"),
+            "[package]\nname = \"geom\"\nversion = \"1.0.0\"\nedition = \"2026\"\n",
+        )
+        .expect("geom's manifest");
+        std::fs::write(geom.join("src/lib.nova"), "").expect("geom's library");
+        let out = Command::new(assert_cmd::cargo::cargo_bin("nova"))
+            .current_dir(&geom)
+            .env("NOVA_INDEX", &index)
+            .env("NOVA_HOME", dir.join("home"))
+            .env("NO_COLOR", "1")
+            .env("RUST_BACKTRACE", "0")
+            .arg("publish")
+            .output()
+            .expect("nova publish runs");
+        assert!(
+            out.status.success(),
+            "publishing geom 1.0.0 to the local index failed:\n{}",
+            String::from_utf8_lossy(&out.stderr)
+        );
+        LocalIndex { index }
+    }
+}
+
+/// The header lines of rendered text, as diagnostics.
+fn headers(text: &str) -> Vec<Seen> {
+    text.lines()
+        .filter_map(|l| {
+            let (warning, rest) = if let Some(rest) = l.strip_prefix("error") {
+                (false, rest)
+            } else {
+                (true, l.strip_prefix("warning")?)
+            };
+            if rest.starts_with(": ") {
+                return Some(Seen {
+                    code: String::new(),
+                    warning,
+                });
+            }
+            let code = rest.strip_prefix('[')?.split(']').next()?;
+            Some(Seen {
+                code: code.to_string(),
+                warning,
+            })
+        })
+        .collect()
+}
+
+/// Whether `line` begins a diagnostic: `error[`, `warning[`, `error: ` or
+/// `warning: `.
+fn is_header(line: &str) -> bool {
+    ["error[", "warning[", "error: ", "warning: "]
+        .iter()
+        .any(|p| line.starts_with(p))
+}
+
+/// The link check (6.7b spec §3.5.4, R11): in `text`, each diagnostic's
+/// last note line is `= see <its code's page>` at its gutter, and one with
+/// no code has none.
+fn link_problems(text: &str) -> Vec<String> {
+    let mut problems = Vec::new();
+    let lines: Vec<&str> = text.lines().collect();
+    let starts: Vec<usize> = (0..lines.len()).filter(|&i| is_header(lines[i])).collect();
+    for (k, &start) in starts.iter().enumerate() {
+        let end = starts.get(k + 1).copied().unwrap_or(lines.len());
+        let chunk = &lines[start..end];
+        let code = headers(chunk[0]).pop().map(|s| s.code).unwrap_or_default();
+        let gutter = chunk
+            .iter()
+            .find_map(|l| l.find("┌─").map(|at| l[..at].chars().count()))
+            .unwrap_or(1);
+        let last_note = chunk
+            .iter()
+            .rev()
+            .find(|l| l.trim_start().starts_with("= "));
+        match (code_url(&code), last_note) {
+            (Some(url), Some(note)) if *note == format!("{}= see {url}", " ".repeat(gutter)) => {}
+            (None, None) => {}
+            (None, Some(note)) if !note.contains("= see ") => {}
+            (url, note) => problems.push(format!(
+                "`{}` ends with {note:?}, not the link {url:?} at a gutter of {gutter}",
+                chunk[0]
+            )),
+        }
+    }
+    problems
+}
+
+/// An example's blocks, written under `dir`: its root (the directory of
+/// its first `nova.toml`, if any), and its entry (its first `.nova` file).
+fn write_example(dir: &Path, blocks: &[&ExampleBlock]) -> (Option<PathBuf>, Option<PathBuf>) {
+    let (mut root, mut entry) = (None, None);
+    for b in blocks {
+        let file = b
+            .example
+            .file
+            .clone()
+            .unwrap_or_else(|| "main.nova".to_string());
+        let path = file
+            .split('/')
+            .fold(dir.to_path_buf(), |p, part| p.join(part));
+        std::fs::create_dir_all(path.parent().expect("a parent")).expect("the example's directory");
+        std::fs::write(&path, &b.text).expect("the example's file");
+        if root.is_none() && file.rsplit('/').next() == Some("nova.toml") {
+            root = Some(path.parent().expect("a parent").to_path_buf());
+        }
+        if entry.is_none() && file.ends_with(".nova") {
+            entry = Some(path);
+        }
+    }
+    (root, entry)
+}
+
+/// Compile one example by its route (6.7b spec §3.5.4's table).
+fn compile(name: &str, blocks: &[&ExampleBlock], index: &LocalIndex) -> Result<Outcome, String> {
+    let dir = fresh(name);
+    let (root, entry) = write_example(&dir, blocks);
+    let words = &blocks[0].example.words;
+    let route = words.first().map(String::as_str).unwrap_or("");
+    if matches!(route, "" | "test") {
+        let options = Options {
+            tests: route == "test",
+            ..Options::default()
+        };
+        let program = match (&root, &entry) {
+            (Some(root), _) => {
+                let registry = fresh(&format!("{name}-registry"));
+                let offline = Offline {
+                    registry: Some(registry),
+                    lock: None,
+                    dev: true,
+                };
+                let roots = if route == "test" {
+                    Roots::Test
+                } else {
+                    Roots::Check
+                };
+                Program::for_package_in(root, roots, &offline)
+            }
+            (None, Some(entry)) => Program::for_file(entry),
+            (None, None) => return Err("it has neither a nova.toml nor a .nova file".to_string()),
+        };
+        let a = analyze_program(program, &DiskSources, &options)
+            .map_err(|e| format!("it could not be read: {e}"))?;
+        return Ok(Outcome {
+            diagnostics: a
+                .diagnostics
+                .iter()
+                .map(|d| Seen {
+                    code: d.code.clone(),
+                    warning: d.severity == Severity::Warning,
+                })
+                .collect(),
+            text: render_to_string(&a.db, &a.diagnostics),
+            success: None,
+        });
+    }
+    let mut args: Vec<String> = match route {
+        "target=wasm" => vec!["check".into(), "--target".into(), "wasm".into()],
+        "run" => vec!["run".into()],
+        "package" => vec!["package".into()],
+        "index" => vec!["check".into()],
+        other => return Err(format!("`{other}` is not a route")),
+    };
+    let cwd = match (&root, &entry) {
+        (Some(root), _) => root.clone(),
+        (None, Some(entry)) if matches!(route, "target=wasm" | "run") => {
+            args.push(entry.to_string_lossy().into_owned());
+            dir.clone()
+        }
+        _ => return Err(format!("the route `{route}` needs a project")),
+    };
+    let home = fresh(&format!("{name}-home"));
+    let out = Command::new(assert_cmd::cargo::cargo_bin("nova"))
+        .current_dir(&cwd)
+        .env("NOVA_INDEX", &index.index)
+        .env("NOVA_HOME", &home)
+        .env("NO_COLOR", "1")
+        .env("RUST_BACKTRACE", "0")
+        .args(&args)
+        .output()
+        .map_err(|e| format!("nova did not run: {e}"))?;
+    let text = String::from_utf8_lossy(&out.stderr).replace("\r\n", "\n");
+    Ok(Outcome {
+        diagnostics: headers(&text),
+        text,
+        success: Some(out.status.success()),
+    })
+}
+
+/// One example of a page: the page's code and status, which example, and
+/// its blocks.
+struct Job<'a> {
+    page: &'a Page,
+    fixed: bool,
+    blocks: Vec<&'a ExampleBlock>,
+}
+
+/// What is wrong with one example, as lines for its page.
+fn check(job: &Job, index: &LocalIndex) -> Vec<String> {
+    let page = job.page;
+    let kind = if job.fixed { "fixed" } else { "error" };
+    let mut problems = Vec::new();
+    let words = &job.blocks[0].example.words;
+    if job.blocks.iter().any(|b| &b.example.words != words) {
+        problems.push(format!("the {kind} example's blocks carry different words"));
+    }
+    if words.len() > 1 {
+        problems.push(format!(
+            "the {kind} example has more than one route word: {words:?}"
+        ));
+    }
+    let files: Vec<String> = job
+        .blocks
+        .iter()
+        .map(|b| b.example.file.clone().unwrap_or_default())
+        .collect();
+    if files.iter().any(String::is_empty) && files.len() > 1 {
+        problems.push(format!(
+            "the {kind} example has a block without file= beside another block"
+        ));
+    }
+    if files.iter().collect::<BTreeSet<_>>().len() != files.len() {
+        problems.push(format!("two of the {kind} example's blocks name one file"));
+    }
+    if !problems.is_empty() {
+        return problems;
+    }
+    let outcome = match compile(&format!("{}-{kind}", page.code), &job.blocks, index) {
+        Ok(outcome) => outcome,
+        Err(e) => return vec![format!("the {kind} example: {e}")],
+    };
+    let seen: Vec<String> = outcome
+        .diagnostics
+        .iter()
+        .map(|s| format!("{}{}", if s.warning { "warning " } else { "" }, s.code))
+        .collect();
+    if job.fixed {
+        if !outcome.diagnostics.is_empty() || outcome.success == Some(false) {
+            problems.push(format!(
+                "the fixed example gave {seen:?}, not nothing{}:\n{}",
+                if outcome.success == Some(false) {
+                    ", and failed"
+                } else {
+                    ""
+                },
+                outcome.text
+            ));
+        }
+    } else {
+        let warning = page.status == Some(Status::Warning);
+        let right = |s: &Seen| s.code == page.code && s.warning == warning;
+        if outcome.diagnostics.is_empty() || !outcome.diagnostics.iter().all(right) {
+            problems.push(format!(
+                "the example gave {seen:?}, not {} alone, as {}:\n{}",
+                page.code,
+                if warning { "a warning" } else { "an error" },
+                outcome.text
+            ));
+        }
+        if !warning && outcome.success == Some(true) {
+            problems.push("the example's run succeeded".to_string());
+        }
+        if warning && outcome.success == Some(false) {
+            problems.push(format!("the example's run failed:\n{}", outcome.text));
+        }
+    }
+    problems.extend(
+        link_problems(&outcome.text)
+            .into_iter()
+            .map(|p| format!("the {kind} example's text: {p}")),
+    );
+    problems
+}
+
+/// Every page's failing example gives its code, at its status's severity,
+/// and nothing else; every fixed example gives no diagnostic; and every
+/// rendered diagnostic ends with its link (6.7b spec §3.5.4). Run on
+/// threads; every failure is reported, page by page.
+#[test]
+fn every_example_gives_its_code_and_every_fix_none() {
+    let mut problems = Vec::new();
+    let pages = pages(&mut problems);
+    let no_example: BTreeSet<&str> = NO_EXAMPLE.iter().map(|(code, _)| *code).collect();
+    let mut jobs = Vec::new();
+    for page in pages.values() {
+        if page.status == Some(Status::Retired) || no_example.contains(page.code.as_str()) {
+            continue;
+        }
+        for fixed in [false, true] {
+            let blocks: Vec<&ExampleBlock> = page
+                .blocks
+                .iter()
+                .filter(|b| b.example.error.is_none() == fixed)
+                .collect();
+            if blocks.is_empty() {
+                problems.push(format!(
+                    "{ERRORS}/{}.md: no {} example",
+                    page.code,
+                    if fixed { "fixed" } else { "failing" }
+                ));
+            } else {
+                jobs.push(Job {
+                    page,
+                    fixed,
+                    blocks,
+                });
+            }
+        }
+    }
+    let index = LocalIndex::new();
+    let queue = Mutex::new(jobs.iter());
+    let found = Mutex::new(Vec::new());
+    let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
+    std::thread::scope(|scope| {
+        for _ in 0..threads {
+            scope.spawn(|| loop {
+                let Some(job) = queue.lock().expect("the queue").next() else {
+                    break;
+                };
+                let lines = check(job, &index);
+                found.lock().expect("the problems").extend(
+                    lines
+                        .into_iter()
+                        .map(|l| format!("{ERRORS}/{}.md: {l}", job.page.code)),
+                );
+            });
+        }
+    });
+    let mut found = found.into_inner().expect("the problems");
+    found.sort();
+    problems.extend(found);
+    assert!(
+        problems.is_empty(),
+        "the error index's examples do not give what their pages say:\n{}",
+        problems.join("\n")
+    );
+}
diff --git a/crates/nova-cli/tests/security.rs b/crates/nova-cli/tests/security.rs
index 7a098648..97e9dbef 100644
--- a/crates/nova-cli/tests/security.rs
+++ b/crates/nova-cli/tests/security.rs
@@ -6,7 +6,9 @@
 //! tables; every native source against its list; each crate root's
 //! `unsafe_code` lint against its table of crates; and `nova-lexer`'s
 //! `logos` feature. Every library's `missing_docs`, denied at its root
-//! alone, with no empty or hidden doc (6.7a's spec, §3.5).
+//! alone, with no empty or hidden doc (6.7a's spec, §3.5). Every code the
+//! compiler emits against its page in the error index (6.7b's spec,
+//! §3.5.2).
 //! The dependency inventory:
 //! `docs/security/dependencies.md`'s tables against `Cargo.lock`,
 //! `deny.toml`'s licences and the VS Code extension's lock, and
@@ -83,12 +85,14 @@ fn blank(src: &str) -> Vec<char> {
     lexed(src).0
 }
 
-/// [`blank`]'s text, and where each line comment (`//`, `///`, `//!`)
-/// starts in it.
-fn lexed(src: &str) -> (Vec<char>, Vec<usize>) {
+/// [`blank`]'s text, where each line comment (`//`, `///`, `//!`)
+/// starts in it, and each string literal's span, plain, byte or raw, its
+/// prefix and quotes included (6.7b spec §3.5.2).
+fn lexed(src: &str) -> (Vec<char>, Vec<usize>, Vec<(usize, usize)>) {
     let s: Vec<char> = src.chars().collect();
     let mut out = s.clone();
     let mut line_comments = Vec::new();
+    let mut literals = Vec::new();
     let at = |i: usize, pat: &str| {
         pat.chars()
             .enumerate()
@@ -118,10 +122,10 @@ fn lexed(src: &str) -> (Vec<char>, Vec<usize>) {
                     i += 1;
                 }
             }
-        } else if let Some(end) = raw_string(&s, i)
-            .or_else(|| string(&s, i))
-            .or_else(|| char_literal(&s, i))
-        {
+        } else if let Some(end) = raw_string(&s, i).or_else(|| string(&s, i)) {
+            literals.push((i, end.min(s.len())));
+            i = end;
+        } else if let Some(end) = char_literal(&s, i) {
             i = end;
         } else {
             i += 1;
@@ -133,7 +137,7 @@ fn lexed(src: &str) -> (Vec<char>, Vec<usize>) {
             }
         }
     }
-    (out, line_comments)
+    (out, line_comments, literals)
 }
 
 /// Where a raw string that starts at `i` ends: `r"…"`, `br#"…"#`, `cr"…"`,
@@ -930,7 +934,7 @@ fn every_unsafe_is_in_the_inventory() {
 /// the last two under a `cfg_attr`. The root's own inner attributes are
 /// rule 1's, and left out when `root` is set.
 fn missing_docs_attributes(rel: &str, src: &str, root: bool) -> Vec<String> {
-    let (b, line_comments) = lexed(src);
+    let (b, line_comments, _) = lexed(src);
     let s: Vec<char> = src.chars().collect();
     let (spans, _, _) = test_code(&b);
     let newlines: Vec<usize> = (0..b.len()).filter(|&i| b[i] == '\n').collect();
@@ -1128,6 +1132,203 @@ fn nova_lexer_takes_logos_with_forbid_unsafe() {
     );
 }
 
+// The error index's inventory (6.7b spec §3.5.2): every code a string
+// literal in `crates/*/src` names, outside comments and test code, has a
+// page in `docs/errors/`, and every page's code is emitted or the page
+// says it is retired.
+
+const ERRORS: &str = "docs/errors";
+
+/// The emitted codes whose pages are still to come, sorted (6.7b spec
+/// §3.5.2, §7): a code here has no page yet, and is emitted. The pages'
+/// commits shorten the list; the last removes it.
+const NOT_YET: &[&str] = &[
+    "E0001", "E0002", "E0004", "E0010", "E0011", "E0012", "E0013", "E0014", "E0015", "E0016",
+    "E0020", "E0021", "E0022", "E0060", "E0070", "E0071", "E0072", "E0073", "E0074", "E0075",
+    "E0076", "E0077", "E0078", "E0079", "E0080", "E0081", "E0082", "E0083", "E0084", "E0085",
+    "E0086", "E0087", "E0089", "E0090", "E0091", "E0092", "E0093", "E0094", "E0095", "E0096",
+    "E0097", "E0098", "E0099", "E0100", "E0101", "E0102", "E0103", "E0104", "E0105", "E0106",
+    "E0107", "E0403", "E0601", "E0900", "E0902", "L0001", "M0001", "M0002", "M0003", "M0004",
+    "M0005", "M0006", "M0007", "M0008", "M0009", "M0010", "M0011", "M0012", "M0013", "M0014",
+    "M0015", "M0016", "M0017", "P0001", "P0002",
+];
+
+/// Whether `text` has an error code's form: `E`, `M`, `P`, `L` or `W`,
+/// then four digits.
+fn is_code(text: &str) -> bool {
+    let b = text.as_bytes();
+    b.len() == 5 && b"EMPLW".contains(&b[0]) && b[1..].iter().all(u8::is_ascii_digit)
+}
+
+/// The codes the Rust source `src` names, each with its line: its string
+/// literals, plain or raw, outside comments and test code, whose text is
+/// exactly a code.
+fn codes_in(src: &str) -> Vec<(String, usize)> {
+    let (b, _, literals) = lexed(src);
+    let (spans, _, whole) = test_code(&b);
+    if whole {
+        return Vec::new();
+    }
+    let s: Vec<char> = src.chars().collect();
+    let newlines: Vec<usize> = (0..s.len()).filter(|&i| s[i] == '\n').collect();
+    let line = |i: usize| newlines.partition_point(|&n| n < i) + 1;
+    let mut found = Vec::new();
+    for (start, end) in literals {
+        if spans.iter().any(|&(a, z)| a <= start && start < z) {
+            continue;
+        }
+        let literal: String = s[start..end].iter().collect();
+        let Some(open) = literal.find('"') else {
+            continue;
+        };
+        if !matches!(literal[..open].trim_end_matches('#'), "" | "r") {
+            continue;
+        }
+        let text = literal[open + 1..].trim_end_matches('#');
+        if let Some(code) = text.strip_suffix('"').filter(|t| is_code(t)) {
+            found.push((code.to_string(), line(start)));
+        }
+    }
+    found
+}
+
+/// Every code named in `crates/*/src`'s `.rs` files, test files aside as
+/// the `unsafe` scan finds them, each with its first site, `file:line`.
+fn emitted_codes(root: &Path) -> BTreeMap<String, String> {
+    let mut all = Vec::new();
+    files(root, "crates", &mut all);
+    let sources: Vec<(String, String)> = all
+        .into_iter()
+        .filter(|rel| rel.ends_with(".rs") && rel.split('/').nth(2) == Some("src"))
+        .map(|rel| {
+            let src = read(&root.join(&rel));
+            (rel, src)
+        })
+        .collect();
+    let named: BTreeSet<String> = sources
+        .iter()
+        .flat_map(|(rel, src)| {
+            test_code(&blank(src))
+                .1
+                .into_iter()
+                .flat_map(move |m| module_files(rel, &m))
+        })
+        .collect();
+    let mut codes = BTreeMap::new();
+    for (rel, src) in sources.iter().filter(|(rel, _)| !named.contains(rel)) {
+        for (code, line) in codes_in(src) {
+            codes.entry(code).or_insert_with(|| format!("{rel}:{line}"));
+        }
+    }
+    codes
+}
+
+/// Each page in `docs/errors/` but `README.md`, by its file's stem, and
+/// whether its status line says it is retired.
+fn error_pages(root: &Path) -> BTreeMap<String, bool> {
+    let mut all = Vec::new();
+    if root.join(ERRORS).is_dir() {
+        files(root, ERRORS, &mut all);
+    }
+    all.iter()
+        .filter_map(|rel| rel.strip_prefix(&format!("{ERRORS}/")))
+        .filter(|name| *name != "README.md")
+        .map(|name| {
+            let text = read(&root.join(ERRORS).join(name));
+            let status = text.lines().skip(1).find(|l| !l.trim().is_empty());
+            let retired = status.is_some_and(|l| l.starts_with("**Retired.**"));
+            (name.trim_end_matches(".md").to_string(), retired)
+        })
+        .collect()
+}
+
+#[test]
+fn the_code_scan_reads_literals_outside_comments_and_tests() {
+    // 6.7b spec §3.5.2's unit.
+    let src = [
+        "fn a() { d(\"E0010\"); let r = r\"M0003\"; let h = r#\"P0002\"#; }",
+        "// d(\"E0011\")",
+        "/* d(\"E0012\") */ fn b() {}",
+        "fn c() { x(\"E00100\"); x(\"E0010 \"); x(\"e0010\"); x(b\"E0013\"); }",
+        "#[cfg(test)]",
+        "mod tests { fn t() { x(\"E0014\") } }",
+        "#[test]",
+        "fn t() { x(\"E0015\") }",
+        "fn e() { x(\"L0001\"); let c = '\"'; x(\"W0000\") }",
+    ]
+    .join("\n");
+    let codes: Vec<(String, usize)> = codes_in(&src);
+    let want: Vec<(String, usize)> = [
+        ("E0010", 1),
+        ("M0003", 1),
+        ("P0002", 1),
+        ("L0001", 9),
+        ("W0000", 9),
+    ]
+    .iter()
+    .map(|&(c, l)| (c.to_string(), l))
+    .collect();
+    assert_eq!(codes, want);
+    assert!(codes_in("#![cfg(test)]\nfn f() { x(\"E0010\") }\n").is_empty());
+}
+
+/// Every code emitted outside tests has a page in `docs/errors/`, and
+/// every page's code is emitted, or the page says it is retired (6.7b
+/// spec §3.5.2; `docs/stability.md`'s retired codes). Rule 1: a scanned
+/// code has a page. Rule 2: a page that is not retired names a scanned
+/// code; a retired one names none. `NOT_YET` holds the codes whose pages
+/// are still to come.
+#[test]
+fn every_emitted_code_has_a_page_and_every_page_a_code() {
+    let root = root();
+    let emitted = emitted_codes(&root);
+    let pages = error_pages(&root);
+    let mut problems = Vec::new();
+    let mut sorted = NOT_YET.to_vec();
+    sorted.sort_unstable();
+    sorted.dedup();
+    if sorted != NOT_YET {
+        problems.push("NOT_YET is not sorted, or holds a code twice".to_string());
+    }
+    for code in NOT_YET {
+        if pages.contains_key(*code) {
+            problems.push(format!(
+                "{ERRORS}/{code}.md exists; take {code} off NOT_YET"
+            ));
+        }
+        if !emitted.contains_key(*code) {
+            problems.push(format!("{code} is on NOT_YET but is not emitted"));
+        }
+    }
+    for (code, site) in &emitted {
+        if !pages.contains_key(code) && !NOT_YET.contains(&code.as_str()) {
+            problems.push(format!(
+                "{code} is emitted at {site} but {ERRORS}/{code}.md is missing"
+            ));
+        }
+    }
+    for (code, &retired) in &pages {
+        if !is_code(code) {
+            problems.push(format!("{ERRORS}/{code}.md: its name is not a code"));
+        } else if let (true, Some(site)) = (retired, emitted.get(code)) {
+            problems.push(format!(
+                "{ERRORS}/{code}.md is retired, but {code} is emitted at {site}"
+            ));
+        } else if !retired && !emitted.contains_key(code) {
+            problems.push(format!(
+                "{ERRORS}/{code}.md: {code} is not emitted; mark it retired"
+            ));
+        }
+    }
+    assert!(
+        problems.is_empty(),
+        "the error index and the codes the compiler emits disagree:\n{}\na new \
+         code needs its page in docs/errors/, and a code no longer emitted keeps its \
+         page, marked retired (6.7b spec §3.5.2)",
+        problems.join("\n")
+    );
+}
+
 // The dependency inventory (spec §3.4, §3.5):
 // `docs/security/dependencies.md`'s tables against `Cargo.lock`,
 // `deny.toml` and the VS Code extension's lock, and `THIRD-PARTY-NOTICES`
diff --git a/docs/errors/README.md b/docs/errors/README.md
new file mode 100644
index 00000000..e99b6ea8
--- /dev/null
+++ b/docs/errors/README.md
@@ -0,0 +1,24 @@
+# The error index
+
+Every diagnostic `nova` prints carries a code, such as `E0010`, and ends
+with a link to that code's page here: `see
+https://sakeerin.github.io/nova/errors/E0010.html`. A page says what the
+code means and when it arises, shows a small program that gives it, and
+shows the change that fixes it. The language server sends the same link
+with each diagnostic.
+
+A code's letter says which part of `nova` gives it:
+
+- **E**: the compiler, from name resolution to the program's lowering;
+  most are errors, a few warnings.
+- **L**: the lexer, which reads the source's characters.
+- **P**: the parser, which reads its tokens.
+- **M**: the package manager, which reads `nova.toml` and `nova.lock` and
+  resolves the dependencies.
+
+A code no release gives any more keeps its page, marked retired, so that
+its number is never given to another diagnostic. `docs/stability.md` says
+how codes may change between releases.
+
+| Code | Title |
+|---|---|
````

- [ ] **Step 2: The tests on no page.** Each a command of its own:

  ```sh
  dfchk "Task 4 Step 2, before the build"
  cargo build --locked --workspace
  cargo test --locked --workspace --no-run > "$P/exec67b/t4-build.txt" 2>&1; echo "exit $?"; grep -c '^warning\|^error' "$P/exec67b/t4-build.txt"
  cleantmp; dfchk "Task 4 Step 2, before security and errors"
  S --test security --test errors > "$P/exec67b/t4-tests.txt" 2>&1; echo "exit $?"; grep '^test result' "$P/exec67b/t4-tests.txt"
  ```

  Expected: the build `Finished`, no warning; `exit 0` and `0`; `exit 0`,
  then `test result: ok. 2 passed; ...` (`errors`, 0.11 s at the split's
  `28d7ef65`: no page to read, no example to run, one `nova publish` for
  the local index) and `test result: ok. 22 passed; ...` (`security`, 6.7a's
  20 and the two new), in that order. **All pass before any page** (decision
  24): their reds are Step 3's and the mutants'. Any other output: stop,
  record it in the ledger, and ask the main session before going on.
  The replay printed each line as here (2026-12-20): the build in 0.4 s;
  `errors` in 0.12 s, `security` in 1.23 s. Then `cleantmp`.
- [ ] **Step 3: The inventory's red** (decision 24): `NOT_YET` emptied, a
  throwaway, restored from its copy. One command:

  ```sh
  bash "$P/exec67b/invred.sh" t4-tests
  ```

  Expected, as the split's throwaway at `28d7ef65`
  (`$P/split67b/runs/t4-tests/red.log`, `red-codes.txt`):

  ```
  invred: NOT_YET emptied (1 list)
  <the disk check's line>
  invred: t4-tests: exit 101; test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 21 filtered out; finished in ...
  invred: rule 1 names 75: E0001 E0002 E0004 E0010 E0011 E0012 E0013 E0014 E0015 E0016 E0020 E0021 E0022 E0060 E0070 E0071 E0072 E0073 E0074 E0075 E0076 E0077 E0078 E0079 E0080 E0081 E0082 E0083 E0084 E0085 E0086 E0087 E0089 E0090 E0091 E0092 E0093 E0094 E0095 E0096 E0097 E0098 E0099 E0100 E0101 E0102 E0103 E0104 E0105 E0106 E0107 E0403 E0601 E0900 E0902 L0001 M0001 M0002 M0003 M0004 M0005 M0006 M0007 M0008 M0009 M0010 M0011 M0012 M0013 M0014 M0015 M0016 M0017 P0001 P0002
  invred: exactly the codes asked
  invred: other lines in the message: 0
  invred: crates/nova-cli/tests/security.rs restored, the same bytes
  invred: status after restore: [ M crates/nova-cli/tests/security.rs ?? crates/nova-cli/tests/errors.rs ?? docs/errors/ ]
  ```

  each a line "<CODE> is emitted at <file>:<line> but
  docs/errors/<CODE>.md is missing" in the log, the 75 of spec §2.1 and the
  research's scan, E0000 and W0000 not among them (test code); the disk
  reading at least 6,451 MiB. Any other output: stop, record it in the
  ledger, and ask the main session before going on. The replay printed each
  line as here (2026-12-20), in 2 s: 10,349 MiB; `finished in 0.80s`; the 75
  lines in the log, the first `E0001 is emitted at
  crates/nova-driver/src/analyze.rs:261 but docs/errors/E0001.md is
  missing`.
- [ ] **Step 4: The checks** (Conventions), with this step's labels and
  prefix `4`. Expected: as the Conventions give them, the file rule
  `diffrule: fa4acd56..the working tree: 15 files: code 6, index 1, tests
  7, text 1` and `diffrule: ok 15 files`, as at the split's `0c7da51f`
  (14 files and `tests 6` at `28d7ef65`, before the re-cut).
  The replay printed so (2026-12-20), each command timed by its own runner
  as the Conventions write it (decision 26): `cargo check` 1 s, `cargo fmt`
  1 s, the two Clippy commands 1 and 0 s, `cargo doc` 1 s, each `exit 0` and
  `0`; the file rule's two lines, then `14 files`; the lock; `0`.
- [ ] **Step 5: Commit.** The message:

```sh
cat > "$P/exec67b/msg-67b-t4.txt" <<'EOF'
test: the error index's inventory, pages and examples

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  Then `git add -A`; `git status --short` lists one `M` and two `A`; `git
  commit -F "$P/exec67b/msg-67b-t4.txt"`; `git diff --stat 0c7da51f HEAD --
  . ':(exclude)docs/superpowers'` prints nothing. The replay's commit
  `4977373e` (` 3 files changed, 979 insertions(+), 10 deletions(-)`), its
  diff against `28d7ef65`, the split's commit then, empty (2026-12-20).

### Task 5: The error index, E0001 to E0022

**Files:** one block, `t5-docs`: 13 pages, 677 lines, each `docs/errors/<CODE>.md`: `E0001` 52, `E0002` 47, `E0004` 88, `E0010` 47, `E0011` 42, `E0012` 37, `E0013` 62, `E0014` 47, `E0015` 59, `E0016` 44, `E0020` 58, `E0021` 53, `E0022` 41; their rows in `docs/errors/README.md` (+13); `crates/nova-cli/tests/security.rs` (+7 -8: 13 codes off `NOT_YET`, 62 left on it).

- [ ] **Step 1: The red** (decision 24): the block's `security.rs` alone, its
  codes off `NOT_YET` before their pages, a throwaway restored from its
  copy. Each a command of its own:

  ```sh
  block t5-docs
  bash "$P/exec67b/invred.sh" t5-docs
  ```

  Expected: nothing from `block`; then, as the split's at the block's parent
  (`$P/split67b/runs/t5-docs/red.log`, the panic at
  `crates/nova-cli/tests/security.rs:1322:5`):

  ```
  invred: t5-docs: crates/nova-cli/tests/security.rs +7 -8
  <the disk check's line>
  invred: t5-docs: exit 101; test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 21 filtered out; finished in ...
  invred: rule 1 names 13: E0001 E0002 E0004 E0010 E0011 E0012 E0013 E0014 E0015 E0016 E0020 E0021 E0022
  invred: exactly the codes asked
  invred: other lines in the message: 0
  invred: crates/nova-cli/tests/security.rs restored, the same bytes
  invred: status after restore: []
  ```

  each a line "<CODE> is emitted at <file>:<line> but
  docs/errors/<CODE>.md is missing" in the log; the disk reading at
  least 6,451 MiB. Any other output: stop, record it in the ledger, and ask
  the main session before going on. The replay printed each line as here
  (2026-12-20): 10,349 MiB; `finished in 0.82s`; the panic at
  `security.rs:1322:5`.
- [ ] **Step 2: The block.** `patch_block t5-docs` (the block below), then
  `git status --short`. Expected: nothing from `patch_block`; 2 ` M`
  lines (`crates/nova-cli/tests/security.rs` and
  `docs/errors/README.md`) and 13 `??` lines, the pages.

<!-- patch t5-docs -->
````diff
diff --git a/crates/nova-cli/tests/security.rs b/crates/nova-cli/tests/security.rs
index 97e9dbef..e5cc3bc6 100644
--- a/crates/nova-cli/tests/security.rs
+++ b/crates/nova-cli/tests/security.rs
@@ -1143,14 +1143,13 @@ const ERRORS: &str = "docs/errors";
 /// §3.5.2, §7): a code here has no page yet, and is emitted. The pages'
 /// commits shorten the list; the last removes it.
 const NOT_YET: &[&str] = &[
-    "E0001", "E0002", "E0004", "E0010", "E0011", "E0012", "E0013", "E0014", "E0015", "E0016",
-    "E0020", "E0021", "E0022", "E0060", "E0070", "E0071", "E0072", "E0073", "E0074", "E0075",
-    "E0076", "E0077", "E0078", "E0079", "E0080", "E0081", "E0082", "E0083", "E0084", "E0085",
-    "E0086", "E0087", "E0089", "E0090", "E0091", "E0092", "E0093", "E0094", "E0095", "E0096",
-    "E0097", "E0098", "E0099", "E0100", "E0101", "E0102", "E0103", "E0104", "E0105", "E0106",
-    "E0107", "E0403", "E0601", "E0900", "E0902", "L0001", "M0001", "M0002", "M0003", "M0004",
-    "M0005", "M0006", "M0007", "M0008", "M0009", "M0010", "M0011", "M0012", "M0013", "M0014",
-    "M0015", "M0016", "M0017", "P0001", "P0002",
+    "E0060", "E0070", "E0071", "E0072", "E0073", "E0074", "E0075", "E0076", "E0077", "E0078",
+    "E0079", "E0080", "E0081", "E0082", "E0083", "E0084", "E0085", "E0086", "E0087", "E0089",
+    "E0090", "E0091", "E0092", "E0093", "E0094", "E0095", "E0096", "E0097", "E0098", "E0099",
+    "E0100", "E0101", "E0102", "E0103", "E0104", "E0105", "E0106", "E0107", "E0403", "E0601",
+    "E0900", "E0902", "L0001", "M0001", "M0002", "M0003", "M0004", "M0005", "M0006", "M0007",
+    "M0008", "M0009", "M0010", "M0011", "M0012", "M0013", "M0014", "M0015", "M0016", "M0017",
+    "P0001", "P0002",
 ];
 
 /// Whether `text` has an error code's form: `E`, `M`, `P`, `L` or `W`,
diff --git a/docs/errors/E0001.md b/docs/errors/E0001.md
new file mode 100644
index 00000000..baa60eaa
--- /dev/null
+++ b/docs/errors/E0001.md
@@ -0,0 +1,52 @@
+# E0001: Cannot find a name
+
+**Error.** A name in the program does not refer to anything that is in
+scope.
+
+Every name a program uses must be declared somewhere it can see: a local
+variable, a parameter, an item of the module, an item it imports, or a
+name std provides to every program. E0001 is the error for a name that
+none of these declares, usually a misspelling or a missing `import`. The
+message says what kind of thing was looked for. The cases are:
+
+- a variable, function, constant, type, record or trait that is not in
+  scope;
+- a module named by `import` that does not exist: no file of that name
+  beside the importing file or in the package, no dependency, and no std
+  module; a module that imports itself; a file in `tests/` importing its
+  own package when the package has no `src/lib.nova`; and a
+  dev-dependency imported from outside the package's `tests/` files;
+- a name listed in `import m::{...}` that the module `m` does not define,
+  or does not make `pub`;
+- a variant that its type does not have, written `Type::Variant`, or a
+  pattern naming a variant that is not one of the matched type's;
+- an associated function that a type, or a generic parameter's bounds,
+  does not declare, written `Type::name(...)`;
+- an associated type that no bound of a generic parameter declares, or
+  that an inherent impl names, since an inherent impl implements no
+  trait.
+
+When a similar name is in scope, the diagnostic suggests it. A std item
+that exists only on another target is not E0001 but
+[E0092](E0092.md).
+
+## Example
+
+```nova,error=E0001
+fn main() {
+    let total = 1 + 2
+    println("${totl}")
+}
+```
+
+## Fix
+
+Spell the name as it is declared, or declare or import what it names.
+Here the variable is `total`:
+
+```nova,fixed
+fn main() {
+    let total = 1 + 2
+    println("${total}")
+}
+```
diff --git a/docs/errors/E0002.md b/docs/errors/E0002.md
new file mode 100644
index 00000000..e2045e7e
--- /dev/null
+++ b/docs/errors/E0002.md
@@ -0,0 +1,47 @@
+# E0002: A name defined twice
+
+**Error.** A module declares or imports two things under one name.
+
+Within a module, each name means one thing. Values (functions,
+constants, extern functions and the variants of sum types), types
+(records and sum types) and traits each have a namespace of their own,
+and E0002 is given when a name is taken twice in one of them:
+
+- two items of one module with the same name, such as two functions
+  `area`, a function and a variant of one name, or two types or two
+  traits of one name; the second is labelled
+  "redefined here" and the first "first defined here";
+- an item named like one of the compiler's builtins, such as a function
+  `println`; a note says the name is a builtin;
+- an `import` that brings in a name the module already defines or
+  imports.
+
+Nova has no overloading: two functions that differ only in their
+parameters still share one name, and are E0002.
+
+## Example
+
+```nova,error=E0002
+fn area(width: Int, height: Int) -> Int { width * height }
+
+fn area(side: Int) -> Int { side * side }
+
+fn main() {
+    println("${area(2, 3)}")
+}
+```
+
+## Fix
+
+Give each item a name of its own, and use the new name where the second
+item is meant:
+
+```nova,fixed
+fn area(width: Int, height: Int) -> Int { width * height }
+
+fn square_area(side: Int) -> Int { side * side }
+
+fn main() {
+    println("${area(2, 3)} ${square_area(4)}")
+}
+```
diff --git a/docs/errors/E0004.md b/docs/errors/E0004.md
new file mode 100644
index 00000000..d165ab5e
--- /dev/null
+++ b/docs/errors/E0004.md
@@ -0,0 +1,88 @@
+# E0004: A module and a dependency share a name
+
+**Error.** An `import` names both a module of the package and one of its
+dependencies.
+
+Inside a package, `import util` can mean two things: the package's own
+module `util`, the file `src/util.nova`, or a dependency named `util` in
+the package's `nova.toml`. When both exist, the import is ambiguous and
+`nova` refuses it rather than choose one. The error is labelled at the
+import, with a second label at the dependency's entry in `nova.toml`, and
+its message names both the module's file and that entry.
+
+## Example
+
+The program `app` depends on the library `util`, and also has a module
+`src/util.nova` of its own:
+
+```toml,error=E0004,file=app/nova.toml
+[package]
+name = "app"
+version = "0.1.0"
+edition = "2026"
+
+[dependencies]
+util = { path = "../util" }
+```
+
+```nova,error=E0004,file=app/src/main.nova
+import util
+
+fn main() {}
+```
+
+```nova,error=E0004,file=app/src/util.nova
+pub fn helper() {}
+```
+
+```toml,error=E0004,file=util/nova.toml
+[package]
+name = "util"
+version = "0.1.0"
+edition = "2026"
+```
+
+```nova,error=E0004,file=util/src/lib.nova
+pub fn greet() {}
+```
+
+## Fix
+
+Rename the package's module, and the imports that name it, so that each
+name means one thing. Here `src/util.nova` becomes `src/helpers.nova`,
+and `main` imports both:
+
+```toml,fixed,file=app/nova.toml
+[package]
+name = "app"
+version = "0.1.0"
+edition = "2026"
+
+[dependencies]
+util = { path = "../util" }
+```
+
+```nova,fixed,file=app/src/main.nova
+import util
+import helpers
+
+fn main() {
+    greet()
+    helper()
+}
+```
+
+```nova,fixed,file=app/src/helpers.nova
+pub fn helper() {}
+```
+
+```toml,fixed,file=util/nova.toml
+[package]
+name = "util"
+version = "0.1.0"
+edition = "2026"
+```
+
+```nova,fixed,file=util/src/lib.nova
+pub fn greet() {}
+```
diff --git a/docs/errors/E0010.md b/docs/errors/E0010.md
new file mode 100644
index 00000000..4bbcdcda
--- /dev/null
+++ b/docs/errors/E0010.md
@@ -0,0 +1,47 @@
+# E0010: Type mismatch
+
+**Error.** A value's type is not the type its place requires.
+
+Nova checks each value against the type that the place it goes to asks
+for, and E0010 is the error for every place where the two differ. The
+message names the place and both types. The places include:
+
+- a `let` with a type, a constant's declared type, and an assignment to
+  a variable, a field or an array element;
+- a function's argument, its `return` value and its body's last
+  expression, a closure's body against its declared return type, and a
+  value called with arguments its type does not take;
+- a field of a record literal, and its `..` base;
+- an operator's two operands, which must have one type, and the operand
+  of `!`, `~`, `&&` or `||`;
+- an `if` or `while` condition and a match guard, which must be `Bool`;
+  an array index, an array's length and a range's bounds, which must be
+  `Int`;
+- the two branches of an `if` and `else`, the arms of a `match`, and the
+  elements of an array literal, which must have one type; and an `if`
+  without `else`, whose block must give `()`;
+- a pattern, which must fit the matched value: a tuple pattern with
+  another number of elements, or a variant of another type, is E0010.
+
+A few E0010s are about a type rather than a value: an `impl` block for a
+type that is not a named type, a trait implemented for an array, and a
+record literal whose name is not a record.
+
+## Example
+
+```nova,error=E0010
+fn main() {
+    let s: String = 1
+}
+```
+
+## Fix
+
+Give the place a value of the type it asks for, or change the type it
+declares. Here the variable is given a `String`:
+
+```nova,fixed
+fn main() {
+    let s: String = "1"
+}
+```
diff --git a/docs/errors/E0011.md b/docs/errors/E0011.md
new file mode 100644
index 00000000..bc3eba86
--- /dev/null
+++ b/docs/errors/E0011.md
@@ -0,0 +1,42 @@
+# E0011: Cannot infer a type
+
+**Error.** Nova cannot work out a value's type from the program, and
+nothing states it.
+
+Nova infers most types from how values are made and used, so a program
+rarely writes them. Sometimes the program gives too little to go on: an
+empty array literal `[]` says nothing about its elements, and a generic
+function's result may not say what its type parameter is. E0011 is given
+where such a type is still unknown at the end of a function, with a
+label at each place that has it, so one missing annotation can give
+several E0011s. It is also given:
+
+- for a method call, or a tuple element read such as `.0`, on a value
+  whose type is not yet known at that point;
+- for a call `Type::name()` that an impl provides, when the type
+  arguments of `Type` cannot be worked out from the call alone;
+- rarely, while compiling, for a generic function that would be
+  compiled with a type argument that is still unknown.
+
+## Example
+
+The array is empty, so nothing says what it holds:
+
+```nova,error=E0011
+fn main() {
+    let names = []
+    println("${names.len()}")
+}
+```
+
+## Fix
+
+Add a type annotation where the value is declared, or give the value an
+element or argument that shows its type.
+
+```nova,fixed
+fn main() {
+    let names: [String] = []
+    println("${names.len()}")
+}
+```
diff --git a/docs/errors/E0012.md b/docs/errors/E0012.md
new file mode 100644
index 00000000..a624f0f5
--- /dev/null
+++ b/docs/errors/E0012.md
@@ -0,0 +1,37 @@
+# E0012: Wrong number of type arguments
+
+**Error.** A type is written with more or fewer type arguments than it
+takes.
+
+A generic type declares its type parameters, and every use of it must
+give one type argument for each: `Option` takes one, so `Option<Int>` is
+a type and `Option` alone or `Option<Int, String>` is not. E0012 is
+given for:
+
+- a record or sum type given another number of type arguments than it
+  declares; the message says how many it expects and how many it found;
+- a built-in type that takes none, such as `Int<Bool>` or
+  `String<Int>`;
+- a generic parameter given type arguments, as `T<Int>`;
+- `Future` given other than exactly one;
+- an associated type, such as `Self::Item<Int>`, given any.
+
+## Example
+
+```nova,error=E0012
+fn main() {
+    let found: Option<Int, String> = None
+}
+```
+
+## Fix
+
+Give the type as many type arguments as it declares. If a second type is
+needed, use a type that holds two, such as `Result<Int, String>`, or a
+tuple. Here `Option` takes one:
+
+```nova,fixed
+fn main() {
+    let found: Option<Int> = None
+}
+```
diff --git a/docs/errors/E0013.md b/docs/errors/E0013.md
new file mode 100644
index 00000000..c93d6668
--- /dev/null
+++ b/docs/errors/E0013.md
@@ -0,0 +1,62 @@
+# E0013: A type without a trait or operator it needs
+
+**Error.** A value is used in a way its type does not support: it lacks
+the trait, or the operator, that the use needs.
+
+Some uses of a value need its type to provide something. String
+interpolation needs text, an operator needs a type it is defined for,
+and a generic function's bound needs an implementation. E0013 is given
+when the type does not provide it:
+
+- **interpolation:** `"${value}"` takes an `Int`, `Float`, `Bool`, `Char`
+  or `String` as it is; a value of any other type must implement
+  `Display`, whose one method is `fmt(self) -> String`. An array cannot
+  implement `Display`: interpolate its elements instead, or wrap it in a
+  record that does;
+- **operators:** arithmetic (`+`, `-`, `*`, `/`, `%`) is defined for
+  `Int` and `Float`, and `+` also joins two `String`s; comparison (`<`,
+  `<=`, `>`, `>=`) for `Int`, `Float` and `Char`; equality (`==`, `!=`)
+  for `Int`, `Float`, `Bool`, `Char`, `String` and `()`; the bitwise
+  operators for `Int`; and negation for `Int` and `Float`. No operator is
+  defined yet for a record, a sum type such as `Option<Int>`, or a tuple;
+- **bounds:** a generic function with a bound, such as
+  `fn show<T: Display>(v: T)`, called with a type that does not
+  implement the trait. This is found when the program is compiled from
+  `main`, so only a call that `main` can reach gives it;
+- rarely, while compiling, a trait method called on a type that has no
+  implementation of the trait.
+
+When both operands of an operator have different types, the error is
+[E0010](E0010.md), not E0013.
+
+## Example
+
+`Point` is a record of its own, so interpolating it needs `Display`:
+
+```nova,error=E0013
+record Point { x: Int, y: Int }
+
+fn main() {
+    let p = Point { x: 1, y: 2 }
+    println("${p}")
+}
+```
+
+## Fix
+
+Implement the trait the use needs for the type, or use a part of the
+value that already supports it, such as `"${p.x}"`. Here `Point`
+implements `Display`, from std, which every program can name:
+
+```nova,fixed
+record Point { x: Int, y: Int }
+
+impl Display for Point {
+    fn fmt(self) -> String { "(${self.x}, ${self.y})" }
+}
+
+fn main() {
+    let p = Point { x: 1, y: 2 }
+    println("${p}")
+}
+```
diff --git a/docs/errors/E0014.md b/docs/errors/E0014.md
new file mode 100644
index 00000000..14f9cb6c
--- /dev/null
+++ b/docs/errors/E0014.md
@@ -0,0 +1,47 @@
+# E0014: No such field or method
+
+**Error.** A field, method or index is used on a value whose type does
+not have it, or a record literal's fields do not match its record.
+
+A value's type decides which fields it has, which methods can be called
+on it, and whether it can be indexed. E0014 is given when the program
+asks a type for something it lacks:
+
+- **a field:** `p.z` on a record with no field `z`, `t.2` on a tuple of
+  two, or any field on a value that is neither a record nor a tuple;
+- **a method:** `x.name()` when neither the type's own impls nor any
+  trait in scope gives it a method `name`, including on an array; this
+  covers a method whose impl is for another instance of a generic type,
+  such as a method of `impl Pair<Int>` called on a `Pair<String>`;
+- **an index:** `x[i]`, read or assigned, on a value that is not an
+  array;
+- **a record literal:** a field the record does not declare, a field
+  given twice, or fields left out; the message lists the missing ones.
+
+When a field of a similar name exists, the diagnostic suggests it.
+
+## Example
+
+```nova,error=E0014
+record Point { x: Int, y: Int }
+
+fn main() {
+    let p = Point { x: 1, y: 2 }
+    println("${p.z}")
+}
+```
+
+## Fix
+
+Use a field or method the type has, or add it to the type: a field to
+the record's declaration, a method to an `impl` block. Here the field is
+`y`:
+
+```nova,fixed
+record Point { x: Int, y: Int }
+
+fn main() {
+    let p = Point { x: 1, y: 2 }
+    println("${p.y}")
+}
+```
diff --git a/docs/errors/E0015.md b/docs/errors/E0015.md
new file mode 100644
index 00000000..28307e47
--- /dev/null
+++ b/docs/errors/E0015.md
@@ -0,0 +1,59 @@
+# E0015: An ambiguous method or associated item
+
+**Error.** A method, associated function or associated type is named,
+and more than one declaration of it applies.
+
+Nova picks the method or associated item a name means by looking at the
+type's impls and the traits in scope. When two of them provide the same
+name and nothing in the call says which, Nova does not choose one, and
+gives E0015. The cases are:
+
+- a method call `value.name()` where more than one trait in scope
+  provides `name` for the value's type;
+- an associated function call `Type::name()` that more than one trait in
+  scope provides, or that two inherent impls of the type provide, such as
+  `impl Box<Int>` and `impl Box<Bool>` each declaring `tag()`;
+- an associated function called on a generic parameter, `T::name()`, when
+  more than one of `T`'s bounds declares it;
+- an associated type `T::Item` when more than one of `T`'s bounds
+  declares `Item`.
+
+## Example
+
+Both traits give `Shoe` a method `size`:
+
+```nova,error=E0015
+trait Metric { fn size(self) -> Int }
+trait Imperial { fn size(self) -> Int }
+
+record Shoe { eu: Int }
+
+impl Metric for Shoe { fn size(self) -> Int { self.eu } }
+impl Imperial for Shoe { fn size(self) -> Int { self.eu - 33 } }
+
+fn main() {
+    let shoe = Shoe { eu: 42 }
+    println("${shoe.size()}")
+}
+```
+
+## Fix
+
+Give the declarations different names, so that each call names one of
+them; or, where only one is needed, remove the other impl or bound. Here
+the second trait's method becomes `us_size`:
+
+```nova,fixed
+trait Metric { fn size(self) -> Int }
+trait Imperial { fn us_size(self) -> Int }
+
+record Shoe { eu: Int }
+
+impl Metric for Shoe { fn size(self) -> Int { self.eu } }
+impl Imperial for Shoe { fn us_size(self) -> Int { self.eu - 33 } }
+
+fn main() {
+    let shoe = Shoe { eu: 42 }
+    println("${shoe.size()} ${shoe.us_size()}")
+}
+```
diff --git a/docs/errors/E0016.md b/docs/errors/E0016.md
new file mode 100644
index 00000000..3ef49575
--- /dev/null
+++ b/docs/errors/E0016.md
@@ -0,0 +1,44 @@
+# E0016: Wrong number of arguments
+
+**Error.** A call supplies more or fewer arguments than its function
+takes, or a variant is built or matched with another number of fields
+than it has.
+
+Nova has no default or optional arguments: a call gives exactly one
+argument for each parameter. E0016 is given, with both counts in its
+message, for:
+
+- a call of a function, an associated function `Type::name(...)`, or a
+  builtin such as `println`;
+- a method call `value.name(...)`, whose count leaves out the receiver
+  `self`, and a call of a trait's method or associated function;
+- a variant built with another number of fields than it declares, such
+  as `Some(1, 2)`;
+- a variant pattern with another number of fields than the variant has,
+  such as `Some(a, b) =>`.
+
+A call of a closure, or of a value of a function type, with the wrong
+arguments is [E0010](E0010.md) instead.
+
+## Example
+
+```nova,error=E0016
+fn square(n: Int) -> Int { n * n }
+
+fn main() {
+    println("${square(3, 4)}")
+}
+```
+
+## Fix
+
+Pass one argument per parameter, or change the function to take what
+the calls give it. Here `square` takes one number:
+
+```nova,fixed
+fn square(n: Int) -> Int { n * n }
+
+fn main() {
+    println("${square(3)}")
+}
+```
diff --git a/docs/errors/E0020.md b/docs/errors/E0020.md
new file mode 100644
index 00000000..0b4eb9a9
--- /dev/null
+++ b/docs/errors/E0020.md
@@ -0,0 +1,58 @@
+# E0020: A match that does not cover every value
+
+**Error.** A `match` has no arm for some of the values its scrutinee can
+take.
+
+A `match` must handle every value of the type it matches, so that it
+always has an arm to run. Nova checks its arms against the type: every
+variant of a sum type, `true` and `false` for a `Bool`, and, for a type
+with too many values to list, such as `Int` or `String`, an arm that
+matches anything, `_` or a name. E0020 is given when some value is left
+over, and its message lists patterns that are not covered, such as a
+missing variant or `_`. A `match` with no arms at all is E0020 too.
+
+Patterns that only cover a value in part count as they should: an arm
+`Some(1)` does not cover `Some(2)`, and a guard (`if ...`) does not count
+toward covering its pattern.
+
+## Example
+
+The traffic light has three colours, and the `match` handles two:
+
+```nova,error=E0020
+type Light = | Red | Amber | Green
+
+fn wait(light: Light) -> Int {
+    match light {
+        Red => 30
+        Green => 0
+    }
+}
+
+fn main() {
+    println("${wait(Red)}")
+}
+```
+
+## Fix
+
+Add an arm for each value the message lists, or a last arm `_ =>` for
+all the rest. Listing the variants is clearer when a sum type may gain
+one later, since the `match` then gives E0020 again where it needs the
+new arm.
+
+```nova,fixed
+type Light = | Red | Amber | Green
+
+fn wait(light: Light) -> Int {
+    match light {
+        Red => 30
+        Amber => 5
+        Green => 0
+    }
+}
+
+fn main() {
+    println("${wait(Red)}")
+}
+```
diff --git a/docs/errors/E0021.md b/docs/errors/E0021.md
new file mode 100644
index 00000000..2168db31
--- /dev/null
+++ b/docs/errors/E0021.md
@@ -0,0 +1,53 @@
+# E0021: An unreachable pattern
+
+**Warning.** A `match` arm, or an alternative of an or-pattern, can never
+match; the program still builds.
+
+A `match` tries its arms in order and runs the first that matches. An
+arm whose every value an earlier arm already matches can never run: most
+often it comes after a catch-all arm, `_` or a plain name, which matches
+everything. E0021 marks such an arm, "this arm is never reached".
+
+It also marks an alternative of an or-pattern (`a | b`) that can never
+match, because an earlier arm or an earlier alternative of the same
+pattern already covers it, as in `1 | 1 =>`.
+
+Usually the order is wrong, or the arm is left over from an earlier
+version of the code. The warning does not stop the build: `nova check`
+succeeds, and `nova run` and `nova build` go on, but the arm's code never
+runs.
+
+## Example
+
+The catch-all arm comes first, so the arm for `0` is never reached:
+
+```nova,error=E0021
+fn describe(n: Int) -> String {
+    match n {
+        _ => "many"
+        0 => "none"
+    }
+}
+
+fn main() {
+    println(describe(0))
+}
+```
+
+## Fix
+
+Put the more specific arms before the catch-all, or remove the arm that
+cannot run:
+
+```nova,fixed
+fn describe(n: Int) -> String {
+    match n {
+        0 => "none"
+        _ => "many"
+    }
+}
+
+fn main() {
+    println(describe(0))
+}
+```
diff --git a/docs/errors/E0022.md b/docs/errors/E0022.md
new file mode 100644
index 00000000..d890c54a
--- /dev/null
+++ b/docs/errors/E0022.md
@@ -0,0 +1,41 @@
+# E0022: A `let` or `for` pattern that might not match
+
+**Error.** A `let` or a `for` loop binds with a pattern that some values
+do not match.
+
+A `let` and a `for` loop have no other branch to take, so their pattern
+must match every value of its type. Such a pattern is made of names,
+`_`, tuples of these, and a variant of a sum type that has only one
+variant. A pattern that can fail, such as `Some(x)`, which `None` does
+not match, or a literal such as `0` inside a tuple, is refutable, and
+E0022 is given for it in:
+
+- a `let`, as `let Some(x) = found`;
+- a `for` loop's binding, as `for (name, 0) in pairs`.
+
+The label lists values the pattern does not match, such as `None`.
+
+## Example
+
+```nova,error=E0022
+fn main() {
+    let found: Option<Int> = Some(1)
+    let Some(n) = found
+    println("${n}")
+}
+```
+
+## Fix
+
+Use a `match`, which can say what to do with the values the pattern does
+not match:
+
+```nova,fixed
+fn main() {
+    let found: Option<Int> = Some(1)
+    match found {
+        Some(n) => println("${n}")
+        None => println("nothing")
+    }
+}
+```
diff --git a/docs/errors/README.md b/docs/errors/README.md
index e99b6ea8..af40362f 100644
--- a/docs/errors/README.md
+++ b/docs/errors/README.md
@@ -22,3 +22,16 @@ how codes may change between releases.
 
 | Code | Title |
 |---|---|
+| [E0001](E0001.md) | Cannot find a name |
+| [E0002](E0002.md) | A name defined twice |
+| [E0004](E0004.md) | A module and a dependency share a name |
+| [E0010](E0010.md) | Type mismatch |
+| [E0011](E0011.md) | Cannot infer a type |
+| [E0012](E0012.md) | Wrong number of type arguments |
+| [E0013](E0013.md) | A type without a trait or operator it needs |
+| [E0014](E0014.md) | No such field or method |
+| [E0015](E0015.md) | An ambiguous method or associated item |
+| [E0016](E0016.md) | Wrong number of arguments |
+| [E0020](E0020.md) | A match that does not cover every value |
+| [E0021](E0021.md) | An unreachable pattern |
+| [E0022](E0022.md) | A `let` or `for` pattern that might not match |
````

- [ ] **Step 3: The green.** Each a command of its own:

  ```sh
  cleantmp; dfchk "Task 5 Step 3, before security and errors"
  S --test security --test errors > "$P/exec67b/t5-tests.txt" 2>&1; echo "exit $?"; grep '^test result' "$P/exec67b/t5-tests.txt"
  ```

  Expected: `exit 0`, then `test result: ok. 2 passed; ...` (`errors`:
  the shape of the 13 pages and every example on them, 0.77 s at
  the split's `d1d6a010`) and `test result: ok. 22 passed; ...` (`security`),
  in that order. Any other output: stop, record it in the ledger, and ask
  the main session before going on; a page whose example fails is the
  page's, and goes to the main session with the test's lines. The replay
  printed each line as here (2026-12-20), Step 2's too: `errors` in 0.83 s,
  `security` in 1.23 s. Then `cleantmp`.
- [ ] **Step 4: `LINKED_TO_COME`'s reason** (decision 25): the list emptied,
  a throwaway restored from its copy, on the block's tree. One command:

  ```sh
  bash "$P/exec67b/invred.sh" linked
  ```

  Expected, as the split's throwaway at `d1d6a010`
  (`$P/split67b/runs/t5-docs/linked-red.log`):

  ```
  invred: LINKED_TO_COME emptied (1 list)
  <the disk check's line>
  invred: linked: exit 101; test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1 filtered out; finished in ...
  the error index's pages are not as 6.7b spec §3.1 lays them out:
  docs/errors/E0001.md: line 31: the link `E0092.md` names no page here
  invred: crates/nova-cli/tests/errors.rs restored, the same bytes
  invred: status after restore: [<Step 2's 15 lines>]
  ```

  E0001's link to E0092, whose page Task 7 adds: why Task 4's form holds
  the list. Any other output: stop, record it in the ledger, and ask the
  main session before going on. The replay printed each line as here
  (2026-12-20): 10,348 MiB; `finished in 0.00s`; the status Step 2's 15
  lines. Then `cleantmp`.
- [ ] **Step 5: The checks** (Conventions), with this step's labels and
  prefix `5`. Expected: as the Conventions give them, the file rule
  `diffrule: fa4acd56..the working tree: 28 files: code 6, index 1, pages
  13, tests 7, text 1` and `diffrule: ok 28 files`, as at the split's
  `7e145c27` (27 files and `tests 6` at `d1d6a010`, before the re-cut, as
  the replay printed).
  The replay printed so (2026-12-20), each command timed by its own runner
  as the Conventions write it (decision 26): `cargo check` 0 s, `cargo fmt`
  2 s, the two Clippy commands 0 and 0 s, `cargo doc` 2 s, each `exit 0` and
  `0`; the file rule's two lines; the lock; `0`.
- [ ] **Step 6: Commit.** The message:

```sh
cat > "$P/exec67b/msg-67b-t5.txt" <<'EOF'
docs: the error index, E0001 to E0022

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  Then `git add -A`; `git status --short` lists 2 `M` and 13 `A`; `git
  commit -F "$P/exec67b/msg-67b-t5.txt"`; `git diff --stat 7e145c27 HEAD --
  . ':(exclude)docs/superpowers'` prints nothing. The replay's commit
  `00b66b7b` (` 15 files changed, 697 insertions(+), 8 deletions(-)`), its
  diff against `d1d6a010`, the split's commit then, empty (2026-12-20).

### Task 6: The error index, E0060 to E0089

**Files:** one block, `t6-docs`: 21 pages, 1029 lines, each `docs/errors/<CODE>.md`: `E0060` 45, `E0070` 52, `E0071` 59, `E0072` 59, `E0073` 43, `E0074` 50, `E0075` 84, `E0076` 30, `E0077` 50, `E0078` 101, `E0079` 67, `E0080` 54, `E0081` 35, `E0082` 49, `E0083` 39, `E0084` 46, `E0085` 41, `E0086` 35, `E0087` 43, `E0088` 14, `E0089` 33; their rows in `docs/errors/README.md` (+21); `crates/nova-cli/tests/security.rs` (+0 -2: 20 codes off `NOT_YET`, 42 left on it; E0088, retired and not emitted, was never on it). E0088's page is retired: no example, no fix, and no row of `NOT_YET` (spec §3.1).

- [ ] **Step 1: The red** (decision 24): the block's `security.rs` alone, its
  codes off `NOT_YET` before their pages, a throwaway restored from its
  copy. Each a command of its own:

  ```sh
  block t6-docs
  bash "$P/exec67b/invred.sh" t6-docs
  ```

  Expected: nothing from `block`; then, as the split's at the block's parent
  (`$P/split67b/runs/t6-docs/red.log`, the panic at
  `crates/nova-cli/tests/security.rs:1320:5`):

  ```
  invred: t6-docs: crates/nova-cli/tests/security.rs +0 -2
  <the disk check's line>
  invred: t6-docs: exit 101; test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 21 filtered out; finished in ...
  invred: rule 1 names 20: E0060 E0070 E0071 E0072 E0073 E0074 E0075 E0076 E0077 E0078 E0079 E0080 E0081 E0082 E0083 E0084 E0085 E0086 E0087 E0089
  invred: exactly the codes asked
  invred: other lines in the message: 0
  invred: crates/nova-cli/tests/security.rs restored, the same bytes
  invred: status after restore: []
  ```

  each a line "<CODE> is emitted at <file>:<line> but
  docs/errors/<CODE>.md is missing" in the log, E0088 not among them (retired, not emitted); the disk reading at
  least 6,451 MiB. Any other output: stop, record it in the ledger, and ask
  the main session before going on. The replay printed each line as here
  (2026-12-20): 10,348 MiB; `finished in 0.83s`; the panic at
  `security.rs:1320:5`; E0088 not in the log.
- [ ] **Step 2: The block.** `patch_block t6-docs` (the block below), then
  `git status --short`. Expected: nothing from `patch_block`; 2 ` M`
  lines (`crates/nova-cli/tests/security.rs` and
  `docs/errors/README.md`) and 21 `??` lines, the pages.

<!-- patch t6-docs -->
````diff
diff --git a/crates/nova-cli/tests/security.rs b/crates/nova-cli/tests/security.rs
index e5cc3bc6..2cbf61b1 100644
--- a/crates/nova-cli/tests/security.rs
+++ b/crates/nova-cli/tests/security.rs
@@ -1143,8 +1143,6 @@ const ERRORS: &str = "docs/errors";
 /// §3.5.2, §7): a code here has no page yet, and is emitted. The pages'
 /// commits shorten the list; the last removes it.
 const NOT_YET: &[&str] = &[
-    "E0060", "E0070", "E0071", "E0072", "E0073", "E0074", "E0075", "E0076", "E0077", "E0078",
-    "E0079", "E0080", "E0081", "E0082", "E0083", "E0084", "E0085", "E0086", "E0087", "E0089",
     "E0090", "E0091", "E0092", "E0093", "E0094", "E0095", "E0096", "E0097", "E0098", "E0099",
     "E0100", "E0101", "E0102", "E0103", "E0104", "E0105", "E0106", "E0107", "E0403", "E0601",
     "E0900", "E0902", "L0001", "M0001", "M0002", "M0003", "M0004", "M0005", "M0006", "M0007",
diff --git a/docs/errors/E0060.md b/docs/errors/E0060.md
new file mode 100644
index 00000000..3e02b630
--- /dev/null
+++ b/docs/errors/E0060.md
@@ -0,0 +1,45 @@
+# E0060: An assignment to something immutable
+
+**Error.** A program assigns to, or mutates, a variable that is not
+declared `mut`, or a value that is not a variable at all.
+
+A variable declared with `let` cannot be changed; one declared with
+`let mut` can. E0060 is given when the program changes what it may not:
+
+- an assignment to a variable that is not `mut`, as `count = 1` or
+  `count += 1`; a parameter not declared `mut`, a name bound by a
+  pattern, and a `for` loop's variable are not `mut` either;
+- an assignment to an array element or a record field, as `items[0] = x`
+  or `p.x = 1`, when the variable that holds the array or record is not
+  `mut`;
+- a call of a method declared with `mut self` on a variable that is not
+  `mut`;
+- an element or field assignment, or a `mut self` method call, on a
+  value that is no variable, such as a call's result or a constant.
+
+For a `let` or a parameter, the diagnostic offers to add the `mut`.
+Otherwise its note says how to make the change possible: for a name bound
+by a pattern or a `for` loop's variable, by binding a mutable copy, as
+`let mut a = a`; inside a method, by declaring its receiver `mut self`.
+
+## Example
+
+```nova,error=E0060
+fn main() {
+    let count = 0
+    count = count + 1
+    println("${count}")
+}
+```
+
+## Fix
+
+Declare the variable with `let mut`:
+
+```nova,fixed
+fn main() {
+    let mut count = 0
+    count = count + 1
+    println("${count}")
+}
+```
diff --git a/docs/errors/E0070.md b/docs/errors/E0070.md
new file mode 100644
index 00000000..82d07120
--- /dev/null
+++ b/docs/errors/E0070.md
@@ -0,0 +1,52 @@
+# E0070: A trait impl that leaves out a required item
+
+**Error.** An `impl Trait for Type` block does not define every method
+and associated type that the trait requires.
+
+A trait declares the methods, and the associated types, that each type
+implementing it must provide. A method the trait gives a default body
+may be left out, and the default is used; every other method, and every
+associated type, must be defined in the impl. E0070 is given at the impl
+when some are missing, and its message names each missing method and
+associated type.
+
+## Example
+
+`Shape` requires `area` and `name`, and the impl defines only `area`:
+
+```nova,error=E0070
+trait Shape {
+    fn area(self) -> Int
+    fn name(self) -> String
+}
+
+record Square { side: Int }
+
+impl Shape for Square {
+    fn area(self) -> Int { self.side * self.side }
+}
+
+fn main() {}
+```
+
+## Fix
+
+Define each item the message names in the impl, with the signature the
+trait declares; or, if every type would define a method the same way,
+give it a default body in the trait.
+
+```nova,fixed
+trait Shape {
+    fn area(self) -> Int
+    fn name(self) -> String
+}
+
+record Square { side: Int }
+
+impl Shape for Square {
+    fn area(self) -> Int { self.side * self.side }
+    fn name(self) -> String { "square" }
+}
+
+fn main() {}
+```
diff --git a/docs/errors/E0071.md b/docs/errors/E0071.md
new file mode 100644
index 00000000..e99a7bbe
--- /dev/null
+++ b/docs/errors/E0071.md
@@ -0,0 +1,59 @@
+# E0071: An impl item that its trait does not declare
+
+**Error.** An impl defines a method or associated type that its trait
+does not declare, or an inherent impl binds an associated type.
+
+An `impl Trait for Type` block implements one trait, and may define only
+what that trait declares. E0071 is given for:
+
+- a method in a trait impl that the trait does not declare;
+- an associated type, `type Name = ...`, in a trait impl that the trait
+  does not declare;
+- an associated type in an inherent impl, `impl Type { ... }`, which
+  implements no trait, so no trait declares one for it to bind.
+
+A misspelt name is a common cause: the impl then usually gives
+[E0070](E0070.md) too, for the item it meant to define.
+
+## Example
+
+`perimeter` is not one of `Shape`'s methods:
+
+```nova,error=E0071
+trait Shape {
+    fn area(self) -> Int
+}
+
+record Square { side: Int }
+
+impl Shape for Square {
+    fn area(self) -> Int { self.side * self.side }
+    fn perimeter(self) -> Int { 4 * self.side }
+}
+
+fn main() {}
+```
+
+## Fix
+
+Move a method of the type's own into an inherent impl, `impl Square`,
+or declare it in the trait if every implementing type should have it. A
+misspelt name takes the spelling the trait declares.
+
+```nova,fixed
+trait Shape {
+    fn area(self) -> Int
+}
+
+record Square { side: Int }
+
+impl Shape for Square {
+    fn area(self) -> Int { self.side * self.side }
+}
+
+impl Square {
+    fn perimeter(self) -> Int { 4 * self.side }
+}
+
+fn main() {}
+```
diff --git a/docs/errors/E0072.md b/docs/errors/E0072.md
new file mode 100644
index 00000000..fcc1308f
--- /dev/null
+++ b/docs/errors/E0072.md
@@ -0,0 +1,59 @@
+# E0072: A trait impl that does not match its trait
+
+**Error.** A method in a trait impl has another signature than the trait
+declares, or the type does not implement a trait that this trait
+requires.
+
+Code that calls a trait's method relies on the signature the trait
+declares, whichever type implements it, so each impl's method must have
+exactly that signature. E0072 is given, with what the impl has and what
+the trait declares, when an impl's method differs in:
+
+- its receiver: a `self` where the trait declares none, or none where it
+  declares one; or `mut self` against a plain `self`;
+- the number of its parameters, or the type of one of them;
+- its return type;
+- the number of its generic parameters, or the bounds on one of them.
+
+It is also given for a trait that requires another, as `trait B: A`,
+when a type implements `B` but not `A`.
+
+## Example
+
+`Shape` declares that `area` returns an `Int`, and the impl returns a
+`Float`:
+
+```nova,error=E0072
+trait Shape {
+    fn area(self) -> Int
+}
+
+record Circle { radius: Float }
+
+impl Shape for Circle {
+    fn area(self) -> Float { 3.14159 * self.radius * self.radius }
+}
+
+fn main() {}
+```
+
+## Fix
+
+Make the impl's method match the trait's declaration, or, when the trait
+is the one that is wrong, change the trait and every impl of it. For a
+required trait, implement it for the type as well. Here the trait
+declares a `Float`:
+
+```nova,fixed
+trait Shape {
+    fn area(self) -> Float
+}
+
+record Circle { radius: Float }
+
+impl Shape for Circle {
+    fn area(self) -> Float { 3.14159 * self.radius * self.radius }
+}
+
+fn main() {}
+```
diff --git a/docs/errors/E0073.md b/docs/errors/E0073.md
new file mode 100644
index 00000000..e0403042
--- /dev/null
+++ b/docs/errors/E0073.md
@@ -0,0 +1,43 @@
+# E0073: An impl type parameter that its type does not use
+
+**Error.** An impl declares a type parameter that the type it is for
+does not mention.
+
+An impl's type parameters, as the `T` of `impl<T> Wrapper<T>`, stand for
+parts of the type the impl is for. When a method of the impl is called,
+Nova works each of them out from the type of the value. A parameter that
+the type does not mention could never be worked out, so it is not
+allowed: E0073 is given at each such parameter, and the message names
+the type it is missing from.
+
+## Example
+
+`Counter` is not generic, so nothing could say what `T` is:
+
+```nova,error=E0073
+record Counter { count: Int }
+
+impl<T> Counter {
+    fn next(self) -> Int { self.count + 1 }
+}
+
+fn main() {}
+```
+
+## Fix
+
+Remove the parameter; or, if the type should be generic, declare the
+type with a parameter and name it in the impl, as
+`record Wrapper<T> { value: T }` and `impl<T> Wrapper<T>`. A method that
+needs a type parameter of its own declares it on the method,
+`fn get<T>(...)`.
+
+```nova,fixed
+record Counter { count: Int }
+
+impl Counter {
+    fn next(self) -> Int { self.count + 1 }
+}
+
+fn main() {}
+```
diff --git a/docs/errors/E0074.md b/docs/errors/E0074.md
new file mode 100644
index 00000000..6d56a6a6
--- /dev/null
+++ b/docs/errors/E0074.md
@@ -0,0 +1,50 @@
+# E0074: Overlapping implementations
+
+**Error.** Two impls apply to the same type and provide the same trait,
+or the same method.
+
+When a method is called, exactly one implementation must apply. Nova has
+no rule to prefer one impl over another, so it refuses two that overlap.
+E0074 is given for:
+
+- two impls of one trait for types that overlap: the same type twice,
+  or a generic impl and a more specific one, as `impl<T> Describe for
+  Box<T>` and `impl Describe for Box<Int>`;
+- two inherent impls for overlapping types that both define a method of
+  one name; this includes an impl of the program's for a std type, as
+  `impl String`, that defines a method std's own impl of that type
+  already has, and an impl for arrays that defines `len`, which every
+  array has built in.
+
+The diagnostic is labelled at the later of the two impls, or at the
+program's when the other is std's; for an inherent method, a second
+label shows the other impl.
+
+## Example
+
+```nova,error=E0074
+trait Describe { fn describe(self) -> String }
+
+record User { name: String }
+
+impl Describe for User { fn describe(self) -> String { self.name } }
+impl Describe for User { fn describe(self) -> String { "user ${self.name}" } }
+
+fn main() {}
+```
+
+## Fix
+
+Keep one implementation, and remove the other or merge the two. For an
+inherent method that clashes with std's, give the program's method
+another name.
+
+```nova,fixed
+trait Describe { fn describe(self) -> String }
+
+record User { name: String }
+
+impl Describe for User { fn describe(self) -> String { "user ${self.name}" } }
+
+fn main() {}
+```
diff --git a/docs/errors/E0075.md b/docs/errors/E0075.md
new file mode 100644
index 00000000..c35df8cc
--- /dev/null
+++ b/docs/errors/E0075.md
@@ -0,0 +1,84 @@
+# E0075: An extern function declared with two signatures
+
+**Error.** Two `extern "C"` declarations name the same C function with
+different parameter or return types.
+
+An `extern "C"` block declares functions that a C library provides, by
+their C names. A program may declare one C function in more than one
+module, but each declaration must give it the same signature: the
+compiled program calls the one C function, and a call through a
+mismatched declaration would pass or read the wrong kind of value.
+E0075 is given at the conflicting declaration when the program is
+compiled from `main`, once both declarations are used by code that
+`main` can reach. Extern blocks are for native programs: on WASM one is
+[E0090](E0090.md).
+
+## Example
+
+Two modules both declare C's `sqrt`, one for `Float`s and one for
+`Int`s, and `main` uses both:
+
+```nova,error=E0075,file=main.nova
+import geometry::{hypotenuse}
+import stats::{root}
+
+fn main() {
+    println("${hypotenuse(3.0, 4.0)} ${root(16)}")
+}
+```
+
+```nova,error=E0075,file=geometry.nova
+extern "C" {
+    fn sqrt(x: Float) -> Float
+}
+
+pub fn hypotenuse(a: Float, b: Float) -> Float {
+    sqrt(a * a + b * b)
+}
+```
+
+```nova,error=E0075,file=stats.nova
+extern "C" {
+    fn sqrt(x: Int) -> Int
+}
+
+pub fn root(n: Int) -> Int {
+    sqrt(n)
+}
+```
+
+## Fix
+
+Declare the function with its real C signature everywhere; C's `sqrt`
+takes and returns a `double`, Nova's `Float`. Better still, declare it
+in one module and call it through a function that module exports. Here
+`stats` declares it as `geometry` does, and `root` takes a `Float`:
+
+```nova,fixed,file=main.nova
+import geometry::{hypotenuse}
+import stats::{root}
+
+fn main() {
+    println("${hypotenuse(3.0, 4.0)} ${root(16.0)}")
+}
+```
+
+```nova,fixed,file=geometry.nova
+extern "C" {
+    fn sqrt(x: Float) -> Float
+}
+
+pub fn hypotenuse(a: Float, b: Float) -> Float {
+    sqrt(a * a + b * b)
+}
+```
+
+```nova,fixed,file=stats.nova
+extern "C" {
+    fn sqrt(x: Float) -> Float
+}
+
+pub fn root(n: Float) -> Float {
+    sqrt(n)
+}
+```
diff --git a/docs/errors/E0076.md b/docs/errors/E0076.md
new file mode 100644
index 00000000..a358eaae
--- /dev/null
+++ b/docs/errors/E0076.md
@@ -0,0 +1,30 @@
+# E0076: A generic parameter named `Self`
+
+**Error.** A function, type, trait, impl or extern function declares a
+generic parameter called `Self`.
+
+`Self` already has a meaning: inside a trait it is the type that
+implements the trait, and inside an impl it is the type the impl is for.
+A generic parameter of that name would hide it, so it is not allowed
+anywhere a generic parameter can be declared: on a function, a method, a
+record, a sum type, a trait, an impl, or a function in an `extern`
+block. E0076 is given at each such parameter.
+
+## Example
+
+```nova,error=E0076
+fn twice<Self>(x: Self) -> [Self] { [x, x] }
+
+fn main() {}
+```
+
+## Fix
+
+Give the parameter another name, such as `T`, and use that name
+wherever the parameter is meant:
+
+```nova,fixed
+fn twice<T>(x: T) -> [T] { [x, x] }
+
+fn main() {}
+```
diff --git a/docs/errors/E0077.md b/docs/errors/E0077.md
new file mode 100644
index 00000000..b4bd6143
--- /dev/null
+++ b/docs/errors/E0077.md
@@ -0,0 +1,50 @@
+# E0077: An associated type defined in terms of itself
+
+**Error.** An impl binds an associated type to a type that, directly or
+through the impl's other associated types, names itself.
+
+A trait impl binds each of the trait's associated types to a type, as
+`type Item = Int`. A binding may name another of the same impl's
+associated types, as `type Output = Self::Item`, but following those
+names must end at a type that names none of them. When it comes back to
+where it started, as `type Item = Self::Item`, or `A` bound to
+`Self::B` and `B` to `Self::A`, the type has no meaning, and E0077 is
+given at each binding in the cycle.
+
+## Example
+
+```nova,error=E0077
+trait Container {
+    type Item
+    fn first(self) -> Self::Item
+}
+
+record Bag { items: [Int] }
+
+impl Container for Bag {
+    type Item = Self::Item
+    fn first(self) -> Self::Item { self.items[0] }
+}
+
+fn main() {}
+```
+
+## Fix
+
+Bind the associated type to the type it stands for:
+
+```nova,fixed
+trait Container {
+    type Item
+    fn first(self) -> Self::Item
+}
+
+record Bag { items: [Int] }
+
+impl Container for Bag {
+    type Item = Int
+    fn first(self) -> Self::Item { self.items[0] }
+}
+
+fn main() {}
+```
diff --git a/docs/errors/E0078.md b/docs/errors/E0078.md
new file mode 100644
index 00000000..2089c1e1
--- /dev/null
+++ b/docs/errors/E0078.md
@@ -0,0 +1,101 @@
+# E0078: Associated types too deep or too large to resolve
+
+**Error.** Resolving a type's associated types went past one of the
+compiler's limits.
+
+To use a type such as `Self::A` or `T::Item`, Nova replaces each
+associated type with the type an `impl` binds it to, and then does the
+same inside the result, until no associated type is left. Two limits
+keep that walk finite, and E0078 is the error when a type reaches
+either; the message says which:
+
+- **the chain is more than 64 deep:** one binding leads to another, and
+  that to another, more than 64 times in a row, or the chain does not
+  end;
+- **the result is more than 10,000 type nodes:** each binding is
+  small, but together they spell out a type too big to work with, as
+  when each binding names the next one twice and the type doubles at
+  every step.
+
+A binding that refers back to itself is [E0077](E0077.md), not E0078:
+E0078 is for chains that are long or wide but not cycles. It is given
+where the type is written, or, when the type only becomes concrete in a
+call of a generic function, at the function being instantiated, with
+the function's name in the message.
+
+## Example
+
+Each of `A` to `G` is a tuple of four of the next, so `Self::A` spells
+out 16,384 `Int`s:
+
+```nova,error=E0078
+trait Grow {
+    type A
+    type B
+    type C
+    type D
+    type E
+    type F
+    type G
+    type H
+    fn size(self) -> Int
+}
+
+record Seed {}
+
+impl Grow for Seed {
+    type A = (Self::B, Self::B, Self::B, Self::B)
+    type B = (Self::C, Self::C, Self::C, Self::C)
+    type C = (Self::D, Self::D, Self::D, Self::D)
+    type D = (Self::E, Self::E, Self::E, Self::E)
+    type E = (Self::F, Self::F, Self::F, Self::F)
+    type F = (Self::G, Self::G, Self::G, Self::G)
+    type G = (Self::H, Self::H, Self::H, Self::H)
+    type H = Int
+
+    fn size(self) -> Int {
+        let items: [Self::A] = []
+        items.len()
+    }
+}
+
+fn main() {
+    println("${Seed {}.size()}")
+}
+```
+
+## Fix
+
+Make the type smaller: bind fewer levels, or end the chain sooner with
+a concrete type such as a record. Here `E` is `Int`, and `Self::A` holds
+256 `Int`s:
+
+```nova,fixed
+trait Grow {
+    type A
+    type B
+    type C
+    type D
+    type E
+    fn size(self) -> Int
+}
+
+record Seed {}
+
+impl Grow for Seed {
+    type A = (Self::B, Self::B, Self::B, Self::B)
+    type B = (Self::C, Self::C, Self::C, Self::C)
+    type C = (Self::D, Self::D, Self::D, Self::D)
+    type D = (Self::E, Self::E, Self::E, Self::E)
+    type E = Int
+
+    fn size(self) -> Int {
+        let items: [Self::A] = []
+        items.len()
+    }
+}
+
+fn main() {
+    println("${Seed {}.size()}")
+}
+```
diff --git a/docs/errors/E0079.md b/docs/errors/E0079.md
new file mode 100644
index 00000000..816de248
--- /dev/null
+++ b/docs/errors/E0079.md
@@ -0,0 +1,67 @@
+# E0079: An associated type no impl binds
+
+**Error.** After a generic type or function is given its type
+arguments, one of its associated types still has no binding.
+
+A generic record can name an associated type of its parameter in a
+field's type, as `S::Item` in `record Cell<S: Source> { ... }`. When the
+record is built, `S` becomes the type of the value given for it, and
+`S::Item` becomes the type that type's `impl Source` binds `Item` to. If
+that type does not implement the trait, nothing binds `Item` for it, and
+the field's type cannot be known. A record's bounds are not checked when
+it is built, so this is caught later, when the compiler instantiates the
+function that builds it: the message names the projection, such as
+`Int::Item`, and the label points at that function.
+
+E0079 is also the compiler's last check that no associated type is left
+unresolved after instantiation by any other route. The program does not
+compile; nothing runs.
+
+## Example
+
+`Cell`'s `source` must be a `Source`, but it is given an `Int`:
+
+```nova,error=E0079
+trait Source {
+    type Item
+}
+
+record Cell<S: Source> {
+    source: S,
+    read: fn(S::Item) -> Int,
+}
+
+fn main() {
+    let c = Cell { source: 5, read: |x| 1 }
+    println("built")
+}
+```
+
+## Fix
+
+Give the record a value whose type implements the trait, so that an
+`impl` binds the associated type. Here `Counter` binds `Item` to `Int`:
+
+```nova,fixed
+trait Source {
+    type Item
+}
+
+record Counter {
+    n: Int,
+}
+
+impl Source for Counter {
+    type Item = Int
+}
+
+record Cell<S: Source> {
+    source: S,
+    read: fn(S::Item) -> Int,
+}
+
+fn main() {
+    let c = Cell { source: Counter { n: 5 }, read: |x| x + 1 }
+    println("built")
+}
+```
diff --git a/docs/errors/E0080.md b/docs/errors/E0080.md
new file mode 100644
index 00000000..c6bc1957
--- /dev/null
+++ b/docs/errors/E0080.md
@@ -0,0 +1,54 @@
+# E0080: A break or continue outside a loop
+
+**Error.** A `break` or `continue` is not inside a `for` or `while`
+loop.
+
+`break` leaves the innermost loop and `continue` starts its next
+iteration, so each must be inside a loop's body. E0080 is given for one
+that is not: in a function's body outside any loop, or inside a closure,
+even a closure written inside a loop, because a closure's body is a
+function of its own and the loop around it is not its loop. The message
+says which of the two words it is.
+
+To leave a function early, use `return`. A `break` with a value, such as
+`break 1`, is another error, [E0900](E0900.md): Nova does not support it
+yet.
+
+## Example
+
+```nova,error=E0080
+fn first_negative(numbers: [Int]) -> Int {
+    let mut found = 0
+    if numbers[0] < 0 {
+        found = numbers[0]
+        break
+    }
+    found
+}
+
+fn main() {
+    println("${first_negative([3, -1, 4])}")
+}
+```
+
+## Fix
+
+Put the `break` inside the loop it is meant to leave, or use `return` to
+leave the function:
+
+```nova,fixed
+fn first_negative(numbers: [Int]) -> Int {
+    let mut found = 0
+    for n in numbers {
+        if n < 0 {
+            found = n
+            break
+        }
+    }
+    found
+}
+
+fn main() {
+    println("${first_negative([3, -1, 4])}")
+}
+```
diff --git a/docs/errors/E0081.md b/docs/errors/E0081.md
new file mode 100644
index 00000000..431c5b9b
--- /dev/null
+++ b/docs/errors/E0081.md
@@ -0,0 +1,35 @@
+# E0081: A constant defined in terms of itself
+
+**Error.** A constant's value uses the constant itself, directly or
+through other constants.
+
+A constant's value is computed from its initializer, so the initializer
+cannot need the value it is computing. E0081 is given when a constant
+refers to itself, as `const A: Int = A + 1`, or reaches itself through
+other constants, as `const A: Int = B` with `const B: Int = A`. Each
+constant in such a cycle gets its own E0081, labelled at its name.
+
+## Example
+
+```nova,error=E0081
+const WIDTH: Int = HEIGHT * 2
+const HEIGHT: Int = WIDTH / 2
+
+fn main() {
+    println("${WIDTH}")
+}
+```
+
+## Fix
+
+Give one constant of the cycle a value that does not depend on the
+others:
+
+```nova,fixed
+const WIDTH: Int = HEIGHT * 2
+const HEIGHT: Int = 40
+
+fn main() {
+    println("${WIDTH}")
+}
+```
diff --git a/docs/errors/E0082.md b/docs/errors/E0082.md
new file mode 100644
index 00000000..a83744e5
--- /dev/null
+++ b/docs/errors/E0082.md
@@ -0,0 +1,49 @@
+# E0082: An unknown attribute
+
+**Error.** An item carries an attribute that Nova does not know.
+
+Nova knows two attributes: `@test`, which marks a test function, and
+`@deprecated("note")`, which marks an item that should no longer be
+used. Any other name after `@` is E0082, on any item that can carry
+attributes: a function, a record, a sum type, a trait and its methods,
+an `impl` block and its methods and constants, a constant, an `import`,
+a module declaration and an `extern` block. The message lists the known
+attributes.
+
+An unknown attribute is refused rather than ignored because a misspelt
+one would otherwise do nothing: a function marked `@tset` would look
+like a test and never run as one. On a function, when the name is close
+to a known one, the diagnostic suggests it, as "change `tset` to
+`test`".
+
+`nova check`, `nova build` and `nova run` leave `@test` functions out of
+the program without reading them, so an unknown attribute beside a
+`@test` is given only by `nova test`.
+
+## Example
+
+```nova,error=E0082
+@deprecatd("use `area_of`")
+pub fn area(w: Int, h: Int) -> Int { w * h }
+
+pub fn area_of(w: Int, h: Int) -> Int { w * h }
+
+fn main() {
+    println("${area_of(2, 3)}")
+}
+```
+
+## Fix
+
+Spell the attribute as Nova knows it, or remove it:
+
+```nova,fixed
+@deprecated("use `area_of`")
+pub fn area(w: Int, h: Int) -> Int { w * h }
+
+pub fn area_of(w: Int, h: Int) -> Int { w * h }
+
+fn main() {
+    println("${area_of(2, 3)}")
+}
+```
diff --git a/docs/errors/E0083.md b/docs/errors/E0083.md
new file mode 100644
index 00000000..bc1a6a4b
--- /dev/null
+++ b/docs/errors/E0083.md
@@ -0,0 +1,39 @@
+# E0083: A test attribute on something other than a function
+
+**Error.** `@test` is on an item that is not a function.
+
+Only a function can run as a test, so `@test` goes on a top-level
+function alone. E0083 is given for `@test` on any other item: a record,
+a sum type, a trait or one of its methods, an `impl` block or one of its
+methods or constants, a constant, an `import`, a module declaration or
+an `extern` block. The message names the kind of item.
+
+The error is given by `nova check`, `nova build` and `nova run` as well
+as `nova test`: only `@test` functions are left out of a program that is
+not being tested, so a `@test` anywhere else is always read.
+
+## Example
+
+```nova,error=E0083
+@test
+record Point { x: Int, y: Int }
+
+fn main() {}
+```
+
+## Fix
+
+Put `@test` on a function that takes nothing and returns nothing, and
+write the test in its body:
+
+```nova,fixed
+record Point { x: Int, y: Int }
+
+@test
+fn a_point_keeps_its_coordinates() {
+    let p = Point { x: 1, y: 2 }
+    assert_eq(p.x + p.y, 3)
+}
+
+fn main() {}
+```
diff --git a/docs/errors/E0084.md b/docs/errors/E0084.md
new file mode 100644
index 00000000..f922d861
--- /dev/null
+++ b/docs/errors/E0084.md
@@ -0,0 +1,46 @@
+# E0084: A test function with the wrong signature
+
+**Error.** A `@test` function is `async`, takes parameters, has generic
+parameters, or returns something other than `()`.
+
+`nova test` calls each `@test` function with no arguments and throws its
+result away, so a test function must take nothing and return nothing.
+E0084 is given for a `@test` function that has any of:
+
+- an `async` body: an `async fn` returns a future, which the test runner
+  would never await, so its body would never run;
+- parameters, which no caller could supply;
+- generic parameters, which nothing could choose;
+- a return type other than `()`, which nothing would read.
+
+The message lists every one the function has, and a label points at
+each. Only `nova test` checks a test function's signature: `nova check`,
+`nova build` and `nova run` leave `@test` functions out of the program
+without reading them.
+
+## Example
+
+```nova,error=E0084,test,file=src/main.nova
+@test
+fn adds_one(n: Int) {
+    assert_eq(n + 1, 2)
+}
+
+fn main() {}
+```
+
+## Fix
+
+Make the test take nothing, and set up what it needs in its body. For an
+`async` function, write a synchronous test that drives the future with
+`block_on`.
+
+```nova,fixed,test,file=src/main.nova
+@test
+fn adds_one() {
+    let n = 1
+    assert_eq(n + 1, 2)
+}
+
+fn main() {}
+```
diff --git a/docs/errors/E0085.md b/docs/errors/E0085.md
new file mode 100644
index 00000000..81689c46
--- /dev/null
+++ b/docs/errors/E0085.md
@@ -0,0 +1,41 @@
+# E0085: An unknown test argument
+
+**Error.** A `@test(...)` attribute has an argument Nova does not know.
+
+`@test` takes one optional argument, `should_panic`, as
+`@test(should_panic)`: the test passes only if its body panics. Any
+other argument is E0085, a name or a string alike, and the message lists
+the accepted ones. When a name is close to `should_panic`, the
+diagnostic suggests it, as "change `shuold_panic` to `should_panic`".
+
+Only `nova test` reads a test function's attribute: `nova check`, `nova
+build` and `nova run` leave `@test` functions out of the program without
+reading them, so they do not give E0085.
+
+## Example
+
+```nova,error=E0085,test,file=src/main.nova
+fn third(xs: [Int]) -> Int { xs[2] }
+
+@test(panics)
+fn a_short_array_has_no_third() {
+    let _ = third([1, 2])
+}
+
+fn main() {}
+```
+
+## Fix
+
+Use the argument `@test` accepts, `should_panic`:
+
+```nova,fixed,test,file=src/main.nova
+fn third(xs: [Int]) -> Int { xs[2] }
+
+@test(should_panic)
+fn a_short_array_has_no_third() {
+    let _ = third([1, 2])
+}
+
+fn main() {}
+```
diff --git a/docs/errors/E0086.md b/docs/errors/E0086.md
new file mode 100644
index 00000000..2017dc51
--- /dev/null
+++ b/docs/errors/E0086.md
@@ -0,0 +1,35 @@
+# E0086: An await outside an async function
+
+**Error.** `.await` is used outside the body of an `async fn`.
+
+`.await` waits for a future to finish and gives its value, and Nova
+allows it only in the body of an `async fn`. E0086 is given for
+`.await` anywhere else: in a function that is not `async`, such as
+`main`, or in a closure, even one written inside an `async fn`, since
+Nova has no async closures and a closure's body is a function of its
+own. Its note says how to fix it.
+
+## Example
+
+```nova,error=E0086
+async fn answer() -> Int { 42 }
+
+fn main() {
+    let n = answer().await
+    println("${n}")
+}
+```
+
+## Fix
+
+Make the enclosing function `async`, or, where it cannot be, as in
+`main`, drive the future to completion with `block_on`:
+
+```nova,fixed
+async fn answer() -> Int { 42 }
+
+fn main() {
+    let n = block_on(answer())
+    println("${n}")
+}
+```
diff --git a/docs/errors/E0087.md b/docs/errors/E0087.md
new file mode 100644
index 00000000..5a83c033
--- /dev/null
+++ b/docs/errors/E0087.md
@@ -0,0 +1,43 @@
+# E0087: An await on a value that is not a future
+
+**Error.** `.await` is applied to a value that is not a future.
+
+`.await` waits for a future, the value an `async fn` returns when it is
+called, and gives the value the future produces. Any other value is
+already there and has nothing to wait for, so `.await` on it is E0087;
+the message names its type. It usually means `.await` was added to a
+call of a function that is not `async`, or to a value that has been
+awaited already.
+
+## Example
+
+`double` is not `async`, so `double(n)` is an `Int`, not a future:
+
+```nova,error=E0087
+fn double(n: Int) -> Int { n * 2 }
+
+async fn compute() -> Int {
+    double(21).await
+}
+
+fn main() {
+    println("${block_on(compute())}")
+}
+```
+
+## Fix
+
+Remove the `.await`, or make the function it calls `async` if it should
+be one:
+
+```nova,fixed
+fn double(n: Int) -> Int { n * 2 }
+
+async fn compute() -> Int {
+    double(21)
+}
+
+fn main() {
+    println("${block_on(compute())}")
+}
+```
diff --git a/docs/errors/E0088.md b/docs/errors/E0088.md
new file mode 100644
index 00000000..fda1023d
--- /dev/null
+++ b/docs/errors/E0088.md
@@ -0,0 +1,14 @@
+# E0088: An async function the compiler could not lower
+
+**Retired.** Given during Phase 2.3a, before the release v0.2.0-alpha.1,
+to an `async fn` the compiler could not yet lower; since Phase 2.3a every
+such function compiles, and no tagged release of `nova` gives E0088.
+
+While Phase 2.3a built `async fn`, the compiler at first refused, with
+E0088, the `async fn` bodies it could not yet turn into code: one called
+without any `.await` in it, and one whose body contains an `.await`. Two
+steps of that phase replaced each refusal with the transform that turns
+an `async fn` into a state machine, and the code went with them.
+
+The code is not given to any other diagnostic. Its page is kept, as
+every retired code's is, so that the number stays used.
diff --git a/docs/errors/E0089.md b/docs/errors/E0089.md
new file mode 100644
index 00000000..c2fddafc
--- /dev/null
+++ b/docs/errors/E0089.md
@@ -0,0 +1,33 @@
+# E0089: A type named after a built-in type
+
+**Error.** A record or a sum type takes the name of one of Nova's
+built-in types.
+
+`Int`, `Float`, `Bool`, `Char`, `String`, `Future` and `Bytes` always
+mean the built-in types where a type is written, so a type declared
+under one of these names could never be named in a type annotation.
+E0089 is given for a `record` or a `type` declared under such a name,
+and the declaration is dropped: two declarations under one of these
+names each get their own E0089, not [E0002](E0002.md).
+
+## Example
+
+```nova,error=E0089
+record String {
+    text: [Char],
+}
+
+fn main() {}
+```
+
+## Fix
+
+Give the type a name of its own:
+
+```nova,fixed
+record Text {
+    chars: [Char],
+}
+
+fn main() {}
+```
diff --git a/docs/errors/README.md b/docs/errors/README.md
index af40362f..5bbd9285 100644
--- a/docs/errors/README.md
+++ b/docs/errors/README.md
@@ -35,3 +35,24 @@ how codes may change between releases.
 | [E0020](E0020.md) | A match that does not cover every value |
 | [E0021](E0021.md) | An unreachable pattern |
 | [E0022](E0022.md) | A `let` or `for` pattern that might not match |
+| [E0060](E0060.md) | An assignment to something immutable |
+| [E0070](E0070.md) | A trait impl that leaves out a required item |
+| [E0071](E0071.md) | An impl item that its trait does not declare |
+| [E0072](E0072.md) | A trait impl that does not match its trait |
+| [E0073](E0073.md) | An impl type parameter that its type does not use |
+| [E0074](E0074.md) | Overlapping implementations |
+| [E0075](E0075.md) | An extern function declared with two signatures |
+| [E0076](E0076.md) | A generic parameter named `Self` |
+| [E0077](E0077.md) | An associated type defined in terms of itself |
+| [E0078](E0078.md) | Associated types too deep or too large to resolve |
+| [E0079](E0079.md) | An associated type no impl binds |
+| [E0080](E0080.md) | A break or continue outside a loop |
+| [E0081](E0081.md) | A constant defined in terms of itself |
+| [E0082](E0082.md) | An unknown attribute |
+| [E0083](E0083.md) | A test attribute on something other than a function |
+| [E0084](E0084.md) | A test function with the wrong signature |
+| [E0085](E0085.md) | An unknown test argument |
+| [E0086](E0086.md) | An await outside an async function |
+| [E0087](E0087.md) | An await on a value that is not a future |
+| [E0088](E0088.md) | An async function the compiler could not lower |
+| [E0089](E0089.md) | A type named after a built-in type |
````

- [ ] **Step 3: The green.** Each a command of its own:

  ```sh
  cleantmp; dfchk "Task 6 Step 3, before security and errors"
  S --test security --test errors > "$P/exec67b/t6-tests.txt" 2>&1; echo "exit $?"; grep '^test result' "$P/exec67b/t6-tests.txt"
  ```

  Expected: `exit 0`, then `test result: ok. 2 passed; ...` (`errors`:
  the shape of the 34 pages and every example on them, 1.70 s at
  the split's `6b5d9bf9`) and `test result: ok. 22 passed; ...` (`security`),
  in that order. Any other output: stop, record it in the ledger, and ask
  the main session before going on; a page whose example fails is the
  page's, and goes to the main session with the test's lines. The replay
  printed each line as here (2026-12-20), Step 2's too: `errors` in 1.83 s,
  `security` in 1.20 s. Then `cleantmp`.
- [ ] **Step 4: The checks** (Conventions), with this step's labels and
  prefix `6`. Expected: as the Conventions give them, the file rule
  `diffrule: fa4acd56..the working tree: 49 files: code 6, index 1, pages
  34, tests 7, text 1` and `diffrule: ok 49 files`, as at the split's
  `ad2ee3d0` (48 files and `tests 6` at `6b5d9bf9`, before the re-cut, as
  the replay printed).
  The replay printed so (2026-12-20), each command timed by its own runner
  as the Conventions write it (decision 26): `cargo check` 1 s, `cargo fmt`
  1 s, the two Clippy commands 1 and 0 s, `cargo doc` 1 s, each `exit 0` and
  `0`; the file rule's two lines; the lock; `0`.
- [ ] **Step 5: Commit.** The message:

```sh
cat > "$P/exec67b/msg-67b-t6.txt" <<'EOF'
docs: the error index, E0060 to E0089

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  Then `git add -A`; `git status --short` lists 2 `M` and 21 `A`; `git
  commit -F "$P/exec67b/msg-67b-t6.txt"`; `git diff --stat ad2ee3d0 HEAD --
  . ':(exclude)docs/superpowers'` prints nothing. The replay's commit
  `86a5329d` (` 23 files changed, 1050 insertions(+), 2 deletions(-)`), its
  diff against `6b5d9bf9`, the split's commit then, empty (2026-12-20).

### Task 7: The error index, E0090 to E0107

**Files:** one block, `t7-docs`: 18 pages, 908 lines, each `docs/errors/<CODE>.md`: `E0090` 38, `E0091` 22, `E0092` 50, `E0093` 49, `E0094` 45, `E0095` 46, `E0096` 60, `E0097` 48, `E0098` 52, `E0099` 73, `E0100` 51, `E0101` 45, `E0102` 37, `E0103` 55, `E0104` 67, `E0105` 59, `E0106` 55, `E0107` 56; their rows in `docs/errors/README.md` (+18); `crates/nova-cli/tests/security.rs` (+3 -5: 18 codes off `NOT_YET`, 24 left on it); `crates/nova-cli/tests/errors.rs` (+6 -2: `NO_EXAMPLE` gains E0091, with its reason, "no program gives it: WASM's std has every runtime function a program can reach (crates/nova-mir/tests/lower_tests.rs:1976-1994)"; `LINKED_TO_COME` shortened to E0900 and M0003, E0090 and E0092 now having pages). E0091's page has no example (decision 11).

- [ ] **Step 1: The red** (decision 24): the block's `security.rs` alone, its
  codes off `NOT_YET` before their pages, a throwaway restored from its
  copy. Each a command of its own:

  ```sh
  block t7-docs
  bash "$P/exec67b/invred.sh" t7-docs
  ```

  Expected: nothing from `block`; then, as the split's at the block's parent
  (`$P/split67b/runs/t7-docs/red.log`, the panic at
  `crates/nova-cli/tests/security.rs:1318:5`):

  ```
  invred: t7-docs: crates/nova-cli/tests/security.rs +3 -5
  <the disk check's line>
  invred: t7-docs: exit 101; test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 21 filtered out; finished in ...
  invred: rule 1 names 18: E0090 E0091 E0092 E0093 E0094 E0095 E0096 E0097 E0098 E0099 E0100 E0101 E0102 E0103 E0104 E0105 E0106 E0107
  invred: exactly the codes asked
  invred: other lines in the message: 0
  invred: crates/nova-cli/tests/security.rs restored, the same bytes
  invred: status after restore: []
  ```

  each a line "<CODE> is emitted at <file>:<line> but
  docs/errors/<CODE>.md is missing" in the log; the disk reading at
  least 6,451 MiB. Any other output: stop, record it in the ledger, and ask
  the main session before going on. The replay printed each line as here
  (2026-12-20): 10,348 MiB; `finished in 0.82s`; the panic at
  `security.rs:1318:5`.
- [ ] **Step 2: The block.** `patch_block t7-docs` (the block below), then
  `git status --short`. Expected: nothing from `patch_block`; 3 ` M`
  lines (`crates/nova-cli/tests/errors.rs`, `crates/nova-cli/tests/security.rs` and
  `docs/errors/README.md`) and 18 `??` lines, the pages.

<!-- patch t7-docs -->
````diff
diff --git a/crates/nova-cli/tests/errors.rs b/crates/nova-cli/tests/errors.rs
index 9bc5dd09..c6abce66 100644
--- a/crates/nova-cli/tests/errors.rs
+++ b/crates/nova-cli/tests/errors.rs
@@ -23,13 +23,17 @@ const ERRORS: &str = "docs/errors";
 /// The codes whose pages have no example, each with its reason (6.7b spec
 /// §3.5.4, decision E0091). Only a page that is not retired and holds no
 /// example block may be here.
-const NO_EXAMPLE: &[(&str, &str)] = &[];
+const NO_EXAMPLE: &[(&str, &str)] = &[(
+    "E0091",
+    "no program gives it: WASM's std has every runtime function a program can reach \
+     (crates/nova-mir/tests/lower_tests.rs:1976-1994)",
+)];
 
 /// The pages that a page links to before they are written, sorted (6.7b
 /// spec §3.5.3, §7): a relative link to one of these is allowed while it
 /// has no page, and one with a page is a problem. The pages' commits
 /// shorten the list; the last removes it.
-const LINKED_TO_COME: &[&str] = &["E0090", "E0092", "E0900", "M0003"];
+const LINKED_TO_COME: &[&str] = &["E0900", "M0003"];
 
 /// The words that say how an example is compiled (6.7b spec §3.5.4).
 const ROUTES: &[&str] = &["test", "run", "package", "index", "target=wasm"];
diff --git a/crates/nova-cli/tests/security.rs b/crates/nova-cli/tests/security.rs
index 2cbf61b1..04cd73ca 100644
--- a/crates/nova-cli/tests/security.rs
+++ b/crates/nova-cli/tests/security.rs
@@ -1143,11 +1143,9 @@ const ERRORS: &str = "docs/errors";
 /// §3.5.2, §7): a code here has no page yet, and is emitted. The pages'
 /// commits shorten the list; the last removes it.
 const NOT_YET: &[&str] = &[
-    "E0090", "E0091", "E0092", "E0093", "E0094", "E0095", "E0096", "E0097", "E0098", "E0099",
-    "E0100", "E0101", "E0102", "E0103", "E0104", "E0105", "E0106", "E0107", "E0403", "E0601",
-    "E0900", "E0902", "L0001", "M0001", "M0002", "M0003", "M0004", "M0005", "M0006", "M0007",
-    "M0008", "M0009", "M0010", "M0011", "M0012", "M0013", "M0014", "M0015", "M0016", "M0017",
-    "P0001", "P0002",
+    "E0403", "E0601", "E0900", "E0902", "L0001", "M0001", "M0002", "M0003", "M0004", "M0005",
+    "M0006", "M0007", "M0008", "M0009", "M0010", "M0011", "M0012", "M0013", "M0014", "M0015",
+    "M0016", "M0017", "P0001", "P0002",
 ];
 
 /// Whether `text` has an error code's form: `E`, `M`, `P`, `L` or `W`,
diff --git a/docs/errors/E0090.md b/docs/errors/E0090.md
new file mode 100644
index 00000000..bd327367
--- /dev/null
+++ b/docs/errors/E0090.md
@@ -0,0 +1,38 @@
+# E0090: An extern block on target wasm
+
+**Error.** A program built for WebAssembly declares an `extern` block.
+
+An `extern "C"` block declares functions that a C library provides. A
+native build links the C library and finds them there; a WebAssembly
+build links no C library, so on target wasm an `extern` block can name
+nothing, and each one outside std is E0090, whether or not its functions
+are called. It is given
+by every command that compiles for WebAssembly: `nova build --target
+wasm`, `nova check --target wasm`, and `nova dev`, which builds for
+WebAssembly. The same program builds natively.
+
+## Example
+
+```nova,error=E0090,target=wasm
+extern "C" {
+    fn abs(x: Int) -> Int
+}
+
+fn main() {
+    println("${abs(-3)}")
+}
+```
+
+## Fix
+
+Write the function in Nova, or use std's, and remove the `extern` block:
+
+```nova,fixed,target=wasm
+fn abs(x: Int) -> Int {
+    if x < 0 { -x } else { x }
+}
+
+fn main() {
+    println("${abs(-3)}")
+}
+```
diff --git a/docs/errors/E0091.md b/docs/errors/E0091.md
new file mode 100644
index 00000000..953038e6
--- /dev/null
+++ b/docs/errors/E0091.md
@@ -0,0 +1,22 @@
+# E0091: A runtime function target wasm lacks
+
+**Error.** A program built for WebAssembly needs a function of `nova`'s
+runtime that the WebAssembly build does not have.
+
+A compiled program calls into `nova`'s runtime for work such as turning
+a number into text. A native build links the whole runtime; a
+WebAssembly build takes each runtime function from std, from the
+WebAssembly backend itself, or from the host that loads the program.
+When the program needs a runtime function that none of them has, `nova`
+gives E0091 once for each such function, naming it, labelled at the
+`main` that starts the program.
+
+Every runtime function a program can reach through std on target wasm is
+there, so no program should give E0091 today. Seeing it means a bug in
+`nova`, or a change to std that left a function out.
+
+## Fix
+
+The program itself is not wrong. Report the error, with the program that
+gives it and the `nova --version` that compiled it, on the repository's
+issues page, <https://github.com/Sakeerin/nova/issues>.
diff --git a/docs/errors/E0092.md b/docs/errors/E0092.md
new file mode 100644
index 00000000..66bbb02b
--- /dev/null
+++ b/docs/errors/E0092.md
@@ -0,0 +1,50 @@
+# E0092: A std module the target does not have
+
+**Error.** The program uses a std module that the target it is built for
+does not compile.
+
+Some of std's modules exist on one target only. `std/dom`, which drives
+a web page, is compiled for WebAssembly only. A WebAssembly build leaves
+out `std/ui/ssr`, which renders a view to HTML on a server, and the six
+modules that need an operating system: `std/io`, `std/fs`, `std/net`,
+`std/http`, `std/crypto` and `std/process`. E0092 is given for:
+
+- an `import` of a std module the target lacks, as `import dom` in a
+  native build or `import ui::ssr` in a WebAssembly build;
+- a use, on target wasm, of a name that one of the left-out modules
+  defines, as `args()` or `File`.
+
+The message names the module and the target. A program for the browser
+is built with `--target wasm`: `nova build --target wasm`, `nova check
+--target wasm`, `nova bundle` or `nova dev`; every other command builds
+natively.
+
+## Example
+
+A page that uses `std/dom`, checked natively:
+
+```nova,error=E0092
+import dom
+
+fn main() {
+    let title = create_element("h1")
+    title.set_text("Hello")
+    body().append_child(title)
+}
+```
+
+## Fix
+
+Build the program for the target that has the module, here with `nova
+check --target wasm` or `nova build --target wasm`; or, in a program
+that must build natively, do without the module:
+
+```nova,fixed,target=wasm
+import dom
+
+fn main() {
+    let title = create_element("h1")
+    title.set_text("Hello")
+    body().append_child(title)
+}
+```
diff --git a/docs/errors/E0093.md b/docs/errors/E0093.md
new file mode 100644
index 00000000..a67bf067
--- /dev/null
+++ b/docs/errors/E0093.md
@@ -0,0 +1,49 @@
+# E0093: A module named after a std module
+
+**Error.** An `import` names a module of the program that has the name
+of one of std's modules.
+
+`dom`, `ui` and `regex` are the names of std modules that a program
+imports, as `import dom` or `import ui::html::{div}`, so `import ui`
+must always mean std's. No module of the program may take one of these
+names: when an `import` finds one, a file `ui.nova` beside a loose
+program or `src/ui.nova` in a package, it is E0093, and the message
+names the file to rename. A package may not take one of these names
+either; its `nova.toml` is refused with [M0003](M0003.md).
+
+## Example
+
+`main.nova` imports its sibling `ui.nova`:
+
+```nova,error=E0093,file=main.nova
+import ui
+
+fn main() {
+    greet()
+}
+```
+
+```nova,error=E0093,file=ui.nova
+pub fn greet() {
+    println("hello")
+}
+```
+
+## Fix
+
+Rename the module, and the `import` that names it. Here `ui.nova`
+becomes `greeting.nova`:
+
+```nova,fixed,file=main.nova
+import greeting
+
+fn main() {
+    greet()
+}
+```
+
+```nova,fixed,file=greeting.nova
+pub fn greet() {
+    println("hello")
+}
+```
diff --git a/docs/errors/E0094.md b/docs/errors/E0094.md
new file mode 100644
index 00000000..932b40a9
--- /dev/null
+++ b/docs/errors/E0094.md
@@ -0,0 +1,45 @@
+# E0094: A view without exactly one root
+
+**Error.** A `view { ... }` holds no element, or more than one, at its
+top level.
+
+A `view` block is one value, a `View`, so it holds exactly one root: one
+element, one `text(...)`, or one expression of type `View`, which may
+hold any number of children of its own. E0094 is given for an empty
+`view { }` and for a `view` with two or more roots side by side; the
+message says how many it found. The roots are still checked, so their
+own errors are given too.
+
+## Example
+
+```nova,error=E0094
+import ui::html::{h1, p}
+
+component Card() {
+    view {
+        h1 { text("Title") }
+        p { text("Body") }
+    }
+}
+
+fn main() {}
+```
+
+## Fix
+
+Wrap the roots in one element:
+
+```nova,fixed
+import ui::html::{div, h1, p}
+
+component Card() {
+    view {
+        div {
+            h1 { text("Title") }
+            p { text("Body") }
+        }
+    }
+}
+
+fn main() {}
+```
diff --git a/docs/errors/E0095.md b/docs/errors/E0095.md
new file mode 100644
index 00000000..e5c9901a
--- /dev/null
+++ b/docs/errors/E0095.md
@@ -0,0 +1,46 @@
+# E0095: Children given to an element that takes none
+
+**Error.** An element that takes no children is given a block of them.
+
+In a `view`, an element is a call of its builder, a function in
+`std/ui/html` or the program's own. A builder that takes
+`([Attr], [View])` takes children, written in a block after the element:
+`div { ... }`. One that takes only `([Attr])` stands for an element with
+no content, as `input`, `img`, `br` and `hr` do, and E0095 is given when
+such an element is followed by a block, even an empty one.
+
+## Example
+
+```nova,error=E0095
+import ui::html::{input}
+
+component Search() {
+    view {
+        input(placeholder: "Search") {
+            text("Go")
+        }
+    }
+}
+
+fn main() {}
+```
+
+## Fix
+
+Remove the block, and put what it held beside the element, inside an
+element that takes children:
+
+```nova,fixed
+import ui::html::{div, input}
+
+component Search() {
+    view {
+        div {
+            input(placeholder: "Search")
+            text("Go")
+        }
+    }
+}
+
+fn main() {}
+```
diff --git a/docs/errors/E0096.md b/docs/errors/E0096.md
new file mode 100644
index 00000000..ce045f64
--- /dev/null
+++ b/docs/errors/E0096.md
@@ -0,0 +1,60 @@
+# E0096: An element that is not an element builder
+
+**Error.** A name written as an element in a `view` is not a function
+that builds one.
+
+In a `view`, an element such as `div(class: "x") { ... }` is a call of
+the function it names, its builder, which must be a function that takes
+`([Attr], [View])`, or `([Attr])` for an element without children, and
+returns `View`, with no generic parameters. E0096 is given when the name
+is:
+
+- a local variable or a parameter;
+- something other than a function, such as a variant like `Some`;
+- a function of another signature, such as one that takes a `String`.
+
+A name that is not in scope at all is [E0001](E0001.md) instead.
+
+## Example
+
+`heading` returns a `View`, but takes a `String`, so it is not an
+element builder:
+
+```nova,error=E0096
+import ui
+import ui::html::{h1, text}
+
+fn heading(words: String) -> View {
+    h1([], [text(words)])
+}
+
+component Page() {
+    view {
+        heading(words: "Welcome")
+    }
+}
+
+fn main() {}
+```
+
+## Fix
+
+Call a function that returns a `View` as an expression, with its own
+arguments, or give it a builder's signature. Here it is called:
+
+```nova,fixed
+import ui
+import ui::html::{h1, text}
+
+fn heading(words: String) -> View {
+    h1([], [text(words)])
+}
+
+component Page() {
+    view {
+        heading("Welcome")
+    }
+}
+
+fn main() {}
+```
diff --git a/docs/errors/E0097.md b/docs/errors/E0097.md
new file mode 100644
index 00000000..1be82016
--- /dev/null
+++ b/docs/errors/E0097.md
@@ -0,0 +1,48 @@
+# E0097: A view attribute or handler of the wrong type
+
+**Error.** A named attribute of an element in a `view` is given a value
+of a type it does not take.
+
+In a `view`, `div(class: "box", on_click: save)` gives the element named
+attributes. An attribute's value is a `String`: a string literal is
+fixed, and any other expression is read again each time the view
+updates, so it must have type `String`. A name that starts with `on_`
+is an event handler instead, which must be a function, `fn()` or
+`fn(String)`, that returns nothing. E0097 is given for:
+
+- an attribute whose value is not a `String`, as `class: 5`;
+- a handler that is not a `fn()` or a `fn(String)` returning `()`, as
+  `on_click: 5` or `on_click: |n: Int| ...`;
+- the name `on_` alone, which names no event.
+
+The message names the attribute and the type it found.
+
+## Example
+
+```nova,error=E0097
+import ui::html::{span}
+
+component Badge(count: Int) {
+    view {
+        span(title: count) { text("new") }
+    }
+}
+
+fn main() {}
+```
+
+## Fix
+
+Give the attribute a `String`, here by interpolating the number:
+
+```nova,fixed
+import ui::html::{span}
+
+component Badge(count: Int) {
+    view {
+        span(title: "${count}") { text("new") }
+    }
+}
+
+fn main() {}
+```
diff --git a/docs/errors/E0098.md b/docs/errors/E0098.md
new file mode 100644
index 00000000..94c19352
--- /dev/null
+++ b/docs/errors/E0098.md
@@ -0,0 +1,52 @@
+# E0098: A question mark on a value that is not an Option or a Result
+
+**Error.** `?` is applied to a value that is neither std's `Option` nor
+std's `Result`.
+
+`e?` takes the value out of an `Option` or a `Result`: `Some(v)` and
+`Ok(v)` give `v`, and `None` and `Err(x)` return from the function at
+once. On any other type there is nothing to take out and no early
+return to make, so `?` is E0098. Its note says why:
+
+- the value's type, when it is some other type, such as `Int`;
+- that its type is not known at that point, when it has not been
+  inferred yet: annotate it;
+- that the type is the program's own, when the program declares a type
+  of its own named `Option` or `Result`: `?` works with std's alone.
+
+## Example
+
+`half` returns an `Int`, not an `Option`:
+
+```nova,error=E0098
+fn half(n: Int) -> Int { n / 2 }
+
+fn quarter(n: Int) -> Option<Int> {
+    let h = half(n)?
+    Some(h / 2)
+}
+
+fn main() {
+    println("${quarter(8).unwrap_or(0)}")
+}
+```
+
+## Fix
+
+Use `?` only on an `Option` or a `Result`. Here `half` returns an
+`Option`, and `?` returns `None` from `quarter` when `half` does:
+
+```nova,fixed
+fn half(n: Int) -> Option<Int> {
+    if n % 2 == 0 { Some(n / 2) } else { None }
+}
+
+fn quarter(n: Int) -> Option<Int> {
+    let h = half(n)?
+    Some(h / 2)
+}
+
+fn main() {
+    println("${quarter(8).unwrap_or(0)}")
+}
+```
diff --git a/docs/errors/E0099.md b/docs/errors/E0099.md
new file mode 100644
index 00000000..7369379e
--- /dev/null
+++ b/docs/errors/E0099.md
@@ -0,0 +1,73 @@
+# E0099: A question mark where it cannot return
+
+**Error.** `?` is used where it cannot return early: in a function that
+does not return the same kind of value, or in a constant.
+
+When `e?` meets `None` or `Err(x)`, it returns `None` or `Err(x)` from
+the enclosing function at once, so that function must return the same
+sum: an `Option` for a `?` on an `Option`, a `Result` for a `?` on a
+`Result`. `?` converts nothing. E0099 is given, with a note saying why,
+for a `?`:
+
+- in a function that returns another type, such as `Int`, or the other
+  of the two sums; for a `?` on an `Option` in a function that returns a
+  `Result`, the note suggests `.ok_or(err)?`;
+- in `main` or a `@test` function, which return `()`;
+- in a function that returns the program's own type named `Option` or
+  `Result`, which is not std's;
+- in a constant's initializer, which is not a function and has nothing
+  to return from.
+
+A closure is a function of its own: a `?` in it returns from the
+closure. When both sides are a `Result` but their error types differ,
+the error is [E0010](E0010.md), and `.map_err(...)` converts the error
+first.
+
+## Example
+
+`first_even` returns an `Int`, so a `?` in it has nothing to return
+when the `Option` is `None`:
+
+```nova,error=E0099
+fn find_even(xs: [Int]) -> Option<Int> {
+    for x in xs {
+        if x % 2 == 0 {
+            return Some(x)
+        }
+    }
+    None
+}
+
+fn first_even(xs: [Int]) -> Int {
+    let x = find_even(xs)?
+    x
+}
+
+fn main() {
+    println("${first_even([1, 4, 5])}")
+}
+```
+
+## Fix
+
+Return an `Option` from the function, so that `?` can return `None`; or
+handle the `None` where it is, without `?`:
+
+```nova,fixed
+fn find_even(xs: [Int]) -> Option<Int> {
+    for x in xs {
+        if x % 2 == 0 {
+            return Some(x)
+        }
+    }
+    None
+}
+
+fn first_even(xs: [Int]) -> Int {
+    find_even(xs).unwrap_or(0)
+}
+
+fn main() {
+    println("${first_even([1, 4, 5])}")
+}
+```
diff --git a/docs/errors/E0100.md b/docs/errors/E0100.md
new file mode 100644
index 00000000..2a0d70b6
--- /dev/null
+++ b/docs/errors/E0100.md
@@ -0,0 +1,51 @@
+# E0100: Alternatives of an or-pattern that bind differently
+
+**Error.** The alternatives of an or-pattern, `A | B`, do not bind the
+same names at the same types.
+
+An or-pattern matches when any one of its alternatives does, and the
+arm's body then uses the names the pattern binds, whichever alternative
+matched. So every alternative must bind the same names, and each name at
+one type. E0100 is given for:
+
+- a name the first alternative binds and a later one does not: the
+  label is at the later alternative, and a note names the missing name;
+- a name a later alternative binds and the first does not;
+- a name that two alternatives bind at different types, as `x` in
+  `Circle(x) | Label(x)` where one holds an `Int` and the other a
+  `String`; the label gives both types.
+
+## Example
+
+```nova,error=E0100
+type Shape = | Circle(Int) | Square(Int) | Label(String)
+
+fn size(s: Shape) -> Int {
+    match s {
+        Circle(n) | Square(n) | Label(n) => 1
+    }
+}
+
+fn main() {
+    println("${size(Square(3))}")
+}
+```
+
+## Fix
+
+Give the alternatives that bind differently an arm of their own:
+
+```nova,fixed
+type Shape = | Circle(Int) | Square(Int) | Label(String)
+
+fn size(s: Shape) -> Int {
+    match s {
+        Circle(n) | Square(n) => n
+        Label(text) => text.len()
+    }
+}
+
+fn main() {
+    println("${size(Square(3))}")
+}
+```
diff --git a/docs/errors/E0101.md b/docs/errors/E0101.md
new file mode 100644
index 00000000..5dbfd52c
--- /dev/null
+++ b/docs/errors/E0101.md
@@ -0,0 +1,45 @@
+# E0101: A range pattern that matches nothing
+
+**Error.** A range pattern's start is past its end, so no value matches
+it.
+
+A range pattern matches the values between its two ends, `lo..hi` from
+`lo` up to but not including `hi`, and `lo..=hi` up to and including
+`hi`; both ends are `Int` literals, or, for `lo..=hi`, `Char` literals. E0101 is given when the range is empty: `lo..=hi` with
+`lo` above `hi`, or `lo..hi` with `lo` at or above `hi`, as `3..3`. The
+label says which. It is usually a range written backwards, or an
+exclusive range meant to be inclusive.
+
+## Example
+
+```nova,error=E0101
+fn grade(score: Int) -> String {
+    match score {
+        100..=90 => "A"
+        89..=80 => "B"
+        _ => "C"
+    }
+}
+
+fn main() {
+    println(grade(95))
+}
+```
+
+## Fix
+
+Write each range from its lower end to its higher one:
+
+```nova,fixed
+fn grade(score: Int) -> String {
+    match score {
+        90..=100 => "A"
+        80..=89 => "B"
+        _ => "C"
+    }
+}
+
+fn main() {
+    println(grade(95))
+}
+```
diff --git a/docs/errors/E0102.md b/docs/errors/E0102.md
new file mode 100644
index 00000000..b6ba7470
--- /dev/null
+++ b/docs/errors/E0102.md
@@ -0,0 +1,37 @@
+# E0102: A variant that hides one of std's
+
+**Warning.** A sum type of the program has a variant with the name of a
+variant that std brings into every module; the program still builds.
+
+Std's variants, such as `Some`, `None`, `Ok` and `Err`, can be written
+by their bare names anywhere. A sum type that declares a variant under
+one of these names takes the bare name over in its module: there, `Some`
+means the program's variant, and std's must be written in full, as
+`Option::Some`. Code that meant std's variant may then not compile, or
+mean something else. E0102 is a warning at each such variant, and its
+note says how to name std's.
+
+The warning does not stop the build: `nova check` succeeds, and `nova
+run` and `nova build` go on.
+
+## Example
+
+```nova,error=E0102
+type Reply = | Ok | Retry | Fail
+
+fn main() {
+    let r = Retry
+}
+```
+
+## Fix
+
+Give the variant a name of its own:
+
+```nova,fixed
+type Reply = | Done | Retry | Fail
+
+fn main() {
+    let r = Retry
+}
+```
diff --git a/docs/errors/E0103.md b/docs/errors/E0103.md
new file mode 100644
index 00000000..c31a46f6
--- /dev/null
+++ b/docs/errors/E0103.md
@@ -0,0 +1,55 @@
+# E0103: A value that is not used, or a statement a line break ended
+
+**Warning.** A statement computes a value that nothing uses, or a line
+break ended a statement where the line after it looks like its
+continuation; the program still builds.
+
+E0103 covers two cases, both about where a statement ends:
+
+- **A value that is not used.** A statement that is only a value, such
+  as a literal, a name, an operator expression like `n * 2`, a tuple, an
+  array, or a parenthesised call or field, computes something and throws
+  it away. That is almost always a mistake: a missing `let`, a missing
+  `return`, or a line meant to be the block's last expression with
+  another statement after it. A call on its own, such as `println(...)`,
+  and `a && b` or `a || b` do not warn, since they may be run for what
+  they do.
+- **A line break that ended a statement.** A line break ends a statement
+  in Nova, so a line that starts with `(`, `[` or `-` begins a new
+  statement rather than continuing the line before; and a `return` or
+  `break` at the end of a line takes no value, so the next line is a
+  statement of its own. Where the line before could have continued (a
+  function before the `(`, an array before the `[`, a number before the
+  `-`), or after a bare `return` or `break`, `nova` warns, with a note
+  saying how to write either meaning. When the new statement is also a
+  value nobody uses, the one warning carries both explanations.
+
+A `;` at the end of the line before says the statement was meant to end
+there, and silences the line-break case. The warning does not stop the
+build: `nova check` succeeds, and `nova run` and `nova build` go on.
+
+## Example
+
+The second line of `main` doubles `n` and throws the result away:
+
+```nova,error=E0103
+fn main() {
+    let n = 2
+    n * 2
+    println("${n}")
+}
+```
+
+## Fix
+
+Use the value, here by giving it a name, or delete the statement if it
+was not needed. For the line-break case, follow the note: join the
+lines, or end the line before with `;`.
+
+```nova,fixed
+fn main() {
+    let n = 2
+    let doubled = n * 2
+    println("${doubled}")
+}
+```
diff --git a/docs/errors/E0104.md b/docs/errors/E0104.md
new file mode 100644
index 00000000..6cbca6cb
--- /dev/null
+++ b/docs/errors/E0104.md
@@ -0,0 +1,67 @@
+# E0104: A pattern binding that looks like a variant
+
+**Warning.** A pattern binds a name that starts with an upper-case
+letter, and no variant of that name is in scope; the program still
+builds.
+
+In a pattern, a name that is a variant in scope, such as `Red` or
+`None`, matches that variant; any other name binds the matched value to
+a new variable, and so matches every value. A name that starts with an
+upper-case letter but is not a variant in scope is most often a variant
+misspelt, or one that is not imported, and as a binding it matches
+everything: in a `match`, its arm catches every value the arms before it
+did not. E0104 is labelled at the name, and its notes say what may have
+been meant:
+
+- a variant of a similar name, as "did you mean" with a suggested fix;
+- a variant of the matched type that has this very name but is not in
+  scope, which can be written with its type's name or imported;
+- a constant: a pattern cannot match a constant by name, and the note
+  shows the guard that compares against it.
+
+The warning is given for a binding inside any pattern, such as a `match`
+arm, a tuple pattern or a variant's fields, but not for a plain `let X`
+or `for X`. It does not stop the build: `nova check` succeeds, and
+`nova run` and `nova build` go on.
+
+## Example
+
+The last arm means the variant `Amber`, misspelt, so it binds any light:
+
+```nova,error=E0104
+type Light = | Red | Amber | Green
+
+fn wait(light: Light) -> Int {
+    match light {
+        Red => 30
+        Green => 0
+        Ambr => 5
+    }
+}
+
+fn main() {
+    println("${wait(Red)}")
+}
+```
+
+## Fix
+
+Spell the variant as its type declares it, or import it. To bind a
+value, use a name that starts with a lower-case letter; to compare with
+a constant, use a guard.
+
+```nova,fixed
+type Light = | Red | Amber | Green
+
+fn wait(light: Light) -> Int {
+    match light {
+        Red => 30
+        Green => 0
+        Amber => 5
+    }
+}
+
+fn main() {
+    println("${wait(Red)}")
+}
+```
diff --git a/docs/errors/E0105.md b/docs/errors/E0105.md
new file mode 100644
index 00000000..ceb0ea18
--- /dev/null
+++ b/docs/errors/E0105.md
@@ -0,0 +1,59 @@
+# E0105: A trait method hidden by one of std's inherent methods
+
+**Warning.** A program implements a trait method for a type on which std
+already has an inherent method of the same name, so a call reaches
+std's; the program still builds.
+
+A method call looks for an inherent method, one in a plain `impl Type`
+block, before a trait's. When a program implements one of its traits for
+a std type, such as `String` or `Vec<Int>`, and the trait has a method
+of the same name as one of std's inherent methods on that type, the call
+`x.name()` runs std's method and never the program's. The same holds for
+a function without `self`: the path `Type::name()` reaches std's. E0105
+is labelled at the method in the program's `impl`, or at the `impl`
+itself when the method comes from the trait's default body, and names
+both methods. It is given only when both take `self`, or neither does:
+those are the pairs a call can confuse.
+
+Nova has no `Trait::name(x)` call, so the note names the two ways to
+reach the program's method: rename it, or call it from a function
+generic over the trait, `fn f<T: Size>(x: T)`, where `x.name()` is the
+trait's. The warning does not stop the build: `nova check` succeeds, and
+`nova run` and `nova build` go on.
+
+## Example
+
+std's `String` already has an inherent `byte_len`, so `"abc".byte_len()`
+calls it, not the program's:
+
+```nova,error=E0105
+trait Size {
+    fn byte_len(self) -> Int
+}
+
+impl Size for String {
+    fn byte_len(self) -> Int { 0 }
+}
+
+fn main() {
+    println("${"abc".byte_len()}")
+}
+```
+
+## Fix
+
+Give the trait's method a name std's type does not have:
+
+```nova,fixed
+trait Size {
+    fn size(self) -> Int
+}
+
+impl Size for String {
+    fn size(self) -> Int { self.byte_len() }
+}
+
+fn main() {
+    println("${"abc".size()}")
+}
+```
diff --git a/docs/errors/E0106.md b/docs/errors/E0106.md
new file mode 100644
index 00000000..e1fc0035
--- /dev/null
+++ b/docs/errors/E0106.md
@@ -0,0 +1,55 @@
+# E0106: Use of a deprecated item
+
+**Warning.** The program uses an item marked `@deprecated`; it still
+builds.
+
+An item's author marks it `@deprecated("note")` when it should no longer
+be used, usually because something replaces it. Each use of such an
+item, a function, a type, a constant, a trait or a method, outside the
+module that defines it, gives this warning, with the author's note in
+its message. Uses inside the item's own module, and inside std, do not
+warn, and neither does a use in a registry dependency's own files. The
+language server marks the use as deprecated, so an editor can strike it
+through.
+
+The warning does not stop the build: `nova check` succeeds, and `nova
+run` and `nova build` go on.
+
+## Example
+
+`old_add` in `old.nova` is deprecated in favour of `add`, and `main.nova`
+still calls it:
+
+```nova,error=E0106,file=main.nova
+import old::{old_add}
+
+fn main() {
+    println("${old_add(1, 2)}")
+}
+```
+
+```nova,error=E0106,file=old.nova
+@deprecated("use `add`")
+pub fn old_add(a: Int, b: Int) -> Int { a + b }
+
+pub fn add(a: Int, b: Int) -> Int { a + b }
+```
+
+## Fix
+
+Do what the note says: here, call `add` instead.
+
+```nova,fixed,file=main.nova
+import old::{add}
+
+fn main() {
+    println("${add(1, 2)}")
+}
+```
+
+```nova,fixed,file=old.nova
+@deprecated("use `add`")
+pub fn old_add(a: Int, b: Int) -> Int { a + b }
+
+pub fn add(a: Int, b: Int) -> Int { a + b }
+```
diff --git a/docs/errors/E0107.md b/docs/errors/E0107.md
new file mode 100644
index 00000000..be15059f
--- /dev/null
+++ b/docs/errors/E0107.md
@@ -0,0 +1,56 @@
+# E0107: A misplaced or malformed `@deprecated`
+
+**Error.** An `@deprecated` attribute is where it cannot go, is written
+twice, marks an item that is not public, or lacks a note of one
+non-empty string.
+
+`@deprecated("note")` marks an item that should no longer be used, and
+each use of it elsewhere gives the warning [E0106](E0106.md), with the
+note. E0107 is given when the attribute itself is wrong, for the first of
+these that applies:
+
+- it is on something that cannot be deprecated: an `impl` block, an
+  `extern` block, an `import`, a module declaration, an associated
+  constant, or a method of a trait `impl` (deprecate the trait's own
+  method instead). It goes on a public function, record, sum type, trait
+  or constant, an inherent method, or a trait's method;
+- the item already has an `@deprecated`;
+- the item is not `pub`: only a public item can be used from another
+  module, where E0106 warns. A trait's method is as public as its trait;
+- it has no note: `@deprecated` alone does not say what to use instead;
+- its argument is not one string: a name, or a second argument;
+- its note is empty, or only white space.
+
+The error is labelled at the attribute's name, or at the argument that is
+wrong.
+
+## Example
+
+`old_add` is marked deprecated, but it is not public:
+
+```nova,error=E0107
+@deprecated("use `add`")
+fn old_add(a: Int, b: Int) -> Int { a + b }
+
+fn add(a: Int, b: Int) -> Int { a + b }
+
+fn main() {
+    println("${add(1, 2)}")
+}
+```
+
+## Fix
+
+Make the item public, or, if no other module can use it, delete the
+attribute, or the item itself:
+
+```nova,fixed
+@deprecated("use `add`")
+pub fn old_add(a: Int, b: Int) -> Int { a + b }
+
+pub fn add(a: Int, b: Int) -> Int { a + b }
+
+fn main() {
+    println("${add(1, 2)}")
+}
+```
diff --git a/docs/errors/README.md b/docs/errors/README.md
index 5bbd9285..e9e02d80 100644
--- a/docs/errors/README.md
+++ b/docs/errors/README.md
@@ -56,3 +56,21 @@ how codes may change between releases.
 | [E0087](E0087.md) | An await on a value that is not a future |
 | [E0088](E0088.md) | An async function the compiler could not lower |
 | [E0089](E0089.md) | A type named after a built-in type |
+| [E0090](E0090.md) | An extern block on target wasm |
+| [E0091](E0091.md) | A runtime function target wasm lacks |
+| [E0092](E0092.md) | A std module the target does not have |
+| [E0093](E0093.md) | A module named after a std module |
+| [E0094](E0094.md) | A view without exactly one root |
+| [E0095](E0095.md) | Children given to an element that takes none |
+| [E0096](E0096.md) | An element that is not an element builder |
+| [E0097](E0097.md) | A view attribute or handler of the wrong type |
+| [E0098](E0098.md) | A question mark on a value that is not an Option or a Result |
+| [E0099](E0099.md) | A question mark where it cannot return |
+| [E0100](E0100.md) | Alternatives of an or-pattern that bind differently |
+| [E0101](E0101.md) | A range pattern that matches nothing |
+| [E0102](E0102.md) | A variant that hides one of std's |
+| [E0103](E0103.md) | A value that is not used, or a statement a line break ended |
+| [E0104](E0104.md) | A pattern binding that looks like a variant |
+| [E0105](E0105.md) | A trait method hidden by one of std's inherent methods |
+| [E0106](E0106.md) | Use of a deprecated item |
+| [E0107](E0107.md) | A misplaced or malformed `@deprecated` |
````

- [ ] **Step 3: The green.** Each a command of its own:

  ```sh
  cleantmp; dfchk "Task 7 Step 3, before security and errors"
  S --test security --test errors > "$P/exec67b/t7-tests.txt" 2>&1; echo "exit $?"; grep '^test result' "$P/exec67b/t7-tests.txt"
  ```

  Expected: `exit 0`, then `test result: ok. 2 passed; ...` (`errors`:
  the shape of the 52 pages and every example on them, 2.53 s at
  the split's `b472321b`) and `test result: ok. 22 passed; ...` (`security`),
  in that order. Any other output: stop, record it in the ledger, and ask
  the main session before going on; a page whose example fails is the
  page's, and goes to the main session with the test's lines. The replay
  printed each line as here (2026-12-20), Step 2's too: `errors` in 2.72 s,
  `security` in 1.24 s. Then `cleantmp`.
- [ ] **Step 4: The checks** (Conventions), with this step's labels and
  prefix `7`. Expected: as the Conventions give them, the file rule
  `diffrule: fa4acd56..the working tree: 67 files: code 6, index 1, pages
  52, tests 7, text 1` and `diffrule: ok 67 files`, as at the split's
  `b5204c30` (66 files and `tests 6` at `b472321b`, before the re-cut, as
  the replay printed).
  The replay printed so (2026-12-20), each command timed by its own runner
  as the Conventions write it (decision 26): `cargo check` 0 s, `cargo fmt`
  1 s, the two Clippy commands 1 and 0 s, `cargo doc` 1 s, each `exit 0` and
  `0`; the file rule's two lines; the lock; `0`.
- [ ] **Step 5: Commit.** The message:

```sh
cat > "$P/exec67b/msg-67b-t7.txt" <<'EOF'
docs: the error index, E0090 to E0107

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  Then `git add -A`; `git status --short` lists 3 `M` and 18 `A`; `git
  commit -F "$P/exec67b/msg-67b-t7.txt"`; `git diff --stat b5204c30 HEAD --
  . ':(exclude)docs/superpowers'` prints nothing. The replay's commit
  `af735935` (` 21 files changed, 935 insertions(+), 7 deletions(-)`), its
  diff against `b472321b`, the split's commit then, empty (2026-12-20).

### Task 8: The error index, E0403 to P0002

**Files:** one block, `t8-docs`: 7 pages, 367 lines, each `docs/errors/<CODE>.md`: `E0403` 46, `E0601` 45, `E0900` 61, `E0902` 44, `L0001` 50, `P0001` 56, `P0002` 65; their rows in `docs/errors/README.md` (+7); `crates/nova-cli/tests/security.rs` (+2 -3: 7 codes off `NOT_YET`, 17 left on it, M0001 to M0017); `crates/nova-cli/tests/errors.rs` (+1 -1: `LINKED_TO_COME` shortened to M0003).

- [ ] **Step 1: The red** (decision 24): the block's `security.rs` alone, its
  codes off `NOT_YET` before their pages, a throwaway restored from its
  copy. Each a command of its own:

  ```sh
  block t8-docs
  bash "$P/exec67b/invred.sh" t8-docs
  ```

  Expected: nothing from `block`; then, as the split's at the block's parent
  (`$P/split67b/runs/t8-docs/red.log`, the panic at
  `crates/nova-cli/tests/security.rs:1317:5`):

  ```
  invred: t8-docs: crates/nova-cli/tests/security.rs +2 -3
  <the disk check's line>
  invred: t8-docs: exit 101; test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 21 filtered out; finished in ...
  invred: rule 1 names 7: E0403 E0601 E0900 E0902 L0001 P0001 P0002
  invred: exactly the codes asked
  invred: other lines in the message: 0
  invred: crates/nova-cli/tests/security.rs restored, the same bytes
  invred: status after restore: []
  ```

  each a line "<CODE> is emitted at <file>:<line> but
  docs/errors/<CODE>.md is missing" in the log; the disk reading at
  least 6,451 MiB. Any other output: stop, record it in the ledger, and ask
  the main session before going on. The replay printed each line as here
  (2026-12-20): 10,348 MiB; `finished in 0.85s`; the panic at
  `security.rs:1317:5`.
- [ ] **Step 2: The block.** `patch_block t8-docs` (the block below), then
  `git status --short`. Expected: nothing from `patch_block`; 3 ` M`
  lines (`crates/nova-cli/tests/errors.rs`, `crates/nova-cli/tests/security.rs` and
  `docs/errors/README.md`) and 7 `??` lines, the pages.

<!-- patch t8-docs -->
````diff
diff --git a/crates/nova-cli/tests/errors.rs b/crates/nova-cli/tests/errors.rs
index c6abce66..1b0bb42d 100644
--- a/crates/nova-cli/tests/errors.rs
+++ b/crates/nova-cli/tests/errors.rs
@@ -33,7 +33,7 @@ const NO_EXAMPLE: &[(&str, &str)] = &[(
 /// spec §3.5.3, §7): a relative link to one of these is allowed while it
 /// has no page, and one with a page is a problem. The pages' commits
 /// shorten the list; the last removes it.
-const LINKED_TO_COME: &[&str] = &["E0900", "M0003"];
+const LINKED_TO_COME: &[&str] = &["M0003"];
 
 /// The words that say how an example is compiled (6.7b spec §3.5.4).
 const ROUTES: &[&str] = &["test", "run", "package", "index", "target=wasm"];
diff --git a/crates/nova-cli/tests/security.rs b/crates/nova-cli/tests/security.rs
index 04cd73ca..7ed9d52d 100644
--- a/crates/nova-cli/tests/security.rs
+++ b/crates/nova-cli/tests/security.rs
@@ -1143,9 +1143,8 @@ const ERRORS: &str = "docs/errors";
 /// §3.5.2, §7): a code here has no page yet, and is emitted. The pages'
 /// commits shorten the list; the last removes it.
 const NOT_YET: &[&str] = &[
-    "E0403", "E0601", "E0900", "E0902", "L0001", "M0001", "M0002", "M0003", "M0004", "M0005",
-    "M0006", "M0007", "M0008", "M0009", "M0010", "M0011", "M0012", "M0013", "M0014", "M0015",
-    "M0016", "M0017", "P0001", "P0002",
+    "M0001", "M0002", "M0003", "M0004", "M0005", "M0006", "M0007", "M0008", "M0009", "M0010",
+    "M0011", "M0012", "M0013", "M0014", "M0015", "M0016", "M0017",
 ];
 
 /// Whether `text` has an error code's form: `E`, `M`, `P`, `L` or `W`,
diff --git a/docs/errors/E0403.md b/docs/errors/E0403.md
new file mode 100644
index 00000000..7e198af2
--- /dev/null
+++ b/docs/errors/E0403.md
@@ -0,0 +1,46 @@
+# E0403: A name declared twice among generic parameters or trait members
+
+**Error.** One list of generic parameters, or one trait or `impl`,
+declares the same name twice.
+
+Each name in these lists must name one thing, so `nova` keeps the first
+and gives E0403 at each later one:
+
+- a generic parameter used twice in one list, as in `fn pair<T, T>`, on
+  a function, a method, a record, a sum type or an `impl`;
+- a method's generic parameter with the name of one of its `impl`'s, as
+  in `impl<T> Stack<T> { fn map<T>(...) }`, where the method's would
+  hide the `impl`'s;
+- two associated types of one name in a trait;
+- two methods of one name in a trait;
+- an associated type bound twice in one trait `impl`.
+
+The error is labelled at the second name.
+
+## Example
+
+Both of `pair`'s generic parameters are named `T`:
+
+```nova,error=E0403
+fn pair<T, T>(a: T, b: T) -> (T, T) {
+    (a, b)
+}
+
+fn main() {}
+```
+
+## Fix
+
+Give each generic parameter its own name. If the two values were meant
+to have one type, one parameter is enough: `fn pair<T>(a: T, b: T)`.
+Here they may differ:
+
+```nova,fixed
+fn pair<A, B>(a: A, b: B) -> (A, B) {
+    (a, b)
+}
+
+fn main() {
+    let p = pair(1, "two")
+}
+```
diff --git a/docs/errors/E0601.md b/docs/errors/E0601.md
new file mode 100644
index 00000000..638bfbd2
--- /dev/null
+++ b/docs/errors/E0601.md
@@ -0,0 +1,45 @@
+# E0601: A missing or invalid `main` function
+
+**Error.** A program has no `main` function, or its `main` is generic or
+takes parameters.
+
+A program starts at `fn main()`, which takes nothing. E0601 is given in
+two cases:
+
+- the program has no function named `main`: the name must be exactly
+  `main`, in lower case. This diagnostic has no source label, since
+  there is no place to point at;
+- its `main` has generic parameters or parameters, which nothing could
+  supply when the program starts; the error is labelled at `main`. A
+  program reads its command line with `args()`, from std's `process`
+  module, instead.
+
+Only a program needs `main`: a loose `.nova` file, which `nova run` can
+run, or a package's `src/main.nova`. A library, a package with only
+`src/lib.nova`, has none. E0601 is found when `nova` prepares the
+program to run, after the other checks, so it is given only when the
+program has no other error.
+
+## Example
+
+The file has a function, but no `main` to start from:
+
+```nova,error=E0601
+fn greet(name: String) {
+    println("hello, ${name}")
+}
+```
+
+## Fix
+
+Add `fn main()`, and call the rest of the program from it:
+
+```nova,fixed
+fn greet(name: String) {
+    println("hello, ${name}")
+}
+
+fn main() {
+    greet("world")
+}
+```
diff --git a/docs/errors/E0900.md b/docs/errors/E0900.md
new file mode 100644
index 00000000..62df24b7
--- /dev/null
+++ b/docs/errors/E0900.md
@@ -0,0 +1,61 @@
+# E0900: A feature not supported yet
+
+**Error.** The program uses a form that this compiler parses but does
+not support, most of them not yet.
+
+The parser reads more of the language than the compiler can compile, so
+a few forms parse and are then refused with E0900. The message names
+the form; most are labelled "not supported yet", many with a note that a
+later milestone brings them. They are:
+
+- **types:** type aliases (`type A = B`), reference and pointer types,
+  the `T?` optional sugar, `_` placeholders, module-qualified type paths
+  (`a::T`), and an associated-type projection in an `impl`'s self type;
+- **items:** generic traits, `where` clauses on a trait or on a trait's
+  method, bounds on an associated type, `async` trait methods,
+  associated constants, trait bounds on a sum type's parameters (put the
+  bound on an `impl` instead), a `where` clause that constrains something
+  other than a type parameter, and items nested inside a function's
+  body;
+- **imports:** `import ... as` aliases, and paths of several segments,
+  `import a::b`: an import names a top-level module;
+- **expressions and statements:** a range anywhere but a `for` loop's
+  iterable, `break` with a value, `let` without an initializer, reference
+  operators, module-qualified paths, a builtin or some other kinds of
+  definition used as a value, an assignment to anything but a variable,
+  an array element or a record field, and a `for` loop over something
+  that is not a range, an array or an iterator;
+- **patterns:** `Float` literals, `@` bindings, record patterns and array
+  patterns;
+- **extern blocks:** an ABI other than `"C"`, an `async`, generic or
+  `where`-constrained extern function, a parameter or return type other
+  than `Int`, `Float` and `Bool` (and `()` as a return type), and an
+  extern function named `main` or starting with `nova_`, names the
+  compiler keeps for itself.
+
+## Example
+
+A range is accepted only as a `for` loop's iterable, not stored in a
+variable:
+
+```nova,error=E0900
+fn main() {
+    let r = 0..5
+    for i in r {
+        println("${i}")
+    }
+}
+```
+
+## Fix
+
+Write the program without the form. Here the range goes straight into
+the `for` loop:
+
+```nova,fixed
+fn main() {
+    for i in 0..5 {
+        println("${i}")
+    }
+}
+```
diff --git a/docs/errors/E0902.md b/docs/errors/E0902.md
new file mode 100644
index 00000000..5d84fcc7
--- /dev/null
+++ b/docs/errors/E0902.md
@@ -0,0 +1,44 @@
+# E0902: An external symbol that cannot be found at run time
+
+**Error.** `nova run` cannot find the function an `extern` block
+declares.
+
+`nova run` compiles the program in memory and runs it at once. Each
+function the program calls through an `extern "C"` block must then be
+found, by its name, in the C runtime or in a library the `nova` process
+has already loaded. When one cannot be found, `nova run` stops with
+E0902 before the program starts. The function's name is
+usually misspelt, or it lives in a library that is not loaded.
+
+The diagnostic has no source label: the symbol is looked up after the
+program has been compiled, and the message names it. `nova check` does
+not look symbols up, so it does not give E0902, and `nova build` resolves
+them when it links the executable, where a missing one is the linker's
+error instead.
+
+## Example
+
+```nova,error=E0902,run
+extern "C" {
+    fn totally_bogus_symbol_xyz(x: Int) -> Int
+}
+
+fn main() {
+    println("${totally_bogus_symbol_xyz(3)}")
+}
+```
+
+## Fix
+
+Declare a function the C runtime provides, by its real name and with
+its real parameter and return types. Here it is the C library's `llabs`:
+
+```nova,fixed,run
+extern "C" {
+    fn llabs(x: Int) -> Int
+}
+
+fn main() {
+    println("${llabs(-3)}")
+}
+```
diff --git a/docs/errors/L0001.md b/docs/errors/L0001.md
new file mode 100644
index 00000000..3e658f58
--- /dev/null
+++ b/docs/errors/L0001.md
@@ -0,0 +1,50 @@
+# L0001: A lexical error
+
+**Error.** The source has text that cannot be read as Nova's tokens: a
+character Nova does not use, an unterminated literal or comment, or an
+invalid escape.
+
+Before parsing, `nova` splits each file into tokens: names, keywords,
+numbers, strings, operators and punctuation. L0001 is every error of that
+step, and the message says which:
+
+- an unexpected character, one no token starts with, such as `#` or a
+  stray `$`;
+- an unterminated string literal, or raw string, still open at the end
+  of the file;
+- an unterminated string interpolation, a `${` with no matching `}`;
+- an unterminated block comment, a `/*` with no `*/`;
+- an invalid escape sequence in a string, a backslash followed by a
+  character that is not an escape;
+- an invalid Unicode escape, whose braces hold no valid character code;
+- an invalid numeric literal, given today only for a raw string's broken
+  start, an `r` and `#`s with no `"` after them.
+
+The lexer goes on after each error, so a file can give several L0001s,
+and a string left open can also give the parser's [P0001](P0001.md)
+further on. Every command that reads the file gives it, and so do
+`nova fmt`, which formats no file it cannot read, and the language
+server.
+
+## Example
+
+A comment written with `#`, as in some other languages, is a character
+Nova does not use:
+
+```nova,error=L0001
+fn main() {
+    let total = 3 # items
+    println("${total}")
+}
+```
+
+## Fix
+
+Write a comment with `//`, or `/* ... */`:
+
+```nova,fixed
+fn main() {
+    let total = 3 // items
+    println("${total}")
+}
+```
diff --git a/docs/errors/P0001.md b/docs/errors/P0001.md
new file mode 100644
index 00000000..0ea00ff8
--- /dev/null
+++ b/docs/errors/P0001.md
@@ -0,0 +1,56 @@
+# P0001: A syntax error
+
+**Error.** The tokens of the source do not form Nova's grammar where
+they stand.
+
+After the lexer has split a file into tokens, the parser reads them as
+items, statements, expressions, types and patterns. P0001 is every
+error of that step but one, nesting too deep, which is
+[P0002](P0002.md). Its message says what went wrong, most often in the
+form "expected this, found that": what the grammar allows there, with
+the construct being parsed in parentheses, and the token found instead,
+or the end of the file. The other forms are:
+
+- an unexpected end of file, where the file ends inside a string
+  literal;
+- chained comparisons, as in `a < b < c`, which need parentheses;
+- a few errors that say in full what is wrong, such as a `component`
+  that writes its return type, or an associated type binding in an
+  `impl` marked `pub`.
+
+Some carry a note saying why the error may have come about. The parser
+skips to the next statement or item after an error and goes on, so one
+mistake can give several P0001s; the first is usually the one to fix.
+Every command that reads the file gives it, and so does `nova fmt`, which
+formats no file it cannot parse.
+
+## Example
+
+The `}` that ends the `if` block is missing before `else`:
+
+```nova,error=P0001
+fn main() {
+    let n = 1
+    if n > 0 {
+        println("positive")
+    else {
+        println("not positive")
+    }
+}
+```
+
+## Fix
+
+Write what the grammar expects there; here, close the block before
+`else`:
+
+```nova,fixed
+fn main() {
+    let n = 1
+    if n > 0 {
+        println("positive")
+    } else {
+        println("not positive")
+    }
+}
+```
diff --git a/docs/errors/P0002.md b/docs/errors/P0002.md
new file mode 100644
index 00000000..08a2ddb9
--- /dev/null
+++ b/docs/errors/P0002.md
@@ -0,0 +1,65 @@
+# P0002: Nested too deeply
+
+**Error.** The source nests more than 128 levels deep, and the parser
+stops there.
+
+The parser limits how deeply constructs may nest inside one another, so
+that no input, however it was written or generated, can exhaust its
+stack. Past 128 levels it gives P0002, labelled at the token where the
+limit was crossed, and reads no further: P0002 is the file's last
+error. A level is:
+
+- an expression, a type or a pattern inside another, such as a
+  parenthesised expression, a call's argument, a type argument or a
+  sub-pattern;
+- the operand of a prefix operator, such as `-` or `!`, and each `else
+  if`;
+- each binary operator of a chain, for the rest of the chain: in
+  `1 + 1 + 1`, the right operand of the second `+` is two levels deeper
+  than the chain;
+- each postfix operator after a chain's first, such as a call or an
+  index, and each `?` after the first in an optional type;
+- an item inside a block, and the children of a view or an element.
+
+So 128 nested parentheses, blocks, calls or `if`s parse, and the next one
+does not. Hand-written code is rarely near the limit; generated code,
+such as a long sum written out term by term, can cross it. Every command
+that reads the file gives it, and so does `nova fmt`.
+
+## Example
+
+A sum of 130 terms is a chain of 129 `+` operators, one level more than
+the limit:
+
+```nova,error=P0002
+fn main() {
+    let n = 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 +
+        1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 +
+        1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 +
+        1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 +
+        1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 +
+        1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 +
+        1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 +
+        1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 +
+        1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 +
+        1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 +
+        1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 +
+        1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 +
+        1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1
+    println("${n}")
+}
+```
+
+## Fix
+
+Nest less: compute the value in a loop, or in parts kept in variables.
+
+```nova,fixed
+fn main() {
+    let mut n = 0
+    for i in 0..130 {
+        n = n + 1
+    }
+    println("${n}")
+}
+```
diff --git a/docs/errors/README.md b/docs/errors/README.md
index e9e02d80..805e57c3 100644
--- a/docs/errors/README.md
+++ b/docs/errors/README.md
@@ -74,3 +74,10 @@ how codes may change between releases.
 | [E0105](E0105.md) | A trait method hidden by one of std's inherent methods |
 | [E0106](E0106.md) | Use of a deprecated item |
 | [E0107](E0107.md) | A misplaced or malformed `@deprecated` |
+| [E0403](E0403.md) | A name declared twice among generic parameters or trait members |
+| [E0601](E0601.md) | A missing or invalid `main` function |
+| [E0900](E0900.md) | A feature not supported yet |
+| [E0902](E0902.md) | An external symbol that cannot be found at run time |
+| [L0001](L0001.md) | A lexical error |
+| [P0001](P0001.md) | A syntax error |
+| [P0002](P0002.md) | Nested too deeply |
````

- [ ] **Step 3: The green.** Each a command of its own:

  ```sh
  cleantmp; dfchk "Task 8 Step 3, before security and errors"
  S --test security --test errors > "$P/exec67b/t8-tests.txt" 2>&1; echo "exit $?"; grep '^test result' "$P/exec67b/t8-tests.txt"
  ```

  Expected: `exit 0`, then `test result: ok. 2 passed; ...` (`errors`:
  the shape of the 59 pages and every example on them, 2.73 s at
  the split's `a5d414e6`) and `test result: ok. 22 passed; ...` (`security`),
  in that order. Any other output: stop, record it in the ledger, and ask
  the main session before going on; a page whose example fails is the
  page's, and goes to the main session with the test's lines. The replay
  printed each line as here (2026-12-20), Step 2's too: `errors` in 3.13 s,
  `security` in 1.29 s. Then `cleantmp`.
- [ ] **Step 4: The checks** (Conventions), with this step's labels and
  prefix `8`. Expected: as the Conventions give them, the file rule
  `diffrule: fa4acd56..the working tree: 74 files: code 6, index 1, pages
  59, tests 7, text 1` and `diffrule: ok 74 files`, as at the split's
  `cfcacadc` (73 files and `tests 6` at `a5d414e6`, before the re-cut, as
  the replay printed).
  The replay printed so (2026-12-20), each command timed by its own runner
  as the Conventions write it (decision 26): `cargo check` 0 s, `cargo fmt`
  1 s, the two Clippy commands 1 and 0 s, `cargo doc` 2 s, each `exit 0` and
  `0`; the file rule's two lines; the lock; `0`.
- [ ] **Step 5: Commit.** The message:

```sh
cat > "$P/exec67b/msg-67b-t8.txt" <<'EOF'
docs: the error index, E0403 to P0002

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  Then `git add -A`; `git status --short` lists 3 `M` and 7 `A`; `git
  commit -F "$P/exec67b/msg-67b-t8.txt"`; `git diff --stat cfcacadc HEAD --
  . ':(exclude)docs/superpowers'` prints nothing. The replay's commit
  `3a3b0ad6` (` 10 files changed, 377 insertions(+), 4 deletions(-)`), its
  diff against `a5d414e6`, the split's commit then, empty (2026-12-20).

### Task 9: The error index, M0001 to M0017

**Files:** one block, `t9-docs`: 17 pages, 1132 lines, each `docs/errors/<CODE>.md`: `M0001` 51, `M0002` 39, `M0003` 60, `M0004` 68, `M0005` 66, `M0006` 50, `M0007` 79, `M0008` 74, `M0009` 83, `M0010` 87, `M0011` 122, `M0012` 83, `M0013` 44, `M0014` 51, `M0015` 53, `M0016` 67, `M0017` 55; their rows in `docs/errors/README.md` (+17); `crates/nova-cli/tests/security.rs` (+2 -27: `NOT_YET` removed, with its doc, its sort check, its two checks of each code on it and its exemption in rule 1: the inventory's final form); `crates/nova-cli/tests/errors.rs` (+1 -19: `LINKED_TO_COME` removed with its two readers: the shape test's final form).

- [ ] **Step 1: The red** (decision 24): the block's `security.rs` alone, its
  codes off `NOT_YET` before their pages, a throwaway restored from its
  copy. Each a command of its own:

  ```sh
  block t9-docs
  bash "$P/exec67b/invred.sh" t9-docs
  ```

  Expected: nothing from `block`; then, as the split's at the block's parent
  (`$P/split67b/runs/t9-docs/red.log`, the panic at
  `crates/nova-cli/tests/security.rs:1292:5`):

  ```
  invred: t9-docs: crates/nova-cli/tests/security.rs +2 -27
  <the disk check's line>
  invred: t9-docs: exit 101; test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 21 filtered out; finished in ...
  invred: rule 1 names 17: M0001 M0002 M0003 M0004 M0005 M0006 M0007 M0008 M0009 M0010 M0011 M0012 M0013 M0014 M0015 M0016 M0017
  invred: exactly the codes asked
  invred: other lines in the message: 0
  invred: crates/nova-cli/tests/security.rs restored, the same bytes
  invred: status after restore: []
  ```

  each a line "<CODE> is emitted at <file>:<line> but
  docs/errors/<CODE>.md is missing" in the log; the disk reading at
  least 6,451 MiB. Any other output: stop, record it in the ledger, and ask
  the main session before going on. The replay printed each line as here
  (2026-12-20): 10,347 MiB; `finished in 0.86s`; the panic at
  `security.rs:1292:5`.
- [ ] **Step 2: The block.** `patch_block t9-docs` (the block below), then
  `git status --short`. Expected: nothing from `patch_block`; 3 ` M`
  lines (`crates/nova-cli/tests/errors.rs`, `crates/nova-cli/tests/security.rs` and
  `docs/errors/README.md`) and 17 `??` lines, the pages.

<!-- patch t9-docs -->
````diff
diff --git a/crates/nova-cli/tests/errors.rs b/crates/nova-cli/tests/errors.rs
index 1b0bb42d..dffe8998 100644
--- a/crates/nova-cli/tests/errors.rs
+++ b/crates/nova-cli/tests/errors.rs
@@ -29,12 +29,6 @@ const NO_EXAMPLE: &[(&str, &str)] = &[(
      (crates/nova-mir/tests/lower_tests.rs:1976-1994)",
 )];
 
-/// The pages that a page links to before they are written, sorted (6.7b
-/// spec §3.5.3, §7): a relative link to one of these is allowed while it
-/// has no page, and one with a page is a problem. The pages' commits
-/// shorten the list; the last removes it.
-const LINKED_TO_COME: &[&str] = &["M0003"];
-
 /// The words that say how an example is compiled (6.7b spec §3.5.4).
 const ROUTES: &[&str] = &["test", "run", "package", "index", "target=wasm"];
 
@@ -296,10 +290,7 @@ fn every_page_has_its_title_status_and_sections() {
         for (line, text) in &prose {
             for target in relative_links(text) {
                 let path = target.split('#').next().unwrap_or("");
-                let to_come = path
-                    .strip_suffix(".md")
-                    .is_some_and(|code| LINKED_TO_COME.contains(&code));
-                if !(dir.join(path).is_file() || to_come) || path.contains('/') {
+                if !dir.join(path).is_file() || path.contains('/') {
                     problem(format!(
                         "line {line}: the link `{target}` names no page here"
                     ));
@@ -307,15 +298,6 @@ fn every_page_has_its_title_status_and_sections() {
             }
         }
     }
-    // A page linked to before it was written leaves LINKED_TO_COME with
-    // its page.
-    for code in LINKED_TO_COME {
-        if pages.contains_key(*code) {
-            problems.push(format!(
-                "{ERRORS}/{code}.md exists; take {code} off LINKED_TO_COME"
-            ));
-        }
-    }
     // A code on NO_EXAMPLE has a page that is neither retired nor holds an
     // example; a page that is not retired names a scanned code (rule 2,
     // `security.rs`), so the list holds scanned codes alone.
diff --git a/crates/nova-cli/tests/security.rs b/crates/nova-cli/tests/security.rs
index 7ed9d52d..72749f91 100644
--- a/crates/nova-cli/tests/security.rs
+++ b/crates/nova-cli/tests/security.rs
@@ -1139,14 +1139,6 @@ fn nova_lexer_takes_logos_with_forbid_unsafe() {
 
 const ERRORS: &str = "docs/errors";
 
-/// The emitted codes whose pages are still to come, sorted (6.7b spec
-/// §3.5.2, §7): a code here has no page yet, and is emitted. The pages'
-/// commits shorten the list; the last removes it.
-const NOT_YET: &[&str] = &[
-    "M0001", "M0002", "M0003", "M0004", "M0005", "M0006", "M0007", "M0008", "M0009", "M0010",
-    "M0011", "M0012", "M0013", "M0014", "M0015", "M0016", "M0017",
-];
-
 /// Whether `text` has an error code's form: `E`, `M`, `P`, `L` or `W`,
 /// then four digits.
 fn is_code(text: &str) -> bool {
@@ -1270,32 +1262,15 @@ fn the_code_scan_reads_literals_outside_comments_and_tests() {
 /// every page's code is emitted, or the page says it is retired (6.7b
 /// spec §3.5.2; `docs/stability.md`'s retired codes). Rule 1: a scanned
 /// code has a page. Rule 2: a page that is not retired names a scanned
-/// code; a retired one names none. `NOT_YET` holds the codes whose pages
-/// are still to come.
+/// code; a retired one names none.
 #[test]
 fn every_emitted_code_has_a_page_and_every_page_a_code() {
     let root = root();
     let emitted = emitted_codes(&root);
     let pages = error_pages(&root);
     let mut problems = Vec::new();
-    let mut sorted = NOT_YET.to_vec();
-    sorted.sort_unstable();
-    sorted.dedup();
-    if sorted != NOT_YET {
-        problems.push("NOT_YET is not sorted, or holds a code twice".to_string());
-    }
-    for code in NOT_YET {
-        if pages.contains_key(*code) {
-            problems.push(format!(
-                "{ERRORS}/{code}.md exists; take {code} off NOT_YET"
-            ));
-        }
-        if !emitted.contains_key(*code) {
-            problems.push(format!("{code} is on NOT_YET but is not emitted"));
-        }
-    }
     for (code, site) in &emitted {
-        if !pages.contains_key(code) && !NOT_YET.contains(&code.as_str()) {
+        if !pages.contains_key(code) {
             problems.push(format!(
                 "{code} is emitted at {site} but {ERRORS}/{code}.md is missing"
             ));
diff --git a/docs/errors/M0001.md b/docs/errors/M0001.md
new file mode 100644
index 00000000..417052cb
--- /dev/null
+++ b/docs/errors/M0001.md
@@ -0,0 +1,51 @@
+# M0001: A nova.toml that cannot be read
+
+**Error.** A package's `nova.toml` is not valid TOML, or the file cannot
+be read.
+
+`nova` reads each package's manifest, `nova.toml`, before anything else
+in it: the project's own, and the one of each path dependency it
+reaches. M0001 is given in two cases:
+
+- the file is not valid TOML: a string or a table header left open, a
+  key without `=` or without a value, a key given twice. The error is
+  labelled where the TOML parser stopped, with its words for what is
+  wrong;
+- the file cannot be read: it is not UTF-8 text, or `nova` may not
+  read it. This diagnostic has no source label, and its message
+  names the file and the system's error.
+
+A manifest that is valid TOML but not a valid manifest gives one of the
+other M codes instead, such as [M0002](M0002.md) or [M0003](M0003.md).
+Every command that reads the package gives M0001, and so does the
+language server, on the manifest itself.
+
+## Example
+
+The string after `name` has no closing `"`:
+
+```toml,error=M0001,file=nova.toml
+[package]
+name = "app
+version = "0.1.0"
+edition = "2026"
+```
+
+```nova,error=M0001,file=src/main.nova
+fn main() {}
+```
+
+## Fix
+
+Correct the TOML where the label points; here, close the string:
+
+```toml,fixed,file=nova.toml
+[package]
+name = "app"
+version = "0.1.0"
+edition = "2026"
+```
+
+```nova,fixed,file=src/main.nova
+fn main() {}
+```
diff --git a/docs/errors/M0002.md b/docs/errors/M0002.md
new file mode 100644
index 00000000..5128693a
--- /dev/null
+++ b/docs/errors/M0002.md
@@ -0,0 +1,39 @@
+# M0002: A manifest without its package table or a required key
+
+**Error.** `nova.toml` has no `[package]` table, or the table lacks
+`name`, `version` or `edition`.
+
+Every package's `nova.toml` starts with a `[package]` table, and three
+of its keys are required: `name`, the package's name; `version`, its
+version; and `edition`, the edition of the language it is written in,
+`"2026"`. M0002 is given when the table is missing, labelled at the
+file's start, or when one of the three keys is missing, labelled at the
+table, once for each key. The other keys of `[package]`, such as
+`description` and `license`, may be left out.
+
+Every command that reads the package gives it, and so does the language
+server, on the manifest itself.
+
+## Example
+
+```toml,error=M0002,file=nova.toml
+[package]
+name = "app"
+version = "0.1.0"
+```
+
+## Fix
+
+Add the missing key; `nova new` writes all three. A package also needs
+a program or a library, here `src/main.nova`:
+
+```toml,fixed,file=nova.toml
+[package]
+name = "app"
+version = "0.1.0"
+edition = "2026"
+```
+
+```nova,fixed,file=src/main.nova
+fn main() {}
+```
diff --git a/docs/errors/M0003.md b/docs/errors/M0003.md
new file mode 100644
index 00000000..ddbea015
--- /dev/null
+++ b/docs/errors/M0003.md
@@ -0,0 +1,60 @@
+# M0003: An invalid value in nova.toml
+
+**Error.** A value in `nova.toml` is of the wrong type or form: a
+package name, a version, an edition, a version requirement, or a
+dependency entry.
+
+`nova.toml` is valid TOML, but one of its values is not what the key
+needs. M0003 is labelled at that value, and its message says what is
+wrong. The cases are:
+
+- **the package's name:** it must start with an ASCII letter, use only
+  ASCII letters, digits, `-` and `_`, and be at most 64 characters; it
+  may not be a name Windows keeps for a device, such as `con` or `nul`,
+  or the name of a std module, which `import` would mean instead. The
+  same rules hold for a dependency that comes from the package index;
+- **the package's `version`:** a version of three numbers,
+  MAJOR.MINOR.PATCH, such as `0.1.0`, with no `+...` build metadata;
+- **the `edition`:** this `nova` knows edition `"2026"` alone;
+- **a version requirement:** such as `"1.2"` or `"^0.3"`, in a
+  dependency's entry;
+- **a dependency's entry:** a requirement string or a table, and a table
+  with `version` or `path` but not both;
+- **a value of the wrong TOML type:** `[package]`, `[dependencies]` and
+  `[dev-dependencies]` must be tables; `name`, `version`, `edition`,
+  `description`, `license` and `repository` strings; `authors`,
+  `keywords` and `categories` arrays of strings.
+
+Every command that reads the package gives it, and so does the language
+server, on the manifest itself.
+
+## Example
+
+A package name cannot hold a space:
+
+```toml,error=M0003,file=nova.toml
+[package]
+name = "my app"
+version = "0.1.0"
+edition = "2026"
+```
+
+```nova,error=M0003,file=src/main.nova
+fn main() {}
+```
+
+## Fix
+
+Write the value in the form the message names; here, a name joined
+with `-`:
+
+```toml,fixed,file=nova.toml
+[package]
+name = "my-app"
+version = "0.1.0"
+edition = "2026"
+```
+
+```nova,fixed,file=src/main.nova
+fn main() {}
+```
diff --git a/docs/errors/M0004.md b/docs/errors/M0004.md
new file mode 100644
index 00000000..e605c172
--- /dev/null
+++ b/docs/errors/M0004.md
@@ -0,0 +1,68 @@
+# M0004: A dependency with neither a version nor a path
+
+**Error.** An entry of `[dependencies]` or `[dev-dependencies]` is a
+table with neither a `version` nor a `path`.
+
+A dependency is either a version requirement, which names a package of
+the package index, or a path, which names a package's directory on
+disk. Its entry is written as a requirement string, `geom = "1.0"`, or
+as a table holding one of the two keys, `geom = { version = "1.0" }` or
+`geom = { path = "../geom" }`. M0004 is given for a table that holds
+neither, labelled at the entry's name; any other key in it, which
+`nova` does not read, also gives the warning [M0006](M0006.md). A table
+that holds both is [M0003](M0003.md).
+
+Every command that reads the package gives it, and so does the language
+server, on the manifest itself.
+
+## Example
+
+The entry for `geom` says nothing about where the package comes from:
+
+```toml,error=M0004,file=nova.toml
+[package]
+name = "app"
+version = "0.1.0"
+edition = "2026"
+
+[dependencies]
+geom = {}
+```
+
+```nova,error=M0004,file=src/main.nova
+fn main() {}
+```
+
+## Fix
+
+Give the entry a `path` or a `version`. Here `geom` is a library beside
+the program, `app`:
+
+```toml,fixed,file=app/nova.toml
+[package]
+name = "app"
+version = "0.1.0"
+edition = "2026"
+
+[dependencies]
+geom = { path = "../geom" }
+```
+
+```nova,fixed,file=app/src/main.nova
+import geom
+
+fn main() {
+    println("${area(2, 3)}")
+}
+```
+
+```toml,fixed,file=geom/nova.toml
+[package]
+name = "geom"
+version = "0.1.0"
+edition = "2026"
+```
+
+```nova,fixed,file=geom/src/lib.nova
+pub fn area(w: Int, h: Int) -> Int { w * h }
+```
diff --git a/docs/errors/M0005.md b/docs/errors/M0005.md
new file mode 100644
index 00000000..38b023e6
--- /dev/null
+++ b/docs/errors/M0005.md
@@ -0,0 +1,66 @@
+# M0005: A registry dependency that is not downloaded
+
+**Error.** A dependency from the package index is not in the local
+package cache, or does not match `nova.lock`.
+
+A dependency with a version, such as `geom = "1.0"`, comes from the
+package index. `nova fetch` resolves it, writes the version it chose to
+`nova.lock`, and downloads the package into the cache under `NOVA_HOME`.
+Reading the project without the network, `nova` then finds each such
+dependency through `nova.lock` and the cache, and gives M0005 when it
+cannot:
+
+- `nova.lock` has no entry for the dependency: it was never fetched;
+- the locked version no longer meets the requirement in `nova.toml`,
+  after the requirement was edited;
+- the cached copy is missing, or no longer matches `nova.lock`;
+- the cache has no place, because `NOVA_HOME` cannot be found.
+
+The commands that compile a project, such as `nova check`, `nova run`,
+`nova build` and `nova test`, fetch first, so they meet M0005 rarely.
+The language server does not fetch: an editor shows M0005 on a
+dependency added to `nova.toml` until a command fetches it.
+
+## Example
+
+The program depends on `geom` 1.0 and has not fetched it yet:
+
+```toml,error=M0005,file=nova.toml
+[package]
+name = "app"
+version = "0.1.0"
+edition = "2026"
+
+[dependencies]
+geom = "1.0"
+```
+
+```nova,error=M0005,file=src/main.nova
+import geom
+
+fn main() {}
+```
+
+## Fix
+
+Run `nova fetch`, or any command that fetches first, such as `nova
+check`. The project's files are unchanged; `nova fetch` writes
+`nova.lock` beside them and downloads `geom`, after which the project
+checks clean. (The examples on this page are checked against an index
+that holds one package, `geom` 1.0.0.)
+
+```toml,fixed,index,file=nova.toml
+[package]
+name = "app"
+version = "0.1.0"
+edition = "2026"
+
+[dependencies]
+geom = "1.0"
+```
+
+```nova,fixed,index,file=src/main.nova
+import geom
+
+fn main() {}
+```
diff --git a/docs/errors/M0006.md b/docs/errors/M0006.md
new file mode 100644
index 00000000..7e5780e0
--- /dev/null
+++ b/docs/errors/M0006.md
@@ -0,0 +1,50 @@
+# M0006: An unknown key in nova.toml
+
+**Warning.** `nova.toml` has a key that this `nova` does not read; it is
+ignored, and the package still builds.
+
+`nova` reads a fixed set of keys: at the top, the tables `[package]`,
+`[dependencies]` and `[dev-dependencies]`; in `[package]`, `name`,
+`version`, `edition`, `description`, `license`, `repository`, `authors`,
+`keywords` and `categories`; and in a dependency's table, `version` and
+`path`. Any other key gives M0006, labelled at the key, with its full
+name in the message, such as `package.author`. It is most often a key
+misspelt, or one from another tool's manifest; either way, what it says
+has no effect.
+
+A dependency downloaded from the package index is read without its
+manifest's warnings. The warning does not stop the build: `nova check`
+succeeds, and `nova run` and `nova build` go on.
+
+## Example
+
+`author` is not one of `[package]`'s keys; `authors` is:
+
+```toml,error=M0006,file=nova.toml
+[package]
+name = "app"
+version = "0.1.0"
+edition = "2026"
+author = "The app team"
+```
+
+```nova,error=M0006,file=src/main.nova
+fn main() {}
+```
+
+## Fix
+
+Spell the key as `nova` reads it, or delete it. `authors` is an array of
+strings:
+
+```toml,fixed,file=nova.toml
+[package]
+name = "app"
+version = "0.1.0"
+edition = "2026"
+authors = ["The app team"]
+```
+
+```nova,fixed,file=src/main.nova
+fn main() {}
+```
diff --git a/docs/errors/M0007.md b/docs/errors/M0007.md
new file mode 100644
index 00000000..6c2fd711
--- /dev/null
+++ b/docs/errors/M0007.md
@@ -0,0 +1,79 @@
+# M0007: A path dependency with no package at its path
+
+**Error.** A dependency's `path` does not lead to a directory holding a
+`nova.toml`.
+
+A path dependency, such as `geom = { path = "../geom" }`, names the
+directory of another package, relative to the directory of the
+`nova.toml` that declares it. `nova` looks for that directory's
+`nova.toml`, and gives M0007 when there is none: the path is misspelt,
+the package was moved, or the directory is not a package. The error is
+labelled at the path, and its message names the dependency and the
+directory `nova` looked in.
+
+It is given for a path dependency of any package `nova` reaches, the
+project's own or a dependency's, by every command that reads the
+project.
+
+## Example
+
+The program `app` depends on `geom` at `../geom`, but the library is at
+`../geometry`:
+
+```toml,error=M0007,file=app/nova.toml
+[package]
+name = "app"
+version = "0.1.0"
+edition = "2026"
+
+[dependencies]
+geom = { path = "../geom" }
+```
+
+```nova,error=M0007,file=app/src/main.nova
+import geom
+
+fn main() {}
+```
+
+```toml,error=M0007,file=geometry/nova.toml
+[package]
+name = "geom"
+version = "0.1.0"
+edition = "2026"
+```
+
+```nova,error=M0007,file=geometry/src/lib.nova
+pub fn area(w: Int, h: Int) -> Int { w * h }
+```
+
+## Fix
+
+Point the path at the package's directory:
+
+```toml,fixed,file=app/nova.toml
+[package]
+name = "app"
+version = "0.1.0"
+edition = "2026"
+
+[dependencies]
+geom = { path = "../geometry" }
+```
+
+```nova,fixed,file=app/src/main.nova
+import geom
+
+fn main() {}
+```
+
+```toml,fixed,file=geometry/nova.toml
+[package]
+name = "geom"
+version = "0.1.0"
+edition = "2026"
+```
+
+```nova,fixed,file=geometry/src/lib.nova
+pub fn area(w: Int, h: Int) -> Int { w * h }
+```
diff --git a/docs/errors/M0008.md b/docs/errors/M0008.md
new file mode 100644
index 00000000..f9b42620
--- /dev/null
+++ b/docs/errors/M0008.md
@@ -0,0 +1,74 @@
+# M0008: A dependency entry whose key is not the package's name
+
+**Error.** A path dependency's entry is named one thing, and the package
+at its path is named another.
+
+The key of a dependency's entry is the name of the package it depends
+on, and `import` uses that name. For a path dependency, `nova` reads the
+`nova.toml` at the path and compares: M0008 is given when the package's
+`name` there is not the entry's key, labelled at the key, and its
+message names both. Nova has no renaming of a dependency, so the two
+must agree. The same is given when one directory is reached twice in a
+build, under two keys.
+
+## Example
+
+The entry is `geom`, but the package at `../geom` is named `geometry`:
+
+```toml,error=M0008,file=app/nova.toml
+[package]
+name = "app"
+version = "0.1.0"
+edition = "2026"
+
+[dependencies]
+geom = { path = "../geom" }
+```
+
+```nova,error=M0008,file=app/src/main.nova
+import geom
+
+fn main() {}
+```
+
+```toml,error=M0008,file=geom/nova.toml
+[package]
+name = "geometry"
+version = "0.1.0"
+edition = "2026"
+```
+
+```nova,error=M0008,file=geom/src/lib.nova
+pub fn area(w: Int, h: Int) -> Int { w * h }
+```
+
+## Fix
+
+Name the entry, and the imports, after the package:
+
+```toml,fixed,file=app/nova.toml
+[package]
+name = "app"
+version = "0.1.0"
+edition = "2026"
+
+[dependencies]
+geometry = { path = "../geom" }
+```
+
+```nova,fixed,file=app/src/main.nova
+import geometry
+
+fn main() {}
+```
+
+```toml,fixed,file=geom/nova.toml
+[package]
+name = "geometry"
+version = "0.1.0"
+edition = "2026"
+```
+
+```nova,fixed,file=geom/src/lib.nova
+pub fn area(w: Int, h: Int) -> Int { w * h }
+```
diff --git a/docs/errors/M0009.md b/docs/errors/M0009.md
new file mode 100644
index 00000000..51699a1b
--- /dev/null
+++ b/docs/errors/M0009.md
@@ -0,0 +1,83 @@
+# M0009: A path dependency that is not a library
+
+**Error.** A path dependency names a package that has no
+`src/lib.nova`.
+
+A package is a library when it has `src/lib.nova`, a program when it has
+`src/main.nova`, or both. Only a library can be imported, so a
+dependency must be one. M0009 is given when the package at a
+dependency's path has no `src/lib.nova`, labelled at the path, and its
+message names the directory. It is also given when a dev-dependency of
+the project depends back on the project, and the project is not a
+library.
+
+## Example
+
+`tools` is a program, with `src/main.nova` alone:
+
+```toml,error=M0009,file=app/nova.toml
+[package]
+name = "app"
+version = "0.1.0"
+edition = "2026"
+
+[dependencies]
+tools = { path = "../tools" }
+```
+
+```nova,error=M0009,file=app/src/main.nova
+import tools
+
+fn main() {}
+```
+
+```toml,error=M0009,file=tools/nova.toml
+[package]
+name = "tools"
+version = "0.1.0"
+edition = "2026"
+```
+
+```nova,error=M0009,file=tools/src/main.nova
+pub fn twice(n: Int) -> Int { n * 2 }
+
+fn main() {}
+```
+
+## Fix
+
+Move what other packages use into the package's `src/lib.nova`. A
+package can keep its program beside its library:
+
+```toml,fixed,file=app/nova.toml
+[package]
+name = "app"
+version = "0.1.0"
+edition = "2026"
+
+[dependencies]
+tools = { path = "../tools" }
+```
+
+```nova,fixed,file=app/src/main.nova
+import tools
+
+fn main() {
+    println("${twice(2)}")
+}
+```
+
+```toml,fixed,file=tools/nova.toml
+[package]
+name = "tools"
+version = "0.1.0"
+edition = "2026"
+```
+
+```nova,fixed,file=tools/src/lib.nova
+pub fn twice(n: Int) -> Int { n * 2 }
+```
+
+```nova,fixed,file=tools/src/main.nova
+fn main() {}
+```
diff --git a/docs/errors/M0010.md b/docs/errors/M0010.md
new file mode 100644
index 00000000..57d898a3
--- /dev/null
+++ b/docs/errors/M0010.md
@@ -0,0 +1,87 @@
+# M0010: A dependency cycle
+
+**Error.** Packages depend on each other in a cycle, or a package
+depends on itself.
+
+The dependencies of a build's packages go one way: no package may,
+through the packages it depends on, come to depend on itself. M0010 is
+given in two cases:
+
+- a package's path dependency is its own directory, as in
+  `app = { path = "." }`, labelled at the path;
+- a chain of `[dependencies]` comes back to where it started, as in
+  `shapes` depends on `geom`, which depends on `shapes`. The message
+  shows the chain, and the error is labelled at the entry that closes
+  it.
+
+`[dev-dependencies]` do not count for the second case: a project's test
+helper may depend on the project itself.
+
+## Example
+
+`shapes` and `geom` each depend on the other:
+
+```toml,error=M0010,file=shapes/nova.toml
+[package]
+name = "shapes"
+version = "0.1.0"
+edition = "2026"
+
+[dependencies]
+geom = { path = "../geom" }
+```
+
+```nova,error=M0010,file=shapes/src/lib.nova
+import geom
+
+pub fn square(side: Int) -> Int { area(side, side) }
+```
+
+```toml,error=M0010,file=geom/nova.toml
+[package]
+name = "geom"
+version = "0.1.0"
+edition = "2026"
+
+[dependencies]
+shapes = { path = "../shapes" }
+```
+
+```nova,error=M0010,file=geom/src/lib.nova
+import shapes
+
+pub fn area(w: Int, h: Int) -> Int { w * h }
+```
+
+## Fix
+
+Break the cycle: here `geom` does not need `shapes`, so its entry goes.
+When both packages need something, move it into a third package that
+both depend on.
+
+```toml,fixed,file=shapes/nova.toml
+[package]
+name = "shapes"
+version = "0.1.0"
+edition = "2026"
+
+[dependencies]
+geom = { path = "../geom" }
+```
+
+```nova,fixed,file=shapes/src/lib.nova
+import geom
+
+pub fn square(side: Int) -> Int { area(side, side) }
+```
+
+```toml,fixed,file=geom/nova.toml
+[package]
+name = "geom"
+version = "0.1.0"
+edition = "2026"
+```
+
+```nova,fixed,file=geom/src/lib.nova
+pub fn area(w: Int, h: Int) -> Int { w * h }
+```
diff --git a/docs/errors/M0011.md b/docs/errors/M0011.md
new file mode 100644
index 00000000..e45cf1eb
--- /dev/null
+++ b/docs/errors/M0011.md
@@ -0,0 +1,122 @@
+# M0011: Two packages of one name in one build
+
+**Error.** Two different packages with the same name are reached in one
+build.
+
+A build may hold each package name once: `import geom` must mean one
+package, wherever it is written. When the packages `nova` reaches through
+path dependencies include two different directories whose packages have
+one name, it gives M0011, labelled at the entry that reached the second,
+and its message names both directories. It usually means two copies of
+one library, such as a vendored copy inside another package.
+
+## Example
+
+`app` depends on `geom` and on `shapes`, and `shapes` depends on its own
+copy of `geom`:
+
+```toml,error=M0011,file=app/nova.toml
+[package]
+name = "app"
+version = "0.1.0"
+edition = "2026"
+
+[dependencies]
+geom = { path = "../geom" }
+shapes = { path = "../shapes" }
+```
+
+```nova,error=M0011,file=app/src/main.nova
+import geom
+import shapes
+
+fn main() {}
+```
+
+```toml,error=M0011,file=geom/nova.toml
+[package]
+name = "geom"
+version = "0.1.0"
+edition = "2026"
+```
+
+```nova,error=M0011,file=geom/src/lib.nova
+pub fn area(w: Int, h: Int) -> Int { w * h }
+```
+
+```toml,error=M0011,file=shapes/nova.toml
+[package]
+name = "shapes"
+version = "0.1.0"
+edition = "2026"
+
+[dependencies]
+geom = { path = "vendor/geom" }
+```
+
+```nova,error=M0011,file=shapes/src/lib.nova
+import geom
+
+pub fn square(side: Int) -> Int { area(side, side) }
+```
+
+```toml,error=M0011,file=shapes/vendor/geom/nova.toml
+[package]
+name = "geom"
+version = "0.1.0"
+edition = "2026"
+```
+
+```nova,error=M0011,file=shapes/vendor/geom/src/lib.nova
+pub fn area(w: Int, h: Int) -> Int { w * h }
+```
+
+## Fix
+
+Make every entry point at one copy of the package. Here `shapes` uses
+the same `geom` as `app`, and its vendored copy is deleted:
+
+```toml,fixed,file=app/nova.toml
+[package]
+name = "app"
+version = "0.1.0"
+edition = "2026"
+
+[dependencies]
+geom = { path = "../geom" }
+shapes = { path = "../shapes" }
+```
+
+```nova,fixed,file=app/src/main.nova
+import geom
+import shapes
+
+fn main() {}
+```
+
+```toml,fixed,file=geom/nova.toml
+[package]
+name = "geom"
+version = "0.1.0"
+edition = "2026"
+```
+
+```nova,fixed,file=geom/src/lib.nova
+pub fn area(w: Int, h: Int) -> Int { w * h }
+```
+
+```toml,fixed,file=shapes/nova.toml
+[package]
+name = "shapes"
+version = "0.1.0"
+edition = "2026"
+
+[dependencies]
+geom = { path = "../geom" }
+```
+
+```nova,fixed,file=shapes/src/lib.nova
+import geom
+
+pub fn square(side: Int) -> Int { area(side, side) }
+```
diff --git a/docs/errors/M0012.md b/docs/errors/M0012.md
new file mode 100644
index 00000000..133868e1
--- /dev/null
+++ b/docs/errors/M0012.md
@@ -0,0 +1,83 @@
+# M0012: A package name that cannot be imported
+
+**Error.** A dependency, or the project's own library, would be imported
+by a name that is a keyword, that another dependency already takes, or
+that is the package's own.
+
+A library is imported by its package's name, with each `-` turned into
+`_`: the package `geom-2d` is `import geom_2d`. That name must be free to
+mean the library, so M0012 is given when:
+
+- a dependency's name, or the name of the project's own library, would
+  be imported as a keyword, such as `match` or `type`, which `import`
+  cannot name;
+- one name is in both `[dependencies]` and `[dev-dependencies]`;
+- two dependencies would be imported by one name, such as `geom-2d` and
+  `geom_2d`;
+- a dependency would be imported by the project's own name.
+
+The error is labelled at the dependency's entry, or, for the project's
+library, at its `[package]` table, with "choose another name".
+
+## Example
+
+The library `match` cannot be imported, since `match` is a keyword:
+
+```toml,error=M0012,file=app/nova.toml
+[package]
+name = "app"
+version = "0.1.0"
+edition = "2026"
+
+[dependencies]
+match = { path = "../match" }
+```
+
+```nova,error=M0012,file=app/src/main.nova
+fn main() {}
+```
+
+```toml,error=M0012,file=match/nova.toml
+[package]
+name = "match"
+version = "0.1.0"
+edition = "2026"
+```
+
+```nova,error=M0012,file=match/src/lib.nova
+pub fn same(a: String, b: String) -> Bool { a == b }
+```
+
+## Fix
+
+Rename the package, in its own `nova.toml` and in the entries that name
+it:
+
+```toml,fixed,file=app/nova.toml
+[package]
+name = "app"
+version = "0.1.0"
+edition = "2026"
+
+[dependencies]
+matching = { path = "../match" }
+```
+
+```nova,fixed,file=app/src/main.nova
+import matching
+
+fn main() {
+    println("${same("a", "a")}")
+}
+```
+
+```toml,fixed,file=match/nova.toml
+[package]
+name = "matching"
+version = "0.1.0"
+edition = "2026"
+```
+
+```nova,fixed,file=match/src/lib.nova
+pub fn same(a: String, b: String) -> Bool { a == b }
+```
diff --git a/docs/errors/M0013.md b/docs/errors/M0013.md
new file mode 100644
index 00000000..a97f5712
--- /dev/null
+++ b/docs/errors/M0013.md
@@ -0,0 +1,44 @@
+# M0013: A package with neither a library nor a program
+
+**Error.** The project's package has neither `src/lib.nova` nor
+`src/main.nova`.
+
+A package holds a library, `src/lib.nova`, a program, `src/main.nova`,
+or both; the file names are fixed. M0013 is given when the project being
+built has neither, labelled at its `[package]` table: there is nothing
+to check, build or run. It usually means the program's file has another
+name, or the package was made by hand and has no source yet.
+
+Commands that only change `nova.toml`, such as `nova add`, do not
+refuse a package for lacking its source. A dependency without
+`src/lib.nova` is [M0009](M0009.md) instead.
+
+## Example
+
+The program is in `src/app.nova`, a name `nova` does not look for:
+
+```toml,error=M0013,file=nova.toml
+[package]
+name = "app"
+version = "0.1.0"
+edition = "2026"
+```
+
+```nova,error=M0013,file=src/app.nova
+fn main() {}
+```
+
+## Fix
+
+Name the program `src/main.nova`, or a library `src/lib.nova`:
+
+```toml,fixed,file=nova.toml
+[package]
+name = "app"
+version = "0.1.0"
+edition = "2026"
+```
+
+```nova,fixed,file=src/main.nova
+fn main() {}
+```
diff --git a/docs/errors/M0014.md b/docs/errors/M0014.md
new file mode 100644
index 00000000..facaeb9e
--- /dev/null
+++ b/docs/errors/M0014.md
@@ -0,0 +1,51 @@
+# M0014: A package the index does not have
+
+**Error.** A dependency names a package that the package index has never
+heard of.
+
+When `nova` resolves a project's dependencies, it asks the package index
+for every version of each package a version requirement names. M0014 is
+given when the index has no package by that name at all, labelled at
+the requirement in `nova.toml`. The name is usually misspelt, or the
+package was published to another index: `nova` reads the default index,
+or the one `NOVA_INDEX` names.
+
+It is given by `nova fetch`, `nova update` and `nova add`, and by every
+command that fetches before it compiles, such as `nova check`.
+
+## Example
+
+The examples on this page are checked against an index that holds one
+package, `geom`. The program asks for `http`:
+
+```toml,error=M0014,index,file=nova.toml
+[package]
+name = "app"
+version = "0.1.0"
+edition = "2026"
+
+[dependencies]
+http = "1.0"
+```
+
+```nova,error=M0014,index,file=src/main.nova
+fn main() {}
+```
+
+## Fix
+
+Name a package the index has, spelt as it was published:
+
+```toml,fixed,index,file=nova.toml
+[package]
+name = "app"
+version = "0.1.0"
+edition = "2026"
+
+[dependencies]
+geom = "1.0"
+```
+
+```nova,fixed,index,file=src/main.nova
+fn main() {}
+```
diff --git a/docs/errors/M0015.md b/docs/errors/M0015.md
new file mode 100644
index 00000000..f64525be
--- /dev/null
+++ b/docs/errors/M0015.md
@@ -0,0 +1,53 @@
+# M0015: No version meets the requirements
+
+**Error.** No version of a package meets every requirement on it.
+
+A project's dependencies, and theirs in turn, each ask for a range of
+versions of a package. Resolution picks one version of each package
+that meets all of them. M0015 is given when no published version does:
+either one requirement asks for versions the index does not have, or two
+packages ask for ranges that do not overlap. The message lists each
+requirement on the package and who made it, and the label points at the
+first.
+
+When `nova` keeps the versions in `nova.lock` and meets a conflict, it
+lets the conflicting ones move before it gives up; `nova update` lets
+every version move.
+
+## Example
+
+The examples on this page are checked against an index that holds one
+package, `geom`, at version 1.0.0. The program asks for version 2:
+
+```toml,error=M0015,index,file=nova.toml
+[package]
+name = "app"
+version = "0.1.0"
+edition = "2026"
+
+[dependencies]
+geom = "2"
+```
+
+```nova,error=M0015,index,file=src/main.nova
+fn main() {}
+```
+
+## Fix
+
+Ask for a range a published version meets, or have the packages whose
+ranges conflict agree on one. Here the program asks for 1.0:
+
+```toml,fixed,index,file=nova.toml
+[package]
+name = "app"
+version = "0.1.0"
+edition = "2026"
+
+[dependencies]
+geom = "1.0"
+```
+
+```nova,fixed,index,file=src/main.nova
+fn main() {}
+```
diff --git a/docs/errors/M0016.md b/docs/errors/M0016.md
new file mode 100644
index 00000000..8506fc97
--- /dev/null
+++ b/docs/errors/M0016.md
@@ -0,0 +1,67 @@
+# M0016: A nova.lock that cannot be read
+
+**Error.** The project's `nova.lock` is not a lock file `nova` could
+have written.
+
+`nova` writes `nova.lock` when it resolves a project's registry
+dependencies: a `version` of 1, the `index` the packages came from, and
+a `[[package]]` table for each package, with its name, version, checksum
+and dependencies. It is not meant to be edited by hand. M0016 is given
+when the file cannot be read, is not valid TOML, has another `version`,
+has no `index`, or has a package entry without its name, version or
+checksum. A merge that leaves conflict markers in the file is one way to
+get there. A note says what to do: delete `nova.lock`, or run `nova
+update`, which ignores the old lock and writes a new one.
+
+The commands that fetch before they compile, such as `nova check`, give
+M0016 when they read the lock, and so do `nova fetch` and `nova update`
+with a package's name.
+
+## Example
+
+The examples on this page are checked against an index that holds one
+package, `geom` 1.0.0. This project's `nova.lock` has a `version` no
+`nova` writes:
+
+```toml,error=M0016,index,file=nova.toml
+[package]
+name = "app"
+version = "0.1.0"
+edition = "2026"
+
+[dependencies]
+geom = "1.0"
+```
+
+```toml,error=M0016,index,file=nova.lock
+version = 2
+index = "https://example.com/index"
+```
+
+```nova,error=M0016,index,file=src/main.nova
+import geom
+
+fn main() {}
+```
+
+## Fix
+
+Delete `nova.lock`, then run `nova fetch`, or any command that fetches
+first, such as `nova check`: it resolves the dependencies again and
+writes a new `nova.lock`. The project, before that command writes it:
+
+```toml,fixed,index,file=nova.toml
+[package]
+name = "app"
+version = "0.1.0"
+edition = "2026"
+
+[dependencies]
+geom = "1.0"
+```
+
+```nova,fixed,index,file=src/main.nova
+import geom
+
+fn main() {}
+```
diff --git a/docs/errors/M0017.md b/docs/errors/M0017.md
new file mode 100644
index 00000000..293a3bee
--- /dev/null
+++ b/docs/errors/M0017.md
@@ -0,0 +1,55 @@
+# M0017: A path dependency in a published package
+
+**Error.** A package that is packed or published, or that was downloaded
+from the index, has a dependency by path.
+
+A path dependency, such as `geom = { path = "../geom" }`, names a
+directory on the author's machine, which nobody who downloads the
+package has. So `nova package` and `nova publish` refuse a library whose
+`nova.toml` has one, labelled at each such entry, and pack nothing. The
+dependency must be published first, and depended on by its version.
+
+`nova` also gives M0017 when it reads a downloaded package from the
+cache whose `nova.toml` has a path dependency: the index never holds
+such a package, so the cached copy was edited after it was downloaded.
+
+## Example
+
+The library `util` depends on `geom` by path:
+
+```toml,error=M0017,package,file=nova.toml
+[package]
+name = "util"
+version = "0.1.0"
+edition = "2026"
+
+[dependencies]
+geom = { path = "../geom" }
+```
+
+```nova,error=M0017,package,file=src/lib.nova
+import geom
+
+pub fn twice(n: Int) -> Int { n * 2 }
+```
+
+## Fix
+
+Publish `geom`, then depend on its version. The examples on this page are
+checked against an index that already holds `geom` 1.0.0:
+
+```toml,fixed,package,file=nova.toml
+[package]
+name = "util"
+version = "0.1.0"
+edition = "2026"
+
+[dependencies]
+geom = "1.0"
+```
+
+```nova,fixed,package,file=src/lib.nova
+import geom
+
+pub fn twice(n: Int) -> Int { n * 2 }
+```
diff --git a/docs/errors/README.md b/docs/errors/README.md
index 805e57c3..b3c6fdb2 100644
--- a/docs/errors/README.md
+++ b/docs/errors/README.md
@@ -79,5 +79,22 @@ how codes may change between releases.
 | [E0900](E0900.md) | A feature not supported yet |
 | [E0902](E0902.md) | An external symbol that cannot be found at run time |
 | [L0001](L0001.md) | A lexical error |
+| [M0001](M0001.md) | A nova.toml that cannot be read |
+| [M0002](M0002.md) | A manifest without its package table or a required key |
+| [M0003](M0003.md) | An invalid value in nova.toml |
+| [M0004](M0004.md) | A dependency with neither a version nor a path |
+| [M0005](M0005.md) | A registry dependency that is not downloaded |
+| [M0006](M0006.md) | An unknown key in nova.toml |
+| [M0007](M0007.md) | A path dependency with no package at its path |
+| [M0008](M0008.md) | A dependency entry whose key is not the package's name |
+| [M0009](M0009.md) | A path dependency that is not a library |
+| [M0010](M0010.md) | A dependency cycle |
+| [M0011](M0011.md) | Two packages of one name in one build |
+| [M0012](M0012.md) | A package name that cannot be imported |
+| [M0013](M0013.md) | A package with neither a library nor a program |
+| [M0014](M0014.md) | A package the index does not have |
+| [M0015](M0015.md) | No version meets the requirements |
+| [M0016](M0016.md) | A nova.lock that cannot be read |
+| [M0017](M0017.md) | A path dependency in a published package |
 | [P0001](P0001.md) | A syntax error |
 | [P0002](P0002.md) | Nested too deeply |
````

- [ ] **Step 3: The green.** Each a command of its own:

  ```sh
  cleantmp; dfchk "Task 9 Step 3, before security and errors"
  S --test security --test errors > "$P/exec67b/t9-tests.txt" 2>&1; echo "exit $?"; grep '^test result' "$P/exec67b/t9-tests.txt"
  ```

  Expected: `exit 0`, then `test result: ok. 2 passed; ...` (`errors`:
  the shape of the 76 pages and every example on them, 3.22 s at
  the split's `d3b53daa`) and `test result: ok. 22 passed; ...` (`security`),
  in that order. Any other output: stop, record it in the ledger, and ask
  the main session before going on; a page whose example fails is the
  page's, and goes to the main session with the test's lines. The replay
  printed each line as here (2026-12-20), Step 2's too: `errors` in 3.53 s,
  `security` in 1.40 s. Then `cleantmp`.
- [ ] **Step 4: The whole suite,** the tests in their final form and every
  page in: the build (Conventions), `S` in three runs (prefix `s9`) and
  `SH > "$P/exec67b/sh-9.txt" 2>&1` with its build, as the Conventions write
  them, with this step's labels; then `nova fmt --check` and these, each a
  command of its own:

  ```sh
  grep -c 'NOT_YET' crates/nova-cli/tests/security.rs crates/nova-cli/tests/errors.rs
  grep -c 'LINKED_TO_COME' crates/nova-cli/tests/errors.rs
  ls docs/errors | wc -l
  ```

  Expected: each build `Finished`, no warning; `S` `3022 1 9 120`, its runs
  `1381 1 8` (24), `2 0 0` (22) and `1639 0 1` (74), the IPv6 test the one
  failure, as the split's at `d3b53daa`; `0`, `1` and `1` from the three
  `Running` counts; `SH` `73 passed; 0 failed; 3 ignored` (158 s at the
  split); `nova fmt` `exit 0`; `crates/nova-cli/tests/security.rs:0` and
  `crates/nova-cli/tests/errors.rs:0`; `0`; `77` (76 pages and
  `README.md`). Any other output: stop, record it in the ledger, and ask
  the main session before going on; a test failing outside the task's
  blocks is decision 36's. The replay printed each line as here
  (2026-12-20): the build 1 s and `--no-run` 2 s, no warning; `S`'s runs in
  119, 1 and 248 s, `errors` among them in 3.55 s, 10,348 MiB before the
  third and 8,066 right after it; `SH` 165.97 s (10,258 MiB after); `nova
  fmt` `exit 0`. Then `cleantmp`.
- [ ] **Step 5: The checks** (Conventions), with this step's labels and
  prefix `9`. Expected: as the Conventions give them, the file rule
  `diffrule: fa4acd56..the working tree: 91 files: code 6, index 1, pages
  76, tests 7, text 1` and `diffrule: ok 91 files`, as at the split's
  `4a5376c0` (90 files and `tests 6` at `d3b53daa`, before the re-cut, as
  the replay printed).
  The replay printed so (2026-12-20), each command timed by its own runner
  as the Conventions write it (decision 26): `cargo check` 1 s, `cargo fmt`
  1 s, the two Clippy commands 1 and 0 s, `cargo doc` 1 s, each `exit 0` and
  `0`; the file rule's two lines; the lock; `0`.
- [ ] **Step 6: Commit.** The message:

```sh
cat > "$P/exec67b/msg-67b-t9.txt" <<'EOF'
docs: the error index, M0001 to M0017

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  Then `git add -A`; `git status --short` lists 3 `M` and 17 `A`; `git
  commit -F "$P/exec67b/msg-67b-t9.txt"`; `git diff --stat 4a5376c0 HEAD --
  . ':(exclude)docs/superpowers'` prints nothing. The replay's commit
  `5790273a` (` 20 files changed, 1152 insertions(+), 46 deletions(-)`), its
  diff against `d3b53daa`, the split's commit then, empty (2026-12-20).

### Task 10: ADR 0071, the plan's 6.7 in four, stability, CONTRIBUTING, the catalog and the notes for 6.7b

**Files:** create `docs/adr/0071-the-error-index-and-its-link.md` (477
lines: Status with L2 to L4, M1 to M7, E0091, Fix, URL promise and the
approval in the user's words; Context; Decision in fifteen sections, §12
the departures, §13 the figures and §14 the mutants; Consequences;
References, this plan's path among them); modify `CHANGELOG.md`
(`[Unreleased]`, under Added, two bullets after 6.7a's, each ending
"(6.7b, ADR 0071)"; +7), `CONTRIBUTING.md` (+7 -1: the renderer and its
link among what exists once, and a new code's page in the same pull
request), `docs/stability.md` (+5 -1: the link among the words for people;
"The error index, `docs/errors/`, has a page per code, a retired code's
kept and marked retired."), `docs/phase-6-plan.md` (+33: the 6.7b note
after 6.7a's: 6.7 in four pull requests, gate item 3's `std/dom` part
6.7b2's, decision 6's index part 6.7b's with E0091's exception, 6.8
rendering `docs/errors/`, and 6.7b done with its figures),
`nova-spec/00-MASTER-SPEC.md` (+18: a Phase-6 note after 6.7a's and a
dated item under §5.3), `nova-spec/12-TYPESYSTEM.md` (+12: the catalog's
note, M5), `docs/adr/0062-phase-6-scope.md` (+5, decision 16),
`docs/adr/0064-the-stability-promise.md` (+5) and
`docs/adr/0065-before-the-freeze.md` (+4): dated notes, not edits (spec
§3.6, §8). 10 files, 573 lines added, 2 removed (568 before the re-cut
of 2026-12-21, which added ADR 0071 §9's sentence on the VS Code
extension's smoke test and changed §13's on the two routes; its third
cut, the same day, rewrote §13's four lines on the two routes, the
counts unchanged; decision 17). No build or test reads
them (decision 28): the suite does not run; Task 11's holds them. They
come before the review (spec §7), so the review reads them too.

- [ ] **Step 1: The message and the records' scripts.**

```sh
cat > "$P/exec67b/msg-67b-t10.txt" <<'EOF'
docs: ADR 0071, the plan's 6.7 in four, stability, CONTRIBUTING, the catalog and the notes for 6.7b

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  `redate.sh`, the records' own days (decision 27; the split's, byte for
  byte: 6.7a's, for 6.7b's eight places and six lines of history):

```sh
cat > "$P/exec67b/redate.sh" <<'NOVA_67B_EOF'
#!/usr/bin/env bash
# redate.sh [--check] DATE: date 6.7b's records DATE (YYYY-MM-DD, the commit's
# day in UTC), as the spec's §8 asks: ADR 0071's Status and each dated note
# take the day of the commit that writes them. The split carries the
# placeholder 2026-12-.. in each place; this script writes DATE there (DATE
# may also be the placeholder itself). 6.7a's redate.sh, for 6.7b's eight
# places and history:
#   ADR 0071's Status, "Accepted (DATE). Branch `...`"; the plan's 6.7b note,
#   "**Amended DATE (6.7b, branch `...`,"; and the notes "**Amended DATE
#   (branch `...`, ADR" in the master spec (two: the Phase-6 note and the item
#   under §5.3), the catalog (nova-spec/12-TYPESYSTEM.md), ADR 0062, ADR 0064
#   and ADR 0065. The CHANGELOG's entry, CONTRIBUTING.md and docs/stability.md
#   carry no day.
# Each place is found by the words around it, never by its date alone, and
# rewritten whatever date (or placeholder) it holds, so the script can run
# again; with --check nothing is written, and a place holding another value
# than DATE fails. Then it checks, against fa4acd56 (the spec's commit), over
# the ten records alone: each place holds DATE; no line the records remove
# holds a date; and every other date in the lines they add is history, each
# found by its own words and exactly as written, whatever DATE is: in ADR 0071
# the spec's approval, the prototype's measures and the user's two
# brainstorms (2026-12-19 and 2026-12-20); in the plan's note M1's day and
# the prototype's measures. Dates in file names (DATE-phase-...) are names,
# not dates. A removed line that holds a date is named by its file and the
# date, never by its text. Run from the repository's root. BASE71 names
# another base.
set -euo pipefail
MODE=write
if [ "${1:-}" = --check ]; then MODE=check; shift; fi
D=${1:-}
if [ "$D" != "2026-12-.." ]; then
  [[ $D =~ ^20[0-9][0-9]-[01][0-9]-[0-3][0-9]$ ]] && [ "$(date -u -d "$D" +%F 2>/dev/null)" = "$D" ] ||
    { echo "redate: not a date: $D" >&2; exit 1; }
fi
MODE=$MODE D=$D python3 - <<'PY'
import collections, os, re, subprocess, sys
D, MODE = os.environ["D"], os.environ["MODE"]
BASE = os.environ.get("BASE71", "fa4acd56")
DATE = r"\d{4}-\d{2}-\d{2}"
OWN = r"\d{4}-\d{2}-\d{2}|2026-12-\.\."
B = re.escape("`claude/loving-archimedes-frtf5q-67b`")
ADR, PLAN, CL, CO, ST = ("docs/adr/0071-the-error-index-and-its-link.md", "docs/phase-6-plan.md", "CHANGELOG.md",
                         "CONTRIBUTING.md", "docs/stability.md")
MS, CAT = "nova-spec/00-MASTER-SPEC.md", "nova-spec/12-TYPESYSTEM.md"
A62, A64, A65 = ("docs/adr/0062-phase-6-scope.md", "docs/adr/0064-the-stability-promise.md",
                 "docs/adr/0065-before-the-freeze.md")
NOTE = r"(?m)^([ \t]*(?:- )?\*\*Amended )(%s)( \(branch %s, ADR)$" % (OWN, B)
FILES = [ADR, CL, CO, ST, PLAN, MS, CAT, A62, A64, A65]
PLACES = [
    ("ADR 0071's Status", ADR, r"(?m)^(Accepted \()(%s)(\)\. Branch %s)$" % (OWN, B), 1),
    ("the plan's 6.7b note", PLAN, r"(?m)^(\*\*Amended )(%s)( \(6\.7b, branch %s,)$" % (OWN, B), 1),
    (f"the notes in {MS}", MS, NOTE, 2),
    (f"the note in {CAT}", CAT, NOTE, 1),
    (f"the note in {A62}", A62, NOTE, 1),
    (f"the note in {A64}", A64, NOTE, 1),
    (f"the note in {A65}", A65, NOTE, 1),
]
# History, each by its words: (file, pattern whose groups are its dates, the dates in order, how many).
G = "(%s)" % DATE
HISTORY = [
    (ADR, r"which the user approved on %s with R1 to R22" % G, ("2026-12-20",), 1),
    (ADR, r"the prototype on one Linux machine on %s, and name no CI run" % G, ("2026-12-20",), 1),
    (ADR, r"From 6\.7's brainstorm of %s,\*\* recorded in ADR 0070" % G, ("2026-12-19",), 1),
    (ADR, r"From 6\.7b's brainstorm of %s:\*\* \*\*M1\*\*" % G, ("2026-12-20",), 1),
    (PLAN, r"by the user's M1 of %s,\nwhere the amendment above" % G, ("2026-12-20",), 1),
    (PLAN, r"measured in the prototype\non Linux on %s\. This plan's" % G, ("2026-12-20",), 1),
]
bad = 0
for name, path, rx, count in PLACES:
    text = open(path, encoding="utf-8").read()
    n = len(re.findall(rx, text))
    if MODE == "write" and n == count:
        text = re.sub(rx, lambda m: m.group(1) + D + m.group(3), text)
        open(path, "w", encoding="utf-8").write(text)
    got = [m.group(2) for m in re.finditer(rx, text)]
    ok = got == [D] * count
    bad += not ok
    print(f"redate: {name} ({path}): {', '.join(got) or 'NOT FOUND'}{'' if ok else '  <- FAILED'}")
def lines(sign):
    d = subprocess.run(["git", "-c", "core.quotepath=off", "diff", "--no-color", "--no-ext-diff",
                        "--src-prefix=a/", "--dst-prefix=b/", "-U0", BASE, "--", *FILES],
                       capture_output=True, text=True, encoding="utf-8", check=True).stdout
    out, f, hunk = [], None, False
    for l in d.split("\n"):
        if l.startswith("diff --git "):
            f, hunk = None, False
        elif not hunk and l.startswith("+++ "):
            f = l[6:] if l.startswith("+++ b/") else None
        elif l.startswith("@@"):
            hunk = True
        elif hunk and l.startswith(sign):
            out.append((f, l[1:]))
    if sign == "+":
        u = subprocess.run(["git", "ls-files", "--others", "--exclude-standard", "--", *FILES], capture_output=True,
                           text=True, encoding="utf-8", check=True).stdout.split()
        for p in u:
            out += [(p, l) for l in open(p, encoding="utf-8").read().splitlines()]
    return out
texts = collections.defaultdict(str)
for f, l in lines("+"):
    texts[f] += l + "\n"
for name, path, rx, count in PLACES:
    texts[path] = re.sub(rx, lambda m: m.group(1) + "PLACE" + m.group(3), texts[path], count=count)
for path, rx, dates, count in HISTORY:
    flat = texts[path]
    found = list(re.finditer(rx, flat))
    got = [m.groups() for m in found]
    ok = got == [dates] * count
    bad += not ok
    shown = "; ".join(", ".join(g) for g in got) or "NOT FOUND"
    print(f"redate: history in {path}, /{rx.replace(DATE, 'DATE')}/: {shown}"
          + ("" if ok else f"  <- FAILED, expected {', '.join(dates)} x{count}"))
    t = flat
    for m in reversed(found):
        for i in range(len(m.groups()), 0, -1):
            t = t[:m.start(i)] + "HISTORY" + t[m.end(i):]
    texts[path] = t
left = {f: dict(collections.Counter(re.findall(r"(%s)(?!-phase)" % OWN, t))) for f, t in texts.items()}
for f, c in sorted(left.items()):
    if c:
        print(f"redate: FAILED: a date neither a place nor history in {f}: {c}")
        bad += 1
gone = [(f, l) for f, l in lines("-") if re.search(DATE, l)]
for f, l in gone:
    print(f"redate: FAILED: a removed line holds a date: {f}: {', '.join(re.findall(DATE, l))}")
bad += len(gone)
nplaces = sum(c for _, _, _, c in PLACES)
print(f"redate: ok {nplaces} places, {len(HISTORY)} history" if not bad else "redate: FAILED")
sys.exit(1 if bad else 0)
PY
NOVA_67B_EOF
```

  `cites71.py`, the records' citations (the split's, byte for byte, its
  rows naming `:808-864`, decision 17):

```sh
cat > "$P/exec67b/cites71.py" <<'NOVA_67B_EOF'
#!/usr/bin/env python3
"""cites71.py: the citation check of 6.7b's records (6.7a's cites70.py, its
copy adapted: BASE, RECORDS, ROWS, NOT_PATHS, ABSENT, LATER; and the cited
lines read at BASE, main's lines, as the records cite them), run from the
repository's root.

Usage: python3 -I cites71.py

Every backticked `path:line` (or `:line`, `:a-b`) in the lines the records
add against BASE (fa4acd56, the spec's commit on main's 7931762d; the whole
file for one BASE lacks, ADR 0071), in order, record by record, is a row of
ROWS: (the record, the citation's text, the file it names, words that must
occur in the cited lines). The records cite main's lines (the master spec's
§5.3 at `:1112-1120` is main's, before the note the records insert above
it), so each row's lines are read in BASE's file; each row also says
whether the working tree's lines are the same. Each row's file must exist,
its lines must exist, the first and last cited lines must not be blank, and
every word must occur within the cited lines. A citation in a record not in
ROWS, or out of order, fails. Then every backticked path the records add (a
word with a `/`) must exist in the working tree, but NOT_PATHS (the branch,
patterns), ABSENT (paths the records say are not there) and LATER (the
plan, which its own commit adds). Prints each row and a last line `cites:
ok N, paths M` or `cites: FAILED`.
"""
import glob
import os
import re
import subprocess
import sys

BASE = "fa4acd56"
ADR, PLAN = "docs/adr/0071-the-error-index-and-its-link.md", "docs/phase-6-plan.md"
RECORDS = [ADR, "CHANGELOG.md", "CONTRIBUTING.md", "docs/stability.md", PLAN, "nova-spec/00-MASTER-SPEC.md",
           "nova-spec/12-TYPESYSTEM.md", "docs/adr/0062-phase-6-scope.md", "docs/adr/0064-the-stability-promise.md",
           "docs/adr/0065-before-the-freeze.md"]
GATE3 = ["3. **Documentation 100%:** std's documentation tests cover every public", "module, `std/dom` included;"]
DEC6 = ["the error index, by tests that every", "emitted code has an entry whose example gives it",
        "rendered diagnostic and the language server's `codeDescription` link"]
ROWS = [
    (ADR, "`docs/phase-6-plan.md:56-57`", PLAN,
     ["every code a diagnostic can carry has an error-index entry,", "and each rendered diagnostic its link, both held by tests;"]),
    (ADR, "`docs/phase-6-plan.md:808-864`", PLAN,
     ["### 6.7 — Documentation 100%", "Two pull requests, in order", "`path:line`s stay `4fe11d55`'s."]),
    (ADR, "`docs/phase-6-plan.md:334-337`", PLAN, DEC6),
    (ADR, "`docs/stability.md:80-89`", "docs/stability.md",
     ["## Error codes", "error index keeps, marked retired."]),
    (ADR, "`nova-spec/00-MASTER-SPEC.md:1112-1120`", "nova-spec/00-MASTER-SPEC.md",
     ["### 5.3 Errors (user-facing)", "Code (e.g. `E0042`)", "Title (one line)", "Source span with caret pointer",
      "Explanation paragraph", "Suggestion / fix-it (if applicable)", "Link to docs"]),
    (ADR, "`nova-spec/12-TYPESYSTEM.md:289-324`", "nova-spec/12-TYPESYSTEM.md",
     ["## 8. Error Catalog (sample — full list grows)", "`nova-diagnostics::messages`"]),
    (ADR, "`docs/phase-6-plan.md:54-55`", PLAN, GATE3),
    (ADR, "`crates/nova-mir/tests/lower_tests.rs:1976-1994`", "crates/nova-mir/tests/lower_tests.rs",
     ["fn a_runtime_function_wasm_lacks_is_e0091()", "wasm_mir_without(", "\"rt_int_to_str\"", "\"E0091\""]),
    # The plan's 6.7b note cites the plan's own lines.
    (PLAN, "`:54-55`", PLAN, GATE3),
    (PLAN, "`:334-337`", PLAN, DEC6),
]
NOT_PATHS = {"claude/loving-archimedes-frtf5q-67b", "errors/<CODE>.html", "docs/errors/<CODE>.md",
             "docs/errors/*.md", "errors/index.html",
             "/nova/error/", "file=../x.nova"}  # the mutants' text, not paths
REPOS = ("https://",)
ABSENT = set()
LATER = {"docs/superpowers/plans/2026-12-20-phase-6-7b-the-error-index.md"}


def git(*a):
    return subprocess.run(["git", "-c", "core.quotepath=off", *a], capture_output=True, text=True,
                          encoding="utf-8")


def added(path):
    """The text the records add: the whole file if BASE lacks it, else the
    lines `git diff` adds, working tree against BASE."""
    if git("cat-file", "-e", f"{BASE}:{path}").returncode != 0:
        return open(path, encoding="utf-8").read()
    d = git("diff", "--no-color", "--no-ext-diff", "-U0", BASE, "--", path).stdout
    return "\n".join(l[1:] for l in d.split("\n") if l.startswith("+") and not l.startswith("+++"))


def main():
    bad = 0
    paths = set()
    for rec in RECORDS:
        text = added(rec)
        found = re.findall(r"`[^`\n]*:\d+(?:-\d+)?`", text)
        want = [r[1] for r in ROWS if r[0] == rec]
        if found != want:
            extra = [c for c in found if c not in want]
            print(f"FAIL {rec}: its citations are not ROWS', in order; found {found}; not in ROWS: {extra}")
            bad += 1
        paths |= {w for w in re.findall(r"`([^`\s]+)`", text) if "/" in w and ":" not in w}
    n = 0
    for rec, cite, path, words in ROWS:
        rng = cite.strip("`").rsplit(":", 1)[1]
        a, b = (int(x) for x in rng.split("-")) if "-" in rng else (int(rng), int(rng))
        r = git("show", f"{BASE}:{path}")
        if r.returncode != 0:
            print(f"FAIL {cite} ({rec}): {path} does not exist at {BASE}")
            bad += 1
            continue
        lines = r.stdout.split("\n")
        if b > len(lines) or not lines[a - 1].strip() or not lines[b - 1].strip():
            print(f"FAIL {cite} ({rec}): lines {a}-{b} of {path} missing or blank at an end")
            bad += 1
            continue
        span = "\n".join(lines[a - 1:b])
        missing = [w for w in words if w not in span]
        if missing:
            print(f"FAIL {cite} ({rec}, {path}): missing {missing}")
            bad += 1
            continue
        tree = open(path, encoding="utf-8").read().split("\n")
        same = "same in the tree" if tree[a - 1:b] == lines[a - 1:b] else "the tree's lines differ (the records change them or add lines above)"
        n += 1
        print(f"ok {cite} ({path}:{a}-{b} at {BASE}): {len(words)} words; {same}; first line {lines[a - 1][:40]!r}")
    m = 0
    for w in sorted(paths):
        if w in NOT_PATHS or w.startswith(REPOS):
            continue
        p = w[2:] if w.startswith("./") else w
        if w in ABSENT:
            if os.path.exists(p):
                print(f"FAIL path `{w}`: the records say it is not there, and it is")
                bad += 1
            continue
        if w in LATER:
            print(f"later `{w}`: {'present' if os.path.exists(p) else 'not yet (its own commit adds it)'}")
            continue
        if not (glob.glob(p) if "*" in p else os.path.exists(p)):
            print(f"FAIL path `{w}`: no such file or directory")
            bad += 1
            continue
        m += 1
    print(f"cites: ok {n}, paths {m}" if not bad else f"cites: FAILED ({bad})")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
NOVA_67B_EOF
```

  `recchk71.py`, the records' rule (the split's, its docstring naming
  Task 9's commit as the base):

```sh
cat > "$P/exec67b/recchk71.py" <<'NOVA_67B_EOF'
#!/usr/bin/env python3
"""recchk71.py [FILE]...: the hash and privacy checks of 6.7b's ten records
(6.7a's recchk70.py, its copy adapted: MAIN, BRANCH, FILES; with
PLACEHOLDER_OK=1, the split's form, the date placeholder is counted, not
failed: redate.sh --check holds where it stands), run from the repository's root, before the records commit. It reads
the lines the records add against BASE, HEAD (Task 9's commit) unless
BASE71 names another (every line of an untracked file too), and every line
of each FILE given (the commit's message, its two trailer lines skipped).

hash: every word of 7 to 40 hex digits is a commit on `main` at the
  branch's base (an ancestor of 7931762d) named by 8 characters.
privacy: no local or scratch path, no branch but the records' own, no
  email, no model identifier or session link, no token, and no person's
  name built from git or the owner's login, but in a pull request's
  reference, `<owner>/nova#<number>`, or the repository's own name.
pending: no "(pending)", "pending)" or "filled at execution", no
  `<CI_RUN>`, and no date placeholder `2026-12-..`.
files: exactly the ten record files differ from BASE: each of them is
  changed or untracked, and no other file is.
Prints what it found and `recchk: ok` or `recchk: FAILED`. A failing line
is named by its file, its line number and the rule, never by its text.
"""
import os
import re
import subprocess
import sys

BASE = os.environ.get("BASE71", "HEAD")
MAIN = "7931762d"
BRANCH = "claude/loving-archimedes-frtf5q-67b"
FILES = {"docs/adr/0071-the-error-index-and-its-link.md", "CHANGELOG.md", "CONTRIBUTING.md", "docs/stability.md",
         "docs/phase-6-plan.md", "nova-spec/00-MASTER-SPEC.md", "nova-spec/12-TYPESYSTEM.md",
         "docs/adr/0062-phase-6-scope.md", "docs/adr/0064-the-stability-promise.md", "docs/adr/0065-before-the-freeze.md"}
TRAILERS = {"Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>",
            "Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN"}
CLASSIFIED = {}
PLACEHOLDERS = r"<CI_RUN>|\(pending\)|pending\)|filled at execution" + ("" if os.environ.get("PLACEHOLDER_OK") else r"|2026-12-\.\.")
PULL = r"\b[\w.-]+/nova#\d+"
REPO = r"\b[\w.-]+/nova(?![\w-])"


def git(*a, check=True):
    r = subprocess.run(["git", *a], capture_output=True, text=True, encoding="utf-8", errors="replace")
    if check and r.returncode != 0:
        sys.exit(f"git {' '.join(a)}: {r.stderr.strip()}")
    return r.stdout


def added_lines():
    """(file, line number, text) of each line added since BASE."""
    out = []
    cur, n = None, 0
    for l in git("diff", "-U0", BASE).split("\n"):
        if l.startswith("+++ "):
            cur = l[6:] if l.startswith("+++ b/") else None
        elif l.startswith("@@"):
            n = int(re.match(r"@@ -\S+ \+(\d+)", l).group(1))
        elif l.startswith("+") and cur:
            out.append((cur, n, l[1:]))
            n += 1
    for f in git("ls-files", "--others", "--exclude-standard").split("\n"):
        if f:
            out += [(f, i, l) for i, l in enumerate(open(f, encoding="utf-8").read().split("\n"), 1)]
    return out


def names():
    found = set()
    for fmt in ("%an", "%ae", "%cn", "%ce"):
        for n in git("log", MAIN, f"--format={fmt}").split("\n"):
            n = n.strip()
            if n and n.lower() not in {"claude", "noreply@anthropic.com", "github", "noreply@github.com"}:
                found.add(n)
    for k in ("user.name", "user.email"):
        v = git("config", k, check=False).strip()
        if v and v.lower() not in {"claude", "noreply@anthropic.com"}:
            found.add(v)
    url = git("remote", "get-url", "origin", check=False).strip()
    m = re.search(r"[:/]([^/:]+)/nova(?:\.git)?$", url)
    if m:
        found.add(m.group(1))
    # The owner's login as the repository's URL in Cargo.toml has it.
    for l in open("Cargo.toml", encoding="utf-8"):
        m = re.match(r'repository\s*=\s*"https://github\.com/([^/"]+)/', l.strip())
        if m:
            found.add(m.group(1))
    return found


def main():
    lines = added_lines()
    for p in sys.argv[1:]:
        lines += [(p.rsplit("/", 1)[-1], i, l) for i, l in enumerate(open(p, encoding="utf-8").read().split("\n"), 1)
                  if l.strip() not in TRAILERS]
    bad = 0
    words = {}
    for f, n, l in lines:
        for m in re.finditer(r"(?<![0-9A-Za-z_])[0-9a-f]{7,40}(?![0-9A-Za-z_])", l):
            words.setdefault(m.group(0), set()).add((f, n))
    for w, at in sorted(words.items()):
        where = sorted(f"{f}:{n}" for f, n in at)
        if w in CLASSIFIED:
            print(f"hash {w[:8]}: {CLASSIFIED[w]}")
            continue
        full = git("rev-parse", "--verify", "--quiet", w + "^{commit}", check=False).strip()
        if full and len(w) == 8 and subprocess.run(["git", "merge-base", "--is-ancestor", full, MAIN]).returncode == 0:
            print(f"hash {w}: a commit on main ({git('log', '-1', '--format=%s', full).strip()[:50]})")
        else:
            print(f"FAIL hash {w} at {where}: not a commit on main by 8 characters, nor classified")
            bad += 1
    fam = "|".join(["op" + "us", "son" + "net", "hai" + "ku", "fa" + "ble"])
    scratch = os.environ.get("P", "/nonexistent")
    rules = [
        ("a local or scratch path", r"/(?:tmp|home)/|/root\b|/Users/|~/(?!\.cargo-deny\b)|(?<![\w$])\$P\b|scratch" + "pad"
         r"|\b(?:proto|split|exec|plan|r|s|env|fc|fix|ledger-?)6[4-9][abc]?\d?\b|\bproto67|\bs67a\b", re.I),
        ("a branch not the records'", r"(?<![\w/.-])(?:proto|split)/|\b[\w./-]+-ci\b", re.I),
        ("an email", r"[\w.+-]+@[\w-]+(?:\.[\w-]+)*\.[A-Za-z]{2,}\b", re.I),
        ("a model identifier or session link", r"\bclaude-(?:%s|instant|\d)|\b(?:%s)\b|claude\.ai/" % (fam, fam), re.I),
        ("a token", r"\b(?:ghp|gho|ghs|ghu|ghr|github_pat)_\w{8,}"
         r"|(?<![A-Za-z0-9])(?=[A-Za-z0-9]*[A-Z])(?=[A-Za-z0-9]*[a-z])(?=[A-Za-z0-9]*[0-9])[A-Za-z0-9]{20,}(?![A-Za-z0-9])", 0),
    ]
    people = names()
    branches = pulls = 0
    holders = []
    dated = 0
    for f, n, l in lines:
        for c in CLASSIFIED:
            l = l.replace(c, "")
        for b in re.findall(r"\bclaude/[\w./-]+", l):
            if b.rstrip(".,;)`") != BRANCH:
                print(f"FAIL {f}:{n}: a branch not the records'")
                bad += 1
            else:
                branches += 1
        for what, rx, flags in rules:
            if re.search(rx, l, flags):
                print(f"FAIL {f}:{n}: {what}")
                bad += 1
        if scratch in l:
            print(f"FAIL {f}:{n}: the scratch directory")
            bad += 1
        pulls += len(re.findall(PULL, l))
        bare = re.sub(REPO, "", re.sub(PULL, "", l))
        for name in people:
            if re.search(re.escape(name), bare, re.I):
                print(f"FAIL {f}:{n}: a person's name, address or the owner's login (built from git)")
                bad += 1
        dated += len(re.findall(r"2026-12-\.\.", l))
        if re.search(PLACEHOLDERS, l):
            holders.append(f"{f}:{n}")
    for f in holders:
        print(f"FAIL {f}: a pending figure or a date placeholder is left (ruling (u))")
        bad += 1
    changed = {l for l in git("diff", "--name-only", BASE).split("\n") if l}
    untracked = {l for l in git("ls-files", "--others", "--exclude-standard").split("\n") if l}
    extra = (changed | untracked) - FILES
    if extra:
        print(f"FAIL files: not records: {sorted(extra)}")
        bad += 1
    missing = FILES - (changed | untracked)
    if missing:
        print(f"FAIL files: records that do not differ: {sorted(missing)}")
        bad += 1
    print(f"recchk: {len(lines)} lines read, {len(words)} hex words, {branches} branch names (the records'), "
          f"{pulls} pull request references, {len(people)} names built, {len(holders)} pending, {dated} date placeholders; "
          f"files {sorted(changed | untracked)}")
    print("recchk: ok" if bad == 0 else f"recchk: FAILED ({bad})")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
NOVA_67B_EOF
```

  and `thai71.py`, the user's words in ADR 0071 against the spec's §11 and
  the main session's record (the split's, its Thai range written as its
  characters):

```sh
cat > "$P/exec67b/thai71.py" <<'NOVA_67B_EOF'
#!/usr/bin/env python3
"""thai71.py: ADR 0071's quotes of the user's words, byte for byte (6.7a's
thai70.py, its copy adapted; the Thai range written as its characters, as
thai70.py has it). Run from the repository's root; RECORD names
the main session's record of the user's answers.

The quotes' sources: the spec's §11 for L2 to L4, M1 to M7, E0091, Fix and
URL promise (each "**<label>**" then its quote) and its answer on the spec
("**On the spec:**" then its quote). In ADR 0071 each quote follows its
label, `**<label>**`, the approval "**On the spec:**": each must be there
once, the same bytes (whitespace read as one space, as a quote may break
across lines). Each quote must also be in RECORD, the same bytes, once
whitespace is read the same way. Every run of Thai in ADR 0071 must lie
inside one of those quotes or the intro's "(แนะนำ)". Prints a line a quote
and `thai: ok 14` or `thai: FAILED`."""
import os
import re
import sys

SPEC = "docs/superpowers/specs/2026-12-20-phase-6-7b-the-error-index-design.md"
ADR = "docs/adr/0071-the-error-index-and-its-link.md"
THAI = re.compile("[฀-๿]+")
spec = open(SPEC, encoding="utf-8").read()
record = re.sub(r"\s+", " ", open(os.environ["RECORD"], encoding="utf-8").read())
adr = open(ADR, encoding="utf-8").read()
sec = spec[spec.index("\n## 11. Decisions\n"):spec.index("\n## 12. Gate\n")]
QUOTE = r'\s+("[^"]*[฀-๿][^"]*")'


def one(text, lead, what):
    m = re.findall(re.escape(lead).replace(r"\ ", r"\s+") + QUOTE, text)
    if len(m) != 1:
        print(f"FAIL {what}: {len(m)} quotes after {lead!r} in its source")
        return None
    return re.sub(r"\s+", " ", m[0])


LABELS = ["L2", "L3", "L4"] + [f"M{n}" for n in range(1, 8)] + ["E0091", "Fix", "URL promise"]
sources = [(l, one(sec, f"**{l}**", l), re.escape(f"**{l}**") + " ") for l in LABELS]
sources += [("spec", one(sec, "**On the spec:**", "spec"), re.escape("**On the spec:**") + " ")]
bad, quotes = 0, []
flat = re.sub(r"\s+", " ", adr)
for label, q, lead in sources:
    if q is None:
        bad += 1
        continue
    quotes.append(q)
    found = len(re.findall(lead + re.escape(q), flat))
    inrec = record.count(q)
    ok = found == 1 and inrec >= 1
    bad += not ok
    print(f"{'ok' if ok else 'FAIL'} {label}: {len(q.encode('utf-8'))} bytes, in ADR 0071 {found} time(s), "
          f"in the record {inrec} time(s)")
spans = [(m.start(), m.end()) for q in quotes + ['"(แนะนำ)"'] for m in re.finditer(re.escape(q), flat)]
stray = [m.group(0) for m in THAI.finditer(flat) if not any(a < m.start() and m.end() < b for a, b in spans)]
if stray:
    print(f"FAIL Thai outside the quotes in ADR 0071: {len(stray)} runs")
    bad += 1
print(f"thai: ok {len(quotes)}" if not bad else f"thai: FAILED ({bad})")
sys.exit(1 if bad else 0)
NOVA_67B_EOF
```

  Then, each a command of its own: `bash -n "$P/exec67b/redate.sh"; echo
  "exit $?"` and `python3 -I -m py_compile "$P/exec67b/cites71.py"
  "$P/exec67b/recchk71.py" "$P/exec67b/thai71.py"; echo "exit $?"`, and
  `test -s "$P/s65-answers.md"; echo "exit $?"` (the record `thai71.py`
  reads). Expected: `exit 0` three times. This plan's draft ran the four
  on the split's last commit, its tree clean, on 2026-12-20: `redate: ok 8
  places, 6 history` (`--check 2026-12-..`) and `redate: FAILED` on a day,
  `cites: ok 10, paths 22`, `thai: ok 14` and, with the split's form
  (`BASE71=HEAD~1 PLACEHOLDER_OK=1` and the split's message), `recchk: 569
  lines read, ... 8 date placeholders` and `recchk: ok` (at `1c9f6fe8`, ADR
  0071 then 470 lines, among the 566 lines the records' diff added, and the
  message's three); without the
  placeholder allowance, `recchk: FAILED (8)`, the eight placeholders. On
  the split cut again (`c0574ae9`, 2026-12-21, decision 17) the main
  session ran them so: `recchk: ok`, `cites: ok 10, paths 23` (ADR 0071
  §9 now naming the smoke test's file), `thai: ok 14` and `redate: ok 8
  places, 6 history`; and on its third cut (`41979b36`, the same day,
  §13's four lines on the two routes rewritten) the same four lines and
  `diffrule: ok 101 files`.
- [ ] **Step 2: The records.** `patch_block t10-records` (the block below),
  then `git status --short`. Expected: nothing; nine ` M` lines and `??
  docs/adr/0071-the-error-index-and-its-link.md`.

<!-- patch t10-records -->
````diff
diff --git a/CHANGELOG.md b/CHANGELOG.md
index 33929fff..8fd51d84 100644
--- a/CHANGELOG.md
+++ b/CHANGELOG.md
@@ -141,6 +141,13 @@ changes yet.
 - **Every public item of the Rust library crates is documented,** and the
   build requires it: `missing_docs` is denied at each library's root, and
   CI checks the docs with rustdoc, warnings denied (6.7a, ADR 0070).
+- **The error index,** `docs/errors/`: a page for each code a diagnostic
+  carries, with its explanation, an example that gives it and the fix,
+  held by tests; 6.8 publishes it on the project site (6.7b, ADR 0071).
+- **Each diagnostic ends with a link to its code's page,** `see
+  https://sakeerin.github.io/nova/errors/E0010.html`, and the language
+  server sends it as `codeDescription`; the link answers once the site is
+  published (6.7b, ADR 0071).
 
 ### Changed
 
diff --git a/CONTRIBUTING.md b/CONTRIBUTING.md
index a924abd3..c75a953e 100644
--- a/CONTRIBUTING.md
+++ b/CONTRIBUTING.md
@@ -66,7 +66,13 @@ changes both compilers in the same pull request
 (docs/adr/0056-the-self-hosted-type-checker-and-the-full-hir-dump.md
 §16). Both type-check std, so a change to std must pass both. The other
 parts (the formatter, the language server, the WebAssembly backend, the
-package manager, `nova doc`) exist once.
+package manager, `nova doc`, and the renderer, with the link it adds to
+each diagnostic, which N does not print and the differential does not
+read) exist once.
+
+A new code needs its page in `docs/errors/` in the same pull request,
+with an example that gives it and a fix that compiles clean; a code no
+longer emitted keeps its page, marked retired (ADR 0071).
 
 ## The stability promise and its snapshots
 
diff --git a/docs/adr/0062-phase-6-scope.md b/docs/adr/0062-phase-6-scope.md
index 9825b066..4d91f7e4 100644
--- a/docs/adr/0062-phase-6-scope.md
+++ b/docs/adr/0062-phase-6-scope.md
@@ -166,6 +166,11 @@ on the page.
    the link and `std/dom`; 6.7c, the references. The lint is denied at
    each of the 22 libraries' roots, by L5, not through Clippy's `-D
    warnings` alone, and rustdoc checks the docs in CI.
+   **Amended 2026-12-.. (branch `claude/loving-archimedes-frtf5q-67b`, ADR
+   0071):** the plan's 6.7 is four pull requests, by the user's M1: 6.7b
+   is the error index, the link in each rendered diagnostic and the
+   language server's; `std/dom` moves to 6.7b2, before 6.7c, the
+   references.
 7. **The audit's in-repository gate is hardening** (P7): a threat model,
    the `unsafe` and dependency inventories, fuzz targets, a dependency
    check in CI and `SECURITY.md`. The external audit is the user's,
diff --git a/docs/adr/0064-the-stability-promise.md b/docs/adr/0064-the-stability-promise.md
index 85bb07c9..1332e69d 100644
--- a/docs/adr/0064-the-stability-promise.md
+++ b/docs/adr/0064-the-stability-promise.md
@@ -656,6 +656,11 @@ the TLS handshake with no request sent, and that case was then removed.
 - **6.7a's error index** keeps retired codes, marked retired, and puts
   `std/dom` on the site and in the snapshots; **6.7b's CLI reference**
   repeats the exit codes.
+  **Amended 2026-12-.. (branch `claude/loving-archimedes-frtf5q-67b`, ADR
+  0071):** 6.7 is four pull requests (ADR 0070, ADR 0071). The error index
+  is 6.7b's and is done: `docs/errors/`, a page per code, E0088's kept
+  and marked retired, as §2's rule asks. `std/dom` on the site and in the
+  snapshots is 6.7b2's; the CLI reference is 6.7c's.
 - **A raise of the minimum Rust version** is an ADR and a minor release
   (§7); an RFC, from `1.0.0`, takes the number 0002 or the next free one.
 
diff --git a/docs/adr/0065-before-the-freeze.md b/docs/adr/0065-before-the-freeze.md
index d9cf7769..b3b08dc1 100644
--- a/docs/adr/0065-before-the-freeze.md
+++ b/docs/adr/0065-before-the-freeze.md
@@ -531,6 +531,10 @@ inside std.
   blocks are a row of `docs/security/unsafe.md`, whose arguments point to
   §9 here.
 - **6.7a's error index** gains E0106 and E0107.
+  **Amended 2026-12-.. (branch `claude/loving-archimedes-frtf5q-67b`, ADR
+  0071):** it does, in 6.7b, which 6.7's split gave the index:
+  `docs/errors/E0106.md` and `docs/errors/E0107.md`, each with an example
+  that gives its code and a fix that compiles clean.
 - **std's bodies check alike in every program,** so the shared path
   serves all of them, and the guard ran about 11 s faster without the
   fallback (§12, the prototype's part 1); the Selfhost job's time, with
diff --git a/docs/adr/0071-the-error-index-and-its-link.md b/docs/adr/0071-the-error-index-and-its-link.md
new file mode 100644
index 00000000..6e1ece8a
--- /dev/null
+++ b/docs/adr/0071-the-error-index-and-its-link.md
@@ -0,0 +1,477 @@
+# ADR 0071 — The error index, and the link in each diagnostic
+
+## Status
+
+Accepted (2026-12-..). Branch `claude/loving-archimedes-frtf5q-67b`
+(`docs/superpowers/specs/2026-12-20-phase-6-7b-the-error-index-design.md`,
+which the user approved on 2026-12-20 with R1 to R22, as drafted; plan
+`docs/superpowers/plans/2026-12-20-phase-6-7b-the-error-index.md`), from
+`main` at `7931762d`, where 6.7a is merged (ADR 0070). It carries out the
+part of the plan's 6.7 that ADR 0070 §1 gave 6.7b and that the user's M1
+leaves it: the error index, `docs/errors/`, a page per code; the link
+each rendered diagnostic ends with; and the language server's
+`codeDescription`, the parts of the plan's gate item 3 that say "every
+code a diagnostic can carry has an error-index entry, and each rendered
+diagnostic its link, both held by tests" (`docs/phase-6-plan.md:56-57`).
+It records M1's split of 6.7 into four pull requests. There was no draft
+pull request, by the spec's R20; the figures here are local, measured in
+the prototype on one Linux machine on 2026-12-20, and name no CI run of
+this pull request: CI's figures come with the pull request (§13). It
+names `main`'s commits only.
+
+The user's decisions, quoted in the user's words, as the spec's §11
+quotes them; where an option's name ends "(แนะนำ)", "recommended", the
+words after it say what was chosen:
+- **From 6.7's brainstorm of 2026-12-19,** recorded in ADR 0070 as
+  6.7b's: **L2** "หน้าละ code (แนะนำ)" ("a page per code"): the link is
+  `https://sakeerin.github.io/nova/errors/E0001.html`, its source
+  `docs/errors/E0001.md`. **L3** "ไม่ใส่ใน 1.0 (แนะนำ)" ("not in 1.0"): no
+  `nova explain` in 1.0. **L4** "Renderer เติมเองจาก code (แนะนำ)" ("the
+  renderer adds it from the code"): the renderer adds the link from the
+  diagnostic's code, not a note at each site.
+- **From 6.7b's brainstorm of 2026-12-20:** **M1** "แยก std/dom เป็น
+  6.7b2 (แนะนำ)" ("split `std/dom` off as 6.7b2"): 6.7b is the error index,
+  the renderer's link and the language server's `codeDescription`;
+  `std/dom` moves to a fourth pull request, 6.7b2, after 6.7b; 6.7c stays
+  the references (§1). **M2** "บรรทัดสุดท้าย 'see <url>' (แนะนำ)" ("the
+  last line, `see <url>`"): the link is the last note, after every note
+  and every fix's `help:` line; a diagnostic whose code is empty gets no
+  link (§7). **M3** "แสดงลิงก์ด้วย (แนะนำ)" ("show the link too"): the
+  playground prints the link, through the same renderer (§8). **M4**
+  "block ชนิดใหม่ใน nova-doc (แนะนำ)" ("a new kind of block in
+  nova-doc"): a code block kind for an example that must fail with a
+  given code, which `classify` knows and `nova test --doc` neither runs
+  nor warns about (§3). **M5** "75 code ที่ใช้อยู่ + E0088 retired
+  (แนะนำ)" ("the 75 codes in use, and E0088 retired"): a page per emitted
+  code and E0088's, marked retired; none for the five catalog-only codes
+  (§2). **M6** "6.8 (แนะนำ)": 6.7b writes the Markdown and its tests;
+  6.8's site builder renders `errors/<CODE>.html` (§2). **M7** "S0
+  อย่างเดียว (แนะนำ)" ("S0 alone"): the examples are compiled by the Rust
+  compiler alone; none becomes a differential case (§4). **E0091**
+  "หน้าไม่มีตัวอย่างที่ test (แนะนำ)" ("a page with no tested example")
+  (§6). **Fix** "test ว่า compile ผ่าน (แนะนำ)" ("test that it
+  compiles"): each page's fixed example is compiled too (§5). **URL
+  promise** "ไม่ promise แต่บันทึกเจตนา (แนะนำ)" ("not promised, but the
+  intent recorded") (§11).
+- **On the spec:** "อนุมัติครับ", with R1 to R22 as drafted.
+
+The prototype was built in three parts on one Linux machine, on a local
+branch from the spec's commit, never pushed, offline: part 1 the code,
+the tests and 14 pages, with the rendered shapes, the language server's
+JSON and the timing; part 2 the other 62 pages; part 3 the inventory's
+last form, the mutants, the run with the network cut, the suite and
+these records.
+
+## Context
+
+The plan's 6.7 (`docs/phase-6-plan.md:808-864`), as ADR 0070 §1 amended
+it, was three pull requests; its 6.7b held "the error index
+(`docs/errors/`, name per spec), an entry per code with its title,
+explanation, example and fix; the link in each rendered diagnostic and
+the language server's, from one base address" and `std/dom` in std's
+documentation. Decision 6 (`docs/phase-6-plan.md:334-337`) holds the
+index "by tests that every emitted code has an entry whose example gives
+it, and that each rendered diagnostic and the language server's
+`codeDescription` link to it". `docs/stability.md:80-89` already said a
+retired code's entry "the error index keeps, marked retired", for an
+index that did not exist. The master spec's §5.3
+(`nova-spec/00-MASTER-SPEC.md:1112-1120`) asks each error for a code, a
+title, a span, an explanation, a suggestion and a "Link to docs"; the
+type system's catalog (`nova-spec/12-TYPESYSTEM.md:289-324`) was a
+sample of 30 rows, five of them codes never emitted, and promised a
+`nova-diagnostics::messages` module never written. At `7931762d`, 75
+codes were emitted outside test code: 55 E, 1 L, 17 M and 2 P, seven of
+them warnings.
+
+## Decision
+
+### 1. 6.7 in four pull requests (M1)
+
+In order: **6.7a**, Rust's `missing_docs` and rustdoc in CI, merged (ADR
+0070); **6.7b**, this record: the error index, the link in each rendered
+diagnostic and the language server's `codeDescription`; **6.7b2**,
+`std/dom` in std's documentation: its examples built for WASM, its page
+on std's site, its outline snapshot, the two READMEs' "Web" lines, and
+ADR 0047's and ADR 0064's notes; **6.7c**, the references. Gate item 3's
+"std's documentation tests cover every public module, `std/dom`
+included" (`docs/phase-6-plan.md:54-55`) is 6.7b2's. ADR 0070 §1's
+6.7b is amended by this record; 6.7b2 and 6.7c each have a spec of their
+own, on the user's word.
+
+### 2. The pages (L2, M5, M6)
+
+`docs/errors/<CODE>.md` for each of the 75 emitted codes, and for E0088:
+76 pages, and `docs/errors/README.md`, the index page, a table of every
+page in code order with its title (GitHub shows a directory's README
+under its listing; 6.8 renders it as `errors/index.html`). Nothing else
+is in the directory. A page, in English, is: the title line `# <CODE>:
+<Title>`, the title one line in sentence case, naming the family of
+messages for an umbrella code (E0010, E0014, E0016, E0900, L0001,
+P0001); a status paragraph beginning `**Error.**`, `**Warning.**` or
+`**Retired.**` (a warning's says the program still builds); the
+explanation, one to four paragraphs and lists, linking other pages
+relatively; `## Example`, the failing example; `## Fix`, prose and the
+fixed example. No other heading, no copy of a rendered diagnostic (its
+words are not promised), no Nova or TOML block that is not an example.
+
+**E0088, retired** (M5): an `async fn` the compiler could not yet lower,
+given during Phase 2.3a and replaced by the state-machine transform in
+the same phase; no local release tag's sources hold it. Its page says
+so, with no example, and keeps the number used. **The five catalog-only
+codes,** E0003, E0030, E0031, E0040 and E0050, were never emitted by any
+release and have no page; the catalog says so (§12).
+
+6.8's site builder renders each `<CODE>.md` to `errors/<CODE>.html`, a
+link to `X.md` becoming `X.html` (M6). Until 6.8 deploys the site, the
+printed links answer nothing; meanwhile the pages are read in the
+repository.
+
+### 3. The example block (M4, R7)
+
+`nova-doc`'s public `Block` gains `Example(Example)`: a block whose first
+word is `nova` or `toml` and a later word `fixed` or `error=CODE`, and,
+for `nova`, no `ignore` (which keeps its precedence). `Example` holds
+`nova` (else TOML), `error` (the code the example must give; `None` for
+a fix), `file` (`file=PATH`, relative to the example's root) and `words`,
+the rest in order, which the index's test reads. A TOML block without one
+of those words stays `Other`. `is_nova` is the example's language. `nova
+test --doc` takes `Block::Test` alone, so an example in a doc comment is
+neither run nor warned about; the site highlights a Nova example as any
+Nova block. Held by `blocks_are_classified_by_their_first_word`'s new
+cases, `an_example_reads_its_expectation_file_and_words` and
+`an_error_example_block_is_neither_run_nor_warned`.
+
+### 4. The routes and the local index (M7, R9, R21)
+
+`every_example_gives_its_code_and_every_fix_none`, in the new
+`crates/nova-cli/tests/errors.rs`, compiles each page's failing and
+fixed example with the Rust compiler alone, each in a fresh directory
+under the system's temporary directory. In process where `nova_driver`
+allows: `analyze_program` with `Options::default()`, or `tests: true`
+under the `test` word (E0084, E0085), on a loose program or a project
+read offline. By the binary where it does not: `target=wasm`, `nova
+check --target wasm` (E0090; E0092's fix); `run`, `nova run` (E0902);
+`package`, `nova package` (M0017); `index`, `nova check` in the root,
+which syncs with the test's local index (M0014, M0015, M0016; M0005's
+fix). Every binary run sets `NOVA_INDEX` to a local index the test makes
+once per run, `geom` 1.0.0 with an empty library published by `nova
+publish`, and `NOVA_HOME` to a fresh directory, so no example reaches the
+default index. A failing example passes when it gives at least one
+diagnostic, each with exactly the page's code and the page's severity,
+and an error's binary exits non-zero; a fix passes when it gives no
+diagnostic at all and the binary exits 0 (R10). The examples run on
+`std::thread::scope` threads, as many as the machine has, and every
+failure is reported, page by page (R19). No example is a differential
+case (M7).
+
+### 5. The fixes (Fix)
+
+Every page with an example has a fixed example, tested as above: stricter
+than the decision's "no error, and not the page's code", by R10, so that
+a fix does not carry a warning the reader would copy. Where the fix is a
+command (M0005: a command that fetches; M0016: a lock written again), the
+prose says so, and the blocks are the project after it, checked by the
+route that runs that command.
+
+### 6. E0091 (its decision)
+
+No source gives E0091 today: std for WASM has every runtime function a
+program can reach (`crates/nova-mir/tests/lower_tests.rs:1976-1994`
+removes one by hand). Its page explains when it would arise, that seeing
+it means a bug in `nova` or a change to std, and, under `## Fix` alone,
+to report it. `errors.rs`'s `NO_EXAMPLE` holds E0091 with that reason;
+the shape test allows on it only a page that is not retired and holds no
+example block, and, since the prototype's part 3, only a code that has a
+page (§10). `a_runtime_function_wasm_lacks_is_e0091` keeps holding the
+code itself.
+
+### 7. The link (L4, M2, R2, R3)
+
+`nova-diagnostics` has one `pub const ERROR_INDEX`,
+`https://sakeerin.github.io/nova/errors/`, and one `pub fn code_url`,
+`Some` of `<ERROR_INDEX><CODE>.html`, `None` for an empty code; their
+docs hold the address in backticks, for rustdoc's `bare_urls`. The
+renderer's shared `notes` ends with `see <url>`, after every note and
+every fix's `help:` line, so `emit_all` and `render_to_string` both
+print it, at the note gutter: with labels and no notes, codespan adds
+its border `│` and the link, two lines; with notes or fixes, one line;
+with no label, ` = see …` straight after the header. An empty code gets
+no link and no border (R3; no site emits one). The two renderer bodies
+stay as they were (R4). No `NOVA_` override (R2). Every command prints
+it, `nova dev`'s forwarded errors and `nova fmt`'s internal-error text
+included. Held by `a_code_s_url_is_its_page_on_the_site` (the address
+written out), `the_renderer_ends_each_diagnostic_with_its_link` (the
+four shapes' exact text), `a_diagnostic_with_no_code_has_no_link`, the
+help test's `see` after `help:`, `check_reports_type_errors_with_code`
+(`emit_all` through the binary), `doc_test.rs`'s exact stderr, and, in
+the examples test, each rendered diagnostic's last note line on all 148
+examples (R11).
+
+### 8. The playground (M3)
+
+The playground renders through `render_to_string`, so its text gains the
+link; `tools/playground/examples/type_error.txt` gains the border and the
+link line, 9 lines, and its three comparisons (`the_same_as_nova_driver.rs`,
+`tests/playground/node.mjs`, `tests/browser/playground.mjs`) read the one
+file. The page shows the address as text.
+
+### 9. The language server (R5)
+
+One helper, `convert::code_description`, gives `codeDescription.href`,
+the same address, by `crate::uri::parse`, `None` for an empty code, no
+`unwrap()`; both constructors use it, `diagnostics_for` (the published
+list) and `lsp_diagnostic` (the copy a quick fix names), so a client
+matching the two sees the same fields. No capability check: the server
+reads none for diagnostics and sends `relatedInformation` and `tags`
+unconditionally already. A published diagnostic reads `{"code": "E0002",
+"codeDescription": {"href":
+"https://sakeerin.github.io/nova/errors/E0002.html"}, …}`. Held by
+`both_constructors_link_the_code_s_page`, `lsp.rs`'s `codes`, which
+every diagnostics test calls, and `lsp_fixes.rs`. The VS Code
+extension's smoke test (`tools/vscode-nova/test/suite/smoke.test.ts`)
+holds it in the editor: vscode-languageclient turns a code with a
+`codeDescription` into `{ value, target }`, the code shown as a link, so
+the test reads E0010's value and its page.
+
+### 10. The inventory (R12, R13)
+
+`every_emitted_code_has_a_page_and_every_page_a_code`, in
+`crates/nova-cli/tests/security.rs` beside 6.6's and 6.7a's scans, on
+their readers: `lexed` also returns each string literal's span. It
+reads every `.rs` file under `crates/*/src`, test files and test code
+aside as the `unsafe` scan finds them, and keeps each plain or raw
+string literal outside comments whose text is exactly a code, `[EMPLW]`
+and four digits; each code keeps its first file and line. **Rule 1:**
+every scanned code has a page ("E0108 is emitted at <file>:<line> but
+docs/errors/E0108.md is missing"). **Rule 2:** a page that is not
+retired names a scanned code; a retired page names none. Retired is the
+page's status line, not a list in Rust (R13), so a code that stops being
+emitted fails rule 2 until its page says retired, which is
+`docs/stability.md`'s rule held. The plan lands the test before the pages
+with `NOT_YET`, the codes whose pages were still to come, each pages'
+commit shortening it and the last removing it, as 6.7a's. N is not
+scanned: its codes are the Rust compiler's, and a code only N gave would
+fail the differential first. **Heuristic:** a code built at run time
+would escape the scan; none is. Its unit:
+`the_code_scan_reads_literals_outside_comments_and_tests`.
+
+`every_page_has_its_title_status_and_sections`, in `errors.rs`, holds
+§2's shape: the title line, the status, the headings, the blocks (an
+example, or another language; no plain `nova` block, no `ignore`, no
+hidden line, a TOML example names its file, a `file=` a relative path to
+a `.nova` file, a `nova.toml` or a `nova.lock`, every word a route word,
+an `error=` the page's code), every relative link naming a page, the
+index's table one row per page in code order with its title, and
+`NO_EXAMPLE`'s rules (§6). The prototype's part 3 found that a code on
+`NO_EXAMPLE` with no page passed once `NOT_YET` was gone (a probe beyond
+the spec's mutants, §12), and closed it: such a code is a problem of the
+shape test.
+
+### 11. N, `CONTRIBUTING.md`, and the address not promised (R15, URL promise)
+
+N is untouched: the link is the renderer's, which N does not have; N
+prints the header and loci alone, and the differential's
+`extracted_stderr` drops the border and the `see` lines, so it stays
+equal. `CONTRIBUTING.md` names the renderer and its link among what
+exists once, and says a new code needs its page in the same pull
+request, a code no longer emitted keeping its page, marked retired.
+
+`docs/stability.md` says what the index is: a page per code, a retired
+code's kept and marked retired; and puts "the link to the error index
+each diagnostic ends with" among the words for people outside the
+promise. The address is not promised. The intent is recorded here: once
+6.8 deploys the site, `errors/<CODE>.html` does not move, since every
+binary from this pull request on prints it for as long as it is used.
+
+### 12. Departures
+
+From the plan and from the spec, each the user's or the main session's
+ruling:
+1. **Four pull requests, not three** (M1, §1): `std/dom` leaves 6.7b for
+   6.7b2, with gate item 3's `std/dom` part; ADR 0070 §1 and the plan's
+   6.7a amendment are amended.
+2. **The index is Markdown in 6.7b, pages in 6.8** (M6): until 6.8's
+   deploy, the printed links answer nothing.
+3. **One exception to "every emitted code has an entry whose example
+   gives it"** (decision 6): E0091 (§6).
+4. **The five catalog-only codes get no page** (M5), and the catalog is
+   amended (`nova-spec/12-TYPESYSTEM.md`); E0088, in no tagged release,
+   gets a retired page. Its status line names the release it preceded,
+   v0.2.0-alpha.1, where the spec had "before any tagged release": v0.1.0
+   predates Phase 2.3a.
+5. **Each fix is a tested example too** (Fix), beyond decision 6.
+6. **A new kind of block in `nova-doc`'s public `Block`** (M4).
+7. **The playground prints the link** (M3).
+8. **The master spec's §5.3 and the catalog's `nova-diagnostics::messages`**
+   are met by the pages, not by a module or the terminal: the terminal
+   shows the code, title, span and caret, notes, fixes and the link; the
+   page the explanation, the example and the fix.
+9. **`CONTRIBUTING.md`'s rule names the renderer** (R15).
+10. **The index's URLs are not promised** (URL promise); §11 records the
+    intent never to move them.
+11. **M0016's failing example runs by the binary** (the `index` route),
+    not in process as the spec's table had it: in process an unreadable
+    lock leaves its registry dependency unfound, so it gives M0016 and
+    M0005; `nova check` reads the lock first and stops at M0016 alone.
+    So 134 examples run in process and 14 by the binary, where the spec
+    estimated 135 and 13.
+12. **`check_reports_type_errors_with_code` looks for ` see <url>`,**
+    not `= see <url>`: that test does not turn colour off, and `emit_all`
+    colours the `=` where the terminal allows.
+13. **The shape test** reads the fences' info strings itself as well, to
+    refuse a plain `toml` block (`Other` to `classify`), and refuses any
+    heading but the title and the two `##`; `NO_EXAMPLE`'s rules are in
+    it, where the spec put the exception under the examples test; and it
+    refuses a code on `NO_EXAMPLE` with no page (§10). The index page
+    names `docs/stability.md` in backticks, not as a link, since the
+    pages link only pages.
+14. **Sizes** beyond the spec's estimates (§13): `errors.rs`, the
+    inventory, and the pages.
+
+### 13. The figures
+
+All local, on one Linux machine with four CPUs, stable Rust, debug
+builds; CI's figures, Windows' and macOS's among them, come with the
+pull request:
+- **The pages:** 76, of which 56 E (55 emitted and E0088), 1 L, 17 M
+  and 2 P; 68 errors, 7 warnings (E0021, E0102 to E0106, M0006) and 1
+  retired. 4,113 lines of Markdown, 54 a page on average, where the
+  spec estimated 25 to 40 (multi-file and manifest examples, M0001 to
+  M0017 the longest); `README.md` 100.
+- **The examples:** 231 blocks in 148 examples on 74 pages (all but
+  E0088 and E0091): 134 in process, 4 of them under `test`, and 14 by the
+  binary: 3 `target=wasm`, 2 `run`, 7 `index`, 2 `package`; one `nova
+  publish` for the local index. Every failing example gives its code
+  alone, at its severity; every fix gives nothing. By the binary once,
+  the in-process examples gave the same codes, but
+  M0005's failing example, which `nova check` fetches past (the page
+  says the language server shows it). That check covers part 1's 14
+  pages; the other 62 were written against the binary and then passed
+  the test in process. The routes agree on every in-process example but
+  M0005's failing one; M0016's runs by the binary, as in process it
+  gives M0005 too; the 14 binary examples are the binary's alone.
+- **Time:** the examples test, threaded, 3.24 s to 3.26 s, median
+  3.25 s, in three runs; on one CPU, 12.16 s to 12.24 s, median 12.21 s;
+  the whole `errors` binary 3.29 s.
+- **The rendered link:** the four shapes by `render_to_string` matched
+  the spec's projection exactly, and `emit_all`'s by the binary with
+  colour off.
+- **The suite,** in three runs (`--lib --bins`, `--doc`, and the
+  integration tests by three globs): 3,022 passed, 1 failed, 9 ignored,
+  in 120 binaries and doc-test sets, against 3,012, 1 and 9 in 119 at
+  6.7a: ten tests and one binary (`errors`) more, the spec's count. The
+  one failure, on this machine alone, is an IPv6 test, red at the base
+  too. `selfhost.rs`: 73 passed, 3 ignored.
+- **fmt, both Clippy commands, rustdoc under `-D warnings`, `nova fmt
+  --check` over `std`, `examples` and `selfhost`, and Rust 1.78's check
+  of the workspace under `-D warnings`:** clean. The playground for
+  wasm32 and its wasm32 Clippy: clean; its module 2,370,983 bytes raw,
+  733,800 gzipped (wasm-opt not run), against the 5,000,000 limit;
+  `node tests/playground/node.mjs` passed on the new `type_error.txt`,
+  and `tests/browser/playground.mjs` too, with the machine's Playwright
+  and Chromium rather than CI's pinned version. 1.78 has no wasm32 target here, so
+  the MSRV job's playground check is CI's alone. `Cargo.lock` unchanged.
+- **No network:** the `errors` binary passed with the network cut (a
+  network namespace holding only an unconfigured loopback, a connect to
+  a documentation address failing at once).
+- **The size,** from `7931762d`, `docs/superpowers` aside: the Rust and
+  the test texts add 1,281 lines and remove 18: the link and its units
+  131 and 2 (the spec: 80 to 120), the block kind and its units 137 and
+  5 (80 to 120), the doc-test integration test 25 (25 to 40), the
+  language server and its tests 78 and 1 (50 to 80), the inventory and
+  its unit 180 and 10 (120 to 200), `errors.rs` 730 (400 to 600 for its
+  two tests). The pages by the plan's five groups: E0001 to E0022, 13
+  pages, 677 lines; E0060 to E0089, 21, 1,029; E0090 to E0107, 18, 908;
+  E0403 to P0002, 7, 367; M0001 to M0017, 17, 1,132; `README.md` 100.
+  These records: this ADR, 470 lines (the spec: 250 to 400); the notes,
+  `docs/stability.md`, `CONTRIBUTING.md`, the catalog and the CHANGELOG,
+  91 lines added and 2 removed (60 to 100).
+
+### 14. The mutants
+
+Each run once in the prototype's part 3 by a script that applies it,
+runs the check named, and restores the tree, clean after each; each red
+as expected, naming what it should:
+- **The inventory:** E0010's page removed (rule 1, and the index's row
+  naming no page); `Diagnostic::error("E0108", "x")` in a non-test
+  function of `nova-typeck` (rule 1, naming its file and line; the crate
+  still builds); E0012's page renamed E0112, its title left (rule 1 for
+  E0012, rule 2 for E0112, and the shape test's title line); E0010's
+  page marked retired (rule 2); E0010 left on `NOT_YET` after its page,
+  in the plan's form of the test (the stale-list check).
+- **The examples:** E0012's failing block given E0010's program; E0010's
+  fix given `let s: String = 1`; E0103's fix keeping `n * 2` as a
+  statement (a warning in a fix); E0021's page, a warning, saying
+  `**Error.**`; E0084's failing block without `test`.
+- **The link:** `notes` without its last `chain` (the units, `doc_test.rs`,
+  `the_same_as_nova_driver.rs`, `node.mjs` on the playground built for
+  wasm32, `run_tests.rs` and the examples' link check); `code_url`
+  returning `Some` for an empty code; the two `chain`s swapped; the
+  address changed to `http://`, and to `/nova/error/`; a bare `https://`
+  address in `code_url`'s doc (red under `RUSTDOCFLAGS=-D warnings`, a
+  warning without it).
+- **The language server:** `codeDescription` dropped from
+  `lsp_diagnostic` (the unit, `lsp_fixes.rs`), and from
+  `diagnostics_for` (the unit, `lsp.rs`'s `codes`).
+- **The block kind:** `error=` read as an unknown word (the `classify`
+  units, the doc-test integration test, and the shape test, which finds
+  a plain `nova` block on every page).
+- **The shape:** a row missing from the index, and two rows out of
+  order; a `file=../x.nova`; a hidden line in an example; a plain `nova`
+  block in an explanation.
+- **E0091:** its page given an example block (the shape test's
+  exception rules; the examples test, which skips it, still green);
+  E0010 put on `NO_EXAMPLE`.
+- **A probe beyond the spec's list:** a code with no page, E0999, on
+  `NO_EXAMPLE`: green at first, red since §10's fix.
+- **A binary route without `NOVA_INDEX`** (the spec's mutant 21): no
+  check names it, and with the network up it would reach the default
+  index, so it was run once with the network cut alone: the examples
+  test failed on seven of the nine examples of the `index` and `package`
+  routes, each "cannot reach the index at" the default address; the
+  shape test passed. It stays uncaught by a check, held by
+  the review: every binary run sets `NOVA_INDEX` and `NOVA_HOME`.
+
+26 mutants of the spec's twenty, its 10, 11, 14 and 17 in parts, and the
+probe; mutant 21 as above. A page whose prose is wrong is the review's
+alone (R18): the tests hold its examples, not its words.
+
+### 15. The rule
+
+Every code a diagnostic carries has a page in `docs/errors/`, with an
+example that gives it and a fix that compiles clean, both compiled by the
+Rust compiler in the Test job; a code no longer emitted keeps its page,
+marked retired; E0091 alone has no example. Every rendered diagnostic
+with a code ends with `see <url>`, its code's page, and the language
+server sends the same address as `codeDescription`. The records name
+`main`'s commits only, by 8 characters, and pull request numbers; no
+local path, no person's name or email, no model identifier.
+
+## Consequences
+
+- **Every binary from this pull request prints an address that answers
+  nothing until 6.8 deploys the site,** and none ever if Pages is not
+  turned on; the CHANGELOG says so, and the pages are in the repository
+  meanwhile.
+- **A new code needs its page** in the same pull request, with an
+  example and a fix the test compiles; `CONTRIBUTING.md` says so.
+- **Every diagnostic's text gains one or two lines,** on every command
+  and in the playground; a tool reading `nova`'s output for people sees
+  them (no output is meant for machines yet).
+- **A page can still be wrong:** the review reads every page once, and
+  later a page rots as a doc comment does.
+- **6.7b2, 6.7c and 6.8 follow,** each on the user's word.
+
+## References
+
+- Spec: `docs/superpowers/specs/2026-12-20-phase-6-7b-the-error-index-design.md`
+- Plan: `docs/superpowers/plans/2026-12-20-phase-6-7b-the-error-index.md`
+- `docs/phase-6-plan.md` §4's 6.7 and 6.8, gate item 3, §3 decisions 6
+  and 8
+- `docs/errors/`, `docs/stability.md`, `CONTRIBUTING.md`,
+  `nova-spec/00-MASTER-SPEC.md` §5.3, `nova-spec/12-TYPESYSTEM.md` §8
+- `crates/nova-diagnostics/src/lib.rs`, `crates/nova-diagnostics/src/render.rs`,
+  `crates/nova-doc/src/markdown.rs`, `crates/nova-lsp/src/convert.rs`,
+  `crates/nova-cli/tests/errors.rs`, `crates/nova-cli/tests/security.rs`
+- ADRs 0047 (std's documentation), 0062 (decision 6), 0064 (the stability
+  promise), 0065 (E0106 and E0107), 0070 (6.7 in three, now four)
diff --git a/docs/phase-6-plan.md b/docs/phase-6-plan.md
index ee9ef738..092d9799 100644
--- a/docs/phase-6-plan.md
+++ b/docs/phase-6-plan.md
@@ -863,6 +863,39 @@ code, tests and CI add 1,312 lines and remove 138, within this entry's
 measured in the prototype on Linux on 2026-12-19. This plan's
 `path:line`s stay `4fe11d55`'s.
 
+**Amended 2026-12-.. (6.7b, branch `claude/loving-archimedes-frtf5q-67b`,
+ADR 0071; spec
+`docs/superpowers/specs/2026-12-20-phase-6-7b-the-error-index-design.md`):**
+6.7 is four pull requests, in order, by the user's M1 of 2026-12-20,
+where the amendment above has three: **6.7a**, as above; **6.7b**, the
+error index, the link in each rendered diagnostic and the language
+server's `codeDescription`; **6.7b2**, `std/dom` in std's documentation:
+its examples built for WASM, its page on std's site, its outline
+snapshot, the two READMEs' "Web" lines, and ADR 0047's and ADR 0064's
+notes; **6.7c**, the references. Gate item 3's "std's documentation
+tests cover every public module, `std/dom` included" (`:54-55`) is
+6.7b2's. Decision 6's index part (`:334-337`) is 6.7b's, with one
+exception, E0091, which no program can give today and whose page has no
+tested example (the user's decision E0091); each page's fix is tested
+too. 6.8 renders `docs/errors/`, each `<CODE>.md` at
+`errors/<CODE>.html` and `README.md` at `errors/index.html` (M6); the
+address is not promised, and ADR 0071 records the intent never to move
+it once deployed.
+
+6.7b is done, on L2 to L4 and M2 to M7: `docs/errors/`, a page for each
+of the 75 codes a diagnostic carries and E0088's, marked retired, with
+an index page; each page's failing example gives its code alone and its
+fix nothing, 148 examples compiled by the Rust compiler in the Test job,
+E0091 the one page without one; a new block kind in `nova-doc` for them;
+`see <url>` as the last note of every rendered diagnostic with a code,
+the playground's included; `codeDescription` in the language server;
+`every_emitted_code_has_a_page_and_every_page_a_code` holding that every
+code emitted outside tests has a page and every page's code is emitted
+or retired. The Rust and the test texts add 1,281 lines and remove 18,
+within this entry's 1,000 to 2,000, with 4,213 lines of pages; ADR 0071
+records the departures and the figures, each measured in the prototype
+on Linux on 2026-12-20. This plan's `path:line`s stay `4fe11d55`'s.
+
 ### 6.8 — The book, and the site on GitHub Pages
 - **Goal:** the tutorial site, hosting the docs and the playground.
 - **Deliverables:** `nova-doc` renders a book from
diff --git a/docs/stability.md b/docs/stability.md
index 8c260a87..5a192a1a 100644
--- a/docs/stability.md
+++ b/docs/stability.md
@@ -58,7 +58,8 @@ panics, is a bug to report.
 - **`nova parse`,** a command for debugging, though `--help` lists it:
   its output and flags may change in any release.
 - **The words of output meant for people:** diagnostics' messages,
-  labels, notes and suggestions, and their order; `nova test`'s report;
+  labels, notes and suggestions, and their order; the link to the error
+  index each diagnostic ends with; `nova test`'s report;
   progress lines; the prose of `--help`. A diagnostic's code is promised
   as below. No output is meant for machines yet; the RFC that adds one
   will make its format part of the promise.
@@ -88,6 +89,9 @@ error index keeps, marked retired. Which code a given program gets is not
 promised: a fix may give it another code, or none. A warning does not
 become an error, except as an exception (below).
 
+The error index, `docs/errors/`, has a page per code, a retired code's
+kept and marked retired.
+
 ## Semantic versioning
 
 From `1.0.0`, every release follows [semantic
diff --git a/nova-spec/00-MASTER-SPEC.md b/nova-spec/00-MASTER-SPEC.md
index 0103eef0..72bddb25 100644
--- a/nova-spec/00-MASTER-SPEC.md
+++ b/nova-spec/00-MASTER-SPEC.md
@@ -1059,6 +1059,18 @@ of the Rust library crates has a doc comment, `missing_docs` denied at
 each library's root and held by a test, and CI checks the docs with
 rustdoc, warnings denied.
 
+**Amended 2026-12-.. (branch `claude/loving-archimedes-frtf5q-67b`, ADR
+0071):** the plan's 6.7 is four pull requests
+(`docs/superpowers/specs/2026-12-20-phase-6-7b-the-error-index-design.md`):
+6.7a and 6.7c as above; 6.7b, the error index and each diagnostic's
+link; 6.7b2, `std/dom` in std's documentation. 6.7b does the error
+index's part of the plan's documentation gate: `docs/errors/` has a page
+for every code a diagnostic carries, with an example that gives it and
+a fix that compiles clean, held by tests, E0091 the one page without an
+example; every rendered diagnostic with a code ends with a link to its
+page, and the language server sends the same address as
+`codeDescription`.
+
 ---
 
 ## 4. Files in This Spec Bundle
@@ -1118,6 +1130,12 @@ This master file references these companions. Read them in order during implemen
   - Suggestion / fix-it (if applicable)
   - Link to docs
 - Implement via `nova-diagnostics` crate using `codespan-reporting` + custom renderer
+- **Amended 2026-12-.. (branch `claude/loving-archimedes-frtf5q-67b`, ADR
+  0071):** the "Link to docs" is the last note a diagnostic prints, `see
+  <url>`, its code's page in the error index, `docs/errors/<CODE>.md`
+  (published by 6.8 at `errors/<CODE>.html`); the explanation and the
+  fix are on the page, and the terminal shows the code, the title, the
+  span and caret, the notes, the fixes and the link.
 
 ### 5.4 Commits
 - Conventional commits: `feat:`, `fix:`, `chore:`, `docs:`, `refactor:`, `test:`
diff --git a/nova-spec/12-TYPESYSTEM.md b/nova-spec/12-TYPESYSTEM.md
index 4e73e886..e5587b62 100644
--- a/nova-spec/12-TYPESYSTEM.md
+++ b/nova-spec/12-TYPESYSTEM.md
@@ -474,6 +474,18 @@ of std's calls ambiguous, E0015 inside std before, nor takes it over;
 the checks between impls (coherence, E0074, E0105), monomorphisation and
 the normalisation of projections still see every impl.
 
+**Amended 2026-12-.. (branch `claude/loving-archimedes-frtf5q-67b`, ADR
+0071):** the full list is the error index, `docs/errors/`
+(`docs/superpowers/specs/2026-12-20-phase-6-7b-the-error-index-design.md`
+§3.1): a page for each of the 75 codes a diagnostic carries, with its
+title, its explanation, an example that gives it and the fix, and
+E0088's, marked retired; `docs/errors/README.md` lists them. The
+`nova-diagnostics::messages` module this section names was never
+written; the pages hold what it would have, and each rendered diagnostic
+ends with a link to its code's page. E0003, E0030, E0031, E0040 and
+E0050 in the table above were never emitted by any release, so they
+have no page.
+
 ---
 
 ## 9. Examples — Test Cases
````

- [ ] **Step 3: The day** (decision 27). `bash "$P/exec67b/redate.sh"
  "$(date -u +%F)"`. Expected, `DAY` the commit's UTC day:

  ```
  redate: ADR 0071's Status (docs/adr/0071-the-error-index-and-its-link.md): DAY
  redate: the plan's 6.7b note (docs/phase-6-plan.md): DAY
  redate: the notes in nova-spec/00-MASTER-SPEC.md (nova-spec/00-MASTER-SPEC.md): DAY, DAY
  redate: the note in nova-spec/12-TYPESYSTEM.md (nova-spec/12-TYPESYSTEM.md): DAY
  redate: the note in docs/adr/0062-phase-6-scope.md (docs/adr/0062-phase-6-scope.md): DAY
  redate: the note in docs/adr/0064-the-stability-promise.md (docs/adr/0064-the-stability-promise.md): DAY
  redate: the note in docs/adr/0065-before-the-freeze.md (docs/adr/0065-before-the-freeze.md): DAY
  redate: history in docs/adr/0071-the-error-index-and-its-link.md, /which the user approved on (DATE) with R1 to R22/: 2026-12-20
  redate: history in docs/adr/0071-the-error-index-and-its-link.md, /the prototype on one Linux machine on (DATE), and name no CI run/: 2026-12-20
  redate: history in docs/adr/0071-the-error-index-and-its-link.md, /From 6\.7's brainstorm of (DATE),\*\* recorded in ADR 0070/: 2026-12-19
  redate: history in docs/adr/0071-the-error-index-and-its-link.md, /From 6\.7b's brainstorm of (DATE):\*\* \*\*M1\*\*/: 2026-12-20
  redate: history in docs/phase-6-plan.md, /by the user's M1 of (DATE),\nwhere the amendment above/: 2026-12-20
  redate: history in docs/phase-6-plan.md, /measured in the prototype\non Linux on (DATE)\. This plan's/: 2026-12-20
  redate: ok 8 places, 6 history
  ```

  The block carries the placeholder `2026-12-..` in each of the eight
  places; the command writes the execution's own day, and Step 4's
  `--check` reads each from its file. As the split's `redate.sh` printed
  writing a day and checking it, then restoring the placeholder
  (`$P/split67b/runs/t10-records/redate-write.log`). The replay printed so
  (2026-12-20): Step 2's `patch_block` nothing, nine ` M` and `??
  docs/adr/0071-the-error-index-and-its-link.md`; then the fourteen lines
  exactly, `DAY` `2026-12-20`.
- [ ] **Step 4: The checks.** Run, before the commit, each a command of its
  own (the third uses the day in the same line; each tool call is a fresh
  shell):

  ```sh
  python3 -I "$P/exec67b/cites71.py" | tail -n 2
  python3 -I "$P/exec67b/recchk71.py" "$P/exec67b/msg-67b-t10.txt" | tail -n 2
  bash "$P/exec67b/redate.sh" --check 2026-01-01 | tail -n 1; bash "$P/exec67b/redate.sh" --check "$(date -u +%F)" | tail -n 1
  RECORD="$P/s65-answers.md" python3 -I "$P/exec67b/thai71.py" | tail -n 1
  python3 -I "$P/exec67b/diffrule71.py" | tail -n 2
  bash .github/scripts/release-notes.sh Unreleased CHANGELOG.md > "$P/exec67b/t10-unreleased.txt"; echo "exit $? $(wc -l < "$P/exec67b/t10-unreleased.txt") lines"
  git show 7931762d:CHANGELOG.md > "$P/exec67b/cl-base.md"
  diff <(bash .github/scripts/release-notes.sh 0.5.0 "$P/exec67b/cl-base.md") <(bash .github/scripts/release-notes.sh 0.5.0 CHANGELOG.md) && echo "0.5.0 unchanged $(bash .github/scripts/release-notes.sh 0.5.0 CHANGELOG.md | wc -l) lines"
  ```

  Expected: a line `later ...: present`, naming this plan's path (which
  its own commit added), and `cites: ok 10,
  paths 23` (the split's at `41979b36`: the ten citations read at
  `fa4acd56`, the records citing `main`'s lines, and 23 paths, the smoke
  test's among them); `recchk: 577 lines read, 2 hex words, 8
  branch names (the records'), 0 pull request references, 4 names built, 0
  pending, 0 date placeholders; files [...]`, the ten records, and
  `recchk: ok` (the two hex words `7931762d` and `4fe11d55`, `main`'s; of
  the 577 lines, 574 are the records', the nine tracked records' 96 added
  lines and ADR 0071 read whole, untracked, its 477 lines and the empty
  element after its last newline, and 3 the message's, its subject, the
  blank line and the empty element, its two trailers skipped; a record that
  does not differ,
  another file that does, or a date placeholder left, fails it);
  `redate: FAILED` (a wrong day) then `redate: ok 8 places, 6 history`;
  `thai: ok 14`; `diffrule: fa4acd56..the working tree: 101 files: code 6,
  index 1, pages 76, records 10, tests 7, text 1` and `diffrule: ok 101
  files`; `exit 0 263 lines` (the section the next release's notes come
  from, 6.7a's lines and now 6.7b's two bullets: 256 at `7931762d`, seven
  more); `0.5.0 unchanged 627 lines` (the Release workflow writes notes
  from the workspace's version, 0.5.0, and this branch leaves that section
  as it was). This plan's draft computed the last two from the split's
  `CHANGELOG.md`. **If the day turned since Step 3,** the third line's
  second `--check` prints `redate: FAILED` too, the eight places holding
  the day before: Step 3 runs again, as written, then this step, before
  Step 5. No build or test reads the records (decision 28): the suite does
  not run. Any other output: stop, record it in the ledger, and ask the
  main session before going on. The replay printed each line as here
  (2026-12-20), on the split before the re-cut: `cites: ok 10, paths 22`,
  `recchk`'s count 572 (finding 1; ADR 0071 then 472 lines, so 577 now),
  the file rule's `100 files` with `tests 6`, and `exit 0 263 lines` and
  `0.5.0 unchanged 627 lines`.
- [ ] **Step 5: Commit.** `git add -A`; `git status --short` lists one `A`
  and nine `M`; `git commit -F "$P/exec67b/msg-67b-t10.txt"`; then `bash
  "$P/exec67b/redate.sh" --check "$(TZ=UTC git log -1
  --date=format-local:%Y-%m-%d --format=%ad)" | tail -n 1` prints `redate:
  ok 8 places, 6 history`, and `BASE71=HEAD~1 python3 -I
  "$P/exec67b/recchk71.py" | tail -n 1` prints `recchk: ok`. `git diff
  --stat 41979b36 HEAD -- . ':(exclude)docs/superpowers' | tail -n 1`
  prints ` 7 files changed, 8 insertions(+), 8 deletions(-)`: the eight
  dated lines alone. **If the day turned between Step 3 and the commit**
  (the first check prints `redate: FAILED`), the eight places take the
  commit's own day, which the amend keeps, and the commit is amended,
  before Task 11, each a command of its own:

  ```sh
  bash "$P/exec67b/redate.sh" "$(TZ=UTC git log -1 --date=format-local:%Y-%m-%d --format=%ad)" | tail -n 1
  git add -A; git status --short
  git commit --amend -F "$P/exec67b/msg-67b-t10.txt"
  git status --short
  bash "$P/exec67b/redate.sh" --check "$(TZ=UTC git log -1 --date=format-local:%Y-%m-%d --format=%ad)" | tail -n 1
  BASE71=HEAD~1 python3 -I "$P/exec67b/recchk71.py" | tail -n 1
  git diff --stat 41979b36 HEAD -- . ':(exclude)docs/superpowers' | tail -n 1
  ```

  Expected: `redate: ok 8 places, 6 history`; seven `M` (ADR 0071 among
  them, now the commit's); the amended commit, its `Date:` the first
  commit's; nothing (a file the amend left out would be listed); `redate:
  ok 8 places, 6 history`; `recchk: ok`; and ` 7 files changed, 8
  insertions(+), 8 deletions(-)`. The commit prints ` 10 files changed,
  573 insertions(+), 2 deletions(-)`. The replay's commit `ce6da595`, at
  14:01:31 UTC on 2026-12-20 (` 10 files changed, 568 insertions(+), 2
  deletions(-)`, ADR 0071 then 472 lines), one `A` and nine `M`; then
  `redate: ok 8 places, 6 history`, `recchk: ok` and ` 7 files changed, 8
  insertions(+), 8 deletions(-)` against `53e2e544`, the split's commit
  then. The day did not turn, so no amend; the rehearsal's turned
  run amended as written (decision 26).

### Task 11: Verification, the mutants, the network cut, the review, the pull request and the merge

**Files:** none in the repository but the review's fixes (Step 10) and a
fix that this pull request's CI calls for (Step 12), each on its own
commit. Everything else under `$P/exec67b/`.

- [ ] **Step 1: The mutants' and the network cut's scripts.**
  `mutants71.py`, the 27 mutants (decision 34), each with its edits, its
  runs and what must fail, the `--build` of the three test binaries, and
  the runner, in one script (part 3's, adapted: its output under
  `$P/exec67b/mut`, mutant 18's form read from this branch's Task 8
  commit, 19c a mutant like the others):

```sh
cat > "$P/exec67b/mutants71.py" <<'NOVA_67B_EOF'
#!/usr/bin/env python3
"""mutants71.py --list | --check | --build | ID...: Phase 6.7b's mutants 1 to 20
(spec docs/superpowers/specs/2026-12-20-phase-6-7b-the-error-index-design.md
§5), in the style of 6.7a's mutants70.py: the prototype's part 3 script, its
copy adapted for the plan's last commit (its output under $P/exec67b/mut;
mutant 18's form of the inventory read from the plan's Task 8 commit, not
the prototype's; the probe 19c a mutant like the others, since part 3's
fix). Mutant 21 is netcut.sh's.

Run from the repository's root, in the foreground, with the env file sourced,
at the committed tree of the plan's last commit. An entry is

    (ID, what, edits, runs, kind)

edits: (path, old, new), `old` occurring exactly once in the file; or
("rm", path), the file removed; or ("mv", src, dst), the file renamed. runs:
a list of (check, arg, expect):
  "sec"  the security test binary SEC[arg[0]] run with `--exact arg[1]`;
  "errs" the errors test binary built from the committed tree, run with
         `--exact arg`, CARGO_BIN_EXE_nova naming target/debug/nova, which
         `cargo build --locked -p nova-cli --bin nova` brings up to date first;
  "test" `cargo test --locked <arg[0]...> -- <arg[1]>` (a filter), built from
         the mutated tree;
  "check" `cargo check --locked -p arg --lib`;
  "doc"  `cargo doc --locked -p arg --no-deps` under RUSTDOCFLAGS=-D warnings;
         "docw" the same without it;
  "node" the playground built for wasm32 (`--profile playground`), its page by
         tools/playground/build.mjs (no --wasm-opt) and tests/playground/node.mjs.
expect: for "fail", the run exits non-zero and its output holds every string
given; for "pass", it exits 0 and its output holds every string given. kind:
"caught" (every run as expected) or "probe" (a form tried beyond §5, its
verdict whatever the runs show).

--build, first: the security binary as committed ("final"), the errors binary
as committed, and the security binary with the plan's Task 8 form of the
inventory (its commit found by its subject, `docs: the error index, E0403 to
P0002`), `NOT_YET` holding E0010 alone ("notyet18", mutant 18), each built by
`cargo test --locked --workspace --test X --no-run` and copied to $OUT/bin;
the NOT_YET form, read before the file is opened for writing, is written
into security.rs, built, copied, and the file restored with `git checkout
--`; then the committed form is built again, and the `nova` binary.

Each mutant: the tree checked clean (`git status --porcelain` and `git diff`
empty); the disk read, a stop under 6,451 MiB; its edits made; its runs, each
under 590 s; its files restored (`git checkout --`, a created file removed by
its literal path); the tree checked clean. Its line goes to
$OUT/results.txt and its log to $OUT/ID.log ($OUT is $P/exec67b/mut)."""
import json
import os
import re
import shutil
import subprocess
import sys
import time

P = os.environ["P"]
OUT = os.path.join(P, "exec67b", "mut")
BIN = os.path.join(OUT, "bin")
SEC = {"final": os.path.join(BIN, "security-final"), "notyet18": os.path.join(BIN, "security-notyet18")}
ERRS = os.path.join(BIN, "errors-final")
SECRS = "crates/nova-cli/tests/security.rs"
ERRRS = "crates/nova-cli/tests/errors.rs"
MIN_MIB = 6451
INV = "every_emitted_code_has_a_page_and_every_page_a_code"
SHAPE = "every_page_has_its_title_status_and_sections"
EXAMPLES = "every_example_gives_its_code_and_every_fix_none"
E = "docs/errors/"
README = E + "README.md"
RENDER = "crates/nova-diagnostics/src/render.rs"
DIAG = "crates/nova-diagnostics/src/lib.rs"
CONVERT, ACTION = "crates/nova-lsp/src/convert.rs", "crates/nova-lsp/src/code_action.rs"
MARKDOWN = "crates/nova-doc/src/markdown.rs"
CHECK = "crates/nova-typeck/src/check.rs"
PG = os.path.join(OUT, "playground-page")

LIB = lambda pkg: ["-p", pkg, "--lib"]  # noqa: E731
IT = lambda name: ["--workspace", "--test", name]  # noqa: E731
F = lambda name: "%s ... FAILED" % name  # noqa: E731

SEE_CHAIN = '        .chain(crate::code_url(&diag.code).map(|url| format!("see {url}")))\n'
HELP_CHAIN = '        .chain(diag.fixes.iter().map(|f| format!("help: {}", f.title)))\n'
ROW10, ROW11 = "| [E0010](E0010.md) | Type mismatch |\n", "| [E0011](E0011.md) | Cannot infer a type |\n"
ROW12 = "| [E0012](E0012.md) | Wrong number of type arguments |\n"
NO_EX_OLD = '''    "E0091",
    "no program gives it: WASM's std has every runtime function a program can reach \\
     (crates/nova-mir/tests/lower_tests.rs:1976-1994)",
)];'''


def no_ex(code):
    """NO_EXAMPLE with `code` added after E0091."""
    return NO_EX_OLD[:-3] + '),\n    ("%s", "a mutant")];' % code


MUTANTS = [
    ("1", "docs/errors/E0010.md removed", [("rm", E + "E0010.md")],
     [("sec", ("final", INV), ("fail", "E0010 is emitted at ", "but docs/errors/E0010.md is missing")),
      ("errs", SHAPE, ("fail", "docs/errors/README.md: its table's rows are"))], "caught"),
    ("2", "Diagnostic::error(\"E0108\", \"x\") in nova-typeck's non-test Checker::error_count",
     [(CHECK, "    fn error_count(&self) -> usize {\n",
       "    fn error_count(&self) -> usize {\n        let _ = Diagnostic::error(\"E0108\", \"x\");\n")],
     [("sec", ("final", INV), ("fail", "E0108 is emitted at crates/nova-typeck/src/check.rs:8588 but docs/errors/E0108.md is missing")),
      ("check", "nova-typeck", ("pass",))], "caught"),
    ("3", "E0012.md renamed E0112.md, its title line left `# E0012: ...`", [("mv", E + "E0012.md", E + "E0112.md")],
     [("sec", ("final", INV), ("fail", "E0012 is emitted at ", "but docs/errors/E0012.md is missing",
                               "docs/errors/E0112.md: E0112 is not emitted; mark it retired")),
      ("errs", SHAPE, ("fail", "docs/errors/E0112.md: the first line is not `# E0112: <Title>`"))], "caught"),
    ("4", "E0012's failing block given E0010's program (info string kept)",
     [(E + "E0012.md", "    let found: Option<Int, String> = None\n", "    let s: String = 1\n")],
     [("errs", EXAMPLES, ("fail", 'docs/errors/E0012.md: the example gave ["E0010"], not E0012 alone, as an error'))],
     "caught"),
    ("5", "E0010's fixed block given `let s: String = 1`",
     [(E + "E0010.md", '    let s: String = "1"\n', "    let s: String = 1\n")],
     [("errs", EXAMPLES, ("fail", 'docs/errors/E0010.md: the fixed example gave ["E0010"], not nothing'))], "caught"),
    ("6", "E0103's fixed block keeping `n * 2` as a statement",
     [(E + "E0103.md", "    let doubled = n * 2\n", "    let doubled = n * 2\n    n * 2\n")],
     [("errs", EXAMPLES, ("fail", 'docs/errors/E0103.md: the fixed example gave ["warning E0103"], not nothing'))],
     "caught"),
    ("7", "the link dropped: notes without its last chain", [(RENDER, SEE_CHAIN, "")],
     [("test", (LIB("nova-diagnostics"), "link"),
       ("fail", F("the_renderer_ends_each_diagnostic_with_its_link"))),
      ("test", (LIB("nova-diagnostics"), "the_renderer_prints_each_fix_as_a_help_line_after_the_notes"),
       ("fail", F("the_renderer_prints_each_fix_as_a_help_line_after_the_notes"))),
      ("test", (IT("doc_test"), "a_compile_error_in_an_example_points_at_its_doc_line"),
       ("fail", F("a_compile_error_in_an_example_points_at_its_doc_line"))),
      ("test", (IT("the_same_as_nova_driver"), "every_example_is_compiled_as_nova_compiles_it"),
       ("fail", F("every_example_is_compiled_as_nova_compiles_it"))),
      ("test", (IT("run_tests"), "check_reports_type_errors_with_code"),
       ("fail", F("check_reports_type_errors_with_code"))),
      ("test", (IT("errors"), EXAMPLES), ("fail", F(EXAMPLES), "not the link")),
      ("node", None, ("fail", "type_error"))], "caught"),
    ("8", "code_url returning Some for \"\"",
     [(DIAG, '    (!code.is_empty()).then(|| format!("{ERROR_INDEX}{code}.html"))\n',
       '    Some(format!("{ERROR_INDEX}{code}.html"))\n')],
     [("test", (LIB("nova-diagnostics"), "a_diagnostic_with_no_code_has_no_link"),
       ("fail", F("a_diagnostic_with_no_code_has_no_link")))], "caught"),
    ("9", "the link moved before the help: lines (the two chains swapped)",
     [(RENDER, HELP_CHAIN + SEE_CHAIN, SEE_CHAIN + HELP_CHAIN)],
     [("test", (LIB("nova-diagnostics"), "the_renderer_"),
       ("fail", F("the_renderer_prints_each_fix_as_a_help_line_after_the_notes"),
        F("the_renderer_ends_each_diagnostic_with_its_link")))], "caught"),
    ("10a", "the address changed to http://",
     [(DIAG, 'pub const ERROR_INDEX: &str = "https://', 'pub const ERROR_INDEX: &str = "http://')],
     [("test", (LIB("nova-diagnostics"), "a_code_s_url_is_its_page_on_the_site"),
       ("fail", F("a_code_s_url_is_its_page_on_the_site"))),
      ("test", (IT("doc_test"), "a_compile_error_in_an_example_points_at_its_doc_line"),
       ("fail", F("a_compile_error_in_an_example_points_at_its_doc_line"))),
      ("test", (IT("the_same_as_nova_driver"), "every_example_is_compiled_as_nova_compiles_it"),
       ("fail", F("every_example_is_compiled_as_nova_compiles_it")))], "caught"),
    ("10b", "the address changed to /nova/error/",
     [(DIAG, 'pub const ERROR_INDEX: &str = "https://sakeerin.github.io/nova/errors/";',
       'pub const ERROR_INDEX: &str = "https://sakeerin.github.io/nova/error/";')],
     [("test", (LIB("nova-diagnostics"), "a_code_s_url_is_its_page_on_the_site"),
       ("fail", F("a_code_s_url_is_its_page_on_the_site"))),
      ("test", (IT("doc_test"), "a_compile_error_in_an_example_points_at_its_doc_line"),
       ("fail", F("a_compile_error_in_an_example_points_at_its_doc_line"))),
      ("test", (IT("the_same_as_nova_driver"), "every_example_is_compiled_as_nova_compiles_it"),
       ("fail", F("every_example_is_compiled_as_nova_compiles_it")))], "caught"),
    ("11a", "codeDescription dropped from lsp_diagnostic",
     [(ACTION, "        code_description: convert::code_description(d),\n", "")],
     [("test", (LIB("nova-lsp"), "both_constructors_link_the_code_s_page"),
       ("fail", F("both_constructors_link_the_code_s_page"))),
      ("test", (IT("lsp_fixes"), "make_mutable_at_a_cursor"), ("fail", F("make_mutable_at_a_cursor")))], "caught"),
    ("11b", "codeDescription dropped from diagnostics_for",
     [(CONVERT, "            code_description: code_description(d),\n", "")],
     [("test", (LIB("nova-lsp"), "both_constructors_link_the_code_s_page"),
       ("fail", F("both_constructors_link_the_code_s_page"))),
      ("test", (IT("lsp"), ""), ("fail", "test result: FAILED"))], "caught"),
    ("12", "classify losing the kind: error= read as an unknown word",
     [(MARKDOWN, '    word == "fixed" || word.starts_with("error=")\n', '    word == "fixed"\n')],
     [("test", (LIB("nova-doc"), "markdown::tests::"),
       ("fail", F("blocks_are_classified_by_their_first_word"), F("an_example_reads_its_expectation_file_and_words"))),
      ("test", (IT("doc_test"), "an_error_example_block_is_neither_run_nor_warned"),
       ("fail", F("an_error_example_block_is_neither_run_nor_warned"))),
      ("test", (IT("errors"), SHAPE), ("fail", F(SHAPE), "a `nova,error=E0010` block is Test"))], "caught"),
    ("13", "E0010's page marked retired", [(E + "E0010.md", "**Error.** A value's", "**Retired.** A value's")],
     [("sec", ("final", INV), ("fail", "docs/errors/E0010.md is retired, but E0010 is emitted at "))], "caught"),
    ("14a", "E0012's row missing from the index", [(README, ROW12, "")],
     [("errs", SHAPE, ("fail", "docs/errors/README.md: its table's rows are"))], "caught"),
    ("14b", "E0010's and E0011's rows out of order", [(README, ROW10 + ROW11, ROW11 + ROW10)],
     [("errs", SHAPE, ("fail", "docs/errors/README.md: its table's rows are"))], "caught"),
    ("15", "E0021's page (a warning) saying **Error.**", [(E + "E0021.md", "**Warning.** A `match`", "**Error.** A `match`")],
     [("errs", EXAMPLES, ("fail", 'docs/errors/E0021.md: the example gave ["warning E0021"], not E0021 alone, as an error'))],
     "caught"),
    ("16", "E0084's failing block without `test`",
     [(E + "E0084.md", "```nova,error=E0084,test,file=src/main.nova\n", "```nova,error=E0084,file=src/main.nova\n")],
     [("errs", EXAMPLES, ("fail", "docs/errors/E0084.md: the example gave [], not E0084 alone, as an error"))], "caught"),
    ("17a", "a file=../x.nova on E0084's failing block",
     [(E + "E0084.md", "```nova,error=E0084,test,file=src/main.nova\n", "```nova,error=E0084,test,file=../x.nova\n")],
     [("errs", SHAPE, ("fail", "file=../x.nova is not a relative path"))], "caught"),
    ("17b", "a hidden line in E0010's failing block",
     [(E + "E0010.md", "```nova,error=E0010\nfn main() {\n", "```nova,error=E0010\n# fn helper() {}\nfn main() {\n")],
     [("errs", SHAPE, ("fail", "docs/errors/E0010.md: an example has a hidden line"))], "caught"),
    ("17c", "a plain nova block in E0010's explanation",
     [(E + "E0010.md", "\n## Example\n", "\n```nova\nfn main() {}\n```\n\n## Example\n")],
     [("errs", SHAPE, ("fail", "a `nova` block is Test"))], "caught"),
    ("18", "E0010 left on NOT_YET after its page (Task 8's form of the inventory)", [],
     [("sec", ("notyet18", INV), ("fail", "docs/errors/E0010.md exists; take E0010 off NOT_YET"))], "caught"),
    ("19a", "E0091's page given an example block",
     [(E + "E0091.md", "\n## Fix\n", "\n## Fix\n\n```nova,error=E0091\nfn main() {}\n```\n")],
     [("errs", SHAPE, ("fail", "docs/errors/E0091.md: it is retired or on NO_EXAMPLE, yet has an example block",
                       "NO_EXAMPLE holds E0091, whose page is retired or has an example")),
      ("errs", EXAMPLES, ("pass",))], "caught"),
    ("19b", "E0010 put on NO_EXAMPLE", [(ERRRS, NO_EX_OLD, no_ex("E0010"))],
     [("test", (IT("errors"), ""), ("fail", F(SHAPE), "NO_EXAMPLE holds E0010, whose page is retired or has an example"))],
     "caught"),
    ("19c", "E0999 (no page, not emitted) put on NO_EXAMPLE (part 3's probe beyond §5)", [(ERRRS, NO_EX_OLD, no_ex("E0999"))],
     [("test", (IT("errors"), ""), ("fail", F(SHAPE), "NO_EXAMPLE holds E0999, which has no page in docs/errors"))], "caught"),
    ("20", "a bare https:// address in code_url's doc",
     [(DIAG, "/// `https://sakeerin.github.io/nova/errors/E0010.html` for `E0010`",
       "/// https://sakeerin.github.io/nova/errors/E0010.html for `E0010`")],
     [("doc", "nova-diagnostics", ("fail", "this URL is not a hyperlink")),
      ("docw", "nova-diagnostics", ("pass", "this URL is not a hyperlink"))], "caught"),
]

NOTYET_SUBJECT = "docs: the error index, E0403 to P0002"
NOTYET_LIST = re.compile(r"const NOT_YET: &\[&str\] = &\[[^\]]*\];")


def sh(cmd, env=None, limit=590, cwd=None):
    start = time.time()
    try:
        r = subprocess.run(cmd, capture_output=True, text=True, timeout=limit, env=env, cwd=cwd)
        out, rc = r.stdout + r.stderr, r.returncode
    except subprocess.TimeoutExpired as e:
        out, rc = "TIMEOUT\n" + str(e), -1
    return rc, out, time.time() - start


def clean():
    a = sh(["git", "status", "--porcelain"])
    b = sh(["git", "diff"])
    return a[0] == 0 and not a[1].strip() and b[0] == 0 and not b[1].strip()


def free_mib():
    rc, out, _ = sh(["df", "-m", "/"])
    return int(out.strip().splitlines()[-1].split()[3])


def build_test(name, dest):
    rc, out, secs = sh(["cargo", "test", "--locked", "--workspace", "--test", name, "--no-run",
                        "--message-format=json"])
    exe = []
    for l in out.splitlines():
        if not l.startswith("{"):
            continue
        j = json.loads(l)
        if j.get("reason") == "compiler-artifact" and j.get("target", {}).get("name") == name and j.get("executable"):
            exe.append(j["executable"])
    if rc != 0 or len(exe) != 1:
        print("build: failed for", os.path.basename(dest), "rc", rc)
        print(out[-3000:])
        return False
    shutil.copy2(exe[0], dest)
    print("build: %s from %s, %.1f s" % (os.path.basename(dest), os.path.relpath(exe[0]), secs), flush=True)
    return True


def build():
    if not clean():
        print("tree not clean: stop")
        return 1
    if free_mib() < MIN_MIB:
        print("disk under", MIN_MIB, "MiB: stop")
        return 1
    os.makedirs(BIN, exist_ok=True)
    ok = build_test("security", SEC["final"]) and build_test("errors", ERRS)
    if ok:
        rc, rev, _ = sh(["git", "log", "-1", "--format=%H", "-F", "--grep=" + NOTYET_SUBJECT])
        rev = rev.strip()
        rc2, old, _ = sh(["git", "show", "%s:%s" % (rev, SECRS)]) if rc == 0 and rev else (1, "", 0)
        ok = rc2 == 0 and len(NOTYET_LIST.findall(old)) == 1
        if ok:
            text = NOTYET_LIST.sub('const NOT_YET: &[&str] = &["E0010"];', old)
            open(SECRS, "w", encoding="utf-8").write(text)
            ok = build_test("security", SEC["notyet18"])
            sh(["git", "checkout", "--", SECRS])
        else:
            print("build: Task 8's commit (%s) has no NOT_YET form" % (rev[:8] or "not found"))
    ok = build_test("security", os.path.join(BIN, "security-again")) and ok
    rc, out, _ = sh(["cargo", "build", "--locked", "-p", "nova-cli", "--bin", "nova"])
    ok = ok and rc == 0
    tidy = clean()
    print("build:", "ok" if ok and tidy else "FAILED", "; tree", "clean" if tidy else "NOT CLEAN")
    return 0 if ok and tidy else 1


def apply(edits, check_only=False):
    texts = {}
    moves = []
    for e in edits:
        if e[0] == "rm":
            if not os.path.isfile(e[1]):
                return "%s: no such file" % e[1]
            moves.append(e)
            continue
        if e[0] == "mv":
            if not os.path.isfile(e[1]) or os.path.exists(e[2]):
                return "%s -> %s: cannot rename" % (e[1], e[2])
            moves.append(e)
            continue
        path, old, new = e
        text = texts.get(path) or open(path, encoding="utf-8").read()
        n = text.count(old)
        if n != 1:
            return "%s: %r occurs %d times" % (path, old[:60], n)
        texts[path] = text.replace(old, new)
    if not check_only:
        for path, text in texts.items():
            open(path, "w", encoding="utf-8").write(text)
        for e in moves:
            if e[0] == "rm":
                os.remove(e[1])
            else:
                os.rename(e[1], e[2])
    return None


def restore(edits):
    tracked, created = set(), []
    for e in edits:
        if e[0] == "rm":
            tracked.add(e[1])
        elif e[0] == "mv":
            tracked.add(e[1])
            created.append(e[2])
        else:
            tracked.add(e[0])
    for path in created:
        full = os.path.join(os.getcwd(), path)
        if os.path.isfile(full):
            os.remove(full)
    if tracked:
        sh(["git", "checkout", "--"] + sorted(tracked))


def node_check():
    """The playground for wasm32 from the tree as it is, its page, node.mjs."""
    log = []
    rc, out, secs = sh(["cargo", "build", "--locked", "-p", "nova-playground", "--profile", "playground",
                        "--target", "wasm32-unknown-unknown"])
    log.append("### cargo build playground: rc %d, %.1f s\n%s" % (rc, secs, out[-2000:]))
    if rc != 0:
        return 1, "\n".join(log), secs
    if os.path.isdir(PG):
        shutil.rmtree(PG)
    rc, out, s2 = sh(["node", "tools/playground/build.mjs",
                      "target/wasm32-unknown-unknown/playground/nova_playground.wasm", PG])
    log.append("### build.mjs: rc %d, %.1f s\n%s" % (rc, s2, out))
    if rc != 0:
        return 2, "\n".join(log), secs + s2
    rc, out, s3 = sh(["node", "tests/playground/node.mjs", PG])
    log.append("### node.mjs: rc %d, %.1f s\n%s" % (rc, s3, out))
    return rc, "\n".join(log), secs + s2 + s3


def run_one(check, arg):
    env = dict(os.environ)
    if check == "sec":
        which, name = arg
        return sh([SEC[which], "--exact", name], env=env)
    if check == "errs":
        rc, out, secs = sh(["cargo", "build", "--locked", "-p", "nova-cli", "--bin", "nova"], env=env)
        if rc != 0:
            return 99, "the nova binary did not build:\n" + out, secs
        env["CARGO_BIN_EXE_nova"] = os.path.join(os.getcwd(), "target", "debug", "nova")
        rc, out, s2 = sh([ERRS, "--exact", arg], env=env)
        return rc, out, secs + s2
    if check == "test":
        sel, filt = arg
        return sh(["cargo", "test", "--locked"] + sel + ["--", filt], env=env)
    if check == "check":
        return sh(["cargo", "check", "--locked", "-p", arg, "--lib"], env=env)
    if check == "node":
        return node_check()
    env.pop("RUSTDOCFLAGS", None)
    if check == "doc":
        env["RUSTDOCFLAGS"] = "-D warnings"
    return sh(["cargo", "doc", "--locked", "-p", arg, "--no-deps"], env=env)


def describe(run):
    """A run, shortly, for the results line."""
    check, arg = run[0], run[1]
    if arg is None:
        return check
    if isinstance(arg, str):
        return "%s %s" % (check, arg)
    if check == "test":
        return "test %s:%s" % (arg[0][-1], arg[1] or "all")
    return "%s %s" % (check, arg[1])


def main():
    args = sys.argv[1:]
    if args == ["--list"]:
        print(len(MUTANTS), "mutants:", " ".join(m[0] for m in MUTANTS))
        return 0
    if args == ["--check"]:
        bad = [(m[0], apply(m[2], True)) for m in MUTANTS if apply(m[2], True)]
        print(bad or "mutants: each edit's old text of the %d mutants is there as asked" % len(MUTANTS))
        return 1 if bad else 0
    if args == ["--build"]:
        return build()
    unknown = [a for a in args if a not in {m[0] for m in MUTANTS}]
    if not args or unknown:
        print("usage: mutants71.py --list | --check | --build | ID...; unknown:", unknown)
        return 1
    if not all(os.path.exists(b) for b in list(SEC.values()) + [ERRS]):
        print("the test binaries are not built: run --build first")
        return 1
    os.makedirs(OUT, exist_ok=True)
    for mid, what, edits, runs, kind in [m for m in MUTANTS if m[0] in args]:
        if not clean():
            print("tree not clean before", mid)
            return 1
        mib = free_mib()
        if mib < MIN_MIB:
            print("disk at", mib, "MiB: stop")
            return 1
        start = time.time()
        log = ["# %s: %s (disk %d MiB)" % (mid, what, mib)]
        problem = apply(edits)
        verdicts = []
        if problem:
            log.append("EDIT: " + problem)
            verdicts.append("edit")
        else:
            log.append("## the diff\n" + sh(["git", "status", "--short"])[1] + sh(["git", "diff"])[1])
            for check, arg, expect in runs:
                rc, out, secs = run_one(check, arg)
                want = expect[0]
                found = all(s in out for s in expect[1:])
                ok = (rc != 0 and found) if want == "fail" else (rc == 0 and found)
                verdicts.append(ok)
                log.append("## %s %s: rc %d, %.1f s, want %s, %s" % (check, arg, rc, secs, want,
                                                                    "as expected" if ok else "NOT as expected"))
                log.append(out)
        restore(edits)
        tidy = clean()
        secs = time.time() - start
        if kind == "probe":
            verdict = "probe: " + ("caught" if all(v is True for v in verdicts) else "NOT caught")
        else:
            verdict = ("%s, as expected" % kind) if all(v is True for v in verdicts) else "UNEXPECTED"
        shown = " + ".join(describe(r) for r in runs)
        each = ",".join("ok" if v is True else "X" for v in verdicts)
        line = "%s\t%s\t%s\t%s [%s]\t%.1f s\t%s" % (mid, what, shown, verdict, each, secs,
                                                    "tree clean" if tidy else "NOT CLEAN")
        print(line, flush=True)
        log.append(line)
        open(os.path.join(OUT, mid + ".log"), "w", encoding="utf-8").write("\n".join(log) + "\n")
        with open(os.path.join(OUT, "results.txt"), "a", encoding="utf-8") as f:
            f.write(line + "\n")
        if not tidy:
            return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
NOVA_67B_EOF
```

  and `netcut.sh`, the `errors` binary and mutant 21 inside a proven
  network cut (spec §6 item 8; decision 34):

```sh
cat > "$P/exec67b/netcut.sh" <<'NOVA_67B_EOF'
#!/usr/bin/env bash
# netcut.sh: the `errors` test binary with the network cut, and the spec's
# mutant 21 (a binary route without `NOVA_INDEX`), run there alone, as the
# prototype's part 3 ran them (the spec's §6 item 8 and §5's mutant 21). The
# cut is `unshare -rn`: a new user and network namespace, whose only
# interface is an unconfigured loopback (ADR 0069's NOVA_TEST_LOOPBACK_ONLY
# is the runtime's, for compiled programs, not a namespace).
# The proof, `prove`, run in a namespace of its own: the interfaces
# /proc/net/dev lists, which must be `lo` alone; a TCP connect to
# 192.0.2.1:443 (a documentation address) and one to 127.0.0.1:443 (the
# loopback, where a session's HTTPS proxy may listen on the host), each of
# which must fail at once, under a second, by an error (a connect that
# succeeds, times out or takes a second is a failure). Any part failing
# prints its line, ending `stop`, and the script exits 1 there.
# First the proof alone (--prove), before anything else runs: failing, the
# script exits 1, nothing built, nothing edited. Outside the namespace
# then: the tree checked clean; the disk read; the errors binary as
# committed built (`cargo test --locked --workspace --test errors
# --no-run`) and copied to $P/exec67b/netcut/errors-final, and the `nova`
# binary brought up to date (`cargo build --locked --workspace`); then
# mutant 21's edit made in crates/nova-cli/tests/errors.rs (the binary
# route's `.env("NOVA_INDEX", &index.index)` dropped, the local index's own
# `nova publish` keeping its own), that binary built and copied to
# errors-mutant21, and the file restored by `git checkout --`, the tree
# checked clean (the two binaries' old copies removed first, by their
# paths). Then this script again, inside a fresh namespace (--inside): the
# proof again, first, which exits 1 before either binary runs if any part
# fails; then errors-final, which must exit 0 with its two tests passed,
# or the script exits 1 there, mutant 21 not run; and errors-mutant21 with
# `NOVA_INDEX` unset, which must exit non-zero, naming at least one failing
# example, each an `index` or `package` example (its page's fences carry
# that word), or the script exits 1. With the network up, mutant 21 would
# reach the default index, so it is never run outside a proven cut. The
# script exits 0 only when the proof held twice, errors-final passed and
# mutant 21 was caught so inside the cut; every other outcome exits 1.
# Logs in $P/exec67b/netcut/. Run from the repository's root, in the
# foreground, with the env file sourced.
set -uo pipefail
OUT="$P/exec67b/netcut"
ERRRS=crates/nova-cli/tests/errors.rs
prove() {
  local ifs
  ifs=$(tail -n +3 /proc/net/dev | cut -d: -f1 | tr -d ' ' | paste -sd' ' -)
  echo "netcut: $1: interfaces: $ifs"
  [ "$ifs" = lo ] || { echo "netcut: $1: an interface but lo: stop"; exit 1; }
  python3 -I -c 'import errno, socket, sys, time
for host in ("192.0.2.1", "127.0.0.1"):
    s = socket.socket()
    s.settimeout(3)
    t = time.time()
    try:
        s.connect((host, 443))
    except OSError as e:
        d = time.time() - t
        print("netcut: %s: a connect to %s:443: %s, %.4f s" % (sys.argv[1], host, errno.errorcode.get(e.errno, e.errno or "timeout"), d))
        if e.errno is None or d >= 1:
            sys.exit("netcut: %s: the connect to %s:443 did not fail at once: stop" % (sys.argv[1], host))
    else:
        sys.exit("netcut: %s: a connect to %s:443 succeeded: stop" % (sys.argv[1], host))
    finally:
        s.close()' "$1" || exit 1
}
if [ "${1:-}" = --prove ]; then
  prove proof
  exit 0
fi
if [ "${1:-}" = --inside ]; then
  prove inside
  export CARGO_BIN_EXE_nova="$PWD/target/debug/nova"
  find "${TMPDIR:?}" -mindepth 1 -maxdepth 1 -exec rm -rf {} +
  "$OUT/errors-final" > "$OUT/final.txt" 2>&1
  final=$?
  echo "netcut: inside: errors-final: exit $final; $(grep '^test result' "$OUT/final.txt")"
  [ "$final" -eq 0 ] && grep -q '^test result: ok\. 2 passed;' "$OUT/final.txt" || { echo "netcut: inside: errors-final is not green: stop; mutant 21 not run"; exit 1; }
  find "${TMPDIR:?}" -mindepth 1 -maxdepth 1 -exec rm -rf {} +
  env -u NOVA_INDEX "$OUT/errors-mutant21" > "$OUT/mutant21.txt" 2>&1
  m21=$?
  echo "netcut: inside: mutant 21: exit $m21; $(grep '^test result' "$OUT/mutant21.txt")"
  echo "netcut: inside: mutant 21: $(grep -c 'Network is unreachable' "$OUT/mutant21.txt") lines say the network is unreachable"
  grep -o '^docs/errors/[EMLP][0-9]\{4\}\.md: the [a-z ]*example' "$OUT/mutant21.txt"
  [ "$m21" -ne 0 ] || { echo "netcut: inside: mutant 21 passed, not caught: stop"; exit 1; }
  python3 -I -c 'import glob, re, sys
routes = set()
for p in sorted(glob.glob("docs/errors/*.md")):
    for l in open(p, encoding="utf-8"):
        m = re.match(r"\x60{3}(\S+)", l)
        if m and {"index", "package"} & set(m.group(1).split(",")):
            routes.add("%s: the %sexample" % (p, "fixed " if "fixed" in m.group(1).split(",") else ""))
named = re.findall(r"^docs/errors/[EMLP][0-9]{4}\.md: the [a-z ]*example", open(sys.argv[1], encoding="utf-8").read(), re.M)
other = [n for n in named if n not in routes]
if not named:
    sys.exit("netcut: inside: mutant 21: no failing example named: stop")
if other:
    sys.exit("netcut: inside: mutant 21: failing, but not an index or package example: %s: stop" % "; ".join(other))
print("netcut: inside: mutant 21: caught, its %d failing examples each an index or package example (of %d)" % (len(named), len(routes)))' "$OUT/mutant21.txt" || exit 1
  exit 0
fi
unshare -rn bash "$0" --prove || { echo "netcut: the cut is not proven: stop; nothing built, nothing edited"; exit 1; }
[ -z "$(git status --porcelain)" ] || { echo "netcut: the tree is not clean: stop"; exit 1; }
mkdir -p "$OUT"; rm -f -- "${OUT:?}/errors-final" "${OUT:?}/errors-mutant21"
{ echo "netcut: before the builds"; df -m / | tail -1; } >> "$P/exec67b/logs/df.log"; tail -n 1 "$P/exec67b/logs/df.log"
errors_exe() {
  cargo test --locked --workspace --test errors --no-run --message-format=json 2> "$OUT/build-$1.txt" |
    python3 -I -c 'import json, sys
exe = [j["executable"] for j in map(json.loads, (l for l in sys.stdin if l.startswith("{")))
       if j.get("reason") == "compiler-artifact" and j.get("target", {}).get("name") == "errors" and j.get("executable")]
print(exe[0] if len(exe) == 1 else "")'
}
exe=$(errors_exe final)
[ -n "$exe" ] && cp "$exe" "$OUT/errors-final" || { echo "netcut: the errors binary did not build: stop"; exit 1; }
cargo build --locked --workspace > "$OUT/build-nova.txt" 2>&1 || { echo "netcut: nova did not build: stop"; exit 1; }
echo "netcut: errors-final from ${exe#"$PWD"/}; nova built"
python3 -I -c 'import sys
p, old = sys.argv[1], "        .env(\"NOVA_INDEX\", &index.index)\n"
t = open(p, encoding="utf-8").read()
assert t.count(old) == 1, "mutant 21: its line is not there once"
text = t.replace(old, "")
open(p, "w", encoding="utf-8").write(text)
print("netcut: mutant 21: the binary route without NOVA_INDEX")' "$ERRRS" || { git checkout -- "$ERRRS"; echo "netcut: stop"; exit 1; }
exe=$(errors_exe mutant21)
[ -n "$exe" ] && cp "$exe" "$OUT/errors-mutant21"
git checkout -- "$ERRRS"
[ -s "$OUT/errors-mutant21" ] || { echo "netcut: mutant 21's binary did not build: stop"; exit 1; }
[ -z "$(git status --porcelain)" ] && echo "netcut: $ERRRS restored; tree clean" || { echo "netcut: the tree is not clean: stop"; exit 1; }
unshare -rn bash "$0" --inside
rc=$?
[ "$rc" -eq 0 ] || echo "netcut: inside: exit $rc: the cut not proven, the namespace not made, errors-final not green or mutant 21 not caught: stop"
echo "netcut: after: tree $([ -z "$(git status --porcelain)" ] && echo clean || echo 'NOT CLEAN')"
[ "$rc" -eq 0 ] && exit 0
exit 1
NOVA_67B_EOF
```

  Then, each a command of its own: `python3 -I -m py_compile
  "$P/exec67b/mutants71.py"; echo "exit $?"`, `bash -n
  "$P/exec67b/netcut.sh"; echo "exit $?"`, `python3 -I
  "$P/exec67b/mutants71.py" --list` and `python3 -I
  "$P/exec67b/mutants71.py" --check`. Expected: `exit 0` twice; `27
  mutants: 1 2 3 4 5 6 7 8 9 10a 10b 11a 11b 12 13 14a 14b 15 16 17a 17b
  17c 18 19a 19b 19c 20`; `mutants: each edit's old text of the 27
  mutants is there as asked` (this plan's draft ran `--list` and `--check`
  on copies of the split's last commit's files, both as here; it checked
  that mutant 2's line lands at `crates/nova-typeck/src/check.rs:8588`, as
  its expected message says, that mutant 21's line is in `errors.rs`
  once, and that Task 8's form so edited is `824dd60d`'s byte for byte; it
  ran no `--build`, mutant or `netcut.sh`, with no cargo). A mutant whose
  old text a review's fix moved is brought up to date in Step 10, each
  change in the ledger. The replay printed each line as here (2026-12-20).
- [ ] **Step 2: The suite, as CI's jobs run it.** With `export
  RUST_BACKTRACE=1` after the env file in each tool call of this step, as
  in Steps 3 to 5 (Global Constraints): the build (the disk check, `cargo
  build --locked --workspace`, `cargo test --locked --workspace --no-run`,
  each a command of its own), then `S` in three runs (prefix `s11`), with
  this step's labels, and this:

  ```sh
  grep -c 'stack backtrace' "$P/exec67b/s11-a.txt"
  ```

  Expected: each `Finished`, no warning; `1381 1 8` (24), `2 0 0` (22) and
  `1639 0 1` (74): `3022 1 9 120`, as at Task 9 and the split's last
  commit (111 and 234 s for its first and third runs); `0`, `1` and `1`
  from the three `Running` counts; at least `1`, the IPv6 test's output
  now holding a backtrace; the IPv6 test the one failure. Any other
  output: stop, record it in the ledger, and ask the main session before
  going on; a test failing outside the task's blocks is decision 36's.
  The replay printed each line as here (2026-12-20): the build 0 s
  (`Finished` in 0.39 s) and `--no-run` 1 s (0.76 s); `S`'s runs in 122, 1
  and 250 s; `stack backtrace` `1`; 10,347 MiB before the third run and
  8,065 right after it, the replay's lowest reading. Then
  `cleantmp`.
- [ ] **Step 3: `selfhost.rs`, the checks and wasm32.** With `export
  RUST_BACKTRACE=1` after the env file in each tool call of this step:
  `SH > "$P/exec67b/sh-11.txt" 2>&1` with its build, as the Conventions'
  block writes it, with this step's labels; then the checks (Conventions,
  prefix `11`, `cargo doc` with warnings denied among them), `nova fmt
  --check`, and Task 2's wasm32 Clippy (into `clippy-wasm32-11.txt`),
  with this step's labels. Expected: `SH` `73 passed; 0 failed; 3
  ignored`, `finished in` about 155 to 180 s (158 s at the split's last
  commit); the check `exit 0` and `0`; `cargo fmt` and `nova fmt` `exit
  0`; both Clippy commands and the wasm32 Clippy `exit 0` and `0`; `cargo
  doc` `exit 0` and `0` (7 s at the split); the file rule `diffrule:
  fa4acd56..the working tree: 101 files: code 6, index 1, pages 76, records
  10, tests 7, text 1` and `diffrule: ok 101 files`; the lock
  `b21f30d1...`; `0`. Any other output: stop, record it in the ledger, and
  ask the main session before going on. The replay printed each line as here
  (2026-12-20): `SH`'s build `exit 0`, `0`, and `SH` 166.68 s (167 s wall;
  10,346 MiB before, 10,257 after); by its own runner `cargo check` 0 s,
  `cargo fmt` 1 s, the Clippy commands 0 and 0 s, `cargo doc` 1 s (from its
  cache; 7 s at the split), each clean; `nova fmt` `exit 0`; the wasm32
  Clippy `Finished` in 0.10 s; the file rule's `100 files` and `tests 6`,
  on the split before the re-cut. Then `cleantmp`.
- [ ] **Step 4: The playground, built for wasm32, under Node** (M3; spec
  §3.5.7, §4). Each a command of its own:

  ```sh
  dfchk "Task 11 Step 4, before the playground's build"
  cargo build --locked -p nova-playground --profile playground --target wasm32-unknown-unknown > "$P/exec67b/pg-build.txt" 2>&1; echo "exit $?"; grep -c '^warning\|^error' "$P/exec67b/pg-build.txt"; tail -n 1 "$P/exec67b/pg-build.txt"
  rm -rf "${P:?}/exec67b/playground"
  node tools/playground/build.mjs target/wasm32-unknown-unknown/playground/nova_playground.wasm "$P/exec67b/playground" > "$P/exec67b/pg-page.txt" 2>&1; echo "exit $?"; tail -n 1 "$P/exec67b/pg-page.txt"
  node tests/playground/node.mjs "$P/exec67b/playground" > "$P/exec67b/pg-node.txt" 2>&1; echo "exit $?"; grep -o 'type_error [0-9.]* ms' "$P/exec67b/pg-node.txt"; tail -n 1 "$P/exec67b/pg-node.txt" | cut -c1-37
  ```

  Expected: `exit 0`, `0` and `Finished`; `exit 0` and `nova_playground.wasm:
  2,370,983 bytes raw; wasm-opt not run; 733,800 bytes gzipped (zlib level
  9), the limit 5,000,000` (the split's at `f7513448`, whose crates are
  these; binaryen is not here, so the page is built without `--wasm-opt`,
  which CI's Playground job adds); `exit 0`, `type_error <N> ms` (the
  example whose text now ends with the link; 46.9 ms at the split) and
  `playground (Node v22.23.5): loaded in`, the last line's first 37
  characters, the time after them cut away (finding 3): Node compiled
  every example and compared each with its `.txt`, `type_error.txt`'s
  nine lines among them. Any other output: stop, record it in the ledger, and ask the main
  session before going on. The replay printed each line as here
  (2026-12-20), but the last: the build `Finished` in 6.87 s; the module's
  figures exactly; `type_error 49.3 ms`; and, its command then cutting to 40
  characters, `playground (Node v22.23.5): loaded in 5.`, the prefix's 37,
  a space and the load time's first two characters (finding 3): the
  command now cuts to 37, the prefix's own length.
- [ ] **Step 5: Rust 1.78, the manifests and the workflows, and the
  records.** Each a command of its own:

  ```sh
  dfchk "Task 11 Step 5, before the Rust 1.78 check"
  RUSTUP_TOOLCHAIN=1.78 RUSTFLAGS="-D warnings" CARGO_TARGET_DIR="$P/exec67b/msrv-target" cargo check --locked --workspace --offline > "$P/exec67b/msrv.txt" 2>&1; echo "exit $?"; grep -c '^warning\|^error' "$P/exec67b/msrv.txt"; tail -n 1 "$P/exec67b/msrv.txt"
  rm -rf "${P:?}/exec67b/msrv-target"
  dfchk "Task 11 Step 5, after msrv-target removed"
  git diff --numstat 7931762d HEAD -- Cargo.lock '*Cargo.toml' .github
  git diff --name-only 7931762d HEAD -- '*.nova' '*.snap' '*/build.rs' tools selfhost std
  sha256sum Cargo.lock
  ```

  then the records' checks, each a command of its own:

  ```sh
  D10=$(sed -n 's/^Accepted (\([0-9-]*\))\. Branch .*/\1/p' docs/adr/0071-the-error-index-and-its-link.md); echo "$D10"; bash "$P/exec67b/redate.sh" --check "$D10" | tail -n 1
  bash "$P/exec67b/redate.sh" --check 2026-01-01 | tail -n 1
  python3 -I "$P/exec67b/cites71.py" | tail -n 1; RECORD="$P/s65-answers.md" python3 -I "$P/exec67b/thai71.py" | tail -n 1
  BASE71=$(git log -1 --format=%H -F --grep='docs: the error index, M0001 to M0017') python3 -I "$P/exec67b/recchk71.py" | tail -n 1
  ```

  Expected: every reading at least 6,451 MiB; Rust 1.78's check `exit 0`,
  `0` and `Finished` (32 s cold in part 1, 3.6 s from the split's cache;
  here its own target, cold, removed after; the toolchain `1.78`, never
  `1.78.0`); if it cannot read the index offline (`no matching package
  named ...`), that line stops there, the ledger says so, the pull
  request's body says CI's MSRV job settles it (Step 11), and no step goes
  online; then nothing from the `numstat` line (no manifest, lock or
  workflow line); `tools/playground/examples/type_error.txt` and
  `tools/vscode-nova/test/suite/smoke.test.ts` alone from the
  `--name-only` line (no `.nova` file, snapshot, build script, N source or
  std changes; the replay's printed the first alone, before the re-cut);
  the lock's `b21f30d1...`; then Task 10's day and `redate:
  ok 8 places, 6 history`; `redate: FAILED`; `cites: ok 10, paths 23` and
  `thai: ok 14`; `recchk: ok` (the ten records against Task 9's commit;
  after Step 10's fixes, files they change outside the records are named
  as Step 10 says). Any other output: stop, record it in the ledger, and
  ask the main session before going on. The figures go in the ledger.
  The replay printed each line as here (2026-12-20): Rust 1.78's check
  `Finished` in 21.91 s (22 s wall, cold), its target 297 MiB, removed;
  10,344 MiB before and after; Task 10's day `2026-12-20`; and `cites: ok
  10, paths 22`, ADR 0071 then without the smoke test's path.
- [ ] **Step 6: The mutants** (decision 34), on the committed tree.
  `mutants71.py` checks the tree clean before and after each mutant and the
  disk before each, stops under 6,451 MiB, and runs each run under a time
  limit; a killed command is restored as the Conventions say. First the
  binaries, then the mutants in six calls, each a command of its own:

  ```sh
  dfchk "Task 11 Step 6, before the binaries"
  timeout 590 python3 -I "$P/exec67b/mutants71.py" --build; git status --short
  timeout 590 python3 -I "$P/exec67b/mutants71.py" 1 2 3 13 18; git status --short; dfchk "Task 11 Step 6, right after the inventory's"
  timeout 590 python3 -I "$P/exec67b/mutants71.py" 4 5 6 15 16; git status --short; dfchk "Task 11 Step 6, right after the examples'"
  timeout 590 python3 -I "$P/exec67b/mutants71.py" 7 8 9 10a 10b 20; git status --short; dfchk "Task 11 Step 6, right after the link's"
  timeout 590 python3 -I "$P/exec67b/mutants71.py" 11a 11b 12; git status --short; dfchk "Task 11 Step 6, right after the language server's and the block kind's"
  timeout 590 python3 -I "$P/exec67b/mutants71.py" 14a 14b 17a 17b 17c; git status --short; dfchk "Task 11 Step 6, right after the shape's"
  timeout 590 python3 -I "$P/exec67b/mutants71.py" 19a 19b 19c; git status --short; dfchk "Task 11 Step 6, right after NO_EXAMPLE's"
  ```

  Then:

  ```sh
  last() { awk -F '\t' '{last[$1] = $0} END {for (k in last) print last[k]}' "$P/exec67b/mut/results.txt" | grep -c -- "$1"; }; echo "$(last ', as expected') $(last 'caught, as expected') $(awk -F '\t' '{print $1}' "$P/exec67b/mut/results.txt" | LC_ALL=C sort -u | wc -l)"
  ```

  Expected: `--build` prints four `build:` lines, `security-final`,
  `errors-final`, `security-notyet18` and `security-again`, each from
  `target/debug/deps/<name>-<hash>`, then `build: ok ; tree clean`; each
  mutant's line ends `tree clean`, its verdict `caught, as expected`;
  nothing from `git status --short`; each reading at least 6,451 MiB; then
  `27 27 27`. The expected texts are part 3's
  (`$P/proto67b/p3/mutants.txt` and its logs, 0.2 to 27.8 s each, mutant
  7 the longest: it builds the playground for wasm32 from the mutated
  tree), each mutant running a test binary by exact name, a test by
  filter, or `cargo check` or `cargo doc` on its crate. A mutant
  `UNEXPECTED` is recorded in the ledger with its log
  (`$P/exec67b/mut/ID.log`) and goes to the user; nothing is changed to make
  it pass. Then the build, each a command of its own: `dfchk "Task 11 Step
  6, the last build"`, `cargo build --locked --workspace`, `cargo test
  --locked --workspace --no-run` and `git status --short`, which prints
  nothing. The replay printed each line as here (2026-12-20): `--build` in 3
  s, `security-final` and `errors-final` 0.1 s each, `security-notyet18` and
  `security-again` 1.5 s each; the six calls in 12, 18, 60, 34, 8 and 16 s,
  each mutant `caught, as expected` and `tree clean`: 1 1.0, 2 2.7, 3 6.5,
  13 0.9 and 18 0.8 s; 4 3.5, 5 3.7, 6 3.8, 15 3.7 and 16 3.7 s; 7 29.2, 8
  0.5, 9 0.5, 10a 14.0, 10b 15.3 and 20 1.2 s; 11a 13.0, 11b 9.9 and 12 10.7
  s; 14a 7.4, 14b, 17a, 17b and 17c 0.1 s each; 19a 3.6, 19b 7.6 and 19c 4.4
  s; `27 27 27`; 10,344 MiB before the binaries and 9,883 after the last
  call; the last build 1 s and `--no-run` 25 s, no warning.
- [ ] **Step 7: The network cut** (spec §6 item 8; decision 34), on the
  committed tree. One command:

  ```sh
  timeout 590 bash "$P/exec67b/netcut.sh"; echo "exit $?"; git status --short
  ```

  Expected, as part 3's (`$P/proto67b/p3/netcut-a.log` and `mutant21.log`),
  with the proof's lines this plan adds (finding 4, decision 26):

  ```
  netcut: proof: interfaces: lo
  netcut: proof: a connect to 192.0.2.1:443: ENETUNREACH, 0.0001 s
  netcut: proof: a connect to 127.0.0.1:443: ENETUNREACH, 0.0001 s
  <the disk check's line>
  netcut: errors-final from target/debug/deps/errors-<hash>; nova built
  netcut: mutant 21: the binary route without NOVA_INDEX
  netcut: crates/nova-cli/tests/errors.rs restored; tree clean
  netcut: inside: interfaces: lo
  netcut: inside: a connect to 192.0.2.1:443: ENETUNREACH, 0.0001 s
  netcut: inside: a connect to 127.0.0.1:443: ENETUNREACH, 0.0001 s
  netcut: inside: errors-final: exit 0; test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in ...
  netcut: inside: mutant 21: exit 101; test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in ...
  netcut: inside: mutant 21: 7 lines say the network is unreachable
  docs/errors/M0005.md: the fixed example
  docs/errors/M0014.md: the example
  docs/errors/M0014.md: the fixed example
  docs/errors/M0015.md: the example
  docs/errors/M0015.md: the fixed example
  docs/errors/M0016.md: the fixed example
  docs/errors/M0017.md: the fixed example
  netcut: inside: mutant 21: caught, its 7 failing examples each an index or package example (of 9)
  netcut: after: tree clean
  ```

  then `exit 0` and nothing from `git status --short`. The proof comes
  first, twice, each time in a namespace of its own: by itself (`proof:`),
  before the tree check, the builds and mutant 21's edit, and again first
  inside the namespace where the two binaries run (`inside:`): the
  interfaces `lo` alone, and a connect to 192.0.2.1:443 (a documentation
  address) and one to 127.0.0.1:443 (the loopback, where a session's HTTPS
  proxy listens on the host) each failing at once, under a second (about
  0.0001 s, 0.0000 at the replay; any error at once will do, `ENETUNREACH`
  here, the loopback being down). **A failed proof is a stop the script
  makes itself:** an interface but `lo`, a connect that succeeds, times out
  or takes a second prints its line ending `stop` and exits 1 there, before
  anything after it runs, mutant 21 above all; outside, `netcut: the cut is
  not proven: stop; nothing built, nothing edited`, or, inside, `netcut:
  inside: exit 1: the cut not proven, the namespace not made, errors-final
  not green or mutant 21 not caught: stop` and the tree's line, then `exit
  1`. **So is a wrong outcome inside the cut** (the fact-check's finding,
  decision 34): `errors-final` must exit 0 with `test result: ok. 2 passed`,
  or `netcut: inside: errors-final is not green: stop; mutant 21 not run`;
  mutant 21 must exit non-zero, or `netcut: inside: mutant 21 passed, not
  caught: stop`; and its failing examples must be at least one and each an
  `index` or `package` example (a page's fence carrying that word; nine such
  examples on five pages), or `netcut: inside: mutant 21: no failing example
  named: stop` or `...: failing, but not an index or package example: <the
  lines>: stop`; each exits 1 inside, and the script then exits 1 with the
  inside's `stop` line and the tree's. The script exits 0 only when the
  proof held twice, `errors-final` passed and mutant 21 was caught so. The
  committed binary passes with the network cut (3.37 s in part 3): every
  binary run read the local index; mutant 21's fails on the seven examples
  of the `index` and `package` routes that need a package from the index,
  each "cannot reach the index at" the default address, "Network is
  unreachable (os error 101)", the shape test passing (3 s in part 3);
  the other two of the nine, M0016's and M0017's failing examples, pass
  there. Mutant 21 is never run outside the cut. Any other
  output: stop, record it in the ledger, and ask the main session before
  going on. **The main session ran the proof alone** on 2026-12-20, after
  the replay: `bash netcut.sh --prove` inside `unshare -rn` printed
  `interfaces: lo` and both connects `ENETUNREACH`, `exit 0`; outside a
  namespace, its first check alone, evaluated with no connect, reads `lo
  ifb0 ifb1 eth0` and stops there. The replay read `netcut.sh` before
  running it, found that its proof did not stop it (finding 4), and proved
  the cut first by itself, in a fresh `unshare -rn`: interfaces `lo`, a
  connect to 192.0.2.1:443 `ENETUNREACH` in 0.0001 s and one to
  127.0.0.1:443 `ENETUNREACH` at once, the loopback down and the host's
  proxy out of reach. Then it ran the script as it stood (its proof lines
  `inside:` only, without the loopback's), in 9 s (10,096 MiB): each other
  line as here, the connect 0.0000 s, `errors-final` in 3.39 s, mutant 21's
  `exit 101` in 3.39 s and its seven lines, each failing line `Error: cannot
  reach the index at
  https://raw.githubusercontent.com/<owner>/nova-index/main/: ... io:
  Network is unreachable (os error 101)`; `netcut: after: tree clean`;
  nothing. The script here is that one with finding 4's fix and the
  fact-check's (the inside's statuses and mutant 21's lines checked,
  decision 34), not yet run whole: its inside's checks were tried on the
  replay's own `final.txt` and `mutant21.txt`, with the proof stubbed and
  each binary a stand-in printing them, in a scratch directory: the green
  case `exit 0` and its `caught, its 7 failing examples ... (of 9)` line;
  `errors-final` red, `0 passed` or missing, mutant 21 green, and a failing
  example outside the two routes, each `exit 1` at its `stop` line.
- [ ] **Step 8: The tree, counted.** Each a command of its own:

  ```sh
  git diff --stat fa4acd56 HEAD -- . ':(exclude)docs/superpowers' | tail -n 1
  git diff --check fa4acd56 HEAD -- . ':(exclude)docs/superpowers'; echo "check $?"
  git diff --stat 41979b36 HEAD -- . ':(exclude)docs/superpowers' | tail -n 1
  git log --oneline fa4acd56..HEAD | wc -l
  python3 -I "$P/exec67b/diffrule71.py" fa4acd56 HEAD | tail -n 1
  ```

  Expected: ` 101 files changed, 6076 insertions(+), 21 deletions(-)`, the
  split's last commit's (`docs/superpowers` is left out: the spec's
  amendment and this plan, whose patch blocks hold the one-space context
  lines `--check` would report); `check 0`; ` 7 files changed, 8
  insertions(+), 8 deletions(-)`, the dated lines alone; `11` (this plan's
  and Tasks 1 to 10's); `diffrule: ok 101 files`. After Step 10's fixes,
  the first and the third count by the fix's lines, which the ledger
  names. The replay printed each line as here (2026-12-20), on the split
  before the re-cut: the first ` 100 files changed, 6062 insertions(+), 20
  deletions(-)` (finding 2: not 6060), the third against `53e2e544`, and
  `diffrule: ok 100 files`; the re-cut adds the smoke test's 9 and 1 and
  ADR 0071's five lines (decision 17).
- [ ] **Step 9: The review** (R18; decisions 21 and 37). Three fresh
  read-only reviewers (subagents with no part in the work), started
  together, each reading the branch's diff from `fa4acd56`, the spec with
  its amendment, this plan and the records, for correctness against the
  spec, the Review Focus first (its 12 items):
  - **R, the Rust and the records:** Review Focus 2 to 8 and 10: the block
    kind, the link, the language server and the VS Code extension's smoke
    test, the inventory's scan, `errors.rs`'
    routes, the local index, the threads, `NOVA_INDEX` on every binary
    route (mutant 21 is caught by no check), the three lists' life, the
    exact texts and the playground, N and the differential, the scan's
    blind spots, the block kind's reach, what differs by system; and the
    records against spec §8 (`main`'s commits alone, citations that
    resolve, each date the commit's, the user's words byte for byte, the
    plan's path, no CI run named; ADR 0071 §13's binary cross-check
    sentence weighed against the record, Review Focus 10).
  - **A, pages E0001 to E0089** (Tasks 5 and 6, 34 pages), and **B, pages
    E0090 to P0002 and M0001 to M0017 and `docs/errors/README.md`** (Tasks
    7 to 9, 42 pages): **every page against the code that emits its
    code,** as Review Focus 1 says: its sites by `git grep -n
    '"<CODE>"' -- 'crates/*/src/*'`, its messages, notes and fixes; the
    title naming the family; the status line; the explanation true, and
    complete for an umbrella code; the example the smallest the reviewer
    can see; the fix the change a user would make; nothing promised beyond
    `docs/stability.md`. Each is told the doubts its pages carry (A:
    E0013's bound case, E0075, E0088's wording; B: E0601's and M0013's
    routes, M0005's in-process example, M0016's `index` route, E0091,
    E0902); a reviewer may run the built `nova` on a page's example in a
    scratch directory of its own under `$P/exec67b/`, and writes nothing in
    the repository. **No reviewer runs cargo or a test** (no `S`, `SH` or
    `cargo` command: the suite's directories are shared, Global
    Constraints); the examples test's result is read from its log, Step
    2's third run, `$P/exec67b/s11-c.txt` (its `Running tests/errors.rs`
    section), and, for a reading after Step 10's fixes, that step's
    `$P/exec67b/s11-fix-errors.txt`. **Every run of `nova` by a reviewer
    follows the one rule** (Global Constraints): the env file sourced in
    that tool call and then the reviewer's letter set, `NVTAG=R`,
    `NVTAG=A` or `NVTAG=B` (R's brief says `NVTAG=R`, A's `NVTAG=A`, B's
    `NVTAG=B`), then the command through `NV`, `NV <the
    repository>/target/debug/nova check` run from the scratch directory,
    the binary's path written in full, which sets `NOVA_INDEX` to the
    empty local `$P/exec67b/index-empty` and `NOVA_HOME` to the reviewer's
    own `$P/exec67b/nv-home-R`, `-A` or `-B`, made afresh, before `nova`
    starts, so that the three, running at once, never remove each other's
    home; never `nova` bare, and never with `NOVA_INDEX` unset, which
    means the default index on GitHub. An example of the `index` or
    `package` route needs the test's local index, which the empty one is
    not: the reviewer reads such a page against the examples test's log
    (`$P/exec67b/s11-c.txt`) instead of running it. Each reviewer's brief
    quotes this rule and its letter.
  Each writes its findings to `$P/exec67b/review-<R|A|B>.md`, each with
  its place and its severity, and changes nothing. If that write is
  refused, the reviewer puts its full report in its final message instead;
  the main session does not save a refused report, and restates the
  findings in the brief for Step 10's fixes.
- [ ] **Step 10: The review's fixes,** one pass. Each finding is fixed in
  the smallest way or answered in the ledger; every fix is test first
  where a test can show it (a page's example or fix by the examples test,
  red first on the old text where the finding says the example is wrong;
  a rule by a mutant); then what the fix touches runs again (below), and,
  after the commit, the mutants it touches. The records come before this
  step, so a fix that changes what a record says, or moves a line one
  cites, brings it (and `cites71.py`'s rows) up to date in the same
  commit, each record keeping the day Task 10 wrote. **A fix that adds a
  dated line** to a record adds a `HISTORY` row to `$P/exec67b/redate.sh`
  for it, finding that date by its own words as the other rows do, and
  records the row in the ledger; then `redate.sh --check` on a wrong day
  must still print `redate: FAILED`, and on the record's own day `redate:
  ok`. First the commit's message, which the checks read:

```sh
cat > "$P/exec67b/msg-67b-fix.txt" <<'EOF'
6.7b: the review's fixes

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  Then what runs again, with this step's labels, each tool call with
  `export RUST_BACKTRACE=1`, as in Steps 2 to 5: **for a page or
  `README.md` alone,** `S --test errors > "$P/exec67b/s11-fix-errors.txt"
  2>&1` and `S --test security > "$P/exec67b/s11-fix-security.txt" 2>&1`
  (the pages are no other test's input); **for a `.rs` file or
  `type_error.txt`,** Step 2's suite, Step 3's `SH` and checks, and, if it
  touches the renderer or the playground's text, Step 4; **for a record,**
  Step 5's records' checks. Always the checks' file rule and the lock.
  Expected: as in Steps 2 to 5, the counts up by any test the fix adds,
  each clean. Then, before the commit, Step 5's records' checks, with the
  message (`python3 -I "$P/exec67b/recchk71.py"
  "$P/exec67b/msg-67b-fix.txt"`, `BASE71` as there). Expected: as in Step
  5; `recchk: ok`, or, if the fix changed files outside the ten records,
  `FAIL files: not records: [...]` naming exactly those files, any other
  `FAIL` line being on one of them (code and pages the records' rule does
  not bind), each judged in the ledger, none on a record or the message.
  Then one commit, `6.7b: the review's fixes`: `git add -A`, `git status
  --short`, `git commit -F "$P/exec67b/msg-67b-fix.txt"`. No finding, no
  commit.

  Then the mutants the fix touches, on the committed tree: `mutants71.py`
  is brought up to date first for any mutant whose old text the fix
  changed (`--check` names the first whose old text is not there as asked;
  that one is brought up to date and `--check` run again, until it passes),
  each change in the ledger; then `--build` again if `security.rs` or
  `errors.rs` changed, and `timeout 590 python3 -I "$P/exec67b/mutants71.py"
  <the mutants the fix touches>`, as in Step 6; `netcut.sh` again if
  `errors.rs` changed. Expected: each as in Steps 6 and 7; nothing to
  commit. The results go in the ledger and in `mut/results.txt`, whose
  last line for each mutant Step 11 counts.
- [ ] **Step 11: The pull request, on the user's word** (decision 38).
  Write the body:

```sh
cat > "$P/exec67b/pr67b-body.md" <<'EOF'
## Summary

Phase 6.7b, the error index and the link in each diagnostic (spec `docs/superpowers/specs/2026-12-20-phase-6-7b-the-error-index-design.md` with its dated amendment of @AMENDED@; plan `docs/superpowers/plans/2026-12-20-phase-6-7b-the-error-index.md`; ADR 0071): the parts of the Phase 6 plan's documentation gate that say every code a diagnostic can carry has an error-index entry and each rendered diagnostic its link. `docs/errors/` has a page for each of the 75 codes the compiler, the lexer, the parser and the package manager emit, and one for E0088, retired, each with its title, whether it is an error or a warning, an explanation, an example the Rust compiler gives the code from, and the fix, which it compiles clean; `docs/errors/README.md` lists them. Every rendered diagnostic with a code now ends with one more note, `see https://sakeerin.github.io/nova/errors/<CODE>.html`, on every command and in the playground, and the language server sends the same address as `codeDescription`. The pages are Markdown here; 6.8 publishes them on the project site, and until then the address answers nothing. 6.7 is now four pull requests, as the maintainer chose: this one, then `std/dom` in std's documentation (6.7b2), then the references (6.7c). No language, std, command flag, dump or snapshot changes; the self-hosted compiler is untouched; no dependency changes.

## Changes

- `nova-diagnostics`: `ERROR_INDEX` and `code_url`, and the renderer's last note, `see <url>`, after every note and every fix's `help:` line; none for an empty code.
- `nova-lsp`: `codeDescription` on every published diagnostic and on the copy a quick fix names, from the same address.
- `nova-doc`: a new kind of code block, `nova,error=E0010` or `nova,fixed` (and `toml`), which `nova test --doc` neither runs nor warns about.
- `docs/errors/`: 76 pages and the index page.
- `crates/nova-cli/tests/security.rs`: every code the Rust sources emit outside tests has a page, and every page's code is emitted or the page is retired. `crates/nova-cli/tests/errors.rs` (new): every page's title, status and sections, the index's table, and every example compiled: the failing one gives its code and no other, the fix gives nothing, each rendered diagnostic ends with its link; E0091, which no program can give today, the one page without an example. The binary's runs use a local package index the test makes.
- The exact texts that hold the link: `doc_test.rs`' expected stderr and the playground's `type_error.txt`.
- The VS Code extension's smoke test reads the planted error's code as the language client now gives it, a link: `{ value, target }`, E0010 and its page.
- ADR 0071; `docs/stability.md`; `CONTRIBUTING.md`; `CHANGELOG.md`'s `[Unreleased]`; dated notes in the Phase 6 plan (6.7 in four pull requests), the master spec, the type system's error catalog and ADRs 0062, 0064 and 0065.

## Testing

- [x] `cargo test --workspace` passes: `@SUITE@` (passed, failed, ignored) here, with `RUST_BACKTRACE=1`, the one failure an IPv6 test this machine cannot run. Expected on CI: `3023 0 9`, `3020 0 9` and `2994 0 9` on Linux, macOS and Windows, one more test binary (`errors`).
- [x] `cargo test --workspace --test selfhost` passes: 73 passed, 3 ignored, in @SH@ s here.
- [x] `cargo fmt --all -- --check` passes.
- [x] `cargo clippy --all-targets --all-features -- -D warnings` passes, on the local stable, as does the Playground job's Clippy for wasm32.
- [x] `cargo clippy --all-features --test selfhost -- -D warnings` passes.
- [x] New tests added for new functionality: 10 in the workspace; @MUTANTS@ mutants, @ASEXPECTED@ as expected, and the `errors` binary run with the network cut, green.
- [x] CHANGELOG.md updated.
- `RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps`: no warning. The playground built for wasm32 and `node tests/playground/node.mjs`: green on the new `type_error.txt`. Rust 1.78: `cargo check --locked --workspace` under `-D warnings`, @MSRV@. The examples test: 148 examples on 74 pages, 134 in process and 14 by the binary, about 3.3 s on four threads here. No manifest, lock, workflow, `.nova` file or snapshot changes.

## Stability

- [x] Changes nothing the stability promise covers
- [ ] Changes std's public API or a command's `--help`: the snapshots are updated, and the diff is meant
- [ ] Needs an RFC (docs/rfcs/README.md): RFC ____
- [ ] Breaks the promise, or is an exception: recorded in CHANGELOG.md and an ADR

A diagnostic's words are outside the promise, and `docs/stability.md` now says the link each diagnostic ends with is among them: the address is not promised, though ADR 0071 records the intent never to move a page once the site publishes it. Its section on error codes gains that the error index has a page per code, a retired code's kept and marked retired, as it already said of a retired code's entry. `nova-doc`'s public `Block` gains a variant; the Rust crates' API is not promised. Every diagnostic's text gains one or two lines; no output is meant for machines yet.

## Phase Gate Criteria

Phase 6.7b's gate (spec §12), the plan's gate item 3, its error-index parts. Run here, on Linux: the inventory (every emitted code has a page, every page a code) and its mutants; every page's shape and every example, the failing ones giving their code alone at their severity and the fixes nothing, the link checked on each rendered diagnostic; the renderer's units, the exact texts and `nova check`'s link; the language server's `codeDescription` on both of its constructors and on every published diagnostic the suite reads; the new block kind; the playground's text under Node; fmt, Clippy, rustdoc, MSRV 1.78, the suite and `selfhost.rs`. Every page was read against the code that emits its code by the plan's fresh reviewers. For this pull request's CI to show, not yet run: the examples on Windows and macOS, and their time there; the Playground job's optimised build and its browser run; the MSRV job's wasm32 check of the playground; the VS Code extension's smoke test with the code as a link; the Test counts on three systems. Gate item 3's other parts are 6.7b2's (std's documentation tests with `std/dom`) and 6.7c's; the site that serves the pages is 6.8's.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  Then its figures, from this branch's last runs (Steps 2 to 6, or Step
  10's if it ran them again), all in one tool call, since the variables
  live in its shell alone:

  ```sh
  suite=$(cat "$P/exec67b/s11-a.txt" "$P/exec67b/s11-b.txt" "$P/exec67b/s11-c.txt" | grep '^test result' | awk '{p += $4; f += $6; i += $8} END {print p, f, i}')
  sh=$(grep -ho 'finished in [0-9.]*s' "$P/exec67b/sh-11.txt" | sed 's/finished in //; s/s$//')
  amended=$(sed -n 's/^## Amendment (\([0-9-]*\))$/\1/p' docs/superpowers/specs/2026-12-20-phase-6-7b-the-error-index-design.md)
  msrv="not run here, its index unreadable offline: CI's MSRV job settles it"; tail -n 1 "$P/exec67b/msrv.txt" | grep -q Finished && [ "$(grep -c '^warning\|^error' "$P/exec67b/msrv.txt")" = 0 ] && msrv="clean, offline"
  last() { awk -F '\t' '{last[$1] = $0} END {for (k in last) print last[k]}' "$P/exec67b/mut/results.txt" | grep -c -- "$1"; }
  asexpected=$(last ', as expected'); total=$(awk -F '\t' '{print $1}' "$P/exec67b/mut/results.txt" | LC_ALL=C sort -u | wc -l)
  echo "suite '$suite'; selfhost '$sh'; amended '$amended'; msrv '$msrv'; mutants $total, as expected $asexpected"
  sed -i "s/@SUITE@/$suite/; s/@SH@/$sh/; s/@AMENDED@/$amended/; s/@MSRV@/$msrv/; s/@MUTANTS@/$total/; s/@ASEXPECTED@/$asexpected/" "$P/exec67b/pr67b-body.md"
  grep -c '@[A-Z_]*@' "$P/exec67b/pr67b-body.md"
  grep -cE '`[0-9]+ [0-9]+ [0-9]+` \(passed|3 ignored, in [0-9.]+ s here|amendment of 20[0-9]{2}-[0-9]{2}-[0-9]{2};|; [1-9][0-9]* mutants, [1-9][0-9]* as expected|-D warnings`, (clean|not run)' "$P/exec67b/pr67b-body.md"
  ```

  Expected: `suite '3022 1 9'; selfhost '<Step 3's time>'; amended '<the
  plan's commit's day>'; msrv 'clean, offline'; mutants 27, as expected
  27`, or this run's own figures, none empty; then `0` (no placeholder
  left) and `5` (the five lines hold values where the placeholders were;
  an empty variable fails this count). Any other count: the body is
  written again from its here-document and this block run again, in one
  tool call. If Step 10 added tests, the "Expected on CI" counts and the
  new tests' line are brought up to date first, and recorded in the
  ledger; a fix commit adds a line under Changes. Check it: no local path
  (`grep -c '/tmp\|/home\|/root\|exec67b' "$P/exec67b/pr67b-body.md"`
  prints 0), no inner attribute (`grep -c '#!\[' ...` prints 0), no
  person, no model identifier, the last three lines as written.

  Then the main session asks the user for the push and the pull request,
  with the branch's head and the figures. **Stop here until the user
  answers.** On their word, each a command of its own:

  ```sh
  git push -u origin claude/loving-archimedes-frtf5q-67b
  gh api -X POST 'repos/{owner}/{repo}/pulls' -f title='Phase 6.7b: the error index, and the link in each diagnostic' -f head=claude/loving-archimedes-frtf5q-67b -f base=main -F body=@"$P/exec67b/pr67b-body.md" --jq '.number, .html_url, .head.sha, .draft'
  gh api 'repos/{owner}/{repo}/pulls/<n>' --jq .body > "$P/exec67b/pr67b-body-back.md"; diff "$P/exec67b/pr67b-body.md" "$P/exec67b/pr67b-body-back.md" > "$P/exec67b/pr67b-body-diff.txt"; echo "diff $?"; tail -n 3 "$P/exec67b/pr67b-body-back.md"
  gh api 'repos/{owner}/{repo}' --jq '.owner.login, .name'
  ```

  The push is retried with backoff on a network error (2, 4, 8, 16 s, four
  times). Expected: the pull request's number and address, the head's 40
  hex digits (`git rev-parse HEAD`'s) and `false` (not a draft, R20); then
  `diff 1`: the server is expected to rewrite the body's last lines
  (decision 33; on #161 and #167 they came back as the session's address,
  a rule and the server's own "Generated by" line), `pr67b-body-diff.txt`
  showing those lines and nothing else. The one re-send follows the plan's
  rule (decision 33): if the body came back changed, `gh api -X PATCH
  'repos/{owner}/{repo}/pulls/<n>' -F body=@"$P/exec67b/pr67b-body.md"
  --jq .number` once, the read-back and `diff` again, and the main session
  tells the user what the body says, whatever it is; no more sends. Then
  `subscribe_pr_activity` with the owner and the repository the last
  command printed, and the number. A 403 from the proxy on any of these is
  a denial: the main session tells the user and stops.
- [ ] **Step 12: CI on the pull request.** When the run finishes (the
  subscription wakes the session), the main session finds CI's run for the
  head (Conventions: `ci.yml`, `event=pull_request`, the run whose
  `head_sha` is the head's) and its jobs, and checks which workflows ran
  for the head (`actions/runs?head_sha=`: CI's and the Release
  workflow's pull-request run, no other, decision 32); the helper
  (Conventions), given each run's id and its jobs' ids, writes
  `$P/exec67b/ci-<run>.txt`. Expected (decision 32; spec §4 and the
  amendment's item 19):
  - **21 jobs, all green.** Test: `3023/0/9`, `3020/0/9` and `2994/0/9` on
    Linux, macOS and Windows (`main`'s `3013/0/9`, `3010/0/9` and
    `2984/0/9` at `7931762d`, with the ten new tests on each: none is
    limited to a system; the IPv6 test passes there), 120 `test result:`
    lines each; the `errors` binary's `test result: ok. 2 passed` on each,
    its time in the ledger; the advisory `--ignored` step as on `main`
    (macOS's three GC and task-root tests may fail there, advisory and
    old). **Clippy** (three legs): both Clippy runs and the `cargo doc`
    step `Finished`, no warning. **MSRV (1.78):** `Finished`, about `main`'s
    49 s. **Selfhost:** as on `main`, the bootstrap S1 == S2 == S3, about
    `main`'s 7,792,288 bytes, N's `.ll` 13,046,383. **Playground:** green,
    `node.mjs` and the browser run on the new `type_error.txt`, the module
    within its budget, about `main`'s size. **VS Code extension:** green
    with the smoke test's new assertion, run for the first time there
    (`shows the planted error's diagnostic` passing): the client gave
    E0010's code as `{ value, target }`, its target E0010's page. **A
    red there** on that test means the client gives the
    code otherwise than vscode-languageclient 10.1.2's converter as read
    (the amendment's item 19), or the server sent that diagnostic no
    `codeDescription`, or `Uri.toString()` wrote the page otherwise: the
    helper copies the assertion's output, the diagnostics as JSON, into
    the summary; it goes to the user, and a fix waits for their word (a
    forward commit, below), never a weaker assertion without that word.
    **Browser, Installed nova, Packaged nova, Rustfmt, Dependencies:**
    green, their figures about `main`'s.
  - **Release, its pull-request run** (`release.yml:26`, the smoke test
    under `tools/vscode-nova/`): Build (four targets), Package the VS Code
    extension, Write std's documentation site and Prepare the release, 7
    jobs green; Advisories, Attest and Publish skipped (tag-only); nothing
    published. A job that is not green goes to the user with its lines.
  - **What Windows and macOS report** (spec §4, §9 risk 5; decision 42):
    a failing page there, its lines copied by the helper into the summary,
    goes to the user with the job's lines, and a fix waits for their word
    (below); the `errors` binary's times on the three systems go to the
    ledger and to the user with the gate, not into ADR 0071 (its §13's
    figures are local, and say CI's come with the pull request).
  - **A job GitHub cancelled with no runner:** the main session asks the
    user, and on their word re-runs the run's failed jobs once
    (Conventions, "Writes").
  - **Any other failure or difference** from these figures: the helper
    copies the failing test's output into the summary; the main session
    reports it to the user, and a fix waits for their word: a forward
    commit, test first, as in Step 10, the records brought up to date in
    the same commit. Its message first, then its subject set to what it
    fixes in place of the angle brackets' words, each a command of its
    own:

```sh
cat > "$P/exec67b/msg-67b-ci.txt" <<'EOF'
6.7b: <what this pull request's CI showed, fixed>

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

    `sed -i '1s/<.*>/WORDS/' "$P/exec67b/msg-67b-ci.txt"` with the subject's
    words, which hold no `/`, `&` or backslash, then `head -n 1
    "$P/exec67b/msg-67b-ci.txt" | grep -c '[<>]'`, which prints `0`, and
    `head -n 1 "$P/exec67b/msg-67b-ci.txt"`, the subject as meant. Then,
    before the commit, what runs again, as Step 10 lists it for the files
    the fix changes, always the checks' file rule and the lock, and the
    message's check, `python3 -I "$P/exec67b/recchk71.py"
    "$P/exec67b/msg-67b-ci.txt"` with `BASE71` as in Step 5 (Expected as in
    Step 10); Step 5's other records' checks if it touches a record, with a
    `HISTORY` row in `redate.sh` if it adds a dated line; and the mutants
    whose files it changes, after the commit, as in Step 10. Then `git add
    -A`, `git status --short`, `git commit -F "$P/exec67b/msg-67b-ci.txt"`,
    the push on the user's word, and this step again.

  The figures go in the ledger.
- [ ] **Step 13: The merge, on the user's word** (decision 39).
  - The main session asks the user to merge, with CI's figures and what
    Windows and macOS reported. **Stop here until the user answers.**
  - **Has `main` moved?** `git fetch origin main` (retried with backoff),
    then `git rev-parse origin/main`, which must print the 40 hex digits of
    `7931762d`, the spec commit's parent (`git rev-parse 7931762d` prints
    them). If it prints another, `main` moved (a Dependabot update, as on
    2026-12-19): stop, and the main session asks the user, with `git log
    --oneline 7931762d..origin/main`; `main`'s ruleset asks for the branch
    up to date, and nothing is merged until they answer.
  - **The merge,** each a command of its own:

    ```sh
    gh api 'repos/{owner}/{repo}/pulls/<n>' --jq '.head.sha, .state, .mergeable'
    git rev-parse HEAD
    gh api -X PUT 'repos/{owner}/{repo}/pulls/<n>/merge' -f merge_method=rebase -f sha="$(git rev-parse HEAD)" --jq '.merged, .sha'
    ```

    Expected, in the commands' order: the head's 40 hex digits, `open` and
    `true`; the same 40 hex digits; then `true` and `main`'s new head.
    `.mergeable` can read `null` while GitHub computes it: then read it
    again with the first command in the next tool call, and again on the
    next event, never with a `sleep`, and merge only once it reads `true`.
    Never auto-merge. Then `unsubscribe_pr_activity` for the pull request.
  - **Then `main` again:** `git fetch origin main` (retried with backoff);
    `git diff --stat HEAD origin/main` prints nothing (the merged tree is
    the branch's), and `git log --format='%H %s' 7931762d..origin/main`
    lists the pull request's commits (the spec's approval, this plan's,
    Tasks 1 to 10's, and the review's and CI's fixes if any), each with a
    new hash; `main`'s hashes go in the ledger.
  - **If a fetch is refused** (by a permission or safety rule, or a network
    error after the retries), read only: `gh api
    'repos/{owner}/{repo}/commits/main' --jq '.sha, .commit.tree.sha'`
    gives `main`'s head and its tree, which stand for `origin/main` in the
    checks above (before the merge, its head against `7931762d`; after it,
    its tree against `git rev-parse 'HEAD^{tree}'`). Record the refusal and
    the comparison in the ledger.

## After the merge

### Task 12: `main`'s CI, the checks on `main`, and 6.7b's gate

- [ ] **Step 1: `main`'s CI.** Arm a check-in (`send_later`, about 20
  minutes; Conventions); when it fires, find `main`'s CI run for the merged
  head (the runs of `ci.yml` with `branch=main&event=push`, the one whose
  `head_sha` is `main`'s head after Task 11, Step 13), read its `status`
  and `conclusion`, and arm another check-in if it is not `completed`. It
  is accepted by its conclusion, `success`, and its tree: `git diff --stat
  HEAD origin/main` prints nothing, or, if the fetch was refused, the tree
  of `gh api 'repos/{owner}/{repo}/commits/<its head_sha>' --jq
  .commit.tree.sha` is `git rev-parse 'HEAD^{tree}'`. The helper summarises
  its logs as for Task 11, Step 12; the figures go in the ledger, each
  against Task 11, Step 12's (the same counts, 21 jobs, the `errors`
  binary and its times on three systems, the Playground job, the MSRV
  job's time, the bootstrap's size). The Benchmarks workflow runs, as after
  every merge.
- [ ] **Step 2: The checks on `main`.** On a detached `origin/main` (`git
  checkout --detach origin/main`, then back to the branch; if the fetch was
  refused, on the branch itself, whose tree Step 1 found to be `main`'s),
  each a command of its own:

  ```sh
  dfchk "Task 12 Step 2, before the build"
  cargo build --locked --workspace
  cargo test --locked --workspace --no-run
  cleantmp; dfchk "Task 12 Step 2, before the gate's tests"
  S --test errors --test security > "$P/exec67b/main-gate.txt" 2>&1; echo "exit $?"; grep '^test result' "$P/exec67b/main-gate.txt" | awk '{p += $4; f += $6; i += $8; n += 1} END {print p, f, i, n}'
  dfchk "Task 12 Step 2, before cargo doc"
  RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps > "$P/exec67b/main-doc.txt" 2>&1; echo "exit $?"; grep -c '^warning\|^error' "$P/exec67b/main-doc.txt"
  python3 -I "$P/exec67b/diffrule71.py" fa4acd56 HEAD | tail -n 1
  sha256sum Cargo.lock
  python3 -I "$P/exec67b/cites71.py" | tail -n 1; RECORD="$P/s65-answers.md" python3 -I "$P/exec67b/thai71.py" | tail -n 1
  git status --short
  ```

  and Task 11, Step 5's first record check (`redate.sh --check` on ADR
  0071's day). Expected: each `Finished`; `exit 0` and `24 0 0 2`
  (`errors.rs`' 2 and `security.rs`' 22, or more by Task 11's fixes);
  `exit 0` and `0`; `diffrule: ok 101 files` (or Task 11's count);
  `b21f30d1...`; `cites: ok 10, paths 23` and `thai: ok 14`; nothing from
  `git status --short`; and `redate: ok 8 places, 6 history`. Then back to
  the branch, and `cleantmp`.
- [ ] **Step 3: The gate** (spec §12, decision 41), for the user, item by
  item, from the ledger: merged by rebase on their word, CI green on the
  pull request and on `main`'s merged commit; the plan's gate item 3, its
  6.7b parts (`docs/phase-6-plan.md:56-57`): every code a diagnostic can
  carry has an error-index entry, the 75 emitted codes' pages and E0088's
  retired, held by `every_emitted_code_has_a_page_and_every_page_a_code`;
  each rendered diagnostic its link, held by the renderer's units, the
  exact texts, the examples' rendered text and `run_tests.rs`' assertion;
  the language server's `codeDescription`, held by
  `both_constructors_link_the_code_s_page` and `lsp.rs`' `codes`, and in
  the editor by the VS Code extension's smoke test (CI's); every
  page's example giving its code and its fix compiling clean, through S0
  (M7, Fix), E0091 the one exception, held by
  `every_example_gives_its_code_and_every_fix_none`, on three systems, with
  what Windows and macOS reported and, if a page needed it, its forward fix
  (decision 42); the pages' shape and the index page held by
  `every_page_has_its_title_status_and_sections`; the block kind known to
  `classify` and neither run nor warned about by `nova test --doc` (M4);
  the link last, `see <url>`, none for an empty code (M2); the playground's
  text with it (M3); every page read against its code by the fresh
  reviewers (R18); fmt, Clippy, rustdoc, MSRV 1.78 and the package gate;
  the differential on three systems and the bootstrap, S1 == S2 == S3; ADR
  0071 and spec §3.6's notes merged, the plan's 6.7 amended into four pull
  requests (M1), `docs/stability.md` saying what the index is and that its
  address is not promised (URL promise). The `errors` binary's times on
  three systems go to the user with the gate, from the ledger, for a later
  record. Gate item 3's other parts are 6.7b2's (std's documentation tests
  with `std/dom`) and 6.7c's (the references' doc tests); the book and the
  site, gate item 4's error index on the site among them, are 6.8's. The
  research's one network request (decision 20) was told to the user on
  2026-12-20; the gate does not tell it again. Then 6.7b2 waits for the
  user's word.
