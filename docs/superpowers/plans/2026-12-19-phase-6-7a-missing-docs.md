# Phase 6.7a, missing_docs on every library crate, Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use
superpowers:subagent-driven-development (recommended) or
superpowers:executing-plans to implement this plan task-by-task. Steps use
checkbox (`- [ ]`) syntax for tracking.

**Goal:** the plan's 6.7a as the user's L1 cuts it, "`missing_docs` on
every library crate, its gaps filled" (`docs/phase-6-plan.md:810-811`),
the Rust part of gate item 3 (`:55-56`), as the spec has it on the user's
L1 to L8: `#![deny(missing_docs)]` at the root of all 22 library crates,
the three unpublished ones among them, after each root's `unsafe_code`
attribute with the comment "Every public item has a doc comment (ADR
0070)." (L5); the 755 gaps rustc reports filled, mostly one line per field
and variant saying what it holds, no item's visibility changed (L6, L8);
`every_library_denies_missing_docs` in `crates/nova-cli/tests/security.rs`,
holding that every library root denies the lint and that nothing else in a
library's sources names it, empties a doc or hides an item (L5, and the
user's word on U2 and U3); `cargo doc --locked --workspace --no-deps` under
`RUSTDOCFLAGS: -D warnings` as a step of the Clippy job on its three
systems, held by rule 9 of the workflows' test, after rustdoc's 71 warnings
at `07027df9` are fixed in comments but the seven in `nova build --help`'s
text, allowed on `BuildCmd` alone by the user's word (L7, R7, R10); the
review reading every new doc line against the code (L7); ADR 0070, 6.7 in
three pull requests (L1), `CONTRIBUTING.md`, the CHANGELOG and the dated
notes. One pull request. `nova-cli` and `nova-bench-http`, binaries alone,
are untouched (L5). No change to the language, std, the CLI, any
diagnostic, any dump or any snapshot; no crate, tool, action or lock line.
After the merge, on the user's word: `main`'s CI, the checks on `main` and
spec §12's gate; then 6.7b waits for the user's word.

**Architecture** (S0 is the Rust compiler under `crates/`, N the Nova
compiler under `selfhost/`; one task a commit of spec §7's cut, items 3 to
14, with the review's fixes, item 15, in Task 13):
- **Task 1, the test:** `security.rs`' reader of crate roots giving each
  root's kind, library or binary; its lint readers taking the lint's name;
  `every_library_denies_missing_docs` with `NOT_YET`, the 14 libraries still
  to document, and rule 2's four forms (a level, a `cfg_attr` at any level,
  an empty doc, `#[doc(hidden)]`); the unit's `missing_docs` cases and
  `rule_2_reads_the_lint_s_attributes_and_empty_or_hidden_docs` (the tests
  block); the attribute at the eight roots with no gap, `nova-bundler`,
  `nova-codegen-cranelift`, `nova-codegen-llvm`, `nova-codegen-wasm`,
  `nova-doc`, `nova-lsp`, `nova-test` and `std/lib.rs` (the code block).
- **Task 2, `nova-ast`:** its attribute and its 219 gaps, off `NOT_YET`.
- **Task 3, `nova-hir`:** 147.
- **Task 4, `nova-mir`:** 97.
- **Task 5, `nova-lexer`:** 96.
- **Task 6, the resolver, the type checker and the parser:** 45, 9 and 16.
- **Task 7, the diagnostics, the driver and the formatter:** 36, 8 and 6.
- **Task 8, the package manager and the index:** 29 and 27.
- **Task 9, the runtime and the playground:** 13 and 7, and `NOT_YET`
  removed with its loop, the test's final form.
- **Task 10, rustdoc's warnings:** 64 fixed in 61 doc lines of 14 files, and
  `#[allow(rustdoc::invalid_html_tags)]` on `BuildCmd` with its two-line
  comment, `nova build --help` unchanged (the user's word).
- **Task 11, rustdoc in CI:** rule 9 of
  `the_workflows_are_pinned_read_only_and_wired` (the tests block), then the
  Clippy job's step (the code block, 8 lines of `ci.yml`).
- **Task 12, the records:** ADR 0070 (new), `CHANGELOG.md`'s
  `[Unreleased]`, `CONTRIBUTING.md`, and dated notes in the Phase 6 plan,
  the master spec and ADR 0062; their own days by `redate.sh`.
- **Task 13, the verification, the mutants, the review, the pull request
  and the merge:** the suite as CI's jobs run it, `selfhost.rs`, fmt, both
  Clippy commands, the wasm32 Clippy, Rust 1.78, `cargo doc` with warnings
  denied, the diff rule and the records' checks at the last commit; the 26
  mutants; one fresh review and its fixes; the push and the pull request on
  the user's word; CI on it; the merge by rebase on the user's word.
- **After the merge, Task 14:** `main`'s CI, the checks on `main`, and spec
  §12's gate for the user.

**Tech Stack:**
- Rust (MSRV 1.78, edition 2021) for the doc comments, the 22 attributes,
  `BuildCmd`'s allow and the test; the workflow's YAML read as text by the
  test; Python 3 and bash for this plan's checks (PyYAML 6.0.1 here, as
  `python3 -I` reads it, the system's, local only, to read the step once;
  a plain `python3` reads the user site's 6.0.3 first: the replay's
  finding 1, decision 23).
- **No new crate, and no lock change:** no manifest changes, and
  `Cargo.lock`'s sha256 is
  `b21f30d13219b7313eed2c08d60796d84afaffa8b292b7d70fc5ccc1813043d7` at
  `3dd19405`, at every task and at the last commit, 6.6's lock as merged.
- **No new tool or action:** rustdoc ships with the toolchain the Clippy
  job installs; the step uses no action, cache or flag beyond `RUSTDOCFLAGS`.

**Spec:**
`docs/superpowers/specs/2026-12-19-phase-6-7a-missing-docs-design.md`,
approved by the user on 2026-12-19 with R1 to R15 (`3dd19405`), with its
dated amendment, which this plan's commit appends, dated that commit's day
(decision 27).
- Read its header, §1 to §12, and the amendment, before Task 1.
- The user's decisions are decisions 1 to 13 here: L1 to L8, the answers on
  R10, R7 and the spec, and the answers on `BuildCmd`'s warnings and on U2
  and U3; the main session's rulings and checks on the prototype and the
  split, of 2026-12-19, are decisions 14 to 19.

**Base:** `3dd19405` ("docs: the Phase 6.7a spec is approved"), on `main`
`07027df9` (6.6 merged at `e5901d9c`, #161, ADR 0069, then five Dependabot
updates of `tools/vscode-nova`, #162 to #166, and their inventory line).
The whole suite there gives `3010 1 9 119` by the prototype's part 3
counting (`1376 1 8` in 24 result lines, `2 0 0` in 22 and `1632 0 1` in
73, the IPv6 test the only failure): 6.6's last run at `e5901d9c`, and
`e5901d9c..07027df9` changes no `.rs` file (the extension's npm files and
`dependencies.md`'s row alone); `selfhost.rs` 73 passed and 3 ignored
(`SH`, apart). The third run of `S` takes three globs from Task 0 on:
`security.rs` is 6.6's and exists at the base. `Cargo.lock`'s sha256 is
`b21f30d1...`. The branch is `claude/loving-archimedes-frtf5q-67a`, local,
never pushed, at `3dd19405`, then this plan's commit (decision 27).

**Checked on 2026-12-19 and 2026-12-20, before
execution:**
- **The prototype** (spec §6), on a local branch, `proto/6-7a`, from
  `3dd19405`, never pushed, offline, in four parts and the main session's
  steps, each part checked by the main session against its logs:
  part 1 `625070d4`, the 22 attributes, red by the count; part 2, the docs,
  three agents in worktrees of their own, cherry-picked as `fe29036f` (ast),
  `03f2cad2` (hir), `0afc1a53` (mir), `5dd880e0` (lexer), `cf45ddb0` (the
  parser, the resolver and the type checker), `54b2b1fb` (the diagnostics,
  the driver and the formatter), `1c116066` (the package manager and the
  index), `cf49c3ec` (the runtime and the playground), and `6b705e64`
  (rustdoc's 64 fixes); `afc6a7ad`, `BuildCmd`'s allow, by the user's word
  (decision 12); part 3 `ceb052cc` (the test) and `f634ea75` (the CI step
  and rule 9); part 4 `28d52fff` (U1 to U3 closed, test first, by the
  user's word: decision 13) and `b8c92a92` (the records); then the main
  session's `247dbac8` (the records' own dates as `2026-12-..`) and
  `e1b1cc36` (ADR 0070's References naming this plan's path), the fixed
  tip, tree `664b1430`. Against `07027df9`, `docs/superpowers` aside, 65
  files, 1,726 lines added and 140 removed; without the records 59 files,
  1,312 and 138: the attributes 45, the docs 830 and 33, rustdoc's fixes 61
  and 61, `BuildCmd`'s allow 3, the test 365 and 44, the CI step 8.
- **The prototype's figures** (each the record's, on this machine, stable
  1.97.0, debug builds): rustdoc 1.97.0's warn-by-default lints, by
  `rustdoc -W help`, exactly the spec's seven (`bare_urls`,
  `broken_intra_doc_links`, `invalid_codeblock_attributes`,
  `invalid_html_tags`, `invalid_rust_codeblocks`,
  `private_intra_doc_links`, `redundant_explicit_links`), none
  deny-by-default. `cargo doc --locked --workspace --no-deps` under
  `RUSTDOCFLAGS=-D warnings` on `07027df9`: exit 101, stopping at the
  runtime; without it, `--keep-going`: 71 warnings on 69 doc lines,
  `private_intra_doc_links` 41, `broken_intra_doc_links` 22,
  `invalid_html_tags` 8; `nova-runtime` 57, `nova-cli` 8, `nova-resolver`
  2, and one each in `nova-codegen-wasm`, `nova-driver`, `nova-index` and
  `nova-typeck`; `nova-bench-http` none: under R10's line, so no question
  went to the user (decision 18). With the 22 attributes, rustc's 755, by
  crate, kind, file and line the research's list exactly, once the roots'
  line shift is undone (counted under `--cap-lints=warn`, since a plain
  `cargo check --workspace --lib` stops after `nova-diagnostics`' 36,
  which every other library but `nova-std` needs); `--all-targets` 1,510,
  each twice (the library and its `cfg(test)` build), nothing else; the
  binaries under `-W missing_docs` 0; wasm32, the nine crates the
  playground builds, 672, Linux's for them. `cargo doc` cold, in an empty
  target with the dependencies' check builds, 17.3 to 18.4 s, median 17.7
  s; after a `cargo check`, under `-D warnings` at the end, 3.07 to 3.17 s,
  median 3.12 s (part 3), and 2.64 to 2.72 s without it on `07027df9`
  (part 1); with nothing to do, 0.16 s. Part 3's suite `3011 1 9 119`, the
  test the one more, before U1 to U3's unit; the doc tests 2 before and
  after; `SH` 73 passed, 3 ignored, 164.3 s; Rust 1.78's check offline
  under `-D warnings`, 28.5 s cold, 157 units, 297 MiB of target, removed;
  the wasm32 Clippy 4.3 s. Part 4's `security` binary 20 tests, about 1.2
  s.
- **The prototype's mutants:** part 3's 24, then part 4's 26 with U1 to U3
  closed and U1.2 and U2.2 added, every one as expected, the tree clean
  after each (`$P/proto67/p4/mut/results.txt`); before rule 2 was
  extended, U1, U1.2, U2, U2.2 and U3 each passed the test and the
  compiler (part 4's `--before` run). Decision 31.
- **The split** (decision 21): a local branch, `split/6-7a-p`, from
  `3dd19405`, one commit a patch, fourteen patches: Task 1 `1f01976e`
  (`t1-tests`) and `ac17a444` (`t1-code`); Tasks 2 to 9 `cbc4988b`,
  `5a5e4b00`, `a73a8eff`, `29fdf378`, `d18103fb`, `71269a31`, `f062ad97`
  and `c17c933f` (`t2-docs` to `t9-docs`); Task 10 `3451834a`
  (`t10-rustdoc`); Task 11 `6984afb5` (`t11-tests`) and `e343f480`
  (`t11-code`); Task 12 `21417392` (`t12-records`, cut again from
  `89a4f030` after `e1b1cc36`: the one line naming this plan's path), its
  tree `664b1430`, the prototype's. Every patch applies with plain
  `git apply`, in order, on `3dd19405`, printing nothing
  (`$P/split67/patches/SHA256SUMS.txt`, fourteen `OK`); 5,067 lines in
  all; no added line holds a CR, trailing whitespace or a backslash-u
  escape. The lock `b21f30d1...` at `3dd19405` and at the tip.
- **The reds and the greens,** at each commit of the split, detached, on
  2026-12-19 (`$P/split67/runs/`; decision 22):
  - **Task 1's tests** `1f01976e`: the test build clean (24.4 s);
    `S --test security` 19 passed, 1 failed,
    `every_library_denies_missing_docs`, "panicked at
    crates/nova-cli/tests/security.rs:1096:5", naming the eight roots, each
    "the root's missing_docs is none". **Its code** `ac17a444`: `cargo check
    --workspace --all-targets` no warning; `security` 20 passed; `S`
    `1376 1 8` (24), `2 0 0` (22) and `1634 0 1` (73): `3012 1 9 119`, the
    IPv6 test the one failure; `SH` 73 passed, 3 ignored, 171.12 s; fmt, both
    Clippy commands (0.13 and 0.11 s, after the split's first Clippy runs,
    8.54 and 1.61 s at `1f01976e`), the lock, no `.snap.new`.
  - **The docs' reds,** each a throwaway at the block's parent, the group's
    roots as `625070d4` has them, restored after, the tree clean:
    `cargo check -p CRATE --lib` exit 101, `nova-ast` 219, `nova-hir` 147,
    `nova-mir` 97, `nova-lexer` 96, `nova-parser` 16 (then `nova-resolver`
    45 and `nova-typeck` 9, each run alone, the parser's failure blocking
    them in one run), `nova-diagnostics` 36 (then `nova-driver` 8 and
    `nova-fmt` 6, alone), `nova-pm` 29 (then `nova-index` 27, alone),
    `nova-runtime` 13 and `nova-playground` 7, each "error: could not
    compile `CRATE` (lib) due to N previous errors". **Their greens**
    `cbc4988b` to `c17c933f`: `cargo check --workspace --all-targets` no
    warning, `security` 20 passed, fmt, both Clippy commands, the lock, no
    `.snap.new`; at `c17c933f` (Task 9) `S` `3012 1 9 119` and `SH` 73, 3,
    164.11 s.
  - **Task 10** `3451834a`: at its parent, `cargo doc -D warnings` exit 101,
    "error: could not document `nova-index`" first (`http.rs:86`, `[::1]`),
    and without `-D`, `--keep-going`, the 71 warnings by crate as part 1
    counted them; at `3451834a`, exit 0, 24 crates documented, no warning;
    the checks clean.
  - **Task 11's tests** `6984afb5`: `security` 19 passed, 1 failed, "1
    breach(es) of the workflows' rules (spec §3.9):" and "ci.yml:450: rule
    9: the job `clippy` runs `cargo doc --locked --workspace --no-deps` 0
    times, not once, with `RUSTDOCFLAGS: -D warnings` in its step's
    `env:`", part 3's red line for line. **Its code** `e343f480`: 20 passed.
  - **Task 12** `89a4f030`, as first cut: the checks clean; `security` 20;
    `S` `3012 1 9 119` (131 and 259 s for the first and third runs); `SH` 73,
    3, 164.84 s; Rust 1.78 offline exit 0, 23.20 s; the wasm32 Clippy clean;
    `cargo doc -D warnings` exit 0, 5.2 s, no warning; `recchk: ok` (416
    lines, with the split's copy that leaves the placeholder to
    `redate67s.py`), `cites: ok 10, paths 13`, `thai: ok 13`, the
    placeholder exactly at the four places (`redate67s.py`, ok 4). Its cut
    again, `21417392`, adds the one References line; its patch checked by the
    main session (no CR, no trailing whitespace, no backslash-u escape).
  - The lowest disk reading of the split, 13,029 MiB, as the split
    agent's report gives it (not in `$P/split67/runs/`; the notes give
    13,031 MiB at the split's start); this machine read 16,766 MiB on
    2026-12-19 as this plan was written.
- **The rehearsal and the replay** (decision 23), this plan's text, its
  patches inlined (`$P/plan67/plan-inlined.md` as it was then, kept as
  `plan-inlined.pre-p3.md`, the text the replay's `4bd562d8` committed;
  decision 23 says what changed since), followed on a local
  branch from `3dd19405`, `replay/6-7a`, in place of this plan's branch,
  the rehearsal before it in detached worktrees (removed after; no build
  there):
  - **The rehearsal,** two runs on 2026-12-19
    (`$P/plan67/rehearsal-same.log` and `$P/plan67/rehearsal-turn.log`, the
    tools in `$P/plan67/rehearsal/`): 156 of the plan's commands and 26 of
    the rehearsal's own, each checked against the plan's text, the 19
    here-documents up to Task 12 and the 14 blocks each used once, in
    order. Every day 2026-12-19: the plan's commit and its heading on that
    day; Tasks 1 to 11's trees `ac17a444`'s to `e343f480`'s exactly,
    `docs/superpowers` aside; Task 12's `21417392`'s but for the four
    dated lines, 2026-12-19. Across a turned day: the plan's heading dated
    at 23:59 and committed after midnight, the count `0` and the days
    `2026-12-20` and `2026-12-19`, set right by the step before Task 0's
    turned-day commands (one amendment, then the commit's day twice); Task
    12's records dated and checked before midnight and committed after,
    `redate: FAILED`, then Step 5's turned-day commands as written:
    `redate: ok`, four `M`, the amended commit with the first's `Date:`,
    nothing, `redate: ok`, `recchk: ok` and ` 4 files changed, 4
    insertions(+), 4 deletions(-)`, the four lines 2026-12-20. In both:
    `recchk70.py` `418 lines read, 3 hex words, 4 branch names (the
    records'), 2 pull request references, 4 names built, 0 pending`;
    `cites: ok 10, paths 14`; `thai: ok 13`; `exit 0 256 lines`; `0.5.0
    unchanged 627 lines`; Task 13, Step 6's lines as there; each run's last
    line `treecheck: ok`.
  - **The replay's commits:** the plan's `4bd562d8` on 2026-12-19 (UTC),
    its heading `## Amendment (2026-12-19)`, count `1`; Task 0 and Task 1's
    Steps 1 to 3 the same day; then the user's "pause", the replay stopped
    in Task 1's Step 4 with its two blocks applied, uncommitted; on
    2026-12-20, after the user's "continue", the main session found that
    tree `ac17a444`'s outside `docs/superpowers` and kept it, and the
    replay ran Step 4 again from its build. Tasks 1 to 12, all on
    2026-12-20: `e166c012`, `5e6b7176`, `3d5394e7`, `92437a72`, `f61d30f0`,
    `ed388cde`, `9781402c`, `baf644dd`, `c9c40636`, `b704a446`, `87198d8c`
    and `02b09c3d`. Each tree its split commit's outside
    `docs/superpowers`, `git diff --stat` empty, Task 12's but for the four
    placeholders, written 2026-12-20, its commit's day (decision 24).
  - **Every red and green** as the tasks give them, on this machine, each
    step's figures and times in its Expected ("The replay printed"): `S`
    `3010 1 9 119` at Task 0 and `3012 1 9 119` at Tasks 1, 9 and 13, the
    IPv6 test the one failure; `SH` 73 passed and 3 ignored, 163.54 to
    170.91 s; each docs red its crate's count, 219 down to 6; Task 1's,
    Task 10's and Task 11's reds line for line; every check clean, the diff
    rule's figures each task's; no test or code differed, and no task
    stopped. The lowest disk reading 14,201 MiB.
  - **Task 13, Steps 1 to 6,** at `02b09c3d` on 2026-12-20, under
    `RUST_BACKTRACE=1`: `S` `3012 1 9 119`, `stack backtrace` `1`; `SH`
    73, 3, 166.78 s; the check, fmt, both Clippy commands, the wasm32
    Clippy, `nova fmt` and `cargo doc` with warnings denied clean; the diff
    rule `ok 57 files`; Rust 1.78 offline `exit 0`, 34.48 s cold; the
    records' checks ok; the 26 mutants `26 25 1 26`, with finding 4's line
    fixed, the tree clean after each; ` 65 files changed, 1726
    insertions(+), 140 deletions(-)`, `check 0`, the four dated lines and
    `13`. Steps 7 to 11 and Task 14 are the main session's and the user's,
    and were not replayed.
  - **What it found,** four points, this plan's text and its script, none
    the code, each fixed here (decision 23): PyYAML's version, read without
    `-I` (finding 1); "doc lines" where the figures were lines added
    (finding 2); the order of Task 10's two `test result` lines (finding
    3); and `mutants70.py --build`, which emptied `security.rs` (finding
    4).
- **What the checks leave standing,** each handed on: Windows and macOS
  (the 22 `deny`s' first build there, and the `cargo doc` step on both,
  Clippy's legs on this pull request); the MSRV job's wasm32 check of the
  playground (1.78 has no wasm32 target here); GitHub's reading of the
  step; the step's time on three systems; the Selfhost, Installed nova,
  Packaged nova, Browser and Playground jobs, whose inputs change by doc
  comments alone; and whether each doc is true, which is the review's
  alone (L7).

## Global Constraints

- **The workspace's minimum Rust stays 1.78,** edition 2021. CI's MSRV job
  runs `cargo check --locked --workspace` under `RUSTUP_TOOLCHAIN=1.78.0`
  with `RUSTFLAGS=-D warnings`, which checks the libraries and binaries, not
  the tests, and so the 22 `deny`s under 1.78. **Here that toolchain is
  named `1.78`,** and every command names it so, `RUSTUP_TOOLCHAIN=1.78`:
  the name `1.78.0` makes rustup install a toolchain from the network, as it
  did in 6.5b's and 6.6's prototypes (6.6's ruling (ab)), and the env file's
  `RUSTUP_AUTO_INSTALL=0` makes such a slip fail, "not installed", instead.
  The diff adds no Rust form newer than 1.78: its code is doc comments, the
  attributes, `BuildCmd`'s allow and the test, whose newest forms are 6.6's
  (`is_some_and`, `let ... else`, `partition_point`, all before 1.78); the
  lint is old, and the research's probe ran under `rustc +1.78` with the
  same output (spec §3.1). Rust 1.78's check ran clean offline in part 3
  (28.5 s cold), at the split's last commit (23.20 s) and at the replay's
  (34.48 s cold); Task 13 runs it at the last commit.
- **No dependency or lock change.** No manifest changes; `Cargo.lock`'s
  sha256 is `b21f30d13219b7313eed2c08d60796d84afaffa8b292b7d70fc5ccc1813043d7`
  at `3dd19405` (`git show 3dd19405:Cargo.lock | sha256sum`) and stays so to
  the end. Every cargo command passes `--locked`, so none can rewrite it;
  each task checks the sha256 after its blocks, and Task 13 checks that no
  manifest, lock or workflow line differs from `07027df9` but Task 11's
  eight lines of `ci.yml`. If a step seems to need a dependency, a lock
  line, a tool or an action, stop that task and ask the user, through the
  main session.
- **No network in any step.** Nothing here installs, fetches or updates:
  no `cargo update`, `cargo fetch`, `cargo install`, `rustup` download, npm
  install or `nova login`; the env file exports `CARGO_NET_OFFLINE=true`, so
  no cargo command reaches the network, Task 13's Rust 1.78 check among
  them, every crate of the lock being in cargo's cache here (the prototype's
  and the split's runs). The only network use in 6.7a is the main session's
  GitHub steps (the push, the pull request, CI, the merge; decision 30),
  each on the user's word.
- **Tests never touch the internet.** The new test and rule 9 read files
  (the crates' sources and manifests, `ci.yml`); the suite's other tests are
  6.6's, the fuzz programs under `NOVA_TEST_LOOPBACK_ONLY` among them, as
  6.6 left them. No test changes but `security.rs`'.
- **The disk: keep `df -m /` at 6,451 MiB or more at every reading,** so
  that no build comes near 6,144 MiB (6 GiB), the floor 5.6a's and 5.6c's
  plans set for this machine. `cleantmp` (the env file's) removes the
  tests' fixed directories under `TMPDIR` before each of `S`'s three runs
  and before `SH`; the disk check (Conventions) runs before every build and
  run and right after each of `S`'s runs and each `SH`. **Before `S`'s
  third run it must read at least 9,000 MiB** (6.5a's decision 34): under
  it, first `rm -rf "${P:?}/exec67/msrv-target"` if it is there, then the
  check again; still under 9,000, stop and ask the main session. **Any
  reading under 6,451 MiB,** before or after anything, is a stop: `cleantmp`,
  the reading in the ledger, and the main session asks the user. Never
  `cargo clean`. This machine read 16,766 MiB on 2026-12-19; the prototype's
  lowest was 13,032 (part 4), the split's 13,029 (its agent's report) and
  the replay's 14,201, so neither stop is expected (decision 28).
- **The process limit.** Every test, mutant and suite runs under the cap of
  the Conventions (600 tasks, the pids control group `nova-limit`).
- **The toolchains here,** and nothing new: Rust 1.97.0 (stable, from
  `rust-toolchain.toml`) with the `wasm32-unknown-unknown` target, and 1.78
  (`x86_64` alone, no wasm32 target, so the MSRV job's wasm32 check is CI's
  alone); Node 22, which `S` requires (`NOVA_REQUIRE_NODE=1`); Python 3 with
  PyYAML 6.0.1 as `python3 -I` reads it (local, read once at Task 11 under
  `-I`; a plain `python3` reads the user site's 6.0.3 first, so every
  command here that reads PyYAML runs `python3 -I`). No rustup target or toolchain
  is added, and no clang command runs (decision 37).
- **Host builds select the whole workspace,** `--workspace`, with `--test
  NAME` or `--lib` to narrow it, never `-p`, but three kinds of command:
  the docs' reds and the mutants' `cargo check --locked -p CRATE --lib` (a
  check, which links nothing), the mutants' `cargo doc --locked -p CRATE
  --no-deps`, and the Playground job's wasm32 Clippy, as `ci.yml` writes it.
  `cargo fmt --all` is written as CI writes it, and the Clippy commands as
  CI writes them with `--workspace` added.
- **insta writes nothing here.** No snapshot changes in 6.7a; the env file
  unsets `CI`, `TF_BUILD` and every `INSTA_` variable insta reads, so no run
  updates one. `crates/nova-cli/tests/stability.rs` holds `nova build
  --help`'s text (`stability__help_build.snap`), which `BuildCmd`'s allow
  must leave as it is (Task 10). Each task's checks count the `.snap.new`
  files, `0`.
- **`RUST_BACKTRACE` is `0` in every shell here** (Conventions), and `1`
  for Task 13's runs at the last commit, as CI's workflow sets it for every
  job.
- **Work in one tree.** Never build in another worktree, and never run two
  suites, or a suite and `SH`, at once: the tests' fixed directories are
  shared.
- **L8's rule, as the main session's layout ruling reads it** (decision 14):
  outside `crates/nova-cli/tests/security.rs`, the pull request's `.rs` diff
  adds or changes only comment lines (`//`, `///`, `//!`), the 22
  `#![deny(missing_docs)]` lines and `BuildCmd`'s
  `#[allow(rustdoc::invalid_html_tags)]` (decision 12), **modulo layout:**
  whitespace, and a struct-like variant's fields laid one per line,
  rustfmt's form with a trailing comma, so that each field carries its
  doc; the token stream otherwise unchanged. No item's visibility changes.
  `diffrule70.py` (Task 0) holds it at every task, and `git diff -w` shows
  the layouts alone; a test cannot hold a diff (spec §3.8).
- **The plan's removals, each by a literal path or a `"${VAR:?}"` one:**
  `cleantmp`'s `find "${TMPDIR:?}" ...` (the env file); and Rust 1.78's
  target, `"${P:?}/exec67/msrv-target"`, removed by the step that made it
  (Task 13). Nothing else is removed, and nothing under `$P/proto67/`,
  `$P/split67/`, `$P/r67/`, `$P/s67a/` or `$P/plan67/` is written or
  removed. The prototype's commit `625070d4` is read (`git show`) by the
  docs' reds, never checked out or changed.
- **Never use the Write or Edit tool for text that holds a backslash-u
  escape,** a backslash and `u` followed by four hex digits or by a code in
  braces: they decode the escape into the character. None of this plan's
  blocks or scripts holds one; copy the blocks by `patch_block`, from the
  committed plan, and never retype a block or edit this plan with those
  tools.
- **No patch adds a CR, a NUL or trailing whitespace,** and none ends a
  file with a blank line, so `git apply` prints nothing.
- **Nothing writes into the repository but this plan's commit** (the step
  before Task 0: the plan and the spec's amendment), **the patches,
  `redate.sh` (Task 12), the docs' reds** (`docsred.sh`, which writes a
  root as `625070d4` has it for one `cargo check` and restores it with `git
  checkout --`, the tree checked clean after), **the mutants' script,**
  whose `--build` writes `security.rs`' `NOT_YET` forms for a build and
  whose mutants each edit files for the length of a run, each restored with
  `git checkout --`, the tree checked clean before and after (Task 13),
  **and the fixes of Task 13: the review's, and what this pull request's CI
  calls for, on the user's word,** each committed as its step says.
- **The records' rule** (the spec's header): every record names `main`'s
  commits only, by 8 characters; pull request numbers and the repository's
  own name, `<owner>/nova`, are allowed; no `proto/` or `split/` branch or
  commit, no local or scratch path, no person's name or email, no model
  identifier; no record names a CI run of its own pull request; the user's
  words quoted as given, in Thai. The records name `07027df9`, `4fe11d55`
  and `e5901d9c`, and #161 to #166; Task 12's checks hold the rule.
- **Push and open the pull request on the user's word only.** Task 13 stops
  before any push, and the main session asks the user. **After the push,
  nothing is amended or force-pushed without the user's word.**
- **Merge by rebase, on the user's word only,** pinned to the head (`sha`,
  the full 40 hex digits), after checking that `main` has not moved
  (`07027df9`). Never enable auto-merge. Nothing is published and no tag is
  made.
- **The main session, not a subagent, does every GitHub action and asks the
  user each question:** how to execute this plan (the step before Task 0),
  what Clippy's windows and macos legs report (spec §3.3), a rerun of a job
  GitHub cancelled with no runner, the push and the pull request, and the
  merge (Task 13). It pushes and fetches with git (`git push -u origin
  claude/loving-archimedes-frtf5q-67a`, `git fetch origin main`, each retried
  with backoff on a network error) and does everything else with `gh api`
  REST: GraphQL is refused, so `gh pr`, `gh issue` and the other porcelain
  fail, and none is used. A push, fetch or write refused by a permission or
  safety rule, or by the proxy (an HTTP 403 on a write), stops that action:
  the main session tells the user and never works around it. A helper agent
  that reads CI's logs is read-only and writes nothing to GitHub.
- **This machine is Linux.** macOS and Windows results come from CI; what
  differs there is reasoned from the code (spec §3.3, Review Focus 9).

## Conventions

- **Scratch directory:** `$P` is the session's scratch directory, outside
  the repository, exported by the env file below: the plan's scripts read
  it from the environment.
- **The executor's directory:** `$P/exec67/`. Every script this plan
  writes, every commit's message, every output and every log goes there:
  the mutants' `mut/`, the temporary files' `tmp/`, the fresh `home/`, the
  disk checks' `logs/df.log`, CI's summaries `ci-<run>.txt` and their logs
  `ci/`. Two things are kept outside it: the ledger, `$P/ledger-67.md`, and
  the env file, `$P/env67-exec.sh`. `$P/r67/` (the research), `$P/s67a/`
  (the spec's drafts), `$P/proto67/` (the prototype), `$P/split67/` (the
  split) and `$P/plan67/` (this plan's drafts) hold the evidence this plan
  cites: nothing here writes into them.
- **The ledger:** `$P/ledger-67.md`. Every ruling made while executing goes
  there, with its cost if wrong; so do each task's figures, and each of the
  user's words in the step before Task 0, Task 13 and Task 14, in their
  words.
- **The env file:** `$P/env67-exec.sh`, sourced at the start of every tool
  call (`source "$P/env67-exec.sh"`): each tool call is a fresh shell. Its
  text, with `P` the scratch directory's path and the repository's own
  (the prototype's `$P/env67.sh` with `exec67` for `proto67`, this plan's
  `PLAN`, `RUSTDOCFLAGS` unset, and without 6.6's `PGW`, `deny` and
  `denyadv`, which nothing here runs: decision 37):

  ```sh
  # Phase 6.7a execution shell setup: the plan's Conventions (root, cgroup v1), with PLAN the committed plan.
  P=<the scratch directory>; export P; cd <the repository>
  CG=/sys/fs/cgroup/pids/nova-limit; mkdir -p "$CG" && echo 600 > "$CG/pids.max" && echo $$ > "$CG/cgroup.procs"
  grep -q nova-limit /proc/self/cgroup || { echo "NOT IN nova-limit: stop"; return 1 2>/dev/null || exit 1; }
  mkdir -p "$P/exec67/logs" "$P/exec67/tmp" "$P/exec67/home"
  export CARGO_INCREMENTAL=0 NO_COLOR=1 RUST_BACKTRACE=0 NOVA_HOME="$P/exec67/home" CARGO_NET_OFFLINE=true RUSTUP_AUTO_INSTALL=0
  export PYTHONUTF8=1 GIT_PAGER=cat TMPDIR="$P/exec67/tmp"
  unset NOVA_RUNTIME_LIB NOVA_REQUIRE_NODE NOVA_REQUIRE_CLANG NOVA_CLANG NOVA_EMBED_RUNTIME CARGO_PROFILE_DEV_OPT_LEVEL RUSTFLAGS RUSTDOCFLAGS
  unset NOVA_TEST_TLS_ROOTS NOVA_TEST_LOOPBACK_ONLY NOVA_FUZZ NOVA_SELFHOST_FUZZ NOVA_GC_STRESS RUSTUP_TOOLCHAIN
  unset CI TF_BUILD INSTA_UPDATE INSTA_FORCE_UPDATE INSTA_FORCE_UPDATE_SNAPSHOTS INSTA_FORCE_PASS INSTA_REQUIRE_FULL_MATCH INSTA_OUTPUT
  unset INSTA_WORKSPACE_ROOT INSTA_PENDING_DIR INSTA_GLOB_FAIL_FAST INSTA_GLOB_FILTER INSTA_TEST_RUNNER INSTA_TEST_RUNNER_FALLBACK
  unset INSTA_SNAPSHOT_REFERENCES_FILE INSTA_WARNINGS_FILE INSTA_DIFF_TOOL INSTA_CARGO_INSTA INSTA_YAML_BLOCK_STYLE
  export PLAN=docs/superpowers/plans/2026-12-19-phase-6-7a-missing-docs.md
  SH() { cargo test --locked --workspace --test selfhost -- "$@"; }
  S() { NOVA_REQUIRE_NODE=1 cargo test --locked --workspace --no-fail-fast "$@"; }
  cleantmp() { find "${TMPDIR:?}" -mindepth 1 -maxdepth 1 -exec rm -rf {} +; }
  dfchk() { { echo "$1"; df -m / | tail -1; } >> "$P/exec67/logs/df.log"; tail -n 1 "$P/exec67/logs/df.log"; }
  block() {
    awk -v name="$1" '
      $0 == "<!-- patch " name " -->" { grab = 1; next }
      grab && /^````diff$/ { inside = 1; next }
      inside && /^````$/ { exit }
      inside { print }
    ' "$PLAN" > "$P/exec67/$1.patch"
  }
  patch_block() {
    block "$1" && git apply --check "$P/exec67/$1.patch" && git apply "$P/exec67/$1.patch"
  }
  ```

  So `S` runs the whole suite without `selfhost.rs`, as the Test job runs
  it; `SH` runs `selfhost.rs`, as the Selfhost job does; `cleantmp` removes
  the tests' fixed directories and files under `TMPDIR` (nothing else is
  kept there); `dfchk LABEL` is the disk check (below); `block NAME` writes
  a block of this plan to `$P/exec67/NAME.patch`, and `patch_block NAME`
  applies it with plain `git apply`. `TMPDIR` keeps every temporary file
  under `$P/exec67/`; `NOVA_HOME` keeps a run by hand off `~/.nova`;
  `CARGO_NET_OFFLINE` keeps cargo off the network; `RUSTUP_AUTO_INSTALL=0`
  keeps rustup from installing a toolchain a command names that is not
  here, which then fails, "not installed"; `RUSTDOCFLAGS` is unset so that
  only the commands that set it deny rustdoc's warnings (Task 10, Task 11
  and the mutants' `doc` runs) and the others see a plain `cargo doc`;
  `PLAN` is exported, so a script started from the shell reads it.
- **The process limit.** The env file joins the pids control group
  `nova-limit` (root, cgroup v1, as the prototype and the split ran) capped
  at 600 tasks, threads as well as processes, and stops if the shell is not
  in it. The 5.6a plan's Conventions
  (`docs/superpowers/plans/2026-11-22-phase-5-6a-the-bootstrap-gate.md`)
  give the forms for cgroup v2 and for a user other than root. A container
  that restarts loses the group: the env file makes it again.
- **The disk check,** logged, one line, its label naming the task, the step
  and what comes next: `dfchk "Task 2 Step 3, before the check"`. It prints
  the line just logged; its fourth field is the MiB free. It runs before
  every build (`cargo build`, `cargo test`, `cargo check`, `cargo clippy`,
  `cargo doc`; a `cargo build --locked --workspace` and the `cargo test
  --locked --workspace --no-run` that follows it at once take one reading,
  before the pair; `docsred.sh` and the mutants' script log their own) and
  before each of `S`'s three runs and `SH`, each after `cleantmp`; and again
  right after each of `S`'s runs and each `SH`. Every reading must be at
  least 6,451 MiB, and before `S`'s third run at least 9,000 (Global
  Constraints).
- **Commits.** Each task's message is written to
  `$P/exec67/msg-67-<task>.txt` by its here-document: the subject the task
  names (spec §7's), a blank line, and these two trailer lines, exactly:

  ```
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
  ```

  Then `git add -A`; `git status --short` lists only the task's files; and
  `git commit -F "$P/exec67/msg-67-<task>.txt"`. **A task with a tests
  block and a code block makes one commit, after both** (Tasks 1 and 11;
  decision 20); the split's commits are one a patch so that each can be
  applied and checked, and `main`'s history keeps one green commit a task.
  Every commit of this plan ends with those two lines: the plan's own, each
  task's and the fixes' (Task 13). The pull request's body ends as Task 13
  gives it. No model's name or identifier goes in any artifact but those two
  trailer lines, wherever this plan writes them (each commit's message, the
  here-document that writes it, the block above, and the records' check's
  list of the two lines it skips in the message it reads, Task 12), and the
  pull request body's last three lines, its attribution (Task 13): no other
  line of a commit, file, pull request, comment or the ledger names one.
- **Timeouts, and nothing in the background.**
  - **A tool's timeout is in milliseconds:** at least the command's stated
    time plus half again, never under 120000 (120 s) and at most 600000
    (600 s). A command whose stated time, with half again, passes 600 s is
    split into runs that each fit.
  - Run every command in the foreground: never with `&`, `nohup` or a
    tool's background mode. A block of several commands runs one command at
    a time. Long runs write their output to a log under `$P/exec67/`, read
    after.
  - If a command is killed by its timeout, or the shell or the container
    restarts, restore what it left: after a killed `docsred.sh`, `git
    checkout -- crates/<the crate>/src/lib.rs`; after a killed mutant or
    `--build`, `git checkout --` of the files the mutants' script names
    (`crates/nova-cli/tests/security.rs` for `--build`); then `git status
    --short` must list only the task's applied patches' files before
    anything goes on, and the build runs again, so that no stale `nova` is
    left in `target/debug`.
  - **Nothing is left running.** No step starts a server or a browser of
    its own. After a killed command, `ps -eo stat=,args= | grep -v '^ *Z' |
    grep -c '[t]arget/debug/nova'` prints 0 (a zombie, state `Z`, is left
    out) before anything goes on.
- **`S` in three runs,** wherever the whole suite runs (Tasks 0, 1, 9 and
  13), as CI's Test job counts it and the prototype ran it, each run a tool
  call of its own, holding three lines of this block: `cleantmp` and the
  disk check before the run (at least 9,000 MiB before the third), the run,
  and the check again right after it; each step's own label in place of
  `Task 1 Step 4`, and its own prefix in place of `s1`; then the count:

  ```sh
  cleantmp; dfchk "Task 1 Step 4, before S's first run"
  S --lib --bins > "$P/exec67/s1-a.txt" 2>&1                                       # the libraries' and binaries' tests
  dfchk "Task 1 Step 4, right after S's first run"
  cleantmp; dfchk "Task 1 Step 4, before S's second run"
  S --doc > "$P/exec67/s1-b.txt" 2>&1                                              # the doc tests
  dfchk "Task 1 Step 4, right after S's second run"
  cleantmp; dfchk "Task 1 Step 4, before S's third run"
  S --test '[!s]*' --test 's[!e]*' --test 'se[!l]*' > "$P/exec67/s1-c.txt" 2>&1    # every integration test but selfhost.rs
  dfchk "Task 1 Step 4, right after S's third run"
  cat "$P/exec67/s1-a.txt" "$P/exec67/s1-b.txt" "$P/exec67/s1-c.txt" | grep '^test result' | awk '{p += $4; f += $6; i += $8; n += 1} END {print p, f, i, n}'
  grep -c 'Running tests/selfhost.rs' "$P/exec67/s1-c.txt"                          # 0
  grep -c 'Running tests/security.rs' "$P/exec67/s1-c.txt"                          # 1
  grep '^test .* FAILED$' "$P/exec67/s1-a.txt" "$P/exec67/s1-c.txt" | sed 's/^[^:]*://'
  ```

  The third glob, `'se[!l]*'`, is `security.rs`', which `'s[!e]*'` leaves
  out (6.6's ruling (b)); `security.rs` exists from the base on, so all
  three globs run at every task. The last line but three prints the passed,
  failed and ignored tests and the `test result:` lines; the last, the
  failures: on this machine
  `net::tests::an_ipv6_connect_parks_on_its_first_poll_and_then_establishes`
  alone (it has no IPv6). A difference from an Expected is recorded in the
  ledger; a failure of any other test is decision 33's. A time is a record,
  not a check: each step gives the split's, on this machine.
- **The build.** Each step that runs the whole suite starts with the disk
  check, then `cargo build --locked --workspace`, which ends with `Finished`
  and no warning, then `cargo test --locked --workspace --no-run`, each a
  command of its own, so that none of `S`'s three runs holds a build. A
  narrower run after them (`S --test security`, `S --test stability`) may
  first compile `nova-cli` again for a few seconds: expected, not a
  difference. **`SH`** has a build of its own and runs as the prototype ran
  it, each line a command of its own, each step's own label and log in
  place of `Task 1 Step 4` and `sh-1.txt`:

  ```sh
  dfchk "Task 1 Step 4, before the selfhost build"
  cargo test --locked --workspace --test selfhost --no-run
  cleantmp; dfchk "Task 1 Step 4, before SH"
  SH > "$P/exec67/sh-1.txt" 2>&1
  dfchk "Task 1 Step 4, right after SH"
  grep '^test result' "$P/exec67/sh-1.txt"
  ```

- **The checks,** at the end of every task from 1 to 11, each a command of
  its own, with the task's labels and its prefix in place of `1`:

  ```sh
  dfchk "Task 1 Step 4, before the check"
  cargo check --locked --workspace --all-targets > "$P/exec67/check-1.txt" 2>&1; echo "exit $?"; grep -c '^warning\|^error' "$P/exec67/check-1.txt"
  cargo fmt --all -- --check; echo "exit $?"
  dfchk "Task 1 Step 4, before clippy"
  cargo clippy --locked --workspace --all-targets --all-features -- -D warnings > "$P/exec67/clippy-1.txt" 2>&1; echo "exit $?"; grep -c '^warning\|^error' "$P/exec67/clippy-1.txt"
  cargo clippy --locked --workspace --all-features --test selfhost -- -D warnings > "$P/exec67/clippy-1-sh.txt" 2>&1; echo "exit $?"; grep -c '^warning\|^error' "$P/exec67/clippy-1-sh.txt"
  python3 -I "$P/exec67/diffrule70.py" | tail -n 2
  sha256sum Cargo.lock
  find . -name '*.snap.new' -not -path './target/*' | wc -l
  ```

  Expected: `exit 0` and `0` (the 22 `deny`s, or as many as the task has
  put, and every library's `cfg(test)` build: a gap the lint finds is an
  `error`, a warning anything else); `exit 0` from `cargo fmt`, which
  prints nothing; each Clippy command `exit 0` and `0`; `diffrule: N .rs
  files differ outside crates/nova-cli/tests/security.rs; comment lines +C
  -R; attributes added A` with the task's figures (the split's, each task
  giving them), then `diffrule: ok N files` (decision 14); `b21f30d1...  Cargo.lock`; `0`. Where a task runs `S` it
  also runs `./target/debug/nova fmt --check std examples selfhost; echo
  "exit $?"`, as the Test job's step does, which prints `exit 0` alone. A
  difference from an `Expected:` is fixed in the smallest way and recorded
  in the ledger as a ruling, with its cost if wrong; a failure outside a
  task's blocks is decision 33's.
- **The patches.** Each task's code is in patch blocks below, each marked
  `<!-- patch NAME -->` and fenced with four backticks, fourteen in all:
  `t1-tests`, `t1-code`; `t2-docs` to `t9-docs`; `t10-rustdoc`;
  `t11-tests`, `t11-code`; `t12-records`. They are the split's commits, so
  apply them; do not retype them: `patch_block NAME`, which prints nothing.
  A blank line of a file's context is a line holding one space in a patch,
  as `git diff` writes it (10, 14, 50, 12, 7, 20, 25, 29, 25, 9, 11, 1, 1
  and 8 in the fourteen blocks, in order): expected, not trailing whitespace
  an added line holds. No block ends a file without a final newline, and
  none holds a line of four backticks. The non-ASCII characters the patches
  add are `§` (four in `t1-tests`, four in `t11-tests`, 33 in
  `t12-records`), `…` (ten in `t2-docs`, one in `t5-docs`), `—` (one in
  `t10-rustdoc`, one in `t12-records`) and the Thai of the user's decisions
  (244 characters, `t12-records`, ADR 0070's quotes); no block holds a
  backslash-u escape (Global Constraints). A block that does not apply means
  the tree differs from the plan's: stop, and record why in the ledger.
- **The scripts.** Every script, and every commit's message, is written by
  a here-document at column 0, each in its own fenced block, into
  `$P/exec67/`: copy each block out by script, its line range checked at
  both ends, or run it as it stands; never retype it. Six scripts:
  `docsred.sh` and `diffrule70.py` (Task 0), `redate.sh`, `cites70.py`,
  `recchk70.py` and `thai70.py` (Task 12), and `mutants70.py` (Task 13).
- **Each task** is test first (decision 22): Task 1 by its tests block, its
  run and the expected failure, then its code block and the pass; Tasks 2 to
  9 by the compiler, `docsred.sh` showing each crate's count of
  `missing documentation` errors with its attribute alone, then the block
  and the pass; Task 10 by `cargo doc` under `-D warnings`, failing before
  the block and passing after; Task 11 by rule 9, failing before the step
  and passing after; Task 12 by its records' checks. Tasks 1 to 11 then run
  the checks above.
- **GitHub, as it is now** (the main session's steps, decision 30). The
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
    'repos/{owner}/{repo}/actions/workflows/ci.yml/runs?branch=claude/loving-archimedes-frtf5q-67a&event=pull_request'`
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
    runs for the head (CI's alone is expected: decision 29).
  - **Reading the logs.** The main session does not pull whole job logs
    into its own context. A read-only helper agent, given the run's id and
    its jobs' ids, fetches each job log a check needs with `gh api
    repos/{owner}/{repo}/actions/jobs/<job>/logs`, into
    `$P/exec67/ci/<job>.log`, and writes a summary,
    `$P/exec67/ci-<run>.txt`: each log's length; each job's conclusion; the
    `test result:` counts summed for each Test job's main `cargo test` step
    and, apart, its advisory `--ignored` step's; each Clippy leg's three
    steps, the `cargo doc` step's `Documenting` and `Generated` lines, any
    `warning:` or `error:` line, and its time; the MSRV job's steps and its
    time; the Selfhost job's passed counts, `finished in` lines and the
    bootstrap's lines; the Playground job's printed figures; and the step
    lines Task 13's Expected names. It writes nothing to GitHub. A check
    that reads a log is made against that summary.
  - **Writes.** The pull request is opened with `gh api -X POST
    repos/{owner}/{repo}/pulls` (`-f title=... -f head=... -f base=main -F
    body=@<file>`), its body re-sent with `gh api -X PATCH
    repos/{owner}/{repo}/pulls/<n> -F body=@<file>`; its review threads and
    draft state are under `repos/{owner}/{repo}/pulls/<n>/ccr/`; a job
    GitHub cancelled with no runner is re-run, on the user's word, with `gh
    api -X POST repos/{owner}/{repo}/actions/runs/<run>/rerun-failed-jobs`;
    the merge is `gh api -X PUT repos/{owner}/{repo}/pulls/<n>/merge -f
    merge_method=rebase -f sha=<the head's 40 hex digits>` (Task 13). A
    write the proxy refuses (HTTP 403, "Write access to this GitHub API
    path is not permitted through this proxy") is a denial: the main
    session tells the user and does not retry it another way.

## Review Focus

The inputs most likely to bite, most likely first. Each has its check in
the task that owns it; mutants are decision 31's; line numbers are the last
commit's:

1. **Every new doc line against the code** (L6, L7, R15, spec §3.2, §5):
   830 lines added in 14 crates, 767 of them `///`, read crate group by
   crate group as the tasks cut them: `nova-ast` (Task 2); `nova-hir` (3);
   `nova-mir` (4); `nova-lexer` (5); the parser, the resolver and the type
   checker (6); the diagnostics, the driver and the formatter (7); the
   package manager and the index (8); the runtime and the playground (9).
   Each line says what the item holds or does, in the code's terms; is true
   of the code (its type, unit, order, who sets it); cites a spec or ADR
   where the rule is not plain; holds no code block or indented block (the
   doc tests stay 2); and says something the name and type do not (spec §9
   risk 5: "The name." is refused). **The doubts the prototype's agents
   named, first:** `nova_hir::Function::span`, "Where the function is in the
   source; a declared function's is its name's"
   (`crates/nova-hir/src/lib.rs:1093-1094`); `nova_hir::Arm::span`, "a
   written arm's is its pattern's" (`:1433-1434`);
   `LexError::InvalidNumberLiteral`, "raised today only for an `r` and `#`s
   with no `"` after them, a raw string's broken start"
   (`crates/nova-lexer/src/error.rs:35-38`), a claim about every site that
   raises it. These three are the only doubts the record names (the
   agents' reports listed others, which the record does not hold), so they
   alone go to the reviewer, who reads every line alike (decision 34).
   Lines that name a
   caller, a unit or an order (a span's start or end, a count's unit, "in
   source order") are the ones to read against the code that sets them. →
   the review (Task 13, Step 7) alone: the lint and rustdoc see that a doc
   exists and that its links resolve, not that it is true (L7).
2. **The test's rules and their blind spots** (L5, R4, spec §3.5; decisions
   13 and 15): `every_library_denies_missing_docs`
   (`crates/nova-cli/tests/security.rs:1018`) on `crate_roots` (`:708`),
   which now gives each root's `Kind` (`:700`); `root_lint` (`:783`),
   `lint_level` (`:342`) and `levels_under_a_condition` (`:363`), each
   taking the lint's name, the `unsafe` scan keeping its `allow` alone;
   **rule 1**, each library root's inner attributes naming the lint exactly
   `deny`; **rule 2**, `missing_docs_attributes` (`:930`) over the `.rs`
   files under the root's directory, test code aside as the `unsafe` scan
   finds it: a level, inner or outer; a `cfg_attr` setting it at any level
   (U1: the spec's own words, which the first reader missed, decision 15);
   an empty doc, a run of `///` lines on their own each holding only
   whitespace, or `#[doc = ""]` (U2); `#[doc(hidden)]`, inner or outer, or
   among a `doc(...)` list's words (U3); `lexed` (`:87`) and
   `newline_before` (`:213`) for the `///` runs. **What it cannot see,**
   each for the review to weigh and none in the tree today: `#![doc = ""]`;
   a `/** */` or `/*! */` doc; a blank `///` run separated from a real doc
   by an attribute line (flagged, a false alarm); a doc written by a macro
   (`rt_funcs!`'s pass-through, spec §3.4); a library whose sources sit
   outside its root's directory by a `#[path]`. The units
   `a_root_lint_is_read_from_its_inner_attributes` (`:1877`) and
   `rule_2_reads_the_lint_s_attributes_and_empty_or_hidden_docs` (`:1913`).
   → the test, its units; mutants R1.1 to R1.4, R2.1 to R2.3, N0 to N3, U1
   to U3, U1.2 and U2.2.
3. **Rule 9** (R9, spec §3.6): `the_workflows_are_pinned_read_only_and_wired`
   (`:2595`) gains rule 9 (`:2540-2585`): the `clippy` job runs `cargo doc
   --locked --workspace --no-deps` exactly once, with `RUSTDOCFLAGS: -D
   warnings` in that step's `env:`, after its two Clippy runs
   (`.github/workflows/ci.yml:475-477`). **What it cannot see:** the
   variable set at the job's or the workflow's `env:` as well, with another
   value; an `if:` or `continue-on-error:` on the step; a matrix leg
   dropped. → the rule; mutants W1 to W3; GitHub's reading of the step on
   this pull request, on three systems.
4. **`BuildCmd`'s allow, which must be narrow** (decision 12):
   `#[allow(rustdoc::invalid_html_tags)]` on `BuildCmd` alone
   (`crates/nova-cli/src/cmd/run.rs:66`), with its two-line comment
   (`:64-65`), the lint named exactly, no other `allow` of a rustdoc lint in
   the workspace; `nova build --help`'s text, held by
   `crates/nova-cli/tests/snapshots/stability__help_build.snap`, unchanged.
   → `S --test stability` (Task 10); `cargo doc -D warnings`; the diff rule,
   which allows that one line.
5. **rustdoc's fixes** (R7, R10, spec §3.6): 64 of the 71 warnings fixed in
   61 doc lines of 14 files, each a doc-comment change: a link to a private
   or unresolved item keeps its backticks and loses its brackets, a
   placeholder or an address goes in backticks, and `nova-cli`'s link names
   the function that exists (`DumpCmd::from_args`, `run.rs`). **The review
   asks, of each link removed rather than fixed,** whether a public item
   could have been linked instead: the runtime's crate doc's `gc` and
   `gc::alloc` (a private module) and ten `///` lines of its `lib.rs`
   linking private items (12 lines); and the six modules' `//!` docs (`io`,
   `jit`, `process`, `resolve`, `signal`, `task`), whose links broke
   because rustdoc read them in `lib.rs`'s scope, fixed in their own files
   (18 `//!` lines; the spec's amendment, item 5). → `cargo
   doc` under `-D warnings` (Task 10 and the step), mutants D1 to D4.
6. **The layout changes** (decision 14): thirteen struct-like variants
   written on one line laid one field per line, rustfmt's form with a
   trailing comma (`nova-ast` 1, `nova-parser` 4, `nova-playground` 2,
   `nova-resolver` 6), and `nova-ast`'s `BinOp` and `UnOp` trailing
   comments re-aligned by rustfmt (20 lines, whitespace alone): no token
   but the trailing commas changes. → `diffrule70.py` at every task and at
   the last commit; `git diff -w` read by the review.
7. **The attribute at the 22 roots** (L5, R2, spec §3.1): `#![deny(
   missing_docs)]` after each root's `unsafe_code` attribute, with "//
   Every public item has a doc comment (ADR 0070).", and in `nova-runtime`,
   which has no `unsafe_code` attribute, after its `//!` docs with a blank
   line each side (45 lines); `deny`, not `warn` or `forbid`; no `[lints]`
   table; the binaries untouched. → rule 1; the compiler at every task; the
   MSRV job under 1.78.
8. **`NOT_YET`'s life** (R5, spec §3.5): 14 names at Task 1, each docs task
   taking its crates off in the commit that adds their attribute and docs, a
   name left on the list with its root's `deny` failing the test (the stale
   list), a name of no library failing it too; Task 9 removes the list and
   its loop, the test's final form. → each task's `S --test security`;
   mutants N0 to N3 on the plan's Task 1 form.
9. **What differs by system** (spec §3.3): the lint runs per target, and
   only Linux's builds ran here. By text, the platform-gated public items
   (`nova_runtime::jit` and its `lookup`, Linux's alone;
   `nova_runtime::signal::console_handler`, Windows' alone) carry docs, so
   the windows and macos legs are expected to add nothing; the `cargo doc`
   step reads each system's `cfg` regions. A security test reading files
   with `\r\n` on a Windows checkout reads them through `read`, which
   normalises the line ends, as 6.6's tests do. → Clippy's three legs and
   the Test jobs on this pull request; what they report goes to the user
   (Task 13, Step 10), a gap fixed in a forward commit (decision 39).
10. **The records** (spec §8): ADR 0070's L1 to L8 and the answers quoted in
    Thai, byte for byte; each own date the commit's, history kept; this
    plan's path in ADR 0070's References; `main`'s commits alone; no CI run
    named; the figures the prototype's, on this machine, the suite's 3,012
    computed from part 3's 3,011 and the unit, which the split and this
    plan then ran (decision 19); §9's departures. → Task 12's checks; the
    review.
11. **CI green with the Expected counts** (decision 29): the Test jobs at
    `main`'s counts plus two, the Clippy legs with the new step, its time.
    → Task 13, Step 10; a difference goes to the user.
12. **The user's parts and the merge, each on the user's word:** how to
    execute, what windows and macos report, a rerun, the push and the pull
    request, the merge. → the step before Task 0; Task 13.

## Decisions

The user's first (1 to 13), quoted as given. Twelve are the name of the
option the user chose, which ends "(แนะนำ)", "recommended", the option
the question recommended; decision 12's is the user's own words, typed,
with no such mark. The text after each quote says what was chosen, as
the spec's §11 has L1 to L8 and the answers on its draft, and the main
session's record the answers on the prototype's findings. 6.7 began on
2026-12-19 with the user's "ทำ 6.7 ต่อได้เลย" ("go on with 6.7"). Then the
main session's rulings and checks on the prototype and the split (14 to
19), then the plan's (20 to 39), each departure from the spec or from the
model plan (6.6's) marked **(differs)**.

1. **L1** (2026-12-19, 6.7's brainstorm), "แยกเป็น 6.7a และ 6.7b (แนะนำ)":
   the plan's 6.7a, which held both the Rust docs and the error index,
   splits in two, so 6.7 is three pull requests, in order: 6.7a, Rust's
   `missing_docs`, this plan; 6.7b, the error index, the link and
   `std/dom`; 6.7c, the references. ADR 0070 records it (spec §3.10 item 1;
   Task 12).
2. **L2,** "หน้าละ code (แนะนำ)": a page per code for the error index's
   link. 6.7b's; recorded in ADR 0070.
3. **L3,** "ไม่ใส่ใน 1.0 (แนะนำ)": no `nova explain` in 1.0. 6.7b's;
   recorded.
4. **L4,** "Renderer เติมเองจาก code (แนะนำ)": the link added by the
   renderer from the diagnostic's code. 6.7b's; recorded.
5. **L5,** "ทุก lib crate, deny ที่ root (แนะนำ)": `#![deny(missing_docs)]`
   at the root of all 22 library crates, the three unpublished ones
   included, held by a `security.rs` test; `nova-cli` untouched (spec §3.1,
   §3.5, §3.7; Tasks 1 to 9).
6. **L6,** "บรรทัดเดียว บอกสิ่งที่เก็บ (แนะนำ)": mostly one line per field or
   variant, saying what it holds, citing the spec where a rule is not plain
   (spec §3.2; Tasks 2 to 9).
7. **L7,** "Review อ่านทุกบรรทัด + rustdoc ผ่าน (แนะนำ)": `cargo doc` under
   `RUSTDOCFLAGS=-D warnings` in CI; the plan's fresh reviewer reads every
   new doc line against the code (spec §3.6, §5; Tasks 10, 11 and 13).
8. **L8,** "เขียน doc ไม่เปลี่ยน visibility (แนะนำ)": no item's visibility
   changes (spec §3.8; decision 14; every task's diff rule).
9. **On R10** (2026-12-19, on the spec's draft, today's rustdoc warnings),
   "แก้ใน commit แยก ถ้าเกิน ~100 จุดนำมาถาม (แนะนำ)": fixed in a commit of
   their own; past about 100, the figures to the user first. There were 71
   (decision 18; Task 10).
10. **On R7** (the binaries' docs), "ตรวจทั้ง workspace รวม binary
    (แนะนำ)": `cargo doc` over the whole workspace, `nova-cli`'s and
    `nova-bench-http`'s docs included (Tasks 10 and 11).
11. **The spec,** "อนุมัติ (แนะนำ)" (2026-12-19): approved with R1 to R15
    (`3dd19405`).
12. **The user on `BuildCmd`'s seven warnings** (2026-12-19), "ใช้ allow เฉพาะ BuildCmd ไม่แก้ข้อความ help":
    prototype part 2C fixed 64 of the 71 rustdoc warnings in comments; the
    seven left, `invalid_html_tags` on `<name>`, `<profile>` and `<path>`,
    are in `BuildCmd`'s flag docs in `crates/nova-cli/src/cmd/run.rs`, which
    clap makes `nova build --help`'s text, held by
    `stability__help_build.snap`. So `#[allow(rustdoc::invalid_html_tags)]`
    on `BuildCmd` alone, with a two-line comment, and the help text and its
    snapshot unchanged (the prototype's `afc6a7ad`; Task 10's block). The
    diff rule allows that one line (decision 14).
13. **The user on U2 and U3** (2026-12-19), "เพิ่ม rule ให้ test จับทั้งสอง (แนะนำ)":
    part 3's mutants found two slips no check caught, a doc emptied to
    `///` (U2), which the lint takes as a doc, and `#[doc(hidden)]` on an
    undocumented `pub fn` (U3), which the lint does not read past; rule 2
    is extended to refuse both, an empty doc (a run of `///` lines on their
    own each holding only whitespace, or `#[doc = ""]`) and
    `#[doc(hidden)]`, inner or outer; none is in the tree today (part 4's
    `28d52fff`, test first; Task 1's tests block).
14. **The main session's layout ruling** (2026-12-19, on part 2A): R11's diff
    rule (spec §3.8, "adds or changes only comment lines ... and the 22
    attributes") reads modulo layout: whitespace-only changes, and a
    struct-like variant's fields laid one per line (rustfmt's form, a
    trailing comma), so that each field carries its doc, are allowed, the
    token stream otherwise unchanged; checked by `git diff -w` showing only
    such a layout; the spec's amendment records it. Part 2A had laid
    `Pattern::Ident`'s fields one per line and rustfmt had re-aligned
    `BinOp`'s and `UnOp`'s trailing comments (40 lines of its diff, gone
    with `-w`); parts 2B and 2C's diffs were comment lines alone, but the
    six resolver, four parser and two playground variants laid the same
    way. This plan holds the rule by `diffrule70.py` (Task 0), which drops
    comment lines, the 22 attributes and `BuildCmd`'s allow, removes every
    whitespace character and reads `,}` as `}`, and compares the two sides
    of each `.rs` file outside `security.rs`: equal at every split commit
    (57 files at the last), and red on 6.6's diff (`b99e0134` to
    `e5901d9c`, 29 files differing), as this plan's draft ran it.
15. **U1, the spec's own rule 2** (the main session, 2026-12-19, on part
    3's mutants): `#![cfg_attr(test, warn(missing_docs))]` at a root passed
    the first reader, which read a `cfg_attr`'s `allow` alone, though spec
    §3.5's rule 2 refuses "`cfg_attr` holding one" at any level: an
    implementation gap, fixed with U2 and U3 (part 4: a `cfg_attr` setting
    the lint at any level), not the user's question.
16. **The records' path and the re-cut** (the main session, 2026-12-19):
    ADR 0070's References name this plan's path,
    `docs/superpowers/plans/2026-12-19-phase-6-7a-missing-docs.md`
    (`e1b1cc36`, a forward commit on the prototype), and `t12-records` was
    cut again on the split, `21417392` for `89a4f030`, its tree
    `664b1430`, the prototype's; its patch changed by that one line, checked
    (no CR, trailing whitespace or backslash-u escape), the old one kept
    beside it as `t12-records.89a4f030.patch.old`. `cites70.py` now finds
    this plan's path (paths 14, the split's 13 and this one: Task 12).
17. **The main session's slip, owned** (2026-12-19): a mistyped `cat >>`
    made an empty file beside the scratch directory, outside it, and waited
    on its input; the main session stopped it and removed the empty file by
    its literal path. Nothing in the repository or the evidence was
    touched. This plan's removals are each by a literal or `"${VAR:?}"`
    path (Global Constraints).
18. **R10's line not reached** (the main session's check of part 1): 71
    warnings on 69 doc lines, under about 100, so no question went to the
    user and the fixes went in a commit of their own, as R10 has it (Task
    10).
19. **The prototype's parts, accepted** (the main session's checks, each
    part against its logs, 2026-12-19): part 2's three agents' commits,
    cherry-picked, their diffs comment lines but decision 14's layout and
    decision 12's allow, 0 `missing_docs` with the 22 `deny`s and `cargo
    doc -D warnings` exit 0; part 3's mutant U4 (`#[allow(warnings)]` on an
    undocumented `pub fn`), written as a survivor and caught by the compiler
    (`allow(warnings)` does not lower the root's explicit `deny`), its
    script corrected and run again; part 4's records, `recchk: ok`, `cites:
    ok 10, paths 13`, `thai: ok 13`, ADR 0070's suite figure, 3,012,
    computed from part 3's 3,011 and rule 2's unit, which the split then
    ran (`3012 1 9 119` at `t1-code`, `t9-docs` and `t12-records`). The
    split verified by the main session (fourteen `OK`s, each tree its
    stage's, the tip's the prototype's), the three agents' worktrees and
    their targets removed by it.
20. **One task a cut item, one commit a task** (spec §7, items 3 to 14):
    Tasks 1 to 12, each committed once, after its blocks, with spec §7's
    subject: Task 1 `test: every library denies missing_docs`; Task 2
    `docs: nova-ast's public items`; Task 3 `docs: nova-hir's public items`;
    Task 4 `docs: nova-mir's public items`; Task 5 `docs: nova-lexer's
    public items`; Task 6 `docs: the resolver's, the type checker's and the
    parser's public items`; Task 7 `docs: the diagnostics', the driver's and
    the formatter's public items`; Task 8 `docs: the package manager's and
    the index's public items`; Task 9 `docs: the runtime's and the
    playground's public items`; Task 10 `docs: rustdoc's warnings fixed`
    (its block holds `BuildCmd`'s allow too, decision 12: the prototype's
    `6b705e64` and `afc6a7ad` in one, the subject §7's); Task 11 `ci: cargo
    doc with warnings denied, in the Clippy job`; Task 12 `docs: ADR 0070,
    6.7 in three pull requests, CONTRIBUTING and the notes for 6.7a`. Items
    1 and 2 are the spec's commit and this plan's, item 15 the review's
    fixes, `6.7a: the review's fixes` (Task 13). Tasks 1 and 11 are a tests
    block and a code block; the others one block each. The prototype's
    forward commit for U1 to U3 (`28d52fff`) is folded into Task 1's tests
    block, and rule 9 (part 3's `f634ea75`, with its step) is cut out into
    Task 11's (decision 21).
21. **The split** (6.6's decision 68) is of the fixed tip's tree
    (`e1b1cc36`, `664b1430`) against `3dd19405`, not a replay of the
    prototype's history, in stages built as detached commits
    (`$P/split67/stages.txt`, `build_stages.sh`), each patch the diff
    between two stages: `security.rs` at each stage written by `mk_sec.py`
    (the prototype's `notyet.py` with a given `NOT_YET` list, then rustfmt,
    which lays four names or fewer on one line): Task 1's with the 14 and
    without rule 9 (`$P/split67/sec-norule9.rs`, `f634ea75`'s hunks reversed
    on the tip's), each docs task's with its crates off, Task 9's without the
    list, and Task 11's the tip's. **Files two tasks share,** "docs to the
    docs task, a link's fix to Task 10": `nova-resolver`'s `lib.rs` (Task 6
    takes `cf45ddb0`'s form), `nova-driver`'s (Task 7, `54b2b1fb`'s), the
    runtime's `fs.rs`, `lib.rs` and `task.rs` (Task 9, `cf49c3ec`'s), and
    `nova-codegen-wasm`'s `lib.rs` (Task 1, the attribute alone); the rest
    of each in Task 10, the prototype's `6b705e64` and `afc6a7ad` by patch
    id; no rustdoc fix touches a line the docs added. The patches, lines,
    files, added and removed: `t1-tests` 548, 1, +349, -43; `t1-code` 98, 8,
    +16, -0; `t2-docs` 815, 6, +247, -23; `t3-docs` 579, 2, +152, -2;
    `t4-docs` 370, 4, +100, -2; `t5-docs` 302, 4, +104, -2; `t6-docs` 414,
    6, +110, -14; `t7-docs` 342, 8, +59, -9; `t8-docs` 375, 14, +62, -1;
    `t9-docs` 155, 5, +33, -21; `t10-rustdoc` 506, 14, +64, -61; `t11-tests`
    66, 1, +49, -1; `t11-code` 19, 1, +8, -0; `t12-records` 478, 6, +414,
    -2: 5,067 lines; as commits 1,767 added and 181 removed, where the
    fixed tip's net diff is 1,726 and 140: 41 lines a task adds and a later
    one rewrites, `NOT_YET`'s and its loop in `security.rs`. The docs tasks'
    `security.rs` hunks are each one name off `NOT_YET` (Task 9 the list
    and its loop). The split's check (`$P/split67/textchk.log`): no added
    line holds a CR, a NUL, trailing whitespace, a backslash-u escape, a
    local path, a `proto/` or `split/` commit, an email or a model
    identifier; no `\ No newline` marker.
22. **Test first, and where a test cannot fail first** **(differs: spec §5
    asks that each test be seen to fail before its code, or a mutant show
    its red):**
    - **Task 1:** `every_library_denies_missing_docs` fails before the
      code block, naming exactly the eight roots at 0 (`1f01976e`, the
      split). **Pass before the code:** 6.6's 18, among them
      `a_root_lint_is_read_from_its_inner_attributes` with its new
      `missing_docs` cases, and the new unit
      `rule_2_reads_the_lint_s_attributes_and_empty_or_hidden_docs`, the
      readers being the test file's own, on fixed snippets. Their reds are
      the prototype's: part 3's run with the readers taking the lint's name
      but still matching `unsafe_code` (`$P/proto67/p3/unit-red.log`:
      `a_root_lint_is_read_from_its_inner_attributes` "left: "forbid"",
      "right: "deny"", at `security.rs:1713` then); part 4's, one slip at a
      time (`$P/proto67/p4/unit-red.log`, `u1-unit.log`, `u2-unit.log`: U1's
      `cfg_attr` warn missing, then U2's empty doc, then U3's
      `#[doc(hidden)]`); and the mutants U1 to U3, U1.2 and U2.2 at the last
      commit.
    - **Tasks 2 to 9** have no test of their own: their red is the
      compiler's, each crate's root given its attribute alone (as the
      prototype's `625070d4` has it) and `cargo check --locked -p CRATE
      --lib` failing with its count of `missing documentation` errors, spec
      §2.2's figure; the root restored, then the block, and the check green.
      **(differs: spec §5 item 4 has the group's check;** in a group a
      crate's dependents are blocked by its failure, so the split ran the
      resolver, the type checker, the driver, the formatter and the index
      alone, and `docsred.sh` runs every crate alone.)
    - **Task 10:** `cargo doc --locked --workspace --no-deps` under
      `RUSTDOCFLAGS=-D warnings` fails before the block (exit 101, "could
      not document" a crate) and passes after; without `-D`, its 71
      warnings counted.
    - **Task 11:** rule 9 fails before the step, "ci.yml:450: rule 9: ...
      0 times", and passes after. **Pass before the code:** Tasks 1's and
      6.6's 19.
    - **Task 12** by its checks (decision 25).
23. **The rehearsal and the replay** (6.6's decisions 66 and 73): before
    execution, this plan's own text, its patches inlined, is applied in a
    detached tree on `3dd19405` (removed after; no build there): the plan's
    commit, every block by `patch_block`, the dates by `redate.sh`, Task
    12's checks and each commit; every tree its split commit's but for
    `docs/superpowers` and the four dated lines, which hold the day where
    the split holds the placeholder; once on one day and once across a
    turned day (the plan's commit and Task 12 dated before midnight and
    checked or committed after). Then the replay: the plan followed step by
    step on a local branch from `3dd19405`, every red, green and figure as
    the tasks give them, from the step before Task 0 to Task 13, Step 6.
    What they find is this plan's text, each point fixed here and named.
    The rehearsal, on 2026-12-19, on this plan's text as the replay
    followed it, in detached worktrees under `$P/plan67/rehearsal/`
    (removed after): one run with every day 2026-12-19, one across a turned
    day (the plan's heading dated at 23:59 and committed after midnight;
    Task 12's records dated and checked before midnight and committed
    after), each turn set right by this plan's own commands as written,
    each run's last line `treecheck: ok` (Checked;
    `$P/plan67/rehearsal-same.log` and `$P/plan67/rehearsal-turn.log`). It
    found nothing. The replay, on `replay/6-7a` from `3dd19405`
    (`$P/plan67/replay/`: the ledger, the env file and `exec67/`): the
    plan's commit `4bd562d8` on 2026-12-19 (UTC), the user's question of
    the step before Task 0 reached and not asked, the subagent-driven
    default taken; Task 0 and Task 1's Steps 1 to 3 the same day. The user
    said "pause" (2026-12-19), and the replay was stopped in Task 1's Step
    4, its two blocks applied and uncommitted; the user said "continue"
    (2026-12-20), the main session found the tree `ac17a444`'s outside
    `docs/superpowers` and kept it, and the replay read Steps 1 to 3 back
    from their logs, the red as here, and ran Step 4 again from its build,
    its logs overwritten. Tasks 1 to 12 were committed on 2026-12-20
    (`e166c012` to `02b09c3d`): the plan's commit and the amendment's
    heading hold 2026-12-19 and the records 2026-12-20, each its own
    commit's day (decision 24), no amend needed. Each task's tree is its
    split commit's outside `docs/superpowers`, Task 12's but for the four
    dated lines; every red, green and check held as the tasks give them,
    to Task 13, Step 6; each step's figures are in its Expected ("The
    replay printed"). The replay followed the text of `4bd562d8`, this
    plan as its branch committed it. Of the commands in the steps it ran,
    the only changes since are `mutants70.py`'s line 270 (finding 4) and
    Task 0, Step 2's `-I` (finding 1), both as the replay ran them; the
    rest is wording and the replay's figures. Task 13's Steps 8 and 10,
    which it did not run, changed after it too (Step 8's runs after a `.rs`
    fix, and decision 39). What it found was this plan's text and its
    script, none the code, each point now fixed here:
    - **PyYAML's version** (finding 1; Task 0, Step 2, the Tech Stack and
      the Global Constraints): `python3 -c` printed `6.0.3`, the user
      site's, read before the system's; Task 11 reads the step under
      `python3 -I`, `6.0.1`. Task 0's command is now `python3 -I -c
      'import yaml; print(yaml.__version__)'`, which printed `6.0.1`, and
      the two places name `-I`.
    - **"doc lines"** (finding 2; Tasks 2 to 9, Step 3): each figure was
      ADR 0070 §4's lines added in the crate, its root's attribute and
      comment aside, not its `///` lines: `nova-ast` 244 added, 220 `///`;
      the parser and the resolver 29 and 65, 16 and 46; the playground 14,
      7; the others equal. Each step now says "lines added (ADR 0070 §4)"
      with its `///` count beside it.
    - **The order of two lines** (finding 3; Task 10, Step 3): cargo
      printed `security`'s `20 passed` before `stability`'s `3 passed`,
      running the targets by name whatever the order of the `--test`
      flags. The step now lists them so.
    - **`mutants70.py --build` emptied `security.rs`** (finding 4; Task
      13, Step 5), the one defect: its line `open(SECRS, "w",
      encoding="utf-8").write(notyet_form(names))` opened the file for
      writing, truncating it, before `notyet_form` read it, whose check
      then failed (`AssertionError: security.rs: not the committed form`,
      exit 1) and left the file empty. The draft had run `--check` and
      `notyet_form` on copies, never `--build`, with no cargo here. The
      replay restored the file at once (`git checkout --`, the tree clean,
      nothing left running) and went on with that line fixed in a copy;
      the script here now reads the form first, `text =
      notyet_form(names)`, on a line of its own, then writes `text`, the
      replay's copy byte for byte. With it, `--build` printed its five
      lines and the mutants `26 25 1 26`.
24. **The records' days** (6.6's ruling (u) and decision 72): the split
    carries the placeholder `2026-12-..` in the four own dates
    (`docs/adr/0070-rust-docs-and-6-7-in-three.md:5`, ADR 0070's Status;
    `docs/phase-6-plan.md:834`, the plan's note; `nova-spec/00-MASTER-SPEC.md:1052`
    and `docs/adr/0062-phase-6-scope.md:163`, the notes); `redate.sh`,
    written in Task 12, writes the commit's day there, checks each by its
    words, and leaves the five lines of history as they are: ADR 0070's
    spec approval (`:7`), the prototype's measures (`:16`) and the user's
    decisions (`:19`), and the plan note's L1 (`:837`) and the prototype's
    measures (`:863`), all 2026-12-19. File names that hold a day (the
    spec's and this plan's, `2026-12-19-phase-...`) are names. On
    2026-12-19 history and an own day could be one: only the words tell
    them apart. A day that turns between `redate.sh` and the task's checks
    shows as `redate: FAILED` on the new day, and `redate.sh` runs again
    first; a commit that falls on a later day than its `redate.sh` takes
    its own day, which an amend keeps, by `redate.sh` again, and is amended
    before Task 13, `git status --short` empty after. The CHANGELOG's entry
    and `CONTRIBUTING.md` carry no day.
25. **What Task 12 runs:** no build or test reads `docs/adr/*`, the Phase 6
    plan, the master spec, `CHANGELOG.md` or `CONTRIBUTING.md`, so **Task 12
    runs no suite** (6.6's decision 74): its checks are `redate.sh`, the
    records' citations (`cites70.py`), the records' rule (`recchk70.py`), the
    Thai quotes against the spec's §11 and this plan's decisions 12 and 13
    (`thai70.py`), and `release-notes.sh`, whose 0.5.0 output does not
    change. Task 13's suite at the last commit holds it. **(differs from the
    split,** which ran `S` and `SH` at `89a4f030`: `3012 1 9 119` and 73
    passed, 3 ignored.)
26. **The toolchains:** both Clippy commands and the checks on the local
    stable (1.97.0) at each of Tasks 1 to 11, as CI writes them with
    `--workspace` added; there is no other stable here, so CI's Clippy job
    is the first on CI's. The Playground job's wasm32 Clippy, as `ci.yml`
    writes it, at Tasks 9 (the playground's attribute and docs) and 13.
    Rust 1.78's `cargo check --locked --workspace --offline` under
    `RUSTUP_TOOLCHAIN=1.78` and `RUSTFLAGS="-D warnings"` once, at the last
    commit, its own target directory `$P/exec67/msrv-target`, removed after;
    if 1.78 cannot read the index offline, the executor stops that line,
    records it, and CI's MSRV job settles it; no step goes online. rustdoc
    runs on stable alone (R8). Task 0 checks that `1.78.0` is not there and
    that `RUSTUP_AUTO_INSTALL` is `0`.
27. **This plan's commit and its day:** the file
    `docs/superpowers/plans/2026-12-19-phase-6-7a-missing-docs.md`, the name
    ADR 0070 gives it (decision 16), the day the prototype was finished; its
    text `$P/plan67/plan-inlined.md`, the draft with its fourteen patch
    blocks inlined, which the main session writes and checks before that
    step (each block taken back out by the env file's `block`, byte for
    byte its patch); the spec's amendment appended in the same commit,
    headed `## Amendment (DAY)`, DAY the commit's UTC day, set by `sed` at
    the commit from the draft's `## Amendment (2026-12-..)` and checked (the
    step before Task 0); its items hold no day that a later step would make
    false. Its subject is spec §7's item 2: `Plan Phase 6.7a: missing_docs,
    and the spec's dated amendment`.
28. **The disk:** 6.5a's rule, a reading of at least 6,451 MiB everywhere
    and 9,000 before `S`'s third run, kept so that a smaller disk stops in
    time **(differs from 6.6's decision 78:** no `dedup.py`; under 9,000,
    after `msrv-target`'s removal, the executor stops and asks). This
    machine read 16,766 MiB on 2026-12-19; the prototype's lowest 13,032,
    the split's 13,029 (its agent's report; not in `$P/split67/runs/`) and
    the replay's 14,201 (Task 13, right after `S`'s third run).
29. **The new tests, counted, and CI's Expected:** two in the workspace,
    `every_library_denies_missing_docs` and
    `rule_2_reads_the_lint_s_attributes_and_empty_or_hidden_docs`, both at
    Task 1 in `security.rs`, so `S` goes from `3010 1 9 119` to
    `3012 1 9 119` there and stays; no new result line (`security.rs` is
    6.6's binary), no `ignore`, no Node, no `cfg(unix)`, `cfg(windows)` or
    `cfg(target_os)` in any added line. **(differs from spec §4 and §5,**
    which counted one: rule 2's unit came with U2 and U3.) **CI on this
    pull request,** `ci.yml` alone (none of `release.yml`'s or
    `advisories.yml`'s paths changes), from `main`'s runs at `e5901d9c`
    (21 jobs, all green: Test `3011/0/9`, `3008/0/9` and `2982/0/9` on
    Linux, macOS and Windows, 119 result lines each; MSRV 56 s; the
    bootstrap S1 == S2 == S3 7,792,296 bytes, N's `.ll` 13,046,383; the
    playground 2,186,390 bytes after `wasm-opt`) and the Dependabot pull
    requests' runs on 2026-12-19, which changed no Rust:
    - **21 jobs, all green.** Test `3013/0/9`, `3010/0/9` and `2984/0/9`,
      119 result lines each (the IPv6 test passes there); the advisory
      `--ignored` step as on `main` (macOS's three GC and task-root tests
      fail there, advisory and old, as on `main`'s last runs). **Clippy,**
      three legs: both Clippy runs clean, the 22 `deny`s' first build on
      windows and macos, expected to report nothing (spec §3.3); the new
      step `cargo doc --locked --workspace --no-deps` with `RUSTDOCFLAGS:
      -D warnings`, "Generated ... and 23 other files", no warning, its
      time in the ledger (decision 39; 3.1 s warm here, 17.7 s cold; a
      leg's after its Clippy runs is about the warm figure plus the
      documenting). **MSRV (1.78):**
      the 22 `deny`s under 1.78 with `-D warnings`, the playground's wasm32
      check its first under them; about `main`'s 56 s. **Selfhost:** 73,
      71 and 67 passed, 3 ignored, its times about `main`'s (no input
      changes but doc comments); the bootstrap S1 == S2 == S3 7,792,296
      bytes, a size recorded. **Playground, Browser, Installed nova,
      Packaged nova, Rustfmt, Dependencies, VS Code extension:** as on
      `main`, their figures about `main`'s.
    - **What goes to the user:** a gap on windows or macos (spec §3.3),
      fixed in a forward commit on their word (Task 13, Step 10) with its
      count in ADR 0070 §12 (decision 39); a rustdoc warning the step
      finds there; any other difference from the figures above; a macOS
      job GitHub cancels with no runner, as on the Dependabot pull requests
      of 2026-12-19, its rerun on the user's word.
      `main`'s ruleset is strict, the branch up to date with `main`: if
      `main` moves before the merge, the user decides (Task 13, Step 11).
30. **GitHub, as it is now:** the main session does every push and GitHub
    action, `gh api` REST only (GraphQL and the porcelain refused): review
    threads and draft state under `repos/{owner}/{repo}/pulls/{n}/ccr/`;
    CI's runs and jobs by the actions endpoints and
    `commits/{sha}/check-runs`; a job's log by a read-only helper into
    `$P/exec67/ci/`; the merge by `gh api -X PUT .../pulls/<n>/merge` with
    `merge_method=rebase` and the full head, after checking `main` has not
    moved; `subscribe_pr_activity` and `send_later` for waiting; a proxy
    403 on a write a denial, told to the user, never worked around. The
    server rewrote a pull request body's last lines and every `#![` as `#[`
    on #161: this body names the attribute without `#![`, its last lines
    are expected to come back rewritten, and the body is sent once as Task
    13 gives it, re-sent once if it came back changed, read back, and the
    user told what it says; no loop.
31. **The mutants:** 26, the prototype's part 4's (`mutants67.py`), each a
    throwaway edit run at the last commit by this plan's `mutants70.py`, the
    tree clean after each, each run under a time limit of 590 s. Its
    `--build` first builds the three security binaries the test runs use:
    the committed test, and the plan's Task 1 form with `NOT_YET`'s 14 and
    with 13 (`nova-fmt` off), each written into `security.rs` by the
    prototype's `notyet.py` logic, built and restored. Written into the last
    commit's `security.rs`, the 14's form is `t1-tests`' `security.rs` with
    rule 9 added (`t11-tests`' 49 lines added and 1 removed, the workflows'
    test alone), so the `NOT_YET` part is `t1-tests`' byte for byte: this
    plan's draft checked the form on `3451834a`'s `security.rs`, before rule
    9, byte for byte, and its fix pass on `21417392`'s, the difference rule
    9's lines alone. The form is read before the file is opened for writing
    (the replay's finding 4, decision 23). The
    binaries read files when they run, so no mutant rebuilds. By kind, each
    with what the prototype saw:
    - **Rule 1:** R1.1 the attribute removed from `nova-hir`'s root and
      R1.2 from `std/lib.rs` (a root outside `src/`), each crate's `cargo
      check` passing; R1.3 `warn` in `nova-lsp`; R1.4 the attribute in a
      comment in `nova-pm`'s root: each "the root's missing_docs is" its
      level.
    - **Rule 2:** R2.1 `#[allow(missing_docs)]` on a field of `nova-ast`;
      R2.2 `#![allow(missing_docs)]` at the top of `nova-mir`'s `mono.rs`;
      R2.3 `#[cfg_attr(test, allow(missing_docs))]` on `nova-diagnostics`'
      `Span`.
    - **The compiler:** C1 an undocumented `pub fn` in `nova-ast` and C2 an
      undocumented field of the runtime's `NovaStr`, each `cargo check`
      red with "missing documentation for"; U4 an undocumented `pub fn`
      under `#[allow(warnings)]`, red by the compiler too.
    - **`NOT_YET`:** N0 Task 1's tree, the 14 off their attribute, under
      the 14: green by design; N1 `nova-fmt` off the list without its
      attribute (rule 1); N2 with its attribute before a doc (the test
      passes, `cargo check -p nova-fmt` red); N3 left on the list after its
      attribute (the stale list).
    - **rustdoc:** D1 `` [`NoSuchItem`] `` in `nova-hir`, D2 a public doc of
      `nova-diagnostics` linking the private `notes`, D3 a bare `Vec<T>`,
      D4 a bare `https` address in `nova-fmt`: each red under `-D warnings`
      and a warning without it.
    - **Rule 9:** W1 `RUSTDOCFLAGS` out of the step; W2 the step moved to
      the `fmt` job; W3 the step before the Clippy runs.
    - **The slips, closed:** U1 `#![cfg_attr(test, warn(missing_docs))]` at
      `nova-ast`'s root and U1.2 `#![cfg_attr(not(test), warn(missing_docs))]`
      in `mono.rs`; U2 a field's doc emptied to `///` and U2.2 written as
      `#[doc = ""]`; U3 an undocumented `#[doc(hidden)] pub fn`: each the
      compiler passing and rule 2 red, naming its file, line and form.
    Part 4 ran all 26 as expected, 25 caught and N0 green, 0.0 to 3.8 s
    each; so did the replay at its last commit, 0.0 to 3.5 s each (decision
    23). Task 13, Step 5 expects `26 25 1 26`.
32. **What no test holds, and what is left to CI:** whether a doc is true
    (the review's, L7); rule 2's blind spots (Review Focus 2); the
    windows and macos builds of the 22 `deny`s and the `cargo doc` step on
    them (spec §3.3); the MSRV job's wasm32 check under 1.78; GitHub's
    reading of the step and its time; the Selfhost and release jobs, whose
    inputs change by doc comments alone.
33. **A failure outside a block:** a failure of any test outside the
    task's blocks, the IPv6 test aside (6.6's decision 86): that run of `S`
    once more; then the test alone five times, `S --lib -- <name> --exact`
    for a library's test or `S --test <target> -- <name> --exact` for an
    integration test's, each logged; passing each time, it goes in the
    ledger as a flake (6.5b's TLS tickets test flaked once so under load,
    6.6's ruling (aa)), and the task goes on; failing again, stop for the
    main session. No code changes for it.
34. **The review and its fixes:** the records come before the review (spec
    §7), so one fresh read-only reviewer reads the branch's diff from
    `3dd19405`, the spec with its amendment, this plan and the records, the
    Review Focus first, **every new and changed doc line against the code
    it documents, crate group by crate group** (R15): one reader for each
    of Tasks 2 to 10's blocks if its size needs it, as the main session
    decides, each fresh, with the three doubts the record names (Review
    Focus 1) for their groups, and one for the test, the step, the diff
    rule and the records.
    A fix is test first where a test can show it; a fix that changes what a
    record says, or moves a line one cites, brings it and `cites70.py`'s
    rows up to date in the same commit, `6.7a: the review's fixes`, each
    keeping the day Task 12 gave it; a fix that adds a dated line adds its
    row to `redate.sh`'s history; a fix may change doc lines, never code
    (L8): the diff rule holds after it. If a reviewer's report file is
    refused, its final message carries the report.
35. **The pull request:** its title spec §7's, "Phase 6.7a: missing_docs on
    every library crate"; not a draft (R12); its body as 6.6's (Summary,
    Changes, Testing, Stability, Phase Gate Criteria), from the ledger,
    naming the spec with its amendment's day, this plan and ADR 0070, no
    local path, no person, no model identifier outside its last three
    lines; it says what this pull request's CI shows first (decision 32);
    it ends as Task 13 gives it; sent once, re-sent once if the server
    changed it, read back (decision 30).
36. **The merge:** by rebase, on the user's word, pinned to the head's full
    40 hex digits, after `git fetch origin main` shows `main` at
    `07027df9`, the spec commit's parent; if it moved, stop and ask the
    user (`main`'s ruleset asks for the branch up to date). Never
    auto-merge. `main`'s new hashes go in the ledger; Task 14 follows.
37. **What this plan leaves out of 6.6's** **(differs from 6.6's plan):** no
    network step and no lock step (6.6's Task 1 and decisions 62 and 70);
    no `cargo-deny`, its copies, `deny`, `denyadv` or the inventory's
    `--check` (no lock, manifest, `deny.toml` or `.github/scripts` change;
    the Dependencies job holds them as on `main`); no fuzz binary; no
    `clang-18` command, release walk or `PGW` (no runtime, std, N or
    playground code changes, only doc comments, which no generated code
    reads; the Selfhost and Playground jobs build them as on `main`); no
    `dedup.py` (decision 28); no K17 checklist; no Release or Advisories
    workflow on this pull request (decision 29). What stays is 6.6's form:
    the env file, the ledger, `S` in three runs and `SH`, the checks at
    each task, the records' scripts, the mutants at the last commit, one
    fresh review, the user's word for the push and the merge.
38. **The gate** (spec §12), after `main`'s CI and the checks on `main`
    (Task 14), for the user, item by item, from the ledger: merged by rebase
    on their word, CI green on the pull request and on `main`'s merged
    commit; the plan's gate item 3, its Rust part
    (`docs/phase-6-plan.md:55-56`): `missing_docs` denied on every library
    crate, the 22, by the attribute at each root, held by
    `every_library_denies_missing_docs`, no other attribute naming the lint
    in their sources, no empty or hidden doc; `nova-cli` and
    `nova-bench-http` untouched; every gap the lint finds on Linux, Windows,
    macOS and wasm32 filled (L6); `cargo doc --locked --workspace
    --no-deps` under `RUSTDOCFLAGS=-D warnings` green in the Clippy job on
    three systems, held by rule 9, every new doc line read by the fresh
    review (L7); no visibility changed, by the diff rule (L8); the plan's
    6.7 amended into three pull requests and ADR 0070 recording L1 to L8
    (L1 to L4); fmt, Clippy, MSRV 1.78 and the package gate; the
    differential on three systems and the bootstrap, S1 == S2 == S3; ADR
    0070 and spec §8's notes merged. The gate's other parts are 6.7b's and
    6.7c's, and the book's 6.8's. Then 6.7b waits for the user's word.
39. **A gap Windows or macOS finds, and the step's times on CI**
    **(differs from spec §3.3, §4 and §8, and from ADR 0070 §12):** spec
    §3.3 and §4 and ADR 0070 §12 (`docs/adr/0070-rust-docs-and-6-7-in-three.md:324-325`)
    say what Clippy's windows and macos legs report "is fixed in the
    review's fixes", its count recorded in ADR 0070 (§8). Those legs first
    run on this pull request's CI, after the review's fixes are committed
    and pushed (Task 13, Steps 8 and 9; no draft pull request, R12), so
    this plan keeps a forward commit: a gap they report is fixed after the
    review's fixes, on the user's word (Task 13, Step 10), in doc lines
    alone (L8), test first by the leg itself, with Step 8's runs for a
    `.rs` fix. By the records' rule (decision 34), that commit brings ADR
    0070 up to date in the same commit: §12's last sentence, with the
    count, by system, and that the fix came in a commit after the review's
    fixes; and its Status (`:14-17`, "the figures here are local, measured
    in the prototype ... and name no CI run of this pull request (§12)"),
    which then says that §12's count is from this pull request's CI; with
    `cites70.py`'s rows if a cited line moves, the ADR keeping Task 12's
    day. If the legs report nothing, there is no commit, and §12's
    sentence stays as Task 12 wrote it: it says what is done with what the
    legs report, and with nothing reported its condition never comes true.
    **The `cargo doc` step's times** on the
    three legs (spec §4, "its time read from each leg's log and recorded in
    ADR 0070", and §8's figures) go to the ledger and, with the gate, to
    the user (Task 14, Step 3), not into ADR 0070. This is the smaller of
    the two changes: a commit for the times alone would follow the pull
    request's first CI run, need the user's word for its push and run CI
    again, while ADR 0070's figures are local and name no CI run of this
    pull request (its Status, `:14-17`); a fix commit made for a gap does
    not add them either. The spec's amendment records both (its item 17).

### Before Task 0: the plan's commit and the user's answer (the main session's step)

The main session does this itself, before any task runs; it is no
subagent's step.

- [ ] **Step 1: This plan's commit** (decision 27), on
  `claude/loving-archimedes-frtf5q-67a` at `3dd19405`, `git status --short`
  empty: the plan at the path `PLAN` names (the env file's, Conventions);
  the amendment appended to the spec, a blank line before it, its heading
  dated with the commit's UTC day; then the check that the heading carries
  that day, and the commit with its two trailer lines, its subject §7's
  item 2. The env file comes in Task 0, so every tool call of this step
  starts with `P=<the scratch directory>; export P; cd <the repository>`,
  the two paths the main session's own. First the branch, each a command of
  its own:

  ```sh
  git status --short
  git checkout claude/loving-archimedes-frtf5q-67a
  git rev-parse --short=8 HEAD; git log --oneline -1
  ```

  Expected: nothing; the checkout; `3dd19405` and `3dd19405 docs: the Phase
  6.7a spec is approved`. Another head, or a tree that is not clean: stop,
  and nothing is committed. Then the message:

```sh
mkdir -p "$P/exec67"
cat > "$P/exec67/msg-67-plan.txt" <<'EOF'
Plan Phase 6.7a: missing_docs, and the spec's dated amendment

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  Then, each a command of its own (the plan's and the amendment's drafts
  are the main session's, in `$P/plan67/`. The plan committed is
  `$P/plan67/plan-inlined.md`, not `plan-draft.md`, whose fourteen patch
  blocks each hold a one-line placeholder: before this step the main
  session writes `plan-inlined.md` from the draft, each placeholder line
  replaced by its patch's text, `$P/split67/patches/<name>.patch`, and
  checks that the env file's `block` takes each patch out of it byte for
  byte, so that the committed plan holds no placeholder. `cp` copies the
  plan byte for byte; the amendment's draft heading reads
  `## Amendment (2026-12-..)`, which the `sed` matches with its dots):

  ```sh
  mkdir -p docs/superpowers/plans; cp "$P/plan67/plan-inlined.md" docs/superpowers/plans/2026-12-19-phase-6-7a-missing-docs.md
  sed -n '1p' "$P/plan67/spec-amendment.md"
  { printf '\n'; sed "1s/^## Amendment ([0-9.-]*)$/## Amendment ($(date -u +%F))/" "$P/plan67/spec-amendment.md"; } >> docs/superpowers/specs/2026-12-19-phase-6-7a-missing-docs-design.md
  grep -c "^## Amendment ($(date -u +%F))$" docs/superpowers/specs/2026-12-19-phase-6-7a-missing-docs-design.md
  git add docs/superpowers; git status --short
  git commit -F "$P/exec67/msg-67-plan.txt"
  TZ=UTC git log -1 --date=format-local:%Y-%m-%d --format=%ad; sed -n 's/^## Amendment (\([0-9-]*\))$/\1/p' docs/superpowers/specs/2026-12-19-phase-6-7a-missing-docs-design.md
  ```

  Expected: `## Amendment (2026-12-..)`; then `1`, or `0` if the day turned
  between the `sed` and the count, the heading holding the day before: not
  a stop, and the append is not run again; the steps go on, the last line
  shows the two days, and the turn's commands below set the heading right
  (decision 23); `A` the plan and `M` the spec, alone; the commit; then the
  same day twice (the commit's and the heading's). **If the day turned
  between the heading and the commit** (the two days differ), the heading
  takes the commit's own day, which an amend keeps, and the commit is
  amended, before Task 0, each a command of its own. The `sed` rewrites the
  one heading in place; running the append again would add a second
  amendment:

  ```sh
  sed -i "s/^## Amendment ([0-9]\{4\}-[0-9][0-9]-[0-9][0-9])$/## Amendment ($(TZ=UTC git log -1 --date=format-local:%Y-%m-%d --format=%ad))/" docs/superpowers/specs/2026-12-19-phase-6-7a-missing-docs-design.md
  git add docs/superpowers; git status --short
  git commit --amend -F "$P/exec67/msg-67-plan.txt"
  git status --short; grep -c '^## Amendment (' docs/superpowers/specs/2026-12-19-phase-6-7a-missing-docs-design.md
  TZ=UTC git log -1 --date=format-local:%Y-%m-%d --format=%ad; sed -n 's/^## Amendment (\([0-9-]*\))$/\1/p' docs/superpowers/specs/2026-12-19-phase-6-7a-missing-docs-design.md
  ```

  Expected: nothing; `M` the spec alone; the amended commit, its `Date:`
  the first commit's; nothing and `1` (one amendment); then the commit's
  day twice. The replay printed each line as here on 2026-12-19: `3dd19405`,
  `## Amendment (2026-12-..)`, `1`, `A` the plan and `M` the spec, its
  commit `4bd562d8`, and `2026-12-19` twice; the day did not turn, so no
  amend (the rehearsal ran the turn, decision 23).
- [ ] **Step 2: One question.** The main session asks the user how to
  execute this plan: subagent-driven, which its header recommends, or
  inline. Nothing starts until the user has answered. The answer goes in
  the ledger (Task 0, Step 5). The replay reached the question and did not
  ask it, taking the default, subagent-driven (decision 23).

### Task 0: The baseline

**Files:** none in the repository. `$P/env67-exec.sh`, `$P/exec67/`,
`$P/ledger-67.md`.

- [ ] **Step 1: The env file, and the scripts every task uses.** Write
  `$P/env67-exec.sh` with the Conventions' text, `P` and the repository's
  path filled in; `bash -n` it; then, in every tool call from here on,
  `source "$P/env67-exec.sh"` first. It prints nothing; `grep nova-limit
  /proc/self/cgroup` prints `N:pids:/nova-limit`. Then `docsred.sh`, the
  docs tasks' red (decision 22; the split's `docs_red.sh` with each crate
  run alone and `security.rs` left as it is, which a `--lib` check does not
  build):

```sh
cat > "$P/exec67/docsred.sh" <<'NOVA_67_EOF'
#!/usr/bin/env bash
# docsred.sh TASK CRATE...: a docs task's red, before its block (the plan's
# decision on test first), as the split's docs_red.sh ran it. For each CRATE in
# turn, alone: its root, crates/CRATE/src/lib.rs, which must be as the spec's
# commit 3dd19405 has it, is written as the prototype's 625070d4 has it (that
# root with its `#![deny(missing_docs)]` and comment, nothing else); the disk
# read; `cargo check --locked -p CRATE --lib` (a check links nothing), its
# log $P/exec67/TASK-red-CRATE.txt; its exit, its count of
# `error: missing documentation` and its `could not compile` line printed; the
# root restored by `git checkout --`; and `git status --short` printed, which
# must be empty. Run from the repository's root with the env file sourced, the
# tree clean, before the task's block. It writes nothing else.
set -uo pipefail
task=${1:?usage: docsred.sh TASK CRATE...}; shift
[ -z "$(git status --porcelain)" ] || { echo "docsred: the tree is not clean: stop"; exit 1; }
for k in "$@"; do
  root="crates/$k/src/lib.rs"
  git diff --quiet 3dd19405 -- "$root" || { echo "docsred: $root differs from 3dd19405: stop"; exit 1; }
  git show "625070d4:$root" > "$root"
  echo "docsred: $k: $(git diff --numstat -- "$root" | awk '{print "+" $1 " -" $2}') in $root"
  { echo "$task red, $k: before cargo check"; df -m / | tail -1; } >> "$P/exec67/logs/df.log"
  tail -n 1 "$P/exec67/logs/df.log"
  log="$P/exec67/$task-red-$k.txt"
  cargo check --locked -p "$k" --lib > "$log" 2>&1
  rc=$?
  echo "docsred: $k: exit $rc; missing documentation, total: $(grep -c '^error: missing documentation' "$log")"
  grep '^error: could not compile' "$log"
  git checkout -- "$root"
  echo "docsred: status after restore: [$(git status --short | tr '\n' ' ')]"
done
NOVA_67_EOF
```

  and `diffrule70.py`, L8's diff rule as the layout ruling reads it
  (decision 14):

```sh
cat > "$P/exec67/diffrule70.py" <<'NOVA_67_EOF'
#!/usr/bin/env python3
"""diffrule70.py [BASE [TIP]]: the spec's §3.8 diff rule (R11, L8), as the
main session's layout ruling reads it, run from the repository's root.

Outside `crates/nova-cli/tests/security.rs`, every `.rs` file that differs
between BASE (default 3dd19405, the spec's commit) and TIP (a commit, or the
working tree when no TIP is given) may differ only in:
  - comment lines, whose text starts with `//` (`//`, `///`, `//!`);
  - the lines `#![deny(missing_docs)]`, one a library root, and the one
    `#[allow(rustdoc::invalid_html_tags)]`, `BuildCmd`'s (the user's word);
  - layout: whitespace, and a trailing comma before a closing brace, so that
    a struct-like variant's fields laid one per line (rustfmt's form) pass.
Each file's text has those lines dropped, every whitespace character
removed and `,}` read as `}`, on both sides; the two must be equal. It
prints each file that differs beyond that (its first differing offset in the
normalised text, never its text), the count of comment lines added and
removed, the attributes added, and `diffrule: ok N files` or
`diffrule: FAILED (N)`. It reads files with `git show` and `git diff`, and
the working tree for TIP's side when no TIP is given; it writes nothing."""
import re
import subprocess
import sys

args = sys.argv[1:]
BASE = args[0] if args else "3dd19405"
TIP = args[1] if len(args) > 1 else None
SKIP = "crates/nova-cli/tests/security.rs"
ALLOWED = {"#![deny(missing_docs)]", "#[allow(rustdoc::invalid_html_tags)]"}


def git(*a):
    return subprocess.run(["git", "-c", "core.quotepath=off", *a], capture_output=True, text=True,
                          encoding="utf-8", check=True).stdout


def show(rev, path):
    r = subprocess.run(["git", "show", f"{rev}:{path}"], capture_output=True, text=True, encoding="utf-8")
    return r.stdout if r.returncode == 0 else ""


def side(path):
    if TIP:
        return show(TIP, path)
    try:
        return open(path, encoding="utf-8").read()
    except FileNotFoundError:
        return ""


def norm(text):
    kept = [l for l in text.split("\n") if not l.strip().startswith("//") and l.strip() not in ALLOWED]
    return re.sub(r"\s+", "", "\n".join(kept)).replace(",}", "}")


spec = [BASE, TIP] if TIP else [BASE]
files = [f for f in git("diff", "--name-only", *spec, "--", "*.rs").split("\n") if f and f != SKIP]
bad = 0
comments_added = comments_removed = attrs = 0
for f in files:
    for l in git("diff", "-U0", *spec, "--", f).split("\n"):
        if l.startswith(("+++", "---")):
            continue
        if l.startswith(("+", "-")):
            body = l[1:].strip()
            if body.startswith("//"):
                if l[0] == "+":
                    comments_added += 1
                else:
                    comments_removed += 1
            elif body in ALLOWED and l[0] == "+":
                attrs += 1
    a, b = norm(show(BASE, f)), norm(side(f))
    if a != b:
        at = next((i for i, (x, y) in enumerate(zip(a, b)) if x != y), min(len(a), len(b)))
        print(f"diffrule: {f}: the code differs beyond comments, the attributes and layout "
              f"(normalised offset {at})")
        bad += 1
print(f"diffrule: {len(files)} .rs files differ outside {SKIP}; comment lines +{comments_added} "
      f"-{comments_removed}; attributes added {attrs}")
print(f"diffrule: ok {len(files)} files" if not bad else f"diffrule: FAILED ({bad})")
sys.exit(1 if bad else 0)
NOVA_67_EOF
```

  Then, each a command of its own:

  ```sh
  bash -n "$P/exec67/docsred.sh"; echo "exit $?"
  python3 -I -m py_compile "$P/exec67/diffrule70.py"; echo "exit $?"
  git cat-file -t 625070d4; git diff --stat 3dd19405 625070d4 | tail -n 1
  python3 -I "$P/exec67/diffrule70.py" 3dd19405 21417392 | tail -n 2
  python3 -I "$P/exec67/diffrule70.py" b99e0134 e5901d9c | tail -n 1
  python3 -I "$P/exec67/diffrule70.py" | tail -n 2
  ```

  Expected: `exit 0` twice; `commit` and ` 22 files changed, 45
  insertions(+)` (the prototype's part 1, the 22 roots' attributes alone,
  which `docsred.sh` reads); `diffrule: 57 .rs files differ outside
  crates/nova-cli/tests/security.rs; comment lines +852 -61; attributes
  added 23` and `diffrule: ok 57 files` (the split's last commit: the 22
  attributes and `BuildCmd`'s allow); `diffrule: FAILED (29)` (6.6's code,
  the rule's red); `diffrule: 0 .rs files differ outside
  crates/nova-cli/tests/security.rs; comment lines +0 -0; attributes added
  0` and `diffrule: ok 0 files` (the working tree at the base). This plan's
  draft ran the second and third lines so on 2026-12-19, and the rule at
  each split commit (each task's Expected below). The replay printed each
  line as here (2026-12-19).
- [ ] **Step 2: The branch, the tools and the disk.** Each a command of its
  own: `git log --oneline -2` shows this plan's commit on `3dd19405`;
  `git status --short` prints nothing; `rustup toolchain list` lists
  `stable-x86_64-unknown-linux-gnu` and `1.78-x86_64-unknown-linux-gnu`,
  and no `1.78.0-x86_64-unknown-linux-gnu`, and `echo
  "$RUSTUP_AUTO_INSTALL"` prints `0` (the env file's; decision 26); `rustup
  target list --installed` lists `wasm32-unknown-unknown` and
  `x86_64-unknown-linux-gnu`; `rustc -V` is 1.97 (`rustc 1.97.0 (2d8144b78
  2026-07-07)` on 2026-12-16, 6.6's Task 0) and `RUSTUP_TOOLCHAIN=1.78 rustc
  -V` is 1.78 (`rustc 1.78.0 (9b00956e5 2024-04-29)`); `node -v` is v22;
  `python3 -I -c 'import yaml; print(yaml.__version__)'` prints `6.0.1`
  (with `-I`, as Task 11's reading runs it; without it, the user site's
  `6.0.3`: the replay's finding 1);
  `sha256sum Cargo.lock` prints
  `b21f30d13219b7313eed2c08d60796d84afaffa8b292b7d70fc5ccc1813043d7`;
  `nproc` prints 4. The disk check, the log's first line: `dfchk "Task 0
  Step 2, the start"`. Expected: at least 6,451 MiB (16,766 on 2026-12-19;
  decision 28). The replay printed each line as here (2026-12-19), but
  PyYAML's: its plain `python3 -c` printed `6.0.3` and `python3 -I -c`
  `6.0.1` (finding 1, now this step's command); it read 16,761 MiB.
- [ ] **Step 3: The build.** Each a command of its own:

  ```sh
  dfchk "Task 0 Step 3, before the baseline's build"
  cargo build --locked --workspace
  cargo test --locked --workspace --no-run
  dfchk "Task 0 Step 3, after the build"
  ```

  Expected: each build `Finished`, with no warning (`cargo build` 11.7 s in
  part 3); each reading at least 6,451 MiB. The replay printed so
  (2026-12-19): 9.82 and 28.31 s.
- [ ] **Step 4: The suite at the base.** `S` in three runs (prefix `s0`),
  all three globs, then `SH > "$P/exec67/sh-0.txt" 2>&1` with its build,
  each as the Conventions' blocks write them, with this step's labels; then
  `./target/debug/nova fmt --check std examples selfhost; echo "exit $?"`.
  Expected: `1376 1 8` (24 result lines), `2 0 0` (22) and `1632 0 1` (73):
  `3010 1 9 119`, the IPv6 test the one failure, as 6.6's last run gave it
  at `e5901d9c`, whose `.rs` files are these (Base); `grep -c 'Running
  tests/selfhost.rs'` prints `0` and `grep -c 'Running tests/security.rs'`
  `1`, its `test result: ok. 18 passed`; `SH`: `73 passed; 0 failed; 3
  ignored`, `finished in` about 160 to 175 s (the split's 164.11 to 171.12
  s on trees that differ by doc comments: a time is a record, not a check);
  `exit 0`; the disk at least 9,000 MiB before the third run. The replay
  printed each line as here (2026-12-19): `S`'s runs in 121, 2 and 251 s,
  `security`'s `18 passed` in 0.90 s, `SH` 170.91 s; 16,757 MiB before the
  third run and 14,500 right after it. Then `cleantmp`.
- [ ] **Step 5: The ledger.** Start `$P/ledger-67.md` with the date, the
  branch's head, the toolchains (`rustc -V` of stable and of 1.78,
  `rustup toolchain list`, and the stable's targets), `node -v`, PyYAML's
  version, the lock's sha256, the CPUs (`nproc`), the disk, Steps 1, 3 and
  4's figures, and the execution style the user chose.

### Task 1: The test: every library denies missing_docs, and the eight libraries with no gap

**Files:** modify `crates/nova-cli/tests/security.rs` (the tests block,
+349 -43: `crate_roots` giving each root's `Kind`; `lint_level`, `root_lint`
and `levels_under_a_condition` taking the lint's name, the `unsafe` scan
passing `unsafe_code`; `lexed` and `newline_before`; `NOT_YET`, the 14;
`missing_docs_attributes`; `every_library_denies_missing_docs`; the unit's
`missing_docs` cases and
`rule_2_reads_the_lint_s_attributes_and_empty_or_hidden_docs`); the code
block, the attribute and its comment at the eight roots with no gap:
`src/lib.rs` of `nova-bundler`, `nova-codegen-cranelift`,
`nova-codegen-llvm`, `nova-codegen-wasm`, `nova-doc`, `nova-lsp` and
`nova-test`, and `std/lib.rs` (8 files, +16).

- [ ] **Step 1: The tests.** `patch_block t1-tests` (the block below), then
  `git status --short`. Expected: nothing from `patch_block`; ` M
  crates/nova-cli/tests/security.rs` alone.

<!-- patch t1-tests -->
````diff
diff --git a/crates/nova-cli/tests/security.rs b/crates/nova-cli/tests/security.rs
index bcfb7a8e..d60b7a39 100644
--- a/crates/nova-cli/tests/security.rs
+++ b/crates/nova-cli/tests/security.rs
@@ -5,7 +5,8 @@
 //! file by file and kind by kind, against `docs/security/unsafe.md`'s
 //! tables; every native source against its list; each crate root's
 //! `unsafe_code` lint against its table of crates; and `nova-lexer`'s
-//! `logos` feature. The dependency inventory:
+//! `logos` feature. Every library's `missing_docs`, denied at its root
+//! alone, with no empty or hidden doc (6.7a's spec, §3.5). The dependency inventory:
 //! `docs/security/dependencies.md`'s tables against `Cargo.lock`,
 //! `deny.toml`'s licences and the VS Code extension's lock, and
 //! `THIRD-PARTY-NOTICES` against the crates in `nova`. The workflows
@@ -78,8 +79,15 @@ fn is_ident(c: char) -> bool {
 /// spaces, newlines kept: an `unsafe` in prose or in a literal is not
 /// counted, and every index keeps its line.
 fn blank(src: &str) -> Vec<char> {
+    lexed(src).0
+}
+
+/// [`blank`]'s text, and where each line comment (`//`, `///`, `//!`)
+/// starts in it.
+fn lexed(src: &str) -> (Vec<char>, Vec<usize>) {
     let s: Vec<char> = src.chars().collect();
     let mut out = s.clone();
+    let mut line_comments = Vec::new();
     let at = |i: usize, pat: &str| {
         pat.chars()
             .enumerate()
@@ -89,6 +97,7 @@ fn blank(src: &str) -> Vec<char> {
     while i < s.len() {
         let start = i;
         if at(i, "//") {
+            line_comments.push(i);
             while i < s.len() && s[i] != '\n' {
                 i += 1;
             }
@@ -123,7 +132,7 @@ fn blank(src: &str) -> Vec<char> {
             }
         }
     }
-    out
+    (out, line_comments)
 }
 
 /// Where a raw string that starts at `i` ends: `r"…"`, `br#"…"#`, `cr"…"`,
@@ -200,6 +209,11 @@ fn skip_ws(b: &[char], mut i: usize) -> usize {
     i
 }
 
+/// The index of the first character of the line that holds `i`.
+fn newline_before(s: &[char], i: usize) -> usize {
+    s[..i].iter().rposition(|&c| c == '\n').map_or(0, |n| n + 1)
+}
+
 /// The index after the tokens `toks`, matched from `i` with whitespace
 /// allowed before each, a word whole; or `None`.
 fn tokens(b: &[char], mut i: usize, toks: &[&str]) -> Option<usize> {
@@ -323,9 +337,9 @@ fn unsafe_form(b: &[char], after: usize) -> Option<&'static str> {
 }
 
 /// The level (`allow`, `warn`, `deny` or `forbid`) an attribute at `i`
-/// sets for `unsafe_code`, if it names that lint, and whether the
-/// attribute is inner (`#![...]`).
-fn unsafe_code_level(b: &[char], i: usize) -> Option<(&'static str, bool)> {
+/// sets for `lint` (`unsafe_code`, `missing_docs`), if it names that lint,
+/// and whether the attribute is inner (`#![...]`).
+fn lint_level(b: &[char], i: usize, lint: &str) -> Option<(&'static str, bool)> {
     let (j, inner) = match tokens(b, i, &["#", "!", "["]) {
         Some(j) => (j, true),
         None => (tokens(b, i, &["#", "["])?, false),
@@ -336,29 +350,35 @@ fn unsafe_code_level(b: &[char], i: usize) -> Option<(&'static str, bool)> {
             let lints: String = b[open..close].iter().collect();
             return lints
                 .split(',')
-                .any(|lint| lint.trim() == "unsafe_code")
+                .any(|named| named.trim() == lint)
                 .then_some((level, inner));
         }
     }
     None
 }
 
-/// Whether an attribute at `i` is a `cfg_attr`, inner or outer, whose
-/// attributes allow `unsafe_code` under its condition.
-fn allows_under_a_condition(b: &[char], i: usize) -> bool {
+/// The levels (`allow`, `warn`, `deny`, `forbid`) an attribute at `i`
+/// sets for `lint` under a condition, in order, if it is a `cfg_attr`,
+/// inner or outer, whose attributes name that lint.
+fn levels_under_a_condition(b: &[char], i: usize, lint: &str) -> Vec<&'static str> {
     let Some(j) = tokens(b, i, &["#", "!", "["]).or_else(|| tokens(b, i, &["#", "["])) else {
-        return false;
+        return Vec::new();
     };
     let Some(open) = tokens(b, j, &["cfg_attr", "("]) else {
-        return false;
+        return Vec::new();
     };
-    (open..closing(b, open - 1)).any(|k| {
-        !is_ident(b[k - 1])
-            && tokens(b, k, &["allow", "("]).is_some_and(|at| {
+    let mut levels = Vec::new();
+    for k in (open..closing(b, open - 1)).filter(|&k| is_ident(b[k]) && !is_ident(b[k - 1])) {
+        for level in ["allow", "warn", "deny", "forbid"] {
+            if let Some(at) = tokens(b, k, &[level, "("]) {
                 let lints: String = b[at..closing(b, at - 1)].iter().collect();
-                lints.split(',').any(|lint| lint.trim() == "unsafe_code")
-            })
-    })
+                if lints.split(',').any(|named| named.trim() == lint) {
+                    levels.push(level);
+                }
+            }
+        }
+    }
+    levels
 }
 
 /// Whether the word that ends just before `i`, whitespace aside, is
@@ -395,8 +415,8 @@ fn scan(path: &str, src: &str) -> Result<Scan, String> {
             {
                 mark("#[no_mangle]", i);
             }
-            if matches!(unsafe_code_level(&b, i), Some(("allow", _)))
-                || allows_under_a_condition(&b, i)
+            if matches!(lint_level(&b, i, "unsafe_code"), Some(("allow", _)))
+                || levels_under_a_condition(&b, i, "unsafe_code").contains(&"allow")
             {
                 mark("allow(unsafe_code)", i);
             }
@@ -675,10 +695,17 @@ fn native_sources(root: &Path) -> BTreeSet<String> {
         .collect()
 }
 
-/// Each workspace member's library and binary roots, with its name:
-/// `[lib]`'s `path` or `src/lib.rs`, each `[[bin]]`'s `path` or
-/// `src/main.rs`, and `src/bin/*.rs`.
-fn crate_roots(root: &Path) -> BTreeSet<(String, String)> {
+/// What a crate root builds.
+#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
+enum Kind {
+    Library,
+    Binary,
+}
+
+/// Each workspace member's library and binary roots, with its name and
+/// kind: `[lib]`'s `path` or `src/lib.rs`, a library; each `[[bin]]`'s
+/// `path` or `src/main.rs`, and `src/bin/*.rs`, a binary.
+fn crate_roots(root: &Path) -> BTreeSet<(String, String, Kind)> {
     let workspace: toml_edit::DocumentMut = read(&root.join("Cargo.toml"))
         .parse()
         .expect("the root Cargo.toml parses");
@@ -710,28 +737,31 @@ fn crate_roots(root: &Path) -> BTreeSet<(String, String)> {
             .as_str()
             .expect("a package name")
             .to_string();
-        let mut add = |path: &str| roots.insert((name.clone(), format!("{dir}/{path}")));
+        let mut add =
+            |path: &str, kind| roots.insert((name.clone(), format!("{dir}/{path}"), kind));
         let exists = |path: &str| root.join(&dir).join(path).is_file();
         match manifest.get("lib").and_then(|lib| lib.get("path")) {
             Some(path) => {
-                add(path.as_str().expect("[lib] path"));
+                add(path.as_str().expect("[lib] path"), Kind::Library);
             }
             None if exists("src/lib.rs") => {
-                add("src/lib.rs");
+                add("src/lib.rs", Kind::Library);
             }
             None => {}
         }
         match manifest.get("bin").and_then(|bin| bin.as_array_of_tables()) {
             Some(bins) => {
                 for bin in bins {
-                    add(bin
-                        .get("path")
-                        .and_then(|p| p.as_str())
-                        .unwrap_or("src/main.rs"));
+                    add(
+                        bin.get("path")
+                            .and_then(|p| p.as_str())
+                            .unwrap_or("src/main.rs"),
+                        Kind::Binary,
+                    );
                 }
             }
             None if exists("src/main.rs") => {
-                add("src/main.rs");
+                add("src/main.rs", Kind::Binary);
             }
             None => {}
         }
@@ -740,7 +770,7 @@ fn crate_roots(root: &Path) -> BTreeSet<(String, String)> {
                 let file = entry.expect("src/bin").file_name();
                 let file = file.to_string_lossy();
                 if file.ends_with(".rs") {
-                    add(&format!("src/bin/{file}"));
+                    add(&format!("src/bin/{file}"), Kind::Binary);
                 }
             }
         }
@@ -748,13 +778,13 @@ fn crate_roots(root: &Path) -> BTreeSet<(String, String)> {
     roots
 }
 
-/// The level each inner attribute of `src` that names `unsafe_code` sets,
-/// in order, joined by `, `; or `none`.
-fn root_lint(src: &str) -> String {
+/// The level each inner attribute of `src` that names `lint` sets, in
+/// order, joined by `, `; or `none`.
+fn root_lint(src: &str, lint: &str) -> String {
     let b = blank(src);
     let levels: Vec<&str> = (0..b.len())
         .filter(|&i| b[i] == '#')
-        .filter_map(|i| unsafe_code_level(&b, i))
+        .filter_map(|i| lint_level(&b, i, lint))
         .filter(|&(_, inner)| inner)
         .map(|(level, _)| level)
         .collect();
@@ -859,9 +889,12 @@ fn every_unsafe_is_in_the_inventory() {
             row[1]
         );
     }
-    let roots = crate_roots(&root);
+    let roots: BTreeSet<(String, String)> = crate_roots(&root)
+        .into_iter()
+        .map(|(name, file, _)| (name, file))
+        .collect();
     for (name, file) in &roots {
-        let lint = root_lint(&read(&root.join(file)));
+        let lint = root_lint(&read(&root.join(file)), "unsafe_code");
         match said.get(&(name.clone(), file.clone())) {
             None => problems.push(format!(
                 "{name} ({file}): a root with no row in the crates' table, its lint {lint}"
@@ -888,6 +921,187 @@ fn every_unsafe_is_in_the_inventory() {
     );
 }
 
+/// The libraries still to be documented: each denies `missing_docs` with
+/// its docs, and leaves this list in the same commit (spec
+/// `docs/superpowers/specs/2026-12-19-phase-6-7a-missing-docs-design.md`
+/// §3.5, §7).
+const NOT_YET: [&str; 14] = [
+    "nova-ast",
+    "nova-diagnostics",
+    "nova-driver",
+    "nova-fmt",
+    "nova-hir",
+    "nova-index",
+    "nova-lexer",
+    "nova-mir",
+    "nova-parser",
+    "nova-playground",
+    "nova-pm",
+    "nova-resolver",
+    "nova-runtime",
+    "nova-typeck",
+];
+
+/// What in the file `rel` (text `src`), outside its test code, names
+/// `missing_docs` or slips past it, each as `rel:line: what`: a level,
+/// inner or outer, or a `cfg_attr` that sets one; an empty doc, a run of
+/// `///` lines on their own that hold only whitespace, or `#[doc = ""]`;
+/// and `#[doc(hidden)]`, which the lint does not read past. The root's own
+/// inner attributes are rule 1's, and left out when `root` is set.
+fn missing_docs_attributes(rel: &str, src: &str, root: bool) -> Vec<String> {
+    let (b, line_comments) = lexed(src);
+    let s: Vec<char> = src.chars().collect();
+    let (spans, _, _) = test_code(&b);
+    let newlines: Vec<usize> = (0..b.len()).filter(|&i| b[i] == '\n').collect();
+    let line = |i: usize| newlines.partition_point(|&n| n < i) + 1;
+    let in_tests = |i: usize| spans.iter().any(|&(start, end)| start <= i && i < end);
+    let mut found = Vec::new();
+    // `///` lines on their own, outside test code, by line: whether each
+    // holds only whitespace. A run of them all blank is an empty doc.
+    let mut docs: Vec<(usize, bool)> = line_comments
+        .iter()
+        .filter(|&&i| s[i..].starts_with(&['/', '/', '/']) && s.get(i + 3) != Some(&'/'))
+        .filter(|&&i| (newline_before(&s, i)..i).all(|k| s[k].is_whitespace()) && !in_tests(i))
+        .map(|&i| {
+            let end = s[i..]
+                .iter()
+                .position(|&c| c == '\n')
+                .map_or(s.len(), |n| i + n);
+            (line(i), s[i + 3..end].iter().all(|c| c.is_whitespace()))
+        })
+        .collect();
+    docs.push((usize::MAX, false));
+    let mut run_start = 0;
+    for k in 1..docs.len() {
+        if docs[k].0 != docs[k - 1].0 + 1 {
+            if docs[run_start..k].iter().all(|&(_, empty)| empty) {
+                found.push(format!("{rel}:{}: an empty doc comment", docs[run_start].0));
+            }
+            run_start = k;
+        }
+    }
+    for i in (0..b.len()).filter(|&i| b[i] == '#') {
+        if in_tests(i) {
+            continue;
+        }
+        if let Some(j) = tokens(&b, i, &["#", "[", "doc", "="]) {
+            let at = skip_ws(&s, j);
+            if let Some(end) = string(&s, at) {
+                if s[at + 1..end - 1].iter().all(|c| c.is_whitespace()) {
+                    found.push(format!("{rel}:{}: #[doc = \"\"], an empty doc", line(i)));
+                }
+            }
+        }
+        let inner = tokens(&b, i, &["#", "!", "["]);
+        if let Some(open) = inner
+            .or_else(|| tokens(&b, i, &["#", "["]))
+            .and_then(|j| tokens(&b, j, &["doc", "("]))
+        {
+            let words: String = b[open..closing(&b, open - 1)].iter().collect();
+            if words.split(',').any(|word| word.trim() == "hidden") {
+                let bang = if inner.is_some() { "!" } else { "" };
+                found.push(format!(
+                    "{rel}:{}: #{bang}[doc(hidden)], which hides an item from missing_docs",
+                    line(i)
+                ));
+            }
+        }
+        match lint_level(&b, i, "missing_docs") {
+            Some((_, true)) if root => {}
+            Some((level, inner)) => {
+                let bang = if inner { "!" } else { "" };
+                found.push(format!("{rel}:{}: #{bang}[{level}(missing_docs)]", line(i)));
+            }
+            None => {
+                for level in levels_under_a_condition(&b, i, "missing_docs") {
+                    found.push(format!(
+                        "{rel}:{}: a cfg_attr sets missing_docs to {level}",
+                        line(i)
+                    ));
+                }
+            }
+        }
+    }
+    found
+}
+
+/// Every library denies `missing_docs` at its root, and nothing else in
+/// its sources names the lint (spec
+/// `docs/superpowers/specs/2026-12-19-phase-6-7a-missing-docs-design.md`
+/// §3.5). Rule 1: each library root's inner attributes naming the lint
+/// are exactly `deny`. Rule 2: no other attribute in the `.rs` files
+/// under the root's directory, test code aside as the `unsafe` scan finds
+/// it, names it: no `allow`, `warn` or `forbid` on an item or a module,
+/// and no `cfg_attr` that sets it, at any level. Nor is a doc there empty,
+/// or an item hidden by `#[doc(hidden)]`: the lint takes either as
+/// documented (ADR 0070). The binaries are not read.
+#[test]
+fn every_library_denies_missing_docs() {
+    let root = root();
+    let mut problems = Vec::new();
+    let libraries: Vec<(String, String)> = crate_roots(&root)
+        .into_iter()
+        .filter(|&(_, _, kind)| kind == Kind::Library)
+        .map(|(name, file, _)| (name, file))
+        .collect();
+    assert!(!libraries.is_empty(), "no library found in the workspace");
+    for name in NOT_YET {
+        if !libraries.iter().any(|(library, _)| library == name) {
+            problems.push(format!("{name}: on NOT_YET, and no such library"));
+        }
+    }
+    for (name, file) in &libraries {
+        let lint = root_lint(&read(&root.join(file)), "missing_docs");
+        if NOT_YET.contains(&name.as_str()) {
+            if lint != "none" {
+                problems.push(format!(
+                    "{name} ({file}): on NOT_YET, and its root has {lint}: take it off \
+                     the list"
+                ));
+            }
+        } else if lint != "deny" {
+            problems.push(format!(
+                "{name} ({file}): the root's missing_docs is {lint}; a library has \
+                 `#![deny(missing_docs)]`, and no other level"
+            ));
+        }
+
+        let dir = file.rsplit_once('/').map_or("", |(dir, _)| dir);
+        let mut all = Vec::new();
+        files(&root, dir, &mut all);
+        let sources: Vec<(String, String)> = all
+            .into_iter()
+            .filter(|rel| rel.ends_with(".rs") && !under_tests(rel))
+            .map(|rel| {
+                let src = read(&root.join(&rel));
+                (rel, src)
+            })
+            .collect();
+        let named: BTreeSet<String> = sources
+            .iter()
+            .flat_map(|(rel, src)| {
+                test_code(&blank(src))
+                    .1
+                    .into_iter()
+                    .flat_map(move |m| module_files(rel, &m))
+            })
+            .collect();
+        for (rel, src) in &sources {
+            if named.contains(rel) || test_code(&blank(src)).2 {
+                continue;
+            }
+            problems.extend(missing_docs_attributes(rel, src, rel == file));
+        }
+    }
+    assert!(
+        problems.is_empty(),
+        "a library that does not deny missing_docs, an attribute that \
+         names it beside the root's, or an empty or hidden doc:\n{}\nevery \
+         public item of a library has a doc comment (ADR 0070)",
+        problems.join("\n")
+    );
+}
+
 /// `nova-lexer` takes `logos` with its `forbid_unsafe` feature. Its derive
 /// writes no `unsafe` for this grammar, so the crate's `forbid` builds
 /// without it; the feature keeps `logos`'s own unchecked reads, which its
@@ -1134,7 +1348,7 @@ fn the_dependency_inventory_matches_the_lock() {
     //    once; the lock has no other source but the workspace's members.
     let members: BTreeSet<String> = crate_roots(&root)
         .into_iter()
-        .map(|(name, _)| name)
+        .map(|(name, _, _)| name)
         .collect();
     let lock: toml_edit::DocumentMut = read(&root.join("Cargo.lock"))
         .parse()
@@ -1694,19 +1908,111 @@ fn test_files_and_modules_are_found_by_their_paths() {
 
 #[test]
 fn a_root_lint_is_read_from_its_inner_attributes() {
+    let unsafe_code = |src| root_lint(src, "unsafe_code");
     assert_eq!(
-        root_lint("//! Docs.\n\n// Why.\n#![forbid(unsafe_code)]\n\nmod a;\n"),
+        unsafe_code("//! Docs.\n\n// Why.\n#![forbid(unsafe_code)]\n\nmod a;\n"),
         "forbid"
     );
     assert_eq!(
-        root_lint("#![deny(unsafe_code)]\n#[allow(unsafe_code)]\nfn f() {}\n"),
+        unsafe_code("#![deny(unsafe_code)]\n#[allow(unsafe_code)]\nfn f() {}\n"),
         "deny"
     );
-    assert_eq!(root_lint("// #![forbid(unsafe_code)]\nmod a;\n"), "none");
+    assert_eq!(unsafe_code("// #![forbid(unsafe_code)]\nmod a;\n"), "none");
     assert_eq!(
-        root_lint("#![forbid(missing_docs)]\n#![warn(unsafe_code)]\n"),
+        unsafe_code("#![forbid(missing_docs)]\n#![warn(unsafe_code)]\n"),
         "warn"
     );
+    let missing_docs = |src| root_lint(src, "missing_docs");
+    let root = "//! Docs.\n\n// Why.\n#![forbid(unsafe_code)]\n#![deny(missing_docs)]\n\nmod a;\n";
+    assert_eq!(missing_docs(root), "deny");
+    assert_eq!(unsafe_code(root), "forbid");
+    assert_eq!(missing_docs("#![forbid(unsafe_code)]\nmod a;\n"), "none");
+    assert_eq!(
+        missing_docs("// #![deny(missing_docs)]\n#![forbid(unsafe_code)]\n"),
+        "none"
+    );
+    assert_eq!(
+        missing_docs("#![warn(missing_docs, unsafe_code)]\n#[allow(missing_docs)]\nfn f() {}\n"),
+        "warn"
+    );
+}
+
+/// Rule 2 reads, outside test code: an attribute naming `missing_docs`
+/// beside the root's, under a `cfg_attr` at any level (U1); an empty doc,
+/// a run of `///` lines that hold only whitespace, or `#[doc = ""]` (U2),
+/// and not a blank `///` line inside a longer doc; and `#[doc(hidden)]`,
+/// which hides an item from the lint (U3).
+#[test]
+fn rule_2_reads_the_lint_s_attributes_and_empty_or_hidden_docs() {
+    let read = |src, root| missing_docs_attributes("x.rs", src, root);
+    let none: [&str; 0] = [];
+    assert_eq!(read("#![deny(missing_docs)]\n", true), none);
+    assert_eq!(
+        read(
+            "#![deny(missing_docs)]\n#[allow(missing_docs)]\nfn f() {}\n",
+            true
+        ),
+        ["x.rs:2: #[allow(missing_docs)]"]
+    );
+    assert_eq!(
+        read("#![warn(missing_docs)]\n", false),
+        ["x.rs:1: #![warn(missing_docs)]"]
+    );
+    assert_eq!(
+        read(
+            "#![deny(missing_docs)]\n#![cfg_attr(test, warn(missing_docs))]\n\
+             #[cfg_attr(not(test), deny(dead_code, missing_docs))]\n\
+             #[cfg_attr(test, allow(missing_docs))]\n#[cfg_attr(test, allow(dead_code))]\n",
+            true
+        ),
+        [
+            "x.rs:2: a cfg_attr sets missing_docs to warn",
+            "x.rs:3: a cfg_attr sets missing_docs to deny",
+            "x.rs:4: a cfg_attr sets missing_docs to allow",
+        ]
+    );
+    assert_eq!(
+        read(
+            "///\npub struct A {\n    ///   \n    ///\n    pub a: u8,\n}\n\
+             #[doc = \"\"]\npub fn f() {}\n#[doc = \" \"]\npub fn g() {}\n",
+            false
+        ),
+        [
+            "x.rs:1: an empty doc comment",
+            "x.rs:3: an empty doc comment",
+            "x.rs:7: #[doc = \"\"], an empty doc",
+            "x.rs:9: #[doc = \"\"], an empty doc",
+        ]
+    );
+    assert_eq!(
+        read(
+            "/// One.\n///\n/// Two.\npub fn f() {}\n/// Three.\n///\npub fn g() {}\n\
+             //// Not a doc.\n///// Nor this.\n#[doc = \"Four.\"]\npub fn h() {}\n\
+             const S: &str = \"\n///\n\";\n// ///\n",
+            false
+        ),
+        none
+    );
+    assert_eq!(
+        read(
+            "#[doc(hidden)]\npub fn f() {}\n#![doc(hidden)]\n#[doc(alias = \"g\", hidden)]\n\
+             pub fn g() {}\n#[doc(alias = \"hidden\")]\npub fn h() {}\n",
+            false
+        ),
+        [
+            "x.rs:1: #[doc(hidden)], which hides an item from missing_docs",
+            "x.rs:3: #![doc(hidden)], which hides an item from missing_docs",
+            "x.rs:4: #[doc(hidden)], which hides an item from missing_docs",
+        ]
+    );
+    assert_eq!(
+        read(
+            "#[cfg(test)]\nmod tests {\n    ///\n    #[doc(hidden)]\n    #[allow(missing_docs)]\n    \
+             pub fn t() {}\n}\n",
+            false
+        ),
+        none
+    );
 }
 
 // The workflows (spec §3.8 to §3.12, R30): each file in
````

- [ ] **Step 2: Their failure.** Each a command of its own:

  ```sh
  dfchk "Task 1 Step 2, before the build"
  cargo build --locked --workspace
  cargo test --locked --workspace --no-run > "$P/exec67/t1-build.txt" 2>&1; echo "exit $?"; grep -c '^warning\|^error' "$P/exec67/t1-build.txt"
  cleantmp; dfchk "Task 1 Step 2, before security"
  S --test security > "$P/exec67/t1-red.txt" 2>&1; echo "exit $?"
  grep '^test result\|^test .* FAILED$' "$P/exec67/t1-red.txt"
  grep -A10 'panicked at' "$P/exec67/t1-red.txt" | sed 's/^thread .* panicked at/panicked at/' | cut -c1-200
  ```

  Expected: the build `Finished`, no warning; `exit 0` and `0` (24.4 s at
  the split); then `exit 101`; `test every_library_denies_missing_docs ...
  FAILED` and `test result: FAILED. 19 passed; 1 failed; 0 ignored; 0
  measured; 0 filtered out; finished in ...`; and these eleven lines, as
  the split's at `1f01976e` (`$P/split67/runs/t1-tests/red.txt`):

  ```
  panicked at crates/nova-cli/tests/security.rs:1096:5:
  a library that does not deny missing_docs, an attribute that names it beside the root's, or an empty or hidden doc:
  nova-bundler (crates/nova-bundler/src/lib.rs): the root's missing_docs is none; a library has `#![deny(missing_docs)]`, and no other level
  nova-codegen-cranelift (crates/nova-codegen-cranelift/src/lib.rs): the root's missing_docs is none; a library has `#![deny(missing_docs)]`, and no other level
  nova-codegen-llvm (crates/nova-codegen-llvm/src/lib.rs): the root's missing_docs is none; a library has `#![deny(missing_docs)]`, and no other level
  nova-codegen-wasm (crates/nova-codegen-wasm/src/lib.rs): the root's missing_docs is none; a library has `#![deny(missing_docs)]`, and no other level
  nova-doc (crates/nova-doc/src/lib.rs): the root's missing_docs is none; a library has `#![deny(missing_docs)]`, and no other level
  nova-lsp (crates/nova-lsp/src/lib.rs): the root's missing_docs is none; a library has `#![deny(missing_docs)]`, and no other level
  nova-std (std/lib.rs): the root's missing_docs is none; a library has `#![deny(missing_docs)]`, and no other level
  nova-test (crates/nova-test/src/lib.rs): the root's missing_docs is none; a library has `#![deny(missing_docs)]`, and no other level
  every public item of a library has a doc comment (ADR 0070)
  ```

  the eight roots at 0, each without the attribute; the 14 on `NOT_YET`
  pass, each without it too. **The 19 that pass** are 6.6's 18, among them
  `a_root_lint_is_read_from_its_inner_attributes` with its new cases, and
  `rule_2_reads_the_lint_s_attributes_and_empty_or_hidden_docs`: the
  readers are the test file's own, on fixed snippets, so they pass before
  the code; their reds are the prototype's runs and mutants (decision 22).
  Any other output: stop, record it in the ledger, and ask the main
  session before going on; a test failing outside the task's blocks is
  decision 33's. The replay printed each line as here (2026-12-19, before
  the pause; its logs read back on 2026-12-20, decision 23): the
  `--no-run` 1.83 s after the build, `finished in 1.28s`; 16,570 MiB
  before `security`. Then `cleantmp`.
- [ ] **Step 3: The code.** `patch_block t1-code` (the block below), then
  `git status --short`. Expected: nothing; eight ` M` lines (the roots) and
  ` M crates/nova-cli/tests/security.rs`.

<!-- patch t1-code -->
````diff
diff --git a/crates/nova-bundler/src/lib.rs b/crates/nova-bundler/src/lib.rs
index d1bcb5d2..6d83d3cc 100644
--- a/crates/nova-bundler/src/lib.rs
+++ b/crates/nova-bundler/src/lib.rs
@@ -2,3 +2,5 @@
 
 // No `unsafe` in this crate (docs/security/unsafe.md).
 #![forbid(unsafe_code)]
+// Every public item has a doc comment (ADR 0070).
+#![deny(missing_docs)]
diff --git a/crates/nova-codegen-cranelift/src/lib.rs b/crates/nova-codegen-cranelift/src/lib.rs
index 31e3146b..5dcb584d 100644
--- a/crates/nova-codegen-cranelift/src/lib.rs
+++ b/crates/nova-codegen-cranelift/src/lib.rs
@@ -15,6 +15,8 @@
 
 // One `unsafe` item, allowed where it stands (docs/security/unsafe.md).
 #![deny(unsafe_code)]
+// Every public item has a doc comment (ADR 0070).
+#![deny(missing_docs)]
 
 use anyhow::{anyhow, Context, Result};
 use cranelift::codegen::ir::{types, AbiParam, InstBuilder, MemFlags, Signature, Value};
diff --git a/crates/nova-codegen-llvm/src/lib.rs b/crates/nova-codegen-llvm/src/lib.rs
index 976f1985..c9028c5e 100644
--- a/crates/nova-codegen-llvm/src/lib.rs
+++ b/crates/nova-codegen-llvm/src/lib.rs
@@ -21,6 +21,8 @@
 
 // No `unsafe` in this crate (docs/security/unsafe.md).
 #![forbid(unsafe_code)]
+// Every public item has a doc comment (ADR 0070).
+#![deny(missing_docs)]
 
 use anyhow::{bail, Result};
 use nova_hir::BinOp;
diff --git a/crates/nova-codegen-wasm/src/lib.rs b/crates/nova-codegen-wasm/src/lib.rs
index 50c6e831..9c1a6294 100644
--- a/crates/nova-codegen-wasm/src/lib.rs
+++ b/crates/nova-codegen-wasm/src/lib.rs
@@ -14,6 +14,8 @@
 
 // No `unsafe` in this crate (docs/security/unsafe.md).
 #![forbid(unsafe_code)]
+// Every public item has a doc comment (ADR 0070).
+#![deny(missing_docs)]
 
 mod shim;
 mod structure;
diff --git a/crates/nova-doc/src/lib.rs b/crates/nova-doc/src/lib.rs
index 2a8e7189..17b1c45c 100644
--- a/crates/nova-doc/src/lib.rs
+++ b/crates/nova-doc/src/lib.rs
@@ -4,6 +4,8 @@
 
 // No `unsafe` in this crate (docs/security/unsafe.md).
 #![forbid(unsafe_code)]
+// Every public item has a doc comment (ADR 0070).
+#![deny(missing_docs)]
 
 mod doctest;
 mod highlight;
diff --git a/crates/nova-lsp/src/lib.rs b/crates/nova-lsp/src/lib.rs
index fab8e3d7..14a642d6 100644
--- a/crates/nova-lsp/src/lib.rs
+++ b/crates/nova-lsp/src/lib.rs
@@ -8,6 +8,8 @@
 
 // No `unsafe` in this crate (docs/security/unsafe.md).
 #![forbid(unsafe_code)]
+// Every public item has a doc comment (ADR 0070).
+#![deny(missing_docs)]
 
 mod analysis;
 mod checker;
diff --git a/crates/nova-test/src/lib.rs b/crates/nova-test/src/lib.rs
index d1bcb5d2..6d83d3cc 100644
--- a/crates/nova-test/src/lib.rs
+++ b/crates/nova-test/src/lib.rs
@@ -2,3 +2,5 @@
 
 // No `unsafe` in this crate (docs/security/unsafe.md).
 #![forbid(unsafe_code)]
+// Every public item has a doc comment (ADR 0070).
+#![deny(missing_docs)]
diff --git a/std/lib.rs b/std/lib.rs
index 59310a24..077289f8 100644
--- a/std/lib.rs
+++ b/std/lib.rs
@@ -9,6 +9,8 @@
 
 // No `unsafe` in this crate (docs/security/unsafe.md).
 #![forbid(unsafe_code)]
+// Every public item has a doc comment (ADR 0070).
+#![deny(missing_docs)]
 
 /// `std/bytes/lib.nova`.
 pub const BYTES: &str = include_str!("bytes/lib.nova");
````

- [ ] **Step 4: The green.** The build (Conventions), `S` in three runs
  (prefix `s1`) and `SH > "$P/exec67/sh-1.txt" 2>&1` with its build, as the
  Conventions write them, with this step's labels; then the checks
  (Conventions) with this step's labels and `nova fmt --check`, and this:

  ```sh
  awk '/Running tests\/security.rs/ {f = 1} f && /^test result/ {print; exit}' "$P/exec67/s1-c.txt"
  ```

  Expected: each build `Finished`, no warning (the eight crates and their
  dependents compile again); `S` `3012 1 9 119`, its runs `1376 1 8` (24),
  `2 0 0` (22) and `1634 0 1` (73), the IPv6 test the one failure, as the
  split's at `ac17a444`; `0` and `1`; `SH` `73 passed; 0 failed; 3
  ignored` (171.12 s at the split); then the checks: `exit 0` and `0`;
  `exit 0`; both Clippy commands `exit 0` and `0` (8.54 and 1.61 s at the
  split's `1f01976e`, `t1-tests`', its first Clippy runs since the base, as
  this step's are; 0.13 and 0.11 s at `ac17a444` after them); `diffrule:
  8 .rs files differ outside crates/nova-cli/tests/security.rs; comment
  lines +8 -0; attributes added 8` and `diffrule: ok 8 files`; the lock
  `b21f30d1...`; `0`; `nova fmt` `exit 0`; and `test result: ok. 20 passed;
  0 failed; 0 ignored; 0
  measured; 0 filtered out; finished in ...` (about 1.2 s). Any other
  output: stop, record it in the ledger, and ask the main session before
  going on; a test failing outside the task's blocks is decision 33's.
  The replay printed each line as here, the step run again from its start
  on 2026-12-20 after the pause (decision 23): the builds 11.16 and 14.59
  s; `S`'s runs in 134, 5 and 271 s; `SH` 163.54 s; both Clippy commands
  9.59 and 1.63 s; `security` 1.22 s; 16,569 MiB before the third run and
  14,311 right after it. Then `cleantmp`.
- [ ] **Step 5: Commit.** The message:

```sh
cat > "$P/exec67/msg-67-t1.txt" <<'EOF'
test: every library denies missing_docs

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  Then `git add -A`; `git status --short` lists 9 `M` (the files above);
  `git commit -F "$P/exec67/msg-67-t1.txt"`; then `git diff --stat ac17a444
  HEAD -- . ':(exclude)docs/superpowers'`, which prints nothing: the
  split's tree, but for `docs/superpowers`, where this plan and the spec's
  amendment are the branch's own. The replay's commit, `e166c012`
  (2026-12-20T00:38:32Z), printed so.

### Task 2: nova-ast's public items

**Files:** one block, `t2-docs`: the AST's 219 gaps: 142 fields, 76 variants and an associated function, each crate's root with its attribute and comment; `crates/nova-ast/src/expr.rs` +127 -20; `crates/nova-ast/src/item.rs` +69; `crates/nova-ast/src/lib.rs` +23; `crates/nova-ast/src/pattern.rs` +17 -1; `crates/nova-ast/src/ty.rs` +10 (`crates/nova-cli/tests/security.rs` +1 -2, `nova-ast` off `NOT_YET`, 13 left on it). No code but the attributes and decision 14's layout.

- [ ] **Step 1: The red** (decision 22). Each crate's root given its attribute alone, its
  `cargo check` failing, the root restored, one command:

  ```sh
  bash "$P/exec67/docsred.sh" t2 nova-ast
  ```

  Expected, as the split's at the block's parent (`$P/split67/runs/t2-docs/`):

  ```
  docsred: nova-ast: +2 -0 in crates/nova-ast/src/lib.rs
  <the disk check's line>
  docsred: nova-ast: exit 101; missing documentation, total: 219
  error: could not compile `nova-ast` (lib) due to 219 previous errors
  docsred: status after restore: []
  ```

  each count spec §2.2's for the crate, each disk reading at least 6,451
  MiB. Any other output: stop, record it in the ledger, and ask the main
  session before going on.
- [ ] **Step 2: The block.** `patch_block t2-docs` (the block below), then
  `git status --short`. Expected: nothing from `patch_block`; 6 ` M` lines,
  the files above.

<!-- patch t2-docs -->
````diff
diff --git a/crates/nova-ast/src/expr.rs b/crates/nova-ast/src/expr.rs
index ef16695e..6ee0ae77 100644
--- a/crates/nova-ast/src/expr.rs
+++ b/crates/nova-ast/src/expr.rs
@@ -7,9 +7,13 @@ use crate::{item::Param, pattern::Pattern, ty::Type, Block, Path};
 /// An expression.
 #[derive(Debug, Clone)]
 pub enum Expr {
+    /// A literal.
     Lit(Literal),
+    /// A name or a path, as `x` or `Shape::Circle`.
     Path(Path),
+    /// A tuple `(a, b)`: its elements, in order.
     Tuple(Vec<Spanned<Expr>>),
+    /// An array literal `[a, b, c]`: its elements, in order.
     Array(Vec<Spanned<Expr>>),
     /// `[init; n]` — an `n`-slot array whose every slot is `init`, with both
     /// `init` and `n` evaluated once at runtime.
@@ -21,81 +25,127 @@ pub enum Expr {
     /// reference semantics throughout and no `Copy`, so there is no per-slot
     /// clone to perform.
     ArrayRepeat {
+        /// The value every slot holds.
         init: Box<Spanned<Expr>>,
+        /// The number of slots.
         len: Box<Spanned<Expr>>,
     },
+    /// A block `{ … }`.
     Block(Block),
 
+    /// An `if` expression.
     If {
+        /// The condition.
         cond: Box<Spanned<Expr>>,
+        /// The block run when the condition is true.
         then: Box<Spanned<Block>>,
+        /// The `else` branch, if any: an `Expr::Block`, or an `Expr::If` for `else if`.
         else_: Option<Box<Spanned<Expr>>>,
     },
 
+    /// A `match` expression.
     Match {
+        /// The value matched on.
         scrutinee: Box<Spanned<Expr>>,
+        /// The arms, in order.
         arms: Vec<MatchArm>,
     },
 
+    /// A `while` loop.
     While {
+        /// The condition, checked before each iteration.
         cond: Box<Spanned<Expr>>,
+        /// The loop's body.
         body: Box<Spanned<Block>>,
     },
 
+    /// A `for` loop: `for pattern in iter { body }`.
     For {
+        /// The pattern each element binds.
         pattern: Spanned<Pattern>,
+        /// The value iterated over.
         iter: Box<Spanned<Expr>>,
+        /// The loop's body.
         body: Box<Spanned<Block>>,
     },
 
     /// A range expression `lo..hi` (exclusive) or `lo..=hi` (inclusive).
     /// Phase 1 supports these only as the iterable of a `for` loop.
     Range {
+        /// The start.
         lo: Box<Spanned<Expr>>,
+        /// The end.
         hi: Box<Spanned<Expr>>,
+        /// Whether it is `..=`, which includes `hi`.
         inclusive: bool,
     },
 
+    /// `return`, with its value if one follows.
     Return(Option<Box<Spanned<Expr>>>),
+    /// `break`, with its value if one follows.
     Break(Option<Box<Spanned<Expr>>>),
+    /// `continue`.
     Continue,
 
+    /// A closure `|params| body`, or `|params| -> T body`.
     Closure {
+        /// The parameters, in order; one written without a type has `Type::Infer`.
         params: Vec<Param>,
+        /// The return type after `->`, if written.
         ret: Option<Spanned<Type>>,
+        /// The body.
         body: Box<Spanned<Expr>>,
     },
 
+    /// A record literal: `Point { x: 1, y: 2 }`.
     Record {
+        /// The record's path.
         path: Path,
+        /// The fields it gives, in order.
         fields: Vec<FieldInit>,
         /// `..base` spread
         base: Option<Box<Spanned<Expr>>>,
     },
 
+    /// A binary operation: `lhs op rhs`.
     Binary {
+        /// The operator.
         op: BinOp,
+        /// The left operand.
         lhs: Box<Spanned<Expr>>,
+        /// The right operand.
         rhs: Box<Spanned<Expr>>,
     },
 
+    /// A prefix operation: `op expr`.
     Unary {
+        /// The operator.
         op: UnOp,
+        /// The operand.
         expr: Box<Spanned<Expr>>,
     },
 
+    /// A call `callee(args)`; a method call `a.f(x)` is one whose callee is an `Expr::Field`.
     Call {
+        /// The expression called.
         callee: Box<Spanned<Expr>>,
+        /// The arguments, in order.
         args: Vec<Spanned<Expr>>,
     },
 
+    /// An index `target[index]`.
     Index {
+        /// The value indexed.
         target: Box<Spanned<Expr>>,
+        /// The index.
         index: Box<Spanned<Expr>>,
     },
 
+    /// A field access `target.field`, or a tuple index `target.0`.
     Field {
+        /// The value whose field is read.
         target: Box<Spanned<Expr>>,
+        /// The field's name or the index's digits; empty after an unfinished `target.`.
         field: Spanned<String>,
     },
 
@@ -107,14 +157,19 @@ pub enum Expr {
 
     /// `expr as Type`.
     Cast {
+        /// The value cast.
         expr: Box<Spanned<Expr>>,
+        /// The type it is cast to.
         ty: Spanned<Type>,
     },
 
     /// `lhs = rhs`, `lhs += rhs`, etc.
     Assign {
+        /// Which assignment: `=`, or a compound one such as `+=`.
         op: AssignOp,
+        /// The place assigned to.
         lhs: Box<Spanned<Expr>>,
+        /// The value assigned.
         rhs: Box<Spanned<Expr>>,
     },
 
@@ -133,8 +188,11 @@ pub enum ViewNode {
     /// `name(args) { children }`: an element, built by the function `name`.
     /// `children` is `None` when no trailing block follows.
     Element {
+        /// The name of the function that builds the element.
         name: Spanned<String>,
+        /// The arguments in its parentheses, in order.
         args: Vec<ViewArg>,
+        /// The children in its trailing block, or `None` without one.
         children: Option<Vec<Spanned<ViewNode>>>,
     },
     /// Any other child: `text(e)`, or an expression whose value is a `View`.
@@ -146,7 +204,9 @@ pub enum ViewNode {
 pub enum ViewArg {
     /// `name: value`, an attribute, a property or an event's handler.
     Named {
+        /// The name before the `:`.
         name: Spanned<String>,
+        /// The value after the `:`.
         value: Spanned<Expr>,
     },
     /// An `Attr` expression, used as it is.
@@ -156,31 +216,43 @@ pub enum ViewArg {
 /// A segment of a string-interpolation expression.
 #[derive(Debug, Clone)]
 pub enum StringPart {
+    /// Literal text, its escapes read.
     Lit(String),
+    /// The expression of a `${…}` hole.
     Expr(Spanned<Expr>),
 }
 
 /// A scalar literal value.
 #[derive(Debug, Clone)]
 pub enum Literal {
+    /// An integer literal: its value.
     Int(i64),
+    /// A float literal: its value.
     Float(f64),
+    /// A string literal's text: a raw string's, or a plain string's in a pattern
+    /// (elsewhere a plain string is an `Expr::StringInterp`).
     Str(String),
+    /// A char literal: its character, with any escape read.
     Char(char),
+    /// `true` or `false`.
     Bool(bool),
 }
 
 /// A single arm in a `match` expression.
 #[derive(Debug, Clone)]
 pub struct MatchArm {
+    /// The pattern the value is matched against.
     pub pattern: Spanned<Pattern>,
+    /// The `if` guard after the pattern, if any.
     pub guard: Option<Spanned<Expr>>,
+    /// The expression after `=>`.
     pub body: Spanned<Expr>,
 }
 
 /// Field initialiser in a record literal: `point { x: 1.0, y: 2.0 }`.
 #[derive(Debug, Clone)]
 pub struct FieldInit {
+    /// The field's name.
     pub name: Spanned<String>,
     /// `None` for shorthand `{ x }` (equivalent to `{ x: x }`).
     pub value: Option<Spanned<Expr>>,
@@ -189,49 +261,84 @@ pub struct FieldInit {
 /// Binary operators in order of precedence (low → high, mirroring the spec table).
 #[derive(Debug, Clone, Copy, PartialEq, Eq)]
 pub enum BinOp {
-    Or,     // ||
-    And,    // &&
-    Eq,     // ==
-    Ne,     // !=
-    Lt,     // <
-    Le,     // <=
-    Gt,     // >
-    Ge,     // >=
-    BitOr,  // |
+    /// `||`, logical or.
+    Or, // ||
+    /// `&&`, logical and.
+    And, // &&
+    /// `==`, equal.
+    Eq, // ==
+    /// `!=`, not equal.
+    Ne, // !=
+    /// `<`, less than.
+    Lt, // <
+    /// `<=`, less than or equal.
+    Le, // <=
+    /// `>`, greater than.
+    Gt, // >
+    /// `>=`, greater than or equal.
+    Ge, // >=
+    /// `|`, bitwise or.
+    BitOr, // |
+    /// `^`, bitwise exclusive or.
     BitXor, // ^
+    /// `&`, bitwise and.
     BitAnd, // &
-    Shl,    // <<
-    Shr,    // >>
-    Add,    // +
-    Sub,    // -
-    Mul,    // *
-    Div,    // /
-    Rem,    // %
+    /// `<<`, shift left.
+    Shl, // <<
+    /// `>>`, shift right.
+    Shr, // >>
+    /// `+`, addition.
+    Add, // +
+    /// `-`, subtraction.
+    Sub, // -
+    /// `*`, multiplication.
+    Mul, // *
+    /// `/`, division.
+    Div, // /
+    /// `%`, remainder.
+    Rem, // %
 }
 
 /// Unary (prefix) operators.
 #[derive(Debug, Clone, Copy, PartialEq, Eq)]
 pub enum UnOp {
-    Neg,    // -
-    Not,    // !
+    /// `-`, negation.
+    Neg, // -
+    /// `!`, logical not.
+    Not, // !
+    /// `~`, bitwise not.
     BitNot, // ~
-    Ref,    // &
+    /// `&`, a shared reference.
+    Ref, // &
+    /// `&mut`, a mutable reference.
     RefMut, // &mut
-    Deref,  // *
+    /// `*`, a dereference.
+    Deref, // *
 }
 
 /// Assignment operators.
 #[derive(Debug, Clone, Copy, PartialEq, Eq)]
 pub enum AssignOp {
+    /// `=`.
     Assign,
+    /// `+=`.
     AddAssign,
+    /// `-=`.
     SubAssign,
+    /// `*=`.
     MulAssign,
+    /// `/=`.
     DivAssign,
+    /// `%=`.
     RemAssign,
+    /// `|=`.
     BitOrAssign,
+    /// `&=`.
     BitAndAssign,
+    /// `^=`.
     BitXorAssign,
+    /// `<<=`.
     ShlAssign,
+    /// `>>=`.
     ShrAssign,
 }
diff --git a/crates/nova-ast/src/item.rs b/crates/nova-ast/src/item.rs
index 9ef111be..798e2c42 100644
--- a/crates/nova-ast/src/item.rs
+++ b/crates/nova-ast/src/item.rs
@@ -14,8 +14,11 @@ pub use crate::expr::AssignOp;
 /// later is additive; narrowing it would not be.
 #[derive(Debug, Clone)]
 pub struct Attribute {
+    /// The name after the `@`.
     pub name: Spanned<String>,
+    /// The arguments in its parentheses, in order; empty without them.
     pub args: Vec<AttrArg>,
+    /// The span of the leading `@` alone, not of the whole attribute.
     pub span: Span,
 }
 
@@ -67,22 +70,29 @@ pub fn impl_type_name(ty: &Type) -> String {
 /// Visibility of a declaration.
 #[derive(Debug, Clone, Copy, PartialEq, Eq)]
 pub enum Visibility {
+    /// Written `pub`.
     Pub,
+    /// Written without `pub`.
     Private,
 }
 
 /// A function parameter.
 #[derive(Debug, Clone)]
 pub struct Param {
+    /// Whether it is written `mut`.
     pub is_mut: bool,
+    /// The parameter's name.
     pub name: Spanned<String>,
+    /// Its type; `Type::Infer` for a `self` or a closure's parameter written without one.
     pub ty: Spanned<Type>,
 }
 
 /// A `where` clause bound, e.g. `T: Display + Clone`.
 #[derive(Debug, Clone)]
 pub struct WhereBound {
+    /// The type bounded.
     pub ty: Spanned<Type>,
+    /// The trait bounds after `:`, in order.
     pub bounds: Vec<Spanned<Path>>,
 }
 
@@ -93,17 +103,26 @@ pub struct Function {
     /// the `///` (spec
     /// `docs/superpowers/specs/2026-10-07-phase-3-1-formatter-design.md` §4).
     pub docs: Vec<Spanned<String>>,
+    /// The attributes before it, in order.
     pub attrs: Vec<Attribute>,
+    /// Whether it is written `pub`.
     pub vis: Visibility,
+    /// Whether it is written `async`.
     pub is_async: bool,
     /// Written `component Name(params) { … }` (RFC 0001): its return type is
     /// `std/ui`'s `View`, and `return_ty` is `None`.
     pub is_component: bool,
+    /// The function's name.
     pub name: Spanned<String>,
+    /// The type parameters in its `<…>`, in order.
     pub generics: Vec<crate::ty::TypeParam>,
+    /// The parameters, in order.
     pub params: Vec<Param>,
+    /// The return type after `->`; `None` when none is written.
     pub return_ty: Option<Spanned<Type>>,
+    /// The bounds of its `where` clause, in order.
     pub where_clause: Vec<WhereBound>,
+    /// The body.
     pub body: Spanned<Block>,
 }
 
@@ -114,10 +133,15 @@ pub struct Record {
     /// the `///` (spec
     /// `docs/superpowers/specs/2026-10-07-phase-3-1-formatter-design.md` §4).
     pub docs: Vec<Spanned<String>>,
+    /// The attributes before it, in order.
     pub attrs: Vec<Attribute>,
+    /// Whether it is written `pub`.
     pub vis: Visibility,
+    /// The record's name.
     pub name: Spanned<String>,
+    /// The type parameters in its `<…>`, in order.
     pub generics: Vec<crate::ty::TypeParam>,
+    /// The fields, in order.
     pub fields: Vec<RecordField>,
 }
 
@@ -128,8 +152,11 @@ pub struct RecordField {
     /// the `///` (spec
     /// `docs/superpowers/specs/2026-10-07-phase-3-1-formatter-design.md` §4).
     pub docs: Vec<Spanned<String>>,
+    /// Whether it is written `pub`.
     pub vis: Visibility,
+    /// The field's name.
     pub name: Spanned<String>,
+    /// The field's type.
     pub ty: Spanned<Type>,
 }
 
@@ -145,10 +172,15 @@ pub struct TypeDecl {
     /// the `///` (spec
     /// `docs/superpowers/specs/2026-10-07-phase-3-1-formatter-design.md` §4).
     pub docs: Vec<Spanned<String>>,
+    /// The attributes before it, in order.
     pub attrs: Vec<Attribute>,
+    /// Whether it is written `pub`.
     pub vis: Visibility,
+    /// The declared type's name.
     pub name: Spanned<String>,
+    /// The type parameters in its `<…>`, in order.
     pub generics: Vec<crate::ty::TypeParam>,
+    /// What it declares: the aliased type, or the variants.
     pub def: TypeDef,
 }
 
@@ -168,6 +200,7 @@ pub struct Variant {
     /// the `///` (spec
     /// `docs/superpowers/specs/2026-10-07-phase-3-1-formatter-design.md` §4).
     pub docs: Vec<Spanned<String>>,
+    /// The variant's name.
     pub name: Spanned<String>,
     /// Fields of a tuple-style variant, e.g. `Ok(T)` has one field.
     pub fields: Vec<Spanned<Type>>,
@@ -180,16 +213,22 @@ pub struct TraitDecl {
     /// the `///` (spec
     /// `docs/superpowers/specs/2026-10-07-phase-3-1-formatter-design.md` §4).
     pub docs: Vec<Spanned<String>>,
+    /// The attributes before it, in order.
     pub attrs: Vec<Attribute>,
+    /// Whether it is written `pub`.
     pub vis: Visibility,
+    /// The trait's name.
     pub name: Spanned<String>,
+    /// The type parameters in its `<…>`, in order.
     pub generics: Vec<crate::ty::TypeParam>,
+    /// The supertraits of the `trait B: A` shorthand, in order.
     pub supertraits: Vec<Spanned<Path>>,
     /// A `where` clause on the trait itself (e.g. `trait B where Self: A`), as
     /// opposed to the `trait B: A` shorthand (stored in `supertraits`). Parsed
     /// but not otherwise supported yet — `nova-typeck` reports `E0900` for a
     /// non-empty clause here rather than acting on it.
     pub where_clause: Vec<WhereBound>,
+    /// The methods and associated types in its body, in order.
     pub items: Vec<TraitItem>,
 }
 
@@ -209,7 +248,9 @@ pub enum TraitItem {
     AssocType {
         /// The `///` lines before it, as on the items above.
         docs: Vec<Spanned<String>>,
+        /// The associated type's name.
         name: Spanned<String>,
+        /// The bounds after `:`, in order.
         bounds: Vec<Spanned<Path>>,
     },
 }
@@ -224,11 +265,17 @@ pub struct FunctionSig {
     /// A required trait method's attributes (6.3); an `extern` block's
     /// functions, which share this node, keep it empty.
     pub attrs: Vec<Attribute>,
+    /// Whether it is written `async`.
     pub is_async: bool,
+    /// The function's name.
     pub name: Spanned<String>,
+    /// The type parameters in its `<…>`, in order.
     pub generics: Vec<crate::ty::TypeParam>,
+    /// The parameters, in order.
     pub params: Vec<Param>,
+    /// The return type after `->`; `None` when none is written.
     pub return_ty: Option<Spanned<Type>>,
+    /// The bounds of its `where` clause, in order.
     pub where_clause: Vec<WhereBound>,
 }
 
@@ -239,13 +286,19 @@ pub struct ImplBlock {
     /// the `///` (spec
     /// `docs/superpowers/specs/2026-10-07-phase-3-1-formatter-design.md` §4).
     pub docs: Vec<Spanned<String>>,
+    /// The attributes before it, in order.
     pub attrs: Vec<Attribute>,
+    /// The type parameters in its `impl<…>`, in order.
     pub generics: Vec<crate::ty::TypeParam>,
     /// If `Some`, this is a trait impl: `impl Trait for Type`.
     pub trait_: Option<Spanned<Path>>,
+    /// The type the block is for: `T` in `impl T` or `impl Trait for T`.
     pub ty: Spanned<Type>,
+    /// The bounds of its `where` clause, in order.
     pub where_clause: Vec<WhereBound>,
+    /// The methods, in order.
     pub functions: Vec<Function>,
+    /// The associated constants, in order.
     pub consts: Vec<ConstDecl>,
     /// Associated types this impl binds (`type Item = Int`).
     ///
@@ -268,7 +321,9 @@ pub struct AssocTypeBinding {
     /// the `///` (spec
     /// `docs/superpowers/specs/2026-10-07-phase-3-1-formatter-design.md` §4).
     pub docs: Vec<Spanned<String>>,
+    /// The associated type's name: `Item` in `type Item = Int`.
     pub name: Spanned<String>,
+    /// The type bound to it: `Int` there.
     pub ty: Spanned<Type>,
 }
 
@@ -279,10 +334,15 @@ pub struct ConstDecl {
     /// the `///` (spec
     /// `docs/superpowers/specs/2026-10-07-phase-3-1-formatter-design.md` §4).
     pub docs: Vec<Spanned<String>>,
+    /// The attributes before it, in order.
     pub attrs: Vec<Attribute>,
+    /// Whether it is written `pub`.
     pub vis: Visibility,
+    /// The constant's name.
     pub name: Spanned<String>,
+    /// The declared type after `:`.
     pub ty: Spanned<Type>,
+    /// The value after `=`.
     pub value: Spanned<Expr>,
 }
 
@@ -293,8 +353,11 @@ pub struct Import {
     /// the `///` (spec
     /// `docs/superpowers/specs/2026-10-07-phase-3-1-formatter-design.md` §4).
     pub docs: Vec<Spanned<String>>,
+    /// The attributes before it, in order.
     pub attrs: Vec<Attribute>,
+    /// The path imported, before any `as` or `{…}`.
     pub path: Spanned<Path>,
+    /// How the import binds its names.
     pub kind: ImportKind,
 }
 
@@ -316,7 +379,9 @@ pub struct Module {
     /// the `///` (spec
     /// `docs/superpowers/specs/2026-10-07-phase-3-1-formatter-design.md` §4).
     pub docs: Vec<Spanned<String>>,
+    /// The attributes before it, in order.
     pub attrs: Vec<Attribute>,
+    /// The module's path.
     pub path: Spanned<Path>,
 }
 
@@ -327,13 +392,17 @@ pub struct ExternBlock {
     /// the `///` (spec
     /// `docs/superpowers/specs/2026-10-07-phase-3-1-formatter-design.md` §4).
     pub docs: Vec<Spanned<String>>,
+    /// The attributes before it, in order.
     pub attrs: Vec<Attribute>,
+    /// The ABI string after `extern`, without its quotes; `None` without one.
     pub abi: Option<String>,
+    /// The functions it declares, in order.
     pub items: Vec<ExternItem>,
 }
 
 /// An item inside an `extern` block.
 #[derive(Debug, Clone)]
 pub enum ExternItem {
+    /// A function's signature; it has no body.
     Fn(FunctionSig),
 }
diff --git a/crates/nova-ast/src/lib.rs b/crates/nova-ast/src/lib.rs
index 93f13b77..d3aaa66a 100644
--- a/crates/nova-ast/src/lib.rs
+++ b/crates/nova-ast/src/lib.rs
@@ -13,6 +13,8 @@
 
 // No `unsafe` in this crate (docs/security/unsafe.md).
 #![forbid(unsafe_code)]
+// Every public item has a doc comment (ADR 0070).
+#![deny(missing_docs)]
 
 pub mod dump;
 pub mod expr;
@@ -34,6 +36,7 @@ use nova_diagnostics::{Span, Spanned};
 /// The top-level compilation unit — one `.nova` source file.
 #[derive(Clone, Default)]
 pub struct File {
+    /// The top-level items, in source order.
     pub items: Vec<Spanned<Item>>,
     /// Each place where the newline rule ended a statement that the parser
     /// before it would have continued (5.0 spec
@@ -63,6 +66,7 @@ impl std::fmt::Debug for File {
 pub struct NewlineSplit {
     /// The first token of the line the rule made a new statement.
     pub at: Span,
+    /// What the parser before the rule would have read there.
     pub kind: SplitKind,
 }
 
@@ -82,33 +86,50 @@ pub enum SplitKind {
 /// Every kind of top-level item that can appear in a Nova file.
 #[derive(Debug, Clone)]
 pub enum Item {
+    /// A function, written `fn` or `component`.
     Function(Function),
+    /// A `record` declaration.
     Record(Record),
+    /// A `type` declaration: an alias or a sum type.
     Type(TypeDecl),
+    /// A `trait` declaration.
     Trait(TraitDecl),
+    /// An `impl` block.
     Impl(ImplBlock),
+    /// A `const` declaration.
     Const(ConstDecl),
+    /// An `import` declaration.
     Import(Import),
+    /// A `module` declaration.
     Module(ModuleDecl),
+    /// An `extern` block.
     Extern(ExternBlock),
 }
 
 /// A statement — may appear inside a block.
 #[derive(Debug, Clone)]
 pub enum Stmt {
+    /// A `let` binding.
     Let {
+        /// Whether it is written `let mut`.
         is_mut: bool,
+        /// The pattern it binds.
         pattern: Spanned<Pattern>,
+        /// The declared type after `:`, if any.
         ty: Option<Spanned<Type>>,
+        /// The initializer after `=`, if any.
         init: Option<Spanned<Expr>>,
     },
+    /// An expression used as a statement.
     Expr(Spanned<Expr>),
+    /// An item declared inside the block.
     Item(Box<Item>),
 }
 
 /// A `{ ... }` block — a sequence of statements with an optional trailing expression.
 #[derive(Debug, Clone)]
 pub struct Block {
+    /// The statements, in order.
     pub stmts: Vec<Spanned<Stmt>>,
     /// The final expression whose value is the block's value, if present.
     pub trailing: Option<Box<Spanned<Expr>>>,
@@ -117,10 +138,12 @@ pub struct Block {
 /// A `path::to::item` reference.
 #[derive(Debug, Clone)]
 pub struct Path {
+    /// The segments, in order: `a::b` holds `a` and `b`.
     pub segments: Vec<Spanned<String>>,
 }
 
 impl Path {
+    /// A path of the one segment `name`.
     pub fn single(name: Spanned<String>) -> Self {
         Self {
             segments: vec![name],
diff --git a/crates/nova-ast/src/pattern.rs b/crates/nova-ast/src/pattern.rs
index 8b9e2c07..f35fa45f 100644
--- a/crates/nova-ast/src/pattern.rs
+++ b/crates/nova-ast/src/pattern.rs
@@ -14,24 +14,36 @@ pub enum Pattern {
     Lit(Literal),
 
     /// A bare identifier binding: `x`, `mut y`.
-    Ident { is_mut: bool, name: Spanned<String> },
+    Ident {
+        /// Whether it is written `mut`.
+        is_mut: bool,
+        /// The name bound.
+        name: Spanned<String>,
+    },
 
     /// A binding with a sub-pattern: `x @ 0..=9`.
     Binding {
+        /// The name bound to the whole value.
         name: Spanned<String>,
+        /// The pattern after `@`, which the value must match too.
         inner: Box<Spanned<Pattern>>,
     },
 
     /// A tuple-struct / enum variant pattern: `Some(x)`, `Ok(v)`.
     TupleStruct {
+        /// The variant's or record's path.
         path: Path,
+        /// The sub-patterns in its parentheses, in order.
         fields: Vec<Spanned<Pattern>>,
     },
 
     /// A record / struct pattern: `Point { x, y }`.
     Record {
+        /// The record's path.
         path: Path,
+        /// The fields it names, in order.
         fields: Vec<FieldPat>,
+        /// Whether it ends in `..`, which leaves the other fields unmatched.
         rest: bool,
     },
 
@@ -46,8 +58,11 @@ pub enum Pattern {
 
     /// A range pattern: `0..=9`, `'a'..='z'`.
     Range {
+        /// The low end.
         lo: Box<Spanned<Pattern>>,
+        /// The high end.
         hi: Box<Spanned<Pattern>>,
+        /// Whether it is `..=`, which includes `hi`.
         inclusive: bool,
     },
 
@@ -58,6 +73,7 @@ pub enum Pattern {
 /// A single field in a record pattern.
 #[derive(Debug, Clone)]
 pub struct FieldPat {
+    /// The field's name.
     pub name: Spanned<String>,
     /// `None` means shorthand `{ x }` which binds to a variable named `x`.
     pub pattern: Option<Spanned<Pattern>>,
diff --git a/crates/nova-ast/src/ty.rs b/crates/nova-ast/src/ty.rs
index 062a5ea3..d8f171cd 100644
--- a/crates/nova-ast/src/ty.rs
+++ b/crates/nova-ast/src/ty.rs
@@ -9,17 +9,23 @@ use crate::Path;
 pub enum Type {
     /// A named type, possibly with generic arguments: `Vec<Int>`, `String`.
     Path {
+        /// The type's name or path.
         path: Path,
+        /// The generic arguments in `<…>`, in order; empty without them.
         args: Vec<Spanned<Type>>,
     },
     /// A shared reference `&T` or mutable reference `&mut T`.
     Ref {
+        /// Whether it is `&mut`.
         is_mut: bool,
+        /// The referenced type.
         inner: Box<Spanned<Type>>,
     },
     /// A raw pointer `*T` or `*mut T` (unsafe only).
     Ptr {
+        /// Whether it is `*mut`.
         is_mut: bool,
+        /// The pointed-to type.
         inner: Box<Spanned<Type>>,
     },
     /// An array / slice type `[T]`.
@@ -28,7 +34,9 @@ pub enum Type {
     Tuple(Vec<Spanned<Type>>),
     /// A function type `fn(A, B) -> C`.
     Fn {
+        /// The parameters' types, in order.
         params: Vec<Spanned<Type>>,
+        /// The return type; the unit type `()` when no `->` is written.
         ret: Box<Spanned<Type>>,
     },
     /// The optional sugar `T?` (equivalent to `Option<T>`).
@@ -40,6 +48,8 @@ pub enum Type {
 /// A generic type parameter, e.g. `T: Display + Clone`.
 #[derive(Debug, Clone)]
 pub struct TypeParam {
+    /// The parameter's name.
     pub name: Spanned<String>,
+    /// The trait bounds after `:`, in order.
     pub bounds: Vec<Spanned<Path>>,
 }
diff --git a/crates/nova-cli/tests/security.rs b/crates/nova-cli/tests/security.rs
index d60b7a39..b699021b 100644
--- a/crates/nova-cli/tests/security.rs
+++ b/crates/nova-cli/tests/security.rs
@@ -925,8 +925,7 @@ fn every_unsafe_is_in_the_inventory() {
 /// its docs, and leaves this list in the same commit (spec
 /// `docs/superpowers/specs/2026-12-19-phase-6-7a-missing-docs-design.md`
 /// §3.5, §7).
-const NOT_YET: [&str; 14] = [
-    "nova-ast",
+const NOT_YET: [&str; 13] = [
     "nova-diagnostics",
     "nova-driver",
     "nova-fmt",
````

- [ ] **Step 3: The green.** The checks (Conventions), with this step's
  labels and prefix `2`, then, each a command of its own:

  ```sh
  cleantmp; dfchk "Task 2 Step 3, before security"
  S --test security > "$P/exec67/t2-security.txt" 2>&1; echo "exit $?"; grep '^test result' "$P/exec67/t2-security.txt"
  ```

  Expected: `exit 0` and `0` from the check (`nova-ast`'s `deny` now holding,
  no gap left); `cargo fmt` `exit 0`; both Clippy
  commands `exit 0` and `0`; `diffrule: 13 .rs files differ outside
  crates/nova-cli/tests/security.rs; comment lines +229 -0; attributes
  added 9` and `diffrule: ok 13 files`; the lock `b21f30d1...`; `0`; then
  `exit 0` and `test result: ok. 20 passed; 0 failed; 0 ignored; 0
  measured; 0 filtered out; finished in ...`, as the split's at `cbc4988b`
  (`$P/split67/runs/t2-docs/`). Its docs: 244 lines added (ADR 0070 §4), 220 of them `///`, the rest the layout below; `Pattern::Ident`'s fields laid one per line and `BinOp`'s and `UnOp`'s trailing comments re-aligned (decision 14). The replay printed each line as here, Steps 1 to 3 (2026-12-20): both Clippy commands 5.57 and 1.42 s, `security` 1.19 s, 16,569 MiB at each reading; its commit `5e6b7176`, Step 4's `git diff --stat` empty. Any other output: stop, record
  it in the ledger, and ask the main session before going on; a test
  failing outside the task's blocks is decision 33's. Then `cleantmp`.
- [ ] **Step 4: Commit.** The message:

```sh
cat > "$P/exec67/msg-67-t2.txt" <<'EOF'
docs: nova-ast's public items

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  Then `git add -A`; `git status --short` lists 6 `M`; `git commit -F
  "$P/exec67/msg-67-t2.txt"`; `git diff --stat cbc4988b HEAD -- .
  ':(exclude)docs/superpowers'` prints nothing.

### Task 3: nova-hir's public items

**Files:** one block, `t3-docs`: the HIR's 147: 106 fields and 41 variants, each crate's root with its attribute and comment; `crates/nova-hir/src/lib.rs` +151 (`crates/nova-cli/tests/security.rs` +1 -2, `nova-hir` off `NOT_YET`, 12 left on it). No code but the attributes and decision 14's layout.

- [ ] **Step 1: The red** (decision 22). Each crate's root given its attribute alone, its
  `cargo check` failing, the root restored, one command:

  ```sh
  bash "$P/exec67/docsred.sh" t3 nova-hir
  ```

  Expected, as the split's at the block's parent (`$P/split67/runs/t3-docs/`):

  ```
  docsred: nova-hir: +2 -0 in crates/nova-hir/src/lib.rs
  <the disk check's line>
  docsred: nova-hir: exit 101; missing documentation, total: 147
  error: could not compile `nova-hir` (lib) due to 147 previous errors
  docsred: status after restore: []
  ```

  each count spec §2.2's for the crate, each disk reading at least 6,451
  MiB. Any other output: stop, record it in the ledger, and ask the main
  session before going on.
- [ ] **Step 2: The block.** `patch_block t3-docs` (the block below), then
  `git status --short`. Expected: nothing from `patch_block`; 2 ` M` lines,
  the files above.

<!-- patch t3-docs -->
````diff
diff --git a/crates/nova-cli/tests/security.rs b/crates/nova-cli/tests/security.rs
index b699021b..5fb2bc26 100644
--- a/crates/nova-cli/tests/security.rs
+++ b/crates/nova-cli/tests/security.rs
@@ -925,11 +925,10 @@ fn every_unsafe_is_in_the_inventory() {
 /// its docs, and leaves this list in the same commit (spec
 /// `docs/superpowers/specs/2026-12-19-phase-6-7a-missing-docs-design.md`
 /// §3.5, §7).
-const NOT_YET: [&str; 13] = [
+const NOT_YET: [&str; 12] = [
     "nova-diagnostics",
     "nova-driver",
     "nova-fmt",
-    "nova-hir",
     "nova-index",
     "nova-lexer",
     "nova-mir",
diff --git a/crates/nova-hir/src/lib.rs b/crates/nova-hir/src/lib.rs
index 29337da8..c8c51004 100644
--- a/crates/nova-hir/src/lib.rs
+++ b/crates/nova-hir/src/lib.rs
@@ -15,6 +15,8 @@
 
 // No `unsafe` in this crate (docs/security/unsafe.md).
 #![forbid(unsafe_code)]
+// Every public item has a doc comment (ADR 0070).
+#![deny(missing_docs)]
 
 use nova_diagnostics::Span;
 use nova_resolver::{Builtin, DefId};
@@ -28,8 +30,11 @@ pub enum Ty {
     Int,
     /// 64-bit float (the default float type).
     Float,
+    /// The boolean type, `Bool`.
     Bool,
+    /// The character type, `Char`.
     Char,
+    /// The string type, `String`, whose bytes are UTF-8.
     String,
     /// An immutable byte buffer.
     ///
@@ -48,7 +53,9 @@ pub enum Ty {
     Unit,
     /// A function type `fn(A, B) -> R`.
     Fn {
+        /// The parameters' types, in order.
         params: Vec<Ty>,
+        /// The return type.
         ret: Box<Ty>,
     },
     /// A future produced by calling an `async fn`; the payload is the
@@ -64,12 +71,16 @@ pub enum Ty {
     Future(Box<Ty>),
     /// A user-defined sum type with generic arguments.
     Sum {
+        /// The sum type's definition.
         def_id: DefId,
+        /// Its generic arguments, in order.
         args: Vec<Ty>,
     },
     /// A user-defined record (struct) type with generic arguments.
     Record {
+        /// The record type's definition.
         def_id: DefId,
+        /// Its generic arguments, in order.
         args: Vec<Ty>,
     },
     /// A heap array `[T]` with elements of a single type.
@@ -109,7 +120,9 @@ pub enum Ty {
     /// and it reports an ordinary type mismatch naming the projection rather than
     /// anything worse.
     Assoc {
+        /// The type projected from, the `Self` of `<on>::Name`.
         on: Box<Ty>,
+        /// The associated type's own `DefId`.
         assoc: DefId,
     },
     /// An unsolved inference variable (only during type checking).
@@ -348,16 +361,24 @@ pub const TUPLE_HAS_NO_IMPLS: &str = "a tuple has no impls, so it has no `==`, `
 /// (spec `12-TYPESYSTEM.md` §5.2, `ImplTable` indexed by trait + type head).
 #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
 pub enum TyHead {
+    /// The head of [`Ty::Int`].
     Int,
+    /// The head of [`Ty::Float`].
     Float,
+    /// The head of [`Ty::Bool`].
     Bool,
+    /// The head of [`Ty::Char`].
     Char,
+    /// The head of [`Ty::String`].
     String,
+    /// The head of [`Ty::Bytes`].
     Bytes,
     /// `[T]`, for any `T`: an impl on arrays is `impl<T> [T]` or one on a
     /// concrete element type, `impl [Int]`, told apart by `match_args`.
     Array,
+    /// The head of a sum type, by its definition.
     Sum(DefId),
+    /// The head of a record type, by its definition.
     Record(DefId),
 }
 
@@ -368,9 +389,13 @@ pub struct LocalId(pub u32);
 /// Metadata for one local variable.
 #[derive(Debug, Clone)]
 pub struct Local {
+    /// The local's name, as written or as the compiler made it.
     pub name: String,
+    /// The local's type.
     pub ty: Ty,
+    /// Whether the local is declared `mut`.
     pub is_mut: bool,
+    /// Where the local is declared.
     pub span: Span,
 }
 
@@ -389,12 +414,15 @@ pub enum ExternAbi {
 /// signature and (unmangled) symbol name are needed to declare and call it.
 #[derive(Debug, Clone)]
 pub struct ExternFn {
+    /// The function's definition.
     pub def_id: DefId,
     /// The raw symbol to import and call (never mangled).
     pub symbol: String,
     /// Where the function comes from.
     pub abi: ExternAbi,
+    /// The parameters' types, in order.
     pub params: Vec<Ty>,
+    /// The return type.
     pub ret: Ty,
     /// Declaration site, for conflicting-signature diagnostics.
     pub span: Span,
@@ -403,10 +431,15 @@ pub struct ExternFn {
 /// A fully checked module: type layouts plus typed functions.
 #[derive(Debug, Default)]
 pub struct Module {
+    /// The sum type declarations.
     pub sums: Vec<SumType>,
+    /// The record type declarations.
     pub records: Vec<RecordType>,
+    /// The trait declarations.
     pub traits: Vec<TraitDef>,
+    /// The `impl` blocks, inherent and trait impls.
     pub impls: Vec<ImplInfo>,
+    /// The typed functions.
     pub functions: Vec<Function>,
     /// `extern` (FFI) function declarations reachable in the program.
     pub externs: Vec<ExternFn>,
@@ -848,7 +881,9 @@ fn unify_patterns(a: &Ty, b: &Ty, subst: &mut Vec<Option<Ty>>) -> bool {
 /// A trait declaration with its method signatures.
 #[derive(Debug, Clone)]
 pub struct TraitDef {
+    /// The trait's definition.
     pub def_id: DefId,
+    /// The trait's name.
     pub name: String,
     /// Traits this one requires (`trait Ord: Eq` → `[Eq]`), resolved and
     /// deduplicated. Direct supertraits only — the transitive closure is taken
@@ -864,6 +899,8 @@ pub struct TraitDef {
     /// existing transitive expansion in `nova-typeck` does this by construction:
     /// it only ever appends an id it has not already recorded.)
     pub supertraits: Vec<DefId>,
+    /// The trait's methods, in declaration order; a method's index here is
+    /// what [`ExprKind::TraitCall`]'s `method` names.
     pub methods: Vec<TraitMethod>,
     /// Associated types this trait declares, in declaration order, each with
     /// its own `DefId` (`DefKind::AssocType`). An impl must bind every one of
@@ -880,8 +917,11 @@ pub struct TraitDef {
 /// parameters.
 #[derive(Debug, Clone)]
 pub struct TraitMethod {
+    /// The method's name.
     pub name: String,
+    /// The parameters' types, in order, without `self`.
     pub params: Vec<Ty>,
+    /// The return type.
     pub ret: Ty,
     /// Whether the method declares a `self` receiver. A method without one is
     /// an associated function, called as `Type::name(…)` with no receiver —
@@ -915,6 +955,7 @@ pub struct TraitMethod {
 /// One `impl` block: an inherent impl (`trait_id: None`) or a trait impl.
 #[derive(Debug, Clone)]
 pub struct ImplInfo {
+    /// The implemented trait, or `None` for an inherent impl.
     pub trait_id: Option<DefId>,
     /// The nominal head of the self type — the impl-table lookup key.
     pub self_head: TyHead,
@@ -964,41 +1005,53 @@ impl ImplInfo {
 /// A record (struct) declaration with typed fields.
 #[derive(Debug, Clone)]
 pub struct RecordType {
+    /// The record's definition.
     pub def_id: DefId,
+    /// The record's name.
     pub name: String,
     /// Number of generic parameters.
     pub generics: u32,
+    /// The fields, in declaration order.
     pub fields: Vec<RecordField>,
 }
 
 /// One field of a record; the type may reference `Ty::Param`.
 #[derive(Debug, Clone)]
 pub struct RecordField {
+    /// The field's name.
     pub name: String,
+    /// The field's type.
     pub ty: Ty,
 }
 
 /// A sum type declaration with typed variant payloads.
 #[derive(Debug, Clone)]
 pub struct SumType {
+    /// The sum type's definition.
     pub def_id: DefId,
+    /// The sum type's name.
     pub name: String,
     /// Number of generic parameters.
     pub generics: u32,
+    /// The variants, in declaration order; a variant's index here is what a `variant` field names.
     pub variants: Vec<Variant>,
 }
 
 /// One variant of a sum type; field types may reference `Ty::Param`.
 #[derive(Debug, Clone)]
 pub struct Variant {
+    /// The variant's name.
     pub name: String,
+    /// The payload's field types, in order.
     pub fields: Vec<Ty>,
 }
 
 /// A typed function.
 #[derive(Debug)]
 pub struct Function {
+    /// The function's definition.
     pub def_id: DefId,
+    /// The function's name; a closure's is `closure$N` and a function-value wrapper's `fnval$N`.
     pub name: String,
     /// Number of generic parameters; generic functions are monomorphized
     /// before codegen.
@@ -1020,7 +1073,9 @@ pub struct Function {
     /// (after any captures). For a closure the captured locals occupy
     /// indices `0..capture_count` and the parameters `capture_count..`.
     pub params: u32,
+    /// Every local of the function: the captures, then the parameters, then the body's locals.
     pub locals: Vec<Local>,
+    /// The return type.
     pub ret_ty: Ty,
     /// Whether this function was declared `async`. `ret_ty` is already
     /// `Ty::Future(output)` when true; this flag is what tells `nova-mir`
@@ -1033,15 +1088,20 @@ pub struct Function {
     /// (`nova-mir/src/async_lower.rs`), not restated here, for the reason
     /// [`ExprKind::Await`]'s doc gives.
     pub is_async: bool,
+    /// The function's body.
     pub body: Expr,
+    /// Where the function is in the source; a declared function's is its name's.
     pub span: Span,
 }
 
 /// A typed expression.
 #[derive(Debug, Clone)]
 pub struct Expr {
+    /// What the expression is.
     pub kind: ExprKind,
+    /// The expression's type.
     pub ty: Ty,
+    /// Where the expression is in the source.
     pub span: Span,
 }
 
@@ -1059,21 +1119,38 @@ pub enum Callee {
 /// Binary operators after type checking (operand types are known).
 #[derive(Debug, Clone, Copy, PartialEq, Eq)]
 pub enum BinOp {
+    /// Addition, `+`.
     Add,
+    /// Subtraction, `-`.
     Sub,
+    /// Multiplication, `*`.
     Mul,
+    /// Division, `/`.
     Div,
+    /// Remainder, `%`.
     Rem,
+    /// Equality, `==`.
     Eq,
+    /// Inequality, `!=`.
     Ne,
+    /// Less than, `<`.
     Lt,
+    /// Less than or equal, `<=`.
     Le,
+    /// Greater than, `>`.
     Gt,
+    /// Greater than or equal, `>=`.
     Ge,
+    /// Bitwise and, `&`.
     BitAnd,
+    /// Bitwise or, `
+    /// `.
     BitOr,
+    /// Bitwise exclusive or, `^`.
     BitXor,
+    /// Shift left, `<<`.
     Shl,
+    /// Shift right, `>>`.
     Shr,
 }
 
@@ -1092,10 +1169,15 @@ pub enum UnOp {
 /// no compound assignment, no `for` (Phase 1 defers iterators).
 #[derive(Debug, Clone)]
 pub enum ExprKind {
+    /// An `Int` literal.
     IntLit(i64),
+    /// A `Float` literal.
     FloatLit(f64),
+    /// A `Bool` literal.
     BoolLit(bool),
+    /// A `String` literal.
     StrLit(String),
+    /// A `Char` literal.
     CharLit(char),
     /// The unit value `()`.
     Unit,
@@ -1106,52 +1188,70 @@ pub enum ExprKind {
     /// with `type_args`; `captures` are the environment's values in order
     /// (empty for a bare-fn wrapper).
     MakeClosure {
+        /// The code function: a closure body or a bare-fn wrapper.
         func: DefId,
+        /// The type arguments `func` is instantiated with.
         type_args: Vec<Ty>,
+        /// The environment's values, in order.
         captures: Vec<Expr>,
     },
     /// Call a function. `type_args` instantiate the callee's generics when
     /// `func` is `Callee::Def`.
     Call {
+        /// What the call dispatches to.
         func: Callee,
+        /// The callee's type arguments, when `func` is a [`Callee::Def`].
         type_args: Vec<Ty>,
+        /// The arguments, in order.
         args: Vec<Expr>,
     },
     /// Construct a sum type variant. The expression's `ty` carries the
     /// concrete `Sum { args, .. }` instantiation.
     MakeVariant {
+        /// The sum type's definition.
         sum: DefId,
+        /// The variant's index in the sum type's variants.
         variant: u32,
+        /// The payload's values, in order.
         args: Vec<Expr>,
     },
     /// Construct a record value. `fields` are in the record's declared
     /// field order; the expression's `ty` is the `Record { args, .. }`
     /// instantiation.
     MakeRecord {
+        /// The record type's definition.
         record: DefId,
+        /// The fields' values, in the record's declared field order.
         fields: Vec<Expr>,
     },
     /// Construct a tuple value: its elements in order, laid out as a
     /// record's fields are. The expression's `ty` is the `Tuple`.
     MakeTuple {
+        /// The elements, in order.
         elems: Vec<Expr>,
     },
     /// Read field `index` of a record or a tuple value.
     FieldGet {
+        /// The record or tuple read.
         target: Box<Expr>,
+        /// The field's position.
         index: u32,
     },
     /// Store `record.field = value`, or `tuple.N = value`. `index` is the field's position, so the
     /// store offset is `8 * index` — the same layout `FieldGet` reads.
     /// Unit-typed.
     FieldSet {
+        /// The record or tuple written.
         target: Box<Expr>,
+        /// The field's position.
         index: u32,
+        /// The value stored.
         value: Box<Expr>,
     },
     /// Construct a heap array `{ len, elems... }`; the expression's `ty`
     /// is the `Array(elem)` type.
     MakeArray {
+        /// The elements, in order.
         elems: Vec<Expr>,
     },
     /// `[init; len]` — a heap array of `len` slots, every one holding `init`,
@@ -1168,22 +1268,30 @@ pub enum ExprKind {
     /// `tests/runtime/array_repeat.nova` executes the case so a change to
     /// per-slot evaluation cannot happen silently.
     ArrayRepeat {
+        /// The value stored in every slot, evaluated once.
         init: Box<Expr>,
+        /// The number of slots, an `Int`.
         len: Box<Expr>,
     },
     /// Read `target[index]` (bounds-checked). `target` is an array.
     Index {
+        /// The array read.
         target: Box<Expr>,
+        /// The position read, an `Int`.
         index: Box<Expr>,
     },
     /// Assign `target[index] = value` (bounds-checked); unit-typed.
     IndexSet {
+        /// The array written.
         target: Box<Expr>,
+        /// The position written, an `Int`.
         index: Box<Expr>,
+        /// The value stored.
         value: Box<Expr>,
     },
     /// The length of an array (`arr.len()`).
     ArrayLen {
+        /// The array.
         target: Box<Expr>,
     },
     /// A trait method call, resolved to a concrete impl during monomorphization
@@ -1191,8 +1299,11 @@ pub enum ExprKind {
     /// a known type, or `Param(k)` inside a generic function (dispatch through
     /// that parameter's bound) until substitution makes it concrete.
     TraitCall {
+        /// The trait's definition.
         trait_id: DefId,
+        /// The method's index in the trait's methods.
         method: u32,
+        /// The `Self` type the call dispatches on.
         self_ty: Ty,
         /// The method's own generic arguments (`Param(1..)`), inferred per call
         /// site; empty for a non-generic trait method.
@@ -1204,60 +1315,88 @@ pub enum ExprKind {
         /// receiver that does not exist is not representable: there is nothing
         /// to lower, so no consumer can accidentally pass one.
         receiver: Option<Box<Expr>>,
+        /// The arguments after the receiver, in order.
         args: Vec<Expr>,
     },
     /// A non-short-circuit binary operation.
     Binary {
+        /// The operator.
         op: BinOp,
+        /// The left operand.
         lhs: Box<Expr>,
+        /// The right operand.
         rhs: Box<Expr>,
     },
     /// Short-circuit `&&`.
     LogicalAnd {
+        /// The left operand.
         lhs: Box<Expr>,
+        /// The right operand, evaluated only when `lhs` is true.
         rhs: Box<Expr>,
     },
     /// Short-circuit `||`.
     LogicalOr {
+        /// The left operand.
         lhs: Box<Expr>,
+        /// The right operand, evaluated only when `lhs` is false.
         rhs: Box<Expr>,
     },
+    /// A unary operation.
     Unary {
+        /// The operator.
         op: UnOp,
+        /// The operand.
         expr: Box<Expr>,
     },
     /// `let` binding as a unit-typed statement expression.
     Let {
+        /// The local bound.
         local: LocalId,
+        /// Its initial value.
         init: Box<Expr>,
     },
     /// Assignment to a mutable local; unit-typed.
     Assign {
+        /// The local assigned.
         local: LocalId,
+        /// The value assigned.
         value: Box<Expr>,
     },
     /// `{ stmts; trailing }` — value is `trailing` or unit.
     Block {
+        /// The statements, in order.
         stmts: Vec<Expr>,
+        /// The trailing expression whose value is the block's, if any.
         trailing: Option<Box<Expr>>,
     },
+    /// `if cond { then } else { else_ }`, the `else` optional.
     If {
+        /// The condition, a `Bool`.
         cond: Box<Expr>,
+        /// The branch taken when `cond` is true.
         then: Box<Expr>,
+        /// The branch taken when `cond` is false, if any.
         else_: Option<Box<Expr>>,
     },
+    /// A `while cond { body }` loop.
     While {
+        /// The condition, a `Bool`, tested before each iteration.
         cond: Box<Expr>,
+        /// The loop's body.
         body: Box<Expr>,
     },
     /// Exit the innermost enclosing loop; diverging (`Never`).
     Break,
     /// Skip to the next iteration of the innermost loop; diverging.
     Continue,
+    /// A `match` on `scrutinee`.
     Match {
+        /// The value matched.
         scrutinee: Box<Expr>,
+        /// The arms, in order.
         arms: Vec<Arm>,
     },
+    /// `return`, with its value if it has one; diverging (`Never`).
     Return(Option<Box<Expr>>),
     /// Convert a primitive to `String` (from string interpolation).
     ToStr(Box<Expr>),
@@ -1283,12 +1422,15 @@ pub enum ExprKind {
 /// One `match` arm.
 #[derive(Debug, Clone)]
 pub struct Arm {
+    /// The arm's pattern.
     pub pattern: Pattern,
     /// `pattern if guard => body`: a `Bool` the arm's bindings are in scope
     /// for, evaluated after they bind; when it is false, matching goes on
     /// with the next arm.
     pub guard: Option<Expr>,
+    /// The arm's body, evaluated when the pattern matches and the guard, if any, holds.
     pub body: Expr,
+    /// Where the arm is in the source; a written arm's is its pattern's.
     pub span: Span,
 }
 
@@ -1301,21 +1443,30 @@ pub enum Pattern {
     Wildcard,
     /// A binding, `n` or `mut n`, that matches anything.
     Bind(LocalId),
+    /// An `Int` literal.
     LitInt(i64),
+    /// A `Bool` literal.
     LitBool(bool),
+    /// A `String` literal.
     LitStr(String),
+    /// A `Char` literal.
     LitChar(char),
     /// An `Int` range, or a `Char` range by code point, with both ends
     /// included: `lo..hi` is stored as `lo..=hi - 1`. The checker refuses
     /// an empty range (E0101), so in a program that compiles `lo <= hi`.
     Range {
+        /// The lowest value matched.
         lo: i64,
+        /// The highest value matched, included.
         hi: i64,
     },
     /// `Variant(p, ...)`: one pattern per payload field.
     Variant {
+        /// The sum type's definition.
         sum: DefId,
+        /// The variant's index in the sum type's variants.
         variant: u32,
+        /// One pattern per payload field, in order.
         fields: Vec<Pattern>,
     },
     /// `(p1, ..., pn)`, n of one or more.
````

- [ ] **Step 3: The green.** The checks (Conventions), with this step's
  labels and prefix `3`, then, each a command of its own:

  ```sh
  cleantmp; dfchk "Task 3 Step 3, before security"
  S --test security > "$P/exec67/t3-security.txt" 2>&1; echo "exit $?"; grep '^test result' "$P/exec67/t3-security.txt"
  ```

  Expected: `exit 0` and `0` from the check (`nova-hir`'s `deny` now holding,
  no gap left); `cargo fmt` `exit 0`; both Clippy
  commands `exit 0` and `0`; `diffrule: 14 .rs files differ outside
  crates/nova-cli/tests/security.rs; comment lines +379 -0; attributes
  added 10` and `diffrule: ok 14 files`; the lock `b21f30d1...`; `0`; then
  `exit 0` and `test result: ok. 20 passed; 0 failed; 0 ignored; 0
  measured; 0 filtered out; finished in ...`, as the split's at `5a5e4b00`
  (`$P/split67/runs/t3-docs/`). Its docs: 149 lines added (ADR 0070 §4), all `///`. The replay printed each line as here, Steps 1 to 3 (2026-12-20): both Clippy commands 5.09 and 1.59 s, `security` 1.16 s, 16,569 MiB at each reading; its commit `3d5394e7`, Step 4's `git diff --stat` empty. Any other output: stop, record
  it in the ledger, and ask the main session before going on; a test
  failing outside the task's blocks is decision 33's. Then `cleantmp`.
- [ ] **Step 4: Commit.** The message:

```sh
cat > "$P/exec67/msg-67-t3.txt" <<'EOF'
docs: nova-hir's public items

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  Then `git add -A`; `git status --short` lists 2 `M`; `git commit -F
  "$P/exec67/msg-67-t3.txt"`; `git diff --stat 5a5e4b00 HEAD -- .
  ':(exclude)docs/superpowers'` prints nothing.

### Task 4: nova-mir's public items

**Files:** one block, `t4-docs`: the MIR's 97: 84 fields and 13 variants, each crate's root with its attribute and comment; `crates/nova-mir/src/dump.rs` +2; `crates/nova-mir/src/lib.rs` +96; `crates/nova-mir/src/mono.rs` +1 (`crates/nova-cli/tests/security.rs` +1 -2, `nova-mir` off `NOT_YET`, 11 left on it). No code but the attributes and decision 14's layout.

- [ ] **Step 1: The red** (decision 22). Each crate's root given its attribute alone, its
  `cargo check` failing, the root restored, one command:

  ```sh
  bash "$P/exec67/docsred.sh" t4 nova-mir
  ```

  Expected, as the split's at the block's parent (`$P/split67/runs/t4-docs/`):

  ```
  docsred: nova-mir: +2 -0 in crates/nova-mir/src/lib.rs
  <the disk check's line>
  docsred: nova-mir: exit 101; missing documentation, total: 97
  error: could not compile `nova-mir` (lib) due to 97 previous errors
  docsred: status after restore: []
  ```

  each count spec §2.2's for the crate, each disk reading at least 6,451
  MiB. Any other output: stop, record it in the ledger, and ask the main
  session before going on.
- [ ] **Step 2: The block.** `patch_block t4-docs` (the block below), then
  `git status --short`. Expected: nothing from `patch_block`; 4 ` M` lines,
  the files above.

<!-- patch t4-docs -->
````diff
diff --git a/crates/nova-cli/tests/security.rs b/crates/nova-cli/tests/security.rs
index 5fb2bc26..0b17dbd2 100644
--- a/crates/nova-cli/tests/security.rs
+++ b/crates/nova-cli/tests/security.rs
@@ -925,13 +925,12 @@ fn every_unsafe_is_in_the_inventory() {
 /// its docs, and leaves this list in the same commit (spec
 /// `docs/superpowers/specs/2026-12-19-phase-6-7a-missing-docs-design.md`
 /// §3.5, §7).
-const NOT_YET: [&str; 12] = [
+const NOT_YET: [&str; 11] = [
     "nova-diagnostics",
     "nova-driver",
     "nova-fmt",
     "nova-index",
     "nova-lexer",
-    "nova-mir",
     "nova-parser",
     "nova-playground",
     "nova-pm",
diff --git a/crates/nova-mir/src/dump.rs b/crates/nova-mir/src/dump.rs
index 8f5599af..b41bd87b 100644
--- a/crates/nova-mir/src/dump.rs
+++ b/crates/nova-mir/src/dump.rs
@@ -126,7 +126,9 @@ pub enum Reached<'a> {
     /// MIR's result: its diagnostics, or the module, after the async
     /// transform when `async_lowered`, as lowering left it otherwise.
     Lowered {
+        /// Lowering's result: the module, or MIR's diagnostics.
         result: &'a Result<Module, Vec<Diagnostic>>,
+        /// Whether the module is after the async transform.
         async_lowered: bool,
     },
 }
diff --git a/crates/nova-mir/src/lib.rs b/crates/nova-mir/src/lib.rs
index d2db3b77..9db8c5e5 100644
--- a/crates/nova-mir/src/lib.rs
+++ b/crates/nova-mir/src/lib.rs
@@ -16,6 +16,8 @@
 
 // No `unsafe` in this crate (docs/security/unsafe.md).
 #![forbid(unsafe_code)]
+// Every public item has a doc comment (ADR 0070).
+#![deny(missing_docs)]
 
 mod async_lower;
 pub mod dump;
@@ -68,6 +70,7 @@ pub struct BlockId(pub u32);
 /// A monomorphized module ready for codegen.
 #[derive(Debug, Default)]
 pub struct Module {
+    /// The monomorphized functions.
     pub functions: Vec<Function>,
     /// `extern` (FFI) symbols the program calls, to be declared as imports.
     pub externs: Vec<ExternDecl>,
@@ -90,7 +93,9 @@ pub struct ExternDecl {
     pub symbol: String,
     /// A C function, or the shim's JS (spec 4.2 §3.1).
     pub abi: ExternAbi,
+    /// The parameters' classes, in order.
     pub params: Vec<MirTy>,
+    /// The return value's class.
     pub ret: MirTy,
 }
 
@@ -108,8 +113,11 @@ pub struct Function {
     /// `1..=params` are the real parameters, and `capture_count` captured
     /// values are loaded from the environment at entry.
     pub takes_env: bool,
+    /// The number of captured values loaded from the environment at entry.
     pub capture_count: u32,
+    /// Each temporary's class, indexed by [`Temp`].
     pub temps: Vec<MirTy>,
+    /// The return value's class.
     pub ret: MirTy,
     /// Still awaiting the async state-machine transform: this function was
     /// lowered from an `async fn` body, so `ret` is the class of the value the
@@ -123,21 +131,27 @@ pub struct Function {
     /// wherever the output type happens to share a register class with a
     /// pointer, a verifier error where it does not.
     pub is_async: bool,
+    /// The basic blocks, indexed by [`BlockId`].
     pub blocks: Vec<Block>,
 }
 
 /// A basic block: straight-line statements plus one terminator.
 #[derive(Debug)]
 pub struct Block {
+    /// The statements, in order.
     pub stmts: Vec<Stmt>,
+    /// The terminator that ends the block.
     pub term: Terminator,
 }
 
 /// Numeric class of a binary operation's operands.
 #[derive(Debug, Clone, Copy, PartialEq, Eq)]
 pub enum OperandClass {
+    /// Integer operands: every type but `Float` and `Bool`, `Int` and `Char` among them.
     Int,
+    /// `Float` operands.
     Float,
+    /// `Bool` operands.
     Bool,
 }
 
@@ -1128,42 +1142,66 @@ impl RtFunc {
 /// A single 3-address statement.
 #[derive(Debug)]
 pub enum Stmt {
+    /// Set the temp to an integer constant.
     ConstInt(Temp, i64),
+    /// Set the temp to a float constant.
     ConstFloat(Temp, f64),
+    /// Set the temp to a boolean constant.
     ConstBool(Temp, bool),
     /// Interned string literal; codegen emits it as module data.
     ConstStr(Temp, String),
+    /// Set the temp to the unit value, which has no runtime value.
     ConstUnit(Temp),
+    /// Copy `src` into `dst`.
     Copy {
+        /// The temp written.
         dst: Temp,
+        /// The temp read.
         src: Temp,
     },
+    /// A binary operation, `dst = lhs op rhs`.
     Bin {
+        /// The result.
         dst: Temp,
+        /// The operator.
         op: hir::BinOp,
+        /// The operands' class.
         class: OperandClass,
+        /// The left operand.
         lhs: Temp,
+        /// The right operand.
         rhs: Temp,
     },
+    /// Numeric negation, `dst = -src`.
     Neg {
+        /// The result.
         dst: Temp,
+        /// The operand's class.
         class: OperandClass,
+        /// The operand.
         src: Temp,
     },
     /// Boolean not.
     Not {
+        /// The result.
         dst: Temp,
+        /// The operand.
         src: Temp,
     },
     /// Bitwise not (I64).
     BitNot {
+        /// The result.
         dst: Temp,
+        /// The operand.
         src: Temp,
     },
     /// Direct call to another Nova function by mangled name.
     Call {
+        /// The result, or `None` when the call produces no value.
         dst: Option<Temp>,
+        /// The callee's mangled name.
         callee: String,
+        /// The arguments, in order.
         args: Vec<Temp>,
     },
     /// Indirect call through a function value (fat pointer). `callee` is a
@@ -1171,10 +1209,15 @@ pub enum Stmt {
     /// `code_ptr(env_ptr, args...)`. `params` are the real parameter
     /// classes (excluding the leading env).
     CallIndirect {
+        /// The result, or `None` when the call produces no value.
         dst: Option<Temp>,
+        /// The function value called.
         callee: Temp,
+        /// The real parameters' classes, in order.
         params: Vec<MirTy>,
+        /// The return value's class.
         ret: MirTy,
+        /// The arguments, in order, without the environment pointer.
         args: Vec<Temp>,
     },
     /// A suspend point — `future.await` — before the async state-machine
@@ -1196,64 +1239,93 @@ pub enum Stmt {
     /// awaited output is unit, matching `Call`'s convention for a call that
     /// produces no value.
     Await {
+        /// The awaited value, or `None` when it is unit.
         dst: Option<Temp>,
+        /// The future awaited.
         future: Temp,
     },
     /// Call into the Nova runtime.
     CallRuntime {
+        /// The result, or `None` when the call produces no value.
         dst: Option<Temp>,
+        /// The runtime function called.
         func: RtFunc,
+        /// The arguments, in order.
         args: Vec<Temp>,
     },
     /// Build a function value: a 2-word fat pointer `{ code_ptr, env_ptr }`.
     /// `code` is the mangled callee whose address is `code_ptr`; `captures`
     /// are stored into a freshly allocated environment (empty → null env).
     MakeClosure {
+        /// The function value built.
         dst: Temp,
+        /// The code function's mangled name.
         code: String,
+        /// The captured values with their classes, in the environment's order.
         captures: Vec<(Temp, MirTy)>,
     },
     /// Allocate and initialize a sum value: `{ tag, fields... }`.
     MakeSum {
+        /// The sum value built.
         dst: Temp,
+        /// The variant's tag.
         tag: u32,
+        /// The payload's values with their classes, in order.
         fields: Vec<(Temp, MirTy)>,
     },
     /// Load the tag of a sum value.
     SumTag {
+        /// The tag loaded.
         dst: Temp,
+        /// The sum value.
         sum: Temp,
     },
     /// Load payload field `index` of a sum value.
     SumField {
+        /// The field's value.
         dst: Temp,
+        /// The sum value.
         sum: Temp,
+        /// The field's position in the payload.
         index: u32,
+        /// The field's class.
         ty: MirTy,
     },
     /// Allocate and initialize a record value `{ fields... }` (no tag).
     MakeRecord {
+        /// The record value built.
         dst: Temp,
+        /// The fields' values with their classes, in order.
         fields: Vec<(Temp, MirTy)>,
     },
     /// Load field `index` of a record value.
     RecordField {
+        /// The field's value.
         dst: Temp,
+        /// The record value.
         record: Temp,
+        /// The field's position.
         index: u32,
+        /// The field's class.
         ty: MirTy,
     },
     /// Store field `index` of a record. Mirrors `RecordField`'s `8 * index`
     /// offset, so reads and writes stay in the same layout.
     SetField {
+        /// The record value.
         record: Temp,
+        /// The field's position.
         index: u32,
+        /// The value stored.
         value: Temp,
+        /// The field's class.
         ty: MirTy,
     },
     /// Allocate and initialize an array `{ len, elems... }`.
     MakeArray {
+        /// The array built.
         dst: Temp,
+        /// The elements' values with their classes, in order.
         elems: Vec<(Temp, MirTy)>,
     },
     /// Allocate an array of `len` elements: `8 + 8*len` zeroed bytes with `len`
@@ -1279,33 +1351,48 @@ pub enum Stmt {
     ///
     /// Aborting up front reports the mistake where it was made instead.
     ArrayAlloc {
+        /// The array allocated.
         dst: Temp,
+        /// The number of elements.
         len: Temp,
     },
     /// Load the length (element count) of an array.
     ArrayLen {
+        /// The length loaded.
         dst: Temp,
+        /// The array.
         arr: Temp,
     },
     /// Load `arr[index]` (dynamic index; caller has bounds-checked).
     ArrayGet {
+        /// The element's value.
         dst: Temp,
+        /// The array.
         arr: Temp,
+        /// The element's position.
         index: Temp,
+        /// The element's class.
         ty: MirTy,
     },
     /// Store `arr[index] = value` (dynamic index; caller has bounds-checked).
     ArraySet {
+        /// The array.
         arr: Temp,
+        /// The element's position.
         index: Temp,
+        /// The value stored.
         value: Temp,
+        /// The element's class.
         ty: MirTy,
     },
     /// A memory access in line: see [`MemOp`]. `dst` is `None` exactly for
     /// the stores, `Copy`, `Fill` and `Abort`.
     Mem {
+        /// The result, or `None` for an operation with none.
         dst: Option<Temp>,
+        /// The memory operation.
         op: MemOp,
+        /// The operation's arguments, in the order [`MemOp`]'s docs give.
         args: Vec<Temp>,
     },
 }
@@ -1352,18 +1439,27 @@ pub enum MemOp {
 /// Block terminators.
 #[derive(Debug)]
 pub enum Terminator {
+    /// Jump to the block.
     Goto(BlockId),
+    /// Go to `then_` when `cond` is true, to `else_` otherwise.
     Branch {
+        /// The condition, a boolean.
         cond: Temp,
+        /// The block taken when `cond` is true.
         then_: BlockId,
+        /// The block taken when `cond` is false.
         else_: BlockId,
     },
     /// Multi-way branch on an integer discriminant (sum tag or Int value).
     Switch {
+        /// The discriminant.
         disc: Temp,
+        /// The `(value, block)` pairs: the block taken when `disc` equals the value.
         arms: Vec<(i64, BlockId)>,
+        /// The block taken when no arm's value equals `disc`.
         default: BlockId,
     },
+    /// Return from the function, with the value if there is one.
     Return(Option<Temp>),
     /// Unreachable (e.g. the default of an exhaustive match).
     Trap,
diff --git a/crates/nova-mir/src/mono.rs b/crates/nova-mir/src/mono.rs
index 499d1a10..543686c0 100644
--- a/crates/nova-mir/src/mono.rs
+++ b/crates/nova-mir/src/mono.rs
@@ -16,6 +16,7 @@ use crate::{mangle, mir_ty, ExternDecl, Function, MirTy, Module, RtFunc, Stmt, T
 /// §5.4).
 #[derive(Debug, Default)]
 pub struct RuntimeImpls {
+    /// Each `std/rt` function's definition, by its name.
     pub functions: FxHashMap<String, DefId>,
 }
 
````

- [ ] **Step 3: The green.** The checks (Conventions), with this step's
  labels and prefix `4`, then, each a command of its own:

  ```sh
  cleantmp; dfchk "Task 4 Step 3, before security"
  S --test security > "$P/exec67/t4-security.txt" 2>&1; echo "exit $?"; grep '^test result' "$P/exec67/t4-security.txt"
  ```

  Expected: `exit 0` and `0` from the check (`nova-mir`'s `deny` now holding,
  no gap left); `cargo fmt` `exit 0`; both Clippy
  commands `exit 0` and `0`; `diffrule: 17 .rs files differ outside
  crates/nova-cli/tests/security.rs; comment lines +477 -0; attributes
  added 11` and `diffrule: ok 17 files`; the lock `b21f30d1...`; `0`; then
  `exit 0` and `test result: ok. 20 passed; 0 failed; 0 ignored; 0
  measured; 0 filtered out; finished in ...`, as the split's at `a73a8eff`
  (`$P/split67/runs/t4-docs/`). Its docs: 97 lines added (ADR 0070 §4), all `///`. The replay printed each line as here, Steps 1 to 3 (2026-12-20): both Clippy commands 4.36 and 1.60 s, `security` 1.20 s, 16,569 MiB at each reading; its commit `92437a72`, Step 4's `git diff --stat` empty. Any other output: stop, record
  it in the ledger, and ask the main session before going on; a test
  failing outside the task's blocks is decision 33's. Then `cleantmp`.
- [ ] **Step 4: Commit.** The message:

```sh
cat > "$P/exec67/msg-67-t4.txt" <<'EOF'
docs: nova-mir's public items

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  Then `git add -A`; `git status --short` lists 4 `M`; `git commit -F
  "$P/exec67/msg-67-t4.txt"`; `git diff --stat a73a8eff HEAD -- .
  ':(exclude)docs/superpowers'` prints nothing.

### Task 5: nova-lexer's public items

**Files:** one block, `t5-docs`: the lexer's 96: 92 variants (`Token`'s keywords and the error's), a field, two methods and an associated function, each crate's root with its attribute and comment; `crates/nova-lexer/src/error.rs` +12; `crates/nova-lexer/src/lib.rs` +6; `crates/nova-lexer/src/token.rs` +85 (`crates/nova-cli/tests/security.rs` +1 -2, `nova-lexer` off `NOT_YET`, 10 left on it). No code but the attributes and decision 14's layout.

- [ ] **Step 1: The red** (decision 22). Each crate's root given its attribute alone, its
  `cargo check` failing, the root restored, one command:

  ```sh
  bash "$P/exec67/docsred.sh" t5 nova-lexer
  ```

  Expected, as the split's at the block's parent (`$P/split67/runs/t5-docs/`):

  ```
  docsred: nova-lexer: +2 -0 in crates/nova-lexer/src/lib.rs
  <the disk check's line>
  docsred: nova-lexer: exit 101; missing documentation, total: 96
  error: could not compile `nova-lexer` (lib) due to 96 previous errors
  docsred: status after restore: []
  ```

  each count spec §2.2's for the crate, each disk reading at least 6,451
  MiB. Any other output: stop, record it in the ledger, and ask the main
  session before going on.
- [ ] **Step 2: The block.** `patch_block t5-docs` (the block below), then
  `git status --short`. Expected: nothing from `patch_block`; 4 ` M` lines,
  the files above.

<!-- patch t5-docs -->
````diff
diff --git a/crates/nova-cli/tests/security.rs b/crates/nova-cli/tests/security.rs
index 0b17dbd2..5b0dde6a 100644
--- a/crates/nova-cli/tests/security.rs
+++ b/crates/nova-cli/tests/security.rs
@@ -925,12 +925,11 @@ fn every_unsafe_is_in_the_inventory() {
 /// its docs, and leaves this list in the same commit (spec
 /// `docs/superpowers/specs/2026-12-19-phase-6-7a-missing-docs-design.md`
 /// §3.5, §7).
-const NOT_YET: [&str; 11] = [
+const NOT_YET: [&str; 10] = [
     "nova-diagnostics",
     "nova-driver",
     "nova-fmt",
     "nova-index",
-    "nova-lexer",
     "nova-parser",
     "nova-playground",
     "nova-pm",
diff --git a/crates/nova-lexer/src/error.rs b/crates/nova-lexer/src/error.rs
index 956df4ce..59bf13cc 100644
--- a/crates/nova-lexer/src/error.rs
+++ b/crates/nova-lexer/src/error.rs
@@ -9,29 +9,41 @@ use thiserror::Error;
 /// alongside the token stream.
 #[derive(Debug, Clone, Error)]
 pub enum LexError {
+    /// A string or raw string literal still open at the end of the file, and
+    /// the span of its open part.
     #[error("unterminated string literal")]
     UnterminatedString(Span),
 
+    /// A `${` still open at the end of the file, the innermost one, and its span.
     #[error("unterminated string interpolation: this `${{` has no matching `}}`")]
     UnterminatedInterpolation(Span),
 
+    /// A `/*` with no `*/` after it, and the span from it to the end of the file.
     #[error("unterminated block comment")]
     UnterminatedBlockComment(Span),
 
+    /// A string escape Nova does not accept: the character after the
+    /// backslash, and where it was found.
     #[error("invalid escape sequence `\\{0}`")]
     InvalidEscapeSequence(char, Span),
 
+    /// A string's Unicode escape whose braces hold no valid character code,
+    /// and where it was found.
     #[error("invalid unicode escape sequence")]
     InvalidUnicodeEscape(Span),
 
+    /// A literal the lexer could not read, and its span; raised today only for
+    /// an `r` and `#`s with no `"` after them, a raw string's broken start.
     #[error("invalid numeric literal")]
     InvalidNumberLiteral(Span),
 
+    /// A character at which no token could be read, and its span.
     #[error("unexpected character `{0}`")]
     UnexpectedCharacter(char, Span),
 }
 
 impl LexError {
+    /// The span the error points at.
     pub fn span(&self) -> Span {
         match self {
             LexError::UnterminatedString(s) => *s,
diff --git a/crates/nova-lexer/src/lib.rs b/crates/nova-lexer/src/lib.rs
index 31875384..0c35e343 100644
--- a/crates/nova-lexer/src/lib.rs
+++ b/crates/nova-lexer/src/lib.rs
@@ -25,6 +25,8 @@
 
 // No `unsafe` in this crate (docs/security/unsafe.md).
 #![forbid(unsafe_code)]
+// Every public item has a doc comment (ADR 0070).
+#![deny(missing_docs)]
 
 mod dump;
 mod error;
@@ -72,6 +74,7 @@ pub fn lex_with_comments(source: &str, file: FileId) -> (Tokens, Vec<Comment>, V
 /// A comment the lexer skipped.
 #[derive(Clone, Copy, Debug, PartialEq, Eq)]
 pub struct Comment {
+    /// Whether it is a line or a block comment.
     pub kind: CommentKind,
     /// From `//` to the end of its line, without the line break or a `\r`
     /// before it; or from `/*` through `*/`.
@@ -114,6 +117,7 @@ pub struct Lexer<'src> {
 }
 
 impl<'src> Lexer<'src> {
+    /// A lexer at the start of `source`, the text of the file `file`.
     pub fn new(source: &'src str, file: FileId) -> Self {
         Self {
             source,
@@ -125,6 +129,8 @@ impl<'src> Lexer<'src> {
         }
     }
 
+    /// Lex the rest of the source: its tokens in order, `Token::Eof` last, and
+    /// every error met, none of which stops it.
     pub fn tokenize(&mut self) -> (Vec<Spanned<Token>>, Vec<LexError>) {
         let mut tokens = Vec::new();
         let mut errors = Vec::new();
diff --git a/crates/nova-lexer/src/token.rs b/crates/nova-lexer/src/token.rs
index cacdeebe..a4554de3 100644
--- a/crates/nova-lexer/src/token.rs
+++ b/crates/nova-lexer/src/token.rs
@@ -4,98 +4,181 @@
 #[derive(Debug, Clone, PartialEq)]
 pub enum Token {
     // --- Keywords ---
+    /// The keyword `let`.
     Let,
+    /// The keyword `mut`.
     Mut,
+    /// The keyword `const`.
     Const,
+    /// The keyword `fn`.
     Fn,
+    /// The keyword `return`.
     Return,
+    /// The keyword `if`.
     If,
+    /// The keyword `else`.
     Else,
+    /// The keyword `while`.
     While,
+    /// The keyword `for`.
     For,
+    /// The keyword `in`.
     In,
+    /// The keyword `break`.
     Break,
+    /// The keyword `continue`.
     Continue,
+    /// The keyword `match`.
     Match,
+    /// The keyword `type`.
     Type,
+    /// The keyword `record`.
     Record,
+    /// The keyword `trait`.
     Trait,
+    /// The keyword `impl`.
     Impl,
+    /// The keyword `import`.
     Import,
+    /// The keyword `module`.
     Module,
+    /// The keyword `pub`.
     Pub,
+    /// The keyword `async`.
     Async,
+    /// The keyword `await`.
     Await,
+    /// The keyword `extern`.
     Extern,
+    /// The keyword `unsafe`.
     Unsafe,
+    /// The keyword `true`.
     True,
+    /// The keyword `false`.
     False,
+    /// The keyword `as`.
     As,
+    /// The keyword `is`.
     Is,
+    /// The keyword `where`.
     Where,
+    /// The keyword `with`.
     With,
+    /// The keyword `self`.
     SelfLower,
+    /// The keyword `Self`.
     SelfUpper,
 
     // --- Punctuation ---
+    /// The token `(`.
     LParen,
+    /// The token `)`.
     RParen,
+    /// The token `[`.
     LBracket,
+    /// The token `]`.
     RBracket,
+    /// The token `{`.
     LBrace,
+    /// The token `}`, where it closes no `${…}` hole.
     RBrace,
+    /// The token `,`.
     Comma,
+    /// The token `;`.
     Semicolon,
+    /// The token `:`.
     Colon,
+    /// The token `::`.
     ColonColon,
+    /// The token `->`.
     Arrow,
+    /// The token `=>`.
     FatArrow,
+    /// The token `.`.
     Dot,
+    /// The token `..`.
     DotDot,
+    /// The token `..=`.
     DotDotEq,
+    /// The token `@`.
     At,
+    /// The token `?`.
     Question,
 
     // Comparison / assignment
+    /// The token `=`.
     Eq,
+    /// The token `==`.
     EqEq,
+    /// The token `!=`.
     BangEq,
+    /// The token `<`.
     Lt,
+    /// The token `<=`.
     LtEq,
+    /// The token `>`.
     Gt,
+    /// The token `>=`.
     GtEq,
+    /// The token `&&`.
     AmpAmp,
+    /// The token `||`.
     PipePipe,
+    /// The token `!`.
     Bang,
 
     // Arithmetic
+    /// The token `+`.
     Plus,
+    /// The token `-`.
     Minus,
+    /// The token `*`.
     Star,
+    /// The token `/`.
     Slash,
+    /// The token `%`.
     Percent,
+    /// The token `+=`.
     PlusEq,
+    /// The token `-=`.
     MinusEq,
+    /// The token `*=`.
     StarEq,
+    /// The token `/=`.
     SlashEq,
+    /// The token `%=`.
     PercentEq,
 
     // Bitwise
+    /// The token `&`.
     Amp,
+    /// The token `|`.
     Pipe,
+    /// The token `^`.
     Caret,
+    /// The token `~`.
     Tilde,
+    /// The token `<<`.
     LtLt,
+    /// The token `>>`.
     GtGt,
+    /// The token `&=`.
     AmpEq,
+    /// The token `|=`.
     PipeEq,
+    /// The token `^=`.
     CaretEq,
+    /// The token `<<=`.
     LtLtEq,
+    /// The token `>>=`.
     GtGtEq,
 
     // --- Literals ---
+    /// An integer literal, decimal, `0x` hex, `0o` octal or `0b` binary, `_`s allowed: its value.
     Int(i64),
+    /// A float literal, with a fraction or an exponent, `_`s allowed: its value.
     Float(f64),
+    /// A char literal: its character, with any escape read.
     Char(char),
 
     // --- String tokens (state machine output) ---
@@ -113,11 +196,13 @@ pub enum Token {
     RawStr(String),
 
     // --- Identifiers / comments ---
+    /// An identifier: its text.
     Ident(String),
     /// `/// doc comment text` (without the leading `///`).
     DocComment(String),
 
     // --- End of file ---
+    /// The end of the file: the last token, always present.
     Eof,
 }
 
````

- [ ] **Step 3: The green.** The checks (Conventions), with this step's
  labels and prefix `5`, then, each a command of its own:

  ```sh
  cleantmp; dfchk "Task 5 Step 3, before security"
  S --test security > "$P/exec67/t5-security.txt" 2>&1; echo "exit $?"; grep '^test result' "$P/exec67/t5-security.txt"
  ```

  Expected: `exit 0` and `0` from the check (`nova-lexer`'s `deny` now holding,
  no gap left); `cargo fmt` `exit 0`; both Clippy
  commands `exit 0` and `0`; `diffrule: 20 .rs files differ outside
  crates/nova-cli/tests/security.rs; comment lines +579 -0; attributes
  added 12` and `diffrule: ok 20 files`; the lock `b21f30d1...`; `0`; then
  `exit 0` and `test result: ok. 20 passed; 0 failed; 0 ignored; 0
  measured; 0 filtered out; finished in ...`, as the split's at `29fdf378`
  (`$P/split67/runs/t5-docs/`). Its docs: 101 lines added (ADR 0070 §4), all `///`. The replay printed each line as here, Steps 1 to 3 (2026-12-20): both Clippy commands 6.86 and 1.65 s, `security` 1.18 s, 16,568 MiB at each reading; its commit `f61d30f0`, Step 4's `git diff --stat` empty. Any other output: stop, record
  it in the ledger, and ask the main session before going on; a test
  failing outside the task's blocks is decision 33's. Then `cleantmp`.
- [ ] **Step 4: Commit.** The message:

```sh
cat > "$P/exec67/msg-67-t5.txt" <<'EOF'
docs: nova-lexer's public items

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  Then `git add -A`; `git status --short` lists 4 `M`; `git commit -F
  "$P/exec67/msg-67-t5.txt"`; `git diff --stat 29fdf378 HEAD -- .
  ':(exclude)docs/superpowers'` prints nothing.

### Task 6: The resolver's, the type checker's and the parser's public items

**Files:** one block, `t6-docs`: 16, 45 and 9: the parser's 11 fields, 4 variants and a method; the resolver's 37 fields, 6 variants and 2 methods; the type checker's 6 fields, 2 variants and `MemberKind`, each crate's root with its attribute and comment; `crates/nova-parser/src/error.rs` +28 -4; `crates/nova-parser/src/lib.rs` +3; `crates/nova-resolver/src/index.rs` +13; `crates/nova-resolver/src/lib.rs` +54 -6; `crates/nova-typeck/src/lib.rs` +11 (`crates/nova-cli/tests/security.rs` +1 -4, `nova-parser` and `nova-resolver` and `nova-typeck` off `NOT_YET`, 7 left on it). No code but the attributes and decision 14's layout.

- [ ] **Step 1: The red** (decision 22). Each crate's root given its attribute alone, its
  `cargo check` failing, the root restored, one command:

  ```sh
  bash "$P/exec67/docsred.sh" t6 nova-parser nova-resolver nova-typeck
  ```

  Expected, as the split's at the block's parent (`$P/split67/runs/t6-docs/`, `$P/split67/runs/per-crate-reds.txt`):

  ```
  docsred: nova-parser: +2 -0 in crates/nova-parser/src/lib.rs
  <the disk check's line>
  docsred: nova-parser: exit 101; missing documentation, total: 16
  error: could not compile `nova-parser` (lib) due to 16 previous errors
  docsred: status after restore: []
  docsred: nova-resolver: +2 -0 in crates/nova-resolver/src/lib.rs
  <the disk check's line>
  docsred: nova-resolver: exit 101; missing documentation, total: 45
  error: could not compile `nova-resolver` (lib) due to 45 previous errors
  docsred: status after restore: []
  docsred: nova-typeck: +2 -0 in crates/nova-typeck/src/lib.rs
  <the disk check's line>
  docsred: nova-typeck: exit 101; missing documentation, total: 9
  error: could not compile `nova-typeck` (lib) due to 9 previous errors
  docsred: status after restore: []
  ```

  each count spec §2.2's for the crate, each disk reading at least 6,451
  MiB. Any other output: stop, record it in the ledger, and ask the main
  session before going on.
- [ ] **Step 2: The block.** `patch_block t6-docs` (the block below), then
  `git status --short`. Expected: nothing from `patch_block`; 6 ` M` lines,
  the files above.

<!-- patch t6-docs -->
````diff
diff --git a/crates/nova-cli/tests/security.rs b/crates/nova-cli/tests/security.rs
index 5b0dde6a..e23a7f5c 100644
--- a/crates/nova-cli/tests/security.rs
+++ b/crates/nova-cli/tests/security.rs
@@ -925,17 +925,14 @@ fn every_unsafe_is_in_the_inventory() {
 /// its docs, and leaves this list in the same commit (spec
 /// `docs/superpowers/specs/2026-12-19-phase-6-7a-missing-docs-design.md`
 /// §3.5, §7).
-const NOT_YET: [&str; 10] = [
+const NOT_YET: [&str; 7] = [
     "nova-diagnostics",
     "nova-driver",
     "nova-fmt",
     "nova-index",
-    "nova-parser",
     "nova-playground",
     "nova-pm",
-    "nova-resolver",
     "nova-runtime",
-    "nova-typeck",
 ];
 
 /// What in the file `rel` (text `src`), outside its test code, names
diff --git a/crates/nova-parser/src/error.rs b/crates/nova-parser/src/error.rs
index 8159f659..bd027810 100644
--- a/crates/nova-parser/src/error.rs
+++ b/crates/nova-parser/src/error.rs
@@ -6,38 +6,62 @@ use thiserror::Error;
 /// A parse error with source location.
 #[derive(Debug, Clone, Error)]
 pub enum ParseError {
+    /// A token the grammar does not allow where it stands.
     #[error("expected {expected}, found {found}")]
     Expected {
+        /// What the grammar allows there.
         expected: String,
+        /// The description of the token found.
         found: String,
+        /// The span of the token found.
         span: Span,
     },
 
+    /// The file ended inside a string literal.
     #[error("unexpected end of file")]
-    UnexpectedEof { span: Span },
+    UnexpectedEof {
+        /// The span of the end of the file.
+        span: Span,
+    },
 
+    /// A comparison operator after a comparison, as in `a < b < c`.
     #[error("chained comparison operators are not allowed (use parentheses)")]
-    ChainedComparison { span: Span },
+    ChainedComparison {
+        /// The span of the second operator.
+        span: Span,
+    },
 
+    /// An error whose message is given in full.
     #[error("{message}")]
-    Custom { message: String, span: Span },
+    Custom {
+        /// The message.
+        message: String,
+        /// The span the error points at.
+        span: Span,
+    },
 
     /// More than [`MAX_DEPTH`](crate::MAX_DEPTH) levels of nesting, at the
     /// token where the limit was crossed: P0002 (spec
     /// `docs/superpowers/specs/2026-10-30-phase-5-1-the-lexer-the-parser-and-the-ast-design.md`
     /// §4.4). The parser stops there, so it is the file's last error.
     #[error("this is nested too deeply (more than {} levels)", crate::MAX_DEPTH)]
-    TooDeep { span: Span },
+    TooDeep {
+        /// The span of the token where the limit was crossed.
+        span: Span,
+    },
 
     /// `error`, with a note that says why it may have come about.
     #[error("{error}")]
     Noted {
+        /// The error the note goes with.
         error: Box<ParseError>,
+        /// Why the error may have come about.
         note: String,
     },
 }
 
 impl ParseError {
+    /// The span the error points at; a noted error's is its inner error's.
     pub fn span(&self) -> Span {
         match self {
             ParseError::Expected { span, .. } => *span,
diff --git a/crates/nova-parser/src/lib.rs b/crates/nova-parser/src/lib.rs
index 5abd5c1c..46f9beb6 100644
--- a/crates/nova-parser/src/lib.rs
+++ b/crates/nova-parser/src/lib.rs
@@ -23,6 +23,8 @@
 
 // No `unsafe` in this crate (docs/security/unsafe.md).
 #![forbid(unsafe_code)]
+// Every public item has a doc comment (ADR 0070).
+#![deny(missing_docs)]
 
 mod dump;
 mod error;
@@ -55,6 +57,7 @@ pub fn parse(tokens: &Tokens, file: FileId) -> (Option<File>, Vec<ParseError>) {
 pub struct Parsed {
     /// The file, with every item that parsed.
     pub file: File,
+    /// Every parse error, in the order found.
     pub errors: Vec<ParseError>,
     /// The names of the top-level items dropped after their names were
     /// read: `fn f(x: Int {` drops `f`.
diff --git a/crates/nova-resolver/src/index.rs b/crates/nova-resolver/src/index.rs
index ef20c97e..0add705b 100644
--- a/crates/nova-resolver/src/index.rs
+++ b/crates/nova-resolver/src/index.rs
@@ -13,7 +13,9 @@ use crate::{Builtin, DefId, DefKind, Definitions, ModuleId};
 /// Whether an occurrence declares its target or uses it.
 #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
 pub enum Role {
+    /// The occurrence declares its target.
     Declaration,
+    /// The occurrence uses its target.
     Use,
 }
 
@@ -23,7 +25,9 @@ pub enum Target {
     /// A function, extern function, const, record, sum type, trait, impl
     /// method or associated type.
     Def(DefId),
+    /// A variant: its sum type, and its index among the sum type's variants.
     Variant(DefId, u32),
+    /// A record's field: the record, and the field's index among its fields.
     Field(DefId, u32),
     /// A trait's method, by its index in the checker's list of the trait's
     /// methods.
@@ -32,7 +36,9 @@ pub enum Target {
     Local(Span),
     /// A type parameter, named by its declaration's span.
     TypeParam(Span),
+    /// A module.
     Module(ModuleId),
+    /// A compiler builtin.
     Builtin(Builtin),
     /// An array's `len`.
     BuiltinMethod(&'static str),
@@ -43,7 +49,9 @@ pub enum Target {
 /// How a local was declared, for semantic tokens (spec 3.4b §7.2).
 #[derive(Debug, Clone, Copy, PartialEq, Eq)]
 pub struct LocalFlags {
+    /// Whether the local is a parameter.
     pub parameter: bool,
+    /// Whether the local is declared `mut`.
     pub mutable: bool,
 }
 
@@ -52,7 +60,9 @@ pub struct LocalFlags {
 pub struct Occurrence {
     /// The name's own token, not the expression around it.
     pub span: Span,
+    /// Whether the name declares its target or uses it.
     pub role: Role,
+    /// What the name means.
     pub target: Target,
     /// A shorthand field `{ x }`, which is a field and a value at once.
     pub shorthand: bool,
@@ -61,6 +71,7 @@ pub struct Occurrence {
 /// Every name an analysis resolved (spec §3.1).
 #[derive(Debug, Clone, Default)]
 pub struct Index {
+    /// Every occurrence recorded, each once, in recording order.
     pub occurrences: Vec<Occurrence>,
     /// Each impl method that implements a trait's method.
     pub implements: Vec<(DefId, (DefId, u32))>,
@@ -93,6 +104,7 @@ impl Index {
         }
     }
 
+    /// Whether this occurrence is recorded.
     pub fn has(&self, span: Span, role: Role, target: Target) -> bool {
         self.seen.contains(&(span, role, target))
     }
@@ -142,6 +154,7 @@ impl Index {
             .collect()
     }
 
+    /// The first occurrence recorded that declares `target`, if any.
     pub fn declaration(&self, target: &Target) -> Option<&Occurrence> {
         self.occurrences
             .iter()
diff --git a/crates/nova-resolver/src/lib.rs b/crates/nova-resolver/src/lib.rs
index e2e1ff67..9ef1cbac 100644
--- a/crates/nova-resolver/src/lib.rs
+++ b/crates/nova-resolver/src/lib.rs
@@ -13,6 +13,8 @@
 
 // No `unsafe` in this crate (docs/security/unsafe.md).
 #![forbid(unsafe_code)]
+// Every public item has a doc comment (ADR 0070).
+#![deny(missing_docs)]
 
 use indexmap::IndexMap;
 use nova_ast::item::{AttrArg, Attribute, ExternItem, Import, ImportKind, TypeDef};
@@ -1469,33 +1471,59 @@ pub const RESERVED_TYPE_NAMES: [&str; 7] =
 #[derive(Debug, Clone)]
 pub enum DefKind {
     /// A function; the payload is the index of the item in `File::items`.
-    Fn { item_index: usize },
+    Fn {
+        /// The function's index in `File::items`.
+        item_index: usize,
+    },
     /// A sum type declaration with its variants.
     Sum {
+        /// The sum type's index in `File::items`.
         item_index: usize,
+        /// Its variants, in declaration order.
         variants: Vec<VariantDef>,
     },
     /// A record (struct) declaration.
-    Record { item_index: usize },
+    Record {
+        /// The record's index in `File::items`.
+        item_index: usize,
+    },
     /// A constant; payload is the item index.
-    Const { item_index: usize },
+    Const {
+        /// The constant's index in `File::items`.
+        item_index: usize,
+    },
     /// A trait declaration.
-    Trait { item_index: usize },
+    Trait {
+        /// The trait's index in `File::items`.
+        item_index: usize,
+    },
     /// A method: an `ast::Function` living inside an impl block, or a
     /// trait's default-method body. `method_index` selects it within the
     /// owner (impl `functions`, or the trait's provided items).
     Method {
+        /// The index in `File::items` of the impl or trait that holds it.
         item_index: usize,
+        /// Its index within the owner: the impl's `functions`, or the trait's
+        /// provided items.
         method_index: usize,
+        /// Whether it is an impl's method or a trait's default method.
         owner: MethodOwner,
     },
     /// An `extern` function declaration (a C-ABI import, no Nova body).
     /// `fn_index` selects the declaration within the extern block's `items`.
-    ExternFn { item_index: usize, fn_index: usize },
+    ExternFn {
+        /// The `extern` block's index in `File::items`.
+        item_index: usize,
+        /// The declaration's index in the block's `items`.
+        fn_index: usize,
+    },
     /// An associated type declared in a trait (`type Item`). Carries its
     /// owning trait so a projection can be checked against the right trait
     /// without a separate lookup table.
-    AssocType { trait_def: DefId },
+    AssocType {
+        /// The trait that declares it.
+        trait_def: DefId,
+    },
 }
 
 /// Where a [`DefKind::Method`] lives.
@@ -1511,7 +1539,9 @@ pub enum MethodOwner {
 /// One variant of a sum type.
 #[derive(Debug, Clone)]
 pub struct VariantDef {
+    /// The variant's name.
     pub name: String,
+    /// The span of its name.
     pub span: Span,
     /// Number of payload fields (types live in the AST, indexed by the parent).
     pub arity: usize,
@@ -1520,8 +1550,11 @@ pub struct VariantDef {
 /// A single top-level definition.
 #[derive(Debug, Clone)]
 pub struct Def {
+    /// The definition's name.
     pub name: String,
+    /// The span of its name.
     pub span: Span,
+    /// What kind of definition it is.
     pub kind: DefKind,
 }
 
@@ -1744,8 +1777,11 @@ impl Definitions {
 /// §4.2).
 #[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
 pub struct Exported {
+    /// The value it names, if any: a definition, a variant or a builtin.
     pub value: Option<Res>,
+    /// The type it names, if any.
     pub ty: Option<DefId>,
+    /// The trait it names, if any.
     pub trait_def: Option<DefId>,
 }
 
@@ -1834,6 +1870,7 @@ pub struct ModuleSource<'a> {
     /// A label for the module. Messages print an import as written, so the
     /// label is never a lookup key.
     pub name: String,
+    /// The module's parsed file.
     pub file: &'a File,
     /// What each import names, by its first segment. An import missing here
     /// is "cannot find module".
@@ -2010,8 +2047,11 @@ fn push_def(defs: &mut Vec<Def>, def: Def) -> DefId {
 /// silently disagree between the two only if this order never does either.
 #[derive(Debug, Clone)]
 pub struct TestFn {
+    /// The test function's definition.
     pub def_id: DefId,
+    /// The test function's name.
     pub name: String,
+    /// Whether it is `@test(should_panic)`, so that it passes only by panicking.
     pub should_panic: bool,
 }
 
@@ -2022,9 +2062,13 @@ pub struct TestFn {
 /// `item_index`es index into it.
 #[derive(Debug)]
 pub struct ResolveResult {
+    /// The file's namespaces, over the merged file's items.
     pub definitions: Definitions,
+    /// The merged file: the input and the implicit std modules.
     pub file: File,
+    /// The resolver's diagnostics.
     pub diagnostics: Vec<Diagnostic>,
+    /// The well-formed `@test` functions, in source order.
     pub tests: Vec<TestFn>,
 }
 
@@ -2033,9 +2077,13 @@ pub struct ResolveResult {
 /// file's `item_index`es are what `Definitions` refers to, so downstream
 /// stages consume both together.
 pub struct ProgramResolution {
+    /// The merged file: every module's items, the std modules' last.
     pub file: File,
+    /// The program's namespaces, over the merged file's items.
     pub definitions: Definitions,
+    /// The resolver's diagnostics.
     pub diagnostics: Vec<Diagnostic>,
+    /// The well-formed `@test` functions, in source order.
     pub tests: Vec<TestFn>,
     /// The occurrences of import items, for the language server's index
     /// (spec 3.4a §3.3). Always filled; the driver merges them only when
diff --git a/crates/nova-typeck/src/lib.rs b/crates/nova-typeck/src/lib.rs
index f370aaf8..0fb86358 100644
--- a/crates/nova-typeck/src/lib.rs
+++ b/crates/nova-typeck/src/lib.rs
@@ -15,6 +15,8 @@
 
 // No `unsafe` in this crate (docs/security/unsafe.md).
 #![forbid(unsafe_code)]
+// Every public item has a doc comment (ADR 0070).
+#![deny(missing_docs)]
 
 mod check;
 pub mod dump;
@@ -35,6 +37,7 @@ pub struct CheckResult {
     /// The typed module. Partially populated when errors were reported;
     /// only meaningful for codegen when `diagnostics` has no errors.
     pub module: nova_hir::Module,
+    /// The checker's diagnostics.
     pub diagnostics: Vec<nova_diagnostics::Diagnostic>,
     /// What the probe found: empty unless [`check_with`] was given one.
     pub probe: ProbeResult,
@@ -46,13 +49,16 @@ pub struct CheckResult {
 /// `docs/superpowers/specs/2026-10-08-phase-3-2-lsp-core-design.md` §4.1).
 #[derive(Debug, Clone, Copy, PartialEq, Eq)]
 pub struct ProbePoint {
+    /// The file the offset is in.
     pub file: nova_diagnostics::FileId,
+    /// A byte offset in `file`.
     pub offset: u32,
 }
 
 /// What [`check_with`] does beyond checking.
 #[derive(Debug, Clone, Copy, Default)]
 pub struct CheckOptions<'a> {
+    /// Where the language server's probe looks; `None` for no probe.
     pub probe: Option<ProbePoint>,
     /// Record the language server's index (spec
     /// `docs/superpowers/specs/2026-10-10-phase-3-4a-navigation-design.md`
@@ -80,16 +86,21 @@ pub struct ProbeResult {
 /// A field or method completion can offer after `.`.
 #[derive(Debug, Clone, PartialEq, Eq)]
 pub struct Member {
+    /// The field's or method's name.
     pub name: String,
+    /// Whether it is a field or a method.
     pub kind: MemberKind,
     /// Where it is declared: a field's type, or a method's name, from which
     /// the server reads the signature. `None` for a built-in method.
     pub decl: Option<nova_diagnostics::Span>,
 }
 
+/// Whether a member is a field or a method.
 #[derive(Debug, Clone, Copy, PartialEq, Eq)]
 pub enum MemberKind {
+    /// A field.
     Field,
+    /// A method.
     Method,
 }
 
````

- [ ] **Step 3: The green.** The checks (Conventions), with this step's
  labels and prefix `6`, then, each a command of its own:

  ```sh
  cleantmp; dfchk "Task 6 Step 3, before security"
  S --test security > "$P/exec67/t6-security.txt" 2>&1; echo "exit $?"; grep '^test result' "$P/exec67/t6-security.txt"
  ```

  Expected: `exit 0` and `0` from the check (the `deny`s of `nova-parser`, `nova-resolver` and `nova-typeck` now holding,
  no gap left); `cargo fmt` `exit 0`; both Clippy
  commands `exit 0` and `0`; `diffrule: 25 .rs files differ outside
  crates/nova-cli/tests/security.rs; comment lines +653 -0; attributes
  added 15` and `diffrule: ok 25 files`; the lock `b21f30d1...`; `0`; then
  `exit 0` and `test result: ok. 20 passed; 0 failed; 0 ignored; 0
  measured; 0 filtered out; finished in ...`, as the split's at `d18103fb`
  (`$P/split67/runs/t6-docs/`). Its docs: 29, 65 and 9 lines added (ADR 0070 §4), 16, 46 and 9 of them `///`, the rest the layout below; four parser and six resolver variants' fields laid one per line (decision 14). The replay printed each line as here, Steps 1 to 3 (2026-12-20): both Clippy commands 5.69 and 1.68 s, `security` 1.20 s, 16,568 MiB at each reading; its commit `ed388cde`, Step 4's `git diff --stat` empty. Any other output: stop, record
  it in the ledger, and ask the main session before going on; a test
  failing outside the task's blocks is decision 33's. Then `cleantmp`.
- [ ] **Step 4: Commit.** The message:

```sh
cat > "$P/exec67/msg-67-t6.txt" <<'EOF'
docs: the resolver's, the type checker's and the parser's public items

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  Then `git add -A`; `git status --short` lists 6 `M`; `git commit -F
  "$P/exec67/msg-67-t6.txt"`; `git diff --stat d18103fb HEAD -- .
  ':(exclude)docs/superpowers'` prints nothing.

### Task 7: The diagnostics', the driver's and the formatter's public items

**Files:** one block, `t7-docs`: 36, 8 and 6: the diagnostics' 17 fields, 4 variants, 9 methods and 6 associated functions; the driver's 8 fields; the formatter's 4 fields and 2 variants, each crate's root with its attribute and comment; `crates/nova-diagnostics/src/files.rs` +3; `crates/nova-diagnostics/src/lib.rs` +35; `crates/nova-driver/src/analyze.rs` +6; `crates/nova-driver/src/lib.rs` +3; `crates/nova-driver/src/program.rs` +2; `crates/nova-fmt/src/lib.rs` +2; `crates/nova-fmt/src/organize.rs` +7 (`crates/nova-cli/tests/security.rs` +1 -9, `nova-diagnostics` and `nova-driver` and `nova-fmt` off `NOT_YET`, 4 left on it). No code but the attributes and decision 14's layout.

- [ ] **Step 1: The red** (decision 22). Each crate's root given its attribute alone, its
  `cargo check` failing, the root restored, one command:

  ```sh
  bash "$P/exec67/docsred.sh" t7 nova-diagnostics nova-driver nova-fmt
  ```

  Expected, as the split's at the block's parent (`$P/split67/runs/t7-docs/`, `$P/split67/runs/per-crate-reds.txt`):

  ```
  docsred: nova-diagnostics: +2 -0 in crates/nova-diagnostics/src/lib.rs
  <the disk check's line>
  docsred: nova-diagnostics: exit 101; missing documentation, total: 36
  error: could not compile `nova-diagnostics` (lib) due to 36 previous errors
  docsred: status after restore: []
  docsred: nova-driver: +2 -0 in crates/nova-driver/src/lib.rs
  <the disk check's line>
  docsred: nova-driver: exit 101; missing documentation, total: 8
  error: could not compile `nova-driver` (lib) due to 8 previous errors
  docsred: status after restore: []
  docsred: nova-fmt: +2 -0 in crates/nova-fmt/src/lib.rs
  <the disk check's line>
  docsred: nova-fmt: exit 101; missing documentation, total: 6
  error: could not compile `nova-fmt` (lib) due to 6 previous errors
  docsred: status after restore: []
  ```

  each count spec §2.2's for the crate, each disk reading at least 6,451
  MiB. Any other output: stop, record it in the ledger, and ask the main
  session before going on.
- [ ] **Step 2: The block.** `patch_block t7-docs` (the block below), then
  `git status --short`. Expected: nothing from `patch_block`; 8 ` M` lines,
  the files above.

<!-- patch t7-docs -->
````diff
diff --git a/crates/nova-cli/tests/security.rs b/crates/nova-cli/tests/security.rs
index e23a7f5c..9ce52e2e 100644
--- a/crates/nova-cli/tests/security.rs
+++ b/crates/nova-cli/tests/security.rs
@@ -925,15 +925,7 @@ fn every_unsafe_is_in_the_inventory() {
 /// its docs, and leaves this list in the same commit (spec
 /// `docs/superpowers/specs/2026-12-19-phase-6-7a-missing-docs-design.md`
 /// §3.5, §7).
-const NOT_YET: [&str; 7] = [
-    "nova-diagnostics",
-    "nova-driver",
-    "nova-fmt",
-    "nova-index",
-    "nova-playground",
-    "nova-pm",
-    "nova-runtime",
-];
+const NOT_YET: [&str; 4] = ["nova-index", "nova-playground", "nova-pm", "nova-runtime"];
 
 /// What in the file `rel` (text `src`), outside its test code, names
 /// `missing_docs` or slips past it, each as `rel:line: what`: a level,
diff --git a/crates/nova-diagnostics/src/files.rs b/crates/nova-diagnostics/src/files.rs
index 5bb529d1..7ce3fa4b 100644
--- a/crates/nova-diagnostics/src/files.rs
+++ b/crates/nova-diagnostics/src/files.rs
@@ -40,6 +40,7 @@ impl SourceFile {
 }
 
 impl FileDb {
+    /// An empty database.
     pub fn new() -> Self {
         Self::default()
     }
@@ -54,10 +55,12 @@ impl FileDb {
         id
     }
 
+    /// The text of file `id`; `None` for an id this database did not make.
     pub fn get_source(&self, id: FileId) -> Option<&str> {
         self.files.get(id.0 as usize).map(|f| f.source.as_str())
     }
 
+    /// The name file `id` was added under; `None` for an id this database did not make.
     pub fn get_name(&self, id: FileId) -> Option<&str> {
         self.files.get(id.0 as usize).map(|f| f.name.as_str())
     }
diff --git a/crates/nova-diagnostics/src/lib.rs b/crates/nova-diagnostics/src/lib.rs
index bf97a516..80c1b8a7 100644
--- a/crates/nova-diagnostics/src/lib.rs
+++ b/crates/nova-diagnostics/src/lib.rs
@@ -6,6 +6,8 @@
 
 // No `unsafe` in this crate (docs/security/unsafe.md).
 #![forbid(unsafe_code)]
+// Every public item has a doc comment (ADR 0070).
+#![deny(missing_docs)]
 
 pub mod files;
 pub mod line_index;
@@ -21,12 +23,16 @@ pub use line_index::LineIndex;
 /// Uses `u32` offsets to keep `Spanned<T>` structs compact.
 #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
 pub struct Span {
+    /// The offset of the span's first byte.
     pub start: u32,
+    /// The offset just past its last byte.
     pub end: u32,
+    /// The file it lies in.
     pub file: FileId,
 }
 
 impl Span {
+    /// The span from byte `start` up to byte `end`, not included, in `file`.
     pub fn new(start: u32, end: u32, file: FileId) -> Self {
         Self { start, end, file }
     }
@@ -53,6 +59,7 @@ impl Span {
         }
     }
 
+    /// The span's offsets as a range, to slice the file's text with.
     pub fn as_range(self) -> std::ops::Range<usize> {
         self.start as usize..self.end as usize
     }
@@ -61,15 +68,19 @@ impl Span {
 /// A value paired with the source span it came from.
 #[derive(Debug, Clone)]
 pub struct Spanned<T> {
+    /// The value.
     pub value: T,
+    /// The span it came from.
     pub span: Span,
 }
 
 impl<T> Spanned<T> {
+    /// Pair `value` with `span`.
     pub fn new(value: T, span: Span) -> Self {
         Self { value, span }
     }
 
+    /// Map the value with `f`, keeping its span.
     pub fn map<U>(self, f: impl FnOnce(T) -> U) -> Spanned<U> {
         Spanned {
             value: f(self.value),
@@ -81,9 +92,13 @@ impl<T> Spanned<T> {
 /// Severity level of a diagnostic.
 #[derive(Debug, Clone, Copy, PartialEq, Eq)]
 pub enum Severity {
+    /// An error.
     Error,
+    /// A warning.
     Warning,
+    /// A note.
     Note,
+    /// A help message.
     Help,
 }
 
@@ -93,10 +108,15 @@ pub enum Severity {
 /// source span, and an optional suggestion.
 #[derive(Debug, Clone)]
 pub struct Diagnostic {
+    /// How severe it is.
     pub severity: Severity,
+    /// Its code, such as `E0042`.
     pub code: String,
+    /// Its title.
     pub message: String,
+    /// The source locations it labels, in the order added.
     pub labels: Vec<Label>,
+    /// Its notes, in the order added.
     pub notes: Vec<String>,
     /// Suggested changes, shown as `help:` lines and offered as quick
     /// fixes (spec 3.4b §3).
@@ -106,8 +126,11 @@ pub struct Diagnostic {
 /// A labelled source location within a diagnostic.
 #[derive(Debug, Clone)]
 pub struct Label {
+    /// The location it labels.
     pub span: Span,
+    /// The text shown at the location.
     pub message: String,
+    /// Whether it marks the diagnostic's own place (primary) or a related one.
     pub primary: bool,
 }
 /// A suggested change: a title, and the text edits that make it (spec
@@ -115,14 +138,18 @@ pub struct Label {
 /// §3.1). A span carries its file, so one fix may edit several files.
 #[derive(Debug, Clone, PartialEq, Eq)]
 pub struct Fix {
+    /// What the fix does, as its `help:` line and quick fix name it.
     pub title: String,
+    /// The text edits that make it.
     pub edits: Vec<Edit>,
 }
 
 /// Replace `span`'s text with `text`. An empty span inserts.
 #[derive(Debug, Clone, PartialEq, Eq)]
 pub struct Edit {
+    /// The text replaced; an empty span inserts.
     pub span: Span,
+    /// The text put in its place.
     pub text: String,
 }
 
@@ -145,6 +172,7 @@ impl Edit {
 }
 
 impl Fix {
+    /// A fix titled `title` that makes `edits`.
     pub fn new(title: impl Into<String>, edits: Vec<Edit>) -> Fix {
         Fix {
             title: title.into(),
@@ -189,6 +217,7 @@ impl Fix {
 }
 
 impl Diagnostic {
+    /// An error with `code` and `message`, and no labels, notes or fixes yet.
     pub fn error(code: impl Into<String>, message: impl Into<String>) -> Self {
         Self {
             severity: Severity::Error,
@@ -200,6 +229,7 @@ impl Diagnostic {
         }
     }
 
+    /// A warning with `code` and `message`, and no labels, notes or fixes yet.
     pub fn warning(code: impl Into<String>, message: impl Into<String>) -> Self {
         Self {
             severity: Severity::Warning,
@@ -211,6 +241,7 @@ impl Diagnostic {
         }
     }
 
+    /// Add a label at `span`, primary or secondary as `primary` says.
     pub fn with_label(mut self, span: Span, message: impl Into<String>, primary: bool) -> Self {
         self.labels.push(Label {
             span,
@@ -220,19 +251,23 @@ impl Diagnostic {
         self
     }
 
+    /// Add a primary label at `span`.
     pub fn with_primary_label(self, span: Span, message: impl Into<String>) -> Self {
         self.with_label(span, message, true)
     }
 
+    /// Add a secondary label at `span`.
     pub fn with_secondary_label(self, span: Span, message: impl Into<String>) -> Self {
         self.with_label(span, message, false)
     }
 
+    /// Add a note.
     pub fn with_note(mut self, note: impl Into<String>) -> Self {
         self.notes.push(note.into());
         self
     }
 
+    /// Add a suggested fix.
     pub fn with_fix(mut self, fix: Fix) -> Self {
         self.fixes.push(fix);
         self
diff --git a/crates/nova-driver/src/analyze.rs b/crates/nova-driver/src/analyze.rs
index 9b42da3b..417212a7 100644
--- a/crates/nova-driver/src/analyze.rs
+++ b/crates/nova-driver/src/analyze.rs
@@ -63,7 +63,9 @@ pub struct Options {
 /// A place in one of the program's files.
 #[derive(Debug, Clone)]
 pub struct Probe {
+    /// The file's path.
     pub path: PathBuf,
+    /// A byte offset in the file.
     pub offset: u32,
 }
 
@@ -71,6 +73,7 @@ pub struct Probe {
 pub struct Analysis {
     /// Every file read, std included.
     pub db: FileDb,
+    /// The diagnostics found, without a registry package's warnings.
     pub diagnostics: Vec<Diagnostic>,
     /// The program's own modules, by the paths they were read from, in load
     /// order: `modules[i]` is `ModuleId(i)`.
@@ -83,6 +86,8 @@ pub struct Analysis {
     /// The root package's `nova.toml`, when the program has one
     /// ([`Program::manifest`]).
     pub manifest: Option<FileId>,
+    /// The resolver's namespaces; `None` when an error stopped the analysis
+    /// before resolution.
     pub definitions: Option<Definitions>,
     /// The merged AST the resolver built and the checker read: every
     /// module's items, std's last, which [`Definitions::module_of`] maps to
@@ -90,6 +95,7 @@ pub struct Analysis {
     pub file: Option<nova_ast::File>,
     /// The typed module, partial when errors were found.
     pub module: Option<nova_hir::Module>,
+    /// What the probe found: empty unless [`Options::probe`] was set.
     pub probe: ProbeResult,
     /// Every name the front end resolved, the resolver's imports merged
     /// in: `None` unless [`Options::index`].
diff --git a/crates/nova-driver/src/lib.rs b/crates/nova-driver/src/lib.rs
index 9f28ab7f..4d2cf66d 100644
--- a/crates/nova-driver/src/lib.rs
+++ b/crates/nova-driver/src/lib.rs
@@ -8,6 +8,8 @@
 
 // No `unsafe` in this crate (docs/security/unsafe.md).
 #![forbid(unsafe_code)]
+// Every public item has a doc comment (ADR 0070).
+#![deny(missing_docs)]
 
 mod analyze;
 mod link;
@@ -66,6 +68,7 @@ pub fn check_file(path: &Path) -> Result<Outcome<()>> {
 /// What [`check_program_counted`] rendered.
 #[derive(Debug, Clone, Copy, PartialEq, Eq)]
 pub struct Checked {
+    /// The errors shown.
     pub errors: usize,
     /// The warnings shown. A registry package's are not (spec 3.3b §5.4).
     pub warnings: usize,
diff --git a/crates/nova-driver/src/program.rs b/crates/nova-driver/src/program.rs
index 6d292037..72e9556a 100644
--- a/crates/nova-driver/src/program.rs
+++ b/crates/nova-driver/src/program.rs
@@ -50,7 +50,9 @@ pub enum RootKind {
 /// A file the loader starts from.
 #[derive(Debug, Clone)]
 pub struct Root {
+    /// The file's path.
     pub path: PathBuf,
+    /// Where the file is.
     pub kind: RootKind,
 }
 
diff --git a/crates/nova-fmt/src/lib.rs b/crates/nova-fmt/src/lib.rs
index a874a222..bb51fa21 100644
--- a/crates/nova-fmt/src/lib.rs
+++ b/crates/nova-fmt/src/lib.rs
@@ -3,6 +3,8 @@
 
 // No `unsafe` in this crate (docs/security/unsafe.md).
 #![forbid(unsafe_code)]
+// Every public item has a doc comment (ADR 0070).
+#![deny(missing_docs)]
 
 mod check;
 mod comments;
diff --git a/crates/nova-fmt/src/organize.rs b/crates/nova-fmt/src/organize.rs
index 706dc761..dfbc1a46 100644
--- a/crates/nova-fmt/src/organize.rs
+++ b/crates/nova-fmt/src/organize.rs
@@ -30,13 +30,17 @@ pub struct ImportView<'a> {
 /// Which group an import goes in (spec §6.2): dependencies first.
 #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
 pub enum Group {
+    /// An import of a module in another package, or of the package's own
+    /// library from `tests/`.
     Dependency,
+    /// An import of one of the project's own modules, or of a module not found.
     Module,
 }
 
 /// The caller's judgement of one import (spec §6.2, §6.4).
 #[derive(Clone, Debug, PartialEq, Eq)]
 pub struct Verdict {
+    /// The group it goes in.
     pub group: Group,
     /// A glob nothing in the file uses.
     pub unused_glob: bool,
@@ -47,8 +51,11 @@ pub struct Verdict {
 /// Replace bytes `start..end` of the text with `text`.
 #[derive(Clone, Debug, PartialEq, Eq)]
 pub struct TextEdit {
+    /// The offset of the first byte replaced.
     pub start: u32,
+    /// The offset just past the last byte replaced.
     pub end: u32,
+    /// The text put in their place.
     pub text: String,
 }
 
````

- [ ] **Step 3: The green.** The checks (Conventions), with this step's
  labels and prefix `7`, then, each a command of its own:

  ```sh
  cleantmp; dfchk "Task 7 Step 3, before security"
  S --test security > "$P/exec67/t7-security.txt" 2>&1; echo "exit $?"; grep '^test result' "$P/exec67/t7-security.txt"
  ```

  Expected: `exit 0` and `0` from the check (the `deny`s of `nova-diagnostics`, `nova-driver` and `nova-fmt` now holding,
  no gap left); `cargo fmt` `exit 0`; both Clippy
  commands `exit 0` and `0`; `diffrule: 32 .rs files differ outside
  crates/nova-cli/tests/security.rs; comment lines +708 -0; attributes
  added 18` and `diffrule: ok 32 files`; the lock `b21f30d1...`; `0`; then
  `exit 0` and `test result: ok. 20 passed; 0 failed; 0 ignored; 0
  measured; 0 filtered out; finished in ...`, as the split's at `71269a31`
  (`$P/split67/runs/t7-docs/`). Its docs: 36, 9 and 7 lines added (ADR 0070 §4), all `///`. The replay printed each line as here, Steps 1 to 3 (2026-12-20): both Clippy commands 6.81 and 1.66 s, `security` 1.20 s, 16,568 MiB at each reading; its commit `9781402c`, Step 4's `git diff --stat` empty. Any other output: stop, record
  it in the ledger, and ask the main session before going on; a test
  failing outside the task's blocks is decision 33's. Then `cleantmp`.
- [ ] **Step 4: Commit.** The message:

```sh
cat > "$P/exec67/msg-67-t7.txt" <<'EOF'
docs: the diagnostics', the driver's and the formatter's public items

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  Then `git add -A`; `git status --short` lists 8 `M`; `git commit -F
  "$P/exec67/msg-67-t7.txt"`; `git diff --stat 71269a31 HEAD -- .
  ':(exclude)docs/superpowers'` prints nothing.

### Task 8: The package manager's and the index's public items

**Files:** one block, `t8-docs`: 29 and 27: the package manager's 26 fields and 3 methods; the index's 17 fields, 3 variants, 2 methods, 2 associated functions, 2 functions and a struct, each crate's root with its attribute and comment; `crates/nova-index/src/credentials.rs` +1; `crates/nova-index/src/github.rs` +6; `crates/nova-index/src/lib.rs` +2; `crates/nova-index/src/line.rs` +7; `crates/nova-index/src/location.rs` +4; `crates/nova-index/src/pack.rs` +1; `crates/nova-index/src/read.rs` +6; `crates/nova-index/src/sync.rs` +2; `crates/nova-pm/src/graph.rs` +10; `crates/nova-pm/src/lib.rs` +2; `crates/nova-pm/src/lock.rs` +3; `crates/nova-pm/src/manifest.rs` +14; `crates/nova-pm/src/resolve.rs` +3 (`crates/nova-cli/tests/security.rs` +1 -1, `nova-pm` and `nova-index` off `NOT_YET`, 2 left on it). No code but the attributes and decision 14's layout.

- [ ] **Step 1: The red** (decision 22). Each crate's root given its attribute alone, its
  `cargo check` failing, the root restored, one command:

  ```sh
  bash "$P/exec67/docsred.sh" t8 nova-pm nova-index
  ```

  Expected, as the split's at the block's parent (`$P/split67/runs/t8-docs/`, `$P/split67/runs/per-crate-reds.txt`):

  ```
  docsred: nova-pm: +2 -0 in crates/nova-pm/src/lib.rs
  <the disk check's line>
  docsred: nova-pm: exit 101; missing documentation, total: 29
  error: could not compile `nova-pm` (lib) due to 29 previous errors
  docsred: status after restore: []
  docsred: nova-index: +2 -0 in crates/nova-index/src/lib.rs
  <the disk check's line>
  docsred: nova-index: exit 101; missing documentation, total: 27
  error: could not compile `nova-index` (lib) due to 27 previous errors
  docsred: status after restore: []
  ```

  each count spec §2.2's for the crate, each disk reading at least 6,451
  MiB. Any other output: stop, record it in the ledger, and ask the main
  session before going on.
- [ ] **Step 2: The block.** `patch_block t8-docs` (the block below), then
  `git status --short`. Expected: nothing from `patch_block`; 14 ` M` lines,
  the files above.

<!-- patch t8-docs -->
````diff
diff --git a/crates/nova-cli/tests/security.rs b/crates/nova-cli/tests/security.rs
index 9ce52e2e..26dbf468 100644
--- a/crates/nova-cli/tests/security.rs
+++ b/crates/nova-cli/tests/security.rs
@@ -925,7 +925,7 @@ fn every_unsafe_is_in_the_inventory() {
 /// its docs, and leaves this list in the same commit (spec
 /// `docs/superpowers/specs/2026-12-19-phase-6-7a-missing-docs-design.md`
 /// §3.5, §7).
-const NOT_YET: [&str; 4] = ["nova-index", "nova-playground", "nova-pm", "nova-runtime"];
+const NOT_YET: [&str; 2] = ["nova-playground", "nova-runtime"];
 
 /// What in the file `rel` (text `src`), outside its test code, names
 /// `missing_docs` or slips past it, each as `rel:line: what`: a level,
diff --git a/crates/nova-index/src/credentials.rs b/crates/nova-index/src/credentials.rs
index 717b027a..158a434d 100644
--- a/crates/nova-index/src/credentials.rs
+++ b/crates/nova-index/src/credentials.rs
@@ -5,6 +5,7 @@ use std::path::{Path, PathBuf};
 
 use crate::download::write_private;
 
+/// Where the token is stored under `home`: its `credentials.toml`.
 pub fn credentials_path(home: &Path) -> PathBuf {
     home.join("credentials.toml")
 }
diff --git a/crates/nova-index/src/github.rs b/crates/nova-index/src/github.rs
index 52183794..570b5ee5 100644
--- a/crates/nova-index/src/github.rs
+++ b/crates/nova-index/src/github.rs
@@ -29,6 +29,7 @@ pub struct GitHub {
 /// What a file write did.
 #[derive(Debug, PartialEq, Eq)]
 pub enum Written {
+    /// The file was written.
     Done,
     /// The file changed since it was read.
     Conflict,
@@ -37,7 +38,9 @@ pub enum Written {
 /// A release: its id, and its assets as `(id, name)`.
 #[derive(Debug)]
 pub struct Release {
+    /// The release's id.
     pub id: u64,
+    /// Its assets, as `(id, name)`.
     pub assets: Vec<(u64, String)>,
 }
 
@@ -206,6 +209,7 @@ impl GitHub {
         }
     }
 
+    /// Delete the release asset `id`; an asset already gone is not an error.
     pub fn delete_asset(&self, id: u64) -> Result<(), String> {
         let (status, _) = self.delete(&self.url(&format!("/releases/assets/{id}")))?;
         match status {
@@ -214,6 +218,7 @@ impl GitHub {
         }
     }
 
+    /// Upload `bytes` as the asset `name` of the release `release`.
     pub fn upload_asset(&self, release: u64, name: &str, bytes: &[u8]) -> Result<(), String> {
         let url = format!(
             "{}/repos/{}/releases/{release}/assets?name={}",
@@ -355,6 +360,7 @@ pub fn publish_github(github: &GitHub, line: &Line, tarball: &[u8]) -> Result<()
 /// An index's files read through the GitHub API, which is never stale, as
 /// publishing's verification needs (spec §3.3, §6.6).
 pub struct ApiReader<'a> {
+    /// The API the files are read through.
     pub github: &'a GitHub,
 }
 
diff --git a/crates/nova-index/src/lib.rs b/crates/nova-index/src/lib.rs
index d7110917..49daeff4 100644
--- a/crates/nova-index/src/lib.rs
+++ b/crates/nova-index/src/lib.rs
@@ -7,6 +7,8 @@
 
 // No `unsafe` in this crate (docs/security/unsafe.md).
 #![forbid(unsafe_code)]
+// Every public item has a doc comment (ADR 0070).
+#![deny(missing_docs)]
 
 mod cache;
 mod credentials;
diff --git a/crates/nova-index/src/line.rs b/crates/nova-index/src/line.rs
index 6e43fb00..4e8d0272 100644
--- a/crates/nova-index/src/line.rs
+++ b/crates/nova-index/src/line.rs
@@ -11,18 +11,24 @@ pub const LINE_VERSION: u64 = 1;
 /// the order they are written.
 #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
 pub struct Line {
+    /// The package's name.
     pub name: String,
+    /// The version, as written.
     pub vers: String,
     /// Its `[dependencies]`, never its dev-dependencies.
     pub deps: Vec<LineDep>,
     /// The tarball's SHA-256, 64 lower-case hex digits.
     pub cksum: String,
+    /// The line's format; this nova reads and writes [`LINE_VERSION`].
     pub v: u64,
 }
 
+/// One dependency of a [`Line`].
 #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
 pub struct LineDep {
+    /// The dependency's name.
     pub name: String,
+    /// Its version requirement, as written.
     pub req: String,
 }
 
@@ -114,6 +120,7 @@ pub struct Config {
     pub api: Option<String>,
 }
 
+/// Parse `text` as an index's `config.json`.
 pub fn parse_config(text: &str) -> Result<Config, String> {
     serde_json::from_str(text).map_err(|e| format!("the index's config.json does not parse: {e}"))
 }
diff --git a/crates/nova-index/src/location.rs b/crates/nova-index/src/location.rs
index 04ddcc0a..72af2aa7 100644
--- a/crates/nova-index/src/location.rs
+++ b/crates/nova-index/src/location.rs
@@ -17,14 +17,18 @@ pub enum Source {
 /// Where a tarball is.
 #[derive(Debug, Clone, PartialEq, Eq)]
 pub enum Location {
+    /// At this URL.
     Url(String),
+    /// In this file on this machine.
     File(PathBuf),
 }
 
 /// An index, known by its canonical form (spec §3.3).
 #[derive(Debug, Clone, PartialEq, Eq)]
 pub struct Index {
+    /// Its canonical form, which `nova.lock` records.
     pub canonical: String,
+    /// Where its files are read.
     pub source: Source,
 }
 
diff --git a/crates/nova-index/src/pack.rs b/crates/nova-index/src/pack.rs
index ff989751..77c2fafb 100644
--- a/crates/nova-index/src/pack.rs
+++ b/crates/nova-index/src/pack.rs
@@ -12,6 +12,7 @@ pub const MAX_TARBALL: u64 = 10 * 1024 * 1024;
 /// A packed package.
 #[derive(Debug, Clone)]
 pub struct Packed {
+    /// The gzipped tarball.
     pub bytes: Vec<u8>,
     /// How many files it holds.
     pub files: usize,
diff --git a/crates/nova-index/src/read.rs b/crates/nova-index/src/read.rs
index 5339f060..d706fcb4 100644
--- a/crates/nova-index/src/read.rs
+++ b/crates/nova-index/src/read.rs
@@ -26,6 +26,7 @@ pub trait Reader {
 
 /// A local index, read from its directory.
 pub struct LocalReader {
+    /// The index's directory.
     pub dir: PathBuf,
 }
 
@@ -44,11 +45,14 @@ impl Reader for LocalReader {
 
 /// An index read over HTTP from `base`, its canonical URL.
 pub struct HttpReader {
+    /// The index's canonical URL, ending in `/`.
     pub base: String,
+    /// The HTTP client it reads with.
     pub http: Http,
 }
 
 impl HttpReader {
+    /// A reader of the index at `base`.
     pub fn new(base: &str) -> HttpReader {
         HttpReader {
             base: base.to_string(),
@@ -82,10 +86,12 @@ pub fn reader_for(index: &Index) -> Box<dyn Reader> {
 /// that do not parse are kept for the command to print.
 pub struct View<'a> {
     reader: &'a mut dyn Reader,
+    /// The notes about lines that do not parse, for the command to print.
     pub notes: Vec<String>,
 }
 
 impl<'a> View<'a> {
+    /// A view through `reader`, with no notes yet.
     pub fn new(reader: &'a mut dyn Reader) -> View<'a> {
         View {
             reader,
diff --git a/crates/nova-index/src/sync.rs b/crates/nova-index/src/sync.rs
index 850d4a81..1b48256d 100644
--- a/crates/nova-index/src/sync.rs
+++ b/crates/nova-index/src/sync.rs
@@ -23,10 +23,12 @@ pub struct SyncRequest<'a> {
     /// Whether the root's dev-dependencies are resolved. Publishing's
     /// verification resolves none.
     pub dev: bool,
+    /// Which locked versions the resolution may change.
     pub unlock: Unlock,
     /// Whether to write `nova.lock`. `nova add` writes it itself, with
     /// `nova.toml`, once both pass.
     pub write: bool,
+    /// The index the dependencies are resolved against.
     pub index: &'a Index,
     /// How index files are read: for a GitHub index while publishing,
     /// through the API; otherwise [`crate::reader_for`]'s.
diff --git a/crates/nova-pm/src/graph.rs b/crates/nova-pm/src/graph.rs
index 9eea412c..6bbde6d9 100644
--- a/crates/nova-pm/src/graph.rs
+++ b/crates/nova-pm/src/graph.rs
@@ -26,6 +26,7 @@ pub struct PackageId(pub u32);
 pub struct Edge {
     /// The name the dependent imports it by (spec §3.4).
     pub import_name: String,
+    /// The package it resolved to.
     pub package: PackageId,
     /// The entry in the declaring manifest.
     pub span: Span,
@@ -34,21 +35,27 @@ pub struct Edge {
 /// One package of a [`Graph`].
 #[derive(Debug, Clone)]
 pub struct GraphPackage {
+    /// The package's name, from its manifest.
     pub name: String,
+    /// The name it is imported by: its name with each `-` replaced by `_`.
     pub import_name: String,
     /// Where its files are read: the root as the caller spelled it, and a
     /// dependency joined onto its declarer's `dir`, such as `../geom`.
     pub dir: PathBuf,
     /// [`real_path`] of `dir`, which identifies the package (spec §3.3).
     pub canonical: PathBuf,
+    /// Its parsed `nova.toml`.
     pub manifest: Manifest,
     /// Its `nova.toml`, in the caller's `FileDb`.
     pub manifest_file: FileId,
+    /// Whether it has a `src/lib.nova`.
     pub has_lib: bool,
+    /// Whether it has a `src/main.nova`.
     pub has_main: bool,
     /// Whether it was found in the registry directory (spec 3.3b §5.4).
     /// Its warnings are not shown.
     pub registry: bool,
+    /// Its `[dependencies]` that resolved.
     pub dependencies: Vec<Edge>,
     /// Read for the root package only (spec §3.3).
     pub dev_dependencies: Vec<Edge>,
@@ -62,10 +69,13 @@ pub struct Graph {
 }
 
 impl Graph {
+    /// The root package.
     pub fn root(&self) -> &GraphPackage {
         &self.packages[0]
     }
 
+    /// Package `id`.
+    /// Panics if `id` is not a package of this graph.
     pub fn package(&self, id: PackageId) -> &GraphPackage {
         &self.packages[id.0 as usize]
     }
diff --git a/crates/nova-pm/src/lib.rs b/crates/nova-pm/src/lib.rs
index dcecbaea..f20c58b9 100644
--- a/crates/nova-pm/src/lib.rs
+++ b/crates/nova-pm/src/lib.rs
@@ -10,6 +10,8 @@
 
 // No `unsafe` in this crate (docs/security/unsafe.md).
 #![forbid(unsafe_code)]
+// Every public item has a doc comment (ADR 0070).
+#![deny(missing_docs)]
 
 mod graph;
 mod home;
diff --git a/crates/nova-pm/src/lock.rs b/crates/nova-pm/src/lock.rs
index 4484136f..fba8159a 100644
--- a/crates/nova-pm/src/lock.rs
+++ b/crates/nova-pm/src/lock.rs
@@ -24,7 +24,9 @@ pub struct Lock {
 /// One registry package of a [`Lock`].
 #[derive(Debug, Clone, PartialEq, Eq)]
 pub struct LockedPackage {
+    /// The package's name.
     pub name: String,
+    /// The version locked.
     pub version: Version,
     /// The SHA-256 of its tarball, 64 lower-case hex digits.
     pub checksum: String,
@@ -33,6 +35,7 @@ pub struct LockedPackage {
 }
 
 impl Lock {
+    /// The locked package named `name`, if any.
     pub fn find(&self, name: &str) -> Option<&LockedPackage> {
         self.packages.iter().find(|p| p.name == name)
     }
diff --git a/crates/nova-pm/src/manifest.rs b/crates/nova-pm/src/manifest.rs
index e7f055e0..1eb1adcf 100644
--- a/crates/nova-pm/src/manifest.rs
+++ b/crates/nova-pm/src/manifest.rs
@@ -28,23 +28,34 @@ const PACKAGE_KEYS: [&str; 9] = [
 /// A parsed `nova.toml`.
 #[derive(Debug, Clone, PartialEq)]
 pub struct Manifest {
+    /// Its `[package]` table.
     pub package: Package,
+    /// Its `[dependencies]`, in the file's order.
     pub dependencies: Vec<Dependency>,
+    /// Its `[dev-dependencies]`, in the file's order.
     pub dev_dependencies: Vec<Dependency>,
 }
 
 /// `[package]`.
 #[derive(Debug, Clone, PartialEq)]
 pub struct Package {
+    /// The package's name.
     pub name: String,
+    /// Its version.
     pub version: semver::Version,
     /// Always `"2026"`, the only edition.
     pub edition: String,
+    /// Its description, if given.
     pub description: Option<String>,
+    /// Its license, as written, if given.
     pub license: Option<String>,
+    /// Its repository, as written, if given.
     pub repository: Option<String>,
+    /// Its authors; empty if not given.
     pub authors: Vec<String>,
+    /// Its keywords; empty if not given.
     pub keywords: Vec<String>,
+    /// Its categories; empty if not given.
     pub categories: Vec<String>,
     /// Where `[package]` is, for a diagnostic about the package as a
     /// whole (M0013, spec 3.3a §3.5).
@@ -55,8 +66,11 @@ pub struct Package {
 /// requirement or a path, never both (spec §5.1).
 #[derive(Debug, Clone, PartialEq)]
 pub struct Dependency {
+    /// The dependency's name: the entry's key.
     pub name: String,
+    /// Its version requirement, if it has one.
     pub version: Option<semver::VersionReq>,
+    /// Its path, as written, if it has one.
     pub path: Option<PathBuf>,
     /// Where its `path` value is, when it has one: M0007 and M0009 point
     /// there (spec 3.3a §3.5).
diff --git a/crates/nova-pm/src/resolve.rs b/crates/nova-pm/src/resolve.rs
index 3f14a23c..740bebc1 100644
--- a/crates/nova-pm/src/resolve.rs
+++ b/crates/nova-pm/src/resolve.rs
@@ -13,6 +13,7 @@ use crate::lock::{Lock, LockedPackage};
 /// One version of a package, as the index lists it.
 #[derive(Debug, Clone, PartialEq, Eq)]
 pub struct Candidate {
+    /// The version.
     pub version: Version,
     /// Its `[dependencies]`: names and requirements.
     pub deps: Vec<(String, VersionReq)>,
@@ -30,7 +31,9 @@ pub trait IndexView {
 /// A requirement on a package, and where it came from.
 #[derive(Debug, Clone)]
 pub struct Requirement {
+    /// The package's name.
     pub name: String,
+    /// The versions it allows.
     pub req: VersionReq,
     /// The package that made it, named in M0015.
     pub by: String,
````

- [ ] **Step 3: The green.** The checks (Conventions), with this step's
  labels and prefix `8`, then, each a command of its own:

  ```sh
  cleantmp; dfchk "Task 8 Step 3, before security"
  S --test security > "$P/exec67/t8-security.txt" 2>&1; echo "exit $?"; grep '^test result' "$P/exec67/t8-security.txt"
  ```

  Expected: `exit 0` and `0` from the check (the `deny`s of `nova-pm` and `nova-index` now holding,
  no gap left); `cargo fmt` `exit 0`; both Clippy
  commands `exit 0` and `0`; `diffrule: 45 .rs files differ outside
  crates/nova-cli/tests/security.rs; comment lines +767 -0; attributes
  added 20` and `diffrule: ok 45 files`; the lock `b21f30d1...`; `0`; then
  `exit 0` and `test result: ok. 20 passed; 0 failed; 0 ignored; 0
  measured; 0 filtered out; finished in ...`, as the split's at `f062ad97`
  (`$P/split67/runs/t8-docs/`). Its docs: 30 and 27 lines added (ADR 0070 §4), all `///`. The replay printed each line as here, Steps 1 to 3 (2026-12-20): both Clippy commands 3.63 and 1.63 s, `security` 1.18 s, 16,568 MiB at each reading; its commit `baf644dd`, Step 4's `git diff --stat` empty. Any other output: stop, record
  it in the ledger, and ask the main session before going on; a test
  failing outside the task's blocks is decision 33's. Then `cleantmp`.
- [ ] **Step 4: Commit.** The message:

```sh
cat > "$P/exec67/msg-67-t8.txt" <<'EOF'
docs: the package manager's and the index's public items

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  Then `git add -A`; `git status --short` lists 14 `M`; `git commit -F
  "$P/exec67/msg-67-t8.txt"`; `git diff --stat f062ad97 HEAD -- .
  ':(exclude)docs/superpowers'` prints nothing.

### Task 9: The runtime's and the playground's public items, and NOT_YET removed

**Files:** one block, `t9-docs`: 13 and 7: the runtime's 2 fields and 11 constants (`fs`'s status codes among them), the playground's 7 fields, each crate's root with its attribute and comment; `crates/nova-playground/src/lib.rs` +16 -2; `crates/nova-runtime/src/fs.rs` +8; `crates/nova-runtime/src/lib.rs` +5; `crates/nova-runtime/src/task.rs` +3 (`crates/nova-cli/tests/security.rs` +1 -19, `NOT_YET` and its loop removed, the test's final form). No code but the attributes and decision 14's layout.

- [ ] **Step 1: The red** (decision 22). Each crate's root given its attribute alone, its
  `cargo check` failing, the root restored, one command:

  ```sh
  bash "$P/exec67/docsred.sh" t9 nova-runtime nova-playground
  ```

  Expected, as the split's at the block's parent (`$P/split67/runs/t9-docs/`):

  ```
  docsred: nova-runtime: +3 -0 in crates/nova-runtime/src/lib.rs
  <the disk check's line>
  docsred: nova-runtime: exit 101; missing documentation, total: 13
  error: could not compile `nova-runtime` (lib) due to 13 previous errors
  docsred: status after restore: []
  docsred: nova-playground: +2 -0 in crates/nova-playground/src/lib.rs
  <the disk check's line>
  docsred: nova-playground: exit 101; missing documentation, total: 7
  error: could not compile `nova-playground` (lib) due to 7 previous errors
  docsred: status after restore: []
  ```

  each count spec §2.2's for the crate, each disk reading at least 6,451
  MiB. Any other output: stop, record it in the ledger, and ask the main
  session before going on.
- [ ] **Step 2: The block.** `patch_block t9-docs` (the block below), then
  `git status --short`. Expected: nothing from `patch_block`; 5 ` M` lines,
  the files above.

<!-- patch t9-docs -->
````diff
diff --git a/crates/nova-cli/tests/security.rs b/crates/nova-cli/tests/security.rs
index 26dbf468..b87f6935 100644
--- a/crates/nova-cli/tests/security.rs
+++ b/crates/nova-cli/tests/security.rs
@@ -921,12 +921,6 @@ fn every_unsafe_is_in_the_inventory() {
     );
 }
 
-/// The libraries still to be documented: each denies `missing_docs` with
-/// its docs, and leaves this list in the same commit (spec
-/// `docs/superpowers/specs/2026-12-19-phase-6-7a-missing-docs-design.md`
-/// §3.5, §7).
-const NOT_YET: [&str; 2] = ["nova-playground", "nova-runtime"];
-
 /// What in the file `rel` (text `src`), outside its test code, names
 /// `missing_docs` or slips past it, each as `rel:line: what`: a level,
 /// inner or outer, or a `cfg_attr` that sets one; an empty doc, a run of
@@ -1030,21 +1024,9 @@ fn every_library_denies_missing_docs() {
         .map(|(name, file, _)| (name, file))
         .collect();
     assert!(!libraries.is_empty(), "no library found in the workspace");
-    for name in NOT_YET {
-        if !libraries.iter().any(|(library, _)| library == name) {
-            problems.push(format!("{name}: on NOT_YET, and no such library"));
-        }
-    }
     for (name, file) in &libraries {
         let lint = root_lint(&read(&root.join(file)), "missing_docs");
-        if NOT_YET.contains(&name.as_str()) {
-            if lint != "none" {
-                problems.push(format!(
-                    "{name} ({file}): on NOT_YET, and its root has {lint}: take it off \
-                     the list"
-                ));
-            }
-        } else if lint != "deny" {
+        if lint != "deny" {
             problems.push(format!(
                 "{name} ({file}): the root's missing_docs is {lint}; a library has \
                  `#![deny(missing_docs)]`, and no other level"
diff --git a/crates/nova-playground/src/lib.rs b/crates/nova-playground/src/lib.rs
index b3ec802d..fb5afdb8 100644
--- a/crates/nova-playground/src/lib.rs
+++ b/crates/nova-playground/src/lib.rs
@@ -13,6 +13,8 @@
 //! output.
 
 #![deny(unsafe_code)]
+// Every public item has a doc comment (ADR 0070).
+#![deny(missing_docs)]
 
 #[cfg(target_arch = "wasm32")]
 mod abi;
@@ -34,15 +36,27 @@ pub enum Outcome {
     /// `app.wasm`, `app.js`, whether it calls std's `extern "js"`
     /// functions (`std/dom`, `std/ui`), and its warnings, rendered.
     Compiled {
+        /// `app.wasm`'s bytes.
         wasm: Vec<u8>,
+        /// `app.js`, the module's JavaScript shim.
         js: String,
+        /// Whether it calls std's `extern "js"` functions (`std/dom`, `std/ui`).
         page: bool,
+        /// Its warnings, rendered as `nova` renders them.
         warnings: String,
     },
     /// The diagnostics as `nova` renders them (or a limit's), the errors.
-    Failed { text: String, errors: usize },
+    Failed {
+        /// The diagnostics as `nova` renders them, or a limit's error.
+        text: String,
+        /// How many errors there are.
+        errors: usize,
+    },
     /// The compiler's own error, a bug, in `nova`'s words.
-    Internal { text: String },
+    Internal {
+        /// The error, in `nova`'s words.
+        text: String,
+    },
 }
 
 /// What the playground compiles for: `nova build --target wasm`'s target.
diff --git a/crates/nova-runtime/src/fs.rs b/crates/nova-runtime/src/fs.rs
index be969665..9106862a 100644
--- a/crates/nova-runtime/src/fs.rs
+++ b/crates/nova-runtime/src/fs.rs
@@ -119,13 +119,21 @@ use std::cell::RefCell;
 /// measured" argument above, made for all three together, now supports
 /// `INTERRUPTED` alone.
 pub const OK: i64 = 0;
+/// `IoErrorKind::NotFound`, from `std::io::ErrorKind::NotFound`.
 pub const NOT_FOUND: i64 = 1;
+/// `IoErrorKind::PermissionDenied`, from `std::io::ErrorKind::PermissionDenied`.
 pub const PERMISSION_DENIED: i64 = 2;
+/// `IoErrorKind::AlreadyExists`, from `std::io::ErrorKind::AlreadyExists`.
 pub const ALREADY_EXISTS: i64 = 3;
+/// `IoErrorKind::InvalidData`, from `std::io::ErrorKind::InvalidData`.
 pub const INVALID_DATA: i64 = 4;
+/// `IoErrorKind::Interrupted`, from `std::io::ErrorKind::Interrupted`.
 pub const INTERRUPTED: i64 = 5;
+/// `IoErrorKind::TimedOut`, from `std::io::ErrorKind::TimedOut`.
 pub const TIMED_OUT: i64 = 6;
+/// `IoErrorKind::ConnectionRefused`, from `std::io::ErrorKind::ConnectionRefused`.
 pub const CONNECTION_REFUSED: i64 = 7;
+/// `IoErrorKind::Other`, from any other `std::io::ErrorKind`.
 pub const OTHER: i64 = 8;
 
 /// Which payload a `stash`/`take` pair is addressing.
diff --git a/crates/nova-runtime/src/lib.rs b/crates/nova-runtime/src/lib.rs
index f10e3d4c..8a4a86c9 100644
--- a/crates/nova-runtime/src/lib.rs
+++ b/crates/nova-runtime/src/lib.rs
@@ -12,6 +12,9 @@
 //! All heap allocation routes through [`gc::alloc`], which reclaims
 //! unreachable objects.
 
+// Every public item has a doc comment (ADR 0070).
+#![deny(missing_docs)]
+
 use std::sync::OnceLock;
 
 /// Byte-buffer intrinsics for `std/bytes`. `pub`, not private, for the same
@@ -147,7 +150,9 @@ mod ui;
 /// before it. Every current writer only calls [`Fill::put`].
 #[repr(C)]
 pub struct NovaStr {
+    /// The string's length in bytes.
     pub len: u64,
+    /// The address of its bytes.
     pub ptr: *const u8,
 }
 
diff --git a/crates/nova-runtime/src/task.rs b/crates/nova-runtime/src/task.rs
index 0c913e1d..dc32d225 100644
--- a/crates/nova-runtime/src/task.rs
+++ b/crates/nova-runtime/src/task.rs
@@ -114,7 +114,9 @@ pub const POLL_READY: i64 = 1;
 ///   or not it is live across a suspend point, so no local is ever live in a
 ///   register or on the stack across one.
 pub const STATE_SLOT_TAG: usize = 0;
+/// The output value's slot.
 pub const STATE_SLOT_OUTPUT: usize = 1;
+/// The first MIR temp's slot.
 pub const STATE_SLOT_TEMPS: usize = 2;
 
 /// The future value's own layout -- the `{ poll_code, state }` two-word fat
@@ -127,6 +129,7 @@ pub const STATE_SLOT_TEMPS: usize = 2;
 /// - [`FUTURE_SLOT_POLL`] (offset 0): the [`PollFn`]'s address.
 /// - [`FUTURE_SLOT_STATE`] (offset 8): the state object's address.
 pub const FUTURE_SLOT_POLL: usize = 0;
+/// The state object's address's slot.
 pub const FUTURE_SLOT_STATE: usize = 1;
 /// The whole future value's size in bytes, for the allocation that holds it.
 pub const FUTURE_SIZE: usize = 16;
````

- [ ] **Step 3: The green,** the libraries' last docs, so the whole suite:
  the build (Conventions), `S` in three runs (prefix `s9`) and `SH >
  "$P/exec67/sh-9.txt" 2>&1` with its build, as the Conventions write
  them, with this step's labels; then the checks (Conventions) with this
  step's labels and prefix `9`, `nova fmt --check`, and these, each a
  command of its own:

  ```sh
  awk '/Running tests\/security.rs/ {f = 1} f && /^test result/ {print; exit}' "$P/exec67/s9-c.txt"
  grep -c 'NOT_YET' crates/nova-cli/tests/security.rs
  dfchk "Task 9 Step 3, before the wasm32 clippy"
  cargo clippy --locked -p nova-playground --target wasm32-unknown-unknown -- -D warnings > "$P/exec67/clippy-wasm32-9.txt" 2>&1; echo "exit $?"; grep -c '^warning\|^error' "$P/exec67/clippy-wasm32-9.txt"; tail -n 1 "$P/exec67/clippy-wasm32-9.txt"
  ```

  Expected: each build `Finished`, no warning; `S` `3012 1 9 119`, its
  runs `1376 1 8` (24), `2 0 0` (22) and `1634 0 1` (73), the IPv6 test
  the one failure, as the split's at `c17c933f`; `0` and `1`; `SH` `73
  passed; 0 failed; 3 ignored` (164.11 s at the split); the checks: `exit
  0` and `0`, the 22 roots' `deny`s all in place and no gap left;
  `cargo fmt` `exit 0`; both Clippy commands `exit 0` and `0`;
  `diffrule: 49 .rs files differ outside
  crates/nova-cli/tests/security.rs; comment lines +789 -0; attributes
  added 22` and `diffrule: ok 49 files`; the lock `b21f30d1...`; `0`;
  `nova fmt` `exit 0`; `test result: ok. 20 passed; ...`; `0` (no
  `NOT_YET` left); the wasm32 Clippy `exit 0`, `0` and `Finished` (the
  playground's `deny` on wasm32; part 3's 4.3 s). Its docs: 13 and 14 lines added (ADR 0070 §4), 13 and 7 of them `///`, the playground's rest the layout below; two playground variants' fields laid one per line (decision 14). Any
  other output: stop, record it in the ledger, and ask the main session
  before going on; a test failing outside the task's blocks is decision
  33's. The replay printed each line as here, Steps 1 to 3 (2026-12-20):
  the builds 13.35 and 28.23 s; `S`'s runs in 119, 1 and 239 s; the
  selfhost build 5.50 s and `SH` 164.63 s; both Clippy commands 4.54 and
  1.63 s; `security` 1.17 s; the wasm32 Clippy `Finished` in 7.52 s;
  16,568 MiB before the third run and 14,310 right after it; its commit
  `c9c40636`, Step 4's `git diff --stat` empty. Then `cleantmp`.
- [ ] **Step 4: Commit.** The message:

```sh
cat > "$P/exec67/msg-67-t9.txt" <<'EOF'
docs: the runtime's and the playground's public items

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  Then `git add -A`; `git status --short` lists 5 `M`; `git commit -F
  "$P/exec67/msg-67-t9.txt"`; `git diff --stat c17c933f HEAD -- .
  ':(exclude)docs/superpowers'` prints nothing.

### Task 10: rustdoc's warnings fixed, and BuildCmd's allow

**Files:** one block, `t10-rustdoc`, 14 files, +64 -61, each a doc-comment
change but one: `crates/nova-runtime/src/` `lib.rs` (+12 -12: its crate
doc's `gc` and `gc::alloc`, a private module, and ten `///` lines whose
links named private items, `time`, `gc`, `alloc_str_object` twice,
`gc_str_filled` four times, `Fill::put` and `gc::alloc`); the six modules
whose `//!` docs' links broke, rustdoc reading them in `lib.rs`'s scope
(the spec's amendment, item 5), each fixed in its own file: `task.rs` (+20
-20, 3 of them `//!` lines), `io.rs` (+7 -7, 5), `process.rs` (+7 -7, 5),
`signal.rs` (+3 -3, 3), `jit.rs` and `resolve.rs` (+1 -1 each, a `//!`
line); `fs.rs` (+3 -3, `///` lines alone);
`crates/nova-resolver/src/lib.rs` (+2 -2);
`crates/nova-codegen-wasm/src/lib.rs`, `crates/nova-driver/src/lib.rs`,
`crates/nova-index/src/http.rs` and `crates/nova-typeck/src/check/items.rs`
(+1 -1 each); `crates/nova-cli/src/cmd/run.rs` (+4 -1: the doc link that
named `DumpResolutionCmd::from_args` now names `DumpCmd::from_args`, the
function that exists, and `#[allow(rustdoc::invalid_html_tags)]` on
`BuildCmd` with its two-line comment, decision 12).

- [ ] **Step 1: The red** (decision 22), at Task 9's tree, each a command
  of its own:

  ```sh
  dfchk "Task 10 Step 1, before cargo doc"
  RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps > "$P/exec67/t10-red.txt" 2>&1; echo "exit $?"; grep '^error: could not document' "$P/exec67/t10-red.txt"
  cargo doc --locked --workspace --no-deps --keep-going > "$P/exec67/t10-red-nodeny.txt" 2>&1; echo "exit $?"
  grep 'generated [0-9]* warning' "$P/exec67/t10-red-nodeny.txt" | LC_ALL=C sort
  grep -E '^warning: [a-z]' "$P/exec67/t10-red-nodeny.txt" | sed 's/`[^`]*`/X/g' | LC_ALL=C sort | uniq -c
  ```

  Expected: `exit 101` and one `error: could not document` line or more,
  each naming one of the seven crates below (cargo stops at the first it
  reaches: the split's `nova-index`, "unresolved link to `::1`" at
  `crates/nova-index/src/http.rs:86`, and part 1's the runtime); then `exit
  0` and these lines, as the split's at `c17c933f`
  (`$P/split67/runs/t10-rustdoc/doc-red-nodeny.log`) and part 1's at
  `07027df9`, the docs added since touching no link:

  ```
  warning: `nova-cli` (bin "nova" doc) generated 8 warnings
  warning: `nova-codegen-wasm` (lib doc) generated 1 warning
  warning: `nova-driver` (lib doc) generated 1 warning
  warning: `nova-index` (lib doc) generated 1 warning
  warning: `nova-resolver` (lib doc) generated 2 warnings
  warning: `nova-runtime` (lib doc) generated 57 warnings
  warning: `nova-typeck` (lib doc) generated 1 warning
       41 warning: public documentation for X links to private item X
        8 warning: unclosed HTML tag X
       22 warning: unresolved link to X
  ```

  71 in all, on 69 doc lines, under R10's line (decision 18). Any other
  output: stop, record it in the ledger, and ask the main session before
  going on. The replay printed each line as here (2026-12-20): two `could
  not document` lines, `nova-index` first ("unresolved link to `::1`" at
  `crates/nova-index/src/http.rs:86:19`) and `nova-resolver`
  (`nova_hir::Ty::Bytes` at `crates/nova-resolver/src/lib.rs:230:12`), then
  the ten lines.
- [ ] **Step 2: The block.** `patch_block t10-rustdoc` (the block below),
  then `git status --short`. Expected: nothing from `patch_block`; 14 ` M`
  lines, the files above.

<!-- patch t10-rustdoc -->
````diff
diff --git a/crates/nova-cli/src/cmd/run.rs b/crates/nova-cli/src/cmd/run.rs
index 1c0c8d55..aaf58b63 100644
--- a/crates/nova-cli/src/cmd/run.rs
+++ b/crates/nova-cli/src/cmd/run.rs
@@ -61,6 +61,9 @@ impl From<TargetArg> for nova_driver::Target {
     }
 }
 
+// The flags' docs are `nova build --help`'s text, which writes placeholders
+// such as target/debug/<name>; rustdoc would read them as HTML tags.
+#[allow(rustdoc::invalid_html_tags)]
 #[derive(Args)]
 pub struct BuildCmd {
     /// The Nova source file to build (default: as for `nova run`).
@@ -485,7 +488,7 @@ pub fn check(cmd: CheckCmd) -> Result<()> {
 /// §3.4, ADR 0053 §1): the resolution dump, for the self-hosted resolver's
 /// differential test. Hidden, with no stability promise. It is taken only
 /// when `--dump-resolution` is the first argument after `check`
-/// ([`DumpResolutionCmd::from_args`]), and then parsed by this parser of
+/// ([`DumpCmd::from_args`]), and then parsed by this parser of
 /// its own: so [`CheckCmd`] stays as it was, and every other `nova check`
 /// command line is parsed, refused, suggested and helped exactly as
 /// before the flag. After the flag it takes `--std`, `--target native|wasm`,
diff --git a/crates/nova-codegen-wasm/src/lib.rs b/crates/nova-codegen-wasm/src/lib.rs
index 9c1a6294..407f26ff 100644
--- a/crates/nova-codegen-wasm/src/lib.rs
+++ b/crates/nova-codegen-wasm/src/lib.rs
@@ -4,7 +4,7 @@
 //!
 //! Values map as `I64` → `i64`, `F64` → `f64`, `I8` → `i32` (0 or 1),
 //! `Ptr` → `i32`, and `Unit` to no value; each non-`Unit` temp is a local.
-//! Blocks are structured by [`structure`]'s analysis, or, for an
+//! Blocks are structured by `structure`'s analysis, or, for an
 //! irreducible graph, run by a dispatch loop. Runtime functions are of four
 //! kinds on WASM ([`nova_mir::WasmRuntime`]): `std/rt`'s, which MIR already
 //! calls directly; the shim's, imported from `env`; the one this backend
diff --git a/crates/nova-driver/src/lib.rs b/crates/nova-driver/src/lib.rs
index 4d2cf66d..ecaa37d9 100644
--- a/crates/nova-driver/src/lib.rs
+++ b/crates/nova-driver/src/lib.rs
@@ -607,7 +607,7 @@ impl RootDumps {
 /// program the shared path cannot check, and every program when std alone
 /// gives a diagnostic or holds a test, is checked in full. With `ll`, the
 /// after form of a root that lowered is followed by its `.ll`
-/// ([`ll_part`], 5.5a): `nova_codegen_llvm::compile_ir` of the module the
+/// (`ll_part`, 5.5a): `nova_codegen_llvm::compile_ir` of the module the
 /// after form prints, which is the module `build --release` emits. A user
 /// sees nothing of it: `check`, `build`, `run`, `test` and the language
 /// server keep their own paths.
diff --git a/crates/nova-index/src/http.rs b/crates/nova-index/src/http.rs
index b2228703..d71dbfc6 100644
--- a/crates/nova-index/src/http.rs
+++ b/crates/nova-index/src/http.rs
@@ -83,7 +83,7 @@ impl Http {
 }
 
 /// Whether nova may fetch `url` (spec §3.3): `https://`, or `http://` on
-/// 127.0.0.1 or [::1] only.
+/// `127.0.0.1` or `[::1]` only.
 pub fn check_url(url: &str) -> Result<(), String> {
     let lower = url.to_ascii_lowercase();
     if lower.starts_with("https://") {
diff --git a/crates/nova-resolver/src/lib.rs b/crates/nova-resolver/src/lib.rs
index 9ef1cbac..451e585c 100644
--- a/crates/nova-resolver/src/lib.rs
+++ b/crates/nova-resolver/src/lib.rs
@@ -227,7 +227,7 @@ builtins! {
     IntToChar,
     /// `str_as_bytes(s: String) -> Bytes` — the same object, read as `Bytes`.
     /// `String` and `Bytes` share one layout on every target
-    /// ([`nova_hir::Ty::Bytes`]'s note), and both are immutable, so the view
+    /// (`nova_hir::Ty::Bytes`'s note), and both are immutable, so the view
     /// copies nothing: a register move, as [`Builtin::CharToInt`] is. Backs
     /// `std/strings`' byte access, `String.byte_len`, `byte_at` and
     /// `byte_slice`, through the `Bytes` builtins std already has, so a
@@ -2036,7 +2036,7 @@ fn push_def(defs: &mut Vec<Def>, def: Def) -> DefId {
     id
 }
 
-/// A well-formed `@test` function, collected by [`collect_item`] in the same
+/// A well-formed `@test` function, collected by `collect_item` in the same
 /// order [`resolve_program`]'s item walk visits it — source order (modules in
 /// registration order, items within a module in file order; see
 /// `collected_tests_are_in_source_order_with_should_panic_attached` in
diff --git a/crates/nova-runtime/src/fs.rs b/crates/nova-runtime/src/fs.rs
index 9106862a..9424147e 100644
--- a/crates/nova-runtime/src/fs.rs
+++ b/crates/nova-runtime/src/fs.rs
@@ -557,7 +557,7 @@ pub unsafe extern "C" fn nova_rt_fs_write(path: *const NovaStr, content: *const
 /// pending, which a correct wrapper never asks for.
 ///
 /// Mirrors [`nova_rt_fs_take_string`], reading the same
-/// [`Slot::Buffer`] -- the payload left there by a successful
+/// `Slot::Buffer` -- the payload left there by a successful
 /// [`nova_rt_fs_read`], never interpreted as UTF-8.
 ///
 /// **The `fs_` prefix is now historical.** Since increment 3a this reads a
@@ -578,8 +578,8 @@ pub extern "C" fn nova_rt_fs_take_bytes() -> *mut NovaStr {
 /// Take the pending error message.
 ///
 /// **The `fs_` prefix is now historical**, for the same reason
-/// [`nova_rt_fs_take_bytes`]'s doc comment gives: [`fail`] stashes into the
-/// same per-task [`Slot::Message`] regardless of which module's intrinsic
+/// [`nova_rt_fs_take_bytes`]'s doc comment gives: `fail` stashes into the
+/// same per-task `Slot::Message` regardless of which module's intrinsic
 /// called it. Every fallible wrapper in `std/io/lib.nova` --
 /// `read_stdin`, `write_stdout`, `write_stderr`, `flush_stdout` and
 /// `flush_stderr` -- reads its own error message back through this same
diff --git a/crates/nova-runtime/src/io.rs b/crates/nova-runtime/src/io.rs
index efccd94c..d0baef7d 100644
--- a/crates/nova-runtime/src/io.rs
+++ b/crates/nova-runtime/src/io.rs
@@ -15,14 +15,14 @@
 //! **How a write's byte count reaches Nova.** The status word already carries
 //! the `IoErrorKind` on failure, so it cannot also carry a count on success
 //! without a sentinel this boundary does not have. It travels instead as a
-//! `Bytes` payload in the existing [`Slot::Buffer`], not a new `Slot` variant
-//! -- see [`stash_count`]'s own doc comment for why, and for the encoding a
+//! `Bytes` payload in the existing `Slot::Buffer`, not a new `Slot` variant
+//! -- see `stash_count`'s own doc comment for why, and for the encoding a
 //! Nova wrapper must decode.
 //!
-//! **`write`, not `write_all`.** [`nova_rt_io_stdout_write`] and
-//! [`nova_rt_io_stderr_write`] each make one `Write::write` call and report
+//! **`write`, not `write_all`.** `nova_rt_io_stdout_write` and
+//! `nova_rt_io_stderr_write` each make one `Write::write` call and report
 //! whatever count it returns, rather than looping until the whole buffer is
-//! sent. See [`nova_rt_io_stdout_write`]'s own doc comment for why.
+//! sent. See `nova_rt_io_stdout_write`'s own doc comment for why.
 
 use crate::fs::{fail, stash, Slot, OK};
 use crate::NovaStr;
@@ -126,8 +126,8 @@ fn write_and_stash(mut writer: impl std::io::Write, bytes: &[u8]) -> i64 {
     }
 }
 
-/// Write `buf`'s bytes to stdout. See [`write_and_stash`] for why this is one
-/// `write` call rather than a `write_all` loop, and [`stash_count`] for how
+/// Write `buf`'s bytes to stdout. See `write_and_stash` for why this is one
+/// `write` call rather than a `write_all` loop, and `stash_count` for how
 /// the reported count crosses back into Nova.
 ///
 /// # Safety
diff --git a/crates/nova-runtime/src/jit.rs b/crates/nova-runtime/src/jit.rs
index 5b07eae4..f7521028 100644
--- a/crates/nova-runtime/src/jit.rs
+++ b/crates/nova-runtime/src/jit.rs
@@ -6,7 +6,7 @@
 //! loaded, and on glibc the math functions (`sqrt`, `pow`, `fmod`, `sin`,
 //! ...) live in `libm.so.6`, which the `nova` executable does not load, so
 //! each was `E0902` under `nova run` while `nova build`'s link, with `-lm`,
-//! found it. [`lookup`] searches the process as the default does, then
+//! found it. `lookup` searches the process as the default does, then
 //! libm, which it opens once. macOS's libSystem and Windows' `ucrtbase.dll`
 //! hold the math functions already, so this module is Linux's alone.
 //!
diff --git a/crates/nova-runtime/src/lib.rs b/crates/nova-runtime/src/lib.rs
index 8a4a86c9..72c11a85 100644
--- a/crates/nova-runtime/src/lib.rs
+++ b/crates/nova-runtime/src/lib.rs
@@ -8,8 +8,8 @@
 //!
 //! **Memory:** heap values (records, sums, arrays, closures, strings, and
 //! `Bytes`) are managed by a conservative mark-and-sweep garbage
-//! collector — see [`gc`] and `docs/adr/0002-phase1-leaking-allocator.md`.
-//! All heap allocation routes through [`gc::alloc`], which reclaims
+//! collector — see `gc` and `docs/adr/0002-phase1-leaking-allocator.md`.
+//! All heap allocation routes through `gc::alloc`, which reclaims
 //! unreachable objects.
 
 // Every public item has a doc comment (ADR 0070).
@@ -101,9 +101,9 @@ pub mod process;
 mod resolve;
 /// The process-wide shutdown flag `std/http`'s `Server::listen` polls (see
 /// its module doc and `docs/adr/0022-process-shutdown-signals.md`). `pub`,
-/// unlike [`time`], so `tests/signal_*.rs` can drive it.
+/// unlike `time`, so `tests/signal_*.rs` can drive it.
 pub mod signal;
-/// `pub`, not private like [`gc`]: `task`'s ABI constants (`PollFn`,
+/// `pub`, not private like `gc`: `task`'s ABI constants (`PollFn`,
 /// `POLL_READY`, `STATE_SLOT_TAG`, `STATE_SLOT_TEMPS`) are not all read by
 /// this crate's own runtime logic -- some exist purely as the documented
 /// contract codegen (Task 5's `async_lower.rs`) must reproduce. A private
@@ -129,25 +129,25 @@ mod ui;
 ///
 /// A runtime-made `String` or `Bytes` value is **one leaf GC object**: this
 /// header at offset 0, and its bytes inline at offset 16, where `ptr` points
-/// ([`alloc_str_object`]). A string literal's header from
+/// (`alloc_str_object`). A string literal's header from
 /// [`nova_rt_str_new`] is a 16-byte leaf whose `ptr` targets static data.
 ///
 /// **Invariant: `ptr` never points into another GC object.** Every header is
 /// a leaf, so the collector never traces `ptr`. A header that pointed into a
 /// different GC object would not keep it alive. A future zero-copy slice or
 /// view must not reuse this type with a leaf header. Only
-/// [`alloc_str_object`] and [`nova_rt_str_new`] write a `ptr`, and nothing
+/// `alloc_str_object` and [`nova_rt_str_new`] write a `ptr`, and nothing
 /// in this crate's production code calls `nova_rt_str_new`. The test
 /// `only_the_two_builders_write_a_novastr_ptr` checks both by scanning the
 /// source text; its doc names some of what such a scan cannot see. What the
 /// code generators pass to `nova_rt_str_new` rests on its `# Safety`
 /// contract.
 ///
-/// **A convention, not an invariant: [`gc_str_filled`]'s `fill` does not
+/// **A convention, not an invariant: `gc_str_filled`'s `fill` does not
 /// allocate GC memory.** Memory safety does not depend on it, since the new
 /// object stays reachable from `gc_str_filled`'s own frame across `fill`.
 /// It keeps `fill` cheap, and its liveness argument to the one allocation
-/// before it. Every current writer only calls [`Fill::put`].
+/// before it. Every current writer only calls `Fill::put`.
 #[repr(C)]
 pub struct NovaStr {
     /// The string's length in bytes.
@@ -360,7 +360,7 @@ pub unsafe extern "C" fn nova_rt_eprintln(s: *const NovaStr) {
 /// Concatenate two strings into a new string value.
 ///
 /// GC safety: `a`'s and `b`'s bytes are read after the result's buffer is
-/// allocated, kept alive across it as [`gc_str_filled`] describes.
+/// allocated, kept alive across it as `gc_str_filled` describes.
 ///
 /// # Safety
 /// `a` and `b` must be valid `NovaStr` pointers.
@@ -382,7 +382,7 @@ pub unsafe extern "C" fn nova_rt_str_concat(a: *const NovaStr, b: *const NovaStr
 ///
 /// GC safety: the parts are read after the result's buffer is allocated.
 /// `parts`, held in this frame, keeps the array and so every part alive
-/// across that allocation, as [`gc_str_filled`] describes.
+/// across that allocation, as `gc_str_filled` describes.
 ///
 /// # Safety
 /// `parts` must point to a Nova array `{ len: i64, elems… }` whose element
@@ -474,7 +474,7 @@ pub unsafe extern "C" fn nova_rt_str_index_of(
 /// straight into its GC buffer.
 ///
 /// GC safety: `s`'s bytes are read after the result's buffer is allocated,
-/// kept alive across it as [`gc_str_filled`] describes.
+/// kept alive across it as `gc_str_filled` describes.
 ///
 /// # Safety
 /// `s` must be a valid `NovaStr` pointer.
@@ -1002,7 +1002,7 @@ pub extern "C" fn nova_rt_char_to_str(v: i64) -> *mut NovaStr {
 /// The result is GC-managed and its slots are traced for further pointers.
 ///
 /// Never returns null: a size too large to describe as a heap layout, and one
-/// the system allocator cannot satisfy, both abort (see [`gc::alloc`]).
+/// the system allocator cannot satisfy, both abort (see `gc::alloc`).
 #[no_mangle]
 pub extern "C" fn nova_rt_alloc(size: i64) -> *mut u8 {
     gc::alloc(size.max(8) as usize, true)
diff --git a/crates/nova-runtime/src/process.rs b/crates/nova-runtime/src/process.rs
index 42755f32..1b5e41e4 100644
--- a/crates/nova-runtime/src/process.rs
+++ b/crates/nova-runtime/src/process.rs
@@ -3,7 +3,7 @@
 //!
 //! **One process-wide list, set at most once.** `nova run` runs a program
 //! inside `nova.exe`, whose own argv is nova's, so the driver calls
-//! [`set_args`] with `[FILE, ARGS...]` before `main`
+//! `set_args` with `[FILE, ARGS...]` before `main`
 //! (`CompiledProgram::run_with_args`). If nothing set it, the first read takes
 //! the OS's argv through `std::env::args_os()`. A built executable takes that
 //! path: its generated C `main` drops `argc` and `argv`, but std's argv does
@@ -17,7 +17,7 @@
 //! `to_string_lossy`: U+FFFD stands in for its bad bytes, and nothing panics.
 //!
 //! `pub`, so `crates/nova-runtime/tests/process_args_*.rs` can drive it, and
-//! so `nova-codegen-cranelift` can call [`set_args`].
+//! so `nova-codegen-cranelift` can call `set_args`.
 //!
 //! # Other programs, and the environment
 //!
@@ -25,16 +25,16 @@
 //! `current_exe` (5.0 spec §5.7) is on `std/fs`'s wire contract
 //! (`crate::fs`'s module doc): each fallible builtin returns a status code,
 //! `0` or an `IoErrorKind`'s, and its payload waits to be taken.
-//! [`nova_rt_process_run`] starts a program through `std::process::Command`,
+//! `nova_rt_process_run` starts a program through `std::process::Command`,
 //! which searches `PATH` for a bare name, `.exe` included on Windows, and
 //! passes each argument as it is, with no shell; it blocks the thread until
 //! the child ends. The child's exit status, and its output when captured,
-//! wait in this thread's [`STATUS`], [`STDOUT`] and [`STDERR`] for the three
+//! wait in this thread's `STATUS`, `STDOUT` and `STDERR` for the three
 //! `nova_rt_process_take_*` builtins. They are Rust's own bytes, not GC
 //! objects, so nothing is rooted while they wait: the `Bytes` is allocated
 //! when it is taken. A failure goes through `crate::fs::fail`, which stashes
 //! its message for `nova_rt_fs_last_error_message`, as `std/fs`'s does.
-//! [`nova_rt_process_env`] and [`nova_rt_process_current_exe`] stash their
+//! `nova_rt_process_env` and `nova_rt_process_current_exe` stash their
 //! text for `nova_rt_fs_take_string`.
 //!
 //! A thread's cells, not a task's slots: `run` and `status` are plain `fn`s
@@ -174,7 +174,7 @@ fn env_value(name: &str) -> Option<String> {
 }
 
 /// `process_run(program: String, args: [String], capture: Bool) -> Int`:
-/// runs `program`, as [`run_command`] does. Returns `OK`, the exit status
+/// runs `program`, as `run_command` does. Returns `OK`, the exit status
 /// and the output then waiting for the `nova_rt_process_take_*` builtins,
 /// or an `IoErrorKind`'s status code, through `crate::fs::fail`: a missing
 /// program is `NOT_FOUND`, one that cannot be run `PERMISSION_DENIED`.
@@ -229,7 +229,7 @@ pub extern "C" fn nova_rt_process_take_stderr() -> *mut NovaStr {
 }
 
 /// `process_env(name: String) -> Bool`: whether `name` is set to UTF-8
-/// text, as [`env_value`] says; its value then waits for
+/// text, as `env_value` says; its value then waits for
 /// `nova_rt_fs_take_string`.
 ///
 /// # Safety
diff --git a/crates/nova-runtime/src/resolve.rs b/crates/nova-runtime/src/resolve.rs
index 243103cb..80dfbd1e 100644
--- a/crates/nova-runtime/src/resolve.rs
+++ b/crates/nova-runtime/src/resolve.rs
@@ -47,7 +47,7 @@
 //! starts and lowered by the thread as it ends, unwinding included. A lookup
 //! started at the cap waits, polled the same way, for a thread to end or for
 //! its deadline. A thread that cannot be started fails its lookup,
-//! `NotFound`, "cannot look up <host>: " and the error.
+//! `NotFound`, `cannot look up <host>: ` and the error.
 //!
 //! A lookup cannot be cancelled. Past its deadline the connect returns
 //! `TimedOut` and leaves it: the thread finishes `getaddrinfo`, stores into a
diff --git a/crates/nova-runtime/src/signal.rs b/crates/nova-runtime/src/signal.rs
index 8ddd82bb..606b4910 100644
--- a/crates/nova-runtime/src/signal.rs
+++ b/crates/nova-runtime/src/signal.rs
@@ -7,12 +7,12 @@
 //! default action instead, so a stalled shutdown can always be ended.
 //!
 //! **Opt-in, and permanent once in.** Nothing is installed until the first
-//! call to [`nova_rt_shutdown_requested`], which only `std/http`'s `Server`
+//! call to `nova_rt_shutdown_requested`, which only `std/http`'s `Server`
 //! makes: the builtin `shutdown_requested` is `STD_ONLY`. A program that never
 //! calls it keeps every signal's default action. Once installed, the handler
 //! stays for the life of the process, and the flag is never cleared.
 //!
-//! **The handler touches nothing but [`SHUTDOWN`].** On Unix it runs in signal
+//! **The handler touches nothing but `SHUTDOWN`.** On Unix it runs in signal
 //! context, where only async-signal-safe calls are allowed. On Windows the OS
 //! runs it on a thread of its own, where this crate's `thread_local!` state
 //! (the executor, the socket table, the heap) is a different, empty copy. So
@@ -26,7 +26,7 @@
 //! Windows' inherited Ctrl-C ignore flag keeps CTRL_C from reaching any
 //! handler at all. SIGTERM and CTRL_BREAK are not affected.
 //!
-//! `pub`, unlike [`crate::time`], so the integration tests under
+//! `pub`, unlike `crate::time`, so the integration tests under
 //! `crates/nova-runtime/tests/` can drive it. Each process-global scenario
 //! there is its own test binary, because neither the install nor the flag can
 //! be undone within one process.
diff --git a/crates/nova-runtime/src/task.rs b/crates/nova-runtime/src/task.rs
index dc32d225..25b6df23 100644
--- a/crates/nova-runtime/src/task.rs
+++ b/crates/nova-runtime/src/task.rs
@@ -11,14 +11,14 @@
 //! construction rather than by convention: there is no API here for a task
 //! to migrate between threads. See ADR 0009.
 //!
-//! No wakers: a task that returns [`POLL_PENDING`] is re-queued for another
-//! turn unless it staged a park (see [`Wait`]), in which case it waits in the
+//! No wakers: a task that returns `POLL_PENDING` is re-queued for another
+//! turn unless it staged a park (see `Wait`), in which case it waits in the
 //! park set instead until a deadline or another task's completion -- the
 //! executor's only two wake sources -- moves it back. Both are scheduled by
 //! the executor itself, not registered as an arbitrary callback the awaited
 //! resource invokes, which is what "no wakers" still means once parking
 //! exists. That makes interleaving between ready tasks deterministic by
-//! construction, which is what lets [`nova_rt_task_block_on`]'s round-robin
+//! construction, which is what lets `nova_rt_task_block_on`'s round-robin
 //! order be pinned by a test rather than merely observed.
 
 use crate::gc;
@@ -44,7 +44,7 @@ use std::time::{Duration, Instant};
 /// function's boundary at all -- it aborts the whole process on the spot,
 /// regardless of the workspace's unwind panic strategy. Some of this module's
 /// diagnostics are panics that a caller is meant to be able to observe --
-/// [`nova_rt_task_take_output`]'s take-once check, and [`poll_one`]'s
+/// [`nova_rt_task_take_output`]'s take-once check, and `poll_one`'s
 /// rejection of a poll status the ABI does not define -- and each has to leave
 /// the `#[no_mangle]` entry point it starts under. Declaring the ABI
 /// `"C-unwind"` permits that, and every entry point here (this indirect call
@@ -63,7 +63,7 @@ use std::time::{Duration, Instant};
 /// panic must therefore either be provably unable to (`nova_rt_check_bounds`
 /// and `nova_rt_panic_str` both `abort`, not unwind) or catch it before
 /// returning. Every diagnostic in this module that a *well-formed compiled
-/// Nova program* can reach therefore goes through [`abort_with`] instead of
+/// Nova program* can reach therefore goes through `abort_with` instead of
 /// panicking; the panics named above are reachable only from a Rust caller or
 /// from a compiler bug (see each one's own doc comment). The
 /// permission this ABI grants exists for the Rust-side entry points below, not
@@ -1353,7 +1353,7 @@ fn report_deadlock() -> ! {
 /// `{ poll_code, state }` block, and:
 ///
 /// - `poll_code` ([`FUTURE_SLOT_POLL`]) must be a non-null [`PollFn`] address
-///   (see [`read_future`] for why null is undefined behaviour here, not a
+///   (see `read_future` for why null is undefined behaviour here, not a
 ///   later fault);
 /// - `state` ([`FUTURE_SLOT_STATE`]) must point to a live, writable block of
 ///   at least `(STATE_SLOT_TEMPS + n_temps) * 8` bytes, and never fewer than
@@ -1367,7 +1367,7 @@ fn report_deadlock() -> ! {
 ///   what `nova_rt_alloc` does): a heap-valued output written to
 ///   [`STATE_SLOT_OUTPUT`] is kept alive by tracing through the state object,
 ///   so an unscanned state object would let it be collected (see
-///   [`poll_one`]).
+///   `poll_one`).
 #[no_mangle]
 pub unsafe extern "C-unwind" fn nova_rt_task_spawn(future: *mut u8) -> i64 {
     // SAFETY: forwarding this function's own contract.
@@ -1375,9 +1375,9 @@ pub unsafe extern "C-unwind" fn nova_rt_task_spawn(future: *mut u8) -> i64 {
 }
 
 /// Drive this thread's executor to quiescence and return `future`'s output.
-/// See [`run_to_completion`] for exactly what "quiescence" means here.
+/// See `run_to_completion` for exactly what "quiescence" means here.
 ///
-/// `"C-unwind"`: see [`PollFn`]'s doc comment. [`poll_one`]'s status
+/// `"C-unwind"`: see [`PollFn`]'s doc comment. `poll_one`'s status
 /// diagnostic leaves through this function's `resume_unwind` below, so this is
 /// the boundary that permission is needed at.
 ///
@@ -1387,7 +1387,7 @@ pub unsafe extern "C-unwind" fn nova_rt_task_spawn(future: *mut u8) -> i64 {
 /// to be unwound *through* that frame to reach any handler. `std/task`'s
 /// `block_on` makes this reachable from ordinary Nova source (`async fn f() {
 /// block_on(g()) }` compiles), which is exactly why the diagnostic is an
-/// [`abort_with`] and not a `panic!`.
+/// `abort_with` and not a `panic!`.
 ///
 /// # Safety
 /// `future` must satisfy [`nova_rt_task_spawn`]'s contract exactly -- same
@@ -1398,7 +1398,7 @@ pub unsafe extern "C-unwind" fn nova_rt_task_spawn(future: *mut u8) -> i64 {
 ///
 /// # Panics
 /// If any polled task's poll function returns a status that is neither
-/// [`POLL_PENDING`] nor [`POLL_READY`] (see [`poll_one`]).
+/// [`POLL_PENDING`] nor [`POLL_READY`] (see `poll_one`).
 #[no_mangle]
 pub unsafe extern "C-unwind" fn nova_rt_task_block_on(future: *mut u8) -> i64 {
     if IN_BLOCK_ON.with(|in_block_on| in_block_on.get()) {
@@ -1460,10 +1460,10 @@ unsafe fn task_id_of(future: *mut u8, who: &str) -> i64 {
 /// entry point in this module means a caller never has to know which of
 /// them can panic; `is_done`/`take_output`'s internal helpers do, on an
 /// unknown task id, and so does resolving `future` itself (see
-/// [`task_id_of`]).
+/// `task_id_of`).
 ///
 /// # Safety
-/// `future` must be a valid future fat pointer (see [`read_future`]). One
+/// `future` must be a valid future fat pointer (see `read_future`). One
 /// this thread never spawned ends the process rather than answering.
 #[no_mangle]
 pub unsafe extern "C-unwind" fn nova_rt_task_is_done(future: *mut u8) -> i8 {
@@ -1479,7 +1479,7 @@ pub unsafe extern "C-unwind" fn nova_rt_task_is_done(future: *mut u8) -> i8 {
 /// true. **Only `block_on`'s root still has that root when it completes**, and
 /// `run_to_completion` takes it itself; every other task's root is released at
 /// completion, so taking its output panics, naming that cause. A second take,
-/// or a take before completion, panics too -- see [`take_output_internal`].
+/// or a take before completion, panics too -- see `take_output_internal`.
 ///
 /// `"C-unwind"`: see [`nova_rt_task_is_done`]'s doc comment.
 ///
@@ -1524,16 +1524,16 @@ pub fn output_bits(id: i64) -> i64 {
 }
 
 /// End the executor's claim on the task named by `future`'s state object.
-/// See [`release_internal`] for why this exists next to
+/// See `release_internal` for why this exists next to
 /// [`nova_rt_task_take_output`] rather than instead of it, and why calling it
 /// twice is a no-op rather than a diagnostic.
 ///
 /// `"C-unwind"`: see [`nova_rt_task_is_done`]'s doc comment.
 ///
 /// # Safety
-/// `future` must be a valid future fat pointer (see [`read_future`]). One
+/// `future` must be a valid future fat pointer (see `read_future`). One
 /// this thread never spawned ends the process rather than releasing the
-/// wrong task (see [`task_id_of`]).
+/// wrong task (see `task_id_of`).
 #[no_mangle]
 pub unsafe extern "C-unwind" fn nova_rt_task_release(future: *mut u8) {
     // SAFETY: forwarding this function's own contract.
@@ -1662,9 +1662,9 @@ pub(crate) fn build_future(
 /// ever having yielded.
 ///
 /// Builds exactly the layout [`nova_rt_task_spawn`] documents and
-/// `async_lower.rs` independently emits, via [`build_future`] -- see its doc
-/// comment for why that layout now has exactly one home. [`poll_yield_once`]
-/// is the poll function and [`YIELD_STATE_SIZE`] the state size. Reproducing a
+/// `async_lower.rs` independently emits, via `build_future` -- see its doc
+/// comment for why that layout now has exactly one home. `poll_yield_once`
+/// is the poll function and `YIELD_STATE_SIZE` the state size. Reproducing a
 /// layout the compiler also emits is a silent miscompile when it is wrong,
 /// which is why `the_yield_futures_layout_is_the_one_the_abi_declares` asserts
 /// the tracked `(size, scan)` of both allocations rather than only the words
diff --git a/crates/nova-typeck/src/check/items.rs b/crates/nova-typeck/src/check/items.rs
index d2260308..b5bfdc82 100644
--- a/crates/nova-typeck/src/check/items.rs
+++ b/crates/nova-typeck/src/check/items.rs
@@ -226,7 +226,7 @@ pub fn check_program_shared(
 /// ids moved to where the full check numbers them (5.4, spec
 /// `docs/superpowers/specs/2026-11-14-phase-5-4-mir-design.md` §5, ADR
 /// 0057). With `S` std's definitions, `D` the program's and `P` its
-/// closures and wrappers ([`Shift`]): every id below `S` moves up by `D`,
+/// closures and wrappers (`Shift`): every id below `S` moves up by `D`,
 /// every closure's or wrapper's, `S` and up, by `D + P`, past the
 /// program's, and a lifted function's name `closure$N` or `fnval$N` takes
 /// its new id; nothing else changes. std's functions go after the
````

- [ ] **Step 3: The green.** Each a command of its own:

  ```sh
  dfchk "Task 10 Step 3, before cargo doc"
  RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps > "$P/exec67/t10-green.txt" 2>&1; echo "exit $?"; grep -c '^warning\|^error' "$P/exec67/t10-green.txt"; tail -n 1 "$P/exec67/t10-green.txt" | sed "s|$PWD|<the repository>|"
  git grep -n 'rustdoc::' -- '*.rs'
  cleantmp; dfchk "Task 10 Step 3, before stability and security"
  S --test stability --test security > "$P/exec67/t10-tests.txt" 2>&1; echo "exit $?"; grep '^test result' "$P/exec67/t10-tests.txt"
  ```

  then the checks (Conventions), with this step's labels and prefix `10`.
  Expected: `exit 0`, `0` and `Generated <the repository>/target/doc/nova_ast/index.html
  and 23 other files` (24 crates documented, the two binaries among them;
  3.92 to 5.2 s at the split); `crates/nova-cli/src/cmd/run.rs:66:#[allow(rustdoc::invalid_html_tags)]`
  alone (`BuildCmd`'s, the one rustdoc lint allowed in the workspace);
  `exit 0`, then `test result: ok. 20 passed; ...` (`security.rs`) and
  `test result: ok. 3 passed; ...` (`stability.rs`:
  `every_commands_help_matches_its_snapshot` among them, so `nova build
  --help` is unchanged, decision 12), in that order: cargo runs the test
  targets by name, `security` before `stability`, whatever the order of
  the `--test` flags (the replay's finding 3);
  the checks: `exit 0` and `0`; `cargo fmt` `exit 0`; both Clippy commands
  `exit 0` and `0`; `diffrule: 57 .rs files differ outside
  crates/nova-cli/tests/security.rs; comment lines +852 -61; attributes
  added 23` and `diffrule: ok 57 files` (the 23rd "attribute" `BuildCmd`'s
  allow); the lock `b21f30d1...`; `0`. As the split's at `3451834a`. Any
  other output: stop, record it in the ledger, and ask the main session
  before going on; a test failing outside the task's blocks is decision
  33's. The replay printed each line as here, the two `test result` lines
  in the order above (2026-12-20): `cargo doc` `Finished` in 5.37 s (5.40 s
  wall); `security` 1.23 s and `stability` 0.24 s; both Clippy commands
  6.04 and 1.64 s; 16,460 to 16,567 MiB; its commit `b704a446`, Step 4's
  `git diff --stat` empty. Then `cleantmp`.
- [ ] **Step 4: Commit.** The message:

```sh
cat > "$P/exec67/msg-67-t10.txt" <<'EOF'
docs: rustdoc's warnings fixed

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  Then `git add -A`; `git status --short` lists 14 `M`; `git commit -F
  "$P/exec67/msg-67-t10.txt"`; `git diff --stat 3451834a HEAD -- .
  ':(exclude)docs/superpowers'` prints nothing.

### Task 11: cargo doc with warnings denied, in the Clippy job, and rule 9

**Files:** modify `crates/nova-cli/tests/security.rs` (the tests block, +49
-1: rule 9 in `the_workflows_are_pinned_read_only_and_wired`, and its doc
naming it); `.github/workflows/ci.yml` (the code block, +8: after the Clippy
job's two runs, a five-line comment and `- run: cargo doc --locked
--workspace --no-deps` with `env:` `RUSTDOCFLAGS: -D warnings`).

- [ ] **Step 1: The tests.** `patch_block t11-tests` (the block below), then
  `git status --short`. Expected: nothing; ` M
  crates/nova-cli/tests/security.rs` alone.

<!-- patch t11-tests -->
````diff
diff --git a/crates/nova-cli/tests/security.rs b/crates/nova-cli/tests/security.rs
index b87f6935..d98d7670 100644
--- a/crates/nova-cli/tests/security.rs
+++ b/crates/nova-cli/tests/security.rs
@@ -2537,12 +2537,60 @@ fn workflow_problems(root: &Path, workflows: &BTreeMap<String, String>) -> Vec<S
             }
         }
     }
+    // 9. The Clippy job documents the workspace with rustdoc's warnings
+    // denied, in a step after its two Clippy runs (6.7a's spec
+    // `docs/superpowers/specs/2026-12-19-phase-6-7a-missing-docs-design.md`,
+    // §3.6).
+    const RUSTDOC: &str = "cargo doc --locked --workspace --no-deps";
+    const DENIED: &str = "RUSTDOCFLAGS: -D warnings";
+    match job_of(&ci, "clippy") {
+        None => problems.push(String::from("ci.yml: rule 9: no job `clippy`")),
+        Some(at) => {
+            let runs = |what: &dyn Fn(&str) -> bool| -> Vec<usize> {
+                under(&ci, at)
+                    .into_iter()
+                    .filter(|&i| matches!(key_value(ci[i]), Some(("run", v)) if what(v)))
+                    .collect()
+            };
+            let clippy = runs(&|v| v.starts_with("cargo clippy "));
+            match runs(&|v| v == RUSTDOC)[..] {
+                [step] => {
+                    let env: Vec<&str> = child(&ci, Some(step), "env")
+                        .map(|e| under(&ci, e).into_iter().map(|j| ci[j].trim()).collect())
+                        .unwrap_or_default();
+                    if !env.contains(&DENIED) {
+                        problems.push(format!(
+                            "ci.yml:{}: rule 9: the Clippy job's `{RUSTDOC}` has the env \
+                             {env:?}, without `{DENIED}`",
+                            step + 1
+                        ));
+                    }
+                    if clippy.len() != 2 || clippy.iter().any(|&c| c > step) {
+                        problems.push(format!(
+                            "ci.yml:{}: rule 9: the Clippy job's `{RUSTDOC}` is not after \
+                             its two Clippy runs (at lines {})",
+                            step + 1,
+                            list(&clippy.iter().map(|c| c + 1).collect::<Vec<_>>())
+                        ));
+                    }
+                }
+                ref steps => problems.push(format!(
+                    "ci.yml:{}: rule 9: the job `clippy` runs `{RUSTDOC}` {} times, not \
+                     once, with `{DENIED}` in its step's `env:`",
+                    at + 1,
+                    steps.len()
+                )),
+            }
+        }
+    }
     problems
 }
 
 /// The workflows are read-only but where a job writes, every action is
 /// pinned by its commit, and the dependency check, the advisories and the
-/// attestations are wired as the spec has them (§3.8 to §3.12, R30).
+/// attestations are wired as the spec has them (§3.8 to §3.12, R30); and
+/// the Clippy job runs rustdoc with its warnings denied (6.7a's spec,
+/// §3.6).
 #[test]
 fn the_workflows_are_pinned_read_only_and_wired() {
     let root = root();
````

- [ ] **Step 2: Their failure.** Each a command of its own:

  ```sh
  cleantmp; dfchk "Task 11 Step 2, before security"
  S --test security > "$P/exec67/t11-red.txt" 2>&1; echo "exit $?"
  grep '^test result\|^test .* FAILED$' "$P/exec67/t11-red.txt"
  grep -A2 'panicked at' "$P/exec67/t11-red.txt" | sed 's/^thread .* panicked at/panicked at/'
  ```

  Expected: `exit 101`; `test the_workflows_are_pinned_read_only_and_wired
  ... FAILED` and `test result: FAILED. 19 passed; 1 failed; ...`; then:

  ```
  panicked at crates/nova-cli/tests/security.rs:2610:5:
  1 breach(es) of the workflows' rules (spec §3.9):
  ci.yml:450: rule 9: the job `clippy` runs `cargo doc --locked --workspace --no-deps` 0 times, not once, with `RUSTDOCFLAGS: -D warnings` in its step's `env:`
  ```

  as the split's at `6984afb5` (`$P/split67/runs/t11-tests/red.txt`) and
  part 3's before the step: the job's line, no step yet. **The 19 that
  pass** are Task 1's and 6.6's, their subjects unchanged; rule 9's own
  forms are mutants W1 to W3 (decision 31). Any other output: stop, record
  it in the ledger, and ask the main session before going on. The replay
  printed each line as here (2026-12-20), `finished in 1.25s`. Then
  `cleantmp`.
- [ ] **Step 3: The code.** `patch_block t11-code` (the block below), then
  `git status --short`. Expected: nothing; ` M .github/workflows/ci.yml`
  and ` M crates/nova-cli/tests/security.rs`.

<!-- patch t11-code -->
````diff
diff --git a/.github/workflows/ci.yml b/.github/workflows/ci.yml
index 3a01d617..22eff767 100644
--- a/.github/workflows/ci.yml
+++ b/.github/workflows/ci.yml
@@ -467,6 +467,14 @@ jobs:
       # Selfhost job runs it); naming it lints it. Passing both flags in
       # one command would not: `--all-targets` wins.
       - run: cargo clippy --locked --all-features --test selfhost -- -D warnings
+      # rustdoc's own lints (broken and private intra-doc links, bad HTML,
+      # bare URLs, bad code blocks) on every crate's docs, the binaries'
+      # private items included, with each system's `cfg` regions, as Clippy
+      # reads them; denied as `RUSTFLAGS` denies the MSRV job's warnings
+      # (ADR 0070).
+      - run: cargo doc --locked --workspace --no-deps
+        env:
+          RUSTDOCFLAGS: -D warnings
 
   msrv:
     name: MSRV (1.78)
````

- [ ] **Step 4: The green.** Each a command of its own:

  ```sh
  cleantmp; dfchk "Task 11 Step 4, before security"
  S --test security > "$P/exec67/t11-green.txt" 2>&1; echo "exit $?"; grep '^test result' "$P/exec67/t11-green.txt"
  python3 -I -c 'import yaml; print(yaml.safe_load(open(".github/workflows/ci.yml"))["jobs"]["clippy"]["steps"][-1])'
  git diff --numstat 07027df9 HEAD -- .github; git diff --numstat -- .github
  dfchk "Task 11 Step 4, before cargo doc"
  RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps > "$P/exec67/t11-doc.txt" 2>&1; echo "exit $?"; grep -c '^warning\|^error' "$P/exec67/t11-doc.txt"
  ```

  then the checks (Conventions), with this step's labels and prefix `11`.
  Expected: `exit 0` and `test result: ok. 20 passed; ...`; `{'run':
  'cargo doc --locked --workspace --no-deps', 'env': {'RUSTDOCFLAGS': '-D
  warnings'}}` (PyYAML reads the step as GitHub will, part 3's reading);
  nothing from the first `numstat` (no workflow committed yet) and, from
  the second, `8`, `0` and `.github/workflows/ci.yml`, tab-separated; `exit 0` and `0`, the step's
  command as CI runs it; the checks as at Task 10 (the diff rule's
  figures unchanged: no `.rs` file but `security.rs`). As the split's at
  `e343f480`. Any other output: stop, record it in the ledger, and ask the
  main session before going on; a test failing outside the task's blocks
  is decision 33's. The replay printed each line as here (2026-12-20):
  `security` 1.25 s; `cargo doc` 1.32 s; both Clippy commands 0.56 and
  0.09 s; 16,460 MiB; its commit `87198d8c`, Step 5's `git diff --stat`
  empty. Then `cleantmp`.
- [ ] **Step 5: Commit.** The message:

```sh
cat > "$P/exec67/msg-67-t11.txt" <<'EOF'
ci: cargo doc with warnings denied, in the Clippy job

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  Then `git add -A`; `git status --short` lists 2 `M`; `git commit -F
  "$P/exec67/msg-67-t11.txt"`; `git diff --stat e343f480 HEAD -- .
  ':(exclude)docs/superpowers'` prints nothing.

### Task 12: ADR 0070, 6.7 in three pull requests, CONTRIBUTING and the notes for 6.7a

**Files:** create `docs/adr/0070-rust-docs-and-6-7-in-three.md` (358 lines:
Status with L1 to L8 and the answers in the user's words; Context;
Decision in thirteen sections, §9 the departures and §10 the figures;
Consequences; References, this plan's path among them); modify
`CHANGELOG.md` (`[Unreleased]`, under Added, one bullet ending "(6.7a, ADR
0070)"), `CONTRIBUTING.md` (`:48-52`: `RUSTDOCFLAGS="-D warnings" cargo doc
--workspace --no-deps` beside the Clippy commands, and the rule's line),
`docs/phase-6-plan.md` (the 6.7a note after 6.7's entry),
`nova-spec/00-MASTER-SPEC.md` (a note under Phase 6) and
`docs/adr/0062-phase-6-scope.md` (a note under decision 6): dated notes,
not edits (spec §8). 6 files, 414 lines added, 2 removed. No build or test
reads them (decision 25): the suite does not run; Task 13's holds them.
They come before the review (spec §7), so the review reads them too.

- [ ] **Step 1: The message and the records' scripts.**

```sh
cat > "$P/exec67/msg-67-t12.txt" <<'EOF'
docs: ADR 0070, 6.7 in three pull requests, CONTRIBUTING and the notes for 6.7a

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  `redate.sh`, the records' own days (decision 24; 6.6's, its records set
  alone, for 6.7a's four places and five lines of history):

```sh
cat > "$P/exec67/redate.sh" <<'NOVA_67_EOF'
#!/usr/bin/env bash
# redate.sh [--check] DATE: date Task 12's records DATE (YYYY-MM-DD, the
# commit's day in UTC), as 6.6's ruling (u) has it and the spec's §8 asks:
# ADR 0070's Status and each dated note take the day of the commit that
# writes them. The split carries the placeholder 2026-12-.. in each place;
# this script writes DATE there. 6.6's redate.sh, its records set alone, for
# 6.7a's four places and history:
#   ADR 0070's Status, "Accepted (DATE). Branch `...`"; the plan's 6.7a note,
#   "**Amended DATE (6.7a, branch `...`,"; and the notes "**Amended DATE
#   (branch `...`, ADR" in the master spec and ADR 0062. The CHANGELOG's
#   entry and CONTRIBUTING.md carry no day.
# Each place is found by the words around it, never by its date alone, and
# rewritten whatever date (or placeholder) it holds, so the script can run
# again; with --check nothing is written, and a place holding the
# placeholder or another day fails. Then it checks, against 07027df9 (main,
# the spec commit's parent; the spec commit changes no record), over the six
# records alone: each place holds DATE; no line the records remove holds a
# date; and every other date in the lines they add is history, each found by
# its own words and exactly as written, whatever DATE is: in ADR 0070 the
# spec's approval, the prototype's measures and the user's decisions; in the
# plan's note L1's day and the prototype's measures, all 2026-12-19. On
# 2026-12-19 the history's day is a record's own too: only the words tell
# them apart. Dates in file names (DATE-phase-...) are names, not dates. A
# removed line that holds a date is named by its file and the date, never by
# its text. Run from the repository's root, after the records' block is
# applied, before or after its commit. BASE70 names another base (the
# draft's own test in a scratch repository).
set -euo pipefail
MODE=write
if [ "${1:-}" = --check ]; then MODE=check; shift; fi
D=${1:-}
[[ $D =~ ^20[0-9][0-9]-[01][0-9]-[0-3][0-9]$ ]] && [ "$(date -u -d "$D" +%F 2>/dev/null)" = "$D" ] ||
  { echo "redate: not a date: $D" >&2; exit 1; }
MODE=$MODE D=$D python3 - <<'PY'
import collections, os, re, subprocess, sys
D, MODE = os.environ["D"], os.environ["MODE"]
BASE = os.environ.get("BASE70", "07027df9")
DATE = r"\d{4}-\d{2}-\d{2}"
OWN = r"\d{4}-\d{2}-\d{2}|2026-12-\.\."
B = re.escape("`claude/loving-archimedes-frtf5q-67a`")
ADR, PLAN, CL, CO = ("docs/adr/0070-rust-docs-and-6-7-in-three.md", "docs/phase-6-plan.md", "CHANGELOG.md",
                     "CONTRIBUTING.md")
MS, A62 = "nova-spec/00-MASTER-SPEC.md", "docs/adr/0062-phase-6-scope.md"
NOTE = r"(?m)^([ \t]*\*\*Amended )(%s)( \(branch %s, ADR)$" % (OWN, B)
FILES = [ADR, CL, CO, PLAN, MS, A62]
PLACES = [
    ("ADR 0070's Status", ADR, r"(?m)^(Accepted \()(%s)(\)\. Branch %s)$" % (OWN, B), 1),
    ("the plan's 6.7a note", PLAN, r"(?m)^(\*\*Amended )(%s)( \(6\.7a, branch %s,)$" % (OWN, B), 1),
    (f"the note in {MS}", MS, NOTE, 1),
    (f"the note in {A62}", A62, NOTE, 1),
]
# History, each by its words: (file, pattern whose groups are its dates, the dates in order, how many).
G = "(%s)" % DATE
HISTORY = [
    (ADR, r"which the user approved on %s with R1 to R15\)" % G, ("2026-12-19",), 1),
    (ADR, r"machine on %s, and name no CI run of this pull request" % G, ("2026-12-19",), 1),
    (ADR, r"The user's decisions, all of %s, quoted in the user's words" % G, ("2026-12-19",), 1),
    (PLAN, r"by the user's L1 of %s,\nwhere this entry has two" % G, ("2026-12-19",), 1),
    (PLAN, r"measured in the prototype on Linux on %s\. This plan's" % G, ("2026-12-19",), 1),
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
    found = list(re.finditer(rx, texts[path]))
    got = [m.groups() for m in found]
    ok = got == [dates] * count
    bad += not ok
    shown = "; ".join(", ".join(g) for g in got) or "NOT FOUND"
    print(f"redate: history in {path}, /{rx.replace(DATE, 'DATE')}/: {shown}"
          + ("" if ok else f"  <- FAILED, expected {', '.join(dates)} x{count}"))
    t = texts[path]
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
print("redate: ok" if not bad else "redate: FAILED")
sys.exit(1 if bad else 0)
PY
NOVA_67_EOF
```

  `cites70.py`, every `path:line` the records add, each with the words its
  lines must hold, and every path they name (the prototype's `cites67.py`,
  its rows the records' ten citations):

```sh
cat > "$P/exec67/cites70.py" <<'NOVA_67_EOF'
#!/usr/bin/env python3
"""cites70.py: the citation check of 6.7a's records (6.6's cites69.py, its
copy adapted: BASE, RECORDS, ROWS, NOT_PATHS, ABSENT), run from the
repository's root.

Usage: python3 -I cites70.py

Every backticked `path:line` (or `:line`, `:a-b`) in the lines the records
add against BASE (07027df9, main, the spec commit's parent; the whole file
for one BASE lacks, ADR 0070), in order, record by record, is a row of ROWS:
(the record, the citation's text, the file it names, words that must occur
in the cited lines), read in the working tree. Each row's file must exist,
its lines must exist, the first and last cited lines must not be blank, and
every word must occur within the cited lines. A citation in a record not in
ROWS, or out of order, fails. Then every backticked path the records add (a
word with a `/`) must exist, but NOT_PATHS (the branch, a path relative to
each crate) and ABSENT. Prints each row and a last line `cites: ok N, paths
M` or `cites: FAILED`.
"""
import glob
import os
import re
import subprocess
import sys

BASE = "07027df9"
ADR, PLAN = "docs/adr/0070-rust-docs-and-6-7-in-three.md", "docs/phase-6-plan.md"
RECORDS = [ADR, "CHANGELOG.md", "CONTRIBUTING.md", PLAN, "nova-spec/00-MASTER-SPEC.md",
           "docs/adr/0062-phase-6-scope.md"]
GATE3 = ["3. **Documentation 100%:** std's documentation tests cover every public",
         "reference's and the book's code blocks run as doc tests."]
DEC6 = ["by the extended documentation tests; Rust, by `missing_docs`, denied",
        "through clippy's `-D warnings`"]
ROWS = [
    (ADR, "`docs/phase-6-plan.md:55-56`", PLAN, ["`missing_docs` denied on every library", "crate;"]),
    (ADR, "`docs/phase-6-plan.md:808-832`", PLAN, ["### 6.7 — Documentation 100%", "Two pull requests, in order",
                                                    "- **6.7a, the measurable parts:**", "- **6.7b, the references:**",
                                                    "`nova-cli` and the", "lint."]),
    (ADR, "`docs/phase-6-plan.md:54-58`", PLAN, GATE3),
    (ADR, "`docs/phase-6-plan.md:333-334`", PLAN, DEC6),
    (ADR, "`docs/adr/0062-phase-6-scope.md:159`", "docs/adr/0062-phase-6-scope.md",
     ["`missing_docs` on the Rust"]),
    (ADR, "`docs/phase-6-plan.md:1008-1011`", PLAN, ["5. **The phase's length.**", "a", "prose sub-phase may split"]),
    (ADR, "`docs/stability.md:65-66`", "docs/stability.md",
     ["- **The Rust crates** (`nova-*` on crates.io)", "their API changes with every release."]),
    (ADR, "`docs/phase-6-plan.md:200-202`", PLAN, ["113 of 832", "and variants not counted."]),
    # The plan's 6.7 note cites the plan's own lines.
    (PLAN, "`:54-58`", PLAN, GATE3),
    (PLAN, "`:333-334`", PLAN, DEC6),
]
NOT_PATHS = {"claude/loving-archimedes-frtf5q-67a", "src/lib.rs", "src/", "//!"}
REPOS = ()
ABSENT = set()


def added(path):
    """The text the records add: the whole file if BASE lacks it, else the
    lines `git diff` adds, working tree against BASE."""
    if subprocess.run(["git", "cat-file", "-e", f"{BASE}:{path}"], capture_output=True).returncode != 0:
        return open(path, encoding="utf-8").read()
    d = subprocess.run(["git", "-c", "core.quotepath=off", "diff", "--no-color", "--no-ext-diff", "-U0", BASE, "--",
                        path], capture_output=True, text=True, encoding="utf-8", check=True).stdout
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
        if not os.path.exists(path):
            print(f"FAIL {cite} ({rec}): {path} does not exist")
            bad += 1
            continue
        lines = open(path, encoding="utf-8").read().split("\n")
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
        n += 1
        print(f"ok {cite} ({path}:{a}-{b}): {len(words)} words")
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
        if not (glob.glob(p) if "*" in p else os.path.exists(p)):
            print(f"FAIL path `{w}`: no such file or directory")
            bad += 1
            continue
        m += 1
    print(f"cites: ok {n}, paths {m}" if not bad else f"cites: FAILED ({bad})")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
NOVA_67_EOF
```

  `recchk70.py`, the hashes and the privacy of the lines the records add,
  that no date placeholder or pending figure is left, and that exactly the
  six records differ (the prototype's `recchk67.py`, 6.6's `recchk69.py`
  adapted, with the repository's own name allowed, 6.6's ruling (ag)):

```sh
cat > "$P/exec67/recchk70.py" <<'NOVA_67_EOF'
#!/usr/bin/env python3
"""recchk70.py [FILE]...: the hash and privacy checks of 6.7a's six records
(6.6's recchk69.py, its copy adapted: MAIN, BRANCH, FILES, no classified
hash), run from the repository's root, before the records commit. It reads
the lines the records add against BASE, HEAD (Task 11's commit) unless
BASE70 names another (every line of an untracked file too), and every line
of each FILE given (the commit's message, its two trailer lines skipped).

hash: every word of 7 to 40 hex digits is a commit on `main` at the
  branch's base (an ancestor of 07027df9) named by 8 characters.
privacy: no local or scratch path, no branch but the records' own, no
  email, no model identifier or session link, no token, and no person's
  name built from git or the owner's login, but in a pull request's
  reference, `<owner>/nova#<number>`, or the repository's own name.
pending: no "(pending)", "pending)" or "filled at execution", no
  `<CI_RUN>`, and no date placeholder `2026-12-..`.
files: exactly the six record files differ from BASE: each of them is
  changed or untracked, and no other file is.
Prints what it found and `recchk: ok` or `recchk: FAILED`. A failing line
is named by its file, its line number and the rule, never by its text.
"""
import os
import re
import subprocess
import sys

BASE = os.environ.get("BASE70", "HEAD")
MAIN = "07027df9"
BRANCH = "claude/loving-archimedes-frtf5q-67a"
FILES = {"docs/adr/0070-rust-docs-and-6-7-in-three.md", "CHANGELOG.md", "CONTRIBUTING.md", "docs/phase-6-plan.md",
         "nova-spec/00-MASTER-SPEC.md", "docs/adr/0062-phase-6-scope.md"}
TRAILERS = {"Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>",
            "Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN"}
CLASSIFIED = {}
PLACEHOLDERS = r"<CI_RUN>|\(pending\)|pending\)|filled at execution|2026-12-\.\."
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
          f"{pulls} pull request references, {len(people)} names built, {len(holders)} pending; "
          f"files {sorted(changed | untracked)}")
    print("recchk: ok" if bad == 0 else f"recchk: FAILED ({bad})")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
NOVA_67_EOF
```

  `thai70.py`, ADR 0070's quotes of the user's words against the spec's
  §11 and this plan's decisions 12 and 13, byte for byte (the prototype's
  `thai67.py`, reading this plan in place of the main session's record):

```sh
cat > "$P/exec67/thai70.py" <<'NOVA_67_EOF'
#!/usr/bin/env python3
"""thai70.py: ADR 0070's quotes of the user's words, byte for byte (the
prototype's thai67.py, reading the committed plan in place of the main
session's record, as 6.6's thai69.py read its plan). Run from the
repository's root, PLAN set (the env file's: this plan).

The quotes' sources: the spec's §11 for L1 to L8 (each "**Ln**" then its
quote) and its answers on R10, R7 and the spec ("**On R10**", "**On R7**",
"**On the spec:**", each then its quote); this plan's decisions for the
answer on `BuildCmd`'s warnings and on U2 and U3 (their leads below, each
then its quote). In ADR 0070 each L's quote follows its label, `**Ln**`;
R10's follows "on R10,", R7's "On R7,", the approval's "the spec,",
BuildCmd's "help text,", U2/U3's "`#[doc(hidden)]`,": each must be there
once, the same bytes. Every run of Thai in ADR 0070 must lie inside one of
those quotes or the intro's "(แนะนำ)". Prints a line a quote and
`thai: ok 13` or `thai: FAILED`."""
import os
import re
import sys

SPEC = "docs/superpowers/specs/2026-12-19-phase-6-7a-missing-docs-design.md"
ADR = "docs/adr/0070-rust-docs-and-6-7-in-three.md"
THAI = re.compile("[฀-๿]+")
spec = open(SPEC, encoding="utf-8").read()
plan = open(os.environ["PLAN"], encoding="utf-8").read()
adr = open(ADR, encoding="utf-8").read()
sec = spec[spec.index("\n## 11. Decisions\n"):spec.index("\n## 12. Gate\n")]
dec = plan[plan.index("\n## Decisions\n"):plan.index("\n### Before Task 0")]
QUOTE = r'\s+("[^"]*[฀-๿][^"]*")'


def one(text, lead, what):
    m = re.findall(re.escape(lead) + QUOTE, text)
    if len(m) != 1:
        print(f"FAIL {what}: {len(m)} quotes after {lead!r} in its source")
        return None
    return re.sub(r"\s+", " ", m[0])


sources = [(f"L{n}", one(sec, f"**L{n}**", f"L{n}"), rf"\*\*L{n}\*\*\s+") for n in range(1, 9)]
sources += [("R10", one(sec, "**On R10** (today's rustdoc warnings):", "R10"), r"on R10,\s+"),
            ("R7", one(sec, "**On R7** (the binaries' docs):", "R7"), r"On R7,\s+"),
            ("spec", one(sec, "**On the spec:**", "spec"), r"the spec,\s+"),
            ("BuildCmd", one(dec, "**The user on `BuildCmd`'s seven warnings** (2026-12-19),", "BuildCmd"),
             r"help text,\s+"),
            ("U2/U3", one(dec, "**The user on U2 and U3** (2026-12-19),", "U2/U3"), r"`#\[doc\(hidden\)\]`,\s+")]
bad, quotes = 0, []
flat = re.sub(r"\s+", " ", adr)
for label, q, lead in sources:
    if q is None:
        bad += 1
        continue
    quotes.append(q)
    lead = lead.replace(r"\s+", " ")
    found = len(re.findall(lead + re.escape(q), flat))
    ok = found == 1
    bad += not ok
    print(f"{'ok' if ok else 'FAIL'} {label}: {len(q.encode('utf-8'))} bytes, in ADR 0070 {found} time(s)")
spans = [(m.start(), m.end()) for q in quotes + ['"(แนะนำ)"'] for m in re.finditer(re.escape(q), flat)]
stray = [m.group(0) for m in THAI.finditer(flat) if not any(a < m.start() and m.end() < b for a, b in spans)]
if stray:
    print(f"FAIL Thai outside the quotes in ADR 0070: {len(stray)} runs")
    bad += 1
print(f"thai: ok {len(quotes)}" if not bad else f"thai: FAILED ({bad})")
sys.exit(1 if bad else 0)
NOVA_67_EOF
```

  Then `bash -n "$P/exec67/redate.sh"; echo "exit $?"` and `python3 -I -m
  py_compile "$P/exec67/cites70.py" "$P/exec67/recchk70.py"
  "$P/exec67/thai70.py"; echo "exit $?"`. Expected: `exit 0` twice. This
  plan's draft ran `redate.sh` in a scratch repository on `07027df9`'s and
  `21417392`'s six records: the placeholder fails, the write prints each
  place and history line, a wrong day fails, and the day written passes,
  2026-12-19 (history's own day) among them; and `thai70.py` on
  `21417392`'s ADR 0070, the spec and this draft, `thai: ok 13`. The replay
  wrote the five here-documents from the committed plan, each script byte
  for byte this draft's, and printed `exit 0` twice (2026-12-20).
  `cites70.py` and `recchk70.py` are the prototype's, which printed `cites:
  ok 10, paths 13` and `recchk: ok` on the records before the References
  line (decision 16).
- [ ] **Step 2: The records.** `patch_block t12-records` (the block below),
  then `git status --short`. Expected: nothing; five ` M` lines and `??
  docs/adr/0070-rust-docs-and-6-7-in-three.md`.

<!-- patch t12-records -->
````diff
diff --git a/CHANGELOG.md b/CHANGELOG.md
index 9b02457a..33929fff 100644
--- a/CHANGELOG.md
+++ b/CHANGELOG.md
@@ -138,6 +138,9 @@ changes yet.
 - **Attestations** for every file a release publishes, from the next
   release on, and in `SECURITY.md` how to verify them with `gh
   attestation verify` (6.6, ADR 0069).
+- **Every public item of the Rust library crates is documented,** and the
+  build requires it: `missing_docs` is denied at each library's root, and
+  CI checks the docs with rustdoc, warnings denied (6.7a, ADR 0070).
 
 ### Changed
 
diff --git a/CONTRIBUTING.md b/CONTRIBUTING.md
index 8be30f4d..4019cc9f 100644
--- a/CONTRIBUTING.md
+++ b/CONTRIBUTING.md
@@ -47,9 +47,12 @@ Use conventional commits: `feat:`, `fix:`, `chore:`, `docs:`, `refactor:`, `test
 
 - `cargo fmt` and `cargo clippy --all-targets --all-features -- -D warnings` must pass, and
   `cargo clippy --all-features --test selfhost -- -D warnings`, since
-  `--all-targets` skips that target
+  `--all-targets` skips that target, and
+  `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`
 - No `unwrap()` outside tests
-- All public items have rustdoc
+- Every public item of a library crate has a doc comment, which
+  `#![deny(missing_docs)]` at its root requires: one line for a field or
+  variant, saying what it holds (ADR 0070)
 
 ## Two compilers
 
diff --git a/docs/adr/0062-phase-6-scope.md b/docs/adr/0062-phase-6-scope.md
index fe2ea852..0cd96915 100644
--- a/docs/adr/0062-phase-6-scope.md
+++ b/docs/adr/0062-phase-6-scope.md
@@ -160,6 +160,12 @@ on the page.
    library crates; an error-code index, each rendered diagnostic linking
    to its entry (the master spec's §5.3); a language reference, the CLI and
    `nova.toml` references, and a book.
+   **Amended 2026-12-.. (branch `claude/loving-archimedes-frtf5q-67a`, ADR
+   0070):** the plan's 6.7 is three pull requests, by the user's L1:
+   6.7a, `missing_docs` on the Rust library crates; 6.7b, the error index,
+   the link and `std/dom`; 6.7c, the references. The lint is denied at
+   each of the 22 libraries' roots, by L5, not through Clippy's `-D
+   warnings` alone, and rustdoc checks the docs in CI.
 7. **The audit's in-repository gate is hardening** (P7): a threat model,
    the `unsafe` and dependency inventories, fuzz targets, a dependency
    check in CI and `SECURITY.md`. The external audit is the user's,
diff --git a/docs/adr/0070-rust-docs-and-6-7-in-three.md b/docs/adr/0070-rust-docs-and-6-7-in-three.md
new file mode 100644
index 00000000..9158789a
--- /dev/null
+++ b/docs/adr/0070-rust-docs-and-6-7-in-three.md
@@ -0,0 +1,358 @@
+# ADR 0070 — Rust's docs, and 6.7 in three pull requests
+
+## Status
+
+Accepted (2026-12-..). Branch `claude/loving-archimedes-frtf5q-67a`
+(`docs/superpowers/specs/2026-12-19-phase-6-7a-missing-docs-design.md`,
+which the user approved on 2026-12-19 with R1 to R15), written as 6.7a's
+prototype was built, from `main` at `07027df9`: 6.6 merged at `e5901d9c`
+(Sakeerin/nova#161, ADR 0069), then five Dependabot updates of
+`tools/vscode-nova`, Sakeerin/nova#162 to #166, and their inventory line.
+It carries out the plan's 6.7a as the user's L1 cuts it, "`missing_docs`
+on every library crate, its gaps filled", the Rust part of the plan's
+gate item 3 (`docs/phase-6-plan.md:55-56`), and records L1's split of 6.7
+into three pull requests. There was no draft pull request, by the spec's
+R12; the figures here are local, measured in the prototype on one Linux
+machine on 2026-12-19, and name no CI run of this pull request (§12). It
+names `main`'s commits only.
+
+The user's decisions, all of 2026-12-19, quoted in the user's words, as
+the spec's §11 quotes L1 to L8; where an option's name ends "(แนะนำ)",
+"recommended", the words after it say what was chosen, a Thai name given
+in English:
+- **From 6.7's brainstorm, L1 to L8:** **L1** "แยกเป็น 6.7a และ 6.7b (แนะนำ)"
+  ("split into 6.7a and 6.7b"): the plan's 6.7a, which held both the
+  Rust docs and the error index, splits in two, so 6.7 is three pull
+  requests (§1). **L2** "หน้าละ code (แนะนำ)" ("a page per code"): the
+  error index's link names a page per code on the project site. **L3**
+  "ไม่ใส่ใน 1.0 (แนะนำ)" ("not in 1.0"): no `nova explain` in 1.0. **L4**
+  "Renderer เติมเองจาก code (แนะนำ)" ("the renderer adds it from the
+  code"): the link is added by the renderer from the diagnostic's code,
+  not as a note at each site. L2 to L4 are 6.7b's, recorded here. **L5**
+  "ทุก lib crate, deny ที่ root (แนะนำ)" ("every lib crate, deny at the
+  root"): `#![deny(missing_docs)]` at the root of all 22 library crates,
+  the three unpublished ones included, held by a test; `nova-cli`
+  untouched (§2, §3, §5). **L6** "บรรทัดเดียว บอกสิ่งที่เก็บ (แนะนำ)"
+  ("one line, saying what it holds") (§4). **L7**
+  "Review อ่านทุกบรรทัด + rustdoc ผ่าน (แนะนำ)" ("the review reads every
+  line, and rustdoc passes") (§6, §7). **L8**
+  "เขียน doc ไม่เปลี่ยน visibility (แนะนำ)" ("write the doc, do not change
+  visibility") (§8).
+- **On the spec's draft:** on R10, "แก้ใน commit แยก ถ้าเกิน ~100
+  จุดนำมาถาม (แนะนำ)" ("fixed in a commit of their own; past about 100,
+  brought to the user"): today's rustdoc warnings (§6). On R7,
+  "ตรวจทั้ง workspace รวม binary (แนะนำ)" ("check the whole workspace,
+  the binaries included") (§6). And the spec, "อนุมัติ (แนะนำ)"
+  ("approve"), with R1 to R15.
+- **On the prototype's findings:** on the seven rustdoc warnings in
+  `nova build`'s help text, "ใช้ allow เฉพาะ BuildCmd ไม่แก้ข้อความ help"
+  ("an allow on `BuildCmd` alone; the help text unchanged") (§6). On two
+  slips no check caught, an empty doc and `#[doc(hidden)]`,
+  "เพิ่ม rule ให้ test จับทั้งสอง (แนะนำ)" ("add a rule so the test
+  catches both") (§5).
+
+The prototype was built in four parts on one Linux machine, on a local
+branch from the spec's commit, never pushed, offline: part 1 the 22
+attributes and the counts (the lint's, rustdoc's on `07027df9`, the
+binaries', wasm32's); part 2 the docs, crate by crate, and rustdoc's
+fixes; part 3 the test, the CI step and its rule, the suite, MSRV and
+the mutants; part 4 the three slips part 3's mutants found, and these
+records.
+
+## Context
+
+The plan's 6.7 (`docs/phase-6-plan.md:808-832`) had two pull requests:
+6.7a, the measurable parts, Rust's `missing_docs`, `std/dom` in std's
+documentation, the error index and the link in each diagnostic; 6.7b,
+the references. Its gate is gate item 3 but for the book
+(`docs/phase-6-plan.md:54-58`); its decision 6 held Rust's part "by
+`missing_docs`, denied through clippy's `-D warnings`"
+(`docs/phase-6-plan.md:333-334`), and ADR 0062's decision 6 named
+"`missing_docs` on the Rust library crates"
+(`docs/adr/0062-phase-6-scope.md:159`). Risk 5 allows a prose sub-phase
+to split (`docs/phase-6-plan.md:1008-1011`). At `07027df9`
+`CONTRIBUTING.md` said "All public items have rustdoc", which nothing
+enforced: no manifest or attribute named `missing_docs`, the lint is
+allow-by-default, and with it on rustc reported 755 undocumented public
+items in 14 of the 22 libraries. No workflow ran `cargo doc`. The Rust
+crates' API is not promised (`docs/stability.md:65-66`).
+
+## Decision
+
+### 1. 6.7 in three pull requests (L1, L2 to L4)
+
+In order: **6.7a**, Rust's `missing_docs` and rustdoc in CI, this record;
+**6.7b**, the error index (a page per code, L2), the link in each
+rendered diagnostic, added by the renderer from the code (L4), and the
+language server's, and `std/dom` in std's documentation tests and on its
+site; **6.7c**, the language, CLI and `nova.toml` references, the plan's
+6.7b. Gate item 3 splits with them: 6.7a holds "`missing_docs` denied on
+every library crate"; 6.7b std's documentation tests with `std/dom`, and
+every code's entry and link; 6.7c the references' doc tests; the book's
+is 6.8's. No `nova explain` in 1.0 (L3). 6.7b and 6.7c each have a spec
+of their own, on the user's word.
+
+### 2. The attribute and its place (L5)
+
+`#![deny(missing_docs)]` at the root of the 22 library crates: the 21
+`src/lib.rs` under `crates/` with a library and `std/lib.rs`, the
+unpublished `nova-bundler`, `nova-test` and `nova-playground` among them.
+It stands after the `unsafe_code` attribute (in `nova-runtime`, which has
+none, after its crate doc), with the comment "Every public item has a doc
+comment (ADR 0070).", 45 lines. `deny`, not `warn`: a plain `cargo build`
+and the MSRV job's check fail on a gap, not CI's `-D warnings` alone, so
+decision 6's "through clippy's `-D warnings`" is the root's `deny`, which
+CI's `-D warnings` keeps as before. `forbid` would add nothing that the
+test's rule 2 (§5) does not. No `[lints]` table: it would reach the
+tests, benches and binaries. A root's attribute covers its library and
+that library's `cfg(test)` build, so the Test job and Clippy's
+`--all-targets` hold it on three systems, MSRV under 1.78, and the
+Playground job on wasm32.
+
+### 3. `nova-cli` and `nova-bench-http` (L5)
+
+Untouched. Both are binaries with no library, so "every library crate"
+does not name them, and the lint reaches no item in them: their modules
+are private. Checked with `-W missing_docs`: 0 in each.
+
+### 4. The doc style (L6)
+
+Say what the item holds or does, in the code's terms, in one line where
+one line does it; name a spec or ADR where the rule is not plain from
+the code. A field: what it holds, its unit, order or who sets it if the
+type does not say. A variant: what it stands for, a tuple variant's line
+naming its payload. A method or function: what it returns or does, a
+line more for errors or panics, at most three. No code block or indented
+block, so the doc tests do not change (2 before and after). The 755 took
+830 lines added, 767 of them `///`, the rest §8's layout, in 14 crates:
+`nova-ast` 244, `nova-hir` 149, `nova-lexer` 101, `nova-mir` 97,
+`nova-resolver` 65, `nova-diagnostics` 36, `nova-pm` 30, `nova-parser`
+29, `nova-index` 27, `nova-playground` 14, `nova-runtime` 13,
+`nova-driver` 9, `nova-typeck` 9, `nova-fmt` 7.
+
+### 5. The test (L5)
+
+`every_library_denies_missing_docs`, in
+`crates/nova-cli/tests/security.rs`, on 6.6's reader of crate roots,
+which now gives each root's kind, library or binary; the readers of a
+root's lint and of a `cfg_attr` take the lint's name. **Rule 1:** each
+library root's inner attributes naming `missing_docs` are exactly
+`deny`. **Rule 2:** in a library's sources (its root's directory's `.rs`
+files, test code aside as the `unsafe` scan finds it), nothing else
+names the lint or slips past it:
+- no `allow`, `warn`, `deny` or `forbid` naming it on an item or a
+  module, inner or outer;
+- no `cfg_attr` setting it, at any level: the spec's §3.5 says so, and
+  the first reader took `allow` alone (U1, §11);
+- no empty doc, which the lint takes as a doc: a run of `///` lines on
+  their own, each holding only whitespace, or `#[doc = ""]`; a blank
+  `///` line inside a longer doc is not one (U2, the user's word);
+- no `#[doc(hidden)]`, inner or outer, which the lint does not read past
+  (U3, the user's word).
+
+None of the last three is in the tree. A library added later is found
+as the others are and must deny the lint. The binaries are not read.
+The plan lands the test before the docs with a list, `NOT_YET`, of the
+14 libraries still to document, each crate commit taking its crates off
+and the last removing it; a library on the list must not deny the lint
+yet, so the list cannot go stale. Its units:
+`a_root_lint_is_read_from_its_inner_attributes`, with `missing_docs`
+cases, and `rule_2_reads_the_lint_s_attributes_and_empty_or_hidden_docs`.
+
+### 6. The rustdoc check (L7, R7, R10)
+
+A step of the Clippy job, after its two Clippy runs, on ubuntu, windows
+and macos (R6): `cargo doc --locked --workspace --no-deps` with
+`RUSTDOCFLAGS: -D warnings` in its `env:`. It reads each system's `cfg`
+regions as Clippy does and shares its cache; no new job, action or tool.
+The whole workspace, the binaries' docs included (R7). Rustdoc 1.97.0's
+warn-by-default lints, from `rustdoc -W help`: `bare_urls`,
+`broken_intra_doc_links`, `invalid_codeblock_attributes`,
+`invalid_html_tags`, `invalid_rust_codeblocks`,
+`private_intra_doc_links`, `redundant_explicit_links`; none is
+deny-by-default, and the allow-by-default ones stay off. Not under 1.78
+(R8). **Held by** rule 9 of `the_workflows_are_pinned_read_only_and_wired`:
+the `clippy` job runs the command once, with the variable in its step's
+`env:`, after both Clippy runs.
+
+**Today's warnings** (R10): on `07027df9`, 71 warnings on 69 doc lines,
+under R10's line, so no question went to the user:
+`private_intra_doc_links` 41, `broken_intra_doc_links` 22,
+`invalid_html_tags` 8; `nova-runtime` 57 (its crate doc's links to the
+private `gc`, and module docs written as `//!` whose links resolve in the
+parent's scope), `nova-cli` 8, `nova-resolver` 2, and one each in
+`nova-codegen-wasm`, `nova-driver`, `nova-index` and `nova-typeck`;
+`nova-bench-http` none. 64 are fixed in a commit of their own, each a
+doc-comment change in 61 lines of 14 files: a link to a private or
+unresolved item keeps its backticks and loses its brackets, a
+placeholder or an address goes in backticks, and `nova-cli`'s link names
+the function that exists. The other 7, `invalid_html_tags` on
+`<name>`, `<profile>` and `<path>`, are in `BuildCmd`'s flag docs in
+`crates/nova-cli/src/cmd/run.rs`, which are `nova build --help`'s text,
+held by `crates/nova-cli/tests/snapshots/stability__help_build.snap`: by
+the user's word, `#[allow(rustdoc::invalid_html_tags)]` on `BuildCmd`
+alone, with a two-line comment, and the help text unchanged.
+
+### 7. The review (L7)
+
+The plan's one fresh review reads every new and changed doc line against
+the code it documents, crate by crate (R15): that it says what the item
+holds or does, is true of the code (type, unit, order, who sets it),
+cites a spec or ADR where the rule is not plain, has no code block, and
+§8's diff rule. Its findings are fixed in one pass. The lint and rustdoc
+see that a doc exists and that its links resolve, not that it is true.
+
+### 8. Visibility (L8)
+
+No item's visibility changes, even where a `pub` item has no user
+outside its crate. **Held by** the review's diff rule (R11): outside
+`security.rs`, the pull request's `.rs` diff adds or changes comment
+lines and the 22 attributes alone, and `BuildCmd`'s allow (§6).
+**The layout ruling** (the main session's, part 2): the rule reads modulo
+layout. Thirteen struct-like variants written on one line had their
+fields laid one per line, rustfmt's form with a trailing comma, so each
+field carries its doc (in `nova-ast` 1, `nova-parser` 4,
+`nova-playground` 2, `nova-resolver` 6); rustfmt re-aligned the trailing
+comments of `nova-ast`'s `BinOp` and `UnOp` (20 lines, whitespace alone).
+`git diff -w` shows those layouts and nothing else; the token stream is
+otherwise unchanged.
+
+### 9. Departures
+
+From the plan, and from the spec, each the user's or the main session's
+ruling:
+1. **Three pull requests, not two** (L1, §1): the plan's 6.7a splits into
+   6.7a and 6.7b; its 6.7b becomes 6.7c; its gate splits with them.
+2. **The lint denied at the root,** not "through clippy's `-D warnings`"
+   (L5, §2).
+3. **rustdoc in CI** (L7), a check the plan does not name, with the fixes
+   to today's warnings in the libraries' and the binaries' docs (R7,
+   R10, §6).
+4. **The workflows' test gains rule 9** (R9), beyond 6.6's eight.
+5. **The count:** rustc's 755 in place of the plan's heuristic of 113
+   item-level declarations, fields and variants uncounted
+   (`docs/phase-6-plan.md:200-202`).
+6. **The unpublished libraries included** (L5): 22 libraries, not the 20
+   crates a release publishes, which hold 19 of them and `nova-cli`.
+7. **The layout ruling** (§8): thirteen variants' fields laid one per
+   line, where the spec's diff rule allowed comment lines alone.
+8. **`BuildCmd`'s allow** (§6): a line of code outside the attributes
+   and the test, where the spec's §10 had none, so that `nova build
+   --help` does not change.
+9. **Three rules in the test beyond the spec's** (§5): a `cfg_attr` at
+   any level (the spec's own words, which the first reader missed), no
+   empty doc and no `#[doc(hidden)]` (the user's word).
+10. **The test's size:** 365 lines added and 44 removed in
+    `security.rs`, rule 9 and the three rules included, against the
+    spec's 80 to 120 and 30 to 40 (§10).
+
+### 10. The figures
+
+All local, on one Linux machine, stable 1.97.0, debug builds:
+- **The lint:** with the 22 attributes, rustc's 755 errors, by crate,
+  kind, file and line the research's list exactly: 468 fields, 243
+  variants, 19 methods, 11 constants, 10 associated functions, 2
+  functions, an enum and a struct. `--all-targets`: 1,510, each of the
+  755 twice (the library and its `cfg(test)` build), nothing else. The
+  binaries under `-W missing_docs`: 0. wasm32, the 9 crates the
+  playground builds: 672, the same as Linux's for those crates.
+- **The size,** from `07027df9`, `docs/superpowers` aside: the code,
+  tests and CI add 1,312 lines and remove 138: the attributes 45, the
+  docs 830 and 33 (§4, §8), rustdoc's fixes 61 and 61, `BuildCmd`'s
+  allow 3, the test 365 and 44, the CI step 8. With this record and the
+  notes, within the plan's 1,000 to 2,000 for its 6.7a.
+- **`cargo doc`,** under `-D warnings` at the end: 24 crates documented,
+  0 warnings; after a `cargo check`, 3.07 s to 3.17 s, median 3.12 s, in
+  three runs; cold, with the dependencies' check builds, a median of
+  17.7 s on `07027df9` (without `-D`); a run with nothing to do, 0.16 s.
+- **The suite,** in three runs (`--lib --bins`, `--doc`, and the
+  integration tests by three globs): 3,011 passed, 1 failed, 9 ignored
+  in 119 binaries with the test, against 3,010, 1 and 9 at `e5901d9c`;
+  the unit of rule 2 makes it 3,012, the other binaries unchanged. The
+  one failure, on this machine alone, is an IPv6 test, red at the base
+  too. The doc tests: 2 before and after. `selfhost.rs`: 73 passed, 3
+  ignored. The `security` binary: 20 tests, about 1.2 s.
+- **fmt, both Clippy commands, CI's wasm32 Clippy, `nova fmt --check`
+  over `std`, `examples` and `selfhost`, and Rust 1.78's check of the
+  workspace under `-D warnings`** (28.5 s cold): clean. 1.78 has no
+  wasm32 target here, so the MSRV job's playground check is CI's alone.
+
+### 11. The mutants
+
+Each run once in the prototype, each restored, the tree clean after;
+red unless named:
+- **Rule 1:** the attribute removed from `nova-hir`'s root and from
+  `std/lib.rs`, a root outside `src/` (each crate's `cargo check`
+  passing); turned into `warn` in `nova-lsp`; written in a comment in
+  `nova-pm`'s root.
+- **Rule 2:** `#[allow(missing_docs)]` on a field of `nova-ast`;
+  `#![allow(missing_docs)]` at the top of a module of `nova-mir`;
+  `#[cfg_attr(test, allow(missing_docs))]` on a struct of
+  `nova-diagnostics`.
+- **The compiler:** an undocumented `pub fn` in `nova-ast`; an
+  undocumented field of a public struct of `nova-runtime`; an
+  undocumented `pub fn` under `#[allow(warnings)]`, which does not lower
+  the root's `deny`.
+- **`NOT_YET`,** in the plan's form: green on task 3's tree, the 14 off
+  their attribute; a crate taken off the list without its attribute
+  (rule 1); with it, before its docs (its build); one left on the list
+  after its attribute (the stale-list check).
+- **rustdoc,** each red under `-D warnings` and a warning without it:
+  `` [`NoSuchItem`] `` in a doc of `nova-hir`; a public doc of
+  `nova-diagnostics` linking a private function; a bare `Vec<T>`; a bare
+  `https` address.
+- **Rule 9:** `RUSTDOCFLAGS` out of the step; the step moved to the
+  `fmt` job; the step before the Clippy runs.
+- **Survived, then closed** (§5): `#![cfg_attr(test, warn(missing_docs))]`
+  at `nova-ast`'s root, and `#![cfg_attr(not(test), warn(missing_docs))]`
+  in a module of `nova-mir` (U1); a field's doc emptied to `///`, and
+  written as `#[doc = ""]` (U2); an undocumented `#[doc(hidden)] pub fn`
+  (U3). The three passed the compiler and the first form of the test;
+  with rule 2 extended, each is red, naming its file, line and form.
+
+A doc that is wrong, or says nothing the name and type do not, is the
+review's alone (L7).
+
+### 12. What this pull request's CI runs first
+
+The prototype could not run Windows, macOS or the workflow. This pull
+request's CI runs first: the lint on Clippy's windows and macos legs,
+the first build of the 22 `deny`s there, expected to add nothing (their
+platform-gated public items carry docs by text); the `cargo doc` step on
+the three systems, with its time in each leg's log; the MSRV job's
+playground check for wasm32 under 1.78; and the Test job's counts on
+three systems. What windows or macos report is fixed in the review's
+fixes, with the count recorded here.
+
+### 13. The rule
+
+Every public item of a library crate has a doc comment that says what it
+holds or does, and the build requires one: each library root denies
+`missing_docs`, a test holds the attribute, and nothing in a library's
+sources lowers, excuses, empties or hides it. rustdoc checks the
+workspace's docs in CI, warnings denied, on three systems. The records
+name `main`'s commits only, by 8 characters, and pull request numbers;
+no local path, no person's name or email, no model identifier.
+
+## Consequences
+
+- **A new public item in a library needs its doc,** or `cargo build`
+  fails; `CONTRIBUTING.md` says so, and the one-line style.
+- **rustdoc's lints move with stable,** as Clippy's do: a new
+  warn-by-default lint can fail the step on an unrelated pull request,
+  fixed then, as for Clippy.
+- **A doc can still be wrong:** the review reads each line once; later
+  a doc rots as any comment does.
+- **6.7b and 6.7c follow,** each with its spec, on the user's word; 6.7b
+  changes `nova-diagnostics`' renderer and `nova-lsp`, where 6.7a added
+  docs.
+
+## References
+
+- Spec: `docs/superpowers/specs/2026-12-19-phase-6-7a-missing-docs-design.md`
+- Plan: `docs/superpowers/plans/2026-12-19-phase-6-7a-missing-docs.md`
+- `docs/phase-6-plan.md` §4's 6.7, gate item 3, §3 decision 6, risk 5
+- `CONTRIBUTING.md`, `docs/stability.md`,
+  `crates/nova-cli/tests/security.rs`, `.github/workflows/ci.yml`
+- ADRs 0047 (std's documentation), 0062 (decision 6), 0069 (the
+  inventories' test and the workflows' rules)
diff --git a/docs/phase-6-plan.md b/docs/phase-6-plan.md
index 3bdc881b..69fcb9f9 100644
--- a/docs/phase-6-plan.md
+++ b/docs/phase-6-plan.md
@@ -831,6 +831,38 @@ Two pull requests, in order (§3 decision 6).
   so the dumps N is compared on stay as they are; `nova-cli` and the
   lint.
 
+**Amended 2026-12-.. (6.7a, branch `claude/loving-archimedes-frtf5q-67a`,
+ADR 0070; spec
+`docs/superpowers/specs/2026-12-19-phase-6-7a-missing-docs-design.md`):**
+6.7 is three pull requests, in order, by the user's L1 of 2026-12-19,
+where this entry has two: **6.7a**, Rust's `missing_docs`, with rustdoc
+in CI; **6.7b**, the error index, the link in each rendered diagnostic
+and the language server's, and `std/dom` in std's documentation tests
+and on its site; **6.7c**, the references, this entry's 6.7b. Gate item
+3 (`:54-58`) splits with them: 6.7a holds "`missing_docs` denied on
+every library crate"; 6.7b std's documentation tests with `std/dom`, and
+every code's entry and link; 6.7c the references' doc tests; the book's
+stays 6.8's. The questions are answered: a page per code (L2); no `nova
+explain` in 1.0 (L3); the link added by the renderer from the code
+(L4); `nova-cli` untouched, a binary the lint reaches nothing in (L5).
+Decision 6's "denied through clippy's `-D warnings`" (`:333-334`) is, by
+L5, `#![deny(missing_docs)]` at each library's root, which a plain build
+and the MSRV job hold too, under CI's `-D warnings` as before.
+
+6.7a is done, on L5 to L8: the attribute at the root of all 22 library
+crates, the three unpublished ones included; the 755 gaps rustc reported
+filled, mostly one line per field and variant, with no visibility
+changed; `every_library_denies_missing_docs` holding that every library
+denies the lint and that nothing else in its sources names it, empties a
+doc or hides an item; and `cargo doc --locked --workspace --no-deps`
+under `RUSTDOCFLAGS=-D warnings` in the Clippy job on three systems, held
+by the workflows' test, its 71 warnings at `07027df9` fixed in comments
+but 7 in `nova build --help`'s text, allowed on `BuildCmd` alone. The
+code, tests and CI add 1,312 lines and remove 138, within this entry's
+1,000 to 2,000; ADR 0070 records the departures and the figures, each
+measured in the prototype on Linux on 2026-12-19. This plan's
+`path:line`s stay `4fe11d55`'s.
+
 ### 6.8 — The book, and the site on GitHub Pages
 - **Goal:** the tutorial site, hosting the docs and the playground.
 - **Deliverables:** `nova-doc` renders a book from
diff --git a/nova-spec/00-MASTER-SPEC.md b/nova-spec/00-MASTER-SPEC.md
index 77848182..689f384b 100644
--- a/nova-spec/00-MASTER-SPEC.md
+++ b/nova-spec/00-MASTER-SPEC.md
@@ -1049,6 +1049,16 @@ release archive; the workflows' token read-only but where a job writes,
 every action pinned by its commit, and the release's files attested. No
 external audit has been done.
 
+**Amended 2026-12-.. (branch `claude/loving-archimedes-frtf5q-67a`, ADR
+0070):** the plan's 6.7 is three pull requests
+(`docs/superpowers/specs/2026-12-19-phase-6-7a-missing-docs-design.md`):
+6.7a, Rust's documentation; 6.7b, the error index, each diagnostic's
+link and `std/dom` in std's documentation; 6.7c, the references. 6.7a
+does the Rust part of the plan's documentation gate: every public item
+of the Rust library crates has a doc comment, `missing_docs` denied at
+each library's root and held by a test, and CI checks the docs with
+rustdoc, warnings denied.
+
 ---
 
 ## 4. Files in This Spec Bundle
````

- [ ] **Step 3: The day** (decision 24). `bash "$P/exec67/redate.sh"
  "$(date -u +%F)"`. Expected, `DAY` the commit's UTC day:

  ```
  redate: ADR 0070's Status (docs/adr/0070-rust-docs-and-6-7-in-three.md): DAY
  redate: the plan's 6.7a note (docs/phase-6-plan.md): DAY
  redate: the note in nova-spec/00-MASTER-SPEC.md (nova-spec/00-MASTER-SPEC.md): DAY
  redate: the note in docs/adr/0062-phase-6-scope.md (docs/adr/0062-phase-6-scope.md): DAY
  redate: history in docs/adr/0070-rust-docs-and-6-7-in-three.md, /which the user approved on (DATE) with R1 to R15\)/: 2026-12-19
  redate: history in docs/adr/0070-rust-docs-and-6-7-in-three.md, /machine on (DATE), and name no CI run of this pull request/: 2026-12-19
  redate: history in docs/adr/0070-rust-docs-and-6-7-in-three.md, /The user's decisions, all of (DATE), quoted in the user's words/: 2026-12-19
  redate: history in docs/phase-6-plan.md, /by the user's L1 of (DATE),\nwhere this entry has two/: 2026-12-19
  redate: history in docs/phase-6-plan.md, /measured in the prototype on Linux on (DATE)\. This plan's/: 2026-12-19
  redate: ok
  ```

  The block carries the placeholder `2026-12-..` in each of the four
  places; the command writes the execution's own day, and Step 4's
  `--check` reads each from its file. The replay printed these ten lines,
  `DAY` 2026-12-20.
- [ ] **Step 4: The checks.** Run, before the commit, each a command of its
  own (the third uses the day in the same line; each tool call is a fresh
  shell):

  ```sh
  python3 -I "$P/exec67/cites70.py" | tail -n 1
  python3 -I "$P/exec67/recchk70.py" "$P/exec67/msg-67-t12.txt" | tail -n 2
  bash "$P/exec67/redate.sh" --check 2026-01-01 | tail -n 1; bash "$P/exec67/redate.sh" --check "$(date -u +%F)" | tail -n 1
  python3 -I "$P/exec67/thai70.py" | tail -n 1
  bash .github/scripts/release-notes.sh Unreleased CHANGELOG.md > "$P/exec67/t12-unreleased.txt"; echo "exit $? $(wc -l < "$P/exec67/t12-unreleased.txt") lines"
  git show 07027df9:CHANGELOG.md > "$P/exec67/cl-base.md"
  diff <(bash .github/scripts/release-notes.sh 0.5.0 "$P/exec67/cl-base.md") <(bash .github/scripts/release-notes.sh 0.5.0 CHANGELOG.md) && echo "0.5.0 unchanged $(bash .github/scripts/release-notes.sh 0.5.0 CHANGELOG.md | wc -l) lines"
  ```

  Expected: `cites: ok 10, paths 14` (the split's 13 and this plan's path,
  which ADR 0070's References name and which this plan's commit made:
  decision 16); `recchk: 418 lines read, 3 hex words, 4 branch names (the records'), 2 pull
  request references, 4 names built, 0 pending; files [...]`, the six
  records, and `recchk: ok` (the three hex words `07027df9`, `4fe11d55` and
  `e5901d9c`, `main`'s; the two references ADR 0070's to #161 and #162; the
  split's run read 416 lines before the References line; a record that
  does not differ, another file that does, or a date placeholder left,
  fails it); `redate: FAILED` (a wrong day) then `redate: ok`; `thai: ok
  13`; `exit 0 256 lines` (the
  section the next release's notes come from, 6.6's and now 6.7a's
  bullet); `0.5.0 unchanged 627 lines` (6.6's Task 8 count: the Release
  workflow writes notes from the workspace's version, 0.5.0, and this
  branch leaves that section as it was). **If the day turned since Step
  3,** the third line's second `--check` prints `redate: FAILED` too, the
  four places holding the day before: Step 3 runs again, as written, then
  this step, before Step 5. No build or test reads the records (decision
  25): the suite does not run. Any other output: stop, record it in the
  ledger, and ask the main session before going on. The replay printed
  each line as here (2026-12-20), `418` and `256` among them (the
  rehearsal's too).
- [ ] **Step 5: Commit.** `git add -A`; `git status --short` lists one `A`
  and five `M`; `git commit -F "$P/exec67/msg-67-t12.txt"`; then `bash
  "$P/exec67/redate.sh" --check "$(TZ=UTC git log -1
  --date=format-local:%Y-%m-%d --format=%ad)" | tail -n 1` prints
  `redate: ok`, and `BASE70=HEAD~1 python3 -I "$P/exec67/recchk70.py" |
  tail -n 1` prints `recchk: ok`. `git diff --stat 21417392 HEAD -- .
  ':(exclude)docs/superpowers' | tail -n 1` prints ` 4 files changed, 4
  insertions(+), 4 deletions(-)`: the four dated lines alone. **If the day
  turned between Step 3 and the commit** (the first check prints `redate:
  FAILED`), the four places take the commit's own day, which the amend
  keeps, and the commit is amended, before Task 13, each a command of its
  own:

  ```sh
  bash "$P/exec67/redate.sh" "$(TZ=UTC git log -1 --date=format-local:%Y-%m-%d --format=%ad)" | tail -n 1
  git add -A; git status --short
  git commit --amend -F "$P/exec67/msg-67-t12.txt"
  git status --short
  bash "$P/exec67/redate.sh" --check "$(TZ=UTC git log -1 --date=format-local:%Y-%m-%d --format=%ad)" | tail -n 1
  BASE70=HEAD~1 python3 -I "$P/exec67/recchk70.py" | tail -n 1
  git diff --stat 21417392 HEAD -- . ':(exclude)docs/superpowers' | tail -n 1
  ```

  Expected: `redate: ok`; four `M` (ADR 0070 among them, now the
  commit's); the amended commit, its `Date:` the first commit's; nothing
  (a file the amend left out would be listed); `redate: ok`; `recchk: ok`;
  and ` 4 files changed, 4 insertions(+), 4 deletions(-)`. The replay's
  commit, `02b09c3d` at 2026-12-20T00:55:21Z, the day of its Step 3, needed
  no amend: `redate: ok`, `recchk: ok` and the four dated lines; the
  rehearsal's turned-day run took the amend as written (decision 23).

### Task 13: Verification, the mutants, the review, the pull request and the merge

**Files:** none in the repository but the review's fixes (Step 8) and a fix
that this pull request's CI calls for (Step 10), each on its own commit.
Everything else under `$P/exec67/`.

- [ ] **Step 1: The mutants' script.** `mutants70.py`, the 26 mutants
  (decision 31), each with its edits, its runs and what must fail, the
  `--build` of the three security binaries, and the runner, in one script
  (the prototype's `mutants67.py` with `notyet.py`'s forms built in):

```sh
cat > "$P/exec67/mutants70.py" <<'NOVA_67_EOF'
#!/usr/bin/env python3
"""mutants70.py --list | --check | --build | ID...: Phase 6.7a's 26 mutants
(spec §5, and the slips the prototype tried), as the prototype's part 4 ran
them (its mutants67.py, U1 to U3 closed), for this plan's last commit.

Run from the repository's root, in the foreground, with the env file
sourced, at Task 12's committed tree. An entry is

    (ID, what, edits, runs, kind)

edits: (path, old, new), `old` occurring exactly once in the file. runs: a
list of (check, arg, expect): "sec", the security test binary SEC[arg[0]]
run with `--exact arg[1]`; "check", `cargo check --locked -p arg --lib` (a
check links nothing); "doc", `cargo doc --locked -p arg --no-deps` under
`RUSTDOCFLAGS=-D warnings`; "docw", the same without RUSTDOCFLAGS. expect:
for "fail", the run exits non-zero and its output holds every string given;
for "pass", it exits 0 (and its output holds every string given, as a
warning). kind: "caught" (every fail run failed as expected, and every pass
run passed) or "green" (every run passed, by design).

--build, first: the three security binaries the "sec" runs use, each built
by `cargo test --locked --workspace --test security --no-run` and copied to
$EXEC/mut/bin: "final" from the tree as committed; "notyet" with the plan's
Task 1 form of the test written in, `NOT_YET` holding the 14 libraries;
"notyet13" the same with `nova-fmt` off the list (the prototype's
notyet.py). Each form is written into crates/nova-cli/tests/security.rs,
built and copied, and the file restored with `git checkout --`; then the
committed form is built again, so that the tree and target/ are as before.
The security binaries read the files when they run, so a text edit needs no
rebuild.

Each mutant: the tree checked clean; the disk read, a stop under 6,451 MiB;
its edits made; its runs, each under a time limit of 590 s; its files
restored with `git checkout --`; the tree checked clean. Its line goes to
$EXEC/mut/results.txt and its log to $EXEC/mut/ID.log ($EXEC is $P/exec67
unless set): ID, what, the runs, the verdict (`caught, as expected`, `green,
as expected` or `UNEXPECTED`), the seconds and `tree clean`."""
import json
import os
import shutil
import subprocess
import sys
import time

P = os.environ["P"]
EXEC = os.environ.get("EXEC", os.path.join(P, "exec67"))
OUT = os.path.join(EXEC, "mut")
BIN = os.path.join(OUT, "bin")
SEC = {"final": os.path.join(BIN, "security-final"),
       "notyet": os.path.join(BIN, "security-notyet"),
       "notyet13": os.path.join(BIN, "security-notyet13")}
SECRS = "crates/nova-cli/tests/security.rs"
EVERY, WF = "every_library_denies_missing_docs", "the_workflows_are_pinned_read_only_and_wired"
MIN_MIB = 6451
AST, HIR, LSP, PM = ("crates/nova-ast/src/lib.rs", "crates/nova-hir/src/lib.rs", "crates/nova-lsp/src/lib.rs",
                     "crates/nova-pm/src/lib.rs")
STD, FMT, EXPR = "std/lib.rs", "crates/nova-fmt/src/lib.rs", "crates/nova-ast/src/expr.rs"
MONO, DIAG, RENDER = "crates/nova-mir/src/mono.rs", "crates/nova-diagnostics/src/lib.rs", \
    "crates/nova-diagnostics/src/render.rs"
RT, CI = "crates/nova-runtime/src/lib.rs", ".github/workflows/ci.yml"
DENY = "#![deny(missing_docs)]\n"
NOT_YET = ["nova-ast", "nova-diagnostics", "nova-driver", "nova-fmt", "nova-hir", "nova-index", "nova-lexer",
           "nova-mir", "nova-parser", "nova-playground", "nova-pm", "nova-resolver", "nova-runtime", "nova-typeck"]


def root_of(name):
    return "crates/%s/src/lib.rs" % name


def off(names):
    """The attribute taken off each named library's root."""
    return [(root_of(n), DENY, "") for n in names]


FIELD_DOC = "    /// The pattern the value is matched against.\n    pub pattern: Spanned<Pattern>,\n"
RUN_DOC = "      - run: cargo doc --locked --workspace --no-deps\n"
STEP = RUN_DOC + "        env:\n          RUSTDOCFLAGS: -D warnings\n"
STEP_COMMENT_END = "      # (ADR 0070).\n"
CLIPPY1 = "      - run: cargo clippy --locked --all-targets --all-features -- -D warnings\n"
FMT_RUN = "      - run: cargo fmt --all -- --check\n"

MUTANTS = [
    # Rule 1.
    ("R1.1", "deny removed from nova-hir's root", [(HIR, DENY, "")],
     [("sec", ("final", EVERY), ("fail", "nova-hir (crates/nova-hir/src/lib.rs): the root's missing_docs is none")),
      ("check", "nova-hir", ("pass",))], "caught"),
    ("R1.2", "deny removed from std/lib.rs (a root outside src/)", [(STD, DENY, "")],
     [("sec", ("final", EVERY), ("fail", "nova-std (std/lib.rs): the root's missing_docs is none")),
      ("check", "nova-std", ("pass",))], "caught"),
    ("R1.3", "deny turned into warn in nova-lsp", [(LSP, DENY, "#![warn(missing_docs)]\n")],
     [("sec", ("final", EVERY), ("fail", "nova-lsp (crates/nova-lsp/src/lib.rs): the root's missing_docs is warn")),
      ("check", "nova-lsp", ("pass",))], "caught"),
    ("R1.4", "deny written in a comment in nova-pm's root", [(PM, DENY, "// " + DENY)],
     [("sec", ("final", EVERY), ("fail", "nova-pm (crates/nova-pm/src/lib.rs): the root's missing_docs is none"))],
     "caught"),
    # Rule 2.
    ("R2.1", "#[allow(missing_docs)] on a field of nova-ast",
     [(EXPR, FIELD_DOC, FIELD_DOC.replace("    pub pattern", "    #[allow(missing_docs)]\n    pub pattern"))],
     [("sec", ("final", EVERY), ("fail", "crates/nova-ast/src/expr.rs:", ": #[allow(missing_docs)]"))], "caught"),
    ("R2.2", "#![allow(missing_docs)] at the top of nova-mir's mono.rs",
     [(MONO, "//! type-argument list, reachable from `main`.\n",
       "//! type-argument list, reachable from `main`.\n#![allow(missing_docs)]\n")],
     [("sec", ("final", EVERY), ("fail", "crates/nova-mir/src/mono.rs:3: #![allow(missing_docs)]"))], "caught"),
    ("R2.3", "#[cfg_attr(test, allow(missing_docs))] on a struct of nova-diagnostics",
     [(DIAG, "pub struct Span {", "#[cfg_attr(test, allow(missing_docs))]\npub struct Span {")],
     [("sec", ("final", EVERY), ("fail", "crates/nova-diagnostics/src/lib.rs:", "a cfg_attr sets missing_docs to allow"))],
     "caught"),
    # The compiler.
    ("C1", "an undocumented pub fn added to nova-ast", [(AST, "pub mod dump;\n", "pub mod dump;\n\npub fn undocumented() {}\n")],
     [("check", "nova-ast", ("fail", "missing documentation for a function")),
      ("sec", ("final", EVERY), ("pass",))], "caught"),
    ("C2", "an undocumented field added to nova-runtime's NovaStr",
     [(RT, "    pub ptr: *const u8,\n}", "    pub ptr: *const u8,\n    pub cap: u64,\n}")],
     [("check", "nova-runtime", ("fail", "missing documentation for a struct field"))], "caught"),
    # NOT_YET, with the plan's Task 1 form of the test (the 14 off their attribute: Task 1's tree).
    ("N0", "Task 1's tree (the 14 without the attribute) under NOT_YET's 14: green", off(NOT_YET),
     [("sec", ("notyet", EVERY), ("pass",))], "green"),
    ("N1", "nova-fmt taken off NOT_YET without its attribute", off(NOT_YET),
     [("sec", ("notyet13", EVERY), ("fail", "nova-fmt (crates/nova-fmt/src/lib.rs): the root's missing_docs is none"))],
     "caught"),
    ("N2", "nova-fmt taken off NOT_YET with its attribute, before a doc",
     off([n for n in NOT_YET if n != "nova-fmt"]) + [(FMT, "/// Why formatting produced nothing.\n", "")],
     [("sec", ("notyet13", EVERY), ("pass",)),
      ("check", "nova-fmt", ("fail", "missing documentation for an enum"))], "caught"),
    ("N3", "nova-fmt left on NOT_YET after its attribute", off([n for n in NOT_YET if n != "nova-fmt"]),
     [("sec", ("notyet", EVERY), ("fail", "nova-fmt (crates/nova-fmt/src/lib.rs): on NOT_YET, and its root has deny"))],
     "caught"),
    # rustdoc.
    ("D1", "[`NoSuchItem`] in a doc of nova-hir",
     [(HIR, "/// A type. This is the shared", "/// A type, see [`NoSuchItem`]. This is the shared")],
     [("doc", "nova-hir", ("fail", "unresolved link to `NoSuchItem`")),
      ("docw", "nova-hir", ("pass", "unresolved link to `NoSuchItem`"))], "caught"),
    ("D2", "a public doc of nova-diagnostics links a private fn",
     [(RENDER, "/// Render a slice of diagnostics to stderr.\n",
       "/// Render a slice of diagnostics to stderr, with [`notes`].\n")],
     [("doc", "nova-diagnostics", ("fail", "links to private item `notes`")),
      ("docw", "nova-diagnostics", ("pass", "links to private item `notes`"))], "caught"),
    ("D3", "a bare Vec<T> in a doc of nova-fmt",
     [(FMT, "/// Why formatting produced nothing.\n", "/// Why formatting produced nothing, as a Vec<T>.\n")],
     [("doc", "nova-fmt", ("fail", "unclosed HTML tag `T`")),
      ("docw", "nova-fmt", ("pass", "unclosed HTML tag `T`"))], "caught"),
    ("D4", "a bare https address in a doc of nova-fmt",
     [(FMT, "/// Why formatting produced nothing.\n", "/// Why formatting produced nothing; https://example.com/why.\n")],
     [("doc", "nova-fmt", ("fail", "this URL is not a hyperlink")),
      ("docw", "nova-fmt", ("pass", "this URL is not a hyperlink"))], "caught"),
    # Rule 9.
    ("W1", "RUSTDOCFLAGS taken out of the Clippy job's step", [(CI, STEP, RUN_DOC)],
     [("sec", ("final", WF), ("fail", "rule 9: the Clippy job's `cargo doc --locked --workspace --no-deps` has the env [], without `RUSTDOCFLAGS: -D warnings`"))],
     "caught"),
    ("W2", "the step moved to the fmt job", [(CI, STEP, ""), (CI, FMT_RUN, FMT_RUN + STEP)],
     [("sec", ("final", WF), ("fail", "rule 9: the job `clippy` runs `cargo doc --locked --workspace --no-deps` 0 times"))],
     "caught"),
    ("W3", "the step before the Clippy runs", [(CI, STEP, ""), (CI, CLIPPY1, STEP + CLIPPY1)],
     [("sec", ("final", WF), ("fail", "rule 9: the Clippy job's `cargo doc --locked --workspace --no-deps` is not after its two Clippy runs"))],
     "caught"),
    # Slips tried for an uncaught one. U1 to U3 survived part 3 and are closed
    # in part 4 (rule 2 extended); U1.2 and U2.2 are their second forms. U4 was
    # written "survives" in part 3 and ran caught by the compiler
    # (`allow(warnings)` does not lower the root's `deny`).
    ("U1", "#![cfg_attr(test, warn(missing_docs))] in nova-ast's root", [(AST, DENY, DENY + "#![cfg_attr(test, warn(missing_docs))]\n")],
     [("sec", ("final", EVERY), ("fail", "crates/nova-ast/src/lib.rs:18: a cfg_attr sets missing_docs to warn"))], "caught"),
    ("U1.2", "#![cfg_attr(not(test), warn(missing_docs))] at the top of nova-mir's mono.rs",
     [(MONO, "//! type-argument list, reachable from `main`.\n",
       "//! type-argument list, reachable from `main`.\n#![cfg_attr(not(test), warn(missing_docs))]\n")],
     [("sec", ("final", EVERY), ("fail", "crates/nova-mir/src/mono.rs:3: a cfg_attr sets missing_docs to warn"))], "caught"),
    ("U2", "a field's doc emptied to `///` in nova-ast", [(EXPR, FIELD_DOC, FIELD_DOC.replace(" The pattern the value is matched against.", ""))],
     [("check", "nova-ast", ("pass",)),
      ("sec", ("final", EVERY), ("fail", "crates/nova-ast/src/expr.rs:244: an empty doc comment"))], "caught"),
    ("U2.2", "a field's doc written as #[doc = \"\"] in nova-ast",
     [(EXPR, FIELD_DOC, FIELD_DOC.replace("/// The pattern the value is matched against.", '#[doc = ""]'))],
     [("check", "nova-ast", ("pass",)),
      ("sec", ("final", EVERY), ("fail", 'crates/nova-ast/src/expr.rs:244: #[doc = ""], an empty doc'))], "caught"),
    ("U3", "an undocumented #[doc(hidden)] pub fn in nova-ast", [(AST, "pub mod dump;\n", "pub mod dump;\n\n#[doc(hidden)]\npub fn hidden() {}\n")],
     [("check", "nova-ast", ("pass",)),
      ("sec", ("final", EVERY), ("fail", "crates/nova-ast/src/lib.rs:21: #[doc(hidden)], which hides an item from missing_docs"))],
     "caught"),
    ("U4", "an undocumented pub fn under #[allow(warnings)] in nova-ast", [(AST, "pub mod dump;\n", "pub mod dump;\n\n#[allow(warnings)]\npub fn quiet() {}\n")],
     [("check", "nova-ast", ("fail", "missing documentation for a function")), ("sec", ("final", EVERY), ("pass",))],
     "caught"),
]

# The plan's Task 1 form of the test, written into the committed security.rs
# (the prototype's notyet.py): the list before the reader's doc, and the
# check of each library against it.
ANCHOR = "/// What in the file `rel` (text `src`), outside"
OLD_LOOP = '''    assert!(!libraries.is_empty(), "no library found in the workspace");
    for (name, file) in &libraries {
        let lint = root_lint(&read(&root.join(file)), "missing_docs");
        if lint != "deny" {'''
NEW_LOOP = '''    assert!(!libraries.is_empty(), "no library found in the workspace");
    for name in NOT_YET {
        if !libraries.iter().any(|(library, _)| library == name) {
            problems.push(format!("{name}: on NOT_YET, and no such library"));
        }
    }
    for (name, file) in &libraries {
        let lint = root_lint(&read(&root.join(file)), "missing_docs");
        if NOT_YET.contains(&name.as_str()) {
            if lint != "none" {
                problems.push(format!(
                    "{name} ({file}): on NOT_YET, and its root has {lint}: take it off \\
                     the list"
                ));
            }
        } else if lint != "deny" {'''


def notyet_form(names):
    """security.rs with NOT_YET holding `names`."""
    s = open(SECRS, encoding="utf-8").read()
    assert s.count(ANCHOR) == 1 and "NOT_YET" not in s and s.count(OLD_LOOP) == 1, "security.rs: not the committed form"
    const = ("/// The libraries still to be documented: each denies `missing_docs` with\n"
             "/// its docs, and leaves this list in the same commit (spec\n"
             "/// `docs/superpowers/specs/2026-12-19-phase-6-7a-missing-docs-design.md`\n"
             "/// §3.5, §7).\n"
             "const NOT_YET: [&str; %d] = [\n" % len(names)
             + "".join('    "%s",\n' % n for n in names) + "];\n\n")
    return s.replace(ANCHOR, const + ANCHOR).replace(OLD_LOOP, NEW_LOOP)


def sh(cmd, env=None, limit=590):
    start = time.time()
    try:
        r = subprocess.run(cmd, capture_output=True, text=True, timeout=limit, env=env)
        out, rc = r.stdout + r.stderr, r.returncode
    except subprocess.TimeoutExpired as e:
        out, rc = "TIMEOUT\n" + str(e), -1
    return rc, out, time.time() - start


def clean():
    rc, out, _ = sh(["git", "status", "--porcelain"])
    return rc == 0 and not out.strip()


def free_mib():
    rc, out, _ = sh(["df", "-m", "/"])
    return int(out.strip().splitlines()[-1].split()[3])


def build_security(dest):
    """Build the security test binary from the tree as it is, and copy it to dest."""
    rc, out, secs = sh(["cargo", "test", "--locked", "--workspace", "--test", "security", "--no-run",
                        "--message-format=json"])
    exe = [json.loads(l)["executable"] for l in out.splitlines()
           if l.startswith("{") and json.loads(l).get("reason") == "compiler-artifact"
           and json.loads(l).get("target", {}).get("name") == "security" and json.loads(l).get("executable")]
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
    ok = build_security(SEC["final"])
    thirteen = [n for n in NOT_YET if n != "nova-fmt"]
    for which, names in (("notyet", NOT_YET), ("notyet13", thirteen)):
        if not ok:
            break
        text = notyet_form(names)
        open(SECRS, "w", encoding="utf-8").write(text)
        ok = build_security(SEC[which])
        sh(["git", "checkout", "--", SECRS])
    ok = build_security(os.path.join(BIN, "security-again")) and ok
    tidy = clean()
    print("build:", "ok" if ok and tidy else "FAILED", "; tree", "clean" if tidy else "NOT CLEAN")
    return 0 if ok and tidy else 1


def apply(edits, check_only=False):
    texts = {}
    for path, old, new in edits:
        text = texts.get(path) or open(path, encoding="utf-8").read()
        n = text.count(old)
        if n != 1:
            return "%s: %r occurs %d times" % (path, old[:60], n)
        texts[path] = text.replace(old, new)
    if not check_only:
        for path, text in texts.items():
            open(path, "w", encoding="utf-8").write(text)
    return None


def run_one(check, arg):
    env = dict(os.environ)
    if check == "sec":
        which, name = arg
        return sh([SEC[which], "--exact", name], env=env)
    if check == "check":
        return sh(["cargo", "check", "--locked", "-p", arg, "--lib"], env=env)
    env.pop("RUSTDOCFLAGS", None)
    if check == "doc":
        env["RUSTDOCFLAGS"] = "-D warnings"
    return sh(["cargo", "doc", "--locked", "-p", arg, "--no-deps"], env=env)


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
        print("usage: mutants70.py --list | --check | --build | ID...; unknown:", unknown)
        return 1
    if not all(os.path.exists(b) for b in SEC.values()):
        print("the security binaries are not built: run --build first")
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
            for check, arg, expect in runs:
                rc, out, secs = run_one(check, arg)
                want = expect[0]
                found = all(s in out for s in expect[1:])
                ok = (rc != 0 and found) if want == "fail" else (rc == 0 and found)
                verdicts.append(ok)
                log.append("## %s %s: rc %d, %.1f s, want %s, %s" % (check, arg, rc, secs, want,
                                                                    "as expected" if ok else "NOT as expected"))
                log.append(out)
        sh(["git", "checkout", "--"] + sorted({e[0] for e in edits}))
        tidy = clean()
        secs = time.time() - start
        verdict = ("%s, as expected" % kind) if all(v is True for v in verdicts) else "UNEXPECTED"
        shown = " + ".join("%s %s" % (r[0], r[1] if isinstance(r[1], str) else r[1][0]) for r in runs)
        line = "%s\t%s\t%s\t%s\t%.1f s\t%s" % (mid, what, shown, verdict, secs, "tree clean" if tidy else "NOT CLEAN")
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
NOVA_67_EOF
```

  Then, each a command of its own: `python3 -I -m py_compile
  "$P/exec67/mutants70.py"; echo "exit $?"`, `python3 -I
  "$P/exec67/mutants70.py" --list` and `python3 -I "$P/exec67/mutants70.py"
  --check`. Expected: `exit 0`; `26 mutants: R1.1 R1.2 R1.3 R1.4 R2.1 R2.2
  R2.3 C1 C2 N0 N1 N2 N3 D1 D2 D3 D4 W1 W2 W3 U1 U1.2 U2 U2.2 U3 U4`;
  `mutants: each edit's old text of the 26 mutants is there as asked` (this
  plan's draft ran `--check` on copies of `21417392`'s files, and checked
  that the 14's form it writes is `t1-tests`' `security.rs` with rule 9
  added, `t11-tests`' lines the only difference (decision 31);
  it never ran `--build`, with no cargo, and the replay's `--build` found
  the one defect since fixed in it, finding 4, decision 23). The replay
  printed these three lines (2026-12-20). A mutant whose old text a
  review's fix moved is brought up to date in Step 8, each change in the
  ledger.
- [ ] **Step 2: The suite, as CI's jobs run it.** With `export
  RUST_BACKTRACE=1` after the env file in each tool call of this step, as
  in Steps 3 and 4 (Global Constraints): the build (the disk check, `cargo
  build --locked --workspace`, `cargo test --locked --workspace --no-run`,
  each a command of its own), then `S` in three runs (prefix `s13`), with
  this step's labels, and this:

  ```sh
  grep -c 'stack backtrace' "$P/exec67/s13-a.txt"
  ```

  Expected: each `Finished`, no warning; `1376 1 8` (24), `2 0 0` (22) and
  `1634 0 1` (73): `3012 1 9 119`, as at Tasks 1 and 9 and the split's
  last commit (131 and 259 s for its first and third runs); `0` and `1`
  from the two `Running` counts; at least `1`, the IPv6 test's output now
  holding a backtrace; the IPv6 test the one failure. Any other output:
  stop, record it in the ledger, and ask the main session before going on;
  a test failing outside the task's blocks is decision 33's. The replay
  printed each line as here, at `02b09c3d` (2026-12-20): the builds 7.97
  and 21.97 s; `S`'s runs in 122, 2 and 247 s; `1`; 16,459 MiB before the
  third run and 14,201 right after it, the replay's lowest reading. Then
  `cleantmp`.
- [ ] **Step 3: `selfhost.rs`, the checks, wasm32 and rustdoc.** With
  `export RUST_BACKTRACE=1` after the env file in each tool call of this
  step: `SH > "$P/exec67/sh-13.txt" 2>&1` with its build, as the
  Conventions' block writes it, with this step's labels; then the checks
  (Conventions, prefix `13`), `nova fmt --check`, Task 9's wasm32 Clippy
  (into `clippy-wasm32-13.txt`) and Task 11's `cargo doc` (into
  `t13-doc.txt`), with this step's labels. Expected: `SH` `73 passed; 0
  failed; 3 ignored`, `finished in` about 160 to 175 s (164.84 s at the
  split's last commit); the check `exit 0` and `0`; `cargo fmt` and `nova
  fmt` `exit 0`; both Clippy commands and the wasm32 Clippy `exit 0` and
  `0`; `diffrule: 57 .rs files differ outside
  crates/nova-cli/tests/security.rs; comment lines +852 -61; attributes
  added 23` and `diffrule: ok 57 files`; the lock `b21f30d1...`; `0`;
  `cargo doc` `exit 0` and `0`. Any other output: stop, record it in the
  ledger, and ask the main session before going on. The replay printed
  each line as here (2026-12-20): the selfhost build 3.34 s and `SH`
  166.78 s; both Clippy commands 0.17 and 0.11 s and `cargo doc` 0.18 s,
  nothing left to build; the wasm32 Clippy 1.82 s; 16,369 to 16,458 MiB.
  Then `cleantmp`.
- [ ] **Step 4: Rust 1.78, the manifests and the workflows, and the
  records.** Each a command of its own:

  ```sh
  dfchk "Task 13 Step 4, before the Rust 1.78 check"
  RUSTUP_TOOLCHAIN=1.78 RUSTFLAGS="-D warnings" CARGO_TARGET_DIR="$P/exec67/msrv-target" cargo check --locked --workspace --offline > "$P/exec67/msrv.txt" 2>&1; echo "exit $?"; grep -c '^warning\|^error' "$P/exec67/msrv.txt"; tail -n 1 "$P/exec67/msrv.txt"
  rm -rf "${P:?}/exec67/msrv-target"
  dfchk "Task 13 Step 4, after msrv-target removed"
  git diff --numstat 07027df9 HEAD -- Cargo.lock '*Cargo.toml' .github
  git diff --name-only 07027df9 HEAD -- '*.nova' '*.snap' '*/build.rs' tools selfhost
  sha256sum Cargo.lock
  ```

  then the records' checks, each a command of its own:

  ```sh
  D12=$(sed -n 's/^Accepted (\([0-9-]*\))\. Branch .*/\1/p' docs/adr/0070-rust-docs-and-6-7-in-three.md); echo "$D12"; bash "$P/exec67/redate.sh" --check "$D12" | tail -n 1
  bash "$P/exec67/redate.sh" --check 2026-01-01 | tail -n 1
  python3 -I "$P/exec67/cites70.py" | tail -n 1; python3 -I "$P/exec67/thai70.py" | tail -n 1
  BASE70=$(git log -1 --format=%H -F --grep='ci: cargo doc with warnings denied, in the Clippy job') python3 -I "$P/exec67/recchk70.py" | tail -n 1
  ```

  Expected: every reading at least 6,451 MiB; Rust 1.78's check `exit 0`,
  `0` and `Finished` (23.20 s at the split, 28.5 s cold in part 3, 34.48 s
  cold at the replay; its own
  target directory, removed after; the toolchain `1.78`, never `1.78.0`); if
  it cannot read the index offline (`no matching package named ...`), that
  line stops there, the ledger says so, the pull request's body says CI's
  MSRV job settles it (Step 9), and no step goes online; then exactly
  one line, `8`, `0` and `.github/workflows/ci.yml`, tab-separated (Task
  11's step; no manifest or lock line); nothing from the `--name-only` line (no `.nova` file, snapshot,
  build script, tool or N source changes); the lock's `b21f30d1...`; then
  Task 12's day and `redate: ok`; `redate: FAILED`; `cites: ok 10, paths
  14` and `thai: ok 13`; `recchk: ok` (the six records against Task 11's
  commit; after Step 8's fixes, files they change outside the records are
  named as Step 8 says). Any other output: stop, record it in the ledger,
  and ask the main session before going on. The figures go in the ledger.
  The replay printed each line as here (2026-12-20): Rust 1.78 offline, no
  network, its target 297 MiB, removed; 16,458 MiB before and after; Task
  12's day `2026-12-20`.
- [ ] **Step 5: The mutants** (decision 31), on the committed tree.
  `mutants70.py` checks the tree clean before and after each mutant and the
  disk before each, stops under 6,451 MiB, and runs each run under a time
  limit; a killed command is restored as the Conventions say. First the
  binaries, then the mutants in seven calls, each a command of its own:

  ```sh
  dfchk "Task 13 Step 5, before the binaries"
  timeout 590 python3 -I "$P/exec67/mutants70.py" --build; git status --short
  timeout 590 python3 -I "$P/exec67/mutants70.py" R1.1 R1.2 R1.3 R1.4; git status --short; dfchk "Task 13 Step 5, right after R1.4"
  timeout 590 python3 -I "$P/exec67/mutants70.py" R2.1 R2.2 R2.3; git status --short; dfchk "Task 13 Step 5, right after R2.3"
  timeout 590 python3 -I "$P/exec67/mutants70.py" C1 C2 U4; git status --short; dfchk "Task 13 Step 5, right after U4"
  timeout 590 python3 -I "$P/exec67/mutants70.py" N0 N1 N2 N3; git status --short; dfchk "Task 13 Step 5, right after N3"
  timeout 590 python3 -I "$P/exec67/mutants70.py" D1 D2 D3 D4; git status --short; dfchk "Task 13 Step 5, right after D4"
  timeout 590 python3 -I "$P/exec67/mutants70.py" W1 W2 W3; git status --short; dfchk "Task 13 Step 5, right after W3"
  timeout 590 python3 -I "$P/exec67/mutants70.py" U1 U1.2 U2 U2.2 U3; git status --short; dfchk "Task 13 Step 5, right after U3"
  ```

  Then:

  ```sh
  last() { awk -F '\t' '{last[$1] = $0} END {for (k in last) print last[k]}' "$P/exec67/mut/results.txt" | grep -c -- "$1"; }; echo "$(last ', as expected') $(last 'caught, as expected') $(last 'green, as expected') $(awk -F '\t' '{print $1}' "$P/exec67/mut/results.txt" | LC_ALL=C sort -u | wc -l)"
  ```

  Expected: `--build` prints four `build:` lines, `security-final`,
  `security-notyet`, `security-notyet13` and `security-again`, each from
  `target/debug/deps/security-<hash>`, then `build: ok ; tree clean`
  (1.7, 1.6, 1.6 and 1.6 s at the replay); each mutant's line ends `tree
  clean`, its verdict `caught, as expected`, but `green, as expected` for
  N0; nothing from `git status --short`; each reading at least 6,451 MiB;
  then `26 25 1 26`. The expected sets are part 4's
  (`$P/proto67/p4/mut/results.txt`, 0.0 to 3.8 s each there; 0.0 to 3.5 s
  at the replay, W1 to W3 0.0 s in both, one exact test each), each mutant
  running the test by exact name on the built binaries, or `cargo check`
  or `cargo doc` on its crate. A mutant `UNEXPECTED` is recorded in the
  ledger with its log (`$P/exec67/mut/ID.log`) and goes to the user;
  nothing is changed to make it pass. Then the build, each a command of its
  own: `dfchk "Task 13 Step 5, the last build"`, `cargo build --locked
  --workspace`, `cargo test --locked --workspace --no-run` and `git status
  --short`, which prints nothing. The replay printed each line as here
  (2026-12-20), with the one line of finding 4 fixed in a copy of the
  script, now this plan's (decision 23): `--build`'s five lines, each
  binary from `target/debug/deps/security-e8b730fd20f67b02`; the 26
  mutants as expected, `tree clean` after each and nothing from `git
  status --short`; `26 25 1 26`; 16,336 to 16,428 MiB; the last build 8.13
  and 25.85 s. The plan's script as first drafted printed one `build:`
  line, then `AssertionError: security.rs: not the committed form`, exit 1,
  and left ` M crates/nova-cli/tests/security.rs`, emptied: restored at
  once by `git checkout --`, as the Conventions say.
- [ ] **Step 6: The tree, counted.** Each a command of its own:

  ```sh
  git diff --stat 3dd19405 HEAD -- . ':(exclude)docs/superpowers' | tail -n 1
  git diff --check 3dd19405 HEAD -- . ':(exclude)docs/superpowers'; echo "check $?"
  git diff --stat 21417392 HEAD -- . ':(exclude)docs/superpowers' | tail -n 1
  git log --oneline 3dd19405..HEAD | wc -l
  ```

  Expected: ` 65 files changed, 1726 insertions(+), 140 deletions(-)`, the
  split's last commit's (`docs/superpowers` is left out: the spec's
  amendment and this plan, whose patch blocks hold the one-space context
  lines `--check` would report); `check 0`; ` 4 files changed, 4
  insertions(+), 4 deletions(-)`, the dated lines alone; `13` (this plan's
  and Tasks 1 to 12's). After Step 8's fixes, the first and the third count
  by the fix's lines, which the ledger names. The replay and the rehearsal
  printed each line as here.
- [ ] **Step 7: The review** (L7, R15; decision 34). Fresh read-only
  reviewers (subagents with no part in the work) read the branch's diff
  from `3dd19405`, the spec with its amendment, this plan and the records,
  for correctness against the spec, the Review Focus first (its 12 items):
  **every new and changed doc line against the code it documents,** crate
  group by crate group, one reader a group if the main session splits it so
  (Tasks 2 to 9's blocks, and Task 10's fixes), the readers of `nova-hir`
  and `nova-lexer` told the three doubts the record names (Review Focus 1;
  no other is recorded), each line asked
  whether it says what the item holds or does, is true of the code (type,
  unit, order, who sets it), cites a spec or ADR where the rule is not
  plain, holds no code block, and says more than the name and type; and
  one reader for the rest: the test's rules and blind spots, rule 9,
  `BuildCmd`'s allow, rustdoc's fixes where a link was removed rather than
  fixed, the layout changes (`git diff -w 3dd19405 HEAD -- '*.rs'`), the
  attributes, `NOT_YET`'s life, what differs by system, and the records
  against spec §8 (`main`'s commits alone, citations that resolve, each
  date the commit's, the user's words byte for byte, the plan's path, no CI
  run named). Each writes its findings to `$P/exec67/review-<group>.md`,
  each with its place and its severity, and changes nothing. If that write
  is refused, the reviewer puts its full report in its final message
  instead; the main session does not save a refused report, and restates
  the findings in the brief for Step 8's fixes.
- [ ] **Step 8: The review's fixes.** Each finding is fixed in the smallest
  way or answered in the ledger; every fix is test first where a test can
  show it; then what the fix touches runs again (below), and, after the
  commit, the mutants it touches. **A fix changes doc lines, never code**
  (L8): after it the diff rule must still print `diffrule: ok`. The records
  come before this step, so a fix that changes what a record says, or
  moves a line one cites, brings it (and `cites70.py`'s rows) up to date in
  the same commit, each record keeping the day Task 12 wrote. **A fix that
  adds a dated line** to a record adds a `HISTORY` row to
  `$P/exec67/redate.sh` for it, finding that date by its own words as the
  other rows do, and records the row in the ledger; then `redate.sh
  --check` on a wrong day must still print `redate: FAILED`, and on the
  record's own day `redate: ok`. First the commit's message, which the
  checks read:

```sh
cat > "$P/exec67/msg-67-fix.txt" <<'EOF'
6.7a: the review's fixes

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  Then, if the fix changed a `.rs` file, these run again, with this step's
  labels, each tool call with `export RUST_BACKTRACE=1`, as in Steps 2 to 4:
  the checks (Conventions: `cargo check`, `cargo fmt`, both Clippy commands,
  the diff rule, the lock, no `.snap.new`); `S --test security`, `S --test
  stability` and `S --doc`, each a run of its own; `nova fmt --check`
  (Conventions; the runs before it rebuild its binary); Task 9's wasm32
  Clippy if the fix changed `crates/nova-playground`; and Task 11's `cargo
  doc` with `-D warnings`. No whole suite and no `SH`: the fix changed doc
  comments alone (L8, which the diff rule holds), and a doc comment is no
  test's input but these three: `security.rs`' rule 2 reads the docs (`S
  --test security`), a clap doc comment is a command's `--help` text, which
  `stability.rs`' snapshots hold (`S --test stability`), and a doc that
  gains a code block becomes a doc test (`S --doc`); no `.nova` file,
  generated code or bootstrap reads a doc comment, so `SH`'s inputs and the
  other tests' do not change. If the fix changed `security.rs` or `ci.yml`,
  which are not doc comments, Step 2's suite and Step 3's checks run as
  well. Expected: as in Steps 2 to 4, the counts up by any test the fix
  adds, each clean; `stability`'s `3 passed` with no `.snap.new` (a `--help`
  text the fix changed is a finding of its own, for the user: decision 12
  keeps the help as it is) and `S --doc`'s `2 0 0` over its 22
  result lines, as in Step 2. Then, before the commit, Step 4's records'
  checks, with the message (`python3 -I "$P/exec67/recchk70.py"
  "$P/exec67/msg-67-fix.txt"`, `BASE70` as there). Expected: as in Step 4;
  `recchk: ok`, or, if the fix changed files outside the six records, `FAIL
  files: not records: [...]` naming exactly those files, any other `FAIL`
  line being on one of them (code the records' rule does not bind), each
  judged in the ledger, none on a record or the message. Then one commit,
  `6.7a: the review's fixes`: `git add -A`, `git status --short`, `git
  commit -F "$P/exec67/msg-67-fix.txt"`. No finding, no commit.

  Then the mutants the fix touches, on the committed tree: `mutants70.py`
  is brought up to date first for any mutant whose old text the fix
  changed (`--check` names the first whose old text is not there as asked;
  that one is brought up to date and `--check` run again, until it passes),
  each change in the ledger; then `--build` again if `security.rs` changed,
  and `timeout 590 python3 -I "$P/exec67/mutants70.py" <the mutants the fix
  touches>`, as in Step 5. Expected: each as in Step 5; nothing to commit.
  The results go in the ledger and in `mut/results.txt`, whose last line
  for each mutant Step 9 counts.
- [ ] **Step 9: The pull request, on the user's word** (decision 35). Write
  the body:

```sh
cat > "$P/exec67/pr67-body.md" <<'EOF'
## Summary

Phase 6.7a, `missing_docs` on every library crate (spec `docs/superpowers/specs/2026-12-19-phase-6-7a-missing-docs-design.md` with its dated amendment of @AMENDED@; plan `docs/superpowers/plans/2026-12-19-phase-6-7a-missing-docs.md`; ADR 0070): the Rust part of the Phase 6 plan's documentation gate. Every public item of the 22 library crates has a doc comment, mostly one line for a field or variant saying what it holds, and the build requires it: `deny(missing_docs)` as an inner attribute at each library's root, held by a test that also refuses any other attribute on the lint, an empty doc or a hidden item. CI now runs rustdoc over the workspace with its warnings denied, a step of the Clippy job on three systems, after the 71 warnings today's docs held were fixed in the comments, but seven in `nova build --help`'s text, allowed on `BuildCmd` alone so the help does not change. 6.7 is now three pull requests, as the maintainer chose: this one, then the error index and `std/dom` (6.7b), then the references (6.7c). No item's visibility, no diagnostic, no snapshot and no dependency changes; beside the doc comments, what changes is the 22 roots' attribute, the test file, one attribute on `BuildCmd` and the CI step. `nova-cli` and `nova-bench-http`, binaries alone, are untouched.

## Changes

- The 22 library roots: `deny(missing_docs)` as an inner attribute, after the `unsafe_code` attribute (in `nova-runtime` after its crate doc), with its comment.
- Doc comments on the 755 public items rustc reported, in 14 crates (830 lines, 591 of them, about 71%, in the AST, HIR, MIR and lexer): what each holds or does, in the code's terms; thirteen struct-like variants laid one field per line so each field carries its doc.
- `crates/nova-cli/tests/security.rs`: `every_library_denies_missing_docs` (rule 1: each library root denies the lint; rule 2: nothing else in a library's sources names it, empties a doc or hides an item), on 6.6's reader of crate roots, which now gives each root's kind; rule 9 of the workflows' test.
- `.github/workflows/ci.yml`: the Clippy job runs `cargo doc --locked --workspace --no-deps` with `RUSTDOCFLAGS: -D warnings`, after its two Clippy runs.
- rustdoc's 64 warnings fixed in 61 doc lines (links to private or missing items unlinked, placeholders and addresses in backticks, one link renamed), and `#[allow(rustdoc::invalid_html_tags)]` on `BuildCmd`.
- ADR 0070; `CONTRIBUTING.md`; `CHANGELOG.md`'s `[Unreleased]`; dated notes in the Phase 6 plan (6.7 in three pull requests), the master spec and ADR 0062.

## Testing

- [x] `cargo test --workspace` passes: `@SUITE@` (passed, failed, ignored) here, with `RUST_BACKTRACE=1`, the one failure an IPv6 test this machine cannot run. Expected on CI: `3013 0 9`, `3010 0 9` and `2984 0 9` on Linux, macOS and Windows.
- [x] `cargo test --workspace --test selfhost` passes: 73 passed, 3 ignored, in @SH@ s here.
- [x] `cargo fmt --all -- --check` passes.
- [x] `cargo clippy --all-targets --all-features -- -D warnings` passes, on the local stable, as does the Playground job's Clippy for wasm32.
- [x] `cargo clippy --all-features --test selfhost -- -D warnings` passes.
- [x] New tests added for new functionality: 2 in the workspace; @MUTANTS@ mutants, @ASEXPECTED@ as expected.
- [x] CHANGELOG.md updated.
- `RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps`: 24 crates documented, no warning. Rust 1.78: `cargo check --locked --workspace` under `-D warnings`, @MSRV@. The diff outside the test adds or changes comment lines, the 22 attributes and `BuildCmd`'s allow alone, layout aside (the variants' fields), held by the plan's check. No manifest, lock, `.nova` file or snapshot changes.

## Stability

- [x] Changes nothing the stability promise covers
- [ ] Changes std's public API or a command's `--help`: the snapshots are updated, and the diff is meant
- [ ] Needs an RFC (docs/rfcs/README.md): RFC ____
- [ ] Breaks the promise, or is an exception: recorded in CHANGELOG.md and an ADR

The Rust crates' API is not promised (`docs/stability.md`), and it does not change: no item's visibility, signature or behaviour. `nova build --help` is unchanged, its snapshot with it. A local `cargo build` of a library now fails on an undocumented public item, by design; `CONTRIBUTING.md` says so.

## Phase Gate Criteria

Phase 6.7a's gate (spec §12), the Rust part of the plan's gate item 3. Run here, on Linux: the 22 roots' `deny`, the test's two rules and their mutants; every gap the lint finds in the libraries and their test builds, on Linux and in the playground's wasm32 build; `cargo doc` with warnings denied over the whole workspace, the binaries' docs included, and rule 9 holding the step; the diff rule (no visibility changed); fmt, Clippy, MSRV 1.78, the suite and `selfhost.rs`. For this pull request's CI to show, not yet run: the 22 `deny`s and the `cargo doc` step on Windows and macOS, expected to find nothing; the step's time on each system; the MSRV job's wasm32 check of the playground under 1.78; and the Test counts on three systems. Every new doc line was read against the code by the plan's fresh review; whether a doc stays true is a review's, as for any comment.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  Then its figures, from this branch's last runs (Steps 2 to 5, or Step 8's
  if it ran them again), all in one tool call, since the variables live in
  its shell alone:

  ```sh
  suite=$(cat "$P/exec67/s13-a.txt" "$P/exec67/s13-b.txt" "$P/exec67/s13-c.txt" | grep '^test result' | awk '{p += $4; f += $6; i += $8} END {print p, f, i}')
  sh=$(grep -ho 'finished in [0-9.]*s' "$P/exec67/sh-13.txt" | sed 's/finished in //; s/s$//')
  amended=$(sed -n 's/^## Amendment (\([0-9-]*\))$/\1/p' docs/superpowers/specs/2026-12-19-phase-6-7a-missing-docs-design.md)
  msrv="not run here, its index unreadable offline: CI's MSRV job settles it"; tail -n 1 "$P/exec67/msrv.txt" | grep -q Finished && [ "$(grep -c '^warning\|^error' "$P/exec67/msrv.txt")" = 0 ] && msrv="clean, offline"
  last() { awk -F '\t' '{last[$1] = $0} END {for (k in last) print last[k]}' "$P/exec67/mut/results.txt" | grep -c -- "$1"; }
  asexpected=$(last ', as expected'); total=$(awk -F '\t' '{print $1}' "$P/exec67/mut/results.txt" | LC_ALL=C sort -u | wc -l)
  echo "suite '$suite'; selfhost '$sh'; amended '$amended'; msrv '$msrv'; mutants $total, as expected $asexpected"
  sed -i "s/@SUITE@/$suite/; s/@SH@/$sh/; s/@AMENDED@/$amended/; s/@MSRV@/$msrv/; s/@MUTANTS@/$total/; s/@ASEXPECTED@/$asexpected/" "$P/exec67/pr67-body.md"
  grep -c '@[A-Z_]*@' "$P/exec67/pr67-body.md"
  grep -cE '`[0-9]+ [0-9]+ [0-9]+` \(passed|3 ignored, in [0-9.]+ s here|amendment of 20[0-9]{2}-[0-9]{2}-[0-9]{2};|; [1-9][0-9]* mutants, [1-9][0-9]* as expected|-D warnings`, (clean|not run)' "$P/exec67/pr67-body.md"
  ```

  Expected: `suite '3012 1 9'; selfhost '<Step 3's time>'; amended '<the
  plan's commit's day>'; msrv 'clean, offline'; mutants 26, as expected
  26`, or this run's own figures, none empty; then `0` (no placeholder
  left) and `5` (the five lines hold values where the placeholders were;
  an empty variable fails this count). Any other count: the body is
  written again from its here-document and this block run again, in one
  tool call. If Step 8 added tests, the "Expected on CI" counts and the new
  tests' line are brought up to date first, and recorded in the ledger.
  Check it: no local path (`grep -c '/tmp\|/home\|/root\|exec67'
  "$P/exec67/pr67-body.md"` prints 0), no person, no model identifier, the
  last three lines as written.

  Then the main session asks the user for the push and the pull request,
  with the branch's head and the figures. **Stop here until the user
  answers.** On their word, each a command of its own:

  ```sh
  git push -u origin claude/loving-archimedes-frtf5q-67a
  gh api -X POST 'repos/{owner}/{repo}/pulls' -f title='Phase 6.7a: missing_docs on every library crate' -f head=claude/loving-archimedes-frtf5q-67a -f base=main -F body=@"$P/exec67/pr67-body.md" --jq '.number, .html_url, .head.sha, .draft'
  gh api 'repos/{owner}/{repo}/pulls/<n>' --jq .body > "$P/exec67/pr67-body-back.md"; diff "$P/exec67/pr67-body.md" "$P/exec67/pr67-body-back.md" > "$P/exec67/pr67-body-diff.txt"; echo "diff $?"; tail -n 3 "$P/exec67/pr67-body-back.md"
  gh api 'repos/{owner}/{repo}' --jq '.owner.login, .name'
  ```

  The push is retried with backoff on a network error (2, 4, 8, 16 s, four
  times). Expected: the pull request's number and address, the head's 40
  hex digits (`git rev-parse HEAD`'s) and `false` (not a draft, R12);
  then `diff 1`: the server is expected to rewrite the body's last lines
  (decision 30; on #161 they came back as the session's address, a rule
  and the server's own "Generated by" line), `pr67-body-diff.txt` showing
  those lines and nothing else (the body holds no inner attribute's `#![`,
  which #161's server also rewrote as `#[`). The one re-send follows the
  plan's rule (decision 30): if the body came back changed, `gh api -X
  PATCH 'repos/{owner}/{repo}/pulls/<n>' -F
  body=@"$P/exec67/pr67-body.md" --jq .number` once, the read-back and
  `diff` again, and the main session tells the user what the body says,
  whatever it is; no more sends. Then
  `subscribe_pr_activity` with the owner and the repository the last
  command printed, and the number. A 403 from the proxy on any of these is
  a denial: the main session tells the user and stops.
- [ ] **Step 10: CI on the pull request.** When the run finishes (the
  subscription wakes the session), the main session finds CI's run for the
  head (Conventions: `ci.yml`, `event=pull_request`, the run whose
  `head_sha` is the head's) and its jobs, and checks that no other
  workflow ran for the head (`actions/runs?head_sha=`: CI's alone,
  decision 29); the helper (Conventions), given the run's id and its jobs'
  ids, writes `$P/exec67/ci-<run>.txt`. Expected (decision 29; spec §4):
  - **21 jobs, all green.** Test: `3013/0/9`, `3010/0/9` and `2984/0/9` on
    Linux, macOS and Windows (`main`'s `3011/0/9`, `3008/0/9` and
    `2982/0/9` at `e5901d9c`, with the two new tests on each: neither is
    limited to a system; the IPv6 test passes there), 119 `test result:`
    lines each; the advisory `--ignored` step as on `main` (macOS's three
    GC and task-root tests may fail there, advisory and old). **Clippy**
    (three legs): both Clippy runs `Finished`, no warning, the 22 `deny`s
    on each system; the `cargo doc` step `Finished`, "Generated ... and 23
    other files", no warning; each leg's step time in the ledger, for the
    gate's report to the user, not ADR 0070 (decision 39). **MSRV
    (1.78):** `Finished` with the 22 `deny`s under `-D warnings`, and the
    playground's wasm32 check; its
    time against `main`'s 56 s. **Selfhost:** 73, 71 and 67 passed, 3
    ignored; the bootstrap S1 == S2 == S3, about `main`'s 7,792,296 bytes,
    N's `.ll` 13,046,383 bytes; the times about `main`'s. **Playground,
    Browser, Installed nova, Packaged nova, Rustfmt, Dependencies, VS Code
    extension:** green, their figures about `main`'s (the playground's
    2,186,390 bytes after `wasm-opt`).
  - **What Windows and macOS report** (spec §3.3, §4): a
    `missing documentation` error on either Clippy leg, or a rustdoc
    warning in either leg's step, is a gap Linux could not see. The helper
    copies each error with its file and line into the summary; the main
    session reports them to the user, with the count, and a fix waits for
    their word: a forward commit adding the docs (doc lines alone, L8),
    test first by the leg itself, after the review's fixes, which are
    pushed by then, not in them as spec §3.3 and §4 and ADR 0070 §12 say
    (decision 39; the amendment's item 17). The same commit brings ADR
    0070 up to date, by the records' rule (Step 8): §12's last sentence
    (`:324-325`), with the count, by system, and that the fix came after
    the review's fixes; and its Status (`:14-17`, "the figures here are
    local ... and name no CI run of this pull request (§12)"), which then
    says that §12's count is from this pull request's CI; the ADR keeping
    Task 12's day, `cites70.py`'s rows if a cited line moves. Its message,
    its runs (Step 8's for a `.rs` fix, the message's check and the
    records' checks) and its commit are those of "Any other failure" below. If
    neither leg reports a gap, nothing is committed and §12's sentence
    stays as Task 12 wrote it: it says what is done with what the legs
    report, and with nothing reported its condition never comes true
    (decision 39).
  - **A job GitHub cancelled with no runner** (as the Dependabot pull
    requests' macOS jobs were on 2026-12-19): the main session asks the
    user, and on their word re-runs the run's failed jobs once
    (Conventions, "Writes").
  - **Any other failure or difference** from these figures: the helper
    copies the failing test's output into the summary; the main session
    reports it to the user, and a fix waits for their word: a forward
    commit, test first, as in Step 8, the records brought up to date in
    the same commit. Its message first, then its subject set to what it
    fixes in place of the angle brackets' words, each a command of its
    own:

```sh
cat > "$P/exec67/msg-67-ci.txt" <<'EOF'
6.7a: <what this pull request's CI showed, fixed>

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

    `sed -i '1s/<.*>/WORDS/' "$P/exec67/msg-67-ci.txt"` with the subject's
    words, which hold no `/`, `&` or backslash, then `head -n 1
    "$P/exec67/msg-67-ci.txt" | grep -c '[<>]'`, which prints `0`, and
    `head -n 1 "$P/exec67/msg-67-ci.txt"`, the subject as meant. Then,
    before the commit, what runs again, each with this step's labels:
    always the checks (Conventions) and Task 11's `cargo doc`; for a doc
    change in a `.rs` file, the rest of Step 8's list (`S --test
    security`, `S --test stability`, `S --doc`, `nova fmt --check`, and the
    wasm32 Clippy if the playground changed); for a change to
    `security.rs` or `ci.yml`, Step 2's suite; always the message's check,
    as Step 8 checks its own, `python3 -I "$P/exec67/recchk70.py"
    "$P/exec67/msg-67-ci.txt"` with `BASE70` as in Step 4 (Expected as in
    Step 8: `recchk: ok`, or `FAIL files: not records: [...]` naming
    exactly the files outside the six records that the review's fixes and
    this fix changed, none on a record or the message); Step 4's other
    records' checks if it touches a record, with a `HISTORY` row in
    `redate.sh` if it adds a dated line; and the mutants whose files it
    changes, after the commit, as in Step 8. Then `git add -A`, `git
    status --short`, `git commit -F "$P/exec67/msg-67-ci.txt"`, the push on
    the user's word, and this step again.

  The figures go in the ledger.
- [ ] **Step 11: The merge, on the user's word** (decision 36).
  - The main session asks the user to merge, with CI's figures and what
    Windows and macOS reported. **Stop here until the user answers.**
  - **Has `main` moved?** `git fetch origin main` (retried with backoff),
    then `git rev-parse origin/main`, which must print the 40 hex digits of
    `07027df9`, the spec commit's parent (`git rev-parse 07027df9` prints
    them). If it prints another, `main` moved (a Dependabot update, as on
    2026-12-19): stop, and the main session asks the user, with `git log
    --oneline 07027df9..origin/main`; `main`'s ruleset asks for the branch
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
    next event, never with a `sleep`, and merge only
    once it reads `true`. Never auto-merge. Then `unsubscribe_pr_activity`
    for the pull request.
  - **Then `main` again:** `git fetch origin main` (retried with backoff);
    `git diff --stat HEAD origin/main` prints nothing (the merged tree is
    the branch's), and `git log --format='%H %s' 07027df9..origin/main`
    lists the pull request's commits (the spec's approval, this plan's,
    Tasks 1 to 12's, and the review's and CI's fixes if any), each with a
    new hash; `main`'s hashes go in the ledger.
  - **If a fetch is refused** (by a permission or safety rule, or a network
    error after the retries), read only: `gh api
    'repos/{owner}/{repo}/commits/main' --jq '.sha, .commit.tree.sha'`
    gives `main`'s head and its tree, which stand for `origin/main` in the
    checks above (before the merge, its head against `07027df9`; after it,
    its tree against `git rev-parse 'HEAD^{tree}'`). Record the refusal and
    the comparison in the ledger.

## After the merge

### Task 14: `main`'s CI, the checks on `main`, and 6.7a's gate

- [ ] **Step 1: `main`'s CI.** Arm a check-in (`send_later`, about 20
  minutes; Conventions); when it fires, find `main`'s CI run for the merged
  head (the runs of `ci.yml` with `branch=main&event=push`, the one whose
  `head_sha` is `main`'s head after Task 13, Step 11), read its `status`
  and `conclusion`, and arm another check-in if it is not `completed`. It
  is accepted by its conclusion, `success`, and its tree: `git diff --stat
  HEAD origin/main` prints nothing, or, if the fetch was refused, the tree
  of `gh api 'repos/{owner}/{repo}/commits/<its head_sha>' --jq
  .commit.tree.sha` is `git rev-parse 'HEAD^{tree}'`. The helper summarises
  its logs as for Task 13, Step 10; the figures go in the ledger, each
  against Task 13, Step 10's (the same counts, 21 jobs, the `cargo doc`
  step on three systems and its times, the MSRV job's time, the
  bootstrap's size). The Benchmarks workflow runs, as after every merge.
- [ ] **Step 2: The checks on `main`.** On a detached `origin/main` (`git
  checkout --detach origin/main`, then back to the branch; if the fetch was
  refused, on the branch itself, whose tree Step 1 found to be `main`'s),
  each a command of its own:

  ```sh
  dfchk "Task 14 Step 2, before the build"
  cargo build --locked --workspace
  cargo test --locked --workspace --no-run
  cleantmp; dfchk "Task 14 Step 2, before the gate's tests"
  S --test security --test stability > "$P/exec67/main-gate.txt" 2>&1; echo "exit $?"; grep '^test result' "$P/exec67/main-gate.txt" | awk '{p += $4; f += $6; i += $8; n += 1} END {print p, f, i, n}'
  dfchk "Task 14 Step 2, before cargo doc"
  RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps > "$P/exec67/main-doc.txt" 2>&1; echo "exit $?"; grep -c '^warning\|^error' "$P/exec67/main-doc.txt"
  python3 -I "$P/exec67/diffrule70.py" 3dd19405 HEAD | tail -n 1
  sha256sum Cargo.lock
  python3 -I "$P/exec67/cites70.py" | tail -n 1; python3 -I "$P/exec67/thai70.py" | tail -n 1
  git status --short
  ```

  and Task 13, Step 4's first record check (`redate.sh --check` on ADR
  0070's day). Expected: each `Finished`; `exit 0` and `23 0 0 2`
  (`security.rs`' 20 and `stability.rs`' 3, or more by Task 13's fixes);
  `exit 0` and `0`; `diffrule: ok 57 files` (or Task 13's count);
  `b21f30d1...`; `cites: ok 10, paths 14` and `thai: ok 13`; nothing from
  `git status --short`; and `redate: ok`. Then back to the branch, and
  `cleantmp`.
- [ ] **Step 3: The gate** (spec §12, decision 38), for the user, item by
  item, from the ledger: merged by rebase on their word, CI green on the
  pull request and on `main`'s merged commit; the plan's gate item 3, its
  Rust part (`docs/phase-6-plan.md:55-56`): `missing_docs` denied on every
  library crate, the 22, by the attribute at each root, held by
  `every_library_denies_missing_docs`, no other attribute naming the lint
  in their sources and no empty or hidden doc; `nova-cli` and
  `nova-bench-http` untouched; every gap the lint finds on Linux, Windows,
  macOS and wasm32 filled, mostly one line per field and variant (L6), and
  what Windows and macOS reported, with the count, and, if they reported a
  gap, its forward fix and ADR 0070 §12's count and Status in that commit
  (decision 39); `cargo doc --locked
  --workspace --no-deps` under `RUSTDOCFLAGS=-D warnings` green in the
  Clippy job on three systems, held by rule 9, and every new doc line read
  against the code by the fresh review (L7); no visibility changed, by the
  diff rule (L8); the plan's 6.7 amended into three pull requests and ADR
  0070 recording L1 to L8 (L1 to L4); fmt, Clippy, MSRV 1.78 and the
  package gate; the differential on three systems and the bootstrap, S1 ==
  S2 == S3; ADR 0070 and spec §8's notes merged. The gate's other parts are
  6.7b's (std's documentation tests with `std/dom`, the error index and the
  link) and 6.7c's (the references' doc tests); the book's is 6.8's. The
  `cargo doc` step's times on three systems, which ADR 0070's §12 leaves to
  this pull request's CI, go to the user with the gate, from the ledger,
  not into ADR 0070 (decision 39), for a later record. Then 6.7b waits for
  the user's word.
