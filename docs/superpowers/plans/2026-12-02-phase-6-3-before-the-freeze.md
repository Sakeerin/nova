# Phase 6.3, "before the freeze", Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use
superpowers:subagent-driven-development (recommended) or
superpowers:executing-plans to implement this plan task-by-task. Steps use
checkbox (`- [ ]`) syntax for tracking.

**Goal:** the Phase 6 plan's 6.3 (`docs/phase-6-plan.md:529-548`), as the
spec has it: `@deprecated("note")` on a public top-level function,
record, sum type, trait or const and on inherent and trait methods, in
both parsers and resolvers, each misuse the new error E0107; the warning
E0106 at each use outside the item's module, never from std's own code
or at an import, a registry dependency's hidden; the language server's
`DEPRECATED` tag and the note in its hover, `nova doc`'s "Deprecated:
note" and the outline's `@deprecated ` prefix; std deprecating nothing;
the outline's two blind spots closed (a trait impl's bindings and
methods, a default body's ` { ... }`); the first kept bug fixed (std's
bodies see std's impls alone, in S0 and N, and the fallback goes); the
second (float `%` on every backend: `frem` in both `.ll` emitters, C's
`fmod` from Cranelift, a host import on WebAssembly); issue #3 (the JIT
opens `libm.so.6` on Linux, and `extern_ffi_run` runs there);
`docs/stability.md`'s deprecation bullet; ADR 0065 and the dated notes.
No `Cargo.toml`, `Cargo.lock`, std, version or new crate; one workflow
comment. After the merge, on the user's word: `main`'s CI, the checks on
`main`, and spec §12's gate; then 6.4 waits for the user's word.

**Architecture** (S0 is the Rust compiler under `crates/`, N the Nova
compiler under `selfhost/`; each task changes both where both have the
part):
- **Task 1, issue #3:** `crates/nova-runtime/src/jit.rs` (new, Linux's
  alone: `lookup` searches the process, then `libm.so.6` opened once),
  `crates/nova-codegen-cranelift/src/lib.rs` (the JIT's symbol lookup),
  `.github/workflows/ci.yml` (one comment, three lines),
  `tests/runtime/extern_libm.nova`; `extern_ffi_run`'s Linux `ignore` goes.
- **Task 2, float `%`:** both `.ll` emitters' `frem`
  (`crates/nova-codegen-llvm/src/lib.rs`, `selfhost/src/emit_ll.nova`),
  Cranelift's call of `fmod` (imported only by a module that needs it, a
  program's own `fmod` of another signature refused: P1), WebAssembly's
  `float_rem` host import and its shim; `tests/runtime/float_remainder`.
- **Task 3, the impls fix:** S0's `visible_impls` at seven sites of
  `crates/nova-typeck/src/check.rs` and `check/fixes.rs`, N's
  `visible_impl` at six sites of `selfhost/src/`; the fallback and its
  trigger gone from both (`crates/nova-driver/src/lib.rs`,
  `selfhost/src/main.nova`); `tests/runtime/std_bodies_keep_their_impls`;
  P4's check in `selfhost.rs`.
- **Task 4, the outline:** `crates/nova-doc/src/model.rs` and
  `outline.rs`; eight of std's snapshots (+67 lines, D8 and D9).
- **Task 5, the attribute:** a string argument and attributes on members
  in both parsers and ASTs, E0107 in both resolvers, the formatter, P3's
  words; 23 case files of the differential; the E0107 row of
  `nova-spec/12-TYPESYSTEM.md`'s catalog.
- **Task 6, E0106:** both type checkers' tables and their uses;
  `tests/runtime/deprecated/`, the registry tests, 12 case files; the
  E0106 row.
- **Task 7:** `nova-lsp`'s tag and hover, `nova doc`'s note and the
  outline's prefix.
- **Task 8:** `docs/stability.md`'s bullet, the spec's §3.1.10 text.
- **Task 9, the records:** ADR 0065 (new), `CHANGELOG.md`'s
  `[Unreleased]`, the plan's 6.3 note, the master spec's note, the dated
  notes in `nova-spec/11-PARSER.md`, `12-TYPESYSTEM.md`, `14-CODEGEN.md`
  and ADRs 0008, 0056, 0058, 0061 and 0064.

**Tech Stack:**
- Rust: MSRV 1.78, edition 2021; `libc` and `lsp-types` 0.97.0 as
  `Cargo.lock` holds them, already their crates' dependencies; Nova for N.
- Python 3 for this plan's checks; Node 22 for the WebAssembly tests;
  `clang-18` for the `--release` tests and the bootstrap.
- **No new crate, feature or lock line; no workflow change but the
  comment of spec §4** (Task 1).

**Spec:**
`docs/superpowers/specs/2026-12-01-phase-6-3-before-the-freeze-design.md`,
approved by the user on 2026-12-01 as drafted (`74da3684`), with its dated
amendment, which this plan's commit appends, dated that commit's day
(decision 29).
- Read its header, §1 to §12, and the amendment, before Task 1.
- The user's decisions are decisions 1 to 14 here (D1 to D14), the
  approval decision 15, the rulings P1 to P5 decisions 16 to 20; the main
  session's rulings (a) to (d) on the prototype, of 2026-12-02, are
  decisions 21 to 24, and its ruling (e), of 2026-12-03 after fact-check
  1, decision 25.

**Base:** `74da3684` ("docs: the Phase 6.3 spec is approved"), `main`
`f9fba95e` ("6.2: the review's fixes", #156) and the spec's commit, whose
whole suite gives `2860 1 10` here (116 `test result:` lines, the IPv6
test the only failure) and `selfhost.rs` 71 apart. The branch is
`claude/loving-archimedes-frtf5q-63`, from `74da3684`, then this plan's
commit (decision 29).

**Checked on 2026-12-02 and 2026-12-03, before execution:**
- **A prototype built 6.3 whole** on a local branch from `74da3684`,
  never pushed: part 1 `80b009e4` (the JIT's libm), `affee34b` (float
  `%`), `56cc930a` (the impls fix), `5c084125` (the outline); part 2
  `03a1be7f` (the `fmod` corner, P1), `d7d07596` (the attribute, E0107,
  the formatter), `cc6f2d9a` (E0106), `065d8257` (the language server and
  `nova doc`), `2bec4e3a` (the bullet); part 3 `03825ce2` (P3's words),
  `293c4460`, `8b16194c` and `7b9b607a` (the records); part 3b `92f8fcf8`
  (P4's check) and `6ebd0eb3` (the records after P4 and P5); then the main
  session's rulings (a) to (c), forward: `c1db6699` (ADR 0065 names no CI
  run of its own pull request), `6656b5a6` (the catalog's rows carry
  their commit's day) and `8077e0f2` (ADR 0065 names this plan's path);
  then fact-check 1's fixes, forward: `975b9c2f` (`extern_libm` prints
  `cbrt(0.0)`, ruling (e)) and `eb0fff10` (ADR 0065's and the plan note's
  figures the last commit's: the 38 mutants, the 224 WebAssembly
  programs, the size), the fixed tip.
- **The split** (decisions 26 to 28): a local branch from `74da3684`, one
  commit a patch, sixteen patches, made again after fact-check 1's fixes:
  Task 1 `b9410004` (tests), `6b24c981` (code); Task 2 `7b6f3331`,
  `bd8d8457`; Task 3 `68bea1e5`, `8285d922`; Task 4 `daf9fb2a`,
  `ba4a3a64`; Task 5 `a026a123`, `bfa74ad2`; Task 6 `ea70d97a`,
  `a1c0c265`; Task 7 `e7d28eb8`, `8b700551`; Task 8 `dd324bdc`; Task 9
  `e87c55fa`. Its last tree is `eb0fff10`'s (`git diff eb0fff10` prints
  nothing; both trees `9a7895cc`); every patch applies with plain `git
  apply`, in order, on `74da3684`, printing nothing, each applied tree
  its commit's; no added line holds trailing whitespace, a CR or a
  backslash-u escape. 124 files, 5,299 lines added, 621 removed. Each of
  Tasks 1 to 8's trees differs from the first split's (Task 1 `ca19b5f5`,
  `968ebbde` to Task 8 `a0aa40b9`) by `extern_libm`'s two files alone
  (`git diff --stat`: 2 files, 6 insertions, 4 deletions), and Task 9's
  (`f6667b31`) by those and two records.
- **The replay,** each step as written here, under the process limit:
  each tests patch failed as its Step 2 records, each first failure shown
  where a test cannot fail before its code (decision 28); each code patch
  passed the whole suite in three runs (`S`: `2865 1 9` at Task 1 up to
  `2903 1 9` at Task 7, the IPv6 test the one failure, 116 lines each),
  `selfhost.rs` apart (`SH`: 71, 71, 72, 72, 72, 73 and 73 passed),
  `cargo fmt`, both clippy commands on the local stable (1.97) and `nova
  fmt --check std examples selfhost`; Tasks 5 and 6's catalog rows and
  Task 9's records dated by `redate.sh`; Task 8's bullet by `stab63.py`,
  failing before its patch and passing after; Task 9's checks. The split
  of 2026-12-02 was replayed on 2026-12-02 and 2026-12-03; after
  fact-check 1's fixes (2026-12-03), Task 1's two commits and the last
  commit were replayed again in full, and Task 9's records checked again;
  Tasks 2 to 8's figures are the first replay's, their trees differing
  from the replayed ones by `extern_libm`'s two files alone, whose tests
  (`extern_libm_run`, `extern_libm_build_standalone`, the golden suites
  and the differential's corpus) passed with the new files at Task 1 and
  at the last commit.
- **The execution rehearsed** (decision 30), on 2026-12-03 and again
  with every day set to 2026-12-02, after fact-check 1's fixes as
  before them: in a detached tree on `74da3684`,
  removed after, this plan's own text did each commit: its env file
  sourced for every command, the plan's commit (the amendment dated the
  day), each task's blocks by `patch_block` (Task 6's by its context
  line's step), the rows and the records dated by `redate.sh`, Task 8's
  and Task 9's checks (`stability: ok`, `cites: ok 74`, `recchk: ok`,
  `redate: ok`), each commit with its message and its two trailer lines.
  Every block applied, printing nothing; each tree was its split
  commit's but for `docs/superpowers` and, on 2026-12-03, the dated lines
  alone; every script here-document is its source and compiles.
- **At the last commit** (Task 10; replayed again after fact-check 1's
  fixes, whose figures these are): the suite with `RUST_BACKTRACE=1`
  exported, `2903 1 9` (`1329 1 8`, `2 0 0`, `1572 0 1` in 133, 2 and 214
  s, 116 result lines); `selfhost.rs` 73 passed in 188.72 s (187.62 s
  before the fixes); fmt and both clippy commands clean on 1.97 and on
  1.100.0; Rust 1.78's `cargo check --locked --workspace` clean in 48 s;
  `release_golden_suite` and `deprecated_build_release` under
  `NOVA_REQUIRE_CLANG=1` with `clang-18`, 2 passed (23.17 s); the
  bootstrap S1 == S2 == S3, 14,341,152 bytes each here (the debug
  runtime), N's `.ll` 13,023,224 bytes, 60.62 s; S1's golden suite 150
  passed, 9 excluded (74.49 s); `Cargo.lock`, every `Cargo.toml` and std
  unchanged since `74da3684`; the stability snapshots changed only by
  Task 4 (8 files).
- **Against the base's own binary** (built at `74da3684`): of the 159
  goldens with a `.stdout`, 155 print the same and 4 differ as meant
  (`extern_ffi`, `extern_libm`, `float_remainder`,
  `std_bodies_keep_their_impls`: the base exits 1 on each, the tip prints
  each `.stdout`); the 9 examples build the same (exit 0) with the same
  MIR; of 224 programs built with `--target wasm`, 166 give the same
  `app.wasm` and `app.js` byte for byte, 56 fail on both, and 2 differ as
  meant (`float_remainder`, `deprecated/main.nova`: the base refuses, the
  tip builds). Each comparison gave the same lines before and after
  fact-check 1's fixes.
- **The playground** (`PGW`, the Playground job's build, decision 39):
  `nova_playground.wasm` 2,108,332 bytes raw and 664,563 under `gzip -9`
  at the base, 2,136,874 and 672,974 at the last commit: 28,542 (1.35%)
  and 8,411 (1.27%) more. The Playground job's files do not change (spec
  §4); what it builds does. Against ADR 0062's limit, 5,000,000 bytes
  gzipped, CI's gzipped size estimated at about 666,500 (#156's 658,097
  scaled by 1.27%) and its `wasm-opt -Oz` size at about 1,956,000
  (1,929,817 by 1.35%), estimated since binaryen is not on this machine.
  On the page `build.mjs` makes without `wasm-opt` (673,710 bytes
  gzipped, its zlib level 9), the playground's two tests pass: under Node
  (`tests/playground/node.mjs`), hello 107.6 ms, 42 kinds, 15 ran right
  at 128, all P0002 at 129, 4.1 s; in Chromium
  (`tests/browser/playground.mjs`, the installed Playwright 1.63.0),
  the compiler ready 147 ms after navigation, hello world's first
  compile 137.4 ms, depth in the worker 84 cases, no throw, 101 Runs and
  8 requests, all for the page's files, 31 s.
- **The mutants** (decision 36): 38 breakages of what 6.3 adds, by this
  plan's own commands: spec §5's 35 (33 to be caught, O5 that must pass
  and J2 that may), R5 and A4, which the prototype's part 3 added (its
  37), and D7, which this plan adds. All 38 ran at the first split's last
  commit (2026-12-02 and 2026-12-03), and all 38 again at the last
  commit, `e87c55fa`, on 2026-12-03, so that every result and time this
  plan gives comes from one tree: 32 in fact-check 1's fix pass and the
  other six in fact-check 2's (F5, F6 and F7, whose run holds the guard
  that reads every golden, F12 and F13, whose run holds the differential
  over the corpus, `extern_libm` read by both, and O5).
  31 caught, each by exactly the tests it should be; the 5 equivalent
  mutants the user accepted (P5) pass; the one that must pass passes (a
  reworded note) and the one that may passes (libm searched first). P4's
  check also catches three of N's filter mutants beside the two P4 named
  (decision 36).
- **What the checks left standing,** each recorded or handed on: macOS's
  and Windows' runs of 6.3, `extern_ffi_run` in the Test job's main step
  on ubuntu-24.04 and the Selfhost job's lines with the new cases, which
  only this pull request's CI runs (ADR 0065 §13); the optimised
  playground's size, which only CI measures; the Selfhost job's times
  against this plan's lines, which CI does not enforce (decision 35);
  and what no test holds, in decision 36.

## Global Constraints

- **The workspace's minimum Rust stays 1.78,** edition 2021. CI's MSRV job
  runs `cargo check --locked --workspace` under `RUSTUP_TOOLCHAIN=1.78.0`
  with `RUSTFLAGS=-D warnings`, which checks the code but not the tests;
  the replay ran it clean at the last commit (Task 10, Step 4), so the
  1,994 added lines of `src` files that a 1.78 build reads are 1.78's.
  The 958 added lines of test files, and the `#[cfg(test)]` modules among
  the 1,994, no 1.78 build compiles: `cargo +1.78.0 check --workspace
  --all-targets` stops before any of them, since a dev-dependency
  (`assert_cmd` 2.2.1) needs Cargo's `edition2024`. So a scan of all 2,952
  added Rust lines for the forms stabilised after 1.78 that this plan
  names (`Option::is_none_or` 1.82, `LazyLock` and `LazyCell` 1.80,
  `std::path::absolute` 1.79, inline `const` blocks 1.79, `&raw` 1.82,
  `unsafe extern` 1.82, `Option::take_if` 1.80, `split_at_checked` 1.80,
  `iter::repeat_n` 1.82, `#[expect]` 1.81, `core::error` 1.81,
  `fs::exists` 1.81, `isqrt` 1.84, `get_or_insert_default` 1.83,
  `is_sorted` 1.82, `trim_ascii` 1.80, `Vec::pop_if` 1.86,
  `get_disjoint_mut` 1.86, let chains 1.88, async closures 1.85,
  `as_chunks` 1.88, `extract_if` 1.87, `NonZero<T>` 1.79, exclusive range
  patterns 1.80, `PanicHookInfo` 1.81, `unbounded_shl` 1.87,
  `iter::chain` 1.91) found none; the newest forms it found are
  `OnceLock` (1.70, `jit.rs`, which the 1.78 check reads on Linux) and
  `let`-`else` (1.65, in `check.rs`, `grammar.rs`, `hover.rs`, `jit.rs`
  and two test files).
- **No new external crate, feature or lock line; no `Cargo.toml` or
  `Cargo.lock` change; no workflow change but Task 1's comment** (three
  lines of `.github/workflows/ci.yml`, spec §4). `libc` is already
  `nova-runtime`'s, `lsp-types` already `nova-lsp`'s. If a step seems to
  need another, stop that task and ask the user.
- **No `unwrap()` outside `#[cfg(test)]` and test files;** rustdoc on
  every public item the diff adds (`nova_runtime::jit::lookup`,
  `nova_resolver::parse_std_from`, `nova_ast::item::AttrArg` and the
  rest).
- **Host builds select the whole workspace,** `--workspace`, with `--test
  NAME`, `--lib` or `--exclude CRATE` to narrow it, never `-p` (cargo
  would build and link a copy of every test executable for each `-p`
  selection, and the disk has no room for it). The one wasm32 build is
  `PGW` (Conventions), alone. The clippy commands and `cargo fmt --all`
  are written as CI writes them.
- **No new rustup target or toolchain, no npm install, no network.** Rust
  1.100.0 and 1.78.0, the wasm32 target, Node 22 and `clang-18` are
  installed, and so are Playwright 1.63.0 in `/opt/node-tools` and its
  Chromium (where `PLAYWRIGHT_BROWSERS_PATH` points), as 6.1's execution
  found them, for the playground's Chromium test, which serves the page
  to the browser locally. **Tests never touch the internet;** no step
  runs `nova login`, fetches a package or calls GitHub but the main
  session's steps.
- **Temporary names are fixed.** The tests the diff adds use these, each
  under the system's temporary directory (`TMPDIR`, Conventions), each
  removed and made afresh by the test that uses it:
  `nova-deprecated-test-build` and `nova-deprecated-test-release`
  (`run_tests.rs`), `nova-deprecated-test-wasm` (`wasm_tests.rs`),
  `nova-deprecated-test-lsp` (`lsp.rs`), `nova-deprecated-test-tags` and
  `nova-deprecated-test-hover` (`nova-lsp`'s unit tests),
  `nova-doc-outline-binding` and `nova-doc-outline-deprecated` (the
  outline's), `nova-driver-registry-dependency-deprecated`,
  `nova-driver-registry-uses-deprecated` and
  `nova-driver-registry-path-deprecated` (`registry.rs`), and
  `nova-selfhost-deprecated-root`, `nova-selfhost-deprecated-std` and
  `nova-selfhost-std-bodies-check` (`selfhost.rs`, P4's the last): every
  fixed name the diff's added lines give (a diff of the names `fresh`,
  `fresh_dir`, `std_copy` and `temp_dir().join` take, `74da3684` against
  the last commit). The new goldens run in the golden helpers' existing
  directories. `$NOVA_HOME` is the env file's, and each test that needs a
  fresh one makes its own, as before.
- **Never clean `/tmp/nova-*`:** `nova test` keeps built binaries in
  `/tmp/nova-test-bin`, and other runs' directories are there.
- **insta writes nothing in a check here.** Task 4's snapshots come in
  its tests patch, and the parser's one in Task 5's. Every run that may
  fail a snapshot (Task 4, Step 2; the mutants) sets `CI=1`, so insta
  writes no `.snap.new`; the env file unsets `CI`, `TF_BUILD` and every
  `INSTA_` variable insta 1.48.0 reads, so no other run updates one. `git
  status --short` lists only the task's files after every run.
- **`RUST_BACKTRACE` is `0` in every shell here** (Conventions), and `1`
  for Task 10, Step 2: CI's jobs export `RUST_BACKTRACE=1`, so the whole
  suite runs once with it.
- **The process limit.** Every test, mutant and suite runs under the cap of
  the Conventions.
- **Work in one tree.** Never build in another worktree, and never run two
  suites, or a suite and `SH`, at once: the tests' fixed directories are
  shared.
- **Keep `df -m /` at 6,451 MiB or more at every reading.** The suite's
  third run makes about 2.4 GB of the tests' fixed temporary directories
  under `TMPDIR`. So `cleantmp` (the env file's) removes them before each
  of `S`'s three runs and before `SH`; the disk check (Conventions) runs
  before every build and every run, and is logged again right after every
  run of `S` and every `SH`. **Before `S`'s third run it must read at
  least 8,900 MiB,** and a third run takes about 2,400 MiB (2,397 to
  2,407 in the replay), so 8,900 leaves 42 MiB over the floor after the
  worst drop seen (8,900 less 2,407 is 6,493):
  **under 9,000,** first `rm -rf "${P:?}/exec63/target-1100"` if it is
  there, then `dedup.py` (Task 0, Step 1), each between commands, never
  while one runs, then the check again; still under 8,900: stop and ask
  the main session. **Any reading under 6,451 MiB,** before or after
  anything, is a stop: `cleantmp`, the reading in the ledger, and the main
  session asks the user. `dedup.py` keeps every executable cargo names for
  this plan's commands and removes the rest in `target/debug/deps`, each
  by its literal path (in the replay it removed 11 at Task 2, 6,917 to
  7,594 MiB); never `cargo clean`.
  The Rust 1.100 clippy uses a target directory of its own,
  `$P/exec63/target-1100` (about 0.4 GB), made only at Task 10, Step 3,
  if the disk reads at least 9,000 MiB before it, and removed right after;
  the Rust 1.78 check uses one under `/dev/shm`, removed after. **The
  replay's readings:** it began with 9,637 MiB free; each third run began
  at 9,290 MiB or more and took 2,397 to 2,407 MiB; the lowest, 6,884
  MiB, came right after the last commit's third run in fact-check 1's
  fix pass, which began at 9,290; in the first replay, 6,890 right after
  Task 2's (from 9,291; then `dedup.py` and `cleantmp`: 9,995), the
  others ending between 6,940 and 7,332.
- **The plan's removals, each by a literal path or a `"${VAR:?}"` one,**
  never `/tmp/nova-*`: `cleantmp`'s `find "${TMPDIR:?}" ...` (the env
  file); `rm -rf "${P:?}/exec63/target-1100"` (the disk rule above, the
  Conventions' disk check and Task 10, Step 3);
  `rm -rf /dev/shm/nova-msrv-63` (Task 10, Step 4); `dedup.py`'s, each
  executable by its literal path (Task 0, Step 1); and `mutrun63.py`'s
  emptying of `TMPDIR` before each build and run, as `cleantmp` empties
  it, only when `TMPDIR`'s real path lies inside `$P`'s: an empty value,
  `/`, `/tmp`, `$P` itself or a path outside it is refused, nothing is
  removed and the mutant's log says so (Task 10, Step 1). Nothing else is
  removed.
- **Never use the Write or Edit tool for text that holds a backslash-u
  escape,** a backslash and `u` followed by four hex digits or by a code in
  braces: they decode the escape into the character. None of 6.3's
  patches or scripts holds one. Apply the patches with `patch_block`, from
  the committed plan.
- **No patch adds a CR, a NUL or trailing whitespace,** and none ends a
  file with a blank line, so `git apply` prints nothing (decision 27).
- **Nothing writes into the repository but the patches, `redate.sh`
  (Tasks 5, 6 and 9), the S0 halves of Tasks 5 and 6, Step 2 (applied and
  taken back by `git apply` and `git apply -R`, decision 28) and
  `mutrun63.py`,** whose mutants each edit files for the length of a run
  and restore them with `git checkout --`, the tree checked clean before
  and after each (Task 10, Step 5).
- **The records' rule** (the spec's header): every record names `main`'s
  commits only, by 8 characters; pull request numbers are allowed; no
  `proto/` or `split/` branch, no local or scratch path, no person's name
  or email, no model identifier; no record names a CI run of its own pull
  request (decision 21). The records name `4fe11d55` and `f9fba95e`; Task
  9's `recchk65.py` holds the rule.
- **Push and open the pull request on the user's word only.** Task 10,
  Step 9 stops before any push, and the main session asks the user.
  **After the push, nothing is amended or force-pushed without the user's
  word.**
- **Merge by rebase, on the user's word only,** pinned to the head (`sha`,
  the full 40 hex digits). Never enable auto-merge. Nothing is published
  and no tag is made in 6.3.
- **The main session, not a subagent, does every GitHub action and asks
  the user each question:** how to execute this plan (the step before Task
  0), the push and the pull request (Task 10, Step 9), and the merge (Step
  11). The GitHub MCP tools are retired: it pushes and fetches with git
  (`git push -u origin claude/loving-archimedes-frtf5q-63`, `git fetch
  origin main`, each retried with backoff on a network error) and does
  everything else with `gh api` REST (decision 37): GraphQL is refused, so
  `gh pr`, `gh issue` and the other porcelain fail, and none is used. A
  push, fetch or write refused by a permission or safety rule, or by the
  proxy (an HTTP 403 on a write), stops that action: the main session
  tells the user and never works around it. A helper agent that reads
  CI's logs is read-only and writes nothing to GitHub.
- **This machine is Linux.** macOS and Windows results come from CI; what
  differs there is reasoned from the code (Review Focus 6).

## Conventions

- **Scratch directory:** `$P` is the session's scratch directory, outside
  the repository, exported by the env file below: the plan's scripts read
  it from the environment.
- **The executor's directory:** `$P/exec63/`. Every script this plan
  writes, every commit's message, every output and every log goes there:
  the mutants' `mut/`, the temporary files' `tmp/`, the fresh `home/`, the
  disk checks' `logs/df.log`, CI's summaries `ci-<run>.txt` and their logs
  `ci/`. Two things are kept outside it: the ledger, `$P/ledger-63.md`,
  and the env file, `$P/env63-exec.sh`. `$P/plan63/` holds the replay's
  own scripts and evidence, which this plan cites: nothing here writes
  into it.
- **The ledger:** `$P/ledger-63.md`. Every ruling made while executing
  goes there, with its cost if wrong; so do each task's figures, and each
  of the user's words in the step before Task 0, Task 10 and Task 11, in
  their words.
- **The env file:** `$P/env63-exec.sh`, sourced at the start of every tool
  call (`source "$P/env63-exec.sh"`): each tool call is a fresh shell. Its
  text, with `P` the scratch directory's path:

  ```sh
  # Phase 6.3 execution shell setup: the plan's Conventions (root, cgroup v1), with PLAN the committed plan.
  P=/path/to/the/scratch/directory; export P; cd /path/to/the/repository
  CG=/sys/fs/cgroup/pids/nova-limit; mkdir -p "$CG" && echo 600 > "$CG/pids.max" && echo $$ > "$CG/cgroup.procs"
  grep -q nova-limit /proc/self/cgroup || { echo "NOT IN nova-limit: stop"; return 1 2>/dev/null || exit 1; }
  mkdir -p "$P/exec63/logs" "$P/exec63/tmp" "$P/exec63/home"
  export CARGO_INCREMENTAL=0 NO_COLOR=1 RUST_BACKTRACE=0 NOVA_HOME="$P/exec63/home"
  export PYTHONUTF8=1 GIT_PAGER=cat TMPDIR="$P/exec63/tmp"
  unset NOVA_RUNTIME_LIB NOVA_REQUIRE_NODE NOVA_REQUIRE_CLANG NOVA_CLANG NOVA_EMBED_RUNTIME CARGO_PROFILE_DEV_OPT_LEVEL RUSTFLAGS
  unset CI TF_BUILD INSTA_UPDATE INSTA_FORCE_UPDATE INSTA_FORCE_UPDATE_SNAPSHOTS INSTA_FORCE_PASS INSTA_REQUIRE_FULL_MATCH INSTA_OUTPUT
  unset INSTA_WORKSPACE_ROOT INSTA_PENDING_DIR INSTA_GLOB_FAIL_FAST INSTA_GLOB_FILTER INSTA_TEST_RUNNER INSTA_TEST_RUNNER_FALLBACK
  unset INSTA_SNAPSHOT_REFERENCES_FILE INSTA_WARNINGS_FILE INSTA_DIFF_TOOL INSTA_CARGO_INSTA INSTA_YAML_BLOCK_STYLE
  export PLAN=docs/superpowers/plans/2026-12-02-phase-6-3-before-the-freeze.md
  SH() { cargo test --locked --workspace --test selfhost -- "$@"; }
  S() { NOVA_REQUIRE_NODE=1 cargo test --locked --workspace --no-fail-fast "$@"; }
  PGW() { cargo build --locked -p nova-playground --profile playground --target wasm32-unknown-unknown "$@"; }
  cleantmp() { find "${TMPDIR:?}" -mindepth 1 -maxdepth 1 -exec rm -rf {} +; }
  dfchk() { { echo "$1"; df -m / | tail -1; } >> "$P/exec63/logs/df.log"; tail -n 1 "$P/exec63/logs/df.log"; }
  block() {
    awk -v name="$1" '
      $0 == "<!-- patch " name " -->" { grab = 1; next }
      grab && /^````diff$/ { inside = 1; next }
      inside && /^````$/ { exit }
      inside { print }
    ' "$PLAN" > "$P/exec63/$1.patch"
  }
  patch_block() {
    block "$1" && git apply --check "$P/exec63/$1.patch" && git apply "$P/exec63/$1.patch"
  }
  ```

  So `S` runs the whole suite without `selfhost.rs`, as the Test job runs
  it; `SH` runs `selfhost.rs`, as the Selfhost job does; `PGW` builds the
  playground for the browser as the Playground job does (`-p` for this one
  wasm32 build alone, Global Constraints); `cleantmp` removes the tests'
  fixed directories under `TMPDIR` (nothing else is kept there); `dfchk
  LABEL` is the disk check (below); and `patch_block NAME` writes a block
  of this plan to `$P/exec63/NAME.patch` and applies it with plain `git
  apply`. `TMPDIR` keeps every temporary file under `$P/exec63/`;
  `NOVA_HOME` keeps a run by hand off `~/.nova`; `PLAN` is exported, so a
  script started from the shell reads it. The `unset` lines name `CI`,
  `TF_BUILD` (insta's other sign of CI) and the seventeen `INSTA_`
  variables insta 1.48.0 reads.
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
  8,900 MiB, and under 9,000 (a third run takes about 2,400 MiB, Global
  Constraints) `rm -rf "${P:?}/exec63/target-1100"` if it is there, then
  `python3 "$P/exec63/dedup.py"` (Task 0, Step 1), then the check again;
  still under 8,900, stop and ask the main session.
- **Commits.** Each task's message is written to
  `$P/exec63/msg-63-<task>.txt` by its here-document: the subject the task
  names (spec §7's), a blank line, and these two trailer lines, exactly:

  ```
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
  ```

  Then `git add -A`; `git status --short` lists only the task's files; and
  `git commit -F "$P/exec63/msg-63-<task>.txt"`. **A task with a tests
  patch and a code patch makes one commit, after both** (decision 26):
  the split's commits are one a patch so that each can be applied and
  checked; `main`'s history keeps one green commit a task. Every commit
  of this plan ends with those two lines: the plan's own, each task's and
  the review's fixes (Task 10, Step 8). The pull request's body ends as
  Task 10, Step 9 gives it. No model ID (a `claude-…` model name) goes in
  any artifact: no commit, file, pull request, comment or ledger line
  names one.
- **Timeouts, and nothing in the background.**
  - **A tool's timeout is in milliseconds:** at least the command's stated
    time plus half again, never under 120000 (120 s) and at most 600000
    (600 s). A command whose stated time, with half again, passes 600 s is
    split into runs that each fit.
  - Run every command in the foreground: never with `&`, `nohup` or a
    tool's background mode. A block of several commands runs one command
    at a time. Long runs write their output to a log under `$P/exec63/`,
    read after.
  - If a command is killed by its timeout, or the shell or the container
    restarts, restore what it left: after a killed mutant run, `git
    checkout --` of the mutant's files (`mutants63.py` names them), after
    a killed S0 half (Tasks 5 and 6, Step 2), `git apply -R` with the same
    `--include` options; then `git status --short` must list only the
    task's applied patches' files before anything goes on, and the build
    runs again, so that no stale `nova` is left in `target/debug`.
  - **Nothing is left running.** No step starts a server or a browser
    but the playground's Chromium test (Task 10, Step 4), which starts
    both and ends them itself; the language server's tests end with their
    input. After a killed command, `ps -eo stat=,args= | grep -v '^ *Z' |
    grep -c '[t]arget/debug/nova'` prints 0 (a zombie, state `Z`, is left
    out) before anything goes on, and after the Chromium test `ps -eo
    stat=,args= | grep -v '^ *Z' | grep -c '[c]hrome'` prints 0.
- **`S` in three runs,** everywhere, as the replay ran it, each run a tool
  call of its own, holding three lines of this block: `cleantmp` and the
  disk check before the run (at least 8,900 MiB before the third, and
  `dedup.py` first under 9,000), the
  run, and the check again right after it; each step's own label in
  place of `Task 2 Step 4`, and its own prefix in place of `s2`; then the
  count:

  ```sh
  cleantmp; dfchk "Task 2 Step 4, before S's first run"
  S --lib --bins > "$P/exec63/s2-a.txt" 2>&1                       # the libraries' and binaries' tests
  dfchk "Task 2 Step 4, right after S's first run"
  cleantmp; dfchk "Task 2 Step 4, before S's second run"
  S --doc > "$P/exec63/s2-b.txt" 2>&1                              # the doc tests
  dfchk "Task 2 Step 4, right after S's second run"
  cleantmp; dfchk "Task 2 Step 4, before S's third run"
  S --test '[!s]*' --test 's[!e]*' > "$P/exec63/s2-c.txt" 2>&1     # every integration test but selfhost.rs
  dfchk "Task 2 Step 4, right after S's third run"
  cat "$P/exec63/s2-a.txt" "$P/exec63/s2-b.txt" "$P/exec63/s2-c.txt" | grep '^test result' | awk '{p += $4; f += $6; i += $8; n += 1} END {print p, f, i, n}'
  grep -c 'Running tests/selfhost.rs' "$P/exec63/s2-c.txt"          # 0
  grep '^test .* FAILED$' "$P/exec63/s2-a.txt" "$P/exec63/s2-c.txt" | sed 's/^[^:]*://'
  ```

  The last line but two prints the passed, failed and ignored tests and
  the `test result:` lines; the last, the failures: on this machine
  `net::tests::an_ipv6_connect_parks_on_its_first_poll_and_then_establishes`
  alone (it has no IPv6). A difference from an Expected is recorded in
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
  dfchk "Task 2 Step 4, before the selfhost build"
  cargo test --locked --workspace --test selfhost --no-run
  cleantmp; dfchk "Task 2 Step 4, before SH"
  SH > "$P/exec63/sh-2.txt" 2>&1
  dfchk "Task 2 Step 4, right after SH"
  grep '^test result' "$P/exec63/sh-2.txt"
  ```
- **The patches.** Each task's code is in patch blocks below, each marked
  `<!-- patch NAME -->` and fenced with four backticks. They are the split's
  commits, so apply them; do not retype them: `patch_block NAME`, which
  prints nothing. A blank line of a file's context is a line holding one
  space in a patch, as `git diff` writes it (4, 3, 13, 9, 7, 19, 5, 5, 9,
  26, 9, 9, 3, 14, 1 and 20 in the sixteen blocks, in order): expected,
  not trailing whitespace an added line holds. The non-ASCII characters
  the patches add are `§` (Tasks 2 to 6 and 9), `…` (Tasks 5, 6 and 9),
  `┌` and `─` (Task 6's tests, a diagnostic's drawing), `—` and `×` (Task
  9) and the Thai of the user's decisions (Task 9). Task 6's code block
  is applied after its one context line takes the day Task 5 gave E0107's
  row (Task 6, Step 2; decision 30). A block that does not apply means
  the tree differs from the plan's: stop, and record why in the ledger.
- **The scripts.** Every script, and every commit's message, is written by
  a here-document at column 0, each in its own fenced block, into
  `$P/exec63/`: copy each block out by script, its line range checked at
  both ends, or run it as it stands; never retype it.
- **Each task** is test first: Tasks 1 to 7 by their tests' patch, its run
  and the expected failure, then the code's patch, its run and the
  expected pass (where a test cannot fail before its code, its first
  failure is shown as decision 28 says); Task 8 by its check, failing
  before the patch and passing after; Task 9 by its records' checks.
  Tasks 1 to 7 then run their checks, each a command of its own:
  - `cargo fmt --all -- --check`, which prints nothing;
  - `cargo clippy --locked --all-targets --all-features -- -D warnings`
    and `cargo clippy --locked --all-features --test selfhost -- -D
    warnings`, as CI runs them, each ending with `Finished` and no warning;
  - `./target/debug/nova fmt --check std examples selfhost`, as the
    Selfhost job's step does, which prints nothing and exits 0.

  The clippy commands on CI's stable, Rust 1.100, run once, at the last
  commit (Task 10, Step 3; decision 33). A difference from an `Expected:`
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
    time (`main`'s run after #156 took about 11 min from start to end,
    and #156's own about 9), reads the run when it fires, and arms
    another if its `status` is not `completed`; or the user says when it
    is done. It never waits with a foreground `sleep`.
  - **Finding the runs and their jobs.** `gh api
    'repos/{owner}/{repo}/actions/workflows/ci.yml/runs?branch=claude/loving-archimedes-frtf5q-63&event=pull_request'`
    (for `main` after the merge, `branch=main&event=push`) lists the runs;
    the one whose `head_sha` is the head's full 40 hex digits (`git
    rev-parse HEAD`, or `main`'s merged head) is CI's, the newest if
    there are more. `gh api 'repos/{owner}/{repo}/actions/runs/<run>/jobs?per_page=100'`
    gives its jobs, each with its id, name and conclusion (one page holds
    the 20); `gh api repos/{owner}/{repo}/actions/runs/<run>` its `status`
    and `conclusion`; `gh api 'repos/{owner}/{repo}/commits/<sha>/check-runs?per_page=100'`
    the head's checks. `gh api 'repos/{owner}/{repo}/actions/runs?head_sha=<sha>'`
    lists every workflow's runs for the head: no Release run among them
    (decision 35).
  - **Reading the logs.** The main session does not pull whole job logs
    into its own context. A read-only helper agent, given the run's id
    and its jobs' ids, fetches each job log a check needs with `gh api
    repos/{owner}/{repo}/actions/jobs/<job>/logs`, into
    `$P/exec63/ci/<job>.log` (whole: #156's longest, 5,116 lines, came
    back whole this way), and writes a summary, `$P/exec63/ci-<run>.txt`:
    each log's length; each job's conclusion; the `test result:` counts
    summed for each Test job's main `cargo test` step and, apart, its
    advisory `--ignored` step's; the Selfhost job's passed counts and
    `finished in` lines; the bootstrap's lines; the Playground job's
    printed figures; the MSRV job's steps; and the step lines Task 10,
    Step 10's Expected names. It writes nothing to GitHub. A check that
    reads a log is made against that summary.
  - **Writes.** The pull request is opened with `gh api -X POST
    repos/{owner}/{repo}/pulls` (`-f title=... -f head=... -f base=main -F
    body=@<file>`), its body re-sent with `gh api -X PATCH
    repos/{owner}/{repo}/pulls/<n> -F body=@<file>`; its review threads
    and draft state are under `repos/{owner}/{repo}/pulls/<n>/ccr/`
    (`review_threads`, `ready_for_review`, `convert_to_draft`); the merge
    is `gh api -X PUT repos/{owner}/{repo}/pulls/<n>/merge -f
    merge_method=rebase -f sha=<the head's 40 hex digits>` (Task 10, Step
    11). A write the proxy refuses (HTTP 403, "Write access to this GitHub
    API path is not permitted through this proxy") is a denial: the main
    session tells the user and does not retry it another way.

## Review Focus

The inputs most likely to bite, most likely first. Each has its check in
the task that owns it:

1. **S0 and N drifting apart** (the plan's risk 6, spec §9 risk 1): the
   parser, resolver and checker change in both. → the differential's new
   cases (23 in Task 5, 12 in Task 6) and the name fuzzer's E0107; the S0
   halves of Tasks 5 and 6, Step 2, which show the differential failing
   when S0 alone changes; mutants A1, A2, A4, D3, D4, D6; the review
   reads each N port against its S0 site.
2. **The impls fix changing what a program sees** (spec §3.3): the filter
   must hide a program's impls from std's bodies and nothing else. → Task
   3's guard and `std_bodies_keep_their_impls`, N's
   `std_bodies_see_stds_impls_alone`, P4's check; the base comparisons
   (every golden and example the same); mutants F1 to F15, with the five
   P5 accepted as equivalent (decision 20).
3. **E0106 warning where it must not** (D4): in std, in the item's own
   module, at an import, twice for one use, in a registry dependency. →
   Task 6's checker unit tests, `deprecated/`, the registry tests and N's
   std test; mutants D1 to D7.
4. **Float `%`'s semantics** (D11, spec §3.4): C's `fmod` on every backend,
   NaN, signed zero and infinities. → `float_remainder` under `run`,
   `build`, `--release` and `--target wasm`; mutants R1 to R5; the base
   comparisons (WebAssembly output byte for byte the same without a float
   `%`).
5. **Issue #3's lookup** (D12, spec §3.5): `dlopen` once, the process first,
   E0902 unchanged for a name nothing holds. → Task 1's unit tests,
   `extern_libm` and `extern_ffi_run`; mutants J1 and J2.
6. **What differs by system:** the JIT's lookup is Linux's alone; macOS
   and Windows find libm's functions in the C runtime. → this pull
   request's CI, the first run of 6.3 on macOS and Windows (Task 10, Step
   10); a failure there goes to the user.
7. **The records** (spec §8, rulings (a) and (b)): `main`'s commits only,
   citations that resolve, each own date the commit's, the amendment's day
   the plan's commit's, no CI run named. → Task 9's `cites65.py`,
   `recchk65.py` and `redate.sh --check records`; Tasks 5 and 6's
   `redate.sh --check`; the review.
8. **CI green with the Expected counts,** each system's own (decision 35),
   Selfhost under its lines, which are this plan's budgets and not CI's
   (the job stays green past one): → Task 10, Step 10; a time over a line
   goes to the user with the figures and 6.2's choice offered first
   (decision 35), and nothing changes in CI without their word.
9. **The user's parts and the merge, each on the user's word:** how to
   execute, the push and the pull request, the merge (which closes issue
   #3). → the step before Task 0; Task 10, Steps 9 to 11; Task 11.

## Decisions

The user's first (1 to 20), quoted as given: each option's name in Thai
ends "(แนะนำ)", "recommended"; the text after it says what was chosen. Then
the main session's rulings on the prototype and its records (21 to 25),
then the plan's (26 to 40), each departure from the spec marked
**(differs)**.

1. **D1** (2026-12-01, after "เริ่ม 6.3 ได้เลย"), "@deprecated("note") บังคับ 1 string (แนะนำ)": exactly one
   string argument, never interpolated, in both parsers and ASTs; a
   departure from ADR 0008's identifier-only arguments, recorded in ADR
   0065 (Task 5).
2. **D2,** "top-level + method (แนะนำ)": a public top-level function, record, sum type,
   trait or const, and inherent and trait methods; attributes open inside
   impl and trait bodies in both parsers (Task 5).
3. **D3,** "error ใหม่ E0107 (แนะนำ)": E0107, the resolvers' error for a misplaced or
   malformed `@deprecated` (a target that cannot take it, a private item,
   twice, no note or another argument); the name fuzzer's
   `@deprecated(soon)` now gives E0107 (Task 5).
4. **D4,** "E0106, ทุกจุดใช้นอก module (แนะนำ)": E0106, the type checkers' warning at each use
   outside the item's module; never from std's own code; never at an
   import (Task 6).
5. **D5,** "tag DEPRECATED + note ใน hover (แนะนำ)": the language server tags E0106 `DEPRECATED`, and
   its hover shows the note; `lsp-types` 0.97.0 as it is (Task 7).
6. **D6,** "หน้า doc มี "Deprecated: note", outline นำหน้าด้วย @deprecated (แนะนำ)": the page says "Deprecated: note"; the outline's
   line is prefixed `@deprecated `, without the note, so a reworded note
   changes no snapshot (Task 7; mutant O5).
7. **D7,** "ไม่ deprecate อะไร (แนะนำ)": std deprecates nothing; the tests use packages
   of their own (Tasks 6 and 7).
8. **D8,** "binding + method (+67 บรรทัด) (แนะนำ)": a trait impl's associated-type bindings and
   methods under its line in the outline, 67 lines more in 8 snapshots
   (Task 4).
9. **D9,** "ต่อท้าย " { ... }" (แนะนำ)": a provided method's outline line ends ` { ... }`
   (Task 4).
10. **D10,** "กรอง lookup ใน body ของ std + ลบ fallback (แนะนำ)": while a std body is checked, impl lookups skip
    the program's impls, in S0 and N; the fallback and its trigger go;
    `CHANGELOG.md`'s "Fixed" (Task 3).
11. **D11,** "แก้ทั้งสาม backend (แนะนำ)": `frem` in both `.ll` emitters, C's `fmod` from
    Cranelift, a host import on WebAssembly; a new golden run three ways
    (Task 2).
12. **D12,** "dlopen libm.so.6 บน Linux (แนะนำ)": the JIT's lookup opens `libm.so.6` on Linux,
    in `nova-runtime`; `extern_ffi_run`'s Linux `ignore` goes; the pull
    request says "Fixes #3" (Task 1).
13. **D13,** "PR เดียวตามแผน (แนะนำ)": one spec, prototype, plan and pull request,
    its tasks consecutive commits.
14. **D14,** "แก้ให้ตรงของจริง (แนะนำ)": the bullet loses "(which arrives before
    `1.0.0`)" and names `@deprecated("...")` and E0106, as the spec's
    §3.1.10 gives it, approved with the spec (Task 8).
15. **The spec,** "อนุมัติตามร่าง (แนะนำ)": approved as drafted (`74da3684`), with
    the recommendations it made itself.
16. **P1** (2026-12-02), "เก็บตามที่ทำ + บันทึกใน ADR (แนะนำ)" ("keep what was built, and record
    it in the ADR", recommended): a program's own `extern "C" fn fmod` of
    another signature beside a float `%` is refused on Cranelift with
    words naming the clash, under the driver's "internal codegen error"
    prefix, as a float `%` was before; ADR 0065 records it as a known
    limit (amendment item 1; Task 2, mutant R5).
17. **P2,** "PR เดียวต่อไป (แนะนำ)" ("one pull request still", recommended): D13
    stands, though code and tests are 3,813 lines added against §7's 1,500
    to 2,900 (about 3,700 after the prototype's part 2, when the user was
    asked; amendment items 2 and 12).
18. **P3,** "แก้ใน PR นี้ด้วย (แนะนำ)" ("fix it in this pull request too",
    recommended): the attribute's two parse errors say "in" once, in both
    parsers (amendment item 3; Task 5, mutant A4).
19. **P4,** "เพิ่ม probe เทียบ check (แนะนำ)" ("add a probe that compares check",
    recommended): `n_checks_stds_bodies_beside_a_programs_impls_as_s0_does`
    in `selfhost.rs`, N's full check of each `std_bodies_*` case against
    S0's (amendment item 4; Task 3).
20. **P5,** "เก็บตัวกรอง + บันทึก ADR (แนะนำ)" ("keep the filters, and record it in the ADR",
    recommended): five of the filter's mutants are equivalent (no command
    observes them with std as shipped); the filter stays at all seven of
    S0's sites and six of N's; ADR 0065 §12 records the five with the
    reason (amendment item 5; decision 36).
21. **The main session's ruling (a), of 2026-12-02, no pending CI
    section:** as 6.2's ruling (a), the records name no CI run of their
    own pull request; ADR 0065 §13 keeps what this pull request's CI runs
    first (macOS and Windows; `extern_ffi_run` in the Test job's main step
    on ubuntu-24.04; the Selfhost job's lines with the new cases and P4's
    check) and says its figures are the pull request's, not the record's
    (`c1db6699`). `recchk65.py` fails on "(pending)", "pending)", "filled
    at execution" or `<CI_RUN>` in a record (Task 9).
22. **The main session's ruling (b), of 2026-12-02, the records' own
    dates:** ADR 0065's Status, each dated note and the catalog's rows for
    E0106 and E0107 carry the day of the commit that writes them, set and
    checked by `redate.sh` in each task that commits one (Tasks 5, 6 and
    9; decision 30); the history dates stay (D1 to D14 and the approval,
    2026-12-01; P1 to P5, 2026-12-02; issue #3's opening). The prototype's
    rows said "added 2026-12-01" (`6656b5a6`). The amendment, which this
    plan's commit writes, takes that commit's day, and ADR 0065's two
    mentions of it follow (decision 29).
23. **The main session's ruling (c), of 2026-12-02:** the amendment's
    "with the plan" names this plan's path, and so do ADR 0065's Status
    and References (`8077e0f2`).
24. **The main session's ruling (d), of 2026-12-02, folding:** the `fmod`
    corner (`03a1be7f`) is in Task 2, float `%`; P3's words (`03825ce2`)
    in Task 5, the attribute; P4's check (`92f8fcf8`) in Task 3, the impls
    fix. P4's check compares N with S0, and both share the bug before the
    fix, so it passes at Task 3's tests: Task 3, Step 2 says so, and the
    mutants show its red (F8 to F11 and F15, decision 28).
25. **The main session's ruling (e), of 2026-12-03, `extern_libm`'s
    input** (after fact-check 1, which left Windows' `cbrt(8.0)`
    unverified): `tests/runtime/extern_libm.nova` prints `cbrt(0.0)`, its
    `.stdout` `cbrt(0.0) = 0`, the six functions kept. C's Annex F fixes
    `cbrt(+0)` as +0, as it fixes `sin(+0)`, `exp(0)` and `log(1)`, so
    every system's libm prints alike, which the spec's §3.5 asks for;
    `cbrt(27.0)` is 3.0000000000000004 on glibc 2.39, and no standard
    makes `cbrt(8.0)` exact (Windows' C runtime is unseen here). In
    `975b9c2f`, forward on the prototype: the golden's two files, which
    Task 1's tests patch carries, and ADR 0065 §9 and §10 (amendment items
    13 and 16). With it, as fact-check 1's other fixes asked, ADR 0065's
    and the Phase 6 plan's note's figures became the last commit's
    (`eb0fff10`: the plan's 38 mutants with D7's row, the 224 WebAssembly
    programs, the size; a figure of a part of the prototype says so).
26. **The cut as tasks** **(differs)** from §7's order: §7's items 3 to 10
    are Tasks 1 to 8, in §7's order; item 12, ADR 0065 and the notes, is
    Task 9, before the verification and the review, and item 11, the
    review's fixes, comes after them (Task 10, Step 8), as 6.2's plan had
    it: the review then reads the records with the code, and a fix that
    changes what a record says brings the record up to date in the same
    commit. Each task is one commit, its subject §7's; a task with a tests
    patch and a code patch commits once, after both (Conventions), so each
    of `main`'s commits passes the suite. Items 1 and 2 are the spec's
    commit and this plan's.
27. **The split:** of the fixed prototype's tree (`eb0fff10`) against
    `74da3684`, not a replay of the prototype's history; each task a tests
    patch and a code patch (Tasks 8 and 9 a patch each), cut by file and
    by hunk: a tests patch holds every test file whole (`tests/`, the
    differential's cases and N's `*_tests.nova`, the goldens and the
    snapshots) and each hunk of a source file inside, or opening, its
    `#[cfg(test)]` module; the code patch the rest. Two hunks moved by
    hand: `jit.rs` comes in Task 1's tests patch as its doc and its tests
    (the module's declaration with it), its code in the code patch; and
    the checker's empty `deprecated` table initialiser in Task 6's code
    patch. `extern_libm`'s two files take the fixed tip's text from Task 1
    on (ruling (e)), so Tasks 2 to 8's trees differ from the first split's
    by those two files alone (their Expected figures are the first
    replay's), and Task 9's by them and the records. Every patch applies
    with plain `git apply` and prints nothing; the last tree is
    `eb0fff10`'s.
28. **How each first failure is shown.** A tests patch's new unit tests do
    not compile before their code: `cargo test --no-run` stops at the first
    crate that fails (`--keep-going` does not exist for `cargo test`), so
    each Step 2 then runs the other crates with `--exclude CRATE`. The
    goldens, the differential's tests and N's own tests fail at run time.
    Where a test cannot fail first, its red is shown another way:
    - **the differential's new cases** (Tasks 5 and 6) pass at the tests
      patch, both compilers refusing alike; so Step 2 applies S0's half of
      the code patch alone (`git apply --include`), sees the differential
      fail, and takes it back (`git apply -R`);
    - **Task 3's guard** (`std_checked_once_dumps_what_std_checked_for_each_program_dumps`)
      passes at the tests patch, since the fallback still sends std's
      probes to the full check: mutants F1 to F4 and F14 show its red;
    - **P4's check** passes at the tests patch (ruling (d)): F8 to F11
      and F15;
    - **the registry's hiding test**
      (`a_dependencys_own_deprecated_use_is_neither_shown_nor_counted`)
      passes at Task 6's tests patch, nothing warning yet: mutant D7, a
      dependency's warnings shown, shows its red;
    - **`deprecated_build_release`** passes without `clang` (it says so):
      Task 6, Step 2 runs it under `NOVA_REQUIRE_CLANG=1`, where it fails;
    - **Task 8's bullet** has no test: `stab63.py` fails before the patch
      and passes after.
29. **This plan's commit and the amendment's day:** this file, at the path
    `PLAN` names (its name carries 2026-12-02, the day the split began: a
    name, not a date. The split began on 2026-12-02, with its first cut,
    its patches and most of its first replay; the plan's text was written
    on 2026-12-03; after fact-check 1 the split was made again, the
    commits this plan names, and its scripts finished, on 2026-12-03;
    fact-check 1, fact-check 2 and their fixes are of 2026-12-03, as the
    commits' and the scratch files' times and the notes show), and the
    spec's dated amendment appended to the spec, in one commit, `Plan
    Phase 6.3: before the freeze, and the spec's dated amendment`, §7's
    item 2, made by the main session (the step before Task 0). The
    amendment's heading carries that commit's UTC day, as ruling (b) has
    each record's own date: the main session sets it in the step before
    Task 0. ADR 0065 cites it twice ("its dated amendment of DAY"):
    `redate.sh records` reads the day from the spec's one `## Amendment
    (DAY)` heading and writes and checks those two places with it (Task
    9). The branch is `74da3684` and that commit.
30. **The records' days** (ruling (b)): `redate.sh` (Task 5, Step 1) has
    three sets, each run in its task with the commit's UTC day: `e0107`
    (Task 5) and `e0106` (Task 6), the catalog's row, and `records` (Task
    9), sixteen places: ADR 0065's Status, the plan's 6.3 note, the twelve
    notes in the master spec, `nova-spec/11-PARSER.md`, `12-TYPESYSTEM.md`,
    `14-CODEGEN.md` and ADRs 0008, 0056 (two), 0058 (two), 0061 and 0064
    (two), and ADR 0065's two mentions of the amendment's day. **Each place
    is found by its words, never by its date:** the row by `| E0106 |` and
    "(added DAY, Phase 6.3) |", the Status by "Accepted (DAY). Branch
    `claude/loving-archimedes-frtf5q-63`", each note by "**Amended DAY
    (branch `claude/...`, ADR" (the plan's by "(6.3, branch"), the
    amendment's by "dated amendment of DAY,"; each history date by its own
    words ("approved on DAY as drafted", "The user's decisions of DAY,
    after", "The user's rulings of DAY on the prototype's second part" and
    "third part", "Issue #3, open since DAY:", "rulings of DAY, the
    refusal"), each with its fixed day. A date in an added line that is
    neither fails, and so does a removed line that holds one. So on the
    split's day, 2026-12-02, when P1 to P5's day and the records' own are
    the same string, the words still tell them apart. **Task 6's code
    block holds E0107's row as a context line,** as the split dated it,
    2026-12-02: on another day it would not apply, so Task 6 sets that one
    line to the day Task 5 gave the row before applying it (Task 6, Steps
    2 and 3). **The rehearsal** (a detached tree on `74da3684`, removed
    after: the amendment dated 2026-12-03, each task's blocks applied and
    committed that day, the rows and the records dated by `redate.sh`)
    found that line, and with it every block applied; then
    `redate.sh records 2026-12-03` wrote the sixteen places, each history
    date as written, and `--check` passed, before and after the commit;
    `--check records 2026-12-02` failed on the fourteen own places, not on
    the amendment's two; writing 2026-12-02 changed fourteen lines in
    eleven files, the amendment's two kept from the heading, and writing
    2026-12-03 again restored the tree; with the heading dated
    2026-12-02, the check failed on the amendment's two places alone;
    with no dated heading, on the heading and those two.
31. **The catalog's rows with their code** **(differs)** from §8, which
    lists the two rows among the records: E0107's row comes with Task 5,
    which emits E0107, and E0106's with Task 6, as earlier phases added
    each row with its code; each is dated by `redate.sh` in its task.
32. **Which tasks run the suite:** Tasks 1 to 7 run `S` and `SH`. Task 8
    changes `docs/stability.md` and Task 9 the records, files no build or
    test reads (no test or build script names them), so the suite does
    not run for them: Task 7's figures hold for Task 8's tree and Task 10's
    run is Task 9's.
33. **Rust 1.100's clippy once,** at the last commit (Task 10, Step 3), if
    the disk reads at least 9,000 MiB before it, its target directory
    removed after; the local stable's clippy at every code task. Every
    task's code is in the last commit, and the replay found both commands
    clean there on 1.100.0 (56.20 and 2.00 s at the last commit after
    fact-check 1's fixes, Task 10, Step 3's figures; 33.90 and 1.72 s in
    the first replay).
34. **The disk** (Global Constraints): the floors of 6.2's plan, kept,
    with `dedup.py` first whenever `S`'s third run would start under 9,000
    MiB, and at least 8,900 needed before it (a third run takes about
    2,400 MiB, 2,407 at worst in the replay, so 8,900 leaves 42 MiB over
    the floor); the replay's lowest reading 6,884 MiB, right after
    the last commit's third run in fact-check 1's fix pass, which began at
    9,290 (6,890 after Task 2's, in the first replay).
35. **CI's Expected for the pull request,** from #156's run (`main`'s at
    `fcab9506` plus 6.2) and `main`'s after it, and the replay's counts:
    20 jobs, all green. **Test:** 43 tests added (42 `#[test]` functions
    and `gate::float_remainder`, a case of the WebAssembly gate's macro)
    and one removed (WebAssembly's `float_remainder_is_refused`,
    `crates/nova-codegen-wasm/src/lib.rs:2072` at `74da3684`), counted by
    script per file, `74da3684` against the last commit; the two JIT tests
    are Linux's alone (`nova_runtime::jit` is `#[cfg(target_os =
    "linux")]`), and `extern_ffi_run`, ignored on Linux before, runs there
    now; no other new test has a `cfg` or an `ignore`. So `2904/0/9` on
    Linux (#156's `2861/0/10`, 41 + 2 added, 1 removed, 1 no longer
    ignored), `2901/0/9` on macOS (`2861/0/9`, 41 added, 1 removed) and
    `2878/0/9` on Windows (`2838/0/9`, the same), 116 `test result:` lines
    each (no new test target). The advisory `--ignored` step runs one test
    fewer on Linux, nine, without `extern_ffi_run`, which failed there on
    #156; macOS's three GC tests may fail there as on #156 and `main`
    (advisory). **Selfhost:** two tests added, neither with a `cfg`: 73,
    71 and 67 passed, 3 ignored, on Linux, macOS and Windows, under 6.2's
    lines of 80, 100 and 110 s; scaled by the local `selfhost.rs` time
    (208.63 s at `f9fba95e`; at the last commit 187.62 and 188.72 s in the
    replay, 195.99 s in the prototype: 0.90 to 0.94 of it), about 51 to 55
    s, 78 to 81 s (from `main`'s 86.21 s; #156's 133.71 s was the
    runner's, as ruled then) and 72 to 80 s. **The lines are this plan's
    budgets, not CI's:** the Selfhost job does not enforce them and stays
    green past one. A time past its line goes to the user with the figures
    (the pull request's three, `main`'s last, the local `SH`) and a
    question, 6.2's choice offered first: accept it, record it in the
    ledger, and look again at `main`'s run (6.2's user chose
    "ยอมรับ + บันทึก ดูอีกทีบน main (แนะนำ)", "accept, record, and look again on `main`",
    recommended); then the alternatives (look into the time before the
    merge, or change a line by the user's word). Nothing changes in CI
    without the user's word (Task 10, Steps 10 and 11; Task 11, Step 1).
    **The bootstrap:** S1 == S2 == S3, each a size recorded, not expected
    (9,544,304 bytes on #156; N's `.ll` 12,760,111 there, 13,023,224 here
    at the last commit). **Playground:** about 2,134,000 bytes raw,
    1,956,000 optimised and 666,500 gzipped (#156's sizes grown as
    `PGW`'s, decision 39), under the 5,000,000-byte limit; under Node, 42
    kinds, 15 at 128, all P0002 at 129; in Chromium, hello world's first
    compile under 2,000 ms, `84 cases, no throw`, 101 Runs, as on #156 and
    in this replay (Task 10, Step 4, which runs both tests locally).
    **MSRV:** both checks with no warning; the `rust-cache` post step's
    error under cargo 1.78 recorded, not a failure, if it appears (it did
    not on #156 or `main`'s run). **No Release run:** `release.yml`'s
    pull-request paths name none of the diff's files (its one workflow
    file is `ci.yml`).
36. **The mutants** (Task 10, Step 5): 38, each an edit of one or two
    files run one at a time by `mutrun63.py` at the last commit, each
    rebuilt after applying and after restoring, each running only its
    tests: spec §5's list, 35 (33 to be caught, O5 that must pass and J2
    that may), as the prototype's part 3 ran it, with the two part 3 added
    (R5, the corner's refusal removed; A4, P3's words reverted in S0), 37,
    and one this plan adds, D7, the registry's hiding test's red (decision
    28): 38. P4's two N mutants (F10, F11) are among §5's 33. **Where they
    ran:** all 38 at the first split's last commit; then all 38 at the
    last commit, `e87c55fa`, on 2026-12-03, so that every result and time
    here comes from one tree, as ADR 0065 §12 has them ("each a throwaway
    edit run at the tip"): 32 in fact-check 1's fix pass (every one whose
    expected set holds a test that may read `tests/runtime/`, by
    `goldmut63.py`'s listing, and J2, whose run reads `extern_libm`) and
    the other six in fact-check 2's: F5, F6 and F7, whose run, `S --lib
    --bins` unfiltered, holds the guard that reads every golden, and F12
    and F13, whose `SH` run holds the HIR differential over the corpus,
    each run reading `extern_libm` too, and O5. F5 203 s, F6 202 s, F7 205
    s, F12 98 s and F13 87 s, each passing, equivalent; O5 27 s, passing,
    as it must. No mutant edits a record, a doc or a file the fixes
    changed. 31 are caught, each by exactly its expected tests; F5, F6,
    F7, F12 and F13 pass, equivalent, as the user accepted (P5: no command
    observes them with std as shipped, since a std body has no error,
    fixes never edit std, and the language server answers in a std file
    with std alone); O5 passes as it must (a reworded note leaves the
    outline as it was); J2 passes, as it may (libm searched first finds
    the same addresses). P4's check fails under F8, F9 and F15 too, beside
    F10 and F11, which the replay found and the expected sets hold. **What
    no test holds,** checked against every untested path the spec (§6, §9)
    and ADR 0065 (§8 to §10) name: the JIT's lookup on macOS and Windows
    (none there; CI's run is their first); `jit.rs`'s failed-open path,
    `libm()` returning 0 on musl or with no `libm.so.6`, which only a
    throwaway build showed (ADR 0065 §9; spec §9 risk 3); `nova build`'s
    last bit against `nova run`'s for a function not correctly rounded,
    which only a run by hand showed (`cbrt(27.0)`, ADR 0065 §10), and
    which `extern_libm`'s inputs avoid (ruling (e)); `--release` beside a
    program's own `fmod` of another signature, which builds, its call
    taking the wrong ABI as before 6.3 (ADR 0065 §8, P1); a program
    outside the repository that relied on std's bodies seeing its impls
    (spec §9 risk 5); the playground's optimised size (CI's); a
    deprecation of std's own (D7: none yet); the five equivalent sites;
    and Windows' JIT without C functions its CRT defines inline, such as
    `time` (spec §9 risk 9, not 6.3's).
37. **GitHub through `gh api` REST** (Global Constraints, Conventions):
    the MCP tools are retired, GraphQL is refused, so `gh pr` and `gh
    issue` fail; the main session pushes and fetches with git and does
    the rest with `gh api`, `{owner}` and `{repo}` filled from `origin`.
    The server rewrites a pull request body's last lines: the body is sent
    once as Task 10, Step 9 gives it, re-sent once if its end changed,
    read back, and the user told; no loop.
38. **The pull request:** its title §7's, "Phase 6.3: before the freeze
    (`@deprecated`, the two kept bugs and issue #3)"; its body the
    repository's template's headings, ticking only what has run, saying
    "Fixes #3" so that the merge closes issue #3 (Task 10, Step 11 tells
    the user), with no local path, person or model ID.
39. **The base comparisons and the playground** were the replay's (the
    header): they need the base's binary, which the execution does not
    build. Task 10, Step 4 measures `PGW` at the last commit, its raw and
    `gzip -9` sizes against the replay's, and runs the playground's two
    tests on the page `build.mjs` makes from it without `--wasm-opt`, as
    6.1's plan ran them: `tests/playground/node.mjs` under Node and
    `tests/browser/playground.mjs` in the installed Playwright's Chromium
    (`/opt/node-tools`), neither installing anything or reaching the
    network (the page is served locally to the browser alone).
40. **The execution's places:** the branch
    `claude/loving-archimedes-frtf5q-63` (`74da3684` and this plan's
    commit); the executor's directory `$P/exec63/`; the ledger
    `$P/ledger-63.md`; the env file `$P/env63-exec.sh`.

### Before Task 0: the plan's commit and the user's answer (the main session's step)

The main session does this itself, before any task runs; it is no
subagent's step.

- [ ] **Step 1: This plan's commit** (decision 29), on
  `claude/loving-archimedes-frtf5q-63` at `74da3684`, `git status --short`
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
  git checkout claude/loving-archimedes-frtf5q-63
  git rev-parse --short=8 HEAD; git log --oneline -1
  ```

  Expected: nothing; the checkout; `74da3684` and `74da3684 docs: the
  Phase 6.3 spec is approved`. Another head, or a tree that is not
  clean: stop, and nothing is committed. Then the message:

```sh
mkdir -p "$P/exec63"
cat > "$P/exec63/msg-63-plan.txt" <<'EOF'
Plan Phase 6.3: before the freeze, and the spec's dated amendment

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  Then, each a command of its own (the plan's and the amendment's drafts
  are the main session's, in `$P/plan63/`):

  ```sh
  mkdir -p docs/superpowers/plans; cp "$P/plan63/plan-draft.md" docs/superpowers/plans/2026-12-02-phase-6-3-before-the-freeze.md
  sed -n '1p' "$P/plan63/spec-amendment.md"
  { printf '\n'; sed "1s/^## Amendment ([0-9-]*)$/## Amendment ($(date -u +%F))/" "$P/plan63/spec-amendment.md"; } >> docs/superpowers/specs/2026-12-01-phase-6-3-before-the-freeze-design.md
  grep -c "^## Amendment ($(date -u +%F))$" docs/superpowers/specs/2026-12-01-phase-6-3-before-the-freeze-design.md
  git add docs/superpowers; git status --short
  git commit -F "$P/exec63/msg-63-plan.txt"
  TZ=UTC git log -1 --date=format-local:%Y-%m-%d --format=%ad; sed -n 's/^## Amendment (\([0-9-]*\))$/\1/p' docs/superpowers/specs/2026-12-01-phase-6-3-before-the-freeze-design.md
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

**Files:** none in the repository. `$P/env63-exec.sh`, `$P/exec63/`,
`$P/ledger-63.md`.

- [ ] **Step 1: The env file, and the disk's script.** Write
  `$P/env63-exec.sh` with the Conventions' text, `P` and the repository's
  path filled in; `bash -n` it; then, in every tool call from here on,
  `source "$P/env63-exec.sh"` first. It prints nothing; `grep nova-limit
  /proc/self/cgroup` prints `N:pids:/nova-limit`. Then `dedup.py`, which
  the disk check calls for when `S`'s third run would start under 9,000
  MiB; still under 8,900 after it, the run does not start: stop and ask
  the main session (Global Constraints):

```sh
cat > "$P/exec63/dedup.py" <<'NOVA_63_EOF'
#!/usr/bin/env python3
"""dedup.py [--dry-run]: the disk's script (Global Constraints), 6.2's
final one with 6.3's selections, run from the repository's root after the
build (Conventions), between commands, never while one runs. It asks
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
$EXEC/logs/dedup.log ($EXEC is $P/exec63 unless set); it prints how many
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
EXEC = os.environ.get("EXEC", f"{P}/exec63")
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
NOVA_63_EOF
```

- [ ] **Step 2: The branch and the disk.** `git log --oneline -2` shows this
  plan's commit on `74da3684`; `git status --short` prints nothing; `rustup
  toolchain list` lists `1.78.0` and `1.100.0`; `node -v` is v22 (the
  replay's v22.23.4); `clang-18 --version` is 18 (the replay's 18.1.3);
  `ls -d /opt/node-tools/node_modules/playwright` prints it (Playwright
  1.63.0, for Task 10, Step 4's Chromium test); `echo
  "PLAYWRIGHT_BROWSERS_PATH=${PLAYWRIGHT_BROWSERS_PATH:-unset}"; ls -d
  "${PLAYWRIGHT_BROWSERS_PATH:-/opt/pw-browsers}"/chromium*-[0-9]*`
  prints where Playwright's browsers are and its Chromium there (the
  replay's: inherited from the session as `/opt/pw-browsers`, with
  `chromium-1243` and `chromium_headless_shell-1243`), each recorded in
  the ledger (Step 5); with none there, Task 10, Step 4's Chromium test
  does not run here and CI alone runs it. The disk check, the log's
  first line: `dfchk "Task 0 Step 2, the
  start"`. Expected: at least 6,451 MiB (the replay began with 9,637).
- [ ] **Step 3: The build.** Each a command of its own:

  ```sh
  dfchk "Task 0 Step 3, before the baseline's build"
  cargo build --locked --workspace
  cargo test --locked --workspace --no-run
  dfchk "Task 0 Step 3, after the build"
  ```

  Expected: each build `Finished`; each reading at least 6,451 MiB.
- [ ] **Step 4: The suite at the base.** `S` in three runs (prefix `s0`),
  then `SH > "$P/exec63/sh-0.txt" 2>&1` with its build, each as the
  Conventions' block writes it, with this step's labels. Expected, as the
  replay ran it: `1310 1 8` (144 s), `2 0 0` (2 s) and `1548 0 2` (210
  s): `2860 1 10 116`, the IPv6 test the one failure; `SH`: `71 passed; 0
  failed; 3 ignored`, `finished in` about 211 s (210.93 s; the prototype's
  run at `f9fba95e`, 208.63 s); the lowest reading 7,261 MiB, right after
  the third run. Then `cleantmp`.
- [ ] **Step 5: The ledger.** Start `$P/ledger-63.md` with the date, the
  branch's head, the toolchains (`rustc -V` of stable, 1.100.0 and 1.78.0),
  `node -v`, `clang-18 --version`'s first line, Playwright's browsers'
  directory and its Chromium (Step 2), the CPUs (`nproc`; the replay's
  4), the disk, Steps 3 and 4's figures, and the execution style
  the user chose.

### Task 1: The JIT finds libm on Linux (issue #3)

**Files:** create `crates/nova-runtime/src/jit.rs`,
`tests/runtime/extern_libm.nova` and `.stdout`; modify
`crates/nova-runtime/src/lib.rs`, `crates/nova-codegen-cranelift/src/lib.rs`,
`.github/workflows/ci.yml` (a comment), `crates/nova-cli/tests/run_tests.rs`,
`selfhost.rs`, `wasm_tests.rs` and `crates/nova-driver/tests/index_complete.rs`
(the new golden's place in their lists).

- [ ] **Step 1: The message.**

```sh
cat > "$P/exec63/msg-63-t1.txt" <<'EOF'
nova-runtime, nova-codegen-cranelift: the JIT finds libm on Linux (fixes #3)

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

- [ ] **Step 2: The tests, and their failure.** `patch_block t1-tests`
  (the block below), then, each a command of its own:

  ```sh
  dfchk "Task 1 Step 2, before the build"
  cargo build --locked --workspace
  cargo test --locked --workspace --no-run > "$P/exec63/t1-fail.txt" 2>&1; echo "exit $?"
  grep -E '^error(\[E[0-9]+\])?:' "$P/exec63/t1-fail.txt" | sort | uniq -c
  cleantmp; dfchk "Task 1 Step 2, before the run"
  S --test run_tests -- extern_ > "$P/exec63/t1-run.txt" 2>&1; echo "exit $?"
  grep '^test result' "$P/exec63/t1-run.txt"; grep '^test .* FAILED$' "$P/exec63/t1-run.txt"
  grep -o 'cannot resolve external symbol `[a-z]*` at run time' "$P/exec63/t1-run.txt" | sort | uniq -c
  S --test index_complete > "$P/exec63/t1-index.txt" 2>&1; echo "exit $?"
  ```

  Expected: the build `Finished` (`jit.rs` is its doc and its tests); `exit
  101` and exactly:

  ```
        1 error: could not compile `nova-runtime` (lib test) due to 6 previous errors; 1 warning emitted
        6 error[E0425]: cannot find function `lookup` in this scope
  ```

  (the warning is `unused import: super::*` at `jit.rs:18:9`, the tests'
  `use super::*;` finding nothing yet); then `exit 101`, `4 passed; 2
  failed`, `test extern_ffi_run ... FAILED` and `test extern_libm_run ...
  FAILED`, and `2` each for `sqrt` and `fmod` (E0902 under `nova run`,
  issue #3: no library the `nova` process loads holds them); the four
  other `extern_` tests, `extern_libm_build_standalone` among them, pass,
  the link resolving the six functions; `index_complete` passes (`exit
  0`), the golden being in this patch.

<!-- patch t1-tests -->
````diff
diff --git a/crates/nova-cli/tests/run_tests.rs b/crates/nova-cli/tests/run_tests.rs
index 720c8a1a..44d30198 100644
--- a/crates/nova-cli/tests/run_tests.rs
+++ b/crates/nova-cli/tests/run_tests.rs
@@ -465,27 +465,13 @@ fn prelude_option_result_build_standalone() {
     assert_eq!(out, expected);
 }
 
-/// `nova run`'s Cranelift JIT cannot resolve the libm symbol `sqrt` at run
-/// time on Linux only (`E0902`) -- `nova build`'s ahead-of-time link step
-/// resolves the same symbol fine on the same platform, and this exact `nova
-/// run` invocation passes on macOS and Windows. Filed as
-/// <https://github.com/Sakeerin/nova/issues/3> rather than fixed here: the
-/// right remedy is a design decision (explicitly load `libm` at JIT setup,
-/// or document `extern` libm-family functions as build-only on Linux), not
-/// a mechanical patch.
-///
-/// `#[ignore]`, not `#[cfg(not(target_os = "linux"))]`, and only on Linux:
-/// an ignored test still shows up in every platform's test counts (`cargo
-/// test`'s summary line, and `-- --ignored` on the advisory CI step), while
-/// a `cfg`-ed-out one vanishes with no trace anywhere -- and invisibility is
-/// exactly how the defects this PR exists to fix survived undetected.
-/// Matches the precedent of ADR 0010's eight documented ignores. Unaffected
-/// on macOS and Windows, where it keeps running (and passing) normally.
-#[test]
-#[cfg_attr(
-    target_os = "linux",
-    ignore = "E0902 at JIT time on Linux; see issue #3"
-)]
+/// `nova run`'s Cranelift JIT resolves the libm symbols `sqrt` and `pow`,
+/// and libc's `llabs`, as `nova build`'s link step does, on every system.
+/// Until 6.3 it failed with `E0902` on Linux only, where glibc keeps the
+/// math functions in `libm.so.6`, a library the `nova` process does not
+/// load: issue #3, which 6.3 fixed by having the JIT open it
+/// (`nova_runtime::jit::lookup`), and this test was ignored there.
+#[test]
 fn extern_ffi_run() {
     let expected = std::fs::read_to_string(repo_root().join("tests/runtime/extern_ffi.stdout"))
         .expect("expected-output fixture exists")
@@ -507,6 +493,33 @@ fn extern_ffi_build_standalone() {
     assert_eq!(out, expected);
 }
 
+/// Six more of libm's functions, `fmod`, `sin`, `floor`, `exp`, `log` and
+/// `cbrt`, under `nova run`: on Linux the JIT finds them in `libm.so.6`
+/// (issue #3), on macOS and Windows in the C runtime. Each input's result
+/// is exact, so every system's libm prints `extern_libm.stdout`.
+#[test]
+fn extern_libm_run() {
+    let expected = std::fs::read_to_string(repo_root().join("tests/runtime/extern_libm.stdout"))
+        .expect("expected-output fixture exists")
+        .replace("\r\n", "\n");
+    nova()
+        .arg("run")
+        .arg(repo_root().join("tests/runtime/extern_libm.nova"))
+        .assert()
+        .success()
+        .stdout(expected);
+}
+
+/// `extern_libm.nova` built and run: the link resolves the six functions.
+#[test]
+fn extern_libm_build_standalone() {
+    let out = build_and_run("tests/runtime/extern_libm.nova", "extern_libm");
+    let expected = std::fs::read_to_string(repo_root().join("tests/runtime/extern_libm.stdout"))
+        .expect("fixture")
+        .replace("\r\n", "\n");
+    assert_eq!(out, expected);
+}
+
 #[test]
 fn extern_unresolvable_symbol_is_a_clean_error_not_a_panic() {
     let dir = std::env::temp_dir().join("nova-extern-unresolvable");
diff --git a/crates/nova-cli/tests/selfhost.rs b/crates/nova-cli/tests/selfhost.rs
index 0f03b9f3..56e6716c 100644
--- a/crates/nova-cli/tests/selfhost.rs
+++ b/crates/nova-cli/tests/selfhost.rs
@@ -5096,8 +5096,11 @@ fn the_type_fuzzers_item_inputs_agree_and_hold_each_aimed_code() {
 }
 
 /// The body fuzzer's seeds (5.3b, spec 5.3 §4.6): its own, past the type
-/// fuzzer's.
-const BODY_SEEDS: [u64; 3] = [501, 502, 503];
+/// fuzzer's. A seed picks from the sorted bases by index, so a corpus file
+/// added reshuffles every pick: 503 became 539 in 6.3, when `extern_libm`
+/// left E0015 once over 501, 502 and 503 (539 gives it five times, with
+/// `float_remainder` too).
+const BODY_SEEDS: [u64; 3] = [501, 502, 539];
 const BODY_COUNT: usize = 40;
 
 /// The codes the body fuzzer must give at least twice over its fixed
diff --git a/crates/nova-cli/tests/wasm_tests.rs b/crates/nova-cli/tests/wasm_tests.rs
index b3ecf6e6..0922089d 100644
--- a/crates/nova-cli/tests/wasm_tests.rs
+++ b/crates/nova-cli/tests/wasm_tests.rs
@@ -2958,6 +2958,7 @@ const LEFT_OUT: &[(&str, &str)] = &[
     ("crypto_pbkdf2_refused", "std/crypto, std/process"),
     ("crypto_random", "std/crypto"),
     ("extern_ffi", "E0090 (an extern block)"),
+    ("extern_libm", "E0090 (an extern block)"),
     ("file_errors", "std/fs, std/io"),
     ("file_lifetime", "std/fs, std/io"),
     ("file_open_dir", "std/fs, std/io"),
diff --git a/crates/nova-driver/tests/index_complete.rs b/crates/nova-driver/tests/index_complete.rs
index aec7d71b..28722536 100644
--- a/crates/nova-driver/tests/index_complete.rs
+++ b/crates/nova-driver/tests/index_complete.rs
@@ -252,8 +252,9 @@ fn every_name_in_the_corpora_is_indexed() {
     // after 5.0c added `array_helpers`; 167 after `hidden_trait_methods`;
     // 168 after `char_and_bytes`; 170 after `string_builder` and
     // `string_builder_million`; 172 after `parse_numbers` and `float_bits`;
-    // 173 after `ordered_map`; 175 after `process_run` and `process_env`.
-    assert_eq!(programs.len(), 185, "{programs:#?}");
+    // 173 after `ordered_map`; 175 after `process_run` and `process_env`;
+    // 186 after 6.3 added `extern_libm`.
+    assert_eq!(programs.len(), 186, "{programs:#?}");
     let mut files = 0;
     let mut failures: Vec<String> = Vec::new();
     for (k, path) in programs.iter().enumerate() {
@@ -283,8 +284,9 @@ fn every_name_in_the_corpora_is_indexed() {
     // 9 + 175 + 3 files of user code, 05-geometry's library's 2, the 8
     // modules 07-fullstack-blog's client reaches from its `main.nova` (not
     // the server's 4, which only `server.nova` and `lib.nova` reach), and
-    // native std's 22, `std/ui/ssr` among them.
-    assert_eq!(files, 219);
+    // native std's 22, `std/ui/ssr` among them; 220 after 6.3 added
+    // `extern_libm`.
+    assert_eq!(files, 220);
     failures.sort();
     failures.dedup();
     assert!(
diff --git a/crates/nova-runtime/src/jit.rs b/crates/nova-runtime/src/jit.rs
new file mode 100644
index 00000000..af09a932
--- /dev/null
+++ b/crates/nova-runtime/src/jit.rs
@@ -0,0 +1,40 @@
+//! How `nova run`'s JIT finds a C function on Linux (issue #3).
+//!
+//! cranelift-jit resolves an `extern "C"` function the module imports by
+//! its table, then by its lookup functions, its own `dlsym(RTLD_DEFAULT,
+//! name)` last. That search sees only the libraries the process has
+//! loaded, and on glibc the math functions (`sqrt`, `pow`, `fmod`, `sin`,
+//! ...) live in `libm.so.6`, which the `nova` executable does not load, so
+//! each was `E0902` under `nova run` while `nova build`'s link, with `-lm`,
+//! found it. [`lookup`] searches the process as the default does, then
+//! libm, which it opens once. macOS's libSystem and Windows' `ucrtbase.dll`
+//! hold the math functions already, so this module is Linux's alone.
+//!
+//! Not part of the runtime's C ABI: no `nova_rt_` symbol and no `RtFunc`;
+//! only `nova-codegen-cranelift`'s `compile_jit` calls it.
+
+#[cfg(test)]
+mod tests {
+    use super::*;
+
+    /// libm's `sqrt`, which the test binary does not load, and libc's
+    /// `llabs`, which it does, are both found; each call of `lookup`
+    /// gives the same address, from the one handle.
+    #[test]
+    fn lookup_finds_libms_sqrt_and_libcs_llabs() {
+        let sqrt = lookup("sqrt").expect("libm's sqrt");
+        assert_eq!(lookup("sqrt"), Some(sqrt));
+        // SAFETY: `sqrt` is libm's `double sqrt(double)`.
+        let f: extern "C" fn(f64) -> f64 = unsafe { std::mem::transmute(sqrt) };
+        assert_eq!(f(16.0), 4.0);
+        assert!(lookup("llabs").is_some(), "libc's llabs");
+        assert!(lookup("fmod").is_some(), "libm's fmod");
+    }
+
+    /// A name no library holds, and one with a NUL in it, give `None`.
+    #[test]
+    fn lookup_gives_none_for_a_name_nothing_holds() {
+        assert_eq!(lookup("nova_no_such_symbol_xyz"), None);
+        assert_eq!(lookup("sq\0rt"), None);
+    }
+}
diff --git a/crates/nova-runtime/src/lib.rs b/crates/nova-runtime/src/lib.rs
index c87a5ba8..56281ed8 100644
--- a/crates/nova-runtime/src/lib.rs
+++ b/crates/nova-runtime/src/lib.rs
@@ -59,6 +59,12 @@ mod http;
 /// module beside `fs` and `bytes`, reusing `fs`'s per-task slot table rather
 /// than owning a second one.
 pub mod io;
+/// How `nova run`'s JIT finds the C math library's functions on Linux,
+/// where the process does not load `libm.so.6` (issue #3). `pub` because
+/// `nova-codegen-cranelift`'s `compile_jit` hands [`jit::lookup`] to
+/// cranelift-jit; Linux's alone, since macOS and Windows find them already.
+#[cfg(target_os = "linux")]
+pub mod jit;
 /// The logger's configuration cell for `std/log`. Private, like [`file`],
 /// [`net`], [`poll`] and [`time`]: nothing outside this crate names `log::`
 /// directly -- the three `nova_rt_log_*` symbols reach the JIT and linked
diff --git a/tests/runtime/extern_libm.nova b/tests/runtime/extern_libm.nova
new file mode 100644
index 00000000..bd0ab43d
--- /dev/null
+++ b/tests/runtime/extern_libm.nova
@@ -0,0 +1,25 @@
+// extern / FFI: six of the C math library's functions, called through
+// `extern "C"`. On Linux `nova run`'s JIT finds them in `libm.so.6`, which it
+// opens itself (issue #3, fixed in 6.3); `nova build`'s link resolves them.
+// Every system's libm prints the same: `fmod` and `floor` are exact, and
+// C's Annex F fixes `sin(+0)` as +0, `exp(0)` as 1, `log(1)` as +0 and
+// `cbrt(+0)` as +0. Not `cbrt(27.0)`, which glibc 2.39 gives as
+// 3.0000000000000004, nor `cbrt(8.0)`, which no standard makes exact.
+
+extern "C" {
+    fn fmod(a: Float, b: Float) -> Float
+    fn sin(x: Float) -> Float
+    fn floor(x: Float) -> Float
+    fn exp(x: Float) -> Float
+    fn log(x: Float) -> Float
+    fn cbrt(x: Float) -> Float
+}
+
+fn main() {
+    println("fmod(5.5, 2.0) = ${fmod(5.5, 2.0)}")
+    println("sin(0.0) = ${sin(0.0)}")
+    println("floor(-2.5) = ${floor(-2.5)}")
+    println("exp(0.0) = ${exp(0.0)}")
+    println("log(1.0) = ${log(1.0)}")
+    println("cbrt(0.0) = ${cbrt(0.0)}")
+}
diff --git a/tests/runtime/extern_libm.stdout b/tests/runtime/extern_libm.stdout
new file mode 100644
index 00000000..698dbf2c
--- /dev/null
+++ b/tests/runtime/extern_libm.stdout
@@ -0,0 +1,6 @@
+fmod(5.5, 2.0) = 1.5
+sin(0.0) = 0
+floor(-2.5) = -3
+exp(0.0) = 1
+log(1.0) = 0
+cbrt(0.0) = 0
````

- [ ] **Step 3: The code.** `patch_block t1-code` (the block below).

<!-- patch t1-code -->
````diff
diff --git a/.github/workflows/ci.yml b/.github/workflows/ci.yml
index edd9d045..e8d9ead9 100644
--- a/.github/workflows/ci.yml
+++ b/.github/workflows/ci.yml
@@ -111,9 +111,9 @@ jobs:
       # The eight run on all three legs. They were `#[cfg(windows)]` until
       # 2026-10-05, when `gc::stack_base` gained glibc Linux and macOS versions
       # (docs/adr/0024-gc-stack-bounds-on-unix.md). `--no-fail-fast` is what
-      # lets them run on ubuntu: without it cargo stops after the first test
-      # binary with a failure, and `extern_ffi_run` (ignored on Linux only,
-      # issue #3) fails in `run_tests`, long before `nova-runtime`'s binary.
+      # lets them run whatever fails first: without it cargo stops after the
+      # first test binary with a failure, and an ignored test that fails in an
+      # earlier binary would stop the step long before `nova-runtime`'s.
       # The job stays green either way, so count this step's `test result:`
       # lines, not its outcome.
       - name: cargo test (ignored GC scan tests; advisory, may flake)
diff --git a/crates/nova-codegen-cranelift/src/lib.rs b/crates/nova-codegen-cranelift/src/lib.rs
index 6bad8383..8a2a6148 100644
--- a/crates/nova-codegen-cranelift/src/lib.rs
+++ b/crates/nova-codegen-cranelift/src/lib.rs
@@ -82,6 +82,13 @@ pub fn compile_jit(mir: &MirModule) -> Result<CompiledProgram> {
     for (name, ptr) in nova_runtime::symbols() {
         builder.symbol(name, ptr);
     }
+    // cranelift-jit tries its lookup functions last added first, its own
+    // `dlsym(RTLD_DEFAULT, name)` last. On Linux the process does not load
+    // `libm.so.6`, so this one searches the process as that default does,
+    // then libm: an `extern "C"` `sqrt` resolves under `nova run` as `nova
+    // build`'s link resolves it (issue #3).
+    #[cfg(target_os = "linux")]
+    builder.symbol_lookup_fn(Box::new(nova_runtime::jit::lookup));
     let mut module = JITModule::new(builder);
 
     let functions = {
@@ -256,7 +263,8 @@ impl<'m, M: ClModule> Codegen<'m, M> {
 
     /// Declare each `extern` (FFI) symbol as an imported function, registered
     /// by its raw name so a `Stmt::Call` to that name resolves. The symbol is
-    /// satisfied at run time by the JIT's dlsym fallback (`nova run`) or by the
+    /// satisfied at run time by the JIT's dlsym fallback (`nova run`; on Linux
+    /// also by `libm.so.6`, through `nova_runtime::jit::lookup`) or by the
     /// system linker against the C runtime (`nova build`).
     fn declare_externs(&mut self, mir: &MirModule) -> Result<()> {
         for ext in &mir.externs {
diff --git a/crates/nova-runtime/src/jit.rs b/crates/nova-runtime/src/jit.rs
index af09a932..5b07eae4 100644
--- a/crates/nova-runtime/src/jit.rs
+++ b/crates/nova-runtime/src/jit.rs
@@ -13,6 +13,58 @@
 //! Not part of the runtime's C ABI: no `nova_rt_` symbol and no `RtFunc`;
 //! only `nova-codegen-cranelift`'s `compile_jit` calls it.
 
+use std::ffi::{c_void, CString};
+use std::sync::OnceLock;
+
+/// The C math library's file name on glibc.
+const LIBM: &str = "libm.so.6";
+
+/// How the JIT finds a name on Linux, beside cranelift-jit's own lookup:
+/// the process's symbols, `dlsym(RTLD_DEFAULT, name)`, as cranelift-jit's
+/// lookup searches them, then the C math library's, which a process loads
+/// only when something needs it (issue #3). `None` for a name neither
+/// holds, and for a name with a NUL in it.
+///
+/// The process is searched first, so a name that resolves without libm
+/// resolves to the same address as before. When `libm.so.6` cannot be
+/// opened (musl keeps the math functions in its libc, which the first
+/// search has searched; a system without the file), only the first search
+/// is made, and a name nothing holds stays `E0902`.
+pub fn lookup(name: &str) -> Option<*const u8> {
+    let name = CString::new(name).ok()?;
+    symbol(libc::RTLD_DEFAULT, &name).or_else(|| match libm() {
+        0 => None,
+        handle => symbol(handle as *mut c_void, &name),
+    })
+}
+
+/// `name`'s address in `handle`'s library, or in the process's for
+/// `RTLD_DEFAULT`; `None` when it holds no such symbol.
+fn symbol(handle: *mut c_void, name: &CString) -> Option<*const u8> {
+    // SAFETY: `handle` is `RTLD_DEFAULT` or a handle `dlopen` returned and
+    // nothing closes (`libm`), and `name` is a NUL-terminated string that
+    // outlives the call. `dlsym` only reads both; a missing symbol is a
+    // null pointer, which is `None` here.
+    let address = unsafe { libc::dlsym(handle, name.as_ptr()) };
+    (!address.is_null()).then_some(address as *const u8)
+}
+
+/// The handle of `libm.so.6`, opened on the first call and kept for the
+/// life of the process, as an address; 0 when it could not be opened.
+fn libm() -> usize {
+    static HANDLE: OnceLock<usize> = OnceLock::new();
+    *HANDLE.get_or_init(|| {
+        let Ok(file) = CString::new(LIBM) else {
+            return 0;
+        };
+        // SAFETY: `file` is a NUL-terminated string that outlives the call.
+        // `RTLD_LOCAL` keeps libm's symbols out of the process's global
+        // search, so opening it changes no other lookup; the handle is
+        // never closed, so the addresses `symbol` hands out stay valid.
+        unsafe { libc::dlopen(file.as_ptr(), libc::RTLD_NOW | libc::RTLD_LOCAL) as usize }
+    })
+}
+
 #[cfg(test)]
 mod tests {
     use super::*;
````

- [ ] **Step 4: Run.** The build (Conventions), each a command of its own,
  with this step's labels; then `S` in three runs (prefix `s1`) and `SH >
  "$P/exec63/sh-1.txt" 2>&1` with its build, as the Conventions' blocks
  write them. Expected: each build `Finished`; `1312 1 8` (133 s), `2 0
  0`, `1551 0 1` (208 s): `2865 1 9 116`, the IPv6 test the one failure
  (`extern_ffi_run` no longer ignored: 5 more passed, 1 fewer ignored);
  `SH` 71 passed, 3 ignored, in about 205 s (205.27 s; 211.19 s in the
  first replay); the replay's lowest reading 6,940 MiB, right after the
  third run, which began at 9,340. Then `cleantmp`.
- [ ] **Step 5: The checks** (Conventions), each a command of its own:
  `cargo fmt --all -- --check`; `dfchk "Task 1 Step 5, before clippy"`;
  both clippy commands; `./target/debug/nova fmt --check std examples
  selfhost`. Expected: fmt prints nothing; each clippy command `Finished`,
  no warning; `nova fmt` prints nothing and exits 0.
- [ ] **Step 6: Commit.** `git add -A`; `git status --short` lists 3 `A`
  and 7 `M` (the files above); `git commit -F "$P/exec63/msg-63-t1.txt"`.
  `git diff --stat 6b24c981 HEAD -- . ':(exclude)docs/superpowers'`
  prints nothing: the split's tree, but for `docs/superpowers`, where
  this plan and the spec's amendment are the branch's own.

### Task 2: Float `%` on every backend, in S0 and N

**Files:** create `tests/runtime/float_remainder.nova` and `.stdout`, the
differential's `cases/mir/ll_a_float_remainder.nova` and
`ll_a_float_field_rem_assign.nova` (the case
`ll_a_float_remainder_errs.nova`, a float `%` refused, goes); modify
`crates/nova-codegen-llvm/src/lib.rs`, `crates/nova-codegen-cranelift/src/lib.rs`,
`crates/nova-codegen-wasm/src/lib.rs` and `shim.rs`, `selfhost/src/emit_ll.nova`
and `emit_ll_tests.nova`, `crates/nova-driver/src/lib.rs` (its `.ll` dumps'
tests), `crates/nova-codegen-llvm/tests/ir_tests.rs`, `run_tests.rs`,
`selfhost.rs`, `wasm_tests.rs` and `index_complete.rs`. P1's refusal of a
program's own `fmod` of another signature is here (ruling (d)).

- [ ] **Step 1: The message.**

```sh
cat > "$P/exec63/msg-63-t2.txt" <<'EOF'
codegen: float % on every backend, in S0 and N

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

- [ ] **Step 2: The tests, and their failure.** `patch_block t2-tests`
  (the block below), then, each a command of its own:

  ```sh
  dfchk "Task 2 Step 2, before the build"
  cargo build --locked --workspace
  cargo test --locked --workspace --no-run > "$P/exec63/t2-fail.txt" 2>&1; echo "exit $?"
  grep -E '^error(\[E[0-9]+\])?:' "$P/exec63/t2-fail.txt" | sort | uniq -c
  cleantmp; dfchk "Task 2 Step 2, before the other crates' unit tests"
  S --exclude nova-codegen-cranelift --lib > "$P/exec63/t2-lib.txt" 2>&1; echo "exit $?"
  grep '^test result' "$P/exec63/t2-lib.txt" | awk '{p += $4; f += $6; i += $8; n += 1} END {print p, f, i, n}'; grep '^test .* FAILED$' "$P/exec63/t2-lib.txt"
  cleantmp; dfchk "Task 2 Step 2, before the integration tests"
  S --test ir_tests --test run_tests --test wasm_tests --test index_complete -- float_rem a_float_remainder every_name > "$P/exec63/t2-int.txt" 2>&1; echo "exit $?"
  grep '^test result' "$P/exec63/t2-int.txt" | awk '{p += $4; f += $6; i += $8; n += 1} END {print p, f, i, n}'; grep '^test .* FAILED$' "$P/exec63/t2-int.txt"
  ```

  then `SH > "$P/exec63/sh-2t.txt" 2>&1` with its build, as the
  Conventions' block writes it, and `grep '^test .* FAILED$'
  "$P/exec63/sh-2t.txt"`. Expected: the build `Finished`; `exit 101` and
  exactly:

  ```
        1 error: could not compile `nova-codegen-cranelift` (lib test) due to 2 previous errors
        2 error[E0425]: cannot find function `holds_a_float_remainder` in module `super`
  ```

  then `exit 101`, `1246 5 8 21`, and these five FAILED: the IPv6 test,
  `shim::tests::float_rem_is_in_env_only_when_imported`,
  `tests::a_float_remainder_imports_the_shims_float_rem` (WebAssembly has
  no `float_rem` yet), `ll_dumps::the_ll_part_is_the_emitters_text_or_its_words_quoted`
  and `ll_dumps::the_ll_dump_is_the_module_build_release_emits` (the `.ll`
  emitter refuses a float `%`); then `exit 101`, `2 3 0 4`,
  `a_float_remainder_is_frem`, `float_remainder_runs` and
  `gate::float_remainder` FAILED (a float `%` is still an internal
  compiler error on every backend), `every_name_in_the_corpora_is_indexed`
  and one other passing; `SH` `65 passed; 6 failed; 3 ignored` (239.85 s):
  `every_form_the_emitter_handles_occurs_in_the_compared_ll`,
  `the_ll_dump_is_what_build_release_writes`,
  `the_mir_dumps_agree_on_the_cases_with_windows_line_endings`,
  `the_mir_dumps_agree_on_the_corpus_and_the_cases`,
  `the_mir_fuzzers_inputs_agree_and_hold_each_kind` and
  `the_selfhost_tests_pass` (N's own: 119 passed, 1 failed,
  `each_error_of_the_emitter_is_in_s0s_words`: "float remainder (%) is
  not supported by the LLVM backend").

<!-- patch t2-tests -->
````diff
diff --git a/crates/nova-cli/tests/run_tests.rs b/crates/nova-cli/tests/run_tests.rs
index 44d30198..cc661dc9 100644
--- a/crates/nova-cli/tests/run_tests.rs
+++ b/crates/nova-cli/tests/run_tests.rs
@@ -12921,6 +12921,16 @@ fn float_bits_runs() {
     golden_three_ways("float_bits", false);
 }
 
+/// Float `%` (6.3): C's `fmod`, at each sign, an exact remainder a naive
+/// `a - trunc(a / b) * b` misses, a zero divisor's and an infinite
+/// dividend's NaN, a signed zero, an infinite divisor and `%=`, under `nova
+/// run` (Cranelift's `fmod`, found on Linux through `nova_runtime::jit`) and
+/// `nova build`; `release_golden_suite` builds it with `--release`.
+#[test]
+fn float_remainder_runs() {
+    golden_three_ways("float_remainder", false);
+}
+
 /// `iter` and `slice` on arrays, and `Vec`'s `to_array`, `from_array`, `at`
 /// and `last` (5.0 spec §5.5), also under GC stress.
 #[test]
diff --git a/crates/nova-cli/tests/selfhost.rs b/crates/nova-cli/tests/selfhost.rs
index 56e6716c..e105c724 100644
--- a/crates/nova-cli/tests/selfhost.rs
+++ b/crates/nova-cli/tests/selfhost.rs
@@ -100,8 +100,9 @@
 //! read 5.4's text. N's after form is `selfhost mir --std DIR --ll FILE…`,
 //! and the `.ll` is compared byte for byte with the rest of the dump; on
 //! S0's side it is checked too: present exactly when the root lowered, an
-//! error on the float `%` case alone, and every form the emitter handles
-//! occurring in it, or listed unreachable ([`LL_UNREACHABLE`]). The `.ll`
+//! error nowhere (the float `%` case's, until 6.3), and every form the
+//! emitter handles occurring in it, or listed unreachable
+//! ([`LL_UNREACHABLE`]). The `.ll`
 //! equals `build --release`'s intermediate on a few programs. A
 //! difference in it is reported by its line, `define` and block.
 //!
@@ -1970,7 +1971,7 @@ fn the_ll_mismatch_report_names_the_define_and_block() {
         "    (Block bb0",
         "      (Return _)))",
         "(Diagnostics)",
-        "(Ll error \"float remainder (%) is not supported by the LLVM backend\")",
+        "(Ll error \"bitwise operators are not defined for Float\")",
         "",
     ]
     .join("\n");
@@ -2081,8 +2082,8 @@ fn the_ll_mismatch_report_names_the_define_and_block() {
         ),
         // The next root's part, with no `.ll` walked.
         (
-            "(Ll error \"float remainder",
-            "(Ll error \"Float remainder",
+            "(Ll error \"bitwise operators",
+            "(Ll error \"Bitwise operators",
             "b.nova, at line 6 of its dump, at its (Ll line",
         ),
         (
@@ -5204,12 +5205,9 @@ const MIR_S0: &[&str] = &["check", "--dump-mir"];
 /// after form wherever the harness runs it.
 const MIR_LL_S0: &[&str] = &["check", "--dump-mir", "--ll"];
 
-/// The words of the one emitter error a program reaches, float `%`, which
-/// type-checks and which the emitter refuses (5.5a, spec §2 item 5).
-const FLOAT_REMAINDER_WORDS: &str = "float remainder (%) is not supported by the LLVM backend";
-
-/// The case that reaches it, the only root whose `.ll` part is an error.
-const FLOAT_REMAINDER_CASE: &str = "ll_a_float_remainder_errs.nova";
+/// The float `%` case, which the emitters refused until 6.3 made it `frem`
+/// (5.5a, spec §2 item 5).
+const FLOAT_REMAINDER_CASE: &str = "ll_a_float_remainder.nova";
 
 /// S0's MIR dump before the async transform: `check --dump-mir
 /// --before-async`.
@@ -5354,24 +5352,17 @@ fn split_ll(dump: &str) -> (String, String) {
 /// The `.ll` parts of S0's after form (5.5a, spec §4, §6.2), which N's
 /// equal: `mir` and `ll` as [`split_ll`] gives them, the same roots in the
 /// same order. A root's `(Ll` part is there exactly when its `(Mir` line says
-/// `lowered=true`; it is `(Ll ok)` and the `.ll`, ending in a line break,
-/// or one line `(Ll error "…")`, which only [`FLOAT_REMAINDER_CASE`] gives,
-/// with [`FLOAT_REMAINDER_WORDS`].
+/// `lowered=true`; it is `(Ll ok)` and the `.ll`, ending in a line break: no
+/// program reaches an emitter error since 6.3 made a float `%` `frem`, the
+/// last one a program reached.
 fn check_ll(mir: &str, ll: &str) {
     let (mir, ll) = (parts_by_root(mir), parts_by_root(ll));
     assert_eq!(mir.len(), ll.len(), "a .ll part with no root");
     for ((root, part), (ll_root, ll)) in mir.iter().zip(&ll) {
         assert_eq!(root, ll_root);
         let lowered = part.starts_with("(Mir runs=true checked=true lowered=true ");
-        let float_remainder = Path::new(root).ends_with(FLOAT_REMAINDER_CASE);
         if !lowered {
             assert_eq!(ll, "", "{root}: a .ll for a root that did not lower");
-        } else if float_remainder {
-            assert_eq!(
-                ll,
-                &format!("(Ll error \"{FLOAT_REMAINDER_WORDS}\")\n"),
-                "{root}"
-            );
         } else {
             let text = ll
                 .strip_prefix("(Ll ok)\n")
@@ -6117,8 +6108,8 @@ const LL_STATEMENTS: [&str; 25] = [
 const LL_TERMINATORS: [&str; 5] = ["Goto", "Branch", "Switch", "Return", "Trap"];
 
 /// The (operator, class) pairs the type checker admits in a `Bin` (spec
-/// 5.5a §6.3): 16 on `Int`, 10 on `Float`, `Eq` and `Ne` on `Bool`. A float
-/// `%` is an error ([`LL_ERRORS`]).
+/// 5.5a §6.3): 16 on `Int`, 11 on `Float` (`Rem` since 6.3, `frem`), `Eq`
+/// and `Ne` on `Bool`.
 const LL_BINS: [(&str, &[&str]); 3] = [
     (
         "Int",
@@ -6130,7 +6121,7 @@ const LL_BINS: [(&str, &[&str]); 3] = [
     (
         "Float",
         &[
-            "Add", "Sub", "Mul", "Div", "Eq", "Ne", "Lt", "Le", "Gt", "Ge",
+            "Add", "Sub", "Mul", "Div", "Rem", "Eq", "Ne", "Lt", "Le", "Gt", "Ge",
         ],
     ),
     ("Bool", &["Eq", "Ne"]),
@@ -6138,11 +6129,10 @@ const LL_BINS: [(&str, &[&str]); 3] = [
 
 /// The emitter's errors (`bail!`), each by a name and the start of its
 /// words: a root's `(Ll error "…")` line is the form `(Ll error NAME)`.
-const LL_ERRORS: [(&str, &str); 5] = [
+const LL_ERRORS: [(&str, &str); 4] = [
     ("no main", "no `main` function in MIR module"),
     ("Await", "an `.await` marker reached codegen: "),
     ("Mem", "a WASM memory access ("),
-    ("float %", FLOAT_REMAINDER_WORDS),
     (
         "float bitwise",
         "bitwise operators are not defined for Float",
@@ -6426,8 +6416,10 @@ fn every_form_the_emitter_handles_occurs_in_the_compared_ll() {
                 .collect::<Vec<_>>()
         ),
     );
+    // No root reaches an emitter error since 6.3 made the float `%` case's
+    // `frem` (5.5a's one error).
     assert!(
-        roots >= 600 && errors == 1,
+        roots >= 600 && errors == 0,
         "{roots} roots, {errors} errors"
     );
     let forms = ll_forms(&runtime);
@@ -6806,12 +6798,11 @@ fn n_lowers_the_depth_cases_on_a_1_mb_main_thread() {
 /// The `.ll` the MIR dump prints is what `build --release` writes (5.5a,
 /// spec §3.3), on S0 alone: on a loose program, a package's
 /// `src/main.nova`, an async program, one with an extern and
-/// `mir_every_native_form.nova`, `nova build --release FILE -o OUT` with no
-/// LLVM toolchain (`NOVA_CLANG` and `NOVA_LLC` a file that is not there)
-/// and a fresh `$NOVA_HOME` exits 1 and leaves `OUT.nova.ll`, byte for byte
-/// the root's `.ll` in one `check --dump-mir --ll` of them all; on the
-/// float `%` case it leaves none, and its stderr ends with the words the
-/// dump's `(Ll error` line quotes.
+/// `mir_every_native_form.nova` and the float `%` case, `nova build --release
+/// FILE -o OUT` with no LLVM toolchain (`NOVA_CLANG` and `NOVA_LLC` a file
+/// that is not there) and a fresh `$NOVA_HOME` exits 1 and leaves
+/// `OUT.nova.ll`, byte for byte the root's `.ll` in one `check --dump-mir
+/// --ll` of them all. The float `%` case left none until 6.3 made it `frem`.
 #[test]
 fn the_ll_dump_is_what_build_release_writes() {
     let dir = fresh_dir("ll-build-release");
@@ -6855,19 +6846,6 @@ fn the_ll_dump_is_what_build_release_writes() {
         let stderr = String::from_utf8_lossy(&built.stderr);
         assert_eq!(built.status.code(), Some(1), "{file}: {stderr}");
         let written = dir.join(format!("out{i}.nova.ll"));
-        if file.ends_with(FLOAT_REMAINDER_CASE) {
-            assert!(!written.exists(), "{file}");
-            assert_eq!(
-                part,
-                &format!("(Ll error \"{FLOAT_REMAINDER_WORDS}\")\n"),
-                "{file}"
-            );
-            assert!(
-                stderr.trim_end().ends_with(FLOAT_REMAINDER_WORDS),
-                "{file}: {stderr}"
-            );
-            continue;
-        }
         assert!(
             stderr.contains("release build failed; generated LLVM IR left at "),
             "{file}: {stderr}"
@@ -7429,7 +7407,7 @@ const PROBE_INPUTS: &[(&str, &str)] = &[
     ("parse.nova", "fn main() {\n    let x = (1 + \n}\n"),
     // Clean.
     ("clean.nova", "fn main() {\n    println(\"clean\")\n}\n"),
-    // Float `%`: `check` is clean; the emitter refuses it.
+    // Float `%`: `check` is clean, and `build --release` writes `frem` (6.3).
     (
         "frem.nova",
         "fn main() {\n    let a = 5.5\n    let b = 2.0\n    println(\"${a % b}\")\n}\n",
diff --git a/crates/nova-cli/tests/selfhost/cases/mir/ll_a_float_field_rem_assign.nova b/crates/nova-cli/tests/selfhost/cases/mir/ll_a_float_field_rem_assign.nova
new file mode 100644
index 00000000..433b025e
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/mir/ll_a_float_field_rem_assign.nova
@@ -0,0 +1,9 @@
+// `%=` on a float field (6.3): a `Bin Rem Float`, then the store, in both
+// emitters' `.ll` as `frem double`.
+record Gauge { level: Float }
+
+fn main() {
+    let mut g = Gauge { level: 10.5 }
+    g.level %= 4.0
+    println("${g.level}")
+}
diff --git a/crates/nova-cli/tests/selfhost/cases/mir/ll_a_float_remainder.nova b/crates/nova-cli/tests/selfhost/cases/mir/ll_a_float_remainder.nova
new file mode 100644
index 00000000..d6e59648
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/mir/ll_a_float_remainder.nova
@@ -0,0 +1,5 @@
+fn main() {
+    let a = 5.5
+    let b = 2.0
+    println("${a % b}")
+}
diff --git a/crates/nova-cli/tests/wasm_tests.rs b/crates/nova-cli/tests/wasm_tests.rs
index 0922089d..e69c70e8 100644
--- a/crates/nova-cli/tests/wasm_tests.rs
+++ b/crates/nova-cli/tests/wasm_tests.rs
@@ -2118,6 +2118,9 @@ mod gate {
         parse_numbers,
         float_bits,
         ordered_map,
+        // Float `%` (6.3): the `env.float_rem` import, JS's `%`, which is
+        // C's `fmod`.
+        float_remainder,
     );
 
     /// The programs a test of their own in this module checks, by its name.
diff --git a/crates/nova-codegen-cranelift/src/lib.rs b/crates/nova-codegen-cranelift/src/lib.rs
index 8a2a6148..e56b65ed 100644
--- a/crates/nova-codegen-cranelift/src/lib.rs
+++ b/crates/nova-codegen-cranelift/src/lib.rs
@@ -954,6 +954,102 @@ mod tests {
 
     use nova_mir::RtFunc;
 
+    use nova_hir::BinOp;
+    use nova_mir::{Block, Function, MirTy, Module, OperandClass, Stmt, Temp, Terminator};
+
+    /// `main` holding `op` on two floats.
+    fn float_bin(op: BinOp) -> Module {
+        Module {
+            functions: vec![Function {
+                name: "main".to_string(),
+                params: 0,
+                takes_env: false,
+                capture_count: 0,
+                temps: vec![MirTy::F64; 3],
+                ret: MirTy::Unit,
+                is_async: false,
+                blocks: vec![Block {
+                    stmts: vec![
+                        Stmt::ConstFloat(Temp(0), 5.5),
+                        Stmt::ConstFloat(Temp(1), 2.0),
+                        Stmt::Bin {
+                            dst: Temp(2),
+                            op,
+                            class: OperandClass::Float,
+                            lhs: Temp(0),
+                            rhs: Temp(1),
+                        },
+                    ],
+                    term: Terminator::Return(None),
+                }],
+            }],
+            externs: Vec::new(),
+            runtime_alloc: None,
+            runtime_exports: Vec::new(),
+        }
+    }
+
+    /// Whether an object's bytes name the symbol `name`: in its string
+    /// table, NUL-terminated (ELF; Mach-O with its `_`), or inline in a
+    /// COFF symbol, NUL-padded.
+    fn names(object: &[u8], name: &str) -> bool {
+        let needle = format!("{name}\0");
+        object.windows(needle.len()).any(|w| w == needle.as_bytes())
+    }
+
+    /// A float `%` calls C's `fmod`, which Cranelift has no instruction
+    /// for (6.3): the object imports `fmod` when its module holds one, and
+    /// a module without one imports nothing new.
+    #[test]
+    fn a_float_remainder_alone_imports_fmod() {
+        let rem = super::compile_object(&float_bin(BinOp::Rem)).expect("an object");
+        assert!(names(&rem, "fmod"), "no fmod in the object");
+        let add = super::compile_object(&float_bin(BinOp::Add)).expect("an object");
+        assert!(!names(&add, "fmod"), "fmod in an object without a float %");
+        assert!(super::holds_a_float_remainder(&float_bin(BinOp::Rem)));
+        assert!(!super::holds_a_float_remainder(&float_bin(BinOp::Div)));
+    }
+
+    /// `float_bin(op)` with the program's own `extern "C"` `fmod` taking
+    /// `params` and returning `ret`.
+    fn beside_an_extern_fmod(op: BinOp, params: Vec<MirTy>, ret: MirTy) -> Module {
+        let mut mir = float_bin(op);
+        mir.externs.push(nova_mir::ExternDecl {
+            symbol: "fmod".to_string(),
+            abi: nova_mir::ExternAbi::C,
+            params,
+            ret,
+        });
+        mir
+    }
+
+    /// A program's own `extern "C"` `fmod` of C's signature is the import
+    /// a float `%` calls; one of another signature cannot be imported
+    /// beside it, which the backend refuses in words naming the clash, as
+    /// it refused a float `%` before 6.3, not with Cranelift's own error.
+    #[test]
+    fn a_float_remainder_beside_an_extern_fmod_of_another_signature_is_refused() {
+        let same = beside_an_extern_fmod(BinOp::Rem, vec![MirTy::F64; 2], MirTy::F64);
+        assert!(super::compile_object(&same).is_ok());
+        let other = beside_an_extern_fmod(BinOp::Rem, vec![MirTy::I64], MirTy::I64);
+        let err = format!(
+            "{:#}",
+            super::compile_object(&other).expect_err("a refusal")
+        );
+        assert_eq!(
+            err,
+            "float remainder (%) calls C's `fmod(Float, Float) -> Float`, which the \
+             Cranelift backend cannot import beside this program's `extern \"C\"` `fmod` \
+             of another signature"
+        );
+        let jit = super::compile_jit(&other)
+            .map(|_| ())
+            .expect_err("a refusal");
+        assert_eq!(format!("{jit:#}"), err);
+        let alone = beside_an_extern_fmod(BinOp::Add, vec![MirTy::I64], MirTy::I64);
+        assert!(super::compile_object(&alone).is_ok());
+    }
+
     /// Every `RtFunc` must have a matching entry in `nova_runtime::symbols()`.
     ///
     /// This crate is the only place the containment can be checked: `nova-mir`
diff --git a/crates/nova-codegen-llvm/tests/ir_tests.rs b/crates/nova-codegen-llvm/tests/ir_tests.rs
index e9c58392..0cd5525b 100644
--- a/crates/nova-codegen-llvm/tests/ir_tests.rs
+++ b/crates/nova-codegen-llvm/tests/ir_tests.rs
@@ -183,6 +183,22 @@ fn floats_use_hex_constants_and_fp_ops() {
     assert_well_formed(&ir);
 }
 
+/// A float `%` is `frem double` (6.3), which LLVM lowers to a call of C's
+/// `fmod`: no declaration of its own, since the link's `-lm` (or the C
+/// runtime on Windows) provides it; `%=` emits the same.
+#[test]
+fn a_float_remainder_is_frem() {
+    let ir = ir_for(
+        "fn main() {\n\
+             let a = 5.5\n let b = 2.0\n let mut c = a % b\n c %= 0.5\n\
+             println(\"${c}\")\n\
+         }",
+    );
+    assert_eq!(ir.matches(" = frem double ").count(), 2, "{ir}");
+    assert!(!ir.contains("@fmod"), "{ir}");
+    assert_well_formed(&ir);
+}
+
 /// The `.ll` emitter writes each float constant as the hex of its bits,
 /// which is what `Float.to_bits` gives at run time (5.0 spec §5.4): every
 /// literal `tests/runtime/float_bits.nova` shows is in its IR as the hex its
diff --git a/crates/nova-codegen-wasm/src/lib.rs b/crates/nova-codegen-wasm/src/lib.rs
index e8e6fcb0..2615f062 100644
--- a/crates/nova-codegen-wasm/src/lib.rs
+++ b/crates/nova-codegen-wasm/src/lib.rs
@@ -2067,30 +2067,59 @@ mod tests {
         func(name, 0, vec![], MirTy::Unit, blocks)
     }
 
-    /// `%` on `Float`s is refused, as the native backends refuse it.
+    /// `%` on `Float`s calls the shim's `float_rem`, JS's `%`, which
+    /// WebAssembly has no instruction for (6.3): imported from `env` once,
+    /// after the runtime's host functions and before std's `extern "js"`
+    /// ones, and only by a module that holds one.
     #[test]
-    fn float_remainder_is_refused() {
-        let f = func(
-            "main",
-            0,
-            vec![MirTy::F64],
-            MirTy::Unit,
-            vec![block(
-                vec![
-                    Stmt::ConstFloat(Temp(0), 1.0),
-                    Stmt::Bin {
-                        dst: Temp(0),
-                        op: BinOp::Rem,
-                        class: OperandClass::Float,
-                        lhs: Temp(0),
-                        rhs: Temp(0),
-                    },
-                ],
-                ret_unit(),
-            )],
-        );
-        let e = compile_module(&module(vec![f])).expect_err("refused");
-        assert!(e.to_string().contains("float remainder (%)"), "{e}");
+    fn a_float_remainder_imports_the_shims_float_rem() {
+        let rem = |dst| Stmt::Bin {
+            dst: Temp(dst),
+            op: BinOp::Rem,
+            class: OperandClass::Float,
+            lhs: Temp(0),
+            rhs: Temp(0),
+        };
+        let main = |stmts: Vec<Stmt>| {
+            func(
+                "main",
+                0,
+                vec![MirTy::F64, MirTy::F64, MirTy::Ptr, MirTy::I64],
+                MirTy::Unit,
+                vec![block(stmts, ret_unit())],
+            )
+        };
+        let calls = || {
+            vec![
+                Stmt::CallRuntime {
+                    dst: None,
+                    func: RtFunc::Println,
+                    args: vec![Temp(2)],
+                },
+                Stmt::Call {
+                    dst: Some(Temp(3)),
+                    callee: "dom_create_text".to_string(),
+                    args: vec![Temp(2)],
+                },
+            ]
+        };
+        let with_js = |mut m: Module| {
+            m.externs.push(nova_mir::ExternDecl {
+                symbol: "dom_create_text".to_string(),
+                abi: ExternAbi::Js,
+                params: vec![MirTy::Ptr],
+                ret: MirTy::I64,
+            });
+            m
+        };
+        let mut stmts = vec![Stmt::ConstFloat(Temp(0), 5.5), rem(1), rem(0)];
+        stmts.extend(calls());
+        let out = valid(&with_js(module(vec![main(stmts)])));
+        assert_eq!(out.imports, ["println", "float_rem", "dom_create_text"]);
+        let mut stmts = vec![Stmt::ConstFloat(Temp(0), 5.5)];
+        stmts.extend(calls());
+        let out = valid(&with_js(module(vec![main(stmts)])));
+        assert_eq!(out.imports, ["println", "dom_create_text"]);
     }
 
     /// A bump allocator over the heap, as `std/rt`'s `rt_alloc` would be:
diff --git a/crates/nova-codegen-wasm/src/shim.rs b/crates/nova-codegen-wasm/src/shim.rs
index eea4fcd9..0a5fd8ec 100644
--- a/crates/nova-codegen-wasm/src/shim.rs
+++ b/crates/nova-codegen-wasm/src/shim.rs
@@ -238,6 +238,16 @@ mod tests {
         assert!(!js.contains("  panic: (s) =>"), "{js}");
     }
 
+    /// A float `%`'s host function is JS's `%`, which is C's `fmod`, and
+    /// only a module that imports it has it (6.3).
+    #[test]
+    fn float_rem_is_in_env_only_when_imported() {
+        let js = shim(&["float_rem"]).expect("a shim");
+        assert!(js.contains("  float_rem: (a, b) => a % b,\n"), "{js}");
+        let plain = shim(&["println"]).expect("a shim");
+        assert!(!plain.contains("float_rem"), "{plain}");
+    }
+
     /// The float algorithms and the seed come only with the functions that
     /// use them.
     #[test]
diff --git a/crates/nova-driver/src/lib.rs b/crates/nova-driver/src/lib.rs
index 5ab2c76b..9ec17d16 100644
--- a/crates/nova-driver/src/lib.rs
+++ b/crates/nova-driver/src/lib.rs
@@ -2308,8 +2308,8 @@ mod ll_dumps {
     /// A root's `.ll` part (5.5a, spec §4): `(Ll ok)` and the emitter's
     /// text, byte for byte, ending in its line break; or one line `(Ll
     /// error "…")` with the emitter's own words, quoted, for each module
-    /// it refuses: an `Await` the transform left, a float `%`, a float
-    /// bitwise operator and no `main`.
+    /// it refuses: an `Await` the transform left, a float bitwise operator
+    /// and no `main`. A float `%` is `frem` since 6.3.
     #[test]
     fn the_ll_part_is_the_emitters_text_or_its_words_quoted() {
         let small = module_of("main", vec![MirTy::Unit], Vec::new());
@@ -2339,10 +2339,6 @@ mod ll_dumps {
                  transform must split every `async fn` body at its await points before a \
                  module is emitted",
             ),
-            (
-                float_bin(hir::BinOp::Rem),
-                "float remainder (%) is not supported by the LLVM backend",
-            ),
             (
                 float_bin(hir::BinOp::BitAnd),
                 "bitwise operators are not defined for Float",
@@ -2356,6 +2352,11 @@ mod ll_dumps {
             assert_eq!(error.to_string(), words);
             assert_eq!(ll_part(&module), format!("(Ll error \"{words}\")\n"));
         }
+        // A float `%` is `frem double` (6.3), which it refused before.
+        let rem = float_bin(hir::BinOp::Rem);
+        let text = nova_codegen_llvm::compile_ir(&rem).expect("a float %");
+        assert!(text.contains("\n  %r2 = frem double %r0, %r1\n"), "{text}");
+        assert_eq!(ll_part(&rem), format!("(Ll ok)\n{text}"));
     }
 
     /// The `.ll` the MIR dump prints after a root's after form is what
@@ -2363,9 +2364,8 @@ mod ll_dumps {
     /// `--ll` is the dump without it, then `(Ll ok)` and
     /// `nova_codegen_llvm::compile_ir` of the module [`lower_to_mir`] makes
     /// of the root, `build_program_release`'s, from the full check, though
-    /// the dump splices std's shared functions in; for a float `%`, the
-    /// emitter's error both ways; a root that did not lower, or the before
-    /// form, has no `.ll`.
+    /// the dump splices std's shared functions in, a float `%` among them
+    /// (6.3); a root that did not lower, or the before form, has no `.ll`.
     #[test]
     fn the_ll_dump_is_the_module_build_release_emits() {
         let dir = std::env::temp_dir().join("nova-driver-ll-dump");
@@ -2420,13 +2420,9 @@ mod ll_dumps {
                 Outcome::Ok(module) => module,
                 Outcome::Failed { errors } => panic!("{name}: {errors} errors"),
             };
-            let expected = match nova_codegen_llvm::compile_ir(&module) {
-                Ok(ir) => format!("(Ll ok)\n{ir}"),
-                Err(e) => {
-                    assert_eq!(name, "frem.nova", "{e}");
-                    format!("(Ll error \"{e}\")\n")
-                }
-            };
+            let ir =
+                nova_codegen_llvm::compile_ir(&module).unwrap_or_else(|e| panic!("{name}: {e}"));
+            let expected = format!("(Ll ok)\n{ir}");
             assert_eq!(part, expected, "{name}");
         }
         let _ = std::fs::remove_dir_all(&dir);
diff --git a/crates/nova-driver/tests/index_complete.rs b/crates/nova-driver/tests/index_complete.rs
index 28722536..dab37dc5 100644
--- a/crates/nova-driver/tests/index_complete.rs
+++ b/crates/nova-driver/tests/index_complete.rs
@@ -253,8 +253,8 @@ fn every_name_in_the_corpora_is_indexed() {
     // 168 after `char_and_bytes`; 170 after `string_builder` and
     // `string_builder_million`; 172 after `parse_numbers` and `float_bits`;
     // 173 after `ordered_map`; 175 after `process_run` and `process_env`;
-    // 186 after 6.3 added `extern_libm`.
-    assert_eq!(programs.len(), 186, "{programs:#?}");
+    // 186 after 6.3 added `extern_libm`, 187 after `float_remainder`.
+    assert_eq!(programs.len(), 187, "{programs:#?}");
     let mut files = 0;
     let mut failures: Vec<String> = Vec::new();
     for (k, path) in programs.iter().enumerate() {
@@ -285,8 +285,8 @@ fn every_name_in_the_corpora_is_indexed() {
     // modules 07-fullstack-blog's client reaches from its `main.nova` (not
     // the server's 4, which only `server.nova` and `lib.nova` reach), and
     // native std's 22, `std/ui/ssr` among them; 220 after 6.3 added
-    // `extern_libm`.
-    assert_eq!(files, 220);
+    // `extern_libm`, 221 after `float_remainder`.
+    assert_eq!(files, 221);
     failures.sort();
     failures.dedup();
     assert!(
diff --git a/selfhost/src/emit_ll_tests.nova b/selfhost/src/emit_ll_tests.nova
index bf09e4f2..8a5ee109 100644
--- a/selfhost/src/emit_ll_tests.nova
+++ b/selfhost/src/emit_ll_tests.nova
@@ -182,7 +182,6 @@ fn each_error_of_the_emitter_is_in_s0s_words() {
             awaits,
             "an `.await` marker reached codegen: `nova-mir`'s async state-machine transform must split every `async fn` body at its await points before a module is emitted",
         ),
-        (float_bin(OpRem), "float remainder (%) is not supported by the LLVM backend"),
         (float_bin(OpBitAnd), "bitwise operators are not defined for Float"),
         (float_bin(OpShl), "bitwise operators are not defined for Float"),
         (module_of("helper", [MIR_UNIT], [], []), "no `main` function in MIR module"),
@@ -197,4 +196,7 @@ fn each_error_of_the_emitter_is_in_s0s_words() {
     let text = ir_of(float_bin(OpAdd))
     assert(text.contains("\n  store double 0x3FF8000000000000, ptr %t0.slot\n"), text)
     assert(text.contains("\n  %r2 = fadd double %r0, %r1\n"), text)
+    // A float `%` is `frem` since 6.3, as S0's.
+    let rem = ir_of(float_bin(OpRem))
+    assert(rem.contains("\n  %r2 = frem double %r0, %r1\n"), rem)
 }
diff --git a/tests/runtime/float_remainder.nova b/tests/runtime/float_remainder.nova
new file mode 100644
index 00000000..82aab0a5
--- /dev/null
+++ b/tests/runtime/float_remainder.nova
@@ -0,0 +1,26 @@
+// Float `%` (6.3): C's `fmod`, `a - n * b` with the quotient `n` truncated
+// toward zero, computed exactly, so the result has the dividend's sign and
+// is smaller than the divisor, as `Int`'s `%` truncates; on every backend:
+// `frem` in the `.ll`, `fmod` from Cranelift, the host's `%` on WASM. A zero
+// divisor or an infinite dividend gives NaN, with no panic, as `1.0 / 0.0`
+// gives an infinity; an infinite divisor gives the dividend. A NaN is
+// printed, never its bits, which arithmetic may give differently by backend
+// (`float_bits.nova`). `inf` comes from `parse_float`, so its two lines are
+// computed at run time even where an optimiser folds the others.
+
+fn main() {
+    let inf = "inf".parse_float().unwrap()
+    println("5.5 % 2.0 = ${5.5 % 2.0}")
+    println("-5.5 % 2.0 = ${-5.5 % 2.0}")
+    println("5.5 % -2.0 = ${5.5 % -2.0}")
+    println("-5.5 % -2.0 = ${-5.5 % -2.0}")
+    println("0.75 % 0.5 = ${0.75 % 0.5}")
+    println("100000000000000000.0 % 3.0 = ${100000000000000000.0 % 3.0}")
+    println("1.0 % 0.0 = ${1.0 % 0.0}")
+    println("-0.0 % 1.0 = ${-0.0 % 1.0}")
+    println("3.0 % inf = ${3.0 % inf}")
+    println("inf % 2.0 = ${inf % 2.0}")
+    let mut x = 10.5
+    x %= 4.0
+    println("10.5 %= 4.0 gives ${x}")
+}
diff --git a/tests/runtime/float_remainder.stdout b/tests/runtime/float_remainder.stdout
new file mode 100644
index 00000000..2d27ec2e
--- /dev/null
+++ b/tests/runtime/float_remainder.stdout
@@ -0,0 +1,11 @@
+5.5 % 2.0 = 1.5
+-5.5 % 2.0 = -1.5
+5.5 % -2.0 = 1.5
+-5.5 % -2.0 = -1.5
+0.75 % 0.5 = 0.25
+100000000000000000.0 % 3.0 = 1
+1.0 % 0.0 = NaN
+-0.0 % 1.0 = -0
+3.0 % inf = 3
+inf % 2.0 = NaN
+10.5 %= 4.0 gives 2.5
````

- [ ] **Step 3: The code.** `patch_block t2-code` (the block below).

<!-- patch t2-code -->
````diff
diff --git a/crates/nova-cli/tests/selfhost/cases/mir/ll_a_float_remainder_errs.nova b/crates/nova-cli/tests/selfhost/cases/mir/ll_a_float_remainder_errs.nova
deleted file mode 100644
index d6e59648..00000000
--- a/crates/nova-cli/tests/selfhost/cases/mir/ll_a_float_remainder_errs.nova
+++ /dev/null
@@ -1,5 +0,0 @@
-fn main() {
-    let a = 5.5
-    let b = 2.0
-    println("${a % b}")
-}
diff --git a/crates/nova-codegen-cranelift/src/lib.rs b/crates/nova-codegen-cranelift/src/lib.rs
index e56b65ed..2f2567f2 100644
--- a/crates/nova-codegen-cranelift/src/lib.rs
+++ b/crates/nova-codegen-cranelift/src/lib.rs
@@ -85,15 +85,15 @@ pub fn compile_jit(mir: &MirModule) -> Result<CompiledProgram> {
     // cranelift-jit tries its lookup functions last added first, its own
     // `dlsym(RTLD_DEFAULT, name)` last. On Linux the process does not load
     // `libm.so.6`, so this one searches the process as that default does,
-    // then libm: an `extern "C"` `sqrt` resolves under `nova run` as `nova
-    // build`'s link resolves it (issue #3).
+    // then libm: an `extern "C"` `sqrt`, or the `fmod` a float `%` calls,
+    // resolves under `nova run` as `nova build`'s link resolves it (issue #3).
     #[cfg(target_os = "linux")]
     builder.symbol_lookup_fn(Box::new(nova_runtime::jit::lookup));
     let mut module = JITModule::new(builder);
 
     let functions = {
         let mut cg = Codegen::new(&mut module);
-        cg.declare_runtime()?;
+        cg.declare_runtime(mir)?;
         cg.declare_externs(mir)?;
         cg.declare_functions(mir, None)?;
         cg.define_functions(mir)?;
@@ -159,7 +159,7 @@ pub fn compile_object(mir: &MirModule) -> Result<Vec<u8>> {
 
     {
         let mut cg = Codegen::new(&mut module);
-        cg.declare_runtime()?;
+        cg.declare_runtime(mir)?;
         cg.declare_externs(mir)?;
         cg.declare_functions(mir, Some(NOVA_ENTRY_SYMBOL))?;
         cg.define_functions(mir)?;
@@ -170,6 +170,29 @@ pub fn compile_object(mir: &MirModule) -> Result<Vec<u8>> {
     product.emit().context("emitting object file")
 }
 
+/// The C symbol a float `%` calls: Cranelift has no float remainder
+/// instruction, nor `fmod` among its libcalls (6.3).
+const FMOD: &str = "fmod";
+
+/// Whether `mir` holds a float `%` (a `%=` too), so that the module must
+/// import [`FMOD`]: a module without one declares nothing new.
+fn holds_a_float_remainder(mir: &MirModule) -> bool {
+    mir.functions
+        .iter()
+        .flat_map(|f| &f.blocks)
+        .flat_map(|b| &b.stmts)
+        .any(|s| {
+            matches!(
+                s,
+                Stmt::Bin {
+                    op: nova_hir::BinOp::Rem,
+                    class: OperandClass::Float,
+                    ..
+                }
+            )
+        })
+}
+
 fn native_isa(pic: bool) -> Result<Arc<dyn TargetIsa>> {
     let mut flags = settings::builder();
     flags
@@ -237,7 +260,14 @@ impl<'m, M: ClModule> Codegen<'m, M> {
         sig
     }
 
-    fn declare_runtime(&mut self) -> Result<()> {
+    /// Import every runtime function, `nova_rt_str_new`, and C's `fmod`
+    /// when `mir` holds a float `%` ([`holds_a_float_remainder`]), in the
+    /// ISA's default convention: `nova run`'s JIT finds it on Linux through
+    /// `nova_runtime::jit::lookup`, elsewhere through its own search, and
+    /// `nova build` links it as the `.ll`'s `frem` is linked (6.3). A
+    /// program's own `extern "C"` `fmod` of the same signature is the same
+    /// import.
+    fn declare_runtime(&mut self, mir: &MirModule) -> Result<()> {
         for rt in RtFunc::ALL {
             let (params, ret) = rt.signature();
             let sig = self.make_signature(&params, ret);
@@ -258,6 +288,14 @@ impl<'m, M: ClModule> Codegen<'m, M> {
             .declare_function("nova_rt_str_new", Linkage::Import, &sig)
             .context("declaring nova_rt_str_new")?;
         self.runtime.insert("nova_rt_str_new", id);
+        if holds_a_float_remainder(mir) {
+            let sig = self.make_signature(&[MirTy::F64, MirTy::F64], MirTy::F64);
+            let id = self
+                .module
+                .declare_function(FMOD, Linkage::Import, &sig)
+                .context("declaring fmod")?;
+            self.runtime.insert(FMOD, id);
+        }
         Ok(())
     }
 
@@ -269,6 +307,19 @@ impl<'m, M: ClModule> Codegen<'m, M> {
     fn declare_externs(&mut self, mir: &MirModule) -> Result<()> {
         for ext in &mir.externs {
             let sig = self.make_signature(&ext.params, ext.ret);
+            // A float `%`'s `fmod` is declared first, as C's; one name
+            // cannot be imported under two signatures.
+            if ext.symbol == FMOD
+                && self.runtime.contains_key(FMOD)
+                && (ext.params.as_slice(), ext.ret)
+                    != ([MirTy::F64, MirTy::F64].as_slice(), MirTy::F64)
+            {
+                return Err(anyhow!(
+                    "float remainder (%) calls C's `fmod(Float, Float) -> Float`, which the \
+                     Cranelift backend cannot import beside this program's `extern \"C\"` \
+                     `fmod` of another signature"
+                ));
+            }
             let id = self
                 .module
                 .declare_function(&ext.symbol, Linkage::Import, &sig)
@@ -861,17 +912,21 @@ impl<'a, 'm, M: ClModule> Translator<'a, 'm, M> {
         r: Value,
     ) -> Result<Value> {
         use nova_hir::BinOp::*;
+        if matches!((class, op), (OperandClass::Float, Rem)) {
+            // No float remainder instruction: C's `fmod`, which
+            // `declare_runtime` imported for this module (6.3).
+            let fmod = self.rt(FMOD);
+            return self
+                .call_func_id(fmod, &[l, r])?
+                .ok_or_else(|| anyhow!("`fmod` returned no value"));
+        }
         let ins = self.builder.ins();
         let v = match (class, op) {
             (OperandClass::Float, Add) => ins.fadd(l, r),
             (OperandClass::Float, Sub) => ins.fsub(l, r),
             (OperandClass::Float, Mul) => ins.fmul(l, r),
             (OperandClass::Float, Div) => ins.fdiv(l, r),
-            (OperandClass::Float, Rem) => {
-                return Err(anyhow!(
-                    "float remainder (%) is not supported yet by the Cranelift backend"
-                ))
-            }
+            (OperandClass::Float, Rem) => unreachable!("a float `%` calls `fmod` above"),
             (OperandClass::Float, Eq) => ins.fcmp(FloatCC::Equal, l, r),
             (OperandClass::Float, Ne) => ins.fcmp(FloatCC::NotEqual, l, r),
             (OperandClass::Float, Lt) => ins.fcmp(FloatCC::LessThan, l, r),
diff --git a/crates/nova-codegen-llvm/src/lib.rs b/crates/nova-codegen-llvm/src/lib.rs
index f116dc40..9f90ba8b 100644
--- a/crates/nova-codegen-llvm/src/lib.rs
+++ b/crates/nova-codegen-llvm/src/lib.rs
@@ -691,9 +691,9 @@ impl<'a> FnEmit<'a> {
             (OperandClass::Float, Sub) => "fsub",
             (OperandClass::Float, Mul) => "fmul",
             (OperandClass::Float, Div) => "fdiv",
-            (OperandClass::Float, Rem) => {
-                bail!("float remainder (%) is not supported by the LLVM backend")
-            }
+            // C's `fmod`, which LLVM lowers it to a call of (6.3): the link
+            // provides it, `-lm` on Unix and the C runtime on Windows.
+            (OperandClass::Float, Rem) => "frem",
             (OperandClass::Float, _) => bail!("bitwise operators are not defined for Float"),
             (_, Add) => "add",
             (_, Sub) => "sub",
diff --git a/crates/nova-codegen-wasm/src/lib.rs b/crates/nova-codegen-wasm/src/lib.rs
index 2615f062..7a186f08 100644
--- a/crates/nova-codegen-wasm/src/lib.rs
+++ b/crates/nova-codegen-wasm/src/lib.rs
@@ -62,14 +62,18 @@ impl std::error::Error for Limit {}
 /// or loop, so a long function needs more than a default thread's.
 const STACK: usize = 256 << 20;
 
+/// The shim's host function a float `%` calls (6.3): `(f64, f64) -> f64`,
+/// JS's `%`.
+const FLOAT_REM: &str = "float_rem";
+
 /// What [`compile_module`] makes.
 #[derive(Debug)]
 pub struct Output {
     /// The module's bytes.
     pub wasm: Vec<u8>,
     /// The shim's functions it imports from `env`, by field name, in the
-    /// order of the module's imports: the runtime's, then std's
-    /// `extern "js"` functions, then `abort`.
+    /// order of the module's imports: the runtime's, then `float_rem` for a
+    /// float `%`, then std's `extern "js"` functions, then `abort`.
     pub imports: Vec<String>,
 }
 
@@ -141,6 +145,9 @@ struct Layout {
     yield_future: Option<u32>,
     /// The shim's `abort`, when the module imports it.
     abort: Option<u32>,
+    /// The shim's `float_rem`, when the module holds a float `%` (6.3):
+    /// apart from `hosts`, which `RtFunc` keys, since it is none.
+    float_rem: Option<u32>,
 }
 
 /// A poll function's type on WASM: `(state, ctx) -> status` (ADR 0039).
@@ -227,18 +234,28 @@ fn compile(mir: &Module) -> Result<Output> {
         indirect: HashMap::new(),
         yield_future: None,
         abort: None,
+        float_rem: None,
     };
     let (data, literals) = literal_data(mir);
     layout.heap_base = i64::from(DATA_BASE) + data.len() as i64;
     layout.literals = literals;
 
     // The host functions the program calls, in first-use order; whether it
-    // builds a yield future, polls one, or aborts.
+    // builds a yield future, polls one, aborts, or takes a float `%`.
     let mut host_order: Vec<RtFunc> = Vec::new();
     let (mut yields, mut polls, mut aborts, mut calls) = (false, false, false, false);
+    let mut rems = false;
     for f in &mir.functions {
         for b in &f.blocks {
             for s in &b.stmts {
+                rems |= matches!(
+                    s,
+                    Stmt::Bin {
+                        op: BinOp::Rem,
+                        class: OperandClass::Float,
+                        ..
+                    }
+                );
                 if let Stmt::Mem { op, .. } = s {
                     polls |= *op == MemOp::Poll;
                     aborts |= *op == MemOp::Abort;
@@ -276,6 +293,16 @@ fn compile(mir: &Module) -> Result<Output> {
         layout.hosts.insert(*func, i as u32);
         import_names.push(name.to_string());
     }
+    // A float `%` calls the shim's `float_rem`, JS's `%`, which is C's
+    // `fmod`: WebAssembly has no `f64` remainder (6.3). After the runtime's
+    // host functions, before std's `extern "js"` ones; only when needed, so
+    // a program without one gets the same `app.wasm` and `app.js`.
+    if rems {
+        let ty = types.of(vec![ValType::F64, ValType::F64], vec![ValType::F64]);
+        imports.import("env", FLOAT_REM, EntityType::Function(ty));
+        layout.float_rem = Some(import_names.len() as u32);
+        import_names.push(FLOAT_REM.to_string());
+    }
     // std's `extern "js"` functions, which MIR calls by their symbols
     // (spec 4.2 §3.1). A C function cannot reach here: the resolver refuses
     // an `extern` block of a user's on WASM.
@@ -852,7 +879,14 @@ impl<'a> FnLower<'a> {
             } => {
                 self.get(*lhs);
                 self.get(*rhs);
-                self.out.push(bin(*op, *class)?);
+                if matches!((class, op), (OperandClass::Float, BinOp::Rem)) {
+                    let rem = self.layout.float_rem.ok_or_else(|| {
+                        anyhow!("a float `%`, but the module does not import `float_rem`")
+                    })?;
+                    self.out.push(I::Call(rem));
+                } else {
+                    self.out.push(bin(*op, *class)?);
+                }
                 self.set(*dst);
             }
             Stmt::Neg { dst, class, src } => {
@@ -1280,9 +1314,7 @@ fn bin(op: BinOp, class: OperandClass) -> Result<I<'static>> {
         (OperandClass::Float, Sub) => I::F64Sub,
         (OperandClass::Float, Mul) => I::F64Mul,
         (OperandClass::Float, Div) => I::F64Div,
-        (OperandClass::Float, Rem) => {
-            bail!("float remainder (%) is not supported yet by the WASM backend")
-        }
+        (OperandClass::Float, Rem) => bail!("a float `%` calls `float_rem`, not an instruction"),
         (OperandClass::Float, Eq) => I::F64Eq,
         (OperandClass::Float, Ne) => I::F64Ne,
         (OperandClass::Float, Lt) => I::F64Lt,
diff --git a/crates/nova-codegen-wasm/src/shim.rs b/crates/nova-codegen-wasm/src/shim.rs
index 0a5fd8ec..f68cda20 100644
--- a/crates/nova-codegen-wasm/src/shim.rs
+++ b/crates/nova-codegen-wasm/src/shim.rs
@@ -74,6 +74,8 @@ fn host(name: &str) -> Result<&'static str> {
         "str_to_float" => "  str_to_float: (s) => floatFrom(text(s)),\n",
         "str_is_float" => "  str_is_float: (s) => (FLOAT_TEXT.test(text(s)) ? 1 : 0),\n",
         "float_to_bits" => "  float_to_bits: (v) => floatBits(v),\n",
+        // A float `%` (6.3): JS's `%` is C's `fmod`.
+        "float_rem" => "  float_rem: (a, b) => a % b,\n",
         "str_to_upper" => "  str_to_upper: (s) => string(text(s).toUpperCase()),\n",
         "str_to_lower" => "  str_to_lower: (s) => string(text(s).toLowerCase()),\n",
         "int_hash_seed" => "  int_hash_seed: () => hashSeed(),\n",
diff --git a/selfhost/src/emit_ll.nova b/selfhost/src/emit_ll.nova
index 4493a23d..dfbf8d1b 100644
--- a/selfhost/src/emit_ll.nova
+++ b/selfhost/src/emit_ll.nova
@@ -612,7 +612,7 @@ impl FnEmit {
                 OpSub => "fsub"
                 OpMul => "fmul"
                 OpDiv => "fdiv"
-                OpRem => return Err("float remainder (%) is not supported by the LLVM backend")
+                OpRem => "frem"
                 _ => return Err("bitwise operators are not defined for Float")
             }
         } else {
````

- [ ] **Step 4: Run.** The build, `S` in three runs (prefix `s2`) and `SH >
  "$P/exec63/sh-2.txt" 2>&1` with its build, as the Conventions' blocks
  write them, with this step's labels. Expected: `1315 1 8` (143 s), `2 0
  0`, `1554 0 1` (212 s): `2871 1 9 116`; `SH` 71 passed, 3 ignored, in
  about 215 s (215.46 s). The replay's lowest reading, 6,890 MiB, came
  right after this third run, which began at 9,291: then `python3
  "$P/exec63/dedup.py"` (it removed 11 older executables, 6,917 to 7,594
  MiB) and `cleantmp` (9,995). Here too, if the reading after the third
  run is under 7,000 MiB, run `dedup.py` then; under 6,451 is a stop
  (Global Constraints). Then `cleantmp`.
- [ ] **Step 5: The checks,** as Task 1, Step 5, with this step's labels.
  Expected: each clean.
- [ ] **Step 6: Commit.** `git add -A`; `git status --short` lists 3 `A`,
  12 `M` and 1 `R` (`ll_a_float_remainder_errs.nova` to
  `ll_a_float_remainder.nova`, as git pairs a removed file with an added
  one); `git commit -F "$P/exec63/msg-63-t2.txt"`. `git diff --stat bd8d8457 HEAD -- . ':(exclude)docs/superpowers'` prints nothing.

### Task 3: std's bodies see std's impls alone, in S0 and N, and the fallback goes

**Files:** create `tests/runtime/std_bodies_keep_their_impls.nova` and
`.stdout`; modify `crates/nova-typeck/src/check.rs`, `check/fixes.rs`,
`check/items.rs` and `lib.rs`; `crates/nova-driver/src/lib.rs` (the
fallback and its trigger go, the guard's test); `selfhost/src/typeck.nova`,
`typeck_call.nova`, `typeck_method.nova`, `fixes.nova`, `main.nova` and
`typeck_tests.nova`; `run_tests.rs`, `selfhost.rs` (P4's check, ruling
(d)), `wasm_tests.rs` and `index_complete.rs`.

- [ ] **Step 1: The message.**

```sh
cat > "$P/exec63/msg-63-t3.txt" <<'EOF'
typeck: std's bodies see std's impls alone, in S0 and N, and the fallback goes

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

- [ ] **Step 2: The tests, and their failure.** `patch_block t3-tests`
  (the block below), then, each a command of its own:

  ```sh
  dfchk "Task 3 Step 2, before the build"
  cargo build --locked --workspace
  cargo test --locked --workspace --no-run > "$P/exec63/t3-fail.txt" 2>&1; echo "exit $?"
  grep -E '^error(\[E[0-9]+\])?:' "$P/exec63/t3-fail.txt" | sort | uniq -c
  cleantmp; dfchk "Task 3 Step 2, before the guard"
  S --exclude nova-typeck --lib -- resolution_dumps > "$P/exec63/t3-guard.txt" 2>&1; echo "exit $?"
  grep '^test .*resolution_dumps.* \(ok\|FAILED\)$' "$P/exec63/t3-guard.txt"
  cleantmp; dfchk "Task 3 Step 2, before the integration tests"
  S --test run_tests --test index_complete --test wasm_tests -- std_bodies every_name left_out > "$P/exec63/t3-int.txt" 2>&1; echo "exit $?"
  grep '^test result' "$P/exec63/t3-int.txt" | awk '{p += $4; f += $6; i += $8; n += 1} END {print p, f, i, n}'; grep '^test .* FAILED$' "$P/exec63/t3-int.txt"
  grep -c 'E0015.* ambiguous method call `flush`' "$P/exec63/t3-int.txt"
  ```

  then `SH > "$P/exec63/sh-3t.txt" 2>&1` with its build, and `grep '^test
  .* FAILED$' "$P/exec63/sh-3t.txt"`. Expected: the build `Finished`;
  `exit 101` and exactly:

  ```
        1 error: could not compile `nova-typeck` (lib test) due to 6 previous errors
        4 error[E0308]: mismatched types
        1 error[E0609]: no field `closures` on type `Option<items::Checked>`
        1 error[E0609]: no field `std_closures` on type `Option<items::Checked>`
  ```

  then `exit 0` and the four `resolution_dumps` tests `ok`, the guard
  `std_checked_once_dumps_what_std_checked_for_each_program_dumps` among
  them: it passes here because the fallback still sends std's probes to
  the full check (decision 28; mutants F1 to F4 and F14 show its red);
  then `exit 101`, `3 2 0 3`, `std_bodies_keep_their_impls_runs` (E0015,
  `flush` ambiguous inside `<std/ui.ssr>`) and
  `every_name_in_the_corpora_is_indexed` (the golden does not check
  cleanly) FAILED, and a count of at least `1`; `SH` `71 passed; 1 failed;
  3 ignored` (202.93 s): `the_selfhost_tests_pass` (N's own: 119 passed, 1
  failed, `std_bodies_see_stds_impls_alone`). **P4's check,**
  `n_checks_stds_bodies_beside_a_programs_impls_as_s0_does`, **passes
  here:** it compares N's full check with S0's, and both have the bug
  until Step 3 (ruling (d)); mutants F8 to F11 and F15 show its red (Task
  10, Step 5).

<!-- patch t3-tests -->
````diff
diff --git a/crates/nova-cli/tests/run_tests.rs b/crates/nova-cli/tests/run_tests.rs
index cc661dc9..c3f634da 100644
--- a/crates/nova-cli/tests/run_tests.rs
+++ b/crates/nova-cli/tests/run_tests.rs
@@ -12931,6 +12931,16 @@ fn float_remainder_runs() {
     golden_three_ways("float_remainder", false);
 }
 
+/// std's bodies see std's impls alone (6.3): a trait of the program's own
+/// on `Stdout` with a `flush`, as `Write`'s, which `ui::ssr`'s body calls
+/// on `stdout()`, no longer E0015 inside std, the program's `flush` its own,
+/// under `nova run` and `nova build`; `release_golden_suite` builds it with
+/// `--release`.
+#[test]
+fn std_bodies_keep_their_impls_runs() {
+    golden_three_ways("std_bodies_keep_their_impls", false);
+}
+
 /// `iter` and `slice` on arrays, and `Vec`'s `to_array`, `from_array`, `at`
 /// and `last` (5.0 spec §5.5), also under GC stress.
 #[test]
diff --git a/crates/nova-cli/tests/selfhost.rs b/crates/nova-cli/tests/selfhost.rs
index e105c724..41e70684 100644
--- a/crates/nova-cli/tests/selfhost.rs
+++ b/crates/nova-cli/tests/selfhost.rs
@@ -8114,6 +8114,56 @@ fn n_build_and_check_answer_as_s0_does() {
     );
 }
 
+/// N's full `check`, with std, answers as S0's does on each `std_bodies_*`
+/// case of `cases/check/` (6.3, ADR 0065 §7), the case copied alone into a
+/// fresh directory and compared as [`n_build_and_check_answer_as_s0_does`]
+/// compares its cases. The differential's dumps of these cases take the
+/// shared path, so N's full check of them is seen here alone: without the
+/// filter, N's `find_assoc_fns` and `find_trait_assoc_fns` give E0015
+/// inside std on two of them.
+#[test]
+fn n_checks_stds_bodies_beside_a_programs_impls_as_s0_does() {
+    let n = selfhost();
+    let under = fresh_dir("std-bodies-check");
+    let home = under.join("home");
+    std::fs::create_dir_all(&home).expect("create $NOVA_HOME");
+    let cases = root().join("crates/nova-cli/tests/selfhost/cases/check");
+    let mut names: Vec<String> = std::fs::read_dir(&cases)
+        .expect("read cases/check")
+        .map(|entry| entry.expect("a directory entry").file_name())
+        .map(|name| name.to_string_lossy().into_owned())
+        .filter(|name| name.starts_with("std_bodies_") && name.ends_with(".nova"))
+        .collect();
+    names.sort();
+    let std_dir = root().join("std").to_string_lossy().into_owned();
+    let mut failures = Vec::new();
+    for name in &names {
+        let dir = under.join(name.trim_end_matches(".nova"));
+        std::fs::create_dir_all(&dir).expect("create a case's directory");
+        std::fs::copy(cases.join(name), dir.join(name)).expect("copy a case");
+        let before = files_under(&dir);
+        let s0_args = ["check".to_string(), name.clone()];
+        let n_args = [&s0_args[..], &["--std".to_string(), std_dir.clone()]].concat();
+        let result = probe_side(&nova(), &s0_args, &dir, &home, &[], &[], &before).and_then(|s0| {
+            let n_run = probe_side(n, &n_args, &dir, &home, &[], &[], &before)?;
+            Ok(probe_difference(Expect::Same, &s0, &n_run, cfg!(windows))
+                .map(|why| format!("{why}\n{}{}", shown("S0", &s0), shown("N", &n_run))))
+        });
+        if let Some(why) = result.unwrap_or_else(Some) {
+            failures.push(format!("{name}: {why}"));
+        }
+    }
+    let _ = std::fs::remove_dir_all(&under);
+    assert_eq!(names.len(), 14, "the std_bodies_ cases: {names:?}");
+    assert!(
+        failures.is_empty(),
+        "{} of {} cases differ:\n\n{}",
+        failures.len(),
+        names.len(),
+        failures.join("\n\n")
+    );
+}
+
 /// The probe cases that run `clang`, the runtime and `cc` (spec 5.5b
 /// §6.3), each with the runtime both sides link given as
 /// `NOVA_RUNTIME_LIB` where it does not name its own: success, with `-o`
diff --git a/crates/nova-cli/tests/wasm_tests.rs b/crates/nova-cli/tests/wasm_tests.rs
index e69c70e8..5587551b 100644
--- a/crates/nova-cli/tests/wasm_tests.rs
+++ b/crates/nova-cli/tests/wasm_tests.rs
@@ -3006,6 +3006,7 @@ const LEFT_OUT: &[(&str, &str)] = &[
     ("process_env", "std/fs, std/process"),
     ("process_exit", "std/io, std/process"),
     ("process_run", "std/fs, std/io, std/process"),
+    ("std_bodies_keep_their_impls", "std/io"),
 ];
 
 /// Every program in `tests/runtime/` is in the gate or left out, once, and
diff --git a/crates/nova-driver/src/lib.rs b/crates/nova-driver/src/lib.rs
index 9ec17d16..0e4ada33 100644
--- a/crates/nova-driver/src/lib.rs
+++ b/crates/nova-driver/src/lib.rs
@@ -2047,11 +2047,12 @@ mod resolution_dumps {
     /// checking std again for each program dumps, byte for byte, under
     /// `check`, for the WASM target and under test mode: on the corpus and
     /// the cases of each mode, in their order and again in reverse, so that
-    /// nothing a program leaves in the shared state reaches the next. A
-    /// program that implements
-    /// something on a type it does not own is checked in full, which the
-    /// cases `std_bodies_*` (the research's probes) must take; the roots
-    /// that take it are listed. Natively, the MIR dumps too, after the
+    /// nothing a program leaves in the shared state reaches the next. Every
+    /// root takes the shared path, the cases `std_bodies_*` (the research's
+    /// probes) among them, which implement something on a type they do not
+    /// own and took the full check until std's bodies saw std's impls alone
+    /// (6.3, ADR 0065): their comparison with the full check is what holds
+    /// that fix. Natively, the MIR dumps too, after the
     /// async transform and before it (5.4, spec 5.4 §5): std's checked
     /// functions spliced into each program's shared check lower as the
     /// full check's module does, from the same check as each root's HIR
@@ -2078,30 +2079,28 @@ mod resolution_dumps {
                         // The full check of each root, which keeps nothing from
                         // one root to the next, in parts on threads of their own,
                         // beside the shared path's two passes in turn.
-                        let (unshared, (forward, backward, fallbacks)) =
-                            std::thread::scope(|inner| {
-                                let parts: Vec<_> = roots
-                                    .chunks(roots.len().div_ceil(3).max(1))
-                                    .map(|part| {
-                                        inner.spawn(move || {
-                                            dump_all(&HirDumps::unshared(*target, *test), part)
-                                        })
+                        let (unshared, (forward, backward)) = std::thread::scope(|inner| {
+                            let parts: Vec<_> = roots
+                                .chunks(roots.len().div_ceil(3).max(1))
+                                .map(|part| {
+                                    inner.spawn(move || {
+                                        dump_all(&HirDumps::unshared(*target, *test), part)
                                     })
-                                    .collect();
-                                let shared = HirDumps::new(*target, *test);
-                                assert!(shared.shared, "std is shared");
-                                let forward = dump_all(&shared, roots);
-                                let fallbacks = shared.fallbacks();
-                                let reversed: Vec<std::path::PathBuf> =
-                                    roots.iter().rev().cloned().collect();
-                                let mut backward = dump_all(&shared, &reversed);
-                                backward.reverse();
-                                let unshared: Vec<_> = parts
-                                    .into_iter()
-                                    .flat_map(|p| p.join().expect("a part's thread"))
-                                    .collect();
-                                (unshared, (forward, backward, fallbacks))
-                            });
+                                })
+                                .collect();
+                            let shared = HirDumps::new(*target, *test);
+                            assert!(shared.shared, "std is shared");
+                            let forward = dump_all(&shared, roots);
+                            let reversed: Vec<std::path::PathBuf> =
+                                roots.iter().rev().cloned().collect();
+                            let mut backward = dump_all(&shared, &reversed);
+                            backward.reverse();
+                            let unshared: Vec<_> = parts
+                                .into_iter()
+                                .flat_map(|p| p.join().expect("a part's thread"))
+                                .collect();
+                            (unshared, (forward, backward))
+                        });
                         for (i, r) in roots.iter().enumerate() {
                             assert_eq!(
                                 forward[i],
@@ -2136,20 +2135,15 @@ mod resolution_dumps {
                         // Natively the MIR dumps are compared too, whatever
                         // `wanted` says: most programs lower, each package
                         // module that does not run says so, and MIR's cases
-                        // are among the roots, some taking the full check.
+                        // are among the roots.
                         let not_run = unshared
                             .iter()
                             .filter(|d| d.as_ref().is_ok_and(|d| holds(&d.mir, "(Mir runs=false)")))
                             .count();
-                        let mir_fallbacks = fallbacks
-                            .iter()
-                            .filter(|f| f.components().any(|c| c.as_os_str() == "mir"))
-                            .count();
                         if *target == Target::Native && !*test {
                             assert!(
-                                lowered >= 500 && not_run >= 100 && mir_fallbacks >= 8,
-                                "{target:?}: {lowered} lower, {not_run} do not run, \
-                                 {mir_fallbacks} of MIR's cases take the full check"
+                                lowered >= 500 && not_run >= 100,
+                                "{target:?}: {lowered} lower, {not_run} do not run"
                             );
                         } else {
                             assert_eq!(lowered, 0);
@@ -2161,18 +2155,17 @@ mod resolution_dumps {
                                     .is_some_and(|n| n.to_string_lossy().starts_with("std_bodies_"))
                             })
                             .collect();
-                        for probe in &probes {
-                            assert!(fallbacks.contains(probe), "{}", probe.display());
+                        // The 14 probes, and the golden program
+                        // `std_bodies_keep_their_impls`, are among the native
+                        // roots, compared with the full check like every other.
+                        if *target == Target::Native && !*test {
+                            assert_eq!(probes.len(), 15, "{probes:?}");
                         }
-                        let root = repository();
-                        let shown: Vec<String> = fallbacks
-                            .iter()
-                            .map(|f| f.strip_prefix(&root).unwrap_or(f).display().to_string())
-                            .collect();
                         eprintln!(
-                            "{target:?} {test}: {} roots take the full check: {shown:?}; \
-                             {lowered} lower, {not_run} do not run",
-                            shown.len()
+                            "{target:?} {test}: {} roots on the shared path, {} of them \
+                             probes; {lowered} lower, {not_run} do not run",
+                            roots.len(),
+                            probes.len()
                         );
                         (roots.len(), checked)
                     })
diff --git a/crates/nova-driver/tests/index_complete.rs b/crates/nova-driver/tests/index_complete.rs
index dab37dc5..6ac4e7b3 100644
--- a/crates/nova-driver/tests/index_complete.rs
+++ b/crates/nova-driver/tests/index_complete.rs
@@ -253,8 +253,9 @@ fn every_name_in_the_corpora_is_indexed() {
     // 168 after `char_and_bytes`; 170 after `string_builder` and
     // `string_builder_million`; 172 after `parse_numbers` and `float_bits`;
     // 173 after `ordered_map`; 175 after `process_run` and `process_env`;
-    // 186 after 6.3 added `extern_libm`, 187 after `float_remainder`.
-    assert_eq!(programs.len(), 187, "{programs:#?}");
+    // 186 after 6.3 added `extern_libm`, 187 after `float_remainder`, 188
+    // after `std_bodies_keep_their_impls`.
+    assert_eq!(programs.len(), 188, "{programs:#?}");
     let mut files = 0;
     let mut failures: Vec<String> = Vec::new();
     for (k, path) in programs.iter().enumerate() {
@@ -285,8 +286,9 @@ fn every_name_in_the_corpora_is_indexed() {
     // modules 07-fullstack-blog's client reaches from its `main.nova` (not
     // the server's 4, which only `server.nova` and `lib.nova` reach), and
     // native std's 22, `std/ui/ssr` among them; 220 after 6.3 added
-    // `extern_libm`, 221 after `float_remainder`.
-    assert_eq!(files, 221);
+    // `extern_libm`, 221 after `float_remainder`, 222 after
+    // `std_bodies_keep_their_impls`.
+    assert_eq!(files, 222);
     failures.sort();
     failures.dedup();
     assert!(
diff --git a/crates/nova-typeck/src/check/items.rs b/crates/nova-typeck/src/check/items.rs
index f16375b1..a6c57bc1 100644
--- a/crates/nova-typeck/src/check/items.rs
+++ b/crates/nova-typeck/src/check/items.rs
@@ -1208,19 +1208,35 @@ mod tests {
 
     /// The shared path checks a program's own bodies alone and dumps what
     /// the full check dumps, std's closures after the program's (5.3b, spec
-    /// 5.3 §4.1, §4.5); a program that implements anything on a type it
-    /// does not own, a std record or a primitive, takes the full check, and
-    /// one whose impls are on its own types does not; std whose bodies give
-    /// a diagnostic, with clean items, is not shareable.
+    /// 5.3 §4.1, §4.5), whatever the program implements and on what type
+    /// (6.3, ADR 0065): std's bodies see std's impls alone, so a program's
+    /// impl on a std record or sum, a primitive or arrays, which took the
+    /// full check until 6.3, neither gives std's bodies a diagnostic in the
+    /// full check (the dumps would differ) nor binds one of their calls to
+    /// the program's method (the modules, std's functions spliced into the
+    /// shared check's, would). Among them the two programs of ADR 0056 §4:
+    /// a trait of the program's own on `Stdout` with std's `flush`, which
+    /// made `ui::ssr`'s `stdout().flush()` ambiguous (E0015), and an
+    /// inherent `flush` on it, which took that call over; and an inherent
+    /// method of another type on a record of std's whose trait method of
+    /// that name a std body calls (E0010 in that body until 6.3). std whose
+    /// bodies give a diagnostic, with clean items, is not shareable.
     #[test]
     fn shared_bodies_check_what_the_full_check_does() {
         let extra = (
             "$std.zz",
             "pub record Zr { n: Int }
+pub trait Zt {
+    fn zm(self) -> Int
+}
+impl Zt for Zr {
+    fn zm(self) -> Int { self.n }
+}
 pub fn zz(x: Int) -> Int {
     \
              Some(x).map(|y| y + 1).unwrap_or(0)
 }
+pub fn zcall(z: Zr) -> Int { z.zm() }
 ",
         );
         let std = std_with(Some(extra));
@@ -1229,31 +1245,21 @@ pub fn zz(x: Int) -> Int {
         let options = CheckOptions::default();
         let items = SharedItems::new(&alone.file, &alone.definitions, &options);
         assert!(items.shareable());
-        for (program, takes_full) in [
-            (
-                "fn main() {\n    let f = |x: Int| x * 2\n    let g = zz\n    \
-                 println(\"${f(2)} ${g(1)}\")\n}\n",
-                false,
-            ),
-            (
-                "record Mine { x: Int }\nimpl Mine {\n    fn m(self) -> Int { \"s\" }\n}\n\
-                 trait T {\n    fn t(self) -> Int\n}\nimpl T for Mine {\n    \
-                 fn t(self) -> Int { 1 }\n}\nfn main() {}\n",
-                false,
-            ),
-            (
-                "impl Zr {\n    fn m(self) -> Int { 1 }\n}\nfn main() {}\n",
-                true,
-            ),
-            (
-                "trait T {\n    fn t(self) -> Int\n}\nimpl T for Int {\n    \
-                 fn t(self) -> Int { 1 }\n}\nfn main() {}\n",
-                true,
-            ),
-            (
-                "impl<T> [T] {\n    fn m(self) -> Int { 1 }\n}\nfn main() {}\n",
-                true,
-            ),
+        for program in [
+            "fn main() {\n    let f = |x: Int| x * 2\n    let g = zz\n    \
+             println(\"${f(2)} ${g(1)}\")\n}\n",
+            "record Mine { x: Int }\nimpl Mine {\n    fn m(self) -> Int { \"s\" }\n}\n\
+             trait T {\n    fn t(self) -> Int\n}\nimpl T for Mine {\n    \
+             fn t(self) -> Int { 1 }\n}\nfn main() {}\n",
+            "impl Zr {\n    fn m(self) -> Int { 1 }\n}\nfn main() {}\n",
+            "trait T {\n    fn t(self) -> Int\n}\nimpl T for Int {\n    \
+             fn t(self) -> Int { 1 }\n}\nfn main() {}\n",
+            "impl<T> [T] {\n    fn m(self) -> Int { 1 }\n}\nfn main() {}\n",
+            "trait Mine {\n    fn flush(self) -> Int\n}\nimpl Mine for Stdout {\n    \
+             fn flush(self) -> Int { 0 }\n}\nfn main() {}\n",
+            "async fn mine() -> Result<(), IoError> { Ok(()) }\nimpl Stdout {\n    \
+             fn flush(self) -> Future<Result<(), IoError>> { mine() }\n}\nfn main() {}\n",
+            "impl Zr {\n    fn zm(self) -> String { \"s\" }\n}\nfn main() {}\n",
         ] {
             let ast = parse(program);
             let sources = [ModuleSource::new("main", &ast)];
@@ -1264,23 +1270,25 @@ pub fn zz(x: Int) -> Int {
                 nova_resolver::resolve_program_with_shared_std_for_check(&sources, &shared_std);
             let shared_checked =
                 check_program_shared(&shared.file, &shared.definitions, &options, &items);
-            assert_eq!(shared_checked.is_none(), takes_full, "{program}");
             let text = shown(&full, &full_checked);
             assert!(text.contains("(Function u"), "{text}");
-            if let Some(shared_checked) = shared_checked {
-                assert_eq!(text, shown(&shared, &shared_checked), "{program}");
-                let lifted = |c: &Checked| {
-                    let defs = full.definitions.defs().len() as u32;
-                    c.functions()
-                        .iter()
-                        .filter(|f| f.def_id.0 >= defs)
-                        .map(|f| f.def_id.0)
-                        .collect::<Vec<u32>>()
-                };
-                let (all, own) = (lifted(&full_checked), lifted(&shared_checked));
-                assert!(all.len() > own.len(), "{all:?} {own:?}");
-                assert_eq!(all[..own.len()], own[..]);
-            }
+            assert_eq!(text, shown(&shared, &shared_checked), "{program}");
+            let lifted = |c: &Checked| {
+                let defs = full.definitions.defs().len() as u32;
+                c.functions()
+                    .iter()
+                    .filter(|f| f.def_id.0 >= defs)
+                    .map(|f| f.def_id.0)
+                    .collect::<Vec<u32>>()
+            };
+            let (all, own) = (lifted(&full_checked), lifted(&shared_checked));
+            assert!(all.len() > own.len(), "{all:?} {own:?}");
+            assert_eq!(all[..own.len()], own[..]);
+            assert_eq!(
+                format!("{:?}", shared_module(shared_checked, &items)),
+                format!("{:?}", full_checked.into_module()),
+                "{program}"
+            );
         }
 
         // A program's closures print alike whatever std's size: std's one
@@ -1365,8 +1373,7 @@ pub fn zz(x: Int) -> Int {
             );
             let shared =
                 nova_resolver::resolve_program_with_shared_std_for_check(&sources, &shared_std);
-            let checked = check_program_shared(&shared.file, &shared.definitions, &options, &items)
-                .expect("the shared path checks it");
+            let checked = check_program_shared(&shared.file, &shared.definitions, &options, &items);
             own_lifted.push(checked.std_closures - checked.closures);
             let spliced = shared_module(checked, &items);
             assert_eq!(
diff --git a/selfhost/src/typeck_tests.nova b/selfhost/src/typeck_tests.nova
index 273e299b..96afffc9 100644
--- a/selfhost/src/typeck_tests.nova
+++ b/selfhost/src/typeck_tests.nova
@@ -358,55 +358,52 @@ fn an_impls_type_is_shown_with_its_own_parameter_names() {
     assert_eq(display_ty(TyTuple(tys([TyInt])), c.defs), "(Int,)")
 }
 
-// The program `source`, the module `main`, checked on the shared path
-// (5.3b, ADR 0056 §4) against a std of one module, `$std.zz`, which holds a
-// record and an impl on it: std shared as `share_items` shares it, the
-// program resolved with std's definitions after its own and its items
-// checked against std's tables, std's impl among them.
-fn check_shared(source: String) -> Checker {
-    let zz = std_module(
-        "$std.zz",
-        std_label("$std.zz"),
-        "pub record Zr { n: Int }\nimpl Zr {\n    pub fn get(self) -> Int { self.n }\n}\n",
-    )
+// The program `source`, the module `main`, checked in full, std's bodies
+// too, against a std of one module, `$std.zz`, which holds a record, a
+// trait with an impl on the record, and a body that calls the trait's
+// method on the record.
+fn check_full_against_zz(source: String) -> Checker {
+    let zz_text = "pub record Zr { n: Int }\npub trait Zt {\n    fn zm(self) -> Int\n}\nimpl Zt for Zr {\n    fn zm(self) -> Int { self.n }\n}\npub fn zcall(z: Zr) -> Int { z.zm() }\n"
+    let zz = std_module("$std.zz", std_label("$std.zz"), zz_text)
     let std_set = StdSet {
         modules: Vec::from_array([zz]),
         natives: Vec::new(),
         builtins: builtin_table(),
     }
-    let shared = share_std(CompileTargetNative, std_set)
-    if !shared.shareable { panic("std does not resolve alone") }
-    let mut std_texts: Vec<Option<String>> = Vec::new()
-    std_texts.push(None)
-    let alone = shared.alone
-    let items = share_items(alone.items, alone.definitions, Vec::from_array([zz.label]), std_texts)
-    if !items.shareable { panic("std's items or bodies give a diagnostic") }
     let (tokens, _) = lex(source)
     let (file, errors) = parse(tokens)
     if !errors.is_empty() { panic("a test source does not parse") }
     let mut m = module_source("main", "main", file)
     m.text = Some(source)
-    let r = resolve_program_shared_for_check(Vec::from_array([m]), shared)
+    let r = resolve_program_for(CompileTargetNative, Vec::from_array([m]), std_set)
     if !r.diagnostics.is_empty() {
         panic("a test source does not resolve: ${r.diagnostics.at(0).message}")
     }
     let mut texts: Vec<Option<String>> = Vec::new()
     texts.push(Some(source))
-    texts.push(None)
-    check_items_shared(r.items, r.definitions, Vec::from_array(["main", zz.label]), texts, items)
+    texts.push(Some(zz_text))
+    let mut c = check_items(r.items, r.definitions, Vec::from_array(["main", zz.label]), texts)
+    c.check_bodies(r.newline_splits)
+    c
 }
 
-// The shared path's trigger counts the program's impls alone: an impl on
-// its own record keeps the shared path, though std's tables hold an impl
-// on a record of std's; one on a primitive takes the full check (S0's
-// `shared_bodies_check_what_the_full_check_does`).
+// std's bodies see std's impls alone (6.3, ADR 0065; S0's
+// `shared_bodies_check_what_the_full_check_does`): a program's inherent
+// method on a record of std's, of the name of the trait method a std body
+// calls on it, does not take that call over, which would make the body's
+// `Int` a `String` (E0010 in std); a trait of the program's own on it with
+// that method does not make the call ambiguous (E0015 in std). The
+// program's own diagnostics stay.
 @test
-fn only_an_impl_on_a_type_the_program_does_not_own_takes_the_full_check() {
-    let own = check_shared(
-        "record Mine { x: Int }\nimpl Mine {\n    fn m(self) -> Int { 1 }\n}\nfn main() {}\n",
+fn std_bodies_see_stds_impls_alone() {
+    let inherent = check_full_against_zz(
+        "impl Zr {\n    fn zm(self) -> String { \"s\" }\n}\nfn main() {}\n",
+    )
+    assert_eq(messages(inherent), "")
+    let mine = check_full_against_zz(
+        "trait Mine {\n    fn zm(self) -> Int\n}\nimpl Mine for Zr {\n    fn zm(self) -> Int { 0 }\n}\nfn main() {}\n",
     )
-    assert(own.impls.len() == 2, "${own.impls.len()} impls: the program's and std's")
-    assert(!own.implements_on_a_type_it_does_not_own(), "an impl on its own record")
-    let int = check_shared("impl Int {\n    fn m(self) -> Int { 1 }\n}\nfn main() {}\n")
-    assert(int.implements_on_a_type_it_does_not_own(), "an impl on a primitive")
+    assert_eq(messages(mine), "")
+    let own = check_full_against_zz("impl Zr {\n    fn zm(self) -> String { 1 }\n}\nfn main() {}\n")
+    assert(messages(own).starts_with("E0010 "), messages(own))
 }
diff --git a/tests/runtime/std_bodies_keep_their_impls.nova b/tests/runtime/std_bodies_keep_their_impls.nova
new file mode 100644
index 00000000..ac643eba
--- /dev/null
+++ b/tests/runtime/std_bodies_keep_their_impls.nova
@@ -0,0 +1,20 @@
+// std's bodies see std's impls alone (6.3): a trait of the program's own
+// on std's `Stdout`, with a method named as `Write`'s `flush`, which
+// `ui::ssr`'s `stdout().flush()` calls. Until 6.3 every command failed with
+// E0015 inside std, whose call then had two candidates; std's call keeps
+// `Write::flush`, and the program's `flush` is its own, reached here
+// through the bound.
+
+trait Mine {
+    fn flush(self) -> Int
+}
+
+impl Mine for Stdout {
+    fn flush(self) -> Int { 7 }
+}
+
+fn call<T: Mine>(x: T) -> Int { x.flush() }
+
+fn main() {
+    println("${call(stdout())}")
+}
diff --git a/tests/runtime/std_bodies_keep_their_impls.stdout b/tests/runtime/std_bodies_keep_their_impls.stdout
new file mode 100644
index 00000000..7f8f011e
--- /dev/null
+++ b/tests/runtime/std_bodies_keep_their_impls.stdout
@@ -0,0 +1 @@
+7
````

- [ ] **Step 3: The code.** `patch_block t3-code` (the block below).

<!-- patch t3-code -->
````diff
diff --git a/crates/nova-driver/src/lib.rs b/crates/nova-driver/src/lib.rs
index 0e4ada33..c9d3fdd5 100644
--- a/crates/nova-driver/src/lib.rs
+++ b/crates/nova-driver/src/lib.rs
@@ -334,16 +334,13 @@ struct Front<'a> {
 /// the bodies. std is parsed, resolved, its items collected
 /// and its bodies checked once, and each program reads std's tables
 /// rebased past its own ([`nova_typeck::check_program_shared`]), its own
-/// bodies alone checked; should std alone give a diagnostic or hold a test,
-/// every program is checked in full, and so is a program that implements
-/// anything on a type it does not own
-/// ([`nova_typeck::implements_on_a_type_it_does_not_own`]).
+/// bodies alone checked, whatever it implements on whatever type, since
+/// std's bodies see std's impls alone (6.3); should std alone give a
+/// diagnostic or hold a test, every program is checked in full.
 pub struct HirDumps {
     front: ResolutionDumps,
     items: nova_typeck::SharedItems,
     shared: bool,
-    /// The roots the shared path handed to the full check, in order.
-    fallbacks: std::sync::Mutex<Vec<std::path::PathBuf>>,
 }
 
 impl HirDumps {
@@ -366,7 +363,6 @@ impl HirDumps {
             front,
             items,
             shared,
-            fallbacks: std::sync::Mutex::new(Vec::new()),
         }
     }
 
@@ -379,13 +375,6 @@ impl HirDumps {
         }
     }
 
-    /// The roots whose check the shared path handed to the full one
-    /// because they implement something on a type they do not own, in the
-    /// order they were dumped.
-    pub fn fallbacks(&self) -> Vec<std::path::PathBuf> {
-        self.fallbacks.lock().map(|f| f.clone()).unwrap_or_default()
-    }
-
     /// The HIR dump of the program whose root is `path`, taken as
     /// [`ResolutionDumps::dump`] takes it: the type checker's item tables,
     /// its functions and every diagnostic so far, or, for a program that
@@ -397,33 +386,27 @@ impl HirDumps {
     }
 
     /// The dumps `wanted` names of the program whose root is `path`, from
-    /// one check: shared when it can be, in full otherwise, the root then
-    /// listed among the fallbacks. `Err` when the root cannot be read.
+    /// one check: shared when std is, in full otherwise. `Err` when the
+    /// root cannot be read.
     fn dumps(&self, path: &Path, wanted: Wanted) -> std::io::Result<RootDumps> {
-        if self.shared {
-            if let Some(dumps) = self.dumps_with(path, Resolve::SharedForCheck, wanted)? {
-                return Ok(dumps);
-            }
-            if let Ok(mut fallbacks) = self.fallbacks.lock() {
-                fallbacks.push(path.to_path_buf());
-            }
-        }
-        Ok(self
-            .dumps_with(path, Resolve::Full, wanted)?
-            .unwrap_or_default())
+        let resolve = if self.shared {
+            Resolve::SharedForCheck
+        } else {
+            Resolve::Full
+        };
+        self.dumps_with(path, resolve, wanted)
     }
 
-    /// [`HirDumps::dumps`], resolving as `resolve` says: `None` when the
-    /// shared path cannot check the program, which the full path then
-    /// checks. The MIR dump's program is checked as the HIR dump's, then,
-    /// when it gave no error, its entry `main` kept
-    /// ([`keep_the_entry_main`]) and lowered natively ([`MirDumps`]).
+    /// [`HirDumps::dumps`], resolving as `resolve` says. The MIR dump's
+    /// program is checked as the HIR dump's, then, when it gave no error,
+    /// its entry `main` kept ([`keep_the_entry_main`]) and lowered natively
+    /// ([`MirDumps`]).
     fn dumps_with(
         &self,
         path: &Path,
         resolve: Resolve,
         wanted: Wanted,
-    ) -> std::io::Result<Option<RootDumps>> {
+    ) -> std::io::Result<RootDumps> {
         let target = self.front.target;
         let test = self.front.test;
         let mir_only = !wanted.hir;
@@ -451,7 +434,7 @@ impl HirDumps {
                         nova_mir::dump::Reached::NotRun
                     }
                 });
-                return Some(dumps);
+                return dumps;
             };
             let options = nova_typeck::CheckOptions {
                 sources: Some(front.db),
@@ -460,7 +443,7 @@ impl HirDumps {
             let (file, defs) = (&resolved.file, &resolved.definitions);
             let checked = match resolve {
                 Resolve::SharedForCheck => {
-                    nova_typeck::check_program_shared(file, defs, &options, &self.items)?
+                    nova_typeck::check_program_shared(file, defs, &options, &self.items)
                 }
                 _ => nova_typeck::check_program(file, defs, &options),
             };
@@ -483,17 +466,17 @@ impl HirDumps {
                 ));
             }
             if !(wanted.mir || wanted.before) {
-                return Some(dumps);
+                return dumps;
             }
             if !front.runs {
                 dumps.mir_forms(front.labels, wanted, |_| nova_mir::dump::Reached::NotRun);
-                return Some(dumps);
+                return dumps;
             }
             if !checked_clean {
                 dumps.mir_forms(front.labels, wanted, |_| {
                     nova_mir::dump::Reached::NotChecked
                 });
-                return Some(dumps);
+                return dumps;
             }
             // The full check's module: std's checked functions spliced into
             // the shared check's, their ids moved (5.4, spec §5).
@@ -525,7 +508,7 @@ impl HirDumps {
             if let (true, Some(Ok(module)), Some(mir)) = (wanted.ll, &after, &mut dumps.mir) {
                 mir.push_str(&ll_part(module));
             }
-            Some(dumps)
+            dumps
         })
     }
 }
@@ -651,12 +634,6 @@ impl MirDumps {
         }
     }
 
-    /// The roots whose check the shared path handed to the full one, in
-    /// the order they were dumped ([`HirDumps::fallbacks`]).
-    pub fn fallbacks(&self) -> Vec<std::path::PathBuf> {
-        self.hir.fallbacks()
-    }
-
     /// The MIR dump of the program whose root is `path` (the type's docs).
     /// `Err` when the root cannot be read.
     pub fn dump(&self, path: &Path) -> std::io::Result<String> {
diff --git a/crates/nova-typeck/src/check.rs b/crates/nova-typeck/src/check.rs
index 5f2a1719..93b85613 100644
--- a/crates/nova-typeck/src/check.rs
+++ b/crates/nova-typeck/src/check.rs
@@ -34,8 +34,8 @@ mod view;
 
 use fixes::{Binding, Need};
 pub use items::{
-    check_items, check_items_shared, check_program, check_program_shared,
-    implements_on_a_type_it_does_not_own, shared_module, Checked, ItemTables, SharedItems,
+    check_items, check_items_shared, check_program, check_program_shared, shared_module, Checked,
+    ItemTables, SharedItems,
 };
 use items::{Rebase, Splice};
 use patterns::PatState;
@@ -4403,8 +4403,7 @@ impl<'a> Checker<'a> {
                             // variant and blame the wrong feature entirely.
                             if let Some(head) = self_ty.head() {
                                 let head_declares_it = self
-                                    .impls
-                                    .iter()
+                                    .visible_impls(self.cur_module)
                                     .filter(|i| i.self_head == head)
                                     .filter_map(|i| i.trait_id)
                                     .any(|tid| self.trait_assoc_fn_index(tid, name).is_some());
@@ -6147,8 +6146,7 @@ impl<'a> Checker<'a> {
                     let fits =
                         |i: &&hir::ImplInfo| i.self_head == head && i.match_args(recv_ty).is_some();
                     let inherent: Vec<DefId> = self
-                        .impls
-                        .iter()
+                        .visible_impls(from)
                         .filter(fits)
                         .filter(|i| i.trait_id.is_none())
                         .flat_map(|i| i.methods.iter().map(|(_, d)| *d))
@@ -6160,8 +6158,7 @@ impl<'a> Checker<'a> {
                         }
                     }
                     let traits: Vec<DefId> = self
-                        .impls
-                        .iter()
+                        .visible_impls(from)
                         .filter(fits)
                         .filter_map(|i| i.trait_id)
                         .collect();
@@ -6435,6 +6432,22 @@ impl<'a> Checker<'a> {
         Some((index as u32, field_ty))
     }
 
+    /// The impls a lookup made while checking a body of module `from` may
+    /// see: every impl, but std's own while a std module's body is checked,
+    /// since std can name only its own types and traits (6.3, ADR 0065). A
+    /// program's impl on a std type then neither makes one of std's calls
+    /// ambiguous nor takes it over, and std's bodies check alike in every
+    /// program, as the shared path checks them once. The item passes' impl
+    /// checks and normalisation keep the whole table.
+    fn visible_impls(&self, from: ModuleId) -> impl Iterator<Item = &hir::ImplInfo> + '_ {
+        let in_std = self.defs.is_std_module(from);
+        self.impls
+            .iter()
+            .enumerate()
+            .filter(move |(k, _)| !in_std || self.impl_in_std.get(*k).copied().unwrap_or(false))
+            .map(|(_, i)| i)
+    }
+
     /// Resolve a method `name` on a receiver of (resolved) type `recv_ty`,
     /// without emitting diagnostics.
     fn resolve_method_on(&self, recv_ty: &Ty, fcx: &FnCtx, name: &str) -> MethodRes {
@@ -6465,8 +6478,7 @@ impl<'a> Checker<'a> {
                     return MethodRes::Inherent(def);
                 }
                 let matches: Vec<(DefId, u32)> = self
-                    .impls
-                    .iter()
+                    .visible_impls(self.cur_module)
                     .filter(|i| i.self_head == head && i.match_args(recv_ty).is_some())
                     .filter_map(|i| i.trait_id)
                     .filter_map(|tid| self.trait_method_index(tid, name).map(|idx| (tid, idx)))
@@ -6509,8 +6521,7 @@ impl<'a> Checker<'a> {
     }
 
     fn find_inherent_method(&self, recv_ty: &Ty, head: TyHead, name: &str) -> Option<DefId> {
-        self.impls
-            .iter()
+        self.visible_impls(self.cur_module)
             .filter(|i| i.trait_id.is_none() && i.self_head == head)
             // The receiver must fit the impl's self-type pattern, not just its
             // head, so `impl<T> Pair<T, T>` is skipped for `Pair<Int, String>`.
@@ -6551,8 +6562,7 @@ impl<'a> Checker<'a> {
     /// resolver's type namespace), yet `collect_impls` records an impl on one
     /// under its primitive head just like any other.
     fn find_assoc_fns(&self, head: TyHead, name: &str) -> Vec<DefId> {
-        self.impls
-            .iter()
+        self.visible_impls(self.cur_module)
             .filter(|i| i.trait_id.is_none() && i.self_head == head)
             .filter_map(|i| {
                 i.methods
@@ -6629,8 +6639,7 @@ impl<'a> Checker<'a> {
         let Some(head) = self_ty.head() else {
             return Vec::new();
         };
-        self.impls
-            .iter()
+        self.visible_impls(self.cur_module)
             .filter(|i| i.self_head == head && i.match_args(self_ty).is_some())
             .filter_map(|i| i.trait_id)
             .filter_map(|tid| self.trait_assoc_fn_index(tid, name).map(|idx| (tid, idx)))
diff --git a/crates/nova-typeck/src/check/fixes.rs b/crates/nova-typeck/src/check/fixes.rs
index 17632f22..3a1604d8 100644
--- a/crates/nova-typeck/src/check/fixes.rs
+++ b/crates/nova-typeck/src/check/fixes.rs
@@ -427,7 +427,10 @@ impl<'a> Checker<'a> {
             }
             _ => {
                 if let Some(head) = recv.head() {
-                    for imp in self.impls.iter().filter(|i| i.self_head == head) {
+                    for imp in self
+                        .visible_impls(self.cur_module)
+                        .filter(|i| i.self_head == head)
+                    {
                         names.extend(imp.methods.iter().map(|(n, _)| n.clone()));
                         if let Some(tid) = imp.trait_id {
                             names.extend(trait_methods(tid));
diff --git a/crates/nova-typeck/src/check/items.rs b/crates/nova-typeck/src/check/items.rs
index a6c57bc1..6b7959d4 100644
--- a/crates/nova-typeck/src/check/items.rs
+++ b/crates/nova-typeck/src/check/items.rs
@@ -200,23 +200,18 @@ pub fn check_program(file: &ast::File, defs: &Definitions, options: &CheckOption
 /// [`check_program`] reading std's tables from `shared`
 /// ([`check_items_shared`]): the program's bodies alone, since std's are
 /// std's part of the dump, checked once by [`SharedItems::new`] (5.3b,
-/// spec 5.3 §4.5). `None` when the program implements anything on a type
-/// it does not own ([`implements_on_a_type_it_does_not_own`]): method
-/// lookup scans every impl, so std's bodies could then check otherwise,
-/// and the caller checks the program in full. The caller checks in full
-/// when `shared` is not shareable, too.
+/// spec 5.3 §4.5). Every program can take it: std's bodies see std's impls
+/// alone (6.3, ADR 0065), so nothing a program implements, on whatever
+/// type, could check them otherwise. The caller checks in full when
+/// `shared` is not shareable.
 pub fn check_program_shared(
     file: &ast::File,
     defs: &Definitions,
     options: &CheckOptions,
     shared: &SharedItems,
-) -> Option<Checked> {
+) -> Checked {
     let tables = check_items_shared(file, defs, options, shared);
-    let own_defs = defs.defs().len() as u32 - shared.defs;
-    if implements_on_a_type_it_does_not_own(file, &tables, own_defs) {
-        return None;
-    }
-    Some(shared_checker(file, defs, options, shared).checked(tables))
+    shared_checker(file, defs, options, shared).checked(tables)
 }
 
 /// The module the full check builds ([`Checked::into_module`]), from a
@@ -524,43 +519,6 @@ impl Shift {
     }
 }
 
-/// Whether the program implements anything on a type it does not own
-/// (5.3b, spec 5.3 §4.5): an impl, a trait's or an inherent one, whose
-/// self type is a primitive, an array or one of std's records or sums,
-/// rather than one of the program's own, those below `own_defs` (the
-/// user's ruling of 2026-11-12: "a std type or a primitive"). std's bodies
-/// look methods up in every impl, with no filter by the traits in scope,
-/// so such an impl can give std's bodies a diagnostic or bind one of their
-/// calls to the program's method. To err on the safe side, and by 5.3b's
-/// own condition, not the ruling (ADR 0056 §4): when the item passes
-/// collected another number of the program's impls than it wrote, which
-/// can only be fewer, since each impl they collect is one it wrote and
-/// one whose self type they refuse is not collected. `file` holds the
-/// program's items alone.
-pub fn implements_on_a_type_it_does_not_own(
-    file: &ast::File,
-    tables: &ItemTables,
-    own_defs: u32,
-) -> bool {
-    let written = file
-        .items
-        .iter()
-        .filter(|item| matches!(item.value, ast::Item::Impl(_)))
-        .count();
-    let mut collected = 0;
-    for (imp, &std) in tables.impls.iter().zip(&tables.impl_in_std) {
-        if std {
-            continue;
-        }
-        collected += 1;
-        match imp.self_head {
-            TyHead::Sum(id) | TyHead::Record(id) if id.0 < own_defs => {}
-            _ => return true,
-        }
-    }
-    collected != written
-}
-
 /// How std's ids move in a program: its definitions come after the
 /// program's `def`, its items after the program's `item`.
 #[derive(Clone, Copy)]
diff --git a/crates/nova-typeck/src/lib.rs b/crates/nova-typeck/src/lib.rs
index 802b2540..06dcf112 100644
--- a/crates/nova-typeck/src/lib.rs
+++ b/crates/nova-typeck/src/lib.rs
@@ -20,7 +20,7 @@ mod usefulness;
 
 pub use check::{
     check, check_items, check_items_shared, check_program, check_program_shared, check_with,
-    implements_on_a_type_it_does_not_own, shared_module, Checked, ItemTables, SharedItems,
+    shared_module, Checked, ItemTables, SharedItems,
 };
 
 use nova_hir::Ty;
diff --git a/selfhost/src/fixes.nova b/selfhost/src/fixes.nova
index 563e902e..1dce26e5 100644
--- a/selfhost/src/fixes.nova
+++ b/selfhost/src/fixes.nova
@@ -137,7 +137,9 @@ impl Checker {
             _ => {
                 match head(recv) {
                     Some(h) => {
-                        for imp in self.impls.iter() {
+                        for k in 0..self.impls.len() {
+                            if !self.visible_impl(k) { continue }
+                            let imp = self.impls.at(k)
                             if !head_eq(imp.self_head, h) { continue }
                             for (n, _) in imp.methods.iter() { names.push(n) }
                             if imp.trait_id >= 0 { self.trait_method_names(imp.trait_id, names) }
@@ -397,7 +399,9 @@ impl Checker {
     /// `self` (`find_assoc_fns`).
     pub fn find_assoc_fns(self, h: TyHead, name: String) -> Vec<Int> {
         let mut out: Vec<Int> = Vec::new()
-        for imp in self.impls.iter() {
+        for k in 0..self.impls.len() {
+            if !self.visible_impl(k) { continue }
+            let imp = self.impls.at(k)
             if imp.trait_id >= 0 || !head_eq(imp.self_head, h) { continue }
             for (n, d) in imp.methods.iter() {
                 if n == name && self.selfless.at(d) {
diff --git a/selfhost/src/main.nova b/selfhost/src/main.nova
index c4dd73dd..c6a651fe 100644
--- a/selfhost/src/main.nova
+++ b/selfhost/src/main.nova
@@ -443,47 +443,40 @@ async fn dump_mir(
             },
         )
     }
-    if items.is_some() {
-        match mir_of(sources, shared, items, before, ll) {
-            Some(d) => return d
-            None => ()
-        }
-    }
-    mir_of(sources, shared, None, before, ll).unwrap()
+    mir_of(sources, shared, items, before, ll)
 }
 
 // `dump_mir`'s part from the resolver on, as `hir_of`'s: with std's
 // tables `items`, the program resolved with std's definitions after its
 // own, its bodies alone checked and std's checked functions spliced in
 // (`shared_module`); without, resolved and checked in full. An error
-// before MIR is `checked=false`. `None` when the shared path cannot check
-// the program, because it implements anything on a type it does not own,
-// which the full path then checks (ADR 0056 §4). When `ll`, a module that
-// lowered has its `.ll` part after its own (`ll_part`, spec 5.5a §4).
+// before MIR is `checked=false`. Every program takes the shared path when
+// std's tables are given: std's bodies see std's impls alone (6.3). When
+// `ll`, a module that lowered has its `.ll` part after its own (`ll_part`,
+// spec 5.5a §4).
 fn mir_of(
     sources: Vec<ModuleSource>,
     shared: SharedStd,
     items: Option<SharedItems>,
     before: Bool,
     ll: Bool,
-) -> Option<Dumped> {
+) -> Dumped {
     let std_set = shared.std_set
     let resolved = match items {
         Some(_) => resolve_program_shared_for_check(sources, shared)
         None => resolve_program_for(CompileTargetNative, sources, std_set)
     }
     for d in resolved.diagnostics.iter() {
-        if d.is_error() { return Some(DumpedText(dump_mir_program(ReachedNotChecked))) }
+        if d.is_error() { return DumpedText(dump_mir_program(ReachedNotChecked)) }
     }
     let (labels, texts) = labels_and_texts(sources, std_set)
     let mut tables = match items {
         Some(s) => check_items_shared(resolved.items, resolved.definitions, labels, texts, s)
         None => check_items(resolved.items, resolved.definitions, labels, texts)
     }
-    if items.is_some() && tables.implements_on_a_type_it_does_not_own() { return None }
     tables.check_bodies(resolved.newline_splits)
     for d in tables.diagnostics.iter() {
-        if d.is_error() { return Some(DumpedText(dump_mir_program(ReachedNotChecked))) }
+        if d.is_error() { return DumpedText(dump_mir_program(ReachedNotChecked)) }
     }
     let program = match items {
         Some(s) => shared_module(tables, s)
@@ -494,11 +487,11 @@ fn mir_of(
     let text = dump_mir_program(ReachedLowered(result, !before))
     if ll {
         match result {
-            Ok(lowered) => return Some(DumpedText(text + ll_part(lowered)))
+            Ok(lowered) => return DumpedText(text + ll_part(lowered))
             Err(_) => ()
         }
     }
-    Some(DumpedText(text))
+    DumpedText(text)
 }
 
 // A lowered root's `.ll` part (nova-driver's `ll_part`, spec 5.5a §4):
@@ -636,22 +629,17 @@ async fn dump_hir(
         )
     }
     if failed { return DumpedText(dump_hir_program(target, test, None, diagnostics)) }
-    if items.is_some() {
-        match hir_of(target, test, sources, modules, shared, items, diagnostics) {
-            Some(d) => return d
-            None => ()
-        }
-    }
-    hir_of(target, test, sources, modules, shared, None, diagnostics).unwrap()
+    hir_of(target, test, sources, modules, shared, items, diagnostics)
 }
 
 // `dump_hir`'s part from the resolver on, the loader's diagnostics
 // `load_diagnostics`: with std's tables `items`, the program resolved with
 // std's definitions after its own, reading std's tables rebased past them,
 // and its bodies alone checked, std's being std's part; without, resolved
-// and checked in full, as `check` does, std's bodies too. `None` when the
-// shared path cannot check the program, because it implements anything on
-// a type it does not own, which the full path then checks (ADR 0056 §4).
+// and checked in full, as `check` does, std's bodies too. Every program
+// takes the shared path when std's tables are given: std's bodies see std's
+// impls alone (6.3), so nothing a program implements could check them
+// otherwise.
 fn hir_of(
     target: CompileTarget,
     test: Bool,
@@ -660,7 +648,7 @@ fn hir_of(
     shared: SharedStd,
     items: Option<SharedItems>,
     load_diagnostics: Vec<Diagnostic>,
-) -> Option<Dumped> {
+) -> Dumped {
     let std_set = shared.std_set
     let mut diagnostics: Vec<Diagnostic> = Vec::new()
     for d in load_diagnostics.iter() { diagnostics.push(d) }
@@ -674,16 +662,15 @@ fn hir_of(
         diagnostics.push(d)
         if d.is_error() { failed = true }
     }
-    if failed { return Some(DumpedText(dump_hir_program(target, test, None, diagnostics))) }
+    if failed { return DumpedText(dump_hir_program(target, test, None, diagnostics)) }
     let (labels, texts) = labels_and_texts(sources, std_set)
     let mut tables = match items {
         Some(s) => check_items_shared(resolved.items, resolved.definitions, labels, texts, s)
         None => check_items(resolved.items, resolved.definitions, labels, texts)
     }
-    if items.is_some() && tables.implements_on_a_type_it_does_not_own() { return None }
     tables.check_bodies(resolved.newline_splits)
     for d in tables.diagnostics.iter() { diagnostics.push(d) }
-    Some(DumpedText(dump_hir_program(target, test, Some((resolved, tables)), diagnostics)))
+    DumpedText(dump_hir_program(target, test, Some((resolved, tables)), diagnostics))
 }
 
 // Name each test of a module of a package's `tests/`
diff --git a/selfhost/src/typeck.nova b/selfhost/src/typeck.nova
index 0e234d54..af3baa1b 100644
--- a/selfhost/src/typeck.nova
+++ b/selfhost/src/typeck.nova
@@ -284,36 +284,6 @@ impl Checker {
     /// collect (`own`).
     pub fn own(self, id: Int) -> Bool { id < self.own_defs }
 
-    /// Whether the program implements anything on a type it does not own
-    /// (`implements_on_a_type_it_does_not_own`, 5.3b, ADR 0056 §4): an
-    /// impl whose self type is not one of its own records or sums (the
-    /// user's ruling: "a std type or a primitive"); or, by 5.3b's own
-    /// condition, not the ruling, when the passes collected another number
-    /// of its impls than it wrote, which can only be fewer (an impl whose
-    /// self type they refuse is not collected). `items` holds the
-    /// program's items alone, on the shared path.
-    pub fn implements_on_a_type_it_does_not_own(self) -> Bool {
-        let mut written = 0
-        for item in self.items.iter() {
-            match item.value {
-                ItemImpl(_) => written += 1
-                _ => ()
-            }
-        }
-        let mut collected = 0
-        for k in 0..self.impls.len() {
-            if k < self.impl_in_std.len() && self.impl_in_std.at(k) { continue }
-            collected += 1
-            let own = match self.impls.at(k).self_head {
-                TyHeadSum(id) => id < self.own_defs
-                TyHeadRecord(id) => id < self.own_defs
-                _ => false
-            }
-            if !own { return true }
-        }
-        collected != written
-    }
-
     /// Make the item at `item_index`'s module the current one.
     pub fn enter_item(mut self, item_index: Int) {
         self.cur_module = self.module_of(item_index)
@@ -381,6 +351,15 @@ impl Checker {
         m >= self.defs.std_start && m < self.defs.modules.len()
     }
 
+    /// Whether a lookup made while checking the current body may see impl
+    /// `k` (`visible_impls`, 6.3, ADR 0065): every impl, but std's own while
+    /// a std module's body is checked, since std can name only its own
+    /// types and traits.
+    pub fn visible_impl(self, k: Int) -> Bool {
+        if !self.is_std_module(self.cur_module) { return true }
+        k < self.impl_in_std.len() && self.impl_in_std.at(k)
+    }
+
     /// Whether a fix may edit module `m` (`owned`): the root package's or
     /// a loose program's, and not std's.
     pub fn owned(self, m: Int) -> Bool {
diff --git a/selfhost/src/typeck_call.nova b/selfhost/src/typeck_call.nova
index 4cd4c3fc..42e761f4 100644
--- a/selfhost/src/typeck_call.nova
+++ b/selfhost/src/typeck_call.nova
@@ -308,7 +308,9 @@ impl Checker {
         match head(self_ty) {
             Some(h) => {
                 let mut head_declares_it = false
-                for imp in self.impls.iter() {
+                for k in 0..self.impls.len() {
+                    if !self.visible_impl(k) { continue }
+                    let imp = self.impls.at(k)
                     if !head_eq(imp.self_head, h) || imp.trait_id < 0 { continue }
                     if self.trait_assoc_fn_index(imp.trait_id, name) >= 0 {
                         head_declares_it = true
diff --git a/selfhost/src/typeck_method.nova b/selfhost/src/typeck_method.nova
index 362327ac..7b56b096 100644
--- a/selfhost/src/typeck_method.nova
+++ b/selfhost/src/typeck_method.nova
@@ -361,7 +361,9 @@ impl Checker {
                 // receiver counts.
                 let def = self.find_inherent_method(recv_ty, h, name)
                 if def >= 0 { return MethodResInherent(def) }
-                for imp in self.impls.iter() {
+                for k in 0..self.impls.len() {
+                    if !self.visible_impl(k) { continue }
+                    let imp = self.impls.at(k)
                     if !head_eq(imp.self_head, h) || match_args(imp, recv_ty).is_none() { continue }
                     if imp.trait_id < 0 { continue }
                     let idx = self.trait_method_index(imp.trait_id, name)
@@ -413,7 +415,9 @@ impl Checker {
     /// `recv_ty`, an associated function skipped, or -1
     /// (`find_inherent_method`).
     pub fn find_inherent_method(self, recv_ty: Ty, h: TyHead, name: String) -> Int {
-        for imp in self.impls.iter() {
+        for k in 0..self.impls.len() {
+            if !self.visible_impl(k) { continue }
+            let imp = self.impls.at(k)
             if imp.trait_id >= 0 || !head_eq(imp.self_head, h) { continue }
             if match_args(imp, recv_ty).is_none() { continue }
             for (n, d) in imp.methods.iter() { if n == name && !self.selfless.at(d) { return d } }
@@ -453,7 +457,9 @@ impl Checker {
             Some(h) => h
             None => return out
         }
-        for imp in self.impls.iter() {
+        for k in 0..self.impls.len() {
+            if !self.visible_impl(k) { continue }
+            let imp = self.impls.at(k)
             if !head_eq(imp.self_head, h) || match_args(imp, self_ty).is_none() { continue }
             if imp.trait_id < 0 { continue }
             let idx = self.trait_assoc_fn_index(imp.trait_id, name)
````

- [ ] **Step 4: Run.** The build, `S` in three runs (prefix `s3`) and `SH >
  "$P/exec63/sh-3.txt" 2>&1` with its build, with this step's labels.
  Expected: `1315 1 8` (129 s), `2 0 0`, `1555 0 1` (209 s): `2872 1 9
  116`; `SH` 72 passed, 3 ignored, in about 185 s (185.10 s: the fallback's
  cost gone). Then `cleantmp`.
- [ ] **Step 5: The checks,** as Task 1, Step 5. Expected: each clean.
- [ ] **Step 6: Commit.** `git add -A`; `git status --short` lists 2 `A`
  and 15 `M`; `git commit -F "$P/exec63/msg-63-t3.txt"`. `git diff --stat 8285d922 HEAD -- . ':(exclude)docs/superpowers'` prints nothing.

### Task 4: The outline shows a trait impl's body and a default body

**Files:** modify `crates/nova-doc/src/model.rs` and `outline.rs`, and
eight snapshots in `crates/nova-cli/tests/snapshots/`
(`stability__std.snap`, `_std_collections`, `_std_core`, `_std_fs`,
`_std_http`, `_std_io`, `_std_net`, `_std_strings`).

- [ ] **Step 1: The message.**

```sh
cat > "$P/exec63/msg-63-t4.txt" <<'EOF'
nova-doc: the outline shows a trait impl's body and a default body

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

- [ ] **Step 2: The tests, and their failure under `CI=1`.** `patch_block
  t4-tests` (the block below: the outline's unit tests and the eight
  snapshots), then, each a command of its own:

  ```sh
  dfchk "Task 4 Step 2, before the build"
  cargo build --locked --workspace
  cargo test --locked --workspace --no-run
  cleantmp; dfchk "Task 4 Step 2, before the runs"
  S --lib -- outline > "$P/exec63/t4-outline.txt" 2>&1; echo "exit $?"
  grep '^test .* FAILED$' "$P/exec63/t4-outline.txt"
  CI=1 S --test stability > "$P/exec63/t4-stab.txt" 2>&1; echo "exit $?"
  grep '^test .* FAILED$' "$P/exec63/t4-stab.txt"; grep -o 'these pages differ from their snapshots, or have none: \[[^]]*\]' "$P/exec63/t4-stab.txt"
  git status --short
  ```

  Expected: each build `Finished`; `exit 101`, 3 passed and 2 FAILED:
  `outline::tests::a_page_sorts_its_items_methods_and_impls` and
  `outline::tests::a_trait_impls_binding_and_methods_are_in_the_outline_alone`;
  then `exit 101`, `std_public_signatures_match_their_snapshots` FAILED,
  the other two stability tests passing, and the pages `["std",
  "std_collections", "std_core", "std_fs", "std_http", "std_io",
  "std_net", "std_strings"]`; `git status --short` lists the block's nine
  files alone (no `.snap.new`: insta wrote nothing under `CI=1`).

<!-- patch t4-tests -->
````diff
diff --git a/crates/nova-cli/tests/snapshots/stability__std.snap b/crates/nova-cli/tests/snapshots/stability__std.snap
index b01fd115..f1d3ca3b 100644
--- a/crates/nova-cli/tests/snapshots/stability__std.snap
+++ b/crates/nova-cli/tests/snapshots/stability__std.snap
@@ -9,14 +9,23 @@ fn print(String) -> ()
 fn println(String) -> ()
 primitive Bool
   impl Clone for Bool
+    fn clone(self) -> Bool
   impl Debug for Bool
+    fn dbg(self) -> String
   impl Default for Bool
+    fn default() -> Bool
   impl Display for Bool
+    fn fmt(self) -> String
   impl Eq for Bool
+    fn eq(self, other: Bool) -> Bool
   impl FromJson for Bool
+    fn from_json(v: JsonValue) -> Result<Bool, JsonError>
   impl Hash for Bool
+    fn hash(self) -> Int
   impl Ord for Bool
+    fn cmp(self, other: Bool) -> Ordering
   impl ToJson for Bool
+    fn to_json(self) -> JsonValue
 primitive Bytes
   impl Bytes
     pub fn byte_at(self, i: Int) -> Option<Int>
@@ -29,51 +38,84 @@ primitive Bytes
     pub fn to_ints(self) -> [Int]
     pub fn to_string(self) -> Option<String>
   impl Eq for Bytes
+    fn eq(self, other: Bytes) -> Bool
 primitive Char
   impl Char
     pub fn to_int(self) -> Int
   impl Clone for Char
+    fn clone(self) -> Char
   impl Debug for Char
+    fn dbg(self) -> String
   impl Default for Char
+    fn default() -> Char
   impl Display for Char
+    fn fmt(self) -> String
   impl Eq for Char
+    fn eq(self, other: Char) -> Bool
   impl Hash for Char
+    fn hash(self) -> Int
   impl Ord for Char
+    fn cmp(self, other: Char) -> Ordering
 primitive Float
   impl Clone for Float
+    fn clone(self) -> Float
   impl Debug for Float
+    fn dbg(self) -> String
   impl Default for Float
+    fn default() -> Float
   impl Display for Float
+    fn fmt(self) -> String
   impl Eq for Float
+    fn eq(self, other: Float) -> Bool
   impl Float
     pub fn fixed(self, places: Int) -> String
   impl Float
     pub fn to_bits(self) -> Int
   impl FromJson for Float
+    fn from_json(v: JsonValue) -> Result<Float, JsonError>
   impl Ord for Float
+    fn cmp(self, other: Float) -> Ordering
   impl ToJson for Float
+    fn to_json(self) -> JsonValue
 primitive Future
 primitive Int
   impl Clone for Int
+    fn clone(self) -> Int
   impl Debug for Int
+    fn dbg(self) -> String
   impl Default for Int
+    fn default() -> Int
   impl Display for Int
+    fn fmt(self) -> String
   impl Eq for Int
+    fn eq(self, other: Int) -> Bool
   impl FromJson for Int
+    fn from_json(v: JsonValue) -> Result<Int, JsonError>
   impl Hash for Int
+    fn hash(self) -> Int
   impl Int
     pub fn pad(self, width: Int) -> String
   impl Ord for Int
+    fn cmp(self, other: Int) -> Ordering
   impl ToJson for Int
+    fn to_json(self) -> JsonValue
 primitive String
   impl Clone for String
+    fn clone(self) -> String
   impl Debug for String
+    fn dbg(self) -> String
   impl Default for String
+    fn default() -> String
   impl Display for String
+    fn fmt(self) -> String
   impl Eq for String
+    fn eq(self, other: String) -> Bool
   impl FromJson for String
+    fn from_json(v: JsonValue) -> Result<String, JsonError>
   impl Hash for String
+    fn hash(self) -> Int
   impl Ord for String
+    fn cmp(self, other: String) -> Ordering
   impl String
     pub fn byte_at(self, i: Int) -> Int
     pub fn byte_len(self) -> Int
@@ -103,3 +145,4 @@ primitive String
     pub fn pad_left(self, width: Int) -> String
     pub fn pad_right(self, width: Int) -> String
   impl ToJson for String
+    fn to_json(self) -> JsonValue
diff --git a/crates/nova-cli/tests/snapshots/stability__std_collections.snap b/crates/nova-cli/tests/snapshots/stability__std_collections.snap
index 638863ec..e4558176 100644
--- a/crates/nova-cli/tests/snapshots/stability__std_collections.snap
+++ b/crates/nova-cli/tests/snapshots/stability__std_collections.snap
@@ -5,6 +5,8 @@ description: "std::collections"
 pub record ArrayIter<T>
   (private fields)
   impl<T> Iterator for ArrayIter<T>
+    type Item = T
+    fn next(mut self) -> Option<T>
 pub record Map<K, V>
   (private fields)
   impl<K: Hash + Eq, V> Map<K, V>
@@ -33,6 +35,8 @@ pub record OrderedMap<K, V>
 pub record OrderedMapIter<K, V>
   (private fields)
   impl<K, V> Iterator for OrderedMapIter<K, V>
+    type Item = (K, V)
+    fn next(mut self) -> Option<(K, V)>
 pub record Set<T>
   (private fields)
   impl<T: Hash + Eq> Set<T>
@@ -61,6 +65,8 @@ pub record Vec<T>
 pub record VecIter<T>
   (private fields)
   impl<T> Iterator for VecIter<T>
+    type Item = T
+    fn next(mut self) -> Option<T>
 impl<T> [T]
   pub fn iter(self) -> ArrayIter<T>
   pub fn slice(self, start: Int, end: Int) -> [T]
diff --git a/crates/nova-cli/tests/snapshots/stability__std_core.snap b/crates/nova-cli/tests/snapshots/stability__std_core.snap
index 6dac5cff..2491f3d2 100644
--- a/crates/nova-cli/tests/snapshots/stability__std_core.snap
+++ b/crates/nova-cli/tests/snapshots/stability__std_core.snap
@@ -35,7 +35,7 @@ pub trait Display
   impl Display for StringBuilder
 pub trait Eq
   fn eq(self, other: Self) -> Bool
-  fn ne(self, other: Self) -> Bool
+  fn ne(self, other: Self) -> Bool { ... }
   impl Eq for Bool
   impl Eq for Bytes
   impl Eq for Char
@@ -45,6 +45,8 @@ pub trait Eq
 pub record FilterIter<I: Iterator>
   (private fields)
   impl<I: Iterator> Iterator for FilterIter<I>
+    type Item = I::Item
+    fn next(mut self) -> Option<I::Item>
 pub trait Hash
   fn hash(self) -> Int
   impl Hash for Bool
@@ -53,12 +55,12 @@ pub trait Hash
   impl Hash for String
 pub trait Iterator
   type Item
-  fn any(self, p: fn(Self::Item) -> Bool) -> Bool
-  fn collect(self) -> Vec<Self::Item>
-  fn count(self) -> Int
-  fn filter(self, keep: fn(Self::Item) -> Bool) -> FilterIter<Self>
-  fn fold<A>(self, init: A, f: fn(A, Self::Item) -> A) -> A
-  fn map<U>(self, f: fn(Self::Item) -> U) -> MapIter<Self, U>
+  fn any(self, p: fn(Self::Item) -> Bool) -> Bool { ... }
+  fn collect(self) -> Vec<Self::Item> { ... }
+  fn count(self) -> Int { ... }
+  fn filter(self, keep: fn(Self::Item) -> Bool) -> FilterIter<Self> { ... }
+  fn fold<A>(self, init: A, f: fn(A, Self::Item) -> A) -> A { ... }
+  fn map<U>(self, f: fn(Self::Item) -> U) -> MapIter<Self, U> { ... }
   fn next(mut self) -> Option<Self::Item>
   impl<I: Iterator, U> Iterator for MapIter<I, U>
   impl<I: Iterator> Iterator for FilterIter<I>
@@ -68,6 +70,8 @@ pub trait Iterator
 pub record MapIter<I: Iterator, U>
   (private fields)
   impl<I: Iterator, U> Iterator for MapIter<I, U>
+    type Item = U
+    fn next(mut self) -> Option<U>
 pub type Option<T>
   Some(T)
   None
diff --git a/crates/nova-cli/tests/snapshots/stability__std_fs.snap b/crates/nova-cli/tests/snapshots/stability__std_fs.snap
index 352a0e3f..4e5edb09 100644
--- a/crates/nova-cli/tests/snapshots/stability__std_fs.snap
+++ b/crates/nova-cli/tests/snapshots/stability__std_fs.snap
@@ -12,10 +12,14 @@ pub record File
   impl File
     pub async fn close(self) -> Result<(), IoError>
   impl Read for File
+    fn read(self, max: Int) -> Future<Result<Bytes, IoError>>
   impl Write for File
+    fn flush(self) -> Future<Result<(), IoError>>
+    fn write(self, buf: Bytes) -> Future<Result<Int, IoError>>
 pub record OpenOptions
   (private fields)
   impl Default for OpenOptions
+    fn default() -> OpenOptions
   impl OpenOptions
     pub fn appending() -> OpenOptions
     pub fn reading() -> OpenOptions
diff --git a/crates/nova-cli/tests/snapshots/stability__std_http.snap b/crates/nova-cli/tests/snapshots/stability__std_http.snap
index 6684b3dc..73edc044 100644
--- a/crates/nova-cli/tests/snapshots/stability__std_http.snap
+++ b/crates/nova-cli/tests/snapshots/stability__std_http.snap
@@ -32,6 +32,7 @@ pub record Limits
   pub max_header_count: Int
   pub max_body_bytes: Int
   impl Default for Limits
+    fn default() -> Limits
 pub type Method
   Get
   Post
diff --git a/crates/nova-cli/tests/snapshots/stability__std_io.snap b/crates/nova-cli/tests/snapshots/stability__std_io.snap
index 7eb672b6..7522df9a 100644
--- a/crates/nova-cli/tests/snapshots/stability__std_io.snap
+++ b/crates/nova-cli/tests/snapshots/stability__std_io.snap
@@ -16,16 +16,21 @@ pub type IoErrorKind
   Other
 pub trait Read
   fn read(self, max: Int) -> Future<Result<Bytes, IoError>>
-  fn read_to_end(self) -> Future<Result<Bytes, IoError>>
+  fn read_to_end(self) -> Future<Result<Bytes, IoError>> { ... }
   impl Read for File
   impl Read for Stdin
   impl Read for TcpStream
 pub record Stderr
   impl Write for Stderr
+    fn flush(self) -> Future<Result<(), IoError>>
+    fn write(self, buf: Bytes) -> Future<Result<Int, IoError>>
 pub record Stdin
   impl Read for Stdin
+    fn read(self, max: Int) -> Future<Result<Bytes, IoError>>
 pub record Stdout
   impl Write for Stdout
+    fn flush(self) -> Future<Result<(), IoError>>
+    fn write(self, buf: Bytes) -> Future<Result<Int, IoError>>
 pub trait Write
   fn flush(self) -> Future<Result<(), IoError>>
   fn write(self, buf: Bytes) -> Future<Result<Int, IoError>>
diff --git a/crates/nova-cli/tests/snapshots/stability__std_net.snap b/crates/nova-cli/tests/snapshots/stability__std_net.snap
index 27c53aff..fb4e82a3 100644
--- a/crates/nova-cli/tests/snapshots/stability__std_net.snap
+++ b/crates/nova-cli/tests/snapshots/stability__std_net.snap
@@ -11,9 +11,12 @@ pub record TcpListener
 pub record TcpStream
   (private fields)
   impl Read for TcpStream
+    fn read(self, max: Int) -> Future<Result<Bytes, IoError>>
   impl TcpStream
     pub async fn close(self) -> Result<(), IoError>
     pub async fn read_timeout(self, max: Int, ms: Int) -> Result<Bytes, IoError>
   impl Write for TcpStream
+    fn flush(self) -> Future<Result<(), IoError>>
+    fn write(self, buf: Bytes) -> Future<Result<Int, IoError>>
 pub fn bind(addr: String) -> Result<TcpListener, IoError>
 pub async fn connect(addr: String) -> Result<TcpStream, IoError>
diff --git a/crates/nova-cli/tests/snapshots/stability__std_strings.snap b/crates/nova-cli/tests/snapshots/stability__std_strings.snap
index ffe86597..44f5755f 100644
--- a/crates/nova-cli/tests/snapshots/stability__std_strings.snap
+++ b/crates/nova-cli/tests/snapshots/stability__std_strings.snap
@@ -5,6 +5,7 @@ description: "std::strings"
 pub record StringBuilder
   (private fields)
   impl Display for StringBuilder
+    fn fmt(self) -> String
   impl StringBuilder
     pub fn byte_len(self) -> Int
     pub fn clear(mut self)
diff --git a/crates/nova-doc/src/outline.rs b/crates/nova-doc/src/outline.rs
index 7c99f38c..3936f14c 100644
--- a/crates/nova-doc/src/outline.rs
+++ b/crates/nova-doc/src/outline.rs
@@ -176,9 +176,9 @@ mod tests {
         dir
     }
 
-    /// The outline of the library `lib` in a package written to `dir`, by
-    /// its pages' titles.
-    fn outline_of(dir: &Path, lib: &str) -> Vec<Outline> {
+    /// The site of the library `lib` in a package `shapes` written to
+    /// `dir`.
+    fn site_of(dir: &Path, lib: &str) -> Site {
         std::fs::write(
             dir.join("nova.toml"),
             "[package]\nname = \"shapes\"\nversion = \"0.1.0\"\nedition = \"2026\"\n",
@@ -186,7 +186,7 @@ mod tests {
         .unwrap();
         std::fs::write(dir.join("src/lib.nova"), lib).unwrap();
         match document_package(dir) {
-            Ok(d) => d.site.outline(),
+            Ok(d) => d.site,
             Err(Failure::Diagnostics { db, diagnostics }) => panic!(
                 "{}",
                 nova_diagnostics::render::render_to_string(&db, &diagnostics)
@@ -195,6 +195,12 @@ mod tests {
         }
     }
 
+    /// The outline of the library `lib` in a package written to `dir`, by
+    /// its pages' titles.
+    fn outline_of(dir: &Path, lib: &str) -> Vec<Outline> {
+        site_of(dir, lib).outline()
+    }
+
     fn page<'o>(outline: &'o [Outline], title: &str) -> &'o str {
         &outline
             .iter()
@@ -258,16 +264,19 @@ mod tests {
 
     const SHAPES: &str = "/// A rectangle.\npub record Rect {\n    pub w: Int,\n    pub h: Int,\n}\n\nimpl Rect {\n    /// Its area.\n    pub fn area(self) -> Int { self.w * self.h }\n\n    /// A square.\n    pub fn square(\n        side: Int,\n    ) -> Rect {\n        Rect { w: 1, h: 1 }\n    }\n}\n\n/// What can be measured.\npub trait Measure {\n    /// The size.\n    fn size(self) -> Int\n\n    /// Twice the size.\n    fn double(self) -> Int { self.size() * 2 }\n}\n\nimpl Measure for Rect {\n    fn size(self) -> Int { self.area() }\n}\n\nimpl Rect {\n    /// Its width.\n    pub fn width(self) -> Int { self.w }\n}\n\n/// A shape.\npub type Shape =\n    | Square(Int)\n    | Circle(Float)\n\nimpl Int {\n    /// Twice it.\n    pub fn doubled(self) -> Int { self * 2 }\n}\n";
 
+    /// Items, members and impls in their order; a provided method's line
+    /// ends ` { ... }`, and a trait impl's methods are under its type-side
+    /// header, its trait-side one a header alone (6.3, spec §3.2).
     #[test]
     fn a_page_sorts_its_items_methods_and_impls() {
         let dir = fresh("sorted");
         let outline = outline_of(&dir, SHAPES);
         assert_eq!(
             page(&outline, "shapes"),
-            "pub trait Measure\n  fn double(self) -> Int\n  fn size(self) -> Int\n  \
+            "pub trait Measure\n  fn double(self) -> Int { ... }\n  fn size(self) -> Int\n  \
              impl Measure for Rect\n\
              pub record Rect\n  pub w: Int\n  pub h: Int\n  \
-             impl Measure for Rect\n  \
+             impl Measure for Rect\n    fn size(self) -> Int\n  \
              impl Rect\n    pub fn area(self) -> Int\n    pub fn square(side: Int) -> Rect\n  \
              impl Rect\n    pub fn width(self) -> Int\n\
              pub type Shape\n  Square(Int)\n  Circle(Float)\n\
@@ -281,6 +290,47 @@ mod tests {
         assert!(front.contains("\n  impl Int\n    pub fn "), "{front}");
     }
 
+    /// A trait impl's binding prints from `type` to its type, then its
+    /// methods, each sorted, under the impl's type-side header (6.3, spec
+    /// §3.2); neither is in any HTML page, which shows the impl's header
+    /// alone, nor under the trait's copy of the header.
+    #[test]
+    fn a_trait_impls_binding_and_methods_are_in_the_outline_alone() {
+        let dir = fresh("binding");
+        let site = site_of(
+            &dir,
+            "/// Yields numbers.\npub trait Source {\n    type Item\n    \
+             fn take(self, by: Int) -> Int\n    fn peek(self) -> Int { 0 }\n}\n\n\
+             /// Counts.\npub record Counter { pub n: Int }\n\n\
+             impl Source for Counter {\n    type Item = [Int]\n    \
+             fn take(self, step: Int) -> Int { self.n + step }\n    \
+             fn peek(self) -> Int { self.n }\n}\n",
+        );
+        assert_eq!(
+            page(&site.outline(), "shapes"),
+            "pub record Counter\n  pub n: Int\n  impl Source for Counter\n    \
+             type Item = [Int]\n    fn peek(self) -> Int\n    \
+             fn take(self, step: Int) -> Int\n\
+             pub trait Source\n  type Item\n  fn peek(self) -> Int { ... }\n  \
+             fn take(self, by: Int) -> Int\n  impl Source for Counter\n"
+        );
+        let html: String = crate::render::pages(&site)
+            .into_iter()
+            .filter(|(path, _)| path.starts_with("shapes/"))
+            .map(|(_, html)| html)
+            .collect();
+        assert!(html.contains("impl"), "{html}");
+        assert!(
+            !html.contains("step"),
+            "a trait impl's method in a page: {html}"
+        );
+        assert!(
+            !html.contains("{ ... }"),
+            "a default body in a page: {html}"
+        );
+        assert!(!html.contains("[Int]"), "a binding in a page: {html}");
+    }
+
     #[test]
     fn a_doc_change_leaves_the_outline_and_a_type_change_does_not() {
         let dir = fresh("changes");
````

- [ ] **Step 3: The code.** `patch_block t4-code` (the block below).

<!-- patch t4-code -->
````diff
diff --git a/crates/nova-doc/src/model.rs b/crates/nova-doc/src/model.rs
index a1bc8c94..ec462165 100644
--- a/crates/nova-doc/src/model.rs
+++ b/crates/nova-doc/src/model.rs
@@ -167,6 +167,9 @@ pub(crate) struct Member {
     pub anchor: String,
     pub signature: String,
     pub docs: Docs,
+    /// Whether it is a trait's method with a default body, which only the
+    /// outline reads (6.3): its line ends ` { ... }`.
+    pub provided: bool,
 }
 
 /// An impl: its header, its docs and its documented methods (spec §5.2).
@@ -176,6 +179,13 @@ pub(crate) struct Impl {
     pub methods: Vec<Member>,
     /// The type's name, for the search index's paths.
     pub on: String,
+    /// A trait impl's associated-type bindings, `type Item = T`, on its
+    /// type-side copy, which only the outline reads (6.3): no page shows
+    /// them.
+    pub bindings: Vec<Member>,
+    /// A trait impl's methods, whatever their `vis`, on its type-side
+    /// copy, which only the outline reads (6.3): no page shows them.
+    pub trait_methods: Vec<Member>,
 }
 
 /// A primitive type's page (spec §7.4).
@@ -830,6 +840,7 @@ impl<'a> Ctx<'a> {
                 anchor: format!("{anchor}.field.{}", f.name.value),
                 signature: self.sig(ft, page, start, f.ty.span.end as usize, Some(f.name.span)),
                 docs: docs_of(&f.docs, 4),
+                provided: false,
             });
         }
         Item {
@@ -872,6 +883,7 @@ impl<'a> Ctx<'a> {
                             Some(v.name.span),
                         ),
                         docs: docs_of(&v.docs, 4),
+                        provided: false,
                     }
                 })
                 .collect(),
@@ -908,6 +920,7 @@ impl<'a> Ctx<'a> {
                         anchor: format!("{anchor}.type.{}", name.value),
                         signature: self.sig(ft, page, start, end, Some(name.span)),
                         docs: docs_of(docs, 4),
+                        provided: false,
                     });
                 }
                 TraitItem::Required(s) => methods.push(self.method(
@@ -919,15 +932,18 @@ impl<'a> Ctx<'a> {
                     s.return_ty.as_ref(),
                     &s.where_clause,
                 )),
-                TraitItem::Provided(f) => methods.push(self.method(
-                    ft,
-                    page,
-                    &format!("{anchor}.method"),
-                    &f.name,
-                    &f.docs,
-                    f.return_ty.as_ref(),
-                    &f.where_clause,
-                )),
+                TraitItem::Provided(f) => methods.push(Member {
+                    provided: true,
+                    ..self.method(
+                        ft,
+                        page,
+                        &format!("{anchor}.method"),
+                        &f.name,
+                        &f.docs,
+                        f.return_ty.as_ref(),
+                        &f.where_clause,
+                    )
+                }),
             }
         }
         types.extend(methods);
@@ -963,6 +979,7 @@ impl<'a> Ctx<'a> {
             anchor: format!("{prefix}.{}", name.value),
             signature: self.sig(ft, page, start, end, Some(name.span)),
             docs: docs_of(docs, 4),
+            provided: false,
         }
     }
 
@@ -1076,11 +1093,49 @@ impl<'a> Ctx<'a> {
                     methods.push(m);
                 }
             }
+            // A trait impl's bindings and methods, for the outline alone
+            // (6.3, spec §3.2): no page shows them, and their anchors, which
+            // nothing links to, take no place among the page's.
+            let mut bindings = Vec::new();
+            let mut trait_methods = Vec::new();
+            if block.trait_.is_some() {
+                let prefix = format!("impl.{on_name}.trait");
+                for b in &block.assoc_types {
+                    let start = signature::decl_start(ft.text, b.name.span.start as usize);
+                    bindings.push(Member {
+                        kind: MemberKind::AssocType,
+                        name: b.name.value.clone(),
+                        anchor: format!("{prefix}.type.{}", b.name.value),
+                        signature: self.sig(
+                            ft,
+                            &page,
+                            start,
+                            b.ty.span.end as usize,
+                            Some(b.name.span),
+                        ),
+                        docs: docs_of(&b.docs, 4),
+                        provided: false,
+                    });
+                }
+                for f in &block.functions {
+                    trait_methods.push(self.method(
+                        ft,
+                        &page,
+                        &format!("{prefix}.method"),
+                        &f.name,
+                        &f.docs,
+                        f.return_ty.as_ref(),
+                        &f.where_clause,
+                    ));
+                }
+            }
             let built = Impl {
                 header,
                 docs: docs_of(&block.docs, 4),
                 methods,
                 on: on_name.clone(),
+                bindings,
+                trait_methods,
             };
             match &dest {
                 Dest::Item(page, anchor) => {
@@ -1118,6 +1173,8 @@ impl<'a> Ctx<'a> {
                                     docs: Docs::default(),
                                     methods: Vec::new(),
                                     on: on_name,
+                                    bindings: Vec::new(),
+                                    trait_methods: Vec::new(),
                                 });
                             }
                         }
@@ -1261,6 +1318,7 @@ pub(crate) fn sample_site() -> Site {
                         <a href=\"../std/primitive.Int.html\">Int</a>"
                 .to_string(),
             docs: docs("Across \"x\"."),
+            provided: false,
         }],
         hidden_fields: true,
         impls: Vec::new(),
diff --git a/crates/nova-doc/src/outline.rs b/crates/nova-doc/src/outline.rs
index 3936f14c..3db52712 100644
--- a/crates/nova-doc/src/outline.rs
+++ b/crates/nova-doc/src/outline.rs
@@ -90,26 +90,41 @@ fn module(m: &Module) -> String {
     out
 }
 
-/// `members`' signatures, sorted by name, then signature.
+/// `members`' signatures, sorted by name, then signature; a provided
+/// method's ends ` { ... }`, read as Nova with its body left out (6.3).
 fn sorted<'m>(members: impl Iterator<Item = &'m Member>) -> Vec<String> {
     let mut named: Vec<(&str, String)> = members
-        .map(|m| (m.name.as_str(), plain(&m.signature)))
+        .map(|m| {
+            let signature = plain(&m.signature);
+            let line = if m.provided {
+                format!("{signature} {{ ... }}")
+            } else {
+                signature
+            };
+            (m.name.as_str(), line)
+        })
         .collect();
     named.sort();
     named.into_iter().map(|(_, signature)| signature).collect()
 }
 
-/// `impls`, sorted by header, then methods: each header `depth` spaces
-/// in, its methods, sorted, two more.
+/// `impls`, sorted by header, then members: each header `depth` spaces
+/// in, then, two more, a trait impl's bindings, sorted, then its methods,
+/// sorted: an inherent impl's `methods`, a trait impl's `trait_methods`
+/// (6.3), as a trait lists its associated types, then its methods.
 fn impls(out: &mut String, depth: usize, impls: &[Impl]) {
     let mut blocks: Vec<(String, Vec<String>)> = impls
         .iter()
-        .map(|i| (plain(&i.header), sorted(i.methods.iter())))
+        .map(|i| {
+            let mut members = sorted(i.bindings.iter());
+            members.extend(sorted(i.methods.iter().chain(&i.trait_methods)));
+            (plain(&i.header), members)
+        })
         .collect();
     blocks.sort();
-    for (header, methods) in blocks {
+    for (header, members) in blocks {
         line(out, depth, &header);
-        for m in methods {
+        for m in members {
             line(out, depth + 2, &m);
         }
     }
````

- [ ] **Step 4: Run.** The build, `S` in three runs (prefix `s4`) and `SH >
  "$P/exec63/sh-4.txt" 2>&1` with its build, with this step's labels.
  Expected: `1316 1 8` (127 s), `2 0 0`, `1555 0 1` (207 s): `2873 1 9
  116`; `SH` 72 passed, 3 ignored, in about 181 s (180.54 s). Then
  `cleantmp`.
- [ ] **Step 5: The checks,** as Task 1, Step 5. Expected: each clean.
- [ ] **Step 6: Commit.** `git add -A`; `git status --short` lists 10 `M`;
  `git commit -F "$P/exec63/msg-63-t4.txt"`. `git diff --stat ba4a3a64 HEAD -- . ':(exclude)docs/superpowers'` prints nothing.

### Task 5: `@deprecated`: the attribute in both parsers and resolvers, E0107, and the formatter

**Files:** create the differential's 23 cases (8 in `cases/`, 14 in
`cases/resolve/`, 1 in `cases/resolve-test/`); modify
`crates/nova-ast/src/item.rs`, `dump.rs` and `lib.rs`,
`crates/nova-parser/src/grammar.rs`, `crates/nova-resolver/src/lib.rs` and
`dump_test_program.txt`, `crates/nova-fmt/src/print/item.rs`,
`selfhost/src/ast.nova`, `ast_dump.nova`, `parse_item.nova`, `parser.nova`,
`resolver.nova`, `parser_tests.nova` and `resolver_tests.nova`, the tests
`crates/nova-parser/tests/parser_tests.rs` and its one snapshot,
`crates/nova-fmt/tests/layout.rs`, `selfhost.rs` and
`crates/nova-cli/tests/selfhost/fuzz.rs`, and `nova-spec/12-TYPESYSTEM.md`
(E0107's row, decision 31). P3's words are here (ruling (d)).

- [ ] **Step 1: The message, and `redate.sh`** (decision 30), which this
  task, Task 6 and Task 9 run.

```sh
cat > "$P/exec63/msg-63-t5.txt" <<'EOF'
@deprecated: the attribute in both parsers and resolvers, E0107, and the formatter

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

```sh
cat > "$P/exec63/redate.sh" <<'NOVA_63_EOF'
#!/usr/bin/env bash
# redate.sh [--check] e0107|e0106|records DATE: date a commit's own records
# DATE (YYYY-MM-DD, the commit's day in UTC), as the main session's ruling
# (b) has it: ADR 0065's Status, every dated note and the catalog's rows
# for E0106 and E0107 take the day of the commit that writes them.
#   e0107:   Task 5's code commit: nova-spec/12-TYPESYSTEM.md's E0107 row,
#            "| E0107 | ... (added DATE, Phase 6.3) |".
#   e0106:   Task 6's code commit: the E0106 row, the same way.
#   records: Task 9's commit, fourteen places: ADR 0065's Status,
#            "Accepted (DATE). Branch `...`"; the plan's 6.3 note,
#            "**Amended DATE (6.3, branch `...`,"; and the twelve notes
#            "**Amended DATE (branch `...`, ADR" (the master spec's;
#            11-PARSER, 12-TYPESYSTEM and 14-CODEGEN's; ADR 0008's one,
#            0056's two, 0058's two, 0061's one, 0064's two). And two
#            places that take the spec's amendment's day, not DATE: ADR
#            0065's "dated amendment of AMENDED" (its Status and its
#            References), AMENDED read from the spec's one heading
#            "## Amendment (AMENDED)", which the plan's commit dated.
#            The CHANGELOG's entries carry no day.
# Each place is found by the words around it, never by its date alone,
# and rewritten whatever date it holds, so the script can run again; with
# --check nothing is written. Then it checks, against 74da3684 over the
# set's files alone: each place holds DATE; no line the set removes holds
# a date; and every other date in the lines it adds is history, each found
# by its own words and exactly as written, whatever DATE is: in ADR 0065
# the spec's approval and the user's decisions D1 to D14, each of
# 2026-12-01; the user's rulings P1 to P5 (two lists), each of 2026-12-02; and
# issue #3's opening, 2026-08-12; in the plan's note the rulings P1 to P3,
# 2026-12-02. On 2026-12-02 the rulings' day is the records' own: only the
# words tell them apart. Another set's place (a catalog row) is neither
# this set's nor history: it is masked. Dates in file names
# (DATE-phase-...) are names, not dates. A removed line that holds a date
# is named by its file and the date, never by its text. Run from the
# repository's root, after the set's block is applied, before or after
# its commit.
set -euo pipefail
MODE=write
if [ "${1:-}" = --check ]; then MODE=check; shift; fi
SET=${1:-}; D=${2:-}
case "$SET" in e0107|e0106|records) ;; *) echo "usage: redate.sh [--check] e0107|e0106|records DATE" >&2; exit 1 ;; esac
[[ $D =~ ^20[0-9][0-9]-[01][0-9]-[0-3][0-9]$ ]] && [ "$(date -u -d "$D" +%F 2>/dev/null)" = "$D" ] ||
  { echo "redate: not a date: $D" >&2; exit 1; }
MODE=$MODE SET=$SET D=$D python3 - <<'PY'
import collections, os, re, subprocess, sys
D, MODE, SET = os.environ["D"], os.environ["MODE"], os.environ["SET"]
DATE = r"\d{4}-\d{2}-\d{2}"
B = re.escape("`claude/loving-archimedes-frtf5q-63`")
ADR, PLAN, MS = "docs/adr/0065-before-the-freeze.md", "docs/phase-6-plan.md", "nova-spec/00-MASTER-SPEC.md"
TS = "nova-spec/12-TYPESYSTEM.md"
NOTES = [(MS, 1), ("nova-spec/11-PARSER.md", 1), (TS, 1), ("nova-spec/14-CODEGEN.md", 1),
         ("docs/adr/0008-attributes-and-test-isolation.md", 1),
         ("docs/adr/0056-the-self-hosted-type-checker-and-the-full-hir-dump.md", 2),
         ("docs/adr/0058-the-self-hosted-ll-emitter-and-the-ll-dump.md", 2),
         ("docs/adr/0061-phase-5-boundary.md", 1), ("docs/adr/0064-the-stability-promise.md", 2)]
SPEC = "docs/superpowers/specs/2026-12-01-phase-6-3-before-the-freeze-design.md"
ROW = r"(?m)^(\| %s \| .*\(added )(%s)(, Phase 6\.3\) \|)$"
SETS = {
    "e0107": ([TS], [("the E0107 row", TS, ROW % ("E0107", DATE), 1)]),
    "e0106": ([TS], [("the E0106 row", TS, ROW % ("E0106", DATE), 1)]),
    "records": ([ADR, "CHANGELOG.md", PLAN] + [f for f, _ in NOTES], [
        ("ADR 0065's Status", ADR, r"(?m)^(Accepted \()(%s)(\)\. Branch %s)$" % (DATE, B), 1),
        ("the plan's 6.3 note", PLAN, r"(?m)^(\*\*Amended )(%s)( \(6\.3, branch %s,)$" % (DATE, B), 1),
        ("ADR 0065's amendment's day", ADR, r"(dated\s+amendment\s+of\s+)(%s)(,)" % DATE, 2, "AMENDED"),
    ] + [(f"the note in {f}", f, r"(?m)^(\s*\*\*Amended )(%s)( \(branch %s, ADR)$" % (DATE, B), n) for f, n in NOTES]),
}
# History, each by its words: (file, pattern whose group 1 is the date, the date, how many).
HISTORY = [
    (ADR, r"approved on (%s) as drafted" % DATE, "2026-12-01", 1),
    (ADR, r"The user's decisions of (%s), after" % DATE, "2026-12-01", 1),
    (ADR, r"The user's rulings of (%s) on the prototype's (?:second|third) part" % DATE, "2026-12-02", 2),
    (ADR, r"Issue #3, open since (%s):" % DATE, "2026-08-12", 1),
    (PLAN, r"rulings\s+of\s+(%s),\s+the\s+refusal" % DATE, "2026-12-02", 1),
]
FILES, PLACES = SETS[SET]
PLACES = [p if len(p) == 5 else p + ("DATE",) for p in PLACES]
OTHER = [p for s, (_, ps) in SETS.items() if s != SET for p in ps if p[1] in FILES]
bad = 0
AMENDED = None
if any(p[4] == "AMENDED" for p in PLACES):
    heads = re.findall(r"(?m)^## Amendment \((%s)\)$" % DATE, open(SPEC, encoding="utf-8").read())
    AMENDED = heads[0] if len(heads) == 1 else None
    bad += AMENDED is None
    print(f"redate: the spec's amendment ({SPEC}): {', '.join(heads) or 'NOT FOUND'}"
          + ("" if AMENDED else "  <- FAILED, one heading expected"))
for name, path, rx, count, want in PLACES:
    value = D if want == "DATE" else AMENDED
    text = open(path, encoding="utf-8").read()
    n = len(re.findall(rx, text))
    if MODE == "write" and n == count and value:
        text = re.sub(rx, lambda m: m.group(1) + value + m.group(3), text)
        open(path, "w", encoding="utf-8").write(text)
    got = [m.group(2) for m in re.finditer(rx, text)]
    ok = bool(value) and got == [value] * count
    bad += not ok
    print(f"redate: {name} ({path}): {', '.join(got) or 'NOT FOUND'}{'' if ok else '  <- FAILED'}")
def lines(sign):
    d = subprocess.run(["git", "-c", "core.quotepath=off", "diff", "--no-color", "--no-ext-diff",
                        "--src-prefix=a/", "--dst-prefix=b/", "-U0", "74da3684", "--", *FILES],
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
for name, path, rx, count, want in PLACES:
    texts[path] = re.sub(rx, lambda m: m.group(1) + "PLACE" + m.group(3), texts[path], count=count)
for name, path, rx, count in OTHER:
    texts[path] = re.sub(rx, lambda m: m.group(1) + "OTHER" + m.group(3), texts[path], count=count)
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
NOVA_63_EOF
```

- [ ] **Step 2: The tests, and their failure.** `patch_block t5-tests`
  (the block below), then, each a command of its own:

  ```sh
  dfchk "Task 5 Step 2, before the build"
  cargo build --locked --workspace
  cargo test --locked --workspace --lib --no-run > "$P/exec63/t5-fail.txt" 2>&1; echo "exit $?"
  grep -E '^error(\[E[0-9]+\])?:' "$P/exec63/t5-fail.txt" | sort | uniq -c
  cargo test --locked --workspace --exclude nova-resolver --lib --no-run > "$P/exec63/t5-fail-ast.txt" 2>&1; echo "exit $?"
  grep -E '^error(\[E[0-9]+\])?:' "$P/exec63/t5-fail-ast.txt" | sort | uniq -c
  cargo test --locked --workspace --exclude nova-resolver --exclude nova-ast --lib --no-run; echo "exit $?"
  cargo test --locked --workspace --test parser_tests --test layout --no-run > "$P/exec63/t5-fail-int.txt" 2>&1; echo "exit $?"
  grep -E '^error(\[E[0-9]+\])?:' "$P/exec63/t5-fail-int.txt" | sort | uniq -c
  cleantmp; dfchk "Task 5 Step 2, before the runs"
  S --test layout > "$P/exec63/t5-layout.txt" 2>&1; echo "exit $?"
  grep '^test result' "$P/exec63/t5-layout.txt"; grep '^test .* FAILED$' "$P/exec63/t5-layout.txt"
  ```

  then `SH > "$P/exec63/sh-5t.txt" 2>&1` with its build, and `grep '^test
  .* FAILED$' "$P/exec63/sh-5t.txt" | sort -u`. Expected: the build
  `Finished`; `exit 101` and the lines of one or both of the two crates
  that fail, as the replay's two runs showed them: cargo stops at the
  first crate that fails, but jobs already compiling finish ("build
  failed, waiting for other jobs to finish"), so nova-resolver's,

  ```
        1 error: could not compile `nova-resolver` (lib test) due to 2 previous errors
        2 error[E0425]: cannot find function `trimmed_by_nova` in this scope
  ```

  or nova-ast's, the next command's six lines below, or both sets
  (decision 28); then, with nova-resolver left out, `exit 101` and
  exactly:

  ```
        1 error: could not compile `nova-ast` (lib test) due to 16 previous errors
        3 error[E0425]: cannot find function `deprecation` in the crate root
        4 error[E0425]: cannot find function `impl_type_name` in the crate root
        2 error[E0425]: cannot find type `AttrArg` in this scope
        6 error[E0433]: cannot find type `AttrArg` in this scope
        1 error[E0560]: struct `item::FunctionSig` has no field named `attrs`
  ```

  then `exit 0` (every other crate's unit tests compile); then `exit 101`
  and exactly:

  ```
        1 error: could not compile `nova-parser` (test "parser_tests") due to 4 previous errors
        1 error[E0425]: cannot find function `deprecation` in crate `nova_ast`
        1 error[E0432]: unresolved import `nova_ast::item::AttrArg`
        2 error[E0609]: no field `attrs` on type `&FunctionSig`
  ```

  then `exit 101`, `33 passed; 2 failed`, and
  `a_comment_beside_a_members_attribute_keeps_its_place` and
  `an_attributes_string_comes_back_as_written` FAILED (the formatter
  drops a member's attribute and a string argument); `SH` `70 passed; 2
  failed; 3 ignored` (181.17 s), the grep listing
  `the_name_fuzzer_agrees_and_gives_every_resolver_code` (E0107 is never
  given), `the_selfhost_tests_pass`, and N's own three (120 passed, 3
  failed): `an_attributes_missing_name_and_missing_paren_say_in_once`,
  `attributes_take_strings_and_go_before_members` and
  `deprecated_misuse_is_e0107_by_the_first_rule_that_applies`.

  **The differential's new cases pass here,** both compilers refusing
  them alike (decision 28). So S0's half of the code alone, then the
  differential, then the half taken back, each a command of its own:

  ```sh
  block t5-code
  git apply --include='crates/*' "$P/exec63/t5-code.patch"; git status --short | grep -c '^ M crates/'
  dfchk "Task 5 Step 2, before the S0 half's build"
  cargo build --locked --workspace
  cargo test --locked --workspace --test selfhost --no-run
  cleantmp; dfchk "Task 5 Step 2, before the S0 half's differential"
  SH the_fixed_cases_agree the_resolution_dumps_agree_on_std_the_corpus_and_the_cases > "$P/exec63/t5-half.txt" 2>&1; echo "exit $?"
  grep '^test result\|^test .* FAILED$' "$P/exec63/t5-half.txt"
  git apply -R --include='crates/*' "$P/exec63/t5-code.patch"; git status --short | grep -vc '^??'
  ```

  Expected: the S0 half applies, printing nothing, and the count is `12`
  (the tests patch's 8 files of `crates/` and the half's 4 more); each build
  `Finished`; `exit 101`, `0 passed; 2 failed` (29 s): `the_fixed_cases_agree`
  (S0 says "in attribute arguments" once, N still "in in") and
  `the_resolution_dumps_agree_on_std_the_corpus_and_the_cases` (S0's
  E0082 now lists `deprecated`, N's not); then the half taken back,
  printing nothing, and `git status --short` as after the tests patch
  (10 `M`; the 23 new cases untracked).

<!-- patch t5-tests -->
````diff
diff --git a/crates/nova-ast/src/dump.rs b/crates/nova-ast/src/dump.rs
index 4e3001e6..8f4761a1 100644
--- a/crates/nova-ast/src/dump.rs
+++ b/crates/nova-ast/src/dump.rs
@@ -1171,7 +1171,7 @@ mod tests {
             docs: vec![sp(" Adds.".to_string(), 0, 9)],
             attrs: vec![Attribute {
                 name: name("test", 11),
-                args: vec![name("should_panic", 16)],
+                args: vec![AttrArg::Ident(name("should_panic", 16))],
                 span: Span::new(10, 11, FileId::DUMMY),
             }],
             vis: Visibility::Pub,
@@ -1214,6 +1214,117 @@ mod tests {
 
     /// Every entry of [`KINDS`] is a kind, a field-less value, a literal's
     /// prefix or a kind and a value, and none is there twice.
+    /// An attribute's string argument prints as `Str:`, its quoted text
+    /// and its span, after the attribute's name; a `FunctionSig` prints its
+    /// attributes after its docs, as a `Function` does (6.3).
+    #[test]
+    fn a_string_argument_and_a_signatures_attributes() {
+        let attr = |args: Vec<AttrArg>| Attribute {
+            name: name("deprecated", 1),
+            args,
+            span: Span::new(0, 1, FileId::DUMMY),
+        };
+        let sig = FunctionSig {
+            docs: vec![sp(" Old.".to_string(), 30, 38)],
+            attrs: vec![
+                attr(vec![AttrArg::Str(sp("use \"g\"".into(), 12, 23))]),
+                attr(vec![
+                    AttrArg::Ident(name("soon", 12)),
+                    AttrArg::Str(sp(String::new(), 18, 20)),
+                ]),
+            ],
+            is_async: false,
+            name: name("f", 42),
+            generics: Vec::new(),
+            params: Vec::new(),
+            return_ty: None,
+            where_clause: Vec::new(),
+        };
+        let t = TraitDecl {
+            docs: Vec::new(),
+            attrs: Vec::new(),
+            vis: Visibility::Pub,
+            name: name("T", 50),
+            generics: Vec::new(),
+            supertraits: Vec::new(),
+            where_clause: Vec::new(),
+            items: vec![TraitItem::Required(sig)],
+        };
+        let file = File {
+            items: vec![sp(Item::Trait(t), 0, 60)],
+            newline_splits: Vec::new(),
+        };
+        assert_eq!(
+            dump_file(&file),
+            "(File\n\
+             \x20 (Item.Trait 0..60\n\
+             \x20   (TraitDecl vis=Pub name=\"T\"@50..51\n\
+             \x20     (TraitItem.Required\n\
+             \x20       (FunctionSig is_async=false name=\"f\"@42..43\n\
+             \x20         (Doc 30..38 \" Old.\")\n\
+             \x20         (Attr 0..1 \"deprecated\"@1..11 Str:\"use \\x22g\\x22\"@12..23)\n\
+             \x20         (Attr 0..1 \"deprecated\"@1..11 \"soon\"@12..16 Str:\"\"@18..20))))))\n"
+        );
+    }
+
+    /// The note of the first `@deprecated` whose one argument is a
+    /// string; none for another attribute, a bare one, an identifier or
+    /// two arguments (6.3).
+    #[test]
+    fn deprecation_reads_the_first_well_formed_note() {
+        let attr = |n: &str, args: Vec<AttrArg>| Attribute {
+            name: name(n, 1),
+            args,
+            span: Span::new(0, 1, FileId::DUMMY),
+        };
+        let s = |t: &str| AttrArg::Str(sp(t.to_string(), 0, 1));
+        let i = |t: &str| AttrArg::Ident(name(t, 0));
+        assert_eq!(crate::deprecation(&[]), None);
+        assert_eq!(
+            crate::deprecation(&[
+                attr("test", vec![s("no")]),
+                attr("deprecated", vec![]),
+                attr("deprecated", vec![i("soon")]),
+                attr("deprecated", vec![s("a"), s("b")]),
+                attr("deprecated", vec![s("use g")]),
+                attr("deprecated", vec![s("later")]),
+            ]),
+            Some("use g")
+        );
+        assert_eq!(
+            crate::deprecation(&[attr("deprecated", vec![s("")])]),
+            Some("")
+        );
+    }
+
+    /// An inherent impl's self type in E0106's and E0107's `Type::name`.
+    #[test]
+    fn an_impls_type_name_is_its_last_segment_or_an_arrays() {
+        let path = |segs: &[&str], args: Vec<Spanned<Type>>| Type::Path {
+            path: Path {
+                segments: segs.iter().map(|s| name(s, 0)).collect(),
+            },
+            args,
+        };
+        let int = sp(path(&["Int"], Vec::new()), 0, 3);
+        assert_eq!(
+            crate::impl_type_name(&path(&["Counter"], Vec::new())),
+            "Counter"
+        );
+        assert_eq!(
+            crate::impl_type_name(&path(&["a", "Box"], vec![int.clone()])),
+            "Box"
+        );
+        assert_eq!(
+            crate::impl_type_name(&Type::Array(Box::new(int.clone()))),
+            "[T]"
+        );
+        assert_eq!(
+            crate::impl_type_name(&Type::Tuple(vec![int.clone(), int])),
+            "Self"
+        );
+    }
+
     #[test]
     fn the_kinds_are_well_formed_and_distinct() {
         let mut seen = std::collections::HashSet::new();
@@ -1311,6 +1422,11 @@ mod tests {
                     forms.insert(format!("({kind}"));
                     field_forms(&mut forms, kind, fields);
                 }
+                // An attribute's argument prints as a name, or as `Str:`,
+                // its quoted text and its span (6.3): no kind of its own.
+                Decl::Enum(_) if name == "AttrArg" => {
+                    forms.insert("Str:".to_string());
+                }
                 Decl::Enum(variants) if name == "Literal" => {
                     for (v, _, _) in variants {
                         forms.insert(format!("{v}:"));
diff --git a/crates/nova-cli/tests/selfhost.rs b/crates/nova-cli/tests/selfhost.rs
index 41e70684..dbeeee1c 100644
--- a/crates/nova-cli/tests/selfhost.rs
+++ b/crates/nova-cli/tests/selfhost.rs
@@ -3617,12 +3617,13 @@ const WASM_NAME_COUNT: usize = 20;
 const PACKAGE_NAME_SEEDS: [u64; 3] = [321, 322, 323];
 const PACKAGE_NAME_COUNT: usize = 30;
 
-/// The resolver's 11 codes (spec §2). `check` gives a loose native program
-/// 8 of them; E0084 and E0085 are a `@test` function's, which only test
-/// mode keeps, and E0090 is the WASM target's (decision 8).
-const RESOLVER_CODES: [&str; 11] = [
+/// The resolver's 12 codes (spec §2; E0107 from 6.3). `check` gives a
+/// loose native program 9 of them; E0084 and E0085 are a `@test`
+/// function's, which only test mode keeps, and E0090 is the WASM target's
+/// (decision 8).
+const RESOLVER_CODES: [&str; 12] = [
     "E0001", "E0002", "E0082", "E0083", "E0084", "E0085", "E0089", "E0090", "E0092", "E0102",
-    "E0900",
+    "E0107", "E0900",
 ];
 const TEST_MODE_CODES: [&str; 2] = ["E0084", "E0085"];
 const WASM_CODES: [&str; 1] = ["E0090"];
@@ -3836,7 +3837,7 @@ fn parts_of(dump: &str) -> Vec<&str> {
 /// target. A package's input reaches the resolver, or the loader stops it
 /// with E0004 or a noted E0001, and E0004 names its entry on more than one
 /// line of a manifest, as the forms place it. Among
-/// them every one of the resolver's 11 codes, E0004 and E0001's two notes
+/// them every one of the resolver's 12 codes, E0004 and E0001's two notes
 /// occur twice or more; E0084 and E0085 only under test mode, E0090 only
 /// for the WASM target. The loose inputs of every seed are written to
 /// `names/<seed>/` and the WASM ones to `wasm-names/<seed>/`, each set
diff --git a/crates/nova-cli/tests/selfhost/cases/an_attribute_with_no_closing_paren.nova b/crates/nova-cli/tests/selfhost/cases/an_attribute_with_no_closing_paren.nova
new file mode 100644
index 00000000..ed7c48e9
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/an_attribute_with_no_closing_paren.nova
@@ -0,0 +1,6 @@
+// An attribute's arguments with no `)` after them: P0001, its words
+// saying "in" once, as every other context's do (6.3).
+@test(should_panic
+fn t() {}
+
+pub fn g() {}
diff --git a/crates/nova-cli/tests/selfhost/cases/an_attribute_with_no_name.nova b/crates/nova-cli/tests/selfhost/cases/an_attribute_with_no_name.nova
new file mode 100644
index 00000000..099bf3db
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/an_attribute_with_no_name.nova
@@ -0,0 +1,6 @@
+// An `@` with no name after it: P0001, its words saying "in" once, as
+// every other context's do (6.3).
+@
+pub fn f() {}
+
+pub fn g() {}
diff --git a/crates/nova-cli/tests/selfhost/cases/deprecated_a_string_argument.nova b/crates/nova-cli/tests/selfhost/cases/deprecated_a_string_argument.nova
new file mode 100644
index 00000000..ccaa5cee
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/deprecated_a_string_argument.nova
@@ -0,0 +1,13 @@
+// An attribute's argument is an identifier or a string, plain or raw,
+// its escapes read (6.3).
+@deprecated("use `add` instead")
+pub fn old_add(a: Int, b: Int) -> Int { a + b }
+
+@deprecated(r#"say "hi" instead"#)
+@x(a, "b\t\"c\"", r"d")
+pub fn old_greet() {}
+
+@deprecated("")
+@deprecated()
+@deprecated
+pub record R { n: Int }
diff --git a/crates/nova-cli/tests/selfhost/cases/deprecated_an_attribute_argument_of_another_kind.nova b/crates/nova-cli/tests/selfhost/cases/deprecated_an_attribute_argument_of_another_kind.nova
new file mode 100644
index 00000000..f5fecd35
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/deprecated_an_attribute_argument_of_another_kind.nova
@@ -0,0 +1,7 @@
+// An attribute's argument is an identifier or a string: anything else is
+// P0001, in words without the doubled "in" (6.3).
+@deprecated(1)
+pub fn f() {}
+
+@test(should_panic, 2.5)
+fn t() {}
diff --git a/crates/nova-cli/tests/selfhost/cases/deprecated_an_attribute_before_an_associated_type.nova b/crates/nova-cli/tests/selfhost/cases/deprecated_an_attribute_before_an_associated_type.nova
new file mode 100644
index 00000000..3d09e84e
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/deprecated_an_attribute_before_an_associated_type.nova
@@ -0,0 +1,16 @@
+// No AST node lets an associated type hold an attribute: P0001 at its
+// first `@`, the member parsed as usual, a trait's and an impl's (6.3).
+pub trait Source {
+    @deprecated("use `Out` instead") @x
+    type Item
+    fn next(self) -> Int
+}
+
+pub record S {}
+
+impl Source for S {
+    /// The item.
+    @y
+    type Item = Int
+    fn next(self) -> Int { 1 }
+}
diff --git a/crates/nova-cli/tests/selfhost/cases/deprecated_an_interpolated_attribute_string.nova b/crates/nova-cli/tests/selfhost/cases/deprecated_an_interpolated_attribute_string.nova
new file mode 100644
index 00000000..965dc696
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/deprecated_an_interpolated_attribute_string.nova
@@ -0,0 +1,6 @@
+// An attribute's string cannot interpolate: one P0001 at its first `${`,
+// the string skipped to its end, a string in the hole included (6.3).
+@deprecated("use ${"g"} or ${h} instead", soon)
+pub fn f() {}
+
+pub fn g() {}
diff --git a/crates/nova-cli/tests/selfhost/cases/deprecated_attributes_before_a_bodys_end.nova b/crates/nova-cli/tests/selfhost/cases/deprecated_attributes_before_a_bodys_end.nova
new file mode 100644
index 00000000..8d55647d
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/deprecated_attributes_before_a_bodys_end.nova
@@ -0,0 +1,18 @@
+// Attributes with no member after them are a parse error, never dropped,
+// in an impl and in a trait; before a field, an attribute stays one (6.3).
+pub record R { n: Int }
+
+impl R {
+    pub fn get(self) -> Int { self.n }
+    @deprecated("gone")
+}
+
+pub trait T {
+    fn get(self) -> Int
+    @deprecated("gone")
+}
+
+pub record F {
+    @deprecated("use `m`")
+    n: Int,
+}
diff --git a/crates/nova-cli/tests/selfhost/cases/deprecated_attributes_on_members.nova b/crates/nova-cli/tests/selfhost/cases/deprecated_attributes_on_members.nova
new file mode 100644
index 00000000..fe11ba9f
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/deprecated_attributes_on_members.nova
@@ -0,0 +1,22 @@
+// Attributes before an impl's methods and consts and a trait's required
+// and provided methods, among their docs, before `pub` (6.3).
+pub record Counter { n: Int }
+
+impl Counter {
+    /// Bumps it.
+    @deprecated("use `bump` instead")
+    /// Twice.
+    pub fn incr(self) -> Counter { Counter { n: self.n + 1 } }
+    @x
+    pub async fn later(self) -> Int { self.n }
+    @deprecated("use `MAX` instead")
+    const BIG: Int = 1
+}
+
+pub trait Shape {
+    /// The area.
+    @deprecated("use `size` instead")
+    fn area(self) -> Float
+    @deprecated(r"use `name` instead") @y
+    fn label(self) -> String { "shape" }
+}
diff --git a/crates/nova-cli/tests/selfhost/cases/resolve-test/test_with_a_string_argument_is_e0085.nova b/crates/nova-cli/tests/selfhost/cases/resolve-test/test_with_a_string_argument_is_e0085.nova
new file mode 100644
index 00000000..adfd462e
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/resolve-test/test_with_a_string_argument_is_e0085.nova
@@ -0,0 +1,9 @@
+// `@test` with a string argument: E0085, the argument in its quotes, with
+// no fix (6.3).
+@test("should_panic")
+fn t() {}
+
+@test(should_panc, r"x")
+fn u() {}
+
+fn main() {}
diff --git a/crates/nova-cli/tests/selfhost/cases/resolve/an_unknown_attribute_on_a_member_is_e0082_with_no_fix.nova b/crates/nova-cli/tests/selfhost/cases/resolve/an_unknown_attribute_on_a_member_is_e0082_with_no_fix.nova
new file mode 100644
index 00000000..6e5d15a2
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/resolve/an_unknown_attribute_on_a_member_is_e0082_with_no_fix.nova
@@ -0,0 +1,20 @@
+// An unknown attribute on a member: E0082 naming both known attributes,
+// with no fix, even when one is near (6.3).
+pub record R {}
+
+impl R {
+    @tset
+    pub fn m(self) {}
+    @deprecate("x")
+    const C: Int = 1
+}
+
+pub trait T {
+    @inline
+    fn a(self) -> Int
+}
+
+@deprecate("near")
+pub fn f() {}
+
+fn main() {}
diff --git a/crates/nova-cli/tests/selfhost/cases/resolve/deprecated_on_a_module_declaration_is_e0107.nova b/crates/nova-cli/tests/selfhost/cases/resolve/deprecated_on_a_module_declaration_is_e0107.nova
new file mode 100644
index 00000000..1c58af11
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/resolve/deprecated_on_a_module_declaration_is_e0107.nova
@@ -0,0 +1,5 @@
+// `@deprecated` cannot go on a module declaration: E0107, rule 1 (6.3).
+@deprecated("use another")
+module nowhere
+
+fn main() {}
diff --git a/crates/nova-cli/tests/selfhost/cases/resolve/deprecated_on_a_private_item_is_e0107.nova b/crates/nova-cli/tests/selfhost/cases/resolve/deprecated_on_a_private_item_is_e0107.nova
new file mode 100644
index 00000000..e7a9faf2
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/resolve/deprecated_on_a_private_item_is_e0107.nova
@@ -0,0 +1,25 @@
+// `@deprecated` needs a public item: E0107, rule 3, on a function, an
+// inherent method and the methods of a trait that is not `pub` (6.3).
+@deprecated("use `g`")
+fn f() {}
+
+pub record R {}
+
+impl R {
+    @deprecated("use `n`")
+    fn m(self) {}
+}
+
+trait Shape {
+    @deprecated("use `size`")
+    fn area(self) -> Int
+    @deprecated
+    fn label(self) -> String { "s" }
+}
+
+impl [Int] {
+    @deprecated("use `sum`")
+    fn total(self) -> Int { 0 }
+}
+
+fn main() {}
diff --git a/crates/nova-cli/tests/selfhost/cases/resolve/deprecated_on_a_trait_impls_method_is_e0107.nova b/crates/nova-cli/tests/selfhost/cases/resolve/deprecated_on_a_trait_impls_method_is_e0107.nova
new file mode 100644
index 00000000..4515d956
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/resolve/deprecated_on_a_trait_impls_method_is_e0107.nova
@@ -0,0 +1,14 @@
+// `@deprecated` cannot go on a trait impl's method: E0107, rule 1, with a
+// second note (6.3).
+pub record R {}
+
+pub trait Shape {
+    fn area(self) -> Int
+}
+
+impl Shape for R {
+    @deprecated("use another")
+    fn area(self) -> Int { 1 }
+}
+
+fn main() {}
diff --git a/crates/nova-cli/tests/selfhost/cases/resolve/deprecated_on_an_associated_const_is_e0107.nova b/crates/nova-cli/tests/selfhost/cases/resolve/deprecated_on_an_associated_const_is_e0107.nova
new file mode 100644
index 00000000..a2dbc157
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/resolve/deprecated_on_an_associated_const_is_e0107.nova
@@ -0,0 +1,9 @@
+// `@deprecated` cannot go on an impl's const: E0107, rule 1 (6.3).
+pub record R {}
+
+impl R {
+    @deprecated("use another")
+    pub const C: Int = 1
+}
+
+fn main() {}
diff --git a/crates/nova-cli/tests/selfhost/cases/resolve/deprecated_on_an_extern_block_is_e0107.nova b/crates/nova-cli/tests/selfhost/cases/resolve/deprecated_on_an_extern_block_is_e0107.nova
new file mode 100644
index 00000000..e8ec6a16
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/resolve/deprecated_on_an_extern_block_is_e0107.nova
@@ -0,0 +1,7 @@
+// `@deprecated` cannot go on an extern block: E0107, rule 1 (6.3).
+@deprecated("use another")
+extern "C" {
+    fn abs(x: Int) -> Int
+}
+
+fn main() {}
diff --git a/crates/nova-cli/tests/selfhost/cases/resolve/deprecated_on_an_impl_block_is_e0107.nova b/crates/nova-cli/tests/selfhost/cases/resolve/deprecated_on_an_impl_block_is_e0107.nova
new file mode 100644
index 00000000..808f56a4
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/resolve/deprecated_on_an_impl_block_is_e0107.nova
@@ -0,0 +1,9 @@
+// `@deprecated` cannot go on an impl block: E0107, rule 1 (6.3).
+pub record R {}
+
+@deprecated("use another")
+impl R {
+    pub fn get(self) -> Int { 1 }
+}
+
+fn main() {}
diff --git a/crates/nova-cli/tests/selfhost/cases/resolve/deprecated_on_an_import_is_e0107.nova b/crates/nova-cli/tests/selfhost/cases/resolve/deprecated_on_an_import_is_e0107.nova
new file mode 100644
index 00000000..dad54a91
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/resolve/deprecated_on_an_import_is_e0107.nova
@@ -0,0 +1,5 @@
+// `@deprecated` cannot go on an import: E0107, rule 1 (6.3).
+@deprecated("use another")
+import strings
+
+fn main() {}
diff --git a/crates/nova-cli/tests/selfhost/cases/resolve/deprecated_twice_is_e0107.nova b/crates/nova-cli/tests/selfhost/cases/resolve/deprecated_twice_is_e0107.nova
new file mode 100644
index 00000000..8606576d
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/resolve/deprecated_twice_is_e0107.nova
@@ -0,0 +1,17 @@
+// A second and a third `@deprecated` on one item: E0107, rule 2, each,
+// even a malformed one (6.3).
+@deprecated("use `g`")
+@deprecated("use `h`")
+@deprecated(soon)
+pub fn f() {}
+
+pub record R {}
+
+impl R {
+    @deprecated("a")
+    @test
+    @deprecated("b")
+    pub fn m(self) {}
+}
+
+fn main() {}
diff --git a/crates/nova-cli/tests/selfhost/cases/resolve/deprecated_well_formed_on_every_target.nova b/crates/nova-cli/tests/selfhost/cases/resolve/deprecated_well_formed_on_every_target.nova
new file mode 100644
index 00000000..1d063d78
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/resolve/deprecated_well_formed_on_every_target.nova
@@ -0,0 +1,35 @@
+// A well-formed `@deprecated` on every target it goes on: no diagnostic
+// (6.3).
+@deprecated("use `new_add` instead")
+pub fn old_add(a: Int, b: Int) -> Int { a + b }
+
+@deprecated(r#"use "Pair" instead"#)
+pub record Point { x: Int, y: Int }
+
+@deprecated("use `Hue` instead")
+pub type Shade = | Red | Blue
+
+@deprecated("use `Measure` instead")
+pub trait Shape {
+    @deprecated("use `size` instead")
+    fn area(self) -> Int
+    @deprecated("use `name` instead")
+    fn label(self) -> String { "shape" }
+}
+
+@deprecated("use `LIMIT` instead")
+pub const MAX: Int = 10
+
+impl Point {
+    @deprecated("use `at` instead")
+    pub fn origin() -> Point { Point { x: 0, y: 0 } }
+    @deprecated("use `shifted` instead")
+    pub fn moved(self) -> Point { self }
+}
+
+impl [Int] {
+    @deprecated("use `sum` instead")
+    pub fn total(self) -> Int { 0 }
+}
+
+fn main() {}
diff --git a/crates/nova-cli/tests/selfhost/cases/resolve/deprecated_with_an_empty_note_is_e0107.nova b/crates/nova-cli/tests/selfhost/cases/resolve/deprecated_with_an_empty_note_is_e0107.nova
new file mode 100644
index 00000000..07977669
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/resolve/deprecated_with_an_empty_note_is_e0107.nova
@@ -0,0 +1,11 @@
+// An empty note, or one of whitespace: E0107, rule 6 (6.3).
+@deprecated("")
+pub fn f() {}
+
+@deprecated("  \t\n ")
+pub trait T {}
+
+@deprecated(r"")
+pub const C: Int = 1
+
+fn main() {}
diff --git a/crates/nova-cli/tests/selfhost/cases/resolve/deprecated_with_an_identifier_or_two_arguments_is_e0107.nova b/crates/nova-cli/tests/selfhost/cases/resolve/deprecated_with_an_identifier_or_two_arguments_is_e0107.nova
new file mode 100644
index 00000000..37854492
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/resolve/deprecated_with_an_identifier_or_two_arguments_is_e0107.nova
@@ -0,0 +1,17 @@
+// `@deprecated` takes one string: E0107, rule 5, at the first identifier,
+// else at the second argument (6.3).
+@deprecated(soon)
+pub fn f() {}
+
+@deprecated("use `h`", later)
+pub fn g() {}
+
+@deprecated("use `i`", r"or `j`")
+pub type Shade = | Red | Blue
+
+pub trait T {
+    @deprecated(a, b)
+    fn m(self) -> Int
+}
+
+fn main() {}
diff --git a/crates/nova-cli/tests/selfhost/cases/resolve/deprecated_without_a_note_is_e0107.nova b/crates/nova-cli/tests/selfhost/cases/resolve/deprecated_without_a_note_is_e0107.nova
new file mode 100644
index 00000000..ade1dc9e
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/resolve/deprecated_without_a_note_is_e0107.nova
@@ -0,0 +1,15 @@
+// `@deprecated` needs a note: E0107, rule 4, bare and with `()` (6.3).
+@deprecated
+pub record R {}
+
+@deprecated()
+pub const C: Int = 1
+
+pub record Box<T> { v: T }
+
+impl<T> Box<T> {
+    @deprecated
+    pub fn get(self) -> T { self.v }
+}
+
+fn main() {}
diff --git a/crates/nova-cli/tests/selfhost/cases/resolve/test_on_a_member_is_e0083.nova b/crates/nova-cli/tests/selfhost/cases/resolve/test_on_a_member_is_e0083.nova
new file mode 100644
index 00000000..cf9c64a3
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/resolve/test_on_a_member_is_e0083.nova
@@ -0,0 +1,22 @@
+// `@test` on a method, an impl's const or a trait's method: E0083, its
+// kind named, in source order after the item's own (6.3).
+pub record R {}
+
+@test
+impl R {
+    @test
+    pub fn m(self) {}
+    @test
+    const C: Int = 1
+    @test
+    pub fn n(self) {}
+}
+
+pub trait T {
+    @test
+    fn a(self) -> Int
+    @test
+    fn b(self) -> Int { 1 }
+}
+
+fn main() {}
diff --git a/crates/nova-cli/tests/selfhost/fuzz.rs b/crates/nova-cli/tests/selfhost/fuzz.rs
index 0b75e6d5..32450804 100644
--- a/crates/nova-cli/tests/selfhost/fuzz.rs
+++ b/crates/nova-cli/tests/selfhost/fuzz.rs
@@ -705,14 +705,18 @@ const NAME_IMPORTS: [&str; 18] = [
 /// The attributes a mutation puts on an item: unknown ones (E0082, with a
 /// fix on a function when the name is close to `test`), `@test` (E0083 on
 /// anything but a function; a function with one is stripped under
-/// `check`), and malformed `@test`s.
-const NAME_ATTRIBUTES: [&str; 6] = [
+/// `check`), malformed `@test`s, and two `@deprecated`s (6.3): one with an
+/// identifier, E0107 wherever it lands (where it cannot go, on an item
+/// that is not public, or as not a string), and one well formed, E0107
+/// only where it cannot go or on an item that is not public.
+const NAME_ATTRIBUTES: [&str; 7] = [
     "@tset",
     "@inline",
     "@test",
     "@test(bogus)",
     "@test(should_panic, nope)",
     "@deprecated(soon)",
+    "@deprecated(\"use another\")",
 ];
 
 /// The items a mutation adds at the end of a file: a type alias (E0900), a
diff --git a/crates/nova-fmt/tests/layout.rs b/crates/nova-fmt/tests/layout.rs
index 22fb55b9..19cb8ab6 100644
--- a/crates/nova-fmt/tests/layout.rs
+++ b/crates/nova-fmt/tests/layout.rs
@@ -243,6 +243,32 @@ fn doc_comments_print_before_attributes_and_on_fields_and_variants() {
     );
 }
 
+/// An attribute's string argument prints as written, escapes and a raw
+/// string included, before an item and before a member, one a line
+/// (6.3); a second run changes nothing.
+#[test]
+fn an_attributes_string_comes_back_as_written() {
+    assert_stable("@deprecated(\"use \\\"g\\\" instead\\n\")\npub fn f() {}\n");
+    assert_stable("@deprecated(r#\"use \"g\"\"#)\npub fn f() {}\n");
+    assert_formats(
+        "impl R { @deprecated(\"use b\") @x(a, \"s\") pub fn m(self) {} @deprecated( \"c\" ) const C: Int = 1 }\ntrait T { /// Req.\n@deprecated(r\"r\") fn req(self) -> Int\n @deprecated(\"p\") fn prov(self) -> Int { 1 } }\n",
+        "impl R {\n    @deprecated(\"use b\")\n    @x(a, \"s\")\n    pub fn m(self) {}\n    @deprecated(\"c\")\n    const C: Int = 1\n}\n\ntrait T {\n    /// Req.\n    @deprecated(r\"r\")\n    fn req(self) -> Int\n    @deprecated(\"p\")\n    fn prov(self) -> Int { 1 }\n}\n",
+    );
+}
+
+/// A comment between a member's attribute and its `fn` keeps its place,
+/// and one before the attribute stays before it: a member starts at its
+/// first doc or attribute (6.3).
+#[test]
+fn a_comment_beside_a_members_attribute_keeps_its_place() {
+    assert_stable(
+        "impl R {\n    pub fn a(self) {}\n\n    // Before.\n    @deprecated(\"use a\")\n    // Between.\n    pub fn b(self) {}\n}\n",
+    );
+    assert_stable(
+        "trait T {\n    fn a(self) -> Int\n\n    // Before.\n    @deprecated(\"use a\")\n    // Between.\n    fn b(self) -> Int\n}\n",
+    );
+}
+
 #[test]
 fn a_blank_line_keeps_two_groups_of_imports_each_sorted() {
     // Spec 3.4b §6.6: as gofmt does.
diff --git a/crates/nova-parser/tests/parser_tests.rs b/crates/nova-parser/tests/parser_tests.rs
index 61a56493..5bd8a104 100644
--- a/crates/nova-parser/tests/parser_tests.rs
+++ b/crates/nova-parser/tests/parser_tests.rs
@@ -1,4 +1,4 @@
-use nova_ast::item::{ExternItem, TraitItem, TypeDef};
+use nova_ast::item::{AttrArg, Attribute, ExternItem, TraitItem, TypeDef};
 use nova_ast::{File, Item, Stmt, Visibility};
 use nova_diagnostics::FileDb;
 use nova_diagnostics::Spanned;
@@ -126,7 +126,7 @@ fn an_attribute_with_arguments_parses() {
         panic!("not a fn")
     };
     assert_eq!(f.attrs[0].args.len(), 1);
-    assert_eq!(f.attrs[0].args[0].value, "should_panic");
+    assert_eq!(ident(&f.attrs[0].args[0]), "should_panic");
 }
 
 #[test]
@@ -147,8 +147,8 @@ fn multiple_arguments_and_multiple_attributes_parse() {
     // argument onto the front instead of the back) would silently reverse
     // `@derive(Copy, Clone)` into `args = [Clone, Copy]` and nothing above
     // would catch it.
-    assert_eq!(f.attrs[0].args[0].value, "Copy");
-    assert_eq!(f.attrs[0].args[1].value, "Clone");
+    assert_eq!(ident(&f.attrs[0].args[0]), "Copy");
+    assert_eq!(ident(&f.attrs[0].args[1]), "Clone");
     assert_eq!(f.attrs[1].name.value, "test");
 }
 
@@ -185,6 +185,237 @@ fn a_bare_at_sign_is_a_parse_error_and_does_not_hang() {
     assert!(!errs.is_empty(), "expected a parse error for a bare `@`");
 }
 
+/// An identifier argument's name; panics on a string.
+fn ident(arg: &AttrArg) -> &str {
+    match arg {
+        AttrArg::Ident(name) => &name.value,
+        AttrArg::Str(_) => panic!("a string, not an identifier"),
+    }
+}
+
+/// A string argument's text and the source its span covers; panics on an
+/// identifier.
+fn string<'a>(arg: &'a AttrArg, source: &'a str) -> (&'a str, &'a str) {
+    match arg {
+        AttrArg::Str(text) => (
+            &text.value,
+            &source[text.span.start as usize..text.span.end as usize],
+        ),
+        AttrArg::Ident(_) => panic!("an identifier, not a string"),
+    }
+}
+
+/// The parse errors' words.
+fn words(errs: &[ParseError]) -> Vec<String> {
+    errs.iter().map(|e| e.to_string()).collect()
+}
+
+/// A string argument (6.3): its text with escapes read, its span over
+/// its quotes; a raw string whole; an identifier and a string together.
+#[test]
+fn an_attribute_takes_a_string_a_raw_string_and_an_identifier() {
+    let src = "@deprecated(\"use \\\"g\\\" instead\")\nfn f() { }\n";
+    let (file, errs) = parse_str(src);
+    assert!(errs.is_empty(), "{errs:?}");
+    let Item::Function(f) = &file.items[0].value else {
+        panic!("not a fn")
+    };
+    assert_eq!(f.attrs[0].name.value, "deprecated");
+    assert_eq!(
+        string(&f.attrs[0].args[0], src),
+        ("use \"g\" instead", "\"use \\\"g\\\" instead\"")
+    );
+
+    let src = "@deprecated(r#\"say \"h\"\"#)\nfn f() { }\n";
+    let (file, errs) = parse_str(src);
+    assert!(errs.is_empty(), "{errs:?}");
+    let Item::Function(f) = &file.items[0].value else {
+        panic!("not a fn")
+    };
+    assert_eq!(
+        string(&f.attrs[0].args[0], src),
+        ("say \"h\"", "r#\"say \"h\"\"#")
+    );
+
+    let src = "@x(a, \"b\", \"\")\nfn f() { }\n";
+    let (file, errs) = parse_str(src);
+    assert!(errs.is_empty(), "{errs:?}");
+    let Item::Function(f) = &file.items[0].value else {
+        panic!("not a fn")
+    };
+    let args = &f.attrs[0].args;
+    assert_eq!(args.len(), 3);
+    assert_eq!(ident(&args[0]), "a");
+    assert_eq!(string(&args[1], src), ("b", "\"b\""));
+    assert_eq!(string(&args[2], src), ("", "\"\""));
+}
+
+/// An attribute's string cannot interpolate: P0001 at its first `${`,
+/// the string skipped to its end, a string inside the hole included, and
+/// the rest parsed (6.3).
+#[test]
+fn an_attribute_string_that_interpolates_is_a_parse_error() {
+    let src = "@deprecated(\"use ${\"a\"} and ${b}\", x)\nfn f() { }\nfn g() { }\n";
+    let (file, errs) = parse_str(src);
+    assert_eq!(
+        words(&errs),
+        ["an attribute's string cannot interpolate; write the note as plain text"]
+    );
+    assert_eq!(errs[0].code(), "P0001");
+    assert_eq!(&src[errs[0].span().start as usize..][..2], "${");
+    assert_eq!(file.items.len(), 2);
+    let Item::Function(f) = &file.items[0].value else {
+        panic!("not a fn")
+    };
+    let args = &f.attrs[0].args;
+    assert_eq!(args.len(), 1, "the interpolated string is left out");
+    assert_eq!(ident(&args[0]), "x");
+}
+
+/// Any other token where an argument goes: P0001 in the new words, the
+/// doubled "in" gone.
+#[test]
+fn an_attribute_argument_that_is_neither_is_a_parse_error() {
+    let (_, errs) = parse_str("@deprecated(1)\nfn f() { }\n");
+    assert_eq!(
+        words(&errs)[0],
+        "expected identifier or string (in attribute arguments), found integer literal"
+    );
+    assert_eq!(errs[0].code(), "P0001");
+}
+
+/// An attribute with no name, and arguments with no `)`: P0001 in words
+/// that say "in" once, as every other context's do (6.3).
+#[test]
+fn an_attributes_missing_name_and_missing_paren_say_in_once() {
+    let (file, errs) = parse_str("@\nfn main() { }\n");
+    assert_eq!(
+        words(&errs),
+        ["expected identifier (in attribute name), found `fn`"]
+    );
+    assert_eq!(errs[0].code(), "P0001");
+    assert_eq!(file.items.len(), 1);
+    let (file, errs) = parse_str("@x(a\nfn main() { }\n");
+    assert_eq!(
+        words(&errs),
+        ["expected `)` (in attribute arguments), found `fn`"]
+    );
+    assert_eq!(errs[0].code(), "P0001");
+    let Item::Function(f) = &file.items[0].value else {
+        panic!("not a fn")
+    };
+    assert_eq!(ident(&f.attrs[0].args[0]), "a");
+}
+
+/// The attributes of a member's AST node, by the member's name.
+fn member_attrs<'f>(file: &'f File, name: &str) -> &'f [Attribute] {
+    for item in &file.items {
+        match &item.value {
+            Item::Impl(i) => {
+                if let Some(f) = i.functions.iter().find(|f| f.name.value == name) {
+                    return &f.attrs;
+                }
+                if let Some(c) = i.consts.iter().find(|c| c.name.value == name) {
+                    return &c.attrs;
+                }
+            }
+            Item::Trait(t) => {
+                for ti in &t.items {
+                    match ti {
+                        TraitItem::Required(s) if s.name.value == name => return &s.attrs,
+                        TraitItem::Provided(f) if f.name.value == name => return &f.attrs,
+                        _ => {}
+                    }
+                }
+            }
+            _ => {}
+        }
+    }
+    panic!("no member `{name}`")
+}
+
+/// Attributes go before a method, an `async` method and an impl's const,
+/// and before a trait's required and provided method, interleaved with
+/// docs, before `pub` (6.3).
+#[test]
+fn attributes_go_before_an_impls_and_a_traits_members() {
+    let src = "impl R {\n    /// One.\n    @deprecated(\"a\")\n    /// Two.\n    pub fn m(self) { }\n    @x\n    pub async fn n(self) { }\n    @deprecated(\"c\")\n    const C: Int = 1\n}\ntrait T {\n    /// Req.\n    @deprecated(\"r\")\n    fn req(self) -> Int\n    @deprecated(\"p\") @y\n    fn prov(self) -> Int { 1 }\n}\n";
+    let (file, errs) = parse_str(src);
+    assert!(errs.is_empty(), "{errs:?}");
+    let Item::Impl(i) = &file.items[0].value else {
+        panic!("not an impl")
+    };
+    assert_eq!(i.functions[0].docs.len(), 2);
+    assert_eq!(i.functions[0].vis, Visibility::Pub);
+    assert!(i.functions[1].is_async);
+    for (member, names) in [
+        ("m", &["deprecated"][..]),
+        ("n", &["x"][..]),
+        ("C", &["deprecated"][..]),
+        ("req", &["deprecated"][..]),
+        ("prov", &["deprecated", "y"][..]),
+    ] {
+        let got: Vec<&str> = member_attrs(&file, member)
+            .iter()
+            .map(|a| a.name.value.as_str())
+            .collect();
+        assert_eq!(got, names, "{member}");
+    }
+    let Item::Trait(t) = &file.items[1].value else {
+        panic!("not a trait")
+    };
+    let TraitItem::Required(req) = &t.items[0] else {
+        panic!("not required")
+    };
+    assert_eq!(req.docs.len(), 1);
+    assert_eq!(nova_ast::deprecation(&req.attrs), Some("r"));
+}
+
+/// An attribute before an associated type, a trait's or an impl's, is
+/// P0001 at its first `@`, and the member parses as usual (6.3).
+#[test]
+fn an_attribute_before_an_associated_type_is_a_parse_error() {
+    let src = "trait T {\n    @deprecated(\"x\") @y\n    type Item\n}\nimpl T for R {\n    @z\n    type Item = Int\n}\n";
+    let (file, errs) = parse_str(src);
+    assert_eq!(
+        words(&errs),
+        [
+            "an attribute cannot go on an associated type",
+            "an attribute cannot go on an associated type"
+        ]
+    );
+    assert!(errs.iter().all(|e| e.code() == "P0001"));
+    assert_eq!(&src[errs[0].span().start as usize..][..12], "@deprecated(");
+    assert_eq!(&src[errs[1].span().start as usize..][..2], "@z");
+    let Item::Trait(t) = &file.items[0].value else {
+        panic!("not a trait")
+    };
+    assert!(matches!(&t.items[0], TraitItem::AssocType { name, .. } if name.value == "Item"));
+    let Item::Impl(i) = &file.items[1].value else {
+        panic!("not an impl")
+    };
+    assert_eq!(i.assoc_types[0].name.value, "Item");
+}
+
+/// An attribute before a field or a variant stays a parse error, and
+/// attributes with no member after them are never dropped silently.
+#[test]
+fn an_attribute_before_a_field_or_a_body_end_is_a_parse_error() {
+    let (_, errs) = parse_str("record R {\n    @deprecated(\"x\")\n    n: Int\n}\n");
+    assert!(!errs.is_empty());
+    assert!(errs.iter().all(|e| e.code() == "P0001"));
+    let (_, errs) = parse_str("impl R {\n    @deprecated(\"x\")\n}\nfn main() { }\n");
+    assert_eq!(
+        words(&errs),
+        ["expected fn or const inside impl, found `}`"]
+    );
+    let (_, errs) = parse_str("trait T {\n    @deprecated(\"x\")\n}\nfn main() { }\n");
+    assert_eq!(
+        words(&errs),
+        ["expected `fn` (in function signature), found `}`"]
+    );
+}
+
 #[test]
 fn fixture_sum_type() {
     let (ok, errs) = parse_fixture("sum_type");
diff --git a/crates/nova-parser/tests/snapshots/parser_tests__snapshot_trait_with_associated_type.snap b/crates/nova-parser/tests/snapshots/parser_tests__snapshot_trait_with_associated_type.snap
index 3749b8e7..9452b5d2 100644
--- a/crates/nova-parser/tests/snapshots/parser_tests__snapshot_trait_with_associated_type.snap
+++ b/crates/nova-parser/tests/snapshots/parser_tests__snapshot_trait_with_associated_type.snap
@@ -42,6 +42,7 @@ Some(
                             Required(
                                 FunctionSig {
                                     docs: [],
+                                    attrs: [],
                                     is_async: false,
                                     name: Spanned {
                                         value: "next",
diff --git a/crates/nova-resolver/src/dump_test_program.txt b/crates/nova-resolver/src/dump_test_program.txt
index 841af203..68b12b06 100644
--- a/crates/nova-resolver/src/dump_test_program.txt
+++ b/crates/nova-resolver/src/dump_test_program.txt
@@ -65,13 +65,13 @@
     (Primary "main":90..94 "not supported yet"))
   (Error "E0089" "`Int` is already a built-in type; a type declared under this name could never be referred to in a type annotation, since `Int` in a type position never resolves to a declaration under this name"
     (Primary "main":111..114 "redeclares a built-in type name"))
-  (Error "E0082" "unknown attribute `@tset`; known attributes are: test"
+  (Error "E0082" "unknown attribute `@tset`; known attributes are: test, deprecated"
     (Primary "main":127..131 "unknown attribute")
     (Fix "change `tset` to `test`"
       (Edit "main":127..131 "test")))
   (Error "E0083" "`@test` can only be applied to a function, not a record"
     (Primary "main":188..192 "not a function"))
-  (Error "E0082" "unknown attribute `@bogus`; known attributes are: test"
+  (Error "E0082" "unknown attribute `@bogus`; known attributes are: test, deprecated"
     (Primary "main":206..211 "unknown attribute"))
   (Error "E0002" "duplicate definition of `println`"
     (Primary "main":403..410 "redefined here")
diff --git a/crates/nova-resolver/src/lib.rs b/crates/nova-resolver/src/lib.rs
index 3c710c94..7a0e7e17 100644
--- a/crates/nova-resolver/src/lib.rs
+++ b/crates/nova-resolver/src/lib.rs
@@ -3997,6 +3997,165 @@ mod tests {
         diags.iter().map(|d| d.code.as_str()).collect()
     }
 
+    // === Phase 6.3: `@deprecated` (spec
+    // docs/superpowers/specs/2026-12-01-phase-6-3-before-the-freeze-design.md §3.1.4) ===
+
+    /// `src`'s attribute diagnostics, E0082, E0083, E0085 and E0107, each
+    /// as its code, words, labels with the text they cover, notes and
+    /// fixes' titles.
+    fn attribute_diagnostics(src: &str) -> Vec<String> {
+        let (tokens, _) = lex(src, FileId::DUMMY);
+        let (ast, errs) = parse(&tokens, FileId::DUMMY);
+        assert!(errs.is_empty(), "parse errors: {errs:?}");
+        let r = resolve(&ast.expect("no AST"));
+        r.diagnostics
+            .iter()
+            .filter(|d| ["E0082", "E0083", "E0085", "E0107"].contains(&d.code.as_str()))
+            .map(|d| {
+                let labels: Vec<String> = d
+                    .labels
+                    .iter()
+                    .map(|l| {
+                        let at = &src[l.span.start as usize..l.span.end as usize];
+                        format!("{} at {at}", l.message)
+                    })
+                    .collect();
+                let fixes: Vec<&str> = d.fixes.iter().map(|f| f.title.as_str()).collect();
+                format!(
+                    "{} {} {labels:?} {:?} {fixes:?}",
+                    d.code, d.message, d.notes
+                )
+            })
+            .collect()
+    }
+
+    const GOES_ON: &str = "`@deprecated` goes on a public function, record, sum type, trait or const, an inherent method, or a trait's method";
+
+    /// E0107's first rule: `@deprecated` where it cannot go, in each kind,
+    /// labelled at the attribute's name, with the note, and on a trait
+    /// impl's method a second note.
+    #[test]
+    fn deprecated_cannot_go_on_these() {
+        for (src, kind) in [
+            (
+                "@deprecated(\"x\")\nimpl R {}\nrecord R {}\n",
+                "an impl block",
+            ),
+            ("@deprecated(\"x\")\nimport io\n", "an import"),
+            ("@deprecated(\"x\")\nmodule m\n", "a module declaration"),
+            (
+                "@deprecated(\"x\")\nextern \"C\" { fn abs(x: Int) -> Int }\n",
+                "an extern block",
+            ),
+            (
+                "record R {}\nimpl R {\n    @deprecated(\"x\")\n    pub const C: Int = 1\n}\n",
+                "an associated const",
+            ),
+        ] {
+            assert_eq!(
+                attribute_diagnostics(src),
+                [format!("E0107 `@deprecated` cannot be applied to {kind} [\"cannot be deprecated at deprecated\"] [{GOES_ON:?}] []")],
+                "{src}"
+            );
+        }
+        assert_eq!(
+            attribute_diagnostics(
+                "record R {}\ntrait T { fn m(self) }\nimpl T for R {\n    @deprecated(\"x\")\n    fn m(self) {}\n}\n"
+            ),
+            [format!("E0107 `@deprecated` cannot be applied to a method of a trait impl [\"cannot be deprecated at deprecated\"] [{GOES_ON:?}, \"deprecate the trait's method instead\"] []")]
+        );
+    }
+
+    /// E0107's rules 2 to 6, in their order, each `@deprecated` getting at
+    /// most one: twice, not public (a trait's method by its trait), no
+    /// note, not one string, an empty note.
+    #[test]
+    fn deprecated_misuse_follows_the_rules_in_order() {
+        let cases: &[(&str, &str)] = &[
+            (
+                "@deprecated(\"a\")\n@deprecated(\"b\")\n@deprecated(soon)\npub fn f() {}\n",
+                "E0107 `f` is marked `@deprecated` twice [\"a second `@deprecated` at deprecated\"] [] []\n\
+                 E0107 `f` is marked `@deprecated` twice [\"a second `@deprecated` at deprecated\"] [] []",
+            ),
+            (
+                "@deprecated\nfn f() {}\n",
+                "E0107 `@deprecated` needs a public item, and `f` is not `pub` [\"not public at deprecated\"] [] []",
+            ),
+            (
+                "record R {}\nimpl R {\n    @deprecated(\"a\")\n    fn m(self) {}\n}\n",
+                "E0107 `@deprecated` needs a public item, and `R::m` is not `pub` [\"not public at deprecated\"] [] []",
+            ),
+            (
+                "trait T {\n    @deprecated(\"a\")\n    fn m(self)\n    @deprecated()\n    fn n(self) {}\n}\n",
+                "E0107 `@deprecated` needs a public item, and the trait `T` is not `pub` [\"not public at deprecated\"] [] []\n\
+                 E0107 `@deprecated` needs a public item, and the trait `T` is not `pub` [\"not public at deprecated\"] [] []",
+            ),
+            (
+                "@deprecated\npub record R {}\n@deprecated()\npub const C: Int = 1\n",
+                "E0107 `@deprecated` needs a note saying what to use instead [\"no note at deprecated\"] [\"write `@deprecated(\\\"...\\\")`\"] []\n\
+                 E0107 `@deprecated` needs a note saying what to use instead [\"no note at deprecated\"] [\"write `@deprecated(\\\"...\\\")`\"] []",
+            ),
+            (
+                "@deprecated(soon)\npub fn f() {}\n@deprecated(\"a\", later)\npub fn g() {}\n@deprecated(\"a\", r\"b\")\npub fn h() {}\n",
+                "E0107 `@deprecated` takes one argument, a string [\"not a string at soon\"] [] []\n\
+                 E0107 `@deprecated` takes one argument, a string [\"not a string at later\"] [] []\n\
+                 E0107 `@deprecated` takes one argument, a string [\"a second argument at r\\\"b\\\"\"] [] []",
+            ),
+            (
+                "@deprecated(\" \\t\")\npub trait T {}\n@deprecated(\"\")\npub type S = | A | B\n",
+                "E0107 `@deprecated`'s note is empty [\"say what to use instead at \\\" \\\\t\\\"\"] [] []\n\
+                 E0107 `@deprecated`'s note is empty [\"say what to use instead at \\\"\\\"\"] [] []",
+            ),
+        ];
+        for (src, want) in cases {
+            assert_eq!(attribute_diagnostics(src).join("\n"), *want, "{src}");
+        }
+        // Whitespace is what std's `trim` trims: a form feed is a note.
+        assert!(trimmed_by_nova(char::from_u32(0x3000).expect("a char")));
+        assert!(!trimmed_by_nova(char::from_u32(0x0C).expect("a char")));
+    }
+
+    /// A well-formed `@deprecated` on each target it goes on gives
+    /// nothing: a function, a component, a record, a sum, a trait, a
+    /// const, an inherent method or associated function, and a public
+    /// trait's required and provided methods (an `[T]` impl's too).
+    #[test]
+    fn deprecated_goes_on_these() {
+        let src = "@deprecated(\"use g\")\npub fn f() {}\n\
+                   @deprecated(\"use H\")\npub component C() { view { text(\"c\") } }\n\
+                   @deprecated(r\"use S\")\npub record R {}\n\
+                   @deprecated(\"use T\")\npub type Shade = | Red | Blue\n\
+                   @deprecated(\"use U\")\npub trait Tr {\n    @deprecated(\"use b\")\n    fn a(self) -> Int\n    @deprecated(\"use d\")\n    fn c(self) -> Int { 1 }\n}\n\
+                   @deprecated(\"use K\")\npub const K: Int = 1\n\
+                   impl R {\n    @deprecated(\"use new\")\n    pub fn old() -> R { R {} }\n    @deprecated(\"use b\")\n    pub fn a(self) {}\n}\n\
+                   impl [Int] {\n    @deprecated(\"use sum\")\n    pub fn total(self) -> Int { 0 }\n}\n";
+        assert_eq!(attribute_diagnostics(src), Vec::<String>::new());
+    }
+
+    /// Members' attributes, after the item's own, in source order: E0083
+    /// for `@test` in each member kind, E0082 with no fix; a function's
+    /// `@test("x")` is E0085, the argument in quotes, with no fix; E0082's
+    /// list names both attributes, its fix the nearer.
+    #[test]
+    fn members_attributes_are_validated_in_source_order() {
+        let src = "record R {}\n@bogus\nimpl R {\n    @tset\n    pub fn a(self) {}\n    @test\n    const C: Int = 1\n    @test\n    pub fn b(self) {}\n}\n\
+                   trait T {\n    @test\n    fn m(self)\n}\n\
+                   @test(\"x\")\nfn t() {}\n\
+                   @deprecate\npub fn d() {}\n";
+        assert_eq!(
+            attribute_diagnostics(src),
+            [
+                "E0082 unknown attribute `@bogus`; known attributes are: test, deprecated [\"unknown attribute at bogus\"] [] []",
+                "E0082 unknown attribute `@tset`; known attributes are: test, deprecated [\"unknown attribute at tset\"] [] []",
+                "E0083 `@test` can only be applied to a function, not an associated const [\"not a function at test\"] [] []",
+                "E0083 `@test` can only be applied to a function, not a method [\"not a function at test\"] [] []",
+                "E0083 `@test` can only be applied to a function, not a trait method [\"not a function at test\"] [] []",
+                "E0085 unknown `@test` argument `\"x\"`; the accepted arguments are: should_panic [\"unknown argument at \\\"x\\\"\"] [] []",
+                "E0082 unknown attribute `@deprecate`; known attributes are: test, deprecated [\"unknown attribute at deprecate\"] [] [\"change `deprecate` to `deprecated`\"]",
+            ]
+        );
+    }
+
     // === Phase 3.3a: import tables (spec
     // docs/superpowers/specs/2026-10-08-phase-3-3a-local-packages-design.md §4.5) ===
 
diff --git a/selfhost/src/parser_tests.nova b/selfhost/src/parser_tests.nova
index 1b102278..e0adaae3 100644
--- a/selfhost/src/parser_tests.nova
+++ b/selfhost/src/parser_tests.nova
@@ -180,3 +180,81 @@ fn one_hundred_and_twenty_eight_parentheses_parse_and_129_are_p0002() {
     )
     assert_eq(dump_ast(parenthesised(129)), expected)
 }
+
+@test
+fn attributes_take_strings_and_go_before_members() {
+    // An attribute's argument is an identifier or a string, plain or raw,
+    // escapes read; attributes go before an impl's methods and consts and
+    // a trait's methods; before an associated type, and a string that
+    // interpolates, are P0001 (6.3, grammar.rs's `parse_attr_arg`).
+    let hole = "$" + "{s}"
+    let source = "@deprecated(\"use \\\"g\\\"\") @x(a, r\"b\")\npub fn f() {}\nimpl R {\n    @deprecated(\"m\")\n    pub fn m(self) {}\n    @y const C: Int = 1\n}\ntrait T {\n    @deprecated(\"r\") fn r(self)\n    @z type Item\n    @deprecated(\""
+        + hole
+        + "\") fn p(self) {}\n}\n"
+    let expected = ast_lines(
+        [
+            "(File",
+            "  (Item.Function 0..50",
+            "    (Function vis=Pub is_async=false is_component=false name=\"f\"@44..45",
+            "      (Attr 0..1 \"deprecated\"@1..11 Str:\"use \\x22g\\x22\"@12..23)",
+            "      (Attr 25..26 \"x\"@26..27 \"a\"@28..29 Str:\"b\"@31..35)",
+            "      (Block 48..50)))",
+            "  (Item.Impl 51..128",
+            "    (ImplBlock",
+            "      (Type.Path 56..57 path=\"R\"@56..57)",
+            "      (Function vis=Pub is_async=false is_component=false name=\"m\"@92..93",
+            "        (Attr 64..65 \"deprecated\"@65..75 Str:\"m\"@76..79)",
+            "        (Param is_mut=false name=\"self\"@94..98",
+            "          (Type.Infer 94..98))",
+            "        (Block 100..102))",
+            "      (ConstDecl vis=Private name=\"C\"@116..117",
+            "        (Attr 107..108 \"y\"@108..109)",
+            "        (Type.Path 119..122 path=\"Int\"@119..122)",
+            "        (Expr.Lit 125..126 Int:1))))",
+            "  (Item.Trait 129..227",
+            "    (TraitDecl vis=Private name=\"T\"@135..136",
+            "      (TraitItem.Required",
+            "        (FunctionSig is_async=false name=\"r\"@163..164",
+            "          (Attr 143..144 \"deprecated\"@144..154 Str:\"r\"@155..158)",
+            "          (Param is_mut=false name=\"self\"@165..169",
+            "            (Type.Infer 165..169))))",
+            "      (TraitItem.AssocType name=\"Item\"@183..187)",
+            "      (TraitItem.Provided",
+            "        (Function vis=Private is_async=false is_component=false name=\"p\"@215..216",
+            "          (Attr 192..193 \"deprecated\"@193..203)",
+            "          (Param is_mut=false name=\"self\"@217..221",
+            "            (Type.Infer 217..221))",
+            "          (Block 223..225))))))",
+            "PARSE 175 176 an attribute cannot go on an associated type",
+            "PARSE 205 207 an attribute's string cannot interpolate; write the note as plain text",
+        ],
+    )
+    assert_eq(dump_ast(source), expected)
+}
+
+@test
+fn an_attributes_missing_name_and_missing_paren_say_in_once() {
+    // An attribute with no name, and arguments with no `)`: P0001 in words
+    // that say "in" once, as every other context's do (6.3).
+    let expected = ast_lines(
+        [
+            "(File",
+            "  (Item.Function 0..15",
+            "    (Function vis=Private is_async=false is_component=false name=\"main\"@5..9",
+            "      (Block 12..15))))",
+            "PARSE 2 4 expected identifier (in attribute name), found `fn`",
+        ],
+    )
+    assert_eq(dump_ast("@\nfn main() { }\n"), expected)
+    let expected = ast_lines(
+        [
+            "(File",
+            "  (Item.Function 0..18",
+            "    (Function vis=Private is_async=false is_component=false name=\"main\"@8..12",
+            "      (Attr 0..1 \"x\"@1..2 \"a\"@3..4)",
+            "      (Block 15..18))))",
+            "PARSE 5 7 expected `)` (in attribute arguments), found `fn`",
+        ],
+    )
+    assert_eq(dump_ast("@x(a\nfn main() { }\n"), expected)
+}
diff --git a/selfhost/src/resolver_tests.nova b/selfhost/src/resolver_tests.nova
index 1f04facf..e83c473e 100644
--- a/selfhost/src/resolver_tests.nova
+++ b/selfhost/src/resolver_tests.nova
@@ -204,3 +204,30 @@ fn an_unknown_attribute_on_a_function_offers_the_nearest_known_one() {
     assert_eq(closest("abcde", ["axxde"]).unwrap_or("-"), "-")
     assert_eq(distance("cuont", "count"), 1)
 }
+
+@test
+fn deprecated_misuse_is_e0107_by_the_first_rule_that_applies() {
+    // E0107's rules in order, one at most for each `@deprecated`, a
+    // member's after its item's, labelled at the attribute's name, its
+    // identifier or its string (6.3; S0's
+    // `deprecated_misuse_follows_the_rules_in_order`).
+    let source = "@deprecated(\"a\")\n@deprecated\nfn f() {}\npub record R {}\n@deprecated(\"x\")\nimpl R {\n    @deprecated(soon)\n    pub fn m(self) {}\n    @test\n    const C: Int = 1\n}\ntrait T {\n    @deprecated(\"t\")\n    fn t(self)\n}\n@deprecated(\" \")\npub const K: Int = 1\nfn main() {}\n"
+    let r = resolve_sources([("main", source)])
+    let mut got: Vec<String> = Vec::new()
+    for d in r.diagnostics.iter() {
+        let l = d.labels.at(0)
+        got.push(
+            "${d.code} ${d.message} ${l.span.start}..${l.span.end} ${l.message} ${d.notes.len()}",
+        )
+    }
+    let expected = [
+        "E0107 `@deprecated` needs a public item, and `f` is not `pub` 1..11 not public 0",
+        "E0107 `f` is marked `@deprecated` twice 18..28 a second `@deprecated` 0",
+        "E0107 `@deprecated` cannot be applied to an impl block 56..66 cannot be deprecated 1",
+        "E0107 `@deprecated` takes one argument, a string 97..101 not a string 0",
+        "E0083 `@test` can only be applied to a function, not an associated const 130..134 not a function 0",
+        "E0107 `@deprecated` needs a public item, and the trait `T` is not `pub` 173..183 not public 0",
+        "E0107 `@deprecated`'s note is empty 218..221 say what to use instead 0",
+    ]
+    assert_eq("\n".join(got.to_array()), "\n".join(expected))
+}
````

- [ ] **Step 3: The code.** `patch_block t5-code` (the block below).

<!-- patch t5-code -->
````diff
diff --git a/crates/nova-ast/src/dump.rs b/crates/nova-ast/src/dump.rs
index 8f4761a1..c716dabb 100644
--- a/crates/nova-ast/src/dump.rs
+++ b/crates/nova-ast/src/dump.rs
@@ -46,9 +46,9 @@ use nova_diagnostics::{Span, Spanned};
 
 use crate::expr::{Expr, FieldInit, Literal, MatchArm, StringPart, ViewArg, ViewNode};
 use crate::item::{
-    AssocTypeBinding, Attribute, ConstDecl, ExternBlock, ExternItem, Function, FunctionSig,
-    ImplBlock, Import, ImportKind, Module, Param, Record, RecordField, TraitDecl, TraitItem,
-    TypeDecl, TypeDef, Variant, WhereBound,
+    AssocTypeBinding, AttrArg, Attribute, ConstDecl, ExternBlock, ExternItem, Function,
+    FunctionSig, ImplBlock, Import, ImportKind, Module, Param, Record, RecordField, TraitDecl,
+    TraitItem, TypeDecl, TypeDef, Variant, WhereBound,
 };
 use crate::pattern::{FieldPat, Pattern};
 use crate::ty::{Type, TypeParam};
@@ -61,7 +61,8 @@ use crate::{Block, File, Item, Path, Stmt};
 /// `bool` field's two values and `children=`'s two, after their node's
 /// kind, as `(Kind key=value`. Every struct, enum variant and `bool` field
 /// of the tree is here: `every_declared_form_is_listed` reads them from
-/// this crate's sources and fails until a new one is listed.
+/// this crate's sources and fails until a new one is listed. An
+/// attribute's argument has no kind: a name, or `Str:` (6.3).
 pub const KINDS: &[&str] = &[
     // The 24 structs (`Attribute` is `Attr`, `NewlineSplit` is `Split`),
     // and the `///` lines.
@@ -404,7 +405,13 @@ impl Dump {
             self.name(&attr.name);
             for arg in &attr.args {
                 self.out.push(' ');
-                self.name(arg);
+                match arg {
+                    AttrArg::Ident(name) => self.name(name),
+                    AttrArg::Str(text) => {
+                        self.out.push_str("Str:");
+                        self.name(text);
+                    }
+                }
             }
             self.close();
         }
@@ -506,6 +513,7 @@ impl Dump {
         self.name_field("name", &f.name);
         let depth = depth + 1;
         self.docs(depth, &f.docs);
+        self.attrs(depth, &f.attrs);
         self.generics(depth, &f.generics);
         self.params(depth, &f.params);
         if let Some(t) = &f.return_ty {
diff --git a/crates/nova-ast/src/item.rs b/crates/nova-ast/src/item.rs
index c1d74db2..9ef111be 100644
--- a/crates/nova-ast/src/item.rs
+++ b/crates/nova-ast/src/item.rs
@@ -7,18 +7,63 @@ use crate::{expr::Expr, ty::Type, Block, Path};
 /// Re-export from expr for convenience (AssignOp needed by callers of item).
 pub use crate::expr::AssignOp;
 
-/// An `@name` or `@name(arg, ...)` attribute on an item.
+/// An `@name` or `@name(arg, ...)` attribute on an item or a member.
 ///
-/// Arguments are bare identifiers, not expressions: the two forms the spec uses
-/// are `@test(should_panic)` and `@derive(Copy, Clone)`, both identifier lists.
-/// Widening this to expressions later is additive; narrowing it would not be.
+/// An argument is a bare identifier (`@test(should_panic)`) or a string
+/// (`@deprecated("use g instead")`), never an expression. Widening it
+/// later is additive; narrowing it would not be.
 #[derive(Debug, Clone)]
 pub struct Attribute {
     pub name: Spanned<String>,
-    pub args: Vec<Spanned<String>>,
+    pub args: Vec<AttrArg>,
     pub span: Span,
 }
 
+/// One argument of an [`Attribute`].
+#[derive(Debug, Clone)]
+pub enum AttrArg {
+    /// A bare identifier.
+    Ident(Spanned<String>),
+    /// A string literal: its text, escapes read, spanned over its
+    /// quotes (a raw string's `r"…"` or `r#"…"#` whole).
+    Str(Spanned<String>),
+}
+
+impl AttrArg {
+    /// The span the argument covers in the source.
+    pub fn span(&self) -> Span {
+        match self {
+            AttrArg::Ident(s) | AttrArg::Str(s) => s.span,
+        }
+    }
+}
+
+/// The note of the first `@deprecated` in `attrs` whose one argument is
+/// a string: what the type checker, `nova doc` and the language server
+/// read, once the resolver has accepted the attributes (6.3).
+pub fn deprecation(attrs: &[Attribute]) -> Option<&str> {
+    attrs.iter().find_map(|a| match a.args.as_slice() {
+        [AttrArg::Str(note)] if a.name.value == "deprecated" => Some(note.value.as_str()),
+        _ => None,
+    })
+}
+
+/// How E0106 and E0107 name an inherent impl's self type, before a
+/// method's `::name` (6.3): its last path segment without arguments
+/// (`Counter`, `Box` for `Box<T>`), `[T]` for an array, whatever its
+/// element, and `Self` for a type no impl can name.
+pub fn impl_type_name(ty: &Type) -> String {
+    match ty {
+        Type::Path { path, .. } => path
+            .segments
+            .last()
+            .map(|s| s.value.clone())
+            .unwrap_or_default(),
+        Type::Array(_) => "[T]".to_string(),
+        _ => "Self".to_string(),
+    }
+}
+
 /// Visibility of a declaration.
 #[derive(Debug, Clone, Copy, PartialEq, Eq)]
 pub enum Visibility {
@@ -176,6 +221,9 @@ pub struct FunctionSig {
     /// the `///` (spec
     /// `docs/superpowers/specs/2026-10-07-phase-3-1-formatter-design.md` §4).
     pub docs: Vec<Spanned<String>>,
+    /// A required trait method's attributes (6.3); an `extern` block's
+    /// functions, which share this node, keep it empty.
+    pub attrs: Vec<Attribute>,
     pub is_async: bool,
     pub name: Spanned<String>,
     pub generics: Vec<crate::ty::TypeParam>,
diff --git a/crates/nova-ast/src/lib.rs b/crates/nova-ast/src/lib.rs
index fba2a8cd..9a314246 100644
--- a/crates/nova-ast/src/lib.rs
+++ b/crates/nova-ast/src/lib.rs
@@ -19,9 +19,9 @@ pub mod ty;
 
 pub use expr::{BinOp, Expr, FieldInit, Literal, MatchArm, StringPart, UnOp, ViewArg, ViewNode};
 pub use item::{
-    AssignOp, AssocTypeBinding, ConstDecl, ExternBlock, Function, ImplBlock, Import,
-    Module as ModuleDecl, Param, Record, RecordField, TraitDecl, TraitItem, TypeDecl, Visibility,
-    WhereBound,
+    deprecation, impl_type_name, AssignOp, AssocTypeBinding, AttrArg, Attribute, ConstDecl,
+    ExternBlock, Function, ImplBlock, Import, Module as ModuleDecl, Param, Record, RecordField,
+    TraitDecl, TraitItem, TypeDecl, Visibility, WhereBound,
 };
 pub use pattern::Pattern;
 pub use ty::{Type, TypeParam};
diff --git a/crates/nova-fmt/src/print/item.rs b/crates/nova-fmt/src/print/item.rs
index 47d3cecd..3d198126 100644
--- a/crates/nova-fmt/src/print/item.rs
+++ b/crates/nova-fmt/src/print/item.rs
@@ -3,9 +3,9 @@
 //! "Items").
 
 use nova_ast::item::{
-    AssocTypeBinding, Attribute, ConstDecl, ExternBlock, ExternItem, Function, FunctionSig,
-    ImplBlock, Import, ImportKind, Param, Record, RecordField, TraitDecl, TraitItem, TypeDecl,
-    TypeDef, Variant, Visibility, WhereBound,
+    AssocTypeBinding, AttrArg, Attribute, ConstDecl, ExternBlock, ExternItem, Function,
+    FunctionSig, ImplBlock, Import, ImportKind, Param, Record, RecordField, TraitDecl, TraitItem,
+    TypeDecl, TypeDef, Variant, Visibility, WhereBound,
 };
 use nova_ast::ty::{Type, TypeParam};
 use nova_ast::Item;
@@ -69,15 +69,24 @@ impl<'s, 't> Printer<'s, 't> {
         ])
     }
 
-    /// Attributes, one per line.
+    /// Attributes, one per line: an identifier argument by its name, a
+    /// string as its source text, escapes and a raw string as written
+    /// (6.3), as literals print.
     fn attrs(&self, attrs: &[Attribute]) -> Doc {
         let mut parts = Vec::new();
         for a in attrs {
             let args = if a.args.is_empty() {
                 String::new()
             } else {
-                let names: Vec<&str> = a.args.iter().map(|x| x.value.as_str()).collect();
-                format!("({})", names.join(", "))
+                let args: Vec<&str> = a
+                    .args
+                    .iter()
+                    .map(|x| match x {
+                        AttrArg::Ident(name) => name.value.as_str(),
+                        AttrArg::Str(text) => self.src.slice(text.span),
+                    })
+                    .collect();
+                format!("({})", args.join(", "))
             };
             parts.push(text(format!("@{}{args}", a.name.value)));
             parts.push(Doc::HardLine);
@@ -562,7 +571,7 @@ impl<'s, 't> Printer<'s, 't> {
         let keyword = self.src.start_with(s.name.span.start, &FN_KEYWORDS);
         let words = if s.is_async { "async fn " } else { "fn " };
         concat(vec![
-            self.item_head(&s.docs, &[], keyword),
+            self.item_head(&s.docs, &s.attrs, keyword),
             text(words),
             self.signature(
                 &s.name,
@@ -579,19 +588,24 @@ impl<'s, 't> Printer<'s, 't> {
     fn member_extent(&self, m: Member) -> (u32, u32) {
         match m {
             Member::Fn(f) | Member::Trait(TraitItem::Provided(f)) => (
-                self.member_start(&f.docs, f.name.span.start, &FN_KEYWORDS),
+                self.member_start(&f.docs, &f.attrs, f.name.span.start, &FN_KEYWORDS),
                 f.body.span.end,
             ),
             Member::Const(c) => (
-                self.member_start(&c.docs, c.name.span.start, &[Token::Const, Token::Pub]),
+                self.member_start(
+                    &c.docs,
+                    &c.attrs,
+                    c.name.span.start,
+                    &[Token::Const, Token::Pub],
+                ),
                 c.value.span.end,
             ),
             Member::Binding(b) => (
-                self.member_start(&b.docs, b.name.span.start, &[Token::Type]),
+                self.member_start(&b.docs, &[], b.name.span.start, &[Token::Type]),
                 self.ty_end(&b.ty),
             ),
             Member::Trait(TraitItem::Required(s)) | Member::Extern(ExternItem::Fn(s)) => (
-                self.member_start(&s.docs, s.name.span.start, &FN_KEYWORDS),
+                self.member_start(&s.docs, &s.attrs, s.name.span.start, &FN_KEYWORDS),
                 self.sig_end(s),
             ),
             Member::Trait(TraitItem::AssocType { docs, name, bounds }) => {
@@ -600,17 +614,28 @@ impl<'s, 't> Printer<'s, 't> {
                     .and_then(|b| b.value.segments.last())
                     .map_or(name.span.end, |s| s.span.end);
                 (
-                    self.member_start(docs, name.span.start, &[Token::Type]),
+                    self.member_start(docs, &[], name.span.start, &[Token::Type]),
                     end,
                 )
             }
         }
     }
 
-    fn member_start(&self, docs: &[Spanned<String>], name: u32, keywords: &[Token]) -> u32 {
-        match docs.first() {
-            Some(d) => d.span.start,
-            None => self.src.start_with(name, keywords),
+    /// Where a member starts: at the first of its first doc and its first
+    /// attribute's `@` (6.3), else at its keywords.
+    fn member_start(
+        &self,
+        docs: &[Spanned<String>],
+        attrs: &[Attribute],
+        name: u32,
+        keywords: &[Token],
+    ) -> u32 {
+        let doc = docs.first().map(|d| d.span.start);
+        let attr = attrs.first().map(|a| a.span.start);
+        match (doc, attr) {
+            (Some(d), Some(a)) => d.min(a),
+            (Some(start), None) | (None, Some(start)) => start,
+            (None, None) => self.src.start_with(name, keywords),
         }
     }
 
diff --git a/crates/nova-parser/src/grammar.rs b/crates/nova-parser/src/grammar.rs
index 33839a3a..e0122cbf 100644
--- a/crates/nova-parser/src/grammar.rs
+++ b/crates/nova-parser/src/grammar.rs
@@ -9,9 +9,9 @@ use nova_ast::{
         AssignOp, BinOp, Expr, FieldInit, Literal, MatchArm, StringPart, UnOp, ViewArg, ViewNode,
     },
     item::{
-        AssocTypeBinding, Attribute, ConstDecl, ExternBlock, ExternItem, Function, FunctionSig,
-        ImplBlock, Import, ImportKind, Module, Param, Record, RecordField, TraitDecl, TraitItem,
-        TypeDecl, TypeDef, Variant, Visibility, WhereBound,
+        AssocTypeBinding, AttrArg, Attribute, ConstDecl, ExternBlock, ExternItem, Function,
+        FunctionSig, ImplBlock, Import, ImportKind, Module, Param, Record, RecordField, TraitDecl,
+        TraitItem, TypeDecl, TypeDef, Variant, Visibility, WhereBound,
     },
     pattern::{FieldPat, Pattern},
     ty::{Type, TypeParam},
@@ -27,6 +27,25 @@ use crate::{ParseError, MAX_DEPTH};
 const MISPLACED_DOC: &str =
     "a doc comment must come right before an item, a field or a variant; use `//` for a plain comment";
 
+/// P0001 at the first `${` of an attribute's string argument (6.3): an
+/// argument is a literal, and the AST holds no expression there.
+const ATTR_STRING_INTERPOLATES: &str =
+    "an attribute's string cannot interpolate; write the note as plain text";
+
+/// P0001 at the first `@` of attributes before an associated type, which
+/// no AST node lets hold one (6.3).
+const ATTR_ON_ASSOC_TYPE: &str = "an attribute cannot go on an associated type";
+
+/// What [`Parser::parse_attr_arg`] found.
+enum AttrArgParse {
+    /// An argument.
+    Arg(AttrArg),
+    /// A string that interpolates, reported and skipped.
+    Interpolated,
+    /// No argument: reported, and the list ends.
+    Missing,
+}
+
 // ---------------------------------------------------------------------------
 // Parser state
 // ---------------------------------------------------------------------------
@@ -529,7 +548,8 @@ impl<'a> Parser<'a> {
             ))
     }
 
-    /// A top-level item's docs and `@attributes`, which may be interleaved.
+    /// An item's or a member's docs and `@attributes`, which may be
+    /// interleaved.
     fn parse_item_prefix(&mut self) -> (Vec<Spanned<String>>, Vec<Attribute>) {
         let mut docs = Vec::new();
         let mut attrs = Vec::new();
@@ -542,6 +562,19 @@ impl<'a> Parser<'a> {
         }
         (docs, attrs)
     }
+
+    /// P0001 at the first `@` of `attrs`, which are before an associated
+    /// type, a trait's or an impl's: no AST node lets one hold them, and
+    /// an attribute is never dropped silently (ADR 0008). The member is
+    /// then parsed as usual.
+    fn attrs_on_assoc_type(&mut self, attrs: &[Attribute]) {
+        if let Some(first) = attrs.first() {
+            self.errors.push(ParseError::Custom {
+                message: ATTR_ON_ASSOC_TYPE.into(),
+                span: first.span,
+            });
+        }
+    }
 }
 
 // ---------------------------------------------------------------------------
@@ -659,24 +692,25 @@ impl<'a> Parser<'a> {
         while self.peek() == &Token::At {
             let start = self.peek_span();
             self.advance();
-            let Some(name) = self.parse_ident("in attribute name") else {
+            let Some(name) = self.parse_ident("attribute name") else {
                 break;
             };
             let mut args = Vec::new();
             if self.peek() == &Token::LParen {
                 self.advance();
                 while self.peek() != &Token::RParen && !self.is_at_end() {
-                    let Some(arg) = self.parse_ident("in attribute arguments") else {
-                        break;
-                    };
-                    args.push(arg);
+                    match self.parse_attr_arg() {
+                        AttrArgParse::Arg(arg) => args.push(arg),
+                        AttrArgParse::Interpolated => {}
+                        AttrArgParse::Missing => break,
+                    }
                     if self.peek() == &Token::Comma {
                         self.advance();
                     } else {
                         break;
                     }
                 }
-                self.expect(&Token::RParen, "in attribute arguments");
+                self.expect(&Token::RParen, "attribute arguments");
             }
             let span = start; // widen only if the file has a span-join helper;
                               // there is no `prev_span` in grammar.rs.
@@ -685,6 +719,87 @@ impl<'a> Parser<'a> {
         attrs
     }
 
+    /// One attribute argument: an identifier, or a plain or raw string
+    /// with no `${…}` (6.3). A string that interpolates is P0001 at its
+    /// first `${`, skipped to its end; anything else is P0001 too.
+    fn parse_attr_arg(&mut self) -> AttrArgParse {
+        let start = self.peek_span();
+        match self.peek().clone() {
+            Token::Ident(_) | Token::SelfLower | Token::SelfUpper => {
+                match self.parse_ident("attribute arguments") {
+                    Some(name) => AttrArgParse::Arg(AttrArg::Ident(name)),
+                    None => AttrArgParse::Missing,
+                }
+            }
+            Token::RawStr(text) => {
+                self.advance();
+                AttrArgParse::Arg(AttrArg::Str(Spanned::new(text, start)))
+            }
+            Token::StrStart => {
+                self.advance();
+                let mut text = String::new();
+                let mut interpolated = false;
+                // Strings nest inside an interpolation: the string ends at
+                // the `StrEnd` that closes its own `StrStart`.
+                let mut depth = 1usize;
+                loop {
+                    let span = self.peek_span();
+                    match self.peek().clone() {
+                        Token::StrEnd => {
+                            self.advance();
+                            depth -= 1;
+                            if depth == 0 {
+                                break;
+                            }
+                        }
+                        Token::StrStart => {
+                            self.advance();
+                            depth += 1;
+                        }
+                        Token::StrPart(part) => {
+                            self.advance();
+                            if depth == 1 {
+                                text.push_str(&part);
+                            }
+                        }
+                        Token::InterpOpen if !interpolated => {
+                            self.errors.push(ParseError::Custom {
+                                message: ATTR_STRING_INTERPOLATES.into(),
+                                span,
+                            });
+                            interpolated = true;
+                            self.advance();
+                        }
+                        Token::Eof => {
+                            self.errors.push(ParseError::UnexpectedEof { span });
+                            break;
+                        }
+                        _ => {
+                            self.advance();
+                        }
+                    }
+                }
+                if interpolated {
+                    return AttrArgParse::Interpolated;
+                }
+                let end = self
+                    .tokens
+                    .get(self.pos.saturating_sub(1))
+                    .map(|s| s.span)
+                    .unwrap_or(start);
+                AttrArgParse::Arg(AttrArg::Str(Spanned::new(text, start.merge(end))))
+            }
+            _ => {
+                self.errors.push(ParseError::Expected {
+                    expected: "identifier or string (in attribute arguments)".into(),
+                    found: self.peek().description().to_owned(),
+                    span: start,
+                });
+                AttrArgParse::Missing
+            }
+        }
+    }
+
     fn try_parse_item(&mut self) -> Option<Spanned<Item>> {
         let start = self.peek_span();
         let (docs, attrs) = self.parse_item_prefix();
@@ -878,6 +993,7 @@ impl<'a> Parser<'a> {
         let where_clause = self.parse_where_clause_opt();
         Some(FunctionSig {
             docs: Vec::new(),
+            attrs: Vec::new(),
             is_async,
             name,
             generics,
@@ -1112,10 +1228,15 @@ impl<'a> Parser<'a> {
         self.expect(&Token::LBrace, "trait body")?;
         let mut items = Vec::new();
         while !self.check(&Token::RBrace) && !self.is_at_end() {
-            let docs = self.take_docs();
+            // Docs and attributes, interleaved, as before an item (6.3).
+            let (docs, attrs) = self.parse_item_prefix();
             if self.check(&Token::RBrace) || self.is_at_end() {
                 if let Some(first) = docs.first() {
                     self.misplaced_doc(first.span);
+                } else if !attrs.is_empty() {
+                    // Attributes with no member after them: the error a
+                    // member that is not one gets here, never a silent drop.
+                    let _ = self.expect(&Token::Fn, "function signature");
                 }
                 continue;
             }
@@ -1126,6 +1247,7 @@ impl<'a> Parser<'a> {
             // falls into `sync_to_stmt_boundary()`, producing a spurious
             // parse error even though this arm exists.
             if self.eat(&Token::Type).is_some() {
+                self.attrs_on_assoc_type(&attrs);
                 if let Some(name) = self.parse_ident("associated type name") {
                     let bounds = if self.eat(&Token::Colon).is_some() {
                         self.parse_trait_bounds()
@@ -1152,12 +1274,14 @@ impl<'a> Parser<'a> {
                     let func_vis = Visibility::Private;
                     if let Some(mut func) = self.parse_function(func_vis) {
                         func.docs = docs;
+                        func.attrs = attrs;
                         items.push(TraitItem::Provided(func));
                     }
                 } else {
                     // Required method — expect semicolon.
                     self.eat(&Token::Semicolon);
                     sig.docs = docs;
+                    sig.attrs = attrs;
                     items.push(TraitItem::Required(sig));
                 }
             } else {
@@ -1209,10 +1333,21 @@ impl<'a> Parser<'a> {
         // `sync_to_item_boundary` nor `sync_to_stmt_boundary` provides it —
         // both stop *at* their boundary token without consuming it.
         while !self.check(&Token::RBrace) && !self.is_at_end() {
-            let docs = self.take_docs();
+            // Docs and attributes, interleaved, as before an item (6.3).
+            let (docs, attrs) = self.parse_item_prefix();
             if self.check(&Token::RBrace) || self.is_at_end() {
                 if let Some(first) = docs.first() {
                     self.misplaced_doc(first.span);
+                } else if !attrs.is_empty() {
+                    // Attributes with no member after them: the error the
+                    // fallthrough arm below gives, without consuming the
+                    // `}` that closes the impl.
+                    let span = self.peek_span();
+                    self.errors.push(ParseError::Expected {
+                        expected: "fn or const inside impl".into(),
+                        found: self.peek().description().to_owned(),
+                        span,
+                    });
                 }
                 continue;
             }
@@ -1224,6 +1359,7 @@ impl<'a> Parser<'a> {
                 Token::Fn | Token::Async => {
                     if let Some(mut f) = self.parse_function(vis) {
                         f.docs = docs;
+                        f.attrs = attrs;
                         functions.push(f);
                     } else {
                         self.sync_to_item_boundary();
@@ -1236,6 +1372,7 @@ impl<'a> Parser<'a> {
                 // irrelevant.
                 Token::Type => {
                     self.advance();
+                    self.attrs_on_assoc_type(&attrs);
                     if vis != Visibility::Private {
                         // `ast::AssocTypeBinding` has no `vis` field on
                         // purpose (see its doc comment), so a `pub` here would
@@ -1265,6 +1402,7 @@ impl<'a> Parser<'a> {
                     self.advance();
                     if let Some(mut c) = self.parse_const_decl(vis) {
                         c.docs = docs;
+                        c.attrs = attrs;
                         consts.push(c);
                     } else {
                         self.sync_to_stmt_boundary();
diff --git a/crates/nova-resolver/src/lib.rs b/crates/nova-resolver/src/lib.rs
index 7a0e7e17..f96169a1 100644
--- a/crates/nova-resolver/src/lib.rs
+++ b/crates/nova-resolver/src/lib.rs
@@ -12,7 +12,7 @@
 //! of the pipeline.
 
 use indexmap::IndexMap;
-use nova_ast::item::{Attribute, ExternItem, Import, ImportKind, TypeDef};
+use nova_ast::item::{AttrArg, Attribute, ExternItem, Import, ImportKind, TypeDef};
 use nova_ast::{File, Function, Item, Type};
 use nova_diagnostics::{suggest, Diagnostic, Edit, FileId, Fix, Span};
 use rustc_hash::FxHashMap;
@@ -3057,10 +3057,12 @@ fn collect_item(
                 Res::Def(id),
                 is_pub(f.vis),
             );
-            validate_test_function(f, id, diagnostics, tests);
+            let marked = Marked::item(&f.name.value, f.vis);
+            validate_test_function(f, id, &marked, diagnostics, tests);
         }
         Item::Type(t) => {
-            validate_attrs_reject_test(&t.attrs, "a type declaration", diagnostics);
+            let marked = Marked::item(&t.name.value, t.vis);
+            validate_attrs_reject_test(&t.attrs, "a type declaration", &marked, diagnostics);
             match &t.def {
                 TypeDef::Sum(variants) => {
                     let name = t.name.value.clone();
@@ -3113,7 +3115,8 @@ fn collect_item(
             }
         }
         Item::Const(c) => {
-            validate_attrs_reject_test(&c.attrs, "a const", diagnostics);
+            let marked = Marked::item(&c.name.value, c.vis);
+            validate_attrs_reject_test(&c.attrs, "a const", &marked, diagnostics);
             let name = c.name.value.clone();
             let span = c.name.span;
             let id = push_def(
@@ -3136,7 +3139,8 @@ fn collect_item(
             );
         }
         Item::Record(r) => {
-            validate_attrs_reject_test(&r.attrs, "a record", diagnostics);
+            let marked = Marked::item(&r.name.value, r.vis);
+            validate_attrs_reject_test(&r.attrs, "a record", &marked, diagnostics);
             let name = r.name.value.clone();
             let span = r.name.span;
             if reject_reserved_type_name(diagnostics, &name, span) {
@@ -3162,7 +3166,9 @@ fn collect_item(
             );
         }
         Item::Trait(t) => {
-            validate_attrs_reject_test(&t.attrs, "a trait", diagnostics);
+            let marked = Marked::item(&t.name.value, t.vis);
+            validate_attrs_reject_test(&t.attrs, "a trait", &marked, diagnostics);
+            validate_trait_members(t, diagnostics);
             let name = t.name.value.clone();
             let span = t.name.span;
             let pubv = is_pub(t.vis);
@@ -3225,7 +3231,9 @@ fn collect_item(
             }
         }
         Item::Impl(i) => {
-            validate_attrs_reject_test(&i.attrs, "an impl block", diagnostics);
+            let marked = Marked::never("an impl block");
+            validate_attrs_reject_test(&i.attrs, "an impl block", &marked, diagnostics);
+            validate_impl_members(i, diagnostics);
             // Impls are globally coherent — collected program-wide, resolved by
             // type rather than by name, so they are not bound into any scope.
             let self_name = type_full_name(&i.ty.value);
@@ -3249,7 +3257,8 @@ fn collect_item(
             }
         }
         Item::Extern(block) => {
-            validate_attrs_reject_test(&block.attrs, "an extern block", diagnostics);
+            let marked = Marked::never("an extern block");
+            validate_attrs_reject_test(&block.attrs, "an extern block", &marked, diagnostics);
             // Each declaration binds as a callable value under its (unmangled)
             // C symbol name. ABI / signature validity is checked in typeck.
             // Extern fns are module-private (the grammar has no `pub` on them).
@@ -3281,11 +3290,13 @@ fn collect_item(
             }
         }
         Item::Import(imp) => {
-            validate_attrs_reject_test(&imp.attrs, "an import", diagnostics);
+            let marked = Marked::never("an import");
+            validate_attrs_reject_test(&imp.attrs, "an import", &marked, diagnostics);
             // Otherwise handled in pass 2.
         }
         Item::Module(m) => {
-            validate_attrs_reject_test(&m.attrs, "a module declaration", diagnostics);
+            let marked = Marked::never("a module declaration");
+            validate_attrs_reject_test(&m.attrs, "a module declaration", &marked, diagnostics);
             // Carries no items of its own to collect.
         }
     }
@@ -3333,7 +3344,7 @@ fn reject_reserved_type_name(diagnostics: &mut Vec<Diagnostic>, name: &str, span
 /// nothing about its name is exactly the failure mode `@test` must not be
 /// allowed: a misspelled `@tset` that compiled would define a function that
 /// looks like a test and never runs as one.
-const KNOWN_ATTRIBUTES: &[&str] = &["test"];
+const KNOWN_ATTRIBUTES: &[&str] = &["test", "deprecated"];
 
 /// Arguments `@test(...)` accepts. Anything else is `E0085`.
 const KNOWN_TEST_ARGS: &[&str] = &["should_panic"];
@@ -3382,7 +3393,16 @@ fn unknown_attribute(attr: &Attribute) -> Diagnostic {
 /// these is `E0083`, since only a function can ever run as a test. `kind`
 /// names the item for the message and already carries its article (e.g.
 /// `"a record"`, `"an impl block"`).
-fn validate_attrs_reject_test(attrs: &[Attribute], kind: &str, diagnostics: &mut Vec<Diagnostic>) {
+///
+/// Each `@deprecated` gets at most one E0107 for what `marked` is
+/// ([`deprecated_misuse`], 6.3).
+fn validate_attrs_reject_test(
+    attrs: &[Attribute],
+    kind: &str,
+    marked: &Marked,
+    diagnostics: &mut Vec<Diagnostic>,
+) {
+    let mut deprecated = false;
     for attr in attrs {
         if attr.name.value == "test" {
             diagnostics.push(
@@ -3392,12 +3412,186 @@ fn validate_attrs_reject_test(attrs: &[Attribute], kind: &str, diagnostics: &mut
                 )
                 .with_primary_label(attr.name.span, "not a function"),
             );
+        } else if attr.name.value == "deprecated" {
+            diagnostics.extend(deprecated_misuse(attr, marked, deprecated));
+            deprecated = true;
         } else if !KNOWN_ATTRIBUTES.contains(&attr.name.value.as_str()) {
             diagnostics.push(unknown_attribute(attr));
         }
     }
 }
 
+/// E0107's note on an `@deprecated` that cannot go where it is (6.3).
+const DEPRECATED_GOES_ON: &str = "`@deprecated` goes on a public function, record, sum type, \
+     trait or const, an inherent method, or a trait's method";
+
+/// What an `@deprecated` is on, for E0107 ([`deprecated_misuse`], 6.3).
+enum Marked {
+    /// Something it cannot go on: `kind` as E0083 words it, and whether
+    /// it is a trait impl's method.
+    Never {
+        kind: &'static str,
+        trait_impl_method: bool,
+    },
+    /// An item or a method it goes on: its name, a method's as E0106
+    /// gives it (`Type::name`, `Trait::name`), whether it is public, and
+    /// for a trait's method, whose publicity is its trait's, the trait.
+    Item {
+        name: String,
+        public: bool,
+        trait_name: Option<String>,
+    },
+}
+
+impl Marked {
+    /// A top-level item, or an inherent method under its E0106 name.
+    fn item(name: &str, vis: nova_ast::Visibility) -> Marked {
+        Marked::Item {
+            name: name.to_string(),
+            public: is_pub(vis),
+            trait_name: None,
+        }
+    }
+
+    /// Something `@deprecated` cannot go on, `kind`.
+    fn never(kind: &'static str) -> Marked {
+        Marked::Never {
+            kind,
+            trait_impl_method: false,
+        }
+    }
+}
+
+/// E0107 for an `@deprecated` on `marked`, `earlier` when one came before
+/// it there: the first of the six rules that applies (6.3, spec §3.1.4),
+/// each labelled at the attribute's name, or its argument, or its string.
+fn deprecated_misuse(attr: &Attribute, marked: &Marked, earlier: bool) -> Option<Diagnostic> {
+    let error = |message: String| Diagnostic::error("E0107", message);
+    let (name, public, trait_name) = match marked {
+        Marked::Never {
+            kind,
+            trait_impl_method,
+        } => {
+            let mut d = error(format!("`@deprecated` cannot be applied to {kind}"))
+                .with_primary_label(attr.name.span, "cannot be deprecated")
+                .with_note(DEPRECATED_GOES_ON);
+            if *trait_impl_method {
+                d = d.with_note("deprecate the trait's method instead");
+            }
+            return Some(d);
+        }
+        Marked::Item {
+            name,
+            public,
+            trait_name,
+        } => (name, *public, trait_name),
+    };
+    if earlier {
+        return Some(
+            error(format!("`{name}` is marked `@deprecated` twice"))
+                .with_primary_label(attr.name.span, "a second `@deprecated`"),
+        );
+    }
+    if !public {
+        let whom = match trait_name {
+            Some(t) => format!("the trait `{t}`"),
+            None => format!("`{name}`"),
+        };
+        return Some(
+            error(format!(
+                "`@deprecated` needs a public item, and {whom} is not `pub`"
+            ))
+            .with_primary_label(attr.name.span, "not public"),
+        );
+    }
+    let one_string = || error("`@deprecated` takes one argument, a string".to_string());
+    match attr.args.as_slice() {
+        [] => Some(
+            error("`@deprecated` needs a note saying what to use instead".to_string())
+                .with_primary_label(attr.name.span, "no note")
+                .with_note("write `@deprecated(\"...\")`"),
+        ),
+        args => {
+            if let Some(ident) = args.iter().find(|a| matches!(a, AttrArg::Ident(_))) {
+                Some(one_string().with_primary_label(ident.span(), "not a string"))
+            } else if let Some(second) = args.get(1) {
+                Some(one_string().with_primary_label(second.span(), "a second argument"))
+            } else {
+                match args {
+                    [AttrArg::Str(note)] if note.value.chars().all(trimmed_by_nova) => Some(
+                        error("`@deprecated`'s note is empty".to_string())
+                            .with_primary_label(note.span, "say what to use instead"),
+                    ),
+                    _ => None,
+                }
+            }
+        }
+    }
+}
+
+/// Whether std's `String.trim` trims `c` (`std/strings/lib.nova`'s
+/// `char_is_whitespace`): a space, a tab, `\n`, `\r`, and U+00A0, U+2002,
+/// U+2003 and U+3000. E0107 calls a note of these alone empty, as N's
+/// resolver, which trims with std, does (6.3).
+fn trimmed_by_nova(c: char) -> bool {
+    matches!(
+        c as u32,
+        0x20 | 0x09 | 0x0A | 0x0D | 0xA0 | 0x2002 | 0x2003 | 0x3000
+    )
+}
+
+/// The attributes of a trait's methods, required and provided, in source
+/// order, after the trait's own (6.3): E0083 for `@test` ("a trait
+/// method"), E0082 for an unknown one, with no fix, and E0107; a trait's
+/// method is as public as its trait.
+fn validate_trait_members(t: &nova_ast::TraitDecl, diagnostics: &mut Vec<Diagnostic>) {
+    for item in &t.items {
+        let (attrs, name) = match item {
+            nova_ast::TraitItem::Required(sig) => (&sig.attrs, &sig.name.value),
+            nova_ast::TraitItem::Provided(f) => (&f.attrs, &f.name.value),
+            nova_ast::TraitItem::AssocType { .. } => continue,
+        };
+        let marked = Marked::Item {
+            name: format!("{}::{name}", t.name.value),
+            public: is_pub(t.vis),
+            trait_name: Some(t.name.value.clone()),
+        };
+        validate_attrs_reject_test(attrs, "a trait method", &marked, diagnostics);
+    }
+}
+
+/// The attributes of an impl's methods and consts, in source order, after
+/// the impl's own (6.3): E0083 for `@test` ("a method", "an associated
+/// const"), E0082 for an unknown one, with no fix, and E0107; an inherent
+/// method is named `Type::name` ([`nova_ast::impl_type_name`]).
+fn validate_impl_members(i: &nova_ast::ImplBlock, diagnostics: &mut Vec<Diagnostic>) {
+    let mut members: Vec<(u32, &[Attribute], &'static str, Marked)> = Vec::new();
+    for f in &i.functions {
+        let marked = if i.trait_.is_some() {
+            Marked::Never {
+                kind: "a method of a trait impl",
+                trait_impl_method: true,
+            }
+        } else {
+            let name = format!(
+                "{}::{}",
+                nova_ast::impl_type_name(&i.ty.value),
+                f.name.value
+            );
+            Marked::item(&name, f.vis)
+        };
+        members.push((f.name.span.start, &f.attrs, "a method", marked));
+    }
+    for c in &i.consts {
+        let marked = Marked::never("an associated const");
+        members.push((c.name.span.start, &c.attrs, "an associated const", marked));
+    }
+    members.sort_by_key(|m| m.0);
+    for (_, attrs, kind, marked) in &members {
+        validate_attrs_reject_test(attrs, kind, marked, diagnostics);
+    }
+}
+
 /// Validate a function's attributes and, if it carries a well-formed `@test`,
 /// push a [`TestFn`] onto `tests`. `def_id` is the caller's already-collected
 /// `DefId` for `f` (from its own `push_def`), so a rejected `@test` still
@@ -3424,11 +3618,18 @@ fn validate_attrs_reject_test(attrs: &[Attribute], kind: &str, diagnostics: &mut
 fn validate_test_function(
     f: &Function,
     def_id: DefId,
+    marked: &Marked,
     diagnostics: &mut Vec<Diagnostic>,
     tests: &mut Vec<TestFn>,
 ) {
     let mut collected = false;
+    let mut deprecated = false;
     for attr in &f.attrs {
+        if attr.name.value == "deprecated" {
+            diagnostics.extend(deprecated_misuse(attr, marked, deprecated));
+            deprecated = true;
+            continue;
+        }
         if attr.name.value != "test" {
             // Spec 3.4b §4.3: on a function only, since `@test` on anything
             // else is E0083 (decision 38).
@@ -3442,24 +3643,31 @@ fn validate_test_function(
         let mut well_formed = true;
         let mut should_panic = false;
         for arg in &attr.args {
-            if arg.value == "should_panic" {
-                should_panic = true;
-            } else {
-                let mut d = Diagnostic::error(
-                    "E0085",
-                    format!(
-                        "unknown `@test` argument `{}`; the accepted arguments are: {}",
-                        arg.value,
-                        KNOWN_TEST_ARGS.join(", "),
-                    ),
-                )
-                .with_primary_label(arg.span, "unknown argument");
-                if let Some(fix) = suggest::change_to(arg, KNOWN_TEST_ARGS.iter().copied()) {
-                    d = d.with_fix(fix);
+            // A string argument is shown in its quotes, with no fix (6.3).
+            let (shown, fix) = match arg {
+                AttrArg::Ident(name) if name.value == "should_panic" => {
+                    should_panic = true;
+                    continue;
                 }
-                diagnostics.push(d);
-                well_formed = false;
+                AttrArg::Ident(name) => (
+                    name.value.clone(),
+                    suggest::change_to(name, KNOWN_TEST_ARGS.iter().copied()),
+                ),
+                AttrArg::Str(text) => (format!("\"{}\"", text.value), None),
+            };
+            let mut d = Diagnostic::error(
+                "E0085",
+                format!(
+                    "unknown `@test` argument `{shown}`; the accepted arguments are: {}",
+                    KNOWN_TEST_ARGS.join(", "),
+                ),
+            )
+            .with_primary_label(arg.span(), "unknown argument");
+            if let Some(fix) = fix {
+                d = d.with_fix(fix);
             }
+            diagnostics.push(d);
+            well_formed = false;
         }
         let violations = test_shape_violations(f);
         if !violations.is_empty() {
diff --git a/nova-spec/12-TYPESYSTEM.md b/nova-spec/12-TYPESYSTEM.md
index 1d9b1f1b..373fe0c4 100644
--- a/nova-spec/12-TYPESYSTEM.md
+++ b/nova-spec/12-TYPESYSTEM.md
@@ -315,6 +315,7 @@ types differ.
 | E0103 | This value is not used, or a line break ended a statement; a warning (added 2026-10-26, Phase 5.0a) |
 | E0104 | A pattern binds a name that starts with an upper-case letter, not a plain `let X` or `for X`; a warning (added 2026-10-28, Phase 5.0b) |
 | E0105 | One of std's inherent methods hides a program's trait method of the same name; a warning (added 2026-10-29, Phase 5.0c) |
+| E0107 | `@deprecated` where it cannot go, twice, on an item that is not public, or without one non-empty string as its note (added 2026-12-02, Phase 6.3) |
 | L0001 | Any lexical error: an unexpected character, an unterminated string, interpolation or block comment, an invalid escape or numeric literal (row added 2026-10-31, Phase 5.1b; the code is older) |
 | P0001 | Any syntax error but P0002: expected one thing, found another; an unexpected end of file; chained comparisons (row added 2026-10-31, Phase 5.1b; the code is older) |
 | P0002 | This is nested too deeply (more than 128 levels): a parser code, beside P0001, any other syntax error, and L0001, any lexical error (added 2026-10-31, Phase 5.1b; `11-PARSER.md` §5) |
diff --git a/selfhost/src/ast.nova b/selfhost/src/ast.nova
index 178bb88c..bf53c086 100644
--- a/selfhost/src/ast.nova
+++ b/selfhost/src/ast.nova
@@ -197,8 +197,35 @@ pub type AssignOp =
 // item.rs
 // ---------------------------------------------------------------------------
 
-/// `@name` or `@name(arg, …)` before an item; `span` covers the `@`.
-pub record Attribute { pub name: Spanned<String>, pub args: Vec<Spanned<String>>, pub span: Span }
+/// `@name` or `@name(arg, …)` before an item or a member; `span` covers
+/// the `@`.
+pub record Attribute { pub name: Spanned<String>, pub args: Vec<AttrArg>, pub span: Span }
+
+/// One argument of an `Attribute`: a bare identifier, or a string, its
+/// text with escapes read, spanned over its quotes (6.3).
+pub type AttrArg = | AttrIdent(Spanned<String>) | AttrStr(Spanned<String>)
+
+/// The span an attribute's argument covers (`AttrArg::span`).
+pub fn attr_arg_span(arg: AttrArg) -> Span {
+    match arg {
+        AttrIdent(s) => s.span
+        AttrStr(s) => s.span
+    }
+}
+
+/// The note of the first `@deprecated` in `attrs` whose one argument is a
+/// string (`deprecation`, 6.3).
+pub fn deprecation(attrs: Vec<Attribute>) -> Option<String> {
+    for a in attrs.iter() {
+        if a.name.value == "deprecated" && a.args.len() == 1 {
+            match a.args.at(0) {
+                AttrStr(note) => return Some(note.value)
+                AttrIdent(_) => ()
+            }
+        }
+    }
+    None
+}
 
 /// An item's visibility.
 pub type Visibility = | VisibilityPub | VisibilityPrivate
@@ -281,9 +308,11 @@ pub type TraitItem =
     // docs, name, bounds
     | TraitItemAssocType(Vec<Spanned<String>>, Spanned<String>, Vec<Spanned<Path>>)
 
-/// A function's signature, without a body.
+/// A function's signature, without a body; an `extern` block's
+/// functions keep `attrs` empty.
 pub record FunctionSig {
     pub docs: Vec<Spanned<String>>,
+    pub attrs: Vec<Attribute>,
     pub is_async: Bool,
     pub name: Spanned<String>,
     pub generics: Vec<TypeParam>,
@@ -399,5 +428,16 @@ pub type Type =
     | TypeOptional(Spanned<Type>)
     | TypeInfer
 
+/// How E0106 and E0107 name an inherent impl's self type before a
+/// method's `::name` (`impl_type_name`, 6.3): its last path segment
+/// without arguments, `[T]` for an array, `Self` for any other.
+pub fn impl_type_name(ty: Type) -> String {
+    match ty {
+        TypePath(path, _) => if path.segments.is_empty() { "" } else { path.segments.last().value }
+        TypeArray(_) => "[T]"
+        _ => "Self"
+    }
+}
+
 /// A type parameter and its bounds.
 pub record TypeParam { pub name: Spanned<String>, pub bounds: Vec<Spanned<Path>> }
diff --git a/selfhost/src/ast_dump.nova b/selfhost/src/ast_dump.nova
index 04bc35ed..a29fe1a0 100644
--- a/selfhost/src/ast_dump.nova
+++ b/selfhost/src/ast_dump.nova
@@ -159,7 +159,13 @@ impl Dump {
             self.name(attr.name)
             for arg in attr.args.iter() {
                 self.out.push(" ")
-                self.name(arg)
+                match arg {
+                    AttrIdent(name) => self.name(name)
+                    AttrStr(text) => {
+                        self.out.push("Str:")
+                        self.name(text)
+                    }
+                }
             }
             self.close()
         }
@@ -260,6 +266,7 @@ impl Dump {
         self.name_field("name", f.name)
         let depth = depth + 1
         self.docs(depth, f.docs)
+        self.attrs(depth, f.attrs)
         self.generics(depth, f.generics)
         self.params(depth, f.params)
         match f.return_ty {
diff --git a/selfhost/src/parse_item.nova b/selfhost/src/parse_item.nova
index 94a3d129..ecd7a12f 100644
--- a/selfhost/src/parse_item.nova
+++ b/selfhost/src/parse_item.nova
@@ -10,6 +10,16 @@ import parse_type
 import parser
 import token
 
+/// P0001 at the first `${` of an attribute's string argument (6.3).
+const ATTR_STRING_INTERPOLATES: String = "an attribute's string cannot interpolate; write the note as plain text"
+
+/// P0001 at the first `@` of attributes before an associated type (6.3).
+const ATTR_ON_ASSOC_TYPE: String = "an attribute cannot go on an associated type"
+
+/// What `parse_attr_arg` found: an argument, a string that interpolates
+/// (reported and skipped), or none (reported; the list ends).
+pub type AttrArgParse = | ArgParsed(AttrArg) | ArgInterpolated | ArgMissing
+
 // ---------------------------------------------------------------------------
 // File
 // ---------------------------------------------------------------------------
@@ -54,22 +64,22 @@ impl Parser {
         while self.check(At) {
             let start = self.peek_span()
             let _ = self.advance()
-            let name = match self.parse_ident("in attribute name") {
+            let name = match self.parse_ident("attribute name") {
                 Some(n) => n
                 None => break
             }
-            let mut args: Vec<Spanned<String>> = Vec::new()
+            let mut args: Vec<AttrArg> = Vec::new()
             if self.check(LParen) {
                 let _ = self.advance()
                 while !self.check(RParen) && !self.is_at_end() {
-                    let arg = match self.parse_ident("in attribute arguments") {
-                        Some(a) => a
-                        None => break
+                    match self.parse_attr_arg() {
+                        ArgParsed(arg) => args.push(arg)
+                        ArgInterpolated => ()
+                        ArgMissing => break
                     }
-                    args.push(arg)
                     if self.check(Comma) { let _ = self.advance() } else { break }
                 }
-                let _ = self.expect(RParen, "in attribute arguments")
+                let _ = self.expect(RParen, "attribute arguments")
             }
             let span = start
             attrs.push(Attribute { name: name, args: args, span: span })
@@ -77,6 +87,80 @@ impl Parser {
         attrs
     }
 
+    /// One attribute argument: an identifier, or a plain or raw string
+    /// with no interpolation (`parse_attr_arg`, 6.3).
+    pub fn parse_attr_arg(mut self) -> AttrArgParse {
+        let start = self.peek_span()
+        match self.peek() {
+            Ident(_) | SelfLower | SelfUpper => {
+                match self.parse_ident("attribute arguments") {
+                    Some(name) => ArgParsed(AttrIdent(name))
+                    None => ArgMissing
+                }
+            }
+            RawStr(text) => {
+                let _ = self.advance()
+                ArgParsed(AttrStr(Spanned::new(text, start)))
+            }
+            StrStart => {
+                let _ = self.advance()
+                let mut text = ""
+                let mut interpolated = false
+                // Strings nest inside an interpolation: the string ends at
+                // the `StrEnd` that closes its own `StrStart`.
+                let mut depth = 1
+                while true {
+                    let span = self.peek_span()
+                    match self.peek() {
+                        StrEnd => {
+                            let _ = self.advance()
+                            depth -= 1
+                            if depth == 0 { break }
+                        }
+                        StrStart => {
+                            let _ = self.advance()
+                            depth += 1
+                        }
+                        StrPart(part) => {
+                            let _ = self.advance()
+                            if depth == 1 { text = text + part }
+                        }
+                        InterpOpen => {
+                            if !interpolated {
+                                self.errors.push(Custom(ATTR_STRING_INTERPOLATES, span))
+                                interpolated = true
+                            }
+                            let _ = self.advance()
+                        }
+                        Eof => {
+                            self.errors.push(UnexpectedEof(span))
+                            break
+                        }
+                        _ => { let _ = self.advance() }
+                    }
+                }
+                if interpolated { return ArgInterpolated }
+                ArgParsed(AttrStr(Spanned::new(text, start.merge(self.prev_span_or(start)))))
+            }
+            _ => {
+                self.errors.push(
+                    Expected(
+                        "identifier or string (in attribute arguments)",
+                        self.peek().description(),
+                        start,
+                    ),
+                )
+                ArgMissing
+            }
+        }
+    }
+
+    /// P0001 at the first `@` of `attrs`, before an associated type
+    /// (`attrs_on_assoc_type`, 6.3); the member is then parsed as usual.
+    pub fn attrs_on_assoc_type(mut self, attrs: Vec<Attribute>) {
+        if !attrs.is_empty() { self.errors.push(Custom(ATTR_ON_ASSOC_TYPE, attrs.at(0).span)) }
+    }
+
     pub fn try_parse_item(mut self) -> Option<Spanned<Item>> {
         let start = self.peek_span()
         let (docs, attrs) = self.parse_item_prefix()
@@ -287,6 +371,7 @@ impl Parser {
         Some(
             FunctionSig {
                 docs: Vec::new(),
+                attrs: Vec::new(),
                 is_async: is_async,
                 name: name,
                 generics: generics,
@@ -489,15 +574,22 @@ impl Parser {
         let _ = self.expect(LBrace, "trait body")?
         let mut items: Vec<TraitItem> = Vec::new()
         while !self.check(RBrace) && !self.is_at_end() {
-            let docs = self.take_docs()
+            // Docs and attributes, interleaved, as before an item (6.3).
+            let (docs, attrs) = self.parse_item_prefix()
             if self.check(RBrace) || self.is_at_end() {
-                if !docs.is_empty() { self.misplaced_doc(docs.at(0).span) }
+                if !docs.is_empty() {
+                    self.misplaced_doc(docs.at(0).span)
+                } else if !attrs.is_empty() {
+                    // Attributes with no member after them: never dropped.
+                    let _ = self.expect(Fn, "function signature")
+                }
                 continue
             }
             // An associated type declaration (`type Item` or `type Item:
             // Display`) must be handled before the speculative
             // `parse_function_sig()` below.
             if self.eat(Type).is_some() {
+                self.attrs_on_assoc_type(attrs)
                 match self.parse_ident("associated type name") {
                     Some(name) => {
                         let bounds = if self.eat(Colon).is_some() {
@@ -528,6 +620,7 @@ impl Parser {
                             Some(func) => {
                                 let mut func = func
                                 func.docs = docs
+                                func.attrs = attrs
                                 items.push(TraitItemProvided(func))
                             }
                             None => ()
@@ -536,6 +629,7 @@ impl Parser {
                         // Required method: expect semicolon.
                         let _ = self.eat(Semicolon)
                         sig.docs = docs
+                        sig.attrs = attrs
                         items.push(TraitItemRequired(sig))
                     }
                 }
@@ -581,9 +675,19 @@ impl Parser {
         // Loop invariant: every arm below advances `self.pos` by at least
         // one token, so this terminates.
         while !self.check(RBrace) && !self.is_at_end() {
-            let docs = self.take_docs()
+            // Docs and attributes, interleaved, as before an item (6.3).
+            let (docs, attrs) = self.parse_item_prefix()
             if self.check(RBrace) || self.is_at_end() {
-                if !docs.is_empty() { self.misplaced_doc(docs.at(0).span) }
+                if !docs.is_empty() {
+                    self.misplaced_doc(docs.at(0).span)
+                } else if !attrs.is_empty() {
+                    // Attributes with no member after them: the fallthrough
+                    // arm's error, without consuming the impl's `}`.
+                    let span = self.peek_span()
+                    self.errors.push(
+                        Expected("fn or const inside impl", self.peek().description(), span),
+                    )
+                }
                 continue
             }
             // Captured before `parse_visibility` consumes it, so the `pub`
@@ -596,6 +700,7 @@ impl Parser {
                         Some(f) => {
                             let mut f = f
                             f.docs = docs
+                            f.attrs = attrs
                             functions.push(f)
                         }
                         None => self.sync_to_item_boundary()
@@ -604,6 +709,7 @@ impl Parser {
                 // An associated-type binding: `type Item = Int`.
                 Type => {
                     let _ = self.advance()
+                    self.attrs_on_assoc_type(attrs)
                     match vis {
                         VisibilityPrivate => ()
                         _ => self.errors.push(
@@ -638,6 +744,7 @@ impl Parser {
                         Some(c) => {
                             let mut c = c
                             c.docs = docs
+                            c.attrs = attrs
                             consts.push(c)
                         }
                         None => self.sync_to_stmt_boundary()
diff --git a/selfhost/src/parser.nova b/selfhost/src/parser.nova
index 769e13d9..65e0b184 100644
--- a/selfhost/src/parser.nova
+++ b/selfhost/src/parser.nova
@@ -517,7 +517,8 @@ impl Parser {
         item || (at_pub && pub_item)
     }
 
-    /// A top-level item's docs and `@attributes`, which may be interleaved.
+    /// An item's or a member's docs and `@attributes`, which may be
+    /// interleaved.
     pub fn parse_item_prefix(mut self) -> (Vec<Spanned<String>>, Vec<Attribute>) {
         let mut docs: Vec<Spanned<String>> = Vec::new()
         let mut attrs: Vec<Attribute> = Vec::new()
diff --git a/selfhost/src/resolver.nova b/selfhost/src/resolver.nova
index 318a48e2..1fe56a7c 100644
--- a/selfhost/src/resolver.nova
+++ b/selfhost/src/resolver.nova
@@ -1020,10 +1020,12 @@ fn collect_item(
                 is_pub(f.vis),
                 file,
             )
-            validate_test_function(f, id, diagnostics, tests, file)
+            let marked = marked_item(f.name.value, f.vis)
+            validate_test_function(f, id, marked, diagnostics, tests, file)
         }
         ItemType(t) => {
-            validate_attrs_reject_test(t.attrs, "a type declaration", diagnostics, file)
+            let marked = marked_item(t.name.value, t.vis)
+            validate_attrs_reject_test(t.attrs, "a type declaration", marked, diagnostics, file)
             match t.def {
                 TypeDefSum(variants) => {
                     let name = t.name.value
@@ -1081,7 +1083,8 @@ fn collect_item(
             }
         }
         ItemConst(c) => {
-            validate_attrs_reject_test(c.attrs, "a const", diagnostics, file)
+            let marked = marked_item(c.name.value, c.vis)
+            validate_attrs_reject_test(c.attrs, "a const", marked, diagnostics, file)
             let name = c.name.value
             let span = c.name.span
             let id = push_def(
@@ -1101,7 +1104,8 @@ fn collect_item(
             )
         }
         ItemRecord(r) => {
-            validate_attrs_reject_test(r.attrs, "a record", diagnostics, file)
+            let marked = marked_item(r.name.value, r.vis)
+            validate_attrs_reject_test(r.attrs, "a record", marked, diagnostics, file)
             let name = r.name.value
             let span = r.name.span
             if reject_reserved_type_name(diagnostics, name, span, file) { return }
@@ -1112,7 +1116,9 @@ fn collect_item(
             insert_type(scope, exp, first_type, diagnostics, name, span, id, is_pub(r.vis), file)
         }
         ItemTrait(t) => {
-            validate_attrs_reject_test(t.attrs, "a trait", diagnostics, file)
+            let marked = marked_item(t.name.value, t.vis)
+            validate_attrs_reject_test(t.attrs, "a trait", marked, diagnostics, file)
+            validate_trait_members(t, diagnostics, file)
             let name = t.name.value
             let span = t.name.span
             let pubv = is_pub(t.vis)
@@ -1165,7 +1171,9 @@ fn collect_item(
             }
         }
         ItemImpl(i) => {
-            validate_attrs_reject_test(i.attrs, "an impl block", diagnostics, file)
+            let marked = MarkedNever("an impl block", false)
+            validate_attrs_reject_test(i.attrs, "an impl block", marked, diagnostics, file)
+            validate_impl_members(i, diagnostics, file)
             // Impls are bound into no scope.
             let self_name = type_full_name(i.ty.value)
             let mut method_index = 0
@@ -1187,7 +1195,8 @@ fn collect_item(
             }
         }
         ItemExtern(block) => {
-            validate_attrs_reject_test(block.attrs, "an extern block", diagnostics, file)
+            let marked = MarkedNever("an extern block", false)
+            validate_attrs_reject_test(block.attrs, "an extern block", marked, diagnostics, file)
             // Each declaration binds as a private value under its C name.
             let mut fn_index = 0
             for ext_item in block.items.iter() {
@@ -1222,11 +1231,13 @@ fn collect_item(
         }
         ItemImport(imp) => {
             // Otherwise pass 2's.
-            validate_attrs_reject_test(imp.attrs, "an import", diagnostics, file)
+            let marked = MarkedNever("an import", false)
+            validate_attrs_reject_test(imp.attrs, "an import", marked, diagnostics, file)
         }
         ItemModule(m) => validate_attrs_reject_test(
             m.attrs,
             "a module declaration",
+            MarkedNever("a module declaration", false),
             diagnostics,
             file,
         )
@@ -1255,7 +1266,7 @@ fn reject_reserved_type_name(
 }
 
 /// The attributes the compiler knows (`KNOWN_ATTRIBUTES`).
-const KNOWN_ATTRIBUTES: [String] = ["test"]
+const KNOWN_ATTRIBUTES: [String] = ["test", "deprecated"]
 
 /// The arguments `@test` takes (`KNOWN_TEST_ARGS`).
 const KNOWN_TEST_ARGS: [String] = ["should_panic"]
@@ -1275,13 +1286,16 @@ fn unknown_attribute(attr: Attribute, file: String) -> Diagnostic {
 }
 
 /// E0083 for a `@test` and E0082 for an unknown attribute on an item that
-/// is not a function, `kind` (`validate_attrs_reject_test`).
+/// is not a function, `kind`, and E0107 for an `@deprecated` on `marked`
+/// (`validate_attrs_reject_test`).
 fn validate_attrs_reject_test(
     attrs: Vec<Attribute>,
     kind: String,
+    marked: Marked,
     mut diagnostics: Vec<Diagnostic>,
     file: String,
 ) {
+    let mut deprecated = false
     for attr in attrs.iter() {
         if attr.name.value == "test" {
             diagnostics.push(
@@ -1293,12 +1307,201 @@ fn validate_attrs_reject_test(
                     "not a function",
                 ),
             )
+        } else if attr.name.value == "deprecated" {
+            match deprecated_misuse(attr, marked, deprecated, file) {
+                Some(d) => diagnostics.push(d)
+                None => ()
+            }
+            deprecated = true
         } else if !holds(KNOWN_ATTRIBUTES, attr.name.value) {
             diagnostics.push(unknown_attribute(attr, file))
         }
     }
 }
 
+/// E0107's note on an `@deprecated` that cannot go where it is (6.3).
+const DEPRECATED_GOES_ON: String = "`@deprecated` goes on a public function, record, sum type, trait or const, an inherent method, or a trait's method"
+
+/// What an `@deprecated` is on (`Marked`, 6.3): something it cannot go
+/// on, `kind` as E0083 words it and whether it is a trait impl's method;
+/// or an item or a method it goes on, its name as E0106 gives it, whether
+/// it is public, and for a trait's method, its trait.
+pub type Marked =
+    // kind, trait_impl_method
+    | MarkedNever(String, Bool)
+    // name, public, trait_name
+    | MarkedItem(String, Bool, Option<String>)
+
+/// A top-level item, or an inherent method under its E0106 name
+/// (`Marked::item`).
+fn marked_item(name: String, vis: Visibility) -> Marked { MarkedItem(name, is_pub(vis), None) }
+
+/// E0107 for an `@deprecated` on `marked`, `earlier` when one came before
+/// it there: the first of the six rules that applies
+/// (`deprecated_misuse`, 6.3).
+fn deprecated_misuse(
+    attr: Attribute,
+    marked: Marked,
+    earlier: Bool,
+    file: String,
+) -> Option<Diagnostic> {
+    let mut name = ""
+    let mut public = true
+    let mut trait_name: Option<String> = None
+    match marked {
+        MarkedNever(kind, trait_impl_method) => {
+            let mut d = error_at(
+                "E0107",
+                "`@deprecated` cannot be applied to ${kind}",
+                file,
+                attr.name.span,
+                "cannot be deprecated",
+            )
+            d.add_note(DEPRECATED_GOES_ON)
+            if trait_impl_method { d.add_note("deprecate the trait's method instead") }
+            return Some(d)
+        }
+        MarkedItem(n, p, t) => {
+            name = n
+            public = p
+            trait_name = t
+        }
+    }
+    if earlier {
+        return Some(
+            error_at(
+                "E0107",
+                "`${name}` is marked `@deprecated` twice",
+                file,
+                attr.name.span,
+                "a second `@deprecated`",
+            ),
+        )
+    }
+    if !public {
+        let whom = match trait_name {
+            Some(t) => "the trait `${t}`"
+            None => "`${name}`"
+        }
+        return Some(
+            error_at(
+                "E0107",
+                "`@deprecated` needs a public item, and ${whom} is not `pub`",
+                file,
+                attr.name.span,
+                "not public",
+            ),
+        )
+    }
+    let args = attr.args
+    if args.is_empty() {
+        let mut d = error_at(
+            "E0107",
+            "`@deprecated` needs a note saying what to use instead",
+            file,
+            attr.name.span,
+            "no note",
+        )
+        d.add_note("write `@deprecated(\"...\")`")
+        return Some(d)
+    }
+    for arg in args.iter() {
+        match arg {
+            AttrIdent(id) => return Some(
+                error_at(
+                    "E0107",
+                    "`@deprecated` takes one argument, a string",
+                    file,
+                    id.span,
+                    "not a string",
+                ),
+            )
+            AttrStr(_) => ()
+        }
+    }
+    if args.len() > 1 {
+        return Some(
+            error_at(
+                "E0107",
+                "`@deprecated` takes one argument, a string",
+                file,
+                attr_arg_span(args.at(1)),
+                "a second argument",
+            ),
+        )
+    }
+    match args.at(0) {
+        AttrStr(note) => if note.value.trim() == "" {
+            return Some(
+                error_at(
+                    "E0107",
+                    "`@deprecated`'s note is empty",
+                    file,
+                    note.span,
+                    "say what to use instead",
+                ),
+            )
+        }
+        AttrIdent(_) => ()
+    }
+    None
+}
+
+/// The attributes of a trait's methods, in source order, after the
+/// trait's own (`validate_trait_members`, 6.3); a trait's method is as
+/// public as its trait.
+fn validate_trait_members(t: TraitDecl, mut diagnostics: Vec<Diagnostic>, file: String) {
+    for item in t.items.iter() {
+        let mut attrs: Vec<Attribute> = Vec::new()
+        let mut name = ""
+        match item {
+            TraitItemRequired(sig) => {
+                attrs = sig.attrs
+                name = sig.name.value
+            }
+            TraitItemProvided(f) => {
+                attrs = f.attrs
+                name = f.name.value
+            }
+            TraitItemAssocType(_, _, _) => continue
+        }
+        let marked = MarkedItem("${t.name.value}::${name}", is_pub(t.vis), Some(t.name.value))
+        validate_attrs_reject_test(attrs, "a trait method", marked, diagnostics, file)
+    }
+}
+
+/// The attributes of an impl's methods and consts, in source order, after
+/// the impl's own (`validate_impl_members`, 6.3); an inherent method is
+/// named `Type::name` (`impl_type_name`).
+fn validate_impl_members(i: ImplBlock, mut diagnostics: Vec<Diagnostic>, file: String) {
+    // Each member by where its name starts: functions, then consts, merged.
+    let mut fi = 0
+    let mut ci = 0
+    while fi < i.functions.len() || ci < i.consts.len() {
+        let take_fn = if fi >= i.functions.len() {
+            false
+        } else if ci >= i.consts.len() {
+            true
+        } else {
+            i.functions.at(fi).name.span.start <= i.consts.at(ci).name.span.start
+        }
+        if take_fn {
+            let f = i.functions.at(fi)
+            let marked = match i.trait_ {
+                Some(_) => MarkedNever("a method of a trait impl", true)
+                None => marked_item("${impl_type_name(i.ty.value)}::${f.name.value}", f.vis)
+            }
+            validate_attrs_reject_test(f.attrs, "a method", marked, diagnostics, file)
+            fi += 1
+        } else {
+            let c = i.consts.at(ci)
+            let marked = MarkedNever("an associated const", false)
+            validate_attrs_reject_test(c.attrs, "an associated const", marked, diagnostics, file)
+            ci += 1
+        }
+    }
+}
+
 /// A function's attributes: E0082 with a fix for an unknown one, and for
 /// `@test`, E0085 for an unknown argument and E0084 for a shape a test may
 /// not have; a well-formed test is collected once
@@ -1306,12 +1509,22 @@ fn validate_attrs_reject_test(
 fn validate_test_function(
     f: Function,
     def_id: Int,
+    marked: Marked,
     mut diagnostics: Vec<Diagnostic>,
     mut tests: Vec<TestFn>,
     file: String,
 ) {
     let mut collected = false
+    let mut deprecated = false
     for attr in f.attrs.iter() {
+        if attr.name.value == "deprecated" {
+            match deprecated_misuse(attr, marked, deprecated, file) {
+                Some(d) => diagnostics.push(d)
+                None => ()
+            }
+            deprecated = true
+            continue
+        }
         if attr.name.value != "test" {
             let mut d = unknown_attribute(attr, file)
             match change_to(file, attr.name, KNOWN_ATTRIBUTES) {
@@ -1324,23 +1537,33 @@ fn validate_test_function(
         let mut well_formed = true
         let mut should_panic = false
         for arg in attr.args.iter() {
-            if arg.value == "should_panic" {
-                should_panic = true
-            } else {
-                let mut d = error_at(
-                    "E0085",
-                    "unknown `@test` argument `${arg.value}`; the accepted arguments are: ${", ".join(KNOWN_TEST_ARGS)}",
-                    file,
-                    arg.span,
-                    "unknown argument",
-                )
-                match change_to(file, arg, KNOWN_TEST_ARGS) {
-                    Some(fix) => d.add_fix(fix)
-                    None => ()
+            // A string argument is shown in its quotes, with no fix (6.3).
+            let mut shown = ""
+            let mut fix: Option<Fix> = None
+            match arg {
+                AttrIdent(name) => {
+                    if name.value == "should_panic" {
+                        should_panic = true
+                        continue
+                    }
+                    shown = name.value
+                    fix = change_to(file, name, KNOWN_TEST_ARGS)
                 }
-                diagnostics.push(d)
-                well_formed = false
+                AttrStr(text) => shown = "\"${text.value}\""
+            }
+            let mut d = error_at(
+                "E0085",
+                "unknown `@test` argument `${shown}`; the accepted arguments are: ${", ".join(KNOWN_TEST_ARGS)}",
+                file,
+                attr_arg_span(arg),
+                "unknown argument",
+            )
+            match fix {
+                Some(f) => d.add_fix(f)
+                None => ()
             }
+            diagnostics.push(d)
+            well_formed = false
         }
         let violations = test_shape_violations(f)
         if !violations.is_empty() {
````

- [ ] **Step 4: Run.** The build, `S` in three runs (prefix `s5`) and `SH >
  "$P/exec63/sh-5.txt" 2>&1` with its build, with this step's labels.
  Expected: `1323 1 8` (130 s), `2 0 0`, `1564 0 1` (208 s): `2889 1 9
  116`; `SH` 72 passed, 3 ignored, in about 190 s (189.76 s). Then
  `cleantmp`.
- [ ] **Step 5: The checks,** as Task 1, Step 5. Expected: each clean.
- [ ] **Step 6: The day** (decision 30), each a command of its own:

  ```sh
  bash "$P/exec63/redate.sh" e0107 "$(date -u +%F)"
  bash "$P/exec63/redate.sh" --check e0107 "$(date -u +%F)" | tail -1
  ```

  Expected: `redate: the E0107 row (nova-spec/12-TYPESYSTEM.md): DAY`, the
  commit's UTC day, and `redate: ok`, twice. The split's row says
  2026-12-02; on another day the first command rewrites that one line.
- [ ] **Step 7: Commit.** `git add -A`; `git status --short` lists 23 `A`
  and 20 `M`; `git commit -F "$P/exec63/msg-63-t5.txt"`; then `bash
  "$P/exec63/redate.sh" --check e0107 "$(TZ=UTC git log -1
  --date=format-local:%Y-%m-%d --format=%ad)" | tail -1` prints `redate:
  ok` (the commit's own day; if the day turned before the commit, Step 6
  runs again and the commit is amended, before any later task). `git diff --stat bfa74ad2 HEAD -- . ':(exclude)docs/superpowers'` prints nothing, or the row's one line if the day
  is not 2026-12-02.

### Task 6: `@deprecated`: the warning E0106 in both type checkers

**Files:** create `tests/runtime/deprecated/main.nova`, `old.nova` and
`main.stdout`, the differential's 12 case files (`cases/check/` four
directories, `cases/check-test/deprecated_in_a_test/`,
`cases/check-wasm/deprecated_on_wasm/`) and
`crates/nova-typeck/src/check/deprecated_tests.rs`; modify
`crates/nova-typeck/src/check.rs` and `check/items.rs`,
`crates/nova-resolver/src/lib.rs` (`parse_std_from`),
`selfhost/src/typeck.nova`, `typeck_call.nova`, `typeck_expr.nova`,
`typeck_method.nova`, `typeck_pattern.nova`, `typeck_traits.nova`,
`typeck_ty.nova`, `typeck_view.nova` and `typeck_tests.nova`,
`run_tests.rs`, `wasm_tests.rs`, `selfhost.rs`,
`crates/nova-driver/tests/registry.rs`, and `nova-spec/12-TYPESYSTEM.md`
(E0106's row).

- [ ] **Step 1: The message.**

```sh
cat > "$P/exec63/msg-63-t6.txt" <<'EOF'
@deprecated: the warning E0106 in both type checkers

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

- [ ] **Step 2: The tests, and their failure.** `patch_block t6-tests`
  (the block below), then, each a command of its own:

  ```sh
  dfchk "Task 6 Step 2, before the build"
  cargo build --locked --workspace
  cargo test --locked --workspace --no-run > "$P/exec63/t6-fail.txt" 2>&1; echo "exit $?"
  grep -E '^error(\[E[0-9]+\])?:' "$P/exec63/t6-fail.txt" | sort | uniq -c
  cleantmp; dfchk "Task 6 Step 2, before the runs"
  S --test run_tests --test wasm_tests --test registry -- deprecated > "$P/exec63/t6-int.txt" 2>&1; echo "exit $?"
  grep '^test result' "$P/exec63/t6-int.txt" | awk '{p += $4; f += $6; i += $8; n += 1} END {print p, f, i, n}'; grep '^test .* \(ok\|FAILED\)$' "$P/exec63/t6-int.txt" | sort
  NOVA_REQUIRE_CLANG=1 NOVA_CLANG=clang-18 S --test run_tests -- deprecated_build_release > "$P/exec63/t6-release.txt" 2>&1; echo "exit $?"
  grep '^test .* FAILED$' "$P/exec63/t6-release.txt"
  ```

  then `SH > "$P/exec63/sh-6t.txt" 2>&1` with its build, and `grep '^test
  .* FAILED$' "$P/exec63/sh-6t.txt" | sort -u`. Expected: the build
  `Finished`; `exit 101` and exactly:

  ```
        1 error: could not compile `nova-typeck` (lib test) due to 3 previous errors
        1 error[E0425]: cannot find function `parse_std_from` in crate `nova_resolver`
        1 error[E0609]: no field `deprecated_trait_methods` on type `&items::ItemTables`
        1 error[E0609]: no field `deprecated` on type `&items::ItemTables`
  ```

  then `exit 101`, `2 5 0 4`: FAILED `a_path_dependencys_own_deprecated_use_is_shown`,
  `a_programs_use_of_a_dependencys_deprecated_item_is_shown`,
  `deprecated_build_standalone`,
  `deprecated_builds_with_its_warnings_and_runs_under_node` and
  `deprecated_run` (no E0106 yet); `ok`
  `a_dependencys_own_deprecated_use_is_neither_shown_nor_counted` (nothing
  warns, so nothing is hidden yet: mutant D7 shows its red, decision 28)
  and `deprecated_build_release` (it passes without `clang`, saying so);
  then, with `clang-18` required, `exit 101` and `deprecated_build_release`
  FAILED; `SH` `70 passed; 3 failed; 3 ignored` (191.18 s), the grep
  listing `n_warns_at_a_roots_use_of_a_std_copys_deprecated_function_and_nowhere_in_std`,
  `the_hir_dumps_agree_on_std_the_corpus_and_the_cases` (E0106 occurs
  nowhere in either dump), `the_selfhost_tests_pass`, and N's own one (123
  passed, 1 failed): `an_items_use_of_a_deprecated_item_warns_outside_its_module_once`.

  **The differential's new cases pass here** (decision 28): S0's half of
  the code alone, then the HIR differential, then the half taken back,
  each a command of its own. First the code's block, its one context line
  that holds E0107's row set to the day Task 5 gave the row (the split
  dated it 2026-12-02; on another day the block would not apply,
  decision 30); the second line reads the day and uses it in the same
  shell:

  ```sh
  block t6-code
  D5=$(sed -n 's/^| E0107 | .*(added \([0-9-]*\), Phase 6\.3) |$/\1/p' nova-spec/12-TYPESYSTEM.md); echo "$D5"; sed -i "s/^\( | E0107 | .*(added \)2026-12-02\(, Phase 6\.3) |\)$/\1$D5\2/" "$P/exec63/t6-code.patch"; grep -c "^ | E0107 | .*(added $D5, Phase 6\.3) |$" "$P/exec63/t6-code.patch"
  git apply --check "$P/exec63/t6-code.patch"; echo "check $?"
  git apply --include='crates/*' --include='nova-spec/*' "$P/exec63/t6-code.patch"
  dfchk "Task 6 Step 2, before the S0 half's build"
  cargo build --locked --workspace
  cargo test --locked --workspace --test selfhost --no-run
  cleantmp; dfchk "Task 6 Step 2, before the S0 half's differential"
  SH the_hir_dumps_agree_on_std_the_corpus_and_the_cases > "$P/exec63/t6-half.txt" 2>&1; echo "exit $?"
  grep '^test result\|^test .* FAILED$' "$P/exec63/t6-half.txt"; grep 'the dumps differ in' "$P/exec63/t6-half.txt" | cut -d, -f1
  git apply -R --include='crates/*' --include='nova-spec/*' "$P/exec63/t6-code.patch"; git status --short | grep -vc '^??'
  ```

  Expected: Task 5's day and `1`; `check 0`; the half applies, printing
  nothing; each build `Finished`;
  `exit 101`, `0 passed; 1 failed` (74.39 s), and six lines, `the dumps
  differ in` `deprecated_in_a_test/main.nova`, `deprecated_on_wasm/main.nova`,
  `deprecated_uses/main.nova`, `deprecated_in_signatures_and_bounds/main.nova`,
  `deprecated_inside_a_deprecated_item/main.nova` and
  `tests/runtime/deprecated/main.nova` (S0's dumps hold E0106, N's not;
  the order is the replay's); then the half taken back,
  printing nothing, and `git status --short` as after the tests patch (7
  `M`; the 16 new files untracked).

<!-- patch t6-tests -->
````diff
diff --git a/crates/nova-cli/tests/run_tests.rs b/crates/nova-cli/tests/run_tests.rs
index c3f634da..c7be729e 100644
--- a/crates/nova-cli/tests/run_tests.rs
+++ b/crates/nova-cli/tests/run_tests.rs
@@ -710,6 +710,101 @@ fn conflicting_cross_module_extern_signatures_report_e0075() {
     assert!(!stderr.contains("panicked"), "should not panic: {stderr}");
 }
 
+/// The E0106 headers `tests/runtime/deprecated/main.nova` gives, in order:
+/// one for each use in `main.nova` of an item `old.nova` deprecates, with
+/// its note, and none for `old.nova`'s own uses, in the items' module
+/// (6.3, ADR 0065).
+const DEPRECATED_WARNINGS: [&str; 6] = [
+    "warning[E0106]: `old_add` is deprecated: use `add` instead",
+    "warning[E0106]: `MAX` is deprecated: use `LIMIT` instead",
+    "warning[E0106]: `Point` is deprecated: use `Pair` instead",
+    "warning[E0106]: `Shade` is deprecated: use `Hue` instead",
+    "warning[E0106]: `Shape::area` is deprecated: use `size` instead",
+    "warning[E0106]: `Counter::incr` is deprecated: use `bump` instead",
+];
+
+/// `stderr`'s E0106s are [`DEPRECATED_WARNINGS`], each at `main.nova`.
+fn assert_deprecated_warnings(stderr: &str) {
+    let headers: Vec<&str> = stderr
+        .lines()
+        .filter(|l| l.starts_with("warning[E0106]"))
+        .collect();
+    assert_eq!(headers, DEPRECATED_WARNINGS, "stderr: {stderr}");
+    let at: Vec<&str> = stderr.lines().filter(|l| l.contains("┌─")).collect();
+    assert_eq!(at.len(), DEPRECATED_WARNINGS.len(), "stderr: {stderr}");
+    assert!(
+        at.iter().all(|l| l.contains("main.nova:")),
+        "stderr: {stderr}"
+    );
+}
+
+/// `tests/runtime/deprecated/`'s expected output.
+fn deprecated_stdout() -> String {
+    std::fs::read_to_string(repo_root().join("tests/runtime/deprecated/main.stdout"))
+        .expect("the expected output")
+        .replace("\r\n", "\n")
+}
+
+/// A module's deprecated function, const, record, sum, trait method and
+/// inherent method, each used once from `main.nova` under `nova run`: one
+/// E0106 a use, a warning, so the program runs (6.3).
+#[test]
+fn deprecated_run() {
+    let a = nova()
+        .arg("run")
+        .arg(repo_root().join("tests/runtime/deprecated/main.nova"))
+        .assert()
+        .success()
+        .stdout(deprecated_stdout());
+    assert_deprecated_warnings(&String::from_utf8_lossy(&a.get_output().stderr));
+}
+
+/// [`deprecated_run`] under `nova build`: the build warns as `run` does,
+/// and the executable prints the same.
+#[test]
+fn deprecated_build_standalone() {
+    deprecated_built(&[], "build");
+}
+
+/// [`deprecated_run`] under `nova build --release`, through `clang`, under
+/// `NOVA_REQUIRE_CLANG=1` as CI's Ubuntu leg sets it; elsewhere it says so
+/// and passes.
+#[test]
+fn deprecated_build_release() {
+    if std::env::var("NOVA_REQUIRE_CLANG").as_deref() != Ok("1") {
+        eprintln!("deprecated --release: not run (set NOVA_REQUIRE_CLANG=1 to run it)");
+        return;
+    }
+    deprecated_built(&["--release"], "release");
+}
+
+/// `tests/runtime/deprecated/main.nova` built with `flags` into
+/// `nova-deprecated-test-<name>` and run: [`DEPRECATED_WARNINGS`] from the
+/// build, the expected output from the executable.
+fn deprecated_built(flags: &[&str], name: &str) {
+    let dir = std::env::temp_dir().join(format!("nova-deprecated-test-{name}"));
+    let _ = std::fs::remove_dir_all(&dir);
+    std::fs::create_dir_all(&dir).expect("temp dir");
+    let exe = dir.join(format!("main{}", std::env::consts::EXE_SUFFIX));
+    let a = nova()
+        .arg("build")
+        .args(flags)
+        .arg(repo_root().join("tests/runtime/deprecated/main.nova"))
+        .arg("-o")
+        .arg(&exe)
+        .assert()
+        .success();
+    assert_deprecated_warnings(&String::from_utf8_lossy(&a.get_output().stderr));
+    let out = Command::new(&exe)
+        .assert()
+        .success()
+        .get_output()
+        .stdout
+        .clone();
+    assert_eq!(String::from_utf8_lossy(&out), deprecated_stdout());
+    let _ = std::fs::remove_dir_all(&dir);
+}
+
 #[test]
 fn modules_run() {
     let expected = std::fs::read_to_string(repo_root().join("tests/runtime/modules/main.stdout"))
diff --git a/crates/nova-cli/tests/selfhost.rs b/crates/nova-cli/tests/selfhost.rs
index dbeeee1c..a5442615 100644
--- a/crates/nova-cli/tests/selfhost.rs
+++ b/crates/nova-cli/tests/selfhost.rs
@@ -1264,6 +1264,59 @@ fn a_trait_a_shared_std_module_exports_keeps_its_id_in_each_program() {
     assert_eq!(n.replace(&line, ""), String::from_utf8_lossy(&s0.stdout));
 }
 
+/// std never warns of its own deprecated items, in N (6.3, spec §3.1.5): a
+/// copy of std whose `bytes` deprecates `bytes_from_ints`, which `io` and
+/// `crypto` call, gives no diagnostic alone, so N still shares it; a root's
+/// call of it gives one E0106, labelled at the root's use, and none in
+/// std; N's dump is otherwise S0's, whose std is built in and deprecates
+/// nothing (nova-typeck's own test pins S0's side).
+#[test]
+fn n_warns_at_a_roots_use_of_a_std_copys_deprecated_function_and_nowhere_in_std() {
+    let std = std_copy("deprecated-std");
+    let bytes = std.join("bytes").join("lib.nova");
+    let text = std::fs::read_to_string(&bytes).expect("read bytes");
+    let marked = text.replacen(
+        "pub fn bytes_from_ints(",
+        "@deprecated(\"use from_ints\")\npub fn bytes_from_ints(",
+        1,
+    );
+    assert_ne!(marked, text, "no bytes_from_ints in std's bytes");
+    std::fs::write(&bytes, marked).expect("alter bytes");
+    let std = std.display().to_string();
+    let part = run(
+        selfhost(),
+        &["hir", "--std", &std, "--std-part"],
+        &root(),
+        &[],
+    )
+    .expect("run N's std part");
+    let part = String::from_utf8_lossy(&part.stdout).into_owned();
+    assert!(
+        part.contains("(Diagnostics)"),
+        "std gave a diagnostic: {part}"
+    );
+    let dir = fresh_dir("deprecated-root");
+    let roots = ["a.nova".to_string()];
+    let source = "fn main() {\n    let b = bytes_from_ints([1])\n    println(\"${b.len()}\")\n}\n";
+    std::fs::write(dir.join(&roots[0]), source).expect("write a.nova");
+    let s0 = run(&nova(), HIR_S0, &dir, &roots).expect("run S0");
+    let n = run(selfhost(), &["hir", "--std", &std], &dir, &roots).expect("run N");
+    assert_eq!((s0.code, n.code), (Some(0), Some(0)), "{}", n.stderr);
+    let at = source.find("bytes_from_ints").expect("the use");
+    let warning = format!(
+        "(Diagnostics\n  (Warning \"E0106\" \"`bytes_from_ints` is deprecated: use from_ints\"\n    \
+         (Primary \"a\":{at}..{} \"deprecated\")))",
+        at + "bytes_from_ints".len()
+    );
+    let n = String::from_utf8_lossy(&n.stdout);
+    assert_eq!(n.matches("E0106").count(), 1, "{n}");
+    assert!(n.contains(&warning), "{n}");
+    assert_eq!(
+        n.replace(&warning, "(Diagnostics)"),
+        String::from_utf8_lossy(&s0.stdout)
+    );
+}
+
 /// N shares std resolved once only when std alone gives no diagnostic and
 /// holds no `@test` function, either of which the shared path would drop
 /// (ADR 0054 §9): with a std whose `core` defines a name twice, or whose
@@ -4010,19 +4063,20 @@ const HIR_N: &[&str] = &["hir"];
 
 /// The item codes of 5.3a (spec 5.3 §3.2): each occurs among the HIR
 /// dumps of the cases, the corpus and the fuzzer's inputs. E0092 is the
-/// WASM target's.
-const ITEM_CODES: [&str; 16] = [
+/// WASM target's. E0106 (6.3) comes from the item passes, a signature's or
+/// a bound's use, and from the bodies.
+const ITEM_CODES: [&str; 17] = [
     "E0001", "E0010", "E0012", "E0015", "E0070", "E0071", "E0072", "E0073", "E0074", "E0076",
-    "E0077", "E0078", "E0092", "E0105", "E0403", "E0900",
+    "E0077", "E0078", "E0092", "E0105", "E0106", "E0403", "E0900",
 ];
 
 /// The type checker's body codes (spec 5.3 §4.4), beside the item codes
-/// ([`ITEM_CODES`]): each of the 38 occurs among the HIR dumps of the
+/// ([`ITEM_CODES`]): each of the 39 occurs among the HIR dumps of the
 /// cases and the corpus.
-const BODY_CODES: [&str; 22] = [
+const BODY_CODES: [&str; 23] = [
     "E0011", "E0013", "E0014", "E0016", "E0020", "E0021", "E0022", "E0060", "E0080", "E0081",
     "E0086", "E0087", "E0094", "E0095", "E0096", "E0097", "E0098", "E0099", "E0100", "E0101",
-    "E0103", "E0104",
+    "E0103", "E0104", "E0106",
 ];
 
 /// The type checker's cases under `mode` (5.3a): `cases/check/` under
@@ -7413,6 +7467,24 @@ const PROBE_INPUTS: &[(&str, &str)] = &[
         "frem.nova",
         "fn main() {\n    let a = 5.5\n    let b = 2.0\n    println(\"${a % b}\")\n}\n",
     ),
+    // A package whose `main` uses `old`'s deprecated items: E0106, a
+    // warning, each at its use, and `ok:` (6.3).
+    (
+        "depr/nova.toml",
+        "[package]\nname = \"depr\"\nversion = \"0.1.0\"\nedition = \"2026\"\n",
+    ),
+    (
+        "depr/src/main.nova",
+        "import old::{old_add, Counter}\n\nfn main() {\n    let c = Counter { n: 1 }\n    \
+         println(\"${old_add(1, 2)} ${c.incr().n}\")\n}\n",
+    ),
+    (
+        "depr/src/old.nova",
+        "@deprecated(\"use `add` instead\")\npub fn old_add(a: Int, b: Int) -> Int { a + b }\n\n\
+         pub record Counter { pub n: Int }\n\nimpl Counter {\n    \
+         @deprecated(\"use `bump` instead\")\n    pub fn incr(self) -> Counter { Counter { n: \
+         self.n + 1 } }\n}\n",
+    ),
     // A package whose manifest has a key N's manifest reader does not read.
     (
         "pkg/nova.toml",
@@ -7664,6 +7736,7 @@ const PROBES: &[Probe] = {
         check("check a parse error", &["check", "parse.nova"]),
         check("check a clean program", &["check", "clean.nova"]),
         check("check float %", &["check", "frem.nova"]),
+        check("check a package's E0106", &["check", "depr/src/main.nova"]),
         check("check a missing FILE", &["check", "nope.nova"]),
         check("check a directory as FILE", &["check", "dir.nova"]),
         build(
diff --git a/crates/nova-cli/tests/selfhost/cases/check-test/deprecated_in_a_test/main.nova b/crates/nova-cli/tests/selfhost/cases/check-test/deprecated_in_a_test/main.nova
new file mode 100644
index 00000000..414a9105
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/check-test/deprecated_in_a_test/main.nova
@@ -0,0 +1,7 @@
+// A test's use warns, as any other (6.3).
+import old::{old_add}
+
+@test
+fn adds() { assert_eq(old_add(1, 2), 3) }
+
+fn main() {}
diff --git a/crates/nova-cli/tests/selfhost/cases/check-test/deprecated_in_a_test/old.nova b/crates/nova-cli/tests/selfhost/cases/check-test/deprecated_in_a_test/old.nova
new file mode 100644
index 00000000..f1eed18e
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/check-test/deprecated_in_a_test/old.nova
@@ -0,0 +1,2 @@
+@deprecated("use `add` instead")
+pub fn old_add(a: Int, b: Int) -> Int { a + b }
diff --git a/crates/nova-cli/tests/selfhost/cases/check-wasm/deprecated_on_wasm/main.nova b/crates/nova-cli/tests/selfhost/cases/check-wasm/deprecated_on_wasm/main.nova
new file mode 100644
index 00000000..af51ad10
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/check-wasm/deprecated_on_wasm/main.nova
@@ -0,0 +1,4 @@
+// E0106 for the WASM target, as natively (6.3).
+import old::{old_add, Counter}
+
+fn main() { println("${old_add(1, Counter { n: 1 }.incr().n)}") }
diff --git a/crates/nova-cli/tests/selfhost/cases/check-wasm/deprecated_on_wasm/old.nova b/crates/nova-cli/tests/selfhost/cases/check-wasm/deprecated_on_wasm/old.nova
new file mode 100644
index 00000000..a6c1b556
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/check-wasm/deprecated_on_wasm/old.nova
@@ -0,0 +1,9 @@
+@deprecated("use `add` instead")
+pub fn old_add(a: Int, b: Int) -> Int { a + b }
+
+pub record Counter { pub n: Int }
+
+impl Counter {
+    @deprecated("use `bump` instead")
+    pub fn incr(self) -> Counter { Counter { n: self.n + 1 } }
+}
diff --git a/crates/nova-cli/tests/selfhost/cases/check/deprecated_an_import_alone/main.nova b/crates/nova-cli/tests/selfhost/cases/check/deprecated_an_import_alone/main.nova
new file mode 100644
index 00000000..14e41ff6
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/check/deprecated_an_import_alone/main.nova
@@ -0,0 +1,5 @@
+// An import of deprecated items is no use: no E0106 until a name is used
+// (6.3).
+import old::{old_add, Point, add}
+
+fn main() { println("${add(1, 2)}") }
diff --git a/crates/nova-cli/tests/selfhost/cases/check/deprecated_an_import_alone/old.nova b/crates/nova-cli/tests/selfhost/cases/check/deprecated_an_import_alone/old.nova
new file mode 100644
index 00000000..a717c96b
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/check/deprecated_an_import_alone/old.nova
@@ -0,0 +1,8 @@
+// Deprecated items another module imports and never uses (6.3).
+@deprecated("use `add` instead")
+pub fn old_add(a: Int, b: Int) -> Int { a + b }
+
+@deprecated("use `Pair` instead")
+pub record Point { pub x: Int, pub y: Int }
+
+pub fn add(a: Int, b: Int) -> Int { a + b }
diff --git a/crates/nova-cli/tests/selfhost/cases/check/deprecated_in_signatures_and_bounds/main.nova b/crates/nova-cli/tests/selfhost/cases/check/deprecated_in_signatures_and_bounds/main.nova
new file mode 100644
index 00000000..e926e0e4
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/check/deprecated_in_signatures_and_bounds/main.nova
@@ -0,0 +1,22 @@
+// E0106 from the item passes: a signature's types, a record's field and a
+// sum's payload, a bound, a supertrait, a trait method's signature, a
+// provided method's parameter (two passes, one E0106), an impl's header
+// and an extern-free const's type (6.3).
+import old::{Point, Old, Shade}
+
+record Holder { p: Point, s: Option<Shade> }
+
+type Either = | One(Point) | Two
+
+trait Sub: Old {
+    fn get(self) -> Point
+    fn put(self, p: Point) -> Int { p.x }
+}
+
+record Mine { n: Int }
+
+impl Old for Mine { fn o(self) -> Int { self.n } }
+
+fn pick<T: Old>(x: T, p: Point) -> Shade { Shade::Light }
+
+fn main() {}
diff --git a/crates/nova-cli/tests/selfhost/cases/check/deprecated_in_signatures_and_bounds/old.nova b/crates/nova-cli/tests/selfhost/cases/check/deprecated_in_signatures_and_bounds/old.nova
new file mode 100644
index 00000000..45a569b9
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/check/deprecated_in_signatures_and_bounds/old.nova
@@ -0,0 +1,8 @@
+@deprecated("use `Pair` instead")
+pub record Point { pub x: Int, pub y: Int }
+
+@deprecated("use `Measure` instead")
+pub trait Old { fn o(self) -> Int }
+
+@deprecated("use `Hue` instead")
+pub type Shade = | Light | Dark
diff --git a/crates/nova-cli/tests/selfhost/cases/check/deprecated_inside_a_deprecated_item/main.nova b/crates/nova-cli/tests/selfhost/cases/check/deprecated_inside_a_deprecated_item/main.nova
new file mode 100644
index 00000000..e00deebb
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/check/deprecated_inside_a_deprecated_item/main.nova
@@ -0,0 +1,7 @@
+// A use inside an item that is itself deprecated still warns (6.3).
+import old::{old_add}
+
+@deprecated("use `sum` instead")
+pub fn total(a: Int) -> Int { old_add(a, old_add(a, 1)) }
+
+fn main() { println("${total(1)}") }
diff --git a/crates/nova-cli/tests/selfhost/cases/check/deprecated_inside_a_deprecated_item/old.nova b/crates/nova-cli/tests/selfhost/cases/check/deprecated_inside_a_deprecated_item/old.nova
new file mode 100644
index 00000000..f1eed18e
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/check/deprecated_inside_a_deprecated_item/old.nova
@@ -0,0 +1,2 @@
+@deprecated("use `add` instead")
+pub fn old_add(a: Int, b: Int) -> Int { a + b }
diff --git a/crates/nova-cli/tests/selfhost/cases/check/deprecated_uses/main.nova b/crates/nova-cli/tests/selfhost/cases/check/deprecated_uses/main.nova
new file mode 100644
index 00000000..4905d746
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/check/deprecated_uses/main.nova
@@ -0,0 +1,36 @@
+// Each kind of use of `old`'s deprecated items from another module: a
+// function called and as a value, a const, a record in a signature, an
+// annotation, a type argument and a literal, a sum's variants bare and
+// qualified in an expression and a pattern, a trait as a bound, in a
+// `where` clause and an impl's header, `Type::f` of an associated function
+// inherent and a trait's, inherent and trait methods on a concrete type
+// and through a bound, a provided method, a generic impl's and an array
+// impl's method: one E0106 each, at the use (6.3).
+import old::{old_add, MAX, Point, Shade, Light, Dark, Old, Shape, Counter, Box}
+
+record Mine { n: Int }
+
+impl Old for Mine { fn o(self) -> Int { self.n } }
+
+fn sig(p: Point) -> Point { p }
+fn bound<T: Old>(x: T) -> Int { x.o() }
+fn wh<T>(x: T) -> Int where T: Old { x.o() }
+fn via<T: Shape>(x: T) -> Int { x.area() + T::make().size() }
+
+fn main() {
+    let f = old_add
+    let q: Option<Point> = None
+    let p = sig(Point { x: f(1, MAX), y: 2 })
+    let t = Dark(3)
+    let s = Light
+    let n = match s {
+        Light => 0
+        Shade::Dark(k) => k
+    }
+    let c = Counter::start()
+    let m = Counter::make()
+    let b = Box { v: 1 }
+    let arr = [1, 2]
+    let _ = (q, t, bound(Mine { n: 1 }), wh(c), via(c))
+    println("${p.x + n + c.incr().n + c.area() + m.n + c.label().len() + b.get() + arr.total()}")
+}
diff --git a/crates/nova-cli/tests/selfhost/cases/check/deprecated_uses/old.nova b/crates/nova-cli/tests/selfhost/cases/check/deprecated_uses/old.nova
new file mode 100644
index 00000000..34253231
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/check/deprecated_uses/old.nova
@@ -0,0 +1,77 @@
+// Every kind of deprecated item, each used here too, in its own module,
+// where nothing warns (6.3).
+@deprecated("use `add` instead")
+pub fn old_add(a: Int, b: Int) -> Int { a + b }
+
+@deprecated("use `LIMIT` instead")
+pub const MAX: Int = 10
+
+@deprecated("use `Pair` instead")
+pub record Point { pub x: Int, pub y: Int }
+
+@deprecated("use `Hue` instead")
+pub type Shade = | Light | Dark(Int)
+
+@deprecated("use `Measure` instead")
+pub trait Old { fn o(self) -> Int }
+
+pub trait Shape {
+    @deprecated("use `size` instead")
+    fn area(self) -> Int
+    fn size(self) -> Int
+    @deprecated("use `fresh` instead")
+    fn make() -> Self
+    @deprecated("use `name` instead")
+    fn label(self) -> String { "shape" }
+}
+
+pub record Counter { pub n: Int }
+
+impl Counter {
+    @deprecated("use `bump` instead")
+    pub fn incr(self) -> Counter { Counter { n: self.n + 1 } }
+    @deprecated("use `zero` instead")
+    pub fn start() -> Counter { Counter { n: 0 } }
+}
+
+impl Shape for Counter {
+    fn area(self) -> Int { self.n }
+    fn size(self) -> Int { self.n }
+    fn make() -> Counter { Counter { n: 1 } }
+}
+
+impl Old for Counter { fn o(self) -> Int { self.n } }
+
+pub record Box<T> { pub v: T }
+
+impl<T> Box<T> {
+    @deprecated("use `unwrap` instead")
+    pub fn get(self) -> T { self.v }
+}
+
+impl [Int] {
+    @deprecated("use `sum` instead")
+    pub fn total(self) -> Int { 0 }
+}
+
+fn sig(p: Point) -> Point { p }
+fn bound<T: Old>(x: T) -> Int { x.o() }
+fn wh<T>(x: T) -> Int where T: Old { x.o() }
+fn via<T: Shape>(x: T) -> Int { x.area() + T::make().size() }
+
+pub fn inside(s: Shade) -> Int {
+    let f = old_add
+    let q: Option<Point> = None
+    let p = sig(Point { x: f(1, MAX), y: 2 })
+    let t = Dark(3)
+    let n = match s {
+        Light => 0
+        Shade::Dark(k) => k
+    }
+    let c = Counter::start()
+    let m = Counter::make()
+    let b = Box { v: 1 }
+    let arr = [1, 2]
+    let _ = (q, t, bound(c), wh(c), via(c))
+    p.x + n + c.incr().n + c.area() + m.n + c.label().len() + b.get() + arr.total()
+}
diff --git a/crates/nova-cli/tests/wasm_tests.rs b/crates/nova-cli/tests/wasm_tests.rs
index 5587551b..a32dca4e 100644
--- a/crates/nova-cli/tests/wasm_tests.rs
+++ b/crates/nova-cli/tests/wasm_tests.rs
@@ -1895,6 +1895,46 @@ fn gate_program_with(name: &str, kind: &str, env: &[(&str, &str)]) {
     assert_eq!(stdout(&a), expected);
 }
 
+/// `tests/runtime/deprecated/` for WASM, run under Node (6.3): the build
+/// gives one E0106 for each use in `main.nova` of an item `old.nova`
+/// deprecates, and none for `old.nova`'s own, and the program prints its
+/// native output.
+#[test]
+fn deprecated_builds_with_its_warnings_and_runs_under_node() {
+    let Some(node) = node() else { return };
+    let source = repo_root().join("tests/runtime/deprecated/main.nova");
+    let expected = std::fs::read_to_string(source.with_extension("stdout"))
+        .expect("the expected output")
+        .replace("\r\n", "\n");
+    let dir = std::env::temp_dir().join("nova-deprecated-test-wasm");
+    let _ = std::fs::remove_dir_all(&dir);
+    std::fs::create_dir_all(&dir).expect("create the test directory");
+    let file = source.to_string_lossy().into_owned();
+    let out = dir.join("dist").to_string_lossy().into_owned();
+    let a = nova_in(&dir, &["build", "--target", "wasm", &file, "-o", &out]).success();
+    let err = stderr(&a);
+    let headers: Vec<&str> = err
+        .lines()
+        .filter(|l| l.starts_with("warning[E0106]"))
+        .map(|l| l.split(" is deprecated").next().unwrap_or(l))
+        .collect();
+    assert_eq!(
+        headers,
+        [
+            "warning[E0106]: `old_add`",
+            "warning[E0106]: `MAX`",
+            "warning[E0106]: `Point`",
+            "warning[E0106]: `Shade`",
+            "warning[E0106]: `Shape::area`",
+            "warning[E0106]: `Counter::incr`",
+        ],
+        "{err}"
+    );
+    assert!(!err.contains("old.nova:"), "{err}");
+    let a = run_wasm(node, &dir.join("dist")).success();
+    assert_eq!(stdout(&a), expected);
+}
+
 /// One of the gate's panicking programs: it fails with the native build's
 /// message on stderr and an abort's status, as `run_tests.rs` checks it
 /// natively, and what it printed first passes `printed`. It ends by its
diff --git a/crates/nova-driver/tests/registry.rs b/crates/nova-driver/tests/registry.rs
index 07151180..d75a6922 100644
--- a/crates/nova-driver/tests/registry.rs
+++ b/crates/nova-driver/tests/registry.rs
@@ -180,6 +180,111 @@ fn a_path_dependencys_warning_is_still_shown() {
     assert_eq!(checked.warnings, 1);
 }
 
+/// A module deprecating `old_add`, and a library using it from another
+/// module: E0106 in the library's file (6.3).
+const DEPRECATING: &str =
+    "@deprecated(\"use add\")\npub fn old_add(a: Int, b: Int) -> Int { a + b }\n";
+const USING: &str = "import old::{old_add}\n\npub fn pick(n: Int) -> Int { old_add(n, 1) }\n";
+
+/// A registry dependency's own use of its other module's deprecated item:
+/// E0106 there, labelled in the dependency's file alone, is neither shown
+/// nor counted, as its other warnings (6.3, spec §3.1.5).
+#[test]
+fn a_dependencys_own_deprecated_use_is_neither_shown_nor_counted() {
+    let dir = fresh("dependency-deprecated");
+    let (app, offline) = project(&dir, MAIN, USING);
+    let json = dir
+        .join("registry")
+        .join("src")
+        .join(nova_pm::index_dir_name(INDEX))
+        .join("json-1.0.0");
+    write(&json, &[("src/old.nova", DEPRECATING)]);
+    let checked =
+        check_program_counted(Program::for_package_in(&app, Roots::Program, &offline)).unwrap();
+    assert_eq!(
+        checked,
+        Checked {
+            errors: 0,
+            warnings: 0
+        }
+    );
+    assert!(codes(Program::for_package_in(&app, Roots::Program, &offline)).is_empty());
+}
+
+/// A program's use of a registry dependency's deprecated item: E0106,
+/// labelled at the program's use alone, is shown and counted (6.3).
+#[test]
+fn a_programs_use_of_a_dependencys_deprecated_item_is_shown() {
+    let dir = fresh("uses-deprecated");
+    let lib = "@deprecated(\"use choose\")\npub fn pick(n: Int) -> Int { n }\n";
+    let (app, offline) = project(&dir, MAIN, lib);
+    let checked =
+        check_program_counted(Program::for_package_in(&app, Roots::Program, &offline)).unwrap();
+    assert_eq!(
+        checked,
+        Checked {
+            errors: 0,
+            warnings: 1
+        }
+    );
+    assert_eq!(
+        codes(Program::for_package_in(&app, Roots::Program, &offline)),
+        ["E0106"]
+    );
+}
+
+/// A path dependency's own use of its other module's deprecated item is
+/// shown, as its other warnings are (6.3).
+#[test]
+fn a_path_dependencys_own_deprecated_use_is_shown() {
+    let dir = fresh("path-deprecated");
+    write(
+        &dir.join("geom"),
+        &[
+            ("nova.toml", manifest("geom", "0.1.0", "").as_str()),
+            ("src/lib.nova", USING),
+            ("src/old.nova", DEPRECATING),
+        ],
+    );
+    let app = dir.join("app");
+    write(
+        &app,
+        &[
+            (
+                "nova.toml",
+                manifest(
+                    "app",
+                    "0.1.0",
+                    "\n[dependencies]\ngeom = { path = \"../geom\" }\n",
+                )
+                .as_str(),
+            ),
+            (
+                "src/main.nova",
+                "import geom\n\nfn main() {\n    println(\"${pick(3)}\")\n}\n",
+            ),
+        ],
+    );
+    let offline = Offline {
+        registry: Some(dir.join("registry")),
+        lock: None,
+        dev: true,
+    };
+    let checked =
+        check_program_counted(Program::for_package_in(&app, Roots::Program, &offline)).unwrap();
+    assert_eq!(
+        checked,
+        Checked {
+            errors: 0,
+            warnings: 1
+        }
+    );
+    assert_eq!(
+        codes(Program::for_package_in(&app, Roots::Program, &offline)),
+        ["E0106"]
+    );
+}
+
 #[test]
 fn for_package_in_reads_no_dev_dependencies_when_told() {
     let dir = fresh("no-dev");
diff --git a/crates/nova-typeck/src/check.rs b/crates/nova-typeck/src/check.rs
index 93b85613..c9ac52d0 100644
--- a/crates/nova-typeck/src/check.rs
+++ b/crates/nova-typeck/src/check.rs
@@ -19,6 +19,8 @@ use crate::{
     ProbeResult,
 };
 
+#[cfg(test)]
+mod deprecated_tests;
 mod fixes;
 mod items;
 #[cfg(test)]
diff --git a/crates/nova-typeck/src/check/deprecated_tests.rs b/crates/nova-typeck/src/check/deprecated_tests.rs
new file mode 100644
index 00000000..bc61761d
--- /dev/null
+++ b/crates/nova-typeck/src/check/deprecated_tests.rs
@@ -0,0 +1,166 @@
+//! E0106, a use of a deprecated item outside its module (spec
+//! `docs/superpowers/specs/2026-12-01-phase-6-3-before-the-freeze-design.md`
+//! §3.1.5): each kind of use, one label at the use, none in the item's own
+//! module, at an import or for a call the compiler writes, one a span, and
+//! one inside a deprecated item.
+
+use super::*;
+use nova_diagnostics::{FileDb, FileId};
+use nova_lexer::lex;
+use nova_parser::parse;
+
+/// `main` and `old`, checked together with std, each under its own file:
+/// the E0106s, each as its words, then each label with the text it
+/// covers and its file's name, then its notes' and fixes' counts.
+fn warnings(main_src: &str, old_src: &str) -> Vec<String> {
+    let mut db = FileDb::new();
+    let ids = [db.add("main", main_src), db.add("old", old_src)];
+    let parse_one = |src: &str, id: FileId| {
+        let (tokens, lex_errors) = lex(src, id);
+        assert!(lex_errors.is_empty(), "lex errors: {lex_errors:?}");
+        let (ast, parse_errors) = parse(&tokens, id);
+        assert!(parse_errors.is_empty(), "parse errors: {parse_errors:?}");
+        ast.expect("an AST")
+    };
+    let (main, old) = (parse_one(main_src, ids[0]), parse_one(old_src, ids[1]));
+    let mut sources = [
+        nova_resolver::ModuleSource::new("main", &main),
+        nova_resolver::ModuleSource::new("old", &old),
+    ];
+    nova_resolver::name_imports(&mut sources);
+    let std_files: Vec<FileId> = nova_resolver::STD_MODULES
+        .iter()
+        .map(|_| FileId::DUMMY)
+        .collect();
+    let resolved = nova_resolver::resolve_program(&sources, &std_files, None);
+    assert!(
+        resolved.diagnostics.is_empty(),
+        "{:#?}",
+        resolved.diagnostics
+    );
+    let result = check(&resolved.file, &resolved.definitions);
+    let errors: Vec<&Diagnostic> = result
+        .diagnostics
+        .iter()
+        .filter(|d| d.severity == Severity::Error)
+        .collect();
+    assert!(errors.is_empty(), "{errors:#?}");
+    result
+        .diagnostics
+        .iter()
+        .filter(|d| d.code == "E0106")
+        .map(|d| {
+            assert_eq!(d.severity, Severity::Warning);
+            let labels: Vec<String> = d
+                .labels
+                .iter()
+                .map(|l| {
+                    let (name, src) = if l.span.file == ids[0] {
+                        ("main", main_src)
+                    } else {
+                        ("old", old_src)
+                    };
+                    let at = &src[l.span.start as usize..l.span.end as usize];
+                    format!("{}:{at}:{}", name, l.message)
+                })
+                .collect();
+            format!(
+                "{} {labels:?} {} {}",
+                d.message,
+                d.notes.len(),
+                d.fixes.len()
+            )
+        })
+        .collect()
+}
+
+/// `old`: a deprecated function, const, record, sum, trait, a trait's
+/// method, inherent methods and an associated function, each used inside
+/// `old` too, where nothing warns.
+const OLD: &str = "\
+@deprecated(\"use add\")\npub fn old_add(a: Int, b: Int) -> Int { a + b }\n\
+@deprecated(\"use LIMIT\")\npub const MAX: Int = 10\n\
+@deprecated(\"use Pair\")\npub record Point { pub x: Int, pub y: Int }\n\
+@deprecated(\"use Hue\")\npub type Shade = | Light | Dark(Int)\n\
+@deprecated(\"use Measure\")\npub trait Old { fn o(self) -> Int }\n\
+pub trait Shape {\n    @deprecated(\"use size\")\n    fn area(self) -> Int\n    fn size(self) -> Int\n    \
+@deprecated(\"use fresh\")\n    fn make() -> Self\n}\n\
+pub record Counter { pub n: Int }\n\
+impl Counter {\n    @deprecated(\"use bump\")\n    pub fn incr(self) -> Counter { Counter { n: self.n + 1 } }\n    \
+@deprecated(\"use zero\")\n    pub fn start() -> Counter { Counter { n: 0 } }\n}\n\
+impl Shape for Counter {\n    fn area(self) -> Int { self.n }\n    fn size(self) -> Int { self.n }\n    \
+fn make() -> Counter { Counter { n: 1 } }\n}\n\
+impl Old for Counter { fn o(self) -> Int { self.n } }\n\
+pub fn inside(p: Point, s: Shade) -> Int {\n    let c = Counter::start().incr()\n    \
+let _ = Counter::make()\n    let d = match s {\n        Light => 0\n        Dark(n) => n\n    }\n    \
+old_add(p.x, MAX) + c.area() + c.o() + d\n}\n";
+
+/// Each kind of use from another module: a function called and as a
+/// value, a const, a record in a signature, an annotation, a type
+/// argument and a literal, a sum's variants bare and qualified
+/// in an expression and a pattern, a trait as a bound, in a `where` clause
+/// and in an impl's header, an associated function and a trait's one by
+/// `Type::f`, and inherent and trait methods on a concrete type and
+/// through a bound; one E0106 each, one label at the use, no note or fix,
+/// and one for a provided trait method's parameter, which two item passes
+/// meet.
+#[test]
+fn each_kind_of_use_outside_the_module_warns_once_at_the_use() {
+    let main = "\
+import old::{old_add, MAX, Point, Shade, Light, Old, Shape, Counter}\n\
+record Mine { n: Int }\n\
+impl Old for Mine { fn o(self) -> Int { self.n } }\n\
+fn sig(p: Point) -> Int { p.x }\n\
+trait Tr { fn d(self, p: Point) -> Int { p.y } }\n\
+fn bound<T: Old>(x: T) -> Int { x.o() }\n\
+fn wh<T>(x: T) -> Int where T: Old { x.o() }\n\
+fn via<T: Shape>(x: T) -> Int { x.area() }\n\
+fn main() {\n    let f = old_add\n    let a = old_add(1, MAX)\n    let q: Option<Point> = None\n    \
+let p = Point { x: f(a, 1), y: 2 }\n    let s = Light\n    \
+let t = Shade::Dark(3)\n    let n = match t {\n        Light => 0\n        Shade::Dark(k) => k\n    }\n    \
+let c = Counter::start()\n    let m = Counter::make()\n    let total = c.incr().n + c.area() + m.n\n    \
+let _ = (q, s, n, total, sig(p), bound(Mine { n: 1 }), wh(c), via(c))\n}\n";
+    let got = warnings(main, OLD);
+    let want = [
+        "`Point` is deprecated: use Pair [\"main:Point:deprecated\"] 0 0",
+        "`Old` is deprecated: use Measure [\"main:Old:deprecated\"] 0 0",
+        "`Point` is deprecated: use Pair [\"main:Point:deprecated\"] 0 0",
+        "`Old` is deprecated: use Measure [\"main:Old:deprecated\"] 0 0",
+        "`Old` is deprecated: use Measure [\"main:Old:deprecated\"] 0 0",
+        "`Shape::area` is deprecated: use size [\"main:area:deprecated\"] 0 0",
+        "`old_add` is deprecated: use add [\"main:old_add:deprecated\"] 0 0",
+        "`old_add` is deprecated: use add [\"main:old_add:deprecated\"] 0 0",
+        "`MAX` is deprecated: use LIMIT [\"main:MAX:deprecated\"] 0 0",
+        "`Point` is deprecated: use Pair [\"main:Point:deprecated\"] 0 0",
+        "`Point` is deprecated: use Pair [\"main:Point:deprecated\"] 0 0",
+        "`Shade` is deprecated: use Hue [\"main:Light:deprecated\"] 0 0",
+        "`Shade` is deprecated: use Hue [\"main:Shade:deprecated\"] 0 0",
+        "`Shade` is deprecated: use Hue [\"main:Light:deprecated\"] 0 0",
+        "`Shade` is deprecated: use Hue [\"main:Shade:deprecated\"] 0 0",
+        "`Counter::start` is deprecated: use zero [\"main:start:deprecated\"] 0 0",
+        "`Shape::make` is deprecated: use fresh [\"main:make:deprecated\"] 0 0",
+        "`Counter::incr` is deprecated: use bump [\"main:incr:deprecated\"] 0 0",
+        "`Shape::area` is deprecated: use size [\"main:area:deprecated\"] 0 0",
+    ];
+    assert_eq!(got, want, "{got:#?}");
+}
+
+/// Not a use: an import alone, `old`'s own uses, a method of a deprecated
+/// trait that is not deprecated itself, and a type no name of the program
+/// writes; a use inside the program's own deprecated item still warns.
+#[test]
+fn an_import_a_modules_own_use_and_an_undeprecated_method_do_not_warn() {
+    let main = "\
+import old::{old_add, Point, Old, Counter, inside, Light}\n\
+@deprecated(\"use g\")\npub fn wrapper(c: Counter) -> Int { old_add(c.o(), inside(c.pt(), Light)) }\n\
+impl Counter { pub fn pt(self) -> Point { Point { x: self.n, y: 0 } } }\n\
+fn main() {\n    let c = Counter { n: 1 }\n    let _ = c.o()\n}\n";
+    let got = warnings(main, OLD);
+    let want = [
+        "`Point` is deprecated: use Pair [\"main:Point:deprecated\"] 0 0",
+        "`old_add` is deprecated: use add [\"main:old_add:deprecated\"] 0 0",
+        "`Shade` is deprecated: use Hue [\"main:Light:deprecated\"] 0 0",
+        "`Point` is deprecated: use Pair [\"main:Point:deprecated\"] 0 0",
+    ];
+    assert_eq!(got, want, "{got:#?}");
+}
diff --git a/crates/nova-typeck/src/check/items.rs b/crates/nova-typeck/src/check/items.rs
index 6b7959d4..f6daa206 100644
--- a/crates/nova-typeck/src/check/items.rs
+++ b/crates/nova-typeck/src/check/items.rs
@@ -1107,6 +1107,84 @@ mod tests {
         }
     }
 
+    /// std never warns of its own deprecated items (6.3, spec §3.1.5): with
+    /// a std whose `bytes` deprecates `bytes_from_ints`, which `io` and
+    /// `crypto` call, and whose `core` deprecates `Display::fmt`, which
+    /// std's bodies and every interpolation call, std alone gives no
+    /// diagnostic and stays shareable; a program's `bytes_from_ints(…)` and
+    /// `.fmt()` warn, its interpolation, a call the compiler writes, does
+    /// not; the shared check gives what the full check gives, std's
+    /// deprecations rebased.
+    #[test]
+    fn std_never_warns_of_its_own_deprecated_items() {
+        let texts: Vec<(&str, String)> = nova_resolver::STD_MODULES
+            .iter()
+            .map(|&(name, text)| {
+                let text = match name {
+                    "$std.bytes" => text.replacen(
+                        "pub fn bytes_from_ints(",
+                        "@deprecated(\"use from_ints\")\npub fn bytes_from_ints(",
+                        1,
+                    ),
+                    "$std.core" => text.replacen(
+                        "    fn fmt(self) -> String\n",
+                        "    @deprecated(\"use show\")\n    fn fmt(self) -> String\n",
+                        1,
+                    ),
+                    _ => text.to_string(),
+                };
+                (name, text)
+            })
+            .collect();
+        assert!(texts.iter().all(|(_, t)| !t.is_empty()));
+        let entries: Vec<(&str, &str)> = texts.iter().map(|(n, t)| (*n, t.as_str())).collect();
+        let ids: Vec<FileId> = entries.iter().map(|_| FileId::DUMMY).collect();
+        let parsed = || nova_resolver::parse_std_from(&entries, &ids);
+        let std = parsed();
+        let shared_std = SharedStd::new(CompileTarget::Native, parsed());
+        assert!(shared_std.shareable());
+        let alone = shared_std.alone();
+        let options = CheckOptions::default();
+        let items = SharedItems::new(&alone.file, &alone.definitions, &options);
+        assert!(items.shareable(), "std alone gave a diagnostic");
+        assert!(items.tables().deprecated.len() == 1);
+        assert!(items.tables().deprecated_trait_methods.len() == 1);
+        let program = "record R { n: Int }\nimpl Display for R {\n    \
+                       fn fmt(self) -> String { \"r\" }\n}\n\
+                       fn main() {\n    let b = bytes_from_ints([1])\n    let r = R { n: 1 }\n    \
+                       let shown = r.fmt()\n    println(\"${b.len()} ${r} ${shown}\")\n}\n";
+        let ast = parse(program);
+        let sources = [ModuleSource::new("main", &ast)];
+        let full = nova_resolver::resolve_program_with_std(CompileTarget::Native, &sources, &std);
+        let full_checked = check_program(&full.file, &full.definitions, &options);
+        let warned: Vec<(&str, &str)> = full_checked
+            .diagnostics
+            .iter()
+            .map(|d| {
+                let at = d.labels[0].span;
+                (
+                    d.message.as_str(),
+                    &program[at.start as usize..at.end as usize],
+                )
+            })
+            .collect();
+        assert_eq!(
+            warned,
+            [
+                (
+                    "`bytes_from_ints` is deprecated: use from_ints",
+                    "bytes_from_ints"
+                ),
+                ("`Display::fmt` is deprecated: use show", "fmt"),
+            ]
+        );
+        let shared =
+            nova_resolver::resolve_program_with_shared_std_for_check(&sources, &shared_std);
+        let shared_checked =
+            check_program_shared(&shared.file, &shared.definitions, &options, &items);
+        assert_eq!(shown(&full, &full_checked), shown(&shared, &shared_checked));
+    }
+
     /// The shared path gives a program what the full check gives it, with a
     /// std of one more module whose trait and impl a program's items pair
     /// with (E0074, E0105's kin and conformance), and std alone with an
diff --git a/selfhost/src/typeck_tests.nova b/selfhost/src/typeck_tests.nova
index 96afffc9..090e6060 100644
--- a/selfhost/src/typeck_tests.nova
+++ b/selfhost/src/typeck_tests.nova
@@ -407,3 +407,40 @@ fn std_bodies_see_stds_impls_alone() {
     let own = check_full_against_zz("impl Zr {\n    fn zm(self) -> String { 1 }\n}\nfn main() {}\n")
     assert(messages(own).starts_with("E0010 "), messages(own))
 }
+
+@test
+fn an_items_use_of_a_deprecated_item_warns_outside_its_module_once() {
+    // E0106 from the item passes: a provided method's parameter, which two
+    // passes meet, once; an impl's header; a bound; a signature's types;
+    // and none in the items' own module (6.3; S0's
+    // `each_kind_of_use_outside_the_module_warns_once_at_the_use`).
+    let c = check_sources(
+        [
+            (
+                "main",
+                "import old::{Point, Old}\nrecord Mine { n: Int }\nimpl Old for Mine { fn o(self) -> Int { self.n } }\nfn f<T: Old>(x: T, p: Point) -> Point { p }\ntrait Tr { fn d(self, p: Point) -> Int { p.x } }\nfn main() {}\n",
+            ),
+            (
+                "old",
+                "@deprecated(\"use Pair\")\npub record Point { pub x: Int }\n@deprecated(\"use Measure\")\npub trait Old { fn o(self) -> Int }\nfn g(p: Point) -> Point { p }\n",
+            ),
+        ],
+    )
+    let mut got: Vec<String> = Vec::new()
+    for d in c.diagnostics.iter() {
+        let l = d.labels.at(0)
+        got.push("${d.code} ${d.message} ${l.file}:${l.span.start}..${l.span.end} ${l.message}")
+    }
+    assert_eq(
+        lines(got.to_array()),
+        lines(
+            [
+                "E0106 `Point` is deprecated: use Pair main:168..173 deprecated",
+                "E0106 `Old` is deprecated: use Measure main:53..56 deprecated",
+                "E0106 `Old` is deprecated: use Measure main:107..110 deprecated",
+                "E0106 `Point` is deprecated: use Pair main:121..126 deprecated",
+                "E0106 `Point` is deprecated: use Pair main:131..136 deprecated",
+            ],
+        ),
+    )
+}
diff --git a/tests/runtime/deprecated/main.nova b/tests/runtime/deprecated/main.nova
new file mode 100644
index 00000000..57734c2c
--- /dev/null
+++ b/tests/runtime/deprecated/main.nova
@@ -0,0 +1,15 @@
+// Each deprecated item of `old` used once from another module: one E0106
+// a use, with the item's note, on every backend; the program runs (6.3).
+import old::{old_add, MAX, Point, Shade, Shape, Counter, inside, shade_name}
+
+fn main() {
+    println("${old_add(2, 3)}")
+    println("${MAX}")
+    let p = Point { x: 1, y: 2 }
+    println("${p.x + p.y}")
+    println(shade_name(Shade::Dark))
+    let c = Counter { n: 3 }
+    println("${c.area()}")
+    println("${c.incr().n}")
+    println("${inside()}")
+}
diff --git a/tests/runtime/deprecated/main.stdout b/tests/runtime/deprecated/main.stdout
new file mode 100644
index 00000000..c14ca8a4
--- /dev/null
+++ b/tests/runtime/deprecated/main.stdout
@@ -0,0 +1,7 @@
+5
+10
+3
+dark
+6
+4
+25
diff --git a/tests/runtime/deprecated/old.nova b/tests/runtime/deprecated/old.nova
new file mode 100644
index 00000000..8201f3b7
--- /dev/null
+++ b/tests/runtime/deprecated/old.nova
@@ -0,0 +1,58 @@
+// A module that deprecates a function, a const, a record, a sum, a trait's
+// method and an inherent method, and uses each itself: a use in an item's
+// own module never warns (6.3).
+
+@deprecated("use `add` instead")
+pub fn old_add(a: Int, b: Int) -> Int { a + b }
+
+pub fn add(a: Int, b: Int) -> Int { a + b }
+
+@deprecated("use `LIMIT` instead")
+pub const MAX: Int = 10
+
+pub const LIMIT: Int = 10
+
+@deprecated("use `Pair` instead")
+pub record Point { pub x: Int, pub y: Int }
+
+@deprecated("use `Hue` instead")
+pub type Shade = | Light | Dark
+
+pub trait Shape {
+    @deprecated("use `size` instead")
+    fn area(self) -> Int
+    fn size(self) -> Int
+}
+
+/// A shade's name.
+pub fn shade_name(s: Shade) -> String {
+    match s {
+        Light => "light"
+        Dark => "dark"
+    }
+}
+
+pub record Counter { pub n: Int }
+
+impl Counter {
+    @deprecated("use `bump` instead")
+    pub fn incr(self) -> Counter { Counter { n: self.n + 1 } }
+    pub fn bump(self) -> Counter { Counter { n: self.n + 1 } }
+}
+
+impl Shape for Counter {
+    fn area(self) -> Int { self.n * 2 }
+    fn size(self) -> Int { self.n * 2 }
+}
+
+/// Every deprecated item, used inside its own module.
+pub fn inside() -> Int {
+    let p = Point { x: old_add(1, MAX), y: 0 }
+    let s = Light
+    let k = match s {
+        Light => 1
+        Dark => 2
+    }
+    let c = Counter { n: p.x }.incr()
+    c.area() + k
+}
````

- [ ] **Step 3: The code.** The block below, as Step 2 wrote it, its
  context line Task 5's day: the first three lines of Step 2's last block
  again (`block`, the day, `git apply --check`), each a command of its
  own, then `git apply "$P/exec63/t6-code.patch"`. Expected: as in Step
  2, then nothing.

<!-- patch t6-code -->
````diff
diff --git a/crates/nova-resolver/src/lib.rs b/crates/nova-resolver/src/lib.rs
index f96169a1..cbb4d8bc 100644
--- a/crates/nova-resolver/src/lib.rs
+++ b/crates/nova-resolver/src/lib.rs
@@ -2085,7 +2085,14 @@ pub fn parse_std(
         .copied()
         .chain(extra_std.map(|(_, file_id)| file_id))
         .collect();
+    parse_std_from(&std_entries, &std_file_ids)
+}
 
+/// [`parse_std`] of the std modules `std_entries`, each a name and its
+/// text, under its id in `std_file_ids`: a std whose modules' texts a
+/// caller changed, as a test of what std's own code never does (6.3:
+/// std never warns of its own deprecated items).
+pub fn parse_std_from(std_entries: &[(&str, &str)], std_file_ids: &[FileId]) -> ParsedStd {
     // Compile each implicit std module (in `std_entries` order) so their
     // public types/traits/values get real DefIds and layouts (and are then
     // glob-imported into every other module below). Each ships with the
diff --git a/crates/nova-typeck/src/check.rs b/crates/nova-typeck/src/check.rs
index c9ac52d0..ca2cacdc 100644
--- a/crates/nova-typeck/src/check.rs
+++ b/crates/nova-typeck/src/check.rs
@@ -131,6 +131,15 @@ pub(crate) struct ImplSelf {
     trait_id: Option<DefId>,
 }
 
+/// A deprecated definition, as E0106 names it (6.3, spec §3.1.5): its
+/// name (`Type::name` for an inherent method, `Trait::name` for a trait's
+/// method) and its `@deprecated` note.
+#[derive(Debug, Clone)]
+pub(crate) struct Deprecation {
+    pub(crate) name: String,
+    pub(crate) note: String,
+}
+
 /// The AST location and flavor of a method to compile.
 #[derive(Debug, Clone, Copy)]
 pub(crate) struct MethodLoc {
@@ -274,6 +283,14 @@ struct Checker<'a> {
     /// been well typed, so E0103 is not reported there (the user's 5.0b
     /// ruling of 2026-10-27), by the split's span.
     quiet_splits: FxHashSet<Span>,
+    /// The deprecated definitions, by `DefId` (a function, const, record,
+    /// sum, trait, inherent method or associated function), and a trait's
+    /// deprecated methods, by the trait and the method's index in
+    /// `hir::TraitDef::methods`; and the spans E0106 was given at, one a
+    /// use, whichever pass meets it first (6.3, spec §3.1.5).
+    deprecated: FxHashMap<DefId, Deprecation>,
+    deprecated_trait_methods: FxHashMap<(DefId, u32), Deprecation>,
+    deprecated_warned: FxHashSet<Span>,
     /// Each impl's self type's span, whether its module is std's, and its
     /// methods' names' spans, by the index of `impls`: what the impl checks
     /// read, kept for the HIR dump and std's shared tables (5.3a).
@@ -975,6 +992,20 @@ impl<'a> Checker<'a> {
                 if !is_default {
                     self.note_params(params);
                 }
+                let attrs = match item {
+                    TraitItem::Required(sig) => &sig.attrs,
+                    TraitItem::Provided(f) => &f.attrs,
+                    TraitItem::AssocType { .. } => &[][..],
+                };
+                if let Some(note) = ast::deprecation(attrs) {
+                    self.deprecated_trait_methods.insert(
+                        (def_id, methods.len() as u32),
+                        Deprecation {
+                            name: format!("{}::{}", decl.name.value, name.value),
+                            note: note.to_string(),
+                        },
+                    );
+                }
                 methods.push(hir::TraitMethod {
                     name: name.value.clone(),
                     params: m_params,
@@ -4153,6 +4184,8 @@ impl<'a> Checker<'a> {
             },
             Some(Res::Variant(sum_id, vi)) => {
                 self.note_use(path.segments[0].span, Target::Variant(sum_id, vi as u32));
+                // A bare variant names its sum (6.3).
+                self.note_deprecated_use(Target::Def(sum_id), path.segments[0].span);
                 self.make_variant(fcx, sum_id, vi, Vec::new(), span)
             }
             Some(Res::Builtin(_)) => {
@@ -4207,6 +4240,7 @@ impl<'a> Checker<'a> {
                                 path.segments[0].span,
                                 Target::Variant(sum_id, vi as u32),
                             );
+                            self.note_deprecated_use(Target::Def(sum_id), path.segments[0].span);
                             let checked: Vec<hir::Expr> =
                                 args.iter().map(|a| self.check_expr(fcx, a)).collect();
                             return self.make_variant(fcx, sum_id, vi, checked, span);
@@ -8046,6 +8080,7 @@ impl<'a> Checker<'a> {
                 {
                     if self.variant_matches_scrutinee(fcx, sum_id, scrut_ty) {
                         self.note_use(name.span, Target::Variant(sum_id, vi as u32));
+                        self.note_deprecated_use(Target::Def(sum_id), name.span);
                         return self.variant_pattern(fcx, sum_id, vi, &[], scrut_ty, pattern.span);
                     }
                     // The name is a known constructor, but of a different type:
@@ -8077,6 +8112,7 @@ impl<'a> Checker<'a> {
                 {
                     if self.variant_matches_scrutinee(fcx, sum_id, scrut_ty) {
                         self.note_use(path.segments[0].span, Target::Variant(sum_id, vi as u32));
+                        self.note_deprecated_use(Target::Def(sum_id), path.segments[0].span);
                         return self.variant_pattern(fcx, sum_id, vi, &[], scrut_ty, pattern.span);
                     }
                 }
@@ -8207,6 +8243,9 @@ impl<'a> Checker<'a> {
                 }
                 if let Some(last) = path.segments.last() {
                     self.note_use(last.span, Target::Variant(sum_id, vi as u32));
+                    if path.segments.len() == 1 {
+                        self.note_deprecated_use(Target::Def(sum_id), last.span);
+                    }
                 }
                 self.variant_pattern(fcx, sum_id, vi, fields, scrut_ty, pattern.span)
             }
@@ -8311,8 +8350,53 @@ impl<'a> Checker<'a> {
         }
     }
 
+    /// A written name at `span` that resolved to `target`: the language
+    /// server's use, and E0106 when it names a deprecated definition
+    /// ([`Checker::note_deprecated_use`], 6.3).
     fn note_use(&mut self, span: Span, target: Target) {
         self.note(span, Role::Use, target);
+        self.note_deprecated_use(target, span);
+    }
+
+    /// E0106 at `span`, a use of `target` (6.3, spec §3.1.5): a definition
+    /// or a trait's method in the deprecated tables, used outside its own
+    /// module and outside std's, once a span. One label, at the use: a
+    /// label at the item would be in another package's or std's file,
+    /// which would keep the driver from hiding a registry dependency's
+    /// warning.
+    fn note_deprecated_use(&mut self, target: Target, span: Span) {
+        let (owner, found) = match target {
+            Target::Def(id) => (id, self.deprecated.get(&id)),
+            Target::TraitMethod(t, i) => (t, self.deprecated_trait_methods.get(&(t, i))),
+            _ => return,
+        };
+        let Some(found) = found.cloned() else {
+            return;
+        };
+        if self.defs.is_std_module(self.cur_module) {
+            return;
+        }
+        let item_index = match &self.defs.def(owner).kind {
+            DefKind::Fn { item_index }
+            | DefKind::Sum { item_index, .. }
+            | DefKind::Record { item_index }
+            | DefKind::Const { item_index }
+            | DefKind::Trait { item_index }
+            | DefKind::Method { item_index, .. } => *item_index,
+            DefKind::ExternFn { .. } | DefKind::AssocType { .. } => return,
+        };
+        if self.defs.module_of(item_index) == self.cur_module
+            || !self.deprecated_warned.insert(span)
+        {
+            return;
+        }
+        self.diagnostics.push(
+            Diagnostic::warning(
+                "E0106",
+                format!("`{}` is deprecated: {}", found.name, found.note),
+            )
+            .with_primary_label(span, "deprecated"),
+        );
     }
 
     fn note_decl(&mut self, span: Span, target: Target) {
@@ -14927,6 +15011,9 @@ mod tests {
             qualified_callee: None,
             pats: PatState::default(),
             quiet_splits: FxHashSet::default(),
+            deprecated: FxHashMap::default(),
+            deprecated_trait_methods: FxHashMap::default(),
+            deprecated_warned: FxHashSet::default(),
             impl_spans: Vec::new(),
             impl_in_std: Vec::new(),
             impl_method_spans: Vec::new(),
@@ -15012,6 +15099,9 @@ mod tests {
             qualified_callee: None,
             pats: PatState::default(),
             quiet_splits: FxHashSet::default(),
+            deprecated: FxHashMap::default(),
+            deprecated_trait_methods: FxHashMap::default(),
+            deprecated_warned: FxHashSet::default(),
             impl_spans: Vec::new(),
             impl_in_std: Vec::new(),
             impl_method_spans: Vec::new(),
diff --git a/crates/nova-typeck/src/check/items.rs b/crates/nova-typeck/src/check/items.rs
index f6daa206..93629a15 100644
--- a/crates/nova-typeck/src/check/items.rs
+++ b/crates/nova-typeck/src/check/items.rs
@@ -35,6 +35,12 @@ pub struct ItemTables {
     pub(crate) impl_spans: Vec<Span>,
     pub(crate) impl_in_std: Vec<bool>,
     pub(crate) impl_method_spans: Vec<Vec<Span>>,
+    /// The deprecated definitions and trait methods, and the spans E0106
+    /// was given at in the item passes, which the bodies do not warn at
+    /// again (6.3).
+    pub(crate) deprecated: FxHashMap<DefId, Deprecation>,
+    pub(crate) deprecated_trait_methods: FxHashMap<(DefId, u32), Deprecation>,
+    pub(crate) deprecated_warned: FxHashSet<Span>,
     /// The item diagnostics, in the order the passes emitted them.
     pub diagnostics: Vec<Diagnostic>,
     index: Option<Index>,
@@ -655,6 +661,7 @@ impl Rebase {
 /// check would have collected std's items, at the end of a pass's loop.
 #[derive(Clone, Copy)]
 pub(super) enum Splice {
+    Deprecations,
     Arities,
     Supertraits,
     Records,
@@ -707,6 +714,9 @@ impl<'a> Checker<'a> {
             qualified_callee: None,
             pats: PatState::default(),
             quiet_splits: FxHashSet::default(),
+            deprecated: FxHashMap::default(),
+            deprecated_trait_methods: FxHashMap::default(),
+            deprecated_warned: FxHashSet::default(),
             impl_spans: Vec::new(),
             impl_in_std: Vec::new(),
             impl_method_spans: Vec::new(),
@@ -720,6 +730,10 @@ impl<'a> Checker<'a> {
         // Before any collection pass: every later pass builds a generic scope, and
         // one containing `Self` would give the name two meanings at once.
         self.note_item_declarations();
+        // Before every pass that resolves a name: a signature, a bound or an
+        // impl's header may use a deprecated item (6.3).
+        self.collect_deprecations();
+        self.splice(Splice::Deprecations);
         self.reject_self_type_params();
         self.collect_type_arities();
         self.splice(Splice::Arities);
@@ -759,6 +773,62 @@ impl<'a> Checker<'a> {
         self.splice(Splice::Externs);
     }
 
+    /// The deprecated definitions among the program's own (6.3, spec
+    /// §3.1.5): each function, const, record, sum, trait and inherent
+    /// method or associated function whose attributes hold a note
+    /// (`nova_ast::deprecation`), under its E0106 name. A trait's methods
+    /// are `collect_traits`', which numbers them.
+    fn collect_deprecations(&mut self) {
+        let file: &'a ast::File = self.file;
+        for (i, def) in self
+            .defs
+            .defs()
+            .iter()
+            .enumerate()
+            .take(self.own_defs as usize)
+        {
+            let named = |name: &Spanned<String>, attrs: &'a [ast::Attribute]| {
+                ast::deprecation(attrs).map(|note| (name.value.clone(), note))
+            };
+            let item = match &def.kind {
+                DefKind::Fn { item_index }
+                | DefKind::Const { item_index }
+                | DefKind::Record { item_index }
+                | DefKind::Sum { item_index, .. }
+                | DefKind::Trait { item_index }
+                | DefKind::Method { item_index, .. } => file.items.get(*item_index),
+                DefKind::ExternFn { .. } | DefKind::AssocType { .. } => None,
+            };
+            let found = match (&def.kind, item.map(|i| &i.value)) {
+                (DefKind::Fn { .. }, Some(ast::Item::Function(f))) => named(&f.name, &f.attrs),
+                (DefKind::Const { .. }, Some(ast::Item::Const(c))) => named(&c.name, &c.attrs),
+                (DefKind::Record { .. }, Some(ast::Item::Record(r))) => named(&r.name, &r.attrs),
+                (DefKind::Sum { .. }, Some(ast::Item::Type(t))) => named(&t.name, &t.attrs),
+                (DefKind::Trait { .. }, Some(ast::Item::Trait(t))) => named(&t.name, &t.attrs),
+                (
+                    DefKind::Method {
+                        method_index,
+                        owner: MethodOwner::Impl,
+                        ..
+                    },
+                    Some(ast::Item::Impl(imp)),
+                ) if imp.trait_.is_none() => {
+                    let f = &imp.functions[*method_index];
+                    ast::deprecation(&f.attrs).map(|note| {
+                        let ty = ast::impl_type_name(&imp.ty.value);
+                        (format!("{ty}::{}", f.name.value), note)
+                    })
+                }
+                _ => None,
+            };
+            if let Some((name, note)) = found {
+                let note = note.to_string();
+                self.deprecated
+                    .insert(DefId(i as u32), Deprecation { name, note });
+            }
+        }
+    }
+
     /// The tables, taken out of the checker.
     fn into_tables(self) -> ItemTables {
         ItemTables {
@@ -778,6 +848,9 @@ impl<'a> Checker<'a> {
             impl_spans: self.impl_spans,
             impl_in_std: self.impl_in_std,
             impl_method_spans: self.impl_method_spans,
+            deprecated: self.deprecated,
+            deprecated_trait_methods: self.deprecated_trait_methods,
+            deprecated_warned: self.deprecated_warned,
             diagnostics: self.diagnostics,
             index: self.index,
             cur_module: self.cur_module,
@@ -804,6 +877,9 @@ impl<'a> Checker<'a> {
         self.impl_spans = tables.impl_spans;
         self.impl_in_std = tables.impl_in_std;
         self.impl_method_spans = tables.impl_method_spans;
+        self.deprecated = tables.deprecated;
+        self.deprecated_trait_methods = tables.deprecated_trait_methods;
+        self.deprecated_warned = tables.deprecated_warned;
         self.diagnostics = tables.diagnostics;
         self.index = tables.index;
         self.cur_module = tables.cur_module;
@@ -846,6 +922,12 @@ impl<'a> Checker<'a> {
         };
         let std = &shared.tables;
         match at {
+            Splice::Deprecations => {
+                for id in sorted(&std.deprecated) {
+                    self.deprecated
+                        .insert(r.id(id), std.deprecated[&id].clone());
+                }
+            }
             Splice::Arities => {
                 for id in sorted(&std.type_arity) {
                     self.type_arity.insert(r.id(id), std.type_arity[&id]);
@@ -894,6 +976,11 @@ impl<'a> Checker<'a> {
             Splice::Traits => {
                 self.traits
                     .extend(std.traits.iter().map(|t| r.trait_def(t)));
+                for key in sorted(&std.deprecated_trait_methods) {
+                    let d = std.deprecated_trait_methods[&key].clone();
+                    self.deprecated_trait_methods
+                        .insert((r.id(key.0), key.1), d);
+                }
             }
             Splice::TraitDefaults => self.splice_methods(MethodOwner::TraitDefault),
             Splice::Impls => {
diff --git a/nova-spec/12-TYPESYSTEM.md b/nova-spec/12-TYPESYSTEM.md
index 373fe0c4..f5f0dc26 100644
--- a/nova-spec/12-TYPESYSTEM.md
+++ b/nova-spec/12-TYPESYSTEM.md
@@ -315,6 +315,7 @@ types differ.
 | E0103 | This value is not used, or a line break ended a statement; a warning (added 2026-10-26, Phase 5.0a) |
 | E0104 | A pattern binds a name that starts with an upper-case letter, not a plain `let X` or `for X`; a warning (added 2026-10-28, Phase 5.0b) |
 | E0105 | One of std's inherent methods hides a program's trait method of the same name; a warning (added 2026-10-29, Phase 5.0c) |
+| E0106 | A use, outside its module, of an item marked `@deprecated`, the note in the message; a warning (added 2026-12-02, Phase 6.3) |
 | E0107 | `@deprecated` where it cannot go, twice, on an item that is not public, or without one non-empty string as its note (added 2026-12-02, Phase 6.3) |
 | L0001 | Any lexical error: an unexpected character, an unterminated string, interpolation or block comment, an invalid escape or numeric literal (row added 2026-10-31, Phase 5.1b; the code is older) |
 | P0001 | Any syntax error but P0002: expected one thing, found another; an unexpected end of file; chained comparisons (row added 2026-10-31, Phase 5.1b; the code is older) |
diff --git a/selfhost/src/typeck.nova b/selfhost/src/typeck.nova
index af3baa1b..09447b1d 100644
--- a/selfhost/src/typeck.nova
+++ b/selfhost/src/typeck.nova
@@ -48,6 +48,11 @@ pub record FnSig { pub generics: Int, pub bounds: Vec<Vec<Int>>, pub params: Vec
 /// Where a method's body is (`MethodLoc`).
 pub record MethodLoc { pub item_index: Int, pub method_index: Int, pub owner: MethodOwner }
 
+/// A deprecated definition, as E0106 names it (`Deprecation`, 6.3): its
+/// name (`Type::name` for an inherent method, `Trait::name` for a trait's
+/// method) and its note.
+pub record Deprecation { pub name: String, pub note: String }
+
 /// The `Self` of an impl block (`ImplSelf`); `trait_id` -1 for an inherent
 /// impl.
 pub record ImplSelf { pub ty: Ty, pub trait_id: Int }
@@ -113,6 +118,12 @@ pub record Checker {
     pub bodies: Bool,
     // The pattern being checked (`pats`, typeck_pattern.nova).
     pub pats: PatState,
+    // The deprecated definitions by id, a trait's deprecated methods by
+    // the trait's id and then the method's index, and where E0106 was
+    // given, each `(label, start, end)`, once a use (6.3).
+    pub deprecated: Map<Int, Deprecation>,
+    pub deprecated_trait_methods: Map<Int, Map<Int, Deprecation>>,
+    pub deprecated_warned: Vec<(String, Int, Int)>,
     // Rust's escape table for a witness's strings and characters, empty
     // until a witness or a range pattern's message needs it
     // (`escape_table`, typeck_pattern.nova).
@@ -255,6 +266,9 @@ fn new_checker(
         std_closures: n,
         bodies: false,
         pats: new_pat_state(),
+        deprecated: Map::new(),
+        deprecated_trait_methods: Map::new(),
+        deprecated_warned: Vec::new(),
         escapes: Vec::new(),
     }
 }
@@ -263,6 +277,9 @@ impl Checker {
     // Passes 2 to 5 (`collect_items`); pass 1 is the language server's
     // index alone.
     fn collect_items(mut self) {
+        // Before every pass that resolves a name (6.3).
+        self.collect_deprecations()
+        self.splice_deprecations()
         self.reject_self_type_params()
         self.collect_type_arities()
         self.splice_arities()
@@ -280,6 +297,129 @@ impl Checker {
         self.splice_externs()
     }
 
+    // The deprecated definitions among the program's own
+    // (`collect_deprecations`, 6.3): each function, const, record, sum,
+    // trait and inherent method or associated function with a note, under
+    // its E0106 name; a trait's methods are `collect_traits`'.
+    fn collect_deprecations(mut self) {
+        for i in 0..self.own_defs {
+            let item_index = match self.kind_of(i) {
+                DefKindFn(x) => x
+                DefKindConst(x) => x
+                DefKindRecord(x) => x
+                DefKindSum(x, _) => x
+                DefKindTrait(x) => x
+                DefKindMethod(x, _, _) => x
+                _ => continue
+            }
+            if item_index >= self.items.len() { continue }
+            let mut name = ""
+            let mut note: Option<String> = None
+            match self.items.at(item_index).value {
+                ItemFunction(f) => {
+                    name = f.name.value
+                    note = deprecation(f.attrs)
+                }
+                ItemConst(c) => {
+                    name = c.name.value
+                    note = deprecation(c.attrs)
+                }
+                ItemRecord(r) => {
+                    name = r.name.value
+                    note = deprecation(r.attrs)
+                }
+                ItemType(t) => {
+                    name = t.name.value
+                    note = deprecation(t.attrs)
+                }
+                ItemTrait(t) => {
+                    match self.kind_of(i) {
+                        DefKindTrait(_) => {
+                            name = t.name.value
+                            note = deprecation(t.attrs)
+                        }
+                        _ => ()
+                    }
+                }
+                ItemImpl(imp) => {
+                    match (self.kind_of(i), imp.trait_) {
+                        (DefKindMethod(_, mi, MethodOwnerImpl), None) => {
+                            let f = imp.functions.at(mi)
+                            name = "${impl_type_name(imp.ty.value)}::${f.name.value}"
+                            note = deprecation(f.attrs)
+                        }
+                        _ => ()
+                    }
+                }
+                _ => ()
+            }
+            match note {
+                Some(n) => {
+                    let _ = self.deprecated.insert(i, Deprecation { name: name, note: n })
+                }
+                None => ()
+            }
+        }
+    }
+
+    /// std's deprecated definitions, rebased (`Splice::Deprecations`).
+    fn splice_deprecations(mut self) {
+        let std = match self.std_tables() {
+            Some(t) => t
+            None => return
+        }
+        for id in 0..std.defs.defs.len() {
+            match std.deprecated.get(id) {
+                Some(d) => { let _ = self.deprecated.insert(id + self.rebase_def, d) }
+                None => ()
+            }
+        }
+    }
+
+    /// E0106 at `span` of the current file, a use of definition `owner`,
+    /// or of its trait's method `method` when `method >= 0`
+    /// (`note_deprecated_use`, 6.3): deprecated, used outside its own
+    /// module and outside std's, once a use; one label, at the use.
+    pub fn note_deprecated_use(mut self, owner: Int, method: Int, span: Span) {
+        if owner < 0 { return }
+        let found = if method < 0 {
+            self.deprecated.get(owner)
+        } else {
+            match self.deprecated_trait_methods.get(owner) {
+                Some(m) => m.get(method)
+                None => None
+            }
+        }
+        let d = match found {
+            Some(d) => d
+            None => return
+        }
+        if self.is_std_module(self.cur_module) { return }
+        let item_index = match self.kind_of(owner) {
+            DefKindFn(x) => x
+            DefKindConst(x) => x
+            DefKindRecord(x) => x
+            DefKindSum(x, _) => x
+            DefKindTrait(x) => x
+            DefKindMethod(x, _, _) => x
+            _ => return
+        }
+        if self.module_of(item_index) == self.cur_module { return }
+        for (f, s, e) in self.deprecated_warned.iter() {
+            if f == self.cur_file && s == span.start && e == span.end { return }
+        }
+        self.deprecated_warned.push((self.cur_file, span.start, span.end))
+        let mut w = Diagnostic::warning("E0106", "`${d.name}` is deprecated: ${d.note}")
+        w.add_primary(self.cur_file, span, "deprecated")
+        self.diagnostics.push(w)
+    }
+
+    /// A two-segment path's qualifier, `Point` in `Point::origin`, as a use
+    /// of the type it names (`note_qualifier`, 6.3).
+    pub fn note_qualifier(mut self, seg: Spanned<String>) {
+        self.note_deprecated_use(self.resolve_type_in(self.cur_module, seg.value), -1, seg.span)
+    }
+
     /// Whether the definition `id` is the program's own, which the passes
     /// collect (`own`).
     pub fn own(self, id: Int) -> Bool { id < self.own_defs }
@@ -632,6 +772,7 @@ impl Checker {
                 let name = if segs.is_empty() { "" } else { segs.last().value }
                 let id = self.resolve_trait_in(self.cur_module, name)
                 if id >= 0 {
+                    if !segs.is_empty() { self.note_deprecated_use(id, -1, segs.last().span) }
                     if !int_in(ids, id) { ids.push(id) }
                 } else if !self.missing_on_target(name, path.span) {
                     self.error("E0001", "cannot find trait `${name}`", path.span)
@@ -785,6 +926,10 @@ impl Checker {
                     assoc_types: assoc,
                 },
             )
+            match std.deprecated_trait_methods.get(t.def_id) {
+                Some(m) => { let _ = self.deprecated_trait_methods.insert(t.def_id + r, m) }
+                None => ()
+            }
         }
     }
 
diff --git a/selfhost/src/typeck_call.nova b/selfhost/src/typeck_call.nova
index 42e761f4..64c9cc68 100644
--- a/selfhost/src/typeck_call.nova
+++ b/selfhost/src/typeck_call.nova
@@ -57,9 +57,13 @@ impl Checker {
                                     DefKindExternFn(_, _) => true
                                     _ => false
                                 }
-                                if direct { return self.check_direct_call(fcx, def_id, args, span) }
+                                if direct {
+                                    self.note_deprecated_use(def_id, -1, segs.at(0).span)
+                                    return self.check_direct_call(fcx, def_id, args, span)
+                                }
                             }
                             Some(ResVariant(sum_id, vi)) => {
+                                self.note_deprecated_use(sum_id, -1, segs.at(0).span)
                                 let checked = self.check_args(fcx, args)
                                 return self.make_variant(fcx, sum_id, vi, checked, span)
                             }
@@ -94,7 +98,7 @@ impl Checker {
                             fcx,
                             k,
                             ty_name,
-                            name,
+                            segs.at(1),
                             callee.span,
                             args,
                             span,
@@ -106,6 +110,7 @@ impl Checker {
                     if def_id >= 0 {
                         let vi = self.variant_index(def_id, name)
                         if vi >= 0 {
+                            self.note_deprecated_use(def_id, -1, segs.at(0).span)
                             let checked = self.check_args(fcx, args)
                             return self.make_variant(fcx, def_id, vi, checked, span)
                         }
@@ -117,8 +122,8 @@ impl Checker {
                             match self.check_qualified_assoc_call(
                                 fcx,
                                 self_ty,
-                                ty_name,
-                                name,
+                                segs.at(0),
+                                segs.at(1),
                                 callee.span,
                                 args,
                                 span,
@@ -191,11 +196,12 @@ impl Checker {
         mut fcx: FnCtx,
         k: Int,
         ty_name: String,
-        name: String,
+        written: Spanned<String>,
         callee_span: Span,
         args: Vec<Spanned<Expr>>,
         span: Span,
     ) -> HirExpr {
+        let name = written.value
         let mut matches: Vec<(Int, Int)> = Vec::new()
         if k < fcx.param_bounds.len() {
             for tid in fcx.param_bounds.at(k).iter() {
@@ -206,6 +212,7 @@ impl Checker {
         let checked = self.check_args(fcx, args)
         if matches.len() == 1 {
             let (tid, idx) = matches.at(0)
+            self.note_deprecated_use(tid, idx, written.span)
             return self.emit_trait_call(
                 fcx,
                 tid,
@@ -254,17 +261,21 @@ impl Checker {
         mut self,
         mut fcx: FnCtx,
         self_ty: Ty,
-        ty_name: String,
-        name: String,
+        qualifier: Spanned<String>,
+        written: Spanned<String>,
         callee_span: Span,
         args: Vec<Spanned<Expr>>,
         span: Span,
     ) -> Option<HirExpr> {
+        let ty_name = qualifier.value
+        let name = written.value
         let inherent = match head(self_ty) {
             Some(h) => self.find_assoc_fns(h, name)
             None => Vec::new()
         }
         if inherent.len() == 1 {
+            self.note_qualifier(qualifier)
+            self.note_deprecated_use(inherent.at(0), -1, written.span)
             let checked = self.check_args(fcx, args)
             return Some(self.emit_assoc_call(fcx, inherent.at(0), checked, span))
         }
@@ -280,6 +291,8 @@ impl Checker {
         let matches = self.find_trait_assoc_fns(self_ty, name)
         if matches.len() == 1 {
             let (tid, idx) = matches.at(0)
+            self.note_qualifier(qualifier)
+            self.note_deprecated_use(tid, idx, written.span)
             let checked = self.check_args(fcx, args)
             return Some(
                 self.emit_trait_call(fcx, tid, idx, TraitCallSelfQualifier(self_ty), checked, span),
diff --git a/selfhost/src/typeck_expr.nova b/selfhost/src/typeck_expr.nova
index befffa98..6cded207 100644
--- a/selfhost/src/typeck_expr.nova
+++ b/selfhost/src/typeck_expr.nova
@@ -267,6 +267,7 @@ impl Checker {
             let v_name = segs.at(1).value
             let def_id = self.resolve_type_in(self.cur_module, ty_name)
             if def_id >= 0 {
+                self.note_deprecated_use(def_id, -1, segs.at(0).span)
                 let vi = self.variant_index(def_id, v_name)
                 if vi >= 0 { return self.make_variant(fcx, def_id, vi, Vec::new(), span) }
                 self.error("E0001", "no variant `${v_name}` on type `${ty_name}`", span)
@@ -295,6 +296,7 @@ impl Checker {
             Some(ResDef(def_id)) => {
                 match self.kind_of(def_id) {
                     DefKindFn(_) => {
+                        self.note_deprecated_use(def_id, -1, segs.at(0).span)
                         let sig = match self.sigs.at(def_id) {
                             Some(s) => s
                             None => return error_expr(span)
@@ -309,6 +311,7 @@ impl Checker {
                         self.make_fn_wrapper(fcx, def_id, type_args, param_types, ret, span)
                     }
                     DefKindConst(_) => {
+                        self.note_deprecated_use(def_id, -1, segs.at(0).span)
                         // A constant is a call of its function of no
                         // argument.
                         let ret = match self.sigs.at(def_id) {
@@ -327,7 +330,11 @@ impl Checker {
                     }
                 }
             }
-            Some(ResVariant(sum_id, vi)) => self.make_variant(fcx, sum_id, vi, Vec::new(), span)
+            Some(ResVariant(sum_id, vi)) => {
+                // A bare variant names its sum (6.3).
+                self.note_deprecated_use(sum_id, -1, segs.at(0).span)
+                self.make_variant(fcx, sum_id, vi, Vec::new(), span)
+            }
             Some(ResBuiltin(_)) => {
                 self.unsupported(span, "using builtins as values")
                 error_expr(span)
diff --git a/selfhost/src/typeck_method.nova b/selfhost/src/typeck_method.nova
index 7b56b096..4c3a9f38 100644
--- a/selfhost/src/typeck_method.nova
+++ b/selfhost/src/typeck_method.nova
@@ -83,6 +83,7 @@ impl Checker {
                 return error_expr(span)
             }
         }
+        self.note_deprecated_use(def_id, -1, path.segments.at(0).span)
         let mut type_args: Vec<Ty> = Vec::new()
         for _ in 0..rec.generics { type_args.push(fcx.icx.fresh()) }
         let record_ty = TyRecord(def_id, type_args)
@@ -516,17 +517,21 @@ impl Checker {
         }
         match self.resolve_method_on(recv_ty, fcx, method.value) {
             MethodResInherent(def_id) => {
+                self.note_deprecated_use(def_id, -1, method.span)
                 self.check_mutable_receiver(fcx, def_id, receiver_ast, span)
                 self.emit_inherent_call(fcx, def_id, receiver, args, span)
             }
-            MethodResTrait(trait_id, method_idx) => self.emit_trait_call(
-                fcx,
-                trait_id,
-                method_idx,
-                TraitCallSelfReceiver(receiver, receiver_ast),
-                args,
-                span,
-            )
+            MethodResTrait(trait_id, method_idx) => {
+                self.note_deprecated_use(trait_id, method_idx, method.span)
+                self.emit_trait_call(
+                    fcx,
+                    trait_id,
+                    method_idx,
+                    TraitCallSelfReceiver(receiver, receiver_ast),
+                    args,
+                    span,
+                )
+            }
             MethodResAmbiguous => {
                 self.error(
                     "E0015",
diff --git a/selfhost/src/typeck_pattern.nova b/selfhost/src/typeck_pattern.nova
index 7d65d782..28ee5677 100644
--- a/selfhost/src/typeck_pattern.nova
+++ b/selfhost/src/typeck_pattern.nova
@@ -333,6 +333,8 @@ impl Checker {
                 match self.resolve_value_in(self.cur_module, name.value) {
                     Some(ResVariant(sum_id, vi)) => {
                         if self.variant_matches_scrutinee(fcx, sum_id, scrut_ty) {
+                            // A bare variant names its sum (6.3).
+                            self.note_deprecated_use(sum_id, -1, name.span)
                             return self.variant_pattern(
                                 fcx,
                                 sum_id,
@@ -413,6 +415,7 @@ impl Checker {
         match self.resolve_value_in(self.cur_module, name) {
             Some(ResVariant(sum_id, vi)) => {
                 if self.variant_matches_scrutinee(fcx, sum_id, scrut_ty) {
+                    self.note_deprecated_use(sum_id, -1, path.segments.at(0).span)
                     return self.variant_pattern(fcx, sum_id, vi, Vec::new(), scrut_ty, span)
                 }
             }
@@ -437,6 +440,7 @@ impl Checker {
         if sum_id >= 0 {
             let vi = self.variant_index(sum_id, v_name)
             if vi >= 0 && self.variant_matches_scrutinee(fcx, sum_id, scrut_ty) {
+                self.note_deprecated_use(sum_id, -1, first.span)
                 return self.variant_pattern(fcx, sum_id, vi, Vec::new(), scrut_ty, span)
             }
         }
@@ -505,6 +509,8 @@ impl Checker {
             self.error("E0010", "this variant does not belong to the matched type", span)
             return PatWildcard
         }
+        // Bare, the variant names its sum; qualified, its first segment.
+        self.note_deprecated_use(sum_id, -1, segs.at(0).span)
         self.variant_pattern(fcx, sum_id, vi, fields, scrut_ty, span)
     }
 
diff --git a/selfhost/src/typeck_traits.nova b/selfhost/src/typeck_traits.nova
index 6fe30d8c..8c9031f0 100644
--- a/selfhost/src/typeck_traits.nova
+++ b/selfhost/src/typeck_traits.nova
@@ -167,6 +167,25 @@ impl Checker {
                         None => ()
                     }
                 }
+                let attrs = match item {
+                    TraitItemRequired(sig) => sig.attrs
+                    TraitItemProvided(f) => f.attrs
+                    TraitItemAssocType(_, _, _) => Vec::new()
+                }
+                match deprecation(attrs) {
+                    Some(note) => {
+                        let mut of_trait = match self.deprecated_trait_methods.get(def_id) {
+                            Some(m) => m
+                            None => Map::new()
+                        }
+                        let _ = of_trait.insert(
+                            methods.len(),
+                            Deprecation { name: "${decl.name.value}::${name.value}", note: note },
+                        )
+                        let _ = self.deprecated_trait_methods.insert(def_id, of_trait)
+                    }
+                    None => ()
+                }
                 methods.push(
                     TraitMethod {
                         name: name.value,
@@ -323,6 +342,7 @@ impl Checker {
                     let name = if segs.is_empty() { "" } else { segs.last().value }
                     let id = self.resolve_trait_in(self.cur_module, name)
                     if id >= 0 {
+                        if !segs.is_empty() { self.note_deprecated_use(id, -1, segs.last().span) }
                         trait_id = id
                     } else {
                         if !self.missing_on_target(name, tr.span) {
diff --git a/selfhost/src/typeck_ty.nova b/selfhost/src/typeck_ty.nova
index e26c6cab..6f4c4190 100644
--- a/selfhost/src/typeck_ty.nova
+++ b/selfhost/src/typeck_ty.nova
@@ -158,6 +158,7 @@ impl Checker {
         }
         let def_id = self.resolve_type_in(self.cur_module, name)
         if def_id >= 0 {
+            self.note_deprecated_use(def_id, -1, segs.at(0).span)
             let is_record = match self.kind_of(def_id) {
                 DefKindRecord(_) => true
                 _ => false
@@ -271,6 +272,7 @@ impl Checker {
         let name = if segs.is_empty() { "" } else { segs.last().value }
         let id = self.resolve_trait_in(self.cur_module, name)
         if id >= 0 {
+            if !segs.is_empty() { self.note_deprecated_use(id, -1, segs.last().span) }
             if !int_in(slot, id) { slot.push(id) }
         } else if !self.missing_on_target(name, b.span) {
             self.error("E0001", "cannot find trait `${name}`", b.span)
diff --git a/selfhost/src/typeck_view.nova b/selfhost/src/typeck_view.nova
index ec58c442..399181ef 100644
--- a/selfhost/src/typeck_view.nova
+++ b/selfhost/src/typeck_view.nova
@@ -103,7 +103,11 @@ impl Checker {
             )
             ViewNodeExpr(e) => {
                 match text_child(e) {
-                    Some((_, content)) => return self.view_text(fcx, ui, content, e.span)
+                    Some((word, content)) => {
+                        // The written `text` is a use of std's (6.3).
+                        self.note_deprecated_use(ui.text, -1, word.span)
+                        return self.view_text(fcx, ui, content, e.span)
+                    }
                     None => ()
                 }
                 let x = self.check_expr(fcx, e)
@@ -195,6 +199,7 @@ impl Checker {
             }
             Some(_) => return self.not_builder(name)
         }
+        self.note_deprecated_use(def_id, -1, name.span)
         let sig = match self.sigs.at(def_id) {
             Some(s) => s
             None => return None
````

- [ ] **Step 4: Run.** The build, `S` in three runs (prefix `s6`) and `SH >
  "$P/exec63/sh-6.txt" 2>&1` with its build, with this step's labels; then
  `deprecated_build_release` with `clang-18` required, `cleantmp` and the
  disk check first, each a command of its own: `cleantmp; dfchk "Task 6
  Step 4, before the clang run"`, then `NOVA_REQUIRE_CLANG=1
  NOVA_CLANG=clang-18 S --test run_tests -- deprecated_build_release`.
  Expected: `1326 1 8` (133 s), `2 0 0`,
  `1571 0 1` (216 s): `2899 1 9 116`; `SH` 73 passed, 3 ignored, in about
  193 s (192.97 s); the replay's lowest reading 7,031 MiB, after the third
  run; `deprecated_build_release` `1 passed`. Then `cleantmp`.
- [ ] **Step 5: The checks,** as Task 1, Step 5. Expected: each clean.
- [ ] **Step 6: The day,** as Task 5, Step 6, with `e0106`; then `bash
  "$P/exec63/redate.sh" --check e0107 "<Task 5's commit's day>" | tail -1`.
  Expected: `redate: the E0106 row (nova-spec/12-TYPESYSTEM.md): DAY` and
  `redate: ok`, twice; then `redate: ok` (Task 5's row as Task 5 dated it).
- [ ] **Step 7: Commit.** `git add -A`; `git status --short` lists 16 `A`
  and 17 `M`; `git commit -F "$P/exec63/msg-63-t6.txt"`; the day checked
  against the commit's as in Task 5, Step 7, with `e0106`. `git diff --stat a1c0c265 HEAD -- . ':(exclude)docs/superpowers'` prints nothing, or the two rows' lines if a day is
  not 2026-12-02.

### Task 7: `@deprecated`: the language server and `nova doc`

**Files:** modify `crates/nova-lsp/src/convert.rs`, `code_action.rs` and
`hover.rs`; `crates/nova-doc/src/model.rs`, `outline.rs` and `render.rs`;
`crates/nova-cli/tests/lsp.rs`.

- [ ] **Step 1: The message.**

```sh
cat > "$P/exec63/msg-63-t7.txt" <<'EOF'
@deprecated: the language server and nova doc

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

- [ ] **Step 2: The tests, and their failure.** `patch_block t7-tests`
  (the block below), then, each a command of its own:

  ```sh
  dfchk "Task 7 Step 2, before the build"
  cargo build --locked --workspace
  cargo test --locked --workspace --no-run
  cleantmp; dfchk "Task 7 Step 2, before the runs"
  S --lib -- deprecated e0106 > "$P/exec63/t7-lib.txt" 2>&1; echo "exit $?"
  grep '^test result' "$P/exec63/t7-lib.txt" | awk '{p += $4; f += $6; i += $8; n += 1} END {print p, f, i, n}'; grep '^test .* FAILED$' "$P/exec63/t7-lib.txt"
  S --test lsp -- e0106 > "$P/exec63/t7-lsp.txt" 2>&1; echo "exit $?"
  grep '^test .* FAILED$' "$P/exec63/t7-lsp.txt"
  ```

  Expected: each build `Finished` (the tests compile: no new API); `exit
  101`, `6 3 0 22`: `outline::tests::a_deprecated_items_line_is_marked_and_its_page_shows_the_note`,
  `code_action::tests::an_e0106_is_tagged_deprecated_in_both_conversions`
  and `hover::tests::a_deprecated_items_hover_shows_its_note` FAILED, the
  six of Tasks 5 and 6 passing; then `exit 101` and
  `an_e0106_is_tagged_and_its_hover_shows_the_note` FAILED.

<!-- patch t7-tests -->
````diff
diff --git a/crates/nova-cli/tests/lsp.rs b/crates/nova-cli/tests/lsp.rs
index 46bf4a9a..0a02dbd2 100644
--- a/crates/nova-cli/tests/lsp.rs
+++ b/crates/nova-cli/tests/lsp.rs
@@ -278,6 +278,42 @@ fn a_secondary_label_becomes_related_information() {
     );
 }
 
+/// A two-file program's E0106 is published tagged `DEPRECATED`, and hover
+/// on the use shows the declaration, then the note (6.3).
+#[test]
+fn an_e0106_is_tagged_and_its_hover_shows_the_note() {
+    let dir = std::env::temp_dir().join("nova-deprecated-test-lsp");
+    let _ = std::fs::remove_dir_all(&dir);
+    std::fs::create_dir_all(&dir).unwrap();
+    let text = "import old::{old_add}\n\nfn main() {\n    println(\"${old_add(1, 2)}\")\n}\n";
+    std::fs::write(dir.join("main.nova"), text).unwrap();
+    std::fs::write(
+        dir.join("old.nova"),
+        "/// Adds.\n@deprecated(\"use `add` instead\")\npub fn old_add(a: Int, b: Int) -> Int { a + b }\n",
+    )
+    .unwrap();
+    let uri = file_uri(&dir.join("main.nova"));
+    let mut client = Client::start(&dir, false);
+    open(&mut client, &uri, text);
+    let params = client.diagnostics(&uri, nonempty);
+    assert_eq!(codes(&params), ["E0106"], "{params}");
+    let d = &params["diagnostics"][0];
+    assert_eq!(d["tags"], json!([2]), "{params}");
+    assert_eq!(d["severity"], 2, "{params}");
+    let at = text.find("old_add(1").unwrap();
+    let line = text[..at].matches('\n').count();
+    let character = at - text[..at].rfind('\n').map_or(0, |i| i + 1);
+    let hover = client.request(
+        "textDocument/hover",
+        json!({ "textDocument": { "uri": uri }, "position": { "line": line, "character": character } }),
+    );
+    assert_eq!(
+        hover["result"]["contents"]["value"],
+        "```nova\npub fn old_add(a: Int, b: Int) -> Int\n```\n\n**Deprecated:** use `add` instead\n\nAdds.",
+        "{hover}"
+    );
+}
+
 #[test]
 fn a_diagnostic_with_no_place_goes_on_the_entrys_first_line() {
     // MIR's E0601 has no label (spec §6.3's fallback). A project's entry is a
diff --git a/crates/nova-doc/src/outline.rs b/crates/nova-doc/src/outline.rs
index 3db52712..882ebbd4 100644
--- a/crates/nova-doc/src/outline.rs
+++ b/crates/nova-doc/src/outline.rs
@@ -346,6 +346,60 @@ mod tests {
         assert!(!html.contains("[Int]"), "a binding in a page: {html}");
     }
 
+    /// A library deprecating a function, a record, an inherent method and
+    /// a provided trait method, with a note to escape (6.3).
+    const DEPRECATING: &str = "/// Adds.\n@deprecated(\"use `add` <now> & \\\"then\\\"\")\npub fn old_add(a: Int, b: Int) -> Int { a + b }\n\n\
+         pub fn add(a: Int, b: Int) -> Int { a + b }\n\n\
+         @deprecated(\"use Pair\")\npub record Point { pub x: Int }\n\n\
+         pub record Counter { pub n: Int }\n\n\
+         impl Counter {\n    pub fn bump(self) -> Counter { self }\n    \
+         @deprecated(\"use bump\")\n    pub fn incr(self) -> Counter { self }\n}\n\n\
+         pub trait Shape {\n    fn size(self) -> Int\n    \
+         @deprecated(\"use size\")\n    fn area(self) -> Int { 0 }\n}\n\n\
+         impl Shape for Counter {\n    fn size(self) -> Int { self.n }\n}\n";
+
+    /// A deprecated item's or member's line starts `@deprecated `, the note
+    /// left out, so a reworded note leaves the outline as it was; the page
+    /// shows "Deprecated: NOTE" after the signature, before the docs, the
+    /// note escaped (6.3).
+    #[test]
+    fn a_deprecated_items_line_is_marked_and_its_page_shows_the_note() {
+        let dir = fresh("deprecated");
+        let site = site_of(&dir, DEPRECATING);
+        let outline = page(&site.outline(), "shapes").to_string();
+        assert_eq!(
+            outline,
+            "pub record Counter\n  pub n: Int\n  impl Counter\n    \
+             pub fn bump(self) -> Counter\n    @deprecated pub fn incr(self) -> Counter\n  \
+             impl Shape for Counter\n    fn size(self) -> Int\n\
+             @deprecated pub record Point\n  pub x: Int\n\
+             pub trait Shape\n  @deprecated fn area(self) -> Int { ... }\n  \
+             fn size(self) -> Int\n  impl Shape for Counter\n\
+             pub fn add(a: Int, b: Int) -> Int\n\
+             @deprecated pub fn old_add(a: Int, b: Int) -> Int\n"
+        );
+        let reworded = DEPRECATING.replace("use bump", "call bump");
+        assert_eq!(page(&outline_of(&dir, &reworded), "shapes"), outline);
+        let html: String = crate::render::pages(&site)
+            .into_iter()
+            .filter(|(path, _)| path.starts_with("shapes/"))
+            .map(|(_, html)| html)
+            .collect();
+        let note =
+            "<p class=\"note\">Deprecated: use `add` &lt;now&gt; &amp; &quot;then&quot;</p>\n";
+        let at = html.find(note).unwrap_or_else(|| panic!("no note: {html}"));
+        let signature = html.find("old_add</span>").expect("the signature");
+        let docs = html.find("Adds.").expect("the docs");
+        assert!(signature < at && at < docs, "{html}");
+        for n in ["use Pair", "use bump", "use size"] {
+            assert!(
+                html.contains(&format!("Deprecated: {n}</p>")),
+                "{n}: {html}"
+            );
+        }
+        assert_eq!(html.matches("Deprecated: ").count(), 4, "{html}");
+    }
+
     #[test]
     fn a_doc_change_leaves_the_outline_and_a_type_change_does_not() {
         let dir = fresh("changes");
diff --git a/crates/nova-lsp/src/code_action.rs b/crates/nova-lsp/src/code_action.rs
index 096e2622..c02dcad6 100644
--- a/crates/nova-lsp/src/code_action.rs
+++ b/crates/nova-lsp/src/code_action.rs
@@ -153,3 +153,46 @@ fn capitalised(title: &str) -> String {
         None => String::new(),
     }
 }
+
+#[cfg(test)]
+mod tests {
+    use super::*;
+
+    /// An E0106, as both conversions give it, the code actions' and the
+    /// published diagnostics', carries the `DEPRECATED` tag, through one
+    /// `convert::tags`; another warning carries none (6.3).
+    #[test]
+    fn an_e0106_is_tagged_deprecated_in_both_conversions() {
+        let dir = std::env::temp_dir().join("nova-deprecated-test-tags");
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
+        let uri_of = |p: &std::path::Path| format!("file://{}", p.display());
+        let locator = Locator::new(a, &uri_of);
+        let deprecated = Some(vec![lsp::DiagnosticTag::DEPRECATED]);
+        let tags: Vec<_> = a
+            .diagnostics
+            .iter()
+            .map(|d| lsp_diagnostic(&locator, d).expect("placed").tags)
+            .collect();
+        assert_eq!(tags, [deprecated.clone(), None]);
+        let published = convert::diagnostics_for(a, answer.file, answer.file, None, &uri_of);
+        let tags: Vec<_> = published.iter().map(|d| d.tags.clone()).collect();
+        assert_eq!(tags, [deprecated, None]);
+    }
+}
diff --git a/crates/nova-lsp/src/hover.rs b/crates/nova-lsp/src/hover.rs
index 226dd61c..33692d70 100644
--- a/crates/nova-lsp/src/hover.rs
+++ b/crates/nova-lsp/src/hover.rs
@@ -205,6 +205,49 @@ fn docs_above(text: &str, at: usize) -> String {
 mod tests {
     use super::*;
 
+    /// A deprecated function's, inherent method's and trait method's hover
+    /// shows `**Deprecated:** NOTE` after the declaration, before the docs;
+    /// another's none (6.3).
+    #[test]
+    fn a_deprecated_items_hover_shows_its_note() {
+        let text = "/// Adds.\n@deprecated(\"use `add`\")\npub fn old_add(a: Int, b: Int) -> Int { a + b }\n\n\
+                    pub fn add(a: Int, b: Int) -> Int { a + b }\n\npub record C { n: Int }\n\n\
+                    impl C {\n    @deprecated(\"use bump\")\n    pub fn incr(self) -> C { C { n: self.n + 1 } }\n}\n\n\
+                    pub trait Shape {\n    type Item\n    @deprecated(\"use size\")\n    fn area(self) -> Int\n}\n\n\
+                    impl Shape for C {\n    type Item = Int\n    fn area(self) -> Int { self.n }\n}\n\n\
+                    fn main() {\n    let c = C { n: 1 }\n    println(\"${old_add(1, add(2, 3))} ${c.incr().area()}\")\n}\n";
+        let path = std::env::temp_dir()
+            .join("nova-deprecated-test-hover")
+            .join("main.nova");
+        let overlay = crate::workspace::Overlay::default().with(&path, text.to_string());
+        let options = crate::analysis::options(None, true);
+        let answer = crate::analysis::answering(&path, &overlay, &options).expect("an answer");
+        let shown = |what: &str| {
+            let at = text.rfind(what).expect("the use") as u32;
+            let lsp::HoverContents::Markup(found) = hover(&answer, at).expect("a hover").contents
+            else {
+                panic!("not Markdown");
+            };
+            found.value
+        };
+        assert_eq!(
+            shown("old_add(1"),
+            "```nova\npub fn old_add(a: Int, b: Int) -> Int\n```\n\n**Deprecated:** use `add`\n\nAdds."
+        );
+        assert_eq!(
+            shown("incr()"),
+            "```nova\npub fn incr(self) -> C\n```\n\n**Deprecated:** use bump"
+        );
+        assert_eq!(
+            shown("area()"),
+            "```nova\nfn area(self) -> Int\n```\n\n**Deprecated:** use size"
+        );
+        assert_eq!(
+            shown("add(2"),
+            "```nova\npub fn add(a: Int, b: Int) -> Int\n```"
+        );
+    }
+
     #[test]
     fn docs_above_skip_attributes_and_stop_at_code() {
         let text = "fn a() {}\n/// One.\n///\n/// Two.\n@test\nfn b() {}\n";
````

- [ ] **Step 3: The code.** `patch_block t7-code` (the block below).

<!-- patch t7-code -->
````diff
diff --git a/crates/nova-doc/src/model.rs b/crates/nova-doc/src/model.rs
index ec462165..d381245a 100644
--- a/crates/nova-doc/src/model.rs
+++ b/crates/nova-doc/src/model.rs
@@ -5,8 +5,8 @@ use std::collections::{HashMap, HashSet};
 use std::path::Path;
 
 use nova_ast::item::{
-    ConstDecl, ExternItem, ImplBlock, Record, TraitDecl, TraitItem, TypeDecl, TypeDef, Visibility,
-    WhereBound,
+    Attribute, ConstDecl, ExternItem, ImplBlock, Record, TraitDecl, TraitItem, TypeDecl, TypeDef,
+    Visibility, WhereBound,
 };
 use nova_ast::{Item as Ast, Type};
 use nova_diagnostics::{Diagnostic, FileDb, FileId, Severity, Span, Spanned};
@@ -128,6 +128,9 @@ pub(crate) struct Item {
     pub hidden_fields: bool,
     /// A record's or sum type's impls; a trait's, by their headers.
     pub impls: Vec<Impl>,
+    /// Its `@deprecated` note (6.3): the page shows it, the outline marks
+    /// the line.
+    pub deprecated: Option<String>,
 }
 
 #[derive(Debug, Clone, Copy, PartialEq, Eq)]
@@ -170,6 +173,8 @@ pub(crate) struct Member {
     /// Whether it is a trait's method with a default body, which only the
     /// outline reads (6.3): its line ends ` { ... }`.
     pub provided: bool,
+    /// Its `@deprecated` note (6.3), as an item's.
+    pub deprecated: Option<String>,
 }
 
 /// An impl: its header, its docs and its documented methods (spec §5.2).
@@ -746,6 +751,7 @@ impl<'a> Ctx<'a> {
                         &page,
                         &f.name,
                         &f.docs,
+                        &f.attrs,
                         f.return_ty.as_ref(),
                         &f.where_clause,
                     ))
@@ -758,6 +764,7 @@ impl<'a> Ctx<'a> {
                             &page,
                             &sig.name,
                             &sig.docs,
+                            &sig.attrs,
                             sig.return_ty.as_ref(),
                             &sig.where_clause,
                         ));
@@ -797,12 +804,14 @@ impl<'a> Ctx<'a> {
         })
     }
 
+    #[allow(clippy::too_many_arguments)]
     fn function(
         &self,
         ft: &FileText,
         page: &str,
         name: &Spanned<String>,
         docs: &[Spanned<String>],
+        attrs: &[Attribute],
         ret: Option<&Spanned<Type>>,
         wheres: &[WhereBound],
     ) -> Item {
@@ -817,6 +826,7 @@ impl<'a> Ctx<'a> {
             members: Vec::new(),
             hidden_fields: false,
             impls: Vec::new(),
+            deprecated: note(attrs),
         }
     }
 
@@ -841,6 +851,7 @@ impl<'a> Ctx<'a> {
                 signature: self.sig(ft, page, start, f.ty.span.end as usize, Some(f.name.span)),
                 docs: docs_of(&f.docs, 4),
                 provided: false,
+                deprecated: None,
             });
         }
         Item {
@@ -852,6 +863,7 @@ impl<'a> Ctx<'a> {
             members,
             hidden_fields: hidden,
             impls: Vec::new(),
+            deprecated: note(&r.attrs),
         }
     }
 
@@ -884,6 +896,7 @@ impl<'a> Ctx<'a> {
                         ),
                         docs: docs_of(&v.docs, 4),
                         provided: false,
+                        deprecated: None,
                     }
                 })
                 .collect(),
@@ -898,6 +911,7 @@ impl<'a> Ctx<'a> {
             members,
             hidden_fields: false,
             impls: Vec::new(),
+            deprecated: note(&t.attrs),
         }
     }
 
@@ -921,6 +935,7 @@ impl<'a> Ctx<'a> {
                         signature: self.sig(ft, page, start, end, Some(name.span)),
                         docs: docs_of(docs, 4),
                         provided: false,
+                        deprecated: None,
                     });
                 }
                 TraitItem::Required(s) => methods.push(self.method(
@@ -929,6 +944,7 @@ impl<'a> Ctx<'a> {
                     &format!("{anchor}.method"),
                     &s.name,
                     &s.docs,
+                    &s.attrs,
                     s.return_ty.as_ref(),
                     &s.where_clause,
                 )),
@@ -940,6 +956,7 @@ impl<'a> Ctx<'a> {
                         &format!("{anchor}.method"),
                         &f.name,
                         &f.docs,
+                        &f.attrs,
                         f.return_ty.as_ref(),
                         &f.where_clause,
                     )
@@ -956,6 +973,7 @@ impl<'a> Ctx<'a> {
             members: types,
             hidden_fields: false,
             impls: Vec::new(),
+            deprecated: note(&t.attrs),
         }
     }
 
@@ -968,6 +986,7 @@ impl<'a> Ctx<'a> {
         prefix: &str,
         name: &Spanned<String>,
         docs: &[Spanned<String>],
+        attrs: &[Attribute],
         ret: Option<&Spanned<Type>>,
         wheres: &[WhereBound],
     ) -> Member {
@@ -980,6 +999,7 @@ impl<'a> Ctx<'a> {
             signature: self.sig(ft, page, start, end, Some(name.span)),
             docs: docs_of(docs, 4),
             provided: false,
+            deprecated: note(attrs),
         }
     }
 
@@ -1000,10 +1020,17 @@ impl<'a> Ctx<'a> {
             members: Vec::new(),
             hidden_fields: false,
             impls: Vec::new(),
+            deprecated: note(&c.attrs),
         }
     }
 }
 
+/// An item's or a member's `@deprecated` note, by `nova_ast::deprecation`
+/// (6.3).
+fn note(attrs: &[Attribute]) -> Option<String> {
+    nova_ast::deprecation(attrs).map(str::to_string)
+}
+
 impl<'a> Ctx<'a> {
     /// Each impl in `pending`, where spec §5.2 puts it.
     fn place(
@@ -1086,6 +1113,7 @@ impl<'a> Ctx<'a> {
                         &prefix,
                         &f.name,
                         &f.docs,
+                        &f.attrs,
                         f.return_ty.as_ref(),
                         &f.where_clause,
                     );
@@ -1115,6 +1143,7 @@ impl<'a> Ctx<'a> {
                         ),
                         docs: docs_of(&b.docs, 4),
                         provided: false,
+                        deprecated: None,
                     });
                 }
                 for f in &block.functions {
@@ -1124,6 +1153,7 @@ impl<'a> Ctx<'a> {
                         &format!("{prefix}.method"),
                         &f.name,
                         &f.docs,
+                        &f.attrs,
                         f.return_ty.as_ref(),
                         &f.where_clause,
                     ));
@@ -1319,9 +1349,11 @@ pub(crate) fn sample_site() -> Site {
                 .to_string(),
             docs: docs("Across \"x\"."),
             provided: false,
+            deprecated: None,
         }],
         hidden_fields: true,
         impls: Vec::new(),
+        deprecated: None,
     };
     let module = |name: &str, qual: &str, page: &str, root: bool, items: Vec<Item>| Module {
         name: name.to_string(),
diff --git a/crates/nova-doc/src/outline.rs b/crates/nova-doc/src/outline.rs
index 882ebbd4..6efa62fa 100644
--- a/crates/nova-doc/src/outline.rs
+++ b/crates/nova-doc/src/outline.rs
@@ -69,7 +69,11 @@ fn module(m: &Module) -> String {
     let mut items: Vec<&Item> = m.items.iter().collect();
     items.sort_by(|a, b| (&a.name, a.kind.word()).cmp(&(&b.name, b.kind.word())));
     for item in items {
-        line(&mut out, 0, &plain(&item.signature));
+        line(
+            &mut out,
+            0,
+            &marked(item.deprecated.is_some(), plain(&item.signature)),
+        );
         // Fields and variants in their order; a trait's associated types,
         // then its methods, each sorted.
         let of = |kind: MemberKind| item.members.iter().filter(move |m| m.kind == kind);
@@ -90,8 +94,20 @@ fn module(m: &Module) -> String {
     out
 }
 
+/// `line` starting `@deprecated ` for a deprecated item or member, its
+/// note left out: a reworded note is docs, which the outline leaves out
+/// (6.3).
+fn marked(deprecated: bool, line: String) -> String {
+    if deprecated {
+        format!("@deprecated {line}")
+    } else {
+        line
+    }
+}
+
 /// `members`' signatures, sorted by name, then signature; a provided
-/// method's ends ` { ... }`, read as Nova with its body left out (6.3).
+/// method's ends ` { ... }`, read as Nova with its body left out, and a
+/// deprecated one's starts `@deprecated ` (6.3).
 fn sorted<'m>(members: impl Iterator<Item = &'m Member>) -> Vec<String> {
     let mut named: Vec<(&str, String)> = members
         .map(|m| {
@@ -101,7 +117,7 @@ fn sorted<'m>(members: impl Iterator<Item = &'m Member>) -> Vec<String> {
             } else {
                 signature
             };
-            (m.name.as_str(), line)
+            (m.name.as_str(), marked(m.deprecated.is_some(), line))
         })
         .collect();
     named.sort();
diff --git a/crates/nova-doc/src/render.rs b/crates/nova-doc/src/render.rs
index dbef946a..373ee6c4 100644
--- a/crates/nova-doc/src/render.rs
+++ b/crates/nova-doc/src/render.rs
@@ -213,6 +213,7 @@ fn item_html(out: &mut String, item: &Item) {
         n = escape(&item.name),
         s = item.signature
     ));
+    deprecation(out, item.deprecated.as_deref());
     docs(out, &item.docs);
     for kind in [
         MemberKind::Field,
@@ -246,10 +247,22 @@ fn member_html(out: &mut String, m: &Member) {
         "<div class=\"member\" id=\"{}\">\n<pre class=\"signature\"><code>{}</code></pre>\n",
         m.anchor, m.signature
     ));
+    deprecation(out, m.deprecated.as_deref());
     docs(out, &m.docs);
     out.push_str("</div>\n");
 }
 
+/// A deprecated item's or member's note, escaped, after its signature and
+/// before its docs (6.3).
+fn deprecation(out: &mut String, note: Option<&str>) {
+    if let Some(note) = note {
+        out.push_str(&format!(
+            "<p class=\"note\">Deprecated: {}</p>\n",
+            escape(note)
+        ));
+    }
+}
+
 fn impl_html(out: &mut String, i: &Impl) {
     out.push_str(&format!(
         "<div class=\"impl\">\n<pre class=\"signature\"><code>{}</code></pre>\n",
diff --git a/crates/nova-lsp/src/code_action.rs b/crates/nova-lsp/src/code_action.rs
index c02dcad6..351e204d 100644
--- a/crates/nova-lsp/src/code_action.rs
+++ b/crates/nova-lsp/src/code_action.rs
@@ -120,6 +120,7 @@ fn lsp_diagnostic(locator: &Locator, d: &Diagnostic) -> Option<lsp::Diagnostic>
         code: Some(lsp::NumberOrString::String(d.code.clone())),
         source: Some("nova".to_string()),
         message: convert::message(d, None),
+        tags: convert::tags(d),
         ..Default::default()
     })
 }
diff --git a/crates/nova-lsp/src/convert.rs b/crates/nova-lsp/src/convert.rs
index 785398b1..c130ab1f 100644
--- a/crates/nova-lsp/src/convert.rs
+++ b/crates/nova-lsp/src/convert.rs
@@ -92,6 +92,7 @@ pub fn diagnostics_for(
             source: Some("nova".to_string()),
             message: message(d, shown.suffix.as_deref()),
             related_information: (!related.is_empty()).then_some(related),
+            tags: tags(d),
             ..Default::default()
         });
     }
@@ -197,6 +198,12 @@ fn span_range(
     range(index, span.start, span.end)
 }
 
+/// `d`'s tags: `DEPRECATED` on an E0106, so an editor strikes the use
+/// through (6.3); none on any other.
+pub(crate) fn tags(d: &Diagnostic) -> Option<Vec<lsp::DiagnosticTag>> {
+    (d.code == "E0106").then(|| vec![lsp::DiagnosticTag::DEPRECATED])
+}
+
 pub(crate) fn severity(s: Severity) -> lsp::DiagnosticSeverity {
     match s {
         Severity::Error => lsp::DiagnosticSeverity::ERROR,
diff --git a/crates/nova-lsp/src/hover.rs b/crates/nova-lsp/src/hover.rs
index 33692d70..6d80408a 100644
--- a/crates/nova-lsp/src/hover.rs
+++ b/crates/nova-lsp/src/hover.rs
@@ -19,6 +19,10 @@ pub fn hover(answer: &Answer, offset: u32) -> Option<lsp::Hover> {
         .as_ref()?
         .at(a.definitions.as_ref()?, answer.file, offset)?;
     let mut value = format!("```nova\n{}\n```", declaration(a, &o.target)?);
+    if let Some(note) = deprecation_of(a, &o.target) {
+        value.push_str("\n\n**Deprecated:** ");
+        value.push_str(&note);
+    }
     let docs = docs_of(a, &o.target);
     if !docs.is_empty() {
         value.push_str("\n\n");
@@ -35,6 +39,69 @@ pub fn hover(answer: &Answer, offset: u32) -> Option<lsp::Hover> {
     })
 }
 
+/// `target`'s `@deprecated` note (6.3), from the merged AST the analysis
+/// keeps: a definition's item by its `item_index`, a method by its
+/// `method_index` into its impl's functions or its trait's items, as the
+/// resolver numbers them, and a trait's method by the trait's methods, as
+/// the checker numbers them (its associated types left out).
+fn deprecation_of(a: &Analysis, target: &Target) -> Option<String> {
+    use nova_ast::item::TraitItem;
+    use nova_ast::Item;
+    let file = a.file.as_ref()?;
+    let defs = a.definitions.as_ref()?;
+    let item = |i: usize| file.items.get(i).map(|it| &it.value);
+    let attrs = match target {
+        Target::Def(id) => match (&defs.def(*id).kind, item(def_item(defs, *id)?)?) {
+            (DefKind::Fn { .. }, Item::Function(f)) => &f.attrs,
+            (DefKind::Const { .. }, Item::Const(c)) => &c.attrs,
+            (DefKind::Record { .. }, Item::Record(r)) => &r.attrs,
+            (DefKind::Sum { .. }, Item::Type(t)) => &t.attrs,
+            (DefKind::Trait { .. }, Item::Trait(t)) => &t.attrs,
+            (DefKind::Method { method_index, .. }, Item::Impl(i)) => {
+                &i.functions.get(*method_index)?.attrs
+            }
+            (DefKind::Method { method_index, .. }, Item::Trait(t)) => {
+                match t.items.get(*method_index)? {
+                    TraitItem::Provided(f) => &f.attrs,
+                    _ => return None,
+                }
+            }
+            _ => return None,
+        },
+        Target::TraitMethod(t, i) => {
+            let Item::Trait(decl) = item(def_item(defs, *t)?)? else {
+                return None;
+            };
+            let method = decl
+                .items
+                .iter()
+                .filter(|m| !matches!(m, TraitItem::AssocType { .. }))
+                .nth(*i as usize)?;
+            match method {
+                TraitItem::Required(sig) => &sig.attrs,
+                TraitItem::Provided(f) => &f.attrs,
+                TraitItem::AssocType { .. } => return None,
+            }
+        }
+        _ => return None,
+    };
+    nova_ast::deprecation(attrs).map(str::to_string)
+}
+
+/// The merged AST's index of definition `id`'s item: a method's is its
+/// impl's or its trait's.
+fn def_item(defs: &nova_resolver::Definitions, id: nova_resolver::DefId) -> Option<usize> {
+    match &defs.def(id).kind {
+        DefKind::Fn { item_index }
+        | DefKind::Const { item_index }
+        | DefKind::Record { item_index }
+        | DefKind::Sum { item_index, .. }
+        | DefKind::Trait { item_index }
+        | DefKind::Method { item_index, .. } => Some(*item_index),
+        DefKind::ExternFn { .. } | DefKind::AssocType { .. } => None,
+    }
+}
+
 /// The one line hover shows for `target` (spec §5.1's table).
 pub fn declaration(a: &Analysis, target: &Target) -> Option<String> {
     let index = a.index.as_ref()?;
````

- [ ] **Step 4: Run.** The build, `S` in three runs (prefix `s7`) and `SH >
  "$P/exec63/sh-7.txt" 2>&1` with its build, with this step's labels.
  Expected: `1329 1 8` (131 s), `2 0 0`, `1572 0 1` (210 s): `2903 1 9
  116`; `SH` 73 passed, 3 ignored, in about 192 s (191.96 s); the replay's
  lowest reading 6,992 MiB, after the third run, which began at 9,399.
  Then `cleantmp`.
- [ ] **Step 5: The checks,** as Task 1, Step 5. Expected: each clean.
- [ ] **Step 6: Commit.** `git add -A`; `git status --short` lists 7 `M`;
  `git commit -F "$P/exec63/msg-63-t7.txt"`. `git diff --stat 8b700551 HEAD -- . ':(exclude)docs/superpowers'` prints nothing, or Tasks 5 and 6's rows' lines.

### Task 8: docs: the stability promise names `@deprecated` and E0106

**Files:** modify `docs/stability.md` (the deprecation bullet, §3.1.10,
D14: approving the spec approved its words).

- [ ] **Step 1: The message, and the check.** `stab63.py` builds the page
  as it must be, `74da3684`'s with the bullet replaced by the spec's
  fenced text, and compares it line by line with the working tree's.

```sh
cat > "$P/exec63/msg-63-t8.txt" <<'EOF'
docs: the stability promise names @deprecated and E0106

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

```sh
cat > "$P/exec63/stab63.py" <<'NOVA_63_EOF'
#!/usr/bin/env python3
"""stab63.py: Task 8's check, run from the repository's root. The spec's
§3.1.10 gives docs/stability.md's deprecation bullet in full (D14:
approving the spec approved the words). The check builds the page it
must be, 74da3684's docs/stability.md with its bullet "- a std item is
marked `@deprecated` ..." (up to the next bullet) replaced by the spec's
fenced text, and compares the working tree's page with it, line by line.
Prints `stability: ok`, or `stability: FAILED` with the first line that
differs; exit 0 or 1."""
import subprocess
import sys

SPEC = "docs/superpowers/specs/2026-12-01-phase-6-3-before-the-freeze-design.md"
PAGE = "docs/stability.md"


def show(path):
    return subprocess.run(["git", "show", f"74da3684:{path}"], capture_output=True, text=True,
                          encoding="utf-8", check=True).stdout.split("\n")


spec = show(SPEC)
at = spec.index("#### 3.1.10 `docs/stability.md`'s bullet (D14)")
FENCE = "`" * 3  # a fence, not written out: this script is copied out of a fenced block
start = spec.index(FENCE + "markdown", at) + 1
bullet = spec[start:spec.index(FENCE, start)]
base = show(PAGE)
first = next(i for i, l in enumerate(base) if l.startswith("- a std item is marked `@deprecated`"))
end = next(i for i in range(first + 1, len(base)) if base[i].startswith("- "))
want = base[:first] + bullet + base[end:]
have = open(PAGE, encoding="utf-8").read().split("\n")
if have == want:
    print(f"stability: ok ({len(bullet)} lines of the spec's bullet at :{first + 1}-{first + len(bullet)}, "
          f"{len(have)} lines)")
    sys.exit(0)
n = next((i for i, (a, b) in enumerate(zip(have, want)) if a != b), min(len(have), len(want)))
print(f"stability: FAILED at {PAGE}:{n + 1}: the page differs from 74da3684's with the spec's bullet")
sys.exit(1)
NOVA_63_EOF
```

- [ ] **Step 2: The check fails.** `python3 -I "$P/exec63/stab63.py"; echo
  "exit $?"`. Expected: `stability: FAILED at docs/stability.md:154: the
  page differs from 74da3684's with the spec's bullet` and `exit 1`.
- [ ] **Step 3: The bullet.** `patch_block t8-code` (the block below).

<!-- patch t8-code -->
````diff
diff --git a/docs/stability.md b/docs/stability.md
index e3f9f0a8..0813051d 100644
--- a/docs/stability.md
+++ b/docs/stability.md
@@ -151,10 +151,11 @@ is built with it.
 
 A public item, command, flag or `nova.toml` key that is to go is first
 deprecated:
-- a std item is marked `@deprecated` (which arrives before `1.0.0`) with
-  a note saying what to use instead; each use outside its own module
-  warns, on every target, and std's documentation and the language
-  server show it; a deprecated command, flag or key warns when used;
+- a std item is marked `@deprecated("...")` with a note saying what to
+  use instead; each use outside its own module gives the warning E0106,
+  which quotes the note, on every target, and std's documentation and
+  the language server show it; a deprecated command, flag or key warns
+  when used;
 - the CHANGELOG lists each deprecation under "Deprecated", and each
   removal under "Removed";
 - at least two minor releases carry the warning before the release that
````

- [ ] **Step 4: The check passes.** As Step 2. Expected: `stability: ok (5
  lines of the spec's bullet at :154-158, 214 lines)` and `exit 0`. No
  build or test reads the page (decision 32): the suite does not run.
- [ ] **Step 5: Commit.** `git add -A`; `git status --short` lists one `M`;
  `git commit -F "$P/exec63/msg-63-t8.txt"`. `git diff --stat dd324bdc
  HEAD -- . ':(exclude)docs/superpowers'` prints nothing, or the two
  rows' lines (Tasks 5 and 6).

### Task 9: docs: ADR 0065, before the freeze, and the notes for 6.3

**Files:** create `docs/adr/0065-before-the-freeze.md`; modify
`CHANGELOG.md` (`[Unreleased]`: `### Added`'s three bullets, `###
Changed`'s one, `### Fixed`'s three), `docs/phase-6-plan.md` (the 6.3
note), `nova-spec/00-MASTER-SPEC.md`, `11-PARSER.md`, `12-TYPESYSTEM.md`
and `14-CODEGEN.md`, and ADRs 0008, 0056, 0058, 0061 and 0064 (their
dated notes); as §8 lists the records, with rulings (a) and (b).

- [ ] **Step 1: The message and the records' scripts.**

```sh
cat > "$P/exec63/msg-63-t9.txt" <<'EOF'
docs: ADR 0065, before the freeze, and the notes for 6.3

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  `cites65.py`, ADR 0065's citations, each `path:line` with the words its
  lines must hold:

```sh
cat > "$P/exec63/cites65.py" <<'NOVA_63_EOF'
#!/usr/bin/env python3
"""cites65.py: the citation check of ADR 0065 (Task 9), run from the
repository's root (as 6.2's cites64.py).

Usage: python3 -I cites65.py [ADR]

Every backticked `path:line` (or `:line`, `:a-b`) in ADR 0065, in order,
is a row of ROWS: (the citation's text, the file it names, words that
must occur in the cited lines). Each row's file must exist in the working
tree (Task 9's, with the records), the lines must exist, the
first and last cited lines must not be blank, and every word must occur
within the cited lines. A citation in the ADR not in ROWS, or out of
order, fails. Prints each row and a last line `cites: ok N` or
`cites: FAILED`.
"""
import re
import sys

ADR = "docs/adr/0065-before-the-freeze.md"
PLAN = "docs/phase-6-plan.md"
A61 = "docs/adr/0061-phase-5-boundary.md"
ITEM = "crates/nova-ast/src/item.rs"
GR = "crates/nova-parser/src/grammar.rs"
NPI = "selfhost/src/parse_item.nova"
RES = "crates/nova-resolver/src/lib.rs"
NRES = "selfhost/src/resolver.nova"
CHECK = "crates/nova-typeck/src/check.rs"
ITEMS = "crates/nova-typeck/src/check/items.rs"
NTY = "selfhost/src/typeck.nova"
MODEL = "crates/nova-doc/src/model.rs"
NMETH = "selfhost/src/typeck_method.nova"
NFIX = "selfhost/src/fixes.nova"
CL = "crates/nova-codegen-cranelift/src/lib.rs"
WASM = "crates/nova-codegen-wasm/src/lib.rs"
JIT = "crates/nova-runtime/src/jit.rs"
RUN = "crates/nova-cli/tests/run_tests.rs"
A25 = "docs/adr/0025-phase-2-boundary.md"
FILTER_N = "if !self.visible_impl(k) { continue }"

# Backticked text that has a colon and a number but cites no file.
NOT_CITES = {"`<std/ui.ssr>:306`"}

ROWS = [
    ("`docs/phase-6-plan.md:115-120`", PLAN, ["**P9, before the freeze:**", "an `@deprecated`", "issue #3, E0902 on `sqrt`)", "stay post-1.0."]),
    ("`:529-548`", PLAN, ["### 6.3 — Before the freeze: `@deprecated`, the two kept bugs and issue #3", "in S0 and N", "with differential cases", "which libm symbols the JIT lacks."]),
    ("`:391-393`", A61, ["**S0's bugs, kept:** std's bodies see a program's impls", "float `%` type-checks and", "fails in `build --release`"]),
    ("`crates/nova-ast/src/item.rs:10-30`", ITEM, ["pub struct Attribute {", "pub args: Vec<AttrArg>,", "pub enum AttrArg {", "Ident(Spanned<String>),", "Str(Spanned<String>),", "escapes read, spanned over its"]),
    ("`:41-49`", ITEM, ["/// The note of the first `@deprecated` in `attrs` whose one argument is", "the type checker, `nova doc` and the language server", "pub fn deprecation(attrs: &[Attribute]) -> Option<&str> {"]),
    ("`:51-65`", ITEM, ["/// How E0106 and E0107 name an inherent impl's self type", "`[T]` for an array", "`Self` for a type no impl can name.", "pub fn impl_type_name(ty: &Type) -> String {"]),
    ("`selfhost/src/ast.nova:202-218`", "selfhost/src/ast.nova", ["pub record Attribute { pub name: Spanned<String>, pub args: Vec<AttrArg>, pub span: Span }", "pub type AttrArg = | AttrIdent(Spanned<String>) | AttrStr(Spanned<String>)", "pub fn deprecation(attrs: Vec<Attribute>) -> Option<String> {"]),
    ("`crates/nova-parser/src/grammar.rs:690-801`", GR, ["fn parse_attributes(&mut self) -> Vec<Attribute> {", 'self.parse_ident("attribute name")', 'self.expect(&Token::RParen, "attribute arguments");', "fn parse_attr_arg(&mut self) -> AttrArgParse {", "Token::RawStr(text) => {", "Token::StrStart => {", "ATTR_STRING_INTERPOLATES", '"identifier or string (in attribute arguments)"']),
    ("`selfhost/src/parse_item.nova:62-156`", NPI, ["pub fn parse_attributes(mut self) -> Vec<Attribute> {", 'self.parse_ident("attribute name")', 'self.expect(RParen, "attribute arguments")', "pub fn parse_attr_arg(mut self) -> AttrArgParse {", "RawStr(text) => {", "ATTR_STRING_INTERPOLATES", '"identifier or string (in attribute arguments)"']),
    ("`grammar.rs:1232`", GR, ["let (docs, attrs) = self.parse_item_prefix();"]),
    ("`:1337`", GR, ["let (docs, attrs) = self.parse_item_prefix();"]),
    ("`parse_item.nova:578`", NPI, ["let (docs, attrs) = self.parse_item_prefix()"]),
    ("`:679`", NPI, ["let (docs, attrs) = self.parse_item_prefix()"]),
    ("`grammar.rs:566-577`", GR, ["/// P0001 at the first `@` of `attrs`, which are before an associated", "an attribute is never dropped silently (ADR 0008)", "fn attrs_on_assoc_type(&mut self, attrs: &[Attribute]) {", "message: ATTR_ON_ASSOC_TYPE.into(),"]),
    ("`crates/nova-fmt/src/print/item.rs:72-95`", "crates/nova-fmt/src/print/item.rs", ["/// Attributes, one per line: an identifier argument by its name, a", "string as its source text, escapes and a raw string as written", "AttrArg::Str(text) => self.src.slice(text.span),"]),
    ("`crates/nova-resolver/src/lib.rs:3354`", RES, ['const KNOWN_ATTRIBUTES: &[&str] = &["test", "deprecated"];']),
    ("`selfhost/src/resolver.nova:1269`", NRES, ['const KNOWN_ATTRIBUTES: [String] = ["test", "deprecated"]']),
    ("`crates/nova-resolver/src/lib.rs:3554`", RES, ["fn validate_trait_members(t: &nova_ast::TraitDecl, diagnostics: &mut Vec<Diagnostic>) {"]),
    ("`:3574`", RES, ["fn validate_impl_members(i: &nova_ast::ImplBlock, diagnostics: &mut Vec<Diagnostic>) {"]),
    ("`:3475-3537`", RES, ["fn deprecated_misuse(attr: &Attribute, marked: &Marked, earlier: bool) -> Option<Diagnostic> {", '"E0107"', "cannot be applied to {kind}", '"cannot be deprecated"', "deprecate the trait's method instead", "is marked `@deprecated` twice", '"a second `@deprecated`"', "needs a public item, and {whom} is not `pub`", '"not public"', "needs a note saying what to use instead", '"no note"', "takes one argument, a string", '"not a string"', '"a second argument"', "note is empty", '"say what to use instead"']),
    ("`selfhost/src/resolver.nova:1342`", NRES, ["fn deprecated_misuse("]),
    ("`crates/nova-resolver/src/lib.rs:3539-3548`", RES, ["/// Whether std's `String.trim` trims `c`", "fn trimmed_by_nova(c: char) -> bool {", "0x20 | 0x09 | 0x0A | 0x0D | 0xA0 | 0x2002 | 0x2003 | 0x3000"]),
    ("`crates/nova-typeck/src/check/items.rs:38-43`", ITEMS, ["/// The deprecated definitions and trait methods", "pub(crate) deprecated: FxHashMap<DefId, Deprecation>,", "pub(crate) deprecated_trait_methods: FxHashMap<(DefId, u32), Deprecation>,", "pub(crate) deprecated_warned: FxHashSet<Span>,"]),
    ("`crates/nova-typeck/src/check.rs:138-141`", CHECK, ["pub(crate) struct Deprecation {", "pub(crate) name: String,", "pub(crate) note: String,"]),
    ("`check.rs:8367-8400`", CHECK, ["fn note_deprecated_use(&mut self, target: Target, span: Span) {", "if self.defs.is_std_module(self.cur_module) {", "if self.defs.module_of(item_index) == self.cur_module", "!self.deprecated_warned.insert(span)", '"E0106",', "is deprecated: {}", '.with_primary_label(span, "deprecated"),']),
    ("`selfhost/src/typeck.nova:383-415`", NTY, ["pub fn note_deprecated_use(mut self, owner: Int, method: Int, span: Span) {", "if self.is_std_module(self.cur_module) { return }", "if self.module_of(item_index) == self.cur_module { return }", 'Diagnostic::warning("E0106", "`${d.name}` is deprecated: ${d.note}")', 'w.add_primary(self.cur_file, span, "deprecated")']),
    ("`check.rs:8356-8358`", CHECK, ["fn note_use(&mut self, span: Span, target: Target) {", "self.note_deprecated_use(target, span);"]),
    ("`crates/nova-lsp/src/convert.rs:201-205`", "crates/nova-lsp/src/convert.rs", ["/// `d`'s tags: `DEPRECATED` on an E0106", 'pub(crate) fn tags(d: &Diagnostic) -> Option<Vec<lsp::DiagnosticTag>> {', '(d.code == "E0106").then(|| vec![lsp::DiagnosticTag::DEPRECATED])']),
    ("`crates/nova-lsp/src/hover.rs:22-25`", "crates/nova-lsp/src/hover.rs", ["if let Some(note) = deprecation_of(a, &o.target) {", 'value.push_str("\\n\\n**Deprecated:** ");', "value.push_str(&note);"]),
    ("`crates/nova-doc/src/model.rs:131-133`", MODEL, ["/// Its `@deprecated` note (6.3): the page shows it, the outline marks", "pub deprecated: Option<String>,"]),
    ("`:176-177`", MODEL, ["/// Its `@deprecated` note (6.3), as an item's.", "pub deprecated: Option<String>,"]),
    ("`crates/nova-doc/src/render.rs:255-263`", "crates/nova-doc/src/render.rs", ["/// A deprecated item's or member's note, escaped, after its signature and", "fn deprecation(out: &mut String, note: Option<&str>) {", '"<p class=\\"note\\">Deprecated: {}</p>\\n",', "escape(note)"]),
    ("`crates/nova-doc/src/outline.rs:97-106`", "crates/nova-doc/src/outline.rs", ["/// `line` starting `@deprecated ` for a deprecated item or member, its", "note left out: a reworded note is docs, which the outline leaves out", "fn marked(deprecated: bool, line: String) -> String {", 'format!("@deprecated {line}")']),
    ("`docs/stability.md:154-158`", "docs/stability.md", ["- a std item is marked `@deprecated(\"...\")` with a note saying what to", "gives the warning E0106,", "which quotes the note, on every target, and std's documentation and", "the language server show it; a deprecated command, flag or key warns", "when used;"]),
    ("`crates/nova-doc/src/model.rs:175`", MODEL, ["pub provided: bool,"]),
    ("`:190-193`", MODEL, ["pub bindings: Vec<Member>,", "pub trait_methods: Vec<Member>,"]),
    ("`crates/nova-typeck/src/check.rs:6471-6485`", CHECK, ["/// The impls a lookup made while checking a body of module `from` may", "see: every impl, but std's own while a std module's body is checked,", "fn visible_impls(&self, from: ModuleId) -> impl Iterator<Item = &hir::ImplInfo> + '_ {", "let in_std = self.defs.is_std_module(from);", ".filter(move |(k, _)| !in_std || self.impl_in_std.get(*k).copied().unwrap_or(false))"]),
    ("`:6517`", CHECK, [".visible_impls(self.cur_module)"]),
    ("`:6560`", CHECK, ["self.visible_impls(self.cur_module)"]),
    ("`:6601`", CHECK, ["self.visible_impls(self.cur_module)"]),
    ("`:6678`", CHECK, ["self.visible_impls(self.cur_module)"]),
    ("`:4442`", CHECK, [".visible_impls(self.cur_module)"]),
    ("`:6185`", CHECK, [".visible_impls(from)"]),
    ("`:6197`", CHECK, [".visible_impls(from)"]),
    ("`crates/nova-typeck/src/check/fixes.rs:431`", "crates/nova-typeck/src/check/fixes.rs", [".visible_impls(self.cur_module)"]),
    ("`selfhost/src/typeck.nova:494-501`", NTY, ["/// Whether a lookup made while checking the current body may see impl", "pub fn visible_impl(self, k: Int) -> Bool {", "if !self.is_std_module(self.cur_module) { return true }", "k < self.impl_in_std.len() && self.impl_in_std.at(k)"]),
    ("`selfhost/src/typeck_method.nova:366`", NMETH, [FILTER_N]),
    ("`:420`", NMETH, [FILTER_N]),
    ("`:462`", NMETH, [FILTER_N]),
    ("`selfhost/src/fixes.nova:403`", NFIX, [FILTER_N]),
    ("`:141`", NFIX, [FILTER_N]),
    ("`selfhost/src/typeck_call.nova:325`", "selfhost/src/typeck_call.nova", [FILTER_N]),
    ("`crates/nova-typeck/src/check/items.rs:206-221`", ITEMS, ["/// [`check_program`] reading std's tables from `shared`", "Every program can take it: std's bodies see std's impls", "pub fn check_program_shared(", ") -> Checked {"]),
    ("`crates/nova-driver/src/lib.rs:2135-2140`", "crates/nova-driver/src/lib.rs", ["// The 14 probes, and the golden program", "`std_bodies_keep_their_impls`, are among the native", "roots, compared with the full check like every other.", "assert_eq!(probes.len(), 15, \"{probes:?}\");"]),
    ("`crates/nova-cli/tests/selfhost.rs:8199-8239`", "crates/nova-cli/tests/selfhost.rs", ["fn n_checks_stds_bodies_beside_a_programs_impls_as_s0_does() {", "name.starts_with(\"std_bodies_\") && name.ends_with(\".nova\")", "std::fs::copy(cases.join(name), dir.join(name))", "probe_difference(Expect::Same, &s0, &n_run, cfg!(windows))", "assert_eq!(names.len(), 14"]),
    ("`crates/nova-codegen-llvm/src/lib.rs:694-696`", "crates/nova-codegen-llvm/src/lib.rs", ["// C's `fmod`, which LLVM lowers it to a call of (6.3): the link", '(OperandClass::Float, Rem) => "frem",']),
    ("`selfhost/src/emit_ll.nova:615`", "selfhost/src/emit_ll.nova", ['OpRem => "frem"']),
    ("`crates/nova-codegen-cranelift/src/lib.rs:177-194`", CL, ["/// Whether `mir` holds a float `%` (a `%=` too), so that the module must", "fn holds_a_float_remainder(mir: &MirModule) -> bool {", "op: nova_hir::BinOp::Rem,", "class: OperandClass::Float,"]),
    ("`:291-298`", CL, ["if holds_a_float_remainder(mir) {", ".declare_function(FMOD, Linkage::Import, &sig)", '.context("declaring fmod")?;']),
    ("`crates/nova-codegen-wasm/src/lib.rs:148-150`", WASM, ["/// The shim's `float_rem`, when the module holds a float `%` (6.3):", "float_rem: Option<u32>,"]),
    ("`:296-303`", WASM, ["// A float `%` calls the shim's `float_rem`, JS's `%`, which is C's", "layout.float_rem = Some(import_names.len() as u32);"]),
    ("`crates/nova-codegen-wasm/src/shim.rs:78`", "crates/nova-codegen-wasm/src/shim.rs", ['"float_rem" => "  float_rem: (a, b) => a % b,\\n",']),
    ("`crates/nova-codegen-cranelift/src/lib.rs:307-330`", CL, ["fn declare_externs(&mut self, mir: &MirModule) -> Result<()> {", "if ext.symbol == FMOD", "float remainder (%) calls C's `fmod(Float, Float) -> Float`, which the", "Cranelift backend cannot import beside this program's `extern \\\"C\\\"`", "`fmod` of another signature"]),
    ("`crates/nova-runtime/src/jit.rs:33-39`", JIT, ["pub fn lookup(name: &str) -> Option<*const u8> {", "let name = CString::new(name).ok()?;", "symbol(libc::RTLD_DEFAULT, &name).or_else(|| match libm() {", "handle => symbol(handle as *mut c_void, &name),"]),
    ("`:52-65`", JIT, ["/// The handle of `libm.so.6`, opened on the first call and kept for the", "fn libm() -> usize {", "static HANDLE: OnceLock<usize> = OnceLock::new();", "libc::dlopen(file.as_ptr(), libc::RTLD_NOW | libc::RTLD_LOCAL)"]),
    ("`crates/nova-codegen-cranelift/src/lib.rs:91`", CL, ["builder.symbol_lookup_fn(Box::new(nova_runtime::jit::lookup));"]),
    ("`crates/nova-cli/tests/run_tests.rs:475`", RUN, ["fn extern_ffi_run() {"]),
    ("`:501`", RUN, ["fn extern_libm_run() {"]),
    ("`:515`", RUN, ["fn extern_libm_build_standalone() {"]),
    ("`docs/adr/0025-phase-2-boundary.md:107`", A25, ["2.0: `extern` blocks and FFI intrinsics", "a call into libm such as `sqrt` fails with `E0902`", "(issue #3)"]),
    ("`:312-314`", A25, ["- **`extern` under the JIT on Linux:** issue #3 tracks the `E0902` on libm", "calls such as `sqrt`", "operating system."]),
    ("`docs/adr/0037-phase-3-boundary.md:455-456`", "docs/adr/0037-phase-3-boundary.md", ["- Issue #3 is still open: under `nova run` on Linux, a call into libm such", "as `sqrt` fails with E0902."]),
    ("`docs/stability.md:154`", "docs/stability.md", ["- a std item is marked `@deprecated(\"...\")` with a note saying what to"]),
    ("`crates/nova-typeck/src/check/patterns.rs:213`", "crates/nova-typeck/src/check/patterns.rs", ["self.defs.resolve_value(self.cur_module, &name.value),"]),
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
NOVA_63_EOF
```

  `recchk65.py`, the hashes and the privacy of the lines the records add:

```sh
cat > "$P/exec63/recchk65.py" <<'NOVA_63_EOF'
#!/usr/bin/env python3
"""recchk65.py [FILE]...: Task 9's hash and privacy checks (as 6.2's
recchk64.py), run from the repository's root, before the records commit.
It reads the lines Task 9 adds against BASE, HEAD (Task 8's commit) unless
BASE65 names another (every line of an untracked file too), and every line
of each FILE given (the commit's message, its two trailer lines skipped).

hash: every word of 7 to 40 hex digits is a commit on `main` at the
  branch's base (an ancestor of f9fba95e) named by 8 characters, or a word
  CLASSIFIED says is not a commit.
privacy: no local or scratch path, no branch but the records' own, no
  email, no model identifier or session link, no token, and no person's
  name built from git (never written here) or the owner's login.
pending: no "(pending)", "pending)" or "filled at execution", and no
  `<CI_RUN>` (the main session's ruling (a): the records name no CI run of
  their own pull request).
files: exactly the twelve record files differ from BASE, none else is
  untracked or changed.
Prints what it found and `recchk: ok` or `recchk: FAILED`. A failing
line is named by its file, its line number and the rule, never by its
text.
"""
import os
import re
import subprocess
import sys

BASE = os.environ.get("BASE65", "HEAD")
MAIN = "f9fba95e"
BRANCH = "claude/loving-archimedes-frtf5q-63"
FILES = {"docs/adr/0065-before-the-freeze.md", "CHANGELOG.md", "docs/phase-6-plan.md",
         "nova-spec/00-MASTER-SPEC.md", "nova-spec/11-PARSER.md", "nova-spec/12-TYPESYSTEM.md",
         "nova-spec/14-CODEGEN.md", "docs/adr/0008-attributes-and-test-isolation.md",
         "docs/adr/0056-the-self-hosted-type-checker-and-the-full-hir-dump.md",
         "docs/adr/0058-the-self-hosted-ll-emitter-and-the-ll-dump.md", "docs/adr/0061-phase-5-boundary.md",
         "docs/adr/0064-the-stability-promise.md"}
TRAILERS = {"Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>",
            "Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN"}
CLASSIFIED = {
    "0000000000000004": "the digits after the point of 3.0000000000000004, a number, not a commit",
    "100000000000000000": "1e17 written out, a number, not a commit",
}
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
         r"|\b(?:proto|split|exec|plan|r|s|env|fc|fix)63\b"),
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
        print(f"FAIL {f}: a pending CI figure is left (ruling (a))")
        bad += 1
    changed = {l for l in git("diff", "--name-only", BASE).split("\n") if l}
    untracked = {l for l in git("ls-files", "--others", "--exclude-standard").split("\n") if l}
    extra = (changed | untracked) - FILES
    if extra:
        print(f"FAIL files: not records: {sorted(extra)}")
        bad += 1
    print(f"recchk: {len(lines)} lines read, {len(words)} hex words, {branches} branch names (the records'), "
          f"{len(people)} names built, {len(holders)} pending; files {sorted(changed | untracked)}")
    print("recchk: ok" if bad == 0 else f"recchk: FAILED ({bad})")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
NOVA_63_EOF
```

- [ ] **Step 2: The records.** `patch_block t9-code` (the block below).

<!-- patch t9-code -->
````diff
diff --git a/CHANGELOG.md b/CHANGELOG.md
index 0a06e9fd..579d6c25 100644
--- a/CHANGELOG.md
+++ b/CHANGELOG.md
@@ -55,6 +55,28 @@ changes yet.
   with `INSTA_UPDATE=always cargo test -p nova-cli --test stability`,
   and the change shows in review. `nova-doc`'s `Site::outline` gives
   each page's public signatures as plain text (6.2, ADR 0064).
+- **`@deprecated("note")`** marks a public function, record, sum type,
+  trait or constant, an inherent method or associated function, or a
+  trait's method. Each use outside the item's own module gives the
+  warning E0106, "`old_add` is deprecated: use `add` instead", the note
+  quoted, under every command and on every target; std's own code never
+  gives it, and a registry dependency's own uses stay hidden, as its
+  other warnings do. A misplaced or malformed one is the error E0107: on
+  an impl block, an import, a module, an extern block, an associated
+  constant or a trait impl's method, twice, on an item that is not
+  public, or without one non-empty string as its note. Attributes now go
+  on methods, an impl's constants and a trait's methods too, and an
+  attribute's argument may be a string. std deprecates nothing yet
+  (6.3, ADR 0065).
+- **The language server tags E0106 `DEPRECATED`,** so an editor strikes
+  the use through, and its hover shows the note; **`nova doc`** shows
+  "Deprecated: note" on the item's page, and the outline starts its line
+  `@deprecated` (6.3, ADR 0065).
+- **The stability snapshots hold a trait impl's body and a default
+  body:** a trait impl's associated types and methods under its header,
+  and a provided method's line ending ` { ... }`, so changing either
+  fails until the snapshots are updated; a std deprecation shows there
+  too (6.3, ADR 0065).
 
 ### Changed
 
@@ -66,6 +88,24 @@ changes yet.
   of it, privately, to the maintainer. The README links them all, and
   the issue and pull request templates and the crates' READMEs point to
   the promise, the RFC process and `SECURITY.md` (6.2, ADR 0064).
+- **`docs/stability.md`'s deprecation rule** names the form,
+  `@deprecated("...")`, and the warning, E0106, which 6.3 brings;
+  **E0082's list** of the known attributes names `deprecated`; and two of
+  an attribute's parse errors say "in" once (6.3, ADR 0065).
+
+### Fixed
+
+- **std's code no longer sees a program's impls.** A program that
+  implemented a trait of its own on a std type, with a method std's code
+  calls on that type, failed with an error inside std (E0015) and now
+  compiles; a program's inherent method on a std type no longer takes
+  over std's call, as it took `ui::ssr`'s `stdout().flush()`
+  (6.3, ADR 0065).
+- **Float `%`** works under `nova run`, `nova build`, `nova build
+  --release` and `--target wasm`, as C's `fmod`, where it was an internal
+  compiler error on every backend (6.3, ADR 0065).
+- **`nova run` finds libm's functions on Linux,** `sqrt`, `pow`, `fmod`
+  and the rest, where each was E0902. Fixes issue #3 (6.3, ADR 0065).
 
 ## [0.5.0] - 2026-11-24
 
diff --git a/docs/adr/0008-attributes-and-test-isolation.md b/docs/adr/0008-attributes-and-test-isolation.md
index 377754a4..5a8f3d67 100644
--- a/docs/adr/0008-attributes-and-test-isolation.md
+++ b/docs/adr/0008-attributes-and-test-isolation.md
@@ -139,6 +139,17 @@ softer, more forward-compatible option most attribute systems choose.
   unnecessary scope for what this increment needs (one boolean-shaped flag,
   `should_panic`) and deferred until a real second argument shape is needed.
 
+**Amended 2026-12-02 (branch `claude/loving-archimedes-frtf5q-63`, ADR
+0065):** a second argument shape is built: an argument may be a string
+as well as a bare identifier, `@deprecated("use g instead")`, plain or
+raw, never interpolated. Attributes go on members too, an impl's
+methods, associated functions and consts and a trait's methods, beside
+items. `KNOWN_ATTRIBUTES` is `["test", "deprecated"]`. The rule holds:
+an unknown attribute is E0082 wherever it is written, `@test` off a
+function E0083, and a wrong `@deprecated` the new error E0107; one
+before an associated type, which cannot hold it, is a parse error, never
+dropped.
+
 ---
 
 ## 2. Test isolation is process-per-test, classified by stderr rather than exit code — and `assert_throws` is not implementable
diff --git a/docs/adr/0056-the-self-hosted-type-checker-and-the-full-hir-dump.md b/docs/adr/0056-the-self-hosted-type-checker-and-the-full-hir-dump.md
index be3d0929..cf1e86b2 100644
--- a/docs/adr/0056-the-self-hosted-type-checker-and-the-full-hir-dump.md
+++ b/docs/adr/0056-the-self-hosted-type-checker-and-the-full-hir-dump.md
@@ -466,6 +466,16 @@ in three parts on threads of its own beside the shared path's forward
 and backward passes (in the prototype, on `e5c555d0`, 95 s locally in
 one thread and 47 s so; 51.5 s at `5a9bd2d3`, 2026-11-13).
 
+**Amended 2026-12-02 (branch `claude/loving-archimedes-frtf5q-63`, ADR
+0065):** the bug is fixed in both compilers: while a std module's body
+is checked, method and associated-function lookup sees std's impls
+alone, so std's bodies check alike in every program. The fallback, its
+trigger in both compilers and 5.3b's own condition are gone: every
+program takes the shared path, and the guard compares each root's shared
+dump with its full check. When the fix landed, 88 roots took the
+fallback (86 natively, one for the WASM target, one under test mode),
+not the 78 above.
+
 ### 5. The body cases
 
 The type checker's 426 body-level tests (the 550 that lex a source, less
@@ -1219,5 +1229,7 @@ them, on both sides.
   user's answer, §14), it took 48.78, 42.81 and 62.28 s, under the lines.
 - The bug of §4 (std's bodies see a program's impls) stays in S0, worked
   around by the fallback, to be fixed later in both compilers at once.
+  **Amended 2026-12-02 (branch `claude/loving-archimedes-frtf5q-63`, ADR
+  0065):** fixed in both compilers at once, and the fallback is gone.
 - N on a 1 MB stack meets the depth cases with room (at most 224 KB),
   and the debug runtime's pauses stay under half a second.
diff --git a/docs/adr/0058-the-self-hosted-ll-emitter-and-the-ll-dump.md b/docs/adr/0058-the-self-hosted-ll-emitter-and-the-ll-dump.md
index 3a18abb0..5ddf7b0c 100644
--- a/docs/adr/0058-the-self-hosted-ll-emitter-and-the-ll-dump.md
+++ b/docs/adr/0058-the-self-hosted-ll-emitter-and-the-ll-dump.md
@@ -329,6 +329,11 @@ with S0's words:
   supported by the LLVM backend")` on both sides, exit 0. Its case is
   `cases/mir/ll_a_float_remainder_errs.nova`, the only input that gives
   an error (§8). S0's bug is not fixed (§14).
+  **Amended 2026-12-02 (branch `claude/loving-archimedes-frtf5q-63`, ADR
+  0065):** fixed: both emitters write `frem double` for a float `%`, the
+  bail gone; its case is `cases/mir/ll_a_float_remainder.nova`, which
+  dumps `(Ll ok)` and the text on both sides, and no case gives an error
+  now.
 - **float bitwise** ("bitwise operators are not defined for Float"),
   **no `main`** ("no `main` function in MIR module") and **`Await`**
   ("an `.await` marker reached codegen: `nova-mir`'s async
@@ -884,3 +889,6 @@ generation stay S0's alone.
   input recorded as (differs) for N's stack.
 - Float `%` still type-checks and fails in `build --release`; its case
   shows both sides agree on the error (§5).
+  **Amended 2026-12-02 (branch `claude/loving-archimedes-frtf5q-63`, ADR
+  0065):** a float `%` compiles under `build --release`, and on every
+  other backend, as C's `fmod`.
diff --git a/docs/adr/0061-phase-5-boundary.md b/docs/adr/0061-phase-5-boundary.md
index dbba0e40..5030d148 100644
--- a/docs/adr/0061-phase-5-boundary.md
+++ b/docs/adr/0061-phase-5-boundary.md
@@ -391,6 +391,9 @@ needs it, and the list promises no date, no phase and no order.
 - **S0's bugs, kept:** std's bodies see a program's impls, worked around
   by the fallback (ADR 0056 `:1220-1221`); float `%` type-checks and
   fails in `build --release` (ADR 0058 `:885-886`).
+  **Amended 2026-12-02 (branch `claude/loving-archimedes-frtf5q-63`, ADR
+  0065):** both are fixed in 6.3, in S0 and N, the fallback gone and
+  float `%` compiling on every backend (ADR 0062 decision 10).
 - **Mapped elsewhere, to Phase 6 alone** (R5): N built for WASM, for the
   playground (`nova-spec/00-MASTER-SPEC.md:940`).
   **Amended 2026-11-27 (branch `claude/loving-archimedes-frtf5q-60`):**
diff --git a/docs/adr/0064-the-stability-promise.md b/docs/adr/0064-the-stability-promise.md
index 93610e76..cf7ca53d 100644
--- a/docs/adr/0064-the-stability-promise.md
+++ b/docs/adr/0064-the-stability-promise.md
@@ -217,6 +217,15 @@ since strict semver allows no removal in a minor release; a dated note
 under §1.9 says so. A deprecation lands by pull request, with no RFC.
 `@deprecated` itself is 6.3's.
 
+**Amended 2026-12-02 (branch `claude/loving-archimedes-frtf5q-63`, ADR
+0065):** `@deprecated` is built, in the form `@deprecated("...")`, its
+note required: each use outside the item's own module gives the warning
+E0106, which quotes the note, on every target, and never inside std; a
+misplaced or malformed one is the error E0107; `nova doc` shows
+"Deprecated: note", and the language server tags the use and shows the
+note on hover. `docs/stability.md`'s bullet names the form and the code.
+std deprecates nothing yet.
+
 ### 6. Support (S3)
 
 Only the latest release is supported (`docs/stability.md:165-173`,
@@ -411,6 +420,15 @@ prints as a required one, so removing a default passes the test though
 it is breaking. Closing these two, in the outline and the snapshots, is
 left to 6.3.
 
+**Amended 2026-12-02 (branch `claude/loving-archimedes-frtf5q-63`, ADR
+0065):** both blind spots are closed. Under a trait impl's header, on
+its type's side, the outline lists the impl's associated types, such as
+`type Item = T`, then its methods, each sorted, and a provided method's
+line ends ` { ... }`; a deprecated item's or member's line starts
+`@deprecated `. **What fails** then also holds a trait impl's binding or
+method changed, added or removed, a default body added or removed, and
+an item deprecated; std's snapshots gained 67 lines and 8 changed.
+
 ### 13. The figures
 
 Each figure was taken at one of three times, which its row names, or
diff --git a/docs/adr/0065-before-the-freeze.md b/docs/adr/0065-before-the-freeze.md
new file mode 100644
index 00000000..7848646a
--- /dev/null
+++ b/docs/adr/0065-before-the-freeze.md
@@ -0,0 +1,536 @@
+# ADR 0065 — Before the freeze
+
+## Status
+
+Accepted (2026-12-02). Branch `claude/loving-archimedes-frtf5q-63`
+(`docs/superpowers/specs/2026-12-01-phase-6-3-before-the-freeze-design.md`,
+which the user approved on 2026-12-01 as drafted, with its dated
+amendment of 2026-12-02, and its plan
+`docs/superpowers/plans/2026-12-02-phase-6-3-before-the-freeze.md`),
+written as 6.3's prototype was built, from `main` at `f9fba95e` (6.2,
+#156). It carries out ADR 0062 decision 10's first four items, the
+plan's P9 and P10 for them. There was no draft pull request, by the
+spec's own recommendation; the figures here are local (§12), and name
+no CI run of this pull request, as 6.2's records named none of theirs
+(§13). It names `main`'s commits only.
+
+The user's decisions of 2026-12-01, after "เริ่ม 6.3 ได้เลย" ("start
+6.3"), quoted in the spec's §11; each option's name ends "(แนะนำ)",
+"recommended", and the words after it say what was chosen:
+- **D1** "@deprecated("note") บังคับ 1 string (แนะนำ)": exactly one
+  string, required, no interpolation, in both ASTs and parsers (§1).
+  **D2** "top-level + method (แนะนำ)": top-level items, inherent methods
+  and trait methods, attributes opened inside impl and trait bodies (§1,
+  §2). **D3** "error ใหม่ E0107 (แนะนำ)": a resolver error for a
+  misplaced or malformed `@deprecated` (§2). **D4**
+  "E0106, ทุกจุดใช้นอก module (แนะนำ)": the warning at each use outside
+  the item's module, never inside std, not at an import (§3).
+- **D5** "tag DEPRECATED + note ใน hover (แนะนำ)": E0106 tagged, the
+  note on hover (§4). **D6**
+  "หน้า doc มี "Deprecated: note", outline นำหน้าด้วย @deprecated (แนะนำ)":
+  the page shows the note, the outline prefixes the line (§4). **D7**
+  "ไม่ deprecate อะไร (แนะนำ)": std deprecates nothing (§5).
+- **D8** "binding + method (+67 บรรทัด) (แนะนำ)": a trait impl's
+  bindings and methods under its type-side line (§6). **D9**
+  "ต่อท้าย " { ... }" (แนะนำ)": a provided method's line ends ` { ... }`
+  (§6).
+- **D10** "กรอง lookup ใน body ของ std + ลบ fallback (แนะนำ)": std's
+  bodies see std's impls alone, the fallback gone (§7). **D11**
+  "แก้ทั้งสาม backend (แนะนำ)": float `%` on all three backends (§8).
+  **D12** "dlopen libm.so.6 บน Linux (แนะนำ)": the JIT opens libm on
+  Linux, "Fixes #3" (§9).
+- **D13** "PR เดียวตามแผน (แนะนำ)": one spec, prototype, plan and pull
+  request. **D14** "แก้ให้ตรงของจริง (แนะนำ)": `docs/stability.md`'s
+  bullet names the form and the code (§5).
+- **The spec,** "อนุมัติตามร่าง (แนะนำ)", approved as drafted with its
+  23 recommendations; ADR 0064's R1, "บันทึกใน ADR, ปิดใน 6.3 (แนะนำ)",
+  put the outline's blind spots here.
+
+The user's rulings of 2026-12-02 on the prototype's second part:
+- **P1,** "เก็บตามที่ทำ + บันทึกใน ADR (แนะนำ)" ("keep what was built,
+  and record it in the ADR", recommended): a float `%` beside a
+  program's own `extern "C"` `fmod` of another signature is refused, a
+  known limit (§8).
+- **P2,** "PR เดียวต่อไป (แนะนำ)" ("one pull request still",
+  recommended): D13 stands, though code and tests are 3,813 lines
+  added against the spec's 1,500 to 2,900 (§11, §12).
+- **P3,** "แก้ใน PR นี้ด้วย (แนะนำ)" ("fix it in this pull request too",
+  recommended): the attribute's two parse errors that said "in in" say
+  "in" once (§1).
+
+The user's rulings of 2026-12-02 on the prototype's third part:
+- **P4,** "เพิ่ม probe เทียบ check (แนะนำ)" ("add a probe that
+  compares check", recommended): a test in `selfhost.rs` runs N's full
+  `check` on every `std_bodies_*` case and compares it with S0's, seen
+  failing first under each of N's two lookups that no test held (§7,
+  §12).
+- **P5,** "เก็บตัวกรอง + บันทึก ADR (แนะนำ)" ("keep the filters,
+  and record it in the ADR", recommended): the filter stays at all seven
+  of S0's sites and six of N's, as the spec has it, and the five mutants
+  no command observes are recorded as equivalent (§12).
+
+The prototype was built in three parts on one Linux machine: part 1 the
+JIT's libm, float `%`, the impls fix and the outline (§6 to §9); part 2
+the fmod corner, `@deprecated` in both compilers, the language server
+and `nova doc`, and the stability page's bullet (§1 to §5, §8); part 3
+P3's fix, the mutants, P4's check and these records.
+
+## Context
+
+The plan's P9 puts before the freeze what a later fix could bring only
+as a break: an `@deprecated` attribute, the two S0 bugs ADR 0061 keeps,
+and issue #3 (`docs/phase-6-plan.md:115-120`); its 6.3 entry asks them in
+S0 and N with differential cases (`:529-548`). `docs/stability.md`
+promised a deprecation warning that nothing could give, and named its
+arrival "before `1.0.0`". ADR 0061 kept std's bodies seeing a program's
+impls, worked around by the fallback, and float `%` failing (ADR 0061
+`:391-393`). Issue #3, open since 2026-08-12: under `nova run` on Linux
+an `extern "C"` call of `sqrt` was E0902, since glibc keeps libm's
+functions in `libm.so.6`, which the `nova` process does not load. At
+`f9fba95e` an attribute took identifiers only, at the top level only
+(ADR 0008 §1); a float `%` type-checked and every backend refused it,
+Cranelift and WASM as well as LLVM, which the records had not said; and
+ADR 0064 §12 left the outline's two blind spots to 6.3.
+
+## Decision
+
+### 1. The attribute, its grammar, AST and members (D1, D2, P3)
+
+**The grammar** is the master grammar's narrowed again: `attr_arg =
+ident | STRING_LIT`, a plain or raw string with no `${…}`; `ident "="
+literal` and other literals stay unbuilt, which is additive later.
+**S0's AST** (`crates/nova-ast/src/item.rs:10-30`): `Attribute { name,
+args: Vec<AttrArg>, span }`, `AttrArg::Ident` or `AttrArg::Str`, its
+text with escapes read, spanned over its quotes; `deprecation(attrs)`,
+the note of the first `@deprecated` whose one argument is a string,
+read by the type checker, `nova doc` and the language server
+(`:41-49`); `impl_type_name` (`:51-65`); `FunctionSig` gains `attrs`,
+empty for an `extern` block's function. **N** has the same
+(`selfhost/src/ast.nova:202-218`). The AST dumps print a string as
+`Str:` and its quoted text, and a `FunctionSig`'s attributes.
+
+**The parsers** (`crates/nova-parser/src/grammar.rs:690-801`;
+`selfhost/src/parse_item.nova:62-156`) take an identifier or a string,
+`StrStart`, its parts and `StrEnd`, or one `RawStr`. Two new P0001s: a
+`${` inside the string, "an attribute's string cannot interpolate;
+write the note as plain text", at the `${`, the string skipped to its
+end and left out of the AST, the attribute kept; and any other token,
+"expected identifier or string (in attribute arguments), found …". By
+P3 the two older words a context doubled, "expected identifier (in in
+attribute name)" and "expected `)` (in in attribute arguments)", say
+"in" once, the contexts written as every other caller writes its own;
+a unit test on each side and two AST cases hold them.
+
+**Members** (D2): both parsers take docs and attributes interleaved
+before a trait's and an impl's members (`grammar.rs:1232`, `:1337`;
+`parse_item.nova:578`, `:679`), so a method, an `async` method, an
+impl's const and a trait's required or provided method carry them, `pub`
+after them. Before an associated type, which no AST node lets hold one,
+P0001 "an attribute cannot go on an associated type" at the first `@`,
+the member then parsed as usual (`grammar.rs:566-577`), never a silent
+drop (ADR 0008). Attributes with nothing after them before a body's `}`
+get the words a stray token gets there. Fields, variants and an
+`extern` block's functions take docs only, as before. **The formatter**
+(`crates/nova-fmt/src/print/item.rs:72-95`) prints a string from its
+source text, escapes and a raw string as written; a member starts at
+its first doc or attribute; its only rewrite is `@deprecated()` to
+`@deprecated`. N has no formatter.
+
+### 2. Where `@deprecated` goes, and E0107 (D2, D3)
+
+`KNOWN_ATTRIBUTES` is `["test", "deprecated"]`
+(`crates/nova-resolver/src/lib.rs:3354`; `selfhost/src/resolver.nova:1269`),
+so E0082 lists both; its fix stays on a function. A member's attributes
+are validated after the item's own, in source order
+(`crates/nova-resolver/src/lib.rs:3554`, `:3574`): `@test` is E0083 ("a
+method", "an associated const", "a trait method"), an unknown name
+E0082 with no fix, and `@test` with a string argument E0085.
+
+**It goes on** a public function (a component too), record, sum type,
+trait or const; an inherent impl's method or associated function; a
+trait's method, required or provided, as public as its trait. Each
+`@deprecated` gets at most one **E0107**, an error, from the first rule
+that applies (`deprecated_misuse`, `:3475-3537`;
+`selfhost/src/resolver.nova:1342`):
+
+| Rule | Words | Label |
+|---|---|---|
+| 1. It cannot go there: an impl block, an import, a module declaration, an extern block, an associated const, a method of a trait impl | "`@deprecated` cannot be applied to {kind}", with a note naming where it goes, and on a trait impl's method "deprecate the trait's method instead" | "cannot be deprecated", at its name |
+| 2. A second one | "`{name}` is marked `@deprecated` twice" | "a second `@deprecated`" |
+| 3. Not public | "`@deprecated` needs a public item, and `{name}` is not `pub`" (a trait's method: "the trait `{trait}`") | "not public" |
+| 4. No note: `@deprecated`, `@deprecated()` | "`@deprecated` needs a note saying what to use instead", note "write `@deprecated(\"...\")`" | "no note" |
+| 5. Not one string | "`@deprecated` takes one argument, a string" | "not a string" at the first identifier, else "a second argument" |
+| 6. An empty note | "`@deprecated`'s note is empty" | "say what to use instead", at the string |
+
+Rule 6's whitespace is std's `String.trim` set
+(`crates/nova-resolver/src/lib.rs:3539-3548`), so N, which
+trims with std, agrees. `{name}` is a method's as E0106 gives it. A
+program with an E0107 stops at the resolver, as with E0082. The name
+fuzzer's `@deprecated(soon)` now gives E0107, and a well-formed seventh
+attribute joins it.
+
+### 3. The warning E0106 (D4)
+
+**The tables:** `ItemTables` gains `deprecated`, by `DefId`, and
+`deprecated_trait_methods`, by trait and method index
+(`crates/nova-typeck/src/check/items.rs:38-43`), each holding a
+`Deprecation`, the name E0106 prints and the note
+(`crates/nova-typeck/src/check.rs:138-141`), so std's methods keep
+their names on the shared path; std's part is rebased as `sigs` is. N
+keeps the same, the second as a nested `Map`.
+
+**The rule:** `note_deprecated_use` (`check.rs:8367-8400`;
+`selfhost/src/typeck.nova:383-415`) gives E0106 at a use of a deprecated
+definition or trait method unless the use is in one of std's modules,
+or in the item's own module, at most once a span. **A use** is a name
+written in the program that resolves to it: a value path to a function
+or const, called or not; a type path to a record, sum or trait anywhere
+a type is written (a signature, an annotation, a type argument, a
+literal, a pattern, a bound, an impl's header), a variant naming its
+sum; `Type::f(…)`; and `x.m(…)` resolving to a deprecated inherent or
+trait method, on a concrete type or through a bound. S0 calls it from
+`note_use` (`check.rs:8356-8358`), which every resolved definition and
+trait method passes, and from five sites of a bare variant; N ports each
+site. **Not a use:** the declaration, an `import`, a call the compiler
+writes (a `for` loop's `next`, an interpolation's `fmt`), a method of a
+deprecated trait that is not itself deprecated. A use inside another
+deprecated item warns, and so do a test's and a doc test's.
+
+**The words,** in both: "`{name}` is deprecated: {note}", one label,
+"deprecated", at the use, and nothing more, so a registry dependency's
+own warning, every label in its files, stays hidden. `{name}` is the
+item's; `Type::name` for an inherent method, `Type` the self type's last
+segment without arguments (`Counter::incr`, `Box::get`, `[T]::total`);
+`Trait::name` for a trait's method. Every command prints it, `check`,
+`run`, `build`, `build --release`, `--target wasm` and `test`, and none
+fails by it; N's `build` and `check` print it. E0106 joins the
+differential's item and body codes.
+
+### 4. The language server, `nova doc` and the outline (D5, D6)
+
+Both diagnostic conversions tag an E0106 `DEPRECATED`
+(`crates/nova-lsp/src/convert.rs:201-205`), so an editor strikes the use
+through. Hover puts `**Deprecated:** NOTE` after the declaration, before
+the docs (`crates/nova-lsp/src/hover.rs:22-25`), the note read from the
+merged AST. `nova doc`'s `Item` and `Member` keep the note
+(`crates/nova-doc/src/model.rs:131-133`, `:176-177`); the page prints
+`<p class="note">Deprecated: NOTE</p>` after the signature, the note
+escaped (`crates/nova-doc/src/render.rs:255-263`); the outline starts the
+line `@deprecated `, the note left out, since a reworded note is docs
+(`crates/nova-doc/src/outline.rs:97-106`). No completion tag,
+semantic-token modifier or quick fix.
+
+### 5. std deprecates nothing (D7), and the stability page (D14)
+
+No std file changes; programs and packages of their own test the
+mechanism, under every backend (`tests/runtime/deprecated/`), and a
+modified copy of std tests "never inside std", in S0's unit test and in
+N's harness. `docs/stability.md`'s bullet
+(`docs/stability.md:154-158`) names `@deprecated("...")` and E0106, and
+"(which arrives before `1.0.0`)" goes, as §3.1.10 of the spec has it,
+approved with the spec.
+
+### 6. The outline's blind spots closed (D8, D9, ADR 0064's R1)
+
+`nova-doc`'s `Impl` gains `bindings` and `trait_methods`, filled on a
+trait impl's type-side copy, and `Member` gains `provided`
+(`crates/nova-doc/src/model.rs:175`, `:190-193`), read by the outline
+alone: under each impl's header a trait impl's bindings, then its
+methods, each sorted, and a provided method's line ends ` { ... }`.
+The HTML pages do not change: std's (34 files) and the blog example's
+(45) are identical under `diff -r`, the base's own binary's against the
+tip's. **The snapshots,** counted with `Site::outline` itself: 67 lines
+added in 8 files (`std` 43, `std_collections` 6, `std_core` 4, `std_fs`
+4, `std_http` 1, `std_io` 5, `std_net` 3, `std_strings` 1; 5 bindings
+and 62 methods) and 8 changed (`std_core` 7, `std_io` 1), exactly the
+spec's count.
+
+### 7. std's bodies see std's impls alone (D10)
+
+**The filter:** `visible_impls(from)`
+(`crates/nova-typeck/src/check.rs:6471-6485`) yields every impl, but
+std's own while a std module's body is checked. Seven lookups take it:
+`resolve_method_on`'s trait branch (`:6517`), `find_inherent_method`
+(`:6560`), `find_assoc_fns` (`:6601`), `find_trait_assoc_fns`
+(`:6678`), the E0011 probe (`:4442`), the completion probe's
+`probe_members` (`:6185`, `:6197`) and the fixes' method names
+(`crates/nova-typeck/src/check/fixes.rs:431`).
+N's `visible_impl(k)` (`selfhost/src/typeck.nova:494-501`) guards its
+six: `resolve_method_on`, `find_inherent_method` and
+`find_trait_assoc_fns` (`selfhost/src/typeck_method.nova:366`, `:420`,
+`:462`), `find_assoc_fns` and the fixes' names
+(`selfhost/src/fixes.nova:403`, `:141`), and the E0011 probe
+(`selfhost/src/typeck_call.nova:325`). **What does not change:** the
+item passes' impl checks (coherence, E0074, conformance, E0105) pair
+every impl with every other; a std generic function instantiated at a
+program's type reaches the program's impl in monomorphisation; bound
+discharge stays monomorphisation's; projection normalisation keeps the
+whole table.
+
+**The fallback goes:** `check_program_shared` returns `Checked`
+(`crates/nova-typeck/src/check/items.rs:206-221`), every program taking
+the shared path; `implements_on_a_type_it_does_not_own`, the driver's
+`fallbacks` and N's trigger and its test are gone, and N's `mir_of` and
+`hir_of` return their dump. The driver's guard checks every root on the
+shared path against the full check, the 14 probes and the golden among
+them (`crates/nova-driver/src/lib.rs:2135-2140`). The differential's
+dumps of the 14 take the shared path, so N's full check of them is held
+by P4's `n_checks_stds_bodies_beside_a_programs_impls_as_s0_does`
+(`crates/nova-cli/tests/selfhost.rs:8199-8239`): S0's `nova check` and
+N's `check` with std, on each case copied alone into a fresh directory,
+give the same exit code and stdout, and N's stderr is S0's headers and
+loci. **The behaviour changes,** under "Fixed": a program implementing
+a trait of its own on a std type, with a method std's bodies call on it,
+compiles where it got E0015 inside std; a program's inherent method on a
+std type no longer takes over std's call (`ui::ssr`'s
+`stdout().flush()`); the 14 `std_bodies_*` cases dump no diagnostic of
+std's. The golden `std_bodies_keep_their_impls` prints `7` where it was
+E0015 at `<std/ui.ssr>:306`.
+
+### 8. Float `%` on every backend (D11, P1)
+
+**The semantics:** `a % b` is C's `fmod(a, b)`, `a - n × b` with `n`
+truncated toward zero, exactly: the sign of `a`; NaN when either is NaN,
+`a` is infinite or `b` is zero, with no panic; `a` when `b` is infinite;
+a zero keeps its sign; `%=` follows. **LLVM:** both `.ll` emitters write
+`frem double` (`crates/nova-codegen-llvm/src/lib.rs:694-696`;
+`selfhost/src/emit_ll.nova:615`), no `declare`; `clang-18 -O2` folds
+the golden's constant lines and keeps two calls of `fmod`, which the
+link's `-lm` resolves. **Cranelift** declares `fmod` as an import only
+when the module holds a float `Rem`
+(`crates/nova-codegen-cranelift/src/lib.rs:177-194`, `:291-298`).
+**WASM** imports the shim's `env.float_rem`, JS's `%`, only for a
+module that holds a float `%`, its index in a `Layout` slot of its own
+(`crates/nova-codegen-wasm/src/lib.rs:148-150`, `:296-303`;
+`crates/nova-codegen-wasm/src/shim.rs:78`). **The JS side:** `app.js`
+holds only the host functions its module imports, so a program without
+a float `%` builds the same `dist/`: of 224 WASM candidates, 166 built
+byte-identical `dist/` files with the base's own binary and at the tip
+(§12), 56 failed on both, and `float_remainder` and `deprecated/` build
+only now. 6.2's promise is untouched.
+
+**P1's known limit:** a program declaring its own `extern "C"` `fmod`
+of another signature, called, beside a float `%` cannot have both on
+Cranelift; `declare_externs` refuses with words naming the clash
+(`crates/nova-codegen-cranelift/src/lib.rs:307-330`), still under the
+driver's "internal codegen error (this is a compiler bug)" prefix, as
+a float `%` was before 6.3. One of C's signature is the same import and
+works; `--release` builds it, the program's own call taking its wrong
+ABI as without the `%`; WASM refuses any `extern "C"` (E0090).
+
+**The golden** `tests/runtime/float_remainder.nova`, each line labelled:
+`5.5 % 2.0` 1.5, `-5.5 % 2.0` -1.5, `5.5 % -2.0` 1.5, `-5.5 % -2.0`
+-1.5, `0.75 % 0.5` 0.25, `100000000000000000.0 % 3.0` 1 (exact, where
+`a - trunc(a / b) * b` gives 0), `1.0 % 0.0` NaN, `-0.0 % 1.0` -0, `3.0
+% inf` 3, `inf % 2.0` NaN, and 10.5 after `%= 4.0` 2.5, under `nova
+run`, `nova build`, `--release`, S1's build and Node.
+
+### 9. Issue #3: libm under `nova run` on Linux (D12)
+
+`nova_runtime::jit::lookup` (`crates/nova-runtime/src/jit.rs:33-39`),
+Linux only, searches the process as cranelift-jit's default does,
+`dlsym(RTLD_DEFAULT, name)`, then `libm.so.6`, opened once with
+`RTLD_NOW | RTLD_LOCAL` and kept (`:52-65`); `compile_jit` adds it after
+the runtime's symbols (`crates/nova-codegen-cranelift/src/lib.rs:91`).
+cranelift-jit tries its lookup functions last added first, so whatever
+resolved before resolves to the same address. **When the open fails**
+(musl, or no `libm.so.6`) only the first search is made, and a name
+nothing holds stays E0902 with its words (a throwaway build with a wrong
+file name showed it). The `unsafe` is the two calls, each commented, for
+6.6's inventory; no new crate. **The tests:** `extern_ffi_run` runs on
+Linux again (`crates/nova-cli/tests/run_tests.rs:475`), in the Test
+job's main step; the golden `extern_libm` prints `fmod`, `sin`,
+`floor`, `exp`, `log` and `cbrt` at inputs every system's libm answers
+alike, as the spec's §3.5 asks: `fmod` and `floor` are exact, and C's
+Annex F fixes `sin(+0)`, `exp(0)`, `log(1)` and `cbrt(+0)`, so it
+prints `cbrt(0.0)` (`:501`, `:515`); `nova-runtime`'s unit tests find
+`sqrt` and `llabs` and give `None` for a name nothing holds or with a
+NUL. The advisory step's comment no longer names the test, the only
+workflow edit. ADR 0025's lines on issue #3
+(`docs/adr/0025-phase-2-boundary.md:107`, `:312-314`) and ADR 0037's
+(`docs/adr/0037-phase-3-boundary.md:455-456`) stay as history.
+
+### 10. `nova build`'s libm functions: a known difference
+
+`nova build` takes `fmod`, `sqrt`, `floor`, `cbrt` and their kin not
+from libm but from the weak definitions Rust's `compiler_builtins` puts
+in `libnova_runtime.a`, which the link reaches first. So `nova run`,
+through glibc's libm, and `nova build` can differ in the last bit for a
+function that is not correctly rounded: `cbrt(27.0)` is
+3.0000000000000004 under `nova run` on glibc 2.39 and 3 under `nova
+build`. No standard makes `cbrt(8.0)` exact either, and Windows' C
+runtime is unseen here, so `extern_libm` prints `cbrt(0.0)`, which C's
+Annex F fixes as +0 on every system. Float `%` is unaffected, `fmod`
+being exact. The difference predates 6.3, and `docs/stability.md`
+promises nothing about a float's last bit.
+
+### 11. Departures from the spec, and decisions it does not settle
+
+**From the spec's §3.7,** as the spec records them: float `%` on
+Cranelift and WASM, not only the `.ll` emitters (D11); the outline in
+`nova-doc` (ADR 0064's R1); hover's note beside the tag (D5); ADR 0008
+§1's identifier-only, item-level arguments, now strings and members,
+"always an error" kept (D1); ADR 0064 §12's blind spots closed and
+"What fails" grown, by dated notes; the size; and
+`docs/stability.md:154`'s promise text, edited by D14.
+
+**From the prototype,** each in the spec's dated amendment:
+- **The size** (P2): code and tests 3,813 lines added (S0 2,954, N 856,
+  the workflow's comment 3), cases 510, goldens 169, snapshots 76,
+  against 1,500 to 2,900.
+- **The fmod corner** (P1, §8), which the spec's §3.4 covered for the
+  same signature only.
+- **P3's words** (§1), which the spec changed only for the argument.
+- **The mutants** (P4, P5, §12): the spec's §5 has each caught; five are
+  equivalent, the filter kept at their sites, and P4's check, which §5
+  does not list, catches the two of N's that no test held.
+- **Facts the spec had wrong:** `cbrt(27.0)` is not exact on glibc 2.39
+  (§10); `nova build` takes libm's functions from the runtime archive
+  (§10); a new golden reshuffles the body fuzzer, so one seed moved from
+  503 to 539; the spec's site
+  `crates/nova-typeck/src/check/patterns.rs:213` is not a use, being
+  E0104's check of a binding named like a constant, and is not hooked; core's one top-level `pub fn` is called
+  by no other std module, so S0's std test deprecates
+  `bytes::bytes_from_ints` and `Display::fmt`; `==` on a program's record
+  is not defined, so an interpolation's `fmt` is the compiler-written
+  call tested; record patterns are E0900, so no record pattern is tested
+  as a use; 88 roots took the fallback at the end, not ADR 0056's 78
+  (§12); the registry tests cannot see a second label (§12, the mutants).
+
+**Decisions the spec does not settle,** each cheap to change: S0's
+`visible_impls` takes the module, the completion probe having its own,
+and N's helper takes an impl's index; the float golden labels each line;
+the guard expects 15 `std_bodies_` roots; N's filter has a test of its
+own; attributes before a body's `}` reuse the words a stray token gets;
+an interpolated string is left out of the AST, the attribute kept;
+E0107's rules 3 and 4 label at the attribute's name; members are
+validated after the item's attributes, an impl's merged in source order;
+rule 6's whitespace is std's `trim` set; `impl_type_name` says `Self`
+for a self type no impl can name; E0085 for a string argument on a
+function only; the tables hold the name with the note; S0 warns from
+`note_use` and five bare-variant sites, a qualified variant at its type
+segment; `nova_resolver::parse_std_from`, for the std test.
+
+### 12. The figures
+
+Locally, on one Linux machine (glibc 2.39, `clang-18` 18.1.3, Node
+required), each suite run once, at `f9fba95e` and at the tip (the tree
+this pull request's tasks end with, before the review, as the plan's
+replay ran it); a figure from a part of the prototype says so:
+
+| Measure | Figure |
+|---|---|
+| The suite, `cargo test --workspace` | 2,860 passed, 1 failed, 10 ignored at `f9fba95e`; 2,903, 1, 9 at the tip, 116 result lines; the failure the IPv6 test (no IPv6 on this machine); `extern_ffi_run` no longer ignored |
+| `selfhost.rs` | 71 passed, 3 ignored, 208.63 s at `f9fba95e` (the prototype's run; 210.93 s in the plan's replay); 73 passed, 3 ignored, 188.72 s at the tip, P4's check among them (the prototype's: 174.69 s, 182.24 s and 190.66 s after its parts 1, 2 and 3, 195.99 s at its end); N's own tests 120 to 124 |
+| The guard, the fallback | the prototype's part 1: 88 roots took the fallback before (86 native, 1 for WASM, 1 under test mode; ADR 0056 says 78), none after; the guard 86.9 and 88.5 s before, 75.6 and 77.9 s after, about 11 s saved |
+| The impls fix's reach | the prototype's part 1: 5 of the 14 cases' dumps change, 67 diagnostics to 9 (58 inside std gone); at the tip, against the base's own binary (built from `f9fba95e`): of the 159 goldens with a `.stdout`, 155 print the same under `nova run` and 4 differ as meant (`extern_ffi`, `extern_libm`, `float_remainder`, `std_bodies_keep_their_impls`: the base exits 1), and the 9 examples build the same, with the same MIR |
+| The differential's cases | AST 279 to 287; resolution 131 to 145, test mode 92 to 93, WASM 30; HIR 825 to 829, test mode 5 to 6, WASM 2 to 3; MIR and `.ll` 102 to 103 |
+| The fuzzers | the name fuzzer gives E0107 21 times (E0082 29) in the prototype's part 2; the body fuzzer's seeds [501, 502, 539] hold every aimed code at the tip |
+| The snapshots | 67 lines added and 8 changed in 8 of std's (§6); the help snapshots unchanged |
+| The bootstrap | S1 == S2 == S3, 14,341,152 bytes each on the debug runtime, N's `.ll` 13,023,224 bytes; S1 builds the golden suite, 150 passed, 9 excluded |
+| `dist/` | of 224 WASM candidates, 166 byte-identical with the base's own binary, 56 failing on both, 2 differing as meant, `float_remainder` and `deprecated/` (the base refuses, the tip builds) (§8) |
+| The size | §11 |
+
+**The mutants,** the plan's 38, each a throwaway edit run at the tip by
+the plan's own commands, `nova` rebuilt after applying and after
+restoring it, the tree clean after each: 31 are caught, each by exactly
+its expected tests; 5 are equivalent (P5); the one that must pass and
+the one that may pass both pass:
+
+| Mutant | Caught by |
+|---|---|
+| S0's filter dropped from `resolve_method_on`, `find_inherent_method`, `find_assoc_fns`, `find_trait_assoc_fns`, one at a time | the guard; the first two also the shared-path unit test, the first the golden |
+| N's filter dropped from `resolve_method_on`, `find_inherent_method` | N's `std_bodies_see_stds_impls_alone` and P4's check |
+| N's filter dropped from `find_assoc_fns`, `find_trait_assoc_fns` | P4's `n_checks_stds_bodies_beside_a_programs_impls_as_s0_does`, on `std_bodies_map_new` and `std_bodies_trait_assoc` |
+| S0's filter dropped from the E0011 probe, the fixes' names, `probe_members`; N's from the E0011 probe, the fixes' names | none: equivalent, kept by P5 (below) |
+| The filter's test reversed, in S0; in N | S0's guard, unit test and golden; N's own tests, the probes, the HIR differential and P4's check |
+| E0106 inside std, in S0; in N | `std_never_warns_of_its_own_deprecated_items`; N's harness test on a std copy |
+| E0106 in the item's own module, in S0; in N | the checker's unit tests, the `deprecated/` golden and its WASM test; N's own test and the HIR differential |
+| A secondary label at the item | the checker's unit tests, `deprecated/`, the HIR differential; not the registry tests, all three passing |
+| A registry dependency's warnings shown, the red of the registry's hiding test (not 6.3's code, which passes before E0106 exists) | the registry's `a_dependencys_own_deprecated_use_is_neither_shown_nor_counted` |
+| The note dropped from N's words | the HIR differential, N's own test and its harness test on a std copy |
+| E0107's rule 3 removed | the resolver's unit test, the resolution differential |
+| An attribute before an associated type dropped silently | the parser's unit test, the AST differential |
+| A string argument printed from its value | the formatter's test |
+| ` { ... }`, a trait impl's methods left out of the outline | the outline's unit tests and the stability snapshots |
+| The `@deprecated ` prefix left out | the outline's unit test |
+| The tag left out | the language server's unit and end-to-end tests |
+| `frem` as `fdiv` in N alone; in both | the `.ll` differential and N's emitter test; the release golden suite, the LLVM backend's `a_float_remainder_is_frem`, the driver's `.ll` test and N's emitter test |
+| `fmod` declared in every module | Cranelift's unit tests |
+| `float_rem` as `a - Math.trunc(a / b) * b` | the WASM gate's `float_remainder` (its `1e17`, `-0` and infinity lines) and the shim's test |
+| `jit::lookup` without libm | `extern_ffi_run`, `extern_libm_run`, `float_remainder_runs`, the runtime's unit test |
+| The fmod refusal removed (P1) | its unit test |
+| P3's words reverted in S0 | the parser's unit test and the AST differential |
+
+**The five equivalent** are seen by no command with std as shipped:
+S0's and N's E0011 probe and fixes' names matter only when a std body
+has an error, which std does not have, and fixes never edit std; S0's
+`probe_members` matters only for the language server's probe in a std
+file beside a program's impl, and the language server answers in a std
+file with std alone. By P5 the filter stays at all seven of S0's sites
+and six of N's, as the spec has it. **N's other two,** `find_assoc_fns`
+and `find_trait_assoc_fns` without the filter, were caught by no test
+in part 3, though N's `check` of `std_bodies_map_new` then gives E0015
+on `Map::new` inside `<std/http>`, 20 times, and of
+`std_bodies_trait_assoc` fails with E0015 on `Limits::default` there,
+the differential's dumps taking the shared path. P4's check, seen
+failing under each, catches both. **The one that must
+pass,** a reworded note, passes: the outline's tests read the same
+outline. **The one that may,** libm searched before the process,
+passes, finding the same addresses.
+
+**Verification** at the tip: `cargo fmt`, both of CI's clippy commands
+(on Rust 1.97 and 1.100), `nova fmt --check std examples selfhost` and
+1.78's `cargo check --locked --workspace` clean; no `Cargo.toml`,
+`Cargo.lock`, workflow step or std file changed; the stability snapshots
+as §6 has them.
+
+### 13. What this pull request's CI runs first
+
+No draft pull request ran, so this pull request's own CI is the first
+run of 6.3 on macOS and Windows, of `extern_ffi_run` in the Test job's
+main step on ubuntu-24.04, and of the Selfhost job's lines with the new
+cases and P4's check. Its figures are the pull request's, not this
+record's: they are in its body and its checks, and this record keeps
+§12's local ones.
+
+### 14. The rule
+
+A part both compilers have changes in both, in one pull request: the
+parser, the resolver, the type checker and the `.ll` emitter, held by
+the differential; where N's full check differs from its dumps, N's own
+tests or a probe of both compilers' `check` (§7, §12). The JIT,
+`nova doc` and the outline, the language server, the formatter and WASM
+are S0's alone. A deprecation lands by pull request with its snapshot
+diff (ADR 0064 §8); its warning is E0106's, one label at the use, never
+inside std.
+
+## Consequences
+
+- **The freeze has its remedy:** from `1.0.0` a std item that is to go
+  is marked `@deprecated("...")` and warns at each use for two minor
+  releases before a major or an edition removes it, as
+  `docs/stability.md` says.
+- **6.5 may deprecate rather than break** the handler type, when it
+  decides its handler change.
+- **6.6's `unsafe` inventory** gains `jit.rs`'s `dlopen` and `dlsym`.
+- **6.7a's error index** gains E0106 and E0107.
+- **std's bodies check alike in every program,** so the shared path
+  serves all of them, and the guard and the Selfhost job's dumps run
+  faster.
+- **Every filtered lookup a command can reach is held by a test,** N's
+  last two by P4's check; the five that none reaches keep the filter,
+  recorded as equivalent mutants (P5, §12).
+
+## References
+
+- Spec: `docs/superpowers/specs/2026-12-01-phase-6-3-before-the-freeze-design.md`,
+  with its dated amendment of 2026-12-02, and its plan,
+  `docs/superpowers/plans/2026-12-02-phase-6-3-before-the-freeze.md`
+- `docs/phase-6-plan.md` §1's P9 and P10, §4's 6.3
+- ADRs 0008 (§1, attributes), 0025 and 0037 (issue #3, as history),
+  0056 (§4, the fallback), 0058 (§5, the emitter's errors), 0061 (the
+  kept bugs), 0062 (decisions 10 and 12) and 0064 (§5, §12)
+- `nova-spec/11-PARSER.md`, `12-TYPESYSTEM.md` §8 (E0106 and E0107),
+  `14-CODEGEN.md`; `docs/stability.md`'s "Deprecation"
+- Issue #3
diff --git a/docs/phase-6-plan.md b/docs/phase-6-plan.md
index 62dd8284..f9962d5b 100644
--- a/docs/phase-6-plan.md
+++ b/docs/phase-6-plan.md
@@ -547,6 +547,33 @@ this entry's 600 to 1,000 of prose and 200 to 400 of tests. This plan's
   warning's code; whether std deprecates anything now; what the impls
   fix changes; which libm symbols the JIT lacks.
 
+**Amended 2026-12-02 (6.3, branch `claude/loving-archimedes-frtf5q-63`,
+ADR 0065; spec
+`docs/superpowers/specs/2026-12-01-phase-6-3-before-the-freeze-design.md`):**
+built in S0 and N where both have the part. `@deprecated("note")` goes
+on a public function, record, sum type, trait or constant, an inherent
+method and a trait's method; a misplaced or malformed one is E0107, from
+the resolver; each use outside the item's module is the warning E0106,
+with the note, on every backend, never inside std; the language server
+tags it and shows the note on hover, `nova doc` shows "Deprecated: note"
+and the outline prefixes the line; std deprecates nothing. The outline's
+two blind spots are closed, 67 lines added and 8 changed in 8 of std's
+snapshots. std's bodies see std's impls alone in both type checkers, and
+the fallback is gone: in the prototype's first part 88 roots took it,
+and the guard ran about 11 s faster without it. Float `%` works on every
+backend, as C's `fmod`, not only in the two `.ll` emitters (the user's
+D11, departing from this entry's scope), and on Linux the JIT finds
+libm, which fixes issue #3. By the user's rulings of 2026-12-02, the
+refusal of a float `%` beside a program's own `fmod` of another
+signature stays, a known limit (P1); one pull request, though code and
+tests are 3,813 lines added against this entry's 1,000 to 2,000 (P2);
+and two of the attribute's parse errors say "in" once (P3). Locally the
+suite passes 2,903 tests (2,860 before), `selfhost.rs` 73, and the
+bootstrap holds; of the 6.3 plan's 38 mutants, 31 are caught, five of
+them by the check the user's ruling P4 added (two by it alone), 5 are
+equivalent, as ADR 0065 records (P5), and the one that must pass and
+the one that may both pass. This plan's `path:line`s stay `4fe11d55`'s.
+
 ### 6.4 — `std/regex`
 - **Goal:** the std module P9 adds beside the client.
 - **Scope (recommended):** written in Nova, so it runs on both targets
diff --git a/nova-spec/00-MASTER-SPEC.md b/nova-spec/00-MASTER-SPEC.md
index 233acfe6..2be111b9 100644
--- a/nova-spec/00-MASTER-SPEC.md
+++ b/nova-spec/00-MASTER-SPEC.md
@@ -992,6 +992,18 @@ part of item 1's in-repository hardening, asks for reports through
 GitHub's private reporting, which the user switches on. The freeze holds
 from `1.0.0`.
 
+**Amended 2026-12-02 (branch `claude/loving-archimedes-frtf5q-63`, ADR
+0065):** item 2's freeze has its remedy
+(`docs/superpowers/specs/2026-12-01-phase-6-3-before-the-freeze-design.md`):
+`@deprecated("note")` marks a public item that is to go, each use
+outside its module gives the warning E0106, with the note, on every
+target, and `nova doc` and the language server show it, so std can
+deprecate an item for two minor releases before a major version or an
+edition removes it, as `docs/stability.md` says. Before the freeze the
+two bugs ADR 0061 kept are fixed in both compilers, std's bodies seeing
+a program's impls and float `%` failing on every backend, and so is
+issue #3: `nova run` finds libm's functions on Linux.
+
 ---
 
 ## 4. Files in This Spec Bundle
diff --git a/nova-spec/11-PARSER.md b/nova-spec/11-PARSER.md
index 46f6712a..a05b6aa4 100644
--- a/nova-spec/11-PARSER.md
+++ b/nova-spec/11-PARSER.md
@@ -328,6 +328,31 @@ index advanced before the body. A match arm that starts with a
 tuple pattern, after an arm that ended at a line break, begins a new arm by
 the newline rule above.
 
+**Amended 2026-12-02 (branch `claude/loving-archimedes-frtf5q-63`, ADR
+0065):** attributes
+(`docs/superpowers/specs/2026-12-01-phase-6-3-before-the-freeze-design.md`
+§3.1.1, §3.1.2). An argument is an identifier or a string, plain or raw,
+with no `${…}`:
+
+```ebnf
+attr_arg    = ident | STRING_LIT ;
+```
+
+The grammar's `ident "=" literal` and its other literals stay unbuilt. A
+string that interpolates is P0001, "an attribute's string cannot
+interpolate; write the note as plain text", at its `${`, and any other
+token where an argument goes is "expected identifier or string (in
+attribute arguments)"; an `@` with no name is "expected identifier (in
+attribute name)", and arguments with no `)` "expected `)` (in attribute
+arguments)". Docs and attributes, interleaved, may come before an impl's
+method, associated function and const, and before a trait's required or
+provided method, `pub` after them, as before a top-level item; before an
+associated type, a trait's or an impl's, an attribute is P0001, "an
+attribute cannot go on an associated type", and the member is parsed as
+usual. A record field, a variant and an `extern` block's function take
+docs only, as before. `FunctionSig`, a trait's required method, gains
+`attrs`, which an `extern` block's function leaves empty.
+
 ---
 
 ## 3. AST Node Definitions (Rust)
diff --git a/nova-spec/12-TYPESYSTEM.md b/nova-spec/12-TYPESYSTEM.md
index f5f0dc26..a7b19f0d 100644
--- a/nova-spec/12-TYPESYSTEM.md
+++ b/nova-spec/12-TYPESYSTEM.md
@@ -454,6 +454,26 @@ not `Hash` and `Eq`, as for `Map`, and **E0060** an `insert` or `remove`
 on an `OrderedMap`, or a `push` on a `StringBuilder`, through a binding
 that is not `mut`.
 
+**Amended 2026-12-02 (branch `claude/loving-archimedes-frtf5q-63`, ADR
+0065):** 6.3's two codes
+(`docs/superpowers/specs/2026-12-01-phase-6-3-before-the-freeze-design.md`
+§3.1.4, §3.1.5). **E0106,** a warning, from the type checker: a use of
+an item marked `@deprecated`, outside the item's own module and outside
+std's modules, "`old_add` is deprecated: use `add` instead", with one
+label, at the use, and nothing else. A use is a name written in the
+program that resolves to the item, a function, constant, record, sum,
+trait, inherent method or trait method, in any position; an `import` and
+a call the compiler writes are not uses; one warning a span. **E0107,**
+an error, from the resolver: an `@deprecated` where it cannot go, a
+second one on an item, one on an item that is not public, or one without
+exactly one non-empty string as its note, the first of these that
+applies. **std's bodies see std's impls alone** (§3.3): while a std
+module's body is checked, method and associated-function lookup skips
+the program's impls, so a program's impl on a std type neither makes one
+of std's calls ambiguous, E0015 inside std before, nor takes it over;
+the checks between impls (coherence, E0074, E0105), monomorphisation and
+the normalisation of projections still see every impl.
+
 ---
 
 ## 9. Examples — Test Cases
diff --git a/nova-spec/14-CODEGEN.md b/nova-spec/14-CODEGEN.md
index 2c601217..d2ea33d4 100644
--- a/nova-spec/14-CODEGEN.md
+++ b/nova-spec/14-CODEGEN.md
@@ -87,6 +87,18 @@ type-checks and is still refused by the emitter, an internal error in
 `build --release`. WASM's and test mode's code generation stay the Rust
 compiler's alone.
 
+**Amended 2026-12-02 (branch `claude/loving-archimedes-frtf5q-63`, ADR
+0065):** a float `%` compiles on every backend, as C's `fmod`
+(`docs/superpowers/specs/2026-12-01-phase-6-3-before-the-freeze-design.md`
+§3.4): both `.ll` emitters write `frem double`, which LLVM lowers to a
+call of `fmod` that the link resolves; Cranelift imports `fmod` only in
+a module that holds a float `%`; the WASM backend imports the shim's
+`env.float_rem`, JS's `%`, only then too. Beside a program's own
+`extern "C"` `fmod` of another signature, Cranelift refuses a float `%`,
+a known limit. The `.ll` dump's case is
+`cases/mir/ll_a_float_remainder.nova`, and no case of the differential's
+gives `(Ll error "…")` now.
+
 **Amended 2026-11-20 (branch `claude/loving-archimedes-frtf5q-55b`, ADR
 0059):** the self-hosted compiler runs `clang` as `nova build --release`
 does, on Linux and macOS: `selfhost build` writes `<out>.nova.ll` beside
````

- [ ] **Step 3: The day** (decisions 29 and 30). `bash
  "$P/exec63/redate.sh" records "$(date -u +%F)"`. Expected, `DAY` the
  commit's UTC day and `AMENDED` the day the plan's commit gave the
  spec's amendment (the same day if both commits fall on one):

  ```
  redate: the spec's amendment (docs/superpowers/specs/2026-12-01-phase-6-3-before-the-freeze-design.md): AMENDED
  redate: ADR 0065's Status (docs/adr/0065-before-the-freeze.md): DAY
  redate: the plan's 6.3 note (docs/phase-6-plan.md): DAY
  redate: ADR 0065's amendment's day (docs/adr/0065-before-the-freeze.md): AMENDED, AMENDED
  redate: the note in nova-spec/00-MASTER-SPEC.md (nova-spec/00-MASTER-SPEC.md): DAY
  redate: the note in nova-spec/11-PARSER.md (nova-spec/11-PARSER.md): DAY
  redate: the note in nova-spec/12-TYPESYSTEM.md (nova-spec/12-TYPESYSTEM.md): DAY
  redate: the note in nova-spec/14-CODEGEN.md (nova-spec/14-CODEGEN.md): DAY
  redate: the note in docs/adr/0008-attributes-and-test-isolation.md (docs/adr/0008-attributes-and-test-isolation.md): DAY
  redate: the note in docs/adr/0056-the-self-hosted-type-checker-and-the-full-hir-dump.md (docs/adr/0056-the-self-hosted-type-checker-and-the-full-hir-dump.md): DAY, DAY
  redate: the note in docs/adr/0058-the-self-hosted-ll-emitter-and-the-ll-dump.md (docs/adr/0058-the-self-hosted-ll-emitter-and-the-ll-dump.md): DAY, DAY
  redate: the note in docs/adr/0061-phase-5-boundary.md (docs/adr/0061-phase-5-boundary.md): DAY
  redate: the note in docs/adr/0064-the-stability-promise.md (docs/adr/0064-the-stability-promise.md): DAY, DAY
  redate: history in docs/adr/0065-before-the-freeze.md, /approved on (DATE) as drafted/: 2026-12-01
  redate: history in docs/adr/0065-before-the-freeze.md, /The user's decisions of (DATE), after/: 2026-12-01
  redate: history in docs/adr/0065-before-the-freeze.md, /The user's rulings of (DATE) on the prototype's (?:second|third) part/: 2026-12-02, 2026-12-02
  redate: history in docs/adr/0065-before-the-freeze.md, /Issue #3, open since (DATE):/: 2026-08-12
  redate: history in docs/phase-6-plan.md, /rulings\s+of\s+(DATE),\s+the\s+refusal/: 2026-12-02
  redate: ok
  ```

  The block carries 2026-12-02 in each place (the split's day); on
  another day the command rewrites them, and Step 4's `--check` reads
  each from its file.
- [ ] **Step 4: The checks.** Run, before the commit, each a command of
  its own (the third and fourth read a day from a file and use it in the
  same line; each tool call is a fresh shell):

  ```sh
  python3 -I "$P/exec63/cites65.py" | tail -1
  python3 -I "$P/exec63/recchk65.py" "$P/exec63/msg-63-t9.txt" | tail -2
  bash "$P/exec63/redate.sh" --check records "$(date -u +%F)" | tail -1
  D5=$(sed -n 's/^| E0107 | .*(added \([0-9-]*\), Phase 6\.3) |$/\1/p' nova-spec/12-TYPESYSTEM.md); D6=$(sed -n 's/^| E0106 | .*(added \([0-9-]*\), Phase 6\.3) |$/\1/p' nova-spec/12-TYPESYSTEM.md); echo "$D5 $D6"; bash "$P/exec63/redate.sh" --check e0107 "$D5" | tail -1; bash "$P/exec63/redate.sh" --check e0106 "$D6" | tail -1
  bash .github/scripts/release-notes.sh Unreleased CHANGELOG.md > "$P/exec63/t9-unreleased.txt"; echo "exit $? $(wc -l < "$P/exec63/t9-unreleased.txt") lines"
  git show 74da3684:CHANGELOG.md > "$P/exec63/cl-base.md"
  diff <(bash .github/scripts/release-notes.sh 0.5.0 "$P/exec63/cl-base.md") <(bash .github/scripts/release-notes.sh 0.5.0 CHANGELOG.md) && echo "0.5.0 unchanged $(bash .github/scripts/release-notes.sh 0.5.0 CHANGELOG.md | wc -l) lines"
  ```

  Expected: `cites: ok 74`; `recchk: 728 lines read, 4 hex words, 14
  branch names (the records'), 2 names built, 0 pending; files [...]`, the
  twelve records, and `recchk: ok` (the rehearsal, with the message, before
  the commit; after it, with `BASE65` Task 8's commit and no message, the
  same files give 724); `redate: ok`; Tasks 5 and 6's days and `redate:
  ok` twice; `exit 0 98 lines` (58 before: `### Added`'s three bullets,
  `### Changed`'s one and a new `### Fixed` with three); `0.5.0 unchanged
  627 lines`. The four words `recchk65.py` reads as hex are `4fe11d55`
  and `f9fba95e`, two commits on `main` the records cite, and two numbers
  it classifies (`0000000000000004` of `3.0000000000000004`, and
  `100000000000000000`, 1e17 written out). No build or test reads the
  records (decision 32): the suite does not run.
- [ ] **Step 5: Commit.** `git add -A`; `git status --short` lists one `A`
  and eleven `M`; `git commit -F "$P/exec63/msg-63-t9.txt"`; then `bash
  "$P/exec63/redate.sh" --check records "$(TZ=UTC git log -1
  --date=format-local:%Y-%m-%d --format=%ad)" | tail -1` prints `redate:
  ok` (if the day turned before the commit, Step 3 runs again and the
  commit is amended, before Task 10). `git diff --stat e87c55fa HEAD --
  . ':(exclude)docs/superpowers'` prints nothing on 2026-12-02; on another
  day the dated lines alone (the rehearsal, all on 2026-12-03: `11 files
  changed, 18 insertions(+), 18 deletions(-)`, the sixteen places and the
  two rows).

### Task 10: Verification, the mutants, the review, the PR, and the merge

**Files:** none in the repository but the review's fixes (Step 8).
Everything else under `$P/exec63/`.

- [ ] **Step 1: The scripts.** `mutants63.py`, the 38 mutants (decision
  36), and `mutrun63.py`, which runs them from the repository's root:

```sh
cat > "$P/exec63/mutants63.py" <<'NOVA_63_EOF'
"""mutants63.py: the plan's mutants (decision 36), one per entry, each a
throwaway edit of the last commit's tree that mutrun63.py makes, runs and
undoes; none is ever committed. An entry is

    (ID, what, edits, runs, expect)

edits: (path, old, new), `old` occurring exactly once in the file, else
nothing is written and the run stops. runs: (kind, filters), each kind a
command (mutrun63.py): "lib", `S --lib --bins -- FILTERS`; "int",
`S --test '[!s]*' --test 's[!e]*' -- FILTERS` under CI=1; "clang", the
same under NOVA_REQUIRE_CLANG=1 with clang-18; "sh", `SH FILTERS`.
expect: the exact set of failing tests (the IPv6 test left out), or
PASS (it must pass), MAY (it may pass, recorded either way) or EQUIV
(an equivalent mutant the user accepted, P5: it passes)."""

PASS, MAY, EQUIV = "PASS", "MAY", "EQUIV"
CHECK = "crates/nova-typeck/src/check.rs"
FIXES = "crates/nova-typeck/src/check/fixes.rs"
N_METHOD = "selfhost/src/typeck_method.nova"
N_FIXES = "selfhost/src/fixes.nova"
N_CALL = "selfhost/src/typeck_call.nova"
N_TYPECK = "selfhost/src/typeck.nova"
GUARD = "resolution_dumps::std_checked_once_dumps_what_std_checked_for_each_program_dumps"
SHARED = "check::items::tests::shared_bodies_check_what_the_full_check_does"
P4 = "n_checks_stds_bodies_beside_a_programs_impls_as_s0_does"
F = "if !self.visible_impl(k) { continue }\n"
S0_IMPLS = [("lib", "shared_bodies_check_what_the_full_check_does std_checked_once_dumps"),
            ("int", "std_bodies_keep_their_impls")]
S0_ALL = [("lib", ""), ("int", "std_bodies_keep_their_impls")]
N_IMPLS = [("sh", "the_selfhost_tests_pass n_build_and_check_answer_as_s0_does "
                  "the_hir_dumps_agree_on_std_the_corpus_and_the_cases n_checks_stds_bodies_beside_a_programs_impls")]
N_WARN = [("sh", "n_warns_at_a_roots_use_of_a_std_copys_deprecated_function_and_nowhere_in_std "
                 "the_selfhost_tests_pass the_hir_dumps_agree_on_std_the_corpus_and_the_cases")]
DEPR = [("lib", "deprecat"), ("int", "deprecat")]
OUTLINE = [("lib", "outline"), ("int", "std_public_signatures_match_their_snapshots")]
OUTLINE_ALL = {"outline::tests::a_deprecated_items_line_is_marked_and_its_page_shows_the_note",
               "outline::tests::a_page_sorts_its_items_methods_and_impls",
               "outline::tests::a_trait_impls_binding_and_methods_are_in_the_outline_alone",
               "std_public_signatures_match_their_snapshots"}
JIT = [("lib", "lookup_"), ("int", "extern_ffi_run extern_libm float_remainder_runs")]
JIT_OLD = ("    symbol(libc::RTLD_DEFAULT, &name).or_else(|| match libm() {\n        0 => None,\n"
           "        handle => symbol(handle as *mut c_void, &name),\n    })\n")

MUTANTS = [
    # F: the impls fix (spec 3.3, D10). S0's filter dropped at each of its seven sites.
    ("F1", "S0's filter dropped from resolve_method_on",
     [(CHECK, "let matches: Vec<(DefId, u32)> = self\n                    .visible_impls(self.cur_module)\n",
       "let matches: Vec<(DefId, u32)> = self\n                    .impls.iter()\n")],
     S0_IMPLS, {SHARED, GUARD, "std_bodies_keep_their_impls_runs"}),
    ("F2", "S0's filter dropped from find_inherent_method",
     [(CHECK, "fn find_inherent_method(&self, recv_ty: &Ty, head: TyHead, name: &str) -> Option<DefId> {\n"
              "        self.visible_impls(self.cur_module)\n",
       "fn find_inherent_method(&self, recv_ty: &Ty, head: TyHead, name: &str) -> Option<DefId> {\n"
       "        self.impls.iter()\n")],
     S0_IMPLS, {SHARED, GUARD}),
    ("F3", "S0's filter dropped from find_assoc_fns",
     [(CHECK, "fn find_assoc_fns(&self, head: TyHead, name: &str) -> Vec<DefId> {\n"
              "        self.visible_impls(self.cur_module)\n",
       "fn find_assoc_fns(&self, head: TyHead, name: &str) -> Vec<DefId> {\n        self.impls.iter()\n")],
     S0_IMPLS, {GUARD}),
    ("F4", "S0's filter dropped from find_trait_assoc_fns",
     [(CHECK, "            return Vec::new();\n        };\n        self.visible_impls(self.cur_module)\n"
              "            .filter(|i| i.self_head == head && i.match_args(self_ty).is_some())\n",
       "            return Vec::new();\n        };\n        self.impls.iter()\n"
       "            .filter(|i| i.self_head == head && i.match_args(self_ty).is_some())\n")],
     S0_IMPLS, {GUARD}),
    ("F5", "S0's filter dropped from the E0011 probe",
     [(CHECK, "let head_declares_it = self\n                                    .visible_impls(self.cur_module)\n",
       "let head_declares_it = self\n                                    .impls.iter()\n")],
     S0_ALL, EQUIV),
    ("F6", "S0's filter dropped from the fixes' names",
     [(FIXES, "for imp in self\n                        .visible_impls(self.cur_module)\n",
       "for imp in self\n                        .impls.iter()\n")],
     S0_ALL, EQUIV),
    ("F7", "S0's filter dropped from probe_members (both of its lookups)",
     [(CHECK, "let inherent: Vec<DefId> = self\n                        .visible_impls(from)\n",
       "let inherent: Vec<DefId> = self\n                        .impls.iter()\n"),
      (CHECK, "let traits: Vec<DefId> = self\n                        .visible_impls(from)\n",
       "let traits: Vec<DefId> = self\n                        .impls.iter()\n")],
     [("lib", ""), ("int", "complet std_bodies_keep_their_impls")], EQUIV),
    # N's filter dropped at each of its six sites. P4's check fails on F8-F11 and F15:
    # it reaches every method lookup of std's bodies, not only the two P4 named.
    ("F8", "N's filter dropped from resolve_method_on",
     [(N_METHOD, "                for k in 0..self.impls.len() {\n                    " + F,
       "                for k in 0..self.impls.len() {\n")],
     N_IMPLS, {"std_bodies_see_stds_impls_alone", "the_selfhost_tests_pass", P4}),
    ("F9", "N's filter dropped from find_inherent_method",
     [(N_METHOD, "name: String) -> Int {\n        for k in 0..self.impls.len() {\n            " + F,
       "name: String) -> Int {\n        for k in 0..self.impls.len() {\n")],
     N_IMPLS, {"std_bodies_see_stds_impls_alone", "the_selfhost_tests_pass", P4}),
    ("F10", "N's filter dropped from find_trait_assoc_fns (P4)",
     [(N_METHOD, "            None => return out\n        }\n        for k in 0..self.impls.len() {\n            " + F,
       "            None => return out\n        }\n        for k in 0..self.impls.len() {\n")],
     N_IMPLS, {P4}),
    ("F11", "N's filter dropped from find_assoc_fns (P4)",
     [(N_FIXES, "        let mut out: Vec<Int> = Vec::new()\n        for k in 0..self.impls.len() {\n            " + F,
       "        let mut out: Vec<Int> = Vec::new()\n        for k in 0..self.impls.len() {\n")],
     N_IMPLS, {P4}),
    ("F12", "N's filter dropped from the fixes' names",
     [(N_FIXES, "                        for k in 0..self.impls.len() {\n                            " + F,
       "                        for k in 0..self.impls.len() {\n")],
     N_IMPLS, EQUIV),
    ("F13", "N's filter dropped from the E0011 probe",
     [(N_CALL, "                for k in 0..self.impls.len() {\n                    " + F,
       "                for k in 0..self.impls.len() {\n")],
     N_IMPLS, EQUIV),
    ("F14", "S0's filter's test reversed",
     [(CHECK, "let in_std = self.defs.is_std_module(from);", "let in_std = !self.defs.is_std_module(from);")],
     S0_IMPLS, {SHARED, GUARD, "std_bodies_keep_their_impls_runs"}),
    ("F15", "N's filter's test reversed",
     [(N_TYPECK, "if !self.is_std_module(self.cur_module) { return true }",
       "if self.is_std_module(self.cur_module) { return true }")],
     N_IMPLS, {"a_for_loop_makes_its_hidden_locals_where_s0_does", "a_missing_or_ambiguous_method_is_reported_with_its_fix",
               "a_spliced_module_is_the_full_checks_module", "an_inherent_method_comes_before_a_trait_method_of_its_name",
               "assigning_through_an_immutable_binding_offers_mut_or_says_why_not",
               "n_build_and_check_answer_as_s0_does", P4, "std_bodies_see_stds_impls_alone",
               "the_hir_dumps_agree_on_std_the_corpus_and_the_cases", "the_selfhost_tests_pass"}),
    # D: E0106 (spec 3.1.5, D4).
    ("D1", "S0 warns inside std",
     [(CHECK, "        if self.defs.is_std_module(self.cur_module) {\n            return;\n        }\n"
              "        let item_index = match &self.defs.def(owner).kind {",
       "        if false && self.defs.is_std_module(self.cur_module) {\n            return;\n        }\n"
       "        let item_index = match &self.defs.def(owner).kind {")],
     DEPR, {"check::items::tests::std_never_warns_of_its_own_deprecated_items"}),
    ("D2", "S0 warns in the item's own module",
     [(CHECK, "if self.defs.module_of(item_index) == self.cur_module\n            || !self.deprecated_warned.insert(span)",
       "if (false && self.defs.module_of(item_index) == self.cur_module)\n            || !self.deprecated_warned.insert(span)")],
     DEPR, {"check::deprecated_tests::an_import_a_modules_own_use_and_an_undeprecated_method_do_not_warn",
            "check::deprecated_tests::each_kind_of_use_outside_the_module_warns_once_at_the_use",
            "deprecated_build_standalone", "deprecated_builds_with_its_warnings_and_runs_under_node", "deprecated_run"}),
    ("D3", "N warns inside std",
     [(N_TYPECK, "        if self.is_std_module(self.cur_module) { return }\n        let item_index = match self.kind_of(owner) {",
       "        let item_index = match self.kind_of(owner) {")],
     N_WARN, {"n_warns_at_a_roots_use_of_a_std_copys_deprecated_function_and_nowhere_in_std"}),
    ("D4", "N warns in the item's own module",
     [(N_TYPECK, "        if self.module_of(item_index) == self.cur_module { return }\n", "")],
     N_WARN, {"an_items_use_of_a_deprecated_item_warns_outside_its_module_once",
              "the_hir_dumps_agree_on_std_the_corpus_and_the_cases", "the_selfhost_tests_pass"}),
    ("D5", "S0's E0106 gains a secondary label at the item",
     [(CHECK, '            .with_primary_label(span, "deprecated"),\n        );\n    }\n\n    fn note_decl(',
       '            .with_primary_label(span, "deprecated")\n'
       '            .with_secondary_label(self.defs.def(owner).span, "declared here"),\n        );\n    }\n\n    fn note_decl(')],
     DEPR + [("sh", "the_hir_dumps_agree_on_std_the_corpus_and_the_cases")],
     {"check::deprecated_tests::an_import_a_modules_own_use_and_an_undeprecated_method_do_not_warn",
      "check::deprecated_tests::each_kind_of_use_outside_the_module_warns_once_at_the_use",
      "deprecated_build_standalone", "deprecated_builds_with_its_warnings_and_runs_under_node", "deprecated_run",
      "the_hir_dumps_agree_on_std_the_corpus_and_the_cases"}),
    ("D6", "N's E0106 drops the note",
     [(N_TYPECK, 'Diagnostic::warning("E0106", "`${d.name}` is deprecated: ${d.note}")',
       'Diagnostic::warning("E0106", "`${d.name}` is deprecated")')],
     N_WARN, {"an_items_use_of_a_deprecated_item_warns_outside_its_module_once",
              "n_warns_at_a_roots_use_of_a_std_copys_deprecated_function_and_nowhere_in_std",
              "the_hir_dumps_agree_on_std_the_corpus_and_the_cases", "the_selfhost_tests_pass"}),
    ("D7", "a registry dependency's warnings shown (not 6.3's code: the red of the hiding test)",
     [("crates/nova-driver/src/program.rs",
       "pub(crate) fn a_dependencys_warning(d: &Diagnostic, registry: &HashSet<FileId>) -> bool {\n"
       "    d.severity == Severity::Warning\n",
       "pub(crate) fn a_dependencys_warning(d: &Diagnostic, registry: &HashSet<FileId>) -> bool {\n"
       "    false && d.severity == Severity::Warning\n")],
     [("int", "dependencys_own_deprecated_use")], {"a_dependencys_own_deprecated_use_is_neither_shown_nor_counted"}),
    # A: the attribute (spec 3.1.1 to 3.1.4, D1 to D3, P3).
    ("A1", "E0107's rule 3 (a private item) removed",
     [("crates/nova-resolver/src/lib.rs", "    if !public {\n        let whom = match trait_name {",
       "    if false && !public {\n        let whom = match trait_name {")],
     [("lib", "deprecat"), ("sh", "the_resolution_dumps_agree_on_std_the_corpus_and_the_cases")],
     {"tests::deprecated_misuse_follows_the_rules_in_order", "the_resolution_dumps_agree_on_std_the_corpus_and_the_cases"}),
    ("A2", "an attribute before an associated type dropped silently",
     [("crates/nova-parser/src/grammar.rs",
       "    fn attrs_on_assoc_type(&mut self, attrs: &[Attribute]) {\n        if let Some(first) = attrs.first() {",
       "    fn attrs_on_assoc_type(&mut self, attrs: &[Attribute]) {\n"
       "        if let Some(first) = attrs.first().filter(|_| false) {")],
     [("int", "associated_type"), ("sh", "the_fixed_cases_agree")],
     {"an_attribute_before_an_associated_type_is_a_parse_error", "the_fixed_cases_agree"}),
    ("A3", "the formatter prints a string argument from its value",
     [("crates/nova-fmt/src/print/item.rs",
       "                let args: Vec<&str> = a\n                    .args\n                    .iter()\n"
       "                    .map(|x| match x {\n                        AttrArg::Ident(name) => name.value.as_str(),\n"
       "                        AttrArg::Str(text) => self.src.slice(text.span),\n                    })",
       "                let args: Vec<String> = a\n                    .args\n                    .iter()\n"
       "                    .map(|x| match x {\n                        AttrArg::Ident(name) => name.value.clone(),\n"
       "                        AttrArg::Str(text) => format!(\"\\\"{}\\\"\", text.value),\n                    })")],
     [("lib", "fmt"), ("int", "attribute")], {"an_attributes_string_comes_back_as_written"}),
    ("A4", "P3's words reverted in S0 (the doubled \"in\")",
     [("crates/nova-parser/src/grammar.rs", 'self.parse_ident("attribute name")', 'self.parse_ident("in attribute name")'),
      ("crates/nova-parser/src/grammar.rs", 'self.expect(&Token::RParen, "attribute arguments")',
       'self.expect(&Token::RParen, "in attribute arguments")')],
     [("int", "an_attributes_missing_name"), ("sh", "the_fixed_cases_agree")],
     {"an_attributes_missing_name_and_missing_paren_say_in_once", "the_fixed_cases_agree"}),
    # O: the outline, nova doc and the language server (spec 3.1.7, 3.1.8, 3.2).
    ("O1", "a provided method's line without ` { ... }`",
     [("crates/nova-doc/src/outline.rs", "let line = if m.provided {", "let line = if m.provided && false {")],
     OUTLINE, OUTLINE_ALL),
    ("O2", "a trait impl's methods left out of the outline",
     [("crates/nova-doc/src/outline.rs", "members.extend(sorted(i.methods.iter().chain(&i.trait_methods)));",
       "members.extend(sorted(i.methods.iter()));")],
     OUTLINE, OUTLINE_ALL),
    ("O3", "the `@deprecated ` prefix left out of the outline",
     [("crates/nova-doc/src/outline.rs", "    if deprecated {\n        format!(\"@deprecated {line}\")",
       "    if deprecated && false {\n        format!(\"@deprecated {line}\")")],
     OUTLINE, {"outline::tests::a_deprecated_items_line_is_marked_and_its_page_shows_the_note"}),
    ("O4", "the language server's DEPRECATED tag left out",
     [("crates/nova-lsp/src/convert.rs", '(d.code == "E0106").then(|| vec![lsp::DiagnosticTag::DEPRECATED])',
       '(d.code == "E0106-").then(|| vec![lsp::DiagnosticTag::DEPRECATED])')],
     [("lib", "e0106_is_tagged"), ("int", "e0106_is_tagged")],
     {"an_e0106_is_tagged_and_its_hover_shows_the_note", "code_action::tests::an_e0106_is_tagged_deprecated_in_both_conversions"}),
    ("O5", "a reworded note (must pass: the outline is the same)",
     [("crates/nova-doc/src/outline.rs",
       '        let site = site_of(&dir, DEPRECATING);\n        let outline = page(&site.outline(), "shapes").to_string();',
       '        let site = site_of(&dir, DEPRECATING);\n        let reworded_all = DEPRECATING\n'
       '            .replace("use `add` <now>", "call add, not this,")\n            .replace("use Pair", "Pair replaces it")\n'
       '            .replace("use bump", "bump instead")\n            .replace("use size", "size it is");\n'
       '        assert_ne!(reworded_all, DEPRECATING);\n'
       '        let outline = page(&outline_of(&dir, &reworded_all), "shapes").to_string();')],
     [("lib", "outline")], PASS),
    # R: float % (spec 3.4, D11, P1).
    ("R1", "frem as fdiv in N alone",
     [("selfhost/src/emit_ll.nova", 'OpRem => "frem"', 'OpRem => "fdiv"')],
     [("sh", "the_mir_dumps_agree_on_the_corpus_and_the_cases the_selfhost_tests_pass the_ll_dump_is_what_build_release_writes")],
     {"each_error_of_the_emitter_is_in_s0s_words", "the_mir_dumps_agree_on_the_corpus_and_the_cases",
      "the_selfhost_tests_pass"}),
    ("R2", "frem as fdiv in both emitters",
     [("selfhost/src/emit_ll.nova", 'OpRem => "frem"', 'OpRem => "fdiv"'),
      ("crates/nova-codegen-llvm/src/lib.rs", '(OperandClass::Float, Rem) => "frem",', '(OperandClass::Float, Rem) => "fdiv",')],
     [("lib", "the_ll_part_is_the_emitters_text_or_its_words_quoted"),
      ("clang", "release_golden_suite a_float_remainder_is_frem"),
      ("sh", "the_selfhost_tests_pass the_mir_dumps_agree_on_the_corpus_and_the_cases")],
     {"ll_dumps::the_ll_part_is_the_emitters_text_or_its_words_quoted", "release_golden_suite",
      "a_float_remainder_is_frem", "each_error_of_the_emitter_is_in_s0s_words", "the_selfhost_tests_pass"}),
    ("R3", "Cranelift declares fmod in every module",
     [("crates/nova-codegen-cranelift/src/lib.rs",
       "        if holds_a_float_remainder(mir) {\n            let sig = self.make_signature(&[MirTy::F64, MirTy::F64], MirTy::F64);",
       "        if holds_a_float_remainder(mir) || true {\n            let sig = self.make_signature(&[MirTy::F64, MirTy::F64], MirTy::F64);")],
     [("lib", "fmod")], {"tests::a_float_remainder_alone_imports_fmod",
                         "tests::a_float_remainder_beside_an_extern_fmod_of_another_signature_is_refused"}),
    ("R4", "WASM's float_rem as a - Math.trunc(a / b) * b",
     [("crates/nova-codegen-wasm/src/shim.rs", '"float_rem" => "  float_rem: (a, b) => a % b,\\n",',
       '"float_rem" => "  float_rem: (a, b) => a - Math.trunc(a / b) * b,\\n",')],
     [("lib", "float_rem"), ("int", "float_remainder")],
     {"gate::float_remainder", "shim::tests::float_rem_is_in_env_only_when_imported"}),
    ("R5", "the refusal of a float % beside another fmod removed (P1)",
     [("crates/nova-codegen-cranelift/src/lib.rs", "            if ext.symbol == FMOD\n                && self.runtime.contains_key(FMOD)",
       "            if false\n                && ext.symbol == FMOD\n                && self.runtime.contains_key(FMOD)")],
     [("lib", "another_signature")], {"tests::a_float_remainder_beside_an_extern_fmod_of_another_signature_is_refused"}),
    # J: issue #3 (spec 3.5, D12).
    ("J1", "jit::lookup without libm's search",
     [("crates/nova-runtime/src/jit.rs", JIT_OLD, "    symbol(libc::RTLD_DEFAULT, &name)\n")],
     JIT, {"extern_ffi_run", "extern_libm_run", "float_remainder_runs", "jit::tests::lookup_finds_libms_sqrt_and_libcs_llabs"}),
    ("J2", "libm searched before the process (may pass: the same addresses)",
     [("crates/nova-runtime/src/jit.rs", JIT_OLD,
       "    match libm() {\n        0 => None,\n        handle => symbol(handle as *mut c_void, &name),\n    }\n"
       "    .or_else(|| symbol(libc::RTLD_DEFAULT, &name))\n")],
     JIT, MAY),
]

if __name__ == "__main__":
    import sys
    ids = [m[0] for m in MUTANTS]
    assert len(ids) == len(set(ids))
    if sys.argv[1:] == ["list"]:
        for m in MUTANTS:
            print(m[0], m[1])
    else:
        print(len(MUTANTS), "mutants")
NOVA_63_EOF
```

```sh
cat > "$P/exec63/mutrun63.py" <<'NOVA_63_EOF'
#!/usr/bin/env python3
"""mutrun63.py ID... | all | --check: run the plan's mutants (mutants63.py)
at the tree's HEAD, one at a time, from the repository's root, in the
foreground (decision 36). Each mutant: the tree checked clean; its edits
made; `cargo build --locked --workspace` and its runs' test executables
built (the rebuild after applying); its runs, each under a time limit;
its files restored with `git checkout --`; the build and the executables
again (the rebuild after restoring, so that no stale `nova` reaches the
next mutant); the tree checked clean. The failing tests (each
`test NAME ... FAILED` line, the IPv6 test left out) are compared with
the expected set. `--check` only checks that each edit's old text occurs
once. Results are appended to $MUTDIR/results.txt ($EXEC/mut, $EXEC
$P/exec63 unless set), each mutant's log in $MUTDIR/ID.log; the disk is
logged before each build and run in $EXEC/logs/df.log, after TMPDIR is
emptied as `cleantmp` empties it, but only when its real path lies inside
$P's (never "", "/", "/tmp" or $P itself: then nothing is removed, and
the log says so)."""
import os, re, subprocess, sys, time
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from mutants63 import MUTANTS, PASS, MAY, EQUIV

P = os.environ["P"]
EXEC = os.environ.get("EXEC", f"{P}/exec63")
MUT = os.environ.get("MUTDIR", f"{EXEC}/mut")
T = "cargo test --locked --workspace"
INT = "--test '[!s]*' --test 's[!e]*'"
RUN = {"lib": ("NOVA_REQUIRE_NODE=1 %s --no-fail-fast --lib --bins -- " % T, f"{T} --lib --bins --no-run"),
       "int": ("CI=1 NOVA_REQUIRE_NODE=1 %s --no-fail-fast %s -- " % (T, INT), f"{T} {INT} --no-run"),
       "clang": ("CI=1 NOVA_REQUIRE_NODE=1 NOVA_REQUIRE_CLANG=1 NOVA_CLANG=clang-18 %s --no-fail-fast %s -- " % (T, INT),
                 f"{T} {INT} --no-run"),
       "sh": (f"{T} --test selfhost -- ", f"{T} --test selfhost --no-run")}


def sh(cmd, log, limit=590):
    with open(log, "a") as f:
        f.write(f"$ {cmd}\n"); f.flush()
        t = time.time()
        try:
            r = subprocess.run(["bash", "-c", cmd], stdout=f, stderr=subprocess.STDOUT, timeout=limit)
            rc = r.returncode
        except subprocess.TimeoutExpired:
            rc = "timeout"
        f.write(f"[exit {rc}, {time.time() - t:.1f} s]\n")
    return rc


def tmp_to_empty(tmp, root):
    """TMPDIR's real path if it may be emptied, else None: refused when empty, when
    it or $P resolves to "/" or "/tmp", or when it does not lie inside $P."""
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


def main():
    table = {m[0]: m for m in MUTANTS}
    args = sys.argv[1:]
    if args == ["--check"]:
        for mid, _, edits, _, _ in MUTANTS:
            edit(mid, edits)
        print(f"mutrun: the old text of each of the {len(MUTANTS)} mutants occurs once")
        return
    ids = list(table) if args == ["all"] else args
    os.makedirs(MUT, exist_ok=True)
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
                    sh(RUN[kind][0] + filters, log)
                out = open(log).read()[start:]
                failed = set(re.findall(r"^test (\S+) \.\.\. FAILED$", out, re.M))
                failed.discard("net::tests::an_ipv6_connect_parks_on_its_first_poll_and_then_establishes")
            else:
                failed = {"(the build)"}
        finally:
            subprocess.run(["git", "checkout", "--", *files], check=True)
        rebuilt = build(mid, runs, log, "after restoring")
        if expect in (PASS, EQUIV):
            verdict = ("passes, as it must" if expect == PASS else "passes: equivalent, accepted (P5)") \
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
NOVA_63_EOF
```

  Then, each a command of its own: `python3 -I "$P/exec63/mutants63.py"`
  and `python3 -I "$P/exec63/mutrun63.py" --check`. Expected: `38
  mutants`; `mutrun: the old text of each of the 38 mutants occurs once`.
- [ ] **Step 2: The suite, as CI's jobs run it.** With `export
  RUST_BACKTRACE=1` after the env file in each tool call of this step.
  The build (the disk check, `cargo build --locked --workspace`, `cargo
  test --locked --workspace --no-run`, each a command of its own), then
  `S` in three runs (prefix `s10`), with this step's labels. Expected:
  each `Finished`; `1329 1 8` (133 s), `2 0 0` and `1572 0 1` (214 s):
  `2903 1 9 116`, as at Task 7 without it; `grep -c 'Running
  tests/selfhost.rs'` 0; the replay's lowest reading 6,884 MiB, right
  after the third run, which began at 9,290 (in the first replay 6,991,
  from 9,398). Then `cleantmp`.
- [ ] **Step 3: `selfhost.rs`, fmt and clippy.** `SH >
  "$P/exec63/sh-10.txt" 2>&1` with its build, as the Conventions' block
  writes it, with this step's labels; then Task 1, Step 5's checks. Then
  Rust 1.100's clippy (decision 33), only if the first reading is at least
  9,000 MiB, each a command of its own:

  ```sh
  dfchk "Task 10 Step 3, before the 1.100 clippy"
  CARGO_TARGET_DIR="$P/exec63/target-1100" cargo +1.100.0 clippy --locked --all-targets --all-features -- -D warnings > "$P/exec63/clippy-1100-a.txt" 2>&1; echo "exit $?"; grep -c '^warning\|^error' "$P/exec63/clippy-1100-a.txt"; tail -n 1 "$P/exec63/clippy-1100-a.txt"
  CARGO_TARGET_DIR="$P/exec63/target-1100" cargo +1.100.0 clippy --locked --all-features --test selfhost -- -D warnings > "$P/exec63/clippy-1100-b.txt" 2>&1; echo "exit $?"; grep -c '^warning\|^error' "$P/exec63/clippy-1100-b.txt"; tail -n 1 "$P/exec63/clippy-1100-b.txt"
  rm -rf "${P:?}/exec63/target-1100"
  dfchk "Task 10 Step 3, after target-1100 removed"
  ```

  Expected: `SH` 73 passed, 0 failed, 3 ignored, `finished in` about 189
  s (188.72 s; 187.62 s in the first replay; 191.96 s at Task 7); fmt,
  both stable clippy commands and `nova fmt --check` clean; then `exit
  0`, `0` and `Finished` twice (56.20 s and 2.00 s; 33.90 and 1.72 s in
  the first replay; the replay's reading before was 9,286 MiB, its
  `target-1100` 410 MiB), and the reading back where it was. Under 9,000
  MiB the 1.100 clippy does not run: the ledger says so, and the pull
  request's body ticks clippy on the local stable alone (Step 9 reads
  these two files).
- [ ] **Step 4: Rust 1.78, the lock, `--release` with `clang-18`, the
  bootstrap, and the playground with its two tests.** Each a command of
  its own:

  ```sh
  dfchk "Task 10 Step 4, before the Rust 1.78 check"
  CARGO_TARGET_DIR=/dev/shm/nova-msrv-63 cargo +1.78.0 check --locked --workspace > "$P/exec63/msrv.txt" 2>&1; echo "exit $?"; grep -c '^warning' "$P/exec63/msrv.txt"; tail -n 1 "$P/exec63/msrv.txt"
  rm -rf /dev/shm/nova-msrv-63
  git diff 74da3684 HEAD -- Cargo.lock '*Cargo.toml' std | wc -l
  git diff --stat 74da3684 HEAD -- .github | tail -n 1
  cleantmp; dfchk "Task 10 Step 4, before the clang tests"
  NOVA_REQUIRE_CLANG=1 NOVA_CLANG=clang-18 S --test run_tests -- release_golden_suite deprecated_build_release > "$P/exec63/clang.txt" 2>&1; echo "exit $?"; grep '^test \|^test result' "$P/exec63/clang.txt"
  cleantmp; dfchk "Task 10 Step 4, before the bootstrap"
  NOVA_REQUIRE_CLANG=1 NOVA_CLANG=clang-18 cargo test --locked --workspace --no-fail-fast --test selfhost -- --ignored --nocapture --exact the_bootstrap_holds_s1_s2_s3 > "$P/exec63/bootstrap.txt" 2>&1; echo "exit $?"; grep '^bootstrap: S1\|^test ' "$P/exec63/bootstrap.txt"
  cleantmp; dfchk "Task 10 Step 4, before S1's golden suite"
  NOVA_REQUIRE_CLANG=1 NOVA_CLANG=clang-18 cargo test --locked --workspace --no-fail-fast --test selfhost -- --ignored --nocapture --exact s1_builds_the_golden_suite n_build_answers_as_s0_does_with_clang > "$P/exec63/s1golden.txt" 2>&1; echo "exit $?"; grep '^test \|^test result' "$P/exec63/s1golden.txt"; grep -o '^s1 golden: [0-9]* passed, [0-9]* excluded' "$P/exec63/s1golden.txt"
  dfchk "Task 10 Step 4, before the playground"
  PGW
  W=target/wasm32-unknown-unknown/playground/nova_playground.wasm; echo "raw $(stat -c %s "$W") gzip9 $(gzip -9 -c "$W" | wc -c)"
  node tools/playground/build.mjs target/wasm32-unknown-unknown/playground/nova_playground.wasm "$P/exec63/page" > "$P/exec63/pg-build.txt" 2>&1; echo "exit $?"; cat "$P/exec63/pg-build.txt"
  node tests/playground/node.mjs "$P/exec63/page" > "$P/exec63/pg-node.txt" 2>&1; echo "exit $?"; cat "$P/exec63/pg-node.txt"
  dfchk "Task 10 Step 4, before the Chromium test"
  PLAYWRIGHT_BROWSERS_PATH="${PLAYWRIGHT_BROWSERS_PATH:-/opt/pw-browsers}" node tests/browser/playground.mjs "$P/exec63/page" /opt/node-tools > "$P/exec63/pg-browser.txt" 2>&1; echo "exit $?"; cat "$P/exec63/pg-browser.txt"
  ps -eo stat=,args= | grep -v '^ *Z' | grep -c '[c]hrome'
  cleantmp; dfchk "Task 10 Step 4, the end"
  ```

  Expected: `exit 0`, `0` and `Finished` (47.55 s; 39.67 s in the first
  replay; the target under `/dev/shm`, removed after); `0` (no manifest,
  lock or std change); `1 file changed, 3 insertions(+), 3 deletions(-)`,
  `ci.yml`'s comment (§4); `exit 0`, `deprecated_build_release` and
  `release_golden_suite` `ok`, `2 passed` (23.17 s); `exit 0`, `bootstrap:
  S1 == S2 == S3, 14341152 bytes each; N's .ll the same from S0, S1 and
  S2, 13023224 bytes` (with the debug build's runtime; CI's job links the
  release one, 9,544,304 bytes on #156: a size recorded, not expected) and
  `ok` (60.62 s); `exit 0`, both `ok`, `2 passed` (74.49 s), `s1 golden:
  150 passed, 9 excluded`; `PGW` `Finished`; `raw 2136874 gzip9 672974`
  (decision 39: the base's 2,108,332 and 664,563, +1.35 % and +1.27 %;
  CI's figures are its own, decision 35); then the page, without
  `wasm-opt` (binaryen is not here), `exit 0`, `the playground's page in
  …/exec63/page: 8 files, 8 examples` and `nova_playground.wasm: 2,136,874
  bytes raw; wasm-opt not run; 673,710 bytes gzipped (zlib level 9), the
  limit 5,000,000`; the Node test, `exit 0` and its one line, `playground
  (Node v22.23.4): loaded in …`, with `depth: 42 kinds, 15 ran right at
  128, all P0002 at 129` (the replay: hello 107.6 ms, 4121.9 ms in all);
  the Chromium test, `exit 0` and its six lines: `the compiler ready … ms
  after navigation; hello world's first compile … ms` (under 2,000; the
  replay's 147 and 137.4 ms), `depth in the worker: 84 cases, no throw, 15
  kinds ran right at 128, all P0002 at 129`, the loop stopped by Stop and
  by the limit, the cap on printing, the page without its compiler saying
  so, and `101 Runs, 8 requests, all for the page's files` (31 s in the
  replay; it starts its own server and Chromium and stops both); then `0`,
  no Chrome left running (a zombie is left out). If Task 0, Step 2 found
  no Chromium where `PLAYWRIGHT_BROWSERS_PATH` points, or the test
  stops because Playwright finds no browser there, the Chromium test is
  not run here: the ledger says so, CI's Browser job alone runs it, and
  the pull request's body ticks nothing for it. The figures go in the
  ledger.
- [ ] **Step 5: The mutants** (decision 36), on the committed tree, each
  group a command of its own, its mutants' longest runs in the replay
  summing to at most 378 s, so that with half again each stays under its
  `timeout 590` (Conventions; checked by script against every run of each
  mutant, the split's and both fix passes') (`mutrun63.py` checks the
  tree clean before and after each mutant, rebuilds after applying and
  after restoring, checks the disk before each build and run, after
  emptying `TMPDIR` only if it lies inside `$P` (Global Constraints), and
  stops under 6,451 MiB; a killed group is restored as the Conventions
  say):

  ```sh
  timeout 590 python3 -I "$P/exec63/mutrun63.py" F1 F2; git status --short
  timeout 590 python3 -I "$P/exec63/mutrun63.py" F3 F4; git status --short
  timeout 590 python3 -I "$P/exec63/mutrun63.py" F5; git status --short
  timeout 590 python3 -I "$P/exec63/mutrun63.py" F6; git status --short
  timeout 590 python3 -I "$P/exec63/mutrun63.py" F7 F14; git status --short
  timeout 590 python3 -I "$P/exec63/mutrun63.py" F8 F9 F10 F11; git status --short
  timeout 590 python3 -I "$P/exec63/mutrun63.py" F12 F13 F15; git status --short
  timeout 590 python3 -I "$P/exec63/mutrun63.py" D1 D2 D3; git status --short
  timeout 590 python3 -I "$P/exec63/mutrun63.py" D4 D5 D6 D7; git status --short
  timeout 590 python3 -I "$P/exec63/mutrun63.py" A1 A2 A3 A4; git status --short
  timeout 590 python3 -I "$P/exec63/mutrun63.py" O1 O2 O3 O4 O5 R1; git status --short
  timeout 590 python3 -I "$P/exec63/mutrun63.py" R2 R3 R4; git status --short
  timeout 590 python3 -I "$P/exec63/mutrun63.py" R5 J1 J2; git status --short
  last() { awk '{last[$1] = $0} END {for (k in last) print last[k]}' "$P/exec63/mut/results.txt" | grep -c -- "$1"; }; echo "$(last 'caught, as expected') $(last 'passes: equivalent, accepted (P5)') $(last 'passes, as it must') $(last 'passes (it may)') $(awk '{print $1}' "$P/exec63/mut/results.txt" | sort -u | wc -l)"
  ```

  Expected: each mutant's line ends `rebuilt: ok; tree clean`, its verdict
  as listed below; nothing from `git status --short`; the groups' mutants'
  longest runs sum to 310, 306, 217, 216, 366, 366, 270, 318, 378, 358,
  258, 237 and 159 s; then `31 5 1 1 38`. A mutant `CAUGHT OTHERWISE` or
  `SURVIVES` is recorded in the ledger with its failing set and goes to
  the user; nothing is changed to make it pass. Then the build, each a
  command of its own: `dfchk "Task 10 Step 5, the last build"`, `cargo
  build --locked --workspace`, `cargo test --locked --workspace --no-run`
  and `git status --short`, which prints nothing. The mutants, each with
  its edit (`\n` a line break), what runs (`S` and `SH` as the Conventions
  define them; `int` under `CI=1`) and what must fail, exactly (the IPv6
  test left out), with its last run's time, all 38 at the last commit,
  `e87c55fa`: 32 in fact-check 1's fix pass and F5, F6, F7, F12, F13 and
  O5 in fact-check 2's (decision 36):

  - **F1**, S0's filter dropped from resolve_method_on (`crates/nova-typeck/src/check.rs`: `let matches: Vec<(DefId, u32)> = self\n                    .visible_impls(self.cur_module)\n` → `let matches: Vec<(DefId, u32)> = self\n                    .impls.iter()\n`); runs `S --lib --bins -- shared_bodies_check_what_the_full_check_does std_checked_once_dumps` and `CI=1 S --test '[!s]*' --test 's[!e]*' -- std_bodies_keep_their_impls`; fails: `check::items::tests::shared_bodies_check_what_the_full_check_does`, `resolution_dumps::std_checked_once_dumps_what_std_checked_for_each_program_dumps`, `std_bodies_keep_their_impls_runs` (159 s).
  - **F2**, S0's filter dropped from find_inherent_method (`crates/nova-typeck/src/check.rs`: `fn find_inherent_method(&self, recv_ty: &Ty, head: TyHead, name: &str) -> Option<DefId> {\n        self.visible_impls(self.cur_module)\n` → `fn find_inherent_method(&self, recv_ty: &Ty, head: TyHead, name: &str) -> Option<DefId> {\n        self.impls.iter()\n`); runs `S --lib --bins -- shared_bodies_check_what_the_full_check_does std_checked_once_dumps` and `CI=1 S --test '[!s]*' --test 's[!e]*' -- std_bodies_keep_their_impls`; fails: `check::items::tests::shared_bodies_check_what_the_full_check_does`, `resolution_dumps::std_checked_once_dumps_what_std_checked_for_each_program_dumps` (148 s).
  - **F3**, S0's filter dropped from find_assoc_fns (`crates/nova-typeck/src/check.rs`: `fn find_assoc_fns(&self, head: TyHead, name: &str) -> Vec<DefId> {\n        self.visible_impls(self.cur_module)\n` → `fn find_assoc_fns(&self, head: TyHead, name: &str) -> Vec<DefId> {\n        self.impls.iter()\n`); runs `S --lib --bins -- shared_bodies_check_what_the_full_check_does std_checked_once_dumps` and `CI=1 S --test '[!s]*' --test 's[!e]*' -- std_bodies_keep_their_impls`; fails: `resolution_dumps::std_checked_once_dumps_what_std_checked_for_each_program_dumps` (148 s).
  - **F4**, S0's filter dropped from find_trait_assoc_fns (`crates/nova-typeck/src/check.rs`: `            return Vec::new();\n        };\n        self.visible_impls(self.cur_module)\n            .filter(|i| i.self_head == head && i.match_args(self_ty).is_some())\n` → `            return Vec::new();\n        };\n        self.impls.iter()\n            .filter(|i| i.self_head == head && i.match_args(self_ty).is_some())\n`); runs `S --lib --bins -- shared_bodies_check_what_the_full_check_does std_checked_once_dumps` and `CI=1 S --test '[!s]*' --test 's[!e]*' -- std_bodies_keep_their_impls`; fails: `resolution_dumps::std_checked_once_dumps_what_std_checked_for_each_program_dumps` (151 s).
  - **F5**, S0's filter dropped from the E0011 probe (`crates/nova-typeck/src/check.rs`: `let head_declares_it = self\n                                    .visible_impls(self.cur_module)\n` → `let head_declares_it = self\n                                    .impls.iter()\n`); runs `S --lib --bins` and `CI=1 S --test '[!s]*' --test 's[!e]*' -- std_bodies_keep_their_impls`; fails: nothing (equivalent, as the user accepted: P5) (203 s).
  - **F6**, S0's filter dropped from the fixes' names (`crates/nova-typeck/src/check/fixes.rs`: `for imp in self\n                        .visible_impls(self.cur_module)\n` → `for imp in self\n                        .impls.iter()\n`); runs `S --lib --bins` and `CI=1 S --test '[!s]*' --test 's[!e]*' -- std_bodies_keep_their_impls`; fails: nothing (equivalent, as the user accepted: P5) (202 s).
  - **F7**, S0's filter dropped from probe_members (both of its lookups) (`crates/nova-typeck/src/check.rs`: `let inherent: Vec<DefId> = self\n                        .visible_impls(from)\n` → `let inherent: Vec<DefId> = self\n                        .impls.iter()\n`; and `crates/nova-typeck/src/check.rs`: `let traits: Vec<DefId> = self\n                        .visible_impls(from)\n` → `let traits: Vec<DefId> = self\n                        .impls.iter()\n`); runs `S --lib --bins` and `CI=1 S --test '[!s]*' --test 's[!e]*' -- complet std_bodies_keep_their_impls`; fails: nothing (equivalent, as the user accepted: P5) (205 s).
  - **F8**, N's filter dropped from resolve_method_on (`selfhost/src/typeck_method.nova`: `                for k in 0..self.impls.len() {\n                    if !self.visible_impl(k) { continue }\n` → `                for k in 0..self.impls.len() {\n`); runs `SH the_selfhost_tests_pass n_build_and_check_answer_as_s0_does the_hir_dumps_agree_on_std_the_corpus_and_the_cases n_checks_stds_bodies_beside_a_programs_impls`; fails: `n_checks_stds_bodies_beside_a_programs_impls_as_s0_does`, `std_bodies_see_stds_impls_alone`, `the_selfhost_tests_pass` (98 s).
  - **F9**, N's filter dropped from find_inherent_method (`selfhost/src/typeck_method.nova`: `name: String) -> Int {\n        for k in 0..self.impls.len() {\n            if !self.visible_impl(k) { continue }\n` → `name: String) -> Int {\n        for k in 0..self.impls.len() {\n`); runs `SH the_selfhost_tests_pass n_build_and_check_answer_as_s0_does the_hir_dumps_agree_on_std_the_corpus_and_the_cases n_checks_stds_bodies_beside_a_programs_impls`; fails: `n_checks_stds_bodies_beside_a_programs_impls_as_s0_does`, `std_bodies_see_stds_impls_alone`, `the_selfhost_tests_pass` (92 s).
  - **F10**, N's filter dropped from find_trait_assoc_fns (P4) (`selfhost/src/typeck_method.nova`: `            None => return out\n        }\n        for k in 0..self.impls.len() {\n            if !self.visible_impl(k) { continue }\n` → `            None => return out\n        }\n        for k in 0..self.impls.len() {\n`); runs `SH the_selfhost_tests_pass n_build_and_check_answer_as_s0_does the_hir_dumps_agree_on_std_the_corpus_and_the_cases n_checks_stds_bodies_beside_a_programs_impls`; fails: `n_checks_stds_bodies_beside_a_programs_impls_as_s0_does` (90 s).
  - **F11**, N's filter dropped from find_assoc_fns (P4) (`selfhost/src/fixes.nova`: `        let mut out: Vec<Int> = Vec::new()\n        for k in 0..self.impls.len() {\n            if !self.visible_impl(k) { continue }\n` → `        let mut out: Vec<Int> = Vec::new()\n        for k in 0..self.impls.len() {\n`); runs `SH the_selfhost_tests_pass n_build_and_check_answer_as_s0_does the_hir_dumps_agree_on_std_the_corpus_and_the_cases n_checks_stds_bodies_beside_a_programs_impls`; fails: `n_checks_stds_bodies_beside_a_programs_impls_as_s0_does` (86 s).
  - **F12**, N's filter dropped from the fixes' names (`selfhost/src/fixes.nova`: `                        for k in 0..self.impls.len() {\n                            if !self.visible_impl(k) { continue }\n` → `                        for k in 0..self.impls.len() {\n`); runs `SH the_selfhost_tests_pass n_build_and_check_answer_as_s0_does the_hir_dumps_agree_on_std_the_corpus_and_the_cases n_checks_stds_bodies_beside_a_programs_impls`; fails: nothing (equivalent, as the user accepted: P5) (98 s).
  - **F13**, N's filter dropped from the E0011 probe (`selfhost/src/typeck_call.nova`: `                for k in 0..self.impls.len() {\n                    if !self.visible_impl(k) { continue }\n` → `                for k in 0..self.impls.len() {\n`); runs `SH the_selfhost_tests_pass n_build_and_check_answer_as_s0_does the_hir_dumps_agree_on_std_the_corpus_and_the_cases n_checks_stds_bodies_beside_a_programs_impls`; fails: nothing (equivalent, as the user accepted: P5) (87 s).
  - **F14**, S0's filter's test reversed (`crates/nova-typeck/src/check.rs`: `let in_std = self.defs.is_std_module(from);` → `let in_std = !self.defs.is_std_module(from);`); runs `S --lib --bins -- shared_bodies_check_what_the_full_check_does std_checked_once_dumps` and `CI=1 S --test '[!s]*' --test 's[!e]*' -- std_bodies_keep_their_impls`; fails: `check::items::tests::shared_bodies_check_what_the_full_check_does`, `resolution_dumps::std_checked_once_dumps_what_std_checked_for_each_program_dumps`, `std_bodies_keep_their_impls_runs` (144 s).
  - **F15**, N's filter's test reversed (`selfhost/src/typeck.nova`: `if !self.is_std_module(self.cur_module) { return true }` → `if self.is_std_module(self.cur_module) { return true }`); runs `SH the_selfhost_tests_pass n_build_and_check_answer_as_s0_does the_hir_dumps_agree_on_std_the_corpus_and_the_cases n_checks_stds_bodies_beside_a_programs_impls`; fails: `a_for_loop_makes_its_hidden_locals_where_s0_does`, `a_missing_or_ambiguous_method_is_reported_with_its_fix`, `a_spliced_module_is_the_full_checks_module`, `an_inherent_method_comes_before_a_trait_method_of_its_name`, `assigning_through_an_immutable_binding_offers_mut_or_says_why_not`, `n_build_and_check_answer_as_s0_does`, `n_checks_stds_bodies_beside_a_programs_impls_as_s0_does`, `std_bodies_see_stds_impls_alone`, `the_hir_dumps_agree_on_std_the_corpus_and_the_cases`, `the_selfhost_tests_pass` (85 s).
  - **D1**, S0 warns inside std (`crates/nova-typeck/src/check.rs`: `        if self.defs.is_std_module(self.cur_module) {\n            return;\n        }\n        let item_index = match &self.defs.def(owner).kind {` → `        if false && self.defs.is_std_module(self.cur_module) {\n            return;\n        }\n        let item_index = match &self.defs.def(owner).kind {`); runs `S --lib --bins -- deprecat` and `CI=1 S --test '[!s]*' --test 's[!e]*' -- deprecat`; fails: `check::items::tests::std_never_warns_of_its_own_deprecated_items` (73 s).
  - **D2**, S0 warns in the item's own module (`crates/nova-typeck/src/check.rs`: `if self.defs.module_of(item_index) == self.cur_module\n            || !self.deprecated_warned.insert(span)` → `if (false && self.defs.module_of(item_index) == self.cur_module)\n            || !self.deprecated_warned.insert(span)`); runs `S --lib --bins -- deprecat` and `CI=1 S --test '[!s]*' --test 's[!e]*' -- deprecat`; fails: `check::deprecated_tests::an_import_a_modules_own_use_and_an_undeprecated_method_do_not_warn`, `check::deprecated_tests::each_kind_of_use_outside_the_module_warns_once_at_the_use`, `deprecated_build_standalone`, `deprecated_builds_with_its_warnings_and_runs_under_node`, `deprecated_run` (72 s).
  - **D3**, N warns inside std (`selfhost/src/typeck.nova`: `        if self.is_std_module(self.cur_module) { return }\n        let item_index = match self.kind_of(owner) {` → `        let item_index = match self.kind_of(owner) {`); runs `SH n_warns_at_a_roots_use_of_a_std_copys_deprecated_function_and_nowhere_in_std the_selfhost_tests_pass the_hir_dumps_agree_on_std_the_corpus_and_the_cases`; fails: `n_warns_at_a_roots_use_of_a_std_copys_deprecated_function_and_nowhere_in_std` (92 s).
  - **D4**, N warns in the item's own module (`selfhost/src/typeck.nova`: `        if self.module_of(item_index) == self.cur_module { return }\n` → nothing); runs `SH n_warns_at_a_roots_use_of_a_std_copys_deprecated_function_and_nowhere_in_std the_selfhost_tests_pass the_hir_dumps_agree_on_std_the_corpus_and_the_cases`; fails: `an_items_use_of_a_deprecated_item_warns_outside_its_module_once`, `the_hir_dumps_agree_on_std_the_corpus_and_the_cases`, `the_selfhost_tests_pass` (80 s).
  - **D5**, S0's E0106 gains a secondary label at the item (`crates/nova-typeck/src/check.rs`: the 5 lines from `            .with_primary_label(span, "deprecated"),` to `    fn note_decl(` → the 6 lines from `            .with_primary_label(span, "deprecated")` to `    fn note_decl(`); runs `S --lib --bins -- deprecat` and `CI=1 S --test '[!s]*' --test 's[!e]*' -- deprecat` and `SH the_hir_dumps_agree_on_std_the_corpus_and_the_cases`; fails: `check::deprecated_tests::an_import_a_modules_own_use_and_an_undeprecated_method_do_not_warn`, `check::deprecated_tests::each_kind_of_use_outside_the_module_warns_once_at_the_use`, `deprecated_build_standalone`, `deprecated_builds_with_its_warnings_and_runs_under_node`, `deprecated_run`, `the_hir_dumps_agree_on_std_the_corpus_and_the_cases` (169 s).
  - **D6**, N's E0106 drops the note (`selfhost/src/typeck.nova`: `` Diagnostic::warning("E0106", "`${d.name}` is deprecated: ${d.note}") `` → `` Diagnostic::warning("E0106", "`${d.name}` is deprecated") ``); runs `SH n_warns_at_a_roots_use_of_a_std_copys_deprecated_function_and_nowhere_in_std the_selfhost_tests_pass the_hir_dumps_agree_on_std_the_corpus_and_the_cases`; fails: `an_items_use_of_a_deprecated_item_warns_outside_its_module_once`, `n_warns_at_a_roots_use_of_a_std_copys_deprecated_function_and_nowhere_in_std`, `the_hir_dumps_agree_on_std_the_corpus_and_the_cases`, `the_selfhost_tests_pass` (79 s).
  - **D7**, a registry dependency's warnings shown (not 6.3's code: the red of the hiding test) (`crates/nova-driver/src/program.rs`: `pub(crate) fn a_dependencys_warning(d: &Diagnostic, registry: &HashSet<FileId>) -> bool {\n    d.severity == Severity::Warning\n` → `pub(crate) fn a_dependencys_warning(d: &Diagnostic, registry: &HashSet<FileId>) -> bool {\n    false && d.severity == Severity::Warning\n`); runs `CI=1 S --test '[!s]*' --test 's[!e]*' -- dependencys_own_deprecated_use`; fails: `a_dependencys_own_deprecated_use_is_neither_shown_nor_counted` (40 s).
  - **A1**, E0107's rule 3 (a private item) removed (`crates/nova-resolver/src/lib.rs`: `    if !public {\n        let whom = match trait_name {` → `    if false && !public {\n        let whom = match trait_name {`); runs `S --lib --bins -- deprecat` and `SH the_resolution_dumps_agree_on_std_the_corpus_and_the_cases`; fails: `tests::deprecated_misuse_follows_the_rules_in_order`, `the_resolution_dumps_agree_on_std_the_corpus_and_the_cases` (103 s).
  - **A2**, an attribute before an associated type dropped silently (`crates/nova-parser/src/grammar.rs`: `    fn attrs_on_assoc_type(&mut self, attrs: &[Attribute]) {\n        if let Some(first) = attrs.first() {` → `    fn attrs_on_assoc_type(&mut self, attrs: &[Attribute]) {\n        if let Some(first) = attrs.first().filter(|_| false) {`); runs `CI=1 S --test '[!s]*' --test 's[!e]*' -- associated_type` and `SH the_fixed_cases_agree`; fails: `an_attribute_before_an_associated_type_is_a_parse_error`, `the_fixed_cases_agree` (94 s).
  - **A3**, the formatter prints a string argument from its value (`crates/nova-fmt/src/print/item.rs`: the 7 lines from `                let args: Vec<&str> = a` to `                    })` → the 7 lines from `                let args: Vec<String> = a` to `                    })`); runs `S --lib --bins -- fmt` and `CI=1 S --test '[!s]*' --test 's[!e]*' -- attribute`; fails: `an_attributes_string_comes_back_as_written` (41 s).
  - **A4**, P3's words reverted in S0 (the doubled "in") (`crates/nova-parser/src/grammar.rs`: `self.parse_ident("attribute name")` → `self.parse_ident("in attribute name")`; and `crates/nova-parser/src/grammar.rs`: `self.expect(&Token::RParen, "attribute arguments")` → `self.expect(&Token::RParen, "in attribute arguments")`); runs `CI=1 S --test '[!s]*' --test 's[!e]*' -- an_attributes_missing_name` and `SH the_fixed_cases_agree`; fails: `an_attributes_missing_name_and_missing_paren_say_in_once`, `the_fixed_cases_agree` (95 s).
  - **O1**, a provided method's line without ` { ... }` (`crates/nova-doc/src/outline.rs`: `let line = if m.provided {` → `let line = if m.provided && false {`); runs `S --lib --bins -- outline` and `CI=1 S --test '[!s]*' --test 's[!e]*' -- std_public_signatures_match_their_snapshots`; fails: `outline::tests::a_deprecated_items_line_is_marked_and_its_page_shows_the_note`, `outline::tests::a_page_sorts_its_items_methods_and_impls`, `outline::tests::a_trait_impls_binding_and_methods_are_in_the_outline_alone`, `std_public_signatures_match_their_snapshots` (49 s).
  - **O2**, a trait impl's methods left out of the outline (`crates/nova-doc/src/outline.rs`: `members.extend(sorted(i.methods.iter().chain(&i.trait_methods)));` → `members.extend(sorted(i.methods.iter()));`); runs `S --lib --bins -- outline` and `CI=1 S --test '[!s]*' --test 's[!e]*' -- std_public_signatures_match_their_snapshots`; fails: `outline::tests::a_deprecated_items_line_is_marked_and_its_page_shows_the_note`, `outline::tests::a_page_sorts_its_items_methods_and_impls`, `outline::tests::a_trait_impls_binding_and_methods_are_in_the_outline_alone`, `std_public_signatures_match_their_snapshots` (43 s).
  - **O3**, the `@deprecated ` prefix left out of the outline (`crates/nova-doc/src/outline.rs`: `    if deprecated {\n        format!("@deprecated {line}")` → `    if deprecated && false {\n        format!("@deprecated {line}")`); runs `S --lib --bins -- outline` and `CI=1 S --test '[!s]*' --test 's[!e]*' -- std_public_signatures_match_their_snapshots`; fails: `outline::tests::a_deprecated_items_line_is_marked_and_its_page_shows_the_note` (43 s).
  - **O4**, the language server's DEPRECATED tag left out (`crates/nova-lsp/src/convert.rs`: `(d.code == "E0106").then(|| vec![lsp::DiagnosticTag::DEPRECATED])` → `(d.code == "E0106-").then(|| vec![lsp::DiagnosticTag::DEPRECATED])`); runs `S --lib --bins -- e0106_is_tagged` and `CI=1 S --test '[!s]*' --test 's[!e]*' -- e0106_is_tagged`; fails: `an_e0106_is_tagged_and_its_hover_shows_the_note`, `code_action::tests::an_e0106_is_tagged_deprecated_in_both_conversions` (39 s).
  - **O5**, a reworded note (must pass: the outline is the same) (`crates/nova-doc/src/outline.rs`: `        let site = site_of(&dir, DEPRECATING);\n        let outline = page(&site.outline(), "shapes").to_string();` → the 8 lines from `        let site = site_of(&dir, DEPRECATING);` to `        let outline = page(&outline_of(&dir, &reworded_all), "shapes").to_string();`); runs `S --lib --bins -- outline`; fails: nothing (it must pass) (27 s).
  - **R1**, frem as fdiv in N alone (`selfhost/src/emit_ll.nova`: `OpRem => "frem"` → `OpRem => "fdiv"`); runs `SH the_mir_dumps_agree_on_the_corpus_and_the_cases the_selfhost_tests_pass the_ll_dump_is_what_build_release_writes`; fails: `each_error_of_the_emitter_is_in_s0s_words`, `the_mir_dumps_agree_on_the_corpus_and_the_cases`, `the_selfhost_tests_pass` (43 s).
  - **R2**, frem as fdiv in both emitters (`selfhost/src/emit_ll.nova`: `OpRem => "frem"` → `OpRem => "fdiv"`; and `crates/nova-codegen-llvm/src/lib.rs`: `(OperandClass::Float, Rem) => "frem",` → `(OperandClass::Float, Rem) => "fdiv",`); runs `S --lib --bins -- the_ll_part_is_the_emitters_text_or_its_words_quoted` and `CI=1 NOVA_REQUIRE_CLANG=1 NOVA_CLANG=clang-18 S --test '[!s]*' --test 's[!e]*' -- release_golden_suite a_float_remainder_is_frem` and `SH the_selfhost_tests_pass the_mir_dumps_agree_on_the_corpus_and_the_cases`; fails: `a_float_remainder_is_frem`, `each_error_of_the_emitter_is_in_s0s_words`, `ll_dumps::the_ll_part_is_the_emitters_text_or_its_words_quoted`, `release_golden_suite`, `the_selfhost_tests_pass` (138 s).
  - **R3**, Cranelift declares fmod in every module (`crates/nova-codegen-cranelift/src/lib.rs`: `        if holds_a_float_remainder(mir) {\n            let sig = self.make_signature(&[MirTy::F64, MirTy::F64], MirTy::F64);` → `        if holds_a_float_remainder(mir) || true {\n            let sig = self.make_signature(&[MirTy::F64, MirTy::F64], MirTy::F64);`); runs `S --lib --bins -- fmod`; fails: `tests::a_float_remainder_alone_imports_fmod`, `tests::a_float_remainder_beside_an_extern_fmod_of_another_signature_is_refused` (30 s).
  - **R4**, WASM's float_rem as a - Math.trunc(a / b) * b (`crates/nova-codegen-wasm/src/shim.rs`: `"float_rem" => "  float_rem: (a, b) => a % b,\n",` → `"float_rem" => "  float_rem: (a, b) => a - Math.trunc(a / b) * b,\n",`); runs `S --lib --bins -- float_rem` and `CI=1 S --test '[!s]*' --test 's[!e]*' -- float_remainder`; fails: `gate::float_remainder`, `shim::tests::float_rem_is_in_env_only_when_imported` (54 s).
  - **R5**, the refusal of a float % beside another fmod removed (P1) (`crates/nova-codegen-cranelift/src/lib.rs`: `            if ext.symbol == FMOD\n                && self.runtime.contains_key(FMOD)` → `            if false\n                && ext.symbol == FMOD\n                && self.runtime.contains_key(FMOD)`); runs `S --lib --bins -- another_signature`; fails: `tests::a_float_remainder_beside_an_extern_fmod_of_another_signature_is_refused` (29 s).
  - **J1**, jit::lookup without libm's search (`crates/nova-runtime/src/jit.rs`: `    symbol(libc::RTLD_DEFAULT, &name).or_else(|| match libm() {\n        0 => None,\n        handle => symbol(handle as *mut c_void, &name),\n    })\n` → `    symbol(libc::RTLD_DEFAULT, &name)\n`); runs `S --lib --bins -- lookup_` and `CI=1 S --test '[!s]*' --test 's[!e]*' -- extern_ffi_run extern_libm float_remainder_runs`; fails: `extern_ffi_run`, `extern_libm_run`, `float_remainder_runs`, `jit::tests::lookup_finds_libms_sqrt_and_libcs_llabs` (62 s).
  - **J2**, libm searched before the process (may pass: the same addresses) (`crates/nova-runtime/src/jit.rs`: `    symbol(libc::RTLD_DEFAULT, &name).or_else(|| match libm() {\n        0 => None,\n        handle => symbol(handle as *mut c_void, &name),\n    })\n` → the 5 lines from `    match libm() {` to `    .or_else(|| symbol(libc::RTLD_DEFAULT, &name))`); runs `S --lib --bins -- lookup_` and `CI=1 S --test '[!s]*' --test 's[!e]*' -- extern_ffi_run extern_libm float_remainder_runs`; fails: nothing, or it may be caught (recorded either way) (60 s).

- [ ] **Step 6: The tree, counted.** Each a command of its own:

  ```sh
  git diff --stat 74da3684 HEAD -- . ':(exclude)docs/superpowers' | tail -n 1
  git diff --check 74da3684 HEAD -- . ':(exclude)docs/superpowers'; echo "check $?"
  git diff --stat e87c55fa HEAD -- . ':(exclude)docs/superpowers' | tail -n 1
  ```

  Expected: `124 files changed, 5299 insertions(+), 621 deletions(-)`, the
  split's last commit's (`docs/superpowers` is left out: the spec's
  amendment and this plan, whose patch blocks hold the one-space context
  lines `--check` would report); `check 0`; and nothing, or, on a day not
  2026-12-02, the dated lines alone (Task 9, Step 5).
- [ ] **Step 7: The review.** One fresh read-only reviewer (a subagent with
  no part in the work) reads the branch's diff from `74da3684`, the spec
  with its amendment, and this plan, for correctness against the spec,
  the Review Focus first: each N port against its S0 site (the parser,
  the resolver's E0107 and its order of rules, the checker's E0106 and
  where it must not warn, the impls filter's sites, `frem`); the impls
  filter against §3.3 (std's bodies alone, coherence and
  monomorphisation untouched); float `%` against §3.4 and P1 (`fmod`'s
  semantics on each backend, the refusal beside another `fmod`); the JIT's
  lookup against §3.5 (`dlopen` once, the process first, E0902 kept); the
  language server and `nova doc` against §3.1.7 and §3.1.8; the bullet
  against §3.1.10; ADR 0065, the CHANGELOG and the notes against §8 and
  rulings (a) to (d) (`main`'s commits alone, citations that resolve, each
  date the commit's, no CI run named). It writes its findings to
  `$P/exec63/review.md`, each with its place and its severity, and changes
  nothing.
- [ ] **Step 8: The review's fixes.** Each finding is fixed in the smallest
  way or answered in the ledger; every fix is test first where a test can
  show it; then what the fix touches runs again (below), and, after the
  commit, the mutants it touches. The records come before this step
  (decision 26), so a fix that changes what a record says, or moves a
  line ADR 0065 cites, brings the record (and `cites65.py`'s rows) up to
  date in the same commit; the fix commit leaves each record's day as
  Task 9 wrote it. First the commit's message, which the checks read:

```sh
cat > "$P/exec63/msg-63-fix.txt" <<'EOF'
6.3: the review's fixes

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  Then, if the fix changed a file a build reads (code, a test, a case, a
  golden or a snapshot; decision 32), the build, `S` in three runs (prefix
  `s10`, with `export RUST_BACKTRACE=1`, as in Step 2) and `SH >
  "$P/exec63/sh-10.txt" 2>&1` with its build, so that Step 9 reads the
  last runs; Task 1, Step 5's checks; and the 1.100 clippy as in Step 3
  (if the disk allows). Expected: as in Steps 2 and 3, the counts up by
  any test the fix adds, each clean. Then, before the commit, each line a
  command of its own (the first reads the records' day from ADR 0065's
  Status and uses it in the same line):

  ```sh
  D=$(sed -n 's/^Accepted (\([0-9-]*\))\. Branch .*/\1/p' docs/adr/0065-before-the-freeze.md); echo "$D"; bash "$P/exec63/redate.sh" --check records "$D" | tail -1
  D5=$(sed -n 's/^| E0107 | .*(added \([0-9-]*\), Phase 6\.3) |$/\1/p' nova-spec/12-TYPESYSTEM.md); D6=$(sed -n 's/^| E0106 | .*(added \([0-9-]*\), Phase 6\.3) |$/\1/p' nova-spec/12-TYPESYSTEM.md); echo "$D5 $D6"; bash "$P/exec63/redate.sh" --check e0107 "$D5" | tail -1; bash "$P/exec63/redate.sh" --check e0106 "$D6" | tail -1
  python3 -I "$P/exec63/cites65.py" | tail -1
  BASE65=<Task 8's commit> python3 -I "$P/exec63/recchk65.py" "$P/exec63/msg-63-fix.txt" | tail -2
  ```

  Expected: Task 9's day and `redate: ok`; Tasks 5 and 6's days and
  `redate: ok` twice; `cites: ok N` (74 if no citation was added); and
  `recchk: ok`, or, if the fix changed files outside the twelve records,
  `FAIL files: not records: [...]` naming exactly those files, any other
  `FAIL` line being on one of them (code or a document the records' rule
  does not bind), each judged in the ledger, none on a record or the
  message. Then one commit, `6.3: the review's fixes`: `git add -A`, `git
  status --short`, `git commit -F "$P/exec63/msg-63-fix.txt"`. No finding,
  no commit.

  Then the mutants the fix touches, on the committed tree:
  `mutants63.py` is brought up to date first for any mutant whose old
  text the fix changed (`mutrun63.py --check` names each one whose old
  text is not there exactly once), each change in the ledger; then
  `timeout 590 python3 -I "$P/exec63/mutrun63.py" <the mutants the fix
  touches>`, in groups as in Step 5. Expected: each as in Step 5; nothing
  to commit. The results go in the ledger and in `mut/results.txt`, whose
  last line for each mutant Step 9 counts.
- [ ] **Step 9: The pull request, on the user's word.** Write the body:

```sh
cat > "$P/exec63/pr63-body.md" <<'EOF'
## Summary

Phase 6.3, before the freeze (spec `docs/superpowers/specs/2026-12-01-phase-6-3-before-the-freeze-design.md` with its dated amendment of @AMENDED@; plan `docs/superpowers/plans/2026-12-02-phase-6-3-before-the-freeze.md`; ADR 0065). `@deprecated("note")` with the warning E0106 and the error E0107, in both compilers, the formatter, the language server and `nova doc`; the two bugs kept from earlier phases fixed, std's bodies seeing a program's impls and float `%`; and issue #3, `nova run` finding libm's functions on Linux. Fixes #3.

## Changes

- `nova-runtime`'s JIT lookup on Linux opens `libm.so.6` once and searches it after the process, so `sqrt`, `pow`, `fmod` and the rest resolve under `nova run`; a name nothing holds is still E0902. `extern_ffi_run` runs on Linux; `extern_libm` is a new golden.
- Float `%` on every backend, as C's `fmod`: LLVM's `frem` in S0's and N's `.ll` emitters, a call to `fmod` from Cranelift (refused beside a program's own `fmod` of another signature, P1), and a host import, `float_rem`, on WebAssembly; `float_remainder` is a new golden.
- The type checkers, S0 and N: while a std body is checked, method and associated-function lookup skips the program's impls; the fallback that re-checked std per program, and its trigger, go. `std_bodies_keep_their_impls` is a new golden, and a check in `selfhost.rs` compares N's lookups with S0's (P4).
- `nova-doc`'s outline shows a trait impl's associated types and methods and ends a provided method's line ` { ... }`: 8 of std's snapshots change by those lines alone.
- `@deprecated("note")` in both parsers and resolvers (E0107 for each misuse, the first rule that applies), the formatter, both type checkers (E0106 at each use outside the item's module, never in std, at an import or for a registry dependency's own uses), the language server (the `DEPRECATED` tag, the note in the hover) and `nova doc` ("Deprecated: note", the outline's `@deprecated` prefix); attributes now go on methods, an impl's constants and a trait's methods. std deprecates nothing. Two parse errors say "in" once (P3).
- `docs/stability.md`'s deprecation bullet, as the spec gives it; ADR 0065; `CHANGELOG.md`'s `[Unreleased]`; the catalog's E0106 and E0107 rows; dated notes in the Phase 6 plan, the master spec, three chapters and five ADRs.

## Testing

- [x] `cargo test --workspace` passes: `@SUITE@` (passed, failed, ignored) here, with `RUST_BACKTRACE=1`, the one failure an IPv6 test this machine cannot run. Expected on CI: `2904 0 9`, `2901 0 9` and `2878 0 9` on Linux, macOS and Windows.
- [x] `cargo test --workspace --test selfhost` passes: 73 passed, 3 ignored, in @SH@ s here.
- [x] `cargo fmt --all -- --check` passes.
- [x] `cargo clippy --all-targets --all-features -- -D warnings` passes, @CLIPPY@.
- [x] `cargo clippy --all-features --test selfhost -- -D warnings` passes.
- [x] New tests added for new functionality: 43 in the workspace (WebAssembly's test of the old refusal of a float `%` goes), 2 in `selfhost.rs`, N's own, and the differential's new cases; @MUTANTS@ mutants: @CAUGHT@ caught, each by exactly its expected tests, @EQUIV@ equivalent as the user accepted (P5), and @PASSING@ passing as they must or may (the plan's decision 36).
- [x] CHANGELOG.md updated.
- Rust 1.78: `cargo check --locked --workspace` is clean; no `Cargo.toml` or `Cargo.lock` change and no new crate. With `clang-18`: `--release`'s golden suite and `deprecated/`, the bootstrap (S1 == S2 == S3) and S1's golden suite pass.

## Stability

- [ ] Changes nothing the stability promise covers
- [ ] Changes std's public API or a command's `--help`: the snapshots are updated, and the diff is meant
- [ ] Needs an RFC (docs/rfcs/README.md): RFC ____
- [ ] Breaks the promise, or is an exception: recorded in CHANGELOG.md and an ADR

None applies as written: std's public API and every `--help` are unchanged, and the stability snapshots change by the outline's new lines alone (8 of std's pages); `@deprecated` and E0106 are additions, and `docs/stability.md`'s deprecation bullet is the approved spec's text. The promise takes effect at `1.0.0`.

## Phase Gate Criteria

Phase 6.3's gate (spec §12). Run here, on Linux: `float_remainder`, `std_bodies_keep_their_impls`, `extern_libm` and `deprecated/` pass under `run`, `build` and `--release` (with `clang-18`), the first and the last under `--target wasm` too; the differential holds with the new cases and the name fuzzer's E0107, and the bootstrap holds; `extern_ffi_run` runs `sqrt` under `nova run`; D1 to D14 as the spec has them; no new crate, CI job, tool, rustup target or `Cargo.lock` change; fmt, Clippy, Rust 1.78's check and the playground's tests; ADR 0065 and the notes. For this pull request's CI to show, not yet run: the suite and the differential on macOS and Windows, `extern_ffi_run` in the Test job's main step on ubuntu-24.04, the Selfhost job's times, the MSRV job, the package gate and the Playground job's optimised size. Issue #3 closes with the merge.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  Then its figures, from this branch's last runs (Steps 2, 3 and 5, or
  Step 8's if it ran them again), all in one tool call, since the
  variables live in its shell alone (a variable set in one call is empty
  in the next, and the placeholders would be filled with nothing):

  ```sh
  suite=$(cat "$P/exec63/s10-a.txt" "$P/exec63/s10-b.txt" "$P/exec63/s10-c.txt" | grep '^test result' | awk '{p += $4; f += $6; i += $8} END {print p, f, i}')
  sh=$(grep -ho 'finished in [0-9.]*s' "$P/exec63/sh-10.txt" | sed 's/finished in //; s/s$//')
  amended=$(sed -n 's/^## Amendment (\([0-9-]*\))$/\1/p' docs/superpowers/specs/2026-12-01-phase-6-3-before-the-freeze-design.md)
  clippy="on the local stable"; tail -n 1 "$P/exec63/clippy-1100-a.txt" 2>/dev/null | grep -q Finished && tail -n 1 "$P/exec63/clippy-1100-b.txt" 2>/dev/null | grep -q Finished && clippy="$clippy and on Rust 1.100"
  last() { awk '{last[$1] = $0} END {for (k in last) print last[k]}' "$P/exec63/mut/results.txt" | grep -c -- "$1"; }
  caught=$(last 'caught, as expected'); equiv=$(last 'passes: equivalent, accepted (P5)'); passing=$(( $(last 'passes, as it must') + $(last 'passes (it may)') ))
  echo "suite '$suite'; selfhost '$sh'; amended '$amended'; clippy '$clippy'; mutants $((caught + equiv + passing)), caught $caught, equivalent $equiv, passing $passing"
  sed -i "s/@SUITE@/$suite/; s/@SH@/$sh/; s/@AMENDED@/$amended/; s/@CLIPPY@/$clippy/; s/@MUTANTS@/$((caught + equiv + passing))/; s/@CAUGHT@/$caught/; s/@EQUIV@/$equiv/; s/@PASSING@/$passing/" "$P/exec63/pr63-body.md"
  grep -c '@[A-Z_]*@' "$P/exec63/pr63-body.md"
  grep -cE '`[0-9]+ [0-9]+ [0-9]+` \(passed|3 ignored, in [0-9.]+ s here|amendment of 20[0-9]{2}-[0-9]{2}-[0-9]{2};|; [1-9][0-9]* mutants: [1-9][0-9]* caught' "$P/exec63/pr63-body.md"
  ```

  Expected: `suite '2903 1 9'; selfhost '188.72'; amended '<the plan's
  commit's day>'; clippy 'on the local stable and on Rust 1.100'; mutants
  38, caught 31, equivalent 5, passing 2`, or this run's own figures,
  none empty; then `0` (no placeholder left) and `4` (the four lines hold
  values where the placeholders were; an empty variable fails this
  count). Any other count: the body is written again from its
  here-document and this block run again, in one tool call. If Step 8
  added tests, the "Expected on CI" counts and the new tests' line are
  brought up to date first, and recorded in the ledger. If Step 4's
  Chromium test did not run here, the body names it among what CI is to
  show, not what ran here, each a command of its own:

  ```sh
  sed -i "s/Rust 1.78's check and the playground's tests;/Rust 1.78's check and the playground's Node test;/; s/ and the Playground job's optimised size\./, the Playground job's optimised size and the Browser job's Chromium test./" "$P/exec63/pr63-body.md"
  grep -c "playground's Node test;\|Browser job's Chromium test\." "$P/exec63/pr63-body.md"
  ```

  Expected: nothing, then `1` (both on the one line). Check it: no
  local path (`grep -c '/tmp\|/home\|exec63' "$P/exec63/pr63-body.md"`
  prints 0), no person, no model identifier, `Fixes #3` once, the last
  three lines as written.

  Then the main session asks the user for the push and the pull request,
  with the branch's head and the figures. **Stop here until the user
  answers.** On their word, each a command of its own:

  ```sh
  git push -u origin claude/loving-archimedes-frtf5q-63
  gh api -X POST 'repos/{owner}/{repo}/pulls' -f title='Phase 6.3: before the freeze (`@deprecated`, the two kept bugs and issue #3)' -f head=claude/loving-archimedes-frtf5q-63 -f base=main -F body=@"$P/exec63/pr63-body.md" --jq '.number, .html_url, .head.sha, .draft'
  gh api 'repos/{owner}/{repo}/pulls/<n>' --jq .body > "$P/exec63/pr63-body-back.md"; diff "$P/exec63/pr63-body.md" "$P/exec63/pr63-body-back.md" > "$P/exec63/pr63-body-diff.txt"; echo "diff $?"; tail -n 3 "$P/exec63/pr63-body-back.md"
  gh api 'repos/{owner}/{repo}' --jq '.owner.login, .name'
  ```

  The push is retried with backoff on a network error (2, 4, 8, 16 s,
  four times). Expected: the pull request's number and address, the
  head's 40 hex digits (`git rev-parse HEAD`'s) and `false` (not a
  draft); `diff 0` and the body's last three lines as written. If the
  server changed the body's end (decision 37): `gh api -X PATCH
  'repos/{owner}/{repo}/pulls/<n>' -F body=@"$P/exec63/pr63-body.md"
  --jq .number` once, the read-back and `diff` again, and the main
  session tells the user what the body ends with, whatever it is; no
  more sends. Then `subscribe_pr_activity` with the owner and the
  repository the last command printed, and the number. A 403 from the
  proxy on any of these is a denial: the main session tells the user and
  stops.
- [ ] **Step 10: CI on the pull request.** When the runs finish (the
  subscription wakes the session), the main session finds CI's run for
  the head and its jobs, and that no Release run exists for the head
  (Conventions); the helper (Conventions), given the run's id and its
  jobs' ids, writes `$P/exec63/ci-<run>.txt`. Expected (decision 35):
  - **CI: 20 jobs, all green.** Test: `2904/0/9`, `2901/0/9` and
    `2878/0/9` on Linux, macOS and Windows (#156's `2861/0/10`,
    `2861/0/9` and `2838/0/9`), 116 `test result:` lines each; the
    advisory `--ignored` step runs 9 tests on Linux (macOS's three GC
    tests may fail there, as on #156: advisory). Selfhost: 73, 71 and 67
    passed, 3 ignored, `selfhost.rs` under 80, 100 and 110 s (about 51
    to 55, 78 to 81 and 72 to 80 s expected). The lines are this plan's
    budgets, which CI does not enforce (the job stays green past one): a
    time past its line goes to the user as decision 35 says, with the
    pull request's three times, `main`'s last and the local `SH`, 6.2's
    choice offered first (accept it, record it in the ledger, and look
    again at `main`'s run), then the alternatives; nothing changes in CI
    without the user's word. The bootstrap step: S1 == S2 ==
    S3, its size recorded (9,544,304 bytes each on #156), N's `.ll` the
    same from each.
  - **Playground:** about 2,134,000 bytes raw, 1,956,000 optimised and
    666,500 gzipped, under the 5,000,000-byte limit; under Node, `depth:
    42 kinds, 15 ran right at 128, all P0002 at 129`; in Chromium, hello
    world's first compile under 2,000 ms, which the test checks, and the
    compiler's ready time, which has no limit, recorded; `84 cases, no
    throw`; 101 Runs (each as on #156 and in Step 4 here).
  - **MSRV (1.78):** the workspace's check and `nova-playground`'s wasm32
    check, each with no warning; the `rust-cache` post step's error under
    cargo 1.78 recorded, not a failure, if it appears; it did not on #156
    or `main`'s run.
  - **Release:** no run.
  - **The first run of 6.3 on macOS and Windows:** the JIT's lookup is
    Linux's alone, so `float_remainder` and `extern_libm` run there
    through the C runtime's own `fmod` and libm's functions. A failure on
    either system, or any other difference from these figures: the helper
    copies the failing test's output into the summary; the main session
    reports it to the user, and a fix waits for their word: a forward
    commit, test first, as in Step 8, the records brought up to date in
    the same commit. Its message first, then its subject set to what it
    fixes in place of the angle brackets' words, each a command of its
    own:

```sh
cat > "$P/exec63/msg-63-ci.txt" <<'EOF'
6.3: <what this pull request's CI showed, fixed>

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

    `sed -i '1s/<.*>/WORDS/' "$P/exec63/msg-63-ci.txt"` with the subject's
    words, which hold no `/`, `&` or backslash (`sed` would read each as
    its own), then `head -n 1 "$P/exec63/msg-63-ci.txt" | grep -c '[<>]'`,
    which prints `0` (it catches the rest: a `/` stops the `sed` and an
    `&` puts the angle brackets back, either way `1`), and `head -n 1
    "$P/exec63/msg-63-ci.txt"`, the subject as meant. Then, before the
    commit, what runs again, each with this step's labels: always
    `cargo fmt --all -- --check` and both clippy commands (Task 1, Step
    5); for a change to a crate's code or tests, the build and the tests
    of the crates it changes, the whole `S` in three runs (prefix `s10`,
    `RUST_BACKTRACE=1`), which holds them; `SH` with its build if it
    touches `selfhost/` or the differential (`selfhost.rs` and its
    cases); `nova fmt --check std examples selfhost` if it touches a
    `.nova` file; Step 8's four record checks if it touches a record
    (`BASE65` the commit before the fix); and the mutants whose files it
    changes, after the commit, as in Step 8. Then `git add -A`, `git
    status --short`, `git commit -F "$P/exec63/msg-63-ci.txt"`, the push
    on the user's word, and this step again.

  The figures go in the ledger.
- [ ] **Step 11: The merge, on the user's word.**
  - The main session asks the user to merge, with CI's figures and
    anything past a line (a Selfhost time over its line asked as decision
    35 says, 6.2's choice first). **Stop here until the user answers.**
  - **Has `main` moved?** `git fetch origin main` (retried with backoff),
    then `git rev-parse origin/main`, which must print
    `f9fba95e44fe0f3ebcb65288f385f937cb0ead1f`, the spec commit's parent.
    If it prints another, `main` moved: stop, and the main session asks
    the user, with `git log --oneline f9fba95e..origin/main`; nothing is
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
    f9fba95e..origin/main` lists the pull request's commits (the spec's
    approval, this plan's, Tasks 1 to 9's, and the review's fixes if
    any), each with a new hash; `main`'s hashes go in the ledger. Issue
    #3: `gh api 'repos/{owner}/{repo}/issues/3' --jq '.state,
    .state_reason'` prints `closed` and `completed`; the main session
    tells the user it closed with the merge.
  - **If a fetch is refused** (by a permission or safety rule, or a
    network error after the retries), read only: `gh api
    'repos/{owner}/{repo}/commits/main' --jq '.sha, .commit.tree.sha'`
    gives `main`'s head and its tree, which stand for `origin/main` in the
    checks above (before the merge, its head against `f9fba95e`; after
    it, its tree against `git rev-parse 'HEAD^{tree}'`). Record the
    refusal and the comparison in the ledger.

## After the merge

### Task 11: `main`'s CI, the checks on `main`, and 6.3's gate

- [ ] **Step 1: `main`'s CI.** Arm a check-in (`send_later`, about 11
  minutes, the time `main`'s run after #156 took; Conventions); when it
  fires, find `main`'s CI run for the merged head
  (Conventions: the runs of `ci.yml` with `branch=main&event=push`, the
  one whose `head_sha` is `main`'s head after Task 10, Step 11), read its
  `status` and `conclusion`, and arm another check-in if it is not
  `completed`. It is accepted by its conclusion, `success`, and its tree:
  `git diff --stat HEAD origin/main` prints nothing (the rebase changes
  the commits' hashes, not the tree), or, if the fetch was refused, the
  tree of `gh api 'repos/{owner}/{repo}/commits/<its head_sha>' --jq
  .commit.tree.sha` is `git rev-parse 'HEAD^{tree}'`. The helper
  summarises its logs as for Task 10, Step 10; the figures go in the
  ledger, each against Task 10, Step 10's (the same counts, the times
  under their lines). A Selfhost time over its line on `main`'s run goes
  to the user as decision 35 says (the lines are this plan's budgets,
  which CI does not enforce), 6.2's choice offered first: accept it,
  record it in the ledger, and look again at the next run; nothing
  changes in CI without the user's word.
- [ ] **Step 2: The checks on `main`.** On a detached `origin/main` (`git
  checkout --detach origin/main`, then back to the branch; if the fetch
  was refused, on the branch itself, whose tree Step 1 found to be
  `main`'s), each a command of its own:

  ```sh
  dfchk "Task 11 Step 2, before the build"
  cargo build --locked --workspace
  cargo test --locked --workspace --no-run
  cleantmp; dfchk "Task 11 Step 2, before the gate's cases"
  S --test run_tests --test wasm_tests -- float_remainder std_bodies_keep_their_impls extern_libm extern_ffi_run deprecated > "$P/exec63/main-gate.txt" 2>&1; echo "exit $?"; grep '^test result' "$P/exec63/main-gate.txt" | awk '{p += $4; f += $6; i += $8; n += 1} END {print p, f, i, n}'
  cleantmp; NOVA_REQUIRE_CLANG=1 NOVA_CLANG=clang-18 S --test run_tests -- release_golden_suite deprecated_build_release > "$P/exec63/main-clang.txt" 2>&1; echo "exit $?"; grep '^test result' "$P/exec63/main-clang.txt"
  python3 -I "$P/exec63/cites65.py" | tail -1
  git status --short
  ```

  and the first two lines of Task 10, Step 8's checks (three `redate.sh
  --check` runs). Expected:
  each `Finished`; `exit 0` and `10 0 0 2` (the replay at the split's
  last commit, 11 s: `float_remainder_runs`, `gate::float_remainder`,
  `std_bodies_keep_their_impls_runs`, `extern_libm_run`,
  `extern_libm_build_standalone`, `extern_ffi_run`, `deprecated_run`,
  `deprecated_build_standalone`, `deprecated_build_release` and
  `deprecated_builds_with_its_warnings_and_runs_under_node`); `exit 0`
  and `2 passed`; `cites: ok 74` (or Task 10, Step 8's count); nothing
  from `git status --short`; and `redate: ok` each. Then back to the
  branch, and `cleantmp`.
- [ ] **Step 3: The gate** (spec §12), for the user, item by item, from the
  ledger: merged by rebase on their word, CI green on the pull request and
  on `main`'s merged commit; the plan's gate (the four cases under `run`,
  `build` and `--release` with `clang-18`, the first and the last under
  `--target wasm`; the differential on three systems with the new cases
  and the name fuzzer's E0107; the bootstrap; `extern_ffi_run` in the
  Test job's main step on Linux); what D1 to D14 add (E0107 and E0106 as
  the mutants showed, the tag and the hover, the page and the outline, no
  std deprecation, the snapshots, the fallback gone, float `%` on three
  backends, libm on Linux and issue #3 closed by the merge, one pull
  request, the bullet); no new crate, CI job, tool, rustup target or
  `Cargo.lock` change; fmt, Clippy, MSRV 1.78 and the package gate; the
  Selfhost job within its lines, or as the user ruled; ADR 0065 and the
  notes merged. Then 6.4 waits for the user's word.
