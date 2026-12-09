# Phase 6.5a, the HTTP client over plain HTTP and handlers that await, Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use
superpowers:subagent-driven-development (recommended) or
superpowers:executing-plans to implement this plan task-by-task. Steps use
checkbox (`- [ ]`) syntax for tracking.

**Goal:** the first half of the Phase 6 plan's 6.5
(`docs/phase-6-plan.md:638-663`), as the spec has it and the user split
it (H1): in `std/http`, native only, handlers that await, `fn(Request) ->
Future<Response>`, which the server awaits under the request's one
10-second deadline, every handler site moved and the old form E0010; the
client, `get`, `post` and `ClientRequest`, over plain HTTP, returning the
server's own `Response` with `json_body`, its redirects, one deadline of
30 s, a head of 64 KiB and 100 headers and a body of 10 MiB by default;
two runtime functions in S0's and N's tables, `net_connect_timeout`,
whose connect looks a host name up on a thread of the runtime's and tries
every address (for `std/net`'s `connect` too), and `http_parse_response`,
the response head over `httparse`; `HttpErrorKind`'s seven new kinds,
`Timeout` among them; six goldens, the deadline and abandoned-send tests,
the runtime's unit tests and the differential's new cases;
`nova-spec/20-STDLIB.md` §6's dated amendment; ADR 0067 and the dated
notes. No new crate, feature, job, tool or rustup target; no
`Cargo.toml`, `Cargo.lock` or workflow change. After the merge, on the
user's word: `main`'s CI, the checks on `main`, and spec §12's gate; then
6.5b waits for the user's word.

**Architecture** (S0 is the Rust compiler under `crates/`, N the Nova
compiler under `selfhost/`, std `std/`, the runtime
`crates/nova-runtime/`; S0's and N's tables change in one commit):
- **Task 1, handlers that await:** `std/http/lib.nova` (the six handler
  types, `pub async fn dispatch`, `serve`'s private `answered` under the
  deadline, the docs and their examples), `std/ui/ssr/lib.nova`, example
  03 and the blog moved; the four server goldens moved, their output
  unchanged; `a_synchronous_handler_is_e0010` and
  `http_handler_deadline`'s server half; the check and MIR cases; the
  snapshot.
- **Task 2, name lookups and `net_connect_timeout`:**
  `crates/nova-runtime/src/resolve.rs` (new), `net.rs`'s one state machine
  for both connects, `task.rs`'s `stage_deadline_park`, the builtin in
  S0's places and N's seven tables, `std/net`'s docs, ten unit tests, the
  harvested case, one `LL_UNREACHABLE` entry.
- **Task 3, `http_parse_response`:** `http.rs`'s twin of the request
  parser, its tables in S0 and N, seven unit tests, the second entry.
- **Task 4, the client:** URLs, `ClientRequest`, `get`, `post`, the
  exchange and framing, `json_body`, the seven kinds, the docs;
  `http_client_api`, `http_client_framing` (with part 4b's split head),
  `http_client_timeouts`, `http_client_large`, `http_abandoned_send`; the
  three old goldens' `kind_name` arms; two cases; the snapshot; both
  `LL_UNREACHABLE` entries removed.
- **Task 5, redirects:** `http_client_redirects` (with its servers'
  `Map`).
- **Task 6, a handler that awaits the client:** `http_handler_awaits`,
  the gate's case, and `http_handler_deadline` whole; tests alone, their
  code being Task 4's.
- **Task 7:** `nova-spec/20-STDLIB.md` §6's dated amendment and §1's
  note, `nova-spec/60-EXAMPLES.md`'s note.
- **Task 8, the records:** ADR 0067 (new), `CHANGELOG.md`'s
  `[Unreleased]`, the Phase 6 plan's note, the master spec's, and dated
  notes in ADRs 0009, 0013, 0019, 0046 (two) and 0047.

**Tech Stack:**
- Nova for std and the goldens; Rust (MSRV 1.78, edition 2021) for the
  runtime, the tables and the tests; `httparse` 1.10.1 as `Cargo.lock`
  holds it; `std::thread`, `std::sync::Mutex` and `AtomicUsize` for the
  lookup thread.
- Python 3 for this plan's checks; Node 22 for the playground's tests;
  `clang-18` for the `--release` tests and the bootstrap; Playwright's
  Chromium for the playground's and the blog's browser tests.
- **No `Cargo.toml` or `Cargo.lock` line changes (H1); no new crate,
  feature or package; no workflow change.**

**Spec:**
`docs/superpowers/specs/2026-12-08-phase-6-5a-the-http-client-and-handlers-that-await-design.md`,
approved by the user on 2026-12-08 with H13 and H14 applied (`0e2fbc7a`),
with its dated amendment, which this plan's commit appends, dated that
commit's day (decision 33).
- Read its header, §1 to §12, and the amendment, before Task 1.
- The user's decisions are decisions 1 to 14 here (H1 to H14), the
  approval decision 15 and the ruling on the Selfhost figures, H15,
  decision 16; the main session's rulings (a) to (g) on the prototype and
  the split, of 2026-12-09, are decisions 17 to 23.

**Base:** `0e2fbc7a` ("docs: the Phase 6.5a spec is approved"), `main`
`a60cfacb` ("6.4: the review's fixes", #158) and the spec's commit, whose
whole suite gives `2922 1 9` here (117 `test result:` lines, the IPv6
test the only failure) and `selfhost.rs` 73 apart. The branch is
`claude/loving-archimedes-frtf5q-65a`, at `0e2fbc7a`, then this plan's
commit (decision 33).

**Checked on 2026-12-09, before execution:**
- **A prototype built 6.5a whole** on a local branch from `0e2fbc7a`,
  never pushed: part 1 `6db4e806` (handlers that await); part 2
  `9c456241` (name lookups and `net_connect_timeout`) and `25c4f8b6`
  (`http_parse_response`); part 3a `e77c2bc5` (the client); part 3b
  `f1df3091` (redirects) and `eb83e8db` (a handler that awaits the
  client); part 4a its measurements and the mutants, no commit; part 4b
  `f0a4824a` (three test fixes), `debf38e3` (the docs) and `b3ef8634`
  (ADR 0067 and the notes). Then the main session's rulings, forward:
  `78b3e3d3` (each record's own date the placeholder `2026-12-..`,
  ruling (a)), `cdb14df1` (ADR 0067 §14 names the Selfhost lines under
  H15, ruling (b)) and `a49e27e0` (ADR 0067 names this plan's path,
  ruling (c)); rulings (d) to (g) are the split's and the plan's
  (decisions 20 to 23). Then the split's and the replay's fixes,
  forward, records alone (decision 25): `5273bbd9` (the code's size as
  this plan's Tasks 1 to 6 give it, 5,795 lines, in ADR 0067 and the
  Phase 6 plan's note) and `64884126` (ADR 0067 cites the Phase 6 plan's
  6.5 entry to its last line, `:638-663`); then the plan's first
  fact-check's, `976c73a4` (ADR 0067 §12 gives the fifteen mutants that
  fact-check added and what they show, and §14 the Browser job's
  Lighthouse gate); then its second fact-check's, `8180f0ae` (ADR 0067
  §12 accounts for every new case under N's seven edits, the WASM case
  among them), the fixed tip.
- **The split** (decisions 24 to 27): a local branch from `0e2fbc7a`, one
  commit a patch, thirteen patches: Task 1 `bf51a752` (tests),
  `c27e417f` (code); Task 2 `827288ed`, `92b7fde4`; Task 3 `a449bd39`,
  `0ef142df`; Task 4 `0472fd4d`, `a77b4729`; Task 5 `47290265`,
  `c02c85dc`; Task 6 `66fa4cf7` (tests alone); Task 7 `54068b11`; Task 8
  `bd7255e8`, made again from each fixed tip (`3dbe6d4a` before the
  first fact-check, `b8990e71` before the second), Tasks 1 to 7 kept. Its
  last tree is `8180f0ae`'s (`git diff 8180f0ae` prints nothing); every
  patch
  applies with plain `git apply`, in order, on `0e2fbc7a`, printing
  nothing, each applied tree its commit's; no added line holds trailing
  whitespace, a CR or a backslash-u escape. 64 files, 7,052 lines added,
  573 removed; no `Cargo.toml` or `Cargo.lock` line. The prototype's
  test fixes and docs commit are folded into the items they belong to
  (ruling (d), decision 20).
- **The replay,** each step as written here, under the process limit:
  each tests patch failed as its Step 2 records, or, where a test cannot
  fail before its code, passed as its Step 2 says and decision 26
  explains; each code patch passed the whole suite in three runs (`S`:
  `2924 1 9` at Task 1, `2934 1 9` at Task 2, `2941 1 9` at Task 3,
  `2946 1 9` at Task 4, `2947 1 9` at Task 5, `2948 1 9` at Task 6, 117
  result lines each, the IPv6 test the one failure), `selfhost.rs` apart
  (`SH`: 73 passed each time, in 150 to 245 s), `cargo fmt`, both clippy
  commands on the local stable (1.97) and `nova fmt --check std examples
  selfhost`; Task 7's amendment by `claims67.py`, failing before its
  patch and passing after, and its dates by `redate.sh`; Task 8's records
  by their checks. The container restarted once, during Task 6's first
  run, which was run again from its build; the machine ran slower after
  it (`SH` 238 to 245 s where it had been 150 to 158).
- **At the last commit** (Task 9; run at `3dbe6d4a`, whose code, tests
  and every file a build reads `b8990e71` and `bd7255e8` keep, their Task
  8 adding to ADR 0067 alone): the suite with
  `RUST_BACKTRACE=1` exported, `2948 1 9` (`1347 1 8`, `2 0 0`, `1599 0
  1` in 174, 2 and 319 s, 117 result lines); `selfhost.rs` 73 passed in
  244.63 s; fmt and both clippy commands clean on 1.97 and on 1.100.0
  (58 s and 2 s, its target 413 MiB, removed); the Playground job's
  wasm32 clippy clean (8 s); Rust 1.78's `cargo check --locked
  --workspace` under `-D warnings` clean in 49 s; CI's `clang-18` command
  (`s1_builds_the_golden_suite` and `n_build_answers_as_s0_does_with_clang`)
  2 passed, 108.89 s, and with `--nocapture` "s1 golden: 164 passed, 9
  excluded"; `release_golden_suite` passed, "release golden: 164
  passed, 9 excluded"; the bootstrap S1 == S2 == S3, 14,882,824 bytes
  each here (the debug runtime), N's `.ll` 13,035,726 bytes, 62.13 s;
  `blog.mjs` in Chromium passed (8 s); `ssr.mjs` failed at
  `ssr.mjs:173`, "route.continue: Route is already handled!", under the
  installed Playwright 1.63, as the prototype found it fail at the base
  too, and left its server running, stopped by hand (decision 41); no
  `Cargo.toml`, `Cargo.lock` or workflow change since `0e2fbc7a`.
- **`selfhost.rs`, base and tip** (H11, H15; ruling (e), decision 21):
  four runs each, interleaved as the prototype's part 4a ran them (base,
  tip, base, tip, base, tip, tip, base), each after its checkout and
  builds: 225.60, 224.02, 235.04 and 238.21 s at the base, 242.56,
  248.18, 267.74 and 269.27 s at the tip, the medians 230.32 and 257.96
  s, ×1.120 (the pairs +7.5% to +13.9%); part 4a's: +13.7%.
- **The check cost** (H11, decision 39), at the last commit beside the
  base's own binaries, interleaved: S0's `nova check` of hello world
  0.159 and 0.158 s at the base, 0.173 and 0.175 s at the tip (two sets of
  21 runs, medians); N's 0.830 and 0.825 s to 0.966 and 0.916 s (15
  runs each); the playground's compile of it 131.1 to 126.2 ms the first
  time and 68.8 to 71.8 ms as the median of medians (ten processes each).
- **The playground** (`PGW`, the Playground job's build):
  `nova_playground.wasm` 2,305,322 bytes raw and 714,866 under `gzip -9`
  at the base, 2,367,227 and 731,477 at the last commit: 61,905 (2.69%)
  and 16,611 (2.32%) more, `std/http`'s text, which the playground parses
  for E0092's names. On the page `build.mjs` makes without `wasm-opt`
  (732,429 bytes gzipped, its zlib level 9; 8 files, 9 examples), the
  playground's two tests pass: under Node, hello 119.1 ms, 42 kinds, 15
  ran right at 128, all P0002 at 129, 5,494 ms; in Chromium, the
  compiler ready 361 ms after navigation, hello world's first compile
  199.1 ms, 84 cases, no throw, 102 Runs and 8 requests, 37 s.
- **The mutants** (decision 38): 43, spec §5's 27 as the prototype ran
  them, revised by ruling (f), part 4b's on `max_body_bytes`' default,
  and fifteen the plan's first fact-check added, ten for the runtime's
  unit tests and five for N's tables; all run by this plan's own
  commands, M1 to M28 at `3dbe6d4a` and M29 to M43 at `b8990e71`, whose
  code is the same, as is `bd7255e8`'s: 43 caught, each by exactly the
  tests it should be,
  in 21 to 174 s each.
- **What the checks left standing,** each recorded or handed on: macOS's
  and Windows' runs of 6.5a, the lookup thread on both and the connect
  seam's `#[cfg(windows)]` half, which only this pull request's CI
  builds; the Selfhost job's lines (H15); the Browser job's `ssr.mjs`
  under its pinned Playwright 1.56.1, `blog.mjs --release` with
  `wasm-opt` and its Lighthouse gate (Lighthouse is not here); the
  optimised playground's size, which only CI measures;
  the MSRV job's wasm32 check, which needs a wasm32 target the local 1.78
  does not have; the package gate, which needs the network; and what no
  test holds, in decision 40.

## Global Constraints

- **The workspace's minimum Rust stays 1.78,** edition 2021. CI's MSRV job
  runs `cargo check --locked --workspace` under `RUSTUP_TOOLCHAIN=1.78.0`
  with `RUSTFLAGS=-D warnings`, which checks the code but not the tests;
  the replay ran it clean at the last commit (Task 9, Step 4). The diff
  adds 2,338 lines of Rust, 1,897 in `src` files (the runtime's
  `resolve.rs`, `net.rs`'s connect, `http.rs`'s parser, their unit tests
  in their own `#[cfg(test)]` modules, and the tables) and 441 in test
  files. A scan of all 2,338 for the forms stabilised after 1.78
  (`Option::is_none_or`, `LazyLock` and `LazyCell`, `std::path::absolute`,
  inline `const` blocks as expressions, `&raw`, `unsafe extern` blocks,
  `Option::take_if`, `split_at_checked`, `iter::repeat_n`, `#[expect]`,
  `core::error`, `fs::exists`, `isqrt`, `get_or_insert_default`,
  `is_sorted`, `trim_ascii`, `Vec::pop_if`, `get_disjoint_mut`, let
  chains, async closures, `as_chunks`, `extract_if`, `NonZero<T>`,
  `unbounded_shl`, `iter::chain`, `PanicHookInfo`) found none: its
  `const { ... }` forms are `thread_local!`'s initialiser (1.59), its
  `unsafe extern "C" fn`s definitions. The newest form is 1.74's
  `io::Error::other`, at `resolve.rs:258` and `net.rs:991` (and once in
  `net.rs`'s tests): a second scan of the 2,338 lines, for the forms
  stabilised from 1.75 to 1.88 (`$P/plan65/fix1/msrv65.py`), found none.
- **No `Cargo.toml` or `Cargo.lock` line changes, and no new crate,
  feature or package; no workflow change** (H1). The runtime's new code
  uses `std` alone (`std::thread::Builder`, `Mutex`, `AtomicUsize`) and
  the `httparse` the lock already holds. Task 9, Step 4 checks the
  lock's sha256 (`523a0c5b...`, the same before and after) and that no
  manifest or workflow differs from `0e2fbc7a`. If a step seems to need
  such a change, stop that task and ask the user.
- **No `unwrap()` outside test files and `#[cfg(test)]`** in Rust; std's
  module unwraps nothing it does not own (its `//!` and item examples are
  doc tests). Every public item of `std/http` is documented
  (`std_is_documented`). No runtime function the compiled code calls can
  panic (`no_http_intrinsic_can_panic`, `no_resolve_function_can_panic`).
- **Host builds select the whole workspace,** `--workspace`, with `--test
  NAME`, `--lib` or `--exclude CRATE` to narrow it, never `-p` (cargo
  would build and link a copy of every test executable for each `-p`
  selection, and the disk has no room for it). The wasm32 commands alone
  take `-p nova-playground`, as CI's Playground job writes them: the one
  wasm32 build, `PGW` (Conventions), and the job's wasm32 clippy (Task
  9, Step 3), each into the wasm32 target's own directory. `cargo fmt
  --all` is written as CI writes it, and the clippy commands as CI writes
  them with `--workspace` added (decision 32).
- **No new rustup target or toolchain, no npm install, no network.** Rust
  1.100.0 and 1.78.0, the wasm32 target of the stable toolchain, Node 22
  and `clang-18` are installed, and so are Playwright in `/opt/node-tools`
  and its Chromium (where `PLAYWRIGHT_BROWSERS_PATH` points), for the
  browser tests. The env file exports `CARGO_NET_OFFLINE=true`, so no
  cargo command reaches the network. **Tests never touch the internet:**
  every server is the test's own, on `127.0.0.1:0`; the one lookup of a
  name, `localhost`, is a runtime unit test that passes with either
  order of its addresses. No step runs `nova login`, fetches a package
  or calls GitHub but the main session's steps.
- **Temporary names are fixed.** The tests the diff adds use these, each
  under the system's temporary directory (`TMPDIR`, Conventions), each
  removed and made afresh by the test that uses it:
  `nova-http-test-sync-handler` (`a_synchronous_handler_is_e0010`),
  `nova-http-test-deadline` (`http_handler_deadline`) and
  `nova-http-test-abandoned-send` (`http_abandoned_send`): every fixed
  name the diff's added lines give (a diff of the names
  `temp_dir().join` and `fresh` take, `0e2fbc7a` against the last
  commit). The goldens run in the golden helpers' existing directories;
  the runtime's unit tests write no file. `$NOVA_HOME` is the env file's,
  and each test that needs a fresh one makes its own, as before.
- **Never clean `/tmp/nova-*`:** `nova test` keeps built binaries in
  `/tmp/nova-test-bin`, and other runs' directories are there.
- **insta writes nothing in a check here.** The snapshot
  `stability__std_http.snap` changes in Tasks 1 and 4's tests blocks,
  each task's own version. Every run that may fail a snapshot (Tasks 1
  and 4, Step 2; the mutants) sets `CI=1`, so insta writes no
  `.snap.new`; the env file unsets `CI`, `TF_BUILD` and every `INSTA_`
  variable insta 1.48.0 reads, so no other run updates one. `git status
  --short` lists only the task's files after every run.
- **`RUST_BACKTRACE` is `0` in every shell here** (Conventions), and `1`
  for Task 9, Step 2: CI's jobs export `RUST_BACKTRACE=1`, so the whole
  suite runs once with it.
- **The process limit.** Every test, mutant and suite runs under the cap
  of the Conventions; the lookup thread's tests start at most nine
  threads of their own.
- **Work in one tree.** Never build in another worktree, and never run two
  suites, or a suite and `SH`, at once: the tests' fixed directories are
  shared.
- **Keep `df -m /` at 6,451 MiB or more at every reading.** The suite's
  third run makes about 2.5 GB of the tests' fixed temporary directories
  under `TMPDIR`. So `cleantmp` (the env file's) removes them before each
  of `S`'s three runs and before `SH`; the disk check (Conventions) runs
  before every build and every run, and is logged again right after every
  run of `S` and every `SH`. **Before `S`'s third run it must read at
  least 9,000 MiB,** and a third run takes about 2,500 MiB (2,436 to
  2,516 in the replay), so 9,000 leaves 33 MiB over the floor after the
  worst drop seen (9,000 less 2,516 is 6,484; 6.4's 8,950 would leave
  6,434, under it: decision 34): **under 9,050,** first `rm -rf
  "${P:?}/exec65/target-1100"` if it is there, then `dedup.py` (Task 0,
  Step 1), each between commands, never while one runs, then the check
  again; in the replay `dedup.py` always brought it to 9,368 MiB or more;
  still under 9,000: stop and ask the main session. **Any reading under
  6,451 MiB,** before or after anything, is a stop: `cleantmp`, the
  reading in the ledger, and the main session asks the user. `dedup.py`
  keeps every executable cargo names for this plan's commands and
  removes the rest in `target/debug/deps`, each by its literal path (in
  the replay it removed 3 or 4 at each code commit from Task 3 on); never
  `cargo clean`. A run with a narrower selection of tests (`--test
  run_tests --test wasm_tests` among a few) builds `nova` with another
  feature set, about 0.25 GB, which `dedup.py` removes later. The Rust
  1.100 clippy uses a target directory of its own,
  `$P/exec65/target-1100` (about 0.4 GB), made only at Task 9, Step 3, if
  the disk reads at least 9,000 MiB before it, and removed right after;
  the Rust 1.78 check uses one under `/dev/shm`, removed after. **The
  replay's readings:** the lowest, 6,520 MiB, came right after Task 2's
  third run, which began at 9,004; every third run ended between 6,520 and
  6,859.
- **The plan's removals, each by a literal path or a `"${VAR:?}"` one,**
  never `/tmp/nova-*`: `cleantmp`'s `find "${TMPDIR:?}" ...` (the env
  file); `rm -rf "${P:?}/exec65/target-1100"` (the disk rule above, the
  Conventions' disk check and Task 9, Step 3); `rm -rf
  /dev/shm/nova-msrv-65` (Task 9, Step 4); `rm -rf "${P:?}/exec65/n-home"`
  and `rm -rf "${P:?}/exec65/page"` (Task 9, Step 4, N's build and the
  playground's page); `rm -f "${P:?}/exec65/nova-base"` (Task 9, Step 4,
  the base's binary, unpacked for the check cost); `dedup.py`'s, each
  executable by its literal path (Task 0, Step 1); and `mutrun65.py`'s
  emptying of `TMPDIR` before each build and run, as `cleantmp` empties
  it, only when `TMPDIR`'s real path lies inside `$P`'s: an empty value,
  `/`, `/tmp`, `$P` itself or a path outside it is refused, nothing is
  removed and the mutant's log says so (Task 9, Step 1). The one process
  this plan stops is a server a browser test leaves behind, by its full
  path under `$P/exec65/` (Task 9, Step 4; decision 41). Nothing else is
  removed.
- **Never use the Write or Edit tool for text that holds a backslash-u
  escape,** a backslash and `u` followed by four hex digits or by a code
  in braces: they decode the escape into the character. None of this
  plan's blocks or scripts holds one, and none may come in; copy the
  blocks by `patch_block`, from the committed plan, and never retype a
  block or edit this plan with those tools.
- **No patch adds a CR, a NUL or trailing whitespace,** and none ends a
  file with a blank line, so `git apply` prints nothing (decision 24).
- **Nothing writes into the repository but the patches, `redate.sh`
  (Tasks 7 and 8) and `mutrun65.py`,** whose mutants each edit files for
  the length of a run and restore them with `git checkout --`, the tree
  checked clean before and after each (Task 9, Step 5).
- **The records' rule** (the spec's header): every record names `main`'s
  commits only, by 8 characters; pull request numbers are allowed; no
  `proto/` or `split/` branch, no local or scratch path, no person's name
  or email, no model identifier; no record names a CI run of its own pull
  request (decision 18). The records name `a60cfacb` and `4fe11d55`; Task
  8's `recchk67.py` holds the rule.
- **Push and open the pull request on the user's word only.** Task 9,
  Step 9 stops before any push, and the main session asks the user.
  **After the push, nothing is amended or force-pushed without the user's
  word.**
- **Merge by rebase, on the user's word only,** pinned to the head (`sha`,
  the full 40 hex digits), after checking that `main` has not moved.
  Never enable auto-merge. Nothing is published and no tag is made in
  6.5a: the Release workflow does not run on this pull request (decision
  36).
- **The main session, not a subagent, does every GitHub action and asks
  the user each question:** how to execute this plan (the step before Task
  0), the push and the pull request (Task 9, Step 9), a Selfhost time past
  its line (Task 9, Step 10), and the merge (Step 11). The GitHub MCP
  tools are retired: it pushes and fetches with git (`git push -u origin
  claude/loving-archimedes-frtf5q-65a`, `git fetch origin main`, each
  retried with backoff on a network error) and does everything else with
  `gh api` REST (decision 37): GraphQL is refused, so `gh pr`, `gh issue`
  and the other porcelain fail, and none is used. A push, fetch or write
  refused by a permission or safety rule, or by the proxy (an HTTP 403 on
  a write), stops that action: the main session tells the user and never
  works around it. A helper agent that reads CI's logs is read-only and
  writes nothing to GitHub.
- **This machine is Linux.** macOS and Windows results come from CI; what
  differs there is reasoned from the code (Review Focus 6).

## Conventions

- **Scratch directory:** `$P` is the session's scratch directory, outside
  the repository, exported by the env file below: the plan's scripts read
  it from the environment.
- **The executor's directory:** `$P/exec65/`. Every script this plan
  writes, every commit's message, every output and every log goes there:
  the mutants' `mut/`, the temporary files' `tmp/`, the fresh `home/`, the
  disk checks' `logs/df.log`, CI's summaries `ci-<run>.txt` and their logs
  `ci/`. Two things are kept outside it: the ledger, `$P/ledger-65.md`,
  and the env file, `$P/env65-exec.sh`. `$P/plan65/` holds the replay's
  own scripts and evidence, which this plan cites: nothing here writes
  into it.
- **The ledger:** `$P/ledger-65.md`. Every ruling made while executing
  goes there, with its cost if wrong; so do each task's figures, and each
  of the user's words in the step before Task 0, Task 9 and Task 10, in
  their words.
- **The env file:** `$P/env65-exec.sh`, sourced at the start of every tool
  call (`source "$P/env65-exec.sh"`): each tool call is a fresh shell. Its
  text, with `P` the scratch directory's path:

  ```sh
  # Phase 6.5a execution shell setup: the plan's Conventions (root, cgroup v1), with PLAN the committed plan.
  P=/path/to/the/scratch/directory; export P; cd /path/to/the/repository
  CG=/sys/fs/cgroup/pids/nova-limit; mkdir -p "$CG" && echo 600 > "$CG/pids.max" && echo $$ > "$CG/cgroup.procs"
  grep -q nova-limit /proc/self/cgroup || { echo "NOT IN nova-limit: stop"; return 1 2>/dev/null || exit 1; }
  mkdir -p "$P/exec65/logs" "$P/exec65/tmp" "$P/exec65/home"
  export CARGO_INCREMENTAL=0 NO_COLOR=1 RUST_BACKTRACE=0 NOVA_HOME="$P/exec65/home" CARGO_NET_OFFLINE=true
  export PYTHONUTF8=1 GIT_PAGER=cat TMPDIR="$P/exec65/tmp"
  unset NOVA_RUNTIME_LIB NOVA_REQUIRE_NODE NOVA_REQUIRE_CLANG NOVA_CLANG NOVA_EMBED_RUNTIME CARGO_PROFILE_DEV_OPT_LEVEL RUSTFLAGS
  unset CI TF_BUILD INSTA_UPDATE INSTA_FORCE_UPDATE INSTA_FORCE_UPDATE_SNAPSHOTS INSTA_FORCE_PASS INSTA_REQUIRE_FULL_MATCH INSTA_OUTPUT
  unset INSTA_WORKSPACE_ROOT INSTA_PENDING_DIR INSTA_GLOB_FAIL_FAST INSTA_GLOB_FILTER INSTA_TEST_RUNNER INSTA_TEST_RUNNER_FALLBACK
  unset INSTA_SNAPSHOT_REFERENCES_FILE INSTA_WARNINGS_FILE INSTA_DIFF_TOOL INSTA_CARGO_INSTA INSTA_YAML_BLOCK_STYLE
  export PLAN=docs/superpowers/plans/2026-12-09-phase-6-5a-the-http-client-and-handlers-that-await.md
  SH() { cargo test --locked --workspace --test selfhost -- "$@"; }
  S() { NOVA_REQUIRE_NODE=1 cargo test --locked --workspace --no-fail-fast "$@"; }
  PGW() { cargo build --locked -p nova-playground --profile playground --target wasm32-unknown-unknown "$@"; }
  cleantmp() { find "${TMPDIR:?}" -mindepth 1 -maxdepth 1 -exec rm -rf {} +; }
  dfchk() { { echo "$1"; df -m / | tail -1; } >> "$P/exec65/logs/df.log"; tail -n 1 "$P/exec65/logs/df.log"; }
  block() {
    awk -v name="$1" '
      $0 == "<!-- patch " name " -->" { grab = 1; next }
      grab && /^````diff$/ { inside = 1; next }
      inside && /^````$/ { exit }
      inside { print }
    ' "$PLAN" > "$P/exec65/$1.patch"
  }
  patch_block() {
    block "$1" && git apply --check "$P/exec65/$1.patch" && git apply "$P/exec65/$1.patch"
  }
  ```

  So `S` runs the whole suite without `selfhost.rs`, as the Test job runs
  it; `SH` runs `selfhost.rs`, as the Selfhost job does; `PGW` builds the
  playground for the browser as the Playground job does (`-p` for the
  wasm32 commands alone, this build and the job's clippy, Global
  Constraints); `cleantmp` removes the tests'
  fixed directories under `TMPDIR` (nothing else is kept there); `dfchk
  LABEL` is the disk check (below); and `patch_block NAME` writes a block
  of this plan to `$P/exec65/NAME.patch` and applies it with plain `git
  apply`. `TMPDIR` keeps every temporary file under `$P/exec65/`;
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
  9,000 MiB, and under 9,050 (a third run takes about 2,500 MiB, Global
  Constraints) `rm -rf "${P:?}/exec65/target-1100"` if it is there, then
  `python3 -I "$P/exec65/dedup.py"` (Task 0, Step 1), then the check
  again; still under 9,000, stop and ask the main session.
- **Commits.** Each task's message is written to
  `$P/exec65/msg-65-<task>.txt` by its here-document: the subject the task
  names (spec §7's), a blank line, and these two trailer lines, exactly:

  ```
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
  ```

  Then `git add -A`; `git status --short` lists only the task's files; and
  `git commit -F "$P/exec65/msg-65-<task>.txt"`. **A task with a tests
  patch and a code patch makes one commit, after both** (decision 24):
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
    at a time. Long runs write their output to a log under `$P/exec65/`,
    read after.
  - If a command is killed by its timeout, or the shell or the container
    restarts, restore what it left: after a killed mutant run, `git
    checkout --` of the mutant's files (`mutants65.py` names them); then
    `git status --short` must list only the task's applied patches' files
    before anything goes on, and the build runs again, so that no stale
    `nova` is left in `target/debug`.
  - **Nothing is left running.** No step starts a server or a browser
    of its own but the browser tests of Task 9, Step 4: the playground's
    Chromium test, which starts both and ends them itself, and the
    Browser job's `blog.mjs` and `ssr.mjs`, which start the server they
    build. `ssr.mjs` fails here under the installed Playwright and then
    leaves its `ssr-app-server` running (the replay's run did, and the
    prototype's left two for five hours), so after those tests each server
    left under `$P/exec65/` is stopped by its full path (decision 41).
    After a killed command, `ps -eo stat=,args= | grep -v '^ *Z' | grep -c
    '[t]arget/debug/nova'` prints 0 (a zombie, state `Z`, is left out)
    before anything goes on, and after the browser tests `ps -eo
    stat=,args= | grep -v '^ *Z' | grep -c '[c]hrome\|[s]sr-app-server'`
    prints 0.
- **`S` in three runs,** everywhere, as the replay ran it, each run a tool
  call of its own, holding three lines of this block: `cleantmp` and the
  disk check before the run (at least 9,000 MiB before the third, and
  `dedup.py` first under 9,050), the run, and the check again right after
  it; each step's own label in place of `Task 2 Step 4`, and its own
  prefix in place of `s2`; then the count:

  ```sh
  cleantmp; dfchk "Task 2 Step 4, before S's first run"
  S --lib --bins > "$P/exec65/s2-a.txt" 2>&1                       # the libraries' and binaries' tests
  dfchk "Task 2 Step 4, right after S's first run"
  cleantmp; dfchk "Task 2 Step 4, before S's second run"
  S --doc > "$P/exec65/s2-b.txt" 2>&1                              # the doc tests
  dfchk "Task 2 Step 4, right after S's second run"
  cleantmp; dfchk "Task 2 Step 4, before S's third run"
  S --test '[!s]*' --test 's[!e]*' > "$P/exec65/s2-c.txt" 2>&1     # every integration test but selfhost.rs
  dfchk "Task 2 Step 4, right after S's third run"
  cat "$P/exec65/s2-a.txt" "$P/exec65/s2-b.txt" "$P/exec65/s2-c.txt" | grep '^test result' | awk '{p += $4; f += $6; i += $8; n += 1} END {print p, f, i, n}'
  grep -c 'Running tests/selfhost.rs' "$P/exec65/s2-c.txt"          # 0
  grep '^test .* FAILED$' "$P/exec65/s2-a.txt" "$P/exec65/s2-c.txt" | sed 's/^[^:]*://'
  ```

  The last line but two prints the passed, failed and ignored tests and
  the `test result:` lines; the last, the failures: on this machine
  `net::tests::an_ipv6_connect_parks_on_its_first_poll_and_then_establishes`
  alone (it has no IPv6). A difference from an Expected is recorded in
  the ledger; a test failing that passes when run again alone is recorded
  as such. The replay's times varied by tens of seconds from run to run
  on one machine (`SH` from 150 to 158 s before the container's restart
  and 238 to 270 s after it, on trees that differ by a few goldens): a
  time is a record, not a check.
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
  SH > "$P/exec65/sh-2.txt" 2>&1
  dfchk "Task 2 Step 4, right after SH"
  grep '^test result' "$P/exec65/sh-2.txt"
  ```
- **The patches.** Each task's code is in patch blocks below, each marked
  `<!-- patch NAME -->` and fenced with four backticks. They are the split's
  commits, so apply them; do not retype them: `patch_block NAME`, which
  prints nothing. A blank line of a file's context is a line holding one
  space in a patch, as `git diff` writes it (22, 25, 7, 17, 4, 9, 4, 4,
  1, 15, 4, 5 and 10 in the thirteen blocks, in order): expected, not
  trailing whitespace an added line holds. The non-ASCII characters the
  patches add are `§` (every block), `…` (Task 1's code, two), `—` (Tasks
  2 and 3's code, two each, and Task 8's ADR title), `é` (Task 4's tests,
  `http_client_api`'s `café`, refused as not visible ASCII) and the Thai
  of the user's decisions (Task 8's ADR 0067); no block holds a
  backslash-u escape (Global Constraints). A block that does not
  apply means the tree differs from the plan's: stop, and record why in
  the ledger.
- **The scripts.** Every script, and every commit's message, is written by
  a here-document at column 0, each in its own fenced block, into
  `$P/exec65/`: copy each block out by script, its line range checked at
  both ends, or run it as it stands; never retype it.
- **Each task** is test first: Tasks 1 to 5 by their tests' patch, its run
  and the expected failure (where a test cannot fail before its code, it
  passes, or, for the runtime's unit tests, which live in the files they
  test, fails to compile, as the step says and decision 26 explains, and
  a mutant shows its red where one does (decision 26)), then the code's
  patch, its run and the
  expected pass; Task 6 by its tests' patch, which passes, its code being
  Task 4's (decision 26), and its run; Task 7 by its check, failing
  before the patch and passing after; Task 8 by its records' checks.
  Tasks 1 to 6 then run their checks, each a command of its own:
  - `cargo fmt --all -- --check`, which prints nothing;
  - `cargo clippy --locked --workspace --all-targets --all-features -- -D
    warnings` and `cargo clippy --locked --workspace --all-features --test
    selfhost -- -D warnings`, CI's two commands with `--workspace`
    (decision 32), each ending with `Finished` and no warning;
  - `./target/debug/nova fmt --check std examples selfhost`, as the Test
    job's step does, which prints nothing and exits 0.

  Tasks 7 and 8 change no file a build or a test reads (decision 31): they
  run their own checks, and Task 9's suite at the last commit holds them.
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
    time (#158's run took about 15 min from start to end, `main`'s after
    it about 14), reads the run when it fires, and arms another if its
    `status` is not `completed`; or the user says when it is done. It
    never waits with a foreground `sleep`.
  - **Finding the runs and their jobs.** `gh api
    'repos/{owner}/{repo}/actions/workflows/ci.yml/runs?branch=claude/loving-archimedes-frtf5q-65a&event=pull_request'`
    (for `main` after the merge, `branch=main&event=push`) lists CI's
    runs, and `.../workflows/release.yml/runs?branch=claude/loving-archimedes-frtf5q-65a&event=pull_request`
    the Release workflow's (none is expected, decision 36); the one
    whose `head_sha` is the head's full 40 hex digits (`git rev-parse
    HEAD`, or `main`'s merged head) is the head's, the newest if there are
    more. `gh api
    'repos/{owner}/{repo}/actions/runs/<run>/jobs?per_page=100'` gives a
    run's jobs, each with its id, name and conclusion (one page holds
    CI's 20); `gh api repos/{owner}/{repo}/actions/runs/<run>` its
    `status` and `conclusion`; `gh api
    'repos/{owner}/{repo}/commits/<sha>/check-runs?per_page=100'` the
    head's checks; `gh api
    'repos/{owner}/{repo}/actions/runs?head_sha=<sha>'` every workflow's
    runs for the head: CI's alone, the Release workflow not running
    (decision 36).
  - **Reading the logs.** The main session does not pull whole job logs
    into its own context. A read-only helper agent, given the run's id
    and its jobs' ids, fetches each job log a check needs with `gh api
    repos/{owner}/{repo}/actions/jobs/<job>/logs`, into
    `$P/exec65/ci/<job>.log` (whole: #158's longest came back whole this
    way), and writes a summary, `$P/exec65/ci-<run>.txt`: each log's
    length; each job's conclusion; the `test result:` counts summed for
    each Test job's main `cargo test` step and, apart, its advisory
    `--ignored` step's; the Selfhost job's passed counts and `finished in`
    lines; the bootstrap's lines; the Playground job's printed figures;
    the MSRV job's steps; the Browser job's steps;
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

1. **Handlers that await, under one deadline** (H2, H9, spec §3.1): the
   six handler types, `dispatch` awaiting the route's handler and the
   fallback, `serve` awaiting `answered` (the handler and the write) under
   what is left of the 10 s, the abandoned handler never resumed, every
   site of §2.7 moved, the old form E0010 in the argument's words. →
   Task 1's tests (`a_synchronous_handler_is_e0010`, the four moved
   goldens, `http_handler_deadline`), Task 6's whole deadline test;
   mutants M1 and M3; the check and MIR cases.
2. **The client's wire and framing** (H5, H6, H8, H10, §3.2 to §3.3.4):
   the request line and headers, the URL grammar and its six refusals,
   RFC 9112 §6.3's order, chunked with its size lines and trailers, the
   head parsed from its first 65,536 bytes alone, the body's limit under
   every framing, the pieces joined pairwise, the `Response` the client
   returns. → `http_client_api`, `http_client_framing` (with the split
   head), `http_client_large`, `http.rs`'s seven unit tests (Tasks 3 and
   4); mutants M4 to M13, M21 and M29 to M32.
3. **Redirects** (H8, §3.3.5): the five statuses, `max_redirects(0)`, the
   method rule after a `303` and after a `301` or `302` answering a
   `POST`, RFC 3986 §5.2's resolution with the dot segments removed in
   every form, `authorization`, `cookie` and `host` dropped once another
   origin is reached, `https` as `Tls`. → `http_client_redirects` (Task
   5); mutants M14 to M18.
4. **The one deadline and the abandoned send** (H9, §3.3.6): every wait
   of the client under what is left, `read_within`'s re-check so that
   `Timeout` never comes early, `send` in a task of its own, a returning
   `main` waiting for it and `exit` not. → `http_client_timeouts` (Task
   4), `http_abandoned_send` (Task 4), `http_handler_deadline` whole (Task
   6); mutants M2 and M20.
5. **The lookup thread** (H4, H14, §3.4): a numeric address with no
   thread, the polled deadlines, the cap (8 per executor thread,
   amendment item 11: the review decides whether that reading stands),
   the sweep of an abandoned connect's entry and socket, every address
   tried, `std/net`'s `connect` reporting a failed lookup as `NotFound`,
   and §3.4.5's soundness: no Nova pointer crosses to the thread, which
   touches no `thread_local!` of the executor's and allocates on the Rust
   heap alone. → the ten unit tests in `net.rs` and `resolve.rs` (Task
   2), `no_resolve_function_can_panic`; mutants M22 to M25 and M33 to
   M38; the review
   reads `resolve.rs` against §3.4.5.
6. **What differs by system** (6.3's Windows lesson, #157): the new tests
   read no diagnostic without `NO_COLOR` (`a_synchronous_handler_is_e0010`
   sets it), compare every stdout with CR LF made LF, and no changed
   `.nova` file holds a string literal that spans lines (a CRLF checkout
   would put a CR in it); a refused connect takes about 2 s on Windows,
   within each test's deadline (`http_client_api`'s refused connect under
   the default 30 s, the two-address unit test's 5 s, `localhost`'s 10 s,
   which also leaves room for a `::1` tried before `127.0.0.1`); the
   connect seam's `#[cfg(windows)]` half (`never_writable_for_test`: a
   listening socket's `into_raw_socket` made a `TcpStream`, which `WSAPoll`
   reports for reading alone and whose `getpeername` is `WSAENOTCONN`) is
   written and reasoned, never built here; `getaddrinfo` on a thread, and
   Winsock started by `std`'s lookup, are general knowledge for CI to
   confirm. → this pull request's CI, the first run of 6.5a on macOS and
   Windows (Task 9, Step 10); a failure there goes to the user.
7. **S0 and N drifting apart** (H10, §3.3.3, §3.7): each builtin in S0's
   places and N's seven tables in one commit, appended to `STD_ONLY`, the
   harvested cases `_101` and `_102`, `LL_UNREACHABLE`'s entries added at
   Tasks 2 and 3 and removed at Task 4. → `selfhost.rs` at every code
   commit, std's three HIR parts, P4's check, S1's build of the six new
   goldens and the bootstrap (Task 9, Step 4); mutants M26, M27 and M39
   to M43, one in each of N's seven tables (M27 caught by the `.ll`
   differential, not by S1: ruling (f)); the review reads N's two
   signatures against S0's. Run alone under each of the seven edits
   (decision 26), `_101` shows its own red under M39 alone, and so does
   the reserved-word case's `net_connect_timeout` line; no mutant shows
   `_102`'s own call, the reserved-word case's `http_parse_response`
   line, the five check cases' and the MIR case's own verdicts, or the
   WASM case's (`get_on_wasm_is_e0092`) E0092: under each edit they
   agree, or differ only by what every program's dump carries (std's
   diagnostics, which N adds to each program's dump when its check of
   std fails; the resolution dump's listing of the builtins in scope; the
   `declare` every `.ll` carries; N aborting), and E0092, the type
   checker's, is not in the WASM case's resolution dump at all. N needed
   no change for them, and they hold N against S0 from here on.
8. **The docs claim no more than the code** (§3.6 item 5, 6.4's V2,
   ruling (g)): of `20-STDLIB.md` §6's amendment's 126 claims, 11 that no
   test holds are left out (`claims67.py`, Tasks 7 and 8), and **5 are
   held only in part**, kept for the review to weigh:
   - `Resolve`'s row: the runtime's message is held (a unit test), the
     client's mapping of a failed lookup to `Resolve` by no test, since it
     needs a name the system cannot find;
   - "none holds more of the URL than its host and port": held for every
     message a golden prints; `Resolve`'s and `Transport`'s stream
     messages, the runtime's and the stream's, no golden prints;
   - a bare `TimedOut` in a `match` on an `HttpError`'s kind is E0001:
     held by the differential's case, S0 and N giving the same
     diagnostics, no test pinning the words;
   - the named synchronous `fn`'s and the unawaited `dispatch`'s E0010,
     which "no longer compiles" implies: the two check cases, as the
     last; only the closure's E0010 is pinned with its words;
   - "Not yet": what 6.5a does not build, held by the API's shape and, for
     internationalised names, by `http_client_api`'s refused `café`.
   → `claims67.py`; the review decides whether any of the five, or of the
   eleven left out (amendment item 38), wants a test now.
9. **The records** (spec §8, rulings (a) to (c)): `main`'s commits only,
   citations that resolve at the last commit, each own date the commit's,
   the plan's path, no pending CI section. → Task 8's `cites67.py`,
   `recchk67.py` and `redate.sh --check records`; Task 7's `redate.sh
   --check docs`; the review.
10. **CI green with the Expected counts,** each system's own (decision
    36), the Selfhost job's times against its lines, which are this plan's
    budgets and not CI's (the job stays green past one): → Task 9, Step
    10; a time past its line goes to the user with the figures and the
    merge question, 6.2's choice offered first (H11, H15; decision 21),
    and nothing changes in CI without their word.
11. **The user's parts and the merge, each on the user's word:** how to
    execute, the push and the pull request, a Selfhost line crossed, the
    merge. → the step before Task 0; Task 9, Steps 9 to 11; Task 10.

## Decisions

The user's first (1 to 16), quoted as given: each option's name in Thai
ends "(แนะนำ)", "recommended"; the text after it says what was chosen.
Then the main session's rulings on the prototype and the split (17 to
23), then the plan's (24 to 42), each departure from the spec or from
the model plan (6.4's) marked **(differs)**.

1. **H1** (2026-12-07, after "เริ่ม 6.5 ได้เลย", "start 6.5"),
   "6.5a แล้ว 6.5b (แนะนำ)": 6.5 splits: 6.5a, the client over plain HTTP and
   handlers that await, with no new crate, this plan; 6.5b, HTTPS over
   `rustls`, with its own spec, prototype, plan and pull request, the
   Release workflow running on it alone (no `Cargo.toml` or `Cargo.lock`
   change here; decision 36).
2. **H2,** "async อย่างเดียว (แนะนำ)": handlers are `fn(Request) -> Future<Response>`
   only; every site moved; the spec and ADR 0067 stand in for the RFC
   before `1.0.0` (Task 1).
3. **H3,** "runtime + dev-dep สำหรับ test (แนะนำ)": 6.5b's crates; recorded here only.
4. **H4,** "thread หา DNS + ลองทุก address (แนะนำ)": a host name looked up on a runtime thread that
   touches no Nova object, every address tried, for the client and
   `std/net`'s `connect`, the task learning the answer by polled
   deadlines (Task 2).
5. **H5,** "get, post + ClientRequest (แนะนำ)": `get(url)`, `post(url, content_type, body:
   Bytes)`, `ClientRequest::new(method, url)` with `header`, `body`,
   `timeout_ms`, `max_body_bytes`, `max_redirects` and `send().await`, each
   `Result<Response, HttpError>`; private fields (Task 4; the snapshot).
6. **H6,** "ใช้ Response เดิม + json_body() (แนะนำ)": the client returns the server's `Response`;
   `json_body() -> Result<JsonValue, JsonError>` (Task 4).
7. **H7,** "เพิ่ม kind ใน HttpErrorKind (แนะนำ)": seven kinds after `Transport`, `Tls` from 6.5a;
   H7's `TimedOut` became `Timeout` by H13 (Task 4).
8. **H8,** "30 วิ / 10 redirect / 64 KiB / 10 MiB (แนะนำ)": 30 s in all, 10 redirects, `authorization` and
   `cookie` dropped across hosts, `https` to `http` refused, a head of 64
   KiB and 100 headers, a body of 10 MiB, one connection per request, no
   proxy from the environment (Tasks 4 and 5; the default deadline and
   port are among the claims no test holds, amendment item 38).
9. **H9,** "นับรวม deadline เดียว (แนะนำ)": the server's 10 s deadline covers the handler's
   awaiting; past it the connection is cut; the client's sockets close on
   the client's own deadline (Tasks 1, 4 and 6).
10. **H10,** "ใน Rust ด้วย httparse (แนะนำ)": `http_parse_response` over
    `httparse::Response`, a new builtin in S0 and N (Task 3).
11. **H11,** "ยอมรับและวัดใน prototype (แนะนำ)": as 6.4's R4: the check cost measured in the
    prototype and here (decision 39); a Selfhost line crossed goes to the
    user with the figures, 6.2's choice first (accept the time, record it
    in the ledger, and look again at `main`'s next run), then the
    alternatives; nothing in CI changes without the user's word
    (decision 21).
12. **H12,** "แค่เปลี่ยนรูป handler (แนะนำ)": in the blog only the handler form changes;
    its saves stay as they are (Task 1).
13. **H13** (2026-12-08), "เปลี่ยนเป็น Timeout (แนะนำ)": `HttpErrorKind::Timeout`, a
    departure from H7's name, recorded; a bare `TimedOut` is `std/io`'s in
    every module (Task 4; the case `http_a_bare_timedout_...`).
14. **H14** (2026-12-08), "รับทั้งสองจุด (แนะนำ)": `std/net`'s `connect` returns
    `IoErrorKind::NotFound` for a failed lookup, every address tried; the
    client sends `user-agent: nova` by default, which `header()` replaces
    (Tasks 2 and 4).
15. **The spec,** "อนุมัติ (แนะนำ)" (2026-12-08): approved with its
    sixteen recommendations, H13 and H14 applied by the main session
    before its commit (`0e2fbc7a`).
16. **H15** (2026-12-08, on the prototype's Selfhost figures),
    "ทำตาม H11 ให้ CI ตัดสิน (แนะนำ)" ("follow H11, let CI decide", recommended), over
    reducing the time first in another part or raising the lines in ADR
    0067: the plan goes on; the local figures are ADR 0067's; this pull
    request's CI settles it, a line crossed going to the user again, 6.2's
    choice first (decision 21).
17. **The main session's ruling (a), of 2026-12-09, the records' own
    dates:** ADR 0067's Status and every dated note (ADRs 0009, 0013,
    0019, 0046 twice and 0047; the Phase 6 plan; the master spec;
    `20-STDLIB.md`'s §6 amendment and §1 note; `60-EXAMPLES.md`'s note)
    carry the day of the commit that writes them, set by `redate.sh` in
    that commit's task and checked against that day: `docs` in Task 7,
    three places; `records` in Task 8, nine. The prototype wrote
    2026-12-08; it holds the placeholder `2026-12-..` now (`78b3e3d3`),
    as 6.4's prototype did, and so does the split (decision 29). History
    stays as written, each date found by its words: H1 to H12
    (2026-12-07); H13, H14, the spec's approval and H15 (2026-12-08); the
    prototype's runs (2026-12-08); `20-STDLIB.md`'s amendment of
    2026-10-21. Shown on the split: `--check` on the placeholder and on
    another day fails, on the right one passes (Tasks 7 and 8).
18. **Ruling (b), no pending CI section:** ADR 0067 §14 keeps what this
    pull request's CI is the first run of (macOS and Windows; the lookup
    thread on both; the Browser job's `ssr.mjs` under Playwright 1.56.1
    and `blog.mjs --release` with `wasm-opt`; the Selfhost job's lines
    under H15, which it now names, `cdb14df1`) and says those figures are
    the pull request's, not the record's. `recchk67.py` fails on
    "(pending)", "pending)", "filled at execution", `<CI_RUN>` or the date
    placeholder in a record (Task 8).
19. **Ruling (c):** ADR 0067 names this plan's path, in its Status and its
    References (`a49e27e0`); the amendment's opening names it too.
20. **Ruling (d), folding:** part 4b's three test fixes (`f0a4824a`) go to
    their items: the framing golden's split head, and
    `http_abandoned_send` with `send`'s doc, to the client's (Task 4); the
    redirects golden's `Map` to the redirects' (Task 5). The docs commit's
    (`debf38e3`) `std/http` changes go where they are first true: the
    `Response` doc's clause on `content-length` kept after a `HEAD` and in
    a `304`, and `max_body_bytes`' doc with its example of the 10 MiB
    default, to the client's task (Task 4), whose framing and limit they
    describe; commit 9 is not their home, since each is true, and tested,
    from Task 4 on. Its `task.rs` doc, the six production sites of
    `stage_io_park` and `stage_deadline_park`, goes to the lookups' task
    (Task 2), whose code adds the sixth site. Each task's tests block
    holds its own `index_complete` counts (Task 4: 200 programs and 235
    files; Task 5: 201 and 236; Task 6: 202 and 237) and its own version
    of the snapshot (Tasks 1 and 4). Where a test cannot fail before its
    code in a meaningful way, the task says so, and a mutant shows its
    red or, where none does, the plan says so plainly (decision 26).
21. **Ruling (e), the Selfhost job** (H11, H15): CI's Expected gives the
    job's times scaled by the replay's own `SH` ratio, base against tip,
    interleaved as the prototype's part 4a measured them (×1.120,
    decision 36), against the lines of 80, 100 and 110 s (about 86, 109
    and 108 s from #158's; part 4a's projection about 87, 110 and 110).
    Task 9, Step 10: a time past its line goes to the user with the
    figures and the merge question, 6.2's choice first (accept, record in
    the ledger, look again at `main`'s next run). It is not a failure the
    executor fixes on its own.
22. **Ruling (f), the mutants' named tests:** `net_connect_timeout`'s
    `RT_FUNC_SIGNATURES` entry is caught by
    `the_mir_dumps_agree_on_the_corpus_and_the_cases`, not by
    `s1_builds_the_golden_suite`, which M27 runs and which passes;
    "`dispatch` not awaiting the fallback" is the fallback's future made
    and dropped (M3; dropping the `.await` is E0010); the length-ignored
    mutant would hang `http_client_api` on its 30 s deadline, so M5 runs
    `http_client_framing` alone, which catches it, and no group can hang
    past its `timeout`. The amendment says all three (items 29 to 31).
23. **Ruling (g), the tests that hold the docs:** the claims list's 11
    unheld claims stay out of §6's amendment, as part 4b left them; its 5
    "in part" claims are in the Review Focus (item 8); `claims67.py`
    checks both at Tasks 7 and 8 (amendment item 38).
24. **One task a cut item, one commit a task** (spec §7, items 3 to 10):
    Tasks 1 to 8, each committed once, after its blocks, with spec §7's
    subject; items 1 and 2 are the spec's commit and this plan's, item 11
    the review's fixes (Task 9, Step 8). Tasks 1 to 5 are test first, a
    tests block and a code block; **Task 6 is its tests block alone**
    **(differs from the model plan's pairs):** item 8 adds no code
    (`send`'s own task, which `http_handler_deadline`'s upstream half
    needs, is the client's, Task 4, with `http_abandoned_send`, ruling
    (d)), so its tests pass at once and M2 shows the deadline test's red;
    Tasks 7 and 8 are one block each. The split's commits are one a patch
    so that each can be applied and checked alone; `main` keeps one green
    commit a task. No patch adds a CR, a NUL or trailing whitespace, and
    none ends a file with a blank line.
25. **The fixes the split and the replay found, made in the prototype**
    (fixes, not departures), forward, records alone: the records said the
    code and its tests, before the docs and the records, add 5,764 lines
    and remove 573, the prototype's commits up to `f0a4824a`; the split's
    Tasks 1 to 6 add 5,795 (ruling (d) moves the docs commit's `std/http`
    and `task.rs` lines into them), so ADR 0067's departure 9 and the
    Phase 6 plan's note say 5,795 (`5273bbd9`), their "about" figures
    standing. Task 8's `cites67.py` failed at the prototype's records:
    ADR 0067 cited the Phase 6 plan's 6.5 entry as `:638-664`, whose last
    line is the blank before 6.6 (the spec's Inputs cite the same); now
    `:638-663`, twice (`64884126`). After the plan's first fact-check,
    ADR 0067 §12 gained the fifteen mutants it added and what they show
    (decisions 26 and 38), and §14 the Browser job's Lighthouse gate
    (decision 36), in `976c73a4`; after its second, §12's account of the
    new cases under N's seven edits was made whole (the WASM case, the
    resolution dump's listing of the builtins, the verdicts no mutant
    shows: decision 26), in `8180f0ae`. Each time the split's last commit
    was made again from the fixed tip (`3dbe6d4a`, then `b8990e71`, then
    `bd7255e8`), Tasks 1 to 7 kept.
26. **Test first, and where a test cannot fail first** **(differs: spec §5
    asks that each test be seen to fail before its code; ruling (d)):**
    each tests block is seen failing for the stated reason (Step 2 of
    Tasks 1 to 5), except where its subject is already there or its
    failure is the compiler's:
    - **The runtime's unit tests** live in the files they test (`net.rs`,
      `resolve.rs`, `http.rs`), as the crate's tests do, so Tasks 2 and
      3's tests blocks hold the test modules' hunks, and their red is a
      compile failure of the runtime's library tests (`E0425`, `E0433`)
      and of the resolver's or the type checker's (`E0599`, the builtin's
      variant missing; cargo stops at the first crate that fails, so
      which of the two shows varies). `resolve.rs`'s three tests come
      with the new file, in the code block. Each of the seventeen tests'
      own red is a mutant's, run at the last commit (decision 38):
      `net.rs`'s seven by M22 to M25, M33 (the cap at nine), M34 (a
      poisoned slot read as a lookup still running) and M35 (the system
      lookup given the host without its port: `localhost` is `127.0.0.1`
      alone on this machine, so "only the first address tried" leaves
      that test passing); `resolve.rs`'s three by M36 (a wake past the
      deadline), M37 (a bracketed host taken as a name) and M38
      (`format!` in a failed lookup's message); `http.rs`'s seven by M12
      (the wall), M29 (a partial head's status negated), M30 (HTTP/1.0
      refused), M31 (every error a malformed status line: the malformed
      heads and the 101 headers) and M32 (a value's length written as its
      name's: the two headers, the wall and the value over `0x7F`).
      `selfhost.rs` shows N's half at the tests commit (Step 2).
    - **The differential's new cases** (Tasks 1, 2, 3 and 4) pass at the
      tests commit, both compilers refusing or accepting alike before the
      code and after. The harvested cases `_101` and `_102` hold N's
      `STD_ONLY`, and the reserved-word case's two new lines that a
      program may name its own `net_connect_timeout` and
      `http_parse_response`; the check and MIR cases N's check of a stored
      async handler, which needed no change in N (ADR 0067 §1); the WASM
      case, `resolve-wasm/get_on_wasm_is_e0092.nova`, N's resolution of a
      program that calls `get` on WASM. M26, M27 and M39 to M43, one in
      each of N's seven tables, are each caught by the differentials
      (decision 38). A differential names only the first file where its
      two sides part, so each new case was also run alone through S0 and
      through an N built from a copy of `selfhost/` under each of the
      seven edits, the repository's tree untouched
      (`$P/plan65/fix1/nmut65.py`, its logs `nmut-1.txt` and
      `nmut-2.txt`; N from an unedited copy agrees on all). Each case
      under each edit:
      - `_101`'s own red shows under M39 alone (S0's E0001 against N's
        E0016, "takes 2 arguments but 0 were supplied"), and so does the
        reserved-word case's `net_connect_timeout` line (S0's own
        function, `Value.Def`, against N's builtin);
      - under M26, M40 and M41, where N's check of std fails, `_101`,
        `_102` and the five check cases differ by std's diagnostics, which
        N adds to each program's dump, and the MIR case's and the clean
        check case's MIR dumps by `checked=false`;
      - under M27 those two `.ll`s differ by their `declare` of
        `nova_rt_net_connect_timeout_future`, and under M43 N aborts on
        both;
      - the WASM case differs under M39 by the resolution dump's listing
        of the builtins in scope, which then names `net_connect_timeout`
        in every program's, and under M41 by N aborting (std's `WASM_ONLY`
        builtins, seeded on WASM alone, the last of them named past the
        shortened `BUILTIN_NAMES`' end);
      - M42 changes none of them: none calls `http_parse_response` (the
        two `.ll`s only declare it), and the corpus shows it;
      - every other case agrees under every edit.

      So **no mutant shows `_102`'s own call, the reserved-word case's
      `http_parse_response` line, the check and MIR cases' own verdicts,
      or the WASM case's E0092**, which is the type checker's and which
      that case's resolution dump does not carry; they hold N against S0
      from here on.
    - **The three old goldens' `kind_name` arms** (Task 4) warn (E0104,
      seven a file) rather than fail before the client: a capitalised
      name no variant has binds; Step 2 shows the warnings by `nova
      check`.
    - **Task 6's tests** pass at once (decision 24): M2 shows
      `http_handler_deadline`'s red ("upstream: not closed"); the gate's
      golden, `http_handler_awaits`, has no mutant of its own: its red,
      E0001 for `get` before the client, was the prototype's part 3b's.
    - **`max_body_bytes`' doc example** (Task 4's code block, a doc test)
      cannot run before its code: M28 shows its red (Task 4, Steps 2 and
      4).
    - **`std/net`'s docs** (Task 2) are words; no test reads them, and the
      claims list holds two of their sentences by no test (the error is
      the last address's; `bind`'s blocking lookup, unchanged code), kept
      as the spec's words.
    Each such step says so, with its run.
27. **The split** is of the fixed tip's tree (`8180f0ae`) against
    `0e2fbc7a`, not a replay of the prototype's history: the task trees
    are the prototype's commits in the cut's order with the folding of
    decision 20, each applied cleanly by `git apply --3way`; each task's
    tests block is the test half of its tree against the last (whole test
    files under `crates/*/tests/` and `tests/runtime/`, N's pinned count
    in `selfhost/src/mir_tests.nova`, and in a Rust source file the hunks
    inside a top-level `#[cfg(test)]` module); its code block the rest.
28. **No dependency** (H1): no `Cargo.toml` or `Cargo.lock` line changes,
    so no block touches either and the lock's sha256 stays
    `523a0c5bcb3c8043...` (Task 9, Step 4); the Release workflow does not
    run (decision 36).
29. **The records' days** (ruling (a)): the split carries the placeholder
    `2026-12-..` in every own date; `redate.sh` writes the commit's day at
    Task 7 (`docs`, three places) and Task 8 (`records`, nine), checks
    each by its words, and leaves the dates of history and of file names
    as they are. A commit that falls on the next day runs `redate.sh` again
    and is amended before the next task.
30. **The rehearsal:** this plan's own text, applied in a detached tree on
    `0e2fbc7a` (removed after) with every day set to 2026-12-09 and again
    to 2026-12-10: the plan's commit, every block by `patch_block`, the
    dates, Task 7's and Task 8's checks and each commit; every tree its
    split commit's but for `docs/superpowers` and the dated lines, which
    hold the day where the split holds the placeholder
    (`$P/plan65/logs/applycheck-fix2-2026-12-09.log` and `-2026-12-10.log`,
    run again after each of the plan's two fact-checks). And on mixed
    days, after the plan's first fact-check: the plan's commit and Tasks 1
    to 6 on 2026-12-10, Task 7 on 2026-12-11 and Task 8 on 2026-12-12
    (`$P/plan65/fix1/sim-mixed.txt`); after its second, the second
    fact-check's own rehearsal, which also runs Task 9, Step 8's checks on
    Task 8's commit, on those same days and with every day 2026-12-09 and
    again 2026-12-10 (`$P/plan65/fix2/sim-mixed.txt`, `sim-d09.txt` and
    `sim-d10.txt`).
31. **Tasks 7 and 8 run no suite:** no build or test reads
    `nova-spec/*.md`, `docs/adr/*`, the Phase 6 plan or `CHANGELOG.md`
    (their mentions in the tests are comments); their checks are
    `claims67.py`, `redate.sh`, `cites67.py`, `recchk67.py` and the
    release notes. Task 9, Step 2's whole suite at the last commit holds
    them anyway.
32. **The toolchains:** both clippy commands on the local stable (1.97)
    at each code commit, and on CI's stable, 1.100, once at the last
    commit, its target directory removed after (58 s and 2 s in the
    replay, 9,337 MiB free before); each as CI writes it, with
    `--workspace` added, as the main session's checks of the prototype
    ran it (the root manifest is a virtual workspace, so it names the
    same crates). Rust 1.78's `cargo check --locked --workspace` under
    `-D warnings` once, at the last commit (49 s). The Playground job's
    wasm32 clippy, as `ci.yml` writes it, once at the last commit on the
    local stable (8 s). The MSRV job's wasm32 check needs a wasm32 target
    the local 1.78 lacks (no rustup change): CI runs it.
33. **This plan's commit and its day:** the file
    `docs/superpowers/plans/2026-12-09-phase-6-5a-the-http-client-and-handlers-that-await.md`,
    named for the day it was written; the spec's amendment appended in
    the same commit, headed `## Amendment (DAY)`, DAY the commit's UTC
    day, set by `sed` at the commit and checked (the step before Task 0);
    its items hold no day that a later step would make false.
34. **The disk** **(differs from 6.4's decision 33):** at least 9,000 MiB
    before `S`'s third run, not 8,950, since its third run here took up to
    2,516 MiB (8,950 would leave 6,434, under the 6,451 floor); under
    9,050, `dedup.py` first, which in the replay always gave 9,368 or
    more.
35. **The new tests, counted:** 26 in the workspace (`S` 2,922 to 2,948
    passed, 117 result lines throughout): seventeen of the runtime's
    library tests (seven in `net.rs`, three in `resolve.rs`, seven in
    `http.rs`) and nine in `run_tests.rs` (six goldens'
    `golden_three_ways` tests, `a_synchronous_handler_is_e0010`,
    `http_handler_deadline` and `http_abandoned_send`). None has a `cfg`
    or an `ignore`, and none needs Node or `clang`; `selfhost.rs` gains no
    test (its cases are files). So each system's Test count grows by 26,
    and no result line is added.
36. **CI's Expected,** for this pull request (Task 9, Step 10) and `main`
    after it (Task 10, Step 1), from #158's run (20 jobs; Test
    `2923/0/9`, `2920/0/9` and `2897/0/9` with 117 result lines; Selfhost
    73, 71 and 67 passed in 76.87, 97.17 and 96.42 s; the bootstrap
    9,563,840 bytes each, N's `.ll` 13,026,170; the playground 2,302,621
    bytes raw, 2,121,932 optimised, 710,597 gzipped) and `main`'s after it
    (Selfhost 73.75, 33.81 and 86.99 s):
    - **CI, 20 jobs, all green.** Test `2949/0/9`, `2946/0/9` and
      `2923/0/9` on Linux, macOS and Windows, 117 result lines each
      (decision 35; the IPv6 test passes there); the advisory `--ignored`
      step as before (9 on Linux and Windows; macOS's three GC tests may
      fail there, advisory). Selfhost 73, 71 and 67 passed, 3 ignored,
      `selfhost.rs`'s times scaled by the replay's ratio, ×1.120 (the
      lowest pair's, ×1.075): about 86 (83), 109 (104) and 108 (104) s
      from #158's, against the lines of 80, 100 and 110 s, so Linux's and
      macOS's are expected to be crossed and Windows' not; about 83, 38
      and 97 s from `main`'s after it. The lines are this plan's budgets,
      which CI does not enforce: a time past its line goes to the user as
      decision 21 says. The bootstrap: S1 == S2 == S3, its size recorded
      (with the release runtime CI links; 9,563,840 bytes each on #158,
      about 48 KB more expected, the runtime's code, which every program
      links whole), N's `.ll` 13,035,726 bytes from each, the replay's.
    - **Playground:** about 2,364,500 bytes raw, 2,178,900 optimised and
      727,100 gzipped: #158's 2,302,621, 2,121,932 and 710,597 scaled by
      the local `PGW` ratios, ×1.02685 raw (2,367,227 over 2,305,322),
      which the optimised size takes too, and ×1.02324 under `gzip -9`
      (731,477 over 714,866), each rounded to the hundred; the optimised
      size estimated, binaryen not being here; under ADR 0062's limit,
      5,000,000 bytes gzipped;
      Node's depth line as before; in Chromium, hello world's first
      compile under 2,000 ms, which the test checks, 84 cases, no throw,
      and 102 Runs.
    - **Browser:** the counters, `nova dev`, the router, `ssr.mjs`,
      `blog.mjs` and the release builds with `wasm-opt` green, on the
      moved handlers, under the pinned Playwright 1.56.1 (decision 41);
      and the Lighthouse gate, a median Performance score of at least 95
      over three runs on each page it measures, the blog's on its async
      handlers among them, which no run has measured since the handlers
      moved (Lighthouse is not here).
    - **MSRV (1.78):** the workspace's check and `nova-playground`'s
      wasm32 check, each with no warning; the `rust-cache` post step's
      known cargo 1.78 error (it reads a newer manifest's `edition2024`)
      recorded, not a failure, if it appears (it did on #158's run and
      `main`'s after it).
    - **Release:** no run. `.github/workflows/release.yml` runs on a pull
      request that changes its own file, `.github/scripts/**`,
      `crates/nova-cli/build.rs` or `build_support.rs`,
      `crates/nova-runtime/build.rs`, `crates/nova-cli/Cargo.toml`,
      `crates/nova-runtime/Cargo.toml`, `Cargo.toml`, `Cargo.lock`,
      `tools/vscode-nova/**` or `tools/install/**` (its `paths:`), and this
      pull request changes none of them (Task 9, Step 4 checks it). 6.5b's
      will (H1).
37. **GitHub, as it is now:** the main session does every push and GitHub
    action, `gh api` REST only (GraphQL and the porcelain refused): review
    threads and draft state under `repos/{owner}/{repo}/pulls/{n}/ccr/`;
    CI by `commits/{sha}/check-runs` and the actions runs and jobs; a
    job's log by a read-only helper into `$P/exec65/ci/`; the merge by `gh
    api -X PUT .../pulls/<n>/merge` with `merge_method=rebase` and the full
    head, after checking `main` has not moved; `subscribe_pr_activity` and
    `send_later` for waiting; a proxy 403 on a write a denial, told to the
    user, never worked around. The server rewrote the pull request body's
    last lines on #157: the body is sent once as Task 9, Step 9 gives it,
    re-sent once, read back, and the user told what it ends with; no loop.
38. **The mutants** (`mutants65.py`, Task 9, Step 1): 43, spec §5's 27 as
    the prototype ran them (part 1's `serve` mutant M1; part 3b's six, M2
    and M14 to M18; part 3a's join, M21; part 4a's nineteen, M3 to M13,
    M19, M20 and M22 to M27, with part 4b's run of #9, M11, against the
    split head and of `send` without its task, M2, against
    `http_abandoned_send`), revised where ruling (f) says (M3, M5, M27),
    part 4b's on `max_body_bytes`' default (M28), and fifteen the plan's
    first fact-check added for what no mutant before them shows failing:
    M29 to M38, so that each of the runtime's seventeen new unit tests
    fails under some mutant (decision 26); M39 to M43, one in each of N's
    tables no other touches, the two builtins taken in turn, each run on
    the resolution, HIR and MIR differentials: `STD_ONLY` without
    `NetConnectTimeout`, listed in `GLOBAL` instead (left out of every
    list, a builtin is visible nowhere in N, std's own call included: the
    differentials then fail at std's own part, and `_101`'s own call is
    refused alike, E0001 on both sides; that was the first run's,
    `$P/plan65/fix1disc/mut/M39-removal.log`), and `BUILTIN_VARIANTS`,
    `BUILTIN_NAMES`, `BUILTIN_LOWERING` and `RT_FUNC_VARIANTS`, each an
    entry left out; M39 to M41 fail all three differentials, M42 and M43
    the MIR one alone. Each is a throwaway edit run at the last commit by
    `mutrun65.py`, rebuilt after applying and after restoring, the tree
    clean after each; each run is under a time limit, its process group
    killed whole on it, and each group under `timeout 590`. All 43
    caught, each by exactly its expected tests, M1 to M28 at `3dbe6d4a`
    and M29 to M43 at `b8990e71`, whose code is the same, as is
    `bd7255e8`'s (no code changed since, so none ran again), in 21 to 174
    s; M29 to M43 first ran at `3dbe6d4a`, M39 to M43 with no expected
    set, theirs written from that run
    (`$P/plan65/fix1disc/mut/results.txt`). The seven groups of Task 9,
    Step 5 sum each group's replay times to at most 375 s, so with half
    again each fits its `timeout 590`.
39. **The check cost and the browser tests** (H11): Task 9, Step 4
    measures S0's and N's check of hello world and the playground's
    compile of it beside the base's own binaries, interleaved, as the
    prototype's part 4a did (`inter.py`, `pg-measure.mjs`), and runs the
    playground's Node and Chromium tests on the page `build.mjs` makes
    without `wasm-opt`, and the Browser job's `blog.mjs` and `ssr.mjs`.
    The figures go to the ledger; ADR 0067 keeps the prototype's, each
    labelled with its part.
40. **What no test holds, and what is left to CI:** the 11 claims of
    amendment item 38 and the 5 in part (Review Focus 8); the optimised
    playground's size (binaryen is not here); the package gate (its
    script fetches); the MSRV job's wasm32 check (decision 32); macOS and
    Windows, the lookup thread there and the seam's `#[cfg(windows)]`
    half (Review Focus 6); `ssr.mjs` under Playwright 1.56.1 and
    `blog.mjs --release` with `wasm-opt` (decision 41); the Browser job's
    Lighthouse gate, its median of at least 95 on each page, the blog on
    its async handlers among them (decision 36). The playground's
    Chromium test needs the installed browser: if Task 0 finds none, the
    Playground job's Chromium step alone runs it, and the pull request's
    body says so.
41. **The Browser job's two tests here:** `blog.mjs` passes on the moved
    handlers (8 s); `ssr.mjs` fails at `ssr.mjs:173`, "route.continue:
    Route is already handled!", under the installed Playwright (1.63),
    and the prototype found the same failure at the base, so it is the
    machine's, not 6.5a's: CI's job, pinned to 1.56.1, decides. It then
    leaves the `ssr-app-server` it built running (the replay stopped it by
    hand; the prototype's ran five hours), so Task 9, Step 4 stops each
    such server under `$P/exec65/` by its full path and checks none is
    left. `blog.mjs --release` needs `wasm-opt`, not here.
42. **The review and its fixes:** the records come before the review
    (spec §7 as approved), so a fix that changes what a record says, or
    moves a line ADR 0067 cites, brings the record and `cites67.py`'s
    rows up to date in the same commit, `6.5a: the review's fixes`, each
    record keeping the day Tasks 7 and 8 gave it (Task 9, Step 8).

### Before Task 0: the plan's commit and the user's answer (the main session's step)

The main session does this itself, before any task runs; it is no
subagent's step.

- [ ] **Step 1: This plan's commit** (decision 33), on
  `claude/loving-archimedes-frtf5q-65a` at `0e2fbc7a`, `git status --short`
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
  git checkout claude/loving-archimedes-frtf5q-65a
  git rev-parse --short=8 HEAD; git log --oneline -1
  ```

  Expected: nothing; the checkout; `0e2fbc7a` and `0e2fbc7a docs: the
  Phase 6.5a spec is approved`. Another head, or a tree that is not
  clean: stop, and nothing is committed. Then the message:

```sh
mkdir -p "$P/exec65"
cat > "$P/exec65/msg-65-plan.txt" <<'EOF'
Plan Phase 6.5a: the HTTP client and handlers that await, and the spec's dated amendment

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  Then, each a command of its own (the plan's and the amendment's drafts
  are the main session's, in `$P/plan65/`; `cp` copies the plan byte for
  byte):

  ```sh
  mkdir -p docs/superpowers/plans; cp "$P/plan65/plan-draft.md" docs/superpowers/plans/2026-12-09-phase-6-5a-the-http-client-and-handlers-that-await.md
  sed -n '1p' "$P/plan65/spec-amendment.md"
  { printf '\n'; sed "1s/^## Amendment ([0-9-]*)$/## Amendment ($(date -u +%F))/" "$P/plan65/spec-amendment.md"; } >> docs/superpowers/specs/2026-12-08-phase-6-5a-the-http-client-and-handlers-that-await-design.md
  grep -c "^## Amendment ($(date -u +%F))$" docs/superpowers/specs/2026-12-08-phase-6-5a-the-http-client-and-handlers-that-await-design.md
  git add docs/superpowers; git status --short
  git commit -F "$P/exec65/msg-65-plan.txt"
  TZ=UTC git log -1 --date=format-local:%Y-%m-%d --format=%ad; sed -n 's/^## Amendment (\([0-9-]*\))$/\1/p' docs/superpowers/specs/2026-12-08-phase-6-5a-the-http-client-and-handlers-that-await-design.md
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

**Files:** none in the repository. `$P/env65-exec.sh`, `$P/exec65/`,
`$P/ledger-65.md`.

- [ ] **Step 1: The env file, and the disk's script.** Write
  `$P/env65-exec.sh` with the Conventions' text, `P` and the repository's
  path filled in; `bash -n` it; then, in every tool call from here on,
  `source "$P/env65-exec.sh"` first. It prints nothing; `grep nova-limit
  /proc/self/cgroup` prints `N:pids:/nova-limit`. Then `dedup.py`, which
  the disk check calls for when `S`'s third run would start under 9,050
  MiB; still under 9,000 after it, the run does not start: stop and ask
  the main session (Global Constraints):

```sh
cat > "$P/exec65/dedup.py" <<'NOVA_65_EOF'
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
$EXEC/logs/dedup.log ($EXEC is $P/exec65 unless set); it prints how many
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
EXEC = os.environ.get("EXEC", f"{P}/exec65")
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
NOVA_65_EOF
```

- [ ] **Step 2: The branch and the disk.** `git log --oneline -2` shows this
  plan's commit on `0e2fbc7a`; `git status --short` prints nothing; `rustup
  toolchain list` lists `1.78.0` and `1.100.0`; `node -v` is v22 (the
  replay's v22.23.4); `clang-18 --version` is 18 (the replay's 18.1.3);
  `ls -d /opt/node-tools/node_modules/playwright` prints it (for Task 9,
  Step 4's browser tests); `echo
  "PLAYWRIGHT_BROWSERS_PATH=${PLAYWRIGHT_BROWSERS_PATH:-unset}"; ls -d
  "${PLAYWRIGHT_BROWSERS_PATH:-/opt/pw-browsers}"/chromium*-[0-9]*`
  prints where Playwright's browsers are and its Chromium there (the
  replay's: inherited from the session as `/opt/pw-browsers`, with
  `chromium-1243` and `chromium_headless_shell-1243`), each recorded in
  the ledger (Step 5); with none there, Task 9, Step 4's browser tests do
  not run here and CI alone runs them; `sha256sum Cargo.lock` prints
  `523a0c5bcb3c8043350aa12aceac2d31443474245c39fb7648deff461c810e97`; `ls
  "$P/proto65/base/nova-base.gz" "$P/proto65/n-base/selfhost"
  "$P/proto65/std-base/std/http/lib.nova" "$P/proto65/page-base/compiler.js"`
  lists the base's binaries, std and page for Task 9, Step 4's check cost
  (if they are gone, those base lines are left out and the ledger says
  so). The disk check, the log's first line: `dfchk "Task 0 Step 2, the
  start"`. Expected: at least 6,451 MiB (the replay began with 9,227; the
  plan's first fact-check read about 8,975, under Step 4's 9,000).
- [ ] **Step 3: The build.** Each a command of its own:

  ```sh
  dfchk "Task 0 Step 3, before the baseline's build"
  cargo build --locked --workspace
  cargo test --locked --workspace --no-run
  dfchk "Task 0 Step 3, after the build"
  ```

  Expected: each build `Finished`; each reading at least 6,451 MiB.
- [ ] **Step 4: The suite at the base.** `S` in three runs (prefix `s0`),
  then `SH > "$P/exec65/sh-0.txt" 2>&1` with its build, each as the
  Conventions' block writes it, with this step's labels. Expected, as the
  replay ran it: `1330 1 8` (120 s), `2 0 0` (1 s) and `1590 0 1` (217
  s): `2922 1 9 117`, the IPv6 test the one failure; `SH`: `73 passed; 0
  failed; 3 ignored`, `finished in` about 158 s (157.96 s; the
  prototype's part 4a, 179 to 198 s, on a busier machine); the replay
  read 9,243 MiB before the third run (no `dedup.py`) and 6,807 right
  after it. **This disk will read under 9,000 MiB before the third run:**
  about 8,975 at the fact-check, against the replay's 9,227 at its start.
  So, as the Conventions say, before the third run: `cleantmp`, then
  `python3 -I "$P/exec65/dedup.py"` (the fact-check's dry run found 5
  stale executables, about 375 MiB, which would give about 9,340), then
  `dfchk "Task 0 Step 4, before S's third run, after dedup.py"`. Still
  under 9,000: the third run does not start; the reading goes in the
  ledger, and the main session asks the user, Task 0 going on only on
  their word (nothing else in `target/` is removed by hand, and never
  `cargo clean`). Then `cleantmp`.
- [ ] **Step 5: The ledger.** Start `$P/ledger-65.md` with the date, the
  branch's head, the toolchains (`rustc -V` of stable, 1.100.0 and
  1.78.0), `node -v`, `clang-18 --version`'s first line, Playwright's
  browsers' directory and its Chromium (Step 2), the lock's sha256, the
  CPUs (`nproc`; the replay's 4), the disk, Steps 3 and 4's figures, and
  the execution style the user chose.

### Task 1: Handlers that await, under the request's one deadline

**Files:** create `crates/nova-cli/tests/selfhost/cases/check/http_a_sync_closure_as_a_handler_is_e0010.nova`,
`http_a_named_sync_fn_as_a_handler_is_e0010.nova`,
`http_an_async_fn_and_a_closure_calling_one_are_handlers.nova`,
`http_an_unawaited_dispatch_is_e0010.nova` and
`cases/mir/a_dispatch_awaits_its_stored_handler.nova` (amendment item 1);
modify `std/http/lib.nova` (the six handler types, `pub async fn
dispatch`, `serve`'s `answered`, the docs and their examples),
`std/ui/ssr/lib.nova`, `examples/03-http-server/src/main.nova` and its
`README.md`, `examples/07-fullstack-blog/src/server.nova`, the goldens
`tests/runtime/http_listen_on.nova`, `http_routes.nova`,
`http_server_dispatch.nova` and `http_server_wire.nova` (their `.stdout`
unchanged), `crates/nova-cli/tests/run_tests.rs`
(`a_synchronous_handler_is_e0010`, `http_handler_deadline`'s server
half) and the snapshot `stability__std_http.snap`.

- [ ] **Step 1: The message.**

```sh
cat > "$P/exec65/msg-65-t1.txt" <<'EOF'
std/http: handlers that await, under the request's one deadline

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

- [ ] **Step 2: The tests, and their failure.** `patch_block t1-tests`
  (the block below), then, each a command of its own:

  ```sh
  dfchk "Task 1 Step 2, before the build"
  cargo build --locked --workspace
  cargo test --locked --workspace --no-run > "$P/exec65/t1-fail.txt" 2>&1; echo "exit $?"
  cleantmp; dfchk "Task 1 Step 2, before the integration tests"
  CI=1 S --test run_tests --test wasm_tests --test stability --test index_complete -- http a_synchronous_handler std_public_signatures every_name > "$P/exec65/t1-int.txt" 2>&1; echo "exit $?"
  grep '^test result' "$P/exec65/t1-int.txt" | awk '{p += $4; f += $6; i += $8; n += 1} END {print p, f, i, n}'; grep '^test .* FAILED$' "$P/exec65/t1-int.txt"
  grep -h '^error\[E[0-9]*\]' "$P/exec65/t1-int.txt" | sort | uniq -c
  git status --short | grep -c 'snap.new'
  ```

  then `SH`'s build and `SH > "$P/exec65/sh-1t.txt" 2>&1` with the
  Conventions' block's disk checks, and `grep '^test result'
  "$P/exec65/sh-1t.txt"`. Expected: the build `Finished` (std, the
  examples and the tables are `0e2fbc7a`'s); `exit 0`; then `exit 101`,
  `17 8 0 4` and these eight FAILED: `http_handler_deadline` and the four
  moved goldens' tests, `http_listen_on_run`, `http_routes_run`,
  `http_server_dispatch_run` and `http_server_wire_run` (std's handlers
  are still `fn(Request) -> Response`, so the `async fn`s the tests pass
  are E0010 and the awaited `dispatch` E0087), `a_synchronous_handler_is_e0010`
  ("Unexpected success": the synchronous closure still checks),
  `std_public_signatures_match_their_snapshots` (`std_http`, "failed in
  line 38") and `every_name_in_the_corpora_is_indexed`
  (`tests/runtime/http_listen_on.nova` "does not check cleanly"); exactly

  ```
       38 error[E0010]: argument has type `fn(Request) -> Future<Response>` but `fn(Request) -> Response` was expected
       16 error[E0087]: `.await` expects a future, found `Response`
  ```

  then `0` (no `.snap.new`); and `SH`'s `73 passed; 0 failed; 3 ignored`
  (158.07 s): the five new cases and the moved goldens pass on both sides
  alike before the code (decision 26: N needed no change to check a stored
  async handler, so no mutant shows the cases' own verdicts).

<!-- patch t1-tests -->
````diff
diff --git a/crates/nova-cli/tests/run_tests.rs b/crates/nova-cli/tests/run_tests.rs
index 67eefdf4..dd95a543 100644
--- a/crates/nova-cli/tests/run_tests.rs
+++ b/crates/nova-cli/tests/run_tests.rs
@@ -9911,6 +9911,124 @@ fn http_server_wire_run() {
     run_with_and_without_stress("http_server_wire");
 }
 
+/// A synchronous handler is refused (6.5a spec §3.1, §5 item 4): from 6.5a a
+/// handler is `fn(Request) -> Future<Response>`, so a closure that returns a
+/// `Response` itself, passed to a route method, is E0010 with these words,
+/// read with `NO_COLOR`. The program is written to
+/// `nova-http-test-sync-handler`.
+#[test]
+fn a_synchronous_handler_is_e0010() {
+    let dir = std::env::temp_dir().join("nova-http-test-sync-handler");
+    let _ = std::fs::remove_dir_all(&dir);
+    std::fs::create_dir_all(&dir).expect("temp dir");
+    let file = dir.join("main.nova");
+    std::fs::write(
+        &file,
+        "fn main() {\n    let app = Server::new().get(\"/\", |_| Response::text(200, \"hi\"))\n}\n",
+    )
+    .expect("write the program");
+    let out = nova()
+        .env("NO_COLOR", "1")
+        .arg("check")
+        .arg(&file)
+        .assert()
+        .failure();
+    let stderr = String::from_utf8_lossy(&out.get_output().stderr).replace("\r\n", "\n");
+    let errors: Vec<&str> = stderr.lines().filter(|l| l.starts_with("error[")).collect();
+    assert_eq!(
+        errors,
+        ["error[E0010]: argument has type `fn(Request) -> Response` but `fn(Request) -> Future<Response>` was expected"],
+        "stderr: {stderr}"
+    );
+    let _ = std::fs::remove_dir_all(&dir);
+}
+
+/// The program [`http_handler_deadline`] runs: a server whose handler
+/// sleeps 12 seconds, past the request's 10-second deadline, and a client
+/// of the server's that sends one request, reads until the connection
+/// closes, and then waits until 14 seconds after it sent, so a handler that
+/// were resumed would have printed `resumed` by then.
+const HTTP_HANDLER_DEADLINE: &str = r#"// A handler that awaits past the request's one deadline (6.5a §3.1, H9).
+async fn slow(req: Request) -> Response {
+    sleep(Duration::from_millis(12000)).await
+    println("resumed")
+    Response::text(200, "too late")
+}
+
+async fn main() {
+    let l = match bind("127.0.0.1:0") {
+        Ok(l) => l
+        Err(e) => panic("bind: ${e.message}")
+    }
+    let port = match l.local_port() {
+        Ok(p) => p
+        Err(e) => panic("local_port: ${e.message}")
+    }
+    let _ = spawn(Server::new().get("/slow", slow).listen_on(l))
+    let s = match connect("127.0.0.1:${port}").await {
+        Ok(s) => s
+        Err(e) => panic("connect: ${e.message}")
+    }
+    let started = Instant::now()
+    let _ = match s.write(bytes_from_string("GET /slow HTTP/1.1\r\nHost: h\r\n\r\n")).await {
+        Ok(n) => n
+        Err(e) => panic("write: ${e.message}")
+    }
+    let mut got = 0
+    let mut open = true
+    while open {
+        match s.read_timeout(4096, 30000).await {
+            Ok(chunk) => { if chunk.len() == 0 { open = false } else { got = got + chunk.len() } }
+            Err(e) => {
+                println("read: ${e.message}")
+                open = false
+            }
+        }
+    }
+    let ms = started.elapsed().as_millis()
+    println("response bytes ${got}")
+    println("closed after ms ${ms}")
+    let left = 14000 - started.elapsed().as_millis()
+    if left > 0 { sleep(Duration::from_millis(left)).await }
+    exit(0)
+}
+"#;
+
+/// The request's one deadline covers its handler (6.5a spec §3.1, H9, §5
+/// item 3; the server's half, the client's in a later part): a handler that
+/// awaits past `SERVER_REQUEST_MS`, 10 seconds, has its connection closed
+/// with no response at about 10 seconds, and is never resumed. The program
+/// is written to `nova-http-test-deadline`, not a golden, so neither walk
+/// waits for it, and run once, under `nova run`. The bounds are wide (6.4's
+/// lesson, slow runners): at least 9.5 seconds, at most 60.
+#[test]
+fn http_handler_deadline() {
+    let dir = std::env::temp_dir().join("nova-http-test-deadline");
+    let _ = std::fs::remove_dir_all(&dir);
+    std::fs::create_dir_all(&dir).expect("temp dir");
+    let file = dir.join("main.nova");
+    std::fs::write(&file, HTTP_HANDLER_DEADLINE).expect("write the program");
+    let out = nova()
+        .arg("run")
+        .arg(&file)
+        .timeout(std::time::Duration::from_secs(180))
+        .assert()
+        .success();
+    let stdout = String::from_utf8_lossy(&out.get_output().stdout).replace("\r\n", "\n");
+    let lines: Vec<&str> = stdout.lines().collect();
+    assert_eq!(lines.len(), 2, "stdout: {stdout}");
+    assert_eq!(lines[0], "response bytes 0", "stdout: {stdout}");
+    let ms: u64 = lines[1]
+        .strip_prefix("closed after ms ")
+        .and_then(|n| n.parse().ok())
+        .unwrap_or_else(|| panic!("stdout: {stdout}"));
+    assert!(
+        (9_500..=60_000).contains(&ms),
+        "closed after {ms} ms, not within 9.5 to 60 s: {stdout}"
+    );
+    let _ = std::fs::remove_dir_all(&dir);
+}
+
 /// `std/process`'s `args()` under `nova run FILE -- ARGS`: index 0 is FILE as
 /// written, and an argument with spaces and an empty one each arrive whole.
 /// Run from the repository root so FILE is a fixed relative path. Design:
diff --git a/crates/nova-cli/tests/selfhost/cases/check/http_a_named_sync_fn_as_a_handler_is_e0010.nova b/crates/nova-cli/tests/selfhost/cases/check/http_a_named_sync_fn_as_a_handler_is_e0010.nova
new file mode 100644
index 00000000..52816dcd
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/check/http_a_named_sync_fn_as_a_handler_is_e0010.nova
@@ -0,0 +1,5 @@
+// A named synchronous `fn` from a `Request` to a `Response`, passed as a
+// handler, is E0010 too (6.5a §3.1, §3.7).
+fn hi(req: Request) -> Response { Response::text(200, "hi") }
+
+fn main() { let app = Server::new().fallback(hi) }
diff --git a/crates/nova-cli/tests/selfhost/cases/check/http_a_sync_closure_as_a_handler_is_e0010.nova b/crates/nova-cli/tests/selfhost/cases/check/http_a_sync_closure_as_a_handler_is_e0010.nova
new file mode 100644
index 00000000..be5402aa
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/check/http_a_sync_closure_as_a_handler_is_e0010.nova
@@ -0,0 +1,4 @@
+// A closure that returns a `Response` itself is not a handler: from 6.5a a
+// handler is `fn(Request) -> Future<Response>`, so the old form is E0010 in
+// both checkers (6.5a §3.1, §3.7).
+fn main() { let app = Server::new().get("/", |_| Response::text(200, "hi")) }
diff --git a/crates/nova-cli/tests/selfhost/cases/check/http_an_async_fn_and_a_closure_calling_one_are_handlers.nova b/crates/nova-cli/tests/selfhost/cases/check/http_an_async_fn_and_a_closure_calling_one_are_handlers.nova
new file mode 100644
index 00000000..5ae2e22f
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/check/http_an_async_fn_and_a_closure_calling_one_are_handlers.nova
@@ -0,0 +1,59 @@
+// The handler forms that check (6.5a §3.1, §3.7): a named `async fn`, a
+// closure whose body calls one, and a function returning such a closure, in
+// the route methods and the fallback; and, as `dispatch` keeps them, a record
+// field and an `Option` of the handler type, each called through a local and
+// awaited inside a `match` inside a `while`.
+record Named { name: String, handler: fn(Request) -> Future<Response> }
+
+async fn home(req: Request) -> Response { Response::text(200, "home") }
+
+async fn page(prefix: String, req: Request) -> Response {
+    Response::text(200, "${prefix} ${req.path}")
+}
+
+fn prefixed(prefix: String) -> fn(Request) -> Future<Response> { |req: Request| page(prefix, req) }
+
+async fn first(
+    hs: Vec<Named>,
+    spare: Option<fn(Request) -> Future<Response>>,
+    req: Request,
+) -> Response {
+    let mut i = 0
+    while i < hs.len() {
+        match hs.get(i) {
+            Some(n) => {
+                if n.name == req.path {
+                    let h = n.handler
+                    return h(req).await
+                }
+            }
+            None => {}
+        }
+        i = i + 1
+    }
+    match spare {
+        Some(h) => h(req).await
+        None => Response::not_found()
+    }
+}
+
+async fn main() {
+    let app = Server::new()
+        .get("/", home)
+        .post("/a", prefixed("a"))
+        .route(Patch, "/b", |req: Request| page("b", req))
+        .fallback(|req: Request| home(req))
+    let req = Request {
+        method: Get,
+        path: "/a",
+        headers: Map::new(),
+        body: bytes_from_string(""),
+        params: Map::new(),
+    }
+    let r = app.dispatch(req).await
+    let mut named: Vec<Named> = Vec::new()
+    named.push(Named { name: "/a", handler: home })
+    named.push(Named { name: "/b", handler: prefixed("b") })
+    let s = first(named, Some(home), req).await
+    println("${r.status} ${s.status}")
+}
diff --git a/crates/nova-cli/tests/selfhost/cases/check/http_an_unawaited_dispatch_is_e0010.nova b/crates/nova-cli/tests/selfhost/cases/check/http_an_unawaited_dispatch_is_e0010.nova
new file mode 100644
index 00000000..8b703195
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/check/http_an_unawaited_dispatch_is_e0010.nova
@@ -0,0 +1,14 @@
+// `dispatch` is an `async fn` from 6.5a: its result used as a `Response`
+// without `.await` is E0010, `Future<Response>` against `Response`
+// (6.5a §3.1, §3.7).
+async fn main() {
+    let req = Request {
+        method: Get,
+        path: "/",
+        headers: Map::new(),
+        body: bytes_from_string(""),
+        params: Map::new(),
+    }
+    let r: Response = Server::new().dispatch(req)
+    println("${r.status}")
+}
diff --git a/crates/nova-cli/tests/selfhost/cases/mir/a_dispatch_awaits_its_stored_handler.nova b/crates/nova-cli/tests/selfhost/cases/mir/a_dispatch_awaits_its_stored_handler.nova
new file mode 100644
index 00000000..6fa5d72e
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/mir/a_dispatch_awaits_its_stored_handler.nova
@@ -0,0 +1,20 @@
+// `Server::dispatch` reached from `main`, with a stored `async fn` handler, a
+// closure that calls one as the fallback, and the request awaited, so the
+// awaiting `dispatch` and its handlers lower to MIR alike in both compilers
+// (6.5a §3.7).
+async fn shown(req: Request) -> Response {
+    Response::text(200, "post ${req.params.get("id").unwrap_or("?")}")
+}
+
+async fn main() {
+    let app = Server::new().get("/posts/:id", shown).fallback(|req: Request| shown(req))
+    let req = Request {
+        method: Get,
+        path: "/posts/7",
+        headers: Map::new(),
+        body: bytes_from_string(""),
+        params: Map::new(),
+    }
+    let r = app.dispatch(req).await
+    println("${r.status} ${r.body.to_string().unwrap_or("")}")
+}
diff --git a/crates/nova-cli/tests/snapshots/stability__std_http.snap b/crates/nova-cli/tests/snapshots/stability__std_http.snap
index 73edc044..74849b59 100644
--- a/crates/nova-cli/tests/snapshots/stability__std_http.snap
+++ b/crates/nova-cli/tests/snapshots/stability__std_http.snap
@@ -69,16 +69,16 @@ pub record Response
 pub record Server
   (private fields)
   impl Server
-    pub fn delete(self, pattern: String, handler: fn(Request) -> Response) -> Server
-    pub fn dispatch(self, req: Request) -> Response
-    pub fn fallback(self, handler: fn(Request) -> Response) -> Server
-    pub fn get(self, pattern: String, handler: fn(Request) -> Response) -> Server
+    pub fn delete(self, pattern: String, handler: fn(Request) -> Future<Response>) -> Server
+    pub async fn dispatch(self, req: Request) -> Response
+    pub fn fallback(self, handler: fn(Request) -> Future<Response>) -> Server
+    pub fn get(self, pattern: String, handler: fn(Request) -> Future<Response>) -> Server
     pub async fn listen(self, addr: String) -> Result<(), IoError>
     pub async fn listen_on(self, l: TcpListener) -> Result<(), IoError>
     pub fn new() -> Server
-    pub fn post(self, pattern: String, handler: fn(Request) -> Response) -> Server
-    pub fn put(self, pattern: String, handler: fn(Request) -> Response) -> Server
-    pub fn route(self, method: Method, pattern: String, handler: fn(Request) -> Response) -> Server
+    pub fn post(self, pattern: String, handler: fn(Request) -> Future<Response>) -> Server
+    pub fn put(self, pattern: String, handler: fn(Request) -> Future<Response>) -> Server
+    pub fn route(self, method: Method, pattern: String, handler: fn(Request) -> Future<Response>) -> Server
 pub fn http_error_kind_of(code: Int) -> HttpErrorKind
 pub fn parse_offsets(buf: Bytes) -> [Int]
 pub fn parse_request_head(buf: Bytes, limits: Limits) -> Result<Option<Request>, HttpError>
diff --git a/tests/runtime/http_listen_on.nova b/tests/runtime/http_listen_on.nova
index cb3e4ba8..4cc6f91c 100644
--- a/tests/runtime/http_listen_on.nova
+++ b/tests/runtime/http_listen_on.nova
@@ -59,6 +59,12 @@ fn number(digits: String) -> Int {
     n
 }
 
+// The route's handler.
+async fn home(req: Request) -> Response { Response::text(200, "home") }
+
+// The fallback's handler.
+async fn nowhere(r: Request) -> Response { Response::text(404, "no page at ${r.path}") }
+
 async fn main() {
     let l = match bind("127.0.0.1:0") {
         Ok(l) => l
@@ -68,9 +74,7 @@ async fn main() {
         Ok(p) => p
         Err(e) => panic("local_port: ${e.message}")
     }
-    let app = Server::new()
-        .get("/", |_| Response::text(200, "home"))
-        .fallback(|r: Request| Response::text(404, "no page at ${r.path}"))
+    let app = Server::new().get("/", home).fallback(nowhere)
     let _ = spawn(app.listen_on(l))
 
     let s = match connect("127.0.0.1:${port}").await {
diff --git a/tests/runtime/http_routes.nova b/tests/runtime/http_routes.nova
index bb9b07bf..7c02914f 100644
--- a/tests/runtime/http_routes.nova
+++ b/tests/runtime/http_routes.nova
@@ -31,8 +31,8 @@ fn header(r: Response, name: String) -> String {
 
 // One line for `method` and `target` on `s`: the status, the `allow` header
 // when there is one, and the body.
-fn ask(s: Server, method: Method, target: String) -> String {
-    let r = s.dispatch(request(method, target))
+async fn ask(s: Server, method: Method, target: String) -> String {
+    let r = s.dispatch(request(method, target)).await
     let allow = match r.headers.get("allow") {
         Some(v) => " allow=[${v}]"
         None => ""
@@ -41,24 +41,33 @@ fn ask(s: Server, method: Method, target: String) -> String {
 }
 
 // A handler that names itself and every parameter its request holds, in a
-// fixed order of names.
-fn named(name: String) -> fn(Request) -> Response {
-    |r: Request| {
-        let keys = ["id", "c", "name", "a", "b"]
-        let mut shown = ""
-        let mut i = 0
-        while i < keys.len() {
-            match r.params.get(keys[i]) {
-                Some(v) => shown = "${shown} ${keys[i]}=${v}"
-                None => {}
-            }
-            i = i + 1
+// fixed order of names: a closure that calls an `async fn`.
+fn named(name: String) -> fn(Request) -> Future<Response> { |r: Request| naming(name, r) }
+
+// `named`'s answer.
+async fn naming(name: String, r: Request) -> Response {
+    let keys = ["id", "c", "name", "a", "b"]
+    let mut shown = ""
+    let mut i = 0
+    while i < keys.len() {
+        match r.params.get(keys[i]) {
+            Some(v) => shown = "${shown} ${keys[i]}=${v}"
+            None => {}
         }
-        Response::text(200, "${name}${shown} (${r.params.len()} params)")
+        i = i + 1
     }
+    Response::text(200, "${name}${shown} (${r.params.len()} params)")
+}
+
+// The handler of `/add`.
+async fn add(r: Request) -> Response { Response::text(200, "add ${r.path}") }
+
+// The fallback's handler.
+async fn fallback_page(r: Request) -> Response {
+    Response::text(404, "fallback ${r.path} (${r.params.len()} params)")
 }
 
-fn main() {
+async fn main() {
     let app = Server::new()
         .get("/", named("home"))
         .get("/posts/:id", named("show post"))
@@ -72,36 +81,36 @@ fn main() {
         .get("/a/:a/b/:b", named("two params"))
 
     println("-- each method")
-    println("GET / -> ${ask(app, Get, "/")}")
-    println("GET /posts/7 -> ${ask(app, Get, "/posts/7")}")
-    println("POST /posts/7/comments -> ${ask(app, Post, "/posts/7/comments")}")
-    println("PUT /notes/todo -> ${ask(app, Put, "/notes/todo")}")
-    println("DELETE /notes/todo -> ${ask(app, Delete, "/notes/todo")}")
-    println("PATCH /notes/todo -> ${ask(app, Patch, "/notes/todo")}")
-    println("PURGE /cache -> ${ask(app, Unknown("PURGE"), "/cache")}")
-    println("HEAD /health -> ${ask(app, Head, "/health")}")
+    println("GET / -> ${ask(app, Get, "/").await}")
+    println("GET /posts/7 -> ${ask(app, Get, "/posts/7").await}")
+    println("POST /posts/7/comments -> ${ask(app, Post, "/posts/7/comments").await}")
+    println("PUT /notes/todo -> ${ask(app, Put, "/notes/todo").await}")
+    println("DELETE /notes/todo -> ${ask(app, Delete, "/notes/todo").await}")
+    println("PATCH /notes/todo -> ${ask(app, Patch, "/notes/todo").await}")
+    println("PURGE /cache -> ${ask(app, Unknown("PURGE"), "/cache").await}")
+    println("HEAD /health -> ${ask(app, Head, "/health").await}")
 
     println("-- patterns and params")
-    println("GET /a/1/b/2 -> ${ask(app, Get, "/a/1/b/2")}")
-    println("GET /admin/posts/9/edit -> ${ask(app, Get, "/admin/posts/9/edit")}")
-    println("GET /posts/7/ -> ${ask(app, Get, "/posts/7/")}")
-    println("GET //posts//7 -> ${ask(app, Get, "//posts//7")}")
-    println("GET /posts/a%20b -> ${ask(app, Get, "/posts/a%20b")}")
-    println("GET /posts/a%2Fb -> ${ask(app, Get, "/posts/a%2Fb")}")
-    println("GET /posts/100% -> ${ask(app, Get, "/posts/100%")}")
-    println("GET /posts/%E2%9C%93 -> ${ask(app, Get, "/posts/%E2%9C%93")}")
-    println("GET /posts/%FF -> ${ask(app, Get, "/posts/%FF")}")
-    println("GET /%70osts/7 -> ${ask(app, Get, "/%70osts/7")}")
-    println("GET /posts -> ${ask(app, Get, "/posts")}")
-    println("GET /posts/7/edit -> ${ask(app, Get, "/posts/7/edit")}")
-    println("GET /Posts/7 -> ${ask(app, Get, "/Posts/7")}")
+    println("GET /a/1/b/2 -> ${ask(app, Get, "/a/1/b/2").await}")
+    println("GET /admin/posts/9/edit -> ${ask(app, Get, "/admin/posts/9/edit").await}")
+    println("GET /posts/7/ -> ${ask(app, Get, "/posts/7/").await}")
+    println("GET //posts//7 -> ${ask(app, Get, "//posts//7").await}")
+    println("GET /posts/a%20b -> ${ask(app, Get, "/posts/a%20b").await}")
+    println("GET /posts/a%2Fb -> ${ask(app, Get, "/posts/a%2Fb").await}")
+    println("GET /posts/100% -> ${ask(app, Get, "/posts/100%").await}")
+    println("GET /posts/%E2%9C%93 -> ${ask(app, Get, "/posts/%E2%9C%93").await}")
+    println("GET /posts/%FF -> ${ask(app, Get, "/posts/%FF").await}")
+    println("GET /%70osts/7 -> ${ask(app, Get, "/%70osts/7").await}")
+    println("GET /posts -> ${ask(app, Get, "/posts").await}")
+    println("GET /posts/7/edit -> ${ask(app, Get, "/posts/7/edit").await}")
+    println("GET /Posts/7 -> ${ask(app, Get, "/Posts/7").await}")
 
     println("-- a query takes no part")
-    println("GET /?ref=x -> ${ask(app, Get, "/?ref=x")}")
-    println("GET /posts/7?tab=2 -> ${ask(app, Get, "/posts/7?tab=2")}")
-    println("GET /posts/7/?a=1/2 -> ${ask(app, Get, "/posts/7/?a=1/2")}")
-    let adder = Server::new().get("/add", |r: Request| Response::text(200, "add ${r.path}"))
-    println("get(\"/add\"): GET /add?x=1 -> ${ask(adder, Get, "/add?x=1")}")
+    println("GET /?ref=x -> ${ask(app, Get, "/?ref=x").await}")
+    println("GET /posts/7?tab=2 -> ${ask(app, Get, "/posts/7?tab=2").await}")
+    println("GET /posts/7/?a=1/2 -> ${ask(app, Get, "/posts/7/?a=1/2").await}")
+    let adder = Server::new().get("/add", add)
+    println("get(\"/add\"): GET /add?x=1 -> ${ask(adder, Get, "/add?x=1").await}")
 
     println("-- the first route to match answers")
     let order = Server::new()
@@ -110,54 +119,52 @@ fn main() {
         .get("/posts/:c", named("never"))
         .post("/items/:id", named("post item"))
         .get("/items/:id", named("get item"))
-    println("GET /posts/new -> ${ask(order, Get, "/posts/new")}")
-    println("GET /posts/3 -> ${ask(order, Get, "/posts/3")}")
-    println("GET /items/4 -> ${ask(order, Get, "/items/4")}")
+    println("GET /posts/new -> ${ask(order, Get, "/posts/new").await}")
+    println("GET /posts/3 -> ${ask(order, Get, "/posts/3").await}")
+    println("GET /items/4 -> ${ask(order, Get, "/items/4").await}")
 
     println("-- 405 and allow")
-    println("POST / -> ${ask(app, Post, "/")}")
-    println("GET /posts/7/comments -> ${ask(app, Get, "/posts/7/comments")}")
-    println("POST /notes/todo -> ${ask(app, Post, "/notes/todo")}")
-    println("GET /cache -> ${ask(app, Get, "/cache")}")
-    println("HEAD / -> ${ask(app, Head, "/")}")
-    println("GET /health -> ${ask(app, Get, "/health")}")
+    println("POST / -> ${ask(app, Post, "/").await}")
+    println("GET /posts/7/comments -> ${ask(app, Get, "/posts/7/comments").await}")
+    println("POST /notes/todo -> ${ask(app, Post, "/notes/todo").await}")
+    println("GET /cache -> ${ask(app, Get, "/cache").await}")
+    println("HEAD / -> ${ask(app, Head, "/").await}")
+    println("GET /health -> ${ask(app, Get, "/health").await}")
     let twice = Server::new()
         .post("/form", named("first post"))
         .route(Unknown("PURGE"), "/form", named("purge"))
         .post("/:x", named("second post"))
         .put("/form", named("put"))
-    println("DELETE /form -> ${ask(twice, Delete, "/form")}")
-    let refused = twice.dispatch(request(Delete, "/form"))
+    println("DELETE /form -> ${ask(twice, Delete, "/form").await}")
+    let refused = twice.dispatch(request(Delete, "/form")).await
     println("405 content-type: ${header(refused, "content-type")}")
     println("405 content-length: ${header(refused, "content-length")}")
     let wire = refused.to_bytes().to_string().unwrap_or("")
     println("405 status line: ${wire.slice(0, wire.index_of("\r\n").unwrap_or(0))}")
 
     println("-- the fallback, for GET only")
-    let fb = app.fallback(
-        |r: Request| Response::text(404, "fallback ${r.path} (${r.params.len()} params)"),
-    )
-    println("GET /nope?x=1 -> ${ask(fb, Get, "/nope?x=1")}")
-    println("POST /nope -> ${ask(fb, Post, "/nope")}")
-    println("HEAD /nope -> ${ask(fb, Head, "/nope")}")
-    println("PUT /posts/7 -> ${ask(fb, Put, "/posts/7")}")
-    println("GET /posts/7 -> ${ask(fb, Get, "/posts/7")}")
-    println("GET /posts/7/comments -> ${ask(fb, Get, "/posts/7/comments")}")
+    let fb = app.fallback(fallback_page)
+    println("GET /nope?x=1 -> ${ask(fb, Get, "/nope?x=1").await}")
+    println("POST /nope -> ${ask(fb, Post, "/nope").await}")
+    println("HEAD /nope -> ${ask(fb, Head, "/nope").await}")
+    println("PUT /posts/7 -> ${ask(fb, Put, "/posts/7").await}")
+    println("GET /posts/7 -> ${ask(fb, Get, "/posts/7").await}")
+    println("GET /posts/7/comments -> ${ask(fb, Get, "/posts/7/comments").await}")
 
     println("-- 404")
-    println("GET /nope -> ${ask(app, Get, "/nope")}")
-    println("POST /nope -> ${ask(app, Post, "/nope")}")
-    println("empty server: GET / -> ${ask(Server::new(), Get, "/")}")
+    println("GET /nope -> ${ask(app, Get, "/nope").await}")
+    println("POST /nope -> ${ask(app, Post, "/nope").await}")
+    println("empty server: GET / -> ${ask(Server::new(), Get, "/").await}")
 
     println("-- a route method leaves its receiver alone")
     let base = Server::new().get("/a", named("a"))
     let more = base.post("/a", named("post a"))
-    println("base: POST /a -> ${ask(base, Post, "/a")}")
-    println("more: POST /a -> ${ask(more, Post, "/a")}")
+    println("base: POST /a -> ${ask(base, Post, "/a").await}")
+    println("more: POST /a -> ${ask(more, Post, "/a").await}")
 
     println("-- params are the router's")
     let raw = bytes_from_string("GET /posts/7 HTTP/1.1\r\n\r\n")
     let parsed = parse_request_head(raw, Limits::default()).unwrap().unwrap()
     println("parse_request_head: ${parsed.params.len()} params")
-    println("dispatched: ${ask(app, Get, parsed.path)}")
+    println("dispatched: ${ask(app, Get, parsed.path).await}")
 }
diff --git a/tests/runtime/http_server_dispatch.nova b/tests/runtime/http_server_dispatch.nova
index f2f68414..b3467d21 100644
--- a/tests/runtime/http_server_dispatch.nova
+++ b/tests/runtime/http_server_dispatch.nova
@@ -42,58 +42,80 @@ fn header(r: Response, name: String) -> String {
     }
 }
 
-fn status_of(s: Server, path: String) -> Int {
-    s.dispatch(request(Get, path)).status
-}
+async fn status_of(s: Server, path: String) -> Int { s.dispatch(request(Get, path)).await.status }
+
+// The handlers, each an `async fn` from a `Request` to a `Response`.
+async fn hello(r: Request) -> Response { Response::text(200, "Hello from Nova!") }
+
+async fn health(r: Request) -> Response { Response::json(status_ok()) }
+
+async fn echo(r: Request) -> Response { Response::text(200, r.path) }
+
+async fn page_a(r: Request) -> Response { Response::text(200, "a") }
+
+async fn page_b(r: Request) -> Response { Response::text(200, "b") }
+
+async fn page_c(r: Request) -> Response { Response::text(200, "c") }
+
+async fn fallback_page(r: Request) -> Response { Response::text(404, "fallback for ${r.path}") }
+
+async fn later_page(r: Request) -> Response { Response::text(200, "later") }
+
+async fn gone(r: Request) -> Response { Response::text(410, "gone") }
 
-fn main() {
-    let app = Server::new()
-        .get("/", |_| Response::text(200, "Hello from Nova!"))
-        .get("/health", |_| Response::json(status_ok()))
-        .get("/echo", |r: Request| Response::text(200, r.path))
+async fn main() {
+    let app = Server::new().get("/", hello).get("/health", health).get("/echo", echo)
 
-    let a = app.dispatch(request(Get, "/"))
+    let a = app.dispatch(request(Get, "/")).await
     println("GET / -> ${a.status} ${body_text(a)}")
-    let b = app.dispatch(request(Get, "/health"))
-    println("GET /health -> ${b.status} ${header(b, "content-type")} ${header(b, "content-length")} ${body_text(b)}")
-    let c = app.dispatch(request(Get, "/echo"))
+    let b = app.dispatch(request(Get, "/health")).await
+    println(
+        "GET /health -> ${b.status} ${header(b, "content-type")} ${header(b, "content-length")} ${body_text(b)}",
+    )
+    let c = app.dispatch(request(Get, "/echo")).await
     println("GET /echo -> ${c.status} ${body_text(c)}")
-    let q = app.dispatch(request(Get, "/echo?x=1"))
+    let q = app.dispatch(request(Get, "/echo?x=1")).await
     println("GET /echo?x=1 -> ${q.status} ${body_text(q)}")
-    let d = app.dispatch(request(Get, "/nope"))
+    let d = app.dispatch(request(Get, "/nope")).await
     println("GET /nope -> ${d.status}")
-    let e = app.dispatch(request(Post, "/"))
+    let e = app.dispatch(request(Post, "/")).await
     println("POST / -> ${e.status} allow ${header(e, "allow")}")
 
     // `get` leaves its receiver alone, so two servers built from one base do
     // not share the routes added to each other.
-    let base = Server::new().get("/a", |_| Response::text(200, "a"))
-    let s1 = base.get("/b", |_| Response::text(200, "b"))
-    let s2 = base.get("/c", |_| Response::text(200, "c"))
-    println("s1: /a ${status_of(s1, "/a")} /b ${status_of(s1, "/b")} /c ${status_of(s1, "/c")}")
-    println("s2: /a ${status_of(s2, "/a")} /b ${status_of(s2, "/b")} /c ${status_of(s2, "/c")}")
-    println("base: /a ${status_of(base, "/a")} /b ${status_of(base, "/b")} /c ${status_of(base, "/c")}")
-
-    let fb = app.fallback(|r: Request| Response::text(404, "fallback for ${r.path}"))
-    let f1 = fb.dispatch(request(Get, "/nope?x=1"))
+    let base = Server::new().get("/a", page_a)
+    let s1 = base.get("/b", page_b)
+    let s2 = base.get("/c", page_c)
+    println(
+        "s1: /a ${status_of(s1, "/a").await} /b ${status_of(s1, "/b").await} /c ${status_of(s1, "/c").await}",
+    )
+    println(
+        "s2: /a ${status_of(s2, "/a").await} /b ${status_of(s2, "/b").await} /c ${status_of(s2, "/c").await}",
+    )
+    println(
+        "base: /a ${status_of(base, "/a").await} /b ${status_of(base, "/b").await} /c ${status_of(base, "/c").await}",
+    )
+
+    let fb = app.fallback(fallback_page)
+    let f1 = fb.dispatch(request(Get, "/nope?x=1")).await
     println("fallback: GET /nope?x=1 -> ${f1.status} ${body_text(f1)}")
-    let f2 = fb.dispatch(request(Get, "/"))
+    let f2 = fb.dispatch(request(Get, "/")).await
     println("fallback: GET / -> ${f2.status} ${body_text(f2)}")
-    let f3 = fb.dispatch(request(Post, "/nope"))
+    let f3 = fb.dispatch(request(Post, "/nope")).await
     println("fallback: POST /nope -> ${f3.status} ${body_text(f3)}")
-    let f4 = fb.dispatch(request(Head, "/nope"))
+    let f4 = fb.dispatch(request(Head, "/nope")).await
     println("fallback: HEAD /nope -> ${f4.status} ${body_text(f4)}")
-    let later = fb.get("/later", |_| Response::text(200, "later"))
-    let l1 = later.dispatch(request(Get, "/later"))
-    let l2 = later.dispatch(request(Get, "/other"))
+    let later = fb.get("/later", later_page)
+    let l1 = later.dispatch(request(Get, "/later")).await
+    let l2 = later.dispatch(request(Get, "/other")).await
     println(
         "route after fallback: /later -> ${l1.status} ${body_text(l1)}, /other -> ${body_text(l2)}",
     )
-    let twice = fb.fallback(|_| Response::text(410, "gone"))
-    let t1 = twice.dispatch(request(Get, "/nope"))
+    let twice = fb.fallback(gone)
+    let t1 = twice.dispatch(request(Get, "/nope")).await
     println("second fallback: GET /nope -> ${t1.status} ${body_text(t1)}")
-    let a1 = app.dispatch(request(Get, "/nope"))
+    let a1 = app.dispatch(request(Get, "/nope")).await
     println("app after fallback: GET /nope -> ${a1.status} ${body_text(a1)}")
-    let f5 = fb.dispatch(request(Get, "/nope"))
+    let f5 = fb.dispatch(request(Get, "/nope")).await
     println("fallback after another: GET /nope -> ${body_text(f5)}")
 }
diff --git a/tests/runtime/http_server_wire.nova b/tests/runtime/http_server_wire.nova
index 7762e0ab..7bacae5e 100644
--- a/tests/runtime/http_server_wire.nova
+++ b/tests/runtime/http_server_wire.nova
@@ -77,9 +77,22 @@ fn number(digits: String) -> Int {
     n
 }
 
+// A post's page, with the query's `tab` and three cookies, one with a name a
+// cookie cannot have.
+async fn post_page(r: Request) -> Response {
+    let tab = r.query().get("tab").unwrap_or("none")
+    Response::html(200, "<p>post ${r.params.get("id").unwrap_or("?")}, tab ${tab}</p>")
+        .with_cookie(Cookie::new("seen", "1"))
+        .with_cookie(Cookie::new("bad name", "2"))
+        .with_cookie(Cookie::new("theme", "dark"))
+}
+
+// The login form.
+async fn login_form(r: Request) -> Response { Response::html(200, "<form method=\"post\"></form>") }
+
 // The answer to a login form: who it names, the session it came with, and
 // two cookies back, one the browser keeps and one that removes another.
-fn log_in(r: Request) -> Response {
+async fn log_in(r: Request) -> Response {
     let form = r.form()
     let sid = r.cookies().get("sid").unwrap_or("none")
     let mut session = Cookie::new("sid", "new.${form.get("name").unwrap_or("?")}")
@@ -88,6 +101,9 @@ fn log_in(r: Request) -> Response {
     Response::redirect(to).with_cookie(session).with_cookie(Cookie::expired("visitor"))
 }
 
+// The fallback's handler.
+async fn nowhere(r: Request) -> Response { Response::text(404, "no page at ${r.path}") }
+
 async fn main() {
     let l = match bind("127.0.0.1:0") {
         Ok(l) => l
@@ -98,19 +114,10 @@ async fn main() {
         Err(e) => panic("local_port: ${e.message}")
     }
     let app = Server::new()
-        .get(
-            "/posts/:id",
-            |r: Request| {
-                let tab = r.query().get("tab").unwrap_or("none")
-                Response::html(200, "<p>post ${r.params.get("id").unwrap_or("?")}, tab ${tab}</p>")
-                    .with_cookie(Cookie::new("seen", "1"))
-                    .with_cookie(Cookie::new("bad name", "2"))
-                    .with_cookie(Cookie::new("theme", "dark"))
-            },
-        )
-        .get("/login", |_| Response::html(200, "<form method=\"post\"></form>"))
+        .get("/posts/:id", post_page)
+        .get("/login", login_form)
         .post("/login", log_in)
-        .fallback(|r: Request| Response::text(404, "no page at ${r.path}"))
+        .fallback(nowhere)
     let _ = spawn(app.listen_on(l))
 
     let s = match connect("127.0.0.1:${port}").await {
````

- [ ] **Step 3: The code.** `patch_block t1-code` (the block below).

<!-- patch t1-code -->
````diff
diff --git a/examples/03-http-server/README.md b/examples/03-http-server/README.md
index 7b829a24..0da6d8d4 100644
--- a/examples/03-http-server/README.md
+++ b/examples/03-http-server/README.md
@@ -5,7 +5,7 @@ The smallest `std/http` server: two routes, and a clean exit on SIGTERM.
 ## What this demonstrates
 
 - **`std/http`'s `Server`:** `Server::new()`, `get(path, handler)` and
-  `listen(addr)`, with handlers written as closures.
+  `listen(addr)`, with handlers written as `async fn`s.
 - **`Response::text` and `Response::json`.**
 - **`std/log`:** `Log::init()` and `Log::info(...)`, which write to stderr.
 - **Graceful shutdown.** On SIGTERM or SIGINT (Ctrl+Break or Ctrl+C on Windows)
diff --git a/examples/03-http-server/src/main.nova b/examples/03-http-server/src/main.nova
index 2d01ce29..97b92252 100644
--- a/examples/03-http-server/src/main.nova
+++ b/examples/03-http-server/src/main.nova
@@ -26,12 +26,16 @@ fn status_ok() -> JsonValue {
     Object(m)
 }
 
+// The two handlers. A handler is an `async fn` from a `Request` to a
+// `Response`, passed by its name.
+async fn home(req: Request) -> Response { Response::text(200, "Hello from Nova!") }
+
+async fn health(req: Request) -> Response { Response::json(status_ok()) }
+
 async fn main() {
     Log::init()
 
-    let app = Server::new()
-        .get("/", |_| Response::text(200, "Hello from Nova!"))
-        .get("/health", |_| Response::json(status_ok()))
+    let app = Server::new().get("/", home).get("/health", health)
 
     Log::info("listening on :3000")
     app.listen("0.0.0.0:3000").await.unwrap()
diff --git a/examples/07-fullstack-blog/src/server.nova b/examples/07-fullstack-blog/src/server.nova
index 6258892e..0cf4c0fb 100644
--- a/examples/07-fullstack-blog/src/server.nova
+++ b/examples/07-fullstack-blog/src/server.nova
@@ -257,8 +257,9 @@ fn titles(posts: [Post]) -> [Post] {
 // session and the fields, once the form's CSRF token is found to be the
 // session's, and, for an admin's form, the session to be the admin's;
 // otherwise `403`, and nothing changes. The token is checked before any
-// other field is looked at.
-fn checked(
+// other field is looked at. An `async fn`, as a handler is: a route's
+// closure calls it.
+async fn checked(
     b: Blog,
     req: Request,
     admin: Bool,
@@ -280,7 +281,7 @@ fn checked(
 // --- The pages ---
 
 // `/`: the posts, newest first.
-fn home(b: Blog, req: Request) -> Response {
+async fn home(b: Blog, req: Request) -> Response {
     let v = visit(b, req)
     let mut d = base(b, v.session)
     d.posts = excerpts(b.store.newest_first())
@@ -288,7 +289,7 @@ fn home(b: Blog, req: Request) -> Response {
 }
 
 // `/posts/:id`: the post, its comments and the form.
-fn post_page(b: Blog, req: Request) -> Response {
+async fn post_page(b: Blog, req: Request) -> Response {
     let v = visit(b, req)
     match post_named(b, req) {
         Some(p) => {
@@ -302,7 +303,7 @@ fn post_page(b: Blog, req: Request) -> Response {
 }
 
 // `/login`: the form.
-fn login_page(b: Blog, req: Request) -> Response {
+async fn login_page(b: Blog, req: Request) -> Response {
     let v = visit(b, req)
     page(b, v, req, 200, base(b, v.session))
 }
@@ -316,7 +317,8 @@ fn admin_of(b: Blog, req: Request) -> Option<Session> {
 }
 
 // An admin's page: `then`'s, for the admin; anyone else goes to the login.
-fn for_admin(b: Blog, req: Request, then: fn(Visit) -> Response) -> Response {
+// An `async fn`, as a handler is: a route's closure calls it.
+async fn for_admin(b: Blog, req: Request, then: fn(Visit) -> Response) -> Response {
     match admin_of(b, req) {
         Some(s) => then(Visit { session: s, fresh: false })
         None => Response::redirect("/login")
@@ -476,11 +478,24 @@ fn delete_comment(b: Blog, req: Request, s: Session) -> Response {
 
 // --- The server ---
 
+// The not-found page, for a path that has only a `POST` route.
+async fn unrouted(b: Blog, req: Request) -> Response { missing(b, visit(b, req), req) }
+
+// The answer to a `GET` no route matches: a file of the built site, or the
+// not-found page.
+async fn from_dist(b: Blog, req: Request) -> Response {
+    match b.dist.file(req) {
+        Some(file) => file
+        None => missing(b, visit(b, req), req)
+    }
+}
+
 // The blog's routes, beside the built site. A path that has only a `POST`
 // route answers a `GET` with the not-found page, as any path without a page
-// does, rather than `405`.
+// does, rather than `405`. Each handler is a closure that calls an `async
+// fn` (`std/http`'s handler type, from 6.5a).
 fn server(b: Blog) -> Server {
-    let nowhere = |req: Request| missing(b, visit(b, req), req)
+    let nowhere = |req: Request| unrouted(b, req)
     Server::new()
         .get("/", |req: Request| home(b, req))
         .get("/posts/:id", |req: Request| post_page(b, req))
@@ -560,12 +575,7 @@ fn server(b: Blog) -> Server {
             ),
         )
         .get("/admin/comments/:id/delete", nowhere)
-        .fallback(
-            |req: Request| match b.dist.file(req) {
-                Some(file) => file
-                None => missing(b, visit(b, req), req)
-            },
-        )
+        .fallback(|req: Request| from_dist(b, req))
 }
 
 // One line from standard input, less its line end, or `None` when it is not
diff --git a/std/http/lib.nova b/std/http/lib.nova
index 631a7da6..cf5fb897 100644
--- a/std/http/lib.nova
+++ b/std/http/lib.nova
@@ -5,11 +5,12 @@
 //! pattern with `get`, `post`, `put`, `delete` or `route`, and one for every
 //! other `GET` with `fallback`, then `listen` on an address, or `listen_on` a
 //! listener already bound. A pattern such as `/posts/:id` puts the piece of
-//! the path it matched in the request's `params`. A handler is a plain
-//! function from a `Request` to a `Response`, so it cannot await anything.
-//! `Request`'s `query`, `form` and `cookies` read what a browser sends, and
-//! `Response`'s `html`, `redirect` and `with_cookie` build what it is sent
-//! back. `read_request`, `write_response` and `parse_request_head` are the
+//! the path it matched in the request's `params`. A handler is an `async fn`
+//! from a `Request` to a `Response`, or a closure that calls one, so it can
+//! await: its type is `fn(Request) -> Future<Response>`. `Request`'s
+//! `query`, `form` and `cookies` read what a browser sends, and `Response`'s
+//! `html`, `redirect` and `with_cookie` build what it is sent back.
+//! `read_request`, `write_response` and `parse_request_head` are the
 //! parts underneath, for serving a `std/net` `TcpStream` yourself. There is
 //! no HTTP client. Every module sees these names without an import, and a
 //! module's own definition of one of them shadows the one here.
@@ -21,29 +22,38 @@
 //! change from one run of a program to the next.
 //!
 //! `Server::listen` serves until the process is stopped, so this example
-//! has the server `dispatch` requests parsed from bytes, with no socket:
+//! has the server `dispatch` requests parsed from bytes, with no socket,
+//! awaiting each response:
 //!
 //! ```
-//! let app = Server::new()
-//!     .get("/hello", |_| Response::text(200, "hi"))
-//!     .get("/posts/:id", |r: Request| Response::text(200, "post ${r.params.get("id").unwrap()}"))
+//! async fn hello(req: Request) -> Response {
+//!     Response::text(200, "hi")
+//! }
 //!
-//! let raw = bytes_from_string("GET /hello HTTP/1.1\r\nHost: example\r\nX-Trace: abc\r\n\r\n")
-//! let req = parse_request_head(raw, Limits::default()).unwrap().unwrap()
-//! assert_eq(req.headers.get("x-trace").unwrap(), "abc") // names are lower-cased
+//! async fn show_post(req: Request) -> Response {
+//!     Response::text(200, "post ${req.params.get("id").unwrap()}")
+//! }
 //!
-//! let resp = app.dispatch(req)
-//! assert_eq(resp.status, 200)
-//! assert_eq(resp.headers.get("content-length").unwrap(), "2")
-//! let wire = resp.to_bytes().to_string().unwrap()
-//! assert(wire.starts_with("HTTP/1.1 200 OK\r\n"), "the status line comes first")
-//! assert(wire.ends_with("\r\n\r\nhi"), "then a blank line and the body")
+//! async fn main() {
+//!     let app = Server::new().get("/hello", hello).get("/posts/:id", show_post)
 //!
-//! // A pattern's `:id` takes the piece of the path it matched; the query
-//! // takes no part in matching.
-//! let post = bytes_from_string("GET /posts/7?tab=2 HTTP/1.1\r\n\r\n")
-//! let shown = app.dispatch(parse_request_head(post, Limits::default()).unwrap().unwrap())
-//! assert_eq(shown.body.to_string().unwrap(), "post 7")
+//!     let raw = bytes_from_string("GET /hello HTTP/1.1\r\nHost: example\r\nX-Trace: abc\r\n\r\n")
+//!     let req = parse_request_head(raw, Limits::default()).unwrap().unwrap()
+//!     assert_eq(req.headers.get("x-trace").unwrap(), "abc") // names are lower-cased
+//!
+//!     let resp = app.dispatch(req).await
+//!     assert_eq(resp.status, 200)
+//!     assert_eq(resp.headers.get("content-length").unwrap(), "2")
+//!     let wire = resp.to_bytes().to_string().unwrap()
+//!     assert(wire.starts_with("HTTP/1.1 200 OK\r\n"), "the status line comes first")
+//!     assert(wire.ends_with("\r\n\r\nhi"), "then a blank line and the body")
+//!
+//!     // A pattern's `:id` takes the piece of the path it matched; the query
+//!     // takes no part in matching.
+//!     let post = bytes_from_string("GET /posts/7?tab=2 HTTP/1.1\r\n\r\n")
+//!     let shown = app.dispatch(parse_request_head(post, Limits::default()).unwrap().unwrap()).await
+//!     assert_eq(shown.body.to_string().unwrap(), "post 7")
+//! }
 //! ```
 
 // Nova standard library -- HTTP/1.1, server side.
@@ -59,8 +69,13 @@
 // That alias does not parse -- measured, `P0001: expected type (in type
 // alias), found async` -- and a type alias of any kind is `E0900`, so
 // `Server` at the end of this file types each handler inline as
-// `fn(Request) -> Response`. A handler is therefore synchronous: it builds
-// its response without awaiting. Routes by method, `:name` parameters
+// `fn(Request) -> Future<Response>`, the type a named `async fn` from a
+// `Request` to a `Response` has: a handler awaits, and `dispatch` and `serve`
+// await it, under the request's one deadline (spec
+// docs/superpowers/specs/2026-12-08-phase-6-5a-the-http-client-and-handlers-that-await-design.md
+// §3.1; until 6.5a a handler was `fn(Request) -> Response`, synchronous).
+// Nova has no `async` closures, so a closure serves only by calling such a
+// function. Routes by method, `:name` parameters
 // (`req.params`), `405`, and the form, query and cookie readers shipped in
 // Phase 4.7 (docs/superpowers/specs/2026-10-21-phase-4-7-fullstack-blog-design.md
 // §3); there is no client. `Server::listen` shuts down gracefully on SIGTERM or SIGINT
@@ -1514,17 +1529,20 @@ pub async fn write_response(conn: TcpStream, resp: Response) -> Result<Int, IoEr
 // The router: `Server`.
 //
 // Written in Nova over the pieces above. Handlers are `fn(Request) ->
-// Response` values -- this module's header says why not section 6's
-// `Handler` alias -- so a handler is synchronous: it builds its response
-// without awaiting.
+// Future<Response>` values -- this module's header says why not section 6's
+// `Handler` alias -- so a handler is an `async fn`, or a closure that calls
+// one, and may await: `dispatch` awaits it, and `serve` awaits `dispatch`
+// and the write under the request's one deadline.
 
 // How often `Server::listen` and every connection it serves look at the
 // shutdown flag, in milliseconds. A signal is noticed within one tick.
 const SERVER_TICK_MS: Int = 100
 
 // How long one request may take, in milliseconds: from the moment `serve`
-// takes it up until its response has been written. A stalled client is
-// dropped at this deadline, so a shutdown always finishes.
+// takes it up until its handler has answered and its response has been
+// written, the handler's every await included. A stalled client, or a
+// handler still waiting, is dropped at this deadline, so a shutdown always
+// finishes.
 const SERVER_REQUEST_MS: Int = 10000
 
 // A routing table, and the handler of a `GET` no route matches. Build one
@@ -1539,11 +1557,22 @@ const SERVER_REQUEST_MS: Int = 10000
 /// `delete` or `route` for each route, and `fallback` for the `GET`s no route
 /// matches, then serve it with `listen`, or `listen_on` a listener already
 /// bound. `dispatch` says which handler answers a request.
-pub record Server { routes: Vec<Route>, unmatched: Option<fn(Request) -> Response> }
+///
+/// A handler is `fn(Request) -> Future<Response>`: an `async fn` that takes
+/// a `Request` and returns a `Response`, passed by its name, as in
+/// `.get("/", home)`, or, where it needs values from around it, a closure
+/// that calls one, as in `|req: Request| page(store, req)`. A closure that
+/// returns a `Response` itself, such as `|_| Response::text(200, "hi")`, is
+/// `E0010`, a type mismatch.
+///
+/// A handler runs in turns: at each `.await` in it, the handlers of other
+/// connections run, so what they share, such as a store or a session table,
+/// can change between two lines of one handler.
+pub record Server { routes: Vec<Route>, unmatched: Option<fn(Request) -> Future<Response>> }
 
 // One route: the method it answers, its pattern's pieces, as `path_pieces`
 // splits it once when the route is added, and its handler.
-record Route { method: Method, pattern: [String], handler: fn(Request) -> Response }
+record Route { method: Method, pattern: [String], handler: fn(Request) -> Future<Response> }
 
 // A request read off a connection, and the bytes that followed it: a
 // pipelined next request, or the start of one.
@@ -1568,18 +1597,26 @@ impl Server {
     /// takes no part: `/add` matches `/add?x=1`, and so does `/add/`.
     ///
     /// ```
-    /// let app = Server::new()
-    ///     .get("/", |_| Response::text(200, "home"))
-    ///     .get("/posts/:id", |r: Request| Response::text(200, "post ${r.params.get("id").unwrap()}"))
-    /// let get = |target: String| parse_request_head(
-    ///     bytes_from_string("GET ${target} HTTP/1.1\r\n\r\n"),
-    ///     Limits::default(),
-    /// ).unwrap().unwrap()
-    /// assert_eq(app.dispatch(get("/?ref=mail")).body.to_string().unwrap(), "home")
-    /// assert_eq(app.dispatch(get("/posts/a%20b/")).body.to_string().unwrap(), "post a b")
-    /// assert_eq(app.dispatch(get("/posts/7/edit")).status, 404)
+    /// async fn home(req: Request) -> Response {
+    ///     Response::text(200, "home")
+    /// }
+    ///
+    /// async fn show_post(req: Request) -> Response {
+    ///     Response::text(200, "post ${req.params.get("id").unwrap()}")
+    /// }
+    ///
+    /// async fn main() {
+    ///     let app = Server::new().get("/", home).get("/posts/:id", show_post)
+    ///     let get = |target: String| parse_request_head(
+    ///         bytes_from_string("GET ${target} HTTP/1.1\r\n\r\n"),
+    ///         Limits::default(),
+    ///     ).unwrap().unwrap()
+    ///     assert_eq(app.dispatch(get("/?ref=mail")).await.body.to_string().unwrap(), "home")
+    ///     assert_eq(app.dispatch(get("/posts/a%20b/")).await.body.to_string().unwrap(), "post a b")
+    ///     assert_eq(app.dispatch(get("/posts/7/edit")).await.status, 404)
+    /// }
     /// ```
-    pub fn get(self, pattern: String, handler: fn(Request) -> Response) -> Server {
+    pub fn get(self, pattern: String, handler: fn(Request) -> Future<Response>) -> Server {
         self.route(Get, pattern, handler)
     }
 
@@ -1588,15 +1625,23 @@ impl Server {
     /// `route(Post, pattern, handler)`, which says how a pattern matches.
     ///
     /// ```
-    /// let app = Server::new()
-    ///     .get("/posts/:id", |_| Response::html(200, "<form method=post>…</form>"))
-    ///     .post("/posts/:id", |r: Request| Response::redirect("/posts/${r.params.get("id").unwrap()}"))
-    /// let raw = bytes_from_string("POST /posts/7 HTTP/1.1\r\nContent-Length: 0\r\n\r\n")
-    /// let saved = app.dispatch(parse_request_head(raw, Limits::default()).unwrap().unwrap())
-    /// assert_eq(saved.status, 303)
-    /// assert_eq(saved.headers.get("location").unwrap(), "/posts/7")
+    /// async fn edit(req: Request) -> Response {
+    ///     Response::html(200, "<form method=post>…</form>")
+    /// }
+    ///
+    /// async fn save(req: Request) -> Response {
+    ///     Response::redirect("/posts/${req.params.get("id").unwrap()}")
+    /// }
+    ///
+    /// async fn main() {
+    ///     let app = Server::new().get("/posts/:id", edit).post("/posts/:id", save)
+    ///     let raw = bytes_from_string("POST /posts/7 HTTP/1.1\r\nContent-Length: 0\r\n\r\n")
+    ///     let saved = app.dispatch(parse_request_head(raw, Limits::default()).unwrap().unwrap()).await
+    ///     assert_eq(saved.status, 303)
+    ///     assert_eq(saved.headers.get("location").unwrap(), "/posts/7")
+    /// }
     /// ```
-    pub fn post(self, pattern: String, handler: fn(Request) -> Response) -> Server {
+    pub fn post(self, pattern: String, handler: fn(Request) -> Future<Response>) -> Server {
         self.route(Post, pattern, handler)
     }
 
@@ -1605,12 +1650,18 @@ impl Server {
     /// `route(Put, pattern, handler)`, which says how a pattern matches.
     ///
     /// ```
-    /// let app = Server::new().put("/notes/:name", |r: Request| Response::text(200, "stored ${r.body.len()} bytes"))
-    /// let raw = bytes_from_string("PUT /notes/todo HTTP/1.1\r\n\r\n")
-    /// let req = parse_request_head(raw, Limits::default()).unwrap().unwrap()
-    /// assert_eq(app.dispatch(req).body.to_string().unwrap(), "stored 0 bytes")
+    /// async fn store(req: Request) -> Response {
+    ///     Response::text(200, "stored ${req.body.len()} bytes")
+    /// }
+    ///
+    /// async fn main() {
+    ///     let app = Server::new().put("/notes/:name", store)
+    ///     let raw = bytes_from_string("PUT /notes/todo HTTP/1.1\r\n\r\n")
+    ///     let req = parse_request_head(raw, Limits::default()).unwrap().unwrap()
+    ///     assert_eq(app.dispatch(req).await.body.to_string().unwrap(), "stored 0 bytes")
+    /// }
     /// ```
-    pub fn put(self, pattern: String, handler: fn(Request) -> Response) -> Server {
+    pub fn put(self, pattern: String, handler: fn(Request) -> Future<Response>) -> Server {
         self.route(Put, pattern, handler)
     }
 
@@ -1619,12 +1670,18 @@ impl Server {
     /// `route(Delete, pattern, handler)`, which says how a pattern matches.
     ///
     /// ```
-    /// let app = Server::new().delete("/notes/:name", |_| Response::text(204, ""))
-    /// let raw = bytes_from_string("DELETE /notes/todo HTTP/1.1\r\n\r\n")
-    /// let req = parse_request_head(raw, Limits::default()).unwrap().unwrap()
-    /// assert_eq(app.dispatch(req).status, 204)
+    /// async fn remove(req: Request) -> Response {
+    ///     Response::text(204, "")
+    /// }
+    ///
+    /// async fn main() {
+    ///     let app = Server::new().delete("/notes/:name", remove)
+    ///     let raw = bytes_from_string("DELETE /notes/todo HTTP/1.1\r\n\r\n")
+    ///     let req = parse_request_head(raw, Limits::default()).unwrap().unwrap()
+    ///     assert_eq(app.dispatch(req).await.status, 204)
+    /// }
     /// ```
-    pub fn delete(self, pattern: String, handler: fn(Request) -> Response) -> Server {
+    pub fn delete(self, pattern: String, handler: fn(Request) -> Future<Response>) -> Server {
         self.route(Delete, pattern, handler)
     }
 
@@ -1650,16 +1707,22 @@ impl Server {
     /// `dispatch` says which of several matching routes answers.
     ///
     /// ```
-    /// let app = Server::new().route(Patch, "/notes/:name", |r: Request| Response::text(200, "patched ${r.params.get("name").unwrap()}"))
-    /// let raw = bytes_from_string("PATCH /notes/to%2Fdo HTTP/1.1\r\n\r\n")
-    /// let req = parse_request_head(raw, Limits::default()).unwrap().unwrap()
-    /// assert_eq(app.dispatch(req).body.to_string().unwrap(), "patched to/do")
+    /// async fn patch(req: Request) -> Response {
+    ///     Response::text(200, "patched ${req.params.get("name").unwrap()}")
+    /// }
+    ///
+    /// async fn main() {
+    ///     let app = Server::new().route(Patch, "/notes/:name", patch)
+    ///     let raw = bytes_from_string("PATCH /notes/to%2Fdo HTTP/1.1\r\n\r\n")
+    ///     let req = parse_request_head(raw, Limits::default()).unwrap().unwrap()
+    ///     assert_eq(app.dispatch(req).await.body.to_string().unwrap(), "patched to/do")
+    /// }
     /// ```
     pub fn route(
         self,
         method: Method,
         pattern: String,
-        handler: fn(Request) -> Response,
+        handler: fn(Request) -> Future<Response>,
     ) -> Server {
         let mut rs: Vec<Route> = Vec::new()
         let mut i = 0
@@ -1687,22 +1750,30 @@ impl Server {
     /// `dispatch` says. The request it gets has no `params`.
     ///
     /// ```
-    /// let app = Server::new()
-    ///     .get("/", |_| Response::text(200, "home"))
-    ///     .fallback(|r: Request| Response::text(404, "no page at ${r.path}"))
-    /// let get = |path: String| Request {
-    ///     method: Get,
-    ///     path: path,
-    ///     headers: Map::new(),
-    ///     body: bytes_from_string(""),
-    ///     params: Map::new(),
+    /// async fn home(req: Request) -> Response {
+    ///     Response::text(200, "home")
+    /// }
+    ///
+    /// async fn nowhere(req: Request) -> Response {
+    ///     Response::text(404, "no page at ${req.path}")
+    /// }
+    ///
+    /// async fn main() {
+    ///     let app = Server::new().get("/", home).fallback(nowhere)
+    ///     let get = |path: String| Request {
+    ///         method: Get,
+    ///         path: path,
+    ///         headers: Map::new(),
+    ///         body: bytes_from_string(""),
+    ///         params: Map::new(),
+    ///     }
+    ///     assert_eq(app.dispatch(get("/")).await.body.to_string().unwrap(), "home")
+    ///     let missing = app.dispatch(get("/nope?x=1")).await
+    ///     assert_eq(missing.status, 404)
+    ///     assert_eq(missing.body.to_string().unwrap(), "no page at /nope?x=1")
     /// }
-    /// assert_eq(app.dispatch(get("/")).body.to_string().unwrap(), "home")
-    /// let missing = app.dispatch(get("/nope?x=1"))
-    /// assert_eq(missing.status, 404)
-    /// assert_eq(missing.body.to_string().unwrap(), "no page at /nope?x=1")
     /// ```
-    pub fn fallback(self, handler: fn(Request) -> Response) -> Server {
+    pub fn fallback(self, handler: fn(Request) -> Future<Response>) -> Server {
         Server { routes: self.routes, unmatched: Some(handler) }
     }
 
@@ -1710,7 +1781,11 @@ impl Server {
     // method and pattern match, else `405` naming the methods of the routes
     // whose pattern matches, else the fallback's for a GET, else
     // `Response::not_found()`. Socket-free, so a test can call it directly.
-    /// Returns the response to `req`.
+    // An `async fn` since 6.5a: it awaits the handler that answers (spec
+    // docs/superpowers/specs/2026-12-08-phase-6-5a-the-http-client-and-handlers-that-await-design.md
+    // §3.1).
+    /// Returns the response to `req`, from the handler that answers it, once
+    /// that handler has finished.
     ///
     /// The routes are tried in the order they were added, and the first
     /// whose method and pattern both match `req` answers: its handler gets
@@ -1724,18 +1799,26 @@ impl Server {
     /// only by a route added for it.
     ///
     /// It touches no connection, so a test can call it directly with a
-    /// `Request` it builds.
+    /// `Request` it builds, and await what it returns.
     ///
     /// ```
-    /// let app = Server::new()
-    ///     .get("/login", |_| Response::html(200, "<form>…</form>"))
-    ///     .post("/login", |_| Response::redirect("/admin"))
-    /// let raw = bytes_from_string("DELETE /login HTTP/1.1\r\n\r\n")
-    /// let refused = app.dispatch(parse_request_head(raw, Limits::default()).unwrap().unwrap())
-    /// assert_eq(refused.status, 405)
-    /// assert_eq(refused.headers.get("allow").unwrap(), "GET, POST")
+    /// async fn login_form(req: Request) -> Response {
+    ///     Response::html(200, "<form>…</form>")
+    /// }
+    ///
+    /// async fn log_in(req: Request) -> Response {
+    ///     Response::redirect("/admin")
+    /// }
+    ///
+    /// async fn main() {
+    ///     let app = Server::new().get("/login", login_form).post("/login", log_in)
+    ///     let raw = bytes_from_string("DELETE /login HTTP/1.1\r\n\r\n")
+    ///     let refused = app.dispatch(parse_request_head(raw, Limits::default()).unwrap().unwrap()).await
+    ///     assert_eq(refused.status, 405)
+    ///     assert_eq(refused.headers.get("allow").unwrap(), "GET, POST")
+    /// }
     /// ```
-    pub fn dispatch(self, req: Request) -> Response {
+    pub async fn dispatch(self, req: Request) -> Response {
         let target = req.path
         let path = match target.index_of("?") {
             Some(at) => target.slice(0, at)
@@ -1762,7 +1845,7 @@ impl Server {
                                         body: req.body,
                                         params: params,
                                     },
-                                )
+                                ).await
                             }
                             if !holds(allowed, name) { allowed.push(name) }
                         }
@@ -1787,7 +1870,7 @@ impl Server {
         match req.method {
             Get => {
                 match self.unmatched {
-                    Some(h) => h(req)
+                    Some(h) => h(req).await
                     None => Response::not_found()
                 }
             }
@@ -1831,9 +1914,10 @@ impl Server {
     /// and they are answered in order, including requests sent before the
     /// previous response arrived; a `Connection: close` header does not close
     /// it. Requests are limited as `Limits::default()` says. A malformed or
-    /// oversized request, or one not read and answered within 10 seconds of
-    /// the server starting on it, closes its connection without a response.
-    /// No `100 Continue` is ever sent.
+    /// oversized request, or one not read, handled and answered within 10
+    /// seconds of the server starting on it, closes its connection without a
+    /// response: the 10 seconds cover every await of its handler, which is
+    /// then never resumed. No `100 Continue` is ever sent.
     ///
     /// On SIGTERM or SIGINT (Ctrl+C or Ctrl+Break on Windows) it stops
     /// accepting within about a tenth of a second, and returns `Ok(())`.
@@ -1905,9 +1989,13 @@ impl Server {
 //   time. EOF closes; a timeout closes once the shutdown flag is set and
 //   otherwise keeps waiting.
 // - **In flight (buffer not empty):** a request is taken up -- its deadline
-//   starts now -- read to completion by `read_in_flight`, and answered. The
-//   response is written under the same deadline, so a peer that stops
-//   reading cannot hold the connection forever either. A request taken up
+//   starts now -- read to completion by `read_in_flight`, and answered by
+//   `answered`: the handler and the write are one future under the same
+//   deadline, so neither a handler that keeps awaiting nor a peer that stops
+//   reading can hold the connection forever. Past the deadline the handler's
+//   future is abandoned, never resumed (spec
+//   docs/superpowers/specs/2026-12-08-phase-6-5a-the-http-client-and-handlers-that-await-design.md
+//   §3.1, H9). A request taken up
 //   after a stop gets no further reads: it is answered only if it has already
 //   arrived whole, so a peer that keeps sending cannot hold the connection
 //   open either.
@@ -1939,10 +2027,7 @@ async fn serve(s: Server, conn: TcpStream) {
                 Some(f) => {
                     buf = f.rest
                     let left = SERVER_REQUEST_MS - started.elapsed().as_millis()
-                    match timeout(
-                        Duration::from_millis(left),
-                        write_response(conn, s.dispatch(f.req)),
-                    ).await {
+                    match timeout(Duration::from_millis(left), answered(s, conn, f.req)).await {
                         Ok(w) => {
                             match w {
                                 Ok(n) => {
@@ -1961,6 +2046,13 @@ async fn serve(s: Server, conn: TcpStream) {
     let _ = conn.close().await
 }
 
+// The response to `req`, written to `conn`: one future, so the request's
+// deadline bounds the handler and the write together.
+async fn answered(s: Server, conn: TcpStream, req: Request) -> Result<Int, IoError> {
+    let resp = s.dispatch(req).await
+    write_response(conn, resp).await
+}
+
 // The request at the front of `first`, reading more from `conn` as needed, or
 // `None` to close the connection. The head is parsed from at most
 // `max_head_bytes` of the buffer, so bytes buffered behind it -- a body, or a
diff --git a/std/ui/ssr/lib.nova b/std/ui/ssr/lib.nova
index 4b325644..43226f2d 100644
--- a/std/ui/ssr/lib.nova
+++ b/std/ui/ssr/lib.nova
@@ -60,7 +60,9 @@
 // `GET`: a file the build's manifest lists, a 404 for any other name with a
 // `.`, or a page. A file is read when it is
 // asked for, through the builtins `std/fs` is written on, since a handler
-// cannot await; no path outside the manifest is ever read, so there is no
+// could not await when this was written (it can from 6.5a, and `file` stays
+// synchronous until the reads are made to await); no path outside the
+// manifest is ever read, so there is no
 // traversal to refuse; and a manifest's path that would leave `dist`, with
 // a piece that is empty, `.` or `..`, is never served either. Given
 // `--ssg <dir>`, `serve` writes the static routes' pages instead of
@@ -313,8 +315,12 @@ pub async fn serve(site: Site) -> Result<(), IoError> {
 record Served { dist: Dist, routes: [Route], render: fn(String) -> Page }
 
 // The response to a `GET` of `req.path` (spec 4.6 §6.3). `Server` sends any
-// other method `not_found` before it asks.
-fn answer(s: Served, req: Request) -> Response {
+// other method `not_found` before it asks. An `async fn` since 6.5a, as
+// `std/http`'s handlers are (spec
+// docs/superpowers/specs/2026-12-08-phase-6-5a-the-http-client-and-handlers-that-await-design.md
+// §3.1), its body unchanged: the site's files are still read through
+// `std/fs`'s builtins, without awaiting.
+async fn answer(s: Served, req: Request) -> Response {
     match s.dist.file(req) {
         Some(listed) => return listed
         None => {}
@@ -336,13 +342,19 @@ fn answer(s: Served, req: Request) -> Response {
 /// fallback:
 ///
 /// ```ignore
+/// // `post_page` and `add_comment` are the program's own `async fn`s, each
+/// // returning a `Response`, as every handler does.
+/// async fn unrouted(dist: Dist, req: Request) -> Response {
+///     match dist.file(req) {
+///         Some(file) => file
+///         None => dist.respond(404, page_with(req.path, not_found_data(), App))
+///     }
+/// }
+///
 /// let app = Server::new()
 ///     .get("/posts/:id", |req: Request| post_page(store, dist, req))
 ///     .post("/posts/:id/comments", |req: Request| add_comment(store, req))
-///     .fallback(|req: Request| match dist.file(req) {
-///         Some(file) => file
-///         None => dist.respond(404, page_with(req.path, not_found_data(), App))
-///     })
+///     .fallback(|req: Request| unrouted(dist, req))
 /// ```
 pub record Dist {
     // The directory, as `open` was given it.
@@ -384,6 +396,14 @@ impl Dist {
     /// import ui::ssr::{Dist, page_with}
     /// import app::{App, Data}
     ///
+    /// async fn home(dist: Dist, req: Request) -> Response {
+    ///     dist.respond(200, page_with(req.path, Data { names: [] }, App))
+    /// }
+    ///
+    /// async fn from_dist(dist: Dist, req: Request) -> Response {
+    ///     dist.file(req).unwrap_or(Response::not_found())
+    /// }
+    ///
     /// async fn main() {
     ///     let dist = match Dist::open("dist").await {
     ///         Ok(d) => d
@@ -394,8 +414,8 @@ impl Dist {
     ///         }
     ///     }
     ///     let app = Server::new()
-    ///         .get("/", |req: Request| dist.respond(200, page_with(req.path, Data { names: [] }, App)))
-    ///         .fallback(|req: Request| dist.file(req).unwrap_or(Response::not_found()))
+    ///         .get("/", |req: Request| home(dist, req))
+    ///         .fallback(|req: Request| from_dist(dist, req))
     ///     app.listen("127.0.0.1:3000").await.unwrap()
     /// }
     /// ```
@@ -430,7 +450,8 @@ impl Dist {
     }
 
     // The read is `std/fs`'s `read` without its `async`, which a handler
-    // cannot await: the builtin, then its slot, with nothing between.
+    // could not await until 6.5a, and `file` stays synchronous: the builtin,
+    // then its slot, with nothing between.
     /// Returns the answer to `req` when its path names a file the manifest
     /// lists, and `None` when it names none, for the program to answer.
     ///
````

- [ ] **Step 4: Run.** The build (Conventions), each a command of its own,
  with this step's labels; then `S` in three runs (prefix `s1`) and `SH >
  "$P/exec65/sh-1.txt" 2>&1` with its build, as the Conventions' blocks
  write them. Expected: each build `Finished`; `1330 1 8` (115 s), `2 0
  0` (2 s), `1592 0 1` (208 s): `2924 1 9 117`, the IPv6 test the one
  failure; `SH` 73 passed, 3 ignored, in about 152 s (152.03 s); the
  replay read 9,020 MiB before the third run, ran it without `dedup.py`
  (its rule then was 9,000), and read 6,583 right after it; under this
  plan's 9,050, `dedup.py` runs first. Then `cleantmp`.
- [ ] **Step 5: The checks** (Conventions), each a command of its own:
  `cargo fmt --all -- --check`; `dfchk "Task 1 Step 5, before clippy"`;
  both clippy commands; `./target/debug/nova fmt --check std examples
  selfhost`. Expected: fmt prints nothing; each clippy command `Finished`,
  no warning; `nova fmt` prints nothing and exits 0.
- [ ] **Step 6: Commit.** `git add -A`; `git status --short` lists 5 `A`
  and 11 `M` (the files above); `git commit -F "$P/exec65/msg-65-t1.txt"`.
  `git diff --stat c27e417f HEAD -- . ':(exclude)docs/superpowers'`
  prints nothing: the split's tree, but for `docs/superpowers`, where
  this plan and the spec's amendment are the branch's own.

### Task 2: Name lookups on a thread, every address tried, and net_connect_timeout

**Files:** create `crates/nova-runtime/src/resolve.rs` (the lookup
thread, the slot, the cap, `LOOKUPS` and its sweep, `target_of`, three
unit tests) and the harvested case
`crates/nova-cli/tests/selfhost/cases/check/check__no_std_only_builtin_is_callable_from_user_code_101.nova`;
modify `crates/nova-runtime/src/net.rs` (one state machine for both
connects, `nova_rt_net_connect_timeout_future`, the test-only seam
`never_writable_for_test`, seven unit tests and the state's layout test),
`task.rs` (`stage_deadline_park`, and `stage_io_park`'s doc naming its six
sites, ruling (d)), `lib.rs` (the module, the extern), S0's places
(`crates/nova-resolver/src/lib.rs`: the variant, its name, `STD_ONLY`'s
101st, appended, and the net roster test; `crates/nova-typeck/src/check.rs`:
the hint, the signature and its test; `crates/nova-mir/src/lib.rs` and
`lower.rs`: `RtFunc::NetConnectTimeout`, its symbol, `(Ptr, I64) -> Ptr`,
`Unavailable` on WASM), N's (`selfhost/src/builtins.nova`,
`typeck_call.nova`, `lower_call.nova`, `mir.nova`, and the pinned count in
`mir_tests.nova`, 111 to 112), `std/net/lib.nova`'s docs,
`crates/nova-cli/tests/selfhost.rs` (one `LL_UNREACHABLE` entry, amendment
item 4) and the reserved-word case
`cases/resolve/resolver__no_std_only_builtin_is_a_reserved_word.nova`.

- [ ] **Step 1: The message.**

```sh
cat > "$P/exec65/msg-65-t2.txt" <<'EOF'
runtime: name lookups on a thread, every address tried, and net_connect_timeout

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

- [ ] **Step 2: The tests, and their failure.** `patch_block t2-tests`
  (the block below), then, each a command of its own:

  ```sh
  dfchk "Task 2 Step 2, before the build"
  cargo build --locked --workspace
  cargo test --locked --workspace --no-run > "$P/exec65/t2-fail.txt" 2>&1; echo "exit $?"
  grep -E '^error(\[E[0-9]+\])?:' "$P/exec65/t2-fail.txt" | sort | uniq -c
  ```

  then `SH`'s build and `SH > "$P/exec65/sh-2t.txt" 2>&1` with the
  Conventions' block's disk checks, and, each a command of its own:

  ```sh
  grep '^test result' "$P/exec65/sh-2t.txt"; grep '^test .* FAILED$' "$P/exec65/sh-2t.txt"
  grep -o 'LL_UNREACHABLE names \[[^]]*\], which is no form\|assertion failed: [0-9]* runtime functions' "$P/exec65/sh-2t.txt"
  ```

  Expected: the build `Finished` (the test modules' hunks are
  `#[cfg(test)]`); then `exit 101` and the runtime's library tests not
  compiling, 39 errors, exactly these lines among the output:

  ```
        1 error: could not compile `nova-runtime` (lib test) due to 39 previous errors
        2 error[E0425]: cannot find function `nova_rt_net_connect_timeout_future` in this scope
        2 error[E0425]: cannot find value `CONNECT_PENDS_FOR_TEST` in this scope
        2 error[E0425]: cannot find value `CONNECT_SLOT_ADDR` in this scope
        1 error[E0425]: cannot find value `CONNECT_SLOT_ENTRY` in this scope
        2 error[E0425]: cannot find value `CONNECT_SLOT_MS` in this scope
       30 error[E0433]: cannot find `resolve` in `crate`
  ```

  and, from one or both of `nova-resolver`'s and `nova-typeck`'s library
  tests (the roster test and the signature test name the new variant),
  `error: could not compile ... (lib test) due to 1 previous error` and
  `error[E0599]: no variant, associated function, or constant named
  `NetConnectTimeout` found for enum ...`, once for each crate shown:
  cargo stops at the first crate that fails, so which of the two shows
  varies from run to run (the replay saw each, decision 26); then `SH`'s
  two `test result:` lines, N's own first, `test result: FAILED. 123
  passed; 1 failed; 0 trapped; 124 total` (N's tests, which
  `the_selfhost_tests_pass` runs and prints), then `test result: FAILED.
  71 passed; 2 failed; 3 ignored`, with its time; the FAILED lines
  `every_form_the_emitter_handles_occurs_in_the_compared_ll`,
  `the_selfhost_tests_pass` and, from N's own output inside the latter's
  message, `the_lowerings_runtime_functions_are_named_as_s0_names_them`;
  and the two reasons, `LL_UNREACHABLE names
  ["call @nova_rt_net_connect_timeout_future"], which is no form` (the
  entry is in, the runtime function not yet) and `assertion failed: 111
  runtime functions` (N's pinned count says 112). The harvested case
  `_101` and the reserved-word case's `net_connect_timeout` line pass,
  both compilers refusing `_101`'s call (E0001) and taking the line's
  function as the program's own alike: `sh-2t.txt` holds `test
  the_hir_dumps_agree_on_std_the_corpus_and_the_cases ... ok` and `test
  the_resolution_dumps_agree_on_std_the_corpus_and_the_cases ... ok` (the
  replay's `$P/plan65/replay/t2t-sh.txt`, lines 70 and 81); M39 shows
  both reds (decision 26). Each unit test's own red is a mutant's
  (decision 26): `net.rs`'s seven M22 to M25 and M33 to M35,
  `resolve.rs`'s three M36 to M38.

<!-- patch t2-tests -->
````diff
diff --git a/crates/nova-cli/tests/selfhost.rs b/crates/nova-cli/tests/selfhost.rs
index a7811c92..62305b70 100644
--- a/crates/nova-cli/tests/selfhost.rs
+++ b/crates/nova-cli/tests/selfhost.rs
@@ -6196,7 +6196,7 @@ const LL_ERRORS: [(&str, &str); 4] = [
 
 /// The forms of [`ll_forms`] the compared `.ll` may lack, each with its
 /// reason (5.5a, spec §2 items 5 and 7, §5.3, §6.3).
-const LL_UNREACHABLE: [(&str, &str); 7] = [
+const LL_UNREACHABLE: [(&str, &str); 8] = [
     (
         "call @nova_rt_test_selector",
         "TestSelector: only test mode's synthesized `main` calls it, and test mode's code \
@@ -6227,6 +6227,12 @@ const LL_UNREACHABLE: [(&str, &str); 7] = [
         "`&`, `|`, `^`, `<<` and `&=` on `Float` are E0013 and `~` E0010 before MIR, and lowering \
          makes no other float `Bin`",
     ),
+    (
+        "call @nova_rt_net_connect_timeout_future",
+        "NetConnectTimeout: no std function calls it until the HTTP client's connect, and a \
+         program's call is E0001; this entry goes when the client's goldens reach it, which the \
+         `reached` check below enforces",
+    ),
 ];
 
 /// Every form the emitter handles (5.5a, spec §6.3), as
diff --git a/crates/nova-cli/tests/selfhost/cases/check/check__no_std_only_builtin_is_callable_from_user_code_101.nova b/crates/nova-cli/tests/selfhost/cases/check/check__no_std_only_builtin_is_callable_from_user_code_101.nova
new file mode 100644
index 00000000..3532ecef
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/check/check__no_std_only_builtin_is_callable_from_user_code_101.nova
@@ -0,0 +1 @@
+fn main() { net_connect_timeout() }
\ No newline at end of file
diff --git a/crates/nova-cli/tests/selfhost/cases/resolve/resolver__no_std_only_builtin_is_a_reserved_word.nova b/crates/nova-cli/tests/selfhost/cases/resolve/resolver__no_std_only_builtin_is_a_reserved_word.nova
index 655cf330..3aa6b0a5 100644
--- a/crates/nova-cli/tests/selfhost/cases/resolve/resolver__no_std_only_builtin_is_a_reserved_word.nova
+++ b/crates/nova-cli/tests/selfhost/cases/resolve/resolver__no_std_only_builtin_is_a_reserved_word.nova
@@ -99,3 +99,4 @@ fn ui_state_store(a: Int, b: Int) -> Int { a + b }
 fn router_state_present(a: Int, b: Int) -> Int { a + b }
 fn router_state_load(a: Int, b: Int) -> Int { a + b }
 fn router_state_store(a: Int, b: Int) -> Int { a + b }
+fn net_connect_timeout(a: Int, b: Int) -> Int { a + b }
diff --git a/crates/nova-resolver/src/lib.rs b/crates/nova-resolver/src/lib.rs
index 3dde8609..70cb50e2 100644
--- a/crates/nova-resolver/src/lib.rs
+++ b/crates/nova-resolver/src/lib.rs
@@ -5039,7 +5039,8 @@ mod tests {
     ///
     /// The list grows with the module, and has grown three times while
     /// `std/net` gained its listener: `NetListen` joined the original five,
-    /// then `NetLocalPort`, then `NetAccept`. This test is the reason a new net
+    /// then `NetLocalPort`, then `NetAccept`; 6.5a added `NetConnectTimeout`,
+    /// the HTTP client's connect. This test is the reason a new net
     /// builtin cannot be
     /// added to the enum and left out of `STD_ONLY` without a named failure --
     /// provided whoever adds it also adds it *here*, which no compiler
@@ -5065,6 +5066,7 @@ mod tests {
             Builtin::NetListen,
             Builtin::NetLocalPort,
             Builtin::NetAccept,
+            Builtin::NetConnectTimeout,
         ] {
             assert!(
                 Builtin::STD_ONLY.contains(&b),
diff --git a/crates/nova-runtime/src/net.rs b/crates/nova-runtime/src/net.rs
index 0e2be5a6..bbcb24e5 100644
--- a/crates/nova-runtime/src/net.rs
+++ b/crates/nova-runtime/src/net.rs
@@ -1533,7 +1533,7 @@ pub unsafe extern "C-unwind" fn nova_rt_net_accept_future(fd: i64) -> *mut u8 {
 #[cfg(test)]
 mod tests {
     use super::*;
-    use crate::fs::{CONNECTION_REFUSED, OTHER, TIMED_OUT};
+    use crate::fs::{CONNECTION_REFUSED, NOT_FOUND, OTHER, TIMED_OUT};
 
     /// Test-only: a `Future<unit>` that completes on its very first poll --
     /// used only to "pump" this thread's executor queue in
@@ -1611,8 +1611,8 @@ mod tests {
     /// through `fs::Slot::Buffer`.
     ///
     /// **Why read the state directly at all, rather than always going
-    /// through `Slot::Buffer` and `take_fd`.** `finish_connect`'s success
-    /// path stashes the new fd via `fs::Slot::Buffer`, keyed per-task by
+    /// through `Slot::Buffer` and `take_fd`.** A connect's success path
+    /// ([`connecting`]) stashes the new fd via `fs::Slot::Buffer`, keyed per-task by
     /// `crate::task::current_task()` (`fs.rs`'s module doc comment explains
     /// why `SLOTS` is per-task). In a compiled Nova program `connect` is
     /// always polled *inline*, as part of the awaiting task's own generated
@@ -1625,8 +1625,8 @@ mod tests {
     /// releases that task's `fs::Slot` storage
     /// (`take_output_internal`'s `release_task_slots`) before control ever
     /// returns to the caller, so a plain `take_fd()` call after `block_on`
-    /// returns always finds it already gone. `finish_connect` never
-    /// overwrites `CONNECT_SLOT_SOCK` after reading it, and `poll_connect`
+    /// returns always finds it already gone. The success path leaves the
+    /// connection's fd in `CONNECT_SLOT_SOCK`, and `poll_connect`
     /// writes the final status to `STATE_SLOT_OUTPUT` the same way every
     /// other future in this crate does -- both slots are still sitting in
     /// the state object itself, unrooted but not yet swept (nothing
@@ -1945,18 +1945,21 @@ mod tests {
     /// to `block_on`. The manual poll sets `STATE_SLOT_TAG` to 1 and stages its
     /// park into a `CURRENT` borrowed by `with_test_current`, which is restored
     /// on the way out -- so no task ever exists to commit that park to
-    /// `PARKED`. `block_on` then spawns the future fresh, its first poll of it
-    /// reads `tag == 1`, and [`poll_connect`] drops straight into
-    /// [`finish_connect`]. **`crate::poll::wait` never runs for this socket at
-    /// all**, so `SO_ERROR` is clear here because nothing has *failed* yet --
-    /// microseconds after `connect` was issued -- not because the connection
-    /// completed. On loopback it usually has anyway; on Darwin, sometimes it
-    /// has not, and `getpeername` says `NotConnected`/`ENOTCONN` (errno 57).
+    /// `PARKED`. `block_on` then spawns the future fresh, and before 6.5a its
+    /// first poll went straight to reading `SO_ERROR`: **`crate::poll::wait`
+    /// never ran for this socket at all**, so `SO_ERROR` was clear because
+    /// nothing had *failed* yet -- microseconds after `connect` was issued --
+    /// not because the connection completed. On loopback it usually had
+    /// anyway; on Darwin, sometimes it had not, and `getpeername` said
+    /// `NotConnected`/`ENOTCONN` (errno 57). **Since 6.5a [`settle`] asks
+    /// `getpeername` too, and a connect that answers `NotConnected` parks
+    /// again**, so `block_on`'s `OK` now means the peer answered; this helper
+    /// stays as the test's own reading of which address answered.
     ///
     /// **What that retires.** An earlier version of this comment read the same
     /// failure as Darwin reporting a socket write-ready before it was usable,
-    /// and left a question standing about whether [`finish_connect`]'s success
-    /// condition -- write-readiness plus a clear `SO_ERROR`, the POSIX
+    /// and left a question standing about whether the connect's success
+    /// condition then -- write-readiness plus a clear `SO_ERROR`, the POSIX
     /// completion test for a non-blocking connect -- could tell "not finished
     /// yet" from "finished successfully" on any platform. A throwaway probe
     /// settled it (`macos-latest` CI, PR #15, closed unmerged): of **522**
@@ -1965,8 +1968,9 @@ mod tests {
     /// `crate::poll::wait` readiness report had a usable connection every
     /// time, and the **2** that reported `ENOTCONN` were *not* write-ready and
     /// had been woken by nothing at all. Darwin never claimed readiness it did
-    /// not have. `finish_connect` needs no stronger check, and its
-    /// precondition is simply not satisfied by a pre-polled future.
+    /// not have. That condition needed no stronger check; a pre-polled future
+    /// simply did not satisfy its precondition, and [`settle`]'s `getpeername`
+    /// now covers that shape as well.
     ///
     /// Those 2 samples came one from this helper's caller and one from
     /// [`connect_parks_on_its_first_poll_rather_than_completing_synchronously`],
@@ -2642,12 +2646,12 @@ mod tests {
     /// **The bracketed literal is the Nova-visible spelling, and this pins
     /// that it resolves.** `std/net`'s `connect` takes a `String` and hands it
     /// to this module unchanged, so whether a Nova caller can reach the V6 arm
-    /// at all is entirely a question about [`resolve_addr`] -- which runs
-    /// `std`'s own `ToSocketAddrs`, and that parses a `[::1]:0`-style bracketed
-    /// literal as a `SocketAddr` before it ever considers a name lookup. Hence
-    /// the address below is `TcpListener::local_addr().to_string()`, already
-    /// bracketed exactly as a caller would have to write it, and hence the
-    /// `resolve_addr` assertion: with a V4 address coming back out of it
+    /// at all is entirely a question about `resolve::target_of` -- which
+    /// parses a `[::1]:0`-style bracketed literal as a `SocketAddr` before it
+    /// ever considers a name lookup. Hence the address below is
+    /// `TcpListener::local_addr().to_string()`, already bracketed exactly as a
+    /// caller would have to write it, and hence the `target_of` assertion:
+    /// with a V4 address or a name coming back out of it
     /// nothing that follows would touch the arm this test exists for, and the
     /// test would pass while covering the V4 arm one more redundant time.
     ///
@@ -2679,7 +2683,7 @@ mod tests {
     /// either passes this test. That limit is real and not reasonably
     /// closable, but it is also bounded: `std`'s `SocketAddr` parser accepts no
     /// textual syntax for either field, so no `String` a Nova caller can write
-    /// yields a non-zero value for them through [`resolve_addr`] at all. The
+    /// yields a non-zero value for them through `resolve::target_of` at all. The
     /// two assignments are unreachable from the Nova surface as anything but
     /// zero, which makes dropping them unobservable rather than
     /// untested-and-load-bearing.
@@ -2705,7 +2709,10 @@ mod tests {
         );
         let addr = listener.local_addr().expect("addr").to_string();
         assert!(
-            matches!(resolve_addr(&addr), Ok(SocketAddr::V6(_))),
+            matches!(
+                crate::resolve::target_of(&addr),
+                Ok(crate::resolve::Target::Numeric(SocketAddr::V6(_)))
+            ),
             "test setup: {addr} must resolve to a V6 socket address, or \
              nothing below reaches platform_connect's V6 arm at all"
         );
@@ -2737,12 +2744,11 @@ mod tests {
         );
 
         // The other half: it really connects. `block_on` drives the same
-        // future the rest of the way, and `finish_connect`'s `OK` is
-        // `SO_ERROR` reporting no error. Read that `OK` for no more than it is
-        // worth here: because the poll above already set the tag, this poll
-        // runs without any `poll::wait` in between, so `OK` says nothing had
-        // failed yet -- see [`await_peer_addr_for_test`]'s own doc comment for
-        // the measurement behind that, and for what it retires.
+        // future the rest of the way, and [`settle`]'s `OK` is `SO_ERROR`
+        // reporting no error and `getpeername` answering: a connect still in
+        // progress parks again rather than reporting `OK` -- see
+        // [`await_peer_addr_for_test`]'s own doc comment for the measurement
+        // that made that matter.
         //
         // A sockaddr this arm built wrong is therefore caught at one of the
         // two ends rather than in the middle: a family the socket does not
@@ -2765,7 +2771,7 @@ mod tests {
         assert_eq!(unsafe { nova_rt_net_close(fd) }, OK);
     }
 
-    /// The one test that proves `finish_connect`'s successful path really
+    /// The one test that proves the connect's successful path really
     /// does stash the new fd via `fs::Slot::Buffer` -- the side channel
     /// Task 5's Nova-facing wrapper will read from, and the piece every other
     /// ***connect*** test in this file deliberately bypasses (see
@@ -2777,7 +2783,7 @@ mod tests {
     /// tests have always read `Slot::Buffer` through `take_bytes_for_test`, and
     /// `net_listen`'s and `net_local_port`'s tests read it through `take_fd`.
     /// What is special here is not touching the slot at all -- it is being the
-    /// only test that reads *`finish_connect`'s* fd from it rather than out of
+    /// only test that reads *the connect's* fd from it rather than out of
     /// the state object, which is the ordering hazard [`state_slot_of`]
     /// documents.
     ///
@@ -2857,9 +2863,34 @@ mod tests {
         assert_eq!(
             crate::gc::object_info(state),
             Some((CONNECT_STATE_SIZE, true)),
-            "the state object must be the ABI minimum plus the one temp slot \
-             holding the address pointer and later the socket, scanned"
+            "the state object must be the ABI minimum plus the four temp slots \
+             (socket, address, deadline argument, entry id), scanned"
+        );
+        assert_eq!(state_slot_of(fut, CONNECT_SLOT_ADDR), addr_ptr as i64);
+        assert_eq!(
+            state_slot_of(fut, CONNECT_SLOT_MS),
+            -1,
+            "std/net's connect: no deadline"
+        );
+        assert_eq!(
+            state_slot_of(fut, CONNECT_SLOT_SOCK),
+            0,
+            "no socket before the first poll"
         );
+        let timed = unsafe { nova_rt_net_connect_timeout_future(addr_ptr, 250) };
+        // SAFETY: `timed` is this call's own `FUTURE_SIZE`-byte block.
+        let timed_state = unsafe {
+            (timed as *mut usize)
+                .add(crate::task::FUTURE_SLOT_STATE)
+                .read()
+        };
+        assert_eq!(
+            crate::gc::object_info(timed_state),
+            Some((CONNECT_STATE_SIZE, true)),
+            "the connect with a deadline builds the same state object"
+        );
+        assert_eq!(state_slot_of(timed, CONNECT_SLOT_ADDR), addr_ptr as i64);
+        assert_eq!(state_slot_of(timed, CONNECT_SLOT_MS), 250);
         // SAFETY: same block.
         let poll = unsafe {
             (fut as *mut usize)
@@ -3905,6 +3936,442 @@ mod tests {
         );
     }
 
+    // -----------------------------------------------------------------------
+    // Name lookups off this thread, every address tried, and the connect's
+    // deadline (spec 6.5a §3.4, §5 item 5, §6 item 7).
+    //
+    // No test here resolves a public name. The one real lookup is
+    // `localhost`'s; every other test replaces the resolver for its own
+    // thread (`resolve::set_resolver_for_test`) and still writes `localhost`
+    // as the name, so that a seam broken under mutation would look up a name
+    // the hosts file answers rather than send a query anywhere.
+    // -----------------------------------------------------------------------
+
+    /// Test-only: how many entries this thread's socket table holds, read
+    /// directly (spec 6.5a §6 item 7): a connect cut off by its deadline, or
+    /// swept after it was abandoned, must leave none behind.
+    fn sockets_for_test() -> usize {
+        SOCKETS.with(|sockets| sockets.try_borrow().map(|s| s.len()).unwrap_or(usize::MAX))
+    }
+
+    /// Test-only: `connect`'s future for `addr`, `std/net`'s, with no deadline.
+    fn connect_future_for_test(addr: &str) -> *mut u8 {
+        let addr_ptr = crate::gc_str(addr);
+        // SAFETY: `addr_ptr` is the live `NovaStr` allocated just above.
+        unsafe { nova_rt_net_connect_future(addr_ptr) }
+    }
+
+    /// Test-only: `net_connect_timeout`'s future for `addr`, `ms` its deadline.
+    fn connect_timeout_future_for_test(addr: &str, ms: i64) -> *mut u8 {
+        let addr_ptr = crate::gc_str(addr);
+        // SAFETY: `addr_ptr` is the live `NovaStr` allocated just above.
+        unsafe { nova_rt_net_connect_timeout_future(addr_ptr, ms) }
+    }
+
+    /// Test-only: one poll of `fut` by hand, in a borrowed task context, as
+    /// `connect_parks_on_its_first_poll_rather_than_completing_synchronously`
+    /// polls its own.
+    fn poll_by_hand_for_test(fut: *mut u8) -> i64 {
+        let (poll, state) = poll_fn_and_state(fut);
+        // SAFETY: `poll`/`state` are the pair inside `fut`, a well-formed
+        // future this module built; `task_ctx` is null, as `poll_one` passes.
+        with_test_current(0, || unsafe { poll(state, std::ptr::null_mut()) })
+    }
+
+    /// Test-only: `fut` driven to completion through the real executor, with
+    /// its status and the message its failure stashed (empty when nothing
+    /// was), read back under its own task's id.
+    fn outcome_for_test(fut: *mut u8) -> (i64, String) {
+        let (id, status) = spawn_and_pump_for_test(fut);
+        let message = with_test_current(id, || {
+            let ptr = crate::fs::take_for_test(Slot::Message) as *const NovaStr;
+            if ptr.is_null() {
+                String::new()
+            } else {
+                // SAFETY: test-only; the message is the one this task's last
+                // poll stashed, taken just now with nothing allocated since.
+                unsafe { crate::as_str(ptr) }.to_string()
+            }
+        });
+        (status, message)
+    }
+
+    /// Test-only: a gate the replaced resolvers wait at, so that a lookup
+    /// never ends until the test opens it. A thread waits at most 60 seconds,
+    /// so a test that fails before opening its gate leaves no thread waiting
+    /// for ever.
+    struct GateForTest {
+        open: std::sync::Mutex<bool>,
+        opened: std::sync::Condvar,
+    }
+
+    impl GateForTest {
+        fn new() -> std::sync::Arc<GateForTest> {
+            std::sync::Arc::new(GateForTest {
+                open: std::sync::Mutex::new(false),
+                opened: std::sync::Condvar::new(),
+            })
+        }
+
+        fn wait(&self) {
+            let deadline = Instant::now() + Duration::from_secs(60);
+            let mut open = self.open.lock().unwrap_or_else(|p| p.into_inner());
+            while !*open {
+                let now = Instant::now();
+                if now >= deadline {
+                    return;
+                }
+                open = match self.opened.wait_timeout(open, deadline - now) {
+                    Ok((guard, _)) => guard,
+                    Err(poisoned) => poisoned.into_inner().0,
+                };
+            }
+        }
+
+        fn open(&self) {
+            *self.open.lock().unwrap_or_else(|p| p.into_inner()) = true;
+            self.opened.notify_all();
+        }
+    }
+
+    /// Test-only: a resolver whose lookup waits at `gate` and then fails.
+    fn gated_resolver_for_test(gate: std::sync::Arc<GateForTest>) -> crate::resolve::Resolver {
+        std::sync::Arc::new(move |_host: &str, _port: u16| {
+            gate.wait();
+            Err(std::io::Error::other("released by the test"))
+        })
+    }
+
+    /// Test-only: wait, at most 10 seconds, until no lookup thread this
+    /// thread started is alive.
+    fn await_no_lookup_thread_for_test() {
+        let deadline = Instant::now() + Duration::from_secs(10);
+        while crate::resolve::alive_for_test() != 0 {
+            assert!(
+                Instant::now() < deadline,
+                "{} lookup threads still alive 10 s after their lookups ended",
+                crate::resolve::alive_for_test()
+            );
+            std::thread::sleep(Duration::from_millis(1));
+        }
+    }
+
+    /// A numeric address is connected at once: no lookup thread starts for
+    /// it, through either connect (spec 6.5a §3.4.1). The counter is this
+    /// thread's own, so tests running beside this one cannot move it.
+    #[test]
+    fn a_numeric_address_starts_no_lookup_thread() {
+        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
+        let addr = listener.local_addr().expect("addr").to_string();
+        let before = crate::resolve::started_for_test();
+        for (what, fut) in [
+            ("connect", connect_future_for_test(&addr)),
+            (
+                "connect_timeout",
+                connect_timeout_future_for_test(&addr, 5_000),
+            ),
+        ] {
+            // SAFETY: `fut` is a well-formed future built above.
+            assert_eq!(
+                unsafe { crate::task::nova_rt_task_block_on(fut) },
+                OK,
+                "{what}"
+            );
+            let fd = state_slot_of(fut, CONNECT_SLOT_SOCK);
+            assert_eq!(unsafe { nova_rt_net_close(fd) }, OK);
+        }
+        assert_eq!(
+            crate::resolve::started_for_test(),
+            before,
+            "a numeric address must be connected without a lookup thread"
+        );
+        assert_eq!(
+            crate::resolve::entries_for_test(),
+            0,
+            "each entry goes with its connect"
+        );
+    }
+
+    /// The one real lookup in this crate's tests: `localhost`, through the
+    /// thread, connected to a listener on `127.0.0.1` (spec 6.5a §3.4.6). It
+    /// passes whatever order the system gives `localhost`'s addresses in:
+    /// with every address tried, a `::1` before `127.0.0.1` is refused (or
+    /// cannot be reached at all) and the next is tried.
+    #[test]
+    fn localhost_connects_to_a_listener_on_127_0_0_1_in_either_order_of_its_addresses() {
+        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
+        let target = listener.local_addr().expect("addr");
+        let addr = format!("localhost:{}", target.port());
+        for (what, fut) in [
+            ("connect", connect_future_for_test(&addr)),
+            (
+                "connect_timeout",
+                connect_timeout_future_for_test(&addr, 10_000),
+            ),
+        ] {
+            let before = crate::resolve::started_for_test();
+            // SAFETY: `fut` is a well-formed future built above.
+            let status = unsafe { crate::task::nova_rt_task_block_on(fut) };
+            assert_eq!(status, OK, "{what} to {addr}");
+            assert_eq!(
+                crate::resolve::started_for_test(),
+                before + 1,
+                "{what}: a name is looked up on a thread of its own"
+            );
+            let fd = state_slot_of(fut, CONNECT_SLOT_SOCK);
+            assert_eq!(await_peer_addr_for_test(fd), target, "{what}");
+            let (_server, _) = listener.accept().expect("accept");
+            assert_eq!(unsafe { nova_rt_net_close(fd) }, OK);
+        }
+        await_no_lookup_thread_for_test();
+    }
+
+    /// Every address a name gives is tried in turn: a refused one, then a
+    /// live one, connected to the second, through either connect (spec 6.5a
+    /// §3.4.3; the mutant "only the first address tried").
+    #[test]
+    fn a_name_giving_a_refused_address_then_a_live_one_connects_to_the_second() {
+        let live = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
+        let live_addr = live.local_addr().expect("addr");
+        let dead: SocketAddr = dead_addr().parse().expect("a socket address");
+        crate::resolve::set_resolver_for_test(Some(std::sync::Arc::new(
+            move |_host: &str, _port: u16| Ok(vec![dead, live_addr]),
+        )));
+        // The port written is the dead one, so a connect that ignored the
+        // replaced resolver would be refused rather than pass.
+        let addr = format!("localhost:{}", dead.port());
+        for (what, fut) in [
+            ("connect", connect_future_for_test(&addr)),
+            (
+                "connect_timeout",
+                connect_timeout_future_for_test(&addr, 5_000),
+            ),
+        ] {
+            // SAFETY: `fut` is a well-formed future built above.
+            let status = unsafe { crate::task::nova_rt_task_block_on(fut) };
+            assert_eq!(status, OK, "{what}: the second address must be tried");
+            let fd = state_slot_of(fut, CONNECT_SLOT_SOCK);
+            assert_eq!(await_peer_addr_for_test(fd), live_addr, "{what}");
+            let (_server, _) = live.accept().expect("accept");
+            assert_eq!(unsafe { nova_rt_net_close(fd) }, OK);
+        }
+        assert_eq!(
+            sockets_for_test(),
+            0,
+            "the refused address's socket is closed"
+        );
+        crate::resolve::set_resolver_for_test(None);
+        await_no_lookup_thread_for_test();
+    }
+
+    /// A lookup that never ends: the connect is `TimedOut` at its deadline,
+    /// not before and not long after, and its entry goes with it; a second
+    /// one, polled once and abandoned, is swept by the next connect's start
+    /// once its deadline has passed (spec 6.5a §3.4.3; the mutant "the
+    /// lookup's deadline ignored", which the gate's 60-second bound turns into
+    /// a wrong status rather than a hang).
+    #[test]
+    fn a_lookup_that_never_ends_times_out_at_its_deadline_and_an_abandoned_one_is_swept() {
+        let gate = GateForTest::new();
+        crate::resolve::set_resolver_for_test(Some(gated_resolver_for_test(gate.clone())));
+        let addr = format!(
+            "localhost:{}",
+            dead_addr().rsplit(':').next().unwrap_or("1")
+        );
+
+        let fut = connect_timeout_future_for_test(&addr, 300);
+        let started = Instant::now();
+        let (status, message) = outcome_for_test(fut);
+        let elapsed = started.elapsed();
+        assert_eq!(status, TIMED_OUT, "a lookup past its deadline: {message}");
+        assert_eq!(message, "timed out looking up localhost");
+        assert!(elapsed >= Duration::from_millis(300), "early: {elapsed:?}");
+        assert!(elapsed < Duration::from_secs(3), "late: {elapsed:?}");
+        assert_eq!(
+            crate::resolve::entries_for_test(),
+            0,
+            "its entry goes with its connect"
+        );
+
+        let abandoned = connect_timeout_future_for_test(&addr, 100);
+        assert_eq!(poll_by_hand_for_test(abandoned), POLL_PENDING);
+        drain_stray_pending_park_for_test();
+        assert_eq!(crate::resolve::entries_for_test(), 1);
+        std::thread::sleep(Duration::from_millis(150));
+        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
+        let next = connect_future_for_test(&listener.local_addr().expect("addr").to_string());
+        // SAFETY: `next` is a well-formed future built above.
+        assert_eq!(unsafe { crate::task::nova_rt_task_block_on(next) }, OK);
+        assert_eq!(
+            unsafe { nova_rt_net_close(state_slot_of(next, CONNECT_SLOT_SOCK)) },
+            OK
+        );
+        assert_eq!(
+            crate::resolve::entries_for_test(),
+            0,
+            "the next connect's start sweeps an abandoned entry past its deadline"
+        );
+
+        gate.open();
+        crate::resolve::set_resolver_for_test(None);
+        await_no_lookup_thread_for_test();
+    }
+
+    /// At most eight lookup threads are alive at once: nine lookups that
+    /// never end start eight, the ninth waits, polled, and starts once one
+    /// has ended (spec 6.5a §3.4.3).
+    #[test]
+    fn nine_lookups_that_never_end_start_eight_threads_and_the_ninth_waits_at_the_cap() {
+        let gate = GateForTest::new();
+        crate::resolve::set_resolver_for_test(Some(gated_resolver_for_test(gate.clone())));
+        let before = crate::resolve::started_for_test();
+        // An array, so the futures stay on this stack, where the collector's
+        // conservative scan sees them, rather than in a `Vec`'s heap block.
+        let futs: [*mut u8; 9] =
+            std::array::from_fn(|_| connect_timeout_future_for_test("localhost:1", 10_000));
+        for (i, &fut) in futs.iter().enumerate() {
+            assert_eq!(poll_by_hand_for_test(fut), POLL_PENDING, "lookup {i}");
+            drain_stray_pending_park_for_test();
+        }
+        assert_eq!(
+            crate::resolve::started_for_test() - before,
+            8,
+            "eight threads, the cap"
+        );
+        assert_eq!(crate::resolve::alive_for_test(), 8);
+        for (i, &fut) in futs.iter().enumerate() {
+            let id = state_slot_of(fut, CONNECT_SLOT_ENTRY);
+            assert_eq!(
+                crate::resolve::waiting_at_the_cap_for_test(id),
+                Some(i == 8),
+                "lookup {i}: only the ninth waits at the cap"
+            );
+        }
+        assert_eq!(
+            poll_by_hand_for_test(futs[8]),
+            POLL_PENDING,
+            "still waiting"
+        );
+        drain_stray_pending_park_for_test();
+        assert_eq!(
+            crate::resolve::started_for_test() - before,
+            8,
+            "the ninth still waits"
+        );
+
+        gate.open();
+        await_no_lookup_thread_for_test();
+        let ninth_done = poll_by_hand_for_test(futs[8]) == POLL_READY;
+        drain_stray_pending_park_for_test();
+        assert_eq!(
+            crate::resolve::started_for_test() - before,
+            9,
+            "the ninth starts its thread once the others have ended"
+        );
+        for (i, &fut) in futs.iter().enumerate() {
+            if i == 8 && ninth_done {
+                continue;
+            }
+            // SAFETY: `fut` is a well-formed future built above, not yet spawned.
+            unsafe { crate::task::nova_rt_task_spawn(fut) };
+        }
+        drain_stray_pending_park_for_test();
+        for (i, &fut) in futs.iter().enumerate() {
+            assert_eq!(
+                state_slot_of(fut, STATE_SLOT_OUTPUT),
+                NOT_FOUND,
+                "lookup {i}: a failed lookup is NotFound"
+            );
+        }
+        assert_eq!(crate::resolve::entries_for_test(), 0);
+        crate::resolve::set_resolver_for_test(None);
+        await_no_lookup_thread_for_test();
+    }
+
+    /// A lookup thread that panics poisons its slot, and the connect reads
+    /// that as a failed lookup, `NotFound`, rather than panicking itself
+    /// (spec 6.5a §3.4.5). The thread's count goes as it unwinds.
+    #[test]
+    fn a_poisoned_slot_is_a_failed_lookup_not_a_panic() {
+        crate::resolve::set_resolver_for_test(Some(std::sync::Arc::new(
+            |_host: &str, _port: u16| -> std::io::Result<Vec<SocketAddr>> {
+                panic!("a resolver that panics, for this test")
+            },
+        )));
+        let fut = connect_timeout_future_for_test("localhost:1", 10_000);
+        let (status, message) = outcome_for_test(fut);
+        assert_eq!(status, NOT_FOUND, "{message}");
+        assert_eq!(message, "cannot look up localhost: the lookup failed");
+        crate::resolve::set_resolver_for_test(None);
+        await_no_lookup_thread_for_test();
+    }
+
+    /// With the connect syscall's outcome replaced by a socket that is never
+    /// writable, a connect still pending at its deadline is closed and
+    /// `TimedOut`, and no socket is left in the table; an abandoned one is
+    /// swept with its socket by the next connect's start (spec 6.5a §3.4.4,
+    /// §6 item 7). A loopback connect settles at once, so only such a seam
+    /// can hold the deadline's path without a network. The first poll's park
+    /// is read back, so the mutant "the connect parked with no deadline"
+    /// fails here rather than hanging below.
+    #[test]
+    fn a_connect_still_pending_at_its_deadline_is_closed_and_timed_out_leaving_no_socket() {
+        CONNECT_PENDS_FOR_TEST.with(|c| c.set(true));
+        let before = sockets_for_test();
+        let fut = connect_timeout_future_for_test("127.0.0.1:9", 300);
+        let started = Instant::now();
+        assert_eq!(poll_by_hand_for_test(fut), POLL_PENDING);
+        let fd = state_slot_of(fut, CONNECT_SLOT_SOCK);
+        let socket = with_stream(fd, |stream| raw_socket_of(stream))
+            .expect("the first poll registers the socket in progress");
+        let staged = crate::task::staged_io_for_test();
+        let Some((staged_socket, Interest::Write, Some(deadline))) = staged else {
+            panic!("the connect must park on write readiness with its deadline, staged {staged:?}");
+        };
+        assert_eq!(staged_socket, socket);
+        assert!(
+            deadline >= started + Duration::from_millis(300),
+            "{deadline:?}"
+        );
+        assert!(
+            deadline <= Instant::now() + Duration::from_millis(300),
+            "{deadline:?}"
+        );
+        assert_eq!(sockets_for_test(), before + 1);
+        drain_stray_pending_park_for_test();
+
+        let (status, message) = outcome_for_test(fut);
+        let elapsed = started.elapsed();
+        assert_eq!(status, TIMED_OUT, "{message}");
+        assert_eq!(message, "timed out connecting to 127.0.0.1:9");
+        assert!(elapsed >= Duration::from_millis(300), "early: {elapsed:?}");
+        assert!(elapsed < Duration::from_secs(3), "late: {elapsed:?}");
+        assert_eq!(sockets_for_test(), before, "no socket left in SOCKETS");
+        assert!(!is_open_for_test(fd));
+        assert_eq!(crate::resolve::entries_for_test(), 0);
+
+        let abandoned = connect_timeout_future_for_test("127.0.0.1:9", 100);
+        assert_eq!(poll_by_hand_for_test(abandoned), POLL_PENDING);
+        drain_stray_pending_park_for_test();
+        assert_eq!(sockets_for_test(), before + 1);
+        std::thread::sleep(Duration::from_millis(150));
+        CONNECT_PENDS_FOR_TEST.with(|c| c.set(false));
+        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
+        let next = connect_future_for_test(&listener.local_addr().expect("addr").to_string());
+        // SAFETY: `next` is a well-formed future built above.
+        assert_eq!(unsafe { crate::task::nova_rt_task_block_on(next) }, OK);
+        assert_eq!(
+            unsafe { nova_rt_net_close(state_slot_of(next, CONNECT_SLOT_SOCK)) },
+            OK
+        );
+        assert_eq!(
+            sockets_for_test(),
+            before,
+            "the next connect's start closes an abandoned connect's socket"
+        );
+        assert_eq!(crate::resolve::entries_for_test(), 0);
+    }
+
     /// This module's own panic-freedom claim, pinned the same mechanical way
     /// `file.rs`'s `no_file_intrinsic_can_panic` and this crate's other
     /// sibling guards pin theirs: nothing in this file's production code may
diff --git a/crates/nova-typeck/src/check.rs b/crates/nova-typeck/src/check.rs
index ca2cacdc..ebef36df 100644
--- a/crates/nova-typeck/src/check.rs
+++ b/crates/nova-typeck/src/check.rs
@@ -17619,6 +17619,12 @@ mod tests {
                     "`net_accept(self.fd).await` in `std/net`'s \
                      `TcpListener::accept`",
                 ),
+                Builtin::NetConnectTimeout => (
+                    (vec![Ty::String, Ty::Int], Ty::Future(Box::new(Ty::Int))),
+                    "`net_connect_timeout(addr, left).await`, the HTTP client's \
+                     connect in `std/http` (6.5a); no std code calls it before \
+                     the client lands",
+                ),
                 Builtin::BytesLen => (
                     (vec![Ty::Bytes], Ty::Int),
                     "`bytes_len(self)` in `Bytes::len`",
diff --git a/selfhost/src/mir_tests.nova b/selfhost/src/mir_tests.nova
index c8975c7c..6b39ed2e 100644
--- a/selfhost/src/mir_tests.nova
+++ b/selfhost/src/mir_tests.nova
@@ -60,7 +60,7 @@ fn mangle_ty_gives_each_type_its_code() {
 
 @test
 fn the_lowerings_runtime_functions_are_named_as_s0_names_them() {
-    assert(RT_FUNC_VARIANTS.len() == 111, "${RT_FUNC_VARIANTS.len()} runtime functions")
+    assert(RT_FUNC_VARIANTS.len() == 112, "${RT_FUNC_VARIANTS.len()} runtime functions")
     let named = [
         (RT_STR_CONCAT, "StrConcat"),
         (RT_STR_CONCAT_N, "StrConcatN"),
````

- [ ] **Step 3: The code.** `patch_block t2-code` (the block below).

<!-- patch t2-code -->
````diff
diff --git a/crates/nova-mir/src/lib.rs b/crates/nova-mir/src/lib.rs
index a166fab9..408aecb3 100644
--- a/crates/nova-mir/src/lib.rs
+++ b/crates/nova-mir/src/lib.rs
@@ -465,6 +465,15 @@ rt_funcs! {
     /// The accepted fd is an ordinary stream fd, so `NetRead`, `NetWrite`,
     /// `NetReadTimeout` and `NetClose` all act on it unchanged.
     NetAccept,
+    /// `(ptr addr, i64 ms) -> ptr to { poll_code, state }` — a fresh future
+    /// that connects to `addr` as `NetConnect`'s does, giving up `ms`
+    /// milliseconds after its first poll.
+    ///
+    /// A future constructor, as `NetConnect`'s doc comment explains, over the
+    /// same connect: `.await`ing it produces `NetConnect`'s results, and
+    /// `TIMED_OUT` once the deadline passes, with the socket in progress
+    /// closed. `ms` below 0 is no deadline.
+    NetConnectTimeout,
     /// `(bytes) -> i64` — the byte length. Not a character count: `Bytes` has
     /// no encoding.
     BytesLen,
@@ -663,6 +672,7 @@ impl RtFunc {
             RtFunc::NetListen => "nova_rt_net_listen",
             RtFunc::NetLocalPort => "nova_rt_net_local_port",
             RtFunc::NetAccept => "nova_rt_net_accept_future",
+            RtFunc::NetConnectTimeout => "nova_rt_net_connect_timeout_future",
             RtFunc::BytesLen => "nova_rt_bytes_len",
             RtFunc::BytesFromString => "nova_rt_bytes_from_string",
             RtFunc::BytesIsUtf8 => "nova_rt_bytes_is_utf8",
@@ -866,6 +876,7 @@ impl RtFunc {
             RtFunc::NetListen => (vec![MirTy::Ptr], MirTy::I64),
             RtFunc::NetLocalPort => (vec![MirTy::I64], MirTy::I64),
             RtFunc::NetAccept => (vec![MirTy::I64], MirTy::Ptr),
+            RtFunc::NetConnectTimeout => (vec![MirTy::Ptr, MirTy::I64], MirTy::Ptr),
             RtFunc::BytesLen => (vec![MirTy::Ptr], MirTy::I64),
             RtFunc::BytesFromString => (vec![MirTy::Ptr], MirTy::Ptr),
             RtFunc::BytesIsUtf8 => (vec![MirTy::Ptr], MirTy::I8),
@@ -1069,6 +1080,7 @@ impl RtFunc {
             | RtFunc::NetListen
             | RtFunc::NetLocalPort
             | RtFunc::NetAccept
+            | RtFunc::NetConnectTimeout
             | RtFunc::HttpParseRequest
             | RtFunc::CryptoHash
             | RtFunc::CryptoRandomBytes
diff --git a/crates/nova-mir/src/lower.rs b/crates/nova-mir/src/lower.rs
index 0f35ec9e..f149da16 100644
--- a/crates/nova-mir/src/lower.rs
+++ b/crates/nova-mir/src/lower.rs
@@ -770,6 +770,7 @@ impl<'a> Lowerer<'a> {
                     Builtin::NetListen => Lowering::Runtime(RtFunc::NetListen),
                     Builtin::NetLocalPort => Lowering::Runtime(RtFunc::NetLocalPort),
                     Builtin::NetAccept => Lowering::Runtime(RtFunc::NetAccept),
+                    Builtin::NetConnectTimeout => Lowering::Runtime(RtFunc::NetConnectTimeout),
                     Builtin::BytesLen => Lowering::Runtime(RtFunc::BytesLen),
                     Builtin::BytesFromString => Lowering::Runtime(RtFunc::BytesFromString),
                     Builtin::BytesIsUtf8 => Lowering::Runtime(RtFunc::BytesIsUtf8),
diff --git a/crates/nova-resolver/src/lib.rs b/crates/nova-resolver/src/lib.rs
index 70cb50e2..7e0b7ae7 100644
--- a/crates/nova-resolver/src/lib.rs
+++ b/crates/nova-resolver/src/lib.rs
@@ -632,11 +632,11 @@ builtins! {
     /// numeric address never blocks, but this builtin's parameter is a
     /// `String` a user program chooses, and a hostname resolves through
     /// `std`'s `ToSocketAddrs` — a blocking lookup with no future to park on.
-    /// `resolve_addr`'s own doc comment in `crates/nova-runtime/src/net.rs`
-    /// records that caveat for `connect`, and it applies here unchanged:
-    /// out of scope rather than handled. `nova_rt_net_listen`'s doc comment
-    /// also records where its resolution *differs* from `connect`'s, since it
-    /// does not go through `resolve_addr` at all.
+    /// `connect` has looked its names up on a thread of the runtime's since
+    /// 6.5a (`crates/nova-runtime/src/resolve.rs`); `bind` is not `async`, so
+    /// it cannot wait for one, and `nova_rt_net_listen`'s doc comment in
+    /// `crates/nova-runtime/src/net.rs` records that it alone still looks a
+    /// name up on the executor's thread.
     ///
     /// Returns a status code as [`Builtin::FsReadToString`] does — `0` on
     /// success, with the new fd waiting in [`Builtin::FsTakeBytes`] as an
@@ -720,6 +720,23 @@ builtins! {
     /// `nova_rt_net_accept_future` (`crates/nova-runtime/src/net.rs`).
     /// Std-only.
     NetAccept,
+    /// `net_connect_timeout(addr: String, ms: Int) -> Future<Int>` — connect
+    /// to `addr` ("host:port") as [`Builtin::NetConnect`] does, giving up `ms`
+    /// milliseconds after the future is first polled (spec
+    /// `docs/superpowers/specs/2026-12-08-phase-6-5a-the-http-client-and-handlers-that-await-design.md`
+    /// §3.4.4).
+    ///
+    /// A future constructor, as [`Builtin::NetConnect`]'s doc comment
+    /// explains, and the same connect underneath: a host name looked up on a
+    /// thread of the runtime's while other tasks run, every address it gives
+    /// tried in turn, each with what is left of the deadline. `.await`ing it
+    /// produces [`Builtin::NetConnect`]'s results, and `TIMED_OUT` once the
+    /// deadline passes, the socket in progress closed rather than left open,
+    /// so a connect cut off by its deadline leaves no socket behind. `ms`
+    /// below 0 is no deadline. Native only, and with no caller in `std` until
+    /// the HTTP client's. Runtime symbol `nova_rt_net_connect_timeout_future`
+    /// (`crates/nova-runtime/src/net.rs`). Std-only.
+    NetConnectTimeout,
     /// `bytes_len(b: Bytes) -> Int` — the byte length. Not a character
     /// count: `Bytes` has no encoding. Backs `std/bytes`'s `Bytes::len`.
     /// No primitive reads a `Bytes` value's own header, exactly as none walks
@@ -1158,6 +1175,7 @@ impl Builtin {
             Builtin::NetListen => "net_listen",
             Builtin::NetLocalPort => "net_local_port",
             Builtin::NetAccept => "net_accept",
+            Builtin::NetConnectTimeout => "net_connect_timeout",
             Builtin::BytesLen => "bytes_len",
             // Deliberately not "bytes_from_string" — see this variant's doc
             // comment for why that would collide with `std/bytes`'s own
@@ -1242,7 +1260,7 @@ impl Builtin {
     /// consecutive review rounds (see the Phase 2.2b whole-branch review),
     /// because the roster is duplicated information that only this array
     /// needs to stay exact.
-    pub const STD_ONLY: [Builtin; 100] = [
+    pub const STD_ONLY: [Builtin; 101] = [
         Builtin::StrCmp,
         Builtin::StrHash,
         Builtin::CharToInt,
@@ -1343,6 +1361,10 @@ impl Builtin {
         Builtin::RouterStatePresent,
         Builtin::RouterStateLoad,
         Builtin::RouterStateStore,
+        // Appended rather than placed beside its siblings: the self-hosted
+        // differential's numbered `no_std_only_builtin_is_callable_from_user_code`
+        // cases and its reserved-word case follow this array's order.
+        Builtin::NetConnectTimeout,
     ];
 
     /// Builtins seeded into an std module's scope only when the target is
diff --git a/crates/nova-runtime/src/lib.rs b/crates/nova-runtime/src/lib.rs
index 56281ed8..9c959116 100644
--- a/crates/nova-runtime/src/lib.rs
+++ b/crates/nova-runtime/src/lib.rs
@@ -91,6 +91,10 @@ mod poll;
 /// doc and `docs/adr/0023-program-arguments.md`). `pub` so the driver's JIT
 /// path can set the list, and so `tests/process_args_*.rs` can drive it.
 pub mod process;
+/// Name lookups off the executor's thread, for `net`'s two connect futures:
+/// the lookup threads, their cap, and the table of connects in progress.
+/// Private, like [`net`]: nothing outside this crate names it.
+mod resolve;
 /// The process-wide shutdown flag `std/http`'s `Server::listen` polls (see
 /// its module doc and `docs/adr/0022-process-shutdown-signals.md`). `pub`,
 /// unlike [`time`], so `tests/signal_*.rs` can drive it.
@@ -1195,6 +1199,10 @@ pub fn symbols() -> Vec<(&'static str, *const u8)> {
             "nova_rt_net_accept_future",
             net::nova_rt_net_accept_future as *const u8,
         ),
+        (
+            "nova_rt_net_connect_timeout_future",
+            net::nova_rt_net_connect_timeout_future as *const u8,
+        ),
         ("nova_rt_bytes_len", bytes::nova_rt_bytes_len as *const u8),
         (
             "nova_rt_bytes_from_string",
diff --git a/crates/nova-runtime/src/net.rs b/crates/nova-runtime/src/net.rs
index bbcb24e5..6393ef94 100644
--- a/crates/nova-runtime/src/net.rs
+++ b/crates/nova-runtime/src/net.rs
@@ -1,5 +1,6 @@
 //! Open TCP handles, keyed by descriptor; the two-phase, non-blocking
-//! `connect` that populates the table; the `read`, `write`, and
+//! `connect` that populates the table, with or without a deadline; the
+//! `read`, `write`, and
 //! `read_timeout` futures that act on it; the `listen` that puts the table's
 //! other kind of entry -- a listening socket -- into it; the `local_port`
 //! that reads back which port the kernel gave one; and the `accept` that
@@ -45,6 +46,19 @@
 //! staging a park and returning `POLL_PENDING` on the first call, writing the
 //! output and returning `POLL_READY` on the second.
 //!
+//! # Host names are looked up off this thread, and every address is tried
+//!
+//! A connect's address is a `"host:port"` string. One that parses as a socket
+//! address is connected at once; a host name is looked up on a thread of the
+//! runtime's (`resolve.rs`, whose module doc says why that thread is sound)
+//! while other tasks run, and each address it gives is tried in turn, each
+//! with all that is left of the connect's deadline, the last failure being the
+//! result. A failed lookup is `NOT_FOUND`. `nova_rt_net_connect_timeout_future`
+//! is the connect with a deadline, which closes its socket in progress when
+//! the deadline passes; `nova_rt_net_connect_future` is the same connect with
+//! none. `listen` is the one operation here that still looks a name up on this
+//! thread (see [`nova_rt_net_listen`]).
+//!
 //! # `CONNECTION_REFUSED` gets its first producer
 //!
 //! `fs.rs`'s status table already declares `CONNECTION_REFUSED` and maps
@@ -89,7 +103,7 @@
 //! Two fields inside that arm remain unmeasured, and cannot reasonably be
 //! otherwise: `sin6_flowinfo` and `sin6_scope_id` are both zero for `::1`, and
 //! `std`'s own `SocketAddr` parser accepts no textual syntax for either, so no
-//! address string that can reach [`resolve_addr`] from `std/net`'s
+//! address string that parses as a socket address in `std/net`'s
 //! `connect(addr: String)` produces a non-zero value for them at all. That
 //! bounds the exposure rather than leaving it open: the two assignments are
 //! unreachable as anything but zero from the only surface a Nova program has.
@@ -103,13 +117,13 @@
 use crate::fs::{fail, stash, Slot, OK};
 use crate::poll::{set_nonblocking, Interest, RawSocket};
 use crate::task::{
-    build_future, stage_io_park, PollFn, POLL_PENDING, POLL_READY, STATE_MIN_SIZE,
-    STATE_SLOT_OUTPUT, STATE_SLOT_TAG, STATE_SLOT_TEMPS,
+    build_future, stage_deadline_park, stage_io_park, PollFn, POLL_PENDING, POLL_READY,
+    STATE_MIN_SIZE, STATE_SLOT_OUTPUT, STATE_SLOT_TAG, STATE_SLOT_TEMPS,
 };
 use crate::NovaStr;
 use std::cell::{Cell, RefCell};
 use std::collections::HashMap;
-use std::net::{SocketAddr, TcpListener, TcpStream, ToSocketAddrs};
+use std::net::{SocketAddr, TcpListener, TcpStream};
 use std::sync::OnceLock;
 use std::time::{Duration, Instant};
 
@@ -224,8 +238,10 @@ fn register_new_socket(sock: Sock) -> i64 {
 
 /// Remove `fd` from the table, dropping the underlying [`Sock`] and closing
 /// its OS handle. Silent (not an error) if `fd` is already absent -- this is
-/// the shared body [`nova_rt_net_close`] exposes directly and
-/// [`finish_connect`] uses to release a socket whose connection was refused.
+/// the shared body [`nova_rt_net_close`] exposes directly, [`connecting`] uses
+/// to release a socket whose connection was refused or cut off by its
+/// deadline, and [`start_connect`] uses to close the socket of an abandoned
+/// connect the lookup table swept.
 ///
 /// **Removes by key regardless of which variant the entry holds**, which is
 /// the whole reason [`nova_rt_net_close`] serves a listener as well as a
@@ -251,7 +267,7 @@ fn remove_socket(fd: i64) {
 /// imports from `fs`.
 ///
 /// **Every payload this module encodes as an *integer* goes through it**:
-/// `connect`'s new fd ([`finish_connect`]), `write`'s reported byte count
+/// `connect`'s new fd ([`connecting`]), `write`'s reported byte count
 /// ([`try_write`]), `listen`'s new listener fd ([`nova_rt_net_listen`]), a
 /// listener's bound port ([`nova_rt_net_local_port`]) and an accepted
 /// connection's new fd ([`try_accept`]).
@@ -330,25 +346,21 @@ pub unsafe extern "C" fn nova_rt_net_close(fd: i64) -> i64 {
 /// decodes it with the same `decode_count`.
 ///
 /// **Name resolution is the one path that can still block this thread, and the
-/// sentence above deliberately does not cover it.** `addr` reaches
-/// `TcpListener::bind` as a `&str`, so `std` resolves it through
-/// `ToSocketAddrs`: a numeric address parses in userspace and never blocks,
-/// but `std/net`'s `bind(addr: String)` is reachable from user Nova code with
-/// a hostname, and that lookup blocks with no future to park on. This is
-/// exactly the caveat [`resolve_addr`] already records for `connect`, with the
-/// same status -- out of scope for this increment rather than handled -- so it
-/// is not restated in full here. "Cannot suspend" is therefore a claim about
-/// the syscalls, not about every string a caller can pass.
+/// sentence above deliberately does not cover it: `bind` alone still looks a
+/// name up on the executor's thread.** `addr` reaches `TcpListener::bind` as a
+/// `&str`, so `std` resolves it through `ToSocketAddrs`: a numeric address
+/// parses in userspace and never blocks, but `std/net`'s `bind(addr: String)`
+/// is reachable from user Nova code with a hostname, and that lookup blocks
+/// with no future to park on. `connect` looks a name up on a thread of the
+/// runtime's (`resolve.rs`); `bind` is not `async`, so it cannot wait for one
+/// without a signature change, a break for every caller (spec 6.5a §3.4.4).
+/// "Cannot suspend" is therefore a claim about the syscalls, not about every
+/// string a caller can pass.
 ///
-/// **Resolution also differs from this module's `connect` in a second way,
-/// written down nowhere until now:** `connect` goes through [`resolve_addr`],
-/// which takes only the *first* address a multi-address name yields; this
-/// hands the whole string to `std`, whose `TcpListener::bind` attempts each
-/// resolved address in turn and reports a failure only once every one of them
-/// has failed. So a multi-address name gets a try-each policy here and a
-/// first-only policy there. Neither is wrong, but they are not the same
-/// policy, and a reader assuming the two intrinsics resolve identically would
-/// be wrong.
+/// **Both try every address a name gives**, in the system's order: `std`'s
+/// `TcpListener::bind` attempts each resolved address in turn and reports a
+/// failure only once every one of them has failed, and `connect` does the
+/// same over the addresses its lookup thread found.
 ///
 /// `set_nonblocking(true)` is load-bearing rather than hygiene: an `accept`
 /// against a blocking listener would block this whole executor thread instead
@@ -472,33 +484,6 @@ pub unsafe extern "C" fn nova_rt_net_local_port(fd: i64) -> i64 {
     }
 }
 
-/// Resolve `addr` ("host:port") to one socket address.
-///
-/// Uses `std`'s own `ToSocketAddrs` -- the identical resolution
-/// `std::net::TcpStream::connect` performs -- and takes the first result.
-///
-/// **That first-only choice is *not* what `std` does, and the sentence here
-/// used to claim it was.** `std::net::TcpStream::connect` attempts each
-/// resolved address in turn and reports a failure only once every one of them
-/// has failed; this attempts exactly one. The behaviour is deliberate and
-/// unchanged -- the two-phase, non-blocking `connect` this module builds has
-/// no place to hold "the addresses not tried yet" across a suspension, and
-/// [`nova_rt_net_listen`]'s own doc comment already records that the two
-/// intrinsics therefore resolve by different policies -- but the *reason*
-/// given was false, so it is gone. A multi-address name that resolves to a
-/// dead address first fails here where `std` would have moved on.
-///
-/// Every caller in this project's own fixtures passes a numeric loopback
-/// address, for which this never reaches real DNS; a hostname would, and
-/// this module does not attempt to make that lookup itself non-blocking --
-/// out of scope for this task, which specifies the `connect` *syscall* as
-/// the non-blocking half.
-fn resolve_addr(addr: &str) -> std::io::Result<SocketAddr> {
-    addr.to_socket_addrs()?
-        .next()
-        .ok_or_else(|| std::io::Error::other("no addresses resolved for connect"))
-}
-
 /// The raw OS handle underneath `stream`, widened to the `RawSocket` this
 /// crate's poller and executor share.
 #[cfg(unix)]
@@ -760,153 +745,363 @@ fn platform_connect(addr: SocketAddr) -> std::io::Result<TcpStream> {
     Err(std::io::Error::from_raw_os_error(err))
 }
 
-/// Where the connect future keeps its socket between polls. One past the
-/// last slot the ABI reserves, so the state object is one word larger than
-/// `STATE_MIN_SIZE` -- the same arrangement `SLEEP_SLOT_DEADLINE_NANOS` uses.
-///
-/// Reused for two different values across the future's short life: before
-/// the first poll it holds the address argument's `NovaStr` pointer (kept
-/// alive by this state object's own GC root/scan, exactly as
-/// `SLEEP_SLOT_DEADLINE_NANOS` needs no rooting of its own for a plain
-/// `Int`); the first poll reads that out and overwrites this same slot with
-/// the socket's table fd for the second poll to look back up.
+// ---------------------------------------------------------------------------
+// `connect` and `connect_timeout`: one state machine (spec 6.5a §3.4.4).
+//
+// Both futures run [`poll_connect`]: `nova_rt_net_connect_future` with no
+// deadline, `nova_rt_net_connect_timeout_future` with one. Its first poll
+// reads the address: a numeric one goes straight to connecting, a host name
+// starts a lookup on a thread (`resolve.rs`) and parks on a bare deadline
+// until the answer is there. Then every address is tried in turn, each with
+// all that is left of the deadline: a refused or failed one has its socket
+// closed and the next is tried, and when every one has failed the last
+// failure is the result. A socket still connecting when the deadline passes
+// is closed and the result is `TimedOut`, so a connect cut off by its
+// deadline leaves no socket behind.
+//
+// What lives where between polls: the state object holds the address (kept
+// for the future's whole life), the deadline argument, the phase in its
+// resume tag, the id of the connect's `resolve.rs` entry, and the socket's
+// table descriptor once there is one; the entry holds the deadline, the
+// lookup, the addresses not yet tried and the socket in progress. That entry
+// is the place to hold "the addresses not tried yet across a suspension" that
+// this module once lacked, which is why a connect used to try only the
+// first.
+// ---------------------------------------------------------------------------
+
+/// The connect's socket: the table descriptor of the socket in progress, and
+/// of the connection once it is made, which the success path also stashes.
+/// Zero until a socket exists.
 const CONNECT_SLOT_SOCK: usize = STATE_SLOT_TEMPS;
 
-/// State size for a connect future: the ABI minimum plus the one temp slot
-/// holding the address pointer, and later the socket.
-const CONNECT_STATE_SIZE: usize = STATE_MIN_SIZE + 8;
+/// The address argument's `NovaStr` pointer, kept for the future's whole life
+/// (kept alive by this state object's own GC root and scan), so a poll can
+/// always name the address in a message -- even after the connect's entry was
+/// swept.
+const CONNECT_SLOT_ADDR: usize = STATE_SLOT_TEMPS + 1;
 
-const _: () = assert!(CONNECT_STATE_SIZE >= (CONNECT_SLOT_SOCK + 1) * 8);
+/// The `ms` argument: the deadline, counted from the first poll, or below 0
+/// for none.
+const CONNECT_SLOT_MS: usize = STATE_SLOT_TEMPS + 2;
 
-/// What starting a connect attempt produced.
-enum Started {
-    /// The `connect` syscall is in progress (or, rarely, already
-    /// succeeded) -- park on write readiness and let the next poll's
-    /// `SO_ERROR` check settle it. Carries the raw socket to park on.
-    WouldBlock(RawSocket),
-    /// The `connect` syscall failed synchronously, most commonly
-    /// `ECONNREFUSED`/`WSAECONNREFUSED` for a loopback RST (see this
-    /// module's own doc comment on why that can arrive before any park is
-    /// ever staged). Carries the status [`fail`] already produced.
-    Failed(i64),
+/// The id of the connect's entry in `resolve.rs`'s table, once it has one.
+const CONNECT_SLOT_ENTRY: usize = STATE_SLOT_TEMPS + 3;
+
+/// State size for a connect future: the ABI minimum plus the four temp slots
+/// above.
+const CONNECT_STATE_SIZE: usize = STATE_MIN_SIZE + 32;
+
+const _: () = assert!(CONNECT_STATE_SIZE >= (CONNECT_SLOT_ENTRY + 1) * 8);
+
+/// The phases a connect's resume tag records: not yet polled, waiting for its
+/// lookup, connecting. The tag tells a poll whose entry is gone which of the
+/// two `TimedOut` messages is its own.
+const PHASE_START: i64 = 0;
+const PHASE_LOOKING_UP: i64 = 1;
+const PHASE_CONNECTING: i64 = 2;
+
+#[cfg(test)]
+thread_local! {
+    /// When set, a connect's syscall is replaced by a socket that never
+    /// becomes writable (see [`never_writable_for_test`]): a loopback connect
+    /// settles at once, so only this can hold a connect still pending at its
+    /// deadline without a network.
+    static CONNECT_PENDS_FOR_TEST: Cell<bool> = const { Cell::new(false) };
 }
 
-/// The first poll's work: read the address out of `slots`, resolve it,
-/// create a non-blocking socket, and issue `connect`.
+/// What one poll of a connect came to.
+enum Step {
+    /// Parked: a wait is staged.
+    Pending,
+    /// Finished, with this status.
+    Done(i64),
+}
+
+/// What became of a socket in progress, read when its task is woken.
+enum Settled {
+    /// Connected: `SO_ERROR` is clear and the peer answers `getpeername`.
+    Connected,
+    /// Still connecting: no error, and no peer yet. Carries the raw socket to
+    /// park on again.
+    Connecting(RawSocket),
+    /// The attempt failed.
+    Failed(std::io::Error),
+    /// The descriptor is not in the table at all.
+    Gone,
+}
+
+/// The connect future's poll function: [`connect_step`], with its status
+/// written to the output slot once it is done.
 ///
-/// On success, registers the new `TcpStream` in [`SOCKETS`] and overwrites
-/// `slots[CONNECT_SLOT_SOCK]` with its table fd -- the address pointer that
-/// slot held until this point is never read again after this call.
-fn start_connect(slots: *mut i64) -> Started {
+/// Must not unwind, as `poll_sleep` and `poll_join` must not (see `task.rs`'s
+/// `PollFn` doc comment): every fallible step -- the table borrows, the
+/// lookup's slot, every I/O call -- returns a value this maps into a status
+/// rather than unwrapping.
+unsafe extern "C-unwind" fn poll_connect(state: *mut u8, _task_ctx: *mut u8) -> i64 {
+    let slots = state as *mut i64;
+    match connect_step(slots) {
+        Step::Pending => POLL_PENDING,
+        Step::Done(status) => {
+            // SAFETY: `state` is the object `connect_future` built, at least
+            // `CONNECT_STATE_SIZE` bytes; this is its output slot.
+            unsafe { slots.add(STATE_SLOT_OUTPUT).write(status) };
+            POLL_READY
+        }
+    }
+}
+
+/// One poll of a connect: its start, or a look at its lookup or its socket.
+/// The connect's entry is taken out of `resolve.rs`'s table for the poll and
+/// put back only if the connect is still pending, so a finished connect's
+/// entry is gone with it.
+fn connect_step(slots: *mut i64) -> Step {
     // SAFETY: `slots` is the connect future's own state object, at least
-    // `CONNECT_STATE_SIZE` bytes; `nova_rt_net_connect_future` wrote the
-    // address pointer into `CONNECT_SLOT_SOCK` at construction, and this is
-    // the first poll, so nothing has overwritten it yet.
-    let ptr = unsafe { slots.add(CONNECT_SLOT_SOCK).read() } as *const NovaStr;
-    // SAFETY: `ptr` is the address `nova_rt_net_connect_future` was given,
-    // kept alive by this state object's own GC root and scan for as long as
-    // this slot has not yet been overwritten -- true up to this read.
-    let addr_str = unsafe { crate::as_str(ptr) };
-
-    let addr = match resolve_addr(addr_str) {
-        Ok(addr) => addr,
-        Err(e) => return Started::Failed(fail(&e)),
+    // `CONNECT_STATE_SIZE` bytes, so every slot read here is in bounds.
+    let (tag, ptr) = unsafe {
+        (
+            slots.add(STATE_SLOT_TAG).read(),
+            slots.add(CONNECT_SLOT_ADDR).read() as *const NovaStr,
+        )
     };
+    // SAFETY: `ptr` is the address `connect_future` was given, kept alive by
+    // this state object's own GC root and scan for the future's whole life.
+    let addr = unsafe { crate::as_str(ptr) };
+    if tag == PHASE_START {
+        return start_connect(slots, addr);
+    }
+    // SAFETY: same object; the first poll wrote the entry's id before it
+    // returned pending.
+    let id = unsafe { slots.add(CONNECT_SLOT_ENTRY).read() };
+    let Some(mut entry) = crate::resolve::take(id) else {
+        // Swept by another connect's start, which happens only once the
+        // deadline has passed.
+        return Step::Done(timed_out(tag, addr));
+    };
+    let step = if tag == PHASE_LOOKING_UP {
+        looking_up(slots, &mut entry, addr)
+    } else {
+        connecting(slots, &mut entry, addr)
+    };
+    if let Step::Pending = step {
+        crate::resolve::put_back(id, entry);
+    }
+    step
+}
 
-    match platform_connect(addr) {
-        Ok(stream) => {
-            let raw = raw_socket_of(&stream);
-            let table_fd = register_new_socket(Sock::Stream(stream));
-            // SAFETY: same object; the address has been read out above, so
-            // overwriting this slot with the table fd loses nothing
-            // `finish_connect` still needs.
-            unsafe { slots.add(CONNECT_SLOT_SOCK).write(table_fd) };
-            Started::WouldBlock(raw)
+/// The first poll: sweep the entries abandoned past their deadlines (closing
+/// their sockets), fix this connect's deadline, read its address, and look it
+/// up or connect to it.
+fn start_connect(slots: *mut i64, addr: &str) -> Step {
+    let now = Instant::now();
+    for fd in crate::resolve::sweep(now) {
+        remove_socket(fd);
+    }
+    // SAFETY: same object; written at construction.
+    let ms = unsafe { slots.add(CONNECT_SLOT_MS).read() };
+    let deadline = match u64::try_from(ms) {
+        Ok(ms) => now.checked_add(Duration::from_millis(ms)),
+        Err(_) => None,
+    };
+    let mut entry = match crate::resolve::target_of(addr) {
+        Ok(crate::resolve::Target::Numeric(at)) => crate::resolve::Entry::numeric(at, deadline),
+        Ok(crate::resolve::Target::Name { host, port }) => {
+            crate::resolve::Entry::named(host, port, deadline)
         }
-        Err(e) => Started::Failed(fail(&e)),
+        Err(e) => return Step::Done(fail(&e)),
+    };
+    let step = if entry.looking_up() {
+        // SAFETY: same object, its resume tag.
+        unsafe { slots.add(STATE_SLOT_TAG).write(PHASE_LOOKING_UP) };
+        looking_up(slots, &mut entry, addr)
+    } else {
+        // SAFETY: same object, its resume tag.
+        unsafe { slots.add(STATE_SLOT_TAG).write(PHASE_CONNECTING) };
+        connecting(slots, &mut entry, addr)
+    };
+    if let Step::Pending = step {
+        let id = crate::resolve::insert(entry);
+        // SAFETY: same object; read back by every later poll.
+        unsafe { slots.add(CONNECT_SLOT_ENTRY).write(id) };
     }
+    step
 }
 
-/// The second poll's work: look up the socket `start_connect` registered and
-/// check whether it finished connecting or was refused.
-///
-/// `TcpStream::take_error` is `std`'s own `SO_ERROR` check -- reused rather
-/// than a second, raw `getsockopt` call, since it already does exactly what
-/// this needs. `Ok(None)` is success; anything else -- a pending socket
-/// error, or the table lookup itself missing -- removes the entry (nothing
-/// further can be done with a failed connection) and reports the failure
-/// through the same [`fail`] every other status in this module already uses.
-fn finish_connect(slots: *mut i64) -> i64 {
-    // SAFETY: same object; `start_connect` overwrote this slot with the
-    // table fd before parking, and this is the second poll.
-    let table_fd = unsafe { slots.add(CONNECT_SLOT_SOCK).read() };
-    match with_stream(table_fd, |stream| stream.take_error()) {
-        Some(Ok(None)) => {
-            stash_i64(table_fd);
-            OK
+/// Waiting for the lookup: take its answer and go on to connecting, or park
+/// on a bare deadline until it is worth looking again, or report a failed
+/// lookup (`NotFound`) or the deadline (`TimedOut`).
+fn looking_up(slots: *mut i64, entry: &mut crate::resolve::Entry, addr: &str) -> Step {
+    match entry.poll_lookup(Instant::now()) {
+        crate::resolve::LookupStep::Found => {
+            // SAFETY: same object, its resume tag.
+            unsafe { slots.add(STATE_SLOT_TAG).write(PHASE_CONNECTING) };
+            connecting(slots, entry, addr)
         }
-        Some(Ok(Some(e))) => {
-            remove_socket(table_fd);
-            fail(&e)
+        crate::resolve::LookupStep::Wait(at) => {
+            stage_deadline_park(at);
+            Step::Pending
         }
-        Some(Err(e)) => {
-            remove_socket(table_fd);
-            fail(&e)
-        }
-        None => closed_fd_error(),
+        crate::resolve::LookupStep::Failed(e) => Step::Done(fail(&e)),
+        crate::resolve::LookupStep::TimedOut => Step::Done(timed_out(PHASE_LOOKING_UP, addr)),
     }
 }
 
-/// The connect future's poll function: non-blocking `connect`, parked on
-/// write readiness, resolved by checking the socket error on the second
-/// poll.
-///
-/// Must not unwind, as `poll_sleep` and `poll_join` must not (see `task.rs`'s
-/// `PollFn` doc comment): every fallible step here -- the borrow in
-/// `with_stream`/`register_new_socket`/`remove_socket`, and every I/O call --
-/// already returns a `Result` this function maps into a status rather than
-/// unwrapping.
-unsafe extern "C-unwind" fn poll_connect(state: *mut u8, _task_ctx: *mut u8) -> i64 {
-    let slots = state as *mut i64;
-    // SAFETY: `state` is the object `nova_rt_net_connect_future` built, at
-    // least `CONNECT_STATE_SIZE` bytes, so every slot below is in bounds.
-    let tag = unsafe { slots.add(STATE_SLOT_TAG).read() };
-    if tag == 0 {
-        unsafe { slots.add(STATE_SLOT_TAG).write(1) };
-        // Non-blocking connect: expect would-block, park on WRITE readiness.
-        // A blocking connect would pass every loopback test in this project
-        // while defeating this whole increment -- see this module's own doc
-        // comment.
-        match start_connect(slots) {
-            Started::WouldBlock(sock) => {
-                stage_io_park(sock, Interest::Write, None);
-                return POLL_PENDING;
+/// Connecting: settle the socket in progress if there is one, then try the
+/// addresses not yet tried, in order, until one is in progress, connects, or
+/// every one has failed. A socket in progress parks on write readiness with
+/// the deadline; one still connecting once the deadline has passed is closed
+/// and `TimedOut`.
+fn connecting(slots: *mut i64, entry: &mut crate::resolve::Entry, addr: &str) -> Step {
+    if let Some(fd) = entry.sock {
+        match settle(fd) {
+            Settled::Connected => {
+                entry.sock = None;
+                stash_i64(fd);
+                return Step::Done(OK);
             }
-            Started::Failed(status) => {
-                // SAFETY: same object, output slot.
-                unsafe { slots.add(STATE_SLOT_OUTPUT).write(status) };
-                return POLL_READY;
+            Settled::Connecting(socket) => {
+                if entry.past_deadline(Instant::now()) {
+                    remove_socket(fd);
+                    entry.sock = None;
+                    return Step::Done(timed_out(PHASE_CONNECTING, addr));
+                }
+                stage_io_park(socket, Interest::Write, entry.deadline);
+                return Step::Pending;
+            }
+            Settled::Failed(e) => {
+                remove_socket(fd);
+                entry.sock = None;
+                if entry.addrs.is_empty() {
+                    return Step::Done(fail(&e));
+                }
+            }
+            Settled::Gone => {
+                entry.sock = None;
+                return Step::Done(closed_fd_error());
+            }
+        }
+    }
+    loop {
+        if entry.past_deadline(Instant::now()) {
+            return Step::Done(timed_out(PHASE_CONNECTING, addr));
+        }
+        let Some(next) = entry.addrs.pop_front() else {
+            // Not reached: a numeric address gives one address, a lookup is
+            // `Found` only with at least one, and a failure with none left
+            // returns before the loop comes round again.
+            return Step::Done(fail(&std::io::Error::other("no address to connect to")));
+        };
+        match open_connect(next) {
+            Ok(stream) => {
+                let socket = raw_socket_of(&stream);
+                let fd = register_new_socket(Sock::Stream(stream));
+                entry.sock = Some(fd);
+                // SAFETY: same object; the socket slot.
+                unsafe { slots.add(CONNECT_SLOT_SOCK).write(fd) };
+                stage_io_park(socket, Interest::Write, entry.deadline);
+                return Step::Pending;
+            }
+            Err(e) => {
+                if entry.addrs.is_empty() {
+                    return Step::Done(fail(&e));
+                }
             }
         }
     }
-    // Second poll: the socket is write-ready (or its deadline is irrelevant
-    // here -- `connect` parks with none); `SO_ERROR` says whether the
-    // connection actually established or was refused.
-    let status = finish_connect(slots);
-    // SAFETY: same object, output slot.
-    unsafe { slots.add(STATE_SLOT_OUTPUT).write(status) };
-    POLL_READY
+}
+
+/// What became of the socket in progress behind `fd`: an error `SO_ERROR`
+/// holds (`take_error`, `std`'s own `getsockopt`) is a failure; no error and
+/// a peer `getpeername` reports is a connection; no error and
+/// `NotConnected` is a connect still in progress -- woken by its deadline, or
+/// by nothing at all, the transient `await_peer_addr_for_test` records.
+fn settle(fd: i64) -> Settled {
+    let seen = with_stream(fd, |stream| match stream.take_error() {
+        Ok(None) => match stream.peer_addr() {
+            Ok(_) => Settled::Connected,
+            Err(e) if e.kind() == std::io::ErrorKind::NotConnected => {
+                Settled::Connecting(raw_socket_of(stream))
+            }
+            Err(e) => Settled::Failed(e),
+        },
+        Ok(Some(e)) | Err(e) => Settled::Failed(e),
+    });
+    seen.unwrap_or(Settled::Gone)
+}
+
+/// Start a connect to `addr`: [`platform_connect`], or in a test that asked
+/// for it, a socket that never becomes writable.
+fn open_connect(addr: SocketAddr) -> std::io::Result<TcpStream> {
+    #[cfg(test)]
+    if CONNECT_PENDS_FOR_TEST.with(Cell::get) {
+        return never_writable_for_test();
+    }
+    platform_connect(addr)
+}
+
+/// A socket no poll ever reports writable, as a `TcpStream`: a listening
+/// socket, which `select` and `WSAPoll` report only for reading, and whose
+/// `getpeername` is `NotConnected`, so [`settle`] reads it as a connect still
+/// in progress for as long as it is asked.
+#[cfg(test)]
+fn never_writable_for_test() -> std::io::Result<TcpStream> {
+    let listener = TcpListener::bind("127.0.0.1:0")?;
+    #[cfg(unix)]
+    {
+        use std::os::unix::io::{FromRawFd, IntoRawFd};
+        // SAFETY: the descriptor is the listener's, given up by
+        // `into_raw_fd`, so this stream is its only owner.
+        Ok(unsafe { TcpStream::from_raw_fd(listener.into_raw_fd()) })
+    }
+    #[cfg(windows)]
+    {
+        use std::os::windows::io::{FromRawSocket, IntoRawSocket};
+        // SAFETY: the socket is the listener's, given up by
+        // `into_raw_socket`, so this stream is its only owner.
+        Ok(unsafe { TcpStream::from_raw_socket(listener.into_raw_socket()) })
+    }
+}
+
+/// The deadline's status and message: "timed out looking up <host>" while the
+/// lookup ran, "timed out connecting to <host>:<port>" after, the address as
+/// it was given.
+fn timed_out(phase: i64, addr: &str) -> i64 {
+    let mut message = String::with_capacity(addr.len() + 24);
+    if phase == PHASE_LOOKING_UP {
+        message.push_str("timed out looking up ");
+        message.push_str(addr.rsplit_once(':').map_or(addr, |(host, _)| host));
+    } else {
+        message.push_str("timed out connecting to ");
+        message.push_str(addr);
+    }
+    fail(&std::io::Error::new(std::io::ErrorKind::TimedOut, message))
+}
+
+/// A connect future for `addr` with the deadline `ms`, or none for `ms`
+/// below 0. Fresh on every call, for the reason
+/// `nova_rt_task_sleep_future_nanos`'s doc comment gives: everything carried
+/// across a suspension is in this state object, so two connects in flight at
+/// once would otherwise corrupt each other.
+fn connect_future(addr: *const NovaStr, ms: i64) -> *mut u8 {
+    let poll: PollFn = poll_connect;
+    build_future(poll, CONNECT_STATE_SIZE, |slots| {
+        // SAFETY: `slots` addresses a live `CONNECT_STATE_SIZE` block, and
+        // both slots are in bounds by the assertion above. Stores the address
+        // pointer itself, not a copy, kept alive by this state object's own
+        // GC root and scan.
+        unsafe {
+            slots.add(CONNECT_SLOT_ADDR).write(addr as i64);
+            slots.add(CONNECT_SLOT_MS).write(ms);
+        }
+    })
 }
 
 /// A fresh `Future<Int>` (a status, per this module's boundary design -- see
 /// `fs.rs`'s own module doc comment) that connects to `addr` ("host:port"),
-/// non-blockingly.
+/// non-blockingly, with no deadline: `std/net`'s `connect`.
 ///
-/// **The state object is fresh on every call**, not shared, for the same
-/// reason `nova_rt_task_sleep_future_nanos`'s doc comment gives: the whole value
-/// carried across a suspension is this state object's own resume tag and
-/// socket slot, so two connects in flight at once would otherwise corrupt
-/// each other.
+/// A host name is looked up on a thread of the runtime's (`resolve.rs`) while
+/// other tasks run, and each address it gives is tried in turn; the result is
+/// the last address's, or `NOT_FOUND` if the name cannot be looked up.
 ///
 /// On success, the new fd is stashed via `Slot::Buffer` exactly as
 /// `file.rs`'s `nova_rt_file_open` stashes its own new fd -- the status word
@@ -916,15 +1111,24 @@ unsafe extern "C-unwind" fn poll_connect(state: *mut u8, _task_ctx: *mut u8) ->
 /// `addr` must point to a live `NovaStr`.
 #[no_mangle]
 pub unsafe extern "C-unwind" fn nova_rt_net_connect_future(addr: *const NovaStr) -> *mut u8 {
-    let poll: PollFn = poll_connect;
-    build_future(poll, CONNECT_STATE_SIZE, |slots| {
-        // SAFETY: `slots` addresses a live `CONNECT_STATE_SIZE` block, and
-        // `CONNECT_SLOT_SOCK` is in bounds by the assertion above. Stores the
-        // address pointer itself, not a copy -- kept alive by this state
-        // object's own GC root and scan until `start_connect` reads it back
-        // on the first poll and overwrites this slot with the socket.
-        unsafe { slots.add(CONNECT_SLOT_SOCK).write(addr as i64) };
-    })
+    connect_future(addr, -1)
+}
+
+/// A fresh `Future<Int>` that connects to `addr` ("host:port") as
+/// [`nova_rt_net_connect_future`] does, giving up `ms` milliseconds after its
+/// first poll: `TIMED_OUT`, "timed out looking up <host>" or "timed out
+/// connecting to <host>:<port>", with the socket in progress closed, so a
+/// connect cut off by its deadline leaves none behind. Each address is tried
+/// with all that is left of the deadline. `ms` below 0 is no deadline.
+///
+/// # Safety
+/// `addr` must point to a live `NovaStr`.
+#[no_mangle]
+pub unsafe extern "C-unwind" fn nova_rt_net_connect_timeout_future(
+    addr: *const NovaStr,
+    ms: i64,
+) -> *mut u8 {
+    connect_future(addr, ms)
 }
 
 // ---------------------------------------------------------------------------
@@ -1247,8 +1451,8 @@ const _: () = assert!(RT_STATE_SIZE >= (RT_SLOT_DEADLINE + 1) * 8);
 /// (`wake_ready`/`wake_due`) just move a parked task back onto the ready
 /// queue -- neither records *why* for this function to read back on its next
 /// call. So this never asks; it re-derives the answer directly, the same way
-/// `finish_connect` re-derives a refusal from `SO_ERROR` rather than being
-/// told one occurred. Every poll retries [`try_read`] first -- if data (or
+/// [`settle`] re-derives a refusal from `SO_ERROR` rather than being told one
+/// occurred. Every poll retries [`try_read`] first -- if data (or
 /// EOF) is there, that settles it regardless of what woke this task. Only a
 /// [`ReadStep::WouldBlock`] needs the second check: has [`RT_SLOT_DEADLINE`]
 /// (an absolute deadline by now) already passed? If so, this reports
@@ -1319,9 +1523,10 @@ unsafe extern "C-unwind" fn poll_read_timeout(state: *mut u8, _task_ctx: *mut u8
 /// including EOF/short-read semantics and where the bytes land on success.
 ///
 /// Stages `Wait::Io { socket, interest: Interest::Read, deadline: Some(_) }`
-/// through `task.rs`'s `stage_io_park` seam -- the only operation in this
-/// module that ever passes a deadline through it; `connect`, plain `read`,
-/// plain `write` and `accept` each stage `None`.
+/// through `task.rs`'s `stage_io_park` seam -- one of the two operations in
+/// this module that pass a deadline through it, with a connect that has one
+/// (`nova_rt_net_connect_timeout_future`); `std/net`'s `connect`, plain
+/// `read`, plain `write` and `accept` each stage `None`.
 ///
 /// # Safety
 /// No pointer argument, so no dereference precondition beyond `build_future`'s
diff --git a/crates/nova-runtime/src/resolve.rs b/crates/nova-runtime/src/resolve.rs
new file mode 100644
index 00000000..482577e5
--- /dev/null
+++ b/crates/nova-runtime/src/resolve.rs
@@ -0,0 +1,558 @@
+//! Name lookups off the executor's thread, for `net.rs`'s two connect
+//! futures (spec `docs/superpowers/specs/2026-12-08-phase-6-5a-the-http-client-and-handlers-that-await-design.md`
+//! §3.4).
+//!
+//! # The thread, and why it is sound
+//!
+//! A host name is looked up on a thread of its own, named `nova-resolve`,
+//! with Rust's default stack: it is given the host as an owned `String` and
+//! the port, calls `std`'s `(host, port).to_socket_addrs()` -- `getaddrinfo`
+//! on each system, as `std`'s own lookup is -- and stores every address, in
+//! the order the system gave them, into a slot it shares with the executor,
+//! an `Arc<Mutex<Option<io::Result<Vec<SocketAddr>>>>>`. Then it ends.
+//!
+//! ADR 0009 and ADR 0013 refused threads because the collector's heap and
+//! every runtime table are `thread_local!`, so a second thread that saw a
+//! Nova object would race the collector. This thread sees none: no Nova
+//! pointer crosses either way (an owned `String` and a port in, a
+//! `Vec<SocketAddr>` out); it runs only `std`'s lookup and calls nothing in
+//! this runtime, so it touches no `thread_local!` of the executor's; it
+//! allocates on the Rust heap alone, never through `gc::alloc`; and only the
+//! executor's thread reads the answer and turns it into a status, a stash and
+//! a socket in its own tables. So no thread but the executor's runs Nova code
+//! or touches its heap.
+//!
+//! # How the waiting task learns the answer
+//!
+//! By polled deadlines, inside the runtime: a connect whose lookup has no
+//! answer yet stages a bare deadline one interval ahead
+//! (`task::stage_deadline_park`) and returns pending; woken, it looks again.
+//! The interval starts at 1 ms and doubles to 16 ms, never past the
+//! connect's own deadline. Nothing new is added to the executor or the
+//! poller: a deadline is a wake source the executor already has, and no
+//! descriptor joins the poller's set, so its one `#[cfg]` seam does not
+//! change. The executor never waits on the slot either: it only ever
+//! `try_lock`s it.
+//!
+//! The thread holds the slot's lock for the whole lookup, so the executor's
+//! `try_lock` reads `WouldBlock` while the lookup runs, and **a poisoned
+//! slot is exactly the mark of a lookup thread that panicked**: the poll
+//! reads it as a failed lookup, `NotFound`, "the lookup failed", rather than
+//! panicking itself.
+//!
+//! # The cap, and abandonment
+//!
+//! At most [`MAX_LOOKUP_THREADS`] lookup threads are alive at once, counted
+//! per executor thread (a program runs one): a count raised before a thread
+//! starts and lowered by the thread as it ends, unwinding included. A lookup
+//! started at the cap waits, polled the same way, for a thread to end or for
+//! its deadline. A thread that cannot be started fails its lookup,
+//! `NotFound`, "cannot look up <host>: " and the error.
+//!
+//! A lookup cannot be cancelled. Past its deadline the connect returns
+//! `TimedOut` and leaves it: the thread finishes `getaddrinfo`, stores into a
+//! slot nobody reads, and ends, the slot freed with the thread's `Arc`. A
+//! program exits without waiting for it.
+//!
+//! # The table
+//!
+//! [`LOOKUPS`] maps a connect's id, held in its state object, to an
+//! [`Entry`]: the lookup (if any), the deadline, the addresses not yet tried
+//! and the socket in progress, a `net.rs` table descriptor. An entry goes when
+//! its connect finishes. One whose future was abandoned under `std/time`'s
+//! `timeout` is swept by the next connect's start once its deadline has
+//! passed ([`sweep`]), and `net.rs` closes its socket in progress. With no
+//! deadline (`std/net`'s `connect`) an abandoned entry stays until the
+//! program exits, as that connect's socket always has.
+//!
+//! # Panic-freedom
+//!
+//! Everything here but the thread's own body runs inside a connect's poll
+//! function, reachable from a generated poll boundary with no landing pad, so
+//! nothing in this file's production code may panic:
+//! `no_resolve_function_can_panic` holds that the same way `net.rs`'s guard
+//! holds its own.
+
+use std::cell::{Cell, RefCell};
+use std::collections::{HashMap, VecDeque};
+use std::io;
+use std::net::{SocketAddr, ToSocketAddrs};
+use std::sync::atomic::{AtomicUsize, Ordering};
+use std::sync::{Arc, Mutex, TryLockError};
+use std::time::{Duration, Instant};
+
+/// The most lookup threads alive at once, per executor thread.
+pub(crate) const MAX_LOOKUP_THREADS: usize = 8;
+
+/// The first interval a lookup with no answer waits before looking again.
+const FIRST_INTERVAL: Duration = Duration::from_millis(1);
+
+/// The longest interval: the first, doubled four times.
+const LAST_INTERVAL: Duration = Duration::from_millis(16);
+
+/// A lookup's answer: every address, in the order the system gave them.
+type Answer = io::Result<Vec<SocketAddr>>;
+
+/// Where a lookup thread leaves its answer for the executor.
+type AnswerSlot = Arc<Mutex<Option<Answer>>>;
+
+/// What a lookup thread calls: `std`'s own lookup in a build, or what a test
+/// replaced it with (`set_resolver_for_test`).
+#[cfg(not(test))]
+type Resolver = fn(&str, u16) -> Answer;
+
+/// What a lookup thread calls, in this crate's tests: shared, so a test's
+/// replacement can capture what it needs (a gate to wait at, the addresses
+/// to give).
+#[cfg(test)]
+pub(crate) type Resolver = Arc<dyn Fn(&str, u16) -> Answer + Send + Sync>;
+
+thread_local! {
+    /// Connects in progress on this executor thread, by id. `thread_local!`
+    /// for the reason `net.rs`'s `SOCKETS` is: only the executor's thread
+    /// reads or writes it.
+    static LOOKUPS: RefCell<HashMap<i64, Entry>> = RefCell::new(HashMap::new());
+    /// Never reused, so a stale id names nothing rather than another
+    /// connect's entry.
+    static NEXT_ID: Cell<i64> = const { Cell::new(1) };
+    /// How many lookup threads this executor thread started are alive: raised
+    /// here before a thread starts, lowered by the thread as it ends.
+    static ALIVE: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
+}
+
+#[cfg(test)]
+thread_local! {
+    /// How many lookup threads this thread has started, for the tests (a
+    /// numeric address must start none).
+    static STARTED_FOR_TEST: Cell<usize> = const { Cell::new(0) };
+    /// The resolver the next lookup threads call in place of `std`'s, for
+    /// the tests.
+    static RESOLVER_FOR_TEST: RefCell<Option<Resolver>> = const { RefCell::new(None) };
+}
+
+/// A connect's address, as its string gives it.
+pub(crate) enum Target<'a> {
+    /// An address that parses as a socket address: connected at once.
+    Numeric(SocketAddr),
+    /// A host name and a port: looked up on a thread first.
+    Name { host: &'a str, port: u16 },
+}
+
+/// What `addr` names: a socket address (`str::parse::<SocketAddr>`, an IPv4
+/// address with a port, or an IPv6 one in brackets with a port), or a host
+/// and a port, split at the last `:`. `InvalidInput`, which the status map
+/// reports as `Other`, for a string with no `:` or a bracketed host that is
+/// not an IPv6 address ("invalid socket address"), and for a port that is not
+/// a number up to 65,535 ("invalid port value") -- the words `std`'s own
+/// parse gives both.
+pub(crate) fn target_of(addr: &str) -> io::Result<Target<'_>> {
+    if let Ok(numeric) = addr.parse::<SocketAddr>() {
+        return Ok(Target::Numeric(numeric));
+    }
+    let invalid = |what: &str| io::Error::new(io::ErrorKind::InvalidInput, what);
+    let Some((host, port)) = addr.rsplit_once(':') else {
+        return Err(invalid("invalid socket address"));
+    };
+    let Ok(port) = port.parse::<u16>() else {
+        return Err(invalid("invalid port value"));
+    };
+    if host.starts_with('[') {
+        return Err(invalid("invalid socket address"));
+    }
+    Ok(Target::Name { host, port })
+}
+
+/// A connect in progress: what [`LOOKUPS`] holds for it.
+pub(crate) struct Entry {
+    /// When the connect gives up, or `None` for `std/net`'s `connect`.
+    pub(crate) deadline: Option<Instant>,
+    /// The lookup, until it has given its addresses; `None` for a numeric
+    /// address.
+    lookup: Option<Lookup>,
+    /// The addresses not yet tried, in the system's order.
+    pub(crate) addrs: VecDeque<SocketAddr>,
+    /// The socket in progress, as a `net.rs` table descriptor.
+    pub(crate) sock: Option<i64>,
+}
+
+/// A name being looked up.
+struct Lookup {
+    host: String,
+    port: u16,
+    /// `None` until a thread has started: a lookup started at the cap waits.
+    slot: Option<AnswerSlot>,
+    /// How long the next wait for the answer is.
+    interval: Duration,
+}
+
+/// What looking at a lookup found.
+pub(crate) enum LookupStep {
+    /// The addresses are in the entry's `addrs`: connect to them.
+    Found,
+    /// The lookup failed, or could not start: `NotFound`, with its message.
+    Failed(io::Error),
+    /// No answer yet: wake at this instant and look again.
+    Wait(Instant),
+    /// The deadline passed first.
+    TimedOut,
+}
+
+impl Entry {
+    /// A connect to `addr` itself, with no lookup.
+    pub(crate) fn numeric(addr: SocketAddr, deadline: Option<Instant>) -> Entry {
+        let mut addrs = VecDeque::new();
+        addrs.push_back(addr);
+        Entry {
+            deadline,
+            lookup: None,
+            addrs,
+            sock: None,
+        }
+    }
+
+    /// A connect to `host`'s addresses on `port`, which a thread looks up
+    /// first, started on the entry's first poll.
+    pub(crate) fn named(host: &str, port: u16, deadline: Option<Instant>) -> Entry {
+        Entry {
+            deadline,
+            lookup: Some(Lookup {
+                host: host.to_owned(),
+                port,
+                slot: None,
+                interval: FIRST_INTERVAL,
+            }),
+            addrs: VecDeque::new(),
+            sock: None,
+        }
+    }
+
+    /// Whether this connect still waits for its lookup.
+    pub(crate) fn looking_up(&self) -> bool {
+        self.lookup.is_some()
+    }
+
+    /// Whether the deadline has passed at `now`.
+    pub(crate) fn past_deadline(&self, now: Instant) -> bool {
+        matches!(self.deadline, Some(at) if now >= at)
+    }
+
+    /// Look at the lookup once: start its thread if none has started and the
+    /// cap allows, take its answer if there is one, and otherwise say when to
+    /// look again, or that the deadline has passed. An answer that arrived by
+    /// the deadline is taken, even if this look comes after it.
+    pub(crate) fn poll_lookup(&mut self, now: Instant) -> LookupStep {
+        let deadline = self.deadline;
+        let Some(lookup) = self.lookup.as_mut() else {
+            return LookupStep::Found;
+        };
+        if lookup.slot.is_none() && alive() < MAX_LOOKUP_THREADS {
+            match start(&lookup.host, lookup.port) {
+                Ok(slot) => lookup.slot = Some(slot),
+                Err(e) => return LookupStep::Failed(cannot_look_up(&lookup.host, &e.to_string())),
+            }
+        }
+        let answer = match &lookup.slot {
+            Some(slot) => match slot.try_lock() {
+                Ok(mut held) => held.take(),
+                Err(TryLockError::WouldBlock) => None,
+                Err(TryLockError::Poisoned(_)) => Some(Err(io::Error::other("the lookup failed"))),
+            },
+            None => None,
+        };
+        match answer {
+            Some(Ok(addrs)) if !addrs.is_empty() => {
+                self.addrs = addrs.into();
+                self.lookup = None;
+                LookupStep::Found
+            }
+            Some(Ok(_)) => LookupStep::Failed(cannot_look_up(&lookup.host, "no addresses found")),
+            Some(Err(e)) => LookupStep::Failed(cannot_look_up(&lookup.host, &e.to_string())),
+            None if matches!(deadline, Some(at) if now >= at) => LookupStep::TimedOut,
+            None => {
+                let at = next_wake(now, lookup.interval, deadline);
+                lookup.interval = lookup.interval.saturating_mul(2).min(LAST_INTERVAL);
+                LookupStep::Wait(at)
+            }
+        }
+    }
+
+    /// Whether this entry's lookup waits at the cap, no thread started yet.
+    #[cfg(test)]
+    fn waiting_at_the_cap(&self) -> bool {
+        matches!(&self.lookup, Some(lookup) if lookup.slot.is_none())
+    }
+}
+
+/// When to look again: `interval` from `now`, but never past `deadline`.
+fn next_wake(now: Instant, interval: Duration, deadline: Option<Instant>) -> Instant {
+    let at = now.checked_add(interval).unwrap_or(now);
+    match deadline {
+        Some(deadline) if deadline < at => deadline,
+        _ => at,
+    }
+}
+
+/// A failed lookup's error: `NotFound`, "cannot look up <host>: " and why.
+fn cannot_look_up(host: &str, why: &str) -> io::Error {
+    let mut message = String::with_capacity(host.len() + why.len() + 18);
+    message.push_str("cannot look up ");
+    message.push_str(host);
+    message.push_str(": ");
+    message.push_str(why);
+    io::Error::new(io::ErrorKind::NotFound, message)
+}
+
+/// How many lookup threads this executor thread started are alive.
+fn alive() -> usize {
+    ALIVE.with(|alive| alive.load(Ordering::Acquire))
+}
+
+/// Lowers the count of live lookup threads when the thread holding it ends,
+/// unwinding included, so a thread that panicked does not hold a place under
+/// the cap for ever.
+struct Alive(Arc<AtomicUsize>);
+
+impl Drop for Alive {
+    fn drop(&mut self) {
+        self.0.fetch_sub(1, Ordering::AcqRel);
+    }
+}
+
+/// `std`'s own lookup: every address `getaddrinfo` gives `host` on `port`, in
+/// its order.
+fn system_lookup(host: &str, port: u16) -> Answer {
+    (host, port).to_socket_addrs().map(|addrs| addrs.collect())
+}
+
+/// What the next lookup thread calls.
+#[cfg(not(test))]
+fn resolver() -> Resolver {
+    system_lookup
+}
+
+/// What the next lookup thread calls: a test's replacement if it set one.
+#[cfg(test)]
+fn resolver() -> Resolver {
+    RESOLVER_FOR_TEST
+        .with(|r| r.try_borrow().ok().and_then(|r| r.clone()))
+        .unwrap_or_else(|| Arc::new(system_lookup))
+}
+
+/// Start a lookup thread for `host` on `port`, counted against the cap, and
+/// return the slot it will answer in. The thread takes the slot's lock before
+/// it looks up and holds it until it has stored the answer, so a panic in the
+/// lookup poisons the slot. `Err` if the thread could not be started.
+fn start(host: &str, port: u16) -> io::Result<AnswerSlot> {
+    let count = ALIVE.with(Arc::clone);
+    count.fetch_add(1, Ordering::AcqRel);
+    let slot: AnswerSlot = Arc::new(Mutex::new(None));
+    let theirs = Arc::clone(&slot);
+    let theirs_count = Arc::clone(&count);
+    let host = host.to_owned();
+    let lookup = resolver();
+    let spawned = std::thread::Builder::new()
+        .name(String::from("nova-resolve"))
+        .spawn(move || {
+            let _alive = Alive(theirs_count);
+            let Ok(mut answer) = theirs.lock() else {
+                return;
+            };
+            *answer = Some(lookup(&host, port));
+        });
+    match spawned {
+        Ok(_detached) => {
+            #[cfg(test)]
+            STARTED_FOR_TEST.with(|n| n.set(n.get() + 1));
+            Ok(slot)
+        }
+        Err(e) => {
+            count.fetch_sub(1, Ordering::AcqRel);
+            Err(e)
+        }
+    }
+}
+
+/// Run `f` on this thread's table, with the fallible borrow every runtime
+/// table here takes: a `RefCell` failure would otherwise cross a generated
+/// poll boundary.
+fn with_lookups<R>(f: impl FnOnce(&mut HashMap<i64, Entry>) -> R) -> R {
+    LOOKUPS.with(|table| {
+        let Ok(mut table) = table.try_borrow_mut() else {
+            crate::task::abort_with("nova_rt_resolve: the lookup table is already borrowed")
+        };
+        f(&mut table)
+    })
+}
+
+/// Put `entry` in the table under a fresh id, and return the id.
+pub(crate) fn insert(entry: Entry) -> i64 {
+    let id = NEXT_ID.with(|next| {
+        let id = next.get();
+        next.set(id + 1);
+        id
+    });
+    with_lookups(|table| table.insert(id, entry));
+    id
+}
+
+/// Take entry `id` out of the table for one poll; `None` if it is gone,
+/// swept past its deadline.
+pub(crate) fn take(id: i64) -> Option<Entry> {
+    with_lookups(|table| table.remove(&id))
+}
+
+/// Put entry `id` back after a poll that left its connect pending.
+pub(crate) fn put_back(id: i64, entry: Entry) {
+    with_lookups(|table| table.insert(id, entry));
+}
+
+/// Remove every entry whose deadline has passed at `now`, and return their
+/// sockets in progress for `net.rs` to close. Run at each connect's start.
+///
+/// **Closing such a socket cannot pull it from under a task that still waits
+/// on it.** A connect parks with a wake no later than its entry's deadline,
+/// and the executor wakes every task whose deadline has passed after each
+/// poll, before it next waits on any socket; so a task whose entry this
+/// sweeps is already queued, or is queued as soon as the poll running now
+/// returns. Polled, it finds its entry gone, which can only mean its deadline
+/// passed, and reports `TimedOut`.
+pub(crate) fn sweep(now: Instant) -> Vec<i64> {
+    with_lookups(|table| {
+        let mut closed = Vec::new();
+        table.retain(|_, entry| {
+            if !entry.past_deadline(now) {
+                return true;
+            }
+            if let Some(fd) = entry.sock {
+                closed.push(fd);
+            }
+            false
+        });
+        closed
+    })
+}
+
+/// Replace the resolver this thread's next lookups call, or with `None` go
+/// back to `std`'s.
+#[cfg(test)]
+pub(crate) fn set_resolver_for_test(resolver: Option<Resolver>) {
+    RESOLVER_FOR_TEST.with(|r| {
+        if let Ok(mut r) = r.try_borrow_mut() {
+            *r = resolver;
+        }
+    });
+}
+
+/// How many lookup threads this thread has started.
+#[cfg(test)]
+pub(crate) fn started_for_test() -> usize {
+    STARTED_FOR_TEST.with(Cell::get)
+}
+
+/// How many lookup threads this thread started are alive.
+#[cfg(test)]
+pub(crate) fn alive_for_test() -> usize {
+    alive()
+}
+
+/// How many entries this thread's table holds.
+#[cfg(test)]
+pub(crate) fn entries_for_test() -> usize {
+    with_lookups(|table| table.len())
+}
+
+/// Whether entry `id` waits at the cap for a thread; `None` if it is gone.
+#[cfg(test)]
+pub(crate) fn waiting_at_the_cap_for_test(id: i64) -> Option<bool> {
+    with_lookups(|table| table.get(&id).map(Entry::waiting_at_the_cap))
+}
+
+#[cfg(test)]
+mod tests {
+    use super::*;
+
+    /// The interval doubles from 1 ms to 16 ms and stays there, and a wake is
+    /// never past the deadline (spec 6.5a §3.4.2).
+    #[test]
+    fn the_interval_doubles_to_16_ms_and_a_wake_never_passes_the_deadline() {
+        let now = Instant::now();
+        let mut entry = Entry::named("localhost", 1, Some(now + Duration::from_millis(20)));
+        // A lookup that has not started, at the cap: hold this thread's count
+        // at the cap for every look, so no thread starts and no answer comes.
+        let count = ALIVE.with(Arc::clone);
+        count.fetch_add(MAX_LOOKUP_THREADS, Ordering::AcqRel);
+        let mut waits = Vec::new();
+        for _ in 0..6 {
+            match entry.poll_lookup(now) {
+                LookupStep::Wait(at) => waits.push(at - now),
+                _ => panic!("a lookup with no thread and no answer waits"),
+            }
+        }
+        let ms = |n| Duration::from_millis(n);
+        assert_eq!(waits, [ms(1), ms(2), ms(4), ms(8), ms(16), ms(16)]);
+        assert!(matches!(
+            entry.poll_lookup(now + ms(15)),
+            LookupStep::Wait(at) if at == now + ms(20)
+        ));
+        assert!(matches!(
+            entry.poll_lookup(now + ms(20)),
+            LookupStep::TimedOut
+        ));
+        assert_eq!(started_for_test(), 0, "the cap held: no thread started");
+        count.fetch_sub(MAX_LOOKUP_THREADS, Ordering::AcqRel);
+    }
+
+    /// What a connect's string names (spec 6.5a §3.4.1, §3.3.1).
+    #[test]
+    fn a_target_is_numeric_a_name_or_invalid() {
+        assert!(matches!(target_of("127.0.0.1:80"), Ok(Target::Numeric(_))));
+        assert!(matches!(target_of("[::1]:80"), Ok(Target::Numeric(_))));
+        assert!(matches!(
+            target_of("localhost:8080"),
+            Ok(Target::Name {
+                host: "localhost",
+                port: 8080
+            })
+        ));
+        for (addr, why) in [
+            ("localhost", "invalid socket address"),
+            ("[zz]:80", "invalid socket address"),
+            ("localhost:70000", "invalid port value"),
+            ("localhost:x", "invalid port value"),
+        ] {
+            match target_of(addr) {
+                Err(e) => {
+                    assert_eq!(e.kind(), io::ErrorKind::InvalidInput, "{addr}");
+                    assert_eq!(e.to_string(), why, "{addr}");
+                }
+                Ok(_) => panic!("{addr} must be refused"),
+            }
+        }
+    }
+
+    /// This module's panic-freedom claim, pinned the same mechanical way
+    /// `net.rs`'s `no_net_intrinsic_can_panic` pins its own: nothing in this
+    /// file's production code may panic, since it runs inside a connect's
+    /// poll function. Scans only the part of this file before its own
+    /// `mod tests` block, as that guard does.
+    #[test]
+    fn no_resolve_function_can_panic() {
+        let source = include_str!("resolve.rs");
+        let production = source.split("mod tests {").next().unwrap_or(source);
+        for needle in [
+            ".borrow_mut()",
+            ".borrow()",
+            "unwrap()",
+            ".expect(",
+            "panic!",
+            "format!",
+        ] {
+            assert!(
+                !production.contains(needle),
+                "a lookup function must not panic: `{needle}` found in this \
+                 file's production code, which runs inside a connect's poll \
+                 function with no landing pad to unwind through"
+            );
+        }
+    }
+}
diff --git a/crates/nova-runtime/src/task.rs b/crates/nova-runtime/src/task.rs
index 3660f107..f8932c1c 100644
--- a/crates/nova-runtime/src/task.rs
+++ b/crates/nova-runtime/src/task.rs
@@ -710,13 +710,16 @@ fn stage_park(wait: Wait) {
 /// The property does not depend on the number, so the number is gone rather
 /// than corrected.)
 ///
-/// `net.rs` calls this from five production sites: `poll_connect`
-/// (`Interest::Write`), `poll_read` (`Interest::Read`), `poll_write`
-/// (`Interest::Write`), `poll_read_timeout` (`Interest::Read`, and the only
-/// one of the five that passes a `deadline`) and `poll_accept`
-/// (`Interest::Read`, because accept-readiness *is* read-readiness on both
-/// `select` and `WSAPoll`, which is why a listening socket needed no third
-/// `Interest`). An earlier `#[allow(dead_code)]` here recorded that no caller
+/// `net.rs` calls this from six production sites, in five poll functions:
+/// two in `poll_connect`'s `connecting` (`Interest::Write`, for a socket in
+/// progress and for the next address tried, each passing the connect's
+/// deadline when it has one), and one each in `poll_read` (`Interest::Read`),
+/// `poll_write` (`Interest::Write`), `poll_read_timeout` (`Interest::Read`,
+/// always with a `deadline`) and `poll_accept` (`Interest::Read`, because
+/// accept-readiness *is* read-readiness on both `select` and `WSAPoll`, which
+/// is why a listening socket needed no third `Interest`). A connect whose
+/// name is still being looked up parks through [`stage_deadline_park`]
+/// instead. An earlier `#[allow(dead_code)]` here recorded that no caller
 /// existed yet; it has been removed with its reason rather than left to mask a
 /// real dead-code finding.
 pub(crate) fn stage_io_park(socket: RawSocket, interest: Interest, deadline: Option<Instant>) {
@@ -727,6 +730,18 @@ pub(crate) fn stage_io_park(socket: RawSocket, interest: Interest, deadline: Opt
     });
 }
 
+/// Stage a bare deadline: wake the current task once the clock reaches `at`.
+///
+/// The second narrow seam `net.rs` stages a wait through, beside
+/// [`stage_io_park`], so it never builds a [`Wait`] itself: a connect whose
+/// name is still being looked up on a thread of the runtime's (`resolve.rs`)
+/// parks on one of these, one interval ahead, and looks at the lookup's slot
+/// again when woken (spec 6.5a §3.4.2). Nothing new in the executor: a
+/// deadline is a wake source it already has.
+pub(crate) fn stage_deadline_park(at: Instant) {
+    stage_park(Wait::Deadline(at));
+}
+
 /// Poll task `id` once. On [`POLL_PENDING`], re-queue it for another turn --
 /// or, if the poll staged a park via [`stage_park`], move it to [`PARKED`]
 /// instead. On [`POLL_READY`], copy its output out of the state object into
diff --git a/crates/nova-typeck/src/check.rs b/crates/nova-typeck/src/check.rs
index ebef36df..4e031853 100644
--- a/crates/nova-typeck/src/check.rs
+++ b/crates/nova-typeck/src/check.rs
@@ -4702,6 +4702,7 @@ impl<'a> Checker<'a> {
             | Builtin::NetListen
             | Builtin::NetLocalPort
             | Builtin::NetAccept
+            | Builtin::NetConnectTimeout
             | Builtin::BytesLen
             | Builtin::BytesFromString
             | Builtin::BytesIsUtf8
@@ -9236,10 +9237,11 @@ pub(crate) fn builtin_signature(builtin: Builtin) -> (Vec<Ty>, Ty) {
         // the syscall claim is the whole story. `NetListen` takes a `String` a
         // user program chooses, and a
         // hostname in it resolves through `std`'s `ToSocketAddrs` — a blocking
-        // lookup with no future to park on. `resolve_addr`'s own doc comment in
-        // `crates/nova-runtime/src/net.rs` records that caveat for `connect`,
-        // and it applies to `NetListen` unchanged: out of scope rather than
-        // handled. `bind` and `listen` not blocking is what makes `Ty::Int` the
+        // lookup with no future to park on. `connect` looks its names up on a
+        // thread of the runtime's since 6.5a, but `NetListen` cannot wait for
+        // one (`nova_rt_net_listen`'s doc comment in
+        // `crates/nova-runtime/src/net.rs`): out of scope rather than handled.
+        // `bind` and `listen` not blocking is what makes `Ty::Int` the
         // right return for it; resolving a name it was handed is a separate
         // path that can still block this thread.
         //
@@ -9265,6 +9267,7 @@ pub(crate) fn builtin_signature(builtin: Builtin) -> (Vec<Ty>, Ty) {
         Builtin::NetListen => (vec![Ty::String], Ty::Int),
         Builtin::NetLocalPort => (vec![Ty::Int], Ty::Int),
         Builtin::NetAccept => (vec![Ty::Int], Ty::Future(Box::new(Ty::Int))),
+        Builtin::NetConnectTimeout => (vec![Ty::String, Ty::Int], Ty::Future(Box::new(Ty::Int))),
         Builtin::BytesLen => (vec![Ty::Bytes], Ty::Int),
         Builtin::BytesFromString => (vec![Ty::String], Ty::Bytes),
         Builtin::BytesIsUtf8 => (vec![Ty::Bytes], Ty::Bool),
diff --git a/selfhost/src/builtins.nova b/selfhost/src/builtins.nova
index 1c7bdb74..a13bb14d 100644
--- a/selfhost/src/builtins.nova
+++ b/selfhost/src/builtins.nova
@@ -7,7 +7,7 @@
 // §3.3, ADR 0053).
 //
 // - A builtin is its index in `BUILTIN_VARIANTS`, the `builtins!` macro's
-//   declaration order, which is `Builtin::ALL`'s: S0's 118-variant enum is
+//   declaration order, which is `Builtin::ALL`'s: S0's 119-variant enum is
 //   a table of Rust variant names, which the resolution dump prints, and
 //   one of the names a program writes (`Builtin::name`). `GLOBAL`,
 //   `STD_ONLY` and `WASM_ONLY` list variant names, as the Rust lists
@@ -85,6 +85,7 @@ pub const BUILTIN_VARIANTS: [String] = [
     "NetListen",
     "NetLocalPort",
     "NetAccept",
+    "NetConnectTimeout",
     "BytesLen",
     "BytesFromString",
     "BytesIsUtf8",
@@ -207,6 +208,7 @@ pub const BUILTIN_NAMES: [String] = [
     "net_listen",
     "net_local_port",
     "net_accept",
+    "net_connect_timeout",
     "bytes_len",
     "bytes_from_string_intrinsic",
     "bytes_is_utf8",
@@ -365,6 +367,9 @@ pub const STD_ONLY: [String] = [
     "RouterStatePresent",
     "RouterStateLoad",
     "RouterStateStore",
+    // Appended, as S0's list is: the differential's numbered harvest
+    // cases follow its order.
+    "NetConnectTimeout",
 ]
 
 /// The builtins only std's modules see on the WASM target (`Builtin::WASM_ONLY`).
diff --git a/selfhost/src/lower_call.nova b/selfhost/src/lower_call.nova
index 1da2e66e..9f01bfe8 100644
--- a/selfhost/src/lower_call.nova
+++ b/selfhost/src/lower_call.nova
@@ -103,6 +103,7 @@ pub const BUILTIN_LOWERING: [String] = [
     "NetListen",
     "NetLocalPort",
     "NetAccept",
+    "NetConnectTimeout",
     "BytesLen",
     "BytesFromString",
     "BytesIsUtf8",
diff --git a/selfhost/src/mir.nova b/selfhost/src/mir.nova
index 64e859dd..90379a82 100644
--- a/selfhost/src/mir.nova
+++ b/selfhost/src/mir.nova
@@ -145,6 +145,7 @@ pub const RT_FUNC_VARIANTS: [String] = [
     "NetListen",
     "NetLocalPort",
     "NetAccept",
+    "NetConnectTimeout",
     "BytesLen",
     "BytesFromString",
     "BytesIsUtf8",
@@ -265,6 +266,7 @@ pub const RT_FUNC_SIGNATURES: [(String, String)] = [
     ("nova_rt_net_listen", "(Ptr) -> I64"),
     ("nova_rt_net_local_port", "(I64) -> I64"),
     ("nova_rt_net_accept_future", "(I64) -> Ptr"),
+    ("nova_rt_net_connect_timeout_future", "(Ptr, I64) -> Ptr"),
     ("nova_rt_bytes_len", "(Ptr) -> I64"),
     ("nova_rt_bytes_from_string", "(Ptr) -> Ptr"),
     ("nova_rt_bytes_is_utf8", "(Ptr) -> I8"),
diff --git a/selfhost/src/typeck_call.nova b/selfhost/src/typeck_call.nova
index 64c9cc68..43942cd6 100644
--- a/selfhost/src/typeck_call.nova
+++ b/selfhost/src/typeck_call.nova
@@ -762,6 +762,7 @@ pub fn builtin_signature(builtin: Int) -> (Vec<Ty>, Ty) {
         "NetListen" => (Vec::from_array([TyString]), TyInt)
         "NetLocalPort" => (Vec::from_array([TyInt]), TyInt)
         "NetAccept" => (Vec::from_array([TyInt]), TyFuture(TyInt))
+        "NetConnectTimeout" => (Vec::from_array([TyString, TyInt]), TyFuture(TyInt))
         "BytesLen" => (Vec::from_array([TyBytes]), TyInt)
         "BytesFromString" => (Vec::from_array([TyString]), TyBytes)
         "BytesIsUtf8" => (Vec::from_array([TyBytes]), TyBool)
diff --git a/std/net/lib.nova b/std/net/lib.nova
index 1414a907..5846ffc6 100644
--- a/std/net/lib.nova
+++ b/std/net/lib.nova
@@ -9,9 +9,11 @@
 //!
 //! The operations that wait suspend only the calling task: `connect`,
 //! `accept`, and a stream's `read`, `write` and `read_timeout` park the task
-//! until the socket is ready, and other tasks run meanwhile. A host name,
-//! where a numeric address could be given, is looked up first, and the lookup
-//! blocks every task until it finishes.
+//! until the socket is ready, and other tasks run meanwhile. A host name is
+//! looked up on a thread of the runtime's while other tasks run, and each
+//! address it gives is tried in turn; the error is the last address's, or one
+//! of kind `NotFound` if the name cannot be looked up. `bind` is the
+//! exception: it looks a host name up before it returns, blocking every task.
 //!
 //! A connection over the loopback address: a listener on a port the system
 //! picks, a client that connects to it, and a message read to its end:
@@ -96,16 +98,19 @@ pub record TcpStream { fd: Int }
 
 // Connect to `addr` ("host:port"), suspending the calling task until the
 // connection settles (or fails) rather than blocking every other task on
-// this thread for the round trip.
+// this thread for the round trip -- or for a host name's lookup, which the
+// runtime runs on a thread of its own (`crates/nova-runtime/src/resolve.rs`).
 /// Opens a TCP connection to `addr`, a `"host:port"` string such as
 /// `"127.0.0.1:8080"`.
 ///
 /// An `async fn`: it suspends the calling task until the connection is made
-/// or fails, and other tasks run meanwhile. A host name is looked up first,
-/// blocking every task, and only the first address found is tried. Returns an
-/// `IoError` of kind `ConnectionRefused` if nothing is listening at `addr`,
-/// and `Other` if `addr` is not a valid address. Abandoning a `connect` under
-/// `std/time`'s `timeout` leaves its socket open until the program exits.
+/// or fails, and other tasks run meanwhile. A host name is looked up on a
+/// thread of the runtime's while other tasks run, and each address it gives is
+/// tried in turn; the error is the last address's, or one of kind `NotFound`
+/// if the name cannot be looked up. Returns an `IoError` of kind
+/// `ConnectionRefused` if nothing is listening at `addr`, and `Other` if
+/// `addr` is not a valid address. Abandoning a `connect` under `std/time`'s
+/// `timeout` leaves its socket open until the program exits.
 pub async fn connect(addr: String) -> Result<TcpStream, IoError> {
     let status = net_connect(addr).await
     if status == 0 { return Ok(TcpStream { fd: decode_count(fs_take_bytes()) }) }
@@ -231,12 +236,11 @@ pub record TcpListener { fd: Int }
 // by the runtime through Rust's `ToSocketAddrs`, which is a blocking DNS
 // lookup with no future to park on -- so passing one blocks this whole
 // executor thread, every sibling task included, for as long as resolution
-// takes. `connect` above carries the identical caveat for the identical
-// reason (`resolve_addr` in `crates/nova-runtime/src/net.rs`); neither
-// function makes name resolution asynchronous, and this module does not
-// pretend otherwise. Pass a numeric address on any path where that matters.
-// The two also resolve by *different* policies for a name yielding several
-// addresses -- see `nova_rt_net_listen`'s own doc comment.
+// takes. `connect` above no longer does: the runtime looks its name up on a
+// thread of its own. `bind` cannot wait for one, not being `async`, and making
+// it `async` would break every caller; binding to a name is rare. Pass a
+// numeric address on any path where that matters. Both try every address a
+// name yields -- see `nova_rt_net_listen`'s own doc comment.
 //
 // An address already in use arrives as `IoError { kind: Other }`, not a
 // distinct kind: `IoErrorKind` has eight variants and `AddrInUse` is not
````

- [ ] **Step 4: Run.** The build, `S` in three runs (prefix `s2`) and `SH
  > "$P/exec65/sh-2.txt" 2>&1` with its build, with this step's labels.
  Expected: each build `Finished`; `1340 1 8` (112 s), `2 0 0` (2 s),
  `1592 0 1` (209 s): `2934 1 9 117`, the IPv6 test the one failure (ten
  more library tests, `net::tests::` seven and `resolve::tests::` three);
  `SH` 73 passed, 3 ignored, in about 154 s (153.75 s); the replay read
  9,004 MiB before the third run, ran it without `dedup.py` (its rule
  then was 9,000), and read 6,520 right after, its lowest reading; under
  this plan's 9,050, `dedup.py` runs first. Then `cleantmp`. `std/net`'s
  new doc lines (the code block) are words: no test reads them, and no
  mutant shows them (decision 26).
- [ ] **Step 5: The checks,** as in Task 1, Step 5, with this step's
  labels. Expected: as there.
- [ ] **Step 6: Commit.** `git add -A`; `git status --short` lists 2 `A`
  and 15 `M`; `git commit -F "$P/exec65/msg-65-t2.txt"`. `git diff --stat
  92b7fde4 HEAD -- . ':(exclude)docs/superpowers'` prints nothing.

### Task 3: http_parse_response, in S0's and N's tables

**Files:** create the harvested case
`crates/nova-cli/tests/selfhost/cases/check/check__no_std_only_builtin_is_callable_from_user_code_102.nova`;
modify `crates/nova-runtime/src/http.rs` (`nova_rt_http_parse_response`,
`RESPONSE_MAX_HEAD_BYTES`, the shared `error_status` and
`headers_within`, seven unit tests, `no_http_intrinsic_can_panic` scanning
both), `lib.rs`, S0's places (`nova-resolver`: `STD_ONLY`'s 102nd,
appended; `nova-typeck`; `nova-mir`'s `RtFunc::HttpParseResponse`, `(Ptr)
-> Ptr`), N's four files and the pinned count, 112 to 113,
`selfhost.rs` (the second `LL_UNREACHABLE` entry) and the reserved-word
case.

- [ ] **Step 1: The message.**

```sh
cat > "$P/exec65/msg-65-t3.txt" <<'EOF'
runtime: http_parse_response, in S0's and N's tables

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

- [ ] **Step 2: The tests, and their failure.** `patch_block t3-tests`
  (the block below), then the commands of Task 2, Step 2, with this
  step's labels and the logs `t3-fail.txt` and `sh-3t.txt`. Expected: the
  build `Finished`; `exit 101`, the runtime's library tests not
  compiling, exactly these lines among the output:

  ```
        1 error: could not compile `nova-runtime` (lib test) due to 4 previous errors
        1 error[E0425]: cannot find function `nova_rt_http_parse_response` in this scope
        3 error[E0425]: cannot find value `RESPONSE_MAX_HEAD_BYTES` in this scope
  ```

  and, if cargo reached it, `nova-typeck`'s library tests' one error,
  `error[E0599]: no variant, associated function, or constant named
  `HttpParseResponse` found for enum `nova_resolver::Builtin` ...` (the
  replay saw it); then `SH`'s two `test result:` lines, as Task 2's, N's
  own `test result: FAILED. 123 passed; 1 failed; 0 trapped; 124 total`
  first and `71 passed; 2 failed; 3 ignored` after it; the same three
  FAILED lines as Task 2's; and `LL_UNREACHABLE names
  ["call @nova_rt_http_parse_response"], which is no form` and `assertion
  failed: 112 runtime functions`. The seven tests' own red is a mutant's
  (decision 26): the wall's M12's and M32's; the partial head's M29's;
  the heads without a reason, of HTTP/1.0 or with LF line ends M30's (its
  HTTP/1.0 head); each malformed head's and the 101 headers' M31's; the
  two headers' table and the value over `0x7F` M32's. The harvested case
  `_102` and the reserved-word case's `http_parse_response` line pass,
  both compilers refusing `_102`'s call (E0001) and taking the line's
  function as the program's own alike: `sh-3t.txt` holds `test
  the_hir_dumps_agree_on_std_the_corpus_and_the_cases ... ok` and `test
  the_resolution_dumps_agree_on_std_the_corpus_and_the_cases ... ok` (the
  replay's `$P/plan65/replay/t3t-sh.txt`, lines 69 and 81); no mutant
  shows either's own red (decision 26).

<!-- patch t3-tests -->
````diff
diff --git a/crates/nova-cli/tests/selfhost.rs b/crates/nova-cli/tests/selfhost.rs
index 62305b70..17655046 100644
--- a/crates/nova-cli/tests/selfhost.rs
+++ b/crates/nova-cli/tests/selfhost.rs
@@ -6196,7 +6196,7 @@ const LL_ERRORS: [(&str, &str); 4] = [
 
 /// The forms of [`ll_forms`] the compared `.ll` may lack, each with its
 /// reason (5.5a, spec §2 items 5 and 7, §5.3, §6.3).
-const LL_UNREACHABLE: [(&str, &str); 8] = [
+const LL_UNREACHABLE: [(&str, &str); 9] = [
     (
         "call @nova_rt_test_selector",
         "TestSelector: only test mode's synthesized `main` calls it, and test mode's code \
@@ -6233,6 +6233,12 @@ const LL_UNREACHABLE: [(&str, &str); 8] = [
          program's call is E0001; this entry goes when the client's goldens reach it, which the \
          `reached` check below enforces",
     ),
+    (
+        "call @nova_rt_http_parse_response",
+        "HttpParseResponse: no std function calls it until the HTTP client's head parse, and a \
+         program's call is E0001; this entry goes when the client's goldens reach it, which the \
+         `reached` check below enforces",
+    ),
 ];
 
 /// Every form the emitter handles (5.5a, spec §6.3), as
diff --git a/crates/nova-cli/tests/selfhost/cases/check/check__no_std_only_builtin_is_callable_from_user_code_102.nova b/crates/nova-cli/tests/selfhost/cases/check/check__no_std_only_builtin_is_callable_from_user_code_102.nova
new file mode 100644
index 00000000..1b0d50f3
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/check/check__no_std_only_builtin_is_callable_from_user_code_102.nova
@@ -0,0 +1 @@
+fn main() { http_parse_response() }
\ No newline at end of file
diff --git a/crates/nova-cli/tests/selfhost/cases/resolve/resolver__no_std_only_builtin_is_a_reserved_word.nova b/crates/nova-cli/tests/selfhost/cases/resolve/resolver__no_std_only_builtin_is_a_reserved_word.nova
index 3aa6b0a5..8ad9aa35 100644
--- a/crates/nova-cli/tests/selfhost/cases/resolve/resolver__no_std_only_builtin_is_a_reserved_word.nova
+++ b/crates/nova-cli/tests/selfhost/cases/resolve/resolver__no_std_only_builtin_is_a_reserved_word.nova
@@ -100,3 +100,4 @@ fn router_state_present(a: Int, b: Int) -> Int { a + b }
 fn router_state_load(a: Int, b: Int) -> Int { a + b }
 fn router_state_store(a: Int, b: Int) -> Int { a + b }
 fn net_connect_timeout(a: Int, b: Int) -> Int { a + b }
+fn http_parse_response(a: Int, b: Int) -> Int { a + b }
diff --git a/crates/nova-runtime/src/http.rs b/crates/nova-runtime/src/http.rs
index 272dd063..497038a3 100644
--- a/crates/nova-runtime/src/http.rs
+++ b/crates/nova-runtime/src/http.rs
@@ -354,6 +354,172 @@ mod tests {
         assert_eq!(t[5], 0);
     }
 
+    fn parse_response(src: &[u8]) -> Vec<i64> {
+        let b = crate::gc_bytes_for_test(src);
+        // SAFETY: `b` is a live `NovaStr` for the duration of this call.
+        read_block(unsafe { nova_rt_http_parse_response(b) })
+    }
+
+    /// A response head padded with one header's value to exactly `len`
+    /// bytes: `HTTP/1.1 200 OK`, `X: aaa...`, and the blank line.
+    fn response_head_of_length(len: usize) -> Vec<u8> {
+        let mut src = b"HTTP/1.1 200 OK\r\nX: ".to_vec();
+        src.resize(len - 4, b'a');
+        src.extend_from_slice(b"\r\n\r\n");
+        src
+    }
+
+    /// The response's table, pinned field by field (spec 6.5a §3.3.3): the
+    /// status, the code, the header count, four offsets per header, and the
+    /// body's start, every offset a byte count from the buffer's start.
+    #[test]
+    fn parses_a_response_with_two_headers() {
+        let src = b"HTTP/1.1 200 OK\r\nContent-Length: 4\r\nX-K: v\r\n\r\nbody";
+        let t = parse_response(src);
+        assert_eq!(t.len(), 4 + 4 * 2, "4 fixed words plus four per header");
+        assert_eq!(t[0], 0, "status: complete");
+        assert_eq!(t[1], 200, "the status code");
+        assert_eq!(t[2], 2, "header count");
+        assert_eq!((t[3], t[4]), (17, 14), "name `Content-Length`");
+        assert_eq!((t[5], t[6]), (33, 1), "value `4`");
+        assert_eq!((t[7], t[8]), (36, 3), "name `X-K`");
+        assert_eq!((t[9], t[10]), (41, 1), "value `v`");
+        assert_eq!(t[11], 46, "body_start, just past the terminating CRLF CRLF");
+        assert_eq!(
+            &src[t[3] as usize..(t[3] + t[4]) as usize],
+            b"Content-Length"
+        );
+        assert_eq!(&src[t[11] as usize..], b"body");
+    }
+
+    #[test]
+    fn a_partial_response_head_is_status_one_and_carries_nothing_else() {
+        let t = parse_response(b"HTTP/1.1 200 OK\r\nContent-Le");
+        assert_eq!(t, vec![1], "status 1 alone: the caller must read more");
+        assert_eq!(parse_response(b""), vec![1], "an empty buffer is partial");
+        assert_eq!(
+            parse_response(b"HTTP/1.1 20"),
+            vec![1],
+            "a partial status line"
+        );
+    }
+
+    /// Neither the reason phrase nor the minor version is carried, and the
+    /// forms `httparse` accepts are accepted: no reason, an HTTP/1.0 head,
+    /// bare LF line ends, a reason with bytes over `0x7F`.
+    #[test]
+    fn a_response_head_without_a_reason_or_with_lf_line_ends_parses() {
+        for src in [
+            &b"HTTP/1.1 204\r\n\r\n"[..],
+            b"HTTP/1.0 204 No Content\r\n\r\n",
+            b"HTTP/1.1 204 No Content\n\n",
+            b"HTTP/1.1 204 caf\xc3\xa9\r\n\r\n",
+        ] {
+            let t = parse_response(src);
+            assert_eq!(t, vec![0, 204, 0, src.len() as i64], "{src:?}");
+        }
+    }
+
+    /// The wall is 65,536 bytes, inclusive (spec 6.5a §3.3.3, H8): a whole
+    /// head of exactly that length parses, one byte more is error 1 before
+    /// any parsing. The request's 8 KiB wall would refuse the first.
+    #[test]
+    fn a_response_head_at_its_byte_ceiling_parses_and_one_byte_over_is_rejected() {
+        assert_eq!(RESPONSE_MAX_HEAD_BYTES, 65_536);
+        let src = response_head_of_length(RESPONSE_MAX_HEAD_BYTES);
+        let t = parse_response(&src);
+        assert_eq!((t[0], t[1], t[2]), (0, 200, 1), "a whole head at the wall");
+        assert_eq!(t[6], 65_512, "the padding header's value");
+        assert_eq!(t[7], 65_536, "body_start is the end of the head");
+        let over = response_head_of_length(RESPONSE_MAX_HEAD_BYTES + 1);
+        assert_eq!(parse_response(&over), vec![-ERR_HEAD_TOO_LARGE]);
+    }
+
+    #[test]
+    fn more_response_headers_than_the_ceiling_is_error_two_and_the_ceiling_parses() {
+        for (count, expected) in [
+            (MAX_HEADER_COUNT, None),
+            (MAX_HEADER_COUNT + 1, Some(-ERR_TOO_MANY_HEADERS)),
+        ] {
+            let mut src = b"HTTP/1.1 200 OK\r\n".to_vec();
+            for i in 0..count {
+                src.extend_from_slice(b"H");
+                src.extend_from_slice(i.to_string().as_bytes());
+                src.extend_from_slice(b": v\r\n");
+            }
+            src.extend_from_slice(b"\r\n");
+            let t = parse_response(&src);
+            match expected {
+                Some(status) => assert_eq!(t, vec![status], "{count} headers"),
+                None => {
+                    assert_eq!((t[0], t[2]), (0, count as i64), "{count} headers");
+                    assert_eq!(t.len(), 4 + 4 * count);
+                }
+            }
+        }
+    }
+
+    /// Each error a response can reach, by `httparse`'s error, in the
+    /// request's numbering (spec 6.5a §3.3.3). 6, a head without its version
+    /// or code, and 7, an offset outside the buffer, cannot be reached: a
+    /// complete parse has both fields, and every slice `httparse` returns is
+    /// inside the buffer it was given.
+    #[test]
+    fn each_malformed_response_head_is_its_errors_status_of_length_one() {
+        for (src, status, what) in [
+            (
+                &b"HTTP/1.1 2x0 OK\r\n\r\n"[..],
+                ERR_BAD_REQUEST_LINE,
+                "a code that is not three digits (Status)",
+            ),
+            (
+                b"HTTP/2.0 200 OK\r\n\r\n",
+                ERR_BAD_REQUEST_LINE,
+                "a version that is not HTTP/1.x (Version)",
+            ),
+            (
+                b"HTTP/1.1 200 OK\rX\r\n\r\n",
+                ERR_BAD_REQUEST_LINE,
+                "a CR alone after the reason (Status)",
+            ),
+            (
+                b"HTTP/1.1 200 OK\x01\r\n\r\n",
+                ERR_BAD_REQUEST_LINE,
+                "a control byte in the reason (Status)",
+            ),
+            (
+                b"HTTP/1.1 200 OK\r\nBad Name: v\r\n\r\n",
+                ERR_BAD_HEADER,
+                "a space in a header name",
+            ),
+            (
+                b"HTTP/1.1 200 OK\r\nX: a\x01b\r\n\r\n",
+                ERR_BAD_HEADER,
+                "a control byte in a value",
+            ),
+            (
+                b"HTTP/1.1 200 OK\r\nX: v\r\n\rX",
+                ERR_BAD_NEWLINE,
+                "a CR alone where the head ends",
+            ),
+        ] {
+            assert_eq!(parse_response(src), vec![-status], "{what}");
+        }
+    }
+
+    /// A header value's bytes over `0x7F` are carried as they are, offsets
+    /// and all, whether or not they are UTF-8: the client decides what a
+    /// value that is not UTF-8 is (`InvalidUtf8`), not this parser.
+    #[test]
+    fn a_response_header_value_with_bytes_over_0x7f_is_carried_as_it_is() {
+        let src = b"HTTP/1.1 200 OK\r\nA: caf\xc3\xa9\r\nB: \xff\xfe\r\n\r\n";
+        let t = parse_response(src);
+        assert_eq!((t[0], t[2]), (0, 2));
+        assert_eq!(&src[t[5] as usize..(t[5] + t[6]) as usize], b"caf\xc3\xa9");
+        assert_eq!(&src[t[9] as usize..(t[9] + t[10]) as usize], b"\xff\xfe");
+        assert_eq!(t[11], src.len() as i64);
+    }
+
     /// This module's own panic-freedom claim, pinned the same mechanical way
     /// `net.rs`'s `no_net_intrinsic_can_panic` and this crate's sibling guards
     /// pin theirs: nothing in this file's production code may panic, since the
@@ -368,6 +534,15 @@ mod tests {
     fn no_http_intrinsic_can_panic() {
         let source = include_str!("http.rs");
         let production = source.split("mod tests {").next().unwrap_or(source);
+        for intrinsic in [
+            "fn nova_rt_http_parse_request(",
+            "fn nova_rt_http_parse_response(",
+        ] {
+            assert!(
+                production.contains(intrinsic),
+                "`{intrinsic}` must be in the production code this guard scans"
+            );
+        }
         for needle in [
             ".borrow_mut()",
             ".borrow()",
diff --git a/crates/nova-typeck/src/check.rs b/crates/nova-typeck/src/check.rs
index 4e031853..0c9a4871 100644
--- a/crates/nova-typeck/src/check.rs
+++ b/crates/nova-typeck/src/check.rs
@@ -17676,6 +17676,11 @@ mod tests {
                     (vec![Ty::Bytes], Ty::Array(Box::new(Ty::Int))),
                     "`http_parse_request(buf)` in `std/http`'s `parse_offsets`",
                 ),
+                Builtin::HttpParseResponse => (
+                    (vec![Ty::Bytes], Ty::Array(Box::new(Ty::Int))),
+                    "`http_parse_response(window)`, the HTTP client's head parse in \
+                     `std/http` (6.5a); no std code calls it before the client lands",
+                ),
                 Builtin::CryptoHash => (
                     (vec![Ty::Int, Ty::Bytes, Ty::Bytes, Ty::Bytes], Ty::Int),
                     "`crypto_hash(op, key, data, tag)` in `std/crypto`",
diff --git a/selfhost/src/mir_tests.nova b/selfhost/src/mir_tests.nova
index 6b39ed2e..72cca872 100644
--- a/selfhost/src/mir_tests.nova
+++ b/selfhost/src/mir_tests.nova
@@ -60,7 +60,7 @@ fn mangle_ty_gives_each_type_its_code() {
 
 @test
 fn the_lowerings_runtime_functions_are_named_as_s0_names_them() {
-    assert(RT_FUNC_VARIANTS.len() == 112, "${RT_FUNC_VARIANTS.len()} runtime functions")
+    assert(RT_FUNC_VARIANTS.len() == 113, "${RT_FUNC_VARIANTS.len()} runtime functions")
     let named = [
         (RT_STR_CONCAT, "StrConcat"),
         (RT_STR_CONCAT_N, "StrConcatN"),
````

- [ ] **Step 3: The code.** `patch_block t3-code` (the block below).

<!-- patch t3-code -->
````diff
diff --git a/crates/nova-mir/src/lib.rs b/crates/nova-mir/src/lib.rs
index 408aecb3..e0abe248 100644
--- a/crates/nova-mir/src/lib.rs
+++ b/crates/nova-mir/src/lib.rs
@@ -506,6 +506,10 @@ rt_funcs! {
     /// `(bytes) -> ptr` — a Nova `[Int]` offset table for an HTTP/1.1 request
     /// head. Element 0 is a status; a non-zero status yields a length-1 array.
     HttpParseRequest,
+    /// `(bytes) -> ptr` — a Nova `[Int]` offset table for an HTTP/1.x
+    /// response head, `HttpParseRequest`'s twin: element 0 a status, a
+    /// non-zero status a length-1 array.
+    HttpParseResponse,
     /// `(i64, ptr, ptr, ptr) -> i64` — `std/crypto`'s hash/HMAC intrinsic.
     /// Status word, not the digest: `0` on success for the digest
     /// operations, with the digest waiting in `FsTakeBytes`; `1` for a
@@ -685,6 +689,7 @@ impl RtFunc {
             RtFunc::BytesEq => "nova_rt_bytes_eq",
             RtFunc::IntHashSeed => "nova_rt_int_hash_seed",
             RtFunc::HttpParseRequest => "nova_rt_http_parse_request",
+            RtFunc::HttpParseResponse => "nova_rt_http_parse_response",
             RtFunc::CryptoHash => "nova_rt_crypto_hash",
             RtFunc::CryptoRandomBytes => "nova_rt_crypto_random_bytes",
             RtFunc::CryptoRandomInt => "nova_rt_crypto_random_int",
@@ -889,6 +894,7 @@ impl RtFunc {
             RtFunc::BytesEq => (vec![MirTy::Ptr, MirTy::Ptr], MirTy::I8),
             RtFunc::IntHashSeed => (vec![], MirTy::I64),
             RtFunc::HttpParseRequest => (vec![MirTy::Ptr], MirTy::Ptr),
+            RtFunc::HttpParseResponse => (vec![MirTy::Ptr], MirTy::Ptr),
             RtFunc::CryptoHash => (
                 vec![MirTy::I64, MirTy::Ptr, MirTy::Ptr, MirTy::Ptr],
                 MirTy::I64,
@@ -1082,6 +1088,7 @@ impl RtFunc {
             | RtFunc::NetAccept
             | RtFunc::NetConnectTimeout
             | RtFunc::HttpParseRequest
+            | RtFunc::HttpParseResponse
             | RtFunc::CryptoHash
             | RtFunc::CryptoRandomBytes
             | RtFunc::CryptoRandomInt
diff --git a/crates/nova-mir/src/lower.rs b/crates/nova-mir/src/lower.rs
index f149da16..00d67921 100644
--- a/crates/nova-mir/src/lower.rs
+++ b/crates/nova-mir/src/lower.rs
@@ -785,6 +785,7 @@ impl<'a> Lowerer<'a> {
                     Builtin::BytesEq => Lowering::Runtime(RtFunc::BytesEq),
                     Builtin::IntHashSeed => Lowering::Runtime(RtFunc::IntHashSeed),
                     Builtin::HttpParseRequest => Lowering::Runtime(RtFunc::HttpParseRequest),
+                    Builtin::HttpParseResponse => Lowering::Runtime(RtFunc::HttpParseResponse),
                     Builtin::CryptoHash => Lowering::Runtime(RtFunc::CryptoHash),
                     Builtin::CryptoRandomBytes => Lowering::Runtime(RtFunc::CryptoRandomBytes),
                     Builtin::CryptoRandomInt => Lowering::Runtime(RtFunc::CryptoRandomInt),
diff --git a/crates/nova-resolver/src/lib.rs b/crates/nova-resolver/src/lib.rs
index 7e0b7ae7..7a091c8e 100644
--- a/crates/nova-resolver/src/lib.rs
+++ b/crates/nova-resolver/src/lib.rs
@@ -858,6 +858,18 @@ builtins! {
     /// `crates/nova-runtime/src/http.rs`, which is the half that writes it.
     /// Std-only.
     HttpParseRequest,
+    /// `http_parse_response(buf: Bytes) -> [Int]` — an HTTP/1.x response
+    /// head parsed into a flat table of byte offsets into `buf`, for
+    /// `std/http`'s client: [`Builtin::HttpParseRequest`]'s twin (spec
+    /// `docs/superpowers/specs/2026-12-08-phase-6-5a-the-http-client-and-handlers-that-await-design.md`
+    /// §3.3.3), with the same properties -- nothing copied, nothing kept,
+    /// length 1 on any status but 0 -- a wall of 65,536 bytes, and its own
+    /// table: the status, the code, the header count, four offsets a header
+    /// and the body's start. Neither the reason phrase nor the version is
+    /// carried. The full encoding lives on `nova_rt_http_parse_response` in
+    /// `crates/nova-runtime/src/http.rs`. Native only, and with no caller in
+    /// `std` until the client's. Std-only.
+    HttpParseResponse,
     /// `crypto_hash(op: Int, key: Bytes, data: Bytes, tag: Bytes) -> Int` —
     /// `std/crypto`'s hash/HMAC intrinsic: SHA-256, SHA-512, HMAC-SHA-256, or
     /// HMAC-SHA-256's constant-time tag check, selected by `op` (the `OP_*`
@@ -1194,6 +1206,7 @@ impl Builtin {
             Builtin::BytesEq => "bytes_eq",
             Builtin::IntHashSeed => "int_hash_seed",
             Builtin::HttpParseRequest => "http_parse_request",
+            Builtin::HttpParseResponse => "http_parse_response",
             Builtin::CryptoHash => "crypto_hash",
             Builtin::CryptoRandomBytes => "crypto_random_bytes",
             Builtin::CryptoRandomInt => "crypto_random_int",
@@ -1260,7 +1273,7 @@ impl Builtin {
     /// consecutive review rounds (see the Phase 2.2b whole-branch review),
     /// because the roster is duplicated information that only this array
     /// needs to stay exact.
-    pub const STD_ONLY: [Builtin; 101] = [
+    pub const STD_ONLY: [Builtin; 102] = [
         Builtin::StrCmp,
         Builtin::StrHash,
         Builtin::CharToInt,
@@ -1365,6 +1378,7 @@ impl Builtin {
         // differential's numbered `no_std_only_builtin_is_callable_from_user_code`
         // cases and its reserved-word case follow this array's order.
         Builtin::NetConnectTimeout,
+        Builtin::HttpParseResponse,
     ];
 
     /// Builtins seeded into an std module's scope only when the target is
diff --git a/crates/nova-runtime/src/http.rs b/crates/nova-runtime/src/http.rs
index 497038a3..449c7a9a 100644
--- a/crates/nova-runtime/src/http.rs
+++ b/crates/nova-runtime/src/http.rs
@@ -1,6 +1,7 @@
-//! HTTP/1.1 request-head parsing for `std/http`.
+//! HTTP/1.1 head parsing for `std/http`: a request's, for the server, and a
+//! response's, for the client.
 //!
-//! # One intrinsic, and what it hands back
+//! # Two intrinsics, and what they hand back
 //!
 //! [`nova_rt_http_parse_request`] parses a request head out of a caller-owned
 //! buffer and returns a flat table of **byte offsets into that same buffer**.
@@ -9,19 +10,22 @@
 //! to leak under load. The design spec
 //! (`docs/superpowers/specs/2026-09-01-std-http-request-parsing-design.md`,
 //! section 4) records the handle-table alternative that was rejected and why.
+//! [`nova_rt_http_parse_response`] is its twin for a response head (spec
+//! `docs/superpowers/specs/2026-12-08-phase-6-5a-the-http-client-and-handlers-that-await-design.md`
+//! §3.3.3), with the same properties, its own wall and its own table.
 //!
-//! The encoding is a wire contract with `std/http/lib.nova`, and a
+//! Each encoding is a wire contract with `std/http/lib.nova`, and a
 //! disagreement about field order yields plausible garbage rather than an
-//! error. It is stated in [`nova_rt_http_parse_request`]'s own doc comment and
-//! pinned from both sides: from Rust by this module's
-//! `parses_a_request_with_two_headers`, and from Nova by
-//! `tests/runtime/http_offsets.nova`.
+//! error. Each is stated in its intrinsic's own doc comment and pinned from
+//! Rust by this module's `parses_a_request_with_two_headers` and
+//! `parses_a_response_with_two_headers`; from Nova, the request's by
+//! `tests/runtime/http_offsets.nova`, the response's by the client's goldens.
 //!
 //! # Panic-freedom
 //!
-//! This intrinsic is reachable from a compiled Nova frame, which has no
+//! These intrinsics are reachable from a compiled Nova frame, which has no
 //! landing pad to unwind through, so nothing in this file's production code
-//! may panic. It is a plain `extern "C"` rather than `extern "C-unwind"`,
+//! may panic. Each is a plain `extern "C"` rather than `extern "C-unwind"`,
 //! following `nova_rt_int_hash_seed`: `crate::task::PollFn`'s doc reserves the
 //! `"C-unwind"` permission for this runtime's Rust-side entry points rather
 //! than for compiled Nova frames. So a panic here would escalate to an abort,
@@ -40,18 +44,26 @@ use crate::NovaStr;
 /// loosen this one.
 pub(crate) const MAX_HEAD_BYTES: usize = 8 * 1024;
 
-/// Largest number of headers this parser accepts in one request head.
+/// Largest number of headers this parser accepts in one request head, and in
+/// one response head.
 ///
 /// A hard ceiling, for the same reason [`MAX_HEAD_BYTES`] is. It also bounds
-/// the offset table this function returns and the `Map` the Nova side builds
+/// the offset table each intrinsic returns and the `Map` the Nova side builds
 /// from it.
 pub(crate) const MAX_HEADER_COUNT: usize = 100;
 
+/// Largest response head the response parser accepts, in bytes, inclusive:
+/// 64 KiB (spec 6.5a §3.3.3, H8). A hard ceiling, as [`MAX_HEAD_BYTES`] is
+/// for a request; the client passes at most this many bytes of what it has
+/// read, so body bytes read with the head do not count against it.
+pub(crate) const RESPONSE_MAX_HEAD_BYTES: usize = 64 * 1024;
+
 // Error kinds. The status word is the **negation** of one of these, so the set
 // can grow without changing the table's shape. `std/http`'s `http_error_kind_of`
 // is the other half of this numbering, and the two are independent copies —
 // the shape that has already produced a miscompile in this project — so
-// `tests/runtime/http_malformed.nova` pins them together per kind.
+// `tests/runtime/http_malformed.nova` pins them together per kind. The
+// response parser uses the same numbering: 3 is then a malformed status line.
 pub(crate) const ERR_HEAD_TOO_LARGE: i64 = 1;
 pub(crate) const ERR_TOO_MANY_HEADERS: i64 = 2;
 pub(crate) const ERR_BAD_REQUEST_LINE: i64 = 3;
@@ -78,6 +90,19 @@ fn status_only(status: i64) -> *mut u8 {
     block
 }
 
+/// The status word for one of `httparse`'s errors, request or response alike:
+/// the negation of this module's `ERR_*` kind for it.
+fn error_status(e: httparse::Error) -> i64 {
+    match e {
+        httparse::Error::TooManyHeaders => -ERR_TOO_MANY_HEADERS,
+        httparse::Error::NewLine => -ERR_BAD_NEWLINE,
+        httparse::Error::HeaderName | httparse::Error::HeaderValue => -ERR_BAD_HEADER,
+        // `Status`, `Token`, `Version` and anything a later `httparse` adds:
+        // all of them are a malformed request or status line.
+        _ => -ERR_BAD_REQUEST_LINE,
+    }
+}
+
 /// `part`'s byte offset from the start of `base`, or `None` if `part` is not
 /// wholly inside `base`.
 ///
@@ -97,6 +122,13 @@ fn offset_within(base: &[u8], part: &[u8]) -> Option<i64> {
     i64::try_from(part_start - base_start).ok()
 }
 
+/// Whether every header's name and value lie wholly inside `buf`.
+fn headers_within(buf: &[u8], headers: &[httparse::Header<'_>]) -> bool {
+    headers.iter().all(|h| {
+        offset_within(buf, h.name.as_bytes()).is_some() && offset_within(buf, h.value).is_some()
+    })
+}
+
 /// Parse an HTTP/1.1 request head out of `b`, returning a Nova `[Int]` table
 /// of byte offsets into `b`.
 ///
@@ -142,14 +174,7 @@ pub unsafe extern "C" fn nova_rt_http_parse_request(b: *const NovaStr) -> *mut u
     let consumed = match req.parse(buf) {
         Ok(httparse::Status::Complete(n)) => n,
         Ok(httparse::Status::Partial) => return status_only(1),
-        Err(httparse::Error::TooManyHeaders) => return status_only(-ERR_TOO_MANY_HEADERS),
-        Err(httparse::Error::NewLine) => return status_only(-ERR_BAD_NEWLINE),
-        Err(httparse::Error::HeaderName) | Err(httparse::Error::HeaderValue) => {
-            return status_only(-ERR_BAD_HEADER)
-        }
-        // `Status`, `Token`, `Version` and anything a later `httparse` adds:
-        // all of them are a malformed request line.
-        Err(_) => return status_only(-ERR_BAD_REQUEST_LINE),
+        Err(e) => return status_only(error_status(e)),
     };
 
     let (Some(method), Some(path), Some(minor)) = (req.method, req.path, req.version) else {
@@ -173,11 +198,8 @@ pub unsafe extern "C" fn nova_rt_http_parse_request(b: *const NovaStr) -> *mut u
     let Some(path_start) = offset_within(buf, path.as_bytes()) else {
         return status_only(-ERR_SLICE_OUT_OF_BUFFER);
     };
-    for h in headers {
-        if offset_within(buf, h.name.as_bytes()).is_none() || offset_within(buf, h.value).is_none()
-        {
-            return status_only(-ERR_SLICE_OUT_OF_BUFFER);
-        }
+    if !headers_within(buf, headers) {
+        return status_only(-ERR_SLICE_OUT_OF_BUFFER);
     }
 
     let count = 8 + 4 * n;
@@ -221,6 +243,104 @@ pub unsafe extern "C" fn nova_rt_http_parse_request(b: *const NovaStr) -> *mut u
     block
 }
 
+/// Parse an HTTP/1.x response head out of `b`, returning a Nova `[Int]`
+/// table of byte offsets into `b`: [`nova_rt_http_parse_request`]'s twin, over
+/// `httparse::Response`, with the same properties -- `extern "C"`, no panic,
+/// no Rust-side state, nothing copied, the two passes before one allocation.
+///
+/// # The encoding
+///
+/// ```text
+/// [0]  status
+/// [1]  code                             (the three digits, 100 to 999 as sent)
+/// [2]  header_count   = n
+/// [3 .. 3+4n)         four Ints per header, in wire order:
+///                       name_start, name_len, value_start, value_len
+/// [3+4n]              body_start
+/// ```
+///
+/// `status` is `0` for a complete head, `1` for a partial one (read more and
+/// call again), and **negative for an error**: the negation of one of this
+/// module's `ERR_*` kinds, the request's numbering -- 1 a head over
+/// [`RESPONSE_MAX_HEAD_BYTES`], 2 over [`MAX_HEADER_COUNT`] headers, 3 a
+/// malformed status line, 4 a malformed header, 5 a bad line end, 6 a head
+/// without its version or code, 7 an offset outside the buffer. **When
+/// `status` is not `0` the array has length 1**, as the request's is.
+///
+/// Neither the reason phrase nor the minor version is carried: `std/http`'s
+/// `Response` has no field for either, and the client closes the connection
+/// whatever the version. `body_start` is the offset just past the blank line
+/// that ends the head.
+///
+/// # Safety
+/// `b` must point to a live `NovaStr`.
+#[no_mangle]
+pub unsafe extern "C" fn nova_rt_http_parse_response(b: *const NovaStr) -> *mut u8 {
+    // SAFETY: forwarding this function's own contract.
+    let buf = unsafe { crate::bytes::as_bytes(b) };
+
+    if buf.len() > RESPONSE_MAX_HEAD_BYTES {
+        return status_only(-ERR_HEAD_TOO_LARGE);
+    }
+
+    let mut storage = [httparse::EMPTY_HEADER; MAX_HEADER_COUNT];
+    let mut resp = httparse::Response::new(&mut storage);
+    let consumed = match resp.parse(buf) {
+        Ok(httparse::Status::Complete(n)) => n,
+        Ok(httparse::Status::Partial) => return status_only(1),
+        Err(e) => return status_only(error_status(e)),
+    };
+
+    let (Some(_minor), Some(code)) = (resp.version, resp.code) else {
+        return status_only(-ERR_INCOMPLETE_HEAD_FIELDS);
+    };
+
+    let headers = &resp.headers[..];
+    let n = headers.len();
+    if n > MAX_HEADER_COUNT {
+        return status_only(-ERR_TOO_MANY_HEADERS);
+    }
+
+    // Two passes, as the request's: every offset validated before anything
+    // is allocated, then one allocation.
+    if !headers_within(buf, headers) {
+        return status_only(-ERR_SLICE_OUT_OF_BUFFER);
+    }
+
+    let count = 4 + 4 * n;
+    let block = crate::gc::alloc(8 + 8 * count, true);
+    let words = block as *mut i64;
+    // SAFETY: `block` is a fresh allocation of `8 + 8*count` bytes, so words
+    // `0..=count` are in bounds. Every element written below is `< count`,
+    // at word `1 + element`.
+    unsafe {
+        *words = count as i64;
+        *words.add(1) = 0;
+        *words.add(2) = i64::from(code);
+        *words.add(3) = n as i64;
+        for (i, h) in headers.iter().enumerate() {
+            // Element index `3 + 4*i`: the header quadruples begin at element
+            // 3 (`[3 .. 3+4n)`, this function's doc comment).
+            let at = 3 + 4 * i;
+            let (Some(name_start), Some(value_start)) = (
+                offset_within(buf, h.name.as_bytes()),
+                offset_within(buf, h.value),
+            ) else {
+                // Unreachable: pass one checked every header.
+                *words = 1;
+                *words.add(1) = -ERR_SLICE_OUT_OF_BUFFER;
+                return block;
+            };
+            *words.add(1 + at) = name_start;
+            *words.add(2 + at) = h.name.len() as i64;
+            *words.add(3 + at) = value_start;
+            *words.add(4 + at) = h.value.len() as i64;
+        }
+        *words.add(1 + 3 + 4 * n) = consumed as i64;
+    }
+    block
+}
+
 #[cfg(test)]
 mod tests {
     use super::*;
diff --git a/crates/nova-runtime/src/lib.rs b/crates/nova-runtime/src/lib.rs
index 9c959116..bbe05b10 100644
--- a/crates/nova-runtime/src/lib.rs
+++ b/crates/nova-runtime/src/lib.rs
@@ -47,11 +47,12 @@ mod file;
 /// beside them, the same way this crate's other modules build on `task`.
 pub mod fs;
 mod gc;
-/// The request-head parser for `std/http`. Private, like [`file`], [`net`],
-/// [`poll`] and [`time`]: nothing outside this crate names `http::` directly
-/// -- the `nova_rt_http_parse_request` symbol reaches the JIT and linked
-/// binaries through its `#[no_mangle]` C name and through [`symbols`], which
-/// needs only this module's *items* public, not the module path itself.
+/// The request-head and response-head parsers for `std/http`. Private, like
+/// [`file`], [`net`], [`poll`] and [`time`]: nothing outside this crate names
+/// `http::` directly -- the `nova_rt_http_parse_request` and
+/// `nova_rt_http_parse_response` symbols reach the JIT and linked binaries
+/// through their `#[no_mangle]` C names and through [`symbols`], which needs
+/// only this module's *items* public, not the module path itself.
 mod http;
 /// The three standard streams' intrinsics for `std/io`. `pub`, not private,
 /// for the same reason as [`fs`] and [`bytes`]: its own doc comment explains
@@ -1239,6 +1240,10 @@ pub fn symbols() -> Vec<(&'static str, *const u8)> {
             "nova_rt_http_parse_request",
             http::nova_rt_http_parse_request as *const u8,
         ),
+        (
+            "nova_rt_http_parse_response",
+            http::nova_rt_http_parse_response as *const u8,
+        ),
         (
             "nova_rt_crypto_hash",
             crypto::nova_rt_crypto_hash as *const u8,
diff --git a/crates/nova-typeck/src/check.rs b/crates/nova-typeck/src/check.rs
index 0c9a4871..471a6d22 100644
--- a/crates/nova-typeck/src/check.rs
+++ b/crates/nova-typeck/src/check.rs
@@ -4715,6 +4715,7 @@ impl<'a> Checker<'a> {
             | Builtin::BytesEq
             | Builtin::IntHashSeed
             | Builtin::HttpParseRequest
+            | Builtin::HttpParseResponse
             | Builtin::CryptoHash
             | Builtin::CryptoRandomBytes
             | Builtin::CryptoRandomInt
@@ -9280,6 +9281,7 @@ pub(crate) fn builtin_signature(builtin: Builtin) -> (Vec<Ty>, Ty) {
         Builtin::BytesEq => (vec![Ty::Bytes, Ty::Bytes], Ty::Bool),
         Builtin::IntHashSeed => (vec![], Ty::Int),
         Builtin::HttpParseRequest => (vec![Ty::Bytes], Ty::Array(Box::new(Ty::Int))),
+        Builtin::HttpParseResponse => (vec![Ty::Bytes], Ty::Array(Box::new(Ty::Int))),
         Builtin::CryptoHash => (vec![Ty::Int, Ty::Bytes, Ty::Bytes, Ty::Bytes], Ty::Int),
         Builtin::CryptoRandomBytes => (vec![Ty::Int], Ty::Int),
         Builtin::CryptoRandomInt => (vec![Ty::Int, Ty::Int], Ty::Int),
diff --git a/selfhost/src/builtins.nova b/selfhost/src/builtins.nova
index a13bb14d..1c5591d1 100644
--- a/selfhost/src/builtins.nova
+++ b/selfhost/src/builtins.nova
@@ -7,7 +7,7 @@
 // §3.3, ADR 0053).
 //
 // - A builtin is its index in `BUILTIN_VARIANTS`, the `builtins!` macro's
-//   declaration order, which is `Builtin::ALL`'s: S0's 119-variant enum is
+//   declaration order, which is `Builtin::ALL`'s: S0's 120-variant enum is
 //   a table of Rust variant names, which the resolution dump prints, and
 //   one of the names a program writes (`Builtin::name`). `GLOBAL`,
 //   `STD_ONLY` and `WASM_ONLY` list variant names, as the Rust lists
@@ -98,6 +98,7 @@ pub const BUILTIN_VARIANTS: [String] = [
     "BytesEq",
     "IntHashSeed",
     "HttpParseRequest",
+    "HttpParseResponse",
     "CryptoHash",
     "CryptoRandomBytes",
     "CryptoRandomInt",
@@ -221,6 +222,7 @@ pub const BUILTIN_NAMES: [String] = [
     "bytes_eq",
     "int_hash_seed",
     "http_parse_request",
+    "http_parse_response",
     "crypto_hash",
     "crypto_random_bytes",
     "crypto_random_int",
@@ -370,6 +372,7 @@ pub const STD_ONLY: [String] = [
     // Appended, as S0's list is: the differential's numbered harvest
     // cases follow its order.
     "NetConnectTimeout",
+    "HttpParseResponse",
 ]
 
 /// The builtins only std's modules see on the WASM target (`Builtin::WASM_ONLY`).
diff --git a/selfhost/src/lower_call.nova b/selfhost/src/lower_call.nova
index 9f01bfe8..61acaf4a 100644
--- a/selfhost/src/lower_call.nova
+++ b/selfhost/src/lower_call.nova
@@ -116,6 +116,7 @@ pub const BUILTIN_LOWERING: [String] = [
     "BytesEq",
     "IntHashSeed",
     "HttpParseRequest",
+    "HttpParseResponse",
     "CryptoHash",
     "CryptoRandomBytes",
     "CryptoRandomInt",
diff --git a/selfhost/src/mir.nova b/selfhost/src/mir.nova
index 90379a82..8ede26d4 100644
--- a/selfhost/src/mir.nova
+++ b/selfhost/src/mir.nova
@@ -158,6 +158,7 @@ pub const RT_FUNC_VARIANTS: [String] = [
     "BytesEq",
     "IntHashSeed",
     "HttpParseRequest",
+    "HttpParseResponse",
     "CryptoHash",
     "CryptoRandomBytes",
     "CryptoRandomInt",
@@ -279,6 +280,7 @@ pub const RT_FUNC_SIGNATURES: [(String, String)] = [
     ("nova_rt_bytes_eq", "(Ptr, Ptr) -> I8"),
     ("nova_rt_int_hash_seed", "() -> I64"),
     ("nova_rt_http_parse_request", "(Ptr) -> Ptr"),
+    ("nova_rt_http_parse_response", "(Ptr) -> Ptr"),
     ("nova_rt_crypto_hash", "(I64, Ptr, Ptr, Ptr) -> I64"),
     ("nova_rt_crypto_random_bytes", "(I64) -> I64"),
     ("nova_rt_crypto_random_int", "(I64, I64) -> I64"),
diff --git a/selfhost/src/typeck_call.nova b/selfhost/src/typeck_call.nova
index 43942cd6..3dbf819f 100644
--- a/selfhost/src/typeck_call.nova
+++ b/selfhost/src/typeck_call.nova
@@ -775,6 +775,7 @@ pub fn builtin_signature(builtin: Int) -> (Vec<Ty>, Ty) {
         "BytesEq" => (Vec::from_array([TyBytes, TyBytes]), TyBool)
         "IntHashSeed" => (Vec::new(), TyInt)
         "HttpParseRequest" => (Vec::from_array([TyBytes]), TyArray(TyInt))
+        "HttpParseResponse" => (Vec::from_array([TyBytes]), TyArray(TyInt))
         "CryptoHash" => (Vec::from_array([TyInt, TyBytes, TyBytes, TyBytes]), TyInt)
         "CryptoRandomBytes" => (Vec::from_array([TyInt]), TyInt)
         "CryptoRandomInt" => (Vec::from_array([TyInt, TyInt]), TyInt)
````

- [ ] **Step 4: Run.** The build, `S` in three runs (prefix `s3`) and `SH
  > "$P/exec65/sh-3.txt" 2>&1` with its build. Expected: each build
  `Finished`; `1347 1 8` (109 s), `2 0 0` (2 s), `1592 0 1` (207 s):
  `2941 1 9 117` (seven more, `http::tests::`); `SH` 73 passed, 3 ignored,
  in about 156 s (155.89 s); before the third run the replay read 9,002
  MiB, so `dedup.py` ran (4 removed, 9,030 to 9,373 MiB), and 6,859 right
  after it (a drop of 2,514 MiB, decision 34). Then `cleantmp`.
- [ ] **Step 5: The checks,** as in Task 1, Step 5. Expected: as there.
- [ ] **Step 6: Commit.** `git add -A`; `git status --short` lists 1 `A`
  and 13 `M`; `git commit -F "$P/exec65/msg-65-t3.txt"`. `git diff --stat
  0ef142df HEAD -- . ':(exclude)docs/superpowers'` prints nothing.

### Task 4: The client: URLs, ClientRequest, get, post and framing

**Files:** create the goldens `tests/runtime/http_client_api.nova`,
`http_client_framing.nova` (with part 4b's split head, ruling (d)),
`http_client_timeouts.nova` and `http_client_large.nova`, each with its
`.stdout`, and the cases
`crates/nova-cli/tests/selfhost/cases/check/http_a_bare_timedout_on_an_http_error_is_e0001_and_a_bare_timeout_matches.nova`
and `cases/resolve-wasm/get_on_wasm_is_e0092.nova`; modify
`std/http/lib.nova` (the seven kinds, URLs, `ClientRequest`, `get`,
`post`, the exchange, framing, `json_body`, `send` in a task of its own,
and the docs: the module's, `Response`'s with its `HEAD` and `304`
clause, `send`'s on a returning `main` and `exit`, `max_body_bytes`' with
its example; ruling (d)), `crates/nova-cli/tests/run_tests.rs` (the four
goldens' tests and `http_abandoned_send`), `selfhost.rs` (both
`LL_UNREACHABLE` entries removed), `wasm_tests.rs` (four `LEFT_OUT`
entries, "std/http, std/net, std/process"),
`crates/nova-driver/tests/index_complete.rs` (200 programs and 235
files), the snapshot, and the `kind_name` arms of
`tests/runtime/http_keepalive.nova`, `http_limits.nova` and
`http_malformed.nova`.

- [ ] **Step 1: The message.**

```sh
cat > "$P/exec65/msg-65-t4.txt" <<'EOF'
std/http: the client: URLs, ClientRequest, get, post and framing

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

- [ ] **Step 2: The tests, and their failure.** `patch_block t4-tests`
  (the block below), then, each a command of its own:

  ```sh
  dfchk "Task 4 Step 2, before the build"
  cargo build --locked --workspace
  cargo test --locked --workspace --no-run > "$P/exec65/t4-fail.txt" 2>&1; echo "exit $?"
  cleantmp; dfchk "Task 4 Step 2, before the integration tests"
  CI=1 S --test run_tests --test wasm_tests --test stability --test index_complete -- http_client http_abandoned http_keepalive http_limits http_malformed left_out std_public_signatures every_name > "$P/exec65/t4-int.txt" 2>&1; echo "exit $?"
  grep '^test result' "$P/exec65/t4-int.txt" | awk '{p += $4; f += $6; i += $8; n += 1} END {print p, f, i, n}'; grep '^test .* FAILED$' "$P/exec65/t4-int.txt"
  grep -h '^error\[E[0-9]*\]' "$P/exec65/t4-int.txt" | sort | uniq -c
  git status --short | grep -c 'snap.new'
  for g in http_keepalive http_limits http_malformed; do ./target/debug/nova check "tests/runtime/$g.nova" > "$P/exec65/t4-$g.txt" 2>&1; echo "$g exit $? E0104 $(grep -c '^warning\[E0104\]' "$P/exec65/t4-$g.txt")"; done
  ```

  then `SH`'s build and `SH > "$P/exec65/sh-4t.txt" 2>&1` with the
  Conventions' block's disk checks, and `grep '^test result\|^no compared'
  "$P/exec65/sh-4t.txt"`. Expected: the build `Finished`; `exit 0`; then
  `exit 101`, `6 7 0 4` and these seven FAILED: the four goldens' tests,
  `http_client_api_runs`, `http_client_framing_runs`,
  `http_client_timeouts_runs` and `http_client_large_runs`, and
  `http_abandoned_send` (no client: `get` E0001, `ClientRequest::new` read
  as a module path, E0900, and its uses E0011),
  `std_public_signatures_match_their_snapshots` (`std_http`) and
  `every_name_in_the_corpora_is_indexed`
  (`tests/runtime/http_client_api.nova` "does not check cleanly"); exactly

  ```
       10 error[E0001]: cannot find function `get` in this scope
       12 error[E0011]: cannot infer the receiver\'s type; add a type annotation
        6 error[E0011]: cannot infer the type here; add a type annotation
       10 error[E0900]: module-qualified paths are not supported yet
  ```

  (the backslash is the log's own); `0` (no `.snap.new`); then each of
  the three old goldens `exit 0` with `E0104 7`: their new `kind_name`
  arms' seven names (`InvalidUrl` to `BadResponse`) bind as variables,
  warning E0104, with seven E0021 for the arms they make unreachable, so
  `http_keepalive_run`, `http_limits_run` and `http_malformed_run` pass
  (a warning is not a golden's failure: decision 26); the two
  `LEFT_OUT` tests pass already, the goldens being refused on WASM for
  `Server`, `bind` and `exit`. `SH`: `72 passed; 1 failed; 3 ignored`,
  and `no compared .ll holds ["call @nova_rt_net_connect_timeout_future",
  "call @nova_rt_http_parse_response"]`: the entries are gone, and no
  program calls either yet. The two cases pass on both sides alike (no
  mutant shows their own verdicts: decision 26). `max_body_bytes`' doc
  and its example of the 10 MiB default are in the code block (decision
  20), so this step does not run them; the example cannot run before its
  code, and M28, the default at 20 MiB, shows its red (decision 26;
  Task 9, Step 5).

<!-- patch t4-tests -->
````diff
diff --git a/crates/nova-cli/tests/run_tests.rs b/crates/nova-cli/tests/run_tests.rs
index dd95a543..51f6b208 100644
--- a/crates/nova-cli/tests/run_tests.rs
+++ b/crates/nova-cli/tests/run_tests.rs
@@ -10029,6 +10029,199 @@ fn http_handler_deadline() {
     let _ = std::fs::remove_dir_all(&dir);
 }
 
+/// The programs [`http_abandoned_send`] runs. In each, a server of the
+/// program's own accepts the request and never answers, and `main` abandons
+/// a `send` after 50 ms, under its own `timeout`. In the first, the
+/// request's deadline is 300 ms and `main` returns: the request's own task
+/// runs on and closes its connection at that deadline, and the server, which
+/// waits for the close, prints whether it came then, after `main` has
+/// returned. In the second, the deadline is 60 seconds and `main` calls
+/// `exit`, which ends the program at once.
+const ABANDONED_SEND_RETURNS: &str = r#"// An abandoned `send`, then `main` returns (6.5a §3.3.6).
+async fn watch(l: TcpListener, started: Instant) {
+    let conn = match l.accept().await {
+        Ok(c) => c
+        Err(e) => panic("accept: ${e.message}")
+    }
+    let mut closed = false
+    while !closed && started.elapsed().as_millis() < 10000 {
+        match conn.read_timeout(4096, 10000).await {
+            Ok(chunk) => { if chunk.len() == 0 { closed = true } }
+            Err(e) => {
+                match e.kind {
+                    TimedOut => {}
+                    _ => closed = true
+                }
+            }
+        }
+    }
+    let ms = started.elapsed().as_millis()
+    println("server: closed by the client at its deadline ${closed && ms >= 300 && ms < 10000}")
+    let _ = conn.close().await
+}
+
+async fn main() {
+    let l = match bind("127.0.0.1:0") {
+        Ok(l) => l
+        Err(e) => panic("bind: ${e.message}")
+    }
+    let port = match l.local_port() {
+        Ok(p) => p
+        Err(e) => panic("local_port: ${e.message}")
+    }
+    let started = Instant::now()
+    let _ = spawn(watch(l, started))
+    let req = ClientRequest::new(Get, "http://127.0.0.1:${port}/never").timeout_ms(300)
+    match timeout(Duration::from_millis(50), req.send()).await {
+        Ok(_) => println("main: the send finished first")
+        Err(_) => println("main: abandoned the send")
+    }
+    println("main: returns")
+}
+"#;
+
+/// See [`ABANDONED_SEND_RETURNS`].
+const ABANDONED_SEND_EXITS: &str = r#"// An abandoned `send`, then `main` calls `exit` (6.5a §3.3.6).
+async fn hold(l: TcpListener) {
+    let conn = match l.accept().await {
+        Ok(c) => c
+        Err(e) => panic("accept: ${e.message}")
+    }
+    let _ = conn.read_timeout(4096, 60000).await
+    let _ = conn.read_timeout(4096, 60000).await
+}
+
+async fn main() {
+    let l = match bind("127.0.0.1:0") {
+        Ok(l) => l
+        Err(e) => panic("bind: ${e.message}")
+    }
+    let port = match l.local_port() {
+        Ok(p) => p
+        Err(e) => panic("local_port: ${e.message}")
+    }
+    let _ = spawn(hold(l))
+    let req = ClientRequest::new(Get, "http://127.0.0.1:${port}/never").timeout_ms(60000)
+    match timeout(Duration::from_millis(50), req.send()).await {
+        Ok(_) => println("main: the send finished first")
+        Err(_) => println("main: abandoned the send")
+    }
+    println("main: exits")
+    exit(0)
+}
+"#;
+
+/// An abandoned `send` (6.5a spec §3.3.6; `send`'s doc): the request is
+/// sent from a task of its own, which a `timeout` around the call leaves
+/// running. A `main` that returns waits for that task, up to the request's
+/// deadline, so the task closes its connection at that deadline, after
+/// `main` has returned, and the program has run at least that long; `exit`
+/// ends the program at once, without waiting for it. Each program
+/// ([`ABANDONED_SEND_RETURNS`], [`ABANDONED_SEND_EXITS`]) is written to
+/// `nova-http-test-abandoned-send`, not a golden, and run under `nova run`
+/// and built. The bounds are wide (6.4's lesson, slow runners): the first
+/// program at least 250 ms, its deadline less the 50 ms before `send`
+/// starts, and at most 60 s; the second at most 30 s, half the deadline it
+/// abandons.
+#[test]
+fn http_abandoned_send() {
+    let dir = std::env::temp_dir().join("nova-http-test-abandoned-send");
+    let _ = std::fs::remove_dir_all(&dir);
+    std::fs::create_dir_all(&dir).expect("temp dir");
+    let cases = [
+        (
+            "returns",
+            ABANDONED_SEND_RETURNS,
+            "main: abandoned the send\nmain: returns\nserver: closed by the client at its deadline true\n",
+            250..=60_000u128,
+        ),
+        (
+            "exits",
+            ABANDONED_SEND_EXITS,
+            "main: abandoned the send\nmain: exits\n",
+            0..=30_000u128,
+        ),
+    ];
+    for (name, program, expected, bounds) in cases {
+        let file = dir.join(format!("{name}.nova"));
+        std::fs::write(&file, program).expect("write the program");
+        let started = std::time::Instant::now();
+        let out = nova()
+            .arg("run")
+            .arg(&file)
+            .timeout(std::time::Duration::from_secs(120))
+            .assert()
+            .success();
+        let ms = started.elapsed().as_millis();
+        let stdout = String::from_utf8_lossy(&out.get_output().stdout).replace("\r\n", "\n");
+        assert_eq!(stdout, expected, "{name}, nova run");
+        assert!(
+            bounds.contains(&ms),
+            "{name}, nova run: {ms} ms, not within {bounds:?}"
+        );
+        let exe = dir.join(format!("{name}{}", std::env::consts::EXE_SUFFIX));
+        nova()
+            .arg("build")
+            .arg(&file)
+            .arg("-o")
+            .arg(&exe)
+            .assert()
+            .success();
+        let started = std::time::Instant::now();
+        let out = Command::new(&exe)
+            .timeout(std::time::Duration::from_secs(120))
+            .assert()
+            .success();
+        let ms = started.elapsed().as_millis();
+        let stdout = String::from_utf8_lossy(&out.get_output().stdout).replace("\r\n", "\n");
+        assert_eq!(stdout, expected, "{name}, built");
+        assert!(
+            bounds.contains(&ms),
+            "{name}, built: {ms} ms, not within {bounds:?}"
+        );
+    }
+    let _ = std::fs::remove_dir_all(&dir);
+}
+
+/// `std/http`'s client (6.5a spec §3.2, §3.3.1, §3.5; §5 item 1): `get`,
+/// `post` and `ClientRequest` against a `Server` the program serves on a
+/// port it bound itself, the request on the wire as the server got it, each
+/// builder, a `404` and a `500` as responses, `HEAD`, `json_body`, every
+/// URL refused, `https` as `Tls`, a bad method and bad headers, and a
+/// refused connect; under `nova run`, `nova build` and GC stress.
+#[test]
+fn http_client_api_runs() {
+    golden_three_ways("http_client_api", true);
+}
+
+/// `std/http`'s client reading responses (6.5a spec §3.3.3, §3.3.4): each
+/// framing, interim responses, the answers with no body, joined headers and
+/// the hop-by-hop fields, and every response it refuses, from a raw server
+/// in the program; under `nova run`, `nova build` and GC stress.
+#[test]
+fn http_client_framing_runs() {
+    golden_three_ways("http_client_framing", true);
+}
+
+/// `std/http`'s client under its one deadline (6.5a spec §3.3.6): a server
+/// that never answers, a head sent in part and a body that trickles, each
+/// `Timeout` within wide bounds; under `nova run`, `nova build` and GC
+/// stress.
+#[test]
+fn http_client_timeouts_runs() {
+    golden_three_ways("http_client_timeouts", true);
+}
+
+/// `std/http`'s client reading large bodies (6.5a spec §3.3.4, §6 item 4):
+/// the same body with `content-length`, chunked in 4 KiB chunks and to the
+/// close, each read whole within a bound that a client joining its pieces
+/// one by one misses; under `nova run` and `nova build`, not under GC
+/// stress, since it allocates tens of megabytes.
+#[test]
+fn http_client_large_runs() {
+    golden_three_ways("http_client_large", false);
+}
+
 /// `std/process`'s `args()` under `nova run FILE -- ARGS`: index 0 is FILE as
 /// written, and an argument with spaces and an empty one each arrive whole.
 /// Run from the repository root so FILE is a fixed relative path. Design:
diff --git a/crates/nova-cli/tests/selfhost.rs b/crates/nova-cli/tests/selfhost.rs
index 17655046..a7811c92 100644
--- a/crates/nova-cli/tests/selfhost.rs
+++ b/crates/nova-cli/tests/selfhost.rs
@@ -6196,7 +6196,7 @@ const LL_ERRORS: [(&str, &str); 4] = [
 
 /// The forms of [`ll_forms`] the compared `.ll` may lack, each with its
 /// reason (5.5a, spec §2 items 5 and 7, §5.3, §6.3).
-const LL_UNREACHABLE: [(&str, &str); 9] = [
+const LL_UNREACHABLE: [(&str, &str); 7] = [
     (
         "call @nova_rt_test_selector",
         "TestSelector: only test mode's synthesized `main` calls it, and test mode's code \
@@ -6227,18 +6227,6 @@ const LL_UNREACHABLE: [(&str, &str); 9] = [
         "`&`, `|`, `^`, `<<` and `&=` on `Float` are E0013 and `~` E0010 before MIR, and lowering \
          makes no other float `Bin`",
     ),
-    (
-        "call @nova_rt_net_connect_timeout_future",
-        "NetConnectTimeout: no std function calls it until the HTTP client's connect, and a \
-         program's call is E0001; this entry goes when the client's goldens reach it, which the \
-         `reached` check below enforces",
-    ),
-    (
-        "call @nova_rt_http_parse_response",
-        "HttpParseResponse: no std function calls it until the HTTP client's head parse, and a \
-         program's call is E0001; this entry goes when the client's goldens reach it, which the \
-         `reached` check below enforces",
-    ),
 ];
 
 /// Every form the emitter handles (5.5a, spec §6.3), as
diff --git a/crates/nova-cli/tests/selfhost/cases/check/http_a_bare_timedout_on_an_http_error_is_e0001_and_a_bare_timeout_matches.nova b/crates/nova-cli/tests/selfhost/cases/check/http_a_bare_timedout_on_an_http_error_is_e0001_and_a_bare_timeout_matches.nova
new file mode 100644
index 00000000..2e5972ea
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/check/http_a_bare_timedout_on_an_http_error_is_e0001_and_a_bare_timeout_matches.nova
@@ -0,0 +1,22 @@
+// `HttpErrorKind`'s deadline kind is `Timeout` (6.5a §3.5, H13): a bare
+// `Timeout` matches it, and a bare `TimedOut`, which is `std/io`'s
+// `IoErrorKind`'s in every module, is E0001 on an `HttpError`'s kind, a
+// compile error rather than a wrong match (6.5a §3.7).
+fn late(e: HttpError) -> Bool {
+    match e.kind {
+        Timeout => true
+        _ => false
+    }
+}
+
+fn mistaken(e: HttpError) -> Bool {
+    match e.kind {
+        TimedOut => true
+        _ => false
+    }
+}
+
+fn main() {
+    let e = HttpError { kind: Timeout, message: "the request took longer than 300 ms" }
+    println("${late(e)} ${mistaken(e)}")
+}
diff --git a/crates/nova-cli/tests/selfhost/cases/resolve-wasm/get_on_wasm_is_e0092.nova b/crates/nova-cli/tests/selfhost/cases/resolve-wasm/get_on_wasm_is_e0092.nova
new file mode 100644
index 00000000..ab0744a7
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/resolve-wasm/get_on_wasm_is_e0092.nova
@@ -0,0 +1,4 @@
+// The client is native only (6.5a §3.2, §3.7): `get` is a name of
+// `std/http`, which WASM does not compile, so on WASM it is E0092, as
+// `Server` is.
+async fn main() { let r = get("http://127.0.0.1:8080/").await }
diff --git a/crates/nova-cli/tests/snapshots/stability__std_http.snap b/crates/nova-cli/tests/snapshots/stability__std_http.snap
index 74849b59..751f602f 100644
--- a/crates/nova-cli/tests/snapshots/stability__std_http.snap
+++ b/crates/nova-cli/tests/snapshots/stability__std_http.snap
@@ -2,6 +2,16 @@
 source: crates/nova-cli/tests/stability.rs
 description: "std::http"
 ---
+pub record ClientRequest
+  (private fields)
+  impl ClientRequest
+    pub fn body(self, body: Bytes) -> ClientRequest
+    pub fn header(self, name: String, value: String) -> ClientRequest
+    pub fn max_body_bytes(self, n: Int) -> ClientRequest
+    pub fn max_redirects(self, n: Int) -> ClientRequest
+    pub fn new(method: Method, url: String) -> ClientRequest
+    pub async fn send(self) -> Result<Response, HttpError>
+    pub fn timeout_ms(self, ms: Int) -> ClientRequest
 pub record Cookie
   pub name: String
   pub value: String
@@ -27,6 +37,13 @@ pub type HttpErrorKind
   InvalidUtf8
   BodyTooLarge
   Transport
+  InvalidUrl
+  Resolve
+  Connect
+  Timeout
+  Tls
+  TooManyRedirects
+  BadResponse
 pub record Limits
   pub max_head_bytes: Int
   pub max_header_count: Int
@@ -60,6 +77,7 @@ pub record Response
   impl Response
     pub fn html(status: Int, s: String) -> Response
     pub fn json(v: JsonValue) -> Response
+    pub fn json_body(self) -> Result<JsonValue, JsonError>
     pub fn not_found() -> Response
     pub fn ok(body: Bytes) -> Response
     pub fn redirect(location: String) -> Response
@@ -79,8 +97,10 @@ pub record Server
     pub fn post(self, pattern: String, handler: fn(Request) -> Future<Response>) -> Server
     pub fn put(self, pattern: String, handler: fn(Request) -> Future<Response>) -> Server
     pub fn route(self, method: Method, pattern: String, handler: fn(Request) -> Future<Response>) -> Server
+pub async fn get(url: String) -> Result<Response, HttpError>
 pub fn http_error_kind_of(code: Int) -> HttpErrorKind
 pub fn parse_offsets(buf: Bytes) -> [Int]
 pub fn parse_request_head(buf: Bytes, limits: Limits) -> Result<Option<Request>, HttpError>
+pub async fn post(url: String, content_type: String, body: Bytes) -> Result<Response, HttpError>
 pub async fn read_request(conn: TcpStream, limits: Limits) -> Result<Request, HttpError>
 pub async fn write_response(conn: TcpStream, resp: Response) -> Result<Int, IoError>
diff --git a/crates/nova-cli/tests/wasm_tests.rs b/crates/nova-cli/tests/wasm_tests.rs
index 1c29c350..558ba80d 100644
--- a/crates/nova-cli/tests/wasm_tests.rs
+++ b/crates/nova-cli/tests/wasm_tests.rs
@@ -3078,6 +3078,10 @@ const LEFT_OUT: &[(&str, &str)] = &[
     ("fs_rename", "std/fs, std/io"),
     ("fs_roundtrip", "std/fs"),
     ("fs_write_then_read", "std/fs"),
+    ("http_client_api", "std/http, std/net, std/process"),
+    ("http_client_framing", "std/http, std/net, std/process"),
+    ("http_client_large", "std/http, std/net, std/process"),
+    ("http_client_timeouts", "std/http, std/net, std/process"),
     ("http_keepalive", "std/http, std/net"),
     ("http_limits", "std/http"),
     ("http_malformed", "std/http"),
diff --git a/crates/nova-driver/tests/index_complete.rs b/crates/nova-driver/tests/index_complete.rs
index 0d08a78d..efa6ab58 100644
--- a/crates/nova-driver/tests/index_complete.rs
+++ b/crates/nova-driver/tests/index_complete.rs
@@ -257,8 +257,10 @@ fn every_name_in_the_corpora_is_indexed() {
     // after `std_bodies_keep_their_impls`; 189 after 6.4 added
     // `regex_errors`, 191 after `regex_syntax` and `regex_semantics`, 193
     // after `regex_replace` and `regex_api`, 195 after `regex_limits` and
-    // `regex_linear`, 196 after `regex_tour`.
-    assert_eq!(programs.len(), 196, "{programs:#?}");
+    // `regex_linear`, 196 after `regex_tour`; 200 after 6.5a added
+    // `http_client_api`, `http_client_framing`, `http_client_timeouts` and
+    // `http_client_large`.
+    assert_eq!(programs.len(), 200, "{programs:#?}");
     let mut files = 0;
     let mut failures: Vec<String> = Vec::new();
     for (k, path) in programs.iter().enumerate() {
@@ -293,8 +295,10 @@ fn every_name_in_the_corpora_is_indexed() {
     // `std_bodies_keep_their_impls`; 223 after 6.4's `std/regex`, 224 after
     // `regex_errors`, 226 after `regex_syntax` and `regex_semantics`, 228
     // after `regex_replace` and `regex_api`, 230 after `regex_limits` and
-    // `regex_linear`, 231 after `regex_tour`.
-    assert_eq!(files, 231);
+    // `regex_linear`, 231 after `regex_tour`; 235 after 6.5a added
+    // `http_client_api`, `http_client_framing`, `http_client_timeouts` and
+    // `http_client_large`.
+    assert_eq!(files, 235);
     failures.sort();
     failures.dedup();
     assert!(
diff --git a/tests/runtime/http_client_api.nova b/tests/runtime/http_client_api.nova
new file mode 100644
index 00000000..bc391243
--- /dev/null
+++ b/tests/runtime/http_client_api.nova
@@ -0,0 +1,274 @@
+// `std/http`'s client (6.5a spec §3.2, §3.3.1, §3.5; §5 item 1): `get`,
+// `post` and `ClientRequest` against a `Server` in this program, on a port it
+// bound itself, whose `/echo` handler answers with what it got: the method,
+// the target, the `host`, `user-agent`, `connection`, `content-type`,
+// `content-length` and `x-probe` headers, and the body, the port shown as
+// PORT. Then `header`, `body`, `timeout_ms`, `max_body_bytes` and
+// `max_redirects`; a `404` and a `500`, each `Ok`; `HEAD`; `json_body`; and
+// each error the client gives before it connects, and a refused connect. No
+// host but `127.0.0.1` is named or looked up. `listen_on` serves until a
+// signal, so the program ends with `exit`.
+
+// `m` as a request line writes it.
+fn verb(m: Method) -> String {
+    match m {
+        Get => "GET"
+        Post => "POST"
+        Put => "PUT"
+        Delete => "DELETE"
+        Patch => "PATCH"
+        Head => "HEAD"
+        Options => "OPTIONS"
+        Unknown(name) => name
+    }
+}
+
+// What `req` arrived as, the port in `host` shown as PORT.
+async fn echo(port: Int, req: Request) -> Response {
+    let field = |name: String| req.headers.get(name).unwrap_or("-")
+    let host = field("host")
+    let shown = if host == "127.0.0.1:${port}" { "127.0.0.1:PORT" } else { host }
+    let body = req.body.to_string().unwrap_or("<not utf-8>")
+    let parts = [
+        "${verb(req.method)} ${req.path}",
+        "host ${shown}",
+        "ua ${field("user-agent")}",
+        "conn ${field("connection")}",
+        "type ${field("content-type")}",
+        "length ${field("content-length")}",
+        "x ${field("x-probe")}",
+        "body [${body}]",
+    ]
+    Response::text(200, " | ".join(parts))
+}
+
+async fn fail(req: Request) -> Response { Response::text(500, "it broke") }
+
+async fn json(req: Request) -> Response { Response::text(200, "[1, \"two\", true, null]") }
+
+async fn raw(req: Request) -> Response { Response::ok(bytes_from_ints([255, 254, 0])) }
+
+async fn big(req: Request) -> Response { Response::text(200, "a".repeat(100)) }
+
+async fn moved(req: Request) -> Response { Response::redirect("/echo") }
+
+// The name of each kind, as a match on all seventeen writes it.
+fn kind_name(k: HttpErrorKind) -> String {
+    match k {
+        HeadTooLarge => "HeadTooLarge"
+        TooManyHeaders => "TooManyHeaders"
+        BadRequestLine => "BadRequestLine"
+        BadHeader => "BadHeader"
+        BadNewline => "BadNewline"
+        IncompleteHeadFields => "IncompleteHeadFields"
+        SliceOutOfBuffer => "SliceOutOfBuffer"
+        InvalidUtf8 => "InvalidUtf8"
+        BodyTooLarge => "BodyTooLarge"
+        Transport => "Transport"
+        InvalidUrl => "InvalidUrl"
+        Resolve => "Resolve"
+        Connect => "Connect"
+        Timeout => "Timeout"
+        Tls => "Tls"
+        TooManyRedirects => "TooManyRedirects"
+        BadResponse => "BadResponse"
+    }
+}
+
+// A response's status and body, or an error's kind and message.
+fn shown(label: String, r: Result<Response, HttpError>) -> String {
+    match r {
+        Ok(resp) => "${label}: ${resp.status} ${resp.body.to_string().unwrap_or("<not utf-8>")}"
+        Err(e) => "${label}: ${kind_name(e.kind)} ${e.message}"
+    }
+}
+
+async fn main() {
+    let l = match bind("127.0.0.1:0") {
+        Ok(l) => l
+        Err(e) => panic("bind: ${e.message}")
+    }
+    let port = match l.local_port() {
+        Ok(p) => p
+        Err(e) => panic("local_port: ${e.message}")
+    }
+    let h = |req: Request| echo(port, req)
+    let app = Server::new()
+        .get("/", h)
+        .get("/echo", h)
+        .post("/echo", h)
+        .put("/echo", h)
+        .route(Head, "/echo", h)
+        .route(Unknown("PURGE"), "/echo", h)
+        .get("/fail", fail)
+        .get("/json", json)
+        .get("/raw", raw)
+        .get("/big", big)
+        .get("/moved", moved)
+    let _ = spawn(app.listen_on(l))
+    let base = "http://127.0.0.1:${port}"
+
+    // `get` and `post`, and what the server got.
+    println(shown("get", get("${base}/echo?x=1").await))
+    println(shown("post", post("${base}/echo", "text/plain", bytes_from_string("hello")).await))
+    println(shown("scheme in capitals", get("HTTP://127.0.0.1:${port}/echo").await))
+    println(shown("fragment dropped", get("${base}/echo?a=b#top").await))
+    println(shown("no path", get("${base}?q=1").await))
+
+    // `ClientRequest`: a body, a header set twice, a `POST` with no body, a
+    // method of its own.
+    let put = ClientRequest::new(Put, "${base}/echo")
+        .body(bytes_from_string("abc"))
+        .header("X-Probe", "1")
+        .header("x-probe", "2")
+    println(shown("put", put.send().await))
+    println(shown("empty post", ClientRequest::new(Post, "${base}/echo").send().await))
+    println(shown("purge", ClientRequest::new(Unknown("PURGE"), "${base}/echo").send().await))
+
+    // `host` and `user-agent` replaced; the framing headers a request sets
+    // are not sent.
+    let own = ClientRequest::new(Post, "${base}/echo")
+        .header("User-Agent", "probe/1")
+        .header("Host", "127.0.0.1:9")
+        .header("content-length", "999")
+        .header("Connection", "keep-alive")
+        .header("transfer-encoding", "chunked")
+        .body(bytes_from_string("xy"))
+    println(shown("own headers", own.send().await))
+
+    // Each builder returns a copy: the base keeps its own header.
+    let first = ClientRequest::new(Get, "${base}/echo").header("x-probe", "base")
+    let second = first.header("x-probe", "copy")
+    println(shown("base", first.send().await))
+    println(shown("copy", second.send().await))
+
+    // `timeout_ms`: a request well within it, and values below 1.
+    let within = ClientRequest::new(Get, "${base}/echo").timeout_ms(30000)
+    println(shown("within the deadline", within.send().await))
+    println(shown("timeout 0", ClientRequest::new(Get, "${base}/echo").timeout_ms(0).send().await))
+    println(
+        shown("timeout -1", ClientRequest::new(Get, "${base}/echo").timeout_ms(-1).send().await),
+    )
+
+    // `max_body_bytes`: at the limit, over it, and a negative one taken as 0.
+    let exact = ClientRequest::new(Get, "${base}/big").max_body_bytes(100).send().await
+    match exact {
+        Ok(r) => println("body of 100 under 100: ${r.status} ${r.body.len()}")
+        Err(e) => println("body of 100 under 100: ${kind_name(e.kind)} ${e.message}")
+    }
+    println(
+        shown(
+            "body over 10",
+            ClientRequest::new(Get, "${base}/big").max_body_bytes(10).send().await,
+        ),
+    )
+    println(
+        shown(
+            "body over -5",
+            ClientRequest::new(Get, "${base}/big").max_body_bytes(-5).send().await,
+        ),
+    )
+
+    // `max_redirects(0)`: a redirect is returned as any response is.
+    for n in [0, -2] {
+        match ClientRequest::new(Get, "${base}/moved").max_redirects(n).send().await {
+            Ok(r) => println(
+                "max_redirects ${n}: ${r.status} location ${r.headers.get("location").unwrap_or("-")}",
+            )
+            Err(e) => println("max_redirects ${n}: ${kind_name(e.kind)} ${e.message}")
+        }
+    }
+
+    // A `404` and a `500` are responses, not errors.
+    println(shown("missing", get("${base}/missing").await))
+    println(shown("fail", get("${base}/fail").await))
+
+    // `HEAD`: no body is read; `content-length` is kept as sent.
+    match ClientRequest::new(Head, "${base}/echo").send().await {
+        Ok(r) => {
+            let length = r.headers.get("content-length").unwrap_or("-")
+            println("head: ${r.status} body ${r.body.len()} content-length ${length}")
+        }
+        Err(e) => println("head: ${kind_name(e.kind)} ${e.message}")
+    }
+
+    // The response's headers: names lower-cased, `content-length` the body's.
+    match get("${base}/echo").await {
+        Ok(r) => {
+            let length = r.headers.get("content-length").unwrap_or("-")
+            println("headers: content-type ${r.headers.get("content-type").unwrap_or("-")}")
+            println(
+                "headers: content-length ${length} of ${r.body.len()}, cookies ${r.cookies.len()}",
+            )
+        }
+        Err(e) => println("headers: ${kind_name(e.kind)} ${e.message}")
+    }
+
+    // `json_body`, on JSON and on a body that is not UTF-8.
+    match get("${base}/json").await {
+        Ok(r) => match r.json_body() {
+            Ok(v) => println("json: ${stringify(v)}")
+            Err(e) => println("json: error ${e.msg} at ${e.at}")
+        }
+        Err(e) => println("json: ${kind_name(e.kind)} ${e.message}")
+    }
+    match get("${base}/raw").await {
+        Ok(r) => match r.json_body() {
+            Ok(v) => println("not utf-8: ${stringify(v)}")
+            Err(e) => println("not utf-8: error ${e.msg} at ${e.at}")
+        }
+        Err(e) => println("not utf-8: ${kind_name(e.kind)} ${e.message}")
+    }
+
+    // Every URL the client refuses, and `https`, before any lookup; PORT
+    // stands for the server's port.
+    let refused = [
+        "ftp://127.0.0.1/",
+        "127.0.0.1/echo",
+        "http:/127.0.0.1/",
+        "http:///echo",
+        "http://:PORT/echo",
+        "http://[]:PORT/",
+        "http://user:secret@127.0.0.1:PORT/",
+        "http://127.0.0.1:0/",
+        "http://127.0.0.1:65536/",
+        "http://127.0.0.1:/",
+        "http://127.0.0.1:8a/",
+        "http://127.0.0.1:123456/",
+        "http://127.0.0.1/a b",
+        "http://127.0.0.1/café",
+        "http://127.0.0_1/",
+        "http://[127.0.0.1;]/",
+        "https://127.0.0.1/",
+        "HTTPS://127.0.0.1:PORT/",
+    ]
+    for url in refused {
+        println(shown("url ${url}", get("${port}".join(url.split("PORT"))).await))
+    }
+
+    // A method that is not a token, and headers that cannot be sent.
+    println(shown("bad method", ClientRequest::new(Unknown("MY METHOD"), "${base}/").send().await))
+    println(
+        shown("line feed", ClientRequest::new(Get, "${base}/").header("x-a", "1\n2").send().await),
+    )
+    println(shown("return", ClientRequest::new(Get, "${base}/").header("x-a", "1\r2").send().await))
+    println(shown("bad name", ClientRequest::new(Get, "${base}/").header("x a", "1").send().await))
+
+    // A refused connect, to a port this program bound and closed, and an
+    // address in brackets that is not an IPv6 address.
+    let gone = match bind("127.0.0.1:0") {
+        Ok(g) => g
+        Err(e) => panic("bind: ${e.message}")
+    }
+    let closed = gone.local_port().unwrap()
+    let _ = gone.close().await
+    match get("http://127.0.0.1:${closed}/").await {
+        Ok(r) => println("refused: ${r.status}")
+        Err(e) => {
+            let says = e.message.starts_with("cannot connect to 127.0.0.1:${closed}: ")
+            println("refused: ${kind_name(e.kind)} names the address ${says}")
+        }
+    }
+    println(shown("not ipv6", get("http://[1::2::3]:9/").await))
+    exit(0)
+}
diff --git a/tests/runtime/http_client_api.stdout b/tests/runtime/http_client_api.stdout
new file mode 100644
index 00000000..ec22c74c
--- /dev/null
+++ b/tests/runtime/http_client_api.stdout
@@ -0,0 +1,50 @@
+get: 200 GET /echo?x=1 | host 127.0.0.1:PORT | ua nova | conn close | type - | length - | x - | body []
+post: 200 POST /echo | host 127.0.0.1:PORT | ua nova | conn close | type text/plain | length 5 | x - | body [hello]
+scheme in capitals: 200 GET /echo | host 127.0.0.1:PORT | ua nova | conn close | type - | length - | x - | body []
+fragment dropped: 200 GET /echo?a=b | host 127.0.0.1:PORT | ua nova | conn close | type - | length - | x - | body []
+no path: 200 GET /?q=1 | host 127.0.0.1:PORT | ua nova | conn close | type - | length - | x - | body []
+put: 200 PUT /echo | host 127.0.0.1:PORT | ua nova | conn close | type - | length 3 | x 2 | body [abc]
+empty post: 200 POST /echo | host 127.0.0.1:PORT | ua nova | conn close | type - | length 0 | x - | body []
+purge: 200 PURGE /echo | host 127.0.0.1:PORT | ua nova | conn close | type - | length - | x - | body []
+own headers: 200 POST /echo | host 127.0.0.1:9 | ua probe/1 | conn close | type - | length 2 | x - | body [xy]
+base: 200 GET /echo | host 127.0.0.1:PORT | ua nova | conn close | type - | length - | x base | body []
+copy: 200 GET /echo | host 127.0.0.1:PORT | ua nova | conn close | type - | length - | x copy | body []
+within the deadline: 200 GET /echo | host 127.0.0.1:PORT | ua nova | conn close | type - | length - | x - | body []
+timeout 0: Timeout the request took longer than 0 ms
+timeout -1: Timeout the request took longer than -1 ms
+body of 100 under 100: 200 100
+body over 10: BodyTooLarge the response's body is longer than 10 bytes
+body over -5: BodyTooLarge the response's body is longer than 0 bytes
+max_redirects 0: 303 location /echo
+max_redirects -2: 303 location /echo
+missing: 404 not found
+fail: 500 it broke
+head: 200 body 0 content-length 91
+headers: content-type text/plain; charset=utf-8
+headers: content-length 90 of 90, cookies 0
+json: [1,"two",true,null]
+not utf-8: error the body is not valid UTF-8 at 0
+url ftp://127.0.0.1/: InvalidUrl invalid URL: the scheme is not http or https
+url 127.0.0.1/echo: InvalidUrl invalid URL: the scheme is not http or https
+url http:/127.0.0.1/: InvalidUrl invalid URL: the scheme is not http or https
+url http:///echo: InvalidUrl invalid URL: no host
+url http://:PORT/echo: InvalidUrl invalid URL: no host
+url http://[]:PORT/: InvalidUrl invalid URL: no host
+url http://user:secret@127.0.0.1:PORT/: InvalidUrl invalid URL: user information is not supported
+url http://127.0.0.1:0/: InvalidUrl invalid URL: the port is not a number from 1 to 65535
+url http://127.0.0.1:65536/: InvalidUrl invalid URL: the port is not a number from 1 to 65535
+url http://127.0.0.1:/: InvalidUrl invalid URL: the port is not a number from 1 to 65535
+url http://127.0.0.1:8a/: InvalidUrl invalid URL: the port is not a number from 1 to 65535
+url http://127.0.0.1:123456/: InvalidUrl invalid URL: the port is not a number from 1 to 65535
+url http://127.0.0.1/a b: InvalidUrl invalid URL: a character that is not visible ASCII
+url http://127.0.0.1/café: InvalidUrl invalid URL: a character that is not visible ASCII
+url http://127.0.0_1/: InvalidUrl invalid URL: the host is not a name or an address
+url http://[127.0.0.1;]/: InvalidUrl invalid URL: the host is not a name or an address
+url https://127.0.0.1/: Tls https is not supported yet
+url HTTPS://127.0.0.1:PORT/: Tls https is not supported yet
+bad method: BadRequestLine the method is not an HTTP token
+line feed: BadHeader the header x-a holds a carriage return, a line feed or a NUL
+return: BadHeader the header x-a holds a carriage return, a line feed or a NUL
+bad name: BadHeader the header name x a is not an HTTP token
+refused: Connect names the address true
+not ipv6: Connect cannot connect to [1::2::3]:9: invalid socket address
diff --git a/tests/runtime/http_client_framing.nova b/tests/runtime/http_client_framing.nova
new file mode 100644
index 00000000..1f6ae023
--- /dev/null
+++ b/tests/runtime/http_client_framing.nova
@@ -0,0 +1,259 @@
+// `std/http`'s client reading responses (6.5a spec §3.2, §3.3.3, §3.3.4,
+// §3.5; §5 item 1): a server over a raw `TcpListener` in this program, on a
+// port it bound itself, writes each response by hand, chosen by the path, and
+// closes the connection. The client reads `content-length`, chunked with
+// extensions and trailers, and close-delimited bodies; skips `100` and `103`
+// and refuses `101`; reads no body after a `HEAD`, a `204` or a `304`; joins
+// a repeated header, keeps the last `set-cookie`, removes the hop-by-hop
+// fields and sets `content-length`; and refuses what it cannot read, each
+// error's kind and message printed. No host but `127.0.0.1` is named. The
+// server serves until the program ends, so it ends with `exit`.
+
+// The bytes the server writes for `path`.
+fn canned(path: String) -> Bytes {
+    let ok = "HTTP/1.1 200 OK\r\n"
+    let chunked = "${ok}transfer-encoding: chunked\r\n\r\n"
+    if path == "/length" { return text("${ok}content-length: 5\r\n\r\nhelloEXTRA") }
+    if path == "/chunked" {
+        let trailers = "x-trailer: t\r\nx-other: u\r\n\r\n"
+        return text(
+            "${chunked}4;ext=1\r\nWiki\r\n5;a=\"b\";c\r\npedia\r\n0;last\r\n${trailers}AFTER",
+        )
+    }
+    if path == "/chunked-lf" {
+        return text("HTTP/1.1 200 OK\ntransfer-encoding: chunked\n\n3\nabc\nA\n0123456789\n0\n\n")
+    }
+    if path == "/chunked-last" {
+        let head = "${ok}content-length: 3\r\ntransfer-encoding: gzip, Chunked\r\n\r\n"
+        return text("${head}1\r\nz\r\n0\r\n\r\n")
+    }
+    if path == "/close" { return text("${ok}content-type: text/plain\r\n\r\nall of it") }
+    if path == "/close-te" { return text("${ok}transfer-encoding: chunked, gzip\r\n\r\nraw bytes") }
+    if path == "/continue" {
+        let interim = "HTTP/1.1 100 Continue\r\n\r\nHTTP/1.1 103 Early Hints\r\nlink: </a.css>\r\n\r\n"
+        return text("${interim}${ok}content-length: 2\r\n\r\nok")
+    }
+    if path == "/switch" {
+        return text("HTTP/1.1 101 Switching Protocols\r\nupgrade: x\r\nconnection: upgrade\r\n\r\n")
+    }
+    if path == "/204" { return text("HTTP/1.1 204 No Content\r\ncontent-length: 5\r\n\r\nhello") }
+    if path == "/304" { return text("HTTP/1.1 304 Not Modified\r\ncontent-length: 5\r\n\r\nhello") }
+    if path == "/head" { return text("${ok}content-length: 5\r\n\r\nhello") }
+    if path == "/joined" {
+        let multi = "X-Multi: a\r\nx-multi: b\r\nx-multi:   c  \r\nx-tab:\tv\t\r\n"
+        let cookies = "set-cookie: a=1\r\nSet-Cookie: b=2\r\n"
+        return text("${ok}${multi}${cookies}content-length: 0\r\n\r\n")
+    }
+    if path == "/hop" {
+        let hop = "connection: keep-alive\r\nkeep-alive: timeout=5\r\ntransfer-encoding: chunked\r\n"
+        return text("${ok}${hop}x-kept: yes\r\n\r\n2\r\nhi\r\n0\r\n\r\n")
+    }
+    if path == "/dup-length" {
+        return text("${ok}content-length: 2\r\ncontent-length: 2\r\n\r\nok")
+    }
+    if path == "/bad-length" { return text("${ok}content-length: 2x\r\n\r\nok") }
+    if path == "/neg-length" { return text("${ok}content-length: -1\r\n\r\nok") }
+    if path == "/long-length" { return text("${ok}content-length: 1234567890123456789\r\n\r\nok") }
+    if path == "/bad-chunk" { return text("${chunked}zz\r\nab\r\n0\r\n\r\n") }
+    if path == "/long-chunk" { return text("${chunked}0000000000000001\r\nx\r\n0\r\n\r\n") }
+    if path == "/chunk-no-end" { return text("${chunked}3\r\nabcX\r\n0\r\n\r\n") }
+    if path == "/long-size-line" {
+        return text("${chunked}1;${"x".repeat(5000)}\r\nx\r\n0\r\n\r\n")
+    }
+    if path == "/short-length" { return text("${ok}content-length: 10\r\n\r\nabcd") }
+    if path == "/short-chunked" { return text("${chunked}5\r\nab") }
+    if path == "/short-head" { return text("${ok}content-") }
+    if path == "/garbage" { return text("HELLO\r\n\r\n") }
+    if path == "/huge-head" { return text("${ok}x-pad: ${"a".repeat(70000)}\r\n\r\n") }
+    if path == "/big-head" || path == "/huge-ok-split" {
+        let pad = "x-pad: ${"a".repeat(59950)}\r\n"
+        return text("${ok}${pad}content-length: 100000\r\n\r\n${"b".repeat(100000)}")
+    }
+    if path == "/huge-trailers" { return text("${chunked}0\r\nx-t: ${"a".repeat(70000)}\r\n\r\n") }
+    if path == "/many-headers" {
+        let mut head = ok
+        let mut i = 0
+        while i < 101 {
+            head = "${head}x-h${i}: v\r\n"
+            i = i + 1
+        }
+        return text("${head}\r\n")
+    }
+    if path == "/not-utf8" {
+        let before = text("${ok}x-bad: a")
+        return before.concat(bytes_from_ints([255])).concat(text("\r\ncontent-length: 0\r\n\r\n"))
+    }
+    if path == "/over-length" { return text("${ok}content-length: 100\r\n\r\n${"c".repeat(100)}") }
+    if path == "/over-chunked" {
+        let piece = "c".repeat(30)
+        return text("${chunked}1e\r\n${piece}\r\n1e\r\n${piece}\r\n0\r\n\r\n")
+    }
+    if path == "/over-close" { return text("${ok}\r\n${"c".repeat(100)}") }
+    text("HTTP/1.1 404 Not Found\r\ncontent-length: 0\r\n\r\n")
+}
+
+fn text(s: String) -> Bytes { bytes_from_string(s) }
+
+// Where the server stops writing `path`'s answer for 100 ms: past the end
+// but for `/huge-ok-split`, whose 60,000-byte head comes in two parts.
+fn pause_at(path: String) -> Int {
+    if path == "/huge-ok-split" { return 30000 }
+    -1
+}
+
+// Writes `wire`'s bytes from `sent` up to `upto`; returns how far it got, or
+// -1 once the client has given up.
+async fn written(conn: TcpStream, wire: Bytes, sent: Int, upto: Int) -> Int {
+    let mut at = sent
+    while at < upto {
+        match conn.write(wire.slice(at, upto)).await {
+            Ok(n) => { if n <= 0 { return -1 } else { at = at + n } }
+            Err(_) => return -1
+        }
+    }
+    at
+}
+
+// One connection: the request read, `canned`'s answer written, the
+// connection closed. A client that has given up makes the write fail, which
+// is ignored.
+async fn answer(conn: TcpStream) {
+    match read_request(conn, Limits::default()).await {
+        Ok(req) => {
+            let wire = canned(req.path)
+            let pause = pause_at(req.path)
+            let mut sent = 0
+            if pause > 0 {
+                sent = written(conn, wire, 0, pause).await
+                sleep(Duration::from_millis(100)).await
+            }
+            if sent >= 0 { let _ = written(conn, wire, sent, wire.len()).await }
+        }
+        Err(_) => {}
+    }
+    let _ = conn.close().await
+}
+
+async fn serve(l: TcpListener) {
+    let mut open = true
+    while open {
+        match l.accept().await {
+            Ok(conn) => { let _ = spawn(answer(conn)) }
+            Err(_) => open = false
+        }
+    }
+}
+
+// The name of each kind, as a match on all seventeen writes it.
+fn kind_name(k: HttpErrorKind) -> String {
+    match k {
+        HeadTooLarge => "HeadTooLarge"
+        TooManyHeaders => "TooManyHeaders"
+        BadRequestLine => "BadRequestLine"
+        BadHeader => "BadHeader"
+        BadNewline => "BadNewline"
+        IncompleteHeadFields => "IncompleteHeadFields"
+        SliceOutOfBuffer => "SliceOutOfBuffer"
+        InvalidUtf8 => "InvalidUtf8"
+        BodyTooLarge => "BodyTooLarge"
+        Transport => "Transport"
+        InvalidUrl => "InvalidUrl"
+        Resolve => "Resolve"
+        Connect => "Connect"
+        Timeout => "Timeout"
+        Tls => "Tls"
+        TooManyRedirects => "TooManyRedirects"
+        BadResponse => "BadResponse"
+    }
+}
+
+// A response's status, body and the headers `names`, or an error's kind and
+// message.
+fn shown(label: String, r: Result<Response, HttpError>, names: [String]) -> String {
+    match r {
+        Ok(resp) => {
+            let body = resp.body.to_string().unwrap_or("<not utf-8>")
+            let mut line = "${label}: ${resp.status} [${body}]"
+            for n in names { line = "${line} ${n}=${resp.headers.get(n).unwrap_or("-")}" }
+            line
+        }
+        Err(e) => "${label}: ${kind_name(e.kind)} ${e.message}"
+    }
+}
+
+async fn main() {
+    let l = match bind("127.0.0.1:0") {
+        Ok(l) => l
+        Err(e) => panic("bind: ${e.message}")
+    }
+    let port = match l.local_port() {
+        Ok(p) => p
+        Err(e) => panic("local_port: ${e.message}")
+    }
+    let _ = spawn(serve(l))
+    let at = |path: String| "http://127.0.0.1:${port}${path}"
+    let length = ["content-length"]
+
+    // The three framings.
+    println(shown("length", get(at("/length")).await, length))
+    println(shown("chunked", get(at("/chunked")).await, ["content-length", "x-trailer"]))
+    println(shown("chunked, LF alone", get(at("/chunked-lf")).await, length))
+    println(shown("chunked last", get(at("/chunked-last")).await, length))
+    println(shown("close", get(at("/close")).await, ["content-length", "content-type"]))
+    println(shown("chunked not last", get(at("/close-te")).await, length))
+
+    // Interim responses, and the answers with no body.
+    println(shown("100 and 103", get(at("/continue")).await, ["content-length", "link"]))
+    println(shown("101", get(at("/switch")).await, length))
+    println(shown("204", get(at("/204")).await, length))
+    println(shown("304", get(at("/304")).await, length))
+    println(shown("head", ClientRequest::new(Head, at("/head")).send().await, length))
+
+    // Headers joined, the last cookie kept, hop-by-hop fields removed.
+    println(shown("joined", get(at("/joined")).await, ["x-multi", "set-cookie", "x-tab"]))
+    let hop = ["connection", "keep-alive", "transfer-encoding", "content-length", "x-kept"]
+    println(shown("hop-by-hop", get(at("/hop")).await, hop))
+
+    // What the client cannot read.
+    for path in [
+        "/dup-length",
+        "/bad-length",
+        "/neg-length",
+        "/long-length",
+        "/bad-chunk",
+        "/long-chunk",
+        "/chunk-no-end",
+        "/long-size-line",
+        "/short-length",
+        "/short-chunked",
+        "/short-head",
+        "/garbage",
+        "/huge-head",
+        "/huge-trailers",
+        "/many-headers",
+        "/not-utf8",
+    ] {
+        println(shown(path, get(at(path)).await, length))
+    }
+
+    // A head of 60,000 bytes with a body of 100,000: the body's bytes do not
+    // count against the head's 65,536. Written at once, the first read holds
+    // the whole head; written in two parts 100 ms apart, the client holds
+    // more than 65,536 bytes, body and all, before the head is whole, and
+    // only the first 65,536 go to the parser.
+    match get(at("/big-head")).await {
+        Ok(r) => println("big head: ${r.status} body ${r.body.len()}")
+        Err(e) => println("big head: ${kind_name(e.kind)} ${e.message}")
+    }
+    match get(at("/huge-ok-split")).await {
+        Ok(r) => println("/huge-ok-split: ${r.status} body ${r.body.len()}")
+        Err(e) => println("/huge-ok-split: ${kind_name(e.kind)} ${e.message}")
+    }
+
+    // A body over `max_body_bytes`, under each framing.
+    for path in ["/over-length", "/over-chunked", "/over-close"] {
+        let r = ClientRequest::new(Get, at(path)).max_body_bytes(50).send().await
+        println(shown(path, r, length))
+    }
+    exit(0)
+}
diff --git a/tests/runtime/http_client_framing.stdout b/tests/runtime/http_client_framing.stdout
new file mode 100644
index 00000000..b3eecada
--- /dev/null
+++ b/tests/runtime/http_client_framing.stdout
@@ -0,0 +1,34 @@
+length: 200 [hello] content-length=5
+chunked: 200 [Wikipedia] content-length=9 x-trailer=-
+chunked, LF alone: 200 [abc0123456789] content-length=13
+chunked last: 200 [z] content-length=1
+close: 200 [all of it] content-length=9 content-type=text/plain
+chunked not last: 200 [raw bytes] content-length=9
+100 and 103: 200 [ok] content-length=2 link=-
+101: BadResponse 101 Switching Protocols was not asked for
+204: 204 [] content-length=0
+304: 304 [] content-length=5
+head: 200 [] content-length=5
+joined: 200 [] x-multi=a, b, c set-cookie=b=2 x-tab=v
+hop-by-hop: 200 [hi] connection=- keep-alive=- transfer-encoding=- content-length=2 x-kept=yes
+/dup-length: BadResponse duplicate Content-Length header
+/bad-length: BadResponse content-length is not a whole number written in digits
+/neg-length: BadResponse content-length is not a whole number written in digits
+/long-length: BadResponse content-length is not a whole number written in digits
+/bad-chunk: BadResponse malformed chunked body
+/long-chunk: BadResponse malformed chunked body
+/chunk-no-end: BadResponse malformed chunked body
+/long-size-line: BadResponse malformed chunked body
+/short-length: Transport connection closed mid-body
+/short-chunked: Transport connection closed mid-body
+/short-head: Transport connection closed mid-head
+/garbage: BadResponse the response's head is malformed
+/huge-head: HeadTooLarge the response's head is longer than 65536 bytes
+/huge-trailers: HeadTooLarge the response's trailers are longer than 65536 bytes
+/many-headers: TooManyHeaders the response has more than 100 headers
+/not-utf8: InvalidUtf8 header value is not valid UTF-8
+big head: 200 body 100000
+/huge-ok-split: 200 body 100000
+/over-length: BodyTooLarge the response's body is longer than 50 bytes
+/over-chunked: BodyTooLarge the response's body is longer than 50 bytes
+/over-close: BodyTooLarge the response's body is longer than 50 bytes
diff --git a/tests/runtime/http_client_large.nova b/tests/runtime/http_client_large.nova
new file mode 100644
index 00000000..f5a277ff
--- /dev/null
+++ b/tests/runtime/http_client_large.nova
@@ -0,0 +1,138 @@
+// `std/http`'s client reading large bodies (6.5a spec §3.3.4, §6 item 4; §5
+// item 1): a server in this program, on a port it bound itself, sends the
+// same body of 16 MiB three ways, with `content-length`, chunked in 4 KiB
+// chunks, and to the connection's close, and the client, with a
+// `max_body_bytes` above it, reads each whole, the same bytes, within a
+// bound. The pieces a body arrives in are joined pairwise, so its bytes are
+// copied a few times; joined one by one, a piece at a time onto the whole,
+// the chunked body's 4,096 pieces copy about 32 GB. The size and the bound
+// were chosen in 6.5a's prototype on Linux: each body took under 0.2 s,
+// about a twenty-fifth of the bound, and the chunked one, joined one by one,
+// 15 to 18 s, three times the bound. The time is printed only as `bounded
+// true`. Run without GC stress: it allocates hundreds of megabytes. No host
+// but `127.0.0.1` is named. The server serves until the program ends, so it
+// ends with `exit`.
+
+// The body: `BLOCKS` blocks of 4,096 bytes, each starting with its number.
+const BLOCKS: Int = 4096
+
+const BLOCK: Int = 4096
+
+// The most each body may take to arrive, in milliseconds.
+const BOUND_MS: Int = 5000
+
+// What the server writes for each path.
+record Wires { length: Bytes, chunked: Bytes, close: Bytes }
+
+// Block `i`: its number and a bar, then filler, 4,096 bytes in all.
+fn block(i: Int, filler: Bytes) -> Bytes {
+    let mark = bytes_from_string("${i}|")
+    mark.concat(filler.slice(0, BLOCK - mark.len()))
+}
+
+// `parts` joined pairwise, so each byte is copied once per level.
+fn joined(parts: [Bytes]) -> Bytes {
+    if parts.len() == 0 { return bytes_from_string("") }
+    let mut level = parts
+    while level.len() > 1 {
+        let mut next = [level[0]; (level.len() + 1) / 2]
+        let mut i = 0
+        while i < next.len() {
+            next[i] = if 2 * i + 1 < level.len() {
+                level[2 * i].concat(level[2 * i + 1])
+            } else {
+                level[2 * i]
+            }
+            i = i + 1
+        }
+        level = next
+    }
+    level[0]
+}
+
+// One connection: the request read, its path's bytes written, the
+// connection closed.
+async fn answer(conn: TcpStream, wires: Wires) {
+    match read_request(conn, Limits::default()).await {
+        Ok(req) => {
+            let wire = if req.path == "/length" {
+                wires.length
+            } else if req.path == "/chunked" {
+                wires.chunked
+            } else {
+                wires.close
+            }
+            let mut sent = 0
+            let mut writing = true
+            while writing && sent < wire.len() {
+                match conn.write(wire.slice(sent, wire.len())).await {
+                    Ok(n) => { if n <= 0 { writing = false } else { sent = sent + n } }
+                    Err(_) => writing = false
+                }
+            }
+        }
+        Err(_) => {}
+    }
+    let _ = conn.close().await
+}
+
+async fn serve(l: TcpListener, wires: Wires) {
+    let mut open = true
+    while open {
+        match l.accept().await {
+            Ok(conn) => { let _ = spawn(answer(conn, wires)) }
+            Err(_) => open = false
+        }
+    }
+}
+
+async fn main() {
+    let filler = bytes_from_string("abcdefghijklmnopqrstuvwxyz0123456789".repeat(114))
+    let mut blocks = [filler; BLOCKS]
+    let mut chunks = [filler; BLOCKS + 1]
+    let mut i = 0
+    while i < BLOCKS {
+        blocks[i] = block(i, filler)
+        chunks[i] = bytes_from_string("1000\r\n")
+            .concat(blocks[i])
+            .concat(bytes_from_string("\r\n"))
+        i = i + 1
+    }
+    chunks[BLOCKS] = bytes_from_string("0\r\n\r\n")
+    let body = joined(blocks)
+    let ok = "HTTP/1.1 200 OK\r\n"
+    let wires = Wires {
+        length: bytes_from_string("${ok}content-length: ${body.len()}\r\n\r\n").concat(body),
+        chunked: bytes_from_string("${ok}transfer-encoding: chunked\r\n\r\n").concat(
+            joined(chunks),
+        ),
+        close: bytes_from_string("${ok}\r\n").concat(body),
+    }
+
+    let l = match bind("127.0.0.1:0") {
+        Ok(l) => l
+        Err(e) => panic("bind: ${e.message}")
+    }
+    let port = match l.local_port() {
+        Ok(p) => p
+        Err(e) => panic("local_port: ${e.message}")
+    }
+    let _ = spawn(serve(l, wires))
+    println("body ${body.len()} bytes")
+    for path in ["/length", "/chunked", "/close"] {
+        let started = Instant::now()
+        let r = ClientRequest::new(Get, "http://127.0.0.1:${port}${path}")
+            .max_body_bytes(4 * body.len())
+            .timeout_ms(120000)
+            .send().await
+        let ms = started.elapsed().as_millis()
+        match r {
+            Ok(resp) => {
+                let same = resp.body.eq(body)
+                println("${path}: ${resp.status} same ${same} bounded ${ms <= BOUND_MS}")
+            }
+            Err(e) => println("${path}: ${e.message}")
+        }
+    }
+    exit(0)
+}
diff --git a/tests/runtime/http_client_large.stdout b/tests/runtime/http_client_large.stdout
new file mode 100644
index 00000000..0c016050
--- /dev/null
+++ b/tests/runtime/http_client_large.stdout
@@ -0,0 +1,4 @@
+body 16777216 bytes
+/length: 200 same true bounded true
+/chunked: 200 same true bounded true
+/close: 200 same true bounded true
diff --git a/tests/runtime/http_client_timeouts.nova b/tests/runtime/http_client_timeouts.nova
new file mode 100644
index 00000000..d18b7421
--- /dev/null
+++ b/tests/runtime/http_client_timeouts.nova
@@ -0,0 +1,109 @@
+// `std/http`'s client under its one deadline (6.5a spec §3.3.6, §3.5; §5
+// item 1): a server in this program, on a port it bound itself, that accepts
+// and never answers, one that sends part of a head and stops, and one whose
+// body trickles in a byte at a time past the deadline. Each request, sent
+// with `timeout_ms(300)`, ends as `Timeout`. The time each took is checked
+// against wide bounds, not met early and well within a slow machine's, and
+// printed only as `bounded true`. Each server holds its connection for 15
+// seconds and then closes it, so a client that waited without a deadline
+// would get another error, after far longer. No host but `127.0.0.1` is
+// named. The server serves until the program ends, so it ends with `exit`.
+
+// How long each server holds its connection before it closes it.
+const HOLD_MS: Int = 15000
+
+// The client's deadline, and the most a request may take on a slow machine.
+const DEADLINE_MS: Int = 300
+
+const BOUND_MS: Int = 10000
+
+// One connection, after its request: nothing, part of a head, or a body a
+// byte at a time; then, at the latest after `HOLD_MS`, closed.
+async fn answer(conn: TcpStream) {
+    let started = Instant::now()
+    match read_request(conn, Limits::default()).await {
+        Ok(req) => {
+            if req.path == "/part" {
+                let _ = conn.write(bytes_from_string("HTTP/1.1 200 OK\r\ncontent-")).await
+            }
+            if req.path == "/trickle" {
+                let head = "HTTP/1.1 200 OK\r\ncontent-length: 100\r\n\r\n"
+                let _ = conn.write(bytes_from_string(head)).await
+                let mut sent = 0
+                while sent < 100 && started.elapsed().as_millis() < HOLD_MS {
+                    sleep(Duration::from_millis(100)).await
+                    match conn.write(bytes_from_string("x")).await {
+                        Ok(_) => sent = sent + 1
+                        Err(_) => sent = 100
+                    }
+                }
+            }
+        }
+        Err(_) => {}
+    }
+    let left = HOLD_MS - started.elapsed().as_millis()
+    if left > 0 { sleep(Duration::from_millis(left)).await }
+    let _ = conn.close().await
+}
+
+async fn serve(l: TcpListener) {
+    let mut open = true
+    while open {
+        match l.accept().await {
+            Ok(conn) => { let _ = spawn(answer(conn)) }
+            Err(_) => open = false
+        }
+    }
+}
+
+// The name of each kind, as a match on all seventeen writes it.
+fn kind_name(k: HttpErrorKind) -> String {
+    match k {
+        HeadTooLarge => "HeadTooLarge"
+        TooManyHeaders => "TooManyHeaders"
+        BadRequestLine => "BadRequestLine"
+        BadHeader => "BadHeader"
+        BadNewline => "BadNewline"
+        IncompleteHeadFields => "IncompleteHeadFields"
+        SliceOutOfBuffer => "SliceOutOfBuffer"
+        InvalidUtf8 => "InvalidUtf8"
+        BodyTooLarge => "BodyTooLarge"
+        Transport => "Transport"
+        InvalidUrl => "InvalidUrl"
+        Resolve => "Resolve"
+        Connect => "Connect"
+        Timeout => "Timeout"
+        Tls => "Tls"
+        TooManyRedirects => "TooManyRedirects"
+        BadResponse => "BadResponse"
+    }
+}
+
+// `path` asked for under the deadline: the result's kind and message, and
+// whether it took at least the deadline and at most `BOUND_MS`.
+async fn timed(label: String, url: String) {
+    let started = Instant::now()
+    let r = ClientRequest::new(Get, url).timeout_ms(DEADLINE_MS).send().await
+    let ms = started.elapsed().as_millis()
+    let bounded = ms >= DEADLINE_MS && ms <= BOUND_MS
+    match r {
+        Ok(resp) => println("${label}: ${resp.status} bounded ${bounded}")
+        Err(e) => println("${label}: ${kind_name(e.kind)} ${e.message} bounded ${bounded}")
+    }
+}
+
+async fn main() {
+    let l = match bind("127.0.0.1:0") {
+        Ok(l) => l
+        Err(e) => panic("bind: ${e.message}")
+    }
+    let port = match l.local_port() {
+        Ok(p) => p
+        Err(e) => panic("local_port: ${e.message}")
+    }
+    let _ = spawn(serve(l))
+    timed("never answers", "http://127.0.0.1:${port}/never").await
+    timed("part of a head", "http://127.0.0.1:${port}/part").await
+    timed("a trickling body", "http://127.0.0.1:${port}/trickle").await
+    exit(0)
+}
diff --git a/tests/runtime/http_client_timeouts.stdout b/tests/runtime/http_client_timeouts.stdout
new file mode 100644
index 00000000..b58f7828
--- /dev/null
+++ b/tests/runtime/http_client_timeouts.stdout
@@ -0,0 +1,3 @@
+never answers: Timeout the request took longer than 300 ms bounded true
+part of a head: Timeout the request took longer than 300 ms bounded true
+a trickling body: Timeout the request took longer than 300 ms bounded true
diff --git a/tests/runtime/http_keepalive.nova b/tests/runtime/http_keepalive.nova
index 85ce44f7..db05442e 100644
--- a/tests/runtime/http_keepalive.nova
+++ b/tests/runtime/http_keepalive.nova
@@ -208,5 +208,12 @@ fn kind_name(k: HttpErrorKind) -> String {
         InvalidUtf8 => "InvalidUtf8"
         BodyTooLarge => "BodyTooLarge"
         Transport => "Transport"
+        InvalidUrl => "InvalidUrl"
+        Resolve => "Resolve"
+        Connect => "Connect"
+        Timeout => "Timeout"
+        Tls => "Tls"
+        TooManyRedirects => "TooManyRedirects"
+        BadResponse => "BadResponse"
     }
 }
diff --git a/tests/runtime/http_limits.nova b/tests/runtime/http_limits.nova
index 5182c721..991c3b4c 100644
--- a/tests/runtime/http_limits.nova
+++ b/tests/runtime/http_limits.nova
@@ -70,5 +70,12 @@ fn kind_name(k: HttpErrorKind) -> String {
         InvalidUtf8 => "InvalidUtf8"
         BodyTooLarge => "BodyTooLarge"
         Transport => "Transport"
+        InvalidUrl => "InvalidUrl"
+        Resolve => "Resolve"
+        Connect => "Connect"
+        Timeout => "Timeout"
+        Tls => "Tls"
+        TooManyRedirects => "TooManyRedirects"
+        BadResponse => "BadResponse"
     }
 }
diff --git a/tests/runtime/http_malformed.nova b/tests/runtime/http_malformed.nova
index 3a87a435..3c7ab99b 100644
--- a/tests/runtime/http_malformed.nova
+++ b/tests/runtime/http_malformed.nova
@@ -61,6 +61,13 @@ fn kind_name(k: HttpErrorKind) -> String {
         InvalidUtf8 => "InvalidUtf8"
         BodyTooLarge => "BodyTooLarge"
         Transport => "Transport"
+        InvalidUrl => "InvalidUrl"
+        Resolve => "Resolve"
+        Connect => "Connect"
+        Timeout => "Timeout"
+        Tls => "Tls"
+        TooManyRedirects => "TooManyRedirects"
+        BadResponse => "BadResponse"
     }
 }
 
````

- [ ] **Step 3: The code.** `patch_block t4-code` (the block below).

<!-- patch t4-code -->
````diff
diff --git a/std/http/lib.nova b/std/http/lib.nova
index cf5fb897..4694a09e 100644
--- a/std/http/lib.nova
+++ b/std/http/lib.nova
@@ -1,5 +1,6 @@
-//! An HTTP/1.1 server: requests read and parsed, responses built and written,
-//! and a router that sends each request to a handler by its method and path.
+//! An HTTP/1.1 server and client: requests read and parsed, responses built
+//! and written, a router that sends each request to a handler by its method
+//! and path, and a client that sends requests over plain HTTP.
 //!
 //! `Server` is the simple way in: give it a handler for each method and path
 //! pattern with `get`, `post`, `put`, `delete` or `route`, and one for every
@@ -11,19 +12,28 @@
 //! `query`, `form` and `cookies` read what a browser sends, and `Response`'s
 //! `html`, `redirect` and `with_cookie` build what it is sent back.
 //! `read_request`, `write_response` and `parse_request_head` are the
-//! parts underneath, for serving a `std/net` `TcpStream` yourself. There is
-//! no HTTP client. Every module sees these names without an import, and a
-//! module's own definition of one of them shadows the one here.
+//! parts underneath, for serving a `std/net` `TcpStream` yourself.
+//!
+//! The client sends a request and returns the server's `Response`: `get`
+//! and `post` send the common ones, and a `ClientRequest` any other, with
+//! headers of its own, a deadline and a limit on the body. A response of any
+//! status is `Ok`; an `HttpError` says why no response came that the client
+//! could read. It speaks plain HTTP only: an `https` URL is refused. Every
+//! module sees these names without an import, and a module's own definition
+//! of one of them shadows the one here.
 //!
 //! Only `Content-Length` says how long a request's body is: chunked transfer
-//! encoding is not supported, and a chunked request's body is misread as the
-//! next request. A request's header names are lower-cased, since HTTP
-//! ignores their case, and the order of a response's headers on the wire can
-//! change from one run of a program to the next.
+//! encoding is not supported in a request, and a chunked request's body is
+//! misread as the next request. The client reads a response's body by its
+//! `content-length`, as chunks, or to the connection's close. A request's
+//! header names are lower-cased, since HTTP ignores their case, and the order
+//! of a response's headers on the wire can change from one run of a program
+//! to the next.
 //!
 //! `Server::listen` serves until the process is stopped, so this example
 //! has the server `dispatch` requests parsed from bytes, with no socket,
-//! awaiting each response:
+//! awaiting each response; then the client `get`s from a server that answers
+//! one request on the loopback address:
 //!
 //! ```
 //! async fn hello(req: Request) -> Response {
@@ -53,16 +63,33 @@
 //!     let post = bytes_from_string("GET /posts/7?tab=2 HTTP/1.1\r\n\r\n")
 //!     let shown = app.dispatch(parse_request_head(post, Limits::default()).unwrap().unwrap()).await
 //!     assert_eq(shown.body.to_string().unwrap(), "post 7")
+//!
+//!     // The client, against a server that answers one request.
+//!     let listener = bind("127.0.0.1:0").unwrap()
+//!     let server = spawn(serve_one(listener, app))
+//!     let got = get("http://127.0.0.1:${listener.local_port().unwrap()}/hello").await.unwrap()
+//!     assert_eq(got.status, 200)
+//!     assert_eq(got.body.to_string().unwrap(), "hi")
+//!     server.join().await
+//!     listener.close().await.unwrap()
+//! }
+//!
+//! // One request read from `listener`, answered by `app`.
+//! async fn serve_one(listener: TcpListener, app: Server) {
+//!     let conn = listener.accept().await.unwrap()
+//!     let req = read_request(conn, Limits::default()).await.unwrap()
+//!     write_response(conn, app.dispatch(req).await).await.unwrap()
+//!     conn.close().await.unwrap()
 //! }
 //! ```
 
-// Nova standard library -- HTTP/1.1, server side.
+// Nova standard library -- HTTP/1.1, server and client.
 //
 // Compiled as an implicit module and glob-imported into every user module, so
 // these names need no `import` (see docs/adr/0004-stdlib-compile-model.md).
 // The transport is `std/net`. Parsing and serialising never open a socket;
-// `Server::listen`, at the end of this file, binds one and is the only code
-// here that does.
+// `Server::listen` binds one, and the client, at the end of this file,
+// connects one for each request it sends.
 //
 // **What ships, against `nova-spec/20-STDLIB.md` section 6.** That section
 // specifies a router over `pub type Handler = async fn(Request) -> Response`.
@@ -78,7 +105,9 @@
 // function. Routes by method, `:name` parameters
 // (`req.params`), `405`, and the form, query and cookie readers shipped in
 // Phase 4.7 (docs/superpowers/specs/2026-10-21-phase-4-7-fullstack-blog-design.md
-// §3); there is no client. `Server::listen` shuts down gracefully on SIGTERM or SIGINT
+// §3). The client, `get`, `post` and `ClientRequest`, over plain HTTP, is
+// 6.5a's (that spec's §3.2 and §3.3), at the end of this file; `https` waits
+// for 6.5b. `Server::listen` shuts down gracefully on SIGTERM or SIGINT
 // (Ctrl+Break or Ctrl+C on Windows); see its own comment and
 // docs/adr/0022-process-shutdown-signals.md. See also
 // docs/adr/0019-offset-table-intrinsic-boundary.md and section 6's own dated
@@ -166,20 +195,32 @@ pub type Method =
 // `InvalidUtf8`, `BodyTooLarge` and `Transport` have no runtime counterpart
 // and no `ERR_*` code: `std/http` reports all three itself, so none of them
 // needs to stay in sync with the intrinsic's own numbering the way the first
-// seven do.
-/// Why reading or parsing a request failed.
+// seven do. Nor do the client's seven, appended after `Transport` in 6.5a
+// (spec docs/superpowers/specs/2026-12-08-phase-6-5a-the-http-client-and-handlers-that-await-design.md
+// §3.5): the client maps `http_parse_response`'s codes 1 and 2 to the first
+// two kinds and every other code to `BadResponse` itself. The deadline's kind
+// is `Timeout`, not `TimedOut`, which is `std/io`'s `IoErrorKind`'s in every
+// module, this one included, so no two std types share a variant name.
+/// Why reading or parsing a request failed, or why a request the client sent
+/// got no response it could read.
 pub type HttpErrorKind =
     /// The request head is too long: longer than the `max_head_bytes` of the
-    /// `Limits` given, or than 8,192 bytes, whatever the limit.
+    /// `Limits` given, or than 8,192 bytes, whatever the limit. For the
+    /// client, a response's head, or its chunked body's trailers, is longer
+    /// than 65,536 bytes.
     | HeadTooLarge
     /// The request head has more headers than the `max_header_count` of the
-    /// `Limits` given, or more than 100, whatever the limit.
+    /// `Limits` given, or more than 100, whatever the limit. For the client,
+    /// a response's head has more than 100 headers.
     | TooManyHeaders
     /// The request line is malformed: its method, target or version is not
-    /// valid, or the version is not `HTTP/1.0` or `HTTP/1.1`.
+    /// valid, or the version is not `HTTP/1.0` or `HTTP/1.1`. For the
+    /// client, the method of the request it was to send is not an HTTP token.
     | BadRequestLine
     /// A header line is malformed, or `Content-Length` appears twice or is
-    /// not a whole number written in digits.
+    /// not a whole number written in digits. For the client, a header the
+    /// request was to send has a name that is not an HTTP token, or a value
+    /// holding a carriage return, a line feed or a NUL.
     | BadHeader
     /// A line ends badly, as with a carriage return not followed by a line
     /// feed.
@@ -190,22 +231,53 @@ pub type HttpErrorKind =
     /// Part of a parsed head lay outside the bytes given, which the parser
     /// is not expected to do.
     | SliceOutOfBuffer
-    /// A header's value is not valid UTF-8.
+    /// A header's value is not valid UTF-8, in a request or, for the
+    /// client, in a response.
     | InvalidUtf8
     /// `Content-Length` is more than the `max_body_bytes` of the `Limits`
-    /// given.
+    /// given. For the client, a response's body is longer than the
+    /// request's `max_body_bytes`.
     | BodyTooLarge
     /// Reading from the connection failed, or the connection closed before
-    /// the request was complete.
+    /// the request was complete. For the client, writing the request or
+    /// reading the response failed, or the connection closed before the
+    /// response was complete.
     | Transport
-
-/// The error `read_request` and `parse_request_head` return.
+    /// The client was given a URL it cannot read: not `http` or `https`, no
+    /// host, a host that is not a name or an address, user information, a
+    /// bad port, or a character that is not visible ASCII.
+    | InvalidUrl
+    /// The client could not look the URL's host up.
+    | Resolve
+    /// The client could not connect to the URL's host: no address it has
+    /// took the connection.
+    | Connect
+    /// The request's deadline passed before its response had arrived whole.
+    | Timeout
+    /// TLS failed. The client does not support `https` yet, and refuses an
+    /// `https` URL with this kind.
+    | Tls
+    /// More redirects came than the request's `max_redirects` allows. The
+    /// client does not follow redirects yet, so it does not return this kind.
+    | TooManyRedirects
+    /// A response the client cannot read: a malformed head, a
+    /// `101 Switching Protocols`, a bad `content-length` or a malformed
+    /// chunked body.
+    | BadResponse
+
+/// The error `read_request`, `parse_request_head` and the client return.
 pub record HttpError {
     /// What went wrong.
     pub kind: HttpErrorKind,
     /// A short description, such as `duplicate Content-Length header`. For a
     /// `Transport` error it is the connection's own error message, or
-    /// `connection closed mid-head` or `connection closed mid-body`.
+    /// `connection closed mid-head` or `connection closed mid-body`. The
+    /// client's say what failed: `invalid URL: ` and what is wrong with it,
+    /// the runtime's `cannot look up <host>: ` and why, `cannot connect to
+    /// <host>:<port>: ` and why, `the request took longer than <ms> ms`,
+    /// `https is not supported yet`, or what the response got wrong, such as
+    /// `malformed chunked body`. None holds more of the URL than its host
+    /// and port.
     pub message: String,
 }
 
@@ -752,12 +824,21 @@ fn method_from(token: String) -> Method {
 /// ones, and each sets `content-length`. A response built by hand should set
 /// it too: `Server` keeps the connection open after a response, so without it
 /// a client cannot tell where the body ends.
+///
+/// The client returns one for each response it reads, as
+/// `ClientRequest::send` says: its header names lower-cased, a repeated
+/// header's values joined, `connection`, `keep-alive` and
+/// `transfer-encoding` removed and `content-length` set to its body's
+/// length, except in the answer to a `HEAD` and in a `304`, where it is kept
+/// as sent, so that a handler can return it as it is; its `cookies` are
+/// empty.
 pub record Response {
     /// The status code, such as 200 or 404. It is written as given, without
     /// a check.
     pub status: Int,
     /// The headers, by name. Each name is written as given, and their order
-    /// on the wire can change from one run of a program to the next.
+    /// on the wire can change from one run of a program to the next. In a
+    /// response from the client, each name is lower-cased.
     pub headers: Map<String, String>,
     /// The body.
     pub body: Bytes,
@@ -873,8 +954,10 @@ impl Response {
 
     // `200 OK` carrying `v` as JSON text, with `content-type` and
     // `content-length` set. It takes the name section 6 gives a client-side
-    // decoder (`json<T: FromJson>(self)`): there is no client, and one type
-    // cannot have both, so the constructor has it.
+    // decoder (`json<T: FromJson>(self)`): it came first, and one type cannot
+    // have both, so the client's decoder is `json_body` below (spec
+    // docs/superpowers/specs/2026-12-08-phase-6-5a-the-http-client-and-handlers-that-await-design.md
+    // §3.2).
     /// Returns a `200 OK` response carrying `v` as JSON text, as `stringify`
     /// writes it, with `content-type` set to `application/json` and
     /// `content-length` set.
@@ -889,6 +972,48 @@ impl Response {
         Response { status: 200, headers: h, body: body, cookies: [] }
     }
 
+    // `parse` of the body, as the client's `Response` carries it. A
+    // `JsonValue`, not section 6's `json<T: FromJson>`: `FromJson` has impls
+    // for four scalar types only (spec §3.2, H6).
+    /// Returns the body parsed as JSON.
+    ///
+    /// The body is read as UTF-8 and parsed as `parse` parses text; a body
+    /// that is not UTF-8 is a `JsonError` whose `msg` is `the body is not
+    /// valid UTF-8`, at 0. The `content-type` header is not looked at.
+    ///
+    /// A response from a server this example starts on the loopback address:
+    ///
+    /// ```
+    /// async fn serve_one(listener: TcpListener) {
+    ///     let conn = listener.accept().await.unwrap()
+    ///     let _ = read_request(conn, Limits::default()).await.unwrap()
+    ///     write_response(conn, Response::text(200, "[1, \"two\", null]")).await.unwrap()
+    ///     conn.close().await.unwrap()
+    /// }
+    ///
+    /// async fn main() {
+    ///     let listener = bind("127.0.0.1:0").unwrap()
+    ///     let server = spawn(serve_one(listener))
+    ///     let resp = get("http://127.0.0.1:${listener.local_port().unwrap()}/").await.unwrap()
+    ///     assert_eq(stringify(resp.json_body().unwrap()), "[1,\"two\",null]")
+    ///     server.join().await
+    ///     listener.close().await.unwrap()
+    ///
+    ///     // Bytes that are not UTF-8 are not JSON.
+    ///     let odd = Response::ok(bytes_from_ints([255]))
+    ///     match odd.json_body() {
+    ///         Ok(_) => assert(false, "not JSON")
+    ///         Err(e) => assert_eq(e.msg, "the body is not valid UTF-8")
+    ///     }
+    /// }
+    /// ```
+    pub fn json_body(self) -> Result<JsonValue, JsonError> {
+        match self.body.to_string() {
+            Some(text) => parse(text)
+            None => Err(JsonError { msg: "the body is not valid UTF-8", at: 0 })
+        }
+    }
+
     // The response as it goes on the wire.
     //
     // No intrinsic backs this: a response is a status line, a header block and
@@ -2183,3 +2308,995 @@ fn holds(names: Vec<String>, name: String) -> Bool {
     }
     false
 }
+
+// ---------------------------------------------------------------------------
+// The client: `get`, `post` and `ClientRequest`, over plain HTTP (spec
+// docs/superpowers/specs/2026-12-08-phase-6-5a-the-http-client-and-handlers-that-await-design.md
+// §3.2, §3.3).
+//
+// One connection per request, `connection: close` sent and the connection
+// closed after the response, on every path, success or error. One deadline
+// covers the whole exchange, from `send`'s start to the body's end, and each
+// wait gets what is left of it: the connect through `net_connect_timeout`,
+// which closes its own socket at the deadline (spec §3.4.4), the write under
+// `std/time`'s `timeout`, and each read through `read_timeout`. So no wait
+// of the client is without a deadline. The exchange runs in a task of its
+// own, which `send` joins: a caller abandoned under a `timeout`, such as a
+// handler past the server's request deadline, leaves that task to finish by
+// its own deadline and close its socket. A returning `main` waits for it, as
+// for every task (`block_on`); `exit` does not.
+//
+// The response head is parsed by one intrinsic, `http_parse_response`, the
+// request parser's twin (spec §3.3.3), from at most the first 65,536 bytes
+// read, so body bytes read with the head never count against its wall. A
+// body arrives in pieces, kept in a `Vec<Bytes>` and joined once, pairwise,
+// so its bytes are copied about `log2` of the number of pieces times rather
+// than once per piece (spec §3.3.4).
+//
+// **The head is read by re-parsing the bytes read so far after each read,**
+// as `read_request` does, so a server that sends its head a byte at a time
+// costs a parse of up to 65,536 bytes per byte: bounded by the head's wall
+// and the deadline, not engineered around.
+//
+// **Redirects are not followed yet:** a `3xx` comes back as any other
+// response does, whatever `max_redirects` says.
+
+// The defaults of `ClientRequest::new` (H8): a deadline of 30 seconds, a
+// body of 10 MiB, 10 redirects.
+const CLIENT_TIMEOUT_MS: Int = 30000
+
+const CLIENT_MAX_BODY_BYTES: Int = 10485760
+
+const CLIENT_MAX_REDIRECTS: Int = 10
+
+// The response head's wall, the runtime's `RESPONSE_MAX_HEAD_BYTES`, which a
+// chunked body's trailers count against too; the most one read asks for; and
+// the longest chunk-size line read.
+const CLIENT_HEAD_BYTES: Int = 65536
+
+const CLIENT_READ_BYTES: Int = 65536
+
+const CLIENT_SIZE_LINE_BYTES: Int = 4096
+
+/// Sends a `GET` request to `url` and returns the response.
+///
+/// It is `ClientRequest::new(Get, url).send()`, which says what is sent, how
+/// the response is read and what each error means. A response of any status
+/// is `Ok`, a `404` or a `500` among them.
+///
+/// A request to a server this example starts on the loopback address:
+///
+/// ```
+/// async fn serve_one(listener: TcpListener) {
+///     let conn = listener.accept().await.unwrap()
+///     let req = read_request(conn, Limits::default()).await.unwrap()
+///     write_response(conn, Response::text(200, "you asked for ${req.path}")).await.unwrap()
+///     conn.close().await.unwrap()
+/// }
+///
+/// async fn main() {
+///     let listener = bind("127.0.0.1:0").unwrap()
+///     let server = spawn(serve_one(listener))
+///     let url = "http://127.0.0.1:${listener.local_port().unwrap()}/items?page=2"
+///     let resp = get(url).await.unwrap()
+///     assert_eq(resp.status, 200)
+///     assert_eq(resp.body.to_string().unwrap(), "you asked for /items?page=2")
+///     server.join().await
+///     listener.close().await.unwrap()
+/// }
+/// ```
+pub async fn get(url: String) -> Result<Response, HttpError> {
+    ClientRequest::new(Get, url).send().await
+}
+
+/// Sends a `POST` request to `url` carrying `body`, sent as `content_type`,
+/// and returns the response.
+///
+/// It is `ClientRequest::new(Post, url).header("content-type",
+/// content_type).body(body).send()`, which says what is sent, how the
+/// response is read and what each error means.
+///
+/// A form sent to a server this example starts on the loopback address:
+///
+/// ```
+/// async fn serve_one(listener: TcpListener) {
+///     let conn = listener.accept().await.unwrap()
+///     let req = read_request(conn, Limits::default()).await.unwrap()
+///     let name = req.form().get("name").unwrap_or("nobody")
+///     write_response(conn, Response::text(201, "saved ${name}")).await.unwrap()
+///     conn.close().await.unwrap()
+/// }
+///
+/// async fn main() {
+///     let listener = bind("127.0.0.1:0").unwrap()
+///     let server = spawn(serve_one(listener))
+///     let url = "http://127.0.0.1:${listener.local_port().unwrap()}/people"
+///     let form = bytes_from_string("name=Ada+Lovelace")
+///     let resp = post(url, "application/x-www-form-urlencoded", form).await.unwrap()
+///     assert_eq(resp.status, 201)
+///     assert_eq(resp.body.to_string().unwrap(), "saved Ada Lovelace")
+///     server.join().await
+///     listener.close().await.unwrap()
+/// }
+/// ```
+pub async fn post(url: String, content_type: String, body: Bytes) -> Result<Response, HttpError> {
+    ClientRequest::new(Post, url).header("content-type", content_type).body(body).send().await
+}
+
+// A request for `send`. Its fields are private and named apart from its
+// methods (spec §3.2, H5): it is built only by `new` and the builders, each
+// of which returns a copy, so a field added later breaks nothing.
+/// A request for the client to send: a method, a URL, headers and a body,
+/// and the limits it is sent within.
+///
+/// Build one with `ClientRequest::new`, then change it with `header`,
+/// `body`, `timeout_ms`, `max_body_bytes` and `max_redirects`, each of
+/// which returns a copy and leaves the request it is called on as it was, so
+/// calls chain; then `send` it. `get` and `post` build and send the common
+/// ones.
+///
+/// The URL is `http://` or `https://`, a host, which is a name, an IPv4
+/// address or an IPv6 address in brackets, an optional port, and an
+/// optional path and query; a fragment, after `#`, is dropped. Every
+/// character must be visible ASCII, from `!` to `~`: the client encodes
+/// nothing, so a space or a character outside ASCII is refused, and so is
+/// user information, `name:password@`, before the host. Without a port, the
+/// port is 80 for `http`. An `https` URL is refused: TLS is not supported
+/// yet.
+///
+/// The client reads no proxy settings from the environment, such as
+/// `HTTP_PROXY`, and keeps no connection open between requests.
+pub record ClientRequest {
+    method: Method,
+    url: String,
+    fields: Map<String, String>,
+    content: Bytes,
+    deadline_ms: Int,
+    body_limit: Int,
+    redirect_limit: Int,
+}
+
+impl ClientRequest {
+    /// Returns a request for `method` to `url`, with no headers or body of
+    /// its own, under the default limits.
+    ///
+    /// The defaults: the response must arrive within 30,000 milliseconds of
+    /// `send`'s start, its body may be up to 10,485,760 bytes (10 MiB), and
+    /// the limit on redirects is 10. Nothing is checked until `send`.
+    ///
+    /// A request with a header of its own and a deadline, to a server this
+    /// example starts on the loopback address:
+    ///
+    /// ```
+    /// async fn serve_one(listener: TcpListener) {
+    ///     let conn = listener.accept().await.unwrap()
+    ///     let req = read_request(conn, Limits::default()).await.unwrap()
+    ///     let token = req.headers.get("x-token").unwrap_or("none")
+    ///     write_response(conn, Response::text(200, "token ${token}")).await.unwrap()
+    ///     conn.close().await.unwrap()
+    /// }
+    ///
+    /// async fn main() {
+    ///     let listener = bind("127.0.0.1:0").unwrap()
+    ///     let server = spawn(serve_one(listener))
+    ///     let url = "http://127.0.0.1:${listener.local_port().unwrap()}/"
+    ///     let req = ClientRequest::new(Get, url).header("X-Token", "abc").timeout_ms(5000)
+    ///     let resp = req.send().await.unwrap()
+    ///     assert_eq(resp.body.to_string().unwrap(), "token abc") // names are lower-cased
+    ///     server.join().await
+    ///     listener.close().await.unwrap()
+    /// }
+    /// ```
+    pub fn new(method: Method, url: String) -> ClientRequest {
+        ClientRequest {
+            method: method,
+            url: url,
+            fields: Map::new(),
+            content: bytes_from_string(""),
+            deadline_ms: CLIENT_TIMEOUT_MS,
+            body_limit: CLIENT_MAX_BODY_BYTES,
+            redirect_limit: CLIENT_MAX_REDIRECTS,
+        }
+    }
+
+    // The map is copied before the insert, as `Server::route` copies its
+    // routes: a `Map` is shared on assignment, so inserting into `self`'s
+    // would change every request built from the same base.
+    /// Returns a copy of this request that sends the header `name` with
+    /// `value`, in place of any value it gave that name before.
+    ///
+    /// `name` is lower-cased, since HTTP ignores the case of header names. A
+    /// `host` or `user-agent` header is sent in place of the client's own.
+    /// A `content-length`, `transfer-encoding` or `connection` header is not
+    /// sent: the client writes its own. A `name` that is not an HTTP token,
+    /// or a `value` holding a carriage return, a line feed or a NUL, makes
+    /// `send` return a `BadHeader` error naming the header, before anything
+    /// is sent.
+    pub fn header(self, name: String, value: String) -> ClientRequest {
+        let mut fields: Map<String, String> = Map::new()
+        let names = self.fields.keys()
+        let mut i = 0
+        while i < names.len() {
+            match self.fields.get(names[i]) {
+                Some(v) => { let _ = fields.insert(names[i], v) }
+                None => {}
+            }
+            i = i + 1
+        }
+        let _ = fields.insert(name.to_lower(), value)
+        let mut r = copied(self)
+        r.fields = fields
+        r
+    }
+
+    /// Returns a copy of this request that sends `body`.
+    ///
+    /// The client sends it with a `content-length` header giving its length.
+    /// A `POST`, `PUT` or `PATCH` without a body is sent with
+    /// `content-length: 0`.
+    pub fn body(self, body: Bytes) -> ClientRequest {
+        let mut r = copied(self)
+        r.content = body
+        r
+    }
+
+    /// Returns a copy of this request that gives up once `ms` milliseconds
+    /// have passed, from the start of `send` to the end of the response.
+    ///
+    /// The deadline covers connecting, writing the request and reading the
+    /// response, each wait getting what is left of it; once it has passed,
+    /// `send` closes the connection and returns a `Timeout` error. With `ms`
+    /// below 1, `send` returns `Timeout` at once, before it connects.
+    pub fn timeout_ms(self, ms: Int) -> ClientRequest {
+        let mut r = copied(self)
+        r.deadline_ms = ms
+        r
+    }
+
+    /// Returns a copy of this request that refuses a response whose body is
+    /// longer than `n` bytes.
+    ///
+    /// `send` then returns a `BodyTooLarge` error: before reading the body,
+    /// when its `content-length` says it is longer, and otherwise as soon as
+    /// the bytes read pass `n`. A negative `n` is taken as 0. Without a call
+    /// to it, the limit is 10,485,760 bytes (10 MiB).
+    ///
+    /// A server this example starts on the loopback address announces a body
+    /// one byte over that default, and sends none: the client refuses the
+    /// response from its head alone.
+    ///
+    /// ```
+    /// async fn serve_one(listener: TcpListener) {
+    ///     let conn = listener.accept().await.unwrap()
+    ///     let _ = read_request(conn, Limits::default()).await.unwrap()
+    ///     let head = "HTTP/1.1 200 OK\r\ncontent-length: 10485761\r\n\r\n"
+    ///     let _ = conn.write(bytes_from_string(head)).await.unwrap()
+    ///     conn.close().await.unwrap()
+    /// }
+    ///
+    /// async fn main() {
+    ///     let listener = bind("127.0.0.1:0").unwrap()
+    ///     let server = spawn(serve_one(listener))
+    ///     let url = "http://127.0.0.1:${listener.local_port().unwrap()}/"
+    ///     match get(url).await {
+    ///         Ok(_) => assert(false, "a body over the default limit")
+    ///         Err(e) => assert_eq(e.message, "the response's body is longer than 10485760 bytes")
+    ///     }
+    ///     server.join().await
+    ///     listener.close().await.unwrap()
+    /// }
+    /// ```
+    pub fn max_body_bytes(self, n: Int) -> ClientRequest {
+        let mut r = copied(self)
+        r.body_limit = if n < 0 { 0 } else { n }
+        r
+    }
+
+    /// Returns a copy of this request whose limit on redirects is `n`, a
+    /// negative `n` taken as 0.
+    ///
+    /// The client does not follow redirects yet: a redirect, such as a `303
+    /// See Other`, is returned as any other response is, whatever the limit.
+    pub fn max_redirects(self, n: Int) -> ClientRequest {
+        let mut r = copied(self)
+        r.redirect_limit = if n < 0 { 0 } else { n }
+        r
+    }
+
+    // Spawned and joined (spec §3.3.6): see this section's header.
+    /// Sends the request and returns the response.
+    ///
+    /// An `async fn`: the request is sent from a task of its own, which this
+    /// call waits for, and other tasks run meanwhile. Abandoning the call,
+    /// as a `timeout` around it or a server's 10-second request deadline
+    /// does, leaves that task to finish within the request's own deadline
+    /// and close its connection. A `main` that returns waits for that task,
+    /// up to that deadline, before the program ends; `exit` ends the program
+    /// at once. A handler that sends a request should give it a deadline
+    /// under the server's 10 seconds, with `timeout_ms`.
+    ///
+    /// The request goes on one connection, which is closed after the
+    /// response: the request line, then `host` (the URL's host, with its
+    /// port unless it is the scheme's own), `user-agent: nova`,
+    /// `connection: close`, `content-length` when there is a body, and the
+    /// request's own headers, in an order that can change from one run to
+    /// the next, then the body. A host name is looked up on a thread of the
+    /// runtime's, and each address it gives is tried in turn.
+    ///
+    /// A response of any status is `Ok`, a `404` or a `500` among them, and
+    /// a redirect too. Its headers' names are lower-cased, each value
+    /// without the spaces and tabs around it; a name sent more than once has
+    /// its values joined with `", "` in the order they came, except
+    /// `set-cookie`, of which the last is kept; `connection`, `keep-alive`
+    /// and `transfer-encoding` are removed, and `content-length` is set to
+    /// the body's length, except in the answer to a `HEAD` and in a `304`,
+    /// where it is kept as sent. Its `body` is read by `content-length`, as
+    /// chunks, or to the connection's close, and is empty in the answer to a
+    /// `HEAD`, a `204` and a `304`. Its `cookies` are empty: the
+    /// `set-cookie` header is not parsed. Interim responses, such as `100
+    /// Continue`, are skipped.
+    ///
+    /// Returns an `HttpError`, before anything is sent, of kind `Timeout`
+    /// for a deadline below 1, `BadRequestLine` for a method that is not an
+    /// HTTP token, `BadHeader` for a header that cannot be sent, `InvalidUrl`
+    /// for a URL the client cannot read, and `Tls` for an `https` one; then
+    /// `Resolve` if the host cannot be looked up, `Connect` if no address
+    /// takes the connection, `Timeout` once the deadline passes, `Transport`
+    /// if a write or a read fails or the connection closes before the
+    /// response is whole, `HeadTooLarge` or `TooManyHeaders` for a head over
+    /// 65,536 bytes or 100 headers, `InvalidUtf8` for a header value that is
+    /// not UTF-8, `BodyTooLarge` for a body over `max_body_bytes`, and
+    /// `BadResponse` for a response it cannot read.
+    ///
+    /// A request to a server this example starts on the loopback address,
+    /// and one the client refuses:
+    ///
+    /// ```
+    /// async fn serve_one(listener: TcpListener) {
+    ///     let conn = listener.accept().await.unwrap()
+    ///     let req = read_request(conn, Limits::default()).await.unwrap()
+    ///     let agent = req.headers.get("user-agent").unwrap_or("")
+    ///     write_response(conn, Response::text(200, "${req.body.len()} bytes from ${agent}")).await.unwrap()
+    ///     conn.close().await.unwrap()
+    /// }
+    ///
+    /// async fn main() {
+    ///     let listener = bind("127.0.0.1:0").unwrap()
+    ///     let server = spawn(serve_one(listener))
+    ///     let url = "http://127.0.0.1:${listener.local_port().unwrap()}/notes"
+    ///     let req = ClientRequest::new(Put, url).body(bytes_from_string("hello"))
+    ///     let resp = req.send().await.unwrap()
+    ///     assert_eq(resp.body.to_string().unwrap(), "5 bytes from nova")
+    ///     server.join().await
+    ///     listener.close().await.unwrap()
+    ///
+    ///     // A URL with a space in it is refused before anything is sent.
+    ///     let refused = ClientRequest::new(Get, "http://127.0.0.1/a b").send().await
+    ///     match refused {
+    ///         Ok(_) => assert(false, "a space is not visible ASCII")
+    ///         Err(e) => assert_eq(e.message, "invalid URL: a character that is not visible ASCII")
+    ///     }
+    /// }
+    /// ```
+    pub async fn send(self) -> Result<Response, HttpError> { spawn(exchange(self)).join().await }
+}
+
+// A copy of `r`, for a builder to change one field of.
+fn copied(r: ClientRequest) -> ClientRequest {
+    ClientRequest {
+        method: r.method,
+        url: r.url,
+        fields: r.fields,
+        content: r.content,
+        deadline_ms: r.deadline_ms,
+        body_limit: r.body_limit,
+        redirect_limit: r.redirect_limit,
+    }
+}
+
+// A URL as the client reads it (spec §3.3.1): its scheme, lower-cased; its
+// host, lower-cased, an IPv6 address without its brackets; its port; and the
+// target its request line carries.
+record ClientUrl { scheme: String, host: String, port: Int, target: String }
+
+// A response being read: its connection, the bytes read and not yet used,
+// from `at` on, and the deadline, `ms` milliseconds from `started`.
+record Incoming { conn: TcpStream, buf: Bytes, at: Int, ms: Int, started: Instant }
+
+// One request and its response, in the task `send` spawns (spec §3.3.2):
+// the deadline and the request checked, the URL read, the connection made
+// with what is left of the deadline, the exchange, and the connection
+// closed, whatever the exchange's result.
+async fn exchange(r: ClientRequest) -> Result<Response, HttpError> {
+    let started = Instant::now()
+    if r.deadline_ms < 1 { return Err(too_late(r.deadline_ms)) }
+    if !is_token(method_name(r.method)) {
+        return Err(HttpError { kind: BadRequestLine, message: "the method is not an HTTP token" })
+    }
+    let names = r.fields.keys()
+    let mut i = 0
+    while i < names.len() {
+        let name = names[i]
+        if !is_token(name) {
+            let message = "the header name ${name} is not an HTTP token"
+            return Err(HttpError { kind: BadHeader, message: message })
+        }
+        if !all_chars(r.fields.get(name).unwrap_or(""), is_field_char) {
+            let message = "the header ${name} holds a carriage return, a line feed or a NUL"
+            return Err(HttpError { kind: BadHeader, message: message })
+        }
+        i = i + 1
+    }
+    let u = match url_of(r.url) {
+        Ok(u) => u
+        Err(e) => return Err(e)
+    }
+    if u.scheme == "https" {
+        return Err(HttpError { kind: Tls, message: "https is not supported yet" })
+    }
+    let left = r.deadline_ms - started.elapsed().as_millis()
+    if left < 1 { return Err(too_late(r.deadline_ms)) }
+    let addr = "${bracketed(u.host)}:${u.port}"
+    // Straight-line from the await to the slot reads, as `std/net`'s
+    // `connect` is: the status's message and descriptor are the task's.
+    let status = net_connect_timeout(addr, left).await
+    if status != 0 {
+        let why = fs_last_error_message()
+        // `NotFound` is a failed lookup and `TimedOut` the deadline
+        // (`crates/nova-runtime/src/net.rs`); anything else, the connect.
+        if status == 1 { return Err(HttpError { kind: Resolve, message: why }) }
+        if status == 6 { return Err(too_late(r.deadline_ms)) }
+        return Err(HttpError { kind: Connect, message: "cannot connect to ${addr}: ${why}" })
+    }
+    let conn = TcpStream { fd: decode_count(fs_take_bytes()) }
+    let c = Incoming {
+        conn: conn,
+        buf: bytes_from_string(""),
+        at: 0,
+        ms: r.deadline_ms,
+        started: started,
+    }
+    let result = exchanged(r, u, c).await
+    let _ = conn.close().await
+    result
+}
+
+// The request written on `c`'s connection, and its response read.
+async fn exchanged(r: ClientRequest, u: ClientUrl, c: Incoming) -> Result<Response, HttpError> {
+    let left = c.ms - c.started.elapsed().as_millis()
+    if left < 1 { return Err(too_late(c.ms)) }
+    match timeout(Duration::from_millis(left), written(c.conn, request_bytes(r, u))).await {
+        Ok(w) => {
+            match w {
+                Ok(_) => {}
+                Err(e) => return Err(HttpError { kind: Transport, message: e.message })
+            }
+        }
+        Err(_) => return Err(too_late(c.ms))
+    }
+    let head_only = method_name(r.method) == "HEAD"
+    response_of(c, head_only, r.body_limit).await
+}
+
+// The request as it goes on the wire (spec §3.2): the request line, `host`,
+// `user-agent`, `connection: close` and `content-length`, then the request's
+// own headers but those, a blank line, and the body.
+fn request_bytes(r: ClientRequest, u: ClientUrl) -> Bytes {
+    let verb = method_name(r.method)
+    let default_port = if u.scheme == "https" { 443 } else { 80 }
+    let host = if u.port == default_port {
+        bracketed(u.host)
+    } else {
+        "${bracketed(u.host)}:${u.port}"
+    }
+    let mut head = "${verb} ${u.target} HTTP/1.1\r\n"
+    head = "${head}host: ${r.fields.get("host").unwrap_or(host)}\r\n"
+    head = "${head}user-agent: ${r.fields.get("user-agent").unwrap_or("nova")}\r\n"
+    head = "${head}connection: close\r\n"
+    let n = r.content.len()
+    if n > 0 || verb == "POST" || verb == "PUT" || verb == "PATCH" {
+        head = "${head}content-length: ${n}\r\n"
+    }
+    let names = r.fields.keys()
+    let mut i = 0
+    while i < names.len() {
+        let name = names[i]
+        if !is_written_by_the_client(name) {
+            head = "${head}${name}: ${r.fields.get(name).unwrap_or("")}\r\n"
+        }
+        i = i + 1
+    }
+    bytes_from_string("${head}\r\n").concat(r.content)
+}
+
+// Whether the client writes the header `name` itself, so a request's own is
+// not sent: the framing headers, and `host` and `user-agent`, which a
+// request's own replaces in their place.
+fn is_written_by_the_client(name: String) -> Bool {
+    name == "host"
+        || name == "user-agent"
+        || name == "connection"
+        || name == "content-length"
+        || name == "transfer-encoding"
+}
+
+// All of `wire` written to `conn`, as `write_response` writes a response.
+async fn written(conn: TcpStream, wire: Bytes) -> Result<Int, IoError> {
+    let total = wire.len()
+    let mut sent = 0
+    while sent < total {
+        let n = match conn.write(wire.slice(sent, total)).await {
+            Ok(n) => n
+            Err(e) => return Err(e)
+        }
+        if n <= 0 { return Err(IoError { kind: Other, message: "write made no progress" }) }
+        sent = sent + n
+    }
+    Ok(total)
+}
+
+// The response on `c` (spec §3.3.3, §3.3.4): heads read until a final one,
+// an interim `1xx` skipped and a `101` refused; its headers, joined; its
+// body by its framing, none for a `HEAD` (`head_only`), a `204` or a `304`.
+async fn response_of(mut c: Incoming, head_only: Bool, limit: Int) -> Result<Response, HttpError> {
+    let mut t: [Int] = []
+    while t.len() == 0 {
+        let window = head_window(c.buf, CLIENT_HEAD_BYTES)
+        let parsed = http_parse_response(window)
+        if parsed[0] == 0 {
+            let start = parsed[parsed.len() - 1]
+            if parsed[1] == 101 {
+                return Err(bad_response("101 Switching Protocols was not asked for"))
+            }
+            if parsed[1] >= 100 && parsed[1] < 200 {
+                c.buf = c.buf.slice(start, c.buf.len())
+            } else {
+                t = parsed
+            }
+        } else if parsed[0] == 1 {
+            if window.len() >= CLIENT_HEAD_BYTES {
+                let message = "the response's head is longer than 65536 bytes"
+                return Err(HttpError { kind: HeadTooLarge, message: message })
+            }
+            match more(c).await {
+                Ok(got) => {
+                    if !got {
+                        return Err(
+                            HttpError { kind: Transport, message: "connection closed mid-head" },
+                        )
+                    }
+                }
+                Err(e) => return Err(e)
+            }
+        } else if parsed[0] == -1 {
+            let message = "the response's head is longer than 65536 bytes"
+            return Err(HttpError { kind: HeadTooLarge, message: message })
+        } else if parsed[0] == -2 {
+            let message = "the response has more than 100 headers"
+            return Err(HttpError { kind: TooManyHeaders, message: message })
+        } else {
+            return Err(bad_response("the response's head is malformed"))
+        }
+    }
+    let status = t[1]
+    let n = t[2]
+    let mut headers: Map<String, String> = Map::new()
+    let mut lengths = 0
+    let mut i = 0
+    while i < n {
+        let at = 3 + 4 * i
+        let name = text_at(c.buf, t[at], t[at + 1]).to_lower()
+        let mut value = match text_at_utf8(c.buf, t[at + 2], t[at + 3]) {
+            Ok(v) => v
+            Err(e) => return Err(e)
+        }
+        if name == "content-length" { lengths = lengths + 1 }
+        if name != "set-cookie" {
+            match headers.get(name) {
+                Some(before) => value = "${before}, ${value}"
+                None => {}
+            }
+        }
+        let _ = headers.insert(name, value)
+        i = i + 1
+    }
+    c.at = t[3 + 4 * n]
+    let mut body = bytes_from_string("")
+    if !head_only && status != 204 && status != 304 {
+        match framed_body(c, headers, lengths, limit).await {
+            Ok(b) => body = b
+            Err(e) => return Err(e)
+        }
+    }
+    let _ = headers.remove("connection")
+    let _ = headers.remove("keep-alive")
+    let _ = headers.remove("transfer-encoding")
+    if !head_only && status != 304 { let _ = headers.insert("content-length", "${body.len()}") }
+    Ok(Response { status: status, headers: headers, body: body, cookies: [] })
+}
+
+// The body `headers` frame on `c` (spec §3.3.4): chunked when the last
+// coding of `transfer-encoding` is, and to the close for any other coding;
+// else `content-length`'s bytes, seen `lengths` times; else to the close.
+async fn framed_body(
+    c: Incoming,
+    headers: Map<String, String>,
+    lengths: Int,
+    limit: Int,
+) -> Result<Bytes, HttpError> {
+    match headers.get("transfer-encoding") {
+        Some(codings) => {
+            let all = codings.split(",")
+            if all[all.len() - 1].trim().to_lower() == "chunked" {
+                return chunked_body(c, limit).await
+            }
+            return body_to_close(c, limit).await
+        }
+        None => {}
+    }
+    match headers.get("content-length") {
+        Some(v) => {
+            if lengths > 1 { return Err(bad_response("duplicate Content-Length header")) }
+            let want = length_of(v)
+            if want < 0 {
+                return Err(bad_response("content-length is not a whole number written in digits"))
+            }
+            if want > limit { return Err(too_large(limit)) }
+            body_of_length(c, want).await
+        }
+        None => body_to_close(c, limit).await
+    }
+}
+
+// A `content-length`: 1 to 18 digits, or -1.
+fn length_of(v: String) -> Int {
+    let cs = v.chars()
+    if cs.len() == 0 || cs.len() > 18 { return -1 }
+    let mut n = 0
+    let mut i = 0
+    while i < cs.len() {
+        let d = char_digit(cs[i])
+        if d < 0 { return -1 }
+        n = n * 10 + d
+        i = i + 1
+    }
+    n
+}
+
+// `want` bytes, those `c` holds first: the connection closing before them is
+// `Transport`, and bytes after them are left unread.
+async fn body_of_length(c: Incoming, want: Int) -> Result<Bytes, HttpError> {
+    let first = c.buf.slice(c.at, c.buf.len())
+    if first.len() >= want { return Ok(first.slice(0, want)) }
+    let mut pieces: Vec<Bytes> = Vec::new()
+    pieces.push(first)
+    let mut have = first.len()
+    while have < want {
+        let ask = if want - have < CLIENT_READ_BYTES { want - have } else { CLIENT_READ_BYTES }
+        let piece = match read_within(c, ask).await {
+            Ok(b) => b
+            Err(e) => return Err(e)
+        }
+        if piece.len() == 0 { return Err(closed_mid_body()) }
+        pieces.push(piece)
+        have = have + piece.len()
+    }
+    Ok(joined(pieces))
+}
+
+// Every byte to the end of the stream, those `c` holds first, at most
+// `limit` of them.
+async fn body_to_close(c: Incoming, limit: Int) -> Result<Bytes, HttpError> {
+    let first = c.buf.slice(c.at, c.buf.len())
+    if first.len() > limit { return Err(too_large(limit)) }
+    let mut pieces: Vec<Bytes> = Vec::new()
+    pieces.push(first)
+    let mut have = first.len()
+    let mut open = true
+    while open {
+        let piece = match read_within(c, CLIENT_READ_BYTES).await {
+            Ok(b) => b
+            Err(e) => return Err(e)
+        }
+        if piece.len() == 0 {
+            open = false
+        } else {
+            have = have + piece.len()
+            if have > limit { return Err(too_large(limit)) }
+            pieces.push(piece)
+        }
+    }
+    Ok(joined(pieces))
+}
+
+// A chunked body (spec §3.3.4): each chunk-size line, 1 to 15 hex digits
+// and any `;` extensions, which are dropped, then that many bytes and a line
+// end, until the size 0; then the trailers, read to an empty line and
+// dropped, within the head's wall. A line ends with a carriage return and a
+// line feed, or a line feed alone. The sum of the sizes over `limit` is
+// `BodyTooLarge`, before the chunk is read.
+async fn chunked_body(mut c: Incoming, limit: Int) -> Result<Bytes, HttpError> {
+    let malformed = bad_response("malformed chunked body")
+    let mut pieces: Vec<Bytes> = Vec::new()
+    let mut total = 0
+    let mut size = 1
+    while size > 0 {
+        let line = match next_line(c, CLIENT_SIZE_LINE_BYTES, malformed).await {
+            Ok(l) => l
+            Err(e) => return Err(e)
+        }
+        size = chunk_size(line)
+        if size < 0 { return Err(malformed) }
+        if size > 0 {
+            if total + size > limit { return Err(too_large(limit)) }
+            total = total + size
+            let held = c.buf.len() - c.at
+            if held >= size {
+                pieces.push(c.buf.slice(c.at, c.at + size))
+                c.at = c.at + size
+            } else {
+                pieces.push(c.buf.slice(c.at, c.buf.len()))
+                c.buf = bytes_from_string("")
+                c.at = 0
+                let mut need = size - held
+                while need > 0 {
+                    let ask = if need < CLIENT_READ_BYTES { need } else { CLIENT_READ_BYTES }
+                    let piece = match read_within(c, ask).await {
+                        Ok(b) => b
+                        Err(e) => return Err(e)
+                    }
+                    if piece.len() == 0 { return Err(closed_mid_body()) }
+                    pieces.push(piece)
+                    need = need - piece.len()
+                }
+            }
+            match next_line(c, 1, malformed).await {
+                Ok(end) => { if end.len() > 0 { return Err(malformed) } }
+                Err(e) => return Err(e)
+            }
+        }
+    }
+    let over = HttpError {
+        kind: HeadTooLarge,
+        message: "the response's trailers are longer than 65536 bytes",
+    }
+    let mut room = CLIENT_HEAD_BYTES
+    let mut trailing = true
+    while trailing {
+        let line = match next_line(c, room, over).await {
+            Ok(l) => l
+            Err(e) => return Err(e)
+        }
+        if line.len() == 0 { trailing = false } else { room = room - line.len() }
+    }
+    Ok(joined(pieces))
+}
+
+// The size a chunk-size line gives: 1 to 15 hex digits, then nothing, or
+// spaces or tabs and nothing, or a `;` and extensions; otherwise -1.
+fn chunk_size(line: Bytes) -> Int {
+    let mut n = 0
+    let mut i = 0
+    while i < line.len() && hex_value(bytes_at(line, i)) >= 0 {
+        n = n * 16 + hex_value(bytes_at(line, i))
+        i = i + 1
+    }
+    if i == 0 || i > 15 { return -1 }
+    while i < line.len() && (bytes_at(line, i) == 32 || bytes_at(line, i) == 9) { i = i + 1 }
+    if i < line.len() && bytes_at(line, i) != 59 { return -1 }
+    n
+}
+
+// The next line of `c`, without its line end, a line feed and any carriage
+// return before it: `over` once more than `max` bytes have gone without a
+// line feed, and `Transport` if the stream ends first. Each byte is read
+// with `bytes_at`, inside the bounds checked here, since `Bytes::byte_at`'s
+// `Option` would allocate once a byte.
+async fn next_line(mut c: Incoming, max: Int, over: HttpError) -> Result<Bytes, HttpError> {
+    let mut i = c.at
+    while true {
+        if i - c.at > max { return Err(over) }
+        if i >= c.buf.len() {
+            let scanned = i - c.at
+            match more(c).await {
+                Ok(got) => { if !got { return Err(closed_mid_body()) } }
+                Err(e) => return Err(e)
+            }
+            i = c.at + scanned
+        } else if bytes_at(c.buf, i) == 10 {
+            let mut end = i
+            if end > c.at && bytes_at(c.buf, end - 1) == 13 { end = end - 1 }
+            let line = c.buf.slice(c.at, end)
+            c.at = i + 1
+            return Ok(line)
+        } else {
+            i = i + 1
+        }
+    }
+    Err(over)
+}
+
+// Up to 65,536 more bytes for `c`, after those it holds and has not used:
+// `false` at the end of the stream.
+async fn more(mut c: Incoming) -> Result<Bool, HttpError> {
+    let got = match read_within(c, CLIENT_READ_BYTES).await {
+        Ok(b) => b
+        Err(e) => return Err(e)
+    }
+    if got.len() == 0 { return Ok(false) }
+    c.buf = c.buf.slice(c.at, c.buf.len()).concat(got)
+    c.at = 0
+    Ok(true)
+}
+
+// Up to `max` bytes from `c`'s connection within what is left of its
+// deadline: empty at the end of the stream, `Timeout` once the deadline has
+// passed, `Transport` for a read that fails. `read_timeout` keeps its
+// deadline in whole milliseconds of the runtime's clock, from a reading cut
+// to the millisecond, so it can give up up to a millisecond before the time
+// it was given: a `TimedOut` is checked against this exchange's own clock,
+// and the read tried again with what is left, so `Timeout` never comes
+// early.
+async fn read_within(c: Incoming, max: Int) -> Result<Bytes, HttpError> {
+    let mut left = c.ms - c.started.elapsed().as_millis()
+    while left >= 1 {
+        match c.conn.read_timeout(max, left).await {
+            Ok(b) => return Ok(b)
+            Err(e) => {
+                match e.kind {
+                    TimedOut => {}
+                    _ => return Err(HttpError { kind: Transport, message: e.message })
+                }
+            }
+        }
+        left = c.ms - c.started.elapsed().as_millis()
+    }
+    Err(too_late(c.ms))
+}
+
+// `pieces` joined pairwise, so a body of `k` pieces has its bytes copied
+// about `log2 k` times (spec §3.3.4), where joining them one by one onto the
+// whole would copy them about `k / 2` times.
+fn joined(pieces: Vec<Bytes>) -> Bytes {
+    let mut level = pieces.to_array()
+    if level.len() == 0 { return bytes_from_string("") }
+    while level.len() > 1 {
+        let mut next = [level[0]; (level.len() + 1) / 2]
+        let mut i = 0
+        while i < next.len() {
+            if 2 * i + 1 < level.len() {
+                next[i] = level[2 * i].concat(level[2 * i + 1])
+            } else {
+                next[i] = level[2 * i]
+            }
+            i = i + 1
+        }
+        level = next
+    }
+    level[0]
+}
+
+// `url` read by spec §3.3.1's grammar, or the `InvalidUrl` that says why
+// not.
+fn url_of(url: String) -> Result<ClientUrl, HttpError> {
+    if !all_chars(url, is_visible) { return Err(bad_url("a character that is not visible ASCII")) }
+    let scheme_end = match url.index_of("://") {
+        Some(at) => at
+        None => return Err(bad_url("the scheme is not http or https"))
+    }
+    let scheme = url.slice(0, scheme_end).to_lower()
+    if scheme != "http" && scheme != "https" {
+        return Err(bad_url("the scheme is not http or https"))
+    }
+    let rest = url.slice(scheme_end + 3, url.len())
+    // The authority ends at the first `/`, `?` or `#`.
+    let mut end = rest.len()
+    for mark in ["/", "?", "#"] {
+        match rest.index_of(mark) {
+            Some(at) => { if at < end { end = at } }
+            None => {}
+        }
+    }
+    let authority = rest.slice(0, end)
+    if authority.contains("@") { return Err(bad_url("user information is not supported")) }
+    let mut host = authority
+    let mut port_text = ""
+    let mut has_port = false
+    let not_a_host = bad_url("the host is not a name or an address")
+    if authority.starts_with("[") {
+        let close = match authority.index_of("]") {
+            Some(at) => at
+            None => return Err(not_a_host)
+        }
+        host = authority.slice(1, close)
+        let after = authority.slice(close + 1, authority.len())
+        if after != "" {
+            if !after.starts_with(":") { return Err(not_a_host) }
+            has_port = true
+            port_text = after.slice(1, after.len())
+        }
+        if host == "" { return Err(bad_url("no host")) }
+        if !all_chars(host, is_address6_char) { return Err(not_a_host) }
+    } else {
+        match authority.index_of(":") {
+            Some(at) => {
+                host = authority.slice(0, at)
+                has_port = true
+                port_text = authority.slice(at + 1, authority.len())
+            }
+            None => {}
+        }
+        if host == "" { return Err(bad_url("no host")) }
+        if !all_chars(host, is_name_char) { return Err(not_a_host) }
+    }
+    let mut port = if scheme == "https" { 443 } else { 80 }
+    if has_port {
+        port = port_of(port_text)
+        if port < 1 { return Err(bad_url("the port is not a number from 1 to 65535")) }
+    }
+    // The path, `/` when it is empty, then the query as written; the
+    // fragment dropped.
+    let mut tail = rest.slice(end, rest.len())
+    match tail.index_of("#") {
+        Some(at) => tail = tail.slice(0, at)
+        None => {}
+    }
+    let target = if tail.starts_with("/") { tail } else { "/${tail}" }
+    Ok(ClientUrl { scheme: scheme, host: host.to_lower(), port: port, target: target })
+}
+
+// A port: 1 to 5 digits naming 1 to 65535, or -1.
+fn port_of(text: String) -> Int {
+    let cs = text.chars()
+    if cs.len() == 0 || cs.len() > 5 { return -1 }
+    let mut n = 0
+    let mut i = 0
+    while i < cs.len() {
+        let d = char_digit(cs[i])
+        if d < 0 { return -1 }
+        n = n * 10 + d
+        i = i + 1
+    }
+    if n > 65535 { return -1 }
+    n
+}
+
+// `host` as an authority writes it: an IPv6 address in brackets.
+fn bracketed(host: String) -> String { if host.contains(":") { "[${host}]" } else { host } }
+
+// Visible ASCII, `!` to `~`.
+fn is_visible(code: Int) -> Bool { code >= 33 && code <= 126 }
+
+// A host name's characters: ASCII letters and digits, `-` and `.`.
+fn is_name_char(code: Int) -> Bool {
+    if code >= 48 && code <= 57 { return true }
+    if code >= 65 && code <= 90 { return true }
+    if code >= 97 && code <= 122 { return true }
+    code == 45 || code == 46
+}
+
+// An IPv6 address's characters, as the grammar has them: hex digits, `:`
+// and `.`; whether they make an address is the connect's to say.
+fn is_address6_char(code: Int) -> Bool { hex_value(code) >= 0 || code == 58 || code == 46 }
+
+// What a header value the client sends may hold: anything but a carriage
+// return, a line feed or a NUL.
+fn is_field_char(code: Int) -> Bool { code != 0 && code != 10 && code != 13 }
+
+fn bad_url(what: String) -> HttpError {
+    HttpError { kind: InvalidUrl, message: "invalid URL: ${what}" }
+}
+
+fn bad_response(what: String) -> HttpError { HttpError { kind: BadResponse, message: what } }
+
+fn too_late(ms: Int) -> HttpError {
+    HttpError { kind: Timeout, message: "the request took longer than ${ms} ms" }
+}
+
+fn too_large(limit: Int) -> HttpError {
+    HttpError { kind: BodyTooLarge, message: "the response's body is longer than ${limit} bytes" }
+}
+
+fn closed_mid_body() -> HttpError {
+    HttpError { kind: Transport, message: "connection closed mid-body" }
+}
````

- [ ] **Step 4: Run.** The build, `S` in three runs (prefix `s4`) and `SH
  > "$P/exec65/sh-4.txt" 2>&1` with its build. Expected: each build
  `Finished`; `1347 1 8` (111 s), `2 0 0` (1 s), `1597 0 1` (207 s):
  `2946 1 9 117` (five more: the four goldens' and `http_abandoned_send`),
  `max_body_bytes`' new doc example run in the third run's
  `doc_std_runs_stds_doc_tests_inside_a_project_or_not`, which passes
  (`s4-c.txt`; the replay's `$P/plan65/replay/t4c-s-c.txt`, line 103),
  its red M28's (Task 9, Step 5);
  `SH` 73 passed, 3 ignored, in about 150 s (150.27 s); before the third
  run the replay read 8,998 MiB, so `dedup.py` ran (4 removed, 9,025 to
  9,369 MiB), and 6,853 right after it (a drop of 2,516 MiB, the
  replay's largest, decision 34). Then `cleantmp`.
- [ ] **Step 5: The checks,** as in Task 1, Step 5. Expected: as there.
- [ ] **Step 6: Commit.** `git add -A`; `git status --short` lists 10 `A`
  and 9 `M`; `git commit -F "$P/exec65/msg-65-t4.txt"`. `git diff --stat
  a77b4729 HEAD -- . ':(exclude)docs/superpowers'` prints nothing.

### Task 5: Redirects

**Files:** create `tests/runtime/http_client_redirects.nova` (its servers
looking a target up in a `Map` built once, part 4b's, ruling (d)) and its
`.stdout`; modify `std/http/lib.nova` (the exchange's hops, `hop_to`,
`redirect_url`, `redirected`, and every doc that said redirects are not
followed yet), `run_tests.rs`, `wasm_tests.rs` (its `LEFT_OUT` entry) and
`index_complete.rs` (201 programs, 236 files).

- [ ] **Step 1: The message.**

```sh
cat > "$P/exec65/msg-65-t5.txt" <<'EOF'
std/http: redirects

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

- [ ] **Step 2: The tests, and their failure.** `patch_block t5-tests`
  (the block below), then, each a command of its own:

  ```sh
  dfchk "Task 5 Step 2, before the build"
  cargo build --locked --workspace
  cargo test --locked --workspace --no-run > "$P/exec65/t5-fail.txt" 2>&1; echo "exit $?"
  cleantmp; dfchk "Task 5 Step 2, before the integration tests"
  CI=1 S --test run_tests --test wasm_tests --test index_complete -- http_client_redirects left_out every_name > "$P/exec65/t5-int.txt" 2>&1; echo "exit $?"
  grep '^test result' "$P/exec65/t5-int.txt" | awk '{p += $4; f += $6; i += $8; n += 1} END {print p, f, i, n}'; grep '^test .* FAILED$' "$P/exec65/t5-int.txt"
  mkdir -p "$TMPDIR/t5"; ./target/debug/nova run tests/runtime/http_client_redirects.nova > "$TMPDIR/t5/out.txt" 2> "$TMPDIR/t5/err.txt"; echo "exit $? $(wc -l < "$TMPDIR/t5/out.txt") lines"
  diff tests/runtime/http_client_redirects.stdout "$TMPDIR/t5/out.txt" | grep -c '^[<>]'; head -n 1 "$TMPDIR/t5/out.txt"
  ```

  Expected: the build `Finished`; `exit 0`; then `exit 101`, `4 1 0 3`,
  `http_client_redirects_runs` FAILED (the golden checks and runs, but
  every redirect comes back as it is); then `exit 0 74 lines`, `98`, and
  `post 301: 301 (empty) location /echo` where the golden says `post 301:
  200 echoed by A`. Then `cleantmp`.

<!-- patch t5-tests -->
````diff
diff --git a/crates/nova-cli/tests/run_tests.rs b/crates/nova-cli/tests/run_tests.rs
index 51f6b208..12e4a2d0 100644
--- a/crates/nova-cli/tests/run_tests.rs
+++ b/crates/nova-cli/tests/run_tests.rs
@@ -10212,6 +10212,18 @@ fn http_client_timeouts_runs() {
     golden_three_ways("http_client_timeouts", true);
 }
 
+/// `std/http`'s client following redirects (6.5a spec §3.3.5): the five
+/// statuses and the method rule, every form of location, the request's own
+/// `authorization`, `cookie` and `host` dropped on the way to another port,
+/// the statuses not followed, `max_redirects` and chains of 10 and 11, a
+/// redirect's body left unread, the locations refused and one deadline over
+/// every hop, from two raw servers in the program; under `nova run`, `nova
+/// build` and GC stress.
+#[test]
+fn http_client_redirects_runs() {
+    golden_three_ways("http_client_redirects", true);
+}
+
 /// `std/http`'s client reading large bodies (6.5a spec §3.3.4, §6 item 4):
 /// the same body with `content-length`, chunked in 4 KiB chunks and to the
 /// close, each read whole within a bound that a client joining its pieces
diff --git a/crates/nova-cli/tests/wasm_tests.rs b/crates/nova-cli/tests/wasm_tests.rs
index 558ba80d..2d5d7c94 100644
--- a/crates/nova-cli/tests/wasm_tests.rs
+++ b/crates/nova-cli/tests/wasm_tests.rs
@@ -3081,6 +3081,7 @@ const LEFT_OUT: &[(&str, &str)] = &[
     ("http_client_api", "std/http, std/net, std/process"),
     ("http_client_framing", "std/http, std/net, std/process"),
     ("http_client_large", "std/http, std/net, std/process"),
+    ("http_client_redirects", "std/http, std/net, std/process"),
     ("http_client_timeouts", "std/http, std/net, std/process"),
     ("http_keepalive", "std/http, std/net"),
     ("http_limits", "std/http"),
diff --git a/crates/nova-driver/tests/index_complete.rs b/crates/nova-driver/tests/index_complete.rs
index efa6ab58..588126ee 100644
--- a/crates/nova-driver/tests/index_complete.rs
+++ b/crates/nova-driver/tests/index_complete.rs
@@ -259,8 +259,8 @@ fn every_name_in_the_corpora_is_indexed() {
     // after `regex_replace` and `regex_api`, 195 after `regex_limits` and
     // `regex_linear`, 196 after `regex_tour`; 200 after 6.5a added
     // `http_client_api`, `http_client_framing`, `http_client_timeouts` and
-    // `http_client_large`.
-    assert_eq!(programs.len(), 200, "{programs:#?}");
+    // `http_client_large`, 201 after `http_client_redirects`.
+    assert_eq!(programs.len(), 201, "{programs:#?}");
     let mut files = 0;
     let mut failures: Vec<String> = Vec::new();
     for (k, path) in programs.iter().enumerate() {
@@ -297,8 +297,8 @@ fn every_name_in_the_corpora_is_indexed() {
     // after `regex_replace` and `regex_api`, 230 after `regex_limits` and
     // `regex_linear`, 231 after `regex_tour`; 235 after 6.5a added
     // `http_client_api`, `http_client_framing`, `http_client_timeouts` and
-    // `http_client_large`.
-    assert_eq!(files, 235);
+    // `http_client_large`, 236 after `http_client_redirects`.
+    assert_eq!(files, 236);
     failures.sort();
     failures.dedup();
     assert!(
diff --git a/tests/runtime/http_client_redirects.nova b/tests/runtime/http_client_redirects.nova
new file mode 100644
index 00000000..60690970
--- /dev/null
+++ b/tests/runtime/http_client_redirects.nova
@@ -0,0 +1,385 @@
+// `std/http`'s client following redirects (6.5a spec §3.3.5; §5 item 1):
+// two servers over raw `TcpListener`s in this program, A and B, each on a
+// port it bound itself, answer each request by its target: a redirect or
+// another answer the target names in `answers`, built once, or a chain's in
+// `canned`, or, for any other target, `echoed by` the server's name. Each
+// server logs every request it reads, as it arrived, before it answers; the
+// client sends one request at a time, so the log's order is the program's.
+// After each result, the requests the servers read for it are shown,
+// indented: the server, the method and the target, then `host` when it is
+// not the client's own for that server, `authorization`, `cookie`, `x-kept`,
+// `content-type` and `content-length` when sent, and the body when there is
+// one.
+//
+// Shown: the five statuses after a `POST`, and the method rule after a `PUT`
+// and a `HEAD`, the request itself left as it was for a second send; every
+// form of location; a redirect from A to B, another port, without the
+// request's own `authorization`, `cookie` and `host`, and back to A without
+// them still; statuses not followed; `max_redirects`; chains of 10 and 11; a
+// redirect's body left unread and its connection closed; the locations
+// refused, an `https` one before any connect; and one deadline over every
+// hop. No host but `127.0.0.1` is named. The servers serve until the program
+// ends, so it ends with `exit`.
+
+// The client's deadline over the slow chain, and the most it may take on a
+// slow machine.
+const DEADLINE_MS: Int = 300
+
+const BOUND_MS: Int = 10000
+
+// How long the server holds a redirect whose body it never finishes, waiting
+// for the client to close the connection.
+const HOLD_MS: Int = 15000
+
+// `m` as a request line writes it.
+fn verb(m: Method) -> String {
+    match m {
+        Get => "GET"
+        Post => "POST"
+        Put => "PUT"
+        Delete => "DELETE"
+        Patch => "PATCH"
+        Head => "HEAD"
+        Options => "OPTIONS"
+        Unknown(name) => name
+    }
+}
+
+// What `req` arrived as at server `name`, whose own port is `own`.
+fn arrived(name: String, own: Int, req: Request) -> String {
+    let mut line = "${name} ${verb(req.method)} ${req.path}"
+    let host = req.headers.get("host").unwrap_or("-")
+    if host != "127.0.0.1:${own}" { line = "${line} host=${host}" }
+    for field in ["authorization", "cookie", "x-kept", "content-type", "content-length"] {
+        match req.headers.get(field) {
+            Some(v) => line = "${line} ${field}=${v}"
+            None => {}
+        }
+    }
+    if req.body.len() > 0 { line = "${line} body=[${req.body.to_string().unwrap_or("?")}]" }
+    line
+}
+
+// A redirect's head: `code`, `location`, and no body.
+fn moved(code: Int, location: String) -> String {
+    "HTTP/1.1 ${code} Redirect\r\nlocation: ${location}\r\ncontent-length: 0\r\n\r\n"
+}
+
+// What the servers write for each target that names a redirect or another
+// answer of its own, A's port `a` and B's `b`: built once, so a request
+// looks its target up rather than comparing it with each.
+fn answers(a: Int, b: Int) -> Map<String, String> {
+    let at_a = "http://127.0.0.1:${a}"
+    let at_b = "http://127.0.0.1:${b}"
+    let mut m: Map<String, String> = Map::new()
+    for code in [301, 302, 303, 307, 308] { m.insert("/r/${code}", moved(code, "/echo")) }
+    m.insert("/r/absolute", moved(302, "${at_a}/echo?absolute"))
+    m.insert("/r/capitals", moved(302, "HTTP://127.0.0.1:${a}/echo?capitals"))
+    m.insert("/r/network", moved(302, "//127.0.0.1:${a}/echo?network"))
+    m.insert("/r/path", moved(302, "/echo?path"))
+    m.insert("/r/query", moved(302, "?q=1"))
+    m.insert("/r/dir/relative", moved(302, "next?x=1"))
+    m.insert("/r/a/b/dots", moved(302, "../c/./d/../e"))
+    m.insert("/r/x/y/parent", moved(302, ".."))
+    m.insert("/r/up", moved(302, "../../../top"))
+    m.insert("/r/dots-in-path", moved(302, "/a/./b/../echo"))
+    m.insert("/r/fragment", moved(302, "/echo?fragment#section"))
+    m.insert("/r/to-b", moved(307, "${at_b}/echo"))
+    m.insert("/r/to-b-and-back", moved(302, "${at_b}/r/back-to-a"))
+    m.insert("/r/back-to-a", moved(302, "${at_a}/echo?back"))
+    m.insert(
+        "/r/300",
+        "HTTP/1.1 300 Multiple Choices\r\nlocation: /echo\r\ncontent-length: 8\r\n\r\nmultiple",
+    )
+    m.insert("/r/bare", "HTTP/1.1 301 Moved\r\ncontent-length: 4\r\n\r\nbare")
+    let unread = "HTTP/1.1 302 Found\r\nlocation: /echo?unread\r\ncontent-length: 100000\r\n\r\n"
+    m.insert("/r/unread", "${unread}only part of it")
+    m.insert("/r/https", moved(302, "https://127.0.0.1:${a}/echo"))
+    m.insert("/r/ftp", moved(302, "ftp://127.0.0.1:${a}/file"))
+    m.insert("/r/data", moved(302, "data:,hello"))
+    m.insert("/r/space", moved(302, "/a b"))
+    m.insert("/r/userinfo", moved(302, "http://user:pw@127.0.0.1:${a}/echo"))
+    m.insert("/r/no-host", moved(302, "http:///echo"))
+    m
+}
+
+// What the servers write for `target`, from `table` or a chain's, or "" for
+// an echo.
+fn canned(target: String, table: Map<String, String>) -> String {
+    match table.get(target) {
+        Some(wire) => return wire
+        None => {}
+    }
+    for chain in ["/chain/", "/slow/"] {
+        if target.starts_with(chain) {
+            let n = target.slice(chain.len(), target.len()).parse_int().unwrap_or(0)
+            if n > 0 { return moved(302, "${chain}${n - 1}") }
+        }
+    }
+    ""
+}
+
+// All of `wire` written to `conn`; a client that has gone makes the write
+// fail, which is ignored.
+async fn write_all(conn: TcpStream, wire: Bytes) {
+    let mut sent = 0
+    let mut writing = true
+    while writing && sent < wire.len() {
+        match conn.write(wire.slice(sent, wire.len())).await {
+            Ok(n) => { if n <= 0 { writing = false } else { sent = sent + n } }
+            Err(_) => writing = false
+        }
+    }
+}
+
+// Whether the client closes `conn` within `HOLD_MS`: its end of the stream,
+// or an error, before the server has read anything more.
+async fn closed_by_the_client(conn: TcpStream) -> Bool {
+    let started = Instant::now()
+    while started.elapsed().as_millis() < HOLD_MS {
+        match conn.read_timeout(4096, HOLD_MS).await {
+            Ok(b) => { if b.len() == 0 { return true } }
+            Err(e) => {
+                match e.kind {
+                    TimedOut => {}
+                    _ => return true
+                }
+            }
+        }
+    }
+    false
+}
+
+// One connection to server `name`: its request read and logged, then
+// answered by `canned` or echoed, and the connection closed. `/slow/` waits
+// 100 ms first; `/r/unread`'s body is never finished, and whether the client
+// closes the connection is pushed onto `closed`.
+async fn answer(
+    conn: TcpStream,
+    name: String,
+    own: Int,
+    table: Map<String, String>,
+    mut log: Vec<String>,
+    mut closed: Vec<Bool>,
+) {
+    match read_request(conn, Limits::default()).await {
+        Ok(req) => {
+            log.push(arrived(name, own, req))
+            if req.path.starts_with("/slow/") { sleep(Duration::from_millis(100)).await }
+            let wire = canned(req.path, table)
+            if wire == "" {
+                write_all(conn, Response::text(200, "echoed by ${name}").to_bytes()).await
+            } else {
+                write_all(conn, bytes_from_string(wire)).await
+            }
+            if req.path == "/r/unread" { closed.push(closed_by_the_client(conn).await) }
+        }
+        Err(_) => {}
+    }
+    let _ = conn.close().await
+}
+
+async fn serve(
+    l: TcpListener,
+    name: String,
+    own: Int,
+    table: Map<String, String>,
+    log: Vec<String>,
+    closed: Vec<Bool>,
+) {
+    let mut open = true
+    while open {
+        match l.accept().await {
+            Ok(conn) => { let _ = spawn(answer(conn, name, own, table, log, closed)) }
+            Err(_) => open = false
+        }
+    }
+}
+
+// The name of each kind, as a match on all seventeen writes it.
+fn kind_name(k: HttpErrorKind) -> String {
+    match k {
+        HeadTooLarge => "HeadTooLarge"
+        TooManyHeaders => "TooManyHeaders"
+        BadRequestLine => "BadRequestLine"
+        BadHeader => "BadHeader"
+        BadNewline => "BadNewline"
+        IncompleteHeadFields => "IncompleteHeadFields"
+        SliceOutOfBuffer => "SliceOutOfBuffer"
+        InvalidUtf8 => "InvalidUtf8"
+        BodyTooLarge => "BodyTooLarge"
+        Transport => "Transport"
+        InvalidUrl => "InvalidUrl"
+        Resolve => "Resolve"
+        Connect => "Connect"
+        Timeout => "Timeout"
+        Tls => "Tls"
+        TooManyRedirects => "TooManyRedirects"
+        BadResponse => "BadResponse"
+    }
+}
+
+// A response's status, body and any `location`, or an error's kind and
+// message.
+fn shown(label: String, r: Result<Response, HttpError>) -> String {
+    match r {
+        Ok(resp) => {
+            let text = resp.body.to_string().unwrap_or("?")
+            let body = if text == "" { "(empty)" } else { text }
+            let mut line = "${label}: ${resp.status} ${body}"
+            match resp.headers.get("location") {
+                Some(at) => line = "${line} location ${at}"
+                None => {}
+            }
+            line
+        }
+        Err(e) => "${label}: ${kind_name(e.kind)} ${e.message}"
+    }
+}
+
+// The requests logged from `from` on, indented.
+fn hops(log: Vec<String>, from: Int) {
+    let mut i = from
+    while i < log.len() {
+        println("  ${log.get(i).unwrap_or("-")}")
+        i = i + 1
+    }
+}
+
+// `r` sent: its result, then the requests the servers read for it.
+async fn sent(label: String, r: ClientRequest, log: Vec<String>) {
+    let from = log.len()
+    println(shown(label, r.send().await))
+    hops(log, from)
+}
+
+// `r` sent: its result and how many requests the servers read for it.
+async fn counted(label: String, r: ClientRequest, log: Vec<String>) {
+    let from = log.len()
+    let result = shown(label, r.send().await)
+    println("${result} (${log.len() - from} requests)")
+}
+
+fn listener() -> TcpListener {
+    match bind("127.0.0.1:0") {
+        Ok(l) => l
+        Err(e) => panic("bind: ${e.message}")
+    }
+}
+
+fn port_of(l: TcpListener) -> Int {
+    match l.local_port() {
+        Ok(p) => p
+        Err(e) => panic("local_port: ${e.message}")
+    }
+}
+
+async fn main() {
+    let la = listener()
+    let lb = listener()
+    let a = port_of(la)
+    let b = port_of(lb)
+    let log: Vec<String> = Vec::new()
+    let closed: Vec<Bool> = Vec::new()
+    let table = answers(a, b)
+    let _ = spawn(serve(la, "A", a, table, log, closed))
+    let _ = spawn(serve(lb, "B", b, table, log, closed))
+    let base = "http://127.0.0.1:${a}"
+    let data = bytes_from_string("data")
+
+    // The five statuses after a `POST`: a `GET` without the body after a
+    // `301`, `302` or `303`, the method and the body kept after a `307` or
+    // `308`.
+    for code in [301, 302, 303, 307, 308] {
+        let from = log.len()
+        println(shown("post ${code}", post("${base}/r/${code}", "text/plain", data).await))
+        hops(log, from)
+    }
+    // A `PUT` is kept after a `301`, and becomes a `GET` after a `303`; a
+    // `HEAD` stays a `HEAD`.
+    let put = |to: String| ClientRequest::new(Put, to)
+        .header("content-type", "text/plain")
+        .body(data)
+    sent("put 301", put("${base}/r/301"), log).await
+    sent("put 303", put("${base}/r/303"), log).await
+    sent("head 303", ClientRequest::new(Head, "${base}/r/303"), log).await
+    // A redirect changes the request for the hops after it, not the caller's:
+    // sent again, it is the same `PUT`, with its body and `content-type`.
+    let twice = put("${base}/r/303").header("x-kept", "yes")
+    sent("sent once", twice, log).await
+    sent("sent again", twice, log).await
+
+    // Every form of location, each resolved against the request's URL: an
+    // absolute URL, its scheme in either case; `//` and an authority; a path;
+    // a query; a relative path, merged up to the last `/`, its `.` and `..`
+    // segments removed; and a fragment, dropped.
+    for target in [
+        "/r/absolute",
+        "/r/capitals",
+        "/r/network",
+        "/r/path",
+        "/r/query",
+        "/r/dir/relative",
+        "/r/a/b/dots",
+        "/r/x/y/parent",
+        "/r/up",
+        "/r/dots-in-path",
+        "/r/fragment",
+    ] {
+        sent("location ${target}", ClientRequest::new(Get, "${base}${target}"), log).await
+    }
+
+    // The request's own `authorization`, `cookie` and `host`: kept on the
+    // same server, dropped on the way to B, another port, and not sent again
+    // on the way back to A. Other headers are kept.
+    let own = |to: String| {
+        ClientRequest::new(Get, to)
+            .header("Authorization", "Bearer t")
+            .header("Cookie", "sid=1")
+            .header("Host", "127.0.0.1:9")
+            .header("X-Kept", "yes")
+    }
+    sent("same server", own("${base}/r/absolute"), log).await
+    sent("to B", own("${base}/r/to-b"), log).await
+    sent("to B and back", own("${base}/r/to-b-and-back"), log).await
+
+    // Not followed: another `3xx`, a redirect without `location`, and any
+    // redirect under `max_redirects(0)`.
+    sent("300", ClientRequest::new(Get, "${base}/r/300"), log).await
+    sent("301 without location", ClientRequest::new(Get, "${base}/r/bare"), log).await
+    sent("max_redirects 0", ClientRequest::new(Get, "${base}/r/302").max_redirects(0), log).await
+
+    // `max_redirects`: 10 by default, so a chain of 10 is followed and one of
+    // 11 is refused; and a limit of 2.
+    counted("chain of 10", ClientRequest::new(Get, "${base}/chain/10"), log).await
+    counted("chain of 11", ClientRequest::new(Get, "${base}/chain/11"), log).await
+    let two = |to: String| ClientRequest::new(Get, to).max_redirects(2)
+    counted("chain of 2 under 2", two("${base}/chain/2"), log).await
+    counted("chain of 3 under 2", two("${base}/chain/3"), log).await
+
+    // A redirect's body is not read: this one's never ends, and a client
+    // that read it would wait for its deadline. Its connection is closed.
+    sent("unread body", ClientRequest::new(Get, "${base}/r/unread").timeout_ms(5000), log).await
+    let waited = Instant::now()
+    while closed.len() == 0 && waited.elapsed().as_millis() < BOUND_MS {
+        sleep(Duration::from_millis(10)).await
+    }
+    println("unread body: its connection closed by the client ${closed.get(0).unwrap_or(false)}")
+
+    // Locations the client refuses: an `https` one with `Tls`, before it
+    // connects anywhere, and another scheme, or one a URL cannot hold, with
+    // `BadResponse`. Each server read the first request only.
+    for target in ["/r/https", "/r/ftp", "/r/data", "/r/space", "/r/userinfo", "/r/no-host"] {
+        sent("refused ${target}", ClientRequest::new(Get, "${base}${target}"), log).await
+    }
+
+    // One deadline over every hop: each hop of this chain waits 100 ms, so
+    // five pass a 300 ms deadline, though no one hop does. Last, since the
+    // servers may still read a request after the client has given up.
+    let started = Instant::now()
+    let slow = ClientRequest::new(Get, "${base}/slow/5").timeout_ms(DEADLINE_MS).send().await
+    let ms = started.elapsed().as_millis()
+    let bounded = ms >= DEADLINE_MS && ms <= BOUND_MS
+    println("${shown("one deadline", slow)} bounded ${bounded}")
+    exit(0)
+}
diff --git a/tests/runtime/http_client_redirects.stdout b/tests/runtime/http_client_redirects.stdout
new file mode 100644
index 00000000..7d36e742
--- /dev/null
+++ b/tests/runtime/http_client_redirects.stdout
@@ -0,0 +1,100 @@
+post 301: 200 echoed by A
+  A POST /r/301 content-type=text/plain content-length=4 body=[data]
+  A GET /echo
+post 302: 200 echoed by A
+  A POST /r/302 content-type=text/plain content-length=4 body=[data]
+  A GET /echo
+post 303: 200 echoed by A
+  A POST /r/303 content-type=text/plain content-length=4 body=[data]
+  A GET /echo
+post 307: 200 echoed by A
+  A POST /r/307 content-type=text/plain content-length=4 body=[data]
+  A POST /echo content-type=text/plain content-length=4 body=[data]
+post 308: 200 echoed by A
+  A POST /r/308 content-type=text/plain content-length=4 body=[data]
+  A POST /echo content-type=text/plain content-length=4 body=[data]
+put 301: 200 echoed by A
+  A PUT /r/301 content-type=text/plain content-length=4 body=[data]
+  A PUT /echo content-type=text/plain content-length=4 body=[data]
+put 303: 200 echoed by A
+  A PUT /r/303 content-type=text/plain content-length=4 body=[data]
+  A GET /echo
+head 303: 200 (empty)
+  A HEAD /r/303
+  A HEAD /echo
+sent once: 200 echoed by A
+  A PUT /r/303 x-kept=yes content-type=text/plain content-length=4 body=[data]
+  A GET /echo x-kept=yes
+sent again: 200 echoed by A
+  A PUT /r/303 x-kept=yes content-type=text/plain content-length=4 body=[data]
+  A GET /echo x-kept=yes
+location /r/absolute: 200 echoed by A
+  A GET /r/absolute
+  A GET /echo?absolute
+location /r/capitals: 200 echoed by A
+  A GET /r/capitals
+  A GET /echo?capitals
+location /r/network: 200 echoed by A
+  A GET /r/network
+  A GET /echo?network
+location /r/path: 200 echoed by A
+  A GET /r/path
+  A GET /echo?path
+location /r/query: 200 echoed by A
+  A GET /r/query
+  A GET /r/query?q=1
+location /r/dir/relative: 200 echoed by A
+  A GET /r/dir/relative
+  A GET /r/dir/next?x=1
+location /r/a/b/dots: 200 echoed by A
+  A GET /r/a/b/dots
+  A GET /r/a/c/e
+location /r/x/y/parent: 200 echoed by A
+  A GET /r/x/y/parent
+  A GET /r/x/
+location /r/up: 200 echoed by A
+  A GET /r/up
+  A GET /top
+location /r/dots-in-path: 200 echoed by A
+  A GET /r/dots-in-path
+  A GET /a/echo
+location /r/fragment: 200 echoed by A
+  A GET /r/fragment
+  A GET /echo?fragment
+same server: 200 echoed by A
+  A GET /r/absolute host=127.0.0.1:9 authorization=Bearer t cookie=sid=1 x-kept=yes
+  A GET /echo?absolute host=127.0.0.1:9 authorization=Bearer t cookie=sid=1 x-kept=yes
+to B: 200 echoed by B
+  A GET /r/to-b host=127.0.0.1:9 authorization=Bearer t cookie=sid=1 x-kept=yes
+  B GET /echo x-kept=yes
+to B and back: 200 echoed by A
+  A GET /r/to-b-and-back host=127.0.0.1:9 authorization=Bearer t cookie=sid=1 x-kept=yes
+  B GET /r/back-to-a x-kept=yes
+  A GET /echo?back x-kept=yes
+300: 300 multiple location /echo
+  A GET /r/300
+301 without location: 301 bare
+  A GET /r/bare
+max_redirects 0: 302 (empty) location /echo
+  A GET /r/302
+chain of 10: 200 echoed by A (11 requests)
+chain of 11: TooManyRedirects more than 10 redirects (11 requests)
+chain of 2 under 2: 200 echoed by A (3 requests)
+chain of 3 under 2: TooManyRedirects more than 2 redirects (3 requests)
+unread body: 200 echoed by A
+  A GET /r/unread
+  A GET /echo?unread
+unread body: its connection closed by the client true
+refused /r/https: Tls https is not supported yet
+  A GET /r/https
+refused /r/ftp: BadResponse a redirect's location cannot be followed
+  A GET /r/ftp
+refused /r/data: BadResponse a redirect's location cannot be followed
+  A GET /r/data
+refused /r/space: BadResponse a redirect's location cannot be followed
+  A GET /r/space
+refused /r/userinfo: BadResponse a redirect's location cannot be followed
+  A GET /r/userinfo
+refused /r/no-host: BadResponse a redirect's location cannot be followed
+  A GET /r/no-host
+one deadline: Timeout the request took longer than 300 ms bounded true
````

- [ ] **Step 3: The code.** `patch_block t5-code` (the block below).

<!-- patch t5-code -->
````diff
diff --git a/std/http/lib.nova b/std/http/lib.nova
index 4694a09e..ea3f58d5 100644
--- a/std/http/lib.nova
+++ b/std/http/lib.nova
@@ -14,11 +14,12 @@
 //! `read_request`, `write_response` and `parse_request_head` are the
 //! parts underneath, for serving a `std/net` `TcpStream` yourself.
 //!
-//! The client sends a request and returns the server's `Response`: `get`
-//! and `post` send the common ones, and a `ClientRequest` any other, with
-//! headers of its own, a deadline and a limit on the body. A response of any
-//! status is `Ok`; an `HttpError` says why no response came that the client
-//! could read. It speaks plain HTTP only: an `https` URL is refused. Every
+//! The client sends a request and returns the server's `Response`, after
+//! following any redirects: `get` and `post` send the common ones, and a
+//! `ClientRequest` any other, with headers of its own, a deadline and limits
+//! on the body and on the redirects followed. A response of any status is
+//! `Ok`; an `HttpError` says why no response came that the client could
+//! read. It speaks plain HTTP only: an `https` URL is refused. Every
 //! module sees these names without an import, and a module's own definition
 //! of one of them shadows the one here.
 //!
@@ -255,14 +256,13 @@ pub type HttpErrorKind =
     /// The request's deadline passed before its response had arrived whole.
     | Timeout
     /// TLS failed. The client does not support `https` yet, and refuses an
-    /// `https` URL with this kind.
+    /// `https` URL, or a redirect to one, with this kind.
     | Tls
-    /// More redirects came than the request's `max_redirects` allows. The
-    /// client does not follow redirects yet, so it does not return this kind.
+    /// More redirects came than the request's `max_redirects` allows.
     | TooManyRedirects
     /// A response the client cannot read: a malformed head, a
-    /// `101 Switching Protocols`, a bad `content-length` or a malformed
-    /// chunked body.
+    /// `101 Switching Protocols`, a bad `content-length`, a malformed
+    /// chunked body, or a redirect whose `location` it cannot follow.
     | BadResponse
 
 /// The error `read_request`, `parse_request_head` and the client return.
@@ -275,9 +275,9 @@ pub record HttpError {
     /// client's say what failed: `invalid URL: ` and what is wrong with it,
     /// the runtime's `cannot look up <host>: ` and why, `cannot connect to
     /// <host>:<port>: ` and why, `the request took longer than <ms> ms`,
-    /// `https is not supported yet`, or what the response got wrong, such as
-    /// `malformed chunked body`. None holds more of the URL than its host
-    /// and port.
+    /// `https is not supported yet`, `more than <n> redirects`, or what the
+    /// response got wrong, such as `malformed chunked body`. None holds more
+    /// of the URL than its host and port.
     pub message: String,
 }
 
@@ -825,9 +825,9 @@ fn method_from(token: String) -> Method {
 /// it too: `Server` keeps the connection open after a response, so without it
 /// a client cannot tell where the body ends.
 ///
-/// The client returns one for each response it reads, as
-/// `ClientRequest::send` says: its header names lower-cased, a repeated
-/// header's values joined, `connection`, `keep-alive` and
+/// The client returns one for the response it reads, the last of any
+/// redirects, as `ClientRequest::send` says: its header names lower-cased, a
+/// repeated header's values joined, `connection`, `keep-alive` and
 /// `transfer-encoding` removed and `content-length` set to its body's
 /// length, except in the answer to a `HEAD` and in a `304`, where it is kept
 /// as sent, so that a handler can return it as it is; its `cookies` are
@@ -2338,8 +2338,13 @@ fn holds(names: Vec<String>, name: String) -> Bool {
 // costs a parse of up to 65,536 bytes per byte: bounded by the head's wall
 // and the deadline, not engineered around.
 //
-// **Redirects are not followed yet:** a `3xx` comes back as any other
-// response does, whatever `max_redirects` says.
+// **Redirects** (spec §3.3.5): a `301`, `302`, `303`, `307` or `308` with a
+// `location` is followed, up to the request's `max_redirects`, each hop on a
+// connection of its own under the one deadline. The redirect's body is not
+// read: its head decides, and its connection is closed. The location is
+// resolved against the URL that answered as RFC 3986 §5.2 resolves a
+// reference, and then read by `url_of`, as the request's own URL was, so a
+// location is held to the same rules.
 
 // The defaults of `ClientRequest::new` (H8): a deadline of 30 seconds, a
 // body of 10 MiB, 10 redirects.
@@ -2358,11 +2363,12 @@ const CLIENT_READ_BYTES: Int = 65536
 
 const CLIENT_SIZE_LINE_BYTES: Int = 4096
 
-/// Sends a `GET` request to `url` and returns the response.
+/// Sends a `GET` request to `url` and returns the response, after any
+/// redirects.
 ///
 /// It is `ClientRequest::new(Get, url).send()`, which says what is sent, how
-/// the response is read and what each error means. A response of any status
-/// is `Ok`, a `404` or a `500` among them.
+/// the response is read, which redirects are followed and what each error
+/// means. A response of any status is `Ok`, a `404` or a `500` among them.
 ///
 /// A request to a server this example starts on the loopback address:
 ///
@@ -2390,11 +2396,13 @@ pub async fn get(url: String) -> Result<Response, HttpError> {
 }
 
 /// Sends a `POST` request to `url` carrying `body`, sent as `content_type`,
-/// and returns the response.
+/// and returns the response, after any redirects.
 ///
 /// It is `ClientRequest::new(Post, url).header("content-type",
 /// content_type).body(body).send()`, which says what is sent, how the
-/// response is read and what each error means.
+/// response is read, which redirects are followed and what each error means:
+/// after a `301`, `302` or `303`, the request goes on as a `GET` without the
+/// body.
 ///
 /// A form sent to a server this example starts on the loopback address:
 ///
@@ -2462,7 +2470,7 @@ impl ClientRequest {
     ///
     /// The defaults: the response must arrive within 30,000 milliseconds of
     /// `send`'s start, its body may be up to 10,485,760 bytes (10 MiB), and
-    /// the limit on redirects is 10. Nothing is checked until `send`.
+    /// at most 10 redirects are followed. Nothing is checked until `send`.
     ///
     /// A request with a header of its own and a deadline, to a server this
     /// example starts on the loopback address:
@@ -2592,11 +2600,12 @@ impl ClientRequest {
         r
     }
 
-    /// Returns a copy of this request whose limit on redirects is `n`, a
-    /// negative `n` taken as 0.
+    /// Returns a copy of this request that follows at most `n` redirects.
     ///
-    /// The client does not follow redirects yet: a redirect, such as a `303
-    /// See Other`, is returned as any other response is, whatever the limit.
+    /// Once `n` redirects have been followed, a further one makes `send`
+    /// return a `TooManyRedirects` error. With `n` 0, no redirect is
+    /// followed: a redirect, such as a `303 See Other`, is returned as any
+    /// other response is. A negative `n` is taken as 0.
     pub fn max_redirects(self, n: Int) -> ClientRequest {
         let mut r = copied(self)
         r.redirect_limit = if n < 0 { 0 } else { n }
@@ -2604,7 +2613,7 @@ impl ClientRequest {
     }
 
     // Spawned and joined (spec §3.3.6): see this section's header.
-    /// Sends the request and returns the response.
+    /// Sends the request and returns the response, after any redirects.
     ///
     /// An `async fn`: the request is sent from a task of its own, which this
     /// call waits for, and other tasks run meanwhile. Abandoning the call,
@@ -2623,18 +2632,29 @@ impl ClientRequest {
     /// the next, then the body. A host name is looked up on a thread of the
     /// runtime's, and each address it gives is tried in turn.
     ///
+    /// A redirect, a `301`, `302`, `303`, `307` or `308` with a `location`, is
+    /// followed, up to `max_redirects` of them: its body is not read, and the
+    /// request goes again, on a new connection and within the same deadline,
+    /// to the location, resolved against the URL that sent it. After a `303`,
+    /// and after a `301` or `302` answering a `POST`, it goes as a `GET` (a
+    /// `HEAD` stays a `HEAD`) without its body, `content-type` and
+    /// `content-length`; otherwise with its method and body. Once a redirect
+    /// has led to another host or port, the request's own `authorization`,
+    /// `cookie` and `host` headers are not sent again. The response returned
+    /// is the last one, and which URL sent it is not recorded.
+    ///
     /// A response of any status is `Ok`, a `404` or a `500` among them, and
-    /// a redirect too. Its headers' names are lower-cased, each value
-    /// without the spaces and tabs around it; a name sent more than once has
-    /// its values joined with `", "` in the order they came, except
-    /// `set-cookie`, of which the last is kept; `connection`, `keep-alive`
-    /// and `transfer-encoding` are removed, and `content-length` is set to
-    /// the body's length, except in the answer to a `HEAD` and in a `304`,
-    /// where it is kept as sent. Its `body` is read by `content-length`, as
-    /// chunks, or to the connection's close, and is empty in the answer to a
-    /// `HEAD`, a `204` and a `304`. Its `cookies` are empty: the
-    /// `set-cookie` header is not parsed. Interim responses, such as `100
-    /// Continue`, are skipped.
+    /// a redirect that is not followed too. Its headers' names are
+    /// lower-cased, each value without the spaces and tabs around it; a name
+    /// sent more than once has its values joined with `", "` in the order
+    /// they came, except `set-cookie`, of which the last is kept;
+    /// `connection`, `keep-alive` and `transfer-encoding` are removed, and
+    /// `content-length` is set to the body's length, except in the answer to
+    /// a `HEAD` and in a `304`, where it is kept as sent. Its `body` is read
+    /// by `content-length`, as chunks, or to the connection's close, and is
+    /// empty in the answer to a `HEAD`, a `204` and a `304`. Its `cookies`
+    /// are empty: the `set-cookie` header is not parsed. Interim responses,
+    /// such as `100 Continue`, are skipped.
     ///
     /// Returns an `HttpError`, before anything is sent, of kind `Timeout`
     /// for a deadline below 1, `BadRequestLine` for a method that is not an
@@ -2645,8 +2665,11 @@ impl ClientRequest {
     /// if a write or a read fails or the connection closes before the
     /// response is whole, `HeadTooLarge` or `TooManyHeaders` for a head over
     /// 65,536 bytes or 100 headers, `InvalidUtf8` for a header value that is
-    /// not UTF-8, `BodyTooLarge` for a body over `max_body_bytes`, and
-    /// `BadResponse` for a response it cannot read.
+    /// not UTF-8, `BodyTooLarge` for a body over `max_body_bytes`,
+    /// `TooManyRedirects` for a redirect past `max_redirects`, `Tls` for a
+    /// redirect to an `https` URL, and `BadResponse` for a response it cannot
+    /// read, a redirect to a location in another scheme or that a URL cannot
+    /// hold among them.
     ///
     /// A request to a server this example starts on the loopback address,
     /// and one the client refuses:
@@ -2704,9 +2727,9 @@ record ClientUrl { scheme: String, host: String, port: Int, target: String }
 record Incoming { conn: TcpStream, buf: Bytes, at: Int, ms: Int, started: Instant }
 
 // One request and its response, in the task `send` spawns (spec §3.3.2):
-// the deadline and the request checked, the URL read, the connection made
-// with what is left of the deadline, the exchange, and the connection
-// closed, whatever the exchange's result.
+// the deadline and the request checked, the URL read, then a hop for the
+// request and one for each redirect followed (spec §3.3.5), every hop under
+// the one deadline, from `started`.
 async fn exchange(r: ClientRequest) -> Result<Response, HttpError> {
     let started = Instant::now()
     if r.deadline_ms < 1 { return Err(too_late(r.deadline_ms)) }
@@ -2727,13 +2750,44 @@ async fn exchange(r: ClientRequest) -> Result<Response, HttpError> {
         }
         i = i + 1
     }
-    let u = match url_of(r.url) {
+    let mut u = match url_of(r.url) {
         Ok(u) => u
         Err(e) => return Err(e)
     }
-    if u.scheme == "https" {
-        return Err(HttpError { kind: Tls, message: "https is not supported yet" })
+    if u.scheme == "https" { return Err(no_tls()) }
+    // A copy of its own, which a redirect changes for the hops after it:
+    // `r` is the caller's, and a record is shared on assignment.
+    let mut hop = copied(r)
+    let mut followed = 0
+    while true {
+        let resp = match hop_to(hop, u, started).await {
+            Ok(resp) => resp
+            Err(e) => return Err(e)
+        }
+        let location = match resp.headers.get("location") {
+            Some(at) => at
+            None => return Ok(resp)
+        }
+        if hop.redirect_limit == 0 || !is_redirect(resp.status) { return Ok(resp) }
+        if followed == hop.redirect_limit {
+            let message = "more than ${hop.redirect_limit} redirects"
+            return Err(HttpError { kind: TooManyRedirects, message: message })
+        }
+        let next = match redirect_url(u, location) {
+            Ok(next) => next
+            Err(e) => return Err(e)
+        }
+        hop = redirected(hop, resp.status, u, next)
+        u = next
+        followed = followed + 1
     }
+    Err(too_late(r.deadline_ms))
+}
+
+// One hop: a connection to `u` made with what is left of the deadline, the
+// request written and its response read, and the connection closed, whatever
+// the result.
+async fn hop_to(r: ClientRequest, u: ClientUrl, started: Instant) -> Result<Response, HttpError> {
     let left = r.deadline_ms - started.elapsed().as_millis()
     if left < 1 { return Err(too_late(r.deadline_ms)) }
     let addr = "${bracketed(u.host)}:${u.port}"
@@ -2761,7 +2815,8 @@ async fn exchange(r: ClientRequest) -> Result<Response, HttpError> {
     result
 }
 
-// The request written on `c`'s connection, and its response read.
+// The request written on `c`'s connection, and its response read: a
+// redirect's without its body when the request follows redirects.
 async fn exchanged(r: ClientRequest, u: ClientUrl, c: Incoming) -> Result<Response, HttpError> {
     let left = c.ms - c.started.elapsed().as_millis()
     if left < 1 { return Err(too_late(c.ms)) }
@@ -2775,7 +2830,7 @@ async fn exchanged(r: ClientRequest, u: ClientUrl, c: Incoming) -> Result<Respon
         Err(_) => return Err(too_late(c.ms))
     }
     let head_only = method_name(r.method) == "HEAD"
-    response_of(c, head_only, r.body_limit).await
+    response_of(c, head_only, r.body_limit, r.redirect_limit > 0).await
 }
 
 // The request as it goes on the wire (spec §3.2): the request line, `host`,
@@ -2837,8 +2892,15 @@ async fn written(conn: TcpStream, wire: Bytes) -> Result<Int, IoError> {
 
 // The response on `c` (spec §3.3.3, §3.3.4): heads read until a final one,
 // an interim `1xx` skipped and a `101` refused; its headers, joined; its
-// body by its framing, none for a `HEAD` (`head_only`), a `204` or a `304`.
-async fn response_of(mut c: Incoming, head_only: Bool, limit: Int) -> Result<Response, HttpError> {
+// body by its framing, none for a `HEAD` (`head_only`), a `204` or a `304`,
+// and none for a redirect with a `location` when `follows` (spec §3.3.5),
+// since the client follows it or refuses it without reading it.
+async fn response_of(
+    mut c: Incoming,
+    head_only: Bool,
+    limit: Int,
+    follows: Bool,
+) -> Result<Response, HttpError> {
     let mut t: [Int] = []
     while t.len() == 0 {
         let window = head_window(c.buf, CLIENT_HEAD_BYTES)
@@ -2902,7 +2964,8 @@ async fn response_of(mut c: Incoming, head_only: Bool, limit: Int) -> Result<Res
     }
     c.at = t[3 + 4 * n]
     let mut body = bytes_from_string("")
-    if !head_only && status != 204 && status != 304 {
+    let unread = follows && is_redirect(status) && headers.get("location").is_some()
+    if !head_only && status != 204 && status != 304 && !unread {
         match framed_body(c, headers, lengths, limit).await {
             Ok(b) => body = b
             Err(e) => return Err(e)
@@ -3283,12 +3346,151 @@ fn is_address6_char(code: Int) -> Bool { hex_value(code) >= 0 || code == 58 || c
 // return, a line feed or a NUL.
 fn is_field_char(code: Int) -> Bool { code != 0 && code != 10 && code != 13 }
 
+// Whether a response of `status` is a redirect, which the client follows
+// when it has a `location` (spec §3.3.5).
+fn is_redirect(status: Int) -> Bool {
+    status == 301 || status == 302 || status == 303 || status == 307 || status == 308
+}
+
+// The URL a redirect's `location` names, resolved against `from`, the URL
+// that answered, as RFC 3986 §5.2 resolves a reference (spec §3.3.5): an
+// absolute URL as it is; `//` and an authority in `from`'s scheme; a path on
+// `from`'s authority; a query on `from`'s path; nothing, `from` itself; and
+// anything else a relative path, merged with `from`'s path up to its last
+// `/`. The fragment is dropped, and the path's `.` and `..` segments removed
+// (RFC 3986 §5.2.4). A location in another scheme, or one `url_of` refuses,
+// is `BadResponse`; an `https` one is `Tls`, as an `https` URL is.
+fn redirect_url(from: ClientUrl, location: String) -> Result<ClientUrl, HttpError> {
+    let mut reference = location
+    match reference.index_of("#") {
+        Some(at) => reference = reference.slice(0, at)
+        None => {}
+    }
+    let origin = "${from.scheme}://${bracketed(from.host)}:${from.port}"
+    let path = path_part(from.target)
+    let url = if has_scheme(reference) {
+        reference
+    } else if reference.starts_with("//") {
+        "${from.scheme}:${reference}"
+    } else if reference.starts_with("/") {
+        "${origin}${reference}"
+    } else if reference.starts_with("?") {
+        "${origin}${path}${reference}"
+    } else if reference == "" {
+        "${origin}${from.target}"
+    } else {
+        "${origin}${directory_of(path)}${reference}"
+    }
+    let u = match url_of(url) {
+        Ok(u) => u
+        Err(_) => return Err(bad_response("a redirect's location cannot be followed"))
+    }
+    if u.scheme == "https" { return Err(no_tls()) }
+    let target = without_dot_segments(u.target)
+    Ok(ClientUrl { scheme: u.scheme, host: u.host, port: u.port, target: target })
+}
+
+// Whether `reference` starts with a scheme and a `:`, as RFC 3986 §3.1 writes
+// one: a letter, then letters, digits, `+`, `-` and `.`.
+fn has_scheme(reference: String) -> Bool {
+    let mut i = 0
+    while i < reference.byte_len() {
+        let b = reference.byte_at(i)
+        if b == 58 { return i > 0 }
+        let letter = (b >= 65 && b <= 90) || (b >= 97 && b <= 122)
+        let other = (b >= 48 && b <= 57) || b == 43 || b == 45 || b == 46
+        if !letter && (i == 0 || !other) { return false }
+        i = i + 1
+    }
+    false
+}
+
+// A target's path, without its query.
+fn path_part(target: String) -> String {
+    match target.index_of("?") {
+        Some(at) => target.slice(0, at)
+        None => target
+    }
+}
+
+// `path` up to and including its last `/`.
+fn directory_of(path: String) -> String {
+    let mut end = path.byte_len()
+    while end > 0 && path.byte_at(end - 1) != 47 { end = end - 1 }
+    path.byte_slice(0, end)
+}
+
+// `target` with its path's `.` and `..` segments removed, as RFC 3986 §5.2.4
+// removes them, a `..` at the root staying there; its query as written.
+fn without_dot_segments(target: String) -> String {
+    let path = path_part(target)
+    let query = target.slice(path.len(), target.len())
+    let pieces = path.split("/")
+    let mut kept: Vec<String> = Vec::new()
+    let mut i = 1
+    while i < pieces.len() {
+        let piece = pieces[i]
+        if piece == "." || piece == ".." {
+            if piece == ".." && kept.len() > 0 { let _ = kept.pop() }
+            // A path ending in a dot segment names a directory.
+            if i == pieces.len() - 1 { kept.push("") }
+        } else {
+            kept.push(piece)
+        }
+        i = i + 1
+    }
+    "/${"/".join(kept.to_array())}${query}"
+}
+
+// The request for the hop after a redirect of `status` from `from` to `to`
+// (spec §3.3.5): after a `303`, and after a `301` or `302` answering a
+// `POST`, a `GET`, or a `HEAD` for a `HEAD`, without the body, `content-type`
+// and `content-length`; otherwise the method and the body kept. To another
+// scheme, host or port, the request's own `authorization`, `cookie` and
+// `host` are dropped, so they are not sent on any later hop either.
+fn redirected(r: ClientRequest, status: Int, from: ClientUrl, to: ClientUrl) -> ClientRequest {
+    let verb = method_name(r.method)
+    let mut next = copied(r)
+    if status == 303 || ((status == 301 || status == 302) && verb == "POST") {
+        next.method = if verb == "HEAD" { Head } else { Get }
+        next.content = bytes_from_string("")
+        next.fields = fields_without(next.fields, ["content-type", "content-length"])
+    }
+    if to.scheme != from.scheme || to.host != from.host || to.port != from.port {
+        next.fields = fields_without(next.fields, ["authorization", "cookie", "host"])
+    }
+    next
+}
+
+// `fields` without the headers `names`, in a map of its own: a `Map` is
+// shared on assignment, and the caller's request keeps its own.
+fn fields_without(fields: Map<String, String>, names: [String]) -> Map<String, String> {
+    let mut kept: Map<String, String> = Map::new()
+    let all = fields.keys()
+    let mut i = 0
+    while i < all.len() {
+        let name = all[i]
+        let mut dropped = false
+        for gone in names { if gone == name { dropped = true } }
+        if !dropped {
+            match fields.get(name) {
+                Some(v) => { let _ = kept.insert(name, v) }
+                None => {}
+            }
+        }
+        i = i + 1
+    }
+    kept
+}
+
 fn bad_url(what: String) -> HttpError {
     HttpError { kind: InvalidUrl, message: "invalid URL: ${what}" }
 }
 
 fn bad_response(what: String) -> HttpError { HttpError { kind: BadResponse, message: what } }
 
+fn no_tls() -> HttpError { HttpError { kind: Tls, message: "https is not supported yet" } }
+
 fn too_late(ms: Int) -> HttpError {
     HttpError { kind: Timeout, message: "the request took longer than ${ms} ms" }
 }
````

- [ ] **Step 4: Run.** The build, `S` in three runs (prefix `s5`) and `SH
  > "$P/exec65/sh-5.txt" 2>&1` with its build. Expected: each build
  `Finished`; `1347 1 8` (109 s), `2 0 0` (1 s), `1598 0 1` (211 s):
  `2947 1 9 117`; `SH` 73 passed, 3 ignored, in about 152 s (151.56 s);
  before the third run the replay read 9,102 MiB (Step 2's narrower
  selection had built another feature set of `nova`), ran `dedup.py` (3
  removed, 9,130 to 9,368 MiB), and read 6,852 right after it. Then
  `cleantmp`.
- [ ] **Step 5: The checks,** as in Task 1, Step 5. Expected: as there.
- [ ] **Step 6: Commit.** `git add -A`; `git status --short` lists 2 `A`
  and 4 `M`; `git commit -F "$P/exec65/msg-65-t5.txt"`. `git diff --stat
  c02c85dc HEAD -- . ':(exclude)docs/superpowers'` prints nothing.

### Task 6: A handler that awaits the client

**Files:** create `tests/runtime/http_handler_awaits.nova`, the gate's
case, and its `.stdout`; modify `run_tests.rs` (its test, and
`http_handler_deadline` made whole: the route that awaits the client,
the upstream that never answers, five lines asserted), `wasm_tests.rs`
(its `LEFT_OUT` entry) and `index_complete.rs` (202 programs, 237 files).
No code (decision 24): the one block is the tests'.

- [ ] **Step 1: The message.**

```sh
cat > "$P/exec65/msg-65-t6.txt" <<'EOF'
std/http: a handler that awaits the client

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

- [ ] **Step 2: The tests.** `patch_block t6-tests` (the block below).
  They pass at once: `send`'s own task, which the deadline test's upstream
  half needs, and the client the gate's golden calls are Task 4's
  (decision 26); M2 shows `http_handler_deadline`'s red (Task 9, Step 5).

<!-- patch t6-tests -->
````diff
diff --git a/crates/nova-cli/tests/run_tests.rs b/crates/nova-cli/tests/run_tests.rs
index 12e4a2d0..4e004174 100644
--- a/crates/nova-cli/tests/run_tests.rs
+++ b/crates/nova-cli/tests/run_tests.rs
@@ -9943,34 +9943,66 @@ fn a_synchronous_handler_is_e0010() {
     let _ = std::fs::remove_dir_all(&dir);
 }
 
-/// The program [`http_handler_deadline`] runs: a server whose handler
-/// sleeps 12 seconds, past the request's 10-second deadline, and a client
-/// of the server's that sends one request, reads until the connection
-/// closes, and then waits until 14 seconds after it sent, so a handler that
-/// were resumed would have printed `resumed` by then.
-const HTTP_HANDLER_DEADLINE: &str = r#"// A handler that awaits past the request's one deadline (6.5a §3.1, H9).
+/// The program [`http_handler_deadline`] runs: a server with two routes
+/// whose handlers await past the request's 10-second deadline, `/slow`
+/// sleeping 12 seconds and `/relay` sending a request whose own deadline is
+/// 11 seconds, with `ClientRequest`, to an upstream in the program that
+/// accepts it and never answers. Two clients of the server's each send one
+/// request and read until the connection closes; the upstream records when
+/// the connection to it closes. The program prints what each saw, in that
+/// order, once each has seen it, and then waits until 14 seconds after it
+/// started, so a handler that were resumed would have printed `resumed` by
+/// then.
+const HTTP_HANDLER_DEADLINE: &str = r#"// Handlers that await past the request's one deadline (6.5a §3.1, H9; §3.3.6).
 async fn slow(req: Request) -> Response {
     sleep(Duration::from_millis(12000)).await
     println("resumed")
     Response::text(200, "too late")
 }
 
-async fn main() {
-    let l = match bind("127.0.0.1:0") {
-        Ok(l) => l
-        Err(e) => panic("bind: ${e.message}")
+// Awaits the client, whose own deadline is past the server's.
+async fn relay(upstream: String, req: Request) -> Response {
+    let r = ClientRequest::new(Get, upstream).timeout_ms(11000).send().await
+    println("resumed")
+    match r {
+        Ok(_) => Response::text(200, "answered")
+        Err(e) => Response::text(502, e.message)
     }
-    let port = match l.local_port() {
-        Ok(p) => p
-        Err(e) => panic("local_port: ${e.message}")
+}
+
+// One connection, read and never answered; when it closes, the milliseconds
+// since `started` pushed onto `closed`.
+async fn upstream(l: TcpListener, started: Instant, mut closed: Vec<Int>) {
+    let conn = match l.accept().await {
+        Ok(c) => c
+        Err(e) => panic("accept: ${e.message}")
     }
-    let _ = spawn(Server::new().get("/slow", slow).listen_on(l))
+    let mut open = true
+    while open && started.elapsed().as_millis() < 60000 {
+        match conn.read_timeout(4096, 60000).await {
+            Ok(chunk) => { if chunk.len() == 0 { open = false } }
+            Err(e) => {
+                match e.kind {
+                    TimedOut => {}
+                    _ => open = false
+                }
+            }
+        }
+    }
+    if !open { closed.push(started.elapsed().as_millis()) }
+    let _ = conn.close().await
+}
+
+// One request for `path` to the server on `port`, read until the connection
+// closes: the bytes that came, and the milliseconds since `started` at which
+// it closed.
+async fn asked(port: Int, path: String, started: Instant) -> [Int] {
     let s = match connect("127.0.0.1:${port}").await {
         Ok(s) => s
         Err(e) => panic("connect: ${e.message}")
     }
-    let started = Instant::now()
-    let _ = match s.write(bytes_from_string("GET /slow HTTP/1.1\r\nHost: h\r\n\r\n")).await {
+    let request = "GET ${path} HTTP/1.1\r\nHost: h\r\n\r\n"
+    let _ = match s.write(bytes_from_string(request)).await {
         Ok(n) => n
         Err(e) => panic("write: ${e.message}")
     }
@@ -9986,8 +10018,51 @@ async fn main() {
         }
     }
     let ms = started.elapsed().as_millis()
-    println("response bytes ${got}")
-    println("closed after ms ${ms}")
+    let _ = s.close().await
+    [got, ms]
+}
+
+fn listener() -> TcpListener {
+    match bind("127.0.0.1:0") {
+        Ok(l) => l
+        Err(e) => panic("bind: ${e.message}")
+    }
+}
+
+fn port_of(l: TcpListener) -> Int {
+    match l.local_port() {
+        Ok(p) => p
+        Err(e) => panic("local_port: ${e.message}")
+    }
+}
+
+async fn main() {
+    let l = listener()
+    let port = port_of(l)
+    let u = listener()
+    let to = "http://127.0.0.1:${port_of(u)}/never"
+    let _ = spawn(
+        Server::new().get("/slow", slow).get("/relay", |req: Request| relay(to, req)).listen_on(l),
+    )
+    let closed: Vec<Int> = Vec::new()
+    let started = Instant::now()
+    let _ = spawn(upstream(u, started, closed))
+    let a = spawn(asked(port, "/slow", started))
+    let b = spawn(asked(port, "/relay", started))
+    let slow_saw = a.join().await
+    let relay_saw = b.join().await
+    println("slow: response bytes ${slow_saw[0]}")
+    println("slow: closed after ms ${slow_saw[1]}")
+    println("relay: response bytes ${relay_saw[0]}")
+    println("relay: closed after ms ${relay_saw[1]}")
+    while closed.len() == 0 && started.elapsed().as_millis() < 30000 {
+        sleep(Duration::from_millis(50)).await
+    }
+    if closed.len() == 0 {
+        println("upstream: not closed after ms ${started.elapsed().as_millis()}")
+    } else {
+        println("upstream: closed after ms ${closed.get(0).unwrap_or(-1)}")
+    }
     let left = 14000 - started.elapsed().as_millis()
     if left > 0 { sleep(Duration::from_millis(left)).await }
     exit(0)
@@ -9995,12 +10070,16 @@ async fn main() {
 "#;
 
 /// The request's one deadline covers its handler (6.5a spec §3.1, H9, §5
-/// item 3; the server's half, the client's in a later part): a handler that
-/// awaits past `SERVER_REQUEST_MS`, 10 seconds, has its connection closed
-/// with no response at about 10 seconds, and is never resumed. The program
-/// is written to `nova-http-test-deadline`, not a golden, so neither walk
-/// waits for it, and run once, under `nova run`. The bounds are wide (6.4's
-/// lesson, slow runners): at least 9.5 seconds, at most 60.
+/// item 3), and the client's own deadline closes the client's socket
+/// (§3.3.6): a handler that awaits past `SERVER_REQUEST_MS`, 10 seconds,
+/// sleeping or awaiting the client, has its connection closed with no
+/// response at about 10 seconds, and is never resumed; the request the
+/// second handler was sending goes on in the client's own task, and the
+/// upstream sees its connection closed at about 11 seconds, that request's
+/// own deadline. The program is written to `nova-http-test-deadline`, not a
+/// golden, so neither walk waits for it, and run once, under `nova run`.
+/// The bounds are wide (6.4's lesson, slow runners): at least 9.5 seconds
+/// for the server's cut and 10.5 for the client's, at most 60 each.
 #[test]
 fn http_handler_deadline() {
     let dir = std::env::temp_dir().join("nova-http-test-deadline");
@@ -10016,15 +10095,28 @@ fn http_handler_deadline() {
         .success();
     let stdout = String::from_utf8_lossy(&out.get_output().stdout).replace("\r\n", "\n");
     let lines: Vec<&str> = stdout.lines().collect();
-    assert_eq!(lines.len(), 2, "stdout: {stdout}");
-    assert_eq!(lines[0], "response bytes 0", "stdout: {stdout}");
-    let ms: u64 = lines[1]
-        .strip_prefix("closed after ms ")
-        .and_then(|n| n.parse().ok())
-        .unwrap_or_else(|| panic!("stdout: {stdout}"));
+    assert_eq!(lines.len(), 5, "stdout: {stdout}");
+    let ms = |line: &str, prefix: &str| -> u64 {
+        line.strip_prefix(prefix)
+            .and_then(|n| n.parse().ok())
+            .unwrap_or_else(|| panic!("stdout: {stdout}"))
+    };
+    assert_eq!(lines[0], "slow: response bytes 0", "stdout: {stdout}");
+    let slow = ms(lines[1], "slow: closed after ms ");
     assert!(
-        (9_500..=60_000).contains(&ms),
-        "closed after {ms} ms, not within 9.5 to 60 s: {stdout}"
+        (9_500..=60_000).contains(&slow),
+        "/slow closed after {slow} ms, not within 9.5 to 60 s: {stdout}"
+    );
+    assert_eq!(lines[2], "relay: response bytes 0", "stdout: {stdout}");
+    let relay = ms(lines[3], "relay: closed after ms ");
+    assert!(
+        (9_500..=60_000).contains(&relay),
+        "/relay closed after {relay} ms, not within 9.5 to 60 s: {stdout}"
+    );
+    let upstream = ms(lines[4], "upstream: closed after ms ");
+    assert!(
+        (10_500..=60_000).contains(&upstream),
+        "the upstream's connection closed after {upstream} ms, not within 10.5 to 60 s: {stdout}"
     );
     let _ = std::fs::remove_dir_all(&dir);
 }
@@ -10224,6 +10316,16 @@ fn http_client_redirects_runs() {
     golden_three_ways("http_client_redirects", true);
 }
 
+/// A handler that awaits the client, the gate's case (6.5a spec §5 item 1,
+/// §12): two servers in the program, the second's handler awaiting `get` to
+/// the first and answering with what it got, and a handler suspended at
+/// `sleep` while the same server answers another request, in an order the
+/// program enforces; under `nova run`, `nova build` and GC stress.
+#[test]
+fn http_handler_awaits_runs() {
+    golden_three_ways("http_handler_awaits", true);
+}
+
 /// `std/http`'s client reading large bodies (6.5a spec §3.3.4, §6 item 4):
 /// the same body with `content-length`, chunked in 4 KiB chunks and to the
 /// close, each read whole within a bound that a client joining its pieces
diff --git a/crates/nova-cli/tests/wasm_tests.rs b/crates/nova-cli/tests/wasm_tests.rs
index 2d5d7c94..0c651a4f 100644
--- a/crates/nova-cli/tests/wasm_tests.rs
+++ b/crates/nova-cli/tests/wasm_tests.rs
@@ -3083,6 +3083,7 @@ const LEFT_OUT: &[(&str, &str)] = &[
     ("http_client_large", "std/http, std/net, std/process"),
     ("http_client_redirects", "std/http, std/net, std/process"),
     ("http_client_timeouts", "std/http, std/net, std/process"),
+    ("http_handler_awaits", "std/http, std/net, std/process"),
     ("http_keepalive", "std/http, std/net"),
     ("http_limits", "std/http"),
     ("http_malformed", "std/http"),
diff --git a/crates/nova-driver/tests/index_complete.rs b/crates/nova-driver/tests/index_complete.rs
index 588126ee..22517791 100644
--- a/crates/nova-driver/tests/index_complete.rs
+++ b/crates/nova-driver/tests/index_complete.rs
@@ -259,8 +259,9 @@ fn every_name_in_the_corpora_is_indexed() {
     // after `regex_replace` and `regex_api`, 195 after `regex_limits` and
     // `regex_linear`, 196 after `regex_tour`; 200 after 6.5a added
     // `http_client_api`, `http_client_framing`, `http_client_timeouts` and
-    // `http_client_large`, 201 after `http_client_redirects`.
-    assert_eq!(programs.len(), 201, "{programs:#?}");
+    // `http_client_large`, 201 after `http_client_redirects`, 202 after
+    // `http_handler_awaits`.
+    assert_eq!(programs.len(), 202, "{programs:#?}");
     let mut files = 0;
     let mut failures: Vec<String> = Vec::new();
     for (k, path) in programs.iter().enumerate() {
@@ -297,8 +298,9 @@ fn every_name_in_the_corpora_is_indexed() {
     // after `regex_replace` and `regex_api`, 230 after `regex_limits` and
     // `regex_linear`, 231 after `regex_tour`; 235 after 6.5a added
     // `http_client_api`, `http_client_framing`, `http_client_timeouts` and
-    // `http_client_large`, 236 after `http_client_redirects`.
-    assert_eq!(files, 236);
+    // `http_client_large`, 236 after `http_client_redirects`, 237 after
+    // `http_handler_awaits`.
+    assert_eq!(files, 237);
     failures.sort();
     failures.dedup();
     assert!(
diff --git a/tests/runtime/http_handler_awaits.nova b/tests/runtime/http_handler_awaits.nova
new file mode 100644
index 00000000..64a2b400
--- /dev/null
+++ b/tests/runtime/http_handler_awaits.nova
@@ -0,0 +1,116 @@
+// A handler that awaits the client, the gate's case (6.5a spec §5 item 1,
+// §12): two `Server`s in this program, each on a port it bound itself. The
+// second's `/relay` handler awaits `get` to the first and answers with what
+// it got; the program, as a client, `get`s `/relay` and prints the first's
+// body. Then the second's `/slow` handler awaits `sleep` until its `/quick`
+// handler has answered another request, so the same server answers a second
+// request while a handler is suspended at an `.await`. The order is the
+// program's, each step waiting for the one before it, never the
+// scheduler's: the program asks for `/quick` once `/slow` has started, and
+// `/slow` answers once `/quick` has. No host but `127.0.0.1` is named. The
+// servers serve until the program ends, so it ends with `exit`.
+
+// The longest `/slow` waits for `/quick`, and the program for `/slow` to
+// start.
+const BOUND_MS: Int = 10000
+
+// The first server's one route.
+async fn greeting(req: Request) -> Response {
+    let agent = req.headers.get("user-agent").unwrap_or("-")
+    Response::text(200, "hello from the first server, to ${agent}")
+}
+
+// `/relay`: the first server's answer, awaited, then passed on.
+async fn relay(first: String, req: Request) -> Response {
+    match get("${first}/greeting").await {
+        Ok(r) => {
+            let said = r.body.to_string().unwrap_or("?")
+            Response::text(200, "the first server answered ${r.status}: ${said}")
+        }
+        Err(e) => Response::text(502, "the first server did not answer: ${e.message}")
+    }
+}
+
+// Whether `log` holds `entry`.
+fn logged(log: Vec<String>, entry: String) -> Bool {
+    let mut i = 0
+    while i < log.len() {
+        if log.get(i).unwrap_or("") == entry { return true }
+        i = i + 1
+    }
+    false
+}
+
+// `/slow`: suspended at `sleep`, again and again, until `/quick` has
+// answered, or `BOUND_MS` has passed.
+async fn slow(mut log: Vec<String>, req: Request) -> Response {
+    log.push("slow: started")
+    let started = Instant::now()
+    while !logged(log, "quick: answered") && started.elapsed().as_millis() < BOUND_MS {
+        sleep(Duration::from_millis(10)).await
+    }
+    let first = logged(log, "quick: answered")
+    log.push("slow: answered")
+    Response::text(200, "quick was answered first: ${first}")
+}
+
+// `/quick`: answers at once.
+async fn quick(mut log: Vec<String>, req: Request) -> Response {
+    log.push("quick: answered")
+    Response::text(200, "quick")
+}
+
+// A response's status and body, or the error's message.
+fn shown(label: String, r: Result<Response, HttpError>) -> String {
+    match r {
+        Ok(resp) => "${label}: ${resp.status} ${resp.body.to_string().unwrap_or("?")}"
+        Err(e) => "${label}: no response: ${e.message}"
+    }
+}
+
+fn listener() -> TcpListener {
+    match bind("127.0.0.1:0") {
+        Ok(l) => l
+        Err(e) => panic("bind: ${e.message}")
+    }
+}
+
+fn port_of(l: TcpListener) -> Int {
+    match l.local_port() {
+        Ok(p) => p
+        Err(e) => panic("local_port: ${e.message}")
+    }
+}
+
+async fn main() {
+    let l1 = listener()
+    let l2 = listener()
+    let first = "http://127.0.0.1:${port_of(l1)}"
+    let second = "http://127.0.0.1:${port_of(l2)}"
+    let log: Vec<String> = Vec::new()
+    let _ = spawn(Server::new().get("/greeting", greeting).listen_on(l1))
+    let app = Server::new()
+        .get("/relay", |req: Request| relay(first, req))
+        .get("/slow", |req: Request| slow(log, req))
+        .get("/quick", |req: Request| quick(log, req))
+    let _ = spawn(app.listen_on(l2))
+
+    // The program asks the second server, whose handler asks the first.
+    println(shown("relay", get("${second}/relay").await))
+
+    // `/slow` asked from a task of its own; once its handler has started,
+    // and is waiting, `/quick`.
+    let pending = spawn(get("${second}/slow"))
+    let waited = Instant::now()
+    while !logged(log, "slow: started") && waited.elapsed().as_millis() < BOUND_MS {
+        sleep(Duration::from_millis(10)).await
+    }
+    println(shown("quick", get("${second}/quick").await))
+    println(shown("slow", pending.join().await))
+    let mut i = 0
+    while i < log.len() {
+        println("log: ${log.get(i).unwrap_or("-")}")
+        i = i + 1
+    }
+    exit(0)
+}
diff --git a/tests/runtime/http_handler_awaits.stdout b/tests/runtime/http_handler_awaits.stdout
new file mode 100644
index 00000000..35d56d14
--- /dev/null
+++ b/tests/runtime/http_handler_awaits.stdout
@@ -0,0 +1,6 @@
+relay: 200 the first server answered 200: hello from the first server, to nova
+quick: 200 quick
+slow: 200 quick was answered first: true
+log: slow: started
+log: quick: answered
+log: slow: answered
````

- [ ] **Step 3: Run.** The build, `S` in three runs (prefix `s6`) and `SH
  > "$P/exec65/sh-6.txt" 2>&1` with its build. Expected: each build
  `Finished`; `1347 1 8`, `2 0 0`, `1599 0 1`: `2948 1 9 117` (one more,
  `http_handler_awaits_runs`; `http_handler_deadline` was there); `SH`
  73 passed, 3 ignored. The replay ran this step just after the
  container restarted, on a slower machine: 183, 11 and 361 s, `SH`
  238.55 s; 9,339 MiB before the third run (no `dedup.py`), 6,851 right
  after it. Then `cleantmp`.
- [ ] **Step 4: The checks,** as in Task 1, Step 5. Expected: as there.
- [ ] **Step 5: Commit.** `git add -A`; `git status --short` lists 2 `A`
  and 3 `M`; `git commit -F "$P/exec65/msg-65-t6.txt"`. `git diff --stat
  66fa4cf7 HEAD -- . ':(exclude)docs/superpowers'` prints nothing.

### Task 7: docs: the client and the handlers in 20-STDLIB.md, and the READMEs

**Files:** modify `nova-spec/20-STDLIB.md` (§6's dated amendment after
2026-10-21's: the signatures and the bullets on the handlers, the client,
its `Response`, `json_body`, the wire, URLs, framing, redirects, the
deadline and the limits, the errors, name lookups and what is not yet
built; §1's dated note) and `nova-spec/60-EXAMPLES.md` (a dated note
after §5's). The READMEs and the module docs changed with their code
(Tasks 1 to 5; ruling (d)).

- [ ] **Step 1: The message and the scripts.**

```sh
cat > "$P/exec65/msg-65-t7.txt" <<'EOF'
docs: the client and the handlers in 20-STDLIB.md, and the READMEs

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  `claims67.py`, the amendment against the claims list (ruling (g)):

```sh
cat > "$P/exec65/claims67.py" <<'NOVA_65_EOF'
#!/usr/bin/env python3
"""claims67.py: nova-spec/20-STDLIB.md §6's 6.5a amendment against the
prototype's claims list (part 4b; the main session's ruling (g), 6.4's
V2: no doc claims more than the code), run from the repository's root at
Tasks 7 and 8. The amendment is the text from its own dated line,
"**Amended <day> (branch `claude/loving-archimedes-frtf5q-65a`, ADR" with
"0067): the client over plain HTTP" after it, to the `nova` block of the
section's old text ("module std.http" then "// === Client === //").

left out: the 11 claims no test holds stay out of the amendment, each
  checked by the words that would make it (in the bullet that would hold
  it, where a word occurs elsewhere for another reason): the default
  deadline, the default port, `host` without the scheme's own port, a host
  name through the client's URL, `content-length: 0` for a `PUT` or
  `PATCH`, a request's own `transfer-encoding`, a NUL in a header's value,
  the write under the deadline, a failed write's or read's `Transport`,
  the close after an ordinary response, and a timed-out lookup as the
  client's `Timeout`.
in part: the 5 claims held only in part are there, each by its words, for
  the review (the plan's Review Focus names them): `Resolve`'s row, "none
  holds more of the URL than its host and port", the bare `TimedOut`'s
  E0001, the named `fn`'s and the unawaited `dispatch`'s E0010 under "no
  longer compiles", and "Not yet".
Prints each check and `claims: ok` or `claims: FAILED`.
"""
import re
import sys

PATH = "nova-spec/20-STDLIB.md"
text = open(PATH, encoding="utf-8").read()
start = re.search(r"(?m)^\*\*Amended (?:\d{4}-\d{2}-\d{2}|2026-12-\.\.) \(branch "
                  r"`claude/loving-archimedes-frtf5q-65a`, ADR\n0067\): the client over plain HTTP", text)
if not start:
    sys.exit("claims: FAILED: the amendment's dated line is not there")
FENCE = "`" * 3  # a code fence, written so that no fence breaks the plan's own
end = text.index(FENCE + "nova\nmodule std.http\n\n// === Client === //", start.start())
amend = text[start.start():end]
flat = " ".join(amend.split())


def bullet(title):
    m = re.search(r"(?ms)^- \*\*%s(.*?)(?=^- \*\*|\Z)" % re.escape(title), amend)
    return " ".join(m.group(1).split()) if m else None


WIRE, URLS = bullet("The request on the wire:**"), bullet("URLs:**")
LIMITS, LOOKUPS, ERRORS = bullet("The deadline and the limits.**"), bullet("Name lookups.**"), bullet("Errors.**")
LEFT_OUT = [
    ("A.1 the default deadline, 30,000 ms", flat, r"30,000|30000|\b30 s\b|30 seconds"),
    ("A.2 the default port, 80", flat, r"\b80\b|\b443\b"),
    ("A.3 host without the scheme's own port", flat, r"scheme's own"),
    ("A.4 a host name through the client's URL", URLS, r"host name|looked up"),
    ("A.5 content-length: 0 for a PUT or PATCH", WIRE, r"`PUT`|`PATCH`"),
    ("A.6 a request's own transfer-encoding not sent", WIRE, r"transfer-encoding"),
    ("A.7 a NUL in a header's value", WIRE, r"NUL"),
    ("A.8 the write under the deadline", LIMITS, r"\bwrites?\b"),
    ("A.9 a failed write's or read's Transport", flat, r"stream's|a write or a read"),
    ("A.10 the close after an ordinary response", flat, r"closed after the response"),
    ("A.11 a timed-out lookup as the client's Timeout", LOOKUPS, r"`Timeout`"),
]
IN_PART = [
    ("B.1 Resolve's row", "| `Resolve` | the URL's host could not be looked up |"),
    ("B.2 no message holds more of the URL than its host and port",
     "none holds more of the URL than its host and port"),
    ("B.3 a bare TimedOut is E0001", "a bare `TimedOut` in a `match` on an `HttpError`'s kind is E0001"),
    ("B.4 the old handler form no longer compiles", "A handler written as `fn(Request) -> Response` no longer compiles"),
    ("B.5 what is not yet built", "**Not yet.**"),
]
bad = 0
for name, where, rx in LEFT_OUT:
    if where is None:
        print(f"FAIL {name}: its bullet is not there"); bad += 1; continue
    hit = re.search(rx, where)
    print(f"{'FAIL' if hit else 'ok'} left out: {name}" + (f" (found {hit.group(0)!r})" if hit else ""))
    bad += bool(hit)
for name, words in IN_PART:
    ok = " ".join(words.split()) in flat
    print(f"{'ok' if ok else 'FAIL'} in part, kept: {name}")
    bad += not ok
print(f"claims: amendment {amend.count(chr(10))} lines; " + ("ok" if not bad else f"FAILED ({bad})"))
sys.exit(1 if bad else 0)
NOVA_65_EOF
```

  `redate.sh`, each record's own date (ruling (a)), for this task and
  Task 8:

```sh
cat > "$P/exec65/redate.sh" <<'NOVA_65_EOF'
#!/usr/bin/env bash
# redate.sh [--check] docs|records DATE: date a commit's own records
# DATE (YYYY-MM-DD, the commit's day in UTC), as the main session's ruling
# (a) has it: ADR 0067's Status and every dated note take the day of the
# commit that writes them. The split carries the placeholder 2026-12-..
# in each place; this script writes DATE there.
#   docs:    Task 7's commit, three places: nova-spec/20-STDLIB.md's §1
#            note, "**Amended DATE (branch `...`," and its §6 amendment,
#            "**Amended DATE (branch `...`, ADR"; and
#            nova-spec/60-EXAMPLES.md's note, the same words.
#   records: Task 8's commit, nine places: ADR 0067's Status, "Accepted
#            (DATE). Branch `...`"; the plan's 6.5a note, "**Amended DATE
#            (6.5a, branch `...`,"; and the seven notes "**Amended DATE
#            (branch `...`, ADR" (the master spec's, ADR 0009's, 0013's,
#            0019's, 0046's two and 0047's). The CHANGELOG's entries
#            carry no day.
# Each place is found by the words around it, never by its date alone,
# and rewritten whatever date (or placeholder) it holds, so the script can
# run again; with --check nothing is written, and a place holding the
# placeholder or another day fails. Then it checks, against 0e2fbc7a over
# the set's files alone: each place holds DATE; no line the set removes
# holds a date; and every other date in the lines it adds is history, each
# found by its own words and exactly as written, whatever DATE is: in
# 20-STDLIB.md the amendment of 2026-10-21; in ADR 0067 the user's
# decisions of 2026-12-07, the spec's approval, H13, H14 and H15 of
# 2026-12-08, the prototype's runs of 2026-12-08 and 20-STDLIB.md's
# amendment of 2026-10-21; in the plan's note the prototype's runs. On
# 2026-12-08 the history's day could be a record's own: only the words
# tell them apart. Dates in file names (DATE-phase-...) are names, not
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
OWN = r"\d{4}-\d{2}-\d{2}|2026-12-\.\."
B = re.escape("`claude/loving-archimedes-frtf5q-65a`")
ADR, PLAN, MS = "docs/adr/0067-the-http-client-and-handlers-that-await.md", "docs/phase-6-plan.md", "nova-spec/00-MASTER-SPEC.md"
STDLIB, EXAMPLES = "nova-spec/20-STDLIB.md", "nova-spec/60-EXAMPLES.md"
NOTES = [(MS, 1), ("docs/adr/0009-async-execution-model.md", 1), ("docs/adr/0013-io-poller.md", 1),
         ("docs/adr/0019-offset-table-intrinsic-boundary.md", 1),
         ("docs/adr/0046-the-blog-and-what-std-gains-for-it.md", 2), ("docs/adr/0047-phase-4-boundary.md", 1)]
NOTE = r"(?m)^(\s*\*\*Amended )(%s)( \(branch %s, ADR)$" % (OWN, B)
SETS = {
    "docs": ([STDLIB, EXAMPLES], [
        ("20-STDLIB.md's §1 note", STDLIB, r"(?m)^(\*\*Amended )(%s)( \(branch %s,)$" % (OWN, B), 1),
        ("20-STDLIB.md's §6 amendment", STDLIB, NOTE, 1),
        ("60-EXAMPLES.md's note", EXAMPLES, NOTE, 1),
    ]),
    "records": ([ADR, "CHANGELOG.md", PLAN] + [f for f, _ in NOTES], [
        ("ADR 0067's Status", ADR, r"(?m)^(Accepted \()(%s)(\)\. Branch %s)$" % (OWN, B), 1),
        ("the plan's 6.5a note", PLAN, r"(?m)^(\*\*Amended )(%s)( \(6\.5a, branch %s,)$" % (OWN, B), 1),
    ] + [(f"the note in {f}", f, NOTE, n) for f, n in NOTES]),
}
# History, each by its words: (file, pattern whose group 1 is the date, the date, how many).
HISTORY = [
    (STDLIB, r"The (%s) amendment's" % DATE, "2026-10-21", 1),
    (ADR, r"approved on (%s) with H13" % DATE, "2026-12-08", 1),
    (ADR, r"prototype on Linux on (%s) and labelled" % DATE, "2026-12-08", 1),
    (ADR, r"The user's decisions of (%s), after" % DATE, "2026-12-07", 1),
    (ADR, r"those two, of (%s), stand" % DATE, "2026-12-08", 1),
    (ADR, r"\*\*H14\*\* \"[^\"]*\" \((%s)\)" % DATE, "2026-12-08", 1),
    (ADR, r"\*\*H13\*\* \"[^\"]*\" \((%s)\)" % DATE, "2026-12-08", 1),
    (ADR, r"Measured in the prototype on Linux on (%s) \(4 cores" % DATE, "2026-12-08", 1),
    (ADR, r"The user's ruling of (%s) on these figures" % DATE, "2026-12-08", 1),
    (ADR, r"has a dated amendment after (%s)'s" % DATE, "2026-10-21", 1),
    (PLAN, r"measured in the prototype on Linux on (%s)\." % DATE, "2026-12-08", 1),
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
                        "--src-prefix=a/", "--dst-prefix=b/", "-U0", "0e2fbc7a", "--", *FILES],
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
NOVA_65_EOF
```

- [ ] **Step 2: The check, before the patch.** `python3 -I
  "$P/exec65/claims67.py"; echo "exit $?"`. Expected: `claims: FAILED:
  the amendment's dated line is not there` and `exit 1`.
- [ ] **Step 3: The docs.** `patch_block t7-code` (the block below).

<!-- patch t7-code -->
````diff
diff --git a/nova-spec/20-STDLIB.md b/nova-spec/20-STDLIB.md
index e443539a..f5c28a56 100644
--- a/nova-spec/20-STDLIB.md
+++ b/nova-spec/20-STDLIB.md
@@ -110,6 +110,13 @@ names it; `\d`, `\w`, `\s`, `\b` and `(?i)` are ASCII; without `m`,
 does; and matching takes time linear in the text. The name `regex` is
 std's, as `dom` and `ui` are.
 
+**Amended 2026-12-.. (branch `claude/loving-archimedes-frtf5q-65a`,
+ADR 0067): `std/http`'s client** is built, over plain HTTP: `get`, `post`
+and `ClientRequest`, native only, as the server is; an `https` URL is
+refused, and HTTPS waits for 6.5b. The index's line for `std/http`,
+"HTTP client + server", stays as written. A handler now awaits, `fn(Request)
+-> Future<Response>`. §6 has the details.
+
 ---
 
 ## 2. `std/core` — Foundational Types
@@ -657,6 +664,253 @@ still not shipped
 (`docs/superpowers/specs/2026-10-21-phase-4-7-fullstack-blog-design.md` §3;
 ADR 0046).
 
+**Amended 2026-12-.. (branch `claude/loving-archimedes-frtf5q-65a`, ADR
+0067): the client over plain HTTP, and handlers that await.** A handler is
+`fn(Request) -> Future<Response>`, and `Server` awaits it under the
+request's one deadline; the client, `get`, `post` and `ClientRequest`,
+sends a request over plain HTTP and returns the server's own `Response`.
+Both are written in Nova in `std/http/lib.nova`, over `std/net` and two
+runtime functions, `http_parse_response` and `net_connect_timeout`, and
+are native only: on WASM `get` is E0092, as `Server` is
+(`docs/superpowers/specs/2026-12-08-phase-6-5a-the-http-client-and-handlers-that-await-design.md`;
+ADR 0067). The 2026-10-21 amendment's "A handler is still synchronous"
+stays as it was written, true until this one.
+
+```nova
+// A router: each handler is an `async fn` from a `Request` to a `Response`, or a closure that calls one.
+pub record Server { /* private: the routes, the fallback */ }
+impl Server {
+    // A server with no routes and no fallback.
+    pub fn new() -> Server
+    // A copy of this server with one more route: `GET` requests whose path matches `pattern` go to `handler`.
+    pub fn get(self, pattern: String, handler: fn(Request) -> Future<Response>) -> Server
+    // The same, for `POST`.
+    pub fn post(self, pattern: String, handler: fn(Request) -> Future<Response>) -> Server
+    // The same, for `PUT`.
+    pub fn put(self, pattern: String, handler: fn(Request) -> Future<Response>) -> Server
+    // The same, for `DELETE`.
+    pub fn delete(self, pattern: String, handler: fn(Request) -> Future<Response>) -> Server
+    // The same, for `method`.
+    pub fn route(self, method: Method, pattern: String, handler: fn(Request) -> Future<Response>) -> Server
+    // A copy of this server whose `handler` answers each `GET` request no route matches.
+    pub fn fallback(self, handler: fn(Request) -> Future<Response>) -> Server
+    // The response to `req`, from the handler that answers it, once that handler has finished.
+    pub async fn dispatch(self, req: Request) -> Response
+    // Serves HTTP on `addr` until the process is asked to stop, as before.
+    pub async fn listen(self, addr: String) -> Result<(), IoError>
+    // Serves HTTP on a listener already bound, as before.
+    pub async fn listen_on(self, l: TcpListener) -> Result<(), IoError>
+}
+
+// Sends a `GET` request to `url` and returns the response, after any redirects.
+pub async fn get(url: String) -> Result<Response, HttpError>
+// Sends a `POST` request to `url` carrying `body`, sent as `content_type`, and returns the response, after any redirects.
+pub async fn post(url: String, content_type: String, body: Bytes) -> Result<Response, HttpError>
+
+// A request for the client to send: a method, a URL, headers and a body, and the limits it is sent within.
+pub record ClientRequest { /* private: the method, the URL, the headers, the body, the deadline, the two limits */ }
+impl ClientRequest {
+    // A request for `method` to `url`, with no headers or body of its own, under the default limits.
+    pub fn new(method: Method, url: String) -> ClientRequest
+    // A copy of this request that sends the header `name` with `value`, in place of any value it gave that name before.
+    pub fn header(self, name: String, value: String) -> ClientRequest
+    // A copy of this request that sends `body`.
+    pub fn body(self, body: Bytes) -> ClientRequest
+    // A copy of this request that gives up once `ms` milliseconds have passed, from the start of `send` to the end of the response.
+    pub fn timeout_ms(self, ms: Int) -> ClientRequest
+    // A copy of this request that refuses a response whose body is longer than `n` bytes.
+    pub fn max_body_bytes(self, n: Int) -> ClientRequest
+    // A copy of this request that follows at most `n` redirects.
+    pub fn max_redirects(self, n: Int) -> ClientRequest
+    // Sends the request and returns the response, after any redirects.
+    pub async fn send(self) -> Result<Response, HttpError>
+}
+
+impl Response {
+    // The body parsed as JSON.
+    pub fn json_body(self) -> Result<JsonValue, JsonError>
+}
+
+// Why reading or parsing a request failed, or why a request the client sent got no response it could read.
+pub type HttpErrorKind =
+    | HeadTooLarge | TooManyHeaders | BadRequestLine | BadHeader | BadNewline
+    | IncompleteHeadFields | SliceOutOfBuffer | InvalidUtf8 | BodyTooLarge | Transport
+    // The client's seven, appended after `Transport`.
+    | InvalidUrl | Resolve | Connect | Timeout | Tls | TooManyRedirects | BadResponse
+```
+
+- **Handlers.** A handler is `fn(Request) -> Future<Response>`, the type a
+  named `async fn` from a `Request` to a `Response` has: such an `async fn`,
+  passed by its name, as in `.get("/", home)`, or, where it needs values
+  from around it, a closure that calls one, as in `|req: Request|
+  page(store, req)`. A closure's own body cannot await (`.await` in one is
+  E0086), so a handler that awaits in its own body is a named `async fn`.
+  `dispatch` is an `async fn`: it awaits the handler that answers, and its
+  caller awaits it. The server awaits `dispatch` and the response's write
+  as one future under the request's one deadline, 10 seconds from when it
+  takes the request up, so the deadline covers every await of the handler:
+  past it the connection closes without a response, and the handler is
+  never resumed. A handler runs in turns: at each `.await` in it, the
+  handlers of other connections run, so what they share, such as a store
+  or a session table, can change between two lines of one handler. **A
+  handler written as `fn(Request) -> Response` no longer compiles,** which
+  `docs/stability.md`'s "Before 1.0.0" allows, this amendment's spec and
+  ADR 0067 standing in for the RFC:
+
+  > A handler is now `fn(Request) -> Future<Response>`: write it as an
+  > `async fn` that takes a `Request` and returns a `Response`, and pass
+  > its name, as in `.get("/", home)`; where it needs values from around
+  > it, pass a closure that calls one, as in `|req: Request| page(store,
+  > req)`. A closure that returns a `Response` itself, such as `|_|
+  > Response::text(200, "hi")`, is now E0010. `dispatch` is awaited:
+  > `app.dispatch(req).await`.
+
+  The E0010 reads "argument has type `fn(Request) -> Response` but
+  `fn(Request) -> Future<Response>` was expected".
+- **The client.** `get(url)` is `ClientRequest::new(Get, url).send()`, and
+  `post(url, content_type, body)` is `ClientRequest::new(Post,
+  url).header("content-type", content_type).body(body).send()`.
+  `ClientRequest`'s fields are private: it is built by `new`, and each of
+  `header`, `body`, `timeout_ms`, `max_body_bytes` and `max_redirects`
+  returns a copy and leaves the request it is called on as it was, so calls
+  chain, and a redirect never changes the caller's request. `send` runs the
+  exchange in a task of its own and waits for it, other tasks running
+  meanwhile; abandoning the call, as a `timeout` around it or a server's
+  request deadline does, leaves that task to finish within the request's
+  own deadline and close its connection. A `main` that returns waits for
+  that task, up to that deadline, before the program ends; `exit` ends the
+  program at once. A response of any status is `Ok`, a `404` or a `500`
+  among them; an `Err` is a request that got no response the client could
+  read.
+- **The `Response` the client returns** is the server's own record. Its
+  header names are lower-cased, each value without the spaces and tabs
+  around it; a name sent more than once has its values joined with `", "`
+  in the order they came, except `set-cookie`, of which the last is kept;
+  `connection`, `keep-alive` and `transfer-encoding` are removed; and
+  `content-length` is set to the body's length, except in the answer to a
+  `HEAD` and in a `304`, where it is kept as sent. Its `body` is decoded
+  from its framing, and is empty in the answer to a `HEAD`, a `204` and a
+  `304`. Its `cookies` are empty: `set-cookie` is not parsed. Which URL
+  answered, after redirects, is not recorded.
+- **`json_body()`** is `parse` of the body read as UTF-8; a body that is
+  not UTF-8 is a `JsonError` whose `msg` is `the body is not valid UTF-8`,
+  at 0. It does not look at `content-type`.
+- **The request on the wire:** the request line, the method as written and
+  the URL's target, then `host` from the URL's host and port, `user-agent:
+  nova`, `connection: close`, and `content-length` for a body, and as `0`
+  for a `POST` without one; then the request's own headers, each name
+  lower-cased, a second `header` call with a name replacing the first; a
+  blank line; and the body. A request's own `host` or `user-agent` is sent
+  in place of the client's; its own `content-length` and `connection` are
+  not sent. A method that is not an HTTP token is `BadRequestLine`; a
+  header name that is not a token, or a value holding a carriage return
+  or a line feed, is `BadHeader`, naming the header.
+- **URLs:** `http://` or `https://`, the scheme in either case, then a
+  host, an optional port from 1 to 65535, and an optional path and query.
+  A host is made of ASCII letters, digits, `-` and `.`, or is an IPv6
+  address in brackets, which is checked as one only when it is connected
+  to (`Connect`, `invalid socket address`). The target the request line
+  carries is the path, `/` when it is empty, then the query as written; a
+  fragment, after `#`, is dropped. Every character must be visible ASCII,
+  `!` to `~`: the client encodes nothing, so a space or a character outside
+  ASCII is refused, and so is user information, `name:password@`, before
+  the host. An `https` URL is refused with `Tls`, `https is not supported
+  yet`.
+- **Framing,** in this order: the answer to a `HEAD`, a `204` and a `304`
+  has no body, whatever its headers say. With `transfer-encoding`, a last
+  coding of `chunked`, in any case, is chunked, and any other is read to
+  the connection's close; `content-length` is then ignored. Otherwise
+  `content-length`, digits only and at most 18 of them, gives exactly how
+  many bytes are read, and bytes after them are left unread; a second
+  `content-length` is `BadResponse`. Otherwise the body is read to the
+  close. A chunk-size line is 1 to 15 hex digits, then any `;` extensions,
+  which are dropped; its line, and every line of a chunked body, may end
+  with a line feed alone; the trailers after the last chunk are read to an
+  empty line, dropped, and count against the head's 65,536 bytes.
+  Interim `1xx` heads, such as `100 Continue` and `103 Early Hints`, are
+  skipped, and a `101` is `BadResponse`. The head is parsed from at most
+  the first 65,536 bytes read, so body bytes read with it never count
+  against it. A body arrives in pieces, joined once, pairwise, so its
+  bytes are copied about `log2` of the number of pieces times, not once a
+  piece.
+- **Redirects:** a `301`, `302`, `303`, `307` or `308` with a `location`
+  is followed, up to `max_redirects`, 10 by default; past them,
+  `TooManyRedirects`, `more than <n> redirects`. With `max_redirects(0)`,
+  or a negative `n`, none is followed, and a redirect is returned as any
+  response is; another `3xx`, or one of these without `location`, is
+  returned as it is. A redirect's body is not read, and its connection is
+  closed. After a `303`, and after a `301` or `302` answering a `POST`,
+  the request goes on as a `GET` (a `HEAD` stays a `HEAD`) without its
+  body, `content-type` and `content-length`; otherwise, and always after a
+  `307` or `308`, with its method and body. The location is resolved
+  against the URL that answered, as RFC 3986 §5.2 resolves a reference: an
+  absolute URL, its scheme in either case; `//` and an authority; a path; a
+  query; anything else a relative path, merged with the current path up to
+  its last `/`; then the path's `.` and `..` segments removed, in every
+  form, and the fragment dropped. A location in another scheme, or one the
+  URL rules refuse, is `BadResponse`, `a redirect's location cannot be
+  followed`, and an `https` one is `Tls`. Once a redirect has led to
+  another host or port, the request's own `authorization`, `cookie` and
+  `host` are not sent again, on that hop or any later one; its other
+  headers are.
+- **The deadline and the limits.** One deadline per `send`, `timeout_ms`,
+  from `send`'s start over every hop: the connect, which closes its socket
+  in progress when the deadline passes, and every read each get what is
+  left of it. Past it, `send` returns `Timeout`, `the request took longer
+  than <ms> ms`, never before the time given; a `timeout_ms` below 1 is
+  `Timeout`. A response's head may be at most 65,536 bytes with at most 100
+  headers, the runtime's walls, which no setting changes (`HeadTooLarge`,
+  `TooManyHeaders`); its body at most `max_body_bytes`, 10,485,760 bytes
+  (10 MiB) by default, under every framing (`BodyTooLarge`), a
+  `content-length` over it refused before the body is read; a negative `n`
+  is taken as 0. One connection per request, with `connection: close`.
+- **Errors.** `HttpErrorKind` gains seven kinds after `Transport`, and
+  `HttpError`'s `message` says what failed; none holds more of the URL
+  than its host and port:
+
+  | Kind | When | Message |
+  |---|---|---|
+  | `InvalidUrl` | a URL the client cannot read | `invalid URL: ` and `the scheme is not http or https`, `no host`, `the host is not a name or an address`, `user information is not supported`, `the port is not a number from 1 to 65535` or `a character that is not visible ASCII` |
+  | `Resolve` | the URL's host could not be looked up | the runtime's, `cannot look up <host>: ` and why |
+  | `Connect` | no address took the connection | `cannot connect to <host>:<port>: ` and the last address's message |
+  | `Timeout` | the deadline passed | `the request took longer than <ms> ms` |
+  | `Tls` | an `https` URL or redirect, in 6.5a | `https is not supported yet` |
+  | `TooManyRedirects` | more than `max_redirects` | `more than <n> redirects` |
+  | `BadResponse` | a response the client cannot read | `the response's head is malformed`, `101 Switching Protocols was not asked for`, `content-length is not a whole number written in digits`, `duplicate Content-Length header`, `malformed chunked body`, `a redirect's location cannot be followed` |
+
+  Reused for the client: `BadRequestLine`, `the method is not an HTTP
+  token`; `BadHeader`, `the header name <n> is not an HTTP token` and `the
+  header <n> holds a carriage return, a line feed or a NUL`;
+  `HeadTooLarge`, `the response's head is longer than 65536 bytes` and
+  `the response's trailers are longer than 65536 bytes`;
+  `TooManyHeaders`, `the response has more than 100 headers`;
+  `InvalidUtf8`, `header value is not valid UTF-8`; `BodyTooLarge`, `the
+  response's body is longer than <n> bytes`; and `Transport`, `connection
+  closed mid-head` and `connection closed mid-body`. The deadline's kind
+  is `Timeout`, not `TimedOut`, which is `std/io`'s `IoErrorKind`'s in
+  every module, `std/http` included: a bare `TimedOut` in a `match` on an
+  `HttpError`'s kind is E0001, a compile error rather than a wrong match.
+  A program that matches `HttpErrorKind` exhaustively needs the seven new
+  arms, or `_`.
+- **Name lookups.** A host name is looked up on a thread of the runtime's
+  while other tasks run, and each address it gives is tried in turn, until
+  one takes the connection; a numeric address is connected with no lookup.
+  This is so for the client's connect, `net_connect_timeout`, and for
+  `std/net`'s `connect`, which runs the same states with no deadline, its
+  Nova code and signature unchanged (§16): it now looks a name up without
+  stopping other tasks and tries every address, and reports a failed
+  lookup as `NotFound`, where it was `Other`. A lookup still running at the
+  deadline is abandoned, and the connect is `TimedOut`, `timed out looking
+  up <host>`. `bind` is unchanged.
+- **Not yet.** HTTPS waits for 6.5b. Not in 6.5a: keep-alive and
+  connection pools, HTTP/2, and a `Client` with settings; proxies from the
+  environment, internationalised host names, a deadline per address or
+  "happy eyeballs", and `bind` off the executor's thread; `set-cookie`
+  parsed into `cookies`, a cookie jar, `content-encoding` such as gzip,
+  streaming bodies, and chunked requests, from the client or to the
+  server; a public `Url` type, a typed JSON decoder, a `ready` helper, and
+  UDP.
+
 ```nova
 module std.http
 
diff --git a/nova-spec/60-EXAMPLES.md b/nova-spec/60-EXAMPLES.md
index cdb4ce15..7af8a0b3 100644
--- a/nova-spec/60-EXAMPLES.md
+++ b/nova-spec/60-EXAMPLES.md
@@ -403,6 +403,16 @@ ToJson/FromJson is implemented as a compiler builtin (Phase 2)"), and the
 given by section here because that file's line numbers move whenever §6 gains
 a note.
 
+**Amended 2026-12-.. (branch `claude/loving-archimedes-frtf5q-65a`, ADR
+0067): `std/http`'s handlers are `fn(Request) -> Future<Response>`.** From
+6.5a a handler is an `async fn` from a `Request` to a `Response`, passed by
+its name, or a closure that calls one, and `Server` awaits it, so a handler
+can await, the HTTP client among what it awaits (`nova-spec/20-STDLIB.md`
+§6). This listing's `async |..|` closures still do not exist, and a closure
+that returns a `Response` itself, as §3's listing writes its handlers, is
+now E0010; `examples/03-http-server` writes its two as `async fn`s. The
+listings are unchanged.
+
 **AMENDED 2026-09-11: this section's own criterion, the ratio against Bun,
 is no longer unmeasured.** Four cells, two replicates each, `/users`, a
 ten-user collection, 200 connections, 30s after a 5s warmup, pinned and
````

- [ ] **Step 4: The day** (ruling (a), decision 29). `bash
  "$P/exec65/redate.sh" docs "$(date -u +%F)"`. Expected, `DAY` the
  commit's UTC day:

  ```
  redate: 20-STDLIB.md's §1 note (nova-spec/20-STDLIB.md): DAY
  redate: 20-STDLIB.md's §6 amendment (nova-spec/20-STDLIB.md): DAY
  redate: 60-EXAMPLES.md's note (nova-spec/60-EXAMPLES.md): DAY
  redate: history in nova-spec/20-STDLIB.md, /The (DATE) amendment's/: 2026-10-21
  redate: ok
  ```

  The block carries the placeholder `2026-12-..` in each place (decision
  29); the command writes the execution's own day.
- [ ] **Step 5: The checks.** Each a command of its own:

  ```sh
  python3 -I "$P/exec65/claims67.py"; echo "exit $?"
  bash "$P/exec65/redate.sh" --check docs 2026-01-01 | tail -n 1; bash "$P/exec65/redate.sh" --check docs "$(date -u +%F)" | tail -n 1
  git status --short
  ```

  Expected: eleven `ok left out:` lines (A.1 to A.11), five `ok in part,
  kept:` lines (B.1 to B.5), `claims: amendment 247 lines; ok` and `exit
  0`; `redate: FAILED` (a wrong day) then `redate: ok`; ` M
  nova-spec/20-STDLIB.md` and ` M nova-spec/60-EXAMPLES.md`. No build or
  test reads these files (decision 31): the suite does not run.
- [ ] **Step 6: Commit.** `git add -A`; `git status --short` lists 2 `M`;
  `git commit -F "$P/exec65/msg-65-t7.txt"`; then `bash
  "$P/exec65/redate.sh" --check docs "$(TZ=UTC git log -1
  --date=format-local:%Y-%m-%d --format=%ad)" | tail -n 1` prints
  `redate: ok` (if the day turned before the commit, Step 4 runs again and
  the commit is amended, before Task 8). `git diff --stat 54068b11 HEAD
  -- . ':(exclude)docs/superpowers' | tail -n 1` prints `2 files changed,
  3 insertions(+), 3 deletions(-)`: the three dated lines alone, the day
  where the split holds the placeholder.

### Task 8: docs: ADR 0067, the client and handlers that await, and the notes for 6.5a

**Files:** create `docs/adr/0067-the-http-client-and-handlers-that-await.md`;
modify `CHANGELOG.md` (`[Unreleased]`: `### Added`'s client and
`std/net`'s lookups, `### Changed`'s handler type, `dispatch`, the seven
kinds and `connect`'s `NotFound`), `docs/phase-6-plan.md` (the 6.5a note
after 6.5's entry), `nova-spec/00-MASTER-SPEC.md` and ADRs 0009, 0013,
0019, 0046 (two) and 0047 (their dated notes); as §8 lists the records.

- [ ] **Step 1: The message and the records' scripts.**

```sh
cat > "$P/exec65/msg-65-t8.txt" <<'EOF'
docs: ADR 0067, the client and handlers that await, and the notes for 6.5a

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  `cites67.py`, ADR 0067's citations, each `path:line` with the words its
  lines must hold:

```sh
cat > "$P/exec65/cites67.py" <<'NOVA_65_EOF'
#!/usr/bin/env python3
"""cites67.py: the citation check of ADR 0067 (Task 8), run from the
repository's root (as 6.4's cites66.py).

Usage: python3 -I cites67.py [ADR]

Every backticked `path:line` (or `:line`, `:a-b`) in ADR 0067, in order,
is a row of ROWS: (the citation's text, the file it names, words that
must occur in the cited lines). Each row's file must exist in the working
tree (Task 8's, with the records), the lines must exist, the first and
last cited lines must not be blank, and every word must occur within the
cited lines. A citation in the ADR not in ROWS, or out of order, fails.
Prints each row and a last line `cites: ok N` or `cites: FAILED`.
"""
import os
import re
import sys

ADR = sys.argv[1] if len(sys.argv) > 1 else "docs/adr/0067-the-http-client-and-handlers-that-await.md"
PLAN = "docs/phase-6-plan.md"
ENTRY = ["### 6.5 — The HTTP client, and handlers that await", "May split into 6.5a (the client over plain HTTP, and the handlers) and",
         "native program; bundled roots or the system's."]
ROWS = [
    ("`docs/phase-6-plan.md:638-663`", PLAN, ENTRY),
    ("`docs/phase-6-plan.md:112-120`", PLAN, ["- **P8, TechEmpower:** the test types that need no database (JSON,",
                                              "issue #3, E0902 on `sqrt`), and `std/regex` and the HTTP client, with",
                                              "handlers that can await. UDP and Unix sockets, AEAD, `Queue`,"]),
    ("`:638-663`", PLAN, ENTRY),
    ("`docs/phase-6-plan.md:326-330`", PLAN, ["5. **Before the freeze (P9).** What would break, or come harder, after",
                                              "The handler change breaks today's `fn(Request) -> Response`",
                                              "handlers; `ui::ssr`, the examples and the blog move with it."]),
]


def main():
    text = open(ADR, encoding="utf-8").read()
    found = re.findall(r"`[^`\n]*:\d+(?:-\d+)?`", text)
    bad = 0
    if found != [r[0] for r in ROWS]:
        extra = [c for c in found if c not in [r[0] for r in ROWS]]
        print(f"FAIL: the ADR's citations are not ROWS, in order; found {found}; not in ROWS: {extra}")
        bad += 1
    n = 0
    for cite, path, words in ROWS:
        rng = cite.strip("`").rsplit(":", 1)[1]
        a, b = (int(x) for x in rng.split("-")) if "-" in rng else (int(rng), int(rng))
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
        print(f"ok {cite} ({path}:{a}-{b}): {len(words)} words")
    print(f"cites: ok {n}" if not bad else f"cites: FAILED ({bad})")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
NOVA_65_EOF
```

  `recchk67.py`, the hashes and the privacy of the lines the records add,
  that no date placeholder or pending figure is left, and that exactly
  the nine records differ (each of them, and no other file):

```sh
cat > "$P/exec65/recchk67.py" <<'NOVA_65_EOF'
#!/usr/bin/env python3
"""recchk67.py [FILE]...: Task 8's hash and privacy checks (as 6.4's
recchk66.py), run from the repository's root, before the records commit.
It reads the lines Task 8 adds against BASE, HEAD (Task 7's commit) unless
BASE67 names another (every line of an untracked file too), and every line
of each FILE given (the commit's message, its two trailer lines skipped).

hash: every word of 7 to 40 hex digits is a commit on `main` at the
  branch's base (an ancestor of a60cfacb) named by 8 characters, or a word
  CLASSIFIED says is not a commit.
privacy: no local or scratch path, no branch but the records' own, no
  email, no model identifier or session link, no token, and no person's
  name built from git (never written here) or the owner's login.
pending: no "(pending)", "pending)" or "filled at execution", no
  `<CI_RUN>` (the main session's ruling (b): no pending CI section; the
  records name no CI run of their own pull request), and no date
  placeholder `2026-12-..` (ruling (a): redate.sh writes the day first).
files: exactly the nine record files differ from BASE: each of the
  nine is changed or untracked, and no other file is.
Prints what it found and `recchk: ok` or `recchk: FAILED`. A failing
line is named by its file, its line number and the rule, never by its
text.
"""
import os
import re
import subprocess
import sys

BASE = os.environ.get("BASE67", "HEAD")
MAIN = "a60cfacb"
BRANCH = "claude/loving-archimedes-frtf5q-65a"
FILES = {"docs/adr/0067-the-http-client-and-handlers-that-await.md", "CHANGELOG.md", "docs/phase-6-plan.md",
         "nova-spec/00-MASTER-SPEC.md", "docs/adr/0009-async-execution-model.md", "docs/adr/0013-io-poller.md",
         "docs/adr/0019-offset-table-intrinsic-boundary.md", "docs/adr/0046-the-blog-and-what-std-gains-for-it.md",
         "docs/adr/0047-phase-4-boundary.md"}
TRAILERS = {"Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>",
            "Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN"}
CLASSIFIED = {}
PLACEHOLDERS = r"<CI_RUN>|\(pending\)|pending\)|filled at execution|2026-12-\.\."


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
         r"|\b(?:proto|split|exec|plan|r|s|env|fc|fix|ledger)6[457]a?\b"),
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
        print(f"FAIL {f}: a pending figure or a date placeholder is left (rulings (a), (b))")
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
NOVA_65_EOF
```

- [ ] **Step 2: The records.** `patch_block t8-code` (the block below).

<!-- patch t8-code -->
````diff
diff --git a/CHANGELOG.md b/CHANGELOG.md
index 791a3753..b8aa9d61 100644
--- a/CHANGELOG.md
+++ b/CHANGELOG.md
@@ -92,6 +92,25 @@ changes yet.
   name `regex` is std's: a project module that an `import` reaches, a
   dependency and a package of that name are refused, as for `ui`
   (6.4, ADR 0066).
+- **The HTTP client, over plain HTTP,** in `std/http`: `get(url)`,
+  `post(url, content_type, body)` and `ClientRequest`, built by
+  `ClientRequest::new(method, url)` and changed by `header`, `body`,
+  `timeout_ms`, `max_body_bytes` and `max_redirects`, then sent with
+  `send()`, each giving `Result<Response, HttpError>` with the server's
+  own `Response`, and `Response::json_body()`. A response of any status
+  is `Ok`. It reads bodies framed by `content-length`, as chunks or to the
+  connection's close; follows `301`, `302`, `303`, `307` and `308`, at
+  most 10 by default, without the request's own `authorization`, `cookie`
+  and `host` once a redirect leads to another host or port; gives up at
+  one deadline over the whole request, 30 seconds by default; and refuses
+  a head over 64 KiB or 100 headers, and a body over 10 MiB by default.
+  It sends `user-agent: nova` and `connection: close`, one connection a
+  request. An `https` URL is refused, with the new kind `Tls`: HTTPS comes
+  with 6.5b. Native only, as the server is (6.5a, ADR 0067).
+- **`std/net`'s `connect` looks a host name up without stopping other
+  tasks,** on a thread of the runtime's that touches no Nova object, and
+  tries each address the name gives, in turn; the client's connect does
+  the same, within its deadline (6.5a, ADR 0067).
 
 ### Changed
 
@@ -113,6 +132,23 @@ changes yet.
   and has an item of that name stops building, while one that imports
   only the names it uses does not; and `regex` joins `dom` and `ui`
   among the imported modules whose names are std's (6.4, ADR 0066).
+- **A handler is now `fn(Request) -> Future<Response>`,** and
+  `Server::dispatch` is `async`, so a handler can await, the client
+  among what it awaits, under the request's 10-second deadline, which
+  now covers every await of the handler. A handler written as
+  `fn(Request) -> Response` stops compiling. Write it as an `async fn`
+  that takes a `Request` and returns a `Response`, and pass its name, as
+  in `.get("/", home)`; where it needs values from around it, pass a
+  closure that calls one, as in `|req: Request| page(store, req)`. A
+  closure that returns a `Response` itself, such as `|_|
+  Response::text(200, "hi")`, is now E0010. `dispatch` is awaited:
+  `app.dispatch(req).await` (6.5a, ADR 0067).
+- **`HttpErrorKind` gains seven kinds** after `Transport`, for the
+  client: `InvalidUrl`, `Resolve`, `Connect`, `Timeout`, `Tls`,
+  `TooManyRedirects` and `BadResponse`; a `match` on it that names every
+  kind needs the seven arms, or `_` (6.5a, ADR 0067).
+- **`std/net`'s `connect` reports a host name it cannot look up as
+  `NotFound`,** where it was `Other` (6.5a, ADR 0067).
 
 ### Fixed
 
diff --git a/docs/adr/0009-async-execution-model.md b/docs/adr/0009-async-execution-model.md
index 6e28008c..76479693 100644
--- a/docs/adr/0009-async-execution-model.md
+++ b/docs/adr/0009-async-execution-model.md
@@ -109,6 +109,19 @@ than an accidental one.
   move a blocking call off the async thread onto another one, and there is no
   other thread. It is not provided, rather than provided as a synonym for
   `spawn` that would silently block the executor.
+  **Amended 2026-12-.. (branch `claude/loving-archimedes-frtf5q-65a`, ADR
+  0067):** "there is no other thread" now reads "no other thread runs Nova
+  code or touches its heap". The runtime starts its first thread in
+  production for a host name's lookup (`crates/nova-runtime/src/resolve.rs`):
+  given the host as an owned `String` and the port, it calls `std`'s
+  `to_socket_addrs` and hands back the addresses through a `Mutex`, so no
+  Nova pointer crosses either way, it calls nothing in the runtime and so
+  touches no `thread_local!` of the executor's, it allocates on the Rust
+  heap alone, never through the collector, and only the executor's thread
+  turns its answer into a status and a socket. The executor learns the
+  answer by polled deadlines, a wake source it already has. `spawn_blocking`
+  stays unprovided: a Nova function on another thread is exactly what is
+  unsound.
 - **The spec's §4.1 executor.** Revisiting either of the two above means
   revisiting the collector first. That ordering is the point of this decision,
   not an accident of it.
diff --git a/docs/adr/0013-io-poller.md b/docs/adr/0013-io-poller.md
index b20abd86..bafb51e8 100644
--- a/docs/adr/0013-io-poller.md
+++ b/docs/adr/0013-io-poller.md
@@ -110,6 +110,15 @@ amendment).
   would be invisible to every one of those tables and to the collector, so
   neither can safely touch Nova state; only a same-thread poll, consulted
   from `run_to_completion`'s own loop, can.
+  **Amended 2026-12-.. (branch `claude/loving-archimedes-frtf5q-65a`, ADR
+  0067):** the poller thread stays declined, for this reason. 6.5a's
+  lookup thread (`crates/nova-runtime/src/resolve.rs`) is not one: it
+  touches none of these tables nor the collector's roots, and wakes
+  nothing. A connect waiting for its answer parks on a bare deadline, 1 ms
+  doubling to 16 ms, through `task.rs`'s `stage_deadline_park`, beside
+  `stage_io_park`, so no descriptor joins the poller's set and its one
+  `#[cfg]` seam does not change; and a connect parks on write readiness
+  with its deadline, where it had none.
 - **IOCP / completion-based file I/O.** Declined for a different reason than
   the thread-based alternatives above, not the same one: this is the only
   route that would make `std/fs` itself genuinely suspend (regular files are
diff --git a/docs/adr/0019-offset-table-intrinsic-boundary.md b/docs/adr/0019-offset-table-intrinsic-boundary.md
index 947ed9d6..6eaff70a 100644
--- a/docs/adr/0019-offset-table-intrinsic-boundary.md
+++ b/docs/adr/0019-offset-table-intrinsic-boundary.md
@@ -236,6 +236,23 @@ check against the current `Builtin` roster rather than asserted here as a
 closed count; the allocation choice in §3 below matches one specific
 sibling, `nova_rt_bytes_to_ints`, which is a narrower and checkable claim.
 
+**Amended 2026-12-.. (branch `claude/loving-archimedes-frtf5q-65a`, ADR
+0067):** a second intrinsic takes this shape, for 6.5a's client:
+`http_parse_response(buf: Bytes) -> [Int]`, the response head's twin of
+`http_parse_request`, over `httparse::Response`, beside it in
+`crates/nova-runtime/src/http.rs`, with the properties above: offsets into
+the caller's buffer, nothing copied, no state, `extern "C"` and no panic,
+a status first and a length-1 array on any status but `0`. Its table:
+`[0]` the status, `[1]` the status code, `[2]` the number of headers `n`,
+four `Int`s a header from `[3]`, and `[3 + 4n]` the body's start, `4 + 4n`
+elements; neither the reason phrase nor the minor version, which
+`Response` has no field for. Its walls are a head of 65,536 bytes,
+`RESPONSE_MAX_HEAD_BYTES`, and the request's 100 headers; its errors the
+request's numbering, 3 a malformed status line. It is pinned from Rust by
+`parses_a_response_with_two_headers` and the tests beside it, and from
+Nova by the client's goldens. No crate drives the client either: it is
+Nova over `std/net`, as the server is.
+
 ### 2. Why one intrinsic, and not a handle table over a `static` map
 
 The established shape for handing a Rust-side resource to Nova already
diff --git a/docs/adr/0046-the-blog-and-what-std-gains-for-it.md b/docs/adr/0046-the-blog-and-what-std-gains-for-it.md
index 9626beac..83492955 100644
--- a/docs/adr/0046-the-blog-and-what-std-gains-for-it.md
+++ b/docs/adr/0046-the-blog-and-what-std-gains-for-it.md
@@ -387,6 +387,14 @@ The repository 4.7 starts from (spec §2, read at `9ad78cd`) has:
   `fn(Request) -> Response`, since §6's `Handler`, an alias of
   `async fn(Request) -> Response`, still does not parse (P0001), and the
   routes return `Server`, not `Self`.
+  **Amended 2026-12-.. (branch `claude/loving-archimedes-frtf5q-65a`, ADR
+  0067):** from 6.5a a handler is `fn(Request) -> Future<Response>`, an
+  `async fn` or a closure that calls one, which the server awaits under
+  the request's deadline. The blog's five functions its routes call,
+  `home`, `post_page`, `login_page`, `checked` and `for_admin`, are
+  `async fn`s with their bodies unchanged, its fallback and `nowhere`
+  call two small ones, and its saves still spawn their writes, by the
+  user's H12: only the handler's form changed.
 - **`get` takes a pattern, as every route does, and ignores the query**
   (§12, decision 1); `req.params.get("id")` returns an `Option<String>`.
   `use_middleware`, the `Handler` and `Middleware` aliases, and the client
@@ -467,6 +475,10 @@ The repository 4.7 starts from (spec §2, read at `9ad78cd`) has:
 ## What is left out
 
 - Handlers that await, and async file access from a handler.
+  **Amended 2026-12-.. (branch `claude/loving-archimedes-frtf5q-65a`, ADR
+  0067):** handlers that await are built in 6.5a; async file access from
+  a handler is not, `ui::ssr`'s `Dist::file` still reading through
+  `std/fs`'s builtins.
 - Nested module directories.
 - A development mode for SSR in `nova dev`, which goes to the backlog.
 - `Secure` cookies by default, HTTPS, and a limit on login attempts; the
diff --git a/docs/adr/0047-phase-4-boundary.md b/docs/adr/0047-phase-4-boundary.md
index 1acdd245..986d6516 100644
--- a/docs/adr/0047-phase-4-boundary.md
+++ b/docs/adr/0047-phase-4-boundary.md
@@ -443,6 +443,9 @@ needs it, and the list promises no date, no phase and no order.
 - **The language** (ADRs 0043, 0046): named arguments outside `view`
   (0043); handlers that await, and async file access from a handler
   (0046); nested module directories (0046, after ADR 0003).
+  **Amended 2026-12-.. (branch `claude/loving-archimedes-frtf5q-65a`, ADR
+  0067):** handlers that await are built, in 6.5a, so off the backlog;
+  async file access from a handler stays on it.
 - **The router** (ADR 0044): nested routers and layouts; guards, lazy
   routes and a base path for history mode; scroll restoration; an accessor
   for the current location.
diff --git a/docs/adr/0067-the-http-client-and-handlers-that-await.md b/docs/adr/0067-the-http-client-and-handlers-that-await.md
new file mode 100644
index 00000000..c6c5bed6
--- /dev/null
+++ b/docs/adr/0067-the-http-client-and-handlers-that-await.md
@@ -0,0 +1,850 @@
+# ADR 0067 — The HTTP client, and handlers that await
+
+## Status
+
+Accepted (2026-12-..). Branch `claude/loving-archimedes-frtf5q-65a`
+(`docs/superpowers/specs/2026-12-08-phase-6-5a-the-http-client-and-handlers-that-await-design.md`,
+which the user approved on 2026-12-08 with H13 and H14 applied, and the
+plan cut from its prototype,
+`docs/superpowers/plans/2026-12-09-phase-6-5a-the-http-client-and-handlers-that-await.md`),
+written as 6.5a's prototype was built, from
+`main` at `a60cfacb` (6.4, #158, ADR 0066). It carries out the first half
+of the plan's 6.5, "the client half of `std/http`, and handlers that
+await" (`docs/phase-6-plan.md:638-663`), which the user split in two (H1):
+this, 6.5a, the client over plain HTTP and handlers that await, with no
+new crate; and 6.5b, HTTPS, with its own spec, prototype, plan and pull
+request. There was no draft pull request, by the spec's own
+recommendation; the figures here are local, each measured in the
+prototype on Linux on 2026-12-08 and labelled with the part that took it
+(§11), and name no CI run of this pull request (§14). It names `main`'s
+commits only.
+
+The user's decisions of 2026-12-07, after "เริ่ม 6.5 ได้เลย" ("start 6.5"),
+quoted in the spec's §11; each option's name ends "(แนะนำ)",
+"recommended", and the words after it say what was chosen:
+- **H1** "6.5a แล้ว 6.5b (แนะนำ)": 6.5a, the client over plain HTTP and
+  handlers that await, no new crate; then 6.5b, HTTPS with `rustls`, each
+  with its own spec, prototype, plan and pull request; the Release
+  workflow runs on 6.5b only. **H2** "async อย่างเดียว (แนะนำ)": handlers are
+  `fn(Request) -> Future<Response>` only; every site moved; the spec and
+  this ADR stand in for the RFC before `1.0.0` (§1). **H3**
+  "runtime + dev-dep สำหรับ test (แนะนำ)": 6.5b's: `rustls` 0.23.45 (`ring`,
+  `std`, `tls12`, no default features) and `webpki-roots` 1.0.9 for
+  `nova-runtime`, `rustls` a dev-dependency of `nova-cli` for a TLS test
+  server; recorded here only. **H4** "thread หา DNS + ลองทุก address (แนะนำ)":
+  a resolver thread waking the executor; every address tried; `std/net`
+  too (§5).
+- **H5** "get, post + ClientRequest (แนะนำ)": `get(url)`, `post(url,
+  content_type, body: Bytes)`, `ClientRequest::new(method, url)` with
+  `header`, `body`, `timeout_ms`, `max_body_bytes`, `max_redirects`,
+  `send().await`; all `Result<Response, HttpError>`; private fields (§2).
+  **H6** "ใช้ Response เดิม + json_body() (แนะนำ)": the client returns the
+  server's `Response`; `json_body() -> Result<JsonValue, JsonError>` (§2).
+  **H7** "เพิ่ม kind ใน HttpErrorKind (แนะนำ)": `InvalidUrl`, `Resolve`,
+  `Connect`, `TimedOut`, `Tls`, `TooManyRedirects`, `BadResponse`; `Tls`
+  from 6.5a (§6; `TimedOut` renamed by H13, §9). **H8**
+  "30 วิ / 10 redirect / 64 KiB / 10 MiB (แนะนำ)": total 30 s; 10 redirects,
+  `authorization` and `cookie` dropped across hosts, `https` to `http`
+  refused; head 64 KiB and 100 headers; body 10 MiB; one connection per
+  request; no proxy from the environment (§3).
+- **H9** "นับรวม deadline เดียว (แนะนำ)": the server's 10 s request deadline
+  covers the handler's awaiting; past it the connection is cut; the
+  client's sockets close on the client's own timeout (§1, §3). **H10**
+  "ใน Rust ด้วย httparse (แนะนำ)": a twin intrinsic `http_parse_response`
+  over `httparse::Response`, a new builtin in S0 and N (§4). **H11**
+  "ยอมรับและวัดใน prototype (แนะนำ)": as 6.4's R4; a Selfhost line crossed on
+  CI goes to the user with the figures, 6.2's choice first: accept the
+  time, record it in the ledger, and look again at `main`'s next run
+  (§13). **H12** "แค่เปลี่ยนรูป handler (แนะนำ)": in the blog only the
+  handler's form changes; its saves stay as they are (§1).
+- **The spec,** "อนุมัติ (แนะนำ)", approved with its 16 recommendations, H13
+  and H14 applied; those two, of 2026-12-08, stand with the departures
+  they make (§9), and H15, the user's ruling on the prototype's Selfhost
+  figures, with the Selfhost lines (§13).
+
+The prototype was built in six parts on one Linux machine: part 1 the
+base's figures, `nova-bench-http` before and after, and the handlers
+moved, N shown to check a stored async handler as S0 does; part 2 the
+lookup thread, `net_connect_timeout` and `http_parse_response`, with
+their tables and figures; part 3a the client and its framing; part 3b
+redirects and the gate's case; part 4a the base and the tip measured side
+by side, N's `.ll`, the bootstrap and the mutants; part 4b three test
+fixes part 4a found, the docs and these records.
+
+## Context
+
+At `a60cfacb`, `std/http` was a server: "A handler is a plain function
+from a `Request` to a `Response`, so it cannot await anything", and
+"There is no HTTP client" (`std/http/lib.nova`'s module docs). Its
+`Server` held each handler as `fn(Request) -> Response`, `dispatch` was
+synchronous, and `serve` evaluated the handler as an argument of the
+`timeout` that bounded the write, so the handler ran outside the
+10-second deadline and could not wait. `std/net`'s `connect` looked a
+host name up on the executor's thread, blocking every task, and tried
+only the first address. The runtime started no thread in production
+(ADR 0009, ADR 0013). The plan's P9 puts the client before the freeze,
+with handlers that await, the gate a handler that awaits the client
+serving a request in a test with no internet
+(`docs/phase-6-plan.md:112-120`, `:638-663`).
+
+## Decision
+
+### 1. Handlers that await (H2, H9, H12)
+
+A handler is `fn(Request) -> Future<Response>`, the type a named `async
+fn` from a `Request` to a `Response` has. `Server`'s fields, `Route`'s
+handler, and the six methods that take one (`get`, `post`, `put`,
+`delete`, `route`, `fallback`) carry that type; `dispatch` is `pub async
+fn dispatch(self, req: Request) -> Response`, awaiting the route's handler
+and the fallback. `serve` awaits a private `async fn answered(s, conn,
+req)`, `dispatch` and `write_response` as one future, under `timeout`
+with what is left of `SERVER_REQUEST_MS`, 10,000 ms from when `serve`
+takes the request up: the deadline now covers reading the rest of the
+request, every await of the handler and the write. Past it the connection
+closes without a response, and the handler's future is abandoned, never
+resumed. A handler runs in turns: at each `.await` the handlers of other
+connections run, so what they share can change between two lines of one
+handler; `Server`'s doc and `20-STDLIB.md` §6 say so.
+
+Nova has no `async` closures (a closure's `.await` is E0086), so a
+handler that awaits in its own body is a named `async fn`, and a closure
+serves by calling one, `|req: Request| page(store, req)`. No `ready`
+helper is added. The old form is refused: a closure returning a
+`Response`, passed to a route method, is E0010, "argument has type
+`fn(Request) -> Response` but `fn(Request) -> Future<Response>` was
+expected", and so is a named synchronous `fn`; a `dispatch` used as a
+`Response` without `.await` is E0010, "type mismatch: expected
+`Response`, found `Future<Response>`". The migration sentence, in the
+CHANGELOG, §6 and the docs:
+
+> A handler is now `fn(Request) -> Future<Response>`: write it as an
+> `async fn` that takes a `Request` and returns a `Response`, and pass
+> its name, as in `.get("/", home)`; where it needs values from around
+> it, pass a closure that calls one, as in `|req: Request| page(store,
+> req)`. A closure that returns a `Response` itself, such as `|_|
+> Response::text(200, "hi")`, is now E0010. `dispatch` is awaited:
+> `app.dispatch(req).await`.
+
+**Every site moved,** 81 handler registrations and 31 `dispatch` calls in
+eight files: `std/http` (its eight type sites, `dispatch`, `serve`, its
+docs, its doc examples' 15 handlers made small `async fn`s and its 12
+`dispatch` calls awaited in an `async fn main`); `std/ui/ssr` (`answer`
+an `async fn`, its body unchanged, the site's files still read through
+`std/fs`'s builtins; its two `ignore` blocks' five handlers); example
+03's two handlers, `home` and `health`, and its README; the blog, where
+`home`, `post_page`, `login_page`, `checked` and `for_admin` became
+`async fn`s with their bodies unchanged, `nowhere` and the fallback call
+two small ones, `unrouted` and `from_dist`, and `save` still spawns its
+write (H12); and four goldens, `http_listen_on`, `http_routes`,
+`http_server_dispatch` and `http_server_wire`, whose `.stdout` files did
+not change. The stability snapshot `stability__std_http.snap` shows the
+six handler types and `pub async fn dispatch`.
+
+**N checks the stored async handler as S0 does,** never shown for N
+before 6.5a: a record field and an `Option` of the type, a call through a local
+awaited inside a `match` inside a `while`, a closure calling an `async
+fn`, an `async fn` as a value, and the E0010 forms, each with equal HIR
+dumps, and std's three HIR parts, P4's check and S1's build of the moved
+goldens equal with `std/http` moved. Nothing in N changed for it.
+
+**The cost per request:** each request builds a state object for
+`dispatch` and one for its handler. `nova-bench-http` measures it (§11).
+
+### 2. The client's API (H5, H6, H14)
+
+```nova
+pub async fn get(url: String) -> Result<Response, HttpError>
+pub async fn post(url: String, content_type: String, body: Bytes) -> Result<Response, HttpError>
+pub record ClientRequest { /* private fields */ }
+impl ClientRequest {
+    pub fn new(method: Method, url: String) -> ClientRequest
+    pub fn header(self, name: String, value: String) -> ClientRequest
+    pub fn body(self, body: Bytes) -> ClientRequest
+    pub fn timeout_ms(self, ms: Int) -> ClientRequest
+    pub fn max_body_bytes(self, n: Int) -> ClientRequest
+    pub fn max_redirects(self, n: Int) -> ClientRequest
+    pub async fn send(self) -> Result<Response, HttpError>
+}
+impl Response { pub fn json_body(self) -> Result<JsonValue, JsonError> }
+```
+
+`get` is `ClientRequest::new(Get, url).send()`, and `post` adds
+`content-type` and the body. `ClientRequest`'s fields, `method`, `url`,
+`fields`, `content`, `deadline_ms`, `body_limit` and `redirect_limit`,
+are private and named apart from its methods; it is built by `new`, with
+H8's defaults (30,000 ms, 10,485,760 bytes, 10 redirects), and each
+builder returns a copy, through a private `copied`, leaving the request
+it is called on as it was, since a record and a `Map` are shared on
+assignment. `header` lower-cases the name and replaces an earlier value
+of it; a request's own `host` or `user-agent` replaces the client's;
+its own `content-length`, `transfer-encoding` and `connection` are not
+sent. A method that is not an HTTP token is `BadRequestLine`; a header
+name that is not a token, or a value with a carriage return, a line feed
+or a NUL, `BadHeader`; `timeout_ms` below 1 is `Timeout`; a negative
+`max_body_bytes` or `max_redirects` is 0.
+
+**`send` runs the exchange in a task of its own and joins it,**
+`spawn(exchange(self)).join().await`. A caller abandoned under a
+`timeout`, such as a handler past the server's deadline, leaves that
+task to finish within the request's own deadline and close its
+connection, so H9's client sockets close on the client's deadline. A
+`main` that returns waits for that task, up to its deadline, as for
+every task, and `exit` ends the program at once: part 4a found the doc's
+first wording, "the program does not end before it has", untrue of a
+program that calls `exit`, and part 4b corrected it and holds both
+halves with `http_abandoned_send` (§12).
+
+**The `Response` it returns** is the server's own (H6): names
+lower-cased, values trimmed, a repeated name's values joined with `", "`
+in order, but `set-cookie`, of which the last is kept; `connection`,
+`keep-alive` and `transfer-encoding` removed; `content-length` set to the
+body's length, but kept as sent in the answer to a `HEAD` and in a
+`304`, so a handler can return what the client got and `to_bytes`
+frames it truly; `cookies` empty. `json_body` is `parse` of the body
+read as UTF-8, `the body is not valid UTF-8` at 0 for one that is not,
+and ignores `content-type`. A response of any status is `Ok`.
+
+**The request on the wire:** the request line, then `host` (the URL's
+host, with its port unless it is the scheme's own, an IPv6 address in
+brackets), `user-agent: nova` (H14), `connection: close`, and
+`content-length` for a body or a `POST`, `PUT` or `PATCH` without one;
+the request's own headers; the body. No `transfer-encoding` and no
+`accept-encoding`. **Three names join the prelude,** `get`, `post` and
+`ClientRequest`; a program's own `fn get` wins without an error, as
+`tests/runtime/panic_unwrap.nova`'s does; on WASM each is E0092, as
+`Server` is.
+
+### 3. URLs, framing, redirects, the deadline and the limits (H8)
+
+**URLs** (a private parser, `url_of`): `http` or `https` in either case,
+`://`, a host of ASCII letters, digits, `-` and `.` or an IPv6 address in
+brackets, an optional port from 1 to 65535, a path and a query; the
+fragment dropped; every character visible ASCII; user information
+refused; no port, 80 or 443. Six `InvalidUrl` messages, each `invalid
+URL: ` and what: `the scheme is not http or https`, `no host`, `the host
+is not a name or an address`, `user information is not supported`, `the
+port is not a number from 1 to 65535`, `a character that is not visible
+ASCII`. An `https` URL is parsed, then refused with `Tls`, `https is not
+supported yet`, before any lookup.
+
+**The exchange** (`exchange`, `hop_to`, `exchanged`, `response_of`): the
+deadline, the method and every header checked, the URL read; for each
+hop a connect with `net_connect_timeout` (§5) and what is left of the
+deadline, the request written under `timeout`, heads read until a final
+one (an interim `1xx` skipped, a `101` refused), the body by its
+framing, the connection closed on every path.
+
+**Framing,** RFC 9112 §6.3's order: no body after a `HEAD`, a `204` or a
+`304`; `transfer-encoding` whose last coding is `chunked`, in any case,
+chunked, any other read to the close, `content-length` then ignored;
+`content-length` of 1 to 18 digits, exactly that many bytes, a second
+one `BadResponse`; otherwise to the close. Chunked: a size of 1 to 15 hex
+digits, spaces or tabs, any `;` extensions dropped, a line end of CRLF or
+LF alone, a size line at most 4,096 bytes; the trailers read to an empty
+line and dropped, counting against 65,536 bytes. The body limit holds for
+every framing, a `content-length` over it refused before the body is
+read. The head is parsed from at most the first 65,536 bytes read
+(`head_window`). Each read asks for at most 65,536 bytes, or what a
+`content-length` body lacks; the pieces are kept in a `Vec<Bytes>` and
+joined once, pairwise (`joined`). The chunked decoder reads bytes with
+the `bytes_at` builtin, not `Bytes::byte_at`, whose `Option` allocates
+once a byte (part 3a found it timing out under GC stress).
+
+**Redirects** (`redirect_url`, `redirected`): `301`, `302`, `303`, `307`
+and `308` with a `location`, up to `max_redirects`, then
+`TooManyRedirects`, `more than <n> redirects`, decided before the
+location is resolved; with 0 a redirect is returned as any response, its
+body read. A followed redirect's body is not read and its connection is
+closed. After a `303`, and a `301` or `302` answering a `POST`, a `GET`
+(a `HEAD` stays a `HEAD`) without the body, `content-type` and
+`content-length`; otherwise the method and body kept. The location is
+resolved as RFC 3986 §5.2 resolves a reference, its scheme recognised as
+§3.1 writes one, the dot segments removed from the path of every form,
+the fragment dropped, then read by `url_of`; another scheme, or one
+`url_of` refuses, is `BadResponse`, `a redirect's location cannot be
+followed`; `https` is `Tls`. To another scheme, host or port, the
+request's own `authorization`, `cookie` and `host` are dropped, for that
+hop and every later one; the caller's request never changes.
+
+**One deadline per `send`** (H8, H9): `timeout_ms` from `send`'s start
+over every hop, the connect, the write and every read each getting what
+is left; past it, `Timeout`, `the request took longer than <ms> ms`. No
+wait of the client is without a deadline. `read_timeout` keeps its
+deadline in whole milliseconds of the runtime's clock and can give up up
+to a millisecond early, so `read_within` checks a `TimedOut` against the
+exchange's own clock and reads again with what is left: `Timeout` never
+comes early. **The limits:** a head of 65,536 bytes and 100 headers, the
+runtime's walls, with no setting; a body of `max_body_bytes`. One
+connection per request, `connection: close` sent, no pool and no
+keep-alive; `HTTP_PROXY`, `HTTPS_PROXY` and `NO_PROXY` are not read.
+
+### 4. The response head: `http_parse_response` (H10)
+
+`http_parse_response(buf: Bytes) -> [Int]`, `STD_ONLY` and native only,
+the symbol `nova_rt_http_parse_response`, MIR `(Ptr) -> Ptr`, beside
+`http_parse_request` in `crates/nova-runtime/src/http.rs` and with its
+properties: `extern "C"`, no panic, no state, nothing copied, the two
+passes before one scanned allocation. The table: `[0]` the status, 0 a
+whole head, 1 a partial one, else a negated error; `[1]` the status code;
+`[2]` the number of headers `n`; four `Int`s per header from `[3]`;
+`[3 + 4n]` the body's start; length 1 on any status but 0. No reason
+phrase and no minor version. The walls: `RESPONSE_MAX_HEAD_BYTES = 64 *
+1024` and the request's `MAX_HEADER_COUNT`, 100. The errors are the
+request's numbering, 3 a malformed status line; the client maps 1 to
+`HeadTooLarge`, 2 to `TooManyHeaders` and any other to `BadResponse`, `the
+response's head is malformed`. The request parser and its twin share
+`error_status` and `headers_within`, the request's behaviour unchanged.
+Seven unit tests pin it: a whole head with two headers, a partial one,
+no reason and LF line ends, the 65,536-byte wall at and one over, 100 and
+101 headers, each malformed head's status, and a value with bytes over
+`0x7F` carried as it is; `no_http_intrinsic_can_panic` scans both. ADR
+0019 has a dated note.
+
+### 5. Name lookups off the executor's thread (H4, H14)
+
+A new module, `crates/nova-runtime/src/resolve.rs`, holds the lookups;
+`net.rs`'s two connects run one state machine through it.
+- **A numeric address skips the thread:** a string that parses as a
+  `SocketAddr` is connected at once.
+- **A name is looked up on a thread,** `nova-resolve`, with Rust's
+  default stack, given the host as an owned `String` and the port; it
+  calls `(host, port).to_socket_addrs()` and stores every address, in the
+  system's order, into an `Arc<Mutex<Option<io::Result<Vec<SocketAddr>>>>>`,
+  holding the lock for the whole lookup, so the executor's `try_lock`
+  reads `WouldBlock` while it runs and a poisoned slot is the mark of a
+  thread that panicked: `NotFound`, `the lookup failed`, never a panic.
+  An answer with no address is `NotFound`, `cannot look up <host>: no
+  addresses found`.
+- **The waiting task learns the answer by polled deadlines:** the
+  connect stages a bare deadline one interval ahead, through `task.rs`'s
+  new `stage_deadline_park`, beside `stage_io_park`, the interval 1 ms
+  doubling to 16 ms, never past the connect's deadline. Nothing in the
+  executor or the poller changes, and no descriptor is added (§3.4.2 of
+  the spec gives why a wake through a socket was not chosen).
+- **The cap:** at most 8 lookup threads alive at once, counted per
+  executor thread, a count each thread lowers in a `Drop` guard as it
+  ends; a lookup at the cap waits, polled, for a thread to end or its
+  deadline. A thread that cannot be started fails its lookup,
+  `NotFound`.
+- **Abandonment:** a lookup cannot be cancelled. Past the deadline the
+  connect is `TimedOut`, `timed out looking up <host>`, and the thread
+  finishes into a slot nobody reads. `LOOKUPS`, a `thread_local!` table
+  on the executor's thread, holds each pending connect's lookup, deadline,
+  addresses not yet tried and socket in progress; an entry abandoned
+  under `timeout` is swept by the next connect's start once its deadline
+  has passed, its socket closed. Every connect, a numeric one too, has an
+  entry while it is pending.
+- **Every address** is connected in turn, each with all that is left of
+  the deadline, a failed one's socket closed; the last failure is the
+  result. `resolve_addr`, which kept the first, is gone.
+- **`net_connect_timeout(addr: String, ms: Int) -> Future<Int>`,**
+  `STD_ONLY`, native only, the symbol `nova_rt_net_connect_timeout_future`,
+  MIR `(Ptr, I64) -> Ptr`, its result `net_connect`'s: a socket in
+  progress parks on write readiness **with the deadline**, and one still
+  connecting at the deadline is closed and `TimedOut`, `timed out
+  connecting to <host>:<port>`, leaving no socket in the table.
+  `net_connect` builds the same state with no deadline, its symbol,
+  signature and tables unchanged, so `std/net`'s `connect` looks a name up
+  off the executor's thread and tries every address, its Nova code
+  unchanged, and reports a failed lookup as `NotFound` where it was
+  `Other` (H14). A port that does not parse is `invalid port value`,
+  `std`'s own words. `bind` keeps its lookup on the executor's thread: it
+  is not `async`.
+- **Why the first thread in production is sound** (spec §3.4.5): the
+  thread is given an owned `String` and a port and gives back
+  `Vec<SocketAddr>` through a `Mutex`, so no Nova pointer crosses; it
+  runs only `std`'s lookup and touches no `thread_local!` of the
+  executor's; it allocates on the Rust heap alone, never through the
+  collector; only the executor's thread turns its answer into a status,
+  a stash and a socket. ADR 0009's "there is no other thread" now reads
+  "no other thread runs Nova code or touches its heap"; ADR 0013's
+  declined poller thread stays declined; `spawn_blocking` stays
+  unprovided. Both have dated notes.
+
+Seven unit tests in `net.rs` and three in `resolve.rs` hold it, the
+lookup replaced through a test-only resolver and the connect syscall's
+outcome through a test-only seam (`never_writable_for_test`, a listening
+socket standing for a connect that never settles): a numeric address
+starting no thread; `localhost` connecting to a listener on `127.0.0.1`
+in either order of its addresses, the one real lookup in the tests; a
+refused address then a live one; a lookup that never ends, `TimedOut` at
+its deadline and its abandoned twin swept; nine such lookups, eight
+threads and the ninth waiting; a poisoned slot; a connect still pending
+at its deadline, closed and `TimedOut`, no socket left; the interval;
+`target_of`; and `no_resolve_function_can_panic`.
+
+### 6. Errors (H7, H13)
+
+`HttpErrorKind` gains seven kinds after `Transport`, in H7's order but
+`Timeout`:
+
+| Kind | When | Message |
+|---|---|---|
+| `InvalidUrl` | a URL the client cannot read | §3's six |
+| `Resolve` | the host could not be looked up | the runtime's, `cannot look up <host>: ` and why |
+| `Connect` | no address took the connection | `cannot connect to <host>:<port>: ` and the last address's message |
+| `Timeout` | the deadline passed | `the request took longer than <ms> ms` |
+| `Tls` | an `https` URL or redirect, in 6.5a | `https is not supported yet` |
+| `TooManyRedirects` | over `max_redirects` | `more than <n> redirects` |
+| `BadResponse` | a response the client cannot read | `the response's head is malformed`, `101 Switching Protocols was not asked for`, `content-length is not a whole number written in digits`, `duplicate Content-Length header`, `malformed chunked body`, `a redirect's location cannot be followed` |
+
+Reused, with the client's messages: `BadRequestLine` (`the method is not
+an HTTP token`); `BadHeader` (`the header name <n> is not an HTTP
+token`, `the header <n> holds a carriage return, a line feed or a NUL`);
+`HeadTooLarge` (`the response's head is longer than 65536 bytes`, `the
+response's trailers are longer than 65536 bytes`); `TooManyHeaders` (`the
+response has more than 100 headers`); `InvalidUtf8`; `BodyTooLarge` (`the
+response's body is longer than <n> bytes`); `Transport` (`connection
+closed mid-head`, `connection closed mid-body`, or the stream's own).
+`BadNewline`, `IncompleteHeadFields` and `SliceOutOfBuffer` stay the
+server's. No message holds more of the URL than its host and port. `Tls`
+has one producer in 6.5a, the refusal of `https`; 6.5b adds the
+handshake's. The type's doc is "Why reading or parsing a request failed,
+or why a request the client sent got no response it could read".
+
+### 7. The two builtins in both compilers, and the differential
+
+Each builtin is listed, in the commit that adds it, in S0's places (the
+`Builtin` variant, `name()`, `STD_ONLY`, the net roster test; the type
+checker's hint match, `builtin_signature` and its test; the MIR's
+`RtFunc`, its symbol, signature and WASM status `Unavailable`; `lower.rs`;
+the JIT's symbol table; the `extern` function) and N's seven tables in
+four files (`builtins.nova`'s `BUILTIN_VARIANTS`, `BUILTIN_NAMES` and
+`STD_ONLY`; `typeck_call.nova`'s signature; `lower_call.nova`'s
+`BUILTIN_LOWERING`; `mir.nova`'s `RT_FUNC_VARIANTS` and
+`RT_FUNC_SIGNATURES`). `STD_ONLY` goes from 100 to 102 in both, the two
+**appended**, since the differential's harvested cases are numbered by
+their position, which gains its `_101` and `_102` and two lines of the
+reserved-word case, while the enums put each beside its sibling. N's
+test pinning `RT_FUNC_VARIANTS.len()` goes from 111 to 113.
+`every_form_the_emitter_handles_occurs_in_the_compared_ll` holds that
+every runtime function is called in some compared `.ll` or listed in
+`LL_UNREACHABLE` with its reason: each builtin's commit adds an entry, as
+no std code calls it yet, and the client's commit removes both, its
+goldens calling both. The new cases: in `cases/check/`,
+`http_a_sync_closure_as_a_handler_is_e0010`,
+`http_a_named_sync_fn_as_a_handler_is_e0010`,
+`http_an_async_fn_and_a_closure_calling_one_are_handlers`,
+`http_an_unawaited_dispatch_is_e0010` and
+`http_a_bare_timedout_on_an_http_error_is_e0001_and_a_bare_timeout_matches`;
+in `cases/mir/`, `a_dispatch_awaits_its_stored_handler`; in
+`cases/resolve-wasm/`, `get_on_wasm_is_e0092`. N needed no change to
+check the client or the awaiting handler: std's three HIR parts, P4's
+check and S1's build of the six new goldens agree.
+
+### 8. The docs (spec §3.6)
+
+`nova-spec/20-STDLIB.md` §6 has a dated amendment after 2026-10-21's: a
+`nova` block of the signatures and bullets on the handlers, the client,
+its `Response`, `json_body`, the wire, URLs, framing, redirects, the
+deadline and limits, the errors, name lookups and what is not yet built;
+§1 a dated note, its index line "HTTP client + server" left as history.
+The module's docs say a handler is an `async fn` or a closure calling
+one, describe the client, and their example dispatches to an `async fn`
+and `get`s from a one-request server. Every claim of §6's amendment and
+of the module docs was checked against a golden line, a doc test or a
+unit test in part 4b (6.4's V2): 126 claims in §6, 121 held and 5 held
+in part (`Resolve`'s row, which no test reaches without a name the system
+cannot find; "no message holds more of the URL than its host and port";
+the bare `TimedOut`'s E0001 and the named `fn`'s E0010, held by the
+differential's cases; and the list of what is not built), and 11 that
+nothing held left out of §6 for the plan to hold: the default deadline
+and port, `host` without the default port, a host name in a URL,
+`content-length: 0` for a `PUT` or `PATCH`, a request's own
+`transfer-encoding`, a NUL in a value, a stalled write, a failing
+write's `Transport`, the close after an ordinary response, and a
+timed-out lookup's `Timeout`. `max_body_bytes`'s doc gained an example
+that holds the 10 MiB default. `std/net`'s, `std/ui/ssr`'s, example 03's
+README, `nova-spec/60-EXAMPLES.md` (a dated note) and the runtime's
+module docs say what changed.
+
+### 9. Departures
+
+From the spec's §3.8, each as the spec records it:
+1. **The handler type breaks before `1.0.0`** (H2): every `fn(Request)
+   -> Response` handler stops compiling. The plan's decision 5 named the
+   break (`docs/phase-6-plan.md:326-330`); ADR 0065's "6.5 may deprecate
+   rather than break" is not taken; the spec and this ADR stand in for
+   the RFC (`docs/stability.md`'s "Before 1.0.0"). ADR 0046's "handlers
+   stay synchronous" has a dated note.
+2. **`post(url, content_type, body: Bytes)`** against §6's `post(url,
+   body: [u8])`: a server needs the content type, and the byte type is
+   `Bytes`.
+3. **`json_body() -> Result<JsonValue, JsonError>`** against §6's
+   `json<T: FromJson>(self)`, and no `text()` or `bytes()`: `json` and
+   `text` are constructors, `FromJson` has impls for four scalar types,
+   the body is a public field.
+4. **The first thread in production** (H4), against ADR 0009's "there is
+   no other thread": sound for §5's reasons; dated notes on ADRs 0009 and
+   0013.
+5. **`std/net`'s `connect` changes behaviour:** a name looked up off the
+   thread, every address tried, a failed lookup `NotFound`; `bind` does
+   not change. The user took both changes, and the client's default
+   `user-agent: nova`: **H14** "รับทั้งสองจุด (แนะนำ)" (2026-12-08): `std/net`'s
+   `connect` returns `IoErrorKind::NotFound` for a failed lookup, every
+   address tried; the client sends `user-agent: nova` by default,
+   overridable by `header()`.
+6. **The kind is `Timeout`, not H7's `TimedOut`:** `std/io`'s
+   `IoErrorKind` has a `TimedOut`, which every module sees first, so a
+   bare `TimedOut` is `std/io`'s in every module, `std/http` included, a
+   bare `Timeout` is `HttpErrorKind`'s, and no two std sum types share a
+   variant name. **H13** "เปลี่ยนเป็น Timeout (แนะนำ)" (2026-12-08):
+   `HttpErrorKind::Timeout`, a departure from H7's name, recorded.
+7. **`Tls` has a producer in 6.5a,** the refusal of `https`.
+8. **A client response is not written "as given":** names lower-cased,
+   repeated ones joined, hop-by-hop fields removed, `content-length` set;
+   `Response`'s doc says which responses that is.
+9. **Size:** the code and its tests, before the docs and the records,
+   add 5,795 lines and remove 573: the runtime with its unit tests about
+   1,800, `std/http` about 1,500, the tests about 2,300, S0's tables 86
+   and N's 18; the spec estimated 2,500 to 3,800, and the plan 1,500 to
+   3,000 for all of 6.5.
+
+**From the prototype,** where the spec proved wrong, each to be recorded
+in the spec's dated amendment:
+- **The check cases' names** take an `http_` prefix:
+  `n_checks_std_for_each_program_when_std_gives_a_body_diagnostic` takes
+  the first eight cases of `cases/check/` by name and shifts std's later
+  definitions by one, so cases named `a_` or `an_` that name `std/http`'s
+  types failed it. The MIR case keeps the spec's name.
+- **E0010's words** are the argument's form (§1), not the closure body's
+  the spec guessed.
+- **N's `.ll` changes by more than N's tables:** +9,452 bytes are N's
+  tables and +104 S0's two new `declare`s, which every program's `.ll`
+  carries, with std's definition ids one higher past `answered` (§11).
+- **`every_form_the_emitter_handles_occurs_in_the_compared_ll`** is a
+  count the spec missed (§7).
+- **A port that does not parse** is `invalid port value`, not `invalid
+  socket address`.
+- **WASM's `LEFT_OUT` reason** for each client golden is "std/http,
+  std/net, std/process": each ends with `exit(0)`.
+- **`http_client_large`'s bodies are 16 MiB,** not 10, by the spec's own
+  rule, sized so that pieces joined one by one miss its 5,000 ms bound
+  (§11).
+- **`index_complete` has a second count,** the files, 231 to 237, beside
+  the programs, 196 to 202.
+- **The chunked decoder reads with `bytes_at`,** not `byte_at` (§3).
+- **Dot segments are removed in every reference form,** as RFC 3986
+  §5.2.2 does, not for a relative path alone.
+- **The lookup cap is per executor thread,** which is one in a program.
+- **`InvalidUrl` has a sixth message,** `the host is not a name or an
+  address`.
+- **Two mutants' named tests change** (§12): "body bytes counted against
+  the head's wall" was caught by no test until part 4b's `/huge-ok-split`
+  line, and "`net_connect_timeout`'s `RT_FUNC_SIGNATURES` entry wrong" is
+  caught by `the_mir_dumps_agree_on_the_corpus_and_the_cases`, not by
+  `s1_builds_the_golden_suite`.
+- **The Selfhost job's time** grew far more than the spec's +1% to +1.5%
+  (§13).
+
+### 10. Decisions the spec does not settle
+
+Each cheap to change: `nova-bench-http`'s README target, which uses no
+`Server`, is a control, and a second target, a `Server` with one route,
+carries the handler's cost (§11); every `1xx` but `101` is skipped, not
+only `100`, `102` and `103`; spaces and tabs after a chunk size are
+accepted, and a close during the trailers is `Transport`, `connection
+closed mid-body`; a duplicate `content-length` is refused only where it
+frames the body; the reused kinds' messages (§6); an empty `location`
+resolves to the current URL; `data:,hello` and `http:///echo` are
+refused as `BadResponse`, a scheme recognised strictly; "another host"
+compares the scheme, the lower-cased host and the numeric port;
+`http_handler_deadline` keeps a sleeping route beside the one that awaits
+the client, five lines asserted; `std/ui/ssr`'s two comments saying a
+handler cannot await were reworded; `ms` 0 times out at once and an `ms`
+too large for an `Instant` means no deadline; the redirects golden's
+servers find a target in a `Map` built once (part 4b), and its time under
+GC stress is its own, about 465 allocations a hop, half of them its
+servers', no std loop allocating per byte (part 4a).
+
+### 11. The figures
+
+Measured in the prototype on Linux on 2026-12-08 (4 cores, Rust 1.97.0,
+Node v22.23.4, `clang-18` 18.1.3, no `wasm-opt`). **The check cost,
+before and after** (H11), from part 4a, the base (`a60cfacb`'s code)
+checked out beside the tip and each figure measured in turn in one
+session, the like-for-like comparison:
+
+| Figure | Base | Tip | Change |
+|---|---|---|---|
+| S0's `nova check` of hello world, debug, median of 21 interleaved runs, two sets | 0.119 / 0.111 s | 0.126 / 0.125 s | +6% / +13% (minimums +12% / +14%) |
+| the same, release | 0.045 / 0.047 s | 0.049 / 0.050 s | +9% / +6% |
+| N's check of hello world, median of 15 interleaved, two sets | 0.585 / 0.599 s | 0.668 / 0.678 s | +14% / +13% |
+| native std's code (lines neither blank nor `//`) | 6,492 | 7,230 | +11.4%; `std/http` 790 to 1,528 of 2,093 to 3,474 lines; WASM's std 6,556, unchanged |
+| `nova_playground.wasm`, gzipped (raw) | 716,545 B (2,305,322) | 732,124 B (2,365,691) | +2.2%, `std/http`'s text, parsed for E0092's names; the limit 5,000,000 |
+| the playground's hello world, first compile, median of 10 fresh processes | 103.6 ms | 106.3 ms | within the spread |
+| the same, median of five | 53.9 ms | 60.3 ms | +12%, against its 2 s line |
+| `cargo test --workspace` (three parts) | 2,922 passed, 1 failed, 9 ignored; 371.9 s | 2,947, 1, 9; 425.3 s | +25 tests, +14%; the failure the IPv6 test, no IPv6 here |
+| `selfhost.rs`, four runs each, interleaved | 179.00, 187.79, 198.21, 182.24 s | 207.01, 202.76, 228.17, 213.81 s | medians 185.0 to 210.4 s, **+13.7%**; the pairs +8.0% to +17.3% (§13) |
+
+The parts' figures add where each change came from: the handler change
+(part 1) moved no check measurably; the client (part 3a) moved S0's check
+by +10% and N's by +8.9%, as std's code grew 9.3%; redirects (part 3b)
+by +3.2% and +1.8% to +2.7%.
+
+**`nova-bench-http`** (part 1; `docs/benchmarks/README.md`'s procedure:
+a release `nova`, the Cranelift backend, 200 connections, 30 s after a 5
+s warm-up, loopback, the generator's `--self-test` ceiling first): a
+`Server` with one route, served by `listen_on`, 42,720 requests a second
+before (a synchronous closure) and 39,967 after (an `async fn`), medians
+of four rounds, the base's binary run beside the tip's: **-6.4%**, the
+rounds -1.9% to -15.7%; the README's own target, which uses no `Server`,
+unchanged at 53,000 to 55,000; errors 0 in every run.
+
+**N's `.ll` and the bootstrap** (parts 2 and 4a): N's `.ll` 13,026,170
+bytes to 13,035,726, the same 2,107 functions, 113 `declare`s to 115:
++9,452 N's tables, +104 S0's two `declare`s; commits after the tables
+change nothing in it. **S1 == S2 == S3,** 14,882,816 bytes each with the
+debug runtime (6.4: 14,341,152), N's `.ll` the same from S0, S1 and S2,
+in 50.01 s; S1 linked with the base's runtime is 14,341,160 bytes, so the
+growth is the runtime, which every native program links whole.
+
+**What every program links:** hello world built `--release` with the
+release runtime, as an installed `nova` links it, **8,222,960 bytes to
+8,270,656 (+47,696, +0.58%)**, its code 1,825,497 to 1,858,921 bytes
+(+33,424); 203 new symbols, 29,406 bytes, of which `resolve.rs` 16,481,
+`net.rs`'s connect states 3,729, `std`'s thread and lock code 1,671 and
+`http_parse_response` 848 (part 4a). The release `nova` grows from
+28,142,352 to 28,463,008 bytes.
+
+**The lookup thread on Linux** (part 2): a numeric address connects in
+0.011 ms with no thread; `localhost` through the thread in 1.243 ms
+(`getaddrinfo` itself 0.002 ms); a lookup that never ends is `TimedOut`
+at 50.2, 300.2 and 1,000.3 ms for deadlines of 50, 300 and 1,000; nine
+such lookups hold 8 threads, `/proc` showing 10 tasks, the ninth waiting;
+a 200 ms wait polls 17 times.
+
+**Bodies, joined and not** (part 3a): 16 MiB of 4 KiB chunks take under
+0.2 s joined pairwise, under `nova run`, `nova build` and `--release`,
+with either runtime, and 13.2 to 17.9 s joined one by one; at 10 MiB the
+release runtime reads each framing in 38 to 77 ms; the built program's
+peak is 494 MiB at 16 MiB.
+
+**The goldens** (part 4b, at the tip; `nova run` / `nova build` and the
+binary / `nova run` under GC stress): `http_client_api` 0.88 / 1.04 /
+8.15 s; `http_client_framing` 0.70 / 0.92 / 6.33 s; `http_client_timeouts`
+1.41 / 1.65 / 1.45 s; `http_client_redirects` 0.96 / 1.18 / 17.45 s;
+`http_handler_awaits` 0.69 / 0.82 / 1.02 s; `http_client_large` 1.42 /
+1.60 s, without GC stress (part 3a). The redirects golden's servers
+looking a target up in a `Map` took its stress run from 17.52 s to 16.73
+s and 16.41 s in two interleaved rounds, about 5%, inside a single run's
+spread. `http_handler_deadline` takes 14.6 s, its program waiting to 14
+s; `http_abandoned_send` 3.4 s, its programs 0.31 s built.
+
+**Elsewhere at the tip:** `s1_builds_the_golden_suite` and
+`n_build_answers_as_s0_does_with_clang` with `clang-18`, 2 passed, the
+six goldens built by N equal to S0's `--release`; the release walk "164
+passed, 9 excluded"; 1.78's `cargo check --locked --workspace` under `-D
+warnings` clean; `cargo fmt`, both of CI's Clippy commands and `nova fmt
+--check std examples selfhost` clean; the stability snapshots current,
+`stability__std_http.snap` alone changed; no `Cargo.toml` or
+`Cargo.lock` change.
+
+### 12. The mutants
+
+The spec's §5, 27, each a throwaway edit, `nova` rebuilt, the named
+tests run, the tree restored and clean after each (parts 1 to 4b):
+
+| Mutant | Caught by |
+|---|---|
+| `serve` awaiting `dispatch` before `timeout` | `http_handler_deadline`: the handler resumed, 87 response bytes, closed at 42 s |
+| `send` awaiting `exchange` without a task of its own | `http_handler_deadline`: "upstream: not closed after ms 30032"; and part 4b's `http_abandoned_send`: "server: closed by the client at its deadline false" |
+| `dispatch` not awaiting the fallback: dropping the `.await` alone is E0010 ("match arms have incompatible types: expected `Future<Response>`, found `Response`"), so run as the fallback's future made and dropped and `not_found` answered | `http_routes_run` ("404 not found" for "404 fallback /nope?x=1 (0 params)"), `http_listen_on_run` |
+| no `host` header | `http_client_api_runs` ("host -") |
+| `content-length` ignored, the body read to the close | `http_client_framing_runs` (`[helloEXTRA]`; `/short-length` 200); `http_client_api` hangs instead, std's `Server` keeping its connection open |
+| chunk extensions kept in the size: a size line with anything after its digits refused | `http_client_framing_runs` |
+| trailers kept in the body | `http_client_framing_runs` |
+| a `100` returned as the response | `http_client_framing_runs` |
+| a body read after a `HEAD`, `204` or `304` (one mutant) | `http_client_framing_runs`, `http_client_api_runs` |
+| a repeated header's last value kept | `http_client_framing_runs` (`x-multi=c`) |
+| body bytes counted against the head's wall (the whole buffer to the parser) | **no test in part 4a**: `/big-head`'s head and body arrive in one read; part 4b's `/huge-ok-split` line catches it, "HeadTooLarge the response's head is longer than 65536 bytes" |
+| the runtime's response wall at 8,192 | `http_client_framing_runs`; `a_response_head_at_its_byte_ceiling_parses_and_one_byte_over_is_rejected` |
+| no body limit for a close-delimited body | `http_client_framing_runs` |
+| a `303` keeping the `POST`; a `307` turned into a `GET`; `authorization` kept across hosts; an eleventh redirect followed; a relative location resolved against `/` | `http_client_redirects_runs`, each |
+| `https` refused as `InvalidUrl` | `http_client_api_runs` |
+| a client read without a deadline | `http_client_timeouts_runs` ("Transport connection closed mid-head bounded false") |
+| pieces concatenated one by one | `http_client_large_runs` ("/chunked: 200 same true bounded false") |
+| the connect parked with no deadline | `a_connect_still_pending_at_its_deadline_is_closed_and_timed_out_leaving_no_socket` |
+| only the first address tried | `a_name_giving_a_refused_address_then_a_live_one_connects_to_the_second` |
+| a numeric address sent through the thread | `a_numeric_address_starts_no_lookup_thread` |
+| the lookup's deadline ignored | `a_lookup_that_never_ends_times_out_at_its_deadline_and_an_abandoned_one_is_swept` (at the gate's 60 s, a wrong status, not a hang) |
+| `http_parse_response`'s signature wrong in N's `typeck_call.nova` | `the_hir_dumps_agree_on_std_the_corpus_and_the_cases` (std's check and test parts differ) |
+| `net_connect_timeout`'s `RT_FUNC_SIGNATURES` entry wrong in N's `mir.nova` | **not `s1_builds_the_golden_suite`,** which passes, a `declare`'s parameters not reaching the object code; caught by `the_mir_dumps_agree_on_the_corpus_and_the_cases`: "S0 declare ptr @nova_rt_net_connect_timeout_future(ptr, i64) / N declare ptr @nova_rt_net_connect_timeout_future(ptr)" |
+
+All 27 are caught, 25 by the tests the spec named, one by a line part
+4b added, and one by the `.ll` differential in place of the spec's test.
+Part 4b ran one more for the doc example it added: the default body limit
+at 20 MiB fails `max_body_bytes`'s doc test ("connection closed mid-body"
+for its message).
+
+The plan cut from this prototype adds fifteen more, for what no mutant
+above shows failing, each run at its last commit by its own commands.
+Ten are for the runtime's unit tests, so that each of the seventeen new
+ones fails under some mutant: a partial response head's status negated
+(`a_partial_response_head_is_status_one_and_carries_nothing_else`); a
+response's minor version required to be 1, refusing an HTTP/1.0 head
+(`a_response_head_without_a_reason_or_with_lf_line_ends_parses`); every
+response error read as a malformed status line
+(`each_malformed_response_head_is_its_errors_status_of_length_one` and
+`more_response_headers_than_the_ceiling_is_error_two_and_the_ceiling_parses`);
+a header's value length written as its name's
+(`parses_a_response_with_two_headers`, the wall's test and
+`a_response_header_value_with_bytes_over_0x7f_is_carried_as_it_is`); the
+cap at nine
+(`nine_lookups_that_never_end_start_eight_threads_and_the_ninth_waits_at_the_cap`);
+a poisoned slot read as a lookup still running
+(`a_poisoned_slot_is_a_failed_lookup_not_a_panic`, `TimedOut` at its
+10 s deadline in place of `NotFound`); the system lookup given the host
+without its port
+(`localhost_connects_to_a_listener_on_127_0_0_1_in_either_order_of_its_addresses`;
+"only the first address tried" leaves that test passing on a machine
+whose `localhost` is `127.0.0.1` alone); a wake past the deadline, the
+deadline compared with the time now rather than with the wake
+(`the_interval_doubles_to_16_ms_and_a_wake_never_passes_the_deadline`);
+a bracketed host taken as a name (`a_target_is_numeric_a_name_or_invalid`);
+and a failed lookup's message made with `format!`
+(`no_resolve_function_can_panic`). Five are for N's tables that no
+mutant above touches, each a slip in one table, the two builtins taken in
+turn: `NetConnectTimeout` listed in `GLOBAL` rather than `STD_ONLY`,
+`HttpParseResponse` left out of `BUILTIN_VARIANTS` and
+`net_connect_timeout` out of `BUILTIN_NAMES`, each failing the
+resolution, HIR and MIR differentials; `HttpParseResponse` left out of
+`BUILTIN_LOWERING` and `NetConnectTimeout` out of `RT_FUNC_VARIANTS`,
+each failing the MIR differential alone. A differential names only the
+first file where its two sides part, so each new case was also run alone
+through S0 and through an N built from a copy of `selfhost/` under each
+of N's seven edits. Two show their own subject, under the `GLOBAL` edit
+alone: `_101` (S0's E0001 against N's "`net_connect_timeout` takes 2
+arguments but 0 were supplied") and the reserved-word case's
+`net_connect_timeout` line (S0's own function against N's builtin). The
+others agree, or differ only by what every program's dump carries. Where
+N's check of std fails (the `typeck_call.nova` signature,
+`BUILTIN_VARIANTS`, `BUILTIN_NAMES`), `_101`, `_102` and the five check
+cases differ by std's diagnostics, which N then adds to each program's
+dump, and the MIR case's and the clean check case's MIR dumps by
+`checked=false`. Those two `.ll`s differ by their `declare` under the
+`RT_FUNC_SIGNATURES` edit, and N aborts on both under the
+`RT_FUNC_VARIANTS` one. The WASM case, `get_on_wasm_is_e0092`, differs
+under the `GLOBAL` edit by the resolution dump's listing of the builtins
+in scope, which then names `net_connect_timeout` in every program's,
+and under the `BUILTIN_NAMES` edit by N aborting (std's `WASM_ONLY`
+builtins, seeded on WASM alone, the last of them named past the
+shortened list's end). The `BUILTIN_LOWERING` edit changes none of the
+new cases, none of which calls `http_parse_response`; the corpus shows
+it. So these own verdicts, which N needed no change to give, no mutant
+shows: `_102`'s own call, the reserved-word case's
+`http_parse_response` line, the check and MIR cases' verdicts, and the
+WASM case's E0092, which is the type checker's and which that case's
+resolution dump does not carry.
+
+### 13. The Selfhost job's lines (H11, H15)
+
+The Selfhost job's lines are 80, 100 and 110 s on Linux, macOS and
+Windows; on #158 it took 76.87, 97.17 and 96.42 s. The spec expected +1%
+to +1.5% from 6.5a. Locally `selfhost.rs` grew **+13.7%** (§11's
+interleaved runs), the pairs +8.0% to +17.3%; the sum of its tests' times
+grew 692.6 s to 828.6 s (+19.6%), led by
+`every_form_the_emitter_handles_occurs_in_the_compared_ll`, 63.4 to 114.2
+s, which runs S0's and N's MIR and `.ll` of the whole corpus, the body
+fuzzers, 36.2 to 50.4 s, and `n_build_and_check_answer_as_s0_does`, 18.7
+to 28.1 s. Two causes show: every N invocation checks all of std, whose
+check grew 14%, and the six new goldens are large corpus programs, their
+S0 MIR and `.ll` 1.7 to 2.9 MB each. Applied to #158's times, +13.7%
+gives about 87, 110 and 110 s: the Linux and macOS lines crossed and
+Windows' at its line, and even the lowest pair, +8.0%, gives 83 and
+105 s. Locally S0 runs at opt-level 0 and N on the debug runtime, where
+the job runs S0 at opt-level 1 and N on the release runtime, which does
+not remove either cause.
+
+The user's ruling of 2026-12-08 on these figures: **H15**
+"ทำตาม H11 ให้ CI ตัดสิน (แนะนำ)" ("follow H11, let CI decide",
+recommended), over reducing the time first in another part of the
+prototype or raising the lines here. So the plan goes on, these local
+figures are recorded here, and this pull request's CI settles it: if its
+Selfhost job crosses a line, the figures go to the user again, 6.2's
+choice first, to accept the time, record it in the ledger and look again
+at `main`'s next run.
+
+### 14. What the prototype could not run, and what this pull request's CI runs first
+
+Every part ran on one Linux machine. Not run there, so first run by this
+pull request's CI: **macOS and Windows** altogether, the lookup thread
+on both (`getaddrinfo`'s thread safety, and Winsock started by `std`'s
+lookup, are general knowledge for CI to confirm), the order of
+`localhost`'s addresses there, and the connect seam's `#[cfg(windows)]`
+half, written and read, not built; the client's goldens and the 11 s
+deadline test on slow runners, with wide bounds; **the Browser job's
+`ssr.mjs`,** which fails here identically at the base and the tip, under
+Playwright 1.63 where CI pins 1.56.1, while `blog.mjs` passes in
+Chromium on the moved handlers; **`blog.mjs --release`,** which needs
+`wasm-opt`, not installed here; **the Browser job's Lighthouse gate,** a
+median Performance score of at least 95 over three runs on each page it
+measures, the blog's on its async handlers among them, which no run has
+measured since the handlers moved (Lighthouse is not installed here);
+the MSRV job's `wasm32` step, which needs
+1.78's `wasm32` target; the IPv6 connect test, which fails at the base
+too on a machine without IPv6; and **the Selfhost job's lines** under
+H15 (§13).
+The Release workflow does not run: 6.5a changes no manifest, lock, build
+script or release script. Its figures are the pull request's, not this
+record's: they are in its body and its checks.
+
+### 15. The rule
+
+A handler is `fn(Request) -> Future<Response>`, and the server's request
+deadline bounds the handler and the write together. The client's every
+wait has a deadline, and its own task closes its socket by it. No
+thread but the executor's runs Nova code or touches its heap; a runtime
+thread is given owned Rust values and hands back owned Rust values. A
+new runtime function is listed in S0's and N's tables in one commit,
+appended to `STD_ONLY`. Every claim of a std module's docs and of its
+`20-STDLIB.md` section is held by a golden line, a doc test or a unit
+test, or left out until one holds it. The records name `main`'s commits
+only, by 8 characters, and pull request numbers; no local path, no
+person's name or email, no model identifier.
+
+## Consequences
+
+- **6.5b adds HTTPS** over this deadline and these limits: `rustls` and
+  `webpki-roots` (H3), the handshake over the poller, the roots, a test
+  certificate and a TLS test server, `Tls` gaining the handshake's and
+  the certificate's failures, `https` to `http` refused with `Tls` as
+  the spec recommends, and the Release workflow's run; on the user's
+  word.
+- **6.6's threat model gains the client and the lookup thread:** the
+  URL parser, the response parser and its walls, redirects across
+  hosts, the deadline, and the thread's soundness argument (§5).
+- **6.9 builds on the awaiting handler:** each request builds two state
+  objects, about 6% fewer requests a second here; one core and
+  `FD_SETSIZE` remain 6.9's (ADR 0013).
+- **The Selfhost job** is settled by this pull request's CI under H15
+  (§13).
+- **The 11 claims left out of §6** (§8) wait for tests that hold them,
+  in the plan or later.
+- **The spec's §10 items are additions:** keep-alive and pools, HTTP/2,
+  a `Client` with settings, proxies from the environment, IDN, a
+  deadline per address or "happy eyeballs", `bind` off the thread,
+  `set-cookie` parsed into `cookies`, a cookie jar, `content-encoding`,
+  streaming bodies, chunked requests, a public `Url`, a typed JSON
+  decoder, a `ready` helper, UDP.
+- **Frozen at `1.0.0`:** the handler type; the client's API; the
+  `Response` the client returns, whose fields are all public, so no field
+  for the final URL or a reason phrase can be added without a break;
+  joined headers; the seventeen kinds.
+- **Found, outside 6.5a:** std's `Server` writes a body in answer to a
+  `HEAD`, which RFC 9110 §9.3.2 forbids, at the base too; and every
+  evaluation of a string literal allocates, natively and under `nova
+  run`. Each is for a later phase.
+
+## References
+
+- Spec: `docs/superpowers/specs/2026-12-08-phase-6-5a-the-http-client-and-handlers-that-await-design.md`,
+  and the plan cut from this prototype,
+  `docs/superpowers/plans/2026-12-09-phase-6-5a-the-http-client-and-handlers-that-await.md`
+- `docs/phase-6-plan.md` §1's P8 and P9, §3 decisions 5, 11 and 12, §4's
+  6.5, §5's CI time
+- ADRs 0009 and 0013 (the thread), 0019 (the offset table), 0045 and 0046
+  (`ui::ssr` and the blog), 0047 (the backlog), 0062 (decision 5), 0064
+  (`docs/stability.md`'s "Before 1.0.0"), 0065, 0066
+- `nova-spec/20-STDLIB.md` §6 and §16; `nova-spec/60-EXAMPLES.md` §5
+- `httparse` 1.10.1; RFC 9110, RFC 9112 §6.3, RFC 3986 §5.2
diff --git a/docs/phase-6-plan.md b/docs/phase-6-plan.md
index 996e684e..3e04f489 100644
--- a/docs/phase-6-plan.md
+++ b/docs/phase-6-plan.md
@@ -662,6 +662,48 @@ May split into 6.5a (the client over plain HTTP, and the handlers) and
   serves, there being no `async` closures; how much `rustls` grows each
   native program; bundled roots or the system's.
 
+**Amended 2026-12-.. (6.5a, branch `claude/loving-archimedes-frtf5q-65a`,
+ADR 0067; spec
+`docs/superpowers/specs/2026-12-08-phase-6-5a-the-http-client-and-handlers-that-await-design.md`):**
+6.5 splits in two, by the user's H1: 6.5a, the client over plain HTTP
+and handlers that await, with no new crate; and 6.5b, HTTPS over
+`rustls` and `webpki-roots`, with its own spec, prototype, plan and pull
+request, and the Release workflow's run. 6.5a builds, in `std/http`,
+native only: handlers that are `async fn`s, `fn(Request) -> Future<Response>`,
+awaited by the server under the request's one 10-second deadline, every
+handler in std, the examples, the blog and the tests moved to them and
+the old form refused with E0010 (H2, H9); the client, `get`, `post` and
+`ClientRequest`, returning the server's own `Response`, with
+`json_body` (H5, H6), redirects, one deadline of 30 seconds by default,
+a head of 64 KiB and 100 headers and a body of 10 MiB by default (H8);
+the response head parsed by a new runtime function,
+`http_parse_response`, over `httparse` (H10); a host name looked up on a
+thread of the runtime's, the first in production, which touches no Nova
+object, and every address tried, for the client and `std/net`'s
+`connect`, with a second new runtime function, `net_connect_timeout`
+(H4, H14); and `HttpErrorKind`'s seven new kinds, `Timeout` among them
+(H7, H13). The question this entry asks of a JSON decoder is answered
+by `json_body`, returning a `JsonValue`; only `async fn` handlers, and a
+closure serves by calling one. **The check cost** (H11), the base and
+the tip measured side by side in the prototype: S0's check of hello
+world 0.119 s to 0.126 s and 0.111 s to 0.125 s (two sets), N's 0.585 s
+to 0.668 s (+14%), native std's code 6,492 to 7,230 lines (+11.4%), the
+playground's compiler 716,545 to 732,124 bytes gzipped, the suite 371.9
+s to 425.3 s, and `selfhost.rs` 185.0 s to 210.4 s (+13.7%, medians of
+four runs each, interleaved), against the spec's +1% to +1.5%. Applied
+to #158's times, that is about 87, 110 and 110 s against the Selfhost
+job's lines of 80, 100 and 110 s; the user's H15 leaves it to this pull
+request's CI, a line crossed going to the user with 6.2's choice first.
+A `Server` with one route serves about 6% fewer requests a second, each
+request now building two state objects. Every native program links the
+lookup thread's code: hello world grows by 47,696 bytes with the release
+runtime. The code and its tests, before the docs and the records, add
+5,795 lines and remove 573, against this entry's 1,500 to 3,000 for all
+of 6.5; ADR 0067 records the spec's departures with the figures, each
+measured in the prototype on Linux on 2026-12-08.
+6.5b is next, on the user's word. This plan's `path:line`s stay
+`4fe11d55`'s.
+
 ### 6.6 — Hardening
 - **Goal:** what an auditor is handed, and checks that keep it true.
 - **Deliverables:** a threat model (`docs/security/`, name per spec):
diff --git a/nova-spec/00-MASTER-SPEC.md b/nova-spec/00-MASTER-SPEC.md
index c6505411..24c5f63b 100644
--- a/nova-spec/00-MASTER-SPEC.md
+++ b/nova-spec/00-MASTER-SPEC.md
@@ -1017,6 +1017,17 @@ the text. Its answers equal the `regex` crate's on a fixed-seed corpus,
 natively and under Node, and the name `regex` is std's, as `dom` and
 `ui` are.
 
+**Amended 2026-12-.. (branch `claude/loving-archimedes-frtf5q-65a`, ADR
+0067):** the plan's P9 has its client, over plain HTTP, and handlers
+that await
+(`docs/superpowers/specs/2026-12-08-phase-6-5a-the-http-client-and-handlers-that-await-design.md`):
+`get`, `post` and `ClientRequest` in `std/http`, native only, returning
+the server's own `Response`, with redirects, one deadline and size
+limits, and a handler that is an `async fn`, `fn(Request) -> Future<Response>`,
+which the server awaits under the request's deadline. A host name is
+looked up on a thread of the runtime's that touches no Nova object.
+HTTPS waits for 6.5b, with its own spec, by the user's H1.
+
 ---
 
 ## 4. Files in This Spec Bundle
````

- [ ] **Step 3: The day** (ruling (a), decision 29). `bash
  "$P/exec65/redate.sh" records "$(date -u +%F)"`. Expected, `DAY` the
  commit's UTC day:

  ```
  redate: ADR 0067's Status (docs/adr/0067-the-http-client-and-handlers-that-await.md): DAY
  redate: the plan's 6.5a note (docs/phase-6-plan.md): DAY
  redate: the note in nova-spec/00-MASTER-SPEC.md (nova-spec/00-MASTER-SPEC.md): DAY
  redate: the note in docs/adr/0009-async-execution-model.md (docs/adr/0009-async-execution-model.md): DAY
  redate: the note in docs/adr/0013-io-poller.md (docs/adr/0013-io-poller.md): DAY
  redate: the note in docs/adr/0019-offset-table-intrinsic-boundary.md (docs/adr/0019-offset-table-intrinsic-boundary.md): DAY
  redate: the note in docs/adr/0046-the-blog-and-what-std-gains-for-it.md (docs/adr/0046-the-blog-and-what-std-gains-for-it.md): DAY, DAY
  redate: the note in docs/adr/0047-phase-4-boundary.md (docs/adr/0047-phase-4-boundary.md): DAY
  redate: history in docs/adr/0067-the-http-client-and-handlers-that-await.md, /approved on (DATE) with H13/: 2026-12-08
  redate: history in docs/adr/0067-the-http-client-and-handlers-that-await.md, /prototype on Linux on (DATE) and labelled/: 2026-12-08
  redate: history in docs/adr/0067-the-http-client-and-handlers-that-await.md, /The user's decisions of (DATE), after/: 2026-12-07
  redate: history in docs/adr/0067-the-http-client-and-handlers-that-await.md, /those two, of (DATE), stand/: 2026-12-08
  redate: history in docs/adr/0067-the-http-client-and-handlers-that-await.md, /\*\*H14\*\* \"[^\"]*\" \((DATE)\)/: 2026-12-08
  redate: history in docs/adr/0067-the-http-client-and-handlers-that-await.md, /\*\*H13\*\* \"[^\"]*\" \((DATE)\)/: 2026-12-08
  redate: history in docs/adr/0067-the-http-client-and-handlers-that-await.md, /Measured in the prototype on Linux on (DATE) \(4 cores/: 2026-12-08
  redate: history in docs/adr/0067-the-http-client-and-handlers-that-await.md, /The user's ruling of (DATE) on these figures/: 2026-12-08
  redate: history in docs/adr/0067-the-http-client-and-handlers-that-await.md, /has a dated amendment after (DATE)'s/: 2026-10-21
  redate: history in docs/phase-6-plan.md, /measured in the prototype on Linux on (DATE)\./: 2026-12-08
  redate: ok
  ```

  The block carries the placeholder `2026-12-..` in each of the nine
  places (decision 29); the command writes the execution's own day, and
  Step 4's `--check` reads each from its file.
- [ ] **Step 4: The checks.** Run, before the commit, each a command of
  its own (the fourth reads a day from a file and uses it in the same
  line; each tool call is a fresh shell):

  ```sh
  python3 -I "$P/exec65/cites67.py" | tail -n 1
  python3 -I "$P/exec65/recchk67.py" "$P/exec65/msg-65-t8.txt" | tail -n 2
  bash "$P/exec65/redate.sh" --check records 2026-01-01 | tail -n 1; bash "$P/exec65/redate.sh" --check records "$(date -u +%F)" | tail -n 1
  D7=$(sed -n 's/^\*\*Amended \([0-9-]*\) (branch `claude\/loving-archimedes-frtf5q-65a`, ADR$/\1/p' nova-spec/60-EXAMPLES.md); echo "$D7"; bash "$P/exec65/redate.sh" --check docs "$D7" | tail -n 1
  python3 -I "$P/exec65/claims67.py" | tail -n 1
  bash .github/scripts/release-notes.sh Unreleased CHANGELOG.md > "$P/exec65/t8-unreleased.txt"; echo "exit $? $(wc -l < "$P/exec65/t8-unreleased.txt") lines"
  git show 0e2fbc7a:CHANGELOG.md > "$P/exec65/cl-base.md"
  diff <(bash .github/scripts/release-notes.sh 0.5.0 "$P/exec65/cl-base.md") <(bash .github/scripts/release-notes.sh 0.5.0 CHANGELOG.md) && echo "0.5.0 unchanged $(bash .github/scripts/release-notes.sh 0.5.0 CHANGELOG.md | wc -l) lines"
  ```

  Expected: `cites: ok 4`; `recchk: 997 lines read, 2 hex words, 9
  branch names (the records'), 2 names built, 0 pending; files [...]`, the
  nine records, and `recchk: ok` (with the message, before the commit;
  after it, with `BASE67` Task 7's commit and no message, the same files
  give 993; a record that does not differ, another file that does, or a
  date placeholder left, fails it); `redate: FAILED` (a wrong day) then
  `redate: ok`; Task 7's day and `redate: ok`; `claims: amendment 247
  lines; ok`; `exit 0 155 lines` (119 before: `### Added`'s and `###
  Changed`'s 6.5a entries); `0.5.0 unchanged 627 lines`. The two hex words
  are `a60cfacb` and `4fe11d55`, `main`'s commits the records cite. No
  build or test reads the records (decision 31): the suite does not run.
- [ ] **Step 5: Commit.** `git add -A`; `git status --short` lists one `A`
  and eight `M`; `git commit -F "$P/exec65/msg-65-t8.txt"`; then `bash
  "$P/exec65/redate.sh" --check records "$(TZ=UTC git log -1
  --date=format-local:%Y-%m-%d --format=%ad)" | tail -n 1` prints
  `redate: ok` (if the day turned before the commit, Step 3 runs again and
  the commit is amended, before Task 9), and `BASE67=HEAD~1 python3 -I
  "$P/exec65/recchk67.py" | tail -n 1` prints `recchk: ok`. `git diff
  --stat bd7255e8 HEAD -- . ':(exclude)docs/superpowers' | tail -n 1`
  prints the dated lines alone, Task 7's three and this task's nine places
  in eight files (the rehearsal: `10 files changed, 12 insertions(+), 12
  deletions(-)`).

### Task 9: Verification, the mutants, the review, the PR, and the merge

**Files:** none in the repository but the review's fixes (Step 8).
Everything else under `$P/exec65/`.

- [ ] **Step 1: The scripts.** `mutants65.py`, the 43 mutants (decision
  38), `mutrun65.py`, which runs them from the repository's root, and the
  two measuring scripts of Step 4, `inter.py` and `pg-measure.mjs`, the
  prototype's:

```sh
cat > "$P/exec65/mutants65.py" <<'NOVA_65_EOF'
"""mutants65.py: the plan's mutants, the 6.5a spec's §5 as the prototype ran
them (part 1's `serve` mutant, part 3a's join, part 3b's six, part 4a's
nineteen; part 4b's run of #9 against its new framing line and of `send`
without its task against `http_abandoned_send`), and part 4b's one on
`max_body_bytes`' default; the main session's ruling (f) on three of them.
One per entry, each a throwaway edit of the committed tree that
mutrun65.py makes, runs and undoes; none is ever committed. M29 to M43
were added by the plan's first fact-check: M29 to M38, one or more for
each of the runtime's new unit tests that no mutant above shows failing;
M39 to M43, one for each of N's tables that no mutant above touches,
the two builtins taken in turn: M39 moves NetConnectTimeout from
STD_ONLY to GLOBAL, and M40 to M43 each leave an entry out. Run from the
repository's root as `python3 -I "$P/exec65/mutants65.py"`, it prints how
many there are. An entry is

    (ID, what, edits, runs, expect)

edits: (path, old, new), `old` occurring exactly once in the file, else
nothing is written and the run stops. runs: (kind, filters), each kind a
command (mutrun65.py): "rt", run_tests and doc_test under CI=1 and
NOVA_REQUIRE_NODE=1; "lib", the libraries' tests; "sh", tests of
selfhost.rs by exact name; "s1", selfhost.rs's ignored tests by exact name
under NOVA_REQUIRE_CLANG=1 with clang-18. expect: the exact set of failing
tests (every test the runs name must fail but those the entry says pass).

Three entries carry the main session's ruling (f): M27's entry in N's
RT_FUNC_SIGNATURES is caught by the .ll differential,
the_mir_dumps_agree_on_the_corpus_and_the_cases, and not by
s1_builds_the_golden_suite, which its runs include and which passes; M3,
"dispatch not awaiting the fallback", is the fallback's future made and
dropped (dropping the `.await` alone is E0010); and M5, the
`content-length` ignored, runs http_client_framing_runs alone:
http_client_api would wait on its 30 s deadline for every request to
std's Server, which keeps its connections open, so a batch would hang past
its time; framing catches it in under a second."""

H = "std/http/lib.nova"
NET = "crates/nova-runtime/src/net.rs"
RES = "crates/nova-runtime/src/resolve.rs"
HTTP = "crates/nova-runtime/src/http.rs"
API, FR, TO, LG, RD = ("http_client_api_runs", "http_client_framing_runs", "http_client_timeouts_runs",
                       "http_client_large_runs", "http_client_redirects_runs")
WIRE = [("rt", f"{API} {FR}")]
# The runtime's unit tests the added mutants run, by the names' starts: http.rs's seven new ones and its
# existing no_http_intrinsic_can_panic, which now also names nova_rt_http_parse_response (M29 to M32);
# net.rs's seven new ones and resolve.rs's three (M33 to M38).
HTTP_NEW = ("http::tests::parses_a_response_with_two_headers http::tests::a_partial_response_head "
            "http::tests::a_response_head http::tests::more_response_headers http::tests::each_malformed_response_head "
            "http::tests::a_response_header_value http::tests::no_http_intrinsic_can_panic")
LOOKUP_NEW = ("net::tests::a_numeric_address_starts net::tests::localhost_connects net::tests::a_name_giving_a_refused "
              "net::tests::a_lookup_that_never_ends net::tests::nine_lookups net::tests::a_poisoned_slot "
              "net::tests::a_connect_still_pending resolve::tests::the_interval_doubles "
              "resolve::tests::a_target_is_numeric resolve::tests::no_resolve_function_can_panic")
HT = "http::tests::"
NT = "net::tests::"
RT_ = "resolve::tests::"
# The differential's three dumps (M39 to M43).
D_RES, D_HIR, D_MIR = ("the_resolution_dumps_agree_on_std_the_corpus_and_the_cases",
                       "the_hir_dumps_agree_on_std_the_corpus_and_the_cases",
                       "the_mir_dumps_agree_on_the_corpus_and_the_cases")
DIFF = [("sh", f"{D_RES} {D_HIR} {D_MIR}")]
BI = "selfhost/src/builtins.nova"

MUTANTS = [
    # Handlers
    ("M1", "serve awaiting dispatch before timeout",
     [(H, "                    match timeout(Duration::from_millis(left), answered(s, conn, f.req)).await {",
       "                    let resp = s.dispatch(f.req).await\n"
       "                    match timeout(Duration::from_millis(left), write_response(conn, resp)).await {")],
     [("rt", "http_handler_deadline")], {"http_handler_deadline"}),
    ("M2", "send awaiting exchange without a task of its own",
     [(H, "    pub async fn send(self) -> Result<Response, HttpError> { spawn(exchange(self)).join().await }",
       "    pub async fn send(self) -> Result<Response, HttpError> { exchange(self).await }")],
     [("rt", "http_handler_deadline http_abandoned_send")], {"http_handler_deadline", "http_abandoned_send"}),
    ("M3", "dispatch not awaiting the fallback: its future made and dropped",
     [(H, "                    Some(h) => h(req).await\n                    None => Response::not_found()",
       "                    Some(h) => { let _ = h(req); Response::not_found() }\n                    None => Response::not_found()")],
     [("rt", "http_routes_run http_listen_on_run")], {"http_routes_run", "http_listen_on_run"}),
    # The wire and framing
    ("M4", "no host header",
     [(H, '    head = "${head}host: ${r.fields.get("host").unwrap_or(host)}\\r\\n"\n', "")], WIRE, {API}),
    ("M5", "content-length ignored, the body read to the close (framing alone: ruling (f))",
     [(H, "            if want > limit { return Err(too_large(limit)) }\n            body_of_length(c, want).await",
       "            if want > limit { return Err(too_large(limit)) }\n            body_to_close(c, limit).await")],
     [("rt", FR)], {FR}),
    ("M6", "chunk extensions kept in the size: a size line with anything after its digits refused",
     [(H, "    if i < line.len() && bytes_at(line, i) != 59 { return -1 }", "    if i < line.len() { return -1 }")],
     WIRE, {FR}),
    ("M7", "trailers kept in the body",
     [(H, "        if line.len() == 0 { trailing = false } else { room = room - line.len() }",
       "        if line.len() == 0 { trailing = false } else { room = room - line.len(); pieces.push(line) }")],
     WIRE, {FR}),
    ("M8", "a 100 returned as the response",
     [(H, "            if parsed[1] >= 100 && parsed[1] < 200 {", "            if parsed[1] > 100 && parsed[1] < 200 {")],
     WIRE, {FR}),
    ("M9", "a body read after a HEAD, a 204 or a 304",
     [(H, "    if !head_only && status != 204 && status != 304 && !unread {", "    if !unread {")], WIRE, {API, FR}),
    ("M10", "a repeated header's last value kept",
     [(H, '                Some(before) => value = "${before}, ${value}"', "                Some(_) => {}")], WIRE, {FR}),
    ("M11", "body bytes counted against the head's wall (the whole buffer to the parser)",
     [(H, "        let window = head_window(c.buf, CLIENT_HEAD_BYTES)", "        let window = c.buf")], WIRE, {FR}),
    ("M12", "the runtime's response wall at 8,192",
     [(HTTP, "pub(crate) const RESPONSE_MAX_HEAD_BYTES: usize = 64 * 1024;",
       "pub(crate) const RESPONSE_MAX_HEAD_BYTES: usize = 8 * 1024;")],
     [("rt", FR), ("lib", "http::tests::a_response_head_at_its_byte_ceiling")],
     {FR, "http::tests::a_response_head_at_its_byte_ceiling_parses_and_one_byte_over_is_rejected"}),
    ("M13", "no body limit for a close-delimited body",
     [(H, "    if first.len() > limit { return Err(too_large(limit)) }\n    let mut pieces: Vec<Bytes> = Vec::new()\n"
          "    pieces.push(first)\n    let mut have = first.len()\n    let mut open = true",
       "    let mut pieces: Vec<Bytes> = Vec::new()\n    pieces.push(first)\n    let mut have = first.len()\n"
       "    let mut open = true"),
      (H, "            if have > limit { return Err(too_large(limit)) }\n            pieces.push(piece)\n        }\n"
          "    }\n    Ok(joined(pieces))",
       "            pieces.push(piece)\n        }\n    }\n    Ok(joined(pieces))")],
     WIRE, {FR}),
    # Redirects
    ("M14", "a 303 keeping the POST",
     [(H, '    if status == 303 || ((status == 301 || status == 302) && verb == "POST") {',
       '    if (status == 301 || status == 302) && verb == "POST" {')], [("rt", RD)], {RD}),
    ("M15", "a 307 turned into a GET",
     [(H, '    if status == 303 || ((status == 301 || status == 302) && verb == "POST") {',
       '    if status == 303 || status == 307 || ((status == 301 || status == 302) && verb == "POST") {')],
     [("rt", RD)], {RD}),
    ("M16", "authorization kept across hosts",
     [(H, '        next.fields = fields_without(next.fields, ["authorization", "cookie", "host"])',
       '        next.fields = fields_without(next.fields, ["cookie", "host"])')], [("rt", RD)], {RD}),
    ("M17", "an eleventh redirect followed",
     [(H, "        if followed == hop.redirect_limit {", "        if followed == hop.redirect_limit + 1 {")],
     [("rt", RD)], {RD}),
    ("M18", "a relative location resolved against /",
     [(H, '        "${origin}${directory_of(path)}${reference}"', '        "${origin}/${reference}"')],
     [("rt", RD)], {RD}),
    # Errors and deadlines
    ("M19", "https refused as InvalidUrl",
     [(H, '    if u.scheme == "https" { return Err(no_tls()) }\n    // A copy of its own',
       '    if u.scheme == "https" { return Err(bad_url("the scheme is not http or https")) }\n    // A copy of its own')],
     [("rt", API)], {API}),
    ("M20", "a client read without a deadline",
     [(H, "        match c.conn.read_timeout(max, left).await {", "        match c.conn.read(max).await {")],
     [("rt", TO)], {TO}),
    ("M21", "pieces concatenated one by one",
     [(H, "fn joined(pieces: Vec<Bytes>) -> Bytes {\n    let mut level = pieces.to_array()\n"
          "    if level.len() == 0 { return bytes_from_string(\"\") }\n    while level.len() > 1 {\n"
          "        let mut next = [level[0]; (level.len() + 1) / 2]\n        let mut i = 0\n"
          "        while i < next.len() {\n            if 2 * i + 1 < level.len() {\n"
          "                next[i] = level[2 * i].concat(level[2 * i + 1])\n            } else {\n"
          "                next[i] = level[2 * i]\n            }\n            i = i + 1\n        }\n"
          "        level = next\n    }\n    level[0]\n}\n",
       "fn joined(pieces: Vec<Bytes>) -> Bytes {\n    let mut out = bytes_from_string(\"\")\n"
       "    for p in pieces.to_array() { out = out.concat(p) }\n    out\n}\n")],
     [("rt", LG)], {LG}),
    # The runtime
    ("M22", "the connect parked with no deadline",
     [(NET, "                stage_io_park(socket, Interest::Write, entry.deadline);\n                return Step::Pending;\n"
            "            }\n            Settled::Failed(e) => {",
       "                stage_io_park(socket, Interest::Write, None);\n                return Step::Pending;\n"
       "            }\n            Settled::Failed(e) => {"),
      (NET, "                unsafe { slots.add(CONNECT_SLOT_SOCK).write(fd) };\n"
            "                stage_io_park(socket, Interest::Write, entry.deadline);",
       "                unsafe { slots.add(CONNECT_SLOT_SOCK).write(fd) };\n"
       "                stage_io_park(socket, Interest::Write, None);")],
     [("lib", "net::tests::a_connect_still_pending_at_its_deadline")],
     {"net::tests::a_connect_still_pending_at_its_deadline_is_closed_and_timed_out_leaving_no_socket"}),
    ("M23", "only the first address tried",
     [(NET, "                remove_socket(fd);\n                entry.sock = None;\n                if entry.addrs.is_empty() {\n"
            "                    return Step::Done(fail(&e));\n                }",
       "                remove_socket(fd);\n                entry.sock = None;\n                return Step::Done(fail(&e));"),
      (NET, "            Err(e) => {\n                if entry.addrs.is_empty() {\n                    return Step::Done(fail(&e));\n"
            "                }\n            }",
       "            Err(e) => {\n                return Step::Done(fail(&e));\n            }")],
     [("lib", "net::tests::a_name_giving_a_refused_address")],
     {"net::tests::a_name_giving_a_refused_address_then_a_live_one_connects_to_the_second"}),
    ("M24", "a numeric address sent through the thread",
     [(NET, "        Ok(crate::resolve::Target::Numeric(at)) => crate::resolve::Entry::numeric(at, deadline),",
       "        Ok(crate::resolve::Target::Numeric(at)) => {\n"
       "            crate::resolve::Entry::named(&at.ip().to_string(), at.port(), deadline)\n        }")],
     [("lib", "net::tests::a_numeric_address_starts_no_lookup_thread")],
     {"net::tests::a_numeric_address_starts_no_lookup_thread"}),
    ("M25", "the lookup's deadline ignored",
     [(RES, "            None if matches!(deadline, Some(at) if now >= at) => LookupStep::TimedOut,\n", "")],
     [("lib", "net::tests::a_lookup_that_never_ends")],
     {"net::tests::a_lookup_that_never_ends_times_out_at_its_deadline_and_an_abandoned_one_is_swept"}),
    # N
    ("M26", "http_parse_response's signature wrong in N's typeck_call.nova",
     [("selfhost/src/typeck_call.nova", '        "HttpParseResponse" => (Vec::from_array([TyBytes]), TyArray(TyInt))',
       '        "HttpParseResponse" => (Vec::from_array([TyString]), TyArray(TyInt))')],
     [("sh", "the_hir_dumps_agree_on_std_the_corpus_and_the_cases")],
     {"the_hir_dumps_agree_on_std_the_corpus_and_the_cases"}),
    ("M27", "net_connect_timeout's RT_FUNC_SIGNATURES entry wrong in N's mir.nova (ruling (f))",
     [("selfhost/src/mir.nova", '    ("nova_rt_net_connect_timeout_future", "(Ptr, I64) -> Ptr"),',
       '    ("nova_rt_net_connect_timeout_future", "(Ptr) -> Ptr"),')],
     [("sh", "the_mir_dumps_agree_on_the_corpus_and_the_cases"), ("s1", "s1_builds_the_golden_suite")],
     {"the_mir_dumps_agree_on_the_corpus_and_the_cases"}),
    # Part 4b's doc example
    ("M28", "max_body_bytes' default at 20 MiB",
     [(H, "const CLIENT_MAX_BODY_BYTES: Int = 10485760", "const CLIENT_MAX_BODY_BYTES: Int = 20971520")],
     [("rt", "doc_std_runs_stds_doc_tests_inside_a_project_or_not")],
     {"doc_std_runs_stds_doc_tests_inside_a_project_or_not"}),
    # The runtime's unit tests (F1 of the plan's first fact-check)
    ("M29", "a partial response head's status negated, read as a head over the wall",
     [(HTTP, "        Ok(httparse::Status::Partial) => return status_only(1),\n"
             "        Err(e) => return status_only(error_status(e)),\n    };\n\n    let (Some(_minor), Some(code))",
       "        Ok(httparse::Status::Partial) => return status_only(-1),\n"
       "        Err(e) => return status_only(error_status(e)),\n    };\n\n    let (Some(_minor), Some(code))")],
     [("lib", HTTP_NEW)], {HT + "a_partial_response_head_is_status_one_and_carries_nothing_else"}),
    ("M30", "a response's minor version required to be 1, so an HTTP/1.0 head refused",
     [(HTTP, "    let (Some(_minor), Some(code)) = (resp.version, resp.code) else {",
       "    let (Some(1), Some(code)) = (resp.version, resp.code) else {")],
     [("lib", HTTP_NEW)], {HT + "a_response_head_without_a_reason_or_with_lf_line_ends_parses"}),
    ("M31", "every response error read as a malformed status line",
     [(HTTP, "        Err(e) => return status_only(error_status(e)),\n    };\n\n    let (Some(_minor), Some(code))",
       "        Err(_) => return status_only(-ERR_BAD_REQUEST_LINE),\n    };\n\n    let (Some(_minor), Some(code))")],
     [("lib", HTTP_NEW)],
     {HT + "each_malformed_response_head_is_its_errors_status_of_length_one",
      HT + "more_response_headers_than_the_ceiling_is_error_two_and_the_ceiling_parses"}),
    ("M32", "a response header's value length written as its name's",
     [(HTTP, "            *words.add(3 + at) = value_start;\n            *words.add(4 + at) = h.value.len() as i64;\n"
             "        }\n        *words.add(1 + 3 + 4 * n) = consumed as i64;",
       "            *words.add(3 + at) = value_start;\n            *words.add(4 + at) = h.name.len() as i64;\n"
       "        }\n        *words.add(1 + 3 + 4 * n) = consumed as i64;")],
     [("lib", HTTP_NEW)],
     {HT + "parses_a_response_with_two_headers",
      HT + "a_response_head_at_its_byte_ceiling_parses_and_one_byte_over_is_rejected",
      HT + "a_response_header_value_with_bytes_over_0x7f_is_carried_as_it_is"}),
    ("M33", "the cap at nine lookup threads",
     [(RES, "pub(crate) const MAX_LOOKUP_THREADS: usize = 8;", "pub(crate) const MAX_LOOKUP_THREADS: usize = 9;")],
     [("lib", LOOKUP_NEW)], {NT + "nine_lookups_that_never_end_start_eight_threads_and_the_ninth_waits_at_the_cap"}),
    ("M34", "a poisoned slot read as a lookup still running",
     [(RES, '                Err(TryLockError::Poisoned(_)) => Some(Err(io::Error::other("the lookup failed"))),',
       "                Err(TryLockError::Poisoned(_)) => None,")],
     [("lib", LOOKUP_NEW)], {NT + "a_poisoned_slot_is_a_failed_lookup_not_a_panic"}),
    ("M35", "the system lookup given the host without its port",
     [(RES, "    (host, port).to_socket_addrs().map(|addrs| addrs.collect())",
       "    host.to_socket_addrs().map(|addrs| addrs.collect())")],
     [("lib", LOOKUP_NEW)], {NT + "localhost_connects_to_a_listener_on_127_0_0_1_in_either_order_of_its_addresses"}),
    ("M36", "a wake past the deadline: the deadline compared with now, not with the wake",
     [(RES, "        Some(deadline) if deadline < at => deadline,", "        Some(deadline) if deadline < now => deadline,")],
     [("lib", LOOKUP_NEW)], {RT_ + "the_interval_doubles_to_16_ms_and_a_wake_never_passes_the_deadline"}),
    ("M37", "a bracketed host taken as a name",
     [(RES, "    if host.starts_with('[') {\n        return Err(invalid(\"invalid socket address\"));\n    }\n", "")],
     [("lib", LOOKUP_NEW)], {RT_ + "a_target_is_numeric_a_name_or_invalid"}),
    ("M38", "a failed lookup's message made with format!",
     [(RES, "    let mut message = String::with_capacity(host.len() + why.len() + 18);\n"
            "    message.push_str(\"cannot look up \");\n    message.push_str(host);\n    message.push_str(\": \");\n"
            "    message.push_str(why);\n    io::Error::new(io::ErrorKind::NotFound, message)\n",
       "    io::Error::new(io::ErrorKind::NotFound, format!(\"cannot look up {host}: {why}\"))\n")],
     [("lib", LOOKUP_NEW)], {RT_ + "no_resolve_function_can_panic"}),
    # N's tables (F2 of the plan's first fact-check): M39 an entry moved to GLOBAL, M40 to M43 each one left out
    ("M39", "N's STD_ONLY without NetConnectTimeout, listed in GLOBAL instead",
     [(BI, 'pub const GLOBAL: [String] = ["Println", "Print", "EPrint", "EPrintln", "Panic"]',
       'pub const GLOBAL: [String] = ["Println", "Print", "EPrint", "EPrintln", "Panic", "NetConnectTimeout"]'),
      (BI, '    "NetConnectTimeout",\n    "HttpParseResponse",\n]', '    "HttpParseResponse",\n]')],
     DIFF, {D_RES, D_HIR, D_MIR}),
    ("M40", "N's BUILTIN_VARIANTS without HttpParseResponse",
     [(BI, '    "HttpParseRequest",\n    "HttpParseResponse",\n', '    "HttpParseRequest",\n')],
     DIFF, {D_RES, D_HIR, D_MIR}),
    ("M41", "N's BUILTIN_NAMES without net_connect_timeout",
     [(BI, '    "net_accept",\n    "net_connect_timeout",\n', '    "net_accept",\n')],
     DIFF, {D_RES, D_HIR, D_MIR}),
    ("M42", "N's BUILTIN_LOWERING without HttpParseResponse",
     [("selfhost/src/lower_call.nova", '    "HttpParseRequest",\n    "HttpParseResponse",\n', '    "HttpParseRequest",\n')],
     DIFF, {D_MIR}),
    ("M43", "N's RT_FUNC_VARIANTS without NetConnectTimeout",
     [("selfhost/src/mir.nova", '    "NetAccept",\n    "NetConnectTimeout",\n', '    "NetAccept",\n')],
     DIFF, {D_MIR}),
]

if __name__ == "__main__":
    print(f"{len(MUTANTS)} mutants")
NOVA_65_EOF
```

```sh
cat > "$P/exec65/mutrun65.py" <<'NOVA_65_EOF'
#!/usr/bin/env python3
"""mutrun65.py ID... | all | --check | --precheck ID... | --precheck all:
run the plan's mutants (mutants65.py, Task 9, Step 5) at the tree's HEAD, one
at a time, from the repository's root, in the foreground, as
6.4's mutrun64.py did. Each mutant: the tree checked clean; its edits made;
`cargo build --locked --workspace` and its runs' test executables built
(the rebuild after applying); its runs, each under a time limit, each in a
process group of its own, killed whole on the limit; its files restored
with `git checkout --`; the build and the executables again (the rebuild
after restoring); the tree checked clean. The failing tests (each `test
NAME ... FAILED` line) are compared with the expected set. `--check` only
checks that each edit's old text occurs once; `--precheck` applies each
mutant, builds, checks that `nova check` of hello world prints its one
line (so std still type-checks, with no warning), or, for N's tables, that
S0 checks N, then restores and rebuilds. Results are appended to $EXEC/mut/results.txt, each mutant's log
in $EXEC/mut/ID.log ($EXEC is $P/exec65 unless set); the disk is logged
before each build and run in $EXEC/logs/df.log, after TMPDIR is emptied,
but only when its real path lies inside $P's: an empty value, `/`,
`/tmp`, $P itself or a path outside it is refused, nothing is removed,
and the mutant's log says so; under 6,451 MiB the run stops."""
import os, re, signal, subprocess, sys, time
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from mutants65 import MUTANTS

P = os.environ["P"]
EXEC = os.environ.get("EXEC", f"{P}/exec65")
MUT = f"{EXEC}/mut"
T = "cargo test --locked --workspace --no-fail-fast"
B = "cargo test --locked --workspace"
RT_T = "--test run_tests --test doc_test"
CLANG = "NOVA_REQUIRE_CLANG=1 NOVA_CLANG=clang-18"
RUN = {
    "rt": (f"CI=1 NOVA_REQUIRE_NODE=1 {T} {RT_T} -- ", f"{B} {RT_T} --no-run"),
    "lib": (f"{T} --lib -- ", f"{B} --lib --no-run"),
    "sh": (f"{T} --test selfhost -- --exact ", f"{B} --test selfhost --no-run"),
    "s1": (f"{CLANG} {T} --test selfhost -- --ignored --exact ", f"{B} --test selfhost --no-run"),
}
HELLO = "examples/01-hello-world/src/main.nova"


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
        if any(p.startswith("selfhost/") for p, _, _ in edits):
            probe = subprocess.run(["target/debug/nova", "check", "selfhost/src/main.nova"],
                                   capture_output=True, text=True, timeout=300)
            ok &= probe.returncode == 0 and "error[" not in probe.stderr and "warning" not in probe.stderr
        else:
            probe = hello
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
NOVA_65_EOF
```

```sh
cat > "$P/exec65/inter.py" <<'NOVA_65_EOF'
# inter.py N label=cmd... : N rounds, each running every command once in turn (after one warm-up each); prints medians.
import subprocess, sys, time, statistics, shlex
n = int(sys.argv[1]); cmds = [a.split("=", 1) for a in sys.argv[2:]]
for _, c in cmds: subprocess.run(shlex.split(c), capture_output=True, timeout=300)
ts = {l: [] for l, _ in cmds}
for _ in range(n):
    for l, c in cmds:
        s = time.perf_counter(); r = subprocess.run(shlex.split(c), capture_output=True, timeout=300); ts[l].append(time.perf_counter() - s)
        assert r.returncode == 0, (l, r.stderr[:300])
for l, _ in cmds:
    v = sorted(ts[l]); print(f"{l}: median {statistics.median(v):.3f} s, quartiles {v[len(v)//4]:.3f} {v[3*len(v)//4]:.3f}, min {v[0]:.3f} ({n} runs, interleaved)")
NOVA_65_EOF
```

```sh
cat > "$P/exec65/pg-measure.mjs" <<'NOVA_65_EOF'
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
NOVA_65_EOF
```

  Then, each a command of its own: `python3 -I "$P/exec65/mutants65.py"`
  and `python3 -I "$P/exec65/mutrun65.py" --check`. Expected: `43
  mutants`; `mutrun: the old text of each edit of the 43 mutants occurs
  once`.
- [ ] **Step 2: The suite, as CI's jobs run it.** With `export
  RUST_BACKTRACE=1` after the env file in each tool call of this step.
  The build (the disk check, `cargo build --locked --workspace`, `cargo
  test --locked --workspace --no-run`, each a command of its own), then
  `S` in three runs (prefix `s9`), with this step's labels. Expected:
  each `Finished`; `1347 1 8` (174 s), `2 0 0` (2 s) and `1599 0 1` (319
  s): `2948 1 9 117`, as at Task 6 without it; `grep -c 'Running
  tests/selfhost.rs'` 0; the replay read 9,338 MiB before the third run
  (no `dedup.py`) and 6,850 right after it. Then `cleantmp`.
- [ ] **Step 3: `selfhost.rs`, fmt and clippy.** `SH >
  "$P/exec65/sh-9.txt" 2>&1` with its build, as the Conventions' block
  writes it, with this step's labels; then Task 1, Step 5's checks. Then
  the Playground job's wasm32 clippy (decision 32), as `ci.yml` writes
  it, on the local stable, which has the wasm32 target (`PGW` uses it;
  `-p` as for `PGW`, Global Constraints), each a command of its own:

  ```sh
  dfchk "Task 9 Step 3, before the wasm32 clippy"
  cargo clippy --locked -p nova-playground --target wasm32-unknown-unknown -- -D warnings > "$P/exec65/clippy-wasm32.txt" 2>&1; echo "exit $?"; grep -c '^warning\|^error' "$P/exec65/clippy-wasm32.txt"; tail -n 1 "$P/exec65/clippy-wasm32.txt"
  ```

  Then Rust 1.100's clippy (decision 32), only if the first reading is at
  least 9,000 MiB, each a command of its own:

  ```sh
  dfchk "Task 9 Step 3, before the 1.100 clippy"
  CARGO_TARGET_DIR="$P/exec65/target-1100" cargo +1.100.0 clippy --locked --workspace --all-targets --all-features -- -D warnings > "$P/exec65/clippy-1100-a.txt" 2>&1; echo "exit $?"; grep -c '^warning\|^error' "$P/exec65/clippy-1100-a.txt"; tail -n 1 "$P/exec65/clippy-1100-a.txt"
  CARGO_TARGET_DIR="$P/exec65/target-1100" cargo +1.100.0 clippy --locked --workspace --all-features --test selfhost -- -D warnings > "$P/exec65/clippy-1100-b.txt" 2>&1; echo "exit $?"; grep -c '^warning\|^error' "$P/exec65/clippy-1100-b.txt"; tail -n 1 "$P/exec65/clippy-1100-b.txt"
  dfchk "Task 9 Step 3, right after the 1.100 clippy"
  rm -rf "${P:?}/exec65/target-1100"
  dfchk "Task 9 Step 3, after target-1100 removed"
  ```

  Expected: `SH` 73 passed, 0 failed, 3 ignored, `finished in` about 245
  s (244.63 s, after the container's restart; 150 to 158 s before it);
  the stable clippy commands and `nova fmt --check` clean; the wasm32
  clippy `exit 0`, `0` and `Finished` (8 s); then `exit 0`, `0` and
  `Finished` twice (58 s and 2 s; the replay's reading before was 9,337
  MiB, its `target-1100` 413 MiB), the reading right after them at least
  6,451 MiB, and the reading back where it was once the target is gone.
  Under 9,000 MiB the 1.100 clippy does not run: the ledger says so, and
  the pull request's body ticks clippy on the local stable alone (Step 9
  reads these two files).
- [ ] **Step 4: Rust 1.78, the manifests, `--release` with `clang-18`,
  the bootstrap, the playground with its two tests, the Browser job's two,
  and the check cost.** Each a command of its own:

  ```sh
  dfchk "Task 9 Step 4, before the Rust 1.78 check"
  RUSTFLAGS="-D warnings" CARGO_TARGET_DIR=/dev/shm/nova-msrv-65 cargo +1.78.0 check --locked --workspace > "$P/exec65/msrv.txt" 2>&1; echo "exit $?"; grep -c '^warning' "$P/exec65/msrv.txt"; tail -n 1 "$P/exec65/msrv.txt"
  rm -rf /dev/shm/nova-msrv-65
  git diff --stat 0e2fbc7a HEAD -- Cargo.lock '*Cargo.toml' | wc -l
  git diff --name-only 0e2fbc7a HEAD -- .github crates/nova-cli/build.rs crates/nova-cli/build_support.rs crates/nova-runtime/build.rs tools | wc -l
  sha256sum Cargo.lock
  cleantmp; dfchk "Task 9 Step 4, before the release walk"
  NOVA_REQUIRE_CLANG=1 NOVA_CLANG=clang-18 S --test run_tests -- --nocapture release_golden_suite > "$P/exec65/clang.txt" 2>&1; echo "exit $?"; grep '^test result' "$P/exec65/clang.txt"; grep -o 'release golden: [0-9]* passed, [0-9]* excluded' "$P/exec65/clang.txt"
  dfchk "Task 9 Step 4, right after the release walk"
  cleantmp; dfchk "Task 9 Step 4, before the bootstrap"
  NOVA_REQUIRE_CLANG=1 NOVA_CLANG=clang-18 cargo test --locked --workspace --no-fail-fast --test selfhost -- --ignored --nocapture --exact the_bootstrap_holds_s1_s2_s3 > "$P/exec65/bootstrap.txt" 2>&1; echo "exit $?"; grep '^bootstrap: S1\|^test ' "$P/exec65/bootstrap.txt"
  dfchk "Task 9 Step 4, right after the bootstrap"
  cleantmp; dfchk "Task 9 Step 4, before CI's clang command"
  NOVA_REQUIRE_CLANG=1 NOVA_CLANG=clang-18 cargo test --locked --workspace --all-features --no-fail-fast --test selfhost -- --ignored --nocapture --exact s1_builds_the_golden_suite n_build_answers_as_s0_does_with_clang > "$P/exec65/s1golden.txt" 2>&1; echo "exit $?"; grep '^test \|^test result' "$P/exec65/s1golden.txt"; grep -o '^s1 golden: [0-9]* passed, [0-9]* excluded' "$P/exec65/s1golden.txt"
  dfchk "Task 9 Step 4, right after S1's golden suite"
  dfchk "Task 9 Step 4, before the playground"
  PGW
  W=target/wasm32-unknown-unknown/playground/nova_playground.wasm; echo "raw $(stat -c %s "$W") gzip9 $(gzip -9 -c "$W" | wc -c)"
  rm -rf "${P:?}/exec65/page"; node tools/playground/build.mjs target/wasm32-unknown-unknown/playground/nova_playground.wasm "$P/exec65/page" > "$P/exec65/pg-build.txt" 2>&1; echo "exit $?"; cat "$P/exec65/pg-build.txt"
  node tests/playground/node.mjs "$P/exec65/page" > "$P/exec65/pg-node.txt" 2>&1; echo "exit $?"; cat "$P/exec65/pg-node.txt"
  dfchk "Task 9 Step 4, before the Chromium tests"
  PLAYWRIGHT_BROWSERS_PATH="${PLAYWRIGHT_BROWSERS_PATH:-/opt/pw-browsers}" timeout 300 node tests/browser/playground.mjs "$P/exec65/page" /opt/node-tools > "$P/exec65/pg-browser.txt" 2>&1; echo "exit $?"; cat "$P/exec65/pg-browser.txt"
  cleantmp; PLAYWRIGHT_BROWSERS_PATH="${PLAYWRIGHT_BROWSERS_PATH:-/opt/pw-browsers}" timeout 300 node tests/browser/blog.mjs target/debug/nova "$TMPDIR/blog" /opt/node-tools > "$P/exec65/blog.txt" 2>&1; echo "exit $?"; tail -n 1 "$P/exec65/blog.txt" | cut -c1-120
  PLAYWRIGHT_BROWSERS_PATH="${PLAYWRIGHT_BROWSERS_PATH:-/opt/pw-browsers}" timeout 300 node tests/browser/ssr.mjs target/debug/nova "$TMPDIR/ssr" /opt/node-tools > "$P/exec65/ssr.txt" 2>&1; echo "exit $?"; grep -m 1 'Route is already handled\|ssr:' "$P/exec65/ssr.txt"
  for pid in $(pgrep -f "$P/exec65/tmp/ssr/ssr-app/target/debug/ssr-app-server"); do kill "$pid"; done; ps -eo stat=,args= | grep -v '^ *Z' | grep -c '[c]hrome\|[s]sr-app-server'
  dfchk "Task 9 Step 4, right after the browser tests"
  dfchk "Task 9 Step 4, before the cargo build"
  cargo build --locked --workspace
  ls -l target/debug/nova | awk '{print $5}'
  rm -rf "${P:?}/exec65/n-home"; mkdir -p "$P/exec65/n-home" "$P/exec65/n-tip"
  (cd selfhost && NOVA_HOME="$P/exec65/n-home" ../target/debug/nova build -o "$P/exec65/n-tip/selfhost"); echo "exit $?"
  gzip -dc "$P/proto65/base/nova-base.gz" > "$P/exec65/nova-base"; chmod +x "$P/exec65/nova-base"; ls -l "$P/exec65/nova-base" | awk '{print $5}'
  H=examples/01-hello-world/src/main.nova; T=$PWD/target/debug/nova; B=$P/exec65/nova-base; python3 -I "$P/exec65/inter.py" 21 "S0 base debug=$B check $H" "S0 tip debug=$T check $H"; python3 -I "$P/exec65/inter.py" 21 "S0 tip debug=$T check $H" "S0 base debug=$B check $H"
  H=examples/01-hello-world/src/main.nova; NB="$P/proto65/n-base/selfhost check $H --std $P/proto65/std-base/std"; NT="$P/exec65/n-tip/selfhost check $H --std $PWD/std"; python3 -I "$P/exec65/inter.py" 15 "N base=$NB" "N tip=$NT"; python3 -I "$P/exec65/inter.py" 15 "N tip=$NT" "N base=$NB"
  for i in 1 2 3 4 5 6 7 8 9 10; do echo -n "tip  "; timeout 120 node "$P/exec65/pg-measure.mjs" "$P/exec65/page"; echo -n "base "; timeout 120 node "$P/exec65/pg-measure.mjs" "$P/proto65/page-base"; done
  rm -f "${P:?}/exec65/nova-base"; rm -rf "${P:?}/exec65/page"
  cleantmp; dfchk "Task 9 Step 4, the end"
  ```

  Expected: every reading at least 6,451 MiB, those right after the
  release walk, the bootstrap, S1's golden suite and the browser tests
  among them; `exit 0`, `0` and `Finished` (49 s; the target under
  `/dev/shm`, removed after); `0` (no manifest line changed) and `0` (no
  workflow, script, build script or tool the Release workflow watches:
  decision 36); the lock's `523a0c5b...`; `exit 0`, `test result: ok. 1
  passed`, `release golden: 164 passed, 9 excluded` (31 s; the six new
  goldens among them, built `--release` with `clang-18`); `exit 0`,
  `bootstrap: S1 == S2 == S3, 14882824 bytes each; N's .ll the same from
  S0, S1 and S2, 13035726 bytes` (with the debug build's runtime; CI's job
  links the release one, a size recorded, not expected; N's `.ll` as
  amendment item 3 gives it) and `ok` (62.13 s); `exit 0`, both `ok`, `2
  passed` (109.35 s), `s1 golden: 164 passed, 9 excluded` (CI's command,
  with `--nocapture` for the count); `PGW` `Finished`; `raw 2367227 gzip9
  731477` (the base's 2,305,322 and 714,866, +2.69 % and +2.32 %; CI's
  figures are its own, decision 36); then the page, without `wasm-opt`
  (binaryen is not here), `exit 0`, `the playground's page in
  …/exec65/page: 8 files, 9 examples` and `nova_playground.wasm:
  2,367,227 bytes raw; wasm-opt not run; 732,429 bytes gzipped (zlib
  level 9), the limit 5,000,000`; the Node test, `exit 0` and its one
  line, `playground (Node v22.23.4): loaded in …`, with `depth: 42 kinds,
  15 ran right at 128, all P0002 at 129` (the replay: hello 119.1 ms,
  5,494.0 ms in all); the Chromium test, `exit 0` and its six lines:
  `the compiler ready … ms after navigation; hello world's first compile
  … ms` (under 2,000; the replay's 361 and 199.1 ms), `depth in the
  worker: 84 cases, no throw, 15 kinds ran right at 128, all P0002 at
  129`, the loop stopped by Stop and by the limit, the cap on printing,
  the page without its compiler saying so, and `102 Runs, 8 requests, all
  for the page's files` (37 s in the replay); `blog.mjs` `exit 0` and its
  `blog: every page hydrates in place ...` line (8 s); `ssr.mjs` `exit 1`
  and `route.continue: Route is already handled!` (decision 41: the
  installed Playwright's, at the base too; CI's pinned 1.56.1 decides),
  then `0` once its leftover server is stopped (a zombie is left out);
  `Finished` and `198109088`: `cargo build` puts its own `nova` back in
  `target/debug`, since the last host build before it, CI's clang
  command's `--all-features --test selfhost` build, may leave the tests'
  `nova`, and the base's `nova-base` is a `cargo build` binary (197,359,968
  bytes), so like is timed with like; N's build `exit 0` (9 s, 14,901,504
  bytes); then the check cost (decision 39), each line `LABEL: median …
  s, quartiles … …, min … (21 runs, interleaved)` (15 for N), and twenty
  lines `tip  hello: compiled first … ms; next five …; median … ms` and
  `base hello: ...`, interleaved (the replay: S0 0.159 and 0.158 s at the
  base, 0.173 and 0.175 at the tip; N 0.830 and 0.825, 0.966 and 0.916;
  the playground's firsts' median 131.1 to 126.2 ms, its medians' median
  68.8 to 71.8 ms). If Task 0, Step 2 found no Chromium where
  `PLAYWRIGHT_BROWSERS_PATH` points, or a test stops because Playwright
  finds no browser there, the browser tests are not run here: the ledger
  says so, CI's jobs alone run them, and the pull request's body ticks
  nothing for them. If `$P/proto65/` no longer holds the base's binaries,
  the check cost's base lines are left out and the ledger says so (ADR
  0067 keeps the prototype's figures). The figures go in the ledger.
- [ ] **Step 5: The mutants** (decision 38), on the committed tree, each
  group a command of its own, its mutants' runs in the replay summing to
  at most 375 s, so that with half again each stays under its `timeout
  590` (Conventions) (`mutrun65.py` checks the tree clean before and after
  each mutant, rebuilds after applying and after restoring, checks the
  disk before each build and run, after emptying `TMPDIR` only if it lies
  inside `$P` (Global Constraints), and stops under 6,451 MiB; a killed
  group is restored as the Conventions say):

  ```sh
  timeout 590 python3 -I "$P/exec65/mutrun65.py" M1 M2 M3 M4 M5 M6; git status --short; dfchk "Task 9 Step 5, right after group 1"
  timeout 590 python3 -I "$P/exec65/mutrun65.py" M7 M8 M9 M10 M11 M12 M13; git status --short; dfchk "Task 9 Step 5, right after group 2"
  timeout 590 python3 -I "$P/exec65/mutrun65.py" M14 M15 M16 M17 M18 M19 M20 M21; git status --short; dfchk "Task 9 Step 5, right after group 3"
  timeout 590 python3 -I "$P/exec65/mutrun65.py" M22 M23 M24 M25 M26 M28 M29 M30 M31 M32; git status --short; dfchk "Task 9 Step 5, right after group 4"
  timeout 590 python3 -I "$P/exec65/mutrun65.py" M27 M33 M34 M43; git status --short; dfchk "Task 9 Step 5, right after group 5"
  timeout 590 python3 -I "$P/exec65/mutrun65.py" M35 M36 M39 M40; git status --short; dfchk "Task 9 Step 5, right after group 6"
  timeout 590 python3 -I "$P/exec65/mutrun65.py" M37 M38 M41 M42; git status --short; dfchk "Task 9 Step 5, right after group 7"
  last() { awk '{last[$1] = $0} END {for (k in last) print last[k]}' "$P/exec65/mut/results.txt" | grep -c -- "$1"; }; echo "$(last 'caught, as expected') $(awk '{print $1}' "$P/exec65/mut/results.txt" | sort -u | wc -l)"
  ```

  Expected: each mutant's line ends `rebuilt: ok; tree clean`, its verdict
  `caught, as expected`; nothing from `git status --short`; each reading
  right after a group at least 6,451 MiB; the groups' mutants' runs sum
  to 335, 354, 359, 368, 375, 346 and 327 s; then `43 43`. A
  mutant `CAUGHT OTHERWISE` or `SURVIVES` is recorded in the ledger with
  its failing set and goes to the user; nothing is changed to make it
  pass. Then the build, each a command of its own: `dfchk "Task 9 Step 5,
  the last build"`, `cargo build --locked --workspace`, `cargo test
  --locked --workspace --no-run` and `git status --short`, which prints
  nothing. The mutants, each with its edit (`\n` a line break), what runs
  (`rt`: `CI=1 NOVA_REQUIRE_NODE=1 cargo test --locked --workspace
  --no-fail-fast --test run_tests --test doc_test` with the filters;
  `lib`: the libraries' tests with the filter; `sh`: `--test selfhost`
  with `--exact` and the name; `s1`: `--test selfhost` under
  `NOVA_REQUIRE_CLANG=1 NOVA_CLANG=clang-18` with `--ignored --exact` and
  the name) and what must fail, exactly (the IPv6 test is not in these
  runs), with its run's time, M1 to M28 at `3dbe6d4a` and M29 to M43 at
  `b8990e71`, whose code is the same, as is `bd7255e8`'s (decision 38):

  - **M1**, serve awaiting dispatch before timeout (`std/http/lib.nova`: `                    match timeout(Duration::from_millis(left), answered(s, conn, f.req)).await {` → `                    let resp = s.dispatch(f.req).await\n                    match timeout(Duration::from_millis(left), write_response(conn, resp)).await {`); runs `rt` with `http_handler_deadline`; fails: `http_handler_deadline` (83 s).
  - **M2**, send awaiting exchange without a task of its own (`std/http/lib.nova`: `    pub async fn send(self) -> Result<Response, HttpError> { spawn(exchange(self)).join().await }` → `    pub async fn send(self) -> Result<Response, HttpError> { exchange(self).await }`); runs `rt` with `http_handler_deadline http_abandoned_send`; fails: `http_abandoned_send`, `http_handler_deadline` (70 s).
  - **M3**, dispatch not awaiting the fallback: its future made and dropped (`std/http/lib.nova`: `                    Some(h) => h(req).await\n                    None => Response::not_found()` → `                    Some(h) => { let _ = h(req); Response::not_found() }\n                    None => Response::not_found()`); runs `rt` with `http_routes_run http_listen_on_run`; fails: `http_listen_on_run`, `http_routes_run` (39 s).
  - **M4**, no host header (`std/http/lib.nova`: `    head = "${head}host: ${r.fields.get("host").unwrap_or(host)}\r\n"\n` → nothing); runs `rt` with `http_client_api_runs http_client_framing_runs`; fails: `http_client_api_runs` (50 s).
  - **M5**, content-length ignored, the body read to the close (framing alone: ruling (f)) (`std/http/lib.nova`: `            if want > limit { return Err(too_large(limit)) }\n            body_of_length(c, want).await` → `            if want > limit { return Err(too_large(limit)) }\n            body_to_close(c, limit).await`); runs `rt` with `http_client_framing_runs`; fails: `http_client_framing_runs` (40 s).
  - **M6**, chunk extensions kept in the size: a size line with anything after its digits refused (`std/http/lib.nova`: `    if i < line.len() && bytes_at(line, i) != 59 { return -1 }` → `    if i < line.len() { return -1 }`); runs `rt` with `http_client_api_runs http_client_framing_runs`; fails: `http_client_framing_runs` (53 s).
  - **M7**, trailers kept in the body (`std/http/lib.nova`: `        if line.len() == 0 { trailing = false } else { room = room - line.len() }` → `        if line.len() == 0 { trailing = false } else { room = room - line.len(); pieces.push(line) }`); runs `rt` with `http_client_api_runs http_client_framing_runs`; fails: `http_client_framing_runs` (52 s).
  - **M8**, a 100 returned as the response (`std/http/lib.nova`: `            if parsed[1] >= 100 && parsed[1] < 200 {` → `            if parsed[1] > 100 && parsed[1] < 200 {`); runs `rt` with `http_client_api_runs http_client_framing_runs`; fails: `http_client_framing_runs` (54 s).
  - **M9**, a body read after a HEAD, a 204 or a 304 (`std/http/lib.nova`: `    if !head_only && status != 204 && status != 304 && !unread {` → `    if !unread {`); runs `rt` with `http_client_api_runs http_client_framing_runs`; fails: `http_client_api_runs`, `http_client_framing_runs` (38 s).
  - **M10**, a repeated header's last value kept (`std/http/lib.nova`: `                Some(before) => value = "${before}, ${value}"` → `                Some(_) => {}`); runs `rt` with `http_client_api_runs http_client_framing_runs`; fails: `http_client_framing_runs` (54 s).
  - **M11**, body bytes counted against the head's wall (the whole buffer to the parser) (`std/http/lib.nova`: `        let window = head_window(c.buf, CLIENT_HEAD_BYTES)` → `        let window = c.buf`); runs `rt` with `http_client_api_runs http_client_framing_runs`; fails: `http_client_framing_runs` (53 s).
  - **M12**, the runtime's response wall at 8,192 (`crates/nova-runtime/src/http.rs`: `pub(crate) const RESPONSE_MAX_HEAD_BYTES: usize = 64 * 1024;` → `pub(crate) const RESPONSE_MAX_HEAD_BYTES: usize = 8 * 1024;`); runs `rt` with `http_client_framing_runs` and `lib` with `http::tests::a_response_head_at_its_byte_ceiling`; fails: `http::tests::a_response_head_at_its_byte_ceiling_parses_and_one_byte_over_is_rejected`, `http_client_framing_runs` (52 s).
  - **M13**, no body limit for a close-delimited body (`std/http/lib.nova`: the 5 lines from `    if first.len() > limit { return Err(too_large(limit)) }` to `    let mut open = true` → `    let mut pieces: Vec<Bytes> = Vec::new()\n    pieces.push(first)\n    let mut have = first.len()\n    let mut open = true`; and `std/http/lib.nova`: the 5 lines from `            if have > limit { return Err(too_large(limit)) }` to `    Ok(joined(pieces))` → `            pieces.push(piece)\n        }\n    }\n    Ok(joined(pieces))`); runs `rt` with `http_client_api_runs http_client_framing_runs`; fails: `http_client_framing_runs` (51 s).
  - **M14**, a 303 keeping the POST (`std/http/lib.nova`: `    if status == 303 || ((status == 301 || status == 302) && verb == "POST") {` → `    if (status == 301 || status == 302) && verb == "POST" {`); runs `rt` with `http_client_redirects_runs`; fails: `http_client_redirects_runs` (39 s).
  - **M15**, a 307 turned into a GET (`std/http/lib.nova`: `    if status == 303 || ((status == 301 || status == 302) && verb == "POST") {` → `    if status == 303 || status == 307 || ((status == 301 || status == 302) && verb == "POST") {`); runs `rt` with `http_client_redirects_runs`; fails: `http_client_redirects_runs` (40 s).
  - **M16**, authorization kept across hosts (`std/http/lib.nova`: `        next.fields = fields_without(next.fields, ["authorization", "cookie", "host"])` → `        next.fields = fields_without(next.fields, ["cookie", "host"])`); runs `rt` with `http_client_redirects_runs`; fails: `http_client_redirects_runs` (39 s).
  - **M17**, an eleventh redirect followed (`std/http/lib.nova`: `        if followed == hop.redirect_limit {` → `        if followed == hop.redirect_limit + 1 {`); runs `rt` with `http_client_redirects_runs`; fails: `http_client_redirects_runs` (40 s).
  - **M18**, a relative location resolved against / (`std/http/lib.nova`: `        "${origin}${directory_of(path)}${reference}"` → `        "${origin}/${reference}"`); runs `rt` with `http_client_redirects_runs`; fails: `http_client_redirects_runs` (40 s).
  - **M19**, https refused as InvalidUrl (`std/http/lib.nova`: `    if u.scheme == "https" { return Err(no_tls()) }\n    // A copy of its own` → `    if u.scheme == "https" { return Err(bad_url("the scheme is not http or https")) }\n    // A copy of its own`); runs `rt` with `http_client_api_runs`; fails: `http_client_api_runs` (39 s).
  - **M20**, a client read without a deadline (`std/http/lib.nova`: `        match c.conn.read_timeout(max, left).await {` → `        match c.conn.read(max).await {`); runs `rt` with `http_client_timeouts_runs`; fails: `http_client_timeouts_runs` (69 s).
  - **M21**, pieces concatenated one by one (`std/http/lib.nova`: the 18 lines from `fn joined(pieces: Vec<Bytes>) -> Bytes {` to `}` → the 5 lines from `fn joined(pieces: Vec<Bytes>) -> Bytes {` to `}`); runs `rt` with `http_client_large_runs`; fails: `http_client_large_runs` (53 s).
  - **M22**, the connect parked with no deadline (`crates/nova-runtime/src/net.rs`: `                stage_io_park(socket, Interest::Write, entry.deadline);\n                return Step::Pending;\n            }\n            Settled::Failed(e) => {` → `                stage_io_park(socket, Interest::Write, None);\n                return Step::Pending;\n            }\n            Settled::Failed(e) => {`; and `crates/nova-runtime/src/net.rs`: `                unsafe { slots.add(CONNECT_SLOT_SOCK).write(fd) };\n                stage_io_park(socket, Interest::Write, entry.deadline);` → `                unsafe { slots.add(CONNECT_SLOT_SOCK).write(fd) };\n                stage_io_park(socket, Interest::Write, None);`); runs `lib` with `net::tests::a_connect_still_pending_at_its_deadline`; fails: `net::tests::a_connect_still_pending_at_its_deadline_is_closed_and_timed_out_leaving_no_socket` (35 s).
  - **M23**, only the first address tried (`crates/nova-runtime/src/net.rs`: the 5 lines from `                remove_socket(fd);` to `                }` → `                remove_socket(fd);\n                entry.sock = None;\n                return Step::Done(fail(&e));`; and `crates/nova-runtime/src/net.rs`: the 5 lines from `            Err(e) => {` to `            }` → `            Err(e) => {\n                return Step::Done(fail(&e));\n            }`); runs `lib` with `net::tests::a_name_giving_a_refused_address`; fails: `net::tests::a_name_giving_a_refused_address_then_a_live_one_connects_to_the_second` (28 s).
  - **M24**, a numeric address sent through the thread (`crates/nova-runtime/src/net.rs`: `        Ok(crate::resolve::Target::Numeric(at)) => crate::resolve::Entry::numeric(at, deadline),` → `        Ok(crate::resolve::Target::Numeric(at)) => {\n            crate::resolve::Entry::named(&at.ip().to_string(), at.port(), deadline)\n        }`); runs `lib` with `net::tests::a_numeric_address_starts_no_lookup_thread`; fails: `net::tests::a_numeric_address_starts_no_lookup_thread` (28 s).
  - **M25**, the lookup's deadline ignored (`crates/nova-runtime/src/resolve.rs`: `            None if matches!(deadline, Some(at) if now >= at) => LookupStep::TimedOut,\n` → nothing); runs `lib` with `net::tests::a_lookup_that_never_ends`; fails: `net::tests::a_lookup_that_never_ends_times_out_at_its_deadline_and_an_abandoned_one_is_swept` (88 s).
  - **M26**, http_parse_response's signature wrong in N's typeck_call.nova (`selfhost/src/typeck_call.nova`: `        "HttpParseResponse" => (Vec::from_array([TyBytes]), TyArray(TyInt))` → `        "HttpParseResponse" => (Vec::from_array([TyString]), TyArray(TyInt))`); runs `sh` with `the_hir_dumps_agree_on_std_the_corpus_and_the_cases`; fails: `the_hir_dumps_agree_on_std_the_corpus_and_the_cases` (21 s).
  - **M27**, net_connect_timeout's RT_FUNC_SIGNATURES entry wrong in N's mir.nova (ruling (f)) (`selfhost/src/mir.nova`: `    ("nova_rt_net_connect_timeout_future", "(Ptr, I64) -> Ptr"),` → `    ("nova_rt_net_connect_timeout_future", "(Ptr) -> Ptr"),`); runs `sh` with `the_mir_dumps_agree_on_the_corpus_and_the_cases` and `s1` with `s1_builds_the_golden_suite`; fails: `the_mir_dumps_agree_on_the_corpus_and_the_cases` (174 s).
  - **M28**, max_body_bytes' default at 20 MiB (`std/http/lib.nova`: `const CLIENT_MAX_BODY_BYTES: Int = 10485760` → `const CLIENT_MAX_BODY_BYTES: Int = 20971520`); runs `rt` with `doc_std_runs_stds_doc_tests_inside_a_project_or_not`; fails: `doc_std_runs_stds_doc_tests_inside_a_project_or_not` (44 s).
  - **M29**, a partial response head's status negated, read as a head over the wall (`crates/nova-runtime/src/http.rs`: the 5 lines from `        Ok(httparse::Status::Partial) => return status_only(1),` to `    let (Some(_minor), Some(code))` → the 5 lines from `        Ok(httparse::Status::Partial) => return status_only(-1),` to `    let (Some(_minor), Some(code))`); runs `lib` with `http::tests::parses_a_response_with_two_headers http::tests::a_partial_response_head http::tests::a_response_head http::tests::more_response_headers http::tests::each_malformed_response_head http::tests::a_response_header_value http::tests::no_http_intrinsic_can_panic`; fails: `http::tests::a_partial_response_head_is_status_one_and_carries_nothing_else` (31 s).
  - **M30**, a response's minor version required to be 1, so an HTTP/1.0 head refused (`crates/nova-runtime/src/http.rs`: `    let (Some(_minor), Some(code)) = (resp.version, resp.code) else {` → `    let (Some(1), Some(code)) = (resp.version, resp.code) else {`); runs `lib` with `http::tests::parses_a_response_with_two_headers http::tests::a_partial_response_head http::tests::a_response_head http::tests::more_response_headers http::tests::each_malformed_response_head http::tests::a_response_header_value http::tests::no_http_intrinsic_can_panic`; fails: `http::tests::a_response_head_without_a_reason_or_with_lf_line_ends_parses` (31 s).
  - **M31**, every response error read as a malformed status line (`crates/nova-runtime/src/http.rs`: `        Err(e) => return status_only(error_status(e)),\n    };\n\n    let (Some(_minor), Some(code))` → `        Err(_) => return status_only(-ERR_BAD_REQUEST_LINE),\n    };\n\n    let (Some(_minor), Some(code))`); runs `lib` with `http::tests::parses_a_response_with_two_headers http::tests::a_partial_response_head http::tests::a_response_head http::tests::more_response_headers http::tests::each_malformed_response_head http::tests::a_response_header_value http::tests::no_http_intrinsic_can_panic`; fails: `http::tests::each_malformed_response_head_is_its_errors_status_of_length_one`, `http::tests::more_response_headers_than_the_ceiling_is_error_two_and_the_ceiling_parses` (31 s).
  - **M32**, a response header's value length written as its name's (`crates/nova-runtime/src/http.rs`: `            *words.add(3 + at) = value_start;\n            *words.add(4 + at) = h.value.len() as i64;\n        }\n        *words.add(1 + 3 + 4 * n) = consumed as i64;` → `            *words.add(3 + at) = value_start;\n            *words.add(4 + at) = h.name.len() as i64;\n        }\n        *words.add(1 + 3 + 4 * n) = consumed as i64;`); runs `lib` with `http::tests::parses_a_response_with_two_headers http::tests::a_partial_response_head http::tests::a_response_head http::tests::more_response_headers http::tests::each_malformed_response_head http::tests::a_response_header_value http::tests::no_http_intrinsic_can_panic`; fails: `http::tests::a_response_head_at_its_byte_ceiling_parses_and_one_byte_over_is_rejected`, `http::tests::a_response_header_value_with_bytes_over_0x7f_is_carried_as_it_is`, `http::tests::parses_a_response_with_two_headers` (31 s).
  - **M33**, the cap at nine lookup threads (`crates/nova-runtime/src/resolve.rs`: `pub(crate) const MAX_LOOKUP_THREADS: usize = 8;` → `pub(crate) const MAX_LOOKUP_THREADS: usize = 9;`); runs `lib` with `net::tests::a_numeric_address_starts net::tests::localhost_connects net::tests::a_name_giving_a_refused net::tests::a_lookup_that_never_ends net::tests::nine_lookups net::tests::a_poisoned_slot net::tests::a_connect_still_pending resolve::tests::the_interval_doubles resolve::tests::a_target_is_numeric resolve::tests::no_resolve_function_can_panic`; fails: `net::tests::nine_lookups_that_never_end_start_eight_threads_and_the_ninth_waits_at_the_cap` (32 s).
  - **M34**, a poisoned slot read as a lookup still running (`crates/nova-runtime/src/resolve.rs`: `                Err(TryLockError::Poisoned(_)) => Some(Err(io::Error::other("the lookup failed"))),` → `                Err(TryLockError::Poisoned(_)) => None,`); runs `lib` with `net::tests::a_numeric_address_starts net::tests::localhost_connects net::tests::a_name_giving_a_refused net::tests::a_lookup_that_never_ends net::tests::nine_lookups net::tests::a_poisoned_slot net::tests::a_connect_still_pending resolve::tests::the_interval_doubles resolve::tests::a_target_is_numeric resolve::tests::no_resolve_function_can_panic`; fails: `net::tests::a_poisoned_slot_is_a_failed_lookup_not_a_panic` (40 s).
  - **M35**, the system lookup given the host without its port (`crates/nova-runtime/src/resolve.rs`: `    (host, port).to_socket_addrs().map(|addrs| addrs.collect())` → `    host.to_socket_addrs().map(|addrs| addrs.collect())`); runs `lib` with `net::tests::a_numeric_address_starts net::tests::localhost_connects net::tests::a_name_giving_a_refused net::tests::a_lookup_that_never_ends net::tests::nine_lookups net::tests::a_poisoned_slot net::tests::a_connect_still_pending resolve::tests::the_interval_doubles resolve::tests::a_target_is_numeric resolve::tests::no_resolve_function_can_panic`; fails: `net::tests::localhost_connects_to_a_listener_on_127_0_0_1_in_either_order_of_its_addresses` (28 s).
  - **M36**, a wake past the deadline: the deadline compared with now, not with the wake (`crates/nova-runtime/src/resolve.rs`: `        Some(deadline) if deadline < at => deadline,` → `        Some(deadline) if deadline < now => deadline,`); runs `lib` with `net::tests::a_numeric_address_starts net::tests::localhost_connects net::tests::a_name_giving_a_refused net::tests::a_lookup_that_never_ends net::tests::nine_lookups net::tests::a_poisoned_slot net::tests::a_connect_still_pending resolve::tests::the_interval_doubles resolve::tests::a_target_is_numeric resolve::tests::no_resolve_function_can_panic`; fails: `resolve::tests::the_interval_doubles_to_16_ms_and_a_wake_never_passes_the_deadline` (30 s).
  - **M37**, a bracketed host taken as a name (`crates/nova-runtime/src/resolve.rs`: `    if host.starts_with('[') {\n        return Err(invalid("invalid socket address"));\n    }\n` → nothing); runs `lib` with `net::tests::a_numeric_address_starts net::tests::localhost_connects net::tests::a_name_giving_a_refused net::tests::a_lookup_that_never_ends net::tests::nine_lookups net::tests::a_poisoned_slot net::tests::a_connect_still_pending resolve::tests::the_interval_doubles resolve::tests::a_target_is_numeric resolve::tests::no_resolve_function_can_panic`; fails: `resolve::tests::a_target_is_numeric_a_name_or_invalid` (30 s).
  - **M38**, a failed lookup's message made with format! (`crates/nova-runtime/src/resolve.rs`: the 6 lines from `    let mut message = String::with_capacity(host.len() + why.len() + 18);` to `    io::Error::new(io::ErrorKind::NotFound, message)` → `    io::Error::new(io::ErrorKind::NotFound, format!("cannot look up {host}: {why}"))\n`); runs `lib` with `net::tests::a_numeric_address_starts net::tests::localhost_connects net::tests::a_name_giving_a_refused net::tests::a_lookup_that_never_ends net::tests::nine_lookups net::tests::a_poisoned_slot net::tests::a_connect_still_pending resolve::tests::the_interval_doubles resolve::tests::a_target_is_numeric resolve::tests::no_resolve_function_can_panic`; fails: `resolve::tests::no_resolve_function_can_panic` (30 s).
  - **M39**, N's STD_ONLY without NetConnectTimeout, listed in GLOBAL instead (`selfhost/src/builtins.nova`: `pub const GLOBAL: [String] = ["Println", "Print", "EPrint", "EPrintln", "Panic"]` → `pub const GLOBAL: [String] = ["Println", "Print", "EPrint", "EPrintln", "Panic", "NetConnectTimeout"]`; and `selfhost/src/builtins.nova`: `    "NetConnectTimeout",\n    "HttpParseResponse",\n]` → `    "HttpParseResponse",\n]`); runs `sh` with `the_resolution_dumps_agree_on_std_the_corpus_and_the_cases the_hir_dumps_agree_on_std_the_corpus_and_the_cases the_mir_dumps_agree_on_the_corpus_and_the_cases`; fails: `the_hir_dumps_agree_on_std_the_corpus_and_the_cases`, `the_mir_dumps_agree_on_the_corpus_and_the_cases`, `the_resolution_dumps_agree_on_std_the_corpus_and_the_cases` (157 s).
  - **M40**, N's BUILTIN_VARIANTS without HttpParseResponse (`selfhost/src/builtins.nova`: `    "HttpParseRequest",\n    "HttpParseResponse",\n` → `    "HttpParseRequest",\n`); runs `sh` with `the_resolution_dumps_agree_on_std_the_corpus_and_the_cases the_hir_dumps_agree_on_std_the_corpus_and_the_cases the_mir_dumps_agree_on_the_corpus_and_the_cases`; fails: `the_hir_dumps_agree_on_std_the_corpus_and_the_cases`, `the_mir_dumps_agree_on_the_corpus_and_the_cases`, `the_resolution_dumps_agree_on_std_the_corpus_and_the_cases` (131 s).
  - **M41**, N's BUILTIN_NAMES without net_connect_timeout (`selfhost/src/builtins.nova`: `    "net_accept",\n    "net_connect_timeout",\n` → `    "net_accept",\n`); runs `sh` with `the_resolution_dumps_agree_on_std_the_corpus_and_the_cases the_hir_dumps_agree_on_std_the_corpus_and_the_cases the_mir_dumps_agree_on_the_corpus_and_the_cases`; fails: `the_hir_dumps_agree_on_std_the_corpus_and_the_cases`, `the_mir_dumps_agree_on_the_corpus_and_the_cases`, `the_resolution_dumps_agree_on_std_the_corpus_and_the_cases` (131 s).
  - **M42**, N's BUILTIN_LOWERING without HttpParseResponse (`selfhost/src/lower_call.nova`: `    "HttpParseRequest",\n    "HttpParseResponse",\n` → `    "HttpParseRequest",\n`); runs `sh` with `the_resolution_dumps_agree_on_std_the_corpus_and_the_cases the_hir_dumps_agree_on_std_the_corpus_and_the_cases the_mir_dumps_agree_on_the_corpus_and_the_cases`; fails: `the_mir_dumps_agree_on_the_corpus_and_the_cases` (136 s).
  - **M43**, N's RT_FUNC_VARIANTS without NetConnectTimeout (`selfhost/src/mir.nova`: `    "NetAccept",\n    "NetConnectTimeout",\n` → `    "NetAccept",\n`); runs `sh` with `the_resolution_dumps_agree_on_std_the_corpus_and_the_cases the_hir_dumps_agree_on_std_the_corpus_and_the_cases the_mir_dumps_agree_on_the_corpus_and_the_cases`; fails: `the_mir_dumps_agree_on_the_corpus_and_the_cases` (129 s).

- [ ] **Step 6: The tree, counted.** Each a command of its own:

  ```sh
  git diff --stat 0e2fbc7a HEAD -- . ':(exclude)docs/superpowers' | tail -n 1
  git diff --check 0e2fbc7a HEAD -- . ':(exclude)docs/superpowers'; echo "check $?"
  git diff --stat bd7255e8 HEAD -- . ':(exclude)docs/superpowers' | tail -n 1
  ```

  Expected: `64 files changed, 7052 insertions(+), 573 deletions(-)`, the
  split's last commit's (`docs/superpowers` is left out: the spec's
  amendment and this plan, whose patch blocks hold the one-space context
  lines `--check` would report); `check 0`; and the dated lines alone
  (Task 8, Step 5).
- [ ] **Step 7: The review.** One fresh read-only reviewer (a subagent with
  no part in the work) reads the branch's diff from `0e2fbc7a`, the spec
  with its amendment, and this plan, for correctness against the spec,
  the Review Focus first: `serve`, `answered` and `dispatch` against §3.1
  and H9; the client's exchange, framing and limits against §3.2 to
  §3.3.4 and RFC 9112 §6.3; redirects against §3.3.5 and RFC 3986 §5.2;
  the deadline and `send`'s own task against §3.3.6; `resolve.rs` and the
  connect's states against §3.4, its soundness against §3.4.5, the cap's
  reading (amendment item 11); `http_parse_response` against §3.3.3 and
  ADR 0019; the two builtins in S0's places and N's tables; the errors
  against §3.5; the docs against §3.6, the five claims held in part
  (Review Focus 8); ADR 0067, the CHANGELOG and the notes against §8 and
  rulings (a) to (c) (`main`'s commits alone, citations that resolve,
  each date the commit's, the plan's path, no CI run named). It writes
  its findings to `$P/exec65/review.md`, each with its place and its
  severity, and changes nothing. If that write is refused, as 6.4's
  review's and every fact-check's report was, the reviewer puts its full
  report in its final message instead; the main session does not save a
  refused report, and restates the findings in the brief for Step 8's
  fixes.
- [ ] **Step 8: The review's fixes.** Each finding is fixed in the smallest
  way or answered in the ledger; every fix is test first where a test can
  show it; then what the fix touches runs again (below), and, after the
  commit, the mutants it touches. The records come before this step
  (decision 42), so a fix that changes what a record says, or moves a
  line ADR 0067 cites, brings the record (and `cites67.py`'s rows) up to
  date in the same commit; the fix commit leaves each record's day as
  Tasks 7 and 8 wrote it. **A fix that adds a dated line** to a record or
  to `20-STDLIB.md` adds a `HISTORY` row to `$P/exec65/redate.sh` for it,
  finding that date by its own words as the other rows do, and records
  the row in the ledger; then `redate.sh --check` on a wrong day
  (`2026-01-01`) must still print `redate: FAILED`, and on the record's
  own day `redate: ok` (the checks below). First the commit's message,
  which the checks read:

```sh
cat > "$P/exec65/msg-65-fix.txt" <<'EOF'
6.5a: the review's fixes

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  Then, if the fix changed a file a build reads (code, a test, a case, a
  golden, a snapshot or std; decision 31), the build, `S` in three runs
  (prefix `s9`, with `export RUST_BACKTRACE=1`, as in Step 2) and `SH >
  "$P/exec65/sh-9.txt" 2>&1` with its build, so that Step 9 reads the last
  runs; Task 1, Step 5's checks; and the 1.100 clippy as in Step 3 (if the
  disk allows). Expected: as in Steps 2 and 3, the counts up by any test
  the fix adds, each clean. Then, before the commit, each line a command
  of its own (the first two read a day from a file and use it in the same
  line):

  ```sh
  D=$(sed -n 's/^Accepted (\([0-9-]*\))\. Branch .*/\1/p' docs/adr/0067-the-http-client-and-handlers-that-await.md); echo "$D"; bash "$P/exec65/redate.sh" --check records "$D" | tail -n 1
  D7=$(sed -n 's/^\*\*Amended \([0-9-]*\) (branch `claude\/loving-archimedes-frtf5q-65a`, ADR$/\1/p' nova-spec/60-EXAMPLES.md); echo "$D7"; bash "$P/exec65/redate.sh" --check docs "$D7" | tail -n 1
  bash "$P/exec65/redate.sh" --check records 2026-01-01 | tail -n 1
  bash "$P/exec65/redate.sh" --check docs 2026-01-01 | tail -n 1
  python3 -I "$P/exec65/cites67.py" | tail -n 1
  BASE67=<Task 7's commit> python3 -I "$P/exec65/recchk67.py" "$P/exec65/msg-65-fix.txt" | tail -n 2
  python3 -I "$P/exec65/claims67.py" | tail -n 1
  ```

  Expected: Task 8's day and `redate: ok`; Task 7's day and `redate: ok`;
  `redate: FAILED` twice (a wrong day, for the records and for the docs);
  `cites: ok N` (4 if no citation was added); `recchk: ok`, or, if the
  fix changed files outside the nine records, `FAIL files: not records:
  [...]` naming exactly those files, any other `FAIL` line being on one
  of them (code or a document the records' rule does not bind), each
  judged in the ledger, none on a record or the message; and `claims:
  amendment ... lines; ok`. Then one commit, `6.5a: the review's fixes`:
  `git add -A`, `git status --short`, `git commit -F
  "$P/exec65/msg-65-fix.txt"`. No finding, no commit.

  Then the mutants the fix touches, on the committed tree:
  `mutants65.py` is brought up to date first for any mutant whose old
  text the fix changed (`mutrun65.py --check` names each one whose old
  text is not there exactly once), each change in the ledger; then
  `timeout 590 python3 -I "$P/exec65/mutrun65.py" <the mutants the fix
  touches>`, in groups as in Step 5. Expected: each as in Step 5; nothing
  to commit. The results go in the ledger and in `mut/results.txt`, whose
  last line for each mutant Step 9 counts.
- [ ] **Step 9: The pull request, on the user's word.** Write the body:

```sh
cat > "$P/exec65/pr65-body.md" <<'EOF'
## Summary

Phase 6.5a, the HTTP client over plain HTTP and handlers that await (spec `docs/superpowers/specs/2026-12-08-phase-6-5a-the-http-client-and-handlers-that-await-design.md` with its dated amendment of @AMENDED@; plan `docs/superpowers/plans/2026-12-09-phase-6-5a-the-http-client-and-handlers-that-await.md`; ADR 0067). A handler is now `fn(Request) -> Future<Response>`, which the server awaits under the request's one deadline; `std/http` gains a client, `get`, `post` and `ClientRequest`, over plain HTTP, that returns the server's own `Response`; a host name is looked up on a thread of the runtime's and every address tried, for the client and for `std/net`'s `connect`. HTTPS is 6.5b's.

## Changes

- `std/http/lib.nova`: handlers are `async fn`s, or closures calling one; `dispatch` is `async`; the request's 10-second deadline covers the handler's awaiting and the write, and a handler past it is never resumed. Every handler in std, example 03, the blog and the server goldens moved; a handler written the old way is E0010.
- The client: `get`, `post`, `ClientRequest` (`header`, `body`, `timeout_ms`, `max_body_bytes`, `max_redirects`, `send`) and `Response::json_body`; redirects; one deadline of 30 s by default; a head of 64 KiB and 100 headers and a body of 10 MiB by default; `HttpErrorKind` gains `InvalidUrl`, `Resolve`, `Connect`, `Timeout`, `Tls`, `TooManyRedirects` and `BadResponse`; an `https` URL is refused with `Tls` until 6.5b.
- The runtime: `resolve.rs` (new), a lookup thread that touches no Nova object, at most eight at once, polled by deadline; `net_connect_timeout`, a connect with a deadline that tries every address, in S0's and N's tables; `std/net`'s `connect` on the same states, a failed lookup now `NotFound`; `http_parse_response`, the response head over `httparse`, in S0's and N's tables.
- Tests: six goldens under `run`, `build` and (but for one) GC stress; `http_handler_deadline`, `http_abandoned_send` and `a_synchronous_handler_is_e0010`; seventeen runtime unit tests; the differential's new cases; the stability snapshot `std_http`.
- `nova-spec/20-STDLIB.md` §6's dated amendment and §1's note; `nova-spec/60-EXAMPLES.md`'s note; ADR 0067; `CHANGELOG.md`'s `[Unreleased]`; dated notes in the Phase 6 plan, the master spec and ADRs 0009, 0013, 0019, 0046 and 0047.

## Testing

- [x] `cargo test --workspace` passes: `@SUITE@` (passed, failed, ignored) here, with `RUST_BACKTRACE=1`, the one failure an IPv6 test this machine cannot run. Expected on CI: `2949 0 9`, `2946 0 9` and `2923 0 9` on Linux, macOS and Windows.
- [x] `cargo test --workspace --test selfhost` passes: 73 passed, 3 ignored, in @SH@ s here.
- [x] `cargo fmt --all -- --check` passes.
- [x] `cargo clippy --all-targets --all-features -- -D warnings` passes, @CLIPPY@.
- [x] `cargo clippy --all-features --test selfhost -- -D warnings` passes.
- [x] New tests added for new functionality: 26 in the workspace, the differential's new cases and six goldens; @MUTANTS@ mutants, @CAUGHT@ caught, each by exactly its expected tests (the plan's decision 38).
- [x] CHANGELOG.md updated.
- Rust 1.78: `cargo check --locked --workspace` is clean; no `Cargo.toml` or `Cargo.lock` line changes, and no crate is added. With `clang-18`: `--release`'s golden suite, the bootstrap (S1 == S2 == S3) and S1's golden suite pass. The Playground job's Clippy for wasm32 is clean on the local stable.

## Stability

- [ ] Changes nothing the stability promise covers
- [x] Changes std's public API or a command's `--help`: the snapshots are updated, and the diff is meant
- [ ] Needs an RFC (docs/rfcs/README.md): RFC ____
- [ ] Breaks the promise, or is an exception: recorded in CHANGELOG.md and an ADR

`std_http`'s snapshot changes: the six handler types and `pub async fn dispatch`, `ClientRequest`, `get`, `post`, `json_body` and the seven kinds; the other 21 std snapshots and the help snapshots do not change. The handler type's change breaks every `fn(Request) -> Response` handler, which `docs/stability.md`'s "Before 1.0.0" allows, the approved spec and ADR 0067 standing in for the RFC; `CHANGELOG.md`'s `### Changed` gives the migration. The promise takes effect at `1.0.0`.

## Phase Gate Criteria

Phase 6.5a's gate (spec §12). Run here, on Linux: the tests pass with no internet; a handler that awaits the client serves a request (`http_handler_awaits`); the golden suite, the WASM suite, the blog in Chromium and the playground still pass; `20-STDLIB.md` §6 is up to date and ADR 0067 is written; no new crate and no `Cargo.lock` change; every handler on `fn(Request) -> Future<Response>` and the old form refused; the lookup thread, every address, `std/net`'s `connect` on it; the API as the snapshot holds it; the seven kinds; the defaults held by the goldens; `http_handler_deadline`; `http_parse_response` in both compilers; the check cost measured and recorded; the blog's saves unchanged; fmt, Clippy, Rust 1.78's check, the differential and the bootstrap. For this pull request's CI to show, not yet run: the suite and the differential on macOS and Windows, the lookup thread there, the Selfhost job's times against its lines (the user's H15), the Browser job's SSR test under its pinned Playwright, the blog's release build with `wasm-opt` and the Lighthouse gate, the MSRV job, the package gate and the Playground job's optimised size.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  Then its figures, from this branch's last runs (Steps 2, 3 and 5, or
  Step 8's if it ran them again), all in one tool call, since the
  variables live in its shell alone (a variable set in one call is empty
  in the next, and the placeholders would be filled with nothing):

  ```sh
  suite=$(cat "$P/exec65/s9-a.txt" "$P/exec65/s9-b.txt" "$P/exec65/s9-c.txt" | grep '^test result' | awk '{p += $4; f += $6; i += $8} END {print p, f, i}')
  sh=$(grep -ho 'finished in [0-9.]*s' "$P/exec65/sh-9.txt" | sed 's/finished in //; s/s$//')
  amended=$(sed -n 's/^## Amendment (\([0-9-]*\))$/\1/p' docs/superpowers/specs/2026-12-08-phase-6-5a-the-http-client-and-handlers-that-await-design.md)
  clippy="on the local stable"; tail -n 1 "$P/exec65/clippy-1100-a.txt" 2>/dev/null | grep -q Finished && tail -n 1 "$P/exec65/clippy-1100-b.txt" 2>/dev/null | grep -q Finished && clippy="$clippy and on Rust 1.100"
  last() { awk '{last[$1] = $0} END {for (k in last) print last[k]}' "$P/exec65/mut/results.txt" | grep -c -- "$1"; }
  caught=$(last 'caught, as expected'); total=$(awk '{print $1}' "$P/exec65/mut/results.txt" | sort -u | wc -l)
  echo "suite '$suite'; selfhost '$sh'; amended '$amended'; clippy '$clippy'; mutants $total, caught $caught"
  sed -i "s/@SUITE@/$suite/; s/@SH@/$sh/; s/@AMENDED@/$amended/; s/@CLIPPY@/$clippy/; s/@MUTANTS@/$total/; s/@CAUGHT@/$caught/" "$P/exec65/pr65-body.md"
  grep -c '@[A-Z_]*@' "$P/exec65/pr65-body.md"
  grep -cE '`[0-9]+ [0-9]+ [0-9]+` \(passed|3 ignored, in [0-9.]+ s here|amendment of 20[0-9]{2}-[0-9]{2}-[0-9]{2};|; [1-9][0-9]* mutants, [1-9][0-9]* caught' "$P/exec65/pr65-body.md"
  ```

  Expected: `suite '2948 1 9'; selfhost '244.63'; amended '<the plan's
  commit's day>'; clippy 'on the local stable and on Rust 1.100'; mutants
  43, caught 43`, or this run's own figures, none empty; then `0` (no
  placeholder left) and `4` (the four lines hold values where the
  placeholders were; an empty variable fails this count). Any other count:
  the body is written again from its here-document and this block run
  again, in one tool call. If Step 8 added tests, the "Expected on CI"
  counts and the new tests' line are brought up to date first, and
  recorded in the ledger. If Step 4's browser tests did not run here, the
  body names them among what CI is to show, not what ran here, each a
  command of its own:

  ```sh
  sed -i "s/ the blog in Chromium and the playground still pass;/ the playground's Node test still passes;/; s/ and the Playground job's optimised size\./, the Playground job's optimised size and its Chromium step, and the blog in Chromium./" "$P/exec65/pr65-body.md"
  grep -c "playground's Node test still passes;\|the blog in Chromium\.$" "$P/exec65/pr65-body.md"
  ```

  Expected: nothing, then `1` (both on the one line). Check it: no
  local path (`grep -c '/tmp\|/home\|exec65' "$P/exec65/pr65-body.md"`
  prints 0), no person, no model identifier, the last three lines as
  written.

  Then the main session asks the user for the push and the pull request,
  with the branch's head and the figures. **Stop here until the user
  answers.** On their word, each a command of its own:

  ```sh
  git push -u origin claude/loving-archimedes-frtf5q-65a
  gh api -X POST 'repos/{owner}/{repo}/pulls' -f title='Phase 6.5a: the HTTP client over plain HTTP, and handlers that await' -f head=claude/loving-archimedes-frtf5q-65a -f base=main -F body=@"$P/exec65/pr65-body.md" --jq '.number, .html_url, .head.sha, .draft'
  gh api 'repos/{owner}/{repo}/pulls/<n>' --jq .body > "$P/exec65/pr65-body-back.md"; diff "$P/exec65/pr65-body.md" "$P/exec65/pr65-body-back.md" > "$P/exec65/pr65-body-diff.txt"; echo "diff $?"; tail -n 3 "$P/exec65/pr65-body-back.md"
  gh api 'repos/{owner}/{repo}' --jq '.owner.login, .name'
  ```

  The push is retried with backoff on a network error (2, 4, 8, 16 s,
  four times). Expected: the pull request's number and address, the
  head's 40 hex digits (`git rev-parse HEAD`'s) and `false` (not a
  draft); `diff 0` and the body's last three lines as written. If the
  server changed the body's end (decision 37): `gh api -X PATCH
  'repos/{owner}/{repo}/pulls/<n>' -F body=@"$P/exec65/pr65-body.md" --jq
  .number` once, the read-back and `diff` again, and the main session
  tells the user what the body ends with, whatever it is; no more sends.
  Then `subscribe_pr_activity` with the owner and the repository the last
  command printed, and the number. A 403 from the proxy on any of these
  is a denial: the main session tells the user and stops.
- [ ] **Step 10: CI on the pull request.** When the run finishes (the
  subscription wakes the session), the main session finds CI's run for
  the head, and its jobs (Conventions); the helper (Conventions), given
  the run's id and its jobs' ids, writes `$P/exec65/ci-<run>.txt`.
  Expected (decision 36):
  - **CI: 20 jobs, all green.** Test: `2949/0/9`, `2946/0/9` and
    `2923/0/9` on Linux, macOS and Windows (#158's `2923/0/9`,
    `2920/0/9` and `2897/0/9`, each with the 26 new tests), 117 `test
    result:` lines each; the advisory `--ignored` step runs 9 tests on
    Linux and Windows (macOS's three GC tests may fail there, as on #158:
    advisory). Selfhost: 73, 71 and 67 passed, 3 ignored, the bootstrap
    S1 == S2 == S3 with N's `.ll` 13,035,726 bytes from each (S1's size,
    with the release runtime, recorded).
  - **The Selfhost job's times** (ruling (e), H11, H15; decision 21):
    against the lines of 80, 100 and 110 s, the replay's ratio, ×1.120,
    gives about 86, 109 and 108 s from #158's times (83, 104 and 104 s by
    its lowest pair, ×1.075; about 83, 38 and 97 s from `main`'s run after
    #158): **Linux's and macOS's lines are expected to be crossed.** The
    lines are this plan's budgets, which CI does not enforce (the job
    stays green past one). A time past its line is not a failure the
    executor fixes: the main session puts it to the user with the pull
    request's three times, `main`'s last, the replay's ratio and part
    4a's, and the merge question, **6.2's choice first** (accept the time,
    record it in the ledger, and look again at `main`'s next run), then
    the alternatives (reduce the time first, or raise the lines in a
    record, each a change the user words); nothing in CI changes without
    the user's word, and the merge waits for it (Step 11).
  - **Playground:** about 2,364,500 bytes raw, 2,178,900 optimised (an
    estimate: binaryen is not here) and 727,100 gzipped (decision 36),
    under the
    5,000,000-byte limit; under Node, `depth: 42 kinds, 15 ran right at
    128, all P0002 at 129`; in Chromium, hello world's first compile under
    2,000 ms, which the test checks, and the compiler's ready time, which
    has no limit, recorded; `84 cases, no throw`; 102 Runs.
  - **Browser:** each step green, `ssr.mjs` and `blog.mjs` among them,
    the release builds with `wasm-opt`, and the Lighthouse gate, a median
    Performance score of at least 95 over three runs on each page, the
    blog's on its async handlers among them: the first runs of 6.5a's
    handlers under the pinned Playwright 1.56.1 and Lighthouse (decisions
    36 and 41).
  - **MSRV (1.78):** the workspace's check and `nova-playground`'s wasm32
    check, each with no warning; the `rust-cache` post step's error under
    cargo 1.78 recorded, not a failure, if it appears (it did on #158's
    run and `main`'s after it).
  - **No Release run:** `gh api 'repos/{owner}/{repo}/actions/runs?head_sha=<the head>'`
    lists CI's run alone (decision 36).
  - **The first run of 6.5a on macOS and Windows** (Review Focus 6): the
    lookup thread there, `localhost`'s order of addresses, the connect
    seam's `#[cfg(windows)]` half, the goldens' and the deadline tests'
    times on slower runners. A failure on either system, or any other
    difference from these figures (but a Selfhost time, above): the helper
    copies the failing test's output into the summary; the main session
    reports it to the user, and a fix waits for their word: a forward
    commit, test first, as in Step 8, the records brought up to date in
    the same commit. Its message first, then its subject set to what it
    fixes in place of the angle brackets' words, each a command of its
    own:

```sh
cat > "$P/exec65/msg-65-ci.txt" <<'EOF'
6.5a: <what this pull request's CI showed, fixed>

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

    `sed -i '1s/<.*>/WORDS/' "$P/exec65/msg-65-ci.txt"` with the subject's
    words, which hold no `/`, `&` or backslash (`sed` would read each as
    its own), then `head -n 1 "$P/exec65/msg-65-ci.txt" | grep -c '[<>]'`,
    which prints `0` (it catches the rest: a `/` stops the `sed` and an
    `&` puts the angle brackets back, either way `1`), and `head -n 1
    "$P/exec65/msg-65-ci.txt"`, the subject as meant. Then, before the
    commit, what runs again, each with this step's labels: always
    `cargo fmt --all -- --check` and both clippy commands (Task 1, Step
    5); for a change to a crate's code, a test or std, the build and the
    whole `S` in three runs (prefix `s9`, `RUST_BACKTRACE=1`); `SH` with
    its build if it touches `selfhost/`, std or the differential
    (`selfhost.rs` and its cases); `nova fmt --check std examples
    selfhost` if it touches a `.nova` file; Step 8's record checks if it
    touches a record (`BASE67` Task 7's commit, as in Step 8, so that the
    nine records differ, as `recchk67.py` asks), with a `HISTORY` row in
    `redate.sh` and a wrong day still failing, as in Step 8, if it adds a
    dated line to a record or to `20-STDLIB.md`; and the mutants whose
    files it changes, after the commit, as in Step 8. Then `git add -A`,
    `git status --short`, `git commit -F "$P/exec65/msg-65-ci.txt"`, the
    push on the user's word, and this step again.

  The figures go in the ledger.
- [ ] **Step 11: The merge, on the user's word.**
  - The main session asks the user to merge, with CI's figures and
    anything past a line (a Selfhost time over its line asked as Step 10
    says, 6.2's choice first). **Stop here until the user answers.**
  - **Has `main` moved?** `git fetch origin main` (retried with backoff),
    then `git rev-parse origin/main`, which must print
    `a60cfacb62ff72703435e73e284d8fe0704f5fc2`, the spec commit's parent.
    If it prints another, `main` moved: stop, and the main session asks
    the user, with `git log --oneline a60cfacb..origin/main`; nothing is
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
    a60cfacb..origin/main` lists the pull request's commits (the spec's
    approval, this plan's, Tasks 1 to 8's, and the review's and CI's
    fixes if any), each with a new hash; `main`'s hashes go in the ledger.
  - **If a fetch is refused** (by a permission or safety rule, or a
    network error after the retries), read only: `gh api
    'repos/{owner}/{repo}/commits/main' --jq '.sha, .commit.tree.sha'`
    gives `main`'s head and its tree, which stand for `origin/main` in the
    checks above (before the merge, its head against `a60cfacb`; after
    it, its tree against `git rev-parse 'HEAD^{tree}'`). Record the
    refusal and the comparison in the ledger.

## After the merge

### Task 10: `main`'s CI, the checks on `main`, and 6.5a's gate

- [ ] **Step 1: `main`'s CI.** Arm a check-in (`send_later`, about 14
  minutes, the time `main`'s run after #158 took; Conventions); when it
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
  10's (the same counts, the times against their lines). A push to `main`
  runs no Release workflow (it runs on a tag or a pull request), and the
  Benchmarks workflow runs, as after every merge. A Selfhost time over its
  line on `main`'s run goes to the user as decision 21 says (the lines are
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
  S --test run_tests --test wasm_tests -- http_client http_handler http_abandoned a_synchronous_handler left_out > "$P/exec65/main-gate.txt" 2>&1; echo "exit $?"; grep '^test result' "$P/exec65/main-gate.txt" | awk '{p += $4; f += $6; i += $8; n += 1} END {print p, f, i, n}'
  cleantmp; NOVA_REQUIRE_CLANG=1 NOVA_CLANG=clang-18 S --test run_tests -- release_golden_suite > "$P/exec65/main-clang.txt" 2>&1; echo "exit $?"; grep '^test result' "$P/exec65/main-clang.txt"
  python3 -I "$P/exec65/cites67.py" | tail -n 1
  python3 -I "$P/exec65/claims67.py" | tail -n 1
  git status --short
  ```

  and the first two lines of Task 9, Step 8's checks (two `redate.sh
  --check` runs). Expected: each `Finished`; `exit 0` and `11 0 0 2` (the
  six goldens' tests, `http_handler_deadline`, `http_abandoned_send`,
  `a_synchronous_handler_is_e0010` and `wasm_tests.rs`' two `LEFT_OUT`
  tests; 43 s in the replay); `exit 0` and `1 passed`; `cites: ok 4` (or
  Task 9, Step 8's count); `claims: amendment 247 lines; ok`; nothing from
  `git status --short`; and `redate: ok` each. Then back to the branch,
  and `cleantmp`.
- [ ] **Step 3: The gate** (spec §12), for the user, item by item, from the
  ledger: merged by rebase on their word, CI green on the pull request and
  on `main`'s merged commit; the plan's gate as it applies to 6.5a (the
  tests on three systems with no internet; `http_handler_awaits`, a
  handler that awaits the client serving a request; the golden suite, the
  WASM suite and the Browser job, the blog and SSR on async handlers;
  `20-STDLIB.md` §6 up to date and ADR 0067); what H1 to H15 add (no new
  crate and no `Cargo.lock` change, no Release run; every site on
  `fn(Request) -> Future<Response>` and the old form E0010; the lookup
  thread, every address, `std/net`'s `connect` on it; the API as the
  snapshot holds it; the seven kinds, `Timeout` among them; H8's defaults
  held by the goldens, the two left to a later test as amendment item 38
  says; `http_handler_deadline`; `http_parse_response` in both compilers;
  the check cost measured and recorded, the Selfhost job within its lines
  or as the user ruled under H15; the blog's saves unchanged; `std/net`'s
  failed lookup `NotFound` and `user-agent: nova`); fmt, Clippy, MSRV 1.78
  and the package gate; the differential on three systems and the
  bootstrap; ADR 0067 and §8's notes merged. Then 6.5b waits for the
  user's word.
