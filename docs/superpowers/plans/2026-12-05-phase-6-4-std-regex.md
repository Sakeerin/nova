# Phase 6.4, `std/regex`, Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use
superpowers:subagent-driven-development (recommended) or
superpowers:executing-plans to implement this plan task-by-task. Steps use
checkbox (`- [ ]`) syntax for tracking.

**Goal:** the Phase 6 plan's 6.4 (`docs/phase-6-plan.md:578-596`), as the
spec has it: `std/regex/lib.nova`, written in Nova, a parser, a compiler
and a Pike VM, on both targets and in the playground, with no runtime
function, builtin or crate; imported, `import regex`, the name `regex`
std's in S0's and N's tables and `nova-pm`'s; a documented subset of
Perl's syntax as Rust's crate reads it, each left-out form an error that
names it; ASCII classes and `(?i)`; offsets in characters; matching in
time linear in the text within three declared limits (nesting 128, counts
1,000, programs of 10,000 instructions); `Regex::new`, `Regex::escape`,
`as_str`, `is_match`, `find`, `find_all`, `captures`, `captures_all`,
`replace`, `replace_all` and `split`, `Match`, `Captures` and
`RegexError { message, at }`; the `regex` crate 1.13.1 as an oracle, a
dev-dependency of `nova-cli` (one `Cargo.toml` edit, one `Cargo.lock`
line); eight goldens, the hostile tests, the playground's ninth example;
`nova-spec/20-STDLIB.md` §20 and `docs/stability.md`'s two passages; ADR
0066 and the dated notes. No new crate, job, tool or rustup target; no
workflow change. After the merge, on the user's word: `main`'s CI, the
checks on `main`, and spec §12's gate; then 6.5 waits for the user's word.

**Architecture** (S0 is the Rust compiler under `crates/`, N the Nova
compiler under `selfhost/`, std `std/`; S0's and N's tables change in one
commit):
- **Task 1, the module and its tables:** `std/regex/lib.nova` (the parser,
  every error of §3.2, `Regex::new`, `as_str`, `escape`, `RegexError`),
  `std/lib.rs`, `crates/nova-resolver/src/lib.rs` (`STD_MODULES`,
  `WASM_STD_MODULES`, `IMPORTED_STD`, `RESERVED_MODULE_NAMES`),
  `selfhost/src/builtins.nova` (N's same four; its `STD_INTERNAL` does
  not change), `crates/nova-pm/src/name.rs`;
  the golden `regex_errors`, the resolution cases, the snapshot, the lists
  and counts that name std's modules.
- **Task 2, the compiler and the Pike VM:** `is_match`, `find`, `Match`;
  the goldens `regex_syntax` and `regex_semantics`'s first part; the
  oracle `crates/nova-cli/tests/regex_oracle.rs` with its generator's P1
  rule, the dev-dependency and `Cargo.lock`'s line.
- **Task 3:** `captures`, `find_all`, `captures_all`, `split`, `Captures`;
  `regex_semantics`'s rest with P1's three lines; the oracle's next
  operations; the check, MIR and E0002 cases.
- **Task 4:** `replace` and `replace_all`; the goldens `regex_replace` and
  `regex_api` (its escape line part 4's); the oracle's replacements.
- **Task 5:** the module's words on linear time and the limits; the goldens
  `regex_limits` and `regex_linear`, `regex_linear`'s timed test and the
  WASM memory test (at part 4's size).
- **Task 6:** the playground's ninth example, `regex_tour`.
- **Task 7:** `nova-spec/20-STDLIB.md` §20 and its notes, `docs/stability.md`'s
  two passages (spec §3.7.4), the module's `//!` example calling every
  public item.
- **Task 8, the records:** ADR 0066 (new), `CHANGELOG.md`'s
  `[Unreleased]`, the plan's two notes, the master spec's note, the dated
  notes in ADRs 0025 (three), 0063 and 0064.

**Tech Stack:**
- Nova for the module and the goldens; Rust (MSRV 1.78, edition 2021) for
  the tests; the `regex` crate 1.13.1 (`regex-syntax` 0.8.11,
  `regex-automata` 0.4.18) as `Cargo.lock` holds it already, through
  `criterion`.
- Python 3 for this plan's checks; Node 22 for the WebAssembly tests and
  the playground's; `clang-18` for the `--release` tests and the
  bootstrap; Playwright's Chromium for the playground's browser test.
- **One `Cargo.toml` edit and one `Cargo.lock` line, both in Task 2's
  tests block; no new crate, feature or package; no workflow change.**

**Spec:**
`docs/superpowers/specs/2026-12-05-phase-6-4-std-regex-design.md`,
approved by the user on 2026-12-05 as drafted (`f649ea52`), with its dated
amendment, which this plan's commit appends, dated that commit's day
(decision 27).
- Read its header, §1 to §12, and the amendment, before Task 1.
- The user's decisions are decisions 1 to 12 here (R1 to R12), the
  approval decision 13, the rulings P1 and P2 decisions 14 and 15; the
  main session's rulings (a) to (f) on the prototype and the split, of
  2026-12-05, are decisions 16 to 21.

**Base:** `f649ea52` ("docs: the Phase 6.4 spec is approved"), `main`
`594bed59` ("6.3: two new tests on Windows, colour and CRLF, fixed",
#157) and the spec's commit, whose whole suite gives `2903 1 9` here (116
`test result:` lines, the IPv6 test the only failure) and `selfhost.rs`
73 apart. The branch is `claude/loving-archimedes-frtf5q-64`, at
`f649ea52`, then this plan's commit (decision 27).

**Checked on 2026-12-05 and 2026-12-06, before execution:**
- **A prototype built 6.4 whole** on a local branch from `f649ea52`, never
  pushed: part 1 `7b60a14f` (the registration) and `cdc69d51` (the parser
  and its errors); part 2 `45fa0821` (the compiler, the Pike VM,
  `is_match`, `find`, the oracle and its dev-dependency) and `de948149`
  (`captures`, `find_all`, `captures_all`, `split`); part 3 `38c16de5`
  (the replacements), `1251ee21` (P1 and P2), `8b548e94` (the limits and
  linear time), `667d76e4` (the playground's ninth example) and
  `eb59e042` (§20 and the stability page); part 4 `04788e68` (two tests
  the mutants found short) and `79728ccb` (ADR 0066, the CHANGELOG and
  the notes). Then the main session's rulings, forward: `c92b9475` (ADR
  0064's note, ruling (a)), `3605f08a` (each record's own date its
  commit's day, ruling (b)) and `7df253da` (ADR 0066 names this plan's
  path, ruling (c)); rulings (d) and (e) asked no change of the
  prototype's files (decisions 19 and 20). Then the replay's one fix,
  forward: `f148c31f` (two of ADR 0066's citations of the Phase 6 plan
  given as they stand after its 6.4 note, decision 24). Then the plan's
  fact-check's fixes, forward, records alone (decision 24): `43953bd0`
  (ADR 0066's figures and counts as their sources give them), `eb8c0b10`
  (its table of mutants with the two this plan added, S28 and S29) and
  `7d357ab7` (the Phase 6 plan's 6.4 note counting those 30). Then the
  second fact-check's, forward, records alone (decision 24): `7a672df8`
  (ADR 0066 says which new cases the mutants' reports name, shows the
  other three failing, and labels S28's and S29's two times) and
  `0278666e` (`selfhost.rs`'s times as their runs give them, in ADR
  0066 and the Phase 6 plan's two notes), the fixed tip.
- **The split** (decisions 22 to 26): a local branch from `f649ea52`, one
  commit a patch, fourteen patches: Task 1 `87ffefe5` (tests), `62667f2e`
  (code); Task 2 `bdcf557e`, `ae051a28`; Task 3 `eafd7241`, `54fb64d6`;
  Task 4 `4182594a`, `cfe3a75f`; Task 5 `10e592ef`, `bf1e7119`; Task 6
  `fedd4264`, `77483793`; Task 7 `ce2441f9`; Task 8 `38a2ed70`, made
  again from each fixed tip, Tasks 1 to 7 kept (before the fact-checks
  it was `1c0776f5`, from which `38a2ed70` differs in ADR 0066 and the
  Phase 6 plan's two notes alone:
  `crates/`, `selfhost/`, `std/`, `tests/` and every `Cargo.toml` and
  `Cargo.lock` the same). Its last tree is `0278666e`'s (`git diff
  0278666e` prints nothing); every patch applies with plain `git apply`,
  in order, on `f649ea52`, printing nothing, each applied tree its
  commit's; no added line holds trailing whitespace or a CR. 54 files,
  5,847 lines added, 56 removed. P1's and
  part 4's commits are folded into the items they belong to (ruling (f),
  decision 23).
- **The replay,** each step as written here, under the process limit:
  each tests patch failed as its Step 2 records, or, where a test cannot
  fail before its code, passed as its Step 2 says and decision 25 explains;
  each code patch passed the whole suite in three runs (`S`: `2906 1 9`
  at Task 1, `2911 1 9` at Tasks 2 and 3, `2915 1 9` at Task 4, `2920 1
  9` at Task 5, `2922 1 9` at Tasks 6 and 7, the IPv6 test the one
  failure, 116 result lines at Task 1 and 117 from Task 2), `selfhost.rs`
  apart (`SH`: 73 passed each time, in 166 to 212 s), `cargo fmt`, both
  clippy commands on the local stable (1.97) and `nova fmt --check std
  examples selfhost`; Task 7's page by `stab64.py`, failing before its
  patch and passing after, and its dates by `redate.sh`; Task 8's records
  by their checks.
- **The execution rehearsed** (decision 29), with every day set to
  2026-12-05 and again to 2026-12-06, last on 2026-12-06 after the
  second fact-check's fixes: in a detached tree on `f649ea52`, removed
  after, this plan's own text did each commit: its env file's functions,
  the plan's commit (the amendment dated the day), each task's blocks by
  `patch_block`, the dates by `redate.sh`, Task 7's and Task 8's checks,
  each commit with its message and its two trailer lines. Every block
  applied, printing nothing; each tree was its split commit's but for
  `docs/superpowers` and, on 2026-12-06, the dated lines alone; every
  script here-document is its source and compiles.
- **At the last commit** (Task 9; run at `1c0776f5`, whose code, tests
  and manifests the last commit keeps): the suite with `RUST_BACKTRACE=1`
  exported, `2922 1 9` (`1330 1 8`, `2 0 0`, `1590 0 1` in 139, 1 and 248
  s, 117 result lines), the oracle 10.32 s of it; `selfhost.rs` 73
  passed in 204.18 s (198.91 s at the base, the same day); fmt and both
  clippy commands clean on 1.97 and on 1.100.0; the Playground job's
  wasm32 clippy clean on 1.97 (15.64 s the first time, on the same code;
  2.18 s at `139b1cbf`); Rust 1.78's `cargo check
  --locked --workspace` clean in 31 s; `release_golden_suite` under
  `NOVA_REQUIRE_CLANG=1` with `clang-18`, passed (25.51 s); the bootstrap
  S1 == S2 == S3, 14,341,152 bytes each here (the debug runtime), N's
  `.ll` 13,026,170 bytes, 48.83 s (ruling (e): `594bed59`'s was
  13,023,224, by N's own tables); S1's golden suite 158 passed, 9
  excluded (80.16 s); `Cargo.lock` one line and `crates/nova-cli/Cargo.toml`
  the dev-dependency since `f649ea52`, no other `Cargo.toml`, no workflow.
- **The check cost** (R4, decision 38), at the last commit beside the
  base's own binaries, the same session: S0's `nova check` of hello world
  0.085 s to 0.117 s (debug, median of five), N's 0.467 s to 0.663 s, the
  playground's compile of it 87.6 ms to 103.8 ms the first time and 47.5
  ms to 53.4 ms as the median of five processes' medians; the
  prototype's part 4 measured +31%, +30% and 37.8 to 47.5 ms on a quieter
  machine. S0's tip figure is the `nova` the tests' build left in
  `target/debug` (202,800,712 bytes, the dev-dependency's features
  unified); with `cargo build`'s own (197,354,976 bytes, as the base's
  `nova-base`, 197,017,568, was built), which Task 9, Step 4 now builds
  before timing, the fact-check pass read 0.100 s to 0.113 s, then 0.101
  s to 0.123 s, a busy machine.
- **The playground** (`PGW`, the Playground job's build): `nova_playground.wasm`
  2,136,874 bytes raw and 672,974 under `gzip -9` at the base, 2,303,530
  and 714,285 at the last commit: 166,656 (7.80%) and 41,311 (6.14%)
  more. On the page `build.mjs` makes without `wasm-opt` (715,930 bytes
  gzipped, its zlib level 9; 8 files, 9 examples), the playground's two
  tests pass: under Node, hello 111.0 ms, `regex` 53.6 ms, 42 kinds, 15
  ran right at 128, all P0002 at 129, 3,729.6 ms; in Chromium (the
  installed Playwright), the compiler ready 74 ms after navigation, hello
  world's first compile 112.0 ms, 84 cases, no throw, 102 Runs and 8
  requests, 28 s.
- **The mutants** (decision 36): 30, spec §5's revised by the prototype's
  part 4 (S22 equivalent, S22b in its place; S27 may pass) and two the
  plan's fact-check added on N's tables (S28, S29), all run by this
  plan's own commands at the last commit's code: S1 to S27 at
  `1c0776f5`, S28 and S29 at `139b1cbf`; 28 caught, each by exactly the
  tests it should be; S22 passes, equivalent; S27 passes (it may).
- **What the checks left standing,** each recorded or handed on: macOS's
  and Windows' runs of 6.4, the Release workflow's run on this pull
  request and the Selfhost job's lines with the larger std, which only
  this pull request's CI runs (ADR 0066 §13); the optimised playground's
  size, which only CI measures; the MSRV job's wasm32 check, which needs
  a wasm32 target the local 1.78 does not have; the package gate, which
  needs the network; and what no test holds, in decision 39.

## Global Constraints

- **The workspace's minimum Rust stays 1.78,** edition 2021. CI's MSRV job
  runs `cargo check --locked --workspace` under `RUSTUP_TOOLCHAIN=1.78.0`
  with `RUSTFLAGS=-D warnings`, which checks the code but not the tests,
  so no dev-dependency is compiled there (the `regex` crate's floor, 1.65,
  is under 1.78 anyway); the replay ran it clean at the last commit (Task
  9, Step 4). The diff adds 1,138 lines of Rust, 60 in `src` files (the
  tables, a resolver unit test, the counts) and 1,078 in test files, the
  oracle 858 of them. A scan of all 1,138 for the forms stabilised after
  1.78 (`Option::is_none_or`, `LazyLock` and `LazyCell`,
  `std::path::absolute`, inline `const` blocks, `&raw`, `unsafe extern`,
  `Option::take_if`, `split_at_checked`, `iter::repeat_n`, `#[expect]`,
  `core::error`, `fs::exists`, `isqrt`, `get_or_insert_default`,
  `is_sorted`, `trim_ascii`, `Vec::pop_if`, `get_disjoint_mut`, let
  chains, async closures, `as_chunks`, `extract_if`, `NonZero<T>`,
  `unbounded_shl`, `iter::chain`, `PanicHookInfo`) found none; the newest
  form is `let`-`else` (1.65, the WASM memory test).
- **One `Cargo.toml` edit and one `Cargo.lock` line, no other; no new
  crate, feature or package; no workflow change.** Task 2's tests block
  carries both: `crates/nova-cli/Cargo.toml`'s `[dev-dependencies]` gains
  `regex = "=1.13.1"` with its comment, and `Cargo.lock`'s `nova-cli`
  list gains `"regex",` (decision 26). Nothing runs cargo to resolve it:
  the block is applied, and the lock's sha256 is checked, `736f7488...`
  before and `523a0c5b...` after (Task 2, Step 2). Every other
  `Cargo.toml` stays as it is. If a step seems to need another change,
  stop that task and ask the user.
- **No `unwrap()` outside test files and `#[cfg(test)]`** in Rust; std's
  module unwraps nothing it does not own (its `//!` and item examples are
  doc tests). Every public item of the module is documented
  (`std_is_documented`).
- **Host builds select the whole workspace,** `--workspace`, with `--test
  NAME`, `--lib` or `--exclude CRATE` to narrow it, never `-p` (cargo
  would build and link a copy of every test executable for each `-p`
  selection, and the disk has no room for it). The wasm32 commands alone
  take `-p nova-playground`, as CI's Playground job writes them: the one
  wasm32 build, `PGW` (Conventions), and the job's wasm32 clippy (Task
  9, Step 3), each into the wasm32 target's own directory. The clippy
  commands and `cargo fmt --all` are written as CI writes them.
- **No new rustup target or toolchain, no npm install, no network.** Rust
  1.100.0 and 1.78.0, the wasm32 target of the stable toolchain, Node 22
  and `clang-18` are installed, and so are Playwright in `/opt/node-tools`
  and its Chromium (where `PLAYWRIGHT_BROWSERS_PATH` points), for the
  playground's browser test. The env file exports
  `CARGO_NET_OFFLINE=true`, so no cargo command reaches the network.
  **Tests never touch the internet;** no step runs `nova login`, fetches a
  package or calls GitHub but the main session's steps.
- **Temporary names are fixed.** The tests the diff adds use these, each
  under the system's temporary directory (`TMPDIR`, Conventions), each
  removed and made afresh by the test that uses it:
  `nova-regex-test-linear` (`run_tests.rs`, `regex_linear`'s timed test),
  `nova-regex-test-wasm-memory` (`wasm_tests.rs`, the WASM memory test),
  and `nova-regex-oracle-1688868632723457` and
  `nova-regex-oracle-1688868632723458` with their `-home` siblings
  (`regex_oracle.rs`, one a seed, `0x0006_0004_5EED_0001` and `_0002` in
  decimal): every fixed name the diff's added lines give (a diff of the
  names `fresh` and `temp_dir().join` take, `f649ea52` against the last
  commit). The goldens run in the golden helpers' existing directories;
  `wasm_tests.rs`'s E0093 test adds `regex.nova` to its own existing
  directory. `$NOVA_HOME` is the env file's, and each test that needs a
  fresh one makes its own, as before.
- **Never clean `/tmp/nova-*`:** `nova test` keeps built binaries in
  `/tmp/nova-test-bin`, and other runs' directories are there.
- **insta writes nothing in a check here.** The snapshot
  `stability__std_regex.snap` comes in Tasks 1 to 4's tests blocks, each
  task's own version. Every run that may fail a snapshot (Tasks 1 to 4,
  Step 2; the mutants) sets `CI=1`, so insta writes no `.snap.new`; the
  env file unsets `CI`, `TF_BUILD` and every `INSTA_` variable insta
  1.48.0 reads, so no other run updates one. `git status --short` lists
  only the task's files after every run.
- **`RUST_BACKTRACE` is `0` in every shell here** (Conventions), and `1`
  for Task 9, Step 2: CI's jobs export `RUST_BACKTRACE=1`, so the whole
  suite runs once with it.
- **The process limit.** Every test, mutant and suite runs under the cap
  of the Conventions.
- **Work in one tree.** Never build in another worktree, and never run two
  suites, or a suite and `SH`, at once: the tests' fixed directories are
  shared.
- **Keep `df -m /` at 6,451 MiB or more at every reading.** The suite's
  third run makes about 2.4 GB of the tests' fixed temporary directories
  under `TMPDIR`. So `cleantmp` (the env file's) removes them before each
  of `S`'s three runs and before `SH`; the disk check (Conventions) runs
  before every build and every run, and is logged again right after every
  run of `S` and every `SH`. **Before `S`'s third run it must read at
  least 8,950 MiB,** and a third run takes about 2,450 MiB (2,435 to
  2,464 in the replay), so 8,950 leaves 35 MiB over the floor after the
  worst drop seen (8,950 less 2,464 is 6,486; 6.3's 8,900 would leave
  6,436, under it: decision 33): **under 9,000,** first `rm -rf
  "${P:?}/exec64/target-1100"` if it is there, then `dedup.py` (Task 0,
  Step 1), each between commands, never while one runs, then the check
  again; in the replay `dedup.py` always brought it to 9,147 MiB or more,
  and each third run began at 9,118 or more; still under 8,950: stop and
  ask the main session. **Any reading under 6,451
  MiB,** before or after anything, is a stop: `cleantmp`, the reading in
  the ledger, and the main session asks the user. `dedup.py` keeps every
  executable cargo names for this plan's commands and removes the rest in
  `target/debug/deps`, each by its literal path (in the replay it removed
  3 to 33 at each code commit, the most, 33 at Task 2, 7,470 to 9,150
  MiB, the dev-dependency giving `nova-cli`'s test executables new
  names); never `cargo clean`. A run with a narrower selection of tests
  (`--test stability` among a few) builds `nova` with another feature set,
  about 0.5 GB, which `dedup.py` removes later. The Rust 1.100 clippy uses
  a target directory of its own, `$P/exec64/target-1100` (about 0.4 GB),
  made only at Task 9, Step 3, if the disk reads at least 9,000 MiB
  before it, and removed right after; the Rust 1.78 check uses one under
  `/dev/shm`, removed after. **The replay's readings:** the lowest, 6,682
  MiB, came right after the last commit's third run, which began at
  9,118; every third run ended between 6,682 and 6,815.
- **The plan's removals, each by a literal path or a `"${VAR:?}"` one,**
  never `/tmp/nova-*`: `cleantmp`'s `find "${TMPDIR:?}" ...` (the env
  file); `rm -rf "${P:?}/exec64/target-1100"` (the disk rule above, the
  Conventions' disk check and Task 9, Step 3);
  `rm -rf /dev/shm/nova-msrv-64` (Task 9, Step 4); `rm -rf
  "${P:?}/exec64/n-home"` (Task 9, Step 4, N's build); `dedup.py`'s, each
  executable by its literal path (Task 0, Step 1); and `mutrun64.py`'s
  emptying of `TMPDIR` before each build and run, as `cleantmp` empties
  it, only when `TMPDIR`'s real path lies inside `$P`'s: an empty value,
  `/`, `/tmp`, `$P` itself or a path outside it is refused, nothing is
  removed and the mutant's log says so (Task 9, Step 1). Nothing else is
  removed.
- **Never use the Write or Edit tool for text that holds a backslash-u
  escape,** a backslash and `u` followed by four hex digits or by a code in
  braces: they decode the escape into the character. Three of the
  patches hold such escapes in the text they add, on purpose: Task 2's
  tests block 35 lines (the oracle's Nova program writes `$` as one, and
  the goldens' quoting helper writes a control character as one), Task
  3's 3 and Task 4's 4; Task 3's tests block also removes a line that
  holds one (a comment of `regex_semantics.nova`), so 43 lines of this
  plan hold one, every one inside a block; ADR 0066 names the form in
  words. So apply the
  patches with `patch_block`, from the committed plan, and never retype a
  block, edit this plan or copy a block with those tools.
- **No patch adds a CR, a NUL or trailing whitespace,** and none ends a
  file with a blank line, so `git apply` prints nothing (decision 22).
- **Nothing writes into the repository but the patches, `redate.sh`
  (Tasks 7 and 8) and `mutrun64.py`,** whose mutants each edit files for
  the length of a run and restore them with `git checkout --`, the tree
  checked clean before and after each (Task 9, Step 5).
- **The records' rule** (the spec's header): every record names `main`'s
  commits only, by 8 characters; pull request numbers are allowed; no
  `proto/` or `split/` branch, no local or scratch path, no person's name
  or email, no model identifier; no record names a CI run of its own pull
  request (decision 19). The records name `594bed59` and `4fe11d55`; Task
  8's `recchk66.py` holds the rule.
- **Push and open the pull request on the user's word only.** Task 9,
  Step 9 stops before any push, and the main session asks the user.
  **After the push, nothing is amended or force-pushed without the user's
  word.**
- **Merge by rebase, on the user's word only,** pinned to the head (`sha`,
  the full 40 hex digits), after checking that `main` has not moved.
  Never enable auto-merge. Nothing is published and no tag is made in 6.4:
  the Release workflow runs on this pull request, but its `publish` job
  runs only on a tag's push (`.github/workflows/release.yml:378`).
- **The main session, not a subagent, does every GitHub action and asks
  the user each question:** how to execute this plan (the step before Task
  0), the push and the pull request (Task 9, Step 9), and the merge (Step
  11). The GitHub MCP tools are retired: it pushes and fetches with git
  (`git push -u origin claude/loving-archimedes-frtf5q-64`, `git fetch
  origin main`, each retried with backoff on a network error) and does
  everything else with `gh api` REST (decision 37): GraphQL is refused, so
  `gh pr`, `gh issue` and the other porcelain fail, and none is used. A
  push, fetch or write refused by a permission or safety rule, or by the
  proxy (an HTTP 403 on a write), stops that action: the main session
  tells the user and never works around it. A helper agent that reads
  CI's logs is read-only and writes nothing to GitHub.
- **This machine is Linux.** macOS and Windows results come from CI; what
  differs there is reasoned from the code (Review Focus 7).

## Conventions

- **Scratch directory:** `$P` is the session's scratch directory, outside
  the repository, exported by the env file below: the plan's scripts read
  it from the environment.
- **The executor's directory:** `$P/exec64/`. Every script this plan
  writes, every commit's message, every output and every log goes there:
  the mutants' `mut/`, the temporary files' `tmp/`, the fresh `home/`, the
  disk checks' `logs/df.log`, CI's summaries `ci-<run>.txt` and their logs
  `ci/`. Two things are kept outside it: the ledger, `$P/ledger-64.md`,
  and the env file, `$P/env64-exec.sh`. `$P/plan64/` holds the replay's
  own scripts and evidence, which this plan cites: nothing here writes
  into it.
- **The ledger:** `$P/ledger-64.md`. Every ruling made while executing
  goes there, with its cost if wrong; so do each task's figures, and each
  of the user's words in the step before Task 0, Task 9 and Task 10, in
  their words.
- **The env file:** `$P/env64-exec.sh`, sourced at the start of every tool
  call (`source "$P/env64-exec.sh"`): each tool call is a fresh shell. Its
  text, with `P` the scratch directory's path:

  ```sh
  # Phase 6.4 execution shell setup: the plan's Conventions (root, cgroup v1), with PLAN the committed plan.
  P=/path/to/the/scratch/directory; export P; cd /path/to/the/repository
  CG=/sys/fs/cgroup/pids/nova-limit; mkdir -p "$CG" && echo 600 > "$CG/pids.max" && echo $$ > "$CG/cgroup.procs"
  grep -q nova-limit /proc/self/cgroup || { echo "NOT IN nova-limit: stop"; return 1 2>/dev/null || exit 1; }
  mkdir -p "$P/exec64/logs" "$P/exec64/tmp" "$P/exec64/home"
  export CARGO_INCREMENTAL=0 NO_COLOR=1 RUST_BACKTRACE=0 NOVA_HOME="$P/exec64/home" CARGO_NET_OFFLINE=true
  export PYTHONUTF8=1 GIT_PAGER=cat TMPDIR="$P/exec64/tmp"
  unset NOVA_RUNTIME_LIB NOVA_REQUIRE_NODE NOVA_REQUIRE_CLANG NOVA_CLANG NOVA_EMBED_RUNTIME CARGO_PROFILE_DEV_OPT_LEVEL RUSTFLAGS
  unset CI TF_BUILD INSTA_UPDATE INSTA_FORCE_UPDATE INSTA_FORCE_UPDATE_SNAPSHOTS INSTA_FORCE_PASS INSTA_REQUIRE_FULL_MATCH INSTA_OUTPUT
  unset INSTA_WORKSPACE_ROOT INSTA_PENDING_DIR INSTA_GLOB_FAIL_FAST INSTA_GLOB_FILTER INSTA_TEST_RUNNER INSTA_TEST_RUNNER_FALLBACK
  unset INSTA_SNAPSHOT_REFERENCES_FILE INSTA_WARNINGS_FILE INSTA_DIFF_TOOL INSTA_CARGO_INSTA INSTA_YAML_BLOCK_STYLE
  export PLAN=docs/superpowers/plans/2026-12-05-phase-6-4-std-regex.md
  SH() { cargo test --locked --workspace --test selfhost -- "$@"; }
  S() { NOVA_REQUIRE_NODE=1 cargo test --locked --workspace --no-fail-fast "$@"; }
  PGW() { cargo build --locked -p nova-playground --profile playground --target wasm32-unknown-unknown "$@"; }
  cleantmp() { find "${TMPDIR:?}" -mindepth 1 -maxdepth 1 -exec rm -rf {} +; }
  dfchk() { { echo "$1"; df -m / | tail -1; } >> "$P/exec64/logs/df.log"; tail -n 1 "$P/exec64/logs/df.log"; }
  block() {
    awk -v name="$1" '
      $0 == "<!-- patch " name " -->" { grab = 1; next }
      grab && /^````diff$/ { inside = 1; next }
      inside && /^````$/ { exit }
      inside { print }
    ' "$PLAN" > "$P/exec64/$1.patch"
  }
  patch_block() {
    block "$1" && git apply --check "$P/exec64/$1.patch" && git apply "$P/exec64/$1.patch"
  }
  ```

  So `S` runs the whole suite without `selfhost.rs`, as the Test job runs
  it; `SH` runs `selfhost.rs`, as the Selfhost job does; `PGW` builds the
  playground for the browser as the Playground job does (`-p` for the
  wasm32 commands alone, this build and the job's clippy, Global
  Constraints); `cleantmp` removes the tests'
  fixed directories under `TMPDIR` (nothing else is kept there); `dfchk
  LABEL` is the disk check (below); and `patch_block NAME` writes a block
  of this plan to `$P/exec64/NAME.patch` and applies it with plain `git
  apply`. `TMPDIR` keeps every temporary file under `$P/exec64/`;
  `NOVA_HOME` keeps a run by hand off `~/.nova`; `CARGO_NET_OFFLINE`
  keeps cargo off the network; `PLAN` is exported, so a script started
  from the shell reads it. The `unset` lines name `CI`, `TF_BUILD`
  (insta's other sign of CI) and the seventeen `INSTA_` variables insta
  1.48.0 reads.
- **The process limit.** The env file joins the pids control group
  `nova-limit` (root, cgroup v1, as the replay ran) capped at 600 tasks,
  threads as well as processes, and stops if the shell is not in it. The
  5.6a plan's Conventions
  (`docs/superpowers/plans/2026-11-22-phase-5-6a-the-bootstrap-gate.md`)
  give the forms for cgroup v2 and for a user other than root. A
  container that restarts loses the group: the env file makes it again.
- **The disk check,** logged, one line, its label naming the task, the
  step and what comes next: `dfchk "Task 2 Step 4, before S's third
  run"`. It prints the line just logged; its fourth field is the MiB free.
  It runs before every build (each toolchain's: `cargo build`, `cargo
  test`, `cargo clippy`, `cargo check`, `PGW`, and the mutants' runs, which
  build and log their own) and before each of `S`'s three runs and `SH`,
  each after `cleantmp`; and again right after each of `S`'s runs and
  each `SH`. Each step that builds writes it as a command in the step's
  own block, just before the build, with the step's own label. Every
  reading must be at least 6,451 MiB: one under it, before or after
  anything, is a stop (`cleantmp`, the reading in the ledger, and the main
  session asks the user). Before `S`'s third run it must be at least
  8,950 MiB, and under 9,000 (a third run takes about 2,450 MiB, Global
  Constraints) `rm -rf "${P:?}/exec64/target-1100"` if it is there, then
  `python3 -I "$P/exec64/dedup.py"` (Task 0, Step 1), then the check
  again; still under 8,950, stop and ask the main session.
- **Commits.** Each task's message is written to
  `$P/exec64/msg-64-<task>.txt` by its here-document: the subject the task
  names (spec §7's), a blank line, and these two trailer lines, exactly:

  ```
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
  ```

  Then `git add -A`; `git status --short` lists only the task's files; and
  `git commit -F "$P/exec64/msg-64-<task>.txt"`. **A task with a tests
  patch and a code patch makes one commit, after both** (decision 22):
  the split's commits are one a patch so that each can be applied and
  checked; `main`'s history keeps one green commit a task. Every commit
  of this plan ends with those two lines: the plan's own, each task's and
  the review's fixes (Task 9, Step 8). The pull request's body ends as
  Task 9, Step 9 gives it. No model ID (a `claude-…` model name) goes in
  any artifact: no commit, file, pull request, comment or ledger line
  names one.
- **Timeouts, and nothing in the background.**
  - **A tool's timeout is in milliseconds:** at least the command's stated
    time plus half again, never under 120000 (120 s) and at most 600000
    (600 s). A command whose stated time, with half again, passes 600 s is
    split into runs that each fit.
  - Run every command in the foreground: never with `&`, `nohup` or a
    tool's background mode. A block of several commands runs one command
    at a time. Long runs write their output to a log under `$P/exec64/`,
    read after.
  - If a command is killed by its timeout, or the shell or the container
    restarts, restore what it left: after a killed mutant run, `git
    checkout --` of the mutant's files (`mutants64.py` names them); then
    `git status --short` must list only the task's applied patches' files
    before anything goes on, and the build runs again, so that no stale
    `nova` is left in `target/debug`.
  - **Nothing is left running.** No step starts a server or a browser
    but the playground's Chromium test (Task 9, Step 4), which starts both
    and ends them itself. After a killed command, `ps -eo stat=,args= |
    grep -v '^ *Z' | grep -c '[t]arget/debug/nova'` prints 0 (a zombie,
    state `Z`, is left out) before anything goes on, and after the
    Chromium test `ps -eo stat=,args= | grep -v '^ *Z' | grep -c
    '[c]hrome'` prints 0.
- **`S` in three runs,** everywhere, as the replay ran it, each run a tool
  call of its own, holding three lines of this block: `cleantmp` and the
  disk check before the run (at least 8,950 MiB before the third, and
  `dedup.py` first under 9,000), the run, and the check again right after
  it; each step's own label in place of `Task 2 Step 4`, and its own
  prefix in place of `s2`; then the count:

  ```sh
  cleantmp; dfchk "Task 2 Step 4, before S's first run"
  S --lib --bins > "$P/exec64/s2-a.txt" 2>&1                       # the libraries' and binaries' tests
  dfchk "Task 2 Step 4, right after S's first run"
  cleantmp; dfchk "Task 2 Step 4, before S's second run"
  S --doc > "$P/exec64/s2-b.txt" 2>&1                              # the doc tests
  dfchk "Task 2 Step 4, right after S's second run"
  cleantmp; dfchk "Task 2 Step 4, before S's third run"
  S --test '[!s]*' --test 's[!e]*' > "$P/exec64/s2-c.txt" 2>&1     # every integration test but selfhost.rs
  dfchk "Task 2 Step 4, right after S's third run"
  cat "$P/exec64/s2-a.txt" "$P/exec64/s2-b.txt" "$P/exec64/s2-c.txt" | grep '^test result' | awk '{p += $4; f += $6; i += $8; n += 1} END {print p, f, i, n}'
  grep -c 'Running tests/selfhost.rs' "$P/exec64/s2-c.txt"          # 0
  grep '^test .* FAILED$' "$P/exec64/s2-a.txt" "$P/exec64/s2-c.txt" | sed 's/^[^:]*://'
  ```

  The last line but two prints the passed, failed and ignored tests and
  the `test result:` lines; the last, the failures: on this machine
  `net::tests::an_ipv6_connect_parks_on_its_first_poll_and_then_establishes`
  alone (it has no IPv6). A difference from an Expected is recorded in
  the ledger; a test failing that passes when run again alone is recorded
  as such. The replay's times varied by tens of seconds from run to run
  on one machine (`SH` from 166 to 212 s on trees that differ by a few
  goldens): a time is a record, not a check.
- **The build.** Each "Run" step starts with the disk check, then `cargo
  build --locked --workspace`, which ends with `Finished`, then `cargo test
  --locked --workspace --no-run`, each a command of its own, so that no run
  holds a build. **`SH`** has a build of its own, `cargo test --locked
  --workspace --test selfhost --no-run`, and runs as the replay ran it,
  each line a command of its own, each step's own label and log in place
  of `Task 2 Step 4` and `sh-2.txt`:

  ```sh
  dfchk "Task 2 Step 4, before the selfhost build"
  cargo test --locked --workspace --test selfhost --no-run
  cleantmp; dfchk "Task 2 Step 4, before SH"
  SH > "$P/exec64/sh-2.txt" 2>&1
  dfchk "Task 2 Step 4, right after SH"
  grep '^test result' "$P/exec64/sh-2.txt"
  ```
- **The patches.** Each task's code is in patch blocks below, each marked
  `<!-- patch NAME -->` and fenced with four backticks. They are the split's
  commits, so apply them; do not retype them: `patch_block NAME`, which
  prints nothing. A blank line of a file's context is a line holding one
  space in a patch, as `git diff` writes it (7, 12, 6, 6, 10, 4, 7, 2, 2,
  0, 3, 0, 6 and 11 in the fourteen blocks, in order): expected, not
  trailing whitespace an added line holds. The non-ASCII characters the
  patches add are `§` (most blocks), `é`, `É`, `中`, `文`, `日`, `本` and
  an astral emoji (the goldens' and the oracle's texts, Tasks 1 to 4 and
  7), the oracle's other non-ASCII texts (Task 2: `ü`, a long `s`, an
  Arabic-Indic digit, the Kelvin sign, a no-break space and `U+10FFFF`),
  and in Task 8 `é` and `É` again (ADR 0066's examples of `(?i)`, `\w`
  and the oracle), `—` (its title) and the Thai of the user's decisions; the
  backslash-u escapes are in the Global Constraints. A block that does not
  apply means the tree differs from the plan's: stop, and record why in
  the ledger.
- **The scripts.** Every script, and every commit's message, is written by
  a here-document at column 0, each in its own fenced block, into
  `$P/exec64/`: copy each block out by script, its line range checked at
  both ends, or run it as it stands; never retype it.
- **Each task** is test first: Tasks 1 to 6 by their tests' patch, its run
  and the expected failure (where a test cannot fail before its code, it
  passes, as the step says and decision 25 explains, and the mutants show
  its red), then the code's patch, its run and the expected pass; Task 7
  by its check, failing before the patch and passing after, then the
  suite (its patch changes the module's documentation, which the doc
  tests run and both compilers check); Task 8 by its records' checks.
  Tasks 1 to 7 then run their checks, each a command of its own:
  - `cargo fmt --all -- --check`, which prints nothing;
  - `cargo clippy --locked --all-targets --all-features -- -D warnings`
    and `cargo clippy --locked --all-features --test selfhost -- -D
    warnings`, as CI runs them, each ending with `Finished` and no warning;
  - `./target/debug/nova fmt --check std examples selfhost`, as the
    Selfhost job's step does, which prints nothing and exits 0.

  The clippy commands on CI's stable, Rust 1.100, run once, at the last
  commit (Task 9, Step 3; decision 32). A difference from an `Expected:`
  is fixed in the smallest way and recorded in the ledger as a ruling,
  with its cost if wrong.
- **GitHub, as it is now** (the main session's steps, decision 37). The
  GitHub MCP tools are retired; every call is `gh api` REST, never
  GraphQL and never `gh pr` or `gh issue` (refused here). `gh api` fills
  `{owner}` and `{repo}` from this repository's `origin`, so the calls
  below are written with them.
  - **Waiting.** For the pull request, the main session subscribes to its
    activity (`subscribe_pr_activity`) once it is open, and CI's results
    wake the session. For `main`'s run after the merge, it arms one
    scheduled check-in in this session (`send_later`) for about the run's
    time (#157's run took about 13 min from start to end, `main`'s after
    it about 13), reads the run when it fires, and arms another if its
    `status` is not `completed`; or the user says when it is done. It
    never waits with a foreground `sleep`.
  - **Finding the runs and their jobs.** `gh api
    'repos/{owner}/{repo}/actions/workflows/ci.yml/runs?branch=claude/loving-archimedes-frtf5q-64&event=pull_request'`
    (for `main` after the merge, `branch=main&event=push`) lists CI's
    runs, and `.../workflows/release.yml/runs?branch=claude/loving-archimedes-frtf5q-64&event=pull_request`
    the Release workflow's; the one whose `head_sha` is the head's full 40
    hex digits (`git rev-parse HEAD`, or `main`'s merged head) is the
    head's, the newest if there are more. `gh api
    'repos/{owner}/{repo}/actions/runs/<run>/jobs?per_page=100'` gives a
    run's jobs, each with its id, name and conclusion (one page holds
    CI's 20); `gh api repos/{owner}/{repo}/actions/runs/<run>` its
    `status` and `conclusion`; `gh api
    'repos/{owner}/{repo}/commits/<sha>/check-runs?per_page=100'` the
    head's checks, CI's and the Release workflow's together; `gh api
    'repos/{owner}/{repo}/actions/runs?head_sha=<sha>'` every workflow's
    runs for the head: CI's and the Release workflow's (decision 35).
  - **Reading the logs.** The main session does not pull whole job logs
    into its own context. A read-only helper agent, given the run's id
    and its jobs' ids, fetches each job log a check needs with `gh api
    repos/{owner}/{repo}/actions/jobs/<job>/logs`, into
    `$P/exec64/ci/<job>.log` (whole: #157's longest came back whole this
    way), and writes a summary, `$P/exec64/ci-<run>.txt`: each log's
    length; each job's conclusion; the `test result:` counts summed for
    each Test job's main `cargo test` step and, apart, its advisory
    `--ignored` step's; the Selfhost job's passed counts and `finished in`
    lines; the bootstrap's lines; the Playground job's printed figures;
    the MSRV job's steps; the Release run's jobs and their conclusions;
    and the step lines Task 9, Step 10's Expected names. It writes nothing
    to GitHub. A check that reads a log is made against that summary.
  - **Writes.** The pull request is opened with `gh api -X POST
    repos/{owner}/{repo}/pulls` (`-f title=... -f head=... -f base=main -F
    body=@<file>`), its body re-sent with `gh api -X PATCH
    repos/{owner}/{repo}/pulls/<n> -F body=@<file>`; its review threads
    and draft state are under `repos/{owner}/{repo}/pulls/<n>/ccr/`
    (`review_threads`, `ready_for_review`, `convert_to_draft`); the merge
    is `gh api -X PUT repos/{owner}/{repo}/pulls/<n>/merge -f
    merge_method=rebase -f sha=<the head's 40 hex digits>` (Task 9, Step
    11). A write the proxy refuses (HTTP 403, "Write access to this GitHub
    API path is not permitted through this proxy") is a denial: the main
    session tells the user and does not retry it another way.

## Review Focus

The inputs most likely to bite, most likely first. Each has its check in
the task that owns it:

1. **The engine's answers against the crate's** (R2, spec §3.3, §3.6): the
   shapes, the normalisation and leftmost-first in Perl's order (P1). →
   the oracle on two fixed seeds, natively and under Node (Tasks 2 to 4),
   the generator's P1 rule and `regex_semantics`' three P1 lines (Tasks 2
   and 3); mutants S1 to S5, S8, S9, S21, S25; the review reads the
   compiler's shapes against the crate's (`x*` as `(x+)?`, `{n,m}` nested,
   an empty-only operand's counts cut) and the VM's priorities.
2. **The syntax's and the errors' edges** (R9, spec §3.2): every accepted
   form, every one of the 43 rows, `at` in characters. → `regex_syntax`,
   `regex_errors` (written by hand from the table before the module, in
   the prototype), the oracle's "both error" cases; mutants S11, S12,
   S13, S17.
3. **Linear time and memory** (R11, R12, P2): no backtracking, no
   allocation in the step loop, the limits checked before emitting. →
   `regex_linear` within its 60 s bound, the WASM memory test at
   `a{0,60}!` on 2,000,000 characters, `regex_limits`; mutants S14, S15,
   S16, S26.
4. **S0 and N drifting apart** (the plan's risk 6): the tables change in
   both; N checks the module with every program. → the differential's new
   cases (Tasks 1, 3 and 4), std's three HIR parts, P4's check, S1's
   build of the eight goldens and the bootstrap (Task 9, Step 4); mutants
   S23, S24, S28 and S29; the review reads N's four changed table entries
   (`STD_MODULES`, `WASM_STD_MODULES`, `IMPORTED_STD`,
   `RESERVED_MODULE_NAMES`; `STD_INTERNAL` unchanged) against S0's.
5. **The reserved name and the glob import** (R3, spec §3.1): E0093 for a
   module, the package refusals, E0002 beside a program's own `Match`. →
   Task 1's resolver unit test, `nova-pm`'s and `project.rs`'s refusals,
   `wasm_tests.rs`'s E0093 test, the resolution cases; mutant S24.
6. **Replacements** (R10, spec §3.5): `$1a`, `${+1}`, an unclosed `${`, a
   trailing `$`, an unknown group. → `regex_replace`, the oracle's two
   replacements a case; mutants S18, S19.
7. **What differs by system:** the module is Nova over existing MIR, so
   every backend runs it; the tests read no diagnostic without `NO_COLOR`
   (the E0093 test and the oracle set it on the command) and assume no LF
   line endings (no multi-line string in the module or the goldens, whose
   checkout is CRLF on Windows; every `.stdout` is compared with CR LF
   made LF; no test replaces text in std's source). → this pull request's
   CI, the first run of 6.4 on macOS and Windows (Task 9, Step 10); a
   failure there goes to the user.
8. **The records** (spec §8, rulings (a) to (d)): `main`'s commits only,
   citations that resolve at the last commit, each own date the commit's,
   ADR 0064's note, the plan's path, no CI run named. → Task 8's
   `cites66.py`, `recchk66.py` and `redate.sh --check records`; Task 7's
   `redate.sh --check stdlib` and `stab64.py`; the review.
9. **CI green with the Expected counts,** each system's own (decision 35),
   the Release workflow's run green but for `publish`, which it skips,
   Selfhost under its lines, which are this plan's budgets and not CI's
   (the job stays green past one): → Task 9, Step 10; a time over a line
   goes to the user with the figures and 6.2's choice offered first
   (decision 35), and nothing changes in CI without their word.
10. **The user's parts and the merge, each on the user's word:** how to
    execute, the push and the pull request, the merge. → the step before
    Task 0; Task 9, Steps 9 to 11; Task 10.

## Decisions

The user's first (1 to 15), quoted as given: each option's name in Thai
ends "(แนะนำ)", "recommended"; the text after it says what was chosen.
Then the main session's rulings on the prototype and the split (16 to
21), then the plan's (22 to 40), each departure from the spec marked
**(differs)**.

1. **R1** (2026-12-05, after "เริ่ม 6.4 ได้เลย", "start 6.4"),
   "เขียนด้วย Nova (แนะนำ)": the engine is a Pike VM in `std/regex/lib.nova`, on both
   targets and in the playground; no runtime function, builtin or crate
   (Tasks 1 to 5).
2. **R2,** "crate regex เป็น dev-dependency (แนะนำ)": the `regex` crate 1.13.1 as a dev-dependency of
   `nova-cli`, one `Cargo.toml` edit and one `Cargo.lock` line, no new
   package; a seeded ASCII corpus run natively and under Node (Task 2,
   decision 26).
3. **R3,** "import regex + โน้ตใน stability (แนะนำ)": `import regex`, reserving the name (E0093, the
   package-name refusal); `docs/stability.md` says a name added to an
   imported std module counts as an addition the CHANGELOG names (Tasks 1
   and 7).
4. **R4,** "ยอมรับและวัดใน prototype (แนะนำ)": no compiler change; the check cost every program
   pays measured (decision 38); a Selfhost line crossed goes to the user
   (decision 35).
5. **R5,** "ASCII ทั้ง class และ (?i) (แนะนำ)": `\d \w \s \b` ASCII; `(?i)` folds `A-Z` and
   `a-z` only; `\p{...}` a reserved error (Tasks 1 to 3; mutants S6, S7).
6. **R6,** "นับเป็นตัวอักษร (แนะนำ)": offsets are character indices; `Match` holds its
   text; byte offsets a later addition (Tasks 2 and 3; mutants S10, S11).
7. **R7,** "ชุดกะทัดรัด (แนะนำ)": `Regex::new -> Result<Regex, RegexError>`;
   `escape`, `as_str`, `is_match`, `find`, `find_all`, `captures`,
   `captures_all`, `replace`, `replace_all`, `split`; arrays; `Match` and
   `Captures` with private fields; `RegexError { message, at }` (Tasks 1
   to 4; the snapshot, 33 lines at the last commit).
8. **R8,** "doc example + golden + playground (แนะนำ)": the module's `//!` example, a doc test; the
   goldens; the playground's ninth example (Tasks 6 and 7).
9. **R9,** "subset แบบที่แนะนำ (แนะนำ)": the research's subset without `(?x)` and POSIX
   classes, each a reserved error, as are backreferences, look-around,
   atomic groups, possessive quantifiers and recursion; "PCRE-compatible"
   becomes a documented subset, a departure in ADR 0066 and a dated note
   (Tasks 1, 7 and 8).
10. **R10,** "แบบ Rust + เตือนใน docs (แนะนำ)": `$1 $name ${1} ${name} $$`; the docs steer
    `${...}` to raw strings (Task 4).
11. **R11,** "128 / 1,000 / ~10,000 ประกาศใน docs (แนะนำ)": nesting 128, counts 1,000, a program-size
    cap fixed at 10,000 in the prototype, all documented (Tasks 1, 2 and
    5).
12. **R12,** "บอกเป็นพฤติกรรมของ engine (แนะนำ)": the docs state that matching time is linear
    in the text times the pattern's size; no speed promised; a test shows
    `(a+)+$` on a hostile input finishing (Task 5).
13. **The spec,** "อนุมัติตามร่าง (แนะนำ)": approved as drafted (`f649ea52`), with
    its fourteen recommendations, the words of `docs/stability.md`'s
    amendment and the main session's one edit before approval (the
    records before the review in §7).
14. **P1** (2026-12-05, on the prototype's second part), "ตามลำดับ Perl/PCRE (แนะนำ)"
    ("in Perl's and PCRE's order", recommended): leftmost-first is the
    order an engine that backtracks tries the paths; the crate departs
    from it where it lifts a prefix common to an alternation's branches
    (`lift_common_prefix`); the oracle's generator never writes that class
    (Task 2) and `regex_semantics` states Nova's results there (Task 3);
    ADR 0066 records the difference (amendment item 3; mutant S25).
15. **P2,** "เดินทีละ byte (แนะนำ)" ("walk byte by byte", recommended): the text is
    walked by its UTF-8 bytes, allocating nothing that grows with it,
    about a fifth slower natively on multibyte text and as fast on WASM
    (Task 2's comment; amendment item 14; mutant S26).
16. **The main session's ruling (a), of 2026-12-05, ADR 0064's note:**
    `docs/stability.md`'s paragraph changes (R3), so ADR 0064, which wrote
    the page, gets a short dated note saying what changed and where (ADR
    0066, the spec's §3.7.4), as 6.3 added one there for its bullet; ADR
    0066 §6 says so (`c92b9475`). The records' commit carries it (Task 8);
    spec §8's list gains it in the amendment (item 25).
17. **Ruling (b), the records' own dates:** ADR 0066's Status and every
    dated note, in the records and in `20-STDLIB.md`, carry the day of the
    commit that writes them, set by `redate.sh` in that commit's task and
    checked against that day (`--check`): `stdlib` in Task 7, four places;
    `records` in Task 8, nine. The prototype's placeholder `2026-12-..`
    became 2026-12-05, the day of the commit that wrote them there
    (`3605f08a`), and ADR 0066 §11 says each note takes its commit's day.
    History stays as written, each date found by its words: the user's
    decisions, the spec's approval and P1 and P2 (2026-12-05), and the
    research's day. Shown on the split: `--check` on another day fails,
    on the right one passes (Tasks 7 and 8, decision 28).
18. **Ruling (c):** ADR 0066 names this plan's path, in its Status and its
    References (`7df253da`); the amendment's opening names it too.
19. **Ruling (d), no pending CI section,** as 6.3's ruling (a): ADR 0066
    keeps what this pull request's CI is the first run of (macOS and
    Windows; the Release workflow's run on a pull request that changes
    `crates/nova-cli/Cargo.toml` and `Cargo.lock`; the Selfhost job's
    lines with the module) and says its figures are the pull request's,
    not the record's (§13, as the prototype wrote it: no change).
    `recchk66.py` fails on "(pending)", "pending)", "filled at execution"
    or `<CI_RUN>` in a record (Task 8).
20. **Ruling (e), N's `.ll`:** spec §3.9 and §6 item 7 say N's `.ll` stays
    `594bed59`'s; it does not: N's own tables (`selfhost/src/builtins.nova`)
    gained the module's entries, 13,026,170 bytes against 13,023,224, the
    module itself adding nothing (the prototype's part 4 built N's two
    sources with the base's S0 and the tip's: each pair byte for byte the
    same). The amendment says so (item 2); ADR 0066 §9 already did; the
    plan's Expected is the replay's figure (Task 9, Step 4).
21. **Ruling (f), folding:** P1's generator rule and goldens (`1251ee21`)
    belong to the oracle's and the semantics' items: the rule and P2's
    comment to Task 2, where the generator and the VM are written, and the
    three golden lines to Task 3, where `regex_semantics` is completed
    (they call `captures`, Task 3's); part 4's two test fixes
    (`04788e68`) to the limits' item, the memory test at `a{0,60}!` (Task
    5), and to the replacements' item, `regex_api` escaping `#&-~` (Task
    4, where `regex_api` is born); each task's tests block holds its own
    `index_complete` counts (189 programs and 224 files after Task 1, 191
    and 226 after Task 2, 193 and 228 after Task 4, 195 and 230 after Task
    5, 196 and 231 after Task 6) and its own version of the snapshot. Where
    a test cannot fail before its code in a meaningful way, the task says
    so and the mutants show its red (decision 25).
22. **One task a cut item, one commit a task** (spec §7, items 3 to 10):
    Tasks 1 to 8, each test first, its tests block and its code block
    applied in turn and committed once, after both, with spec §7's
    subject; items 1 and 2 are the spec's commit and this plan's, item 11
    the review's fixes (Task 9, Step 8). The split's commits are one a
    patch so that each can be applied and checked alone; `main` keeps one
    green commit a task. No patch adds a CR, a NUL or trailing
    whitespace, and none ends a file with a blank line.
23. **The split** is of the fixed tip's tree (`0278666e`) against
    `f649ea52`, not a replay of the prototype's history: the task trees are
    the prototype's commits in the cut's order with the folding of
    decision 21 (P1's rule and comment after `45fa0821`, its golden lines
    after `de948149`, `regex_api`'s line after `38c16de5`, the memory test
    after `8b548e94`, the dated lines of `20-STDLIB.md` with `eb59e042`),
    each applied cleanly; each task's tests block is the test half of its
    tree against the last (whole test files under `crates/*/tests/` and
    `tests/runtime/`, Task 2's dev-dependency, and in a source file the
    hunks in a `#[cfg(test)]` module: `std/lib.rs`'s count, the resolver's
    and `dump.rs`'s tests, `nova-doc`'s list); its code block the rest.
24. **The fixes the replay and the fact-checks found, made in the
    prototype** (fixes, not departures): Task 8's `cites66.py` failed at
    the prototype's records, since ADR 0066 cited
    `docs/phase-6-plan.md:631-634` (6.6's fuzzing) and `:760-763` (§5's
    rule on dependencies) by the lines they have at `f649ea52`, and the
    plan's 6.4 note, 36 lines after `:596`, moves them to `:667-670` and
    `:796-799`: fixed forward (`f148c31f`); every other citation resolves
    at the last commit. The plan's fact-check found four more of ADR
    0066's facts short, fixed forward the same way (`43953bd0`): the
    stability snapshots, 22 of std's, one new, not 23 (`f649ea52` has 21
    `stability__std_*.snap`, the last commit 22); `selfhost.rs`'s part-1
    figure, 139.63 s in part 1's final run, 146.68 s its parser commit's,
    each labelled; N's four changed table entries, not five
    (`STD_INTERNAL` does not change); and `regex_errors`' 43rd row, the
    program size, which came with the compiler, matched at part 2's first
    run, not part 1's. Then its table of mutants with S28 and S29
    (decision 36), 30 and 28 caught, and §10's list of the spec's misses
    with the two the fact-check found (`eb8c0b10`); and the Phase 6
    plan's 6.4 note, which gave 28 mutants and 26 caught "as ADR 0066
    records", now 30 and 28, in its 36 lines still (`7d357ab7`). The
    plan's second fact-check found three more, fixed forward the same
    way: ADR 0066 said S28 and S29 were added "so that a mutant shows
    the differential's new cases failing", while their reports name two
    of the five native ones, and gave their discovery run's times as the
    plan's replay; it now says what each report names, that the other
    three differ when run alone (decision 25), and both times of each,
    labelled (`7a672df8`); and `selfhost.rs`'s times, which ADR 0066 and
    the Phase 6 plan's two notes gave as "one run each", 6.9% in one of
    them, while part 4 ran it twice at the tip: now the base's one run,
    the tip's two, and the replay's pair of one day, +2.65%, each note
    rewritten line for line (`0278666e`). Each time the split's last
    commit was made again from the fixed tip, Tasks 1 to 7 kept:
    `38a2ed70` differs from `1c0776f5` in ADR 0066 and the Phase 6
    plan's two notes alone.
25. **Test first, and where a test cannot fail first** **(differs: spec §5
    asks that each test be seen to fail before its code; ruling (f)):**
    each tests block is seen failing for the stated reason (Step 2 of
    Tasks 1 to 4 and 6), except where the test's subject is already there:
    the differential's new cases (Tasks 1, 3 and 4) pass at the tests
    commit, both compilers refusing alike before the module and accepting
    alike after, so their red is the mutants' on N's four tables: S23
    (`WASM_STD_MODULES`) fails the WASM cases' tests, S24
    (`RESERVED_MODULE_NAMES`) the E0093 case's, and S28 (`IMPORTED_STD`)
    and S29 (`STD_MODULES`), which the plan's fact-check added since no
    mutant of §5's touched those two, fail the tests that hold the native
    cases (the resolution, HIR and MIR differentials and their copies with
    Windows line endings, among 20 and 14 failing tests of `selfhost.rs`).
    A failing test's report names only the first file whose dumps
    differ: S23's name both WASM cases, S24's the E0093 case, S28's and
    S29's `check/regex_api.nova` (S28's MIR comparison names the golden
    `tests/runtime/regex_api.nova` first) and S29's
    `a_glob_import_of_regex_beside_a_programs_match_is_e0002.nova`; the
    three native case files no report names,
    `resolve/a_list_import_of_regex.nova`,
    `resolve/regex_is_seen_only_through_an_import.nova` and
    `mir/regex_find.nova`, were each run alone through S0 and through N
    built from a copy of `selfhost/` with S28's edit and with S29's,
    compared as their differential compares them: each differs under
    both, and N built from an unedited copy agrees (the second
    fact-check's fix pass, amendment item 35). So each of the nine new
    case files (the E0093 case's two together) is shown failing;
    P1's three lines (Task 3) hold at once, the module having kept Perl's
    order from Task 2 (red: S25); and Task 5's goldens and tests pass at
    its tests commit, since the limits are Task 1's parser's and Task 2's
    compiler's and the engine is linear from Task 2, its code block adding
    the module's words on linear time alone (red: S12 to S16 and S26).
    Each such step says so, with its run.
26. **The dependency, as a block:** `Cargo.lock`'s one line and
    `crates/nova-cli/Cargo.toml`'s dev-dependency come in Task 2's tests
    block, as the spec's §4 names them, applied by `patch_block`; nothing
    resolves them (the prototype's offline `cargo build` made the line;
    `cargo metadata --offline` wants every platform's packages). The
    lock's sha256 is checked before and after: `736f74884c882f15...` to
    `523a0c5bcb3c8043...`, the replay's (Task 2, Step 2).
27. **This plan's commit and its day:** the file
    `docs/superpowers/plans/2026-12-05-phase-6-4-std-regex.md`, named for
    the day it was written; the spec's amendment appended in the same
    commit, headed `## Amendment (DAY)`, DAY the commit's UTC day, set by
    `sed` at the commit and checked (the step before Task 0); its items
    hold no day that a later step would make false.
28. **The records' days** (ruling (b)): the split carries 2026-12-05 in
    every own date; `redate.sh` rewrites them at Task 7 (`stdlib`) and
    Task 8 (`records`) to that commit's day, whatever it is, and checks
    each by its words; the dates of history and of file names stay. A
    commit that falls on the next day runs `redate.sh` again and is
    amended before the next task.
29. **The rehearsal:** this plan's own text, applied in a detached tree on
    `f649ea52` (removed after) with every day set to 2026-12-05 and again
    to 2026-12-06, run again on 2026-12-06 after each fact-check's fixes:
    the plan's commit, every block by `patch_block`, the
    dates, Task 7's and Task 8's checks and each commit; every tree its
    split commit's but for `docs/superpowers` and, on the other day, the
    dated lines (`$P/plan64/logs/applycheck-fix2-2026-12-05.log` and
    `-2026-12-06.log`).
30. **Task 7 runs the suite** (as 6.3's Task 8 did not): its patch changes
    the module's documentation, which the doc tests run, `std_docs`
    reads and both compilers check with every program; so its Step 5 runs
    `S` and `SH` as a code commit's.
31. **Task 8 runs no suite:** no build or test reads the records; its
    checks are `cites66.py`, `recchk66.py`, `redate.sh --check`, the
    release notes and `stab64.py`. Task 9, Step 2's whole suite at the
    last commit holds them anyway.
32. **The toolchains:** both clippy commands on the local stable (1.97)
    at each code commit, and on CI's stable, 1.100, once at the last
    commit, its target directory removed after (35.47 and 1.34 s in the
    replay, 9,027 MiB free before); Rust 1.78's `cargo check --locked
    --workspace` under `-D warnings` once, at the last commit (31 s). The
    Playground job's wasm32 clippy, as `ci.yml:391` writes it, once at the
    last commit on the local stable, which has the wasm32 target (`PGW`
    uses it): clean, 15.64 s the first time, 2.18 s again at `139b1cbf`
    (Task 9, Step 3). The MSRV
    job's wasm32 check of the playground needs a wasm32 target the local
    1.78 lacks (no rustup change): CI runs it.
33. **The disk** **(differs from 6.3's rule):** at least 8,950 MiB before
    `S`'s third run, not 8,900, since its third run here takes up to 2,464
    MiB (8,900 would leave 6,436, under the 6,451 floor); under 9,000,
    `dedup.py` first, which in the replay always gave 9,147 or more.
34. **The new tests, counted:** 19 in the workspace (`S` 2,903 to 2,922
    passed, 116 to 117 result lines): the resolver's
    `regex_is_seen_only_through_an_import` (a library test); seven
    goldens' `golden_three_ways` tests and `regex_linear`'s timed test in
    `run_tests.rs`; eight gate entries and the WASM memory test in
    `wasm_tests.rs`; the oracle, `regex_oracle.rs`'s one test, its own
    result line. None has a `cfg` or an `ignore`; the WASM ones and the
    oracle's Node half need Node, which CI's Test job has
    (`NOVA_REQUIRE_NODE=1`). `selfhost.rs` gains no test (its cases are
    files). So each system's Test count grows by 19 and one result line.
35. **CI's Expected,** for this pull request (Task 9, Step 10) and `main`
    after it (Task 10, Step 1), from #157's run (20 jobs; Test
    `2904/0/9`, `2901/0/9` and `2878/0/9` with 116 result lines;
    Selfhost 73, 71 and 67 passed in 60.32, 79.38 and 77.38 s) and
    `main`'s after it (Selfhost 52.80, 87.10 and 65.26 s):
    - **CI, 20 jobs, all green.** Test `2923/0/9`, `2920/0/9` and
      `2897/0/9` on Linux, macOS and Windows, 117 result lines each
      (decision 34); the advisory `--ignored` step as before (9 on Linux
      and Windows; macOS's three GC tests may fail there, advisory).
      Selfhost 73, 71 and 67 passed, 3 ignored, `selfhost.rs`'s times
      scaled by the local ratio, under the lines of 80, 100 and 110 s:
      about 62 to 65, 81 to 85 and 79 to 83 s from #157's (the replay's
      base-to-tip ratio, 1.026, and the prototype's, 1.069), about 54 to
      56, 89 to 93 and 67 to 70 from `main`'s. The lines are this plan's
      budgets, which CI does not enforce (the job stays green past one):
      a time past its line goes to the user with the merge question, 6.2's
      choice offered first (accept it, record it in the ledger, and look
      again at `main`'s run), then the alternatives; nothing changes in
      CI without the user's word. The bootstrap: S1 == S2 == S3, its size
      recorded (9,563,840 bytes each on #157), N's `.ll` the same from
      each.
    - **Playground:** about 2,300,600 bytes raw, 2,106,000 optimised and
      708,800 gzipped (#157's 2,134,173, 1,953,525 and 667,783 scaled by
      the local `PGW` growth, 7.80% raw and 6.14% gzipped; the optimised
      size estimated, binaryen not being here), under ADR 0062's limit,
      5,000,000 bytes gzipped; Node's depth line as before; in Chromium,
      hello world's first compile under 2,000 ms, which the test checks,
      84 cases, no throw, and 102 Runs (the ninth example's Run adds one;
      #157 had 101).
    - **MSRV (1.78):** the workspace's check and `nova-playground`'s
      wasm32 check, each with no warning, no dev-dependency compiled; the
      `rust-cache` post step's known cargo 1.78 error (it reads a newer
      manifest's `edition2024`) recorded, not a failure, if it appears (it
      did on `main`'s run after #157).
    - **Release:** a run of `.github/workflows/release.yml` on this pull
      request, since it changes `crates/nova-cli/Cargo.toml` and
      `Cargo.lock` (`release.yml:15-26`): the four builds (Linux x86-64,
      macOS x86-64 and arm64, Windows), three with their smoke tests, the
      fourth, macOS x86-64, cross-built with `smoke: false`
      (`release.yml:50-52`), the `.vsix`,
      std's documentation site and `prepare`, all green; `publish`
      skipped, since it runs only on a tag's push (`release.yml:378`), so
      nothing is published. 6.3's pull request had no such run.
36. **The mutants** (`mutants64.py`, Task 9, Step 1): 30, spec §5's list as
    the prototype's part 4 revised it and two the plan's fact-check added,
    each a throwaway edit run at the
    last commit by `mutrun64.py`, rebuilt after applying and after
    restoring, the tree clean after each. Of §5's 24 to be caught, 23 run
    as §5 words them or as near as the code allows (the empty-match rule
    dropped literally loops forever, so S3 keeps the empty match and moves
    on one character; `(?i)` by `to_lower` alone folds nothing, so S6 uses
    `to_upper` and `to_lower`; an unclosed `${` made an error is a panic
    in S19, `replace` having no error to return; S15, the size computed
    after emitting, runs natively under a 4 GiB address-space limit), and
    one, S22, "the second capture run not anchored at the match's start",
    is equivalent (the match found first starts there, and every thread
    from a later start has a lower priority), S22b, anchored at the text's
    start, in its place; S25 is P1's, the crate's lift emulated; S26 is
    §5's "must pass", the other text walk, which the WASM memory test
    catches; S27 may pass (`{n,m}` chained flat); S28 and S29, N's
    `IMPORTED_STD` without `regex` and `STD_MODULES` without the module,
    added by the plan's fact-check for the red of the differential's
    native new cases (decision 25: their reports name two of the five,
    and the other three, each run alone, differ under both edits), each
    expected set the one a first run found (`selfhost.rs`'s 20 and 14
    tests). S1 to S27 at
    `1c0776f5`, S28 and S29 at `139b1cbf`, whose code is the same: 28
    caught, each by exactly its expected tests, S22 passing as equivalent,
    S27 passing (it may), in 74 to 229 s each. The nine groups of Task 9,
    Step 5 sum each group's replay times to at most 359 s, so with half
    again each fits its `timeout 590` (6.3's fact-check 2, G7).
37. **GitHub, as it is now:** the main session does every push and GitHub
    action, `gh api` REST only (GraphQL and the porcelain refused): review
    threads and draft state under `repos/{owner}/{repo}/pulls/{n}/ccr/`;
    CI by `commits/{sha}/check-runs` and the actions runs and jobs; a
    job's log by a read-only helper into `$P/exec64/ci/`; the merge by `gh
    api -X PUT .../pulls/<n>/merge` with `merge_method=rebase` and the full
    head, after checking `main` has not moved; `subscribe_pr_activity` and
    `send_later` for waiting; a proxy 403 on a write a denial, told to the
    user, never worked around. The server rewrote the pull request body's
    last lines on #157: the body is sent once as Task 9, Step 9 gives it,
    re-sent once, read back, and the user told what it ends with; no loop.
38. **The check cost and the playground's tests** (R4, R8): Task 9, Step 4
    measures S0's and N's check of hello world and the playground's
    compile of it beside the base's own binaries, as the prototype's part
    4 did, and runs the playground's Node and Chromium tests on the page
    `build.mjs` makes without `wasm-opt`. The figures go to the ledger;
    ADR 0066 keeps the prototype's, each labelled with its part.
39. **What no test holds, and what is left to CI:** the optimised
    playground's size (binaryen is not here); the package gate (its
    script fetches); the oracle's Rust on 1.78 (cargo 1.78 cannot read
    this lock's newest manifests offline; the MSRV job compiles no
    dev-dependency); the MSRV job's wasm32 check (decision 32); macOS and
    Windows (Review Focus 7); and the speed of a long search, which no
    test bounds but `regex_linear`'s 60 s (R12 promises none). The
    playground's Chromium test needs the installed browser: if Task 0
    finds none, the Playground job's Chromium step alone runs it, and the
    pull request's body says so.
40. **The review and its fixes:** the records come before the review
    (spec §7 as approved), so a fix that changes what a record says, or
    moves a line ADR 0066 cites, brings the record and `cites66.py`'s
    rows up to date in the same commit, `6.4: the review's fixes`, each
    record keeping the day Task 8 gave it (Task 9, Step 8).

### Before Task 0: the plan's commit and the user's answer (the main session's step)

The main session does this itself, before any task runs; it is no
subagent's step.

- [ ] **Step 1: This plan's commit** (decision 27), on
  `claude/loving-archimedes-frtf5q-64` at `f649ea52`, `git status --short`
  empty: the plan at the path `PLAN` names (the env file's, Conventions);
  the amendment appended to the spec, a blank line before it, its heading
  dated with the commit's UTC day; then the check that the heading
  carries that day, and the commit with its two trailer lines, its
  subject §7's item 2. The env file comes in Task 0, so every tool call
  of this step starts with `P=<the scratch directory>; export P; cd <the
  repository>`, the two paths the main session's own. First the branch,
  each a command of its own:

  ```sh
  git status --short
  git checkout claude/loving-archimedes-frtf5q-64
  git rev-parse --short=8 HEAD; git log --oneline -1
  ```

  Expected: nothing; the checkout; `f649ea52` and `f649ea52 docs: the
  Phase 6.4 spec is approved`. Another head, or a tree that is not
  clean: stop, and nothing is committed. Then the message:

```sh
mkdir -p "$P/exec64"
cat > "$P/exec64/msg-64-plan.txt" <<'EOF'
Plan Phase 6.4: std/regex, and the spec's dated amendment

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  Then, each a command of its own (the plan's and the amendment's drafts
  are the main session's, in `$P/plan64/`; `cp` copies the plan byte for
  byte, its backslash-u escapes with it, Global Constraints):

  ```sh
  mkdir -p docs/superpowers/plans; cp "$P/plan64/plan-draft.md" docs/superpowers/plans/2026-12-05-phase-6-4-std-regex.md
  sed -n '1p' "$P/plan64/spec-amendment.md"
  { printf '\n'; sed "1s/^## Amendment ([0-9-]*)$/## Amendment ($(date -u +%F))/" "$P/plan64/spec-amendment.md"; } >> docs/superpowers/specs/2026-12-05-phase-6-4-std-regex-design.md
  grep -c "^## Amendment ($(date -u +%F))$" docs/superpowers/specs/2026-12-05-phase-6-4-std-regex-design.md
  git add docs/superpowers; git status --short
  git commit -F "$P/exec64/msg-64-plan.txt"
  TZ=UTC git log -1 --date=format-local:%Y-%m-%d --format=%ad; sed -n 's/^## Amendment (\([0-9-]*\))$/\1/p' docs/superpowers/specs/2026-12-05-phase-6-4-std-regex-design.md
  ```

  Expected: the draft's heading, `## Amendment (` and a day `)`; then `1`;
  `A` the plan and `M` the spec, alone; the commit; then the same day
  twice (the commit's and the heading's). If the day turned between the
  heading and the commit, the heading is set again to the commit's day
  and the commit amended, before Task 0.
- [ ] **Step 2: One question.** The main session asks the user how to
  execute this plan: subagent-driven, which its header recommends, or
  inline. Nothing starts until the user has answered. The answer goes in
  the ledger (Task 0, Step 5).

### Task 0: The baseline

**Files:** none in the repository. `$P/env64-exec.sh`, `$P/exec64/`,
`$P/ledger-64.md`.

- [ ] **Step 1: The env file, and the disk's script.** Write
  `$P/env64-exec.sh` with the Conventions' text, `P` and the repository's
  path filled in; `bash -n` it; then, in every tool call from here on,
  `source "$P/env64-exec.sh"` first. It prints nothing; `grep nova-limit
  /proc/self/cgroup` prints `N:pids:/nova-limit`. Then `dedup.py`, which
  the disk check calls for when `S`'s third run would start under 9,000
  MiB; still under 8,950 after it, the run does not start: stop and ask
  the main session (Global Constraints):

```sh
cat > "$P/exec64/dedup.py" <<'NOVA_64_EOF'
#!/usr/bin/env python3
"""dedup.py [--dry-run]: the disk's script (Global Constraints), 6.3's,
run from the repository's root after the build (Conventions), between
commands, never while one runs. It asks
cargo which executables this plan's commands use, by running each again
with `--no-run` (for a test) and `--message-format=json`: the build's
three, `cargo test --locked --workspace --no-run`, the same with `--test
selfhost` and `cargo build --locked --workspace` (run last, so that
target/debug's binaries are its own after, as after the build); and the
plan's one narrower selection, `--lib` (the tests steps, the mutants),
whose features may differ, so its executables' hashes may. Each names every
executable it would run: a test's in target/debug/deps, a binary's as its
copy in target/debug, a hard link to its file in target/debug/deps. Then,
in target/debug/deps, it removes each executable named NAME-<16 hex
digits> that no command named, by its literal path: an older build's,
left beside the one cargo now builds under another hash by a checkout.
Every executable a command names stays, so a NAME several share stays
each time (`index`, `packages`, `registry` and `tuples`, each a test of
two crates; `nova` and `nova_bench_http`, a binary and its test harness).
Nothing else is touched: no other file and no directory. Cargo relinks a
removed executable if a command needs it again. The list is appended to
$EXEC/logs/dedup.log ($EXEC is $P/exec64 unless set); it prints how many
went and the MiB free before and after. With --dry-run it removes nothing
and lists what it would remove, and each NAME it keeps more than once."""
import glob
import json
import os
import subprocess
import sys

P = os.environ["P"]
T = ["cargo", "test", "--locked", "--workspace"]
COMMANDS = [
    T + ["--no-run"],
    T + ["--test", "selfhost", "--no-run"],
    T + ["--lib", "--no-run"],
    ["cargo", "build", "--locked", "--workspace"],
]
EXEC = os.environ.get("EXEC", f"{P}/exec64")
DEPS = os.path.realpath("target/debug/deps")


def free():
    out = subprocess.run(["df", "-m", "/"], capture_output=True, text=True).stdout
    return int(out.split("\n")[1].split()[3])


def executables():
    """target/debug/deps's executables named NAME-<16 hex digits>, by NAME."""
    out = {}
    for path in glob.glob(f"{DEPS}/*"):
        name, _, tail = os.path.basename(path).rpartition("-")
        if name and len(tail) == 16 and all(c in "0123456789abcdef" for c in tail) \
                and os.path.isfile(path) and os.access(path, os.X_OK):
            out.setdefault(name, []).append(path)
    return out


def in_deps(path):
    """The file in target/debug/deps that `path` is: itself, or for a
    binary's copy in target/debug the file it is a hard link to, read now."""
    path = os.path.realpath(path)
    if os.path.dirname(path) == DEPS:
        return {path}
    st = os.stat(path)
    return {p for ps in executables().values() for p in ps
            if (os.stat(p).st_dev, os.stat(p).st_ino) == (st.st_dev, st.st_ino)}


if sys.argv[1:] not in ([], ["--dry-run"]):
    sys.exit("usage: dedup.py [--dry-run]")
dry = sys.argv[1:] == ["--dry-run"]
if not os.path.isdir(DEPS) or not os.path.isfile("Cargo.toml"):
    sys.exit("dedup: run from the repository's root, after the build")
meta = json.loads(subprocess.run(["cargo", "metadata", "--locked", "--no-deps", "--format-version", "1"],
                                 capture_output=True, text=True, check=True).stdout)
tests = {t["name"] for p in meta["packages"] for t in p["targets"] if "test" in t["kind"]}
named, built, asked = set(), 0, 0
for cmd in COMMANDS:
    if any(cmd[i + 1] not in tests for i, a in enumerate(cmd) if a == "--test"):
        continue
    asked += 1
    r = subprocess.run(cmd + ["--message-format=json"], capture_output=True, text=True)
    if r.returncode != 0:
        sys.exit(f"dedup: `{' '.join(cmd)}` failed, nothing removed:\n{r.stderr[-2000:]}")
    for line in r.stdout.splitlines():
        if not line.startswith("{"):
            continue
        msg = json.loads(line)
        if msg.get("reason") == "compiler-artifact":
            built += not msg.get("fresh", True)
            if msg.get("executable"):
                named |= in_deps(msg["executable"])
groups = executables()
older, twice = [], []
for name, paths in sorted(groups.items()):
    kept = sorted(p for p in paths if p in named)
    older += sorted(p for p in paths if p not in named)
    if len(kept) > 1:
        twice.append(f"{name}: {', '.join(os.path.basename(p) for p in kept)}")
print(f"dedup: {asked} commands asked, {built} units built on the way; they name {len(named)} executables, "
      f"of {sum(map(len, groups.values()))} in target/debug/deps")
before = free()
if dry:
    for path in older:
        print(f"dedup: would remove {os.path.relpath(path)}")
    for line in twice:
        print(f"dedup: keeps {line}")
    print(f"dedup: dry run, {len(older)} would go; {before} MiB free")
    sys.exit(0)
os.makedirs(f"{EXEC}/logs", exist_ok=True)
with open(f"{EXEC}/logs/dedup.log", "a") as log:
    for path in older:
        log.write(os.path.relpath(path) + "\n")
        os.remove(path)
print(f"dedup: {len(older)} older executables removed; {before} -> {free()} MiB free")
NOVA_64_EOF
```

- [ ] **Step 2: The branch and the disk.** `git log --oneline -2` shows this
  plan's commit on `f649ea52`; `git status --short` prints nothing; `rustup
  toolchain list` lists `1.78.0` and `1.100.0`; `node -v` is v22 (the
  replay's v22.23.4); `clang-18 --version` is 18 (the replay's 18.1.3);
  `ls -d /opt/node-tools/node_modules/playwright` prints it (for Task 9,
  Step 4's Chromium test); `echo
  "PLAYWRIGHT_BROWSERS_PATH=${PLAYWRIGHT_BROWSERS_PATH:-unset}"; ls -d
  "${PLAYWRIGHT_BROWSERS_PATH:-/opt/pw-browsers}"/chromium*-[0-9]*`
  prints where Playwright's browsers are and its Chromium there (the
  replay's: inherited from the session as `/opt/pw-browsers`, with
  `chromium-1243` and `chromium_headless_shell-1243`), each recorded in
  the ledger (Step 5); with none there, Task 9, Step 4's Chromium test
  does not run here and CI alone runs it; `sha256sum Cargo.lock` prints
  `736f74884c882f155d1c2d87e655886e2cd46e8b4139b5337371dbffd73b46e8`. The
  disk check, the log's first line: `dfchk "Task 0 Step 2, the start"`.
  Expected: at least 6,451 MiB (the replay began with 9,154).
- [ ] **Step 3: The build.** Each a command of its own:

  ```sh
  dfchk "Task 0 Step 3, before the baseline's build"
  cargo build --locked --workspace
  cargo test --locked --workspace --no-run
  dfchk "Task 0 Step 3, after the build"
  ```

  Expected: each build `Finished`; each reading at least 6,451 MiB.
- [ ] **Step 4: The suite at the base.** `S` in three runs (prefix `s0`),
  then `SH > "$P/exec64/sh-0.txt" 2>&1` with its build, each as the
  Conventions' block writes it, with this step's labels. Expected, as the
  replay ran it: `1329 1 8` (111 s), `2 0 0` (1 s) and `1572 0 1` (175
  s): `2903 1 9 116`, the IPv6 test the one failure; `SH`: `73 passed; 0
  failed; 3 ignored`, `finished in` about 199 s (198.91 s; the
  prototype's run at the same tree, 154.97 s, on a quieter machine); the
  replay's lowest reading 6,815 MiB, right after the third run, which
  began at 9,250 after `dedup.py` (the base's test executables, built
  without the dev-dependency, take other names than the last commit's).
  Then `cleantmp`.
- [ ] **Step 5: The ledger.** Start `$P/ledger-64.md` with the date, the
  branch's head, the toolchains (`rustc -V` of stable, 1.100.0 and
  1.78.0), `node -v`, `clang-18 --version`'s first line, Playwright's
  browsers' directory and its Chromium (Step 2), the lock's sha256, the
  CPUs (`nproc`; the replay's 4), the disk, Steps 3 and 4's figures, and
  the execution style the user chose.

### Task 1: The module, imported as regex, in S0's and N's tables

**Files:** create `std/regex/lib.nova` (the parser, every error of §3.2,
`Regex::new`, `as_str`, `escape`, `RegexError`),
`tests/runtime/regex_errors.nova` and `.stdout`, the snapshot
`crates/nova-cli/tests/snapshots/stability__std_regex.snap`, the
differential's `cases/resolve/regex_is_seen_only_through_an_import.nova`,
`a_list_import_of_regex.nova` and `a_sibling_named_regex_is_e0093/`
(`main.nova`, `regex.nova`) and `cases/resolve-wasm/regex_is_imported_on_wasm.nova`;
modify `std/lib.rs`, `crates/nova-resolver/src/lib.rs` (the four tables,
their docs, two unit tests), `selfhost/src/builtins.nova` (N's tables),
`crates/nova-pm/src/name.rs` and `tests/manifest.rs`,
`crates/nova-resolver/src/dump.rs`'s and `crates/nova-doc/src/model.rs`'s
tests, and `crates/nova-cli/tests/doc_test.rs`, `project.rs`,
`run_tests.rs`, `selfhost.rs`, `wasm_tests.rs` and
`crates/nova-driver/tests/index_complete.rs` (spec §3.1's lists and the
counts it misses, amendment item 6).

- [ ] **Step 1: The message.**

```sh
cat > "$P/exec64/msg-64-t1.txt" <<'EOF'
std/regex: the module, imported as regex, in S0's and N's tables

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

- [ ] **Step 2: The tests, and their failure.** `patch_block t1-tests`
  (the block below), then, each a command of its own:

  ```sh
  dfchk "Task 1 Step 2, before the build"
  cargo build --locked --workspace
  cargo test --locked --workspace --no-run > "$P/exec64/t1-fail.txt" 2>&1; echo "exit $?"
  cleantmp; dfchk "Task 1 Step 2, before the library tests"
  S --lib > "$P/exec64/t1-lib.txt" 2>&1; echo "exit $?"
  grep '^test result' "$P/exec64/t1-lib.txt" | awk '{p += $4; f += $6; i += $8; n += 1} END {print p, f, i, n}'; grep '^test .* FAILED$' "$P/exec64/t1-lib.txt"
  cleantmp; dfchk "Task 1 Step 2, before the integration tests"
  S --test run_tests --test wasm_tests -- regex a_module_under_a_std_name_is_e0093 > "$P/exec64/t1-int.txt" 2>&1; echo "exit $?"
  grep '^test result' "$P/exec64/t1-int.txt" | awk '{p += $4; f += $6; i += $8; n += 1} END {print p, f, i, n}'; grep '^test .* FAILED$' "$P/exec64/t1-int.txt"
  CI=1 S --test doc_test --test project --test manifest --test stability --test index_complete --test std_docs --test gate > "$P/exec64/t1-int2.txt" 2>&1; echo "exit $?"
  grep '^test result' "$P/exec64/t1-int2.txt" | awk '{p += $4; f += $6; i += $8; n += 1} END {print p, f, i, n}'; grep '^test .* FAILED$' "$P/exec64/t1-int2.txt"
  git status --short | grep -c 'snap.new'
  ```

  then `SH`'s build and `SH the_resolution_dump > "$P/exec64/sh-1t.txt"
  2>&1` with the Conventions' block's disk checks, and `grep '^test '
  "$P/exec64/sh-1t.txt"`. Expected: the build `Finished` (the tests'
  module is not there yet; std and the tables are `f649ea52`'s); `exit 0`;
  then `exit 101`, `1264 7 8 22` and these seven FAILED: the IPv6 test,
  `tests::every_std_module_is_embedded` (`std/lib.rs`: 26 files asked, 25
  on disk), `tests::a_wasm_build_compiles_wasms_std_modules` and
  `tests::regex_is_seen_only_through_an_import` (the resolver: no
  `$std.regex`), `dump::tests::std_part_is_the_same_in_every_program` and
  `dump::tests::std_part_is_the_same_in_every_test_mode_program` (the
  heads ask 22 and 23 modules) and
  `model::tests::std_is_one_package_of_modules_primitives_and_builtins`
  (`nova-doc`: no `regex` page); then `exit 101`, `0 3 0 2`:
  `regex_errors_runs` and `gate::regex_errors` (E0001, "cannot find
  module `regex`") and `a_module_under_a_std_name_is_e0093` (no E0093 for
  `regex.nova`); then `exit 101`, `174 5 0 8`:
  `doc_std_runs_stds_doc_tests_inside_a_project_or_not` ("no example of
  std::regex ran"), `new_refuses_a_non_empty_directory_and_bad_names`
  (`nova new regex` succeeds), `std_public_signatures_match_their_snapshots`
  ("these snapshot files belong to no page":
  `stability__std_regex.snap`), `every_name_in_the_corpora_is_indexed`
  (`regex_errors` does not check cleanly: E0001) and
  `each_broken_rule_is_m0003` (a manifest named `regex` accepted); `0`
  (no `.snap.new`); and `SH`'s `3 passed; 2 failed`:
  `the_resolution_dump_has_a_header_per_root_and_std_its_own_part` and
  `the_resolution_dumps_agree_on_std_the_corpus_and_the_cases` FAILED
  (std's heads ask 22, 17 and 23 modules), the two flag tests and
  `the_resolution_dumps_agree_on_the_cases_with_windows_line_endings`
  `ok`: the new resolution cases pass on both sides alike before the
  tables change, both refusing `import regex` (decision 25; their red is
  mutants S23, S24, S28 and S29's, Task 9, Step 5: S23's reports name
  the WASM case, S24's the E0093 case; the two native cases,
  `a_list_import_of_regex.nova` and
  `regex_is_seen_only_through_an_import.nova`, which no report names,
  each differ under S28's edit and under S29's when run alone).

<!-- patch t1-tests -->
````diff
diff --git a/crates/nova-cli/tests/doc_test.rs b/crates/nova-cli/tests/doc_test.rs
index 8af44e12..b7223827 100644
--- a/crates/nova-cli/tests/doc_test.rs
+++ b/crates/nova-cli/tests/doc_test.rs
@@ -368,7 +368,7 @@ fn a_warning_is_shown_once() {
 fn doc_std_runs_stds_doc_tests_inside_a_project_or_not() {
     // Spec §6.1, §9.2, §13: std's examples run, at least one per module,
     // inside a project or not, and every one passes.
-    const MODULES: [&str; 18] = [
+    const MODULES: [&str; 19] = [
         "bytes",
         "collections",
         "core",
@@ -381,6 +381,7 @@ fn doc_std_runs_stds_doc_tests_inside_a_project_or_not() {
         "log",
         "net",
         "process",
+        "regex",
         "strings",
         "sync",
         "task",
diff --git a/crates/nova-cli/tests/project.rs b/crates/nova-cli/tests/project.rs
index b758d908..a518e0ab 100644
--- a/crates/nova-cli/tests/project.rs
+++ b/crates/nova-cli/tests/project.rs
@@ -421,7 +421,15 @@ fn new_refuses_a_non_empty_directory_and_bad_names() {
 
     // Review Focus 5: a bad name is refused before anything touches the
     // disk, names that look like paths included.
-    for bad in ["1abc", "a b", "con", "../nova-escape-test", "a/b", "ui"] {
+    for bad in [
+        "1abc",
+        "a b",
+        "con",
+        "../nova-escape-test",
+        "a/b",
+        "ui",
+        "regex",
+    ] {
         let out = nova()
             .current_dir(&dir)
             .args(["new", bad])
diff --git a/crates/nova-cli/tests/run_tests.rs b/crates/nova-cli/tests/run_tests.rs
index 37c06611..525e3dc5 100644
--- a/crates/nova-cli/tests/run_tests.rs
+++ b/crates/nova-cli/tests/run_tests.rs
@@ -13039,6 +13039,17 @@ fn std_bodies_keep_their_impls_runs() {
     golden_three_ways("std_bodies_keep_their_impls", false);
 }
 
+/// `std/regex`'s errors (6.4, spec
+/// `docs/superpowers/specs/2026-12-05-phase-6-4-std-regex-design.md` §3.2):
+/// each pattern of the table's rows with `Regex::new`'s `message` and `at`,
+/// three after a non-ASCII prefix, and forms the grammar accepts, under
+/// `nova run` and `nova build`; `release_golden_suite` builds it with
+/// `--release`, and the WASM gate runs it under Node.
+#[test]
+fn regex_errors_runs() {
+    golden_three_ways("regex_errors", false);
+}
+
 /// `iter` and `slice` on arrays, and `Vec`'s `to_array`, `from_array`, `at`
 /// and `last` (5.0 spec §5.5), also under GC stress.
 #[test]
diff --git a/crates/nova-cli/tests/selfhost.rs b/crates/nova-cli/tests/selfhost.rs
index a5442615..a7811c92 100644
--- a/crates/nova-cli/tests/selfhost.rs
+++ b/crates/nova-cli/tests/selfhost.rs
@@ -2605,11 +2605,11 @@ fn mode_cases_name(mode: Mode) -> &'static str {
 ///   root, a module of that package (`packages`);
 /// - any other directory is a loose program whose root is its `main.nova`,
 ///   but one holding a module named for a std module (`dom.nova`,
-///   `ui.nova`, `RESERVED_MODULE_NAMES`) runs from inside it, its root
-///   named `main.nova` (`apart`): E0093 names that module by its path, the
-///   root's directory joined with its file name, which S0 writes with `\`
-///   on Windows and N with `/`, so the path must have no directory part
-///   (ADR 0053 §5).
+///   `ui.nova`, `regex.nova`, `RESERVED_MODULE_NAMES`) runs from inside
+///   it, its root named `main.nova` (`apart`): E0093 names that module by
+///   its path, the root's directory joined with its file name, which S0
+///   writes with `\` on Windows and N with `/`, so the path must have no
+///   directory part (ADR 0053 §5).
 struct CaseRoots {
     loose: Vec<String>,
     apart: Vec<PathBuf>,
@@ -2657,7 +2657,7 @@ fn case_roots(cases: &Path) -> CaseRoots {
                 "{} has no main.nova",
                 path.display()
             );
-            if ["dom", "ui"]
+            if ["dom", "ui", "regex"]
                 .iter()
                 .any(|std| path.join(format!("{std}.nova")).is_file())
             {
@@ -3147,10 +3147,10 @@ fn the_resolution_dump_has_a_header_per_root_and_std_its_own_part() {
     for (args, head) in [
         (
             &["--target", "native"][..],
-            "(Std target=native modules=21 ",
+            "(Std target=native modules=22 ",
         ),
-        (&["--target", "wasm"], "(Std target=wasm modules=16 "),
-        (&["--test"], "(Std target=native mode=test modules=22 "),
+        (&["--target", "wasm"], "(Std target=wasm modules=17 "),
+        (&["--test"], "(Std target=native mode=test modules=23 "),
     ] {
         let target = args.join(" ");
         let out = Command::new(nova())
@@ -3202,9 +3202,9 @@ fn the_resolution_dumps_agree_on_std_the_corpus_and_the_cases() {
         assert!(part.ends_with("))\n(Diagnostics)\n"), "{mode:?}");
     }
     for (part, head) in std_parts.iter().zip([
-        "(Std target=native modules=21 ",
-        "(Std target=wasm modules=16 ",
-        "(Std target=native mode=test modules=22 ",
+        "(Std target=native modules=22 ",
+        "(Std target=wasm modules=17 ",
+        "(Std target=native mode=test modules=23 ",
     ]) {
         assert!(part.starts_with(head), "{}", &part[..80]);
     }
diff --git a/crates/nova-cli/tests/selfhost/cases/resolve-wasm/regex_is_imported_on_wasm.nova b/crates/nova-cli/tests/selfhost/cases/resolve-wasm/regex_is_imported_on_wasm.nova
new file mode 100644
index 00000000..7dc25d18
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/resolve-wasm/regex_is_imported_on_wasm.nova
@@ -0,0 +1,6 @@
+// `std/regex` on WASM, through an import, as natively (6.4 §3.1).
+import regex::{Regex, RegexError}
+
+fn compile(p: String) -> Result<Regex, RegexError> { Regex::new(p) }
+
+fn main() {}
diff --git a/crates/nova-cli/tests/selfhost/cases/resolve/a_list_import_of_regex.nova b/crates/nova-cli/tests/selfhost/cases/resolve/a_list_import_of_regex.nova
new file mode 100644
index 00000000..ad34fdd1
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/resolve/a_list_import_of_regex.nova
@@ -0,0 +1,9 @@
+// `import regex::{Regex}` binds `Regex` alone: `RegexError` is unseen
+// (6.4 §3.1).
+import regex::{Regex}
+
+fn compiled(r: Regex) -> String { r.as_str() }
+
+fn refused(e: RegexError) -> Int { e.at }
+
+fn main() {}
diff --git a/crates/nova-cli/tests/selfhost/cases/resolve/a_sibling_named_regex_is_e0093/main.nova b/crates/nova-cli/tests/selfhost/cases/resolve/a_sibling_named_regex_is_e0093/main.nova
new file mode 100644
index 00000000..659e459f
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/resolve/a_sibling_named_regex_is_e0093/main.nova
@@ -0,0 +1,3 @@
+import regex
+
+fn main() {}
diff --git a/crates/nova-cli/tests/selfhost/cases/resolve/a_sibling_named_regex_is_e0093/regex.nova b/crates/nova-cli/tests/selfhost/cases/resolve/a_sibling_named_regex_is_e0093/regex.nova
new file mode 100644
index 00000000..cdc6c27d
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/resolve/a_sibling_named_regex_is_e0093/regex.nova
@@ -0,0 +1 @@
+pub fn f() {}
diff --git a/crates/nova-cli/tests/selfhost/cases/resolve/regex_is_seen_only_through_an_import.nova b/crates/nova-cli/tests/selfhost/cases/resolve/regex_is_seen_only_through_an_import.nova
new file mode 100644
index 00000000..ad953500
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/resolve/regex_is_seen_only_through_an_import.nova
@@ -0,0 +1,7 @@
+// `std/regex`'s names, which a module sees through `import regex` alone
+// (6.4 §3.1): every public name.
+import regex
+
+fn compile(p: String) -> Result<Regex, RegexError> { Regex::new(p) }
+
+fn main() {}
diff --git a/crates/nova-cli/tests/snapshots/stability__std_regex.snap b/crates/nova-cli/tests/snapshots/stability__std_regex.snap
new file mode 100644
index 00000000..ff404624
--- /dev/null
+++ b/crates/nova-cli/tests/snapshots/stability__std_regex.snap
@@ -0,0 +1,13 @@
+---
+source: crates/nova-cli/tests/stability.rs
+description: "std::regex"
+---
+pub record Regex
+  (private fields)
+  impl Regex
+    pub fn as_str(self) -> String
+    pub fn escape(text: String) -> String
+    pub fn new(pattern: String) -> Result<Regex, RegexError>
+pub record RegexError
+  pub message: String
+  pub at: Int
diff --git a/crates/nova-cli/tests/wasm_tests.rs b/crates/nova-cli/tests/wasm_tests.rs
index a32dca4e..283e13de 100644
--- a/crates/nova-cli/tests/wasm_tests.rs
+++ b/crates/nova-cli/tests/wasm_tests.rs
@@ -303,8 +303,12 @@ fn a_module_under_a_std_name_is_e0093() {
     write(
         &dir,
         &[
-            ("loose/main.nova", "import ui\nfn main() { hi() }\n"),
+            (
+                "loose/main.nova",
+                "import ui\nimport regex\nfn main() { hi() }\n",
+            ),
             ("loose/ui.nova", "pub fn hi() { println(\"hi\") }\n"),
+            ("loose/regex.nova", "pub fn find() { }\n"),
             (
                 "app/nova.toml",
                 "[package]\nname = \"app\"\nversion = \"0.1.0\"\nedition = \"2026\"\n",
@@ -314,11 +318,15 @@ fn a_module_under_a_std_name_is_e0093() {
         ],
     );
     let loose = nova_in(&dir.join("loose"), &["check", "main.nova"]).failure();
-    assert!(
-        stderr(&loose).contains("error[E0093]: `ui` is the name of a std module"),
-        "{}",
-        stderr(&loose)
-    );
+    for name in ["ui", "regex"] {
+        assert!(
+            stderr(&loose).contains(&format!(
+                "error[E0093]: `{name}` is the name of a std module"
+            )),
+            "{}",
+            stderr(&loose)
+        );
+    }
     for target in [&["check"][..], &["check", "--target", "wasm"][..]] {
         let app = nova_in(&dir.join("app"), target).failure();
         let err = stderr(&app);
@@ -2161,6 +2169,8 @@ mod gate {
         // Float `%` (6.3): the `env.float_rem` import, JS's `%`, which is
         // C's `fmod`.
         float_remainder,
+        // `std/regex` (6.4): Nova over existing MIR, so WASM needs nothing.
+        regex_errors,
     );
 
     /// The programs a test of their own in this module checks, by its name.
diff --git a/crates/nova-doc/src/model.rs b/crates/nova-doc/src/model.rs
index d381245a..7c575d09 100644
--- a/crates/nova-doc/src/model.rs
+++ b/crates/nova-doc/src/model.rs
@@ -1493,6 +1493,7 @@ mod tests {
                 "log",
                 "net",
                 "process",
+                "regex",
                 "strings",
                 "sync",
                 "task",
diff --git a/crates/nova-driver/tests/index_complete.rs b/crates/nova-driver/tests/index_complete.rs
index 6ac4e7b3..51aa22de 100644
--- a/crates/nova-driver/tests/index_complete.rs
+++ b/crates/nova-driver/tests/index_complete.rs
@@ -254,8 +254,9 @@ fn every_name_in_the_corpora_is_indexed() {
     // `string_builder_million`; 172 after `parse_numbers` and `float_bits`;
     // 173 after `ordered_map`; 175 after `process_run` and `process_env`;
     // 186 after 6.3 added `extern_libm`, 187 after `float_remainder`, 188
-    // after `std_bodies_keep_their_impls`.
-    assert_eq!(programs.len(), 188, "{programs:#?}");
+    // after `std_bodies_keep_their_impls`; 189 after 6.4 added
+    // `regex_errors`.
+    assert_eq!(programs.len(), 189, "{programs:#?}");
     let mut files = 0;
     let mut failures: Vec<String> = Vec::new();
     for (k, path) in programs.iter().enumerate() {
@@ -287,8 +288,9 @@ fn every_name_in_the_corpora_is_indexed() {
     // the server's 4, which only `server.nova` and `lib.nova` reach), and
     // native std's 22, `std/ui/ssr` among them; 220 after 6.3 added
     // `extern_libm`, 221 after `float_remainder`, 222 after
-    // `std_bodies_keep_their_impls`.
-    assert_eq!(files, 222);
+    // `std_bodies_keep_their_impls`; 223 after 6.4's `std/regex`, 224 after
+    // `regex_errors`.
+    assert_eq!(files, 224);
     failures.sort();
     failures.dedup();
     assert!(
diff --git a/crates/nova-pm/tests/manifest.rs b/crates/nova-pm/tests/manifest.rs
index af1e4e5d..37eaaa5f 100644
--- a/crates/nova-pm/tests/manifest.rs
+++ b/crates/nova-pm/tests/manifest.rs
@@ -112,6 +112,8 @@ fn each_broken_rule_is_m0003() {
         // Spec 4.2 §3.2: std's module names.
         ("name", "\"dom\"", "is the name of a std module"),
         ("name", "\"ui\"", "is the name of a std module"),
+        // Spec 6.4 §3.1: `regex` too.
+        ("name", "\"regex\"", "is the name of a std module"),
         // Review Focus 5: names that look like paths.
         ("name", "\"../escape\"", "must start with an ASCII letter"),
         ("name", "\"a/b\"", "contains '/'"),
diff --git a/crates/nova-resolver/src/dump.rs b/crates/nova-resolver/src/dump.rs
index ef25d070..309a233a 100644
--- a/crates/nova-resolver/src/dump.rs
+++ b/crates/nova-resolver/src/dump.rs
@@ -957,7 +957,7 @@ mod tests {
         let full = dump_std(CompileTarget::Native, false, &std_labels, &alone);
         assert_eq!(full, std.clone() + "(Diagnostics)\n");
         assert!(
-            std.starts_with("(Std target=native modules=21 "),
+            std.starts_with("(Std target=native modules=22 "),
             "{}",
             &std[..80]
         );
@@ -995,11 +995,11 @@ mod tests {
         let full = dump_std(CompileTarget::Native, true, &labels, &alone);
         assert_eq!(full, std.clone() + "(Diagnostics)\n");
         assert!(
-            std.starts_with("(Std target=native mode=test modules=22 "),
+            std.starts_with("(Std target=native mode=test modules=23 "),
             "{}",
             &std[..80]
         );
-        assert!(std.contains("\n  (Module 21 \"$std.test\" package=None)"));
+        assert!(std.contains("\n  (Module 22 \"$std.test\" package=None)"));
         assert!(!std.contains(" u"), "std's part names a user definition");
     }
 
diff --git a/crates/nova-resolver/src/lib.rs b/crates/nova-resolver/src/lib.rs
index cbb4d8bc..3a6b2689 100644
--- a/crates/nova-resolver/src/lib.rs
+++ b/crates/nova-resolver/src/lib.rs
@@ -4690,9 +4690,10 @@ mod tests {
     }
 
     /// A WASM build compiles its own std (spec 4.0 §3.2, 4.1 §3.1, 4.2
-    /// §3.2, 4.3 §3, 4.5 §3): ten of the native modules, in native's order,
-    /// then `std/dom`, `std/ui`'s four and `std/rt`, after the user's. A
-    /// native build has neither `std/dom` nor `std/rt`.
+    /// §3.2, 4.3 §3, 4.5 §3, 6.4 §3.1): ten of the native modules, in
+    /// native's order, then `std/dom`, `std/ui`'s four, `std/regex` and
+    /// `std/rt`, after the user's. A native build has neither `std/dom` nor
+    /// `std/rt`.
     #[test]
     fn a_wasm_build_compiles_wasms_std_modules() {
         let wasm = resolve_for(CompileTarget::Wasm, "fn main() { }\n");
@@ -4718,6 +4719,7 @@ mod tests {
                 "$std.ui.html",
                 "$std.ui.backend",
                 "$std.ui.router",
+                "$std.regex",
                 "$std.rt"
             ]
         );
@@ -4827,6 +4829,35 @@ mod tests {
         }
     }
 
+    /// `std/regex` globs into no module: a program sees its names through
+    /// `import regex` alone, on either target, and `import regex::{Regex}`
+    /// binds the names it lists (spec 6.4 §3.1).
+    #[test]
+    fn regex_is_seen_only_through_an_import() {
+        for target in [CompileTarget::Native, CompileTarget::Wasm] {
+            let bare = resolve_for(target, "fn main() { }\n");
+            assert!(bare.diagnostics.is_empty(), "{:?}", bare.diagnostics);
+            for name in ["Regex", "RegexError"] {
+                assert!(bare.definitions.resolve_type(ModuleId(0), name).is_none());
+            }
+            let listed = resolve_for(target, "import regex::{Regex}\nfn main() { }\n");
+            assert!(listed.diagnostics.is_empty(), "{:?}", listed.diagnostics);
+            assert!(listed
+                .definitions
+                .resolve_type(ModuleId(0), "Regex")
+                .is_some());
+            assert!(listed
+                .definitions
+                .resolve_type(ModuleId(0), "RegexError")
+                .is_none());
+            let all = resolve_for(target, "import regex\nfn main() { }\n");
+            assert!(all.diagnostics.is_empty(), "{:?}", all.diagnostics);
+            for name in ["Regex", "RegexError"] {
+                assert!(all.definitions.resolve_type(ModuleId(0), name).is_some());
+            }
+        }
+    }
+
     /// A nested import path names a std module, as `ui::html` and
     /// `ui::router` do; any other is E0900 still, and one under std's name
     /// that names nothing is E0001 (spec 4.3 §3, 4.5 §3).
diff --git a/std/lib.rs b/std/lib.rs
index c8f00ba9..ab67e2f1 100644
--- a/std/lib.rs
+++ b/std/lib.rs
@@ -146,7 +146,7 @@ mod tests {
             )
             .collect();
         assert_eq!(embedded, on_disk);
-        assert_eq!(on_disk.len(), 25);
+        assert_eq!(on_disk.len(), 26);
     }
 
     /// Each entry carries its own file, not a neighbour's.
diff --git a/tests/runtime/regex_errors.nova b/tests/runtime/regex_errors.nova
new file mode 100644
index 00000000..3372fbc1
--- /dev/null
+++ b/tests/runtime/regex_errors.nova
@@ -0,0 +1,168 @@
+// std/regex's errors (6.4, spec
+// docs/superpowers/specs/2026-12-05-phase-6-4-std-regex-design.md §3.2):
+// each pattern of each row of the table, with `Regex::new`'s `message` and
+// `at`, the index in characters of the character the table names; three
+// after a non-ASCII prefix, so that `at` is seen to count characters, not
+// bytes; then forms the grammar accepts, each `Ok` and its `as_str` the
+// pattern as given. The table's last row, a program past the size cap, is
+// the compiler's (commit 4). Each pattern is printed between slashes.
+
+import regex::{Regex}
+
+fn refused(p: String) {
+    match Regex::new(p) {
+        Ok(_) => println("/${p}/ => accepted")
+        Err(e) => println("/${p}/ => ${e.message} at ${e.at}")
+    }
+}
+
+fn accepted(p: String) {
+    match Regex::new(p) {
+        Ok(re) => println("/${re.as_str()}/ => ok")
+        Err(e) => println("/${p}/ => ${e.message} at ${e.at}")
+    }
+}
+
+fn main() {
+    // Groups.
+    refused(r"a)")
+    refused(r"(a")
+    refused(r"((a)")
+    refused(r"[a")
+    // Quantifiers.
+    refused(r"*a")
+    refused(r"a|*")
+    refused(r"(+)")
+    refused(r"(?i)*")
+    refused(r"a{")
+    refused(r"a{2")
+    refused(r"a{2,3")
+    refused(r"a{x}")
+    refused(r"a{,2}")
+    refused(r"a{ 2}")
+    refused(r"a{2,x}")
+    refused(r"a{3,2}")
+    refused(r"a{1001}")
+    refused(r"a**")
+    refused(r"a+?*")
+    refused(r"a*{2}")
+    refused(r"a??+")
+    refused(r"a*+")
+    refused(r"a++")
+    refused(r"a?+")
+    refused(r"a{2}+")
+    // Classes.
+    refused(r"[b-a]")
+    refused(r"[\d-z]")
+    refused(r"[a-\w]")
+    refused(r"[\b]")
+    refused(r"[\A]")
+    refused(r"[a[b]]")
+    refused(r"[[a]]")
+    refused(r"[[:alpha:]]")
+    refused(r"[a&&b]")
+    refused(r"[a--b]")
+    refused(r"[a~~b]")
+    // Escapes.
+    refused(r"a\")
+    refused(r"\xZ0")
+    refused(r"\x{4G}")
+    refused(r"\x{}")
+    refused(r"\x{D800}")
+    refused(r"\x{110000}")
+    for p in [r"\q", r"\G", r"\Z", r"\K", r"\R", r"\X", r"\h", r"\e", r"\u", r"\<", r"\>", r"\é"] {
+        refused(p)
+    }
+    for d in 0..10 { refused("\\${d}") }
+    refused(r"\k<n>")
+    refused(r"\g1")
+    refused(r"\pL")
+    refused(r"\p{Greek}")
+    refused(r"\P{L}")
+    refused(r"\b{start}")
+    // Group forms left out.
+    refused(r"(?=a)")
+    refused(r"(?!a)")
+    refused(r"(?<=a)")
+    refused(r"(?<!a)")
+    refused(r"(?P=n)")
+    refused(r"(?>a)")
+    for p in [r"(?R)", r"(?1)", r"(?+1)", r"(?-1)", r"(?&n)", r"(?P>n)"] { refused(p) }
+    refused(r"(?(1)a)")
+    refused(r"(?#note)")
+    // Flags.
+    refused(r"(?x)")
+    refused(r"(?x:a)")
+    refused(r"(?U)")
+    refused(r"(?u)")
+    refused(r"(?iR)")
+    refused(r"(?q)")
+    refused(r"(?|a)")
+    refused(r"(?Pa)")
+    refused(r"(?)")
+    refused(r"(?i-)")
+    refused(r"(?-)")
+    refused(r"(?--i)")
+    refused(r"(?i-m-s)")
+    refused(r"(?ii)")
+    refused(r"(?i-i)")
+    // Names.
+    refused(r"(?<>a)")
+    refused(r"(?<1a>x)")
+    refused(r"(?<a.b>x)")
+    refused(r"(?<a")
+    refused(r"(?<a>x)(?<a>y)")
+    // Nesting: the 129th `(` is refused, at its index.
+    let deep = "(".repeat(129) + "a" + ")".repeat(129)
+    match Regex::new(deep) {
+        Ok(_) => println("129 nested ( => accepted")
+        Err(e) => println("129 nested ( => ${e.message} at ${e.at}")
+    }
+    // After non-ASCII characters, `at` counts characters.
+    let astral = string_from_chars([char_from_int(0x1F600).unwrap()])
+    refused(r"é中)")
+    refused("é中" + astral + r"[b-a]")
+    refused(r"日本(?=x)")
+
+    // Accepted.
+    accepted("")
+    accepted(r"a")
+    accepted(r"a b#c")
+    accepted(r"]}")
+    accepted(r"é中")
+    accepted(r".")
+    accepted(r"a|b")
+    accepted(r"a|")
+    accepted(r"|a")
+    accepted(r"|")
+    accepted(r"\a\f\t\n\r\v")
+    accepted(r"\x7F\x00")
+    accepted(r"\x{10FFFF}\x{0}\x{00000041}")
+    accepted(r"\.\\\ \#\-\&\~\+\*\?\(\)\|\[\]\{\}\^\$\/\!\%\'\,\:\;\=\@\_\`")
+    accepted(r#"\""#)
+    accepted(r"\d\D\w\W\s\S")
+    accepted(r"^$\A\z\b\B")
+    accepted(r"^*")
+    accepted(r"\b+")
+    accepted(r"\b{5}")
+    accepted(r"a*a+a?")
+    accepted(r"a*?a+?a??")
+    accepted(r"a{0}a{1}a{3}a{0,}a{2,}a{1,3}a{1000}a{0,1000}a{01}")
+    accepted(r"a{2}?a{2,}?a{2,3}?")
+    accepted(r"(a)(?:a)(?P<name>a)(?<_a1>a)")
+    accepted(r"(a)*(?:a)+(?<n>a){2}")
+    accepted(r"()(|)(?:)")
+    accepted(r"(?i)a(?-i)a(?i:a)(?i-s:a)(?ims)(?i-ms:a)(?s-i:.)")
+    accepted(r"a(?i)b|c")
+    accepted(r"[a][abc][^a][a-z][a-zA-Z0-9_]")
+    accepted(r"[]a][^]a][-a][a-][--a][^-a]")
+    accepted(r"[a\-z][\d_][\D\W\S][\x41-\x5A][\n\t]")
+    accepted(r"[.$^(){}|*+?][a&b~c][a-b-c][\]][\[]")
+    accepted(r"[\x00-\x{10FFFF}][^\x00-\x{10FFFF}]")
+    accepted(r"(?i)[^a]")
+    let ok128 = "(".repeat(128) + "a" + ")".repeat(128)
+    match Regex::new(ok128) {
+        Ok(_) => println("128 nested ( => ok")
+        Err(e) => println("128 nested ( => ${e.message} at ${e.at}")
+    }
+}
diff --git a/tests/runtime/regex_errors.stdout b/tests/runtime/regex_errors.stdout
new file mode 100644
index 00000000..c555e957
--- /dev/null
+++ b/tests/runtime/regex_errors.stdout
@@ -0,0 +1,144 @@
+/a)/ => unopened group at 1
+/(a/ => unclosed group at 0
+/((a)/ => unclosed group at 0
+/[a/ => unclosed character class at 0
+/*a/ => repetition operator missing expression at 0
+/a|*/ => repetition operator missing expression at 2
+/(+)/ => repetition operator missing expression at 1
+/(?i)*/ => repetition operator missing expression at 4
+/a{/ => unclosed counted repetition at 1
+/a{2/ => unclosed counted repetition at 1
+/a{2,3/ => unclosed counted repetition at 1
+/a{x}/ => repetition quantifier expects a valid decimal at 2
+/a{,2}/ => repetition quantifier expects a valid decimal at 2
+/a{ 2}/ => repetition quantifier expects a valid decimal at 2
+/a{2,x}/ => repetition quantifier expects a valid decimal at 4
+/a{3,2}/ => invalid repetition count range, the start must be <= the end at 1
+/a{1001}/ => repetition count too large: the limit is 1,000 at 2
+/a**/ => a quantifier cannot follow another quantifier at 2
+/a+?*/ => a quantifier cannot follow another quantifier at 3
+/a*{2}/ => a quantifier cannot follow another quantifier at 2
+/a??+/ => a quantifier cannot follow another quantifier at 3
+/a*+/ => possessive quantifiers are not supported at 2
+/a++/ => possessive quantifiers are not supported at 2
+/a?+/ => possessive quantifiers are not supported at 2
+/a{2}+/ => possessive quantifiers are not supported at 4
+/[b-a]/ => invalid character class range, the start must be <= the end at 1
+/[\d-z]/ => invalid range boundary, must be a literal at 1
+/[a-\w]/ => invalid range boundary, must be a literal at 3
+/[\b]/ => invalid escape sequence found in character class at 1
+/[\A]/ => invalid escape sequence found in character class at 1
+/[a[b]]/ => nested classes are not supported; escape the [ as \[ at 2
+/[[a]]/ => nested classes are not supported; escape the [ as \[ at 1
+/[[:alpha:]]/ => POSIX classes such as [:alpha:] are not supported at 1
+/[a&&b]/ => class set operations (&&, --, ~~) are not supported at 2
+/[a--b]/ => class set operations (&&, --, ~~) are not supported at 2
+/[a~~b]/ => class set operations (&&, --, ~~) are not supported at 2
+/a\/ => incomplete escape sequence, reached end of pattern prematurely at 1
+/\xZ0/ => invalid hexadecimal digit at 2
+/\x{4G}/ => invalid hexadecimal digit at 4
+/\x{}/ => hexadecimal literal empty at 2
+/\x{D800}/ => hexadecimal literal is not a Unicode scalar value at 0
+/\x{110000}/ => hexadecimal literal is not a Unicode scalar value at 0
+/\q/ => unrecognized escape sequence at 0
+/\G/ => unrecognized escape sequence at 0
+/\Z/ => unrecognized escape sequence at 0
+/\K/ => unrecognized escape sequence at 0
+/\R/ => unrecognized escape sequence at 0
+/\X/ => unrecognized escape sequence at 0
+/\h/ => unrecognized escape sequence at 0
+/\e/ => unrecognized escape sequence at 0
+/\u/ => unrecognized escape sequence at 0
+/\</ => unrecognized escape sequence at 0
+/\>/ => unrecognized escape sequence at 0
+/\é/ => unrecognized escape sequence at 0
+/\0/ => backreferences are not supported at 0
+/\1/ => backreferences are not supported at 0
+/\2/ => backreferences are not supported at 0
+/\3/ => backreferences are not supported at 0
+/\4/ => backreferences are not supported at 0
+/\5/ => backreferences are not supported at 0
+/\6/ => backreferences are not supported at 0
+/\7/ => backreferences are not supported at 0
+/\8/ => backreferences are not supported at 0
+/\9/ => backreferences are not supported at 0
+/\k<n>/ => backreferences are not supported at 0
+/\g1/ => backreferences are not supported at 0
+/\pL/ => Unicode classes are not supported at 0
+/\p{Greek}/ => Unicode classes are not supported at 0
+/\P{L}/ => Unicode classes are not supported at 0
+/\b{start}/ => special word boundaries are not supported at 0
+/(?=a)/ => look-around, including look-ahead and look-behind, is not supported at 0
+/(?!a)/ => look-around, including look-ahead and look-behind, is not supported at 0
+/(?<=a)/ => look-around, including look-ahead and look-behind, is not supported at 0
+/(?<!a)/ => look-around, including look-ahead and look-behind, is not supported at 0
+/(?P=n)/ => backreferences are not supported at 0
+/(?>a)/ => atomic groups are not supported at 0
+/(?R)/ => recursion is not supported at 0
+/(?1)/ => recursion is not supported at 0
+/(?+1)/ => recursion is not supported at 0
+/(?-1)/ => recursion is not supported at 0
+/(?&n)/ => recursion is not supported at 0
+/(?P>n)/ => recursion is not supported at 0
+/(?(1)a)/ => conditionals are not supported at 0
+/(?#note)/ => comments (?#...) are not supported at 0
+/(?x)/ => verbose mode (?x) is not supported at 2
+/(?x:a)/ => verbose mode (?x) is not supported at 2
+/(?U)/ => the flag U is not supported; the flags are i, m and s at 2
+/(?u)/ => the flag u is not supported; the flags are i, m and s at 2
+/(?iR)/ => the flag R is not supported; the flags are i, m and s at 3
+/(?q)/ => unrecognized flag at 2
+/(?|a)/ => unrecognized flag at 2
+/(?Pa)/ => unrecognized flag at 2
+/(?)/ => empty flag group at 0
+/(?i-)/ => dangling flag negation operator at 3
+/(?-)/ => dangling flag negation operator at 2
+/(?--i)/ => flag negation operator repeated at 3
+/(?i-m-s)/ => flag negation operator repeated at 5
+/(?ii)/ => duplicate flag at 3
+/(?i-i)/ => duplicate flag at 4
+/(?<>a)/ => empty capture group name at 3
+/(?<1a>x)/ => invalid capture group character at 3
+/(?<a.b>x)/ => invalid capture group character at 4
+/(?<a/ => unclosed capture group name at 2
+/(?<a>x)(?<a>y)/ => duplicate capture group name at 10
+129 nested ( => groups nest too deeply: the limit is 128 at 128
+/é中)/ => unopened group at 2
+/é中😀[b-a]/ => invalid character class range, the start must be <= the end at 4
+/日本(?=x)/ => look-around, including look-ahead and look-behind, is not supported at 2
+// => ok
+/a/ => ok
+/a b#c/ => ok
+/]}/ => ok
+/é中/ => ok
+/./ => ok
+/a|b/ => ok
+/a|/ => ok
+/|a/ => ok
+/|/ => ok
+/\a\f\t\n\r\v/ => ok
+/\x7F\x00/ => ok
+/\x{10FFFF}\x{0}\x{00000041}/ => ok
+/\.\\\ \#\-\&\~\+\*\?\(\)\|\[\]\{\}\^\$\/\!\%\'\,\:\;\=\@\_\`/ => ok
+/\"/ => ok
+/\d\D\w\W\s\S/ => ok
+/^$\A\z\b\B/ => ok
+/^*/ => ok
+/\b+/ => ok
+/\b{5}/ => ok
+/a*a+a?/ => ok
+/a*?a+?a??/ => ok
+/a{0}a{1}a{3}a{0,}a{2,}a{1,3}a{1000}a{0,1000}a{01}/ => ok
+/a{2}?a{2,}?a{2,3}?/ => ok
+/(a)(?:a)(?P<name>a)(?<_a1>a)/ => ok
+/(a)*(?:a)+(?<n>a){2}/ => ok
+/()(|)(?:)/ => ok
+/(?i)a(?-i)a(?i:a)(?i-s:a)(?ims)(?i-ms:a)(?s-i:.)/ => ok
+/a(?i)b|c/ => ok
+/[a][abc][^a][a-z][a-zA-Z0-9_]/ => ok
+/[]a][^]a][-a][a-][--a][^-a]/ => ok
+/[a\-z][\d_][\D\W\S][\x41-\x5A][\n\t]/ => ok
+/[.$^(){}|*+?][a&b~c][a-b-c][\]][\[]/ => ok
+/[\x00-\x{10FFFF}][^\x00-\x{10FFFF}]/ => ok
+/(?i)[^a]/ => ok
+128 nested ( => ok
````

- [ ] **Step 3: The code.** `patch_block t1-code` (the block below).

<!-- patch t1-code -->
````diff
diff --git a/crates/nova-pm/src/name.rs b/crates/nova-pm/src/name.rs
index bc663ec2..6be3117a 100644
--- a/crates/nova-pm/src/name.rs
+++ b/crates/nova-pm/src/name.rs
@@ -13,7 +13,7 @@ const WINDOWS_DEVICES: [&str; 22] = [
 /// would read as std's: `nova_resolver::RESERVED_MODULE_NAMES` (spec
 /// `docs/superpowers/specs/2026-10-16-phase-4-2-std-dom-and-the-shim-design.md`
 /// §3.2).
-pub const STD_MODULE_NAMES: [&str; 2] = ["dom", "ui"];
+pub const STD_MODULE_NAMES: [&str; 3] = ["dom", "ui", "regex"];
 
 /// Check a package name: ASCII letters, digits, `-` and `_`, starting with
 /// a letter, at most 64 characters, not a Windows device name, and not the
diff --git a/crates/nova-resolver/src/lib.rs b/crates/nova-resolver/src/lib.rs
index 3a6b2689..3dde8609 100644
--- a/crates/nova-resolver/src/lib.rs
+++ b/crates/nova-resolver/src/lib.rs
@@ -2821,8 +2821,9 @@ fn missing_names(target: CompileTarget) -> FxHashMap<String, &'static str> {
 
 /// The embedded standard-library modules, compiled as implicit modules and
 /// glob-imported into every user module, but for `std/ui`, `std/ui/html`,
-/// `std/ui/router` and `std/ui/ssr`, which a program imports, and `std/ui`'s
-/// backend, which only std sees (spec 4.3 §3, §7.3; 4.5 §3; 4.6 §8.4). Order is significant
+/// `std/ui/router`, `std/ui/ssr` and `std/regex`, which a program imports,
+/// and `std/ui`'s backend, which only std sees (spec 4.3 §3, §7.3; 4.5 §3;
+/// 4.6 §8.4; 6.4 §3.1). Order is significant
 /// only in that it fixes module indices; user modules always come first,
 /// then these in the order listed here — `std/core` stays first so its
 /// module index is unchanged from when it was the only embedded module.
@@ -2832,7 +2833,7 @@ fn missing_names(target: CompileTarget) -> FxHashMap<String, &'static str> {
 /// self-contained executable and `cargo package` keeps the files. Each name
 /// is `$std.*`, not a valid identifier, so it can never collide with a user
 /// module name or be named in an `import`.
-pub const STD_MODULES: [(&str, &str); 21] = [
+pub const STD_MODULES: [(&str, &str); 22] = [
     ("$std.core", nova_std::CORE),
     ("$std.bytes", nova_std::BYTES),
     ("$std.io", nova_std::IO),
@@ -2854,6 +2855,7 @@ pub const STD_MODULES: [(&str, &str); 21] = [
     ("$std.ui.backend", nova_std::UI_BACKEND_NATIVE),
     ("$std.ui.router", nova_std::UI_ROUTER),
     ("$std.ui.ssr", nova_std::UI_SSR),
+    ("$std.regex", nova_std::REGEX),
 ];
 
 /// What a program is compiled for (spec
@@ -2890,13 +2892,14 @@ impl CompileTarget {
 }
 
 /// The std modules a WASM build compiles (spec 4.0 §3.2, 4.1 §3.1, 4.2
-/// §3.2, 4.3 §3, 4.5 §3): the ten of [`STD_MODULES`] that need no operating
-/// system, in the same order, then `std/dom`, which only an `import`
-/// reaches, then `std/ui`'s four, with the backend's WASM source, then
-/// `std/rt`, the runtime written in Nova. Their names are those of
-/// [`STD_MODULES`], so `std/core` keeps its place first, and the same order
-/// gives a name the same winner in std's glob imports.
-pub const WASM_STD_MODULES: [(&str, &str); 16] = [
+/// §3.2, 4.3 §3, 4.5 §3, 6.4 §3.1): the ten of [`STD_MODULES`] that need no
+/// operating system, in the same order, then `std/dom`, which only an
+/// `import` reaches, then `std/ui`'s four, with the backend's WASM source,
+/// then `std/regex`, after them as in [`STD_MODULES`], then `std/rt`, the
+/// runtime written in Nova. Their names are those of [`STD_MODULES`], so
+/// `std/core` keeps its place first, and the same order gives a name the
+/// same winner in std's glob imports.
+pub const WASM_STD_MODULES: [(&str, &str); 17] = [
     ("$std.core", nova_std::CORE),
     ("$std.bytes", nova_std::BYTES),
     ("$std.collections", nova_std::COLLECTIONS),
@@ -2912,25 +2915,28 @@ pub const WASM_STD_MODULES: [(&str, &str); 16] = [
     ("$std.ui.html", nova_std::UI_HTML),
     ("$std.ui.backend", nova_std::UI_BACKEND_WASM),
     ("$std.ui.router", nova_std::UI_ROUTER),
+    ("$std.regex", nova_std::REGEX),
     ("$std.rt", nova_std::RT),
 ];
 
 /// The std modules a program imports by name instead of finding in its
 /// prelude, by the name an `import` writes, and the module's own name
 /// (spec `docs/superpowers/specs/2026-10-16-phase-4-2-std-dom-and-the-shim-design.md`
-/// §3.2; 4.5 §3). `dom` is WASM's alone and `ui::ssr` native's alone (4.6
-/// §8.4): on the other target the import is E0092.
-pub const IMPORTED_STD: [(&str, &str); 5] = [
+/// §3.2; 4.5 §3; 6.4 §3.1). `dom` is WASM's alone and `ui::ssr` native's
+/// alone (4.6 §8.4): on the other target the import is E0092.
+pub const IMPORTED_STD: [(&str, &str); 6] = [
     ("dom", "$std.dom"),
     ("ui", "$std.ui"),
     ("ui::html", "$std.ui.html"),
     ("ui::router", "$std.ui.router"),
     ("ui::ssr", "$std.ui.ssr"),
+    ("regex", "$std.regex"),
 ];
 
 /// The names a project's module or a dependency may not take: those of
-/// std's imported modules, with 4.3's `ui` (spec 4.2 §3.2).
-pub const RESERVED_MODULE_NAMES: [&str; 2] = ["dom", "ui"];
+/// std's imported modules, with 4.3's `ui` and 6.4's `regex` (spec 4.2
+/// §3.2; 6.4 §3.1).
+pub const RESERVED_MODULE_NAMES: [&str; 3] = ["dom", "ui", "regex"];
 
 /// The std modules whose public names only std's other modules see:
 /// `std/rt`, the runtime, whose functions `std/dom` calls (spec 4.2 §5),
diff --git a/selfhost/src/builtins.nova b/selfhost/src/builtins.nova
index c1623157..1c7bdb74 100644
--- a/selfhost/src/builtins.nova
+++ b/selfhost/src/builtins.nova
@@ -463,6 +463,7 @@ pub const STD_MODULES: [(String, String)] = [
     ("$std.ui.backend", "ui/backend/native.nova"),
     ("$std.ui.router", "ui/router/lib.nova"),
     ("$std.ui.ssr", "ui/ssr/lib.nova"),
+    ("$std.regex", "regex/lib.nova"),
 ]
 
 /// The std modules a WASM program compiles, in order (`WASM_STD_MODULES`).
@@ -482,6 +483,7 @@ pub const WASM_STD_MODULES: [(String, String)] = [
     ("$std.ui.html", "ui/html/lib.nova"),
     ("$std.ui.backend", "ui/backend/wasm.nova"),
     ("$std.ui.router", "ui/router/lib.nova"),
+    ("$std.regex", "regex/lib.nova"),
     ("$std.rt", "rt/lib.nova"),
 ]
 
@@ -501,10 +503,11 @@ pub const IMPORTED_STD: [(String, String)] = [
     ("ui::html", "$std.ui.html"),
     ("ui::router", "$std.ui.router"),
     ("ui::ssr", "$std.ui.ssr"),
+    ("regex", "$std.regex"),
 ]
 
 /// The names no module of a program may take (`RESERVED_MODULE_NAMES`).
-pub const RESERVED_MODULE_NAMES: [String] = ["dom", "ui"]
+pub const RESERVED_MODULE_NAMES: [String] = ["dom", "ui", "regex"]
 
 /// The std modules whose names only std's modules see (`STD_INTERNAL`).
 pub const STD_INTERNAL: [String] = ["$std.rt", "$std.ui.backend"]
diff --git a/std/lib.rs b/std/lib.rs
index ab67e2f1..3ccac611 100644
--- a/std/lib.rs
+++ b/std/lib.rs
@@ -2,7 +2,7 @@
 //! build time so the compiler stays one self-contained executable.
 //!
 //! Every `include_str!` path stays inside this package, so `cargo package`
-//! carries all 25 files, and its verification step builds the packaged copy
+//! carries all 26 files, and its verification step builds the packaged copy
 //! on its own (spec
 //! `docs/superpowers/specs/2026-10-07-phase-3-0-foundations-design.md` §3).
 //! `nova-resolver` gives each module its `$std.*` name and its place.
@@ -37,6 +37,8 @@ pub const LOG: &str = include_str!("log/lib.nova");
 pub const NET: &str = include_str!("net/lib.nova");
 /// `std/process/lib.nova`.
 pub const PROCESS: &str = include_str!("process/lib.nova");
+/// `std/regex/lib.nova`: regular expressions, which a program imports.
+pub const REGEX: &str = include_str!("regex/lib.nova");
 /// `std/strings/lib.nova`.
 pub const STRINGS: &str = include_str!("strings/lib.nova");
 /// `std/sync/lib.nova`.
@@ -75,7 +77,7 @@ pub const RT: &str = include_str!("rt/lib.nova");
 
 /// Every documented module, by its directory under `std/`: all but
 /// [`RT`], [`DOM`] and `std/ui`'s backend.
-pub const ALL: [(&str, &str); 21] = [
+pub const ALL: [(&str, &str); 22] = [
     ("bytes", BYTES),
     ("collections", COLLECTIONS),
     ("core", CORE),
@@ -88,6 +90,7 @@ pub const ALL: [(&str, &str); 21] = [
     ("log", LOG),
     ("net", NET),
     ("process", PROCESS),
+    ("regex", REGEX),
     ("strings", STRINGS),
     ("sync", SYNC),
     ("task", TASK),
diff --git a/std/regex/lib.nova b/std/regex/lib.nova
new file mode 100644
index 00000000..f23b16fe
--- /dev/null
+++ b/std/regex/lib.nova
@@ -0,0 +1,1033 @@
+//! Regular expressions: a pattern checked once by `Regex::new`, then matched
+//! against any number of texts.
+//!
+//! A program imports this module, as it imports `ui`. `import
+//! regex::{Regex}` binds the names it lists, and is the form to prefer: a
+//! module that writes `import regex` binds every public name, `Regex` and
+//! `RegexError`, and stops building, with E0002, if it has an item or
+//! another import of one of those names, or of a name a later release adds.
+//! The name `regex` is std's, so no module or dependency of a project may
+//! take it.
+//!
+//! The syntax is a subset of Perl's as Rust's `regex` crate reads it,
+//! described in full in `nova-spec/20-STDLIB.md` §20: literals and escapes,
+//! `.`, classes such as `[a-z]` and `[^,]`, the ASCII classes `\d`, `\w`
+//! and `\s`, the anchors `^`, `$`, `\A`, `\z`, `\b` and `\B`, the
+//! quantifiers `*`, `+`, `?` and `{n,m}`, greedy or lazy, groups that
+//! capture, by number or by name, and the flags `i`, `m` and `s`. What it
+//! leaves out, such as backreferences and look-around, is an error that
+//! names it. Write a pattern in a raw string, `r"\d+"`, which keeps each
+//! `\` as written: a normal string knows no `\d`, and reads `${` as the
+//! start of an interpolation.
+//!
+//! Groups nest at most 128 deep, and a count such as `{1000}` is at most
+//! 1,000. Every index, such as an error's `at`, counts characters, not
+//! bytes.
+//!
+//! ```
+//! import regex
+//!
+//! // A date, its parts named. A raw string keeps each `\` as written.
+//! let re = Regex::new(r"(?<y>\d{4})-(?<m>\d{2})-(?<d>\d{2})").unwrap()
+//! assert_eq(re.as_str(), r"(?<y>\d{4})-(?<m>\d{2})-(?<d>\d{2})")
+//!
+//! // A pattern Regex::new refuses: what is wrong, and where.
+//! match Regex::new(r"(\d+") {
+//!     Ok(_) => panic("an unclosed group is an error")
+//!     Err(e) => assert_eq(e.at, 0)
+//! }
+//! ```
+
+// Nova standard library -- regular expressions (spec
+// docs/superpowers/specs/2026-12-05-phase-6-4-std-regex-design.md).
+//
+// `Regex::new` reads a pattern's characters by recursive descent (§3.6),
+// its failure carried in a field with the first one winning, as
+// `std/json`'s parser does, so that a problem found while reading is never
+// replaced by a symptom of it. The words of each error and the character
+// its `at` names are §3.2's table: Rust's words for the mistakes the two
+// share, Nova's own for the forms it leaves out. The words are outside the
+// stability promise; `tests/runtime/regex_errors.stdout` holds them.
+//
+// Flags are resolved as the parser reads: each character, class, `.` and
+// assertion is stored with the flags in force, and a group puts back the
+// flags it began with at its `)`, so a `(?i)` holds to the end of its
+// group, across later `|` branches. A class is resolved to sorted, merged
+// ranges of scalar values, folded under `i`, then negated.
+
+/// A compiled pattern, checked once, then matched against any number of texts.
+pub record Regex { pattern: String, node: RxNode, groups: Int, names: [String] }
+
+/// The error `Regex::new` returns for a pattern it does not accept.
+pub record RegexError {
+    /// What is wrong, such as `unclosed group`; the words may change in any
+    /// release.
+    pub message: String,
+    /// Where in the pattern the problem was found, in characters from 0.
+    pub at: Int,
+}
+
+impl Regex {
+    /// Compiles `pattern`, or returns a `RegexError` saying what is wrong and where.
+    ///
+    /// `Regex::new` stops at the first problem: the error's `message` says
+    /// what it is, in words that may change in any release, and its `at`
+    /// is the index, in characters, of the character it is about, such as
+    /// the `(` of a group never closed.
+    ///
+    /// ```
+    /// import regex::{Regex}
+    ///
+    /// let re = Regex::new(r"\d{4}-\d{2}").unwrap()
+    /// assert_eq(re.as_str(), r"\d{4}-\d{2}")
+    ///
+    /// // `at` counts characters: `é` is one.
+    /// match Regex::new("é(?=x)") {
+    ///     Ok(_) => panic("look-ahead is not supported")
+    ///     Err(e) => {
+    ///         assert_eq(e.message, "look-around, including look-ahead and look-behind, is not supported")
+    ///         assert_eq(e.at, 1)
+    ///     }
+    /// }
+    /// ```
+    pub fn new(pattern: String) -> Result<Regex, RegexError> {
+        let mut p = RxParser {
+            cs: pattern.chars(),
+            pos: 0,
+            err: None,
+            depth: 0,
+            names: Vec::new(),
+            set: Vec::new(),
+            fold: false,
+            multi: false,
+            dotall: false,
+        }
+        p.names.push("")
+        let node = p.parse_alt()
+        if !p.failed() && !p.at_end() { p.fail("unopened group", p.pos) }
+        match p.err {
+            Some(e) => Err(e)
+            None => Ok(
+                Regex {
+                    pattern: pattern,
+                    node: node,
+                    groups: p.names.len() - 1,
+                    names: p.names.to_array(),
+                },
+            )
+        }
+    }
+
+    /// `text` with every character a pattern gives a meaning escaped.
+    ///
+    /// Each of `\ . + * ? ( ) | [ ] { } ^ $ # & - ~` gets a `\` before it,
+    /// as Rust's `regex::escape` does, so the pattern matches `text` alone.
+    ///
+    /// ```
+    /// import regex::{Regex}
+    ///
+    /// assert_eq(Regex::escape("1+1=2?"), r"1\+1=2\?")
+    /// let re = Regex::new(Regex::escape("a.b (c)")).unwrap()
+    /// assert_eq(re.as_str(), r"a\.b \(c\)")
+    /// ```
+    pub fn escape(text: String) -> String {
+        let cs = text.chars()
+        let mut n = cs.len()
+        for c in cs { if is_meta(c) { n = n + 1 } }
+        let mut out = [' '; n]
+        let mut k = 0
+        for c in cs {
+            if is_meta(c) {
+                out[k] = '\\'
+                k = k + 1
+            }
+            out[k] = c
+            k = k + 1
+        }
+        string_from_chars(out)
+    }
+
+    /// The pattern this `Regex` was compiled from, as given.
+    pub fn as_str(self) -> String { self.pattern }
+}
+
+// The characters `escape` puts a `\` before: Rust's `is_meta_character`
+// (crate `regex-syntax/src/lib.rs:262-268`).
+fn is_meta(c: Char) -> Bool {
+    c == '\\'
+        || c == '.'
+        || c == '+'
+        || c == '*'
+        || c == '?'
+        || c == '('
+        || c == ')'
+        || c == '|'
+        || c == '['
+        || c == ']'
+        || c == '{'
+        || c == '}'
+        || c == '^'
+        || c == '$'
+        || c == '#'
+        || c == '&'
+        || c == '-'
+        || c == '~'
+}
+
+// A pattern's parse. Each node keeps the index of its first character, as
+// `at` counts it. The variant names are none of the prelude's, which every
+// module sees (`Array`, `Bool`, `Null`, `Number`, `Object` and `String`
+// among them).
+type RxNode =
+    // Nothing: an empty pattern, branch or group.
+    | RxEmpty(Int)
+    // A character: its scalar value, and whether its other case matches
+    // too, an ASCII letter's under `i` (R5).
+    | RxChar(Int, Int, Bool)
+    // `.`, and whether `s` was in force.
+    | RxAny(Int, Bool)
+    // A class: sorted, disjoint ranges of scalar values, each low then
+    // high, already folded and negated; empty, it matches nothing.
+    | RxClass(Int, [Int])
+    // An assertion, one of the `ASSERT_` kinds.
+    | RxAssert(Int, Int)
+    // A group: its capture index, 0 when it does not capture, and its
+    // inside.
+    | RxGroup(Int, Int, RxNode)
+    // A repetition: its operand, the least count, the most (-1 for no
+    // most), and whether it is greedy.
+    | RxRepeat(Int, RxNode, Int, Int, Bool)
+    // A concatenation of two or more nodes.
+    | RxCat(Int, [RxNode])
+    // An alternation of two or more branches, in order.
+    | RxAlt(Int, [RxNode])
+
+// The assertions. `^` and `$` without `m` are `\A` and `\z`.
+const ASSERT_TEXT_START: Int = 0
+
+const ASSERT_TEXT_END: Int = 1
+
+const ASSERT_LINE_START: Int = 2
+
+const ASSERT_LINE_END: Int = 3
+
+const ASSERT_WORD: Int = 4
+
+const ASSERT_NOT_WORD: Int = 5
+
+// The limits §3.6 declares: groups open at once, and a count's largest.
+const DEPTH_LIMIT: Int = 128
+
+const COUNT_LIMIT: Int = 1000
+
+// The last scalar value.
+const MAX_SCALAR: Int = 1114111
+
+// What an escape stands for: a character (`value`), a class (`ranges`) or
+// an assertion (`value`, its kind).
+record RxEsc { kind: Int, value: Int, ranges: [Int] }
+
+const ESC_CHAR: Int = 0
+
+const ESC_CLASS: Int = 1
+
+const ESC_ASSERT: Int = 2
+
+// The ASCII Perl classes (§3.2, R5), as Rust's crate defines them
+// (`regex-syntax/src/hir/translate.rs:1319-1345`): `\d`, `\w` and `\s`.
+fn digit_ranges() -> [Int] { [48, 57] }
+
+fn word_ranges() -> [Int] { [48, 57, 65, 90, 95, 95, 97, 122] }
+
+fn space_ranges() -> [Int] { [9, 13, 32, 32] }
+
+// The parser's state. `names` holds a name per group, from group 0, the
+// whole match, "" for a group without one; `set` gathers a class's ranges
+// before they are merged. `fold`, `multi` and `dotall` are the flags `i`,
+// `m` and `s` in force.
+record RxParser {
+    cs: [Char],
+    pos: Int,
+    err: Option<RegexError>,
+    depth: Int,
+    names: Vec<String>,
+    set: Vec<Int>,
+    fold: Bool,
+    multi: Bool,
+    dotall: Bool,
+}
+
+impl RxParser {
+    // Record a failure at `at`, unless one is recorded already: the first
+    // problem found wins.
+    fn fail(mut self, message: String, at: Int) {
+        if self.err.is_none() { self.err = Some(RegexError { message: message, at: at }) }
+    }
+
+    fn failed(self) -> Bool { self.err.is_some() }
+
+    fn at_end(self) -> Bool { self.pos >= self.cs.len() }
+
+    // The character at the cursor, or `'\0'` past the end; a NUL in the
+    // pattern reads the same, so a caller that must tell them apart asks
+    // `at_end`.
+    fn peek(self) -> Char { self.peek_at(0) }
+
+    // The character `k` past the cursor, or `'\0'` past the end.
+    fn peek_at(self, k: Int) -> Char {
+        if self.pos + k >= self.cs.len() { '\0' } else { self.cs[self.pos + k] }
+    }
+
+    fn bump(mut self) { if !self.at_end() { self.pos = self.pos + 1 } }
+
+    // Branches split by `|`, up to a `)` or the end.
+    fn parse_alt(mut self) -> RxNode {
+        let start = self.pos
+        let first = self.parse_concat()
+        if self.failed() || self.at_end() || self.peek() != '|' { return first }
+        let mut branches = Vec::new()
+        branches.push(first)
+        while !self.failed() && !self.at_end() && self.peek() == '|' {
+            self.bump()
+            branches.push(self.parse_concat())
+        }
+        RxAlt(start, branches.to_array())
+    }
+
+    // Pieces up to a `|`, a `)` or the end. `last` says whether a
+    // quantifier may follow: after an atom, not at the start or after a
+    // flag group.
+    fn parse_concat(mut self) -> RxNode {
+        let start = self.pos
+        let mut items = Vec::new()
+        let mut last = false
+        while !self.failed() && !self.at_end() && self.peek() != '|' && self.peek() != ')' {
+            let c = self.peek()
+            if c == '*' || c == '+' || c == '?' || c == '{' {
+                if last {
+                    match items.pop() {
+                        Some(operand) => items.push(self.parse_quantifier(operand))
+                        None => self.fail("repetition operator missing expression", self.pos)
+                    }
+                } else {
+                    self.fail("repetition operator missing expression", self.pos)
+                }
+            } else if c == '(' {
+                match self.parse_group() {
+                    Some(group) => {
+                        items.push(group)
+                        last = true
+                    }
+                    None => last = false
+                }
+            } else {
+                items.push(self.parse_atom())
+                last = true
+            }
+        }
+        if items.len() == 0 { return RxEmpty(start) }
+        if items.len() == 1 { return items.at(0) }
+        RxCat(start, items.to_array())
+    }
+
+    // A quantifier at the cursor, on `operand`. After it and its lazy `?`,
+    // a `+` after a greedy one is the possessive form, and any other
+    // quantifier the stacked one: both errors (§3.2).
+    fn parse_quantifier(mut self, operand: RxNode) -> RxNode {
+        let c = self.peek()
+        let mut min = 0
+        let mut max = -1
+        if c == '{' {
+            let open = self.pos
+            self.bump()
+            min = self.parse_count(open)
+            if self.failed() { return operand }
+            if self.at_end() {
+                self.fail("unclosed counted repetition", open)
+                return operand
+            }
+            if self.peek() == '}' {
+                max = min
+            } else if self.peek() == ',' {
+                self.bump()
+                if self.at_end() {
+                    self.fail("unclosed counted repetition", open)
+                    return operand
+                }
+                if self.peek() != '}' {
+                    max = self.parse_count(open)
+                    if self.failed() { return operand }
+                    if self.at_end() || self.peek() != '}' {
+                        self.fail("unclosed counted repetition", open)
+                        return operand
+                    }
+                }
+            } else {
+                self.fail("unclosed counted repetition", open)
+                return operand
+            }
+            self.bump()
+            if max >= 0 && min > max {
+                self.fail("invalid repetition count range, the start must be <= the end", open)
+                return operand
+            }
+        } else {
+            if c == '+' { min = 1 }
+            if c == '?' { max = 1 }
+            self.bump()
+        }
+        let mut greedy = true
+        if !self.at_end() && self.peek() == '?' {
+            greedy = false
+            self.bump()
+        }
+        if !self.at_end() {
+            let next = self.peek()
+            if next == '+' && greedy {
+                self.fail("possessive quantifiers are not supported", self.pos)
+            } else if next == '*' || next == '+' || next == '?' || next == '{' {
+                self.fail("a quantifier cannot follow another quantifier", self.pos)
+            }
+        }
+        RxRepeat(node_at(operand), operand, min, max, greedy)
+    }
+
+    // A count of a `{...}` opened at `open`: decimal digits, no spaces, at
+    // most 1,000. The value stops growing past the limit, so no `Int`
+    // overflows however many digits there are.
+    fn parse_count(mut self, open: Int) -> Int {
+        if self.at_end() {
+            self.fail("unclosed counted repetition", open)
+            return 0
+        }
+        if !is_digit(self.peek()) {
+            self.fail("repetition quantifier expects a valid decimal", self.pos)
+            return 0
+        }
+        let first = self.pos
+        let mut n = 0
+        while !self.at_end() && is_digit(self.peek()) {
+            if n <= COUNT_LIMIT { n = n * 10 + char_to_int(self.peek()) - 48 }
+            self.bump()
+        }
+        if n > COUNT_LIMIT {
+            self.fail("repetition count too large: the limit is 1,000", first)
+            return 0
+        }
+        n
+    }
+
+    // A literal, `.`, `^`, `$`, a class or an escape at the cursor.
+    fn parse_atom(mut self) -> RxNode {
+        let at = self.pos
+        let c = self.peek()
+        if c == '[' { return self.parse_class() }
+        if c == '\\' {
+            let e = self.parse_escape(false)
+            if e.kind == ESC_CLASS { return RxClass(at, e.ranges) }
+            if e.kind == ESC_ASSERT { return RxAssert(at, e.value) }
+            return RxChar(at, e.value, self.fold && is_cased(e.value))
+        }
+        self.bump()
+        if c == '.' { return RxAny(at, self.dotall) }
+        if c == '^' {
+            if self.multi { return RxAssert(at, ASSERT_LINE_START) }
+            return RxAssert(at, ASSERT_TEXT_START)
+        }
+        if c == '$' {
+            if self.multi { return RxAssert(at, ASSERT_LINE_END) }
+            return RxAssert(at, ASSERT_TEXT_END)
+        }
+        RxChar(at, char_to_int(c), self.fold && is_cased(char_to_int(c)))
+    }
+
+    // An escape at the cursor, `\`, in a class or not. Every failure is at
+    // the `\` but a bad hexadecimal digit's, at the digit.
+    fn parse_escape(mut self, in_class: Bool) -> RxEsc {
+        let at = self.pos
+        let none = RxEsc { kind: ESC_CHAR, value: 0, ranges: [] }
+        self.bump()
+        if self.at_end() {
+            self.fail("incomplete escape sequence, reached end of pattern prematurely", at)
+            return none
+        }
+        let c = self.peek()
+        self.bump()
+        if c == 'd' { return RxEsc { kind: ESC_CLASS, value: 0, ranges: digit_ranges() } }
+        if c == 'D' {
+            return RxEsc { kind: ESC_CLASS, value: 0, ranges: negate_ranges(digit_ranges()) }
+        }
+        if c == 'w' { return RxEsc { kind: ESC_CLASS, value: 0, ranges: word_ranges() } }
+        if c == 'W' {
+            return RxEsc { kind: ESC_CLASS, value: 0, ranges: negate_ranges(word_ranges()) }
+        }
+        if c == 's' { return RxEsc { kind: ESC_CLASS, value: 0, ranges: space_ranges() } }
+        if c == 'S' {
+            return RxEsc { kind: ESC_CLASS, value: 0, ranges: negate_ranges(space_ranges()) }
+        }
+        if c == 'a' { return RxEsc { kind: ESC_CHAR, value: 7, ranges: [] } }
+        if c == 'f' { return RxEsc { kind: ESC_CHAR, value: 12, ranges: [] } }
+        if c == 't' { return RxEsc { kind: ESC_CHAR, value: 9, ranges: [] } }
+        if c == 'n' { return RxEsc { kind: ESC_CHAR, value: 10, ranges: [] } }
+        if c == 'r' { return RxEsc { kind: ESC_CHAR, value: 13, ranges: [] } }
+        if c == 'v' { return RxEsc { kind: ESC_CHAR, value: 11, ranges: [] } }
+        if c == 'x' { return RxEsc { kind: ESC_CHAR, value: self.parse_hex(at), ranges: [] } }
+        if c == 'A' { return RxEsc { kind: ESC_ASSERT, value: ASSERT_TEXT_START, ranges: [] } }
+        if c == 'z' { return RxEsc { kind: ESC_ASSERT, value: ASSERT_TEXT_END, ranges: [] } }
+        if c == 'B' { return RxEsc { kind: ESC_ASSERT, value: ASSERT_NOT_WORD, ranges: [] } }
+        if c == 'b' {
+            // `\b{start}` and its kin are Rust's special word boundaries;
+            // `\b{5}` is `\b` repeated, as in Rust: a letter or `-` after
+            // the `{` tells them apart (crate `regex-syntax/src/ast/parse.rs`,
+            // `maybe_parse_special_word_boundary`).
+            if !in_class
+                && !self.at_end()
+                && self.peek() == '{'
+                && is_word_boundary_name(self.peek_at(1)) {
+                self.fail("special word boundaries are not supported", at)
+                return none
+            }
+            return RxEsc { kind: ESC_ASSERT, value: ASSERT_WORD, ranges: [] }
+        }
+        if is_digit(c) || c == 'k' || c == 'g' {
+            self.fail("backreferences are not supported", at)
+            return none
+        }
+        if c == 'p' || c == 'P' {
+            self.fail("Unicode classes are not supported", at)
+            return none
+        }
+        // A `\` before ASCII punctuation, a space or a control character
+        // stands for it; before `<` or `>`, which Rust reads as word
+        // boundaries, a letter or a digit, it is an error, so that a new
+        // escape can come later.
+        let n = char_to_int(c)
+        if n < 128 && !is_ascii_alnum(c) && c != '<' && c != '>' {
+            return RxEsc { kind: ESC_CHAR, value: n, ranges: [] }
+        }
+        self.fail("unrecognized escape sequence", at)
+        none
+    }
+
+    // The value of `\x7F` or `\x{...}` after the `x`, the `\` at `at`. The
+    // value stops growing past the last scalar value, so no `Int`
+    // overflows.
+    fn parse_hex(mut self, at: Int) -> Int {
+        if self.at_end() {
+            self.fail("incomplete escape sequence, reached end of pattern prematurely", at)
+            return 0
+        }
+        if self.peek() == '{' {
+            let brace = self.pos
+            self.bump()
+            let mut v = 0
+            let mut digits = 0
+            while self.at_end() || self.peek() != '}' {
+                if self.at_end() {
+                    self.fail("incomplete escape sequence, reached end of pattern prematurely", at)
+                    return 0
+                }
+                let h = hex_value(self.peek())
+                if h < 0 {
+                    self.fail("invalid hexadecimal digit", self.pos)
+                    return 0
+                }
+                if v <= MAX_SCALAR { v = v * 16 + h }
+                digits = digits + 1
+                self.bump()
+            }
+            self.bump()
+            if digits == 0 {
+                self.fail("hexadecimal literal empty", brace)
+                return 0
+            }
+            if v > MAX_SCALAR || (v >= 55296 && v <= 57343) {
+                self.fail("hexadecimal literal is not a Unicode scalar value", at)
+                return 0
+            }
+            return v
+        }
+        let mut v = 0
+        let mut k = 0
+        while k < 2 {
+            if self.at_end() {
+                self.fail("incomplete escape sequence, reached end of pattern prematurely", at)
+                return 0
+            }
+            let h = hex_value(self.peek())
+            if h < 0 {
+                self.fail("invalid hexadecimal digit", self.pos)
+                return 0
+            }
+            v = v * 16 + h
+            self.bump()
+            k = k + 1
+        }
+        v
+    }
+
+    // A class at the cursor, `[`. After the `[` and an optional `^`, any
+    // number of `-` are literal, and if none was, a first `]` is too
+    // (Rust's rules, crate `regex-syntax/src/ast/parse.rs:1877-2100`); a
+    // `[`, and `&&`, `--` and `~~`, which Rust reads as a nested class and
+    // set operations, are errors.
+    fn parse_class(mut self) -> RxNode {
+        let open = self.pos
+        self.bump()
+        self.set = Vec::new()
+        let mut negated = false
+        if !self.at_end() && self.peek() == '^' {
+            negated = true
+            self.bump()
+        }
+        let mut lead = false
+        while !self.at_end() && self.peek() == '-' {
+            self.add_range(45, 45)
+            lead = true
+            self.bump()
+        }
+        if !lead && !self.at_end() && self.peek() == ']' {
+            self.add_range(93, 93)
+            self.bump()
+        }
+        let mut open_class = true
+        while open_class && !self.failed() {
+            if self.at_end() {
+                self.fail("unclosed character class", open)
+            } else {
+                let c = self.peek()
+                if c == ']' {
+                    self.bump()
+                    open_class = false
+                } else if c == '[' {
+                    self.fail_inner_class()
+                } else if (c == '&' || c == '-' || c == '~') && self.peek_at(1) == c {
+                    self.fail("class set operations (&&, --, ~~) are not supported", self.pos)
+                } else {
+                    self.parse_class_item()
+                }
+            }
+        }
+        if self.failed() { return RxEmpty(open) }
+        let mut ranges = merge_ranges(self.set.to_array())
+        if self.fold { ranges = fold_ranges(ranges) }
+        if negated { ranges = negate_ranges(ranges) }
+        RxClass(open, ranges)
+    }
+
+    fn add_range(mut self, lo: Int, hi: Int) {
+        self.set.push(lo)
+        self.set.push(hi)
+    }
+
+    // A `[` inside a class, at the cursor: `[:alpha:]` and its kind are
+    // POSIX classes, any other a nested class.
+    fn fail_inner_class(mut self) {
+        let mut k = 1
+        let mut posix = false
+        if self.peek_at(k) == ':' {
+            k = k + 1
+            if self.peek_at(k) == '^' { k = k + 1 }
+            let letters = k
+            while is_ascii_letter(self.peek_at(k)) { k = k + 1 }
+            posix = k > letters && self.peek_at(k) == ':' && self.peek_at(k + 1) == ']'
+        }
+        if posix {
+            self.fail("POSIX classes such as [:alpha:] are not supported", self.pos)
+        } else {
+            self.fail("nested classes are not supported; escape the [ as \\[", self.pos)
+        }
+    }
+
+    // A member of a class, or a range: a `-` after a member makes a range
+    // when the next character is neither `]` nor `-`. A range's ends must be
+    // single characters, the first not after the second.
+    fn parse_class_item(mut self) {
+        let start = self.pos
+        let first = self.parse_class_member()
+        if self.failed() { return }
+        let range = !self.at_end()
+            && self.peek() == '-'
+            && self.pos + 1 < self.cs.len()
+            && self.peek_at(1) != ']'
+            && self.peek_at(1) != '-'
+        if range {
+            self.bump()
+            let end = self.pos
+            let second = self.parse_class_member()
+            if self.failed() { return }
+            if first.kind != ESC_CHAR {
+                self.fail("invalid range boundary, must be a literal", start)
+                return
+            }
+            if second.kind != ESC_CHAR {
+                self.fail("invalid range boundary, must be a literal", end)
+                return
+            }
+            if first.value > second.value {
+                self.fail("invalid character class range, the start must be <= the end", start)
+                return
+            }
+            self.add_range(first.value, second.value)
+            return
+        }
+        if first.kind == ESC_ASSERT {
+            self.fail("invalid escape sequence found in character class", start)
+            return
+        }
+        if first.kind == ESC_CHAR {
+            self.add_range(first.value, first.value)
+            return
+        }
+        let mut i = 0
+        while i < first.ranges.len() {
+            self.add_range(first.ranges[i], first.ranges[i + 1])
+            i = i + 2
+        }
+    }
+
+    // One member at the cursor: an escape, or a character that is neither
+    // `[` (an error) nor `]` (which the caller has ruled out).
+    fn parse_class_member(mut self) -> RxEsc {
+        let c = self.peek()
+        if c == '\\' { return self.parse_escape(true) }
+        if c == '[' {
+            self.fail_inner_class()
+            return RxEsc { kind: ESC_CHAR, value: 0, ranges: [] }
+        }
+        self.bump()
+        RxEsc { kind: ESC_CHAR, value: char_to_int(c), ranges: [] }
+    }
+
+    // A group at the cursor, `(`: its node, or `None` for a flag group such
+    // as `(?i)`, which is no node, its flags holding to the end of the
+    // enclosing group. The forms left out are refused at the `(` (§3.2).
+    fn parse_group(mut self) -> Option<RxNode> {
+        let open = self.pos
+        if self.depth >= DEPTH_LIMIT {
+            self.fail("groups nest too deeply: the limit is 128", open)
+            return None
+        }
+        let fold = self.fold
+        let multi = self.multi
+        let dotall = self.dotall
+        let mut index = 0
+        self.bump()
+        if !self.at_end() && self.peek() == '?' {
+            self.bump()
+            if self.at_end() {
+                self.fail("unclosed group", open)
+                return None
+            }
+            let c = self.peek()
+            let c1 = self.peek_at(1)
+            if c == '=' || c == '!' || (c == '<' && (c1 == '=' || c1 == '!')) {
+                self.fail(
+                    "look-around, including look-ahead and look-behind, is not supported",
+                    open,
+                )
+                return None
+            }
+            if c == 'P' && c1 == '=' {
+                self.fail("backreferences are not supported", open)
+                return None
+            }
+            if c == '>' {
+                self.fail("atomic groups are not supported", open)
+                return None
+            }
+            // `(?R)` alone is PCRE's recursion; `R` among other flags is an
+            // unsupported flag.
+            if c == '&'
+                || is_digit(c)
+                || ((c == '+' || c == '-') && is_digit(c1))
+                || (c == 'R' && c1 == ')')
+                || (c == 'P' && c1 == '>') {
+                self.fail("recursion is not supported", open)
+                return None
+            }
+            if c == '(' {
+                self.fail("conditionals are not supported", open)
+                return None
+            }
+            if c == '#' {
+                self.fail("comments (?#...) are not supported", open)
+                return None
+            }
+            if c == ')' {
+                self.fail("empty flag group", open)
+                return None
+            }
+            if c == '<' {
+                index = self.parse_name()
+            } else if c == 'P' && c1 == '<' {
+                self.bump()
+                index = self.parse_name()
+            } else {
+                let set_only = self.parse_flags(open)
+                if self.failed() { return None }
+                self.bump()
+                if set_only { return None }
+            }
+            if self.failed() { return None }
+        } else {
+            index = self.names.len()
+            self.names.push("")
+        }
+        self.depth = self.depth + 1
+        let inside = self.parse_alt()
+        self.depth = self.depth - 1
+        if self.failed() { return None }
+        if self.at_end() {
+            self.fail("unclosed group", open)
+            return None
+        }
+        self.bump()
+        self.fold = fold
+        self.multi = multi
+        self.dotall = dotall
+        Some(RxGroup(open, index, inside))
+    }
+
+    // Flags at the cursor, up to the `)` or `:` that ends them, set or
+    // cleared as read: whether a `)` ended them. The `(` is at `open`.
+    fn parse_flags(mut self, open: Int) -> Bool {
+        let mut dash = -1
+        let mut dangling = false
+        let mut seen_i = false
+        let mut seen_m = false
+        let mut seen_s = false
+        while self.at_end() || (self.peek() != ':' && self.peek() != ')') {
+            if self.at_end() {
+                self.fail("unclosed group", open)
+                return false
+            }
+            let c = self.peek()
+            let on = dash < 0
+            if c == '-' {
+                if dash >= 0 {
+                    self.fail("flag negation operator repeated", self.pos)
+                    return false
+                }
+                dash = self.pos
+                dangling = true
+            } else if c == 'i' || c == 'm' || c == 's' {
+                if (c == 'i' && seen_i) || (c == 'm' && seen_m) || (c == 's' && seen_s) {
+                    self.fail("duplicate flag", self.pos)
+                    return false
+                }
+                if c == 'i' {
+                    seen_i = true
+                    self.fold = on
+                }
+                if c == 'm' {
+                    seen_m = true
+                    self.multi = on
+                }
+                if c == 's' {
+                    seen_s = true
+                    self.dotall = on
+                }
+                dangling = false
+            } else if c == 'x' {
+                self.fail("verbose mode (?x) is not supported", self.pos)
+                return false
+            } else if c == 'U' || c == 'u' || c == 'R' {
+                self.fail("the flag ${c} is not supported; the flags are i, m and s", self.pos)
+                return false
+            } else {
+                self.fail("unrecognized flag", self.pos)
+                return false
+            }
+            self.bump()
+        }
+        if dangling {
+            self.fail("dangling flag negation operator", dash)
+            return false
+        }
+        self.peek() == ')'
+    }
+
+    // A group's name at the cursor, `<`, up to its `>`: the group's index,
+    // the name kept. A name is ASCII: a letter or `_`, then letters,
+    // digits and `_`, each name once.
+    fn parse_name(mut self) -> Int {
+        let lt = self.pos
+        self.bump()
+        let start = self.pos
+        while self.at_end() || self.peek() != '>' {
+            if self.at_end() {
+                self.fail("unclosed capture group name", lt)
+                return 0
+            }
+            let c = self.peek()
+            if !(is_ascii_letter(c) || c == '_' || (self.pos > start && is_digit(c))) {
+                self.fail("invalid capture group character", self.pos)
+                return 0
+            }
+            self.bump()
+        }
+        if self.pos == start {
+            self.fail("empty capture group name", self.pos)
+            return 0
+        }
+        let name = string_from_chars(self.cs.slice(start, self.pos))
+        for other in self.names.iter() {
+            if other == name {
+                self.fail("duplicate capture group name", start)
+                return 0
+            }
+        }
+        self.bump()
+        let index = self.names.len()
+        self.names.push(name)
+        index
+    }
+}
+
+// Where `n` starts in the pattern.
+fn node_at(n: RxNode) -> Int {
+    match n {
+        RxEmpty(at) => at
+        RxChar(at, _, _) => at
+        RxAny(at, _) => at
+        RxClass(at, _) => at
+        RxAssert(at, _) => at
+        RxGroup(at, _, _) => at
+        RxRepeat(at, _, _, _, _) => at
+        RxCat(at, _) => at
+        RxAlt(at, _) => at
+    }
+}
+
+fn is_digit(c: Char) -> Bool { c >= '0' && c <= '9' }
+
+fn is_ascii_letter(c: Char) -> Bool { (c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z') }
+
+fn is_ascii_alnum(c: Char) -> Bool { is_digit(c) || is_ascii_letter(c) }
+
+// Whether the scalar value `v` is an ASCII letter, which `(?i)` folds.
+fn is_cased(v: Int) -> Bool { (v >= 65 && v <= 90) || (v >= 97 && v <= 122) }
+
+// A character that may follow `\b{` in a special word boundary's name.
+fn is_word_boundary_name(c: Char) -> Bool { is_ascii_letter(c) || c == '-' }
+
+// One hexadecimal digit's value, or -1.
+fn hex_value(c: Char) -> Int {
+    if c >= '0' && c <= '9' { return char_to_int(c) - 48 }
+    if c >= 'a' && c <= 'f' { return char_to_int(c) - 87 }
+    if c >= 'A' && c <= 'F' { return char_to_int(c) - 55 }
+    return -1
+}
+
+// `pairs`, each a low then a high, sorted by their lows and merged where
+// they overlap or touch. A bottom-up merge sort orders them, so a class of
+// many members costs n log n.
+fn merge_ranges(pairs: [Int]) -> [Int] {
+    let n = pairs.len() / 2
+    if n == 0 { return [] }
+    let mut order = [0; n]
+    for i in 0..n { order[i] = i }
+    let mut spare = [0; n]
+    let mut width = 1
+    while width < n {
+        let mut lo = 0
+        while lo < n {
+            let mid = smaller(lo + width, n)
+            let hi = smaller(lo + 2 * width, n)
+            let mut a = lo
+            let mut b = mid
+            let mut k = lo
+            while k < hi {
+                let take_a = if a >= mid {
+                    false
+                } else if b >= hi {
+                    true
+                } else {
+                    pairs[2 * order[a]] <= pairs[2 * order[b]]
+                }
+                if take_a {
+                    spare[k] = order[a]
+                    a = a + 1
+                } else {
+                    spare[k] = order[b]
+                    b = b + 1
+                }
+                k = k + 1
+            }
+            lo = hi
+        }
+        for i in 0..n { order[i] = spare[i] }
+        width = width * 2
+    }
+    let mut out = Vec::new()
+    let mut low = pairs[2 * order[0]]
+    let mut high = pairs[2 * order[0] + 1]
+    for j in 1..n {
+        let l = pairs[2 * order[j]]
+        let h = pairs[2 * order[j] + 1]
+        if l <= high + 1 {
+            if h > high { high = h }
+        } else {
+            out.push(low)
+            out.push(high)
+            low = l
+            high = h
+        }
+    }
+    out.push(low)
+    out.push(high)
+    out.to_array()
+}
+
+// `ranges` with each ASCII letter's other case added: `(?i)`, ASCII only
+// (R5).
+fn fold_ranges(ranges: [Int]) -> [Int] {
+    let mut out = Vec::new()
+    let mut i = 0
+    while i < ranges.len() {
+        let lo = ranges[i]
+        let hi = ranges[i + 1]
+        out.push(lo)
+        out.push(hi)
+        let upper_lo = larger(lo, 65)
+        let upper_hi = smaller(hi, 90)
+        if upper_lo <= upper_hi {
+            out.push(upper_lo + 32)
+            out.push(upper_hi + 32)
+        }
+        let lower_lo = larger(lo, 97)
+        let lower_hi = smaller(hi, 122)
+        if lower_lo <= lower_hi {
+            out.push(lower_lo - 32)
+            out.push(lower_hi - 32)
+        }
+        i = i + 2
+    }
+    merge_ranges(out.to_array())
+}
+
+// Every value from 0 to the last scalar value outside `ranges`, which are
+// sorted and disjoint.
+fn negate_ranges(ranges: [Int]) -> [Int] {
+    let mut out = Vec::new()
+    let mut next = 0
+    let mut i = 0
+    while i < ranges.len() {
+        if ranges[i] > next {
+            out.push(next)
+            out.push(ranges[i] - 1)
+        }
+        next = ranges[i + 1] + 1
+        i = i + 2
+    }
+    if next <= MAX_SCALAR {
+        out.push(next)
+        out.push(MAX_SCALAR)
+    }
+    out.to_array()
+}
+
+fn smaller(a: Int, b: Int) -> Int { if a < b { a } else { b } }
+
+fn larger(a: Int, b: Int) -> Int { if a > b { a } else { b } }
````

- [ ] **Step 4: Run.** The build (Conventions), each a command of its own,
  with this step's labels; then `S` in three runs (prefix `s1`) and `SH >
  "$P/exec64/sh-1.txt" 2>&1` with its build, as the Conventions' blocks
  write them. Expected: each build `Finished`; `1330 1 8` (118 s), `2 0
  0` (2 s), `1574 0 1` (188 s): `2906 1 9 116`, the IPv6 test the one
  failure; `SH` 73 passed, 3 ignored, in about 166 s (166.48 s); before the
  third run the replay read 8,634 MiB, so `dedup.py` ran (9 removed, 8,662
  to 9,245 MiB), and the lowest reading was 6,808 MiB, right after it.
  Then `cleantmp`.
- [ ] **Step 5: The checks** (Conventions), each a command of its own:
  `cargo fmt --all -- --check`; `dfchk "Task 1 Step 5, before clippy"`;
  both clippy commands; `./target/debug/nova fmt --check std examples
  selfhost`. Expected: fmt prints nothing; each clippy command `Finished`,
  no warning; `nova fmt` prints nothing and exits 0.
- [ ] **Step 6: Commit.** `git add -A`; `git status --short` lists 9 `A`
  and 13 `M` (the files above); `git commit -F "$P/exec64/msg-64-t1.txt"`.
  `git diff --stat 62667f2e HEAD -- . ':(exclude)docs/superpowers'`
  prints nothing: the split's tree, but for `docs/superpowers`, where
  this plan and the spec's amendment are the branch's own.

### Task 2: The compiler and the Pike VM, is_match and find, and the oracle

**Files:** create `crates/nova-cli/tests/regex_oracle.rs` (the oracle,
with its generator's P1 rule, ruling (f)), `tests/runtime/regex_syntax.nova`
and `.stdout`, `regex_semantics.nova` and `.stdout` (its first part);
modify `std/regex/lib.nova` (the lowering, the compiler, the Pike VM,
`is_match`, `find`, `Match`, P2's comment), `Cargo.lock` (one line) and
`crates/nova-cli/Cargo.toml` (the dev-dependency, decision 26),
`tests/runtime/regex_errors.nova` and `.stdout` (the size rows; the
accepted forms move to `regex_syntax`), the snapshot, `run_tests.rs`,
`wasm_tests.rs` and `index_complete.rs`.

- [ ] **Step 1: The message.**

```sh
cat > "$P/exec64/msg-64-t2.txt" <<'EOF'
std/regex: the compiler and the Pike VM, is_match and find, and the oracle

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

- [ ] **Step 2: The tests, the lock, and their failure.** Each a command
  of its own:

  ```sh
  sha256sum Cargo.lock
  patch_block t2-tests
  sha256sum Cargo.lock
  git diff --stat -- Cargo.lock crates/nova-cli/Cargo.toml | tail -n 1
  dfchk "Task 2 Step 2, before the build"
  cargo build --locked --workspace
  cargo test --locked --workspace --no-run > "$P/exec64/t2-fail.txt" 2>&1; echo "exit $?"
  cleantmp; dfchk "Task 2 Step 2, before the goldens"
  S --test run_tests --test wasm_tests -- regex > "$P/exec64/t2-int.txt" 2>&1; echo "exit $?"
  grep '^test result' "$P/exec64/t2-int.txt" | awk '{p += $4; f += $6; i += $8; n += 1} END {print p, f, i, n}'; grep '^test .* FAILED$' "$P/exec64/t2-int.txt"
  grep -h '^error\[E[0-9]*\]' "$P/exec64/t2-int.txt" | sort | uniq -c
  S --test regex_oracle > "$P/exec64/t2-oracle.txt" 2>&1; echo "exit $?"
  grep '^test result' "$P/exec64/t2-oracle.txt" | awk '{p += $4; f += $6; i += $8; n += 1} END {print p, f, i, n}'; grep -h '^error\[E[0-9]*\]' "$P/exec64/t2-oracle.txt" | sort | uniq -c
  CI=1 S --test stability --test index_complete > "$P/exec64/t2-int2.txt" 2>&1; echo "exit $?"
  grep '^test result' "$P/exec64/t2-int2.txt" | awk '{p += $4; f += $6; i += $8; n += 1} END {print p, f, i, n}'; grep '^test .* FAILED$' "$P/exec64/t2-int2.txt"
  git status --short | grep -c 'snap.new'
  ```

  Expected: `736f74884c882f155d1c2d87e655886e2cd46e8b4139b5337371dbffd73b46e8`,
  nothing, `523a0c5bcb3c8043350aa12aceac2d31443474245c39fb7648deff461c810e97`
  (the replay's lock after the block, decision 26) and `2 files changed,
  6 insertions(+)`; the build `Finished` (a dev-dependency changes no
  binary); `exit 0` (the crate's packages are built already: nothing is
  fetched or resolved); then `exit 101`, `0 6 0 2`: `regex_syntax_runs`,
  `regex_semantics_runs`, `regex_errors_runs` and their three `gate::`
  twins FAILED, and exactly:

  ```
        8 error[E0014]: no method `find` on type `Regex`
        8 error[E0014]: no method `is_match` on type `Regex`
  ```

  (the goldens call them; `regex_errors` fails on its two new size rows,
  "the pattern is too large", which the parser alone does not give); then
  `exit 101`, `0 1 0 1`, and 2 of each of those two lines (the oracle's
  Nova program); then `exit 101`, `2 2 0 2`:
  `std_public_signatures_match_their_snapshots` (the `std_regex` page
  differs from its new snapshot) and `every_name_in_the_corpora_is_indexed`
  (`regex_semantics` does not check cleanly) FAILED; `0`.

<!-- patch t2-tests -->
````diff
diff --git a/Cargo.lock b/Cargo.lock
index 79147afd..df281904 100644
--- a/Cargo.lock
+++ b/Cargo.lock
@@ -980,6 +980,7 @@ dependencies = [
  "nova-parser",
  "nova-pm",
  "nova-runtime",
+ "regex",
  "semver",
  "serde_json",
  "toml_edit",
diff --git a/crates/nova-cli/Cargo.toml b/crates/nova-cli/Cargo.toml
index eb9dd375..c03795fa 100644
--- a/crates/nova-cli/Cargo.toml
+++ b/crates/nova-cli/Cargo.toml
@@ -78,3 +78,8 @@ base64 = { workspace = true }
 # docs/superpowers/specs/2026-10-14-phase-4-0-foundations-design.md §9.5);
 # already a build dependency, so the lockfile does not change.
 flate2 = { workspace = true }
+# The oracle `std/regex`'s matches are compared with (spec
+# docs/superpowers/specs/2026-12-05-phase-6-4-std-regex-design.md §4, §5),
+# pinned exactly, as nova-index pins ureq, so no update moves it; default
+# features. Already in the lockfile through criterion: no package is added.
+regex = "=1.13.1"
diff --git a/crates/nova-cli/tests/regex_oracle.rs b/crates/nova-cli/tests/regex_oracle.rs
new file mode 100644
index 00000000..4fb9d859
--- /dev/null
+++ b/crates/nova-cli/tests/regex_oracle.rs
@@ -0,0 +1,654 @@
+//! `std/regex` against its oracle, the `regex` crate 1.13.1, a
+//! dev-dependency for this test alone (spec
+//! `docs/superpowers/specs/2026-12-05-phase-6-4-std-regex-design.md` §4,
+//! §5 item 2; the user's R2).
+//!
+//! A splitmix64 generator, the selfhost fuzzer's, on fixed seeds, draws
+//! patterns from the grammar of the spec's §3.2 and ASCII texts to match
+//! them against; on ASCII text the crate's Unicode classes and folding
+//! equal Nova's ASCII ones (R5). The generator never writes a form the two
+//! read differently (a quantifier after a quantifier, `a{ 2}`, `(?x)`,
+//! `(?R)`, `\<`, `[[:alpha:]]`, `[a&&b]`, `\pL`): Nova refuses each of them,
+//! and the crate gives it a meaning. Nor does it write an alternation whose
+//! branches share a first part that can match in more than one way, where
+//! the crate departs from leftmost-first in Perl's order, which Nova keeps
+//! (the user's ruling P1; [`Gen::alternation`] says how). Beside the
+//! corpus: a fixed set of
+//! non-ASCII texts, without `(?i)`, Perl classes or `\b`, where the crate's
+//! byte offsets are turned into characters (R6); invalid patterns, which
+//! both must refuse, compared as "both error", never by message; and a soup
+//! of random ASCII patterns, where Nova must not panic and, where it accepts
+//! one, the crate must too, with the same answers.
+//!
+//! Every case goes into one Nova program, run by `nova run` and, built with
+//! `--target wasm`, under Node (skipped without Node unless
+//! `NOVA_REQUIRE_NODE=1`); each output must equal the crate's, line for
+//! line.
+
+use assert_cmd::Command;
+use std::fmt::Write as _;
+use std::path::{Path, PathBuf};
+
+/// The seeds, each naming the same corpus on every system.
+const SEEDS: [u64; 1] = [0x0006_0004_5EED_0001];
+
+/// Patterns drawn from the grammar per seed, each matched against
+/// [`TEXTS_PER_PATTERN`] texts.
+const PATTERNS: usize = 1000;
+
+/// Texts per pattern of the corpus.
+const TEXTS_PER_PATTERN: usize = 4;
+
+/// Patterns of the soup per seed.
+const SOUP: usize = 400;
+
+/// A backslash, so that no escape spelled with one is written in this file
+/// as a Rust escape by mistake.
+const BS: &str = "\\";
+
+/// splitmix64 (Steele, Lea and Flood, 2014), copied from the selfhost
+/// fuzzer (`tests/selfhost/fuzz.rs`): one `u64` of state, no crate.
+struct SplitMix64(u64);
+
+impl SplitMix64 {
+    fn next_u64(&mut self) -> u64 {
+        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
+        let mut z = self.0;
+        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
+        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
+        z ^ (z >> 31)
+    }
+
+    /// A number in `0..n`; `n` must not be 0.
+    fn below(&mut self, n: usize) -> usize {
+        (self.next_u64() % n as u64) as usize
+    }
+
+    /// `true` once in `n` times, on average.
+    fn one_in(&mut self, n: usize) -> bool {
+        self.below(n) == 0
+    }
+
+    fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
+        &items[self.below(items.len())]
+    }
+}
+
+/// The literal characters of the corpus's patterns and texts (§5 item 2),
+/// `.` and `\n` written as escapes in a pattern.
+const LITERALS: [&str; 11] = ["a", "b", "c", "x", "A", "B", "0", "1", "_", " ", "-"];
+
+/// The characters of the corpus's texts.
+const TEXT_CHARS: [char; 15] = [
+    'a', 'b', 'c', 'x', 'A', 'B', '0', '1', '_', ' ', '-', '.', '\n', 'a', 'b',
+];
+
+/// The generator's state: the seed's stream and the next group name.
+struct Gen {
+    rng: SplitMix64,
+    names: usize,
+}
+
+impl Gen {
+    fn new(seed: u64) -> Self {
+        Self {
+            rng: SplitMix64(seed),
+            names: 0,
+        }
+    }
+
+    /// A pattern: an alternation at depth 0, groups nested at most 4 deep.
+    fn pattern(&mut self) -> String {
+        self.names = 0;
+        self.alternation(0)
+    }
+
+    /// One to three branches. Of two or more, one at least is plain
+    /// ([`Gen::concat`]): the last is drawn again until one is (P1).
+    ///
+    /// The crate's `Hir::alternation` factors a prefix common to every
+    /// branch out of the alternation (regex-syntax `src/hir/mod.rs:3027`,
+    /// `lift_common_prefix`), reading `a?ab|a?bc` as `a?(?:ab|bc)`, which
+    /// tries the prefix's ways with both branches before its next way: where
+    /// the prefix holds an item that can match in more than one way, the
+    /// crate's priorities are not Perl's, which Nova keeps (`a?ab|a?bc` on
+    /// `abc`: the crate 0..3, Nova 0..2). The prefix is common to a plain
+    /// branch, so each of its items matches in one way, or the plain branch
+    /// is empty or a single item, which the crate lifts nothing from; either
+    /// way the two agree.
+    fn alternation(&mut self, depth: usize) -> String {
+        let n = if self.rng.one_in(4) {
+            2 + self.rng.below(2)
+        } else {
+            1
+        };
+        let mut branches: Vec<(String, bool)> = (0..n).map(|_| self.concat(depth)).collect();
+        while n > 1 && !branches.iter().any(|(_, plain)| *plain) {
+            branches[n - 1] = self.concat(depth);
+        }
+        let branches: Vec<String> = branches.into_iter().map(|(b, _)| b).collect();
+        branches.join("|")
+    }
+
+    /// A concatenation, and whether it is plain: empty, or of pieces that
+    /// are each plain ([`Gen::piece`]).
+    fn concat(&mut self, depth: usize) -> (String, bool) {
+        let n = self.rng.below(4) + usize::from(depth == 0);
+        let mut out = String::new();
+        let mut plain = true;
+        for _ in 0..n {
+            let (piece, p) = self.piece(depth);
+            out.push_str(&piece);
+            plain &= p;
+        }
+        (out, plain)
+    }
+
+    /// An atom, a quantifier after it a third of the time, or a flag group,
+    /// which takes none; and whether it is plain, matching in one way: a
+    /// flag group, or an atom without a quantifier that is not a group
+    /// without a capture ([`Gen::atom`]).
+    fn piece(&mut self, depth: usize) -> (String, bool) {
+        if self.rng.one_in(14) {
+            return (format!("(?{})", self.flags()), true);
+        }
+        let (atom, plain) = self.atom(depth);
+        if self.rng.one_in(3) {
+            (format!("{atom}{}", self.quantifier()), false)
+        } else {
+            (atom, plain)
+        }
+    }
+
+    /// An atom, and whether it is plain: a literal, `.`, a class, a Perl
+    /// class, an anchor or an escape, each matching one character or none in
+    /// one way, or a group that captures, which no other branch's item ever
+    /// equals (its number is its own); not a group without a capture, whose
+    /// inside the crate reads as items of the concatenation, or as an
+    /// alternation.
+    fn atom(&mut self, depth: usize) -> (String, bool) {
+        let kinds = if depth < 4 { 13 } else { 10 };
+        match self.rng.below(kinds) {
+            0..=3 => (self.rng.pick(&LITERALS).to_string(), true),
+            4 => (".".to_string(), true),
+            5 => (self.class(), true),
+            6 => (self.perl().to_string(), true),
+            7 => (
+                self.rng
+                    .pick(&["^", "$", "\\A", "\\z", "\\b", "\\B"])
+                    .to_string(),
+                true,
+            ),
+            8 | 9 => (self.escape(), true),
+            _ => self.group(depth + 1),
+        }
+    }
+
+    fn perl(&mut self) -> &'static str {
+        self.rng.pick(&["\\d", "\\D", "\\w", "\\W", "\\s", "\\S"])
+    }
+
+    fn escape(&mut self) -> String {
+        let forms = [
+            ".", "n", "t", "*", "+", "?", "(", ")", "[", "]", "{", "}", "|", "^", "$", "\\", "-",
+            "#", " ", "&", "~", "x61", "x{62}", "x41",
+        ];
+        format!("{BS}{}", self.rng.pick(&forms))
+    }
+
+    /// A class: never a `[` inside, `&&`, `--` or `~~`, a `-` only first or
+    /// last.
+    fn class(&mut self) -> String {
+        let mut s = String::from("[");
+        if self.rng.one_in(3) {
+            s.push('^');
+        }
+        if self.rng.one_in(8) {
+            s.push('-');
+        } else if self.rng.one_in(12) {
+            s.push(']');
+        }
+        let n = 1 + self.rng.below(3);
+        for _ in 0..n {
+            match self.rng.below(6) {
+                0 | 1 => s.push_str(
+                    self.rng
+                        .pick(&["a", "b", "c", "x", "A", "B", "0", "1", "_", " ", ".", "^"]),
+                ),
+                2 => s.push_str(self.rng.pick(&["a-c", "a-x", "A-B", "0-1", "b-x", "A-c"])),
+                3 => s.push_str(self.perl()),
+                _ => {
+                    let e = self.rng.pick(&["n", "-", "]", "[", "^", "\\", "x61"]);
+                    s.push_str(BS);
+                    s.push_str(e);
+                }
+            }
+        }
+        if self.rng.one_in(8) {
+            s.push('-');
+        }
+        s.push(']');
+        s
+    }
+
+    /// A group, and whether it captures.
+    fn group(&mut self, depth: usize) -> (String, bool) {
+        let inside = self.alternation(depth);
+        match self.rng.below(6) {
+            0 | 1 => (format!("({inside})"), true),
+            2 => (format!("(?:{inside})"), false),
+            3 => {
+                self.names += 1;
+                (format!("(?P<n{}>{inside})", self.names), true)
+            }
+            4 => {
+                self.names += 1;
+                (format!("(?<n{}>{inside})", self.names), true)
+            }
+            _ => (format!("(?{}:{inside})", self.flags()), false),
+        }
+    }
+
+    /// Flags to set and to clear, each once, never a dangling `-`.
+    fn flags(&mut self) -> String {
+        let mut on = String::new();
+        let mut off = String::new();
+        for f in ['i', 'm', 's'] {
+            match self.rng.below(3) {
+                0 => on.push(f),
+                1 => off.push(f),
+                _ => {}
+            }
+        }
+        if on.is_empty() && off.is_empty() {
+            on.push('i');
+        }
+        if off.is_empty() {
+            on
+        } else {
+            format!("{on}-{off}")
+        }
+    }
+
+    /// A quantifier, its counts at most 3, lazy a third of the time.
+    fn quantifier(&mut self) -> String {
+        let n = self.rng.below(4);
+        let m = n + self.rng.below(4 - n);
+        let q = match self.rng.below(6) {
+            0 => "*".to_string(),
+            1 => "+".to_string(),
+            2 => "?".to_string(),
+            3 => format!("{{{n}}}"),
+            4 => format!("{{{n},}}"),
+            _ => format!("{{{n},{m}}}"),
+        };
+        if self.rng.one_in(3) {
+            format!("{q}?")
+        } else {
+            q
+        }
+    }
+
+    /// An ASCII text of 0 to 12 characters.
+    fn text(&mut self) -> String {
+        let n = self.rng.below(13);
+        (0..n).map(|_| *self.rng.pick(&TEXT_CHARS)).collect()
+    }
+
+    /// A pattern of the soup: 1 to 10 characters, metacharacters among
+    /// them. One that holds a `|` and any of `*`, `+`, `?` and `{` is drawn
+    /// again (P1): without them no item can match in more than one way but
+    /// a group that captures, which no other branch's item equals, so no
+    /// prefix the crate lifts out of an alternation changes its priorities
+    /// ([`Gen::alternation`]).
+    fn soup(&mut self) -> String {
+        loop {
+            let p = self.soup_draw();
+            if !(p.contains('|') && p.contains(['*', '+', '?', '{'])) {
+                return p;
+            }
+        }
+    }
+
+    /// A pattern of the soup, as drawn.
+    fn soup_draw(&mut self) -> String {
+        const SOUP_CHARS: [char; 36] = [
+            'a', 'b', 'x', '(', ')', '[', ']', '{', '}', '|', '*', '+', '?', '.', '^', '$', '\\',
+            '-', ',', ':', '<', '>', '=', '!', 'P', '0', '1', '2', 'i', 's', 'm', 'd', 'w', '#',
+            '&', '~',
+        ];
+        let n = 1 + self.rng.below(10);
+        (0..n).map(|_| *self.rng.pick(&SOUP_CHARS)).collect()
+    }
+}
+
+/// Patterns over non-ASCII texts: no `(?i)`, Perl class or `\b`, where the
+/// crate's Unicode readings differ from Nova's ASCII ones.
+const NON_ASCII_PATTERNS: [&str; 16] = [
+    "é",
+    "中.",
+    ".",
+    "a.b",
+    "[é-ü]+",
+    "[^a]",
+    "x*",
+    "",
+    "😀|中",
+    "(?s).+",
+    "é$",
+    "^.",
+    "[a-zé]{2}",
+    ".{2,3}?",
+    "(?m)^.",
+    "[^é中]+",
+];
+
+/// The non-ASCII texts.
+const NON_ASCII_TEXTS: [&str; 4] = ["aé中😀x", "ééé\n中文", "😀😀b", "xé"];
+
+/// Patterns both must refuse, beside the generated ones made invalid.
+const INVALID: [&str; 16] = [
+    "(a",
+    "a)",
+    "[b-a]",
+    "a{3,2}",
+    "a\\",
+    "(?=a)",
+    "(?!a)",
+    "(?<=a)",
+    "(?<!a)",
+    "\\1",
+    "[a",
+    "*a",
+    "a{",
+    "(?P<n>a)(?P<n>b)",
+    "(?<>a)",
+    "\\x{110000}",
+];
+
+/// The defects that make a generated pattern invalid: a prefix and a
+/// suffix.
+const DEFECTS: [(&str, &str); 7] = [
+    ("(", ""),
+    ("", ")"),
+    ("", "\\"),
+    ("(?=", ")"),
+    ("", "\\1"),
+    ("", "[b-a]"),
+    ("", "x{3,2}"),
+];
+
+/// One case: a tag, a pattern and the texts it is matched against.
+struct Case {
+    tag: String,
+    pattern: String,
+    texts: Vec<String>,
+}
+
+/// Every case of a seed: the corpus, the non-ASCII set, the invalid
+/// patterns, then the soup.
+fn cases(seed: u64) -> (Vec<Case>, Vec<Case>) {
+    let mut g = Gen::new(seed);
+    let mut fixed = Vec::new();
+    for i in 0..PATTERNS {
+        let pattern = g.pattern();
+        let texts = (0..TEXTS_PER_PATTERN).map(|_| g.text()).collect();
+        fixed.push(Case {
+            tag: format!("c{i}"),
+            pattern,
+            texts,
+        });
+    }
+    for (i, p) in NON_ASCII_PATTERNS.iter().enumerate() {
+        fixed.push(Case {
+            tag: format!("u{i}"),
+            pattern: (*p).to_string(),
+            texts: NON_ASCII_TEXTS.iter().map(|t| (*t).to_string()).collect(),
+        });
+    }
+    for (i, p) in INVALID.iter().enumerate() {
+        fixed.push(Case {
+            tag: format!("e{i}"),
+            pattern: (*p).to_string(),
+            texts: vec![String::new()],
+        });
+    }
+    for i in 0..DEFECTS.len() * 4 {
+        let (before, after) = DEFECTS[i % DEFECTS.len()];
+        let pattern = format!("{before}{}{after}", g.pattern());
+        fixed.push(Case {
+            tag: format!("d{i}"),
+            pattern,
+            texts: vec![String::new()],
+        });
+    }
+    let mut soup = Vec::new();
+    for i in 0..SOUP {
+        let pattern = g.soup();
+        let texts = (0..2).map(|_| g.text()).collect();
+        soup.push(Case {
+            tag: format!("s{i}"),
+            pattern,
+            texts,
+        });
+    }
+    (fixed, soup)
+}
+
+/// `s` as a Nova string literal: `\\`, `\"`, `\n`, `\t`, `\r`, and `$` as
+/// its scalar value's escape, since a normal string reads `${`.
+fn nova_string(s: &str) -> String {
+    let mut out = String::from("\"");
+    for c in s.chars() {
+        match c {
+            '\\' => out.push_str("\\\\"),
+            '"' => out.push_str("\\\""),
+            '\n' => out.push_str("\\n"),
+            '\t' => out.push_str("\\t"),
+            '\r' => out.push_str("\\r"),
+            '$' => {
+                out.push_str(BS);
+                out.push_str("u{24}");
+            }
+            c => out.push(c),
+        }
+    }
+    out.push('"');
+    out
+}
+
+/// The Nova program that runs every case, a function per hundred cases.
+fn program(cases: &[&Case]) -> String {
+    let mut s = String::from(
+        "// Generated by crates/nova-cli/tests/regex_oracle.rs.\n\
+         import regex::{Regex}\n\
+         \n\
+         fn run(tag: String, p: String, ts: [String]) {\n\
+         \x20   match Regex::new(p) {\n\
+         \x20       Err(_) => println(\"${tag} err\")\n\
+         \x20       Ok(re) => {\n\
+         \x20           for j in 0..ts.len() {\n\
+         \x20               let t = ts[j]\n\
+         \x20               let f = match re.find(t) {\n\
+         \x20                   Some(m) => {\n\
+         \x20                       let same = if m.text() == t.slice(m.start(), m.end()) { \"\" } else { \"!\" }\n\
+         \x20                       \"${m.start()}..${m.end()}${same}\"\n\
+         \x20                   }\n\
+         \x20                   None => \"-\"\n\
+         \x20               }\n\
+         \x20               println(\"${tag}.${j} ${re.is_match(t)} ${f}\")\n\
+         \x20           }\n\
+         \x20       }\n\
+         \x20   }\n\
+         }\n",
+    );
+    let chunks: Vec<&[&Case]> = cases.chunks(100).collect();
+    for (k, chunk) in chunks.iter().enumerate() {
+        let _ = writeln!(s, "\nfn part{k}() {{");
+        for c in chunk.iter() {
+            let texts: Vec<String> = c.texts.iter().map(|t| nova_string(t)).collect();
+            let _ = writeln!(
+                s,
+                "    run(\"{}\", {}, [{}])",
+                c.tag,
+                nova_string(&c.pattern),
+                texts.join(", ")
+            );
+        }
+        s.push_str("}\n");
+    }
+    s.push_str("\nfn main() {\n");
+    for k in 0..chunks.len() {
+        let _ = writeln!(s, "    part{k}()");
+    }
+    s.push_str("}\n");
+    s
+}
+
+/// The character index of byte `b` of `t`.
+fn chars(t: &str, b: usize) -> usize {
+    t[..b].chars().count()
+}
+
+/// The crate's lines for `case`, as the program prints Nova's.
+fn expected(case: &Case) -> Vec<String> {
+    let re = match regex::Regex::new(&case.pattern) {
+        Ok(re) => re,
+        Err(_) => return vec![format!("{} err", case.tag)],
+    };
+    let mut lines = Vec::new();
+    for (j, t) in case.texts.iter().enumerate() {
+        let f = match re.find(t) {
+            Some(m) => format!("{}..{}", chars(t, m.start()), chars(t, m.end())),
+            None => "-".to_string(),
+        };
+        lines.push(format!("{}.{j} {} {f}", case.tag, re.is_match(t)));
+    }
+    lines
+}
+
+/// A fresh directory under the system's temporary one.
+fn fresh(name: &str) -> PathBuf {
+    let dir = std::env::temp_dir().join(name);
+    let _ = std::fs::remove_dir_all(&dir);
+    std::fs::create_dir_all(&dir).expect("create the test directory");
+    dir
+}
+
+/// `nova ARGS` in `dir`, with a fresh `NOVA_HOME` beside it; its stdout.
+fn nova_in(dir: &Path, args: &[&str]) -> String {
+    let home = dir.with_file_name(format!(
+        "{}-home",
+        dir.file_name().expect("a name").to_string_lossy()
+    ));
+    let _ = std::fs::remove_dir_all(&home);
+    let out = Command::cargo_bin("nova")
+        .expect("nova builds")
+        .current_dir(dir)
+        .env("NOVA_HOME", &home)
+        .env("NO_COLOR", "1")
+        .env("RUST_BACKTRACE", "0")
+        .args(args)
+        .assert()
+        .success()
+        .get_output()
+        .stdout
+        .clone();
+    String::from_utf8(out)
+        .expect("UTF-8 output")
+        .replace("\r\n", "\n")
+}
+
+/// `node`, or `None` when it is not on `PATH`; under `NOVA_REQUIRE_NODE=1`,
+/// as in CI, a missing `node` fails instead (as `wasm_tests.rs` does).
+fn node() -> Option<std::process::Command> {
+    let found = std::process::Command::new("node")
+        .arg("--version")
+        .output()
+        .map(|o| o.status.success())
+        .unwrap_or(false);
+    if found {
+        return Some(std::process::Command::new("node"));
+    }
+    assert_ne!(
+        std::env::var("NOVA_REQUIRE_NODE").as_deref(),
+        Ok("1"),
+        "NOVA_REQUIRE_NODE=1, but `node` is not on PATH"
+    );
+    eprintln!("skipped: `node` is not on PATH");
+    None
+}
+
+/// Nova's lines, by the tag of the case that printed them.
+fn by_tag(got: &str) -> std::collections::HashMap<String, Vec<String>> {
+    let mut map: std::collections::HashMap<String, Vec<String>> = std::collections::HashMap::new();
+    for line in got.lines() {
+        let head = line.split(' ').next().unwrap_or("");
+        let tag = head.split('.').next().unwrap_or("").to_string();
+        map.entry(tag).or_default().push(line.to_string());
+    }
+    map
+}
+
+/// Compares Nova's output with the crate's: every fixed case's lines
+/// whole, and each soup case's where Nova accepted the pattern (a pattern
+/// the crate refuses Nova must refuse too). Returns the disagreements.
+fn compare(got: &str, fixed: &[Case], soup: &[Case]) -> Vec<String> {
+    let map = by_tag(got);
+    let mut bad = Vec::new();
+    for case in fixed.iter().chain(soup.iter()) {
+        let want = expected(case);
+        let have = map.get(&case.tag).cloned().unwrap_or_default();
+        let refused = have.len() == 1 && have[0] == format!("{} err", case.tag);
+        // The soup allows Nova to refuse what the crate accepts: Nova's
+        // syntax is a subset of the crate's.
+        if case.tag.starts_with('s') && refused {
+            continue;
+        }
+        if have != want {
+            bad.push(format!(
+                "{}: /{}/ on {:?}\n  nova:  {:?}\n  crate: {:?}",
+                case.tag, case.pattern, case.texts, have, want
+            ));
+        }
+    }
+    bad
+}
+
+/// The corpus of each seed, under `nova run` and on WASM under Node: every
+/// answer the crate's.
+#[test]
+fn std_regex_agrees_with_the_regex_crate() {
+    for seed in SEEDS {
+        let (fixed, soup) = cases(seed);
+        let all: Vec<&Case> = fixed.iter().chain(soup.iter()).collect();
+        let dir = fresh(&format!("nova-regex-oracle-{seed}"));
+        std::fs::write(dir.join("main.nova"), program(&all)).expect("write the program");
+        let native = nova_in(&dir, &["run", "main.nova"]);
+        let bad = compare(&native, &fixed, &soup);
+        assert!(
+            bad.is_empty(),
+            "seed {seed}: {} disagreements natively:\n{}",
+            bad.len(),
+            bad.join("\n")
+        );
+        if let Some(mut node) = node() {
+            nova_in(
+                &dir,
+                &["build", "--target", "wasm", "main.nova", "-o", "dist"],
+            );
+            let out = node
+                .arg(dir.join("dist").join("app.js"))
+                .output()
+                .expect("node runs");
+            assert!(out.status.success(), "node failed: {out:?}");
+            let wasm = String::from_utf8(out.stdout)
+                .expect("UTF-8 output")
+                .replace("\r\n", "\n");
+            assert_eq!(
+                wasm, native,
+                "seed {seed}: WASM's output differs from native's"
+            );
+        }
+    }
+}
diff --git a/crates/nova-cli/tests/run_tests.rs b/crates/nova-cli/tests/run_tests.rs
index 525e3dc5..8cb453d8 100644
--- a/crates/nova-cli/tests/run_tests.rs
+++ b/crates/nova-cli/tests/run_tests.rs
@@ -13050,6 +13050,22 @@ fn regex_errors_runs() {
     golden_three_ways("regex_errors", false);
 }
 
+/// `std/regex`'s syntax (6.4 spec §3.2): every form the grammar accepts,
+/// with `is_match` and `find` on a text it matches in, also under GC stress.
+#[test]
+fn regex_syntax_runs() {
+    golden_three_ways("regex_syntax", true);
+}
+
+/// `std/regex`'s semantics (6.4 spec §3.3): leftmost-first, greedy and lazy,
+/// `$` with and without `m`, ASCII `(?i)`, `\w` and `\b`, `.` and `s`,
+/// offsets in characters, flags across `|`, and Rust's shapes for an operand
+/// that can match the empty text.
+#[test]
+fn regex_semantics_runs() {
+    golden_three_ways("regex_semantics", false);
+}
+
 /// `iter` and `slice` on arrays, and `Vec`'s `to_array`, `from_array`, `at`
 /// and `last` (5.0 spec §5.5), also under GC stress.
 #[test]
diff --git a/crates/nova-cli/tests/snapshots/stability__std_regex.snap b/crates/nova-cli/tests/snapshots/stability__std_regex.snap
index ff404624..798f55b8 100644
--- a/crates/nova-cli/tests/snapshots/stability__std_regex.snap
+++ b/crates/nova-cli/tests/snapshots/stability__std_regex.snap
@@ -2,11 +2,19 @@
 source: crates/nova-cli/tests/stability.rs
 description: "std::regex"
 ---
+pub record Match
+  (private fields)
+  impl Match
+    pub fn end(self) -> Int
+    pub fn start(self) -> Int
+    pub fn text(self) -> String
 pub record Regex
   (private fields)
   impl Regex
     pub fn as_str(self) -> String
     pub fn escape(text: String) -> String
+    pub fn find(self, text: String) -> Option<Match>
+    pub fn is_match(self, text: String) -> Bool
     pub fn new(pattern: String) -> Result<Regex, RegexError>
 pub record RegexError
   pub message: String
diff --git a/crates/nova-cli/tests/wasm_tests.rs b/crates/nova-cli/tests/wasm_tests.rs
index 283e13de..309b6511 100644
--- a/crates/nova-cli/tests/wasm_tests.rs
+++ b/crates/nova-cli/tests/wasm_tests.rs
@@ -2171,6 +2171,8 @@ mod gate {
         float_remainder,
         // `std/regex` (6.4): Nova over existing MIR, so WASM needs nothing.
         regex_errors,
+        regex_semantics,
+        regex_syntax,
     );
 
     /// The programs a test of their own in this module checks, by its name.
diff --git a/crates/nova-driver/tests/index_complete.rs b/crates/nova-driver/tests/index_complete.rs
index 51aa22de..bfbece53 100644
--- a/crates/nova-driver/tests/index_complete.rs
+++ b/crates/nova-driver/tests/index_complete.rs
@@ -255,8 +255,8 @@ fn every_name_in_the_corpora_is_indexed() {
     // 173 after `ordered_map`; 175 after `process_run` and `process_env`;
     // 186 after 6.3 added `extern_libm`, 187 after `float_remainder`, 188
     // after `std_bodies_keep_their_impls`; 189 after 6.4 added
-    // `regex_errors`.
-    assert_eq!(programs.len(), 189, "{programs:#?}");
+    // `regex_errors`, 191 after `regex_syntax` and `regex_semantics`.
+    assert_eq!(programs.len(), 191, "{programs:#?}");
     let mut files = 0;
     let mut failures: Vec<String> = Vec::new();
     for (k, path) in programs.iter().enumerate() {
@@ -289,8 +289,8 @@ fn every_name_in_the_corpora_is_indexed() {
     // native std's 22, `std/ui/ssr` among them; 220 after 6.3 added
     // `extern_libm`, 221 after `float_remainder`, 222 after
     // `std_bodies_keep_their_impls`; 223 after 6.4's `std/regex`, 224 after
-    // `regex_errors`.
-    assert_eq!(files, 224);
+    // `regex_errors`, 226 after `regex_syntax` and `regex_semantics`.
+    assert_eq!(files, 226);
     failures.sort();
     failures.dedup();
     assert!(
diff --git a/tests/runtime/regex_errors.nova b/tests/runtime/regex_errors.nova
index 3372fbc1..d0696992 100644
--- a/tests/runtime/regex_errors.nova
+++ b/tests/runtime/regex_errors.nova
@@ -3,9 +3,8 @@
 // each pattern of each row of the table, with `Regex::new`'s `message` and
 // `at`, the index in characters of the character the table names; three
 // after a non-ASCII prefix, so that `at` is seen to count characters, not
-// bytes; then forms the grammar accepts, each `Ok` and its `as_str` the
-// pattern as given. The table's last row, a program past the size cap, is
-// the compiler's (commit 4). Each pattern is printed between slashes.
+// bytes; and 128 nested groups, accepted. `regex_syntax` holds the forms
+// the grammar accepts. Each pattern is printed between slashes.
 
 import regex::{Regex}
 
@@ -16,13 +15,6 @@ fn refused(p: String) {
     }
 }
 
-fn accepted(p: String) {
-    match Regex::new(p) {
-        Ok(re) => println("/${re.as_str()}/ => ok")
-        Err(e) => println("/${p}/ => ${e.message} at ${e.at}")
-    }
-}
-
 fn main() {
     // Groups.
     refused(r"a)")
@@ -118,48 +110,17 @@ fn main() {
         Ok(_) => println("129 nested ( => accepted")
         Err(e) => println("129 nested ( => ${e.message} at ${e.at}")
     }
+    // A program past the size cap: `at` is where the smallest part past
+    // it starts.
+    refused(r"x(?:a{1000}){11}")
+    refused(r"a|b(?:(?:a{100}){101})")
     // After non-ASCII characters, `at` counts characters.
     let astral = string_from_chars([char_from_int(0x1F600).unwrap()])
     refused(r"é中)")
     refused("é中" + astral + r"[b-a]")
     refused(r"日本(?=x)")
 
-    // Accepted.
-    accepted("")
-    accepted(r"a")
-    accepted(r"a b#c")
-    accepted(r"]}")
-    accepted(r"é中")
-    accepted(r".")
-    accepted(r"a|b")
-    accepted(r"a|")
-    accepted(r"|a")
-    accepted(r"|")
-    accepted(r"\a\f\t\n\r\v")
-    accepted(r"\x7F\x00")
-    accepted(r"\x{10FFFF}\x{0}\x{00000041}")
-    accepted(r"\.\\\ \#\-\&\~\+\*\?\(\)\|\[\]\{\}\^\$\/\!\%\'\,\:\;\=\@\_\`")
-    accepted(r#"\""#)
-    accepted(r"\d\D\w\W\s\S")
-    accepted(r"^$\A\z\b\B")
-    accepted(r"^*")
-    accepted(r"\b+")
-    accepted(r"\b{5}")
-    accepted(r"a*a+a?")
-    accepted(r"a*?a+?a??")
-    accepted(r"a{0}a{1}a{3}a{0,}a{2,}a{1,3}a{1000}a{0,1000}a{01}")
-    accepted(r"a{2}?a{2,}?a{2,3}?")
-    accepted(r"(a)(?:a)(?P<name>a)(?<_a1>a)")
-    accepted(r"(a)*(?:a)+(?<n>a){2}")
-    accepted(r"()(|)(?:)")
-    accepted(r"(?i)a(?-i)a(?i:a)(?i-s:a)(?ims)(?i-ms:a)(?s-i:.)")
-    accepted(r"a(?i)b|c")
-    accepted(r"[a][abc][^a][a-z][a-zA-Z0-9_]")
-    accepted(r"[]a][^]a][-a][a-][--a][^-a]")
-    accepted(r"[a\-z][\d_][\D\W\S][\x41-\x5A][\n\t]")
-    accepted(r"[.$^(){}|*+?][a&b~c][a-b-c][\]][\[]")
-    accepted(r"[\x00-\x{10FFFF}][^\x00-\x{10FFFF}]")
-    accepted(r"(?i)[^a]")
+    // 128 nested groups are accepted.
     let ok128 = "(".repeat(128) + "a" + ")".repeat(128)
     match Regex::new(ok128) {
         Ok(_) => println("128 nested ( => ok")
diff --git a/tests/runtime/regex_errors.stdout b/tests/runtime/regex_errors.stdout
index c555e957..9cc47fe6 100644
--- a/tests/runtime/regex_errors.stdout
+++ b/tests/runtime/regex_errors.stdout
@@ -103,42 +103,9 @@
 /(?<a/ => unclosed capture group name at 2
 /(?<a>x)(?<a>y)/ => duplicate capture group name at 10
 129 nested ( => groups nest too deeply: the limit is 128 at 128
+/x(?:a{1000}){11}/ => the pattern is too large: it compiles to more than 10,000 instructions at 1
+/a|b(?:(?:a{100}){101})/ => the pattern is too large: it compiles to more than 10,000 instructions at 6
 /é中)/ => unopened group at 2
 /é中😀[b-a]/ => invalid character class range, the start must be <= the end at 4
 /日本(?=x)/ => look-around, including look-ahead and look-behind, is not supported at 2
-// => ok
-/a/ => ok
-/a b#c/ => ok
-/]}/ => ok
-/é中/ => ok
-/./ => ok
-/a|b/ => ok
-/a|/ => ok
-/|a/ => ok
-/|/ => ok
-/\a\f\t\n\r\v/ => ok
-/\x7F\x00/ => ok
-/\x{10FFFF}\x{0}\x{00000041}/ => ok
-/\.\\\ \#\-\&\~\+\*\?\(\)\|\[\]\{\}\^\$\/\!\%\'\,\:\;\=\@\_\`/ => ok
-/\"/ => ok
-/\d\D\w\W\s\S/ => ok
-/^$\A\z\b\B/ => ok
-/^*/ => ok
-/\b+/ => ok
-/\b{5}/ => ok
-/a*a+a?/ => ok
-/a*?a+?a??/ => ok
-/a{0}a{1}a{3}a{0,}a{2,}a{1,3}a{1000}a{0,1000}a{01}/ => ok
-/a{2}?a{2,}?a{2,3}?/ => ok
-/(a)(?:a)(?P<name>a)(?<_a1>a)/ => ok
-/(a)*(?:a)+(?<n>a){2}/ => ok
-/()(|)(?:)/ => ok
-/(?i)a(?-i)a(?i:a)(?i-s:a)(?ims)(?i-ms:a)(?s-i:.)/ => ok
-/a(?i)b|c/ => ok
-/[a][abc][^a][a-z][a-zA-Z0-9_]/ => ok
-/[]a][^]a][-a][a-][--a][^-a]/ => ok
-/[a\-z][\d_][\D\W\S][\x41-\x5A][\n\t]/ => ok
-/[.$^(){}|*+?][a&b~c][a-b-c][\]][\[]/ => ok
-/[\x00-\x{10FFFF}][^\x00-\x{10FFFF}]/ => ok
-/(?i)[^a]/ => ok
 128 nested ( => ok
diff --git a/tests/runtime/regex_semantics.nova b/tests/runtime/regex_semantics.nova
new file mode 100644
index 00000000..56ce2916
--- /dev/null
+++ b/tests/runtime/regex_semantics.nova
@@ -0,0 +1,125 @@
+// std/regex's semantics (6.4, spec
+// docs/superpowers/specs/2026-12-05-phase-6-4-std-regex-design.md §3.3):
+// leftmost-first, greedy and lazy, `$` with and without `m` before a final
+// `\n`, ASCII `(?i)`, `\w` and `\b` (R5), `.` and `s`, offsets in
+// characters (R6), flags across `|`, and Rust's shapes where an operand can
+// match the empty text. Each line prints the pattern between slashes, the
+// text, whether it matches, and the first match's offsets in characters and
+// its text; a character outside printable ASCII prints as `\u{hex}`. Where
+// Nova departs from Rust's crate (R5), the line says so.
+
+import regex::{Regex}
+
+// `s` with `\`, `"` and each control character escaped, so every line stays
+// one line.
+fn esc(s: String) -> String {
+    let mut out = ""
+    for c in s.chars() {
+        let v = c.to_int()
+        if c == '\\' {
+            out = out + "\\\\"
+        } else if c == '"' {
+            out = out + "\\\""
+        } else if v < 32 || v == 127 {
+            out = out + "\\u{" + hex(v) + "}"
+        } else {
+            out = out + string_from_chars([c])
+        }
+    }
+    out
+}
+
+fn hex(v: Int) -> String {
+    let digits = "0123456789abcdef".chars()
+    if v < 16 { return string_from_chars([digits[v]]) }
+    hex(v / 16) + string_from_chars([digits[v % 16]])
+}
+
+fn show(p: String, t: String) {
+    match Regex::new(p) {
+        Err(e) => println("/${esc(p)}/ refused: ${e.message} at ${e.at}")
+        Ok(re) => {
+            let found = match re.find(t) {
+                Some(m) => "${m.start()}..${m.end()} \"${esc(m.text())}\""
+                None => "none"
+            }
+            println("/${esc(p)}/ \"${esc(t)}\": ${re.is_match(t)}, ${found}")
+        }
+    }
+}
+
+fn main() {
+    println("-- leftmost-first")
+    show(r"a|ab", "ab")
+    show(r"ab|a", "ab")
+    show(r"(?:a|ab)(?:c|bcd)", "abcd")
+    show(r"b+", "abbb")
+    show(r"x*", "ab")
+    show(r"a+b|b", "cab")
+    println("-- greedy and lazy")
+    show(r"a+", "aaa")
+    show(r"a+?", "aaa")
+    show(r"a{2,4}?", "aaaaa")
+    show(r"a*?b", "aab")
+    show(r"<.+>", "<a><b>")
+    show(r"<.+?>", "<a><b>")
+    show(r"(?:a?){3}", "aa")
+    println("-- $ and ^, with and without m")
+    show(r"a$", "a\n")
+    show(r"(?m)a$", "a\n")
+    show(r"$", "a\n")
+    show(r"(?m)$", "a\n")
+    show(r"^a", "x\na")
+    show(r"(?m)^a", "x\na")
+    show(r"(?m)\Aa", "x\na")
+    show(r"(?m)a\z", "a\nx")
+    println("-- (?i), ASCII")
+    show(r"(?i)a", "bA")
+    show(r"(?i)[^a]", "A")
+    show(r"(?i)[^a]", "Ab")
+    // Rust's crate matches each of these three; Nova's (?i) folds A-Z and
+    // a-z only (R5).
+    show(r"(?i)é", "É")
+    show(r"(?i)k", "\u{212a}")
+    show(r"(?i)s", "\u{17f}")
+    println("-- \\w, \\d, \\s and \\b, ASCII")
+    // Rust's crate reads `é` as a word character, so its \w matches it and
+    // its a\b fails before it, and its \d and \s take U+0663 and U+00A0.
+    // Nova's \w is [0-9A-Za-z_], its \d [0-9], its \s [\t\n\v\f\r ] (R5).
+    show(r"\w", "é")
+    show(r"\w+", "éa_1é")
+    show(r"\b", "é")
+    show(r"a\b", "aé")
+    show(r"\d", "\u{663}1")
+    show(r"\s", "\u{a0} ")
+    println("-- . and s")
+    show(r".", "\n")
+    show(r"(?s).", "\n")
+    show(r"a.c", "a\nc")
+    show(r".+", "ab\ncd")
+    println("-- offsets in characters")
+    show(r"中+", "a中中b")
+    show(r".", "😀x")
+    show(r"x", "é😀x")
+    show(r"é", "aé")
+    show(r"😀.", "a😀b")
+    show(r"$", "é中😀")
+    println("-- flags across |")
+    show(r"a(?i)b|c", "C")
+    show(r"a(?i)b|c", "aB")
+    show(r"(?i:a)b", "AB")
+    show(r"(?i)a(?-i:b)|c", "AB")
+    println("-- an operand that can match the empty text")
+    show(r"(?:|a)*", "aaa")
+    show(r"(?:|a)+", "aaa")
+    show(r"(?:a|)*", "aaa")
+    show(r"(?:a*)*b", "aab")
+    show(r"(?:a?)+?b", "aab")
+    show(r"(?:\b)*a", "a")
+    println("-- empty patterns and texts")
+    show(r"", "")
+    show(r"", "abc")
+    show(r"x*", "")
+    show(r"a", "")
+    show(r"(a+)+$", "aaaaaaaaaaaaaaaaaaaaaaaaaaaaab")
+}
diff --git a/tests/runtime/regex_semantics.stdout b/tests/runtime/regex_semantics.stdout
new file mode 100644
index 00000000..e57b7bc1
--- /dev/null
+++ b/tests/runtime/regex_semantics.stdout
@@ -0,0 +1,68 @@
+-- leftmost-first
+/a|ab/ "ab": true, 0..1 "a"
+/ab|a/ "ab": true, 0..2 "ab"
+/(?:a|ab)(?:c|bcd)/ "abcd": true, 0..4 "abcd"
+/b+/ "abbb": true, 1..4 "bbb"
+/x*/ "ab": true, 0..0 ""
+/a+b|b/ "cab": true, 1..3 "ab"
+-- greedy and lazy
+/a+/ "aaa": true, 0..3 "aaa"
+/a+?/ "aaa": true, 0..1 "a"
+/a{2,4}?/ "aaaaa": true, 0..2 "aa"
+/a*?b/ "aab": true, 0..3 "aab"
+/<.+>/ "<a><b>": true, 0..6 "<a><b>"
+/<.+?>/ "<a><b>": true, 0..3 "<a>"
+/(?:a?){3}/ "aa": true, 0..2 "aa"
+-- $ and ^, with and without m
+/a$/ "a\u{a}": false, none
+/(?m)a$/ "a\u{a}": true, 0..1 "a"
+/$/ "a\u{a}": true, 2..2 ""
+/(?m)$/ "a\u{a}": true, 1..1 ""
+/^a/ "x\u{a}a": false, none
+/(?m)^a/ "x\u{a}a": true, 2..3 "a"
+/(?m)\\Aa/ "x\u{a}a": false, none
+/(?m)a\\z/ "a\u{a}x": false, none
+-- (?i), ASCII
+/(?i)a/ "bA": true, 1..2 "A"
+/(?i)[^a]/ "A": false, none
+/(?i)[^a]/ "Ab": true, 1..2 "b"
+/(?i)é/ "É": false, none
+/(?i)k/ "K": false, none
+/(?i)s/ "ſ": false, none
+-- \w, \d, \s and \b, ASCII
+/\\w/ "é": false, none
+/\\w+/ "éa_1é": true, 1..4 "a_1"
+/\\b/ "é": false, none
+/a\\b/ "aé": true, 0..1 "a"
+/\\d/ "٣1": true, 1..2 "1"
+/\\s/ "  ": true, 1..2 " "
+-- . and s
+/./ "\u{a}": false, none
+/(?s)./ "\u{a}": true, 0..1 "\u{a}"
+/a.c/ "a\u{a}c": false, none
+/.+/ "ab\u{a}cd": true, 0..2 "ab"
+-- offsets in characters
+/中+/ "a中中b": true, 1..3 "中中"
+/./ "😀x": true, 0..1 "😀"
+/x/ "é😀x": true, 2..3 "x"
+/é/ "aé": true, 1..2 "é"
+/😀./ "a😀b": true, 1..3 "😀b"
+/$/ "é中😀": true, 3..3 ""
+-- flags across |
+/a(?i)b|c/ "C": true, 0..1 "C"
+/a(?i)b|c/ "aB": true, 0..2 "aB"
+/(?i:a)b/ "AB": false, none
+/(?i)a(?-i:b)|c/ "AB": false, none
+-- an operand that can match the empty text
+/(?:|a)*/ "aaa": true, 0..0 ""
+/(?:|a)+/ "aaa": true, 0..0 ""
+/(?:a|)*/ "aaa": true, 0..3 "aaa"
+/(?:a*)*b/ "aab": true, 0..3 "aab"
+/(?:a?)+?b/ "aab": true, 0..3 "aab"
+/(?:\\b)*a/ "a": true, 0..1 "a"
+-- empty patterns and texts
+// "": true, 0..0 ""
+// "abc": true, 0..0 ""
+/x*/ "": true, 0..0 ""
+/a/ "": false, none
+/(a+)+$/ "aaaaaaaaaaaaaaaaaaaaaaaaaaaaab": false, none
diff --git a/tests/runtime/regex_syntax.nova b/tests/runtime/regex_syntax.nova
new file mode 100644
index 00000000..3580eb69
--- /dev/null
+++ b/tests/runtime/regex_syntax.nova
@@ -0,0 +1,148 @@
+// std/regex's syntax (6.4, spec
+// docs/superpowers/specs/2026-12-05-phase-6-4-std-regex-design.md §3.2):
+// every form the grammar accepts, one line each, with `is_match` and `find`
+// on a text it matches in. Each line prints the pattern between slashes,
+// the text, whether it matches, and the first match's offsets in characters
+// and its text; a character outside printable ASCII prints as `\u{hex}`.
+
+import regex::{Regex}
+
+// `s` with `\`, `"` and each character outside printable ASCII but a
+// letter of another script escaped, so every line stays one line.
+fn esc(s: String) -> String {
+    let mut out = ""
+    for c in s.chars() {
+        let v = c.to_int()
+        if c == '\\' {
+            out = out + "\\\\"
+        } else if c == '"' {
+            out = out + "\\\""
+        } else if v < 32 || v == 127 {
+            out = out + "\\u{" + hex(v) + "}"
+        } else {
+            out = out + string_from_chars([c])
+        }
+    }
+    out
+}
+
+fn hex(v: Int) -> String {
+    let digits = "0123456789abcdef".chars()
+    if v < 16 { return string_from_chars([digits[v]]) }
+    hex(v / 16) + string_from_chars([digits[v % 16]])
+}
+
+fn show(p: String, t: String) {
+    match Regex::new(p) {
+        Err(e) => println("/${esc(p)}/ refused: ${e.message} at ${e.at}")
+        Ok(re) => {
+            let found = match re.find(t) {
+                Some(m) => "${m.start()}..${m.end()} \"${esc(m.text())}\""
+                None => "none"
+            }
+            println("/${esc(p)}/ \"${esc(t)}\": ${re.is_match(t)}, ${found}")
+        }
+    }
+}
+
+fn main() {
+    // Literals, whitespace and `#` among them; `]` and `}` outside a class.
+    show(r"a", "cab")
+    show(r"a b#c", "xa b#c")
+    show(r"]}", "a]}")
+    show(r"é中😀", "aé中😀")
+    show("\n", "a\nb")
+    // `.`, never `\n` without `s`.
+    show(r".", "\nab")
+    // Alternation, empty branches allowed.
+    show(r"a|b", "cb")
+    show(r"a|", "b")
+    show(r"|a", "a")
+    show(r"|", "x")
+    show(r"", "x")
+    // Escapes.
+    show(r"\a\f\t\n\r\v", "x\u{7}\u{c}\t\n\r\u{b}")
+    show(r"\x7F\x00", "\u{7f}\u{0}")
+    show(r"\x{10FFFF}\x{0}\x{00000041}", "\u{10ffff}\u{0}A")
+    show(r"\x61\x{62}", "ab")
+    show(r"\.\\\ \#\-\&\~\+\*\?\(\)\|\[\]\{\}\^\$", r"a.\ #-&~+*?()|[]{}^$")
+    show(r"\/\!\%\'\,\:\;\=\@\_\`", r"/!%',:;=@_`")
+    show(r#"\""#, r#"a""#)
+    // Perl classes, ASCII.
+    show(r"\d\D\w\W\s\S", "1a_ \tx")
+    show(r"\d+", "ab123c")
+    show(r"\W", "ab-")
+    show(r"\S\s", "a b")
+    // Anchors.
+    show(r"^a", "ab")
+    show(r"b$", "ab")
+    show(r"^$", "")
+    show(r"\Aa", "ab")
+    show(r"b\z", "ab")
+    show(r"\bb", "a b")
+    show(r"a\B", "ab")
+    // A quantifier after an anchor.
+    show(r"^*a", "ba")
+    show(r"\b+a", "a")
+    show(r"\b{5}a", "a")
+    // Quantifiers, greedy and lazy.
+    show(r"ba*", "baaa")
+    show(r"ba+", "baaa")
+    show(r"ba?", "baaa")
+    show(r"ba*?", "baaa")
+    show(r"ba+?", "baaa")
+    show(r"ba??", "baaa")
+    // Counted repetition.
+    show(r"ba{0}", "baaa")
+    show(r"ba{1}", "baaa")
+    show(r"a{3}", "aaaa")
+    show(r"ba{0,}", "baaa")
+    show(r"a{2,}", "aaaa")
+    show(r"a{1,3}", "aaaa")
+    show(r"a{0,1000}", "aaaa")
+    show(r"a{01}", "aa")
+    show(r"a{2}?", "aaaa")
+    show(r"a{2,}?", "aaaa")
+    show(r"a{2,3}?", "aaaa")
+    // Groups: capturing, named either way, not capturing, empty.
+    show(r"(a)(?:b)(?P<name>c)(?<_a1>d)", "xabcd")
+    show(r"(ab)*(?:c)+(?<n>d){2}", "ababcdd")
+    show(r"()(|)(?:)", "x")
+    // Flags: set to the group's end, scoped, set and cleared.
+    show(r"(?i)ab", "xAB")
+    show(r"(?i)a(?-i)a", "AA aA Aa")
+    show(r"(?i:a)b", "Ab AB")
+    show(r"(?i-s:a.)", "A\nAx")
+    show(r"(?ims)^a.", "x\nA\n")
+    show(r"(?i-ms:a)", "A")
+    show(r"(?s-i:.)", "\n")
+    show(r"(?m)^b$", "a\nb\nc")
+    show(r"(?s)a.b", "a\nb")
+    // Classes.
+    show(r"[a]", "ba")
+    show(r"[abc]+", "xcab")
+    show(r"[^a]", "aab")
+    show(r"[a-z]+", "Abc1")
+    show(r"[a-zA-Z0-9_]+", "-aZ_9-")
+    show(r"[]a]+", "x]a]")
+    show(r"[^]a]", "]ab")
+    show(r"[-a]+", "x-a-")
+    show(r"[a-]+", "x-a-")
+    show(r"[--a]+", "x-a-")
+    show(r"[^-a]", "-ab")
+    show(r"[a\-z]+", "b-za")
+    show(r"[\d_]+", "a1_2b")
+    show(r"[\D\W\S]", "1")
+    show(r"[\x41-\x5A]+", "aBCd")
+    show(r"[\n\t]", "a\tb")
+    show(r"[.$^(){}|*+?]+", "a.$^(){}|*+?b")
+    show(r"[a&b~c]+", "x&~b")
+    show(r"[a-b-c]+", "x-cab")
+    show(r"[\]]", "a]")
+    show(r"[\[]", "a[")
+    show(r"[\x00-\x{10FFFF}]", "😀")
+    show(r"[^\x00-\x{10FFFF}]", "abc")
+    show(r"(?i)[a-c]+", "xAbC")
+    show(r"(?i)[^a]", "aAb")
+    show(r"[é-ü]+", "aéü")
+}
diff --git a/tests/runtime/regex_syntax.stdout b/tests/runtime/regex_syntax.stdout
new file mode 100644
index 00000000..e2521f49
--- /dev/null
+++ b/tests/runtime/regex_syntax.stdout
@@ -0,0 +1,87 @@
+/a/ "cab": true, 1..2 "a"
+/a b#c/ "xa b#c": true, 1..6 "a b#c"
+/]}/ "a]}": true, 1..3 "]}"
+/é中😀/ "aé中😀": true, 1..4 "é中😀"
+/\u{a}/ "a\u{a}b": true, 1..2 "\u{a}"
+/./ "\u{a}ab": true, 1..2 "a"
+/a|b/ "cb": true, 1..2 "b"
+/a|/ "b": true, 0..0 ""
+/|a/ "a": true, 0..0 ""
+/|/ "x": true, 0..0 ""
+// "x": true, 0..0 ""
+/\\a\\f\\t\\n\\r\\v/ "x\u{7}\u{c}\u{9}\u{a}\u{d}\u{b}": true, 1..7 "\u{7}\u{c}\u{9}\u{a}\u{d}\u{b}"
+/\\x7F\\x00/ "\u{7f}\u{0}": true, 0..2 "\u{7f}\u{0}"
+/\\x{10FFFF}\\x{0}\\x{00000041}/ "􏿿\u{0}A": true, 0..3 "􏿿\u{0}A"
+/\\x61\\x{62}/ "ab": true, 0..2 "ab"
+/\\.\\\\\\ \\#\\-\\&\\~\\+\\*\\?\\(\\)\\|\\[\\]\\{\\}\\^\\$/ "a.\\ #-&~+*?()|[]{}^$": true, 1..20 ".\\ #-&~+*?()|[]{}^$"
+/\\/\\!\\%\\'\\,\\:\\;\\=\\@\\_\\`/ "/!%',:;=@_`": true, 0..11 "/!%',:;=@_`"
+/\\\"/ "a\"": true, 1..2 "\""
+/\\d\\D\\w\\W\\s\\S/ "1a_ \u{9}x": true, 0..6 "1a_ \u{9}x"
+/\\d+/ "ab123c": true, 2..5 "123"
+/\\W/ "ab-": true, 2..3 "-"
+/\\S\\s/ "a b": true, 0..2 "a "
+/^a/ "ab": true, 0..1 "a"
+/b$/ "ab": true, 1..2 "b"
+/^$/ "": true, 0..0 ""
+/\\Aa/ "ab": true, 0..1 "a"
+/b\\z/ "ab": true, 1..2 "b"
+/\\bb/ "a b": true, 2..3 "b"
+/a\\B/ "ab": true, 0..1 "a"
+/^*a/ "ba": true, 1..2 "a"
+/\\b+a/ "a": true, 0..1 "a"
+/\\b{5}a/ "a": true, 0..1 "a"
+/ba*/ "baaa": true, 0..4 "baaa"
+/ba+/ "baaa": true, 0..4 "baaa"
+/ba?/ "baaa": true, 0..2 "ba"
+/ba*?/ "baaa": true, 0..1 "b"
+/ba+?/ "baaa": true, 0..2 "ba"
+/ba??/ "baaa": true, 0..1 "b"
+/ba{0}/ "baaa": true, 0..1 "b"
+/ba{1}/ "baaa": true, 0..2 "ba"
+/a{3}/ "aaaa": true, 0..3 "aaa"
+/ba{0,}/ "baaa": true, 0..4 "baaa"
+/a{2,}/ "aaaa": true, 0..4 "aaaa"
+/a{1,3}/ "aaaa": true, 0..3 "aaa"
+/a{0,1000}/ "aaaa": true, 0..4 "aaaa"
+/a{01}/ "aa": true, 0..1 "a"
+/a{2}?/ "aaaa": true, 0..2 "aa"
+/a{2,}?/ "aaaa": true, 0..2 "aa"
+/a{2,3}?/ "aaaa": true, 0..2 "aa"
+/(a)(?:b)(?P<name>c)(?<_a1>d)/ "xabcd": true, 1..5 "abcd"
+/(ab)*(?:c)+(?<n>d){2}/ "ababcdd": true, 0..7 "ababcdd"
+/()(|)(?:)/ "x": true, 0..0 ""
+/(?i)ab/ "xAB": true, 1..3 "AB"
+/(?i)a(?-i)a/ "AA aA Aa": true, 6..8 "Aa"
+/(?i:a)b/ "Ab AB": true, 0..2 "Ab"
+/(?i-s:a.)/ "A\u{a}Ax": true, 2..4 "Ax"
+/(?ims)^a./ "x\u{a}A\u{a}": true, 2..4 "A\u{a}"
+/(?i-ms:a)/ "A": true, 0..1 "A"
+/(?s-i:.)/ "\u{a}": true, 0..1 "\u{a}"
+/(?m)^b$/ "a\u{a}b\u{a}c": true, 2..3 "b"
+/(?s)a.b/ "a\u{a}b": true, 0..3 "a\u{a}b"
+/[a]/ "ba": true, 1..2 "a"
+/[abc]+/ "xcab": true, 1..4 "cab"
+/[^a]/ "aab": true, 2..3 "b"
+/[a-z]+/ "Abc1": true, 1..3 "bc"
+/[a-zA-Z0-9_]+/ "-aZ_9-": true, 1..5 "aZ_9"
+/[]a]+/ "x]a]": true, 1..4 "]a]"
+/[^]a]/ "]ab": true, 2..3 "b"
+/[-a]+/ "x-a-": true, 1..4 "-a-"
+/[a-]+/ "x-a-": true, 1..4 "-a-"
+/[--a]+/ "x-a-": true, 1..4 "-a-"
+/[^-a]/ "-ab": true, 2..3 "b"
+/[a\\-z]+/ "b-za": true, 1..4 "-za"
+/[\\d_]+/ "a1_2b": true, 1..4 "1_2"
+/[\\D\\W\\S]/ "1": true, 0..1 "1"
+/[\\x41-\\x5A]+/ "aBCd": true, 1..3 "BC"
+/[\\n\\t]/ "a\u{9}b": true, 1..2 "\u{9}"
+/[.$^(){}|*+?]+/ "a.$^(){}|*+?b": true, 1..12 ".$^(){}|*+?"
+/[a&b~c]+/ "x&~b": true, 1..4 "&~b"
+/[a-b-c]+/ "x-cab": true, 1..5 "-cab"
+/[\\]]/ "a]": true, 1..2 "]"
+/[\\[]/ "a[": true, 1..2 "["
+/[\\x00-\\x{10FFFF}]/ "😀": true, 0..1 "😀"
+/[^\\x00-\\x{10FFFF}]/ "abc": false, none
+/(?i)[a-c]+/ "xAbC": true, 1..4 "AbC"
+/(?i)[^a]/ "aAb": true, 2..3 "b"
+/[é-ü]+/ "aéü": true, 1..3 "éü"
````

- [ ] **Step 3: The code.** `patch_block t2-code` (the block below).

<!-- patch t2-code -->
````diff
diff --git a/std/regex/lib.nova b/std/regex/lib.nova
index f23b16fe..81dafa9d 100644
--- a/std/regex/lib.nova
+++ b/std/regex/lib.nova
@@ -3,11 +3,11 @@
 //!
 //! A program imports this module, as it imports `ui`. `import
 //! regex::{Regex}` binds the names it lists, and is the form to prefer: a
-//! module that writes `import regex` binds every public name, `Regex` and
-//! `RegexError`, and stops building, with E0002, if it has an item or
-//! another import of one of those names, or of a name a later release adds.
-//! The name `regex` is std's, so no module or dependency of a project may
-//! take it.
+//! module that writes `import regex` binds every public name, `Regex`,
+//! `Match` and `RegexError`, and stops building, with E0002, if it has an
+//! item or another import of one of those names, or of a name a later
+//! release adds. The name `regex` is std's, so no module or dependency of a
+//! project may take it.
 //!
 //! The syntax is a subset of Perl's as Rust's `regex` crate reads it,
 //! described in full in `nova-spec/20-STDLIB.md` §20: literals and escapes,
@@ -20,16 +20,29 @@
 //! `\` as written: a normal string knows no `\d`, and reads `${` as the
 //! start of an interpolation.
 //!
-//! Groups nest at most 128 deep, and a count such as `{1000}` is at most
-//! 1,000. Every index, such as an error's `at`, counts characters, not
-//! bytes.
+//! `\d`, `\w`, `\s` and `\b` are ASCII, and `(?i)` folds the ASCII letters
+//! alone: `\w` does not match `é`. Of the matches that start leftmost,
+//! `find` gives the one the pattern prefers, as Perl's and Rust's engines
+//! do. Every index, a `Match`'s `start` and `end` as an error's `at`, counts
+//! characters, not bytes.
+//!
+//! A search takes time proportional to the pattern's compiled size times
+//! the text's length, whatever the pattern: no path is ever retried, so
+//! there is no backtracking to explode. Groups nest at most 128 deep, a
+//! count such as `{1000}` is at most 1,000, and a pattern compiles to at
+//! most 10,000 instructions.
 //!
 //! ```
 //! import regex
 //!
 //! // A date, its parts named. A raw string keeps each `\` as written.
 //! let re = Regex::new(r"(?<y>\d{4})-(?<m>\d{2})-(?<d>\d{2})").unwrap()
-//! assert_eq(re.as_str(), r"(?<y>\d{4})-(?<m>\d{2})-(?<d>\d{2})")
+//! let text = "from 2026-12-05 to 2027-01-31"
+//!
+//! let first = re.find(text).unwrap()
+//! assert_eq(first.start(), 5) // counted in characters
+//! assert_eq(first.text(), "2026-12-05")
+//! assert(re.is_match(text), "a date")
 //!
 //! // A pattern Regex::new refuses: what is wrong, and where.
 //! match Regex::new(r"(\d+") {
@@ -54,9 +67,22 @@
 // flags it began with at its `)`, so a `(?i)` holds to the end of its
 // group, across later `|` branches. A class is resolved to sorted, merged
 // ranges of scalar values, folded under `i`, then negated.
+//
+// The parse is then compiled to a flat program, its size known and checked
+// against the cap before anything is emitted, and run by a Pike VM, which
+// keeps every thread in step through the text, so a search never
+// backtracks (THE COMPILER and THE PIKE VM, below).
 
 /// A compiled pattern, checked once, then matched against any number of texts.
-pub record Regex { pattern: String, node: RxNode, groups: Int, names: [String] }
+pub record Regex {
+    pattern: String,
+    groups: Int,
+    names: [String],
+    op: [Int],
+    x: [Int],
+    y: [Int],
+    ranges: [Int],
+}
 
 /// The error `Regex::new` returns for a pattern it does not accept.
 pub record RegexError {
@@ -106,16 +132,38 @@ impl Regex {
         let node = p.parse_alt()
         if !p.failed() && !p.at_end() { p.fail("unopened group", p.pos) }
         match p.err {
-            Some(e) => Err(e)
-            None => Ok(
-                Regex {
-                    pattern: pattern,
-                    node: node,
-                    groups: p.names.len() - 1,
-                    names: p.names.to_array(),
+            Some(e) => return Err(e)
+            None => {}
+        }
+        // The program's size is known before anything is emitted, so a
+        // pattern past the cap allocates no program (§3.6).
+        let mut lower = RxLower { ranges: Vec::new(), min: 0, zero: true }
+        let ir = lower.lower(node)
+        if ir_size(ir) > PROGRAM_LIMIT {
+            return Err(
+                RegexError {
+                    message: "the pattern is too large: it compiles to more than 10,000 instructions",
+                    at: too_large_at(ir),
                 },
             )
         }
+        let size = ir_size(ir) + 3
+        let mut e = RxEmit { op: [0; size], x: [0; size], y: [0; size], pc: 0 }
+        e.put(OP_SAVE, 0, 0)
+        e.emit(ir)
+        e.put(OP_SAVE, 1, 0)
+        e.put(OP_MATCH, 0, 0)
+        Ok(
+            Regex {
+                pattern: pattern,
+                groups: p.names.len() - 1,
+                names: p.names.to_array(),
+                op: e.op,
+                x: e.x,
+                y: e.y,
+                ranges: lower.ranges.to_array(),
+            },
+        )
     }
 
     /// `text` with every character a pattern gives a meaning escaped.
@@ -149,6 +197,64 @@ impl Regex {
 
     /// The pattern this `Regex` was compiled from, as given.
     pub fn as_str(self) -> String { self.pattern }
+
+    /// Whether the pattern matches anywhere in `text`.
+    ///
+    /// ```
+    /// import regex::{Regex}
+    ///
+    /// let re = Regex::new(r"^\d+$").unwrap()
+    /// assert(re.is_match("2026"), "digits alone")
+    /// assert(!re.is_match("20x6"), "a letter among them")
+    /// ```
+    pub fn is_match(self, text: String) -> Bool {
+        let mut vm = RxVm::new(self, text, 0)
+        vm.search(0, false)
+    }
+
+    /// The first match in `text`, or `None`.
+    ///
+    /// Of the matches that start leftmost, it is the one the pattern
+    /// prefers, as Perl's and Rust's engines choose: an alternation's first
+    /// branch that matches, a greedy quantifier's longest repetition and a
+    /// lazy one's shortest. Its offsets count characters.
+    ///
+    /// ```
+    /// import regex::{Regex}
+    ///
+    /// let re = Regex::new(r"a+|b").unwrap()
+    /// let m = re.find("ébaaa").unwrap()
+    /// assert_eq(m.start(), 1) // `é` is one character
+    /// assert_eq(m.end(), 2)
+    /// assert_eq(m.text(), "b")
+    /// assert(re.find("xyz").is_none(), "no match")
+    /// ```
+    pub fn find(self, text: String) -> Option<Match> {
+        let mut vm = RxVm::new(self, text, 2)
+        if !vm.search(0, false) { return None }
+        let start = chars_between(vm.bytes, 0, vm.found[0])
+        Some(
+            Match {
+                start: start,
+                end: start + chars_between(vm.bytes, vm.found[0], vm.found[1]),
+                text: text.byte_slice(vm.found[0], vm.found[1]),
+            },
+        )
+    }
+}
+
+/// A match: where it starts and ends, in characters, and the text it covers.
+pub record Match { start: Int, end: Int, text: String }
+
+impl Match {
+    /// The index of the match's first character in the text, from 0.
+    pub fn start(self) -> Int { self.start }
+
+    /// The index just past the match's last character.
+    pub fn end(self) -> Int { self.end }
+
+    /// The text the match covers.
+    pub fn text(self) -> String { self.text }
 }
 
 // The characters `escape` puts a `\` before: Rust's `is_meta_character`
@@ -1031,3 +1137,670 @@ fn negate_ranges(ranges: [Int]) -> [Int] {
 fn smaller(a: Int, b: Int) -> Int { if a < b { a } else { b } }
 
 fn larger(a: Int, b: Int) -> Int { if a > b { a } else { b } }
+
+// THE COMPILER (§3.6). A parse is lowered to `RxIr`, normalised as Rust's
+// HIR is (crate `regex-syntax/src/hir/mod.rs:378-397`) and sized bottom up,
+// then emitted as a flat program in three arrays, `op`, `x` and `y`, the
+// classes' ranges in a fourth. Each repetition takes the shape Rust's
+// Thompson compiler gives it (crate
+// `regex-automata/src/nfa/thompson/compiler.rs:1166-1360`), so the threads'
+// priorities, and with them the matches and the groups, are Rust's.
+
+// The instructions: `op[pc]` is one of these, `x[pc]` and `y[pc]` its
+// operands.
+// `CHAR`: the character whose scalar value is `x`.
+const OP_CHAR: Int = 0
+
+// `CLASS`: a character in the class whose ranges are `ranges[x..y]`.
+const OP_CLASS: Int = 1
+
+// `ANY`: any character (`.` under `s`).
+const OP_ANY: Int = 2
+
+// `ANY_NL`: any character but `\n`.
+const OP_ANY_NL: Int = 3
+
+// `SPLIT`: go on at `x`, then, at a lower priority, at `y`.
+const OP_SPLIT: Int = 4
+
+// `JMP`: go on at `x`.
+const OP_JMP: Int = 5
+
+// `SAVE`: record the position in slot `x`, group `g`'s start in `2g`, its
+// end in `2g + 1`.
+const OP_SAVE: Int = 6
+
+// `ASSERT`: go on only if the assertion `x`, an `ASSERT_` kind, holds.
+const OP_ASSERT: Int = 7
+
+// `MATCH`: a match.
+const OP_MATCH: Int = 8
+
+// The program-size cap (§3.6, R11): a pattern whose program, the three
+// instructions around it aside, passes it is refused before anything is
+// emitted. It bounds a search's memory and time when counts are stacked
+// through groups, as `(?:(?:a{1000}){1000}){1000}`.
+const PROGRAM_LIMIT: Int = 10000
+
+// A lowered parse: each node of the program, with its size in instructions,
+// saturated just past the cap. `IrSave` is a capture group (its pattern
+// index, its group, its inside); `IrRepeat` a repetition already normalised
+// (its operand, the least and most counts, -1 for no most, whether greedy,
+// and whether its operand cannot match the empty text, which picks the
+// shape of `x*`). Each composite keeps where its part of the pattern starts,
+// for the size error's `at`.
+type RxIr =
+    | IrEmpty
+    | IrChar(Int)
+    | IrClass(Int, Int)
+    | IrAny(Bool)
+    | IrAssert(Int)
+    | IrSave(Int, Int, RxIr, Int)
+    | IrRepeat(Int, RxIr, Int, Int, Bool, Bool, Int)
+    | IrCat(Int, [RxIr], Int)
+    | IrAlt(Int, [RxIr], Int)
+
+// A node's size in instructions.
+fn ir_size(n: RxIr) -> Int {
+    match n {
+        IrEmpty => 0
+        IrChar(_) => 1
+        IrClass(_, _) => 1
+        IrAny(_) => 1
+        IrAssert(_) => 1
+        IrSave(_, _, _, size) => size
+        IrRepeat(_, _, _, _, _, _, size) => size
+        IrCat(_, _, size) => size
+        IrAlt(_, _, size) => size
+    }
+}
+
+// `n`, or just past the cap if it passes it, so no size overflows however
+// counts are stacked.
+fn saturate(n: Int) -> Int { smaller(n, PROGRAM_LIMIT + 1) }
+
+// Where the smallest part of a program past the cap starts: the first part
+// past the cap none of whose own parts is (§3.2's last row).
+fn too_large_at(n: RxIr) -> Int {
+    match n {
+        IrSave(at, _, inside, _) => {
+            if ir_size(inside) > PROGRAM_LIMIT { return too_large_at(inside) }
+            at
+        }
+        IrRepeat(at, operand, _, _, _, _, _) => {
+            if ir_size(operand) > PROGRAM_LIMIT { return too_large_at(operand) }
+            at
+        }
+        IrCat(at, items, _) => {
+            for item in items { if ir_size(item) > PROGRAM_LIMIT { return too_large_at(item) } }
+            at
+        }
+        IrAlt(at, branches, _) => {
+            for branch in branches {
+                if ir_size(branch) > PROGRAM_LIMIT { return too_large_at(branch) }
+            }
+            at
+        }
+        _ => 0
+    }
+}
+
+// The lowering's state: the classes' ranges, gathered once per class of the
+// pattern however often a repetition emits it, and two facts about the node
+// just lowered, as Rust's HIR keeps them (crate `regex-syntax/src/hir/mod.rs`,
+// `Properties`): `min`, whether it needs a character, 1, can match the empty
+// text, 0, or can match nothing at all, -1 (an empty class); and `zero`,
+// whether it can match only the empty text.
+record RxLower { ranges: Vec<Int>, min: Int, zero: Bool }
+
+impl RxLower {
+    fn lower(mut self, n: RxNode) -> RxIr {
+        match n {
+            RxEmpty(_) => {
+                self.min = 0
+                self.zero = true
+                IrEmpty
+            }
+            RxChar(_, c, fold) => {
+                self.min = 1
+                self.zero = false
+                if !fold { return IrChar(c) }
+                // An ASCII letter under `i`: a class of its two cases.
+                let upper = if c >= 97 { c - 32 } else { c }
+                let lo = self.ranges.len()
+                self.ranges.push(upper)
+                self.ranges.push(upper)
+                self.ranges.push(upper + 32)
+                self.ranges.push(upper + 32)
+                IrClass(lo, self.ranges.len())
+            }
+            RxAny(_, dotall) => {
+                self.min = 1
+                self.zero = false
+                IrAny(dotall)
+            }
+            RxClass(_, rs) => {
+                self.min = if rs.len() == 0 { -1 } else { 1 }
+                self.zero = false
+                let lo = self.ranges.len()
+                for v in rs { self.ranges.push(v) }
+                IrClass(lo, self.ranges.len())
+            }
+            RxAssert(_, kind) => {
+                self.min = 0
+                self.zero = true
+                IrAssert(kind)
+            }
+            RxGroup(at, index, inside) => {
+                let ir = self.lower(inside)
+                if index == 0 { return ir }
+                IrSave(at, index, ir, saturate(ir_size(ir) + 2))
+            }
+            RxRepeat(at, x, least, most, greedy) => self.lower_repeat(at, x, least, most, greedy)
+            RxCat(at, items) => {
+                let mut out = Vec::new()
+                let mut min = 0
+                let mut zero = true
+                let mut size = 0
+                for item in items {
+                    let ir = self.lower(item)
+                    if self.min < 0 || min < 0 { min = -1 } else if self.min > 0 { min = 1 }
+                    zero = zero && self.zero
+                    size = saturate(size + ir_size(ir))
+                    out.push(ir)
+                }
+                self.min = min
+                self.zero = zero
+                IrCat(at, out.to_array(), size)
+            }
+            RxAlt(at, branches) => {
+                let mut out = Vec::new()
+                let mut min = 1
+                let mut zero = true
+                let mut size = 2 * (branches.len() - 1)
+                for branch in branches {
+                    let ir = self.lower(branch)
+                    if self.min < 0 || min < 0 { min = -1 } else if self.min == 0 { min = 0 }
+                    zero = zero && self.zero
+                    size = saturate(size + ir_size(ir))
+                    out.push(ir)
+                }
+                self.min = min
+                self.zero = zero
+                IrAlt(at, out.to_array(), size)
+            }
+        }
+    }
+
+    // A repetition, normalised as Rust's `Hir::repetition` does: an operand
+    // that can match only the empty text has its counts cut to at most 1;
+    // `x{0}` is nothing, though the groups inside keep their numbers; `x{1}`
+    // is `x`.
+    fn lower_repeat(
+        mut self,
+        at: Int,
+        operand: RxNode,
+        least: Int,
+        most: Int,
+        greedy: Bool,
+    ) -> RxIr {
+        let ir = self.lower(operand)
+        let mut min = least
+        let mut max = most
+        if self.zero {
+            min = smaller(min, 1)
+            max = if max < 0 { 1 } else { smaller(max, 1) }
+        }
+        if min == 0 && max == 0 {
+            self.min = 0
+            self.zero = true
+            return IrEmpty
+        }
+        if min == 1 && max == 1 { return ir }
+        let simple = self.min > 0
+        if self.min > 0 && min == 0 { self.min = 0 }
+        let s = ir_size(ir)
+        let size = if min == 0 && max == 1 {
+            1 + s
+        } else if max < 0 {
+            if min <= 1 { s + 2 - min } else { saturate(min * s) + 1 }
+        } else if min == max {
+            min * s
+        } else {
+            min * s + (max - min) * (s + 1)
+        }
+        IrRepeat(at, ir, min, max, greedy, simple, saturate(size))
+    }
+}
+
+// The emitter's state: the program's three arrays, sized exactly, and the
+// next instruction's index.
+record RxEmit { op: [Int], x: [Int], y: [Int], pc: Int }
+
+impl RxEmit {
+    fn put(mut self, op: Int, x: Int, y: Int) {
+        self.op[self.pc] = op
+        self.x[self.pc] = x
+        self.y[self.pc] = y
+        self.pc = self.pc + 1
+    }
+
+    // A `SPLIT` that prefers `first` when greedy, `second` when lazy.
+    fn split(mut self, first: Int, second: Int, greedy: Bool) {
+        if greedy { self.put(OP_SPLIT, first, second) } else { self.put(OP_SPLIT, second, first) }
+    }
+
+    fn emit(mut self, n: RxIr) {
+        match n {
+            IrEmpty => {}
+            IrChar(c) => self.put(OP_CHAR, c, 0)
+            IrClass(lo, hi) => self.put(OP_CLASS, lo, hi)
+            IrAny(dotall) => {
+                if dotall { self.put(OP_ANY, 0, 0) } else { self.put(OP_ANY_NL, 0, 0) }
+            }
+            IrAssert(kind) => self.put(OP_ASSERT, kind, 0)
+            IrSave(_, group, inside, _) => {
+                self.put(OP_SAVE, 2 * group, 0)
+                self.emit(inside)
+                self.put(OP_SAVE, 2 * group + 1, 0)
+            }
+            IrRepeat(_, operand, min, max, greedy, simple, size) => {
+                self.emit_repeat(operand, min, max, greedy, simple, size)
+            }
+            IrCat(_, items, _) => { for item in items { self.emit(item) } }
+            IrAlt(_, branches, size) => {
+                // Each branch but the last behind a `SPLIT` preferring it,
+                // then a jump to the end: the branches in order.
+                let end = self.pc + size
+                let last = branches.len() - 1
+                let mut i = 0
+                while i < last {
+                    let branch = branches[i]
+                    let at = self.pc
+                    self.put(OP_SPLIT, at + 1, at + 2 + ir_size(branch))
+                    self.emit(branch)
+                    self.put(OP_JMP, end, 0)
+                    i = i + 1
+                }
+                self.emit(branches[last])
+            }
+        }
+    }
+
+    // Rust's shapes: `x?` is `SPLIT x, next`; `x*` is `L: SPLIT x, next`
+    // with `x` jumping back to `L` when `x` cannot match the empty text, and
+    // `(x+)?` when it can (Rust's issue 779); `x+` is `x` then `SPLIT back,
+    // next`; `x{n,}` is `n - 1` copies then `x+`; `x{n}` is `n` copies;
+    // `x{n,m}` is `n` copies, then `m - n` optional copies nested, each
+    // one's skip going to one shared end. Lazy forms swap each `SPLIT`.
+    fn emit_repeat(mut self, x: RxIr, min: Int, max: Int, greedy: Bool, simple: Bool, size: Int) {
+        let s = ir_size(x)
+        let start = self.pc
+        if min == 0 && max == 1 {
+            self.split(start + 1, start + 1 + s, greedy)
+            self.emit(x)
+        } else if max < 0 {
+            if min == 0 {
+                self.split(start + 1, start + 2 + s, greedy)
+                self.emit(x)
+                if simple {
+                    self.put(OP_JMP, start, 0)
+                } else {
+                    let back = self.pc
+                    self.split(start + 1, back + 1, greedy)
+                }
+            } else {
+                let mut k = 1
+                while k < min {
+                    self.emit(x)
+                    k = k + 1
+                }
+                let body = self.pc
+                self.emit(x)
+                let back = self.pc
+                self.split(body, back + 1, greedy)
+            }
+        } else {
+            let mut k = 0
+            while k < min {
+                self.emit(x)
+                k = k + 1
+            }
+            let end = start + size
+            while k < max {
+                let at = self.pc
+                self.split(at + 1, end, greedy)
+                self.emit(x)
+                k = k + 1
+            }
+        }
+    }
+}
+
+// THE PIKE VM (§3.6; Russ Cox's design, as Rust's PikeVM). Two thread
+// lists, each a sparse set over the program (`dense` in priority order,
+// `sparse` its index, cleared by a count) with a row of capture slots per
+// program counter; a step takes the current list's threads in order, and a
+// consuming instruction that matches the character adds its successor to the
+// next list, following `JMP`, `SPLIT`, `SAVE` and `ASSERT` at once with an
+// explicit stack, each program counter at most once per position. A `MATCH`
+// records the match and drops every thread after it. A new thread starts at
+// each position until a match is found. -1 marks a slot not set.
+//
+// Every array is allocated once per call, before the first step, and the
+// step loop makes no `Some`, `Ok`, tuple, record, closure or string: each
+// would be boxed, and on WASM a synchronous `main` never collects, so
+// garbage per step would grow with the text's length.
+//
+// The text is walked by its UTF-8 bytes, a character decoded at each step;
+// positions are byte offsets, turned into character offsets only for a
+// `Match`. The walk allocates nothing that grows with the text, where
+// `chars()` would take 8 bytes a character on each call, never collected
+// in WASM's synchronous `main`; natively it is about a fifth slower on
+// multibyte text, and as fast on WASM (the user's ruling P2). The assertions read single bytes: every one of them asks about
+// `\n` or an ASCII word character, and no byte of a longer character is
+// either.
+
+// A stack entry that explores a program counter rather than restoring a
+// slot.
+const EXPLORE: Int = -2
+
+record RxVm {
+    op: [Int],
+    x: [Int],
+    y: [Int],
+    ranges: [Int],
+    bytes: Bytes,
+    n: Int,
+    // The slots kept per thread, and the program's first slot kept: a run
+    // keeps slots `base..base + slots`.
+    slots: Int,
+    base: Int,
+    cur_dense: [Int],
+    cur_sparse: [Int],
+    cur_len: Int,
+    cur_rows: [Int],
+    next_dense: [Int],
+    next_sparse: [Int],
+    next_len: Int,
+    next_rows: [Int],
+    stack: [Int],
+    scratch: [Int],
+    // The match's slots, after a search that found one.
+    found: [Int],
+    // The successive searches' state (§3.3): where the next search starts,
+    // and where the last match ended, -1 before the first.
+    from: Int,
+    last_end: Int,
+}
+
+impl RxVm {
+    fn new(re: Regex, text: String, slots: Int) -> RxVm {
+        let len = re.op.len()
+        let bytes = str_as_bytes(text)
+        RxVm {
+            op: re.op,
+            x: re.x,
+            y: re.y,
+            ranges: re.ranges,
+            bytes: bytes,
+            n: bytes_len(bytes),
+            slots: slots,
+            base: 0,
+            cur_dense: [0; len],
+            cur_sparse: [0; len],
+            cur_len: 0,
+            cur_rows: [-1; len * slots],
+            next_dense: [0; len],
+            next_sparse: [0; len],
+            next_len: 0,
+            next_rows: [-1; len * slots],
+            stack: [0; 2 * len + 2],
+            scratch: [-1; slots],
+            found: [-1; slots],
+            from: 0,
+            last_end: -1,
+        }
+    }
+
+    // One search from byte `from`, anchored there or not: whether a match
+    // was found, its slots in `found`. With no slots kept, the first match
+    // reached ends it, which is all `is_match` asks.
+    fn search(mut self, from: Int, anchored: Bool) -> Bool {
+        let mut matched = false
+        let mut at = from
+        self.next_len = 0
+        self.start_thread(at)
+        self.swap()
+        let mut going = true
+        while going {
+            // The character at `at`, its scalar value and its width, or -1
+            // at the end.
+            let mut c = -1
+            let mut width = 0
+            if at < self.n {
+                let b0 = bytes_at(self.bytes, at)
+                if b0 < 128 {
+                    c = b0
+                    width = 1
+                } else if b0 < 224 {
+                    c = (b0 & 31) * 64 + (bytes_at(self.bytes, at + 1) & 63)
+                    width = 2
+                } else if b0 < 240 {
+                    c = ((b0 & 15) * 64 + (bytes_at(self.bytes, at + 1) & 63)) * 64
+                        + (bytes_at(self.bytes, at + 2) & 63)
+                    width = 3
+                } else {
+                    c = (((b0 & 7) * 64 + (bytes_at(self.bytes, at + 1) & 63)) * 64
+                        + (bytes_at(self.bytes, at + 2) & 63))
+                        * 64
+                        + (bytes_at(self.bytes, at + 3) & 63)
+                    width = 4
+                }
+            }
+            self.next_len = 0
+            let mut i = 0
+            while i < self.cur_len {
+                let pc = self.cur_dense[i]
+                let op = self.op[pc]
+                if op == OP_MATCH {
+                    if self.slots == 0 { return true }
+                    let row = pc * self.slots
+                    let mut j = 0
+                    while j < self.slots {
+                        self.found[j] = self.cur_rows[row + j]
+                        j = j + 1
+                    }
+                    matched = true
+                    // Every thread after this one has a lower priority.
+                    i = self.cur_len
+                } else {
+                    if op <= OP_ANY_NL && c >= 0 && self.takes(op, pc, c) {
+                        let row = pc * self.slots
+                        let mut j = 0
+                        while j < self.slots {
+                            self.scratch[j] = self.cur_rows[row + j]
+                            j = j + 1
+                        }
+                        self.follow(pc + 1, at + width)
+                    }
+                    i = i + 1
+                }
+            }
+            if at >= self.n {
+                going = false
+            } else {
+                at = at + width
+                if !matched && !anchored { self.start_thread(at) }
+                self.swap()
+                if self.cur_len == 0 && (matched || anchored) { going = false }
+            }
+        }
+        matched
+    }
+
+    // A new thread at `at`, every slot unset, at the lowest priority.
+    fn start_thread(mut self, at: Int) {
+        let mut j = 0
+        while j < self.slots {
+            self.scratch[j] = -1
+            j = j + 1
+        }
+        self.follow(0, at)
+    }
+
+    fn swap(mut self) {
+        let dense = self.cur_dense
+        self.cur_dense = self.next_dense
+        self.next_dense = dense
+        let sparse = self.cur_sparse
+        self.cur_sparse = self.next_sparse
+        self.next_sparse = sparse
+        let rows = self.cur_rows
+        self.cur_rows = self.next_rows
+        self.next_rows = rows
+        self.cur_len = self.next_len
+        self.next_len = 0
+    }
+
+    // Whether the consuming instruction at `pc` takes the character `c`.
+    fn takes(self, op: Int, pc: Int, c: Int) -> Bool {
+        if op == OP_CHAR { return self.x[pc] == c }
+        if op == OP_ANY_NL { return c != 10 }
+        if op == OP_ANY { return true }
+        // A class: its ranges, sorted and disjoint, searched by halves.
+        let base = self.x[pc]
+        let mut lo = 0
+        let mut hi = (self.y[pc] - base) / 2
+        while lo < hi {
+            let mid = (lo + hi) / 2
+            let k = base + 2 * mid
+            if c < self.ranges[k] {
+                hi = mid
+            } else if c > self.ranges[k + 1] {
+                lo = mid + 1
+            } else {
+                return true
+            }
+        }
+        false
+    }
+
+    // Adds the thread at `start` to the next list at byte `at`, with the
+    // slots in `scratch`, following every instruction that consumes nothing
+    // at once, in priority order, each program counter once. A `SAVE`
+    // pushes the slot's old value, restored once the path through it is
+    // explored, so `scratch` is as it was when this returns.
+    fn follow(mut self, start: Int, at: Int) {
+        self.stack[0] = start
+        self.stack[1] = EXPLORE
+        let mut sp = 2
+        while sp > 0 {
+            sp = sp - 2
+            let a = self.stack[sp]
+            let b = self.stack[sp + 1]
+            if b != EXPLORE {
+                self.scratch[a] = b
+            } else {
+                let mut pc = a
+                let mut going = true
+                while going {
+                    let k = self.next_sparse[pc]
+                    if k < self.next_len && self.next_dense[k] == pc {
+                        going = false
+                    } else {
+                        self.next_dense[self.next_len] = pc
+                        self.next_sparse[pc] = self.next_len
+                        self.next_len = self.next_len + 1
+                        let op = self.op[pc]
+                        if op == OP_JMP {
+                            pc = self.x[pc]
+                        } else if op == OP_SPLIT {
+                            self.stack[sp] = self.y[pc]
+                            self.stack[sp + 1] = EXPLORE
+                            sp = sp + 2
+                            pc = self.x[pc]
+                        } else if op == OP_SAVE {
+                            let slot = self.x[pc] - self.base
+                            if slot >= 0 && slot < self.slots {
+                                self.stack[sp] = slot
+                                self.stack[sp + 1] = self.scratch[slot]
+                                sp = sp + 2
+                                self.scratch[slot] = at
+                            }
+                            pc = pc + 1
+                        } else if op == OP_ASSERT {
+                            if self.holds(self.x[pc], at) { pc = pc + 1 } else { going = false }
+                        } else {
+                            // A consuming instruction or `MATCH`: a thread,
+                            // with its slots.
+                            let row = pc * self.slots
+                            let mut j = 0
+                            while j < self.slots {
+                                self.next_rows[row + j] = self.scratch[j]
+                                j = j + 1
+                            }
+                            going = false
+                        }
+                    }
+                }
+            }
+        }
+    }
+
+    // Whether the assertion `kind` holds at byte `at`.
+    fn holds(self, kind: Int, at: Int) -> Bool {
+        if kind == ASSERT_TEXT_START { return at == 0 }
+        if kind == ASSERT_TEXT_END { return at == self.n }
+        if kind == ASSERT_LINE_START { return at == 0 || bytes_at(self.bytes, at - 1) == 10 }
+        if kind == ASSERT_LINE_END { return at == self.n || bytes_at(self.bytes, at) == 10 }
+        let before = at > 0 && is_word_byte(bytes_at(self.bytes, at - 1))
+        let after = at < self.n && is_word_byte(bytes_at(self.bytes, at))
+        if kind == ASSERT_WORD { return before != after }
+        before == after
+    }
+
+    // The width of the character at byte `at`, from its first byte.
+    fn width_at(self, at: Int) -> Int {
+        let b0 = bytes_at(self.bytes, at)
+        if b0 < 128 { return 1 }
+        if b0 < 224 { return 2 }
+        if b0 < 240 { return 3 }
+        4
+    }
+
+    // The next of the successive matches (§3.3, Rust's rule, crate
+    // `regex-automata/src/util/iter.rs:422-443`, `:644-680`): each search
+    // starts where the last match ended; an empty match ending where the
+    // last one ended is dropped, and the search runs again one character
+    // later. Whether there was one, its slots in `found`.
+    fn next_match(mut self) -> Bool {
+        if self.from > self.n || !self.search(self.from, false) { return false }
+        if self.found[0] == self.found[1] && self.found[1] == self.last_end {
+            if self.from >= self.n { return false }
+            self.from = self.from + self.width_at(self.from)
+            if !self.search(self.from, false) { return false }
+        }
+        self.from = self.found[1]
+        self.last_end = self.found[1]
+        true
+    }
+}
+
+// Whether the byte `b` is an ASCII word character, `[0-9A-Za-z_]` (R5).
+fn is_word_byte(b: Int) -> Bool {
+    (b >= 48 && b <= 57) || (b >= 65 && b <= 90) || b == 95 || (b >= 97 && b <= 122)
+}
+
+// The characters in the bytes `from..to` of `bytes`, both on a character's
+// first byte: every byte that does not continue a character starts one.
+fn chars_between(bytes: Bytes, from: Int, to: Int) -> Int {
+    let mut count = 0
+    let mut i = from
+    while i < to {
+        let b = bytes_at(bytes, i)
+        if b < 128 || b >= 192 { count = count + 1 }
+        i = i + 1
+    }
+    count
+}
````

- [ ] **Step 4: Run.** As Task 1, Step 4 (prefix `s2`, `sh-2.txt`).
  Expected: each build `Finished`; `1330 1 8` (125 s), `2 0 0`, `1579 0
  1` (209 s): `2911 1 9 117` (the oracle's file adds a result line; its
  one test passed in 3.19 s), the IPv6 test the one failure; `SH` 73
  passed in about 192 s (192.31 s); the replay ran `dedup.py` before the
  third run (33 removed, 7,470 to 9,150 MiB: the dev-dependency gave
  `nova-cli`'s test executables new names), and its lowest reading was
  6,689 MiB, right after it. Then `cleantmp`.
- [ ] **Step 5: The checks,** as Task 1, Step 5, with this step's labels.
- [ ] **Step 6: Commit.** `git add -A`; `git status --short` lists 5 `A`
  and 9 `M`; `git commit -F "$P/exec64/msg-64-t2.txt"`; `sha256sum
  Cargo.lock` prints the replay's `523a0c5b...` again. `git diff --stat
  ae051a28 HEAD -- . ':(exclude)docs/superpowers'` prints nothing.

### Task 3: captures, find_all, captures_all and split

**Files:** create the differential's `cases/check/regex_api.nova`,
`cases/check-wasm/regex_api.nova`, `cases/mir/regex_find.nova` and
`cases/resolve/a_glob_import_of_regex_beside_a_programs_match_is_e0002.nova`;
modify `std/regex/lib.nova` (`captures`, `find_all`, `captures_all`,
`split`, `Captures`), `tests/runtime/regex_semantics.nova` and `.stdout`
(its rest, P1's three lines last, ruling (f)), `regex_oracle.rs` (the
next operations) and the snapshot.

- [ ] **Step 1: The message.**

```sh
cat > "$P/exec64/msg-64-t3.txt" <<'EOF'
std/regex: captures, find_all, captures_all and split

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

- [ ] **Step 2: The tests, and their failure.** `patch_block t3-tests`
  (the block below), then the build and the runs of Task 2, Step 2 from
  `dfchk` on, with this step's labels and the prefix `t3`, then `SH >
  "$P/exec64/sh-3t.txt" 2>&1` with its build, as the Conventions' block
  writes it. Expected: the build `Finished`; `exit 0`; then `exit 101`,
  `4 2 0 2`: `regex_semantics_runs` and `gate::regex_semantics` FAILED,
  and exactly:

  ```
        4 error[E0001]: `Captures` is not a public item of module `regex`
  ```

  then `exit 101`, `0 1 0 1`, with 2 of that line; then `exit 101`, `2 2
  0 2`, the snapshot and `every_name_in_the_corpora_is_indexed`
  (`regex_semantics` does not check cleanly) FAILED; `0`; and `SH` `73
  passed; 0 failed; 3 ignored` (181.40 s): the four new case files pass
  on both sides alike before the module has the methods they call, both
  refusing them (decision 25; their red is S23's for the WASM case, whose
  reports name it, and S28's and S29's for the native ones: their reports
  name `check/regex_api.nova`, S29's also
  `a_glob_import_of_regex_beside_a_programs_match_is_e0002.nova`, and
  `mir/regex_find.nova`, which no report names, differs under both edits
  when run alone); P1's three lines are not run before the
  code, `regex_semantics` failing as a whole (their red is S25's).

<!-- patch t3-tests -->
````diff
diff --git a/crates/nova-cli/tests/regex_oracle.rs b/crates/nova-cli/tests/regex_oracle.rs
index 4fb9d859..1d4b23e6 100644
--- a/crates/nova-cli/tests/regex_oracle.rs
+++ b/crates/nova-cli/tests/regex_oracle.rs
@@ -20,17 +20,20 @@
 //! of random ASCII patterns, where Nova must not panic and, where it accepts
 //! one, the crate must too, with the same answers.
 //!
-//! Every case goes into one Nova program, run by `nova run` and, built with
-//! `--target wasm`, under Node (skipped without Node unless
-//! `NOVA_REQUIRE_NODE=1`); each output must equal the crate's, line for
-//! line.
+//! Per text, the answers compared: `is_match`, `find`, each group of
+//! `captures` up to Nova's `len()` (the crate's `get` past its own count is
+//! `None`), every `find_all` span, each match's groups from `captures_all`,
+//! and `split`'s pieces. Every case goes into one Nova program, run by
+//! `nova run` and, built with `--target wasm`, under Node (skipped without
+//! Node unless `NOVA_REQUIRE_NODE=1`); each output must equal the crate's,
+//! line for line.
 
 use assert_cmd::Command;
 use std::fmt::Write as _;
 use std::path::{Path, PathBuf};
 
 /// The seeds, each naming the same corpus on every system.
-const SEEDS: [u64; 1] = [0x0006_0004_5EED_0001];
+const SEEDS: [u64; 2] = [0x0006_0004_5EED_0001, 0x0006_0004_5EED_0002];
 
 /// Patterns drawn from the grammar per seed, each matched against
 /// [`TEXTS_PER_PATTERN`] texts.
@@ -39,8 +42,8 @@ const PATTERNS: usize = 1000;
 /// Texts per pattern of the corpus.
 const TEXTS_PER_PATTERN: usize = 4;
 
-/// Patterns of the soup per seed.
-const SOUP: usize = 400;
+/// Patterns of the soup per seed, each matched against two texts.
+const SOUP: usize = 500;
 
 /// A backslash, so that no escape spelled with one is written in this file
 /// as a Rust escape by mistake.
@@ -458,10 +461,39 @@ fn nova_string(s: &str) -> String {
 }
 
 /// The Nova program that runs every case, a function per hundred cases.
+/// Each text's line holds `is_match`, `find`, every group of `captures`
+/// up to its `len()`, every `find_all` span, each match's groups from
+/// `captures_all`, and `split`'s pieces; a `!` after a match marks a
+/// `text()` that is not the text between its offsets.
 fn program(cases: &[&Case]) -> String {
     let mut s = String::from(
         "// Generated by crates/nova-cli/tests/regex_oracle.rs.\n\
-         import regex::{Regex}\n\
+         import regex::{Captures, Match, Regex}\n\
+         \n\
+         fn span(m: Match, t: String) -> String {\n\
+         \x20   let same = if m.text() == t.slice(m.start(), m.end()) { \"\" } else { \"!\" }\n\
+         \x20   \"${m.start()}..${m.end()}${same}\"\n\
+         }\n\
+         \n\
+         fn groups(c: Captures, t: String) -> String {\n\
+         \x20   let mut out = \"\"\n\
+         \x20   for i in 0..c.len() {\n\
+         \x20       let g = match c.get(i) {\n\
+         \x20           Some(m) => span(m, t)\n\
+         \x20           None => \"-\"\n\
+         \x20       }\n\
+         \x20       out = out + \" \" + g\n\
+         \x20   }\n\
+         \x20   out\n\
+         }\n\
+         \n\
+         fn piece(s: String) -> String {\n\
+         \x20   let mut out = \"\"\n\
+         \x20   for c in s.chars() {\n\
+         \x20       if c == '\\n' { out = out + \"\\\\n\" } else { out = out + string_from_chars([c]) }\n\
+         \x20   }\n\
+         \x20   out\n\
+         }\n\
          \n\
          fn run(tag: String, p: String, ts: [String]) {\n\
          \x20   match Regex::new(p) {\n\
@@ -470,13 +502,20 @@ fn program(cases: &[&Case]) -> String {
          \x20           for j in 0..ts.len() {\n\
          \x20               let t = ts[j]\n\
          \x20               let f = match re.find(t) {\n\
-         \x20                   Some(m) => {\n\
-         \x20                       let same = if m.text() == t.slice(m.start(), m.end()) { \"\" } else { \"!\" }\n\
-         \x20                       \"${m.start()}..${m.end()}${same}\"\n\
-         \x20                   }\n\
+         \x20                   Some(m) => span(m, t)\n\
+         \x20                   None => \"-\"\n\
+         \x20               }\n\
+         \x20               let c = match re.captures(t) {\n\
+         \x20                   Some(x) => \"${x.len()}${groups(x, t)}\"\n\
          \x20                   None => \"-\"\n\
          \x20               }\n\
-         \x20               println(\"${tag}.${j} ${re.is_match(t)} ${f}\")\n\
+         \x20               let mut a = \"\"\n\
+         \x20               for m in re.find_all(t) { a = a + \" \" + span(m, t) }\n\
+         \x20               let mut k = \"\"\n\
+         \x20               for x in re.captures_all(t) { k = k + \" [\" + groups(x, t) + \"]\" }\n\
+         \x20               let mut sp = \"\"\n\
+         \x20               for x in re.split(t) { sp = sp + \"|\" + piece(x) }\n\
+         \x20               println(\"${tag}.${j} ${re.is_match(t)} ${f} c=${c} a=${a} k=${k} s=${sp}\")\n\
          \x20           }\n\
          \x20       }\n\
          \x20   }\n\
@@ -497,9 +536,12 @@ fn program(cases: &[&Case]) -> String {
         }
         s.push_str("}\n");
     }
-    s.push_str("\nfn main() {\n");
+    // `main` yields after each part: on WASM only an `async fn main` has
+    // turns, and the collector runs between them (ADR 0040), so a corpus
+    // of any size stays within memory.
+    s.push_str("\nasync fn main() {\n");
     for k in 0..chunks.len() {
-        let _ = writeln!(s, "    part{k}()");
+        let _ = writeln!(s, "    part{k}()\n    yield_now().await");
     }
     s.push_str("}\n");
     s
@@ -510,19 +552,101 @@ fn chars(t: &str, b: usize) -> usize {
     t[..b].chars().count()
 }
 
+/// The groups Nova counts in a pattern the crate accepts, group 0 among
+/// them: each `(` that captures, outside a class and an escape. The
+/// crate's own count drops a last group that sits under `{0}`, which is
+/// why the comparison runs to Nova's (spec §3.4).
+fn nova_groups(p: &str) -> usize {
+    let cs: Vec<char> = p.chars().collect();
+    let (mut i, mut n, mut class) = (0, 1, false);
+    while i < cs.len() {
+        let c = cs[i];
+        if c == '\\' {
+            i += 2;
+            continue;
+        }
+        if class {
+            if c == ']' {
+                class = false;
+            }
+            i += 1;
+            continue;
+        }
+        if c == '[' {
+            class = true;
+            i += 1;
+            if i < cs.len() && cs[i] == '^' {
+                i += 1;
+            }
+            if i < cs.len() && cs[i] == ']' {
+                i += 1;
+            }
+            continue;
+        }
+        if c == '(' {
+            let named =
+                i + 2 < cs.len() && cs[i + 1] == '?' && (cs[i + 2] == '<' || cs[i + 2] == 'P');
+            if named || (i + 1 < cs.len() && cs[i + 1] != '?') || i + 1 == cs.len() {
+                n += 1;
+            }
+        }
+        i += 1;
+    }
+    n
+}
+
+/// A match's offsets in characters, as the program prints them.
+fn span(t: &str, m: regex::Match) -> String {
+    format!("{}..{}", chars(t, m.start()), chars(t, m.end()))
+}
+
+/// Each group up to Nova's count, as the program prints them.
+fn groups(t: &str, c: &regex::Captures, n: usize) -> String {
+    let mut out = String::new();
+    for i in 0..n {
+        out.push(' ');
+        match c.get(i) {
+            Some(m) => out.push_str(&span(t, m)),
+            None => out.push('-'),
+        }
+    }
+    out
+}
+
 /// The crate's lines for `case`, as the program prints Nova's.
 fn expected(case: &Case) -> Vec<String> {
     let re = match regex::Regex::new(&case.pattern) {
         Ok(re) => re,
         Err(_) => return vec![format!("{} err", case.tag)],
     };
+    let n = nova_groups(&case.pattern);
     let mut lines = Vec::new();
     for (j, t) in case.texts.iter().enumerate() {
         let f = match re.find(t) {
-            Some(m) => format!("{}..{}", chars(t, m.start()), chars(t, m.end())),
+            Some(m) => span(t, m),
+            None => "-".to_string(),
+        };
+        let c = match re.captures(t) {
+            Some(x) => format!("{n}{}", groups(t, &x, n)),
             None => "-".to_string(),
         };
-        lines.push(format!("{}.{j} {} {f}", case.tag, re.is_match(t)));
+        let a: String = re
+            .find_iter(t)
+            .map(|m| format!(" {}", span(t, m)))
+            .collect();
+        let k: String = re
+            .captures_iter(t)
+            .map(|x| format!(" [{}]", groups(t, &x, n)))
+            .collect();
+        let sp: String = re
+            .split(t)
+            .map(|x| format!("|{}", x.replace('\n', "\\n")))
+            .collect();
+        lines.push(format!(
+            "{}.{j} {} {f} c={c} a={a} k={k} s={sp}",
+            case.tag,
+            re.is_match(t)
+        ));
     }
     lines
 }
diff --git a/crates/nova-cli/tests/selfhost/cases/check-wasm/regex_api.nova b/crates/nova-cli/tests/selfhost/cases/check-wasm/regex_api.nova
new file mode 100644
index 00000000..d1adf512
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/check-wasm/regex_api.nova
@@ -0,0 +1,44 @@
+// Every public item of `std/regex` called on WASM, as natively, so both
+// checkers type the module's bodies and a program's uses alike (6.4 §5).
+import regex::{Captures, Match, Regex, RegexError}
+
+fn span(m: Match) -> String { "${m.start()}..${m.end()} ${m.text()}" }
+
+fn groups(c: Captures) -> Int {
+    let mut n = 0
+    for i in 0..c.len() {
+        match c.get(i) {
+            Some(m) => n = n + m.end() - m.start()
+            None => {}
+        }
+    }
+    match c.name("y") {
+        Some(m) => n + m.start()
+        None => n
+    }
+}
+
+fn refused(e: RegexError) -> String { "${e.message} at ${e.at}" }
+
+fn main() {
+    match Regex::new(r"(?<y>\d{4})-(\d{2})") {
+        Ok(re) => {
+            let text = "2026-12 and 2027-01"
+            println(re.as_str())
+            println(Regex::escape("a.b"))
+            println("${re.is_match(text)}")
+            match re.find(text) {
+                Some(m) => println(span(m))
+                None => {}
+            }
+            println("${re.find_all(text).len()}")
+            match re.captures(text) {
+                Some(c) => println("${groups(c)}")
+                None => {}
+            }
+            println("${re.captures_all(text).len()}")
+            println("${re.split(text).len()}")
+        }
+        Err(e) => println(refused(e))
+    }
+}
diff --git a/crates/nova-cli/tests/selfhost/cases/check/regex_api.nova b/crates/nova-cli/tests/selfhost/cases/check/regex_api.nova
new file mode 100644
index 00000000..4bd5a290
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/check/regex_api.nova
@@ -0,0 +1,44 @@
+// Every public item of `std/regex` called, so both checkers type the
+// module's bodies and a program's uses alike (6.4 §5 item 5).
+import regex::{Captures, Match, Regex, RegexError}
+
+fn span(m: Match) -> String { "${m.start()}..${m.end()} ${m.text()}" }
+
+fn groups(c: Captures) -> Int {
+    let mut n = 0
+    for i in 0..c.len() {
+        match c.get(i) {
+            Some(m) => n = n + m.end() - m.start()
+            None => {}
+        }
+    }
+    match c.name("y") {
+        Some(m) => n + m.start()
+        None => n
+    }
+}
+
+fn refused(e: RegexError) -> String { "${e.message} at ${e.at}" }
+
+fn main() {
+    match Regex::new(r"(?<y>\d{4})-(\d{2})") {
+        Ok(re) => {
+            let text = "2026-12 and 2027-01"
+            println(re.as_str())
+            println(Regex::escape("a.b"))
+            println("${re.is_match(text)}")
+            match re.find(text) {
+                Some(m) => println(span(m))
+                None => {}
+            }
+            println("${re.find_all(text).len()}")
+            match re.captures(text) {
+                Some(c) => println("${groups(c)}")
+                None => {}
+            }
+            println("${re.captures_all(text).len()}")
+            println("${re.split(text).len()}")
+        }
+        Err(e) => println(refused(e))
+    }
+}
diff --git a/crates/nova-cli/tests/selfhost/cases/mir/regex_find.nova b/crates/nova-cli/tests/selfhost/cases/mir/regex_find.nova
new file mode 100644
index 00000000..85cc6724
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/mir/regex_find.nova
@@ -0,0 +1,15 @@
+// `Regex::find` reached from `main`, so the compiler, the Pike VM and the
+// text's walk lower to MIR alike in both compilers (6.4 §5 item 5).
+import regex::{Regex}
+
+fn main() {
+    match Regex::new(r"a+|b") {
+        Ok(re) => {
+            match re.find("xaab") {
+                Some(m) => println("${m.start()} ${m.end()} ${m.text()}")
+                None => println("none")
+            }
+        }
+        Err(e) => println(e.message)
+    }
+}
diff --git a/crates/nova-cli/tests/selfhost/cases/resolve/a_glob_import_of_regex_beside_a_programs_match_is_e0002.nova b/crates/nova-cli/tests/selfhost/cases/resolve/a_glob_import_of_regex_beside_a_programs_match_is_e0002.nova
new file mode 100644
index 00000000..c3a663c8
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/resolve/a_glob_import_of_regex_beside_a_programs_match_is_e0002.nova
@@ -0,0 +1,8 @@
+// `import regex` binds every public name of `std/regex`, `Match` among
+// them, so a program's own `Match` beside it is E0002, where
+// `import regex::{Regex}` would bind `Regex` alone (6.4 §3.1).
+import regex
+
+record Match { at: Int }
+
+fn main() {}
diff --git a/crates/nova-cli/tests/snapshots/stability__std_regex.snap b/crates/nova-cli/tests/snapshots/stability__std_regex.snap
index 798f55b8..13c0a2ae 100644
--- a/crates/nova-cli/tests/snapshots/stability__std_regex.snap
+++ b/crates/nova-cli/tests/snapshots/stability__std_regex.snap
@@ -2,6 +2,12 @@
 source: crates/nova-cli/tests/stability.rs
 description: "std::regex"
 ---
+pub record Captures
+  (private fields)
+  impl Captures
+    pub fn get(self, i: Int) -> Option<Match>
+    pub fn len(self) -> Int
+    pub fn name(self, name: String) -> Option<Match>
 pub record Match
   (private fields)
   impl Match
@@ -12,10 +18,14 @@ pub record Regex
   (private fields)
   impl Regex
     pub fn as_str(self) -> String
+    pub fn captures(self, text: String) -> Option<Captures>
+    pub fn captures_all(self, text: String) -> [Captures]
     pub fn escape(text: String) -> String
     pub fn find(self, text: String) -> Option<Match>
+    pub fn find_all(self, text: String) -> [Match]
     pub fn is_match(self, text: String) -> Bool
     pub fn new(pattern: String) -> Result<Regex, RegexError>
+    pub fn split(self, text: String) -> [String]
 pub record RegexError
   pub message: String
   pub at: Int
diff --git a/tests/runtime/regex_semantics.nova b/tests/runtime/regex_semantics.nova
index 56ce2916..c8af6ba9 100644
--- a/tests/runtime/regex_semantics.nova
+++ b/tests/runtime/regex_semantics.nova
@@ -3,12 +3,15 @@
 // leftmost-first, greedy and lazy, `$` with and without `m` before a final
 // `\n`, ASCII `(?i)`, `\w` and `\b` (R5), `.` and `s`, offsets in
 // characters (R6), flags across `|`, and Rust's shapes where an operand can
-// match the empty text. Each line prints the pattern between slashes, the
-// text, whether it matches, and the first match's offsets in characters and
-// its text; a character outside printable ASCII prints as `\u{hex}`. Where
-// Nova departs from Rust's crate (R5), the line says so.
+// match the empty text; then captures, in loops and past the first run's
+// 32 groups (§3.6), the successive matches of `find_all` and `captures_all`
+// with Rust's rule for empty ones, and `split` beside `String::split`. Each
+// line prints the pattern between slashes and the text, then what the
+// method gives, offsets in characters; a character outside printable ASCII
+// prints as `\u{hex}`. Where Nova departs from Rust's crate (R5, and
+// `Captures::len`, which counts every group), the line says so.
 
-import regex::{Regex}
+import regex::{Captures, Regex}
 
 // `s` with `\`, `"` and each control character escaped, so every line stays
 // one line.
@@ -48,6 +51,78 @@ fn show(p: String, t: String) {
     }
 }
 
+// Each group of the first match: its offsets, or `-` if it took no part.
+fn groups(c: Captures) -> String {
+    let mut out = ""
+    for i in 0..c.len() {
+        let g = match c.get(i) {
+            Some(m) => "${m.start()}..${m.end()}"
+            None => "-"
+        }
+        out = out + " " + g
+    }
+    out
+}
+
+fn caps(p: String, t: String) {
+    match Regex::new(p) {
+        Err(e) => println("/${esc(p)}/ refused: ${e.message} at ${e.at}")
+        Ok(re) => {
+            match re.captures(t) {
+                Some(c) => println("/${esc(p)}/ \"${esc(t)}\": ${c.len()} groups:${groups(c)}")
+                None => println("/${esc(p)}/ \"${esc(t)}\": none")
+            }
+        }
+    }
+}
+
+fn names(p: String, t: String, name: String) {
+    match Regex::new(p) {
+        Err(e) => println("/${esc(p)}/ refused: ${e.message} at ${e.at}")
+        Ok(re) => {
+            let found = match re.captures(t) {
+                Some(c) => {
+                    match c.name(name) {
+                        Some(m) => "${m.start()}..${m.end()} \"${esc(m.text())}\""
+                        None => "-"
+                    }
+                }
+                None => "none"
+            }
+            println("/${esc(p)}/ \"${esc(t)}\" ${name}: ${found}")
+        }
+    }
+}
+
+fn all(p: String, t: String) {
+    match Regex::new(p) {
+        Err(e) => println("/${esc(p)}/ refused: ${e.message} at ${e.at}")
+        Ok(re) => {
+            let mut spans = ""
+            for m in re.find_all(t) { spans = spans + " ${m.start()}..${m.end()}" }
+            let mut each = ""
+            for c in re.captures_all(t) { each = each + " [" + groups(c).trim() + "]" }
+            println("/${esc(p)}/ \"${esc(t)}\": find_all${spans}; captures_all${each}")
+        }
+    }
+}
+
+fn pieces(p: String, t: String) {
+    match Regex::new(p) {
+        Err(e) => println("/${esc(p)}/ refused: ${e.message} at ${e.at}")
+        Ok(re) => println("/${esc(p)}/ \"${esc(t)}\": split ${quoted(re.split(t))}")
+    }
+}
+
+fn quoted(parts: [String]) -> String {
+    let mut out = "["
+    for i in 0..parts.len() {
+        if i > 0 { out = out + ", " }
+        out = out + "\"" + esc(parts[i]) + "\""
+    }
+    out + "]"
+}
+
 fn main() {
     println("-- leftmost-first")
     show(r"a|ab", "ab")
@@ -122,4 +197,61 @@ fn main() {
     show(r"x*", "")
     show(r"a", "")
     show(r"(a+)+$", "aaaaaaaaaaaaaaaaaaaaaaaaaaaaab")
+    println("-- captures, in loops")
+    caps(r"(a)*", "aa")
+    caps(r"(a|b)*", "ab")
+    caps(r"(?:(a)|b)*", "ab")
+    caps(r"(a)|(b)", "b")
+    caps(r"(a*)+", "b")
+    caps(r"(a*)*", "b")
+    caps(r"(a?){3}", "aa")
+    caps(r"(a|)*", "aaa")
+    caps(r"()*", "")
+    caps(r"(a){0}(b)", "b")
+    // Rust's crate counts 2 groups here, dropping a last group under {0};
+    // Nova's `len` counts every group (§3.4).
+    caps(r"(b)(a){0}", "b")
+    caps(r"(é)(中)?(😀)", "aé😀")
+    caps(r"(x)", "abc")
+    names(r"(?<y>\d{4})-(?<m>\d{2})", "on 2026-12", "m")
+    names(r"(?P<y>\d{4})|(?<m>\d{2})", "12", "y")
+    names(r"(?<y>\d{4})", "2026", "z")
+    names(r"(a)", "a", "")
+    println("-- 40 groups: a second run, anchored at the match")
+    caps("x" + "(?:(a)|(b))".repeat(20), "xxabbaabbaabbaabbaabbaz")
+    println("-- successive matches")
+    all(r"a*", "baaa")
+    all(r"", "ab")
+    all(r"\b", "ab cd")
+    all(r"a|", "ab")
+    all(r"x*", "é中")
+    all(r"^", "a\nb")
+    all(r"(?m)^", "a\nb")
+    all(r"\d+", "1 22 333")
+    all(r"(\w)(\d)?", "a1 b c2")
+    all(r"a", "")
+    println("-- split, beside String::split")
+    pieces(r"\s*,\s*", "a , b,")
+    pieces(r",", "")
+    pieces(r"", "ab")
+    pieces(r"x", "axbx")
+    pieces(r"é", "aéb")
+    pieces(r"\d", "a1b22")
+    println(
+        "String::split: ${quoted("a , b,".split(","))} ${quoted("ab".split(""))} ${quoted("".split(""))}",
+    )
+    // Leftmost-first in the order a backtracking engine tries the paths, as
+    // Perl and PCRE do (the user's ruling P1 of 2026-12-05). Here Rust's
+    // crate differs: its `Hir::alternation` factors a prefix common to every
+    // branch out of the alternation (`lift_common_prefix`, regex-syntax
+    // `src/hir/mod.rs:3027`), reading `a?ab|a?bc` as `a?(?:ab|bc)`, so it
+    // tries `a?` taking the `a` with both branches before `a?` taking
+    // nothing: 0..3 on `abc`, where Nova gives 0..2; group 1 unset and group
+    // 2 at 1..2 for the second line, where Nova gives 0..1 and unset; and
+    // 0..3 for the third, where Nova gives 0..0. The oracle never writes such
+    // an alternation.
+    println("-- leftmost-first in Perl's order, where the crate lifts a common prefix")
+    show(r"a?ab|a?bc", "abc")
+    caps(r"a?(a)b|a?(b)", "ab")
+    show(r"a?\A|a?.+", "a1a")
 }
diff --git a/tests/runtime/regex_semantics.stdout b/tests/runtime/regex_semantics.stdout
index e57b7bc1..ae42f54a 100644
--- a/tests/runtime/regex_semantics.stdout
+++ b/tests/runtime/regex_semantics.stdout
@@ -66,3 +66,46 @@
 /x*/ "": true, 0..0 ""
 /a/ "": false, none
 /(a+)+$/ "aaaaaaaaaaaaaaaaaaaaaaaaaaaaab": false, none
+-- captures, in loops
+/(a)*/ "aa": 2 groups: 0..2 1..2
+/(a|b)*/ "ab": 2 groups: 0..2 1..2
+/(?:(a)|b)*/ "ab": 2 groups: 0..2 0..1
+/(a)|(b)/ "b": 3 groups: 0..1 - 0..1
+/(a*)+/ "b": 2 groups: 0..0 0..0
+/(a*)*/ "b": 2 groups: 0..0 0..0
+/(a?){3}/ "aa": 2 groups: 0..2 2..2
+/(a|)*/ "aaa": 2 groups: 0..3 2..3
+/()*/ "": 2 groups: 0..0 0..0
+/(a){0}(b)/ "b": 3 groups: 0..1 - 0..1
+/(b)(a){0}/ "b": 3 groups: 0..1 0..1 -
+/(é)(中)?(😀)/ "aé😀": 4 groups: 1..3 1..2 - 2..3
+/(x)/ "abc": none
+/(?<y>\\d{4})-(?<m>\\d{2})/ "on 2026-12" m: 8..10 "12"
+/(?P<y>\\d{4})|(?<m>\\d{2})/ "12" y: -
+/(?<y>\\d{4})/ "2026" z: -
+/(a)/ "a" : -
+-- 40 groups: a second run, anchored at the match
+/x(?:(a)|(b))(?:(a)|(b))(?:(a)|(b))(?:(a)|(b))(?:(a)|(b))(?:(a)|(b))(?:(a)|(b))(?:(a)|(b))(?:(a)|(b))(?:(a)|(b))(?:(a)|(b))(?:(a)|(b))(?:(a)|(b))(?:(a)|(b))(?:(a)|(b))(?:(a)|(b))(?:(a)|(b))(?:(a)|(b))(?:(a)|(b))(?:(a)|(b))/ "xxabbaabbaabbaabbaabbaz": 41 groups: 1..22 2..3 - - 3..4 - 4..5 5..6 - 6..7 - - 7..8 - 8..9 9..10 - 10..11 - - 11..12 - 12..13 13..14 - 14..15 - - 15..16 - 16..17 17..18 - 18..19 - - 19..20 - 20..21 21..22 -
+-- successive matches
+/a*/ "baaa": find_all 0..0 1..4; captures_all [0..0] [1..4]
+// "ab": find_all 0..0 1..1 2..2; captures_all [0..0] [1..1] [2..2]
+/\\b/ "ab cd": find_all 0..0 2..2 3..3 5..5; captures_all [0..0] [2..2] [3..3] [5..5]
+/a|/ "ab": find_all 0..1 2..2; captures_all [0..1] [2..2]
+/x*/ "é中": find_all 0..0 1..1 2..2; captures_all [0..0] [1..1] [2..2]
+/^/ "a\u{a}b": find_all 0..0; captures_all [0..0]
+/(?m)^/ "a\u{a}b": find_all 0..0 2..2; captures_all [0..0] [2..2]
+/\\d+/ "1 22 333": find_all 0..1 2..4 5..8; captures_all [0..1] [2..4] [5..8]
+/(\\w)(\\d)?/ "a1 b c2": find_all 0..2 3..4 5..7; captures_all [0..2 0..1 1..2] [3..4 3..4 -] [5..7 5..6 6..7]
+/a/ "": find_all; captures_all
+-- split, beside String::split
+/\\s*,\\s*/ "a , b,": split ["a", "b", ""]
+/,/ "": split [""]
+// "ab": split ["", "a", "b", ""]
+/x/ "axbx": split ["a", "b", ""]
+/é/ "aéb": split ["a", "b"]
+/\\d/ "a1b22": split ["a", "b", "", ""]
+String::split: ["a ", " b", ""] ["a", "b"] []
+-- leftmost-first in Perl's order, where the crate lifts a common prefix
+/a?ab|a?bc/ "abc": true, 0..2 "ab"
+/a?(a)b|a?(b)/ "ab": 3 groups: 0..2 0..1 -
+/a?\\A|a?.+/ "a1a": true, 0..0 ""
````

- [ ] **Step 3: The code.** `patch_block t3-code` (the block below).

<!-- patch t3-code -->
````diff
diff --git a/std/regex/lib.nova b/std/regex/lib.nova
index 81dafa9d..470848c6 100644
--- a/std/regex/lib.nova
+++ b/std/regex/lib.nova
@@ -4,7 +4,7 @@
 //! A program imports this module, as it imports `ui`. `import
 //! regex::{Regex}` binds the names it lists, and is the form to prefer: a
 //! module that writes `import regex` binds every public name, `Regex`,
-//! `Match` and `RegexError`, and stops building, with E0002, if it has an
+//! `Match`, `Captures` and `RegexError`, and stops building, with E0002, if it has an
 //! item or another import of one of those names, or of a name a later
 //! release adds. The name `regex` is std's, so no module or dependency of a
 //! project may take it.
@@ -43,6 +43,9 @@
 //! assert_eq(first.start(), 5) // counted in characters
 //! assert_eq(first.text(), "2026-12-05")
 //! assert(re.is_match(text), "a date")
+//! assert_eq(re.captures(text).unwrap().name("m").unwrap().text(), "12")
+//! assert_eq(re.find_all(text).len(), 2)
+//! assert_eq(re.split(text)[1], " to ")
 //!
 //! // A pattern Regex::new refuses: what is wrong, and where.
 //! match Regex::new(r"(\d+") {
@@ -241,6 +244,128 @@ impl Regex {
             },
         )
     }
+
+    /// Every match in `text`, left to right, none overlapping another.
+    ///
+    /// Each search starts where the last match ended; an empty match where
+    /// the last one ended is skipped, and the search goes on one character
+    /// later, as Rust's engine does. So `a*` on `baaa` gives an empty match
+    /// at 0 and `aaa` at 1, and an empty pattern matches between every two
+    /// characters and at both ends.
+    ///
+    /// ```
+    /// import regex::{Regex}
+    ///
+    /// let words = Regex::new(r"\w+").unwrap().find_all("one, two; three")
+    /// assert_eq(words.len(), 3)
+    /// assert_eq(words[1].text(), "two")
+    /// assert_eq(words[1].start(), 5)
+    ///
+    /// let empty = Regex::new(r"a*").unwrap().find_all("baaa")
+    /// assert_eq(empty.len(), 2)
+    /// assert_eq(empty[0].end(), 0)
+    /// assert_eq(empty[1].text(), "aaa")
+    /// ```
+    pub fn find_all(self, text: String) -> [Match] {
+        let mut vm = RxVm::new(self, text, 2)
+        let mut out = Vec::new()
+        // A byte offset and its character's index, carried from match to
+        // match, so the conversion reads each byte once.
+        let mut byte = 0
+        let mut index = 0
+        while vm.next_match() {
+            let start = index + chars_between(vm.bytes, byte, vm.found[0])
+            let end = start + chars_between(vm.bytes, vm.found[0], vm.found[1])
+            out.push(
+                Match { start: start, end: end, text: text.byte_slice(vm.found[0], vm.found[1]) },
+            )
+            byte = vm.found[1]
+            index = end
+        }
+        out.to_array()
+    }
+
+    /// The first match in `text` with its groups, or `None`.
+    ///
+    /// The match is `find`'s. A group that took part holds where it last
+    /// matched, so in `(a)*` on `aa` group 1 is the second `a`; a group
+    /// that did not is `None`.
+    ///
+    /// ```
+    /// import regex::{Regex}
+    ///
+    /// let re = Regex::new(r"(?<key>\w+)=(?<value>\w*)(;)?").unwrap()
+    /// let c = re.captures("x: size=10").unwrap()
+    /// assert_eq(c.get(0).unwrap().text(), "size=10")
+    /// assert_eq(c.name("value").unwrap().start(), 8)
+    /// assert(c.get(3).is_none(), "no `;`")
+    /// assert_eq(c.len(), 4)
+    /// ```
+    pub fn captures(self, text: String) -> Option<Captures> {
+        let mut vm = RxVm::new(self, text, capture_slots(self.groups))
+        if !vm.search(0, false) { return None }
+        let index = chars_between(vm.bytes, 0, vm.found[0])
+        Some(vm.captures(self, text, index))
+    }
+
+    /// Every match in `text` with its groups, left to right.
+    ///
+    /// The matches are `find_all`'s, each with its groups as `captures`
+    /// gives them.
+    ///
+    /// ```
+    /// import regex::{Regex}
+    ///
+    /// let pairs = Regex::new(r"(\w)=(\d)").unwrap().captures_all("a=1 b=2")
+    /// assert_eq(pairs.len(), 2)
+    /// assert_eq(pairs[1].get(1).unwrap().text(), "b")
+    /// assert_eq(pairs[1].get(2).unwrap().text(), "2")
+    /// ```
+    pub fn captures_all(self, text: String) -> [Captures] {
+        let mut vm = RxVm::new(self, text, capture_slots(self.groups))
+        let mut out = Vec::new()
+        let mut byte = 0
+        let mut index = 0
+        while vm.next_match() {
+            let start = index + chars_between(vm.bytes, byte, vm.found[0])
+            byte = vm.found[0]
+            index = start
+            out.push(vm.captures(self, text, start))
+        }
+        out.to_array()
+    }
+
+    /// The pieces of `text` between the matches, left to right.
+    ///
+    /// The text before the first match, between each two, and after the
+    /// last, each kept even when empty, as Rust's `split` gives them. It
+    /// differs from `String::split` on an empty separator: an empty pattern
+    /// splits `"ab"` into `""`, `"a"`, `"b"` and `""`, and `""` into one
+    /// empty piece, where `"ab".split("")` gives the characters alone and
+    /// `"".split("")` gives no piece.
+    ///
+    /// ```
+    /// import regex::{Regex}
+    ///
+    /// let re = Regex::new(r"\s*,\s*").unwrap()
+    /// let parts = re.split("a , b,")
+    /// assert_eq(parts.len(), 3)
+    /// assert_eq(parts[0], "a")
+    /// assert_eq(parts[1], "b")
+    /// assert_eq(parts[2], "")
+    /// assert_eq(Regex::new("").unwrap().split("ab").len(), 4)
+    /// ```
+    pub fn split(self, text: String) -> [String] {
+        let mut vm = RxVm::new(self, text, 2)
+        let mut out = Vec::new()
+        let mut last = 0
+        while vm.next_match() {
+            out.push(text.byte_slice(last, vm.found[0]))
+            last = vm.found[1]
+        }
+        out.push(text.byte_slice(last, vm.n))
+        out.to_array()
+    }
 }
 
 /// A match: where it starts and ends, in characters, and the text it covers.
@@ -257,6 +382,40 @@ impl Match {
     pub fn text(self) -> String { self.text }
 }
 
+/// A match with its groups: group 0 is the whole match, then each `(` in order.
+pub record Captures { text: String, bytes: [Int], index: [Int], names: [String] }
+
+impl Captures {
+    /// Group `i`'s match, or `None` if it did not take part or does not exist.
+    pub fn get(self, i: Int) -> Option<Match> {
+        if i < 0 || 2 * i >= self.bytes.len() || self.bytes[2 * i] < 0 { return None }
+        Some(
+            Match {
+                start: self.index[2 * i],
+                end: self.index[2 * i + 1],
+                text: self.text.byte_slice(self.bytes[2 * i], self.bytes[2 * i + 1]),
+            },
+        )
+    }
+
+    /// The match of the group named `name`, or `None`, as `get`.
+    pub fn name(self, name: String) -> Option<Match> {
+        let mut i = 1
+        while i < self.names.len() {
+            if self.names[i] == name && name != "" { return self.get(i) }
+            i = i + 1
+        }
+        None
+    }
+
+    /// The number of groups, group 0 included.
+    ///
+    /// Every group of the pattern counts, one that never takes part, as
+    /// under `{0}`, among them, so `get(i)` for each `i` below it is a
+    /// group, and any other `i` gives `None`.
+    pub fn len(self) -> Int { self.names.len() }
+}
+
 // The characters `escape` puts a `\` before: Rust's `is_meta_character`
 // (crate `regex-syntax/src/lib.rs:262-268`).
 fn is_meta(c: Char) -> Bool {
@@ -1760,6 +1919,47 @@ impl RxVm {
         before == after
     }
 
+    // The groups of the match in `found`, whose first character is the
+    // text's `index`th, as a `Captures`. A run keeps at most 64 slots, group
+    // 0 and 31 more (§3.6); each further 32 groups take one more run,
+    // anchored at the match's start, keeping their own slots: a thread's
+    // priority never depends on its slots, so each run ends on the thread
+    // the first one did.
+    fn captures(mut self, re: Regex, text: String, index: Int) -> Captures {
+        let total = 2 * (re.groups + 1)
+        let mut bytes = [-1; total]
+        let start = self.found[0]
+        let mut k = 0
+        while k < self.slots {
+            bytes[k] = self.found[k]
+            k = k + 1
+        }
+        let mut base = self.slots
+        while base < total {
+            self.base = base
+            let mut j = 0
+            while j < self.slots {
+                self.found[j] = -1
+                j = j + 1
+            }
+            self.search(start, true)
+            j = 0
+            while j < self.slots && base + j < total {
+                bytes[base + j] = self.found[j]
+                j = j + 1
+            }
+            base = base + self.slots
+        }
+        self.base = 0
+        let mut chars = [-1; total]
+        k = 0
+        while k < total {
+            if bytes[k] >= 0 { chars[k] = index + chars_between(self.bytes, start, bytes[k]) }
+            k = k + 1
+        }
+        Captures { text: text, bytes: bytes, index: chars, names: re.names }
+    }
+
     // The width of the character at byte `at`, from its first byte.
     fn width_at(self, at: Int) -> Int {
         let b0 = bytes_at(self.bytes, at)
@@ -1787,6 +1987,10 @@ impl RxVm {
     }
 }
 
+// The slots a capture run keeps for a pattern of `groups` groups, group 0
+// aside: every group's two, up to 64 (§3.6).
+fn capture_slots(groups: Int) -> Int { smaller(2 * (groups + 1), 64) }
+
 // Whether the byte `b` is an ASCII word character, `[0-9A-Za-z_]` (R5).
 fn is_word_byte(b: Int) -> Bool {
     (b >= 48 && b <= 57) || (b >= 65 && b <= 90) || b == 95 || (b >= 97 && b <= 122)
````

- [ ] **Step 4: Run.** As Task 1, Step 4 (prefix `s3`, `sh-3.txt`).
  Expected: `1330 1 8` (130 s), `2 0 0`, `1579 0 1` (222 s): `2911 1 9
  117` (the oracle 7.60 s); `SH` 73 passed in about 187 s (187.45 s);
  `dedup.py` before the third run (5 removed, 8,776 to 9,149 MiB), the
  lowest reading 6,687 MiB, right after it. Then `cleantmp`.
- [ ] **Step 5: The checks,** as Task 1, Step 5.
- [ ] **Step 6: Commit.** `git add -A`; `git status --short` lists 4 `A`
  and 5 `M`; `git commit -F "$P/exec64/msg-64-t3.txt"`. `git diff --stat
  54fb64d6 HEAD -- . ':(exclude)docs/superpowers'` prints nothing.

### Task 4: replace and replace_all

**Files:** create `tests/runtime/regex_replace.nova` and `.stdout` and
`regex_api.nova` and `.stdout` (every public item once; its escape line
part 4's, ruling (f)); modify `std/regex/lib.nova` (`replace`,
`replace_all`, the replacement's reading), `regex_oracle.rs` (the
replacements and `escape`), the check cases (two calls), the snapshot,
`run_tests.rs`, `wasm_tests.rs` and `index_complete.rs`.

- [ ] **Step 1: The message.**

```sh
cat > "$P/exec64/msg-64-t4.txt" <<'EOF'
std/regex: replace and replace_all

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

- [ ] **Step 2: The tests, and their failure.** `patch_block t4-tests`,
  then as Task 3, Step 2 (the prefix `t4`, `sh-4t.txt`). Expected: the
  build `Finished`; `exit 0`; then `exit 101`, `6 4 0 2`:
  `regex_replace_runs`, `regex_api_runs` and their two `gate::` twins
  FAILED, and exactly:

  ```
        8 error[E0014]: no method `replace_all` on type `Regex`
        8 error[E0014]: no method `replace` on type `Regex`
  ```

  then `exit 101`, `0 1 0 1`, with 2 of each; then `exit 101`, `2 2 0 2` (the
  snapshot; `regex_replace` does not check cleanly); `0`; and `SH` 73
  passed (183.63 s): the check cases' two new calls pass on both sides
  alike, both refusing them (decision 25; their red is S23's for the WASM
  case, S28's and S29's for the native one).

<!-- patch t4-tests -->
````diff
diff --git a/crates/nova-cli/tests/regex_oracle.rs b/crates/nova-cli/tests/regex_oracle.rs
index 1d4b23e6..e2951a48 100644
--- a/crates/nova-cli/tests/regex_oracle.rs
+++ b/crates/nova-cli/tests/regex_oracle.rs
@@ -23,7 +23,10 @@
 //! Per text, the answers compared: `is_match`, `find`, each group of
 //! `captures` up to Nova's `len()` (the crate's `get` past its own count is
 //! `None`), every `find_all` span, each match's groups from `captures_all`,
-//! and `split`'s pieces. Every case goes into one Nova program, run by
+//! `split`'s pieces, `Regex::escape` of the text, and `replace` and
+//! `replace_all` with two replacements in Rust's own syntax, one from a
+//! fixed list and one drawn from `$`, `{`, `}`, digits, letters and `+`
+//! (§3.5). Every case goes into one Nova program, run by
 //! `nova run` and, built with `--target wasm`, under Node (skipped without
 //! Node unless `NOVA_REQUIRE_NODE=1`); each output must equal the crate's,
 //! line for line.
@@ -86,10 +89,45 @@ const TEXT_CHARS: [char; 15] = [
     'a', 'b', 'c', 'x', 'A', 'B', '0', '1', '_', ' ', '-', '.', '\n', 'a', 'b',
 ];
 
-/// The generator's state: the seed's stream and the next group name.
+/// Replacements in Rust's syntax (spec §3.5), each case taking one: group
+/// numbers and names, braced or not, `$$`, a name run on past a number,
+/// `${+1}`, an unclosed `${`, a `$` before another character or at the
+/// end, an empty braced name, a group that may not exist.
+const TEMPLATES: [&str; 20] = [
+    "$0",
+    "[$1]",
+    "<${1}>",
+    "$2$1",
+    "${n1}|$n2",
+    "$$",
+    "$1a",
+    "${1}a",
+    "${+1}",
+    "${",
+    "x$",
+    "$-$ $é",
+    "${}",
+    "$01",
+    "${n1",
+    "$$1",
+    "$0$0",
+    "",
+    "-",
+    "$3${4}$9",
+];
+
+/// The characters of a drawn replacement.
+const TEMPLATE_CHARS: [char; 13] = [
+    '$', '$', '{', '}', '0', '1', '2', 'n', 'a', '+', '-', '_', 'é',
+];
+
+/// The generator's state: the seed's stream, the next group name, and a
+/// second stream for the replacements, so that drawing them leaves the
+/// patterns and texts as they were.
 struct Gen {
     rng: SplitMix64,
     names: usize,
+    templates: SplitMix64,
 }
 
 impl Gen {
@@ -97,9 +135,21 @@ impl Gen {
         Self {
             rng: SplitMix64(seed),
             names: 0,
+            templates: SplitMix64(!seed),
         }
     }
 
+    /// Two replacements: one of [`TEMPLATES`] and one of 0 to 6 characters
+    /// drawn from [`TEMPLATE_CHARS`].
+    fn templates(&mut self) -> Vec<String> {
+        let fixed = TEMPLATES[self.templates.below(TEMPLATES.len())].to_string();
+        let n = self.templates.below(7);
+        let drawn = (0..n)
+            .map(|_| TEMPLATE_CHARS[self.templates.below(TEMPLATE_CHARS.len())])
+            .collect();
+        vec![fixed, drawn]
+    }
+
     /// A pattern: an alternation at depth 0, groups nested at most 4 deep.
     fn pattern(&mut self) -> String {
         self.names = 0;
@@ -381,11 +431,13 @@ const DEFECTS: [(&str, &str); 7] = [
     ("", "x{3,2}"),
 ];
 
-/// One case: a tag, a pattern and the texts it is matched against.
+/// One case: a tag, a pattern, the texts it is matched against and the
+/// replacements given to `replace` and `replace_all` on each.
 struct Case {
     tag: String,
     pattern: String,
     texts: Vec<String>,
+    templates: Vec<String>,
 }
 
 /// Every case of a seed: the corpus, the non-ASCII set, the invalid
@@ -400,6 +452,7 @@ fn cases(seed: u64) -> (Vec<Case>, Vec<Case>) {
             tag: format!("c{i}"),
             pattern,
             texts,
+            templates: g.templates(),
         });
     }
     for (i, p) in NON_ASCII_PATTERNS.iter().enumerate() {
@@ -407,6 +460,7 @@ fn cases(seed: u64) -> (Vec<Case>, Vec<Case>) {
             tag: format!("u{i}"),
             pattern: (*p).to_string(),
             texts: NON_ASCII_TEXTS.iter().map(|t| (*t).to_string()).collect(),
+            templates: g.templates(),
         });
     }
     for (i, p) in INVALID.iter().enumerate() {
@@ -414,6 +468,7 @@ fn cases(seed: u64) -> (Vec<Case>, Vec<Case>) {
             tag: format!("e{i}"),
             pattern: (*p).to_string(),
             texts: vec![String::new()],
+            templates: g.templates(),
         });
     }
     for i in 0..DEFECTS.len() * 4 {
@@ -423,6 +478,7 @@ fn cases(seed: u64) -> (Vec<Case>, Vec<Case>) {
             tag: format!("d{i}"),
             pattern,
             texts: vec![String::new()],
+            templates: g.templates(),
         });
     }
     let mut soup = Vec::new();
@@ -433,6 +489,7 @@ fn cases(seed: u64) -> (Vec<Case>, Vec<Case>) {
             tag: format!("s{i}"),
             pattern,
             texts,
+            templates: g.templates(),
         });
     }
     (fixed, soup)
@@ -463,8 +520,9 @@ fn nova_string(s: &str) -> String {
 /// The Nova program that runs every case, a function per hundred cases.
 /// Each text's line holds `is_match`, `find`, every group of `captures`
 /// up to its `len()`, every `find_all` span, each match's groups from
-/// `captures_all`, and `split`'s pieces; a `!` after a match marks a
-/// `text()` that is not the text between its offsets.
+/// `captures_all`, `split`'s pieces, `Regex::escape` of the text, and
+/// `replace` and `replace_all` with each replacement; a `!` after a match
+/// marks a `text()` that is not the text between its offsets.
 fn program(cases: &[&Case]) -> String {
     let mut s = String::from(
         "// Generated by crates/nova-cli/tests/regex_oracle.rs.\n\
@@ -495,7 +553,7 @@ fn program(cases: &[&Case]) -> String {
          \x20   out\n\
          }\n\
          \n\
-         fn run(tag: String, p: String, ts: [String]) {\n\
+         fn run(tag: String, p: String, ts: [String], rs: [String]) {\n\
          \x20   match Regex::new(p) {\n\
          \x20       Err(_) => println(\"${tag} err\")\n\
          \x20       Ok(re) => {\n\
@@ -515,7 +573,12 @@ fn program(cases: &[&Case]) -> String {
          \x20               for x in re.captures_all(t) { k = k + \" [\" + groups(x, t) + \"]\" }\n\
          \x20               let mut sp = \"\"\n\
          \x20               for x in re.split(t) { sp = sp + \"|\" + piece(x) }\n\
-         \x20               println(\"${tag}.${j} ${re.is_match(t)} ${f} c=${c} a=${a} k=${k} s=${sp}\")\n\
+         \x20               let mut rp = \"\"\n\
+         \x20               for r in rs {\n\
+         \x20                   rp = rp + \" r=\" + piece(re.replace(t, r)) + \" R=\" + piece(re.replace_all(t, r))\n\
+         \x20               }\n\
+         \x20               let e = piece(Regex::escape(t))\n\
+         \x20               println(\"${tag}.${j} ${re.is_match(t)} ${f} c=${c} a=${a} k=${k} s=${sp} e=${e}${rp}\")\n\
          \x20           }\n\
          \x20       }\n\
          \x20   }\n\
@@ -526,12 +589,14 @@ fn program(cases: &[&Case]) -> String {
         let _ = writeln!(s, "\nfn part{k}() {{");
         for c in chunk.iter() {
             let texts: Vec<String> = c.texts.iter().map(|t| nova_string(t)).collect();
+            let templates: Vec<String> = c.templates.iter().map(|t| nova_string(t)).collect();
             let _ = writeln!(
                 s,
-                "    run(\"{}\", {}, [{}])",
+                "    run(\"{}\", {}, [{}], [{}])",
                 c.tag,
                 nova_string(&c.pattern),
-                texts.join(", ")
+                texts.join(", "),
+                templates.join(", ")
             );
         }
         s.push_str("}\n");
@@ -613,6 +678,12 @@ fn groups(t: &str, c: &regex::Captures, n: usize) -> String {
     out
 }
 
+/// `s` with each `\n` written as `\` and `n`, as the program's `piece`
+/// writes it, so a line stays one line.
+fn escaped(s: &str) -> String {
+    s.replace('\n', "\\n")
+}
+
 /// The crate's lines for `case`, as the program prints Nova's.
 fn expected(case: &Case) -> Vec<String> {
     let re = match regex::Regex::new(&case.pattern) {
@@ -638,12 +709,21 @@ fn expected(case: &Case) -> Vec<String> {
             .captures_iter(t)
             .map(|x| format!(" [{}]", groups(t, &x, n)))
             .collect();
-        let sp: String = re
-            .split(t)
-            .map(|x| format!("|{}", x.replace('\n', "\\n")))
+        let sp: String = re.split(t).map(|x| format!("|{}", escaped(x))).collect();
+        let rp: String = case
+            .templates
+            .iter()
+            .map(|r| {
+                format!(
+                    " r={} R={}",
+                    escaped(&re.replace(t, r.as_str())),
+                    escaped(&re.replace_all(t, r.as_str()))
+                )
+            })
             .collect();
+        let e = escaped(&regex::escape(t));
         lines.push(format!(
-            "{}.{j} {} {f} c={c} a={a} k={k} s={sp}",
+            "{}.{j} {} {f} c={c} a={a} k={k} s={sp} e={e}{rp}",
             case.tag,
             re.is_match(t)
         ));
diff --git a/crates/nova-cli/tests/run_tests.rs b/crates/nova-cli/tests/run_tests.rs
index 8cb453d8..17c3de42 100644
--- a/crates/nova-cli/tests/run_tests.rs
+++ b/crates/nova-cli/tests/run_tests.rs
@@ -13066,6 +13066,21 @@ fn regex_semantics_runs() {
     golden_three_ways("regex_semantics", false);
 }
 
+/// `std/regex`'s replacements (6.4 spec §3.5): `replace` and `replace_all`
+/// with Rust's `$` forms, each rule on its own line, every answer the
+/// crate's, also under GC stress.
+#[test]
+fn regex_replace_runs() {
+    golden_three_ways("regex_replace", true);
+}
+
+/// `std/regex`'s API (6.4 spec §3.4): every public item once, offsets in
+/// characters, and `split` beside `String::split`, also under GC stress.
+#[test]
+fn regex_api_runs() {
+    golden_three_ways("regex_api", true);
+}
+
 /// `iter` and `slice` on arrays, and `Vec`'s `to_array`, `from_array`, `at`
 /// and `last` (5.0 spec §5.5), also under GC stress.
 #[test]
diff --git a/crates/nova-cli/tests/selfhost/cases/check-wasm/regex_api.nova b/crates/nova-cli/tests/selfhost/cases/check-wasm/regex_api.nova
index d1adf512..39b0e842 100644
--- a/crates/nova-cli/tests/selfhost/cases/check-wasm/regex_api.nova
+++ b/crates/nova-cli/tests/selfhost/cases/check-wasm/regex_api.nova
@@ -38,6 +38,8 @@ fn main() {
             }
             println("${re.captures_all(text).len()}")
             println("${re.split(text).len()}")
+            println(re.replace(text, r"${1}/$y"))
+            println(re.replace_all(text, "$2/$1"))
         }
         Err(e) => println(refused(e))
     }
diff --git a/crates/nova-cli/tests/selfhost/cases/check/regex_api.nova b/crates/nova-cli/tests/selfhost/cases/check/regex_api.nova
index 4bd5a290..e8e7ab5d 100644
--- a/crates/nova-cli/tests/selfhost/cases/check/regex_api.nova
+++ b/crates/nova-cli/tests/selfhost/cases/check/regex_api.nova
@@ -38,6 +38,8 @@ fn main() {
             }
             println("${re.captures_all(text).len()}")
             println("${re.split(text).len()}")
+            println(re.replace(text, r"${1}/$y"))
+            println(re.replace_all(text, "$2/$1"))
         }
         Err(e) => println(refused(e))
     }
diff --git a/crates/nova-cli/tests/snapshots/stability__std_regex.snap b/crates/nova-cli/tests/snapshots/stability__std_regex.snap
index 13c0a2ae..24d14681 100644
--- a/crates/nova-cli/tests/snapshots/stability__std_regex.snap
+++ b/crates/nova-cli/tests/snapshots/stability__std_regex.snap
@@ -25,6 +25,8 @@ pub record Regex
     pub fn find_all(self, text: String) -> [Match]
     pub fn is_match(self, text: String) -> Bool
     pub fn new(pattern: String) -> Result<Regex, RegexError>
+    pub fn replace(self, text: String, replacement: String) -> String
+    pub fn replace_all(self, text: String, replacement: String) -> String
     pub fn split(self, text: String) -> [String]
 pub record RegexError
   pub message: String
diff --git a/crates/nova-cli/tests/wasm_tests.rs b/crates/nova-cli/tests/wasm_tests.rs
index 309b6511..aed05897 100644
--- a/crates/nova-cli/tests/wasm_tests.rs
+++ b/crates/nova-cli/tests/wasm_tests.rs
@@ -2170,7 +2170,9 @@ mod gate {
         // C's `fmod`.
         float_remainder,
         // `std/regex` (6.4): Nova over existing MIR, so WASM needs nothing.
+        regex_api,
         regex_errors,
+        regex_replace,
         regex_semantics,
         regex_syntax,
     );
diff --git a/crates/nova-driver/tests/index_complete.rs b/crates/nova-driver/tests/index_complete.rs
index bfbece53..f149e095 100644
--- a/crates/nova-driver/tests/index_complete.rs
+++ b/crates/nova-driver/tests/index_complete.rs
@@ -255,8 +255,9 @@ fn every_name_in_the_corpora_is_indexed() {
     // 173 after `ordered_map`; 175 after `process_run` and `process_env`;
     // 186 after 6.3 added `extern_libm`, 187 after `float_remainder`, 188
     // after `std_bodies_keep_their_impls`; 189 after 6.4 added
-    // `regex_errors`, 191 after `regex_syntax` and `regex_semantics`.
-    assert_eq!(programs.len(), 191, "{programs:#?}");
+    // `regex_errors`, 191 after `regex_syntax` and `regex_semantics`, 193
+    // after `regex_replace` and `regex_api`.
+    assert_eq!(programs.len(), 193, "{programs:#?}");
     let mut files = 0;
     let mut failures: Vec<String> = Vec::new();
     for (k, path) in programs.iter().enumerate() {
@@ -289,8 +290,9 @@ fn every_name_in_the_corpora_is_indexed() {
     // native std's 22, `std/ui/ssr` among them; 220 after 6.3 added
     // `extern_libm`, 221 after `float_remainder`, 222 after
     // `std_bodies_keep_their_impls`; 223 after 6.4's `std/regex`, 224 after
-    // `regex_errors`, 226 after `regex_syntax` and `regex_semantics`.
-    assert_eq!(files, 226);
+    // `regex_errors`, 226 after `regex_syntax` and `regex_semantics`, 228
+    // after `regex_replace` and `regex_api`.
+    assert_eq!(files, 228);
     failures.sort();
     failures.dedup();
     assert!(
diff --git a/tests/runtime/regex_api.nova b/tests/runtime/regex_api.nova
new file mode 100644
index 00000000..d259f156
--- /dev/null
+++ b/tests/runtime/regex_api.nova
@@ -0,0 +1,75 @@
+// std/regex's API (6.4, spec
+// docs/superpowers/specs/2026-12-05-phase-6-4-std-regex-design.md §3.4, §5
+// item 1): every public item once, `Regex::new`, `Regex::escape`, `as_str`,
+// `is_match`, `find`, `find_all`, `captures`, `captures_all`, `replace`,
+// `replace_all` and `split`; `Match`'s `start`, `end` and `text`;
+// `Captures`' `get`, `name` and `len`; `RegexError`'s `message` and `at`;
+// then `split` beside `String::split`. Offsets count characters: the `é` of
+// the text is one.
+
+import regex::{Captures, Match, Regex, RegexError}
+
+fn span(m: Match) -> String { "${m.start()}..${m.end()} \"${m.text()}\"" }
+
+fn opt(m: Option<Match>) -> String {
+    match m {
+        Some(x) => span(x)
+        None => "none"
+    }
+}
+
+fn pair(c: Captures) -> String { "${opt(c.name("key"))} ${opt(c.get(2))}" }
+
+fn quoted(parts: [String]) -> String {
+    let mut out = "["
+    for i in 0..parts.len() {
+        if i > 0 { out = out + ", " }
+        out = out + "\"" + parts[i] + "\""
+    }
+    out + "]"
+}
+
+fn describe(e: RegexError) -> String { "${e.message} at ${e.at}" }
+
+fn main() {
+    let re = Regex::new(r"(?<key>[a-z]+)=(?<value>\d+)").unwrap()
+    let text = "size=10, état=2, depth=300"
+    println("as_str: ${re.as_str()}")
+    println("is_match: ${re.is_match(text)} ${re.is_match("none")}")
+    println("find: ${opt(re.find(text))}")
+    println("find, no match: ${opt(re.find("none"))}")
+    let mut spans = ""
+    for m in re.find_all(text) { spans = spans + " " + span(m) }
+    println("find_all:${spans}")
+    match re.captures(text) {
+        Some(c) => {
+            println("captures: len ${c.len()}, get(0) ${opt(c.get(0))}, get(1) ${opt(c.get(1))}")
+            println(
+                "captures: name(\"value\") ${opt(c.name("value"))}, name(\"nope\") ${opt(c.name("nope"))}",
+            )
+            println("captures: get(3) ${opt(c.get(3))}, get(-1) ${opt(c.get(-1))}")
+        }
+        None => println("captures: none")
+    }
+    println("captures, no match: ${re.captures("none").is_none()}")
+    let mut pairs = ""
+    for c in re.captures_all(text) { pairs = pairs + " [" + pair(c) + "]" }
+    println("captures_all:${pairs}")
+    println("replace: ${re.replace(text, r"${value}:${key}")}")
+    println("replace_all: ${re.replace_all(text, "$2:$1")}")
+    println("split: ${quoted(re.split(text))}")
+    println("escape: ${Regex::escape("a.b*c (d) #&-~")}")
+    match Regex::new(r"a{3,2}") {
+        Ok(_) => println("a{3,2} accepted")
+        Err(e) => println("RegexError: ${describe(e)}")
+    }
+    println("-- split beside String::split")
+    let comma = Regex::new(",").unwrap()
+    let empty = Regex::new("").unwrap()
+    println("Regex \",\" on \"a , b,\": ${quoted(comma.split("a , b,"))}")
+    println("String \",\" on \"a , b,\": ${quoted("a , b,".split(","))}")
+    println("Regex \"\" on \"ab\": ${quoted(empty.split("ab"))}")
+    println("String \"\" on \"ab\": ${quoted("ab".split(""))}")
+    println("Regex \"\" on \"\": ${quoted(empty.split(""))}")
+    println("String \"\" on \"\": ${quoted("".split(""))}")
+}
diff --git a/tests/runtime/regex_api.stdout b/tests/runtime/regex_api.stdout
new file mode 100644
index 00000000..4f0df953
--- /dev/null
+++ b/tests/runtime/regex_api.stdout
@@ -0,0 +1,22 @@
+as_str: (?<key>[a-z]+)=(?<value>\d+)
+is_match: true false
+find: 0..7 "size=10"
+find, no match: none
+find_all: 0..7 "size=10" 10..15 "tat=2" 17..26 "depth=300"
+captures: len 3, get(0) 0..7 "size=10", get(1) 0..4 "size"
+captures: name("value") 5..7 "10", name("nope") none
+captures: get(3) none, get(-1) none
+captures, no match: true
+captures_all: [0..4 "size" 5..7 "10"] [10..13 "tat" 14..15 "2"] [17..22 "depth" 23..26 "300"]
+replace: 10:size, état=2, depth=300
+replace_all: 10:size, é2:tat, 300:depth
+split: ["", ", é", ", ", ""]
+escape: a\.b\*c \(d\) \#\&\-\~
+RegexError: invalid repetition count range, the start must be <= the end at 1
+-- split beside String::split
+Regex "," on "a , b,": ["a ", " b", ""]
+String "," on "a , b,": ["a ", " b", ""]
+Regex "" on "ab": ["", "a", "b", ""]
+String "" on "ab": ["a", "b"]
+Regex "" on "": ["", ""]
+String "" on "": []
diff --git a/tests/runtime/regex_replace.nova b/tests/runtime/regex_replace.nova
new file mode 100644
index 00000000..b4e942e0
--- /dev/null
+++ b/tests/runtime/regex_replace.nova
@@ -0,0 +1,113 @@
+// std/regex's replacements (6.4, spec
+// docs/superpowers/specs/2026-12-05-phase-6-4-std-regex-design.md §3.5,
+// R10): `replace` and `replace_all` with Rust's `$` forms, each rule of
+// §3.5 on its own line: `$$`, `$1a` naming a group `1a`, `${1}a`, `${+1}`,
+// an unclosed `${`, a `$` before another character or at the end, a group
+// or name that does not exist, a group that did not take part, and the
+// matches `replace_all` takes, empty ones among them. Each line prints the
+// pattern and the replacement between slashes, the text, then what
+// `replace` and `replace_all` give; a character outside printable ASCII
+// prints as `\u{hex}`. Every answer is the `regex` crate's.
+
+import regex::{Regex}
+
+// `s` with `\`, `"` and each control character escaped, so every line stays
+// one line.
+fn esc(s: String) -> String {
+    let mut out = ""
+    for c in s.chars() {
+        let v = c.to_int()
+        if c == '\\' {
+            out = out + "\\\\"
+        } else if c == '"' {
+            out = out + "\\\""
+        } else if v < 32 || v == 127 {
+            out = out + "\\u{" + hex(v) + "}"
+        } else {
+            out = out + string_from_chars([c])
+        }
+    }
+    out
+}
+
+fn hex(v: Int) -> String {
+    let digits = "0123456789abcdef".chars()
+    if v < 16 { return string_from_chars([digits[v]]) }
+    hex(v / 16) + string_from_chars([digits[v % 16]])
+}
+
+fn show(p: String, r: String, t: String) {
+    match Regex::new(p) {
+        Err(e) => println("/${esc(p)}/ refused: ${e.message} at ${e.at}")
+        Ok(re) => {
+            let one = esc(re.replace(t, r))
+            let every = esc(re.replace_all(t, r))
+            println("/${esc(p)}/ /${esc(r)}/ \"${esc(t)}\": \"${one}\", all \"${every}\"")
+        }
+    }
+}
+
+fn main() {
+    println("-- numbers and names")
+    show(r"(\w+)@(\w+)", r"$2 at $1", "ann@home bob@work")
+    show(r"(\w+)@(\w+)", r"${2} at ${1}", "ann@home bob@work")
+    show(r"(?<user>\w+)@(?<host>\w+)", r"$host/$user", "ann@home bob@work")
+    show(r"(?<user>\w+)@(?<host>\w+)", r"${host}/${user}", "ann@home bob@work")
+    show(r"(?P<user>\w+)@(?P<host>\w+)", r"[$0] [${0}]", "ann@home")
+    show(r"(\d)", r"<$01> <${01}>", "x5y")
+    show(r"(?<n1>\d)", r"<$n1> <${n1}>", "x5y")
+    println("-- $$")
+    show(r"(\d+)", r"$$", "a1b22")
+    show(r"(\d+)", r"$$$1", "a1b22")
+    show(r"(\d+)", r"$$$$", "a1")
+    show(r"(\d+)", r"$${1}", "a1")
+    println("-- the longest run of letters, digits and _")
+    show(r"(\d)", r"$1a", "x5y")
+    show(r"(\d)", r"${1}a", "x5y")
+    show(r"(?<y>\d+)", r"$y_", "2026")
+    show(r"(?<y>\d+)", r"${y}_", "2026")
+    show(r"(?<y>\d+)", r"$y-$y.$y $y", "2026")
+    println(r"-- ${+1}, and other braced references that are not numbers")
+    show(r"(\d)", r"${+1}", "x5y")
+    show(r"(\d)", r"<${-1}>", "x5y")
+    show(r"(\d)", r"<${+}>", "x5y")
+    show(r"(\d)", r"<${ 1}>", "x5y")
+    show(r"(\d)", r"<${1a}>", "x5y")
+    show(r"(\d)", r"<${}>", "x5y")
+    show(r"(\d)", r"<${a$b}>", "x5y")
+    println(r"-- an unclosed ${, and a $ before another character or at the end")
+    show(r"(\d)", r"${1", "x5y")
+    show(r"(\d)", r"$1${", "x5y")
+    show(r"(\d)", r"${1$1", "x5y")
+    show(r"(\d)", r"$1$", "x5y")
+    show(r"(\d)", r"$", "x5y")
+    show(r"(\d)", r"$-$.$ $é$+1", "x5y")
+    println("-- a group or name that does not exist, a group that took no part")
+    show(r"(\d)", r"[$2]", "x5y")
+    show(r"(\d)", r"[${9}]", "x5y")
+    show(r"\d", r"[$1]", "x5y")
+    show(r"(?<d>\d)", r"[$e] [${e}] [$d]", "x5y")
+    show(r"(\d)", r"[$99999999999999999999999]", "x5y")
+    show(r"(\d)", r"[${99999999999999999999999}]", "x5y")
+    show(r"(a)|(b)", r"[$1|$2]", "ab")
+    show(r"(a)?b", r"[$1]", "b ab")
+    println("-- the matches replaced")
+    show(r"x", r"y", "abc")
+    show(r"", r"-", "ab")
+    show(r"", r"-", "")
+    show(r"a*", r"[$0]", "baaa")
+    show(r"$", r"!", "ab")
+    show(r"\b", r"|", "ab cd")
+    show(r"é(.)", r"<$1>", "aébéc")
+    show(r"中", r"$0$0", "中文中")
+    show(r"(?m)^", r"> ", "a\nb")
+    show(r"(?i)ab", r"_", "aB Ab ab")
+    show("x" + "(?:(a)|(b))".repeat(20), r"$1/$36/$39/${41}", "xxabbaabbaabbaabbaabbaz")
+    println("-- a replacement without $, and one in a normal string")
+    show(r"\s+", " ", "a  b \t c")
+    show(r"(\d)", "<$1>", "x5y")
+    // In a normal string `${1}` is an interpolation: the replacement is the
+    // string `1`. A raw string keeps it as written.
+    show(r"(\d)", "${1}", "x5y")
+    show(r"(\d)", r"${1}", "x5y")
+}
diff --git a/tests/runtime/regex_replace.stdout b/tests/runtime/regex_replace.stdout
new file mode 100644
index 00000000..25f53f85
--- /dev/null
+++ b/tests/runtime/regex_replace.stdout
@@ -0,0 +1,60 @@
+-- numbers and names
+/(\\w+)@(\\w+)/ /$2 at $1/ "ann@home bob@work": "home at ann bob@work", all "home at ann work at bob"
+/(\\w+)@(\\w+)/ /${2} at ${1}/ "ann@home bob@work": "home at ann bob@work", all "home at ann work at bob"
+/(?<user>\\w+)@(?<host>\\w+)/ /$host/$user/ "ann@home bob@work": "home/ann bob@work", all "home/ann work/bob"
+/(?<user>\\w+)@(?<host>\\w+)/ /${host}/${user}/ "ann@home bob@work": "home/ann bob@work", all "home/ann work/bob"
+/(?P<user>\\w+)@(?P<host>\\w+)/ /[$0] [${0}]/ "ann@home": "[ann@home] [ann@home]", all "[ann@home] [ann@home]"
+/(\\d)/ /<$01> <${01}>/ "x5y": "x<5> <5>y", all "x<5> <5>y"
+/(?<n1>\\d)/ /<$n1> <${n1}>/ "x5y": "x<5> <5>y", all "x<5> <5>y"
+-- $$
+/(\\d+)/ /$$/ "a1b22": "a$b22", all "a$b$"
+/(\\d+)/ /$$$1/ "a1b22": "a$1b22", all "a$1b$22"
+/(\\d+)/ /$$$$/ "a1": "a$$", all "a$$"
+/(\\d+)/ /$${1}/ "a1": "a${1}", all "a${1}"
+-- the longest run of letters, digits and _
+/(\\d)/ /$1a/ "x5y": "xy", all "xy"
+/(\\d)/ /${1}a/ "x5y": "x5ay", all "x5ay"
+/(?<y>\\d+)/ /$y_/ "2026": "", all ""
+/(?<y>\\d+)/ /${y}_/ "2026": "2026_", all "2026_"
+/(?<y>\\d+)/ /$y-$y.$y $y/ "2026": "2026-2026.2026 2026", all "2026-2026.2026 2026"
+-- ${+1}, and other braced references that are not numbers
+/(\\d)/ /${+1}/ "x5y": "x5y", all "x5y"
+/(\\d)/ /<${-1}>/ "x5y": "x<>y", all "x<>y"
+/(\\d)/ /<${+}>/ "x5y": "x<>y", all "x<>y"
+/(\\d)/ /<${ 1}>/ "x5y": "x<>y", all "x<>y"
+/(\\d)/ /<${1a}>/ "x5y": "x<>y", all "x<>y"
+/(\\d)/ /<${}>/ "x5y": "x<>y", all "x<>y"
+/(\\d)/ /<${a$b}>/ "x5y": "x<>y", all "x<>y"
+-- an unclosed ${, and a $ before another character or at the end
+/(\\d)/ /${1/ "x5y": "x${1y", all "x${1y"
+/(\\d)/ /$1${/ "x5y": "x5${y", all "x5${y"
+/(\\d)/ /${1$1/ "x5y": "x${15y", all "x${15y"
+/(\\d)/ /$1$/ "x5y": "x5$y", all "x5$y"
+/(\\d)/ /$/ "x5y": "x$y", all "x$y"
+/(\\d)/ /$-$.$ $é$+1/ "x5y": "x$-$.$ $é$+1y", all "x$-$.$ $é$+1y"
+-- a group or name that does not exist, a group that took no part
+/(\\d)/ /[$2]/ "x5y": "x[]y", all "x[]y"
+/(\\d)/ /[${9}]/ "x5y": "x[]y", all "x[]y"
+/\\d/ /[$1]/ "x5y": "x[]y", all "x[]y"
+/(?<d>\\d)/ /[$e] [${e}] [$d]/ "x5y": "x[] [] [5]y", all "x[] [] [5]y"
+/(\\d)/ /[$99999999999999999999999]/ "x5y": "x[]y", all "x[]y"
+/(\\d)/ /[${99999999999999999999999}]/ "x5y": "x[]y", all "x[]y"
+/(a)|(b)/ /[$1|$2]/ "ab": "[a|]b", all "[a|][|b]"
+/(a)?b/ /[$1]/ "b ab": "[] ab", all "[] [a]"
+-- the matches replaced
+/x/ /y/ "abc": "abc", all "abc"
+// /-/ "ab": "-ab", all "-a-b-"
+// /-/ "": "-", all "-"
+/a*/ /[$0]/ "baaa": "[]baaa", all "[]b[aaa]"
+/$/ /!/ "ab": "ab!", all "ab!"
+/\\b/ /|/ "ab cd": "|ab cd", all "|ab| |cd|"
+/é(.)/ /<$1>/ "aébéc": "a<b>éc", all "a<b><c>"
+/中/ /$0$0/ "中文中": "中中文中", all "中中文中中"
+/(?m)^/ /> / "a\u{a}b": "> a\u{a}b", all "> a\u{a}> b"
+/(?i)ab/ /_/ "aB Ab ab": "_ Ab ab", all "_ _ _"
+/x(?:(a)|(b))(?:(a)|(b))(?:(a)|(b))(?:(a)|(b))(?:(a)|(b))(?:(a)|(b))(?:(a)|(b))(?:(a)|(b))(?:(a)|(b))(?:(a)|(b))(?:(a)|(b))(?:(a)|(b))(?:(a)|(b))(?:(a)|(b))(?:(a)|(b))(?:(a)|(b))(?:(a)|(b))(?:(a)|(b))(?:(a)|(b))(?:(a)|(b))/ /$1/$36/$39/${41}/ "xxabbaabbaabbaabbaabbaz": "xa/b/a/z", all "xa/b/a/z"
+-- a replacement without $, and one in a normal string
+/\\s+/ / / "a  b \u{9} c": "a b \u{9} c", all "a b c"
+/(\\d)/ /<$1>/ "x5y": "x<5>y", all "x<5>y"
+/(\\d)/ /1/ "x5y": "x1y", all "x1y"
+/(\\d)/ /${1}/ "x5y": "x5y", all "x5y"
````

- [ ] **Step 3: The code.** `patch_block t4-code` (the block below).

<!-- patch t4-code -->
````diff
diff --git a/std/regex/lib.nova b/std/regex/lib.nova
index 470848c6..83edafdd 100644
--- a/std/regex/lib.nova
+++ b/std/regex/lib.nova
@@ -46,6 +46,7 @@
 //! assert_eq(re.captures(text).unwrap().name("m").unwrap().text(), "12")
 //! assert_eq(re.find_all(text).len(), 2)
 //! assert_eq(re.split(text)[1], " to ")
+//! assert_eq(re.replace_all(text, r"${d}/${m}/${y}"), "from 05/12/2026 to 31/01/2027")
 //!
 //! // A pattern Regex::new refuses: what is wrong, and where.
 //! match Regex::new(r"(\d+") {
@@ -335,6 +336,56 @@ impl Regex {
         out.to_array()
     }
 
+    /// `text` with its first match replaced by `replacement`, its `$` forms expanded.
+    ///
+    /// In `replacement`, `$1` and `${1}` stand for group 1's text, `$name`
+    /// and `${name}` for the text of the group so named, `$0` for the whole
+    /// match, and `$$` for one `$`. A reference without braces takes the
+    /// longest run of ASCII letters, digits and `_` after the `$`, so `$1a`
+    /// names a group `1a`: write `${1}a` for group 1 then `a`. A group that
+    /// does not exist or took no part gives the empty text, and a `$` that
+    /// starts no reference, such as one before a space or an unclosed `${`,
+    /// stands for itself, so no replacement is an error. These are the rules
+    /// of Rust's `regex` crate. With no match, `text` comes back as it was.
+    ///
+    /// A braced form belongs in a raw string. In a normal string `${` starts
+    /// an interpolation: `"${1}"` is the string `1`, and `"${name}"`
+    /// interpolates a variable `name`, or fails to compile with E0001 if
+    /// there is none. A raw string, `r"${1}"`, keeps it as written; the forms
+    /// without braces, such as `"$1"`, mean the same in either.
+    ///
+    /// ```
+    /// import regex::{Regex}
+    ///
+    /// let re = Regex::new(r"(?<y>\d{4})-(?<m>\d{2})").unwrap()
+    /// let text = "2026-12, 2027-01"
+    /// assert_eq(re.replace(text, r"${m}/${y}"), "12/2026, 2027-01") // raw: kept as written
+    /// assert_eq(re.replace(text, "$2/$1"), "12/2026, 2027-01") // no brace: either string
+    /// assert_eq(re.replace(text, "${1}"), "1, 2027-01") // normal: `${1}` is the string `1`
+    /// assert_eq(re.replace(text, r"$$y"), "$y, 2027-01")
+    /// assert_eq(re.replace("none", "x"), "none")
+    /// ```
+    pub fn replace(self, text: String, replacement: String) -> String {
+        replace_matches(self, text, replacement, false)
+    }
+
+    /// `text` with every match replaced by `replacement`, as `replace` does one.
+    ///
+    /// The matches are `find_all`'s, an empty one among them, each replaced
+    /// with its own groups.
+    ///
+    /// ```
+    /// import regex::{Regex}
+    ///
+    /// let re = Regex::new(r"(?<y>\d{4})-(?<m>\d{2})").unwrap()
+    /// assert_eq(re.replace_all("2026-12, 2027-01", r"${m}/${y}"), "12/2026, 01/2027")
+    /// assert_eq(Regex::new(r"\s+").unwrap().replace_all("a  b \t c", " "), "a b c")
+    /// assert_eq(Regex::new("").unwrap().replace_all("ab", "-"), "-a-b-")
+    /// ```
+    pub fn replace_all(self, text: String, replacement: String) -> String {
+        replace_matches(self, text, replacement, true)
+    }
+
     /// The pieces of `text` between the matches, left to right.
     ///
     /// The text before the first match, between each two, and after the
@@ -1919,14 +1970,13 @@ impl RxVm {
         before == after
     }
 
-    // The groups of the match in `found`, whose first character is the
-    // text's `index`th, as a `Captures`. A run keeps at most 64 slots, group
-    // 0 and 31 more (§3.6); each further 32 groups take one more run,
-    // anchored at the match's start, keeping their own slots: a thread's
-    // priority never depends on its slots, so each run ends on the thread
-    // the first one did.
-    fn captures(mut self, re: Regex, text: String, index: Int) -> Captures {
-        let total = 2 * (re.groups + 1)
+    // The first `total` slots of the match in `found`, byte offsets, -1 for
+    // a group that took no part. A run keeps at most 64 slots, group 0 and
+    // 31 more (§3.6); each further 32 groups take one more run, anchored at
+    // the match's start, keeping their own slots: a thread's priority never
+    // depends on its slots, so each run ends on the thread the first one
+    // did. `found` holds the last run's slots after.
+    fn group_bytes(mut self, total: Int) -> [Int] {
         let mut bytes = [-1; total]
         let start = self.found[0]
         let mut k = 0
@@ -1951,8 +2001,17 @@ impl RxVm {
             base = base + self.slots
         }
         self.base = 0
+        bytes
+    }
+
+    // The groups of the match in `found`, whose first character is the
+    // text's `index`th, as a `Captures`.
+    fn captures(mut self, re: Regex, text: String, index: Int) -> Captures {
+        let total = 2 * (re.groups + 1)
+        let start = self.found[0]
+        let bytes = self.group_bytes(total)
         let mut chars = [-1; total]
-        k = 0
+        let mut k = 0
         while k < total {
             if bytes[k] >= 0 { chars[k] = index + chars_between(self.bytes, start, bytes[k]) }
             k = k + 1
@@ -2008,3 +2067,132 @@ fn chars_between(bytes: Bytes, from: Int, to: Int) -> Int {
     }
     count
 }
+
+// REPLACEMENTS (§3.5, R10): Rust's rules (crate
+// `regex-automata/src/util/interpolate.rs:94-134`, `:260-326`). A
+// replacement is read once, into pieces, each a literal text or a group's
+// number; a reference to a group that does not exist, or to a name no group
+// has, gives nothing and leaves no piece.
+record RxTemplate { texts: [String], groups: [Int], most: Int }
+
+// `replacement` as `RxTemplate`'s pieces, in order: `groups[k]` is the
+// group piece `k` stands for, or -1 for the literal `texts[k]`; `most` is
+// the highest group named, -1 for none.
+fn read_template(re: Regex, replacement: String) -> RxTemplate {
+    let cs = replacement.chars()
+    let n = cs.len()
+    let mut texts = Vec::new()
+    let mut groups = Vec::new()
+    let mut most = -1
+    // The literal characters read since the last piece.
+    let mut lit = Vec::new()
+    let mut i = 0
+    while i < n {
+        if cs[i] != '$' || i + 1 >= n {
+            // A character, or a `$` at the end, which stands for itself.
+            lit.push(cs[i])
+            i = i + 1
+        } else if cs[i + 1] == '$' {
+            lit.push('$')
+            i = i + 2
+        } else {
+            // `${ref}` up to the next `}`, or `$ref`, the longest run of
+            // ASCII letters, digits and `_`; neither, and the `$` stands for
+            // itself.
+            let braced = cs[i + 1] == '{'
+            let from = if braced { i + 2 } else { i + 1 }
+            let mut to = from
+            if braced {
+                while to < n && cs[to] != '}' { to = to + 1 }
+            } else {
+                while to < n && (is_ascii_alnum(cs[to]) || cs[to] == '_') { to = to + 1 }
+            }
+            if (braced && to >= n) || (!braced && to == from) {
+                lit.push('$')
+                i = i + 1
+            } else {
+                let g = template_group(re, cs, from, to)
+                if g >= 0 {
+                    if lit.len() > 0 {
+                        texts.push(string_from_chars(lit.to_array()))
+                        groups.push(-1)
+                        lit.clear()
+                    }
+                    texts.push("")
+                    groups.push(g)
+                    most = larger(most, g)
+                }
+                i = if braced { to + 1 } else { to }
+            }
+        }
+    }
+    if lit.len() > 0 {
+        texts.push(string_from_chars(lit.to_array()))
+        groups.push(-1)
+    }
+    RxTemplate { texts: texts.to_array(), groups: groups.to_array(), most: most }
+}
+
+// The group the reference `cs[from..to]` names, or -1 for none: a number,
+// ASCII digits after at most one `+` (Rust reads `${+1}` as group 1), or a
+// group's name. A number past the groups names none, however many its
+// digits.
+fn template_group(re: Regex, cs: [Char], from: Int, to: Int) -> Int {
+    let mut k = from
+    if k < to && cs[k] == '+' { k = k + 1 }
+    let mut number = k < to
+    let mut value = 0
+    while k < to {
+        if !is_digit(cs[k]) {
+            number = false
+        } else if value <= re.groups {
+            value = value * 10 + char_to_int(cs[k]) - 48
+        }
+        k = k + 1
+    }
+    if number {
+        if value <= re.groups { return value }
+        return -1
+    }
+    let name = string_from_chars(cs.slice(from, to))
+    let mut g = 1
+    while g < re.names.len() {
+        if re.names[g] == name && name != "" { return g }
+        g = g + 1
+    }
+    -1
+}
+
+// `replace` (`all` false) and `replace_all`: `text` with its first match,
+// or each of the successive matches (§3.3), replaced by the replacement's
+// pieces, each group piece the text of that group in that match. The VM
+// keeps only the slots the replacement names, the match's two at least.
+fn replace_matches(re: Regex, text: String, replacement: String, all: Bool) -> String {
+    let t = read_template(re, replacement)
+    let total = 2 * (larger(t.most, 0) + 1)
+    let mut vm = RxVm::new(re, text, smaller(total, 64))
+    let mut going = if all { vm.next_match() } else { vm.search(0, false) }
+    if !going { return text }
+    let mut out = StringBuilder::new()
+    let mut last = 0
+    while going {
+        let start = vm.found[0]
+        let end = vm.found[1]
+        out.push(text.byte_slice(last, start))
+        let slots = if total > vm.slots { vm.group_bytes(total) } else { vm.found }
+        let mut k = 0
+        while k < t.groups.len() {
+            let g = t.groups[k]
+            if g < 0 {
+                out.push(t.texts[k])
+            } else if slots[2 * g] >= 0 {
+                out.push(text.byte_slice(slots[2 * g], slots[2 * g + 1]))
+            }
+            k = k + 1
+        }
+        last = end
+        going = all && vm.next_match()
+    }
+    out.push(text.byte_slice(last, vm.n))
+    out.to_string()
+}
````

- [ ] **Step 4: Run.** As Task 1, Step 4 (prefix `s4`, `sh-4.txt`).
  Expected: `1330 1 8` (120 s), `2 0 0`, `1583 0 1` (234 s): `2915 1 9
  117` (the oracle 9.83 s); `SH` 73 passed in about 188 s (187.76 s);
  `dedup.py` before the third run (5 removed, 8,775 to 9,148 MiB), the
  lowest reading 6,685 MiB. Then `cleantmp`.
- [ ] **Step 5: The checks,** as Task 1, Step 5.
- [ ] **Step 6: Commit.** `git add -A`; `git status --short` lists 4 `A`
  and 8 `M`; `git commit -F "$P/exec64/msg-64-t4.txt"`. `git diff --stat
  cfe3a75f HEAD -- . ':(exclude)docs/superpowers'` prints nothing.

### Task 5: The limits, and linear time held by the hostile tests

**Files:** create `tests/runtime/regex_limits.nova` and `.stdout` and
`regex_linear.nova` and `.stdout`; modify `std/regex/lib.nova` (the
module's words on linear time and the limits, and `captures`' cost),
`run_tests.rs` (`regex_limits_run`, `regex_linear_runs_within_its_bound`
and `REGEX_LINEAR_BOUND`), `wasm_tests.rs` (the gate's two entries and the
WASM memory test at `a{0,60}!`, ruling (f)) and `index_complete.rs`.

- [ ] **Step 1: The message.**

```sh
cat > "$P/exec64/msg-64-t5.txt" <<'EOF'
std/regex: the limits, and linear time held by the hostile tests

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

- [ ] **Step 2: The tests, which pass before the code** (decision 25).
  `patch_block t5-tests` (the block below), then, each a command of its
  own:

  ```sh
  dfchk "Task 5 Step 2, before the build"
  cargo build --locked --workspace
  cargo test --locked --workspace --no-run > "$P/exec64/t5-fail.txt" 2>&1; echo "exit $?"
  cleantmp; dfchk "Task 5 Step 2, before the run"
  S --test run_tests --test wasm_tests --test index_complete -- regex every_name > "$P/exec64/t5-run.txt" 2>&1; echo "exit $?"
  grep '^test result' "$P/exec64/t5-run.txt" | awk '{p += $4; f += $6; i += $8; n += 1} END {print p, f, i, n}'; grep '^test .* FAILED$' "$P/exec64/t5-run.txt"
  ```

  Expected: the build `Finished`; `exit 0`; `exit 0` and `17 0 0 3`
  (44 s), nothing FAILED: `regex_limits_run`,
  `regex_linear_runs_within_its_bound`,
  `regex_searches_a_long_text_in_a_synchronous_main_within_memory`, the
  gate's `regex_limits` and `regex_linear` and the earlier goldens pass,
  and `every_name_in_the_corpora_is_indexed` with them (the filter's
  `every_name` also takes `ui_checks_every_name_and_never_parses_html`).
  The limits are Task 1's parser's (128 and 1,000) and Task 2's compiler's
  (10,000), and the engine is linear from Task 2: this task adds the tests
  that hold them and the module's words; each test's red is a mutant's
  (S12, S13, S14 and S15 for `regex_limits`; S16 and S26 for the memory
  test; S1, S3 and S4 for `regex_linear`: Task 9, Step 5).

<!-- patch t5-tests -->
````diff
diff --git a/crates/nova-cli/tests/run_tests.rs b/crates/nova-cli/tests/run_tests.rs
index 17c3de42..c0c3f633 100644
--- a/crates/nova-cli/tests/run_tests.rs
+++ b/crates/nova-cli/tests/run_tests.rs
@@ -13081,6 +13081,68 @@ fn regex_api_runs() {
     golden_three_ways("regex_api", true);
 }
 
+/// `std/regex`'s limits (6.4 spec §3.6, R11): 128 nested groups and the
+/// 129th refused, a count of 1,000 and 1,001 refused, a program of 10,000
+/// instructions and one past it refused, counts stacked through groups to a
+/// thousand million refused at once, each `Regex::new`'s result and never a
+/// panic.
+#[test]
+fn regex_limits_run() {
+    golden_three_ways("regex_limits", false);
+}
+
+/// The bound on each run of `tests/runtime/regex_linear.nova`: a wide
+/// margin over what it takes, 0.85 s under `nova run` and 0.4 s built, on
+/// Linux in the 6.4 prototype, and far short of what an engine that
+/// backtracks would take, which would not finish.
+const REGEX_LINEAR_BOUND: std::time::Duration = std::time::Duration::from_secs(60);
+
+/// `std/regex`'s linear time (6.4 spec §3.6, R12): `(a+)+$`, `(a|a)*b`,
+/// `(a|aa)*b`, `(a*)*b`, `(?:a?){30}a{30}`, `^(\w+\s?)*$` and `(x+x+)+y` on
+/// texts of 100,000 characters, under `nova run` and `nova build`, each run
+/// within [`REGEX_LINEAR_BOUND`]; `release_golden_suite` builds it with
+/// `--release`, and the WASM gate runs it under Node, killed after a minute.
+#[test]
+fn regex_linear_runs_within_its_bound() {
+    let source = repo_root().join("tests/runtime/regex_linear.nova");
+    let expected = std::fs::read_to_string(source.with_extension("stdout"))
+        .expect("expected-output fixture exists")
+        .replace("\r\n", "\n");
+    nova()
+        .arg("run")
+        .arg(&source)
+        .timeout(REGEX_LINEAR_BOUND)
+        .assert()
+        .success()
+        .stdout(expected.clone());
+    let dir = std::env::temp_dir().join("nova-regex-test-linear");
+    let _ = std::fs::remove_dir_all(&dir);
+    std::fs::create_dir_all(&dir).expect("create the test directory");
+    let exe = dir.join(format!("regex_linear{}", std::env::consts::EXE_SUFFIX));
+    nova()
+        .arg("build")
+        .arg(&source)
+        .arg("-o")
+        .arg(&exe)
+        .assert()
+        .success();
+    let out = Command::new(&exe)
+        .timeout(REGEX_LINEAR_BOUND)
+        .assert()
+        .success()
+        .get_output()
+        .stdout
+        .clone();
+    let _ = std::fs::remove_dir_all(&dir);
+    assert_eq!(
+        String::from_utf8(out)
+            .expect("program output is UTF-8")
+            .replace("\r\n", "\n"),
+        expected,
+        "nova build"
+    );
+}
+
 /// `iter` and `slice` on arrays, and `Vec`'s `to_array`, `from_array`, `at`
 /// and `last` (5.0 spec §5.5), also under GC stress.
 #[test]
diff --git a/crates/nova-cli/tests/wasm_tests.rs b/crates/nova-cli/tests/wasm_tests.rs
index aed05897..3150f087 100644
--- a/crates/nova-cli/tests/wasm_tests.rs
+++ b/crates/nova-cli/tests/wasm_tests.rs
@@ -1374,6 +1374,49 @@ fn an_allocation_over_1_gb_is_out_of_memory() {
     }
 }
 
+/// `std/regex` in a synchronous `main`, which WASM never collects in (ADR
+/// 0040), on a text of 2,000,000 characters (6.4 spec §5 item 3): one
+/// search with 61 threads alive at each step, 60 of them taking each
+/// character, then 200 searches that each end at the text's first
+/// character. The engine allocates nothing in its step loop and walks the
+/// text's bytes, so the program keeps to about the memory it has without
+/// them (67 MB peak, 9 s, on Linux in the prototype). The smallest
+/// allocation, a `Some` of an `Int`, 16 bytes, made once per thread per
+/// step would take about 1.9 GB, and decoding the text with `chars()` on
+/// each call 3.2 GB, past the memory's 1 GB: the prototype's two mutants
+/// doing so ran out of memory. With 31 threads the first took 0.96 GB, and
+/// fitted.
+#[test]
+fn regex_searches_a_long_text_in_a_synchronous_main_within_memory() {
+    let Some(node) = node() else { return };
+    let dir = std::env::temp_dir().join("nova-regex-test-wasm-memory");
+    let _ = std::fs::remove_dir_all(&dir);
+    std::fs::create_dir_all(&dir).expect("create the test directory");
+    write(&dir, &[("main.nova", REGEX_MEMORY)]);
+    let dist = build_wasm(&dir, Path::new("main.nova"));
+    let a = run_wasm(node, &dist).success();
+    assert_eq!(stdout(&a), "false\n200\n");
+}
+
+/// The program [`regex_searches_a_long_text_in_a_synchronous_main_within_memory`]
+/// runs.
+const REGEX_MEMORY: &str = "import regex::{Regex}
+
+fn main() {
+    let text = \"a\".repeat(2000000)
+    // 61 threads at each step: one at each of the 60 optional copies, and
+    // one at the `!`, which never comes.
+    let wide = Regex::new(\"a{0,60}!\").unwrap()
+    println(\"${wide.is_match(text)}\")
+    let first = Regex::new(\"a\").unwrap()
+    let mut n = 0
+    for i in 0..200 {
+        if first.is_match(text) { n = n + 1 }
+    }
+    println(\"${n}\")
+}
+";
+
 /// A program in `tests/wasm/` that needs the collector: natively, then
 /// built for WASM and run with `env`, it prints the same. Returns what the
 /// WASM build wrote on stderr, the collector's lines among it.
@@ -2172,6 +2215,8 @@ mod gate {
         // `std/regex` (6.4): Nova over existing MIR, so WASM needs nothing.
         regex_api,
         regex_errors,
+        regex_limits,
+        regex_linear,
         regex_replace,
         regex_semantics,
         regex_syntax,
diff --git a/crates/nova-driver/tests/index_complete.rs b/crates/nova-driver/tests/index_complete.rs
index f149e095..52589e56 100644
--- a/crates/nova-driver/tests/index_complete.rs
+++ b/crates/nova-driver/tests/index_complete.rs
@@ -256,8 +256,9 @@ fn every_name_in_the_corpora_is_indexed() {
     // 186 after 6.3 added `extern_libm`, 187 after `float_remainder`, 188
     // after `std_bodies_keep_their_impls`; 189 after 6.4 added
     // `regex_errors`, 191 after `regex_syntax` and `regex_semantics`, 193
-    // after `regex_replace` and `regex_api`.
-    assert_eq!(programs.len(), 193, "{programs:#?}");
+    // after `regex_replace` and `regex_api`, 195 after `regex_limits` and
+    // `regex_linear`.
+    assert_eq!(programs.len(), 195, "{programs:#?}");
     let mut files = 0;
     let mut failures: Vec<String> = Vec::new();
     for (k, path) in programs.iter().enumerate() {
@@ -291,8 +292,9 @@ fn every_name_in_the_corpora_is_indexed() {
     // `extern_libm`, 221 after `float_remainder`, 222 after
     // `std_bodies_keep_their_impls`; 223 after 6.4's `std/regex`, 224 after
     // `regex_errors`, 226 after `regex_syntax` and `regex_semantics`, 228
-    // after `regex_replace` and `regex_api`.
-    assert_eq!(files, 228);
+    // after `regex_replace` and `regex_api`, 230 after `regex_limits` and
+    // `regex_linear`.
+    assert_eq!(files, 230);
     failures.sort();
     failures.dedup();
     assert!(
diff --git a/tests/runtime/regex_limits.nova b/tests/runtime/regex_limits.nova
new file mode 100644
index 00000000..958f2f8e
--- /dev/null
+++ b/tests/runtime/regex_limits.nova
@@ -0,0 +1,73 @@
+// std/regex's limits (6.4, spec
+// docs/superpowers/specs/2026-12-05-phase-6-4-std-regex-design.md §3.6,
+// R11): groups nest at most 128 deep, a count is at most 1,000, and a
+// pattern compiles to at most 10,000 instructions. Each limit is met and
+// passed by one, and each answer is `Regex::new`'s result, never a panic:
+// a pattern past a limit is an error that says which, and where. A count
+// too large to fit an `Int`, and counts stacked through groups to a
+// thousand million, are refused at once, nothing allocated for them.
+
+import regex::{Regex}
+
+fn new(label: String, p: String) -> Option<Regex> {
+    match Regex::new(p) {
+        Ok(re) => {
+            println("${label} => ok")
+            Some(re)
+        }
+        Err(e) => {
+            println("${label} => ${e.message} at ${e.at}")
+            None
+        }
+    }
+}
+
+fn nested(open: String, depth: Int) -> String { open.repeat(depth) + "a" + ")".repeat(depth) }
+
+fn main() {
+    println("-- nesting: 128 levels, and the 129th refused at its (")
+    match new("128 nested (", nested("(", 128)) {
+        Some(re) => {
+            let c = re.captures("xa").unwrap()
+            println("  ${c.len()} groups, group 128 at ${c.get(128).unwrap().start()}")
+        }
+        None => {}
+    }
+    let _ = new("129 nested (", nested("(", 129))
+    match new("128 nested (?:", nested("(?:", 128)) {
+        Some(re) => println("  matches a: ${re.is_match("a")}")
+        None => {}
+    }
+    let _ = new("129 nested (?:", nested("(?:", 129))
+    let _ = new("128 nested (?i:", nested("(?i:", 128))
+    let _ = new("129 nested (?i:", nested("(?i:", 129))
+    let _ = new("128 nested (, then a group beside them", nested("(", 128) + "(b)")
+    println("-- counts: 1,000, and 1,001 refused at its first digit")
+    match new(r"a{1000}", r"a{1000}") {
+        Some(re) => {
+            let full = re.is_match("a".repeat(1000))
+            let short = re.is_match("a".repeat(999))
+            println("  1,000 a: ${full}, 999 a: ${short}")
+        }
+        None => {}
+    }
+    let _ = new(r"a{1001}", r"a{1001}")
+    let _ = new(r"a{0,1000}", r"a{0,1000}")
+    let _ = new(r"a{1000,}", r"a{1000,}")
+    let _ = new(r"a{1000,1000}?", r"a{1000,1000}?")
+    let _ = new(r"a{2,1001}", r"a{2,1001}")
+    let _ = new(r"a{1001,}", r"a{1001,}")
+    let _ = new(r"a{99999999999999999999999}", r"a{99999999999999999999999}")
+    println("-- the program: 10,000 instructions, and one more refused")
+    match new(r"(?:a{1000}){10}", r"(?:a{1000}){10}") {
+        Some(re) => println("  matches aaaaaaaaaab: ${re.is_match("aaaaaaaaaab")}")
+        None => {}
+    }
+    let _ = new(r"(?:a{1000}){10}a", r"(?:a{1000}){10}a")
+    let _ = new(r"(?:.{0,1000}){5}", r"(?:.{0,1000}){5}")
+    let _ = new(r"(?:.{0,1000}){5}.", r"(?:.{0,1000}){5}.")
+    let _ = new(r"a{1000}(?:b{1000}){9}", r"a{1000}(?:b{1000}){9}")
+    let _ = new(r"a{1000}(?:b{1000}){9}c", r"a{1000}(?:b{1000}){9}c")
+    let _ = new(r"x|(?:a{1000}){10}", r"x|(?:a{1000}){10}")
+    let _ = new(r"(?:(?:(?:a{1000}){1000}){1000})", r"(?:(?:(?:a{1000}){1000}){1000})")
+}
diff --git a/tests/runtime/regex_limits.stdout b/tests/runtime/regex_limits.stdout
new file mode 100644
index 00000000..ea264671
--- /dev/null
+++ b/tests/runtime/regex_limits.stdout
@@ -0,0 +1,30 @@
+-- nesting: 128 levels, and the 129th refused at its (
+128 nested ( => ok
+  129 groups, group 128 at 1
+129 nested ( => groups nest too deeply: the limit is 128 at 128
+128 nested (?: => ok
+  matches a: true
+129 nested (?: => groups nest too deeply: the limit is 128 at 384
+128 nested (?i: => ok
+129 nested (?i: => groups nest too deeply: the limit is 128 at 512
+128 nested (, then a group beside them => ok
+-- counts: 1,000, and 1,001 refused at its first digit
+a{1000} => ok
+  1,000 a: true, 999 a: false
+a{1001} => repetition count too large: the limit is 1,000 at 2
+a{0,1000} => ok
+a{1000,} => ok
+a{1000,1000}? => ok
+a{2,1001} => repetition count too large: the limit is 1,000 at 4
+a{1001,} => repetition count too large: the limit is 1,000 at 2
+a{99999999999999999999999} => repetition count too large: the limit is 1,000 at 2
+-- the program: 10,000 instructions, and one more refused
+(?:a{1000}){10} => ok
+  matches aaaaaaaaaab: false
+(?:a{1000}){10}a => the pattern is too large: it compiles to more than 10,000 instructions at 0
+(?:.{0,1000}){5} => ok
+(?:.{0,1000}){5}. => the pattern is too large: it compiles to more than 10,000 instructions at 0
+a{1000}(?:b{1000}){9} => ok
+a{1000}(?:b{1000}){9}c => the pattern is too large: it compiles to more than 10,000 instructions at 0
+x|(?:a{1000}){10} => the pattern is too large: it compiles to more than 10,000 instructions at 0
+(?:(?:(?:a{1000}){1000}){1000}) => the pattern is too large: it compiles to more than 10,000 instructions at 6
diff --git a/tests/runtime/regex_linear.nova b/tests/runtime/regex_linear.nova
new file mode 100644
index 00000000..8b7f5b0c
--- /dev/null
+++ b/tests/runtime/regex_linear.nova
@@ -0,0 +1,38 @@
+// std/regex's linear time (6.4, spec
+// docs/superpowers/specs/2026-12-05-phase-6-4-std-regex-design.md §3.6,
+// R12): patterns on which an engine that backtracks takes time exponential
+// in the text, each on a long run of one character with no match, or with
+// a match it must choose among exponentially many paths to, finishing with
+// its answer. One search takes time proportional to the pattern's compiled
+// size times the text's length: no thread is ever retried. `run_tests.rs`
+// runs this program under a time bound; the WASM gate runs it under Node.
+
+import regex::{Regex}
+
+fn run(p: String, t: String, label: String) {
+    let re = Regex::new(p).unwrap()
+    let found = match re.find(t) {
+        Some(m) => "${m.start()}..${m.end()}"
+        None => "none"
+    }
+    println("/${p}/ on ${label}: ${re.is_match(t)}, ${found}")
+}
+
+fn main() {
+    let a = "a".repeat(100000)
+    run(r"(a+)+$", a + "!", "100,000 a and !")
+    run(r"(a|a)*b", a, "100,000 a")
+    run(r"(a|aa)*b", a, "100,000 a")
+    run(r"(a*)*b", a, "100,000 a")
+    run(r"(?:a?){30}a{30}", "a".repeat(30), "30 a")
+    run(r"(?:a?){30}a{30}", a, "100,000 a")
+    run(r"^(\w+\s?)*$", "a ".repeat(50000) + "!", "50,000 a and space, and !")
+    run(r"(x+x+)+y", "x".repeat(100000), "100,000 x")
+    let c = Regex::new(r"(a+)+$").unwrap().captures(a).unwrap()
+    let g = c.get(1).unwrap()
+    println(
+        "captures of /(a+)+$/ on 100,000 a: ${c.len()} groups, group 1 ${g.start()}..${g.end()}",
+    )
+    let r = Regex::new(r"(a|aa)*").unwrap().replace_all(a + "b", "-")
+    println("replace_all of /(a|aa)*/ on 100,000 a and b, by -: ${r}")
+}
diff --git a/tests/runtime/regex_linear.stdout b/tests/runtime/regex_linear.stdout
new file mode 100644
index 00000000..d8e539d7
--- /dev/null
+++ b/tests/runtime/regex_linear.stdout
@@ -0,0 +1,10 @@
+/(a+)+$/ on 100,000 a and !: false, none
+/(a|a)*b/ on 100,000 a: false, none
+/(a|aa)*b/ on 100,000 a: false, none
+/(a*)*b/ on 100,000 a: false, none
+/(?:a?){30}a{30}/ on 30 a: true, 0..30
+/(?:a?){30}a{30}/ on 100,000 a: true, 0..60
+/^(\w+\s?)*$/ on 50,000 a and space, and !: false, none
+/(x+x+)+y/ on 100,000 x: false, none
+captures of /(a+)+$/ on 100,000 a: 2 groups, group 1 0..100000
+replace_all of /(a|aa)*/ on 100,000 a and b, by -: -b-
````

- [ ] **Step 3: The code.** `patch_block t5-code` (the block below).

<!-- patch t5-code -->
````diff
diff --git a/std/regex/lib.nova b/std/regex/lib.nova
index 83edafdd..393319ac 100644
--- a/std/regex/lib.nova
+++ b/std/regex/lib.nova
@@ -26,11 +26,22 @@
 //! do. Every index, a `Match`'s `start` and `end` as an error's `at`, counts
 //! characters, not bytes.
 //!
-//! A search takes time proportional to the pattern's compiled size times
-//! the text's length, whatever the pattern: no path is ever retried, so
-//! there is no backtracking to explode. Groups nest at most 128 deep, a
-//! count such as `{1000}` is at most 1,000, and a pattern compiles to at
-//! most 10,000 instructions.
+//! Matching takes time linear in the text: one search, as `is_match`,
+//! `find` or `captures` runs, takes time proportional to the pattern's
+//! compiled size times the text's length, whatever the pattern, since no
+//! path through the pattern is ever tried twice, so a pattern such as
+//! `(a+)+$`, which makes an engine that backtracks take time exponential
+//! in the text, cannot. `find_all`, `captures_all`, `split` and
+//! `replace_all` run one search per match, and a search may read to the
+//! text's end before it settles on a match near its start (in
+//! `.*[^A-Z]|[A-Z]` on `AAAA`), so they can take time proportional to the
+//! number of matches times the text's length. `captures` keeps two
+//! positions per group for each path it follows, so on a pattern with
+//! many groups it costs more than `find`, up to about 12 times at the
+//! largest programs. This is how the engine behaves, not a promise of any
+//! speed. Groups nest at most 128 deep, a count such as `{1000}` is at
+//! most 1,000, and a pattern compiles to at most 10,000 instructions: a
+//! pattern past a limit is an error that names it.
 //!
 //! ```
 //! import regex
@@ -290,7 +301,9 @@ impl Regex {
     ///
     /// The match is `find`'s. A group that took part holds where it last
     /// matched, so in `(a)*` on `aa` group 1 is the second `a`; a group
-    /// that did not is `None`.
+    /// that did not is `None`. It takes time linear in the text, as `find`
+    /// does, but keeps two positions per group for each path it follows:
+    /// with many groups it can take up to about 12 times as long.
     ///
     /// ```
     /// import regex::{Regex}
````

- [ ] **Step 4: Run.** As Task 1, Step 4 (prefix `s5`, `sh-5.txt`).
  Expected: `1330 1 8` (136 s), `2 0 0`, `1588 0 1` (255 s): `2920 1 9
  117` (the oracle 9.82 s); `SH` 73 passed in about 195 s (195.32 s);
  `dedup.py` before the third run (3 removed, 8,911 to 9,148 MiB), the
  lowest reading 6,684 MiB. Then `cleantmp`.
- [ ] **Step 5: The checks,** as Task 1, Step 5.
- [ ] **Step 6: Commit.** `git add -A`; `git status --short` lists 4 `A`
  and 4 `M`; `git commit -F "$P/exec64/msg-64-t5.txt"`. `git diff --stat
  bf1e7119 HEAD -- . ':(exclude)docs/superpowers'` prints nothing.

### Task 6: playground: a ninth example, regular expressions

**Files:** create `tests/runtime/regex_tour.nova` and `.stdout`; modify
`tools/playground/examples.txt` (the ninth line, after `iterator`),
`crates/nova-playground/tests/the_same_as_nova_driver.rs` (the list's
test, renamed `the_fixed_list_holds_nine_examples_each_path_there`),
`run_tests.rs`, `wasm_tests.rs` and `index_complete.rs`.

- [ ] **Step 1: The message.**

```sh
cat > "$P/exec64/msg-64-t6.txt" <<'EOF'
playground: a ninth example, regular expressions

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

- [ ] **Step 2: The tests, and their failure.** `patch_block t6-tests`
  (the block below), then, each a command of its own:

  ```sh
  dfchk "Task 6 Step 2, before the build"
  cargo build --locked --workspace
  cargo test --locked --workspace --no-run > "$P/exec64/t6-fail.txt" 2>&1; echo "exit $?"
  cleantmp; dfchk "Task 6 Step 2, before the runs"
  S --test the_same_as_nova_driver > "$P/exec64/t6-list.txt" 2>&1; echo "exit $?"
  grep '^test result' "$P/exec64/t6-list.txt" | awk '{p += $4; f += $6; i += $8; n += 1} END {print p, f, i, n}'; grep '^test .* FAILED$' "$P/exec64/t6-list.txt"
  S --test run_tests --test wasm_tests --test index_complete -- regex_tour every_name > "$P/exec64/t6-run.txt" 2>&1; echo "exit $?"
  grep '^test result' "$P/exec64/t6-run.txt" | awk '{p += $4; f += $6; i += $8; n += 1} END {print p, f, i, n}'
  ```

  Expected: the build `Finished`; `exit 0`; then `exit 101`, `7 1 0 1`:
  `the_fixed_list_holds_nine_examples_each_path_there` FAILED, its left
  the eight names and its right with `"regex"` after `"iterator"`; then
  `exit 0`, `4 0 0 3`: `regex_tour_runs` and `gate::regex_tour` pass (the
  module is there; the golden is the example's text) with
  `every_name_in_the_corpora_is_indexed`.

<!-- patch t6-tests -->
````diff
diff --git a/crates/nova-cli/tests/run_tests.rs b/crates/nova-cli/tests/run_tests.rs
index c0c3f633..67eefdf4 100644
--- a/crates/nova-cli/tests/run_tests.rs
+++ b/crates/nova-cli/tests/run_tests.rs
@@ -13091,6 +13091,13 @@ fn regex_limits_run() {
     golden_three_ways("regex_limits", false);
 }
 
+/// The playground's ninth example (6.4 spec §3.8): `std/regex`'s tour, a
+/// synchronous `main` with WASM's std alone.
+#[test]
+fn regex_tour_runs() {
+    golden_three_ways("regex_tour", false);
+}
+
 /// The bound on each run of `tests/runtime/regex_linear.nova`: a wide
 /// margin over what it takes, 0.85 s under `nova run` and 0.4 s built, on
 /// Linux in the 6.4 prototype, and far short of what an engine that
diff --git a/crates/nova-cli/tests/wasm_tests.rs b/crates/nova-cli/tests/wasm_tests.rs
index 3150f087..1c29c350 100644
--- a/crates/nova-cli/tests/wasm_tests.rs
+++ b/crates/nova-cli/tests/wasm_tests.rs
@@ -2220,6 +2220,7 @@ mod gate {
         regex_replace,
         regex_semantics,
         regex_syntax,
+        regex_tour,
     );
 
     /// The programs a test of their own in this module checks, by its name.
diff --git a/crates/nova-driver/tests/index_complete.rs b/crates/nova-driver/tests/index_complete.rs
index 52589e56..0d08a78d 100644
--- a/crates/nova-driver/tests/index_complete.rs
+++ b/crates/nova-driver/tests/index_complete.rs
@@ -257,8 +257,8 @@ fn every_name_in_the_corpora_is_indexed() {
     // after `std_bodies_keep_their_impls`; 189 after 6.4 added
     // `regex_errors`, 191 after `regex_syntax` and `regex_semantics`, 193
     // after `regex_replace` and `regex_api`, 195 after `regex_limits` and
-    // `regex_linear`.
-    assert_eq!(programs.len(), 195, "{programs:#?}");
+    // `regex_linear`, 196 after `regex_tour`.
+    assert_eq!(programs.len(), 196, "{programs:#?}");
     let mut files = 0;
     let mut failures: Vec<String> = Vec::new();
     for (k, path) in programs.iter().enumerate() {
@@ -293,8 +293,8 @@ fn every_name_in_the_corpora_is_indexed() {
     // `std_bodies_keep_their_impls`; 223 after 6.4's `std/regex`, 224 after
     // `regex_errors`, 226 after `regex_syntax` and `regex_semantics`, 228
     // after `regex_replace` and `regex_api`, 230 after `regex_limits` and
-    // `regex_linear`.
-    assert_eq!(files, 230);
+    // `regex_linear`, 231 after `regex_tour`.
+    assert_eq!(files, 231);
     failures.sort();
     failures.dedup();
     assert!(
diff --git a/crates/nova-playground/tests/the_same_as_nova_driver.rs b/crates/nova-playground/tests/the_same_as_nova_driver.rs
index ef029a24..5d5687b4 100644
--- a/crates/nova-playground/tests/the_same_as_nova_driver.rs
+++ b/crates/nova-playground/tests/the_same_as_nova_driver.rs
@@ -144,7 +144,7 @@ fn examples() -> Vec<Example> {
 }
 
 #[test]
-fn the_fixed_list_holds_eight_examples_each_path_there() {
+fn the_fixed_list_holds_nine_examples_each_path_there() {
     let examples = examples();
     let names: Vec<&str> = examples.iter().map(|e| e.name.as_str()).collect();
     assert_eq!(
@@ -156,6 +156,7 @@ fn the_fixed_list_holds_eight_examples_each_path_there() {
             "json_round_trip",
             "collections",
             "iterator",
+            "regex",
             "counter",
             "type_error",
         ]
diff --git a/tests/runtime/regex_tour.nova b/tests/runtime/regex_tour.nova
new file mode 100644
index 00000000..655a7004
--- /dev/null
+++ b/tests/runtime/regex_tour.nova
@@ -0,0 +1,37 @@
+// Regular expressions with std/regex: a pattern with named groups, each
+// match with its offsets, dates rewritten, a list split, and a pattern
+// refused. The playground's ninth example (6.4, spec
+// docs/superpowers/specs/2026-12-05-phase-6-4-std-regex-design.md §3.8).
+
+import regex::{Regex}
+
+fn main() {
+    // A raw string, r"...", keeps each `\` as written: a normal string
+    // knows no `\d`.
+    let entry = Regex::new(r"(?<date>\d{4}-\d{2}-\d{2}) (?<level>[A-Z]+) (?<text>.*)").unwrap()
+    let log = "2026-12-05 INFO server started\n2026-12-05 WARN disk at 91%\n2026-12-06 ERROR no route to host"
+
+    // Each line's groups, by name. `.` stops at the end of a line.
+    for c in entry.captures_all(log) {
+        let level = c.name("level").unwrap()
+        println("${level.text()} at ${level.start()}: ${c.name("text").unwrap().text()}")
+    }
+
+    // Every date, where it starts and ends, counted in characters.
+    let date = Regex::new(r"\d{4}-(?<m>\d{2})-(?<d>\d{2})").unwrap()
+    for m in date.find_all(log) { println("${m.text()} at ${m.start()}..${m.end()}") }
+
+    // The dates rewritten. `${d}` names a group; in a normal string `${`
+    // starts an interpolation, so this replacement is a raw string too.
+    println(date.replace_all("from 2026-12-05 to 2027-01-31", r"${d}/${m}"))
+
+    // A list split on its commas and any spaces around them.
+    let parts = Regex::new(r"\s*,\s*").unwrap().split("red , green,blue ,  yellow")
+    println("${parts.len()} parts: ${parts[0]}|${parts[1]}|${parts[2]}|${parts[3]}")
+
+    // A pattern `Regex::new` refuses says what is wrong, and where.
+    match Regex::new(r"(\d+") {
+        Ok(_) => println("accepted")
+        Err(e) => println("refused at ${e.at}: ${e.message}")
+    }
+}
diff --git a/tests/runtime/regex_tour.stdout b/tests/runtime/regex_tour.stdout
new file mode 100644
index 00000000..64a2f009
--- /dev/null
+++ b/tests/runtime/regex_tour.stdout
@@ -0,0 +1,9 @@
+INFO at 11: server started
+WARN at 42: disk at 91%
+ERROR at 70: no route to host
+2026-12-05 at 0..10
+2026-12-05 at 31..41
+2026-12-06 at 59..69
+from 05/12 to 31/01
+4 parts: red|green|blue|yellow
+refused at 0: unclosed group
````

- [ ] **Step 3: The code.** `patch_block t6-code` (the block below).

<!-- patch t6-code -->
````diff
diff --git a/tools/playground/examples.txt b/tools/playground/examples.txt
index 3d9b2916..d7dc4697 100644
--- a/tools/playground/examples.txt
+++ b/tools/playground/examples.txt
@@ -10,5 +10,6 @@ traits | Traits | tests/runtime/traits.nova | tests/runtime/traits.stdout
 json_round_trip | JSON round trip | tests/runtime/json_round_trip.nova | tests/runtime/json_round_trip.stdout
 collections | Collections | tests/runtime/collections.nova | tests/runtime/collections.stdout
 iterator | Iterators | tests/runtime/iterator.nova | tests/runtime/iterator.stdout
+regex | Regular expressions | tests/runtime/regex_tour.nova | tests/runtime/regex_tour.stdout
 counter | A counter (std/ui) | examples/06-counter-spa/src/main.nova | -
 type_error | A type error | tools/playground/examples/type_error.nova | tools/playground/examples/type_error.txt
````

- [ ] **Step 4: Run.** As Task 1, Step 4 (prefix `s6`, `sh-6.txt`).
  Expected: `1330 1 8` (145 s), `2 0 0`, `1590 0 1` (248 s): `2922 1 9
  117` (the oracle 10.85 s); `SH` 73 passed in about 209 s (208.96 s);
  `dedup.py` before the third run (4 removed, 8,821 to 9,147 MiB), the
  lowest reading 6,683 MiB. The playground's own build and its Node and
  Chromium tests run at the last commit (Task 9, Step 4). Then
  `cleantmp`.
- [ ] **Step 5: The checks,** as Task 1, Step 5.
- [ ] **Step 6: Commit.** `git add -A`; `git status --short` lists 2 `A`
  and 5 `M`; `git commit -F "$P/exec64/msg-64-t6.txt"`. `git diff --stat
  77483793 HEAD -- . ':(exclude)docs/superpowers'` prints nothing.

### Task 7: docs: std/regex in 20-STDLIB.md, and the stability page's imported names

**Files:** modify `nova-spec/20-STDLIB.md` (§20, the index's line, the
dated note, the old section's pointer), `docs/stability.md` (the spec's
§3.7.4 passages, R3: approving the spec approved the words) and
`std/regex/lib.nova` (its `//!` example calling every public item, and
its other docs).

- [ ] **Step 1: The message, and the scripts.** `stab64.py` builds the page
  as it must be, `f649ea52`'s with the spec's two passages in place, and
  compares it line by line with the working tree's; `redate.sh` dates the
  commit's own records (ruling (b), decision 28):

```sh
cat > "$P/exec64/msg-64-t7.txt" <<'EOF'
docs: std/regex in 20-STDLIB.md, and the stability page's imported names

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

```sh
cat > "$P/exec64/stab64.py" <<'NOVA_64_EOF'
#!/usr/bin/env python3
"""stab64.py: Task 7's check, run from the repository's root. The spec's
§3.7.4 gives docs/stability.md's two passages in full (R3: approving the
spec approved the words). The check builds the page it must be,
f649ea52's docs/stability.md with the first fenced passage appended to the
paragraph that ends "counts as an addition, and the CHANGELOG names it."
and the next paragraph, "A new std module that programs `import`, ...",
replaced by the second, and compares the working tree's page with it,
line by line. Prints `stability: ok`, or `stability: FAILED` with the
first line that differs; exit 0 or 1."""
import subprocess
import sys

SPEC = "docs/superpowers/specs/2026-12-05-phase-6-4-std-regex-design.md"
PAGE = "docs/stability.md"


def show(path):
    return subprocess.run(["git", "show", f"f649ea52:{path}"], capture_output=True, text=True,
                          encoding="utf-8", check=True).stdout.split("\n")


spec = show(SPEC)
at = spec.index("#### 3.7.4 `docs/stability.md`'s amendment (R3)")
FENCE = "`" * 3  # a fence, not written out: this script is copied out of a fenced block
blocks = []
start = at
for _ in range(2):
    start = spec.index(FENCE + "markdown", start) + 1
    end = spec.index(FENCE, start)
    blocks.append(spec[start:end])
    start = end + 1
base = show(PAGE)
gains = next(i for i, l in enumerate(base) if l.endswith("counts as an addition, and the CHANGELOG names it."))
first = next(i for i in range(gains + 1, len(base)) if base[i].startswith("A new std module that programs `import`"))
last = next(i for i in range(first, len(base)) if base[i] == "")
want = base[:gains + 1] + blocks[0] + [""] + blocks[1] + base[last:]
have = open(PAGE, encoding="utf-8").read().split("\n")
if have == want:
    print(f"stability: ok ({len(blocks[0])} and {len(blocks[1])} lines of the spec's passages at "
          f":{gains + 2}-{gains + 1 + len(blocks[0])} and :{gains + 3 + len(blocks[0])}-"
          f"{gains + 2 + len(blocks[0]) + len(blocks[1])}, {len(have)} lines)")
    sys.exit(0)
n = next((i for i, (a, b) in enumerate(zip(have, want)) if a != b), min(len(have), len(want)))
print(f"stability: FAILED at {PAGE}:{n + 1}: the page differs from f649ea52's with the spec's passages")
sys.exit(1)
NOVA_64_EOF
```

```sh
cat > "$P/exec64/redate.sh" <<'NOVA_64_EOF'
#!/usr/bin/env bash
# redate.sh [--check] stdlib|records DATE: date a commit's own records
# DATE (YYYY-MM-DD, the commit's day in UTC), as the main session's ruling
# (b) has it: ADR 0066's Status and every dated note take the day of the
# commit that writes them.
#   stdlib:  Task 7's commit, four places of nova-spec/20-STDLIB.md: the
#            index's "`std/regex`: now §20 (DATE, ADR 0066)." and the
#            old section's "Now §20 (DATE, ADR 0066).", the dated note
#            "**Amended DATE (branch `...`," and §20's "**Added DATE
#            (branch `...`), numbered".
#   records: Task 8's commit, nine places: ADR 0066's Status, "Accepted
#            (DATE). Branch `...`"; the plan's two 6.4 notes, "**Amended
#            DATE (6.4, branch `...`," and "**Amended DATE (6.4, ADR
#            0066):**"; and the six notes "**Amended DATE (branch `...`,
#            ADR" (the master spec's, ADR 0025's three, 0063's and 0064's).
#            The CHANGELOG's entries carry no day.
# Each place is found by the words around it, never by its date alone,
# and rewritten whatever date it holds, so the script can run again; with
# --check nothing is written. Then it checks, against f649ea52 over the
# set's files alone: each place holds DATE; no line the set removes holds
# a date; and every other date in the lines it adds is history, each found
# by its own words and exactly as written, whatever DATE is: in ADR 0066
# the spec's approval, the user's decisions and rulings and the research,
# each of 2026-12-05. On 2026-12-05 the history's day is the records' own:
# only the words tell them apart. Dates in file names (DATE-phase-...) are
# names, not dates. A removed line that holds a date is named by its file
# and the date, never by its text. Run from the repository's root, after
# the set's block is applied, before or after its commit.
set -euo pipefail
MODE=write
if [ "${1:-}" = --check ]; then MODE=check; shift; fi
SET=${1:-}; D=${2:-}
case "$SET" in stdlib|records) ;; *) echo "usage: redate.sh [--check] stdlib|records DATE" >&2; exit 1 ;; esac
[[ $D =~ ^20[0-9][0-9]-[01][0-9]-[0-3][0-9]$ ]] && [ "$(date -u -d "$D" +%F 2>/dev/null)" = "$D" ] ||
  { echo "redate: not a date: $D" >&2; exit 1; }
MODE=$MODE SET=$SET D=$D python3 - <<'PY'
import collections, os, re, subprocess, sys
D, MODE, SET = os.environ["D"], os.environ["MODE"], os.environ["SET"]
DATE = r"\d{4}-\d{2}-\d{2}"
B = re.escape("`claude/loving-archimedes-frtf5q-64`")
ADR, PLAN, MS = "docs/adr/0066-std-regex.md", "docs/phase-6-plan.md", "nova-spec/00-MASTER-SPEC.md"
STDLIB = "nova-spec/20-STDLIB.md"
NOTES = [(MS, 1), ("docs/adr/0025-phase-2-boundary.md", 3), ("docs/adr/0063-the-playground.md", 1),
         ("docs/adr/0064-the-stability-promise.md", 1)]
SETS = {
    "stdlib": ([STDLIB], [
        ("20-STDLIB.md's index line", STDLIB, r"(?m)^(`std/regex`: now §20 \()(%s)(, ADR 0066\)\.)$" % DATE, 1),
        ("20-STDLIB.md's old section", STDLIB, r"(?m)^(Now §20 \()(%s)(, ADR 0066\)\.)$" % DATE, 1),
        ("20-STDLIB.md's dated note", STDLIB, r"(?m)^(\*\*Amended )(%s)( \(branch %s,)$" % (DATE, B), 1),
        ("20-STDLIB.md's §20", STDLIB, r"(?m)^(\*\*Added )(%s)( \(branch %s\), numbered)$" % (DATE, B), 1),
    ]),
    "records": ([ADR, "CHANGELOG.md", PLAN] + [f for f, _ in NOTES], [
        ("ADR 0066's Status", ADR, r"(?m)^(Accepted \()(%s)(\)\. Branch %s)$" % (DATE, B), 1),
        ("the plan's 6.4 note", PLAN, r"(?m)^(\*\*Amended )(%s)( \(6\.4, branch %s,)$" % (DATE, B), 1),
        ("the plan's note on §5's CI time", PLAN, r"(?m)^(\s*\*\*Amended )(%s)( \(6\.4, ADR 0066\):\*\*)" % DATE, 1),
    ] + [(f"the note in {f}", f, r"(?m)^(\s*\*\*Amended )(%s)( \(branch %s, ADR)$" % (DATE, B), n) for f, n in NOTES]),
}
# History, each by its words: (file, pattern whose group 1 is the date, the date, how many).
HISTORY = [
    (ADR, r"approved on (%s) as drafted" % DATE, "2026-12-05", 1),
    (ADR, r"The user's decisions of (%s), after" % DATE, "2026-12-05", 1),
    (ADR, r"The user's rulings of (%s) on the prototype's second part" % DATE, "2026-12-05", 1),
    (ADR, r"The research of (%s) found" % DATE, "2026-12-05", 1),
]
FILES, PLACES = SETS[SET]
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
                        "--src-prefix=a/", "--dst-prefix=b/", "-U0", "f649ea52", "--", *FILES],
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
for path, rx, date, count in HISTORY:
    if path not in FILES:
        continue
    got = [m.group(1) for m in re.finditer(rx, texts[path])]
    ok = got == [date] * count
    bad += not ok
    print(f"redate: history in {path}, /{rx.replace(DATE, 'DATE')}/: {', '.join(got) or 'NOT FOUND'}"
          + ("" if ok else f"  <- FAILED, expected {date} x{count}"))
    texts[path] = re.sub(rx, lambda m: m.group(0).replace(m.group(1), "HISTORY"), texts[path])
left = {f: dict(collections.Counter(re.findall(r"(%s)(?!-phase)" % DATE, t))) for f, t in texts.items()}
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
NOVA_64_EOF
```

- [ ] **Step 2: The check fails.** `python3 -I "$P/exec64/stab64.py"; echo
  "exit $?"`. Expected: `stability: FAILED at docs/stability.md:120: the
  page differs from f649ea52's with the spec's passages` and `exit 1`.
- [ ] **Step 3: The docs.** `patch_block t7-code` (the block below).

<!-- patch t7-code -->
````diff
diff --git a/docs/stability.md b/docs/stability.md
index 0813051d..8c260a87 100644
--- a/docs/stability.md
+++ b/docs/stability.md
@@ -117,11 +117,16 @@ new name in std's prelude, since a program's own item of that name hides
 it. An addition that can, rarely, change what a name or method call
 reaches, such as a new method on a std type that a program also gets from
 a trait of its own, counts as an addition, and the CHANGELOG names it.
-
-A new std module that programs `import`, as they import `dom` and `ui`,
-reserves its name: a project module or dependency of that name stops
-building, so such a module needs an RFC that weighs it. A new keyword
-comes only with a new edition.
+So does a new public name in a std module that programs `import`: a
+module that imports all of it (`import regex`) and has an item or
+another import of that name stops building, with E0002, while a module
+that imports only the names it uses (`import regex::{Regex}`) is not
+affected, and std's documentation shows that form first.
+
+A new std module that programs `import`, as they import `dom`, `ui` and
+`regex`, reserves its name: a project module or dependency of that name
+stops building, so such a module needs an RFC that weighs it. A new
+keyword comes only with a new edition.
 
 **Exceptions.** Two kinds of fix may break a program in a minor or patch
 release: a **soundness fix**, when Nova accepted a program its rules
diff --git a/nova-spec/20-STDLIB.md b/nova-spec/20-STDLIB.md
index 7f4244e3..4aa3198a 100644
--- a/nova-spec/20-STDLIB.md
+++ b/nova-spec/20-STDLIB.md
@@ -48,6 +48,7 @@ ships, with `exit`; `spawn` and `env` do not exist.
 `std/regex` alone has no section, and is not built. How much of each module
 in this index shipped by `v0.2.0` is recorded in
 `docs/adr/0025-phase-2-boundary.md`'s inventory table.
+`std/regex`: now §20 (2026-12-05, ADR 0066).
 
 **AMENDED 2026-10-16 (branch `claude/loving-archimedes-frtf5q`): `std/dom`**,
 a WASM build's only, is std's first module outside the prelude: a program
@@ -97,6 +98,18 @@ it did. They are listed in
 `docs/superpowers/specs/2026-10-21-phase-4-7-fullstack-blog-design.md` §4
 (ADR 0046).
 
+**Amended 2026-12-05 (branch `claude/loving-archimedes-frtf5q-64`,
+ADR 0066): `std/regex`**, on both targets, is built and imported, with
+`import regex` or `import regex::{Regex}`. In place of
+"PCRE-compatible" it takes a documented subset, §20: Perl's syntax as
+Rust's `regex` crate reads it, without backreferences, look-around,
+atomic groups, possessive quantifiers, recursion, conditionals,
+Unicode classes, verbose mode or POSIX classes, each an error that
+names it; `\d`, `\w`, `\s`, `\b` and `(?i)` are ASCII; without `m`,
+`$` matches only at the end, not before a final newline as PCRE's
+does; and matching takes time linear in the text. The name `regex` is
+std's, as `dom` and `ui` are.
+
 ---
 
 ## 2. `std/core` — Foundational Types
@@ -2726,6 +2739,7 @@ a section, §17, appended after this one for the same reason.
 **AMENDED 2026-10-06 (branch `phase-2-closeout`):** `std/strings` and
 `std/bytes` now have sections too, §18 and §19, appended for the same reason.
 `std/regex` alone has none, and is not built.
+Now §20 (2026-12-05, ADR 0066).
 
 ```nova
 module std.net
@@ -3221,3 +3235,238 @@ on both targets; `tests/runtime/bytes_hex.nova` runs natively, under
 `NOVA_GC_STRESS=1`, and in the WASM gate
 (`docs/superpowers/specs/2026-10-21-phase-4-7-fullstack-blog-design.md` §5;
 ADR 0046).
+
+---
+
+## 20. `std/regex`
+
+**Added 2026-12-05 (branch `claude/loving-archimedes-frtf5q-64`), numbered
+out of the module-index order** for the reason §16's opening note gives.
+`std/regex` is regular expressions written in Nova, a parser, a compiler
+and a Pike VM in `std/regex/lib.nova`, with no builtin and no runtime
+function, on both targets and in the playground
+(`docs/superpowers/specs/2026-12-05-phase-6-4-std-regex-design.md`; ADR
+0066). In place of the index's "PCRE-compatible" it takes a documented
+subset of Perl's syntax as Rust's `regex` crate reads it.
+
+```nova
+// A compiled pattern, checked once, then matched against any number of texts.
+pub record Regex { /* private: the pattern, the program, the group names */ }
+impl Regex {
+    // Compiles `pattern`, or returns a `RegexError` saying what is wrong and where.
+    pub fn new(pattern: String) -> Result<Regex, RegexError>
+    // `text` with every character a pattern gives a meaning escaped.
+    pub fn escape(text: String) -> String
+    // The pattern this `Regex` was compiled from, as given.
+    pub fn as_str(self) -> String
+    // Whether the pattern matches anywhere in `text`.
+    pub fn is_match(self, text: String) -> Bool
+    // The first match in `text`, or `None`.
+    pub fn find(self, text: String) -> Option<Match>
+    // Every match in `text`, left to right, none overlapping another.
+    pub fn find_all(self, text: String) -> [Match]
+    // The first match in `text` with its groups, or `None`.
+    pub fn captures(self, text: String) -> Option<Captures>
+    // Every match in `text` with its groups, left to right.
+    pub fn captures_all(self, text: String) -> [Captures]
+    // `text` with its first match replaced by `replacement`, its `$` forms expanded.
+    pub fn replace(self, text: String, replacement: String) -> String
+    // `text` with every match replaced by `replacement`, as `replace` does one.
+    pub fn replace_all(self, text: String, replacement: String) -> String
+    // The pieces of `text` between the matches, left to right.
+    pub fn split(self, text: String) -> [String]
+}
+
+// A match: where it starts and ends, in characters, and the text it covers.
+pub record Match { /* private: start, end, text */ }
+impl Match {
+    // The index of the match's first character in the text, from 0.
+    pub fn start(self) -> Int
+    // The index just past the match's last character.
+    pub fn end(self) -> Int
+    // The text the match covers.
+    pub fn text(self) -> String
+}
+
+// A match with its groups: group 0 is the whole match, then each `(` in order.
+pub record Captures { /* private: each group's match, the names */ }
+impl Captures {
+    // Group `i`'s match, or `None` if it did not take part or does not exist.
+    pub fn get(self, i: Int) -> Option<Match>
+    // The match of the group named `name`, or `None`, as `get`.
+    pub fn name(self, name: String) -> Option<Match>
+    // The number of groups, group 0 included.
+    pub fn len(self) -> Int
+}
+
+// The error `Regex::new` returns for a pattern it does not accept.
+pub record RegexError {
+    // What is wrong, such as `unclosed group`; the words may change in any release.
+    pub message: String,
+    // Where in the pattern the problem was found, in characters from 0.
+    pub at: Int,
+}
+```
+
+- **Importing.** A program imports the module, as it imports `ui`; it is
+  glob-imported into no module. `import regex::{Regex}` binds the names it
+  lists, and is the form the documentation shows first: `import regex`
+  binds every public name, `Regex`, `Match`, `Captures` and `RegexError`,
+  and a module that also has an item or another import of one of those
+  names, or of a name a later release adds, stops building with E0002
+  (`docs/stability.md`). The name `regex` is std's, as `dom` and `ui` are:
+  a project module of that name that an `import` reaches is E0093, and
+  `nova new regex`, a package named `regex` and a dependency of that name
+  are refused.
+- **Syntax.** A pattern is read character by character, every character a
+  Unicode scalar value:
+
+  | Form | Meaning |
+  |---|---|
+  | any other character | itself: whitespace and `#` too, as there is no verbose mode, and `]` and `}` outside a class |
+  | `\.`, `\\`, `\ `, `\#` | a `\` before an ASCII character that is not a letter, a digit, `<` or `>` stands for that character |
+  | `\a` `\f` `\t` `\n` `\r` `\v` | U+0007, U+000C, U+0009, U+000A, U+000D, U+000B |
+  | `\x7F`, `\x{1F600}` | the character of that hexadecimal value, two digits, or one or more in braces; a scalar value |
+  | `.` | any character but `\n`; under `s`, any character |
+  | `[abc]`, `[a-z]`, `[^,]` | a class: its characters and ranges, or, after `^`, every other character; the escapes and Perl classes may stand inside; `-` first or last, and `]` first, are literal; a range's first end is not after its second |
+  | `\d` `\w` `\s`, `\D` `\W` `\S` | `[0-9]`, `[0-9A-Za-z_]`, `[\t\n\v\f\r ]`, and each one's complement over every character |
+  | `^`, `$` | the text's start and end; under `m`, also just after and just before each `\n` |
+  | `\A`, `\z` | the text's start and end, whatever the flags |
+  | `\b`, `\B` | where one side is an ASCII word character and the other is not, the text's ends counting as not; and where both sides agree |
+  | `*`, `+`, `?` | 0 or more, 1 or more, 0 or 1, greedy; lazy with a `?` after |
+  | `{n}`, `{n,}`, `{n,m}` | exactly `n`, at least `n`, `n` to `m`: counts of 0 to 1,000, written without spaces; lazy with a `?` after; a `{` always starts one |
+  | `(...)` | a group that captures, numbered from 1 by its `(` |
+  | `(?<name>...)`, `(?P<name>...)` | a group that captures, with a name: an ASCII letter or `_`, then letters, digits and `_`; each name once |
+  | `(?:...)` | a group that captures nothing |
+  | `(?ims-ims)`, `(?ims-ims:...)` | the flags `i` (ASCII case-insensitive), `m` (multi-line anchors) and `s` (`.` matches `\n`) set, or cleared after `-`, from there to the end of the enclosing group, across later `\|` branches, or for the group alone |
+  | `x\|y` | `x` or `y`, `x` preferred; a branch may be empty |
+
+  A quantifier may follow any atom but a flag group, an anchor included.
+  `Regex::escape` puts a `\` before each of `\ . + * ? ( ) | [ ] { } ^ $ #
+  & - ~`, as Rust's crate does, so the pattern matches the text alone.
+- **Reserved forms.** Each form the subset leaves out is an error that
+  names it, so it can be added later without changing what a pattern
+  that compiles means: backreferences, `\0` to `\9`, `\k<n>`, `\g1` and
+  `(?P=n)` (`backreferences are not supported`); look-around, `(?=`,
+  `(?!`, `(?<=` and `(?<!` (`look-around, including look-ahead and
+  look-behind, is not supported`); atomic groups, `(?>...)` (`atomic groups
+  are not supported`); possessive quantifiers, `a*+`, `a++`, `a?+` and
+  `a{2}+` (`possessive quantifiers are not supported`); a quantifier after
+  a quantifier, `a**` (`a quantifier cannot follow another quantifier`);
+  recursion, `(?R)`, `(?1)`, `(?+1)`, `(?-1)`, `(?&n)` and `(?P>n)`
+  (`recursion is not supported`); conditionals, `(?(1)a)` (`conditionals
+  are not supported`); comments, `(?#...)` (`comments (?#...) are not
+  supported`); verbose mode, `(?x)` (`verbose mode (?x) is not
+  supported`); any other flag, such as `(?U)` (`the flag U is not
+  supported; the flags are i, m and s`); Unicode classes, `\pL`,
+  `\p{Greek}` and `\P{L}` (`Unicode classes are not supported`); special
+  word boundaries, `\b{start}` (`special word boundaries are not
+  supported`); POSIX classes, `[[:alpha:]]` (`POSIX classes such as
+  [:alpha:] are not supported`); a `[` inside a class (`nested classes are
+  not supported; escape the [ as \[`); class set operations, `&&`, `--`
+  and `~~` (`class set operations (&&, --, ~~) are not supported`); and
+  every other escape, such as `\G`, `\Z`, `\K`, `\R`, `\X`, `\h`, `\e`,
+  `\u`, `\<` and `\>` (`unrecognized escape sequence`).
+- **Semantics.** Leftmost-first: of the matches that start leftmost, the
+  one the pattern prefers, an alternation's first branch that matches, a
+  greedy quantifier's longest and a lazy one's shortest, in the order an
+  engine that backtracks tries them, as Perl and PCRE do, not POSIX's
+  leftmost-longest. Rust's crate departs from that order where an
+  alternation's branches share a first part that can match in more than
+  one way: `a?ab|a?bc` on `abc` gives `0..2` here, `0..3` there.
+  **Without `m`, `$` matches only at the text's end,** not before a final
+  `\n` as PCRE's does: Rust's and RE2's reading. A group that took part
+  holds where it last matched, so in `(a)*` on `aa` group 1 is `1..2`; one
+  that did not is `None`. Successive matches, those of `find_all`,
+  `captures_all`, `split` and `replace_all`, follow Rust's rule: each
+  search starts where the last match ended, and an empty match where the
+  last one ended is skipped, the search going on one character later, so
+  `a*` on `baaa` gives `0..0` and `1..4`, and `""` on `ab` gives `0..0`,
+  `1..1` and `2..2`. Assertions see the whole text: a later search's `^`
+  does not match at its start.
+- **Unicode.** `\d`, `\w`, `\s` and `\b` are ASCII, and `(?i)` folds the
+  ASCII letters alone, a class folded before it is negated, so `(?i)[^a]`
+  matches neither `a` nor `A`. Every other character matches only itself:
+  `(?i)é` does not match `É`, `(?i)k` does not match U+212A, and `\w` does
+  not match `é`, where Rust's crate, by Unicode, would. A non-ASCII
+  character in a pattern, a class or a range is one character, and no
+  match splits one.
+- **Offsets.** A `Match`'s `start` and `end` and a `RegexError`'s `at`
+  count characters, as every index of `std/strings` does (§18); `end` is
+  exclusive. A `Match` holds its text, so `text()` needs no `slice`, which
+  decodes the whole string.
+- **`split`** gives the text before the first match, between each two and
+  after the last, each kept even when empty, as Rust's crate does:
+  `\s*,\s*` on `a , b,` gives `["a", "b", ""]`, `,` on `""` gives `[""]`,
+  and `""` on `ab` gives `["", "a", "b", ""]`. It differs from
+  `String::split` (§18) on an empty separator, where `"ab".split("")` gives
+  `["a", "b"]` and `"".split("")` gives `[]`.
+- **Replacement.** In `replace`'s and `replace_all`'s `replacement`, `$1`
+  and `${1}` stand for group 1's text, `$name` and `${name}` for the named
+  group's, `$0` for the whole match, and `$$` for one `$`. A reference
+  without braces is the longest run of ASCII letters, digits and `_` after
+  the `$`, so `$1a` names a group `1a`, and `${1}a` is group 1 then `a`;
+  `${+1}` is group 1, as Rust reads it. A group that does not exist or
+  took no part, and a name no group has, give the empty text; an unclosed
+  `${`, and a `$` before any other character or at the end, stand for
+  themselves. No replacement is an error: these are Rust's crate's rules.
+  **In a normal string, `${` starts an interpolation:** `"${1}"` is the
+  string `1`, and `"${name}"` interpolates a variable `name` or fails with
+  E0001. Write a braced form in a raw string, `r"${m}/${y}"`; the forms
+  without braces, such as `"$2/$1"`, mean the same in either.
+- **Errors.** `Regex::new` stops at the first problem it finds and returns
+  `RegexError`: `message` says what is wrong, in Rust's crate's words for
+  the mistakes the two share (`unclosed group`, `unopened group`,
+  `repetition operator missing expression` and the like) and in Nova's
+  own for the reserved forms and the limits; `at` is the index, in
+  characters, of the character the problem is about, such as the `(` of a
+  group never closed. The words are outside the stability promise and may
+  change in any release; `tests/runtime/regex_errors.stdout` holds every
+  one. `RegexError` has no `kind`, and, as no std error does, implements
+  neither `Display` nor `Debug`.
+- **Limits.** Groups nest at most 128 deep: the 129th open `(` is `groups
+  nest too deeply: the limit is 128`. A count is at most 1,000: `a{1001}`
+  is `repetition count too large: the limit is 1,000`, at its first digit,
+  however many digits follow. A pattern compiles to at most 10,000
+  instructions: past it, `the pattern is too large: it compiles to more
+  than 10,000 instructions`, at the start of the smallest part past the
+  cap. Sizes are known before anything is emitted, so
+  `(?:(?:a{1000}){1000}){1000}` is refused at once. Realistic patterns
+  compile to tens or hundreds of instructions; only counted forms reach
+  thousands. `Regex::new` returns an error for every pattern it refuses
+  and never panics on one.
+- **Time and memory.** Matching takes time linear in the text: one search,
+  as `is_match`, `find` and `captures` run, takes time proportional to the
+  pattern's compiled size times the text's length, whatever the pattern,
+  since no path is ever tried twice; `(a+)+$` on 100,000 `a`s and a `!`
+  takes milliseconds. `find_all`, `captures_all`, `split` and
+  `replace_all` run one search per match, and a search may read to the
+  text's end before it settles on a match near its start, so they can
+  take time proportional to the number of matches times the text's length
+  (`.*[^A-Z]|[A-Z]` on `AAAA`, Rust's own caveat). `captures` keeps two
+  positions per group for each path it follows, so on a pattern with many
+  groups it can take up to about 12 times as long as `find`, as it did at
+  the 10,000-instruction cap. This is how the engine behaves, not a
+  promise of speed (`docs/stability.md`). Each call allocates its working
+  arrays once, before its first step, about the program's size times the
+  positions it keeps (up to about 10 MB for `captures` at the cap), and
+  nothing in its step loop; the text is walked by its UTF-8 bytes, never
+  decoded whole. On WASM a synchronous `main` never collects (ADR 0040),
+  so a loop of calls there grows by each call's arrays; an `async fn main`
+  that yields lets the collector run.
+- **Targets.** Both, the same module, with no builtin; and the
+  playground, whose ninth example, "Regular expressions", is
+  `tests/runtime/regex_tour.nova`. Every program checks the module, as it
+  checks every std module, imported or not; only a program that calls it
+  emits its code.
+- **Tests.** The goldens `regex_syntax`, `regex_semantics`, `regex_api`,
+  `regex_replace`, `regex_errors`, `regex_limits`, `regex_linear` and
+  `regex_tour` in `tests/runtime/` run under `nova run`, `nova build`,
+  `--release` and `--target wasm` under Node, `regex_linear` within a time
+  bound (`regex_linear_runs_within_its_bound`).
+  `crates/nova-cli/tests/regex_oracle.rs` compares every operation's
+  answers with those of the `regex` crate 1.13.1, a dev-dependency, on a
+  corpus drawn from fixed seeds, natively and under Node.
+  `regex_searches_a_long_text_in_a_synchronous_main_within_memory` searches
+  2,000,000 characters in a synchronous `main` on WASM, and std's
+  documentation tests run the module's examples.
diff --git a/std/regex/lib.nova b/std/regex/lib.nova
index 393319ac..a4b9d8d1 100644
--- a/std/regex/lib.nova
+++ b/std/regex/lib.nova
@@ -4,10 +4,10 @@
 //! A program imports this module, as it imports `ui`. `import
 //! regex::{Regex}` binds the names it lists, and is the form to prefer: a
 //! module that writes `import regex` binds every public name, `Regex`,
-//! `Match`, `Captures` and `RegexError`, and stops building, with E0002, if it has an
-//! item or another import of one of those names, or of a name a later
-//! release adds. The name `regex` is std's, so no module or dependency of a
-//! project may take it.
+//! `Match`, `Captures` and `RegexError`, and stops building, with E0002, if
+//! it has an item or another import of one of those names, or of a name a
+//! later release adds. The name `regex` is std's, so no module or
+//! dependency of a project may take it.
 //!
 //! The syntax is a subset of Perl's as Rust's `regex` crate reads it,
 //! described in full in `nova-spec/20-STDLIB.md` §20: literals and escapes,
@@ -18,7 +18,8 @@
 //! leaves out, such as backreferences and look-around, is an error that
 //! names it. Write a pattern in a raw string, `r"\d+"`, which keeps each
 //! `\` as written: a normal string knows no `\d`, and reads `${` as the
-//! start of an interpolation.
+//! start of an interpolation, so a replacement's braced forms, `${1}` and
+//! `${name}`, belong in a raw string too.
 //!
 //! `\d`, `\w`, `\s` and `\b` are ASCII, and `(?i)` folds the ASCII letters
 //! alone: `\w` does not match `é`. Of the matches that start leftmost,
@@ -39,9 +40,13 @@
 //! positions per group for each path it follows, so on a pattern with
 //! many groups it costs more than `find`, up to about 12 times at the
 //! largest programs. This is how the engine behaves, not a promise of any
-//! speed. Groups nest at most 128 deep, a count such as `{1000}` is at
-//! most 1,000, and a pattern compiles to at most 10,000 instructions: a
-//! pattern past a limit is an error that names it.
+//! speed. Each call allocates its working arrays once, about the program's
+//! size times the positions it keeps, and nothing for each character, the
+//! text walked by its bytes; in a synchronous `main` on WASM, which never
+//! collects, a loop of calls grows by that much each call. Groups nest at
+//! most 128 deep, a count such as `{1000}` is at most 1,000, and a pattern
+//! compiles to at most 10,000 instructions: a pattern past a limit is an
+//! error that names it.
 //!
 //! ```
 //! import regex
@@ -50,19 +55,35 @@
 //! let re = Regex::new(r"(?<y>\d{4})-(?<m>\d{2})-(?<d>\d{2})").unwrap()
 //! let text = "from 2026-12-05 to 2027-01-31"
 //!
+//! assert(re.is_match(text), "a date")
 //! let first = re.find(text).unwrap()
 //! assert_eq(first.start(), 5) // counted in characters
+//! assert_eq(first.end(), 15)
 //! assert_eq(first.text(), "2026-12-05")
-//! assert(re.is_match(text), "a date")
-//! assert_eq(re.captures(text).unwrap().name("m").unwrap().text(), "12")
 //! assert_eq(re.find_all(text).len(), 2)
-//! assert_eq(re.split(text)[1], " to ")
+//!
+//! // The groups, by number and by name: group 0 is the whole match.
+//! let c = re.captures(text).unwrap()
+//! assert_eq(c.len(), 4)
+//! assert_eq(c.get(1).unwrap().text(), "2026")
+//! assert_eq(c.name("m").unwrap().text(), "12")
+//! assert_eq(re.captures_all(text)[1].name("y").unwrap().text(), "2027")
+//!
+//! // `${d}` names a group, so the replacement is a raw string too.
+//! assert_eq(re.replace(text, r"${d}/${m}/${y}"), "from 05/12/2026 to 2027-01-31")
 //! assert_eq(re.replace_all(text, r"${d}/${m}/${y}"), "from 05/12/2026 to 31/01/2027")
+//! assert_eq(re.split(text)[1], " to ")
+//!
+//! // A text matched as it is, its special characters escaped.
+//! assert_eq(Regex::new(Regex::escape("1+1")).unwrap().as_str(), r"1\+1")
 //!
 //! // A pattern Regex::new refuses: what is wrong, and where.
 //! match Regex::new(r"(\d+") {
 //!     Ok(_) => panic("an unclosed group is an error")
-//!     Err(e) => assert_eq(e.at, 0)
+//!     Err(e) => {
+//!         assert_eq(e.message, "unclosed group")
+//!         assert_eq(e.at, 0)
+//!     }
 //! }
 //! ```
 
````

- [ ] **Step 4: The day, and the checks.** Each a command of its own:

  ```sh
  bash "$P/exec64/redate.sh" stdlib "$(date -u +%F)"
  bash "$P/exec64/redate.sh" --check stdlib 2026-01-01 | tail -n 1
  bash "$P/exec64/redate.sh" --check stdlib "$(date -u +%F)" | tail -n 1
  python3 -I "$P/exec64/stab64.py"; echo "exit $?"
  ```

  Expected, `DAY` the commit's UTC day:

  ```
  redate: 20-STDLIB.md's index line (nova-spec/20-STDLIB.md): DAY
  redate: 20-STDLIB.md's old section (nova-spec/20-STDLIB.md): DAY
  redate: 20-STDLIB.md's dated note (nova-spec/20-STDLIB.md): DAY
  redate: 20-STDLIB.md's §20 (nova-spec/20-STDLIB.md): DAY
  redate: ok
  ```

  then `redate: FAILED` (a wrong day), `redate: ok`, and `stability: ok (5
  and 4 lines of the spec's passages at :120-124 and :126-129, 219
  lines)` with `exit 0`. The block carries 2026-12-05 in each place (the
  split's day); on another day the first command rewrites the four lines.
- [ ] **Step 5: Run** (decision 30). As Task 1, Step 4 (prefix `s7`,
  `sh-7.txt`). Expected: `1330 1 8` (153 s), `2 0 0`, `1590 0 1` (239
  s): `2922 1 9 117` (the oracle 9.67 s); `SH` 73 passed in about 212 s
  (211.67 s); the replay read 9,119 MiB before the third run (no
  `dedup.py`), 6,683 right after it. Then `cleantmp`, and Task 1, Step
  5's checks.
- [ ] **Step 6: Commit.** `git add -A`; `git status --short` lists three
  `M`; `git commit -F "$P/exec64/msg-64-t7.txt"`; then `bash
  "$P/exec64/redate.sh" --check stdlib "$(TZ=UTC git log -1
  --date=format-local:%Y-%m-%d --format=%ad)" | tail -n 1` prints
  `redate: ok` (if the day turned before the commit, Step 4's first
  command runs again and the commit is amended, before Task 8). `git diff
  --stat ce2441f9 HEAD -- . ':(exclude)docs/superpowers'` prints nothing
  on 2026-12-05; on another day the dated lines alone (`1 file changed, 4
  insertions(+), 4 deletions(-)`).

### Task 8: docs: ADR 0066, std/regex, and the notes for 6.4

**Files:** create `docs/adr/0066-std-regex.md`; modify `CHANGELOG.md`
(`[Unreleased]`: `### Added`'s `std/regex` and `### Changed`'s stability
page), `docs/phase-6-plan.md` (the 6.4 note and the note on §5's CI time),
`nova-spec/00-MASTER-SPEC.md` and ADRs 0025 (three), 0063 and 0064 (their
dated notes, rulings (a) and (b)); as §8 lists the records, with ADR
0064's note (amendment item 25).

- [ ] **Step 1: The message and the records' scripts.**

```sh
cat > "$P/exec64/msg-64-t8.txt" <<'EOF'
docs: ADR 0066, std/regex, and the notes for 6.4

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  `cites66.py`, ADR 0066's citations, each `path:line` with the words its
  lines must hold:

```sh
cat > "$P/exec64/cites66.py" <<'NOVA_64_EOF'
#!/usr/bin/env python3
"""cites66.py: the citation check of ADR 0066 (Task 8), run from the
repository's root (as 6.3's cites65.py).

Usage: python3 -I cites66.py [ADR]

Every backticked `path:line` (or `:line`, `:a-b`) in ADR 0066, in order,
is a row of ROWS: (the citation's text, the file it names, words that
must occur in the cited lines). Each row's file must exist in the working
tree (Task 8's, with the records), the lines must exist, the first and
last cited lines must not be blank, and every word must occur within the
cited lines. The one citation of the `regex` crate's own source,
`regex-syntax/src/hir/mod.rs:3027`, is read from cargo's registry, where
`Cargo.lock`'s regex-syntax 0.8.11 is unpacked, and reported as not read
if it is not there. A citation in the ADR not in ROWS, or out of order,
fails. Prints each row and a last line `cites: ok N` or `cites: FAILED`.
"""
import glob
import os
import re
import sys

ADR = sys.argv[1] if len(sys.argv) > 1 else "docs/adr/0066-std-regex.md"
PLAN = "docs/phase-6-plan.md"
STAB = "docs/stability.md"
SELF = "crates/nova-cli/tests/selfhost.rs"
DUMP = "crates/nova-resolver/src/dump.rs"
INDEX = "crates/nova-driver/tests/index_complete.rs"
CRATE = "regex-syntax-0.8.11/src/hir/mod.rs"

ROWS = [
    ('`docs/phase-6-plan.md:578-596`', PLAN, ['### 6.4 — `std/regex`', 'both targets; a check against an oracle (§3 decision 12) or left to', '(`Regex::new`, `is_match`, `find`, `captures`, `replace`, `split`).']),
    ('`docs/phase-6-plan.md:115-119`', PLAN, ['- **P9, before the freeze:** what would break later (an `@deprecated`', "seeing a program's impls and float `%` failing `build --release`;", 'handlers that can await. UDP and Unix sockets, AEAD, `Queue`,']),
    ('`:578-596`', PLAN, ['### 6.4 — `std/regex`', 'both targets; a check against an oracle (§3 decision 12) or left to', '(`Regex::new`, `is_match`, `find`, `captures`, `replace`, `split`).']),
    ('`crates/nova-cli/tests/selfhost.rs:3150-3153`', SELF, ['"(Std target=native modules=22 ",', '(&["--test"], "(Std target=native mode=test modules=23 "),']),
    ('`:3205-3207`', SELF, ['"(Std target=native modules=22 ",', '"(Std target=native mode=test modules=23 ",']),
    ('`crates/nova-resolver/src/dump.rs:960`', DUMP, ['std.starts_with("(Std target=native modules=22 "),']),
    ('`:998`', DUMP, ['std.starts_with("(Std target=native mode=test modules=23 "),']),
    ('`:1002`', DUMP, ['assert!(std.contains("\\n  (Module 22 \\"$std.test\\" package=None)"));']),
    ('`crates/nova-driver/tests/index_complete.rs:257-261`', INDEX, ['// after `std_bodies_keep_their_impls`; 189 after 6.4 added', '// after `regex_replace` and `regex_api`, 195 after `regex_limits` and', 'assert_eq!(programs.len(), 196, "{programs:#?}");']),
    ('`:293-297`', INDEX, ["// `std_bodies_keep_their_impls`; 223 after 6.4's `std/regex`, 224 after", '// after `regex_replace` and `regex_api`, 230 after `regex_limits` and', 'assert_eq!(files, 231);']),
    ('`docs/stability.md:60-64`', STAB, ["- **The words of output meant for people:** diagnostics' messages,", "progress lines; the prose of `--help`. A diagnostic's code is promised", 'will make its format part of the promise.']),
    ('`regex-syntax/src/hir/mod.rs:3027`', CRATE, ['fn lift_common_prefix(hirs: Vec<Hir>) -> Result<Hir, Vec<Hir>> {']),
    ('`docs/stability.md:126-129`', STAB, ['A new std module that programs `import`, as they import `dom`, `ui` and', 'keyword comes only with a new edition.']),
    ('`docs/stability.md:199-202`', STAB, ['Nova is at 0.x, and the promise takes effect at `1.0.0`. Until then a', '([ADR 0062](adr/0062-phase-6-scope.md), decision 5). From `1.0.0`, a']),
    ('`docs/rfcs/README.md:28-30`', 'docs/rfcs/README.md', ['an issue; the maintainer may ask for an RFC. Before `1.0.0`, each', '([ADR 0062](../adr/0062-phase-6-scope.md), decision 5).']),
    ('`docs/adr/0062-phase-6-scope.md:146-156`', 'docs/adr/0062-phase-6-scope.md', ['5. **The stability promise** (P6), written in 6.2 and in force from', "wording, the generated JS's and WASM's internals, the playground, or", '`1.0.0`.']),
    ('`nova-spec/20-STDLIB.md:25`', 'nova-spec/20-STDLIB.md', ['std/regex        PCRE-compatible']),
    ('`docs/phase-6-plan.md:256`', PLAN, ['and `std/regex`, "PCRE-compatible" (`:25`). On WASM, `std/dom` has a']),
    ('`:582-584`', PLAN, ['VM), so no pattern makes a match exponential; a documented syntax, a', 'backreferences or lookaround; imported (`import regex`), not']),
    ('`docs/phase-6-plan.md:371`', PLAN, ['| 6.4 | nothing, if `std/regex` is in Nova; `regex` 1.13.1 (in']),
    ('`:796-799`', PLAN, ['- **Dependencies and tools** (§3 decision 12): no new crate, no change', "1.78, which CI's MSRV job checks."]),
    ('`.github/workflows/release.yml:15-26`', '.github/workflows/release.yml', ['pull_request:', '- crates/nova-cli/Cargo.toml', '- Cargo.lock', '- tools/vscode-nova/**']),
    ('`docs/phase-6-plan.md:667-670`', PLAN, ['the dependency inventory; fuzz targets in `cargo test` on fixed', 'the selfhost fuzzer drives N; the dependency check in CI (licences,']),
]


def crate_file():
    home = os.environ.get("CARGO_HOME", os.path.expanduser("~/.cargo"))
    found = sorted(glob.glob(os.path.join(home, "registry", "src", "*", CRATE)))
    return found[0] if found else None


def main():
    text = open(ADR, encoding="utf-8").read()
    found = re.findall(r"`[^`\n]*:\d+(?:-\d+)?`", text)
    bad = 0
    if found != [r[0] for r in ROWS]:
        extra = [c for c in found if c not in [r[0] for r in ROWS]]
        print(f"FAIL: the ADR's citations are not ROWS, in order; not in ROWS: {extra}")
        bad += 1
    n = 0
    for cite, path, words in ROWS:
        rng = cite.strip("`").rsplit(":", 1)[1]
        a, b = (int(x) for x in rng.split("-")) if "-" in rng else (int(rng), int(rng))
        if path == CRATE:
            path = crate_file()
            if path is None:
                print(f"{cite}: the crate's source is not unpacked here: not read")
                continue
        if not os.path.exists(path):
            print(f"FAIL {cite}: {path} does not exist")
            bad += 1
            continue
        lines = open(path, encoding="utf-8").read().split("\n")
        if b > len(lines) or not lines[a - 1].strip() or not lines[b - 1].strip():
            print(f"FAIL {cite}: lines {a}-{b} of {path} missing or blank at an end")
            bad += 1
            continue
        span = "\n".join(lines[a - 1:b])
        missing = [w for w in words if w not in span]
        if missing:
            print(f"FAIL {cite} ({path}): missing {missing}")
            bad += 1
            continue
        n += 1
        print(f"ok {cite} ({path.rsplit('/registry/src/', 1)[-1]}:{a}-{b}): {len(words)} words")
    print(f"cites: ok {n}" if not bad else f"cites: FAILED ({bad})")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
NOVA_64_EOF
```

  `recchk66.py`, the hashes and the privacy of the lines the records add,
  and that exactly the seven records differ (each of them, and no other
  file):

```sh
cat > "$P/exec64/recchk66.py" <<'NOVA_64_EOF'
#!/usr/bin/env python3
"""recchk66.py [FILE]...: Task 8's hash and privacy checks (as 6.3's
recchk65.py), run from the repository's root, before the records commit.
It reads the lines Task 8 adds against BASE, HEAD (Task 7's commit) unless
BASE66 names another (every line of an untracked file too), and every line
of each FILE given (the commit's message, its two trailer lines skipped).

hash: every word of 7 to 40 hex digits is a commit on `main` at the
  branch's base (an ancestor of 594bed59) named by 8 characters, or a word
  CLASSIFIED says is not a commit.
privacy: no local or scratch path, no branch but the records' own, no
  email, no model identifier or session link, no token, and no person's
  name built from git (never written here) or the owner's login.
pending: no "(pending)", "pending)" or "filled at execution", and no
  `<CI_RUN>` (the main session's ruling (d): the records name no CI run of
  their own pull request).
files: exactly the seven record files differ from BASE: each of the
  seven is changed or untracked, and no other file is.
Prints what it found and `recchk: ok` or `recchk: FAILED`. A failing
line is named by its file, its line number and the rule, never by its
text.
"""
import os
import re
import subprocess
import sys

BASE = os.environ.get("BASE66", "HEAD")
MAIN = "594bed59"
BRANCH = "claude/loving-archimedes-frtf5q-64"
FILES = {"docs/adr/0066-std-regex.md", "CHANGELOG.md", "docs/phase-6-plan.md",
         "nova-spec/00-MASTER-SPEC.md", "docs/adr/0025-phase-2-boundary.md",
         "docs/adr/0063-the-playground.md", "docs/adr/0064-the-stability-promise.md"}
TRAILERS = {"Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>",
            "Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN"}
CLASSIFIED = {}
PLACEHOLDERS = r"<CI_RUN>|\(pending\)|pending\)|filled at execution"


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
        name = w
        where = sorted(f"{f}:{n}" for f, n in at)
        if w in CLASSIFIED:
            print(f"hash {name}: {CLASSIFIED[w]}")
            continue
        full = git("rev-parse", "--verify", "--quiet", w + "^{commit}", check=False).strip()
        if full and len(w) == 8 and subprocess.run(["git", "merge-base", "--is-ancestor", full, MAIN]).returncode == 0:
            print(f"hash {name}: a commit on main ({git('log', '-1', '--format=%s', full).strip()[:50]})")
        else:
            print(f"FAIL hash {name} at {where}: not a commit on main by 8 characters, nor classified")
            bad += 1
    fam = "|".join(["op" + "us", "son" + "net", "hai" + "ku", "fa" + "ble"])
    scratch = os.environ.get("P", "/nonexistent")
    rules = [
        ("a local or scratch path", r"/tmp/|/home/|/root\b|/Users/|~/|(?<![\w$])\$P\b|scratch" + "pad"
         r"|\b(?:proto|split|exec|plan|r|s|env|fc|fix)64\b"),
        ("a branch not the records'", r"(?<![\w/.-])(?:proto|split)/|\b[\w./-]+-ci\b"),
        ("an email", r"[\w.+-]+@[\w-]+(?:\.[\w-]+)*\.[A-Za-z]{2,}\b"),
        ("a model identifier or session link", r"\bclaude-(?:%s|instant|\d)|\b(?:%s)\b|claude\.ai/" % (fam, fam)),
        ("a token", r"\b(?:ghp|gho|ghs|ghu|ghr|github_pat)_\w{8,}"
         r"|(?<![A-Za-z0-9])(?=[A-Za-z0-9]*[A-Z])(?=[A-Za-z0-9]*[a-z])(?=[A-Za-z0-9]*[0-9])[A-Za-z0-9]{20,}(?![A-Za-z0-9])"),
    ]
    people = names()
    branches = 0
    holders = []
    for f, n, l in lines:
        for b in re.findall(r"\bclaude/[\w./-]+", l):
            if b.rstrip(".,;)`") != BRANCH:
                print(f"FAIL {f}:{n}: a branch not the records'")
                bad += 1
            else:
                branches += 1
        for what, rx in rules:
            if re.search(rx, l, re.I):
                print(f"FAIL {f}:{n}: {what}")
                bad += 1
        if scratch in l:
            print(f"FAIL {f}:{n}: the scratch directory")
            bad += 1
        for name in people:
            if re.search(re.escape(name), l, re.I):
                print(f"FAIL {f}:{n}: a person's name, address or the owner's login (built from git)")
                bad += 1
        if re.search(PLACEHOLDERS, l):
            holders.append(f"{f}:{n}")
    for f in holders:
        print(f"FAIL {f}: a pending CI figure is left (ruling (d))")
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
          f"{len(people)} names built, {len(holders)} pending; files {sorted(changed | untracked)}")
    print("recchk: ok" if bad == 0 else f"recchk: FAILED ({bad})")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
NOVA_64_EOF
```

- [ ] **Step 2: The records.** `patch_block t8-code` (the block below).

<!-- patch t8-code -->
````diff
diff --git a/CHANGELOG.md b/CHANGELOG.md
index 579d6c25..791a3753 100644
--- a/CHANGELOG.md
+++ b/CHANGELOG.md
@@ -77,6 +77,21 @@ changes yet.
   and a provided method's line ending ` { ... }`, so changing either
   fails until the snapshots are updated; a std deprecation shows there
   too (6.3, ADR 0065).
+- **`std/regex`,** regular expressions written in Nova, imported with
+  `import regex` or `import regex::{Regex}`: `Regex::new`, which returns
+  a `RegexError` saying what is wrong and where, its `message` and its
+  `at`; `is_match`, `find`, `find_all`, `captures`, `captures_all`,
+  `replace` and `replace_all` with `$1`, `$name`, `${1}`, `${name}` and
+  `$$`, `split` and `Regex::escape`; a `Match` gives its offsets, in
+  characters, and its text. The syntax is a documented subset of Perl's,
+  as Rust's `regex` crate reads it, without backreferences or
+  look-around, each form it leaves out an error that names it; `\d`,
+  `\w`, `\s`, `\b` and `(?i)` are ASCII; matching takes time linear in
+  the text, within three limits the documentation declares. It runs on
+  both targets and in the playground, whose ninth example it is. The
+  name `regex` is std's: a project module that an `import` reaches, a
+  dependency and a package of that name are refused, as for `ui`
+  (6.4, ADR 0066).
 
 ### Changed
 
@@ -92,6 +107,12 @@ changes yet.
   `@deprecated("...")`, and the warning, E0106, which 6.3 brings;
   **E0082's list** of the known attributes names `deprecated`; and two of
   an attribute's parse errors say "in" once (6.3, ADR 0065).
+- **`docs/stability.md`, on names added to an imported std module:** a
+  new public name in a std module that programs `import` counts as an
+  addition the CHANGELOG names, since a module that imports all of it
+  and has an item of that name stops building, while one that imports
+  only the names it uses does not; and `regex` joins `dom` and `ui`
+  among the imported modules whose names are std's (6.4, ADR 0066).
 
 ### Fixed
 
diff --git a/docs/adr/0025-phase-2-boundary.md b/docs/adr/0025-phase-2-boundary.md
index 220354b6..4f0af28b 100644
--- a/docs/adr/0025-phase-2-boundary.md
+++ b/docs/adr/0025-phase-2-boundary.md
@@ -127,6 +127,11 @@ of it. "60-EXAMPLES §N" is a section of `nova-spec/60-EXAMPLES.md`. A bare
 | Both backends kept in lockstep | plan §5 | parity unverified | LLVM parity, below; backlog |
 | Sub-phases "independently gated, reviewed, and tagged" | plan §4 | 2.0 to 2.4 gated; 2.5 had no gate; none tagged | decided here |
 
+**Amended 2026-12-05 (branch `claude/loving-archimedes-frtf5q-64`, ADR
+0066):** the row `std/regex` is built, in 6.4: imported with `import
+regex`, on both targets, a documented subset of Perl's syntax in place
+of the module index's "PCRE-compatible" (`nova-spec/20-STDLIB.md` §20).
+
 **Status words:**
 - *Shipped:* a `v0.2.0` program can rely on it, within the limits its record
   states.
@@ -296,6 +301,8 @@ These rows have no section above:
 - **`std/process`'s `spawn` and `env`, and `std/regex`:** 2.5 lists those
   modules as optional, "as the server example demands", and §17 records that
   `spawn` and `env` do not exist.
+  **Amended 2026-12-05 (branch `claude/loving-archimedes-frtf5q-64`, ADR
+  0066):** `std/regex` is built; `spawn` and `env` still do not exist.
 - **The oneshot channel:** 2.3 names it beside `mpsc`, and its row is its
   record.
 - **`import … as`:** ADR 0003 deferred it, with qualified `m::name` paths,
@@ -336,6 +343,8 @@ the list promises no date, no phase and no order.
 - `std/crypto`: AEAD; BLAKE3, with a backing other than `ring`.
 - `std/process`: `spawn`; `env`.
 - `std/regex`.
+  **Amended 2026-12-05 (branch `claude/loving-archimedes-frtf5q-64`, ADR
+  0066):** built in 6.4, so off the backlog.
 - LLVM parity with Cranelift, and a release test that cannot pass without
   running.
 - A benchmark of collection operations.
diff --git a/docs/adr/0063-the-playground.md b/docs/adr/0063-the-playground.md
index 87832a79..977a1534 100644
--- a/docs/adr/0063-the-playground.md
+++ b/docs/adr/0063-the-playground.md
@@ -426,6 +426,16 @@ named `main.nova`, its closing `Error: could not compile due to 1
 previous error` line with it, which the page writes in its own words
 (§7): the tests compare the diagnostics with the file less that line.
 
+**Amended 2026-12-05 (branch `claude/loving-archimedes-frtf5q-64`, ADR
+0066):** the fixed list holds nine. `regex | Regular expressions |
+tests/runtime/regex_tour.nova | tests/runtime/regex_tour.stdout` stands
+after `iterator` and before `counter`: a tour of `std/regex`, a golden
+with a synchronous `main` and WASM's std alone. The list's test is
+`the_fixed_list_holds_nine_examples_each_path_there`, and `build.mjs`
+prints "8 files, 9 examples". In 6.4's prototype the compiler was
+715,930 bytes gzipped, without `wasm-opt`, and compiled hello world the
+first time in 120.3 ms in Chromium.
+
 ### 9. The tests
 
 Each was seen to fail first: the unit tests and five equality tests
diff --git a/docs/adr/0064-the-stability-promise.md b/docs/adr/0064-the-stability-promise.md
index 6566a714..706e3298 100644
--- a/docs/adr/0064-the-stability-promise.md
+++ b/docs/adr/0064-the-stability-promise.md
@@ -178,6 +178,16 @@ call reaches counts as an addition, and the CHANGELOG names it. A new
 std module that programs `import` reserves its name, so it needs an RFC;
 a new keyword comes only with a new edition.
 
+**Amended 2026-12-05 (branch `claude/loving-archimedes-frtf5q-64`, ADR
+0066):** `docs/stability.md`'s paragraphs on additions and imported
+modules changed with `std/regex`, in the words of the 6.4 spec's §3.7.4:
+a new public name in a std module that programs `import` counts as an
+addition the CHANGELOG names, since a module that imports all of it and
+has an item or another import of that name stops building, with E0002,
+while one that imports only the names it uses does not; and `regex`
+joins `dom` and `ui` among the imported modules, its name reserved, the
+spec's §3.1 and ADR 0066 §5 weighing it.
+
 **The exceptions** (`:126-130`): a soundness fix, when Nova accepted a
 program its rules refuse, and a security fix, when keeping the old
 behaviour would leave users exposed, may break a program in a minor or
diff --git a/docs/adr/0066-std-regex.md b/docs/adr/0066-std-regex.md
new file mode 100644
index 00000000..037c850c
--- /dev/null
+++ b/docs/adr/0066-std-regex.md
@@ -0,0 +1,617 @@
+# ADR 0066 — `std/regex`
+
+## Status
+
+Accepted (2026-12-05). Branch `claude/loving-archimedes-frtf5q-64`
+(`docs/superpowers/specs/2026-12-05-phase-6-4-std-regex-design.md`,
+which the user approved on 2026-12-05 as drafted, with its dated
+amendment, and its plan
+`docs/superpowers/plans/2026-12-05-phase-6-4-std-regex.md`), written as 6.4's
+prototype was built, from `main` at `594bed59` (6.3). It carries out
+the plan's 6.4, the std module P9 adds beside the client
+(`docs/phase-6-plan.md:578-596`). There was no draft pull request, by
+the spec's own recommendation; the figures here are local (§12), each
+labelled with the part of the prototype that took it, and name no CI
+run of this pull request (§13). It names `main`'s commits only.
+
+The user's decisions of 2026-12-05, after "เริ่ม 6.4 ได้เลย" ("start 6.4"),
+quoted in the spec's §11; each option's name ends "(แนะนำ)",
+"recommended", and the words after it say what was chosen:
+- **R1** "เขียนด้วย Nova (แนะนำ)": the engine is a Pike VM in `std/regex/lib.nova`, on
+  both targets and in the playground, with no runtime function, builtin
+  or crate (§1, §4). **R2** "crate regex เป็น dev-dependency (แนะนำ)": the `regex` crate 1.13.1 as a
+  dev-dependency of `nova-cli`, one `Cargo.toml` edit and one
+  `Cargo.lock` line, an oracle on a seeded corpus run natively and under
+  Node (§7). **R3** "import regex + โน้ตใน stability (แนะนำ)": `import regex`, reserving the name, and
+  `docs/stability.md` saying that a name added to an imported std module
+  is an addition the CHANGELOG names (§1, §5, §6). **R4**
+  "ยอมรับและวัดใน prototype (แนะนำ)": no compiler change; the check cost every program pays,
+  measured (§12).
+- **R5** "ASCII ทั้ง class และ (?i) (แนะนำ)": `\d \w \s \b` ASCII, `(?i)` folding `A-Z` and `a-z`
+  alone, `\p{...}` a reserved error (§2, §3). **R6** "นับเป็นตัวอักษร (แนะนำ)": offsets
+  are character indices, as std's string API gives them, and a `Match`
+  holds its text (§3). **R7** "ชุดกะทัดรัด (แนะนำ)": `Regex::new` returning
+  `Result<Regex, RegexError>` and ten methods, arrays, `Match` and
+  `Captures` with private fields, `RegexError { message, at }` (§3).
+  **R8** "doc example + golden + playground (แนะนำ)": the module's example a doc test, the goldens, and the
+  playground's ninth example (§8).
+- **R9** "subset แบบที่แนะนำ (แนะนำ)": a documented subset of Perl's syntax as Rust's crate
+  reads it, each left-out form a reserved error, in place of
+  "PCRE-compatible" (§2, §10). **R10** "แบบ Rust + เตือนใน docs (แนะนำ)": `$1 $name ${1}
+  ${name} $$`, the docs steering a braced form to a raw string (§3).
+  **R11** "128 / 1,000 / ~10,000 ประกาศใน docs (แนะนำ)": nesting 128, counts 1,000 and a program-size cap
+  near 10,000, fixed at 10,000, all documented (§4). **R12** "บอกเป็นพฤติกรรมของ engine (แนะนำ)":
+  the docs state that matching time is linear in the text times the
+  pattern's size, with no speed promised; a test shows hostile patterns
+  finishing (§4).
+- **The spec,** "อนุมัติตามร่าง (แนะนำ)", approved as drafted with its 14
+  recommendations and the words of `docs/stability.md`'s amendment.
+
+The user's rulings of 2026-12-05 on the prototype's second part:
+- **P1,** "ตามลำดับ Perl/PCRE (แนะนำ)" ("in Perl's and PCRE's order", recommended):
+  leftmost-first is the order an engine that backtracks tries the paths,
+  as the spec's §3.3 says, where the `regex` crate departs from it; the
+  oracle's generator never writes the class where they differ, and a
+  golden states Nova's results there (§3, §7).
+- **P2,** "เดินทีละ byte (แนะนำ)" ("walk byte by byte", recommended): the text is walked
+  by its UTF-8 bytes, allocating nothing that grows with it, though it
+  is about a fifth slower natively on multibyte text (§4).
+
+The prototype was built in four parts on one Linux machine: part 1 the
+base's figures, the module's registration and the parser with every
+error; part 2 the compiler, the Pike VM, `is_match`, `find`, `captures`,
+`find_all`, `captures_all`, `split`, the oracle and the measurements of
+the text walk and the cap; part 3 the replacements, P1 and P2, the
+limits and linear time, the playground's example and the docs; part 4
+these records, the final figures, the bootstrap and the mutants.
+
+## Context
+
+The plan's P9 puts `std/regex` before the freeze, beside the HTTP
+client (`docs/phase-6-plan.md:115-119`); its 6.4 entry asks for a
+module written in Nova, so it runs on both targets and in the
+playground, a linear-time engine, a documented syntax recorded as a
+departure from "PCRE-compatible", and an import, "so a program that
+does not use it pays nothing" (`:578-596`). At `594bed59` nothing regex
+existed: one index line of `nova-spec/20-STDLIB.md`, "`std/regex`
+PCRE-compatible", which no section defined, and four dated notes saying
+it was not built. The research of 2026-12-05 found that every program
+parses and type-checks every std module of its target, imported or
+not, and that only code generation skips an unused one, so the plan's
+premise held for binaries alone (§10).
+
+## Decision
+
+### 1. The module and its tables (R1, R3)
+
+`std/regex/lib.nova`, 2,232 lines, 1,572 of code (the count of lines
+neither blank nor `//`), is std's 22nd documented module and its 26th
+file. `import regex` brings `Regex`, `Match`, `Captures` and
+`RegexError`; `import regex::{Regex}` brings those it lists; it is
+glob-imported into no module. Every list the spec's §3.1 names changed,
+S0's and N's in one commit: `std/lib.rs`'s `REGEX` and `ALL`; S0's
+`STD_MODULES` (22, the entry last, so every index stays),
+`WASM_STD_MODULES` (17, before `$std.rt`), `IMPORTED_STD` (6) and
+`RESERVED_MODULE_NAMES` (`["dom", "ui", "regex"]`), and N's same four in
+`selfhost/src/builtins.nova` (its `STD_INTERNAL` does not change);
+`nova-pm`'s `STD_MODULE_NAMES`; the doc-test list; `nova-doc`'s unit
+test; the differential's apart list; the stability snapshot
+`stability__std_regex.snap`, 33 lines. The suite
+found four more counts the spec's list misses, each a std part's head
+or a corpus's size: `crates/nova-cli/tests/selfhost.rs:3150-3153` and
+`:3205-3207` (21, 16 and 22 modules to 22, 17 and 23),
+`crates/nova-resolver/src/dump.rs:960`, `:998` and `:1002`, and
+`crates/nova-driver/tests/index_complete.rs:257-261` and `:293-297`
+(188 programs and 222 files to 196 and 231, by each commit's goldens).
+N accepted the module unchanged: it uses only constructs both compilers
+check alike.
+
+### 2. The syntax, its reserved forms and their words (R9)
+
+A pattern is read character by character, each a Unicode scalar value,
+by the grammar of the spec's §3.2: literals and escapes (`\a \f \t \n
+\r \v`, `\xHH`, `\x{...}`, a `\` before ASCII punctuation, a space or
+a control character), `.`, classes with Rust's rules for `-`, `]` and
+`^`, the Perl classes, the anchors `^ $ \A \z \b \B`, the quantifiers
+greedy and lazy, groups by number and by name, and the flags `i`, `m`
+and `s`, which hold to the end of their group across later `|`
+branches. `nova-spec/20-STDLIB.md` §20 gives it as a table.
+
+`Regex::new` stops at the first problem, its failure carried in a field
+with the first one winning, as `std/json`'s parser does, and returns
+`RegexError { message, at }`, `at` in characters. The spec's table has
+43 rows, every one held by the golden `regex_errors`, three of them
+after a non-ASCII prefix: Rust's words for the mistakes the two share,
+Nova's own for the reserved forms (backreferences, look-around, atomic
+groups, possessive quantifiers, a quantifier after a quantifier,
+recursion, conditionals, comments, verbose mode, other flags, Unicode
+classes, special word boundaries, POSIX classes, nested classes, set
+operations and every other escape) and for the three limits. The words
+are outside the promise (`docs/stability.md:60-64`). Its stdout was
+written by hand from the table before the module, and matched at the
+first run: part 1's 42 rows at part 1's, and the 43rd, the program
+size, which came with the compiler, at part 2's.
+
+### 3. The semantics, the API and replacements (R5, R6, R7, R10, P1)
+
+**Leftmost-first in Perl's order (P1):** of the matches that start
+leftmost, the one the pattern prefers, an alternation's first branch
+that matches, a greedy quantifier's longest and a lazy one's shortest,
+in the order an engine that backtracks tries them. The `regex` crate
+departs from that order in one class: its `Hir::alternation` factors a
+prefix common to every branch out of the alternation
+(`lift_common_prefix`, crate `regex-syntax/src/hir/mod.rs:3027`), so
+when that prefix can match in more than one way it tries the prefix's
+ways with every branch before the next way: `a?ab|a?bc` on `abc` gives
+`0..3` in the crate and `0..2` here; `a?(a)b|a?(b)` on `ab` gives the
+crate group 1 unset and group 2 at `1..2`, and Nova group 1 at `0..1`;
+`a?\A|a?.+` on `a1a` gives `0..3` there and `0..0` here.
+`regex_semantics` states the three, with a comment saying why the crate
+differs. The prototype's part 2 found 14 such cases with a targeted
+generator and none in the plain grammar.
+
+**ASCII (R5):** `\d` is `[0-9]`, `\w` `[0-9A-Za-z_]`, `\s` `[\t\n\v\f\r
+]`, each complement over every character; `\b` asks about ASCII word
+characters; `(?i)` folds the ASCII letters, a class folded before it is
+negated, so `(?i)[^a]` matches neither `a` nor `A`; `(?i)é` does not
+match `É`. **Without `m`, `$` matches only at the text's end,** not
+before a final `\n`. Successive matches follow the crate's rule: each
+search starts where the last match ended, and an empty match where the
+last one ended is dropped, the search going on one character later.
+`split` keeps every piece, empty ones too, as the crate's does, unlike
+`String::split` on an empty separator.
+
+**The API (R6, R7):** `Regex::new`, `Regex::escape`, `as_str`,
+`is_match`, `find`, `find_all`, `captures`, `captures_all`, `replace`,
+`replace_all` and `split`; `Match` with `start`, `end` and `text`;
+`Captures` with `get`, `name` and `len`, which counts every group, one
+under `{0}` too, where the crate can count fewer; `RegexError` with its
+two public fields. Offsets count characters, and a `Match` holds its
+text, so a caller needs no `String::slice`. No `Display`, `Debug`, `Eq`
+or `Clone`, no public sum, free function or constant. The parameter is
+`replacement`, `with` being a keyword.
+
+**Replacements (R10):** the crate's rules
+(`regex-automata/src/util/interpolate.rs`): `$$`; `$name`, the longest
+run of ASCII letters, digits and `_`, so `$1a` names a group `1a`;
+`${name}` up to the next `}`; a number with one `+` before it read as a
+number, so `${+1}` is group 1; an unknown group, one that took no part
+and a name no group has give the empty text; an unclosed `${`, and a
+`$` before any other character or at the end, stand for themselves. No
+replacement is an error. The docs warn that `"${1}"` in a normal string
+is an interpolation, with a raw-string example that runs.
+
+### 4. The engine, its shapes and limits (R1, R11, R12, P2)
+
+The parse is lowered to a private `RxIr`, normalised as the crate's HIR
+is (an operand that can match only the empty text has its counts cut to
+at most 1, `x{0}` compiles to nothing, its groups keeping their
+numbers, `x{1}` is `x`), each node sized bottom up, saturating just
+past the cap; a pattern past the cap is refused before anything is
+emitted. The program is three `[Int]` arrays, the classes' ranges a
+fourth, with nine instructions; repetitions take the crate's Thompson
+shapes, `x*` as `(x+)?` when `x` can match the empty text (Rust's issue
+779) and `x{n,m}` with its optional copies nested. The Pike VM keeps two
+sparse sets with a row of slots per program counter, follows `JMP`,
+`SPLIT`, `SAVE` and `ASSERT` with an explicit stack, cuts every
+lower-priority thread at a `MATCH`, and allocates nothing in its step
+loop. `captures` keeps at most 64 slots a run, group 0 and 31 more;
+each further 32 groups take one more run anchored at the match's start.
+
+**The text's walk (P2):** by the text's UTF-8 bytes, one character
+decoded at each step, byte offsets turned into characters only for a
+`Match`. In the prototype's part 2, on a search of 1 MB, it was 9% and
+8% slower than `chars()` on ASCII text natively (debug and release
+runtime) and 5% faster on WASM, 20% and 24% slower on multibyte text
+natively and equal on WASM, 7% slower summed over the six; `chars()`
+costs 8 bytes a character on each call, which WASM's synchronous `main`
+never collects.
+
+**The limits (R11):** groups nest at most 128 deep (the 129th open `(`
+refused at its index), a count is at most 1,000 (refused at its first
+digit, however many digits follow, no `Int` overflowing), and a pattern
+compiles to at most 10,000 instructions, past it refused at the start
+of the smallest part past the cap. In the prototype's part 2 realistic
+patterns compiled to 8 to 167 instructions and only counted forms
+reached thousands (`.{0,1000}x.{0,1000}` 4,001, `(?:\d{1,3}\.){1,1000}`
+6,999); `Regex::new` at the cap took 0 ms natively and 1 ms on WASM;
+one `find` with every state alive at the cap, on 10,000 characters,
+2.1 s debug, 1.4 s release and 2.6 s on WASM; `captures` with 32 groups
+at 9,664 instructions 25.5 s, 13.8 s and 27.5 s, so up to about 12
+times a `find`, as the docs say; the slot tables 10.2 MB at the cap.
+`regex_limits` holds each limit met and passed by one, and
+`(?:(?:(?:a{1000}){1000}){1000})` refused at once.
+
+**Linear time (R12):** the docs say that one search takes time
+proportional to the pattern's compiled size times the text's length,
+whatever the pattern, since no path is tried twice; that `find_all`,
+`captures_all`, `split` and `replace_all` run one search per match and
+so can take time proportional to the matches times the text (the
+crate's own caveat); and that no speed is promised. `regex_linear` runs
+`(a+)+$`, `(a|a)*b`, `(a|aa)*b`, `(a*)*b`, `(?:a?){30}a{30}`,
+`^(\w+\s?)*$` and `(x+x+)+y` on texts of 100,000 characters under a
+60 s bound (`REGEX_LINEAR_BOUND`), each with its answer: 0.85 s under
+`nova run`, 0.4 s built and 0.5 s under Node in the prototype's part 3.
+`regex_searches_a_long_text_in_a_synchronous_main_within_memory` runs a
+synchronous `main` on WASM, one search of 2,000,000 characters with 61
+threads alive at each step and 200 searches after it: 67 MB at its peak
+and about 9 s in the prototype's part 4.
+
+### 5. The reserved name, weighed (R3)
+
+`docs/stability.md:126-129` asks that a new std module programs import,
+which reserves its name, have an RFC that weighs it. Before `1.0.0` an
+approved design spec and its ADR stand in for an RFC
+(`docs/stability.md:199-202`; `docs/rfcs/README.md:28-30`; ADR 0062
+decision 5, `docs/adr/0062-phase-6-scope.md:146-156`), so the spec's
+§3.1 and this section are that weighing.
+- **What it costs:** a project module named `regex` that an `import`
+  reaches is E0093, "`regex` is the name of a std module, so no module
+  may take it"; `nova new regex` and a manifest named `regex` are
+  refused, as `ui`'s are; a dependency named `regex` is refused by the
+  package manager, M0003 on the manifest, as it is for `ui` (the spec
+  said E0093, which is the module's error alone). A library wrapping
+  another engine takes another name. Nothing in the repository is named
+  `regex`; the package index was not checked, there being no network.
+- **What it buys:** `Regex`, `Match`, `Captures` and `RegexError` stay
+  out of every other module's scope, where the prelude would put them,
+  and `Match` is a name programs use. The compile cost is the same
+  either way (§10).
+- **The glob import's exposure:** a module that writes `import regex`
+  and has its own `Match` gets E0002, held by the differential's case
+  `a_glob_import_of_regex_beside_a_programs_match_is_e0002`; the docs
+  show `import regex::{Regex}` first, and §6's amendment makes a later
+  name added to the module an addition the CHANGELOG names.
+
+### 6. The stability page's edit (R3)
+
+`docs/stability.md`'s "Semantic versioning" gains, after "counts as an
+addition, and the CHANGELOG names it.", the sentence on a new public
+name in a std module that programs `import`, which breaks a module that
+imports all of it and has an item of that name, with E0002, and not one
+that imports only the names it uses; and its next paragraph names
+`regex` beside `dom` and `ui` among the modules that reserve their
+names. Both passages are the spec's §3.7.4, copied by script from the
+spec's file and checked byte for byte; the rest of the page is
+unchanged. A promise text approved in 6.2, edited by the user's word,
+as ADR 0065 §5 recorded 6.3's; ADR 0064, which wrote the page, carries
+a dated note saying so.
+
+### 7. The oracle (R2, P1)
+
+`crates/nova-cli/tests/regex_oracle.rs` compares every operation with
+the `regex` crate 1.13.1 (`regex-syntax` 0.8.11, `regex-automata`
+0.4.18), a dev-dependency of `nova-cli` pinned `=1.13.1` with default
+features: `Cargo.lock` gains one line, `"regex",` in `nova-cli`'s list,
+no package. On seeds `0x0006_0004_5EED_0001` and `0x0006_0004_5EED_0002`,
+splitmix64 draws per seed 1,000 patterns from the spec's §3.2 (depth at
+most 4, counts at most 3) and four ASCII texts of 0 to 12 characters
+each; 16 non-ASCII patterns on four non-ASCII texts, without `(?i)`,
+Perl classes or `\b`, where the crate's byte offsets become characters;
+invalid patterns, which both must refuse, never compared by message;
+and 500 soup patterns of random ASCII on two texts, where Nova must not
+panic and, where it accepts, the crate must too, with the same answers.
+Per text: `is_match`, `find`, every group of `captures` to Nova's
+`len()`, every `find_all` span, `captures_all`'s groups, `split`'s
+pieces, `Regex::escape` of the text, and `replace` and `replace_all`
+with two replacements in Rust's syntax, one of a fixed list of twenty
+and one drawn from `$`, `{`, `}`, digits, letters, `+` and `é`. One Nova
+program holds the cases, `async fn main` yielding after each hundred,
+since a synchronous one ran WASM out of memory at 20,000 patterns; it
+runs under `nova run` and, built for WASM, under Node, each output equal
+to the crate's.
+
+**The generator's rule (P1):** an alternation of two or more branches
+has at least one plain branch, empty or made of pieces that each match
+in one way (a literal, an escape, `.`, a class, a Perl class, an anchor,
+a capturing group or a flag group, none with a quantifier), its last
+branch drawn again until one is; a prefix the crate lifts is common to
+that branch, so each of its items matches in one way, or the branch is
+empty or one item and nothing is lifted. A soup pattern holding `|` and
+any of `*`, `+`, `?` and `{` is drawn again. In the prototype's part 3
+a targeted run, half of the alternations given a shared prefix that
+matches in more than one way, found 33 disagreements without the rule,
+all of that class, and none with it.
+
+**Agreement:** none at the fixed seeds, natively and under Node; 9.81 s
+in the suite (the prototype's part 4). Beyond them, not committed:
+3 seeds of 20,000 patterns and 18,000 soup patterns in part 2, and 4
+seeds of 5,000 and 2,000 soup patterns with the replacements in part 3,
+none, WASM's output equal to the native one.
+
+**The dependency's features:** `nova` links `regex-automata` through
+`tracing-subscriber`; with the dev-dependency's default features a
+`cargo test` build unifies eighteen more of its features into it, so
+the test build's `nova` grew by 4.3 MB (198,514,176 to 202,800,712
+bytes), while the shipped binary did not change by it (§12). The MSRV
+job compiles no dev-dependency; the crate's floor is 1.65.
+
+### 8. The playground (R8)
+
+The ninth example, after `iterator` and before `counter`: `regex |
+Regular expressions | tests/runtime/regex_tour.nova |
+tests/runtime/regex_tour.stdout`, a golden with a synchronous `main`
+and WASM's std alone: a log's lines matched by one pattern with named
+groups, each date with its offsets, the dates rewritten with `${d}/${m}`
+in a raw string, a list split on `\s*,\s*`, and a refused pattern's
+`at` and `message`. The list's test is
+`the_fixed_list_holds_nine_examples_each_path_there`; `build.mjs`
+prints "8 files, 9 examples"; the Node and Chromium tests take it
+unedited. 6.1's CHANGELOG line, "eight examples", stays as history.
+
+### 9. N and the differential
+
+N checks std with every program, so it checks the module: std's three
+HIR parts, check, WASM and test, dump every std body on both sides,
+equal byte for byte; P4's `n_checks_stds_bodies_beside_a_programs_impls_as_s0_does`
+runs N's full `check` with the larger std; `s1_builds_the_golden_suite`
+builds each regex golden with N, equal to S0's `--release` byte for
+byte. The differential's cases: `cases/resolve/`
+`regex_is_seen_only_through_an_import.nova`, `a_list_import_of_regex.nova`,
+`a_glob_import_of_regex_beside_a_programs_match_is_e0002.nova` and
+`a_sibling_named_regex_is_e0093/`; `cases/resolve-wasm/regex_is_imported_on_wasm.nova`;
+`cases/check/` and `cases/check-wasm/` `regex_api.nova`, calling every
+public item; `cases/mir/regex_find.nova`. **The bootstrap** holds, S1 ==
+S2 == S3. **N's `.ll`** is not `594bed59`'s, where the spec said it would
+be: N's own tables in `selfhost/src/builtins.nova` gained the module's
+entries, so N's `.ll` grew by 2,946 bytes, the same 2,107 functions,
+`STD_MODULES`'s body and the string constants' numbering after it. The
+module itself adds nothing to it: the base's S0 and the tip's give the
+same `.ll` for each of the two N sources, byte for byte (§12).
+
+### 10. Departures
+
+From the spec's §3.10, each as the spec records it:
+1. **From "PCRE-compatible" (R9)** (`nova-spec/20-STDLIB.md:25`;
+   `docs/phase-6-plan.md:256`): a documented subset of Perl's syntax as
+   Rust's crate reads it, without backreferences, look-around, atomic
+   groups, possessive quantifiers, recursion, conditionals, `\K \G \Z
+   \R \X`, Unicode classes, verbose mode, POSIX classes or set
+   operations, each a reserved error; `$` without `m` only at the end;
+   a malformed `{` an error, where PCRE reads a literal; `\0` a
+   backreference's error, not NUL. The plan foresaw "a subset recorded
+   as a departure" (`:582-584`). `20-STDLIB.md`'s dated note under its
+   index says so, the index line left as history.
+2. **From the plan's "a program that does not use it pays nothing"
+   (R4):** true of binaries alone. Every program, the playground and
+   N's differential check the module, imported or not, since the
+   resolver merges every std module of the target and the checker
+   checks every std body; only code generation skips an unused module.
+   The cost, measured in the prototype's part 4: S0's check of hello
+   world 0.080 s to 0.105 s (+31%) as a debug build and 0.034 s to
+   0.044 s as a release build, N's 0.436 s to 0.565 s (+30%), the
+   playground's compile of it 37.8 ms to 47.5 ms (median of five), in
+   step with std's code, which grew 32% (4,920 to 6,492 lines). No
+   compiler change (R4); compiling an imported module only when
+   imported goes to the backlog.
+3. **`docs/stability.md`'s amendment (R3):** §6.
+4. **A dev-dependency under plan decision 12 (R2):** the table's
+   "test-only oracle" (`docs/phase-6-plan.md:371`; ADR 0062 decision
+   12), one `Cargo.toml` edit and one `Cargo.lock` line, which the
+   plan's §5 allows only on the user's word (`:796-799`).
+5. **From Rust's crate, the oracle:** ASCII classes and folding (R5);
+   offsets in characters (R6); a quantifier after a quantifier and
+   spaces in a count, which the crate accepts, errors (R9); ASCII
+   names; nesting to 128, not 250; and leftmost-first in Perl's order
+   where the crate lifts a common prefix (P1, §3). The oracle compares
+   only where the two agree.
+6. **The playground's fixed list (R8):** 6.1's B8 chose a small set; it
+   grows from eight to nine.
+
+**From the prototype,** each in the spec's dated amendment:
+- **The size:** the module 2,232 lines, 1,572 of code, against the
+  spec's 1,400 to 2,200 and 900 to 1,400; the goldens 870 lines of Nova
+  and 440 of expected output, against 300 to 600; the Rust tests about
+  1,070 lines, the oracle 858 of them, against 300 to 600; 3,102 lines
+  of Nova with the goldens, against the plan's 1,500 to 3,000.
+- **P1 and P2,** the user's rulings (§3, §4, §7).
+- **Facts the spec had wrong:** a dependency named `regex` is M0003,
+  not E0093 (§5); four counts beyond the spec's §3.1 (§1); N's `.ll` changes
+  by N's tables (§9); the WASM memory test, at its first size, 31
+  threads, did not catch one 16-byte allocation per thread per step,
+  which took 0.96 GB and fitted in WASM's 1 GB: it holds 61 (§12, the
+  mutants); no test escaped a `#`, so `escape` without it passed every
+  test until `regex_api`'s line escaped `#`, `&`, `-` and `~` (§12);
+  the spec's §5 mutant "the second capture run not anchored" is
+  equivalent as written (§12); the other text walk is caught by the WASM memory test,
+  not "must pass" (§12); `cargo metadata --offline` wants every
+  platform's packages, so the lock was updated by one offline
+  `cargo build`; the spec's §5 counts 22 other std snapshots, which
+  are 21 (§12); and its mutants hold none of N's `IMPORTED_STD` and
+  `STD_MODULES` entries, so nothing showed the differential's native new
+  cases failing, the E0093 one aside, until the plan added two (§12).
+
+### 11. Decisions the spec does not settle
+
+Each cheap to change: an `RxChar`'s flag says its other case matches
+too, resolved at parse; the parser's state holds the flags in force and
+a group restores its own at its `)`; the size error's `at` is the start
+of the first part past the cap none of whose own parts is; `find_all`
+carries a byte offset and its character index from match to match;
+`replace` reads its replacement once into pieces and keeps only the
+slots they name; the cap is exactly 10,000 instructions, the program's
+`SAVE 0`, `SAVE 1` and `MATCH` aside; `regex_linear` uses 100,000
+characters and a 60 s bound, about 70 times what it takes here, where
+the spec's §5 named 20,000; the WASM memory test uses `a{0,60}!`, 61
+threads, about 9 s under Node; the golden `regex_api`, which the spec's §5 lists
+and its §7 gives no commit, is the replacements' commit's; each dated note,
+and this record's Status, takes the day of the commit that writes it;
+the generator's P1 rule and the soup's.
+
+### 12. The figures
+
+Locally, on one Linux machine (glibc 2.39, `clang-18` 18.1.3, Node
+v22.23.4, no `wasm-opt`), at `594bed59` and at the tip; each figure's
+source, a part of the prototype or the plan's replay, is named:
+
+| Measure | Figure |
+|---|---|
+| The suite, `cargo test --workspace` | 2,903 passed, 1 failed, 9 ignored at `594bed59`, 116 result lines, 316.91 s (part 1); 2,922, 1, 9 at the tip, 117 lines, 354.44 s (part 4); the failure the IPv6 test, no IPv6 on this machine |
+| `selfhost.rs` | 73 passed, 3 ignored, at both: 154.97 s at `594bed59`, its one run (part 1); 165.67 s and 183.62 s at the tip, its measurement and its final verification (part 4); on one day, 198.91 s at `594bed59`'s code and 204.18 s at the tip's (+2.65%), the like-for-like pair (the plan's replay); 139.63 s, 152.82 s and 179.5 s in the final verifications of parts 1, 2 and 3, and 146.68 s at part 1's parser commit |
+| S0's check of hello world, median of five | debug 0.080 s to 0.105 s (+31%), release 0.034 s to 0.044 s, the base's binaries re-run beside the tip's (part 4); +11% after the parser, part 1, and +29% after the VM, part 2 |
+| N's check of hello world, median of five | 0.436 s to 0.565 s (+30%) (part 4) |
+| The playground's compile of hello world | first 76.8 ms to 90.1 ms, median of five 37.8 ms to 47.5 ms (part 4), against its 2 s line |
+| `nova_playground.wasm` | 2,136,874 to 2,303,530 bytes raw, 673,710 to 715,930 gzipped (+6.3%), no `wasm-opt` here (part 4), against 5,000,000 |
+| `nova` | `cargo build`'s 197,017,568 to 197,354,976 bytes; release 27,803,648 to 28,137,296; the test build's 198,514,176 to 202,800,712, by the dev-dependency's features (§7) (part 4) |
+| std's code | 4,920 to 6,492 lines natively (+32%), WASM's 4,984 to 6,556 |
+| The oracle | 2 seeds, every operation, no disagreement, natively and under Node, 9.81 s in the suite (part 4); exploration in parts 2 and 3, none (§7) |
+| The limits | the cap 10,000; realistic patterns 8 to 167 instructions; a `find` at the cap 1.4 to 2.6 s on 10,000 characters, `captures` up to about 12 times that (part 2) |
+| Linear time | `regex_linear`, 100,000 characters: 0.85 s run, 0.4 s built, 0.5 s on WASM, against 60 s (part 3) |
+| The WASM memory test | 67 MB at its peak, about 9 s, 61 threads on 2,000,000 characters (part 4); one `Some` per thread per step runs it out of memory, as does `chars()` on each call (3.2 GB) |
+| The text walk | §4 (part 2) |
+| The playground's tests | Node passes in 4,011.3 ms, `regex` compiling in 54.9 ms; Chromium passes, 102 Runs, hello world's first compile 120.3 ms (part 4) |
+| The bootstrap | S1 == S2 == S3, 14,341,152 bytes each on the debug runtime; N's `.ll` 13,026,170 bytes from S0, S1 and S2, 13,023,224 at `594bed59` (§9) (part 4) |
+| S1's build of the goldens | 158 passed, 9 excluded, 150 at `594bed59`: the eight regex goldens, each S1 binary equal to S0 `--release`'s (part 4) |
+| The release walk | 158 passed, 9 excluded, with `clang-18` (part 4) |
+| The size | §10 |
+
+**The mutants,** the spec's §5 revised by the prototype, 28, each a
+throwaway edit at the tip, `nova` rebuilt after applying it and after
+restoring it, the tree clean after each (part 4); and two more on N's
+tables, `IMPORTED_STD` and `STD_MODULES`, which the plan's fact-check
+added to show the differential's native new cases failing, run the
+same way on the plan's split, whose code is the tip's (the plan's
+replay): 30. Those of std ran the
+regex tests of `run_tests`, `wasm_tests`, `regex_oracle`, `doc_test`
+and `stability` under `CI=1`, `NOVA_REQUIRE_NODE=1` and
+`NOVA_REQUIRE_CLANG=1` with `clang-18`, so the release walk too; N's
+the whole of `selfhost.rs`. A golden named below failed under `nova
+run` and `nova build` (and GC stress where marked) and in the WASM gate,
+and the release walk failed with it. 28 are caught, each by exactly its
+expected tests; one is equivalent; the one that may pass passes:
+
+| Mutant | Caught by | Time |
+|---|---|---|
+| Greedy `SPLIT`s swapped, each quantifier's preference reversed | `regex_syntax`, `regex_semantics`, `regex_api`, `regex_replace`, `regex_linear`, `regex_tour`; the oracle; std's doc tests | 64 s |
+| The `(x+)?` shape dropped for an operand that can match the empty text | `regex_semantics`; the oracle | 71 s |
+| The empty-match rule dropped: an empty match where the last one ended kept, the search moving on (as the spec words it, the search never moves) | `regex_semantics`, `regex_replace`, `regex_linear`; the oracle; the doc tests | 67 s |
+| The lower-priority threads kept after a `MATCH` | `regex_syntax`, `regex_semantics`, `regex_replace`, `regex_linear`; the oracle; the doc tests | 64 s |
+| `$` without `m` matching before a final `\n` | `regex_semantics`; the oracle | 71 s |
+| `(?i)` folding a literal by `to_upper` and `to_lower` | `regex_semantics` (`(?i)é` on `É`) | 78 s |
+| `\w` taking non-ASCII letters | `regex_semantics` (`\w` on `é`) | 78 s |
+| A class folded after it is negated | `regex_syntax`, `regex_semantics`; the oracle | 77 s |
+| The flags reset at each `|` | `regex_semantics`; the oracle | 74 s |
+| `find`'s offsets in bytes | `regex_syntax`, `regex_semantics`; the oracle; the doc tests | 67 s |
+| `RegexError`'s `at` in bytes | `regex_errors`; the doc tests | 78 s |
+| The nesting cap at 129; the count cap at 1,001; the size check removed; one of the parser's `Err`s a panic | `regex_errors`, `regex_limits` | 71, 72, 76 and 81 s |
+| The size computed only after emitting | `regex_limits` | 78 s |
+| A `Some` made in the step loop, one per thread per character | the WASM memory test, after its fix (below) | 81 s, then 83 s |
+| `$1a` read as group 1; an unclosed `${` made a panic | `regex_replace`; the oracle | 76 and 68 s |
+| `escape` without `#` | `regex_api`, after its fix (below) | 78 s, then 76 s |
+| `split` dropping its last piece when empty | `regex_semantics`, `regex_api`; the oracle; the doc tests | 67 s |
+| The further capture runs anchored at the text's start, not the match's (in place of the spec's, below) | `regex_semantics`, `regex_replace`, `regex_limits` | 73 s, then 78 s |
+| The spec's: the further capture runs not anchored at the match's start | none: equivalent (below) | 77 s |
+| P1: the crate's order, an alternation whose branches each start with the same greedy `c?` read as `c?` before the alternation of the rests | `regex_semantics`, its three P1 lines, which then give the crate's answers | 79 s |
+| The other text walk: the text decoded with `chars()` on each call | the WASM memory test | 80 s |
+| `{n,m}`'s optional copies chained flat (may pass) | none: passes (below) | 81 s |
+| N's `WASM_STD_MODULES` without the module | the HIR and resolution differentials over std, their copies with Windows line endings, `both_sides_take_test_in_every_position_alike` | 105 s, then 107 s |
+| N's `RESERVED_MODULE_NAMES` without `regex` | the resolution differential, on `a_sibling_named_regex_is_e0093`, and its copy with Windows line endings | 159 s, then 165 s |
+| N's `IMPORTED_STD` without `regex` (the plan's) | 20 tests of `selfhost.rs`: the resolution, HIR and MIR differentials and their copies with Windows line endings, the four fuzzers and every other test that compares N's dump of a program with S0's, since `regex` is then glob-imported into every program, as std's other modules are; of the new cases, the reports name the check cases `regex_api.nova`, native and WASM (the MIR dumps' comparison names the golden `regex_api.nova` first), and the three no report names differ when run alone (below) | 232 s, then 172 s |
+| N's `STD_MODULES` without the module (the plan's) | 14 tests of `selfhost.rs`: the resolution, HIR and MIR differentials and their copies with Windows line endings, the four fuzzers and four more that compare native dumps, since the native std part then lacks the module; of the new cases, the reports name the check case `regex_api.nova` and `a_glob_import_of_regex_beside_a_programs_match_is_e0002`, and the three no report names differ when run alone (below) | 135 s, then 111 s |
+
+**The two survivors, and their fixes:** the `Some` in the step loop
+passed the WASM memory test at its first size, `a{0,30}!`, whose 30
+threads taking each character asked about 0.96 GB of 16-byte objects,
+under WASM's 1 GB (1,007 MB at its peak under Node); at `a{0,60}!` it
+asks about 1.9 GB and runs out of memory, while the engine keeps to 67
+MB. `escape` without `#` passed every test, no text of the goldens,
+the doc tests or the oracle holding a `#`; `regex_api` now escapes
+`a.b*c (d) #&-~`. Both mutants were run again after the fix, caught.
+**My first expectations missed three tests' reach,** each then read
+and the expectation corrected before a second run: `regex_limits`
+reads group 128 of 128 nested groups, from the further capture runs;
+the CRLF copies of both differentials and
+`both_sides_take_test_in_every_position_alike` dump N's WASM std part
+and run the E0093 case too. **The plan's two** ran first on its split
+with no expected set, which their failing tests then became (232 s and
+135 s), then by the plan's own command on a later commit of the split
+with the same code, each caught by exactly that set (172 s and 111 s). A
+report names only the first file whose dumps differ, so the three new
+cases no report names, `a_list_import_of_regex.nova`,
+`regex_is_seen_only_through_an_import.nova` and `regex_find.nova`, were
+each run alone after the plan's second fact-check, through S0 and
+through N built as `selfhost.rs` builds it from a copy of `selfhost/`
+with each edit, and compared as the resolution and the MIR differentials
+compare them: each differs under both edits, and agrees with N built
+from a copy without them. Every new case is so shown failing: S23's
+reports name the two WASM ones, S24's the E0093 one, S28's and S29's the
+check case, S29's the glob import, and these runs the other three. **The
+equivalent:** the spec's "second capture
+run not anchored at the match's start", as `search(start, false)`: the
+match the first run found starts at `start` and is the leftmost, and
+every thread from a later start has a lower priority than every thread
+from `start`, so the run ends on the same thread, only later; the
+replacement mutant, the run anchored at the text's start, is caught.
+**The text walk:** the other walk, decoding the text with `chars()` on
+each call, is caught by the WASM memory test (16 MB a call, 201 calls),
+not "must pass" as the spec's §5 had it. **The one that may pass,** `{n,m}`'s
+optional copies chained flat, passes: the flat chain's extra paths have
+a lower priority and reach the same program counters, so the matches
+and groups stay. **The size computed after emitting** asks gigabytes
+for `(?:(?:(?:a{1000}){1000}){1000})`: it ran natively under a 4 GiB
+address-space limit, failing at once, and on WASM, out of memory.
+
+**Verification** at the tip (part 4): `cargo fmt`, both of CI's Clippy
+commands on Rust 1.97 and 1.100 and the Playground job's on 1.97,
+`nova fmt --check std examples selfhost`, 1.78's `cargo check --locked
+--workspace` under `-D warnings`, the stability snapshots (22 of std's,
+one new) and std's doc tests clean; no workflow step and no
+`Cargo.toml` but `nova-cli`'s dev-dependency changed.
+
+### 13. What this pull request's CI runs first
+
+No draft pull request ran, so this pull request's own CI is the first
+run of 6.4 on macOS and Windows: the goldens and the WASM gate, the
+oracle natively and under Node, `regex_linear` within its bound, the
+WASM memory test, and the Selfhost job's lines with the larger std,
+which the spec's §4 puts to the user if one is crossed (R4); and the
+first run of the Release workflow's builds on this change, which runs
+on a pull request that changes `crates/nova-cli/Cargo.toml` and
+`Cargo.lock` (`.github/workflows/release.yml:15-26`). Its figures are
+the pull request's, not this record's: they are in its body and its
+checks, and this record keeps §12's local ones.
+
+### 14. The rule
+
+A std module written in Nova changes N's tables alone, in the same
+commit as S0's; N checks it with every program, held by the HIR
+differential over std's three parts and P4's check. An imported std
+module's name is std's from its first release, weighed by an RFC, or
+before `1.0.0` by its spec and ADR. A name added to an imported module
+is an addition the CHANGELOG names. The records name `main`'s commits
+only, by 8 characters, and pull request numbers; no local path, no
+person's name or email, no model identifier.
+
+## Consequences
+
+- **6.6 fuzzes regex through Nova programs** (`docs/phase-6-plan.md:667-670`),
+  the oracle's generator and its P1 rule its starting point.
+- **Compiling an imported std module only when imported,** in both
+  compilers, goes to the backlog: the check cost is every program's
+  until then (§10).
+- **The spec's §10 items are additions:** byte offsets, `replace_with`,
+  `splitn`, `replacen`, a builder with its own limits, `capture_names`,
+  pattern sets, anchored or shortest-match searches, Unicode classes,
+  Unicode `\w` and folding, verbose mode, POSIX classes, set operations
+  and `\u` escapes, each a reserved error now; backreferences,
+  look-around, atomic groups, possessive quantifiers, recursion and
+  conditionals stay reserved errors, outside a linear engine.
+- **Frozen at `1.0.0`:** ASCII classes, character offsets and the
+  syntax; widening `\w` or `(?i)` later breaks, while each reserved form
+  can be added.
+- **The name `regex` is std's,** as `dom` and `ui` are.
+
+## References
+
+- Spec: `docs/superpowers/specs/2026-12-05-phase-6-4-std-regex-design.md`,
+  with its dated amendment, and its plan,
+  `docs/superpowers/plans/2026-12-05-phase-6-4-std-regex.md`
+- `docs/phase-6-plan.md` §1's P9, §3 decisions 5, 11 and 12, §4's 6.4,
+  §5's CI time
+- ADRs 0025 (the backlog), 0039 and 0040 (WASM's stack and collector),
+  0062 (decisions 5 and 12), 0063 (§8, the fixed list), 0064 and 0065
+  (§5, the stability page)
+- `nova-spec/20-STDLIB.md` §20; `docs/stability.md`'s "Semantic
+  versioning"
+- The `regex` crate 1.13.1, `regex-syntax` 0.8.11, `regex-automata`
+  0.4.18
diff --git a/docs/phase-6-plan.md b/docs/phase-6-plan.md
index 96f3ed1e..44b74030 100644
--- a/docs/phase-6-plan.md
+++ b/docs/phase-6-plan.md
@@ -595,6 +595,42 @@ one that must pass and the one that may both pass. This plan's
   crate (native only); the syntax; Unicode classes; the API
   (`Regex::new`, `is_match`, `find`, `captures`, `replace`, `split`).
 
+**Amended 2026-12-05 (6.4, branch `claude/loving-archimedes-frtf5q-64`,
+ADR 0066; spec
+`docs/superpowers/specs/2026-12-05-phase-6-4-std-regex-design.md`):**
+built in Nova, as this entry recommends: `std/regex/lib.nova`, a parser,
+a compiler and a Pike VM, 2,232 lines (1,572 of code), on both targets
+and in the playground, with no runtime function, builtin or crate, and
+imported, `import regex`, the name `regex` std's as `dom` and `ui` are.
+Its syntax is a documented subset of Perl's as Rust's `regex` crate
+reads it, each left-out form an error that names it, the departure from
+"PCRE-compatible" this entry foresaw; `\d`, `\w`, `\s`, `\b` and `(?i)`
+are ASCII, offsets count characters, and matching takes time linear in
+the text, within three declared limits: groups nested 128 deep, counts
+of 1,000, programs of 10,000 instructions. The oracle is the `regex`
+crate 1.13.1, a dev-dependency of `nova-cli` by the user's word (§3
+decision 12), one `Cargo.toml` edit and one `Cargo.lock` line; on a
+fixed-seed corpus every answer agrees with it, natively and under Node.
+Where the crate departs from leftmost-first in Perl's order, lifting a
+prefix common to an alternation's branches, Nova keeps Perl's order, by
+the user's ruling P1, and the oracle never writes that class; the text
+is walked by its bytes (P2). **The premise corrected:** "a program that
+does not use it pays nothing" holds for binaries alone. Every program,
+imported or not, the playground and N's differential among them,
+parses and type-checks every std module of its target, only code
+generation skipping an unused one, so the module costs every check: in
+the prototype, S0's check of hello world went from 0.080 s to 0.105 s
+(+31%), N's from 0.436 s to 0.565 s (+30%), the playground's compile of
+it from 37.8 ms to 47.5 ms, and `selfhost.rs` from 154.97 s (one run) to
+165.67 s and 183.62 s (two); compiling an imported std module only when
+imported goes to the backlog. 3,102 lines of Nova with the goldens,
+against this entry's 1,500 to 3,000. Locally the suite passes 2,922
+tests (2,903 before) and `selfhost.rs` 73, S1 builds the regex goldens
+byte for byte, and the bootstrap holds; of 30 mutants, the prototype's
+28 and the 6.4 plan's two, 28 are caught, two after the tests they found
+short were fixed, one is equivalent, and the one that may pass passes,
+as ADR 0066 records. This plan's `path:line`s stay `4fe11d55`'s.
+
 ### 6.5 — The HTTP client, and handlers that await
 May split into 6.5a (the client over plain HTTP, and the handlers) and
 6.5b (HTTPS), as its spec decides.
@@ -767,6 +803,13 @@ Two pull requests, in order, then the publishes.
   and 110 s (ADR 0061 `:205`); a line crossed is the user's ruling, as
   in Phase 5. The playground's build and tests, the fuzz targets and the
   dependency check add their own time; each spec measures it.
+  **Amended 2026-12-05 (6.4, ADR 0066):** "if regex joins the prelude"
+  is so either way: a std module that programs import is parsed and
+  type-checked with every program, as a prelude module is, only its
+  code generation skipped when it is not used. In 6.4's prototype
+  `std/regex` added 31% to S0's check of hello world and 30% to N's, and
+  in its plan's replay 2.65% to `selfhost.rs`'s time, one run each on
+  one day; the Selfhost job's lines are measured on the pull request.
 - **The release runbook for `1.0.0`:** `docs/releasing.md` as for
   `v0.5.0`, with two steps added, the site's deploy from the tag (a
   [stop]) and the app's `Dockerfile` in the bump; `v0.5.0`'s lessons
diff --git a/nova-spec/00-MASTER-SPEC.md b/nova-spec/00-MASTER-SPEC.md
index 6a8c30ac..f2866d54 100644
--- a/nova-spec/00-MASTER-SPEC.md
+++ b/nova-spec/00-MASTER-SPEC.md
@@ -1004,6 +1004,19 @@ two bugs ADR 0061 kept are fixed in both compilers, std's bodies seeing
 a program's impls and float `%` failing on every backend, and so is
 issue #3: `nova run` finds libm's functions on Linux.
 
+**Amended 2026-12-05 (branch `claude/loving-archimedes-frtf5q-64`, ADR
+0066):** the plan's P9 has `std/regex`
+(`docs/superpowers/specs/2026-12-05-phase-6-4-std-regex-design.md`):
+regular expressions written in Nova, a Pike VM on both targets and in
+the playground, imported with `import regex`. In place of the module
+index's "PCRE-compatible" it reads a documented subset of Perl's syntax,
+as Rust's `regex` crate reads it, without backreferences or look-around,
+each left-out form an error that names it; its classes and `(?i)` are
+ASCII, its offsets count characters, and matching takes time linear in
+the text. Its answers equal the `regex` crate's on a fixed-seed corpus,
+natively and under Node, and the name `regex` is std's, as `dom` and
+`ui` are.
+
 ---
 
 ## 4. Files in This Spec Bundle
````

- [ ] **Step 3: The day** (ruling (b), decision 28). `bash
  "$P/exec64/redate.sh" records "$(date -u +%F)"`. Expected, `DAY` the
  commit's UTC day:

  ```
  redate: ADR 0066's Status (docs/adr/0066-std-regex.md): DAY
  redate: the plan's 6.4 note (docs/phase-6-plan.md): DAY
  redate: the plan's note on §5's CI time (docs/phase-6-plan.md): DAY
  redate: the note in nova-spec/00-MASTER-SPEC.md (nova-spec/00-MASTER-SPEC.md): DAY
  redate: the note in docs/adr/0025-phase-2-boundary.md (docs/adr/0025-phase-2-boundary.md): DAY, DAY, DAY
  redate: the note in docs/adr/0063-the-playground.md (docs/adr/0063-the-playground.md): DAY
  redate: the note in docs/adr/0064-the-stability-promise.md (docs/adr/0064-the-stability-promise.md): DAY
  redate: history in docs/adr/0066-std-regex.md, /approved on (DATE) as drafted/: 2026-12-05
  redate: history in docs/adr/0066-std-regex.md, /The user's decisions of (DATE), after/: 2026-12-05
  redate: history in docs/adr/0066-std-regex.md, /The user's rulings of (DATE) on the prototype's second part/: 2026-12-05
  redate: history in docs/adr/0066-std-regex.md, /The research of (DATE) found/: 2026-12-05
  redate: ok
  ```

  The block carries 2026-12-05 in each place, the placeholder day by
  design (decision 28): the split began on 2026-12-05, and its last
  commit, `38a2ed70`, was made on 2026-12-06 with these dates left as
  they are. The command writes the execution's own day (on 2026-12-05
  it changes nothing), and Step 4's `--check` reads each from its file.
- [ ] **Step 4: The checks.** Run, before the commit, each a command of
  its own (the fourth reads a day from a file and uses it in the same
  line; each tool call is a fresh shell):

  ```sh
  python3 -I "$P/exec64/cites66.py" | tail -n 1
  python3 -I "$P/exec64/recchk66.py" "$P/exec64/msg-64-t8.txt" | tail -n 2
  bash "$P/exec64/redate.sh" --check records 2026-01-01 | tail -n 1; bash "$P/exec64/redate.sh" --check records "$(date -u +%F)" | tail -n 1
  D7=$(sed -n 's/^Now §20 (\([0-9-]*\), ADR 0066)\.$/\1/p' nova-spec/20-STDLIB.md); echo "$D7"; bash "$P/exec64/redate.sh" --check stdlib "$D7" | tail -n 1
  bash .github/scripts/release-notes.sh Unreleased CHANGELOG.md > "$P/exec64/t8-unreleased.txt"; echo "exit $? $(wc -l < "$P/exec64/t8-unreleased.txt") lines"
  git show f649ea52:CHANGELOG.md > "$P/exec64/cl-base.md"
  diff <(bash .github/scripts/release-notes.sh 0.5.0 "$P/exec64/cl-base.md") <(bash .github/scripts/release-notes.sh 0.5.0 CHANGELOG.md) && echo "0.5.0 unchanged $(bash .github/scripts/release-notes.sh 0.5.0 CHANGELOG.md | wc -l) lines"
  python3 -I "$P/exec64/stab64.py"
  ```

  Expected: `cites: ok 23`; `recchk: 727 lines read, 2 hex words, 8
  branch names (the records'), 2 names built, 0 pending; files [...]`, the
  seven records, and `recchk: ok` (with the message, before the commit;
  after it, with `BASE66` Task 7's commit and no message, the same files
  give 723; a record that does not differ, or another file that does,
  fails it); `redate: FAILED` (a wrong day) then `redate: ok`; Task 7's
  day and `redate: ok`; `exit 0 119 lines` (98 before: `### Added`'s
  `std/regex` and `### Changed`'s page); `0.5.0 unchanged 627 lines`;
  `stability: ok ...`. The two hex words are `594bed59` and `4fe11d55`,
  `main`'s commits the records cite. No build or test reads the records
  (decision 31): the suite does not run.
- [ ] **Step 5: Commit.** `git add -A`; `git status --short` lists one `A`
  and six `M`; `git commit -F "$P/exec64/msg-64-t8.txt"`; then `bash
  "$P/exec64/redate.sh" --check records "$(TZ=UTC git log -1
  --date=format-local:%Y-%m-%d --format=%ad)" | tail -n 1` prints
  `redate: ok` (if the day turned before the commit, Step 3 runs again and
  the commit is amended, before Task 9). `git diff --stat 38a2ed70 HEAD
  -- . ':(exclude)docs/superpowers'` prints nothing on 2026-12-05; on
  another day the dated lines alone (the rehearsal, all on 2026-12-06: `7
  files changed, 13 insertions(+), 13 deletions(-)`, Task 7's four and
  this task's nine).

### Task 9: Verification, the mutants, the review, the PR, and the merge

**Files:** none in the repository but the review's fixes (Step 8).
Everything else under `$P/exec64/`.

- [ ] **Step 1: The scripts.** `mutants64.py`, the 30 mutants (decision
  36), `mutrun64.py`, which runs them from the repository's root, and the
  two measuring scripts of Step 4, `med5.py` and `pg-measure.mjs`, the
  prototype's:

```sh
cat > "$P/exec64/mutants64.py" <<'NOVA_64_EOF'
"""mutants64.py: the plan's mutants (decision 36), the 6.4 spec's §5
revised by the prototype's parts 1 to 4, and S28 and S29, which the plan's
fact-check added, one per entry, each a throwaway
edit of the committed tree that mutrun64.py makes, runs and undoes; none
is ever committed. Run from the repository's root as
`python3 -I "$P/exec64/mutants64.py"`, it prints how many there are. An
entry is

    (ID, what, edits, runs, expect)

edits: (path, old, new), `old` occurring exactly once in the file, else
nothing is written and the run stops. runs: (kind, filters), each kind a
command (mutrun64.py): "std", the regex tests of run_tests, wasm_tests,
regex_oracle, doc_test and stability under CI=1, NOVA_REQUIRE_NODE=1 and
NOVA_REQUIRE_CLANG=1 with clang-18 (so release_golden_suite runs); "nul",
the native ones alone under `ulimit -v 4194304` (a program that asks for
gigabytes fails at once rather than swapping the machine); "wasm", the
WASM ones alone, without the limit (V8 reserves more address space than it
uses); "sh", the whole `--test selfhost`. expect: the exact set of failing
tests, or PASS (it must pass), MAY (it may pass, recorded either way) or
EQUIV (equivalent: it passes, the reason in its entry)."""

PASS, MAY, EQUIV = "PASS", "MAY", "EQUIV"
LIB = "std/regex/lib.nova"
N = "selfhost/src/builtins.nova"

RUNNAME = {
    "syntax": "regex_syntax_runs",
    "semantics": "regex_semantics_runs",
    "api": "regex_api_runs",
    "replace": "regex_replace_runs",
    "errors": "regex_errors_runs",
    "limits": "regex_limits_run",
    "linear": "regex_linear_runs_within_its_bound",
    "tour": "regex_tour_runs",
}
ORA = "std_regex_agrees_with_the_regex_crate"
DOC = "doc_std_runs_stds_doc_tests_inside_a_project_or_not"
MEM = "regex_searches_a_long_text_in_a_synchronous_main_within_memory"
REL = "release_golden_suite"
HIR = "the_hir_dumps_agree_on_std_the_corpus_and_the_cases"
RES = "the_resolution_dumps_agree_on_std_the_corpus_and_the_cases"
HIR_CRLF = "the_hir_dumps_agree_on_the_cases_with_windows_line_endings"
RES_CRLF = "the_resolution_dumps_agree_on_the_cases_with_windows_line_endings"
MIR = "the_mir_dumps_agree_on_the_corpus_and_the_cases"
MIR_CRLF = "the_mir_dumps_agree_on_the_cases_with_windows_line_endings"


def golden(*names):
    """A golden's output changed: its run, build (and GC stress) test, its WASM
    gate entry, and the release walk."""
    out = {REL}
    for n in names:
        out |= {RUNNAME[n], f"gate::regex_{n}"}
    return out


F_STD = "regex doc_std_runs std_public_signatures release_golden_suite"
STD = [("std", F_STD)]
SH = [("sh", "")]

LIFT_FN = '''
// (mutant P1) The crate's lift: an alternation whose branches each start
// with the same greedy `c?` is read as `c?` before an alternation of the
// rests.
fn lift_prefix(at: Int, branches: [RxNode]) -> [RxNode] {
    let mut c0 = -1
    let mut first = RxEmpty(at)
    let mut rests = Vec::new()
    for b in branches {
        match b {
            RxCat(_, items) => {
                match items[0] {
                    RxRepeat(_, inner, lo, hi, greedy) => {
                        match inner {
                            RxChar(_, c, _) => {
                                if lo != 0 || hi != 1 || !greedy || (c0 >= 0 && c != c0) { return [] }
                                c0 = c
                                first = items[0]
                                if items.len() == 2 {
                                    rests.push(items[1])
                                } else {
                                    rests.push(RxCat(at, items.slice(1, items.len())))
                                }
                            }
                            _ => return []
                        }
                    }
                    _ => return []
                }
            }
            _ => return []
        }
    }
    [RxCat(at, [first, RxAlt(at, rests.to_array())])]
}
'''

MUTANTS = [
    ("S1", "greedy SPLITs swapped (each quantifier's preference reversed)",
     [(LIB, "        if greedy { self.put(OP_SPLIT, first, second) } else { self.put(OP_SPLIT, second, first) }",
       "        if !greedy { self.put(OP_SPLIT, first, second) } else { self.put(OP_SPLIT, second, first) }")],
     STD, golden("syntax", "semantics", "api", "replace", "linear", "tour") | {ORA, DOC}),
    ("S2", "the (x+)? shape dropped for an operand that can match the empty text (x* always jumps back)",
     [(LIB, "        let simple = self.min > 0\n", "        let simple = true\n")],
     STD, golden("semantics") | {ORA}),
    ("S3", "the empty-match rule dropped: an empty match where the last match ended is kept (the search still moves on)",
     [(LIB, "        self.from = self.found[1]\n        self.last_end = self.found[1]\n        true\n",
       "        if self.found[0] == self.found[1] {\n"
       "            self.from = if self.found[1] < self.n { self.found[1] + self.width_at(self.found[1]) } else { self.n + 1 }\n"
       "        } else {\n            self.from = self.found[1]\n        }\n        self.last_end = -1\n        true\n")],
     STD, golden("semantics", "replace", "linear") | {ORA, DOC}),
    ("S4", "the lower-priority threads kept after a MATCH",
     [(LIB, "                    // Every thread after this one has a lower priority.\n                    i = self.cur_len\n",
       "                    // Every thread after this one has a lower priority.\n                    i = i + 1\n")],
     STD, golden("syntax", "semantics", "replace", "linear") | {ORA, DOC}),
    ("S5", "`$` without m matching before a final \\n, as PCRE's",
     [(LIB, "            return RxAssert(at, ASSERT_TEXT_END)\n        }\n        RxChar(at, char_to_int(c)",
       "            return RxAssert(at, 6)\n        }\n        RxChar(at, char_to_int(c)"),
      (LIB, "        if kind == ASSERT_TEXT_END { return at == self.n }\n",
       "        if kind == ASSERT_TEXT_END { return at == self.n }\n"
       "        if kind == 6 { return at == self.n || (at == self.n - 1 && bytes_at(self.bytes, at) == 10) }\n")],
     STD, golden("semantics") | {ORA}),
    ("S6", "(?i) folding a literal by to_upper and to_lower (Unicode) rather than ASCII",
     [(LIB, "fn is_cased(v: Int) -> Bool { (v >= 65 && v <= 90) || (v >= 97 && v <= 122) }",
       "fn is_cased(v: Int) -> Bool {\n    let s = string_from_chars([char_from_int(v).unwrap()])\n"
       "    s.to_lower() != s || s.to_upper() != s\n}"),
      (LIB, "                let upper = if c >= 97 { c - 32 } else { c }\n                let lo = self.ranges.len()\n"
            "                self.ranges.push(upper)\n                self.ranges.push(upper)\n"
            "                self.ranges.push(upper + 32)\n                self.ranges.push(upper + 32)\n",
       "                let s = string_from_chars([char_from_int(c).unwrap()])\n"
       "                let a = s.to_upper().chars()[0].to_int()\n                let b = s.to_lower().chars()[0].to_int()\n"
       "                let lo = self.ranges.len()\n                self.ranges.push(smaller(a, b))\n"
       "                self.ranges.push(smaller(a, b))\n                self.ranges.push(larger(a, b))\n"
       "                self.ranges.push(larger(a, b))\n")],
     STD, golden("semantics")),
    ("S7", "\\w taking non-ASCII letters (U+00C0 to U+024F but the two signs)",
     [(LIB, "fn word_ranges() -> [Int] { [48, 57, 65, 90, 95, 95, 97, 122] }",
       "fn word_ranges() -> [Int] { [48, 57, 65, 90, 95, 95, 97, 122, 192, 214, 216, 246, 248, 591] }")],
     STD, golden("semantics")),
    ("S8", "a class folded after it is negated",
     [(LIB, "        if self.fold { ranges = fold_ranges(ranges) }\n        if negated { ranges = negate_ranges(ranges) }\n",
       "        if negated { ranges = negate_ranges(ranges) }\n        if self.fold { ranges = fold_ranges(ranges) }\n")],
     STD, golden("syntax", "semantics") | {ORA}),
    ("S9", "flags reset at each | to those the alternation began with",
     [(LIB, "    fn parse_alt(mut self) -> RxNode {\n        let start = self.pos\n",
       "    fn parse_alt(mut self) -> RxNode {\n        let start = self.pos\n        let fold0 = self.fold\n"
       "        let multi0 = self.multi\n        let dotall0 = self.dotall\n"),
      (LIB, "            self.bump()\n            branches.push(self.parse_concat())",
       "            self.bump()\n            self.fold = fold0\n            self.multi = multi0\n"
       "            self.dotall = dotall0\n            branches.push(self.parse_concat())")],
     STD, golden("semantics") | {ORA}),
    ("S10", "find's offsets in bytes",
     [(LIB, "        let start = chars_between(vm.bytes, 0, vm.found[0])\n        Some(\n            Match {\n"
            "                start: start,\n                end: start + chars_between(vm.bytes, vm.found[0], vm.found[1]),",
       "        let start = vm.found[0]\n        Some(\n            Match {\n"
       "                start: start,\n                end: vm.found[1],")],
     STD, golden("syntax", "semantics") | {ORA, DOC}),
    ("S11", "RegexError's at in bytes",
     [(LIB, "        if self.err.is_none() { self.err = Some(RegexError { message: message, at: at }) }",
       "        if self.err.is_none() {\n"
       "            let b = bytes_len(str_as_bytes(string_from_chars(self.cs.slice(0, at))))\n"
       "            self.err = Some(RegexError { message: message, at: b })\n        }")],
     STD, golden("errors") | {DOC}),
    ("S12", "the nesting cap at 129",
     [(LIB, "const DEPTH_LIMIT: Int = 128\n", "const DEPTH_LIMIT: Int = 129\n")],
     STD, golden("errors", "limits")),
    ("S13", "the count cap at 1,001",
     [(LIB, "const COUNT_LIMIT: Int = 1000\n", "const COUNT_LIMIT: Int = 1001\n")],
     STD, golden("errors", "limits")),
    ("S14", "the size check removed",
     [(LIB, "        if ir_size(ir) > PROGRAM_LIMIT {\n            return Err(",
       "        if false && ir_size(ir) > PROGRAM_LIMIT {\n            return Err(")],
     STD, golden("errors", "limits")),
    ("S15", "the size computed only after emitting (sizes exact, the program allocated and emitted first)",
     [(LIB, "fn saturate(n: Int) -> Int { smaller(n, PROGRAM_LIMIT + 1) }", "fn saturate(n: Int) -> Int { n }"),
      (LIB, "        let ir = lower.lower(node)\n"
            "        if ir_size(ir) > PROGRAM_LIMIT {\n            return Err(\n                RegexError {\n"
            "                    message: \"the pattern is too large: it compiles to more than 10,000 instructions\",\n"
            "                    at: too_large_at(ir),\n                },\n            )\n        }\n"
            "        let size = ir_size(ir) + 3\n"
            "        let mut e = RxEmit { op: [0; size], x: [0; size], y: [0; size], pc: 0 }\n"
            "        e.put(OP_SAVE, 0, 0)\n        e.emit(ir)\n        e.put(OP_SAVE, 1, 0)\n        e.put(OP_MATCH, 0, 0)\n",
       "        let ir = lower.lower(node)\n"
       "        let size = ir_size(ir) + 3\n"
       "        let mut e = RxEmit { op: [0; size], x: [0; size], y: [0; size], pc: 0 }\n"
       "        e.put(OP_SAVE, 0, 0)\n        e.emit(ir)\n        e.put(OP_SAVE, 1, 0)\n        e.put(OP_MATCH, 0, 0)\n"
       "        if ir_size(ir) > PROGRAM_LIMIT {\n            return Err(\n                RegexError {\n"
       "                    message: \"the pattern is too large: it compiles to more than 10,000 instructions\",\n"
       "                    at: too_large_at(ir),\n                },\n            )\n        }\n")],
     [("nul", "regex doc_std_runs release_golden_suite"), ("wasm", "regex std_public_signatures")],
     golden("limits")),
    ("S16", "a Some made in the step loop (one per thread per character)",
     [(LIB, "                        self.follow(pc + 1, at + width)\n",
       "                        let held = Some(pc + 1)\n                        match held {\n"
       "                            Some(next) => self.follow(next, at + width)\n                            None => {}\n"
       "                        }\n")],
     STD, {MEM}),
    ("S17", "one Err of the parser turned into a panic (a count past 1,000)",
     [(LIB, "            self.fail(\"repetition count too large: the limit is 1,000\", first)\n            return 0\n",
       "            panic(\"repetition count too large: the limit is 1,000 at ${first}\")\n            return 0\n")],
     STD, golden("errors", "limits")),
    ("S18", "$1a read as group 1, then a",
     [(LIB, "                while to < n && (is_ascii_alnum(cs[to]) || cs[to] == '_') { to = to + 1 }",
       "                while to < n && (is_ascii_alnum(cs[to]) || cs[to] == '_') && !(is_digit(cs[from]) && !is_digit(cs[to])) { to = to + 1 }")],
     STD, golden("replace") | {ORA}),
    ("S19", "an unclosed ${ made an error (a panic: replace has no error to return)",
     [(LIB, "            if (braced && to >= n) || (!braced && to == from) {\n                lit.push('$')",
       "            if braced && to >= n { panic(\"an unclosed brace in a replacement\") }\n"
       "            if (braced && to >= n) || (!braced && to == from) {\n                lit.push('$')")],
     STD, golden("replace") | {ORA}),
    ("S20", "escape without #",
     [(LIB, "        || c == '#'\n", "")],
     STD, golden("api")),
    ("S21", "split dropping its last piece when empty",
     [(LIB, "        out.push(text.byte_slice(last, vm.n))\n", "        if last < vm.n { out.push(text.byte_slice(last, vm.n)) }\n")],
     STD, golden("semantics", "api") | {ORA, DOC}),
    ("S22", "the further capture runs not anchored at the match's start (§5's form; equivalent: the match found "
            "first starts there, and every thread from a later start has a lower priority, so the run ends on "
            "the same thread)",
     [(LIB, "            self.search(start, true)\n", "            self.search(start, false)\n")],
     STD, EQUIV),
    ("S22b", "the further capture runs anchored at the text's start, not the match's (the replacement for S22; "
             "expectation revised after the first run: regex_limits' 128 nested groups read group 128, which the "
             "further runs give)",
     [(LIB, "            self.search(start, true)\n", "            self.search(0, true)\n")],
     STD, golden("semantics", "replace", "limits")),
    ("S23", "N's WASM_STD_MODULES without the module (expectation revised after the first run: the CRLF "
            "copies of both differentials, and the --test test's WASM std part, dump it too)",
     [(N, "    (\"$std.ui.router\", \"ui/router/lib.nova\"),\n    (\"$std.regex\", \"regex/lib.nova\"),\n    (\"$std.rt\", \"rt/lib.nova\"),",
       "    (\"$std.ui.router\", \"ui/router/lib.nova\"),\n    (\"$std.rt\", \"rt/lib.nova\"),")],
     SH, {HIR, RES, HIR_CRLF, RES_CRLF, "both_sides_take_test_in_every_position_alike"}),
    ("S24", "N's RESERVED_MODULE_NAMES without regex (expectation revised after the first run: the "
            "resolution differential's CRLF copy runs the E0093 case too)",
     [(N, "pub const RESERVED_MODULE_NAMES: [String] = [\"dom\", \"ui\", \"regex\"]",
       "pub const RESERVED_MODULE_NAMES: [String] = [\"dom\", \"ui\"]")],
     SH, {RES, RES_CRLF}),
    ("S25", "P1: the crate's order, an alternation whose branches each start with the same greedy c? read as "
            "c? before the alternation of the rests (lift_common_prefix's effect on the goldens' class)",
     [(LIB, "            RxAlt(at, branches) => {\n                let mut out = Vec::new()\n                let mut min = 1\n",
       "            RxAlt(at, branches) => {\n                let lifted = lift_prefix(at, branches)\n"
       "                if lifted.len() == 1 { return self.lower(lifted[0]) }\n"
       "                let mut out = Vec::new()\n                let mut min = 1\n"),
      (LIB, "fn larger(a: Int, b: Int) -> Int { if a > b { a } else { b } }\n",
       "fn larger(a: Int, b: Int) -> Int { if a > b { a } else { b } }\n" + LIFT_FN)],
     STD, golden("semantics")),
    ("S26", "the text decoded with chars() on each call, as the other walk of §3.6 does (same outputs; part 3's "
            "decision 1: caught by the WASM memory test)",
     [(LIB, "    bytes: Bytes,\n    n: Int,\n", "    bytes: Bytes,\n    chars: [Char],\n    n: Int,\n"),
      (LIB, "            bytes: bytes,\n            n: bytes_len(bytes),\n",
       "            bytes: bytes,\n            chars: text.chars(),\n            n: bytes_len(bytes),\n")],
     STD, {MEM}),
    ("S27", "{n,m}'s optional copies chained flat, each skip to the next copy, not nested (may pass)",
     [(LIB, "                self.split(at + 1, end, greedy)\n", "                self.split(at + 1, at + 1 + s, greedy)\n")],
     STD, MAY),
    ("S28", "N's IMPORTED_STD without regex (added by the plan's fact-check, for the red of the differential's "
            "new cases: regex is then glob-imported into every program, as std's other modules are, so N's dumps "
            "of every program differ, and every test that compares them fails)",
     [(N, "    (\"ui::ssr\", \"$std.ui.ssr\"),\n    (\"regex\", \"$std.regex\"),\n]",
       "    (\"ui::ssr\", \"$std.ui.ssr\"),\n]")],
     SH, {RES, HIR, MIR, RES_CRLF, HIR_CRLF, MIR_CRLF, "both_sides_take_test_in_every_position_alike",
          "a_directory_spelled_two_ways_is_one_package_under_an_absolute_root",
          "a_package_is_found_by_its_manifests_path_on_both_sides", "a_root_spelled_any_way_names_its_siblings_alike",
          "a_root_whose_name_needs_escapes_is_printed_alike", "a_root_with_no_directory_part_or_in_a_package_loads_alike",
          "a_trait_a_shared_std_module_exports_keeps_its_id_in_each_program",
          "every_form_the_emitter_handles_occurs_in_the_compared_ll",
          "n_resolves_std_for_each_program_when_std_gives_a_diagnostic_or_a_test",
          "the_body_fuzzers_inputs_agree_and_hold_each_aimed_code", "the_mir_fuzzers_inputs_agree_and_hold_each_kind",
          "the_name_fuzzer_agrees_and_gives_every_resolver_code",
          "the_resolution_dump_has_a_header_per_root_and_std_its_own_part",
          "the_type_fuzzers_item_inputs_agree_and_hold_each_aimed_code"}),
    ("S29", "N's STD_MODULES without the module (added by the plan's fact-check, for the red of the differential's "
            "new cases: the native std part then lacks it, so the native dumps' heads, ids and numbering after it "
            "differ, and every test that compares native dumps fails)",
     [(N, "    (\"$std.ui.ssr\", \"ui/ssr/lib.nova\"),\n    (\"$std.regex\", \"regex/lib.nova\"),\n]",
       "    (\"$std.ui.ssr\", \"ui/ssr/lib.nova\"),\n]")],
     SH, {RES, HIR, MIR, RES_CRLF, HIR_CRLF, MIR_CRLF, "both_sides_take_test_in_every_position_alike",
          "every_form_the_emitter_handles_occurs_in_the_compared_ll", "n_lowers_the_depth_cases_on_a_1_mb_main_thread",
          "n_resolves_std_for_each_program_when_std_gives_a_diagnostic_or_a_test",
          "the_body_fuzzers_inputs_agree_and_hold_each_aimed_code", "the_mir_fuzzers_inputs_agree_and_hold_each_kind",
          "the_name_fuzzer_agrees_and_gives_every_resolver_code",
          "the_type_fuzzers_item_inputs_agree_and_hold_each_aimed_code"}),
]


if __name__ == "__main__":
    print(f"{len(MUTANTS)} mutants")
NOVA_64_EOF
```

```sh
cat > "$P/exec64/mutrun64.py" <<'NOVA_64_EOF'
#!/usr/bin/env python3
"""mutrun64.py ID... | all | --check | --precheck ID... | --precheck all:
run the plan's mutants (mutants64.py, decision 36) at the tree's HEAD, one
at a time, from the repository's root, in the foreground (decision 36), as
6.3's mutrun63.py did. Each mutant: the tree checked clean; its edits made;
`cargo build --locked --workspace` and its runs' test executables built
(the rebuild after applying); its runs, each under a time limit, each in a
process group of its own, killed whole on the limit; its files restored
with `git checkout --`; the build and the executables again (the rebuild
after restoring); the tree checked clean. The failing tests (each `test
NAME ... FAILED` line) are compared with the expected set. `--check` only
checks that each edit's old text occurs once; `--precheck` applies each
mutant, builds, checks that `nova check` of hello world prints its one
line (so std still type-checks, with no warning) and that a small regex
program compiles (or, for N's tables, that S0 checks N), then restores and
rebuilds. Results are appended to $EXEC/mut/results.txt, each mutant's log
in $EXEC/mut/ID.log ($EXEC is $P/exec64 unless set); the disk is logged
before each build and run in $EXEC/logs/df.log, after TMPDIR is emptied,
but only when its real path lies inside $P's: an empty value, `/`,
`/tmp`, $P itself or a path outside it is refused, nothing is removed,
and the mutant's log says so; under 6,451 MiB the run stops."""
import os, re, signal, subprocess, sys, time
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from mutants64 import MUTANTS, PASS, MAY, EQUIV

P = os.environ["P"]
EXEC = os.environ.get("EXEC", f"{P}/exec64")
MUT = f"{EXEC}/mut"
T = "cargo test --locked --workspace --no-fail-fast"
B = "cargo test --locked --workspace"
STD_T = "--test run_tests --test wasm_tests --test regex_oracle --test doc_test --test stability"
NUL_T = "--test run_tests --test doc_test"
WASM_T = "--test wasm_tests --test regex_oracle --test stability"
CLANG = "NOVA_REQUIRE_CLANG=1 NOVA_CLANG=clang-18"
RUN = {
    "std": (f"CI=1 NOVA_REQUIRE_NODE=1 {CLANG} {T} {STD_T} -- ", f"{B} {STD_T} --no-run"),
    "nul": (f"ulimit -v 4194304; CI=1 {CLANG} {T} {NUL_T} -- ", f"{B} {NUL_T} --no-run"),
    "wasm": (f"CI=1 NOVA_REQUIRE_NODE=1 {T} {WASM_T} -- ", f"{B} {WASM_T} --no-run"),
    "sh": (f"{T} --test selfhost -- ", f"{B} --test selfhost --no-run"),
}
HELLO = "examples/01-hello-world/src/main.nova"
PROBE = ('import regex::{Regex}\n\nfn main() {\n'
         '    let re = Regex::new(r"(a+)|b").unwrap()\n'
         '    println("${re.is_match("xaa")} ${re.find_all("abab").len()} ${re.replace_all("ab", "[$1]")}")\n}\n')


CHILD = []


def on_term(signum, frame):
    """SIGTERM (an outer `timeout`): the running command's group killed, then
    SystemExit, so that a mutant's `finally` restores its files."""
    for c in CHILD:
        try:
            os.killpg(c.pid, signal.SIGKILL)
        except ProcessLookupError:
            pass
    raise SystemExit("terminated: the files restored, nova not rebuilt")


signal.signal(signal.SIGTERM, on_term)


def sh(cmd, log, limit=400):
    with open(log, "a") as f:
        f.write(f"$ {cmd}\n"); f.flush()
        t = time.time()
        p = subprocess.Popen(["bash", "-c", cmd], stdout=f, stderr=subprocess.STDOUT, start_new_session=True)
        CHILD[:] = [p]
        try:
            rc = p.wait(timeout=limit)
        except subprocess.TimeoutExpired:
            os.killpg(p.pid, signal.SIGKILL)
            p.wait()
            rc = "timeout"
        CHILD[:] = []
        f.write(f"[exit {rc}, {time.time() - t:.1f} s]\n")
    return rc


def tmp_to_empty(tmp, root):
    if not tmp or not root:
        return None
    real, top = os.path.realpath(tmp), os.path.realpath(root)
    if real in ("/", "/tmp") or top in ("/", "/tmp") or not real.startswith(top + os.sep):
        return None
    return real


def dfchk(label, log):
    tmp = tmp_to_empty(os.environ.get("TMPDIR", ""), P)
    if tmp and os.path.isdir(tmp):
        subprocess.run(["find", tmp, "-mindepth", "1", "-maxdepth", "1", "-exec", "rm", "-rf", "{}", "+"])
    free = subprocess.run(["df", "-m", "/"], capture_output=True, text=True).stdout.split("\n")[1]
    os.makedirs(f"{EXEC}/logs", exist_ok=True)
    with open(f"{EXEC}/logs/df.log", "a") as f:
        f.write(f"{label}\n{free}\n")
    with open(log, "a") as f:
        if not tmp:
            f.write(f"df: {label}: TMPDIR {os.environ.get('TMPDIR', '')!r} not emptied: not inside $P\n")
        f.write(f"df: {label}: {free.split()[3]} MiB free\n")
    if int(free.split()[3]) < 6451:
        sys.exit(f"{label}: {free.split()[3]} MiB free, under 6,451: stop")


def clean():
    return subprocess.run(["git", "status", "--porcelain"], capture_output=True, text=True).stdout.strip() == ""


def build(mid, runs, log, when):
    dfchk(f"mutant {mid}, before the build {when}", log)
    bad = sh("cargo build --locked --workspace", log) != 0
    for kind in sorted({k for k, _ in runs}):
        bad |= sh(RUN[kind][1], log) != 0
    return not bad


def edit(mid, edits):
    texts = {}
    for path, old, new in edits:
        text = texts.get(path) or open(path, encoding="utf-8").read()
        if text.count(old) != 1:
            sys.exit(f"{mid}: its old text occurs {text.count(old)} times in {path}: stop")
        texts[path] = text.replace(old, new)
    return texts


def precheck(mid, edits, log):
    texts = edit(mid, edits)
    for path, text in texts.items():
        open(path, "w", encoding="utf-8").write(text)
    try:
        dfchk(f"precheck {mid}", log)
        ok = sh("cargo build --locked --workspace", log) == 0
        hello = subprocess.run(["target/debug/nova", "check", HELLO], capture_output=True, text=True, timeout=300)
        out = (hello.stdout + hello.stderr).strip()
        ok &= hello.returncode == 0 and out == f"ok: {HELLO}"
        tmp = os.environ["TMPDIR"]
        os.makedirs(f"{tmp}/probe", exist_ok=True)
        open(f"{tmp}/probe/main.nova", "w").write(PROBE)
        if any(p.startswith("selfhost/") for p, _, _ in edits):
            probe = subprocess.run(["target/debug/nova", "check", "selfhost/src/main.nova"],
                                   capture_output=True, text=True, timeout=300)
        else:
            probe = subprocess.run(["target/debug/nova", "run", f"{tmp}/probe/main.nova"],
                                   capture_output=True, text=True, timeout=300)
        ok &= probe.returncode == 0 and "error[" not in probe.stderr and "warning" not in probe.stderr
        with open(log, "a") as f:
            f.write(f"precheck: nova check hello: {out!r}; probe rc {probe.returncode}: "
                    f"{(probe.stdout + probe.stderr).strip()[:300]!r}\n")
    finally:
        subprocess.run(["git", "checkout", "--", *sorted(texts)], check=True)
    rebuilt = sh("cargo build --locked --workspace", log) == 0
    line = f"precheck {mid}: {'ok' if ok else 'FAILED'}; probe: {(probe.stdout + probe.stderr).strip()[:120]!r}; " \
           f"rebuilt {'ok' if rebuilt else 'FAILED'}; tree {'clean' if clean() else 'NOT CLEAN'}"
    print(line, flush=True)
    return ok and rebuilt and clean()


def main():
    table = {m[0]: m for m in MUTANTS}
    args = sys.argv[1:]
    if args == ["--check"]:
        for mid, _, edits, _, _ in MUTANTS:
            edit(mid, edits)
        print(f"mutrun: the old text of each edit of the {len(MUTANTS)} mutants occurs once")
        return
    os.makedirs(MUT, exist_ok=True)
    if args and args[0] == "--precheck":
        ids = list(table) if args[1:] == ["all"] else args[1:]
        for mid in ids:
            if not clean():
                sys.exit("the tree is not clean: stop")
            if not precheck(mid, table[mid][2], f"{MUT}/precheck-{mid}.log"):
                sys.exit("stop")
        return
    ids = list(table) if args == ["all"] else args
    res = open(f"{MUT}/results.txt", "a")
    for mid in ids:
        if not clean():
            sys.exit("the tree is not clean: stop")
        _, what, edits, runs, expect = table[mid]
        log = f"{MUT}/{mid}.log"
        open(log, "w").close()
        t = time.time()
        texts = edit(mid, edits)
        files = sorted(texts)
        for path, text in texts.items():
            open(path, "w", encoding="utf-8").write(text)
        try:
            start = os.path.getsize(log)
            if build(mid, runs, log, "after applying"):
                for kind, filters in runs:
                    dfchk(f"mutant {mid}, before its {kind} run", log)
                    rc = sh(RUN[kind][0] + filters, log)
                out = open(log).read()[start:]
                failed = set(re.findall(r"^test (\S+) \.\.\. FAILED$", out, re.M))
                if "[exit timeout" in out:
                    failed.add("(a run's time limit)")
            else:
                failed = {"(the build)"}
        finally:
            subprocess.run(["git", "checkout", "--", *files], check=True)
        rebuilt = build(mid, runs, log, "after restoring")
        if expect in (PASS, EQUIV):
            verdict = ("passes, as it must" if expect == PASS else "passes: equivalent") \
                if not failed else f"FAILS ({'it must pass' if expect == PASS else 'an equivalent mutant'})"
        elif expect == MAY:
            verdict = "passes (it may)" if not failed else "caught (it may pass)"
        else:
            verdict = "caught, as expected" if failed == set(expect) else "CAUGHT OTHERWISE" if failed else "SURVIVES"
            if failed != set(expect):
                verdict += f" (missing {sorted(set(expect) - failed)}, extra {sorted(failed - set(expect))})"
        tree = "clean" if clean() else "NOT CLEAN"
        line = (f"{mid} {what}: {verdict}; failed: {sorted(failed)}; {time.time() - t:.0f}s; "
                f"rebuilt: {'ok' if rebuilt else 'FAILED'}; tree {tree}")
        print(line, flush=True)
        res.write(line + "\n"); res.flush()
        if tree != "clean" or not rebuilt:
            sys.exit("stop")


main()
NOVA_64_EOF
```

```sh
cat > "$P/exec64/med5.py" <<'NOVA_64_EOF'
# med5.py LABEL cmd... : one warm-up run, then five timed runs; prints each, the median, and the output of the first.
import subprocess, sys, time, statistics
label, cmd = sys.argv[1], sys.argv[2:]
w = subprocess.run(cmd, capture_output=True, text=True, timeout=300)
ts = []
for _ in range(5):
    s = time.perf_counter(); r = subprocess.run(cmd, capture_output=True, text=True, timeout=300); ts.append(time.perf_counter() - s)
    assert r.returncode == w.returncode
print(f"{label}: rc={w.returncode} runs " + " ".join(f"{t:.3f}" for t in ts) + f" s; median {statistics.median(ts):.3f} s")
print("  out:", (w.stdout + w.stderr).strip()[:200])
NOVA_64_EOF
```

```sh
cat > "$P/exec64/pg-measure.mjs" <<'NOVA_64_EOF'
// node pg-measure.mjs <page>: hello world's compile on a fresh instance, first, then five more on it (median), as proto61's bench did.
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
const page = resolve(process.argv[2]);
const { Compiler } = await import(pathToFileURL(join(page, "compiler.js")).href);
const examples = JSON.parse(readFileSync(join(page, "examples.json"), "utf8"));
const hello = examples.find((e) => e.name === "hello").source;
const c = await Compiler.load(readFileSync(join(page, "nova_playground.wasm")));
const first = await c.compile(hello);
const ms = [];
for (let i = 0; i < 5; i++) { const r = await c.compile(hello); if (r.kind !== "compiled") throw new Error(r.kind); ms.push(r.ms); }
const s = [...ms].sort((a, b) => a - b);
console.log(`hello: ${first.kind} first ${first.ms.toFixed(1)} ms; next five ${ms.map((x) => x.toFixed(1)).join(" ")}; median ${s[2].toFixed(1)} ms`);
NOVA_64_EOF
```

  Then, each a command of its own: `python3 -I "$P/exec64/mutants64.py"`
  and `python3 -I "$P/exec64/mutrun64.py" --check`. Expected: `30
  mutants`; `mutrun: the old text of each edit of the 30 mutants occurs
  once`.
- [ ] **Step 2: The suite, as CI's jobs run it.** With `export
  RUST_BACKTRACE=1` after the env file in each tool call of this step.
  The build (the disk check, `cargo build --locked --workspace`, `cargo
  test --locked --workspace --no-run`, each a command of its own), then
  `S` in three runs (prefix `s9`), with this step's labels. Expected:
  each `Finished`; `1330 1 8` (139 s), `2 0 0` (1 s) and `1590 0 1` (248
  s): `2922 1 9 117`, as at Task 7 without it, the oracle 10.32 s of it;
  `grep -c 'Running tests/selfhost.rs'` 0; the replay read 9,118 MiB
  before the third run (no `dedup.py`) and 6,682 right after it, its
  lowest. Then `cleantmp`.
- [ ] **Step 3: `selfhost.rs`, fmt and clippy.** `SH >
  "$P/exec64/sh-9.txt" 2>&1` with its build, as the Conventions' block
  writes it, with this step's labels; then Task 1, Step 5's checks. Then
  the Playground job's wasm32 clippy (decision 32), as `ci.yml:391`
  writes it, on the local stable, which has the wasm32 target (`PGW`
  uses it; `-p` as for `PGW`, Global Constraints), each a command of its
  own:

  ```sh
  dfchk "Task 9 Step 3, before the wasm32 clippy"
  cargo clippy --locked -p nova-playground --target wasm32-unknown-unknown -- -D warnings > "$P/exec64/clippy-wasm32.txt" 2>&1; echo "exit $?"; grep -c '^warning\|^error' "$P/exec64/clippy-wasm32.txt"; tail -n 1 "$P/exec64/clippy-wasm32.txt"
  ```

  Then Rust 1.100's clippy (decision 32), only if the first reading is at
  least 9,000 MiB, each a command of its own:

  ```sh
  dfchk "Task 9 Step 3, before the 1.100 clippy"
  CARGO_TARGET_DIR="$P/exec64/target-1100" cargo +1.100.0 clippy --locked --all-targets --all-features -- -D warnings > "$P/exec64/clippy-1100-a.txt" 2>&1; echo "exit $?"; grep -c '^warning\|^error' "$P/exec64/clippy-1100-a.txt"; tail -n 1 "$P/exec64/clippy-1100-a.txt"
  CARGO_TARGET_DIR="$P/exec64/target-1100" cargo +1.100.0 clippy --locked --all-features --test selfhost -- -D warnings > "$P/exec64/clippy-1100-b.txt" 2>&1; echo "exit $?"; grep -c '^warning\|^error' "$P/exec64/clippy-1100-b.txt"; tail -n 1 "$P/exec64/clippy-1100-b.txt"
  rm -rf "${P:?}/exec64/target-1100"
  dfchk "Task 9 Step 3, after target-1100 removed"
  ```

  Expected: `SH` 73 passed, 0 failed, 3 ignored, `finished in` about 204
  s (204.18 s; 198.91 s at the base the same day, Task 0); fmt, both
  stable clippy commands and `nova fmt --check` clean; the wasm32 clippy
  `exit 0`, `0` and `Finished` (15.64 s the first time here, seven
  crates checked for wasm32 into `target/wasm32-unknown-unknown/debug`,
  15 MiB; 2.18 s again at `139b1cbf`);
  then `exit 0`, `0` and `Finished` twice (35.47 s and 1.34 s; the
  replay's reading before was 9,027 MiB, its `target-1100` 412 MiB), and
  the reading back where
  it was. Under 9,000 MiB the 1.100 clippy does not run: the ledger says
  so, and the pull request's body ticks clippy on the local stable alone
  (Step 9 reads these two files).
- [ ] **Step 4: Rust 1.78, the lock, `--release` with `clang-18`, the
  bootstrap, the playground with its two tests, and the check cost.** Each
  a command of its own:

  ```sh
  dfchk "Task 9 Step 4, before the Rust 1.78 check"
  RUSTFLAGS="-D warnings" CARGO_TARGET_DIR=/dev/shm/nova-msrv-64 cargo +1.78.0 check --locked --workspace > "$P/exec64/msrv.txt" 2>&1; echo "exit $?"; grep -c '^warning' "$P/exec64/msrv.txt"; tail -n 1 "$P/exec64/msrv.txt"
  rm -rf /dev/shm/nova-msrv-64
  git diff --stat f649ea52 HEAD -- Cargo.lock '*Cargo.toml' | tail -n 1
  git diff f649ea52 HEAD -- Cargo.lock '*Cargo.toml' | grep -c '^[-+][^-+]'
  git diff --stat f649ea52 HEAD -- .github | wc -l
  sha256sum Cargo.lock
  cleantmp; dfchk "Task 9 Step 4, before the clang tests"
  NOVA_REQUIRE_CLANG=1 NOVA_CLANG=clang-18 S --test run_tests -- release_golden_suite > "$P/exec64/clang.txt" 2>&1; echo "exit $?"; grep '^test \|^test result' "$P/exec64/clang.txt"
  cleantmp; dfchk "Task 9 Step 4, before the bootstrap"
  NOVA_REQUIRE_CLANG=1 NOVA_CLANG=clang-18 cargo test --locked --workspace --no-fail-fast --test selfhost -- --ignored --nocapture --exact the_bootstrap_holds_s1_s2_s3 > "$P/exec64/bootstrap.txt" 2>&1; echo "exit $?"; grep '^bootstrap: S1\|^test ' "$P/exec64/bootstrap.txt"
  cleantmp; dfchk "Task 9 Step 4, before S1's golden suite"
  NOVA_REQUIRE_CLANG=1 NOVA_CLANG=clang-18 cargo test --locked --workspace --no-fail-fast --test selfhost -- --ignored --nocapture --exact s1_builds_the_golden_suite n_build_answers_as_s0_does_with_clang > "$P/exec64/s1golden.txt" 2>&1; echo "exit $?"; grep '^test \|^test result' "$P/exec64/s1golden.txt"; grep -o '^s1 golden: [0-9]* passed, [0-9]* excluded' "$P/exec64/s1golden.txt"
  dfchk "Task 9 Step 4, before the playground"
  PGW
  W=target/wasm32-unknown-unknown/playground/nova_playground.wasm; echo "raw $(stat -c %s "$W") gzip9 $(gzip -9 -c "$W" | wc -c)"
  node tools/playground/build.mjs target/wasm32-unknown-unknown/playground/nova_playground.wasm "$P/exec64/page" > "$P/exec64/pg-build.txt" 2>&1; echo "exit $?"; cat "$P/exec64/pg-build.txt"
  node tests/playground/node.mjs "$P/exec64/page" > "$P/exec64/pg-node.txt" 2>&1; echo "exit $?"; cat "$P/exec64/pg-node.txt"
  dfchk "Task 9 Step 4, before the Chromium test"
  PLAYWRIGHT_BROWSERS_PATH="${PLAYWRIGHT_BROWSERS_PATH:-/opt/pw-browsers}" node tests/browser/playground.mjs "$P/exec64/page" /opt/node-tools > "$P/exec64/pg-browser.txt" 2>&1; echo "exit $?"; cat "$P/exec64/pg-browser.txt"
  ps -eo stat=,args= | grep -v '^ *Z' | grep -c '[c]hrome'
  dfchk "Task 9 Step 4, before the cargo build"
  cargo build --locked --workspace
  ls -l target/debug/nova | awk '{print $5}'
  rm -rf "${P:?}/exec64/n-home"; mkdir -p "$P/exec64/n-home" "$P/exec64/n-tip"
  (cd selfhost && NOVA_HOME="$P/exec64/n-home" ../target/debug/nova build -o "$P/exec64/n-tip/selfhost"); echo "exit $?"
  H=examples/01-hello-world/src/main.nova; python3 -I "$P/exec64/med5.py" "S0 base debug check" "$P/proto64/base/nova-base" check $H; python3 -I "$P/exec64/med5.py" "S0 tip debug check" target/debug/nova check $H
  H=examples/01-hello-world/src/main.nova; python3 -I "$P/exec64/med5.py" "N base check" "$P/proto64/n-base/selfhost" check $H --std "$P/proto64/std-base/std"; python3 -I "$P/exec64/med5.py" "N tip check" "$P/exec64/n-tip/selfhost" check $H --std "$PWD/std"
  for i in 1 2 3 4 5; do timeout 120 node "$P/exec64/pg-measure.mjs" "$P/exec64/page"; done; for i in 1 2 3 4 5; do timeout 120 node "$P/exec64/pg-measure.mjs" "$P/proto64/page-base"; done
  cleantmp; dfchk "Task 9 Step 4, the end"
  ```

  Expected: `exit 0`, `0` and `Finished` (31.03 s; the target under
  `/dev/shm`, removed after); `2 files changed, 6 insertions(+)` and `6`
  (`Cargo.lock`'s line and the dev-dependency with its four comment lines:
  no other manifest) and `0` (no workflow change); the lock's
  `523a0c5b...`; `exit 0`, `release_golden_suite` `ok`, `1 passed` (25.51
  s; it builds the eight regex goldens with `--release`); `exit 0`,
  `bootstrap: S1 == S2 == S3, 14341152 bytes each; N's .ll the same from
  S0, S1 and S2, 13026170 bytes` (with the debug build's runtime; CI's job
  links the release one, 9,563,840 bytes on #157: a size recorded, not
  expected; N's `.ll` is not `594bed59`'s 13,023,224, by N's own tables,
  ruling (e)) and `ok` (48.83 s); `exit 0`, both `ok`, `2 passed` (80.16
  s), `s1 golden: 158 passed, 9 excluded` (150 at the base: the eight
  regex goldens, none excluded); `PGW` `Finished`; `raw 2303530 gzip9
  714285` (the base's 2,136,874 and 672,974, +7.80 % and +6.14 %; CI's
  figures are its own, decision 35); then the page, without `wasm-opt`
  (binaryen is not here), `exit 0`, `the playground's page in
  …/exec64/page: 8 files, 9 examples` and `nova_playground.wasm:
  2,303,530 bytes raw; wasm-opt not run; 715,930 bytes gzipped (zlib
  level 9), the limit 5,000,000`; the Node test, `exit 0` and its one
  line, `playground (Node v22.23.4): loaded in …`, with `regex` among the
  compiles and `depth: 42 kinds, 15 ran right at 128, all P0002 at 129`
  (the replay: hello 111.0 ms, `regex` 53.6 ms, 3,729.6 ms in all); the
  Chromium test, `exit 0` and its six lines: `the compiler ready … ms
  after navigation; hello world's first compile … ms` (under 2,000; the
  replay's 74 and 112.0 ms), `depth in the worker: 84 cases, no throw, 15
  kinds ran right at 128, all P0002 at 129`, the loop stopped by Stop and
  by the limit, the cap on printing, the page without its compiler saying
  so, and `102 Runs, 8 requests, all for the page's files` (28 s in the
  replay; it starts its own server and Chromium and stops both); then `0`,
  no Chrome left running (a zombie is left out); `Finished` and
  `197354976`: `cargo build` puts its own `nova` back in `target/debug`
  (0.10 s, from its cache), since the last host build before it, S1's
  golden suite's `--test selfhost` build, left the tests' `nova`
  (202,800,712 bytes, the dev-dependency's features unified; `PGW`,
  the last cargo command, builds for wasm32 alone and leaves
  `target/debug` as it was), and the
  base's `nova-base` is a `cargo build` binary, so like is timed with
  like; N's build `exit 0` (7 s); then the check cost (decision 38), each
  line `LABEL: rc=0 runs …
  s; median … s` and its `out:` line `ok: examples/01-hello-world/src/main.nova`
  (the replay: S0 0.085 s at the base, 0.117 at the tip, the tip's with
  the tests' `nova`; with `cargo build`'s, the fact-check pass read 0.100
  and 0.113 s, then 0.101 and 0.123 s; N 0.467 and 0.663), and ten
  `hello: compiled first … ms; next five …; median … ms`
  lines, five of the tip's page and five of the base's (the replay: the
  medians of the firsts 103.8 and 87.6 ms, of the medians 53.4 and 47.5
  ms). If Task 0, Step 2 found no Chromium where
  `PLAYWRIGHT_BROWSERS_PATH` points, or the test stops because Playwright
  finds no browser there, the Chromium test is not run here: the ledger
  says so, the Playground job's Chromium step alone runs it, and the pull
  request's body ticks nothing for it. If `$P/proto64/` no longer holds the base's
  binaries, the check cost's base lines are left out and the ledger says
  so (ADR 0066 keeps the prototype's figures). The figures go in the
  ledger.
- [ ] **Step 5: The mutants** (decision 36), on the committed tree, each
  group a command of its own, its mutants' runs in the replay summing to
  at most 359 s, so that with half again each stays under its `timeout
  590` (Conventions) (`mutrun64.py` checks the tree clean before and after
  each mutant, rebuilds after applying and after restoring, checks the
  disk before each build and run, after emptying `TMPDIR` only if it lies
  inside `$P` (Global Constraints), and stops under 6,451 MiB; a killed
  group is restored as the Conventions say):

  ```sh
  timeout 590 python3 -I "$P/exec64/mutrun64.py" S1 S2 S3 S4; git status --short
  timeout 590 python3 -I "$P/exec64/mutrun64.py" S5 S6 S7 S8; git status --short
  timeout 590 python3 -I "$P/exec64/mutrun64.py" S9 S10 S11 S12; git status --short
  timeout 590 python3 -I "$P/exec64/mutrun64.py" S13 S14 S15 S16; git status --short
  timeout 590 python3 -I "$P/exec64/mutrun64.py" S17 S18 S19 S20; git status --short
  timeout 590 python3 -I "$P/exec64/mutrun64.py" S21 S22 S22b S25; git status --short
  timeout 590 python3 -I "$P/exec64/mutrun64.py" S26 S27 S23; git status --short
  timeout 590 python3 -I "$P/exec64/mutrun64.py" S24; git status --short
  timeout 590 python3 -I "$P/exec64/mutrun64.py" S28 S29; git status --short
  last() { awk '{last[$1] = $0} END {for (k in last) print last[k]}' "$P/exec64/mut/results.txt" | grep -c -- "$1"; }; echo "$(last 'caught, as expected') $(last 'passes: equivalent') $(last 'passes, as it must') $(last 'passes (it may)') $(awk '{print $1}' "$P/exec64/mut/results.txt" | sort -u | wc -l)"
  ```

  Expected: each mutant's line ends `rebuilt: ok; tree clean`, its verdict
  as listed below; nothing from `git status --short`; the groups' mutants'
  runs sum to 327, 341, 333, 359, 347, 336, 330, 229 and 283 s; then `28 1
  0 1 30`. A mutant `CAUGHT OTHERWISE`, `SURVIVES` or `FAILS` is recorded in
  the ledger with its failing set and goes to the user; nothing is changed
  to make it pass. Then the build, each a command of its own: `dfchk "Task
  9 Step 5, the last build"`, `cargo build --locked --workspace`, `cargo
  test --locked --workspace --no-run` and `git status --short`, which
  prints nothing. The mutants, each with its edit (`\n` a line break),
  what runs (`std`: `CI=1 NOVA_REQUIRE_NODE=1 NOVA_REQUIRE_CLANG=1
  NOVA_CLANG=clang-18 cargo test --locked --workspace --no-fail-fast
  --test run_tests --test wasm_tests --test regex_oracle --test doc_test
  --test stability` with the filters; `nul`: its native tests alone under
  `ulimit -v 4194304`; `wasm`: its WASM tests alone; `sh`: the whole
  `--test selfhost`) and what must fail, exactly (the IPv6 test is not in
  these runs), with its run's time, all 30 on the last commit's code, S1
  to S27 at `1c0776f5` and S28 and S29 at `139b1cbf`:

  - **S1**, greedy SPLITs swapped (each quantifier's preference reversed) (`std/regex/lib.nova`: `        if greedy { self.put(OP_SPLIT, first, second) } else { self.put(OP_SPLIT, second, first) }` → `        if !greedy { self.put(OP_SPLIT, first, second) } else { self.put(OP_SPLIT, second, first) }`); runs `std` with `regex doc_std_runs std_public_signatures release_golden_suite`; fails: `doc_std_runs_stds_doc_tests_inside_a_project_or_not`, `gate::regex_api`, `gate::regex_linear`, `gate::regex_replace`, `gate::regex_semantics`, `gate::regex_syntax`, `gate::regex_tour`, `regex_api_runs`, `regex_linear_runs_within_its_bound`, `regex_replace_runs`, `regex_semantics_runs`, `regex_syntax_runs`, `regex_tour_runs`, `release_golden_suite`, `std_regex_agrees_with_the_regex_crate` (82 s).
  - **S2**, the (x+)? shape dropped for an operand that can match the empty text (x* always jumps back) (`std/regex/lib.nova`: `        let simple = self.min > 0\n` → `        let simple = true\n`); runs `std` with `regex doc_std_runs std_public_signatures release_golden_suite`; fails: `gate::regex_semantics`, `regex_semantics_runs`, `release_golden_suite`, `std_regex_agrees_with_the_regex_crate` (90 s).
  - **S3**, the empty-match rule dropped: an empty match where the last match ended is kept (the search still moves on) (`std/regex/lib.nova`: `        self.from = self.found[1]\n        self.last_end = self.found[1]\n        true\n` → the 7 lines from `        if self.found[0] == self.found[1] {` to `        true`); runs `std` with `regex doc_std_runs std_public_signatures release_golden_suite`; fails: `doc_std_runs_stds_doc_tests_inside_a_project_or_not`, `gate::regex_linear`, `gate::regex_replace`, `gate::regex_semantics`, `regex_linear_runs_within_its_bound`, `regex_replace_runs`, `regex_semantics_runs`, `release_golden_suite`, `std_regex_agrees_with_the_regex_crate` (78 s).
  - **S4**, the lower-priority threads kept after a MATCH (`std/regex/lib.nova`: `                    // Every thread after this one has a lower priority.\n                    i = self.cur_len\n` → `                    // Every thread after this one has a lower priority.\n                    i = i + 1\n`); runs `std` with `regex doc_std_runs std_public_signatures release_golden_suite`; fails: `doc_std_runs_stds_doc_tests_inside_a_project_or_not`, `gate::regex_linear`, `gate::regex_replace`, `gate::regex_semantics`, `gate::regex_syntax`, `regex_linear_runs_within_its_bound`, `regex_replace_runs`, `regex_semantics_runs`, `regex_syntax_runs`, `release_golden_suite`, `std_regex_agrees_with_the_regex_crate` (77 s).
  - **S5**, `$` without m matching before a final \n, as PCRE's (`std/regex/lib.nova`: `            return RxAssert(at, ASSERT_TEXT_END)\n        }\n        RxChar(at, char_to_int(c)` → `            return RxAssert(at, 6)\n        }\n        RxChar(at, char_to_int(c)`; and `std/regex/lib.nova`: `        if kind == ASSERT_TEXT_END { return at == self.n }\n` → `        if kind == ASSERT_TEXT_END { return at == self.n }\n        if kind == 6 { return at == self.n || (at == self.n - 1 && bytes_at(self.bytes, at) == 10) }\n`); runs `std` with `regex doc_std_runs std_public_signatures release_golden_suite`; fails: `gate::regex_semantics`, `regex_semantics_runs`, `release_golden_suite`, `std_regex_agrees_with_the_regex_crate` (79 s).
  - **S6**, (?i) folding a literal by to_upper and to_lower (Unicode) rather than ASCII (`std/regex/lib.nova`: `fn is_cased(v: Int) -> Bool { (v >= 65 && v <= 90) || (v >= 97 && v <= 122) }` → `fn is_cased(v: Int) -> Bool {\n    let s = string_from_chars([char_from_int(v).unwrap()])\n    s.to_lower() != s || s.to_upper() != s\n}`; and `std/regex/lib.nova`: the 6 lines from `                let upper = if c >= 97 { c - 32 } else { c }` to `                self.ranges.push(upper + 32)` → the 8 lines from `                let s = string_from_chars([char_from_int(c).unwrap()])` to `                self.ranges.push(larger(a, b))`); runs `std` with `regex doc_std_runs std_public_signatures release_golden_suite`; fails: `gate::regex_semantics`, `regex_semantics_runs`, `release_golden_suite` (87 s).
  - **S7**, \w taking non-ASCII letters (U+00C0 to U+024F but the two signs) (`std/regex/lib.nova`: `fn word_ranges() -> [Int] { [48, 57, 65, 90, 95, 95, 97, 122] }` → `fn word_ranges() -> [Int] { [48, 57, 65, 90, 95, 95, 97, 122, 192, 214, 216, 246, 248, 591] }`); runs `std` with `regex doc_std_runs std_public_signatures release_golden_suite`; fails: `gate::regex_semantics`, `regex_semantics_runs`, `release_golden_suite` (87 s).
  - **S8**, a class folded after it is negated (`std/regex/lib.nova`: `        if self.fold { ranges = fold_ranges(ranges) }\n        if negated { ranges = negate_ranges(ranges) }\n` → `        if negated { ranges = negate_ranges(ranges) }\n        if self.fold { ranges = fold_ranges(ranges) }\n`); runs `std` with `regex doc_std_runs std_public_signatures release_golden_suite`; fails: `gate::regex_semantics`, `gate::regex_syntax`, `regex_semantics_runs`, `regex_syntax_runs`, `release_golden_suite`, `std_regex_agrees_with_the_regex_crate` (88 s).
  - **S9**, flags reset at each | to those the alternation began with (`std/regex/lib.nova`: `    fn parse_alt(mut self) -> RxNode {\n        let start = self.pos\n` → the 5 lines from `    fn parse_alt(mut self) -> RxNode {` to `        let dotall0 = self.dotall`; and `std/regex/lib.nova`: `            self.bump()\n            branches.push(self.parse_concat())` → the 5 lines from `            self.bump()` to `            branches.push(self.parse_concat())`); runs `std` with `regex doc_std_runs std_public_signatures release_golden_suite`; fails: `gate::regex_semantics`, `regex_semantics_runs`, `release_golden_suite`, `std_regex_agrees_with_the_regex_crate` (90 s).
  - **S10**, find's offsets in bytes (`std/regex/lib.nova`: the 5 lines from `        let start = chars_between(vm.bytes, 0, vm.found[0])` to `                end: start + chars_between(vm.bytes, vm.found[0], vm.found[1]),` → the 5 lines from `        let start = vm.found[0]` to `                end: vm.found[1],`); runs `std` with `regex doc_std_runs std_public_signatures release_golden_suite`; fails: `doc_std_runs_stds_doc_tests_inside_a_project_or_not`, `gate::regex_semantics`, `gate::regex_syntax`, `regex_semantics_runs`, `regex_syntax_runs`, `release_golden_suite`, `std_regex_agrees_with_the_regex_crate` (75 s).
  - **S11**, RegexError's at in bytes (`std/regex/lib.nova`: `        if self.err.is_none() { self.err = Some(RegexError { message: message, at: at }) }` → `        if self.err.is_none() {\n            let b = bytes_len(str_as_bytes(string_from_chars(self.cs.slice(0, at))))\n            self.err = Some(RegexError { message: message, at: b })\n        }`); runs `std` with `regex doc_std_runs std_public_signatures release_golden_suite`; fails: `doc_std_runs_stds_doc_tests_inside_a_project_or_not`, `gate::regex_errors`, `regex_errors_runs`, `release_golden_suite` (84 s).
  - **S12**, the nesting cap at 129 (`std/regex/lib.nova`: `const DEPTH_LIMIT: Int = 128\n` → `const DEPTH_LIMIT: Int = 129\n`); runs `std` with `regex doc_std_runs std_public_signatures release_golden_suite`; fails: `gate::regex_errors`, `gate::regex_limits`, `regex_errors_runs`, `regex_limits_run`, `release_golden_suite` (84 s).
  - **S13**, the count cap at 1,001 (`std/regex/lib.nova`: `const COUNT_LIMIT: Int = 1000\n` → `const COUNT_LIMIT: Int = 1001\n`); runs `std` with `regex doc_std_runs std_public_signatures release_golden_suite`; fails: `gate::regex_errors`, `gate::regex_limits`, `regex_errors_runs`, `regex_limits_run`, `release_golden_suite` (91 s).
  - **S14**, the size check removed (`std/regex/lib.nova`: `        if ir_size(ir) > PROGRAM_LIMIT {\n            return Err(` → `        if false && ir_size(ir) > PROGRAM_LIMIT {\n            return Err(`); runs `std` with `regex doc_std_runs std_public_signatures release_golden_suite`; fails: `gate::regex_errors`, `gate::regex_limits`, `regex_errors_runs`, `regex_limits_run`, `release_golden_suite` (80 s).
  - **S15**, the size computed only after emitting (sizes exact, the program allocated and emitted first) (`std/regex/lib.nova`: `fn saturate(n: Int) -> Int { smaller(n, PROGRAM_LIMIT + 1) }` → `fn saturate(n: Int) -> Int { n }`; and `std/regex/lib.nova`: the 15 lines from `        let ir = lower.lower(node)` to `        e.put(OP_MATCH, 0, 0)` → the 15 lines from `        let ir = lower.lower(node)` to `        }`); runs `nul` with `regex doc_std_runs release_golden_suite` and `wasm` with `regex std_public_signatures`; fails: `gate::regex_limits`, `regex_limits_run`, `release_golden_suite` (91 s).
  - **S16**, a Some made in the step loop (one per thread per character) (`std/regex/lib.nova`: `                        self.follow(pc + 1, at + width)\n` → the 5 lines from `                        let held = Some(pc + 1)` to `                        }`); runs `std` with `regex doc_std_runs std_public_signatures release_golden_suite`; fails: `regex_searches_a_long_text_in_a_synchronous_main_within_memory` (97 s).
  - **S17**, one Err of the parser turned into a panic (a count past 1,000) (`std/regex/lib.nova`: `            self.fail("repetition count too large: the limit is 1,000", first)\n            return 0\n` → `            panic("repetition count too large: the limit is 1,000 at ${first}")\n            return 0\n`); runs `std` with `regex doc_std_runs std_public_signatures release_golden_suite`; fails: `gate::regex_errors`, `gate::regex_limits`, `regex_errors_runs`, `regex_limits_run`, `release_golden_suite` (90 s).
  - **S18**, $1a read as group 1, then a (`std/regex/lib.nova`: `                while to < n && (is_ascii_alnum(cs[to]) || cs[to] == '_') { to = to + 1 }` → `                while to < n && (is_ascii_alnum(cs[to]) || cs[to] == '_') && !(is_digit(cs[from]) && !is_digit(cs[to])) { to = to + 1 }`); runs `std` with `regex doc_std_runs std_public_signatures release_golden_suite`; fails: `gate::regex_replace`, `regex_replace_runs`, `release_golden_suite`, `std_regex_agrees_with_the_regex_crate` (78 s).
  - **S19**, an unclosed ${ made an error (a panic: replace has no error to return) (`std/regex/lib.nova`: `            if (braced && to >= n) || (!braced && to == from) {\n                lit.push('$')` → `            if braced && to >= n { panic("an unclosed brace in a replacement") }\n            if (braced && to >= n) || (!braced && to == from) {\n                lit.push('$')`); runs `std` with `regex doc_std_runs std_public_signatures release_golden_suite`; fails: `gate::regex_replace`, `regex_replace_runs`, `release_golden_suite`, `std_regex_agrees_with_the_regex_crate` (83 s).
  - **S20**, escape without # (`std/regex/lib.nova`: `        || c == '#'\n` → nothing); runs `std` with `regex doc_std_runs std_public_signatures release_golden_suite`; fails: `gate::regex_api`, `regex_api_runs`, `release_golden_suite` (96 s).
  - **S21**, split dropping its last piece when empty (`std/regex/lib.nova`: `        out.push(text.byte_slice(last, vm.n))\n` → `        if last < vm.n { out.push(text.byte_slice(last, vm.n)) }\n`); runs `std` with `regex doc_std_runs std_public_signatures release_golden_suite`; fails: `doc_std_runs_stds_doc_tests_inside_a_project_or_not`, `gate::regex_api`, `gate::regex_semantics`, `regex_api_runs`, `regex_semantics_runs`, `release_golden_suite`, `std_regex_agrees_with_the_regex_crate` (74 s).
  - **S22**, the further capture runs not anchored at the match's start (§5's form; equivalent: the match found first starts there, and every thread from a later start has a lower priority, so the run ends on the same thread) (`std/regex/lib.nova`: `            self.search(start, true)\n` → `            self.search(start, false)\n`); runs `std` with `regex doc_std_runs std_public_signatures release_golden_suite`; fails: nothing (equivalent, its reason above) (87 s).
  - **S22b**, the further capture runs anchored at the text's start, not the match's (the replacement for S22; expectation revised after the first run: regex_limits' 128 nested groups read group 128, which the further runs give) (`std/regex/lib.nova`: `            self.search(start, true)\n` → `            self.search(0, true)\n`); runs `std` with `regex doc_std_runs std_public_signatures release_golden_suite`; fails: `gate::regex_limits`, `gate::regex_replace`, `gate::regex_semantics`, `regex_limits_run`, `regex_replace_runs`, `regex_semantics_runs`, `release_golden_suite` (91 s).
  - **S23**, N's WASM_STD_MODULES without the module (expectation revised after the first run: the CRLF copies of both differentials, and the --test test's WASM std part, dump it too) (`selfhost/src/builtins.nova`: `    ("$std.ui.router", "ui/router/lib.nova"),\n    ("$std.regex", "regex/lib.nova"),\n    ("$std.rt", "rt/lib.nova"),` → `    ("$std.ui.router", "ui/router/lib.nova"),\n    ("$std.rt", "rt/lib.nova"),`); runs `sh`; fails: `both_sides_take_test_in_every_position_alike`, `the_hir_dumps_agree_on_std_the_corpus_and_the_cases`, `the_hir_dumps_agree_on_the_cases_with_windows_line_endings`, `the_resolution_dumps_agree_on_std_the_corpus_and_the_cases`, `the_resolution_dumps_agree_on_the_cases_with_windows_line_endings` (148 s).
  - **S24**, N's RESERVED_MODULE_NAMES without regex (expectation revised after the first run: the resolution differential's CRLF copy runs the E0093 case too) (`selfhost/src/builtins.nova`: `pub const RESERVED_MODULE_NAMES: [String] = ["dom", "ui", "regex"]` → `pub const RESERVED_MODULE_NAMES: [String] = ["dom", "ui"]`); runs `sh`; fails: `the_resolution_dumps_agree_on_std_the_corpus_and_the_cases`, `the_resolution_dumps_agree_on_the_cases_with_windows_line_endings` (229 s).
  - **S25**, P1: the crate's order, an alternation whose branches each start with the same greedy c? read as c? before the alternation of the rests (lift_common_prefix's effect on the goldens' class) (`std/regex/lib.nova`: `            RxAlt(at, branches) => {\n                let mut out = Vec::new()\n                let mut min = 1\n` → the 5 lines from `            RxAlt(at, branches) => {` to `                let mut min = 1`; and `std/regex/lib.nova`: `fn larger(a: Int, b: Int) -> Int { if a > b { a } else { b } }\n` → the 36 lines from `fn larger(a: Int, b: Int) -> Int { if a > b { a } else { b } }` to `}`); runs `std` with `regex doc_std_runs std_public_signatures release_golden_suite`; fails: `gate::regex_semantics`, `regex_semantics_runs`, `release_golden_suite` (84 s).
  - **S26**, the text decoded with chars() on each call, as the other walk of §3.6 does (same outputs; part 3's decision 1: caught by the WASM memory test) (`std/regex/lib.nova`: `    bytes: Bytes,\n    n: Int,\n` → `    bytes: Bytes,\n    chars: [Char],\n    n: Int,\n`; and `std/regex/lib.nova`: `            bytes: bytes,\n            n: bytes_len(bytes),\n` → `            bytes: bytes,\n            chars: text.chars(),\n            n: bytes_len(bytes),\n`); runs `std` with `regex doc_std_runs std_public_signatures release_golden_suite`; fails: `regex_searches_a_long_text_in_a_synchronous_main_within_memory` (87 s).
  - **S27**, {n,m}'s optional copies chained flat, each skip to the next copy, not nested (may pass) (`std/regex/lib.nova`: `                self.split(at + 1, end, greedy)\n` → `                self.split(at + 1, at + 1 + s, greedy)\n`); runs `std` with `regex doc_std_runs std_public_signatures release_golden_suite`; fails: nothing, or it may be caught (recorded either way) (95 s).
  - **S28**, N's IMPORTED_STD without regex (added by the plan's fact-check, for the red of the differential's new cases: regex is then glob-imported into every program, as std's other modules are, so N's dumps of every program differ, and every test that compares them fails) (`selfhost/src/builtins.nova`: `    ("ui::ssr", "$std.ui.ssr"),\n    ("regex", "$std.regex"),\n]` → `    ("ui::ssr", "$std.ui.ssr"),\n]`); runs `sh`; fails: `a_directory_spelled_two_ways_is_one_package_under_an_absolute_root`, `a_package_is_found_by_its_manifests_path_on_both_sides`, `a_root_spelled_any_way_names_its_siblings_alike`, `a_root_whose_name_needs_escapes_is_printed_alike`, `a_root_with_no_directory_part_or_in_a_package_loads_alike`, `a_trait_a_shared_std_module_exports_keeps_its_id_in_each_program`, `both_sides_take_test_in_every_position_alike`, `every_form_the_emitter_handles_occurs_in_the_compared_ll`, `n_resolves_std_for_each_program_when_std_gives_a_diagnostic_or_a_test`, `the_body_fuzzers_inputs_agree_and_hold_each_aimed_code`, `the_hir_dumps_agree_on_std_the_corpus_and_the_cases`, `the_hir_dumps_agree_on_the_cases_with_windows_line_endings`, `the_mir_dumps_agree_on_the_cases_with_windows_line_endings`, `the_mir_dumps_agree_on_the_corpus_and_the_cases`, `the_mir_fuzzers_inputs_agree_and_hold_each_kind`, `the_name_fuzzer_agrees_and_gives_every_resolver_code`, `the_resolution_dump_has_a_header_per_root_and_std_its_own_part`, `the_resolution_dumps_agree_on_std_the_corpus_and_the_cases`, `the_resolution_dumps_agree_on_the_cases_with_windows_line_endings`, `the_type_fuzzers_item_inputs_agree_and_hold_each_aimed_code` (172 s).
  - **S29**, N's STD_MODULES without the module (added by the plan's fact-check, for the red of the differential's new cases: the native std part then lacks it, so the native dumps' heads, ids and numbering after it differ, and every test that compares native dumps fails) (`selfhost/src/builtins.nova`: `    ("$std.ui.ssr", "ui/ssr/lib.nova"),\n    ("$std.regex", "regex/lib.nova"),\n]` → `    ("$std.ui.ssr", "ui/ssr/lib.nova"),\n]`); runs `sh`; fails: `both_sides_take_test_in_every_position_alike`, `every_form_the_emitter_handles_occurs_in_the_compared_ll`, `n_lowers_the_depth_cases_on_a_1_mb_main_thread`, `n_resolves_std_for_each_program_when_std_gives_a_diagnostic_or_a_test`, `the_body_fuzzers_inputs_agree_and_hold_each_aimed_code`, `the_hir_dumps_agree_on_std_the_corpus_and_the_cases`, `the_hir_dumps_agree_on_the_cases_with_windows_line_endings`, `the_mir_dumps_agree_on_the_cases_with_windows_line_endings`, `the_mir_dumps_agree_on_the_corpus_and_the_cases`, `the_mir_fuzzers_inputs_agree_and_hold_each_kind`, `the_name_fuzzer_agrees_and_gives_every_resolver_code`, `the_resolution_dumps_agree_on_std_the_corpus_and_the_cases`, `the_resolution_dumps_agree_on_the_cases_with_windows_line_endings`, `the_type_fuzzers_item_inputs_agree_and_hold_each_aimed_code` (111 s).

- [ ] **Step 6: The tree, counted.** Each a command of its own:

  ```sh
  git diff --stat f649ea52 HEAD -- . ':(exclude)docs/superpowers' | tail -n 1
  git diff --check f649ea52 HEAD -- . ':(exclude)docs/superpowers'; echo "check $?"
  git diff --stat 38a2ed70 HEAD -- . ':(exclude)docs/superpowers' | tail -n 1
  ```

  Expected: `54 files changed, 5847 insertions(+), 56 deletions(-)`, the
  split's last commit's (`docs/superpowers` is left out: the spec's
  amendment and this plan, whose patch blocks hold the one-space context
  lines `--check` would report); `check 0`; and nothing, or, on a day not
  2026-12-05, the dated lines alone (Task 8, Step 5).
- [ ] **Step 7: The review.** One fresh read-only reviewer (a subagent with
  no part in the work) reads the branch's diff from `f649ea52`, the spec
  with its amendment, and this plan, for correctness against the spec,
  the Review Focus first: the parser against §3.2's grammar and its 43
  rows (each `at` in characters); the lowering and the compiler against
  §3.6 and the crate's shapes; the VM's priorities against §3.3 and P1;
  `find_all`'s and `split`'s empty-match rule; the replacements against
  §3.5; the limits and linear time against R11 and R12; N's four changed
  table entries against S0's; the docs against §3.7 (the stability page byte
  for byte, §20); ADR 0066, the CHANGELOG and the notes against §8 and
  rulings (a) to (d) (`main`'s commits alone, citations that resolve,
  each date the commit's, ADR 0064's note, no CI run named). It writes
  its findings to `$P/exec64/review.md`, each with its place and its
  severity, and changes nothing.
- [ ] **Step 8: The review's fixes.** Each finding is fixed in the smallest
  way or answered in the ledger; every fix is test first where a test can
  show it; then what the fix touches runs again (below), and, after the
  commit, the mutants it touches. The records come before this step
  (decision 40), so a fix that changes what a record says, or moves a
  line ADR 0066 cites, brings the record (and `cites66.py`'s rows) up to
  date in the same commit; the fix commit leaves each record's day as
  Tasks 7 and 8 wrote it. First the commit's message, which the checks
  read:

```sh
cat > "$P/exec64/msg-64-fix.txt" <<'EOF'
6.4: the review's fixes

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  Then, if the fix changed a file a build reads (code, a test, a case, a
  golden, a snapshot or std's module; decision 31), the build, `S` in
  three runs (prefix `s9`, with `export RUST_BACKTRACE=1`, as in Step 2)
  and `SH > "$P/exec64/sh-9.txt" 2>&1` with its build, so that Step 9
  reads the last runs; Task 1, Step 5's checks; and the 1.100 clippy as in
  Step 3 (if the disk allows). Expected: as in Steps 2 and 3, the counts
  up by any test the fix adds, each clean. Then, before the commit, each
  line a command of its own (the first two read a day from a file and use
  it in the same line):

  ```sh
  D=$(sed -n 's/^Accepted (\([0-9-]*\))\. Branch .*/\1/p' docs/adr/0066-std-regex.md); echo "$D"; bash "$P/exec64/redate.sh" --check records "$D" | tail -n 1
  D7=$(sed -n 's/^Now §20 (\([0-9-]*\), ADR 0066)\.$/\1/p' nova-spec/20-STDLIB.md); echo "$D7"; bash "$P/exec64/redate.sh" --check stdlib "$D7" | tail -n 1
  python3 -I "$P/exec64/cites66.py" | tail -n 1
  BASE66=<Task 7's commit> python3 -I "$P/exec64/recchk66.py" "$P/exec64/msg-64-fix.txt" | tail -n 2
  python3 -I "$P/exec64/stab64.py"
  ```

  Expected: Task 8's day and `redate: ok`; Task 7's day and `redate: ok`;
  `cites: ok N` (23 if no citation was added); `recchk: ok`, or, if the
  fix changed files outside the seven records, `FAIL files: not records:
  [...]` naming exactly those files, any other `FAIL` line being on one
  of them (code or a document the records' rule does not bind), each
  judged in the ledger, none on a record or the message; and `stability:
  ok ...`. Then one commit, `6.4: the review's fixes`: `git add -A`, `git
  status --short`, `git commit -F "$P/exec64/msg-64-fix.txt"`. No finding,
  no commit.

  Then the mutants the fix touches, on the committed tree:
  `mutants64.py` is brought up to date first for any mutant whose old
  text the fix changed (`mutrun64.py --check` names each one whose old
  text is not there exactly once), each change in the ledger; then
  `timeout 590 python3 -I "$P/exec64/mutrun64.py" <the mutants the fix
  touches>`, in groups as in Step 5. Expected: each as in Step 5; nothing
  to commit. The results go in the ledger and in `mut/results.txt`, whose
  last line for each mutant Step 9 counts.
- [ ] **Step 9: The pull request, on the user's word.** Write the body:

```sh
cat > "$P/exec64/pr64-body.md" <<'EOF'
## Summary

Phase 6.4, `std/regex` (spec `docs/superpowers/specs/2026-12-05-phase-6-4-std-regex-design.md` with its dated amendment of @AMENDED@; plan `docs/superpowers/plans/2026-12-05-phase-6-4-std-regex.md`; ADR 0066). Regular expressions written in Nova, a parser, a compiler and a Pike VM, on both targets and in the playground, imported with `import regex`: a documented subset of Perl's syntax, ASCII classes and `(?i)`, offsets in characters, matching in time linear in the text within three declared limits, and the `regex` crate as a test-only oracle.

## Changes

- `std/regex/lib.nova` (new): `Regex::new`, which returns a `RegexError` with its `message` and its `at`; `Regex::escape`, `as_str`, `is_match`, `find`, `find_all`, `captures`, `captures_all`, `replace`, `replace_all` and `split`; `Match` and `Captures`. Every form the syntax leaves out (backreferences, look-around, atomic groups, possessive quantifiers, Unicode classes, verbose mode, POSIX classes and the rest) is an error that names it; nesting stops at 128, counts at 1,000 and programs at 10,000 instructions; leftmost-first follows Perl's order.
- The module's tables in S0 (`nova-resolver`), N (`selfhost/src/builtins.nova`), `nova-pm` and `std/lib.rs`: `import regex` brings the four names, and the name `regex` is std's (E0093 for a module, the package manager's refusal for a package or dependency).
- Tests: eight goldens under `run`, `build`, `--release` and `--target wasm`; the `regex` crate 1.13.1 as an oracle on a fixed-seed corpus, natively and under Node (`crates/nova-cli/tests/regex_oracle.rs`), a dev-dependency of `nova-cli`, one `Cargo.toml` edit and one `Cargo.lock` line; `regex_linear`'s timed test and a WASM memory test on 2,000,000 characters; the differential's new cases; a new stability snapshot, `std_regex`.
- The playground's ninth example, `regex`.
- `nova-spec/20-STDLIB.md` §20; `docs/stability.md`'s passages on names added to an imported std module and on `regex` among the imported modules, as the spec gives them; ADR 0066; `CHANGELOG.md`'s `[Unreleased]`; dated notes in the Phase 6 plan, the master spec and ADRs 0025, 0063 and 0064.

## Testing

- [x] `cargo test --workspace` passes: `@SUITE@` (passed, failed, ignored) here, with `RUST_BACKTRACE=1`, the one failure an IPv6 test this machine cannot run. Expected on CI: `2923 0 9`, `2920 0 9` and `2897 0 9` on Linux, macOS and Windows.
- [x] `cargo test --workspace --test selfhost` passes: 73 passed, 3 ignored, in @SH@ s here.
- [x] `cargo fmt --all -- --check` passes.
- [x] `cargo clippy --all-targets --all-features -- -D warnings` passes, @CLIPPY@.
- [x] `cargo clippy --all-features --test selfhost -- -D warnings` passes.
- [x] New tests added for new functionality: 19 in the workspace (the oracle among them, its own result line), the differential's new cases and the eight goldens; @MUTANTS@ mutants: @CAUGHT@ caught, each by exactly its expected tests, @EQUIV@ equivalent and @PASSING@ that may pass and passes (the plan's decision 36).
- [x] CHANGELOG.md updated.
- Rust 1.78: `cargo check --locked --workspace` is clean; `Cargo.lock` gains one line and `crates/nova-cli/Cargo.toml` one dev-dependency, no package and no new crate. With `clang-18`: `--release`'s golden suite, the bootstrap (S1 == S2 == S3) and S1's golden suite pass. The Playground job's Clippy for wasm32 is clean on the local stable.

## Stability

- [ ] Changes nothing the stability promise covers
- [x] Changes std's public API or a command's `--help`: the snapshots are updated, and the diff is meant
- [ ] Needs an RFC (docs/rfcs/README.md): RFC ____
- [ ] Breaks the promise, or is an exception: recorded in CHANGELOG.md and an ADR

std gains a module and its page's snapshot, `std_regex`; the other 21 std snapshots and the help snapshots do not change. The name `regex` becomes std's, which the stability page asks an RFC to weigh; before `1.0.0` the approved spec and ADR 0066 stand in for it. `docs/stability.md`'s two passages are the approved spec's text. The promise takes effect at `1.0.0`.

## Phase Gate Criteria

Phase 6.4's gate (spec §12). Run here, on Linux: the eight regex goldens pass under `run`, `build`, `--release` (with `clang-18`) and `--target wasm` under Node; std's documentation tests cover the module; its answers equal the `regex` crate's on a fixed-seed corpus, natively and under Node; `regex_linear` and the WASM memory test pass; the differential holds with the new cases, and the bootstrap holds; R1 to R12 as the spec has them; no new CI job, tool or rustup target; one `Cargo.toml` edit and one `Cargo.lock` line; fmt, Clippy, Rust 1.78's check and the playground's tests; ADR 0066 and the notes. For this pull request's CI to show, not yet run: the suite and the differential on macOS and Windows, the Selfhost job's times, the MSRV job, the package gate, the Playground job's optimised size and the Release workflow's run on this pull request.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  Then its figures, from this branch's last runs (Steps 2, 3 and 5, or
  Step 8's if it ran them again), all in one tool call, since the
  variables live in its shell alone (a variable set in one call is empty
  in the next, and the placeholders would be filled with nothing):

  ```sh
  suite=$(cat "$P/exec64/s9-a.txt" "$P/exec64/s9-b.txt" "$P/exec64/s9-c.txt" | grep '^test result' | awk '{p += $4; f += $6; i += $8} END {print p, f, i}')
  sh=$(grep -ho 'finished in [0-9.]*s' "$P/exec64/sh-9.txt" | sed 's/finished in //; s/s$//')
  amended=$(sed -n 's/^## Amendment (\([0-9-]*\))$/\1/p' docs/superpowers/specs/2026-12-05-phase-6-4-std-regex-design.md)
  clippy="on the local stable"; tail -n 1 "$P/exec64/clippy-1100-a.txt" 2>/dev/null | grep -q Finished && tail -n 1 "$P/exec64/clippy-1100-b.txt" 2>/dev/null | grep -q Finished && clippy="$clippy and on Rust 1.100"
  last() { awk '{last[$1] = $0} END {for (k in last) print last[k]}' "$P/exec64/mut/results.txt" | grep -c -- "$1"; }
  caught=$(last 'caught, as expected'); equiv=$(last 'passes: equivalent'); passing=$(( $(last 'passes, as it must') + $(last 'passes (it may)') ))
  echo "suite '$suite'; selfhost '$sh'; amended '$amended'; clippy '$clippy'; mutants $((caught + equiv + passing)), caught $caught, equivalent $equiv, passing $passing"
  sed -i "s/@SUITE@/$suite/; s/@SH@/$sh/; s/@AMENDED@/$amended/; s/@CLIPPY@/$clippy/; s/@MUTANTS@/$((caught + equiv + passing))/; s/@CAUGHT@/$caught/; s/@EQUIV@/$equiv/; s/@PASSING@/$passing/" "$P/exec64/pr64-body.md"
  grep -c '@[A-Z_]*@' "$P/exec64/pr64-body.md"
  grep -cE '`[0-9]+ [0-9]+ [0-9]+` \(passed|3 ignored, in [0-9.]+ s here|amendment of 20[0-9]{2}-[0-9]{2}-[0-9]{2};|; [1-9][0-9]* mutants: [1-9][0-9]* caught' "$P/exec64/pr64-body.md"
  ```

  Expected: `suite '2922 1 9'; selfhost '204.18'; amended '<the plan's
  commit's day>'; clippy 'on the local stable and on Rust 1.100'; mutants
  30, caught 28, equivalent 1, passing 1`, or this run's own figures,
  none empty; then `0` (no placeholder left) and `4` (the four lines hold
  values where the placeholders were; an empty variable fails this
  count). Any other count: the body is written again from its
  here-document and this block run again, in one tool call. If Step 8
  added tests, the "Expected on CI" counts and the new tests' line are
  brought up to date first, and recorded in the ledger. If Step 4's
  Chromium test did not run here, the body names it among what CI is to
  show, not what ran here, each a command of its own:

  ```sh
  sed -i "s/Rust 1.78's check and the playground's tests;/Rust 1.78's check and the playground's Node test;/; s/ and the Release workflow's run on this pull request\./, the Release workflow's run on this pull request and the Playground job's Chromium step./" "$P/exec64/pr64-body.md"
  grep -c "playground's Node test;\|Playground job's Chromium step\." "$P/exec64/pr64-body.md"
  ```

  Expected: nothing, then `1` (both on the one line). Check it: no
  local path (`grep -c '/tmp\|/home\|exec64' "$P/exec64/pr64-body.md"`
  prints 0), no person, no model identifier, the last three lines as
  written.

  Then the main session asks the user for the push and the pull request,
  with the branch's head and the figures. **Stop here until the user
  answers.** On their word, each a command of its own:

  ```sh
  git push -u origin claude/loving-archimedes-frtf5q-64
  gh api -X POST 'repos/{owner}/{repo}/pulls' -f title='Phase 6.4: `std/regex`' -f head=claude/loving-archimedes-frtf5q-64 -f base=main -F body=@"$P/exec64/pr64-body.md" --jq '.number, .html_url, .head.sha, .draft'
  gh api 'repos/{owner}/{repo}/pulls/<n>' --jq .body > "$P/exec64/pr64-body-back.md"; diff "$P/exec64/pr64-body.md" "$P/exec64/pr64-body-back.md" > "$P/exec64/pr64-body-diff.txt"; echo "diff $?"; tail -n 3 "$P/exec64/pr64-body-back.md"
  gh api 'repos/{owner}/{repo}' --jq '.owner.login, .name'
  ```

  The push is retried with backoff on a network error (2, 4, 8, 16 s,
  four times). Expected: the pull request's number and address, the
  head's 40 hex digits (`git rev-parse HEAD`'s) and `false` (not a
  draft); `diff 0` and the body's last three lines as written. If the
  server changed the body's end, as it did on #157 (decision 37): `gh api
  -X PATCH 'repos/{owner}/{repo}/pulls/<n>' -F
  body=@"$P/exec64/pr64-body.md" --jq .number` once, the read-back and
  `diff` again, and the main session tells the user what the body ends
  with, whatever it is; no more sends. Then `subscribe_pr_activity` with
  the owner and the repository the last command printed, and the number.
  A 403 from the proxy on any of these is a denial: the main session
  tells the user and stops.
- [ ] **Step 10: CI on the pull request.** When the runs finish (the
  subscription wakes the session), the main session finds CI's run and
  the Release workflow's run for the head, and their jobs (Conventions);
  the helper (Conventions), given the runs' ids and their jobs' ids,
  writes `$P/exec64/ci-<run>.txt`. Expected (decision 35):
  - **CI: 20 jobs, all green.** Test: `2923/0/9`, `2920/0/9` and
    `2897/0/9` on Linux, macOS and Windows (#157's `2904/0/9`,
    `2901/0/9` and `2878/0/9`, each with the 19 new tests), 117 `test
    result:` lines each; the advisory `--ignored` step runs 9 tests on
    Linux (macOS's three GC tests may fail there, as on #157: advisory).
    Selfhost: 73, 71 and 67 passed, 3 ignored, `selfhost.rs` under 80,
    100 and 110 s (about 62 to 65, 81 to 85 and 79 to 83 s expected from
    #157's times; 54 to 56, 89 to 93 and 67 to 70 from `main`'s after
    it). The lines are this plan's budgets, which CI does not enforce (the
    job stays green past one): a time past its line goes to the user as
    decision 35 says, with the pull request's three times, `main`'s last
    and the local `SH`, 6.2's choice offered first (accept it, record it
    in the ledger, and look again at `main`'s run), then the
    alternatives; nothing changes in CI without the user's word. The
    bootstrap step: S1 == S2 == S3, its size recorded (9,563,840 bytes
    each on #157), N's `.ll` the same from each.
  - **Playground:** about 2,300,600 bytes raw, 2,106,000 optimised and
    708,800 gzipped, under the 5,000,000-byte limit; under Node, `depth:
    42 kinds, 15 ran right at 128, all P0002 at 129`; in Chromium, hello
    world's first compile under 2,000 ms, which the test checks, and the
    compiler's ready time, which has no limit, recorded; `84 cases, no
    throw`; 102 Runs (each as in Step 4 here).
  - **MSRV (1.78):** the workspace's check and `nova-playground`'s wasm32
    check, each with no warning; the `rust-cache` post step's error under
    cargo 1.78 recorded, not a failure, if it appears (it did on `main`'s
    run after #157).
  - **Release:** one run of the Release workflow for the head: `Build`
    for `x86_64-unknown-linux-gnu`, `x86_64-apple-darwin`,
    `aarch64-apple-darwin` and `x86_64-pc-windows-msvc`, `Package the VS
    Code extension`, `Write std's documentation site` and `Prepare the
    release`, each `success`; `Publish the release` `skipped`. Nothing is
    published and no tag is made.
  - **The first run of 6.4 on macOS and Windows:** the module is Nova over
    existing MIR, so every backend runs it; no new test reads a
    diagnostic's lines without `NO_COLOR` or assumes LF line endings
    (Review Focus 7). A failure on either system, or any other difference
    from these figures: the helper copies the failing test's output into
    the summary; the main session reports it to the user, and a fix waits
    for their word: a forward commit, test first, as in Step 8, the
    records brought up to date in the same commit. Its message first,
    then its subject set to what it fixes in place of the angle brackets'
    words, each a command of its own:

```sh
cat > "$P/exec64/msg-64-ci.txt" <<'EOF'
6.4: <what this pull request's CI showed, fixed>

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

    `sed -i '1s/<.*>/WORDS/' "$P/exec64/msg-64-ci.txt"` with the subject's
    words, which hold no `/`, `&` or backslash (`sed` would read each as
    its own), then `head -n 1 "$P/exec64/msg-64-ci.txt" | grep -c '[<>]'`,
    which prints `0` (it catches the rest: a `/` stops the `sed` and an
    `&` puts the angle brackets back, either way `1`), and `head -n 1
    "$P/exec64/msg-64-ci.txt"`, the subject as meant. Then, before the
    commit, what runs again, each with this step's labels: always
    `cargo fmt --all -- --check` and both clippy commands (Task 1, Step
    5); for a change to a crate's code, a test or std, the build and the
    whole `S` in three runs (prefix `s9`, `RUST_BACKTRACE=1`); `SH` with
    its build if it touches `selfhost/`, std or the differential
    (`selfhost.rs` and its cases); `nova fmt --check std examples
    selfhost` if it touches a `.nova` file; Step 8's record checks if it
    touches a record (`BASE66` Task 7's commit, as in Step 8, so that the
    seven records differ, as `recchk66.py` asks); and the
    mutants whose files it changes, after the commit, as in Step 8. Then
    `git add -A`, `git status --short`, `git commit -F
    "$P/exec64/msg-64-ci.txt"`, the push on the user's word, and this
    step again.

  The figures go in the ledger.
- [ ] **Step 11: The merge, on the user's word.**
  - The main session asks the user to merge, with CI's figures and
    anything past a line (a Selfhost time over its line asked as decision
    35 says, 6.2's choice first). **Stop here until the user answers.**
  - **Has `main` moved?** `git fetch origin main` (retried with backoff),
    then `git rev-parse origin/main`, which must print
    `594bed597231bb43788b184b9a35e6f94bbd09d8`, the spec commit's parent.
    If it prints another, `main` moved: stop, and the main session asks
    the user, with `git log --oneline 594bed59..origin/main`; nothing is
    merged until they answer.
  - **The merge,** each a command of its own:

    ```sh
    gh api 'repos/{owner}/{repo}/pulls/<n>' --jq '.head.sha, .state, .mergeable'
    git rev-parse HEAD
    gh api -X PUT 'repos/{owner}/{repo}/pulls/<n>/merge' -f merge_method=rebase -f sha="$(git rev-parse HEAD)" --jq '.merged, .sha'
    ```

    Expected: the head's 40 hex digits twice, `open`, `true`; then `true`
    and `main`'s new head. `.mergeable` can read `null` while GitHub
    computes it: then read it again with the first command in the next
    tool call, and again on the next event, never with a `sleep`, and
    merge only once it reads `true`. Never auto-merge. Then
    `unsubscribe_pr_activity` for the pull request.
  - **Then `main` again:** `git fetch origin main` (retried with
    backoff); `git diff --stat HEAD origin/main` prints nothing (the
    merged tree is the branch's), and `git log --format='%H %s'
    594bed59..origin/main` lists the pull request's commits (the spec's
    approval, this plan's, Tasks 1 to 8's, and the review's and CI's
    fixes if any), each with a new hash; `main`'s hashes go in the ledger.
  - **If a fetch is refused** (by a permission or safety rule, or a
    network error after the retries), read only: `gh api
    'repos/{owner}/{repo}/commits/main' --jq '.sha, .commit.tree.sha'`
    gives `main`'s head and its tree, which stand for `origin/main` in the
    checks above (before the merge, its head against `594bed59`; after
    it, its tree against `git rev-parse 'HEAD^{tree}'`). Record the
    refusal and the comparison in the ledger.

## After the merge

### Task 10: `main`'s CI, the checks on `main`, and 6.4's gate

- [ ] **Step 1: `main`'s CI.** Arm a check-in (`send_later`, about 13
  minutes, the time `main`'s run after #157 took; Conventions); when it
  fires, find `main`'s CI run for the merged head (Conventions: the runs
  of `ci.yml` with `branch=main&event=push`, the one whose `head_sha` is
  `main`'s head after Task 9, Step 11), read its `status` and
  `conclusion`, and arm another check-in if it is not `completed`. It is
  accepted by its conclusion, `success`, and its tree: `git diff --stat
  HEAD origin/main` prints nothing (the rebase changes the commits'
  hashes, not the tree), or, if the fetch was refused, the tree of `gh api
  'repos/{owner}/{repo}/commits/<its head_sha>' --jq .commit.tree.sha` is
  `git rev-parse 'HEAD^{tree}'`. The helper summarises its logs as for
  Task 9, Step 10; the figures go in the ledger, each against Task 9, Step
  10's (the same counts, the times under their lines). A push to `main`
  runs no Release workflow (it runs on a tag or a pull request), and the
  Benchmarks workflow runs, as after every merge. A Selfhost time over its
  line on `main`'s run goes to the user as decision 35 says (the lines are
  this plan's budgets, which CI does not enforce), 6.2's choice offered
  first: accept it, record it in the ledger, and look again at the next
  run; nothing changes in CI without the user's word.
- [ ] **Step 2: The checks on `main`.** On a detached `origin/main` (`git
  checkout --detach origin/main`, then back to the branch; if the fetch
  was refused, on the branch itself, whose tree Step 1 found to be
  `main`'s), each a command of its own:

  ```sh
  dfchk "Task 10 Step 2, before the build"
  cargo build --locked --workspace
  cargo test --locked --workspace --no-run
  cleantmp; dfchk "Task 10 Step 2, before the gate's tests"
  S --test run_tests --test wasm_tests --test regex_oracle --test the_same_as_nova_driver -- regex the_fixed_list > "$P/exec64/main-gate.txt" 2>&1; echo "exit $?"; grep '^test result' "$P/exec64/main-gate.txt" | awk '{p += $4; f += $6; i += $8; n += 1} END {print p, f, i, n}'
  cleantmp; NOVA_REQUIRE_CLANG=1 NOVA_CLANG=clang-18 S --test run_tests -- release_golden_suite > "$P/exec64/main-clang.txt" 2>&1; echo "exit $?"; grep '^test result' "$P/exec64/main-clang.txt"
  python3 -I "$P/exec64/cites66.py" | tail -n 1
  python3 -I "$P/exec64/stab64.py"
  git status --short
  ```

  and the first two lines of Task 9, Step 8's checks (two `redate.sh
  --check` runs). Expected: each `Finished`; `exit 0` and `19 0 0 4` (the
  seven goldens' tests and `regex_linear`'s, the eight gate entries, the
  WASM memory test, the oracle and the playground's list test); `exit 0`
  and `1 passed`; `cites: ok 23` (or Task 9, Step 8's count); `stability:
  ok ...`; nothing from `git status --short`; and `redate: ok` each. Then
  back to the branch, and `cleantmp`.
- [ ] **Step 3: The gate** (spec §12), for the user, item by item, from the
  ledger: merged by rebase on their word, CI green on the pull request and
  on `main`'s merged commit, the Release workflow's run green but for
  `publish`, which it skipped; the plan's gate (the regex goldens under
  `run`, `build`, `--release` with `clang-18` and `--target wasm` under
  Node; std's documentation tests with `regex` in `ALL` and `MODULES`;
  the oracle natively and under Node on its fixed seeds); what R1 to R12
  add (the engine in Nova, no runtime or compiler change; the oracle, one
  `Cargo.toml` edit and one `Cargo.lock` line; `import regex`, E0093 and
  the package refusal, §3.7.4's text merged; the check cost measured and
  recorded, the Selfhost job within its lines or as the user ruled; ASCII
  classes and `(?i)`; character offsets; the API as the snapshot holds
  it; the `//!` example, the goldens and the ninth example passing in
  Node and Chromium; every reserved form an error, `regex_errors` holding
  them; the replacements and the warning; the three limits documented;
  linear time stated, `regex_linear` and the WASM memory test passing);
  no new CI job, tool or rustup target; fmt, Clippy, MSRV 1.78 and the
  package gate; the differential on three systems and the bootstrap;
  ADR 0066 and §8's notes merged. Then 6.5 waits for the user's word.
