# Phase 6.2, "the stability policy", Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use
superpowers:subagent-driven-development (recommended) or
superpowers:executing-plans to implement this plan task-by-task. Steps use
checkbox (`- [ ]`) syntax for tracking.

**Goal:** the master spec's Phase 6 item 2's rules, as ADR 0062 decisions 5
and 11 have them: what `1.0.0` promises and how it changes, written before
6.3's freeze-affecting fixes and in force from `1.0.0`. `docs/stability.md`
(what is promised and what is not, the exit codes, error codes, semver and
its two exceptions, editions, deprecation, support, the minimum Rust
version); the RFC process, `docs/rfcs/README.md` and `template.md`;
`SECURITY.md`; `CONTRIBUTING.md` rewritten; `CODE_OF_CONDUCT.md` with the
conduct contact the user gives before Task 1; the links from the README,
the issue and pull request templates and the crates' READMEs; snapshot
tests that hold std's public signatures (one per page of std's
documentation, through `nova-doc`'s new `Site::outline`) and every
command's `--help`; ADR 0064 and the dated notes. No `Cargo.toml`,
`Cargo.lock`, workflow, compiler, std, version or error-code change.
After the merge, on the user's word: `main`'s CI, the checks on `main`, and
spec §13's gate; then 6.3 waits for the user's word.

**Architecture:**
- **`Site::outline`** (Task 1): `crates/nova-doc/src/outline.rs`, new,
  with its four unit tests, and `mod outline;` and `pub use
  outline::Outline;` in `crates/nova-doc/src/lib.rs`. It reads the private
  model from inside the crate, so no model type becomes public.
- **The snapshot tests** (Task 2): `crates/nova-cli/tests/stability.rs`,
  a new test target, and its 43 snapshots under
  `crates/nova-cli/tests/snapshots/` (22 of std's pages, 21 of help).
- **The documents** (Task 3): `docs/stability.md`, `docs/rfcs/README.md`,
  `docs/rfcs/template.md`, `SECURITY.md`, `CONTRIBUTING.md`,
  `CODE_OF_CONDUCT.md`, `.github/ISSUE_TEMPLATE/config.yml` (new); edits to
  `README.md`, the feature and bug templates, the pull request template,
  `crates/README.md` and `crates/nova-cli/README.md`. The conduct contact
  is filled from `$P/exec62/conduct-contact.txt`, which the main session
  writes from the user's answer before Task 1 (the step before Task 0).
- **Records** (Task 4): ADR 0064 (new); `CHANGELOG.md`'s `[Unreleased]`;
  dated notes in `docs/phase-6-plan.md` and `nova-spec/00-MASTER-SPEC.md`
  (two). README's dated note is Task 3's (spec §3.7).

**Tech Stack:**
- Rust: MSRV 1.78, edition 2021; `insta` 1.48.0, already `nova-cli`'s
  dev-dependency, and `nova-doc`, already its dependency, as `Cargo.lock`
  holds them; clap 4.5.61 as it is.
- Python 3 for this plan's checks; Node 22 for one promise check
  (`init({ wasm, print })`).
- **No new crate, feature or lock line; no workflow change** (spec §1, §6).

**Spec:**
`docs/superpowers/specs/2026-11-29-phase-6-2-the-stability-policy-design.md`,
approved by the user on 2026-11-29 as drafted (`c51d9b39`), with its dated
amendment of 2026-11-29, which this plan's commit appends (decision 27).
- Read its header, §1 to §13, and the amendment, before Task 1.
- The user's decisions are decisions 1 to 14 here (S1 to S14), the
  approval decision 15, the conduct contact's timing decision 16, the
  ruling P1 decision 17 and the ruling P2 decision 18; the main session's
  rulings (a) to (c) are decisions 19 to 21.

**Base:** `c51d9b39` ("docs: the Phase 6.2 spec is approved"), `main`
`fcab9506` ("6.1: the review's fixes", #155) and the spec's commit, whose
whole suite gives `2853 1 10` here (the IPv6 test the only failure) and
`selfhost.rs` 71 apart. The branch is `claude/loving-archimedes-frtf5q-62`,
from `c51d9b39`, then this plan's commit (decision 27).

**Checked on 2026-11-29 and 2026-11-30, before execution:**
- **A prototype built 6.2 whole** on a local branch from `c51d9b39`, never
  pushed: `b264f6f4` (the documents), `229c09ff` (`Site::outline`),
  `86b51b06` (the snapshot tests), `8400d871` (P1's two sentences),
  `681b506e` (ADR 0064 and the notes); then four of the split's
  (decision 26): `76a3f487` (`normalise` drops a line's trailing spaces;
  the empty page's snapshot without its blank last line), `4ad3f336` (the
  records after the main session's rulings (a) to (c)), `58b3d76e` (the
  outline's unit test sorts a site whose packages are out of order) and
  `ca0c8f23` (the records count it); then two after the first fact-check:
  `97885f56` (P2, decision 18) and `45b69a62` (ADR 0064 §13 says which
  figures are part 1's and which the split's, with the plan's 38
  mutants); then two after the second: `28780519` (the plan's note gives
  the plan's 38 mutants) and `47502258` (ADR 0064 §13 names for each row
  when its figure was taken).
- **The split** (decisions 22 to 26): `split.py` makes a local branch from
  `c51d9b39`, one commit a patch, six patches: Task 1 `9ea86f70` (tests),
  `84f47cb3` (code); Task 2 `8ba9ddfa`, `26b48dc3`; Task 3 `122eea33`;
  Task 4 `8e011a89`. Its last tree is `47502258`'s (`git diff 47502258`
  prints nothing); every patch applies with plain `git apply`, in order,
  on `c51d9b39`, printing nothing, each applied tree its commit's; no added
  line holds trailing whitespace, a CR or a backslash-u escape. The
  prototype's own tree did not apply silently (decision 26).
- **The replay,** each step as written here, under the process limit, as
  the Test job runs: each tests patch failed as its Step 2 records; each
  code patch passed the whole suite in three runs (`S`: `2857 1 10` at Task
  1, `2860 1 10` at Task 2, the IPv6 test the one failure) and
  `selfhost.rs` apart (`SH`: 71 passed each time), `cargo fmt`, and both
  clippy commands on the local stable (1.97) and on `+1.100.0`; Task 3's
  documents check failing before its patch and passing after, with a
  stand-in contact, and its 43 promise checks; Task 4's checks. Tasks 1 to
  4 were replayed once on the split before its last two prototype fixes and
  once after; Tasks 3 and 4 and the last commit a third time after the
  first fact-check's two (Tasks 1 and 2's commits unchanged); Task 4 a
  fourth time after the second fact-check's two, which changed only the
  records (Tasks 1 to 3's commits and trees unchanged, no Rust file,
  snapshot or Cargo file changed, so the last commit's suite, `SH`, clippy
  and Rust 1.78 figures are the third replay's, on the same code). Each
  task's figures here are its last replay's; the base's, Task 0's, are the
  first replay's, the base being run once. **The disk** twice read under
  the 6,451 MiB floor in the first replay, 6,047 and 6,110 MiB, each right
  after the suite's third run, the second though the tests' directories had
  been removed before the suite (decision 31); the second replay's lowest
  was 6,593 MiB, the third's 6,992.
- **At the last commit** (Task 5), in the third replay: the suite with
  `RUST_BACKTRACE=1` exported, `2860 1 10` (`1310 1 8`, `2 0 0`, `1548 0
  2` in 121, 2 and 191 s, 116 result lines); `selfhost.rs` 71 passed in
  190.90 s; fmt and both clippy commands clean on 1.97 and on 1.100.0;
  Rust 1.78's `cargo check --locked --workspace` clean in 27 s (26 and 46
  s in the earlier replays); `Cargo.lock` and every `Cargo.toml`
  unchanged since `c51d9b39`.
- **The mutants** (decision 28): 38 breakages of what 6.2 adds, at the
  last commit, in three runs of 168, 27 and 4 s: 35 caught, each by
  exactly the tests or checks it should be, and 3 passing as they must (a
  std doc comment changed, a declaration reformatted, two std items
  reordered); none accepted. The 31 of code, tests and snapshots ran at
  the third replay's last commit, whose code, tests and snapshots are the
  last commit's (`git diff` of `crates/` prints nothing); the seven of the
  documents and records, and their guard, ran again after the second
  fact-check's fixes (4 s), each as expected.
- **What the checks left standing,** each recorded or handed on: the help
  texts and snapshots on macOS and Windows, which only this pull
  request's CI runs (spec §7); the conduct contact itself, which only
  Task 3 holds; private vulnerability reporting, the user's switch
  (decision 21); and what no test holds, each named in decision 28.

## Global Constraints

- **The workspace's minimum Rust stays 1.78,** edition 2021. CI's MSRV job
  runs `cargo check --locked --workspace` under `RUSTUP_TOOLCHAIN=1.78.0`
  with `RUSTFLAGS=-D warnings`, which checks `outline.rs` but not the
  tests. 6.2's Rust adds `let`-`else` (1.65, `stability.rs`), format
  strings' captured identifiers (`{name}`, `{failed:?}`, 1.58), a `char`
  array as a pattern (`ends_with(['(', '[', '<', '{'])`, `starts_with`,
  `trim_start_matches`, 1.58, the version clippy's
  `manual_pattern_char_comparison` asks for), arrays iterated by value
  (`for kind in [MemberKind::AssocType, MemberKind::Method]`, 1.53),
  `str::strip_prefix` and `str::strip_suffix` (1.45), Cargo's
  `CARGO_BIN_EXE_nova` (1.43), `crate::` in paths (`use
  crate::model::...`, 1.30), `str::trim_end` and `trim_start_matches`
  (1.30), `std::fs::write` (1.26, the outline's unit tests), `impl Trait`
  in an argument's type (`impl Iterator<Item = &'m Member>`, 1.26), a
  `const` of type `&str` with its `'static` left out (`const SHAPES:
  &str`, 1.17), `str::repeat` (1.16) and `assert_ne!` (1.13): each at most
  1.78. That is every std API, macro and language form the diff's added
  Rust lines use that is newer than 1.10, as a scan of those 519 lines
  against each form's version found (`$P/plan62/scripts/msrvscan.py`,
  its output `$P/plan62/msrvscan.txt`): `catch_unwind` and
  `AssertUnwindSafe` are 1.9, `Result::expect` 1.4, the rest older; the
  one intra-doc link, ``[`crate::escape`]`` in a private function's doc
  comment, is rustdoc's (1.48) and no build reads it. No
  `std::sync::LazyLock` (1.80), no `Option::is_none_or` (1.82).
- **No new external crate, feature or lock line; no `Cargo.toml`,
  `Cargo.lock` or workflow change.** `insta` and `nova-doc` are already
  `nova-cli`'s (`crates/nova-cli/Cargo.toml:74`, `:44`). If a step seems to
  need another, stop that task and ask the user.
- **No `unwrap()` outside `#[cfg(test)]` and test files;** rustdoc on
  every public item (`Outline`, its fields, `Site::outline`).
- **Host builds select the whole workspace,** `--workspace`, with `--test
  NAME` or `--lib` to narrow it, never `-p` (cargo would build and link a
  copy of every test executable for each `-p` selection, and the disk has
  no room for it). The clippy commands and `cargo fmt --all` are written as
  CI writes them.
- **No new rustup target or toolchain, no npm install, no network.** Rust
  1.100.0 and 1.78.0 are installed. **Tests never touch the internet;** no
  check here runs `nova login`, which checks a token with GitHub.
- **Temporary names are fixed** (spec §5): the outline's unit tests'
  `nova-doc-outline-sorted` and `nova-doc-outline-changes`, and the
  stability test's `nova-stability-test-home` (its fresh `NOVA_HOME`),
  under the system's temporary directory (`TMPDIR`, Conventions). These
  are every fixed temporary name the diff adds (`grep -n 'temp_dir\|
  nova-doc-outline\|nova-stability'` over its added lines); each is
  removed and made afresh by the test that uses it. The promise checks
  work in `$P/exec62/promises`, made afresh each run.
- **Never clean `/tmp/nova-*`:** `nova test` keeps built binaries in
  `/tmp/nova-test-bin`, and other runs' directories are there.
- **insta writes nothing in a check here.** The plan's snapshots come in
  Task 2's patch. Every run that may fail a snapshot (Task 2, Step 2; the
  mutants) sets `CI=1`, so insta writes no `.snap.new`; the env file unsets
  `CI`, `TF_BUILD` (insta reads either as CI) and every `INSTA_` variable
  insta 1.48.0 reads (its `env.rs`, `runtime.rs`, `output.rs`, `glob.rs`
  and its YAML writer: seventeen), so no other run updates one. `git
  status --short` is empty after every run.
- **`RUST_BACKTRACE` is `0` in every shell here** (Conventions), and `1`
  for Task 5, Step 2: CI's jobs export `RUST_BACKTRACE=1` (5.5a's lesson),
  so the whole suite runs once with it.
- **The process limit.** Every test, mutant and suite runs under the cap of
  the Conventions.
- **Work in one tree.** Never build in another worktree, and never run two
  suites, or a suite and `SH`, at once: the tests' fixed directories are
  shared.
- **Keep `df -m /` at 6,451 MiB or more at every reading.** The suite's
  third run (`S --test ...`, Conventions) makes about 2.4 GB of the tests'
  fixed temporary directories under `TMPDIR`. So `cleantmp` (the env
  file's) removes them before each of `S`'s three runs and before `SH`;
  the disk check (Conventions) runs before every build and every run, and
  is logged again right after every run of `S` and every `SH`. **Before
  `S`'s third run it must read at least 8,900 MiB;** under that, first
  `rm -rf "$P/exec62/target-1100"` if it is there, then `dedup.py` (Task
  0, Step 1), each between commands, never while one runs, then the check
  again; still under 8,900: stop and ask the main session. **Any
  reading under 6,451 MiB,** before or after anything, is a stop:
  `cleantmp`, the reading in the ledger, and the main session asks the
  user. `dedup.py` is 6.1's final script with 6.2's narrower selections
  (`--test stability`, `--test release_manifests`, `--lib`): it keeps
  every executable cargo names for this plan's commands and removes the
  rest in `target/debug/deps`, each by its literal path (in the replay it
  removed 6, 6.1's narrower selections' older ones, 8,973 to 9,429 MiB);
  `target/debug/incremental` may go too; never `cargo clean`. The Rust
  1.100 clippy uses a target directory of its own,
  `$P/exec62/target-1100` (about 0.4 GB), removed right after Task 1's
  1.100 clippy, made again by Task 2's, which runs after Task 2's suite,
  and removed right after it; the Rust 1.78 check uses one under
  `/dev/shm`, removed after. **The replay's readings:** the first replay
  read 6,047 and then 6,110 MiB right after a third run, under the floor:
  the first with the 1.100 target directory in place and the tests'
  directories not removed before the suite, the second although they had
  been removed before it (8,564 MiB before its first run, 8,506 after
  it, 6,110 after the third). `cleantmp` alone does not prevent that:
  the third run's 2.4 GB from a start under about 8,900 MiB breaks the
  floor. The second replay's lowest was 6,593 MiB, after a third run that
  began at 8,990 with the 1.100 target directory in place; the third
  replay's 6,992, after one that began at 9,388. The replay began with
  9,163 MiB free; the fact-check found 9,444.
- **Never use the Write or Edit tool for text that holds a backslash-u
  escape,** a backslash and `u` followed by four hex digits or by a code in
  braces: they decode the escape into the character. None of 6.2's
  patches or scripts holds one. Apply the patches with `patch_block`, from
  the committed plan.
- **No patch adds a CR, a NUL or trailing whitespace,** and none ends a
  file with a blank line, so `git apply` prints nothing (decision 26).
- **Nothing writes into the repository but the patches, `contact62.py`
  (Task 3), `redate.sh` and `mutrun.py`,** whose mutants each edit, add or
  delete one file for the length of a run and restore it (`git checkout
  --` or the added file removed), the tree checked clean before and after
  each (Task 5, Steps 5 and 8).
- **The records' rule** (the spec's header): every record names `main`'s
  commits only, by 8 characters; pull request numbers are allowed; no
  `proto/` or `split/` branch, no local or scratch path, no person's name
  or email, no model identifier; **the conduct contact appears in
  `CODE_OF_CONDUCT.md` alone**, never in a record, a commit message, the
  ledger's quotations or the pull request's body; no record names a CI run
  of its own pull request (decision 19). The records name `fcab9506` and
  `4fe11d55`; Task 4's `recchk64.py` holds the rule.
- **Push and open the pull request on the user's word only.** Task 5, Step
  9 stops before any push, and the main session asks the user. **After the
  push, nothing is amended or force-pushed without the user's word.**
- **Merge by rebase, on the user's word only,** pinned to the head
  (`expectedHeadSha`). Never enable auto-merge. Nothing is published and
  no tag is made in 6.2.
- **The main session, not a subagent, does every GitHub action and asks
  the user each question:** how to execute this plan and the conduct
  contact, together, before Task 1 (the step before Task 0, decisions 16
  and 20), and private vulnerability reporting before the merge (decision
  21).
  It pushes with git, `git push -u origin
  claude/loving-archimedes-frtf5q-62`, retried with backoff on a network
  error, and fetches with git (`git fetch origin main`, Task 5, Step 11);
  everything else goes through its GitHub MCP tools: the pull request
  (`create_pull_request`, `update_pull_request`), the subscription, the
  merge, every read of CI and of `main`. The session has no `gh` and runs
  no `curl`. A push refused by a permission or safety rule stops the work,
  and the user is asked; a refused fetch has the one fallback Task 5, Step
  11 gives. A helper agent that reads CI's logs is read-only and writes
  nothing to GitHub.
- **This machine is Linux.** macOS and Windows results come from CI; what
  differs there is reasoned from the code (Review Focus 3).

## Conventions

- **Scratch directory:** `$P` is the session's scratch directory, outside
  the repository, exported by the env file below: the plan's scripts read
  it from the environment.
- **The executor's directory:** `$P/exec62/`. Every script this plan
  writes, every commit's message, every output and every log goes there:
  the mutants' `mut/`, the promise checks' `promises/`, the temporary
  files' `tmp/`, the disk checks' `logs/df.log`. Three things are kept
  outside it: the ledger, `$P/ledger-62.md`; the env file,
  `$P/env62-exec.sh`; and nothing else. **`$P/exec62/conduct-contact.txt`**
  is the main session's, written from the user's answer in its step before
  Task 0 (one line, the address and nothing else, with a final newline);
  this plan names the file and never the address, and no step prints it. `$P/plan62/` holds the replay's own
  scripts and evidence, which this plan cites: nothing here writes into
  it.
- **The ledger:** `$P/ledger-62.md`. Every ruling made while executing goes
  there, with its cost if wrong; so do each task's figures, and each of the
  user's words in the step before Task 0, Task 5 and Task 6, in their words
  (the conduct contact is recorded as given, never quoted).
- **The env file:** `$P/env62-exec.sh`, sourced at the start of every tool
  call (`source "$P/env62-exec.sh"`): each tool call is a fresh shell. Its
  text, with `P` the scratch directory's path:

  ```sh
  # Phase 6.2 execution shell setup: the plan's Conventions (root, cgroup v1), with PLAN the committed plan.
  P=/path/to/the/scratch/directory; export P; cd /path/to/the/repository
  CG=/sys/fs/cgroup/pids/nova-limit; mkdir -p "$CG" && echo 600 > "$CG/pids.max" && echo $$ > "$CG/cgroup.procs"
  grep -q nova-limit /proc/self/cgroup || { echo "NOT IN nova-limit: stop"; return 1 2>/dev/null || exit 1; }
  mkdir -p "$P/exec62/logs" "$P/exec62/tmp" "$P/exec62/home"
  export CARGO_INCREMENTAL=0 NO_COLOR=1 RUST_BACKTRACE=0 NOVA_HOME="$P/exec62/home"
  export PYTHONUTF8=1 GIT_PAGER=cat TMPDIR="$P/exec62/tmp"
  unset NOVA_RUNTIME_LIB NOVA_REQUIRE_NODE NOVA_REQUIRE_CLANG NOVA_CLANG NOVA_EMBED_RUNTIME CARGO_PROFILE_DEV_OPT_LEVEL RUSTFLAGS
  unset CI TF_BUILD INSTA_UPDATE INSTA_FORCE_UPDATE INSTA_FORCE_UPDATE_SNAPSHOTS INSTA_FORCE_PASS INSTA_REQUIRE_FULL_MATCH INSTA_OUTPUT
  unset INSTA_WORKSPACE_ROOT INSTA_PENDING_DIR INSTA_GLOB_FAIL_FAST INSTA_GLOB_FILTER INSTA_TEST_RUNNER INSTA_TEST_RUNNER_FALLBACK
  unset INSTA_SNAPSHOT_REFERENCES_FILE INSTA_WARNINGS_FILE INSTA_DIFF_TOOL INSTA_CARGO_INSTA INSTA_YAML_BLOCK_STYLE
  export PLAN=docs/superpowers/plans/2026-11-29-phase-6-2-the-stability-policy.md
  SH() { cargo test --locked --workspace --test selfhost -- "$@"; }
  S() { NOVA_REQUIRE_NODE=1 cargo test --locked --workspace --no-fail-fast "$@"; }
  cleantmp() { find "${TMPDIR:?}" -mindepth 1 -maxdepth 1 -exec rm -rf {} +; }
  block() {
    awk -v name="$1" '
      $0 == "<!-- patch " name " -->" { grab = 1; next }
      grab && /^````diff$/ { inside = 1; next }
      inside && /^````$/ { exit }
      inside { print }
    ' "$PLAN" > "$P/exec62/$1.patch"
  }
  patch_block() {
    block "$1" && git apply --check "$P/exec62/$1.patch" && git apply "$P/exec62/$1.patch"
  }
  ```

  So `S` runs the whole suite without `selfhost.rs`, as the Test job runs
  it; `SH` runs `selfhost.rs`, as the Selfhost job does; `cleantmp`
  removes the tests' fixed directories under `TMPDIR` (nothing else is
  kept there); and `patch_block NAME` writes a block of this plan to
  `$P/exec62/NAME.patch` and applies it with plain `git apply`. `TMPDIR`
  keeps every temporary file, the tests' fixed directories among them,
  under `$P/exec62/` (5.6c's rulings R1.1 and R2.1); `NOVA_HOME` keeps a
  run by hand off `~/.nova`; `PLAN` is exported, so a script started from
  the shell reads it (6.1's ledger: an extractor stopped on an unexported
  `PLAN`). The `unset` lines name `CI`, `TF_BUILD` (insta's other sign of
  CI) and the seventeen `INSTA_` variables insta 1.48.0 reads, its
  documented `INSTA_UPDATE` and its deprecated `INSTA_FORCE_UPDATE` and
  `INSTA_FORCE_UPDATE_SNAPSHOTS` among them.
- **The process limit.** The env file joins the pids control group
  `nova-limit` (root, cgroup v1, as the replay ran) capped at 600 tasks,
  threads as well as processes, and stops if the shell is not in it. The
  5.6a plan's Conventions
  (`docs/superpowers/plans/2026-11-22-phase-5-6a-the-bootstrap-gate.md`)
  give the forms for cgroup v2 and for a user other than root. 600 was
  ample for the replay's suites, builds and mutants on 4 CPUs.
- **The disk check,** logged, one line, its `echo` naming the task, the
  step and what comes next:

  ```sh
  { echo "Task 2 Step 4, before S's third run"; df -m / | tail -1; } >> "$P/exec62/logs/df.log"; tail -n 1 "$P/exec62/logs/df.log"
  ```

  `tail` prints the line just logged; its fourth field is the MiB free. It
  runs before every build (each toolchain's: `cargo build`, `cargo test`,
  `cargo clippy`, `cargo check`, and the mutants' runs, which build) and
  before each of `S`'s three runs and `SH`, each after `cleantmp`; and
  again right after each of `S`'s runs and each `SH` (`"Task 2 Step 4,
  right after S's third run"`). Each step that builds writes it as a
  command in the step's own block, just before the build, with the step's
  own label (decision 31). Every reading must be at least 6,451 MiB: one
  under it, before or after anything, is a stop (`cleantmp`, the reading in
  the ledger, and the main session asks the user). Before `S`'s third run
  it must be at least 8,900 MiB: under that, `rm -rf
  "$P/exec62/target-1100"` if it is there, then `python3
  "$P/exec62/dedup.py"` (Task 0, Step 1), then the check again; still under
  8,900, stop and ask the main session (Global Constraints).
- **Commits.** Each task's message is written to
  `$P/exec62/msg-62-<task>.txt` by its here-document: the subject the task
  names, a blank line, and these two trailer lines, exactly:

  ```
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
  ```

  Then `git add -A`; `git status --short` lists only the task's files; and
  `git commit -F "$P/exec62/msg-62-<task>.txt"`. A task with a tests patch
  and a code patch makes one commit, after both. Every commit of this plan
  ends with those two lines: the plan's own, each task's, the review's
  fixes (Task 5, Step 8) and the help snapshots' forward commit if one is
  made (Task 5, Step 10). The pull request's body ends as Task 5, Step 9
  gives it. No model ID (a `claude-…` model name) goes in any artifact: no
  commit, file, pull request, comment or ledger line names one.
- **Timeouts, and nothing in the background.**
  - **A tool's timeout is in milliseconds:** at least the command's stated
    time plus half again, never under 120000 (120 s) and at most 600000
    (600 s). A command whose stated time, with half again, passes 600 s is
    split into runs that each fit.
  - Run every command in the foreground: never with `&`, `nohup` or a
    tool's background mode. A block of several commands runs one command at
    a time. Long runs write their output to a log under `$P/exec62/`, read
    after.
  - If a command is killed by its timeout, or the shell restarts, restore
    what it left: after a killed mutant run, `git checkout -- <file>` of
    the mutant's file, or the removal of the snapshot file it added (the
    one `git status --short` shows; `mutants.py` names each mutant's file),
    then `git status --short` must print nothing before anything goes on.
  - **Nothing is left running.** No step starts a server or a browser;
    the stability test's and the promise checks' `nova` processes each
    exit (the `nova lsp` cases end with their input). After a killed
    command, `ps -eo stat=,args= | grep -v '^ *Z' | grep -c
    '[t]arget/debug/nova'` prints 0 (a zombie, state `Z`, is left out:
    6.1's lesson) before anything goes on.
- **`S` in three runs,** everywhere, as the replay ran it, each run a tool
  call of its own, holding three lines of this block: `cleantmp` and the
  disk check before the run (at least 8,900 MiB before the third), the
  run, and the check again right after it; each step's own label in
  place of `Task 2 Step 4`; then the count:

  ```sh
  cleantmp; { echo "Task 2 Step 4, before S's first run"; df -m / | tail -1; } >> "$P/exec62/logs/df.log"; tail -n 1 "$P/exec62/logs/df.log"
  S --lib --bins > "$P/exec62/s-a.txt" 2>&1                       # the libraries' and binaries' tests
  { echo "Task 2 Step 4, right after S's first run"; df -m / | tail -1; } >> "$P/exec62/logs/df.log"; tail -n 1 "$P/exec62/logs/df.log"
  cleantmp; { echo "Task 2 Step 4, before S's second run"; df -m / | tail -1; } >> "$P/exec62/logs/df.log"; tail -n 1 "$P/exec62/logs/df.log"
  S --doc > "$P/exec62/s-b.txt" 2>&1                              # the doc tests
  { echo "Task 2 Step 4, right after S's second run"; df -m / | tail -1; } >> "$P/exec62/logs/df.log"; tail -n 1 "$P/exec62/logs/df.log"
  cleantmp; { echo "Task 2 Step 4, before S's third run"; df -m / | tail -1; } >> "$P/exec62/logs/df.log"; tail -n 1 "$P/exec62/logs/df.log"
  S --test '[!s]*' --test 's[!e]*' > "$P/exec62/s-c.txt" 2>&1     # every integration test but selfhost.rs
  { echo "Task 2 Step 4, right after S's third run"; df -m / | tail -1; } >> "$P/exec62/logs/df.log"; tail -n 1 "$P/exec62/logs/df.log"
  cat "$P/exec62/s-a.txt" "$P/exec62/s-b.txt" "$P/exec62/s-c.txt" | grep '^test result' | awk '{p += $4; f += $6; i += $8; n += 1} END {print p, f, i, n}'
  grep -c 'Running tests/selfhost.rs' "$P/exec62/s-c.txt"          # 0
  ```

  The last line but one prints the passed, failed and ignored tests and the
  `test result:` lines. From Task 2 on they gave `1310 1 8` in 114 to 125
  s, `2 0 0` in 2 s and `1548 0 2` in 187 to 191 s: `2860 1 10`, 116
  lines; the one failure is
  `net::tests::an_ipv6_connect_parks_on_its_first_poll_and_then_establishes`
  (this machine has no IPv6). A difference from an Expected is recorded in
  the ledger; a test failing that passes when run again alone is recorded
  as such.
- **The build.** Each "Run" step starts with the disk check, then `cargo
  build --locked --workspace`, which ends with `Finished`, then `cargo test
  --locked --workspace --no-run`, each a command of its own, so that no run
  holds a build. **`SH`** has a build of its own, `cargo test --locked
  --workspace --test selfhost --no-run`, and runs as the replay ran it,
  each line a command of its own, each step's own label and log in place
  of `Task 2 Step 4` and `sh-2.txt`:

  ```sh
  { echo "Task 2 Step 4, before the selfhost build"; df -m / | tail -1; } >> "$P/exec62/logs/df.log"; tail -n 1 "$P/exec62/logs/df.log"
  cargo test --locked --workspace --test selfhost --no-run
  cleantmp; { echo "Task 2 Step 4, before SH"; df -m / | tail -1; } >> "$P/exec62/logs/df.log"; tail -n 1 "$P/exec62/logs/df.log"
  SH > "$P/exec62/sh-2.txt" 2>&1
  { echo "Task 2 Step 4, right after SH"; df -m / | tail -1; } >> "$P/exec62/logs/df.log"; tail -n 1 "$P/exec62/logs/df.log"
  ```
- **The patches.** Each task's code is in patch blocks below, each marked
  `<!-- patch NAME -->` and fenced with four backticks. They are the split's
  commits, so apply them; do not retype them: `patch_block NAME`, which
  prints nothing. A blank line of a file's context is a line holding one
  space in a patch, as `git diff` writes it (2 in Task 1's code, 24 in Task
  3's, 7 in Task 4's): expected, not trailing whitespace an added line
  holds. The non-ASCII characters the patches add are `§` (Task 1's and
  Task 2's tests, Tasks 3 and 4), `—` (Task 4) and the Thai of the user's
  decisions (Task 4). A
  block that does not apply means the tree differs from the plan's: stop,
  and record why in the ledger.
- **The scripts.** Every script, and every commit's message, is written by
  a here-document at column 0, each in its own fenced block, into
  `$P/exec62/`: copy each block out by script, its line range checked at
  both ends (5.6b's ruling R1.1), or run it as it stands; never retype it.
- **Each task** is test first: Tasks 1 and 2 by their tests' patch, its run
  and the expected failure, then the code's patch, its run and the
  expected pass; Task 3 by its documents check, failing before the patch
  and passing after it; Task 4 by its records' checks. Tasks 1 and 2 then
  run their checks:
  - `cargo fmt --all -- --check`, which prints nothing;
  - `cargo clippy --locked --all-targets --all-features -- -D warnings`
    and `cargo clippy --locked --all-features --test selfhost -- -D
    warnings`, as CI runs them, each ending with `Finished` and no warning;
  - both again on CI's stable, Rust 1.100, in a target directory of their
    own: `CARGO_TARGET_DIR="$P/exec62/target-1100" cargo +1.100.0 clippy …`
    with each command's arguments.

  A difference from an `Expected:` is fixed in the smallest way and
  recorded in the ledger as a ruling, with its cost if wrong. Right after
  each task's 1.100 clippy (Task 1, Step 5; Task 2, Step 5, which comes
  after Task 2's suite), `rm -rf "$P/exec62/target-1100"` and the disk
  check.
- **CI's runs: waiting for them and reading them** (Task 5, Step 10; Task
  6). The main session never waits with a foreground `sleep`.
  - **Waiting.** For the pull request, the main session subscribes to its
    activity (`subscribe_pr_activity`) once it is open, and CI's results
    wake the session. For `main`'s run after the merge, it arms one
    scheduled check-in in this session (`send_later`) for about the run's
    time (#155's took 15 min), reads the run with `actions_get` (`method:
    get_workflow_run`) when it fires, and arms another if its `status` is
    not `completed`; or the user says when it is done.
  - **Finding the runs and their jobs.** A run's id comes from
    `actions_list` with `method: list_workflow_runs`, `resource_id` the
    workflow's file (`ci.yml`) and `workflow_runs_filter` `{branch,
    event}`: for the pull request the branch
    `claude/loving-archimedes-frtf5q-62` and `pull_request`, for `main`
    after the merge `main` and `push`; of the runs it lists, the one whose
    `head_sha` is the head's full 40 hex digits (`git rev-parse HEAD`, or
    `main`'s merged head), the newest if there are more. Its jobs, each
    with its id, name and conclusion, come from `actions_list` with
    `method: list_workflow_jobs` and `resource_id` the run's id (`perPage`
    100, so one page holds the 20); `actions_get` with `method:
    get_workflow_run` and the run's id gives its `status` and
    `conclusion`. The same list with `resource_id` `release.yml` shows
    that no Release run was made (decision 32).
  - **Reading the logs.** The main session does not pull whole job logs
    into its own context. A read-only helper agent, given the run's id and
    its jobs' ids (above), fetches each job log a check needs with
    `get_job_logs` (`job_id` the job's id, `return_content: true`,
    `tail_lines` 5000), into `$P/exec62/ci/`. The tool returns at most a
    log's last 5,000 lines: on #155 the three Test logs came back without
    their first lines (the set-up, the checkout, the toolchain, the cache
    and most of the build), and every step from `cargo test` on, its `test
    result:` lines with it, was whole; every other log was shorter and came
    back whole. The helper writes a summary, `$P/exec62/ci-<run>.txt`,
    `<run>` the run's id: each log's length and whether it was cut; each
    job's conclusion, the `test result:` counts summed for each Test job
    and the `stability` target's three tests on each system, the Selfhost
    job's `finished in` lines, the bootstrap's lines, the Playground job's
    printed figures, the MSRV job's steps and its cache step's warning, and
    the step lines Task 5, Step 10's Expected names; and each figure a cut
    log lost, named as lost. It writes nothing to GitHub. A check that
    reads a log is made against that summary.

## Review Focus

The inputs most likely to bite, most likely first. Each has its check in
the task that owns it:

1. **The documents' words drifting from the approved text** (S1: approving
   the spec approved the words). → Task 3's `docs62.py`: every full text
   byte for byte the spec's but P1's two sentences, P2's word and the
   contact, every edit exactly §3.7's, every link resolving; mutants D1 to
   D3; the review reads each document against §3.
2. **A promise the code does not keep** (spec §10 risk 1). → Task 3's 43
   promise checks against the built `nova` (exit codes row by row, `nova
   fmt`'s 2, `nova run` and `nova lsp`, `NOVA_INDEX` and `NOVA_HOME`,
   `dist/` and `init`); the prototype's two false sentences are P1's.
3. **Help that differs by system** (spec §10 risk 2): the snapshots are
   Linux's; `normalise` reads `\r\n` as `\n`, drops a line's trailing
   spaces and writes `nova` for `nova.exe`. → this pull request's CI on
   macOS and Windows (Task 5, Step 10); a difference beyond those goes to
   the user (decision 32).
4. **What the snapshot test lets through** (spec §4.3's gate). → mutants
   O1 to O10, S1 to S9, C1 to C6, N1 to N3, F1 to F3, each caught or passing
   as it must; the review reads `outline.rs` and `stability.rs` against
   §4.
5. **The conduct contact's privacy** (the spec's header). → Task 3's
   `contact62.py` (it never prints the address) and `docs62.py` (no
   placeholder left); Task 4's `recchk64.py` (the address in no record or
   message); the pull request's body checked (Task 5, Step 9).
6. **The records** (spec §9, rulings (a) to (c)): `main`'s commits only,
   citations that resolve, each note's day the commit's, no CI run named,
   the contact given, the reporting the user's switch. → Task 4's
   `cites64.py`, `recchk64.py` and `redate.sh --check`; Task 3's
   `redate.sh --check docs`; the review.
7. **CI green with the Expected counts,** each Test count up by the seven
   tests, Selfhost near its lines: → Task 5, Step 10; over a line goes to
   the user with the merge question.
8. **The user's parts and the merge, each on the user's word:** the
   contact before Task 1, asked with how to execute this plan, private
   reporting before the merge, the push and the merge. → the step before
   Task 0 and Task 3, Step 1; Task 5, Steps 9 to 11; Task 6.

## Decisions

The user's first (1 to 18), quoted as given: each option's name in Thai
ends "(แนะนำ)", "recommended"; the text after it says what was chosen. Then
the main session's rulings on the prototype's open items (19 to 21), then
the plan's (22 to 40), each departure from the spec marked **(differs)**.

1. **S1** (2026-11-29), "ผมร่างใน spec คุณอนุมัติ (แนะนำ)": the documents' full
   text drafted in the spec, approved with it (Task 3, byte for byte).
2. **S2,** "ความหมายคงเดิม ไม่ reuse (แนะนำ)": a released error code keeps its
   meaning and is never reused; codes may be added, split or retired.
3. **S3,** "เฉพาะ release ล่าสุด (แนะนำ)": only the latest release is supported;
   fixes from `main` in the next release; no release branches.
4. **S4,** "สิ่งที่เข้า/เปลี่ยนสัญญา (แนะนำ)": an RFC for breaking changes,
   language changes, new std modules and prelude names, new commands,
   manifest keys, format versions and editions; small additions by pull
   request, the snapshot diff their record.
5. **S5,** "มี 7 วันสำหรับ breaking (แนะนำ)": the next free number after 0001;
   Proposed, then Accepted, Declined, Withdrawn or Postponed, then
   Implemented or Superseded; the maintainer decides on the pull request;
   `docs/rfcs/template.md`; a breaking RFC open at least 7 days.
6. **S6,** ""2026" เดียว, กฎ edition ไป backlog (แนะนำ)": one edition, loose
   files at 2026, the next by RFC, its plumbing later.
7. **S7,** "เตือน + 2 minor + ลบใน major/edition (แนะนำ)": a warning at use,
   two minor releases' notice, removal only in a major or an edition.
8. **S8,** all four: "fmt: เปลี่ยนสไตล์เฉพาะ minor + แจ้ง (แนะนำ)", "dist/ และ
   init() ของ app.js (แนะนำ)", "env var ที่เขียนไว้ใน doc (แนะนำ)", "exit code
   0/1/2 เขียนใน policy (แนะนำ)": `nova fmt`'s style in a minor with notice;
   `dist/` and `init({ wasm, print })`; `NOVA_HOME` and `NOVA_INDEX`; the
   exit codes written; `nova parse` and the hidden flags outside.
9. **S9,** "ADR ของคุณ ใน minor เท่านั้น (แนะนำ)": 1.78; a raise only on the
   user's word, in an ADR, in a minor release, never a patch; an advisory
   forcing one means a prompt minor release.
10. **S10,** "6.6 hardening (แนะนำ)": R6, the MSRV job's `rust-cache` step,
    fixed in 6.6; 6.2 changes no workflow.
11. **S11,** "GitHub private reporting, ตอบ 7 วัน, embargo 90 วัน (แนะนำ)":
    GitHub's private vulnerability reporting, which the user switches on;
    an acknowledgement within 7 days; up to 90 days' embargo.
12. **S12,** "email ที่คุณจะให้ภายหลัง (แนะนำ)": an address the user gives
    before the commit (a placeholder in the spec); the Covenant v2.1
    summary kept.
13. **S13,** "insta ใน nova-cli + outline จาก nova-doc (แนะนำ)": a `pub fn` in
    `nova-doc` printing std's public signatures as text, insta snapshots
    in `nova-cli`'s tests, one per module, every `--help` whole, `nova.exe`
    as `nova`, no manifest or lock change (Tasks 1 and 2).
14. **S14,** "README + CONTRIBUTING + templates (แนะนำ)": a README section,
    `CONTRIBUTING.md`, the issue and pull request templates, a new
    `config.yml`, `crates/README.md` (Task 3).
15. **The spec,** "อนุมัติตามร่าง (แนะนำ)": approved as drafted (`c51d9b39`),
    with the recommendations it made itself (its §12's fifteen).
16. **The conduct contact's timing,** "ให้ทีหลัง ก่อน execute (แนะนำ)": the user
    gives the address before execution. The main session asks for it once,
    before Task 1, in the same message as the question of how to execute
    this plan, and writes `$P/exec62/conduct-contact.txt` (the main
    session's step before Task 0; decision 20).
17. **P1,** "แก้ถ้อยคำให้ตรงความจริง (แนะนำ)" ("make the wording match the
    truth", recommended): the two approved sentences the prototype found
    the code contradicting are corrected, nothing else in them changed:
    `docs/stability.md`'s "How the promise is held" (the WebAssembly suite
    runs on the three systems, the browser suites on Linux) and
    `CONTRIBUTING.md`'s `.snap.new` sentence (an `INSTA_UPDATE=always` run
    can leave an earlier one behind: delete any before committing).
    `docs62.py` (Task 3) holds both against the spec's text (amendment
    item 1).
18. **P2** (2026-11-30), "แก้เป็น "checks" (แนะนำ)" ("change it to
    'checks'", recommended): the approved `docs/stability.md:209` (the
    spec's `:317`) said "CI's MSRV job builds with Rust 1.78", but the job
    runs `cargo check --locked --workspace`; so the sentence P1 corrected
    now ends "and CI's MSRV job checks the workspace with Rust 1.78
    (`cargo check`)." No workflow changes. `docs62.py` holds it with P1's
    words, `cites64.py` its lines; ADR 0064's Status and §14 and the plan's
    note record it (`97885f56`), and so does amendment item 18.
19. **The main session's ruling (a), the CI run:** the records name no CI
    run of their own pull request, as 6.0's named none of theirs; they
    state the local figures; CI's run is in the pull request's body and the
    ledger. The prototype's `<CI_RUN>` placeholder and its sentence are
    gone from ADR 0064 §13 and the plan's note (`4ad3f336`), and Task 4's
    `recchk64.py` fails on one.
20. **The main session's ruling (b), the conduct contact:** the user gives
    it before execution, asked once by the main session before Task 1 with
    the question of how to execute this plan (decision 16); the main
    session writes it to `$P/exec62/conduct-contact.txt`, one line with a
    final newline, and Task 3 fills `<CONDUCT_CONTACT>` from that file with
    `contact62.py` (this plan names the file, never the address; Task 3,
    Step 1 stops unless the file holds one line, counted with `grep -c
    ''`, which counts a last line with or without its newline); then
    `docs62.py` checks that no `<CONDUCT_CONTACT>` is left outside
    `docs/superpowers` (the spec and this plan name the placeholder by
    design). The records say the contact is given, by the user, before the
    documents' commit (ADR 0064 §10 and §15, the plan's note);
    `CODE_OF_CONDUCT.md` keeps the placeholder in the split.
21. **The main session's ruling (c), private vulnerability reporting:** the
    records say the user switches it on, and that `SECURITY.md`'s channel
    works once it is on, not that it is on (ADR 0064 §15, the plan's note,
    the master spec's Phase 6 note). Before the merge the main session asks
    the user whether it is on and records the answer in the ledger (Task 5,
    Step 11); spec §13's gate is met either way, by the switch or by the
    records naming it the user's to do before `1.0.0`.
22. **The cut, four tasks, one commit each, with §8's subjects** **(differs)**
    (spec §8 orders 3, 4, 5, 6, 7: the review's fixes, 6, before the
    records, 7): Task 1, `Site::outline` (§8's 3); Task 2, the snapshot
    tests (4); Task 3, the documents (5); Task 4, the records (7); then the
    review's fixes (6), Task 5, Step 8, after the records, as 6.1 ordered
    them: the review reads the records with the code, so its fixes come
    last, and a fix that changes what ADR 0064 or a note says, or moves a
    line the ADR cites, updates them in the same commit, the records'
    checks run again against the records' own day (decision 29). The split
    holds Tasks 1 and 2's tests and code apart, six commits. The documents
    come after the snapshots, so every path they name exists when they
    land.
23. **Task 1's tests patch** is `outline.rs`'s module doc and its four
    unit tests alone, and `lib.rs`'s `mod outline;`: the library builds
    (the module is its doc and its tests), and the unit tests' build fails
    on what the code patch adds: `plain` and the type `Outline` not found
    (E0425), `outline` no method of `Site` (E0599). The code patch adds
    the rest of `outline.rs` and `pub use outline::Outline;`.
24. **Task 2's tests patch** is `stability.rs` alone: under `CI=1`, with no
    snapshot, tests 1 and 2 fail naming all 22 and 21 pages and write
    nothing; test 3, `the_usage_line_names_nova`, passes at once, since
    `normalise` is written with it: its failure is shown by mutants N1 and
    N2 (spec §5). The code patch is the 43 snapshots.
25. **Task 3's test is its documents check, `docs62.py`,** which fails
    before the patch (14 failures: four files missing, ten differing) and
    passes after it and the contact's fill. It compares each full text
    with its fence in the spec at `c51d9b39` byte for byte, but P1's two
    sentences (decision 17), the first with P2's word (decision 18), and
    the contact; each edit with §3.7's;
    README's dated note whatever day it carries (`redate.sh` checks the
    day); and every link (19 relative, 8 on the repository's `blob/main`,
    the others listed, never fetched). The 43 promise checks
    (`promises62.py`, the prototype's) run there too, against the built
    `nova`, with no network; and `release_manifests.rs`, which reads the
    crates' READMEs, passes.
26. **The split's fixes to the prototype** **(differs)** (spec §4.2, §4.3,
    §5): (a) `76a3f487`: the prototype's tree did not apply silently:
    insta trims only the end of a snapshot (its `normalize`), so clap's
    blank line of ten spaces among `nova check --help`'s possible values
    stayed inside `help_check`'s snapshot, and insta ends the empty page's
    snapshot, `std::fmt`'s, with a blank line; `git apply` reported both.
    `normalise` now drops each line's trailing spaces, which test 3 checks
    (mutant N2), so that line is empty; `stability__std_fmt.snap` ends with
    its header, which insta reads as the same empty snapshot (it joins the
    lines after the header) and rewrites only when forced to
    (`INSTA_UPDATE=force`, or the deprecated `INSTA_FORCE_UPDATE=1`). (b)
    `4ad3f336`: the records after rulings (a)
    to (c), with (a)'s figures. (c) `58b3d76e`: the replay's mutants found
    that `Site::outline` leaving its pages unsorted failed no test (std's
    site and the sample site hold their pages in title order already); the
    first unit test now also reverses the sample site's packages and finds
    the same titles (mutant O7). (d) `ca0c8f23`: ADR 0064 and the plan's
    note count it. Then, after the first fact-check: (e) `97885f56`, P2
    (decision 18); (f) `45b69a62`, ADR 0064 §13 says which figures are part
    1's (2026-11-29) and which the split's and its replay's (2026-11-30),
    and gives the plan's 38 mutants. Then, after the second fact-check:
    (g) `28780519`, the plan's note gives the plan's 38 mutants, not part
    1's 22; (h) `47502258`, ADR 0064 §13 names for each row when its
    figure was taken (in part 1, after P1, after the split). `cites64.py`
    and `recchk64.py` pass after each.
27. **The plan's commit** (§8's 2): this file, at the path `PLAN` names,
    and the spec's dated amendment of 2026-11-29 appended to the spec,
    `Plan Phase 6.2: the stability policy, the RFC process, the MSRV policy
    and SECURITY.md`, §8's subject. The branch is `c51d9b39` and that
    commit; the executor's directory `$P/exec62/`, the ledger
    `$P/ledger-62.md`, the env file `$P/env62-exec.sh`. The amendment is
    dated as this plan's name is, as 6.1's was, though part 2's records,
    the main session's rulings, P2, the split, its replay and the fix
    passes after the first and second fact-checks came the day after, as
    its first paragraph says.
28. **The mutants** (Task 5, Step 5): 38, each one edit (or two in one
    file, C2, C6 and S9) or one snapshot file added or deleted, run one at a
    time by `mutrun.py` at the last commit, each running only the tests or
    checks of its kind: the outline's (O1 to O10) its four unit tests and
    the stability test; std's (S1 to S9), the command's (C1 to C6), the
    test's own (N1 to N3) and the snapshot files' (F1 to F3) the stability
    test, under `CI=1`; the documents' and records' (D1 to D3, R1 to R4)
    `docs62.py` with the contact, `cites64.py`, `recchk64.py` and
    `redate.sh --check records`. 35 are caught, each by exactly the
    expected tests or checks, and 3 pass as they must (S7, a std doc
    comment changed; S8, a declaration reformatted; S9, two std items
    reordered, the prototype's, spec §4.3's "items reordered"); none is
    accepted. `recchk64.py` fails on any file outside the four records
    (its files rule), so it catches D1 to D3 and R1 too. **What no test
    holds:** `pub use outline::Outline;` (the type is reached through
    `outline()`, so dropping the re-export breaks nothing that compiles
    here); `help`'s checks that `nova --help` exits 0 and writes nothing to
    standard error (no command's `--help` does otherwise); the check that
    no `nova.exe` is left (Windows only); the help texts on macOS and
    Windows (CI only, spec §7); the links `docs62.py` lists without
    fetching; `std/dom`, which no page of std's documentation holds until
    6.7a documents it, though `docs/stability.md` promises it on
    WebAssembly; and which target has a module (`ui::ssr` native only,
    `dom` WebAssembly only, as E0092's tests hold), which no outline shows
    (ADR 0064 §12, spec §10 risk 4).
29. **The records' day:** each note and the ADR take the day of the commit
    that writes them (spec §9): README's note Task 3's, `redate.sh docs`;
    ADR 0064's Status, the plan's note and the master spec's two notes
    Task 4's, `redate.sh records`; each found by its words and rewritten,
    every history date as written (the user's decisions and part 1's
    measurements of 2026-11-29, the user's ruling P2 and the split's of
    2026-11-30, RFC 0001's 2026-10-17), with `--check`. The
    CHANGELOG's entries carry no day. **The review's fixes do not re-date
    the records:** Task 5, Step 8 reads each day from the file (ADR 0064's
    Status, README's note) and checks against it, never against the clock.
30. **What runs where.** Tasks 1 and 2: the suite in three runs, `SH`, fmt
    and both clippy commands on two toolchains. Task 3 changes no file a
    build reads: its checks are the documents', the promises',
    `release_manifests.rs` (the crates' READMEs) and fmt. Task 4 changes
    no file a build or a test reads: its checks are the records' and fmt.
    So their suite is Task 2's, run once more at the last commit with
    `RUST_BACKTRACE=1` exported (Task 5, Step 2); there too `SH` (Step 3)
    and Rust 1.78 with the lock (Step 4).
31. **The disk** (Global Constraints): every reading at least 6,451 MiB,
    any reading under it a stop; `cleantmp` before each of `S`'s three runs
    and before `SH`; the disk check before each build and each run, and
    logged right after each run of `S` and each `SH`; at least 8,900 MiB
    before `S`'s third run, which makes about 2.4 GB of the tests' fixed
    directories, else `target-1100` removed and `dedup.py` run, else a stop
    for the main session; `target-1100` removed right after Task 1's 1.100
    clippy and again after Task 2's, which runs after Task 2's suite. The
    first replay read 6,047 and then 6,110 MiB right after a third run,
    under the floor. The second came although `cleantmp` had run before the
    suite (8,564 MiB before its first run, 8,506 after it, 6,110 after the
    third), so `cleantmp` alone does not keep the floor: the third run's
    2.4 GB from a start under about 8,900 MiB breaks it, which the 8,900
    rule and the checks right after each run answer. The third replay's
    lowest reading was 6,992 MiB, right after a third run that began at
    9,388. Each step that builds writes the check as a command in its own
    block, just before each build, and the Conventions' blocks for `S` and
    `SH` hold theirs: a walk of every step by script
    (`$P/plan62/scripts/g3walk.py`) found each of the plan's 61 build
    lines, in 31 groups, after a check in the same step.
32. **CI's Expected for this pull request** (Task 5, Step 10): #155's
    figures (run 46235401758), each Test count up by the seven new tests
    and one more `test result:` line (the `stability` target's): 20 jobs;
    Test `2861/0/10`, `2861/0/9`, `2838/0/9` with 116 `test result:` lines
    (#155: `2854/0/10`, `2854/0/9`, `2831/0/9`, 115); the `stability`
    target's 3 passed on each system; Selfhost 71, 69 and 65 passed under
    80, 100 and 110 s (#155: 60.74, 73.83, 89.71), the user asked past a
    line; the Playground job's sizes #155's and its times under their
    limits; the MSRV job's two checks clean, its `rust-cache` warning
    recorded, not a failure (R6, for 6.6, S10); **no Release run**
    (`release.yml`'s pull-request paths name none of 6.2's files). **A help
    snapshot that differs on macOS or Windows** **(differs)** (spec §7 has
    "a difference beyond `nova.exe`" fixed in the review's fixes): it shows
    only in this pull request's CI, after the push, and the review's fixes
    are committed before the push (decision 33), after which nothing is
    amended without the user's word. So the difference goes to the user
    with the helper's text, and its fix is a forward commit on their word,
    `6.2: the help snapshots on macOS and Windows`, its message written by
    a here-document with the two trailer lines (`msg-62-snapfix.txt`), test
    first (the snapshot, or `normalise` with a case in test 3), with these
    re-run, each build after the disk check: the stability test under
    `CI=1` and plain (`3 passed`, nothing written), the outline's unit
    tests, fmt, and both clippy commands on the local stable and on Rust
    1.100 (`+1.100.0`, its target directory made and removed);
    `cites64.py`, its `stability.rs` rows moved with any line; ADR 0064 §12
    (`normalise`'s rules) and §14 (the departure) brought up to date in the
    same commit; `redate.sh --check records` with the records' own day; and
    `recchk64.py` with the commit's message (`BASE64` Task 3's commit, its
    files rule naming the code and snapshot files, judged in the ledger).
    After the commit, the mutants it touches, each with its guard: N1 and
    N2 if `normalise` changes, S1 to S9 and C1 to C6 if a snapshot changes,
    O1 to O10 if `outline.rs` changes. Then the push, on their word, and CI
    again (Task 5, Step 10).
33. **The review** (§8's commit 6): one fresh read-only review of the
    branch against the spec, its amendment and this plan, then one fix
    pass, committed as `6.2: the review's fixes` before any push; if the
    review asks for nothing, no commit. Its findings and what was done go
    in the ledger. After any fix, `docs62.py`, `cites64.py`, `recchk64.py`
    (with `BASE64` Task 3's commit, and the fix commit's message, written
    first) and both `redate.sh --check` with the records' own days run
    again; after a fix to a file a build reads, the build, the suite, `SH`,
    fmt and both clippy commands too, on the local stable and on 1.100.0,
    which the pull request's body ticks. Then the fix is committed, so the
    tree is clean; `mutants.py` is brought up to date for any mutant whose
    old text the fix changed, each change in the ledger; and the mutants
    the fix touches run again with `BASE64` Task 4's commit (`mutrun.py`
    reads it from the environment), the documents' and records' with
    `BASE64=HEAD` if the fix changed a file outside the four records (Task
    5, Step 8): no temporary commit, no `git reset`. The pull request's
    body takes its figures from the last runs.
34. **The pull request,** "Phase 6.2: the stability policy, the RFC
    process, the MSRV policy and SECURITY.md" (spec §8's title), on the
    user's word: the template's headings (6.2's own "Stability" among
    them), ticking only what has run, no local path, no person, no model
    identifier, no conduct contact, ending with the two lines Task 5, Step
    9 gives. After the push nothing is amended or force-pushed without the
    user's word.
35. **The user's parts** (spec §13): the conduct contact, asked by the main
    session before Task 1, with the question of how to execute this plan,
    and written to the file (decision 20); private
    vulnerability reporting, asked before the merge (decision 21); the
    push and the merge.
36. **The merge** by rebase, on the user's word, pinned to the head with
    `expectedHeadSha`, the head's full 40 hex digits, after `main` is
    fetched and found at `fcab9506`, the branch's base (6.0's ruling R8: if
    `main` moved, stop and ask the user); then Task 6: `main`'s CI accepted
    by its conclusion and its tree, the checks on `main`, and spec §13's
    gate, each for the user.
37. **The prototype's records stay its own:** ADR 0064 holds the
    prototype's local figures, the split's fixes and its mutants as
    measured; this pull request's run decides the gate (spec §13), and Task
    6 records it in the ledger, not in the records (decision 19).
38. **Where the spec proved wrong or open,** each in the amendment: P1's
    two sentences (item 1) and P2's word (18), clap's wrapping (2), `nova
    run`'s process (3), the records' departures from §9's text (9: the
    CHANGELOG's added sentence, its second bullet under `### Added` and its
    `### Changed` bullet; the master spec's §1.9 note's first sentence
    reworded and its two added sentences, on the only edition and on the
    two exceptions; the master spec's second note, under Phase 6's list;
    and the plan's note without §9's "CI's run"), insta's trailing
    whitespace (12), the pages' order untested (13), the cut (14).
39. **The tests' first failures** are each seen in the replay: Task 1's
    eleven compiler errors, Task 2's two failing tests under `CI=1`, Task
    3's fourteen documents failures; Task 4's checks pass on a records
    patch the replay also broke (mutants R1 to R4).
40. **`dedup.py`** is 6.1's final one (it keeps every executable cargo
    names for this plan's commands, by `--message-format=json`), with this
    plan's narrower selections in place of 6.1's; no other cleaning of
    `target/` is done.

### Before Task 0: the user's answers (the main session's step)

The main session does this itself, before any task runs; it is no
subagent's step, and the one moment this plan asks for the contact (Task
3, Step 1 only checks the file, and asks again only if it is wrong).

- [ ] **Step 1: One message, two questions.** The main session asks the
  user, in one message, how to execute this plan (subagent-driven, which
  its header recommends, or inline) and for the conduct contact
  `CODE_OF_CONDUCT.md` will name (decisions 16 and 20, the user's
  "ให้ทีหลัง ก่อน execute (แนะนำ)": before execution). Nothing starts until
  the user has answered both.
- [ ] **Step 2: The file.** From the answer, the main session writes the
  address to `$P/exec62/conduct-contact.txt` (`$P` the scratch
  directory, as the env file will have it), one line with a final
  newline and nothing else (`mkdir -p "$P/exec62"`, then `printf '%s\n'`
  with the address, redirected to the file, a command that prints
  nothing), then, each a command of its own:

  ```sh
  test -s "$P/exec62/conduct-contact.txt" && grep -c '' "$P/exec62/conduct-contact.txt"
  tail -c 1 "$P/exec62/conduct-contact.txt" | od -An -tx1 | grep -c 0a
  ```

  Expected: `1` (one line; `grep -c ''` counts a last line with or without
  its newline) and `1` (the final newline). If the second prints `0`, the
  file has no final newline: the main session appends one (`printf '\n'
  >> "$P/exec62/conduct-contact.txt"`) and runs both again. A file that
  holds only a newline passes both and is no address: `contact62.py`
  stops on it ("missing or empty", Task 3, Step 4), and the main session
  writes the file again from the user's answer. Neither check prints the
  address, and no step does; Task 0, Step 5 records that the user gave it
  and the execution style they chose, never the address.

### Task 0: The baseline

**Files:** none in the repository. `$P/env62-exec.sh`, `$P/exec62/`,
`$P/ledger-62.md`.

- [ ] **Step 1: The env file, and the disk's script.** Write
  `$P/env62-exec.sh` with the Conventions' text, `P` and the repository's
  path filled in; `bash -n` it; then, in every tool call from here on,
  `source "$P/env62-exec.sh"` first. It prints nothing; `grep nova-limit
  /proc/self/cgroup` prints `N:pids:/nova-limit`. Then `dedup.py`, which
  the disk check calls for when `S`'s third run would start under 8,900
  MiB (Global Constraints):

```sh
cat > "$P/exec62/dedup.py" <<'NOVA_62_EOF'
#!/usr/bin/env python3
"""dedup.py [--dry-run]: the disk's script (Global Constraints), 6.1's
final one with 6.2's selections, run from the repository's root after the
build (Conventions), between commands, never while one runs. It asks
cargo which executables this plan's commands use, by running each again
with `--no-run` (for a test) and `--message-format=json`: the build's
three, `cargo test --locked --workspace --no-run`, the same with `--test
selfhost` and `cargo build --locked --workspace` (run last, so that
target/debug's binaries are its own after, as after the build); and the
plan's narrower selections, whose features may differ, so their
executables' hashes may: `--test stability` (Task 2, the mutants),
`--test release_manifests` (Task 3) and `--lib` (Task 1's unit tests, the
outline's mutants), each only once its tests exist. Each names every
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
$EXEC/logs/dedup.log ($EXEC is $P/exec62 unless set); it prints how many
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
    T + ["--test", "stability", "--no-run"],
    T + ["--test", "release_manifests", "--no-run"],
    T + ["--lib", "--no-run"],
    ["cargo", "build", "--locked", "--workspace"],
]
EXEC = os.environ.get("EXEC", f"{P}/exec62")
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
NOVA_62_EOF
```

- [ ] **Step 2: The branch and the disk.** `git log --oneline -2` shows this
  plan's commit on `c51d9b39`; `git status --short` prints nothing; `rustup
  toolchain list` lists `1.78.0` and `1.100.0`; `node -v` is v22 (the
  replay's v22.23.4). The disk check, the log's first line:

  ```sh
  { echo "Task 0 Step 2, the start"; df -m / | tail -1; } >> "$P/exec62/logs/df.log"; tail -n 1 "$P/exec62/logs/df.log"
  ```

  Expected: at least 6,451 MiB.
- [ ] **Step 3: The build.** Each a command of its own:

  ```sh
  { echo "Task 0 Step 3, before the baseline's build"; df -m / | tail -1; } >> "$P/exec62/logs/df.log"; tail -n 1 "$P/exec62/logs/df.log"
  cargo build --locked --workspace
  cargo test --locked --workspace --no-run
  { echo "Task 0 Step 3, after the build"; df -m / | tail -1; } >> "$P/exec62/logs/df.log"; tail -n 1 "$P/exec62/logs/df.log"
  ```

  Expected: each build `Finished`; each reading at least 6,451 MiB.
- [ ] **Step 4: The suite at the base.** `S` in three runs, then `SH >
  "$P/exec62/sh-0.txt" 2>&1` with its build, each as the Conventions'
  block writes it, with this step's labels: `cleantmp` and the disk check
  before each run and before the selfhost build, the check again right
  after each run. Expected, as the first replay ran it (the base
  was run once): `1306 1 8` (122 s), `2 0 0` (2 s) and `1545 0 2` (206
  s): `2853 1 10 115`, the IPv6 test the one failure; `SH`: `71 passed; 0
  failed; 3 ignored`, `finished in` about 187 s (187.30 s). Then
  `cleantmp`.
- [ ] **Step 5: The ledger.** Start `$P/ledger-62.md` with the date, the
  branch's head, the toolchains (`rustc -V` of stable, 1.100.0 and 1.78.0),
  `node -v`, the CPUs, the disk, and Steps 3 and 4's figures; and that the
  user chose the execution style and gave the conduct contact (the step
  before Task 0), never the address.

### Task 1: `Site::outline`, a page's public signatures as plain text

**Files:** create `crates/nova-doc/src/outline.rs`; modify
`crates/nova-doc/src/lib.rs`.

- [ ] **Step 1: The message.**

```sh
cat > "$P/exec62/msg-62-t1.txt" <<'EOF'
nova-doc: Site::outline, a page's public signatures as plain text

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

- [ ] **Step 2: The tests, and their failure.** `patch_block t1-tests`
  (the block below), then:

  ```sh
  { echo "Task 1 Step 2, before the build"; df -m / | tail -1; } >> "$P/exec62/logs/df.log"; tail -n 1 "$P/exec62/logs/df.log"
  cargo build --locked --workspace
  cargo test --locked --workspace --no-run > "$P/exec62/t1-fail.txt" 2>&1; echo "exit $?"
  grep -E '^error(\[E[0-9]+\])?:' "$P/exec62/t1-fail.txt" | sort | uniq -c
  ```

  Expected: the build `Finished` (the library's `outline` module is its
  doc and its tests); `exit 101`; and the `grep`, on the local stable
  (1.97), exactly:

  ```
        1 error: could not compile `nova-doc` (lib test) due to 11 previous errors; 1 warning emitted
        6 error[E0425]: cannot find function `plain` in this scope
        2 error[E0425]: cannot find type `Outline` in this scope
        3 error[E0599]: no method named `outline` found for struct `model::Site` in the current scope
  ```

  The one warning is `warning: unused import: `super::*`` at
  `crates/nova-doc/src/outline.rs:8:9`: the tests' `use super::*;` finds
  nothing until the code patch. `nova-doc`'s unit tests are the one unit
  that fails, so these four lines are all, however far cargo got with the
  others (decision 23).

<!-- patch t1-tests -->
````diff
diff --git a/crates/nova-doc/src/lib.rs b/crates/nova-doc/src/lib.rs
index b3e8e887..46d8777b 100644
--- a/crates/nova-doc/src/lib.rs
+++ b/crates/nova-doc/src/lib.rs
@@ -7,6 +7,7 @@ mod highlight;
 mod links;
 mod markdown;
 mod model;
+mod outline;
 mod render;
 mod search;
 mod signature;
diff --git a/crates/nova-doc/src/outline.rs b/crates/nova-doc/src/outline.rs
new file mode 100644
index 00000000..6940c3a7
--- /dev/null
+++ b/crates/nova-doc/src/outline.rs
@@ -0,0 +1,140 @@
+//! A site's public API as plain text, one page at a time: what the
+//! stability snapshot tests hold (spec
+//! `docs/superpowers/specs/2026-11-29-phase-6-2-the-stability-policy-design.md`
+//! §4.1).
+
+#[cfg(test)]
+mod tests {
+    use super::*;
+    use crate::model::{document_package, sample_site, Failure};
+    use std::path::{Path, PathBuf};
+
+    /// A fresh, empty directory with a fixed name, so each run replaces the
+    /// last.
+    fn fresh(name: &str) -> PathBuf {
+        let dir = std::env::temp_dir().join(format!("nova-doc-outline-{name}"));
+        let _ = std::fs::remove_dir_all(&dir);
+        std::fs::create_dir_all(dir.join("src")).unwrap();
+        dir
+    }
+
+    /// The outline of the library `lib` in a package written to `dir`, by
+    /// its pages' titles.
+    fn outline_of(dir: &Path, lib: &str) -> Vec<Outline> {
+        std::fs::write(
+            dir.join("nova.toml"),
+            "[package]\nname = \"shapes\"\nversion = \"0.1.0\"\nedition = \"2026\"\n",
+        )
+        .unwrap();
+        std::fs::write(dir.join("src/lib.nova"), lib).unwrap();
+        match document_package(dir) {
+            Ok(d) => d.site.outline(),
+            Err(Failure::Diagnostics { db, diagnostics }) => panic!(
+                "{}",
+                nova_diagnostics::render::render_to_string(&db, &diagnostics)
+            ),
+            Err(Failure::Other(why)) => panic!("{why}"),
+        }
+    }
+
+    fn page<'o>(outline: &'o [Outline], title: &str) -> &'o str {
+        &outline
+            .iter()
+            .find(|o| o.title == title)
+            .unwrap_or_else(|| panic!("no page {title}"))
+            .text
+    }
+
+    #[test]
+    fn the_sample_sites_pages_in_order() {
+        let outline = sample_site().outline();
+        let titles: Vec<&str> = outline.iter().map(|o| o.title.as_str()).collect();
+        assert_eq!(titles, ["app", "app::util", "std", "std::core"]);
+        // Sorted whatever order the site holds its packages in.
+        let mut site = sample_site();
+        site.packages.reverse();
+        let again: Vec<String> = site.outline().into_iter().map(|o| o.title).collect();
+        assert_eq!(again, titles);
+        // A field, its link dropped, then the note for the private ones.
+        assert_eq!(
+            page(&outline, "app"),
+            "pub record Point\n  pub x: Int\n  (private fields)\n"
+        );
+        assert_eq!(page(&outline, "app::util"), "");
+        // The builtin, `-&gt;` decoded, then the primitive.
+        assert_eq!(
+            page(&outline, "std"),
+            "fn println(String) -> ()\nprimitive Int\n"
+        );
+        assert_eq!(page(&outline, "std::core"), "");
+    }
+
+    #[test]
+    fn a_signature_is_its_text_on_one_line() {
+        // Tags dropped, the five entities decoded, `&amp;` last.
+        assert_eq!(
+            plain(
+                "<span class=\"kw\">pub</span> <a href=\"../a.html#x\">Vec</a>&lt;T&gt; \
+                 &quot;&#39;&amp;lt;&quot;"
+            ),
+            "pub Vec<T> \"'&lt;\""
+        );
+        // Nothing after an opening bracket or before a closing one, a
+        // comma before a closing bracket dropped, one space elsewhere.
+        assert_eq!(
+            plain("fn far(\n    self,\n    to: Int,\n) -&gt; Int"),
+            "fn far(self, to: Int) -> Int"
+        );
+        assert_eq!(plain("impl&lt;\n  T,\n&gt; [T] {\n}"), "impl<T> [T] {}");
+        assert_eq!(
+            plain("fn f&lt;T&gt;(x: T) -&gt; T\n    where T: Show,\n    T: Eq"),
+            "fn f<T>(x: T) -> T where T: Show, T: Eq"
+        );
+        assert_eq!(plain("f(\n\ta,\n\tb\n)"), "f(a, b)");
+        // A string keeps its spaces.
+        assert_eq!(
+            plain("const S: String = <span class=\"lit\">&quot;a  b&quot;</span>"),
+            "const S: String = \"a  b\""
+        );
+    }
+
+    const SHAPES: &str = "/// A rectangle.\npub record Rect {\n    pub w: Int,\n    pub h: Int,\n}\n\nimpl Rect {\n    /// Its area.\n    pub fn area(self) -> Int { self.w * self.h }\n\n    /// A square.\n    pub fn square(\n        side: Int,\n    ) -> Rect {\n        Rect { w: 1, h: 1 }\n    }\n}\n\n/// What can be measured.\npub trait Measure {\n    /// The size.\n    fn size(self) -> Int\n\n    /// Twice the size.\n    fn double(self) -> Int { self.size() * 2 }\n}\n\nimpl Measure for Rect {\n    fn size(self) -> Int { self.area() }\n}\n\nimpl Rect {\n    /// Its width.\n    pub fn width(self) -> Int { self.w }\n}\n\n/// A shape.\npub type Shape =\n    | Square(Int)\n    | Circle(Float)\n\nimpl Int {\n    /// Twice it.\n    pub fn doubled(self) -> Int { self * 2 }\n}\n";
+
+    #[test]
+    fn a_page_sorts_its_items_methods_and_impls() {
+        let dir = fresh("sorted");
+        let outline = outline_of(&dir, SHAPES);
+        assert_eq!(
+            page(&outline, "shapes"),
+            "pub trait Measure\n  fn double(self) -> Int\n  fn size(self) -> Int\n  \
+             impl Measure for Rect\n\
+             pub record Rect\n  pub w: Int\n  pub h: Int\n  \
+             impl Measure for Rect\n  \
+             impl Rect\n    pub fn area(self) -> Int\n    pub fn square(side: Int) -> Rect\n  \
+             impl Rect\n    pub fn width(self) -> Int\n\
+             pub type Shape\n  Square(Int)\n  Circle(Float)\n\
+             impl Int\n  pub fn doubled(self) -> Int\n"
+        );
+        // std's pages are there too, and its front page first among them.
+        let titles: Vec<&str> = outline.iter().map(|o| o.title.as_str()).collect();
+        assert_eq!(titles[..3], ["shapes", "std", "std::bytes"]);
+        let front = page(&outline, "std");
+        assert!(front.contains("\nprimitive Int\n"), "{front}");
+        assert!(front.contains("\n  impl Int\n    pub fn "), "{front}");
+    }
+
+    #[test]
+    fn a_doc_change_leaves_the_outline_and_a_type_change_does_not() {
+        let dir = fresh("changes");
+        let before = page(&outline_of(&dir, SHAPES), "shapes").to_string();
+        let docs = SHAPES.replace("/// Its area.", "/// Its area, in square units.");
+        assert_eq!(page(&outline_of(&dir, &docs), "shapes"), before);
+        let typed = SHAPES.replace("side: Int,", "side: Float,");
+        let after = page(&outline_of(&dir, &typed), "shapes").to_string();
+        assert_ne!(after, before);
+        assert!(
+            after.contains("    pub fn square(side: Float) -> Rect\n"),
+            "{after}"
+        );
+    }
+}
````

- [ ] **Step 3: The code.** `patch_block t1-code` (the block below).

<!-- patch t1-code -->
````diff
diff --git a/crates/nova-doc/src/lib.rs b/crates/nova-doc/src/lib.rs
index 46d8777b..c332bea4 100644
--- a/crates/nova-doc/src/lib.rs
+++ b/crates/nova-doc/src/lib.rs
@@ -17,6 +17,7 @@ pub use doctest::{package_doc_tests, std_doc_tests, DocTest, Origin};
 pub use links::{check_links, BrokenLink};
 pub use markdown::{classify, code_blocks, hidden, hide_lines, Block, CodeBlock, CodeLine};
 pub use model::{document_package, document_std, Documented, Failure, Site};
+pub use outline::Outline;
 pub use write::{write_site, WriteError, MARKER};
 
 /// The site's stylesheet: its light and dark themes (spec §10.2).
diff --git a/crates/nova-doc/src/outline.rs b/crates/nova-doc/src/outline.rs
index 6940c3a7..7c99f38c 100644
--- a/crates/nova-doc/src/outline.rs
+++ b/crates/nova-doc/src/outline.rs
@@ -3,6 +3,164 @@
 //! `docs/superpowers/specs/2026-11-29-phase-6-2-the-stability-policy-design.md`
 //! §4.1).
 
+use crate::model::{Impl, Item, Member, MemberKind, Module, Package, Site};
+
+/// One page of a site's public API as plain text: what the stability
+/// snapshot tests hold (6.2).
+pub struct Outline {
+    /// The page's title: `std` for std's front page (its builtin
+    /// functions and primitive types), else the module's, `std::core`
+    /// or `app::util`.
+    pub title: String,
+    /// The page's public signatures, one a line, in a fixed order, with
+    /// no docs.
+    pub text: String,
+}
+
+impl Site {
+    /// Every page's public API, as plain text, sorted by title.
+    pub fn outline(&self) -> Vec<Outline> {
+        let mut pages = Vec::new();
+        for p in &self.packages {
+            if p.std {
+                pages.push(Outline {
+                    title: p.name.clone(),
+                    text: front(p),
+                });
+            }
+            for m in &p.modules {
+                pages.push(Outline {
+                    title: m.qual.clone(),
+                    text: module(m),
+                });
+            }
+        }
+        pages.sort_by(|a, b| a.title.cmp(&b.title));
+        pages
+    }
+}
+
+/// std's front page: its builtins, sorted, then its primitive types,
+/// sorted, each with its impls.
+fn front(p: &Package) -> String {
+    let mut out = String::new();
+    let mut builtins: Vec<(&str, String)> = p
+        .builtins
+        .iter()
+        .map(|b| (b.name, plain(&b.signature)))
+        .collect();
+    builtins.sort();
+    for (_, signature) in builtins {
+        line(&mut out, 0, &signature);
+    }
+    let mut primitives: Vec<_> = p.primitives.iter().collect();
+    primitives.sort_by_key(|pr| pr.name);
+    for pr in primitives {
+        line(&mut out, 0, &format!("primitive {}", pr.name));
+        impls(&mut out, 2, &pr.impls);
+    }
+    out
+}
+
+/// A module's page: its items sorted by name, then kind, each with its
+/// members and impls two spaces in; then its impls on other types.
+fn module(m: &Module) -> String {
+    let mut out = String::new();
+    let mut items: Vec<&Item> = m.items.iter().collect();
+    items.sort_by(|a, b| (&a.name, a.kind.word()).cmp(&(&b.name, b.kind.word())));
+    for item in items {
+        line(&mut out, 0, &plain(&item.signature));
+        // Fields and variants in their order; a trait's associated types,
+        // then its methods, each sorted.
+        let of = |kind: MemberKind| item.members.iter().filter(move |m| m.kind == kind);
+        for m in of(MemberKind::Field).chain(of(MemberKind::Variant)) {
+            line(&mut out, 2, &plain(&m.signature));
+        }
+        for kind in [MemberKind::AssocType, MemberKind::Method] {
+            for signature in sorted(of(kind)) {
+                line(&mut out, 2, &signature);
+            }
+        }
+        if item.hidden_fields {
+            line(&mut out, 2, "(private fields)");
+        }
+        impls(&mut out, 2, &item.impls);
+    }
+    impls(&mut out, 0, &m.other_impls);
+    out
+}
+
+/// `members`' signatures, sorted by name, then signature.
+fn sorted<'m>(members: impl Iterator<Item = &'m Member>) -> Vec<String> {
+    let mut named: Vec<(&str, String)> = members
+        .map(|m| (m.name.as_str(), plain(&m.signature)))
+        .collect();
+    named.sort();
+    named.into_iter().map(|(_, signature)| signature).collect()
+}
+
+/// `impls`, sorted by header, then methods: each header `depth` spaces
+/// in, its methods, sorted, two more.
+fn impls(out: &mut String, depth: usize, impls: &[Impl]) {
+    let mut blocks: Vec<(String, Vec<String>)> = impls
+        .iter()
+        .map(|i| (plain(&i.header), sorted(i.methods.iter())))
+        .collect();
+    blocks.sort();
+    for (header, methods) in blocks {
+        line(out, depth, &header);
+        for m in methods {
+            line(out, depth + 2, &m);
+        }
+    }
+}
+
+fn line(out: &mut String, depth: usize, text: &str) {
+    out.push_str(&" ".repeat(depth));
+    out.push_str(text);
+    out.push('\n');
+}
+
+/// A signature's HTML as plain text, on one line: its tags dropped, the
+/// five entities [`crate::escape`] writes decoded, `&amp;` last, and each
+/// line break joined with the indentation after it: nothing after an
+/// opening bracket or before a closing one, a comma just before a closing
+/// bracket dropped, one space elsewhere. Every other gap is already
+/// nothing or one space (`signature::gap`), and a string's spaces stay.
+fn plain(html: &str) -> String {
+    let mut text = String::with_capacity(html.len());
+    let mut rest = html;
+    while let Some(at) = rest.find('<') {
+        text.push_str(&rest[..at]);
+        rest = rest[at..].find('>').map_or("", |end| &rest[at + end + 1..]);
+    }
+    text.push_str(rest);
+    let text = text
+        .replace("&lt;", "<")
+        .replace("&gt;", ">")
+        .replace("&quot;", "\"")
+        .replace("&#39;", "'")
+        .replace("&amp;", "&");
+    let mut out = String::with_capacity(text.len());
+    for (k, next) in text.split('\n').enumerate() {
+        let next = if k == 0 {
+            next
+        } else {
+            next.trim_start_matches([' ', '\t'])
+        };
+        if k > 0 && !next.is_empty() {
+            let closes = next.starts_with([')', ']', '>', '}']);
+            if closes && out.ends_with(',') {
+                out.pop();
+            } else if !closes && !out.ends_with(['(', '[', '<', '{']) {
+                out.push(' ');
+            }
+        }
+        out.push_str(next);
+    }
+    out
+}
+
 #[cfg(test)]
 mod tests {
     use super::*;
````

- [ ] **Step 4: Run.** The build and the outline's unit tests alone, each
  a command of its own:

  ```sh
  { echo "Task 1 Step 4, before the build"; df -m / | tail -1; } >> "$P/exec62/logs/df.log"; tail -n 1 "$P/exec62/logs/df.log"
  cargo build --locked --workspace
  cargo test --locked --workspace --no-run
  cargo test --locked --workspace --lib -- outline::
  { echo "Task 1 Step 4, after the build"; df -m / | tail -1; } >> "$P/exec62/logs/df.log"; tail -n 1 "$P/exec62/logs/df.log"
  ```

  Then `S` in three runs, then `SH > "$P/exec62/sh-1.txt" 2>&1` with its
  build, each as the Conventions' block writes it, with this step's labels.
  Expected: each `Finished`; `4 passed` (0.92 s in the replay); `1310 1 8`
  (115 s), `2 0 0` (2 s) and `1545 0 2` (187 s): `2857 1 10 115`, the
  base's and the outline's four in the first run (`nova_doc`'s unit tests),
  the IPv6 test the one failure; `SH` 71 passed, 187.50 s in the replay.
  Then `cleantmp`.
- [ ] **Step 5: The checks** (Conventions), each a command of its own:

  ```sh
  cargo fmt --all -- --check
  { echo "Task 1 Step 5, before the stable clippy"; df -m / | tail -1; } >> "$P/exec62/logs/df.log"; tail -n 1 "$P/exec62/logs/df.log"
  cargo clippy --locked --all-targets --all-features -- -D warnings
  cargo clippy --locked --all-features --test selfhost -- -D warnings
  { echo "Task 1 Step 5, before the 1.100 clippy"; df -m / | tail -1; } >> "$P/exec62/logs/df.log"; tail -n 1 "$P/exec62/logs/df.log"
  CARGO_TARGET_DIR="$P/exec62/target-1100" cargo +1.100.0 clippy --locked --all-targets --all-features -- -D warnings
  CARGO_TARGET_DIR="$P/exec62/target-1100" cargo +1.100.0 clippy --locked --all-features --test selfhost -- -D warnings
  rm -rf "$P/exec62/target-1100"
  { echo "Task 1 Step 5, after target-1100 removed"; df -m / | tail -1; } >> "$P/exec62/logs/df.log"; tail -n 1 "$P/exec62/logs/df.log"
  ```

  Expected: fmt prints nothing; each clippy command `Finished`, no
  warning: on the local stable 3 and 2 s, on 1.100.0 30 s (the first
  builds its target directory; 56 s in the first replay) and 1 s. Task 2's
  1.100 clippy, after Task 2's suite, makes the directory again.
- [ ] **Step 6: Commit.** `git add -A`; `git status --short` lists `A
  crates/nova-doc/src/outline.rs` and `M crates/nova-doc/src/lib.rs`; `git
  commit -F "$P/exec62/msg-62-t1.txt"`. Record the figures in the ledger.

### Task 2: The snapshot tests of std's signatures and every command's `--help`

**Files:** create `crates/nova-cli/tests/stability.rs` and its 43
snapshots, `crates/nova-cli/tests/snapshots/stability__*.snap`.

- [ ] **Step 1: The message.**

```sh
cat > "$P/exec62/msg-62-t2.txt" <<'EOF'
nova-cli: snapshot tests of std's signatures and every command's --help

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

- [ ] **Step 2: The tests, and their failure under `CI=1`.** `patch_block
  t2-tests`, then:

  ```sh
  { echo "Task 2 Step 2, before the build"; df -m / | tail -1; } >> "$P/exec62/logs/df.log"; tail -n 1 "$P/exec62/logs/df.log"
  cargo build --locked --workspace
  cargo test --locked --workspace --test stability --no-run
  CI=1 cargo test --locked --workspace --test stability > "$P/exec62/t2-fail.txt" 2>&1; echo "exit $?"
  grep -E '^test ' "$P/exec62/t2-fail.txt"
  grep -o 'have none: \[[^]]*\]' "$P/exec62/t2-fail.txt" | awk -F'", "' '{print NF " pages"}'
  grep -o 'delete them: \[[^]]*\]' "$P/exec62/t2-fail.txt"
  git status --short --untracked-files=all
  ```

  Expected: `exit 101`; `test the_usage_line_names_nova ... ok`, `test
  every_commands_help_matches_its_snapshot ... FAILED`, `test
  std_public_signatures_match_their_snapshots ... FAILED` and `test
  result: FAILED. 1 passed; 2 failed` (0.21 s); `21 pages` and `22 pages`
  (help's and std's, in either order: every page, none with a snapshot);
  `delete them: []` twice; and only `?? crates/nova-cli/tests/stability.rs`:
  with `CI` set insta wrote nothing (no `tests/snapshots/`, no
  `.snap.new`). insta prints "Stopped on the first failure. Run `cargo
  insta test` ..." after each of the 43 failing assertions, though the test
  goes on: ADR 0064 §14 says why it stays. Test 3 passes here (decision
  24).

<!-- patch t2-tests -->
````diff
diff --git a/crates/nova-cli/tests/stability.rs b/crates/nova-cli/tests/stability.rs
new file mode 100644
index 00000000..576d24f1
--- /dev/null
+++ b/crates/nova-cli/tests/stability.rs
@@ -0,0 +1,219 @@
+//! The stability promise's snapshots (`docs/stability.md`; spec
+//! `docs/superpowers/specs/2026-11-29-phase-6-2-the-stability-policy-design.md`
+//! §4.2): std's public signatures, one snapshot per page of its
+//! documentation, and every command's `--help`, whole. A change to either
+//! fails here, printing the difference, until its snapshots are updated
+//! with `INSTA_UPDATE=always cargo test -p nova-cli --test stability`, so
+//! that the change shows in review.
+
+use std::panic::{catch_unwind, AssertUnwindSafe};
+use std::path::{Path, PathBuf};
+use std::process::Command;
+
+/// Where insta keeps this file's snapshots.
+fn snapshots() -> PathBuf {
+    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/snapshots")
+}
+
+/// A page to hold: its snapshot's name, the description its header shows,
+/// and its text.
+struct Page {
+    name: String,
+    description: String,
+    text: String,
+}
+
+/// Assert every page against its snapshot, the rest even after one fails,
+/// so that each difference shows in one run; then fail, naming each page
+/// that differed and each `stability__<prefix>*.snap` file that no page
+/// asserted.
+fn assert_all(prefix: &str, pages: &[Page]) {
+    let mut failed = Vec::new();
+    for page in pages {
+        let held = catch_unwind(AssertUnwindSafe(|| {
+            insta::with_settings!({
+                description => page.description.as_str(),
+                omit_expression => true,
+            }, {
+                insta::assert_snapshot!(page.name.as_str(), page.text);
+            });
+        }));
+        if held.is_err() {
+            failed.push(page.name.clone());
+        }
+    }
+    let start = format!("stability__{prefix}");
+    let files: Vec<String> = match std::fs::read_dir(snapshots()) {
+        Ok(entries) => entries
+            .map(|e| e.expect("read tests/snapshots").file_name())
+            .map(|f| f.to_string_lossy().into_owned())
+            .collect(),
+        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
+        Err(e) => panic!("cannot read tests/snapshots: {e}"),
+    };
+    let mut stale = Vec::new();
+    for file in files {
+        let Some(name) = file
+            .strip_suffix(".snap")
+            .and_then(|f| f.strip_prefix("stability__"))
+        else {
+            continue;
+        };
+        if file.starts_with(&start) && !pages.iter().any(|p| p.name == name) {
+            stale.push(format!("tests/snapshots/{file}"));
+        }
+    }
+    stale.sort();
+    assert!(
+        failed.is_empty() && stale.is_empty(),
+        "these pages differ from their snapshots, or have none: {failed:?}; these snapshot \
+         files belong to no page, so delete them: {stale:?}. If each change is meant, update \
+         the snapshots with \
+         `INSTA_UPDATE=always cargo test -p nova-cli --test stability`, and commit the \
+         .snap files with the change."
+    );
+}
+
+#[test]
+fn std_public_signatures_match_their_snapshots() {
+    let site = match nova_doc::document_std() {
+        Ok(documented) => documented.site,
+        Err(_) => panic!("std is not documented"),
+    };
+    let pages: Vec<Page> = site
+        .outline()
+        .into_iter()
+        .map(|o| Page {
+            name: o.title.replace("::", "_"),
+            description: o.title,
+            text: o.text,
+        })
+        .collect();
+    assert_all("std", &pages);
+}
+
+/// `text` with `\r\n` read as `\n`, each line's trailing spaces dropped
+/// (insta trims only a snapshot's end, so they would stay inside one,
+/// where `git diff --check` reports them), and `nova{suffix}`, the binary
+/// as it was run, written `nova` where a line starts the usage, `Usage: `,
+/// or continues it, seven spaces in.
+fn normalise(text: &str, suffix: &str) -> String {
+    let usage = format!("Usage: nova{suffix} ");
+    let more = format!("       nova{suffix} ");
+    text.replace("\r\n", "\n")
+        .split('\n')
+        .map(str::trim_end)
+        .map(|line| {
+            if let Some(rest) = line.strip_prefix(&usage) {
+                format!("Usage: nova {rest}")
+            } else if let Some(rest) = line.strip_prefix(&more) {
+                format!("       nova {rest}")
+            } else {
+                line.to_string()
+            }
+        })
+        .collect::<Vec<_>>()
+        .join("\n")
+}
+
+/// `nova <args> --help`, without colour and with a `NOVA_HOME` of its own:
+/// it exits 0 and writes nothing to standard error.
+fn help(home: &Path, args: &[&str]) -> String {
+    let out = Command::new(env!("CARGO_BIN_EXE_nova"))
+        .args(args)
+        .arg("--help")
+        .env("NO_COLOR", "1")
+        .env_remove("CLICOLOR_FORCE")
+        .env("NOVA_HOME", home)
+        .output()
+        .expect("run nova");
+    let shown = format!("nova {} --help", args.join(" "));
+    let err = String::from_utf8_lossy(&out.stderr);
+    assert!(out.status.success(), "{shown}: {:?}\n{err}", out.status);
+    assert!(err.is_empty(), "{shown} wrote to standard error:\n{err}");
+    let text = normalise(
+        &String::from_utf8_lossy(&out.stdout),
+        std::env::consts::EXE_SUFFIX,
+    );
+    assert!(!text.contains("nova.exe"), "{shown}:\n{text}");
+    text
+}
+
+/// The commands `nova --help` lists under "Commands:", each on a line two
+/// spaces in (a description that wraps is further in), clap's `help` left
+/// out.
+fn commands(top: &str) -> Vec<String> {
+    top.split('\n')
+        .skip_while(|line| *line != "Commands:")
+        .skip(1)
+        .take_while(|line| !line.is_empty())
+        .filter(|line| line.starts_with("  ") && !line.starts_with("   "))
+        .filter_map(|line| line.split_whitespace().next())
+        .filter(|name| *name != "help")
+        .map(str::to_string)
+        .collect()
+}
+
+#[test]
+fn every_commands_help_matches_its_snapshot() {
+    let home = std::env::temp_dir().join("nova-stability-test-home");
+    let _ = std::fs::remove_dir_all(&home);
+    std::fs::create_dir_all(&home).expect("make the test's NOVA_HOME");
+    let top = help(&home, &[]);
+    let names = commands(&top);
+    assert!(names.len() >= 20, "{names:?} from:\n{top}");
+    let mut pages = vec![Page {
+        name: "help".to_string(),
+        description: "nova --help".to_string(),
+        text: top,
+    }];
+    for name in names {
+        pages.push(Page {
+            text: help(&home, &[&name]),
+            description: format!("nova {name} --help"),
+            name: format!("help_{name}"),
+        });
+    }
+    assert_all("help", &pages);
+}
+
+#[test]
+fn the_usage_line_names_nova() {
+    // Tested with `.exe` on every system, as Windows runs it.
+    assert_eq!(
+        normalise(
+            "Usage: nova.exe build [OPTIONS] [FILE]\r\n\r\nOptions:\r\n",
+            ".exe"
+        ),
+        "Usage: nova build [OPTIONS] [FILE]\n\nOptions:\n"
+    );
+    assert_eq!(
+        normalise(
+            "Usage: nova.exe run [FILE]\n       nova.exe run <COMMAND>\n",
+            ".exe"
+        ),
+        "Usage: nova run [FILE]\n       nova run <COMMAND>\n"
+    );
+    // Elsewhere the name stays as it is.
+    assert_eq!(
+        normalise("  build  Run nova.exe build\n", ".exe"),
+        "  build  Run nova.exe build\n"
+    );
+    assert_eq!(
+        normalise("Usage: nova.exe parse <FILE>\n", ""),
+        "Usage: nova.exe parse <FILE>\n"
+    );
+    assert_eq!(
+        normalise("Usage: nova parse <FILE>\r\n", ""),
+        "Usage: nova parse <FILE>\n"
+    );
+    // A line's trailing spaces are dropped, as clap's blank line among
+    // `nova check --help`'s possible values has ten.
+    assert_eq!(
+        normalise(
+            "  - wasm: A WASM module\n          \n  [default: native] \r\n",
+            ""
+        ),
+        "  - wasm: A WASM module\n\n  [default: native]\n"
+    );
+}
````

- [ ] **Step 3: The snapshots.** `patch_block t2-code` (the block below):
  43 new files, insta's, but for the two lines of decision 26 (a).

<!-- patch t2-code -->
````diff
diff --git a/crates/nova-cli/tests/snapshots/stability__help.snap b/crates/nova-cli/tests/snapshots/stability__help.snap
new file mode 100644
index 00000000..ebbfc9d7
--- /dev/null
+++ b/crates/nova-cli/tests/snapshots/stability__help.snap
@@ -0,0 +1,34 @@
+---
+source: crates/nova-cli/tests/stability.rs
+description: nova --help
+---
+The Nova programming language toolchain
+
+Usage: nova <COMMAND>
+
+Commands:
+  parse    Parse a Nova source file and print the AST (for debugging)
+  run      Compile and run a Nova program
+  build    Compile a Nova program to a standalone executable, or with `--target wasm` to a page in dist/
+  bundle   Compile a Nova program to a page in dist/: `build --target wasm`
+  dev      Build a page into dist/ and serve it on 127.0.0.1, building it again and reloading the page when a source changes
+  check    Type-check a Nova program without running it
+  test     Compile and run `@test` functions, one process per test
+  fmt      Format Nova source files: the project's `src/`, or the files and directories given
+  doc      Write the project's documentation site to target/doc/, with its dependencies' and std's
+  lsp      Run the language server over stdin and stdout (editors start it)
+  new      Create a new project in a new directory
+  init     Make the current directory a project
+  add      Add a dependency to nova.toml
+  remove   Remove a dependency from nova.toml
+  fetch    Download what nova.lock names and the cache lacks, resolving first if the lock does not answer nova.toml
+  update   Move locked versions to the newest that fit: every package, or one
+  login    Store a GitHub token for `nova publish`, read from standard input: `gh auth token | nova login`
+  package  Pack the library into target/package/, and verify the tarball
+  publish  Pack and verify the library, then publish it to the package index
+  version  Show the version, the target, and whether the runtime library is embedded
+  help     Print this message or the help of the given subcommand(s)
+
+Options:
+  -h, --help     Print help
+  -V, --version  Print version
diff --git a/crates/nova-cli/tests/snapshots/stability__help_add.snap b/crates/nova-cli/tests/snapshots/stability__help_add.snap
new file mode 100644
index 00000000..26103e82
--- /dev/null
+++ b/crates/nova-cli/tests/snapshots/stability__help_add.snap
@@ -0,0 +1,15 @@
+---
+source: crates/nova-cli/tests/stability.rs
+description: nova add --help
+---
+Add a dependency to nova.toml
+
+Usage: nova add [OPTIONS] <NAME>
+
+Arguments:
+  <NAME>  The dependency: a package name, or `name@requirement` for a package from the index, such as `json@1.4`
+
+Options:
+      --path <PATH>  A local package instead: the directory holding its nova.toml, from the current directory
+      --dev          Add it to [dev-dependencies], which only tests/ files import
+  -h, --help         Print help
diff --git a/crates/nova-cli/tests/snapshots/stability__help_build.snap b/crates/nova-cli/tests/snapshots/stability__help_build.snap
new file mode 100644
index 00000000..fc0aba05
--- /dev/null
+++ b/crates/nova-cli/tests/snapshots/stability__help_build.snap
@@ -0,0 +1,34 @@
+---
+source: crates/nova-cli/tests/stability.rs
+description: nova build --help
+---
+Compile a Nova program to a standalone executable, or with `--target wasm` to a page in dist/
+
+Usage: nova build [OPTIONS] [FILE]
+
+Arguments:
+  [FILE]
+          The Nova source file to build (default: as for `nova run`)
+
+Options:
+  -o, --output <OUTPUT>
+          Output executable path (default: target/debug/<name> in a project, or target/release/<name> with --release; otherwise `<file stem>` in the current directory; each with the platform executable suffix). With `--target wasm`, `--ssr` or `--ssg`, the page's directory; the server of `--ssr` is always target/<profile>/<name>-server
+
+      --release
+          Optimizing build via the LLVM backend (emits LLVM IR and compiles it with a discovered `clang`/`llc`); the default is the fast Cranelift backend. With `--target wasm`, optimizes app.wasm for size with binaryen's `wasm-opt` when it is on PATH. With `--ssr` or `--ssg`, both builds
+
+      --target <TARGET>
+          What to build for: `native`, an executable (the default); or `wasm`, a page in a directory (default: dist/ at the project's root, or in the current directory), which `-o` names
+
+          Possible values:
+          - native: A native executable
+          - wasm:   A WASM module and its JS shim
+
+      --ssr
+          Build a project for server-side rendering: the client from src/main.nova for WASM, as `--target wasm` builds it, into dist/ or the directory `-o` names; and the server from src/server.nova, natively, into target/debug/<name>-server, or target/release/<name>-server with --release
+
+      --ssg
+          Build as `--ssr` does, then generate the static routes' pages: run the server from the project's root with `--ssg <dist>`, which writes dist/<path>/index.html for each, and list them in dist/manifest.json
+
+  -h, --help
+          Print help (see a summary with '-h')
diff --git a/crates/nova-cli/tests/snapshots/stability__help_bundle.snap b/crates/nova-cli/tests/snapshots/stability__help_bundle.snap
new file mode 100644
index 00000000..303fd262
--- /dev/null
+++ b/crates/nova-cli/tests/snapshots/stability__help_bundle.snap
@@ -0,0 +1,14 @@
+---
+source: crates/nova-cli/tests/stability.rs
+description: nova bundle --help
+---
+Compile a Nova program to a page in dist/: `build --target wasm`
+
+Usage: nova bundle [OPTIONS] [FILE]
+
+Arguments:
+  [FILE]  The Nova source file to build (default: as for `nova run`)
+
+Options:
+  -o, --output <OUTPUT>  The directory to write (default: dist/ at the project's root, or in the current directory)
+  -h, --help             Print help
diff --git a/crates/nova-cli/tests/snapshots/stability__help_check.snap b/crates/nova-cli/tests/snapshots/stability__help_check.snap
new file mode 100644
index 00000000..84eb4ec7
--- /dev/null
+++ b/crates/nova-cli/tests/snapshots/stability__help_check.snap
@@ -0,0 +1,24 @@
+---
+source: crates/nova-cli/tests/stability.rs
+description: nova check --help
+---
+Type-check a Nova program without running it
+
+Usage: nova check [OPTIONS] [FILE]
+
+Arguments:
+  [FILE]
+          The Nova source file to check (default: as for `nova run`)
+
+Options:
+      --target <TARGET>
+          What to check for: `native`, or `wasm`, with WASM's std and rules
+
+          Possible values:
+          - native: A native executable
+          - wasm:   A WASM module and its JS shim
+
+          [default: native]
+
+  -h, --help
+          Print help (see a summary with '-h')
diff --git a/crates/nova-cli/tests/snapshots/stability__help_dev.snap b/crates/nova-cli/tests/snapshots/stability__help_dev.snap
new file mode 100644
index 00000000..423a7b2f
--- /dev/null
+++ b/crates/nova-cli/tests/snapshots/stability__help_dev.snap
@@ -0,0 +1,16 @@
+---
+source: crates/nova-cli/tests/stability.rs
+description: nova dev --help
+---
+Build a page into dist/ and serve it on 127.0.0.1, building it again and reloading the page when a source changes
+
+Usage: nova dev [OPTIONS] [FILE]
+
+Arguments:
+  [FILE]  The Nova source file to serve (default: as for `nova run`)
+
+Options:
+      --port <PORT>      The port to serve on, on 127.0.0.1; 0 lets the system choose one [default: 3000]
+      --open             Open the page in the system's browser after the first build
+  -o, --output <OUTPUT>  The directory to build into and serve (default: dist/ at the project's root, or in the current directory)
+  -h, --help             Print help
diff --git a/crates/nova-cli/tests/snapshots/stability__help_doc.snap b/crates/nova-cli/tests/snapshots/stability__help_doc.snap
new file mode 100644
index 00000000..b40dc355
--- /dev/null
+++ b/crates/nova-cli/tests/snapshots/stability__help_doc.snap
@@ -0,0 +1,12 @@
+---
+source: crates/nova-cli/tests/stability.rs
+description: nova doc --help
+---
+Write the project's documentation site to target/doc/, with its dependencies' and std's
+
+Usage: nova doc [OPTIONS]
+
+Options:
+      --open  Open the site's start page afterwards, with $BROWSER or the system's opener
+      --std   Document std alone, inside a project or not
+  -h, --help  Print help
diff --git a/crates/nova-cli/tests/snapshots/stability__help_fetch.snap b/crates/nova-cli/tests/snapshots/stability__help_fetch.snap
new file mode 100644
index 00000000..a03df004
--- /dev/null
+++ b/crates/nova-cli/tests/snapshots/stability__help_fetch.snap
@@ -0,0 +1,10 @@
+---
+source: crates/nova-cli/tests/stability.rs
+description: nova fetch --help
+---
+Download what nova.lock names and the cache lacks, resolving first if the lock does not answer nova.toml
+
+Usage: nova fetch
+
+Options:
+  -h, --help  Print help
diff --git a/crates/nova-cli/tests/snapshots/stability__help_fmt.snap b/crates/nova-cli/tests/snapshots/stability__help_fmt.snap
new file mode 100644
index 00000000..049e4886
--- /dev/null
+++ b/crates/nova-cli/tests/snapshots/stability__help_fmt.snap
@@ -0,0 +1,15 @@
+---
+source: crates/nova-cli/tests/stability.rs
+description: nova fmt --help
+---
+Format Nova source files: the project's `src/`, or the files and directories given
+
+Usage: nova fmt [OPTIONS] [PATHS]...
+
+Arguments:
+  [PATHS]...  Files or directories to format (default: the project's `src/`)
+
+Options:
+      --check  Write nothing; print each file that would change, and exit 1 if any would
+      --stdin  Read source from standard input and write it, formatted, to standard output
+  -h, --help   Print help
diff --git a/crates/nova-cli/tests/snapshots/stability__help_init.snap b/crates/nova-cli/tests/snapshots/stability__help_init.snap
new file mode 100644
index 00000000..bd6e4402
--- /dev/null
+++ b/crates/nova-cli/tests/snapshots/stability__help_init.snap
@@ -0,0 +1,12 @@
+---
+source: crates/nova-cli/tests/stability.rs
+description: nova init --help
+---
+Make the current directory a project
+
+Usage: nova init [OPTIONS]
+
+Options:
+      --name <NAME>  The project's name (default: the current directory's name)
+      --lib          Make a library: src/lib.nova and tests/, in place of src/main.nova
+  -h, --help         Print help
diff --git a/crates/nova-cli/tests/snapshots/stability__help_login.snap b/crates/nova-cli/tests/snapshots/stability__help_login.snap
new file mode 100644
index 00000000..9be1d4c7
--- /dev/null
+++ b/crates/nova-cli/tests/snapshots/stability__help_login.snap
@@ -0,0 +1,10 @@
+---
+source: crates/nova-cli/tests/stability.rs
+description: nova login --help
+---
+Store a GitHub token for `nova publish`, read from standard input: `gh auth token | nova login`
+
+Usage: nova login
+
+Options:
+  -h, --help  Print help
diff --git a/crates/nova-cli/tests/snapshots/stability__help_lsp.snap b/crates/nova-cli/tests/snapshots/stability__help_lsp.snap
new file mode 100644
index 00000000..9e96121c
--- /dev/null
+++ b/crates/nova-cli/tests/snapshots/stability__help_lsp.snap
@@ -0,0 +1,10 @@
+---
+source: crates/nova-cli/tests/stability.rs
+description: nova lsp --help
+---
+Run the language server over stdin and stdout (editors start it)
+
+Usage: nova lsp
+
+Options:
+  -h, --help  Print help
diff --git a/crates/nova-cli/tests/snapshots/stability__help_new.snap b/crates/nova-cli/tests/snapshots/stability__help_new.snap
new file mode 100644
index 00000000..38bdd45a
--- /dev/null
+++ b/crates/nova-cli/tests/snapshots/stability__help_new.snap
@@ -0,0 +1,14 @@
+---
+source: crates/nova-cli/tests/stability.rs
+description: nova new --help
+---
+Create a new project in a new directory
+
+Usage: nova new [OPTIONS] <NAME>
+
+Arguments:
+  <NAME>  The project's name, which is also the directory `nova new` creates
+
+Options:
+      --lib   Make a library: src/lib.nova and tests/, in place of src/main.nova
+  -h, --help  Print help
diff --git a/crates/nova-cli/tests/snapshots/stability__help_package.snap b/crates/nova-cli/tests/snapshots/stability__help_package.snap
new file mode 100644
index 00000000..f0e01079
--- /dev/null
+++ b/crates/nova-cli/tests/snapshots/stability__help_package.snap
@@ -0,0 +1,10 @@
+---
+source: crates/nova-cli/tests/stability.rs
+description: nova package --help
+---
+Pack the library into target/package/, and verify the tarball
+
+Usage: nova package
+
+Options:
+  -h, --help  Print help
diff --git a/crates/nova-cli/tests/snapshots/stability__help_parse.snap b/crates/nova-cli/tests/snapshots/stability__help_parse.snap
new file mode 100644
index 00000000..11a84809
--- /dev/null
+++ b/crates/nova-cli/tests/snapshots/stability__help_parse.snap
@@ -0,0 +1,15 @@
+---
+source: crates/nova-cli/tests/stability.rs
+description: nova parse --help
+---
+Parse a Nova source file and print the AST (for debugging)
+
+Usage: nova parse [OPTIONS] <FILE>
+
+Arguments:
+  <FILE>  Path to the Nova source file to parse
+
+Options:
+      --ast    Print the full AST debug representation
+      --check  Print only errors (exit 1 if any)
+  -h, --help   Print help
diff --git a/crates/nova-cli/tests/snapshots/stability__help_publish.snap b/crates/nova-cli/tests/snapshots/stability__help_publish.snap
new file mode 100644
index 00000000..283f13e9
--- /dev/null
+++ b/crates/nova-cli/tests/snapshots/stability__help_publish.snap
@@ -0,0 +1,10 @@
+---
+source: crates/nova-cli/tests/stability.rs
+description: nova publish --help
+---
+Pack and verify the library, then publish it to the package index
+
+Usage: nova publish
+
+Options:
+  -h, --help  Print help
diff --git a/crates/nova-cli/tests/snapshots/stability__help_remove.snap b/crates/nova-cli/tests/snapshots/stability__help_remove.snap
new file mode 100644
index 00000000..7467b954
--- /dev/null
+++ b/crates/nova-cli/tests/snapshots/stability__help_remove.snap
@@ -0,0 +1,14 @@
+---
+source: crates/nova-cli/tests/stability.rs
+description: nova remove --help
+---
+Remove a dependency from nova.toml
+
+Usage: nova remove [OPTIONS] <NAME>
+
+Arguments:
+  <NAME>  The dependency's package name
+
+Options:
+      --dev   Remove it from [dev-dependencies]
+  -h, --help  Print help
diff --git a/crates/nova-cli/tests/snapshots/stability__help_run.snap b/crates/nova-cli/tests/snapshots/stability__help_run.snap
new file mode 100644
index 00000000..d982b78d
--- /dev/null
+++ b/crates/nova-cli/tests/snapshots/stability__help_run.snap
@@ -0,0 +1,14 @@
+---
+source: crates/nova-cli/tests/stability.rs
+description: nova run --help
+---
+Compile and run a Nova program
+
+Usage: nova run [FILE] [-- <ARGS>...]
+
+Arguments:
+  [FILE]     The Nova source file to run (default: the project's src/main.nova, found through the nearest nova.toml; or src/main.nova)
+  [ARGS]...  Arguments for the program, after `--`: `nova run [FILE] -- ARGS...`. The program's `args()` is FILE followed by these
+
+Options:
+  -h, --help  Print help
diff --git a/crates/nova-cli/tests/snapshots/stability__help_test.snap b/crates/nova-cli/tests/snapshots/stability__help_test.snap
new file mode 100644
index 00000000..717ea766
--- /dev/null
+++ b/crates/nova-cli/tests/snapshots/stability__help_test.snap
@@ -0,0 +1,15 @@
+---
+source: crates/nova-cli/tests/stability.rs
+description: nova test --help
+---
+Compile and run `@test` functions, one process per test
+
+Usage: nova test [OPTIONS] [FILTER]
+
+Arguments:
+  [FILTER]  Only run tests whose name contains this substring
+
+Options:
+      --doc   Run only the doc tests: the code examples in the library's docs
+      --std   With --doc: run std's doc tests instead, inside a project or not
+  -h, --help  Print help
diff --git a/crates/nova-cli/tests/snapshots/stability__help_update.snap b/crates/nova-cli/tests/snapshots/stability__help_update.snap
new file mode 100644
index 00000000..f96416c4
--- /dev/null
+++ b/crates/nova-cli/tests/snapshots/stability__help_update.snap
@@ -0,0 +1,13 @@
+---
+source: crates/nova-cli/tests/stability.rs
+description: nova update --help
+---
+Move locked versions to the newest that fit: every package, or one
+
+Usage: nova update [NAME]
+
+Arguments:
+  [NAME]  Update only this package; every other locked version stays
+
+Options:
+  -h, --help  Print help
diff --git a/crates/nova-cli/tests/snapshots/stability__help_version.snap b/crates/nova-cli/tests/snapshots/stability__help_version.snap
new file mode 100644
index 00000000..4e08cb73
--- /dev/null
+++ b/crates/nova-cli/tests/snapshots/stability__help_version.snap
@@ -0,0 +1,10 @@
+---
+source: crates/nova-cli/tests/stability.rs
+description: nova version --help
+---
+Show the version, the target, and whether the runtime library is embedded
+
+Usage: nova version
+
+Options:
+  -h, --help  Print help
diff --git a/crates/nova-cli/tests/snapshots/stability__std.snap b/crates/nova-cli/tests/snapshots/stability__std.snap
new file mode 100644
index 00000000..b01fd115
--- /dev/null
+++ b/crates/nova-cli/tests/snapshots/stability__std.snap
@@ -0,0 +1,105 @@
+---
+source: crates/nova-cli/tests/stability.rs
+description: std
+---
+fn eprint(String) -> ()
+fn eprintln(String) -> ()
+fn panic(String) -> !
+fn print(String) -> ()
+fn println(String) -> ()
+primitive Bool
+  impl Clone for Bool
+  impl Debug for Bool
+  impl Default for Bool
+  impl Display for Bool
+  impl Eq for Bool
+  impl FromJson for Bool
+  impl Hash for Bool
+  impl Ord for Bool
+  impl ToJson for Bool
+primitive Bytes
+  impl Bytes
+    pub fn byte_at(self, i: Int) -> Option<Int>
+    pub fn concat(self, other: Bytes) -> Bytes
+    pub fn contains(self, needle: Bytes) -> Bool
+    pub fn index_of(self, needle: Bytes) -> Option<Int>
+    pub fn len(self) -> Int
+    pub fn slice(self, start: Int, end: Int) -> Bytes
+    pub fn to_hex(self) -> String
+    pub fn to_ints(self) -> [Int]
+    pub fn to_string(self) -> Option<String>
+  impl Eq for Bytes
+primitive Char
+  impl Char
+    pub fn to_int(self) -> Int
+  impl Clone for Char
+  impl Debug for Char
+  impl Default for Char
+  impl Display for Char
+  impl Eq for Char
+  impl Hash for Char
+  impl Ord for Char
+primitive Float
+  impl Clone for Float
+  impl Debug for Float
+  impl Default for Float
+  impl Display for Float
+  impl Eq for Float
+  impl Float
+    pub fn fixed(self, places: Int) -> String
+  impl Float
+    pub fn to_bits(self) -> Int
+  impl FromJson for Float
+  impl Ord for Float
+  impl ToJson for Float
+primitive Future
+primitive Int
+  impl Clone for Int
+  impl Debug for Int
+  impl Default for Int
+  impl Display for Int
+  impl Eq for Int
+  impl FromJson for Int
+  impl Hash for Int
+  impl Int
+    pub fn pad(self, width: Int) -> String
+  impl Ord for Int
+  impl ToJson for Int
+primitive String
+  impl Clone for String
+  impl Debug for String
+  impl Default for String
+  impl Display for String
+  impl Eq for String
+  impl FromJson for String
+  impl Hash for String
+  impl Ord for String
+  impl String
+    pub fn byte_at(self, i: Int) -> Int
+    pub fn byte_len(self) -> Int
+    pub fn byte_slice(self, start: Int, end: Int) -> String
+    pub fn char_at(self, i: Int) -> Option<Char>
+    pub fn chars(self) -> [Char]
+    pub fn contains(self, needle: String) -> Bool
+    pub fn ends_with(self, suffix: String) -> Bool
+    pub fn index_of(self, needle: String) -> Option<Int>
+    pub fn is_empty(self) -> Bool
+    pub fn join(self, parts: [String]) -> String
+    pub fn len(self) -> Int
+    pub fn parse_float(self) -> Option<Float>
+    pub fn parse_int(self) -> Option<Int>
+    pub fn parse_int_radix(self, radix: Int) -> Option<Int>
+    pub fn repeat(self, n: Int) -> String
+    pub fn reverse(self) -> String
+    pub fn slice(self, start: Int, end: Int) -> String
+    pub fn split(self, sep: String) -> [String]
+    pub fn starts_with(self, prefix: String) -> Bool
+    pub fn to_lower(self) -> String
+    pub fn to_upper(self) -> String
+    pub fn trim(self) -> String
+    pub fn trim_end(self) -> String
+    pub fn trim_start(self) -> String
+  impl String
+    pub fn pad_left(self, width: Int) -> String
+    pub fn pad_right(self, width: Int) -> String
+  impl ToJson for String
diff --git a/crates/nova-cli/tests/snapshots/stability__std_bytes.snap b/crates/nova-cli/tests/snapshots/stability__std_bytes.snap
new file mode 100644
index 00000000..8e29016d
--- /dev/null
+++ b/crates/nova-cli/tests/snapshots/stability__std_bytes.snap
@@ -0,0 +1,7 @@
+---
+source: crates/nova-cli/tests/stability.rs
+description: "std::bytes"
+---
+pub fn bytes_from_hex(s: String) -> Option<Bytes>
+pub fn bytes_from_ints(ints: [Int]) -> Bytes
+pub fn bytes_from_string(s: String) -> Bytes
diff --git a/crates/nova-cli/tests/snapshots/stability__std_collections.snap b/crates/nova-cli/tests/snapshots/stability__std_collections.snap
new file mode 100644
index 00000000..638863ec
--- /dev/null
+++ b/crates/nova-cli/tests/snapshots/stability__std_collections.snap
@@ -0,0 +1,66 @@
+---
+source: crates/nova-cli/tests/stability.rs
+description: "std::collections"
+---
+pub record ArrayIter<T>
+  (private fields)
+  impl<T> Iterator for ArrayIter<T>
+pub record Map<K, V>
+  (private fields)
+  impl<K: Hash + Eq, V> Map<K, V>
+    pub fn contains_key(self, k: K) -> Bool
+    pub fn get(self, k: K) -> Option<V>
+    pub fn insert(mut self, k: K, v: V) -> Option<V>
+    pub fn is_empty(self) -> Bool
+    pub fn keys(self) -> [K]
+    pub fn len(self) -> Int
+    pub fn new() -> Map<K, V>
+    pub fn remove(mut self, k: K) -> Option<V>
+pub record OrderedMap<K, V>
+  (private fields)
+  impl<K: Hash + Eq, V> OrderedMap<K, V>
+    pub fn contains_key(self, k: K) -> Bool
+    pub fn entries(self) -> [(K, V)]
+    pub fn get(self, k: K) -> Option<V>
+    pub fn insert(mut self, k: K, v: V) -> Option<V>
+    pub fn is_empty(self) -> Bool
+    pub fn iter(self) -> OrderedMapIter<K, V>
+    pub fn keys(self) -> [K]
+    pub fn len(self) -> Int
+    pub fn new() -> OrderedMap<K, V>
+    pub fn remove(mut self, k: K) -> Option<V>
+    pub fn values(self) -> [V]
+pub record OrderedMapIter<K, V>
+  (private fields)
+  impl<K, V> Iterator for OrderedMapIter<K, V>
+pub record Set<T>
+  (private fields)
+  impl<T: Hash + Eq> Set<T>
+    pub fn contains(self, v: T) -> Bool
+    pub fn insert(mut self, v: T) -> Bool
+    pub fn is_empty(self) -> Bool
+    pub fn len(self) -> Int
+    pub fn new() -> Set<T>
+    pub fn remove(mut self, v: T) -> Bool
+pub record Vec<T>
+  (private fields)
+  impl<T> Vec<T>
+    pub fn at(self, i: Int) -> T
+    pub fn clear(mut self)
+    pub fn from_array(a: [T]) -> Vec<T>
+    pub fn get(self, i: Int) -> Option<T>
+    pub fn is_empty(self) -> Bool
+    pub fn iter(self) -> VecIter<T>
+    pub fn last(self) -> T
+    pub fn len(self) -> Int
+    pub fn new() -> Vec<T>
+    pub fn pop(mut self) -> Option<T>
+    pub fn push(mut self, x: T)
+    pub fn set(mut self, i: Int, v: T)
+    pub fn to_array(self) -> [T]
+pub record VecIter<T>
+  (private fields)
+  impl<T> Iterator for VecIter<T>
+impl<T> [T]
+  pub fn iter(self) -> ArrayIter<T>
+  pub fn slice(self, start: Int, end: Int) -> [T]
diff --git a/crates/nova-cli/tests/snapshots/stability__std_core.snap b/crates/nova-cli/tests/snapshots/stability__std_core.snap
new file mode 100644
index 00000000..6dac5cff
--- /dev/null
+++ b/crates/nova-cli/tests/snapshots/stability__std_core.snap
@@ -0,0 +1,104 @@
+---
+source: crates/nova-cli/tests/stability.rs
+description: "std::core"
+---
+pub trait Clone
+  fn clone(self) -> Self
+  impl Clone for Bool
+  impl Clone for Char
+  impl Clone for Float
+  impl Clone for Int
+  impl Clone for String
+pub trait Debug
+  fn dbg(self) -> String
+  impl Debug for Bool
+  impl Debug for Char
+  impl Debug for Float
+  impl Debug for Int
+  impl Debug for String
+pub trait Default
+  fn default() -> Self
+  impl Default for Bool
+  impl Default for Char
+  impl Default for Float
+  impl Default for Int
+  impl Default for Limits
+  impl Default for OpenOptions
+  impl Default for String
+pub trait Display
+  fn fmt(self) -> String
+  impl Display for Bool
+  impl Display for Char
+  impl Display for Float
+  impl Display for Int
+  impl Display for String
+  impl Display for StringBuilder
+pub trait Eq
+  fn eq(self, other: Self) -> Bool
+  fn ne(self, other: Self) -> Bool
+  impl Eq for Bool
+  impl Eq for Bytes
+  impl Eq for Char
+  impl Eq for Float
+  impl Eq for Int
+  impl Eq for String
+pub record FilterIter<I: Iterator>
+  (private fields)
+  impl<I: Iterator> Iterator for FilterIter<I>
+pub trait Hash
+  fn hash(self) -> Int
+  impl Hash for Bool
+  impl Hash for Char
+  impl Hash for Int
+  impl Hash for String
+pub trait Iterator
+  type Item
+  fn any(self, p: fn(Self::Item) -> Bool) -> Bool
+  fn collect(self) -> Vec<Self::Item>
+  fn count(self) -> Int
+  fn filter(self, keep: fn(Self::Item) -> Bool) -> FilterIter<Self>
+  fn fold<A>(self, init: A, f: fn(A, Self::Item) -> A) -> A
+  fn map<U>(self, f: fn(Self::Item) -> U) -> MapIter<Self, U>
+  fn next(mut self) -> Option<Self::Item>
+  impl<I: Iterator, U> Iterator for MapIter<I, U>
+  impl<I: Iterator> Iterator for FilterIter<I>
+  impl<K, V> Iterator for OrderedMapIter<K, V>
+  impl<T> Iterator for ArrayIter<T>
+  impl<T> Iterator for VecIter<T>
+pub record MapIter<I: Iterator, U>
+  (private fields)
+  impl<I: Iterator, U> Iterator for MapIter<I, U>
+pub type Option<T>
+  Some(T)
+  None
+  impl<T> Option<T>
+    pub fn and_then<U>(self, f: fn(T) -> Option<U>) -> Option<U>
+    pub fn is_none(self) -> Bool
+    pub fn is_some(self) -> Bool
+    pub fn map<U>(self, f: fn(T) -> U) -> Option<U>
+    pub fn ok_or<E>(self, err: E) -> Result<T, E>
+    pub fn unwrap(self) -> T
+    pub fn unwrap_or(self, default: T) -> T
+pub trait Ord: Eq
+  fn cmp(self, other: Self) -> Ordering
+  impl Ord for Bool
+  impl Ord for Char
+  impl Ord for Float
+  impl Ord for Int
+  impl Ord for String
+pub type Ordering
+  Less
+  Equal
+  Greater
+pub type Result<T, E>
+  Ok(T)
+  Err(E)
+  impl<T, E> Result<T, E>
+    pub fn and_then<U>(self, f: fn(T) -> Result<U, E>) -> Result<U, E>
+    pub fn is_err(self) -> Bool
+    pub fn is_ok(self) -> Bool
+    pub fn map<U>(self, f: fn(T) -> U) -> Result<U, E>
+    pub fn map_err<F>(self, f: fn(E) -> F) -> Result<T, F>
+    pub fn unwrap(self) -> T
+    pub fn unwrap_or(self, default: T) -> T
+pub fn char_from_int(n: Int) -> Option<Char>
diff --git a/crates/nova-cli/tests/snapshots/stability__std_crypto.snap b/crates/nova-cli/tests/snapshots/stability__std_crypto.snap
new file mode 100644
index 00000000..abd35155
--- /dev/null
+++ b/crates/nova-cli/tests/snapshots/stability__std_crypto.snap
@@ -0,0 +1,20 @@
+---
+source: crates/nova-cli/tests/stability.rs
+description: "std::crypto"
+---
+pub record CryptoError
+  pub kind: CryptoErrorKind
+  pub message: String
+pub type CryptoErrorKind
+  EntropyUnavailable
+  InvalidLength
+  RequestTooLarge
+  InvalidRange
+pub fn hmac_sha256(key: Bytes, data: Bytes) -> Bytes
+pub fn hmac_sha256_verify(key: Bytes, data: Bytes, tag: Bytes) -> Bool
+pub fn pbkdf2_sha256(password: Bytes, salt: Bytes, iterations: Int, length: Int) -> Bytes
+pub fn pbkdf2_sha256_verify(password: Bytes, salt: Bytes, iterations: Int, expected: Bytes) -> Bool
+pub fn random_bytes(n: Int) -> Result<Bytes, CryptoError>
+pub fn random_int(min: Int, max: Int) -> Result<Int, CryptoError>
+pub fn sha256(data: Bytes) -> Bytes
+pub fn sha512(data: Bytes) -> Bytes
diff --git a/crates/nova-cli/tests/snapshots/stability__std_fmt.snap b/crates/nova-cli/tests/snapshots/stability__std_fmt.snap
new file mode 100644
index 00000000..e3dc78a6
--- /dev/null
+++ b/crates/nova-cli/tests/snapshots/stability__std_fmt.snap
@@ -0,0 +1,4 @@
+---
+source: crates/nova-cli/tests/stability.rs
+description: "std::fmt"
+---
diff --git a/crates/nova-cli/tests/snapshots/stability__std_fs.snap b/crates/nova-cli/tests/snapshots/stability__std_fs.snap
new file mode 100644
index 00000000..352a0e3f
--- /dev/null
+++ b/crates/nova-cli/tests/snapshots/stability__std_fs.snap
@@ -0,0 +1,35 @@
+---
+source: crates/nova-cli/tests/stability.rs
+description: "std::fs"
+---
+pub record DirEntry
+  pub name: String
+  pub path: String
+  pub is_file: Bool
+  pub is_dir: Bool
+pub record File
+  (private fields)
+  impl File
+    pub async fn close(self) -> Result<(), IoError>
+  impl Read for File
+  impl Write for File
+pub record OpenOptions
+  (private fields)
+  impl Default for OpenOptions
+  impl OpenOptions
+    pub fn appending() -> OpenOptions
+    pub fn reading() -> OpenOptions
+    pub fn writing() -> OpenOptions
+pub async fn create_dir(path: String) -> Result<(), IoError>
+pub async fn create_dir_all(path: String) -> Result<(), IoError>
+pub async fn exists(path: String) -> Bool
+pub async fn open(path: String, options: OpenOptions) -> Result<File, IoError>
+pub async fn read(path: String) -> Result<Bytes, IoError>
+pub async fn read_dir(path: String) -> Result<[DirEntry], IoError>
+pub async fn read_to_string(path: String) -> Result<String, IoError>
+pub async fn remove_dir_all(path: String) -> Result<(), IoError>
+pub async fn remove_file(path: String) -> Result<(), IoError>
+pub async fn rename(from: String, to: String) -> Result<(), IoError>
+pub fn temp_dir() -> String
+pub async fn write(path: String, content: Bytes) -> Result<(), IoError>
+pub async fn write_string(path: String, content: String) -> Result<(), IoError>
diff --git a/crates/nova-cli/tests/snapshots/stability__std_http.snap b/crates/nova-cli/tests/snapshots/stability__std_http.snap
new file mode 100644
index 00000000..6684b3dc
--- /dev/null
+++ b/crates/nova-cli/tests/snapshots/stability__std_http.snap
@@ -0,0 +1,85 @@
+---
+source: crates/nova-cli/tests/stability.rs
+description: "std::http"
+---
+pub record Cookie
+  pub name: String
+  pub value: String
+  pub path: String
+  pub max_age: Option<Int>
+  pub http_only: Bool
+  pub same_site: String
+  pub secure: Bool
+  impl Cookie
+    pub fn expired(name: String) -> Cookie
+    pub fn new(name: String, value: String) -> Cookie
+pub record HttpError
+  pub kind: HttpErrorKind
+  pub message: String
+pub type HttpErrorKind
+  HeadTooLarge
+  TooManyHeaders
+  BadRequestLine
+  BadHeader
+  BadNewline
+  IncompleteHeadFields
+  SliceOutOfBuffer
+  InvalidUtf8
+  BodyTooLarge
+  Transport
+pub record Limits
+  pub max_head_bytes: Int
+  pub max_header_count: Int
+  pub max_body_bytes: Int
+  impl Default for Limits
+pub type Method
+  Get
+  Post
+  Put
+  Delete
+  Patch
+  Head
+  Options
+  Unknown(String)
+pub record Request
+  pub method: Method
+  pub path: String
+  pub headers: Map<String, String>
+  pub body: Bytes
+  pub params: Map<String, String>
+  impl Request
+    pub fn cookies(self) -> Map<String, String>
+    pub fn form(self) -> Map<String, String>
+    pub fn query(self) -> Map<String, String>
+pub record Response
+  pub status: Int
+  pub headers: Map<String, String>
+  pub body: Bytes
+  pub cookies: [Cookie]
+  impl Response
+    pub fn html(status: Int, s: String) -> Response
+    pub fn json(v: JsonValue) -> Response
+    pub fn not_found() -> Response
+    pub fn ok(body: Bytes) -> Response
+    pub fn redirect(location: String) -> Response
+    pub fn text(status: Int, s: String) -> Response
+    pub fn to_bytes(self) -> Bytes
+    pub fn with_cookie(self, c: Cookie) -> Response
+pub record Server
+  (private fields)
+  impl Server
+    pub fn delete(self, pattern: String, handler: fn(Request) -> Response) -> Server
+    pub fn dispatch(self, req: Request) -> Response
+    pub fn fallback(self, handler: fn(Request) -> Response) -> Server
+    pub fn get(self, pattern: String, handler: fn(Request) -> Response) -> Server
+    pub async fn listen(self, addr: String) -> Result<(), IoError>
+    pub async fn listen_on(self, l: TcpListener) -> Result<(), IoError>
+    pub fn new() -> Server
+    pub fn post(self, pattern: String, handler: fn(Request) -> Response) -> Server
+    pub fn put(self, pattern: String, handler: fn(Request) -> Response) -> Server
+    pub fn route(self, method: Method, pattern: String, handler: fn(Request) -> Response) -> Server
+pub fn http_error_kind_of(code: Int) -> HttpErrorKind
+pub fn parse_offsets(buf: Bytes) -> [Int]
+pub fn parse_request_head(buf: Bytes, limits: Limits) -> Result<Option<Request>, HttpError>
+pub async fn read_request(conn: TcpStream, limits: Limits) -> Result<Request, HttpError>
+pub async fn write_response(conn: TcpStream, resp: Response) -> Result<Int, IoError>
diff --git a/crates/nova-cli/tests/snapshots/stability__std_io.snap b/crates/nova-cli/tests/snapshots/stability__std_io.snap
new file mode 100644
index 00000000..7eb672b6
--- /dev/null
+++ b/crates/nova-cli/tests/snapshots/stability__std_io.snap
@@ -0,0 +1,40 @@
+---
+source: crates/nova-cli/tests/stability.rs
+description: "std::io"
+---
+pub record IoError
+  pub kind: IoErrorKind
+  pub message: String
+pub type IoErrorKind
+  NotFound
+  PermissionDenied
+  AlreadyExists
+  InvalidData
+  Interrupted
+  TimedOut
+  ConnectionRefused
+  Other
+pub trait Read
+  fn read(self, max: Int) -> Future<Result<Bytes, IoError>>
+  fn read_to_end(self) -> Future<Result<Bytes, IoError>>
+  impl Read for File
+  impl Read for Stdin
+  impl Read for TcpStream
+pub record Stderr
+  impl Write for Stderr
+pub record Stdin
+  impl Read for Stdin
+pub record Stdout
+  impl Write for Stdout
+pub trait Write
+  fn flush(self) -> Future<Result<(), IoError>>
+  fn write(self, buf: Bytes) -> Future<Result<Int, IoError>>
+  impl Write for File
+  impl Write for Stderr
+  impl Write for Stdout
+  impl Write for TcpStream
+pub fn decode_count(b: Bytes) -> Int
+pub fn io_error_kind_of(code: Int) -> IoErrorKind
+pub fn stderr() -> Stderr
+pub fn stdin() -> Stdin
+pub fn stdout() -> Stdout
diff --git a/crates/nova-cli/tests/snapshots/stability__std_json.snap b/crates/nova-cli/tests/snapshots/stability__std_json.snap
new file mode 100644
index 00000000..04100d67
--- /dev/null
+++ b/crates/nova-cli/tests/snapshots/stability__std_json.snap
@@ -0,0 +1,28 @@
+---
+source: crates/nova-cli/tests/stability.rs
+description: "std::json"
+---
+pub trait FromJson
+  fn from_json(v: JsonValue) -> Result<Self, JsonError>
+  impl FromJson for Bool
+  impl FromJson for Float
+  impl FromJson for Int
+  impl FromJson for String
+pub record JsonError
+  pub msg: String
+  pub at: Int
+pub type JsonValue
+  Null
+  Bool(Bool)
+  Number(Float)
+  String(String)
+  Array([JsonValue])
+  Object(Map<String, JsonValue>)
+pub trait ToJson
+  fn to_json(self) -> JsonValue
+  impl ToJson for Bool
+  impl ToJson for Float
+  impl ToJson for Int
+  impl ToJson for String
+pub fn parse(s: String) -> Result<JsonValue, JsonError>
+pub fn stringify(v: JsonValue) -> String
diff --git a/crates/nova-cli/tests/snapshots/stability__std_log.snap b/crates/nova-cli/tests/snapshots/stability__std_log.snap
new file mode 100644
index 00000000..05818260
--- /dev/null
+++ b/crates/nova-cli/tests/snapshots/stability__std_log.snap
@@ -0,0 +1,31 @@
+---
+source: crates/nova-cli/tests/stability.rs
+description: "std::log"
+---
+pub record Log
+  impl Log
+    pub fn debug(msg: String)
+    pub fn error(msg: String)
+    pub fn info(msg: String)
+    pub fn init()
+    pub fn init_with(config: LogConfig)
+    pub fn trace(msg: String)
+    pub fn warn(msg: String)
+pub record LogConfig
+  pub level: LogLevel
+  pub format: LogFormat
+  pub output: LogOutput
+pub type LogFormat
+  Human
+pub type LogLevel
+  Trace
+  Debug
+  Info
+  Warn
+  Error
+  impl LogLevel
+    pub fn label(self) -> String
+    pub fn to_int(self) -> Int
+pub type LogOutput
+  Stderr
+  Stdout
diff --git a/crates/nova-cli/tests/snapshots/stability__std_net.snap b/crates/nova-cli/tests/snapshots/stability__std_net.snap
new file mode 100644
index 00000000..27c53aff
--- /dev/null
+++ b/crates/nova-cli/tests/snapshots/stability__std_net.snap
@@ -0,0 +1,19 @@
+---
+source: crates/nova-cli/tests/stability.rs
+description: "std::net"
+---
+pub record TcpListener
+  (private fields)
+  impl TcpListener
+    pub async fn accept(self) -> Result<TcpStream, IoError>
+    pub async fn close(self) -> Result<(), IoError>
+    pub fn local_port(self) -> Result<Int, IoError>
+pub record TcpStream
+  (private fields)
+  impl Read for TcpStream
+  impl TcpStream
+    pub async fn close(self) -> Result<(), IoError>
+    pub async fn read_timeout(self, max: Int, ms: Int) -> Result<Bytes, IoError>
+  impl Write for TcpStream
+pub fn bind(addr: String) -> Result<TcpListener, IoError>
+pub async fn connect(addr: String) -> Result<TcpStream, IoError>
diff --git a/crates/nova-cli/tests/snapshots/stability__std_process.snap b/crates/nova-cli/tests/snapshots/stability__std_process.snap
new file mode 100644
index 00000000..025a16f1
--- /dev/null
+++ b/crates/nova-cli/tests/snapshots/stability__std_process.snap
@@ -0,0 +1,14 @@
+---
+source: crates/nova-cli/tests/stability.rs
+description: "std::process"
+---
+pub record ProcessOutput
+  pub status: Int
+  pub stdout: Bytes
+  pub stderr: Bytes
+pub fn args() -> Vec<String>
+pub fn current_exe() -> Result<String, IoError>
+pub fn env(name: String) -> Option<String>
+pub fn exit(code: Int)
+pub fn run(program: String, args: [String]) -> Result<ProcessOutput, IoError>
+pub fn status(program: String, args: [String]) -> Result<Int, IoError>
diff --git a/crates/nova-cli/tests/snapshots/stability__std_strings.snap b/crates/nova-cli/tests/snapshots/stability__std_strings.snap
new file mode 100644
index 00000000..ffe86597
--- /dev/null
+++ b/crates/nova-cli/tests/snapshots/stability__std_strings.snap
@@ -0,0 +1,16 @@
+---
+source: crates/nova-cli/tests/stability.rs
+description: "std::strings"
+---
+pub record StringBuilder
+  (private fields)
+  impl Display for StringBuilder
+  impl StringBuilder
+    pub fn byte_len(self) -> Int
+    pub fn clear(mut self)
+    pub fn is_empty(self) -> Bool
+    pub fn new() -> StringBuilder
+    pub fn push(mut self, s: String)
+    pub fn push_char(mut self, c: Char)
+    pub fn to_string(self) -> String
+pub fn string_from_chars(cs: [Char]) -> String
diff --git a/crates/nova-cli/tests/snapshots/stability__std_sync.snap b/crates/nova-cli/tests/snapshots/stability__std_sync.snap
new file mode 100644
index 00000000..b3b68f3a
--- /dev/null
+++ b/crates/nova-cli/tests/snapshots/stability__std_sync.snap
@@ -0,0 +1,33 @@
+---
+source: crates/nova-cli/tests/stability.rs
+description: "std::sync"
+---
+pub record Channel<T>
+  (private fields)
+  impl<T> Channel<T>
+    pub fn receiver(self) -> Receiver<T>
+    pub fn sender(self) -> Sender<T>
+pub record Mutex<T>
+  (private fields)
+  impl<T> Mutex<T>
+    pub async fn lock(mut self) -> MutexGuard<T>
+    pub fn new(value: T) -> Mutex<T>
+    pub fn try_lock(mut self) -> Option<MutexGuard<T>>
+pub record MutexGuard<T>
+  (private fields)
+  impl<T> MutexGuard<T>
+    pub fn get(self) -> T
+    pub fn release(mut self)
+    pub fn set(mut self, v: T)
+pub record Receiver<T>
+  (private fields)
+  impl<T> Receiver<T>
+    pub async fn recv(mut self) -> Option<T>
+    pub fn try_recv(mut self) -> Option<T>
+pub record Sender<T>
+  (private fields)
+  impl<T> Sender<T>
+    pub fn close(mut self)
+    pub async fn send(mut self, v: T) -> Bool
+    pub fn try_send(mut self, v: T) -> Bool
+pub fn channel<T>(buffer: Int) -> Channel<T>
diff --git a/crates/nova-cli/tests/snapshots/stability__std_task.snap b/crates/nova-cli/tests/snapshots/stability__std_task.snap
new file mode 100644
index 00000000..d43b7d84
--- /dev/null
+++ b/crates/nova-cli/tests/snapshots/stability__std_task.snap
@@ -0,0 +1,11 @@
+---
+source: crates/nova-cli/tests/stability.rs
+description: "std::task"
+---
+pub record JoinHandle<T>
+  (private fields)
+  impl<T> JoinHandle<T>
+    pub async fn join(self) -> T
+pub fn block_on<T>(fut: Future<T>) -> T
+pub fn spawn<T>(fut: Future<T>) -> JoinHandle<T>
+pub async fn yield_now()
diff --git a/crates/nova-cli/tests/snapshots/stability__std_test.snap b/crates/nova-cli/tests/snapshots/stability__std_test.snap
new file mode 100644
index 00000000..ed445faa
--- /dev/null
+++ b/crates/nova-cli/tests/snapshots/stability__std_test.snap
@@ -0,0 +1,7 @@
+---
+source: crates/nova-cli/tests/stability.rs
+description: "std::test"
+---
+pub fn assert(cond: Bool, msg: String)
+pub fn assert_eq<T: Eq + Debug>(a: T, b: T)
+pub fn assert_ne<T: Eq + Debug>(a: T, b: T)
diff --git a/crates/nova-cli/tests/snapshots/stability__std_time.snap b/crates/nova-cli/tests/snapshots/stability__std_time.snap
new file mode 100644
index 00000000..012d85a6
--- /dev/null
+++ b/crates/nova-cli/tests/snapshots/stability__std_time.snap
@@ -0,0 +1,26 @@
+---
+source: crates/nova-cli/tests/stability.rs
+description: "std::time"
+---
+pub record Duration
+  (private fields)
+  impl Duration
+    pub fn as_millis(self) -> Int
+    pub fn as_secs(self) -> Int
+    pub fn from_micros(us: Int) -> Duration
+    pub fn from_millis(ms: Int) -> Duration
+    pub fn from_secs(s: Int) -> Duration
+pub record Instant
+  (private fields)
+  impl Instant
+    pub fn duration_since(self, earlier: Instant) -> Duration
+    pub fn elapsed(self) -> Duration
+    pub fn now() -> Instant
+pub record SystemTime
+  (private fields)
+  impl SystemTime
+    pub fn now() -> SystemTime
+    pub fn to_iso8601(self) -> String
+pub record TimeoutError
+pub async fn sleep(d: Duration)
+pub async fn timeout<T>(d: Duration, fut: Future<T>) -> Result<T, TimeoutError>
diff --git a/crates/nova-cli/tests/snapshots/stability__std_ui.snap b/crates/nova-cli/tests/snapshots/stability__std_ui.snap
new file mode 100644
index 00000000..de64c677
--- /dev/null
+++ b/crates/nova-cli/tests/snapshots/stability__std_ui.snap
@@ -0,0 +1,35 @@
+---
+source: crates/nova-cli/tests/stability.rs
+description: "std::ui"
+---
+pub type Attr
+  Static(String, String)
+  Dynamic(String, fn() -> String)
+  Property(String, String)
+  DynProperty(String, fn() -> String)
+  On(String, fn(String))
+pub record Signal<T>
+  (private fields)
+  impl<T> Signal<T>
+    pub fn set(self, new_value: T)
+    pub fn update(self, f: fn(T) -> T)
+    pub fn value(self) -> T
+pub type View
+  Element(String, [Attr], [View])
+  Text(String)
+  DynText(fn() -> String)
+  Region(fn() -> [View])
+pub fn batch(f: fn())
+pub fn effect(f: fn())
+pub fn for_each<T>(items: Signal<[T]>, render: fn(T) -> View) -> View
+pub fn hydrate(selector: String, f: fn() -> View)
+pub fn hydrate_with<T: FromJson>(selector: String, fallback: T, f: fn(T) -> View)
+pub fn memo<T>(f: fn() -> T) -> Signal<T>
+pub fn mount(selector: String, f: fn() -> View)
+pub fn on_cleanup(f: fn())
+pub fn on_mount(f: fn())
+pub fn render_hydratable(f: fn() -> View) -> String
+pub fn render_to_string(f: fn() -> View) -> String
+pub fn root<T>(f: fn(fn()) -> T) -> T
+pub fn show(when: Signal<Bool>, then: fn() -> View) -> View
+pub fn signal<T>(initial: T) -> Signal<T>
diff --git a/crates/nova-cli/tests/snapshots/stability__std_ui_html.snap b/crates/nova-cli/tests/snapshots/stability__std_ui_html.snap
new file mode 100644
index 00000000..487fc160
--- /dev/null
+++ b/crates/nova-cli/tests/snapshots/stability__std_ui_html.snap
@@ -0,0 +1,61 @@
+---
+source: crates/nova-cli/tests/stability.rs
+description: "std::ui::html"
+---
+pub fn a(attrs: [Attr], children: [View]) -> View
+pub fn alt(value: String) -> Attr
+pub fn article(attrs: [Attr], children: [View]) -> View
+pub fn attr(name: String, value: String) -> Attr
+pub fn br(attrs: [Attr]) -> View
+pub fn button(attrs: [Attr], children: [View]) -> View
+pub fn class(value: String) -> Attr
+pub fn code(attrs: [Attr], children: [View]) -> View
+pub fn div(attrs: [Attr], children: [View]) -> View
+pub fn dyn_attr(name: String, value: fn() -> String) -> Attr
+pub fn dyn_text(content: fn() -> String) -> View
+pub fn dyn_value(v: fn() -> String) -> Attr
+pub fn element(tag: String, attrs: [Attr], children: [View]) -> View
+pub fn em(attrs: [Attr], children: [View]) -> View
+pub fn footer(attrs: [Attr], children: [View]) -> View
+pub fn form(attrs: [Attr], children: [View]) -> View
+pub fn h1(attrs: [Attr], children: [View]) -> View
+pub fn h2(attrs: [Attr], children: [View]) -> View
+pub fn h3(attrs: [Attr], children: [View]) -> View
+pub fn h4(attrs: [Attr], children: [View]) -> View
+pub fn h5(attrs: [Attr], children: [View]) -> View
+pub fn h6(attrs: [Attr], children: [View]) -> View
+pub fn header(attrs: [Attr], children: [View]) -> View
+pub fn hr(attrs: [Attr]) -> View
+pub fn href(value: String) -> Attr
+pub fn id(value: String) -> Attr
+pub fn img(attrs: [Attr]) -> View
+pub fn input(attrs: [Attr]) -> View
+pub fn label(attrs: [Attr], children: [View]) -> View
+pub fn li(attrs: [Attr], children: [View]) -> View
+pub fn name(value: String) -> Attr
+pub fn nav(attrs: [Attr], children: [View]) -> View
+pub fn ol(attrs: [Attr], children: [View]) -> View
+pub fn on(kind: String, f: fn()) -> Attr
+pub fn on_click(f: fn()) -> Attr
+pub fn on_input(f: fn(String)) -> Attr
+pub fn option(attrs: [Attr], children: [View]) -> View
+pub fn p(attrs: [Attr], children: [View]) -> View
+pub fn placeholder(value: String) -> Attr
+pub fn pre(attrs: [Attr], children: [View]) -> View
+pub fn section(attrs: [Attr], children: [View]) -> View
+pub fn select(attrs: [Attr], children: [View]) -> View
+pub fn small(attrs: [Attr], children: [View]) -> View
+pub fn span(attrs: [Attr], children: [View]) -> View
+pub fn src(value: String) -> Attr
+pub fn strong(attrs: [Attr], children: [View]) -> View
+pub fn style(value: String) -> Attr
+pub fn table(attrs: [Attr], children: [View]) -> View
+pub fn tbody(attrs: [Attr], children: [View]) -> View
+pub fn td(attrs: [Attr], children: [View]) -> View
+pub fn text(content: String) -> View
+pub fn textarea(attrs: [Attr], children: [View]) -> View
+pub fn th(attrs: [Attr], children: [View]) -> View
+pub fn thead(attrs: [Attr], children: [View]) -> View
+pub fn tr(attrs: [Attr], children: [View]) -> View
+pub fn ul(attrs: [Attr], children: [View]) -> View
+pub fn value(v: String) -> Attr
diff --git a/crates/nova-cli/tests/snapshots/stability__std_ui_router.snap b/crates/nova-cli/tests/snapshots/stability__std_ui_router.snap
new file mode 100644
index 00000000..4d785b83
--- /dev/null
+++ b/crates/nova-cli/tests/snapshots/stability__std_ui_router.snap
@@ -0,0 +1,16 @@
+---
+source: crates/nova-cli/tests/stability.rs
+description: "std::ui::router"
+---
+pub component HistoryRouter(routes: [Route])
+pub record Route
+  pub path: String
+  pub component: fn() -> View
+pub component Router(routes: [Route])
+pub fn found(routes: [Route], location: String) -> Bool
+pub fn link(attrs: [Attr], children: [View]) -> View
+pub fn navigate(to: String)
+pub fn static_paths(routes: [Route]) -> [String]
+pub fn use_params() -> Map<String, String>
+pub fn use_query() -> Map<String, String>
+pub fn with_location<T>(location: String, f: fn() -> T) -> T
diff --git a/crates/nova-cli/tests/snapshots/stability__std_ui_ssr.snap b/crates/nova-cli/tests/snapshots/stability__std_ui_ssr.snap
new file mode 100644
index 00000000..25a2dd92
--- /dev/null
+++ b/crates/nova-cli/tests/snapshots/stability__std_ui_ssr.snap
@@ -0,0 +1,22 @@
+---
+source: crates/nova-cli/tests/stability.rs
+description: "std::ui::ssr"
+---
+pub record Dist
+  (private fields)
+  impl Dist
+    pub fn file(self, req: Request) -> Option<Response>
+    pub async fn open(dir: String) -> Result<Dist, IoError>
+    pub fn respond(self, status: Int, page: Page) -> Response
+pub record Page
+  pub body: String
+  pub data: Option<String>
+pub record Site
+  pub address: String
+  pub dist: String
+  pub routes: [Route]
+  pub render: fn(String) -> Page
+pub fn document(template: String, page: Page) -> String
+pub fn page(location: String, f: fn() -> View) -> Page
+pub fn page_with<T: ToJson>(location: String, data: T, f: fn(T) -> View) -> Page
+pub async fn serve(site: Site) -> Result<(), IoError>
````

- [ ] **Step 4: Run.** The build and the stability test twice, each a
  command of its own:

  ```sh
  { echo "Task 2 Step 4, before the build"; df -m / | tail -1; } >> "$P/exec62/logs/df.log"; tail -n 1 "$P/exec62/logs/df.log"
  cargo build --locked --workspace
  cargo test --locked --workspace --no-run
  CI=1 cargo test --locked --workspace --test stability
  CI=1 cargo test --locked --workspace --test stability
  { echo "Task 2 Step 4, after the build"; df -m / | tail -1; } >> "$P/exec62/logs/df.log"; tail -n 1 "$P/exec62/logs/df.log"
  git status --short
  ```

  Expected: each `Finished`; `3 passed` twice (0.17 s each in the replay);
  `git status --short` prints nothing. Then `S` in three runs, then `SH >
  "$P/exec62/sh-2.txt" 2>&1` with its build, each as the Conventions' block
  writes it, with this step's labels. Expected: `1310 1 8` (125 s), `2 0 0`
  (2 s) and `1548 0 2` (187 s): `2860 1 10 116`, Task 1's and
  `stability.rs`'s three in the third run (`grep -c 'Running
  tests/stability.rs' "$P/exec62/s-c.txt"` prints 1), the IPv6 test the one
  failure; `SH` 71 passed, 196.06 s in the replay. Then `cleantmp`.
- [ ] **Step 5: The checks,** fmt and clippy on both toolchains, each a
  command of its own:

  ```sh
  cargo fmt --all -- --check
  { echo "Task 2 Step 5, before the stable clippy"; df -m / | tail -1; } >> "$P/exec62/logs/df.log"; tail -n 1 "$P/exec62/logs/df.log"
  cargo clippy --locked --all-targets --all-features -- -D warnings
  cargo clippy --locked --all-features --test selfhost -- -D warnings
  { echo "Task 2 Step 5, before the 1.100 clippy"; df -m / | tail -1; } >> "$P/exec62/logs/df.log"; tail -n 1 "$P/exec62/logs/df.log"
  CARGO_TARGET_DIR="$P/exec62/target-1100" cargo +1.100.0 clippy --locked --all-targets --all-features -- -D warnings
  CARGO_TARGET_DIR="$P/exec62/target-1100" cargo +1.100.0 clippy --locked --all-features --test selfhost -- -D warnings
  rm -rf "$P/exec62/target-1100"
  { echo "Task 2 Step 5, after target-1100 removed"; df -m / | tail -1; } >> "$P/exec62/logs/df.log"; tail -n 1 "$P/exec62/logs/df.log"
  ```

  Expected: fmt prints nothing; each clippy command `Finished`, no
  warning: the stable ones under a second in the replay (only
  `nova-cli`'s tests are checked anew); the 1.100 ones build
  `$P/exec62/target-1100` again (29 s cold at the last commit in the third
  replay), then a second.
- [ ] **Step 6: Commit** (44 `A`: `stability.rs` and the 43 snapshots),
  with `"$P/exec62/msg-62-t2.txt"`.

### Task 3: The stability promise, the RFC process and `SECURITY.md`

**Files:** create `docs/stability.md`, `docs/rfcs/README.md`,
`docs/rfcs/template.md`, `SECURITY.md`,
`.github/ISSUE_TEMPLATE/config.yml`; modify `CONTRIBUTING.md`,
`CODE_OF_CONDUCT.md`, `.github/ISSUE_TEMPLATE/feature_request.md`,
`.github/ISSUE_TEMPLATE/bug_report.md`, `.github/PULL_REQUEST_TEMPLATE.md`,
`README.md`, `crates/README.md`, `crates/nova-cli/README.md`.

- [ ] **Step 1: The conduct contact, the user's** (decisions 16 and 20).
  The main session wrote `$P/exec62/conduct-contact.txt` in its step
  before Task 0; this step only checks it:

  ```sh
  test -s "$P/exec62/conduct-contact.txt" && grep -c '' "$P/exec62/conduct-contact.txt"
  ```

  Expected: `1` (`grep -c ''` counts a last line with or without its
  newline). Anything else (no file, an empty one, several lines): stop
  here, and the main session asks the user again, which the ledger
  records. A file that holds only a newline prints `1` here, and
  `contact62.py` stops on it in Step 4: the main session then writes the
  file again from the user's answer (the step before Task 0). No step
  prints the address.
- [ ] **Step 2: The message and the task's scripts.**

```sh
cat > "$P/exec62/msg-62-t3.txt" <<'EOF'
docs: the stability promise, the RFC process and SECURITY.md

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  `docs62.py`, the documents check (decision 25):

```sh
cat > "$P/exec62/docs62.py" <<'NOVA_62_EOF'
#!/usr/bin/env python3
"""docs62.py [CONTACT_FILE]: Task 3's documents check, run from the
repository's root (the plan's spec's section 3, against c51d9b39).

1. Each full text equals its fence in the approved spec (c51d9b39) byte for
   byte, `<repo>` written as Cargo.toml's repository, but for the user's
   ruling P1's two sentences (docs/stability.md's "How the promise is held",
   CONTRIBUTING.md's `.snap.new`), the first with the user's ruling P2's
   words (CI's MSRV job checks the workspace), each replaced exactly as the
   plan's amendment gives it; CONTRIBUTING.md is section 3.5's fence with
   c51d9b39's :5-26 (:7 replaced) before "## Two compilers", its "Pull
   Requests" :28-32 plus one bullet; CODE_OF_CONDUCT.md has the address in
   CONTACT_FILE where the spec has `<CONDUCT_CONTACT>` (with no file given,
   the placeholder itself, as the split's commit has it).
2. Each edited file differs from c51d9b39 by exactly section 3.7's edit
   (README.md's dated note compared whatever day it carries: redate.sh
   checks the day).
3. Every link in the new and edited files resolves: a relative link to a
   path in the tree, a link on the repository's URL under blob/main or
   tree/main to a path in the tree; others are listed, never fetched.
4. Every `path:line` the documents cite exists, and the line.
5. With CONTACT_FILE: no `<CONDUCT_CONTACT>` is left in any tracked or
   untracked file outside docs/superpowers (the approved spec and this
   plan name the placeholder by design).
Prints each check and a last line `docs: ok` or `docs: N FAILED`. The
address itself is never printed: every line this script prints has the
contact, when CONTACT_FILE gives one, written as `<the contact>`.
"""
import difflib
import re
import subprocess
import sys
from pathlib import Path

BASE = "c51d9b39"
SPEC = "docs/superpowers/specs/2026-11-29-phase-6-2-the-stability-policy-design.md"
PLACEHOLDER = "<CONDUCT_CONTACT>"
TICKS3, TICKS4 = "`" * 3, "`" * 4  # a fence's backticks, not written out
P1 = [
    ("docs/stability.md",
     "too. The golden programs, the WebAssembly and browser suites and the\n"
     "formatter's, manifest's, lock's and index's tests run on Linux, macOS and\n"
     "Windows on every pull request, and CI's MSRV job builds with Rust 1.78.\n",
     "too. The golden programs, the WebAssembly suite and the formatter's,\n"
     "manifest's, lock's and index's tests run on Linux, macOS and Windows on\n"
     "every pull request, the browser suites on Linux, and CI's MSRV job\n"
     "checks the workspace with Rust 1.78 (`cargo check`).\n"),
    ("CONTRIBUTING.md",
     "the old; they are not committed, and the next passing run removes them.\n"
     "CI never updates a snapshot.\n",
     "the old; they are not committed, and an `INSTA_UPDATE=always` run can\n"
     "leave an earlier one behind, so delete any `.snap.new` before committing\n"
     "(`git status` shows them). CI never updates a snapshot.\n"),
]
RULINGS = {"docs/stability.md": " with P1 and P2", "CONTRIBUTING.md": " with P1"}
failures = []
contact = None


def say(msg):
    """Print a line, the contact (when given) written as `<the contact>`."""
    print(msg.replace(contact, "<the contact>") if contact else msg)


def fail(msg):
    failures.append(msg)
    say("FAIL: " + msg)


def base_text(rel):
    return subprocess.run(["git", "show", f"{BASE}:{rel}"], check=True,
                          capture_output=True).stdout.decode("utf-8")


def now(rel):
    try:
        return Path(rel).read_bytes().decode("utf-8")
    except OSError:
        return None


def p1(rel, text):
    for path, old, new in P1:
        if path == rel:
            if text.count(old) != 1:
                sys.exit(f"docs62: P1's sentence not once in the spec's text of {rel}")
            text = text.replace(old, new)
    return text


if len(sys.argv) > 2 or not Path("Cargo.toml").is_file():
    sys.exit("usage: python3 docs62.py [CONTACT_FILE], from the repository's root")
if len(sys.argv) == 2:
    raw = Path(sys.argv[1]).read_text(encoding="utf-8") if Path(sys.argv[1]).is_file() else ""
    contact = raw.strip()
    if not contact or "\n" in contact or "<" in contact or ">" in contact:
        sys.exit("docs62: the contact file is missing, empty, or not one line: stop")
spec = base_text(SPEC)
REPO = re.search(r'^repository = "([^"]+)"$', base_text("Cargo.toml"), re.M).group(1)
FULL = {"3.1": "docs/stability.md", "3.2": "docs/rfcs/README.md", "3.3": "docs/rfcs/template.md",
        "3.4": "SECURITY.md", "3.6": "CODE_OF_CONDUCT.md"}


def fence_of(num):
    m = re.search(r"^### " + re.escape(num) + r" .*?^" + TICKS4 + r"markdown\n(.*?)^" + TICKS4 + "$", spec,
                  re.M | re.S)
    return m.group(1).replace("<repo>", REPO)


# 1. The full texts.
for num, rel in FULL.items():
    want = p1(rel, fence_of(num))
    if rel == "CODE_OF_CONDUCT.md" and contact is not None:
        assert want.count(PLACEHOLDER) == 1
        want = want.replace(PLACEHOLDER, contact)
    got = now(rel)
    if got is None:
        fail(f"{rel} is missing")
    elif got != want:
        fail(f"{rel} differs from spec §{num}" + RULINGS.get(rel, ""))
    else:
        say(f"ok  {rel}: §{num}{RULINGS.get(rel, '')}"
            f"{' and the contact' if rel == 'CODE_OF_CONDUCT.md' and contact else ''}, byte for byte "
            f"({got.count(chr(10))} lines)")
block = fence_of("3.5")
old = base_text("CONTRIBUTING.md").split("\n")
kept = old[4:26]
assert kept[2] == "1. Install Rust (MSRV 1.78): https://rustup.rs"
kept[2] = "1. Install Rust (1.78 or newer; see below): https://rustup.rs"
cut = block.index("\n## Two compilers\n") + 1
want = p1("CONTRIBUTING.md", block[:cut] + "\n".join(kept) + "\n\n" + block[cut:])
got = now("CONTRIBUTING.md")
if got is None:
    fail("CONTRIBUTING.md is missing")
elif got != want:
    fail("CONTRIBUTING.md differs from §3.5's fence with :5-26 and P1")
else:
    say(f"ok  CONTRIBUTING.md: §3.5 with today's :5-26 (:7 replaced) and P1, byte for byte ({got.count(chr(10))} lines)")
    pr_old = "\n".join(old[27:32])
    pr_new = got[got.index("## Pull Requests"):got.index("\n\n## Security and conduct")]
    if pr_new != pr_old + "\n- Update the snapshots when std's API or a command's `--help` changes":
        fail("CONTRIBUTING.md's Pull Requests is not :28-32 plus one bullet")
    else:
        say("ok  CONTRIBUTING.md: Pull Requests = :28-32 + one bullet")

# 2. The edits.
sec37 = spec[spec.index("### 3.7 "):spec.index("## 4. ")]
blocks = [b.replace("<repo>", REPO)
          for b in re.findall(r"^" + TICKS3 + r"(?:markdown|yaml)\n(.*?)^" + TICKS3 + "$", sec37, re.M | re.S)]
readme_section, readme_note, config_yml, pr_block, crates_readme, cli_links = blocks


def inline(after):
    at = sec37.index(after) + len(after)
    return " ".join(sec37[at:].split("`")[1].split())


def L(text):
    return text[:-1].split("\n") if text.endswith("\n") else text.split("\n")


def check_edit(rel, expected):
    text = now(rel)
    if text is None:
        fail(f"{rel} is missing")
        return
    a, b = base_text(rel).split("\n"), text.split("\n")
    ops = [(t, i1, i2, b[j1:j2]) for t, i1, i2, j1, j2 in
           difflib.SequenceMatcher(a=a, b=b, autojunk=False).get_opcodes() if t != "equal"]
    if ops != expected:
        fail(f"{rel}: its edit is not the spec's")
    else:
        say(f"ok  {rel}: exactly the spec's edit (+{sum(len(o[3]) for o in ops)} -{sum(o[2] - o[1] for o in ops)})")


rb = base_text("README.md").split("\n")
assert rb[129] == "records the gate." and rb[131] == "---" and rb[185].startswith("- CLI flag names")
want = rb[:130] + [""] + L(readme_section) + rb[130:186] + [""] + L(readme_note) + rb[186:]
readme = now("README.md")
day = re.sub(r"^\*\*Amended \d{4}-\d{2}-\d{2} \(6\.2, ADR 0064\):\*\*", "**Amended 2026-11-29 (6.2, ADR 0064):**",
             readme or "", count=1, flags=re.M)
if day.split("\n") != want:
    fail("README.md is not c51d9b39's with §3.7's section after :130 and its dated note after :186")
else:
    say("ok  README.md: §3.7's section after :130 and its dated note after :186 (the note's day: redate.sh)")
fr = (now(".github/ISSUE_TEMPLATE/feature_request.md") or "").split("\n")
wrapped = fr[20:-1]
if " ".join(wrapped) != inline("`:21` becomes a comment: ") or any(len(w) > 72 for w in wrapped):
    fail("feature_request.md's comment is not the spec's words wrapped at 72")
check_edit(".github/ISSUE_TEMPLATE/feature_request.md", [("replace", 20, 21, wrapped)])
check_edit(".github/ISSUE_TEMPLATE/bug_report.md", [
    ("insert", 5, 5, ["", inline("after the front matter\n(`:5`), ")]),
    ("replace", 28, 29, [inline("`:29` becomes ")])])
check_edit(".github/PULL_REQUEST_TEMPLATE.md", [("insert", 18, 18, L(pr_block) + [""])])
check_edit("crates/README.md", [("replace", 9, 11, L(crates_readme)[2:])])
check_edit("crates/nova-cli/README.md", [("insert", 82, 82, L(cli_links))])
if now(".github/ISSUE_TEMPLATE/config.yml") != config_yml:
    fail(".github/ISSUE_TEMPLATE/config.yml differs from §3.7")
else:
    say(f"ok  .github/ISSUE_TEMPLATE/config.yml: §3.7, byte for byte ({config_yml.count(chr(10))} lines)")

# 3. Links; 4. citations.
FILES = list(FULL.values()) + ["CONTRIBUTING.md", "README.md", ".github/ISSUE_TEMPLATE/config.yml",
                               ".github/ISSUE_TEMPLATE/feature_request.md", ".github/ISSUE_TEMPLATE/bug_report.md",
                               ".github/PULL_REQUEST_TEMPLATE.md", "crates/README.md", "crates/nova-cli/README.md"]
tree = set(subprocess.run(["git", "ls-files", "--cached", "--others", "--exclude-standard"], check=True,
                          capture_output=True, text=True).stdout.split("\n"))
dirs = {str(par) for p in tree for par in Path(p).parents}
counts = {"relative": 0, "repo": 0, "other": 0}
others = set()


def resolve(target, src):
    parts = []
    for x in (Path(src).parent / target.split("#")[0]).as_posix().split("/"):
        if x == "..":
            parts.pop()
        elif x not in (".", ""):
            parts.append(x)
    q = "/".join(parts)
    return q in tree or q in dirs


cites = 0
for rel in FILES:
    text = now(rel) or ""
    links = re.findall(r"\]\(([^)\s]+)\)", text) + (re.findall(r"url: (\S+)", text) if rel.endswith(".yml") else [])
    for t in links:
        if t.startswith(REPO + "/blob/main/") or t.startswith(REPO + "/tree/main/"):
            counts["repo"] += 1
            path = t.split("/main/", 1)[1]
            if path not in tree and path not in dirs:
                fail(f"{rel}: {t} names no path in the tree")
        elif re.match(r"[a-z]+:", t):
            counts["other"] += 1
            others.add(t.replace(REPO, "<repo>"))
        else:
            counts["relative"] += 1
            if not resolve(t, rel):
                fail(f"{rel}: the relative link {t} does not resolve")
    for m in re.finditer(r"`?([\w./-]+\.(?:rs|md|toml|yml|nova|json|js)):(\d+)(?:-(\d+))?", text):
        cites += 1
        path, a = m.group(1), int(m.group(2))
        if path not in tree:
            fail(f"{rel}: cites {m.group(0)}, no such file")
        elif a > Path(path).read_text(encoding="utf-8").count("\n"):
            fail(f"{rel}: cites {m.group(0)}, past the end")
say(f"ok? links: {counts['relative']} relative, {counts['repo']} on the repository's blob/main, "
    f"{counts['other']} other, not fetched: {sorted(others)}")
say(f"ok? path:line citations: {cites}")

# 5. No placeholder left.
if contact is not None:
    left = subprocess.run(["git", "grep", "--untracked", "-l", "-F", PLACEHOLDER, "--", ".",
                           ":(exclude)docs/superpowers"], capture_output=True, text=True).stdout.split()
    if left:
        fail(f"{PLACEHOLDER} is left in {left}")
    else:
        say(f"ok  no {PLACEHOLDER} left outside docs/superpowers")
say("docs: ok" if not failures else f"docs: {len(failures)} FAILED")
sys.exit(1 if failures else 0)
NOVA_62_EOF
```

  `contact62.py`, the contact's fill (decision 20):

```sh
cat > "$P/exec62/contact62.py" <<'NOVA_62_EOF'
#!/usr/bin/env python3
"""contact62.py CONTACT_FILE: Task 3's fill, run from the repository's root
after the documents' patch. CONTACT_FILE holds the conduct contact the user
gave, one line, which the main session wrote before the task (the plan
names the file, never the address). It stops, changing nothing, if the
file is missing or empty, holds more than one line, or holds `<` or `>`,
or if CODE_OF_CONDUCT.md does not hold `<CONDUCT_CONTACT>` exactly once;
else it writes the address in the placeholder's place, the line's other
words as they were (no line is re-wrapped, so every `path:line` stays),
and prints the line number, never the address."""
import sys
from pathlib import Path

PLACEHOLDER = "<CONDUCT_CONTACT>"
FILE = "CODE_OF_CONDUCT.md"
if len(sys.argv) != 2:
    sys.exit("usage: python3 contact62.py CONTACT_FILE")
src = Path(sys.argv[1])
contact = src.read_text(encoding="utf-8").strip() if src.is_file() else ""
if not contact:
    sys.exit(f"contact62: {src} is missing or empty: stop, and the main session asks the user")
if "\n" in contact or "<" in contact or ">" in contact:
    sys.exit(f"contact62: {src} is not one line of an address: stop, and the main session asks the user")
text = Path(FILE).read_text(encoding="utf-8")
if text.count(PLACEHOLDER) != 1:
    sys.exit(f"contact62: {FILE} holds {PLACEHOLDER} {text.count(PLACEHOLDER)} times, not once: stop")
line = text[:text.index(PLACEHOLDER)].count("\n") + 1
Path(FILE).write_text(text.replace(PLACEHOLDER, contact), encoding="utf-8")
print(f"contact62: {FILE}:{line} holds the contact ({len(contact)} characters)")
NOVA_62_EOF
```

  `promises62.py`, the promises against the built `nova`:

```sh
cat > "$P/exec62/promises62.py" <<'NOVA_62_EOF'
"""promises62.py NOVA WORK: Task 3's promise checks, docs/stability.md's
promises against the built `nova` (NOVA, `target/debug/nova`): the exit
codes, row by row; `nova fmt`'s 2; `nova run` passing the program's own
code; `nova lsp`'s 0 and 1; `NOVA_INDEX` and `NOVA_HOME`; `dist/`'s six
entries and `init({ wasm, print })` (Node). WORK (`$P/exec62/promises`)
is removed and made afresh. No network: the package index is a local
directory, and no case runs `nova login`, which checks a token with
GitHub. Prints each case and a last line `promises: N ok, M not`.
"""
import hashlib
import json
import os
import shutil
import subprocess
import sys
import tarfile
from pathlib import Path

NOVA = Path(sys.argv[1]).resolve()
WORK = Path(sys.argv[2]).resolve()
shutil.rmtree(WORK, ignore_errors=True)
WORK.mkdir(parents=True)
HOME = WORK / "home"
results = []


def env(**extra):
    e = dict(os.environ)
    e.update(NO_COLOR="1", NOVA_HOME=str(HOME))
    e.pop("CLICOLOR_FORCE", None)
    e.pop("NOVA_INDEX", None)
    for k, v in extra.items():
        if v is None:
            e.pop(k, None)
        else:
            e[k] = str(v)
    return e


def run(args, cwd=WORK, stdin=None, **extra):
    return subprocess.run([str(NOVA)] + args, cwd=cwd, input=stdin, capture_output=True,
                          env=env(**extra), timeout=300)


def write(path, text):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text)


def case(row, label, args, want, cwd=WORK, stdin=None, check=None, **extra):
    p = run(args, cwd=cwd, stdin=stdin, **extra)
    ok = p.returncode == want and (check is None or check(p))
    results.append((ok, row, label, p.returncode, want))
    print(f"{'ok ' if ok else 'BAD'} [{row}] {label}: exit {p.returncode} (want {want})")
    if not ok:
        print("   stdout:", p.stdout.decode(errors="replace")[-600:])
        print("   stderr:", p.stderr.decode(errors="replace")[-600:])
    return p


def manifest(name, extra=""):
    return f'[package]\nname = "{name}"\nversion = "0.1.0"\nedition = "2026"\n{extra}'


# Files.
write(WORK / "ok.nova", "fn main() {\n    println(\"hi\")\n}\n")
write(WORK / "bad.nova", "fn main() {\n    let x: Int = \"s\"\n}\n")
write(WORK / "syntax.nova", "fn main( {\n")
write(WORK / "ugly.nova", "fn main() {println(\"hi\")}\n")
write(WORK / "exit3.nova", "fn main() {\n    println(\"before\")\n    exit(3)\n}\n")
write(WORK / "panics.nova", "fn main() {\n    panic(\"boom\")\n}\n")
proj = WORK / "proj"
write(proj / "nova.toml", manifest("proj"))
write(proj / "src/main.nova",
      "fn main() {}\n\n@test\nfn fails() {\n    assert_eq(1, 2)\n}\n\n@test\nfn passes() {\n    assert_eq(1, 1)\n}\n")

# Exit 0.
case("0", "nova check ok.nova", ["check", "ok.nova"], 0)
case("0", "nova run ok.nova", ["run", "ok.nova"], 0, check=lambda p: p.stdout == b"hi\n")
shutil.copy(WORK / "ugly.nova", WORK / "pretty.nova")
case("0", "nova fmt pretty.nova (formats it)", ["fmt", "pretty.nova"], 0)
case("0", "nova fmt --check (formatted)", ["fmt", "--check", "pretty.nova"], 0)
case("0", "nova --version", ["--version"], 0)
# Exit 1.
case("1", "errors in the program: nova check bad.nova", ["check", "bad.nova"], 1)
case("1", "errors in the program: nova run bad.nova", ["run", "bad.nova"], 1)
case("1", "errors in the program: nova build bad.nova", ["build", "bad.nova", "-o", "badbin"], 1)
case("1", "errors in the program: nova build --target wasm bad.nova",
     ["build", "--target", "wasm", "bad.nova", "-o", "baddist"], 1)
case("1", "errors in the program: nova parse --check syntax.nova", ["parse", "--check", "syntax.nova"], 1)
case("1", "a test that failed: nova test", ["test"], 1, cwd=proj)
case("1", "nova fmt --check finding a file", ["fmt", "--check", "ugly.nova"], 1,
     check=lambda p: b"would reformat" in p.stdout)
case("1", "other error: nova check missing.nova", ["check", "missing.nova"], 1)
case("1", "other error: nova add outside a project", ["add", "foo"], 1)
case("1", "other error: nova new on an existing directory", ["new", "proj"], 1)
case("1", "other error: nova doc outside a project", ["doc"], 1)
# Exit 2.
case("2", "unknown command", ["frobnicate"], 2)
case("2", "unknown flag (top)", ["--frob"], 2)
case("2", "unknown flag (check)", ["check", "--frob"], 2)
case("2", "unknown flag (fmt)", ["fmt", "--frob"], 2)
case("2", "argument missing: nova new", ["new"], 2)
case("2", "argument missing: no command", [], 2)
case("2", "argument missing: --target with no value", ["build", "--target"], 2)
case("2", "argument extra: nova update a b", ["update", "a", "b"], 2)
case("2", "argument extra: nova lsp x", ["lsp", "x"], 2)
case("2", "bad value: --target arm", ["build", "--target", "arm", "ok.nova"], 2)
# nova fmt: 2 on any error.
case("fmt", "nova fmt missing.nova", ["fmt", "missing.nova"], 2)
case("fmt", "nova fmt syntax.nova", ["fmt", "syntax.nova"], 2)
case("fmt", "nova fmt --check syntax.nova", ["fmt", "--check", "syntax.nova"], 2)
case("fmt", "nova fmt --stdin (syntax error)", ["fmt", "--stdin"], 2, stdin=b"fn main( {\n")
case("fmt", "nova fmt outside a project, no paths", ["fmt"], 2)
# nova run: the program's own code, as its native build's.
build = run(["build", "exit3.nova", "-o", "exit3bin"])
native = subprocess.run([str(WORK / "exit3bin")], capture_output=True).returncode if build.returncode == 0 else None
print(f"    native exit3bin: build exit {build.returncode}, run exit {native}")
case("run", "nova run exit3.nova (exit(3))", ["run", "exit3.nova"], 3,
     check=lambda p: p.stdout == b"before\n")
pbuild = run(["build", "panics.nova", "-o", "panicsbin"])
pnative = subprocess.run([str(WORK / "panicsbin")], capture_output=True).returncode if pbuild.returncode == 0 else None
print(f"    native panicsbin: build exit {pbuild.returncode}, run exit {pnative}")
case("run", "nova run panics.nova (the native build's code)", ["run", "panics.nova"],
     pnative if pnative is not None else -6)
# nova lsp: 0 after shutdown then exit, 1 otherwise.


def lsp_frame(obj):
    body = json.dumps(obj).encode()
    return b"Content-Length: %d\r\n\r\n" % len(body) + body


init = lsp_frame({"jsonrpc": "2.0", "id": 1, "method": "initialize",
                  "params": {"processId": None, "rootUri": None, "capabilities": {}}})
inited = lsp_frame({"jsonrpc": "2.0", "method": "initialized", "params": {}})
shutdown = lsp_frame({"jsonrpc": "2.0", "id": 2, "method": "shutdown"})
exit_ = lsp_frame({"jsonrpc": "2.0", "method": "exit"})
case("lsp", "shutdown then exit", ["lsp"], 0, stdin=init + inited + shutdown + exit_)
case("lsp", "exit without shutdown", ["lsp"], 1, stdin=init + inited + exit_)
case("lsp", "end of input, no exit", ["lsp"], 1, stdin=init + inited)

# NOVA_HOME and NOVA_INDEX: a local index with one package, `geom`.
geom = WORK / "geom"
write(geom / "nova.toml", manifest("geom"))
write(geom / "src/lib.nova", "pub fn area() -> Int { 9 }\n")
pk = run(["package"], cwd=geom)
print(f"    nova package: exit {pk.returncode}")
tarballs = list((geom / "target/package").glob("*.nova-pkg"))
index = WORK / "index"
write(index / "config.json", json.dumps({"dl": "dl/{name}-{version}.nova-pkg"}))
(index / "dl").mkdir(parents=True)
shutil.copy(tarballs[0], index / "dl" / tarballs[0].name)
cksum = hashlib.sha256(tarballs[0].read_bytes()).hexdigest()
write(index / "ge/om/geom", json.dumps(
    {"name": "geom", "vers": "0.1.0", "deps": [], "cksum": cksum, "v": 1},
    separators=(",", ":")) + "\n")
app = WORK / "app"
write(app / "nova.toml", manifest("app"))
write(app / "src/main.nova", "import geom\n\nfn main() {\n    println(\"${area()}\")\n}\n")
home2 = WORK / "home-moved"
case("env", "NOVA_INDEX names another index: nova add geom@0.1", ["add", "geom@0.1"], 0, cwd=app,
     NOVA_INDEX=index, NOVA_HOME=home2)
case("env", "nova run from that index's package", ["run"], 0, cwd=app,
     check=lambda p: p.stdout == b"9\n", NOVA_INDEX=index, NOVA_HOME=home2)
lock = (app / "nova.lock").read_text() if (app / "nova.lock").exists() else ""
print("    nova.lock's index line:", [l for l in lock.split("\n") if l.startswith("index")])
cached = sorted(str(p.relative_to(home2)) for p in home2.rglob("*") if p.is_file())
print("    files under the moved NOVA_HOME:", cached[:6], "...", len(cached))
moved_ok = any(c.startswith("registry") for c in cached)
results.append((moved_ok, "env", "NOVA_HOME moves the cache (registry/ under it)", 0, 0))
print(f"{'ok ' if moved_ok else 'BAD'} [env] NOVA_HOME moves ~/.nova: registry/ under it")
# (No `nova login` here: it checks the token with GitHub, over the network.)
case("env", "NOVA_INDEX at a missing directory fails", ["add", "geom@0.1"], 1, cwd=app,
     NOVA_INDEX=WORK / "no-index", NOVA_HOME=WORK / "home-3")

# dist/: what `nova build --target wasm` writes; app.js's init({ wasm, print }).
page = WORK / "page"
write(page / "nova.toml", manifest("page"))
write(page / "src/main.nova", "fn main() {\n    println(\"out line\")\n    eprintln(\"err line\")\n}\n")
write(page / "public/logo.txt", "logo\n")
case("dist", "nova build --target wasm", ["build", "--target", "wasm"], 0, cwd=page)
dist = page / "dist"
listing = sorted(p.name + ("/" if p.is_dir() else "") for p in dist.iterdir())
print("    dist/:", listing)
want = ["app.js", "app.wasm", "assets/", "index.html", "manifest.json", "package.json"]
results.append((listing == want, "dist", "dist/ holds exactly the six", 0, 0))
print(f"{'ok ' if listing == want else 'BAD'} [dist] dist/ = {want}")
# init: `wasm` replaces fetching app.wasm; `print(fd, text)` takes each write.
shutil.move(str(dist / "app.wasm"), str(page / "moved.wasm"))
probe = WORK / "probe.mjs"
probe.write_text(
    "import { readFile } from 'node:fs/promises';\n"
    f"const init = (await import({json.dumps((dist / 'app.js').as_uri())})).default;\n"
    f"const wasm = await readFile({json.dumps(str(page / 'moved.wasm'))});\n"
    "const got = [];\n"
    "await init({ wasm, print: (fd, text) => got.push([fd, text]) });\n"
    "console.log(JSON.stringify(got));\n")
node = subprocess.run(["node", str(probe)], capture_output=True, timeout=120)
got = node.stdout.decode().strip()
print("    init({ wasm, print }) writes:", got, node.stderr.decode()[-300:])
try:
    writes = json.loads(got)
except ValueError:
    writes = []
joined = {fd: "".join(t for f, t in writes if f == fd) for fd in (1, 2)}
init_ok = node.returncode == 0 and joined == {1: "out line\n", 2: "err line\n"}
results.append((init_ok, "dist", "init({ wasm, print }): bytes used, fd 1 and 2", 0, 0))
print(f"{'ok ' if init_ok else 'BAD'} [dist] init's wasm (app.wasm moved away) and print(fd, text): {joined}")

bad = [r for r in results if not r[0]]
print(f"promises: {len(results) - len(bad)} ok, {len(bad)} not")
sys.exit(1 if bad else 0)
NOVA_62_EOF
```

  `redate.sh`, the notes' days (decision 29), for this task and Task 4:

```sh
cat > "$P/exec62/redate.sh" <<'NOVA_62_EOF'
#!/usr/bin/env bash
# redate.sh [--check] docs|records DATE: date a commit's own notes DATE
# (YYYY-MM-DD, the commit's day in UTC), as the spec's section 9 has it:
# each note and the ADR take the day of the commit that writes them.
#   docs:    Task 3's block dates README.md's note 2026-11-29, one place,
#            "**Amended DATE (6.2, ADR 0064):**".
#   records: Task 4's block dates four places 2026-11-29: ADR 0064's
#            Status, "Accepted (DATE). Branch"; the plan's 6.2 note,
#            "**Amended DATE (6.2, branch"; and the master spec's two notes
#            (section 1.9's and Phase 6's), "**Amended DATE (branch ..., ADR".
#            The CHANGELOG's `### Added` and `### Changed` carry no day.
# Each place is found by the words around it and rewritten whatever date
# it holds, so the script can run again; with --check nothing is written.
# Then it checks, against c51d9b39 over that set's files alone: each place
# holds DATE; no line the set removes holds a date; and every other date in
# the lines it adds is history, exactly as written, whatever DATE is: in
# docs/rfcs/README.md RFC 0001's acceptance, 2026-10-17; in ADR 0064 the
# spec's approval, the user's decisions and part 1's measurements, each of
# 2026-11-29, and the user's ruling P2, the split and its replay, each of
# 2026-11-30; in the plan's note the user's rulings P1 of 2026-11-29 and
# P2 of 2026-11-30. Dates in file names (DATE-phase-...) are names, not
# dates. A removed line that holds a date is named by its file and the
# date, never by its text. Run from the repository's root, after the
# set's block is applied, before or after its commit.
set -euo pipefail
MODE=write
if [ "${1:-}" = --check ]; then MODE=check; shift; fi
SET=${1:-}; D=${2:-}
case "$SET" in docs|records) ;; *) echo "usage: redate.sh [--check] docs|records DATE" >&2; exit 1 ;; esac
[[ $D =~ ^20[0-9][0-9]-[01][0-9]-[0-3][0-9]$ ]] && [ "$(date -u -d "$D" +%F 2>/dev/null)" = "$D" ] ||
  { echo "redate: not a date: $D" >&2; exit 1; }
MODE=$MODE SET=$SET D=$D python3 - <<'PY'
import collections, os, re, subprocess, sys
D, MODE, SET = os.environ["D"], os.environ["MODE"], os.environ["SET"]
DATE = r"\d{4}-\d{2}-\d{2}"
B = re.escape("`claude/loving-archimedes-frtf5q-62`")
ADR, PLAN, MS = "docs/adr/0064-the-stability-promise.md", "docs/phase-6-plan.md", "nova-spec/00-MASTER-SPEC.md"
DOCS = ["docs/stability.md", "docs/rfcs/README.md", "docs/rfcs/template.md", "SECURITY.md", "CONTRIBUTING.md",
        "CODE_OF_CONDUCT.md", ".github/ISSUE_TEMPLATE/config.yml", ".github/ISSUE_TEMPLATE/feature_request.md",
        ".github/ISSUE_TEMPLATE/bug_report.md", ".github/PULL_REQUEST_TEMPLATE.md", "README.md", "crates/README.md",
        "crates/nova-cli/README.md"]
SETS = {
    "docs": (DOCS, [("README.md's note", "README.md", r"(?m)^(\*\*Amended )(%s)( \(6\.2, ADR 0064\):\*\*)" % DATE, 1)],
             {"docs/rfcs/README.md": {"2026-10-17": 1}}),
    "records": ([ADR, "CHANGELOG.md", PLAN, MS], [
        ("ADR 0064's Status", ADR, r"(?m)^(Accepted \()(%s)(\)\. Branch %s)$" % (DATE, B), 1),
        ("the plan's 6.2 note", PLAN, r"(?m)^(\*\*Amended )(%s)( \(6\.2, branch %s,)$" % (DATE, B), 1),
        ("the master spec's two notes", MS, r"(?m)^(\*\*Amended )(%s)( \(branch %s, ADR)$" % (DATE, B), 2),
    ], {ADR: {"2026-11-29": 3, "2026-11-30": 6}, PLAN: {"2026-11-29": 1, "2026-11-30": 1}}),
}
FILES, PLACES, HISTORY = SETS[SET]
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
                        "--src-prefix=a/", "--dst-prefix=b/", "-U0", "c51d9b39", "--", *FILES],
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
found = {f: dict(collections.Counter(re.findall(r"(%s)(?!-phase)" % DATE, t))) for f, t in texts.items()}
found = {f: c for f, c in found.items() if c}
for f in sorted(set(found) | set(HISTORY)):
    ok = found.get(f, {}) == HISTORY.get(f, {})
    bad += not ok
    print(f"redate: history in {f}: {', '.join(f'{k} {v}' for k, v in sorted(found.get(f, {}).items()))}"
          + ("" if ok else f"  <- FAILED, expected {HISTORY.get(f, {})}"))
gone = [(f, l) for f, l in lines("-") if re.search(DATE, l)]
for f, l in gone:
    print(f"redate: FAILED: a removed line holds a date: {f}: {', '.join(re.findall(DATE, l))}")
bad += len(gone)
print("redate: ok" if not bad else "redate: FAILED")
sys.exit(1 if bad else 0)
PY
NOVA_62_EOF
```

- [ ] **Step 3: The check fails.**
  `python3 "$P/exec62/docs62.py" > "$P/exec62/t3-before.txt" 2>&1; echo
  "exit $?"; grep -c '^FAIL' "$P/exec62/t3-before.txt"; tail -1
  "$P/exec62/t3-before.txt"`. Expected: `exit 1`, `14`, `docs: 14
  FAILED`: `docs/stability.md`, `docs/rfcs/README.md`,
  `docs/rfcs/template.md` and `SECURITY.md` missing; `CODE_OF_CONDUCT.md`,
  `CONTRIBUTING.md` and `README.md` differing, and `config.yml`, missing,
  reported as differing; the feature
  template's comment twice (its words, its edit); the bug and pull request
  templates and both crates' READMEs not edited.
- [ ] **Step 4: The documents, and the contact.** `patch_block t3-docs`
  (the block below), then `python3 "$P/exec62/contact62.py"
  "$P/exec62/conduct-contact.txt"`. Expected: the patch prints nothing;
  `contact62: CODE_OF_CONDUCT.md:12 holds the contact (N characters)`, N
  the address's length. The line is not re-wrapped, so every
  `CODE_OF_CONDUCT.md:` citation in ADR 0064 holds.

<!-- patch t3-docs -->
````diff
diff --git a/.github/ISSUE_TEMPLATE/bug_report.md b/.github/ISSUE_TEMPLATE/bug_report.md
index fbedeaf3..3d2f4588 100644
--- a/.github/ISSUE_TEMPLATE/bug_report.md
+++ b/.github/ISSUE_TEMPLATE/bug_report.md
@@ -4,6 +4,8 @@ about: Report a bug in the Nova compiler or toolchain
 labels: bug
 ---
 
+<!-- A security vulnerability? Please do not open an issue: report it privately, as SECURITY.md says. -->
+
 ## Bug Description
 
 <!-- Clear description of what went wrong -->
@@ -26,6 +28,6 @@ labels: bug
 
 ## Environment
 
-- Nova version:
+- Nova version (nova --version):
 - OS:
 - Rust version (if building from source):
diff --git a/.github/ISSUE_TEMPLATE/config.yml b/.github/ISSUE_TEMPLATE/config.yml
new file mode 100644
index 00000000..54905840
--- /dev/null
+++ b/.github/ISSUE_TEMPLATE/config.yml
@@ -0,0 +1,8 @@
+blank_issues_enabled: true
+contact_links:
+  - name: Report a security vulnerability
+    url: https://github.com/Sakeerin/nova/security/advisories/new
+    about: Please report it privately, as SECURITY.md says, never in a public issue.
+  - name: Propose a change to Nova's stability promise (an RFC)
+    url: https://github.com/Sakeerin/nova/blob/main/docs/rfcs/README.md
+    about: From 1.0.0, language changes, new std modules, commands and manifest keys start as an RFC.
diff --git a/.github/ISSUE_TEMPLATE/feature_request.md b/.github/ISSUE_TEMPLATE/feature_request.md
index 2f6c423e..11b1476e 100644
--- a/.github/ISSUE_TEMPLATE/feature_request.md
+++ b/.github/ISSUE_TEMPLATE/feature_request.md
@@ -18,4 +18,9 @@ labels: enhancement
 
 ## Notes
 
-<!-- Does this require an RFC? Breaking change? Phase gate? -->
+<!-- Does this change what Nova promises (docs/stability.md)? From
+1.0.0, a language change, a new std module or prelude name, a new
+command, a new nova.toml key, a new format version, an edition or any
+breaking change needs an RFC: see docs/rfcs/README.md. A function or
+method in an existing std module, or a flag on an existing command, can
+go straight to a pull request. -->
diff --git a/.github/PULL_REQUEST_TEMPLATE.md b/.github/PULL_REQUEST_TEMPLATE.md
index 4f1da6c2..aff7ef3b 100644
--- a/.github/PULL_REQUEST_TEMPLATE.md
+++ b/.github/PULL_REQUEST_TEMPLATE.md
@@ -16,6 +16,15 @@
 - [ ] New tests added for new functionality
 - [ ] CHANGELOG.md updated
 
+## Stability
+
+<!-- See docs/stability.md. Tick what applies. -->
+
+- [ ] Changes nothing the stability promise covers
+- [ ] Changes std's public API or a command's `--help`: the snapshots are updated, and the diff is meant
+- [ ] Needs an RFC (docs/rfcs/README.md): RFC ____
+- [ ] Breaks the promise, or is an exception: recorded in CHANGELOG.md and an ADR
+
 ## Phase Gate Criteria
 
 <!-- If this PR advances a phase gate, list which criteria it satisfies -->
diff --git a/CODE_OF_CONDUCT.md b/CODE_OF_CONDUCT.md
index cfd12b47..0cf1b821 100644
--- a/CODE_OF_CONDUCT.md
+++ b/CODE_OF_CONDUCT.md
@@ -1,7 +1,17 @@
 # Code of Conduct
 
-Nova follows the [Contributor Covenant](https://www.contributor-covenant.org/) Code of Conduct v2.1.
+Nova follows the [Contributor Covenant](https://www.contributor-covenant.org/version/2/1/code_of_conduct/)
+Code of Conduct v2.1, in its issues, pull requests and reviews, and
+wherever someone speaks for the project.
 
 Be respectful, inclusive, and constructive. Harassment of any kind will not be tolerated.
 
-Report issues to the maintainers.
+## Reporting
+
+Report behaviour that breaks it to the maintainer, privately, at
+<CONDUCT_CONTACT>. Every report is read, answered and kept confidential.
+The maintainer decides what follows, as the Covenant's enforcement
+guidelines describe: a correction, a warning, a temporary ban or a
+permanent one. For content on GitHub itself, GitHub's own reporting is
+open to you too. A security vulnerability is not a conduct matter: see
+[`SECURITY.md`](SECURITY.md).
diff --git a/CONTRIBUTING.md b/CONTRIBUTING.md
index 74a7bb39..5261e5e3 100644
--- a/CONTRIBUTING.md
+++ b/CONTRIBUTING.md
@@ -1,10 +1,36 @@
 # Contributing to Nova
 
-Thank you for your interest in contributing!
+Thank you for your interest in contributing! This page says who decides,
+how a change lands, and the rules that hold Nova together.
+
+## Who decides
+
+Nova has one maintainer, the repository's owner, who reviews and merges
+every change and decides what this page leaves open. A decision that
+departs from the specifications in `nova-spec/` is recorded as an ADR in
+`docs/adr/`. From `1.0.0`, a change to what Nova promises is decided as
+an RFC in `docs/rfcs/`.
+
+## How a change lands
+
+- **A fix, a test, documentation or a speed-up:** open a pull request.
+- **Something larger:** open an issue first, so its shape is agreed
+  before the work.
+- **A change to the stability promise**
+  ([`docs/stability.md`](docs/stability.md)): from `1.0.0`, an RFC first;
+  [`docs/rfcs/README.md`](docs/rfcs/README.md) says which changes need
+  one.
+
+The maintainer's own work, and large contributions, are designed before
+they are built: a design spec in `docs/superpowers/specs/`, then a plan
+in `docs/superpowers/plans/`, each approved by the maintainer; then the
+work on a branch, reviewed, as one pull request. Every pull request needs
+CI green on Linux, macOS and Windows, and is merged by rebase on the
+maintainer's word; nothing merges itself.
 
 ## Development Setup
 
-1. Install Rust (MSRV 1.78): https://rustup.rs
+1. Install Rust (1.78 or newer; see below): https://rustup.rs
 2. Clone the repo
 3. `cargo build --workspace`
 4. `cargo test --workspace`
@@ -25,8 +51,55 @@ Use conventional commits: `feat:`, `fix:`, `chore:`, `docs:`, `refactor:`, `test
 - No `unwrap()` outside tests
 - All public items have rustdoc
 
+## Two compilers
+
+Nova has two compilers. The Rust `nova`, in `crates/`, is the one
+released. N, in `selfhost/`, is Nova's compiler written in Nova: it is
+not shipped, and the self-hosting differential holds it to the Rust
+`nova`, byte for byte. N has the lexer, the parser, the resolver, the
+type checker, MIR and the LLVM IR emitter. A change to one of those
+parts, a diagnostic's words, order, notes, labels or fixes included,
+changes both compilers in the same pull request
+(docs/adr/0056-the-self-hosted-type-checker-and-the-full-hir-dump.md
+§16). Both type-check std, so a change to std must pass both. The other
+parts (the formatter, the language server, the WebAssembly backend, the
+package manager, `nova doc`) exist once.
+
+## The stability promise and its snapshots
+
+`docs/stability.md` says what each release keeps working. Snapshot tests
+hold two parts of it: std's public signatures, one snapshot per module,
+and every command's `--help` (`crates/nova-cli/tests/stability.rs`, the
+snapshots in `crates/nova-cli/tests/snapshots/`). A change to either
+makes them fail and print the difference. Check that the change is
+meant, then update them:
+
+```sh
+INSTA_UPDATE=always cargo test -p nova-cli --test stability
+```
+
+(in PowerShell, `$env:INSTA_UPDATE = "always"` first), and commit the
+changed `.snap` files with the change, so that the review sees them. A
+run without the variable leaves the new text in `.snap.new` files beside
+the old; they are not committed, and an `INSTA_UPDATE=always` run can
+leave an earlier one behind, so delete any `.snap.new` before committing
+(`git status` shows them). CI never updates a snapshot.
+
+## The minimum Rust version
+
+`nova` builds with Rust 1.78, which CI's MSRV job checks, so write code
+that 1.78 compiles. The minimum is raised only on the maintainer's
+decision, as `docs/stability.md` says.
+
 ## Pull Requests
 
 - One logical change per PR
 - Include tests for new functionality
 - Update CHANGELOG.md
+- Update the snapshots when std's API or a command's `--help` changes
+
+## Security and conduct
+
+Report a vulnerability privately, as [`SECURITY.md`](SECURITY.md) says,
+never in an issue. Everyone taking part follows the
+[Code of Conduct](CODE_OF_CONDUCT.md).
diff --git a/README.md b/README.md
index d088fb50..1ef5163d 100644
--- a/README.md
+++ b/README.md
@@ -129,6 +129,17 @@ byte for byte. [`selfhost/README.md`](selfhost/README.md) says how to
 build and run it; [ADR 0060](docs/adr/0060-the-bootstrap-gate-and-its-tolerances.md)
 records the gate.
 
+### Stability and contributing
+
+From `1.0.0`, Nova keeps a stability promise: the language, std, the
+`nova` command, `nova.toml`, `nova.lock` and the package index's format
+change only as [`docs/stability.md`](docs/stability.md) allows, and a
+change to the promise starts as an [RFC](docs/rfcs/README.md).
+[`CONTRIBUTING.md`](CONTRIBUTING.md) says how a change lands,
+[`SECURITY.md`](SECURITY.md) how to report a vulnerability privately,
+and [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md) what everyone taking part
+agrees to. [`CHANGELOG.md`](CHANGELOG.md) lists each release's changes.
+
 ---
 
 ## How to use this bundle
@@ -185,6 +196,11 @@ Read `00-MASTER-SPEC.md` first. It tells you what order to read the rest of the
 - Stdlib internal implementation
 - CLI flag names (within reason)
 
+**Amended 2026-11-29 (6.2, ADR 0064):** from `1.0.0`, the commands and
+flags `--help` shows are part of Nova's stability promise
+(`docs/stability.md`), so their names are no longer flexible; an error
+message's wording still is.
+
 ---
 
 ## Quick-start commands for Claude Code
diff --git a/SECURITY.md b/SECURITY.md
new file mode 100644
index 00000000..e44933b8
--- /dev/null
+++ b/SECURITY.md
@@ -0,0 +1,76 @@
+# Security policy
+
+## Supported versions
+
+Only the latest release of Nova gets fixes, security fixes included. They
+are made on `main` and ship in the next release; there are no release
+branches and no backports. From `1.0.0`, 0.x releases get none.
+
+| Version | Supported |
+|---|---|
+| The latest release | Yes |
+| Any earlier release | No: upgrade to the latest |
+
+std and Nova's runtime are compiled into each program, so a fix to either
+reaches a program only when it is rebuilt with the fixed `nova`.
+
+## Reporting a vulnerability
+
+Please do not open a public issue. Report it privately through GitHub:
+the repository's **Security** tab, then **Report a vulnerability**
+([the form](https://github.com/Sakeerin/nova/security/advisories/new)).
+Only the maintainer sees the report. Please include the version
+(`nova --version`), your system, what you did, what happened, and what
+an attacker could gain; a small program or command line that shows it
+helps most.
+
+## What to expect
+
+Nova has one maintainer, and these are commitments one person can keep:
+- an acknowledgement within 7 days;
+- an assessment (whether it is a vulnerability, how serious, which
+  releases it affects), and news as the fix goes;
+- a fix in a release as soon as it is ready;
+- coordinated disclosure: the details stay private until the fixed
+  release is out, or for up to 90 days from the report, whichever comes
+  first, unless we agree on another date; a flaw already being exploited
+  may be disclosed sooner;
+- credit in the advisory and the CHANGELOG, unless you would rather not
+  be named. There is no bug bounty.
+
+## Disclosure
+
+When the fix is released, a GitHub security advisory for the repository
+names the affected and fixed versions, with a CVE, requested through
+GitHub, when one is warranted; the release's CHANGELOG entry lists it
+under "Security"; and the affected versions of the `nova-*` crates may
+be yanked on crates.io, which hides them from new resolution and keeps
+them for lockfiles that already name them (`docs/releasing.md`). Release
+archives and the VS Code extension's published versions stay, so the fix
+is always a new version. Packages in Nova's package index cannot be
+yanked.
+
+## Scope
+
+In scope: `nova` itself (the compiler, the formatter, the language
+server, the package client, the documentation generator and the dev
+server); std and the runtime, which every program carries (a flaw in
+std's HTTP request parser or JSON reader, for example); the install
+scripts and the release archives (the scripts check an archive against
+the release's `SHA256SUMS`, which shows it is intact, not who made it);
+the VS Code extension; and the playground's sandbox. The Rust crates'
+API is outside the stability promise, but a vulnerability in them is in
+scope.
+
+Out of scope: bugs in programs written in Nova; packages in the package
+index, which their authors maintain; N in `selfhost/`, which is not
+shipped; and running a program or its tests, which runs that program's
+code by design.
+
+## Audits
+
+No external security audit has been done. Before `1.0.0` the repository
+adds its own hardening: a threat model, inventories of `unsafe` code and
+of dependencies, fuzzing, and a dependency check in CI. This page will
+say when each is in place, and where an audit's report is, if one is
+done.
diff --git a/crates/README.md b/crates/README.md
index a6e012dd..5b84db6f 100644
--- a/crates/README.md
+++ b/crates/README.md
@@ -7,8 +7,13 @@ generator.
 
 Its API is internal to `nova`. It is published only so that `nova` can be
 installed from crates.io, and it changes with every release, without
-notice. Every crate of a release depends on the others at exactly that
-release's version.
+notice: it is outside Nova's
+[stability promise](https://github.com/Sakeerin/nova/blob/main/docs/stability.md),
+which covers the language, std and the `nova` command. Every crate of a
+release depends on the others at exactly that release's version.
+
+To report a vulnerability, see the repository's
+[security policy](https://github.com/Sakeerin/nova/blob/main/SECURITY.md).
 
 To install `nova`:
 
diff --git a/crates/nova-cli/README.md b/crates/nova-cli/README.md
index 16710b33..c648631b 100644
--- a/crates/nova-cli/README.md
+++ b/crates/nova-cli/README.md
@@ -80,6 +80,8 @@ say in their READMEs how to run each.
 
 - [The repository](https://github.com/Sakeerin/nova): the language's
   documentation, the changelog and the releases.
+- [What each release keeps working](https://github.com/Sakeerin/nova/blob/main/docs/stability.md),
+  from `1.0.0`, and [how to report a vulnerability](https://github.com/Sakeerin/nova/blob/main/SECURITY.md).
 - The VS Code extension is **Nova Language Tools** by `sakeerin`, on the
   Marketplace and Open VSX
   (`code --install-extension sakeerin.vscode-nova`), and each release
diff --git a/docs/rfcs/README.md b/docs/rfcs/README.md
new file mode 100644
index 00000000..616f3b2d
--- /dev/null
+++ b/docs/rfcs/README.md
@@ -0,0 +1,74 @@
+# RFCs
+
+An RFC, a request for comments, proposes a change to what Nova promises
+([`../stability.md`](../stability.md)) and records the decision on it.
+Each is a file here, `NNNN-short-title.md`, written from
+[`template.md`](template.md).
+
+## When an RFC is needed
+
+From `1.0.0`, a change needs an RFC when it enters or changes the
+promise, which is hard to take back:
+- a breaking change, other than the soundness and security fixes the
+  stability page lists as exceptions, which an ADR records;
+- a change to the language: syntax, a keyword, what a construct means,
+  an attribute;
+- a new std module, or a new name in std's prelude;
+- a new `nova` command;
+- a new `nova.toml` key or table;
+- a new format version of `nova.lock` or of the index line;
+- a new edition.
+
+Anything else is a pull request, with no RFC: a fix, documentation,
+speed, a new function, type, method or impl in an existing std module, a
+new flag on an existing command, a new warning or error code, a
+deprecation, a change to `nova fmt`'s style. When it changes std's API or
+a command's `--help`, the snapshot diff in the pull request is its
+record. Raising the minimum Rust version takes an ADR. In doubt, ask in
+an issue; the maintainer may ask for an RFC. Before `1.0.0`, each
+sub-phase's approved design spec and ADR stand in for an RFC
+([ADR 0062](../adr/0062-phase-6-scope.md), decision 5).
+
+## How an RFC goes
+
+1. Talk first, if you like, in an issue (the "Feature Request" template).
+2. Copy `template.md` to `NNNN-short-title.md`, `NNNN` being the next
+   number taken neither by a file here nor by an open RFC pull request
+   (0002 is next), and fill it in, with **Status: Proposed**.
+3. Open a pull request titled "RFC NNNN: ...". The discussion happens
+   there; revise the file as it goes.
+4. The maintainer decides on the pull request, and writes the decision
+   and its reasons there and in the RFC's header. A **breaking** RFC stays
+   open at least 7 days from the pull request's opening before it can be
+   accepted.
+5. The pull request is merged with the RFC's new status, whatever the
+   decision, so every number and its reasons stay; no number is reused.
+6. An accepted RFC is built in later pull requests. An ADR records what
+   was built, and the RFC's status becomes **Implemented**, with the
+   release that shipped it.
+
+## States
+
+| Status | Meaning |
+|---|---|
+| Proposed | Open for discussion on its pull request. |
+| Accepted | The maintainer accepted it; it may be built. |
+| Declined | The maintainer declined it; its header gives the reasons. |
+| Withdrawn | Its author withdrew it. |
+| Postponed | Not now; a later pull request may propose it again. |
+| Implemented | Built and released, in the version its header names. |
+| Superseded | Replaced by the later RFC its header names. |
+
+## Who decides
+
+The maintainer, the repository's owner, who is today Nova's only
+maintainer. If more maintainers join, this page will say how they decide.
+
+## RFCs 0000 and 0001
+
+- **0000, the language overview,** is Informational and predates this
+  process. Its MMTk and Tokio points describe the plan as first written,
+  not what was built; the specifications in `nova-spec/` and the ADRs say
+  what was.
+- **0001, component syntax,** was accepted on 2026-10-17 with ADR 0043,
+  before this process, and built in Phase 4.4, released in `0.4.0`.
diff --git a/docs/rfcs/template.md b/docs/rfcs/template.md
new file mode 100644
index 00000000..f584b4de
--- /dev/null
+++ b/docs/rfcs/template.md
@@ -0,0 +1,46 @@
+# RFC NNNN: Title
+
+- **Status:** Proposed
+- **Opened:** YYYY-MM-DD, in pull request #NNN
+- **Breaking:** no / yes (a breaking RFC stays open at least 7 days)
+- **Decision:** the maintainer's, with its date and reasons, once made
+- **Implemented:** the release, and the ADR that records it, once built
+
+## Summary
+
+One paragraph: what changes, and for whom.
+
+## Motivation
+
+What users cannot do, or do badly, today, with examples.
+
+## The design, for users
+
+How it reads and how it is used: Nova examples and, for a command or a
+key, the command lines and manifests.
+
+## The design, in detail
+
+Exact enough to build and test: grammar, typing rules, std signatures, a
+command's flags and exit codes, a key's values, a format's fields.
+
+## Compatibility
+
+Which part of the stability promise it touches; whether it breaks
+anything, and for whom; the edition, if any; what it deprecates, and when
+that goes; what the snapshot tests will show.
+
+## Both compilers and both targets
+
+What changes in the Rust `nova` and in N (`selfhost/`), natively and on
+WebAssembly, and in the playground.
+
+## Drawbacks
+
+## Alternatives
+
+What else was considered, doing nothing included, and why not.
+
+## Unresolved questions
+
+## Not in this RFC
diff --git a/docs/stability.md b/docs/stability.md
new file mode 100644
index 00000000..0ba86c76
--- /dev/null
+++ b/docs/stability.md
@@ -0,0 +1,211 @@
+# Nova's stability promise
+
+From `1.0.0` on, what works with one `1.x` release of Nova keeps working
+with every later `1.x` release. This page says what the promise covers,
+what it leaves out, and how each part may change. Before `1.0.0` it is
+not yet in force (see "Before 1.0.0").
+
+## What is promised
+
+1. **The language, at edition `"2026"`.** A program that one 1.x release
+   accepts is accepted by every later 1.x release, and does what it did.
+2. **std's public API, on both targets,** native and WebAssembly: every
+   public module, item, field, variant, method, trait method and impl
+   that std's documentation shows, with the signature it shows, and the
+   behaviour the documentation states; `std/dom` on WebAssembly too.
+3. **The `nova` command:** its commands, the flags and arguments each
+   command's `--help` shows, their defaults, and the exit codes below.
+4. **`nova.toml`:** a manifest that a 1.x release accepts is accepted by
+   later 1.x releases, each key meaning what it meant.
+5. **`nova.lock`, `version = 1`:** a later 1.x release reads every lock
+   an earlier one wrote.
+6. **The package index's format:** the index line (`v = 1`) and the
+   index's `config.json` (`dl`, `api`). A package that a 1.x release
+   published stays installable by later 1.x releases.
+7. **`nova fmt`'s style** changes only in a minor release, never a patch,
+   and that release's CHANGELOG says what changed: a project whose
+   `nova fmt --check` fails after the upgrade runs `nova fmt` once.
+8. **A WebAssembly build's `dist/`:** the files `nova build --target
+   wasm` writes there (the page, `app.js`, `app.wasm`, `manifest.json`,
+   `package.json`, `assets/`), and `app.js`'s default export, `init`,
+   with its options `wasm` (the module's bytes, in place of fetching
+   `app.wasm`) and `print(fd, text)` (each write to standard output, 1,
+   or standard error, 2).
+9. **Two environment variables:** `NOVA_HOME`, which moves `~/.nova`,
+   and `NOVA_INDEX`, which names another package index.
+
+### Exit codes
+
+| Code | Meaning |
+|---|---|
+| 0 | The command succeeded. |
+| 1 | The command failed: errors in the program, a test that failed, `nova fmt --check` finding a file to format, or any other error. |
+| 2 | The command line is wrong: an unknown command or flag, or an argument missing or extra. |
+
+Four commands differ. `nova fmt` exits 2 on any error, not only a wrong
+command line. `nova run`, once the program has started, exits with the
+program's own code, and `nova build --ssg` with its server's when the
+server fails. `nova lsp` exits 0 after the protocol's `shutdown` and
+`exit`, and 1 otherwise. Any other code, such as 101 when `nova` itself
+panics, is a bug to report.
+
+## What is not promised
+
+- **Anything `--help` does not show:** the hidden flags (`nova parse
+  --dump-tokens` and `--dump-ast`, `nova check --dump-resolution`,
+  `--dump-hir` and `--dump-mir`) and any hidden command, which serve
+  Nova's own tests.
+- **`nova parse`,** a command for debugging, though `--help` lists it:
+  its output and flags may change in any release.
+- **The words of output meant for people:** diagnostics' messages,
+  labels, notes and suggestions, and their order; `nova test`'s report;
+  progress lines; the prose of `--help`. A diagnostic's code is promised
+  as below. No output is meant for machines yet; the RFC that adds one
+  will make its format part of the promise.
+- **The Rust crates** (`nova-*` on crates.io), published so that
+  `cargo install nova-cli` works; their API changes with every release.
+- **N,** the compiler written in Nova in `selfhost/`, which is not
+  shipped.
+- **What a build generates** beyond item 8: `app.wasm`'s imports and
+  exports, the rest of `app.js`, `manifest.json`'s contents, and a
+  native build's runtime ABI, LLVM IR, objects and symbols.
+- **The playground,** the language server's set of features, the VS Code
+  extension, and `nova doc`'s HTML and URLs.
+- **Performance:** speed, memory, binary size and compile time.
+- **Behaviour the documentation leaves open,** such as an order it does
+  not state, a panic's message, or timing.
+- **Other `NOVA_` environment variables,** which serve Nova's own tests
+  and tools; and anything else this page does not name.
+
+## Error codes
+
+Every diagnostic carries a code, such as `E0042` or `M0003`. A code that
+a release has used keeps its meaning and is never given to another
+diagnostic. A release may add codes, for new diagnostics; split a code,
+giving some of its cases a new code while the old one keeps the rest or
+is retired; and retire a code that is no longer emitted, whose entry the
+error index keeps, marked retired. Which code a given program gets is not
+promised: a fix may give it another code, or none. A warning does not
+become an error, except as an exception (below).
+
+## Semantic versioning
+
+From `1.0.0`, every release follows [semantic
+versioning](https://semver.org/spec/v2.0.0.html).
+- **A patch release** (`1.4.1`) fixes bugs, security flaws and
+  documentation, and may make Nova faster. It adds nothing to the
+  promise and never raises the minimum Rust version.
+- **A minor release** (`1.5.0`) may also add language features that
+  break no program, std items, modules, methods and impls, commands,
+  flags, `nova.toml` keys, warnings, error codes and format versions; it
+  may deprecate, change `nova fmt`'s style, raise the minimum Rust
+  version, and introduce a new edition.
+- **A major release** (`2.0.0`) is the only release that may break the
+  promise outside an edition. None is planned.
+
+**Breaking** means that a program, manifest, lock, index or command line
+a 1.x release accepted is refused by a later one, or means something
+else. For std: removing or renaming an item, field, variant, method or
+impl; changing a signature; adding a private field to a record whose
+fields were all public; adding a required method to a public trait;
+changing documented behaviour. For the `nova` command: removing or
+renaming a command or flag, or changing a default or an exit code's
+meaning. **Not breaking:** fixing a bug so that Nova does what its
+documentation says; a new warning, since a warning never stops a build; a
+new name in std's prelude, since a program's own item of that name hides
+it. An addition that can, rarely, change what a name or method call
+reaches, such as a new method on a std type that a program also gets from
+a trait of its own, counts as an addition, and the CHANGELOG names it.
+
+A new std module that programs `import`, as they import `dom` and `ui`,
+reserves its name: a project module or dependency of that name stops
+building, so such a module needs an RFC that weighs it. A new keyword
+comes only with a new edition.
+
+**Exceptions.** Two kinds of fix may break a program in a minor or patch
+release: a **soundness fix**, when Nova accepted a program its rules
+refuse (a type error it missed, say), and a **security fix**, when
+keeping the old behaviour would leave users exposed. Each is recorded in
+the CHANGELOG, with what to change, and in an ADR.
+
+## Editions
+
+`edition = "2026"` is the only edition. Every `nova.toml` names its
+edition, and a release refuses one it does not know (M0003). A file
+compiled outside a project, with no `nova.toml` (a loose `main.nova`, the
+playground), is edition 2026.
+
+A change that would break programs can come only in a new edition, which
+a project takes up by changing its `edition`. A new edition is proposed
+by an RFC and arrives in a minor release. It may add keywords and
+reserved names, change defaults and syntax, and hide deprecated items
+from code written in it. It leaves every earlier edition as it was: a
+release that knows an edition compiles every earlier one, packages of
+different editions build together in one program, and one std serves
+them all. When a second edition comes, its RFC also decides which edition
+a file without a `nova.toml` gets; the machinery to compile two editions
+is built with it.
+
+## Deprecation
+
+A public item, command, flag or `nova.toml` key that is to go is first
+deprecated:
+- a std item is marked `@deprecated` (which arrives before `1.0.0`) with
+  a note saying what to use instead; each use outside its own module
+  warns, on every target, and std's documentation and the language
+  server show it; a deprecated command, flag or key warns when used;
+- the CHANGELOG lists each deprecation under "Deprecated", and each
+  removal under "Removed";
+- at least two minor releases carry the warning before the release that
+  removes the item;
+- the removal comes only in a new major version, or in a new edition,
+  where code of earlier editions keeps the item.
+
+## Support
+
+Only the latest release is supported. Fixes, security fixes included,
+are made on `main` and ship in the next release, a patch or a minor one;
+there are no release branches and no backports. Moving up within 1.x is
+what the promise makes safe. From `1.0.0`, 0.x releases get no fixes.
+std and the runtime are compiled into each program, so a fix to either
+reaches a program when it is rebuilt with the fixed `nova`.
+[`SECURITY.md`](../SECURITY.md) says how to report a vulnerability.
+
+## The minimum Rust version
+
+Building `nova` from source (`cargo install nova-cli --locked`, or a
+checkout) needs Rust 1.78 or newer; the release archives, the install
+scripts and programs written in Nova need no Rust.
+- The minimum is raised only on the maintainer's decision, recorded in
+  an ADR, and only in a minor release, never a patch. The CHANGELOG names
+  the new minimum and, when the raise can be planned, the release before
+  says it is coming.
+- A security advisory that only a newer Rust can fix, in a dependency
+  held back for 1.78, can force a raise; the next minor release then
+  follows promptly, with it.
+- CI's MSRV job checks every pull request with Rust 1.78. A raise
+  changes the workspace's `rust-version`, that job, `CONTRIBUTING.md`
+  and this page together.
+
+## Before 1.0.0, and changing the promise
+
+Nova is at 0.x, and the promise takes effect at `1.0.0`. Until then a
+minor release may break things, each break through an approved design
+spec and ADR, which stand in for an RFC
+([ADR 0062](adr/0062-phase-6-scope.md), decision 5). From `1.0.0`, a
+change that enters or changes the promise starts as an RFC:
+[`rfcs/README.md`](rfcs/README.md) says which changes need one and how it
+is decided. Smaller additions come as pull requests.
+
+## How the promise is held
+
+Snapshot tests (`crates/nova-cli/tests/stability.rs`) hold std's public
+signatures, one snapshot per module, and every command's `--help`, whole:
+a pull request that changes either fails until its snapshots are
+updated, so the change shows in review. They run now, before `1.0.0`
+too. The golden programs, the WebAssembly suite and the formatter's,
+manifest's, lock's and index's tests run on Linux, macOS and Windows on
+every pull request, the browser suites on Linux, and CI's MSRV job
+checks the workspace with Rust 1.78 (`cargo check`).
+
+Found a break? Open an issue. A vulnerability: see `SECURITY.md`.
````

- [ ] **Step 5: The day.** `bash "$P/exec62/redate.sh" docs "$(date -u
  +%F)"`. Expected: `redate: README.md's note (README.md): <the day>`,
  `redate: history in docs/rfcs/README.md: 2026-10-17 1`, `redate: ok`. On
  2026-11-29 it changes nothing; on another day it rewrites that one line.
- [ ] **Step 6: The checks.** The build first (it builds nothing new),
  then the checks, each a command of its own:

  ```sh
  { echo "Task 3 Step 6, before the build"; df -m / | tail -1; } >> "$P/exec62/logs/df.log"; tail -n 1 "$P/exec62/logs/df.log"
  cargo build --locked --workspace
  python3 "$P/exec62/docs62.py" "$P/exec62/conduct-contact.txt" > "$P/exec62/t3-docs.txt" 2>&1; echo "exit $?"; cat "$P/exec62/t3-docs.txt"
  python3 "$P/exec62/promises62.py" target/debug/nova "$P/exec62/promises" > "$P/exec62/t3-promises.txt" 2>&1; echo "exit $?"; tail -1 "$P/exec62/t3-promises.txt"
  { echo "Task 3 Step 6, before release_manifests' build"; df -m / | tail -1; } >> "$P/exec62/logs/df.log"; tail -n 1 "$P/exec62/logs/df.log"
  NOVA_REQUIRE_NODE=1 cargo test --locked --workspace --test release_manifests 2>&1 | grep '^test result'
  cargo fmt --all -- --check
  git status --short
  ```

  Expected: `Finished`, each reading at least 6,451 MiB, `exit 0` and, as
  the replay printed it with a stand-in contact:

  ```
  ok  docs/stability.md: §3.1 with P1 and P2, byte for byte (211 lines)
  ok  docs/rfcs/README.md: §3.2, byte for byte (74 lines)
  ok  docs/rfcs/template.md: §3.3, byte for byte (46 lines)
  ok  SECURITY.md: §3.4, byte for byte (76 lines)
  ok  CODE_OF_CONDUCT.md: §3.6 and the contact, byte for byte (17 lines)
  ok  CONTRIBUTING.md: §3.5 with today's :5-26 (:7 replaced) and P1, byte for byte (105 lines)
  ok  CONTRIBUTING.md: Pull Requests = :28-32 + one bullet
  ok  README.md: §3.7's section after :130 and its dated note after :186 (the note's day: redate.sh)
  ok  .github/ISSUE_TEMPLATE/feature_request.md: exactly the spec's edit (+6 -1)
  ok  .github/ISSUE_TEMPLATE/bug_report.md: exactly the spec's edit (+3 -1)
  ok  .github/PULL_REQUEST_TEMPLATE.md: exactly the spec's edit (+9 -0)
  ok  crates/README.md: exactly the spec's edit (+7 -2)
  ok  crates/nova-cli/README.md: exactly the spec's edit (+2 -0)
  ok  .github/ISSUE_TEMPLATE/config.yml: §3.7, byte for byte (8 lines)
  ok? links: 19 relative, 8 on the repository's blob/main, 7 other, not fetched: ['<repo>', '<repo>/security/advisories/new', 'https://semver.org/spec/v2.0.0.html', 'https://www.contributor-covenant.org/version/2/1/code_of_conduct/']
  ok? path:line citations: 0
  ok  no <CONDUCT_CONTACT> left outside docs/superpowers
  docs: ok
  ```

  then `exit 0` and `promises: 43 ok, 0 not` (2.5 s in the third replay; each case
  is a line of `t3-promises.txt`, no network); `test result: ok. 8 passed`
  (the crates' READMEs); fmt prints nothing; and `git status --short`
  lists the thirteen files above (five `??`, eight ` M`).
- [ ] **Step 7: Commit** (five `A`, eight `M`), with
  `"$P/exec62/msg-62-t3.txt"`. The ledger records that the contact is in
  `CODE_OF_CONDUCT.md:12`, not the address.

### Task 4: ADR 0064, the stability promise, and the notes for 6.2

**Files:** create `docs/adr/0064-the-stability-promise.md`; modify
`CHANGELOG.md`, `docs/phase-6-plan.md`, `nova-spec/00-MASTER-SPEC.md`.

- [ ] **Step 1: The message and the records' scripts.**

```sh
cat > "$P/exec62/msg-62-t4.txt" <<'EOF'
docs: ADR 0064, the stability promise, and the notes for 6.2

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  `cites64.py`, ADR 0064's citations, each `path:line` with the words its
  lines must hold:

```sh
cat > "$P/exec62/cites64.py" <<'NOVA_62_EOF'
#!/usr/bin/env python3
"""cites64.py: Task 4's citation check of ADR 0064, run from the repository's
root (as 6.1's cites63.py).

Usage: python3 cites64.py [ADR]

Every backticked `path:line` (or `:line`, `:a-b`) in ADR 0064, in order,
is a row of ROWS: (the citation's text, the file it names, words that
must occur in the cited lines). Each row's file must exist in the working
tree, the lines must exist, the first and last cited lines must not be
blank, and every word must occur within the cited lines. A citation in
the ADR not in ROWS, or out of order, fails. Prints each row and a last
line `cites: ok N` or `cites: FAILED`.
"""
import re
import sys

ADR = "docs/adr/0064-the-stability-promise.md"
PLAN = "docs/phase-6-plan.md"
A62 = "docs/adr/0062-phase-6-scope.md"
MS = "nova-spec/00-MASTER-SPEC.md"
ST = "docs/stability.md"
RF = "docs/rfcs/README.md"
SEC = "SECURITY.md"
CI = ".github/workflows/ci.yml"
OL = "crates/nova-doc/src/outline.rs"
SR = "crates/nova-cli/tests/stability.rs"
CLI = "crates/nova-cli/"

NOT_CITES = set()

ROWS = [
    ("`docs/phase-6-plan.md:103-106`", PLAN, ["**P6, stability:**", "the Rust crates (internal), N, or diagnostic wording", "an RFC process and `SECURITY.md`"]),
    ("`:124-125`", PLAN, ["**P11, MSRV:** keep 1.78, with a written policy", "user's word (an advisory may force one)"]),
    ("`docs/adr/0062-phase-6-scope.md:146-156`", A62, ["5. **The stability promise** (P6), written in 6.2 and in force from", "a sub-phase's approved spec and its ADR stand as that RFC", "`1.0.0`."]),
    ("`:183-185`", A62, ["11. **The MSRV stays 1.78** (P11)", "in a pin held back for 1.78 may force one."]),
    ("`:186-191`", A62, ["12. **No new crate, rustup target or CI tool without the user's word,**", "the Pages actions in 6.8."]),
    ("`crates/nova-cli/Cargo.toml:44`", CLI + "Cargo.toml", ["nova-doc = { workspace = true }"]),
    ("`:74`", CLI + "Cargo.toml", ["insta = { workspace = true }"]),
    ("`nova-spec/00-MASTER-SPEC.md:99-102`", MS, ["### 1.9 Versioning & Stability", "RFC required", "semver strict, edition system", "minimum 2 minor versions before removal"]),
    ("`crates/nova-pm/src/manifest.rs:13-14`", "crates/nova-pm/src/manifest.rs", ["The only edition this nova knows.", 'pub const EDITION: &str = "2026";']),
    ("`crates/nova-cli/src/cmd/parse.rs:37-50`", CLI + "src/cmd/parse.rs", ["#[arg(long, hide = true, conflicts_with_all = [\"ast\", \"check\"])]", "dump_tokens", "#[arg(hide = true"]),
    ("`docs/stability.md:3-6`", ST, ["From `1.0.0` on, what works with one `1.x` release of Nova keeps working", "not yet in force"]),
    ("`docs/stability.md:8-35`", ST, ["## What is promised", "1. **The language, at edition `\"2026\"`.**", "2. **std's public API, on both targets,**", "4. **`nova.toml`:**", "5. **`nova.lock`, `version = 1`:**", "6. **The package index's format:**", "7. **`nova fmt`'s style**", "8. **A WebAssembly build's `dist/`:**", "9. **Two environment variables:** `NOVA_HOME`", "`NOVA_INDEX`"]),
    ("`:37-50`", ST, ["### Exit codes", "| 0 | The command succeeded. |", "| 2 | The command line is wrong", "Four commands differ.", "101 when `nova` itself", "panics, is a bug to report."]),
    ("`crates/nova-cli/src/cmd/fmt.rs:26-28`", CLI + "src/cmd/fmt.rs", ["0 when everything", "1 when `--check` finds a file", "2 on any", "error"]),
    ("`crates/nova-cli/src/cmd/lsp.rs:4-5`", CLI + "src/cmd/lsp.rs", ["0 after", "`shutdown` then `exit`, and 1 otherwise."]),
    ("`docs/stability.md:52-78`", ST, ["## What is not promised", "**Anything `--help` does not show:**", "**`nova parse`,**", "**The words of output meant for people:**", "**The Rust crates**", "**N,**", "**The playground,**", "**Performance:**", "**Behaviour the documentation leaves open,**", "**Other `NOVA_` environment variables,**", "anything else this page does not name."]),
    ("`docs/stability.md:80-89`", ST, ["## Error codes", "keeps its meaning and is never given to another", "retire a code that is no longer emitted", "except as an exception (below)."]),
    ("`crates/nova-diagnostics/src/lib.rs:87-94`", "crates/nova-diagnostics/src/lib.rs", ["/// A single compiler diagnostic shown to the user.", "pub struct Diagnostic {", "pub code: String,"]),
    ("`docs/stability.md:91-129`", ST, ["## Semantic versioning", "**A patch release** (`1.4.1`)", "**A minor release** (`1.5.0`)", "**A major release** (`2.0.0`)", "**Breaking** means", "**Not breaking:**", "reserves its name", "A new keyword", "**Exceptions.**", "in an ADR."]),
    ("`:125-129`", ST, ["**Exceptions.** Two kinds of fix may break a program in a minor or patch", "**soundness fix**", "**security fix**", "the CHANGELOG, with what to change, and in an ADR."]),
    ("`docs/stability.md:131-147`", ST, ["## Editions", "`edition = \"2026\"` is the only edition.", "(M0003)", "is edition 2026.", "proposed", "by an RFC and arrives in a minor release.", "is built with it."]),
    ("`docs/adr/0062-phase-6-scope.md:111-113`", A62, ["and edition rules (`40-TOOLING.md:436-439`), on Phase 3's", "backlog (ADR 0037 `:97`)."]),
    ("`docs/stability.md:149-162`", ST, ["## Deprecation", "`@deprecated`", "under \"Deprecated\"", "at least two minor releases carry the warning", "the removal comes only in a new major version, or in a new edition,", "keeps the item."]),
    ("`nova-spec/00-MASTER-SPEC.md:102`", MS, ["- **Deprecation:** minimum 2 minor versions before removal"]),
    ("`docs/stability.md:164-172`", ST, ["## Support", "Only the latest release is supported.", "no release branches and no backports", "0.x releases get no fixes", "says how to report a vulnerability."]),
    ("`SECURITY.md:3-15`", SEC, ["## Supported versions", "Only the latest release of Nova gets fixes", "| The latest release | Yes |", "rebuilt with the fixed `nova`."]),
    ("`Cargo.toml:13`", "Cargo.toml", ['rust-version = "1.78"']),
    ("`docs/stability.md:174-188`", ST, ["## The minimum Rust version", "needs Rust 1.78 or newer", "maintainer's decision, recorded in", "an ADR, and only in a minor release, never a patch.", "A security advisory that only a newer Rust can fix", "CI's MSRV job checks every pull request with Rust 1.78.", "and this page together."]),
    ("`.github/workflows/ci.yml:525`", CI, ["- run: cargo check --locked --workspace"]),
    ("`docs/rfcs/README.md:8-30`", RF, ["## When an RFC is needed", "a breaking change, other than the soundness and security fixes", "a change to the language", "a new std module, or a new name in std's prelude;", "a new `nova` command;", "a new `nova.toml` key or table;", "a new format version of `nova.lock` or of the index line;", "a new edition.", "Raising the minimum Rust version takes an ADR.", "decision 5)."]),
    ("`:32-48`", RF, ["## How an RFC goes", "(0002 is next)", "**Status: Proposed**", "\"RFC NNNN: ...\"", "The maintainer decides on the pull request", "open at least 7 days from the pull request's opening", "no number is reused.", "**Implemented**", "release that shipped it."]),
    ("`:50-60`", RF, ["## States", "| Proposed |", "| Accepted |", "| Declined |", "| Withdrawn |", "| Postponed |", "| Implemented |", "| Superseded |"]),
    ("`:62-65`", RF, ["## Who decides", "The maintainer, the repository's owner, who is today Nova's only", "this page will say how they decide."]),
    ("`:67-74`", RF, ["## RFCs 0000 and 0001", "**0000, the language overview,** is Informational", "**0001, component syntax,** was accepted on 2026-10-17 with ADR 0043,", "released in `0.4.0`."]),
    ("`docs/rfcs/template.md:1-7`", "docs/rfcs/template.md", ["# RFC NNNN: Title", "- **Status:** Proposed", "- **Opened:** YYYY-MM-DD, in pull request #NNN", "- **Breaking:**", "- **Decision:**", "- **Implemented:**"]),
    ("`SECURITY.md:17-25`", SEC, ["## Reporting a vulnerability", "Please do not open a public issue.", "**Report a vulnerability**", "Only the maintainer sees the report.", "helps most."]),
    ("`:27-39`", SEC, ["## What to expect", "an acknowledgement within 7 days;", "for up to 90 days from the report", "There is no bug bounty."]),
    ("`:41-51`", SEC, ["## Disclosure", "GitHub security advisory", "with a CVE", "under \"Security\"", "yanked on crates.io", "yanked."]),
    ("`:53-68`", SEC, ["## Scope", "In scope: `nova` itself", "std and the runtime", "the install", "the VS Code extension; and the playground's sandbox.", "Out of scope: bugs in programs written in Nova", "code by design."]),
    ("`:70-76`", SEC, ["## Audits", "No external security audit has been done.", "a threat model", "done."]),
    ("`CODE_OF_CONDUCT.md:9-17`", "CODE_OF_CONDUCT.md", ["## Reporting", "Report behaviour that breaks it to the maintainer, privately, at", "Every report is read, answered and kept confidential.", "enforcement", "GitHub's own reporting", "[`SECURITY.md`](SECURITY.md)."]),
    ("`README.md:132-141`", "README.md", ["### Stability and contributing", "[`docs/stability.md`](docs/stability.md)", "[RFC](docs/rfcs/README.md)", "[`CONTRIBUTING.md`](CONTRIBUTING.md)", "[`SECURITY.md`](SECURITY.md)", "[`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md)", "[`CHANGELOG.md`](CHANGELOG.md) lists each release's changes."]),
    ("`:199-202`", "README.md", ["(6.2, ADR 0064):** from `1.0.0`, the commands and", "so their names are no longer flexible", "message's wording still is."]),
    ("`.github/ISSUE_TEMPLATE/config.yml:1-8`", ".github/ISSUE_TEMPLATE/config.yml", ["blank_issues_enabled: true", "- name: Report a security vulnerability", "/security/advisories/new", "- name: Propose a change to Nova's stability promise (an RFC)", "/blob/main/docs/rfcs/README.md", "start as an RFC."]),
    ("`.github/ISSUE_TEMPLATE/feature_request.md:21-26`", ".github/ISSUE_TEMPLATE/feature_request.md", ["<!-- Does this change what Nova promises (docs/stability.md)?", "needs an RFC: see docs/rfcs/README.md.", "go straight to a pull request. -->"]),
    ("`.github/ISSUE_TEMPLATE/bug_report.md:7`", ".github/ISSUE_TEMPLATE/bug_report.md", ["<!-- A security vulnerability? Please do not open an issue: report it privately, as SECURITY.md says. -->"]),
    ("`.github/PULL_REQUEST_TEMPLATE.md:19-26`", ".github/PULL_REQUEST_TEMPLATE.md", ["## Stability", "<!-- See docs/stability.md. Tick what applies. -->", "- [ ] Changes nothing the stability promise covers", "the snapshots are updated, and the diff is meant", "- [ ] Needs an RFC (docs/rfcs/README.md): RFC ____", "recorded in CHANGELOG.md and an ADR"]),
    ("`crates/README.md:8-16`", "crates/README.md", ["Its API is internal to `nova`.", "[stability promise](", "which covers the language, std and the `nova` command.", "To report a vulnerability, see the repository's", "[security policy]("]),
    ("`crates/nova-cli/README.md:83-84`", CLI + "README.md", ["- [What each release keeps working](", "/docs/stability.md)", "[how to report a vulnerability](", "/SECURITY.md)."]),
    ("`crates/nova-doc/src/outline.rs:8-41`", OL, ["/// One page of a site's public API as plain text", "pub struct Outline {", "pub title: String,", "pub text: String,", "impl Site {", "pub fn outline(&self) -> Vec<Outline> {", "pages.sort_by(|a, b| a.title.cmp(&b.title));"]),
    ("`crates/nova-doc/src/lib.rs:20`", "crates/nova-doc/src/lib.rs", ["pub use outline::Outline;"]),
    ("`crates/nova-doc/src/outline.rs:124-162`", OL, ["/// A signature's HTML as plain text, on one line: its tags dropped", "`&amp;` last", "fn plain(html: &str) -> String {", '.replace("&lt;", "<")', '.replace("&amp;", "&")', "if closes && out.ends_with(',') {", "out.pop();", "out.push(' ');"]),
    ("`:65-91`", OL, ["/// A module's page: its items sorted by name, then kind", "fn module(m: &Module) -> String {", "items.sort_by(|a, b| (&a.name, a.kind.word()).cmp(&(&b.name, b.kind.word())));", "of(MemberKind::Field).chain(of(MemberKind::Variant))", "[MemberKind::AssocType, MemberKind::Method]", '"(private fields)"', "impls(&mut out, 2, &item.impls);", "impls(&mut out, 0, &m.other_impls);"]),
    ("`:43-63`", OL, ["/// std's front page: its builtins, sorted, then its primitive types,", "fn front(p: &Package) -> String {", "builtins.sort();", "primitives.sort_by_key(|pr| pr.name);", 'format!("primitive {}", pr.name)', "impls(&mut out, 2, &pr.impls);"]),
    ("`:206-298`", OL, ["#[test]", "fn the_sample_sites_pages_in_order()", "fn a_signature_is_its_text_on_one_line()", "fn a_page_sorts_its_items_methods_and_impls()", "fn a_doc_change_leaves_the_outline_and_a_type_change_does_not()"]),
    ("`:77-93`", SR, ["#[test]", "fn std_public_signatures_match_their_snapshots()", "nova_doc::document_std()", ".outline()", 'o.title.replace("::", "_")', 'assert_all("std", &pages);']),
    ("`:157-178`", SR, ["#[test]", "fn every_commands_help_matches_its_snapshot()", '"nova-stability-test-home"', "let names = commands(&top);", 'name: "help".to_string(),', 'format!("help_{name}")', 'assert_all("help", &pages);']),
    ("`:142-155`", SR, ['/// The commands `nova --help` lists under "Commands:"', "fn commands(top: &str) -> Vec<String> {", '.skip_while(|line| *line != "Commands:")', 'line.starts_with("  ") && !line.starts_with("   ")', '.filter(|name| *name != "help")']),
    ("`:119-140`", SR, ["/// `nova <args> --help`, without colour", "fn help(home: &Path, args: &[&str]) -> String {", '.env("NO_COLOR", "1")', '.env_remove("CLICOLOR_FORCE")', '.env("NOVA_HOME", home)', "assert!(out.status.success()", "assert!(err.is_empty()", "std::env::consts::EXE_SUFFIX", 'assert!(!text.contains("nova.exe")']),
    ("`:180-219`", SR, ["#[test]", "fn the_usage_line_names_nova()", "// Tested with `.exe` on every system, as Windows runs it.", '"Usage: nova.exe build [OPTIONS] [FILE]\\r\\n\\r\\nOptions:\\r\\n"', '"Usage: nova build [OPTIONS] [FILE]\\n\\nOptions:\\n"', '"Usage: nova run [FILE]\\n       nova run <COMMAND>\\n"']),
    ("`:95-117`", SR, ["/// `text` with `\\r\\n` read as `\\n`", "fn normalise(text: &str, suffix: &str) -> String {", 'format!("Usage: nova{suffix} ")', 'format!("       nova{suffix} ")', 'text.replace("\\r\\n", "\\n")', 'format!("Usage: nova {rest}")', 'format!("       nova {rest}")']),
    ("`:26-75`", SR, ["/// Assert every page against its snapshot, the rest even after one fails,", "fn assert_all(prefix: &str, pages: &[Page]) {", "catch_unwind(AssertUnwindSafe(", "description => page.description.as_str(),", "omit_expression => true,", "insta::assert_snapshot!(page.name.as_str(), page.text);", 'format!("stability__{prefix}")', "so delete them", "`INSTA_UPDATE=always cargo test -p nova-cli --test stability`"]),
    ("`CONTRIBUTING.md:68-86`", "CONTRIBUTING.md", ["## The stability promise and its snapshots", "INSTA_UPDATE=always cargo test -p nova-cli --test stability", '`$env:INSTA_UPDATE = "always"`', "commit the", "changed `.snap` files with the change", "`.snap.new`", "CI never updates a snapshot."]),
    ("`.github/workflows/ci.yml:281-286`", CI, ["browser:", "name: Browser (Chromium)", "runs-on: ubuntu-24.04"]),
    ("`:375-377`", CI, ["playground:", "name: Playground", "runs-on: ubuntu-24.04"]),
    ("`docs/stability.md:206-209`", ST, ["too. The golden programs, the WebAssembly suite and the formatter's,", "manifest's, lock's and index's tests run on Linux, macOS and Windows on", "every pull request, the browser suites on Linux, and CI's MSRV job", "checks the workspace with Rust 1.78 (`cargo check`)."]),
    ("`CONTRIBUTING.md:83-86`", "CONTRIBUTING.md", ["run without the variable leaves the new text in `.snap.new` files beside", "the old; they are not committed, and an `INSTA_UPDATE=always` run can", "leave an earlier one behind, so delete any `.snap.new` before committing", "(`git status` shows them). CI never updates a snapshot."]),
    ("`crates/nova-cli/src/main.rs:151-158`", CLI + "src/main.rs", ["match ran {", "Ok(Ran::Done(result)) => result,", "Ok(Ran::Program(program)) => {", "program.run();", "Err(panic) => std::panic::resume_unwind(panic),"]),
    ("`crates/nova-cli/src/cmd/run.rs:148-153`", CLI + "src/cmd/run.rs", ["impl Compiled {", "/// Run the program on the calling thread, which `main` makes the main", "pub fn run(self) {", "self.program.run_with_args(self.args);"]),
    ("`Cargo.toml:80`", "Cargo.toml", ['insta = { version = "1", features = ["ron"] }']),
    ("`crates/nova-cli/tests/stability.rs:67-74`", SR, ["assert!(", "failed.is_empty() && stale.is_empty(),", "these pages differ from their snapshots, or have none", "`INSTA_UPDATE=always cargo test -p nova-cli --test stability`", ".snap files with the change.\""]),
    ("`CODE_OF_CONDUCT.md:11-12`", "CODE_OF_CONDUCT.md", ["Report behaviour that breaks it to the maintainer, privately, at", "Every report is read, answered and kept confidential."]),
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
NOVA_62_EOF
```

  `recchk64.py`, the records' rule:

```sh
cat > "$P/exec62/recchk64.py" <<'NOVA_62_EOF'
#!/usr/bin/env python3
"""recchk64.py [FILE]...: Task 4's hash and privacy checks (as 6.1's
recchk63.py), run from the repository's root, before the records commit.
It reads the lines Task 4 adds against BASE, HEAD (Task 3's commit) unless
BASE64 names another (every line of an untracked file too), and every line
of each FILE given (the commit's message, its two trailer lines skipped).

hash: every word of 7 to 40 hex digits is a commit on `main` named by 8
  characters, or a word CLASSIFIED says is not a commit.
privacy: no local or scratch path, no branch but the records' own, no
  email, no model identifier or session link, no token, no person's name
  built from git (never written here), no owner's login, no conduct
  contact's placeholder, and not the contact itself (read from
  $P/exec62/conduct-contact.txt when it exists; never printed).
placeholders: no `<CI_RUN>` (the main session's ruling (a): the records
  name no CI run of their own pull request).
files: exactly the four record files differ from BASE, none else is
  untracked or changed.
Prints what it found and `recchk: ok` or `recchk: FAILED`. A failing
line is named by its file, its line number and the rule, never by its
text, so no line of CODE_OF_CONDUCT.md (the contact's) or of the contact
file is printed; a hex word found in CODE_OF_CONDUCT.md is not printed
either, only where it is.
"""
import os
import re
import subprocess
import sys

BASE = os.environ.get("BASE64", "HEAD")
MAIN = "main"
BRANCH = "claude/loving-archimedes-frtf5q-62"
FILES = {"docs/adr/0064-the-stability-promise.md", "CHANGELOG.md", "docs/phase-6-plan.md",
         "nova-spec/00-MASTER-SPEC.md"}
TRAILERS = {"Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>",
            "Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN"}
CLASSIFIED = {}
PLACEHOLDER = "<CI_RUN>"
CONDUCT = "CODE_OF_CONDUCT.md"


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
        name = w if all(f != CONDUCT for f, _ in at) else "(a word in CODE_OF_CONDUCT.md, not printed)"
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
         r"|\b(?:proto|split|exec|r|s|env|fc|fix)62\b"),
        ("a branch not the records'", r"(?<![\w/.-])(?:proto|split)/|\b[\w./-]+-ci\b"),
        ("an email", r"[\w.+-]+@[\w-]+(?:\.[\w-]+)*\.[A-Za-z]{2,}\b"),
        ("a model identifier or session link", r"\bclaude-(?:%s|instant|\d)|\b(?:%s)\b|claude\.ai/" % (fam, fam)),
        ("a token", r"\b(?:ghp|gho|ghs|ghu|ghr|github_pat)_\w{8,}"
         r"|(?<![A-Za-z0-9])(?=[A-Za-z0-9]*[A-Z])(?=[A-Za-z0-9]*[a-z])(?=[A-Za-z0-9]*[0-9])[A-Za-z0-9]{20,}(?![A-Za-z0-9])"),
        ("the conduct contact's placeholder", r"<CONDUCT_CONTACT>"),
    ]
    people = names()
    path = os.path.join(scratch, "exec62", "conduct-contact.txt")
    contact = open(path, encoding="utf-8").read().strip() if os.path.isfile(path) else ""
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
        if contact and contact.lower() in l.lower():
            print(f"FAIL {f}:{n}: the conduct contact itself")
            bad += 1
        for name in people:
            if re.search(re.escape(name), l, re.I):
                print(f"FAIL {f}:{n}: a person's name, address or the owner's login (built from git)")
                bad += 1
        if PLACEHOLDER in l:
            holders.append(f"{f}:{n}")
    for f in holders:
        print(f"FAIL {f}: {PLACEHOLDER} is left (ruling (a))")
        bad += 1
    changed = {l for l in git("diff", "--name-only", BASE).split("\n") if l}
    untracked = {l for l in git("ls-files", "--others", "--exclude-standard").split("\n") if l}
    extra = (changed | untracked) - FILES
    if extra:
        print(f"FAIL files: not records: {sorted(extra)}")
        bad += 1
    print(f"recchk: {len(lines)} lines read, {len(words)} hex words, {branches} branch names (the records'), "
          f"{len(people)} names built, {len(holders)} placeholders; files {sorted(changed | untracked)}")
    print("recchk: ok" if bad == 0 else f"recchk: FAILED ({bad})")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
NOVA_62_EOF
```

- [ ] **Step 2: The records.** `patch_block t4-records`.

<!-- patch t4-records -->
````diff
diff --git a/CHANGELOG.md b/CHANGELOG.md
index e37605c5..0a06e9fd 100644
--- a/CHANGELOG.md
+++ b/CHANGELOG.md
@@ -38,6 +38,34 @@ changes yet.
   every write to standard output (1) and error (2), whole and in order,
   in place of Node's streams or the console. Without it nothing changes
   (6.1, ADR 0063).
+- **Nova's stability promise,** `docs/stability.md`: what each 1.x
+  release keeps working from `1.0.0` (the language at edition
+  `"2026"`, std, the `nova` command and its exit codes, `nova.toml`,
+  `nova.lock`, the index's format), what it does not, and the rules for
+  error codes, editions, deprecation, support and the minimum Rust
+  version; the RFC process, `docs/rfcs/README.md`; and `SECURITY.md`,
+  which asks for vulnerabilities through GitHub's private reporting.
+  The promise takes effect at `1.0.0`; until then a minor release may
+  still break things, each break through an approved design spec and
+  its ADR (6.2, ADR 0064).
+- **Snapshot tests of std's public signatures and of every command's
+  `--help`,** `crates/nova-cli/tests/stability.rs`: one snapshot per page
+  of std's documentation (22) and one per `--help` (21), so that a pull
+  request that changes either fails until its snapshots are updated,
+  with `INSTA_UPDATE=always cargo test -p nova-cli --test stability`,
+  and the change shows in review. `nova-doc`'s `Site::outline` gives
+  each page's public signatures as plain text (6.2, ADR 0064).
+
+### Changed
+
+- **`CONTRIBUTING.md` says who decides and how a change lands:** the
+  maintainer; an issue first for something large; from `1.0.0`, an RFC
+  for a change to the promise; the two compilers' rule; how to update
+  the snapshots; the minimum Rust version; and where to report a
+  vulnerability. **`CODE_OF_CONDUCT.md`** says where to report a breach
+  of it, privately, to the maintainer. The README links them all, and
+  the issue and pull request templates and the crates' READMEs point to
+  the promise, the RFC process and `SECURITY.md` (6.2, ADR 0064).
 
 ## [0.5.0] - 2026-11-24
 
diff --git a/docs/adr/0064-the-stability-promise.md b/docs/adr/0064-the-stability-promise.md
new file mode 100644
index 00000000..b70fc878
--- /dev/null
+++ b/docs/adr/0064-the-stability-promise.md
@@ -0,0 +1,603 @@
+# ADR 0064 — The stability promise
+
+## Status
+
+Accepted (2026-11-29). Branch `claude/loving-archimedes-frtf5q-62`
+(`docs/superpowers/specs/2026-11-29-phase-6-2-the-stability-policy-design.md`,
+which the user approved on 2026-11-29 as drafted, and its plan
+`docs/superpowers/plans/2026-11-29-phase-6-2-the-stability-policy.md`),
+written as 6.2's prototype was built, from `main` at `fcab9506` (6.1,
+#155). It carries out ADR 0062 decisions 5 and 11. There was no draft
+pull request, by the spec's own recommendation; the figures here are
+local (§13), and name no CI run of this pull request, as 6.0's records
+named none of theirs. It names `main`'s commits only.
+
+The user's decisions, each of 2026-11-29 but P2, of 2026-11-30, quoted
+in the spec's §12, and P1 and P2 in its amendment; each option's name
+ends "(แนะนำ)", "recommended", and the words after it say what was
+chosen:
+- **S1** "ผมร่างใน spec คุณอนุมัติ (แนะนำ)": the documents' words
+  drafted in the spec, approved with it. **S2** "ความหมายคงเดิม ไม่ reuse
+  (แนะนำ)": a released error code keeps its meaning, never reused (§2).
+  **S3** "เฉพาะ release ล่าสุด (แนะนำ)": the latest release only (§6).
+  **S4** "สิ่งที่เข้า/เปลี่ยนสัญญา (แนะนำ)": an RFC for what enters or
+  changes the promise (§8).
+- **S5** "มี 7 วันสำหรับ breaking (แนะนำ)": the RFC's mechanics, a
+  breaking RFC open at least 7 days (§8). **S6** ""2026" เดียว, กฎ
+  edition ไป backlog (แนะนำ)": one edition, its rules on the backlog
+  (§4). **S7** "เตือน + 2 minor + ลบใน major/edition (แนะนำ)": a
+  warning, two minors' notice, removal only in a major or an edition
+  (§5).
+- **S8,** all four: "fmt: เปลี่ยนสไตล์เฉพาะ minor + แจ้ง (แนะนำ)", "dist/
+  และ init() ของ app.js (แนะนำ)", "env var ที่เขียนไว้ใน doc (แนะนำ)",
+  "exit code 0/1/2 เขียนใน policy (แนะนำ)" (§1).
+- **S9** "ADR ของคุณ ใน minor เท่านั้น (แนะนำ)": a raise of the minimum
+  Rust version on the user's word, in an ADR, in a minor release (§7).
+  **S10** "6.6 hardening (แนะนำ)": R6 in 6.6, no CI change in 6.2 (§7).
+  **S11** "GitHub private reporting, ตอบ 7 วัน, embargo 90 วัน (แนะนำ)"
+  (§9). **S12** "email ที่คุณจะให้ภายหลัง (แนะนำ)": an address the user
+  gives (§10).
+- **S13** "insta ใน nova-cli + outline จาก nova-doc (แนะนำ)" (§12).
+  **S14** "README + CONTRIBUTING + templates (แนะนำ)" (§11).
+- **The spec,** "อนุมัติตามร่าง (แนะนำ)", approved as drafted, with the
+  recommendations it made itself (§1, §3, §5, §8, §12); **the conduct
+  contact,** "ให้ทีหลัง ก่อน execute (แนะนำ)": the address given before
+  the documents are committed (§15).
+- **P1,** "แก้ถ้อยคำให้ตรงความจริง (แนะนำ)" ("make the wording match the
+  truth", recommended): the two approved sentences that the prototype
+  found the code contradicting, corrected (§14).
+- **P2,** "แก้เป็น "checks" (แนะนำ)" ("change it to 'checks'",
+  recommended): the first of them said CI's MSRV job builds with Rust
+  1.78, and the job runs `cargo check`, so it says the job checks the
+  workspace with Rust 1.78 (§14).
+
+Part 1 of the prototype wrote the documents from the spec's text, byte
+for byte, `Site::outline` and the snapshot tests, checked the promises
+against the built `nova` and ran the mutants (§13); part 2 made P1's two
+edits and wrote these records. The plan's split fixed and measured the
+prototype again on 2026-11-30, and P2's edit came that day (§13, §14).
+
+## Context
+
+The plan's P6 has the promise cover the language, std, the CLI,
+`nova.toml`, `nova.lock` and the index format, but not the hidden flags,
+the Rust crates, N or diagnostics' wording, with a written policy, an
+RFC process and `SECURITY.md` (`docs/phase-6-plan.md:103-106`); P11
+keeps the minimum Rust version at 1.78 with a written policy, a raise
+only on the user's word (`:124-125`). ADR 0062 decision 5 has the
+promise written in 6.2 and in force from `1.0.0`, and lets a
+sub-phase's approved spec and its ADR stand as the RFC until then
+(`docs/adr/0062-phase-6-scope.md:146-156`); decision 11 asks the MSRV
+policy (`:183-185`); decision 12 asks a new crate, target or CI tool in
+its sub-phase's spec (`:186-191`), and 6.2 needs none: `nova-doc` is
+already a dependency of `nova-cli` (`crates/nova-cli/Cargo.toml:44`) and
+`insta` a dev-dependency (`:74`). The master spec's §1.9
+(`nova-spec/00-MASTER-SPEC.md:99-102`) allows breaking changes before
+1.0 with an RFC, then asks strict semver, the edition system and
+"minimum 2 minor versions before removal".
+
+At `fcab9506` there was no stability page, RFC process, RFC template or
+`SECURITY.md`; `CONTRIBUTING.md`, 32 lines, said nothing of who decides,
+RFCs or the two compilers; `CODE_OF_CONDUCT.md` named no contact;
+nothing held std's signatures or the commands' flags. The edition was
+`"2026"`, the only one `nova` knows
+(`crates/nova-pm/src/manifest.rs:13-14`); the hidden flags carried
+`hide = true` (`crates/nova-cli/src/cmd/parse.rs:37-50`) or were parsed
+before clap.
+
+## Decision
+
+### 1. What is promised, and what is not (P6, S8)
+
+From `1.0.0`, what works with one 1.x release keeps working with every
+later 1.x release (`docs/stability.md:3-6`). **Promised**
+(`docs/stability.md:8-35`), P6's six as ADR 0062 decision 5 has them:
+the language at edition `"2026"`; std's public API on both targets,
+`std/dom` included, every item, field, variant, method and impl its
+documentation shows, with that signature and the behaviour it states;
+the `nova` command, its commands, the flags and arguments each
+`--help` shows and their defaults; `nova.toml`; `nova.lock` at `version
+= 1`, read backward only; the index line (`v = 1`) and the index's
+`config.json` (`dl`, `api`), a published package staying installable.
+And S8's four: `nova fmt`'s style changing only in a minor release, its
+CHANGELOG saying what changed; a WebAssembly build's `dist/` files and
+`app.js`'s `init`, with its options `wasm` and `print(fd, text)`;
+`NOVA_HOME` and `NOVA_INDEX`; and the exit codes, written down.
+
+**The exit codes** (`:37-50`), as the code has them (the spec's
+recommendation): 0 success; 1 failure, errors in the program, a failing
+test, `nova fmt --check` finding a file, any other error; 2 a wrong
+command line. Four commands differ: `nova fmt` exits 2 on any error
+(`crates/nova-cli/src/cmd/fmt.rs:26-28`); `nova run`, once the program
+has started, exits with the program's code, and `nova build --ssg` with
+its server's when the server fails; `nova lsp` exits 0 after `shutdown`
+and `exit`, else 1 (`crates/nova-cli/src/cmd/lsp.rs:4-5`). Any other
+code, 101 when `nova` panics among them, is a bug, not promised.
+
+**Not promised** (`docs/stability.md:52-78`), as the spec recommended:
+anything `--help` does not show, the hidden flags and any hidden
+command; `nova parse`, a debugging command, though `--help` lists it;
+the words of output meant for people (diagnostics' messages, labels,
+notes and suggestions, `nova test`'s report, progress lines, `--help`'s
+prose), a diagnostic's code being promised (§2); the Rust crates,
+published so that `cargo install nova-cli` works; N; what a build
+generates beyond `dist/`'s files and `init`; the playground, the
+language server's features, the VS Code extension and `nova doc`'s HTML
+and URLs; performance; behaviour the documentation leaves open; the
+other `NOVA_` variables, and anything else the page does not name.
+
+### 2. Error codes (S2)
+
+A code a release has used keeps its meaning and is never given to
+another diagnostic; a release may add codes, split one, giving some of
+its cases a new code, and retire one no longer emitted, which the error
+index keeps, marked retired; which code a given program gets is not
+promised; a warning does not become an error except as an exception
+(`docs/stability.md:80-89`). A code stays a free string on each
+diagnostic (`crates/nova-diagnostics/src/lib.rs:87-94`), allocated by
+the spec or ADR that adds it; new codes come by pull request.
+
+### 3. Semantic versioning, "breaking" and the two exceptions
+
+From `1.0.0` every release follows semantic versioning 2.0.0, as ADR
+0062 decision 4 has it (`docs/stability.md:91-129`): a
+patch release fixes bugs, security flaws and documentation, adds
+nothing to the promise and never raises the minimum Rust version; a
+minor may add language features that break no program, std items,
+commands, flags, `nova.toml` keys, warnings, error codes and format
+versions, and may deprecate, change `nova fmt`'s style, raise the
+minimum Rust version and introduce an edition; a major is the only
+release that may break the promise outside an edition, and none is
+planned.
+
+**"Breaking"** is defined for each surface (the spec's recommendation):
+a program, manifest, lock, index or command line a 1.x release accepted
+being refused by a later one, or meaning something else; for std,
+removing or renaming an item, field, variant, method or impl, changing a
+signature, adding a private field to a record whose fields were all
+public, adding a required method to a public trait, changing documented
+behaviour; for the command, removing or renaming a command or flag, or
+changing a default or an exit code's meaning. Not breaking: a fix that
+makes Nova do what its documentation says; a new warning; a new name in
+std's prelude, which a program's own item hides. An addition that can,
+rarely, change what a name or method call reaches counts as an addition,
+and the CHANGELOG names it. A new std module that programs `import`
+reserves its name, so it needs an RFC; a new keyword comes only with a
+new edition.
+
+**The exceptions** (`:125-129`): a soundness fix, when Nova accepted a
+program its rules refuse, and a security fix, when keeping the old
+behaviour would leave users exposed, may break a program in a minor or
+patch release; each is recorded in the CHANGELOG, with what to change,
+and in an ADR.
+
+### 4. Editions (S6)
+
+`edition = "2026"` is the only edition; every `nova.toml` names its
+edition, and a release refuses one it does not know with M0003; a file
+compiled outside a project, a loose `main.nova` or the playground, is
+edition 2026 (`docs/stability.md:131-147`). A change that would break
+programs comes only in a new edition, which a project takes up by
+changing its `edition`: proposed by an RFC, arriving in a minor
+release, it may add keywords and reserved names, change defaults and
+syntax and hide deprecated items from code written in it, and it leaves
+every earlier edition as it was, one std serving them all and packages
+of different editions building together. The second edition's RFC
+decides which edition a loose file gets, and the machinery for two
+editions is built with it; edition rules stay on the backlog (ADR 0062
+decision 2, `docs/adr/0062-phase-6-scope.md:111-113`).
+
+### 5. Deprecation (S7)
+
+A public item, command, flag or `nova.toml` key that is to go is first
+deprecated (`docs/stability.md:149-162`): a std item is marked
+`@deprecated` with a note saying what to use instead, each use outside
+its own module warns on every target, and std's documentation and the
+language server show it; a deprecated command, flag or key warns when
+used; the CHANGELOG lists each deprecation under "Deprecated" and each
+removal under "Removed"; at least two minor releases carry the warning
+before the release that removes the item; and the removal comes only in
+a new major version, or in a new edition, where code of earlier
+editions keeps the item. §1.9's "minimum 2 minor versions before
+removal" (`nova-spec/00-MASTER-SPEC.md:102`) is read as that notice,
+since strict semver allows no removal in a minor release; a dated note
+under §1.9 says so. A deprecation lands by pull request, with no RFC.
+`@deprecated` itself is 6.3's.
+
+### 6. Support (S3)
+
+Only the latest release is supported (`docs/stability.md:164-172`,
+`SECURITY.md:3-15`): fixes, security fixes included, are made on `main`
+and ship in the next release, a patch or a minor one; there are no
+release branches and no backports; from `1.0.0`, 0.x releases get no
+fixes. std and the runtime are compiled into each program, so a fix to
+either reaches a program when it is rebuilt with the fixed `nova`.
+
+### 7. The minimum Rust version (S9, S10)
+
+Building `nova` from source needs Rust 1.78 (`Cargo.toml:13`); the
+release archives, the install scripts and programs written in Nova need
+no Rust (`docs/stability.md:174-188`). The minimum is raised only on the
+maintainer's decision, the user's, recorded in an ADR, and only in a
+minor release, never a patch; the CHANGELOG names the new minimum and,
+when the raise can be planned, the release before says it is coming. A
+security advisory that only a newer Rust can fix, in a dependency held
+back for 1.78, can force a raise, and the next minor release then
+follows promptly. CI's MSRV job checks every pull request with 1.78
+(`.github/workflows/ci.yml:525`); a raise changes the workspace's
+`rust-version`, that job, `CONTRIBUTING.md` and the stability page
+together. This confirms ADR 0062 decision 11. **R6,** the MSRV job's
+cache step under cargo 1.78 (ADR 0063 §14), is 6.6's (S10): 6.2 changes
+no workflow.
+
+### 8. The RFC process (S4, S5)
+
+`docs/rfcs/README.md` and `docs/rfcs/template.md`, the template not
+`0000-*`, which is the overview's. **When an RFC is needed**
+(`docs/rfcs/README.md:8-30`): from `1.0.0`, for a change that enters or
+changes the promise, which is hard to take back: a breaking change
+other than the two exceptions; a change to the language; a new std
+module or a new name in std's prelude; a new `nova` command; a new
+`nova.toml` key or table; a new format version of `nova.lock` or of the
+index line; a new edition. Anything else is a pull request, with the
+snapshot diff, if any, as its record: a new function, method or impl in
+an existing module, a new flag, a new warning or code, a deprecation, a
+change to `nova fmt`'s style. Raising the minimum Rust version takes an
+ADR; before `1.0.0` the approved spec and ADR stand in for an RFC.
+
+**How an RFC goes** (`:32-48`): the next number taken neither by a file
+nor by an open RFC pull request (0002 is next), filled in from the
+template with **Status: Proposed**; a pull request titled "RFC NNNN:
+..."; the maintainer decides on it and writes the decision and its
+reasons there and in the RFC's header; a breaking RFC stays open at
+least 7 days from the pull request's opening; the pull request is merged
+with the RFC's new status whatever the decision, so no number is reused;
+an accepted RFC is built in later pull requests, an ADR records what was
+built, and its status becomes **Implemented** with the release. **The
+states** (`:50-60`): Proposed; Accepted, Declined, Withdrawn or
+Postponed; Implemented or Superseded. **Who decides** (`:62-65`): the
+maintainer, the repository's owner, today the only one. RFCs 0000 and
+0001 stay as written, the README giving their standing (`:67-74`). The
+template's header (`docs/rfcs/template.md:1-7`) holds the status, the
+opening pull request, whether it breaks, the decision and the release
+that implemented it; its sections ask the design for users and in
+detail, compatibility, and both compilers and both targets.
+
+### 9. `SECURITY.md` (S11)
+
+At the root, where GitHub shows it: the supported versions (§6); a
+report made privately through GitHub's private vulnerability reporting,
+the **Security** tab's **Report a vulnerability**, which only the
+maintainer sees, never a public issue (`SECURITY.md:17-25`); an
+acknowledgement within 7 days, an assessment and news as the fix goes,
+a fix in a release as soon as it is ready, the details private until
+the fixed release or up to 90 days from the report unless agreed
+otherwise, credit unless the reporter would rather not, no bug bounty
+(`:27-39`); disclosure through a GitHub security advisory, with a CVE
+when one is warranted, the CHANGELOG's "Security" and yanked crates,
+releases and the extension's versions staying (`:41-51`). **In scope**
+(`:53-68`): `nova` itself, std and the runtime, the install scripts and
+release archives, the VS Code extension and the playground's sandbox,
+and the crates, whose API the promise leaves out; out of scope: programs
+written in Nova, packages in the index, N, and running a program's own
+code. **"Audits"** (`:70-76`): none done; 6.6's hardening named, for
+6.6 to update. The form answers only once the user has switched the
+feature on (§15).
+
+### 10. The conduct contact (S12)
+
+`CODE_OF_CONDUCT.md` keeps the Contributor Covenant v2.1 and its summary
+line word for word, and says where to report: to the maintainer,
+privately, at the address the user gave before the documents' commit
+(`CODE_OF_CONDUCT.md:9-17`).
+Every report is read, answered and kept confidential; the maintainer
+decides what follows, as the Covenant's enforcement guidelines describe;
+GitHub's own reporting stays open; a vulnerability goes to
+`SECURITY.md`. The address appears in `CODE_OF_CONDUCT.md` alone, never
+in a record (§15).
+
+### 11. The links (S14)
+
+Relative links in the repository's files, absolute ones on the
+repository's URL where a file is read elsewhere, on crates.io or in
+GitHub's issue chooser. `README.md` gains "Stability and contributing"
+after "Self-hosting" (`README.md:132-141`) and a dated note after "CLI
+flag names (within reason)", which from `1.0.0` are no longer flexible
+(`:199-202`); `CONTRIBUTING.md` is rewritten (who decides, how a change
+lands, two compilers, the snapshots, the minimum Rust version, security
+and conduct), its setup, commit and code style kept; a new
+`.github/ISSUE_TEMPLATE/config.yml` keeps blank issues and links the
+security form and the RFC README (`.github/ISSUE_TEMPLATE/config.yml:1-8`);
+the feature request's RFC question becomes a comment
+(`.github/ISSUE_TEMPLATE/feature_request.md:21-26`); the bug report gains
+a security line (`.github/ISSUE_TEMPLATE/bug_report.md:7`) and asks
+`nova --version`; the pull request template gains "Stability" before "Phase
+Gate Criteria", which stays until Phase 6 closes
+(`.github/PULL_REQUEST_TEMPLATE.md:19-26`); `crates/README.md` says the
+crates are outside the promise and where to report a vulnerability
+(`crates/README.md:8-16`), and `nova-cli`'s crates.io page links both
+(`crates/nova-cli/README.md:83-84`).
+
+### 12. The snapshot tests (S13)
+
+**`Site::outline`** (`crates/nova-doc/src/outline.rs:8-41`, exported by
+`crates/nova-doc/src/lib.rs:20`) gives each page of a site's public API
+as plain text, sorted by title; it reads the private model inside the
+crate, so no model type becomes public. A signature is the model's HTML
+with its tags dropped, the five entities `escape` writes decoded,
+`&amp;` last, and each line break joined with the indentation after it:
+nothing after an opening bracket or before a closing one, a comma just
+before a closing bracket dropped, one space elsewhere
+(`crates/nova-doc/src/outline.rs:124-162`), so a reformatted declaration
+reads the same. A module's page (`:65-91`): its items sorted by name,
+then kind; under each, two spaces in, fields and variants in the site's
+order, a trait's associated types and then its methods, each sorted,
+`(private fields)` when a record hides some, and the item's impls sorted,
+their methods two spaces further in; then the module's impls on other
+types. std's front page (`:43-63`): the builtins, sorted, then each
+primitive type with its impls. Docs, anchors, URLs and the version are
+left out, so a docs-only change to std changes no outline. Four unit
+tests (`:206-298`) hold the sample site's pages, in title order whatever
+order the site holds its packages in, the joining rule, a package's
+sorted page, and a `///` change leaving the outline equal where a
+parameter's type changes it.
+
+**`crates/nova-cli/tests/stability.rs`,** a new test target:
+1. `std_public_signatures_match_their_snapshots` (`:77-93`):
+   `document_std()` once, then a snapshot per page, named from its
+   title, `::` as `_`.
+2. `every_commands_help_matches_its_snapshot` (`:157-178`): `nova
+   --help`, then `nova <command> --help` for each command it lists under
+   "Commands:" (`:142-155`), each with `NO_COLOR=1`, `CLICOLOR_FORCE`
+   removed and a fresh `NOVA_HOME`, `nova-stability-test-home`, exiting
+   0 with nothing on standard error (`:119-140`). A new command gets its
+   snapshot by itself, and `help`'s shows it.
+3. `the_usage_line_names_nova` (`:180-219`): `normalise` (`:95-117`)
+   reads `\r\n` as `\n`, drops each line's trailing spaces, and writes
+   `nova` for the binary as run, `nova.exe` on Windows, where a line
+   starts or continues the usage, tested with `.exe` on every system;
+   test 2 asserts no `nova.exe` is left.
+
+Tests 1 and 2 assert through `assert_all` (`:26-75`): each assertion
+under `catch_unwind`, so that every difference prints in one run; a
+`stability__std*.snap` or `stability__help*.snap` file no page asserted
+named for deletion; one failure at the end naming each page and file,
+with the command that updates them.
+
+**The 43 snapshots,** in `crates/nova-cli/tests/snapshots/` under
+insta's default names, each with insta's short header (the source and a
+description): 22 of std's pages, `stability__std.snap` to
+`stability__std_ui_ssr.snap`, and 21 of help, `stability__help.snap`
+and one per command. They are written with `\n`; insta compares with
+`\r\n` read as `\n` and a snapshot's trailing whitespace dropped, as the
+lexer's and parser's 16 snapshots pass on Windows' checkout, so
+`.gitattributes` is unchanged; spaces at the end of a line inside a
+snapshot count, so `normalise` drops them (§14). **Updating them**
+(`CONTRIBUTING.md:68-86`): `INSTA_UPDATE=always cargo test -p nova-cli
+--test stability`, and the changed `.snap` files committed with the
+change. With `INSTA_UPDATE` unset insta writes nothing where `CI` is
+set, as GitHub sets it, and fails; elsewhere it writes a `.snap.new`
+beside the snapshot and fails.
+An update can leave an earlier `.snap.new` behind, which is deleted
+before committing (P1, §14). CI never updates a snapshot, and `cargo
+insta` is neither installed nor needed.
+
+**What fails** (the gate): in std, an item, field, variant, method or
+impl added, removed or renamed, a signature or a constant's value
+changed, a record's fields made private or reordered, a page added or
+removed; in the CLI, a command, flag, argument, default or help text
+changed, a hidden flag shown, a command added or removed. **What
+passes:** std's docs changed, its items or methods reordered, a
+declaration reformatted. **What the outline does not hold:** which
+target has a module, `std/dom` until 6.7a documents it, and behaviour,
+which the suites hold.
+
+### 13. The figures
+
+Each figure was taken at one of three times, which its row names, or
+its paragraph below the table. **In part 1** of the prototype, on
+2026-11-29, on one Linux machine: Rust 1.97 and 1.78, Node 22.23.4,
+`insta` 1.48.0 and clap 4.5.61 as `Cargo.lock` holds them. **After
+P1:** the documents with P1's two edits, made in part 2 that day; P2's
+edit, on 2026-11-30, changed none of their counts. **After the split:**
+the plan's split fixed the prototype (§14) and replayed it on
+2026-11-30, on the same machine, with Rust 1.100.0 too. The two
+paragraphs that name no time, the outline against std's sources and the
+promise checks, are part 1's.
+
+| Measure | Figure |
+|---|---|
+| The documents, after P1 | `docs/stability.md` 211 lines; `docs/rfcs/README.md` 74; `docs/rfcs/template.md` 46; `SECURITY.md` 76; `CONTRIBUTING.md` 105, from 32; `CODE_OF_CONDUCT.md` 17, from 7; `config.yml` 8 |
+| The documents and links, after P1 | 13 files, 545 lines added and 8 removed |
+| The code and tests, after the split | `outline.rs` 298 lines, 163 of code and docs and 135 of unit tests (130 in part 1, before the split's check, §14); `nova-doc`'s `lib.rs` 2; `stability.rs` 219 (207 in part 1, before the split's fix, §14) |
+| std's outline, lines per page, in part 1, the same after the split | `std` 101 (5 builtins, 7 primitive types and their impls); `std::core` 100; `std::http` 81; `std::collections` 62; `std::ui::html` 57; `std::io` 36; `std::fs` and `std::ui` 31; `std::sync` 29; `std::log` 27; `std::json` 24; `std::time` 22; `std::ui::ssr` 18; `std::crypto` 16; `std::net` 15; `std::strings` and `std::ui::router` 12; `std::process` 10; `std::task` 7; `std::bytes` and `std::test` 3; `std::fmt` none: 22 pages, 697 lines |
+| The snapshots, after the split | 43 files, 1,106 lines, 35,101 bytes, with the split's fix: std's 22, 785 lines with their four-line headers; help's 21, 321 lines (237 of help) |
+| Help lines past 100 columns, in part 1, the same after the split | 18, the longest 337 (`nova build --help`) |
+| The tests' times, in part 1 | the target 0.27 to 0.28 s (about 0.5 s of wall time); alone, test 1 0.35 s, test 2 0.13 s, test 3 under 0.01 s; the outline's four unit tests 1.24 s |
+| The promise checks, in part 1 and again after the split | 43 of 43 |
+| The mutants, in part 1 and after the split | part 1's 22: 19 caught, 3 passing as they must; after the split, the plan's 38: 35 caught, 3 passing as they must |
+
+**The outline against std's sources:** on each module's page the lines
+at the left margin are the site's items, one each, with
+`std::collections`' one impl on another type besides; the 21 modules'
+sources hold 425 `pub` lines and the outline 425; std's two signatures
+over several lines, `std::crypto`'s `pbkdf2_sha256_verify` and
+`std::http`'s `Server::route`, each read as one line.
+
+**The promise checks,** against the built `nova`, in a directory of
+their own: exit 0 from `check`, `run`, `fmt`, `fmt --check` on a
+formatted file and `--version`; exit 1 from errors in the program under
+`check`, `run`, `build`, `build --target wasm` and `parse --check`, a
+failing test, `fmt --check` finding a file, a missing file, `add`
+outside a project, `new` on an existing directory and `doc` outside a
+project; exit 2 from an unknown command, three unknown flags, three
+missing arguments, two extra ones and a bad `--target` value; `fmt` 2 on
+a missing file, a syntax error under plain, `--check` and `--stdin`
+use, and no project; `nova run` passing `exit(3)`'s 3, and a panic's
+signal, each as the native build gives it; `nova lsp` 0 after `shutdown`
+and `exit`, 1 on `exit` alone and 1 at the end of input; a local index
+named by `NOVA_INDEX` serving `add` and `run`, its packages under a
+moved `NOVA_HOME`, and a missing one failing with 1; `dist/` holding
+`app.js`, `app.wasm`, `assets/`, `index.html`, `manifest.json` and
+`package.json`; `init({ wasm, print })` running with `app.wasm` moved
+away and handing `print` each write with its descriptor. A failing
+server under `build --ssg` passing its code is an existing test's. An
+unknown edition, `"2027"`, gives M0003 and exit 1; the five hidden
+dumps work and no `--help` shows them.
+
+**Part 1's mutants,** each run with `CI=1`, so that insta wrote nothing, and
+the tree restored after each: a std parameter's type changed (`std/test`'s
+`assert`, caught by `std_test`) and a parameter renamed (`std_strings`);
+a std function added, a function removed, a record's field made private
+and its fields reordered (`std_process`); a `nova build` flag's doc line
+changed (`help_build`); a flag added to `nova fmt` (`help_fmt`);
+`nova doc --open` removed (`help_doc`); `--dump-tokens` shown (`help_parse`);
+`nova init`'s description changed (`help` and `help_init`); a new
+command (`help`, and its missing snapshot under `CI=1`); a snapshot
+deleted (`std_json`); a stale std and a stale help snapshot added, each
+named for deletion; the join rule broken (`std_crypto` and `std_http`);
+`&gt;` left encoded (21 pages, all but the empty `std_fmt`); a page's
+items left unsorted (19 pages); `normalise` not replacing (test 3). Passing
+as they must: a std doc comment changed, two std items reordered, a
+declaration reformatted over five lines. A std mutant took about 10 s
+(std's crate rebuilt), a command's about 3 s.
+
+**The plan's mutants,** after the split, on 2026-11-30, at its last
+commit, each one edit (or two in one file) or one snapshot file added
+or deleted, the tree restored after each: 38. 35 were caught, each by
+exactly the tests or checks expected: ten in `Site::outline` (its sorts
+of items, of members' and impls' methods, of impls, builtins, primitive
+types and pages, its joining, a comma kept before a closing bracket,
+`&gt;` left encoded and a record's private fields not noted); six in
+std's signatures; six in the commands' help; three in the test's own
+checks (`normalise`'s two rules and the command list); three in the
+snapshot files (one missing, a stale std one and a stale help one); and
+seven in the documents and records, which the plan's own checks hold.
+Three pass, as they must: a std doc comment changed, since the outline
+leaves docs out; two std items reordered, since a page sorts its items;
+and a declaration reformatted over five lines, since the outline joins
+its line breaks.
+
+**Verification,** at part 1's tip: `cargo fmt` and both of CI's clippy
+commands clean; the full suite, Node required, 2,860 passed, 1 failed
+(the IPv6 test, no IPv6 on this machine) and 10 ignored, 2,853 before and
+the 7 new tests; `selfhost.rs` 71 passed, 3 ignored; 1.78's
+`cargo check --locked --workspace` with `-D warnings` clean in 54 s; no
+`Cargo.toml` or `Cargo.lock` changed.
+
+### 14. Departures from the spec, and decisions it does not settle
+
+**From the spec,** each recorded in its dated amendment:
+- **P1's two sentences,** by the user's ruling. `docs/stability.md`
+  said the WebAssembly and browser suites run on Linux, macOS and
+  Windows; the browser suites, Chromium driven by `tests/browser/`, run
+  only in the Browser and Playground jobs, on Ubuntu
+  (`.github/workflows/ci.yml:281-286`, `:375-377`), so it now says the
+  WebAssembly suite runs on the three systems and the browser suites on
+  Linux (`docs/stability.md:206-209`). `CONTRIBUTING.md` said the next
+  passing run removes the `.snap.new` files; an `INSTA_UPDATE=always`
+  run passes and leaves an earlier one, which only a later plain passing
+  run removes, so it now says to delete any before committing,
+  `git status` showing them (`CONTRIBUTING.md:83-86`).
+- **P2's word,** by the user's ruling of 2026-11-30: the same paragraph
+  of `docs/stability.md` said CI's MSRV job builds with Rust 1.78; the
+  job runs `cargo check --locked --workspace` (§7), so the paragraph's
+  last line now says the job checks the workspace with Rust 1.78
+  (`cargo check`). No workflow changed.
+- **clap does not wrap help at all** (the spec's §2 had it wrap at 100
+  columns): without its `wrap_help` feature, clap 4.5.61's wrapping
+  does nothing, so 18 snapshot lines pass 100 columns, the longest 337.
+  The text is still the same in any terminal, which is what the
+  snapshots need.
+- **`nova run` runs the program in `nova`'s own process** (the spec's §2
+  had it in a process of its own): `nova` compiles it on the pipeline's
+  thread and runs it, compiled to memory, on its main thread
+  (`crates/nova-cli/src/main.rs:151-158`,
+  `crates/nova-cli/src/cmd/run.rs:148-153`). The promise is unchanged:
+  the program's own exit code is `nova`'s, as §13's checks showed.
+- **The figures against the estimates:** documents 545 lines (550 to
+  650); code and tests 519 (250 to 300), `outline.rs`'s code and docs
+  163 lines ("about 60") and its tests 135; `stability.rs` 219 (150 to
+  200); snapshots 1,106 lines (1,000 to 1,350), std's 785 (700 to 1,000)
+  and help's 321 (250 to 350), each with the split's fix (below).
+- **Two mutants as built:** the spec's parameter type changed in
+  `std_strings` became a type changed in `std/test` and a parameter
+  renamed in `std/strings`, each caught; test 3 passed when first run,
+  `normalise` being written with it, and the `normalise` mutant shows it
+  failing.
+- **A line's trailing spaces, and the empty page** (the spec's §4.2 had
+  insta drop trailing whitespace): insta 1.48.0 trims only the end of a
+  snapshot, so clap's blank line of ten spaces among `nova check
+  --help`'s possible values stayed inside `help_check`'s snapshot; and
+  insta ends the empty page's snapshot, `std::fmt`'s, with a blank line.
+  `git apply` reports both, and the plan applies each commit as a patch,
+  so the plan's split fixed them: `normalise` drops each line's
+  trailing spaces, which test 3 checks, so that line is empty in the
+  snapshot; and `stability__std_fmt.snap` ends with its header, which
+  insta reads as the same empty snapshot and rewrites only when forced
+  to.
+- **The pages' order, held** (§5's first unit test has the titles
+  sorted): the plan's mutants found that `Site::outline` leaving its
+  pages unsorted failed no test, std's site and the sample site holding
+  their pages in title order already; the unit test now also reverses
+  the sample site's packages and finds the same titles.
+
+**Decisions the spec does not settle,** each cheap to change:
+- **The sort order:** names by byte order, so capitalised types come
+  before functions; a tie broken by the kind's word; impls by header,
+  then their sorted methods, so two impls with one header are in no
+  order of the source's.
+- **The templates' wrapping:** `feature_request.md`'s comment wrapped
+  greedily at 72 columns, six lines, the longest 71; `bug_report.md`'s
+  kept on one line of 105 characters, which the spec did not wrap.
+- **insta's message:** after each failing assertion insta 1.48.0 prints
+  "Stopped on the first failure. Run `cargo insta test` to run all
+  snapshots.", though the test goes on and `cargo insta` is not needed;
+  only its `glob` feature, which the workspace does not enable
+  (`Cargo.toml:80`), or silencing its output would stop it. The test's
+  own message names the right command
+  (`crates/nova-cli/tests/stability.rs:67-74`).
+
+### 15. The user's part
+
+- **The conduct contact:** the user gave it before the documents'
+  commit; it is in `CODE_OF_CONDUCT.md`, in the first sentence under
+  "Reporting" (`CODE_OF_CONDUCT.md:11-12`), and in no record.
+- **Private vulnerability reporting:** the user switches it on, before
+  `1.0.0`, in the repository's **Settings**, the sidebar's **Security**
+  section, **Private vulnerability reporting**, **Enable**;
+  `SECURITY.md`'s channel, its form, works once it is on.
+
+## Consequences
+
+- **The promise takes effect with `1.0.0`.** Until then a minor release
+  may break things, each break through an approved spec and its ADR
+  (ADR 0062 decision 5); the snapshot tests run from now.
+- **A pull request that changes std's public API or a command's
+  `--help` updates its snapshots,** and the diff shows in review; 6.3 to
+  6.5 will, as they change the prelude, the handler type and std's size.
+- **6.3 builds `@deprecated`** to §5: a warning at each use outside the
+  item's module on every target, shown by `nova doc` and the language
+  server, with its code, and a deprecated mark in the outline.
+- **6.6** updates `SECURITY.md`'s "Audits" as each part of the hardening
+  lands, and fixes R6.
+- **6.7a's error index** keeps retired codes, marked retired, and puts
+  `std/dom` on the site and in the snapshots; **6.7b's CLI reference**
+  repeats the exit codes.
+- **A raise of the minimum Rust version** is an ADR and a minor release
+  (§7); an RFC, from `1.0.0`, takes the number 0002 or the next free one.
+
+## References
+
+- Spec: `docs/superpowers/specs/2026-11-29-phase-6-2-the-stability-policy-design.md`,
+  and its plan, `docs/superpowers/plans/2026-11-29-phase-6-2-the-stability-policy.md`
+- `docs/phase-6-plan.md` §1's P6 and P11, §3 decisions 1, 4 and 10, and
+  §4's 6.2
+- ADRs 0062 (Phase 6's scope: decisions 2, 4, 5, 11 and 12), 0063 (the
+  playground; R6 in §14) and 0056 (§16, the two compilers)
+- `nova-spec/00-MASTER-SPEC.md` §1.9
+- `docs/stability.md`; `docs/rfcs/README.md` and `template.md`;
+  `SECURITY.md`; `CONTRIBUTING.md`; `CODE_OF_CONDUCT.md`;
+  `.github/ISSUE_TEMPLATE/config.yml`
+- `crates/nova-doc/src/outline.rs`; `crates/nova-cli/tests/stability.rs`
+  and `crates/nova-cli/tests/snapshots/stability__*.snap`
diff --git a/docs/phase-6-plan.md b/docs/phase-6-plan.md
index 462e187a..a602ea44 100644
--- a/docs/phase-6-plan.md
+++ b/docs/phase-6-plan.md
@@ -502,6 +502,29 @@ entry's 800 to 1,500. This plan's `path:line`s stay `4fe11d55`'s.
   new features and std modules too); the snapshot's format; the conduct
   contact `CODE_OF_CONDUCT.md:7` lacks.
 
+**Amended 2026-11-29 (6.2, branch `claude/loving-archimedes-frtf5q-62`,
+ADR 0064; spec
+`docs/superpowers/specs/2026-11-29-phase-6-2-the-stability-policy-design.md`):**
+the promise is written, in force from `1.0.0`: `docs/stability.md` (what
+is promised and what is not, the exit codes, error codes, semver and its
+two exceptions, editions, deprecation, support and the minimum Rust
+version); `docs/rfcs/README.md` and `template.md`; `SECURITY.md`;
+`CONTRIBUTING.md` rewritten; `CODE_OF_CONDUCT.md` naming where to
+report; and the links, from the README, the issue and pull request
+templates and the crates' READMEs. Snapshot tests hold std's public
+signatures, through `nova-doc`'s new `Site::outline`, and every
+command's `--help`: 43 snapshots, 22 of std's pages and 21 of help,
+1,106 lines; the plan's 38 mutants behaved as expected (35 caught, 3
+passing as they must), a changed signature or flag failing and a
+docs-only change passing. By the user's rulings P1 of 2026-11-29 and P2
+of 2026-11-30, two approved sentences were corrected to match CI and
+insta. The user gave the conduct contact before the documents' commit;
+the user switches on private vulnerability reporting, before `1.0.0`,
+and `SECURITY.md`'s channel works once it is on. About 545 lines of
+documents, 519 of code and tests (354 of them tests) and 1,106 of
+generated snapshots, against this entry's 600 to 1,000 of prose and 200
+to 400 of tests. This plan's `path:line`s stay `4fe11d55`'s.
+
 ### 6.3 — Before the freeze: `@deprecated`, the two kept bugs and issue #3
 - **Goal:** a way to deprecate, and fixes to what 1.0 would promise.
 - **Scope:** `@deprecated` with a note on public items, warning at each
diff --git a/nova-spec/00-MASTER-SPEC.md b/nova-spec/00-MASTER-SPEC.md
index 37ab5b23..8da759c1 100644
--- a/nova-spec/00-MASTER-SPEC.md
+++ b/nova-spec/00-MASTER-SPEC.md
@@ -101,6 +101,19 @@ These are NOT up for debate. If a tradeoff appears mid-implementation, prefer th
 - **Post-1.0:** semver strict, edition system (`edition = "2026"`) for opt-in breaking
 - **Deprecation:** minimum 2 minor versions before removal
 
+**Amended 2026-11-29 (branch `claude/loving-archimedes-frtf5q-62`, ADR
+0064):** `docs/stability.md` and ADR 0064 make these rules precise, in
+force from `1.0.0`. "Minimum 2 minor versions before removal" is the
+notice: at least two minor releases carry a deprecation's warning, and
+the removal comes only in a new major version or a new edition, as
+strict semver requires. `edition = "2026"` is the only edition; a new
+one is proposed by an RFC, arrives in a minor release and leaves every
+earlier edition as it was. Two kinds of fix may break a program in a
+minor or patch release, a soundness fix and a security fix, each
+recorded in the CHANGELOG and an ADR. Before 1.0, each sub-phase's
+approved spec and ADR stand as the RFC (ADR 0062); from 1.0, RFCs follow
+`docs/rfcs/README.md`. `SECURITY.md` joins the root files §2 lists.
+
 ---
 
 ## 2. Folder Structure (FINAL)
@@ -966,6 +979,19 @@ gzipped and compiles hello world in 82.2 ms in Chromium, and every depth
 case at 128 survives, within ADR 0062's limits. The page is a CI
 artifact until item 4's site carries it.
 
+**Amended 2026-11-29 (branch `claude/loving-archimedes-frtf5q-62`, ADR
+0064):** item 2's freeze has its rules
+(`docs/superpowers/specs/2026-11-29-phase-6-2-the-stability-policy-design.md`):
+`docs/stability.md` says what each 1.x release keeps working from
+`1.0.0` and how each part may change, and `docs/rfcs/README.md` makes
+"RFC for any breaking change" a process that, from `1.0.0`, covers every
+change that enters or changes the promise. Snapshot tests of std's
+public signatures and of every command's `--help` fail a pull request
+that changes either until its snapshots are updated. `SECURITY.md`, a
+part of item 1's in-repository hardening, asks for reports through
+GitHub's private reporting, which the user switches on. The freeze holds
+from `1.0.0`.
+
 ---
 
 ## 4. Files in This Spec Bundle
````

- [ ] **Step 3: The day.** `bash "$P/exec62/redate.sh" records "$(date -u
  +%F)"`. Expected: `redate: ADR 0064's Status ...`, `redate: the plan's
  6.2 note ...` and `redate: the master spec's two notes ...`, each with
  the day (the last twice); `redate: history in
  docs/adr/0064-the-stability-promise.md: 2026-11-29 3, 2026-11-30 6` and
  `in docs/phase-6-plan.md: 2026-11-29 1, 2026-11-30 1`; `redate: ok`. On
  2026-11-29 it changes nothing; on another day it rewrites those four
  places, its first three lines show each place's day as written, and
  Step 4's `--check` reads each from the file (the last replay wrote
  2026-11-30, then 2026-12-01, then 2026-11-29 again, `redate: ok` each
  time).
- [ ] **Step 4: The checks.** Run, before the commit:

  ```sh
  python3 "$P/exec62/cites64.py" | tail -1
  python3 "$P/exec62/recchk64.py" "$P/exec62/msg-62-t4.txt" | tail -2
  bash "$P/exec62/redate.sh" --check records "$(date -u +%F)" | tail -1
  bash .github/scripts/release-notes.sh Unreleased CHANGELOG.md > "$P/exec62/t4-unreleased.txt"; echo "exit $? $(wc -l < "$P/exec62/t4-unreleased.txt") lines"
  git show c51d9b39:CHANGELOG.md > "$P/exec62/cl-base.md"
  diff <(bash .github/scripts/release-notes.sh 0.5.0 "$P/exec62/cl-base.md") <(bash .github/scripts/release-notes.sh 0.5.0 CHANGELOG.md) && echo "0.5.0 unchanged"
  cargo fmt --all -- --check
  ```

  Expected: `cites: ok 72`; `recchk: 684 lines read, 2 hex words, 4 branch
  names (the records'), 2 names built, 0 placeholders; files
  ['CHANGELOG.md', 'docs/adr/0064-the-stability-promise.md',
  'docs/phase-6-plan.md', 'nova-spec/00-MASTER-SPEC.md']` and `recchk:
  ok` (the replay, with this command and the message, before the commit;
  the untracked ADR is read whole, with the empty string after its last
  newline, so after the commit, with `BASE64` Task 3's commit, the same
  files give 683); `redate: ok`; `exit 0 58 lines` (30 at the base: 6.0's
  and 6.1's, then `### Added`'s two new bullets and `### Changed`'s one);
  `0.5.0 unchanged` (627 lines); fmt prints nothing.
- [ ] **Step 5: Commit** (one `A`, three `M`), with
  `"$P/exec62/msg-62-t4.txt"`.

### Task 5: Verification, the mutants, the review, the PR, and the merge

**Files:** none in the repository but the review's fixes (Step 8).
Everything else under `$P/exec62/`.

- [ ] **Step 1: The scripts.** `mutants.py` (the 38 mutants, decision 28)
  and `mutrun.py`, which runs them from the repository's root:

```sh
cat > "$P/exec62/mutants.py" <<'NOVA_62_EOF'
"""The 6.2 mutants: (id, what, file, old, new, kind, expect).

Each replaces `old` (it must occur exactly once) with `new` in `file`,
or each of a tuple of `old`s with its `new`; kind `add` copies `old` (a
path) to `file`, kind `delete` removes `file`.
kind: outline - the outline's unit tests (`--lib -- outline::`) and the
                stability test
      snap    - the stability test alone (also `add` and `delete`)
      docs    - Task 3's and Task 4's scripts: docs62.py with the contact
                file, cites64.py, recchk64.py, redate.sh --check records
Every stability run has `CI=1`, so insta writes nothing.
expect: the exact set of what fails: `unit:NAME` an outline unit test,
`test:NAME` a stability test, a page's name as the stability test lists
it, `stale:FILE` a snapshot file it names for deletion, `docs:`, `cites:`,
`recchk:` or `redate:` a script that fails; PASS means nothing may fail.
"""
OL = "crates/nova-doc/src/outline.rs"
ST = "crates/nova-cli/tests/stability.rs"
SNAP = "crates/nova-cli/tests/snapshots"
PROC = "std/process/lib.nova"
PASS = frozenset()
T1 = "test:std_public_signatures_match_their_snapshots"
T2 = "test:every_commands_help_matches_its_snapshot"
T3 = "test:the_usage_line_names_nova"
TICKS3 = "`" * 3  # a doc example's fence, not written out
EXIT_FN = "pub fn exit(code: Int) { process_exit(code) }"
EXIT_DOC = "/// Ends the program at once with the exit status `code`, after flushing\n"
CURRENT_EXE = (
    "/// Returns the path of the running executable.\n"
    "///\n"
    "/// Under `nova run`, the program runs inside `nova`, so this is the path of\n"
    "/// `nova` itself; a program built with `nova build` gets its own. Returns an\n"
    "/// `IoError` when the system cannot say, and one of kind `InvalidData` when\n"
    "/// the path is not valid Unicode.\n"
    "///\n"
    "/// " + TICKS3 + "\n"
    "/// let exe = current_exe().unwrap()\n"
    "/// assert(exe.len() > 0, \"a path\")\n"
    "/// " + TICKS3 + "\n"
    "pub fn current_exe() -> Result<String, IoError> {\n"
    "    let code = process_current_exe()\n"
    "    if code != 0 { return Err(process_error(code)) }\n"
    "    Ok(fs_take_string())\n"
    "}\n"
)

MUTANTS = [
    # Site::outline (spec 4.1).
    ("O1", "a page's items left unsorted", OL,
     "    items.sort_by(|a, b| (&a.name, a.kind.word()).cmp(&(&b.name, b.kind.word())));\n", "",
     "outline", None),
    ("O2", "a line break joined with nothing", OL,
     "            } else if !closes && !out.ends_with(['(', '[', '<', '{']) {\n                out.push(' ');\n            }",
     "            } else if !closes && !out.ends_with(['(', '[', '<', '{']) {\n            }",
     "outline", None),
    ("O3", "`&gt;` left encoded", OL, "        .replace(\"&gt;\", \">\")\n", "", "outline", None),
    ("O4", "a record's private fields not noted", OL, "        if item.hidden_fields {", "        if false {",
     "outline", None),
    ("O5", "members' and impls' methods left unsorted", OL, "    named.sort();\n", "", "outline", None),
    ("O6", "impls left unsorted", OL, "    blocks.sort();\n", "", "outline", None),
    ("O7", "pages left unsorted", OL, "        pages.sort_by(|a, b| a.title.cmp(&b.title));\n", "", "outline", None),
    ("O8", "a comma before a closing bracket kept", OL, "            if closes && out.ends_with(',') {",
     "            if false && out.ends_with(',') {", "outline", None),
    ("O9", "std's builtins left unsorted", OL, "    builtins.sort();\n", "", "outline", None),
    ("O10", "std's primitive types left unsorted", OL, "    primitives.sort_by_key(|pr| pr.name);\n", "",
     "outline", None),
    # std's signatures (spec 4.3's gate).
    ("S1", "a std parameter's type changed", "std/test/lib.nova", "pub fn assert(cond: Bool, msg: String)",
     "pub fn assert(cond: Bool, msg: Int)", "snap", None),
    ("S2", "a std parameter renamed", "std/strings/lib.nova",
     "pub fn string_from_chars(cs: [Char]) -> String { str_from_chars(cs) }",
     "pub fn string_from_chars(chars: [Char]) -> String { str_from_chars(chars) }", "snap", None),
    ("S3", "a std function added", PROC, EXIT_FN,
     EXIT_FN + "\n\n/// A function added.\npub fn added_by_a_mutant() -> Int { 1 }", "snap", None),
    ("S4", "a std item removed", PROC, CURRENT_EXE, "", "snap", None),
    ("S5", "a record's field made private", PROC, "    pub stderr: Bytes,\n}", "    stderr: Bytes,\n}", "snap", None),
    ("S6", "a record's fields reordered", PROC,
     "    /// Everything the program wrote to its standard output.\n    pub stdout: Bytes,\n"
     "    /// Everything the program wrote to its standard error.\n    pub stderr: Bytes,\n",
     "    /// Everything the program wrote to its standard error.\n    pub stderr: Bytes,\n"
     "    /// Everything the program wrote to its standard output.\n    pub stdout: Bytes,\n", "snap", None),
    ("S7", "a std doc comment changed (must pass)", PROC, "/// Returns the path of the running executable.",
     "/// Returns the path of the executable that is running now.", "snap", PASS),
    ("S8", "a std declaration reformatted (must pass)", PROC, EXIT_FN,
     "pub fn exit(\n    code: Int,\n) {\n    process_exit(code)\n}", "snap", PASS),
    # The prototype's "two std items reordered": current_exe, its doc with it, moved before exit's doc.
    ("S9", "two std items reordered (must pass)", PROC, (CURRENT_EXE, EXIT_DOC),
     ("", CURRENT_EXE + "\n" + EXIT_DOC), "snap", PASS),
    # The command's --help.
    ("C1", "a flag added to nova fmt", "crates/nova-cli/src/cmd/fmt.rs",
     "    #[arg(long, conflicts_with = \"paths\")]\n    stdin: bool,\n}",
     "    #[arg(long, conflicts_with = \"paths\")]\n    stdin: bool,\n\n"
     "    /// A flag a mutant adds.\n    #[arg(long)]\n    mutant: bool,\n}", "snap", None),
    ("C2", "nova doc --open removed", "crates/nova-cli/src/cmd/doc.rs",
     ("    /// Open the site's start page afterwards, with $BROWSER or the\n"
      "    /// system's opener.\n    #[arg(long)]\n    open: bool,\n\n", "    if cmd.open {"),
     ("", "    if false {"), "snap", None),
    ("C3", "a command's description changed", "crates/nova-cli/src/main.rs",
     "    /// Make the current directory a project.", "    /// Make the directory you are in a project.",
     "snap", None),
    ("C4", "a nova build flag's doc line changed", "crates/nova-cli/src/cmd/run.rs",
     "    /// Optimizing build via the LLVM backend", "    /// An optimizing build through the LLVM backend",
     "snap", None),
    ("C5", "a hidden flag shown", "crates/nova-cli/src/cmd/parse.rs",
     "#[arg(long, hide = true, conflicts_with_all = [\"ast\", \"check\"])]",
     "#[arg(long, conflicts_with_all = [\"ast\", \"check\"])]", "snap", None),
    ("C6", "a command added", "crates/nova-cli/src/main.rs",
     ("    Version,\n}", "        Command::Version => cmd::version::run(),"),
     ("    Version,\n    /// A command a mutant adds.\n    Mutant,\n}",
      "        Command::Version => cmd::version::run(),\n        Command::Mutant => Ok(()),"), "snap", None),
    # The test's own checks.
    ("N1", "normalise not replacing the usage's name", ST,
     "            if let Some(rest) = line.strip_prefix(&usage) {",
     "            if let Some(rest) = line.strip_prefix(&usage).filter(|_| false) {", "snap", None),
    ("N2", "normalise keeping a line's trailing spaces", ST, "        .map(str::trim_end)\n", "", "snap", None),
    ("N3", "the command list read as empty", ST, "        .filter(|name| *name != \"help\")",
     "        .filter(|name| *name == \"help\")", "snap", None),
    ("F1", "a snapshot missing", f"{SNAP}/stability__std_json.snap", "", "", "delete", None),
    ("F2", "a stale std snapshot", f"{SNAP}/stability__std_gone.snap", f"{SNAP}/stability__std_json.snap", "",
     "add", None),
    ("F3", "a stale help snapshot", f"{SNAP}/stability__help_gone.snap", f"{SNAP}/stability__help_lsp.snap", "",
     "add", None),
    # Task 3's and Task 4's scripts.
    ("D1", "a word of the promise changed", "docs/stability.md", "keeps working\nwith every later `1.x` release",
     "keeps working\nwith most later `1.x` releases", "docs", None),
    ("D2", "a relative link broken", "README.md", "[`SECURITY.md`](SECURITY.md) how to report",
     "[`SECURITY.md`](SECURITY.txt) how to report", "docs", None),
    ("D3", "the conduct contact's placeholder left", "CODE_OF_CONDUCT.md", "privately, at\n",
     "privately, at <CONDUCT_CONTACT>\n", "docs", None),
    ("R1", "a cited line moved", "docs/stability.md", "# Nova's stability promise\n",
     "# Nova's stability promise\n\n", "docs", None),
    ("R2", "a stray date in the master spec's note", "nova-spec/00-MASTER-SPEC.md",
     "0064):** `docs/stability.md` and ADR 0064 make these rules precise",
     "0064):** On 2000-01-01, `docs/stability.md` and ADR 0064 make these rules precise", "docs", {"redate:"}),
    ("R3", "a scratch path in ADR 0064", "docs/adr/0064-the-stability-promise.md",
     "## Context\n", "## Context\n\nSee /tmp/notes.\n", "docs", {"recchk:"}),
    ("R4", "a CI run's placeholder in ADR 0064", "docs/adr/0064-the-stability-promise.md",
     "`Cargo.toml` or `Cargo.lock` changed.\n", "`Cargo.toml` or `Cargo.lock` changed. <CI_RUN>\n", "docs",
     {"recchk:"}),
]

STD = {"std", "std_bytes", "std_collections", "std_core", "std_crypto", "std_fmt", "std_fs", "std_http", "std_io",
       "std_json", "std_log", "std_net", "std_process", "std_strings", "std_sync", "std_task", "std_test", "std_time",
       "std_ui", "std_ui_html", "std_ui_router", "std_ui_ssr"}
SORTS = "unit:a_page_sorts_its_items_methods_and_impls"
SAMPLE = "unit:the_sample_sites_pages_in_order"
JOIN = "unit:a_signature_is_its_text_on_one_line"
DOCS = "unit:a_doc_change_leaves_the_outline_and_a_type_change_does_not"
# What each mutant must fail, exactly (the replay's run at the last commit).
EXPECT = {
    "O1": STD - {"std", "std_fmt", "std_test"} | {T1, SORTS},
    "O2": {"std_crypto", "std_http", T1, JOIN},
    "O3": STD - {"std_fmt"} | {T1, SORTS, SAMPLE, JOIN, DOCS},
    "O4": {"std_collections", "std_core", "std_fs", "std_http", "std_net", "std_strings", "std_sync", "std_task",
           "std_time", "std_ui", "std_ui_ssr", T1, SAMPLE},
    "O5": {"std", "std_collections", "std_core", "std_fs", "std_http", "std_io", "std_log", "std_net", "std_strings",
           "std_sync", "std_time", "std_ui", "std_ui_ssr", T1, SORTS},
    "O6": {"std", "std_core", "std_io", "std_json", "std_net", "std_strings", T1, SORTS},
    "O7": {SAMPLE},
    "O8": {"std_crypto", "std_http", T1, SORTS, JOIN, DOCS},
    "O9": {"std", T1},
    "O10": {"std", T1},
    "S1": {"std_test", T1},
    "S2": {"std_strings", T1},
    "S3": {"std_process", T1},
    "S4": {"std_process", T1},
    "S5": {"std_process", T1},
    "S6": {"std_process", T1},
    "C1": {"help_fmt", T2},
    "C2": {"help_doc", T2},
    "C3": {"help", "help_init", T2},
    "C4": {"help_build", T2},
    "C5": {"help_parse", T2},
    "C6": {"help", "help_mutant", T2},
    "N1": {T3},
    "N2": {"help_check", T2, T3},
    "N3": {T2},
    "F1": {"std_json", T1},
    "F2": {"stale:tests/snapshots/stability__std_gone.snap", T1},
    "F3": {"stale:tests/snapshots/stability__help_gone.snap", T2},
    # recchk64.py fails on any file outside the four records (its files rule).
    "D1": {"docs:", "recchk:"},
    "D2": {"docs:", "cites:", "recchk:"},
    "D3": {"docs:", "recchk:"},
    "R1": {"docs:", "cites:", "recchk:"},
}
MUTANTS = [m[:6] + (frozenset(EXPECT[m[0]]) if m[6] is None else frozenset(m[6]),) for m in MUTANTS]
assert all(m[0] in EXPECT or m[6] == PASS or m[5] == "docs" for m in MUTANTS)
NOVA_62_EOF
```

```sh
cat > "$P/exec62/mutrun.py" <<'NOVA_62_EOF'
#!/usr/bin/env python3
"""mutrun.py ID... : run 6.2's mutants (mutants.py) at the tree's HEAD, one at
a time, from the repository's root. Each mutant: its edit made, its kind's
commands run under a time limit, the tree restored (`git checkout --` of
the edited file, or the added file removed by its literal path), and the
tree checked clean before and after. `base-outline`, `base-snap` and
`base-docs` run a kind's commands on the unmutated tree (the guards).
Results are appended to $MUTDIR/results.txt ($P/exec62/mut unless set),
logs in $MUTDIR/ID.log. The docs kind reads the contact from
$EXEC/conduct-contact.txt ($EXEC is $P/exec62 unless set) and the records'
day from ADR 0064's Status; recchk64.py's BASE64 is $BASE64 when set,
else HEAD~1 (Task 3's commit, when HEAD is Task 4's): after the review's
fix commit, Task 5, Step 8 sets it."""
import os, re, shutil, subprocess, sys, time
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from mutants import MUTANTS, PASS

P = os.environ["P"]
EXEC = os.environ.get("EXEC", f"{P}/exec62")
MUT = os.environ.get("MUTDIR", f"{EXEC}/mut")
HERE = os.path.dirname(os.path.abspath(__file__))
ADR = "docs/adr/0064-the-stability-promise.md"
os.makedirs(MUT, exist_ok=True)


def sh(cmd, log, limit, env=None):
    with open(log, "a") as f:
        f.write(f"$ {cmd}\n"); f.flush()
        t = time.time()
        r = subprocess.run(["bash", "-c", cmd], stdout=f, stderr=subprocess.STDOUT, timeout=limit,
                           env=dict(os.environ, **(env or {})))
        f.write(f"[exit {r.returncode}, {time.time() - t:.1f} s]\n")
    return r.returncode


def stability(log):
    start = os.path.getsize(log)
    rc = sh("cargo test --locked --workspace --test stability", log, 590, {"CI": "1"})
    text = open(log).read()[start:]
    out = set()
    if rc != 0 and "test result:" not in text:
        return {"(stability build)"}
    for m in re.finditer(r"these pages differ from their snapshots, or have none: \[(.*?)\]; "
                         r"these snapshot files belong to no page, so delete them: \[(.*?)\]", text):
        out |= set(re.findall(r'"([^"]+)"', m.group(1)))
        out |= {"stale:" + s for s in re.findall(r'"([^"]+)"', m.group(2))}
    out |= {"test:" + t for t in re.findall(r"^test (\S+) \.\.\. FAILED$", text, re.M)}
    return out


def unit(log):
    start = os.path.getsize(log)
    rc = sh("cargo test --locked --workspace --lib -- outline::", log, 590)
    text = open(log).read()[start:]
    if rc != 0 and "test result:" not in text:
        return {"(unit build)"}
    return {"unit:" + t.split("::")[-1] for t in re.findall(r"^test (\S+) \.\.\. FAILED$", text, re.M)}


def docs(log):
    contact = f"{EXEC}/conduct-contact.txt"
    day = re.search(r"^Accepted \((\d{4}-\d{2}-\d{2})\)\. Branch", open(ADR, encoding="utf-8").read(), re.M)
    out = set()
    for name, cmd, env in [
        ("docs:", f'python3 "{HERE}/docs62.py" "{contact}"', {}),
        ("cites:", f'python3 "{HERE}/cites64.py"', {}),
        ("recchk:", f'python3 "{HERE}/recchk64.py"', {"BASE64": os.environ.get("BASE64", "HEAD~1")}),
        ("redate:", f'bash "{HERE}/redate.sh" --check records {day.group(1) if day else "none"}', {}),
    ]:
        if sh(cmd, log, 120, env) != 0:
            out.add(name)
    return out


def run_kind(kind, log):
    if kind == "outline":
        return unit(log) | stability(log)
    if kind in ("snap", "add", "delete"):
        return stability(log)
    return docs(log)


def clean():
    return subprocess.run(["git", "status", "--porcelain"], capture_output=True, text=True).stdout.strip() == ""


def apply(mid, path, old, new, kind):
    """Make the mutant's edit; return what undoes it."""
    if kind == "add":
        shutil.copyfile(old, path)
        return lambda: os.remove(path)
    if kind == "delete":
        os.remove(path)
        return lambda: subprocess.run(["git", "checkout", "--", path], check=True)
    olds, news = (old, new) if isinstance(old, tuple) else ((old,), (new,))
    text = open(path, encoding="utf-8").read()
    for o, n in zip(olds, news):
        if text.count(o) != 1:
            sys.exit(f"{mid}: its old text occurs {text.count(o)} times in {path}: stop")
        text = text.replace(o, n)
    open(path, "w", encoding="utf-8").write(text)
    return lambda: subprocess.run(["git", "checkout", "--", path], check=True)


def main():
    table = {m[0]: m for m in MUTANTS}
    ids = list(table) if sys.argv[1:] == ["all"] else sys.argv[1:]
    res = open(f"{MUT}/results.txt", "a")
    for mid in ids:
        if not clean():
            sys.exit("the tree is not clean: stop")
        log = f"{MUT}/{mid}.log"
        open(log, "w").close()
        t = time.time()
        if mid.startswith("base-"):
            failed = run_kind(mid[5:], log)
            line = f"{mid}: {'ok' if not failed else 'BASE FAILS'} {sorted(failed)} {time.time() - t:.0f}s"
        else:
            _, what, path, old, new, kind, expect = table[mid]
            undo = apply(mid, path, old, new, kind)
            try:
                failed = run_kind(kind, log)
            finally:
                undo()
            if expect == PASS:
                verdict = "passes, as it must" if not failed else "FAILS (it must pass)"
            elif expect is None:
                verdict = "caught" if failed else "SURVIVES"
            else:
                verdict = "caught, as expected" if failed == set(expect) else "CAUGHT OTHERWISE" if failed else "SURVIVES"
            line = f"{mid} [{kind}] {what}: {verdict}; failed: {sorted(failed)}; {time.time() - t:.0f}s"
        print(line, flush=True)
        res.write(line + "\n"); res.flush()
        if not clean():
            sys.exit("the tree is not clean after the mutant: stop")


main()
NOVA_62_EOF
```

- [ ] **Step 2: The suite, as CI's jobs run it.** With `export
  RUST_BACKTRACE=1` first in each tool call of this step. The build, each
  a command of its own:

  ```sh
  { echo "Task 5 Step 2, before the build"; df -m / | tail -1; } >> "$P/exec62/logs/df.log"; tail -n 1 "$P/exec62/logs/df.log"
  cargo build --locked --workspace
  cargo test --locked --workspace --no-run
  ```

  Then `S` in three runs, as the Conventions' block writes it, with this
  step's labels (`cleantmp` and the disk check before each run, at least
  8,900 MiB before the third, and the check again right after each).
  Expected: each `Finished`; `1310 1 8` (121 s), `2 0 0` (2 s), `1548 0 2`
  (191 s): `2860 1 10 116`, as without it; `grep -c 'Running
  tests/selfhost.rs'` 0; the third replay's lowest reading 6,992 MiB, right
  after the third run, which began at 9,388. Then `cleantmp`.
- [ ] **Step 3: `selfhost.rs`, fmt and clippy.** `SH >
  "$P/exec62/sh-5.txt" 2>&1` with its build, as the Conventions' block
  writes it, with this step's labels; then, each a command of its own:

  ```sh
  cargo fmt --all -- --check
  { echo "Task 5 Step 3, before the stable clippy"; df -m / | tail -1; } >> "$P/exec62/logs/df.log"; tail -n 1 "$P/exec62/logs/df.log"
  cargo clippy --locked --all-targets --all-features -- -D warnings
  cargo clippy --locked --all-features --test selfhost -- -D warnings
  ```

  Expected: `SH` 71 passed, 0 failed, 3 ignored, `finished in` about 190
  s (190.90 s in the third replay, 175.28 s in the second; 187.50 and
  196.06 s at Tasks 1 and 2); each check clean. The 1.100 clippy last ran
  at Task 2, Step 5, on this code: Tasks 3 and 4 change no file a build
  reads (decision 30).
- [ ] **Step 4: Rust 1.78, and the lock.** Each a command of its own:

  ```sh
  { echo "Task 5 Step 4, before the Rust 1.78 check"; df -m / | tail -1; } >> "$P/exec62/logs/df.log"; tail -n 1 "$P/exec62/logs/df.log"
  RUSTUP_TOOLCHAIN=1.78.0 RUSTFLAGS='-D warnings' CARGO_TARGET_DIR=/dev/shm/nova-msrv-62 cargo check --locked --workspace
  rm -rf /dev/shm/nova-msrv-62
  git diff c51d9b39 HEAD -- Cargo.lock '*Cargo.toml' | wc -l
  ```

  Expected: `Finished` with no warning, `nova-doc` checked (27 s in the
  third replay, 26 and 46 s in the earlier ones; 298 MiB under
  `/dev/shm`); `0`.
- [ ] **Step 5: The mutants** (decision 28), each a command of its own
  (`mutrun.py` restores each file and stops if the tree is not clean
  before or after a mutant; its runs build):

  ```sh
  { echo "Task 5 Step 5, before the mutants"; df -m / | tail -1; } >> "$P/exec62/logs/df.log"; tail -n 1 "$P/exec62/logs/df.log"
  timeout 590 python3 "$P/exec62/mutrun.py" base-outline base-snap O1 O2 O3 O4 O5 O6 O7 O8 O9 O10 S1 S2 S3 S4 S5 S6 S7 S8 S9
  timeout 590 python3 "$P/exec62/mutrun.py" C1 C2 C3 C4 C5 C6 N1 N2 N3 F1 F2 F3
  timeout 590 python3 "$P/exec62/mutrun.py" base-docs D1 D2 D3 R1 R2 R3 R4
  grep -c 'as expected\|as it must' "$P/exec62/mut/results.txt"; grep -c 'caught, as expected' "$P/exec62/mut/results.txt"
  { echo "Task 5 Step 5, before the last build"; df -m / | tail -1; } >> "$P/exec62/logs/df.log"; tail -n 1 "$P/exec62/logs/df.log"
  cargo build --locked --workspace; cargo test --locked --workspace --no-run; git status --short
  ```

  Expected: the three guards `ok []`; each mutant's line ends `caught, as
  expected` or `passes, as it must`; the runs took 168, 27 and 4 s in the
  third replay; `38` and `35`; the last builds restore the tree's binaries and
  tests; nothing to commit. The docs mutants read the contact from
  `$P/exec62/conduct-contact.txt` and the records' day from ADR 0064's
  Status (the replay ran them on a rehearsal of Tasks 3 and 4 with a
  stand-in contact). The mutants, each with its file, its edit, what runs
  and what must fail (`unit:` an outline unit test, `test:` a stability
  test, a page's name as the stability test lists it, `stale:` a snapshot
  file it names for deletion, `docs:`, `cites:`, `recchk:` or `redate:` a
  script that fails):

  - **O1**, a page's items left unsorted (`crates/nova-doc/src/outline.rs`: `    items.sort_by(|a, b| (&a.name, a.kind.word()).cmp(&(&b.name, b.kind.word())));\n` → nothing); runs the outline's unit tests and the stability test; fails: `unit:a_page_sorts_its_items_methods_and_impls`, `test:std_public_signatures_match_their_snapshots`, `std_bytes`, `std_collections`, `std_core`, `std_crypto`, `std_fs`, `std_http`, `std_io`, `std_json`, `std_log`, `std_net`, `std_process`, `std_strings`, `std_sync`, `std_task`, `std_time`, `std_ui`, `std_ui_html`, `std_ui_router`, `std_ui_ssr`.
  - **O2**, a line break joined with nothing (`crates/nova-doc/src/outline.rs`: `            } else if !closes && !out.ends_with(['(', '[', '<', '{']) {\n                out.push(' ');\n            }` → `            } else if !closes && !out.ends_with(['(', '[', '<', '{']) {\n            }`); runs the outline's unit tests and the stability test; fails: `unit:a_signature_is_its_text_on_one_line`, `test:std_public_signatures_match_their_snapshots`, `std_crypto`, `std_http`.
  - **O3**, `&gt;` left encoded (`crates/nova-doc/src/outline.rs`: `        .replace("&gt;", ">")\n` → nothing); runs the outline's unit tests and the stability test; fails: `unit:a_doc_change_leaves_the_outline_and_a_type_change_does_not`, `unit:a_page_sorts_its_items_methods_and_impls`, `unit:a_signature_is_its_text_on_one_line`, `unit:the_sample_sites_pages_in_order`, `test:std_public_signatures_match_their_snapshots`, `std`, `std_bytes`, `std_collections`, `std_core`, `std_crypto`, `std_fs`, `std_http`, `std_io`, `std_json`, `std_log`, `std_net`, `std_process`, `std_strings`, `std_sync`, `std_task`, `std_test`, `std_time`, `std_ui`, `std_ui_html`, `std_ui_router`, `std_ui_ssr`.
  - **O4**, a record's private fields not noted (`crates/nova-doc/src/outline.rs`: `        if item.hidden_fields {` → `        if false {`); runs the outline's unit tests and the stability test; fails: `unit:the_sample_sites_pages_in_order`, `test:std_public_signatures_match_their_snapshots`, `std_collections`, `std_core`, `std_fs`, `std_http`, `std_net`, `std_strings`, `std_sync`, `std_task`, `std_time`, `std_ui`, `std_ui_ssr`.
  - **O5**, members' and impls' methods left unsorted (`crates/nova-doc/src/outline.rs`: `    named.sort();\n` → nothing); runs the outline's unit tests and the stability test; fails: `unit:a_page_sorts_its_items_methods_and_impls`, `test:std_public_signatures_match_their_snapshots`, `std`, `std_collections`, `std_core`, `std_fs`, `std_http`, `std_io`, `std_log`, `std_net`, `std_strings`, `std_sync`, `std_time`, `std_ui`, `std_ui_ssr`.
  - **O6**, impls left unsorted (`crates/nova-doc/src/outline.rs`: `    blocks.sort();\n` → nothing); runs the outline's unit tests and the stability test; fails: `unit:a_page_sorts_its_items_methods_and_impls`, `test:std_public_signatures_match_their_snapshots`, `std`, `std_core`, `std_io`, `std_json`, `std_net`, `std_strings`.
  - **O7**, pages left unsorted (`crates/nova-doc/src/outline.rs`: `        pages.sort_by(|a, b| a.title.cmp(&b.title));\n` → nothing); runs the outline's unit tests and the stability test; fails: `unit:the_sample_sites_pages_in_order`.
  - **O8**, a comma before a closing bracket kept (`crates/nova-doc/src/outline.rs`: `            if closes && out.ends_with(',') {` → `            if false && out.ends_with(',') {`); runs the outline's unit tests and the stability test; fails: `unit:a_doc_change_leaves_the_outline_and_a_type_change_does_not`, `unit:a_page_sorts_its_items_methods_and_impls`, `unit:a_signature_is_its_text_on_one_line`, `test:std_public_signatures_match_their_snapshots`, `std_crypto`, `std_http`.
  - **O9**, std's builtins left unsorted (`crates/nova-doc/src/outline.rs`: `    builtins.sort();\n` → nothing); runs the outline's unit tests and the stability test; fails: `test:std_public_signatures_match_their_snapshots`, `std`.
  - **O10**, std's primitive types left unsorted (`crates/nova-doc/src/outline.rs`: `    primitives.sort_by_key(|pr| pr.name);\n` → nothing); runs the outline's unit tests and the stability test; fails: `test:std_public_signatures_match_their_snapshots`, `std`.
  - **S1**, a std parameter's type changed (`std/test/lib.nova`: `pub fn assert(cond: Bool, msg: String)` → `pub fn assert(cond: Bool, msg: Int)`); runs the stability test; fails: `test:std_public_signatures_match_their_snapshots`, `std_test`.
  - **S2**, a std parameter renamed (`std/strings/lib.nova`: `pub fn string_from_chars(cs: [Char]) -> String { str_from_chars(cs) }` → `pub fn string_from_chars(chars: [Char]) -> String { str_from_chars(chars) }`); runs the stability test; fails: `test:std_public_signatures_match_their_snapshots`, `std_strings`.
  - **S3**, a std function added (`std/process/lib.nova`: `pub fn exit(code: Int) { process_exit(code) }` → `pub fn exit(code: Int) { process_exit(code) }\n\n/// A function added.\npub fn added_by_a_mutant() -> Int { 1 }`); runs the stability test; fails: `test:std_public_signatures_match_their_snapshots`, `std_process`.
  - **S4**, a std item removed (`std/process/lib.nova`: the 16 lines from `/// Returns the path of the running executable.` to `}` → nothing); runs the stability test; fails: `test:std_public_signatures_match_their_snapshots`, `std_process`.
  - **S5**, a record's field made private (`std/process/lib.nova`: `    pub stderr: Bytes,\n}` → `    stderr: Bytes,\n}`); runs the stability test; fails: `test:std_public_signatures_match_their_snapshots`, `std_process`.
  - **S6**, a record's fields reordered (`std/process/lib.nova`: `    /// Everything the program wrote to its standard output.\n    pub stdout: Bytes,\n    /// Everything the program wrote to its standard error.\n    pub stderr: Bytes,\n` → `    /// Everything the program wrote to its standard error.\n    pub stderr: Bytes,\n    /// Everything the program wrote to its standard output.\n    pub stdout: Bytes,\n`); runs the stability test; fails: `test:std_public_signatures_match_their_snapshots`, `std_process`.
  - **S7**, a std doc comment changed (must pass) (`std/process/lib.nova`: `/// Returns the path of the running executable.` → `/// Returns the path of the executable that is running now.`); runs the stability test; fails: nothing (it must pass).
  - **S8**, a std declaration reformatted (must pass) (`std/process/lib.nova`: `pub fn exit(code: Int) { process_exit(code) }` → `pub fn exit(\n    code: Int,\n) {\n    process_exit(code)\n}`); runs the stability test; fails: nothing (it must pass).
  - **S9**, two std items reordered (must pass) (`std/process/lib.nova`: the 16 lines from `/// Returns the path of the running executable.` to `}` → nothing; and `` /// Ends the program at once with the exit status `code`, after flushing\n `` → the 18 lines from `/// Returns the path of the running executable.` to `` /// Ends the program at once with the exit status `code`, after flushing ``); runs the stability test; fails: nothing (it must pass).
  - **C1**, a flag added to nova fmt (`crates/nova-cli/src/cmd/fmt.rs`: `    #[arg(long, conflicts_with = "paths")]\n    stdin: bool,\n}` → the 7 lines from `    #[arg(long, conflicts_with = "paths")]` to `}`); runs the stability test; fails: `test:every_commands_help_matches_its_snapshot`, `help_fmt`.
  - **C2**, nova doc --open removed (`crates/nova-cli/src/cmd/doc.rs`: `    /// Open the site's start page afterwards, with $BROWSER or the\n    /// system's opener.\n    #[arg(long)]\n    open: bool,\n\n` → nothing; and `    if cmd.open {` → `    if false {`); runs the stability test; fails: `test:every_commands_help_matches_its_snapshot`, `help_doc`.
  - **C3**, a command's description changed (`crates/nova-cli/src/main.rs`: `    /// Make the current directory a project.` → `    /// Make the directory you are in a project.`); runs the stability test; fails: `test:every_commands_help_matches_its_snapshot`, `help`, `help_init`.
  - **C4**, a nova build flag's doc line changed (`crates/nova-cli/src/cmd/run.rs`: `    /// Optimizing build via the LLVM backend` → `    /// An optimizing build through the LLVM backend`); runs the stability test; fails: `test:every_commands_help_matches_its_snapshot`, `help_build`.
  - **C5**, a hidden flag shown (`crates/nova-cli/src/cmd/parse.rs`: `#[arg(long, hide = true, conflicts_with_all = ["ast", "check"])]` → `#[arg(long, conflicts_with_all = ["ast", "check"])]`); runs the stability test; fails: `test:every_commands_help_matches_its_snapshot`, `help_parse`.
  - **C6**, a command added (`crates/nova-cli/src/main.rs`: `    Version,\n}` → `    Version,\n    /// A command a mutant adds.\n    Mutant,\n}`; and `        Command::Version => cmd::version::run(),` → `        Command::Version => cmd::version::run(),\n        Command::Mutant => Ok(()),`); runs the stability test; fails: `test:every_commands_help_matches_its_snapshot`, `help`, `help_mutant`.
  - **N1**, normalise not replacing the usage's name (`crates/nova-cli/tests/stability.rs`: `            if let Some(rest) = line.strip_prefix(&usage) {` → `            if let Some(rest) = line.strip_prefix(&usage).filter(|_| false) {`); runs the stability test; fails: `test:the_usage_line_names_nova`.
  - **N2**, normalise keeping a line's trailing spaces (`crates/nova-cli/tests/stability.rs`: `        .map(str::trim_end)\n` → nothing); runs the stability test; fails: `test:every_commands_help_matches_its_snapshot`, `test:the_usage_line_names_nova`, `help_check`.
  - **N3**, the command list read as empty (`crates/nova-cli/tests/stability.rs`: `        .filter(|name| *name != "help")` → `        .filter(|name| *name == "help")`); runs the stability test; fails: `test:every_commands_help_matches_its_snapshot`.
  - **F1**, a snapshot missing (`crates/nova-cli/tests/snapshots/stability__std_json.snap` deleted); runs the stability test; fails: `test:std_public_signatures_match_their_snapshots`, `std_json`.
  - **F2**, a stale std snapshot (a copy of `crates/nova-cli/tests/snapshots/stability__std_json.snap` added as `crates/nova-cli/tests/snapshots/stability__std_gone.snap`); runs the stability test; fails: `test:std_public_signatures_match_their_snapshots`, `stale:tests/snapshots/stability__std_gone.snap`.
  - **F3**, a stale help snapshot (a copy of `crates/nova-cli/tests/snapshots/stability__help_lsp.snap` added as `crates/nova-cli/tests/snapshots/stability__help_gone.snap`); runs the stability test; fails: `test:every_commands_help_matches_its_snapshot`, `stale:tests/snapshots/stability__help_gone.snap`.
  - **D1**, a word of the promise changed (`docs/stability.md`: `` keeps working\nwith every later `1.x` release `` → `` keeps working\nwith most later `1.x` releases ``); runs `docs62.py` with the contact, `cites64.py`, `recchk64.py`, `redate.sh --check records`; fails: `docs:`, `recchk:`.
  - **D2**, a relative link broken (`README.md`: `` [`SECURITY.md`](SECURITY.md) how to report `` → `` [`SECURITY.md`](SECURITY.txt) how to report ``); runs `docs62.py` with the contact, `cites64.py`, `recchk64.py`, `redate.sh --check records`; fails: `cites:`, `docs:`, `recchk:`.
  - **D3**, the conduct contact's placeholder left (`CODE_OF_CONDUCT.md`: `privately, at\n` → `privately, at <CONDUCT_CONTACT>\n`); runs `docs62.py` with the contact, `cites64.py`, `recchk64.py`, `redate.sh --check records`; fails: `docs:`, `recchk:`.
  - **R1**, a cited line moved (`docs/stability.md`: `# Nova's stability promise\n` → `# Nova's stability promise\n\n`); runs `docs62.py` with the contact, `cites64.py`, `recchk64.py`, `redate.sh --check records`; fails: `cites:`, `docs:`, `recchk:`.
  - **R2**, a stray date in the master spec's note (`nova-spec/00-MASTER-SPEC.md`: `` 0064):** `docs/stability.md` and ADR 0064 make these rules precise `` → `` 0064):** On 2000-01-01, `docs/stability.md` and ADR 0064 make these rules precise ``); runs `docs62.py` with the contact, `cites64.py`, `recchk64.py`, `redate.sh --check records`; fails: `redate:`.
  - **R3**, a scratch path in ADR 0064 (`docs/adr/0064-the-stability-promise.md`: `## Context\n` → `## Context\n\nSee /tmp/notes.\n`); runs `docs62.py` with the contact, `cites64.py`, `recchk64.py`, `redate.sh --check records`; fails: `recchk:`.
  - **R4**, a CI run's placeholder in ADR 0064 (`docs/adr/0064-the-stability-promise.md`: `` `Cargo.toml` or `Cargo.lock` changed.\n `` → `` `Cargo.toml` or `Cargo.lock` changed. <CI_RUN>\n ``); runs `docs62.py` with the contact, `cites64.py`, `recchk64.py`, `redate.sh --check records`; fails: `recchk:`.

- [ ] **Step 6: The tree, counted.** Each a command of its own:

  ```sh
  git diff --stat c51d9b39 HEAD -- . ':(exclude)docs/superpowers' | tail -1
  git diff --check c51d9b39 HEAD -- . ':(exclude)docs/superpowers'; echo "check $?"
  git grep -l -F -f "$P/exec62/conduct-contact.txt" -- . ':(exclude)docs/superpowers'
  git grep -l -F '<CONDUCT_CONTACT>' -- . ':(exclude)docs/superpowers'; echo "grep $?"
  ```

  Expected: `63 files changed, 2850 insertions(+), 8 deletions(-)`, the
  split's last commit's (the contact takes the placeholder's place in one
  line; `docs/superpowers` is left out, the spec's amendment and this plan,
  whose patch blocks hold the one-space context lines `--check` would
  report); `check 0`; `CODE_OF_CONDUCT.md` alone; `grep 1` (none left).
- [ ] **Step 7: The review.** One fresh read-only reviewer (a subagent with
  no part in the work) reads the branch's diff from `c51d9b39`, the spec
  and its amendment, and this plan, for correctness against the spec: each
  document against §3 (the words byte for byte but P1's, P2's and the contact),
  the links; `outline.rs` against §4.1 (the joining rule, the order, the
  private fields, rustdoc, 1.78's forms); `stability.rs` against §4.2 and
  §4.3 (`catch_unwind`, the stale check, `normalise`, `NO_COLOR`, the fresh
  `NOVA_HOME`); the snapshots against the built `nova` and std; ADR 0064
  and the notes against §9, the records' rule and rulings (a) to (c). It
  writes its findings to `$P/exec62/review.md`, each with its place and
  its severity, and changes nothing. It never prints the conduct contact.
- [ ] **Step 8: The review's fixes.** Each finding is fixed in the smallest
  way or answered in the ledger; every fix is test first where a test can
  show it; then what the fix touches runs again (below: the build, the
  suite, `SH`, fmt and both clippy commands on both toolchains, and the
  records' checks), and, after the commit, the mutants it touches. The
  records come before this step (decision 22), so after any fix, ADR 0064
  and the notes are brought up to date in the same commit wherever a fix
  changes what they say or moves a line the ADR cites (`cites64.py`'s rows
  with them). The fix commit does not re-date the records (decision 29).
  First the commit's message, which the checks read:

```sh
cat > "$P/exec62/msg-62-fix.txt" <<'EOF'
6.2: the review's fixes

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  Then, if the fix changed a file a build reads (code, a test or a
  snapshot; decision 30), the build, each a command of its own:

  ```sh
  { echo "Task 5 Step 8, before the build"; df -m / | tail -1; } >> "$P/exec62/logs/df.log"; tail -n 1 "$P/exec62/logs/df.log"
  cargo build --locked --workspace
  cargo test --locked --workspace --no-run
  ```

  then `S` in three runs and `SH > "$P/exec62/sh-5.txt" 2>&1` with its
  build, each as the Conventions' block writes it, with this step's labels
  (`S` with `export RUST_BACKTRACE=1`, as in Step 2; `SH` into Step 3's
  file, so that Step 9 reads the last run); then fmt and both clippy
  commands on the local stable and on 1.100.0, as the pull request's body
  ticks them, each a command of its own:

  ```sh
  cargo fmt --all -- --check
  { echo "Task 5 Step 8, before the stable clippy"; df -m / | tail -1; } >> "$P/exec62/logs/df.log"; tail -n 1 "$P/exec62/logs/df.log"
  cargo clippy --locked --all-targets --all-features -- -D warnings
  cargo clippy --locked --all-features --test selfhost -- -D warnings
  { echo "Task 5 Step 8, before the 1.100 clippy"; df -m / | tail -1; } >> "$P/exec62/logs/df.log"; tail -n 1 "$P/exec62/logs/df.log"
  CARGO_TARGET_DIR="$P/exec62/target-1100" cargo +1.100.0 clippy --locked --all-targets --all-features -- -D warnings
  CARGO_TARGET_DIR="$P/exec62/target-1100" cargo +1.100.0 clippy --locked --all-features --test selfhost -- -D warnings
  rm -rf "$P/exec62/target-1100"
  { echo "Task 5 Step 8, after target-1100 removed"; df -m / | tail -1; } >> "$P/exec62/logs/df.log"; tail -n 1 "$P/exec62/logs/df.log"
  ```

  Expected: as in Steps 2 and 3 and Task 2, Step 5 (the counts up by any
  test the fix adds), each clean. A fix to documents or records alone
  changes no file a build reads, and none of these runs again: the body's
  ticks stand on Steps 2 and 3 and Task 2, Step 5.

  Then, before the commit, each line a command of its own (the first two
  read a day from its file and pass it on in the same line; each tool call
  is a fresh shell):

  ```sh
  D=$(sed -n 's/^Accepted (\([0-9-]*\))\. Branch .*/\1/p' docs/adr/0064-the-stability-promise.md); echo "$D"; test "$(TZ=UTC git log -1 --date=format-local:%Y-%m-%d --format=%ad HEAD)" = "$D" && echo "Task 4's day"; bash "$P/exec62/redate.sh" --check records "$D" | tail -1
  DD=$(sed -n 's/^\*\*Amended \([0-9-]*\) (6\.2, ADR 0064):\*\*.*/\1/p' README.md); echo "$DD"; bash "$P/exec62/redate.sh" --check docs "$DD" | tail -1
  python3 "$P/exec62/docs62.py" "$P/exec62/conduct-contact.txt" | tail -1
  python3 "$P/exec62/cites64.py" | tail -1
  BASE64=<Task 3's commit> python3 "$P/exec62/recchk64.py" "$P/exec62/msg-62-fix.txt" | tail -2
  ```

  Expected: the day the records carry, `Task 4's day` (HEAD, before the
  fix commit, is Task 4's commit, made that day; if the day turned between
  Task 4, Step 3 and its commit, the line says nothing, which is recorded
  in the ledger, and the records' day stands) and `redate: ok`; README's
  day (Task 3's) and `redate: ok`; `docs: ok`; `cites: ok N` (72 if no
  citation was added); and `recchk: ok`, or, if the fix changed files
  outside the four records, `FAIL files: not records: [...]` naming
  exactly those files, any other `FAIL` line being on one of them (code or
  a document, which the records' rule does not bind), each judged in the
  ledger, and none on a record or the message. Then one commit, `6.2: the
  review's fixes`: `git add -A`, `git status --short`, `git commit -F
  "$P/exec62/msg-62-fix.txt"`. No finding, no commit.

  Then the mutants the fix touches, on the committed tree, which is clean
  as `mutrun.py` needs (no temporary commit, no `git reset`). First
  `mutants.py` is brought up to date for any mutant whose old text the
  fix changed (`mutrun.py` stops on one whose old text is not there
  exactly once), each change in the ledger. Then, each a command of its
  own, `BASE64` naming Task 4's commit (`HEAD~1` now, `mutrun.py`'s
  default, named here so that it stays right), the disk check first:

  ```sh
  { echo "Task 5 Step 8, before the mutants"; df -m / | tail -1; } >> "$P/exec62/logs/df.log"; tail -n 1 "$P/exec62/logs/df.log"
  BASE64=<Task 4's commit> timeout 590 python3 "$P/exec62/mutrun.py" base-outline base-snap <each outline, std, command, test or file mutant the fix touches>
  BASE64=<Task 4's commit> timeout 590 python3 "$P/exec62/mutrun.py" base-docs <each documents or records mutant the fix touches>
  git status --short
  ```

  Expected: each guard `ok []`, each mutant as in Step 5, and nothing to
  commit. `base-docs` is `ok []` when the fix changed only the four
  records (`recchk64.py` then reads the fix's own lines); if it changed
  any other file, `recchk64.py`'s files rule names exactly those files
  and the guard reads `BASE FAILS ['recchk:']`: then the second command
  runs again with `BASE64=HEAD`, which reads only each mutant's own lines,
  so every expected set holds as written (the third replay tried both, on
  a detached rehearsal: a fix to ADR 0064 alone, its guard `ok []` with
  Task 4's commit; a fix to `outline.rs`, its guard failing so and every
  documents and records mutant as expected with `HEAD`). The results go
  in the ledger and in `mut/results.txt`, whose last line for each mutant
  Step 9 counts.
- [ ] **Step 9: The pull request, on the user's word.** Write the body:

```sh
cat > "$P/exec62/pr62-body.md" <<'EOF'
## Summary

Phase 6.2, the stability policy (spec `docs/superpowers/specs/2026-11-29-phase-6-2-the-stability-policy-design.md` with its amendment of 2026-11-29; plan `docs/superpowers/plans/2026-11-29-phase-6-2-the-stability-policy.md`; ADR 0064). What `1.0.0` promises and how it changes, in force from `1.0.0`, and snapshot tests that hold std's public signatures and every command's `--help`. No compiler, std, manifest, lock or workflow change.

## Changes

- `docs/stability.md`: what each 1.x release keeps working (the language at edition `"2026"`, std, the `nova` command and its exit codes, `nova.toml`, `nova.lock`, the index's format, `nova fmt`'s style, a WebAssembly build's `dist/`, `NOVA_HOME` and `NOVA_INDEX`), what it does not, and the rules for error codes, semver and its two exceptions, editions, deprecation, support and the minimum Rust version.
- `docs/rfcs/README.md` and `docs/rfcs/template.md`: when an RFC is needed from `1.0.0`, how it goes, its states, who decides.
- `SECURITY.md`: reports through GitHub's private vulnerability reporting, which the maintainer switches on; 7 days to an acknowledgement, up to 90 days' embargo, the scope, no bounty.
- `CONTRIBUTING.md` rewritten (who decides, how a change lands, the two compilers, the snapshots, the minimum Rust version); `CODE_OF_CONDUCT.md` says where to report; links from the README, the issue and pull request templates (a new `config.yml`) and the crates' READMEs.
- `nova-doc`'s `Site::outline`, a page's public signatures as plain text; `crates/nova-cli/tests/stability.rs` and 43 snapshots (22 of std's pages, 21 of help).
- ADR 0064, the stability promise; `CHANGELOG.md`'s `[Unreleased]`; dated notes in the Phase 6 plan and the master spec.

## Testing

- [x] `cargo test --workspace` passes: `@SUITE@` (passed, failed, ignored) here, the one failure an IPv6 test this machine cannot run; the same with `RUST_BACKTRACE=1`. Expected on CI: `2861 0 10`, `2861 0 9`, `2838 0 9`.
- [x] `cargo test --workspace --test selfhost` passes: 71 passed, 3 ignored, in @SH@ s here.
- [x] `cargo fmt --all -- --check` passes.
- [x] `cargo clippy --all-targets --all-features -- -D warnings` passes, on the local stable and on Rust 1.100.
- [x] `cargo clippy --all-features --test selfhost -- -D warnings` passes.
- [x] New tests added for new functionality: the outline's four unit tests and the three stability tests; @MUTANTS@ mutants, @CAUGHT@ caught and @PASSING@ passing as they must (the plan's decision 28).
- [x] CHANGELOG.md updated.
- Rust 1.78: `cargo check --locked --workspace` is clean; no `Cargo.toml` or `Cargo.lock` change.
- The documents are the approved spec's text byte for byte, but the two sentences the user's rulings P1 and P2 corrected and the conduct contact; every link resolves; 43 promise checks against the built `nova` pass.

## Stability

- [x] Changes nothing the stability promise covers (it writes the promise; std's API and every `--help` are unchanged, and the new snapshots hold them)
- [ ] Changes std's public API or a command's `--help`: the snapshots are updated, and the diff is meant
- [ ] Needs an RFC (docs/rfcs/README.md): RFC ____
- [ ] Breaks the promise, or is an exception: recorded in CHANGELOG.md and an ADR

## Phase Gate Criteria

Phase 6.2's gate (spec §13): the documents, linked from the README; the snapshot tests passing on three systems (this run is their first on macOS and Windows) and failing on a changed signature or flag, as the mutants showed (ADR 0064); the existing suites unchanged; fmt, Clippy, MSRV and the package gate; no workflow, manifest or `Cargo.lock` change; ADR 0064 and the notes; the user's part: the conduct contact given and in `CODE_OF_CONDUCT.md`, and private vulnerability reporting the maintainer's switch.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  Then its figures, from this branch's last runs (Steps 2, 3 and 5, or
  Step 8's if it ran them again), all in one tool call, since the
  variables live in its shell alone (a variable set in one call is empty
  in the next, and the placeholders would be filled with nothing):

  ```sh
  suite=$(cat "$P/exec62/s-a.txt" "$P/exec62/s-b.txt" "$P/exec62/s-c.txt" | grep '^test result' | awk '{p += $4; f += $6; i += $8} END {print p, f, i}')
  sh=$(grep -ho 'finished in [0-9.]*s' "$P/exec62/sh-5.txt" | sed 's/finished in //; s/s$//')
  verdicts() { awk -v pat="$1" '$1 !~ /^base-/ {last[$1] = $0} END {n = 0; for (k in last) if (index(last[k], pat)) n++; print n}' "$P/exec62/mut/results.txt"; }
  caught=$(verdicts 'caught, as expected'); passing=$(verdicts 'passes, as it must')
  echo "suite '$suite'; selfhost '$sh'; mutants $((caught + passing)), caught $caught, passing $passing"
  sed -i "s/@SUITE@/$suite/; s/@SH@/$sh/; s/@MUTANTS@/$((caught + passing))/; s/@CAUGHT@/$caught/; s/@PASSING@/$passing/" "$P/exec62/pr62-body.md"
  grep -c '@[A-Z_]*@' "$P/exec62/pr62-body.md"
  grep -cF "\`$suite\` (passed, failed, ignored) here" "$P/exec62/pr62-body.md"
  grep -cF "3 ignored, in $sh s here" "$P/exec62/pr62-body.md"
  grep -cF "; $((caught + passing)) mutants, $caught caught and $passing passing" "$P/exec62/pr62-body.md"
  grep -cE '`[0-9]+ [0-9]+ [0-9]+` \(passed|3 ignored, in [0-9.]+ s here|; [1-9][0-9]* mutants, [1-9][0-9]* caught and [0-9]+ passing' "$P/exec62/pr62-body.md"
  ```

  Expected: `suite '2860 1 10'; selfhost '190.90'; mutants 38, caught 35,
  passing 3`, or this run's own figures, none empty; then `0` (no
  placeholder left); `1`, `1` and `1` (each placeholder's line holds the
  value filled from the run); and `3` (the three lines hold numbers where
  the placeholders were: an empty variable fails this line, though the one
  before would match). Any other count: the body is written again from its
  here-document and this block run again, in one tool call. If Step 8
  added tests, the "Expected on CI" counts and the new tests' line are
  brought up to date first, and recorded in the ledger.
  Check it: no local path (`grep -c '/tmp\|/home\|exec62'
  "$P/exec62/pr62-body.md"` prints 0), no conduct contact (`grep -c -F -f
  "$P/exec62/conduct-contact.txt" "$P/exec62/pr62-body.md"` prints 0), no
  person, no model identifier, the last two lines as written.
  Then the main session asks the user for the push and the pull request,
  with the branch's head and the figures. **Stop here until the user
  answers.** On their word: `git push -u origin
  claude/loving-archimedes-frtf5q-62` (retried with backoff on a network
  error); `create_pull_request` (base `main`, head the branch, title
  "Phase 6.2: the stability policy, the RFC process, the MSRV policy and
  SECURITY.md", the body from the file, not a draft); read the body back
  with `pull_request_read` and, if the server changed its end,
  `update_pull_request` with the file again; `subscribe_pr_activity`.
- [ ] **Step 10: CI on the pull request.** When the runs finish, the main
  session finds the CI run for the head and its jobs (Conventions:
  `list_workflow_runs` with `ci.yml`, the branch and `pull_request`, the run
  whose `head_sha` is the head's; then `list_workflow_jobs` with its id),
  and that `release.yml` lists no run for the head; the helper
  (Conventions), given the run's id and its jobs' ids, writes
  `$P/exec62/ci-<run>.txt`. Expected (decision 32):
  - **CI: 20 jobs, all green.** Test: `2861/0/10`, `2861/0/9` and
    `2838/0/9` on Linux, macOS and Windows (#155's `2854/0/10`,
    `2854/0/9`, `2831/0/9` and the seven new tests), 116 `test result:`
    lines each, the `stability` target's `3 passed` on each. Selfhost: 71,
    69 and 65 passed, 3 ignored, `selfhost.rs` under 80, 100 and 110 s
    (#155: 60.74, 73.83, 89.71); a time past its line goes to the user
    with the merge question. The bootstrap step: S1 == S2 == S3 (9,544,304
    bytes each on #155; its size recorded, not expected).
  - **Playground:** the sizes #155's, since 6.2 changes nothing it builds
    (2,105,688 bytes raw, 1,929,817 optimised, 658,097 gzipped, under the
    5 MB limit); the times under their limits, not #155's: hello world's
    first compile under 2,000 ms, which the Chromium test checks (87.3 ms
    on #155, 84.9 ms on `main` after it), and the compiler's ready time,
    which has no limit and is recorded (69 and 65 ms there); `84 cases, no
    throw`; 101 Runs.
  - **MSRV (1.78):** the workspace's check (`outline.rs` among it) and
    `nova-playground`'s wasm32 check, each with no warning; its
    `rust-cache` post step's error under cargo 1.78 recorded, not a failure
    (R6, 6.6's, S10).
  - **Release:** no run (`release.yml`'s pull-request paths name none of
    6.2's files).
  - **A snapshot that differs on macOS or Windows** (the help texts' first
    run there) **(differs)** from spec §7, which has it fixed in the
    review's fixes, already committed before the push (decision 32): the
    helper copies the difference insta printed into the summary; the main
    session reports it to the user, and the fix waits for their word: a
    forward commit, `6.2: the help snapshots on macOS and Windows` (below);
    then the push on their word, and this step again.

  The figures go in the ledger.

  **The forward commit, on the user's word** (decision 32): test first
  (the snapshot, or `normalise` with a case in test 3); ADR 0064 §12
  (`normalise`'s rules) and §14 (the departure) brought up to date in the
  same commit, and `cites64.py`'s `stability.rs` rows moved with any line.
  First its message, which `recchk64.py` reads:

```sh
cat > "$P/exec62/msg-62-snapfix.txt" <<'EOF'
6.2: the help snapshots on macOS and Windows

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  Then, before the commit, each line a command of its own (the line with
  `D=` reads the records' day from ADR 0064's Status and checks against it
  in the same line, as in Step 8):

  ```sh
  { echo "Task 5 Step 10, before the build"; df -m / | tail -1; } >> "$P/exec62/logs/df.log"; tail -n 1 "$P/exec62/logs/df.log"
  cargo build --locked --workspace
  cargo test --locked --workspace --no-run
  CI=1 cargo test --locked --workspace --test stability
  cargo test --locked --workspace --test stability
  cargo test --locked --workspace --lib -- outline::
  git status --short
  cargo fmt --all -- --check
  { echo "Task 5 Step 10, before the stable clippy"; df -m / | tail -1; } >> "$P/exec62/logs/df.log"; tail -n 1 "$P/exec62/logs/df.log"
  cargo clippy --locked --all-targets --all-features -- -D warnings
  cargo clippy --locked --all-features --test selfhost -- -D warnings
  { echo "Task 5 Step 10, before the 1.100 clippy"; df -m / | tail -1; } >> "$P/exec62/logs/df.log"; tail -n 1 "$P/exec62/logs/df.log"
  CARGO_TARGET_DIR="$P/exec62/target-1100" cargo +1.100.0 clippy --locked --all-targets --all-features -- -D warnings
  CARGO_TARGET_DIR="$P/exec62/target-1100" cargo +1.100.0 clippy --locked --all-features --test selfhost -- -D warnings
  rm -rf "$P/exec62/target-1100"
  { echo "Task 5 Step 10, after target-1100 removed"; df -m / | tail -1; } >> "$P/exec62/logs/df.log"; tail -n 1 "$P/exec62/logs/df.log"
  python3 "$P/exec62/cites64.py" | tail -1
  D=$(sed -n 's/^Accepted (\([0-9-]*\))\. Branch .*/\1/p' docs/adr/0064-the-stability-promise.md); echo "$D"; bash "$P/exec62/redate.sh" --check records "$D" | tail -1
  BASE64=<Task 3's commit> python3 "$P/exec62/recchk64.py" "$P/exec62/msg-62-snapfix.txt" | tail -2
  ```

  Expected: each `Finished`; `3 passed` under `CI=1` and plain, and `git
  status --short` listing only the fix's own files (nothing written); the
  outline's `4 passed`; fmt prints nothing; each clippy command clean, on
  the local stable and on 1.100.0; `cites: ok N`; the records' day and
  `redate: ok`; `recchk: ok` but for `FAIL files: not records: [...]`
  naming exactly the fix's code and snapshot files, any other `FAIL` line
  being on one of them, each judged in the ledger. Then `git add -A`, `git
  status --short`, `git commit -F "$P/exec62/msg-62-snapfix.txt"`. Then
  the mutants the change touches, on the committed tree, `mutants.py`
  brought up to date first for any mutant whose old text the fix changed
  (as in Step 8), each a command of its own:

  ```sh
  { echo "Task 5 Step 10, before the mutants"; df -m / | tail -1; } >> "$P/exec62/logs/df.log"; tail -n 1 "$P/exec62/logs/df.log"
  timeout 590 python3 "$P/exec62/mutrun.py" base-snap <N1 and N2 if normalise changed; S1 to S9 and C1 to C6 if a snapshot changed>
  timeout 590 python3 "$P/exec62/mutrun.py" base-outline <O1 to O10, only if outline.rs changed>
  { echo "Task 5 Step 10, before the last build"; df -m / | tail -1; } >> "$P/exec62/logs/df.log"; tail -n 1 "$P/exec62/logs/df.log"
  cargo build --locked --workspace; cargo test --locked --workspace --no-run; git status --short
  ```

  Expected: each guard `ok []`, each mutant as in Step 5, and nothing to
  commit; the results in the ledger and `mut/results.txt`. A documents or
  records mutant runs again only if the fix changed its old text (then
  as in Step 8, with `BASE64=HEAD`).
- [ ] **Step 11: Private vulnerability reporting, and the merge, on the
  user's word.**
  - **Private vulnerability reporting** (decision 21): the main session
    asks the user whether it is on (the repository's **Settings**, the
    sidebar's **Security** section, **Private vulnerability reporting**,
    **Enable**) and records the answer in the ledger in their words.
    Either answer allows the merge; nothing in the repository changes with
    it.
  - Then the main session asks the user to merge, with CI's figures and
    anything past a line.
  - **Has `main` moved?** First `git fetch origin main` (retried with
    backoff), then `git rev-parse origin/main`, which must print
    `fcab950686e62af15e1b6c09e5175785a933184d`, the branch's base. If it
    prints another, `main` moved: stop, and the main session asks the user
    (6.0's ruling R8), with `git log --oneline fcab9506..origin/main`;
    nothing is merged until they answer.
  - **The merge:** `merge_pull_request` with `merge_method: rebase` and
    `expectedHeadSha` the head CI ran on, its full 40 hex digits (`git
    rev-parse HEAD`, equal to `pull_request_read`'s `head.sha`). Never
    auto-merge. Then `unsubscribe_pr_activity` for the pull request.
  - **Then `main` again:** `git fetch origin main` (retried with backoff);
    `git diff <the head> origin/main --stat` prints nothing (the merged
    tree is the branch's), and `git log --format='%H %s'
    fcab9506..origin/main` lists the pull request's commits (the spec's
    approval, this plan's, Tasks 1 to 4's, and the review's fixes if any),
    each with a new hash; `main`'s hashes go in the ledger. This fetch's
    `origin/main` is the one Task 6 uses.
  - **If a fetch is refused** (by a permission or safety rule, or a
    network error after the retries), nothing works around it but this,
    read only, with the GitHub MCP tools: `list_commits` (`sha: main`)
    gives `main`'s head and newest commits, which stand for `origin/main`
    in the checks above (before the merge, its head against `fcab9506`);
    `get_commit` gives no tree, so after the merge the tree is compared by
    the root's entries: `get_file_contents` (`path: /`, `sha:` `main`'s
    head) lists each top-level entry with its hash, each equal to `git
    ls-tree <the head>`'s line for that name, the same names on both
    sides. Record the refusal and the comparison in the ledger;
    `origin/main` then stays `fcab9506`, which Task 6 allows for.

## After the merge

### Task 6: `main`'s CI, the checks on `main`, and 6.2's gate

- [ ] **Step 1: `main`'s CI.** Arm a check-in (`send_later`, about 15
  minutes); find `main`'s CI run for the merged head (Conventions:
  `list_workflow_runs` with `ci.yml`, the branch `main` and `push`, the
  run whose `head_sha` is the merged head's, `origin/main` after Task 5,
  Step 11's fetch or `list_commits`' newest), read it with `actions_get`
  (`get_workflow_run`) and its jobs with `list_workflow_jobs`. It is
  accepted by its conclusion, `success`, and its tree: `git diff <the
  branch's head> origin/main` prints nothing, `origin/main` from Task 5,
  Step 11's fetch (the rebase changes the commits' hashes, not the tree);
  if that fetch was refused, Step 11's comparison of the root's entries,
  with `sha:` the run's `head_sha`, stands for it. The helper summarises
  its logs as for Task 5, Step 10; the figures go in the ledger.
- [ ] **Step 2: The checks on `main`.** On a detached `origin/main` (`git
  checkout --detach origin/main`, then back to the branch; if Step 11's
  fetch was refused, on the branch itself, whose tree Step 1 found to be
  `main`'s), each a command of its own:

  ```sh
  { echo "Task 6 Step 2, before the build"; df -m / | tail -1; } >> "$P/exec62/logs/df.log"; tail -n 1 "$P/exec62/logs/df.log"
  cargo build --locked --workspace
  CI=1 cargo test --locked --workspace --test stability
  cargo test --locked --workspace --lib -- outline::
  python3 "$P/exec62/docs62.py" "$P/exec62/conduct-contact.txt" | tail -1
  python3 "$P/exec62/cites64.py" | tail -1
  git status --short
  ```

  and both `redate.sh --check` lines of Task 5, Step 8. Expected:
  `Finished`; `3 passed`; `4 passed`; `docs: ok`; `cites: ok 72` (or Task
  5, Step 8's count); nothing from `git status --short`; and `redate: ok`
  each.
- [ ] **Step 3: The gate** (spec §13), for the user, item by item, from the
  ledger: merged by rebase on their word, CI green on the pull request and
  on `main`'s merged commit; the documents merged and linked from the
  README, as §3 has them (`docs62.py`); the snapshot tests passing on
  three systems and failing on a changed signature or flag, as the
  mutants showed, recorded in ADR 0064; the existing suites unchanged;
  fmt, Clippy, MSRV and the package gate passing; no workflow, manifest or
  `Cargo.lock` changed; ADR 0064 and the notes merged; the user's part:
  the conduct contact given and in `CODE_OF_CONDUCT.md`, and private
  vulnerability reporting switched on or, as ADR 0064 and the plan's note
  record, the user's to do before `1.0.0` (the ledger has the answer of
  Task 5, Step 11). Then 6.3 waits for the user's word.
