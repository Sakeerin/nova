# Phase 6.1, "the playground", Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use
superpowers:subagent-driven-development (recommended) or
superpowers:executing-plans to implement this plan task-by-task. Steps use
checkbox (`- [ ]`) syntax for tracking.

**Goal:** the master spec's Phase 6 item 5, as ADR 0062 decision 3 has it:
S0's front end and WASM backend, built for `wasm32-unknown-unknown`,
compile one source text in a browser worker, std embedded, into
diagnostics or `app.wasm` and `app.js`, and the program runs in a fresh
sandboxed iframe. The unpublished crate `crates/nova-playground` gives a
safe `compile` on every target and a C ABI on wasm32, its shadow stack
set at link time, under a `[profile.playground]` (`z`, no LTO, the user's
ruling R1); `nova-codegen-wasm` compiles on the caller's thread on wasm32,
and every `app.js` takes `init({ print })`; the page, `tools/playground/`,
is built by `build.mjs` (through binaryen's `wasm-opt` in CI) and tested by
a Node script and a Chromium script; CI gains a Playground job (20 jobs)
and a wasm32 check on Rust 1.78 in the MSRV job; ADR 0063 and five dated
notes record it. Natively nothing changes: `nova check`, `run`, `test`,
`build` and every `--help` give what they gave, and `nova build --target
wasm` gives the same `app.wasm` and an `app.js` 328 bytes longer, the
hook's. No new external crate, npm package at run time, release asset or
error code; `Cargo.lock` gains one block. After the merge, on the user's
word: `main`'s CI, the checks on `main`, and spec §12's gate; then 6.2,
if not under way, waits for the user's word.

**Architecture:**
- **The crate** (Task 1): `crates/nova-playground/` (`Cargo.toml`,
  `build.rs`, `src/lib.rs` with its unit tests, `src/abi.rs`,
  `tests/the_same_as_nova_driver.rs`), its `Cargo.lock` block,
  `[profile.playground]` in the root `Cargo.toml`, `UNPUBLISHED` four in
  `crates/nova-cli/tests/release_manifests.rs`, `ARCHITECTURE.md`'s row,
  and the fixed list's files (`tools/playground/examples.txt`,
  `tools/playground/examples/`), which the equality test reads.
- **Codegen's thread and the print hook** (Task 2):
  `crates/nova-codegen-wasm/src/lib.rs` (`cfg!(target_arch = "wasm32")`
  at the start of `compile_module`), `src/shim/core.js` and
  `src/shim/run.js` (`init({ print })`), and their test,
  `crates/nova-playground/tests/print_hook.rs`.
- **The page** (Task 3): `tools/playground/{index.html, style.css,
  page.js, compiler.js, worker.js, runner.js, build.mjs}` and the two
  scripts that test it, `tests/playground/node.mjs` (with
  `tests/playground/depth.mjs`) and `tests/browser/playground.mjs`.
- **CI** (Task 4): `.github/workflows/ci.yml`'s Playground job and the
  MSRV job's wasm32 target and check.
- **Records** (Task 5): ADR 0063 (new); `CHANGELOG.md`'s `[Unreleased]`;
  dated notes in `docs/phase-6-plan.md`, `nova-spec/00-MASTER-SPEC.md`,
  `nova-spec/14-CODEGEN.md` and `agent.md`.

**Tech Stack:**
- Rust: MSRV 1.78, edition 2021; the playground's module built by
  stable's `wasm32-unknown-unknown` target (installed locally and in CI by
  the action's `targets:` input).
- Node 22 (built-in modules only) for `build.mjs` and the Node test;
  Playwright's Chromium for the Chromium test (CI pins
  `playwright@1.56.1` and `binaryen@132.0.0`, installed in the job; the
  replay used a local Playwright 1.63.0 and no binaryen).
- **No new external crate or feature; `Cargo.lock` gains exactly the new
  member's block** (spec §3.1, decision 1).

**Spec:**
`docs/superpowers/specs/2026-11-28-phase-6-1-the-playground-design.md`,
approved by the user on 2026-11-28 as drafted (`b1c39383`), with its dated
amendment of 2026-11-28, which this plan's commit appends (decision 23).
- Read its header, §1 to §12, and the amendment, before Task 1.
- The user's decisions are decisions 1 to 12 here, the approval decision
  13, the prototype's resources decision 14, and the rulings R1 to R6
  decisions 15 to 20.

**Base:** `b1c39383` ("docs: the Phase 6.1 spec is approved"), `main`
`9142d541` ("docs: ADR 0062, Phase 6's scope, and the notes for 6.0",
#153) and the spec's commit, whose whole suite gives `2837 1 10` here (the
IPv6 test the only failure) and `selfhost.rs` 71 apart. The branch is
`claude/loving-archimedes-frtf5q-61`, from `b1c39383`, then this plan's
commit (decision 23).

**Checked on 2026-11-28 and 2026-11-29, before execution:**
- **A prototype built 6.1 whole** on a local branch from `b1c39383`, never
  merged: `e158e73a` (codegen's `cfg` and `init`'s print hook), `eeb738f1`
  (the crate, the profile, `Cargo.lock`, `UNPUBLISHED`, `ARCHITECTURE.md`,
  the fixed list's files, the host tests), `bef14145` (R1: the profile
  without LTO), `c9608031` (the page, its build), `d2304833` (the
  Playground job, the MSRV step, the Node and Chromium tests), `9da6816b`
  (ADR 0063) and `25c421c1` (the notes); then one fix of the split's,
  `6fd5963e` (decision 26): `type_error.txt` whole, and five checks the
  mutants asked for; then two after the plan's first fact-check,
  `4f977d52` (the ABI's buffers, `build.mjs`'s guards and the worker's
  `load-error`, each tested) and `15d91f3d` (ADR 0063: those checks, the
  mutants, what stays untested and what #154 ran); then two after its
  second, `0322cbe9` (the page ignoring another window's `write`, and the
  runner guard's `<!--`, each tested) and `a6cb814f` (ADR 0063: those
  checks, the 43 mutants, what stays untested, the test lines).
- **CI, measured from the prototype** (decisions 14 and 18), on draft
  #154, closed unmerged: CI run 46121925044, 20 of 20 jobs
  green; Release run 46121924978, green, Publish skipped; 1.78 checks the
  crate for wasm32 under `-D warnings` (9.59 s); `wasm-opt` with §3.4's
  flags silent, 2,104,192 bytes raw, 1,928,580 optimised, 657,316
  gzipped; Chromium 141 in CI: ready 70 ms, hello world's first compile
  82.2 ms, depth 128 0 of 84 throwing in the worker, Stop and the 10 s
  limit (10,030 ms); the Node test 2.4 s; the Playground job 2m14s; Test
  2852/0/10, 2852/0/9 and 2829/0/9 with 115 `test result:` lines;
  `selfhost.rs` 83.04, 72.14 and 79.28 s (Linux over its 80 s line, R5);
  the bootstrap's S1 == S2 == S3, 9,544,304 bytes; MSRV's cache step
  failing under cargo 1.78 (R6). `main`'s run 45958198922 at `9142d541`
  and #153's run 45954286014 (19 jobs, green) are the comparison.
- **What #154 did not run:** it ran `d2304833`, the prototype before its
  records and before every later fix. CI has never run the records (ADR
  0063 and the five notes); `type_error.txt` whole and the three tests'
  comparisons with it; the equality test's seventh case; the Node test's
  checks of the classification, of a fresh instance after an overflow, of
  `build.mjs`'s limit, of the ABI's buffers and of `build.mjs`'s two
  guards, the runner's on both of its patterns; or the Chromium test's
  HTML check, its `write` from another window and its page without the
  compiler. This pull request's run is the first to run them (decisions
  26 and 32).
- **The split** (decisions 21 to 26): `split.py` makes a local branch from
  `b1c39383`, one commit a patch, eight patches: Task 1 `bf176998`
  (tests), `a56e0f5b` (code); Task 2 `99539685`, `896112d4`; Task 3
  `bb738b81`, `96ad98ec`; Task 4 `a66efec5`; Task 5 `e46d1746`. Its last
  tree is `a6cb814f`'s (`git diff a6cb814f` prints nothing), which is
  `25c421c1`'s with the five fixes; every patch applies with plain `git apply`,
  in order, on `b1c39383`, printing nothing, each applied tree its
  commit's; no added line holds trailing whitespace, a CR or a backslash-u
  escape.
- **The replay,** each step as written here, under the process limit,
  without `NOVA_EMBED_RUNTIME`, as the Test job runs: each tests patch
  failed as its Step 2 records; each code patch passed the whole suite in
  three runs (`S`: `2850 1 10` at Task 1, `2852 1 10` from Task 2 on, the
  IPv6 test the one failure) and `selfhost.rs` apart (`SH`: 71 passed
  each time), `cargo fmt`, both clippy commands on the local stable (1.97)
  and on `+1.100.0`; from Task 1 on `PGW` and the wasm32 clippy; from Task
  3 on `build.mjs` without `--wasm-opt` and both tests; Task 4's YAML
  check failing before its patch and passing after; Task 5's checks.
  Tasks 1 and 2 were replayed once; after each fact-check's fixes changed
  Task 3's tests and Task 5's ADR, Tasks 3 to 5 were replayed again, with
  the suite and `SH` at Tasks 4 and 5 too (the same counts), twice. Task 4
  changes `ci.yml`, which one test reads, `selfhost.rs`'s
  `the_ci_step_names_every_clang_test`: Task 4 runs it alone. Task 5
  changes no file a build or a test reads (decision 30).
- **At the last commit** (Task 6): the suite with `RUST_BACKTRACE=1`
  exported, `2852 1 10` (`1306 1 8`, `2 0 0`, `1544 0 2` in 123, 2 and 197
  s, 115 result lines); `selfhost.rs` 71 passed in 193.68 s, and as the
  Selfhost job runs it (`NOVA_EMBED_RUNTIME=1`,
  `CARGO_PROFILE_DEV_OPT_LEVEL=1`) 59.74 and 57.99 s, after its builds of
  50 and 32 s; Rust 1.78's `cargo check --locked --workspace` clean in 45
  s; `Cargo.lock` one block of 16 lines since `b1c39383`, 255 packages,
  `version = 3`; and against `main`'s `nova` (built as Task 0, Step 3
  builds it, sha256
  `65fcc9a64a3e601ab4c18e6e8076bdbd250bbabe93f4acba169852aedd8f1cd6`, the
  same as a build at `9142d541`):
  `wasm: 193 builds by both, 142 built (51 failed both ways, the same), 0
  differ`, `app.wasm` byte-identical each time and `app.js` 328 bytes
  longer by the same 13 lines; `check: 2066 checks, 0 differ`; `run: 155
  programs, 0 differ`; `packages: 22 runs, 0 differ`; `help: 22 of 22
  identical`.
- **The mutants** (decision 27): 43 breakages of what 6.1 adds, at the
  last commit, in three runs of 1m48s, 3m32s and 1m39s (6m59s in all):
  39 caught, each by exactly the tests it should be, and 4 accepted, each
  with its reason; 43 of 43 as expected. Eleven of the 39 are caught only
  by checks added to the prototype after #154 (decision 26).
- **What the checks left standing,** each recorded or handed on: macOS
  and Windows, and binaryen's `wasm-opt`, run on CI only (the draft's run
  and this pull request's); CI's YAML is held by Task 4's check and the
  runs; the accepted mutants and what no test holds, each named (decision
  27: Stop during a compile, a real panic read through `panic_info`, a
  program's own error at run time, among others); a looping `std/dom`
  program in the headless shell (R3); one flaky read in `blog_tests.rs`,
  outside 6.1 (decision 29).

## Global Constraints

- **The workspace's minimum Rust stays 1.78,** edition 2021. CI's MSRV job
  runs `cargo check --locked --workspace` under `RUSTUP_TOOLCHAIN=1.78.0`
  with `RUSTFLAGS=-D warnings`, and now `cargo check --locked -p
  nova-playground --target wasm32-unknown-unknown` too, the only place
  1.78 sees `src/abi.rs`. 6.1's Rust adds `let`-`else` (1.65), format
  strings' captured identifiers (`{name}`, `{n:>5}`, 1.58),
  `Result::as_deref` (1.47), `str::strip_prefix` (1.45), `matches!`
  (1.42), `Vec::as_ptr` and `Vec::as_mut_ptr` (1.37; the slice's before
  it), `Once::new` as a `const fn` in a `static` (1.32), `crate::` paths
  (1.30), `u32::from(bool)` (1.28), `dyn Trait` (1.27), `std::fs::read`,
  `std::fs::read_to_string`, `std::fs::write`, `LocalKey::try_with` and
  `Display` for `PanicInfo` (`info.to_string()`) (1.26), `impl Trait` in
  an argument's type, slice patterns (`[cause]`, `[name, label, source,
  expected]`), default binding modes (`if let Some(Def { .. }) = def` on
  an `Option<&Def>`) and the lifetime `'_` (1.26), `Ord::max` (1.21),
  `eprintln!` (1.19), `Child::try_wait` (1.18), field init shorthand and
  `'static` elided in a `const`'s `&str` (1.17), `assert_ne!` and
  `RefCell::try_borrow_mut` (1.13), and `#[no_mangle]` in its 1.78 form,
  not `#[unsafe(no_mangle)]`: each at most 1.78. That is every std API and
  language form the diff's added Rust lines use that is newer than 1.10,
  each of the 941 added lines read (`std::panic::set_hook` is 1.10; the
  rest predate it). The new manifest inherits the workspace's keys
  (`version.workspace = true`, Cargo 1.64), and the root's profile is a
  custom one with `inherits` (1.57) and `strip` (1.59). No
  `std::sync::LazyLock` (1.80), no `Option::is_none_or` (1.82).
- **No new external crate or feature.** The new member's dependencies are
  nine workspace members (`{ workspace = true }`, the exact pins
  `release_manifests.rs` asks) and the dev-dependency `nova-driver`.
  **`Cargo.lock` gains exactly one block,** `nova-playground` 0.5.0 with
  its ten member dependencies, between `nova-parser`'s and `nova-pm`'s,
  `version = 3` kept (Task 1's tests patch carries it: `--locked` refuses a
  lock that needs a change). If a step seems to need another crate, a
  feature or another lock line, stop that task and ask the user.
- **`unsafe` only in `src/abi.rs`,** allowed there against the crate's
  `#![deny(unsafe_code)]`, for 6.6's inventory. **No `unwrap()` outside
  `#[cfg(test)]` and test files:** `expect("why")`, `unwrap_or…` or `?`.
- **Host builds select the whole workspace,** `--workspace` with `--test
  NAME` or `--lib` to narrow it, never `-p` (cargo would build and link a
  copy of every test executable for each `-p` selection, and the disk has
  no room for it). **The one exception is the wasm32 build,** `PGW`, and
  its clippy, `-p nova-playground` alone, as CI runs them: `--workspace`
  or `--all-targets` would build the dev-dependency `nova-driver` and the
  native runtime for wasm32. The clippy commands and `cargo fmt --all` are
  written as CI writes them.
- **No new rustup target or toolchain, no npm install, no network.** The
  wasm32 target is stable's, installed here; Rust 1.100.0 and 1.78.0 are
  installed. Playwright is the local one, in `/opt/node-tools`, the
  Chromium test's modules directory; binaryen is not here, so `build.mjs
  --wasm-opt` runs in CI only (the draft's run and this pull request's).
  **Tests never touch the internet:** the page is served from 127.0.0.1,
  port 0.
- **Temporary names are fixed** (spec §5), `nova-playground-test-<name>`
  under the system's temporary directory (`TMPDIR`, Conventions): the
  print hook's `print-hook` and `print-hook-none`; the equality test's
  thirteen, one per example (`hello`, `producer-consumer`, `traits`,
  `json_round_trip`, `collections`, `iterator`, `counter`, `type_error`)
  and `test-function`, `missing-module`, `lex-error`, `parse-error` and
  `std-locus`; and the Node test's `limit` and `guards`. These are every fixed
  temporary name the diff adds (`grep -n 'fresh(\|nova-playground-test\|
  tmpdir'` over its added lines); each is removed and made afresh by the
  test that uses it. No host test reads `$NOVA_HOME`.
- **Never clean `/tmp/nova-*`:** `nova test` keeps built binaries in
  `/tmp/nova-test-bin`, and other runs' directories are there.
- **A test that needs Node** passes without running when `node` is not on
  `PATH`, and fails instead under `NOVA_REQUIRE_NODE=1`, which CI sets and
  `S` sets. The print hook's two tests need Node.
- **`NOVA_EMBED_RUNTIME` and `CARGO_PROFILE_DEV_OPT_LEVEL` are set for one
  command only** (Task 6, Step 4): a change of either makes cargo
  rebuild. That step ends with `cargo build --locked --workspace` without
  them. Never build every test target at `opt-level = 1`: only
  `selfhost.rs`'s, as the Selfhost job does.
- **`RUST_BACKTRACE` is `0` in every shell here** (Conventions), and `1`
  for the commands Task 6, Steps 2 and 4 name: CI's jobs export
  `RUST_BACKTRACE=1` (5.5a's lesson), so the whole suite runs once with it.
- **The process limit.** Every test, mutant and suite runs under the cap
  of the Conventions.
- **Work in one tree.** Never build in another worktree, and never run two
  suites, or a suite and `SH`, at once: the tests' fixed directories are
  shared.
- **Keep `df -m /` above 6,451 MiB.** A checkout, a lock or a profile
  change can give a test executable a new hash, and cargo then links it
  beside the old one (in the replay, the build after the re-split had
  rewritten `nova-codegen-wasm`'s files took 913 MiB). So whenever the
  disk check (Conventions) reads under 7,168 MiB, `dedup.py` (Task 0, Step
  1) runs, between commands, never while one runs. It asks cargo which
  executables this plan's commands use: the build's three (Conventions)
  and the plan's narrower test selections (`--test release_manifests`,
  `--test print_hook`, `--test the_same_as_nova_driver`, and those three
  together), each run again with `--no-run` and `--message-format=json`,
  which after the build builds nothing new but a narrower selection's
  tests not yet built (a selection is asked once its tests exist; it
  prints how many units were built); it keeps every executable
  they name, those that share a name with it (`index`, `packages`,
  `registry`, `tuples`, the `nova` and `nova-bench-http` binaries and
  their test harnesses, and the narrower selections' tests), and removes
  every other executable in `target/debug/deps` named
  `NAME-<16 hex digits>`, each by its literal path: an older build's,
  `opt-level = 1`'s among them after Task 6, Step 4. Nothing else is
  touched; cargo relinks a removed executable if a command needs it
  again. `target/debug/incremental` may go too; never `cargo clean`. The
  Rust 1.100 clippy uses a target directory of its own,
  `$P/exec61/target-1100` (about 0.4 GB), removed after Task 5; the Rust
  1.78 check one under `/dev/shm`, removed after; the `opt-level = 1`
  build of Task 6, Step 4 adds about 0.6 GB; the suite's fixed temporary
  directories under `TMPDIR` take about 3 GB once made. The replay began
  with 9,713 MiB free and fell to 6,937 before its last removal; it
  removed duplicates after Task 0's build, in Tasks 1 and 2, and before
  Task 6's comparisons; its second replay of Tasks 3 to 5 began with 8,063
  and removed them after Task 3's build (7,148), before Task 6, Step 5
  (7,146) and after the mutants (6,888), each time with an older script
  that grouped by name alone and so also removed executables still in
  use, which cargo then relinked. Its third, with this `dedup.py`, began
  with 10,949 (the temporary directories gone), removed 2 before Task 6,
  Step 4 (7,186 to 7,315) and 4 after it (6,700, its lowest, to 7,048),
  and none after the mutants (6,908). The disk check runs before any
  build at a new opt-level, toolchain or target, and after each task's
  first build.
- **Never use the Write or Edit tool for text that holds a backslash-u
  escape,** a backslash and `u` followed by four hex digits or by a code in
  braces: they decode the escape into the character. None of 6.1's
  patches or scripts holds one. Apply the patches with `patch_block`, from
  the committed plan.
- **No patch adds a CR, a NUL or trailing whitespace,** and none ends a
  file with a blank line (`type_error.txt` ends with `nova run`'s closing
  line, decision 26), so `git apply` prints nothing.
- **Nothing writes into the repository but the patches and `redate.sh`.**
  The page is built into `$P/exec61/`; `git status --short` is empty after
  every run.
- **The records' rule** (the spec's header): every record names `main`'s
  commits only, by 8 characters; pull request numbers are allowed; no
  `proto/`, `split/` or `-ci` branch, no local or scratch path, no
  person's name or email, no model identifier. The records name
  `9142d541` and `4fe11d55`; Task 5's `recchk63.py` holds the rule.
- **Push and open the pull request on the user's word only.** No push of
  this branch is allowed yet; Task 6, Step 11 stops before any push, and
  the main session asks the user. The user's answer R4 was for the
  prototype's draft pull request #154 only. **After the push, nothing is
  amended or force-pushed without the user's word.**
- **Merge by rebase, on the user's word only,** pinned to the head
  (`expectedHeadSha`). Never enable auto-merge. Nothing is published and
  no tag is made in 6.1.
- **The main session, not a subagent, does every GitHub action.** It
  pushes with git, `git push -u origin claude/loving-archimedes-frtf5q-61`,
  retried with backoff on a network error, and fetches with git (`git
  fetch origin main`, Task 6, Step 13); everything else goes through its
  GitHub MCP tools: the pull request (`create_pull_request`,
  `update_pull_request`), the subscription, the merge, every read of CI and
  of `main`. The session has no `gh` and runs no `curl`. A push refused by
  a permission or safety rule stops the work, and the user is asked; a
  refused fetch has the one fallback Task 6, Step 13 gives. A helper agent
  that reads CI's logs is read-only and writes nothing to GitHub.
- **This machine is Linux.** macOS and Windows results come from CI; what
  differs there is reasoned from the code (Review Focus 6).

## Conventions

- **Scratch directory:** `$P` is the session's scratch directory, outside
  the repository, exported by the env file below: the plan's scripts read
  it from the environment.
- **The executor's directory:** `$P/exec61/`. Every script this plan
  writes, every commit's message, every output and every log goes there:
  the page builds (`page-*`), the mutants' `mut/`, the comparisons'
  directories, the temporary files' `tmp/`, the disk checks'
  `logs/df.log`. Three things are kept outside it: the ledger,
  `$P/ledger-61.md`; the env file, `$P/env61-exec.sh`; and main's `nova`,
  `$P/nova-base-61/nova` (Task 0). `$P/plan61/` holds the replay's own
  scripts and evidence, which this plan cites: nothing here writes into it.
- **The ledger:** `$P/ledger-61.md`. Every ruling made while executing goes
  there, with its cost if wrong; so do each task's figures, and each of the
  user's words in Task 6 and Task 7, in their words.
- **The env file:** `$P/env61-exec.sh`, sourced at the start of every tool
  call (`source "$P/env61-exec.sh"`): each tool call is a fresh shell. Its
  text, with `P` the scratch directory's path:

  ```sh
  # Phase 6.1 execution shell setup: the plan's Conventions (root, cgroup v1), with PLAN the committed plan.
  P=/path/to/the/scratch/directory; export P; cd /path/to/the/repository
  CG=/sys/fs/cgroup/pids/nova-limit; mkdir -p "$CG" && echo 600 > "$CG/pids.max" && echo $$ > "$CG/cgroup.procs"
  grep -q nova-limit /proc/self/cgroup || { echo "NOT IN nova-limit: stop"; return 1 2>/dev/null || exit 1; }
  mkdir -p "$P/exec61/logs" "$P/exec61/tmp" "$P/exec61/home"
  export CARGO_INCREMENTAL=0 NO_COLOR=1 RUST_BACKTRACE=0 NOVA_HOME="$P/exec61/home"
  export PYTHONUTF8=1 GIT_PAGER=cat TMPDIR="$P/exec61/tmp"
  unset NOVA_RUNTIME_LIB NOVA_REQUIRE_NODE NOVA_REQUIRE_CLANG NOVA_CLANG NOVA_EMBED_RUNTIME CARGO_PROFILE_DEV_OPT_LEVEL RUSTFLAGS
  PLAN=docs/superpowers/plans/2026-11-28-phase-6-1-the-playground.md
  SH() { cargo test --locked --workspace --test selfhost -- "$@"; }
  S() { NOVA_REQUIRE_NODE=1 cargo test --locked --workspace --no-fail-fast "$@"; }
  PGW() { cargo build --locked -p nova-playground --profile playground --target wasm32-unknown-unknown "$@"; }
  block() {
    awk -v name="$1" '
      $0 == "<!-- patch " name " -->" { grab = 1; next }
      grab && /^````diff$/ { inside = 1; next }
      inside && /^````$/ { exit }
      inside { print }
    ' "$PLAN" > "$P/exec61/$1.patch"
  }
  patch_block() {
    block "$1" && git apply --check "$P/exec61/$1.patch" && git apply "$P/exec61/$1.patch"
  }
  ```

  So `S` runs the whole suite without `selfhost.rs`, as the Test job runs
  it; `SH` runs `selfhost.rs`, as the Selfhost job does; `PGW` builds the
  playground's module, as the Playground job does, to
  `target/wasm32-unknown-unknown/playground/nova_playground.wasm`; and
  `patch_block NAME` writes a block of this plan to `$P/exec61/NAME.patch`
  and applies it with plain `git apply`. `TMPDIR` keeps every temporary
  file, the tests' fixed directories among them, under `$P/exec61/`
  (5.6c's rulings R1.1 and R2.1); `NOVA_HOME` keeps a run by hand off
  `~/.nova`.
- **The process limit.** The env file joins the pids control group
  `nova-limit` (root, cgroup v1, as the replay ran) capped at 600 tasks,
  threads as well as processes, and stops if the shell is not in it. The
  5.6a plan's Conventions
  (`docs/superpowers/plans/2026-11-22-phase-5-6a-the-bootstrap-gate.md`)
  give the forms for cgroup v2 and for a user other than root. 600 was
  ample for the replay's suites, builds, browsers and mutants on 4 CPUs.
- **The disk check,** logged, its `echo` naming the task, the step and
  what comes next:

  ```sh
  { echo "Task 6 Step 4, before the opt-level 1 build"; df -m / | tail -1; } >> "$P/exec61/logs/df.log"
  tail -n 1 "$P/exec61/logs/df.log"    # its fourth field: the MiB free, at least 6,451
  ```

  Under 7,168 MiB, `python3 "$P/exec61/dedup.py"` (Task 0, Step 1), then
  the check again. Under 6,451 MiB after it, stop and ask the user.

- **Commits.** Each task's message is written to `$P/exec61/msg-61-<task>.txt`
  by its here-document: the subject the task names, a blank line, and these
  two trailer lines, exactly:

  ```
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
  ```

  Then `git add -A`; `git status --short` lists only the task's files; and
  `git commit -F "$P/exec61/msg-61-<task>.txt"`. A task with a tests patch
  and a code patch makes one commit, after both. Every commit of this plan
  ends with those two lines: the plan's own, each task's and the review's
  fixes (Task 6, Step 10). The pull request's body ends as Task 6, Step 11
  gives it. No model ID (a `claude-…` model name) goes in any artifact: no
  commit, file, pull request, comment or ledger line names one.
- **Timeouts, and nothing in the background.**
  - **A tool's timeout is in milliseconds:** at least the command's stated
    time plus half again, never under 120000 (120 s) and at most 600000
    (600 s). A command whose stated time, with half again, passes 600 s is
    split into runs that each fit.
  - Run every command in the foreground: never with `&`, `nohup` or a
    tool's background mode. The Chromium test starts its own local server
    inside its one foreground process, and closes it. A block of several
    commands runs one command at a time. Long runs write their output to a
    log under `$P/exec61/`, read after.
  - If a command is killed by its timeout, or the shell restarts, restore
    what it left: after a killed mutant run, `git checkout -- <file>` of
    the mutant's file (the one `git status --short` shows; `mutants.py`
    names each mutant's file), then `git status --short` must print
    nothing before anything goes on.
- **`S` in three runs,** everywhere, as the replay ran it:

  ```sh
  S --lib --bins > "$P/exec61/s-a.txt" 2>&1                       # the libraries' and binaries' tests
  S --doc > "$P/exec61/s-b.txt" 2>&1                              # the doc tests
  S --test '[!s]*' --test 's[!e]*' > "$P/exec61/s-c.txt" 2>&1     # every integration test but selfhost.rs
  cat "$P/exec61/s-a.txt" "$P/exec61/s-b.txt" "$P/exec61/s-c.txt" | grep '^test result' | awk '{p += $4; f += $6; i += $8; n += 1} END {print p, f, i, n}'
  grep -c 'Running tests/selfhost.rs' "$P/exec61/s-c.txt"          # 0
  ```

  The last line but one prints the passed, failed and ignored tests and the
  `test result:` lines. From Task 2 on they gave `1306 1 8` in 121 to 163
  s, `2 0 0` in 2 s and `1544 0 2` in 192 to 248 s: `2852 1 10`, 115
  lines; the one failure is
  `net::tests::an_ipv6_connect_parks_on_its_first_poll_and_then_establishes`
  (this machine has no IPv6). A difference from an Expected is recorded in
  the ledger; a test failing that passes when run again alone is recorded
  as such (decision 29).
- **The build.** Each "Run" step starts with `cargo build --locked
  --workspace`, which ends with `Finished`, then `cargo test --locked
  --workspace --no-run` and, before `SH`, `cargo test --locked --workspace
  --test selfhost --no-run`, each a command of its own, so that no run holds
  a build. From Task 1 on, each switch between `cargo build` and `cargo
  test` relinks `nova-playground`'s library (and `cargo test` its two
  tests with it) in about a second, `Compiling nova-playground` printed
  though nothing changed: not a fault.
- **The patches.** Each task's code is in patch blocks below, each marked
  `<!-- patch NAME -->` and fenced with four backticks. They are the split's
  commits, so apply them; do not retype them: `patch_block NAME`, which
  prints nothing. The non-ASCII characters the patches add are `§` (all
  but Task 2's code), `…` (Task 1's, Task 3's and Task 5's code), `┌`,
  `─` and `│` (Task 1's tests: a diagnostic's frame), `—` (Task 5), and
  the Thai of the user's decisions (Task 5). A block that does not apply
  means the tree differs from the plan's: stop, and record why in the
  ledger.
- **The scripts.** Every script, and every commit's message, is written by
  a here-document at column 0, each in its own fenced block, into
  `$P/exec61/`: copy each block out by script, its line range checked at
  both ends (5.6b's ruling R1.1), or run it as it stands; never retype it.
- **Each task** but Tasks 4 and 5 is test first: its tests' patch, their
  run and the expected failure, then its code's patch, its run and the
  expected pass. Task 4's test is a script (its YAML check), Task 5's
  patch is the records. Each task then runs its checks:
  - `cargo fmt --all -- --check`, which prints nothing;
  - `cargo clippy --locked --all-targets --all-features -- -D warnings`
    and `cargo clippy --locked --all-features --test selfhost -- -D
    warnings`, as CI runs them, each ending with `Finished` and no warning;
  - both again on CI's stable, Rust 1.100 (CI runs 1.100.1; 1.100.0 is
    installed), in a target directory of their own:
    `CARGO_TARGET_DIR="$P/exec61/target-1100" cargo +1.100.0 clippy …`
    with each command's arguments;
  - from Task 1 on, `PGW` and `cargo clippy --locked -p nova-playground
    --target wasm32-unknown-unknown -- -D warnings`, each ending with
    `Finished` and no warning;
  - from Task 3 on, the page and both tests (Task 3, Step 4).

  A difference from an `Expected:` is fixed in the smallest way and
  recorded in the ledger as a ruling, with its cost if wrong. After Task 5,
  `rm -rf "$P/exec61/target-1100"`.
- **CI's runs: waiting for them and reading them** (Task 6, Step 12; Task
  7). The main session never waits with a foreground `sleep`.
  - **Waiting.** For the pull request, the main session subscribes to its
    activity (`subscribe_pr_activity`) once it is open, and CI's results
    wake the session. For `main`'s run after the merge, it arms one
    scheduled check-in in this session (`send_later`) for about the run's
    time (#154's took 12 min, `main`'s at `9142d541` about the same),
    reads the run with `actions_get` (`method: get_workflow_run`) when it
    fires, and arms another if its `status` is not `completed`; or the
    user says when it is done.
  - **Finding the runs and their jobs.** A run's id comes from
    `actions_list` with `method: list_workflow_runs`, `resource_id` the
    workflow's file (`ci.yml` for CI, `release.yml` for Release) and
    `workflow_runs_filter` `{branch, event}`: for the pull request the
    branch `claude/loving-archimedes-frtf5q-61` and `pull_request`, for
    `main` after the merge `main` and `push`; of the runs it lists, the
    one whose `head_sha` is the head's full 40 hex digits (`git rev-parse
    HEAD`, or `main`'s merged head), the newest if there are more. Its
    jobs, each with its id, name and conclusion, come from `actions_list`
    with `method: list_workflow_jobs` and `resource_id` the run's id
    (`perPage` 100, so one page holds the 20); `actions_get` with `method:
    get_workflow_run` and the run's id gives its `status` and
    `conclusion`.
  - **Reading the logs.** The main session does not pull whole job logs
    into its own context. A read-only helper agent, given the run's id and
    its jobs' ids (above), fetches each job log a check needs with
    `get_job_logs` (`job_id` the job's id, `return_content: true`,
    `tail_lines` 5000), into `$P/exec61/ci/`. The tool returns at most a log's last
    5,000 lines: on #154 the three Test logs (5,544, 5,444 and 5,365
    lines) came back without their first 544, 444 and 365 (the set-up, the
    checkout, the toolchain, the cache and most of the build), and every
    step from `cargo test` on, its `test result:` lines with it, was whole;
    every other log was shorter and came back whole. The helper writes a
    summary, `$P/exec61/ci-<run>.txt`, `<run>` the run's id: each log's
    length and whether it was cut; each job's conclusion, the `test
    result:` counts summed for each Test job, the Selfhost job's `finished
    in` lines, the bootstrap's lines, the Playground job's printed
    figures, the MSRV job's wasm32 step and its cache step's warning, and
    the step lines Task 6, Step 12's Expected names; and each figure a cut
    log lost, named as lost. It writes nothing to GitHub. A check that
    reads a log is made against that summary.

## Review Focus

The inputs most likely to bite, most likely first. Each has its check in
the task that owns it:

1. **The copy drifting from `nova-driver`** (spec §3.1, risk 3): the
   front end is copied, not shared. → the equality test, seven cases
   against `build_program_wasm` and `analyze` (Task 1); mutants C1 to C7,
   U1, L1 and L2; the review reads each copy against its original.
2. **The page's sandbox and network** (spec §3.6, risk 4): the frame's
   opaque origin, its policy, `connect-src 'none'`, output as text. → the
   Chromium test (Task 3); mutants G1, G2 and G6, and G3 accepted
   (ADR 0063's); the review reads both policies.
3. **Headroom: the stack and the long bodies** (spec §3.3, §3.7, risk 1).
   → the Node test (memory over 4 MiB, the depth cases, 10,000 `if`s, a
   fresh instance after), the Chromium test (the depth cases in the
   worker); mutants B1, B3, K1 to K3; CI's Chromium worker on this pull
   request (Task 6, Step 12).
4. **The ABI and the classification:** nine words, status codes, the
   buffers kept until the next compile, a panic read without a call. →
   the Node test; mutants A1 to A3, C8, K2; a real panic is in no test
   (decision 27).
5. **Natively nothing changes** (spec §3.2, §3.5): the `cfg!` constant and
   the hook's null path. → the suite, the WASM suite unchanged, the print
   hook's second test, Task 6's comparisons against `main`'s `nova`;
   mutants X1, P1 to P5.
6. **macOS, Windows and binaryen, which run only on CI** (Global
   Constraints). → the draft's run, this pull request's (Task 6, Step 12):
   the host tests on three systems, `wasm-opt`'s flags, mutant B2's reason
   (Linux's linker takes `-z stack-size`; macOS's would refuse it, so no
   host must see the argument).
7. **The records** (spec §8): `main`'s commits only, citations that
   resolve, the commit's day in its five places. → Task 5's `cites63.py`,
   `recchk63.py` and `redate.sh --check`; the review.
8. **CI green with the Expected counts,** Linux's `selfhost.rs` near its
   80 s line (83.04 s on #154): → Task 6, Step 12; over a line goes to the
   user with the merge question (R5).
9. **The merge, and 6.1's gate, each on the user's word:** → Task 6,
   Steps 11 to 13, and Task 7.

## Decisions

The user's first (1 to 20), quoted as given: each option's name in Thai
ends "(แนะนำ)", "recommended"; the text after it says what was chosen. Then
the plan's (21 to 37), each departure from the spec marked **(differs)**.

1. **B1** (2026-11-28), "crate ใหม่ ไม่ publish (แนะนำ)": `crates/nova-playground`,
   `publish = false`, its `Cargo.lock` block by the user's word,
   `UNPUBLISHED` three to four, a host test against `build_program_wasm`
   (Task 1).
2. **B2,** "Playground job + MSRV 1.78 (แนะนำ)": the target in a new job and
   in the MSRV job, checking the crate for wasm32 on 1.78 (Task 4).
3. **B3,** "job ใหม่ "Playground" (แนะนำ)": 20 CI jobs (Task 4).
4. **B4,** "[profile.playground] z+LTO (แนะนำ)": inheriting release, `z`,
   LTO, one codegen unit, `strip`; opt-level 3 with LTO if the worker's
   stack proves thin, the user told. R1 (decision 15) removed LTO, and the
   fallback's with it: opt-level 3 without LTO.
5. **B5,** "ใน iframe + ตัวอย่าง dom 1 ตัว (แนะนำ)": a fresh sandboxed iframe per
   Run (`allow-scripts`, opaque origin, `srcdoc`, CSP); console output to
   the pane, `std/dom` drawn in the iframe; Stop and the limit remove it
   (Task 3).
6. **B6,** "<textarea> ไม่มี dependency (แนะนำ)": no npm package (Task 3).
7. **B7,** "ไม่มี (แนะนำ)": no share links (Task 3).
8. **B8,** "ชุดเล็ก ~6 ตัว (แนะนำ)": hello world, producer-consumer, traits,
   json_round_trip, collections, iterator, the counter (dom), type_error
   (Task 1's fixed list).
9. **B9,** "ใน worker (แนะนำ)": the compiler in a worker (Task 3).
10. **B10,** "ปิด (CSP connect-src 'none') (แนะนำ)": no network for programs
    (Task 3).
11. **B11,** "ไม่ใส่ (แนะนำ)": a CI artifact only; `release.yml` unchanged
    (Task 4).
12. **B12,** "assert ใน CI (แนะนำ)": the job fails at 5 MB gzipped, at 2 s
    for hello world, or on a trap at depth 128, and prints the figures
    (Tasks 3 and 4).
13. **The spec,** "อนุมัติตามร่าง (แนะนำ)": approved as drafted (`b1c39383`,
    its status line alone changed).
14. **The prototype's resources,** "ให้ draft PR หาคำตอบ (แนะนำ)": no local
    1.78 wasm32 target and no local binaryen; the draft pull request
    measured 1.78 on wasm32, `wasm-opt` and Chromium on CI (decision 18).
15. **R1,** "ใช้ z ไม่มี LTO (แนะนำ)": cargo drops LTO for a crate whose types
    include `rlib`, so `[profile.playground]` has no `lto`, its comment
    says why, the crate keeps both types, and B4's fallback is opt-level 3
    without LTO (amendment item 1).
16. **R2,** "ใช้ classic worker (แนะนำ)": console programs in a classic `blob:`
    worker that imports `app.js`, since Chromium refuses a module worker
    from `blob:` in an opaque origin (amendment item 2).
17. **R3,** "ยอมรับ + บันทึก (แนะนำ)": a looping `std/dom` program freezes the
    tab in the headless shell, where the frame runs on the page's thread;
    recorded in ADR 0063 §13, no test of it (amendment item 3).
18. **R4,** "อนุญาต push […] + draft PR (แนะนำ)" (the elided word names the
    measurement branch): the prototype's push and draft #154, measurement
    only, closed unmerged (amendment item 4). It does not cover this
    branch.
19. **R5,** "บันทึก ดูอีกทีใน PR จริง (แนะนำ)": Linux's `selfhost.rs` at 83.04 s
    on #154, over its 80 s line, recorded as the runner's; if this pull
    request's run is over a line again, the user is asked with the merge
    question (Task 6, Step 12; amendment item 5).
20. **R6,** "บันทึกไว้ แก้ทีหลัง (แนะนำ)": the MSRV job's `rust-cache` post step
    fails under cargo 1.78 (`assert_cmd` 2.2.1's manifest, `edition2024`)
    and saves a tiny cache; recorded in ADR 0063 §14, not fixed in 6.1, a
    warning in that step not a failure (Task 6, Step 12; amendment item 6).
21. **The cut, five tasks, one commit each, with §7's subjects** **(differs)**
    (spec §7 orders 3, 4, 5, 6, 7, 8: the review's fixes, 7, before the
    records, 8): Task 1, the crate (§7's 4); Task 2, codegen's thread and
    the print hook (§7's 3); Task 3, the page and its two tests (§7's 5,
    with 6's tests), its subject `playground: the page, its build, and the
    Node and Chromium tests`, since the fixed list is Task 1's (decision
    22); Task 4, CI (6); Task 5, the records (8); then the review's fixes
    (7), Task 6, Step 10, after the records **(differs)**: the review reads
    the records with the code, so its fixes come last, and a fix that
    changes what ADR 0063 or a note says, or moves a line the ADR cites,
    updates them in the same commit, the records' checks run again
    (decision 33). The print
    hook's only test, `print_hook.rs`, calls the crate's `compile`, so the
    crate comes first and Task 2 is test first; the tests of the page come
    with the page, so each fails before its code (decision 25). The split
    holds each task's tests and code apart, eight commits.
22. **Task 1's tests patch** carries what the tests need to compile and
    run: the crate's manifest and its lock block, `src/lib.rs`'s doc
    comment, `#![deny(unsafe_code)]` and unit tests alone, the equality
    test, the fixed list's files, and `release_manifests.rs`'s four. Its
    failure is the compiler's: the unit tests find no `compile` or
    `Outcome` (E0425, E0433), the equality test no
    `nova_playground::{compile, Outcome, FILE_NAME}` (E0432).
    `release_manifests.rs` passes there already: its four needs only the
    manifest, which the tests need (with the manifest and the old three it
    fails, as the prototype saw). **The fixed list moves from §7's commit 5
    to Task 1 (differs):** the equality test reads `examples.txt` and
    `type_error.txt`.
23. **The plan's commit** (§7's 2): this file, at the path `PLAN` names,
    and the spec's dated amendment of 2026-11-28 appended to the spec,
    `Plan Phase 6.1: the playground, and the spec's dated amendment`. The
    branch is `b1c39383` and that commit; the executor's directory
    `$P/exec61/`, the ledger `$P/ledger-61.md`, the env file
    `$P/env61-exec.sh`.
24. **Task 2's test is the print hook's** **(differs)** (§7 puts
    `print_hook.rs` in the crate's commit): before the shim's change Node's
    standard output gets `ab\nd` and the hook nothing; the second test,
    `node app.js` without a hook, passes before and after. The `cfg`'s
    wasm32 path has no host test: natively `cfg!` is `false` and the
    backend's tests and the WASM suite hold it unchanged; on wasm32 every
    compile of Task 3's two tests runs it, and mutant X1 shows the Node
    test failing without it ("internal ... starting the compiling
    thread", as the prototype's first wasm32 build did).
25. **Task 3's tests first, on an empty page directory** **(differs)** (§7
    puts them in commit 6, after the page): before the page exists there
    is no `build.mjs` to build one, so each test runs against an empty
    directory and fails at load: `node.mjs` cannot import `compiler.js`
    (`ERR_MODULE_NOT_FOUND`), `playground.mjs` cannot read
    `examples.json` (`ENOENT`). After the code patch both pass on the
    page `build.mjs` makes without `--wasm-opt`. Task 4 is CI alone, its
    test a script, `yamlcheck.py`, that fails before the patch and passes
    after (decision 27).
26. **The fixes to the prototype,** the split's `6fd5963e` on `25c421c1`,
    then `4f977d52` and `15d91f3d`, then `0322cbe9` and `a6cb814f`
    **(differs)** (spec §5's tests,
    extended): in the first, (a) `type_error.txt` is
    `nova run`'s standard error whole, its closing line with it, so the
    file no longer ends with the diagnostics' blank line, which `git apply`
    reported; the three tests compare the diagnostics with the file less
    that line; (b) five checks for mutants the prototype's tests let
    pass: the equality test's seventh (a diagnostic in std,
    `<std/strings>`), and in the Node test the classification itself, a
    fresh instance after an overflow and `build.mjs`'s limit on 5,000,000
    random bytes; in the Chromium test, output written as text. ADR 0063
    §8, §9, §11, §12 and §15 say so. Then two after the plan's first
    fact-check: (c) `4f977d52`: the Node test checks the ABI's promise that
    `compile`'s buffers live until the next compile (hello world through
    the ABI's own calls, 64 buffers of 64 KiB allocated and filled,
    `app.wasm` read again through the nine words, unchanged: mutant A3,
    first accepted as unreachable, fails it), and `build.mjs`'s two guards,
    each on a copy of the page's files in `nova-playground-test-guards`
    (mutants J4 and J5); the Chromium test serves the page again with bytes
    that are not a module for its compiler and sees the worker's
    `load-error` in the status line, Run off (W1); `node.mjs`'s header says
    what it reads and writes; (d) `15d91f3d`: ADR 0063 §9, §11 and §12
    record those checks, the mutants, what stays untested and what #154
    ran. Then two after its second: (e) `0322cbe9`: the Chromium test
    posts a `write` from the page's own window while a loop runs and sees
    the pane stay empty, since the page counts only its frame's messages
    (mutant G8, first accepted as unreachable, fails it), and the Node
    test feeds the runner guard its other pattern, `<!--` (mutant J6),
    each guard's failure naming what it changed; (f) `a6cb814f`: ADR 0063
    §9, §11 and §12 record those, the 43 mutants, what stays untested and
    the test lines, `lib.rs`'s unit tests counted. The pull request's
    counts are one more each than #154's, and its Chromium test makes 99
    Runs. **CI has run none of (a) to (f), nor the records:** #154 ran
    `d2304833`, the prototype before them all; this pull request's run is
    the first (decision 32).
27. **The mutants** (Task 6, Step 8): 43, each one text replaced once in
    one file, run one at a time by `mutrun.py` at the last commit, each
    running only the tests it should trip and a guard: the crate's 23 host
    tests (unit 6, equality 7, hook 2, manifests 8) for the copy, the
    page's rule and the manifests; the print hook's two for the shim; `PGW`,
    `build.mjs` and the Node test for the ABI, `build.rs`, the `cfg` and a
    limit's count; `build.mjs` (from the last commit's module) and the
    Node or Chromium test, or both, for the page's files. 39 are caught by
    exactly the expected tests; 4 are accepted: C5 (`keep_the_entry_main`
    not called: no std module defines `main` and a loose program imports
    no file, so nothing is renamed: equivalent here), B2 (`build.rs`'s
    argument on every target: Linux's linker takes `-z stack-size`; macOS's
    would refuse it, CI's to see), G3 (`connect-src 'none'` removed: the
    frame's `default-src 'none'` still refuses `fetch`, ADR 0063's
    accepted one), G7 (the 30 s compile limit: a test would need a compile
    past 30 s; checked once on a copy at 400 ms, ADR 0063 §9; serving
    `page.js` with a lower limit, as the Chromium test serves a broken
    module (W1), could hold it, and is not done). A3 (`app.wasm`'s buffer
    freed before the next compile), accepted in the first draft because
    `compiler.js` copies each buffer at once, is caught since decision
    26's (c) by the Node test, which calls the ABI itself, as a caller
    may; so are J4, J5 and W1, mutants of checks no test held before (c);
    and G8 (the page's check of a message's window), accepted in the
    earlier drafts as unreachable, and J6 (the runner guard's `<!--`),
    since (e). **What no test holds,** each named in ADR 0063 §9: the 30 s
    compile limit (G7); Stop during a compile (checked once on the 400 ms
    copy); a real panic, its message read through `panic_info` after the
    trap and shown as internal (no program is known to make the compiler
    panic; `tooLong` is tested on made errors); a program's own error at
    run time (the runner's `error` message, "The program could not run."),
    and the runner's worker failing to start; the worker failing to start,
    and the page failing to start; `build.mjs`'s usage check, its check
    that each line of `examples.txt` has four fields, and its making the
    runner's CRLF line ends LF (a Windows checkout's; the job runs on
    Linux); the worker's check of the module's HTTP status (the broken
    module is served with 200); `page.js`'s check that a message is an
    object, and its ignoring a replaced worker's messages; the runner's
    check that the message it takes is the page's; the page's own policy
    made looser (`index.html`; the tests run under it, none tries what it
    refuses); `build.mjs --wasm-opt`, and `build.rs` on macOS and Windows,
    which run in CI only. Each check of that list from `build.mjs`'s usage
    check on (nine) was broken once in the replay, outside the 43, and
    both tests still passed (`$P/plan61/fix2/explore/`). **CI's YAML
    cannot be mutated locally:** its job's steps
    and the MSRV step are held by `yamlcheck.py` (Task 4), the draft's run
    and this pull request's (Task 6, Step 12).
28. **The records' day:** ADR 0063's Status and the four dated notes
    (plan, master spec, 14-CODEGEN, `agent.md`) carry the commit's day;
    `redate.sh` (Task 5) finds each by its words and rewrites it, leaving
    every history date as written (the user's decisions and the
    measurements of 2026-11-28, the spike's 2026-11-26), with `--check`.
    The CHANGELOG's `### Added` carries no day, as spec §8 drafts it and as
    0.5.0's (Phase 5's) `### Added` is written; the dated lines above each,
    6.0's "**Recorded 2026-11-27 …**" and Phase 5's of 2026-11-26, are
    notes, not entries. **The review's fixes do not re-date the records**
    (6.0's decision 24 re-dated its records commit because its fixes were
    folded into it; here they are a commit of their own, after the
    records): the records keep Task 5's day, and Task 6, Step 10 reads
    that day from ADR 0063's Status ("Accepted (DAY). Branch"), as 6.0's
    `D` was read, and checks against it, never against the clock, so the
    check holds on any later day.
29. **A flaky read outside 6.1:** once in the replay (Task 1's code, the
    third run), `blog_tests.rs`'s `a_comment_needs_its_sessions_csrf_token`
    failed, "reading failed (Interrupted system call (os error 4))": its
    reader treats an interrupted `read` as an error. It passed alone and in
    every other run. If it recurs, run `S --test blog_tests` alone, record
    both runs in the ledger, and go on; it is not 6.1's to fix (amendment
    item 18).
30. **What runs where.** Each of Tasks 1 to 3: the suite in three runs,
    `SH`, fmt and both clippy commands on two toolchains. Task 4 changes
    `ci.yml`, which no build reads and one test does, `selfhost.rs`'s
    `the_ci_step_names_every_clang_test`: Task 4 runs that test alone, with
    fmt and both clippy commands (Step 5). Task 5 changes no file a build
    or a test reads. So their suite is Task 3's, run once more at the last
    commit with `RUST_BACKTRACE=1` exported (Task 6, Step 2); there too
    `SH` without and with the Selfhost job's settings (Step 4), Rust 1.78
    (Step 5), the lock (Step 5) and the comparisons (Steps 6 and 7). The
    replay ran the suite and `SH` at Tasks 4 and 5 as well: the same
    counts.
31. **The comparisons against `main`'s `nova`** (Task 6, Steps 6 and 7):
    main's `nova`, built at this plan's commit in Task 0 (its tree is
    `9142d541`'s but for the spec and this plan; the replay built it so,
    as Task 0, Step 3 does, and at `9142d541`: the same sha256), against
    the tree's: `wasmcmp.sh` (`nova build --target wasm`
    on tests/wasm, tests/runtime and the examples), `checkcmp.sh` (`nova
    check` on every `.nova` file the base tracks, in two halves),
    `runcmp.sh` (`nova run` on tests/runtime's 155 programs with a
    `.stdout`), `pkgcmp.sh` (`nova test` and `nova build` on the 11
    packages outside `crates/`) and `helpcmp.sh` (every `--help`), 5.5a's
    scripts where they existed.
32. **CI's Expected for this pull request** (Task 6, Step 12): #154's
    figures, with decision 26's. #154 ran `d2304833`, before the records
    and decision 26's fixes, so this run is the first to run the records,
    `type_error.txt` whole and the comparisons with it, the equality
    test's seventh case, the Node test's checks of the classification, of
    a fresh instance, of `build.mjs`'s limit and guards (the runner's on
    both of its patterns) and of the ABI's buffers, and the Chromium
    test's HTML check, its `write` from another window and its page
    without its compiler: a failure there is new, not one #154 passed. 20 jobs;
    Test `2853/0/10`, `2853/0/9`, `2830/0/9` with 115 `test result:` lines; Selfhost 71, 69 and 65
    passed under 80, 100 and 110 s (R5 past a line); the bootstrap step's
    S1 == S2 == S3; the Playground job's figures within ADR 0062's limits;
    the MSRV job's wasm32 step; a Release run, green, Publish skipped
    (`release.yml`'s paths name `Cargo.toml` and `Cargo.lock`); MSRV's
    cache warning recorded, not a failure (R6).
33. **The review** (spec §7's commit 7): one fresh read-only review of the
    branch against the spec, its amendment and this plan, then one fix
    pass, committed as `6.1: the review's fixes` before any push; if the
    review asks for nothing, no commit. Its findings and what was done go
    in the ledger. The fixes come after the records (decision 21), so after
    any fix `cites63.py`, `recchk63.py` (with `BASE63` Task 4's commit, and
    the fix commit's message, written first) and `redate.sh --check` with
    Task 5's day, read from ADR 0063's Status (decision 28), run again;
    ADR 0063 and the notes are updated in
    the fix commit when a fix changes what they say or moves a line they
    cite; and the pull request's body takes its figures (the suite,
    `selfhost.rs`'s times, the mutants' counts) from the last runs (Task 6,
    Steps 10 and 11).
34. **The pull request,** "Phase 6.1: the playground", on the user's word:
    the template's headings, ticking only what has run, no local path, no
    person, no model identifier, ending with the two lines Task 6, Step 11
    gives. After the push nothing is amended or force-pushed without the
    user's word.
35. **The merge** by rebase, on the user's word, pinned to the head with
    `expectedHeadSha`, the head's full 40 hex digits, after `main` is
    fetched and found at `9142d541`, the branch's base (6.0's ruling R8:
    if `main` moved, stop and ask the user); then Task 7: `main`'s CI
    accepted by its conclusion and its tree (the merged tree is the
    branch's), the checks on `main`, and spec §12's gate, each for the
    user.
36. **The prototype's records stay its own:** ADR 0063 holds #154's
    figures as measured; this pull request's own run decides the gate
    (spec §12), and Task 7 records it in the ledger, not in the records.
37. **Where the spec proved wrong or open,** each in the amendment: LTO
    with `rlib` (item 1), the module worker (2), the headless shell's
    thread (3), the `connect-src 'none'` mutant (8), the figures and the
    line count (9), `type_error.txt` (11), the cut (16).

### Task 0: The baseline

**Files:** none in the repository. `$P/env61-exec.sh`, `$P/exec61/`,
`$P/ledger-61.md`, `$P/nova-base-61/nova`.

- [ ] **Step 1: The env file, and the disk's script.** Write
  `$P/env61-exec.sh` with the Conventions' text, `P` and the repository's
  path filled in; `bash -n` it; then, in every tool call from here on,
  `source "$P/env61-exec.sh"` first. It prints nothing; `grep nova-limit
  /proc/self/cgroup` prints `N:pids:/nova-limit`. Then `dedup.py`, which
  the disk check calls for under 7,168 MiB (Global Constraints):

```sh
cat > "$P/exec61/dedup.py" <<'NOVA_61_EOF'
#!/usr/bin/env python3
"""dedup.py [--dry-run]: the disk's script (Global Constraints), run from
the repository's root after the build (Conventions), between commands,
never while one runs. It asks cargo which executables this plan's
commands use, by running each again with `--no-run` (for a test) and
`--message-format=json`: the build's three, `cargo test --locked
--workspace --no-run`, the same with `--test selfhost` and `cargo build
--locked --workspace` (run last, so that target/debug's binaries are its
own after, as after the build); and the plan's narrower selections,
whose features differ, so their executables' hashes do: `--test
release_manifests` (Task 1, Step 2), `--test print_hook` (Task 2, Step
2, and the hook's mutants), `--test the_same_as_nova_driver` (the list's
and bhost's mutants) and those three together (Task 7, Step 2), each only
once its tests exist. Each names every executable it would run: a
test's in target/debug/deps, a binary's as its copy in target/debug, a
hard link to its file in target/debug/deps. After the build they build
nothing new but `nova-playground`'s library and the tests on it, which
`cargo build` and `cargo test` each relink in about a second (it prints
how many units were built on the way); one not built yet they build.
Then, in target/debug/deps, it removes each executable named
NAME-<16 hex digits> that no command named, by its literal path: an
older build's, left beside the one cargo now builds under another hash
by a checkout, a lock or a profile change (`opt-level = 1`'s too, after
Task 6, Step 4). Every executable a command names stays, so a NAME
several share stays each time: `index`, `packages`, `registry` and
`tuples` (each a test of two crates), `nova` and `nova_bench_http` (a
binary and its test harness), `nova` again (the binary as `cargo build`,
`cargo test` and `--test selfhost` link it), and the narrower
selections' tests. Nothing else is touched: no other file and no
directory. Cargo relinks a removed executable if a command needs it
again. The list is appended to $P/exec61/logs/dedup.log; it prints how
many went and the MiB free before and after. With --dry-run it removes
nothing and lists what it would remove, and each NAME it keeps more than
once."""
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
    T + ["--test", "release_manifests", "--no-run"],
    T + ["--test", "print_hook", "--no-run"],
    T + ["--test", "the_same_as_nova_driver", "--no-run"],
    T + ["--test", "the_same_as_nova_driver", "--test", "print_hook", "--test", "release_manifests", "--no-run"],
    ["cargo", "build", "--locked", "--workspace"],
]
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
os.makedirs(f"{P}/exec61/logs", exist_ok=True)
with open(f"{P}/exec61/logs/dedup.log", "a") as log:
    for path in older:
        log.write(os.path.relpath(path) + "\n")
        os.remove(path)
print(f"dedup: {len(older)} older executables removed; {before} -> {free()} MiB free")
NOVA_61_EOF
```

- [ ] **Step 2: The branch and the disk.** `git log --oneline -2` shows this
  plan's commit on `b1c39383`; `git status --short` prints nothing; `rustup
  target list --installed` lists `wasm32-unknown-unknown`; `rustup toolchain
  list` lists `1.78.0` and `1.100.0`; `node -v` is v22; `ls
  /opt/node-tools/node_modules/playwright` succeeds. The disk check,
  `"Task 0 Step 2, before the baseline's build"`: at least 6,451 MiB.
- [ ] **Step 3: The build, and main's `nova`.** Run:

  ```sh
  cargo build --locked --workspace
  mkdir -p "$P/nova-base-61" && cp target/debug/nova "$P/nova-base-61/nova"
  sha256sum "$P/nova-base-61/nova"; "$P/nova-base-61/nova" --version
  ```

  Expected: `Finished`; the tree is `9142d541`'s but for the spec and
  this plan, so this is `main`'s `nova`: the replay built it this way, on
  `b1c39383` with this plan and the amendment in place (7.0 s), sha256
  `65fcc9a64a3e601ab4c18e6e8076bdbd250bbabe93f4acba169852aedd8f1cd6`, the
  same as a build at `9142d541`, `nova 0.5.0`. Another sha256 is recorded
  in the ledger (a different toolchain or path gives another), not a stop.
  Then the disk check, `"Task 0 Step 3, after the build"` (the replay
  removed duplicates here; run here, `dedup.py`'s `cargo test --no-run`
  builds Step 4's tests first, as Step 4 would, and its narrower
  selections but `--test release_manifests` are skipped, their tests not
  existing yet).
- [ ] **Step 4: The suite at the base.** `cargo test --locked --workspace
  --no-run`, then `S` in three runs (Conventions), then `cargo test --locked
  --workspace --test selfhost --no-run` and `SH > "$P/exec61/sh-0.txt"
  2>&1`. Expected: `1300 1 8` (153 s), `2 0 0` (3 s) and `1535 0 2` (243 s):
  `2837 1 10 111`, the IPv6 test the one failure; `SH`: `71 passed; 0
  failed; 3 ignored`, `finished in` about 231 s.
- [ ] **Step 5: The ledger.** Start `$P/ledger-61.md` with the date, the
  branch's head, the toolchains (`rustc -V` of stable, 1.100.0 and 1.78.0),
  `node -v`, Playwright's version and Chromium's, the CPUs, the disk, and
  Steps 3 and 4's figures.

### Task 1: The crate `nova-playground`, its host tests and the fixed list

**Files:** create `crates/nova-playground/{Cargo.toml, build.rs,
src/lib.rs, src/abi.rs, tests/the_same_as_nova_driver.rs}`,
`tools/playground/examples.txt`,
`tools/playground/examples/{hello.stdout, producer_consumer.stdout,
type_error.nova, type_error.txt}`; modify `Cargo.lock`, `Cargo.toml`,
`ARCHITECTURE.md`, `crates/nova-cli/tests/release_manifests.rs`.

- [ ] **Step 1: The message.**

```sh
cat > "$P/exec61/msg-61-t1.txt" <<'EOF'
nova-playground: S0's front end and WASM backend, for the browser

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

- [ ] **Step 2: The tests, and their failure.** `patch_block t1-tests`
  (the block below), then:

  ```sh
  cargo build --locked --workspace
  cargo test --locked --workspace --no-run > "$P/exec61/t1-fail.txt" 2>&1; echo "exit $?"
  grep -E '^error(\[E[0-9]+\])?:' "$P/exec61/t1-fail.txt" | sort | uniq -c
  S --test release_manifests 2>&1 | grep '^test result'
  ```

  Expected: the build `Finished` (the crate's library is its doc comment
  alone); `exit 101`; and the `grep`, when cargo compiled both failing
  units, exactly:

  ```
        1 error: could not compile `nova-playground` (lib test) due to 4 previous errors; 1 warning emitted
        1 error: could not compile `nova-playground` (test "the_same_as_nova_driver") due to 1 previous error
        2 error[E0425]: cannot find function `compile` in this scope
        1 error[E0432]: unresolved imports `nova_playground::compile`, `nova_playground::Outcome`, `nova_playground::FILE_NAME`
        2 error[E0433]: cannot find type `Outcome` in this scope
  ```

  The one warning is `warning: unused import: `super::*`` at
  `crates/nova-playground/src/lib.rs:19`: the unit tests' `use super::*;`
  finds nothing until the code patch, which uses it, so it is the tests
  patch's alone and not changed in the prototype. The lib test's three
  lines (its `could not compile` line with the warning, E0425 and E0433)
  appear only when cargo compiled it too: `cargo test --no-run` stops
  starting units at the first failure ("build failed, waiting for other
  jobs to finish"), so on a cold target it may print only the equality
  test's two (its `could not compile` line and E0432), as a fact-check
  saw; the replay, on a target warm from the base, printed the five. The
  executor accepts either the five lines or those two alone, and no
  other `error` line, and records which in the ledger.
  `release_manifests.rs`: `8 passed; 0 failed` (decision 22).

<!-- patch t1-tests -->
````diff
diff --git a/Cargo.lock b/Cargo.lock
index 05a4de3c..79147afd 100644
--- a/Cargo.lock
+++ b/Cargo.lock
@@ -1180,6 +1180,22 @@ dependencies = [
  "thiserror",
 ]
 
+[[package]]
+name = "nova-playground"
+version = "0.5.0"
+dependencies = [
+ "nova-ast",
+ "nova-codegen-wasm",
+ "nova-diagnostics",
+ "nova-driver",
+ "nova-hir",
+ "nova-lexer",
+ "nova-mir",
+ "nova-parser",
+ "nova-resolver",
+ "nova-typeck",
+]
+
 [[package]]
 name = "nova-pm"
 version = "0.5.0"
diff --git a/crates/nova-cli/tests/release_manifests.rs b/crates/nova-cli/tests/release_manifests.rs
index 6a7584e7..6f9b55ed 100644
--- a/crates/nova-cli/tests/release_manifests.rs
+++ b/crates/nova-cli/tests/release_manifests.rs
@@ -2,7 +2,7 @@
 //! `docs/superpowers/specs/2026-10-12-phase-3-6a-release-preparation-design.md`
 //! §3, §11.1; and spec
 //! `docs/superpowers/specs/2026-10-14-phase-4-0-foundations-design.md` §8):
-//! the 20 crates `nova` needs are published, the other three are not,
+//! the 20 crates `nova` needs are published, the other four are not,
 //! every dependency between workspace crates is an exact pin on the
 //! workspace's version, `publish-crates.sh` uploads them in dependency
 //! order, each tarball carries a README and both licence texts, and the
@@ -19,8 +19,16 @@ use serde_json::Value;
 
 /// The members that `publish = false` keeps off crates.io (spec §3.1).
 /// `nova-codegen-wasm` left this list with 4.0, which `nova-driver`'s
-/// WASM builds need (spec 4.0 §8).
-const UNPUBLISHED: [&str; 3] = ["nova-bench-http", "nova-bundler", "nova-test"];
+/// WASM builds need (spec 4.0 §8); `nova-playground`, the playground's
+/// compiler, joined it with 6.1 (spec
+/// `docs/superpowers/specs/2026-11-28-phase-6-1-the-playground-design.md`
+/// §3.1).
+const UNPUBLISHED: [&str; 4] = [
+    "nova-bench-http",
+    "nova-bundler",
+    "nova-playground",
+    "nova-test",
+];
 
 const REPOSITORY: &str = "https://github.com/Sakeerin/nova";
 
@@ -158,7 +166,7 @@ fn publish_list() -> Vec<String> {
 }
 
 #[test]
-fn exactly_the_three_crates_nova_does_not_need_are_unpublished() {
+fn exactly_the_four_crates_nova_does_not_need_are_unpublished() {
     let members = members();
     let unpublished: BTreeSet<&str> = members
         .iter()
diff --git a/crates/nova-playground/Cargo.toml b/crates/nova-playground/Cargo.toml
new file mode 100644
index 00000000..d17d7e84
--- /dev/null
+++ b/crates/nova-playground/Cargo.toml
@@ -0,0 +1,39 @@
+[package]
+name = "nova-playground"
+version.workspace = true
+edition.workspace = true
+rust-version.workspace = true
+license.workspace = true
+repository.workspace = true
+homepage.workspace = true
+description = "The Nova playground's compiler: the front end and the WASM backend, built for WebAssembly"
+# Not on crates.io: the playground's page loads it, built for
+# wasm32-unknown-unknown, and `nova` does not need it (spec
+# docs/superpowers/specs/2026-11-28-phase-6-1-the-playground-design.md
+# §3.1).
+publish = false
+
+[lib]
+# On wasm32 the `cdylib` is the compiler's module, with the C ABI's
+# exports (`src/abi.rs`); the `rlib` lets the host tests call `compile`.
+crate-type = ["cdylib", "rlib"]
+# Not a benchmark target: `cargo bench` would otherwise build this under
+# libtest's harness, which rejects criterion's `--output-format`. The
+# workspace's only benchmark is `nova-lexer/benches/lex.rs`.
+bench = false
+
+[dependencies]
+nova-ast = { workspace = true }
+nova-codegen-wasm = { workspace = true }
+nova-diagnostics = { workspace = true }
+nova-hir = { workspace = true }
+nova-lexer = { workspace = true }
+nova-mir = { workspace = true }
+nova-parser = { workspace = true }
+nova-resolver = { workspace = true }
+nova-typeck = { workspace = true }
+
+[dev-dependencies]
+# The equality test builds each program with `nova build --target wasm`'s
+# own function (spec §5).
+nova-driver = { path = "../nova-driver" }
diff --git a/crates/nova-playground/src/lib.rs b/crates/nova-playground/src/lib.rs
new file mode 100644
index 00000000..e1e1f901
--- /dev/null
+++ b/crates/nova-playground/src/lib.rs
@@ -0,0 +1,93 @@
+//! The playground's compiler (spec
+//! `docs/superpowers/specs/2026-11-28-phase-6-1-the-playground-design.md`
+//! §3.1): S0's front end and WASM backend, compiling one source text, std
+//! embedded, into diagnostics or `app.wasm` and `app.js`. Built for
+//! `wasm32-unknown-unknown`, it is the module the playground's page runs in
+//! a worker, through the C ABI of `abi.rs`; on every target, [`compile`] is
+//! a safe function, which the host tests call.
+//!
+//! The front end is `nova-driver`'s, copied: the driver depends on the
+//! native backends and runtime, and keeps its front end private and
+//! printing to standard error. Each copy's doc comment names its original;
+//! `tests/the_same_as_nova_driver.rs` holds the copies to the driver's
+//! output.
+
+#![deny(unsafe_code)]
+
+#[cfg(test)]
+mod tests {
+    use super::*;
+
+    /// `compile`'s success: the module, the shim, `page` and the warnings.
+    fn compiled(source: &str) -> (Vec<u8>, String, bool, String) {
+        match compile(source) {
+            Outcome::Compiled {
+                wasm,
+                js,
+                page,
+                warnings,
+            } => (wasm, js, page, warnings),
+            other => panic!("not compiled: {other:?}"),
+        }
+    }
+
+    /// `compile`'s failure: the text and the error count.
+    fn failed(source: &str) -> (String, usize) {
+        match compile(source) {
+            Outcome::Failed { text, errors } => (text, errors),
+            other => panic!("not failed: {other:?}"),
+        }
+    }
+
+    #[test]
+    fn hello_world_compiles_to_a_module_and_its_shim() {
+        let (wasm, js, page, warnings) = compiled("fn main() { println(\"Hello, World!\") }\n");
+        assert_eq!(&wasm[..4], b"\0asm");
+        assert!(js.contains("export default async function init("), "{js}");
+        assert!(!page, "hello world does not draw");
+        assert_eq!(warnings, "");
+    }
+
+    #[test]
+    fn a_type_error_fails_with_one_error_in_main_nova() {
+        let (text, errors) = failed("fn main() {\n    let s: String = 1\n}\n");
+        assert_eq!(errors, 1, "{text}");
+        assert!(text.starts_with("error[E0010]: "), "{text}");
+        assert!(text.contains("┌─ main.nova:2:"), "{text}");
+    }
+
+    #[test]
+    fn warnings_travel_with_a_success() {
+        let (wasm, _, _, warnings) = compiled("fn main() {\n    1 + 2\n    println(\"hi\")\n}\n");
+        assert_eq!(&wasm[..4], b"\0asm");
+        assert!(
+            warnings.starts_with("warning[E0103]: this value is not used"),
+            "{warnings}"
+        );
+        assert!(warnings.contains("┌─ main.nova:2:5"), "{warnings}");
+    }
+
+    /// `assert` is `std/test`'s, in scope only under `nova test`: kept, the
+    /// test function would fail to resolve.
+    #[test]
+    fn a_test_function_is_dropped() {
+        compiled("fn main() { println(\"hi\") }\n\n@test\nfn t() { assert(1 == 1) }\n");
+    }
+
+    /// The counter of `examples/06-counter-spa`, a `std/ui` component, reaches
+    /// `std/dom`'s functions.
+    #[test]
+    fn the_counter_draws() {
+        let (_, _, page, _) = compiled(include_str!(
+            "../../../examples/06-counter-spa/src/main.nova"
+        ));
+        assert!(page, "the counter draws");
+    }
+
+    #[test]
+    fn an_empty_source_fails() {
+        let (text, errors) = failed("");
+        assert_eq!(errors, 1, "{text}");
+        assert!(text.starts_with("error[E0601]: "), "{text}");
+    }
+}
diff --git a/crates/nova-playground/tests/the_same_as_nova_driver.rs b/crates/nova-playground/tests/the_same_as_nova_driver.rs
new file mode 100644
index 00000000..5546403c
--- /dev/null
+++ b/crates/nova-playground/tests/the_same_as_nova_driver.rs
@@ -0,0 +1,256 @@
+//! The playground's copied front end makes what `nova build --target wasm`
+//! makes (spec
+//! `docs/superpowers/specs/2026-11-28-phase-6-1-the-playground-design.md`
+//! §5, test 2): each program of `tools/playground/examples.txt`, and a few
+//! written here, is compiled by [`nova_playground::compile`] and by
+//! `nova_driver::build_program_wasm`, from `main.nova` in a fresh
+//! directory. A success gives the same `app.wasm` and `app.js`, byte for
+//! byte; a failure the same error count, and the text `render_to_string`
+//! makes of `nova_driver::analyze`'s diagnostics, the file named
+//! `main.nova`.
+
+use std::path::{Path, PathBuf};
+
+use nova_playground::{compile, Outcome, FILE_NAME};
+
+fn repo_root() -> PathBuf {
+    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
+        .join("..")
+        .join("..")
+}
+
+/// A fresh, empty directory with a fixed name, so each run replaces the
+/// last.
+fn fresh(name: &str) -> PathBuf {
+    let dir = std::env::temp_dir().join(format!("nova-playground-test-{name}"));
+    let _ = std::fs::remove_dir_all(&dir);
+    std::fs::create_dir_all(&dir).expect("create the test directory");
+    dir
+}
+
+/// A file of the repository, with Windows' line ends made `\n`, as a
+/// checkout may give them.
+fn read(path: &str) -> String {
+    std::fs::read_to_string(repo_root().join(path))
+        .unwrap_or_else(|e| panic!("{path}: {e}"))
+        .replace("\r\n", "\n")
+}
+
+/// Reads each path from the case's directory, so `analyze`'s entry is named
+/// `main.nova`, as the playground names it.
+struct In(PathBuf);
+
+impl nova_driver::Sources for In {
+    fn read(&self, path: &Path) -> std::io::Result<String> {
+        std::fs::read_to_string(self.0.join(path))
+    }
+}
+
+/// `case`, on a thread with the pipeline's stack, as `nova` runs it.
+fn on_the_pipelines_stack<T: Send + 'static>(case: impl FnOnce() -> T + Send + 'static) -> T {
+    std::thread::Builder::new()
+        .stack_size(nova_driver::PIPELINE_STACK)
+        .spawn(case)
+        .expect("start the case's thread")
+        .join()
+        .unwrap_or_else(|panic| std::panic::resume_unwind(panic))
+}
+
+/// Compile `source` both ways, in `nova-playground-test-<name>`, hold the
+/// playground to the driver, and return the playground's outcome.
+fn the_same(name: &str, source: &str) -> Outcome {
+    let name = name.to_string();
+    let source = source.to_string();
+    on_the_pipelines_stack(move || {
+        let dir = fresh(&name);
+        let entry = dir.join(FILE_NAME);
+        std::fs::write(&entry, &source).expect("write main.nova");
+        let built = nova_driver::build_program_wasm(
+            nova_driver::Program::for_file(&entry),
+            &dir.join("dist"),
+        )
+        .unwrap_or_else(|e| panic!("{name}: the driver's own error: {e:#}"));
+        let outcome = compile(&source);
+        match (&built, &outcome) {
+            (nova_driver::Outcome::Ok(dist), Outcome::Compiled { wasm, js, .. }) => {
+                let app_wasm = std::fs::read(dist.join("app.wasm")).expect("app.wasm");
+                let app_js = std::fs::read_to_string(dist.join("app.js")).expect("app.js");
+                assert!(app_wasm == *wasm, "{name}: app.wasm differs");
+                assert!(app_js == *js, "{name}: app.js differs");
+            }
+            (
+                nova_driver::Outcome::Failed { errors },
+                Outcome::Failed {
+                    text,
+                    errors: count,
+                },
+            ) => {
+                assert_eq!(count, errors, "{name}: the error count\n{text}");
+                let analysis = nova_driver::analyze(
+                    Path::new(FILE_NAME),
+                    &In(dir.clone()),
+                    &nova_driver::Options::default(),
+                )
+                .unwrap_or_else(|e| panic!("{name}: analyze: {e}"));
+                let expected =
+                    nova_diagnostics::render::render_to_string(&analysis.db, &analysis.diagnostics);
+                assert_eq!(*text, expected, "{name}: the text");
+            }
+            (nova_driver::Outcome::Ok(_), other) => {
+                panic!("{name}: the driver built it, the playground gave {other:?}")
+            }
+            (nova_driver::Outcome::Failed { errors }, other) => panic!(
+                "{name}: the driver failed with {errors} error(s), the playground gave {other:?}"
+            ),
+        }
+        outcome
+    })
+}
+
+/// One line of `examples.txt`.
+struct Example {
+    name: String,
+    source: String,
+    expected: String,
+}
+
+fn examples() -> Vec<Example> {
+    read("tools/playground/examples.txt")
+        .lines()
+        .filter(|line| !line.is_empty() && !line.starts_with('#'))
+        .map(|line| {
+            let fields: Vec<&str> = line.split('|').map(str::trim).collect();
+            let [name, label, source, expected] = fields.as_slice() else {
+                panic!("not `name | label | source | expected`: {line}");
+            };
+            assert!(!label.is_empty(), "{name}: no label");
+            Example {
+                name: name.to_string(),
+                source: source.to_string(),
+                expected: expected.to_string(),
+            }
+        })
+        .collect()
+}
+
+#[test]
+fn the_fixed_list_holds_eight_examples_each_path_there() {
+    let examples = examples();
+    let names: Vec<&str> = examples.iter().map(|e| e.name.as_str()).collect();
+    assert_eq!(
+        names,
+        [
+            "hello",
+            "producer-consumer",
+            "traits",
+            "json_round_trip",
+            "collections",
+            "iterator",
+            "counter",
+            "type_error",
+        ]
+    );
+    for example in &examples {
+        assert!(
+            repo_root().join(&example.source).is_file(),
+            "{}: no {}",
+            example.name,
+            example.source
+        );
+        // Only the counter, which draws, has no text to compare.
+        if example.name == "counter" {
+            assert_eq!(example.expected, "-");
+        } else {
+            assert!(
+                repo_root().join(&example.expected).is_file(),
+                "{}: no {}",
+                example.name,
+                example.expected
+            );
+        }
+    }
+}
+
+/// Each example compiles as `nova build --target wasm` compiles it, and
+/// only the counter calls `std/dom`.
+#[test]
+fn every_example_is_compiled_as_nova_compiles_it() {
+    for example in examples() {
+        let outcome = the_same(&example.name, &read(&example.source));
+        match (example.name.as_str(), outcome) {
+            ("type_error", Outcome::Failed { text, errors }) => {
+                assert_eq!(errors, 1);
+                // `type_error.txt` is `nova run`'s standard error, whose last
+                // line, not a diagnostic, the page writes in its own words.
+                assert_eq!(
+                    format!("{text}Error: could not compile due to 1 previous error\n"),
+                    read(&example.expected),
+                    "type_error.txt"
+                );
+            }
+            (name, Outcome::Compiled { page, .. }) => {
+                assert_eq!(page, name == "counter", "{name}: page");
+            }
+            (name, other) => panic!("{name}: {other:?}"),
+        }
+    }
+}
+
+/// `nova build` drops a test function before resolving, and so does the
+/// playground: kept, its `assert` would not resolve.
+#[test]
+fn a_test_function_is_dropped_as_nova_drops_it() {
+    let outcome = the_same(
+        "test-function",
+        "fn main() { println(\"hi\") }\n\n@test\nfn t() { assert(1 == 1) }\n",
+    );
+    assert!(matches!(outcome, Outcome::Compiled { .. }), "{outcome:?}");
+}
+
+/// An import of a module that is not there: the playground has no file
+/// but `main.nova`.
+#[test]
+fn a_missing_module_fails_as_nova_fails() {
+    let outcome = the_same(
+        "missing-module",
+        "import nowhere\n\nfn main() {\n    println(\"hi\")\n}\n",
+    );
+    assert!(
+        matches!(outcome, Outcome::Failed { errors: 1, .. }),
+        "{outcome:?}"
+    );
+}
+
+#[test]
+fn a_lex_error_fails_as_nova_fails() {
+    let outcome = the_same("lex-error", "fn main() {\n    let x = 1 $ 2\n}\n");
+    assert!(
+        matches!(outcome, Outcome::Failed { errors: 1, .. }),
+        "{outcome:?}"
+    );
+}
+
+#[test]
+fn a_parse_error_fails_as_nova_fails() {
+    let outcome = the_same("parse-error", "fn main( {\n}\n");
+    assert!(
+        matches!(outcome, Outcome::Failed { errors: 3, .. }),
+        "{outcome:?}"
+    );
+}
+
+/// A diagnostic with a locus in std names std's file as `nova` names it:
+/// an inherent `impl String` that overlaps std's own (E0074).
+#[test]
+fn a_diagnostic_in_std_names_its_file_as_nova_names_it() {
+    let outcome = the_same(
+        "std-locus",
+        "impl String {\n    fn len(self) -> Int { 0 }\n}\n\nfn main() {\n    println(\"${\"ab\".len()}\")\n}\n",
+    );
+    match outcome {
+        Outcome::Failed { text, errors: 1 } => {
+            assert!(text.contains("┌─ <std/strings>:"), "{text}")
+        }
+        other => panic!("{other:?}"),
+    }
+}
diff --git a/tools/playground/examples.txt b/tools/playground/examples.txt
new file mode 100644
index 00000000..3d9b2916
--- /dev/null
+++ b/tools/playground/examples.txt
@@ -0,0 +1,14 @@
+# The playground's fixed list (spec
+# docs/superpowers/specs/2026-11-28-phase-6-1-the-playground-design.md
+# §3.8): one example a line, `name | label | source | expected`, each path
+# from the repository's root. The source is read where it lives; the
+# expected text is what the program prints, or for type_error the
+# diagnostics, and `-` for the counter, which draws in its frame instead.
+hello | Hello, World! | examples/01-hello-world/src/main.nova | tools/playground/examples/hello.stdout
+producer-consumer | Producer and consumer | examples/03-producer-consumer/src/main.nova | tools/playground/examples/producer_consumer.stdout
+traits | Traits | tests/runtime/traits.nova | tests/runtime/traits.stdout
+json_round_trip | JSON round trip | tests/runtime/json_round_trip.nova | tests/runtime/json_round_trip.stdout
+collections | Collections | tests/runtime/collections.nova | tests/runtime/collections.stdout
+iterator | Iterators | tests/runtime/iterator.nova | tests/runtime/iterator.stdout
+counter | A counter (std/ui) | examples/06-counter-spa/src/main.nova | -
+type_error | A type error | tools/playground/examples/type_error.nova | tools/playground/examples/type_error.txt
diff --git a/tools/playground/examples/hello.stdout b/tools/playground/examples/hello.stdout
new file mode 100644
index 00000000..8ab686ea
--- /dev/null
+++ b/tools/playground/examples/hello.stdout
@@ -0,0 +1 @@
+Hello, World!
diff --git a/tools/playground/examples/producer_consumer.stdout b/tools/playground/examples/producer_consumer.stdout
new file mode 100644
index 00000000..38a4a451
--- /dev/null
+++ b/tools/playground/examples/producer_consumer.stdout
@@ -0,0 +1,6 @@
+got 1
+got 2
+got 3
+got 4
+got 5
+done
diff --git a/tools/playground/examples/type_error.nova b/tools/playground/examples/type_error.nova
new file mode 100644
index 00000000..0622f2e0
--- /dev/null
+++ b/tools/playground/examples/type_error.nova
@@ -0,0 +1,7 @@
+// `add` gives an `Int`, and a `String` cannot hold one.
+fn add(a: Int, b: Int) -> Int { a + b }
+
+fn main() {
+    let s: String = add(1, 2)
+    println(s)
+}
diff --git a/tools/playground/examples/type_error.txt b/tools/playground/examples/type_error.txt
new file mode 100644
index 00000000..32e0308a
--- /dev/null
+++ b/tools/playground/examples/type_error.txt
@@ -0,0 +1,7 @@
+error[E0010]: type mismatch: expected `String`, found `Int`
+  ┌─ main.nova:5:21
+  │
+5 │     let s: String = add(1, 2)
+  │                     ^^^^^^^^^ here
+
+Error: could not compile due to 1 previous error
````

- [ ] **Step 3: The code.** `patch_block t1-code` (the block below).

<!-- patch t1-code -->
````diff
diff --git a/ARCHITECTURE.md b/ARCHITECTURE.md
index cc84a691..d5a26fe2 100644
--- a/ARCHITECTURE.md
+++ b/ARCHITECTURE.md
@@ -46,6 +46,7 @@ nova-mir            → Mid-level IR
 | `nova-codegen-cranelift` | Fast debug backend |
 | `nova-codegen-llvm` | Optimized release backend |
 | `nova-codegen-wasm` | WebAssembly backend: MIR to one module with `wasm-encoder`, structured control flow, and the JS shim (ADR 0039) |
+| `nova-playground` | `publish = false`: the playground's compiler, the front end and the WASM backend built for `wasm32-unknown-unknown`, compiling one source text behind a C ABI for the page's worker (ADR 0063) |
 | `nova-runtime` | GC, async runtime, panic handling |
 | `nova-std` (in `std/`) | The standard library's `.nova` sources, embedded for the compiler; `std/rt` is a WASM build's runtime, in Nova: its allocator, collector and executor (ADRs 0039, 0040); `std/dom`, a WASM build's page, which a program imports (ADR 0041); `std/ui` and `std/ui/html`, reactivity and views, which a program imports, and `std/ui`'s backend, one source per target (ADR 0042); `std/ui/router`, routing by the URL's hash or path, which a program imports (ADR 0044); `std/ui/ssr`, server-side rendering and SSG, which a native program imports (ADR 0045), and its `Dist`, the built site a server written by hand serves beside routes of its own (ADR 0046) |
 | `nova-fmt` | The formatter: prints the AST in one fixed layout, keeps every comment, and refuses output that would change the program (ADR 0028); organize imports' block |
diff --git a/Cargo.toml b/Cargo.toml
index d377cde5..baab802b 100644
--- a/Cargo.toml
+++ b/Cargo.toml
@@ -134,3 +134,18 @@ lsp-types = "0.97"
 # unicase 2.10.0, which declares no minimum and builds on 1.78 (checked
 # 2026-10-11), and bitflags 2 and memchr, already locked.
 pulldown-cmark = { version = "=0.13.4", default-features = false, features = ["html"] }
+
+# The playground's compiler, `nova-playground` built for
+# wasm32-unknown-unknown (spec
+# docs/superpowers/specs/2026-11-28-phase-6-1-the-playground-design.md
+# §3.4, as the user's ruling of 2026-11-28 amends it): only `cargo build
+# --profile playground` uses this profile, so no other build changes. No
+# `lto`: Cargo does not apply LTO to a crate whose types include `rlib`,
+# and `nova-playground` keeps its `rlib` beside the `cdylib` so that its
+# host tests can call `compile`. Size first, with one codegen unit and no
+# symbols.
+[profile.playground]
+inherits = "release"
+opt-level = "z"
+codegen-units = 1
+strip = true
diff --git a/crates/nova-playground/build.rs b/crates/nova-playground/build.rs
new file mode 100644
index 00000000..fd65ae93
--- /dev/null
+++ b/crates/nova-playground/build.rs
@@ -0,0 +1,14 @@
+//! The shadow stack's size, on wasm32 alone (spec
+//! `docs/superpowers/specs/2026-11-28-phase-6-1-the-playground-design.md`
+//! §3.3). Rust's stack sits first in the module's linear memory, 1 MiB by
+//! default, and the front end and the backend's structurer recurse deeply
+//! enough to need more: with 4 MiB, the browser's own stack runs out first,
+//! so an overflow is one kind of error. A link argument here, unlike
+//! `rustflags` in `.cargo/config.toml`, travels with the crate and no
+//! `RUSTFLAGS` drops it; no host linker sees it.
+
+fn main() {
+    if std::env::var("CARGO_CFG_TARGET_ARCH").as_deref() == Ok("wasm32") {
+        println!("cargo:rustc-link-arg-cdylib=-zstack-size=4194304");
+    }
+}
diff --git a/crates/nova-playground/src/abi.rs b/crates/nova-playground/src/abi.rs
new file mode 100644
index 00000000..d73d8d13
--- /dev/null
+++ b/crates/nova-playground/src/abi.rs
@@ -0,0 +1,147 @@
+//! The C ABI the playground's page calls, on wasm32 alone (spec
+//! `docs/superpowers/specs/2026-11-28-phase-6-1-the-playground-design.md`
+//! §3.1): [`alloc`] and [`dealloc`], a buffer for the source's UTF-8;
+//! [`compile`], which returns nine words; and [`panic_info`], two words a
+//! panic hook fills. No `wasm-bindgen`, and the module imports nothing.
+//!
+//! A panic traps (`panic = "abort"` on wasm32) after the hook has stored
+//! its message, so the page takes [`panic_info`]'s address when it
+//! instantiates the module and reads the message from memory after a
+//! trap, never calling the dead instance again.
+
+// All of the crate's `unsafe` is here, against its `#![deny(unsafe_code)]`:
+// raw pointers from JS, and `#[no_mangle]`, which the lint counts (6.6
+// inventories `unsafe` by file).
+#![allow(unsafe_code)]
+
+use std::cell::RefCell;
+use std::sync::Once;
+
+use crate::Outcome;
+
+/// The last compile's buffers, and the nine words naming them, kept until
+/// the next compile.
+#[derive(Default)]
+struct Last {
+    wasm: Vec<u8>,
+    js: String,
+    text: String,
+    words: [u32; 9],
+}
+
+/// The last panic's message, and the two words naming it.
+#[derive(Default)]
+struct Panic {
+    message: String,
+    words: [u32; 2],
+}
+
+thread_local! {
+    static LAST: RefCell<Last> = RefCell::new(Last::default());
+    static PANIC: RefCell<Panic> = RefCell::new(Panic::default());
+}
+
+/// An address in the module's memory, as a word: wasm32's pointers are 32
+/// bits.
+fn word<T>(ptr: *const T) -> u32 {
+    ptr as usize as u32
+}
+
+/// A length, as a word.
+fn length(len: usize) -> u32 {
+    len as u32
+}
+
+/// A buffer of `len` bytes, for the page to fill with the source's UTF-8
+/// and pass to [`compile`], then free with [`dealloc`].
+#[no_mangle]
+pub extern "C" fn alloc(len: usize) -> *mut u8 {
+    let mut buffer = Vec::<u8>::with_capacity(len.max(1));
+    let ptr = buffer.as_mut_ptr();
+    std::mem::forget(buffer);
+    ptr
+}
+
+/// Free a buffer [`alloc`] gave.
+///
+/// # Safety
+///
+/// `ptr` and `len` are a buffer [`alloc`] returned, not yet freed.
+#[no_mangle]
+pub unsafe extern "C" fn dealloc(ptr: *mut u8, len: usize) {
+    // SAFETY: `alloc` made this buffer as a `Vec<u8>` of this capacity.
+    drop(unsafe { Vec::from_raw_parts(ptr, 0, len.max(1)) });
+}
+
+/// Compile the `len` bytes of UTF-8 at `ptr` with [`crate::compile`], and
+/// return the address of nine words: the status (0 compiled, the text
+/// holding its warnings; 1 failed; 2 an internal error); `app.wasm`'s
+/// address and length; `app.js`'s; the text's; the error count; and
+/// `page`, 0 or 1. What they name lives until the next call.
+///
+/// # Safety
+///
+/// `ptr` and `len` name `len` bytes the caller may read, such as a buffer
+/// [`alloc`] returned.
+#[no_mangle]
+pub unsafe extern "C" fn compile(ptr: *const u8, len: usize) -> *const u32 {
+    set_panic_hook();
+    // The last compile's buffers go first, so two never coexist.
+    LAST.with(|last| *last.borrow_mut() = Last::default());
+    // SAFETY: the caller's promise.
+    let bytes = unsafe { std::slice::from_raw_parts(ptr, len) };
+    let outcome = crate::compile(&String::from_utf8_lossy(bytes));
+    let (status, wasm, js, text, errors, page) = match outcome {
+        Outcome::Compiled {
+            wasm,
+            js,
+            page,
+            warnings,
+        } => (0, wasm, js, warnings, 0, page),
+        Outcome::Failed { text, errors } => (1, Vec::new(), String::new(), text, errors, false),
+        Outcome::Internal { text } => (2, Vec::new(), String::new(), text, 0, false),
+    };
+    LAST.with(|last| {
+        let mut last = last.borrow_mut();
+        last.words = [
+            status,
+            word(wasm.as_ptr()),
+            length(wasm.len()),
+            word(js.as_ptr()),
+            length(js.len()),
+            word(text.as_ptr()),
+            length(text.len()),
+            length(errors),
+            u32::from(page),
+        ];
+        // Moving a buffer moves its handle, not its bytes.
+        last.wasm = wasm;
+        last.js = js;
+        last.text = text;
+        last.words.as_ptr()
+    })
+}
+
+/// The address of two words, the last panic's message's address and
+/// length, which the panic hook fills before the trap: zero until a panic.
+#[no_mangle]
+pub extern "C" fn panic_info() -> *const u32 {
+    PANIC.with(|panic| panic.borrow().words.as_ptr())
+}
+
+/// Keep each panic's message where [`panic_info`] says, from the first
+/// compile on.
+fn set_panic_hook() {
+    static HOOK: Once = Once::new();
+    HOOK.call_once(|| {
+        std::panic::set_hook(Box::new(|info| {
+            let message = info.to_string();
+            let _ = PANIC.try_with(|panic| {
+                if let Ok(mut panic) = panic.try_borrow_mut() {
+                    panic.words = [word(message.as_ptr()), length(message.len())];
+                    panic.message = message;
+                }
+            });
+        }));
+    });
+}
diff --git a/crates/nova-playground/src/lib.rs b/crates/nova-playground/src/lib.rs
index e1e1f901..72f7fd92 100644
--- a/crates/nova-playground/src/lib.rs
+++ b/crates/nova-playground/src/lib.rs
@@ -14,6 +14,295 @@
 
 #![deny(unsafe_code)]
 
+#[cfg(target_arch = "wasm32")]
+mod abi;
+
+use std::collections::HashMap;
+
+use nova_diagnostics::{render, Diagnostic, FileDb, FileId, Severity};
+use nova_mir::ExternAbi;
+use nova_resolver::{CompileTarget, Def, DefKind, Definitions, ModuleId, ModuleSource};
+
+/// The name the source is compiled under, as diagnostics show it.
+pub const FILE_NAME: &str = "main.nova";
+
+/// What [`compile`] gives.
+#[derive(Debug, Clone, PartialEq, Eq)]
+pub enum Outcome {
+    /// `app.wasm`, `app.js`, whether it calls std's `extern "js"`
+    /// functions (`std/dom`, `std/ui`), and its warnings, rendered.
+    Compiled {
+        wasm: Vec<u8>,
+        js: String,
+        page: bool,
+        warnings: String,
+    },
+    /// The diagnostics as `nova` renders them (or a limit's), the errors.
+    Failed { text: String, errors: usize },
+    /// The compiler's own error, a bug, in `nova`'s words.
+    Internal { text: String },
+}
+
+/// What the playground compiles for: `nova build --target wasm`'s target.
+const TARGET: CompileTarget = CompileTarget::Wasm;
+
+/// The context `nova-driver`'s `build_program_wasm` gives an error of the
+/// backend's or the shim's that is not a limit.
+const A_BUG: &str = "internal WASM codegen error (this is a compiler bug)";
+
+/// Compile `source` as `nova build --target wasm` compiles a loose
+/// `main.nova` that imports no file, with std embedded.
+pub fn compile(source: &str) -> Outcome {
+    let mut shown = Shown::default();
+    let Some(mir) = lower(source, &mut shown) else {
+        return Outcome::Failed {
+            text: shown.text(),
+            errors: shown.errors,
+        };
+    };
+    let page = draws(&mir);
+    // Copied from `nova-driver`'s `build_program_wasm`: the module and its
+    // shim, which it then writes beside `index.html`.
+    let output = match nova_codegen_wasm::compile_module(&mir) {
+        Ok(output) => output,
+        // A limit of WebAssembly's is the program's to change: `nova` ends
+        // with it as its error.
+        Err(e) if e.is::<nova_codegen_wasm::Limit>() => {
+            return Outcome::Failed {
+                text: shown.text() + &report(e.chain()),
+                errors: 1,
+            };
+        }
+        Err(e) => {
+            return Outcome::Internal {
+                text: report(e.context(A_BUG).chain()),
+            }
+        }
+    };
+    match nova_codegen_wasm::shim(&output.imports) {
+        Ok(js) => Outcome::Compiled {
+            wasm: output.wasm,
+            js,
+            page,
+            warnings: shown.text(),
+        },
+        Err(e) => Outcome::Internal {
+            text: report(e.context(A_BUG).chain()),
+        },
+    }
+}
+
+/// An error, by its chain, as `nova` prints the error it ends with:
+/// `Error: `, the error, then its causes, as `anyhow` reports `main`'s
+/// `Err`, less the backtrace a host's `RUST_BACKTRACE` would add.
+fn report<'a>(mut chain: impl Iterator<Item = &'a (dyn std::error::Error + 'static)>) -> String {
+    let mut text = match chain.next() {
+        Some(error) => format!("Error: {error}\n"),
+        None => "Error\n".to_string(),
+    };
+    let causes: Vec<String> = chain.map(ToString::to_string).collect();
+    if let [cause] = causes.as_slice() {
+        text.push_str(&format!("\nCaused by:\n    {cause}\n"));
+    } else if !causes.is_empty() {
+        text.push_str("\nCaused by:\n");
+        for (n, cause) in causes.iter().enumerate() {
+            text.push_str(&format!("{n:>5}: {cause}\n"));
+        }
+    }
+    text
+}
+
+/// Whether `mir` calls one of `std/dom`'s functions, which are the
+/// `extern "js"` functions named `dom_…`, so the program draws on a page.
+/// `std/rt`'s own, `host_…`, which every program that collects reaches, do
+/// not count.
+fn draws(mir: &nova_mir::Module) -> bool {
+    mir.externs
+        .iter()
+        .any(|e| e.abi == ExternAbi::Js && e.symbol.starts_with("dom_"))
+}
+
+/// The diagnostics shown so far, kept to be rendered once, with the files
+/// they name, and their errors: what `nova-driver`'s `FrontendContext`
+/// prints to standard error stage by stage.
+#[derive(Default)]
+struct Shown {
+    db: FileDb,
+    diagnostics: Vec<Diagnostic>,
+    errors: usize,
+}
+
+impl Shown {
+    /// Show `diagnostics`, and say whether an error has been shown. Copied
+    /// from `FrontendContext::render`: a loose program has no registry
+    /// package whose warnings it hides, and the playground maps no
+    /// diagnostic, so each is shown and counted.
+    fn add(&mut self, diagnostics: &[Diagnostic]) -> bool {
+        self.errors += diagnostics
+            .iter()
+            .filter(|d| d.severity == Severity::Error)
+            .count();
+        self.diagnostics.extend_from_slice(diagnostics);
+        self.errors > 0
+    }
+
+    /// Every diagnostic shown, as `nova` renders them, without colour.
+    fn text(&self) -> String {
+        render::render_to_string(&self.db, &self.diagnostics)
+    }
+}
+
+/// The front end and MIR, as `nova build --target wasm` runs them on a
+/// loose `main.nova` that imports no file: `None` once a stage has shown an
+/// error, as each stops. Copied from `FrontendContext::check`, for one
+/// module without `std/test`, and `lower_to_mir_for`, for WASM.
+fn lower(source: &str, shown: &mut Shown) -> Option<nova_mir::Module> {
+    let file = shown.db.add(FILE_NAME, source);
+    let mut ast = parse(source, file, shown);
+    if shown.errors > 0 {
+        return None;
+    }
+    strip_test_functions(&mut ast);
+    let std_files = register_std(&mut shown.db);
+    // A loose module is named by its file's stem, and an import of a file
+    // beside it would be "cannot find module".
+    let sources = [ModuleSource {
+        name: "main".to_string(),
+        file: &ast,
+        imports: HashMap::new(),
+        text: shown.db.get_source(file),
+        package: None,
+        importable: Vec::new(),
+    }];
+    let resolved = nova_resolver::resolve_program_for(TARGET, &sources, &std_files, None);
+    if shown.add(&resolved.diagnostics) {
+        return None;
+    }
+    let checked = nova_typeck::check_with(
+        &resolved.file,
+        &resolved.definitions,
+        &nova_typeck::CheckOptions {
+            sources: Some(&shown.db),
+            ..Default::default()
+        },
+    );
+    if shown.add(&checked.diagnostics) {
+        return None;
+    }
+    let mut module = checked.module;
+    keep_the_entry_main(&mut module, &resolved.definitions);
+    let runtime = runtime_impls(&module, &resolved.definitions);
+    match nova_mir::lower_module_with(&module, &mir_options(Some(&runtime))) {
+        Ok(mir) => Some(mir),
+        Err(diagnostics) => {
+            shown.add(&diagnostics);
+            None
+        }
+    }
+}
+
+/// Lex and parse `source`, the module `file`, showing their diagnostics.
+/// Copied from `nova-driver`'s `load_program` (`program.rs`), for the one
+/// module.
+fn parse(source: &str, file: FileId, shown: &mut Shown) -> nova_ast::File {
+    let (tokens, lex_errors) = nova_lexer::lex(source, file);
+    let mut diagnostics: Vec<Diagnostic> = lex_errors
+        .iter()
+        .map(|e| Diagnostic::error("L0001", e.to_string()).with_primary_label(e.span(), "here"))
+        .collect();
+    let parsed = nova_parser::parse_recovering(&tokens, file);
+    diagnostics.extend(parsed.errors.iter().map(|e| {
+        e.notes().into_iter().fold(
+            Diagnostic::error(e.code(), e.to_string()).with_primary_label(e.span(), "here"),
+            |d, n| d.with_note(n),
+        )
+    }));
+    shown.add(&diagnostics);
+    parsed.file
+}
+
+/// Remove every top-level `@test` function, before resolving. Copied from
+/// `nova-driver`'s `strip_test_functions`, in its case of a loose root
+/// without `nova test`: every one goes, so a test's body, written for
+/// `std/test`, is never resolved.
+fn strip_test_functions(file: &mut nova_ast::File) {
+    file.items.retain(|item| match &item.value {
+        nova_ast::Item::Function(f) => !f.attrs.iter().any(|a| a.name.value == "test"),
+        _ => true,
+    });
+}
+
+/// Register each of WASM's std modules in `db`, as `<std/core>`: their
+/// ids, in order. Copied from `nova-driver`'s `register_std`, less the
+/// labels its dumps read.
+fn register_std(db: &mut FileDb) -> Vec<FileId> {
+    TARGET
+        .std_modules()
+        .iter()
+        .map(|&(name, src)| {
+            let short = name.strip_prefix("$std.").unwrap_or(name);
+            db.add(format!("<std/{short}>"), src)
+        })
+        .collect()
+}
+
+/// What every function called `main` outside the entry module is renamed
+/// to: a name the lexer cannot produce. Copied verbatim from `nova-driver`'s
+/// `NOT_THE_ENTRY_MAIN`.
+const NOT_THE_ENTRY_MAIN: &str = "main.not_the_entry";
+
+/// `std/rt`'s functions in `module`, by name. Copied verbatim from
+/// `nova-driver`'s `runtime_impls`.
+fn runtime_impls(module: &nova_hir::Module, definitions: &Definitions) -> nova_mir::RuntimeImpls {
+    let mut impls = nova_mir::RuntimeImpls::default();
+    for function in &module.functions {
+        let def = definitions.defs().get(function.def_id.0 as usize);
+        if let Some(Def {
+            kind: DefKind::Fn { item_index },
+            ..
+        }) = def
+        {
+            if definitions.module_name(definitions.module_of(*item_index)) == "$std.rt" {
+                impls
+                    .functions
+                    .insert(function.name.clone(), function.def_id);
+            }
+        }
+    }
+    impls
+}
+
+/// The options MIR lowering takes. Copied verbatim from `nova-driver`'s
+/// `mir_options`.
+fn mir_options(runtime: Option<&nova_mir::RuntimeImpls>) -> nova_mir::Options<'_> {
+    nova_mir::Options {
+        runtime,
+        ..Default::default()
+    }
+}
+
+/// Rename every `main` declared outside the entry module, `ModuleId(0)`,
+/// so that MIR's search by name finds the entry's own `main`, or reports
+/// E0601. A call reaches its function by `DefId`, so the rename breaks no
+/// call. Copied verbatim from `nova-driver`'s `keep_the_entry_main`.
+fn keep_the_entry_main(module: &mut nova_hir::Module, definitions: &Definitions) {
+    for function in &mut module.functions {
+        if function.name != "main" {
+            continue;
+        }
+        let def = definitions.defs().get(function.def_id.0 as usize);
+        if let Some(Def {
+            kind: DefKind::Fn { item_index },
+            ..
+        }) = def
+        {
+            if definitions.module_of(*item_index) != ModuleId(0) {
+                function.name = NOT_THE_ENTRY_MAIN.to_string();
+            }
+        }
+    }
+}
+
 #[cfg(test)]
 mod tests {
     use super::*;
````

- [ ] **Step 4: Run.** The build (Conventions), the disk check (`"Task 1
  Step 4, after the build"`; the replay removed duplicates here), `S` in
  three runs, then `SH > "$P/exec61/sh-1.txt" 2>&1`. Expected: `1306 1
  8` (156 s), `2 0 0` (2 s) and `1542 0 2` (222 s): `2850 1 10 114`, the base's and 13 more
  (`nova_playground`'s 6 unit tests in the first run, the equality test's
  7 in the third, `Running tests/the_same_as_nova_driver.rs`), the IPv6
  test the one failure; `SH` 71 passed, about 231 s. (Here, once, the
  third run also failed `blog_tests.rs`'s
  `a_comment_needs_its_sessions_csrf_token` on an interrupted read; run
  again it passed: decision 29.)
- [ ] **Step 5: The checks** (Conventions): fmt, both clippy commands on
  the local stable (10 and 2 s) and on 1.100.0 (the first time builds its
  target directory, 56 s), each clean; `PGW`: `Finished`, a module of
  2,115,349 bytes (codegen's thread is still in it: every compile would
  fail at run time until Task 2, which no test runs yet); the wasm32
  clippy clean (6 s).
- [ ] **Step 6: Commit.** `git add -A`; `git status --short` lists the
  fourteen files above (ten `A`, four `M`); `git commit -F
  "$P/exec61/msg-61-t1.txt"`. Record the figures in the ledger.

### Task 2: Codegen's thread on wasm32, and `init`'s print hook

**Files:** create `crates/nova-playground/tests/print_hook.rs`; modify
`crates/nova-codegen-wasm/src/lib.rs`,
`crates/nova-codegen-wasm/src/shim/core.js`,
`crates/nova-codegen-wasm/src/shim/run.js`.

- [ ] **Step 1: The message.**

```sh
cat > "$P/exec61/msg-61-t2.txt" <<'EOF'
nova-codegen-wasm: compile on the caller's thread on wasm32, and init's print hook

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

- [ ] **Step 2: The test, and its failure.** `patch_block t2-tests`, then
  `cargo build --locked --workspace` and `S --test print_hook`. Expected:
  `print_takes_every_write_whole_and_in_order ... FAILED`, its assertion
  `left: "ab\nd[]"` (Node's standard output took the writes, the hook none)
  against `right: "[[1,\"a\"],[1,\"b\\n\"],[2,\"c\\n\"],[1,\"d\"]]"`;
  `without_print_node_app_js_prints_as_before ... ok`; `1 passed; 1
  failed` (decision 24).

<!-- patch t2-tests -->
````diff
diff --git a/crates/nova-playground/tests/print_hook.rs b/crates/nova-playground/tests/print_hook.rs
new file mode 100644
index 00000000..07b1fbee
--- /dev/null
+++ b/crates/nova-playground/tests/print_hook.rs
@@ -0,0 +1,125 @@
+//! `init({ wasm, print })` (spec
+//! `docs/superpowers/specs/2026-11-28-phase-6-1-the-playground-design.md`
+//! §3.5, §5 test 3): with `print(fd, text)`, the shim hands it each write
+//! to standard output (1) and error (2), whole and in order, and Node's
+//! streams get nothing; without it, `node app.js` prints as before. The
+//! program is compiled by [`nova_playground::compile`] on the host.
+
+use std::path::{Path, PathBuf};
+use std::process::{Command, Output, Stdio};
+use std::time::{Duration, Instant};
+
+use nova_playground::{compile, Outcome};
+
+/// Four writes, to both streams, two of them not ending a line.
+const SOURCE: &str =
+    "fn main() {\n    print(\"a\")\n    println(\"b\")\n    eprintln(\"c\")\n    print(\"d\")\n}\n";
+
+/// A fresh, empty directory with a fixed name, so each run replaces the
+/// last.
+fn fresh(name: &str) -> PathBuf {
+    let dir = std::env::temp_dir().join(format!("nova-playground-test-{name}"));
+    let _ = std::fs::remove_dir_all(&dir);
+    std::fs::create_dir_all(&dir).expect("create the test directory");
+    dir
+}
+
+/// `node`, or `None` when it is not on `PATH`, in which case the test
+/// passes without running; under `NOVA_REQUIRE_NODE=1`, as in CI, a missing
+/// `node` fails it instead (as `nova-cli`'s `tests/wasm_tests.rs` does).
+fn node() -> Option<Command> {
+    let found = Command::new("node")
+        .arg("--version")
+        .output()
+        .map(|o| o.status.success())
+        .unwrap_or(false);
+    if found {
+        return Some(Command::new("node"));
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
+/// `app.js`, `app.wasm` and a `package.json` saying they are ES modules,
+/// for [`SOURCE`], in `dir`.
+fn build(dir: &Path) {
+    let Outcome::Compiled { wasm, js, .. } = compile(SOURCE) else {
+        panic!("not compiled: {:?}", compile(SOURCE));
+    };
+    std::fs::write(dir.join("app.js"), js).expect("write app.js");
+    std::fs::write(dir.join("app.wasm"), wasm).expect("write app.wasm");
+    std::fs::write(dir.join("package.json"), "{\"type\":\"module\"}\n")
+        .expect("write package.json");
+}
+
+/// `node`'s run, killed after a minute: a shim that regresses may hang
+/// rather than fail. Its output is a few bytes, which no pipe holds back.
+fn run(mut node: Command, dir: &Path, script: &str) -> Output {
+    let mut child = node
+        .arg(dir.join(script))
+        .current_dir(dir)
+        .stdin(Stdio::null())
+        .stdout(Stdio::piped())
+        .stderr(Stdio::piped())
+        .spawn()
+        .expect("start node");
+    let start = Instant::now();
+    while child.try_wait().expect("wait for node").is_none() {
+        if start.elapsed() > Duration::from_secs(60) {
+            let _ = child.kill();
+            panic!("node ran for more than a minute");
+        }
+        std::thread::sleep(Duration::from_millis(20));
+    }
+    child.wait_with_output().expect("node's output")
+}
+
+fn text(bytes: &[u8]) -> String {
+    String::from_utf8_lossy(bytes).replace("\r\n", "\n")
+}
+
+#[test]
+fn print_takes_every_write_whole_and_in_order() {
+    let Some(node) = node() else {
+        return;
+    };
+    let dir = fresh("print-hook");
+    build(&dir);
+    // The hook's calls, printed once `init` resolves: standard output holds
+    // nothing else when Node's streams got none of the writes.
+    std::fs::write(
+        dir.join("hook.mjs"),
+        "import { readFileSync } from \"node:fs\";\n\
+         import init from \"./app.js\";\n\
+         const writes = [];\n\
+         const wasm = readFileSync(new URL(\"app.wasm\", import.meta.url));\n\
+         await init({ wasm, print: (fd, text) => writes.push([fd, text]) });\n\
+         process.stdout.write(JSON.stringify(writes));\n",
+    )
+    .expect("write hook.mjs");
+    let out = run(node, &dir, "hook.mjs");
+    assert!(out.status.success(), "{}", text(&out.stderr));
+    assert_eq!(
+        text(&out.stdout),
+        "[[1,\"a\"],[1,\"b\\n\"],[2,\"c\\n\"],[1,\"d\"]]"
+    );
+    assert_eq!(text(&out.stderr), "");
+}
+
+#[test]
+fn without_print_node_app_js_prints_as_before() {
+    let Some(node) = node() else {
+        return;
+    };
+    let dir = fresh("print-hook-none");
+    build(&dir);
+    let out = run(node, &dir, "app.js");
+    assert!(out.status.success(), "{}", text(&out.stderr));
+    assert_eq!(text(&out.stdout), "ab\nd");
+    assert_eq!(text(&out.stderr), "c\n");
+}
````

- [ ] **Step 3: The code.** `patch_block t2-code`.

<!-- patch t2-code -->
````diff
diff --git a/crates/nova-codegen-wasm/src/lib.rs b/crates/nova-codegen-wasm/src/lib.rs
index 2f53c3b2..e8e6fcb0 100644
--- a/crates/nova-codegen-wasm/src/lib.rs
+++ b/crates/nova-codegen-wasm/src/lib.rs
@@ -196,6 +196,11 @@ fn literal_data(mir: &Module) -> (Vec<u8>, HashMap<String, u32>) {
 /// Lower `mir` to a WASM module. `main` is exported, with the memory. A
 /// function over a limit of WebAssembly's is a [`Limit`] error.
 pub fn compile_module(mir: &Module) -> Result<Output> {
+    // wasm32 has no threads to start (the playground, ADR 0063): compile on
+    // the caller's stack, which the playground's build sets.
+    if cfg!(target_arch = "wasm32") {
+        return compile(mir);
+    }
     std::thread::scope(|scope| {
         std::thread::Builder::new()
             .name("nova-codegen-wasm".to_string())
diff --git a/crates/nova-codegen-wasm/src/shim/core.js b/crates/nova-codegen-wasm/src/shim/core.js
index 9f18b21f..d4d56a0e 100644
--- a/crates/nova-codegen-wasm/src/shim/core.js
+++ b/crates/nova-codegen-wasm/src/shim/core.js
@@ -31,10 +31,16 @@ function string(value) {
   return s;
 }
 
-// Standard output (1) and error (2): Node's streams, or else the console,
-// one whole line at a time.
+// Standard output (1) and error (2): `init`'s `print(fd, text)`, which
+// takes each write whole, if it was given one; else Node's streams, or else
+// the console, one whole line at a time.
+let print = null;
 const pending = ["", "", ""];
 function write(fd, s) {
+  if (print !== null) {
+    print(fd, s);
+    return;
+  }
   if (isNode) {
     (fd === 1 ? process.stdout : process.stderr).write(s);
     return;
diff --git a/crates/nova-codegen-wasm/src/shim/run.js b/crates/nova-codegen-wasm/src/shim/run.js
index dd7b5e07..5c3dbf7d 100644
--- a/crates/nova-codegen-wasm/src/shim/run.js
+++ b/crates/nova-codegen-wasm/src/shim/run.js
@@ -113,7 +113,10 @@ function gcSwitches(options) {
 // Load app.wasm and run `main`, then its turns, if it has any: the promise
 // resolves when nothing is left to run, though listeners, timers and replies
 // may call in later, or when the program ends by a panic or a trap.
+// `options.print(fd, text)`, if given, takes every write to standard output
+// (1) and error (2), as the playground's runner does.
 export default async function init(options = {}) {
+  print = options.print ?? null;
   const { instance } = await load(options);
   wasm = instance.exports;
   if (wasm.nova_gc_switches) wasm.nova_gc_switches(BigInt(gcSwitches(options)));
````

- [ ] **Step 4: Run.** The build, the disk check (`"Task 2 Step 4, after
  the build"`; the replay removed duplicates here), `S` in three runs, `SH
  > "$P/exec61/sh-2.txt" 2>&1`. Expected: `1306 1 8` (152 s), `2 0 0`
  and `1544 0 2` (239 s):
  `2852 1 10 115`, Task 1's and the print hook's 2; `SH` 71 passed, about
  250 s. The WASM suite (`wasm_tests.rs`, in the third run), untouched,
  passes: natively nothing changes (spec §3.2, §3.5).
- [ ] **Step 5: The checks:** fmt, clippy on both toolchains, clean;
  `PGW`: a module of 2,106,835 bytes, sha256 `f371b57f253d71b4…` (the
  replay's; codegen's thread is gone), the wasm32 clippy clean.
- [ ] **Step 6: Commit** (`git status --short`: one `A`, three `M`), with
  `"$P/exec61/msg-61-t2.txt"`; the figures in the ledger.

### Task 3: The page, its build, and the Node and Chromium tests

**Files:** create `tests/playground/node.mjs`, `tests/playground/depth.mjs`,
`tests/browser/playground.mjs`, `tools/playground/{index.html, style.css,
page.js, compiler.js, worker.js, runner.js, build.mjs}`.

- [ ] **Step 1: The message.**

```sh
cat > "$P/exec61/msg-61-t3.txt" <<'EOF'
playground: the page, its build, and the Node and Chromium tests

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

- [ ] **Step 2: The tests, and their failure.** `patch_block t3-tests`,
  then, on an empty directory, since there is no page to build yet
  (decision 25):

  ```sh
  ls tools/playground                                   # examples  examples.txt
  rm -rf "$P/exec61/empty-page"; mkdir -p "$P/exec61/empty-page"
  node tests/playground/node.mjs "$P/exec61/empty-page"; echo "exit $?"
  node tests/browser/playground.mjs "$P/exec61/empty-page" /opt/node-tools; echo "exit $?"
  ```

  Expected: `node.mjs` exits 1 at load, `Error [ERR_MODULE_NOT_FOUND]:
  Cannot find module '…/empty-page/compiler.js'`; `playground.mjs` exits 1,
  `Error: ENOENT: no such file or directory, open
  '…/empty-page/examples.json'`, before any browser starts.

<!-- patch t3-tests -->
````diff
diff --git a/tests/browser/playground.mjs b/tests/browser/playground.mjs
new file mode 100644
index 00000000..7e64803b
--- /dev/null
+++ b/tests/browser/playground.mjs
@@ -0,0 +1,308 @@
+// The playground's page in Chromium (spec
+// docs/superpowers/specs/2026-11-28-phase-6-1-the-playground-design.md
+// §5, test 7), run by CI's Playground job on the page `build.mjs` built:
+//
+//     node tests/browser/playground.mjs <page> <dir holding node_modules/playwright>
+//
+// It serves `<page>` from 127.0.0.1, port 0, as `counter.mjs` serves its
+// `dist/`, and drives the page as a reader would. It prints when the
+// compiler was ready and hello world's first compile, read from the status
+// line's data attributes, and fails if that compile took 2,000 ms or more
+// (B12). Then: each console example's output; type_error's diagnostics and
+// closing line; the counter clicked to `Count: 2` in its frame, whose
+// origin is opaque; the depth cases of `tests/playground/depth.mjs`
+// through the editor, compiled in the page's worker, where the stack is
+// thinnest, failing on any throw at 128; 10,000 `if`s showing the too-long
+// message, then hello world; a loop stopped by Stop, then by the 10 s
+// limit, its worker gone each time, the page answering throughout and not
+// showing a `write` from another window; a `std/dom` `fetch` to this server
+// failing, the server seeing no request; every request one of the page's
+// files, none to another host; and the page served again with a module
+// that is not one, saying the compiler could not be loaded. Playwright is
+// the job's own install, as for `counter.mjs`.
+
+import { createServer } from "node:http";
+import { readFile } from "node:fs/promises";
+import { createRequire } from "node:module";
+import { extname, join, resolve, sep } from "node:path";
+import { parseKinds, typedKinds } from "../playground/depth.mjs";
+
+const started = Date.now();
+if (process.argv.length !== 4) {
+  throw new Error("usage: node tests/browser/playground.mjs <page> <dir holding node_modules/playwright>");
+}
+const [dist, modules] = process.argv.slice(2).map((p) => resolve(p));
+const { chromium } = createRequire(join(modules, "noop.js"))("playwright");
+
+const types = {
+  ".html": "text/html",
+  ".css": "text/css",
+  ".js": "text/javascript",
+  ".json": "application/json",
+  ".wasm": "application/wasm",
+};
+const FILES = ["/", "/index.html", "/style.css", "/page.js", "/compiler.js", "/worker.js", "/runner.js", "/nova_playground.wasm", "/examples.json"];
+// The page again under this path, with bytes that are no module for its compiler.
+const BROKEN = "/without-the-compiler";
+
+// `<page>`'s files, and nothing outside it; every request is kept.
+const requests = [];
+const server = createServer(async (req, res) => {
+  let path = decodeURIComponent(new URL(req.url, "http://127.0.0.1").pathname);
+  requests.push(path);
+  if (path.startsWith(`${BROKEN}/`)) {
+    path = path.slice(BROKEN.length);
+    if (path === "/nova_playground.wasm") {
+      res.writeHead(200, { "content-type": "application/wasm" });
+      res.end("not a module");
+      return;
+    }
+  }
+  const file = resolve(join(dist, path === "/" ? "index.html" : path));
+  if (file !== dist && !file.startsWith(dist + sep)) {
+    res.writeHead(403).end();
+    return;
+  }
+  try {
+    const body = await readFile(file);
+    res.writeHead(200, { "content-type": types[extname(file)] ?? "application/octet-stream" });
+    res.end(body);
+  } catch {
+    res.writeHead(404).end();
+  }
+});
+await new Promise((ready) => server.listen(0, "127.0.0.1", ready));
+const origin = `http://127.0.0.1:${server.address().port}`;
+const examples = JSON.parse(await readFile(join(dist, "examples.json"), "utf8"));
+const example = (name) => examples.find((e) => e.name === name);
+
+function check(ok, what) {
+  if (!ok) throw new Error(what);
+}
+
+const TOO_LONG =
+  "The playground's compiler ran out of stack on this program: one of its functions is probably too long for the compiler in the browser. Splitting it into smaller functions should help, and nova build --target wasm compiles it as it is on your own machine.\n";
+const STOPPED = "Stopped.\n";
+const RUN_LIMIT = "Stopped: the program was still running after 10 seconds.\n";
+// The program fetches this path from the test's own server.
+const PROBE = "/from-the-program";
+
+const browser = await chromium.launch();
+const errors = [];
+const sent = [];
+const workers = new Set();
+try {
+  const page = await browser.newPage();
+  page.on("console", (m) => {
+    // The program's refused `fetch` is the one error expected.
+    if (m.type() === "error" && !(m.text().includes("Content Security Policy") && m.text().includes(PROBE))) errors.push(m.text());
+  });
+  page.on("pageerror", (e) => errors.push(String(e)));
+  page.on("request", (r) => sent.push(r.url()));
+  // The program's workers, started in its frame from `blob:` URLs.
+  page.on("worker", (w) => {
+    if (!w.url().startsWith("blob:")) return;
+    workers.add(w);
+    w.on("close", () => workers.delete(w));
+  });
+
+  const status = page.locator("#status");
+  const state = () => status.getAttribute("data-state");
+  await page.goto(`${origin}/`);
+  await page.waitForFunction(() => !document.getElementById("run").disabled, null, { timeout: 30000 });
+  const readyMs = Number(await status.getAttribute("data-ready-ms"));
+
+  // What the output pane shows, by kind.
+  const pane = () =>
+    page.evaluate(() => {
+      const pick = (kind) => Array.from(document.querySelectorAll(`#output span.${kind}`), (s) => s.textContent).join("");
+      return { out: pick("out"), err: pick("err"), diag: pick("diag"), note: pick("note") };
+    });
+  // Run what the editor holds, by `how` (the button, or the keys), and
+  // wait until the Run is past compiling and running.
+  let runs = 0;
+  async function run(how = "button") {
+    runs += 1;
+    if (how === "keys") await page.press("#editor", "Control+Enter");
+    else await page.click("#run");
+    await page.waitForFunction(
+      (n) => {
+        const s = document.getElementById("status").dataset;
+        return s.run === String(n) && s.state !== "compiling" && s.state !== "running";
+      },
+      runs,
+      { timeout: 30000 },
+    );
+    return { state: await state(), ...(await pane()) };
+  }
+  // Put `source` in the editor, as a paste would: `fill` types too slowly
+  // for 10,000 lines.
+  const edit = (source) =>
+    page.$eval(
+      "#editor",
+      (editor, text) => {
+        editor.value = text;
+        editor.dispatchEvent(new Event("input", { bubbles: true }));
+      },
+      source,
+    );
+  async function runSource(source, how) {
+    await edit(source);
+    return run(how);
+  }
+  async function runExample(name) {
+    await page.selectOption("#examples", name);
+    return run();
+  }
+
+  // Hello world, which the editor opens on: its first compile.
+  check((await page.inputValue("#editor")) === example("hello").source, "the editor does not open on hello world");
+  const hello = await run();
+  const firstMs = Number(await status.getAttribute("data-compile-ms"));
+  check(hello.state === "done" && hello.out === "Hello, World!\n" && hello.err === "", `hello: ${JSON.stringify(hello)}`);
+  console.log(`playground: the compiler ready ${readyMs.toFixed(0)} ms after navigation; hello world's first compile ${firstMs.toFixed(1)} ms`);
+  check(firstMs < 2000, `hello world's first compile took ${firstMs} ms, not under 2,000`);
+
+  // The editor: Tab puts four spaces.
+  await page.locator("#editor").fill("");
+  await page.press("#editor", "Tab");
+  check((await page.inputValue("#editor")) === "    ", "Tab does not put four spaces");
+
+  // The fixed list.
+  for (const { name, expected } of examples) {
+    if (name === "counter" || name === "type_error") continue;
+    const r = await runExample(name);
+    check(r.state === "done" && r.out === expected && r.err === "" && r.note === "", `${name}: ${JSON.stringify(r)}`);
+  }
+  const typeError = await runExample("type_error");
+  check(
+    typeError.state === "failed" && typeError.diag === example("type_error").expected.replace("Error: could not compile", "could not compile"),
+    `type_error: ${JSON.stringify(typeError)}`,
+  );
+  const counter = await runExample("counter");
+  check(counter.state === "waiting" && (await page.locator("#frame").isVisible()), `counter: ${JSON.stringify(counter)}`);
+  const programFrame = page.frames().find((f) => f !== page.mainFrame());
+  check((await programFrame.evaluate(() => self.origin)) === "null", "the program's frame has an origin, not an opaque one");
+  const frame = page.frameLocator("#frame iframe");
+  const reads = (text) =>
+    frame.locator("#app .counter").evaluate((el, t) => el.firstChild?.textContent === t, text);
+  await frame.locator("#app .counter").waitFor();
+  check(await reads("Count: 0"), "the counter does not read Count: 0");
+  for (const label of ["+", "+", "+", "-"]) await frame.locator("#app button", { hasText: label }).click();
+  await frame.locator("#app .counter").filter({ hasText: "Count: 2" }).waitFor({ timeout: 10000 });
+
+  // The depth cases, through the editor, in the worker.
+  const codes = (text) => Array.from(text.matchAll(/error\[([A-Z]\d{4})\]/g), (m) => m[1]);
+  let ranRight = 0;
+  for (const [kind, make] of typedKinds) {
+    const at128 = make(128);
+    const r = await runSource(at128.source);
+    if (at128.code !== undefined) {
+      const found = codes(r.diag);
+      check(r.state === "failed" && found.length > 0 && found.every((c) => c === at128.code), `typed ${kind} at 128: ${JSON.stringify(r)}`);
+    } else {
+      check(r.state === "done" && r.out === at128.prints && r.err === "", `typed ${kind} at 128: ${JSON.stringify(r)}`);
+      ranRight += 1;
+    }
+    const at129 = await runSource(make(129).source);
+    check(at129.state === "failed" && codes(at129.diag).includes("P0002"), `typed ${kind} at 129: ${JSON.stringify(at129)}`);
+  }
+  for (const [kind, make] of parseKinds) {
+    const r = await runSource(make(128));
+    check(r.state === "failed" && !codes(r.diag).includes("P0002"), `5.1b's ${kind} at 128: ${JSON.stringify(r)}`);
+    const at129 = await runSource(make(129));
+    check(at129.state === "failed" && codes(at129.diag).includes("P0002"), `5.1b's ${kind} at 129: ${JSON.stringify(at129)}`);
+  }
+  console.log(
+    `playground: depth in the worker: ${2 * (typedKinds.length + parseKinds.length)} cases, no throw, ` +
+      `${ranRight} kinds ran right at 128, all P0002 at 129`,
+  );
+
+  // A long function body, then hello world, by the keys.
+  const ifs = `fn main() {\n    let x = 3\n    let mut y = 0\n${Array.from({ length: 10_000 }, (_, k) => `    if x > ${k % 7} { y = y + 1 }\n`).join("")}    println("\${y}")\n}\n`;
+  const long = await runSource(ifs);
+  check(long.state === "too-long" && long.note === TOO_LONG, `10,000 ifs: ${JSON.stringify(long)}`);
+  const again = await runSource(example("hello").source, "keys");
+  check(again.state === "done" && again.out === "Hello, World!\n", `hello after the overflow: ${JSON.stringify(again)}`);
+
+  // A loop that never ends: Stop, then the limit. The page answers while
+  // it runs, and the program's worker goes with its frame.
+  const loop = "fn main() {\n    let mut i = 0\n    while true {\n        i = i + 1\n    }\n}\n";
+  let slowest = 0;
+  async function answering(ms) {
+    const until = Date.now() + ms;
+    while (Date.now() < until) {
+      const t = Date.now();
+      await page.evaluate(() => document.getElementById("status").dataset.state);
+      slowest = Math.max(slowest, Date.now() - t);
+      await new Promise((r) => setTimeout(r, 100));
+    }
+  }
+  async function workersAre(n) {
+    const until = Date.now() + 5000;
+    while (workers.size !== n && Date.now() < until) await new Promise((r) => setTimeout(r, 50));
+    return workers.size === n;
+  }
+  const workerGone = () =>
+    page.waitForFunction(() => document.querySelector("#frame iframe") === null, null, { timeout: 5000 }).then(async () => {
+      check(await workersAre(0), "the program's worker outlived its frame");
+    });
+  check(await workersAre(0), "a program's worker outlived its Run");
+  await edit(loop);
+  runs += 1;
+  await page.click("#run");
+  await page.waitForFunction(() => document.getElementById("status").dataset.state === "running", null, { timeout: 30000 });
+  check(await workersAre(1), `the loop runs in ${workers.size} workers, not one`);
+  // A `write` from another window than the program's frame, here the
+  // page's own: the pane shows only the frame's messages.
+  await page.evaluate(() => window.postMessage({ kind: "write", fd: 1, text: "from another window\n" }, "*"));
+  await answering(1000);
+  check((await pane()).out === "", `another window's write reached the pane: ${JSON.stringify(await pane())}`);
+  await page.click("#stop");
+  check((await state()) === "stopped" && (await pane()).note === STOPPED, `Stop: ${JSON.stringify(await pane())}`);
+  await workerGone();
+  runs += 1;
+  await page.click("#run");
+  const limitStart = Date.now();
+  await page.waitForFunction(() => document.getElementById("status").dataset.state === "running", null, { timeout: 30000 });
+  await answering(9000);
+  await page.waitForFunction(() => document.getElementById("status").dataset.state === "stopped", null, { timeout: 15000 });
+  const limitMs = Date.now() - limitStart;
+  check((await pane()).note === RUN_LIMIT, `the limit: ${JSON.stringify(await pane())}`);
+  await workerGone();
+  check(slowest < 1000, `the page took ${slowest} ms to answer while the loop ran`);
+  console.log(`playground: the loop stopped by Stop, then by the limit after ${limitMs} ms; the page answered within ${slowest} ms`);
+
+  // The program's own network: none.
+  const fetching = `import dom\n\nasync fn main() {\n    match fetch("${origin}${PROBE}").await {\n        Ok(res) => println("fetched: \${res.status}")\n        Err(e) => println("failed: \${e.message}")\n    }\n}\n`;
+  const fetched = await runSource(fetching);
+  check(fetched.out.startsWith("failed: ") && fetched.err === "", `the program's fetch: ${JSON.stringify(fetched)}`);
+  await new Promise((r) => setTimeout(r, 500));
+  check(!requests.includes(PROBE), "the server saw the program's request");
+
+  // The program's output is text, never HTML.
+  const html = await runSource('fn main() {\n    println("<b>bold</b> &amp; <i>")\n}\n');
+  check(html.state === "done" && html.out === "<b>bold</b> &amp; <i>\n", `HTML as text: ${JSON.stringify(html)}`);
+  check((await page.locator("#output b, #output i").count()) === 0, "the program's output made elements in the pane");
+
+  // Every request one of the page's files, none to another host.
+  const strays = requests.filter((p) => !FILES.includes(p));
+  check(strays.length === 0, `requests for files not the page's: ${strays.join(", ")}`);
+  const away = sent.filter((u) => /^https?:/.test(u) && !u.startsWith(`${origin}/`));
+  check(away.length === 0, `requests to another host: ${away.join(", ")}`);
+  check(errors.length === 0, `the console has errors: ${errors.join("; ")}`);
+  const served = requests.length;
+
+  // A compiler that cannot be loaded: the worker's `load-error`, shown in
+  // the status line, and Run stays off.
+  const broken = await browser.newPage();
+  await broken.goto(`${origin}${BROKEN}/`);
+  await broken.waitForFunction(() => document.getElementById("status").dataset.state === "error", null, { timeout: 10000 });
+  const said = await broken.locator("#status").textContent();
+  check(said.startsWith("The compiler could not be loaded: CompileError") && (await broken.locator("#run").isDisabled()), `without the compiler: ${said}`);
+  console.log(`playground: without its compiler, the page says "${said}"`);
+  console.log(`playground: ${runs} Runs, ${served} requests, all for the page's files; ${Date.now() - started} ms in all`);
+} finally {
+  await browser.close();
+  server.close();
+}
diff --git a/tests/playground/depth.mjs b/tests/playground/depth.mjs
new file mode 100644
index 00000000..eaa7f575
--- /dev/null
+++ b/tests/playground/depth.mjs
@@ -0,0 +1,212 @@
+// The depth cases the playground's tests compile (spec
+// docs/superpowers/specs/2026-11-28-phase-6-1-the-playground-design.md
+// §5, tests 6 and 7), each a function from a depth `d` (at least 2) to a
+// source whose deepest level is `d`, as 5.1b's parser counts it
+// (`crates/nova-parser/tests/depth.rs`): the outermost expression, type or
+// pattern is level 0, so `d` levels are `d` constructs of the kind, each
+// inside the one before. At 128 each parses; at 129 each is P0002.
+//
+// `parseKinds` are depth.rs's 26 kinds as it writes them, which parse but
+// do not check (their names are unknown). `typedKinds` are 16 kinds that
+// check, build and run, each with what it prints at `d`; nested `fn` items
+// are E0900, as natively.
+
+const rep = (s, n) => s.repeat(n);
+const inBody = (body) => `fn f() {\n    ${body}\n}\n`;
+const main = (items, body) => `${items}fn main() {\n    ${body}\n}\n`;
+
+// Wrappers taken in turn, the `i`th one level `i`.
+function nest(wrappers, d) {
+  let open = "";
+  let close = "";
+  for (let i = 0; i < d; i++) {
+    const [o, c] = wrappers[i % wrappers.length];
+    open += o;
+    close = c + close;
+  }
+  return [open, close];
+}
+
+export const parseKinds = [
+  ["parentheses", (d) => inBody(`${rep("(", d)}leaf${rep(")", d)}`)],
+  ["blocks", (d) => inBody(`${rep("{ ", d)}leaf${rep(" }", d)}`)],
+  ["calls", (d) => inBody(`${rep("g(", d)}leaf${rep(")", d)}`)],
+  ["indexes", (d) => inBody(`${rep("a[", d)}leaf${rep("]", d)}`)],
+  ["arrays", (d) => inBody(`${rep("[", d)}leaf${rep("]", d)}`)],
+  ["record literals", (d) => inBody(`${rep("R { f: ", d)}leaf${rep(" }", d)}`)],
+  ["interpolation holes", (d) => inBody(`${rep('"${', d)}leaf${rep('}"', d)}`)],
+  ["closures", (d) => inBody(`${rep("|| ", d)}leaf`)],
+  ["returns", (d) => inBody(`${rep("return ", d)}leaf`)],
+  [
+    "prefix operators",
+    (d) => {
+      const ops = ["! ", "- ", "~ ", "* "];
+      let prefix = "";
+      for (let i = 0; i < d - 1; i++) prefix += ops[i % ops.length];
+      return inBody(`${prefix}&mut leaf`);
+    },
+  ],
+  ["a binary chain", (d) => inBody(`${rep("1 + ", d)}leaf`)],
+  ["a postfix chain", (d) => inBody(`a${rep(".x", d)}.leaf`)],
+  ["method calls", (d) => inBody(`a${rep(".f()", d)}.leaf()`)],
+  [
+    "calls after `.await` and tuple indexes",
+    (d) => {
+      const ops = [".await()", ".0()"];
+      let chain = "";
+      for (let i = 0; i < d; i++) chain += ops[i % ops.length];
+      return inBody(`a${chain}.leaf()`);
+    },
+  ],
+  ["assignments", (d) => inBody(`${rep("a = ", d)}leaf`)],
+  ["casts", (d) => inBody(`0${rep(" as Int", d - 1)} as Leaf`)],
+  ["ifs", (d) => inBody(`${rep("if c { ", d - 1)}if leaf { 0 } else { 0 }${rep(" } else { 0 }", d - 1)}`)],
+  ["an else-if chain", (d) => inBody(`if c { 0 }${rep(" else if c { 0 }", d - 2)} else if leaf { 0 } else { 0 }`)],
+  ["matches", (d) => inBody(`${rep("match c { _ => ", d - 1)}match leaf { _ => 0 }${rep(" }", d - 1)}`)],
+  ["whiles", (d) => inBody(`${rep("while c { ", d - 1)}while leaf { 0 }${rep(" }", d - 1)}`)],
+  ["fors", (d) => inBody(`${rep("for x in c { ", d - 1)}for leaf in c { 0 }${rep(" }", d - 1)}`)],
+  ["items in blocks", (d) => inBody(`${rep("fn g() { ", d)}leaf${rep(" }", d)}`)],
+  [
+    "types",
+    (d) => {
+      const [open, close] = nest(
+        [["Vec<", ">"], ["[", "]"], ["(", ", Int)"], ["&", ""], ["*mut ", ""], ["fn(", ") -> Int"]],
+        d,
+      );
+      return `fn f(x: ${open}Leaf${close}) {}\n`;
+    },
+  ],
+  ["optional types", (d) => inBody(`let x: Int${rep("?", d + 1)}\n    leaf`)],
+  [
+    "patterns",
+    (d) => {
+      const [open, close] = nest(
+        [["S(", ")"], ["(", ", 0)"], ["[", "]"], ["R { f: ", " }"], ["m::S(", ")"], ["a @ ", ""]],
+        d,
+      );
+      return inBody(`let ${open}leaf${close} = 0`);
+    },
+  ],
+  [
+    "mixed expressions",
+    (d) => {
+      // depth.rs's generator, on 64-bit wrapping arithmetic as `usize` is
+      // there.
+      const wrappers = [
+        ["(", ")"],
+        ["{ ", " }"],
+        ["g(", ")"],
+        ["a[", "]"],
+        ["[", "]"],
+        ["!", ""],
+        ["1 + ", ""],
+        ["|| ", ""],
+        ["if c { ", " } else { 0 }"],
+        ["match c { _ => ", " }"],
+        ["R { f: ", " }"],
+      ];
+      const mask = (1n << 64n) - 1n;
+      let state = 7n;
+      let last = 0;
+      let open = "";
+      let close = "";
+      for (let i = 0; i < d - 1; i++) {
+        state = (state * 6364136223846793005n + 1442695040888963407n) & mask;
+        let w = Number((state >> 33n) % BigInt(wrappers.length));
+        if (last === 5 && w === 6) w = 0;
+        last = w;
+        open += wrappers[w][0];
+        close = wrappers[w][1] + close;
+      }
+      return inBody(`${open}(leaf)${close}`);
+    },
+  ],
+];
+
+// `{ source, prints }`, or `{ source, code }` for a kind the compiler
+// refuses at every depth.
+const runs = (source, prints) => ({ source, prints });
+
+export const typedKinds = [
+  ["parentheses", (d) => runs(main("", `let leaf = 1\n    let x = ${rep("(", d)}leaf${rep(")", d)}\n    println("\${x}")`), "1\n")],
+  ["blocks", (d) => runs(main("", `let leaf = 2\n    let x = ${rep("{ ", d)}leaf${rep(" }", d)}\n    println("\${x}")`), "2\n")],
+  [
+    "calls",
+    (d) =>
+      runs(main("fn id(n: Int) -> Int { n }\n\n", `let leaf = 3\n    let x = ${rep("id(", d)}leaf${rep(")", d)}\n    println("\${x}")`), "3\n"),
+  ],
+  [
+    "arrays",
+    (d) => runs(main("", `let leaf = 4\n    let x = ${rep("[", d)}leaf${rep("]", d)}\n    println("\${x.len()}")`), "1\n"),
+  ],
+  [
+    "interpolation holes",
+    (d) => runs(main("", `let leaf = "deep"\n    let x = ${rep('"${', d)}leaf${rep('}"', d)}\n    println(x)`), "deep\n"),
+  ],
+  ["closures", (d) => runs(main("", `let leaf = 5\n    let x = ${rep("|| ", d)}leaf\n    println("made")`), "made\n")],
+  [
+    "prefix minus",
+    (d) => runs(main("", `let leaf = 6\n    let x = ${rep("- ", d)}leaf\n    println("\${x}")`), `${d % 2 === 0 ? 6 : -6}\n`),
+  ],
+  ["a binary chain", (d) => runs(main("", `let leaf = 7\n    let x = ${rep("1 + ", d)}leaf\n    println("\${x}")`), `${d + 7}\n`)],
+  [
+    "method calls",
+    (d) =>
+      runs(
+        main(
+          "record Box { n: Int }\n\nimpl Box {\n    fn same(self) -> Box { self }\n    fn leaf(self) -> Int { self.n }\n}\n\n",
+          `let b = Box { n: 8 }\n    let x = b${rep(".same()", d)}.leaf()\n    println("\${x}")`,
+        ),
+        "8\n",
+      ),
+  ],
+  [
+    "ifs",
+    (d) =>
+      runs(
+        main("", `let c = true\n    let leaf = true\n    let x = ${rep("if c { ", d - 1)}if leaf { 9 } else { 0 }${rep(" } else { 0 }", d - 1)}\n    println("\${x}")`),
+        "9\n",
+      ),
+  ],
+  [
+    "an else-if chain",
+    (d) =>
+      runs(
+        main("", `let c = false\n    let leaf = true\n    let x = if c { 0 }${rep(" else if c { 0 }", d - 2)} else if leaf { 10 } else { 0 }\n    println("\${x}")`),
+        "10\n",
+      ),
+  ],
+  [
+    "matches",
+    (d) =>
+      runs(
+        main("", `let c = 0\n    let leaf = 1\n    let x = ${rep("match c { _ => ", d - 1)}match leaf { _ => 11 }${rep(" }", d - 1)}\n    println("\${x}")`),
+        "11\n",
+      ),
+  ],
+  [
+    "whiles",
+    (d) =>
+      runs(
+        main("", `let c = false\n    let leaf = false\n    ${rep("while c { ", d - 1)}while leaf { }${rep(" }", d - 1)}\n    println("looped")`),
+        "looped\n",
+      ),
+  ],
+  [
+    "items in blocks",
+    (d) => ({ source: main("", `${rep("fn g() { ", d)}leaf()${rep(" }", d)}\n    println("nested")`), code: "E0900" }),
+  ],
+  [
+    "types",
+    (d) =>
+      runs(main(`fn first(v: ${rep("Vec<", d)}Int${rep(">", d)}) -> Int { v.len() }\n\n`, `println("typed")`), "typed\n"),
+  ],
+  [
+    "tuple patterns",
+    (d) =>
+      runs(
+        main("", `let ${rep("(", d)}leaf${rep(", _)", d)} = ${rep("(", d)}12${rep(", 0)", d)}\n    println("\${leaf}")`),
+        "12\n",
+      ),
+  ],
+];
diff --git a/tests/playground/node.mjs b/tests/playground/node.mjs
new file mode 100644
index 00000000..6fae17de
--- /dev/null
+++ b/tests/playground/node.mjs
@@ -0,0 +1,194 @@
+// The playground's compiler under Node (spec
+// docs/superpowers/specs/2026-11-28-phase-6-1-the-playground-design.md
+// §5, test 6), run by CI's Playground job on the page `build.mjs` built:
+//
+//     node tests/playground/node.mjs <page>
+//
+// It loads the shipped module, `<page>/nova_playground.wasm`, through the
+// page's own `compiler.js`, and checks: a fresh instance's memory is over
+// 4 MiB (the shadow stack `build.rs` sets); each console example of
+// `<page>/examples.json` compiles and, run by `init({ wasm, print })` from
+// a `data:` import, prints its expected text, with nothing on standard
+// error; `page` is set for the counter alone; type_error's diagnostics and
+// error count; the ABI keeps `compile`'s buffers until the next compile;
+// the depth cases of `depth.mjs` at 128 (no throw, each typed kind's
+// output, nested `fn` items E0900) and 129 (P0002); 10,000 `if`s in a row
+// are `too-long`, and hello world compiles on the next instance; 10,000
+// `while` loops meet the locals limit; `tooLong` calls a panic's throw
+// internal; and `build.mjs` fails at its limit and at its two guards, the
+// runner's on each of its two patterns. It prints the figures. It reads
+// `<page>`, this directory and `tools/playground/` (`build.mjs` reads the
+// fixed list's files), and writes only in two directories under the
+// system's temporary directory, `nova-playground-test-limit` and
+// `nova-playground-test-guards`, each removed after.
+
+import assert from "node:assert/strict";
+import { spawnSync } from "node:child_process";
+import { randomBytes } from "node:crypto";
+import { copyFileSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
+import { tmpdir } from "node:os";
+import { join, resolve } from "node:path";
+import { fileURLToPath, pathToFileURL } from "node:url";
+import { parseKinds, typedKinds } from "./depth.mjs";
+
+const started = performance.now();
+if (process.argv.length !== 3) throw new Error("usage: node tests/playground/node.mjs <page>");
+const page = resolve(process.argv[2]);
+const { Compiler, tooLong } = await import(pathToFileURL(join(page, "compiler.js")).href);
+const examples = JSON.parse(readFileSync(join(page, "examples.json"), "utf8"));
+const example = (name) => examples.find((e) => e.name === name);
+
+const loadStart = performance.now();
+const compiler = await Compiler.load(readFileSync(join(page, "nova_playground.wasm")));
+const loadMs = performance.now() - loadStart;
+const fresh = compiler.memoryBytes();
+assert.ok(fresh > 4 << 20, `a fresh instance's memory is ${fresh} bytes, not over 4 MiB`);
+
+// Run a compiled program as the page's runner does: `app.js` imported from
+// its text, a fresh module each time, every write taken by `print`.
+let runs = 0;
+async function run({ js, wasm }) {
+  runs += 1;
+  const text = `${js}\n// run ${runs}\n`;
+  const { default: init } = await import(`data:text/javascript;base64,${Buffer.from(text).toString("base64")}`);
+  const out = ["", "", ""];
+  await init({ wasm, print: (fd, s) => (out[fd] += s) });
+  return { stdout: out[1], stderr: out[2] };
+}
+
+const codes = (text) => [...new Set(Array.from(text.matchAll(/error\[([A-Z]\d{4})\]/g), (m) => m[1]))];
+const ms = (x) => `${x.toFixed(1)} ms`;
+
+// The fixed list.
+const figures = [];
+for (const { name, source, expected } of examples) {
+  const r = await compiler.compile(source);
+  figures.push(`${name} ${ms(r.ms)}`);
+  if (name === "type_error") {
+    assert.equal(r.kind, "failed", `type_error: ${r.kind}`);
+    assert.equal(r.errors, 1, "type_error's error count");
+    assert.equal(`${r.text}Error: could not compile due to 1 previous error\n`, expected, "type_error's diagnostics, nova run's less its last line");
+    continue;
+  }
+  assert.equal(r.kind, "compiled", `${name}: ${r.kind} ${r.text ?? ""}`);
+  assert.equal(r.page, name === "counter", `${name}: page is ${r.page}`);
+  if (r.page) continue;
+  const { stdout, stderr } = await run(r);
+  assert.equal(stdout, expected, `${name}'s output`);
+  assert.equal(stderr, "", `${name}'s standard error`);
+}
+
+// The ABI's promise (`abi.rs`): what `compile` returns lives until the next
+// compile, so memory the caller allocates and fills meanwhile leaves
+// `app.wasm` as it was. `compiler.js` copies each buffer at once, so only
+// the ABI's own calls show it.
+const ex = compiler.exports;
+const helloBytes = new TextEncoder().encode(example("hello").source);
+const sourceAt = ex.alloc(helloBytes.length);
+new Uint8Array(ex.memory.buffer, sourceAt, helloBytes.length).set(helloBytes);
+const wordsAt = ex.compile(sourceAt, helloBytes.length);
+ex.dealloc(sourceAt, helloBytes.length);
+// A word, read afresh each time: an allocation may grow the memory.
+const word = (i) => new Uint32Array(ex.memory.buffer, wordsAt, 9)[i];
+assert.equal(word(0), 0, "hello's status through the ABI");
+const appWasm = new Uint8Array(ex.memory.buffer, word(1), word(2)).slice();
+for (let k = 0; k < 64; k += 1) {
+  const at = ex.alloc(64 << 10);
+  new Uint8Array(ex.memory.buffer, at, 64 << 10).fill(0xaa);
+}
+assert.deepEqual(new Uint8Array(ex.memory.buffer, word(1), word(2)), appWasm, "app.wasm changed before the next compile");
+
+// The depth cases: no throw at 128, P0002 at 129.
+let ran = 0;
+for (const [kind, make] of typedKinds) {
+  const at128 = make(128);
+  const r = await compiler.compile(at128.source);
+  if (at128.code !== undefined) {
+    assert.equal(r.kind, "failed", `typed ${kind} at 128: ${r.kind}`);
+    assert.deepEqual(codes(r.text), [at128.code], `typed ${kind} at 128: ${r.text}`);
+  } else {
+    assert.equal(r.kind, "compiled", `typed ${kind} at 128: ${r.kind} ${r.text ?? ""}`);
+    assert.deepEqual(await run(r), { stdout: at128.prints, stderr: "" }, `typed ${kind} at 128`);
+    ran += 1;
+  }
+}
+for (const [kind, make] of parseKinds) {
+  const r = await compiler.compile(make(128));
+  assert.ok(r.kind === "failed" || r.kind === "compiled", `5.1b's ${kind} at 128: ${r.kind} ${r.text ?? ""}`);
+  if (r.kind === "failed") assert.ok(!codes(r.text).includes("P0002"), `5.1b's ${kind} at 128: ${r.text}`);
+}
+const kinds = [...typedKinds.map(([k, make]) => [`typed ${k}`, (d) => make(d).source]), ...parseKinds];
+for (const [kind, make] of kinds) {
+  const r = await compiler.compile(make(129));
+  assert.equal(r.kind, "failed", `${kind} at 129: ${r.kind}`);
+  assert.ok(codes(r.text).includes("P0002"), `${kind} at 129: ${r.text}`);
+}
+
+// Long function bodies: the compiler's stack, then the locals limit.
+const ifs = (n) =>
+  `fn main() {\n    let x = 3\n    let mut y = 0\n${Array.from({ length: n }, (_, k) => `    if x > ${k % 7} { y = y + 1 }\n`).join("")}    println("\${y}")\n}\n`;
+const whiles = (n) =>
+  `fn main() {\n    let mut y = 0\n${Array.from({ length: n }, () => "    let mut i = 0\n    while i < 1 {\n        i = i + 1\n        y = y + 1\n    }\n").join("")}    println("\${y}")\n}\n`;
+const long = await compiler.compile(ifs(10_000));
+assert.equal(long.kind, "too-long", `10,000 ifs: ${long.kind} ${long.text ?? ""}`);
+assert.equal(compiler.memoryBytes(), fresh, "after the overflow, the instance is not a fresh one");
+const after = await compiler.compile(example("hello").source);
+assert.equal(after.kind, "compiled", `hello after the overflow: ${after.kind}`);
+assert.deepEqual(await run(after), { stdout: "Hello, World!\n", stderr: "" }, "hello after the overflow");
+const locals = await compiler.compile(whiles(10_000));
+assert.equal(locals.kind, "failed", `10,000 whiles: ${locals.kind}`);
+assert.equal(locals.errors, 1, "10,000 whiles' error count");
+assert.match(locals.text, /^Error: function `main` needs \d+ locals, but WebAssembly allows 50000\n$/m);
+
+// The classification itself: a throw with a panic's message is internal,
+// whatever the throw.
+assert.equal(tooLong(new RangeError("Maximum call stack size exceeded"), ""), true, "V8's overflow is too-long");
+assert.equal(tooLong(new WebAssembly.RuntimeError("memory access out of bounds"), ""), true, "the shadow stack's");
+assert.equal(tooLong(new RangeError("Maximum call stack size exceeded"), "panicked at x"), false, "a panic is internal");
+assert.equal(tooLong(new WebAssembly.RuntimeError("unreachable"), ""), false, "another trap is internal");
+
+// The build's limit (B12): `build.mjs` fails on a module of 5,000,000
+// bytes or more gzipped; random bytes do not compress.
+const tmp = join(tmpdir(), "nova-playground-test-limit");
+rmSync(tmp, { recursive: true, force: true });
+mkdirSync(tmp, { recursive: true });
+writeFileSync(join(tmp, "big.wasm"), randomBytes(5_000_000));
+const build = fileURLToPath(new URL("../../tools/playground/build.mjs", import.meta.url));
+const limit = spawnSync(process.execPath, [build, join(tmp, "big.wasm"), join(tmp, "page")], { encoding: "utf8" });
+rmSync(tmp, { recursive: true, force: true });
+assert.equal(limit.status, 1, `build.mjs on 5,000,000 random bytes exits ${limit.status}: ${limit.stderr}`);
+assert.match(limit.stderr, /at or over the limit of 5,000,000/, "build.mjs's message");
+
+// The build's guards: a runner closing its script element or opening an
+// HTML comment, and an `index.html` without its one placeholder, each stop
+// it, on a copy of the page's files with no examples: only the guard fails.
+const guards = join(tmpdir(), "nova-playground-test-guards");
+const tools = fileURLToPath(new URL("../../tools/playground/", import.meta.url));
+for (const [file, what, edit, message] of [
+  ["runner.js", "a runner closing its script element", (text) => `${text}// </script>\n`, /runner\.js may not hold a closing script tag/],
+  ["runner.js", "a runner opening an HTML comment", (text) => `${text}// <!--\n`, /runner\.js may not hold a closing script tag or `<!--`/],
+  ["index.html", "an index.html without its placeholder", (text) => text.replace("sha256-RUNNER_HASH", "sha256-"), /index\.html: no single sha256-RUNNER_HASH/],
+]) {
+  rmSync(guards, { recursive: true, force: true });
+  const copy = join(guards, "tools", "playground");
+  mkdirSync(copy, { recursive: true });
+  for (const name of ["build.mjs", "index.html", "style.css", "page.js", "compiler.js", "worker.js", "runner.js"]) {
+    copyFileSync(join(tools, name), join(copy, name));
+  }
+  writeFileSync(join(copy, "examples.txt"), "");
+  writeFileSync(join(copy, file), edit(readFileSync(join(copy, file), "utf8")));
+  writeFileSync(join(guards, "empty.wasm"), "");
+  const guarded = spawnSync(process.execPath, [join(copy, "build.mjs"), join(guards, "empty.wasm"), join(guards, "page")], {
+    encoding: "utf8",
+  });
+  assert.equal(guarded.status, 1, `build.mjs with ${what} exits ${guarded.status}: ${guarded.stderr}`);
+  assert.match(guarded.stderr, message, `build.mjs's guard against ${what}`);
+}
+rmSync(guards, { recursive: true, force: true });
+
+console.log(
+  `playground (Node ${process.version}): loaded in ${ms(loadMs)}, fresh memory ${fresh} bytes; ` +
+    `compiles: ${figures.join(", ")}; depth: ${typedKinds.length + parseKinds.length} kinds, ${ran} ran right at 128, ` +
+    `all P0002 at 129; 10,000 ifs too long in ${ms(long.ms)}, then hello; 10,000 whiles at the locals limit; ` +
+    `${ms(performance.now() - started)} in all`,
+);
````

- [ ] **Step 3: The code.** `patch_block t3-code`.

<!-- patch t3-code -->
````diff
diff --git a/tools/playground/build.mjs b/tools/playground/build.mjs
new file mode 100644
index 00000000..3047bdb9
--- /dev/null
+++ b/tools/playground/build.mjs
@@ -0,0 +1,105 @@
+// Build the playground's page (spec
+// docs/superpowers/specs/2026-11-28-phase-6-1-the-playground-design.md
+// §3.6), on Node's built-in modules alone:
+//
+//     node tools/playground/build.mjs <compiler.wasm> <out> [--wasm-opt]
+//
+// `<compiler.wasm>` is `nova-playground` built for wasm32-unknown-unknown
+// with `--profile playground`. The build copies the page's files into
+// `<out>`, the module as `nova_playground.wasm` (through binaryen's
+// `wasm-opt`, from `PATH`, with `--wasm-opt`), writes the runner's hash
+// into `index.html`'s policy, and writes `examples.json` from
+// `examples.txt`, reading each text where it lives, so the sources are
+// kept once. It prints the module's sizes, raw, optimised and gzipped
+// (zlib's level 9, as `tests/browser/spa.mjs` measures), and fails at
+// 5,000,000 bytes gzipped (B12). Every URL in the page is relative.
+
+import { execFileSync } from "node:child_process";
+import { createHash } from "node:crypto";
+import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
+import { dirname, join, resolve } from "node:path";
+import { fileURLToPath } from "node:url";
+import { gzipSync } from "node:zlib";
+
+const LIMIT = 5_000_000;
+// Stable's wasm32 features beyond binaryen's defaults, which binaryen
+// refuses in its input unless they are enabled (as
+// `crates/nova-cli/src/bundle.rs` enables bulk memory for `nova`'s own).
+const WASM_OPT = [
+  "-Oz",
+  "--enable-bulk-memory",
+  "--enable-multivalue",
+  "--enable-nontrapping-float-to-int",
+  "--enable-reference-types",
+];
+const FILES = ["index.html", "style.css", "page.js", "compiler.js", "worker.js", "runner.js"];
+
+const here = dirname(fileURLToPath(import.meta.url));
+const root = resolve(here, "..", "..");
+
+const args = process.argv.slice(2);
+const wasmOpt = args.includes("--wasm-opt");
+const paths = args.filter((a) => a !== "--wasm-opt");
+if (paths.length !== 2 || args.length - paths.length > 1) {
+  console.error("usage: node tools/playground/build.mjs <compiler.wasm> <out> [--wasm-opt]");
+  process.exit(2);
+}
+const [input, out] = paths.map((p) => resolve(p));
+mkdirSync(out, { recursive: true });
+
+// The module.
+const raw = readFileSync(input);
+const shipped = join(out, "nova_playground.wasm");
+if (wasmOpt) {
+  execFileSync("wasm-opt", [...WASM_OPT, input, "-o", shipped], { stdio: "inherit" });
+} else {
+  writeFileSync(shipped, raw);
+}
+const module = readFileSync(shipped);
+const gzipped = gzipSync(module, { level: 9 }).length;
+
+// The runner goes inside a script element of each Run's `srcdoc`, so it
+// may not close it or open an HTML comment; the HTML parser turns CRLF
+// into LF there, so its hash is taken over LF line ends, as it is copied.
+const runner = readFileSync(join(here, "runner.js"), "utf8").replace(/\r\n/g, "\n");
+if (/<\/script|<!--/i.test(runner)) throw new Error("runner.js may not hold a closing script tag or `<!--`");
+const hash = createHash("sha256").update(runner, "utf8").digest("base64");
+
+for (const name of FILES) {
+  let text = readFileSync(join(here, name), "utf8");
+  if (name === "runner.js") text = runner;
+  if (name === "index.html") {
+    if (text.split("sha256-RUNNER_HASH").length !== 2) throw new Error("index.html: no single sha256-RUNNER_HASH");
+    text = text.replace("sha256-RUNNER_HASH", `sha256-${hash}`);
+  }
+  writeFileSync(join(out, name), text);
+}
+
+// examples.json, from the fixed list: `name | label | source | expected`,
+// each path from the repository's root, `-` for no expected text.
+const examples = [];
+for (const line of readFileSync(join(here, "examples.txt"), "utf8").split(/\r?\n/)) {
+  if (line.trim() === "" || line.startsWith("#")) continue;
+  const fields = line.split(" | ");
+  if (fields.length !== 4) throw new Error(`examples.txt: not four fields: ${line}`);
+  const [name, label, source, expected] = fields.map((f) => f.trim());
+  examples.push({
+    name,
+    label,
+    source: readFileSync(join(root, source), "utf8"),
+    expected: expected === "-" ? null : readFileSync(join(root, expected), "utf8"),
+  });
+}
+writeFileSync(join(out, "examples.json"), `${JSON.stringify(examples, null, 1)}\n`);
+
+const n = (x) => x.toLocaleString("en-US");
+console.log(`the playground's page in ${out}: ${FILES.length + 2} files, ${examples.length} examples`);
+console.log(
+  `nova_playground.wasm: ${n(raw.length)} bytes raw; ` +
+    (wasmOpt ? `${n(module.length)} bytes after wasm-opt ${WASM_OPT.join(" ")}; ` : "wasm-opt not run; ") +
+    `${n(gzipped)} bytes gzipped (zlib level 9), the limit ${n(LIMIT)}`,
+);
+if (gzipped >= LIMIT) {
+  console.error(`nova_playground.wasm is ${n(gzipped)} bytes gzipped, at or over the limit of ${n(LIMIT)}`);
+  process.exit(1);
+}
diff --git a/tools/playground/compiler.js b/tools/playground/compiler.js
new file mode 100644
index 00000000..41479e4d
--- /dev/null
+++ b/tools/playground/compiler.js
@@ -0,0 +1,108 @@
+// The playground's compiler driver (spec
+// docs/superpowers/specs/2026-11-28-phase-6-1-the-playground-design.md
+// §3.6, §3.7), shared by the page's worker (`worker.js`) and the Node test
+// (`tests/playground/node.mjs`): it compiles the module `nova-playground`
+// once, instantiates it, and calls its C ABI (`crates/nova-playground/src/abi.rs`):
+// `alloc` and `dealloc` for the source's bytes, `compile`, which returns
+// nine words, and `panic_info`, two words a panic hook fills.
+//
+// A throw out of `compile` leaves the instance past use. It is classified
+// (§3.7): a `RangeError` about the call stack, or an out-of-bounds trap
+// with no panic message, is the compiler running out of stack on a long
+// function body, `too-long`; anything else is `internal`. Either way the
+// next compile runs on a fresh instance of the module already compiled.
+
+const encoder = new TextEncoder();
+const decoder = new TextDecoder();
+
+// The words `compile` returns: the status, then `app.wasm`'s, `app.js`'s
+// and the text's address and length, the error count, and `page`.
+const STATUS = 0;
+const WASM = 1;
+const JS = 3;
+const TEXT = 5;
+const ERRORS = 7;
+const PAGE = 8;
+
+// Whether a throw out of `compile`, with the panic message `panic` ("" if
+// none), is the stack running out on a long function body (§3.7): V8's own
+// stack, or Rust's shadow stack, which ends in an out-of-bounds access.
+export function tooLong(error, panic) {
+  if (panic !== "") return false;
+  if (error instanceof RangeError) return /call stack/i.test(error.message);
+  if (error instanceof WebAssembly.RuntimeError) return /memory access out of bounds/i.test(error.message);
+  return false;
+}
+
+export class Compiler {
+  // The compiler from the module's bytes, compiled once, whatever the
+  // MIME type they were served with.
+  static async load(bytes) {
+    const module = await WebAssembly.compile(bytes);
+    const compiler = new Compiler(module);
+    await compiler.instantiate();
+    return compiler;
+  }
+
+  constructor(module) {
+    this.module = module;
+    this.exports = null;
+    this.panicAt = 0;
+  }
+
+  // A fresh instance of the module; the address of `panic_info`'s two
+  // words is taken now, since a trapped instance is never called again.
+  async instantiate() {
+    const instance = await WebAssembly.instantiate(this.module, {});
+    this.exports = instance.exports;
+    this.panicAt = this.exports.panic_info();
+  }
+
+  // The instance's linear memory, in bytes.
+  memoryBytes() {
+    return this.exports.memory.buffer.byteLength;
+  }
+
+  // The last panic's message, read from memory: "" if there was none.
+  panicMessage() {
+    const { buffer } = this.exports.memory;
+    const [at, len] = new Uint32Array(buffer, this.panicAt, 2);
+    return len === 0 ? "" : decoder.decode(new Uint8Array(buffer, at, len));
+  }
+
+  // Compile `source`: `{ kind: "compiled", wasm, js, page, warnings }`,
+  // `{ kind: "failed", text, errors }`, `{ kind: "too-long" }` or
+  // `{ kind: "internal", text }`, each with `ms`, the compile's time.
+  async compile(source) {
+    const ex = this.exports;
+    const bytes = encoder.encode(source);
+    const at = ex.alloc(bytes.length);
+    new Uint8Array(ex.memory.buffer, at, bytes.length).set(bytes);
+    const start = performance.now();
+    let words;
+    try {
+      words = ex.compile(at, bytes.length);
+    } catch (error) {
+      const ms = performance.now() - start;
+      const panic = this.panicMessage();
+      await this.instantiate();
+      if (tooLong(error, panic)) return { kind: "too-long", ms };
+      return { kind: "internal", text: panic !== "" ? panic : `${error.name}: ${error.message}`, ms };
+    }
+    const ms = performance.now() - start;
+    ex.dealloc(at, bytes.length);
+    const { buffer } = ex.memory;
+    const w = new Uint32Array(buffer, words, 9);
+    // Copies: the buffers live only until the next compile.
+    const bytesAt = (i) => new Uint8Array(buffer, w[i], w[i + 1]).slice();
+    const textAt = (i) => decoder.decode(new Uint8Array(buffer, w[i], w[i + 1]));
+    switch (w[STATUS]) {
+      case 0:
+        return { kind: "compiled", wasm: bytesAt(WASM), js: textAt(JS), page: w[PAGE] === 1, warnings: textAt(TEXT), ms };
+      case 1:
+        return { kind: "failed", text: textAt(TEXT), errors: w[ERRORS], ms };
+      default:
+        return { kind: "internal", text: textAt(TEXT), ms };
+    }
+  }
+}
diff --git a/tools/playground/index.html b/tools/playground/index.html
new file mode 100644
index 00000000..b7d63457
--- /dev/null
+++ b/tools/playground/index.html
@@ -0,0 +1,37 @@
+<!doctype html>
+<html lang="en">
+<head>
+<meta charset="utf-8">
+<!-- The page's own policy (spec
+docs/superpowers/specs/2026-11-28-phase-6-1-the-playground-design.md
+§3.6). Each Run's frame obeys it as well as its own, so it admits the
+runner by its hash, which `build.mjs` writes in place of RUNNER_HASH;
+`blob:` scripts and workers, which the frame loads `app.js` from; and
+'wasm-unsafe-eval', for the program's module. Its compiler worker is a
+file of the page's own. -->
+<meta http-equiv="Content-Security-Policy" content="default-src 'none'; script-src 'self' 'sha256-RUNNER_HASH' blob: 'wasm-unsafe-eval'; worker-src 'self' blob:; connect-src 'self'; style-src 'self'; base-uri 'none'; form-action 'none'">
+<meta name="viewport" content="width=device-width, initial-scale=1">
+<meta name="color-scheme" content="light dark">
+<title>Nova playground</title>
+<link rel="stylesheet" href="style.css">
+<script type="module" src="page.js"></script>
+</head>
+<body>
+<header>
+  <h1>Nova playground</h1>
+  <div class="controls">
+    <label>Example <select id="examples"></select></label>
+    <button id="run" type="button" disabled title="Ctrl+Enter or Cmd+Enter in the editor">Run</button>
+    <button id="stop" type="button" disabled>Stop</button>
+  </div>
+  <p id="status" role="status" data-state="loading" data-run="0">Loading the compiler…</p>
+</header>
+<main>
+  <textarea id="editor" aria-label="The program" spellcheck="false" autocomplete="off" autocapitalize="off" wrap="off"></textarea>
+  <section class="result" aria-label="The program's output">
+    <pre id="output"></pre>
+    <div id="frame" hidden></div>
+  </section>
+</main>
+</body>
+</html>
diff --git a/tools/playground/page.js b/tools/playground/page.js
new file mode 100644
index 00000000..ead07699
--- /dev/null
+++ b/tools/playground/page.js
@@ -0,0 +1,266 @@
+// The playground's page (spec
+// docs/superpowers/specs/2026-11-28-phase-6-1-the-playground-design.md
+// §3.6, §3.7): the compiler in a worker (`worker.js`), each Run's program
+// in a fresh sandboxed iframe (`runner.js`), the limits, Stop, and the
+// page's messages. Nothing is stored, and nothing is read from the URL.
+//
+// The status line carries what the tests read: `data-state` (loading,
+// ready, compiling, running, waiting, done, failed, too-long, internal,
+// stopped, error), `data-run` (the Runs so far), `data-ready-ms` (when
+// the compiler was first ready, in milliseconds since navigation) and
+// `data-compile-ms` (the last compile's time in the worker).
+
+const RUN_LIMIT_MS = 10_000;
+const COMPILE_LIMIT_MS = 30_000;
+
+const MESSAGES = {
+  internal:
+    "The compiler failed on this program: an internal error, a bug in Nova. Please report it with the program. The compiler said:",
+  runLimit: "Stopped: the program was still running after 10 seconds.",
+  stopped: "Stopped.",
+  compileLimit: "The compiler took more than 30 seconds and was restarted.",
+};
+
+const $ = (id) => document.getElementById(id);
+const editor = $("editor");
+const examples = $("examples");
+const runButton = $("run");
+const stopButton = $("stop");
+const status = $("status");
+const output = $("output");
+const frameBox = $("frame");
+
+let runner = "";
+let worker = null;
+let ready = false;
+// The Runs so far; each Run's number is its compile's id.
+let runs = 0;
+// The compile in flight: its id and its time limit.
+let compiling = null;
+// The program's frame, whether it draws there, what it is to run, and its
+// time limit.
+let frame = null;
+let drawing = false;
+let program = null;
+let runTimer = null;
+
+// The compiler is ready, the runner's text is here, and no compile is in
+// flight.
+function canRun() {
+  return ready && runner !== "" && compiling === null;
+}
+
+function setStatus(state, text) {
+  status.dataset.state = state;
+  status.textContent = text;
+  runButton.disabled = !canRun();
+  stopButton.disabled = compiling === null && frame === null;
+}
+
+// A piece of the output pane, as text: `out` and `err` the program's
+// standard output and error, `diag` diagnostics, `note` the page's own.
+function show(kind, text) {
+  const span = document.createElement("span");
+  span.className = kind;
+  span.textContent = text;
+  output.append(span);
+  return span;
+}
+
+function note(text) {
+  show("note", `${text}\n`);
+}
+
+function tooLong() {
+  const span = show("note", "");
+  const code = document.createElement("code");
+  code.textContent = "nova build --target wasm";
+  span.append(
+    "The playground's compiler ran out of stack on this program: one of its functions is probably too long for the compiler in the browser. Splitting it into smaller functions should help, and ",
+    code,
+    " compiles it as it is on your own machine.\n",
+  );
+}
+
+// The compiler's worker, started afresh after a compile past its limit or
+// stopped.
+function startWorker() {
+  ready = false;
+  const w = new Worker("worker.js", { type: "module" });
+  w.onmessage = ({ data }) => {
+    if (w !== worker) return;
+    if (data.kind === "ready") {
+      ready = true;
+      if (status.dataset.readyMs === undefined) status.dataset.readyMs = performance.now().toFixed(1);
+      if (status.dataset.state === "loading") setStatus("ready", `Ready: the compiler loaded in ${Math.round(data.ms)} ms.`);
+      else setStatus(status.dataset.state, status.textContent);
+    } else if (data.kind === "load-error") {
+      setStatus("error", `The compiler could not be loaded: ${data.text}`);
+    } else if (compiling !== null && data.id === compiling.id) {
+      clearTimeout(compiling.timer);
+      compiling = null;
+      compiled(data);
+    }
+  };
+  w.onerror = (event) => {
+    if (w === worker) setStatus("error", `The compiler could not be loaded: ${event.message ?? "the worker failed"}`);
+  };
+  worker = w;
+}
+
+function replaceWorker() {
+  clearTimeout(compiling.timer);
+  compiling = null;
+  worker.terminate();
+  startWorker();
+}
+
+function run() {
+  if (!canRun()) return;
+  stopProgram();
+  output.replaceChildren();
+  runs += 1;
+  status.dataset.run = String(runs);
+  const id = runs;
+  compiling = {
+    id,
+    timer: setTimeout(() => {
+      replaceWorker();
+      note(MESSAGES.compileLimit);
+      setStatus("stopped", "The compiler was restarted.");
+    }, COMPILE_LIMIT_MS),
+  };
+  setStatus("compiling", "Compiling…");
+  worker.postMessage({ id, source: editor.value });
+}
+
+function compiled(result) {
+  status.dataset.compileMs = result.ms.toFixed(1);
+  const ms = `${Math.round(result.ms)} ms`;
+  switch (result.kind) {
+    case "compiled":
+      if (result.warnings !== "") show("diag", result.warnings);
+      startProgram(result);
+      setStatus("running", `Compiled in ${ms}; running.`);
+      break;
+    case "failed":
+      show("diag", result.text);
+      show("diag", `could not compile due to ${result.errors} previous error${result.errors === 1 ? "" : "s"}\n`);
+      setStatus("failed", `Failed to compile in ${ms}.`);
+      break;
+    case "too-long":
+      tooLong();
+      setStatus("too-long", `The compiler ran out of stack after ${ms}.`);
+      break;
+    default:
+      note(MESSAGES.internal);
+      show("err", `${result.text}\n`);
+      setStatus("internal", `The compiler failed after ${ms}.`);
+  }
+}
+
+// A fresh frame for the program: an opaque origin (`allow-scripts` and no
+// `allow-same-origin`), its own policy, `<div id="app">` and the runner.
+function startProgram({ js, wasm, page }) {
+  const nonce = Array.from(crypto.getRandomValues(new Uint8Array(16)), (b) => b.toString(16).padStart(2, "0")).join("");
+  const policy = `default-src 'none'; script-src 'nonce-${nonce}' blob: 'wasm-unsafe-eval'; worker-src blob:; connect-src 'none'`;
+  frame = document.createElement("iframe");
+  frame.setAttribute("sandbox", "allow-scripts");
+  frame.title = "The program";
+  frame.srcdoc =
+    `<!doctype html><html lang="en"><head><meta charset="utf-8">` +
+    `<meta http-equiv="Content-Security-Policy" content="${policy}">` +
+    `<meta name="color-scheme" content="light dark"><title>The program</title></head>` +
+    `<body><div id="app"></div><script nonce="${nonce}">${runner}</script></body></html>`;
+  program = { js, wasm, page };
+  drawing = page;
+  frameBox.hidden = !page;
+  frameBox.replaceChildren(frame);
+  runTimer = setTimeout(() => stopProgram(MESSAGES.runLimit), RUN_LIMIT_MS);
+}
+
+// Remove the program's frame, and its worker with it, saying `why` if
+// given.
+function stopProgram(why) {
+  clearTimeout(runTimer);
+  runTimer = null;
+  program = null;
+  if (frame !== null) {
+    frame.remove();
+    frame = null;
+  }
+  frameBox.hidden = true;
+  if (why !== undefined) {
+    note(why);
+    setStatus("stopped", why);
+  }
+}
+
+// What the program's frame says: only its own window's messages count,
+// and only as text.
+addEventListener("message", (event) => {
+  if (frame === null || event.source !== frame.contentWindow) return;
+  const m = event.data;
+  if (typeof m !== "object" || m === null) return;
+  if (m.kind === "ready" && program !== null) {
+    const { js, wasm, page } = program;
+    program = null;
+    frame.contentWindow.postMessage({ js, wasm, page }, "*", [wasm.buffer]);
+  } else if (m.kind === "write") {
+    show(m.fd === 2 ? "err" : "out", String(m.text));
+  } else if (m.kind === "end" || m.kind === "error") {
+    if (m.kind === "error") show("err", `${String(m.text)}\n`);
+    if (runTimer === null) return;
+    clearTimeout(runTimer);
+    runTimer = null;
+    // A program that draws keeps its frame, and its listeners, until Stop
+    // or the next Run.
+    if (!drawing) {
+      frame.remove();
+      frame = null;
+    }
+    if (m.kind === "error") setStatus("error", "The program could not run.");
+    else if (drawing) setStatus("waiting", "Running in its frame; Stop removes it.");
+    else setStatus("done", "Finished.");
+  }
+});
+
+editor.addEventListener("keydown", (event) => {
+  if (event.key === "Enter" && (event.ctrlKey || event.metaKey)) {
+    event.preventDefault();
+    run();
+  } else if (event.key === "Tab" && !event.shiftKey && !event.altKey && !event.ctrlKey && !event.metaKey) {
+    event.preventDefault();
+    editor.setRangeText("    ", editor.selectionStart, editor.selectionEnd, "end");
+  }
+});
+
+runButton.addEventListener("click", run);
+
+stopButton.addEventListener("click", () => {
+  if (compiling !== null) {
+    replaceWorker();
+    note(MESSAGES.stopped);
+    setStatus("stopped", MESSAGES.stopped);
+  } else if (frame !== null) {
+    stopProgram(MESSAGES.stopped);
+  }
+});
+
+async function start() {
+  startWorker();
+  const [list, text] = await Promise.all([
+    fetch("examples.json").then((r) => r.json()),
+    fetch("runner.js").then((r) => r.text()),
+  ]);
+  runner = text;
+  for (const example of list) examples.append(new Option(example.label, example.name));
+  examples.addEventListener("change", () => {
+    editor.value = list.find((e) => e.name === examples.value).source;
+  });
+  examples.value = "hello";
+  editor.value = list.find((e) => e.name === "hello").source;
+  setStatus(status.dataset.state, status.textContent);
+}
+
+start().catch((error) => setStatus("error", `The page could not start: ${error}`));
diff --git a/tools/playground/runner.js b/tools/playground/runner.js
new file mode 100644
index 00000000..a38f94d3
--- /dev/null
+++ b/tools/playground/runner.js
@@ -0,0 +1,70 @@
+// The playground's runner (spec
+// docs/superpowers/specs/2026-11-28-phase-6-1-the-playground-design.md
+// §3.6): the script of each Run's sandboxed iframe, whose `srcdoc` the page
+// writes with this text inline, allowed by a per-Run nonce in the frame's
+// own policy and by its hash in the page's. The frame's origin is opaque.
+//
+// It posts `{ kind: "ready" }` to the page, takes one `{ js, wasm, page }`
+// from it, and loads `app.js` from a `blob:` URL, the one way Chromium
+// runs a module the frame was given as text under its policy. A program
+// that draws (`page`) runs here, on the frame's thread, into
+// `<div id="app">`. A console program runs in a worker the runner starts,
+// so that a program that never ends leaves the frame, and the page, free
+// to answer: a classic worker, which imports `app.js` itself, since
+// Chromium does not start a module worker from a `blob:` URL in an opaque
+// origin. Each write goes to the page as `{ kind: "write", fd, text }`,
+// then `{ kind: "end" }` when `init` resolves or `{ kind: "error", text }`
+// if it rejects. The page stops a program by removing the frame, and the
+// worker with it.
+//
+// No closing script tag, nor the opening of an HTML comment, may appear in
+// this file, which the page puts inside a script element; `build.mjs`
+// checks.
+
+(() => {
+  "use strict";
+
+  const post = (message) => parent.postMessage(message, "*");
+
+  // Run `app.js`, given as text, with `wasm`, sending each write to
+  // `send`; `send` gets the end or the error too.
+  async function run(js, wasm, send) {
+    const url = URL.createObjectURL(new Blob([js], { type: "text/javascript" }));
+    try {
+      const { default: init } = await import(url);
+      await init({ wasm, print: (fd, text) => send({ kind: "write", fd, text }) });
+      send({ kind: "end" });
+    } catch (error) {
+      send({ kind: "error", text: String(error) });
+    } finally {
+      URL.revokeObjectURL(url);
+    }
+  }
+
+  // A console program's worker: its source is `run` and this function's,
+  // as text.
+  function programWorker() {
+    onmessage = (event) => {
+      onmessage = null;
+      run(event.data.js, event.data.wasm, (message) => postMessage(message));
+    };
+  }
+
+  let given = false;
+  addEventListener("message", (event) => {
+    if (event.source !== parent || given) return;
+    given = true;
+    const { js, wasm, page } = event.data;
+    if (page) {
+      run(js, wasm, post);
+      return;
+    }
+    const source = `"use strict";\n${run}\n(${programWorker})();\n`;
+    const worker = new Worker(URL.createObjectURL(new Blob([source], { type: "text/javascript" })));
+    worker.onmessage = (message) => post(message.data);
+    worker.onerror = (error) => post({ kind: "error", text: error.message || "the program's worker failed to start" });
+    worker.postMessage({ js, wasm }, [wasm.buffer]);
+  });
+
+  post({ kind: "ready" });
+})();
diff --git a/tools/playground/style.css b/tools/playground/style.css
new file mode 100644
index 00000000..a2bfaa58
--- /dev/null
+++ b/tools/playground/style.css
@@ -0,0 +1,154 @@
+/* The playground's look, light and dark (spec
+   docs/superpowers/specs/2026-11-28-phase-6-1-the-playground-design.md
+   §3.6). */
+
+:root {
+  color-scheme: light dark;
+  --bg: #ffffff;
+  --fg: #1d1f23;
+  --muted: #5d636d;
+  --panel: #f5f6f8;
+  --border: #d5d9e0;
+  --accent: #3554d1;
+  --accent-fg: #ffffff;
+  --err: #b3261e;
+  --note: #6b4e00;
+  --mono: ui-monospace, SFMono-Regular, Menlo, Consolas, "Liberation Mono", monospace;
+}
+
+@media (prefers-color-scheme: dark) {
+  :root {
+    --bg: #15171b;
+    --fg: #e6e8eb;
+    --muted: #9aa1ac;
+    --panel: #1e2126;
+    --border: #353a42;
+    --accent: #7d95ff;
+    --accent-fg: #0d0f12;
+    --err: #ff8a80;
+    --note: #f2c94c;
+  }
+}
+
+* {
+  box-sizing: border-box;
+}
+
+body {
+  margin: 0;
+  background: var(--bg);
+  color: var(--fg);
+  font: 15px/1.45 system-ui, -apple-system, "Segoe UI", sans-serif;
+}
+
+header {
+  display: flex;
+  flex-wrap: wrap;
+  align-items: center;
+  gap: 8px 16px;
+  padding: 12px 16px;
+  border-bottom: 1px solid var(--border);
+}
+
+h1 {
+  margin: 0;
+  font-size: 18px;
+}
+
+.controls {
+  display: flex;
+  flex-wrap: wrap;
+  align-items: center;
+  gap: 8px;
+}
+
+select,
+button {
+  font: inherit;
+  padding: 4px 10px;
+  border: 1px solid var(--border);
+  border-radius: 6px;
+  background: var(--panel);
+  color: var(--fg);
+}
+
+#run {
+  background: var(--accent);
+  border-color: var(--accent);
+  color: var(--accent-fg);
+}
+
+button:disabled {
+  opacity: 0.5;
+}
+
+#status {
+  margin: 0;
+  color: var(--muted);
+}
+
+main {
+  display: grid;
+  grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
+  gap: 16px;
+  padding: 16px;
+}
+
+@media (max-width: 800px) {
+  main {
+    grid-template-columns: minmax(0, 1fr);
+  }
+}
+
+#editor,
+#output {
+  width: 100%;
+  min-height: 60vh;
+  margin: 0;
+  padding: 12px;
+  border: 1px solid var(--border);
+  border-radius: 6px;
+  background: var(--panel);
+  color: var(--fg);
+  font: 14px/1.5 var(--mono);
+  tab-size: 4;
+}
+
+#editor {
+  resize: vertical;
+}
+
+.result {
+  display: flex;
+  flex-direction: column;
+  gap: 16px;
+  min-width: 0;
+}
+
+#output {
+  min-height: 12em;
+  overflow: auto;
+  white-space: pre-wrap;
+  overflow-wrap: anywhere;
+}
+
+#output .err {
+  color: var(--err);
+}
+
+#output .diag {
+  color: var(--fg);
+}
+
+#output .note {
+  color: var(--note);
+  font-family: system-ui, -apple-system, "Segoe UI", sans-serif;
+}
+
+#frame iframe {
+  width: 100%;
+  height: 280px;
+  border: 1px solid var(--border);
+  border-radius: 6px;
+  background: var(--bg);
+}
diff --git a/tools/playground/worker.js b/tools/playground/worker.js
new file mode 100644
index 00000000..1d92680b
--- /dev/null
+++ b/tools/playground/worker.js
@@ -0,0 +1,32 @@
+// The playground's compiler worker (spec
+// docs/superpowers/specs/2026-11-28-phase-6-1-the-playground-design.md
+// §3.6): a module worker of the page's origin. It fetches
+// `nova_playground.wasm` beside itself, compiles it once through
+// `compiler.js`, and posts `{ kind: "ready", ms }`, the time that took (or
+// `{ kind: "load-error", text }`); then it answers each `{ id, source }`
+// with the compile's result and the same `id`, its `kind` one of
+// `compiled` (`wasm`, `js`, `page`, `warnings`), `failed` (`text`,
+// `errors`), `too-long` or `internal` (`text`), each with `ms`.
+// A compile that never ends is the page's to stop: it replaces the worker.
+
+import { Compiler } from "./compiler.js";
+
+const started = performance.now();
+const loading = (async () => {
+  const response = await fetch(new URL("nova_playground.wasm", import.meta.url));
+  if (!response.ok) throw new Error(`nova_playground.wasm: ${response.status} ${response.statusText}`);
+  return Compiler.load(await response.arrayBuffer());
+})();
+
+loading.then(
+  () => postMessage({ kind: "ready", ms: performance.now() - started }),
+  (error) => postMessage({ kind: "load-error", text: String(error) }),
+);
+
+onmessage = async (event) => {
+  const { id, source } = event.data;
+  const compiler = await loading;
+  const result = await compiler.compile(source);
+  const transfer = result.kind === "compiled" ? [result.wasm.buffer] : [];
+  postMessage({ id, ...result }, transfer);
+};
````

- [ ] **Step 4: The page and both tests.** Run:

  ```sh
  PGW
  rm -rf "$P/exec61/page-t3"
  node tools/playground/build.mjs target/wasm32-unknown-unknown/playground/nova_playground.wasm "$P/exec61/page-t3"
  node tests/playground/node.mjs "$P/exec61/page-t3"
  node tests/browser/playground.mjs "$P/exec61/page-t3" /opt/node-tools
  ps -eo stat=,args= | grep -v '^ *Z' | grep -c '[c]hrome-headless'
  ```

  Expected: `build.mjs` in under a second, `the playground's page in …: 8
  files, 8 examples` and `nova_playground.wasm: 2,106,835 bytes raw;
  wasm-opt not run; 665,462 bytes gzipped (zlib level 9), the limit
  5,000,000`; `node.mjs` exits 0 in about 4 s, its last line `playground
  (Node v22…): loaded in … ms, fresh memory 5505024 bytes; compiles: hello …
  ms, …; depth: 42 kinds, 15 ran right at 128, all P0002 at 129; 10,000 ifs
  too long in … ms, then hello; 10,000 whiles at the locals limit; … ms in
  all` (the replay: hello 84.8 ms, 3.7 s in all); `playground.mjs` exits
  0 in about 26 s, printing `the compiler ready … ms after navigation;
  hello world's first compile … ms` (490 and 112.7 ms in the replay, 77
  and 124.3 at Task 4; under 2,000), `depth in the worker: 84 cases, no
  throw, 15 kinds ran right at 128, all P0002 at 129`, `the loop stopped
  by Stop, then by the limit after … ms` (10,041) with the page answering
  within tens of ms, `without its compiler, the page says "The compiler
  could not be loaded: CompileError: WebAssembly.compile(): expected magic
  word 00 61 73 6d, found 6e 6f 74 20 @+0"`, and `99 Runs, 8 requests, all
  for the page's files`. No Chromium is left: the last line, run straight
  after the test as written, prints `0`. It counts every process whose
  arguments name `chrome-headless` but zombies (`ps`'s state `Z`): right
  after the test two `[chrome-headless] <defunct>` are still there,
  reparented to PID 1, holding nothing, and gone within seconds (the
  replay: `0`, and `2` without the filter).
- [ ] **Step 5: Run.** The build, the disk check (`"Task 3 Step 5, after
  the build"`), `S` in three runs, `SH`. Expected: as Task 2's (`2852 1 10
  115`; 126, 2 and 207 s in the last replay), `SH` 71 passed, about 190 s
  (188.05 s; 241 s in the replay before): no file cargo reads changed.
- [ ] **Step 6: The checks:** fmt, clippy on both toolchains, the wasm32
  clippy, each clean.
- [ ] **Step 7: Commit** (ten `A`), with `"$P/exec61/msg-61-t3.txt"`.

### Task 4: CI's Playground job, and wasm32 in the MSRV job

**Files:** modify `.github/workflows/ci.yml`.

- [ ] **Step 1: The message and the YAML check.**

```sh
cat > "$P/exec61/msg-61-t4.txt" <<'EOF'
ci: the Playground job, and wasm32 in the MSRV job

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

```sh
cat > "$P/exec61/yamlcheck.py" <<'NOVA_61_EOF'
#!/usr/bin/env python3
"""yamlcheck.py: CI's workflow against spec 6.1 section 4, run from the
repository's root. It loads `.github/workflows/ci.yml` and the base's
(`git show b1c39383:.github/workflows/ci.yml`) with PyYAML and checks: 10
job keys and 20 jobs (one per `matrix.os` entry), the new `playground` right after `browser`; every other job and every
top-level key as the base's, but `msrv`; `msrv` as the base's with
`targets: wasm32-unknown-unknown` on its toolchain step and one step after
the workspace's check, `cargo check --locked -p nova-playground --target
wasm32-unknown-unknown` under `RUSTFLAGS: -D warnings`; and `playground`'s
name, runner and eleven steps as section 4 has them. Prints each failure,
then `yaml: ok` or `yaml: FAILED (N)`."""
import subprocess
import sys

import yaml

BASE = "b1c39383"
CI = ".github/workflows/ci.yml"
PGW = "cargo build --locked -p nova-playground --profile playground --target wasm32-unknown-unknown"
CLIPPY = "cargo clippy --locked -p nova-playground --target wasm32-unknown-unknown -- -D warnings"
CHECK = "cargo check --locked -p nova-playground --target wasm32-unknown-unknown"
PLAYGROUND = {
    "name": "Playground",
    "runs-on": "ubuntu-24.04",
    "steps": [
        {"uses": "actions/checkout@v4"},
        {"uses": "dtolnay/rust-toolchain@stable",
         "with": {"targets": "wasm32-unknown-unknown", "components": "clippy"}},
        {"uses": "Swatinem/rust-cache@v2"},
        {"uses": "actions/setup-node@v4", "with": {"node-version": 22}},
        {"name": "Build the compiler for wasm32", "run": PGW},
        {"name": "Clippy for wasm32", "run": CLIPPY},
        {"name": "Install Playwright, Chromium and binaryen",
         "run": 'npm install --no-save --prefix "$RUNNER_TEMP/pw" playwright@1.56.1 binaryen@132.0.0\n'
                '"$RUNNER_TEMP/pw/node_modules/.bin/playwright" install --with-deps chromium\n'},
        {"name": "The page, through binaryen's wasm-opt", "id": "page",
         "run": 'export PATH="$RUNNER_TEMP/pw/node_modules/.bin:$PATH"\nwasm-opt --version\n'
                'node tools/playground/build.mjs target/wasm32-unknown-unknown/playground/nova_playground.wasm '
                '"$RUNNER_TEMP/playground" --wasm-opt\n'},
        {"name": "The compiler under Node", "run": 'node tests/playground/node.mjs "$RUNNER_TEMP/playground"'},
        {"name": "The page in Chromium",
         "run": 'node tests/browser/playground.mjs "$RUNNER_TEMP/playground" "$RUNNER_TEMP/pw"'},
        {"uses": "actions/upload-artifact@v4",
         "if": "${{ !cancelled() && steps.page.outcome == 'success' }}",
         "with": {"name": "playground", "path": "${{ runner.temp }}/playground", "if-no-files-found": "error"}},
    ],
}

bad = []


def check(ok, what):
    if not ok:
        bad.append(what)
        print(f"FAIL {what}")


base = yaml.safe_load(subprocess.run(["git", "show", f"{BASE}:{CI}"], capture_output=True, text=True,
                                     check=True).stdout)
now = yaml.safe_load(open(CI, encoding="utf-8").read())
bj, nj = base["jobs"], now["jobs"]


def runs(jobs):
    """Jobs as GitHub runs them: one per `matrix.os` entry, else one."""
    return sum(len(j.get("strategy", {}).get("matrix", {}).get("os", [None])) for j in jobs.values())


check((len(bj), runs(bj)) == (9, 19), f"the base has {len(bj)} job keys and {runs(bj)} jobs, not 9 and 19")
check((len(nj), runs(nj)) == (10, 20), f"{len(nj)} job keys and {runs(nj)} jobs, not 10 and 20")
order = list(nj)
check("playground" in nj, "no job `playground`")
if "playground" in nj and "browser" in nj:
    check(order.index("playground") == order.index("browser") + 1, "`playground` is not right after `browser`")
check([k for k in order if k != "playground"] == list(bj), "the other jobs' order differs from the base's")
check({k: v for k, v in now.items() if k != "jobs"} == {k: v for k, v in base.items() if k != "jobs"},
      "a top-level key differs from the base's")
for k in bj:
    if k != "msrv":
        check(nj.get(k) == bj[k], f"job `{k}` differs from the base's")
if "msrv" in nj:
    m, b = nj["msrv"], bj["msrv"]
    check({x: y for x, y in m.items() if x != "steps"} == {x: y for x, y in b.items() if x != "steps"},
          "msrv's keys but its steps differ")
    want = []
    for s in b["steps"]:
        if s.get("uses") == "dtolnay/rust-toolchain@1.78":
            s = dict(s, **{"with": {"targets": "wasm32-unknown-unknown"}})
        want.append(s)
        if s.get("run") == "cargo check --locked --workspace":
            want.append({"run": CHECK, "env": {"RUSTFLAGS": "-D warnings"}})
    check(m["steps"] == want, "msrv's steps are not the base's with the target and the wasm32 check")
    check(len(m["steps"]) == len(b["steps"]) + 1, "msrv: not one step more than the base's")
if "playground" in nj:
    p = nj["playground"]
    for key in ("name", "runs-on"):
        check(p.get(key) == PLAYGROUND[key], f"playground's {key}: {p.get(key)!r}")
    check(set(p) == {"name", "runs-on", "steps"}, f"playground's keys: {sorted(p)}")
    steps = p.get("steps", [])
    check(len(steps) == 11, f"playground has {len(steps)} steps, not 11")
    for i, (got, exp) in enumerate(zip(steps, PLAYGROUND["steps"]), 1):
        check(got == exp, f"playground's step {i}: {got!r}")
print("yaml: ok" if not bad else f"yaml: FAILED ({len(bad)})")
sys.exit(1 if bad else 0)
NOVA_61_EOF
```

- [ ] **Step 2: The check fails.** `python3 "$P/exec61/yamlcheck.py"; echo
  "exit $?"`. Expected, exactly:

  ```
  FAIL 9 job keys and 19 jobs, not 10 and 20
  FAIL no job `playground`
  FAIL msrv's steps are not the base's with the target and the wasm32 check
  FAIL msrv: not one step more than the base's
  yaml: FAILED (4)
  exit 1
  ```

- [ ] **Step 3: The workflow.** `patch_block t4-code`.

<!-- patch t4-code -->
````diff
diff --git a/.github/workflows/ci.yml b/.github/workflows/ci.yml
index a9bc5056..edd9d045 100644
--- a/.github/workflows/ci.yml
+++ b/.github/workflows/ci.yml
@@ -355,6 +355,61 @@ jobs:
         if: steps.rules.outcome == 'success' && !cancelled()
         run: node tests/browser/lighthouse.mjs target/debug/nova "$RUNNER_TEMP/lighthouse" "$RUNNER_TEMP/pw"
 
+  # The playground (spec
+  # docs/superpowers/specs/2026-11-28-phase-6-1-the-playground-design.md
+  # §4, §5): `nova-playground` built for wasm32-unknown-unknown with
+  # `--profile playground`, and linted there, since the Clippy job's hosts
+  # never compile its C ABI (`src/abi.rs`), as that job says of
+  # `cfg(windows)`. Neither command takes `--all-targets`, which would build
+  # the dev-dependency `nova-driver`, and the native runtime, for wasm32.
+  # The target comes from the action's input, not `rust-toolchain.toml`,
+  # which every local rustup would follow. `build.mjs` makes the page with
+  # binaryen's `wasm-opt`, on PATH in that step alone, printing the module's
+  # sizes and failing at 5,000,000 bytes gzipped; `node.mjs` drives the
+  # module under Node, and `playground.mjs` the page in Chromium, which
+  # fails if hello world's first compile takes 2 s or a depth case at 128
+  # throws, and prints the figures. The page is kept as an artifact, for
+  # anyone to try with a static server; no release carries it. Ubuntu
+  # 24.04, as the Browser job, for Playwright 1.56.1; Playwright and
+  # binaryen, pinned, are installed here only, into a scratch directory.
+  playground:
+    name: Playground
+    runs-on: ubuntu-24.04
+    steps:
+      - uses: actions/checkout@v4
+      - uses: dtolnay/rust-toolchain@stable
+        with:
+          targets: wasm32-unknown-unknown
+          components: clippy
+      - uses: Swatinem/rust-cache@v2
+      - uses: actions/setup-node@v4
+        with:
+          node-version: 22
+      - name: Build the compiler for wasm32
+        run: cargo build --locked -p nova-playground --profile playground --target wasm32-unknown-unknown
+      - name: Clippy for wasm32
+        run: cargo clippy --locked -p nova-playground --target wasm32-unknown-unknown -- -D warnings
+      - name: Install Playwright, Chromium and binaryen
+        run: |
+          npm install --no-save --prefix "$RUNNER_TEMP/pw" playwright@1.56.1 binaryen@132.0.0
+          "$RUNNER_TEMP/pw/node_modules/.bin/playwright" install --with-deps chromium
+      - name: The page, through binaryen's wasm-opt
+        id: page
+        run: |
+          export PATH="$RUNNER_TEMP/pw/node_modules/.bin:$PATH"
+          wasm-opt --version
+          node tools/playground/build.mjs target/wasm32-unknown-unknown/playground/nova_playground.wasm "$RUNNER_TEMP/playground" --wasm-opt
+      - name: The compiler under Node
+        run: node tests/playground/node.mjs "$RUNNER_TEMP/playground"
+      - name: The page in Chromium
+        run: node tests/browser/playground.mjs "$RUNNER_TEMP/playground" "$RUNNER_TEMP/pw"
+      - uses: actions/upload-artifact@v4
+        if: ${{ !cancelled() && steps.page.outcome == 'success' }}
+        with:
+          name: playground
+          path: ${{ runner.temp }}/playground
+          if-no-files-found: error
+
   fmt:
     name: Rustfmt
     runs-on: ubuntu-latest
@@ -426,7 +481,10 @@ jobs:
 
     steps:
       - uses: actions/checkout@v4
+      # wasm32 too, for the playground's check below.
       - uses: dtolnay/rust-toolchain@1.78
+        with:
+          targets: wasm32-unknown-unknown
       - uses: Swatinem/rust-cache@v2
 
       # A job called "MSRV (1.78)" that silently runs a different compiler is
@@ -467,6 +525,13 @@ jobs:
       - run: cargo check --locked --workspace
         env:
           RUSTFLAGS: -D warnings
+      # The only place 1.78 sees the playground's wasm32 code, its C ABI
+      # (spec docs/superpowers/specs/2026-11-28-phase-6-1-the-playground-design.md
+      # §4): the workspace's check above compiles it for the host, where
+      # `src/abi.rs` is not built. The Playground job ships stable's build.
+      - run: cargo check --locked -p nova-playground --target wasm32-unknown-unknown
+        env:
+          RUSTFLAGS: -D warnings
 
   # The Phase 3.0 gate (spec
   # docs/superpowers/specs/2026-10-07-phase-3-0-foundations-design.md §8):
````

- [ ] **Step 4: The check passes, and the job's commands.** Run:

  ```sh
  python3 "$P/exec61/yamlcheck.py"
  PGW
  cargo clippy --locked -p nova-playground --target wasm32-unknown-unknown -- -D warnings
  rm -rf "$P/exec61/page-t4"
  node tools/playground/build.mjs target/wasm32-unknown-unknown/playground/nova_playground.wasm "$P/exec61/page-t4"
  node tests/playground/node.mjs "$P/exec61/page-t4"
  node tests/browser/playground.mjs "$P/exec61/page-t4" /opt/node-tools
  ps -eo stat=,args= | grep -v '^ *Z' | grep -c '[c]hrome-headless'
  CARGO_TARGET_DIR=/dev/shm/nova-msrvshape-61 RUSTFLAGS='-D warnings' cargo check --locked -p nova-playground --target wasm32-unknown-unknown
  rm -rf /dev/shm/nova-msrvshape-61
  ```

  Expected: `yaml: ok`; the job's commands as the Playground job runs them,
  but `build.mjs` without `--wasm-opt` (no binaryen here) and the local
  Playwright: each exits 0, as in Task 3, Step 4 (the replay: 3.6 s and
  26.1 s), and the Chromium check after them prints `0`; the MSRV step's
  command, on the local stable since 1.78 has no wasm32 target here,
  `Finished` in about 9 s with no warning. 1.78
  itself checked it on #154 (9.59 s) and checks it on this pull request.
- [ ] **Step 5: The checks:** fmt and both clippy commands, clean (no file
  they read changed); then the one test that reads `ci.yml`, each a
  command of its own: `cargo test --locked --workspace --test selfhost
  --no-run` and `SH the_ci_step_names_every_clang_test`. Expected: `test
  the_ci_step_names_every_clang_test ... ok` and `1 passed; 0 failed; 0
  ignored; 0 measured; 73 filtered out` (0.00 s in the replay). The rest
  of the suite is Task 3's (decision 30).
- [ ] **Step 6: Commit** (one `M`), with `"$P/exec61/msg-61-t4.txt"`.

### Task 5: ADR 0063, the playground, and the notes for 6.1

**Files:** create `docs/adr/0063-the-playground.md`; modify `CHANGELOG.md`,
`docs/phase-6-plan.md`, `nova-spec/00-MASTER-SPEC.md`,
`nova-spec/14-CODEGEN.md`, `agent.md`.

- [ ] **Step 1: The message and the records' scripts.**

```sh
cat > "$P/exec61/msg-61-t5.txt" <<'EOF'
docs: ADR 0063, the playground, and the notes for 6.1

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  `cites63.py`, ADR 0063's citations, each `path:line` with the words its
  lines must hold:

```sh
cat > "$P/exec61/cites63.py" <<'NOVA_61_EOF'
#!/usr/bin/env python3
"""cites63.py: Task 5's citation check, run from the repository's root.

Every backticked `path:line` (or `:line`, `:a-b`) in ADR 0063, in order,
is a row of ROWS: (the citation's text, the file it names, words that
must occur in the cited lines). Each row's file must exist in the working
tree (with Task 5's records), the lines must exist, the
first and last cited lines must not be blank, and every word must occur
within the cited lines. A citation in the ADR not in ROWS, or out of
order, fails. NOT_CITES lists backticked `x:N` that are not citations.
Prints each row and a last line `cites: ok N` or `cites: FAILED`.
"""
import re
import sys

ADR = "docs/adr/0063-the-playground.md"
A62 = "docs/adr/0062-phase-6-scope.md"
PG = "crates/nova-playground/"
LIB = PG + "src/lib.rs"
ABI = PG + "src/abi.rs"
DRV = "crates/nova-driver/src/lib.rs"
TP = "tools/playground/"
EQ = PG + "tests/the_same_as_nova_driver.rs"
PH = PG + "tests/print_hook.rs"
NODE = "tests/playground/node.mjs"
CHR = "tests/browser/playground.mjs"
CI = ".github/workflows/ci.yml"
CW = "crates/nova-codegen-wasm/src/lib.rs"

NOT_CITES = {"`main.nova:5:21`"}

ROWS = [
    ("`docs/adr/0062-phase-6-scope.md:114-139`", A62, ["The playground is S0 in the browser", "No new dependency."]),
    ("`:125-128`", A62, ["The limits,", "under 5 MB", "under 2 s in Chromium", "128, survived with no trap", "again, in CI"]),
    ("`:129-134`", A62, ["A long function body", "catches the overflow and says so (Q1)", "iterative structurer goes to the backlog"]),
    ("`:186-191`", A62, ["No new crate, rustup target or CI tool without the user's word", "the target in CI and the", "entry in 6.1"]),
    ("`:193-228`", A62, ["### The spike's figures", "519,967 bytes (1,534,479 raw)", "126 ms at `z` with LTO", "60 ms at `z` with LTO", "1,500 `if`s compile, 2,000 overflow; 600 loops compile, 800 overflow"]),
    ("`:225-228`", A62, ["Not measured: a build on Rust 1.78", "the size after `wasm-opt`", "worker's exact headroom", "`std/dom` programs"]),
    ("`crates/nova-playground/Cargo.toml:10-14`", PG + "Cargo.toml", ["Not on crates.io", "publish = false"]),
    ("`:16-23`", PG + "Cargo.toml", ["[lib]", 'crate-type = ["cdylib", "rlib"]', "bench = false"]),
    ("`:25-34`", PG + "Cargo.toml", ["[dependencies]", "nova-ast = { workspace = true }", "nova-codegen-wasm = { workspace = true }", "nova-typeck = { workspace = true }"]),
    ("`:36-39`", PG + "Cargo.toml", ["[dev-dependencies]", 'nova-driver = { path = "../nova-driver" }']),
    ("`crates/nova-playground/src/lib.rs:26-55`", LIB, ['pub const FILE_NAME: &str = "main.nova";', "pub enum Outcome", "Compiled {", "Failed { text: String, errors: usize }", "Internal { text: String }", "pub fn compile(source: &str) -> Outcome"]),
    ("`:115-123`", LIB, ["fn draws(", "e.abi == ExternAbi::Js && e.symbol.starts_with(\"dom_\")", "`host_…`"]),
    ("`:68-75`", LIB, ["e.is::<nova_codegen_wasm::Limit>()", "Outcome::Failed", "errors: 1"]),
    ("`:76-113`", LIB, ["Outcome::Internal", "e.context(A_BUG)", "fn report", "Caused by:", "less the backtrace"]),
    ("`lib.rs:17-18`", LIB, ['#[cfg(target_arch = "wasm32")]', "mod abi;"]),
    ("`abi.rs:55-63`", ABI, ["#[no_mangle]", "pub extern \"C\" fn alloc(len: usize) -> *mut u8"]),
    ("`:65-74`", ABI, ["Free a buffer", "pub unsafe extern \"C\" fn dealloc(ptr: *mut u8, len: usize)"]),
    ("`:76-123`", ABI, ["nine words", "pub unsafe extern \"C\" fn compile(ptr: *const u8, len: usize) -> *const u32", "u32::from(page)", "last.words.as_ptr()"]),
    ("`:125-130`", ABI, ["zero until a panic", "pub extern \"C\" fn panic_info() -> *const u32"]),
    ("`:89-90`", ABI, ["The last compile's buffers go first", "*last.borrow_mut() = Last::default()"]),
    ("`:93`", ABI, ["String::from_utf8_lossy(bytes)"]),
    ("`:132-147`", ABI, ["from the first", "fn set_panic_hook()", "std::panic::set_hook"]),
    ("`tools/playground/compiler.js:53-59`", TP + "compiler.js", ["async instantiate()", "this.panicAt = this.exports.panic_info();"]),
    ("`abi.rs:15`", ABI, ["#![allow(unsafe_code)]"]),
    ("`lib.rs:15`", LIB, ["#![deny(unsafe_code)]"]),
    ("`:204-222`", LIB, ["Copied from `nova-driver`'s `load_program`", "nova_lexer::lex(source, file)", "nova_parser::parse_recovering"]),
    ("`program.rs:437-447`", "crates/nova-driver/src/program.rs", ["nova_lexer::lex(&source, file)", "parse_recovering"]),
    ("`:224-233`", LIB, ["Copied from", "`strip_test_functions`", "fn strip_test_functions(file: &mut nova_ast::File)", 'a.name.value == "test"']),
    ("`lib.rs:1697-1714`", DRV, ["fn strip_test_functions(modules: &mut [Loaded], keep_root_tests: bool)"]),
    ("`:235-247`", LIB, ["Copied from `nova-driver`'s `register_std`", "fn register_std(db: &mut FileDb) -> Vec<FileId>"]),
    ("`lib.rs:747-758`", DRV, ["fn register_std(db: &mut FileDb, target: Target)"]),
    ("`:155-202`", LIB, ["Copied from `FrontendContext::check`", "`lower_to_mir_for`", "resolve_program_for(TARGET", "nova_typeck::check_with", "keep_the_entry_main(&mut module", "nova_mir::lower_module_with"]),
    ("`lib.rs:1579-1615`", DRV, ["let sources: Vec<ModuleSource> = modules", "keep_the_entry_main", "runtime_impls"]),
    ("`:1349-1361`", DRV, ["fn lower_to_mir_for(program: Program, target: Target)"]),
    ("`:249-304`", LIB, ["Copied verbatim from `nova-driver`'s", 'const NOT_THE_ENTRY_MAIN: &str = "main.not_the_entry";', "fn runtime_impls(", "fn mir_options(", "fn keep_the_entry_main("]),
    ("`:967`", DRV, ['const NOT_THE_ENTRY_MAIN: &str = "main.not_the_entry";']),
    ("`:978-995`", DRV, ["fn runtime_impls(module: &hir::Module, definitions: &Definitions)"]),
    ("`:998-1003`", DRV, ["fn mir_options(runtime: Option<&nova_mir::RuntimeImpls>)"]),
    ("`:1009-1025`", DRV, ["fn keep_the_entry_main(module: &mut hir::Module, definitions: &Definitions)"]),
    ("`:125-153`", LIB, ["struct Shown", "Copied", "from `FrontendContext::render`", "render::render_to_string(&self.db, &self.diagnostics)"]),
    ("`lib.rs:1460-1481`", DRV, ["fn render(&mut self, diagnostics: &[Diagnostic])"]),
    ("`:64-92`", LIB, ["Copied from `nova-driver`'s `build_program_wasm`", "nova_codegen_wasm::compile_module(&mir)", "nova_codegen_wasm::shim(&output.imports)"]),
    ("`lib.rs:866-878`", DRV, ["lower_to_mir_for(program, Target::Wasm)", "internal WASM codegen error (this is a compiler bug)"]),
    ("`Cargo.lock:1183-1197`", "Cargo.lock", ["[[package]]", 'name = "nova-playground"', 'version = "0.5.0"', '"nova-driver",', '"nova-typeck",', "]"]),
    ("`Cargo.lock:3`", "Cargo.lock", ["version = 3"]),
    ("`crates/nova-cli/tests/release_manifests.rs:20-31`", "crates/nova-cli/tests/release_manifests.rs", ["`nova-playground`, the playground's", "const UNPUBLISHED: [&str; 4]", '"nova-playground",']),
    ("`:169`", "crates/nova-cli/tests/release_manifests.rs", ["fn exactly_the_four_crates_nova_does_not_need_are_unpublished()"]),
    ("`ARCHITECTURE.md:49`", "ARCHITECTURE.md", ["| `nova-playground` | `publish = false`", "(ADR 0063)"]),
    ("`crates/nova-codegen-wasm/src/lib.rs:199-203`", CW, ["wasm32 has no threads to start (the playground, ADR 0063)", 'if cfg!(target_arch = "wasm32") {', "return compile(mir);"]),
    ("`crates/nova-playground/build.rs:10-14`", PG + "build.rs", ['std::env::var("CARGO_CFG_TARGET_ARCH").as_deref() == Ok("wasm32")', "cargo:rustc-link-arg-cdylib=-zstack-size=4194304"]),
    ("`tests/playground/node.mjs:45`", NODE, ["fresh > 4 << 20", "not over 4 MiB"]),
    ("`Cargo.toml:138-151`", "Cargo.toml", ["# The playground's compiler", "No\n# `lto`", "[profile.playground]", 'inherits = "release"', 'opt-level = "z"', "codegen-units = 1", "strip = true"]),
    ("`tools/playground/build.mjs:28-34`", TP + "build.mjs", ["const WASM_OPT = [", '"-Oz"', '"--enable-bulk-memory"', '"--enable-multivalue"', '"--enable-nontrapping-float-to-int"', '"--enable-reference-types"']),
    ("`:53-57`", TP + "build.mjs", ["if (wasmOpt) {", 'execFileSync("wasm-opt", [...WASM_OPT, input, "-o", shipped]']),
    ("`crates/nova-codegen-wasm/src/shim/core.js:34-43`", "crates/nova-codegen-wasm/src/shim/core.js", ["`init`'s `print(fd, text)`", "let print = null;", "const pending", "if (print !== null) {", "print(fd, s);"]),
    ("`shim/run.js:116-119`", "crates/nova-codegen-wasm/src/shim/run.js", ["`options.print(fd, text)`", "export default async function init(options = {})", "print = options.print ?? null;"]),
    ("`build.mjs:61-76`", TP + "build.mjs", ["may not close it or open an HTML comment", "createHash(\"sha256\")", "sha256-RUNNER_HASH"]),
    ("`:78-93`", TP + "build.mjs", ["examples.json, from the fixed list", "readFileSync(join(root, source)", "readFileSync(join(root, expected)", 'join(out, "examples.json")']),
    ("`:95-105`", TP + "build.mjs", ["bytes raw; ", "bytes gzipped (zlib level 9), the limit", "if (gzipped >= LIMIT) {", "process.exit(1);"]),
    ("`index.html:30`", TP + "index.html", ['<textarea id="editor"']),
    ("`page.js:228-236`", TP + "page.js", ['event.key === "Enter" && (event.ctrlKey || event.metaKey)', 'event.key === "Tab"', 'editor.setRangeText("    "']),
    ("`page.js:7-11`", TP + "page.js", ["`data-state`", "`data-run`", "`data-ready-ms`", "`data-compile-ms`"]),
    ("`worker.js:14-32`", TP + "worker.js", ['fetch(new URL("nova_playground.wasm", import.meta.url))', "Compiler.load(", 'kind: "ready", ms:', 'kind: "load-error"', "const { id, source } = event.data;", "postMessage({ id, ...result }, transfer);"]),
    ("`compiler.js:73-107`", TP + "compiler.js", ["async compile(source)", 'kind: "too-long"', 'kind: "compiled"', 'kind: "failed"', 'kind: "internal"', "await this.instantiate();"]),
    ("`page.js:162-180`", TP + "page.js", ["A fresh frame for the program: an opaque origin", 'frame.setAttribute("sandbox", "allow-scripts");', '<div id="app"></div><script nonce="${nonce}">${runner}</script>']),
    ("`runner.js:31-42`", TP + "runner.js", ["async function run(js, wasm, send)", "URL.createObjectURL(new Blob([js]", "await import(url);", "await init({ wasm, print:", 'send({ kind: "end" });', 'send({ kind: "error", text: String(error) });']),
    ("`page.js:199-226`", TP + "page.js", ["only its own window's messages count", "event.source !== frame.contentWindow", 'show(m.fd === 2 ? "err" : "out", String(m.text));']),
    ("`runner.js:58-61`", TP + "runner.js", ["if (page) {", "run(js, wasm, post);"]),
    ("`runner.js:62-66`", TP + "runner.js", ["(${programWorker})();", "const worker = new Worker(URL.createObjectURL(new Blob([source]", "worker.postMessage({ js, wasm }, [wasm.buffer]);"]),
    ("`index.html:12`", TP + "index.html", ["<meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; script-src 'self' 'sha256-RUNNER_HASH' blob: 'wasm-unsafe-eval'; worker-src 'self' blob:; connect-src 'self'; style-src 'self'; base-uri 'none'; form-action 'none'\">"]),
    ("`page.js:166`", TP + "page.js", ["const policy = `default-src 'none'; script-src 'nonce-${nonce}' blob: 'wasm-unsafe-eval'; worker-src blob:; connect-src 'none'`;"]),
    ("`page.js:13-14`", TP + "page.js", ["const RUN_LIMIT_MS = 10_000;", "const COMPILE_LIMIT_MS = 30_000;"]),
    ("`:179`", TP + "page.js", ["runTimer = setTimeout(() => stopProgram(MESSAGES.runLimit), RUN_LIMIT_MS);"]),
    ("`:111-135`", TP + "page.js", ["function replaceWorker()", "worker.terminate();", "COMPILE_LIMIT_MS", "MESSAGES.compileLimit"]),
    ("`:240-248`", TP + "page.js", ['stopButton.addEventListener("click"', "replaceWorker();", "stopProgram(MESSAGES.stopped);"]),
    ("`crates/nova-codegen-wasm/src/lib.rs:61-63`", CW, ["structuring recurses once per nested join", "const STACK: usize = 256 << 20;"]),
    ("`:27-35`", TP + "compiler.js", ["export function tooLong(error, panic)", 'if (panic !== "") return false;', "error instanceof RangeError", "/call stack/i", "WebAssembly.RuntimeError", "/memory access out of bounds/i"]),
    ("`page.js:16-22`", TP + "page.js", ["The compiler failed on this program: an internal error, a bug in Nova. Please report it with the program. The compiler said:", "Stopped: the program was still running after 10 seconds.", '"Stopped."', "The compiler took more than 30 seconds and was restarted."]),
    ("`:74-83`", TP + "page.js", ["The playground's compiler ran out of stack on this program: one of its functions is probably too long for the compiler in the browser. Splitting it into smaller functions should help, and ", '"nova build --target wasm"', " compiles it as it is on your own machine."]),
    ("`:146-148`", TP + "page.js", ['case "failed":', "could not compile due to ${result.errors} previous error${result.errors === 1 ? \"\" : \"s\"}"]),
    ("`tools/playground/examples.txt:7-14`", TP + "examples.txt", ["hello | Hello, World! | examples/01-hello-world/src/main.nova | tools/playground/examples/hello.stdout", "producer-consumer |", "traits |", "json_round_trip |", "collections |", "iterator |", "counter | A counter (std/ui) | examples/06-counter-spa/src/main.nova | -", "type_error | A type error | tools/playground/examples/type_error.nova | tools/playground/examples/type_error.txt"]),
    ("`crates/nova-playground/src/lib.rs:331-381`", LIB, ["fn hello_world_compiles_to_a_module_and_its_shim()", "fn a_type_error_fails_with_one_error_in_main_nova()", "fn warnings_travel_with_a_success()", "fn a_test_function_is_dropped()", "fn the_counter_draws()", "fn an_empty_source_fails()", 'b"\\0asm"', "E0601"]),
    ("`:49-57`", EQ, ["fn on_the_pipelines_stack", ".stack_size(nova_driver::PIPELINE_STACK)"]),
    ("`:59-108`", EQ, ["fn the_same(name: &str, source: &str) -> Outcome", "nova_driver::build_program_wasm(", "app_wasm == *wasm", "app_js == *js", "nova_driver::analyze(", "render_to_string(&analysis.db, &analysis.diagnostics)"]),
    ("`:242-256`", EQ, ["fn a_diagnostic_in_std_names_its_file_as_nova_names_it()", "impl String {", "E0074", "<std/strings>:"]),
    ("`:136-197`", EQ, ["fn the_fixed_list_holds_eight_examples_each_path_there()", "fn every_example_is_compiled_as_nova_compiles_it()", '"type_error.txt"', "Error: could not compile due to 1 previous error", 'assert_eq!(page, name == "counter"']),
    ("`:86-112`", PH, ["fn print_takes_every_write_whole_and_in_order()", "await init({ wasm, print: (fd, text) => writes.push([fd, text]) });", '"[[1,\\"a\\"],[1,\\"b\\\\n\\"],[2,\\"c\\\\n\\"],[1,\\"d\\"]]"', 'assert_eq!(text(&out.stderr), "");']),
    ("`:114-125`", PH, ["fn without_print_node_app_js_prints_as_before()", 'assert_eq!(text(&out.stdout), "ab\\nd");', 'assert_eq!(text(&out.stderr), "c\\n");']),
    ("`:45`", NODE, ["fresh > 4 << 20"]),
    ("`:62-79`", NODE, ["// The fixed list.", 'if (name === "type_error") {', 'assert.equal(r.errors, 1, "type_error\'s error count");', 'assert.equal(r.page, name === "counter"', "assert.equal(stdout, expected", 'assert.equal(stderr, ""']),
    ("`:81-99`", NODE, ["The ABI's promise (`abi.rs`)", "ex.alloc(helloBytes.length)", "ex.compile(sourceAt, helloBytes.length)", "k < 64", "64 << 10", "fill(0xaa)", "app.wasm changed before the next compile"]),
    ("`:101-125`", NODE, ["no throw at 128, P0002 at 129", "for (const [kind, make] of typedKinds)", "for (const [kind, make] of parseKinds)", 'codes(r.text).includes("P0002")']),
    ("`:127-141`", NODE, ["Long function bodies", "ifs(10_000)", '"too-long"', "compiler.memoryBytes(), fresh", 'example("hello").source', "whiles(10_000)", "but WebAssembly allows 50000"]),
    ("`:143-148`", NODE, ["The classification itself", 'new RangeError("Maximum call stack size exceeded"), "panicked at x"), false', 'new WebAssembly.RuntimeError("unreachable"), ""), false']),
    ("`:150-160`", NODE, ["The build's limit (B12)", '"nova-playground-test-limit"', "randomBytes(5_000_000)", "tools/playground/build.mjs", "limit.status, 1", "at or over the limit of 5,000,000"]),
    ("`:162-187`", NODE, ["The build's guards", '"nova-playground-test-guards"', "// </script>", "// <!--", "a runner opening an HTML comment", '"sha256-RUNNER_HASH", "sha256-"', 'writeFileSync(join(copy, "examples.txt"), "")', "runner\\.js may not hold a closing script tag", "index\\.html: no single sha256-RUNNER_HASH", "guarded.status, 1"]),
    ("`:158-164`", CHR, ["hello world's first compile", 'status.getAttribute("data-compile-ms")', "check(firstMs < 2000"]),
    ("`:171-181`", CHR, ["// The fixed list.", "r.err === \"\"", 'runExample("type_error")', '.replace("Error: could not compile", "could not compile")']),
    ("`:182-192`", CHR, ['runExample("counter")', 'self.origin)) === "null"', '["+", "+", "+", "-"]', '"Count: 2"']),
    ("`:194-219`", CHR, ["The depth cases, through the editor, in the worker.", "for (const [kind, make] of typedKinds)", "for (const [kind, make] of parseKinds)", "no throw"]),
    ("`:221-226`", CHR, ["A long function body, then hello world, by the keys.", "length: 10_000", "long.note === TOO_LONG", '"keys"']),
    ("`:228-274`", CHR, ["A loop that never ends: Stop, then the limit.", "A `write` from another window than the program's frame", "window.postMessage({ kind: \"write\"", "another window's write reached the pane", 'page.click("#stop")', "STOPPED", "RUN_LIMIT", "check(slowest < 1000"]),
    ("`:276-281`", CHR, ["The program's own network: none.", "import dom", "fetch(", 'fetched.out.startsWith("failed: ")', "!requests.includes(PROBE)"]),
    ("`:283-286`", CHR, ["The program's output is text, never HTML.", "<b>bold</b> &amp; <i>", '#output b, #output i']),
    ("`:288-293`", CHR, ["Every request one of the page's files, none to another host.", "requests for files not the page's", "requests to another host", "the console has errors"]),
    ("`:296-303`", CHR, ["A compiler that cannot be loaded", "the worker's `load-error`", "await browser.newPage()", "${origin}${BROKEN}/", 'dataset.state === "error"', "The compiler could not be loaded: CompileError", "isDisabled()"]),
    ("`.github/workflows/ci.yml:358-411`", CI, ["# The playground (spec", "playground:", "name: Playground", "runs-on: ubuntu-24.04", "targets: wasm32-unknown-unknown", "components: clippy", "cargo build --locked -p nova-playground --profile playground --target wasm32-unknown-unknown", "cargo clippy --locked -p nova-playground --target wasm32-unknown-unknown -- -D warnings", "playwright@1.56.1 binaryen@132.0.0", "id: page", "wasm-opt --version", "--wasm-opt", "node tests/playground/node.mjs", "node tests/browser/playground.mjs", "actions/upload-artifact@v4", "steps.page.outcome == 'success'", "name: playground"]),
    ("`:484-487`", CI, ["wasm32 too, for the playground's check below.", "dtolnay/rust-toolchain@1.78", "targets: wasm32-unknown-unknown"]),
    ("`:528-534`", CI, ["The only place 1.78 sees the playground's wasm32 code", "cargo check --locked -p nova-playground --target wasm32-unknown-unknown", "RUSTFLAGS: -D warnings"]),
    ("`crates/nova-codegen-wasm/src/lib.rs:199-203`", CW, ['if cfg!(target_arch = "wasm32") {', "return compile(mir);"]),
    ("`crates/nova-codegen-wasm/src/shim/core.js:34-43`", "crates/nova-codegen-wasm/src/shim/core.js", ["let print = null;", "print(fd, s);"]),
    ("`shim/run.js:116-119`", "crates/nova-codegen-wasm/src/shim/run.js", ["print = options.print ?? null;"]),
    ("`Cargo.toml:138-151`", "Cargo.toml", ["[profile.playground]", "strip = true"]),
]

CITE = re.compile(r"`([^`\s]*):(\d+)(?:-(\d+))?`")


def main():
    doc = sys.argv[1] if len(sys.argv) > 1 else ADR
    text = open(doc, encoding="utf-8").read().split("\n")
    found = []
    for i, line in enumerate(text, 1):
        for m in CITE.finditer(line):
            if m.group(0) in NOT_CITES:
                continue
            found.append((i, m))
    bad = 0
    if len(found) != len(ROWS):
        print(f"{len(found)} citations in {doc}, {len(ROWS)} rows")
        bad += 1
    for k, ((i, m), row) in enumerate(zip(found, ROWS), 1):
        cite, path, words = row
        if m.group(0) != cite:
            print(f"#{k} line {i}: {m.group(0)} is not the row's {cite}")
            bad += 1
            continue
        a = int(m.group(2))
        b = int(m.group(3) or a)
        try:
            lines = open(path, encoding="utf-8").read().split("\n")
        except OSError as e:
            print(f"#{k} line {i}: {cite}: {e}")
            bad += 1
            continue
        if not (1 <= a <= b <= len(lines)):
            print(f"#{k} line {i}: {cite}: {path} has {len(lines)} lines")
            bad += 1
            continue
        span = lines[a - 1:b]
        if span[0].strip() == "" or span[-1].strip() == "":
            print(f"#{k} line {i}: {cite}: a blank first or last line in {path}")
            bad += 1
        body = "\n".join(span)
        missing = [w for w in words if w not in body]
        if missing:
            print(f"#{k} line {i}: {cite} ({path}:{a}-{b}) lacks {missing}")
            bad += 1
        else:
            print(f"#{k} line {i}: {cite} -> {path}:{a}-{b} ok ({len(words)} words)")
    print(f"cites: ok {len(found)}" if bad == 0 else f"cites: FAILED ({bad})")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
NOVA_61_EOF
```

  `recchk63.py`, the records' rule:

```sh
cat > "$P/exec61/recchk63.py" <<'NOVA_61_EOF'
#!/usr/bin/env python3
"""recchk63.py [FILE]...: Task 5's hash and privacy checks, run from the
repository's root, before the records commit. It reads the lines Task 5
adds against BASE, HEAD (Task 4's commit) unless BASE63 names another
(every line of an untracked file too), and every line of each FILE given
(the commit's message, its two trailer lines skipped).

hash: every word of 7 to 40 hex digits is a commit on `main` named by 8
  characters, or a word CLASSIFIED says is not a commit.
privacy: no local or scratch path, no branch but the records' own, no
  email, no model identifier or session link, no token, no person's name
  built from git (never written here), no owner's login.
files: exactly the six record files differ from BASE, none else is
  untracked or changed.
Prints what it found and `recchk: ok` or `recchk: FAILED`.
"""
import os
import re
import subprocess
import sys

BASE = os.environ.get("BASE63", "HEAD")
MAIN = "main"
BRANCH = "claude/loving-archimedes-frtf5q-61"
SIX = {"docs/adr/0063-the-playground.md", "CHANGELOG.md", "docs/phase-6-plan.md",
       "nova-spec/00-MASTER-SPEC.md", "nova-spec/14-CODEGEN.md", "agent.md"}
TRAILERS = {"Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>",
            "Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN"}
CLASSIFIED = {
    "150687bb": "a CRC: the runtime directory 0.5.0-150687bb (#154)",
    "4f8a6f1b": "a CRC: the runtime directory 0.5.0-4f8a6f1b (#153)",
    "9544304": "a size: S1 on #154", "9539848": "a size: S1 on #153",
    "12760111": "a size: N's .ll", "2104192": "a size", "1928580": "a size",
    "2107926": "a size", "1518906": "a size", "2106835": "a size",
    "5505024": "a size", "2359296": "a size", "4194304": "the stack in bytes",
    "1534479": "a size", "13303808": "a size", "14090240": "a size",
    "5000000": "the limit", "45954286014": "a run id (#153)",
    "45958198922": "a run id (main at 9142d541)", "46121925044": "a run id (#154 CI)",
    "46121924978": "a run id (#154 Release)",
}


def git(*a, check=True):
    r = subprocess.run(["git", *a], capture_output=True, text=True, encoding="utf-8", errors="replace")
    if check and r.returncode != 0:
        sys.exit(f"git {' '.join(a)}: {r.stderr.strip()}")
    return r.stdout


def added_lines():
    out = []
    cur = None
    for l in git("diff", "-U0", BASE).split("\n"):
        if l.startswith("+++ "):
            cur = l[6:] if l.startswith("+++ b/") else None
        elif l.startswith("+") and not l.startswith("+++") and cur:
            out.append((cur, l[1:]))
    for f in git("ls-files", "--others", "--exclude-standard").split("\n"):
        if f:
            out += [(f, l) for l in open(f, encoding="utf-8").read().split("\n")]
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
    owner = m.group(1) if m else None
    if owner:
        found.add(owner)
    return found


def main():
    lines = added_lines()
    for p in sys.argv[1:]:
        lines += [(p.rsplit("/", 1)[-1], l) for l in open(p, encoding="utf-8").read().split("\n")
                  if l.strip() not in TRAILERS]
    bad = 0
    # hash
    words = {}
    for f, l in lines:
        for m in re.finditer(r"(?<![0-9A-Za-z_])[0-9a-f]{7,40}(?![0-9A-Za-z_])", l):
            words.setdefault(m.group(0), set()).add(f)
    for w, fs in sorted(words.items()):
        if w in CLASSIFIED:
            print(f"hash {w}: {CLASSIFIED[w]}")
            continue
        full = git("rev-parse", "--verify", "--quiet", w + "^{commit}", check=False).strip()
        if full and len(w) == 8 and subprocess.run(["git", "merge-base", "--is-ancestor", full, MAIN]).returncode == 0:
            print(f"hash {w}: a commit on main ({git('log', '-1', '--format=%s', full).strip()[:50]})")
        else:
            print(f"FAIL hash {w} in {sorted(fs)}: not a commit on main by 8 characters, nor classified")
            bad += 1
    # privacy
    fam = "|".join(["op" + "us", "son" + "net", "hai" + "ku", "fa" + "ble"])
    scratch = os.environ.get("P", "/nonexistent")
    rules = [
        ("a local or scratch path", r"/tmp/|/home/|/root\b|/Users/|~/|(?<![\w$])\$P\b|scratch" + "pad"
         r"|\b(?:proto|split|exec|r|s|env)61\b"),
        ("a branch not the records'", r"(?<![\w/.-])(?:proto|split)/|\b[\w./-]+-ci\b"),
        ("an email", r"[\w.+-]+@[\w-]+(?:\.[\w-]+)*\.[A-Za-z]{2,}\b"),
        ("a model identifier or session link", r"\bclaude-(?:%s|instant|\d)|\b(?:%s)\b|claude\.ai/" % (fam, fam)),
        ("a token", r"\b(?:ghp|gho|ghs|ghu|ghr|github_pat)_\w{8,}"
         r"|(?<![A-Za-z0-9])(?=[A-Za-z0-9]*[A-Z])(?=[A-Za-z0-9]*[a-z])(?=[A-Za-z0-9]*[0-9])[A-Za-z0-9]{20,}(?![A-Za-z0-9])"),
    ]
    people = names()
    branches = 0
    for f, l in lines:
        for b in re.findall(r"\bclaude/[\w./-]+", l):
            if b.rstrip(".,;)`") != BRANCH and b.rstrip(".,;)`") != "claude/loving-archimedes-frtf5q-60":
                print(f"FAIL {f}: a branch not the records': {b}")
                bad += 1
            else:
                branches += 1
        for what, rx in rules:
            if re.search(rx, l, re.I):
                print(f"FAIL {f}: {what}: {l.strip()[:100]}")
                bad += 1
        if scratch in l:
            print(f"FAIL {f}: the scratch directory")
            bad += 1
        for n in people:
            if re.search(re.escape(n), l, re.I):
                print(f"FAIL {f}: a person's name, address or the owner's login (built from git): "
                      f"{re.sub(re.escape(n), '<name>', l.strip(), flags=re.I)[:90]}")
                bad += 1
    # files
    changed = {l for l in git("diff", "--name-only", BASE).split("\n") if l}
    untracked = {l for l in git("ls-files", "--others", "--exclude-standard").split("\n") if l}
    extra = (changed | untracked) - SIX
    if extra:
        print(f"FAIL files: not records: {sorted(extra)}")
        bad += 1
    print(f"recchk: {len(lines)} lines read, {len(words)} hex words, {branches} branch names (the records'), "
          f"{len(people)} names built; files {sorted(changed | untracked)}")
    print("recchk: ok" if bad == 0 else f"recchk: FAILED ({bad})")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
NOVA_61_EOF
```

  `redate.sh`, the records' day (decision 28):

```sh
cat > "$P/exec61/redate.sh" <<'NOVA_61_EOF'
#!/usr/bin/env bash
# redate.sh [--check] DATE: date the records commit DATE (YYYY-MM-DD, the
# commit's day in UTC). Task 5's block dates the records 2026-11-28 in
# exactly five places, each found by the words around it: ADR 0063's
# Status, "Accepted (DATE). Branch"; the plan's 6.1 note, "**Amended DATE
# (6.1, branch"; the master spec's and 14-CODEGEN's notes, "**Amended DATE
# (branch ..., ADR"; and agent.md's, "**Amended DATE (branch ...):**". The
# CHANGELOG's `### Added` carries no day, as spec 8 drafts it and as Phase
# 5's is written (the dated lines above them are notes, not entries).
# Each place is rewritten whatever date it holds, so the script can run
# again; with --check nothing is written. Then it checks, against 9142d541
# (on main) over the six record files alone: each place holds DATE; no line
# the records remove holds a date; and every other date in the lines they
# add is history, exactly as written, whatever DATE is: in ADR 0063 the
# spec's approval, the user's decisions and the local measurements, each of
# 2026-11-28, and the spike's 2026-11-26; in the plan's note the user's
# rulings of 2026-11-28. Dates in file names (DATE-phase-...) are names,
# not dates. Run from the repository's root, after the block is applied,
# before or after the commit.
set -euo pipefail
MODE=write
if [ "${1:-}" = --check ]; then MODE=check; shift; fi
D=${1:?usage: redate.sh [--check] DATE}
[[ $D =~ ^20[0-9][0-9]-[01][0-9]-[0-3][0-9]$ ]] && [ "$(date -u -d "$D" +%F 2>/dev/null)" = "$D" ] ||
  { echo "redate: not a date: $D" >&2; exit 1; }
MODE=$MODE D=$D python3 - <<'PY'
import collections, os, re, subprocess, sys
D, MODE = os.environ["D"], os.environ["MODE"]
DATE = r"\d{4}-\d{2}-\d{2}"
B = re.escape("`claude/loving-archimedes-frtf5q-61`")
SIX = ["docs/adr/0063-the-playground.md", "CHANGELOG.md", "docs/phase-6-plan.md",
       "nova-spec/00-MASTER-SPEC.md", "nova-spec/14-CODEGEN.md", "agent.md"]
PLACES = [
    ("ADR 0063's Status", SIX[0], r"(?m)^(Accepted \()(%s)(\)\. Branch %s)$" % (DATE, B)),
    ("the plan's 6.1 note", SIX[2], r"(?m)^(\*\*Amended )(%s)( \(6\.1, branch %s,)$" % (DATE, B)),
    ("the master spec's note", SIX[3], r"(?m)^(\*\*Amended )(%s)( \(branch %s, ADR)$" % (DATE, B)),
    ("14-CODEGEN's note", SIX[4], r"(?m)^(\*\*Amended )(%s)( \(branch %s, ADR)$" % (DATE, B)),
    ("agent.md's note", SIX[5], r"(?m)^(\*\*Amended )(%s)( \(branch %s\):\*\*)$" % (DATE, B)),
]
HISTORY = {
    SIX[0]: {"2026-11-26": 1, "2026-11-28": 3},
    SIX[2]: {"2026-11-28": 1},
}
bad = 0
for name, path, rx in PLACES:
    text = open(path, encoding="utf-8").read()
    n = len(re.findall(rx, text))
    if MODE == "write" and n == 1:
        text = re.sub(rx, lambda m: m.group(1) + D + m.group(3), text)
        open(path, "w", encoding="utf-8").write(text)
    got = [m.group(2) for m in re.finditer(rx, text)]
    ok = got == [D]
    bad += not ok
    print(f"redate: {name} ({path}): {', '.join(got) or 'NOT FOUND'}{'' if ok else '  <- FAILED'}")
def lines(sign):
    d = subprocess.run(["git", "-c", "core.quotepath=off", "diff", "--no-color", "--no-ext-diff",
                        "--src-prefix=a/", "--dst-prefix=b/", "-U0", "9142d541", "--", *SIX],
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
        u = subprocess.run(["git", "ls-files", "--others", "--exclude-standard", "--", *SIX], capture_output=True,
                           text=True, encoding="utf-8", check=True).stdout.split()
        for p in u:
            out += [(p, l) for l in open(p, encoding="utf-8").read().splitlines()]
    return out
texts = collections.defaultdict(str)
for f, l in lines("+"):
    texts[f] += l + "\n"
for name, path, rx in PLACES:
    texts[path] = re.sub(rx, lambda m: m.group(1) + "PLACE" + m.group(3), texts[path], count=1)
found = {f: dict(collections.Counter(re.findall(r"(%s)(?!-phase)" % DATE, t))) for f, t in texts.items()}
found = {f: c for f, c in found.items() if c}
for f in sorted(set(found) | set(HISTORY)):
    ok = found.get(f, {}) == HISTORY.get(f, {})
    bad += not ok
    print(f"redate: history in {f}: {', '.join(f'{k} {v}' for k, v in sorted(found.get(f, {}).items()))}"
          + ("" if ok else f"  <- FAILED, expected {HISTORY.get(f, {})}"))
gone = [(f, l) for f, l in lines("-") if re.search(DATE, l)]
for f, l in gone:
    print(f"redate: FAILED: a removed line holds a date: {f}: {l.strip()[:80]}")
bad += len(gone)
print("redate: ok" if not bad else "redate: FAILED")
sys.exit(1 if bad else 0)
PY
NOVA_61_EOF
```

- [ ] **Step 2: The records.** `patch_block t5-code`.

<!-- patch t5-code -->
````diff
diff --git a/CHANGELOG.md b/CHANGELOG.md
index fd1e988e..343eddb8 100644
--- a/CHANGELOG.md
+++ b/CHANGELOG.md
@@ -19,6 +19,26 @@ playground will compile Nova in the browser with the Rust `nova`'s own
 front end and WASM backend, built for WebAssembly. Nothing in `nova`
 changes yet.
 
+### Added
+
+- **The playground,** a page that compiles Nova in the browser with
+  `nova`'s own front end and WASM backend, built for WebAssembly by the
+  unpublished crate `nova-playground`, and runs the program in a
+  sandboxed frame of its own: an editor that opens on hello world, Run
+  and Stop, eight examples to pick from, the diagnostics as `nova`
+  prints them, and a program's output. The program has no network, and
+  one still running after 10 seconds is stopped, though a page waiting
+  for clicks is left to wait. A function too long for the compiler in
+  the browser is named, with the advice to split it. In CI the compiler
+  is 657,316 bytes gzipped, after `wasm-opt`, and compiles hello world
+  the first time in 82.2 ms in Chromium. The page is a CI artifact,
+  `playground`, until 6.8 puts it on the site; no release carries it
+  (6.1, ADR 0063).
+- **`init` takes `print(fd, text)`:** a WASM build's `app.js` hands it
+  every write to standard output (1) and error (2), whole and in order,
+  in place of Node's streams or the console. Without it nothing changes
+  (6.1, ADR 0063).
+
 ## [0.5.0] - 2026-11-24
 
 **Phase 5, "Self-hosting", is released.** This is the `v0.{phase}.0`
diff --git a/agent.md b/agent.md
index 7c27aab6..e1307de0 100644
--- a/agent.md
+++ b/agent.md
@@ -164,6 +164,14 @@ which `nova-cli` builds through `nova-driver`'s `build_test_program_with`;
 `nova-lsp` depends on `nova-doc`, whose rule hides an example's hidden
 lines in hover (`docs/adr/0035-doc-tests.md`).
 
+**Amended 2026-11-28 (branch `claude/loving-archimedes-frtf5q-61`):**
+`nova-playground`, `publish = false`, is the playground's compiler: the
+front-end crates and `nova-codegen-wasm`, built for
+`wasm32-unknown-unknown`, compiling one source text behind a C ABI for
+the page's worker; the steps of `nova-driver`'s front end it needs are
+copied, and a test holds them to the driver. It depends on no external
+crate (`docs/adr/0063-the-playground.md`).
+
 ---
 
 ## 6. Compilation Pipeline (Data Flow)
diff --git a/docs/adr/0063-the-playground.md b/docs/adr/0063-the-playground.md
new file mode 100644
index 00000000..910cfea6
--- /dev/null
+++ b/docs/adr/0063-the-playground.md
@@ -0,0 +1,834 @@
+# ADR 0063 — The playground
+
+## Status
+
+Accepted (2026-11-28). Branch `claude/loving-archimedes-frtf5q-61`
+(`docs/superpowers/specs/2026-11-28-phase-6-1-the-playground-design.md`,
+which the user approved on 2026-11-28 as drafted, and its plan
+`docs/superpowers/plans/2026-11-28-phase-6-1-the-playground.md`),
+written as 6.1's prototype was built, from `main` at `9142d541` (6.0,
+#153). It carries out ADR 0062 decision 3. CI's figures (§12) are from
+the prototype's draft pull request #154, measurement only, closed
+unmerged, as 5.5a's #144; every job passed. It names `main`'s commits
+only.
+
+The user's decisions, each of 2026-11-28, quoted in the spec's §11 and
+its dated amendment:
+- **B1 to B12,** the brainstorm's: a new crate, not published (B1); the
+  target in a Playground job and in the MSRV job on 1.78 (B2, B3);
+  `[profile.playground]` (B4); `std/dom` in a sandboxed frame with one
+  example (B5); a `<textarea>`, no npm package (B6); no share links
+  (B7); a fixed list of eight (B8); the compiler in a worker (B9); no
+  network for programs (B10); no release asset (B11); the limits
+  asserted in CI (B12).
+- **The spec,** "อนุมัติตามร่าง (แนะนำ)", approved as drafted; **the
+  prototype's resources,** "ให้ draft PR หาคำตอบ (แนะนำ)": no local 1.78
+  target and no local binaryen, the draft pull request measuring them.
+- **R1,** "ใช้ z ไม่มี LTO (แนะนำ)": `z` without LTO (§4). **R2,** "ใช้
+  classic worker (แนะนำ)": console programs in a classic worker (§6).
+  **R3,** "ยอมรับ + บันทึก (แนะนำ)": a looping `std/dom` program in the
+  headless shell, accepted and recorded (§13). **R4:** the push and the
+  draft pull request, allowed. **R5,** "บันทึก ดูอีกทีใน PR จริง
+  (แนะนำ)": Linux `selfhost.rs` over its line on #154, the runner's
+  (§14). **R6,** "บันทึกไว้ แก้ทีหลัง (แนะนำ)": MSRV's cache step under
+  cargo 1.78, recorded and not fixed in 6.1 (§14).
+
+Part 1 (the Rust side and the shim) built what §1 to §5 record: the
+crate, codegen's thread on wasm32, the shadow stack, the profile and the
+print hook, with the host tests (§9). Part 2 (the page, its tests and
+CI) built §6 to §10: R1's profile, the page and its build, the fixed
+list, the Node and Chromium tests, the CI job and the MSRV step. Part 3
+wrote the records: §11 to §16 and the Consequences, with CI's figures.
+
+## Context
+
+ADR 0062 decision 3 makes the playground S0 in the browser: S0's front
+end, from the lexer to MIR, and its WASM backend, built for
+`wasm32-unknown-unknown`, compile one source text in the page, std
+embedded, into diagnostics or `app.wasm` and `app.js`; the program runs
+in a sandbox away from the site's origin, through hand-written JS glue,
+with no `wasm-bindgen` (`docs/adr/0062-phase-6-scope.md:114-139`). Its
+limits: the compiler under 5 MB gzipped; hello world compiled in under
+2 s in Chromium; every depth case at the parser's limit, 128, survived
+with no trap; 6.1's gate measures the size and hello world's time again,
+in CI (`:125-128`). A long function body, which overflows codegen's
+recursion in the browser, is caught on the page (Q1), and S0's codegen
+does not change before the freeze (`:129-134`). Decision 12 asks the
+crate and the CI target in 6.1's spec (`:186-191`), which B1 to B3
+answered.
+
+The spike of 2026-11-26, its code not committed, measured S0's parts
+built for wasm32 on Rust 1.97 (ADR 0062's figures, `:193-228`): at `z`
+with LTO, one codegen unit and `strip`, 519,967 bytes gzipped (1,534,479
+raw), hello world's first compile 126 ms in Chromium, the compiler ready
+60 ms after navigation; every depth case at 128 survived on the main
+thread and in a worker; Rust's shadow stack, 1 MiB by default, passed
+at 768 KiB and trapped at 512 KiB at 128; in a worker 1,500 `if`s in a
+row compile and 2,000 overflow, 600 `while` loops and 800. It left
+unmeasured a build on 1.78, the size after `wasm-opt`, Chromium in CI, a
+worker's exact headroom and `std/dom` programs (`:225-228`). The spec's §6 gave the
+prototype those, and how `cdylib` and `rlib` build under the profile,
+what a sandboxed `srcdoc` frame allows, and whether `Cargo.lock` keeps
+`version = 3`.
+
+## Decision
+
+### 1. The crate `nova-playground` (B1)
+
+**Files,** in `crates/nova-playground/`: `Cargo.toml`; `build.rs` (§3);
+`src/lib.rs`, 382 lines, the API, the copied front end and six unit
+tests; `src/abi.rs`, 147 lines, the C ABI; `tests/` (§9).
+
+**The manifest:** the workspace's version, edition, `rust-version`,
+licence and links; `publish = false` under a comment saying why
+(`crates/nova-playground/Cargo.toml:10-14`); `crate-type = ["cdylib",
+"rlib"]` and `bench = false` (`:16-23`); `nova-ast`,
+`nova-codegen-wasm`, `nova-diagnostics`, `nova-hir`, `nova-lexer`,
+`nova-mir`, `nova-parser`, `nova-resolver` and `nova-typeck` as `{
+workspace = true }` (`:25-34`), the exact pins `release_manifests.rs`
+asks, `nova-std` coming through the resolver; the dev-dependency
+`nova-driver` by path (`:36-39`). It is not in `[workspace.dependencies]`,
+which holds the published crates. **`cdylib` and `rlib`:** on wasm32 the
+`cdylib` is the module, with its exports; the `rlib` is what the host
+tests link. Host builds also link an export-less shared library: 0.5 s
+for the member locally.
+
+**The API, on every target** (`crates/nova-playground/src/lib.rs:26-55`):
+`FILE_NAME`, `"main.nova"`; `Outcome`, `Compiled { wasm, js, page,
+warnings }`, `Failed { text, errors }` or `Internal { text }`; and
+`compile(source: &str) -> Outcome`, which compiles `source` as `nova
+build --target wasm` compiles a loose `main.nova` that imports no file,
+std embedded.
+- **`page`** is true when MIR imports one of `std/dom`'s functions, an
+  extern of `ExternAbi::Js` whose symbol starts with `dom_` (`:115-123`);
+  all 58 of `std/dom`'s externs are `dom_…`, and `std/rt`'s own `host_…`
+  externs, which every program that collects reaches, do not count.
+- **A `Limit`** of WebAssembly's is `Failed`: the warnings, then
+  `Error: ` and its words, as `nova` ends with it, and one error
+  (`:68-75`). **Any other error of the backend's or the shim's** is
+  `Internal`, under `build_program_wasm`'s context, "internal WASM
+  codegen error (this is a compiler bug)", laid out as `anyhow` reports
+  `main`'s error, with its "Caused by:" lines and never a backtrace
+  (`:76-113`); it is built from the error's chain, so the crate needs no
+  `anyhow`.
+
+**The C ABI** (`src/abi.rs`), compiled on wasm32 alone (`lib.rs:17-18`):
+
+| Export | Signature | What it does |
+|---|---|---|
+| `alloc` | `(len: usize) -> *mut u8` | a buffer for the source's UTF-8 (`abi.rs:55-63`) |
+| `dealloc` | `(ptr: *mut u8, len: usize)` | frees it (`:65-74`) |
+| `compile` | `(ptr: *const u8, len: usize) -> *const u32` | nine words: the status; `app.wasm`'s, `app.js`'s and the text's address and length; the error count; `page`, 0 or 1 (`:76-123`) |
+| `panic_info` | `() -> *const u32` | two words a panic hook fills: the message's address and length, zero until a panic (`:125-130`) |
+
+Status 0 is compiled, the text holding the warnings; 1 failed; 2
+internal. The last compile's buffers are dropped when the next begins
+(`:89-90`), and live until then. Invalid UTF-8 is replaced, not refused
+(`:93`). The module imports nothing and exports `memory` with the four.
+The panic hook is set at the first compile (`:132-147`); a panic traps
+after it (`panic = "abort"` on wasm32), so JS takes `panic_info`'s
+address when it instantiates (`tools/playground/compiler.js:53-59`) and
+reads the message from memory after a trap, never calling the dead
+instance. **All the crate's `unsafe` is in `abi.rs`,** allowed there
+(`abi.rs:15`) against the crate's `#![deny(unsafe_code)]` (`lib.rs:15`),
+for 6.6's inventory; `#[no_mangle]`, the form 1.78 takes.
+
+**The front end, copied:** `nova-driver` cannot be the entry (it
+depends on the native backends and runtime, and its front end is private
+and prints to standard error), so its steps are copied, about 145 lines
+of code after rustfmt, each copy's doc comment naming its original in
+`crates/nova-driver/src/` (unchanged):
+
+| Step (`nova-playground/src/lib.rs`) | Copied from |
+|---|---|
+| lex and parse, their diagnostics (`:204-222`) | `program.rs:437-447`, in `load_program` |
+| every `@test` function dropped (`:224-233`) | `strip_test_functions`, `lib.rs:1697-1714`, a loose root's case |
+| WASM's std registered (`:235-247`) | `register_std`, `lib.rs:747-758` |
+| resolve, check, the entry's `main`, `std/rt`'s functions, MIR (`:155-202`) | `FrontendContext::check`, `lib.rs:1579-1615`; `lower_to_mir_for`, `:1349-1361` |
+| verbatim (`:249-304`) | `NOT_THE_ENTRY_MAIN` `:967`, `runtime_impls` `:978-995`, `mir_options` `:998-1003`, `keep_the_entry_main` `:1009-1025` |
+| errors counted, diagnostics kept, rendered once by `render_to_string` (`:125-153`) | `FrontendContext::render`, `lib.rs:1460-1481` |
+| the module and its shim (`:64-92`) | `build_program_wasm`, `lib.rs:866-878` |
+
+Each stage stops on an error, as `check` does. The equality test holds
+the copy to the driver (§9).
+
+**`Cargo.lock`:** one block of 16 lines, `nova-playground` 0.5.0 with
+its ten member dependencies, the nine and `nova-driver`, between
+`nova-parser`'s and `nova-pm`'s (`Cargo.lock:1183-1197`); 255 packages;
+`version = 3` kept (`Cargo.lock:3`), by cargo 1.97 locally and read by
+1.78. **`UNPUBLISHED`** is `[&str; 4]` with `nova-playground`
+(`crates/nova-cli/tests/release_manifests.rs:20-31`), its test
+`exactly_the_four_crates_nova_does_not_need_are_unpublished` (`:169`);
+the 20 published crates, `publish-crates.sh` and the package gate are
+unchanged. `ARCHITECTURE.md`'s table has the crate's row
+(`ARCHITECTURE.md:49`).
+
+### 2. Codegen's thread on wasm32
+
+At the start of `compile_module`
+(`crates/nova-codegen-wasm/src/lib.rs:199-203`): on wasm32, which has
+no threads to start, `compile` runs on the caller's stack, which the
+playground's build sets; elsewhere the 256 MB thread, its stack and the
+panic's resume run as before. `cfg!`, not `#[cfg]`: `cfg!` is a
+constant `false` natively, both branches type-check on every target, and
+`STACK` stays used on wasm32, where `-D warnings` would refuse a dead
+constant. Before the patch every compile on wasm32 was status 2,
+"starting the compiling thread: operation not supported on this
+platform" (part 1, the patch's test first). Natively the backend's tests
+and the WASM suite, unchanged, hold it; on wasm32 every compile of the
+Node and Chromium tests.
+
+### 3. The shadow stack
+
+`crates/nova-playground/build.rs:10-14` prints
+`cargo:rustc-link-arg-cdylib=-zstack-size=4194304` when
+`CARGO_CFG_TARGET_ARCH` is `wasm32`, else nothing: no host linker sees
+it, no `RUSTFLAGS` drops it (the MSRV job sets one), and a local build
+equals CI's. **4 MiB:** a fresh instance's memory is 84 pages, 5,505,024
+bytes (36 pages, 2,359,296 bytes, without the argument). Every overflow
+whose error was read, the depth cases under a reduced V8 stack in Node
+and 10,000 `if`s in a row, was V8's `RangeError`, never Rust's
+out-of-bounds trap, and no depth case threw at V8's full stack: V8 runs
+out first, so an overflow is one kind of error (§7), and the spec's 8
+MiB was not needed.
+**Held by** the Node test: a fresh instance's memory is over 4 MiB
+(`tests/playground/node.mjs:45`).
+
+### 4. The profile and `wasm-opt` (B4, R1)
+
+**The profile** (`Cargo.toml:138-151`): `[profile.playground]`,
+`inherits = "release"`, `opt-level = "z"`, `codegen-units = 1`, `strip =
+true`, under a comment naming the spec and the ruling. Only `cargo build
+--profile playground` uses it; no other profile exists, and no line
+starts with `version = `, which the release scripts read.
+
+**No LTO (R1).** Cargo does not apply LTO to a crate whose types
+include `rlib`: with B4's `lto = true`, the verbose build passed `-C
+opt-level=z -C codegen-units=1 -C strip=symbols` and no `-C lto`. Part
+1 measured both, Node 22, the module as cargo writes it:
+
+| | `z`, both crate types, no LTO (as built) | `z` with LTO, `cdylib` alone (measured, reverted) |
+|---|---|---|
+| Size, raw / zlib level 9 | 2,107,926 / 665,686 bytes | 1,518,906 / 515,370 bytes |
+| Hello world's first compile / median of five | 115 / 62.9 ms | 99.6 / 52.8 ms |
+| V8's stack depth 128 needs (Node's 984 KB) | 300 to 350 KB | 400 to 450 KB |
+
+The user's ruling, R1: keep the one crate with both types, as the spec
+has it, drop the `lto = true` Cargo ignores and say why in the comment;
+B4's fallback becomes opt-level 3 without LTO. `z` without LTO is about
+150 KB larger gzipped, well within the limit, and leaves V8 more room at
+depth 128. A `cdylib`-only crate (a fifth unpublished crate, a second
+block) and `cargo rustc --crate-type cdylib` (local and CI builds
+differing) were the options not taken. After R1: 2,106,835 bytes raw,
+665,462 gzipped locally (cargo's metadata hashes move a few bytes).
+
+**`wasm-opt`** (`tools/playground/build.mjs:28-34`, `:53-57`): binaryen
+132.0.0, `wasm-opt -Oz --enable-bulk-memory --enable-multivalue
+--enable-nontrapping-float-to-int --enable-reference-types`, the
+spec's expected flags, stable's wasm32 features beyond binaryen's
+defaults. In CI it ran silently and the module it wrote passed the Node
+and Chromium tests: 2,104,192 bytes raw, 1,928,580 after it (8.35% less),
+657,316 gzipped (§12). B4's fallback was not needed: depth 128 survived
+in CI's worker, and the long-body limits are above the spike's (§11).
+
+### 5. The shim's print hook
+
+`init({ wasm, print })`: `print(fd, text)` takes each write to standard
+output (1) and error (2) whole. `let print = null;` beside `pending`,
+and `write` hands every write to it first, before Node's streams
+(`crates/nova-codegen-wasm/src/shim/core.js:34-43`); `init` sets it
+from `options.print ?? null` (`shim/run.js:116-119`). Every `app.js`
+grows by 328 bytes (`core.js` 163, `run.js` 165). **Without `print`**
+every byte goes where it went: `node app.js`'s streams, the console a
+whole line at a time, the rest at the end. `nova build --target wasm`'s
+output, the WASM suite, `tests/dom/` and the Browser job are otherwise
+unchanged; `nova-codegen-wasm`'s packaged crate is 195 bytes larger
+(§12).
+
+### 6. The page (B5 to B10)
+
+**Files,** in `tools/playground/`, beside `tools/vscode-nova/`:
+
+| File | What it holds |
+|---|---|
+| `index.html` | the examples' `<select>`, Run, Stop, the status line, the editor, the output pane, the program's frame, and the page's policy |
+| `style.css` | the look, light and dark |
+| `page.js` | the worker, Run, Stop, the limits, each Run's frame, the messages |
+| `compiler.js` | the compiler's driver, shared with the Node test: compile the module once, instantiate, call the ABI, classify a throw (§7), instantiate afresh |
+| `worker.js` | the compiler's module worker over `compiler.js` |
+| `runner.js` | the script of each Run's frame |
+| `examples.txt`, `examples/` | the fixed list (§8); `type_error.nova` and `.txt`, `hello.stdout`, `producer_consumer.stdout` |
+| `build.mjs` | `node tools/playground/build.mjs <compiler.wasm> <out> [--wasm-opt]` |
+
+**The build,** on Node's built-in modules alone: `wasm-opt` when asked
+(§4); the six page files and the module, as `nova_playground.wasm`;
+the runner's SHA-256 written into `index.html`'s policy in place of
+`sha256-RUNNER_HASH`, refusing a runner that holds a closing script tag
+or `<!--` (`build.mjs:61-76`); `examples.json` from `examples.txt`, each
+source and expected text read where it lives, so the sources are kept
+once (`:78-93`): eight files in all. It prints the raw, optimised and
+gzipped sizes (zlib level 9, as `tests/browser/spa.mjs` measures) and
+fails at 5,000,000 bytes gzipped or more (B12; `:95-105`). Every URL in
+the page is relative, for 6.8's `/nova/` base.
+
+**The editor (B6, B7):** a `<textarea>` (`index.html:30`); Tab inserts
+four spaces, Ctrl or Cmd with Enter runs (`page.js:228-236`); it opens
+on hello world. Nothing is stored or read from the URL: no share links.
+The status line's `data-state`, `data-run`, `data-ready-ms` and
+`data-compile-ms` are what the tests read (`page.js:7-11`).
+
+**The compiler (B9):** `worker.js`, a module worker of the page's
+origin, fetches `nova_playground.wasm`, `WebAssembly.compile`s the bytes
+once, whatever the MIME type, and instantiates; it posts `ready` with
+its time, or `load-error`, and answers each `{ id, source }` with
+`compiled` (`wasm`, `js`, `page`, `warnings`), `failed` (`text`,
+`errors`), `too-long` or `internal` (`text`), each with `ms`
+(`worker.js:14-32`; `compiler.js:73-107`). After a throw the next
+compile runs on a fresh instance of the module already compiled.
+
+**The program (B5, B10).** Each Run removes the last frame and makes a
+fresh `<iframe sandbox="allow-scripts">`, no `allow-same-origin`, so its
+origin is opaque; its `srcdoc` holds its own policy, `<div id="app">`
+and the runner inline under a nonce made for that Run
+(`page.js:162-180`). The runner posts `ready`; the page posts `{ js,
+wasm, page }`, the module's buffer transferred; the runner loads
+`app.js` from a `blob:` URL, since the page's policy, which the frame
+also obeys, refuses inline code the runner would make, and calls
+`init({ wasm, print })`, posting each write, then `end` when `init`
+resolves or `error` if it rejects (`runner.js:31-42`). The page takes
+only messages whose `source` is that frame's window and shows them by
+`textContent`, never as HTML, standard error styled apart
+(`page.js:199-226`).
+- **A program that draws** (`page`) runs on the frame's thread, the
+  frame shown (`runner.js:58-61`): a `std/dom` program draws there, and
+  its listeners live until Stop or the next Run.
+- **A console program runs in a classic worker** the runner starts from
+  a `blob:` URL, which imports `app.js` itself (`runner.js:62-66`), the
+  frame hidden (R2): Chromium does not start a module worker from a
+  `blob:` URL in an opaque origin, even with no policy at all, where a
+  classic worker starts, instantiates WebAssembly, imports a `blob:`
+  module and is refused `fetch`. Removing the frame closes the worker.
+
+**The policies, as written.** The page's (`index.html:12`):
+
+```
+default-src 'none'; script-src 'self' 'sha256-RUNNER_HASH' blob: 'wasm-unsafe-eval'; worker-src 'self' blob:; connect-src 'self'; style-src 'self'; base-uri 'none'; form-action 'none'
+```
+
+with the runner's hash in place of `RUNNER_HASH`. Each frame's
+(`page.js:166`), the nonce 32 hexadecimal digits:
+
+```
+default-src 'none'; script-src 'nonce-…' blob: 'wasm-unsafe-eval'; worker-src blob:; connect-src 'none'
+```
+
+A `srcdoc` frame obeys both: the page's admits the runner by its hash,
+the frame's by its nonce, and both `blob:` for `app.js` and the worker
+and `'wasm-unsafe-eval'` for the program's module. **Nothing reaches
+the network:** a program's `fetch` fails, and the server sees no
+request. The page's policy alone, `connect-src 'self'`, would let a
+frame reach the page's own origin; the frame's own policy is what stops
+it. Neither allows inline styles, so a `std/dom` program's `style`
+attribute does nothing.
+
+**The limits and Stop** (`page.js:13-14`). A program not at `end` 10 s
+after its frame was made is stopped (`:179`); a compile past 30 s, or
+Stop during one, replaces the worker (`:111-135`, `:240-248`); Stop
+works at any time; each removes the frame and its worker and says so. A
+program whose `init` resolved, a `std/dom` program waiting on clicks, is
+not timed. **No npm package:** the browser alone.
+
+### 7. Long function bodies (Q1)
+
+The structurer recurses once per sequential join or loop
+(`crates/nova-codegen-wasm/src/lib.rs:61-63`), so a long body runs out
+of stack in the browser where natively it builds. **Caught in the
+worker** by `compiler.js` (`:27-35`), which drops the instance: a
+`RangeError` about the call stack, or a `RuntimeError` "memory access
+out of bounds", with no panic message, is `too-long`; any other throw,
+one with a panic message, or status 2 is `internal`. Part 1's 10,000
+`if`s in a row: `RangeError: Maximum call stack size exceeded` with no
+panic message in 230 ms, a fresh instance in 2.5 ms, hello world after
+it. 10,000 `while` loops reach WebAssembly's locals limit first, a
+`Limit`: "Error: function `main` needs 80005 locals, but WebAssembly
+allows 50000", one error.
+
+**The page's messages,** as the spec drafts them (`page.js:16-22`,
+`:74-83`, `:146-148`):
+- *Too long:* "The playground's compiler ran out of stack on this
+  program: one of its functions is probably too long for the compiler in
+  the browser. Splitting it into smaller functions should help, and
+  `nova build --target wasm` compiles it as it is on your own machine."
+- *Internal:* "The compiler failed on this program: an internal error, a
+  bug in Nova. Please report it with the program. The compiler said:"
+  and the panic's message or the error.
+- *Diagnostics:* the text, then "could not compile due to N previous
+  error(s)", `nova`'s words without its `Error: `.
+- *The limits:* "Stopped: the program was still running after 10
+  seconds."; "Stopped."; "The compiler took more than 30 seconds and was
+  restarted."
+
+The program's own overflow stays the shim's `nova: stack overflow`.
+**No new error code:** JS, not the compiler, says it, and the playground
+is outside the stability promise (ADR 0062 decision 5); 6.7's index
+needs no entry. The iterative structurer stays on the backlog.
+
+### 8. The fixed list (B8)
+
+`tools/playground/examples.txt:7-14`, one line each, `name | label |
+source | expected`, each path from the repository's root, each program
+within WASM's std:
+
+| Name | Source | Expected |
+|---|---|---|
+| hello | `examples/01-hello-world/src/main.nova` | `tools/playground/examples/hello.stdout`, `Hello, World!` |
+| producer-consumer | `examples/03-producer-consumer/src/main.nova` | `tools/playground/examples/producer_consumer.stdout`, `got 1` to `got 5`, `done` |
+| traits | `tests/runtime/traits.nova` | its `.stdout` |
+| json_round_trip | `tests/runtime/json_round_trip.nova` | its `.stdout` |
+| collections | `tests/runtime/collections.nova` | its `.stdout` |
+| iterator | `tests/runtime/iterator.nova` | its `.stdout` |
+| counter | `examples/06-counter-spa/src/main.nova` | `-`: it draws, `Count: 2` after `+` three times and `-` once |
+| type_error | `tools/playground/examples/type_error.nova` (new) | `tools/playground/examples/type_error.txt`, E0010 at `main.nova:5:21` |
+
+`hello.stdout` and `producer_consumer.stdout` copy `run_tests.rs`'s
+strings. `type_error.txt` is `nova run`'s standard error on the file
+named `main.nova`, its closing `Error: could not compile due to 1
+previous error` line with it, which the page writes in its own words
+(§7): the tests compare the diagnostics with the file less that line.
+
+### 9. The tests
+
+Each was seen to fail first: the unit tests and five equality tests
+against a stub `compile`, the list's test with `examples.txt` moved
+aside, the print hook's first test before the shim's change (its second
+keeps the old behaviour, and failed under a mutant), the manifests' with
+four unpublished against three, the Node and Chromium tests on an empty
+page directory. Five checks came later, each for one of the plan's
+mutants that the prototype's tests let pass (the table below): the
+equality test's seventh, the Node test's checks of the classification,
+of a fresh instance after a throw and of `build.mjs`'s limit, and the
+Chromium test's program printing HTML. Three more came with the plan's
+first fact-check: the Node test's check that the ABI keeps `compile`'s
+buffers until the next compile (the mutant freeing `app.wasm`'s buffer
+early, first thought unreachable, fails it) and of `build.mjs`'s two
+guards, and the Chromium test's page without its compiler; and two with
+its second: the runner guard's `<!--`, and the Chromium test's `write`
+from another window (the mutant taking any window's messages, also
+first thought unreachable, fails it). No test touches the internet: the
+page is served from 127.0.0.1, port 0. Fixed temporary names,
+`nova-playground-test-<name>`.
+1. **Six unit tests** (`crates/nova-playground/src/lib.rs:331-381`):
+   hello world compiles (`\0asm`, the shim's `init`, `page` false, no
+   warnings); a type error fails with one error in `main.nova`; warnings
+   travel with a success; an `@test` function is dropped; the counter
+   draws; an empty source fails (E0601).
+2. **The equality test,** `tests/the_same_as_nova_driver.rs`, seven tests,
+   each case on a thread of `nova_driver::PIPELINE_STACK` (`:49-57`),
+   written as `main.nova` in a fresh directory and built by
+   `nova_driver::build_program_wasm` (`:59-108`): every program of
+   `examples.txt`, and inline sources with an `@test` function, an
+   import of a missing module, a lex error, a parse error, and an `impl
+   String` overlapping std's, whose E0074 names `<std/strings>` as
+   `nova`'s does (`:242-256`). A
+   success's `app.wasm` and `app.js` equal `compile`'s byte for byte; a
+   failure's error count equals `Outcome::Failed`'s, and its text
+   `render_to_string` over `nova_driver::analyze`'s diagnostics, the
+   file named `main.nova`; type_error's text, with `nova`'s closing
+   line, equals `type_error.txt`; `page` is set for the counter alone;
+   `examples.txt` holds the eight, each path there (`:136-197`).
+3. **The print hook,** `tests/print_hook.rs`, two tests, skipped without
+   `node` unless `NOVA_REQUIRE_NODE=1`, as CI sets: `print("a")`,
+   `println("b")`, `eprintln("c")`, `print("d")`, compiled by `compile`
+   and run by Node with `init({ wasm, print })`, give the hook
+   `[1,"a"]`, `[1,"b\n"]`, `[2,"c\n"]`, `[1,"d"]` in order, and Node's
+   streams nothing (`:86-112`); without `print`, `node app.js` prints
+   `ab\nd` and `c\n` as before (`:114-125`).
+4. **Codegen's `cfg`:** natively, the backend's tests and the WASM
+   suite, unchanged; on wasm32, every compile of 6 and 7. **5. The
+   manifests:** `release_manifests.rs`, eight tests, four unpublished.
+6. **The Node test,** `tests/playground/node.mjs <page>`, on the shipped
+   module through the page's `compiler.js`: a fresh instance's memory
+   over 4 MiB (`:45`); each console example run by `init({ wasm, print
+   })` from a `data:` import, against its text, standard error empty;
+   `page` for the counter alone; type_error's text and one error
+   (`:62-79`); hello world compiled through the ABI's own calls, then 64
+   buffers of 64 KiB allocated and filled, and `app.wasm` read again
+   through the nine words, unchanged: the ABI keeps `compile`'s buffers
+   until the next compile (`:81-99`); the depth cases of
+   `tests/playground/depth.mjs`, 5.1b's
+   26 kinds of `crates/nova-parser/tests/depth.rs` and 16 that
+   type-check, written afresh: at 128 no throw, 15 typed kinds printing
+   what they should and nested `fn` items E0900, as natively; at 129
+   all P0002 (`:101-125`); 10,000 `if`s `too-long`, the instance's memory
+   a fresh one's after it, then hello world; 10,000 `while` loops at the
+   locals limit (`:127-141`); `tooLong` itself, a throw with a panic's
+   message internal whatever the throw (`:143-148`); `build.mjs` on
+   5,000,000 random bytes, in `nova-playground-test-limit`, failing
+   with its limit's message (`:150-160`); and its two guards, a runner
+   holding a closing script tag, one holding `<!--`, and an `index.html`
+   without its placeholder, each on a copy of the page's files with no
+   examples, in `nova-playground-test-guards`, each stopping the build
+   with its message (`:162-187`). A script, not a Rust test: the module
+   exists only in the Playground job.
+7. **The Chromium test,** `tests/browser/playground.mjs <page>
+   <modules>`, on the real page, served as `counter.mjs` serves its
+   `dist/`: the ready time and hello world's first compile, read from
+   the status line, printed, failing at 2,000 ms (`:158-164`); Tab's
+   four spaces; each console example's pane; type_error's diagnostics
+   and closing line (`:171-181`); the counter clicked to `Count: 2` in
+   its frame, whose origin is `"null"` (`:182-192`); the 84 depth cases
+   through the editor, in the worker, failing on any throw at 128
+   (`:194-219`); 10,000 `if`s showing the too-long message, then hello
+   world by the keys (`:221-226`); a loop stopped by Stop, then by the
+   10 s limit, its worker gone each time and the page answering
+   throughout, and a `write` the page's own window posts while the loop
+   runs kept out of the pane, only the frame's messages counting
+   (`:228-274`); a `std/dom` `fetch` to the test's server failing, the
+   server seeing no request (`:276-281`); a program printing
+   `<b>bold</b> &amp; <i>`, shown as text, no element made
+   (`:283-286`); every request one of the page's files, none to another
+   host, no console error (`:288-293`); and the page served again with
+   bytes that are not a module for its compiler, its status line saying
+   the compiler could not be loaded (the worker's `load-error`), Run
+   off (`:296-303`).
+
+**The mutants,** each once, each restored:
+
+| Mutant | Caught by |
+|---|---|
+| no `@test` strip in the copy | the unit test and the equality test |
+| the hook ignoring `fd` | `print_takes_every_write_whole_and_in_order` |
+| the hook's null check broken | `without_print_node_app_js_prints_as_before` |
+| `build.rs` without its argument | the Node test: a fresh instance of 2,359,296 bytes |
+| the classification reversed | the Node test and the Chromium test |
+| `allow-same-origin` added | the Chromium test: the frame's origin is not `"null"` |
+| `connect-src 'none'` removed alone | none: the frame's `default-src 'none'` still refuses the `fetch` (§15) |
+| `connect-src *` in its place | the Chromium test: the server saw the program's request |
+| no time limit | the Chromium test |
+| `register_std` naming std's files otherwise | the equality test's seventh (added) |
+| a panic's throw classified too-long | the Node test's checks of `tooLong` (added) |
+| no fresh instance after a throw | the Node test: the memory after the overflow (added) |
+| `build.mjs`'s limit ten times higher | the Node test's oversized build (added) |
+| output by `innerHTML` | the Chromium test's program printing HTML (added) |
+| `app.wasm`'s buffer freed before the next compile | the Node test's check of the ABI (added) |
+| `build.mjs`'s runner guard, either pattern, or its placeholder check, dropped | the Node test's guards (added) |
+| the worker's `load-error` never posted | the Chromium test's page without its compiler (added) |
+| the page taking any window's messages | the Chromium test's `write` from another window (added) |
+
+**The plan's mutants** (its decision 27): 43 at the last commit, each
+one text replaced once in one file, run alone against the tests it
+should trip. 39 are caught, each by exactly those tests; 4 are
+accepted: `keep_the_entry_main` not called (no std module defines a
+`main` and a loose program imports no file, so nothing is renamed:
+equivalent here); `build.rs`'s argument on every target (Linux's linker
+takes `-z stack-size`, macOS's would refuse it: CI's to see);
+`connect-src 'none'` removed (the frame's `default-src 'none'` still
+refuses `fetch`, §15); the 30 s compile limit (a test would need a
+compile past 30 s; serving `page.js` with a lower limit, as the
+Chromium test serves a broken module, could hold it, and is not done).
+CI's YAML is held by a check of the workflow's shape and by the runs.
+
+**Untested,** each named: the 30 s compile limit, checked once on a
+copy of the page with the limit at 400 ms and 20,000 functions (the
+message, the worker replaced and ready, hello world after it); Stop
+during a compile, which on that copy said "Stopped.", in neither test;
+a real panic, its message read through `panic_info` after the trap and
+shown as an internal error (no program is known to make the compiler
+panic; `tooLong` is tested on made errors); a program's own error at
+run time (the runner's `error` message, "The program could not run."),
+and the runner's worker failing to start; the worker failing to start,
+and the page failing to start; `build.mjs`'s usage check, its check
+that each line of `examples.txt` has four fields, and its making the
+runner's CRLF line ends LF (a Windows checkout's; the job runs on
+Linux); the worker's check of the module's HTTP status (the test's
+broken module is served with 200); the page's check that a message is
+an object, its ignoring a replaced worker's messages, and the runner's
+check that the message it takes is the page's; the page's own policy
+made looser (`index.html`: the tests run under it, and none tries what
+it refuses); `build.mjs --wasm-opt` and `build.rs` on macOS and
+Windows, which run in CI only.
+
+### 10. CI (B2, B3)
+
+**The Playground job** (`.github/workflows/ci.yml:358-411`), `name:
+Playground`, on `ubuntu-24.04`, the Browser job's image, which
+Playwright 1.56.1 needs:
+1. `actions/checkout@v4`; `dtolnay/rust-toolchain@stable` with
+   `targets: wasm32-unknown-unknown` and `components: clippy`, the
+   target from the action's input, not `rust-toolchain.toml`, which
+   every local rustup would follow; `Swatinem/rust-cache@v2`; Node 22.
+2. `cargo build --locked -p nova-playground --profile playground
+   --target wasm32-unknown-unknown`.
+3. `cargo clippy --locked -p nova-playground --target
+   wasm32-unknown-unknown -- -D warnings`: the Clippy job's hosts never
+   compile `abi.rs`. Neither command takes `--all-targets`, which would
+   build `nova-driver` and the native runtime for wasm32.
+4. `npm install --no-save --prefix "$RUNNER_TEMP/pw" playwright@1.56.1
+   binaryen@132.0.0`, then Chromium, as the Browser job installs them.
+5. The page (`id: page`), binaryen on `PATH` for this step alone:
+   `wasm-opt --version`, then `build.mjs` with `--wasm-opt` into
+   `$RUNNER_TEMP/playground`.
+6. `node tests/playground/node.mjs "$RUNNER_TEMP/playground"`.
+7. `node tests/browser/playground.mjs "$RUNNER_TEMP/playground"
+   "$RUNNER_TEMP/pw"`.
+8. `actions/upload-artifact@v4`, `name: playground`, the built page,
+   when the page built and the run was not cancelled (B11): for anyone
+   to try with a static server; no release carries it, and `release.yml`
+   is unchanged.
+
+**The MSRV job:** `targets: wasm32-unknown-unknown` on
+`dtolnay/rust-toolchain@1.78` (`:484-487`), and after the workspace's
+check `cargo check --locked -p nova-playground --target
+wasm32-unknown-unknown` under the same `RUSTFLAGS: -D warnings`
+(`:528-534`), the only place 1.78 sees the wasm32 code. 1.78 emits an
+MVP module where stable enables six features; the page ships stable's
+build, and 1.78 only checks.
+
+**CI has 20 jobs.** Test, Selfhost, Clippy, Installed nova and Packaged
+nova build the new member for their host; the Test job runs its host
+tests on three systems; the package gate still packages 20 crates. The
+Release workflow runs on the pull request, as `Cargo.toml` and
+`Cargo.lock` change; none of its jobs builds the crate.
+
+### 11. The figures of parts 1 and 2
+
+One machine, 2026-11-28: Rust 1.97, Node 22.23.4, Chromium
+153.0.8010.12, Playwright 1.63's headless shell; the module as cargo
+writes it, without `wasm-opt` (no binaryen locally); first compiles on a
+fresh instance, medians of five.
+
+| Measure | Figure |
+|---|---|
+| Size, raw / zlib level 9 (after R1) | 2,106,835 / 665,462 bytes |
+| The wasm32 build | 18.9 s cold, 17.6 s after R1's change; 1.7 s after a change to `nova-codegen-wasm` |
+| The compiler ready after navigation, 5 loads | 57.8 to 95.4 ms, median 65.6 |
+| Hello world's first compile in Chromium's worker, 5 loads | 124.9 to 156.0 ms, median 131.7 |
+| Hello world's first compile: Node / Chromium's main thread | 92.3 / 150.0 ms |
+| The eight examples, later compiles: Node / Chromium's worker | 46.8 to 55.2 / 34.9 to 47.6 ms |
+| Memory: fresh / after the first compile | 5,505,024 bytes / 13,303,808 to 14,090,240 bytes |
+| Depth 128, 42 kinds: Node, Chromium's worker and main thread | no throw in any |
+| V8's stack depth 128 needs, Node | 300 to 350 KB of 984 KB |
+| A long body, Chromium's worker | 2,000 `if`s compile, 2,149 overflow; 997 `while` loops compile, 1,074 overflow |
+| A long body, Chromium's main thread | 3,822 and 4,107; 1,954 and 2,105 |
+| A long body, Node | 4,743 and 5,097; 1,682 and 1,813 |
+| The Node test / the Chromium test (98 Runs) | 3.9 to 4.0 s / 26.0 to 26.8 s |
+
+The spike's worker limits were 1,500 and 2,000 `if`s, 600 and 800
+loops, at `z` with LTO, whose frames need more of V8's stack (§4). Each
+pair is the largest count seen to compile and the smallest seen to
+overflow in a narrowing search. A worker's JS stack is
+about half the main thread's (6,380 against 13,879 frames of plain JS
+recursion). **Verification:** the full suite, Node required, 2,851
+passed, 1 failed (the IPv6 test, no IPv6 on this machine), 10 ignored:
+5.6b's 2,837 and 14 new (6 unit, 2 hook, 6 equality); `selfhost.rs` 71
+passed, 3 ignored; `cargo fmt`, both of CI's clippy commands and the
+wasm32 clippy clean; 1.78's `cargo check --locked --workspace` with `-D
+warnings` clean, the crate checked for the host. The diff outside the
+spec: 29 files, 2,609 lines added and 6 removed, of them 1,184 lines
+of tests (`lib.rs`'s unit-test module, 77 lines, among them; with §9's
+ten later checks) and 154 of CSS.
+
+### 12. CI's figures
+
+The prototype went, on the user's word (R4), to a draft pull request,
+#154, measurement only, closed unmerged. Its CI run 46121925044 passed
+all 20 jobs, 12m15s of wall time; its Release run 46121924978 passed,
+Publish skipped. Stable was rustc 1.100.1 (#153's run 45954286014 had
+1.100.0), and with the new `Cargo.lock` no cache was restored but
+MSRV's: the run was cold. The base, `main` at `9142d541`, passed its 19
+jobs in run 45958198922. #154 ran the prototype before its records and
+before the mutants' five checks of §9, and so before the five after
+them: CI has not yet run ADR 0063 and the notes, `type_error.txt` with
+its closing line and the three tests' comparisons with it, the equality
+test's seventh case, the Node test's checks of the classification, of a
+fresh instance, of `build.mjs`'s limit and guards and of the ABI's
+buffers, or the Chromium test's program printing HTML, its `write`
+from another window and its page without the compiler. The pull
+request's own run is the first to run them.
+
+**Against ADR 0062's limits,** in the Playground job (Chromium
+141.0.7390.37, Playwright 1.56.1's headless shell; Node 22.23.5):
+
+| Measure | #154 | ADR 0062's limit | The spike's |
+|---|---|---|---|
+| Size: raw / after `wasm-opt` / gzipped | 2,104,192 / 1,928,580 / **657,316** bytes, 13.1% of the limit | under 5 MB gzipped | 1,534,479 / — / 519,967 (`z`, LTO) |
+| Hello world's first compile in Chromium's worker | **82.2 ms** | under 2 s | 126 ms (`z`, LTO) |
+| The compiler ready after navigation | 70 ms | | 60 ms |
+| Depth 128 in the worker | **84 cases, no throw**: 15 typed kinds ran right at 128, nested `fn` items E0900, all P0002 at 129 | survived | survived |
+
+**And:**
+- **Stop and the limit:** the loop stopped by Stop, then by the limit
+  after 10,030 ms, the page answering within 3 ms; 98 Runs, 8 requests,
+  all for the page's files; the test 25.9 s.
+- **The Node test:** loaded in 4.8 ms, fresh memory 5,505,024 bytes;
+  compiles: hello 83.6 ms, the others 32.6 to 42.7 ms; 10,000 `if`s too
+  long in 116.2 ms, then hello; 10,000 `while` loops at the locals
+  limit; 2.4 s in all.
+- **The Playground job: 2m14s,** 14th of the 20 and off the critical
+  path (Test on Windows, 12m12s): the toolchain 12 s, the build 10.43 s,
+  wasm32 clippy 6.64 s, Playwright, Chromium and binaryen 41 s, the page
+  with `wasm-opt` 13 s, the Node test 2.45 s, the Chromium test 26 s,
+  the artifact 2 s (`playground`, 686,416 bytes, 8 files).
+- **MSRV (1.78): 54 s** (#153: 49 s): the workspace's check 28.56 s, 24
+  crates; **1.78 checks `nova-playground` for wasm32 under `-D warnings`
+  in 9.59 s,** with no warning.
+- **Test:** 2852/0/10, 2852/0/9 and 2829/0/9 on Linux, macOS and
+  Windows, 14 more each than #153's (6 unit, 2 hook, 6 equality) and
+  115 result lines (+4); the other 111 equal #153's;
+  `release_manifests.rs` 8, its test renamed; the advisory `--ignored`
+  step as #153's.
+- **Selfhost:** 71/0/3, 69/0/3 and 65/0/3, as #153's; `selfhost.rs`
+  finished in 83.04, 72.14 and 79.28 s against lines of 80, 100 and 110
+  s (#153's 57.68, 60.47 and 88.90): Linux over by 3.04 s (§14). The
+  golden step's 2 passed; the bootstrap step 38.07 s (line 75 s), S1 ==
+  S2 == S3, 9,544,304 bytes each (§14).
+- **Packaged nova:** 20 crates on three systems, the gate passed;
+  `nova-codegen-wasm`'s crate 195 bytes larger (Windows 178). Clippy on
+  three hosts, Rustfmt, Installed nova, Browser (Lighthouse medians 95
+  or more) and the VS Code extension: green, as #153's.
+- **Release:** four builds, the VS Code extension, std's site and
+  Prepare passed; none compiles `nova-playground`.
+- **The pull request** differs from #154 by `type_error.txt` and §9's
+  ten later checks: one more host test on each system, one more Run in
+  the Chromium test, its page without the compiler and its `write` from
+  another window.
+
+### 13. Known limits
+
+- **A looping `std/dom` program freezes the tab in the headless shell**
+  (R3). A program that draws runs on its frame's thread, and the
+  headless shell that Playwright's `chromium.launch()` gives, which CI's
+  test uses too, ran a sandboxed `srcdoc` frame on the page's thread
+  (Chromium 153, locally), so a `std/dom` program that never yields
+  stops the page before Stop or the limit can act. Full Chromium runs
+  the frame in another process: the page answered in 1 ms during a spin,
+  and the frame was removed in 9 ms. Accepted and recorded by the user's
+  ruling, with no test of it. Console programs run in the frame's
+  worker, so Stop and the limit stop a loop in either.
+- **A long body:** in the worker 2,000 `if`s in a row and 997 `while`
+  loops compile locally, more on the main thread, all natively; past
+  them the page says so (§7).
+- **The worker's headroom:** depth 128 needs 300 to 350 KB of V8's
+  stack, and a worker has about half the main thread's; all 84 depth
+  cases survived in CI's worker. Unmeasured: other browsers, phones,
+  slow machines, a real network, the history router inside
+  `about:srcdoc`.
+- **A program waiting on JS** past 10 s, `init` not resolved, is
+  stopped; none of the fixed list does it.
+
+### 14. Found outside 6.1
+
+- **MSRV's cache under cargo 1.78** (R6). In #154's MSRV job, the
+  post-job step of `Swatinem/rust-cache@v2` ran `cargo metadata
+  --all-features`, which cargo 1.78 cannot finish: `assert_cmd` 2.2.1's
+  manifest needs `edition2024`. It logged the error and saved a
+  1,682-byte cache under the new key, so later MSRV runs on that key
+  start cold; the job passed. `assert_cmd` 2.2.1 is in `main`'s
+  `Cargo.lock` at `9142d541`: the changed lock made a new key and the
+  step tried a save, where on #153 it found the cache up to date.
+  Recorded and not fixed in 6.1, by the user's ruling.
+- **Linux `selfhost.rs` over its line** (R5): 83.04 s on #154 against
+  80 s (macOS 72.14 against 100, Windows 79.28 against 110). 6.1 changes
+  neither `selfhost/` nor the native path, and the run was cold. The
+  user's ruling: the runner's; if the pull request is over a line again,
+  the user is asked with the merge question.
+- **The bootstrap's S1 and runtime directory moved:** S1 == S2 == S3 is
+  9,544,304 bytes (#153's 9,539,848, 4,456 more), and the runtime's
+  directory `0.5.0-150687bb` (#153's `0.5.0-4f8a6f1b`), while N's `.ll`
+  is the same 12,760,111 bytes. 6.1 changes neither `nova-runtime` nor
+  `selfhost/`; CI's stable, rustc 1.100.1, building the runtime library
+  S1 links is the likely cause, not proven.
+
+### 15. Departures from the spec, and decisions it does not settle
+
+**From the spec,** each recorded where it falls and in the spec's dated
+amendment:
+- **No LTO** (§4; spec §3.4, B4): Cargo ignores `lto` for a crate whose
+  types include `rlib`; R1.
+- **A classic worker for console programs** (§6; spec §3.6): Chromium
+  starts no module worker from a `blob:` URL in an opaque origin; R2.
+- **The `connect-src 'none'` mutant cannot be caught** (§9; spec §5)
+  while the frame's `default-src 'none'` stays, which refuses `fetch`
+  as well; `connect-src *` is the mutant caught.
+- **The figures** differ from the spec's estimates: 657,316 bytes
+  gzipped after `wasm-opt`, not the spike's 519,967 with LTO; the
+  Playground job 2m14s, not 5 to 8 minutes; MSRV 5 s longer, not a
+  minute; the long-body limits above the spike's; the copy about 145
+  lines of code, not about 60; 2,530 lines added, not 1,200 to 1,700.
+
+**Decisions the spec does not settle,** each with its cost if wrong
+(all cheap):
+- `type_error.txt` holds `nova run`'s standard error whole; the page
+  writes its closing line as "could not compile due to 1 previous
+  error", without `Error: `, and the tests compare the diagnostics with
+  the file less that line (one file, three assertions).
+- A `Limit` counts as one error, so the page closes it with "could not
+  compile due to 1 previous error", which `nova` does not print (one
+  line).
+- `build.mjs` writes the runner's hash into the page's policy; the page
+  always needs the build.
+- The 10 s limit runs from the frame's creation, after the compile, not
+  from the click (one line).
+- `examples.json` carries the expected texts, which the tests read:
+  about 3.5 KB more shipped.
+- Neither policy allows inline styles, so a `std/dom` program's `style`
+  attribute does nothing (one directive in each policy).
+- The Chromium test sets the editor's value, as a paste would, where
+  Playwright's `fill` passed 30 s on 10,000 lines.
+- The status line's data attributes are the tests' interface; invalid
+  UTF-8 is replaced in the ABI; `examples.txt`'s paths are from the
+  root, `-` for the counter, the labels the prototype's; `build.rs` has
+  no `rerun-if-changed`; the equality test reads files with `\r\n` as
+  `\n`, for Windows checkouts.
+
+### 16. The rule
+
+From 6.1 the steps of `nova-driver`'s front end that §1's table lists
+exist twice: in the driver and in `nova-playground`'s copy, each copy
+naming its original. A change to one of them (the lex and parse
+diagnostics, the `@test` strip, std's registration, resolving and
+checking, the entry's `main` and `std/rt`'s functions, MIR's options,
+the backend's and the shim's calls) changes the copy in the same pull
+request; the equality test holds them equal on the fixed list and its
+inline cases. The front-end crates and `nova-codegen-wasm` use nothing
+the browser lacks (a thread, a file, a process) without a wasm32 path,
+as codegen's `cfg!` gives one; the Playground job and the MSRV job's
+wasm32 check hold them. The shim's `write` gives `print` every write
+when it is set.
+
+## Consequences
+
+- **The master spec's Phase 6 item 5 is built:** a page that compiles
+  Nova in the browser with S0's own front end and WASM backend, within
+  ADR 0062's limits in CI (§12). It is a CI artifact until 6.8 deploys
+  it with the site, built from the release's commit, under `/nova/`; no
+  release carries it.
+- **Every `app.js` takes `print`;** without it nothing a program prints
+  changes.
+- **CI has 20 jobs:** the Playground job, about two minutes, runs beside
+  the others; MSRV checks the crate for wasm32 on 1.78.
+- **The front end's copy** is held by its test and §16's rule.
+- **6.6's threat model takes up the frame:** a `std/dom` program can run
+  JS through `dom_set_property` and navigate its own frame; the opaque
+  origin, `connect-src 'none'`, no `allow-same-origin`, no popups or top
+  navigation keep the site's origin and the network out of reach. 6.6's
+  `unsafe` inventory reads `abi.rs`.
+- **The iterative structurer stays on the backlog;** a long body is
+  caught and named (§7).
+- **R6's cache step is to fix later; R5's line is watched** in the pull
+  request.
+
+## References
+
+- Spec: `docs/superpowers/specs/2026-11-28-phase-6-1-the-playground-design.md`,
+  and its plan, `docs/superpowers/plans/2026-11-28-phase-6-1-the-playground.md`
+- `docs/phase-6-plan.md` §1's gate item 5 and §4's 6.1
+- ADRs 0039 (the WASM backend and its shim), 0040 (the event loop),
+  0041 (`std/dom`), 0052 (the depth limit) and 0062 (Phase 6's scope,
+  decision 3)
+- `crates/nova-playground/`; `crates/nova-codegen-wasm/src/lib.rs:199-203`;
+  `crates/nova-codegen-wasm/src/shim/core.js:34-43` and
+  `shim/run.js:116-119`; `Cargo.toml:138-151`
+- `tools/playground/`; `tests/playground/`;
+  `tests/browser/playground.mjs`; `.github/workflows/ci.yml`'s
+  Playground and MSRV jobs
diff --git a/docs/phase-6-plan.md b/docs/phase-6-plan.md
index ab378414..8996c2be 100644
--- a/docs/phase-6-plan.md
+++ b/docs/phase-6-plan.md
@@ -460,6 +460,28 @@ This plan's `path:line`s stay `4fe11d55`'s.
   (recommended: none that run on open); the editor (a textarea, or a
   library, asked); the MSRV job and `wasm32`; a release asset or not.
 
+**Amended 2026-11-28 (6.1, branch `claude/loving-archimedes-frtf5q-61`,
+ADR 0063; spec
+`docs/superpowers/specs/2026-11-28-phase-6-1-the-playground-design.md`):**
+the playground is built. The entry is a new unpublished crate,
+`nova-playground`: S0's front end, its steps copied from `nova-driver`
+and held to it by a test, and the WASM backend, built for
+`wasm32-unknown-unknown` behind a C ABI; codegen compiles on the
+caller's thread on wasm32, with 4 MiB of shadow stack; the shim's
+`init` takes a print hook. The page, in `tools/playground/`, runs the
+compiler in a worker and each program in a sandboxed frame, with a 10 s
+limit and Stop; a Playground job builds and tests it, and the MSRV job
+checks the crate for wasm32 on 1.78. In CI, on the draft pull request
+#154 (run 46121925044, 20 jobs green): 657,316 bytes gzipped after
+`wasm-opt`; hello world's first compile 82.2 ms in Chromium; every
+depth case at 128 survived in the worker; the Playground job 2m14s. A
+long body's overflow is caught and named on the page. The page is a CI
+artifact until 6.8 deploys it. By the user's rulings of 2026-11-28 it is
+built without LTO, which Cargo does not apply beside an `rlib`, and
+console programs run in a classic worker; about 2,500 lines with tests,
+above this entry's 800 to 1,500. This plan's `path:line`s stay
+`4fe11d55`'s.
+
 ### 6.2 — The stability policy, the RFC process, the MSRV policy and `SECURITY.md`
 - **Goal:** what `1.0.0` promises, and how it changes, written first.
 - **Deliverables:** `docs/stability.md` (name per spec: coverage,
diff --git a/nova-spec/00-MASTER-SPEC.md b/nova-spec/00-MASTER-SPEC.md
index 74608f99..be84af09 100644
--- a/nova-spec/00-MASTER-SPEC.md
+++ b/nova-spec/00-MASTER-SPEC.md
@@ -955,6 +955,17 @@ WASM, which ADRs 0048 and 0061 mapped here, is on the backlog. Item 4's
 site is on GitHub Pages until there is a domain. The phase's release is
 `1.0.0`, in place of the `v0.6.0` that §7 would give it.
 
+**Amended 2026-11-28 (branch `claude/loving-archimedes-frtf5q-61`, ADR
+0063):** item 5 is built
+(`docs/superpowers/specs/2026-11-28-phase-6-1-the-playground-design.md`):
+the playground compiles Nova in the browser with the Rust `nova`'s own
+front end and WASM backend, built for WebAssembly as the unpublished
+crate `nova-playground`, the compiler in a worker and each program in a
+sandboxed frame, with no network. In CI its compiler is 657,316 bytes
+gzipped and compiles hello world in 82.2 ms in Chromium, and every depth
+case at 128 survives, within ADR 0062's limits. The page is a CI
+artifact until item 4's site carries it.
+
 ---
 
 ## 4. Files in This Spec Bundle
diff --git a/nova-spec/14-CODEGEN.md b/nova-spec/14-CODEGEN.md
index 7347a6cc..f17a5a37 100644
--- a/nova-spec/14-CODEGEN.md
+++ b/nova-spec/14-CODEGEN.md
@@ -363,6 +363,17 @@ token `nova_wake`, and either exports `nova_turn` and `nova_gc_switches`
 (`docs/superpowers/specs/2026-10-16-phase-4-2-std-dom-and-the-shim-design.md`
 §3.1, §5, §7; ADR 0041).
 
+**Amended 2026-11-28 (branch `claude/loving-archimedes-frtf5q-61`, ADR
+0063):** built for `wasm32-unknown-unknown`, as the playground builds
+the backend, `compile_module` compiles on the caller's thread, whose
+stack the playground's build sets; natively it still compiles on its
+256 MB thread. The shim's `init` takes `print(fd, text)`, which gets
+every write to standard output (1) and error (2), whole and in order,
+in place of Node's streams or the console; without it the output goes
+where it went
+(`docs/superpowers/specs/2026-11-28-phase-6-1-the-playground-design.md`
+§3.2, §3.5).
+
 ---
 
 ## 9. Debugging
````

- [ ] **Step 3: The day.** `bash "$P/exec61/redate.sh" "$(date -u +%F)"`.
  Expected: five `redate:` lines, each place holding the day; `redate:
  history in docs/adr/0063-the-playground.md: 2026-11-26 1, 2026-11-28 3`
  and `in docs/phase-6-plan.md: 2026-11-28 1`; `redate: ok`. On 2026-11-28
  it changes nothing; on another day `git diff --stat` shows five lines in
  five files (the replay tried 2026-11-30 and back).
- [ ] **Step 4: The checks.** Run, before the commit:

  ```sh
  python3 "$P/exec61/cites63.py" | tail -1
  python3 "$P/exec61/recchk63.py" "$P/exec61/msg-61-t5.txt" | tail -2
  bash "$P/exec61/redate.sh" --check "$(date -u +%F)" | tail -1
  bash .github/scripts/release-notes.sh Unreleased CHANGELOG.md | head -3; echo "exit ${PIPESTATUS[0]}"
  git show b1c39383:CHANGELOG.md > "$P/exec61/tmp/cl-base.md"
  diff <(bash .github/scripts/release-notes.sh 0.5.0 "$P/exec61/tmp/cl-base.md") <(bash .github/scripts/release-notes.sh 0.5.0 CHANGELOG.md) && echo "0.5.0 unchanged"
  cargo fmt --all -- --check
  ```

  Expected: `cites: ok 113`; `recchk: … files ['CHANGELOG.md', 'agent.md',
  'docs/adr/0063-the-playground.md', 'docs/phase-6-plan.md',
  'nova-spec/00-MASTER-SPEC.md', 'nova-spec/14-CODEGEN.md']` and `recchk:
  ok` (the replay, with this command and the message, before the commit:
  `910 lines read, 9 hex words, 5 branch names (the records'), 2 names
  built`; the untracked ADR is read whole, with the empty string after
  its last newline, so after the commit, with `BASE63` Task 4's commit,
  the same files give 909); `redate: ok`; the Unreleased notes start with 6.0's
  note, 30 lines with `### Added` and the two bullets, exit 0; `0.5.0
  unchanged` (627 lines); fmt prints nothing.
- [ ] **Step 5: Commit** (one `A`, five `M`), with
  `"$P/exec61/msg-61-t5.txt"`; then `rm -rf "$P/exec61/target-1100"`.

### Task 6: Verification, the comparisons, the mutants, the review, the PR, and the merge

**Files:** none in the repository but the review's fixes (Step 10).
Everything else under `$P/exec61/`.

- [ ] **Step 1: The scripts.** `mutants.py` (the 43 mutants, decision 27)
  and `mutrun.py`, which runs them; then the comparisons' five scripts
  (decision 31), each run from the repository's root after the build:

```sh
cat > "$P/exec61/mutants.py" <<'NOVA_61_EOF'
"""The 6.1 mutants: (id, what, file, old, new, kind, expect).

kind: host  - the crate's 23 host tests (unit 6, equality 7, hook 2, manifests 8)
      hook  - print_hook.rs's two tests
      wasm  - PGW, build.mjs (no wasm-opt) into mut/page-ID, node.mjs
      list  - the equality test's seven, then build.mjs and node.mjs
      bhost - cargo build --workspace, then the equality test (host link)
      pnode - build.mjs from the tip's module, node.mjs
      pchr  - build.mjs from the tip's module, the Chromium test
      pboth - build.mjs from the tip's module, node.mjs and the Chromium test
expect: for host kinds, the exact set of failing tests; for JS kinds, a dict
{test: substring of its first failure, or None (passes)}; "SURVIVES" means
the mutant is expected to pass every test run (accepted with a reason).
"""
LIB = "crates/nova-playground/src/lib.rs"
ABI = "crates/nova-playground/src/abi.rs"
BRS = "crates/nova-playground/build.rs"
CW = "crates/nova-codegen-wasm/src/lib.rs"
CORE = "crates/nova-codegen-wasm/src/shim/core.js"
RUNJS = "crates/nova-codegen-wasm/src/shim/run.js"
PGT = "crates/nova-playground/Cargo.toml"
EXT = "tools/playground/examples.txt"
BUILD = "tools/playground/build.mjs"
COMP = "tools/playground/compiler.js"
PAGE = "tools/playground/page.js"

UNIT = ["hello_world_compiles_to_a_module_and_its_shim", "a_type_error_fails_with_one_error_in_main_nova",
        "warnings_travel_with_a_success", "a_test_function_is_dropped", "the_counter_draws", "an_empty_source_fails"]
EQ = ["the_fixed_list_holds_eight_examples_each_path_there", "every_example_is_compiled_as_nova_compiles_it",
      "a_test_function_is_dropped_as_nova_drops_it", "a_missing_module_fails_as_nova_fails",
      "a_lex_error_fails_as_nova_fails", "a_parse_error_fails_as_nova_fails",
      "a_diagnostic_in_std_names_its_file_as_nova_names_it"]
HOOK = ["print_takes_every_write_whole_and_in_order", "without_print_node_app_js_prints_as_before"]
MAN = ["exactly_the_four_crates_nova_does_not_need_are_unpublished", "every_member_has_the_workspace_version",
       "the_workspace_pins_each_published_crate_exactly",
       "every_dependency_between_members_is_an_exact_pin_on_the_workspace_version",
       "the_publish_list_is_the_published_crates_in_dependency_order",
       "every_published_crate_carries_a_readme_both_licences_and_its_links",
       "the_extension_has_the_workspace_version_and_its_name",
       "the_release_gate_passes_node_to_a_gate_sh_that_takes_it"]
S = "SURVIVES"

MUTANTS = [
    # codegen's thread
    ("X1", "codegen's cfg never true", CW,
     '    if cfg!(target_arch = "wasm32") {', '    if cfg!(target_arch = "wasm64") {',
     "wasm", {"node": "hello: internal"}),
    # the copy
    ("C1", "the @test strip keeps @test functions", LIB,
     'any(|a| a.name.value == "test")', 'any(|a| a.name.value == "tests")',
     "host", {"tests::a_test_function_is_dropped", "a_test_function_is_dropped_as_nova_drops_it"}),
    ("C2", "register_std names std's files otherwise", LIB,
     'db.add(format!("<std/{short}>"), src)', 'db.add(format!("<{short}>"), src)',
     "host", {"a_diagnostic_in_std_names_its_file_as_nova_names_it"}),
    ("C3", "register_std leaves out std's first module", LIB,
     "        .iter()\n        .map(|&(name, src)| {", "        .iter()\n        .skip(1)\n        .map(|&(name, src)| {",
     "host", {'a_diagnostic_in_std_names_its_file_as_nova_names_it', 'a_test_function_is_dropped_as_nova_drops_it', 'every_example_is_compiled_as_nova_compiles_it', 'print_takes_every_write_whole_and_in_order', 'tests::a_test_function_is_dropped', 'tests::a_type_error_fails_with_one_error_in_main_nova', 'tests::an_empty_source_fails', 'tests::hello_world_compiles_to_a_module_and_its_shim', 'tests::the_counter_draws', 'tests::warnings_travel_with_a_success', 'without_print_node_app_js_prints_as_before'}),
    ("C4", "keep_the_entry_main renames the entry's main", LIB,
     "if definitions.module_of(*item_index) != ModuleId(0) {", "if definitions.module_of(*item_index) == ModuleId(0) {",
     "host", {'a_test_function_is_dropped_as_nova_drops_it', 'every_example_is_compiled_as_nova_compiles_it', 'print_takes_every_write_whole_and_in_order', 'tests::a_test_function_is_dropped', 'tests::hello_world_compiles_to_a_module_and_its_shim', 'tests::the_counter_draws', 'tests::warnings_travel_with_a_success', 'without_print_node_app_js_prints_as_before'}),
    ("C5", "keep_the_entry_main not called", LIB,
     "    keep_the_entry_main(&mut module, &resolved.definitions);\n", "",
     "host", S),
    ("C6", "the file is not named main.nova", LIB,
     'pub const FILE_NAME: &str = "main.nova";', 'pub const FILE_NAME: &str = "main.nv";',
     "host", {'every_example_is_compiled_as_nova_compiles_it', 'tests::a_type_error_fails_with_one_error_in_main_nova', 'tests::warnings_travel_with_a_success'}),
    ("C7", "each error counted twice", LIB,
     "            .count();\n        self.diagnostics.extend_from_slice(diagnostics);",
     "            .count() * 2;\n        self.diagnostics.extend_from_slice(diagnostics);",
     "host", {'a_lex_error_fails_as_nova_fails', 'a_missing_module_fails_as_nova_fails', 'a_parse_error_fails_as_nova_fails', 'every_example_is_compiled_as_nova_compiles_it', 'tests::a_type_error_fails_with_one_error_in_main_nova', 'tests::an_empty_source_fails', 'a_diagnostic_in_std_names_its_file_as_nova_names_it'}),
    ("C8", "a limit counts no error", LIB,
     "                text: shown.text() + &report(e.chain()),\n                errors: 1,",
     "                text: shown.text() + &report(e.chain()),\n                errors: 0,",
     "wasm", {"node": "10,000 whiles' error count"}),
    # page's rule
    ("D1", "page: not the dom_ prefix", LIB,
     'e.symbol.starts_with("dom_")', 'e.symbol.starts_with("dom__")',
     "host", {'every_example_is_compiled_as_nova_compiles_it', 'tests::the_counter_draws'}),
    ("D2", "page: std/rt's host_ externs counted", LIB,
     'e.abi == ExternAbi::Js && e.symbol.starts_with("dom_")',
     'e.abi == ExternAbi::Js && (e.symbol.starts_with("dom_") || e.symbol.starts_with("host_"))',
     "host", {'every_example_is_compiled_as_nova_compiles_it'}),
    # the ABI
    ("A1", "the ABI: app.js's and the text's words swapped", ABI,
     "            word(js.as_ptr()),\n            length(js.len()),\n            word(text.as_ptr()),\n            length(text.len()),",
     "            word(text.as_ptr()),\n            length(text.len()),\n            word(js.as_ptr()),\n            length(js.len()),",
     "wasm", {"node": ""}),
    ("A2", "the ABI: a failure's status 2", ABI,
     "=> (1, Vec::new()", "=> (2, Vec::new()",
     "wasm", {"node": "type_error: internal"}),
    ("A3", "the ABI: app.wasm's buffer freed before the next compile", ABI,
     "        last.wasm = wasm;", "        drop(wasm);",
     "wasm", {"node": "app.wasm changed before the next compile"}),
    # build.rs
    ("B1", "build.rs: no stack argument", BRS,
     '        println!("cargo:rustc-link-arg-cdylib=-zstack-size=4194304");\n', "",
     "wasm", {"node": "not over 4 MiB"}),
    ("B2", "build.rs: the argument on every target", BRS,
     'if std::env::var("CARGO_CFG_TARGET_ARCH").as_deref() == Ok("wasm32") {',
     'if std::env::var("CARGO_CFG_TARGET_ARCH").is_ok() {',
     "bhost", S),
    ("B3", "build.rs: a 512 KiB stack in 8 MiB of memory (the depth cases)", BRS,
     '        println!("cargo:rustc-link-arg-cdylib=-zstack-size=4194304");\n',
     '        println!("cargo:rustc-link-arg-cdylib=-zstack-size=524288");\n'
     '        println!("cargo:rustc-link-arg-cdylib=--initial-memory=8388608");\n',
     "wasm", {"node": "at 128"}),
    # the print hook
    ("P1", "the hook ignores fd", CORE,
     "    print(fd, s);", "    print(1, s);",
     "hook", {"print_takes_every_write_whole_and_in_order"}),
    ("P2", "the hook after Node's streams", CORE,
     "  if (print !== null) {\n    print(fd, s);\n    return;\n  }\n  if (isNode) {\n    (fd === 1 ? process.stdout : process.stderr).write(s);\n    return;\n  }",
     "  if (isNode) {\n    (fd === 1 ? process.stdout : process.stderr).write(s);\n    return;\n  }\n  if (print !== null) {\n    print(fd, s);\n    return;\n  }",
     "hook", {"print_takes_every_write_whole_and_in_order"}),
    ("P3", "init: ?? null dropped", RUNJS,
     "  print = options.print ?? null;", "  print = options.print;",
     "hook", {"without_print_node_app_js_prints_as_before"}),
    ("P4", "the hook does not return", CORE,
     "    print(fd, s);\n    return;\n  }\n  if (isNode) {", "    print(fd, s);\n  }\n  if (isNode) {",
     "hook", {"print_takes_every_write_whole_and_in_order"}),
    ("P5", "the unchanged path: undefined, not null, means no hook", CORE,
     "  if (print !== null) {", "  if (print !== undefined) {",
     "hook", {"without_print_node_app_js_prints_as_before"}),
    # UNPUBLISHED
    ("U1", "the crate published", PGT,
     "publish = false", "publish = true",
     "host", {'every_published_crate_carries_a_readme_both_licences_and_its_links', 'exactly_the_four_crates_nova_does_not_need_are_unpublished', 'the_publish_list_is_the_published_crates_in_dependency_order', 'the_workspace_pins_each_published_crate_exactly'}),
    # the fixed list
    ("L1", "examples.txt: an entry missing", EXT,
     "iterator | ", "#iterator | ",
     "list", {"the_fixed_list_holds_eight_examples_each_path_there": "FAILED", "node": None}),
    ("L2", "examples.txt: a path wrong", EXT,
     "tests/runtime/traits.nova", "tests/runtime/trait.nova",
     "list", {"every_example_is_compiled_as_nova_compiles_it": "FAILED", "the_fixed_list_holds_eight_examples_each_path_there": "FAILED", "build.mjs": "exit != 0"}),
    # build.mjs
    ("J1", "build.mjs: the size limit ten times higher", BUILD,
     "if (gzipped >= LIMIT) {", "if (gzipped >= LIMIT * 10) {",
     "pnode", {"node": "build.mjs on 5,000,000 random bytes exits 0"}),
    ("J2", "build.mjs: examples.json's expected texts trimmed", BUILD,
     'readFileSync(join(root, expected), "utf8"),', 'readFileSync(join(root, expected), "utf8").trimEnd(),',
     "pnode", {"node": ""}),
    ("J3", "build.mjs: the runner's hash wrong", BUILD,
     'createHash("sha256").update(runner, "utf8")', 'createHash("sha256").update(`${runner} `, "utf8")',
     "pchr", {"chromium": ""}),
    ("J4", "build.mjs: a runner closing its script element let through", BUILD,
     "if (/<\\/script|<!--/i.test(runner)) throw", "if (/<!--/i.test(runner)) throw",
     "pnode", {"node": "build.mjs with a runner closing its script element exits 0"}),
    ("J5", "build.mjs: index.html's placeholder not checked", BUILD,
     '    if (text.split("sha256-RUNNER_HASH").length !== 2) throw new Error("index.html: no single sha256-RUNNER_HASH");\n', "",
     "pnode", {"node": "build.mjs with an index.html without its placeholder exits 0"}),
    ("J6", "build.mjs: a runner opening an HTML comment let through", BUILD,
     "if (/<\\/script|<!--/i.test(runner)) throw", "if (/<\\/script/i.test(runner)) throw",
     "pnode", {"node": "build.mjs with a runner opening an HTML comment exits 0"}),
    # compiler.js
    ("K1", "compiler.js: the classification reversed", COMP,
     'if (tooLong(error, panic)) return { kind: "too-long", ms };',
     'if (!tooLong(error, panic)) return { kind: "too-long", ms };',
     "pboth", {"node": "10,000 ifs", "chromium": "10,000 ifs"}),
    ("K2", "compiler.js: a panic as too-long", COMP,
     'if (panic !== "") return false;', 'if (panic !== "") return true;',
     "pboth", {"node": "a panic is internal", "chromium": None}),
    ("K3", "compiler.js: no fresh instance after a throw", COMP,
     "      await this.instantiate();\n      if (tooLong", "      if (tooLong",
     "pboth", {"node": "after the overflow, the instance is not a fresh one", "chromium": None}),
    # the page
    ("G1", "the frame allow-same-origin", PAGE,
     'frame.setAttribute("sandbox", "allow-scripts");', 'frame.setAttribute("sandbox", "allow-scripts allow-same-origin");',
     "pchr", {"chromium": "opaque"}),
    ("G2", "connect-src *", PAGE,
     "; connect-src 'none'`;", "; connect-src *`;",
     "pchr", {"chromium": "the server saw the program's request"}),
    ("G3", "connect-src 'none' removed", PAGE,
     "; connect-src 'none'`;", "`;",
     "pchr", S),
    ("G4", "no time limit", PAGE,
     "runTimer = setTimeout(() => stopProgram(MESSAGES.runLimit), RUN_LIMIT_MS);",
     "runTimer = setTimeout(() => {}, RUN_LIMIT_MS);",
     "pchr", {"chromium": "Timeout 15000ms exceeded"}),
    ("G5", "Stop leaves a running program", PAGE,
     "  } else if (frame !== null) {\n    stopProgram(MESSAGES.stopped);\n  }", "  } else if (frame !== null) {\n  }",
     "pchr", {"chromium": "Stop"}),
    ("G6", "output by innerHTML", PAGE,
     "  span.textContent = text;", "  span.innerHTML = text;",
     "pchr", {"chromium": "HTML as text"}),
    ("G7", "no compile limit", PAGE,
     "      replaceWorker();\n      note(MESSAGES.compileLimit);", "      note(MESSAGES.compileLimit);",
     "pchr", S),
    ("G8", "messages from any window", PAGE,
     "  if (frame === null || event.source !== frame.contentWindow) return;", "  if (frame === null) return;",
     "pchr", {"chromium": "another window's write reached the pane"}),
    # the worker
    ("W1", "worker.js: no load-error message", "tools/playground/worker.js",
     '  (error) => postMessage({ kind: "load-error", text: String(error) }),', "  () => {},",
     "pchr", {"chromium": "Timeout 10000ms exceeded"}),
]
NOVA_61_EOF
```

```sh
cat > "$P/exec61/mutrun.py" <<'NOVA_61_EOF'
#!/usr/bin/env python3
"""mutrun.py ID... : run 6.1's mutants at the tree's HEAD, one at a time.
Each mutant: its text replaced (exactly once) in one file, its kind's
commands run under `timeout`, the file restored by `git checkout --`, the
tree checked clean. Results appended to $P/exec61/mut/results.txt, logs in
$P/exec61/mut/ID.log. `base` as an ID runs every kind's commands on the
unmutated tree (the guard). Page kinds use mut/tip.wasm (copied once from
PGW's output by `prep`)."""
import os, re, shutil, subprocess, sys, time
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from mutants import MUTANTS, UNIT, EQ, HOOK, MAN, S

P = os.environ["P"]
MUT = os.environ.get("MUTDIR", f"{P}/exec61/mut")
REPO = os.getcwd()
WASM = "target/wasm32-unknown-unknown/playground/nova_playground.wasm"
NODE_MODULES = "/opt/node-tools"
os.makedirs(MUT, exist_ok=True)

def sh(cmd, log, limit):
    with open(log, "a") as f:
        f.write(f"$ {cmd}\n"); f.flush()
        t = time.time()
        r = subprocess.run(["bash", "-c", cmd], stdout=f, stderr=subprocess.STDOUT, timeout=limit)
        f.write(f"[exit {r.returncode}, {time.time() - t:.1f} s]\n")
    return r.returncode

def cargo_failed(log_text):
    if re.search(r"^error(\[E\d+\])?: ", log_text, re.M) and "test result:" not in log_text:
        return {"(build)"}
    return set(re.findall(r"^test (\S+) \.\.\. FAILED", log_text, re.M))

def host_cmd(names):
    return ("NOVA_REQUIRE_NODE=1 cargo test --locked --workspace --no-fail-fast --lib --test the_same_as_nova_driver "
            "--test print_hook --test release_manifests -- " + " ".join(names))

def js_first_failure(text):
    m = re.findall(r"^(?:AssertionError \[ERR_ASSERTION\]|Error|TypeError|RangeError|CompileError|SyntaxError|\S+: Timeout \d+ms exceeded)[^\n]*", text, re.M)
    return m[0] if m else ""

def run_js(which, page, log):
    if which == "node":
        cmd = f"node tests/playground/node.mjs {page}"
        limit = 120
    else:
        cmd = f"node tests/browser/playground.mjs {page} {NODE_MODULES}"
        limit = 180
    start = os.path.getsize(log) if os.path.exists(log) else 0
    rc = sh(cmd, log, limit)
    text = open(log).read()[start:]
    return rc, js_first_failure(text)

def build_page(page, wasm, log):
    shutil.rmtree(page, ignore_errors=True)
    return sh(f"node tools/playground/build.mjs {wasm} {page}", log, 60)

def run_kind(kind, mid, log):
    """Returns (failed: set or dict, note)."""
    page = f"{MUT}/page-{mid}"
    if kind == "host":
        rc = sh(host_cmd(UNIT + EQ + HOOK + MAN), log, 590)
        return cargo_failed(open(log).read())
    if kind == "hook":
        rc = sh("NOVA_REQUIRE_NODE=1 cargo test --locked --workspace --no-fail-fast --test print_hook", log, 590)
        return cargo_failed(open(log).read())
    if kind == "bhost":
        rc = sh("cargo build --locked --workspace", log, 590)
        if rc != 0:
            return {"(host build)"}
        sh("cargo test --locked --workspace --no-fail-fast --test the_same_as_nova_driver", log, 590)
        return cargo_failed(open(log).read())
    out = {}
    if kind == "list":
        sh("cargo test --locked --workspace --no-fail-fast --test the_same_as_nova_driver", log, 590)
        f = cargo_failed(open(log).read())
        for n in f:
            out[n] = "FAILED"
    if kind == "wasm":
        if sh("cargo build --locked -p nova-playground --profile playground --target wasm32-unknown-unknown", log, 590) != 0:
            return {"(PGW)"}
        wasm = WASM
    else:
        wasm = f"{MUT}/tip.wasm"
    if build_page(page, wasm, log) != 0:
        out["build.mjs"] = "exit != 0"
        return out
    tests = {"wasm": ["node"], "list": ["node"], "pnode": ["node"], "pchr": ["chromium"], "pboth": ["node", "chromium"]}[kind]
    for t in tests:
        rc, first = run_js(t, page, log)
        if rc != 0:
            out[t] = first or f"exit {rc}"
    return out

def clean():
    return subprocess.run(["git", "status", "--porcelain"], capture_output=True, text=True).stdout.strip() == ""

def main():
    ids = sys.argv[1:]
    table = {m[0]: m for m in MUTANTS}
    if ids == ["prep"]:
        log = f"{MUT}/prep.log"
        open(log, "w").close()
        assert sh("cargo build --locked -p nova-playground --profile playground --target wasm32-unknown-unknown", log, 590) == 0
        shutil.copyfile(WASM, f"{MUT}/tip.wasm")
        print("prep: ok", subprocess.run(["sha256sum", f"{MUT}/tip.wasm"], capture_output=True, text=True).stdout.split()[0][:16])
        return
    if ids == ["all"]:
        ids = list(table)
    res = open(f"{MUT}/results.txt", "a")
    for mid in ids:
        if not clean():
            sys.exit("the tree is not clean: stop")
        log = f"{MUT}/{mid}.log"
        open(log, "w").close()
        t = time.time()
        if mid.startswith("base-"):
            kind = mid[5:]
            failed = run_kind(kind, mid, log)
            verdict = "ok" if not failed else "BASE FAILS"
            line = f"{mid} {kind}: {verdict} {sorted(failed) if isinstance(failed, set) else failed} {time.time() - t:.0f}s"
        else:
            _, what, path, old, new, kind, expect = table[mid]
            text = open(path, encoding="utf-8").read()
            n = text.count(old)
            if n != 1:
                print(f"{mid}: old text occurs {n} times in {path}: stop"); sys.exit(1)
            open(path, "w", encoding="utf-8").write(text.replace(old, new))
            try:
                failed = run_kind(kind, mid, log)
            finally:
                subprocess.run(["git", "checkout", "--", path])
            if isinstance(failed, set):
                failed = {re.sub(r"^tests::", "tests::", f) for f in failed}
            caught = bool(failed)
            if expect == S:
                verdict = "survives, as expected (accepted)" if not caught else "CAUGHT (expected to survive)"
            elif expect is None:
                verdict = "caught" if caught else "SURVIVES"
            elif isinstance(expect, set):
                verdict = "caught, as expected" if failed == expect else "CAUGHT OTHERWISE" if caught else "SURVIVES"
            else:
                ok = caught and all((t in failed) == (sub is not None) and (sub is None or sub in failed[t]) for t, sub in expect.items())
                ok = ok and set(failed) <= set(expect)
                verdict = "caught, as expected" if ok else "CAUGHT OTHERWISE" if caught else "SURVIVES"
            shown = sorted(failed) if isinstance(failed, set) else failed
            line = f"{mid} [{kind}] {what}: {verdict}; failed: {shown}; {time.time() - t:.0f}s"
        print(line, flush=True)
        res.write(line + "\n"); res.flush()
        if not clean():
            sys.exit("the tree is not clean after the mutant: stop")

main()
NOVA_61_EOF
```

```sh
cat > "$P/exec61/wasmcmp.sh" <<'NOVA_61_EOF'
#!/bin/bash
# wasmcmp.sh: run from the repository's root, after the build, with $P exported.
# `nova build --target wasm` by main's `nova` ($P/nova-base-61/nova, Task 0)
# and by the tree's `target/debug/nova`, on every loose program of
# tests/wasm/ and tests/runtime/ and every package of examples/, each side
# into its own directory: both streams and the exit status must be the same
# (the output directory's name made `OUT`); where both built, app.wasm,
# index.html and package.json byte-identical, manifest.json but app.js's
# size, and app.js's
# difference the same lines for every program, the shim's print hook, its
# size the same number of bytes more. Prints each that differs, then the
# counts and the hook's lines once.
set -u
: "${P:?set P to the scratch directory}"
[ -f Cargo.toml ] && [ -x target/debug/nova ] || { echo "run from the repository's root, after the build"; exit 1; }
base="$P/nova-base-61/nova"; tree="$PWD/target/debug/nova"; repo=$PWD
W="${CMPDIR:-$P/exec61}/wasmcmp"; rm -rf "$W"; mkdir -p "$W"
n=0; built=0; both_failed=0; differ=0; ref=""; delta=""
one() {  # $1: label, $2: directory to run in, $3: file argument or empty
  local a b
  rm -rf "$W/a" "$W/b"
  a=$(cd "$2" && NOVA_HOME="$W/home-a" "$base" build --target wasm $3 -o "$W/a" 2>&1; echo "exit=$?")
  b=$(cd "$2" && NOVA_HOME="$W/home-b" "$tree" build --target wasm $3 -o "$W/b" 2>&1; echo "exit=$?")
  a=${a//$W\/a/OUT}; b=${b//$W\/b/OUT}
  n=$((n + 1))
  if [ "$a" != "$b" ]; then differ=$((differ + 1)); echo "differs: $1 (streams)"; return; fi
  [ -f "$W/a/app.wasm" ] || { both_failed=$((both_failed + 1)); return; }
  built=$((built + 1))
  for f in app.wasm index.html package.json; do
    cmp -s "$W/a/$f" "$W/b/$f" || { differ=$((differ + 1)); echo "differs: $1 ($f)"; return; }
  done
  local d s m
  d=$(diff "$W/a/app.js" "$W/b/app.js" | grep '^[<>]')
  s=$(( $(wc -c < "$W/b/app.js") - $(wc -c < "$W/a/app.js") ))
  # manifest.json lists each file's size: app.js's line alone may differ, by its size.
  m=$(diff <(sed "s/\"app.js\": $(wc -c < "$W/a/app.js"),/\"app.js\": SIZE,/" "$W/a/manifest.json") \
           <(sed "s/\"app.js\": $(wc -c < "$W/b/app.js"),/\"app.js\": SIZE,/" "$W/b/manifest.json"))
  [ -z "$m" ] || { differ=$((differ + 1)); echo "differs: $1 (manifest.json)"; return; }
  if [ -z "$ref" ]; then ref=$d; delta=$s; fi
  if [ "$d" != "$ref" ] || [ "$s" != "$delta" ]; then differ=$((differ + 1)); echo "differs: $1 (app.js: not the hook's lines)"; fi
}
for f in $(git ls-tree --name-only b1c39383 tests/wasm/ tests/runtime/ | grep '\.nova$'); do one "$f" "$repo" "$f"; done
for m in $(git ls-tree -r --name-only b1c39383 examples/ | grep '/nova.toml$'); do one "$(dirname "$m")/" "$repo/$(dirname "$m")" ""; done
echo "wasm: $n builds by both, $built built ($both_failed failed both ways, the same), $differ differ; app.wasm, index.html and package.json identical, manifest.json but app.js's size; app.js $delta bytes longer, the same $(printf '%s\n' "$ref" | grep -c .) lines each time:"
printf '%s\n' "$ref"
[ "$differ" = 0 ]
NOVA_61_EOF
```

```sh
cat > "$P/exec61/checkcmp.sh" <<'NOVA_61_EOF'
#!/bin/bash
# checkcmp.sh (6.1, from 5.5a's): run from the repository's root, after the build, with $P exported.
# `nova check` by the base's `nova` ($P/nova-base-61/nova, Task 0) and by the
# tree's `target/debug/nova`, both on the tree's files, for every `.nova`
# file `git ls-tree -r --name-only b1c39383` lists. A file's package root
# is the nearest directory above it, in the tree, that holds a
# `nova.toml`, stopping below the repository's root: a file under one is
# checked as its package, once per package, by `nova check` run in the
# root with no argument; any other file alone, by `nova check FILE` from
# the repository's root. Each check keeps both streams and the exit
# status, and the pair must be byte-identical. Prints each that differs,
# with both sides' diagnostic codes, then the counts. `checkcmp.sh K N`
# takes the K-th of N parts of the files, every N-th from the K-th, each
# package's own check in the part of its first file, so that the parts'
# counts add up to the whole run's; with no argument, all of them.
set -u
: "${P:?set P to the scratch directory}"
[ -f Cargo.toml ] && [ -x target/debug/nova ] || { echo "run from the repository's root, after the build"; exit 1; }
nova="$PWD/target/debug/nova"
K=${1:-1}; N=${2:-1}
OUT="${CMPDIR:-$P/exec61}/differ"; [ "$K" = 1 ] && rm -rf "$OUT"; mkdir -p "$OUT"
save() { k=$(echo "$1" | tr "/ " "__"); printf "%s" "$2" > "$OUT/$k.a"; printf "%s" "$3" > "$OUT/$k.b"; }
n=0; differ=0; stddiff=0; i=0
declare -A seen
codes() { grep -oE '^(error|warning)\[[A-Z0-9]+\]: .*' <<< "$1" | sort | uniq -c; }
while read -r f; do
  i=$((i + 1)); mine=$(( (i - 1) % N == K - 1 ))
  dir=$(dirname "$f"); pkg=""
  while [ "$dir" != "." ] && [ "$dir" != "/" ]; do
    if [ -f "$dir/nova.toml" ]; then pkg=$dir; break; fi
    dir=$(dirname "$dir")
  done
  if [ -n "$pkg" ] && [ "$mine" = 0 ]; then
    seen[$pkg]=1
    continue
  fi
  [ "$mine" = 1 ] || continue
  if [ -n "$pkg" ]; then
    # Since 5.2b: each file of a package by `nova check FILE` too, from the
    # repository's root, as the dump takes a package's root.
    a=$("$P/nova-base-61/nova" check "$f" 2>&1; echo "exit=$?")
    b=$("$nova" check "$f" 2>&1; echo "exit=$?")
    n=$((n + 1))
    if [ "$a" != "$b" ]; then
      differ=$((differ + 1)); echo "differs: $f (nova check FILE)"; save "$f" "$a" "$b"
    fi
    [ -n "${seen[$pkg]:-}" ] && continue
    seen[$pkg]=1
    a=$( (cd "$pkg" && "$P/nova-base-61/nova" check) 2>&1; echo "exit=$?")
    b=$( (cd "$pkg" && "$nova" check) 2>&1; echo "exit=$?")
    what="$pkg/ (package)"
  else
    a=$("$P/nova-base-61/nova" check "$f" 2>&1; echo "exit=$?")
    b=$("$nova" check "$f" 2>&1; echo "exit=$?")
    what=$f
  fi
  n=$((n + 1))
  if [ "$a" != "$b" ]; then
    case $what in std/*) stddiff=$((stddiff + 1));; *) differ=$((differ + 1));; esac
    save "$what" "$a" "$b"
    echo "differs: $what"
    echo "  base: $(codes "$a" | tr -s ' ' | tr '\n' ';') $(tail -1 <<< "$a")"
    echo "  now:  $(codes "$b" | tr -s ' ' | tr '\n' ';') $(tail -1 <<< "$b")"
  fi
done < <(git ls-tree -r --name-only b1c39383 | grep '\.nova$')
echo "check: $n checks, $differ outside std differ, $stddiff std files differ (part $K of $N)"
[ "$differ" = 0 ] && [ "$stddiff" = 0 ]
NOVA_61_EOF
```

```sh
cat > "$P/exec61/runcmp.sh" <<'NOVA_61_EOF'
#!/bin/bash
# runcmp.sh: run from the repository's root, after the build, with $P exported.
# `nova run` by main's `nova` ($P/nova-base-61/nova, Task 0) and by the
# tree's `target/debug/nova` on every program of tests/runtime/ that has a
# `.stdout` file (the deterministic ones) but process_run.nova, which its
# test builds, stdin from /dev/null, std/log's times made `TIME`, each side
# with its own $NOVA_HOME and the tree's runtime library: both streams and
# the exit status must be byte-identical. Prints each that differs, then
# the counts.
set -u
: "${P:?set P to the scratch directory}"
[ -f Cargo.toml ] && [ -x target/debug/nova ] || { echo "run from the repository's root, after the build"; exit 1; }
base="$P/nova-base-61/nova"; tree="$PWD/target/debug/nova"; lib="$PWD/target/debug/libnova_runtime.a"
W="${CMPDIR:-$P/exec61}/runcmp"; rm -rf "$W"; mkdir -p "$W"
n=0; differ=0
for f in $(git ls-tree --name-only b1c39383 tests/runtime/ | grep '\.nova$'); do
  [ -f "${f%.nova}.stdout" ] || continue
  # Built, not run with `nova run`, under which `current_exe()` is `nova`.
  [ "$f" = tests/runtime/process_run.nova ] && continue
  a=$(NOVA_RUNTIME_LIB=$lib NOVA_HOME="$W/home-a" timeout 60 "$base" run "$f" < /dev/null 2>&1; echo "exit=$?")
  b=$(NOVA_RUNTIME_LIB=$lib NOVA_HOME="$W/home-b" timeout 60 "$tree" run "$f" < /dev/null 2>&1; echo "exit=$?")
  # std/log's lines open with the time.
  a=$(sed -E 's/[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9:.]+Z/TIME/g' <<< "$a")
  b=$(sed -E 's/[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9:.]+Z/TIME/g' <<< "$b")
  n=$((n + 1))
  if [ "$a" != "$b" ]; then differ=$((differ + 1)); echo "differs: $f"; diff <(echo "$a") <(echo "$b") | head -6; fi
done
echo "run: $n programs, $differ differ"
[ "$differ" = 0 ]
NOVA_61_EOF
```

```sh
cat > "$P/exec61/pkgcmp.sh" <<'NOVA_61_EOF'
#!/bin/bash
# pkgcmp.sh: run from the repository's root, after the build, with $P exported. For each package of the
# base's tree outside crates/ (a directory holding a nova.toml, of `git ls-tree -r --name-only b1c39383`:
# 11 packages, 22 runs; the 96 under crates/ are test fixtures, skipped by `grep -v '^crates/'`), a copy in a
# fresh directory for each side, then `nova test` and `nova build -o OUT` in it by the base's `nova`
# ($P/nova-base-61/nova) and by the tree's: both streams and the exit status must be byte-identical
# (the built program's bytes are not compared), both with the tree's runtime library, which 6.1 does not change. Prints each
# that differs, then the counts.
set -u
: "${P:?set P to the scratch directory}"
nova="$PWD/target/debug/nova"; repo=$PWD
work="${CMPDIR:-$P/exec61}/pkgcmp"; rm -rf "$work"; mkdir -p "$work"
n=0; differ=0
for m in $(git ls-tree -r --name-only b1c39383 | grep '/nova.toml$' | grep -v '^crates/'); do
  pkg=$(dirname "$m")
  for side in base tree; do
    rm -rf "$work/$side"; mkdir -p "$work/$side"; cp -r "$pkg" "$work/$side/p"; rm -rf "$work/$side/p/target"
  done
  for cmd in test "build -o $work/OUT"; do
    a=$(cd "$work/base/p" && NOVA_RUNTIME_LIB=$repo/target/debug/libnova_runtime.a NOVA_HOME=$work/home-base "$P/nova-base-61/nova" $cmd 2>&1; echo "exit=$?")
    b=$(cd "$work/tree/p" && NOVA_RUNTIME_LIB=$repo/target/debug/libnova_runtime.a NOVA_HOME=$work/home-tree "$nova" $cmd 2>&1; echo "exit=$?")
    a=${a//$work\/base/W}; b=${b//$work\/tree/W}
    n=$((n + 1))
    if [ "$a" != "$b" ]; then differ=$((differ + 1)); echo "differs: $pkg: nova $cmd"; diff <(echo "$a") <(echo "$b") | head -8; fi
  done
done
echo "packages: $n runs, $differ differ"
[ "$differ" = 0 ]
NOVA_61_EOF
```

```sh
cat > "$P/exec61/helpcmp.sh" <<'NOVA_61_EOF'
#!/bin/bash
# helpcmp.sh: run from the repository's root, after the build, with $P exported.
# `--help` of `nova` and of every command, by the base's `nova`
# ($P/nova-base-61/nova, Task 0) and the tree's `target/debug/nova`, both run
# through a link named `nova` so the usage lines agree: both streams and the
# exit status must be byte-identical, the hidden flags and `more` absent
# from `parse --help` and `check --help`.
set -u
: "${P:?set P to the scratch directory}"
[ -f Cargo.toml ] && [ -x target/debug/nova ] || { echo "run from the repository's root, after the build"; exit 1; }
d="${CMPDIR:-$P/exec61}/help"
rm -rf "$d"; mkdir -p "$d/base" "$d/tree"
ln -s "$P/nova-base-61/nova" "$d/base/nova"
ln -s "$PWD/target/debug/nova" "$d/tree/nova"
n=0; same=0
for cmd in "" parse run build bundle dev check test fmt doc lsp new init add remove fetch update login package publish version help; do
  a=$("$d/base/nova" $cmd --help 2>&1; echo "exit=$?")
  b=$("$d/tree/nova" $cmd --help 2>&1; echo "exit=$?")
  n=$((n + 1))
  if [ "$a" == "$b" ]; then same=$((same + 1)); else echo "differs: nova $cmd --help"; fi
done
hidden=$( ("$d/tree/nova" parse --help; "$d/tree/nova" check --help) | grep -c 'dump-\|MORE\|--std\|--test\|before-async\|--ll')
echo "help: $same of $n identical; hidden flags shown: $hidden"
rm -rf "$d"
[ "$same" = "$n" ] && [ "$hidden" = 0 ]
NOVA_61_EOF
```

- [ ] **Step 2: The suite, as CI's jobs run it.** With `export
  RUST_BACKTRACE=1` in this tool call alone (each of the three runs in its
  own call, each exporting it): the build, then `S` in three runs.
  Expected: `1306 1 8` (123 s), `2 0 0` (2 s), `1544 0 2` (197 s): `2852 1
  10 115`, as without it; `grep -c 'Running tests/selfhost.rs'` 0.
- [ ] **Step 3: `selfhost.rs`, fmt and clippy.** `SH > "$P/exec61/sh-6.txt"
  2>&1`, then fmt and both clippy commands on the local stable. Expected:
  `SH` 71 passed, 0 failed, 3 ignored, about 200 s (193.68 s in the last
  replay, 188 and 197 s at Tasks 3 and 4; 241 to 263 s in the one
  before); each check clean.
- [ ] **Step 4: `selfhost.rs` as the Selfhost job runs it.** The disk check,
  `"Task 6 Step 4, before the opt-level 1 build"`. Then, each a command of
  its own:

  ```sh
  NOVA_EMBED_RUNTIME=1 CARGO_PROFILE_DEV_OPT_LEVEL=1 cargo build --locked --workspace
  NOVA_EMBED_RUNTIME=1 CARGO_PROFILE_DEV_OPT_LEVEL=1 cargo test --locked --workspace --test selfhost --no-run
  NOVA_EMBED_RUNTIME=1 CARGO_PROFILE_DEV_OPT_LEVEL=1 RUST_BACKTRACE=1 cargo test --locked --workspace --test selfhost > "$P/exec61/sh-ci-1.txt" 2>&1
  NOVA_EMBED_RUNTIME=1 CARGO_PROFILE_DEV_OPT_LEVEL=1 RUST_BACKTRACE=1 cargo test --locked --workspace --test selfhost > "$P/exec61/sh-ci-2.txt" 2>&1
  cargo build --locked --workspace
  ```

  Expected: the builds in about 50 and 32 s (54 and 38 s, then 25 and 28
  s, in the earlier replays); `71 passed; 0 failed; 3 ignored`, `finished
  in` 59.74 and 57.99 s in the last replay (76.20 and 69.21 s in the one
  before; Linux's line is 80 s); the last build `Finished` at the default
  opt-level, without the embedded runtime.
- [ ] **Step 5: Rust 1.78, and the lock.** The disk check. Then:

  ```sh
  RUSTUP_TOOLCHAIN=1.78.0 RUSTFLAGS='-D warnings' CARGO_TARGET_DIR=/dev/shm/nova-msrv-61 cargo check --locked --workspace
  rm -rf /dev/shm/nova-msrv-61
  git diff b1c39383 -- Cargo.lock | grep -c '^@@'; git diff --stat b1c39383 -- Cargo.lock
  sed -n 3p Cargo.lock; grep -c '^\[\[package\]\]' Cargo.lock
  ```

  Expected: `Finished` in about 45 s (32 to 46 s in the replays), no
  warning, `nova-playground` compiled (its build script) and checked; `1`, `Cargo.lock | 16
  ++++++++++++++++`; `version = 3`; `255`.
- [ ] **Step 6: `nova build --target wasm` against `main`'s `nova`.**
  `bash "$P/exec61/wasmcmp.sh" > "$P/exec61/wasmcmp.txt" 2>&1; tail -15
  "$P/exec61/wasmcmp.txt"`. The disk check first, `"Task 6 Step 6, before
  the comparisons"` (the first replay removed duplicates here, at 6,937
  MiB; the last after Step 4's builds, at 6,700). Expected (46 s):

  ```
  wasm: 193 builds by both, 142 built (51 failed both ways, the same), 0 differ; app.wasm, index.html and package.json identical, manifest.json but app.js's size; app.js 328 bytes longer, the same 13 lines each time:
  < // Standard output (1) and error (2): Node's streams, or else the console,
  < // one whole line at a time.
  > // Standard output (1) and error (2): `init`'s `print(fd, text)`, which
  > // takes each write whole, if it was given one; else Node's streams, or else
  > // the console, one whole line at a time.
  > let print = null;
  >   if (print !== null) {
  >     print(fd, s);
  >     return;
  >   }
  > // `options.print(fd, text)`, if given, takes every write to standard output
  > // (1) and error (2), as the playground's runner does.
  >   print = options.print ?? null;
  ```

- [ ] **Step 7: Natively, against `main`'s `nova`.** Each a command of its
  own, its output to `$P/exec61/<name>.txt`:
  `bash "$P/exec61/checkcmp.sh" 1 2`, `bash "$P/exec61/checkcmp.sh" 2 2`,
  `bash "$P/exec61/runcmp.sh"`, `bash "$P/exec61/pkgcmp.sh"` and `bash
  "$P/exec61/helpcmp.sh"`. Expected: `check: 1027 checks, 0 outside std
  differ, 0 std files differ (part 1 of 2)` (234 s) and `check: 1039
  checks, … (part 2 of 2)` (232 s); `run: 155 programs, 0 differ` (58 s);
  `packages: 22 runs, 0 differ` (53 s); `help: 22 of 22 identical; hidden
  flags shown: 0`.
- [ ] **Step 8: The mutants** (decision 27). The disk check. Then, each a
  command of its own (`mutrun.py` restores each file with `git checkout
  --` and stops if the tree is not clean before or after a mutant):

  ```sh
  python3 "$P/exec61/mutrun.py" prep
  timeout 590 python3 "$P/exec61/mutrun.py" base-host base-hook base-pnode X1 C1 C2 C3 C4 C5 C6 C7 C8 D1 D2 A1 A2 A3 B1 B2 B3 P1 P2 P3 P4 P5 U1 L1 L2 J1 J2 J4 J5 J6
  timeout 590 python3 "$P/exec61/mutrun.py" base-pchr K1 K2 K3 J3 G1 G2 G3 G4 G5
  timeout 590 python3 "$P/exec61/mutrun.py" G6 G7 G8 W1
  grep -c 'as expected' "$P/exec61/mut/results.txt"; grep -c 'caught, as expected' "$P/exec61/mut/results.txt"
  PGW; cargo build --locked --workspace; git status --short
  ```

  Expected: `prep: ok f371b57f253d71b4`; the four guards `ok`; each
  mutant's line ends `caught, as expected` or `survives, as expected
  (accepted)`; the runs took 1m48s, 3m32s and 1m39s (6m59s; 7m52s in the
  replay before); `43` and `39`; the last builds restore the tree's
  module and binaries; nothing to commit. Then the disk check, `"Task 6
  Step 8, after the mutants"` (at 6,908 MiB `dedup.py` found nothing to
  remove: the mutants rebuild each executable under its own hash).
  The mutants, each with its file, its edit, what runs and what must fail
  (the crate's host tests are `S`'s filter of those 23 names, the hook's
  `S --test print_hook`, a page's `build.mjs` then `node.mjs` or
  `playground.mjs`):

  - **X1**, codegen's cfg never true (`crates/nova-codegen-wasm/src/lib.rs`): `    if cfg!(target_arch = "wasm32") {` → `    if cfg!(target_arch = "wasm64") {`; runs `PGW`, `build.mjs`, `node.mjs`; fails: `node.mjs`, its first failure holding "hello: internal".
  - **C1**, the @test strip keeps @test functions (`crates/nova-playground/src/lib.rs`): `any(|a| a.name.value == "test")` → `any(|a| a.name.value == "tests")`; runs the crate's host tests; fails: `a_test_function_is_dropped_as_nova_drops_it`, `tests::a_test_function_is_dropped`.
  - **C2**, register_std names std's files otherwise (`crates/nova-playground/src/lib.rs`): `db.add(format!("<std/{short}>"), src)` → `db.add(format!("<{short}>"), src)`; runs the crate's host tests; fails: `a_diagnostic_in_std_names_its_file_as_nova_names_it`.
  - **C3**, register_std leaves out std's first module (`crates/nova-playground/src/lib.rs`): `        .iter()\n        .map(|&(name, src)| {` → `        .iter()\n        .skip(1)\n        .map(|&(name, src)| {`; runs the crate's host tests; fails: `a_diagnostic_in_std_names_its_file_as_nova_names_it`, `a_test_function_is_dropped_as_nova_drops_it`, `every_example_is_compiled_as_nova_compiles_it`, `print_takes_every_write_whole_and_in_order`, `tests::a_test_function_is_dropped`, `tests::a_type_error_fails_with_one_error_in_main_nova`, `tests::an_empty_source_fails`, `tests::hello_world_compiles_to_a_module_and_its_shim`, `tests::the_counter_draws`, `tests::warnings_travel_with_a_success`, `without_print_node_app_js_prints_as_before`.
  - **C4**, keep_the_entry_main renames the entry's main (`crates/nova-playground/src/lib.rs`): `if definitions.module_of(*item_index) != ModuleId(0) {` → `if definitions.module_of(*item_index) == ModuleId(0) {`; runs the crate's host tests; fails: `a_test_function_is_dropped_as_nova_drops_it`, `every_example_is_compiled_as_nova_compiles_it`, `print_takes_every_write_whole_and_in_order`, `tests::a_test_function_is_dropped`, `tests::hello_world_compiles_to_a_module_and_its_shim`, `tests::the_counter_draws`, `tests::warnings_travel_with_a_success`, `without_print_node_app_js_prints_as_before`.
  - **C5**, keep_the_entry_main not called (`crates/nova-playground/src/lib.rs`): `    keep_the_entry_main(&mut module, &resolved.definitions);\n` → nothing; runs the crate's host tests; fails: nothing (accepted, decision 27).
  - **C6**, the file is not named main.nova (`crates/nova-playground/src/lib.rs`): `pub const FILE_NAME: &str = "main.nova";` → `pub const FILE_NAME: &str = "main.nv";`; runs the crate's host tests; fails: `every_example_is_compiled_as_nova_compiles_it`, `tests::a_type_error_fails_with_one_error_in_main_nova`, `tests::warnings_travel_with_a_success`.
  - **C7**, each error counted twice (`crates/nova-playground/src/lib.rs`): `            .count();\n        self.diagnostics.extend_from_slice(diagnostics);` → `            .count() * 2;\n        self.diagnostics.extend_from_slice(diagnostics);`; runs the crate's host tests; fails: `a_diagnostic_in_std_names_its_file_as_nova_names_it`, `a_lex_error_fails_as_nova_fails`, `a_missing_module_fails_as_nova_fails`, `a_parse_error_fails_as_nova_fails`, `every_example_is_compiled_as_nova_compiles_it`, `tests::a_type_error_fails_with_one_error_in_main_nova`, `tests::an_empty_source_fails`.
  - **C8**, a limit counts no error (`crates/nova-playground/src/lib.rs`): `                text: shown.text() + &report(e.chain()),\n                errors: 1,` → `                text: shown.text() + &report(e.chain()),\n                errors: 0,`; runs `PGW`, `build.mjs`, `node.mjs`; fails: `node.mjs`, its first failure holding "10,000 whiles' error count".
  - **D1**, page: not the dom_ prefix (`crates/nova-playground/src/lib.rs`): `e.symbol.starts_with("dom_")` → `e.symbol.starts_with("dom__")`; runs the crate's host tests; fails: `every_example_is_compiled_as_nova_compiles_it`, `tests::the_counter_draws`.
  - **D2**, page: std/rt's host_ externs counted (`crates/nova-playground/src/lib.rs`): `e.abi == ExternAbi::Js && e.symbol.starts_with("dom_")` → `e.abi == ExternAbi::Js && (e.symbol.starts_with("dom_") || e.symbol.starts_with("host_"))`; runs the crate's host tests; fails: `every_example_is_compiled_as_nova_compiles_it`.
  - **A1**, the ABI: app.js's and the text's words swapped (`crates/nova-playground/src/abi.rs`): `            word(js.as_ptr()),\n            length(js.len()),\n            word(text.as_ptr()),\n            length(text.len()),` → `            word(text.as_ptr()),\n            length(text.len()),\n            word(js.as_ptr()),\n            length(js.len()),`; runs `PGW`, `build.mjs`, `node.mjs`; fails: `node.mjs`.
  - **A2**, the ABI: a failure's status 2 (`crates/nova-playground/src/abi.rs`): `=> (1, Vec::new()` → `=> (2, Vec::new()`; runs `PGW`, `build.mjs`, `node.mjs`; fails: `node.mjs`, its first failure holding "type_error: internal".
  - **A3**, the ABI: app.wasm's buffer freed before the next compile (`crates/nova-playground/src/abi.rs`): `        last.wasm = wasm;` → `        drop(wasm);`; runs `PGW`, `build.mjs`, `node.mjs`; fails: `node.mjs`, its first failure holding "app.wasm changed before the next compile".
  - **B1**, build.rs: no stack argument (`crates/nova-playground/build.rs`): `        println!("cargo:rustc-link-arg-cdylib=-zstack-size=4194304");\n` → nothing; runs `PGW`, `build.mjs`, `node.mjs`; fails: `node.mjs`, its first failure holding "not over 4 MiB".
  - **B2**, build.rs: the argument on every target (`crates/nova-playground/build.rs`): `if std::env::var("CARGO_CFG_TARGET_ARCH").as_deref() == Ok("wasm32") {` → `if std::env::var("CARGO_CFG_TARGET_ARCH").is_ok() {`; runs `cargo build --locked --workspace`, the equality test; fails: nothing (accepted, decision 27).
  - **B3**, build.rs: a 512 KiB stack in 8 MiB of memory (the depth cases) (`crates/nova-playground/build.rs`): `        println!("cargo:rustc-link-arg-cdylib=-zstack-size=4194304");\n` → `        println!("cargo:rustc-link-arg-cdylib=-zstack-size=524288");\n        println!("cargo:rustc-link-arg-cdylib=--initial-memory=8388608");\n`; runs `PGW`, `build.mjs`, `node.mjs`; fails: `node.mjs`, its first failure holding "at 128".
  - **P1**, the hook ignores fd (`crates/nova-codegen-wasm/src/shim/core.js`): `    print(fd, s);` → `    print(1, s);`; runs `S --test print_hook`; fails: `print_takes_every_write_whole_and_in_order`.
  - **P2**, the hook after Node's streams (`crates/nova-codegen-wasm/src/shim/core.js`): `  if (print !== null) {\n    print(fd, s);\n    return;\n  }\n  if (isNode) {\n    (fd === 1 ? process.stdout : process.stderr).write(s);\n    return;\n  }` → `  if (isNode) {\n    (fd === 1 ? process.stdout : process.stderr).write(s);\n    return;\n  }\n  if (print !== null) {\n    print(fd, s);\n    return;\n  }`; runs `S --test print_hook`; fails: `print_takes_every_write_whole_and_in_order`.
  - **P3**, init: ?? null dropped (`crates/nova-codegen-wasm/src/shim/run.js`): `  print = options.print ?? null;` → `  print = options.print;`; runs `S --test print_hook`; fails: `without_print_node_app_js_prints_as_before`.
  - **P4**, the hook does not return (`crates/nova-codegen-wasm/src/shim/core.js`): `    print(fd, s);\n    return;\n  }\n  if (isNode) {` → `    print(fd, s);\n  }\n  if (isNode) {`; runs `S --test print_hook`; fails: `print_takes_every_write_whole_and_in_order`.
  - **P5**, the unchanged path: undefined, not null, means no hook (`crates/nova-codegen-wasm/src/shim/core.js`): `  if (print !== null) {` → `  if (print !== undefined) {`; runs `S --test print_hook`; fails: `without_print_node_app_js_prints_as_before`.
  - **U1**, the crate published (`crates/nova-playground/Cargo.toml`): `publish = false` → `publish = true`; runs the crate's host tests; fails: `every_published_crate_carries_a_readme_both_licences_and_its_links`, `exactly_the_four_crates_nova_does_not_need_are_unpublished`, `the_publish_list_is_the_published_crates_in_dependency_order`, `the_workspace_pins_each_published_crate_exactly`.
  - **L1**, examples.txt: an entry missing (`tools/playground/examples.txt`): `iterator | ` → `#iterator | `; runs the equality test, `build.mjs`, `node.mjs`; fails: `the_fixed_list_holds_eight_examples_each_path_there`; `node.mjs` passes.
  - **L2**, examples.txt: a path wrong (`tools/playground/examples.txt`): `tests/runtime/traits.nova` → `tests/runtime/trait.nova`; runs the equality test, `build.mjs`, `node.mjs`; fails: `every_example_is_compiled_as_nova_compiles_it`; `the_fixed_list_holds_eight_examples_each_path_there`; `build.mjs` exits nonzero.
  - **J1**, build.mjs: the size limit ten times higher (`tools/playground/build.mjs`): `if (gzipped >= LIMIT) {` → `if (gzipped >= LIMIT * 10) {`; runs `build.mjs`, `node.mjs`; fails: `node.mjs`, its first failure holding "build.mjs on 5,000,000 random bytes exits 0".
  - **J2**, build.mjs: examples.json's expected texts trimmed (`tools/playground/build.mjs`): `readFileSync(join(root, expected), "utf8"),` → `readFileSync(join(root, expected), "utf8").trimEnd(),`; runs `build.mjs`, `node.mjs`; fails: `node.mjs`.
  - **J3**, build.mjs: the runner's hash wrong (`tools/playground/build.mjs`): `createHash("sha256").update(runner, "utf8")` → `` createHash("sha256").update(`${runner} `, "utf8") ``; runs `build.mjs`, `playground.mjs`; fails: `playground.mjs`.
  - **J4**, build.mjs: a runner closing its script element let through (`tools/playground/build.mjs`): `if (/<\/script|<!--/i.test(runner)) throw` → `if (/<!--/i.test(runner)) throw`; runs `build.mjs`, `node.mjs`; fails: `node.mjs`, its first failure holding "build.mjs with a runner closing its script element exits 0".
  - **J5**, build.mjs: index.html's placeholder not checked (`tools/playground/build.mjs`): `    if (text.split("sha256-RUNNER_HASH").length !== 2) throw new Error("index.html: no single sha256-RUNNER_HASH");\n` → nothing; runs `build.mjs`, `node.mjs`; fails: `node.mjs`, its first failure holding "build.mjs with an index.html without its placeholder exits 0".
  - **J6**, build.mjs: a runner opening an HTML comment let through (`tools/playground/build.mjs`): `if (/<\/script|<!--/i.test(runner)) throw` → `if (/<\/script/i.test(runner)) throw`; runs `build.mjs`, `node.mjs`; fails: `node.mjs`, its first failure holding "build.mjs with a runner opening an HTML comment exits 0".
  - **K1**, compiler.js: the classification reversed (`tools/playground/compiler.js`): `if (tooLong(error, panic)) return { kind: "too-long", ms };` → `if (!tooLong(error, panic)) return { kind: "too-long", ms };`; runs `build.mjs`, `node.mjs`, `playground.mjs`; fails: `node.mjs`, its first failure holding "10,000 ifs"; `playground.mjs`, its first failure holding "10,000 ifs".
  - **K2**, compiler.js: a panic as too-long (`tools/playground/compiler.js`): `if (panic !== "") return false;` → `if (panic !== "") return true;`; runs `build.mjs`, `node.mjs`, `playground.mjs`; fails: `node.mjs`, its first failure holding "a panic is internal"; `playground.mjs` passes.
  - **K3**, compiler.js: no fresh instance after a throw (`tools/playground/compiler.js`): `      await this.instantiate();\n      if (tooLong` → `      if (tooLong`; runs `build.mjs`, `node.mjs`, `playground.mjs`; fails: `node.mjs`, its first failure holding "after the overflow, the instance is not a fresh one"; `playground.mjs` passes.
  - **G1**, the frame allow-same-origin (`tools/playground/page.js`): `frame.setAttribute("sandbox", "allow-scripts");` → `frame.setAttribute("sandbox", "allow-scripts allow-same-origin");`; runs `build.mjs`, `playground.mjs`; fails: `playground.mjs`, its first failure holding "opaque".
  - **G2**, connect-src * (`tools/playground/page.js`): `` ; connect-src 'none'`; `` → `` ; connect-src *`; ``; runs `build.mjs`, `playground.mjs`; fails: `playground.mjs`, its first failure holding "the server saw the program's request".
  - **G3**, connect-src 'none' removed (`tools/playground/page.js`): `` ; connect-src 'none'`; `` → `` `; ``; runs `build.mjs`, `playground.mjs`; fails: nothing (accepted, decision 27).
  - **G4**, no time limit (`tools/playground/page.js`): `runTimer = setTimeout(() => stopProgram(MESSAGES.runLimit), RUN_LIMIT_MS);` → `runTimer = setTimeout(() => {}, RUN_LIMIT_MS);`; runs `build.mjs`, `playground.mjs`; fails: `playground.mjs`, its first failure holding "Timeout 15000ms exceeded".
  - **G5**, Stop leaves a running program (`tools/playground/page.js`): `  } else if (frame !== null) {\n    stopProgram(MESSAGES.stopped);\n  }` → `  } else if (frame !== null) {\n  }`; runs `build.mjs`, `playground.mjs`; fails: `playground.mjs`, its first failure holding "Stop".
  - **G6**, output by innerHTML (`tools/playground/page.js`): `  span.textContent = text;` → `  span.innerHTML = text;`; runs `build.mjs`, `playground.mjs`; fails: `playground.mjs`, its first failure holding "HTML as text".
  - **G7**, no compile limit (`tools/playground/page.js`): `      replaceWorker();\n      note(MESSAGES.compileLimit);` → `      note(MESSAGES.compileLimit);`; runs `build.mjs`, `playground.mjs`; fails: nothing (accepted, decision 27).
  - **G8**, messages from any window (`tools/playground/page.js`): `  if (frame === null || event.source !== frame.contentWindow) return;` → `  if (frame === null) return;`; runs `build.mjs`, `playground.mjs`; fails: `playground.mjs`, its first failure holding "another window's write reached the pane".
  - **W1**, worker.js: no load-error message (`tools/playground/worker.js`): `  (error) => postMessage({ kind: "load-error", text: String(error) }),` → `  () => {},`; runs `build.mjs`, `playground.mjs`; fails: `playground.mjs`, its first failure holding "Timeout 10000ms exceeded".

- [ ] **Step 9: The review.** One fresh read-only reviewer (a subagent with
  no part in the work) reads the branch's diff from `b1c39383`, the spec
  and its amendment, and this plan, for correctness against the spec: the
  copy against each original in `nova-driver`; the ABI's nine words and
  its `unsafe`; the shim's hook with and without `print`; the page's two
  policies, the sandbox, the limits and Stop; `build.mjs`'s limit and
  hash; the tests against spec §5 and decision 26; the CI job and the MSRV
  step against spec §4; ADR 0063 and the notes against spec §8 and the
  records' rule. It writes its findings to `$P/exec61/review.md`, each with
  its place and its severity, and changes nothing.
- [ ] **Step 10: The review's fixes.** Each finding is fixed in the
  smallest way or answered in the ledger; every fix is test first where a
  test can show it; then the suite, `SH`, the checks and the mutants a fix
  touches run again. The records come before this step (decision 21), so
  after any fix, ADR 0063 and the notes are brought up to date in the same
  commit wherever a fix changes what they say or moves a line the ADR
  cites (`cites63.py`'s rows with them). The fix commit does not re-date
  the records (decision 28). First the commit's message, which the checks
  read:

```sh
cat > "$P/exec61/msg-61-fix.txt" <<'EOF'
6.1: the review's fixes

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  Then, before the commit, each line a command of its own (the first
  reads the records' day, Task 5's, from ADR 0063's Status, and passes it
  on in the same line; each tool call is a fresh shell):

  ```sh
  D=$(sed -n 's/^Accepted (\([0-9-]*\))\. Branch .*/\1/p' docs/adr/0063-the-playground.md); echo "$D"; test "$(TZ=UTC git log -1 --date=format-local:%Y-%m-%d --format=%ad HEAD)" = "$D" && echo "Task 5's day"; bash "$P/exec61/redate.sh" --check "$D" | tail -1
  python3 "$P/exec61/cites63.py" | tail -1
  BASE63=<Task 4's commit> python3 "$P/exec61/recchk63.py" "$P/exec61/msg-61-fix.txt" | tail -2
  ```

  Expected: the day the records carry, `Task 5's day` (HEAD, before the
  fix commit, is Task 5's commit, made that day; if the day turned
  between Task 5, Step 3 and its commit, the line says nothing, which is
  recorded in the ledger, and the records' day stands) and `redate: ok`,
  on whatever day this step runs; `cites: ok N` (113 if no citation was
  added); and `recchk: ok`, or, if the fix changed files outside the six
  records, `FAIL files: not records: [...]` naming exactly those files,
  any other `FAIL` line being on one of them (code, which the records'
  rule does not bind), each judged in the ledger, and none on a record or
  the message. Then one commit, `6.1: the review's fixes`: `git add -A`,
  `git status --short`, `git commit -F "$P/exec61/msg-61-fix.txt"`. No
  finding, no commit.
- [ ] **Step 11: The pull request, on the user's word.** Write the body:

```sh
cat > "$P/exec61/pr61-body.md" <<'EOF'
## Summary

Phase 6.1, the playground (spec `docs/superpowers/specs/2026-11-28-phase-6-1-the-playground-design.md` with its amendment of 2026-11-28; plan `docs/superpowers/plans/2026-11-28-phase-6-1-the-playground.md`; ADR 0063). S0's front end and WASM backend, built for `wasm32-unknown-unknown` as the unpublished crate `nova-playground`, compile one source text in a browser worker; the program runs in a fresh sandboxed iframe. Natively nothing changes.

## Changes

- `crates/nova-playground`: a safe `compile` on every target, a C ABI on wasm32 (no import, no `wasm-bindgen`), the front end copied from `nova-driver` and held to it by a host test; a 4 MiB shadow stack set at link time; `[profile.playground]` (`z`, no LTO); `UNPUBLISHED` four; one `Cargo.lock` block.
- `nova-codegen-wasm`: compiles on the caller's thread on wasm32; every `app.js` takes `init({ print })`.
- `tools/playground/`: the page (a `<textarea>`, eight examples, Run, Stop, a 10 s limit, a 30 s compile limit), its build (`build.mjs`, failing at 5,000,000 bytes gzipped), and two tests, `tests/playground/node.mjs` and `tests/browser/playground.mjs`.
- CI: a Playground job (20 jobs), the page an artifact, no release asset; the MSRV job checks the crate for wasm32 on Rust 1.78.
- ADR 0063, the playground; `CHANGELOG.md`'s `[Unreleased]`; dated notes in the Phase 6 plan, the master spec, `14-CODEGEN.md` and `agent.md`.

## Testing

- [x] `cargo test --workspace` passes: `@SUITE@` (passed, failed, ignored) here, the one failure an IPv6 test this machine cannot run; the same with `RUST_BACKTRACE=1`. Expected on CI: `2853 0 10`, `2853 0 9`, `2830 0 9`.
- [x] `cargo test --workspace --test selfhost` passes: 71 passed, 3 ignored; as the Selfhost job builds it, @SH_CI@ s here.
- [x] `cargo fmt --all -- --check` passes.
- [x] `cargo clippy --all-targets --all-features -- -D warnings` passes, on the local stable and on Rust 1.100; so does the wasm32 clippy of the crate.
- [x] `cargo clippy --all-features --test selfhost -- -D warnings` passes.
- [x] New tests added for new functionality: unit tests, the equality test, the print hook's, the Node test and the Chromium test; @MUTANTS@ mutants, @CAUGHT@ caught and @ACCEPTED@ accepted with their reasons (the plan's decision 27).
- [x] CHANGELOG.md updated.
- Rust 1.78: `cargo check --locked --workspace` is clean; `Cargo.lock` gains one block, `version = 3`.
- Against `main`'s `nova`: `nova build --target wasm` gives the same `app.wasm` on 142 programs, and an `app.js` 328 bytes longer by the same 13 lines; `nova check`, `run`, `test`, `build` and every `--help` unchanged.

## Phase Gate Criteria

Phase 6 gate item 5 (spec §12): the Node and Chromium tests compile and run hello world and the fixed list, show type_error's diagnostics and the long-body message, then compile again; size and hello world's first compile within ADR 0062's limits (the draft run: 657,316 bytes gzipped, 82.2 ms); every depth case at 128 survived in the worker; the WASM suite and the Selfhost job unchanged. This run's figures decide it. The draft run (#154) tested the prototype before its records and before ten checks added since: this run is the first to run them.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  Then its figures, from this branch's last runs (Steps 2, 4 and 8, or
  Step 10's if it ran them again), all in one tool call, since the
  variables live in its shell alone (a variable set in one call is empty
  in the next, and the placeholders would be filled with nothing):

  ```sh
  suite=$(cat "$P/exec61/s-a.txt" "$P/exec61/s-b.txt" "$P/exec61/s-c.txt" | grep '^test result' | awk '{p += $4; f += $6; i += $8} END {print p, f, i}')
  sh_ci=$(grep -ho 'finished in [0-9.]*s' "$P/exec61/sh-ci-1.txt" "$P/exec61/sh-ci-2.txt" | sed 's/finished in //; s/s$//' | sort -n | paste -sd' ' | sed 's/ / to /')
  verdicts() { awk -v pat="$1" '$1 !~ /^base-/ {last[$1] = $0} END {n = 0; for (k in last) if (index(last[k], pat)) n++; print n}' "$P/exec61/mut/results.txt"; }
  caught=$(verdicts 'caught, as expected'); accepted=$(verdicts 'survives, as expected')
  echo "suite '$suite'; selfhost '$sh_ci'; mutants $((caught + accepted)), caught $caught, accepted $accepted"
  sed -i "s/@SUITE@/$suite/; s/@SH_CI@/$sh_ci/; s/@MUTANTS@/$((caught + accepted))/; s/@CAUGHT@/$caught/; s/@ACCEPTED@/$accepted/" "$P/exec61/pr61-body.md"
  grep -c '@[A-Z_]*@' "$P/exec61/pr61-body.md"
  grep -cF "\`$suite\` (passed, failed, ignored) here" "$P/exec61/pr61-body.md"
  grep -cF "as the Selfhost job builds it, $sh_ci s here" "$P/exec61/pr61-body.md"
  grep -cF "; $((caught + accepted)) mutants, $caught caught and $accepted accepted" "$P/exec61/pr61-body.md"
  grep -cE '`[0-9]+ [0-9]+ [0-9]+` \(passed|builds it, [0-9.]+ to [0-9.]+ s here|; [1-9][0-9]* mutants, [1-9][0-9]* caught and [0-9]+ accepted' "$P/exec61/pr61-body.md"
  ```

  Expected: `suite '2852 1 10'; selfhost '57.99 to 59.74'; mutants 43,
  caught 39, accepted 4`, or this run's own figures, none empty; then
  `0` (no placeholder left); `1`, `1` and `1` (each placeholder's line
  holds the value filled from the run); and `3` (the three lines hold
  numbers where the placeholders were: an empty variable fails this
  line, though the one before would match). Any other count: the body is
  written again from its here-document and this block run again, in one
  tool call.
  Check it: no local path (`grep -c '/tmp\|/home\|exec61' "$P/exec61/pr61-body.md"`
  prints 0), no person, no model identifier, the last two lines as written.
  Then the main session asks the user for the push and the pull request,
  with the branch's head and the figures. **Stop here until the user
  answers.** On their word: `git push -u origin
  claude/loving-archimedes-frtf5q-61` (retried with backoff on a network
  error); `create_pull_request` (base `main`, head the branch, title
  "Phase 6.1: the playground", the body from the file, not a draft); read
  the body back with `pull_request_read` and, if the server changed its
  end, `update_pull_request` with the file again; `subscribe_pr_activity`.
- [ ] **Step 12: CI on the pull request.** When the runs finish, the main
  session finds the CI run and the Release run for the head, and the CI
  run's jobs (Conventions: `list_workflow_runs` with `ci.yml` and with
  `release.yml`, the branch and `pull_request`, the run whose `head_sha`
  is the head's; then `list_workflow_jobs` with the CI run's id); the
  helper (Conventions), given the run's id and its jobs' ids, writes
  `$P/exec61/ci-<run>.txt`, and the Release run is read by `actions_get`
  (`get_workflow_run`, its id) and its jobs by `list_workflow_jobs`.
  Expected:
  - **CI: 20 jobs, all green.** Test: `2853/0/10`, `2853/0/9` and
    `2830/0/9` on Linux, macOS and Windows (#154's `2852/0/10`,
    `2852/0/9`, `2829/0/9` and decision 26's seventh equality test), 115
    `test result:` lines each. Selfhost: 71, 69 and 65 passed, 3 ignored,
    `selfhost.rs` under 80, 100 and 110 s (#154: 83.04, 72.14, 79.28); a
    time past its line goes to the user with the merge question, as R5
    says. The bootstrap step: S1 == S2 == S3 (9,544,304 bytes each on
    #154; its size and runtime directory recorded, not expected).
  - **Playground:** the wasm32 build and clippy clean; `wasm-opt
    --version` (binaryen 132), `build.mjs --wasm-opt` printing three sizes
    under 5,000,000 gzipped (#154: 2,104,192 raw, 1,928,580 optimised,
    657,316 gzipped); the Node test's line; the Chromium test's lines:
    ready and hello world's first compile under 2,000 ms (#154: 70 and
    82.2 ms), `84 cases, no throw`, Stop and the limit, the page without
    its compiler saying so, `99 Runs`; the artifact `playground` uploaded.
    Each is the first CI run of decision 26's checks (decision 32).
  - **MSRV (1.78):** the workspace's check and `cargo check --locked -p
    nova-playground --target wasm32-unknown-unknown`, each with no
    warning; its `rust-cache` post step's error under cargo 1.78 recorded,
    not a failure (R6).
  - **Release:** green, Publish skipped (`Cargo.toml` and `Cargo.lock` in
    `release.yml`'s paths).

  The figures go in the ledger. Then the main session asks the user to
  merge, with the figures and anything past a line.
- [ ] **Step 13: The merge, on the user's word.**
  - **Has `main` moved?** First `git fetch origin main` (retried with
    backoff), then `git rev-parse origin/main`, which must print
    `9142d541`'s full hash, the branch's base. If it prints another, `main`
    moved: stop, and the main session asks the user (6.0's ruling R8),
    with `git log --oneline 9142d541..origin/main`; nothing is merged
    until they answer.
  - **The merge:** `merge_pull_request` with `merge_method: rebase` and
    `expectedHeadSha` the head CI ran on, its full 40 hex digits (`git
    rev-parse HEAD`, equal to `pull_request_read`'s `head.sha`). Never
    auto-merge. Then `unsubscribe_pr_activity` for the pull request.
  - **Then `main` again:** `git fetch origin main` (retried with backoff);
    `git diff <the head> origin/main --stat` prints nothing (the merged
    tree is the branch's), and `git log --format='%H %s'
    9142d541..origin/main` lists the pull request's commits (the spec's
    approval, this plan's, Tasks 1 to 5's, and the review's fixes if any),
    each with a new hash; `main`'s hashes go in the ledger. This fetch's
    `origin/main` is the one Task 7 uses.
  - **If a fetch is refused** (by a permission or safety rule, or a
    network error after the retries), nothing works around it but this,
    read only, with the GitHub MCP tools: `list_commits` (`sha: main`)
    gives `main`'s head and newest commits, which stand for `origin/main`
    in the checks above (before the merge, its head against `9142d541`);
    `get_commit` gives no tree, so after the merge the tree is compared by
    the root's entries: `get_file_contents` (`path: /`, `sha:` `main`'s
    head) lists each top-level entry with its hash, each equal to `git
    ls-tree <the head>`'s line for that name, the same names on both
    sides. Record the refusal and the comparison in the ledger;
    `origin/main` then stays `9142d541`, which Task 7 allows for.

## After the merge

### Task 7: `main`'s CI, the checks on `main`, and 6.1's gate

- [ ] **Step 1: `main`'s CI.** Arm a check-in (`send_later`, about 12
  minutes); find `main`'s CI run for the merged head (Conventions:
  `list_workflow_runs` with `ci.yml`, the branch `main` and `push`, the
  run whose `head_sha` is the merged head's, `origin/main` after Task 6,
  Step 13's fetch or `list_commits`' newest), read it with `actions_get`
  (`get_workflow_run`) and its jobs with `list_workflow_jobs`.
  It is accepted by its conclusion, `success`, and its tree: `git diff
  <the branch's head> origin/main` prints nothing, `origin/main` from Task
  6, Step 13's fetch (the rebase changes the commits' hashes, not the
  tree); if that fetch was refused, Step 13's comparison of the root's
  entries, with `sha:` the run's `head_sha`, stands for it. The helper
  summarises its logs as for Step 12; the figures go in the ledger.
- [ ] **Step 2: The checks on `main`.** On a detached `origin/main`
  (`git checkout --detach origin/main`, then back to the branch; if Step
  13's fetch was refused, on the branch itself, whose tree Step 1 found to
  be `main`'s): the
  build, `S --test the_same_as_nova_driver --test print_hook --test
  release_manifests`, `PGW`, the page and both tests (Task 3, Step 4, its
  Chromium check straight after the test with it) into
  `$P/exec61/page-main`; each as before.
- [ ] **Step 3: The gate** (spec §12), for the user, item by item, from the
  ledger: merged by rebase on their word, CI green on the pull request and
  on `main`'s merged commit; both tests in CI; the size and hello world's
  first compile within ADR 0062's limits, or as the user rules; every
  depth case at 128 survived in the worker; the WASM suite's and the
  Selfhost job's files unedited and passing, `selfhost.rs` within its
  lines or as the user rules (R5); the host tests on three systems; the
  MSRV job's wasm32 check; fmt, Clippy (three hosts and wasm32) and the
  package gate's 20 crates; `Cargo.lock` one block; the Release run green,
  Publish skipped; ADR 0063 and the notes merged. Then 6.2, if not under
  way, waits for the user's word.
