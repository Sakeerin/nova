# Phase 6.5b, HTTPS for the HTTP client, with rustls, Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use
superpowers:subagent-driven-development (recommended) or
superpowers:executing-plans to implement this plan task-by-task. Steps use
checkbox (`- [ ]`) syntax for tracking.

**Goal:** the second half of the Phase 6 plan's 6.5
(`docs/phase-6-plan.md:638-663`), "HTTPS through `rustls` on `ring` with
`webpki-roots`, on the user's word, over the runtime's poller" (`:645-646`),
as the spec has it and the user split it (H1): `std/http`'s `get`, `post`
and `ClientRequest`'s `send` take an `https` URL, the TLS handshake running
after the connect under what is left of the request's one deadline (H9),
TLS 1.3 and 1.2, ALPN `http/1.1`, resumption as `rustls` sets it,
`close_notify` sent on close; the server's certificate checked against
Mozilla's roots from `webpki-roots` 1.0.12, built into the runtime (H17);
`http` to `https` followed and `https` to `http` refused with `Tls`; every
handshake and certificate failure `Tls` (H22). In the runtime, `rustls`
0.23.45 on `ring`, a TLS session kept in the socket table under its
stream's descriptor behind a trait object that the handshake alone makes,
and one new runtime function, `net_tls_handshake(fd, host, ms)`, in S0's
and N's tables (H18). Every native program linked without the code it
never reaches, `-Wl,--gc-sections` on Linux and `-Wl,-dead_strip` on
macOS, in S0's link and N's (H19, H29). Tests with no internet: a test CA
and its leaves under `tests/tls/` with the script that made them, their
roots trusted for loopback peers alone through `NOVA_TEST_TLS_ROOTS`
(H20, H21, H30), the harness's TLS servers, two goldens and two run
tests over them, and the runtime's 23 unit tests. The CDLA-Permissive-2.0
text at the repository's root and in the release archive (H28); dev
builds without the three TLS crates' debug info (H31); the Release
workflow's run on this pull request (H1). `nova-spec/20-STDLIB.md` §6's and
`nova-spec/14-CODEGEN.md` §11's dated amendments; ADR 0068 and the dated
notes. No new public API, error kind, error code, CI job, CI tool or
rustup target in the repository. After the merge, on the user's word:
`main`'s CI, the checks on `main`, and spec §12's gate; then 6.6 waits
for the user's word.

**Architecture** (S0 is the Rust compiler under `crates/`, N the Nova
compiler under `selfhost/`, std `std/`, the runtime
`crates/nova-runtime/`; S0's and N's tables change in one commit):
- **Task 1, the link:** S0's `link_cc` (`crates/nova-driver/src/link.rs`)
  gives `cc` `-Wl,-dead_strip` on macOS and `-Wl,--gc-sections`
  otherwise, after `-lm`, and `link_msvc`'s doc notes `/OPT:REF`; N's
  `compile_and_link` (`selfhost/src/driver.nova`) gives the same flag,
  knowing macOS by `uname -s` (`dead_code_flag`); `gate.sh` prints the
  size of the program it builds; `programs_are_linked_without_dead_code`
  (Unix). No TLS yet: every program shrinks before TLS is in the runtime.
- **Task 2, the runtime:** `rustls` and `webpki-roots` in
  `nova-runtime`'s manifest and the lock, H31's three dev-profile tables
  in the workspace's `Cargo.toml`; `crates/nova-runtime/src/tls.rs` (new:
  the configurations, the steps behind the `TlsSession` trait, the
  handshake's future and its `extern` function, the test roots, 23 unit
  tests); `net.rs`'s `Sock::Tls(Box<dyn TlsSession>)`, `with_tls` and
  `start_tls`, and the dispatch in `try_read`, `try_write` and close;
  `task.rs`'s count of `stage_io_park`'s sites; `NetTlsHandshake` in S0's
  places and N's seven tables, the harvested `_103` and line 104 of the
  reserved-word case, `LL_UNREACHABLE` 7 to 8, N's count 113 to 114;
  `tests/tls/` with `gen.sh` and `.gitattributes`'s `*.pem` line;
  `LICENSE-CDLA-PERMISSIVE-2.0`, `release.yml`'s pack step and
  `install_scripts.rs`'s `pack`.
- **Task 3, the client:** `std/http/lib.nova`'s `hop_to` (the handshake
  after the connect), `exchange` (the refusal gone), `redirect_url` (the
  downgrade refused) and the module's docs; `nova-cli`'s `rustls`
  dev-dependency and its lock line; the harness's four TLS servers and
  `https_golden`; the goldens `http_client_https` and
  `http_client_https_failures`, and four run tests; 6.5a's `https` lines
  out of two goldens; `LL_UNREACHABLE` 8 to 7; `RELEASE_GOLDEN_EXCLUDED`,
  WASM's `LEFT_OUT` and `index_complete`.
- **Task 4, the docs:** `nova-spec/20-STDLIB.md` §6's dated amendment and
  §1's note; `nova-spec/14-CODEGEN.md` §11's dated amendment.
- **Task 5, the records:** ADR 0068 (new), `CHANGELOG.md`'s
  `[Unreleased]`, the Phase 6 plan's note, the master spec's, and dated
  notes in ADRs 0059, 0060, 0062 and 0067.
- **Task 6, the verification, the mutants, the review, the pull request
  and the merge:** the suite as CI's jobs run it, `selfhost.rs`, Clippy,
  Rust 1.78, `clang-18`'s builds and the bootstrap at the last commit; the
  30 mutants; one fresh review and its fixes; the push and the pull
  request on the user's word; CI and the Release workflow on it; the
  merge by rebase on the user's word.
- **After the merge, Task 7:** `main`'s CI, the checks on `main`, and
  spec §12's gate, for the user.

**Tech Stack:**
- Nova for std and the goldens; Rust (MSRV 1.78, edition 2021) for the
  runtime, the tables and the tests; `rustls` 0.23.45 on `ring` 0.17.14,
  with `rustls-pki-types` 1.15.1 and `rustls-webpki` 0.103.15, as
  `Cargo.lock` holds them; `webpki-roots` 1.0.12; `std::cell::OnceCell` and
  `std::panic::catch_unwind` in `tls.rs`.
- Python 3 for this plan's checks; Node 22 for the playground's tests;
  `clang-18` for the `--release` tests and the bootstrap; Playwright's
  Chromium for the playground's and the Browser job's tests. OpenSSL made
  `tests/tls/` once, in the prototype; nothing here runs `gen.sh`.
- **The dependency changes, each the user's, and nothing else** (H3,
  H16, H28, H31): in `crates/nova-runtime/Cargo.toml`, `rustls = {
  version = "=0.23.45", default-features = false, features = ["ring",
  "std", "tls12"] }` and `webpki-roots = "=1.0.12"` (Task 2); in
  `Cargo.lock`, `"rustls"` and `"webpki-roots"` in `nova-runtime`'s list
  and `webpki-roots` from 1.0.9 to 1.0.12 with its checksum, which
  `ureq`'s follows (Task 2), and `"rustls"` in `nova-cli`'s list (Task 3);
  `nova-cli`'s dev-dependency, `rustls` with the same line (Task 3); the
  workspace's `Cargo.toml`, `[profile.dev.package.rustls]`,
  `[profile.dev.package.rustls-webpki]` and
  `[profile.dev.package.webpki-roots]`, each `debug = false` (Task 2);
  `LICENSE-CDLA-PERMISSIVE-2.0`, the `webpki-roots` crate's `LICENSE`
  byte for byte, and `release.yml`'s pack step copying it (Task 2). No
  package is added to the lock, 255 still; no new feature, job, tool or
  rustup target in the repository; no other workflow line.

**Spec:**
`docs/superpowers/specs/2026-12-11-phase-6-5b-https-for-the-http-client-design.md`,
approved by the user on 2026-12-11 with H28 to H30 applied (`50a3f890`),
with its dated amendment, which this plan's commit appends, dated that
commit's day (decision 59).
- Read its header, §1 to §12, and the amendment, before Task 1.
- The user's decisions are decisions 1 to 34 here: H1 to H30, the
  spec's approval (decision 31), and H31 to H33 (decisions 32 to 34); the
  main session's rulings (a) to (o) on the prototype, the split and this
  plan's draft, of 2026-12-12, are decisions 35 to 49.

**Base:** `50a3f890` ("docs: the Phase 6.5b spec is approved"), on `main`
`1a332917` (6.5a, #159, ADR 0067), whose whole suite gives `2948 1 9` here
(117 `test result:` lines, the IPv6 test the only failure) and
`selfhost.rs` 73 apart. The branch is `claude/loving-archimedes-frtf5q-65b`,
at `50a3f890`, then this plan's commit (decision 59).

**Checked on 2026-12-12 and 2026-12-13, before execution:**
- **A prototype built 6.5b whole** on a local branch from `50a3f890`,
  never pushed: part 1 `e8a3bb0b` (the link, before any TLS, with the
  base's figures); part 2 `f98b5e1d` (the runtime: the manifests and the
  lock, `tls.rs`, the dispatch, the builtin in S0 and N, `tests/tls/`, the
  CDLA text and the pack step, the unit tests and their mutants); then the
  main session's decision on part 2's figures, the TLS steps behind a
  trait object, with `install_scripts.rs`'s `pack`, `53f604ec`; part 3
  `9d88f57e` (the client, the harness's servers, the goldens and run
  tests, their mutants); part 4a its measurements, the base beside the
  tip, no commit; on the user's H31 to H33, part 4b `ff8cd349` (H31's
  dev-profile tables), the final tree's runs, the playground and
  `nova-bench-http`; part 4c `0c5607ac` (the docs) and `4ec29cb1` (ADR 0068
  and the notes), the user's pause stopping it before its runs, which the
  main session then made. Then the main session's rulings (a) to (c),
  forward, records alone: `e0e0bed3` (each record's own date the
  placeholder `2026-12-..`, ADR 0068 §14's one sentence that the CI
  figures are the pull request's, and the plan's path in ADR 0068), tree
  `d85d1c49`; then ruling (i), forward, records alone: `1a724285` (ADR
  0068 §10's item 9 and the Phase 6 plan's note give the code's size as
  this plan's Tasks 1 to 3 have it, 3,630 lines added and 173 removed, as
  6.5a's `5273bbd9` fixed its records forward), tree `219eb3c7`; then
  ruling (n), forward, records alone: `81be952f` (ADR 0068 and the Phase
  6 plan's note cite the plan's risk 3 where it lands, below the note,
  `docs/phase-6-plan.md:934-937`, not at `main`'s `:893-896`), the fixed
  tip, tree `b6062ed2`. Rulings (d) to (h) are the split's, and (j) to
  (m) and (o) this plan's (decisions 38 to 42, 44 to 47 and 49).
- **A first cut,** one commit a cut item, a local branch from `50a3f890`:
  `ee5644b0` (spec §7's item 3, the tree `e8a3bb0b`'s), `7b3ea11f` (item
  4: part 2, the trait object, H31's tables and the docs commit's
  doc-comment lines in `net.rs` and `tls.rs`, ruling (d)), `d13af5d3`
  (item 5), `1eaab56b` (item 6) and `3e89a51d` (item 7), the last tree
  `4ec29cb1`'s. Its replay, at each of items 4 and 5, detached: the build
  with no warning; `S` `2972 1 9` and `2976 1 9`, 117 result lines each,
  the IPv6 test the one failure; `SH` 73 passed, 3 ignored, in 194.6 and
  199.9 s; CI's `clang-18` command, 3 passed, S1 == S2 == S3 12,825,376
  bytes each (the debug runtime; 16 more than part 4b's 12,825,360, with
  the docs commit's comment lines in `net.rs` and `tls.rs`), N's
  `.ll` 13,046,383 bytes; the release walk "164 passed, 9 excluded" and
  "164 passed, 11 excluded"; `cargo fmt`, both Clippy commands, CI's
  wasm32 Clippy and `nova fmt --check std examples selfhost` clean; no
  `.snap.new`; the lock `67564fa1...` and `aa688d5a...`. At item 6, the
  test files 1604 0 1 (71 result lines) and the doc tests 2 0 0. Item 3's
  tree is part 1's, which ran `S` `2949 1 9` (117 lines, 379.0 s), `SH` 73
  (178.65 s), the `clang-18` command 3 passed (S1 == S2 == S3 12,005,848,
  N's `.ll` 13,041,229) and the release walk "164 passed, 9 excluded".
- **The split** (decisions 51 to 53): a local branch from `50a3f890`, one
  commit a patch, eight patches: Task 1 `bb8330a7` (tests), `958744a7`
  (code); Task 2 `78a59900`, `c7b0159f`; Task 3 `6a83ade8`, `08ed8d14`,
  made again by ruling (h) from the first split's `31826a6c` and
  `3e7bf221` (Tasks 1, 2, 4 and 5 kept); Task 4 `8c208bf5`; Task 5
  `c69161e0`, made again by ruling (i) (`bfe2332b` to `fabd4617`) and
  by ruling (n) (`fabd4617` to `c69161e0`). Its last tree is
  `81be952f`'s, `b6062ed2`; the code commits' trees are the first cut's
  items 3, 4 and 5 (`43477fee`, `3da6e0a2`, `27ce8a8a`), Task 4's
  `5f229d67` (item 6's with ruling (a)'s two files); every patch applies
  with plain `git apply`, in order, on `50a3f890`, printing nothing. 60
  files, 4,929 lines added and 173 removed; Tasks 1 to 3 add 3,630 and
  remove 173 between `50a3f890` and Task 3's tree, as the records give
  them, and as commits 3,638 and 181 (decision 72). No added line holds
  a CR, a NUL, trailing whitespace, a backslash-u escape or a local path,
  and no patch ends a file with a blank line; the harvested case `_103`
  has no final newline, as `_100` to `_102` and 702 of the 1,661 `.nova`
  cases under `crates/nova-cli/tests/selfhost/cases/` at `50a3f890` have
  none (each file's last byte, read with `git cat-file --batch` over `git
  ls-tree -r`; one empty case aside).
- **The reds and the greens,** at each tests and code commit of the
  split, detached (decision 53):
  - **Task 1's tests** `bb8330a7`: the build and the test build clean;
    `programs_are_linked_without_dead_code` FAILED, "cc's arguments end
    with -Wl,--gc-sections after -lm: [..., "-lpthread", "-ldl", "-lm"]"
    (`run_tests.rs:2058`). **Its code** `958744a7`: the test passes.
  - **Task 2's tests** `78a59900`: the test build fails, `E0599` (no
    `NetTlsHandshake` in `Builtin`, the resolver's tests; the type
    checker's in a `--no-fail-fast` run), `E0061` (`try_write` takes 2
    arguments) and `E0023` (`ReadStep::WouldBlock` has 1 field), the last
    two in `net.rs`'s tests; of the targets that build, `install_scripts`
    2 passed and 7 failed, each "copy a release file: ... NotFound"
    (`install_scripts.rs:165`: no `LICENSE-CDLA-PERMISSIVE-2.0`);
    `every_form_the_emitter_handles_occurs_in_the_compared_ll` FAILED,
    "LL_UNREACHABLE names ["call @nova_rt_net_tls_handshake_future"],
    which is no form"; `the_selfhost_tests_pass` FAILED, N's
    `the_lowerings_runtime_functions_are_named_as_s0_names_them`,
    "assertion failed: 113 runtime functions" (123 passed, 1 failed);
    the resolution, HIR and MIR differentials pass. **Its code**
    `c7b0159f`: `net::tests` and `tls::tests` 66 passed and 1 failed (the
    IPv6 test), `tls::tests` 23 passed; `the_net_builtins_are_std_only`
    and `builtin_signatures_are_what_the_std_call_sites_use` pass;
    `install_scripts` 9 passed; those five of `selfhost.rs` pass.
  - **Task 3's tests** `6a83ade8` (ruling (h)): the test build clean, no
    warning; the four new run tests fail, every line "Tls https is not
    supported yet" (`https_without_the_test_roots_is_unknown_issuer`: left
    `"Tls https is not supported yet\n"`, right `"Tls TLS with
    127.0.0.1:PORT failed: invalid peer certificate: UnknownIssuer\n"`,
    the port a number); `every_form_the_emitter_handles_occurs_in_the_compared_ll`
    FAILED, "no compared .ll holds ["call @nova_rt_net_tls_handshake_future"]"
    (`selfhost.rs:6496`; run at the first split's `31826a6c`, whose test
    files are these); `wasm_tests`'
    `every_runtime_program_is_in_the_gate_or_left_out` and
    `index_complete`'s `every_name_in_the_corpora_is_indexed` pass. **Its
    code** `08ed8d14`: the two goldens' tests, the two run tests,
    `http_client_api_runs` and `http_client_redirects_runs` pass, and so
    do those three; `release_golden_suite` under `clang-18`, "164 passed,
    11 excluded".
  The code commits' trees being the first cut's, whose replay is above,
  the split ran their builds and their tasks' own tests alone.
- **The replay,** each step as this plan then wrote it, before decision
  50's fixes (which a second replay and dry runs tried after, below),
  under the process limit,
  on a local branch from `50a3f890` (decision 50): the plan's commit
  `46213876`, Task 0 and Task 1 to its Step 3 on 2026-12-12, then Task
  1, Step 4 again from its build, and Tasks 2 to 5, on 2026-12-13, the
  five tasks' commits `63fb365c`, `9c0628f2`, `fd6fef02`, `7f934e76` and
  `37b4dc11`, each task's tree its split commit's but for
  `docs/superpowers` and the dated lines. Each tests block failed as its
  Step 2 records: Task 1's
  link test, "cc's arguments end with -Wl,--gc-sections after -lm";
  Task 2's five error lines (`E0599`, the resolver's; `E0061`; `E0023`),
  `install_scripts` 2 passed and 7 failed, `selfhost.rs`' two failures
  and N's 113; Task 3's four run tests, every line "Tls https is not
  supported yet", and "no compared .ll holds" the builtin's call; and
  what passes before its code passed (the three differentials, 6.5a's
  two goldens' run tests, WASM's gate and `index_complete`). Each code
  block passed the whole suite in three runs (`S`: `2949 1 9` at Task 1,
  `2972 1 9` at Task 2, `2976 1 9` at Task 3, `2948 1 9` at the base,
  117 result lines each, the IPv6 test the one failure), `selfhost.rs`
  apart (`SH`: 73 passed, 3 ignored, each time, in 167.79 to 194.95 s,
  and 261.02 s at the base the day before), CI's `clang-18` command (3
  passed; S1 == S2 == S3 12,005,848 bytes at Task 1 and 12,825,376 at
  Tasks 2 and 3, N's `.ll` 13,041,229 and then 13,046,383; "s1 golden:
  164 passed, 9 excluded", 11 at Task 3), the release walk ("164 passed,
  9 excluded", 11 at Task 3), at Task 3 the two goldens with `--release`
  (2 passed, GC stress 3,018 ms the longest), `cargo fmt`, both Clippy
  commands and `nova fmt --check std examples selfhost`; Task 4's
  amendment by `claims68.py`, failing before its block and passing after
  (26 held, 10 in part, 9 by none), and its dates by `redate.sh`; Task
  5's records by their checks (`cites: ok 72`, `recchk: ok`,
  `[Unreleased]`'s notes 177 lines, and 0.5.0's, which the Release
  workflow writes for this pull request, 627 lines and unchanged). The
  replay was stopped once, in Task 1, Step 4's
  third run of `S`, and that step ran again from its build the next day,
  as the Conventions ask. The lowest disk reading was 30,488 MiB, at the
  base right after `S`'s third run; no `dedup.py`. No code or test
  differed from the split's; what the replay found was this plan's text,
  fixed in it (decision 50).
- **At the last commit** (Task 6, Steps 1 to 6, at the replay's
  `37b4dc11`, 2026-12-13): the suite with `RUST_BACKTRACE=1` exported,
  `2976 1 9` (`1370 1 8`, `2 0 0`, `1604 0 1` in 136.8, 1.4 and 244.6 s,
  117 result lines); `selfhost.rs` 73 passed, 3 ignored, in 177.19 s
  (under the env file's `RUST_BACKTRACE=0`, the step then exporting
  nothing: decision 50; Steps 3 and 4 ran again as now written, below);
  `cargo fmt`, both Clippy commands and `nova
  fmt --check std examples selfhost` clean; CI's wasm32 Clippy clean
  (9.37 s); Rust 1.78's `cargo check --locked --workspace --offline`
  under `-D warnings` clean in 37.09 s, the index read offline and no
  `1.78.0` toolchain made, its target 297 MiB, removed; against
  `50a3f890` the manifests and the lock `4 files changed, 48
  insertions(+), 2 deletions(-)`, the lock's seven lines the Tech
  Stack's, and `gate.sh` and `release.yml` the only files under
  `.github`, the build scripts and `tools` that differ; CI's `clang-18`
  command 3 passed in 103.04 s, "s1 golden: 164 passed, 11 excluded",
  S1 == S2 == S3 12,825,376 bytes each (the debug runtime), N's `.ll`
  13,046,383 bytes; the release walk "164 passed, 11 excluded"; the two
  goldens with `--release` 2 passed; `PGW`'s `nova_playground.wasm`
  2,370,437 bytes raw, 733,405 gzipped on the page `build.mjs` makes
  without `wasm-opt` (8 files, 9 examples); the playground's Node test
  (hello 89.8 ms; 42 kinds, 15 ran right at 128, all P0002 at 129) and
  Chromium test (the compiler ready 112 ms after navigation, hello
  world's first compile 111.1 ms, 84 cases, no throw, 102 Runs and 8
  requests, 29 s) pass; `blog.mjs` in Chromium passed (8 s); `ssr.mjs`
  failed, "route.continue: Route is already handled!", under the
  installed Playwright 1.63, as at 6.5a's base (decision 67), its server
  stopped by its path, none left; the 30 mutants (below); against
  `50a3f890`, `60 files changed, 4929 insertions(+), 173 deletions(-)`,
  `git diff --check` clean.
- **Task 6, Steps 3 and 4 again** (a second replay, 2026-12-13, at
  `37b4dc11`, after decision 50's fixes; each command as Steps 3 and 4
  now write it, `RUST_BACKTRACE=1` exported in each tool call):
  `selfhost.rs` 73 passed, 3 ignored, in 190.58 s; `cargo fmt`, both
  Clippy commands, `nova fmt --check std examples selfhost` and the
  wasm32 Clippy clean; Rust 1.78's offline check clean in 26.32 s, no
  `1.78.0` toolchain made; the manifests and the lock as above; the
  `clang-18` command 3 passed in 106.54 s, S1 == S2 == S3 12,825,376
  bytes, N's `.ll` 13,046,383; the release walk, with its disk check,
  "164 passed, 11 excluded" in 30.58 s, and the Conventions' block of it
  once more, the same in 28.43 s; the two goldens with `--release` 2
  passed; `PGW`'s 2,370,437 bytes raw and 733,405 gzipped on the page,
  the Node and Chromium tests passing (hello world's first compile 119.0
  ms in Chromium); `blog.mjs` passing and `ssr.mjs` failing as before.
  The count after the browser tests, as then written, printed `1`: it
  ran before the server it had just stopped had ended, and a moment
  later none was listed; the line now waits for each stopped server to
  end before it counts (decision 50), and so, against a server
  `ssr.mjs` had left, printed `1` before the stop and `0` after, and
  against a live process named `chrome` (a copy of `sleep`, the
  replay's own, stopped by its pid) `1`, then `0`. Not tried against a
  live Chromium. The single disk-check lines decision 50 added to Task
  1, Step 4, Task 2, Step 2 and Task 7, Step 2 were run alone in the env
  file's shell, each logging its label and reading, with no build around
  them. The disk read 32,698 to 32,788 MiB.
- **`selfhost.rs`, base and tip** (H11, H15; ruling (e), decision 39):
  part 4a's four runs each, interleaved (base, tip, base, tip, ...) in
  one session: 228.98, 232.73, 236.54 and 234.20 s at the base, 237.84,
  236.31, 244.67 and 240.93 s at the tip, the medians 233.5 and 239.4 s,
  **+2.5%** (the pairs +1.5% to +3.9%).
- **The check cost** (H11, decision 65), part 4a, the base `1a332917`
  beside the tip of parts 1 to 3 in one session: S0's `nova check` of
  hello world 0.165 and 0.163 s to 0.164 and 0.164 s debug, 0.055 and 0.054
  s to 0.055 and 0.055 s release (two sets of 21 interleaved runs,
  medians); N's 0.908 and 0.929 s to 0.928 and 0.940 s (two sets of 15),
  +2.2% and +1.2%; native std's code 7,235 to 7,249 lines (`std/http`
  1,533 to 1,547); `cargo test --workspace` `2948 1 9` in 475.9 s to `2976
  1 9` in 499.6 s.
- **The playground** (H33, `PGW`, decision 65), part 4b, the base's tree
  beside the tip's, the page `build.mjs` makes without `wasm-opt`:
  `nova_playground.wasm` 2,368,379 bytes raw and 732,855 gzipped at the
  base, 2,370,437 and 733,405 at the tip (+2,058 and +550: `std/http`'s
  text, which the playground parses for E0092's names); hello world's
  first compile, the median of ten fresh processes, 114.1 and 114.05 ms;
  the median of ten medians of five, 70.75 and 71.15 ms.
- **`nova-bench-http`** (H32), part 4b, by `docs/benchmarks/README.md`'s
  procedure, the generator's self-test ceiling 321,315 requests a second:
  the base's server 50,154, 51,261, 49,037 and 50,211 (median 50,182.8),
  the tip's 50,601, 51,461, 50,901 and 51,184 (median 51,042.7), +1.7%,
  errors 0 in every run; the servers 8,300,200 and 6,444,368 bytes.
- **Rust 1.78** (spec §6 item 7): offline, the 1.78 cargo could not read
  the index the newer cargo wrote ("no matching package named
  `smol_str` found", part 2); the main session ran `cargo check --locked
  --workspace` under `RUSTUP_TOOLCHAIN=1.78` and `RUSTFLAGS="-D warnings"`
  online, with its own target directory, at part 3's tip: clean, no
  warning, 28 s, the lock unchanged. That run filled 1.78's cache, and the
  same check with `--offline` ran clean in 19 s at the split's
  `bfe2332b`, its Task 5 commit before rulings (i) and (n), whose code is
  the last tree's (ruling (j), decisions 44 and 58).
- **The mutants** (decision 64): 30, part 1's two reds and 43 runs in
  parts 2 and 3, each caught by the tests it names (part 2's "close that
  waits" once its test was tightened, and N's wrong signature once
  `std/http` calls the builtin, in part 3); all 30 run again by this
  plan's own commands at the last commit, the replay's `37b4dc11`: 30
  caught, each by exactly the tests it should be, the tree clean after
  each, in 23 to 129 s each (1,616 s in all).
- **The rehearsal** (decision 56): this plan's text as it stood on
  2026-12-12, before the replay and decision 50's fixes, with its patches
  inlined (each command and script those runs used stands here as
  written, the plan's copy among them, of the inlined plan, which that
  text did not yet name: decision 59), in a detached worktree on
  `50a3f890`, removed after, with no build, once with every day
  2026-12-12 and once with every day 2026-12-13
  (`$P/plan65b/rehearsal-2026-12-12.log` and `-13.log`), each
  ending `treecheck: ok`: Tasks 1 to 3's trees `958744a7`'s, `c7b0159f`'s
  and `08ed8d14`'s exactly; Task 4's `8c208bf5`'s but for 3 dated lines
  in 2 files and Task 5's `c69161e0`'s but for 10 in 9, each the
  placeholder made that day; `docs/superpowers` the plan and the spec's
  amendment as written. Then, on 2026-12-13, mixed days, the clock set
  for each step (`date -u +%F`'s day and each commit's dates), four runs
  (`$P/plan65b/rehearsal-mixed/rehearsal-run1.log` to `-run4.log`): the
  plan's commit on one day, Tasks 1 to 4 on the next and Task 5 on the
  third; Task 5 dated before midnight and committed after; the plan's
  heading dated before midnight and its commit after; and Task 5 dated
  before midnight and checked after. Every tree check passed, three of
  the runs with commands the rehearsal supplied for the turned day, which
  this plan did not then write, and a check run after midnight, before
  the commit, failed with no step to take (decision 56).
  With the commands written, four more runs on 2026-12-13
  (`$P/plan65b/rehearsal-mixed2/rehearsal-run1.log` to `-run4.log`), every
  command the plan's own but the clock's and the tree checks: the plan's
  commit across midnight; Tasks 4 and 5 each dated before midnight and
  checked after; each checked before midnight and committed after; and
  the plan's, Task 4's and Task 5's commits each just before midnight,
  checked after. Each turn was
  set right by the plan's own commands, or needed none, and each run
  ended `treecheck: ok`, every task's dated lines its own commit's day.
  The replay's days were mixed too: the plan's commit, Task 0 and Task
  1 to its Step 3 on 2026-12-12; the rest of Task 1 and Tasks 2 to 5,
  with their five commits, on 2026-12-13.
- **What the checks left standing,** each recorded or handed on: macOS's
  `-Wl,-dead_strip`, first run by this pull request's CI, N's `uname`
  path there untested (N's builds run on Linux alone), and `select` under
  TLS; Windows' MSVC link, whether `/OPT:REF` leaves `rustls` out of a
  program that never shakes hands (`gate.sh`'s size line), `WSAPoll`
  under TLS and the PEM files' line ends; IPv6, none here (`::1` held as
  a name alone; a runner whose `localhost` gives `::1` first, refused,
  then `127.0.0.1`, untested); the Release workflow, its four targets
  with TLS in the embedded runtime, the Linux `nova` held to glibc 2.35,
  the archive with the CDLA text and the smoke test's size line; the
  Selfhost job's lines (H15); the Browser job's `ssr.mjs` under its pinned
  Playwright 1.56.1, `blog.mjs --release` with `wasm-opt` and its
  Lighthouse gate; the optimised playground's size (no `wasm-opt` here);
  CI's stable Clippy (only 1.97 here); the MSRV job's wasm32 check (the
  local 1.78 has no wasm32 target); the package gate, which needs the
  network; and what no test holds, in decision 66.

## Global Constraints

- **The workspace's minimum Rust stays 1.78,** edition 2021. CI's MSRV job
  runs `cargo check --locked --workspace` under `RUSTUP_TOOLCHAIN=1.78.0`
  with `RUSTFLAGS=-D warnings`, which checks the code but not the tests.
  **Here that toolchain is named `1.78`,** and every command names it so,
  `RUSTUP_TOOLCHAIN=1.78`: the name `1.78.0` makes rustup install a second
  toolchain from the network, as it did once in the prototype (since
  removed, decision 34). The diff adds 2,843 lines of Rust in 14 files,
  2,248 in `src` files (`tls.rs`'s 1,847, its 23 unit tests in its own
  `#[cfg(test)]` module; `net.rs`'s dispatch and its tests' new forms; the
  tables; `link.rs`) and 595 in test files (`run_tests.rs`'s 562 among
  them). A scan of all 2,843 (this plan's, 2026-12-12) for the forms
  stabilised after 1.78 (`Option::is_none_or`, `LazyLock` and `LazyCell`,
  `std::path::absolute`, inline `const` blocks as expressions, `&raw`,
  `unsafe extern` blocks, `Option::take_if`, `split_at_checked`,
  `iter::repeat_n`, `#[expect]`, `core::error`, `fs::exists`, `isqrt`,
  `get_or_insert_default`, `is_sorted`, `trim_ascii`, `Vec::pop_if`,
  `get_disjoint_mut`, let chains, async closures, `as_chunks`,
  `extract_if`, `NonZero<T>`, `unbounded_shl`, `iter::chain`,
  `PanicHookInfo`) found none: its four `const { ... }` forms are
  `thread_local!`'s initialisers (1.59), its `OnceCell` `std::cell`'s
  (1.70), its `let ... else` 1.65's. The newest form is 1.74's
  `io::Error::other`, at `tls.rs:216`, `:503` and `:682`. `rustls`
  0.23.45 and `webpki-roots` 1.0.12 declare Rust 1.71; `zeroize` stays at
  the lock's 1.8.2 (1.9 asks for 1.85), and `.cargo/config.toml`'s
  `incompatible-rust-versions = "fallback"` keeps a stable `cargo update`
  on what 1.78 builds, though no step here runs one. 1.78's check ran
  clean at part 3's tip, online, and at the split, offline (Checked);
  Task 6 runs it offline at the last commit (ruling (j), decision 58).
- **The dependencies are the user's, and the lock moves only as the
  blocks move it** (H3, H16, H28, H31; decision 54). Task 1 changes no
  manifest or lock line: `Cargo.lock`'s sha256 stays
  `523a0c5bcb3c8043350aa12aceac2d31443474245c39fb7648deff461c810e97`,
  `50a3f890`'s (`git show 50a3f890:Cargo.lock | sha256sum`). Task 2's code
  block makes it
  `67564fa1b3b8a781d39224eed76ca219bb918005a480631f2e11fa6186296529`.
  Task 3's tests block makes it
  `aa688d5a602a1804590a8ac52d4ee6f3c834f887ea1fd47aaeff4b7cdad5afd2`, and
  so it stays to the end. Every cargo command passes `--locked`, so none
  can rewrite it; each task checks the sha256 after its blocks, and Task 6
  checks that no manifest, lock or workflow line differs from `50a3f890`
  but the Tech Stack's. If a step seems to need another change of the
  kind, stop that task and ask the user.
- **No `unwrap()` outside test files and `#[cfg(test)]`** in Rust; std's
  module unwraps nothing it does not own. Every public item of `std/http`
  is documented (`std_is_documented`), and no public item changes (the
  stability snapshots stay). **No runtime function the compiled code
  calls can panic or unwind into a poll:** each TLS step, the
  configuration's build and the close run inside `catch_unwind`, a caught
  panic a TLS failure and its entry removed (R13);
  `no_tls_intrinsic_can_panic` refuses `.borrow_mut()`, `.borrow()`,
  `unwrap()`, `.expect(`, `panic!` and `format!` in `tls.rs`'s production
  text and asserts the `extern` function's name is in it, beside
  `no_net_intrinsic_can_panic` and `no_http_intrinsic_can_panic`.
- **Host builds select the whole workspace,** `--workspace`, with `--test
  NAME`, `--lib` or `--exclude CRATE` to narrow it, never `-p` (cargo
  would build and link a copy of every test executable for each `-p`
  selection). The wasm32 commands alone take `-p nova-playground`, as CI's
  Playground job writes them: `PGW` (Conventions) and the job's wasm32
  Clippy (Task 6), each into the wasm32 target's own directory. `cargo
  fmt --all` is written as CI writes it, and the Clippy commands as CI
  writes them with `--workspace` added (decision 58).
- **No new rustup target or toolchain, no npm install, and no network
  but what a step names.** Here: Rust 1.97.0 (stable) with the
  `wasm32-unknown-unknown` target (H33) and 1.78 (`x86_64` alone); Node
  22; `clang-18` 18.1.3; Playwright in `/opt/node-tools` and its Chromium
  (where `PLAYWRIGHT_BROWSERS_PATH` points); no `wasm-opt`. The env file
  exports `CARGO_NET_OFFLINE=true`, so no cargo command reaches the
  network, Task 6's Rust 1.78 check among them, which reads the cache
  the main session's online check filled (ruling (j), decision 58). The
  steps that reach the network are the main session's GitHub steps
  (decision 63). **Tests never touch the internet:** every
  TLS server is the test's own on `127.0.0.1:0`, every certificate one of
  `tests/tls/`'s, read at test time; no host is named but `127.0.0.1` and
  `localhost`; the runtime's unit tests take `::1`, `127.1.2.3`,
  `192.0.2.1`, `2001:db8::1`, `10.0.0.1` and `::ffff:127.0.0.1` as
  addresses alone, with no socket; and without `NOVA_TEST_TLS_ROOTS` the
  test CA is trusted nowhere. No step runs `gen.sh`, `nova login`,
  fetches a package or calls GitHub but the main session's.
- **Temporary names are fixed.** The tests the diff adds use these, each
  under the system's temporary directory (`TMPDIR`, Conventions):
  `nova-linked-without-dead-code` (`programs_are_linked_without_dead_code`,
  removed and made afresh); `nova_<name>_ports.txt` and
  `nova-https-test-<name>` (`https_golden`, `<name>` each golden's, both
  removed after its runs); `nova-https-test-no-roots` and
  `nova-https-test-bad-roots` (the two run tests' programs, and the
  second's `missing.pem` and `empty.pem`); and
  `nova-https-test-garbage.pem`, `nova-https-test-broken.pem` and
  `nova-https-test-missing.pem` (`tls.rs`'s
  `a_test_roots_file_that_cannot_be_used_names_the_variable_and_why`):
  every fixed name the diff's added lines give (a diff of the names
  `temp_dir()` and its `join`s take, `50a3f890` against the last commit).
  `$NOVA_HOME` is the env file's, and each test that needs a fresh one
  makes its own, as before.
- **Never clean the system's own temporary directory's `nova-*`
  entries:** `nova test` keeps built binaries in `nova-test-bin` under
  the temporary directory, and other runs' directories, outside this
  plan's `TMPDIR`, are there; `cleantmp` empties this plan's `TMPDIR`
  alone.
- **insta writes nothing here.** No snapshot changes in 6.5b: the API is
  as it was (spec §3.9 item 3). The env file unsets `CI`, `TF_BUILD` and
  every `INSTA_` variable insta 1.48.0 reads, so no run updates one, and a
  run that may fail a snapshot (the mutants) sets `CI=1`, so insta writes
  no `.snap.new`. `git status --short` lists only the task's files after
  every run.
- **`RUST_BACKTRACE` is `0` in every shell here** (Conventions), and `1`
  for Task 6's runs at the last commit (Steps 2 to 4, and the runs Steps
  8 and 10 make again): CI's workflow sets `RUST_BACKTRACE: 1` for every
  job (`.github/workflows/ci.yml:10`), so the whole suite, `selfhost.rs`,
  the `clang-18` command, the release walk and the goldens with
  `--release` run once with it, as the Test and Selfhost jobs run them
  (decision 50).
- **The process limit.** Every test, mutant and suite runs under the cap
  of the Conventions. The harness's TLS servers start one thread a server
  (four for each golden and run test) and one a connection; the runtime's
  unit tests one `rustls` server thread each, and the test roots' tests a
  thread a file.
- **Work in one tree.** Never build in another worktree, and never run two
  suites, or a suite and `SH`, at once: the tests' fixed directories and
  ports files are shared.
- **Keep `df -m /` at 6,451 MiB or more at every reading.** `S`'s third
  run makes about 2.5 GB of the tests' fixed temporary directories under
  `TMPDIR`, so `cleantmp` (the env file's) removes them before each of
  `S`'s three runs and before `SH`; the disk check (Conventions) runs
  before every build and every run, one reading before a `cargo build`
  and the workspace's test build that follows it at once, and is logged
  again right after every run of `S` and every `SH`. **Before `S`'s third run it must read at
  least 9,000 MiB** (6.5a's decision 34): under 9,050, first `rm -rf
  "${P:?}/exec65b/msrv-target"` if it is there, then `dedup.py` (Task 0,
  Step 1), each between commands, never while one runs, then the check
  again; still under 9,000: stop and ask the main session. **Any reading
  under 6,451 MiB,** before or after anything, is a stop: `cleantmp`, the
  reading in the ledger, and the main session asks the user. Never `cargo
  clean`. This machine read 35,284 MiB on 2026-12-12, the prototype's
  lowest 32,451 (part 4a, with the base's worktree and its target beside
  the tip's), the split's 32,878 and the replay's 30,488 (at the base,
  right after `S`'s third run; 32,971 to 32,977 before each third run),
  so neither stop is expected (decision 60).
- **The plan's removals, each by a literal path or a `"${VAR:?}"` one,**
  never the system temporary directory's `nova-*`: `cleantmp`'s `find
  "${TMPDIR:?}" ...` (the env file); `dedup.py`'s, each executable by its
  literal path (Task 0, Step 1); the mutants' script's emptying of
  `TMPDIR` before each build and run, only when `TMPDIR`'s real path lies
  inside `$P`'s (an empty value, `/`, `/tmp`, `$P` itself or a path
  outside it is refused, nothing is removed and the mutant's log says
  so); and the directories Task 6 makes
  for itself under `$P/exec65b/` (Rust 1.78's target,
  `"${P:?}/exec65b/msrv-target"`, and the playground's page,
  `"${P:?}/exec65b/page"`), each removed by its full path in the step
  that made it. The browser tests build under `TMPDIR` (`$TMPDIR/blog`
  and `$TMPDIR/ssr`), and `cleantmp` removes their builds after them
  (Task 6, Step 4). The one process this plan stops is a server a
  browser test leaves behind, by its full path under `$P/exec65b/`
  (decision 67); any other process the count after the browser tests
  finds is listed, never stopped (Task 6, Step 4). Nothing else is
  removed.
- **Never use the Write or Edit tool for text that holds a backslash-u
  escape,** a backslash and `u` followed by four hex digits or by a code
  in braces: they decode the escape into the character. None of this
  plan's blocks or scripts holds one, and none may come in; copy the
  blocks by `patch_block`, from the committed plan, and never retype a
  block or edit this plan with those tools.
- **No patch adds a CR, a NUL or trailing whitespace,** and none ends a
  file with a blank line, so `git apply` prints nothing (decision 51).
- **Nothing writes into the repository but this plan's commit** (the
  step before Task 0: the plan and the spec's amendment), **the patches,
  `redate.sh` (Tasks 4 and 5), the mutants' script,** whose mutants each
  edit files for the length of a run and restore them with `git checkout
  --`, the tree checked clean before and after each (Task 6, Steps 5 and
  8), **and the fixes of Task 6, Step 8 (the review's) and Step 10 (what
  this pull request's CI calls for, on the user's word),** each committed
  as its step says.
- **The records' rule** (the spec's header): every record names `main`'s
  commits only, by 8 characters; pull request numbers are allowed; no
  `proto/` or `split/` branch, no local or scratch path, no person's name
  or email, no model identifier; no record names a CI run of its own pull
  request (ruling (b), decision 36). The records name `1a332917` and
  `4fe11d55`, and #159; Task 5's checks hold the rule.
- **Push and open the pull request on the user's word only.** Task 6
  stops before any push, and the main session asks the user. **After the
  push, nothing is amended or force-pushed without the user's word.**
- **Merge by rebase, on the user's word only,** pinned to the head (`sha`,
  the full 40 hex digits), after checking that `main` has not moved
  (`1a332917`). Never enable auto-merge. Nothing is published and no tag
  is made: the Release workflow runs on this pull request, as H1 asks,
  and its `Publish the release` job runs on a `v*` tag alone (decision
  62).
- **The main session, not a subagent, does every GitHub action and asks
  the user each question:** how to execute this plan (the step before Task
  0), the push and the pull request, a Selfhost time past its line, and
  the merge (Task 6). It pushes and fetches with git (`git push -u origin
  claude/loving-archimedes-frtf5q-65b`, `git fetch origin main`, each
  retried with backoff on a network error) and does everything else with
  `gh api` REST (decision 63): GraphQL is refused, so `gh pr`, `gh issue`
  and the other porcelain fail, and none is used. A push, fetch or write
  refused by a permission or safety rule, or by the proxy (an HTTP 403 on
  a write), stops that action: the main session tells the user and never
  works around it. A helper agent that reads CI's logs is read-only and
  writes nothing to GitHub.
- **This machine is Linux.** macOS and Windows results come from CI; what
  differs there is reasoned from the code (Review Focus 12).

## Conventions

- **Scratch directory:** `$P` is the session's scratch directory, outside
  the repository, exported by the env file below: the plan's scripts read
  it from the environment.
- **The executor's directory:** `$P/exec65b/`. Every script this plan
  writes, every commit's message, every output and every log goes there:
  the mutants' `mut/`, the temporary files' `tmp/`, the fresh `home/`, the
  disk checks' `logs/df.log`, CI's summaries `ci-<run>.txt` and their logs
  `ci/`. Two things are kept outside it: the ledger, `$P/ledger-65b.md`,
  and the env file, `$P/env65b-exec.sh`. `$P/proto65b/`, `$P/split65b/`,
  `$P/split65b2/` and `$P/plan65b/` hold the prototype's, the splits' and
  the plan's own scripts and evidence, which this plan cites: nothing
  here writes into them.
- **The ledger:** `$P/ledger-65b.md`. Every ruling made while executing
  goes there, with its cost if wrong; so do each task's figures, and each
  of the user's words in the step before Task 0, Task 6 and Task 7, in
  their words.
- **The env file:** `$P/env65b-exec.sh`, sourced at the start of every tool
  call (`source "$P/env65b-exec.sh"`): each tool call is a fresh shell. Its
  text, with `P` the scratch directory's path and the repository's own:

  ```sh
  # Phase 6.5b execution shell setup: the plan's Conventions (root, cgroup v1), with PLAN the committed plan.
  P=<the scratch directory>; export P; cd <the repository>
  CG=/sys/fs/cgroup/pids/nova-limit; mkdir -p "$CG" && echo 600 > "$CG/pids.max" && echo $$ > "$CG/cgroup.procs"
  grep -q nova-limit /proc/self/cgroup || { echo "NOT IN nova-limit: stop"; return 1 2>/dev/null || exit 1; }
  mkdir -p "$P/exec65b/logs" "$P/exec65b/tmp" "$P/exec65b/home"
  export CARGO_INCREMENTAL=0 NO_COLOR=1 RUST_BACKTRACE=0 NOVA_HOME="$P/exec65b/home" CARGO_NET_OFFLINE=true
  export PYTHONUTF8=1 GIT_PAGER=cat TMPDIR="$P/exec65b/tmp"
  unset NOVA_RUNTIME_LIB NOVA_REQUIRE_NODE NOVA_REQUIRE_CLANG NOVA_CLANG NOVA_EMBED_RUNTIME CARGO_PROFILE_DEV_OPT_LEVEL RUSTFLAGS
  unset NOVA_TEST_TLS_ROOTS NOVA_GC_STRESS RUSTUP_TOOLCHAIN
  unset CI TF_BUILD INSTA_UPDATE INSTA_FORCE_UPDATE INSTA_FORCE_UPDATE_SNAPSHOTS INSTA_FORCE_PASS INSTA_REQUIRE_FULL_MATCH INSTA_OUTPUT
  unset INSTA_WORKSPACE_ROOT INSTA_PENDING_DIR INSTA_GLOB_FAIL_FAST INSTA_GLOB_FILTER INSTA_TEST_RUNNER INSTA_TEST_RUNNER_FALLBACK
  unset INSTA_SNAPSHOT_REFERENCES_FILE INSTA_WARNINGS_FILE INSTA_DIFF_TOOL INSTA_CARGO_INSTA INSTA_YAML_BLOCK_STYLE
  export PLAN=docs/superpowers/plans/2026-12-12-phase-6-5b-https-for-the-http-client.md
  SH() { cargo test --locked --workspace --test selfhost -- "$@"; }
  S() { NOVA_REQUIRE_NODE=1 cargo test --locked --workspace --no-fail-fast "$@"; }
  PGW() { cargo build --locked -p nova-playground --profile playground --target wasm32-unknown-unknown "$@"; }
  cleantmp() { find "${TMPDIR:?}" -mindepth 1 -maxdepth 1 -exec rm -rf {} +; }
  dfchk() { { echo "$1"; df -m / | tail -1; } >> "$P/exec65b/logs/df.log"; tail -n 1 "$P/exec65b/logs/df.log"; }
  block() {
    awk -v name="$1" '
      $0 == "<!-- patch " name " -->" { grab = 1; next }
      grab && /^````diff$/ { inside = 1; next }
      inside && /^````$/ { exit }
      inside { print }
    ' "$PLAN" > "$P/exec65b/$1.patch"
  }
  patch_block() {
    block "$1" && git apply --check "$P/exec65b/$1.patch" && git apply "$P/exec65b/$1.patch"
  }
  ```

  So `S` runs the whole suite without `selfhost.rs`, as the Test job runs
  it; `SH` runs `selfhost.rs`, as the Selfhost job does; `PGW` builds the
  playground for the browser as the Playground job does (`-p` for the
  wasm32 commands alone, this build and the job's Clippy, Global
  Constraints); `cleantmp` removes the tests' fixed directories and files
  under `TMPDIR` (nothing else is kept there); `dfchk LABEL` is the disk
  check (below); and `patch_block NAME` writes a block of this plan to
  `$P/exec65b/NAME.patch` and applies it with plain `git apply`. `TMPDIR`
  keeps every temporary file under `$P/exec65b/`; `NOVA_HOME` keeps a run
  by hand off `~/.nova`; `CARGO_NET_OFFLINE` keeps cargo off the network;
  `PLAN` is exported, so a script started from the shell reads it. The
  `unset` lines name, beside 6.5a's, `NOVA_TEST_TLS_ROOTS` (the tests set
  it where they need it, and `https_without_the_test_roots_is_unknown_issuer`
  needs it unset), `NOVA_GC_STRESS` (the goldens' helpers set it for
  their one stressed run) and `RUSTUP_TOOLCHAIN` (decision 58: only Task
  6's Rust 1.78 command sets it, to `1.78`); then `CI`, `TF_BUILD`
  (insta's other sign of CI) and the seventeen `INSTA_` variables insta
  1.48.0 reads.
- **The process limit.** The env file joins the pids control group
  `nova-limit` (root, cgroup v1, as the prototype and the splits ran)
  capped at 600 tasks, threads as well as processes, and stops if the
  shell is not in it. The 5.6a plan's Conventions
  (`docs/superpowers/plans/2026-11-22-phase-5-6a-the-bootstrap-gate.md`)
  give the forms for cgroup v2 and for a user other than root. A
  container that restarts loses the group: the env file makes it again.
- **The disk check,** logged, one line, its label naming the task, the
  step and what comes next: `dfchk "Task 2 Step 5, before S's third
  run"`. It prints the line just logged; its fourth field is the MiB free.
  It runs before every build (each toolchain's: `cargo build`, `cargo
  test`, `cargo clippy`, `cargo check`, `PGW`, and the mutants' runs, which
  build and log their own; a `cargo build --locked --workspace` and the
  `cargo test --locked --workspace --no-run` that follows it at once, as
  each step's build writes them, take one reading, before the pair: the
  test build adds the test executables to what the build made) and before
  each of `S`'s three runs and `SH`,
  each after `cleantmp`; and again right after each of `S`'s runs and
  each `SH`. Each step that builds writes it as a command in the step's
  own block, just before the build, with the step's own label. Every
  reading must be at least 6,451 MiB: one under it, before or after
  anything, is a stop (`cleantmp`, the reading in the ledger, and the main
  session asks the user). Before `S`'s third run it must be at least
  9,000 MiB, and under 9,050 `rm -rf "${P:?}/exec65b/msrv-target"` if it
  is there, then `python3 -I "$P/exec65b/dedup.py"` (Task 0, Step 1), then
  the check again; still under 9,000, stop and ask the main session.
- **Commits.** Each task's message is written to
  `$P/exec65b/msg-65b-<task>.txt` by its here-document: the subject the
  task names (spec §7's), a blank line, and these two trailer lines,
  exactly:

  ```
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
  ```

  Then `git add -A`; `git status --short` lists only the task's files; and
  `git commit -F "$P/exec65b/msg-65b-<task>.txt"`. **A task with a tests
  patch and a code patch makes one commit, after both** (decision 51):
  the split's commits are one a patch so that each can be applied and
  checked; `main`'s history keeps one green commit a task. Every commit
  of this plan ends with those two lines: the plan's own, each task's and
  the review's fixes (Task 6). The pull request's body ends as Task 6
  gives it. No model's name or identifier goes in any artifact but those
  two trailer lines, wherever this plan writes them (each commit's
  message, the here-document that writes it, the block above, and
  `recchk68.py`'s `TRAILERS`, the two lines it skips in the message it
  reads, Task 5), and the pull request body's last three lines, its
  attribution (Task 6, Step 9, in the body and its here-document): no
  other line of a commit, file, pull request, comment or the ledger
  names one.
- **Timeouts, and nothing in the background.**
  - **A tool's timeout is in milliseconds:** at least the command's stated
    time plus half again, never under 120000 (120 s) and at most 600000
    (600 s). A command whose stated time, with half again, passes 600 s is
    split into runs that each fit.
  - Run every command in the foreground: never with `&`, `nohup` or a
    tool's background mode. A block of several commands runs one command
    at a time. Long runs write their output to a log under `$P/exec65b/`,
    read after.
  - If a command is killed by its timeout, or the shell or the container
    restarts (part 4a's machine rebooted once), restore what it left:
    after a killed mutant run, `git checkout --` of the mutant's files
    (the mutants' script names them); then `git status --short` must list
    only the task's applied patches' files before anything goes on, and
    the build runs again, so that no stale `nova` is left in
    `target/debug`.
  - **Nothing is left running.** No step starts a server or a browser of
    its own but the tests' own TLS servers, which each test stops and
    joins, and the browser tests of Task 6: the playground's Chromium
    test, which starts both and ends them itself, and the Browser job's
    `blog.mjs` and `ssr.mjs`, which start the server they build.
    `ssr.mjs` failed under the installed Playwright at 6.5a's base and
    then left its `ssr-app-server` running, so after those tests each
    server left under `$P/exec65b/` is stopped by its full path, and
    waited for until it has ended (decision 67). After a killed command,
    `ps -eo stat=,args= | grep -v '^ *Z' | grep -c '[t]arget/debug/nova'`
    prints 0 (a zombie, state `Z`, is left out) before anything goes on,
    and after the browser tests, their servers stopped and ended, `ps -eo
    stat=,comm= | grep -v '^ *Z' | grep -c 'chrome\|ssr-app-server'`
    prints 0: it reads the processes' names, not their command lines, so
    it cannot count the shell whose command line holds it, and it runs
    once each stopped server has ended, a `kill` returning before its
    process ends (decision 50). It reads every process on this machine,
    not this plan's alone: above `0`, Task 6, Step 4 lists them and stops
    none but a server whose path lies under `$P/exec65b/`.
- **`S` in three runs,** everywhere, as CI's Test job counts it and the
  prototype ran it, each run a tool call of its own, holding three lines
  of this block: `cleantmp` and the disk check before the run (at least
  9,000 MiB before the third, and `dedup.py` first under 9,050), the run,
  and the check again right after it; each step's own label in place of
  `Task 2 Step 5`, and its own prefix in place of `s2`; then the count:

  ```sh
  cleantmp; dfchk "Task 2 Step 5, before S's first run"
  S --lib --bins > "$P/exec65b/s2-a.txt" 2>&1                      # the libraries' and binaries' tests
  dfchk "Task 2 Step 5, right after S's first run"
  cleantmp; dfchk "Task 2 Step 5, before S's second run"
  S --doc > "$P/exec65b/s2-b.txt" 2>&1                             # the doc tests
  dfchk "Task 2 Step 5, right after S's second run"
  cleantmp; dfchk "Task 2 Step 5, before S's third run"
  S --test '[!s]*' --test 's[!e]*' > "$P/exec65b/s2-c.txt" 2>&1    # every integration test but selfhost.rs
  dfchk "Task 2 Step 5, right after S's third run"
  cat "$P/exec65b/s2-a.txt" "$P/exec65b/s2-b.txt" "$P/exec65b/s2-c.txt" | grep '^test result' | awk '{p += $4; f += $6; i += $8; n += 1} END {print p, f, i, n}'
  grep -c 'Running tests/selfhost.rs' "$P/exec65b/s2-c.txt"         # 0
  grep '^test .* FAILED$' "$P/exec65b/s2-a.txt" "$P/exec65b/s2-c.txt" | sed 's/^[^:]*://'
  ```

  The last line but two prints the passed, failed and ignored tests and
  the `test result:` lines; the last, the failures: on this machine
  `net::tests::an_ipv6_connect_parks_on_its_first_poll_and_then_establishes`
  alone (it has no IPv6). A difference from an Expected is recorded in
  the ledger; a test failing that passes when run again alone is recorded
  as such. The prototype's times varied by tens of seconds from session
  to session on one machine (`S` 399.9 s at the base in part 1's session
  and 507.0 s at the tip in part 4b's, 28 tests apart; `SH` 164.4 s in
  part 3's and 239.14 s in part 4b's, on trees that differ by H31's three
  tables; the replay's `SH` 261.02 s at the base and 167.79 s at Task 1's
  tree the next day): a time is a record, not a check, and each step
  gives the replay's, on this machine.
- **The build.** Each "Run" step starts with the disk check, then `cargo
  build --locked --workspace`, which ends with `Finished` and no
  warning, then `cargo test --locked --workspace --no-run`, each a command
  of its own, so that none of `S`'s three runs holds a build. A narrower
  run after them, one that selects a test target or two (`S --test
  run_tests ...`, the release walk, `SH --exact ...` with no selfhost
  build before it, `S --test wasm_tests --test index_complete ...`), may
  first compile `nova-cli` again, at times `nova-driver` too, for a few
  seconds: expected, not a difference (the replay: 1.10 to 3.91 s, in
  Task 1, Step 2, Task 3, Step 2 and the release walks of Tasks 1 to 3;
  none in Task 6; decision 50). **`SH`** has a build of its
  own, `cargo test --locked --workspace --test selfhost --no-run`, and
  runs as the prototype ran it, each line a command of its own, each
  step's own label and log in place of `Task 2 Step 5` and `sh-2.txt`:

  ```sh
  dfchk "Task 2 Step 5, before the selfhost build"
  cargo test --locked --workspace --test selfhost --no-run
  cleantmp; dfchk "Task 2 Step 5, before SH"
  SH > "$P/exec65b/sh-2.txt" 2>&1
  dfchk "Task 2 Step 5, right after SH"
  grep '^test result' "$P/exec65b/sh-2.txt"
  ```

  **CI's `clang-18` command,** at Tasks 1 to 3 and at the last commit, the
  Selfhost job's two Linux steps' tests in one command, its log read for
  S1's size and N's `.ll`:

  ```sh
  cleantmp; dfchk "Task 2 Step 5, before the clang-18 command"
  NOVA_REQUIRE_CLANG=1 NOVA_CLANG=clang-18 cargo test --locked --workspace --all-features --no-fail-fast --test selfhost -- --ignored --exact --nocapture s1_builds_the_golden_suite n_build_answers_as_s0_does_with_clang the_bootstrap_holds_s1_s2_s3 > "$P/exec65b/clang-2.txt" 2>&1
  grep -E '^test result|^s1 golden|^bootstrap: S1' "$P/exec65b/clang-2.txt"
  ```

  It prints "s1 golden: 164 passed, N excluded, ..." and "bootstrap: S1 ==
  S2 == S3, N bytes each; N's .ll the same from S0, S1 and S2, N bytes",
  with the debug runtime, here as in the prototype. Then **the release
  walk,** with its disk check, as the rule above asks (decision
  50):

  ```sh
  cleantmp; dfchk "Task 2 Step 5, before the release walk"
  NOVA_REQUIRE_CLANG=1 NOVA_CLANG=clang-18 S --test run_tests -- release_golden_suite --nocapture > "$P/exec65b/release-2.txt" 2>&1
  grep 'release golden' "$P/exec65b/release-2.txt"
  ```

  It prints "release golden: 164 passed, N excluded, ...".
- **The patches.** Each task's code is in patch blocks below, each marked
  `<!-- patch NAME -->` and fenced with four backticks. They are the
  split's commits, so apply them; do not retype them: `patch_block NAME`,
  which prints nothing. A blank line of a file's context is a line holding
  one space in a patch, as `git diff` writes it (1, 5, 4, 20, 7, 5, 6 and
  9 in the eight blocks, in order): expected, not trailing whitespace an
  added line holds. Task 2's tests block ends the harvested case `_103`
  with `\ No newline at end of file`, as `git diff` writes it for a file
  with no final newline (`_100` to `_102` have none either). The
  non-ASCII characters the patches add are `§` (every block but Task 2's
  tests), `—` (Task 2's code, two, in S0's doc comments of the builtin,
  and Task 5's ADR title), `µ` (Task 5's ADR 0068, its handshake table,
  eight) and the Thai of the user's decisions (Task 5's ADR 0068); no
  block holds a backslash-u escape (Global Constraints). A block that does
  not apply means the tree differs from the plan's: stop, and record why
  in the ledger.
- **The scripts.** Every script, and every commit's message, is written by
  a here-document at column 0, each in its own fenced block, into
  `$P/exec65b/`: copy each block out by script, its line range checked at
  both ends, or run it as it stands; never retype it.
- **Each task** is test first: Tasks 1 to 3 by their tests' patch, its run
  and the expected failure (where a test cannot fail before its code, it
  passes, or, for the runtime's unit tests, which live in the file Task 2's
  code block creates, cannot run before it, as the step says and decision
  53 explains, and a mutant or part 2's stubbed run shows its red), then
  the code's patch, its run and the expected pass; Task 4 by its claims'
  check, failing before the patch and passing after, and its dates; Task
  5 by its records' checks. Tasks 1 to 3 then run their checks, each a
  command of its own:
  - `cargo fmt --all -- --check`, which prints nothing;
  - `cargo clippy --locked --workspace --all-targets --all-features -- -D
    warnings` and `cargo clippy --locked --workspace --all-features --test
    selfhost -- -D warnings`, CI's two commands with `--workspace`
    (decision 58), each ending with `Finished` and no warning;
  - `./target/debug/nova fmt --check std examples selfhost`, as the Test
    job's step does, which prints nothing and exits 0;
  - `sha256sum Cargo.lock`, the task's value (Global Constraints).

  Tasks 4 and 5 change no file a build or a test reads (decision 57): they
  run their own checks, and Task 6's suite at the last commit holds them.
  A difference from an `Expected:` is fixed in the smallest way and
  recorded in the ledger as a ruling, with its cost if wrong.
- **GitHub, as it is now** (the main session's steps, decision 63). The
  GitHub MCP tools are retired; every call is `gh api` REST, never
  GraphQL and never `gh pr` or `gh issue` (refused here). `gh api` fills
  `{owner}` and `{repo}` from this repository's `origin`, so the calls
  below are written with them.
  - **Waiting.** For the pull request, the main session subscribes to its
    activity (`subscribe_pr_activity`) once it is open, and CI's results
    wake the session. For `main`'s run after the merge, it arms one
    scheduled check-in in this session (`send_later`) for about the run's
    time, reads the run when it fires, and arms another if its `status` is
    not `completed`; or the user says when it is done. It never waits
    with a foreground `sleep`.
  - **Finding the runs and their jobs.** `gh api
    'repos/{owner}/{repo}/actions/workflows/ci.yml/runs?branch=claude/loving-archimedes-frtf5q-65b&event=pull_request'`
    (for `main` after the merge, `branch=main&event=push`) lists CI's
    runs, and `.../workflows/release.yml/runs?branch=claude/loving-archimedes-frtf5q-65b&event=pull_request`
    the Release workflow's, which runs on this pull request (decision
    62); the one whose `head_sha` is the head's full 40 hex digits (`git
    rev-parse HEAD`, or `main`'s merged head) is the head's, the newest if
    there are more. `gh api
    'repos/{owner}/{repo}/actions/runs/<run>/jobs?per_page=100'` gives a
    run's jobs, each with its id, name and conclusion (one page holds
    CI's 20 and the Release workflow's 8); `gh api
    repos/{owner}/{repo}/actions/runs/<run>` its `status` and
    `conclusion`; `gh api
    'repos/{owner}/{repo}/commits/<sha>/check-runs?per_page=100'` the
    head's checks; `gh api
    'repos/{owner}/{repo}/actions/runs?head_sha=<sha>'` every workflow's
    runs for the head: CI's and the Release workflow's.
  - **Reading the logs.** The main session does not pull whole job logs
    into its own context. A read-only helper agent, given the run's id
    and its jobs' ids, fetches each job log a check needs with `gh api
    repos/{owner}/{repo}/actions/jobs/<job>/logs`, into
    `$P/exec65b/ci/<job>.log`, and writes a summary,
    `$P/exec65b/ci-<run>.txt`: each log's length; each job's conclusion;
    the `test result:` counts summed for each Test job's main `cargo test`
    step and, apart, its advisory `--ignored` step's; the Selfhost job's
    passed counts and `finished in` lines; the bootstrap's lines; the
    Playground job's printed figures; the MSRV job's steps; the Browser
    job's steps; `gate.sh`'s "gate: the program nova build wrote is N
    bytes" line in each Installed nova and Packaged nova job and each
    Release smoke test; the Release workflow's build, glibc, pack and
    smoke steps; and the step lines Task 6's Expected names. It writes
    nothing to GitHub. A check that reads a log is made against that
    summary.
  - **Writes.** The pull request is opened with `gh api -X POST
    repos/{owner}/{repo}/pulls` (`-f title=... -f head=... -f base=main -F
    body=@<file>`), its body re-sent with `gh api -X PATCH
    repos/{owner}/{repo}/pulls/<n> -F body=@<file>`; its review threads
    and draft state are under `repos/{owner}/{repo}/pulls/<n>/ccr/`
    (`review_threads`, `ready_for_review`, `convert_to_draft`); the merge
    is `gh api -X PUT repos/{owner}/{repo}/pulls/<n>/merge -f
    merge_method=rebase -f sha=<the head's 40 hex digits>` (Task 6). A
    write the proxy refuses (HTTP 403, "Write access to this GitHub API
    path is not permitted through this proxy") is a denial: the main
    session tells the user and does not retry it another way.

## Review Focus

The inputs most likely to bite, most likely first. Each has its check in
the task that owns it; mutants are decision 64's:

1. **The TLS configuration and the certificate check** (H17, H24 to H26,
   R14, spec §3.3): `config_with` (`tls.rs:470-478`) builds on
   `builder_with_provider` with `ring`'s provider, never `builder()`;
   `rustls::ALL_VERSIONS`; `webpki_roots::TLS_SERVER_ROOTS`, 112 anchors,
   and no system store; no client certificate; ALPN `http/1.1`;
   resumption as `rustls` sets it, `enable_early_data` left `false`; the
   name sent as SNI, an address not; nothing that skips or weakens
   `rustls`' own verifier. → Task 2's unit tests (the handshake by address
   and by name, TLS 1.2 alone, resumed, each failure's status and words,
   the test CA unknown without the test roots), Task 3's goldens
   (`http_client_https`'s echo of the version, ALPN, SNI and `host`;
   `http_client_https_failures`' unknown issuer and wrong name); M3, M6,
   M7.
2. **The test roots for loopback peers alone** (H20, H30, R11, R12, spec
   §3.3): `config_for` (`tls.rs:385-391`) chooses by the connected
   socket's peer address, `IpAddr::is_loopback`, never by the host's
   spelling; the loopback configuration is the bundled one with the
   file's certificates added; `NOVA_TEST_TLS_ROOTS` read once a thread at
   the first loopback handshake; a file that cannot be used fails each
   loopback handshake, `OTHER`, naming the variable, and no other peer;
   the unit tests' thread-local seam; the variable outside the stability
   promise and documented in `tls.rs` and ADR 0068 alone. The review asks
   whether any peer a remote server can make the socket see reads as
   loopback (the configuration's test holds `::ffff:127.0.0.1`, an
   IPv4-mapped address, among the peers that get the bundled roots), and
   what the variable lets code already on the machine do (spec §9 risk
   10). → `a_loopback_peer_gets_the_test_roots_and_any_other_peer_the_bundled_roots`,
   `a_test_roots_file_that_cannot_be_used_names_the_variable_and_why`,
   `https_without_the_test_roots_is_unknown_issuer`,
   `https_with_a_bad_test_roots_file_is_tls`; M4, M5.
3. **`catch_unwind`, and no panic across the boundary** (R13, spec §3.1):
   each step of the trait (`tls.rs:166-200`), the session's and the
   configuration's making (`begin`, `:647-665`) and the close inside
   `catch_unwind`; a caught panic the TLS failure "TLS failed: the TLS
   library panicked", `OTHER`, its entry removed once the table's borrow
   has ended, never reused; the poll function `extern "C-unwind"` and
   nothing in the production text that panics or formats
   (`no_tls_intrinsic_can_panic`). Only the read step's guard has a
   mutant; the review reads the others. → `a_step_made_to_panic_is_a_tls_failure_and_its_entry_is_gone`,
   `no_tls_intrinsic_can_panic`; M16, M17.
4. **`close_notify`, and each framing** (H23, H27, R5, R9, R10, spec §3.1
   and §3.4): the read's order, plaintext, then the flush, then the socket
   (`read_steps`, `tls.rs:277-308`), never parking with plaintext held;
   an end without `close_notify` `INVALID_DATA` in the runtime's words and
   an end after it an empty read; the write's plaintext queued once,
   `WRITE_SLOT_QUEUED` (`net.rs:1522`), the write done when flushed; the
   close queuing `close_notify` once and one non-blocking attempt, never
   waiting; and in `std/http`, `body_to_close` alone reading past a
   framing, so a `content-length` or chunked body that is whole is
   accepted without `close_notify` and a body read to the close is not.
   → the reads', writes' and close's unit tests, `http_client_https`' five
   framing lines; M8 to M13.
5. **The deadline in the handshake** (H9, H13, R8, R25, spec §3.2):
   kept in nanoseconds since the runtime's clock origin
   (`deadline_from_now`, `tls.rs:630-635`), never floored to the
   millisecond; the deadline in every park (`stage_io_park(socket,
   interest, Some(..))`, `:621`), a passed deadline `TIMED_OUT` before a
   park; `ms` below 0 no deadline and 0 giving up at the first park
   (amendment); `hop_to`'s `left < 1` before the call and status 6 read as
   `Timeout`, every other status but 0 as `Tls` (`std/http/lib.nova:2827-2844`);
   the handshake awaited under no `timeout` of std's. → the by-address
   handshake test, `a_silent_server_times_the_handshake_out_never_before_its_deadline`,
   `http_client_https_failures`' silent line; M14, M15, M29.
6. **The trait object's boundary** (ruling (f), amendment): `Sock::Tls(Box<dyn
   TlsSession>)` (`net.rs:192-196`), boxed in `start_tls` alone
   (`:302-322`), so that only the handshake names the TLS steps and a
   program that never shakes hands links none of `rustls`; `with_tls`
   (`:277-290`) handing `&mut dyn TlsSession` inside the table's borrow,
   which `f` must not re-enter; `with_stream` `Stream`-only, so every
   other accessor treats a TLS entry as "socket is not open"; `try_read`
   (`:1359-1387`), `try_write` (`:1413-1436`) and `nova_rt_net_close`
   (`:463-468`) dispatching once; a failed handshake leaving its entry,
   `Stream` or `Tls`, for the client to close. → part 3's link sizes
   (`http_client_api` 6,727,152 bytes behind the trait object, 7,028,944
   with the steps named), the seven read, write and close mutants run
   again on the trait object, the unit tests; the review reads the
   dispatch against spec §3.1.
7. **The downgrade refused, and the headers a redirect drops** (H8, H22,
   R7, R24, spec §3.4): `redirect_url` (`std/http/lib.nova:3412-3442`)
   refusing `https` to `http` with `Tls`, "a redirect from https to http
   is refused", before anything is connected, after `TooManyRedirects`
   has been decided; `http` to `https` and `https` to `https` followed;
   `redirected` (`:3502`) unchanged, dropping `authorization`, `cookie`
   and `host` from `http` to `https` as for any change of origin, and
   keeping them on the same origin. → `http_client_https`' redirect
   lines and its echo's `auth` field; M27, M28.
8. **The link's flag on three systems** (H19, H29, R17 to R19, spec
   §3.6): S0's `link_cc` gives `-Wl,-dead_strip` when
   `cfg!(target_os = "macos")` and `-Wl,--gc-sections` otherwise, after
   `-lm`; N's `dead_code_flag` the same by `uname -s`, a `uname` that
   cannot run or fails counting as "otherwise"; MSVC unchanged, its
   `/OPT:REF` by default; §3.6's reasons that nothing a program needs is
   dropped (no `#[used]`, `link_section`, constructor or `dlsym` in a
   linked program; the program's own object one text section).
   macOS's `-dead_strip` and N's `uname` path run first in this pull
   request's CI, N's builds on Linux alone. →
   `programs_are_linked_without_dead_code` (Unix), the cc probe,
   `s1_builds_the_golden_suite`, the bootstrap, every golden under `nova
   build` on three systems and `--release` on Linux, `gate.sh`'s size
   line; M1, M2.
9. **The dependency pins and the CDLA text** (H3, H16, H28, H31, spec
   §3.8): `=0.23.45` with `default-features = false` and `ring`, `std`,
   `tls12` in both manifests, so that no stray feature brings `aws-lc-rs`
   or a second provider; `=1.0.12`; the lock's diff exactly its lines at
   Tasks 2 and 3, 255 packages, `zeroize` 1.8.2; H31's three tables, which
   cargo reads only where this workspace is the root;
   `LICENSE-CDLA-PERMISSIVE-2.0` the crate's `LICENSE` byte for byte, in
   `release.yml`'s pack step and in `install_scripts.rs`'s `pack`. →
   each task's lock sha256, Task 6's manifest diff, `install_scripts`,
   the Release workflow's run.
10. **The docs claim no more than the code** (spec §3.9 item 7, 6.4's V2,
    ruling (g)): `20-STDLIB.md` §6's amendment and §1's note,
    `14-CODEGEN.md` §11's amendment, `std/http`'s module docs, and
    `net.rs`', `tls.rs`' and `task.rs`' docs; each claim held by a golden
    line, a unit test or a run test, or named in ADR 0068 as held by none
    ("443 for `https`", R22). → Task 4's and Task 5's claims check; the
    review weighs what is held in part.
11. **S0 and N drifting apart** (H18, spec §3.7): `NetTlsHandshake` in S0's
    places and N's seven tables in one commit, appended to `STD_ONLY`; the
    harvested `_103` and the reserved-word case's line 104;
    `LL_UNREACHABLE`'s entry added at Task 2 and removed at Task 3; N's
    count 114. → `selfhost.rs` at each code commit, std's HIR parts, S1's
    walk and the bootstrap (Task 6);
    M18 in S0's `STD_ONLY` and M19 to M25, one in each of N's seven
    tables (M22 caught only once
    `std/http` calls the builtin); the review reads N's signature against
    S0's.
12. **What differs by system** (6.3's Windows lesson, #157): the new tests
    read no diagnostic without `NO_COLOR`, compare every stdout with CR LF
    made LF, and the PEM files are the same bytes everywhere (`*.pem text
    eol=lf`; `rustls-pki-types`' reader skips a CR anyway);
    `programs_are_linked_without_dead_code` is Unix only; `WSAPoll` and
    `select` under TLS; a runner whose `localhost` gives `::1` first,
    where the goldens' servers listen on `127.0.0.1` alone, so the client
    tries `::1`, refused, then `127.0.0.1` (ADR 0067 §5), a loopback peer
    either way; a refused connect taking about 2 s on Windows, within each
    test's deadline. → this pull request's CI (Task 6); a failure there
    goes to the user.
13. **The records** (spec §8, rulings (a) to (c)): `main`'s commits only,
    citations that resolve at the last commit, each own date the
    commit's, the plan's path, no pending CI section, the user's
    decisions quoted as given. → Task 5's checks, Task 4's and Task 5's
    `redate.sh --check`; the review.
14. **CI and the Release workflow green with the Expected counts,** each
    system's own (decision 62), the Selfhost job's times against its
    lines, which are this plan's budgets and not CI's (H11, H15, ruling
    (e)). → Task 6; a time past its line goes to the user with the
    figures and the merge question, 6.2's choice offered first, and
    nothing changes in CI without their word.
15. **The user's parts and the merge, each on the user's word:** how to
    execute, the push and the pull request, a Selfhost line crossed, the
    merge. → the step before Task 0; Task 6; Task 7.

## Decisions

The user's first (1 to 34), quoted as given: each option's name in Thai
ends "(แนะนำ)", "recommended"; the text after it says what was chosen. H2,
H4 to H6, H10 and H12 to H14 were 6.5a's alone and are recorded here only.
Then the main session's rulings on the prototype, the split and this
plan's draft (35 to 49), then what the replay changed (50), then the
plan's (51 to 73), each departure from the spec or from the model plan
(6.5a's) marked **(differs)**.

1. **H1** (2026-12-07, after "เริ่ม 6.5 ได้เลย", "start 6.5"),
   "6.5a แล้ว 6.5b (แนะนำ)": 6.5 splits: 6.5a, the client over plain HTTP
   and handlers that await, merged as `1a332917` (ADR 0067); 6.5b, HTTPS
   with `rustls`, with its own spec, prototype, plan and pull request, this
   plan; the Release workflow runs on 6.5b's pull request (decision 62).
2. **H2,** "async อย่างเดียว (แนะนำ)": handlers are `fn(Request) ->
   Future<Response>` only; 6.5a's.
3. **H3,** "runtime + dev-dep สำหรับ test (แนะนำ)": `rustls` (`ring`, `std`,
   `tls12`, no default features) and `webpki-roots` for `nova-runtime`
   (Task 2), and `rustls` a dev-dependency of `nova-cli` for the test's TLS
   servers (Task 3); its gloss's `webpki-roots` 1.0.9 is 1.0.12 by H16.
4. **H4,** "thread หา DNS + ลองทุก address (แนะนำ)": 6.5a's lookup thread,
   every address tried; the handshake runs after that connect, on the
   peer it reached.
5. **H5,** "get, post + ClientRequest (แนะนำ)": 6.5a's API, unchanged: no
   public item changes, and the `std_http` snapshot stays.
6. **H6,** "ใช้ Response เดิม + json_body() (แนะนำ)": 6.5a's.
7. **H7,** "เพิ่ม kind ใน HttpErrorKind (แนะนำ)": `Tls`, there since 6.5a,
   gains its producers; no new kind (Task 3).
8. **H8,** "30 วิ / 10 redirect / 64 KiB / 10 MiB (แนะนำ)": 6.5a's defaults
   stand; `https` to `http`, refused by H8, can now arise, and is `Tls`
   (Task 3); one connection per request, closed on every path, with
   `close_notify` over TLS (H27).
9. **H9,** "นับรวม deadline เดียว (แนะนำ)": the handshake runs under what
   is left of the request's one deadline, every park of it carrying the
   deadline (Tasks 2 and 3).
10. **H10,** "ใน Rust ด้วย httparse (แนะนำ)": 6.5a's `http_parse_response`,
    which reads TLS's plaintext as it read the socket's.
11. **H11,** "ยอมรับและวัดใน prototype (แนะนำ)": the check cost measured in
    the prototype, the base beside the tip (part 4a, decision 65); a
    Selfhost line crossed goes to the user with the figures, 6.2's choice
    first (accept the time, record it in the ledger, and look again at
    `main`'s next run), then the alternatives; nothing in CI changes
    without the user's word (decision 39).
12. **H12,** "แค่เปลี่ยนรูป handler (แนะนำ)": 6.5a's.
13. **H13** (2026-12-08), "เปลี่ยนเป็น Timeout (แนะนำ)":
    `HttpErrorKind::Timeout`; the handshake's deadline is `Timeout`, as
    every wait's is (spec §3.10 item 5).
14. **H14** (2026-12-08), "รับทั้งสองจุด (แนะนำ)": 6.5a's; `user-agent:
    nova` goes over TLS as over plain HTTP.
15. **H15** (2026-12-08, on 6.5a's prototype's Selfhost figures),
    "ทำตาม H11 ให้ CI ตัดสิน (แนะนำ)" ("follow H11, let CI decide",
    recommended): the pull request's CI settles the Selfhost lines, a line
    crossed going to the user, 6.2's choice first (decision 39). On 6.5a's
    pull request the user took that choice on 2026-12-11, "ได้ ดึง crate
    ได้เลย และยอมรับเวลา Selfhost แบบ 6.2" ("yes, fetch the crates, and
    accept the Selfhost times as in 6.2"), and `main`'s run at `1a332917`
    was under every line.
16. **H16** (2026-12-11, 6.5b's brainstorm, after "เริ่ม 6.5b ได้เลย",
    "start 6.5b"), "rustls 0.23.45 + roots 1.0.12 (แนะนำ)": `rustls` at the
    lock's 0.23.45, whose `ring` provider carries no deprecation;
    `webpki-roots` moved to 1.0.12, `ureq`'s with it, 112 roots, nine
    fewer (Task 2; spec §3.10 item 1).
17. **H17,** "webpki-roots ฝังใน runtime (แนะนำ)": the roots built into the
    runtime; no system store (Task 2).
18. **H18,** "ใน socket table + handshake builtin เดียว (แนะนำ)": the
    `rustls` session in the runtime's socket table under its stream's
    descriptor; one builtin, `net_tls_handshake(fd, host, ms)`; reads,
    writes and close unchanged for std (Task 2). The trait object is
    within it (ruling (f), decision 40).
19. **H19,** "ใส่ gc-sections/dead_strip ใน 6.5b (แนะนำ)":
    `-Wl,--gc-sections` on Linux and `-Wl,-dead_strip` on macOS in the
    driver's link, S0's and N's; MSVC's `/OPT:REF` default noted (Task 1).
20. **H20,** "env var ที่ใช้เฉพาะ loopback (แนะนำ)": `NOVA_TEST_TLS_ROOTS`,
    a PEM file whose roots are added for loopback peers alone, outside the
    stability promise (Task 2).
21. **H21,** "CA + leaf, อายุ 100 ปี, ไฟล์ PEM ใน tests/ (แนะนำ)": ECDSA
    P-256 keys; SAN `localhost`, `127.0.0.1` and `::1`; 36,500 days from
    2026-12-12; `gen.sh` committed with what it made, never run by CI or
    here; the keys public by design; with the leaves the failures need
    (spec §3.10 item 4; Task 2's tests block).
22. **H22,** "Tls + ข้อความของ rustls (แนะนำ)": every handshake and
    certificate failure `Tls`, "TLS with <host>:<port> failed: " and
    `rustls`' words; the goldens pin only texts stable at 0.23.45; a TLS
    failure after the handshake `Transport`; the downgrade `Tls` (Task 3).
23. **H23,** "Error เฉพาะ body แบบอ่านจนปิด (แนะนำ)": a missing
    `close_notify` is an error only for a body read to the close (Tasks 2
    and 3).
24. **H24,** "เปิดตามค่าตั้งต้นของ rustls (แนะนำ)": resumption as `rustls`
    sets it, in memory, 256 names, per executor thread; no 0-RTT (Task 2).
25. **H25,** "TLS 1.3 และ 1.2 (แนะนำ)": both (Task 2).
26. **H26,** "ส่ง http/1.1 (แนะนำ)": ALPN `http/1.1` (Task 2).
27. **H27,** "ส่งแบบไม่รอ (แนะนำ)": `close_notify` once, without waiting,
    then the socket closed (Task 2).
28. **H28** (2026-12-11, on the spec's draft), "ใส่ใน 6.5b เลย (แนะนำ)": the
    CDLA-Permissive-2.0 text ships now, `LICENSE-CDLA-PERMISSIVE-2.0` at
    the repository's root and in the release archive by `release.yml`'s
    pack step, in place of R21's "in 6.6" (Task 2).
29. **H29,** "เรียก uname -s ตอน build (แนะนำ)": N knows macOS by `uname -s`,
    R17 as written (Task 1).
30. **H30,** "ตาม address ที่ต่อจริงเป็น loopback (แนะนำ)": the test roots
    chosen by the connected peer's address, R11 as written (Task 2).
31. **The spec,** "อนุมัติ (แนะนำ)" (2026-12-11): approved with its
    twenty-six recommendations, R1 to R26, R21 as H28 changes it, H28 to
    H30 applied by the main session before its commit (`50a3f890`).
32. **H31** (2026-12-12, on part 4a's figures), the first part of the
    user's answer "ทำตามที่แนะนำทั้ง 3 ข้อ และลบ toolchain 1.78.0 ด้วย" ("do
    as recommended, all three, and remove the toolchain 1.78.0 too"):
    `[profile.dev.package.<name>] debug = false` for `rustls`,
    `rustls-webpki` and `webpki-roots` in the workspace's `Cargo.toml`, so
    that a program linked with the debug runtime does not carry their
    debug info: hello world 19,416,848 to 10,970,944 bytes, S1 21,275,608 to
    12,825,360, hello's link 357 to 259 ms (part 4a); `nova-runtime` keeps
    its own, and a backtrace still names its frames with file and line
    (Task 2's code block, ruling (d)).
33. **H32,** the answer's second part: `nova-bench-http` run with the base
    beside the tip, which part 4a had not done (a safety check refused its
    first command, which held an unguarded removal, and nothing of it
    ran); run in part 4b with guarded paths: +1.7% (Checked).
34. **H33,** the third: `rustup target add wasm32-unknown-unknown` on this
    machine's stable toolchain, so that part 4b measured the playground and
    `PGW` and CI's wasm32 Clippy run here (decision 58). The rest of the
    answer was the machine's, not the repository's: the main session
    uninstalled the toolchain `1.78.0-x86_64-unknown-linux-gnu`, which
    the prototype's MSRV run had installed by naming it (Global
    Constraints), and kept `1.78`. ADR 0068 quotes the answer's first
    words, "ทำตามที่แนะนำทั้ง 3 ข้อ", alone.
35. **The main session's ruling (a), of 2026-12-12, the records' own
    dates:** ADR 0068's Status, "Accepted (DATE)", and every dated note the
    docs and the records write (`20-STDLIB.md`'s §1 note and §6
    amendment; `14-CODEGEN.md`'s §11 amendment; the Phase 6 plan's, the
    master spec's, and ADRs 0059's, 0060's, 0062's and 0067's notes) carry
    the day of the commit that writes them, set by `redate.sh` in that
    commit's task and checked against that day: `docs` in Task 4, three
    places; `records` in Task 5, seven. The prototype wrote 2026-12-12;
    they hold the placeholder `2026-12-..` now (`e0e0bed3`), as 6.5a's
    prototype did, and so does the split (decision 55). History stays as
    written, each date found by its words.
36. **Ruling (b), no pending CI section:** ADR 0068 §14 keeps what this
    pull request's CI runs first (macOS, Windows, IPv6, a `localhost` that
    gives `::1` first, the Release workflow, the counts, the Selfhost
    lines) and says, in the sentence `e0e0bed3` added, that the figures of
    those first runs are the pull request's, not the record's. Task 5's
    checks fail on "(pending)", "pending)", "filled at execution",
    `<CI_RUN>` or the date placeholder in a record.
37. **Ruling (c):** ADR 0068 names this plan's path, in its Status and its
    References (`e0e0bed3`); the amendment's opening names it too.
38. **Ruling (d), folding:** the trait object (`53f604ec`),
    `install_scripts.rs`'s `pack` with the CDLA file, H31's tables
    (`ff8cd349`) and the docs commit's (`0c5607ac`) doc-comment lines in
    `net.rs` and `tls.rs` (22 added, 14 removed, comments alone) go to the
    runtime's item, Task 2, whose code they shape or describe: done in the
    first cut's `7b3ea11f`, and kept by the split.
39. **Ruling (e), the Selfhost job** (H11, H15): CI's Expected gives the
    job's times scaled by part 4a's `selfhost.rs` ratio, the base against
    the tip, interleaved, ×1.025 (the largest pair ×1.039), against the
    lines of 80, 100 and 110 s (decision 62). In Task 6 a time past its
    line goes to the user with the figures and the merge question, 6.2's
    choice first (accept, record in the ledger, look again at `main`'s next
    run). It is not a failure the executor fixes on its own.
40. **Ruling (f), the trait object:** `Sock::Tls(Box<dyn TlsSession>)`,
    boxed in `start_tls` alone, departs from spec §3.1's
    `Tls(Box<TlsSock>)` within H18 (the session still in the table under
    its stream's descriptor, one builtin, reads, writes and close
    unchanged for std); the spec's amendment and ADR 0068 §10 record it.
41. **Ruling (g), the claims that hold the docs:** as 6.5a's
    `claims67.py`, a list of the claims of `20-STDLIB.md` §6's amendment
    and §1's note, each held by a golden line, a unit test or a run test,
    or named as held in part or by none, checked at Tasks 4 and 5 (spec
    §3.9 item 7).
42. **Ruling (h), the client's dev-dependency is test infrastructure:**
    `nova-cli`'s `rustls` dev-dependency and its lock line belong to Task
    3's tests block, not its code block, so that the block builds and its
    red is the goldens' and the run tests' "Tls https is not supported
    yet", not `E0433`, "cannot find module or crate `rustls`", fifteen
    times in `run_tests.rs`, the first split's red. Task 3's two commits
    were made again (`6a83ade8`, 15 files, 893 lines added and 28 removed;
    `08ed8d14`, `std/http/lib.nova` alone, 78 and 47, its tree the first
    cut's item 5's), and Tasks 4 and 5's after them, the last tree
    unchanged.
43. **The main session's ruling (i), of 2026-12-12, the records' size
    fixed forward,** as 6.5a's `5273bbd9` fixed its own: `proto/6-5b`
    gained `1a724285`, records alone, after `e0e0bed3` (ADR 0068 §10's
    item 9 and the Phase 6 plan's note say that this plan's Tasks 1 to 3
    add 3,630 lines and remove 173, `tls.rs` 1,847, `net.rs` 298, where
    they gave the prototype's net diff, `50a3f890` to `ff8cd349`, 3,612
    and 163); the fixed tip is
    `1a724285`, tree `219eb3c7`, and the split's Task 5 commit was made
    again, `fabd4617` in place of `bfe2332b`, its patch regenerated, the
    other split commits unchanged; the test files at `fabd4617`, `1604 0
    1`, 71 result lines (decision 72). Ruling (n) then made both again
    (decision 48).
44. **Ruling (j), of 2026-12-12, Rust 1.78's check offline:** the main
    session's online check of 2026-12-12 filled 1.78's cache, and
    `RUSTUP_TOOLCHAIN=1.78 RUSTFLAGS="-D warnings" cargo check --locked
    --workspace --offline`, with its own target directory, then ran clean
    in 19 s at the split; so Task 6 runs it as the executor's step,
    offline, and if 1.78 cannot read the index offline, the executor stops
    that line and CI's MSRV job settles it; no step goes online for it
    (decision 58).
45. **Ruling (k), of 2026-12-12, the check cost not measured again:**
    part 4a's base and tip figures stand, the last commit's code being
    part 4a's tip with the runtime's doc-comment lines and H31's
    dev-profile tables (decision 65).
46. **Ruling (l), of 2026-12-12:** `https_golden`'s times on standard
    error stay (decision 73).
47. **Ruling (m), of 2026-12-12:** decision 64's mutants, M1 to M30, as
    written.
48. **The main session's ruling (n), of 2026-12-12, risk 3's citations
    fixed forward,** records alone, as ruling (i): this plan's draft ran
    `cites68.py` on the split's Task 5 tree, and it failed twice: ADR 0068
    (line 109) and the Phase 6 plan's 6.5b note (line 729) cited the
    plan's risk 3 as `docs/phase-6-plan.md:893-896`, its place on `main`,
    where, in the tree the records land in, the note's 41 lines above it
    move it to `:934-937`. `proto/6-5b` gained `81be952f`, records alone,
    after `1a724285`, citing it at `:934-937` in both; the fixed tip is
    `81be952f`, tree `b6062ed2`, and the split's Task 5 commit was made
    again, `c69161e0` in place of `fabd4617`, its tree `b6062ed2`, its
    patch regenerated and its whitespace check clean, the other split
    commits unchanged. This plan follows it: the header, decision 52,
    `cites68.py`'s two rows for risk 3 (Task 5, Step 1), and the base of
    Task 5's and Task 6's counts of the dated lines.
49. **Ruling (o), of 2026-12-12, Task 6's `BASE68`:** Task 6, Step 8,
    finds Task 4's commit for `recchk68.py`'s `BASE68` by its subject,
    `git log -1 --format=%H -F --grep='docs: HTTPS in 20-STDLIB.md, and
    the link in 14-CODEGEN.md'`, and Step 10's record checks are Step
    8's; 6.5a's plan wrote a placeholder there for the executor to fill
    (`BASE67=<Task 7's commit>`). Accepted as written; it changed no
    step.
50. **The replay, and what it changed** (as 6.5a's decision 25 records
    its own; this plan's text, not the code): this plan, its patches
    inlined, was followed step by step on a local branch from
    `50a3f890`, its name in place of this plan's branch, from the step
    before Task 0 to Task 6, Step 6: the plan's commit `46213876`, Task 0
    and Task 1 to its Step 3 on 2026-12-12; then, a pause having stopped
    Task 1, Step 4 in `S`'s third run, that step again from its build,
    Tasks 1 to 5 (`63fb365c`, `9c0628f2`, `fd6fef02`, `7f934e76` and
    `37b4dc11`) and Task 6's Steps 1 to 6 on 2026-12-13; the user's
    question of the step before Task 0 reached and not asked, the
    subagent-driven default taken; the rehearsal before it (decision 56).
    Every count, red, green, figure and check held, each task's tree its
    split commit's but for `docs/superpowers` and the dated lines; no
    code or test differed and no task stopped (Checked). What it found
    was this plan's text, each point now fixed here:
    - **The times** (Task 0, Step 4; Tasks 1 to 3, Steps 2 and 4; Task 6,
      Steps 2 to 5): the steps gave the prototype's and the split's; the
      replay's differed, at the base by about half again (`S` 208.5, 2.3
      and 376.5 s against 137.2, 2.9 and 259.8 s; `SH` 261.02 s against
      164.9 s), then by tens of seconds either way. A time is a record,
      not a check (Conventions), so each step now gives the replay's, on
      this machine.
    - **A narrow run's build** (Task 1, Step 2's red; Task 3, Step 2's
      three runs; the release walks of Tasks 1 to 3): the Conventions had
      the builds as commands of their own "so that no run holds a build",
      yet a run that selects a test target or two after the workspace's
      test build first compiled `nova-cli` again, once `nova-driver` too,
      for 1.10 to 3.91 s, harmless to every result; `S`'s three runs,
      `SH` after its own build and every run of Task 6 compiled nothing.
      Of a build command before each such run and the words, the words
      are the smaller change: the Conventions' "The build" now says so,
      and each step's replay names the builds it saw; no command changed
      for it.
    - **The disk check before the release walk** (the Conventions; Tasks
      1 to 3, Step 4; Task 7, Step 2): the rule asks a reading before
      every run and every build, and the walk's text wrote none (Task 6,
      Step 4's alone had one); the replay took one before each walk. The
      walk is now a block of the Conventions with its check, as the
      `clang-18` command is, and Task 7, Step 2's walk has its own; so do
      Task 1, Step 4's second Clippy command and Task 2, Step 2's second
      test build, which the replay found without one.
    - **The lock's share of the manifests' count** (Task 6, Step 4): "the
      lock 7 and 2" would make 50 insertions, not 48; the lock adds 5
      lines and removes 2, the seven lines the step lists.
    - **The count of what the browser tests leave** (the Conventions;
      Task 6, Step 4): after `ssr.mjs`, the count by the processes'
      command lines (`ps -eo stat=,args=`, `grep -c
      '[c]hrome\|[s]sr-app-server'`) printed `1`: the tool ran the call
      as `bash -c` with its text as an argument, and that text, the
      `pgrep` pattern on the same line, holds `ssr-app-server`. Run alone
      it printed `0`, and `pgrep` found no server. The count now reads
      the processes' names (`ps -eo stat=,comm=`; `chrome` matches
      Playwright's Chromium and its headless shell, whose wrappers `exec`
      their binaries, and `ssr-app-server` the server), which no shell's
      text can match. Tried first on a harmless name, `sleep`, in a shell
      whose command line held it: the command-line form counted that
      shell, the name form did not, and the name form counted a `sleep`
      running beside it.
    - **`RUST_BACKTRACE` as CI sets it** (Global Constraints; Task 6,
      Steps 2 to 4, 8 and 10): `ci.yml` sets `RUST_BACKTRACE: 1` for every
      job (`.github/workflows/ci.yml:10`), so the Selfhost job runs
      `selfhost.rs` and the `clang-18` pair with it, and the Test job its
      release walk and goldens; Step 2 alone exported it. Steps 3 and 4
      now do too, and the runs Steps 8 and 10 make again; the replay ran
      them under `0`, and a backtrace changes no count.
    - **The rehearsal's days** (decision 56): it ran each day alone, not
      on the mixed days decision 56 named; mixed days were then
      rehearsed, twice, and decision 56 says what each set ran and found.
    - **The count raced the server's end** (Task 6, Step 4; found by the
      second replay, below): the line stopped the server by its path and
      counted at once; a `kill` sends its signal and returns, and the
      count, run before the server had ended, printed `1`, a moment
      before `ps` listed none. The line now waits for each stopped server
      to end, `timeout 10 tail --pid="$pid" -f /dev/null`, then counts:
      `0`, about 2 s after the stop, the count alone having printed `1`
      before it.
    - **What ran after these fixes, and in which form** (Checked): the
      replay ran this plan as it then stood, so a fix above that changed
      a command is not in its figures. A second replay, on 2026-12-13 at
      `37b4dc11`, ran Task 6, Steps 3 and 4 as they are now written
      (`RUST_BACKTRACE=1` exported in each tool call; `SH` with its build;
      fmt, both Clippy commands with their disk checks, `nova fmt` and
      the wasm32 Clippy; Rust 1.78's check; the manifests and the lock;
      the `clang-18` command; the release walk with its disk check; the
      goldens with `--release`; `PGW`, the page and the Node test; the
      Chromium test, `blog.mjs` and `ssr.mjs`; the count after them; the
      last `cargo build`), and the Conventions' release-walk block once;
      Steps 3 and 4 now give its figures. The count's wait came of that
      run and ran against a server `ssr.mjs` had left. The single
      disk-check lines added to Task 1, Step 4 (before the second Clippy
      command), Task 2, Step 2 (before the two targets' build) and Task 7,
      Step 2 (before the release walk) were run alone in the env file's
      shell, each logging its label and reading, not with their builds;
      the replay had taken a reading of its own before each release walk
      of Tasks 1 to 3. The fixes in words alone (the times, the narrow
      runs' builds, the lock's count) changed no command. Not run: Steps
      8 and 10's runs under `RUST_BACKTRACE=1` (each runs only when a fix
      calls for it), and the count beside a live Chromium (it counted a
      live `ssr-app-server` and a process named `chrome`). The listing
      for a count above `0` (Task 6, Step 4), written after a second
      fact-check, ran once alone, beside a process of its own named
      `chrome`, which it listed by its path, and printed nothing with
      none left; neither replay's count needed it.
51. **One task a cut item, one commit a task** (spec §7, items 3 to 7):
    Tasks 1 to 5, each committed once, after its blocks, with spec §7's
    subject; items 1 and 2 are the spec's commit and this plan's, item 8
    the review's fixes (Task 6). Tasks 1 to 3 are test first, a tests block
    and a code block; Tasks 4 and 5 are one block each. **(differs from
    spec §7's item 4 in its blocks, not its commit):** the runtime's item
    is two blocks and one commit, as 6.5a's runtime tasks were; nothing of
    it is committed without its builtin, which keeps the steps from being
    dead code under Clippy, as §7 asks. The split's commits are one a
    patch so that each can be applied and checked alone; `main` keeps one
    green commit a task. No patch adds a CR, a NUL or trailing whitespace,
    and none ends a file with a blank line.
52. **The split** (6.5a's decision 27) is of the fixed tip's tree
    (`81be952f`, `b6062ed2`) against `50a3f890`, not a replay of the
    prototype's history: the task trees are the first cut's items 3 to 7,
    with rulings (a) to (c)'s, (i)'s and (n)'s changes in Task 5's tree
    and, for `20-STDLIB.md` and `14-CODEGEN.md`, in Task 4's. A code
    task's tests block is the test half of its tree against the last:
    whole files under `crates/*/tests/` (the harvested cases among
    them), under `tests/runtime/` and under `tests/tls/` (the certificates
    and `gen.sh`, which the runtime's tests read); N's pinned count in
    `selfhost/src/mir_tests.nova`; in a Rust source file under
    `crates/*/src/`, the hunks inside a top-level `#[cfg(test)]` module
    (`net.rs`'s, the resolver's and the type checker's at Task 2; none in
    `link.rs`, `nova-mir`'s, the runtime's `lib.rs` or `task.rs`); and, by
    ruling (h), `nova-cli`'s dev-dependency and its lock line. A file a
    task creates whole goes with its code, as 6.5a's `resolve.rs` did:
    `tls.rs`, its 23 unit tests with it. The workspace's and
    `nova-runtime`'s manifests, the lock's runtime lines,
    `.gitattributes`, `LICENSE-CDLA-PERMISSIVE-2.0` and `release.yml` are
    code. So the certificates come in Task 2's tests block and
    `.gitattributes`' `*.pem` line in its code block, and the task's one
    commit holds both.
53. **Test first, and where a test cannot fail first** **(differs: spec
    §5 asks that each test be seen to fail before its code, or a mutant
    show its red, or the plan say that none does; ruling (h)):** each
    tests block is seen failing for the stated reason (Step 2 of Tasks 1
    to 3), except where its subject is already there or its failure is
    the compiler's:
    - **Task 1:** `programs_are_linked_without_dead_code` fails on S0's
      line, cc's arguments ending at `-lm`. N's half has no test of its
      own: the cc probe, `s1_builds_the_golden_suite` and the bootstrap
      compare N's link with S0's, so with S0's flag in and N's out they
      fail (part 1: 4 of 16 probes, 164 of 164 binaries, S2 14,887,040
      bytes against S1's 12,005,800), which M2 shows at the last commit;
      with neither in, they pass. The test is Unix only (decision 61).
    - **Task 2:** the runtime's unit tests are `tls.rs`'s, which comes
      whole in the code block, and the tests block's `net.rs` hunks use the
      code's new forms (`try_write`'s third argument, `ReadStep::WouldBlock`'s
      interest), so its red is a compile failure: `E0599`, no
      `NetTlsHandshake` (the resolver's tests, or the type checker's: cargo
      stops at the first crate that fails, so which shows varies), and
      `E0061` and `E0023` in `net.rs`' tests. Of the targets that still
      build, `install_scripts` fails 7 of 9 (the CDLA file missing), and
      `selfhost.rs`' `every_form_the_emitter_handles_occurs_in_the_compared_ll`
      (`LL_UNREACHABLE`'s new entry names no form) and
      `the_selfhost_tests_pass` (N's count, 114 asked, 113 there) fail.
      **Each of `tls.rs`' 23 tests' own red** is a mutant's or part 2's
      stubbed run (the production steps, the configuration and the name
      each made to fail with "not built yet", 22 of 23 failing): M3 shows
      `each_handshake_failure_has_its_status_and_words` and
      `without_the_test_roots_the_test_ca_is_an_unknown_issuer`; M4
      `a_loopback_peer_gets_the_test_roots_and_any_other_peer_the_bundled_roots`
      and `a_test_roots_file_that_cannot_be_used_names_the_variable_and_why`;
      M6 `a_handshake_by_name_sends_it_as_sni`; M7
      `a_tls_1_2_only_server_is_answered`; M8
      `two_reads_of_4_from_one_record_of_10_the_second_with_no_park`; M9
      `a_read_flushes_what_the_session_holds_before_it_reads`; M10
      `a_large_write_to_a_server_that_reads_late_queues_each_byte_once`;
      M11 `close_sends_close_notify_and_the_server_reads_a_clean_end`,
      `a_write_is_done_with_nothing_left_to_flush` and
      `a_second_handshake_to_the_same_server_is_resumed`; M12
      `close_returns_at_once_against_a_server_that_never_reads`; M13
      `the_end_alone_is_invalid_data_in_the_runtimes_words` and
      `bytes_before_an_end_without_close_notify_come_first`; M14 and M15
      `a_handshake_by_address_parks_on_one_interest_at_a_time_each_with_its_deadline`
      and `a_silent_server_times_the_handshake_out_never_before_its_deadline`;
      M16 `no_tls_intrinsic_can_panic`, the one the stubbed run left
      passing; M17 `a_step_made_to_panic_is_a_tls_failure_and_its_entry_is_gone`.
      **Four are failed by no mutant aimed at them,** so the stubbed run
      is their red alone, and the plan says so:
      `a_host_is_a_name_or_an_address_and_a_bad_one_is_invalid_dns_name`
      (no mutant fails it), `close_notify_and_then_the_end_is_an_empty_read`
      and `a_handshake_on_what_is_not_a_plain_stream_is_socket_is_not_open`
      (M5 alone, which fails every trusted handshake), and
      `the_configuration_is_built_once_a_thread` (M6 alone, which changes
      the configuration it reads, not how often it is built). **Pass
      before the code:** the resolution, HIR and MIR differentials, both
      compilers refusing `_103`'s call alike and taking the reserved-word
      case's new line alike, as 6.5a's decision 26 found its `_101` and
      `_102`; M19 to M25 show what N's tables hold, and M18 what S0's
      `STD_ONLY` does.
    - **Task 3:** by ruling (h) the tests block builds, and its red is
      the four new run tests, every line "Tls https is not supported
      yet", and `every_form_the_emitter_handles_occurs_in_the_compared_ll`
      ("no compared .ll holds" the builtin's call, the entry gone before
      `hop_to` makes one). **Pass before the code:** `wasm_tests`'
      `every_runtime_program_is_in_the_gate_or_left_out` and
      `index_complete` (204 programs and 239 files), which count the
      goldens' files the block adds; the goldens use `std/http`'s API as
      it is. The two changed goldens lose their `https` lines in the block
      (spec §3.10 item 7), their outputs with them, and the client's code
      changes nothing else they print, so `http_client_api_runs` and
      `http_client_redirects_runs` pass before the code and after it:
      the replay ran both at Task 3's tests block, each `ok`, beside the
      four that failed (Task 3, Step 2).
    - **Tasks 4 and 5** by their checks (decision 57).
    Each such step says so, with its run.
54. **The dependencies and the lock at each task** (H3, H16, H28, H31):
    none at Task 1; Task 2's code block `nova-runtime`'s two lines, H31's
    tables, and in the lock `"rustls"` and `"webpki-roots"` in
    `nova-runtime`'s list and `webpki-roots`' version, 1.0.9 to 1.0.12, and
    checksum, `7dcd9d09...` to
    `7265c9301c16a8711c992c2d8da90ee77ef54b1ed51482d6dfeb00dc756b1297`,
    the 1.0.12 crate's SHA-256: sha256 `67564fa1...`; Task 3's tests block
    `nova-cli`'s dev-dependency and `"rustls"` in its list: sha256
    `aa688d5a...`; nothing after (Global Constraints). **(differs from
    spec §3.8):** the spec has the plan move the lock with `cargo update
    -p webpki-roots --precise 1.0.12` after the manifests; the prototype
    did, offline ("Updating webpki-roots v1.0.9 -> v1.0.12"), and the block
    carries the lines it made, so no step runs `cargo update`: `--locked`
    refuses a build whose lock would differ, and each task checks the
    sha256. 255 packages before and after; every other version stays,
    `zeroize` 1.8.2 among them.
55. **The records' days** (ruling (a)): the split carries the placeholder
    `2026-12-..` in every own date; `redate.sh` writes the commit's day at
    Task 4 (`docs`, three places: `20-STDLIB.md`'s §1 note and §6
    amendment, `14-CODEGEN.md`'s §11 amendment) and Task 5 (`records`,
    seven: ADR 0068's Status and the notes in ADRs 0059, 0060, 0062 and
    0067, the Phase 6 plan and the master spec), checks each by its words,
    and leaves the dates of history and of file names as they are: the
    user's decisions (H1 to H11's 2026-12-07 and H15's 2026-12-08 in
    ADR 0068's Status; H16 to H30 and the spec's approval of 2026-12-11;
    H31 to H33 of 2026-12-12), the research's day (2026-12-11), the
    prototype's runs (2026-12-11 and 2026-12-12), the certificates' first
    day (2026-12-12) and the expired leaf's 2020-01-01 to 2021-01-01, 6.5a's
    amendment of 2026-12-10, `14-CODEGEN.md`'s of 2026-11-20, and the
    spec's and this plan's file names (the code's `2026-12-11`s are the
    spec's file name alone). On 2026-12-12 history and a record's own day
    could be one: only the words tell them apart. A day that turns
    between `redate.sh` and the task's checks shows as `redate: FAILED`
    on the new day, and `redate.sh` runs again first (Task 4, Step 5;
    Task 5, Step 4). A commit that falls on a later day than its
    `redate.sh` takes its own day, which an amend keeps, by `redate.sh`
    again, and is amended, before the next task, by the commands Task 4,
    Step 6 and Task 5, Step 5 write out, `git status --short` empty after,
    so that an amend that left a file out shows; the plan's own commit has
    its rule and commands in the step before Task 0.
56. **The rehearsal:** this plan's own text, applied in a detached tree on
    `50a3f890` (removed after; no build there): the plan's commit, every
    block by `patch_block`, the dates, Task 4's and Task 5's checks and
    each commit; every tree its split commit's but for `docs/superpowers`
    and the dated lines, which hold each task's own day where the split
    holds the placeholder (Checked). First each day alone, every day set
    to 2026-12-12 and then to 2026-12-13, on this plan's text as it stood
    on 2026-12-12, before the replay (decision 50); each command and
    script those runs used stands here as written, the plan's copy among
    them (they copied the inlined plan, which that text did not yet name:
    decision 59). Then, on 2026-12-13, mixed
    days, the clock set for each step (the day `date -u +%F` gives, and
    each commit's author and committer dates), four runs: the plan's
    commit on one day, Tasks 1 to 4 on the next and Task 5 on the third;
    Task 5 dated before midnight and committed after; the plan's heading
    dated before midnight and its commit after; Task 5 dated before
    midnight and checked after. Each tree check passed, but this plan
    then wrote no command for a turned day: the plan's commit said only that the
    heading is set again and the commit amended (and running its append
    again would add a second heading); Tasks 4 and 5 said that the
    commit is amended, and no check after it would see an amend that
    left a file out; a check run after midnight, before the commit,
    failed with no step to take; and the redating took the clock's day,
    where the check reads the commit's. Those commands are now written
    (the step before Task 0; Task 4, Steps 5 and 6; Task 5, Steps 4 and
    5), each redating after a commit by the commit's own day, and four
    more runs on
    2026-12-13 ran them as written, every command the plan's own but the
    clock's and the tree checks: the plan's commit across midnight;
    Tasks 4 and 5 each dated before midnight and checked after (Step 5's
    and Step 4's `redate: FAILED`, then the redating step again); each
    checked before midnight and committed after (the check after the
    commit `redate: FAILED`, then the amend); and the plan's, Task 4's
    and Task 5's commits each just before midnight, checked after
    (nothing to set right: each check reads the commit's day). Each ended
    `treecheck: ok`. Each check that
    needs another task's day reads it from that task's file (Task 5,
    Step 4; Task 6, Step 8).
57. **Tasks 4 and 5 run no suite:** no build or test reads
    `nova-spec/*.md`, `docs/adr/*`, the Phase 6 plan or `CHANGELOG.md`
    (their mentions in `crates/` are comments and messages: no test opens
    one); their checks are the claims list, `redate.sh`, the citations'
    and the records' rule's checks, and the release notes
    (`.github/scripts/release-notes.sh`, which the Release workflow's
    `prepare` job runs on `CHANGELOG.md` for this pull request). Task 6's
    suite at the last commit holds them anyway.
58. **The toolchains** **(differs from 6.5a's decision 32):** both Clippy
    commands on the local stable (1.97) at each code commit, as CI writes
    them with `--workspace` added (the root manifest is a virtual
    workspace, so it names the same crates); there is no other stable
    here, so CI's Clippy job is the first on CI's. The Playground job's
    wasm32 Clippy, as `ci.yml` writes it, once at the last commit on the
    local stable, whose wasm32 target H33 installed. Rust 1.78's `cargo
    check --locked --workspace --offline` under `RUSTUP_TOOLCHAIN=1.78`
    and `RUSTFLAGS="-D warnings"` once, at the last commit, as the
    executor's step (ruling (j), decision 44), offline: part 2 found that
    the 1.78 cargo could not read the index the newer cargo wrote ("no
    matching package named `smol_str` found"), and the main session's
    online check of 2026-12-12 filled 1.78's cache, after which the same
    check ran offline at the split, clean in 19 s. Its own target
    directory, `$P/exec65b/msrv-target`, is removed after. If it cannot
    read the index offline, the executor stops that line, records it in
    the ledger and the pull request's body, and CI's MSRV job settles it;
    no step goes online for it. No `cargo +1.78 fetch`: it stops at a
    dev-dependency's `edition2024` manifest (`assert_cmd` 2.2.1), which
    `cargo check` does not build. The MSRV job's wasm32 check needs a
    wasm32 target the local 1.78 lacks: CI runs it.
59. **This plan's commit and its day:** the file
    `docs/superpowers/plans/2026-12-12-phase-6-5b-https-for-the-http-client.md`,
    named for the day it was written, as ruling (c) names it, its text
    `$P/plan65b/plan-inlined.md`, the draft with its eight patches
    inlined, which the main session writes and checks before that step;
    the spec's
    amendment appended in the same commit, headed `## Amendment (DAY)`,
    DAY the commit's UTC day, set by `sed` at the commit from the draft's
    `## Amendment (2026-12-..)` and checked (the step before Task 0); its
    items hold no day that a later step would make false.
60. **The disk:** 6.5a's rule, the floor 6,451 MiB and 9,000 before `S`'s
    third run, `dedup.py` under 9,050 (6.5a's decision 34), kept so that a
    smaller disk stops in time; this machine reads far more (Global
    Constraints), so **(differs from 6.5a's Expected)** no `dedup.py` run
    is expected.
61. **The new tests, counted:** 28 in the workspace (`S` from `2948` to
    `2976` passed, 117 result lines throughout): one at Task 1,
    `programs_are_linked_without_dead_code` (`#[cfg(unix)]`), 23 at Task 2,
    `tls.rs`' unit tests, and four at Task 3, `http_client_https_runs`,
    `http_client_https_failures_runs`,
    `https_without_the_test_roots_is_unknown_issuer` and
    `https_with_a_bad_test_roots_file_is_tls`. None has an `ignore`, and
    none needs Node; the goldens' `--release` runs need `clang-18` under
    `NOVA_REQUIRE_CLANG=1` alone. `selfhost.rs` gains no test (its cases
    are files). So `S` reads `2949 1 9`, `2972 1 9` and `2976 1 9` at
    Tasks 1 to 3; CI's Test job counts 28 more on Linux and macOS and 27 on
    Windows, and no result line is added.
62. **CI's Expected,** for this pull request (Task 6) and `main` after it
    (Task 7), from `main`'s run at `1a332917` (20 jobs, all green; Test
    `2949/0/9`, `2946/0/9` and `2923/0/9` on Linux, macOS and Windows, 117
    result lines each, as #159's last run; Selfhost 73, 71 and 67 passed in
    60.59, 89.41 and 72.62 s; the bootstrap S1 == S2 == S3 9,613,776 bytes,
    N's `.ll` 13,035,726; the `clang-18` pair 2 passed) and #159's last run
    (Selfhost 67.34, 115.84 and 91.17 s):
    - **CI, 20 jobs, all green.** Test `2977/0/9`, `2974/0/9` and
      `2950/0/9`, 117 result lines each (decision 61; the IPv6 test passes
      there); on Linux, under `NOVA_REQUIRE_CLANG=1`, the release walk
      "164 passed, 11 excluded" and the two goldens' `--release` runs; the
      advisory `--ignored` step as before (9 on Linux and Windows; macOS's
      three GC registry tests may fail there, advisory). Selfhost 73, 71
      and 67 passed, 3 ignored, its times by ruling (e), `main`'s ×1.025:
      about 62, 92 and 74 s (×1.039: 63, 93 and 75), each under its line,
      macOS's by less than the spread of two runs of one tree (89.41 s on
      `main`, 115.84 s on #159); from #159's last run, about 69, 119 and
      93 s, macOS's over. The lines are this plan's budgets, which CI does
      not enforce: a time past its line goes to the user as decision 39
      says. The bootstrap: S1 == S2 == S3, smaller than `main`'s
      9,613,776 bytes by the flag, its size recorded; N's `.ll` 13,046,383
      bytes from each, the prototype's and the first cut's. `gate.sh`'s
      size line in each Installed nova and Packaged nova job, the first
      figures for macOS and Windows: about 6.2 MB on Linux (part 1's
      6,243,192 bytes with the embedded release runtime); on Windows it
      shows whether `/OPT:REF` leaves TLS out of a program that never
      shakes hands.
    - **Release, 8 jobs:** `Build (x86_64-unknown-linux-gnu)` on
      ubuntu-22.04, `Build (x86_64-apple-darwin)` (built, not run),
      `Build (aarch64-apple-darwin)`, `Build (x86_64-pc-windows-msvc)`,
      `Package the VS Code extension`, `Write std's documentation site`
      and `Prepare the release` green; `Publish the release` skipped, a
      `v*` tag alone running it. Each build embeds the runtime with TLS;
      the Linux `nova` needs glibc 2.35 at most; each archive holds
      `LICENSE-CDLA-PERMISSIVE-2.0` beside `README.md` and both licences;
      the gzipped runtime payload about 1.07 MB larger (part 4a: +1,071,319
      bytes, the release `nova` +1,260,440); the smoke test, `gate.sh`,
      with its size line, on the three runnable targets; `prepare` writes
      the notes of the workspace's version, 0.5.0, from `CHANGELOG.md`,
      a section this branch leaves as it was (Task 5, Step 4).
    - **Playground:** its graph reaches neither `ring` nor the runtime;
      `nova_playground.wasm` within about 0.1% of `main`'s run at
      `1a332917` (part 4b's ratios, ×1.00087 raw and ×1.00075 gzipped),
      under ADR 0062's limit, 5,000,000 bytes gzipped; Node's depth line
      and the Chromium step as on `main`, hello world's first compile under
      2,000 ms, which the test checks.
    - **Browser:** as before, its servers now linked with the flag: the
      counters, `nova dev`, the router, `ssr.mjs`, `blog.mjs` and the
      release builds with `wasm-opt`, and the Lighthouse gate, a median
      Performance score of at least 95 over three runs on each page it
      measures.
    - **MSRV (1.78):** the workspace's check and `nova-playground`'s
      wasm32 check, each with no warning, `rustls` 0.23.45 with no
      deprecation; the `rust-cache` post step's known cargo 1.78 error (it
      reads a newer manifest's `edition2024`) recorded, not a failure, if
      it appears.
    - **Clippy** on three systems, **Rustfmt** and **VS Code:** green.
63. **GitHub, as it is now:** the main session does every push and GitHub
    action, `gh api` REST only (GraphQL and the porcelain refused): review
    threads and draft state under `repos/{owner}/{repo}/pulls/{n}/ccr/`;
    CI and the Release workflow by `commits/{sha}/check-runs` and the
    actions runs and jobs; a job's log by a read-only helper into
    `$P/exec65b/ci/`; the merge by `gh api -X PUT .../pulls/<n>/merge` with
    `merge_method=rebase` and the full head, after checking `main` has not
    moved; `subscribe_pr_activity` and `send_later` for waiting; a proxy
    403 on a write a denial, told to the user, never worked around. The
    server rewrote a pull request body's last lines once (#157): the body
    is sent once as Task 6 gives it, re-sent once, read back, and the user
    told what it ends with; no loop.
64. **The mutants** (ruling (m), decision 47): 30, spec §5's list as the
    prototype ran it: part 1's two reds, and 43 runs in parts 2 and 3
    (part 2's 24; part 3's 19, seven of part 2's on the trait object,
    seven of part 2's again at the goldens or the differentials, and five
    new), none added since (decision 53 names the four unit tests no
    mutant aims at). Each is a
    throwaway edit run at the last commit by this plan's script, rebuilt
    after applying and after restoring, the tree clean after each, each
    run under a time limit, its process group killed whole on it. By
    task, each with the tests the prototype saw fail:
    - **The link:** M1 the flag left out of S0's `link_cc`
      (`programs_are_linked_without_dead_code`); M2 out of N alone
      (`n_build_answers_as_s0_does_with_clang`, `s1_builds_the_golden_suite`
      and `the_bootstrap_holds_s1_s2_s3`, under `clang-18`).
    - **The runtime:** M3 a verifier that takes any certificate (the two
      tests of decision 53; `http_client_https_failures_runs`, its first
      two lines `200`); M4 the test roots for every peer (its two); M5 the
      test roots never used (18 of the 23 unit tests;
      `http_client_https_runs`, every line `UnknownIssuer`); M6 ALPN not
      set (four unit tests; `http_client_https_runs`, `alpn -`); M7 TLS 1.3
      alone (`a_tls_1_2_only_server_is_answered`; `http_client_https_runs`,
      the TLS 1.2 line "received fatal alert: ProtocolVersion"); M8 a read
      that reads the socket before the session's plaintext; M9 a read that
      does not flush first (at its read's 5 s deadline); M10 a write that
      queues on every poll; M11 close without `close_notify` (four tests);
      M12 a close that waits on the socket (at its test's 20 s bound; its
      test was tightened in part 2, after its first run passed); M13 an end
      without `close_notify` read as the end of the stream (two unit
      tests; `http_client_https_runs`, "to the close, no close_notify:
      200"); M14 the handshake parked without its deadline (the two unit
      tests at their 20 s bound; `http_client_https_failures_runs`'
      silent line, "bounded false", after its server's 15 s hold); M15
      the handshake's deadline floored to the millisecond (the two unit
      tests: spec §5's last slip, caught); M16 a message built with
      `format!` in `tls.rs` (`no_tls_intrinsic_can_panic`); M17 no
      `catch_unwind` around the read step
      (`a_step_made_to_panic_is_a_tls_failure_and_its_entry_is_gone`).
    - **The tables:** M18 `NetTlsHandshake` out of S0's `STD_ONLY`
      (`the_net_builtins_are_std_only`); N's seven: M19 out of
      `BUILTIN_VARIANTS` (`the_selfhost_tests_pass` and the resolution,
      HIR and MIR differentials); M20 out of `BUILTIN_NAMES` (the three
      differentials); M21 in `GLOBAL`, not `STD_ONLY` (the three); M22
      `typeck_call.nova`'s signature wrong (the HIR and MIR differentials,
      N's diagnostics on std, once `hop_to` calls the builtin: nothing
      catches it before Task 3); M23 out of `BUILTIN_LOWERING`
      (`the_selfhost_tests_pass` and the MIR differential); M24 out of
      `RT_FUNC_VARIANTS` (`the_selfhost_tests_pass`, three of N's tests,
      and the MIR differential); M25 `RT_FUNC_SIGNATURES`' entry wrong
      (`the_mir_dumps_agree_on_the_corpus_and_the_cases`).
    - **The client:** M26 `hop_to` skipping the handshake for `https`
      (`http_client_https_runs`, every line `BadResponse`, "the
      response's head is malformed"); M27 `https` to `http` followed
      (`http_client_https_runs`, "Connect cannot connect to
      127.0.0.1:1"); M28 `http` to `https` refused
      (`http_client_https_runs`); M29 the handshake's status 6 read as
      `Tls` (`http_client_https_failures_runs`, the silent line "Tls ...
      the TLS handshake took longer than its deadline"); M30
      `LL_UNREACHABLE` keeping its entry once `hop_to` calls the builtin
      (`every_form_the_emitter_handles_occurs_in_the_compared_ll`,
      "occur, yet LL_UNREACHABLE lists them").
    At the last commit a runtime mutant that reaches the client fails its
    unit tests and the goldens too, and the script runs both and expects
    exactly the tests named; M2 needs `clang-18` and the `--ignored`
    tests; M9, M12 and M14 run to their tests' bounds, under the group's
    `timeout`. The replay's run is in Checked.
65. **The check cost, the playground and the browser tests** (H11, H33;
    ruling (k), decision 45) **(differs from 6.5a's decision 39):** the
    check cost and `selfhost.rs`' base and tip are part 4a's, the base
    beside the tip in one session (ruling (e)), and ADR 0068 §11 keeps
    them; this plan does
    not measure them again, the base's binaries having gone with part
    4a's worktree and this plan working in one tree. Task 6 builds the
    playground (`PGW`) and runs its Node and Chromium tests on the page
    `build.mjs` makes without `wasm-opt`, and the Browser job's `blog.mjs`
    and `ssr.mjs`, whose servers `nova build` now links with the flag;
    their figures go to the ledger (Checked: at the last commit), ADR
    0068 keeping the prototype's.
66. **What no test holds, and what is left to CI:** "443 for `https`"
    (R22: no test can listen on 443, as 6.5a left "80"), and the claims
    Task 4's list names as held in part or by none; IPv6 and TLS over it;
    macOS and Windows (Review Focus 8 and 12); the Release workflow's
    builds, archives and smoke tests (H1); the optimised playground's size
    (no `wasm-opt` here); the package gate (its script fetches); the MSRV
    job's wasm32 check and CI's stable Clippy (decision 58); `ssr.mjs`
    under Playwright 1.56.1, `blog.mjs --release` with `wasm-opt` and the
    Lighthouse gate (decision 62). The playground's Chromium test needs
    the installed browser: if Task 0 finds none, the Playground job's
    Chromium step alone runs it, and the pull request's body says so.
67. **The Browser job's two tests here:** in 6.5a's replay `blog.mjs`
    passed (8 s) and `ssr.mjs` failed at `ssr.mjs:173`, "route.continue:
    Route is already handled!", under Playwright 1.63, as 6.5a's prototype
    found it fail at its base too: the machine's, not the change's. The
    Playwright installed here is 1.63.0, so the same is expected; CI's
    job, pinned to 1.56.1, decides. It then leaves the `ssr-app-server` it
    built running, so Task 6 stops each such server under `$P/exec65b/` by
    its full path, waits until it has ended, and checks none is left. `blog.mjs --release` needs
    `wasm-opt`, not here.
68. **The review and its fixes:** the records come before the review
    (spec §7 as approved), so one fresh read-only reviewer reads the
    branch's diff from `50a3f890`, the spec with its amendment, this plan
    and the records, the Review Focus first. A fix is test first where a
    test can show it; a fix that changes what a record says, or moves a
    line ADR 0068 cites, brings the record and its citations' check up to
    date in the same commit, `6.5b: the review's fixes`, each record
    keeping the day Tasks 4 and 5 gave it; a fix that adds a dated line
    adds its row to `redate.sh`'s history. If the reviewer's report file
    is refused, its final message carries the report.
69. **The pull request:** its title spec §7's, "Phase 6.5b: HTTPS for the
    HTTP client, with rustls"; not a draft (R20); its body as 6.5a's
    (Summary, Changes, Testing, Stability, Phase Gate Criteria), from the
    ledger, naming the spec with its amendment's day, this plan and ADR
    0068, no local path, no person, no model identifier outside its last
    three lines (the Conventions); it says what this
    pull request's CI and the Release workflow run first (decision 66)
    and ends as Task 6 gives it; sent once, re-sent once if the server
    changed its end, read back (decision 63).
70. **The merge:** by rebase, on the user's word, pinned to the head's
    full 40 hex digits, after `git fetch origin main` shows `main` at
    `1a332917`, the spec commit's parent; if it moved, stop and ask the
    user. Never auto-merge. `main`'s new hashes go in the ledger; Task 7
    follows.
71. **The gate** (spec §12), after `main`'s CI and the checks on `main`
    (Task 7), for the user, item by item, from the ledger: merged by
    rebase on their word, CI green on the pull request and on `main`'s
    merged commit; the plan's gate for 6.5 (`docs/phase-6-plan.md:652-654`)
    as it applies to 6.5b (the tests on three systems with no internet,
    against servers the tests start, plain and with a checked-in test
    certificate; the golden suite, the WASM suite and the Browser job;
    `20-STDLIB.md` §6 up to date and ADR 0068); what H1 to H33 add (the
    Release workflow green; the dependencies and the lock as the Tech
    Stack has them; `Tls` with its producers and no new kind; H8's
    defaults and the downgrade refused; the handshake under the one
    deadline; the check cost measured and the Selfhost job within its
    lines or as the user rules; the roots built in; one builtin in S0 and
    N; the flags in both links and sizes recorded for three systems; the
    test roots for loopback peers alone; the certificates as H21 has them;
    `close_notify` as H23 and H27; resumption, TLS 1.3 and 1.2 and ALPN as
    H24 to H26; the CDLA text at the root and in the archive; H31's
    tables); fmt, Clippy, MSRV 1.78 and the package gate; the differential
    on three systems and the bootstrap; ADR 0068 and spec §8's notes
    merged. Then 6.6 waits for the user's word.
72. **The records' size figure** (ruling (i), decision 43): ADR 0068
    §10's departure 9 and the Phase 6 plan's note give the code's size as
    this plan's Tasks 1 to 3 have it, between `50a3f890` and Task 3's
    tree: 3,630 lines added and 173 removed, `tls.rs` 1,847 (732 of
    production and 1,115 of unit tests), `net.rs` 298. As commits, Tasks
    1 to 3 add 3,638 and remove 181, `LL_UNREACHABLE`'s entry and its
    count, which Task 2 adds and Task 3 takes out, counting in both. The
    prototype's net diff, `50a3f890` to `ff8cd349` (H31's tables), added
    3,612 and removed 163 (`git diff --shortstat`), `tls.rs` 1,846, before
    the docs commit's doc-comment lines in `net.rs` and `tls.rs`, which
    ruling (d) folds into Task 2; its five commits, counted one by one,
    add 3,701 and remove 252, the later ones rewriting lines of the
    earlier. The spec's amendment gives the first three figures.
73. **`https_golden`'s times** (ruling (l), decision 46): each run's time
    (`nova run`, `nova build`, the binary, GC stress, `--release`) goes to
    standard error, as part 3 left it for the plan to keep or drop; kept,
    since it is how a run shows a golden nearing spec §6 item 3's 20 s
    under GC stress, and libtest prints it only for a failing test or
    under `--nocapture`.

### Before Task 0: the plan's commit and the user's answer (the main session's step)

The main session does this itself, before any task runs; it is no
subagent's step.

- [ ] **Step 1: This plan's commit** (decision 59), on
  `claude/loving-archimedes-frtf5q-65b` at `50a3f890`, `git status --short`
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
  git checkout claude/loving-archimedes-frtf5q-65b
  git rev-parse --short=8 HEAD; git log --oneline -1
  ```

  Expected: nothing; the checkout; `50a3f890` and `50a3f890 docs: the
  Phase 6.5b spec is approved`. Another head, or a tree that is not
  clean: stop, and nothing is committed. Then the message:

```sh
mkdir -p "$P/exec65b"
cat > "$P/exec65b/msg-65b-plan.txt" <<'EOF'
Plan Phase 6.5b: HTTPS for the HTTP client, and the spec's dated amendment

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  Then, each a command of its own (the plan's and the amendment's drafts
  are the main session's, in `$P/plan65b/`. The plan committed is
  `$P/plan65b/plan-inlined.md`, not `plan-draft.md`, whose eight patch
  blocks each hold a one-line placeholder: before this step the main
  session writes `plan-inlined.md` from the draft, each placeholder line
  replaced by its patch's text, `$P/split65b2/patches/<name>.patch`, and
  checks that the env file's `block` takes each patch out of it byte for
  byte, so that the committed plan holds no placeholder. `cp` copies the
  plan byte for byte; the amendment's draft heading reads `## Amendment
  (2026-12-..)`, which the `sed` matches with its dots):

  ```sh
  mkdir -p docs/superpowers/plans; cp "$P/plan65b/plan-inlined.md" docs/superpowers/plans/2026-12-12-phase-6-5b-https-for-the-http-client.md
  sed -n '1p' "$P/plan65b/spec-amendment.md"
  { printf '\n'; sed "1s/^## Amendment ([0-9.-]*)$/## Amendment ($(date -u +%F))/" "$P/plan65b/spec-amendment.md"; } >> docs/superpowers/specs/2026-12-11-phase-6-5b-https-for-the-http-client-design.md
  grep -c "^## Amendment ($(date -u +%F))$" docs/superpowers/specs/2026-12-11-phase-6-5b-https-for-the-http-client-design.md
  git add docs/superpowers; git status --short
  git commit -F "$P/exec65b/msg-65b-plan.txt"
  TZ=UTC git log -1 --date=format-local:%Y-%m-%d --format=%ad; sed -n 's/^## Amendment (\([0-9-]*\))$/\1/p' docs/superpowers/specs/2026-12-11-phase-6-5b-https-for-the-http-client-design.md
  ```

  Expected: `## Amendment (2026-12-..)`; then `1`; `A` the plan and `M`
  the spec, alone; the commit; then the same day twice (the commit's and
  the heading's). **If the day turned between the heading and the
  commit** (the two days differ), the heading takes the commit's own day,
  which an amend keeps, and the commit is amended, before Task 0, each a
  command of its own. The `sed` rewrites the one heading in place;
  running the append again would add a second amendment:

  ```sh
  sed -i "s/^## Amendment ([0-9]\{4\}-[0-9][0-9]-[0-9][0-9])$/## Amendment ($(TZ=UTC git log -1 --date=format-local:%Y-%m-%d --format=%ad))/" docs/superpowers/specs/2026-12-11-phase-6-5b-https-for-the-http-client-design.md
  git add docs/superpowers; git status --short
  git commit --amend -F "$P/exec65b/msg-65b-plan.txt"
  git status --short; grep -c '^## Amendment (' docs/superpowers/specs/2026-12-11-phase-6-5b-https-for-the-http-client-design.md
  TZ=UTC git log -1 --date=format-local:%Y-%m-%d --format=%ad; sed -n 's/^## Amendment (\([0-9-]*\))$/\1/p' docs/superpowers/specs/2026-12-11-phase-6-5b-https-for-the-http-client-design.md
  ```

  Expected: nothing; `M` the spec alone; the amended commit, its `Date:`
  the first commit's; nothing and `1` (one amendment); then the commit's
  day twice.
- [ ] **Step 2: One question.** The main session asks the user how to
  execute this plan: subagent-driven, which its header recommends, or
  inline. Nothing starts until the user has answered. The answer goes in
  the ledger (Task 0, Step 5).

### Task 0: The baseline

**Files:** none in the repository. `$P/env65b-exec.sh`, `$P/exec65b/`,
`$P/ledger-65b.md`.

- [ ] **Step 1: The env file, and the disk's script.** Write
  `$P/env65b-exec.sh` with the Conventions' text, `P` and the
  repository's path filled in; `bash -n` it; then, in every tool call
  from here on, `source "$P/env65b-exec.sh"` first. It prints nothing;
  `grep nova-limit /proc/self/cgroup` prints `N:pids:/nova-limit`. Then
  `dedup.py`, 6.5a's, its directory this plan's, which the disk check
  calls for when `S`'s third run would start under 9,050 MiB; still under
  9,000 after it, the run does not start: stop and ask the main session
  (Global Constraints):

```sh
cat > "$P/exec65b/dedup.py" <<'NOVA_65B_EOF'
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
$EXEC/logs/dedup.log ($EXEC is $P/exec65b unless set); it prints how many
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
EXEC = os.environ.get("EXEC", f"{P}/exec65b")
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
NOVA_65B_EOF
```

- [ ] **Step 2: The branch, the tools and the disk.** Each a command of
  its own: `git log --oneline -2` shows this plan's commit on `50a3f890`;
  `git status --short` prints nothing; `rustup toolchain list` lists
  `stable-x86_64-unknown-linux-gnu` and `1.78-x86_64-unknown-linux-gnu`,
  and no `1.78.0` (decision 34); `rustup target list --installed` lists
  `wasm32-unknown-unknown` and `x86_64-unknown-linux-gnu` (H33); `rustc
  -V` is 1.97 (`rustc 1.97.0 (2d8144b78 2026-07-07)` on 2026-12-12) and
  `RUSTUP_TOOLCHAIN=1.78 rustc -V` is 1.78 (`rustc 1.78.0 (9b00956e5
  2024-04-29)`); `node -v` is v22 (v22.23.5); `clang-18 --version` is 18
  (18.1.3); `grep -m1 '"version"'
  /opt/node-tools/node_modules/playwright/package.json` prints 1.63.0, for
  Task 6's browser tests; `echo
  "PLAYWRIGHT_BROWSERS_PATH=${PLAYWRIGHT_BROWSERS_PATH:-unset}"; ls -d
  "${PLAYWRIGHT_BROWSERS_PATH:-/opt/pw-browsers}"/chromium*-[0-9]*`
  prints where Playwright's browsers are and its Chromium there
  (`/opt/pw-browsers`, with `chromium-1243` and
  `chromium_headless_shell-1243`, on 2026-12-12), each recorded in the
  ledger (Step 5); with none there, Task 6's browser tests do not run here
  and CI alone runs them; `command -v wasm-opt` prints nothing (decision
  66); `sha256sum Cargo.lock` prints
  `523a0c5bcb3c8043350aa12aceac2d31443474245c39fb7648deff461c810e97`;
  `nproc` prints 4. The disk check, the log's first line: `dfchk "Task 0
  Step 2, the start"`. Expected: at least 6,451 MiB (35,284 on
  2026-12-12, the replay's 32,975; decision 60).
- [ ] **Step 3: The build.** Each a command of its own:

  ```sh
  dfchk "Task 0 Step 3, before the baseline's build"
  cargo build --locked --workspace
  cargo test --locked --workspace --no-run
  dfchk "Task 0 Step 3, after the build"
  ```

  Expected: each build `Finished`, with no warning; each reading at least
  6,451 MiB.
- [ ] **Step 4: The suite at the base.** `S` in three runs (prefix `s0`),
  then `SH > "$P/exec65b/sh-0.txt" 2>&1` with its build, each as the
  Conventions' block writes it, with this step's labels. Expected, as
  the replay ran it at `50a3f890` on this machine (2026-12-12): `1347 1
  8` (208.5 s), `2 0 0` (2.3 s) and `1599 0 1` (376.5 s): `2948 1 9 117`,
  the IPv6 test the one failure; `SH`: `73 passed; 0 failed; 3
  ignored`, `finished in` about 260 s (261.02 s; 164.9 s in part 1's
  session and 229 to 237 s in part 4a's: a time is a record, not a
  check); the replay read 32,977 MiB before each of `S`'s runs, 30,488
  right after the third, its lowest, and 32,884 right after `SH`.
  No `dedup.py` before the third run is expected (decision 60); the
  Conventions' rule holds if the disk reads under 9,050. Then
  `cleantmp`.
- [ ] **Step 5: The ledger.** Start `$P/ledger-65b.md` with the date, the
  branch's head, the toolchains (`rustc -V` of stable and of 1.78, and
  the stable's targets), `node -v`, `clang-18 --version`'s first line,
  Playwright's version, its browsers' directory and its Chromium (Step
  2), the lock's sha256, the CPUs (`nproc`), the disk, Steps 3 and 4's
  figures, and the execution style the user chose.

### Task 1: The link, in S0 and N

**Files:** modify `crates/nova-cli/tests/run_tests.rs`
(`programs_are_linked_without_dead_code`, `#[cfg(unix)]`, after
`build_hello_world_standalone`), `crates/nova-driver/src/link.rs`
(`link_cc`'s last argument, `-Wl,-dead_strip` on macOS and
`-Wl,--gc-sections` otherwise, and `link_msvc`'s doc on `/OPT:REF`),
`selfhost/src/driver.nova` (`compile_and_link`'s line and
`dead_code_flag`, by `uname -s`) and `.github/scripts/gate.sh` (the size
line, its header's sentence). No manifest, lock or workflow line.

- [ ] **Step 1: The tests.** `patch_block t1-tests` (the block below),
  then `git status --short`. Expected: nothing from `patch_block`; ` M
  crates/nova-cli/tests/run_tests.rs` alone.

<!-- patch t1-tests -->
````diff
diff --git a/crates/nova-cli/tests/run_tests.rs b/crates/nova-cli/tests/run_tests.rs
index 4e004174..85bcf7ca 100644
--- a/crates/nova-cli/tests/run_tests.rs
+++ b/crates/nova-cli/tests/run_tests.rs
@@ -2015,6 +2015,57 @@ fn build_hello_world_standalone() {
     assert_eq!(out, "Hello, World!\n");
 }
 
+/// Every native program is linked without the code it never reaches (6.5b
+/// spec §3.6, H19): `nova build` gives `cc` `-Wl,--gc-sections` on Linux
+/// and `-Wl,-dead_strip` on macOS, after `-lm`. `CC` is a `cc` that writes
+/// its arguments, one a line, to `cc-args.txt` in its working directory and
+/// then links with them, as `selfhost.rs`'s `CC_ARGS` does; hello world,
+/// built so, must still run. Unix only: Windows links with `link.exe`,
+/// which leaves unreferenced functions out by default when, as here, no
+/// `/DEBUG` is given.
+#[cfg(unix)]
+#[test]
+fn programs_are_linked_without_dead_code() {
+    use std::os::unix::fs::PermissionsExt;
+    let dir = std::env::temp_dir().join("nova-linked-without-dead-code");
+    let _ = std::fs::remove_dir_all(&dir);
+    std::fs::create_dir_all(&dir).expect("a directory");
+    let cc = dir.join("cc-args");
+    std::fs::write(
+        &cc,
+        "#!/bin/sh\nprintf '%s\\n' \"$@\" > cc-args.txt\nexec cc \"$@\"\n",
+    )
+    .expect("write cc-args");
+    std::fs::set_permissions(&cc, std::fs::Permissions::from_mode(0o755))
+        .expect("make cc-args executable");
+    let exe = dir.join("hello");
+    nova()
+        .current_dir(&dir)
+        .env("CC", &cc)
+        .arg("build")
+        .arg(repo_root().join("examples/01-hello-world/src/main.nova"))
+        .arg("-o")
+        .arg(&exe)
+        .assert()
+        .success();
+    let args = std::fs::read_to_string(dir.join("cc-args.txt")).expect("cc's arguments");
+    let args: Vec<&str> = args.lines().collect();
+    let flag = if cfg!(target_os = "macos") {
+        "-Wl,-dead_strip"
+    } else {
+        "-Wl,--gc-sections"
+    };
+    assert!(
+        args.ends_with(&["-lpthread", "-ldl", "-lm", flag]),
+        "cc's arguments end with {flag} after -lm: {args:?}"
+    );
+    Command::new(&exe)
+        .assert()
+        .success()
+        .stdout("Hello, World!\n");
+    let _ = std::fs::remove_dir_all(&dir);
+}
+
 #[test]
 fn build_match_enum_standalone() {
     let out = build_and_run("tests/runtime/match_enum.nova", "match_enum");
````

- [ ] **Step 2: Their failure.** Each a command of its own:

  ```sh
  dfchk "Task 1 Step 2, before the build"
  cargo build --locked --workspace
  cargo test --locked --workspace --no-run > "$P/exec65b/t1-fail.txt" 2>&1; echo "exit $?"; grep -c '^warning\|^error' "$P/exec65b/t1-fail.txt"
  cleantmp; dfchk "Task 1 Step 2, before the test"
  S --test run_tests -- --exact programs_are_linked_without_dead_code > "$P/exec65b/t1-red.txt" 2>&1; echo "exit $?"
  grep '^test result\|^test .* FAILED$' "$P/exec65b/t1-red.txt"
  grep -o "cc's arguments end with -Wl,--gc-sections after -lm: .*\"-lm\"\]" "$P/exec65b/t1-red.txt" | sed 's/: \[.*\("-lpthread"\)/: [..., \1/'
  ```

  Expected: the build `Finished`, no warning (std, the driver and N are
  `50a3f890`'s); `exit 0` and `0`; then `exit 101`, `test
  programs_are_linked_without_dead_code ... FAILED` and `test result:
  FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 380 filtered out`
  (0.41 s, the replay's on this machine), and

  ```
  cc's arguments end with -Wl,--gc-sections after -lm: [..., "-lpthread", "-ldl", "-lm"]
  ```

  (`run_tests.rs:2058`): S0's `cc` line ends at `-lm`. N's half has no
  test of its own: the cc probe, `s1_builds_the_golden_suite` and the
  bootstrap compare N's link with S0's, so they pass with neither flag in
  and fail with S0's alone, which M2 shows at the last commit (decision
  53). The replay printed each line as here, the run first compiling
  `nova-cli` for 2.47 s (Conventions, "The build"), and read 32,977 MiB
  before the build and 32,976 before the test. Then `cleantmp`.
- [ ] **Step 3: The code.** `patch_block t1-code` (the block below), then
  `git status --short`. Expected: nothing; then four ` M` lines, the test
  file and the three above.

<!-- patch t1-code -->
````diff
diff --git a/.github/scripts/gate.sh b/.github/scripts/gate.sh
index 2b9bb06f..071679a9 100644
--- a/.github/scripts/gate.sh
+++ b/.github/scripts/gate.sh
@@ -10,7 +10,8 @@
 # (and the `package.json` that makes the shim a module to Node), the module
 # begins with WASM's magic number, and, where `node` is on PATH, the shim
 # run under Node prints what the native build prints. With --node that run
-# is required, and a PATH without `node` fails the gate. Its callers, each
+# is required, and a PATH without `node` fails the gate. Since 6.5b it also
+# prints the size of the program `nova build` wrote. Its callers, each
 # on runners that have `node`: CI's `install` job, with --node;
 # package-gate.sh, which CI's `package` job and publish-crates.yml run,
 # with --node; release.yml's smoke test, with --node; and the Release gate
@@ -77,6 +78,15 @@ if [ "$built" != "Hello, Nova!" ]; then
   echo "gate: the program nova build wrote printed '$built'" >&2
   exit 1
 fi
+# Its size, for each system's log to keep (6.5b, spec
+# docs/superpowers/specs/2026-12-11-phase-6-5b-https-for-the-http-client-design.md
+# §4, R19): how much of the runtime a program links shows in it. Windows
+# names it demo.exe.
+program=./target/debug/demo
+if [ -f "$program.exe" ]; then
+  program=$program.exe
+fi
+echo "gate: the program nova build wrote is $(wc -c < "$program" | tr -d ' ') bytes"
 
 "$nova" build --target wasm
 for file in index.html app.js app.wasm manifest.json package.json; do
diff --git a/crates/nova-driver/src/link.rs b/crates/nova-driver/src/link.rs
index c896feff..eecf9f6a 100644
--- a/crates/nova-driver/src/link.rs
+++ b/crates/nova-driver/src/link.rs
@@ -163,6 +163,9 @@ const MSVC_LIBS: [&str; 9] = [
     "synchronization.lib",
 ];
 
+/// Windows: `link.exe`. Without `/DEBUG`, which this does not give, it
+/// applies `/OPT:REF` by default, and so leaves out the functions nothing
+/// refers to, as `link_cc`'s last argument does on Unix (6.5b spec §3.6).
 #[cfg(windows)]
 fn link_msvc(object: &Path, runtime: &Path, output: &Path) -> Result<()> {
     let target = match std::env::consts::ARCH {
@@ -192,14 +195,28 @@ fn link_msvc(_object: &Path, _runtime: &Path, _output: &Path) -> Result<()> {
 }
 
 /// Unix-likes: drive the system C compiler as the linker front-end.
+///
+/// The last argument lets the linker leave out every section that nothing
+/// reachable from the program's entry refers to (6.5b spec §3.6, H19), as
+/// `rustc` links its own executables: `-Wl,-dead_strip` on macOS and
+/// `-Wl,--gc-sections` on Linux, the one other Unix this links for. So a
+/// program carries the parts of the runtime it calls, not the whole
+/// archive. N's `compile_and_link` (`selfhost/src/driver.nova`) gives `cc`
+/// the same line.
 fn link_cc(object: &Path, runtime: &Path, output: &Path) -> Result<()> {
     let cc = std::env::var("CC").unwrap_or_else(|_| "cc".to_string());
+    let dead_code = if cfg!(target_os = "macos") {
+        "-Wl,-dead_strip"
+    } else {
+        "-Wl,--gc-sections"
+    };
     let mut cmd = Command::new(cc);
     cmd.arg("-o")
         .arg(output)
         .arg(object)
         .arg(runtime)
-        .args(["-lpthread", "-ldl", "-lm"]);
+        .args(["-lpthread", "-ldl", "-lm"])
+        .arg(dead_code);
     run_linker(cmd)
 }
 
diff --git a/selfhost/src/driver.nova b/selfhost/src/driver.nova
index 8c83a2d2..4a861e83 100644
--- a/selfhost/src/driver.nova
+++ b/selfhost/src/driver.nova
@@ -527,15 +527,35 @@ pub fn intermediate(output: String, ext: String) -> String {
 // `compile_ir_to_object` and `link_executable` run them: `clang -O2 -c LL
 // -o OBJ`, `$NOVA_CLANG` or `clang`, when it can be spawned; then the
 // runtime, looked for only now, as S0 does; then `$CC` or `cc`, `-o OUT
-// OBJ RUNTIME -lpthread -ldl -lm`. The causes of the first failure, in
-// S0's words.
+// OBJ RUNTIME -lpthread -ldl -lm` and the flag that leaves out the code
+// the program never reaches (`dead_code_flag`). The causes of the first
+// failure, in S0's words.
 async fn compile_and_link(ll: String, obj: String, out: String) -> Result<(), [String]> {
     let clang = env_or("NOVA_CLANG", "clang")
     if !tool_available(clang) { return Err([NO_TOOLCHAIN]) }
     run_tool(clang, ["-O2", "-c", ll, "-o", obj], "clang", "clang")?
     let runtime = find_runtime().await?
     let cc = env_or("CC", "cc")
-    run_tool(cc, ["-o", out, obj, runtime, "-lpthread", "-ldl", "-lm"], "linker", "linking")
+    let dead_code = dead_code_flag()
+    run_tool(
+        cc,
+        ["-o", out, obj, runtime, "-lpthread", "-ldl", "-lm", dead_code],
+        "linker",
+        "linking",
+    )
+}
+
+// The flag that lets the linker leave out every section nothing reachable
+// refers to, as S0's `link_cc` gives it (6.5b spec §3.6, H19, H29). N has
+// no `cfg`, so it runs `uname -s`, once a build: `-Wl,-dead_strip` when it
+// prints `Darwin`, and `-Wl,--gc-sections` otherwise, on Linux and when
+// `uname` cannot run or fails.
+fn dead_code_flag() -> String {
+    let system = match run("uname", ["-s"]) {
+        Ok(output) => if output.status == 0 { tool_text(output.stdout).trim() } else { "" }
+        Err(_) => ""
+    }
+    if system == "Darwin" { "-Wl,-dead_strip" } else { "-Wl,--gc-sections" }
 }
 
 // The variable `name`'s value, or `fallback` when it is not set
````

- [ ] **Step 4: The green.** The build (Conventions), each a command of
  its own, with this step's labels; `S` in three runs (prefix `s1`) and
  `SH > "$P/exec65b/sh-1.txt" 2>&1` with its build, as the Conventions'
  blocks write them; CI's `clang-18` command into
  `"$P/exec65b/clang-1.txt"` and the release walk into
  `"$P/exec65b/release-1.txt"`, as the Conventions write them, each with
  its disk check; then the
  checks (Conventions, "Each task"), each a command of its own:

  ```sh
  grep -c '^test programs_are_linked_without_dead_code ... ok$' "$P/exec65b/s1-c.txt"
  cargo fmt --all -- --check
  dfchk "Task 1 Step 4, before clippy"
  cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
  dfchk "Task 1 Step 4, before the selfhost clippy"
  cargo clippy --locked --workspace --all-features --test selfhost -- -D warnings
  ./target/debug/nova fmt --check std examples selfhost; echo "exit $?"
  sha256sum Cargo.lock
  git status --short | grep -c 'snap.new'
  ```

  Expected: each build `Finished`, no warning; `S` `2949 1 9 117`, its
  runs `1347 1 8`, `2 0 0` and `1600 0 1` (129.9, 6.7 and 268.2 s, the
  replay's on this machine), `0` from the selfhost count, the IPv6 test
  the one failure; `SH` `73 passed; 0 failed; 3 ignored` (167.79 s); the
  `clang-18` command `test result: ok. 3 passed`, `s1
  golden: 164 passed, 9 excluded, ...` and `bootstrap: S1 == S2 == S3,
  12005848 bytes each; N's .ll the same from S0, S1 and S2, 13041229
  bytes` (with the debug runtime, 91.7 s; `1a332917` had 14,887,040 and
  13,035,726: the flag and N's `uname`); `release golden: 164 passed, 9
  excluded, ...` (24.9 s); then `1` (the new test passes); `cargo
  fmt` and `nova fmt` print nothing, `exit 0`; each Clippy command
  `Finished`, no warning; the lock's
  `523a0c5bcb3c8043350aa12aceac2d31443474245c39fb7648deff461c810e97`,
  unchanged; `0` (no `.snap.new`). The replay printed each line as here,
  with `bootstrap: S1 by S0 13.99 s`; the selfhost build compiled
  `nova-cli` (10.87 s), and the release walk compiled it again first
  (2.84 s; Conventions, "The build"); it read 32,974 to 32,975 MiB before
  each of `S`'s runs, 30,779 right after the third and 32,887 right after
  `SH`. It ran this step on 2026-12-13, again from its build, a first run
  having been stopped in `S`'s third run (decision 50). Then
  `cleantmp`.
- [ ] **Step 5: Commit.** The message:

```sh
cat > "$P/exec65b/msg-65b-t1.txt" <<'EOF'
driver: link programs without the code they never reach, in S0 and N

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  Then `git add -A`; `git status --short` lists 4 `M` (the files above);
  `git commit -F "$P/exec65b/msg-65b-t1.txt"`; then `git diff --stat
  958744a7 HEAD -- . ':(exclude)docs/superpowers'`, which prints nothing:
  the split's tree, but for `docs/superpowers`, where this plan and the
  spec's amendment are the branch's own.

### Task 2: The runtime: rustls and webpki-roots, TLS sessions in the socket table, and net_tls_handshake in S0's and N's tables

**Files:** create `crates/nova-runtime/src/tls.rs` (the configurations,
`TlsSock` and the `TlsSession` trait, the steps, the handshake's future
and `nova_rt_net_tls_handshake_future`, the test roots, 23 unit tests in
its own `#[cfg(test)]` module), `LICENSE-CDLA-PERMISSIVE-2.0` (the
`webpki-roots` crate's `LICENSE`, byte for byte), `tests/tls/` (`gen.sh`,
`ca.pem`, `server.pem` and `server-key.pem`, `wrong-name.pem` and its
key, `other-ca.pem`, `untrusted.pem` and its key, `expired.pem` and its
key: eleven files) and the harvested case
`crates/nova-cli/tests/selfhost/cases/check/check__no_std_only_builtin_is_callable_from_user_code_103.nova`;
modify `Cargo.toml` (H31's three tables), `Cargo.lock` (Tech Stack),
`crates/nova-runtime/Cargo.toml` (the two pins), `.gitattributes` (`*.pem
text eol=lf`), `.github/workflows/release.yml` (the pack step),
`crates/nova-runtime/src/net.rs` (`Sock::Tls`, `with_tls`, `start_tls`,
the dispatch in `try_read`, `try_write` and close, `WRITE_SLOT_QUEUED`,
`ReadStep::WouldBlock`'s interest, and its tests' new forms), `task.rs`
(`stage_io_park`'s sites), `lib.rs` (the module and the symbol), S0's
places (`crates/nova-resolver/src/lib.rs`: the variant, its name,
`STD_ONLY`'s 103rd, appended, and the net roster test;
`crates/nova-typeck/src/check.rs`: the signature and its tests;
`crates/nova-mir/src/lib.rs` and `lower.rs`: `RtFunc::NetTlsHandshake`,
its symbol, `(I64, Ptr, I64) -> Ptr`), N's seven tables
(`selfhost/src/builtins.nova`, `typeck_call.nova`, `lower_call.nova`,
`mir.nova`) and its pinned count in `mir_tests.nova`, 113 to 114,
`crates/nova-cli/tests/selfhost.rs` (`LL_UNREACHABLE` 7 to 8), the
reserved-word case
`cases/resolve/resolver__no_std_only_builtin_is_a_reserved_word.nova`
(line 104) and `crates/nova-cli/tests/install_scripts.rs` (`pack` copies
the CDLA text). The tests block holds the test half (decision 52): the
certificates, the cases, the test files and the test modules' hunks; the
code block the rest, `tls.rs` whole with its unit tests among it.

- [ ] **Step 1: The tests.** `patch_block t2-tests` (the block below),
  then `git status --short` and `sha256sum Cargo.lock`. Expected: nothing
  from `patch_block`; seven ` M` lines (`install_scripts.rs`,
  `selfhost.rs`, the reserved-word case, the resolver's and the type
  checker's `lib.rs` and `check.rs`, `net.rs`, `mir_tests.nova`) and two
  `??` (the harvested case and `tests/tls/`); the lock's
  `523a0c5bcb3c8043350aa12aceac2d31443474245c39fb7648deff461c810e97`.

<!-- patch t2-tests -->
````diff
diff --git a/crates/nova-cli/tests/install_scripts.rs b/crates/nova-cli/tests/install_scripts.rs
index d8d5ae82..a44b3e0d 100644
--- a/crates/nova-cli/tests/install_scripts.rs
+++ b/crates/nova-cli/tests/install_scripts.rs
@@ -146,15 +146,22 @@ const NOT_A_PROGRAM: &[u8] = b"\x7fELF\x02\x01\x01\0\0\0\0\0\0\0\0\0 not a nova\
 
 /// Pack release `version`'s archive for `target` in `dir` as release.yml
 /// does: one directory, `nova-<version>-<target>`, holding `binary` as
-/// `nova` (or `nova.exe`), `README.md` and both licences; `tar -czf` on
-/// Unix and `Compress-Archive` on Windows. Returns the archive's path. The
-/// packed directory is removed, as each copy of a debug `nova` is large.
+/// `nova` (or `nova.exe`), `README.md`, both licences and
+/// `LICENSE-CDLA-PERMISSIVE-2.0`, the agreement of the root certificates
+/// `nova` carries; `tar -czf` on Unix and `Compress-Archive` on Windows.
+/// Returns the archive's path. The packed directory is removed, as each
+/// copy of a debug `nova` is large.
 fn pack(dir: &Path, version: &str, target: &str, binary: &Path) -> PathBuf {
     let name = format!("nova-{version}-{target}");
     let stage = dir.join(format!("stage-{version}"));
     let inner = stage.join(&name);
     std::fs::create_dir_all(&inner).expect("create the archive's directory");
-    for file in ["README.md", "LICENSE-MIT", "LICENSE-APACHE"] {
+    for file in [
+        "README.md",
+        "LICENSE-MIT",
+        "LICENSE-APACHE",
+        "LICENSE-CDLA-PERMISSIVE-2.0",
+    ] {
         std::fs::copy(repo().join(file), inner.join(file)).expect("copy a release file");
     }
     std::fs::copy(binary, inner.join(format!("nova{EXE_SUFFIX}"))).expect("copy nova");
diff --git a/crates/nova-cli/tests/selfhost.rs b/crates/nova-cli/tests/selfhost.rs
index a7811c92..b6279825 100644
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
+        "call @nova_rt_net_tls_handshake_future",
+        "NetTlsHandshake: no std code calls it before the client's HTTPS, and a program's call is \
+         E0001; this entry goes when the client's goldens reach it, which the `reached` check \
+         below enforces",
+    ),
 ];
 
 /// Every form the emitter handles (5.5a, spec §6.3), as
diff --git a/crates/nova-cli/tests/selfhost/cases/check/check__no_std_only_builtin_is_callable_from_user_code_103.nova b/crates/nova-cli/tests/selfhost/cases/check/check__no_std_only_builtin_is_callable_from_user_code_103.nova
new file mode 100644
index 00000000..ba1554f0
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/check/check__no_std_only_builtin_is_callable_from_user_code_103.nova
@@ -0,0 +1 @@
+fn main() { net_tls_handshake() }
\ No newline at end of file
diff --git a/crates/nova-cli/tests/selfhost/cases/resolve/resolver__no_std_only_builtin_is_a_reserved_word.nova b/crates/nova-cli/tests/selfhost/cases/resolve/resolver__no_std_only_builtin_is_a_reserved_word.nova
index 8ad9aa35..d88b2b6b 100644
--- a/crates/nova-cli/tests/selfhost/cases/resolve/resolver__no_std_only_builtin_is_a_reserved_word.nova
+++ b/crates/nova-cli/tests/selfhost/cases/resolve/resolver__no_std_only_builtin_is_a_reserved_word.nova
@@ -101,3 +101,4 @@ fn router_state_load(a: Int, b: Int) -> Int { a + b }
 fn router_state_store(a: Int, b: Int) -> Int { a + b }
 fn net_connect_timeout(a: Int, b: Int) -> Int { a + b }
 fn http_parse_response(a: Int, b: Int) -> Int { a + b }
+fn net_tls_handshake(a: Int, b: Int) -> Int { a + b }
diff --git a/crates/nova-resolver/src/lib.rs b/crates/nova-resolver/src/lib.rs
index 7a091c8e..ca210fc2 100644
--- a/crates/nova-resolver/src/lib.rs
+++ b/crates/nova-resolver/src/lib.rs
@@ -5076,7 +5076,8 @@ mod tests {
     /// The list grows with the module, and has grown three times while
     /// `std/net` gained its listener: `NetListen` joined the original five,
     /// then `NetLocalPort`, then `NetAccept`; 6.5a added `NetConnectTimeout`,
-    /// the HTTP client's connect. This test is the reason a new net
+    /// the HTTP client's connect, and 6.5b `NetTlsHandshake`, its HTTPS
+    /// handshake. This test is the reason a new net
     /// builtin cannot be
     /// added to the enum and left out of `STD_ONLY` without a named failure --
     /// provided whoever adds it also adds it *here*, which no compiler
@@ -5103,6 +5104,7 @@ mod tests {
             Builtin::NetLocalPort,
             Builtin::NetAccept,
             Builtin::NetConnectTimeout,
+            Builtin::NetTlsHandshake,
         ] {
             assert!(
                 Builtin::STD_ONLY.contains(&b),
diff --git a/crates/nova-runtime/src/net.rs b/crates/nova-runtime/src/net.rs
index bf727ac9..f4d0ef40 100644
--- a/crates/nova-runtime/src/net.rs
+++ b/crates/nova-runtime/src/net.rs
@@ -2298,7 +2298,7 @@ mod tests {
     /// returns, so it has no precondition left to lose.
     fn fill_send_buffer_until_would_block_for_test(fd: i64, chunk: &[u8]) {
         for _ in 0..256 {
-            match try_write(fd, chunk) {
+            match try_write(fd, chunk, &mut -1) {
                 WriteStep::Done(status) => {
                     assert_eq!(status, OK, "a write that is not WouldBlock must succeed")
                 }
@@ -3936,7 +3936,10 @@ mod tests {
             "and must not answer as a listener -- one table, two variants"
         );
         assert!(
-            matches!(try_read(accepted_fd, 1), ReadStep::WouldBlock(_)),
+            matches!(
+                try_read(accepted_fd, 1),
+                ReadStep::WouldBlock(_, Interest::Read)
+            ),
             "the accepted stream must be non-blocking: nothing has been \
              written to it, so a read must report would-block rather than \
              waiting for a byte"
@@ -4098,8 +4101,8 @@ mod tests {
         assert_eq!(
             crate::gc::object_info(state),
             Some((WRITE_STATE_SIZE, true)),
-            "the state object must be the ABI minimum plus the two temp \
-             slots holding fd and the bytes pointer, scanned"
+            "the state object must be the ABI minimum plus the three temp \
+             slots holding fd, the bytes pointer and the count queued, scanned"
         );
         let poll = unsafe {
             (fut as *mut usize)
diff --git a/crates/nova-typeck/src/check.rs b/crates/nova-typeck/src/check.rs
index 471a6d22..eff7f92b 100644
--- a/crates/nova-typeck/src/check.rs
+++ b/crates/nova-typeck/src/check.rs
@@ -17630,6 +17630,15 @@ mod tests {
                      connect in `std/http` (6.5a); no std code calls it before \
                      the client lands",
                 ),
+                Builtin::NetTlsHandshake => (
+                    (
+                        vec![Ty::Int, Ty::String, Ty::Int],
+                        Ty::Future(Box::new(Ty::Int)),
+                    ),
+                    "`net_tls_handshake(conn.fd, u.host, left).await` in \
+                     `std/http`'s `hop_to` (6.5b); no std code calls it before \
+                     the client's HTTPS lands",
+                ),
                 Builtin::BytesLen => (
                     (vec![Ty::Bytes], Ty::Int),
                     "`bytes_len(self)` in `Bytes::len`",
diff --git a/selfhost/src/mir_tests.nova b/selfhost/src/mir_tests.nova
index 72cca872..e108e639 100644
--- a/selfhost/src/mir_tests.nova
+++ b/selfhost/src/mir_tests.nova
@@ -60,7 +60,7 @@ fn mangle_ty_gives_each_type_its_code() {
 
 @test
 fn the_lowerings_runtime_functions_are_named_as_s0_names_them() {
-    assert(RT_FUNC_VARIANTS.len() == 113, "${RT_FUNC_VARIANTS.len()} runtime functions")
+    assert(RT_FUNC_VARIANTS.len() == 114, "${RT_FUNC_VARIANTS.len()} runtime functions")
     let named = [
         (RT_STR_CONCAT, "StrConcat"),
         (RT_STR_CONCAT_N, "StrConcatN"),
diff --git a/tests/tls/ca.pem b/tests/tls/ca.pem
new file mode 100644
index 00000000..054d1373
--- /dev/null
+++ b/tests/tls/ca.pem
@@ -0,0 +1,11 @@
+-----BEGIN CERTIFICATE-----
+MIIBpjCCAUygAwIBAgIUOU5P4ygp58z7Vm4FN0gf4X3FVCgwCgYIKoZIzj0EAwIw
+MDEuMCwGA1UEAwwlTm92YSB0ZXN0IENBIChwdWJsaWMga2V5LCB0ZXN0cyBvbmx5
+KTAgFw0yNjEyMTIwMDA1MzNaGA8yMTI2MTExODAwMDUzM1owMDEuMCwGA1UEAwwl
+Tm92YSB0ZXN0IENBIChwdWJsaWMga2V5LCB0ZXN0cyBvbmx5KTBZMBMGByqGSM49
+AgEGCCqGSM49AwEHA0IABMkDP5hyIEiT1oQQZ2NNrSJrUEwAyVW7RLntW5f7UsYy
+WCNt2X4SgWr5EAOo8g8SlSGkxJVkKznqWoH0DLTX7fajQjBAMA8GA1UdEwEB/wQF
+MAMBAf8wDgYDVR0PAQH/BAQDAgEGMB0GA1UdDgQWBBQW+ksuudIwTiOftUVzWQel
+s1+5DDAKBggqhkjOPQQDAgNIADBFAiAN7Z1t7HDmi8ZEEbYO5AHG1H1qi9GrjICQ
+7zzOzTrSdAIhANEV6KCIWWblE29eUpd8/6aBnPb5HiCi0SviA4Sx7edb
+-----END CERTIFICATE-----
diff --git a/tests/tls/expired-key.pem b/tests/tls/expired-key.pem
new file mode 100644
index 00000000..e7f70664
--- /dev/null
+++ b/tests/tls/expired-key.pem
@@ -0,0 +1,5 @@
+-----BEGIN PRIVATE KEY-----
+MIGHAgEAMBMGByqGSM49AgEGCCqGSM49AwEHBG0wawIBAQQgdoJogHT02gnq7Yg+
+8lTV0AmX+fDpj3dte9xhy6/YZ1ChRANCAASfk6T6OcF2Va8aYKCpdeiaBMAMLmF5
+345C5j088BZZtL7o7433Hlqq9EvH4rCAnKEb/OuKPLwZ7mxBXuRCEh/u
+-----END PRIVATE KEY-----
diff --git a/tests/tls/expired.pem b/tests/tls/expired.pem
new file mode 100644
index 00000000..aa4b93b1
--- /dev/null
+++ b/tests/tls/expired.pem
@@ -0,0 +1,12 @@
+-----BEGIN CERTIFICATE-----
+MIIB1jCCAXygAwIBAgIBAzAKBggqhkjOPQQDAjAwMS4wLAYDVQQDDCVOb3ZhIHRl
+c3QgQ0EgKHB1YmxpYyBrZXksIHRlc3RzIG9ubHkpMB4XDTIwMDEwMTAwMDAwMFoX
+DTIxMDEwMTAwMDAwMFowEjEQMA4GA1UEAwwHZXhwaXJlZDBZMBMGByqGSM49AgEG
+CCqGSM49AwEHA0IABJ+TpPo5wXZVrxpgoKl16JoEwAwuYXnfjkLmPTzwFlm0vujv
+jfceWqr0S8fisICcoRv864o8vBnubEFe5EISH+6jgaQwgaEwDAYDVR0TAQH/BAIw
+ADAOBgNVHQ8BAf8EBAMCB4AwEwYDVR0lBAwwCgYIKwYBBQUHAwEwLAYDVR0RBCUw
+I4IJbG9jYWxob3N0hwR/AAABhxAAAAAAAAAAAAAAAAAAAAABMB0GA1UdDgQWBBRx
+3iGTLBbKHLj6ZtGlbIe6m/mQsjAfBgNVHSMEGDAWgBQW+ksuudIwTiOftUVzWQel
+s1+5DDAKBggqhkjOPQQDAgNIADBFAiB7rZ8i/gwNC/7jA+NrHZcuAk3AjQ67M825
+xHWsZL1gnQIhAN1EoYAGjqc4xTlCNYkfrbdG+fODeALdmjXjeqOG0Rcj
+-----END CERTIFICATE-----
diff --git a/tests/tls/gen.sh b/tests/tls/gen.sh
new file mode 100755
index 00000000..7456a88c
--- /dev/null
+++ b/tests/tls/gen.sh
@@ -0,0 +1,105 @@
+#!/usr/bin/env bash
+# Makes the certificates and keys in this directory, for the HTTPS client's
+# tests (spec docs/superpowers/specs/2026-12-11-phase-6-5b-https-for-the-http-client-design.md
+# section 5, ADR 0068). Run by hand, from anywhere, with OpenSSL; CI never
+# runs it, and the files it made are committed beside it.
+#
+# THE KEYS HERE ARE PUBLIC BY DESIGN. They serve these tests alone, against
+# servers the tests start on 127.0.0.1, and protect nothing. Never use them,
+# or any certificate here, for anything else.
+#
+# What it makes, each key ECDSA P-256 in PKCS#8, each certificate valid for
+# 36,500 days from the day it is made unless said otherwise:
+# - ca.pem: the test CA (CA:TRUE, keyCertSign, cRLSign), which the tests
+#   trust through NOVA_TEST_TLS_ROOTS, for loopback peers alone;
+# - server.pem, server-key.pem: its leaf for localhost, 127.0.0.1 and ::1;
+# - wrong-name.pem, wrong-name-key.pem: its leaf for example.test alone;
+# - other-ca.pem: a second CA, which nothing trusts;
+# - untrusted.pem, untrusted-key.pem: the second CA's leaf for localhost,
+#   127.0.0.1 and ::1;
+# - expired.pem, expired-key.pem: the test CA's leaf for localhost,
+#   127.0.0.1 and ::1, valid from 2020-01-01 to 2021-01-01 alone.
+# The CAs' own keys are made in a temporary directory and thrown away, so
+# making new leaves means running the whole script again.
+set -euo pipefail
+
+here=$(cd "$(dirname "$0")" && pwd)
+work=$(mktemp -d)
+trap 'rm -rf "$work"' EXIT
+days=36500
+
+key() {
+    openssl genpkey -algorithm EC -pkeyopt ec_paramgen_curve:P-256 -out "$1" 2> /dev/null
+}
+
+# A self-signed CA: its key in $work, its certificate as $2.
+ca() {
+    key "$work/$1-key.pem"
+    cat > "$work/$1.ext" <<EXT
+[ca]
+basicConstraints = critical, CA:TRUE
+keyUsage = critical, keyCertSign, cRLSign
+subjectKeyIdentifier = hash
+EXT
+    openssl req -x509 -new -key "$work/$1-key.pem" -sha256 -days "$days" \
+        -subj "/CN=$3" -config "$work/$1.ext" -extensions ca -out "$2"
+}
+
+# The extensions of a server's leaf for the names $1.
+leaf_ext() {
+    cat <<EXT
+[leaf]
+basicConstraints = critical, CA:FALSE
+keyUsage = critical, digitalSignature
+extendedKeyUsage = serverAuth
+subjectAltName = $1
+subjectKeyIdentifier = hash
+authorityKeyIdentifier = keyid
+EXT
+}
+
+# A leaf $1.pem and its key $1-key.pem, signed by the CA $2 (its certificate
+# in this directory, its key in $work), for the names $3, serial $4.
+leaf() {
+    key "$here/$1-key.pem"
+    openssl req -new -key "$here/$1-key.pem" -subj "/CN=$1" -out "$work/$1.csr"
+    leaf_ext "$3" > "$work/$1.ext"
+    openssl x509 -req -in "$work/$1.csr" -CA "$here/$2.pem" -CAkey "$work/$2-key.pem" \
+        -set_serial "$4" -sha256 -days "$days" -extfile "$work/$1.ext" -extensions leaf \
+        -out "$here/$1.pem" 2> /dev/null
+}
+
+local_names="DNS:localhost, IP:127.0.0.1, IP:::1"
+
+ca ca "$here/ca.pem" "Nova test CA (public key, tests only)"
+ca other-ca "$here/other-ca.pem" "Nova second test CA (public key, tests only)"
+leaf server ca "$local_names" 1
+leaf wrong-name ca "DNS:example.test" 2
+leaf untrusted other-ca "$local_names" 1
+
+# The expired leaf: `openssl ca` is the one OpenSSL 3.0 command that takes a
+# start and an end date, and it wants a database of its own.
+key "$here/expired-key.pem"
+openssl req -new -key "$here/expired-key.pem" -subj "/CN=expired" -out "$work/expired.csr"
+mkdir "$work/db"
+: > "$work/db/index.txt"
+echo 03 > "$work/db/serial"
+{
+    cat <<EXT
+[ca]
+default_ca = test
+[test]
+database = $work/db/index.txt
+new_certs_dir = $work/db
+serial = $work/db/serial
+default_md = sha256
+policy = any
+unique_subject = no
+[any]
+commonName = supplied
+EXT
+    leaf_ext "$local_names"
+} > "$work/expired.cnf"
+openssl ca -batch -config "$work/expired.cnf" -cert "$here/ca.pem" -keyfile "$work/ca-key.pem" \
+    -startdate 20200101000000Z -enddate 20210101000000Z -extensions leaf -notext \
+    -in "$work/expired.csr" -out "$here/expired.pem" 2> /dev/null
diff --git a/tests/tls/other-ca.pem b/tests/tls/other-ca.pem
new file mode 100644
index 00000000..ac341c15
--- /dev/null
+++ b/tests/tls/other-ca.pem
@@ -0,0 +1,12 @@
+-----BEGIN CERTIFICATE-----
+MIIBtDCCAVqgAwIBAgIUMeMfJi/ZOrqSBpKs3icaCbC5QCIwCgYIKoZIzj0EAwIw
+NzE1MDMGA1UEAwwsTm92YSBzZWNvbmQgdGVzdCBDQSAocHVibGljIGtleSwgdGVz
+dHMgb25seSkwIBcNMjYxMjEyMDAwNTMzWhgPMjEyNjExMTgwMDA1MzNaMDcxNTAz
+BgNVBAMMLE5vdmEgc2Vjb25kIHRlc3QgQ0EgKHB1YmxpYyBrZXksIHRlc3RzIG9u
+bHkpMFkwEwYHKoZIzj0CAQYIKoZIzj0DAQcDQgAEyuk9mhHsNsXYXqiZPzrayF3l
+bb5cKTSci8pdXrlwTF+N4JiFebc+QJx8c3NEY2do5AI++ms/y7bIZwODcLR+lqNC
+MEAwDwYDVR0TAQH/BAUwAwEB/zAOBgNVHQ8BAf8EBAMCAQYwHQYDVR0OBBYEFM4b
+jv/QtGxpXl1hAoEuDaUs4NX7MAoGCCqGSM49BAMCA0gAMEUCIQCRNj/JoXJG3N+z
+ytHsK7/AtUCe5V4NtanZi+elDi8ZUwIger113FC66mUSy9iVEDqpiX0tmr8aEAnG
+tVuba9hb+yw=
+-----END CERTIFICATE-----
diff --git a/tests/tls/server-key.pem b/tests/tls/server-key.pem
new file mode 100644
index 00000000..ef8dc489
--- /dev/null
+++ b/tests/tls/server-key.pem
@@ -0,0 +1,5 @@
+-----BEGIN PRIVATE KEY-----
+MIGHAgEAMBMGByqGSM49AgEGCCqGSM49AwEHBG0wawIBAQQg4wr9vxzAklcBr2oA
+zaJT3kZS8wXGxBLYmnZTha/wRWOhRANCAATCvM3CICz1EuN1pvMvmNm7AsCF85pv
+98suYvjU7oPCOs1nh+j0U2p8skc2g7hUFGVxdbo/tnDXPN9FS75MyszK
+-----END PRIVATE KEY-----
diff --git a/tests/tls/server.pem b/tests/tls/server.pem
new file mode 100644
index 00000000..21098823
--- /dev/null
+++ b/tests/tls/server.pem
@@ -0,0 +1,12 @@
+-----BEGIN CERTIFICATE-----
+MIIB1jCCAX2gAwIBAgIBATAKBggqhkjOPQQDAjAwMS4wLAYDVQQDDCVOb3ZhIHRl
+c3QgQ0EgKHB1YmxpYyBrZXksIHRlc3RzIG9ubHkpMCAXDTI2MTIxMjAwMDUzM1oY
+DzIxMjYxMTE4MDAwNTMzWjARMQ8wDQYDVQQDDAZzZXJ2ZXIwWTATBgcqhkjOPQIB
+BggqhkjOPQMBBwNCAATCvM3CICz1EuN1pvMvmNm7AsCF85pv98suYvjU7oPCOs1n
+h+j0U2p8skc2g7hUFGVxdbo/tnDXPN9FS75MyszKo4GkMIGhMAwGA1UdEwEB/wQC
+MAAwDgYDVR0PAQH/BAQDAgeAMBMGA1UdJQQMMAoGCCsGAQUFBwMBMCwGA1UdEQQl
+MCOCCWxvY2FsaG9zdIcEfwAAAYcQAAAAAAAAAAAAAAAAAAAAATAdBgNVHQ4EFgQU
+z/19swZVLdYro9fj6WQkXzE01LcwHwYDVR0jBBgwFoAUFvpLLrnSME4jn7VFc1kH
+pbNfuQwwCgYIKoZIzj0EAwIDRwAwRAIgJLkswwA8O0C6B/NgUBHfE8tjg5R6+bD+
+Y/mHYHJpzBICIC5/X0fRLw+kx/yksBVBTbCoZE50JdlMq+xbryhnkrrw
+-----END CERTIFICATE-----
diff --git a/tests/tls/untrusted-key.pem b/tests/tls/untrusted-key.pem
new file mode 100644
index 00000000..2ba52059
--- /dev/null
+++ b/tests/tls/untrusted-key.pem
@@ -0,0 +1,5 @@
+-----BEGIN PRIVATE KEY-----
+MIGHAgEAMBMGByqGSM49AgEGCCqGSM49AwEHBG0wawIBAQQgmN1ZG1c9BzoX/bvf
+KxWGKDcKtXSURbCeIeAius3pqzehRANCAASTJ1I6NZjmf2tzG7YdYdDPqTLEOTcV
+5gnNi4pJMEBZoKGWR975+o6ju3JKJl2XzHFeCUrkVqRkO6NqQ9ZJHdjq
+-----END PRIVATE KEY-----
diff --git a/tests/tls/untrusted.pem b/tests/tls/untrusted.pem
new file mode 100644
index 00000000..26f1249b
--- /dev/null
+++ b/tests/tls/untrusted.pem
@@ -0,0 +1,13 @@
+-----BEGIN CERTIFICATE-----
+MIIB4jCCAYegAwIBAgIBATAKBggqhkjOPQQDAjA3MTUwMwYDVQQDDCxOb3ZhIHNl
+Y29uZCB0ZXN0IENBIChwdWJsaWMga2V5LCB0ZXN0cyBvbmx5KTAgFw0yNjEyMTIw
+MDA1MzNaGA8yMTI2MTExODAwMDUzM1owFDESMBAGA1UEAwwJdW50cnVzdGVkMFkw
+EwYHKoZIzj0CAQYIKoZIzj0DAQcDQgAEkydSOjWY5n9rcxu2HWHQz6kyxDk3FeYJ
+zYuKSTBAWaChlkfe+fqOo7tySiZdl8xxXglK5FakZDujakPWSR3Y6qOBpDCBoTAM
+BgNVHRMBAf8EAjAAMA4GA1UdDwEB/wQEAwIHgDATBgNVHSUEDDAKBggrBgEFBQcD
+ATAsBgNVHREEJTAjgglsb2NhbGhvc3SHBH8AAAGHEAAAAAAAAAAAAAAAAAAAAAEw
+HQYDVR0OBBYEFEUPH5h9f06ZbysjfQRzMhem3Sj6MB8GA1UdIwQYMBaAFM4bjv/Q
+tGxpXl1hAoEuDaUs4NX7MAoGCCqGSM49BAMCA0kAMEYCIQCDUtnjRJ69hoNkQ3UV
+DCbFI3gTwq9Sf3juPTWN6xM0BwIhAN5qs/vtkFYN8mJxuHA4Kf7S/EOrKW8lvTXR
+2vec/W9K
+-----END CERTIFICATE-----
diff --git a/tests/tls/wrong-name-key.pem b/tests/tls/wrong-name-key.pem
new file mode 100644
index 00000000..fef7d38b
--- /dev/null
+++ b/tests/tls/wrong-name-key.pem
@@ -0,0 +1,5 @@
+-----BEGIN PRIVATE KEY-----
+MIGHAgEAMBMGByqGSM49AgEGCCqGSM49AwEHBG0wawIBAQQgYkmbyGGmI7vtiaqM
+EhjZWELJUgaz1Cf00H1W9ideL1ehRANCAAQUVaT3ZrcXJZHOmWhs2HnFYD7DtAZh
+4C7/Wy86w1bkgmrEbnGIdpQCYX/NnwadRkeersDx/YOtTa4spmPu3tfn
+-----END PRIVATE KEY-----
diff --git a/tests/tls/wrong-name.pem b/tests/tls/wrong-name.pem
new file mode 100644
index 00000000..aa8ba7ab
--- /dev/null
+++ b/tests/tls/wrong-name.pem
@@ -0,0 +1,12 @@
+-----BEGIN CERTIFICATE-----
+MIIBxTCCAWygAwIBAgIBAjAKBggqhkjOPQQDAjAwMS4wLAYDVQQDDCVOb3ZhIHRl
+c3QgQ0EgKHB1YmxpYyBrZXksIHRlc3RzIG9ubHkpMCAXDTI2MTIxMjAwMDUzM1oY
+DzIxMjYxMTE4MDAwNTMzWjAVMRMwEQYDVQQDDAp3cm9uZy1uYW1lMFkwEwYHKoZI
+zj0CAQYIKoZIzj0DAQcDQgAEFFWk92a3FyWRzplobNh5xWA+w7QGYeAu/1svOsNW
+5IJqxG5xiHaUAmF/zZ8GnUZHnq7A8f2DrU2uLKZj7t7X56OBjzCBjDAMBgNVHRMB
+Af8EAjAAMA4GA1UdDwEB/wQEAwIHgDATBgNVHSUEDDAKBggrBgEFBQcDATAXBgNV
+HREEEDAOggxleGFtcGxlLnRlc3QwHQYDVR0OBBYEFFKdLwKCyLcfnpCAVqXJ0AE8
+scDPMB8GA1UdIwQYMBaAFBb6Sy650jBOI5+1RXNZB6WzX7kMMAoGCCqGSM49BAMC
+A0cAMEQCIARnyP2ZO83apfIf3F2oV29HqSfky2+OE0DxU3/EcuIFAiBuHV1WrVGC
+I4Jn42sncoc5SgUAgbp4X01AQ8rxdYAgFg==
+-----END CERTIFICATE-----
````

- [ ] **Step 2: Their failure.** Each a command of its own:

  ```sh
  dfchk "Task 2 Step 2, before the build"
  cargo build --locked --workspace
  cargo test --locked --workspace --no-run > "$P/exec65b/t2-fail.txt" 2>&1; echo "exit $?"
  grep -E '^error(\[E[0-9]+\])?:' "$P/exec65b/t2-fail.txt" | sort | uniq -c
  dfchk "Task 2 Step 2, before the two targets' build"
  cargo test --locked --workspace --test install_scripts --test selfhost --no-run > "$P/exec65b/t2-build.txt" 2>&1; echo "exit $?"; grep -c '^warning\|^error' "$P/exec65b/t2-build.txt"
  cleantmp; dfchk "Task 2 Step 2, before install_scripts"
  S --test install_scripts > "$P/exec65b/t2-install.txt" 2>&1; echo "exit $?"
  grep '^test result' "$P/exec65b/t2-install.txt"; grep -c '^copy a release file: Os { code: 2, kind: NotFound' "$P/exec65b/t2-install.txt"
  cleantmp; dfchk "Task 2 Step 2, before selfhost.rs's five"
  SH --exact every_form_the_emitter_handles_occurs_in_the_compared_ll the_selfhost_tests_pass the_resolution_dumps_agree_on_std_the_corpus_and_the_cases the_hir_dumps_agree_on_std_the_corpus_and_the_cases the_mir_dumps_agree_on_the_corpus_and_the_cases > "$P/exec65b/t2-sh.txt" 2>&1; echo "exit $?"
  grep '^test result\|^test .* FAILED$\|^test the_[a-z]*_dumps_agree_.* ok$' "$P/exec65b/t2-sh.txt"
  grep -o 'LL_UNREACHABLE names \[[^]]*\], which is no form\|assertion failed: [0-9]* runtime functions' "$P/exec65b/t2-sh.txt"
  dfchk "Task 2 Step 2, right after selfhost.rs's five"
  ```

  Expected: the build `Finished`, no warning (the test modules' hunks are
  `#[cfg(test)]`); then `exit 101`, the runtime's library tests not
  compiling, exactly these three lines among the output:

  ```
        1 error: could not compile `nova-runtime` (lib test) due to 2 previous errors
        1 error[E0023]: this pattern has 2 fields, but the corresponding tuple variant has 1 field
        1 error[E0061]: this function takes 2 arguments but 3 arguments were supplied
  ```

  (`net.rs`' tests use `try_write`'s third argument and
  `ReadStep::WouldBlock`'s interest, which the code block makes) and, from
  one or both of `nova-resolver`'s and `nova-typeck`'s library tests (the
  roster test and the signature test name the new variant), `error:
  could not compile ... (lib test) due to 1 previous error` and
  `error[E0599]: no variant, associated function, or constant named
  `NetTlsHandshake` found for enum ...`, once for each crate shown:
  cargo stops at the first crate that fails, so which of the two shows
  varies (the split saw the resolver's, and the type checker's in a
  `--no-fail-fast` run); then `exit 0` and `0`: the two test targets that
  do build; then `exit 101`, `test result: FAILED. 2 passed; 7 failed; 0
  ignored; 0 measured; 0 filtered out` and `7`, each "copy a release
  file: ... NotFound" (`install_scripts.rs:165`): no
  `LICENSE-CDLA-PERMISSIVE-2.0` yet; then `exit 101`, N's own `test
  result: FAILED. 123 passed; 1 failed; 0 trapped; 124 total` and `test
  result: FAILED. 3 passed; 2 failed; 0 ignored; 0 measured; 71 filtered
  out`, with its time; the FAILED lines
  `every_form_the_emitter_handles_occurs_in_the_compared_ll`,
  `the_selfhost_tests_pass` and, from N's own output inside the latter's
  message, `the_lowerings_runtime_functions_are_named_as_s0_names_them`;
  the three differentials `ok`; and the two reasons, `LL_UNREACHABLE names
  ["call @nova_rt_net_tls_handshake_future"], which is no form` (the entry
  is in, the runtime function not yet) and `assertion failed: 113 runtime
  functions` (N's pinned count says 114). The replay ran these five in
  one run, 119.11 s on this machine (the split, in two, 68.27 and 94.22
  s). The harvested case `_103` and the reserved-word
  case's `net_tls_handshake` line pass, both compilers refusing `_103`'s
  call and taking the line's function as the program's own alike: the
  three differentials pass before the code (decision 53); M19 to M25 show
  what N's tables hold. **The runtime's unit tests cannot run yet:** they
  are `tls.rs`', which the code block creates whole (decision 53); each's
  own red is decision 64's mutant or part 2's stubbed run, as decision 53
  lists them, and four have no mutant aimed at them. The replay printed
  each line as here, the crate the resolver's, as the split's; the two
  targets' build, a command of its own, compiled the resolver to
  `nova-cli` again (8.5 s); `install_scripts` ran in 0.01 s; it read
  32,974 MiB before the build, 33,002 before `install_scripts` and before
  the five, and 32,979 right after. Then `cleantmp`.
- [ ] **Step 3: The code.** `patch_block t2-code` (the block below), then
  `git status --short` and `sha256sum Cargo.lock`. Expected: nothing;
  then 20 ` M` lines and four `??` (the harvested case, `tests/tls/`,
  `LICENSE-CDLA-PERMISSIVE-2.0` and `tls.rs`); the lock's
  `67564fa1b3b8a781d39224eed76ca219bb918005a480631f2e11fa6186296529`
  (decision 54).

<!-- patch t2-code -->
````diff
diff --git a/.gitattributes b/.gitattributes
index 740ea61e..6b4c2362 100644
--- a/.gitattributes
+++ b/.gitattributes
@@ -1,3 +1,6 @@
 # Shell scripts run under bash on every CI runner, Windows included, and
 # bash rejects the carriage returns a CRLF checkout would give them.
 *.sh text eol=lf
+# The HTTPS tests' certificates and keys (tests/tls/) are the same bytes on
+# every system, whatever line ends a checkout would otherwise give them.
+*.pem text eol=lf
diff --git a/.github/workflows/release.yml b/.github/workflows/release.yml
index 3f016ddc..07f8d653 100644
--- a/.github/workflows/release.yml
+++ b/.github/workflows/release.yml
@@ -101,7 +101,11 @@ jobs:
           version=$(tr -d '\r' < Cargo.toml | sed -n 's/^version = "\(.*\)"$/\1/p' | head -n 1)
           name="nova-$version-${{ matrix.target }}"
           mkdir -p "dist/$name"
-          cp README.md LICENSE-MIT LICENSE-APACHE "dist/$name/"
+          # LICENSE-CDLA-PERMISSIVE-2.0: nova, and every program it builds
+          # that reaches the HTTP client, carry Mozilla's root certificates
+          # from webpki-roots, whose agreement asks that its text go with
+          # the data (ADR 0068).
+          cp README.md LICENSE-MIT LICENSE-APACHE LICENSE-CDLA-PERMISSIVE-2.0 "dist/$name/"
           if [ "${{ runner.os }}" = "Windows" ]; then
             cp "target/${{ matrix.target }}/release/nova.exe" "dist/$name/"
             (cd dist && 7z a -tzip "$name.zip" "$name" > /dev/null)
diff --git a/Cargo.lock b/Cargo.lock
index df281904..f62422f8 100644
--- a/Cargo.lock
+++ b/Cargo.lock
@@ -1232,7 +1232,9 @@ dependencies = [
  "libc",
  "nova-diagnostics",
  "ring",
+ "rustls",
  "tracing",
+ "webpki-roots",
  "windows-sys 0.61.2",
 ]
 
@@ -2210,9 +2212,9 @@ dependencies = [
 
 [[package]]
 name = "webpki-roots"
-version = "1.0.9"
+version = "1.0.12"
 source = "registry+https://github.com/rust-lang/crates.io-index"
-checksum = "7dcd9d09a39985f5344844e66b0c530a33843579125f23e21e9f0f220850f22a"
+checksum = "7265c9301c16a8711c992c2d8da90ee77ef54b1ed51482d6dfeb00dc756b1297"
 dependencies = [
  "rustls-pki-types",
 ]
diff --git a/Cargo.toml b/Cargo.toml
index baab802b..240417dd 100644
--- a/Cargo.toml
+++ b/Cargo.toml
@@ -149,3 +149,24 @@ inherits = "release"
 opt-level = "z"
 codegen-units = 1
 strip = true
+
+# rustls, rustls-webpki and webpki-roots without debug info in dev builds
+# (spec
+# docs/superpowers/specs/2026-12-11-phase-6-5b-https-for-the-http-client-design.md;
+# ADR 0068). A program linked with the debug runtime, as `cargo test`'s
+# and the Selfhost job's are, would otherwise carry these crates' debug
+# info: hello world 19,416,848 bytes with it and 10,970,944 without, the
+# bootstrap's S1 21,275,608 and 12,825,360, hello's link 357 and 259 ms.
+# Cargo reads these tables only where this workspace is the root (`cargo
+# test`, CI), not for an installed `nova`, whose runtime is built in
+# release, nor for the packaged crates. `nova-runtime` keeps its own debug
+# info, so a backtrace still names the runtime's frames with file and
+# line.
+[profile.dev.package.rustls]
+debug = false
+
+[profile.dev.package.rustls-webpki]
+debug = false
+
+[profile.dev.package.webpki-roots]
+debug = false
diff --git a/LICENSE-CDLA-PERMISSIVE-2.0 b/LICENSE-CDLA-PERMISSIVE-2.0
new file mode 100644
index 00000000..8e84169c
--- /dev/null
+++ b/LICENSE-CDLA-PERMISSIVE-2.0
@@ -0,0 +1,61 @@
+# Community Data License Agreement - Permissive - Version 2.0
+
+This is the Community Data License Agreement - Permissive, Version
+2.0 (the "agreement"). Data Provider(s) and Data Recipient(s) agree
+as follows:
+
+## 1. Provision of the Data
+
+1.1. A Data Recipient may use, modify, and share the Data made
+available by Data Provider(s) under this agreement if that Data
+Recipient follows the terms of this agreement.
+
+1.2. This agreement does not impose any restriction on a Data
+Recipient's use, modification, or sharing of any portions of the
+Data that are in the public domain or that may be used, modified,
+or shared under any other legal exception or limitation.
+
+## 2. Conditions for Sharing Data
+
+2.1. A Data Recipient may share Data, with or without modifications, so
+long as the Data Recipient makes available the text of this agreement
+with the shared Data.
+
+## 3. No Restrictions on Results
+
+3.1. This agreement does not impose any restriction or obligations
+with respect to the use, modification, or sharing of Results.
+
+## 4. No Warranty; Limitation of Liability
+
+4.1. All Data Recipients receive the Data subject to the following
+terms:
+
+THE DATA IS PROVIDED ON AN "AS IS" BASIS, WITHOUT REPRESENTATIONS,
+WARRANTIES OR CONDITIONS OF ANY KIND, EITHER EXPRESS OR IMPLIED
+INCLUDING, WITHOUT LIMITATION, ANY WARRANTIES OR CONDITIONS OF TITLE,
+NON-INFRINGEMENT, MERCHANTABILITY OR FITNESS FOR A PARTICULAR PURPOSE.
+
+NO DATA PROVIDER SHALL HAVE ANY LIABILITY FOR ANY DIRECT, INDIRECT,
+INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING
+WITHOUT LIMITATION LOST PROFITS), HOWEVER CAUSED AND ON ANY THEORY OF
+LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING
+NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE DATA OR RESULTS,
+EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGES.
+
+## 5. Definitions
+
+5.1. "Data" means the material received by a Data Recipient under
+this agreement.
+
+5.2. "Data Provider" means any person who is the source of Data
+provided under this agreement and in reliance on a Data Recipient's
+agreement to its terms.
+
+5.3. "Data Recipient" means any person who receives Data directly
+or indirectly from a Data Provider and agrees to the terms of this
+agreement.
+
+5.4. "Results" means any outcome obtained by computational analysis
+of Data, including for example machine learning models and models'
+insights.
diff --git a/crates/nova-mir/src/lib.rs b/crates/nova-mir/src/lib.rs
index e0abe248..4f20c06c 100644
--- a/crates/nova-mir/src/lib.rs
+++ b/crates/nova-mir/src/lib.rs
@@ -474,6 +474,17 @@ rt_funcs! {
     /// `TIMED_OUT` once the deadline passes, with the socket in progress
     /// closed. `ms` below 0 is no deadline.
     NetConnectTimeout,
+    /// `(i64 fd, ptr host, i64 ms) -> ptr to { poll_code, state }` — a fresh
+    /// future that makes the stream behind `fd` a TLS client session for
+    /// `host` and runs its handshake, giving up `ms` milliseconds after its
+    /// first poll.
+    ///
+    /// A future constructor, as `NetConnect`'s doc comment explains:
+    /// `.await`ing it produces a status, `OK` once the handshake is done. The
+    /// descriptor does not change, so `NetRead`, `NetWrite`,
+    /// `NetReadTimeout` and `NetClose` then act on the session unchanged.
+    /// `ms` below 0 is no deadline.
+    NetTlsHandshake,
     /// `(bytes) -> i64` — the byte length. Not a character count: `Bytes` has
     /// no encoding.
     BytesLen,
@@ -677,6 +688,7 @@ impl RtFunc {
             RtFunc::NetLocalPort => "nova_rt_net_local_port",
             RtFunc::NetAccept => "nova_rt_net_accept_future",
             RtFunc::NetConnectTimeout => "nova_rt_net_connect_timeout_future",
+            RtFunc::NetTlsHandshake => "nova_rt_net_tls_handshake_future",
             RtFunc::BytesLen => "nova_rt_bytes_len",
             RtFunc::BytesFromString => "nova_rt_bytes_from_string",
             RtFunc::BytesIsUtf8 => "nova_rt_bytes_is_utf8",
@@ -882,6 +894,7 @@ impl RtFunc {
             RtFunc::NetLocalPort => (vec![MirTy::I64], MirTy::I64),
             RtFunc::NetAccept => (vec![MirTy::I64], MirTy::Ptr),
             RtFunc::NetConnectTimeout => (vec![MirTy::Ptr, MirTy::I64], MirTy::Ptr),
+            RtFunc::NetTlsHandshake => (vec![MirTy::I64, MirTy::Ptr, MirTy::I64], MirTy::Ptr),
             RtFunc::BytesLen => (vec![MirTy::Ptr], MirTy::I64),
             RtFunc::BytesFromString => (vec![MirTy::Ptr], MirTy::Ptr),
             RtFunc::BytesIsUtf8 => (vec![MirTy::Ptr], MirTy::I8),
@@ -1087,6 +1100,7 @@ impl RtFunc {
             | RtFunc::NetLocalPort
             | RtFunc::NetAccept
             | RtFunc::NetConnectTimeout
+            | RtFunc::NetTlsHandshake
             | RtFunc::HttpParseRequest
             | RtFunc::HttpParseResponse
             | RtFunc::CryptoHash
diff --git a/crates/nova-mir/src/lower.rs b/crates/nova-mir/src/lower.rs
index 00d67921..d1944246 100644
--- a/crates/nova-mir/src/lower.rs
+++ b/crates/nova-mir/src/lower.rs
@@ -771,6 +771,7 @@ impl<'a> Lowerer<'a> {
                     Builtin::NetLocalPort => Lowering::Runtime(RtFunc::NetLocalPort),
                     Builtin::NetAccept => Lowering::Runtime(RtFunc::NetAccept),
                     Builtin::NetConnectTimeout => Lowering::Runtime(RtFunc::NetConnectTimeout),
+                    Builtin::NetTlsHandshake => Lowering::Runtime(RtFunc::NetTlsHandshake),
                     Builtin::BytesLen => Lowering::Runtime(RtFunc::BytesLen),
                     Builtin::BytesFromString => Lowering::Runtime(RtFunc::BytesFromString),
                     Builtin::BytesIsUtf8 => Lowering::Runtime(RtFunc::BytesIsUtf8),
diff --git a/crates/nova-resolver/src/lib.rs b/crates/nova-resolver/src/lib.rs
index ca210fc2..ab6cd9f0 100644
--- a/crates/nova-resolver/src/lib.rs
+++ b/crates/nova-resolver/src/lib.rs
@@ -737,6 +737,26 @@ builtins! {
     /// the HTTP client's. Runtime symbol `nova_rt_net_connect_timeout_future`
     /// (`crates/nova-runtime/src/net.rs`). Std-only.
     NetConnectTimeout,
+    /// `net_tls_handshake(fd: Int, host: String, ms: Int) -> Future<Int>` —
+    /// make the connected stream behind `fd` a TLS client session for `host`
+    /// and run its handshake, giving up `ms` milliseconds after the future is
+    /// first polled (spec
+    /// `docs/superpowers/specs/2026-12-11-phase-6-5b-https-for-the-http-client-design.md`
+    /// §3.2).
+    ///
+    /// A future constructor, as [`Builtin::NetConnect`]'s doc comment
+    /// explains. `host` is a DNS name, sent as SNI, or an IP address, against
+    /// which the server's certificate is checked; the descriptor does not
+    /// change, so `NetRead`, `NetWrite`, `NetReadTimeout` and `NetClose` then
+    /// act on the session unchanged. `.await`ing it produces a status: `OK`;
+    /// `TIMED_OUT` at the deadline; `INVALID_DATA` for what TLS refuses; the
+    /// socket's own status for what the socket does; `OTHER` for the end of
+    /// the stream mid-handshake and a descriptor that is not a plain stream.
+    /// `ms` below 0 is no deadline. Native only, and with no caller in `std`
+    /// until the HTTP client's HTTPS. Runtime symbol
+    /// `nova_rt_net_tls_handshake_future` (`crates/nova-runtime/src/tls.rs`).
+    /// Std-only.
+    NetTlsHandshake,
     /// `bytes_len(b: Bytes) -> Int` — the byte length. Not a character
     /// count: `Bytes` has no encoding. Backs `std/bytes`'s `Bytes::len`.
     /// No primitive reads a `Bytes` value's own header, exactly as none walks
@@ -1188,6 +1208,7 @@ impl Builtin {
             Builtin::NetLocalPort => "net_local_port",
             Builtin::NetAccept => "net_accept",
             Builtin::NetConnectTimeout => "net_connect_timeout",
+            Builtin::NetTlsHandshake => "net_tls_handshake",
             Builtin::BytesLen => "bytes_len",
             // Deliberately not "bytes_from_string" — see this variant's doc
             // comment for why that would collide with `std/bytes`'s own
@@ -1273,7 +1294,7 @@ impl Builtin {
     /// consecutive review rounds (see the Phase 2.2b whole-branch review),
     /// because the roster is duplicated information that only this array
     /// needs to stay exact.
-    pub const STD_ONLY: [Builtin; 102] = [
+    pub const STD_ONLY: [Builtin; 103] = [
         Builtin::StrCmp,
         Builtin::StrHash,
         Builtin::CharToInt,
@@ -1379,6 +1400,7 @@ impl Builtin {
         // cases and its reserved-word case follow this array's order.
         Builtin::NetConnectTimeout,
         Builtin::HttpParseResponse,
+        Builtin::NetTlsHandshake,
     ];
 
     /// Builtins seeded into an std module's scope only when the target is
diff --git a/crates/nova-runtime/Cargo.toml b/crates/nova-runtime/Cargo.toml
index c90d6cba..79ebde78 100644
--- a/crates/nova-runtime/Cargo.toml
+++ b/crates/nova-runtime/Cargo.toml
@@ -43,6 +43,20 @@ httparse = "1.10"
 # Its own MSRV is 1.66, under this workspace's 1.78 floor.
 ring = "0.17"
 
+# `tls.rs`'s TLS client for `std/http`'s HTTPS (spec
+# `docs/superpowers/specs/2026-12-11-phase-6-5b-https-for-the-http-client-design.md`
+# section 3.8, ADR 0068): `rustls` on the `ring` above, with Mozilla's roots
+# from `webpki-roots` built in. Both pinned exactly. `rustls` 0.23.45 is the
+# version the lock already holds for `ureq`, and its `ring` provider carries
+# no deprecation, which a later 0.23 adds and `-D warnings` would refuse; its
+# error texts, which the client's messages carry, change between versions.
+# `default-features = false` keeps out `aws-lc-rs`, post-quantum preference
+# and logging: `ring` is the provider, `std` gives the I/O, `tls12` lets a
+# TLS 1.2 server answer. The roots are pinned so they never move without a
+# record; one `webpki-roots` serves `ureq` too. Both declare Rust 1.71.
+rustls = { version = "=0.23.45", default-features = false, features = ["ring", "std", "tls12"] }
+webpki-roots = "=1.0.12"
+
 # `poll.rs`'s platform shim: `select`'s `fd_set` has a different bit-mask
 # layout on Linux (glibc, 64-bit words) than on macOS (Darwin, 32-bit words),
 # and hand-rolling both correctly with no way to run the macOS arm locally
diff --git a/crates/nova-runtime/src/lib.rs b/crates/nova-runtime/src/lib.rs
index bbe05b10..f10e3d4c 100644
--- a/crates/nova-runtime/src/lib.rs
+++ b/crates/nova-runtime/src/lib.rs
@@ -110,6 +110,15 @@ pub mod signal;
 pub mod task;
 /// The monotonic clock behind `std/time`.
 mod time;
+/// TLS client sessions for `std/http`'s HTTPS: the configuration with
+/// Mozilla's roots, the steps a TLS entry of [`net`]'s socket table takes
+/// when it is read, written and closed, and the handshake that makes one,
+/// `nova_rt_net_tls_handshake_future` (spec
+/// `docs/superpowers/specs/2026-12-11-phase-6-5b-https-for-the-http-client-design.md`
+/// §3.1 to §3.3, ADR 0068). Private, like [`net`]: its one symbol reaches the
+/// JIT and linked binaries through its `#[no_mangle]` C name and through
+/// [`symbols`]; [`net`] dispatches to the rest.
+mod tls;
 /// The state of `std/ui` and of `std/ui/router`, kept for the thread.
 mod ui;
 
@@ -1204,6 +1213,10 @@ pub fn symbols() -> Vec<(&'static str, *const u8)> {
             "nova_rt_net_connect_timeout_future",
             net::nova_rt_net_connect_timeout_future as *const u8,
         ),
+        (
+            "nova_rt_net_tls_handshake_future",
+            tls::nova_rt_net_tls_handshake_future as *const u8,
+        ),
         ("nova_rt_bytes_len", bytes::nova_rt_bytes_len as *const u8),
         (
             "nova_rt_bytes_from_string",
diff --git a/crates/nova-runtime/src/net.rs b/crates/nova-runtime/src/net.rs
index f4d0ef40..6d9375cd 100644
--- a/crates/nova-runtime/src/net.rs
+++ b/crates/nova-runtime/src/net.rs
@@ -1,21 +1,42 @@
 //! Open TCP handles, keyed by descriptor; the two-phase, non-blocking
 //! `connect` that populates the table, with or without a deadline; the
 //! `read`, `write`, and
-//! `read_timeout` futures that act on it; the `listen` that puts the table's
-//! other kind of entry -- a listening socket -- into it; the `local_port`
+//! `read_timeout` futures that act on it; the `listen` that puts a second
+//! kind of entry -- a listening socket -- into it; the `local_port`
 //! that reads back which port the kernel gave one; and the `accept` that
 //! turns an incoming connection into an ordinary stream entry.
 //!
-//! # Two kinds of handle, one table
+//! # Three kinds of handle, one table
 //!
-//! An entry is a [`Sock`]: a connected `TcpStream` or a listening
-//! `TcpListener`. One table rather than two, so there is one `NEXT_FD` space,
-//! one closedness invariant, and one `close` -- see [`Sock`]'s own doc comment
-//! for why that is the better trade, and [`remove_socket`]'s for why it is
-//! what lets `close` serve both kinds with no second intrinsic. The cost is
-//! that every accessor has to say which kind it wants ([`with_stream`],
-//! [`with_listener`]), and a caller asking for the wrong one gets the same
-//! `None` an absent fd gives.
+//! An entry is a [`Sock`]: a connected `TcpStream`, a listening
+//! `TcpListener`, or, since 6.5b, a connected stream with a TLS client
+//! session beside it. One table rather than two, so there is one `NEXT_FD`
+//! space, one closedness invariant, and one `close` -- see [`Sock`]'s own doc
+//! comment for why that is the better trade, and [`remove_socket`]'s for why
+//! it is what lets `close` serve every kind with no second intrinsic. The cost
+//! is that every accessor but one has to say which kind it wants
+//! ([`with_stream`], [`with_listener`], [`with_tls`]), and a caller asking for
+//! the wrong one gets the same `None` an absent fd gives. The one,
+//! [`with_entry`], serves [`try_read`] and [`try_write`], which take a stream
+//! and a TLS entry alike and find a listener the wrong kind themselves.
+//!
+//! **A TLS entry keeps its stream's descriptor** (spec
+//! `docs/superpowers/specs/2026-12-11-phase-6-5b-https-for-the-http-client-design.md`
+//! §3.1): `crate::tls`'s handshake turns a `Stream` entry into a `Tls` one
+//! under the same fd ([`start_tls`]), so `std/net`'s `TcpStream { fd }` goes
+//! on naming it. [`try_read`], [`try_write`] and [`nova_rt_net_close`] look
+//! the entry up once and take its kind: a `Stream` as before, a `Tls` entry
+//! through `crate::tls`'s steps. So the `read`, `write`, `read_timeout` and
+//! `close` intrinsics serve a TLS connection with their symbols, signatures
+//! and tables unchanged. Every other stream accessor ([`with_stream`]:
+//! `local_port`, a connect's `settle`) treats a `Tls` entry as a wrong kind,
+//! "socket is not open". `crate::tls`'s module doc holds the steps.
+//!
+//! **A `Tls` entry is a trait object, `Box<dyn crate::tls::TlsSession>`,
+//! boxed in [`start_tls`] alone**, so this module's read, write and close
+//! reach the TLS steps through its vtable and name none of them: a program
+//! that never calls the handshake references no `rustls` code from here, and
+//! the link leaves it out (`crate::tls`'s module doc).
 //!
 //! # The table is `file.rs`'s model, not a second one
 //!
@@ -127,20 +148,25 @@ use std::net::{SocketAddr, TcpListener, TcpStream};
 use std::sync::OnceLock;
 use std::time::{Duration, Instant};
 
-/// A registered handle: either a connected stream or a listening socket.
+/// A registered handle: a connected stream, a listening socket, or (6.5b) a
+/// connected stream with a TLS client session beside it.
 ///
 /// **One table rather than two, and the whole payoff is in what stays
 /// single**: one `NEXT_FD` space, so no fd can ever name two different
 /// handles; one closedness invariant, so "absence from the table is
-/// closedness" holds for both kinds at once rather than being restated per
-/// table; and one `close` -- [`remove_socket`] removes an entry by key
-/// regardless of which variant it holds, so [`nova_rt_net_close`] serves a
-/// listener unchanged and this increment adds no fourth intrinsic.
+/// closedness" holds for every kind at once rather than being restated per
+/// table; and one `close` -- [`take_socket`], which [`remove_socket`] also
+/// runs, removes an entry by key regardless of which variant it holds, so
+/// [`nova_rt_net_close`] serves a listener unchanged and this increment adds
+/// no fourth intrinsic.
 ///
 /// **A kind mismatch is *not* separately reportable, and that is a deliberate
-/// consequence rather than a second payoff.** Every accessor has to say which
-/// kind it wants ([`with_stream`], [`with_listener`]), and asking for the
-/// wrong one collapses into the same `None` an absent fd gives -- so a read
+/// consequence rather than a second payoff.** Every accessor but
+/// [`with_entry`] has to say which kind it wants ([`with_stream`],
+/// [`with_listener`], [`with_tls`]), and asking for the wrong one collapses
+/// into the same `None` an absent fd gives; [`try_read`] and [`try_write`],
+/// which take any entry through [`with_entry`], give a listener that `None`
+/// themselves. So a read
 /// against a listener fd produces exactly what a closed, stale or forged fd
 /// produces: [`closed_fd_error`]'s status `OTHER`, with the message "socket is
 /// not open". Bit for bit the same answer, at the Nova boundary and here. The
@@ -152,9 +178,21 @@ use std::time::{Duration, Instant};
 /// for the same statement where the status is actually produced, and
 /// `reading_a_listener_fd_is_an_error_not_a_stream_read` for the test that
 /// pins it.
+///
+/// **The third kind, `Tls`, is a stream with a TLS client session beside it**
+/// (6.5b): a [`TlsSession`](crate::tls::TlsSession) trait object, whose one
+/// implementation is `crate::tls`'s `TlsSock`, boxed because a
+/// `rustls::ClientConnection` is about a kilobyte and the other two kinds are
+/// a descriptor each, and a trait object so that the box is made in one
+/// place, [`start_tls`], by the handshake from a `Stream` entry under the
+/// same fd. Reads, writes and close dispatch on it ([`try_read`],
+/// [`try_write`], [`nova_rt_net_close`]) through its vtable, naming no TLS
+/// step, so a program that never shakes hands links none; every other
+/// accessor finds it the wrong kind.
 enum Sock {
     Stream(TcpStream),
     Listener(TcpListener),
+    Tls(Box<dyn crate::tls::TlsSession>),
 }
 
 thread_local! {
@@ -212,6 +250,77 @@ fn with_listener<R>(fd: i64, f: impl FnOnce(&mut TcpListener) -> R) -> Option<R>
     })
 }
 
+/// Run `f` against the entry behind `fd`, whatever its kind: `None` only
+/// when the table holds nothing under `fd`.
+///
+/// The one accessor that does not choose a kind, for the two operations that
+/// serve more than one: [`try_read`] and [`try_write`], which take a `Stream`
+/// and a `Tls` entry alike and find a `Listener` the wrong kind, each with
+/// one lookup a poll. Same fallible borrow as [`with_stream`].
+fn with_entry<R>(fd: i64, f: impl FnOnce(&mut Sock) -> R) -> Option<R> {
+    SOCKETS.with(|sockets| {
+        let Ok(mut sockets) = sockets.try_borrow_mut() else {
+            crate::task::abort_with("nova_rt_net: handle table is already borrowed")
+        };
+        sockets.get_mut(&fd).map(f)
+    })
+}
+
+/// Run `f` against the TLS entry behind `fd`. Same collapse of absent and
+/// wrong kind into one `None` as [`with_stream`]: `crate::tls`'s handshake
+/// takes its later steps through this, and a `Stream` or `Listener` entry
+/// there is "socket is not open".
+///
+/// `f` runs inside the table's borrow, so it must not touch the table again;
+/// `crate::tls`'s steps do not, and a step that panics is caught inside `f`,
+/// its entry removed by the caller once the borrow has ended.
+pub(crate) fn with_tls<R>(
+    fd: i64,
+    f: impl FnOnce(&mut dyn crate::tls::TlsSession) -> R,
+) -> Option<R> {
+    SOCKETS.with(|sockets| {
+        let Ok(mut sockets) = sockets.try_borrow_mut() else {
+            crate::task::abort_with("nova_rt_net: handle table is already borrowed")
+        };
+        match sockets.get_mut(&fd) {
+            Some(Sock::Tls(tls)) => Some(f(tls.as_mut())),
+            _ => None,
+        }
+    })
+}
+
+/// Make the `Stream` entry behind `fd` a `Tls` entry, under the same fd, with
+/// the session `begin` makes for its stream: the first poll of
+/// `crate::tls`'s handshake. **The one place a `Tls` entry's box is made**
+/// ([`Sock`]), so that only the handshake reaches the TLS steps by name.
+///
+/// `Err` with [`closed_fd_error`]'s status when `fd` is not a `Stream` --
+/// absent, a listener, or a TLS entry already (spec 6.5b §3.2, R25) -- and
+/// `Err` with `begin`'s own value when it cannot make one, the entry then
+/// left a `Stream` as it was. `begin` runs inside the table's borrow and is
+/// given the stream only to read its peer, so it must not touch the table.
+pub(crate) fn start_tls<E>(
+    fd: i64,
+    begin: impl FnOnce(&TcpStream) -> Result<rustls::ClientConnection, E>,
+    not_a_stream: impl FnOnce() -> E,
+) -> Result<(), E> {
+    SOCKETS.with(|sockets| {
+        let Ok(mut sockets) = sockets.try_borrow_mut() else {
+            crate::task::abort_with("nova_rt_net: handle table is already borrowed")
+        };
+        let conn = match sockets.get(&fd) {
+            Some(Sock::Stream(tcp)) => begin(tcp)?,
+            _ => return Err(not_a_stream()),
+        };
+        if let Some(Sock::Stream(tcp)) = sockets.remove(&fd) {
+            let session: Box<dyn crate::tls::TlsSession> =
+                Box::new(crate::tls::TlsSock { tcp, conn });
+            sockets.insert(fd, Sock::Tls(session));
+        }
+        Ok(())
+    })
+}
+
 /// Allocate a fresh, never-reused fd for `sock` and insert it into the
 /// table. Mirrors `file.rs`'s `register_new_file` exactly, including the
 /// fallible-borrow reasoning: a `RefCell` failure here would cross a generated
@@ -249,13 +358,27 @@ fn register_new_socket(sock: Sock) -> i64 {
 /// kind-checked accessors exist to stop a *read* from treating a listener as
 /// a stream; releasing a handle needs no such distinction, since dropping
 /// either closes exactly one OS handle.
-fn remove_socket(fd: i64) {
+///
+/// **A TLS entry removed here sends no `close_notify`**: this is the path of
+/// a session whose TLS step panicked (`crate::tls`), which is dropped and
+/// never reused. [`nova_rt_net_close`] takes a TLS entry out through
+/// [`take_socket`] instead, to send its `close_notify` once the table's
+/// borrow has ended.
+pub(crate) fn remove_socket(fd: i64) {
+    drop(take_socket(fd));
+}
+
+/// Take `fd`'s entry out of the table and hand it back, the table's borrow
+/// ended, so that dropping it -- and, for a TLS entry, sending its
+/// `close_notify` first -- runs outside the borrow. `None` when the table
+/// holds nothing under `fd`.
+fn take_socket(fd: i64) -> Option<Sock> {
     SOCKETS.with(|sockets| {
         let Ok(mut sockets) = sockets.try_borrow_mut() else {
             crate::task::abort_with("nova_rt_net: handle table is already borrowed")
         };
-        sockets.remove(&fd);
-    });
+        sockets.remove(&fd)
+    })
 }
 
 /// Stash `n` as an 8-byte little-endian `Bytes` payload in `Slot::Buffer`.
@@ -288,8 +411,9 @@ fn remove_socket(fd: i64) {
 /// trades a claim that goes stale for one that is wrong** -- so this names its
 /// members and quantifies only over the thing it actually covers. `file.rs`'s
 /// own copy carries the same multiple use, for `open`'s fd and `write`'s
-/// count.
-fn stash_i64(n: i64) {
+/// count. `crate::tls`'s write step is a second caller of the same encoding
+/// for a TLS write's count, which is why this is `pub(crate)`.
+pub(crate) fn stash_i64(n: i64) {
     stash(Slot::Buffer, crate::bytes::gc_bytes(&n.to_le_bytes()));
 }
 
@@ -309,7 +433,7 @@ fn stash_i64(n: i64) {
 /// and adding one is a wire-contract change across `fs.rs` and `std/io`
 /// together. A Nova program can still tell the two apart only by the
 /// `message`, which this fabricates as "socket is not open" for both.
-fn closed_fd_error() -> i64 {
+pub(crate) fn closed_fd_error() -> i64 {
     fail(&std::io::Error::other("socket is not open"))
 }
 
@@ -319,20 +443,53 @@ fn closed_fd_error() -> i64 {
 /// receiver, because Nova has no move checking, so a caller can always reach a
 /// second call, and it must find nothing and still succeed.
 ///
-/// **Serves both [`Sock`] variants, which is why this increment's listener
+/// **Serves every [`Sock`] variant, which is why this increment's listener
 /// needs no second close intrinsic**: see [`remove_socket`]'s own doc comment
 /// for why removing by key regardless of variant is right rather than merely
 /// convenient.
 ///
+/// **A TLS entry sends its `close_notify` first, and never waits** (spec 6.5b
+/// §3.1, H27): the entry is taken out of the table, the borrow ended, and its
+/// [`TlsSession::close`](crate::tls::TlsSession::close) queues the alert once
+/// and makes one attempt to write it to the non-blocking socket, whatever
+/// comes of it, before the entry is dropped and its socket closed. A peer
+/// that does not read, or a full send buffer, loses the alert. Still `OK`,
+/// and still idempotent: a second close finds nothing.
+///
 /// # Safety
 /// No pointer argument, so no dereference precondition; marked `unsafe
 /// extern "C"` for uniformity with this crate's other JIT-registered symbols.
 #[no_mangle]
 pub unsafe extern "C" fn nova_rt_net_close(fd: i64) -> i64 {
-    remove_socket(fd);
+    if let Some(Sock::Tls(tls)) = take_socket(fd) {
+        tls.close();
+    }
     OK
 }
 
+/// Test-only: register `stream`, set non-blocking, as a `Stream` entry, and
+/// return its fd -- for `crate::tls`'s tests, which connect with `std`'s
+/// blocking `connect` rather than through this module's future.
+#[cfg(test)]
+pub(crate) fn register_stream_for_test(stream: TcpStream) -> i64 {
+    match stream.set_nonblocking(true) {
+        Ok(()) => register_new_socket(Sock::Stream(stream)),
+        Err(_) => crate::task::abort_with("test setup: set_nonblocking failed"),
+    }
+}
+
+/// Test-only: which kind `fd`'s entry is, "stream", "listener" or "tls", or
+/// "none" when the table holds nothing under it.
+#[cfg(test)]
+pub(crate) fn entry_kind_for_test(fd: i64) -> &'static str {
+    with_entry(fd, |entry| match entry {
+        Sock::Stream(_) => "stream",
+        Sock::Listener(_) => "listener",
+        Sock::Tls(_) => "tls",
+    })
+    .unwrap_or("none")
+}
+
 /// Bind and listen on `addr` ("host:port"), registering a non-blocking
 /// listener in the same table connected streams live in.
 ///
@@ -487,13 +644,13 @@ pub unsafe extern "C" fn nova_rt_net_local_port(fd: i64) -> i64 {
 /// The raw OS handle underneath `stream`, widened to the `RawSocket` this
 /// crate's poller and executor share.
 #[cfg(unix)]
-fn raw_socket_of(stream: &TcpStream) -> RawSocket {
+pub(crate) fn raw_socket_of(stream: &TcpStream) -> RawSocket {
     use std::os::unix::io::AsRawFd;
     RawSocket(i64::from(stream.as_raw_fd()))
 }
 
 #[cfg(windows)]
-fn raw_socket_of(stream: &TcpStream) -> RawSocket {
+pub(crate) fn raw_socket_of(stream: &TcpStream) -> RawSocket {
     use std::os::windows::io::AsRawSocket;
     RawSocket(stream.as_raw_socket() as i64)
 }
@@ -1154,7 +1311,7 @@ pub unsafe extern "C-unwind" fn nova_rt_net_connect_timeout_future(
 // ---------------------------------------------------------------------------
 
 /// What one non-blocking `Read::read` attempt against a socket produced.
-enum ReadStep {
+pub(crate) enum ReadStep {
     /// The attempt settled: success (bytes stashed via `Slot::Buffer`,
     /// truncated to what was actually read -- an **empty** result is EOF, a
     /// **short** one is not) or a real I/O error (`fail`'s status) or the fd
@@ -1162,8 +1319,12 @@ enum ReadStep {
     /// do but report this status.
     Done(i64),
     /// The fd is open but has nothing to read right now. Carries the raw
-    /// socket a caller should park on for `Interest::Read`.
-    WouldBlock(RawSocket),
+    /// socket a caller should park on, and the interest to park with:
+    /// `Interest::Read` for a `Stream`, and for a TLS entry whichever its step
+    /// names -- `Interest::Write` while the session holds records the socket
+    /// has not taken yet (`crate::tls`'s read step), so one park waits on one
+    /// interest.
+    WouldBlock(RawSocket, Interest),
 }
 
 /// One non-blocking `Read::read` attempt against `fd`, truncating and
@@ -1187,31 +1348,48 @@ enum ReadStep {
 /// negative value aborts rather than wrapping into an enormous allocation
 /// request. A large `max` still allocates the whole capacity eagerly before
 /// any read happens, the identical known asymmetry those two already carry.
+///
+/// **One lookup, then the entry's kind** (6.5b): a `Stream` makes the one
+/// `Read::read` above; a `Tls` entry runs its session's `read_step`, which
+/// reads the session's plaintext first, then flushes what the session holds,
+/// then reads the socket, and stashes its bytes the same way; a `Listener` is
+/// the wrong kind, as an absent fd is. A TLS step that panicked leaves its
+/// entry to be removed here, once the table's borrow has ended, and is a TLS
+/// failure.
 fn try_read(fd: i64, max: i64) -> ReadStep {
     let Ok(cap) = usize::try_from(max) else {
         crate::task::abort_with("nova_rt_net: read: negative maximum")
     };
     let mut buf = vec![0u8; cap];
-    let outcome = with_stream(fd, |stream| match std::io::Read::read(stream, &mut buf) {
-        Ok(n) => {
-            buf.truncate(n);
-            stash(Slot::Buffer, crate::bytes::gc_bytes(&buf));
-            ReadStep::Done(OK)
-        }
-        Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
-            ReadStep::WouldBlock(raw_socket_of(stream))
-        }
-        Err(e) => ReadStep::Done(fail(&e)),
+    let outcome = with_entry(fd, |entry| match entry {
+        Sock::Stream(stream) => Some(Ok(match std::io::Read::read(stream, &mut buf) {
+            Ok(n) => {
+                buf.truncate(n);
+                stash(Slot::Buffer, crate::bytes::gc_bytes(&buf));
+                ReadStep::Done(OK)
+            }
+            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
+                ReadStep::WouldBlock(raw_socket_of(stream), Interest::Read)
+            }
+            Err(e) => ReadStep::Done(fail(&e)),
+        })),
+        Sock::Tls(tls) => Some(tls.read_step(&mut buf)),
+        Sock::Listener(_) => None,
     });
-    match outcome {
-        Some(step) => step,
+    match outcome.flatten() {
+        Some(Ok(step)) => step,
+        Some(Err(crate::tls::Panicked)) => {
+            remove_socket(fd);
+            ReadStep::Done(crate::tls::panicked())
+        }
         None => ReadStep::Done(closed_fd_error()),
     }
 }
 
 /// What one non-blocking `Write::write` attempt against a socket produced.
-/// Mirrors [`ReadStep`] exactly, against the opposite direction.
-enum WriteStep {
+/// Mirrors [`ReadStep`], against the opposite direction; a write parks on
+/// `Interest::Write` alone, for a `Stream` and a TLS entry alike.
+pub(crate) enum WriteStep {
     Done(i64),
     WouldBlock(RawSocket),
 }
@@ -1224,19 +1402,35 @@ enum WriteStep {
 /// no partial write. See `io.rs`'s own `write_and_stash` doc comment for the
 /// full contract this mirrors; a caller of this boundary that wants a
 /// guaranteed full write must loop on the returned count itself.
-fn try_write(fd: i64, bytes: &[u8]) -> WriteStep {
-    let outcome = with_stream(fd, |stream| match std::io::Write::write(stream, bytes) {
-        Ok(n) => {
-            stash_i64(n as i64);
-            WriteStep::Done(OK)
-        }
-        Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
-            WriteStep::WouldBlock(raw_socket_of(stream))
-        }
-        Err(e) => WriteStep::Done(fail(&e)),
+///
+/// **One lookup, then the entry's kind** (6.5b), as [`try_read`]: a `Stream`
+/// makes the one `Write::write` above and ignores `queued`; a `Tls` entry
+/// runs its session's `write_step`, which flushes what the session holds,
+/// queues the plaintext once -- `queued`, the write future's third slot,
+/// recording how much, -1 until then -- and flushes until nothing is left, so
+/// a TLS write is done when its bytes have reached the socket, as a stream's
+/// is, and no poll queues them twice.
+fn try_write(fd: i64, bytes: &[u8], queued: &mut i64) -> WriteStep {
+    let outcome = with_entry(fd, |entry| match entry {
+        Sock::Stream(stream) => Some(Ok(match std::io::Write::write(stream, bytes) {
+            Ok(n) => {
+                stash_i64(n as i64);
+                WriteStep::Done(OK)
+            }
+            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
+                WriteStep::WouldBlock(raw_socket_of(stream))
+            }
+            Err(e) => WriteStep::Done(fail(&e)),
+        })),
+        Sock::Tls(tls) => Some(tls.write_step(bytes, queued)),
+        Sock::Listener(_) => None,
     });
-    match outcome {
-        Some(step) => step,
+    match outcome.flatten() {
+        Some(Ok(step)) => step,
+        Some(Err(crate::tls::Panicked)) => {
+            remove_socket(fd);
+            WriteStep::Done(crate::tls::panicked())
+        }
         None => WriteStep::Done(closed_fd_error()),
     }
 }
@@ -1261,9 +1455,13 @@ const _: () = assert!(READ_STATE_SIZE >= (READ_SLOT_MAX + 1) * 8);
 /// [`ReadStep::Done`] on the very first call and this never parks at all.
 ///
 /// Must not unwind, as every other `PollFn` in this crate must not: every
-/// fallible step -- the borrow inside [`try_read`]/`with_stream`, and the I/O call
-/// itself -- already returns a value this function maps into a status rather
-/// than unwrapping.
+/// fallible step -- the borrow inside [`try_read`]/`with_entry`, and the I/O
+/// call itself -- already returns a value this function maps into a status
+/// rather than unwrapping, and a TLS entry's step catches a panic of its
+/// library's (`crate::tls`).
+///
+/// It parks on the interest [`try_read`] names: `Interest::Read`, or for a TLS
+/// entry whose session still holds records for the socket, `Interest::Write`.
 unsafe extern "C-unwind" fn poll_read(state: *mut u8, _task_ctx: *mut u8) -> i64 {
     let slots = state as *mut i64;
     // SAFETY: `state` is the object `nova_rt_net_read_future` built, at least
@@ -1276,8 +1474,8 @@ unsafe extern "C-unwind" fn poll_read(state: *mut u8, _task_ctx: *mut u8) -> i64
             unsafe { slots.add(STATE_SLOT_OUTPUT).write(status) };
             POLL_READY
         }
-        ReadStep::WouldBlock(socket) => {
-            stage_io_park(socket, Interest::Read, None);
+        ReadStep::WouldBlock(socket, interest) => {
+            stage_io_park(socket, interest, None);
             POLL_PENDING
         }
     }
@@ -1317,11 +1515,17 @@ pub unsafe extern "C-unwind" fn nova_rt_net_read_future(fd: i64, max: i64) -> *m
 const WRITE_SLOT_FD: usize = STATE_SLOT_TEMPS;
 const WRITE_SLOT_BYTES: usize = STATE_SLOT_TEMPS + 1;
 
-/// State size for a write future: the ABI minimum plus the two temp slots
-/// holding `fd` and the `bytes` pointer.
-const WRITE_STATE_SIZE: usize = STATE_MIN_SIZE + 16;
+/// How many of the bytes a TLS write has queued in its session, -1 until it
+/// has (spec 6.5b §3.1, R9): written once, by the poll that queues them, so a
+/// TLS write that parks while it flushes never queues them again. A `Stream`
+/// write never reads it.
+const WRITE_SLOT_QUEUED: usize = STATE_SLOT_TEMPS + 2;
 
-const _: () = assert!(WRITE_STATE_SIZE >= (WRITE_SLOT_BYTES + 1) * 8);
+/// State size for a write future: the ABI minimum plus the three temp slots
+/// holding `fd`, the `bytes` pointer and the count queued.
+const WRITE_STATE_SIZE: usize = STATE_MIN_SIZE + 24;
+
+const _: () = assert!(WRITE_STATE_SIZE >= (WRITE_SLOT_QUEUED + 1) * 8);
 
 /// The write future's poll function. Mirrors [`poll_read`] exactly, against
 /// the opposite direction and interest -- see that function's own doc comment
@@ -1337,7 +1541,12 @@ unsafe extern "C-unwind" fn poll_write(state: *mut u8, _task_ctx: *mut u8) -> i6
     // never overwritten across this future's whole life, so it is still the
     // original pointer on every poll.
     let bytes = unsafe { crate::bytes::as_bytes(ptr) };
-    match try_write(fd, bytes) {
+    // SAFETY: same object; the slot `nova_rt_net_write_future` set to -1.
+    let mut queued = unsafe { slots.add(WRITE_SLOT_QUEUED).read() };
+    let step = try_write(fd, bytes, &mut queued);
+    // SAFETY: same object; read back by this future's next poll, if any.
+    unsafe { slots.add(WRITE_SLOT_QUEUED).write(queued) };
+    match step {
         WriteStep::Done(status) => {
             // SAFETY: same object, output slot.
             unsafe { slots.add(STATE_SLOT_OUTPUT).write(status) };
@@ -1365,11 +1574,12 @@ pub unsafe extern "C-unwind" fn nova_rt_net_write_future(
 ) -> *mut u8 {
     let poll: PollFn = poll_write;
     build_future(poll, WRITE_STATE_SIZE, |slots| {
-        // SAFETY: `slots` addresses a live `WRITE_STATE_SIZE` block, and both
-        // slots are in bounds by the assertion above.
+        // SAFETY: `slots` addresses a live `WRITE_STATE_SIZE` block, and all
+        // three slots are in bounds by the assertion above.
         unsafe {
             slots.add(WRITE_SLOT_FD).write(fd);
             slots.add(WRITE_SLOT_BYTES).write(bytes as i64);
+            slots.add(WRITE_SLOT_QUEUED).write(-1);
         }
     })
 }
@@ -1496,7 +1706,7 @@ unsafe extern "C-unwind" fn poll_read_timeout(state: *mut u8, _task_ctx: *mut u8
             unsafe { slots.add(STATE_SLOT_OUTPUT).write(status) };
             POLL_READY
         }
-        ReadStep::WouldBlock(socket) => {
+        ReadStep::WouldBlock(socket, interest) => {
             let remaining_ms = deadline_ms.saturating_sub(now_epoch_ms());
             if remaining_ms <= 0 {
                 let status = fail(&std::io::Error::new(
@@ -1509,7 +1719,7 @@ unsafe extern "C-unwind" fn poll_read_timeout(state: *mut u8, _task_ctx: *mut u8
             }
             stage_io_park(
                 socket,
-                Interest::Read,
+                interest,
                 Some(instant_from_remaining_ms(remaining_ms)),
             );
             POLL_PENDING
@@ -1522,11 +1732,15 @@ unsafe extern "C-unwind" fn poll_read_timeout(state: *mut u8, _task_ctx: *mut u8
 /// nothing to read first. Otherwise identical to [`nova_rt_net_read_future`],
 /// including EOF/short-read semantics and where the bytes land on success.
 ///
-/// Stages `Wait::Io { socket, interest: Interest::Read, deadline: Some(_) }`
-/// through `task.rs`'s `stage_io_park` seam -- one of the two operations in
-/// this module that pass a deadline through it, with a connect that has one
-/// (`nova_rt_net_connect_timeout_future`); `std/net`'s `connect`, plain
-/// `read`, plain `write` and `accept` each stage `None`.
+/// Stages `Wait::Io { socket, interest, deadline: Some(_) }` through
+/// `task.rs`'s `stage_io_park` seam, `interest` being what [`try_read`]
+/// names: `Interest::Read` for a stream, and for a TLS entry
+/// `Interest::Write` while its session's records wait for the socket (6.5b),
+/// so the deadline rides every park either way. One of the three operations
+/// that pass a deadline through that seam, with a connect that has one
+/// (`nova_rt_net_connect_timeout_future`) and `crate::tls`'s handshake;
+/// `std/net`'s `connect`, plain `read`, plain `write` and `accept` each stage
+/// `None`.
 ///
 /// # Safety
 /// No pointer argument, so no dereference precondition beyond `build_future`'s
diff --git a/crates/nova-runtime/src/task.rs b/crates/nova-runtime/src/task.rs
index f8932c1c..0c913e1d 100644
--- a/crates/nova-runtime/src/task.rs
+++ b/crates/nova-runtime/src/task.rs
@@ -713,13 +713,18 @@ fn stage_park(wait: Wait) {
 /// `net.rs` calls this from six production sites, in five poll functions:
 /// two in `poll_connect`'s `connecting` (`Interest::Write`, for a socket in
 /// progress and for the next address tried, each passing the connect's
-/// deadline when it has one), and one each in `poll_read` (`Interest::Read`),
-/// `poll_write` (`Interest::Write`), `poll_read_timeout` (`Interest::Read`,
-/// always with a `deadline`) and `poll_accept` (`Interest::Read`, because
-/// accept-readiness *is* read-readiness on both `select` and `WSAPoll`, which
-/// is why a listening socket needed no third `Interest`). A connect whose
-/// name is still being looked up parks through [`stage_deadline_park`]
-/// instead. An earlier `#[allow(dead_code)]` here recorded that no caller
+/// deadline when it has one), and one each in `poll_read`, `poll_write`
+/// (`Interest::Write`), `poll_read_timeout` (always with a `deadline`) and
+/// `poll_accept` (`Interest::Read`, because accept-readiness *is*
+/// read-readiness on both `select` and `WSAPoll`, which is why a listening
+/// socket needed no third `Interest`). `poll_read` and `poll_read_timeout`
+/// park on the interest their read step names: `Interest::Read`, or, for a
+/// TLS entry whose session still holds records for the socket,
+/// `Interest::Write` (6.5b). `tls.rs` adds a seventh site, in its
+/// handshake's poll function: `Interest::Read` or `Interest::Write`, as the
+/// handshake's step names, always with the handshake's deadline when it has
+/// one. A connect whose name is still being looked up parks through
+/// [`stage_deadline_park`] instead. An earlier `#[allow(dead_code)]` here recorded that no caller
 /// existed yet; it has been removed with its reason rather than left to mask a
 /// real dead-code finding.
 pub(crate) fn stage_io_park(socket: RawSocket, interest: Interest, deadline: Option<Instant>) {
@@ -1725,7 +1730,11 @@ fn deadline_nanos_from_now(nanos: i64) -> i64 {
 /// re-stage the same broken `Instant::now()` -- forever, burning CPU with no
 /// progress. See [`furthest_representable_instant`] for why its answer does
 /// not have that problem.
-fn instant_from_deadline_nanos(deadline: i64) -> Instant {
+///
+/// `pub(crate)` since 6.5b: `crate::tls`'s handshake keeps its deadline in
+/// the same epoch-nanoseconds as a sleep keeps its own, and stages it through
+/// this conversion, the same guarantee included.
+pub(crate) fn instant_from_deadline_nanos(deadline: i64) -> Instant {
     let ns = u64::try_from(deadline).unwrap_or(0);
     furthest_representable_instant(crate::time::epoch(), Duration::from_nanos(ns))
 }
diff --git a/crates/nova-runtime/src/tls.rs b/crates/nova-runtime/src/tls.rs
new file mode 100644
index 00000000..542d2e08
--- /dev/null
+++ b/crates/nova-runtime/src/tls.rs
@@ -0,0 +1,1847 @@
+//! TLS client sessions for `std/http`'s HTTPS: the configuration, the steps a
+//! TLS entry of `net.rs`'s socket table takes when it is read, written and
+//! closed, and the handshake that makes one (spec
+//! `docs/superpowers/specs/2026-12-11-phase-6-5b-https-for-the-http-client-design.md`
+//! §3.1 to §3.3, ADR 0068).
+//!
+//! # A session beside its stream, under the same descriptor
+//!
+//! A TLS entry is a [`TlsSock`]: the connected `TcpStream` and the
+//! `rustls::ClientConnection` that speaks TLS over it. The handshake
+//! ([`nova_rt_net_tls_handshake_future`]) makes one from a `Stream` entry
+//! without changing its descriptor, so `std/net`'s `TcpStream { fd }` goes on
+//! naming it, and the `read`, `write`, `read_timeout` and `close` intrinsics
+//! serve it unchanged: `net.rs` looks the entry up and calls a TLS one's
+//! [`TlsSession::read_step`], [`TlsSession::write_step`] or
+//! [`TlsSession::close`]. Nothing here keeps a table of its own: the session
+//! lives where every socket lives, in `net.rs`'s `thread_local!` table (ADR
+//! 0009), and no Nova pointer lives in `rustls`'s state -- a write's
+//! plaintext is copied into the session, and a read's is copied out into a
+//! fresh `Bytes`.
+//!
+//! # A trait object, made by the handshake alone
+//!
+//! The table holds a TLS entry as a `Box<dyn TlsSession>`, and the one place
+//! that makes one is `net.rs`'s `start_tls`, which only the handshake calls.
+//! So `net.rs`'s read, write and close reach the steps below through the
+//! entry's vtable, never by name, and a program that never calls the
+//! handshake -- every program but those that reach `std/http`'s HTTPS --
+//! references none of `rustls`'s record layer, which the link's
+//! `--gc-sections` then leaves out (spec §3.6, H19). With the steps named
+//! from `net.rs`'s plain paths instead, every program that reads, writes or
+//! closes a socket linked them: about 300 KB of `std/http`'s plain client.
+//!
+//! # The steps, each one attempt at a time
+//!
+//! Every step makes one non-blocking attempt at each thing it needs and
+//! either settles or names the one interest to park on, as `net.rs`'s steps
+//! do, looping while it makes progress:
+//!
+//! - **The read** ([`TlsSession::read_step`]): the session's plaintext first -- bytes, or
+//!   the end after the peer's `close_notify` (an empty read), or the end
+//!   without it (`INVALID_DATA`, "the connection closed without TLS
+//!   close_notify"); then a flush of what the session holds for the socket,
+//!   parking on write readiness; then the socket, parking on read readiness,
+//!   and the records it gave processed. So a read never parks while the
+//!   session holds plaintext, which would wait for nothing, and never parks
+//!   on the socket while an alert or a post-handshake message waits to go
+//!   out (R10).
+//! - **The write** ([`TlsSession::write_step`]): a flush of what is pending; the
+//!   plaintext queued once, its count kept in the write future's third slot,
+//!   so a write that parks while it flushes never queues it again (R9); then
+//!   a flush until nothing is left. A TLS write is done when its bytes have
+//!   reached the socket, as a stream's is.
+//! - **The close** ([`TlsSession::close`]): `close_notify` queued once and one attempt to
+//!   write it, whatever comes of it, then the socket closed (H27). It never
+//!   waits.
+//! - **The handshake** ([`nova_rt_net_tls_handshake_future`]): a flush, then
+//!   done once the session is no longer handshaking, else the socket read
+//!   and processed. Every park carries the handshake's deadline, kept in
+//!   nanoseconds as a sleep keeps its own (R8), so a socket the poller cannot
+//!   watch still ends at it; only an `ms` below 0, which the client never
+//!   gives, means no deadline.
+//!
+//! A TLS failure is `INVALID_DATA` with `rustls`'s words -- alone in the
+//! handshake, whose caller prefixes them, and after "TLS failed: " on a read
+//! or a write -- once the alert `rustls` queued has had one attempt to go
+//! out. The runtime's own words replace the two of `rustls`'s that are about
+//! the socket rather than TLS: the end of the stream in a handshake and in a
+//! read (R5). No status is new: the numbering is a contract with `std/io`
+//! (R4).
+//!
+//! # The configuration, once a thread
+//!
+//! Built lazily at a thread's first handshake and kept for it (R11), as every
+//! runtime table is kept per thread: `rustls`'s `ring` provider through
+//! `builder_with_provider`, never `builder()`, whose process-wide provider
+//! can panic when a build enables two (R14); TLS 1.3 and 1.2 (H25); Mozilla's
+//! roots from `webpki-roots`, built in (H17), with no system store and no
+//! revocation; no client certificate; ALPN `http/1.1` (H26); `rustls`'s
+//! default resumption, in memory, so a thread's later handshakes to a server
+//! may resume (H24), and no early data; SNI for a name, none for an address.
+//!
+//! # `NOVA_TEST_TLS_ROOTS`: the tests' CA, for loopback peers alone
+//!
+//! The variable names a PEM file of certificates the HTTPS tests trust (H20,
+//! R11, R12). A handshake whose socket's peer is a loopback address
+//! (`127.0.0.0/8` or `::1`) uses a second configuration, the first with the
+//! file's certificates added to its roots; any other peer gets the first,
+//! whatever the variable says, so the variable cannot make a remote server
+//! trusted. It is the peer that is checked, not the host's spelling:
+//! `localhost` reaches a loopback peer and is one. The variable is read once
+//! a thread, when its first handshake to a loopback peer builds that second
+//! configuration; unset or empty, loopback peers get the first. A file that
+//! cannot be used -- unreadable, holding no certificate, or one its parser or
+//! the root store refuses -- fails every handshake to a loopback peer on that
+//! thread, `OTHER`, "NOVA_TEST_TLS_ROOTS: " and why, so a test set up wrong
+//! says so. **It is not promised**: like every `NOVA_` variable that serves
+//! Nova's own tests and tools (`docs/stability.md`), it may change or go
+//! without notice, and it is documented here and in ADR 0068 alone, not in
+//! the docs that serve programs.
+//!
+//! # No unwinding
+//!
+//! A poll function must not unwind (`task.rs`'s `PollFn`), and `rustls`
+//! forbids unsafe code but is not panic-free by contract. So each step, the
+//! configuration's build and the close run inside `catch_unwind` (R13): a
+//! caught panic removes the entry, closing its socket, and is a TLS failure,
+//! `OTHER`, "TLS failed: the TLS library panicked". The default panic hook
+//! still prints the panic. `no_tls_intrinsic_can_panic` holds this file's
+//! production text to the needles `net.rs`'s guard holds its own to.
+
+use crate::fs::{fail, stash, Slot, OK};
+use crate::net::{raw_socket_of, ReadStep, WriteStep};
+use crate::poll::{Interest, RawSocket};
+use crate::task::{
+    build_future, stage_io_park, PollFn, POLL_PENDING, POLL_READY, STATE_MIN_SIZE,
+    STATE_SLOT_OUTPUT, STATE_SLOT_TAG, STATE_SLOT_TEMPS,
+};
+use crate::NovaStr;
+use rustls::pki_types::pem::PemObject;
+use rustls::pki_types::{CertificateDer, ServerName};
+use rustls::{ClientConfig, ClientConnection, RootCertStore};
+use std::cell::OnceCell;
+use std::io::{ErrorKind, Read, Write};
+use std::net::{IpAddr, TcpStream};
+use std::panic::{catch_unwind, AssertUnwindSafe};
+use std::path::{Path, PathBuf};
+use std::sync::Arc;
+
+/// A TLS entry of `net.rs`'s socket table: the connected stream and the
+/// client session over it, under the stream's own descriptor. The table
+/// holds it as a [`TlsSession`], boxed by `net.rs`'s `start_tls` alone.
+pub(crate) struct TlsSock {
+    pub(crate) tcp: TcpStream,
+    pub(crate) conn: ClientConnection,
+}
+
+/// What `net.rs`'s socket table holds for a TLS entry, and the steps its
+/// read, write and close take through it: a trait object, so that only the
+/// handshake, which makes it (`net.rs`'s `start_tls`), names the steps, and a
+/// program that never shakes hands links none of them (this module's doc).
+/// [`TlsSock`] is its one implementation. Each step runs inside
+/// `catch_unwind`; a caught panic is [`Panicked`], and the caller removes
+/// the entry once the table's borrow has ended.
+pub(crate) trait TlsSession {
+    /// The read (`net.rs`'s `try_read`) into `buf`, whose length is the
+    /// read's maximum: this module doc's read step.
+    fn read_step(&mut self, buf: &mut Vec<u8>) -> Result<ReadStep, Panicked>;
+    /// The write (`net.rs`'s `try_write`) of `bytes`: this module doc's write
+    /// step. `queued` is the write future's count queued, -1 until this
+    /// queues the bytes.
+    fn write_step(&mut self, bytes: &[u8], queued: &mut i64) -> Result<WriteStep, Panicked>;
+    /// The close of an entry `net.rs`'s close has taken out of its table:
+    /// `close_notify` queued once and one attempt to write it, then the
+    /// socket closed (H27). Never waits.
+    fn close(self: Box<Self>);
+    /// The handshake's steps on one poll, after its first has made the
+    /// session ([`handshake_steps`]).
+    fn handshake_step(&mut self) -> Result<HandshakeStep, Panicked>;
+    /// Test-only: the session itself, for the tests that look inside it.
+    #[cfg(test)]
+    fn conn_for_test(&mut self) -> &mut ClientConnection;
+}
+
+impl TlsSession for TlsSock {
+    fn read_step(&mut self, buf: &mut Vec<u8>) -> Result<ReadStep, Panicked> {
+        catch_unwind(AssertUnwindSafe(|| {
+            #[cfg(test)]
+            panic_if_asked_for_test();
+            read_steps(self, buf)
+        }))
+        .map_err(|_| Panicked)
+    }
+
+    fn write_step(&mut self, bytes: &[u8], queued: &mut i64) -> Result<WriteStep, Panicked> {
+        catch_unwind(AssertUnwindSafe(|| {
+            #[cfg(test)]
+            panic_if_asked_for_test();
+            write_steps(self, bytes, queued)
+        }))
+        .map_err(|_| Panicked)
+    }
+
+    /// After a fatal alert, `rustls` queues nothing more, so a session that
+    /// failed has sent its alert alone.
+    fn close(mut self: Box<Self>) {
+        let _ = catch_unwind(AssertUnwindSafe(|| {
+            self.conn.send_close_notify();
+            let _ = self.conn.write_tls(&mut self.tcp);
+        }));
+    }
+
+    fn handshake_step(&mut self) -> Result<HandshakeStep, Panicked> {
+        catch_unwind(AssertUnwindSafe(|| {
+            #[cfg(test)]
+            panic_if_asked_for_test();
+            handshake_steps(self)
+        }))
+        .map_err(|_| Panicked)
+    }
+
+    #[cfg(test)]
+    fn conn_for_test(&mut self) -> &mut ClientConnection {
+        &mut self.conn
+    }
+}
+
+/// A TLS step panicked, and the panic was caught: its entry is to be removed
+/// by the caller once the table's borrow has ended, and the step reported
+/// with [`panicked`].
+pub(crate) struct Panicked;
+
+/// The status and message of a TLS step that panicked: `OTHER`, "TLS failed:
+/// the TLS library panicked".
+pub(crate) fn panicked() -> i64 {
+    fail(&std::io::Error::other(
+        "TLS failed: the TLS library panicked",
+    ))
+}
+
+/// The variable naming the tests' extra roots (this module's doc).
+const TEST_ROOTS_VAR: &str = "NOVA_TEST_TLS_ROOTS";
+
+/// The runtime's words for a connection that ends without the peer's
+/// `close_notify`, in place of `rustls`'s, which carry a URL (R5).
+const NO_CLOSE_NOTIFY: &str = "the connection closed without TLS close_notify";
+
+/// The runtime's words for a connection that ends during the handshake, in
+/// place of the bare `UnexpectedEof` `rustls`'s own loop gives (R5).
+const CLOSED_IN_HANDSHAKE: &str = "the connection closed during the TLS handshake";
+
+/// The handshake's words at its deadline, which the client replaces with its
+/// own.
+const HANDSHAKE_TIMED_OUT: &str = "the TLS handshake took longer than its deadline";
+
+/// `INVALID_DATA` with `message`: what TLS refuses.
+fn invalid_data(message: String) -> i64 {
+    fail(&std::io::Error::new(ErrorKind::InvalidData, message))
+}
+
+/// `INVALID_DATA`, "TLS failed: " and `words`: a TLS failure on a read or a
+/// write, after the handshake.
+fn tls_failed(words: &str) -> i64 {
+    let mut message = String::with_capacity(words.len() + 12);
+    message.push_str("TLS failed: ");
+    message.push_str(words);
+    invalid_data(message)
+}
+
+/// What one flush of the records a session holds for its socket came to.
+enum Flushed {
+    /// Nothing is left.
+    Done,
+    /// The socket took no more: park on its write readiness.
+    Park(RawSocket),
+    /// The socket failed, with this status.
+    Failed(i64),
+}
+
+/// Write the records `tls`'s session holds to its socket until none is left
+/// or the socket takes no more.
+fn flush(tls: &mut TlsSock) -> Flushed {
+    while tls.conn.wants_write() {
+        match tls.conn.write_tls(&mut tls.tcp) {
+            Ok(_) => {}
+            Err(e) if e.kind() == ErrorKind::WouldBlock => {
+                return Flushed::Park(raw_socket_of(&tls.tcp));
+            }
+            Err(e) => return Flushed::Failed(fail(&e)),
+        }
+    }
+    Flushed::Done
+}
+
+/// The read step: plaintext first, then the flush, then the socket, looping
+/// while the socket gives records (spec §3.1, R10).
+fn read_steps(tls: &mut TlsSock, buf: &mut Vec<u8>) -> ReadStep {
+    loop {
+        match tls.conn.reader().read(buf.as_mut_slice()) {
+            Ok(n) => {
+                buf.truncate(n);
+                stash(Slot::Buffer, crate::bytes::gc_bytes(buf.as_slice()));
+                return ReadStep::Done(OK);
+            }
+            Err(e) if e.kind() == ErrorKind::WouldBlock => {}
+            Err(e) if e.kind() == ErrorKind::UnexpectedEof => {
+                return ReadStep::Done(invalid_data(String::from(NO_CLOSE_NOTIFY)));
+            }
+            Err(e) => return ReadStep::Done(fail(&e)),
+        }
+        match flush(tls) {
+            Flushed::Done => {}
+            Flushed::Park(socket) => return ReadStep::WouldBlock(socket, Interest::Write),
+            Flushed::Failed(status) => return ReadStep::Done(status),
+        }
+        match tls.conn.read_tls(&mut tls.tcp) {
+            Ok(_) => {}
+            Err(e) if e.kind() == ErrorKind::WouldBlock => {
+                return ReadStep::WouldBlock(raw_socket_of(&tls.tcp), Interest::Read);
+            }
+            Err(e) => return ReadStep::Done(fail(&e)),
+        }
+        if let Err(e) = tls.conn.process_new_packets() {
+            let _ = tls.conn.write_tls(&mut tls.tcp);
+            return ReadStep::Done(tls_failed(&e.to_string()));
+        }
+    }
+}
+
+/// The write step: flush what is pending, queue the plaintext once, flush
+/// until nothing is left (spec §3.1, R9).
+fn write_steps(tls: &mut TlsSock, bytes: &[u8], queued: &mut i64) -> WriteStep {
+    if *queued < 0 {
+        match flush(tls) {
+            Flushed::Done => {}
+            Flushed::Park(socket) => return WriteStep::WouldBlock(socket),
+            Flushed::Failed(status) => return WriteStep::Done(status),
+        }
+        match tls.conn.writer().write(bytes) {
+            Ok(n) => *queued = n as i64,
+            Err(e) => return WriteStep::Done(tls_failed(&e.to_string())),
+        }
+    }
+    match flush(tls) {
+        Flushed::Done => {}
+        Flushed::Park(socket) => return WriteStep::WouldBlock(socket),
+        Flushed::Failed(status) => return WriteStep::Done(status),
+    }
+    crate::net::stash_i64(*queued);
+    WriteStep::Done(OK)
+}
+
+// ---------------------------------------------------------------------------
+// The configuration (spec §3.3).
+// ---------------------------------------------------------------------------
+
+thread_local! {
+    /// This thread's configuration with the bundled roots alone, built at its
+    /// first handshake. A `Result` only so that a build `rustls` refused --
+    /// which this configuration cannot meet -- is a failure, never a panic.
+    static BUNDLED: OnceCell<Result<Arc<ClientConfig>, String>> = const { OnceCell::new() };
+    /// The configuration loopback peers get: [`BUNDLED`]'s, or with
+    /// `NOVA_TEST_TLS_ROOTS`'s certificates added, or why that file cannot
+    /// be used. Built at this thread's first handshake to a loopback peer.
+    static LOOPBACK: OnceCell<Result<Arc<ClientConfig>, String>> = const { OnceCell::new() };
+}
+
+#[cfg(test)]
+thread_local! {
+    /// The tests' seam for `NOVA_TEST_TLS_ROOTS`, which the test threads
+    /// would share through the process's environment: `Some` stands in for
+    /// the variable on this thread, `Some(None)` for its being unset.
+    static TEST_ROOTS_FOR_TEST: std::cell::Cell<Option<Option<PathBuf>>> =
+        const { std::cell::Cell::new(None) };
+    /// When set, every TLS step on this thread panics inside its
+    /// `catch_unwind`, as a library panic would.
+    static PANIC_FOR_TEST: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
+}
+
+/// Test-only: stand in for `NOVA_TEST_TLS_ROOTS` on this thread, `None` for
+/// its being unset. Read when this thread first builds the loopback
+/// configuration, as the variable is.
+#[cfg(test)]
+pub(crate) fn set_test_roots_for_test(path: Option<&Path>) {
+    TEST_ROOTS_FOR_TEST.with(|seam| seam.set(Some(path.map(Path::to_path_buf))));
+}
+
+/// Test-only: make every TLS step on this thread panic, or stop.
+#[cfg(test)]
+pub(crate) fn set_panic_for_test(on: bool) {
+    PANIC_FOR_TEST.with(|seam| seam.set(on));
+}
+
+#[cfg(test)]
+fn panic_if_asked_for_test() {
+    if PANIC_FOR_TEST.with(std::cell::Cell::get) {
+        std::panic::panic_any("a TLS step made to panic by its test");
+    }
+}
+
+/// The configuration for a handshake whose socket's peer is `peer`: the
+/// loopback one for a loopback address, the bundled one for any other, a
+/// function of the address alone (R11). `Err` is why the test roots cannot
+/// be used, for a loopback peer.
+fn config_for(peer: IpAddr) -> Result<Arc<ClientConfig>, String> {
+    if peer.is_loopback() {
+        LOOPBACK.with(|cell| cell.get_or_init(loopback_config).clone())
+    } else {
+        bundled_config()
+    }
+}
+
+/// This thread's configuration with the bundled roots alone.
+fn bundled_config() -> Result<Arc<ClientConfig>, String> {
+    BUNDLED.with(|cell| cell.get_or_init(|| config_with(bundled_roots())).clone())
+}
+
+/// The loopback configuration: the bundled one when `NOVA_TEST_TLS_ROOTS` is
+/// unset or empty, else a second with its certificates added to the roots.
+fn loopback_config() -> Result<Arc<ClientConfig>, String> {
+    match test_roots_path() {
+        None => bundled_config(),
+        Some(path) => config_with(with_test_roots(&path)?),
+    }
+}
+
+/// `NOVA_TEST_TLS_ROOTS`'s path, `None` when it is unset or empty; in a
+/// test, the seam's when it is set.
+fn test_roots_path() -> Option<PathBuf> {
+    #[cfg(test)]
+    {
+        let seam = TEST_ROOTS_FOR_TEST.with(std::cell::Cell::take);
+        TEST_ROOTS_FOR_TEST.with(|cell| cell.set(seam.clone()));
+        if let Some(path) = seam {
+            return path;
+        }
+    }
+    match std::env::var_os(TEST_ROOTS_VAR) {
+        Some(path) if !path.is_empty() => Some(PathBuf::from(path)),
+        _ => None,
+    }
+}
+
+/// Mozilla's roots, from `webpki-roots`.
+fn bundled_roots() -> RootCertStore {
+    RootCertStore {
+        roots: webpki_roots::TLS_SERVER_ROOTS.to_vec(),
+    }
+}
+
+/// The bundled roots with the certificates of the PEM file at `path` added,
+/// or why the file cannot be used, after "NOVA_TEST_TLS_ROOTS: ".
+fn with_test_roots(path: &Path) -> Result<RootCertStore, String> {
+    let mut why = String::from(TEST_ROOTS_VAR);
+    why.push_str(": ");
+    let pem = match std::fs::read(path) {
+        Ok(pem) => pem,
+        Err(e) => {
+            why.push_str("cannot read ");
+            why.push_str(&path.to_string_lossy());
+            why.push_str(": ");
+            why.push_str(&e.to_string());
+            return Err(why);
+        }
+    };
+    let mut roots = bundled_roots();
+    let mut added = 0usize;
+    for cert in CertificateDer::pem_slice_iter(&pem) {
+        let outcome = match cert {
+            Ok(cert) => roots.add(cert).map_err(|e| e.to_string()),
+            Err(e) => Err(e.to_string()),
+        };
+        if let Err(words) = outcome {
+            why.push_str(&words);
+            return Err(why);
+        }
+        added += 1;
+    }
+    if added == 0 {
+        why.push_str(&path.to_string_lossy());
+        why.push_str(" holds no certificate");
+        return Err(why);
+    }
+    Ok(roots)
+}
+
+/// A client configuration over `roots`: the `ring` provider, never the
+/// process-wide one (R14); TLS 1.3 and 1.2; no client certificate; ALPN
+/// `http/1.1`; `rustls`'s default resumption and SNI.
+fn config_with(roots: RootCertStore) -> Result<Arc<ClientConfig>, String> {
+    let provider = Arc::new(rustls::crypto::ring::default_provider());
+    let builder = ClientConfig::builder_with_provider(provider)
+        .with_protocol_versions(rustls::ALL_VERSIONS)
+        .map_err(|e| e.to_string())?;
+    let mut config = builder.with_root_certificates(roots).with_no_client_auth();
+    config.alpn_protocols = vec![b"http/1.1".to_vec()];
+    Ok(Arc::new(config))
+}
+
+/// `host` as the name the server's certificate is checked against: a DNS
+/// name, sent as SNI, or an IP address, for which none is sent. A name
+/// `rustls` refuses is `INVALID_DATA`, "invalid dns name".
+fn server_name_of(host: &str) -> Result<ServerName<'static>, i64> {
+    match ServerName::try_from(host) {
+        Ok(name) => Ok(name.to_owned()),
+        Err(_) => Err(invalid_data(String::from("invalid dns name"))),
+    }
+}
+
+/// The session for a handshake with `host` over `tcp`: its name, the
+/// configuration for its peer, and the `ClientConnection`, which queues the
+/// ClientHello. `Err` is the failure's status.
+fn session_for(tcp: &TcpStream, host: &str) -> Result<ClientConnection, i64> {
+    #[cfg(test)]
+    panic_if_asked_for_test();
+    let name = server_name_of(host)?;
+    let peer = match tcp.peer_addr() {
+        Ok(peer) => peer.ip(),
+        Err(e) => return Err(fail(&e)),
+    };
+    let config = match config_for(peer) {
+        Ok(config) => config,
+        Err(why) => return Err(fail(&std::io::Error::other(why))),
+    };
+    ClientConnection::new(config, name).map_err(|e| invalid_data(e.to_string()))
+}
+
+// ---------------------------------------------------------------------------
+// The handshake's future (spec §3.2).
+// ---------------------------------------------------------------------------
+
+/// The descriptor of the stream to make a TLS entry.
+const HS_SLOT_FD: usize = STATE_SLOT_TEMPS;
+
+/// The host's `NovaStr` pointer, in a scanned slot until the first poll has
+/// read it, then zero, so the state keeps the string no longer than it needs.
+const HS_SLOT_HOST: usize = STATE_SLOT_TEMPS + 1;
+
+/// The `ms` argument until the first poll; then the deadline, in nanoseconds
+/// since `crate::time::epoch()` as a sleep keeps its own, or
+/// [`NO_DEADLINE`].
+const HS_SLOT_DEADLINE: usize = STATE_SLOT_TEMPS + 2;
+
+/// State size for a handshake future: the ABI minimum plus the three temp
+/// slots above.
+const HS_STATE_SIZE: usize = STATE_MIN_SIZE + 24;
+
+const _: () = assert!(HS_STATE_SIZE >= (HS_SLOT_DEADLINE + 1) * 8);
+
+/// The deadline slot's value for `ms` below 0: no deadline. A real deadline
+/// is never negative, `now_nanos` being 0 or more.
+const NO_DEADLINE: i64 = -1;
+
+/// What one poll of a handshake came to.
+enum Handshake {
+    Pending,
+    Done(i64),
+}
+
+/// What the handshake's steps came to, inside the table's borrow.
+pub(crate) enum HandshakeStep {
+    Done(i64),
+    Park(RawSocket, Interest),
+}
+
+/// A handshake's poll function: [`handshake_poll`], its status written to
+/// the output slot once it is done. Must not unwind: every `rustls` call is
+/// inside `catch_unwind`, and every other fallible step returns a value.
+unsafe extern "C-unwind" fn poll_handshake(state: *mut u8, _task_ctx: *mut u8) -> i64 {
+    let slots = state as *mut i64;
+    match handshake_poll(slots) {
+        Handshake::Pending => POLL_PENDING,
+        Handshake::Done(status) => {
+            // SAFETY: `state` is the object the handshake's constructor built,
+            // at least `HS_STATE_SIZE` bytes; this is its output slot.
+            unsafe { slots.add(STATE_SLOT_OUTPUT).write(status) };
+            POLL_READY
+        }
+    }
+}
+
+/// One poll of a handshake. The first fixes the deadline, reads the host and
+/// makes the entry a TLS one ([`begin`]); each, the first included, then
+/// runs [`handshake_steps`] and parks on the interest they name, with the
+/// deadline, or reports `TIMED_OUT` when the deadline has passed by then.
+fn handshake_poll(slots: *mut i64) -> Handshake {
+    // SAFETY: `slots` is the handshake future's own state object, at least
+    // `HS_STATE_SIZE` bytes, so every slot read and written here is in bounds.
+    let (tag, fd) = unsafe {
+        (
+            slots.add(STATE_SLOT_TAG).read(),
+            slots.add(HS_SLOT_FD).read(),
+        )
+    };
+    let deadline = if tag == 0 {
+        // SAFETY: same object; written at construction.
+        let (ms, host) = unsafe {
+            (
+                slots.add(HS_SLOT_DEADLINE).read(),
+                slots.add(HS_SLOT_HOST).read() as *const NovaStr,
+            )
+        };
+        let deadline = deadline_from_now(ms);
+        // SAFETY: `host` is the string the constructor was given, kept alive
+        // by this state object's own scan until the slot is zeroed below.
+        let started = begin(fd, unsafe { crate::as_str(host) });
+        // SAFETY: same object; the host is read, and later polls read the
+        // deadline and the tag.
+        unsafe {
+            slots.add(HS_SLOT_DEADLINE).write(deadline);
+            slots.add(HS_SLOT_HOST).write(0);
+            slots.add(STATE_SLOT_TAG).write(1);
+        }
+        if let Err(status) = started {
+            return Handshake::Done(status);
+        }
+        deadline
+    } else {
+        // SAFETY: same object; the first poll wrote the deadline.
+        unsafe { slots.add(HS_SLOT_DEADLINE).read() }
+    };
+    let step = crate::net::with_tls(fd, |tls| tls.handshake_step());
+    match step {
+        None => Handshake::Done(crate::net::closed_fd_error()),
+        Some(Err(_)) => {
+            crate::net::remove_socket(fd);
+            Handshake::Done(panicked())
+        }
+        Some(Ok(HandshakeStep::Done(status))) => Handshake::Done(status),
+        Some(Ok(HandshakeStep::Park(socket, interest))) => {
+            let at = if deadline == NO_DEADLINE {
+                None
+            } else if crate::time::now_nanos() >= deadline {
+                return Handshake::Done(fail(&std::io::Error::new(
+                    ErrorKind::TimedOut,
+                    HANDSHAKE_TIMED_OUT,
+                )));
+            } else {
+                Some(crate::task::instant_from_deadline_nanos(deadline))
+            };
+            stage_io_park(socket, interest, at);
+            Handshake::Pending
+        }
+    }
+}
+
+/// The deadline `ms` milliseconds from now, in nanoseconds since
+/// `crate::time::epoch()`, saturating; [`NO_DEADLINE`] for `ms` below 0, so
+/// 0 gives up at the first park (R25).
+fn deadline_from_now(ms: i64) -> i64 {
+    if ms < 0 {
+        return NO_DEADLINE;
+    }
+    crate::time::now_nanos().saturating_add(ms.saturating_mul(1_000_000))
+}
+
+/// What stopped a handshake's first poll from making a session.
+enum Refused {
+    Status(i64),
+    Panicked,
+}
+
+/// Make `fd`'s `Stream` entry a TLS entry for `host`: anything but a
+/// `Stream` is "socket is not open" (R25); then the name, the configuration
+/// and the session, inside `catch_unwind`. On a failure the entry stays as it
+/// was, for the caller to close; after a panic it is removed.
+fn begin(fd: i64, host: &str) -> Result<(), i64> {
+    let started = crate::net::start_tls(
+        fd,
+        |tcp| match catch_unwind(AssertUnwindSafe(|| session_for(tcp, host))) {
+            Ok(Ok(conn)) => Ok(conn),
+            Ok(Err(status)) => Err(Refused::Status(status)),
+            Err(_) => Err(Refused::Panicked),
+        },
+        || Refused::Status(crate::net::closed_fd_error()),
+    );
+    match started {
+        Ok(()) => Ok(()),
+        Err(Refused::Status(status)) => Err(status),
+        Err(Refused::Panicked) => {
+            crate::net::remove_socket(fd);
+            Err(panicked())
+        }
+    }
+}
+
+/// The handshake's steps: flush; done once the session is no longer
+/// handshaking, its last flight flushed; else read the socket and process
+/// what it gave, looping while it gives.
+fn handshake_steps(tls: &mut TlsSock) -> HandshakeStep {
+    loop {
+        match flush(tls) {
+            Flushed::Done => {}
+            Flushed::Park(socket) => return HandshakeStep::Park(socket, Interest::Write),
+            Flushed::Failed(status) => return HandshakeStep::Done(status),
+        }
+        if !tls.conn.is_handshaking() {
+            return HandshakeStep::Done(OK);
+        }
+        match tls.conn.read_tls(&mut tls.tcp) {
+            Ok(0) => {
+                return HandshakeStep::Done(fail(&std::io::Error::other(CLOSED_IN_HANDSHAKE)));
+            }
+            Ok(_) => {}
+            Err(e) if e.kind() == ErrorKind::WouldBlock => {
+                return HandshakeStep::Park(raw_socket_of(&tls.tcp), Interest::Read);
+            }
+            Err(e) => return HandshakeStep::Done(fail(&e)),
+        }
+        if let Err(e) = tls.conn.process_new_packets() {
+            let _ = tls.conn.write_tls(&mut tls.tcp);
+            return HandshakeStep::Done(invalid_data(e.to_string()));
+        }
+    }
+}
+
+/// A fresh `Future<Int>` that makes the connected stream behind `fd` a TLS
+/// client session for `host` and runs its handshake, giving up `ms`
+/// milliseconds after its first poll: `std/http`'s `net_tls_handshake`
+/// (spec §3.2).
+///
+/// `OK` once the handshake is done, with no payload; `TIMED_OUT` at the
+/// deadline, "the TLS handshake took longer than its deadline";
+/// `INVALID_DATA` for what TLS refuses (the certificate, the protocol, an
+/// alert, a name), with `rustls`'s words; the socket's own status for what
+/// the socket does; `OTHER` for the end of the stream mid-handshake, a
+/// descriptor that is not a plain stream ("socket is not open"), a caught
+/// panic, and a test-roots file that cannot be used. On a failure the entry
+/// stays in the table for the caller to close. `ms` below 0 is no deadline,
+/// and 0 gives up at the first park.
+///
+/// # Safety
+/// `host` must point to a live `NovaStr`.
+#[no_mangle]
+pub unsafe extern "C-unwind" fn nova_rt_net_tls_handshake_future(
+    fd: i64,
+    host: *const NovaStr,
+    ms: i64,
+) -> *mut u8 {
+    let poll: PollFn = poll_handshake;
+    build_future(poll, HS_STATE_SIZE, |slots| {
+        // SAFETY: `slots` addresses a live `HS_STATE_SIZE` block, and all
+        // three slots are in bounds by the assertion above. Stores the host
+        // pointer itself, kept alive by this state object's own scan.
+        unsafe {
+            slots.add(HS_SLOT_FD).write(fd);
+            slots.add(HS_SLOT_HOST).write(host as i64);
+            slots.add(HS_SLOT_DEADLINE).write(ms);
+        }
+    })
+}
+
+#[cfg(test)]
+mod tests {
+    use super::*;
+    use crate::fs::{INVALID_DATA, OTHER, TIMED_OUT};
+    use crate::net::{
+        entry_kind_for_test, nova_rt_net_close, nova_rt_net_listen, nova_rt_net_read_future,
+        nova_rt_net_read_timeout_future, nova_rt_net_write_future, register_stream_for_test,
+        with_tls,
+    };
+    use rustls::pki_types::PrivateKeyDer;
+    use rustls::{HandshakeKind, ProtocolVersion, ServerConfig, ServerConnection};
+    use std::net::{SocketAddr, TcpListener};
+    use std::sync::mpsc;
+    use std::thread::JoinHandle;
+    use std::time::{Duration, Instant};
+
+    // -----------------------------------------------------------------------
+    // The harness: `tests/tls/`'s files, a `rustls` server thread on
+    // 127.0.0.1:0, and the runtime's futures driven through the executor or
+    // by hand (spec 6.5b §5 item 3). No test names a host but `localhost`.
+    // -----------------------------------------------------------------------
+
+    /// `tests/tls/NAME`, read at test time.
+    fn tls_file(name: &str) -> PathBuf {
+        Path::new(env!("CARGO_MANIFEST_DIR"))
+            .join("../../tests/tls")
+            .join(name)
+    }
+
+    fn certs(name: &str) -> Vec<CertificateDer<'static>> {
+        let pem = std::fs::read(tls_file(name)).expect("a test certificate");
+        CertificateDer::pem_slice_iter(&pem)
+            .collect::<Result<Vec<_>, _>>()
+            .expect("the certificate's PEM")
+    }
+
+    fn key(name: &str) -> PrivateKeyDer<'static> {
+        let pem = std::fs::read(tls_file(name)).expect("a test key");
+        PrivateKeyDer::from_pem_slice(&pem).expect("the key's PEM")
+    }
+
+    /// A server configuration presenting `tests/tls/LEAF.pem`, speaking
+    /// `versions`, offering ALPN `http/1.1`, with `rustls`'s default session
+    /// cache and tickets.
+    fn server_config(
+        leaf: &str,
+        versions: &[&'static rustls::SupportedProtocolVersion],
+    ) -> Arc<ServerConfig> {
+        let provider = Arc::new(rustls::crypto::ring::default_provider());
+        let mut config = ServerConfig::builder_with_provider(provider)
+            .with_protocol_versions(versions)
+            .expect("the versions")
+            .with_no_client_auth()
+            .with_single_cert(
+                certs(&format!("{leaf}.pem")),
+                key(&format!("{leaf}-key.pem")),
+            )
+            .expect("the leaf and its key");
+        config.alpn_protocols = vec![b"http/1.1".to_vec()];
+        Arc::new(config)
+    }
+
+    /// [`server_config`] for `server.pem`, both versions, sending no TLS 1.3
+    /// tickets: for a client that writes and never reads, whose close would
+    /// otherwise find the tickets unread and reset the connection, cutting
+    /// short what the server has still to read.
+    fn ticketless_server_config() -> Arc<ServerConfig> {
+        let mut config = server_config("server", &both_versions());
+        Arc::get_mut(&mut config)
+            .expect("a fresh configuration")
+            .send_tls13_tickets = 0;
+        config
+    }
+
+    fn both_versions() -> Vec<&'static rustls::SupportedProtocolVersion> {
+        vec![&rustls::version::TLS13, &rustls::version::TLS12]
+    }
+
+    /// What the server saw of a handshake.
+    #[derive(Debug)]
+    struct Seen {
+        sni: Option<String>,
+        alpn: Option<Vec<u8>>,
+        version: Option<ProtocolVersion>,
+    }
+
+    type Served<T> = JoinHandle<Result<(Seen, T), String>>;
+
+    /// A `rustls` server on 127.0.0.1:0, on a thread of its own, for one
+    /// connection over a blocking socket: the handshake, then `after`. `Err`
+    /// is the server's failure, such as the client's alert.
+    fn tls_server<T: Send + 'static>(
+        config: Arc<ServerConfig>,
+        after: impl FnOnce(&mut ServerConnection, &mut TcpStream) -> T + Send + 'static,
+    ) -> (SocketAddr, Served<T>) {
+        slow_tls_server(config, Duration::ZERO, after)
+    }
+
+    /// [`tls_server`], waiting `delay` after it accepts before it answers.
+    fn slow_tls_server<T: Send + 'static>(
+        config: Arc<ServerConfig>,
+        delay: Duration,
+        after: impl FnOnce(&mut ServerConnection, &mut TcpStream) -> T + Send + 'static,
+    ) -> (SocketAddr, Served<T>) {
+        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
+        let addr = listener.local_addr().expect("local_addr");
+        let served = std::thread::spawn(move || {
+            let (mut tcp, _) = listener.accept().map_err(|e| e.to_string())?;
+            std::thread::sleep(delay);
+            let _ = tcp.set_read_timeout(Some(Duration::from_secs(20)));
+            let _ = tcp.set_write_timeout(Some(Duration::from_secs(20)));
+            let mut conn = ServerConnection::new(config).map_err(|e| e.to_string())?;
+            while conn.is_handshaking() {
+                conn.complete_io(&mut tcp).map_err(|e| e.to_string())?;
+            }
+            let seen = Seen {
+                sni: conn.server_name().map(str::to_string),
+                alpn: conn.alpn_protocol().map(<[u8]>::to_vec),
+                version: conn.protocol_version(),
+            };
+            Ok((seen, after(&mut conn, &mut tcp)))
+        });
+        (addr, served)
+    }
+
+    /// A server that only holds what it accepts: `then` gets the socket.
+    fn plain_server<T: Send + 'static>(
+        then: impl FnOnce(TcpStream) -> T + Send + 'static,
+    ) -> (SocketAddr, JoinHandle<T>) {
+        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
+        let addr = listener.local_addr().expect("local_addr");
+        let served = std::thread::spawn(move || {
+            let (tcp, _) = listener.accept().expect("accept");
+            let _ = tcp.set_read_timeout(Some(Duration::from_secs(20)));
+            then(tcp)
+        });
+        (addr, served)
+    }
+
+    /// Write all of `data` as the server, and flush it.
+    fn send(conn: &mut ServerConnection, tcp: &mut TcpStream, data: &[u8]) {
+        conn.writer().write_all(data).expect("queue");
+        while conn.wants_write() {
+            conn.write_tls(tcp).expect("write_tls");
+        }
+    }
+
+    /// Read as the server until the peer's end: `Ok(bytes)` after its
+    /// `close_notify`, `Err` with the bytes read so far after an end without
+    /// it.
+    fn read_to_end(
+        conn: &mut ServerConnection,
+        tcp: &mut TcpStream,
+    ) -> Result<Vec<u8>, (Vec<u8>, String)> {
+        let mut got = Vec::new();
+        let mut buf = vec![0u8; 65536];
+        loop {
+            match conn.reader().read(&mut buf) {
+                Ok(0) => return Ok(got),
+                Ok(n) => {
+                    got.extend_from_slice(&buf[..n]);
+                    continue;
+                }
+                Err(e) if e.kind() == ErrorKind::WouldBlock => {}
+                Err(e) => return Err((got, e.to_string())),
+            }
+            match conn.read_tls(tcp) {
+                Ok(_) => {}
+                Err(e) => return Err((got, e.to_string())),
+            }
+            if let Err(e) = conn.process_new_packets() {
+                return Err((got, e.to_string()));
+            }
+        }
+    }
+
+    /// Trust `tests/tls/ca.pem` for loopback peers on this thread.
+    fn trust_the_test_ca() {
+        set_test_roots_for_test(Some(&tls_file("ca.pem")));
+    }
+
+    /// A `Stream` entry connected to `addr`.
+    fn connect(addr: SocketAddr) -> i64 {
+        register_stream_for_test(TcpStream::connect(addr).expect("connect"))
+    }
+
+    fn handshake_future(fd: i64, host: &str, ms: i64) -> *mut u8 {
+        // SAFETY: the host is a live string `gc_str` just made.
+        unsafe { nova_rt_net_tls_handshake_future(fd, crate::gc_str(host), ms) }
+    }
+
+    fn with_test_current<R>(task_id: i64, f: impl FnOnce() -> R) -> R {
+        let previous = crate::task::current_task();
+        crate::task::set_current_for_test(Some(task_id));
+        let result = f();
+        crate::task::set_current_for_test(previous);
+        result
+    }
+
+    fn poll_fn_and_state(fut: *mut u8) -> (PollFn, *mut u8) {
+        let words = fut as *mut usize;
+        // SAFETY: `fut` is a `{ poll_code, state }` future this crate built.
+        let poll_code = unsafe { words.add(crate::task::FUTURE_SLOT_POLL).read() };
+        let state = unsafe { words.add(crate::task::FUTURE_SLOT_STATE).read() } as *mut u8;
+        // SAFETY: `poll_code` is a `PollFn` by `fut`'s construction.
+        let poll: PollFn = unsafe { std::mem::transmute(poll_code) };
+        (poll, state)
+    }
+
+    unsafe extern "C-unwind" fn poll_ready_now(state: *mut u8, _task_ctx: *mut u8) -> i64 {
+        // SAFETY: `state` is at least `STATE_MIN_SIZE`, built below.
+        unsafe { (state as *mut i64).add(STATE_SLOT_OUTPUT).write(0) };
+        POLL_READY
+    }
+
+    /// Pump this thread's executor with a future that is ready at once: it
+    /// drains a park a poll by hand staged, and drives every task spawned.
+    fn pump() {
+        let poll: PollFn = poll_ready_now;
+        let fut = build_future(poll, STATE_MIN_SIZE, |_| {});
+        // SAFETY: a well-formed future built just above.
+        assert_eq!(unsafe { crate::task::nova_rt_task_block_on(fut) }, 0);
+    }
+
+    fn taken(slot: Slot) -> Vec<u8> {
+        let ptr = crate::fs::take_for_test(slot) as *const NovaStr;
+        if ptr.is_null() {
+            return Vec::new();
+        }
+        // SAFETY: the payload a poll of this test stashed, nothing allocated
+        // since.
+        unsafe { crate::bytes::as_bytes(ptr) }.to_vec()
+    }
+
+    /// A future's status, its `Slot::Buffer` payload and its message, once
+    /// driven to its end through the executor.
+    struct Outcome {
+        status: i64,
+        bytes: Vec<u8>,
+        message: String,
+    }
+
+    fn outcome(fut: *mut u8) -> Outcome {
+        // SAFETY: a well-formed future of this crate's.
+        let id = unsafe { crate::task::spawn_kept_for_test(fut) };
+        pump();
+        // SAFETY: as above.
+        assert_ne!(unsafe { crate::task::nova_rt_task_is_done(fut) }, 0);
+        let (_, state) = poll_fn_and_state(fut);
+        // SAFETY: the future's state object, its output slot.
+        let status = unsafe { (state as *mut i64).add(STATE_SLOT_OUTPUT).read() };
+        let (bytes, message) =
+            with_test_current(id, || (taken(Slot::Buffer), taken(Slot::Message)));
+        Outcome {
+            status,
+            bytes,
+            message: String::from_utf8_lossy(&message).into_owned(),
+        }
+    }
+
+    /// A future driven by hand, each poll in a borrowed task context, each
+    /// park it stages read back, drained and waited for with the poller;
+    /// `on_park` runs at each.
+    struct Driven {
+        status: i64,
+        bytes: Vec<u8>,
+        message: String,
+        parks: Vec<(Interest, Option<Instant>)>,
+    }
+
+    fn drive_by_hand(fut: *mut u8, mut on_park: impl FnMut()) -> Driven {
+        let (poll, state) = poll_fn_and_state(fut);
+        let mut parks = Vec::new();
+        let give_up = Instant::now() + Duration::from_secs(30);
+        loop {
+            let (result, staged) = with_test_current(0, || {
+                // SAFETY: the pair inside `fut`; `task_ctx` is null, as the
+                // executor passes it.
+                let result = unsafe { poll(state, std::ptr::null_mut()) };
+                (result, crate::task::staged_io_for_test())
+            });
+            if result == POLL_READY {
+                pump();
+                // SAFETY: the future's state object, its output slot.
+                let status = unsafe { (state as *mut i64).add(STATE_SLOT_OUTPUT).read() };
+                let (bytes, message) =
+                    with_test_current(0, || (taken(Slot::Buffer), taken(Slot::Message)));
+                return Driven {
+                    status,
+                    bytes,
+                    message: String::from_utf8_lossy(&message).into_owned(),
+                    parks,
+                };
+            }
+            let (socket, interest, deadline) =
+                staged.expect("a poll that pends stages an I/O park");
+            pump();
+            parks.push((interest, deadline));
+            on_park();
+            assert!(
+                Instant::now() < give_up,
+                "driven by hand for 30 s: {parks:?}"
+            );
+            let until = deadline.map_or(give_up, |d| d.min(give_up));
+            crate::poll::wait(&[(socket, interest)], Some(until));
+        }
+    }
+
+    /// One poll by hand, in a borrowed task context, its park drained.
+    fn poll_once(fut: *mut u8) -> i64 {
+        let (poll, state) = poll_fn_and_state(fut);
+        // SAFETY: as in `drive_by_hand`.
+        let result = with_test_current(0, || unsafe { poll(state, std::ptr::null_mut()) });
+        pump();
+        result
+    }
+
+    /// A trusted handshake with a fresh server, by `host`, the server then
+    /// running `after`; the client's fd and the server's thread.
+    fn shaken<T: Send + 'static>(
+        host: &str,
+        after: impl FnOnce(&mut ServerConnection, &mut TcpStream) -> T + Send + 'static,
+    ) -> (i64, Served<T>) {
+        shaken_by(server_config("server", &both_versions()), host, after)
+    }
+
+    fn shaken_by<T: Send + 'static>(
+        config: Arc<ServerConfig>,
+        host: &str,
+        after: impl FnOnce(&mut ServerConnection, &mut TcpStream) -> T + Send + 'static,
+    ) -> (i64, Served<T>) {
+        trust_the_test_ca();
+        let (addr, served) = tls_server(config, after);
+        let fd = connect(addr);
+        let shook = outcome(handshake_future(fd, host, 10_000));
+        assert_eq!((shook.status, shook.message.as_str()), (OK, ""));
+        (fd, served)
+    }
+
+    fn read(fd: i64, max: i64) -> Outcome {
+        // SAFETY: no pointer argument.
+        outcome(unsafe { nova_rt_net_read_future(fd, max) })
+    }
+
+    fn write_future(fd: i64, data: &[u8]) -> *mut u8 {
+        // SAFETY: the bytes are a live `Bytes` just made.
+        unsafe { nova_rt_net_write_future(fd, crate::gc_bytes_for_test(data)) }
+    }
+
+    fn count_of(bytes: &[u8]) -> i64 {
+        i64::from_le_bytes(<[u8; 8]>::try_from(bytes).expect("an 8-byte count"))
+    }
+
+    fn close(fd: i64) {
+        // SAFETY: no pointer argument.
+        assert_eq!(unsafe { nova_rt_net_close(fd) }, OK);
+    }
+
+    // -----------------------------------------------------------------------
+    // The handshake.
+    // -----------------------------------------------------------------------
+
+    /// By address: no SNI, ALPN `http/1.1` and TLS 1.3 as the server saw
+    /// them; one interest a park, each park carrying the one deadline, about
+    /// `ms` after the first poll; the entry a TLS one under the same fd. The
+    /// server waits 50 ms before it answers, so the handshake parks at least
+    /// once: on loopback a server can answer within the first poll.
+    #[test]
+    fn a_handshake_by_address_parks_on_one_interest_at_a_time_each_with_its_deadline() {
+        trust_the_test_ca();
+        let config = server_config("server", &both_versions());
+        let (addr, served) = slow_tls_server(config, Duration::from_millis(50), |_, _| ());
+        let fd = connect(addr);
+        let before = Instant::now();
+        let driven = drive_by_hand(handshake_future(fd, "127.0.0.1", 10_000), || {});
+        assert_eq!((driven.status, driven.message.as_str()), (OK, ""));
+        assert!(
+            !driven.parks.is_empty(),
+            "a loopback handshake parks for the server"
+        );
+        let deadline = driven.parks[0].1.expect("every park carries the deadline");
+        assert!(deadline >= before + Duration::from_millis(10_000));
+        assert!(deadline <= Instant::now() + Duration::from_millis(10_000));
+        for (interest, at) in &driven.parks {
+            assert!(matches!(interest, Interest::Read | Interest::Write));
+            assert_eq!(*at, Some(deadline), "the same deadline in every park");
+        }
+        assert_eq!(entry_kind_for_test(fd), "tls");
+        let (seen, ()) = served.join().expect("server").expect("server's handshake");
+        assert_eq!(seen.sni, None, "no SNI for an address");
+        assert_eq!(seen.alpn.as_deref(), Some(&b"http/1.1"[..]));
+        assert_eq!(seen.version, Some(ProtocolVersion::TLSv1_3));
+        close(fd);
+    }
+
+    /// By name: `localhost` sent as SNI, and its certificate checked for it.
+    #[test]
+    fn a_handshake_by_name_sends_it_as_sni() {
+        let (fd, served) = shaken("localhost", |_, _| ());
+        let (seen, ()) = served.join().expect("server").expect("server's handshake");
+        assert_eq!(seen.sni.as_deref(), Some("localhost"));
+        assert_eq!(seen.alpn.as_deref(), Some(&b"http/1.1"[..]));
+        close(fd);
+    }
+
+    /// A server that speaks TLS 1.2 alone is answered in TLS 1.2.
+    #[test]
+    fn a_tls_1_2_only_server_is_answered() {
+        trust_the_test_ca();
+        let (addr, served) = tls_server(
+            server_config("server", &[&rustls::version::TLS12]),
+            |_, _| (),
+        );
+        let fd = connect(addr);
+        let shook = outcome(handshake_future(fd, "127.0.0.1", 10_000));
+        assert_eq!((shook.status, shook.message.as_str()), (OK, ""));
+        let (seen, ()) = served.join().expect("server").expect("server's handshake");
+        assert_eq!(seen.version, Some(ProtocolVersion::TLSv1_2));
+        assert_eq!(seen.alpn.as_deref(), Some(&b"http/1.1"[..]));
+        close(fd);
+    }
+
+    /// A second handshake to the same server name on this thread resumes the
+    /// first's session, once the first has read the server's tickets.
+    #[test]
+    fn a_second_handshake_to_the_same_server_is_resumed() {
+        trust_the_test_ca();
+        let config = server_config("server", &both_versions());
+        let mut kinds = Vec::new();
+        for _ in 0..2 {
+            let (addr, served) = tls_server(Arc::clone(&config), |conn, tcp| {
+                send(conn, tcp, b"hi");
+                read_to_end(conn, tcp).map(|_| ()).map_err(|(_, why)| why)
+            });
+            let fd = connect(addr);
+            let shook = outcome(handshake_future(fd, "localhost", 10_000));
+            assert_eq!((shook.status, shook.message.as_str()), (OK, ""));
+            kinds.push(
+                with_tls(fd, |tls| tls.conn_for_test().handshake_kind()).expect("a TLS entry"),
+            );
+            let got = read(fd, 64);
+            assert_eq!((got.status, got.bytes.as_slice()), (OK, &b"hi"[..]));
+            close(fd);
+            let (_, clean) = served.join().expect("server").expect("server's handshake");
+            assert_eq!(clean, Ok(()));
+        }
+        assert_eq!(
+            kinds,
+            [Some(HandshakeKind::Full), Some(HandshakeKind::Resumed)]
+        );
+    }
+
+    /// A server that never answers: `TIMED_OUT` at a 50 ms deadline, never
+    /// before it, twenty times; the descriptor then closes, and the server
+    /// reads the end. `ms` of 0 gives up at the first park; below 0 parks
+    /// with no deadline.
+    #[test]
+    fn a_silent_server_times_the_handshake_out_never_before_its_deadline() {
+        for _ in 0..20 {
+            let (addr, served) = plain_server(|mut tcp| {
+                let mut all = Vec::new();
+                tcp.read_to_end(&mut all).map(|_| all.len())
+            });
+            let fd = connect(addr);
+            let started = Instant::now();
+            let shook = outcome(handshake_future(fd, "127.0.0.1", 50));
+            let took = started.elapsed();
+            assert_eq!(
+                (shook.status, shook.message.as_str()),
+                (TIMED_OUT, "the TLS handshake took longer than its deadline")
+            );
+            assert!(took >= Duration::from_millis(50), "early: {took:?}");
+            assert!(took < Duration::from_secs(5), "late: {took:?}");
+            close(fd);
+            assert_eq!(entry_kind_for_test(fd), "none");
+            let read = served
+                .join()
+                .expect("server")
+                .expect("the server reads the end");
+            assert!(read > 0, "the server read the ClientHello before the end");
+        }
+        let (addr, held) = plain_server(|tcp| {
+            std::thread::sleep(Duration::from_millis(500));
+            drop(tcp);
+        });
+        let fd = connect(addr);
+        let at_once = outcome(handshake_future(fd, "127.0.0.1", 0));
+        assert_eq!(
+            (at_once.status, at_once.message.as_str()),
+            (TIMED_OUT, "the TLS handshake took longer than its deadline"),
+            "0 gives up at the first park"
+        );
+        close(fd);
+        let _ = held.join();
+        let (addr, held) = plain_server(|tcp| {
+            std::thread::sleep(Duration::from_millis(500));
+            drop(tcp);
+        });
+        let fd = connect(addr);
+        let fut = handshake_future(fd, "127.0.0.1", -1);
+        assert_eq!(
+            poll_once_staging(fut),
+            Some(None),
+            "below 0: no deadline in the park"
+        );
+        close(fd);
+        let _ = held.join();
+    }
+
+    /// One poll by hand; the deadline of the park it staged, if it staged one.
+    fn poll_once_staging(fut: *mut u8) -> Option<Option<Instant>> {
+        let (poll, state) = poll_fn_and_state(fut);
+        let staged = with_test_current(0, || {
+            // SAFETY: as in `drive_by_hand`.
+            let _ = unsafe { poll(state, std::ptr::null_mut()) };
+            crate::task::staged_io_for_test()
+        });
+        pump();
+        staged.map(|(_, _, deadline)| deadline)
+    }
+
+    /// The failures, each with its status and message: an unknown issuer, a
+    /// wrong name, an expired leaf (the start of its message alone, the rest
+    /// carrying the time), a plain-text server, an end after the
+    /// ClientHello. The entry stays for the caller to close.
+    #[test]
+    fn each_handshake_failure_has_its_status_and_words() {
+        trust_the_test_ca();
+        let cases: [(&str, &str, i64, &str); 3] = [
+            (
+                "untrusted",
+                "127.0.0.1",
+                INVALID_DATA,
+                "invalid peer certificate: UnknownIssuer",
+            ),
+            (
+                "wrong-name",
+                "localhost",
+                INVALID_DATA,
+                "invalid peer certificate: certificate not valid for name \"localhost\"; \
+                 certificate is only valid for DnsName(\"example.test\")",
+            ),
+            (
+                "expired",
+                "127.0.0.1",
+                INVALID_DATA,
+                "invalid peer certificate: certificate expired",
+            ),
+        ];
+        for (leaf, host, status, words) in cases {
+            let (addr, served) = tls_server(server_config(leaf, &both_versions()), |_, _| ());
+            let fd = connect(addr);
+            let shook = outcome(handshake_future(fd, host, 10_000));
+            assert_eq!(shook.status, status, "{leaf}: {}", shook.message);
+            assert!(
+                shook.message.starts_with(words),
+                "{leaf}: {}",
+                shook.message
+            );
+            assert_eq!(
+                entry_kind_for_test(fd),
+                "tls",
+                "{leaf}: left for the caller"
+            );
+            close(fd);
+            assert!(
+                served.join().expect("server").is_err(),
+                "{leaf}: the server saw the alert"
+            );
+        }
+
+        let (addr, served) = plain_server(|mut tcp| {
+            let mut hello = [0u8; 512];
+            let _ = tcp.read(&mut hello);
+            let _ = tcp.write_all(b"HTTP/1.1 200 OK\r\ncontent-length: 2\r\n\r\nhi");
+            let mut rest = Vec::new();
+            tcp.read_to_end(&mut rest).is_ok()
+        });
+        let fd = connect(addr);
+        let shook = outcome(handshake_future(fd, "127.0.0.1", 10_000));
+        assert_eq!(
+            (shook.status, shook.message.as_str()),
+            (
+                INVALID_DATA,
+                "received corrupt message of type InvalidContentType"
+            )
+        );
+        close(fd);
+        assert!(
+            served.join().expect("server"),
+            "the plain server read to the client's close"
+        );
+
+        let (addr, served) = plain_server(|mut tcp| {
+            // The whole ClientHello record, so that the close leaves nothing
+            // unread to turn the end into a reset.
+            let mut header = [0u8; 5];
+            let mut body = vec![0u8; 0];
+            let whole = tcp.read_exact(&mut header).is_ok() && {
+                body.resize(usize::from(u16::from_be_bytes([header[3], header[4]])), 0);
+                tcp.read_exact(&mut body).is_ok()
+            };
+            whole && header[0] == 22
+        });
+        let fd = connect(addr);
+        let shook = outcome(handshake_future(fd, "127.0.0.1", 10_000));
+        assert_eq!(
+            (shook.status, shook.message.as_str()),
+            (OTHER, "the connection closed during the TLS handshake")
+        );
+        assert!(
+            served.join().expect("server"),
+            "the server read the ClientHello"
+        );
+        close(fd);
+    }
+
+    /// Without the test roots, the bundled roots alone do not trust the test
+    /// CA: `UnknownIssuer`.
+    #[test]
+    fn without_the_test_roots_the_test_ca_is_an_unknown_issuer() {
+        set_test_roots_for_test(None);
+        let (addr, served) = tls_server(server_config("server", &both_versions()), |_, _| ());
+        let fd = connect(addr);
+        let shook = outcome(handshake_future(fd, "localhost", 10_000));
+        assert_eq!(
+            (shook.status, shook.message.as_str()),
+            (INVALID_DATA, "invalid peer certificate: UnknownIssuer")
+        );
+        close(fd);
+        assert!(served.join().expect("server").is_err());
+    }
+
+    /// A descriptor that is not a plain stream -- absent, a listener, or a
+    /// TLS entry already -- is "socket is not open" (R25).
+    #[test]
+    fn a_handshake_on_what_is_not_a_plain_stream_is_socket_is_not_open() {
+        let absent = outcome(handshake_future(999_999, "localhost", 1_000));
+        assert_eq!(
+            (absent.status, absent.message.as_str()),
+            (OTHER, "socket is not open")
+        );
+
+        let listener = with_test_current(0, || {
+            // SAFETY: a live string `gc_str` just made.
+            assert_eq!(
+                unsafe { nova_rt_net_listen(crate::gc_str("127.0.0.1:0")) },
+                OK
+            );
+            count_of(&taken(Slot::Buffer))
+        });
+        assert_eq!(entry_kind_for_test(listener), "listener");
+        let refused = outcome(handshake_future(listener, "localhost", 1_000));
+        assert_eq!(
+            (refused.status, refused.message.as_str()),
+            (OTHER, "socket is not open")
+        );
+        assert_eq!(entry_kind_for_test(listener), "listener");
+        close(listener);
+
+        let (fd, served) = shaken("localhost", |_, _| ());
+        let again = outcome(handshake_future(fd, "localhost", 1_000));
+        assert_eq!(
+            (again.status, again.message.as_str()),
+            (OTHER, "socket is not open")
+        );
+        close(fd);
+        let _ = served.join();
+    }
+
+    /// `ServerName`: a name, two addresses, and a name `rustls` refuses, with
+    /// no socket at all.
+    #[test]
+    fn a_host_is_a_name_or_an_address_and_a_bad_one_is_invalid_dns_name() {
+        assert!(matches!(
+            server_name_of("localhost"),
+            Ok(ServerName::DnsName(_))
+        ));
+        assert!(matches!(
+            server_name_of("127.0.0.1"),
+            Ok(ServerName::IpAddress(_))
+        ));
+        assert!(matches!(
+            server_name_of("::1"),
+            Ok(ServerName::IpAddress(_))
+        ));
+        let refused = with_test_current(0, || {
+            let status = server_name_of("a..b").err();
+            (status, taken(Slot::Message))
+        });
+        assert_eq!(refused, (Some(INVALID_DATA), b"invalid dns name".to_vec()));
+    }
+
+    // -----------------------------------------------------------------------
+    // Reads.
+    // -----------------------------------------------------------------------
+
+    /// Two reads of 4 bytes from one record of 10: the second is served from
+    /// the session's plaintext on its first poll, with no park, the server
+    /// having sent nothing more.
+    #[test]
+    fn two_reads_of_4_from_one_record_of_10_the_second_with_no_park() {
+        let (go, wait) = mpsc::channel::<()>();
+        let (fd, served) = shaken("127.0.0.1", move |conn, tcp| {
+            send(conn, tcp, b"0123456789");
+            let _ = wait.recv_timeout(Duration::from_secs(20));
+        });
+        let first = read(fd, 4);
+        assert_eq!((first.status, first.bytes.as_slice()), (OK, &b"0123"[..]));
+        // SAFETY: no pointer argument.
+        let second = unsafe { nova_rt_net_read_future(fd, 4) };
+        assert_eq!(
+            poll_once(second),
+            POLL_READY,
+            "the session's plaintext, no park"
+        );
+        let rest = with_test_current(0, || taken(Slot::Buffer));
+        assert_eq!(rest, b"4567");
+        let _ = go.send(());
+        close(fd);
+        let _ = served.join();
+    }
+
+    /// A read flushes what the session holds before it reads: plaintext
+    /// queued by the test and not flushed reaches the server, whose echo the
+    /// read then returns.
+    #[test]
+    fn a_read_flushes_what_the_session_holds_before_it_reads() {
+        let (fd, served) = shaken("127.0.0.1", |conn, tcp| {
+            let mut got = Vec::new();
+            let mut buf = [0u8; 16];
+            while got.len() < 4 {
+                if let Ok(n) = conn.reader().read(&mut buf) {
+                    got.extend_from_slice(&buf[..n]);
+                    continue;
+                }
+                if conn.read_tls(tcp).is_err() || conn.process_new_packets().is_err() {
+                    return got;
+                }
+            }
+            send(conn, tcp, &got);
+            got
+        });
+        with_tls(fd, |tls| {
+            tls.conn_for_test()
+                .writer()
+                .write_all(b"ping")
+                .expect("queue")
+        })
+        .expect("a TLS entry");
+        // SAFETY: no pointer argument.
+        let echo = outcome(unsafe { nova_rt_net_read_timeout_future(fd, 64, 5_000) });
+        assert_eq!(
+            (echo.status, echo.bytes.as_slice()),
+            (OK, &b"ping"[..]),
+            "{}",
+            echo.message
+        );
+        close(fd);
+        let (_, got) = served.join().expect("server").expect("server's handshake");
+        assert_eq!(got, b"ping");
+    }
+
+    /// The server's `close_notify` and then the end: the bytes, then an
+    /// empty read, the end of the stream.
+    #[test]
+    fn close_notify_and_then_the_end_is_an_empty_read() {
+        let (fd, served) = shaken("127.0.0.1", |conn, tcp| {
+            send(conn, tcp, b"abc");
+            conn.send_close_notify();
+            while conn.wants_write() {
+                let _ = conn.write_tls(tcp);
+            }
+        });
+        served.join().expect("server").expect("server's handshake");
+        let bytes = read(fd, 64);
+        assert_eq!((bytes.status, bytes.bytes.as_slice()), (OK, &b"abc"[..]));
+        let end = read(fd, 64);
+        assert_eq!(
+            (end.status, end.bytes.len(), end.message.as_str()),
+            (OK, 0, "")
+        );
+        close(fd);
+    }
+
+    /// The end with no `close_notify` and no bytes before it: `INVALID_DATA`,
+    /// in the runtime's words.
+    #[test]
+    fn the_end_alone_is_invalid_data_in_the_runtimes_words() {
+        let (fd, served) = shaken("127.0.0.1", |_, _| ());
+        served.join().expect("server").expect("server's handshake");
+        let end = read(fd, 64);
+        assert_eq!(
+            (end.status, end.message.as_str()),
+            (
+                INVALID_DATA,
+                "the connection closed without TLS close_notify"
+            )
+        );
+        close(fd);
+    }
+
+    /// The bytes a `content-length` gives, then the end without
+    /// `close_notify`, both already arrived: the bytes first, the error only
+    /// on a further read.
+    #[test]
+    fn bytes_before_an_end_without_close_notify_come_first() {
+        let (fd, served) = shaken("127.0.0.1", |conn, tcp| send(conn, tcp, b"hello"));
+        served.join().expect("server").expect("server's handshake");
+        let bytes = read(fd, 5);
+        assert_eq!((bytes.status, bytes.bytes.as_slice()), (OK, &b"hello"[..]));
+        let end = read(fd, 5);
+        assert_eq!(
+            (end.status, end.message.as_str()),
+            (
+                INVALID_DATA,
+                "the connection closed without TLS close_notify"
+            )
+        );
+        close(fd);
+    }
+
+    // -----------------------------------------------------------------------
+    // Writes.
+    // -----------------------------------------------------------------------
+
+    /// A server that reads late: the client writes until a write parks, the
+    /// server then starts reading, and the client goes on to 1 MiB at least.
+    /// The counts add up to exactly what the server received before the
+    /// client's `close_notify`, so no poll queued its bytes twice.
+    #[test]
+    fn a_large_write_to_a_server_that_reads_late_queues_each_byte_once() {
+        let (go, wait) = mpsc::channel::<()>();
+        let (fd, served) = shaken_by(ticketless_server_config(), "127.0.0.1", move |conn, tcp| {
+            let _ = wait.recv_timeout(Duration::from_secs(20));
+            read_to_end(conn, tcp)
+                .map(|got| got.len())
+                .map_err(|(got, why)| (got.len(), why))
+        });
+        let data = vec![7u8; 1 << 20];
+        let mut sent = 0i64;
+        let mut parks = 0usize;
+        while sent < (1 << 20) || parks == 0 {
+            assert!(sent < (256 << 20), "256 MiB written and no write parked");
+            let driven = drive_by_hand(write_future(fd, &data), || {
+                let _ = go.send(());
+            });
+            assert_eq!(driven.status, OK, "{}", driven.message);
+            parks += driven.parks.len();
+            let count = count_of(&driven.bytes);
+            assert!(count > 0);
+            sent += count;
+        }
+        close(fd);
+        let (_, received) = served.join().expect("server").expect("server's handshake");
+        assert_eq!(received, Ok(sent as usize), "{parks} parks");
+    }
+
+    /// A write is done with nothing left to flush: its bytes have reached
+    /// the socket.
+    #[test]
+    fn a_write_is_done_with_nothing_left_to_flush() {
+        let (fd, served) = shaken_by(ticketless_server_config(), "127.0.0.1", |conn, tcp| {
+            read_to_end(conn, tcp)
+        });
+        let wrote = outcome(write_future(fd, b"hello"));
+        assert_eq!((wrote.status, count_of(&wrote.bytes)), (OK, 5));
+        assert_eq!(
+            with_tls(fd, |tls| tls.conn_for_test().wants_write()),
+            Some(false)
+        );
+        close(fd);
+        let (_, got) = served.join().expect("server").expect("server's handshake");
+        assert_eq!(got.map_err(|(_, why)| why), Ok(b"hello".to_vec()));
+    }
+
+    // -----------------------------------------------------------------------
+    // Close.
+    // -----------------------------------------------------------------------
+
+    /// Close sends `close_notify`: the server reads a clean end. A second
+    /// close finds nothing and is still `OK`.
+    #[test]
+    fn close_sends_close_notify_and_the_server_reads_a_clean_end() {
+        let (fd, served) = shaken_by(ticketless_server_config(), "127.0.0.1", |conn, tcp| {
+            read_to_end(conn, tcp)
+        });
+        close(fd);
+        assert_eq!(entry_kind_for_test(fd), "none");
+        close(fd);
+        let (_, got) = served.join().expect("server").expect("server's handshake");
+        assert_eq!(got.map_err(|(_, why)| why), Ok(Vec::new()));
+    }
+
+    /// Close returns at once against a server that never reads, with records
+    /// still waiting for the socket: one attempt, never a wait. The client
+    /// writes until a write has stayed parked for 200 ms, so the socket has
+    /// no room left for what the session holds: a first refusal alone can
+    /// pass, the kernel making room again a moment later. Run on a thread of
+    /// its own, so a close that waits fails this test rather than hanging it.
+    #[test]
+    fn close_returns_at_once_against_a_server_that_never_reads() {
+        let (done, finished) = mpsc::channel();
+        std::thread::spawn(move || {
+            let (stop, hold) = mpsc::channel::<()>();
+            let (fd, served) = shaken("127.0.0.1", move |_, _| {
+                let _ = hold.recv_timeout(Duration::from_secs(30));
+            });
+            let data = vec![7u8; 1 << 20];
+            let give_up = Instant::now() + Duration::from_secs(10);
+            let mut fut = write_future(fd, &data);
+            let mut parked_since: Option<Instant> = None;
+            loop {
+                assert!(Instant::now() < give_up, "the socket never stayed full");
+                if poll_once(fut) == POLL_READY {
+                    with_test_current(0, || taken(Slot::Buffer));
+                    fut = write_future(fd, &data);
+                    parked_since = None;
+                    continue;
+                }
+                let since = *parked_since.get_or_insert_with(Instant::now);
+                if since.elapsed() >= Duration::from_millis(200) {
+                    break;
+                }
+                std::thread::sleep(Duration::from_millis(20));
+            }
+            assert_eq!(
+                with_tls(fd, |tls| tls.conn_for_test().wants_write()),
+                Some(true)
+            );
+            let started = Instant::now();
+            close(fd);
+            let took = started.elapsed();
+            let _ = stop.send(());
+            let _ = served.join();
+            let _ = done.send(took);
+        });
+        let took = finished
+            .recv_timeout(Duration::from_secs(20))
+            .expect("close returned within 20 s");
+        assert!(took < Duration::from_secs(1), "close took {took:?}");
+    }
+
+    // -----------------------------------------------------------------------
+    // The configuration.
+    // -----------------------------------------------------------------------
+
+    /// Built once a thread: each kind of peer gets the same configuration
+    /// every time.
+    #[test]
+    fn the_configuration_is_built_once_a_thread() {
+        trust_the_test_ca();
+        let loopback: IpAddr = "127.0.0.1".parse().expect("an address");
+        let remote: IpAddr = "192.0.2.1".parse().expect("an address");
+        let first = config_for(loopback).expect("the loopback configuration");
+        assert!(Arc::ptr_eq(&first, &config_for(loopback).expect("again")));
+        let bundled = config_for(remote).expect("the bundled configuration");
+        assert!(Arc::ptr_eq(&bundled, &config_for(remote).expect("again")));
+        assert_eq!(bundled.alpn_protocols, [b"http/1.1".to_vec()]);
+    }
+
+    /// A loopback peer, of either family, gets the test roots'
+    /// configuration, and any other peer the bundled one: a function of the
+    /// address alone. Unset, loopback peers get the bundled one too.
+    #[test]
+    fn a_loopback_peer_gets_the_test_roots_and_any_other_peer_the_bundled_roots() {
+        trust_the_test_ca();
+        let bundled = bundled_config().expect("the bundled configuration");
+        let test = config_for("127.0.0.1".parse().expect("an address")).expect("test roots");
+        assert!(
+            !Arc::ptr_eq(&test, &bundled),
+            "the test roots make a second configuration"
+        );
+        for peer in ["127.0.0.1", "127.1.2.3", "::1"] {
+            let config = config_for(peer.parse().expect("an address")).expect(peer);
+            assert!(Arc::ptr_eq(&config, &test), "{peer} is a loopback peer");
+        }
+        for peer in ["192.0.2.1", "2001:db8::1", "10.0.0.1", "::ffff:127.0.0.1"] {
+            let config = config_for(peer.parse().expect("an address")).expect(peer);
+            assert!(
+                Arc::ptr_eq(&config, &bundled),
+                "{peer} is not a loopback peer"
+            );
+        }
+        std::thread::spawn(|| {
+            set_test_roots_for_test(None);
+            let bundled = bundled_config().expect("the bundled configuration");
+            let loopback = config_for("127.0.0.1".parse().expect("an address")).expect("bundled");
+            assert!(Arc::ptr_eq(&loopback, &bundled), "unset: the bundled roots");
+        })
+        .join()
+        .expect("the unset thread");
+    }
+
+    /// A test-roots file that cannot be used fails every loopback handshake
+    /// on its thread, `OTHER`, naming the variable and why; other peers are
+    /// unaffected. Each file on a thread of its own, as each thread reads
+    /// the variable once.
+    #[test]
+    fn a_test_roots_file_that_cannot_be_used_names_the_variable_and_why() {
+        let dir = std::env::temp_dir();
+        let garbage = dir.join("nova-https-test-garbage.pem");
+        std::fs::write(&garbage, b"\x00\x01 not PEM at all \xff").expect("write");
+        let broken = dir.join("nova-https-test-broken.pem");
+        std::fs::write(
+            &broken,
+            "-----BEGIN CERTIFICATE-----\n!!!!\n-----END CERTIFICATE-----\n",
+        )
+        .expect("write");
+        let missing = dir.join("nova-https-test-missing.pem");
+        let _ = std::fs::remove_file(&missing);
+        let cases = [
+            (
+                missing.clone(),
+                "cannot read ".to_string() + &missing.to_string_lossy() + ": ",
+            ),
+            (
+                tls_file("server-key.pem"),
+                tls_file("server-key.pem").to_string_lossy().into_owned() + " holds no certificate",
+            ),
+            (
+                garbage.clone(),
+                garbage.to_string_lossy().into_owned() + " holds no certificate",
+            ),
+            (broken.clone(), "base64 decode error".to_string()),
+        ];
+        for (path, why) in cases {
+            std::thread::spawn(move || {
+                set_test_roots_for_test(Some(&path));
+                let refused = config_for("127.0.0.1".parse().expect("an address"))
+                    .expect_err("an unusable file");
+                let expected = format!("NOVA_TEST_TLS_ROOTS: {why}");
+                assert!(
+                    refused.starts_with(&expected),
+                    "{refused:?} for {expected:?}"
+                );
+                assert!(config_for("192.0.2.1".parse().expect("an address")).is_ok());
+                let (addr, _served) = plain_server(|tcp| tcp);
+                let fd = connect(addr);
+                let shook = outcome(handshake_future(fd, "127.0.0.1", 1_000));
+                assert_eq!(shook.status, OTHER);
+                assert_eq!(shook.message, refused);
+                assert_eq!(entry_kind_for_test(fd), "stream", "left for the caller");
+                close(fd);
+            })
+            .join()
+            .expect("the case's thread");
+        }
+        let _ = std::fs::remove_file(&garbage);
+        let _ = std::fs::remove_file(&broken);
+    }
+
+    // -----------------------------------------------------------------------
+    // Panics.
+    // -----------------------------------------------------------------------
+
+    /// A step made to panic is a TLS failure: no unwind reaches the caller,
+    /// and the entry is gone, its socket closed. In a read, and in a
+    /// handshake's first poll.
+    #[test]
+    fn a_step_made_to_panic_is_a_tls_failure_and_its_entry_is_gone() {
+        let (fd, served) = shaken("127.0.0.1", read_to_end);
+        set_panic_for_test(true);
+        let failed = read(fd, 64);
+        set_panic_for_test(false);
+        assert_eq!(
+            (failed.status, failed.message.as_str()),
+            (OTHER, "TLS failed: the TLS library panicked")
+        );
+        assert_eq!(entry_kind_for_test(fd), "none");
+        let (_, got) = served.join().expect("server").expect("server's handshake");
+        assert!(got.is_err(), "the socket closed with no close_notify");
+
+        let (addr, _held) = plain_server(|tcp| tcp);
+        let fd = connect(addr);
+        set_panic_for_test(true);
+        let failed = outcome(handshake_future(fd, "127.0.0.1", 1_000));
+        set_panic_for_test(false);
+        assert_eq!(
+            (failed.status, failed.message.as_str()),
+            (OTHER, "TLS failed: the TLS library panicked")
+        );
+        assert_eq!(entry_kind_for_test(fd), "none");
+    }
+
+    /// This module's panic-freedom claim, pinned as `net.rs`'s
+    /// `no_net_intrinsic_can_panic` pins its own: nothing in this file's
+    /// production code may panic outside a `catch_unwind`, since its steps
+    /// are reached from a generated poll boundary with no landing pad. Scans
+    /// the part before this `mod tests` block; the intrinsic must be in it.
+    #[test]
+    fn no_tls_intrinsic_can_panic() {
+        let source = include_str!("tls.rs");
+        let production = source.split("mod tests {").next().unwrap_or(source);
+        assert!(
+            production.contains("fn nova_rt_net_tls_handshake_future("),
+            "the intrinsic must be in the production code this guard scans"
+        );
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
+                "a TLS intrinsic must not panic: `{needle}` found in this file's \
+                 production code, which is reachable from a generated poll \
+                 boundary with no landing pad to unwind through"
+            );
+        }
+    }
+}
diff --git a/crates/nova-typeck/src/check.rs b/crates/nova-typeck/src/check.rs
index eff7f92b..78bcec13 100644
--- a/crates/nova-typeck/src/check.rs
+++ b/crates/nova-typeck/src/check.rs
@@ -4703,6 +4703,7 @@ impl<'a> Checker<'a> {
             | Builtin::NetLocalPort
             | Builtin::NetAccept
             | Builtin::NetConnectTimeout
+            | Builtin::NetTlsHandshake
             | Builtin::BytesLen
             | Builtin::BytesFromString
             | Builtin::BytesIsUtf8
@@ -9269,6 +9270,10 @@ pub(crate) fn builtin_signature(builtin: Builtin) -> (Vec<Ty>, Ty) {
         Builtin::NetLocalPort => (vec![Ty::Int], Ty::Int),
         Builtin::NetAccept => (vec![Ty::Int], Ty::Future(Box::new(Ty::Int))),
         Builtin::NetConnectTimeout => (vec![Ty::String, Ty::Int], Ty::Future(Box::new(Ty::Int))),
+        Builtin::NetTlsHandshake => (
+            vec![Ty::Int, Ty::String, Ty::Int],
+            Ty::Future(Box::new(Ty::Int)),
+        ),
         Builtin::BytesLen => (vec![Ty::Bytes], Ty::Int),
         Builtin::BytesFromString => (vec![Ty::String], Ty::Bytes),
         Builtin::BytesIsUtf8 => (vec![Ty::Bytes], Ty::Bool),
diff --git a/selfhost/src/builtins.nova b/selfhost/src/builtins.nova
index 1c5591d1..33717559 100644
--- a/selfhost/src/builtins.nova
+++ b/selfhost/src/builtins.nova
@@ -7,7 +7,7 @@
 // §3.3, ADR 0053).
 //
 // - A builtin is its index in `BUILTIN_VARIANTS`, the `builtins!` macro's
-//   declaration order, which is `Builtin::ALL`'s: S0's 120-variant enum is
+//   declaration order, which is `Builtin::ALL`'s: S0's 121-variant enum is
 //   a table of Rust variant names, which the resolution dump prints, and
 //   one of the names a program writes (`Builtin::name`). `GLOBAL`,
 //   `STD_ONLY` and `WASM_ONLY` list variant names, as the Rust lists
@@ -86,6 +86,7 @@ pub const BUILTIN_VARIANTS: [String] = [
     "NetLocalPort",
     "NetAccept",
     "NetConnectTimeout",
+    "NetTlsHandshake",
     "BytesLen",
     "BytesFromString",
     "BytesIsUtf8",
@@ -210,6 +211,7 @@ pub const BUILTIN_NAMES: [String] = [
     "net_local_port",
     "net_accept",
     "net_connect_timeout",
+    "net_tls_handshake",
     "bytes_len",
     "bytes_from_string_intrinsic",
     "bytes_is_utf8",
@@ -373,6 +375,7 @@ pub const STD_ONLY: [String] = [
     // cases follow its order.
     "NetConnectTimeout",
     "HttpParseResponse",
+    "NetTlsHandshake",
 ]
 
 /// The builtins only std's modules see on the WASM target (`Builtin::WASM_ONLY`).
diff --git a/selfhost/src/lower_call.nova b/selfhost/src/lower_call.nova
index 61acaf4a..d906bb76 100644
--- a/selfhost/src/lower_call.nova
+++ b/selfhost/src/lower_call.nova
@@ -104,6 +104,7 @@ pub const BUILTIN_LOWERING: [String] = [
     "NetLocalPort",
     "NetAccept",
     "NetConnectTimeout",
+    "NetTlsHandshake",
     "BytesLen",
     "BytesFromString",
     "BytesIsUtf8",
diff --git a/selfhost/src/mir.nova b/selfhost/src/mir.nova
index 8ede26d4..0f7e5230 100644
--- a/selfhost/src/mir.nova
+++ b/selfhost/src/mir.nova
@@ -146,6 +146,7 @@ pub const RT_FUNC_VARIANTS: [String] = [
     "NetLocalPort",
     "NetAccept",
     "NetConnectTimeout",
+    "NetTlsHandshake",
     "BytesLen",
     "BytesFromString",
     "BytesIsUtf8",
@@ -268,6 +269,7 @@ pub const RT_FUNC_SIGNATURES: [(String, String)] = [
     ("nova_rt_net_local_port", "(I64) -> I64"),
     ("nova_rt_net_accept_future", "(I64) -> Ptr"),
     ("nova_rt_net_connect_timeout_future", "(Ptr, I64) -> Ptr"),
+    ("nova_rt_net_tls_handshake_future", "(I64, Ptr, I64) -> Ptr"),
     ("nova_rt_bytes_len", "(Ptr) -> I64"),
     ("nova_rt_bytes_from_string", "(Ptr) -> Ptr"),
     ("nova_rt_bytes_is_utf8", "(Ptr) -> I8"),
diff --git a/selfhost/src/typeck_call.nova b/selfhost/src/typeck_call.nova
index 3dbf819f..9b23d9c7 100644
--- a/selfhost/src/typeck_call.nova
+++ b/selfhost/src/typeck_call.nova
@@ -763,6 +763,7 @@ pub fn builtin_signature(builtin: Int) -> (Vec<Ty>, Ty) {
         "NetLocalPort" => (Vec::from_array([TyInt]), TyInt)
         "NetAccept" => (Vec::from_array([TyInt]), TyFuture(TyInt))
         "NetConnectTimeout" => (Vec::from_array([TyString, TyInt]), TyFuture(TyInt))
+        "NetTlsHandshake" => (Vec::from_array([TyInt, TyString, TyInt]), TyFuture(TyInt))
         "BytesLen" => (Vec::from_array([TyBytes]), TyInt)
         "BytesFromString" => (Vec::from_array([TyString]), TyBytes)
         "BytesIsUtf8" => (Vec::from_array([TyBytes]), TyBool)
````

- [ ] **Step 4: The green.** The build, `S` in three runs (prefix `s2`),
  `SH > "$P/exec65b/sh-2.txt" 2>&1` with its build, CI's `clang-18`
  command (`clang-2.txt`) and the release walk (`release-2.txt`), as the
  Conventions write them, with this step's labels; then Task 1, Step 4's
  checks, each a command of its own, with this step's labels and the
  first replaced by:

  ```sh
  grep -c '^test tls::tests::.* ok$' "$P/exec65b/s2-a.txt"; awk '/Running tests\/install_scripts.rs/ {f = 1} f && /^test result/ {print; exit}' "$P/exec65b/s2-c.txt"
  ```

  Expected: each build `Finished`, no warning; `S` `2972 1 9 117`, its
  runs `1370 1 8`, `2 0 0` and `1600 0 1` (134.2, 1.3 and 247.2 s, the
  replay's on this machine), 23 more library tests, `tls.rs`', the IPv6
  test the one failure; `SH` `73 passed; 0 failed; 3 ignored` (181.21 s);
  the `clang-18` command `3
  passed`, `s1 golden: 164 passed, 9 excluded, ...` and `bootstrap: S1 ==
  S2 == S3, 12825376 bytes each; N's .ll the same from S0, S1 and S2,
  13046383 bytes` (105.6 s; with TLS in the debug runtime and H31's
  tables; N's `.ll` 5,154 bytes more, N's seven entries and S0's new
  `declare`); `release golden: 164 passed, 9 excluded, ...` (30.2 s);
  then `23` and `install_scripts`' `test result: ok. 9 passed; 0 failed;
  0 ignored; 0 measured; 0 filtered out`; `cargo fmt`, both Clippy commands and `nova fmt` clean; the
  lock's `67564fa1b3b8a781d39224eed76ca219bb918005a480631f2e11fa6186296529`;
  `0` (no `.snap.new`). The replay printed each line as here, with
  `bootstrap: S1 by S0 16.84 s` and `install_scripts` in 15.69 s; the
  selfhost build compiled `nova-cli` (10.32 s), and the release walk
  compiled it again first (2.40 s; Conventions, "The build"); it read
  32,974 MiB before each of `S`'s runs, 30,761 right after the third and
  32,885 right after `SH`. Then `cleantmp`.
- [ ] **Step 5: Commit.** The message:

```sh
cat > "$P/exec65b/msg-65b-t2.txt" <<'EOF'
runtime: rustls and webpki-roots, TLS sessions in the socket table, and net_tls_handshake in S0's and N's tables

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  Then `git add -A`; `git status --short` lists 14 `A` and 20 `M`; `git
  commit -F "$P/exec65b/msg-65b-t2.txt"`; `git diff --stat c7b0159f HEAD
  -- . ':(exclude)docs/superpowers'` prints nothing.

### Task 3: The client: HTTPS in std/http

**Files:** create the goldens `tests/runtime/http_client_https.nova` and
`http_client_https_failures.nova`, each with its `.stdout`; modify
`std/http/lib.nova` (`hop_to`'s handshake after the connect, `exchange`'s
refusal and `no_tls()` gone, `redirect_url`'s refusal of a downgrade, and
the docs), `crates/nova-cli/Cargo.toml` (`rustls`, a dev-dependency) and
`Cargo.lock` (`"rustls"` in `nova-cli`'s list), by ruling (h) in the
tests block; `crates/nova-cli/tests/run_tests.rs` (`TLS_SERVERS`, the
harness's servers, `https_golden`, the two goldens' tests and the two run
tests), `crates/nova-cli/tests/golden/shared.rs`
(`RELEASE_GOLDEN_EXCLUDED`, 9 to 11), `crates/nova-cli/tests/selfhost.rs`
(`LL_UNREACHABLE` 8 to 7), `crates/nova-cli/tests/wasm_tests.rs` (two
`LEFT_OUT` entries), `crates/nova-driver/tests/index_complete.rs` (204
programs and 239 files), and 6.5a's goldens
`tests/runtime/http_client_api.nova` and `http_client_redirects.nova`,
each with its `.stdout`, their `https` lines out (spec §3.10 item 7). The
code block is `std/http/lib.nova` alone.

- [ ] **Step 1: The tests.** `patch_block t3-tests` (the block below),
  then `git status --short` and `sha256sum Cargo.lock`. Expected: nothing
  from `patch_block`; eleven ` M` lines and four `??` (the two goldens and
  their outputs); the lock's
  `aa688d5a602a1804590a8ac52d4ee6f3c834f887ea1fd47aaeff4b7cdad5afd2`, as
  it stays to the end (decision 54).

<!-- patch t3-tests -->
````diff
diff --git a/Cargo.lock b/Cargo.lock
index f62422f8..571a772e 100644
--- a/Cargo.lock
+++ b/Cargo.lock
@@ -981,6 +981,7 @@ dependencies = [
  "nova-pm",
  "nova-runtime",
  "regex",
+ "rustls",
  "semver",
  "serde_json",
  "toml_edit",
diff --git a/crates/nova-cli/Cargo.toml b/crates/nova-cli/Cargo.toml
index c03795fa..84ff6b37 100644
--- a/crates/nova-cli/Cargo.toml
+++ b/crates/nova-cli/Cargo.toml
@@ -83,3 +83,11 @@ flate2 = { workspace = true }
 # pinned exactly, as nova-index pins ureq, so no update moves it; default
 # features. Already in the lockfile through criterion: no package is added.
 regex = "=1.13.1"
+# The TLS servers the HTTPS goldens' tests start on 127.0.0.1 (spec
+# docs/superpowers/specs/2026-12-11-phase-6-5b-https-for-the-http-client-design.md
+# section 3.8, ADR 0068): `rustls` as the runtime has it, pinned exactly to
+# the lock's 0.23.45. `default-features = false`, since the default
+# features would bring in `aws-lc-rs` and give `rustls` two providers in a
+# test build; `tls12` lets one server speak TLS 1.2 alone. No package is
+# added.
+rustls = { version = "=0.23.45", default-features = false, features = ["ring", "std", "tls12"] }
diff --git a/crates/nova-cli/tests/golden/shared.rs b/crates/nova-cli/tests/golden/shared.rs
index 338b9121..d5eeb984 100644
--- a/crates/nova-cli/tests/golden/shared.rs
+++ b/crates/nova-cli/tests/golden/shared.rs
@@ -26,6 +26,14 @@ pub const RELEASE_GOLDEN_EXCLUDED: &[(&str, &str)] = &[
         "fs_permission_denied",
         "its test makes a file it cannot read, and skips as root",
     ),
+    (
+        "http_client_https",
+        "its test serves the TLS ports it connects to",
+    ),
+    (
+        "http_client_https_failures",
+        "its test serves the TLS ports it connects to",
+    ),
     ("net_interleave", "its test serves the port it connects to"),
     ("net_lifetime", "its test serves the port it connects to"),
     ("net_refused", "its test reserves the port it connects to"),
diff --git a/crates/nova-cli/tests/run_tests.rs b/crates/nova-cli/tests/run_tests.rs
index 85bcf7ca..454e2ee3 100644
--- a/crates/nova-cli/tests/run_tests.rs
+++ b/crates/nova-cli/tests/run_tests.rs
@@ -10330,8 +10330,8 @@ fn http_abandoned_send() {
 /// `post` and `ClientRequest` against a `Server` the program serves on a
 /// port it bound itself, the request on the wire as the server got it, each
 /// builder, a `404` and a `500` as responses, `HEAD`, `json_body`, every
-/// URL refused, `https` as `Tls`, a bad method and bad headers, and a
-/// refused connect; under `nova run`, `nova build` and GC stress.
+/// URL refused, a bad method and bad headers, and a refused connect; under
+/// `nova run`, `nova build` and GC stress.
 #[test]
 fn http_client_api_runs() {
     golden_three_ways("http_client_api", true);
@@ -10387,6 +10387,515 @@ fn http_client_large_runs() {
     golden_three_ways("http_client_large", false);
 }
 
+// ---------------------------------------------------------------------------
+// HTTPS (spec
+// docs/superpowers/specs/2026-12-11-phase-6-5b-https-for-the-http-client-design.md
+// §5 items 1 and 2): the harness's TLS servers, the two goldens and the run
+// tests. Every server is the test's own on `127.0.0.1:0`, every certificate
+// one of `tests/tls/`'s, read at test time; no host is named but
+// `localhost`.
+// ---------------------------------------------------------------------------
+
+/// `tests/tls/NAME`.
+fn tls_file(name: &str) -> PathBuf {
+    repo_root().join("tests/tls").join(name)
+}
+
+/// The certificates in `tests/tls/NAME`.
+fn tls_certs(name: &str) -> Vec<rustls::pki_types::CertificateDer<'static>> {
+    use rustls::pki_types::pem::PemObject;
+    rustls::pki_types::CertificateDer::pem_file_iter(tls_file(name))
+        .expect("a test certificate file")
+        .collect::<Result<_, _>>()
+        .expect("test certificates that parse")
+}
+
+/// The private key in `tests/tls/NAME`.
+fn tls_key(name: &str) -> rustls::pki_types::PrivateKeyDer<'static> {
+    use rustls::pki_types::pem::PemObject;
+    rustls::pki_types::PrivateKeyDer::from_pem_file(tls_file(name)).expect("a test key")
+}
+
+/// The harness's TLS servers, each by its name in what they saw, the
+/// certificate and key it presents, and whether it speaks TLS 1.2 alone:
+/// the trusted server, the CA's leaf for `localhost`, `127.0.0.1` and
+/// `::1`, over TLS 1.3 and 1.2; the same leaf over TLS 1.2 alone; a second
+/// CA's leaf, which nothing trusts; and the CA's leaf for `example.test`
+/// alone. Their ports go to a golden's ports file in this order.
+const TLS_SERVERS: [(&str, &str, &str, bool); 4] = [
+    ("trusted", "server.pem", "server-key.pem", false),
+    ("tls12", "server.pem", "server-key.pem", true),
+    ("untrusted", "untrusted.pem", "untrusted-key.pem", false),
+    ("wrong-name", "wrong-name.pem", "wrong-name-key.pem", false),
+];
+
+/// A server configuration over `rustls`'s `ring` provider, as the runtime
+/// builds its client's (never `builder()`, which a second provider would
+/// make panic): `cert` and `key` from `tests/tls/`, TLS 1.2 alone or both
+/// versions, ALPN `http/1.1` offered, and `rustls`'s default session
+/// resumption and TLS 1.3 tickets.
+fn tls_server_config(
+    cert: &str,
+    key: &str,
+    tls12_only: bool,
+) -> std::sync::Arc<rustls::ServerConfig> {
+    let provider = std::sync::Arc::new(rustls::crypto::ring::default_provider());
+    let versions: &[&'static rustls::SupportedProtocolVersion] = if tls12_only {
+        &[&rustls::version::TLS12]
+    } else {
+        rustls::ALL_VERSIONS
+    };
+    let mut config = rustls::ServerConfig::builder_with_provider(provider)
+        .with_protocol_versions(versions)
+        .expect("the ring provider's versions")
+        .with_no_client_auth()
+        .with_single_cert(tls_certs(cert), tls_key(key))
+        .expect("a test certificate and its key");
+    config.alpn_protocols = vec![b"http/1.1".to_vec()];
+    std::sync::Arc::new(config)
+}
+
+/// The harness's TLS servers (spec 6.5b §5 item 1): one thread for each of
+/// [`TLS_SERVERS`], accepting on a non-blocking listener on `127.0.0.1:0`
+/// and polling `shutdown`, as [`EchoServer`] does, and one thread for each
+/// connection, which serves a `rustls` `ServerConnection` over the blocking
+/// socket ([`serve_tls_connection`]). Each connection's end goes to `seen`,
+/// after its server's name. Dropping it stops the servers and joins every
+/// thread, so `seen` is whole after a drop.
+struct TlsServers {
+    ports: Vec<u16>,
+    shutdown: std::sync::Arc<std::sync::atomic::AtomicBool>,
+    seen: std::sync::Arc<std::sync::Mutex<Vec<String>>>,
+    handles: Vec<std::thread::JoinHandle<()>>,
+}
+
+impl TlsServers {
+    fn start() -> TlsServers {
+        let shutdown = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
+        let seen = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
+        let mut ports = Vec::new();
+        let mut handles = Vec::new();
+        for (name, cert, key, tls12_only) in TLS_SERVERS {
+            let config = tls_server_config(cert, key, tls12_only);
+            let listener = std::net::TcpListener::bind("127.0.0.1:0")
+                .expect("bind an ephemeral loopback port");
+            listener
+                .set_nonblocking(true)
+                .expect("listener supports non-blocking accept");
+            let port = listener
+                .local_addr()
+                .expect("bound listener has a local address")
+                .port();
+            ports.push(port);
+            let shutdown = std::sync::Arc::clone(&shutdown);
+            let seen = std::sync::Arc::clone(&seen);
+            handles.push(std::thread::spawn(move || {
+                let mut connections = Vec::new();
+                while !shutdown.load(std::sync::atomic::Ordering::SeqCst) {
+                    match listener.accept() {
+                        Ok((tcp, _)) => {
+                            let config = std::sync::Arc::clone(&config);
+                            let seen = std::sync::Arc::clone(&seen);
+                            connections.push(std::thread::spawn(move || {
+                                let end = serve_tls_connection(tcp, config, port);
+                                seen.lock()
+                                    .expect("the servers' log")
+                                    .push(format!("{name}: {end}"));
+                            }));
+                        }
+                        Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
+                            std::thread::sleep(std::time::Duration::from_millis(5));
+                        }
+                        Err(_) => break,
+                    }
+                }
+                for connection in connections {
+                    let _ = connection.join();
+                }
+            }));
+        }
+        TlsServers {
+            ports,
+            shutdown,
+            seen,
+            handles,
+        }
+    }
+
+    /// The port of the server named `name` in [`TLS_SERVERS`].
+    fn port(&self, name: &str) -> u16 {
+        let at = TLS_SERVERS
+            .iter()
+            .position(|(n, ..)| *n == name)
+            .expect("a server's name");
+        self.ports[at]
+    }
+
+    /// Stop the servers, join every thread, and give what they saw.
+    fn stopped(mut self) -> Vec<String> {
+        self.stop();
+        let seen = self.seen.lock().expect("the servers' log").clone();
+        seen
+    }
+
+    fn stop(&mut self) {
+        self.shutdown
+            .store(true, std::sync::atomic::Ordering::SeqCst);
+        for handle in self.handles.drain(..) {
+            let _ = handle.join();
+        }
+    }
+}
+
+impl Drop for TlsServers {
+    fn drop(&mut self) {
+        self.stop();
+    }
+}
+
+/// One connection to a harness TLS server, whose own port is `port`: the
+/// handshake, one HTTP request read whole, the answer its target names
+/// ([`tls_answer`]), with `close_notify` or without; then the write side
+/// shut and the socket read to its end, so the server never closes with
+/// bytes unread, which would make its close a reset that cuts the client's
+/// reading short. Returns how the connection ended: `served` and the
+/// target, or the step that failed and why.
+fn serve_tls_connection(
+    tcp: std::net::TcpStream,
+    config: std::sync::Arc<rustls::ServerConfig>,
+    port: u16,
+) -> String {
+    use std::io::{Read, Write};
+    let limit = Some(std::time::Duration::from_secs(10));
+    if tcp.set_nonblocking(false).is_err()
+        || tcp.set_read_timeout(limit).is_err()
+        || tcp.set_write_timeout(limit).is_err()
+    {
+        return "set-up failed".to_string();
+    }
+    let conn = match rustls::ServerConnection::new(config) {
+        Ok(conn) => conn,
+        Err(e) => return format!("session: {e}"),
+    };
+    let mut tls = rustls::StreamOwned::new(conn, tcp);
+    while tls.conn.is_handshaking() {
+        if let Err(e) = tls.conn.complete_io(&mut tls.sock) {
+            return format!("handshake: {e}");
+        }
+    }
+    let (head, body) = match read_http_request(&mut tls) {
+        Ok(request) => request,
+        Err(why) => return format!("request: {why}"),
+    };
+    let field = |name: &str| {
+        head.lines()
+            .skip(1)
+            .find_map(|line| {
+                let (n, v) = line.split_once(':')?;
+                n.trim()
+                    .eq_ignore_ascii_case(name)
+                    .then(|| v.trim().to_string())
+            })
+            .unwrap_or_else(|| "-".to_string())
+    };
+    let line = head.lines().next().unwrap_or("");
+    let target = line.split(' ').nth(1).unwrap_or("").to_string();
+    let request_line = line.trim_end_matches(" HTTP/1.1");
+    let host = field("host").replace(&format!(":{port}"), ":PORT");
+    let version = tls
+        .conn
+        .protocol_version()
+        .map_or("-".to_string(), |v| format!("{v:?}"));
+    let alpn = tls
+        .conn
+        .alpn_protocol()
+        .map_or("-".to_string(), |p| String::from_utf8_lossy(p).into_owned());
+    let sni = tls.conn.server_name().unwrap_or("-").to_string();
+    let echo = format!(
+        "tls {version} | alpn {alpn} | sni {sni} | {request_line} | host {host} | auth {} | body [{}]",
+        field("authorization"),
+        String::from_utf8_lossy(&body)
+    );
+    let (wire, close_notify) = tls_answer(&target, &echo);
+    if let Err(e) = tls.write_all(&wire).and_then(|()| tls.flush()) {
+        return format!("answer: {e}");
+    }
+    if close_notify {
+        tls.conn.send_close_notify();
+        let _ = tls.flush();
+    }
+    let _ = tls.sock.shutdown(std::net::Shutdown::Write);
+    let mut rest = [0u8; 4096];
+    while matches!(tls.sock.read(&mut rest), Ok(n) if n > 0) {}
+    format!("served {target}")
+}
+
+/// One HTTP request from `tls`: its head, through the blank line, and its
+/// body, by its `content-length`.
+fn read_http_request(tls: &mut impl std::io::Read) -> Result<(String, Vec<u8>), String> {
+    let mut got = Vec::new();
+    let mut buf = [0u8; 4096];
+    let mut more = |got: &mut Vec<u8>| match tls.read(&mut buf) {
+        Ok(0) => Err("the end of the stream".to_string()),
+        Ok(n) => {
+            got.extend_from_slice(&buf[..n]);
+            Ok(())
+        }
+        Err(e) => Err(e.to_string()),
+    };
+    let head_end = loop {
+        if let Some(at) = got.windows(4).position(|w| w == b"\r\n\r\n") {
+            break at + 4;
+        }
+        more(&mut got)?;
+    };
+    let head = String::from_utf8_lossy(&got[..head_end]).into_owned();
+    let length = head
+        .lines()
+        .find_map(|line| {
+            let (n, v) = line.split_once(':')?;
+            n.trim()
+                .eq_ignore_ascii_case("content-length")
+                .then(|| v.trim().parse::<usize>().ok())?
+        })
+        .unwrap_or(0);
+    while got.len() < head_end + length {
+        more(&mut got)?;
+    }
+    Ok((head, got[head_end..head_end + length].to_vec()))
+}
+
+/// What a harness TLS server writes for `target`, and whether it sends
+/// `close_notify` after it: a body by its `content-length`, in chunks, or
+/// to the close; to the close or by its length without `close_notify`; 1 MiB
+/// of `0123456789abcdef`; a redirect to `/echo?moved` on itself or to
+/// `http://127.0.0.1:1/`; and for any other target `echo`, what the server
+/// saw, by its length.
+fn tls_answer(target: &str, echo: &str) -> (Vec<u8>, bool) {
+    let by_length = |body: &str| {
+        format!(
+            "HTTP/1.1 200 OK\r\ncontent-length: {}\r\n\r\n{body}",
+            body.len()
+        )
+    };
+    let moved = |location: &str| {
+        format!("HTTP/1.1 302 Found\r\nlocation: {location}\r\ncontent-length: 0\r\n\r\n")
+    };
+    let to_the_close = |body: &str| format!("HTTP/1.1 200 OK\r\nconnection: close\r\n\r\n{body}");
+    let (wire, close_notify) = match target {
+        "/length" => (by_length("a body by its length"), true),
+        "/chunked" => (
+            "HTTP/1.1 200 OK\r\ntransfer-encoding: chunked\r\n\r\n2\r\na \r\n4\r\nbody\r\na\r\n in chunks\r\n0\r\n\r\n"
+                .to_string(),
+            true,
+        ),
+        "/close" => (to_the_close("a body to the close"), true),
+        "/length-unclean" => (by_length("a body by its length"), false),
+        "/close-unclean" => (to_the_close("a body to the close"), false),
+        "/large" => (by_length(&"0123456789abcdef".repeat(65536)), true),
+        "/moved" => (moved("/echo?moved"), true),
+        "/to-http" => (moved("http://127.0.0.1:1/"), true),
+        _ => (by_length(echo), true),
+    };
+    (wire.into_bytes(), close_notify)
+}
+
+/// A golden of the HTTPS client (spec 6.5b §5 item 1), with the harness's
+/// TLS servers around it: [`TlsServers`] started; their ports written, in
+/// [`TLS_SERVERS`]' order, to `temp_dir()/nova_<name>_ports.txt` for the
+/// program to read, as [`EchoServer`] writes its port; and
+/// `NOVA_TEST_TLS_ROOTS` set to `tests/tls/ca.pem` on every run: `nova
+/// run`; `nova build` and the binary; where `gc_stress`, `nova run` under
+/// `NOVA_GC_STRESS=1`; and, under `NOVA_REQUIRE_CLANG=1`, `nova build
+/// --release` and the binary, which `release_golden_suite` leaves to this
+/// (`RELEASE_GOLDEN_EXCLUDED`). Each run's time goes to standard error.
+/// Returns what the servers saw, once they have stopped.
+fn https_golden(name: &str, gc_stress: bool) -> Vec<String> {
+    let servers = TlsServers::start();
+    let ports_path = std::env::temp_dir().join(format!("nova_{name}_ports.txt"));
+    let ports: Vec<String> = servers.ports.iter().map(u16::to_string).collect();
+    std::fs::write(&ports_path, ports.join(" ")).expect("write the ports file");
+    let source = repo_root().join(format!("tests/runtime/{name}.nova"));
+    let expected = std::fs::read_to_string(source.with_extension("stdout"))
+        .expect("expected-output fixture exists")
+        .replace("\r\n", "\n");
+    let roots = tls_file("ca.pem");
+    let limit = std::time::Duration::from_secs(300);
+    let ran = |how: &str, mut cmd: Command| {
+        let started = std::time::Instant::now();
+        let out = cmd
+            .env("NOVA_TEST_TLS_ROOTS", &roots)
+            .timeout(limit)
+            .assert()
+            .success();
+        eprintln!("{name}, {how}: {} ms", started.elapsed().as_millis());
+        let stdout = String::from_utf8_lossy(&out.get_output().stdout).replace("\r\n", "\n");
+        assert_eq!(stdout, expected, "{name}, {how}");
+    };
+    let mut run = nova();
+    run.arg("run").arg(&source);
+    ran("nova run", run);
+
+    let dir = std::env::temp_dir().join(format!("nova-https-test-{name}"));
+    std::fs::create_dir_all(&dir).expect("the build directory");
+    let exe = dir.join(format!("{name}{}", std::env::consts::EXE_SUFFIX));
+    let built = std::time::Instant::now();
+    nova()
+        .arg("build")
+        .arg(&source)
+        .arg("-o")
+        .arg(&exe)
+        .assert()
+        .success();
+    eprintln!("{name}, nova build: {} ms", built.elapsed().as_millis());
+    ran("built", Command::new(&exe));
+
+    if gc_stress {
+        let mut stressed = nova();
+        stressed.env("NOVA_GC_STRESS", "1").arg("run").arg(&source);
+        ran("GC stress", stressed);
+    }
+    if std::env::var("NOVA_REQUIRE_CLANG").as_deref() == Ok("1") {
+        let built = std::time::Instant::now();
+        nova()
+            .arg("build")
+            .arg("--release")
+            .arg(&source)
+            .arg("-o")
+            .arg(&exe)
+            .env("NO_COLOR", "1")
+            .assert()
+            .success();
+        eprintln!(
+            "{name}, nova build --release: {} ms",
+            built.elapsed().as_millis()
+        );
+        ran("built with --release", Command::new(&exe));
+    }
+    let _ = std::fs::remove_dir_all(&dir);
+    let _ = std::fs::remove_file(&ports_path);
+    servers.stopped()
+}
+
+/// `std/http`'s client over HTTPS (spec 6.5b §3.4, §5 item 1): `get` and
+/// `post` to the trusted server by address and by name, and once as
+/// `HTTPS://`, the server's echo of the TLS version, ALPN, SNI, `host` and
+/// the body; each framing of a body, with and without `close_notify`; a body
+/// of 1 MiB; the TLS-1.2-only server; and the redirects from `http` to
+/// `https`, on the TLS server, and from `https` to `http`, refused; under
+/// `nova run`, `nova build`, GC stress and, under `NOVA_REQUIRE_CLANG=1`,
+/// `--release`. Every connection the servers took was served.
+#[test]
+fn http_client_https_runs() {
+    let seen = https_golden("http_client_https", true);
+    assert!(!seen.is_empty(), "the servers saw no connection");
+    for end in &seen {
+        assert!(
+            end.starts_with("trusted: served ") || end.starts_with("tls12: served "),
+            "{seen:#?}"
+        );
+    }
+}
+
+/// `std/http`'s client when TLS fails (spec 6.5b §3.4, §5 item 1): a leaf
+/// of an untrusted CA and a leaf for another name, each `Tls` with
+/// `rustls`'s words; the program's own servers that answer in plain text,
+/// close after the ClientHello and say nothing, the last `Timeout`; under
+/// `nova run`, `nova build`, GC stress and, under `NOVA_REQUIRE_CLANG=1`,
+/// `--release`. The harness's two servers each saw the client's alert, once
+/// a run.
+#[test]
+fn http_client_https_failures_runs() {
+    let seen = https_golden("http_client_https_failures", true);
+    let runs = if std::env::var("NOVA_REQUIRE_CLANG").as_deref() == Ok("1") {
+        4
+    } else {
+        3
+    };
+    let mut ends: Vec<&str> = seen.iter().map(String::as_str).collect();
+    ends.sort_unstable();
+    let mut expected = vec!["untrusted: handshake: received fatal alert: UnknownCA"; runs];
+    expected.extend(vec![
+        "wrong-name: handshake: received fatal alert: BadCertificate";
+        runs
+    ]);
+    assert_eq!(ends, expected);
+}
+
+/// The program `https_without_the_test_roots_is_unknown_issuer` and
+/// `https_with_a_bad_test_roots_file_is_tls` run, in a directory of the
+/// test's own, `nova-https-test-<label>`: one `get` to `url`, and its
+/// result's kind, `Tls` or another, and message.
+fn one_https_get(label: &str, url: &str) -> PathBuf {
+    let dir = std::env::temp_dir().join(format!("nova-https-test-{label}"));
+    std::fs::create_dir_all(&dir).expect("temp dir");
+    let path = dir.join("main.nova");
+    let source = format!(
+        "async fn main() {{\n    match get(\"{url}\").await {{\n        Ok(r) => println(\"Ok ${{r.status}}\")\n        Err(e) => {{\n            let kind = match e.kind {{\n                Tls => \"Tls\"\n                _ => \"another kind\"\n            }}\n            println(\"${{kind}} ${{e.message}}\")\n        }}\n    }}\n}}\n"
+    );
+    std::fs::write(&path, source).expect("write the program");
+    path
+}
+
+/// With `NOVA_TEST_TLS_ROOTS` unset, the trusted server is refused (spec
+/// 6.5b §5 item 2): the roots built into the runtime alone do not trust the
+/// test CA, so `Tls`, `UnknownIssuer`.
+#[test]
+fn https_without_the_test_roots_is_unknown_issuer() {
+    let servers = TlsServers::start();
+    let port = servers.port("trusted");
+    let program = one_https_get("no-roots", &format!("https://127.0.0.1:{port}/echo"));
+    let out = nova()
+        .env_remove("NOVA_TEST_TLS_ROOTS")
+        .arg("run")
+        .arg(&program)
+        .timeout(std::time::Duration::from_secs(120))
+        .assert()
+        .success();
+    let stdout = String::from_utf8_lossy(&out.get_output().stdout).replace("\r\n", "\n");
+    assert_eq!(
+        stdout,
+        format!("Tls TLS with 127.0.0.1:{port} failed: invalid peer certificate: UnknownIssuer\n")
+    );
+}
+
+/// A `NOVA_TEST_TLS_ROOTS` that cannot be used fails the handshake to a
+/// loopback peer, saying why (spec 6.5b §3.3, §5 item 2): a missing file,
+/// then a file with no certificate, each `Tls`, the message naming the
+/// variable.
+#[test]
+fn https_with_a_bad_test_roots_file_is_tls() {
+    let servers = TlsServers::start();
+    let port = servers.port("trusted");
+    let program = one_https_get("bad-roots", &format!("https://127.0.0.1:{port}/echo"));
+    let dir = std::env::temp_dir().join("nova-https-test-bad-roots");
+    std::fs::create_dir_all(&dir).expect("temp dir");
+    let missing = dir.join("missing.pem");
+    let _ = std::fs::remove_file(&missing);
+    let empty = dir.join("empty.pem");
+    std::fs::write(&empty, "no certificate here\n").expect("write the empty roots file");
+    let got = |roots: &PathBuf| {
+        let out = nova()
+            .env("NOVA_TEST_TLS_ROOTS", roots)
+            .arg("run")
+            .arg(&program)
+            .timeout(std::time::Duration::from_secs(120))
+            .assert()
+            .success();
+        String::from_utf8_lossy(&out.get_output().stdout).replace("\r\n", "\n")
+    };
+    let prefix = format!("Tls TLS with 127.0.0.1:{port} failed: NOVA_TEST_TLS_ROOTS: ");
+    let unread = got(&missing);
+    assert!(
+        unread.starts_with(&format!("{prefix}cannot read {}: ", missing.display())),
+        "{unread}"
+    );
+    assert_eq!(
+        got(&empty),
+        format!("{prefix}{} holds no certificate\n", empty.display())
+    );
+}
+
 /// `std/process`'s `args()` under `nova run FILE -- ARGS`: index 0 is FILE as
 /// written, and an argument with spaces and an empty one each arrive whole.
 /// Run from the repository root so FILE is a fixed relative path. Design:
diff --git a/crates/nova-cli/tests/selfhost.rs b/crates/nova-cli/tests/selfhost.rs
index b6279825..a7811c92 100644
--- a/crates/nova-cli/tests/selfhost.rs
+++ b/crates/nova-cli/tests/selfhost.rs
@@ -6196,7 +6196,7 @@ const LL_ERRORS: [(&str, &str); 4] = [
 
 /// The forms of [`ll_forms`] the compared `.ll` may lack, each with its
 /// reason (5.5a, spec §2 items 5 and 7, §5.3, §6.3).
-const LL_UNREACHABLE: [(&str, &str); 8] = [
+const LL_UNREACHABLE: [(&str, &str); 7] = [
     (
         "call @nova_rt_test_selector",
         "TestSelector: only test mode's synthesized `main` calls it, and test mode's code \
@@ -6227,12 +6227,6 @@ const LL_UNREACHABLE: [(&str, &str); 8] = [
         "`&`, `|`, `^`, `<<` and `&=` on `Float` are E0013 and `~` E0010 before MIR, and lowering \
          makes no other float `Bin`",
     ),
-    (
-        "call @nova_rt_net_tls_handshake_future",
-        "NetTlsHandshake: no std code calls it before the client's HTTPS, and a program's call is \
-         E0001; this entry goes when the client's goldens reach it, which the `reached` check \
-         below enforces",
-    ),
 ];
 
 /// Every form the emitter handles (5.5a, spec §6.3), as
diff --git a/crates/nova-cli/tests/wasm_tests.rs b/crates/nova-cli/tests/wasm_tests.rs
index 0c651a4f..44ff2566 100644
--- a/crates/nova-cli/tests/wasm_tests.rs
+++ b/crates/nova-cli/tests/wasm_tests.rs
@@ -3080,6 +3080,14 @@ const LEFT_OUT: &[(&str, &str)] = &[
     ("fs_write_then_read", "std/fs"),
     ("http_client_api", "std/http, std/net, std/process"),
     ("http_client_framing", "std/http, std/net, std/process"),
+    (
+        "http_client_https",
+        "std/fs, std/http, std/net, std/process",
+    ),
+    (
+        "http_client_https_failures",
+        "std/fs, std/http, std/net, std/process",
+    ),
     ("http_client_large", "std/http, std/net, std/process"),
     ("http_client_redirects", "std/http, std/net, std/process"),
     ("http_client_timeouts", "std/http, std/net, std/process"),
diff --git a/crates/nova-driver/tests/index_complete.rs b/crates/nova-driver/tests/index_complete.rs
index 22517791..eb0232e9 100644
--- a/crates/nova-driver/tests/index_complete.rs
+++ b/crates/nova-driver/tests/index_complete.rs
@@ -260,8 +260,9 @@ fn every_name_in_the_corpora_is_indexed() {
     // `regex_linear`, 196 after `regex_tour`; 200 after 6.5a added
     // `http_client_api`, `http_client_framing`, `http_client_timeouts` and
     // `http_client_large`, 201 after `http_client_redirects`, 202 after
-    // `http_handler_awaits`.
-    assert_eq!(programs.len(), 202, "{programs:#?}");
+    // `http_handler_awaits`; 204 after 6.5b added `http_client_https` and
+    // `http_client_https_failures`.
+    assert_eq!(programs.len(), 204, "{programs:#?}");
     let mut files = 0;
     let mut failures: Vec<String> = Vec::new();
     for (k, path) in programs.iter().enumerate() {
@@ -299,8 +300,9 @@ fn every_name_in_the_corpora_is_indexed() {
     // `regex_linear`, 231 after `regex_tour`; 235 after 6.5a added
     // `http_client_api`, `http_client_framing`, `http_client_timeouts` and
     // `http_client_large`, 236 after `http_client_redirects`, 237 after
-    // `http_handler_awaits`.
-    assert_eq!(files, 237);
+    // `http_handler_awaits`; 239 after 6.5b added `http_client_https` and
+    // `http_client_https_failures`.
+    assert_eq!(files, 239);
     failures.sort();
     failures.dedup();
     assert!(
diff --git a/tests/runtime/http_client_api.nova b/tests/runtime/http_client_api.nova
index ba574ae8..63b20d7f 100644
--- a/tests/runtime/http_client_api.nova
+++ b/tests/runtime/http_client_api.nova
@@ -236,8 +236,8 @@ async fn main() {
         Err(e) => println("not utf-8: ${kind_name(e.kind)} ${e.message}")
     }
 
-    // Every URL the client refuses, and `https`, before any lookup; PORT
-    // stands for the server's port.
+    // Every URL the client refuses, before any lookup; PORT stands for the
+    // server's port.
     let refused = [
         "ftp://127.0.0.1/",
         "127.0.0.1/echo",
@@ -256,8 +256,6 @@ async fn main() {
         "http://127.0.0_1/",
         "http://[127.0.0.1;]/",
         "http://[127.0.0.1]:PORT/echo",
-        "https://127.0.0.1/",
-        "HTTPS://127.0.0.1:PORT/",
     ]
     for url in refused {
         println(shown("url ${url}", get("${port}".join(url.split("PORT"))).await))
diff --git a/tests/runtime/http_client_api.stdout b/tests/runtime/http_client_api.stdout
index 20e1fa0d..deeef665 100644
--- a/tests/runtime/http_client_api.stdout
+++ b/tests/runtime/http_client_api.stdout
@@ -44,8 +44,6 @@ url http://127.0.0.1/café: InvalidUrl invalid URL: a character that is not visi
 url http://127.0.0_1/: InvalidUrl invalid URL: the host is not a name or an address
 url http://[127.0.0.1;]/: InvalidUrl invalid URL: the host is not a name or an address
 url http://[127.0.0.1]:PORT/echo: InvalidUrl invalid URL: the host is not a name or an address
-url https://127.0.0.1/: Tls https is not supported yet
-url HTTPS://127.0.0.1:PORT/: Tls https is not supported yet
 bad method: BadRequestLine the method is not an HTTP token
 line feed: BadHeader the header x-a holds a carriage return, a line feed or a NUL
 return: BadHeader the header x-a holds a carriage return, a line feed or a NUL
diff --git a/tests/runtime/http_client_https.nova b/tests/runtime/http_client_https.nova
new file mode 100644
index 00000000..e72e5320
--- /dev/null
+++ b/tests/runtime/http_client_https.nova
@@ -0,0 +1,124 @@
+// `std/http`'s client over HTTPS (6.5b spec §3.4; §5 item 1): `get`, `post`
+// and `ClientRequest` against the TLS servers `run_tests.rs`'s
+// `https_golden` starts on 127.0.0.1, whose ports it writes to a file for
+// this program: one speaking TLS 1.3 and 1.2 and one TLS 1.2 alone, each
+// presenting `tests/tls/`'s leaf for `localhost`, `127.0.0.1` and `::1`,
+// whose CA the test trusts through `NOVA_TEST_TLS_ROOTS`. A server's `/echo`
+// answers with what it saw: the TLS version, the ALPN protocol, the SNI
+// name, the request line, `host` and `authorization`, and the body, its own
+// port shown as PORT. Then each framing of a body over TLS, with and without
+// `close_notify`; a body of 1 MiB, in many records; and the redirects: from
+// a `Server` this program serves over plain HTTP to `https`, on the TLS
+// server itself, and from `https` to `http`, refused before anything is
+// connected. No host but `127.0.0.1` and `localhost` is named. `listen_on`
+// serves until a signal, so the program ends with `exit`.
+
+// The ports `https_golden` wrote, in its order: the server speaking TLS 1.3
+// and 1.2, the one speaking TLS 1.2 alone, and two this program leaves to
+// `http_client_https_failures`.
+async fn ports() -> [String] {
+    match read_to_string("${temp_dir()}/nova_http_client_https_ports.txt").await {
+        Ok(text) => text.trim().split(" ")
+        Err(e) => panic("read the ports file: ${e.message}")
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
+// A response's status and body, or an error's kind and message.
+fn shown(label: String, r: Result<Response, HttpError>) -> String {
+    match r {
+        Ok(resp) => "${label}: ${resp.status} ${resp.body.to_string().unwrap_or("<not utf-8>")}"
+        Err(e) => "${label}: ${kind_name(e.kind)} ${e.message}"
+    }
+}
+
+// The plain server's redirect to the TLS server on `port`.
+async fn to_https(port: String, req: Request) -> Response {
+    Response::redirect("https://127.0.0.1:${port}/echo?from-http")
+}
+
+async fn main() {
+    let p = ports().await
+    let trusted = p[0]
+    let by_address = "https://127.0.0.1:${trusted}"
+    let by_name = "https://localhost:${trusted}"
+    let hello = bytes_from_string("hello")
+
+    // By address, no SNI is sent; by name, `localhost` is. ALPN `http/1.1`
+    // either way, and `host` as for `http`.
+    println(shown("get by address", get("${by_address}/echo").await))
+    println(shown("post by address", post("${by_address}/echo", "text/plain", hello).await))
+    println(shown("get by name", get("${by_name}/echo").await))
+    println(shown("post by name", post("${by_name}/echo", "text/plain", hello).await))
+    println(shown("scheme in capitals", get("HTTPS://127.0.0.1:${trusted}/echo").await))
+    let put = ClientRequest::new(Put, "${by_address}/echo")
+        .header("Authorization", "Bearer t")
+        .body(bytes_from_string("abc"))
+    println(shown("put", put.send().await))
+
+    // Each framing: by `content-length`, in chunks and to the close, each
+    // after `close_notify`; then without it, a whole body by its length
+    // accepted, and a body to the close refused, since a cut cannot be seen
+    // otherwise.
+    println(shown("by its length", get("${by_address}/length").await))
+    println(shown("chunked", get("${by_address}/chunked").await))
+    println(shown("to the close", get("${by_address}/close").await))
+    println(shown("by its length, no close_notify", get("${by_address}/length-unclean").await))
+    println(shown("to the close, no close_notify", get("${by_address}/close-unclean").await))
+
+    // 1 MiB, in many TLS records.
+    let pattern = "0123456789abcdef".repeat(65536)
+    match get("${by_address}/large").await {
+        Ok(r) => {
+            let same = r.body.to_string().unwrap_or("") == pattern
+            println("1 MiB: ${r.status} ${r.body.len()} bytes, as sent ${same}")
+        }
+        Err(e) => println("1 MiB: ${kind_name(e.kind)} ${e.message}")
+    }
+
+    // A server that speaks TLS 1.2 alone.
+    let tls12 = p[1]
+    println(shown("TLS 1.2 alone", get("https://127.0.0.1:${tls12}/echo").await))
+
+    // Redirects: from `http` to `https`, another origin by its scheme, so
+    // the request's own `authorization` is dropped; on the TLS server itself,
+    // where it is kept; and from `https` to `http`, refused with `Tls`
+    // before anything is connected to port 1.
+    let l = match bind("127.0.0.1:0") {
+        Ok(l) => l
+        Err(e) => panic("bind: ${e.message}")
+    }
+    let plain = match l.local_port() {
+        Ok(port) => port
+        Err(e) => panic("local_port: ${e.message}")
+    }
+    let app = Server::new().get("/to-https", |req: Request| to_https(trusted, req))
+    let _ = spawn(app.listen_on(l))
+    let owned = |url: String| ClientRequest::new(Get, url).header("Authorization", "Bearer t")
+    println(shown("from http to https", owned("http://127.0.0.1:${plain}/to-https").send().await))
+    println(shown("on the TLS server", owned("${by_address}/moved").send().await))
+    println(shown("from https to http", owned("${by_address}/to-http").send().await))
+    exit(0)
+}
diff --git a/tests/runtime/http_client_https.stdout b/tests/runtime/http_client_https.stdout
new file mode 100644
index 00000000..f0fff8d2
--- /dev/null
+++ b/tests/runtime/http_client_https.stdout
@@ -0,0 +1,16 @@
+get by address: 200 tls TLSv1_3 | alpn http/1.1 | sni - | GET /echo | host 127.0.0.1:PORT | auth - | body []
+post by address: 200 tls TLSv1_3 | alpn http/1.1 | sni - | POST /echo | host 127.0.0.1:PORT | auth - | body [hello]
+get by name: 200 tls TLSv1_3 | alpn http/1.1 | sni localhost | GET /echo | host localhost:PORT | auth - | body []
+post by name: 200 tls TLSv1_3 | alpn http/1.1 | sni localhost | POST /echo | host localhost:PORT | auth - | body [hello]
+scheme in capitals: 200 tls TLSv1_3 | alpn http/1.1 | sni - | GET /echo | host 127.0.0.1:PORT | auth - | body []
+put: 200 tls TLSv1_3 | alpn http/1.1 | sni - | PUT /echo | host 127.0.0.1:PORT | auth Bearer t | body [abc]
+by its length: 200 a body by its length
+chunked: 200 a body in chunks
+to the close: 200 a body to the close
+by its length, no close_notify: 200 a body by its length
+to the close, no close_notify: Transport the connection closed without TLS close_notify
+1 MiB: 200 1048576 bytes, as sent true
+TLS 1.2 alone: 200 tls TLSv1_2 | alpn http/1.1 | sni - | GET /echo | host 127.0.0.1:PORT | auth - | body []
+from http to https: 200 tls TLSv1_3 | alpn http/1.1 | sni - | GET /echo?from-http | host 127.0.0.1:PORT | auth - | body []
+on the TLS server: 200 tls TLSv1_3 | alpn http/1.1 | sni - | GET /echo?moved | host 127.0.0.1:PORT | auth Bearer t | body []
+from https to http: Tls a redirect from https to http is refused
diff --git a/tests/runtime/http_client_https_failures.nova b/tests/runtime/http_client_https_failures.nova
new file mode 100644
index 00000000..9b023daf
--- /dev/null
+++ b/tests/runtime/http_client_https_failures.nova
@@ -0,0 +1,196 @@
+// `std/http`'s client when TLS fails (6.5b spec §3.4; §5 item 1): two TLS
+// servers `run_tests.rs`'s `https_golden` starts on 127.0.0.1, whose ports
+// it writes to a file for this program, one presenting a leaf of a second
+// CA, which nothing trusts, and one the test CA's leaf for `example.test`
+// alone; and three servers of this program's own, on ports it bound
+// itself, that never speak TLS: one answers with a plain HTTP response and
+// reads until the client closes, one closes once it has read the
+// ClientHello, and one accepts and says nothing. Each failure is `Tls`,
+// `TLS with <host>:PORT failed: ` and why, PORT standing for the port, but
+// the silent server's, which is `Timeout` at the request's deadline, the
+// time it took checked against wide bounds and printed as `bounded true`.
+// After each of its own servers' lines, the program shows what that server
+// saw: the client closing, or a ClientHello. Each of its servers holds its
+// connection for 15 seconds at most, so a client that waited without a
+// deadline would get another error, after far longer. No host but
+// `127.0.0.1` and `localhost` is named. The program ends with `exit`.
+
+// How long each of this program's servers holds its connection.
+const HOLD_MS: Int = 15000
+
+// The client's deadline against the silent server, and the most a request
+// may take on a slow machine.
+const DEADLINE_MS: Int = 300
+
+const BOUND_MS: Int = 10000
+
+// The ports `https_golden` wrote, in its order: two this program leaves to
+// `http_client_https`, then the untrusted CA's server and the
+// `example.test` one.
+async fn ports() -> [String] {
+    match read_to_string("${temp_dir()}/nova_http_client_https_failures_ports.txt").await {
+        Ok(text) => text.trim().split(" ")
+        Err(e) => panic("read the ports file: ${e.message}")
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
+// A response's status, or an error's kind and message, `port` shown as
+// PORT.
+fn shown(label: String, r: Result<Response, HttpError>, port: String) -> String {
+    match r {
+        Ok(resp) => "${label}: ${resp.status}"
+        Err(e) => "${label}: ${kind_name(e.kind)} ${":PORT".join(e.message.split(":${port}"))}"
+    }
+}
+
+// Whether the client closes `conn` within `HOLD_MS`: its end of the stream,
+// or an error, after whatever it sent.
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
+// Whether `conn` gives one whole TLS record within `HOLD_MS`, a handshake
+// record (type 22) holding a ClientHello (type 1). The record is read to its
+// last byte, so a close after it leaves nothing unread.
+async fn read_a_hello(conn: TcpStream) -> Bool {
+    let started = Instant::now()
+    let mut got = bytes_from_string("")
+    while started.elapsed().as_millis() < HOLD_MS {
+        if got.len() >= 5 {
+            let length = got.byte_at(3).unwrap_or(0) * 256 + got.byte_at(4).unwrap_or(0)
+            if got.len() >= 5 + length {
+                return got.byte_at(0).unwrap_or(0) == 22 && got.byte_at(5).unwrap_or(0) == 1
+            }
+        }
+        match conn.read_timeout(4096, HOLD_MS).await {
+            Ok(b) => {
+                if b.len() == 0 { return false }
+                got = got.concat(b)
+            }
+            Err(e) => {
+                match e.kind {
+                    TimedOut => {}
+                    _ => return false
+                }
+            }
+        }
+    }
+    false
+}
+
+// One connection to this program's server `kind` on `l`: `plain` answers
+// in plain HTTP and reads until the client closes, `closer` reads the
+// ClientHello and closes, and `silent` says nothing and reads until the
+// client closes; what it saw is pushed onto `saw`.
+async fn own(kind: String, l: TcpListener, mut saw: Vec<String>) {
+    match l.accept().await {
+        Ok(conn) => {
+            if kind == "plain" {
+                let wire = bytes_from_string("HTTP/1.1 200 OK\r\ncontent-length: 2\r\n\r\nhi")
+                let _ = conn.write(wire).await
+                saw.push("the client closed ${closed_by_the_client(conn).await}")
+            } else if kind == "closer" {
+                saw.push("it read a ClientHello ${read_a_hello(conn).await}")
+            } else {
+                saw.push("the client closed ${closed_by_the_client(conn).await}")
+            }
+            let _ = conn.close().await
+        }
+        Err(e) => saw.push("accept: ${e.message}")
+    }
+}
+
+// A server of this program's own, `kind`, on a port it binds, serving one
+// connection: its port.
+fn started(kind: String, saw: Vec<String>) -> String {
+    let l = match bind("127.0.0.1:0") {
+        Ok(l) => l
+        Err(e) => panic("bind: ${e.message}")
+    }
+    let port = match l.local_port() {
+        Ok(port) => port
+        Err(e) => panic("local_port: ${e.message}")
+    }
+    let _ = spawn(own(kind, l, saw))
+    "${port}"
+}
+
+// What this program's server saw, `saw`'s entry `at`, once it is there or
+// `BOUND_MS` has passed.
+async fn server_saw(saw: Vec<String>, at: Int) {
+    let waited = Instant::now()
+    while saw.len() <= at && waited.elapsed().as_millis() < BOUND_MS {
+        sleep(Duration::from_millis(10)).await
+    }
+    println("  the server: ${saw.get(at).unwrap_or("nothing")}")
+}
+
+async fn main() {
+    let p = ports().await
+    let untrusted = p[2]
+    let other_name = p[3]
+    let saw: Vec<String> = Vec::new()
+
+    // The server's certificate refused: a CA the test does not trust, and a
+    // leaf for another name.
+    println(shown("unknown issuer", get("https://127.0.0.1:${untrusted}/echo").await, untrusted))
+    println(shown("another name", get("https://localhost:${other_name}/echo").await, other_name))
+
+    // A server that answers in plain HTTP, and one that closes after the
+    // ClientHello.
+    let plain = started("plain", saw)
+    println(shown("a plain HTTP server", get("https://127.0.0.1:${plain}/").await, plain))
+    server_saw(saw, 0).await
+    let closer = started("closer", saw)
+    let closed = get("https://127.0.0.1:${closer}/").await
+    println(shown("closed after the ClientHello", closed, closer))
+    server_saw(saw, 1).await
+
+    // A server that says nothing: the handshake waits for the request's one
+    // deadline, and no longer.
+    let silent = started("silent", saw)
+    let from = Instant::now()
+    let r = ClientRequest::new(Get, "https://127.0.0.1:${silent}/")
+        .timeout_ms(DEADLINE_MS)
+        .send().await
+    let ms = from.elapsed().as_millis()
+    let bounded = ms >= DEADLINE_MS && ms <= BOUND_MS
+    println("${shown("a silent server", r, silent)} bounded ${bounded}")
+    server_saw(saw, 2).await
+    exit(0)
+}
diff --git a/tests/runtime/http_client_https_failures.stdout b/tests/runtime/http_client_https_failures.stdout
new file mode 100644
index 00000000..e5aba952
--- /dev/null
+++ b/tests/runtime/http_client_https_failures.stdout
@@ -0,0 +1,8 @@
+unknown issuer: Tls TLS with 127.0.0.1:PORT failed: invalid peer certificate: UnknownIssuer
+another name: Tls TLS with localhost:PORT failed: invalid peer certificate: certificate not valid for name "localhost"; certificate is only valid for DnsName("example.test")
+a plain HTTP server: Tls TLS with 127.0.0.1:PORT failed: received corrupt message of type InvalidContentType
+  the server: the client closed true
+closed after the ClientHello: Tls TLS with 127.0.0.1:PORT failed: the connection closed during the TLS handshake
+  the server: it read a ClientHello true
+a silent server: Timeout the request took longer than 300 ms bounded true
+  the server: the client closed true
diff --git a/tests/runtime/http_client_redirects.nova b/tests/runtime/http_client_redirects.nova
index 60690970..84d85286 100644
--- a/tests/runtime/http_client_redirects.nova
+++ b/tests/runtime/http_client_redirects.nova
@@ -17,8 +17,7 @@
 // request's own `authorization`, `cookie` and `host`, and back to A without
 // them still; statuses not followed; `max_redirects`; chains of 10 and 11; a
 // redirect's body left unread and its connection closed; the locations
-// refused, an `https` one before any connect; and one deadline over every
-// hop. No host but `127.0.0.1` is named. The servers serve until the program
+// refused; and one deadline over every hop. No host but `127.0.0.1` is named. The servers serve until the program
 // ends, so it ends with `exit`.
 
 // The client's deadline over the slow chain, and the most it may take on a
@@ -94,7 +93,6 @@ fn answers(a: Int, b: Int) -> Map<String, String> {
     m.insert("/r/bare", "HTTP/1.1 301 Moved\r\ncontent-length: 4\r\n\r\nbare")
     let unread = "HTTP/1.1 302 Found\r\nlocation: /echo?unread\r\ncontent-length: 100000\r\n\r\n"
     m.insert("/r/unread", "${unread}only part of it")
-    m.insert("/r/https", moved(302, "https://127.0.0.1:${a}/echo"))
     m.insert("/r/ftp", moved(302, "ftp://127.0.0.1:${a}/file"))
     m.insert("/r/data", moved(302, "data:,hello"))
     m.insert("/r/space", moved(302, "/a b"))
@@ -366,10 +364,9 @@ async fn main() {
     }
     println("unread body: its connection closed by the client ${closed.get(0).unwrap_or(false)}")
 
-    // Locations the client refuses: an `https` one with `Tls`, before it
-    // connects anywhere, and another scheme, or one a URL cannot hold, with
-    // `BadResponse`. Each server read the first request only.
-    for target in ["/r/https", "/r/ftp", "/r/data", "/r/space", "/r/userinfo", "/r/no-host"] {
+    // Locations the client refuses: another scheme, or one a URL cannot
+    // hold, with `BadResponse`. Each server read the first request only.
+    for target in ["/r/ftp", "/r/data", "/r/space", "/r/userinfo", "/r/no-host"] {
         sent("refused ${target}", ClientRequest::new(Get, "${base}${target}"), log).await
     }
 
diff --git a/tests/runtime/http_client_redirects.stdout b/tests/runtime/http_client_redirects.stdout
index 7d36e742..a57725ac 100644
--- a/tests/runtime/http_client_redirects.stdout
+++ b/tests/runtime/http_client_redirects.stdout
@@ -85,8 +85,6 @@ unread body: 200 echoed by A
   A GET /r/unread
   A GET /echo?unread
 unread body: its connection closed by the client true
-refused /r/https: Tls https is not supported yet
-  A GET /r/https
 refused /r/ftp: BadResponse a redirect's location cannot be followed
   A GET /r/ftp
 refused /r/data: BadResponse a redirect's location cannot be followed
````

- [ ] **Step 2: Their failure.** Each a command of its own:

  ```sh
  dfchk "Task 3 Step 2, before the build"
  cargo build --locked --workspace
  cargo test --locked --workspace --no-run > "$P/exec65b/t3-fail.txt" 2>&1; echo "exit $?"; grep -c '^warning\|^error' "$P/exec65b/t3-fail.txt"
  cleantmp; dfchk "Task 3 Step 2, before the run tests"
  S --test run_tests -- --exact http_client_https_runs http_client_https_failures_runs https_without_the_test_roots_is_unknown_issuer https_with_a_bad_test_roots_file_is_tls http_client_api_runs http_client_redirects_runs > "$P/exec65b/t3-red.txt" 2>&1; echo "exit $?"
  grep '^test result\|^test .* FAILED$' "$P/exec65b/t3-red.txt"; grep -c 'Tls https is not supported yet' "$P/exec65b/t3-red.txt"
  grep -A5 '^---- https_without_the_test_roots_is_unknown_issuer stdout' "$P/exec65b/t3-red.txt" | grep '^  left\|^ right' | sed 's/127\.0\.0\.1:[0-9]*/127.0.0.1:PORT/'
  cleantmp; dfchk "Task 3 Step 2, before selfhost.rs's check"
  SH --exact every_form_the_emitter_handles_occurs_in_the_compared_ll > "$P/exec65b/t3-sh.txt" 2>&1; echo "exit $?"
  grep '^test result\|^no compared' "$P/exec65b/t3-sh.txt"
  cleantmp; dfchk "Task 3 Step 2, before WASM's gate and the index"
  S --test wasm_tests --test index_complete -- --exact every_runtime_program_is_in_the_gate_or_left_out every_name_in_the_corpora_is_indexed > "$P/exec65b/t3-pass.txt" 2>&1; echo "exit $?"
  grep '^test result' "$P/exec65b/t3-pass.txt"
  ```

  Expected: the build `Finished`, no warning; `exit 0` and `0`: by
  ruling (h), `nova-cli`'s `rustls` dev-dependency comes with the block,
  so the harness's TLS servers build (the first split's red was `E0433`,
  "cannot find module or crate `rustls`", fifteen times); then `exit 101`,
  the four new tests FAILED, `http_client_https_runs`,
  `http_client_https_failures_runs`,
  `https_without_the_test_roots_is_unknown_issuer` and
  `https_with_a_bad_test_roots_file_is_tls`, and `test result: FAILED. 2
  passed; 4 failed; 0 ignored; 0 measured; 379 filtered out`, then `4`:
  every line of the four is `Tls https is not supported yet`, `std/http`
  still refusing `https` (30.66 s, the replay's on this machine); and

  ```
    left: "Tls https is not supported yet\n"
   right: "Tls TLS with 127.0.0.1:PORT failed: invalid peer certificate: UnknownIssuer\n"
  ```

  (`run_tests.rs:10856`). The two that pass are 6.5a's
  `http_client_api_runs` and `http_client_redirects_runs`, whose `https`
  lines the block takes out with their outputs, the client's code
  changing nothing else they print (decision 53). Then `exit 101`, `test
  result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 75 filtered
  out` and `no compared .ll holds ["call @nova_rt_net_tls_handshake_future"]`
  (`selfhost.rs:6496`; 53.13 s in the replay): the entry is gone and no
  program calls the builtin
  yet. Then `exit 0` and two `test result: ok. 1 passed` lines: WASM's
  gate and `index_complete` (204 programs and 239 files) pass before the
  code, counting the golden files the block adds, which use `std/http`'s
  API as it is (decision 53; 33.16 s for the index in the replay). The
  replay printed each line as here, the four panics at
  `run_tests.rs:10856` and, for the other three, `:10733` twice and
  `:10889`; each of the three runs first compiled `nova-cli` (2.63, 3.91
  and 1.10 s; the third `nova-driver` too; Conventions, "The build"), the
  step having no selfhost build before `SH --exact`; it read 32,974 MiB
  at each of its four readings. Then `cleantmp`.
- [ ] **Step 3: The code.** `patch_block t3-code` (the block below), then
  `git status --short`. Expected: nothing; then twelve ` M` lines (the
  eleven and `std/http/lib.nova`) and the four `??`.

<!-- patch t3-code -->
````diff
diff --git a/std/http/lib.nova b/std/http/lib.nova
index 5d562aa2..d68d02e1 100644
--- a/std/http/lib.nova
+++ b/std/http/lib.nova
@@ -1,6 +1,6 @@
 //! An HTTP/1.1 server and client: requests read and parsed, responses built
 //! and written, a router that sends each request to a handler by its method
-//! and path, and a client that sends requests over plain HTTP.
+//! and path, and a client that sends requests over HTTP and HTTPS.
 //!
 //! `Server` is the simple way in: give it a handler for each method and path
 //! pattern with `get`, `post`, `put`, `delete` or `route`, and one for every
@@ -19,9 +19,11 @@
 //! `ClientRequest` any other, with headers of its own, a deadline and limits
 //! on the body and on the redirects followed. A response of any status is
 //! `Ok`; an `HttpError` says why no response came that the client could
-//! read. It speaks plain HTTP only: an `https` URL is refused. Every
-//! module sees these names without an import, and a module's own definition
-//! of one of them shadows the one here.
+//! read. An `https` request goes over TLS 1.3 or 1.2, the server's
+//! certificate checked against Mozilla's root certificates, which each
+//! program carries from the `nova` that built it. Every module sees these
+//! names without an import, and a module's own definition of one of them
+//! shadows the one here.
 //!
 //! Only `Content-Length` says how long a request's body is: chunked transfer
 //! encoding is not supported in a request, and a chunked request's body is
@@ -106,9 +108,10 @@
 // function. Routes by method, `:name` parameters
 // (`req.params`), `405`, and the form, query and cookie readers shipped in
 // Phase 4.7 (docs/superpowers/specs/2026-10-21-phase-4-7-fullstack-blog-design.md
-// §3). The client, `get`, `post` and `ClientRequest`, over plain HTTP, is
-// 6.5a's (that spec's §3.2 and §3.3), at the end of this file; `https` waits
-// for 6.5b. `Server::listen` shuts down gracefully on SIGTERM or SIGINT
+// §3). The client, `get`, `post` and `ClientRequest`, is 6.5a's (that spec's
+// §3.2 and §3.3), at the end of this file, and its HTTPS 6.5b's
+// (docs/superpowers/specs/2026-12-11-phase-6-5b-https-for-the-http-client-design.md
+// §3.4). `Server::listen` shuts down gracefully on SIGTERM or SIGINT
 // (Ctrl+Break or Ctrl+C on Windows); see its own comment and
 // docs/adr/0022-process-shutdown-signals.md. See also
 // docs/adr/0019-offset-table-intrinsic-boundary.md and section 6's own dated
@@ -255,8 +258,8 @@ pub type HttpErrorKind =
     | Connect
     /// The request's deadline passed before its response had arrived whole.
     | Timeout
-    /// TLS failed. The client does not support `https` yet, and refuses an
-    /// `https` URL, or a redirect to one, with this kind.
+    /// TLS failed: the handshake or the server's certificate, or a redirect
+    /// from `https` to `http`, which the client refuses.
     | Tls
     /// More redirects came than the request's `max_redirects` allows.
     | TooManyRedirects
@@ -272,13 +275,15 @@ pub record HttpError {
     pub kind: HttpErrorKind,
     /// A short description, such as `duplicate Content-Length header`. For a
     /// `Transport` error it is the connection's own error message, or
-    /// `connection closed mid-head` or `connection closed mid-body`. The
-    /// client's say what failed: `invalid URL: ` and what is wrong with it,
-    /// the runtime's `cannot look up <host>: ` and why, `cannot connect to
-    /// <host>:<port>: ` and why, `the request took longer than <ms> ms`,
-    /// `https is not supported yet`, `more than <n> redirects`, or what the
-    /// response got wrong, such as `malformed chunked body`. None holds more
-    /// of the URL than its host and port.
+    /// `connection closed mid-head` or `connection closed mid-body`, or over
+    /// TLS `the connection closed without TLS close_notify`. The client's
+    /// say what failed: `invalid URL: ` and what is wrong with it, the
+    /// runtime's `cannot look up <host>: ` and why, `cannot connect to
+    /// <host>:<port>: ` and why, `TLS with <host>:<port> failed: ` and why,
+    /// `a redirect from https to http is refused`, `the request took longer
+    /// than <ms> ms`, `more than <n> redirects`, or what the response got
+    /// wrong, such as `malformed chunked body`. None holds more of the URL
+    /// than its host and port.
     pub message: String,
 }
 
@@ -2311,21 +2316,26 @@ fn holds(names: Vec<String>, name: String) -> Bool {
 }
 
 // ---------------------------------------------------------------------------
-// The client: `get`, `post` and `ClientRequest`, over plain HTTP (spec
+// The client: `get`, `post` and `ClientRequest`, over HTTP (spec
 // docs/superpowers/specs/2026-12-08-phase-6-5a-the-http-client-and-handlers-that-await-design.md
-// §3.2, §3.3).
+// §3.2, §3.3) and HTTPS (spec
+// docs/superpowers/specs/2026-12-11-phase-6-5b-https-for-the-http-client-design.md
+// §3.4).
 //
 // One connection per request, `connection: close` sent and the connection
 // closed after the response, on every path, success or error. One deadline
 // covers the whole exchange, from `send`'s start to the body's end, and each
 // wait gets what is left of it: the connect through `net_connect_timeout`,
-// which closes its own socket at the deadline (spec §3.4.4), the write under
-// `std/time`'s `timeout`, and each read through `read_timeout`. So no wait
-// of the client is without a deadline. The exchange runs in a task of its
-// own, which `send` joins: a caller abandoned under a `timeout`, such as a
-// handler past the server's request deadline, leaves that task to finish by
-// its own deadline and close its socket. A returning `main` waits for it, as
-// for every task (`block_on`); `exit` does not.
+// which closes its own socket at the deadline (spec §3.4.4), for `https` the
+// TLS handshake through `net_tls_handshake`, which gives up at the deadline
+// it is given, the write under `std/time`'s `timeout`, and each read through
+// `read_timeout`. So no wait of the client is without a deadline. Over TLS,
+// the runtime's TLS session serves `TcpStream`'s reads, writes and close
+// under the same descriptor, and `close` sends `close_notify`. The exchange
+// runs in a task of its own, which `send` joins: a caller abandoned under a
+// `timeout`, such as a handler past the server's request deadline, leaves
+// that task to finish by its own deadline and close its socket. A returning
+// `main` waits for it, as for every task (`block_on`); `exit` does not.
 //
 // The response head is parsed by one intrinsic, `http_parse_response`, the
 // request parser's twin (spec §3.3.3), from at most the first 65,536 bytes
@@ -2451,8 +2461,7 @@ pub async fn post(url: String, content_type: String, body: Bytes) -> Result<Resp
 /// character must be visible ASCII, from `!` to `~`: the client encodes
 /// nothing, so a space or a character outside ASCII is refused, and so is
 /// user information, `name:password@`, before the host. Without a port, the
-/// port is 80 for `http`. An `https` URL is refused: TLS is not supported
-/// yet.
+/// port is 80 for `http` and 443 for `https`.
 ///
 /// The client reads no proxy settings from the environment, such as
 /// `HTTP_PROXY`, and keeps no connection open between requests.
@@ -2661,19 +2670,21 @@ impl ClientRequest {
     ///
     /// Returns an `HttpError`, before anything is sent, of kind `Timeout`
     /// for a deadline below 1, `BadRequestLine` for a method that is not an
-    /// HTTP token, `BadHeader` for a header that cannot be sent, `InvalidUrl`
-    /// for a URL the client cannot read, and `Tls` for an `https` one; then
-    /// `Resolve` if the host cannot be looked up, `Connect` if no address
-    /// takes the connection, whatever each address's error, `Timeout` once
-    /// the deadline has passed and never before, `Transport`
-    /// if a write or a read fails or the connection closes before the
-    /// response is whole, `HeadTooLarge` or `TooManyHeaders` for a head over
-    /// 65,536 bytes or 100 headers, `InvalidUtf8` for a header value that is
-    /// not UTF-8, `BodyTooLarge` for a body over `max_body_bytes`,
+    /// HTTP token, `BadHeader` for a header that cannot be sent, and
+    /// `InvalidUrl` for a URL the client cannot read; then `Resolve` if the
+    /// host cannot be looked up, `Connect` if no address takes the
+    /// connection, whatever each address's error, `Tls` if the TLS handshake
+    /// fails or the server's certificate is refused, `Timeout` once the
+    /// deadline has passed and never before, `Transport` if a write or a
+    /// read fails or the connection closes before the response is whole, or
+    /// a TLS connection ends without `close_notify` where that could cut a
+    /// body short, `HeadTooLarge` or `TooManyHeaders` for a head over 65,536
+    /// bytes or 100 headers, `InvalidUtf8` for a header value that is not
+    /// UTF-8, `BodyTooLarge` for a body over `max_body_bytes`,
     /// `TooManyRedirects` for a redirect past `max_redirects`, `Tls` for a
-    /// redirect to an `https` URL, and `BadResponse` for a response it cannot
-    /// read, a redirect to a location in another scheme or that a URL cannot
-    /// hold among them.
+    /// redirect from `https` to `http`, and `BadResponse` for a response it
+    /// cannot read, a redirect to a location in another scheme or that a URL
+    /// cannot hold among them.
     ///
     /// A request to a server this example starts on the loopback address,
     /// and one the client refuses:
@@ -2758,7 +2769,6 @@ async fn exchange(r: ClientRequest) -> Result<Response, HttpError> {
         Ok(u) => u
         Err(e) => return Err(e)
     }
-    if u.scheme == "https" { return Err(no_tls()) }
     // A copy of its own, which a redirect changes for the hops after it:
     // `r` is the caller's, and a record is shared on assignment.
     let mut hop = copied(r)
@@ -2788,9 +2798,10 @@ async fn exchange(r: ClientRequest) -> Result<Response, HttpError> {
     Err(too_late(r.deadline_ms))
 }
 
-// One hop: a connection to `u` made with what is left of the deadline, the
-// request written and its response read, and the connection closed, whatever
-// the result.
+// One hop: a connection to `u` made with what is left of the deadline, and
+// for `https` a TLS handshake over it with what is then left (6.5b spec
+// §3.4), the request written and its response read, and the connection
+// closed, whatever the result.
 async fn hop_to(r: ClientRequest, u: ClientUrl, started: Instant) -> Result<Response, HttpError> {
     let left = r.deadline_ms - started.elapsed().as_millis()
     if left < 1 { return Err(too_late(r.deadline_ms)) }
@@ -2812,6 +2823,25 @@ async fn hop_to(r: ClientRequest, u: ClientUrl, started: Instant) -> Result<Resp
         return Err(HttpError { kind: Connect, message: "cannot connect to ${addr}: ${why}" })
     }
     let conn = TcpStream { fd: decode_count(fs_take_bytes()) }
+    if u.scheme == "https" {
+        let left = r.deadline_ms - started.elapsed().as_millis()
+        if left < 1 {
+            let _ = conn.close().await
+            return Err(too_late(r.deadline_ms))
+        }
+        // Straight-line from the await to the slot read, as the connect's
+        // is. The certificate is checked against `u.host`, lower-cased and
+        // without brackets; the message names `addr`, the host and port.
+        // Status 6 is the handshake's deadline, which is the exchange's:
+        // the handshake counts it from a clock read after `left`'s.
+        let shook = net_tls_handshake(conn.fd, u.host, left).await
+        if shook != 0 {
+            let why = fs_last_error_message()
+            let _ = conn.close().await
+            if shook == 6 { return Err(too_late(r.deadline_ms)) }
+            return Err(HttpError { kind: Tls, message: "TLS with ${addr} failed: ${why}" })
+        }
+    }
     let c = Incoming {
         conn: conn,
         buf: bytes_from_string(""),
@@ -3377,7 +3407,8 @@ fn is_redirect(status: Int) -> Bool {
 // anything else a relative path, merged with `from`'s path up to its last
 // `/`. The fragment is dropped, and the path's `.` and `..` segments removed
 // (RFC 3986 §5.2.4). A location in another scheme, or one `url_of` refuses,
-// is `BadResponse`; an `https` one is `Tls`, as an `https` URL is.
+// is `BadResponse`; one from `https` to `http` is `Tls`, a downgrade the
+// client refuses before it connects anywhere (6.5b spec §3.4).
 fn redirect_url(from: ClientUrl, location: String) -> Result<ClientUrl, HttpError> {
     let mut reference = location
     match reference.index_of("#") {
@@ -3403,7 +3434,9 @@ fn redirect_url(from: ClientUrl, location: String) -> Result<ClientUrl, HttpErro
         Ok(u) => u
         Err(_) => return Err(bad_response("a redirect's location cannot be followed"))
     }
-    if u.scheme == "https" { return Err(no_tls()) }
+    if from.scheme == "https" && u.scheme == "http" {
+        return Err(HttpError { kind: Tls, message: "a redirect from https to http is refused" })
+    }
     let target = without_dot_segments(u.target)
     Ok(ClientUrl { scheme: u.scheme, host: u.host, port: u.port, target: target })
 }
@@ -3507,8 +3540,6 @@ fn bad_url(what: String) -> HttpError {
 
 fn bad_response(what: String) -> HttpError { HttpError { kind: BadResponse, message: what } }
 
-fn no_tls() -> HttpError { HttpError { kind: Tls, message: "https is not supported yet" } }
-
 // The deadline as at least 0, as `max_body_bytes` takes a limit.
 fn too_late(ms: Int) -> HttpError {
     let shown = if ms < 0 { 0 } else { ms }
````

- [ ] **Step 4: The green.** The build, `S` in three runs (prefix `s3`),
  `SH > "$P/exec65b/sh-3.txt" 2>&1` with its build, CI's `clang-18`
  command (`clang-3.txt`) and the release walk (`release-3.txt`), as the
  Conventions write them, with this step's labels; then the two goldens
  with `--release`, as the Test job runs them on Linux, each a command of
  its own:

  ```sh
  cleantmp; dfchk "Task 3 Step 4, before the goldens with --release"
  NOVA_REQUIRE_CLANG=1 NOVA_CLANG=clang-18 S --test run_tests -- --exact --nocapture http_client_https_runs http_client_https_failures_runs > "$P/exec65b/t3-release.txt" 2>&1; echo "exit $?"
  grep '^test result' "$P/exec65b/t3-release.txt"; grep -c 'http_client_https[a-z_]*, [A-Za-z -]*: [0-9]* ms$' "$P/exec65b/t3-release.txt"
  ```

  then Task 1, Step 4's checks, with this step's labels, the first
  replaced by `grep -c '^test http_client_https\(_failures\)\?_runs ... ok$\|^test https_with.* ok$' "$P/exec65b/s3-c.txt"`.
  Expected: each build `Finished`, no warning; `S` `2976 1 9 117`, its
  runs `1370 1 8`, `2 0 0` and `1604 0 1` (139.1, 1.4 and 249.6 s, the
  replay's on this machine), the IPv6 test the one failure; `SH` `73
  passed; 0 failed; 3 ignored` (194.95 s); the
  `clang-18` command `3 passed`, `s1 golden: 164 passed, 11 excluded,
  ...` and `bootstrap: S1 == S2 == S3, 12825376 bytes each; N's .ll the
  same from S0, S1 and S2, 13046383 bytes` (105.6 s); `release golden:
  164 passed, 11 excluded, ...` (27.9 s; the two new goldens among the
  excluded, their
  own tests serving their ports); then `exit 0`, `test result: ok. 2
  passed; 0 failed; 0 ignored; 0 measured; 383 filtered out` (6.5 s in
  the replay) and `12`, each golden's six times on standard error, `nova
  run`, `nova build`, the binary, GC stress, `nova build --release` and
  the binary built so (decision 73; the replay's `http_client_https` GC
  stress 3,018 ms the longest, part 3's 2,728, far from spec §6 item 3's
  20 s); then `4`
  (the new tests pass); the checks clean; the lock's
  `aa688d5a602a1804590a8ac52d4ee6f3c834f887ea1fd47aaeff4b7cdad5afd2`; `0`
  (no `.snap.new`). The replay printed each line as here, with
  `bootstrap: S1 by S0 14.79 s`, and the goldens' times
  `http_client_https` 780, 1,065, 129, 3,018, 1,259 and 129 ms and
  `http_client_https_failures` 892, 893, 332, 887, 1,041 and 332 ms; the
  selfhost build compiled `nova-cli` (8.74 s), and the release walk
  compiled it again first (2.38 s; Conventions, "The build"); it read
  32,973 MiB before each of `S`'s runs, 30,752 right after the third and
  32,883 right after `SH`. Then `cleantmp`.
- [ ] **Step 5: Commit.** The message:

```sh
cat > "$P/exec65b/msg-65b-t3.txt" <<'EOF'
std/http: HTTPS in the client

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  Then `git add -A`; `git status --short` lists 4 `A` and 12 `M`; `git
  commit -F "$P/exec65b/msg-65b-t3.txt"`; `git diff --stat 08ed8d14 HEAD
  -- . ':(exclude)docs/superpowers'` prints nothing.

### Task 4: The docs: HTTPS in 20-STDLIB.md, and the link in 14-CODEGEN.md

**Files:** modify `nova-spec/20-STDLIB.md` (§1's dated note; §6's dated
amendment after 2026-12-10's, before the section's code block, which
stays: HTTPS, the end of a body, redirects, the errors' table and what is
not yet built; no code block, no signature having changed) and
`nova-spec/14-CODEGEN.md` (§11's dated amendment after 2026-11-20's: S0's
and N's flag, MSVC's `/OPT:REF` default, N knowing macOS by `uname -s`).
`std/http`'s module docs and the runtime's doc comments changed with their
code (Tasks 2 and 3; ruling (d)). No build or test reads these files
(decision 57): the suite does not run.

- [ ] **Step 1: The scripts.** `claims68.py`, the docs' claims against
  what holds them (ruling (g), decision 41; 6.5a's `claims67.py`, here a
  list of every claim of `20-STDLIB.md` §6's amendment and §1's note and
  of `14-CODEGEN.md` §11's amendment, each with its holders, or named as
  held in part or by none, as ADR 0068 §9 records them):

```sh
cat > "$P/exec65b/claims68.py" <<'NOVA_65B_EOF'
#!/usr/bin/env python3
"""claims68.py: the 6.5b docs' claims against what holds them (the main
session's ruling (g), as 6.5a's claims67.py; 6.4's V2: no doc claims more
than the code), run from the repository's root at Tasks 4 and 5, after the
review's fixes and on `main` (Task 7). The texts are 6.5b's own:
nova-spec/20-STDLIB.md's §6 amendment, from its dated line, "**Amended
<day> (branch `claude/loving-archimedes-frtf5q-65b`, ADR" with "0068):
HTTPS for the client.**" after it, to the section's `nova` block
("module std.http"); its §1 note, from its dated line to "§6 has the
details."; and nova-spec/14-CODEGEN.md's §11 amendment, from its dated
line to "ADR 0068 gives the sizes.".

held: each claim's words are in its text, and each of its holders is
  there: a golden's output line (`line`, the whole line), a test (`fn`, a
  `fn NAME(` in the file), a file (`file`), or words in a file (`has`).
in part, by none: each claim's words are in its text, and ADR 0068's §9
  ("### 9. The docs" to "### 10.") names it by the words given, once ADR
  0068 is there (Task 5 on); before it is (Task 4), that is said and not
  failed.
Prints each check and `claims: ok` or `claims: FAILED`; before Task 4's
block, `claims: FAILED: the amendment's dated line is not there`.
"""
import os
import re
import sys

STDLIB, CODEGEN = "nova-spec/20-STDLIB.md", "nova-spec/14-CODEGEN.md"
ADR = "docs/adr/0068-https-for-the-http-client.md"
OWN = r"(?:\d{4}-\d{2}-\d{2}|2026-12-\.\.)"
BR = "`claude/loving-archimedes-frtf5q-65b`"
FENCE = "`" * 3  # a code fence, written so that no fence breaks the plan's own
GOLD = "tests/runtime/http_client_https.stdout"
FAIL = "tests/runtime/http_client_https_failures.stdout"
TLS = "crates/nova-runtime/src/tls.rs"
RUN = "crates/nova-cli/tests/run_tests.rs"
SELFHOST = "crates/nova-cli/tests/selfhost.rs"
BY_ADDRESS = "get by address: 200 tls TLSv1_3 | alpn http/1.1 | sni - | GET /echo | host 127.0.0.1:PORT | auth - | body []"
TLS12 = "TLS 1.2 alone: 200 tls TLSv1_2 | alpn http/1.1 | sni - | GET /echo | host 127.0.0.1:PORT | auth - | body []"
DOWNGRADE = "from https to http: Tls a redirect from https to http is refused"
NO_NOTIFY = "to the close, no close_notify: Transport the connection closed without TLS close_notify"
ISSUER = "unknown issuer: Tls TLS with 127.0.0.1:PORT failed: invalid peer certificate: UnknownIssuer"
SILENT = "a silent server: Timeout the request took longer than 300 ms bounded true"


def section(path, start_rx, end_words, after):
    text = open(path, encoding="utf-8").read()
    m = re.search(start_rx, text)
    if not m:
        return None
    end = text.index(end_words, m.start()) + (len(end_words) if after else 0)
    return " ".join(text[m.start():end].split())


S6 = section(STDLIB, r"(?m)^\*\*Amended %s \(branch %s, ADR\n0068\): HTTPS for the client\.\*\*" % (OWN, BR),
             FENCE + "nova\nmodule std.http", False)
if S6 is None:
    sys.exit("claims: FAILED: the amendment's dated line is not there")
S1 = section(STDLIB, r"(?m)^\*\*Amended %s \(branch %s,\nADR 0068\): `std/http`'s client speaks HTTPS\.\*\*"
             % (OWN, BR), "§6 has the details.", True)
S11 = section(CODEGEN, r"(?m)^\*\*Amended %s \(branch %s, ADR\n0068\):\*\* every native program is linked" % (OWN, BR),
              "ADR 0068 gives the sizes.", True)
TEXTS = {"§6": S6, "§1": S1, "§11": S11}

HELD = [
    ("A.1 get, post and send over TLS", "§6",
     "`get`, `post` and `ClientRequest`'s `send` send an `https` URL over TLS",
     [("line", GOLD, BY_ADDRESS),
      ("line", GOLD, "post by address: 200 tls TLSv1_3 | alpn http/1.1 | sni - | POST /echo | host 127.0.0.1:PORT "
                     "| auth - | body [hello]"),
      ("line", GOLD, "put: 200 tls TLSv1_3 | alpn http/1.1 | sni - | PUT /echo | host 127.0.0.1:PORT "
                     "| auth Bearer t | body [abc]"),
      ("has", "tests/runtime/http_client_https.nova", "ClientRequest::new(Put,")]),
    ("A.2 TLS 1.3 and 1.2, ALPN http/1.1", "§6", "TLS 1.3 and 1.2; ALPN `http/1.1`;",
     [("line", GOLD, BY_ADDRESS), ("line", GOLD, TLS12), ("fn", TLS, "a_tls_1_2_only_server_is_answered")]),
    ("A.3 SNI for a name, none for an address", "§6",
     "the host sent as SNI when it is a name, and none sent for an address",
     [("line", GOLD, "get by name: 200 tls TLSv1_3 | alpn http/1.1 | sni localhost | GET /echo | host localhost:PORT "
                     "| auth - | body []"),
      ("line", GOLD, BY_ADDRESS), ("fn", TLS, "a_handshake_by_name_sends_it_as_sni")]),
    ("A.4 the certificate checked for the URL's host", "§6", "the server's certificate checked for the URL's host",
     [("line", FAIL, ISSUER),
      ("line", FAIL, 'another name: Tls TLS with localhost:PORT failed: invalid peer certificate: certificate not valid '
                     'for name "localhost"; certificate is only valid for DnsName("example.test")')]),
    ("A.5 the handshake within the one deadline", "§6",
     "runs a TLS handshake within what is left of the request's one deadline",
     [("line", FAIL, SILENT), ("fn", TLS, "a_silent_server_times_the_handshake_out_never_before_its_deadline")]),
    ("A.6 resumption, in memory", "§6",
     "A later handshake in the same run may resume an earlier one's session, kept in memory.",
     [("fn", TLS, "a_second_handshake_to_the_same_server_is_resumed")]),
    ("A.7 close_notify on close, never waiting", "§6",
     "Closing the connection makes one attempt to send TLS `close_notify` and never waits.",
     [("fn", TLS, "close_sends_close_notify_and_the_server_reads_a_clean_end"),
      ("fn", TLS, "close_returns_at_once_against_a_server_that_never_reads")]),
    ("A.8 a body read to the close refused without close_notify", "§6",
     "a body read to the connection's close is `Transport`, `the connection closed without TLS close_notify`, "
     "unless `close_notify` came first",
     [("line", GOLD, NO_NOTIFY), ("line", GOLD, "to the close: 200 a body to the close")]),
    ("A.9 a content-length body accepted with or without close_notify", "§6",
     "a body framed by `content-length`, or chunked, is read to its last byte and accepted, whether or not "
     "`close_notify` follows",
     [("line", GOLD, "by its length, no close_notify: 200 a body by its length"),
      ("line", GOLD, "by its length: 200 a body by its length"), ("line", GOLD, "chunked: 200 a body in chunks")]),
    ("A.10 http to https followed", "§6", "From `http` to `https` is followed",
     [("line", GOLD, "from http to https: 200 tls TLSv1_3 | alpn http/1.1 | sni - | GET /echo?from-http "
                     "| host 127.0.0.1:PORT | auth - | body []")]),
    ("A.11 https to https followed", "§6", "From `https` to `https` is followed.",
     [("line", GOLD, "on the TLS server: 200 tls TLSv1_3 | alpn http/1.1 | sni - | GET /echo?moved "
                     "| host 127.0.0.1:PORT | auth Bearer t | body []")]),
    ("A.12 https to http refused", "§6",
     "From `https` to `http` is refused with `Tls`, `a redirect from https to http is refused`, before anything is "
     "connected.", [("line", GOLD, DOWNGRADE)]),
    ("A.13 the row of a refused certificate or another handshake failure", "§6",
     "| the server's certificate refused, or another TLS failure in the handshake | `Tls` | `TLS with <host>:<port> "
     "failed: ` and `rustls`'s words, such as `invalid peer certificate: UnknownIssuer` |",
     [("line", FAIL, ISSUER),
      ("line", FAIL, "a plain HTTP server: Tls TLS with 127.0.0.1:PORT failed: received corrupt message of type "
                     "InvalidContentType")]),
    ("A.14 the row of an end during the handshake", "§6",
     "| the connection ends during the handshake | `Tls` | `TLS with <host>:<port> failed: the connection closed "
     "during the TLS handshake` |",
     [("line", FAIL, "closed after the ClientHello: Tls TLS with 127.0.0.1:PORT failed: the connection closed during "
                     "the TLS handshake")]),
    ("A.15 the row of the downgrade", "§6",
     "| a redirect from `https` to `http` | `Tls` | `a redirect from https to http is refused` |",
     [("line", GOLD, DOWNGRADE)]),
    ("A.16 the row of the deadline", "§6",
     "| the deadline, in the handshake as anywhere | `Timeout` | `the request took longer than <ms> ms` |",
     [("line", FAIL, SILENT)]),
    ("A.17 the row of an end without close_notify", "§6",
     "| the end without `close_notify` where it could cut a body short | `Transport` | `the connection closed "
     "without TLS close_notify` |", [("line", GOLD, NO_NOTIFY)]),
    ("A.18 the pinned version's words", "§6", "`rustls`'s words are those of the version the runtime pins, 0.23.45",
     [("fn", TLS, "each_handshake_failure_has_its_status_and_words"),
      ("has", "crates/nova-runtime/Cargo.toml", 'rustls = { version = "=0.23.45"')]),
    ("A.19 one runtime function, std's alone", "§6",
     "behind one runtime function, `net_tls_handshake`, which only std calls",
     [("fn", "crates/nova-resolver/src/lib.rs", "the_net_builtins_are_std_only")]),
    ("A.20 no signature changes", "§6", "No signature changes, so this amendment has no code block of its own",
     [("fn", "crates/nova-cli/tests/stability.rs", "std_public_signatures_match_their_snapshots"),
      ("file", "crates/nova-cli/tests/snapshots/stability__std_http.snap", None)]),
    ("A.21 native only", "§6", "and the client stays native only",
     [("file", "crates/nova-cli/tests/selfhost/cases/resolve-wasm/get_on_wasm_is_e0092.nova", None)]),
    ("B.1 an https URL over TLS 1.3 or 1.2", "§1", "An `https` URL is sent over TLS 1.3 or 1.2, by `rustls` in the runtime",
     [("line", GOLD, BY_ADDRESS), ("line", GOLD, TLS12)]),
    ("B.2 the downgrade refused", "§1", "a redirect from `https` to `http` is refused", [("line", GOLD, DOWNGRADE)]),
    ("B.3 no signature changes, native only", "§1", "No signature changes, and the client stays native only.",
     [("fn", "crates/nova-cli/tests/stability.rs", "std_public_signatures_match_their_snapshots"),
      ("file", "crates/nova-cli/tests/selfhost/cases/resolve-wasm/get_on_wasm_is_e0092.nova", None)]),
    ("C.1 S0's flag on Linux", "§11", "`-Wl,--gc-sections` on Linux",
     [("fn", RUN, "programs_are_linked_without_dead_code")]),
    ("C.2 N's line S0's", "§11", "The self-hosted compiler gives `cc` the same line.",
     [("fn", SELFHOST, "n_build_answers_as_s0_does_with_clang"), ("fn", SELFHOST, "s1_builds_the_golden_suite")]),
]
# (id, text, its words, the words ADR 0068's §9 names it by)
IN_PART = [
    ("P.1 Mozilla's roots, webpki-roots 1.0.12", "§6",
     "the server's certificate checked for the URL's host against Mozilla's root certificates, from `webpki-roots` "
     "1.0.12", "\"Mozilla's root certificates, from `webpki-roots` 1.0.12\""),
    ("P.2 the CDLA text in the release archive", "§6",
     "whose text, `LICENSE-CDLA-PERMISSIVE-2.0`, is in `nova`'s release archive", "the CDLA text in the release archive"),
    ("P.3 the same framing, redirects and limits", "§6", "the same framing, redirects and limits",
     "\"the same framing, redirects and limits\" over TLS"),
    ("P.4 a chunked body without close_notify", "§6",
     "a body framed by `content-length`, or chunked, is read to its last byte and accepted",
     "a chunked body accepted without `close_notify`"),
    ("P.5 an end before a body is whole", "§6", "a connection that ends before such a body is whole is `Transport`",
     "an end before a body is whole"),
    ("P.6 cookie and host dropped from http to https", "§6",
     "the request's own `authorization`, `cookie` and `host` are not sent on that hop or any later one",
     "`cookie` and `host` dropped from `http` to `https`"),
    ("P.7 invalid dns name", "§6", "`TLS with <host>:<port> failed: invalid dns name`", "\"invalid dns name\""),
    ("P.8 an IPv6 host in brackets", "§6", "`<host>:<port>` is the connect's, an IPv6 host in brackets",
     "`<host>:<port>` with an IPv6 host in brackets"),
    ("P.9 what is not yet built", "§6", "**Not yet.**", "the list of what is not built"),
    ("P.10 Mozilla's roots, in the note", "§1",
     "certificate checked against Mozilla's root certificates, which each program carries",
     "\"Mozilla's root certificates, from `webpki-roots` 1.0.12\""),
]
BY_NONE = [
    ("N.1 443 for https", "§6", "Without a port, an `https` URL's port is 443.", "\"443 for `https`\""),
    ("N.2 the roots of the nova that built the program", "§6", "which each program carries from the `nova` that built it",
     "each program carrying the roots of the `nova` that built it"),
    ("N.3 no system store, revocation or client certificate", "§6",
     "No system store is read, no revocation is checked, and no client certificate is sent.",
     "no system store, no revocation check and no client certificate"),
    ("N.4 the socket's failure in the handshake", "§6", "| the socket fails during the handshake | `Tls` |",
     "the socket's own failure during the handshake"),
    ("N.5 a TLS failure after the handshake", "§6",
     "| a TLS failure after the handshake, on a read or a write | `Transport` | `TLS failed: ` and `rustls`'s words |",
     "a TLS failure after the handshake, `TLS failed: ` and `rustls`'s words, on a read or a write"),
    ("N.6 the words carrying the time of the check", "§6",
     "some carry the time of the check, such as an expired certificate's",
     "the pinned version's words carrying the time of the check"),
    ("N.7 -dead_strip on macOS", "§11", "`-Wl,-dead_strip` on macOS",
     "`-Wl,-dead_strip` on macOS until CI runs it there"),
    ("N.8 N's Darwin path", "§11", "passes `-Wl,-dead_strip` when that prints `Darwin`", "N's `Darwin` path"),
    ("N.9 /OPT:REF", "§11", "applies `/OPT:REF` by default", "`/OPT:REF`, general knowledge"),
]


def holder(kind, path, what):
    if not os.path.exists(path):
        return False
    if kind == "file":
        return True
    text = open(path, encoding="utf-8").read()
    if kind == "line":
        return what in text.split("\n")
    if kind == "fn":
        return re.search(r"\bfn %s\(" % re.escape(what), text) is not None
    return what in text


bad = 0
for name, text in TEXTS.items():
    if text is None:
        print(f"FAIL the text {name} is not there")
        bad += 1
if bad:
    sys.exit(f"claims: FAILED ({bad})")
for cid, where, words, holders in HELD:
    said = " ".join(words.split()) in TEXTS[where]
    missing = [f"{k} {p}" + (f" {w[:40]!r}" if w else "") for k, p, w in holders if not holder(k, p, w)]
    ok = said and not missing
    print(f"{'ok' if ok else 'FAIL'} held: {cid} ({where}, {len(holders)} holders)"
          + ("" if said else "; its words are not in the text") + (f"; missing {missing}" if missing else ""))
    bad += not ok
adr = None
if os.path.exists(ADR):
    a = open(ADR, encoding="utf-8").read()
    i = a.find("### 9. The docs")
    j = a.find("### 10.", i)
    adr = " ".join(a[i:j].split()) if i >= 0 and j > i else ""
else:
    print("note: ADR 0068 is not there yet: the claims held in part or by none are named in it at Task 5")
for kind, rows in (("in part", IN_PART), ("by none", BY_NONE)):
    for cid, where, words, named in rows:
        said = " ".join(words.split()) in TEXTS[where]
        known = adr is None or " ".join(named.split()) in adr
        ok = said and known
        print(f"{'ok' if ok else 'FAIL'} {kind}: {cid} ({where})" + ("" if said else "; its words are not in the text")
              + ("" if known else "; ADR 0068's §9 does not name it") + ("; ADR 0068 to come" if adr is None else ""))
        bad += not ok
print(f"claims: {len(HELD)} held, {len(IN_PART)} in part, {len(BY_NONE)} by none; "
      + ("ok" if not bad else f"FAILED ({bad})"))
sys.exit(1 if bad else 0)
NOVA_65B_EOF
```

  `redate.sh`, each record's own date (ruling (a), decision 55), for this
  task and Task 5 (6.5a's, its places, history and base 6.5b's):

```sh
cat > "$P/exec65b/redate.sh" <<'NOVA_65B_EOF'
#!/usr/bin/env bash
# redate.sh [--check] docs|records DATE: date a commit's own records
# DATE (YYYY-MM-DD, the commit's day in UTC), as the main session's ruling
# (a) has it: ADR 0068's Status and every dated note take the day of the
# commit that writes them. The split carries the placeholder 2026-12-..
# in each place; this script writes DATE there. 6.5a's redate.sh, for
# 6.5b's places.
#   docs:    Task 4's commit, three places: nova-spec/20-STDLIB.md's §1
#            note, "**Amended DATE (branch `...`," and its §6 amendment,
#            "**Amended DATE (branch `...`, ADR"; and
#            nova-spec/14-CODEGEN.md's §11 amendment, the same words.
#   records: Task 5's commit, seven places: ADR 0068's Status, "Accepted
#            (DATE). Branch `...`"; the plan's 6.5b note, "**Amended DATE
#            (6.5b, branch `...`,"; the notes "**Amended DATE (branch
#            `...`, ADR" in the master spec and ADRs 0059, 0060 and 0067;
#            and ADR 0062's, "**Amended DATE (branch `...`,". The
#            CHANGELOG's entries carry no day.
# Each place is found by the words around it, never by its date alone,
# and rewritten whatever date (or placeholder) it holds, so the script can
# run again; with --check nothing is written, and a place holding the
# placeholder or another day fails. Then it checks, against 1a332917
# (main, the spec commit's parent; no task before the set's changes these
# files) over the set's files alone: each place holds DATE; no line the set
# removes holds a date; and every other date in the lines it adds is
# history, each found by its own words and exactly as written, whatever
# DATE is: in 20-STDLIB.md the amendment of 2026-12-10, five times; in ADR
# 0068 the user's decisions of 2026-12-07, 2026-12-08, 2026-12-11 and
# 2026-12-12, the spec's approval of 2026-12-11, the research's day, the
# prototype's runs of 2026-12-11 and 2026-12-12 (twice), the certificates'
# first and last days, the expired leaf's two, 20-STDLIB.md's amendment of
# 2026-12-10 and 14-CODEGEN.md's of 2026-11-20; in the plan's note the
# prototype's runs. A row's pattern may hold more than one date, each a
# group, checked in order. On 2026-12-11 or 2026-12-12 the history's day
# could be a record's own: only the words tell them apart. Dates in file
# names (DATE-phase-...) are names, not dates. A removed line that holds
# a date is named by its file and the date, never by its text. Run from
# the repository's root, after the set's block is applied, before or
# after its commit.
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
BASE = "1a332917"
DATE = r"\d{4}-\d{2}-\d{2}"
OWN = r"\d{4}-\d{2}-\d{2}|2026-12-\.\."
B = re.escape("`claude/loving-archimedes-frtf5q-65b`")
ADR, PLAN, MS = "docs/adr/0068-https-for-the-http-client.md", "docs/phase-6-plan.md", "nova-spec/00-MASTER-SPEC.md"
STDLIB, CODEGEN = "nova-spec/20-STDLIB.md", "nova-spec/14-CODEGEN.md"
A59, A60 = "docs/adr/0059-the-self-hosted-driver-build-and-check.md", "docs/adr/0060-the-bootstrap-gate-and-its-tolerances.md"
A62, A67 = "docs/adr/0062-phase-6-scope.md", "docs/adr/0067-the-http-client-and-handlers-that-await.md"
NOTE = r"(?m)^([ \t]*\*\*Amended )(%s)( \(branch %s, ADR)$" % (OWN, B)
NOTE_COMMA = r"(?m)^([ \t]*\*\*Amended )(%s)( \(branch %s,)$" % (OWN, B)
SETS = {
    "docs": ([STDLIB, CODEGEN], [
        ("20-STDLIB.md's §1 note", STDLIB, NOTE_COMMA, 1),
        ("20-STDLIB.md's §6 amendment", STDLIB, NOTE, 1),
        ("14-CODEGEN.md's §11 amendment", CODEGEN, NOTE, 1),
    ]),
    "records": ([ADR, "CHANGELOG.md", PLAN, MS, A59, A60, A62, A67], [
        ("ADR 0068's Status", ADR, r"(?m)^(Accepted \()(%s)(\)\. Branch %s)$" % (OWN, B), 1),
        ("the plan's 6.5b note", PLAN, r"(?m)^(\*\*Amended )(%s)( \(6\.5b, branch %s,)$" % (OWN, B), 1),
        (f"the note in {MS}", MS, NOTE, 1),
        (f"the note in {A59}", A59, NOTE, 1),
        (f"the note in {A60}", A60, NOTE, 1),
        (f"the note in {A62}", A62, NOTE_COMMA, 1),
        (f"the note in {A67}", A67, NOTE, 1),
    ]),
}
# History, each by its words: (file, pattern whose groups are its dates, the dates in order, how many).
G = "(%s)" % DATE
HISTORY = [
    (STDLIB, r"stays native only\. The %s\nnote's" % G, ("2026-12-10",), 1),
    (STDLIB, r"no code block of its own: the %s amendment's stands" % G, ("2026-12-10",), 1),
    (STDLIB, r"ADR 0068\)\. The %s amendment's \"An `https` URL" % G, ("2026-12-10",), 1),
    (STDLIB, r"over TLS by the %s amendment's rules" % G, ("2026-12-10",), 1),
    (STDLIB, r"\*\*Not yet\.\*\* The %s amendment's list stands" % G, ("2026-12-10",), 1),
    (ADR, r"which the user approved on %s with H28 to H30" % G, ("2026-12-11",), 1),
    (ADR, r"Linux machine on %s and %s and labelled" % (G, G), ("2026-12-11", "2026-12-12"), 1),
    (ADR, r"\*\*Of %s\*\* \(6\.5's brainstorm\)" % G, ("2026-12-07",), 1),
    (ADR, r"\*\*Of %s:\*\* \*\*H15\*\*" % G, ("2026-12-08",), 1),
    (ADR, r"\*\*Of %s,\*\* 6\.5b's brainstorm" % G, ("2026-12-11",), 1),
    (ADR, r"\*\*On the spec's draft, %s:\*\*" % G, ("2026-12-11",), 1),
    (ADR, r"\*\*Of %s,\*\* on part 4a's figures" % G, ("2026-12-12",), 1),
    (ADR, r"So the research of %s measured" % G, ("2026-12-11",), 1),
    (ADR, r"36,500 days from %s, so\nuntil %s:" % (G, G), ("2026-12-12", "2126-11-18"), 1),
    (ADR, r"valid from %s to %s\. The CAs'" % (G, G), ("2020-01-01", "2021-01-01"), 1),
    (ADR, r"%s's, before the section's code block" % G, ("2026-12-10",), 1),
    (ADR, r"%s's: S0's and N's flag" % G, ("2026-11-20",), 1),
    (ADR, r"no IPv6\), on %s and %s\. Parts 4a" % (G, G), ("2026-12-11", "2026-12-12"), 1),
    (PLAN, r"in the prototype on Linux on %s and %s\. This plan's" % (G, G), ("2026-12-11", "2026-12-12"), 1),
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
    if path not in FILES:
        continue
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
NOVA_65B_EOF
```

  Then, each a command of its own: `python3 -I -m py_compile
  "$P/exec65b/claims68.py"; echo "exit $?"` and `bash -n
  "$P/exec65b/redate.sh"; echo "exit $?"`. Expected: `exit 0` twice.
- [ ] **Step 2: The check, before the block.** `python3 -I
  "$P/exec65b/claims68.py"; echo "exit $?"`. Expected: `claims: FAILED:
  the amendment's dated line is not there` and `exit 1`.
- [ ] **Step 3: The docs.** `patch_block t4-docs` (the block below), then
  `git status --short`. Expected: nothing; ` M nova-spec/14-CODEGEN.md`
  and ` M nova-spec/20-STDLIB.md`.

<!-- patch t4-docs -->
````diff
diff --git a/nova-spec/14-CODEGEN.md b/nova-spec/14-CODEGEN.md
index 1540bbbf..e4901051 100644
--- a/nova-spec/14-CODEGEN.md
+++ b/nova-spec/14-CODEGEN.md
@@ -436,6 +436,23 @@ messages; on macOS that line has not yet run (the tests that link run
 on Linux only). On Windows its `build` refuses with `Error: selfhost
 build links on Linux and macOS only`; it does not look for `link.exe`.
 
+**Amended 2026-12-.. (branch `claude/loving-archimedes-frtf5q-65b`, ADR
+0068):** every native program is linked without the code it never
+reaches. S0's `link_cc` gives `cc` one more argument, after `-lm`:
+`-Wl,-dead_strip` on macOS and `-Wl,--gc-sections` on Linux, the one
+other Unix it links for, so that the linker leaves out every section
+nothing reachable from the program's entry refers to, and a program
+carries the parts of the runtime it calls rather than the whole archive.
+The self-hosted compiler gives `cc` the same line. It has no `cfg`, so it
+runs `uname -s` once a build, and passes `-Wl,-dead_strip` when that
+prints `Darwin` and `-Wl,--gc-sections` otherwise, a `uname` that fails
+or cannot run included. On Windows S0 still runs `link.exe` with no
+`/DEBUG`, under which `link.exe` applies `/OPT:REF` by default and
+leaves out the functions nothing refers to; the self-hosted compiler
+still refuses to build there. The self-hosted compiler's `Darwin` path
+has no test: the tests that compare the two compilers' `cc` lines and
+binaries run on Linux only. ADR 0068 gives the sizes.
+
 ---
 
 ## 12. Tests
diff --git a/nova-spec/20-STDLIB.md b/nova-spec/20-STDLIB.md
index b19a3d31..1040fb1a 100644
--- a/nova-spec/20-STDLIB.md
+++ b/nova-spec/20-STDLIB.md
@@ -117,6 +117,15 @@ refused, and HTTPS waits for 6.5b. The index's line for `std/http`,
 "HTTP client + server", stays as written. A handler now awaits, `fn(Request)
 -> Future<Response>`. §6 has the details.
 
+**Amended 2026-12-.. (branch `claude/loving-archimedes-frtf5q-65b`,
+ADR 0068): `std/http`'s client speaks HTTPS.** An `https` URL is sent
+over TLS 1.3 or 1.2, by `rustls` in the runtime, the server's
+certificate checked against Mozilla's root certificates, which each
+program carries; a redirect from `https` to `http` is refused. No
+signature changes, and the client stays native only. The 2026-12-10
+note's "an `https` URL is refused" stays as written, true until this
+one. §6 has the details.
+
 ---
 
 ## 2. `std/core` — Foundational Types
@@ -914,6 +923,76 @@ pub type HttpErrorKind =
   server; a public `Url` type, a typed JSON decoder, a `ready` helper, and
   UDP.
 
+**Amended 2026-12-.. (branch `claude/loving-archimedes-frtf5q-65b`, ADR
+0068): HTTPS for the client.** `get`, `post` and `ClientRequest`'s `send`
+send an `https` URL over TLS. No signature changes, so this amendment has
+no code block of its own: the 2026-12-10 amendment's stands for the API.
+The TLS is `rustls`'s, on `ring`, in the runtime, behind one runtime
+function, `net_tls_handshake`, which only std calls, and the client stays
+native only
+(`docs/superpowers/specs/2026-12-11-phase-6-5b-https-for-the-http-client-design.md`;
+ADR 0068). The 2026-12-10 amendment's "An `https` URL is refused with
+`Tls`", its `Tls` row, "an `https` one is `Tls`" among its redirects and
+its "**Not yet.** HTTPS waits for 6.5b" stay as they were written, true
+until this one.
+
+- **HTTPS.** After the connect, the client runs a TLS handshake within
+  what is left of the request's one deadline, then writes the request and
+  reads the response over TLS by the 2026-12-10 amendment's rules: the
+  same framing, redirects and limits. TLS 1.3 and 1.2; ALPN `http/1.1`;
+  the host sent as SNI when it is a name, and none sent for an address;
+  the server's certificate checked for the URL's host against Mozilla's
+  root certificates, from `webpki-roots` 1.0.12, which each program
+  carries from the `nova` that built it, so they are as new as that
+  `nova`. No system store is read, no revocation is checked, and no
+  client certificate is sent. A later handshake in the same run may
+  resume an earlier one's session, kept in memory. Closing the
+  connection makes one attempt to send TLS `close_notify` and never
+  waits. Without a port, an `https` URL's port is 443. The roots are data
+  under CDLA-Permissive-2.0, whose text, `LICENSE-CDLA-PERMISSIVE-2.0`,
+  is in `nova`'s release archive.
+- **The end of a body.** A TLS connection that ends without the server's
+  `close_notify` may have been cut short. So a body read to the
+  connection's close is `Transport`, `the connection closed without TLS
+  close_notify`, unless `close_notify` came first; a body framed by
+  `content-length`, or chunked, is read to its last byte and accepted,
+  whether or not `close_notify` follows; and a connection that ends
+  before such a body is whole is `Transport`, with those words when no
+  `close_notify` came, and with `connection closed mid-head` or
+  `connection closed mid-body` when it did.
+- **Redirects.** From `http` to `https` is followed, as to another
+  origin: the request's own `authorization`, `cookie` and `host` are not
+  sent on that hop or any later one. From `https` to `https` is followed.
+  From `https` to `http` is refused with `Tls`, `a redirect from https to
+  http is refused`, before anything is connected.
+- **Errors.** No kind is new. `Tls` is a failed TLS handshake or a
+  refused redirect from `https` to `http`; `Transport` gains two
+  messages:
+
+  | Failure | Kind | Message |
+  |---|---|---|
+  | the server's certificate refused, or another TLS failure in the handshake | `Tls` | `TLS with <host>:<port> failed: ` and `rustls`'s words, such as `invalid peer certificate: UnknownIssuer` |
+  | the connection ends during the handshake | `Tls` | `TLS with <host>:<port> failed: the connection closed during the TLS handshake` |
+  | the socket fails during the handshake | `Tls` | `TLS with <host>:<port> failed: ` and the system's message |
+  | a host `rustls` does not take as a name | `Tls` | `TLS with <host>:<port> failed: invalid dns name` |
+  | a redirect from `https` to `http` | `Tls` | `a redirect from https to http is refused` |
+  | the deadline, in the handshake as anywhere | `Timeout` | `the request took longer than <ms> ms` |
+  | a TLS failure after the handshake, on a read or a write | `Transport` | `TLS failed: ` and `rustls`'s words |
+  | the end without `close_notify` where it could cut a body short | `Transport` | `the connection closed without TLS close_notify` |
+
+  `<host>:<port>` is the connect's, an IPv6 host in brackets, so no
+  message holds more of the URL than its host and port. `rustls`'s words
+  are those of the version the runtime pins, 0.23.45, and some carry the
+  time of the check, such as an expired certificate's.
+- **Not yet.** The 2026-12-10 amendment's list stands, HTTPS aside; and,
+  for TLS: client certificates, roots a program chooses, the system's
+  store or verifier, revocation, certificate pinning, and any way to skip
+  verification; ALPN `h2`, and TLS versions or suites a program sets; a
+  TLS server, `Server` over HTTPS, TLS streams in `std/net`, and TLS on
+  WASM, where `std/dom`'s `fetch` serves; `HTTPS_PROXY` and `CONNECT`;
+  early data (0-RTT), Encrypted Client Hello, a key log and post-quantum
+  key exchange; and FIPS.
+
 ```nova
 module std.http
 
````

- [ ] **Step 4: The day** (ruling (a), decision 55). `bash
  "$P/exec65b/redate.sh" docs "$(date -u +%F)"`. Expected, `DAY` the
  commit's UTC day:

  ```
  redate: 20-STDLIB.md's §1 note (nova-spec/20-STDLIB.md): DAY
  redate: 20-STDLIB.md's §6 amendment (nova-spec/20-STDLIB.md): DAY
  redate: 14-CODEGEN.md's §11 amendment (nova-spec/14-CODEGEN.md): DAY
  redate: history in nova-spec/20-STDLIB.md, /stays native only\. The (DATE)\nnote's/: 2026-12-10
  redate: history in nova-spec/20-STDLIB.md, /no code block of its own: the (DATE) amendment's stands/: 2026-12-10
  redate: history in nova-spec/20-STDLIB.md, /ADR 0068\)\. The (DATE) amendment's \"An `https` URL/: 2026-12-10
  redate: history in nova-spec/20-STDLIB.md, /over TLS by the (DATE) amendment's rules/: 2026-12-10
  redate: history in nova-spec/20-STDLIB.md, /\*\*Not yet\.\*\* The (DATE) amendment's list stands/: 2026-12-10
  redate: ok
  ```

  The block carries the placeholder `2026-12-..` in each of the three
  places (decision 55); the command writes the execution's own day.
- [ ] **Step 5: The checks.** Each a command of its own:

  ```sh
  python3 -I "$P/exec65b/claims68.py"; echo "exit $?"
  bash "$P/exec65b/redate.sh" --check docs 2026-01-01 | tail -n 1; bash "$P/exec65b/redate.sh" --check docs "$(date -u +%F)" | tail -n 1
  git status --short
  ```

  Expected: 26 `ok held:` lines (A.1 to A.21, B.1 to B.3, C.1 and C.2),
  `note: ADR 0068 is not there yet: ...`, ten `ok in part:` and nine `ok
  by none:` lines, each ending `; ADR 0068 to come`, `claims: 26 held, 10
  in part, 9 by none; ok` and `exit 0`; `redate: FAILED` (a wrong day)
  then `redate: ok`; the two ` M` lines. **If the day turned since Step
  4,** the second `--check` prints `redate: FAILED` too, the three places
  holding the day before: Step 4 runs again, as written, then this step,
  before Step 6. The rehearsal ran these on a
  copy of the split (decision 56), with every day 2026-12-12 and then
  2026-12-13, and the replay on 2026-12-13, line for line as here: Step
  2's `FAILED` and `exit 1`, Step 4's nine lines with `DAY` 2026-12-13,
  this step's lines, and Step 6's `redate: ok` and `2 files changed, 3
  insertions(+), 3 deletions(-)`; the mixed-day rehearsal turned the day
  after Step 4 and before the commit, and these steps' own commands set
  each right.
- [ ] **Step 6: Commit.** The message:

```sh
cat > "$P/exec65b/msg-65b-t4.txt" <<'EOF'
docs: HTTPS in 20-STDLIB.md, and the link in 14-CODEGEN.md

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  Then `git add -A`; `git status --short` lists 2 `M`; `git commit -F
  "$P/exec65b/msg-65b-t4.txt"`; then `bash "$P/exec65b/redate.sh" --check
  docs "$(TZ=UTC git log -1 --date=format-local:%Y-%m-%d --format=%ad)" |
  tail -n 1` prints `redate: ok`. `git diff
  --stat 8c208bf5 HEAD -- . ':(exclude)docs/superpowers' | tail -n 1`
  prints `2 files changed, 3 insertions(+), 3 deletions(-)`: the three
  dated lines alone, the day where the split holds the placeholder.
  **If the day turned between Step 4 and the commit** (the check prints
  `redate: FAILED`), the three places take the commit's own day, which
  the amend keeps, and the commit is amended, before Task 5, each a
  command of its own:

  ```sh
  bash "$P/exec65b/redate.sh" docs "$(TZ=UTC git log -1 --date=format-local:%Y-%m-%d --format=%ad)" | tail -n 1
  git add -A; git status --short
  git commit --amend -F "$P/exec65b/msg-65b-t4.txt"
  git status --short
  bash "$P/exec65b/redate.sh" --check docs "$(TZ=UTC git log -1 --date=format-local:%Y-%m-%d --format=%ad)" | tail -n 1
  git diff --stat 8c208bf5 HEAD -- . ':(exclude)docs/superpowers' | tail -n 1
  ```

  Expected: `redate: ok`; the two `M`; the amended commit, its `Date:`
  the first commit's; nothing (a file the amend left out would be
  listed); `redate: ok`; and `2 files changed, 3 insertions(+), 3
  deletions(-)`.

### Task 5: The records: ADR 0068, HTTPS for the HTTP client, and the notes for 6.5b

**Files:** create `docs/adr/0068-https-for-the-http-client.md`; modify
`CHANGELOG.md` (`[Unreleased]`: `### Added`'s HTTPS for the client,
`### Changed`'s link, `Tls` and the roots `nova` trusts, each "(6.5b, ADR
0068)"), `docs/phase-6-plan.md` (the 6.5b note after 6.5a's),
`nova-spec/00-MASTER-SPEC.md` and ADRs 0059, 0060, 0062 and 0067 (their
dated notes); as spec §8 lists the records. They hold ruling (i)'s size
(decision 72). The records come before the review (spec §7), so the
review reads them too.

- [ ] **Step 1: The message and the records' scripts.**

```sh
cat > "$P/exec65b/msg-65b-t5.txt" <<'EOF'
docs: ADR 0068, HTTPS for the HTTP client, and the notes for 6.5b

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  `cites68.py`, every `path:line` the records add, each with the words its
  lines must hold (6.5a's `cites67.py`, its rows the records' 72
  citations, read from the split's `c69161e0` and checked against its
  tree when this plan was written):

```sh
cat > "$P/exec65b/cites68.py" <<'NOVA_65B_EOF'
#!/usr/bin/env python3
"""cites68.py: the citation check of 6.5b's records (Task 5), run from the
repository's root (6.5a's cites67.py, for every record Task 5 writes).

Usage: python3 -I cites68.py

Every backticked `path:line` (or `:line`, `:a-b`, `name.rs:line`) in the
lines the records add against BASE (1a332917, main, the spec commit's
parent; the whole file for one BASE lacks, ADR 0068), in order, record by
record, is a row of ROWS: (the record, the citation's text, the file it
names, words that must occur in the cited lines). A bare `:line` names the
file the record named last, and a bare `net.rs` or `tls.rs` the runtime's;
each row says which file, read in the working tree (Task 5's, with the
records; or `main`'s at Task 7). Each row's file must exist, its lines
must exist, the first and last cited lines must not be blank, and every
word must occur within the cited lines. A citation in a record not in
ROWS, or out of order, fails; the backticked texts NOT_CITES lists are
not citations (an address, a port, a golden's line) and are passed over.
Prints each row and a last line `cites: ok N` or `cites: FAILED`.
"""
import os
import re
import subprocess
import sys

BASE = "1a332917"
ADR = "docs/adr/0068-https-for-the-http-client.md"
PLAN = "docs/phase-6-plan.md"
RECORDS = [ADR, "CHANGELOG.md", PLAN, "nova-spec/00-MASTER-SPEC.md",
           "docs/adr/0059-the-self-hosted-driver-build-and-check.md",
           "docs/adr/0060-the-bootstrap-gate-and-its-tolerances.md", "docs/adr/0062-phase-6-scope.md",
           "docs/adr/0067-the-http-client-and-handlers-that-await.md"]
NOT_CITES = {"`::1`", "`IP:::1`", "`:443`", "`Connect cannot connect to 127.0.0.1:1`"}
NET, TLS = "crates/nova-runtime/src/net.rs", "crates/nova-runtime/src/tls.rs"
HTTP, LINK, DRIVER = "std/http/lib.nova", "crates/nova-driver/src/link.rs", "selfhost/src/driver.nova"
RES, CHECK, MIR = "crates/nova-resolver/src/lib.rs", "crates/nova-typeck/src/check.rs", "crates/nova-mir/src/lib.rs"
RTLIB, BI, RUN = "crates/nova-runtime/src/lib.rs", "selfhost/src/builtins.nova", "crates/nova-cli/tests/run_tests.rs"
RISK3 = ["3. **The client's TLS.** HTTPS puts `rustls` in the runtime, over the",
         "last (6.5b); if the user declines the crates, HTTP only in 1.0."]
ROWS = [
    (ADR, "`docs/phase-6-plan.md:645-646`", PLAN,
     ["and size limits; HTTPS through `rustls` on `ring` with",
      "`webpki-roots`, on the user's word, over the runtime's poller;"]),
    (ADR, "`crates/nova-index/Cargo.toml:33-37`", "crates/nova-index/Cargo.toml",
     ["# HTTP for the index and downloads (spec §9).",
      'ureq = { version = "=3.2.1", default-features = false, features = ["rustls"] }']),
    (ADR, "`docs/phase-6-plan.md:934-937`", PLAN, RISK3),
    (ADR, "`:649-650`", PLAN,
     ["- **Deliverables:** the code; tests against servers the tests start,",
      "plain and with a checked-in test certificate;"]),
    (ADR, "`crates/nova-runtime/src/net.rs:192-196`", NET, ["enum Sock {", "Tls(Box<dyn crate::tls::TlsSession>),"]),
    (ADR, "`net.rs:302`", NET, ["pub(crate) fn start_tls<E>("]),
    (ADR, "`tls.rs:277`", TLS, ["fn read_steps(tls: &mut TlsSock, buf: &mut Vec<u8>) -> ReadStep {"]),
    (ADR, "`net.rs:1327`", NET, ["WouldBlock(RawSocket, Interest),"]),
    (ADR, "`tls.rs:312`", TLS, ["fn write_steps(tls: &mut TlsSock, bytes: &[u8], queued: &mut i64) -> WriteStep {"]),
    (ADR, "`net.rs:1522-1526`", NET,
     ["const WRITE_SLOT_QUEUED: usize = STATE_SLOT_TEMPS + 2;", "const WRITE_STATE_SIZE: usize = STATE_MIN_SIZE + 24;"]),
    (ADR, "`net.rs:375`", NET, ["fn take_socket(fd: i64) -> Option<Sock> {"]),
    (ADR, "`tls.rs:186-191`", TLS, ["fn close(mut self: Box<Self>) {", "self.conn.send_close_notify();"]),
    (ADR, "`crates/nova-runtime/src/task.rs:713-729`", "crates/nova-runtime/src/task.rs",
     ["/// `net.rs` calls this from six production sites, in five poll functions:",
      "`tls.rs` adds a seventh site, in its"]),
    (ADR, "`tls.rs:715`", TLS, ['pub unsafe extern "C-unwind" fn nova_rt_net_tls_handshake_future(']),
    (ADR, "`tls.rs:670`", TLS, ["fn handshake_steps(tls: &mut TlsSock) -> HandshakeStep {"]),
    (ADR, "`tls.rs:621`", TLS, ["stage_io_park(socket, interest, at);"]),
    (ADR, "`tls.rs:341-345`", TLS,
     ["static BUNDLED: OnceCell<Result<Arc<ClientConfig>, String>> = const { OnceCell::new() };",
      "static LOOPBACK: OnceCell<Result<Arc<ClientConfig>, String>> = const { OnceCell::new() };"]),
    (ADR, "`tls.rs:470-478`", TLS,
     ["fn config_with(roots: RootCertStore) -> Result<Arc<ClientConfig>, String> {",
      "ClientConfig::builder_with_provider(provider)", ".with_protocol_versions(rustls::ALL_VERSIONS)",
      'config.alpn_protocols = vec![b"http/1.1".to_vec()];']),
    (ADR, "`tls.rs:427`", TLS, ["roots: webpki_roots::TLS_SERVER_ROOTS.to_vec(),"]),
    (ADR, "`tls.rs:385-391`", TLS,
     ["fn config_for(peer: IpAddr) -> Result<Arc<ClientConfig>, String> {", "if peer.is_loopback() {",
      "bundled_config()"]),
    (ADR, "`tls.rs:433`", TLS, ["fn with_test_roots(path: &Path) -> Result<RootCertStore, String> {"]),
    (ADR, "`docs/stability.md:77-78`", "docs/stability.md",
     ["- **Other `NOVA_` environment variables,** which serve Nova's own tests",
      "and tools; and anything else this page does not name."]),
    (ADR, "`.gitattributes:6`", ".gitattributes", ["*.pem text eol=lf"]),
    (ADR, "`std/http/lib.nova:2826-2844`", HTTP,
     ['if u.scheme == "https" {', "let shook = net_tls_handshake(conn.fd, u.host, left).await",
      "if shook == 6 { return Err(too_late(r.deadline_ms)) }",
      'return Err(HttpError { kind: Tls, message: "TLS with ${addr} failed: ${why}" })']),
    (ADR, "`:2808`", HTTP, ['let addr = "${bracketed(u.host)}:${u.port}"']),
    (ADR, "`:2880`", HTTP, ['let default_port = if u.scheme == "https" { 443 } else { 80 }']),
    (ADR, "`:3343`", HTTP, ['let mut port = if scheme == "https" { 443 } else { 80 }']),
    (ADR, "`:3437-3439`", HTTP,
     ['if from.scheme == "https" && u.scheme == "http" {',
      'return Err(HttpError { kind: Tls, message: "a redirect from https to http is refused" })']),
    (ADR, "`crates/nova-driver/src/link.rs:206-221`", LINK,
     ["fn link_cc(object: &Path, runtime: &Path, output: &Path) -> Result<()> {", '"-Wl,-dead_strip"',
      '"-Wl,--gc-sections"', ".arg(dead_code);"]),
    (ADR, "`link.rs:166-168`", LINK,
     ["/// Windows: `link.exe`. Without `/DEBUG`, which this does not give, it", "/// applies `/OPT:REF` by default"]),
    (ADR, "`selfhost/src/driver.nova:533-546`", DRIVER,
     ["async fn compile_and_link(ll: String, obj: String, out: String) -> Result<(), [String]> {",
      "let dead_code = dead_code_flag()", '["-o", out, obj, runtime, "-lpthread", "-ldl", "-lm", dead_code],']),
    (ADR, "`:553-559`", DRIVER,
     ["fn dead_code_flag() -> String {", 'let system = match run("uname", ["-s"]) {',
      'if system == "Darwin" { "-Wl,-dead_strip" } else { "-Wl,--gc-sections" }']),
    (ADR, "`crates/nova-cli/tests/run_tests.rs:2028`", RUN, ["fn programs_are_linked_without_dead_code() {"]),
    (ADR, "`.github/scripts/gate.sh:81-89`", ".github/scripts/gate.sh",
     ["# Its size, for each system's log to keep (6.5b, spec", "program=./target/debug/demo",
      'echo "gate: the program nova build wrote is $(wc -c < "$program"']),
    (ADR, "`crates/nova-resolver/src/lib.rs:740-759`", RES,
     ["/// `net_tls_handshake(fd: Int, host: String, ms: Int) -> Future<Int>`", "NetTlsHandshake,"]),
    (ADR, "`:1211`", RES, ['Builtin::NetTlsHandshake => "net_tls_handshake",']),
    (ADR, "`:1297`", RES, ["pub const STD_ONLY: [Builtin; 103] = ["]),
    (ADR, "`:1403`", RES, ["Builtin::NetTlsHandshake,"]),
    (ADR, "`:5118`", RES, ["fn the_net_builtins_are_std_only() {"]),
    (ADR, "`crates/nova-typeck/src/check.rs:4706`", CHECK, ["| Builtin::NetTlsHandshake"]),
    (ADR, "`:9273`", CHECK, ["Builtin::NetTlsHandshake => ("]),
    (ADR, "`:17638`", CHECK, ["Builtin::NetTlsHandshake => ("]),
    (ADR, "`crates/nova-mir/src/lib.rs:487`", MIR, ["NetTlsHandshake,"]),
    (ADR, "`:691`", MIR, ['RtFunc::NetTlsHandshake => "nova_rt_net_tls_handshake_future",']),
    (ADR, "`:897`", MIR, ["RtFunc::NetTlsHandshake => (vec![MirTy::I64, MirTy::Ptr, MirTy::I64], MirTy::Ptr),"]),
    (ADR, "`:1103`", MIR, ["| RtFunc::NetTlsHandshake"]),
    (ADR, "`crates/nova-mir/src/lower.rs:774`", "crates/nova-mir/src/lower.rs",
     ["Builtin::NetTlsHandshake => Lowering::Runtime(RtFunc::NetTlsHandshake),"]),
    (ADR, "`crates/nova-runtime/src/lib.rs:1217`", RTLIB, ['"nova_rt_net_tls_handshake_future",']),
    (ADR, "`lib.rs:121`", RTLIB, ["mod tls;"]),
    (ADR, "`selfhost/src/builtins.nova:89`", BI, ['"NetTlsHandshake",']),
    (ADR, "`:214`", BI, ['"net_tls_handshake",']),
    (ADR, "`:378`", BI, ['"NetTlsHandshake",']),
    (ADR, "`selfhost/src/typeck_call.nova:766`", "selfhost/src/typeck_call.nova",
     ['"NetTlsHandshake" => (Vec::from_array([TyInt, TyString, TyInt]), TyFuture(TyInt))']),
    (ADR, "`selfhost/src/lower_call.nova:107`", "selfhost/src/lower_call.nova", ['"NetTlsHandshake",']),
    (ADR, "`selfhost/src/mir.nova:149`", "selfhost/src/mir.nova", ['"NetTlsHandshake",']),
    (ADR, "`:272`", "selfhost/src/mir.nova", ['("nova_rt_net_tls_handshake_future", "(I64, Ptr, I64) -> Ptr"),']),
    (ADR, "`selfhost/src/mir_tests.nova:63`", "selfhost/src/mir_tests.nova",
     ["assert(RT_FUNC_VARIANTS.len() == 114,"]),
    (ADR, "`crates/nova-cli/tests/selfhost.rs:6199`", "crates/nova-cli/tests/selfhost.rs",
     ["const LL_UNREACHABLE: [(&str, &str); 7] = ["]),
    (ADR, "`crates/nova-cli/tests/golden/shared.rs:29-36`", "crates/nova-cli/tests/golden/shared.rs",
     ['"http_client_https",', '"http_client_https_failures",', '"its test serves the TLS ports it connects to",']),
    (ADR, "`:46-58`", "crates/nova-runtime/Cargo.toml",
     ["# `tls.rs`'s TLS client for `std/http`'s HTTPS (spec",
      'rustls = { version = "=0.23.45", default-features = false, features = ["ring", "std", "tls12"] }',
      'webpki-roots = "=1.0.12"']),
    (ADR, "`:86-93`", "crates/nova-cli/Cargo.toml",
     ["# The TLS servers the HTTPS goldens' tests start on 127.0.0.1 (spec",
      'rustls = { version = "=0.23.45", default-features = false, features = ["ring", "std", "tls12"] }']),
    (ADR, "`Cargo.toml:153-172`", "Cargo.toml",
     ["# rustls, rustls-webpki and webpki-roots without debug info in dev builds", "[profile.dev.package.rustls]",
      "[profile.dev.package.rustls-webpki]", "[profile.dev.package.webpki-roots]"]),
    (ADR, "`.github/workflows/release.yml:104-108`", ".github/workflows/release.yml",
     ["# LICENSE-CDLA-PERMISSIVE-2.0: nova, and every program it builds",
      'cp README.md LICENSE-MIT LICENSE-APACHE LICENSE-CDLA-PERMISSIVE-2.0 "dist/$name/"']),
    (ADR, "`crates/nova-cli/tests/install_scripts.rs:147-166`", "crates/nova-cli/tests/install_scripts.rs",
     ["/// Pack release `version`'s archive for `target` in `dir` as release.yml", '"LICENSE-CDLA-PERMISSIVE-2.0",',
      'std::fs::copy(repo().join(file), inner.join(file)).expect("copy a release file");']),
    (ADR, "`docs/phase-6-plan.md:372`", PLAN,
     ["| 6.5 | `rustls` 0.23.45 and `webpki-roots` 1.0.9 for `nova-runtime`"]),
    (ADR, "`net.rs:277`", NET, ["pub(crate) fn with_tls<R>("]),
    (ADR, "`tls.rs:145-163`", TLS,
     ["pub(crate) trait TlsSession {", "fn handshake_step(&mut self) -> Result<HandshakeStep, Panicked>;",
      "fn conn_for_test(&mut self) -> &mut ClientConnection;"]),
    (ADR, "`crates/nova-cli/tests/run_tests.rs:10425-10430`", RUN,
     ["const TLS_SERVERS: [(&str, &str, &str, bool); 4] = [", '("trusted", "server.pem", "server-key.pem", false),',
      '("wrong-name", "wrong-name.pem", "wrong-name-key.pem", false),']),
    (ADR, "`:10713`", RUN, ["fn https_golden(name: &str, gc_stress: bool) -> Vec<String> {"]),
    (ADR, "`docs/stability.md:177-178`", "docs/stability.md",
     ["std and the runtime are compiled into each program, so a fix to either",
      "reaches a program when it is rebuilt with the fixed `nova`."]),
    # The plan's 6.5b note cites the plan's own lines.
    (PLAN, "`:372`", PLAN, ["| 6.5 | `rustls` 0.23.45 and `webpki-roots` 1.0.9 for `nova-runtime`"]),
    (PLAN, "`:934-937`", PLAN, RISK3),
]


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
    for rec in RECORDS:
        found = [c for c in re.findall(r"`[^`\n]*:\d+(?:-\d+)?`", added(rec)) if c not in NOT_CITES]
        want = [r[1] for r in ROWS if r[0] == rec]
        if found != want:
            extra = [c for c in found if c not in want]
            print(f"FAIL {rec}: its citations are not ROWS', in order; found {found}; not in ROWS: {extra}")
            bad += 1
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
    print(f"cites: ok {n}" if not bad else f"cites: FAILED ({bad})")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
NOVA_65B_EOF
```

  `recchk68.py`, the hashes and the privacy of the lines the records add,
  that no date placeholder or pending figure is left, and that exactly
  the eight records differ (6.5a's `recchk67.py`, for 6.5b's records; a
  pull request's reference, `<owner>/nova#<number>`, allowed, as the
  records' rule allows pull request numbers, and the `webpki-roots`
  crate's checksum, which ADR 0068 quotes from the lock):

```sh
cat > "$P/exec65b/recchk68.py" <<'NOVA_65B_EOF'
#!/usr/bin/env python3
"""recchk68.py [FILE]...: Task 5's hash and privacy checks (6.5a's
recchk67.py, for 6.5b's eight records), run from the repository's root,
before the records commit. It reads the lines Task 5 adds against BASE,
HEAD (Task 4's commit) unless BASE68 names another (every line of an
untracked file too), and every line of each FILE given (the commit's
message, its two trailer lines skipped).

hash: every word of 7 to 40 hex digits is a commit on `main` at the
  branch's base (an ancestor of 1a332917) named by 8 characters, or a word
  CLASSIFIED says is not a commit.
privacy: no local or scratch path, no branch but the records' own, no
  email, no model identifier or session link, no token, and no person's
  name built from git (never written here) or the owner's login, but in a
  pull request's reference, `<owner>/nova#<number>`, which the records'
  rule allows.
checksum: a word of 64 hex digits is a token unless CHECKSUMS names it
  and Cargo.lock holds it (the crate's SHA-256 the records quote).
pending: no "(pending)", "pending)" or "filled at execution", no
  `<CI_RUN>` (the main session's ruling (b): no pending CI section; the
  records name no CI run of their own pull request), and no date
  placeholder `2026-12-..` (ruling (a): redate.sh writes the day first).
files: exactly the eight record files differ from BASE: each of the
  eight is changed or untracked, and no other file is.
Prints what it found and `recchk: ok` or `recchk: FAILED`. A failing
line is named by its file, its line number and the rule, never by its
text.
"""
import os
import re
import subprocess
import sys

BASE = os.environ.get("BASE68", "HEAD")
MAIN = "1a332917"
BRANCH = "claude/loving-archimedes-frtf5q-65b"
FILES = {"docs/adr/0068-https-for-the-http-client.md", "CHANGELOG.md", "docs/phase-6-plan.md",
         "nova-spec/00-MASTER-SPEC.md", "docs/adr/0059-the-self-hosted-driver-build-and-check.md",
         "docs/adr/0060-the-bootstrap-gate-and-its-tolerances.md", "docs/adr/0062-phase-6-scope.md",
         "docs/adr/0067-the-http-client-and-handlers-that-await.md"}
TRAILERS = {"Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>",
            "Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN"}
CLASSIFIED = {}
CHECKSUMS = {"7265c9301c16a8711c992c2d8da90ee77ef54b1ed51482d6dfeb00dc756b1297":
             "webpki-roots 1.0.12's SHA-256, as Cargo.lock holds it"}
PLACEHOLDERS = r"<CI_RUN>|\(pending\)|pending\)|filled at execution|2026-12-\.\."
PULL = r"\b[\w.-]+/nova#\d+"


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
            print(f"hash {w}: {CLASSIFIED[w]}")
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
        ("a local or scratch path", r"/(?:tmp|home)/|/root\b|/Users/|~/|(?<![\w$])\$P\b|scratch" + "pad"
         r"|\b(?:proto|split|exec|plan|r|s|env|fc|fix|ledger-?)6[4-8][ab]?\d?\b"),
        ("a branch not the records'", r"(?<![\w/.-])(?:proto|split)/|\b[\w./-]+-ci\b"),
        ("an email", r"[\w.+-]+@[\w-]+(?:\.[\w-]+)*\.[A-Za-z]{2,}\b"),
        ("a model identifier or session link", r"\bclaude-(?:%s|instant|\d)|\b(?:%s)\b|claude\.ai/" % (fam, fam)),
        ("a token", r"\b(?:ghp|gho|ghs|ghu|ghr|github_pat)_\w{8,}"
         r"|(?<![A-Za-z0-9])(?=[A-Za-z0-9]*[A-Z])(?=[A-Za-z0-9]*[a-z])(?=[A-Za-z0-9]*[0-9])[A-Za-z0-9]{20,}(?![A-Za-z0-9])"),
    ]
    lock = open("Cargo.lock", encoding="utf-8").read()
    for c, what in CHECKSUMS.items():
        if c in lock:
            print(f"checksum {c[:8]}...: {what}")
        else:
            print(f"FAIL checksum {c[:8]}...: not in Cargo.lock")
            bad += 1
    people = names()
    branches = pulls = 0
    holders = []
    for f, n, l in lines:
        for c in CHECKSUMS:
            l = l.replace(c, "")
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
        pulls += len(re.findall(PULL, l))
        bare = re.sub(PULL, "", l)
        for name in people:
            if re.search(re.escape(name), bare, re.I):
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
          f"{pulls} pull request references, {len(people)} names built, {len(holders)} pending; "
          f"files {sorted(changed | untracked)}")
    print("recchk: ok" if bad == 0 else f"recchk: FAILED ({bad})")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
NOVA_65B_EOF
```

  Then `python3 -I -m py_compile "$P/exec65b/cites68.py"
  "$P/exec65b/recchk68.py"; echo "exit $?"`. Expected: `exit 0`.
- [ ] **Step 2: The records.** `patch_block t5-records` (the block below),
  then `git status --short`. Expected: nothing; seven ` M` lines and `??
  docs/adr/0068-https-for-the-http-client.md`.

<!-- patch t5-records -->
````diff
diff --git a/CHANGELOG.md b/CHANGELOG.md
index b8aa9d61..56819627 100644
--- a/CHANGELOG.md
+++ b/CHANGELOG.md
@@ -111,6 +111,15 @@ changes yet.
   tasks,** on a thread of the runtime's that touches no Nova object, and
   tries each address the name gives, in turn; the client's connect does
   the same, within its deadline (6.5a, ADR 0067).
+- **HTTPS for the HTTP client:** `get`, `post` and `ClientRequest` send an
+  `https` URL over TLS 1.3 or 1.2, after the connect and within the
+  request's one deadline, the server's certificate checked against
+  Mozilla's root certificates, which each program that uses the client
+  carries from the `nova` that built it. A redirect from `http` to
+  `https` is followed, and one from `https` to `http` refused with `Tls`.
+  The roots' licence, CDLA-Permissive-2.0, ships in the release archive
+  as `LICENSE-CDLA-PERMISSIVE-2.0`. No API changes; native only, as
+  before (6.5b, ADR 0068).
 
 ### Changed
 
@@ -149,6 +158,19 @@ changes yet.
   kind needs the seven arms, or `_` (6.5a, ADR 0067).
 - **`std/net`'s `connect` reports a host name it cannot look up as
   `NotFound`,** where it was `Other` (6.5a, ADR 0067).
+- **Every native program is linked without the code it never calls**
+  (`-Wl,--gc-sections` on Linux, `-Wl,-dead_strip` on macOS, by `nova
+  build` and by the self-hosted compiler alike): hello world built
+  `--release` with the release runtime, as an installed `nova` links it,
+  from 8,270,848 bytes to 6,245,280 (6.5b, ADR 0068).
+- **`Tls` is a TLS failure:** a failed handshake or a refused
+  certificate, `TLS with <host>:<port> failed: ` and why, or a refused
+  redirect from `https` to `http`; no longer `https is not supported yet`.
+  A TLS connection that ends without `close_notify` where that could cut
+  a body short is `Transport`, `the connection closed without TLS
+  close_notify` (6.5b, ADR 0068).
+- **`nova` trusts `webpki-roots` 1.0.12's 112 root certificates** for its
+  own index and downloads, nine fewer than 1.0.9's (6.5b, ADR 0068).
 
 ### Fixed
 
diff --git a/docs/adr/0059-the-self-hosted-driver-build-and-check.md b/docs/adr/0059-the-self-hosted-driver-build-and-check.md
index 8284eac6..acfede80 100644
--- a/docs/adr/0059-the-self-hosted-driver-build-and-check.md
+++ b/docs/adr/0059-the-self-hosted-driver-build-and-check.md
@@ -140,6 +140,14 @@ release head on its failures. Recorded (differs).
      carry one. …", with N's own path.
 - **`cc`:** `$CC` or `cc`, run as `-o OUT OBJ RUNTIME -lpthread -ldl
   -lm`, S0's `link_cc` line, on macOS too.
+  **Amended 2026-12-.. (branch `claude/loving-archimedes-frtf5q-65b`, ADR
+  0068):** the line gains a last argument, as S0's does, so that the
+  linker leaves out the code a program never reaches: `-Wl,-dead_strip`
+  when `uname -s`, run once a build, prints `Darwin`, and
+  `-Wl,--gc-sections` otherwise, a `uname` that fails or cannot run
+  included (`dead_code_flag`, `selfhost/src/driver.nova`). N's binaries
+  still equal S0's `--release` ones on Linux, where the tests that link
+  run; the `Darwin` path has no test.
 - **A spawn failure** has two causes, `failed to spawn clang: "NAME"` (or
   `linker`) and the system's message, NAME quoted as Rust's `{:?}` quotes
   it for the names N meets: in `"`, with `"` and `\` escaped
diff --git a/docs/adr/0060-the-bootstrap-gate-and-its-tolerances.md b/docs/adr/0060-the-bootstrap-gate-and-its-tolerances.md
index 7bb9c5ef..1a0c599b 100644
--- a/docs/adr/0060-the-bootstrap-gate-and-its-tolerances.md
+++ b/docs/adr/0060-the-bootstrap-gate-and-its-tolerances.md
@@ -636,6 +636,16 @@ Each decision comes with its cost if it is wrong.
 - The binaries' size and digest are recorded as of the tree and the
   runtime: this machine's and CI's differ, since each S0 carries its
   own runtime (§10).
+  **Amended 2026-12-.. (branch `claude/loving-archimedes-frtf5q-65b`, ADR
+  0068):** S0 and N now link every program without the code it never
+  reaches (`-Wl,--gc-sections` on Linux), S1, S2 and S3 included, and
+  S1 == S2 == S3 still holds, smaller. With the debug runtime, measured
+  in 6.5b's prototype: 14,887,040 bytes each at `1a332917`; 12,005,848
+  with the flag alone; 21,275,608 once the runtime held `rustls`, whose
+  debug info the debug runtime's programs then carried; and 12,825,360
+  with that debug info left out of dev builds. N's `.ll` went from
+  13,035,726 bytes to 13,046,383, the same from S0, S1 and S2. CI's
+  figures are the pull request's.
 - A later change to N that varies its output from run to run is caught
   by the `.ll` differential or by this gate, with §5's search as the
   record.
diff --git a/docs/adr/0062-phase-6-scope.md b/docs/adr/0062-phase-6-scope.md
index 727b7f91..03a48744 100644
--- a/docs/adr/0062-phase-6-scope.md
+++ b/docs/adr/0062-phase-6-scope.md
@@ -189,6 +189,15 @@ on the page.
     entry in 6.1; an oracle crate in 6.4; `rustls` and `webpki-roots` in
     6.5; the dependency check's tool in 6.6; the Pages actions in 6.8.
     The user allowed the target locally, for the spike, on 2026-11-26.
+    **Amended 2026-12-.. (branch `claude/loving-archimedes-frtf5q-65b`,
+    ADR 0068):** for 6.5 the user's word came as H3 and H16: `rustls`
+    0.23.45 (`ring`, `std` and `tls12`, no default features) and
+    `webpki-roots` 1.0.12, not the plan's 1.0.9, for `nova-runtime`, each
+    pinned exactly, and `rustls` 0.23.45 as a dev-dependency of
+    `nova-cli`; no package was added, the lock moving `webpki-roots`
+    alone, `ureq`'s with it. No rustup target or CI tool was added to the
+    repository; the user's H33 allowed `wasm32-unknown-unknown` locally,
+    to measure the playground in 6.5b's prototype.
 
 ### The spike's figures
 
diff --git a/docs/adr/0067-the-http-client-and-handlers-that-await.md b/docs/adr/0067-the-http-client-and-handlers-that-await.md
index 9b8b00db..e4b1816c 100644
--- a/docs/adr/0067-the-http-client-and-handlers-that-await.md
+++ b/docs/adr/0067-the-http-client-and-handlers-that-await.md
@@ -840,6 +840,17 @@ numbers; no local path, no person's name or email, no model identifier.
   the certificate's failures, `https` to `http` refused with `Tls` as
   the spec recommends, and the Release workflow's run; on the user's
   word.
+  **Amended 2026-12-.. (branch `claude/loving-archimedes-frtf5q-65b`, ADR
+  0068):** 6.5b adds it so, on the user's H16 to H33, with `rustls`
+  0.23.45 and `webpki-roots` 1.0.12, not the 1.0.9 H3's gloss named.
+  `Tls` gains its producers: a failed handshake or a refused certificate,
+  `TLS with <host>:<port> failed: ` and `rustls`'s words, and a redirect
+  from `https` to `http`, refused with `Tls`, `a redirect from https to
+  http is refused`, as the 6.5a spec recommended; `https is not supported
+  yet`, its one producer here, goes. `http_client_api`'s two `https`
+  lines and `http_client_redirects`' `/r/https` leave those goldens, so
+  §12's mutant "`https` refused as `InvalidUrl`" has nothing left to
+  catch.
 - **6.6's threat model gains the client and the lookup thread:** the
   URL parser, the response parser and its walls, redirects across
   hosts, the deadline, and the thread's soundness argument (§5).
diff --git a/docs/adr/0068-https-for-the-http-client.md b/docs/adr/0068-https-for-the-http-client.md
new file mode 100644
index 00000000..47abae71
--- /dev/null
+++ b/docs/adr/0068-https-for-the-http-client.md
@@ -0,0 +1,1092 @@
+# ADR 0068 — HTTPS for the HTTP client
+
+## Status
+
+Accepted (2026-12-..). Branch `claude/loving-archimedes-frtf5q-65b`
+(`docs/superpowers/specs/2026-12-11-phase-6-5b-https-for-the-http-client-design.md`,
+which the user approved on 2026-12-11 with H28 to H30 applied, and the
+plan cut from its prototype,
+`docs/superpowers/plans/2026-12-12-phase-6-5b-https-for-the-http-client.md`),
+written as 6.5b's prototype was built, from
+`main` at `1a332917` (6.5a, Sakeerin/nova#159, ADR 0067). It carries out
+the second half of the plan's 6.5, "HTTPS through `rustls` on `ring` with
+`webpki-roots`, on the user's word, over the runtime's poller"
+(`docs/phase-6-plan.md:645-646`), which the user's H1 made a sub-phase of
+its own, with its own spec, prototype, plan and pull request, and the
+Release workflow's run. There was no draft pull request, by the spec's
+R20; the figures here are local, each measured in the prototype on one
+Linux machine on 2026-12-11 and 2026-12-12 and labelled with the part
+that took it (§11), and name no CI run of this pull request (§14). It
+names `main`'s commits only.
+
+The user's decisions, quoted as the spec's §11 quotes them; each option's
+name ends "(แนะนำ)", "recommended", and the words after it say what was
+chosen:
+- **Of 2026-12-07** (6.5's brainstorm), those that bind 6.5b: **H1**
+  "6.5a แล้ว 6.5b (แนะนำ)": 6.5b is HTTPS with `rustls`, with its own
+  spec, prototype, plan and pull request, and the Release workflow runs
+  on its pull request (§14). **H3** "runtime + dev-dep สำหรับ test
+  (แนะนำ)": `rustls` (`ring`, `std`, `tls12`, no default features) and
+  `webpki-roots` for `nova-runtime`, and `rustls` a dev-dependency of
+  `nova-cli` for a TLS test server (§8). **H7** "เพิ่ม kind ใน
+  HttpErrorKind (แนะนำ)": `Tls` among the kinds, from 6.5a (§5). **H8**
+  "30 วิ / 10 redirect / 64 KiB / 10 MiB (แนะนำ)": 6.5a's defaults,
+  `https` to `http` refused on a redirect among them, and one connection
+  per request (§5). **H9** "นับรวม deadline เดียว (แนะนำ)": one deadline,
+  the handshake under what is left of it (§2, §5). **H11** "ยอมรับและวัดใน
+  prototype (แนะนำ)": the check cost measured in the prototype (§11).
+- **Of 2026-12-08:** **H15** "ทำตาม H11 ให้ CI ตัดสิน (แนะนำ)": a Selfhost
+  line crossed on CI goes to the user with the figures, 6.2's choice
+  first: accept the time, record it in the ledger, and look again at
+  `main`'s next run (§13).
+- **Of 2026-12-11,** 6.5b's brainstorm, after "เริ่ม 6.5b ได้เลย" ("start
+  6.5b"): **H16** "rustls 0.23.45 + roots 1.0.12 (แนะนำ)": `rustls` at the
+  lock's 0.23.45, with no deprecation, and `webpki-roots` moved to 1.0.12,
+  `ureq`'s with it (§8, §10). **H17** "webpki-roots ฝังใน runtime
+  (แนะนำ)": the roots built into the runtime (§3). **H18** "ใน socket
+  table + handshake builtin เดียว (แนะนำ)": the `rustls` session beside
+  its `TcpStream` in the runtime's socket table, and one builtin,
+  `net_tls_handshake(fd, host, ms)`; reads, writes and close unchanged for
+  std (§1, §2). **H19** "ใส่ gc-sections/dead_strip ใน 6.5b (แนะนำ)":
+  `-Wl,--gc-sections` on Linux and `-Wl,-dead_strip` on macOS in the
+  driver's link, MSVC's `/OPT:REF` default noted (§6). **H20** "env var
+  ที่ใช้เฉพาะ loopback (แนะนำ)": a `NOVA_` variable naming a PEM file whose
+  roots are added for loopback alone, outside the stability promise (§4).
+  **H21** "CA + leaf, อายุ 100 ปี, ไฟล์ PEM ใน tests/ (แนะนำ)": ECDSA
+  P-256, SAN `localhost`, `127.0.0.1` and `::1`, the generating script
+  committed, the test key public by design (§4). **H22** "Tls + ข้อความของ
+  rustls (แนะนำ)": every handshake and certificate failure `Tls`, `TLS
+  with <host>:<port> failed: ` and `rustls`'s `Display`, the goldens
+  pinning only stable texts, a TLS failure mid-body `Transport`, and a redirect
+  from `https` to `http` `Tls` (§5). **H23** "Error เฉพาะ body
+  แบบอ่านจนปิด (แนะนำ)": a missing `close_notify` an error only for a
+  body read to the close (§5). **H24** "เปิดตามค่าตั้งต้นของ rustls
+  (แนะนำ)": resumption as `rustls` sets it, in memory, per executor
+  thread, and no 0-RTT (§3). **H25** "TLS 1.3 และ 1.2 (แนะนำ)". **H26**
+  "ส่ง http/1.1 (แนะนำ)": ALPN `http/1.1`. **H27** "ส่งแบบไม่รอ (แนะนำ)":
+  `close_notify` once, without waiting, then the socket closed (§1).
+- **On the spec's draft, 2026-12-11:** **H28** "ใส่ใน 6.5b เลย (แนะนำ)":
+  the CDLA-Permissive-2.0 text ships now, in the repository and in the
+  release archive, in place of R21's "in 6.6" (§8). **H29** "เรียก uname
+  -s ตอน build (แนะนำ)": N knows macOS by `uname -s` (§6). **H30** "ตาม
+  address ที่ต่อจริงเป็น loopback (แนะนำ)": the test roots chosen by the
+  connected peer's address (§4). And the spec, "อนุมัติ (แนะนำ)", approved
+  with its 26 recommendations, R1 to R26, R21 as H28 changes it.
+- **Of 2026-12-12,** on part 4a's figures, "ทำตามที่แนะนำทั้ง 3 ข้อ" ("do as
+  recommended, all three"): **H31**, `[profile.dev.package.<name>] debug
+  = false` for `rustls`, `rustls-webpki` and `webpki-roots` in the
+  workspace's `Cargo.toml` (§8); **H32**, `nova-bench-http` run with the
+  base beside the tip, which part 4a had not done (§11);
+  **H33**, the `wasm32-unknown-unknown` target installed on the
+  prototype's machine, to measure the playground (§11). The rest of that
+  answer concerned the machine alone, not the repository.
+
+The prototype was built in six parts on one Linux machine, on a local
+branch from the spec's commit, never pushed: part 1 the link, before any
+TLS, with the base's figures; part 2 the runtime's TLS, its builtin in
+both compilers, the dependencies and the lock, the test certificates, and
+the unit tests with their mutants; part 3 the TLS steps put behind a trait
+object (§10), then the client, its goldens and run tests, with their
+mutants; part 4a the base and the tip measured side by side, and the debug
+runtime's size; part 4b H31's tables, the final tree's runs, and the
+playground and `nova-bench-http` with the base beside the tip; part 4c the
+docs and these records.
+
+## Context
+
+At `1a332917` the client spoke plain HTTP: an `https` URL, and a redirect
+to one, was refused with `Tls`, "https is not supported yet", before any
+lookup (ADR 0067 §3, §6). `nova` itself already linked `rustls` 0.23.45
+and `webpki-roots` 1.0.9 through `nova-index`'s `ureq` 3.2.1, for its own
+downloads (`crates/nova-index/Cargo.toml:33-37`), so the lock held every
+package the runtime's TLS needs, and `ring` was in the runtime already,
+for `std/crypto`. Every native program linked the runtime's archive
+whole: S0's `link_cc` and N's `compile_and_link` ran `cc -o OUT OBJ
+RUNTIME -lpthread -ldl -lm`, with no flag that drops unreferenced
+sections. So the research of 2026-12-11 measured that TLS in the runtime
+would add 2,061,960 bytes (+24.9%) to every program, hello world
+included, and 13.8 MB with the debug runtime: the plan's risk 3
+(`docs/phase-6-plan.md:934-937`). The plan asks for "tests against
+servers the tests start, plain and with a checked-in test certificate"
+(`:649-650`), with no internet.
+
+## Decision
+
+### 1. The TLS session in the socket table, and its steps (H18, H27)
+
+**The entry.** The runtime's socket table, `net.rs`'s `thread_local!` map
+from a descriptor to a `Sock`, gains a third kind of entry,
+`Sock::Tls(Box<dyn TlsSession>)` (`crates/nova-runtime/src/net.rs:192-196`):
+the connected `TcpStream` and the `rustls::ClientConnection` over it, a
+`TlsSock`, under the stream's own descriptor, so std's `TcpStream { fd }`
+goes on naming it. The TLS code is a new private module,
+`crates/nova-runtime/src/tls.rs`; `net.rs` keeps the table. The box is
+made in one place, `start_tls` (`net.rs:302`), which only the
+handshake's first poll calls; `try_read`, `try_write` and
+`nova_rt_net_close` look the entry up once and reach a TLS entry's steps
+through the trait's vtable, never by name, so a program that never shakes
+hands links none of them (§10, the prototype's item 1). `with_stream`
+stays a `Stream`'s alone, so `local_port`, a connect's settling and every
+other stream accessor find a TLS entry the wrong kind, "socket is not
+open". So `nova_rt_net_read_future`, `nova_rt_net_write_future`,
+`nova_rt_net_read_timeout_future` and `nova_rt_net_close` serve a TLS
+descriptor with their symbols, signatures and tables unchanged, as H18
+asks.
+
+**The read step** (`read_steps`, `tls.rs:277`), looping while it makes
+progress: the session's plaintext first, `reader().read` into a buffer of
+the read's maximum, whose bytes are stashed as a plain read's are; `Ok(0)`,
+the peer's `close_notify`, is an empty read, the end of the stream; and
+`UnexpectedEof`, the end without it, is `INVALID_DATA`, "the connection
+closed without TLS close_notify". Then a flush of what the session holds
+for the socket, parking on **write** readiness; then `read_tls` from the
+socket, parking on **read** readiness, and `process_new_packets`, whose
+error, after one attempt to send the alert `rustls` queued, is
+`INVALID_DATA`, "TLS failed: " and `rustls`'s words. So a read never parks
+while the session holds plaintext, which would wait for nothing, and never
+parks on the socket while an alert or a post-handshake message waits to go
+out (R10). `ReadStep::WouldBlock` carries the interest it parks on
+(`net.rs:1327`), `Interest::Read` for every stream, and `poll_read` and
+`poll_read_timeout` stage it, `poll_read_timeout` with its deadline in
+every park.
+
+**The write step** (`write_steps`, `tls.rs:312`): a flush of what is
+pending, parking on write readiness; the plaintext queued once,
+`writer().write`, its count kept in the write future's third slot,
+`WRITE_SLOT_QUEUED`, -1 until set, the state now 24 bytes past the
+minimum where it was 16 (`net.rs:1522-1526`); then a flush until nothing
+is left. A later poll skips the queueing, so no byte is queued twice, and
+a TLS write is done when its bytes have reached the socket, as a stream's
+is (R9). A stream's write ignores the slot.
+
+**Close** (H27): `nova_rt_net_close` takes the entry out of the table, the
+table's borrow ended (`take_socket`, `net.rs:375`); a TLS entry then
+queues `close_notify` once and makes one `write_tls` attempt on the
+non-blocking socket, its result ignored, and is dropped, closing the
+socket (`tls.rs:186-191`). It never waits: a peer that does not read, or a
+full send buffer, loses the alert. After a fatal alert `rustls` queues
+nothing more, so a session that failed sends its alert alone. Close stays
+idempotent: a second close finds nothing.
+
+**No unwinding** (R13): `rustls` forbids unsafe code but is not panic-free
+by contract, and a poll function must not unwind. Each step, the
+configuration's build and the close run inside `catch_unwind`; a caught
+panic removes the entry, closing its socket, and is `OTHER`, "TLS failed:
+the TLS library panicked", the default hook still printing the panic.
+`no_tls_intrinsic_can_panic` holds `tls.rs`'s production text to the six
+needles `net.rs`'s guard holds its own to (`.borrow_mut()`, `.borrow()`,
+`unwrap()`, `.expect(`, `panic!`, `format!`), and asserts that the
+`extern` function is in that text.
+
+**The collector:** no Nova pointer lives in `rustls`'s state. A write's
+plaintext is copied into the session and a read's copied out into a fresh
+`Bytes`; the write future keeps its `Bytes` in its scanned state; the
+session lives in the `thread_local!` table, as every socket does (ADR
+0009).
+
+**Parks:** `task.rs`'s `stage_io_park` keeps its six production sites in
+`net.rs`, `poll_read` and `poll_read_timeout` now staging the interest the
+read step names, and `tls.rs` adds a seventh, in the handshake's poll
+function (`crates/nova-runtime/src/task.rs:713-729`).
+
+### 2. The handshake, `net_tls_handshake` (H18, H9)
+
+`net_tls_handshake(fd: Int, host: String, ms: Int) -> Future<Int>`,
+`STD_ONLY` and native only, the symbol `nova_rt_net_tls_handshake_future`
+(`tls.rs:715`), MIR `(I64, Ptr, I64) -> Ptr`. Its state holds the
+descriptor, the host's pointer in a scanned slot until the first poll has
+read it, the deadline and the tag.
+
+**The first poll** fixes the deadline, `ms` from now in nanoseconds since
+the runtime's clock origin, as `sleep` keeps its own, not in the whole
+milliseconds `read_timeout` keeps, which can give up about a millisecond
+early (R8); `ms` below 0 is no deadline, and 0 gives up at the first park
+(R25). The client always gives 1 or more, computed from a clock read
+before the call, so the handshake's deadline is never earlier than the
+exchange's. Then `start_tls`: the entry must be a `Stream`, a missing,
+listening or already-TLS one being `OTHER`, "socket is not open" (R25);
+the host as a `ServerName`, a DNS name, sent as SNI, or an IP address, for
+which none is sent, a name `rustls` refuses being `INVALID_DATA`, "invalid
+dns name"; the configuration for the socket's peer (§3, §4); and
+`ClientConnection::new`, which queues the ClientHello. The entry becomes a
+TLS one under the same descriptor.
+
+**Each poll, the first included** (`handshake_steps`, `tls.rs:670`),
+looping while it makes progress: a flush, parking on write readiness;
+done, `OK` with no payload, once the session is no longer handshaking, its
+last flight flushed; else `read_tls`, parking on read readiness, the end
+of the stream being `OTHER`, "the connection closed during the TLS
+handshake", and a socket error the socket's own status and message; then
+`process_new_packets`, whose error, after one attempt to send the queued
+alert, is `INVALID_DATA` with `rustls`'s words alone, which the client
+prefixes. **Every park carries the deadline** (`tls.rs:621`), so a socket
+the poller cannot watch still ends at it; a park due once the deadline has
+passed is `TIMED_OUT` instead, "the TLS handshake took longer than its
+deadline", words the client replaces with its own.
+
+**Statuses** (R4), with no new code, the numbering being a contract with
+`std/io`: `OK`; `TIMED_OUT` at the deadline; `INVALID_DATA` for what TLS
+refuses (the certificate, the protocol, an alert, a name), as `rustls`
+itself wraps its errors; the socket's own status for what the socket
+does; and `OTHER` for the end of the stream mid-handshake, a wrong kind, a
+caught panic and a test-roots file that cannot be used. The message is
+stashed for `fs_last_error_message`. On a failure the entry stays in the
+table, a `Stream` or a TLS entry, for the client to close; after a caught
+panic it is gone. The client awaits the handshake under no `timeout` of
+its own, so it is never abandoned between steps.
+
+### 3. The configuration and the roots (H17, H24, H25, H26)
+
+**Built once per executor thread,** lazily, at its first handshake, in a
+`thread_local!` `OnceCell` (`tls.rs:341-345`), as every runtime table is
+per thread (ADR 0009), so the resumption cache is a thread's; a program
+has one executor thread. `config_with` (`tls.rs:470-478`):
+`ClientConfig::builder_with_provider` over
+`rustls::crypto::ring::default_provider()`, never `builder()`, whose
+process-wide provider panics when a build enables two (R14);
+`with_protocol_versions(rustls::ALL_VERSIONS)`, TLS 1.3 and 1.2 with the
+`ring` provider's three TLS 1.3 suites and six TLS 1.2 ECDHE suites (H25);
+a `RootCertStore` of `webpki_roots::TLS_SERVER_ROOTS`, 112 anchors, built
+in (`tls.rs:427`), with no system store and no revocation check (H17); no
+client certificate; ALPN `http/1.1`, a server that names no protocol
+being accepted (H26); `rustls`'s default resumption, in memory, up to 256
+server names, and no early data (H24); SNI for a name, as `rustls` sends
+it. In 0.23.45 `ring::default_provider` carries no deprecation, so
+Clippy's and the MSRV job's `-D warnings` need no `allow`.
+
+**Memory** (part 2): the bundled configuration 24,088 bytes, and the one
+with the test CA 32,347; a session 2,450 bytes new and 7,003 to 8,045
+after its handshake; 1,095 to 1,369 bytes kept for a server name once its
+connection is gone (§11).
+
+### 4. The test roots, `NOVA_TEST_TLS_ROOTS`, and the test certificates (H20, H21, H30)
+
+**The variable** names a PEM file of certificates the HTTPS tests trust. A
+handshake whose socket's **peer** is a loopback address (`127.0.0.0/8` or
+`::1`: `IpAddr::is_loopback` of `peer_addr()`) uses a second
+configuration, the first with the file's certificates added to its roots;
+any other peer gets the first, whatever the variable says, so the variable
+cannot make a remote server trusted (`config_for`, `tls.rs:385-391`). It
+is the peer that is checked, not the host's spelling: `localhost` reaches
+a loopback peer and is one (H30). It is read once a thread, when the first
+handshake to a loopback peer builds that configuration; unset or empty,
+loopback peers get the first. A file that cannot be used, because it
+cannot be read, holds no certificate, or holds one its PEM parser or the
+root store refuses, fails every handshake to a loopback peer on that
+thread, `OTHER`, "NOVA_TEST_TLS_ROOTS: " and why: `cannot read <path>: `
+and the system's message, `<path> holds no certificate`, or the parser's
+words (`with_test_roots`, `tls.rs:433`). Other peers are unaffected. It
+is **not promised**: "Other `NOVA_` environment variables, which serve
+Nova's own tests and tools" are outside the promise
+(`docs/stability.md:77-78`), and it is documented in `tls.rs`'s module doc
+and here alone, not in `20-STDLIB.md` or the module's docs, which serve
+programs (R12). The unit tests give it through a thread-local seam,
+`set_test_roots_for_test`, not the process's environment, which the test
+threads share.
+
+**The certificates,** `tests/tls/`, made by `tests/tls/gen.sh` with
+OpenSSL and committed with what it made; CI does not run it. ECDSA P-256
+keys in PKCS#8, each certificate valid for 36,500 days from 2026-12-12, so
+until 2126-11-18: `ca.pem`, and its leaf `server.pem` with
+`server-key.pem`, for `DNS:localhost`, `IP:127.0.0.1` and `IP:::1`;
+`wrong-name.pem` and its key, the CA's leaf for `example.test` alone;
+`other-ca.pem`, and `untrusted.pem` with its key, a second CA's leaf; and
+`expired.pem` with its key, valid from 2020-01-01 to 2021-01-01. The CAs'
+own keys are thrown away, so a new leaf means running the script again.
+The keys are public by design, for these tests alone, as `gen.sh`'s
+header says. `.gitattributes` gains `*.pem text eol=lf`
+(`.gitattributes:6`), so the files are the same bytes on every system.
+
+### 5. The client (H7, H8, H9, H22, H23)
+
+**The handshake in `hop_to`** (`std/http/lib.nova:2826-2844`), for an
+`https` URL, once the connect has given a `TcpStream`: what is left of
+the deadline, `Timeout` when nothing is; `net_tls_handshake(conn.fd,
+u.host, left).await`, straight-line from the await to the slot read, as
+the connect's is; on a status other than 0 the message read and the
+connection closed, status 6 being `Timeout`, `the request took longer
+than <ms> ms`, and any other `Tls`, `TLS with <host>:<port> failed: ` and
+the runtime's message. `<host>:<port>` is the connect's `addr`, an IPv6
+host in brackets (`:2808`), so no message holds more of the URL than its
+host and port (R6); `u.host`, lower-cased and without brackets, is the
+name the certificate is checked against. Then `exchanged` as before: the
+write and the reads go through the same `TcpStream`, whose descriptor now
+names a TLS entry, under the same deadline (H9), and `conn.close()` sends
+`close_notify` (H27).
+
+**`exchange`** loses its refusal of `https`, and `no_tls()` goes. The port
+of `https` stays 443, and `host` leaves `:443` out, as since 6.5a
+(`:2880`, `:3343`).
+
+**Redirects** (H8, H22; R7, R24): `redirect_url`'s refusal of an `https`
+location becomes the refusal of a downgrade: from `https` to `http`,
+`Tls`, "a redirect from https to http is refused", before anything is
+connected (`:3437-3439`). From `http` to `https`, and from `https` to
+`https`, a redirect is followed. `redirected` is unchanged: `http` to
+`https` is another origin by its scheme, so the request's own
+`authorization`, `cookie` and `host` are dropped for it, as for another
+host. `TooManyRedirects` is still decided before the location is read.
+
+**`close_notify` and the end of a body** (H23; R5): the runtime reports an
+end without `close_notify` as an `IoError` of kind `InvalidData`, "the
+connection closed without TLS close_notify", and the end after it as an
+empty read, so std tells them apart with no new status, and `read_within`
+maps the first to `Transport` with those words, unchanged. So a body read
+to the close (`body_to_close`) without `close_notify` is `Transport`, a
+cut being otherwise invisible, and with it is the body as read; a
+`content-length` or chunked body is read to its last byte and never past
+it, so an end after a whole body is never seen and the body is accepted;
+and an end before a body or a head is whole is `Transport`, with the
+runtime's words when no `close_notify` came and 6.5a's "connection closed
+mid-head" or "mid-body" when one did.
+
+**What each failure is** (H22):
+
+| Failure | Kind | Message |
+|---|---|---|
+| the server's certificate refused, or another TLS failure in the handshake | `Tls` | `TLS with <host>:<port> failed: ` and `rustls`'s words, such as `invalid peer certificate: UnknownIssuer` |
+| the connection ends during the handshake | `Tls` | `TLS with <host>:<port> failed: the connection closed during the TLS handshake` |
+| the socket fails during the handshake | `Tls` | `TLS with <host>:<port> failed: ` and the system's message |
+| a host `rustls` does not take as a name | `Tls` | `TLS with <host>:<port> failed: invalid dns name` |
+| a redirect from `https` to `http` | `Tls` | `a redirect from https to http is refused` |
+| the deadline, in the handshake as anywhere | `Timeout` | `the request took longer than <ms> ms` |
+| a TLS failure after the handshake, on a read or a write | `Transport` | `TLS failed: ` and `rustls`'s words |
+| the end without `close_notify` where it could cut a body short | `Transport` | `the connection closed without TLS close_notify` |
+| a lookup or a connect that fails | `Resolve`, `Connect` | as in 6.5a |
+
+`rustls`'s `Display` is fixed for a pinned version but not across
+versions, and some of it changes from run to run: an expired
+certificate's words carry the time of the check, `CaUsedAsEndEntity`
+shows as `Other(OtherError(CaUsedAsEndEntity))`, and its end-of-stream
+words carry a URL. So the goldens pin only words that are stable at
+0.23.45, and the runtime's own words replace the two of `rustls`'s that
+are about the socket rather than TLS: the end of the stream in a
+handshake and in a read.
+
+**No new kind and no new API** (H7): `Tls`, there since 6.5a, gains its
+producers, and "https is not supported yet", the only `Tls` 6.5a gave,
+goes; `Transport` gains two messages. `stability__std_http.snap` and every
+other stability snapshot are unchanged. The module's docs say what changed
+(§9).
+
+### 6. The link (H19, H29)
+
+- **S0's `link_cc`** (`crates/nova-driver/src/link.rs:206-221`) gives `cc`
+  one argument more, after `-lm` (R18): `-Wl,-dead_strip` when
+  `cfg!(target_os = "macos")`, else `-Wl,--gc-sections`, Linux being the
+  one other Unix S0 links for, so the line is `cc -o OUT OBJ RUNTIME
+  -lpthread -ldl -lm -Wl,--gc-sections`.
+- **S0's `link_msvc`** is unchanged but for a doc comment
+  (`link.rs:166-168`): `link.exe` applies `/OPT:REF` by default when
+  `/DEBUG` is not given, and the driver gives none, so a Windows program
+  leaves out unreferenced functions already (general knowledge, for
+  Windows' `gate.sh` line to show, §14).
+- **N's `compile_and_link`** (`selfhost/src/driver.nova:533-546`) gives
+  `cc` the same line, as the plan's decision 11 requires of a ported part.
+  N has no `cfg`, so `dead_code_flag` (`:553-559`) runs `uname -s` once a
+  build, through `std/process`'s `run`: `-Wl,-dead_strip` when it prints
+  `Darwin`, and `-Wl,--gc-sections` otherwise, a `uname` that fails or
+  cannot run included (H29). On Windows N still refuses before it links.
+- **Why it is safe** (the spec's §3.6): what a program needs of the
+  runtime is referenced by name from its object, and the poll functions,
+  the collector and the executor from those; the JIT's table, `symbols()`,
+  refers to every runtime function, but no linked program calls it;
+  nothing is looked up by name in a linked program; no runtime source uses
+  `#[used]`, `link_section` or a constructor section; `.init_array`,
+  exception tables and referenced thread-local sections are kept by rule;
+  and Cranelift's object, like `clang -O2 -c` without
+  `-ffunction-sections`, puts a program's own functions in one text
+  section, kept whole. Rust links its own executables so: part 1 found
+  `-Wl,--gc-sections` in `rustc --print link-args` for a Rust executable,
+  with Rust 1.97 on Linux.
+- **The tests:** `programs_are_linked_without_dead_code`
+  (`crates/nova-cli/tests/run_tests.rs:2028`), Unix only: `CC` set to a
+  `cc` that records its arguments, as `selfhost.rs`'s `CC_ARGS` does;
+  hello world built; its arguments end with `-lpthread`, `-ldl`, `-lm` and
+  the flag; and the program runs. N's line is held by
+  `n_build_answers_as_s0_does_with_clang`'s `cc` command-line probe and by
+  `s1_builds_the_golden_suite`, which hold N's binaries equal to S0's, on
+  Linux.
+- **`gate.sh`** prints the size of the program `nova build` wrote
+  (`.github/scripts/gate.sh:81-89`; R19), so each system's Installed nova,
+  Packaged nova and Release smoke-test logs keep it.
+
+The flag touches neither `nova` itself, which `rustc` links, nor WASM,
+which has no native link. Every program's figures are §11's.
+
+### 7. The builtin in both compilers, and the differential
+
+`NetTlsHandshake` is listed, in the runtime's commit, everywhere one
+builtin is (ADR 0067 §7), placed after `NetConnectTimeout` and appended to
+`STD_ONLY`, which goes from 102 to 103 in both compilers, since the
+differential's harvested cases follow its order:
+- **S0:** the `Builtin` variant and its doc
+  (`crates/nova-resolver/src/lib.rs:740-759`), its name (`:1211`),
+  `STD_ONLY` (`:1297`, `:1403`) and the roster
+  `the_net_builtins_are_std_only` (`:5118`); the type checker's hint
+  match, `builtin_signature`, `(Int, String, Int) -> Future<Int>`, and its
+  call-site test (`crates/nova-typeck/src/check.rs:4706`, `:9273`,
+  `:17638`); the MIR's `RtFunc`, its symbol, its signature and its WASM
+  status `Unavailable` (`crates/nova-mir/src/lib.rs:487`, `:691`, `:897`,
+  `:1103`), and its lowering (`crates/nova-mir/src/lower.rs:774`); the
+  JIT's table (`crates/nova-runtime/src/lib.rs:1217`), held by
+  `every_rt_func_symbol_is_registered_with_the_jit`; and `mod tls;` with
+  its doc (`lib.rs:121`).
+- **N's seven tables:** `builtins.nova`'s `BUILTIN_VARIANTS`,
+  `BUILTIN_NAMES` and `STD_ONLY` (`selfhost/src/builtins.nova:89`, `:214`,
+  `:378`), its comment's count of S0's variants 120 to 121;
+  `typeck_call.nova`'s signature (`selfhost/src/typeck_call.nova:766`);
+  `lower_call.nova`'s `BUILTIN_LOWERING` (`selfhost/src/lower_call.nova:107`);
+  and `mir.nova`'s `RT_FUNC_VARIANTS` and `RT_FUNC_SIGNATURES`
+  (`selfhost/src/mir.nova:149`, `:272`). N's pinned count of
+  `RT_FUNC_VARIANTS` goes from 113 to 114
+  (`selfhost/src/mir_tests.nova:63`).
+- **The harvest:**
+  `check/check__no_std_only_builtin_is_callable_from_user_code_103.nova`,
+  `fn main() { net_tls_handshake() }`, and line 104 of the reserved-word
+  case, `fn net_tls_handshake(a: Int, b: Int) -> Int { a + b }`.
+- **`LL_UNREACHABLE`** (`crates/nova-cli/tests/selfhost.rs:6199`) went from
+  7 to 8 in the runtime's commit, "no std code calls it before the
+  client's HTTPS", and back to 7 in the client's, `hop_to`'s call being in
+  every client golden's `.ll`.
+- **WASM:** the `RtFunc` is `Unavailable`, and `get` there stays E0092.
+
+std's new bodies are checked by both compilers and compared. The two new
+goldens join the corpus of the token, AST, HIR, MIR and `.ll`
+differentials, and both walks leave them out, as
+`RELEASE_GOLDEN_EXCLUDED` says, "its test serves the TLS ports it
+connects to" (`crates/nova-cli/tests/golden/shared.rs:29-36`), and as
+WASM's `LEFT_OUT` does, "std/fs, std/http, std/net, std/process". N needed
+no change for the client but its tables and its driver's flag.
+
+### 8. The dependencies, the lock and the licences (H3, H16, H28, H31)
+
+**`crates/nova-runtime/Cargo.toml`** (`:46-58`), after `ring`, with a
+comment naming the spec and this ADR and why each is pinned (R2):
+
+```toml
+rustls = { version = "=0.23.45", default-features = false, features = ["ring", "std", "tls12"] }
+webpki-roots = "=1.0.12"
+```
+
+`rustls` 0.23.45 is the lock's, for `ureq`, and its `ring` provider
+carries no deprecation, which 0.23.48 adds ("no support for post-quantum
+algorithms") and which the MSRV job's and Clippy's `-D warnings` would
+refuse; its words, which the client's messages carry, change between
+versions. `default-features = false` keeps out `aws-lc-rs`,
+`prefer-post-quantum` and `logging`. `webpki-roots` 1.0.12 is H16's: one
+`webpki-roots` serves both its dependents, so `ureq`'s moves too, and
+`nova`'s own index and downloads trust the same 112 roots (§10).
+
+**`crates/nova-cli/Cargo.toml`'s dev-dependencies** (`:86-93`), for the
+harness's TLS servers: the same `rustls` line. Default features would not
+resolve offline, and online would bring `aws-lc-rs`, a C and CMake build,
+and by feature unification give `rustls` two providers in a test build,
+so that `builder()` would panic; the runtime's `builder_with_provider`
+cannot be broken by a stray feature, and this line keeps it out.
+
+**`Cargo.lock`:** three dependency-list lines, `"rustls"` and
+`"webpki-roots"` in `nova-runtime`'s list and `"rustls"` in `nova-cli`'s,
+and `webpki-roots` from 1.0.9 to 1.0.12, its checksum
+`7265c9301c16a8711c992c2d8da90ee77ef54b1ed51482d6dfeb00dc756b1297`; no
+package added, 255 still; `rustls`, `rustls-pki-types` 1.15.1,
+`rustls-webpki` 0.103.15, `ring` 0.17.14, `zeroize` 1.8.2 and every other
+version unchanged; `version = 3`. The prototype moved it offline, by
+`cargo update -p webpki-roots --precise 1.0.12` after the runtime's lines
+and by a resolve after the dev-dependency's, and checked each diff line
+by line.
+
+**Rust 1.78:** `rustls` 0.23.45 and `webpki-roots` 1.0.12 declare 1.71;
+`tls.rs` uses `std::cell::OnceCell` (1.70), not `LazyLock` (1.80);
+`zeroize` stays at 1.8.2, 1.9 needing 1.85, and `.cargo/config.toml`'s
+`incompatible-rust-versions = "fallback"` keeps a later update there. The
+MSRV job's command, 1.78's `cargo check --locked --workspace` under `-D
+warnings`, was clean at part 3's tip.
+
+**The nested runtime build** (`crates/nova-cli/build.rs`) now compiles
+`rustls` and `webpki-roots` into the runtime it embeds, its time in §11;
+the package gate's comparison of each packaged lock with the workspace's
+holds, the pins being the lock's versions.
+
+**The dev profile** (H31; the workspace's `Cargo.toml:153-172`): three
+tables, `[profile.dev.package.rustls]`,
+`[profile.dev.package.rustls-webpki]` and
+`[profile.dev.package.webpki-roots]`, each `debug = false`. The link's
+flag drops the TLS code a program does not reach but keeps the debug
+sections of the archive members it pulls in, so with the debug runtime,
+which `cargo test` and the Selfhost job link, hello world grew from
+10,179,992 bytes to 19,416,848 and S1 from 12,005,848 to 21,275,608;
+without these crates' debug info they are 10,970,944 and 12,825,360
+(§11). Cargo reads these tables only where this workspace is the root,
+`cargo test` and CI, so an installed `nova`, whose runtime is built in
+release, and the packaged crates are untouched; `nova-runtime` keeps its
+own debug info, so a backtrace still names the runtime's frames with file
+and line.
+
+**Licences** (H28): `rustls` is `Apache-2.0 OR ISC OR MIT`;
+`rustls-webpki` and `untrusted` `ISC`; `rustls-pki-types`, `zeroize` and
+`once_cell` `MIT OR Apache-2.0`; `subtle` `BSD-3-Clause`; `ring`
+`Apache-2.0 AND ISC`: each already in `nova`. `webpki-roots` is
+`CDLA-Permissive-2.0`, whose §2.1 lets the data be shared "so long as the
+Data Recipient makes available the text of this agreement with the shared
+Data". `nova` has carried that data since 3.3b, through `ureq`, and from
+6.5b every program that uses the client carries it too. So the
+agreement's text ships now: `LICENSE-CDLA-PERMISSIVE-2.0` at the
+repository's root, the crate's `LICENSE` byte for byte, copied into the
+release archive by `release.yml`'s pack step
+(`.github/workflows/release.yml:104-108`) and by `install_scripts.rs`'s
+`pack`, the tests' copy of that step
+(`crates/nova-cli/tests/install_scripts.rs:147-166`).
+
+### 9. The docs
+
+- **`nova-spec/20-STDLIB.md`:** §6 has a dated amendment after
+  2026-12-10's, before the section's code block, which stays, and §1 a
+  dated note. 6.5a's "An `https` URL is refused", its `Tls` row and its
+  "**Not yet.** HTTPS waits for 6.5b" stay as written, true until it. No
+  code block, no signature having changed: bullets on HTTPS, the end of a
+  body, redirects, the errors' table, and what is not yet built.
+- **Every claim of that amendment is held by a golden line, a unit test
+  or a run test, or named here** (the spec's §3.9 item 7). Held:
+  `https` URLs sent by `get`, `post` and `send`, TLS 1.3 and 1.2, ALPN,
+  SNI for a name and none for an address, `host`, every framing with
+  `close_notify`, a `content-length` body accepted without it, a body
+  read to the close refused without it, 1 MiB in many records, and the
+  three redirects (`http_client_https`); the certificate refused for its
+  issuer and for its name, a plain-text server, an end after the
+  ClientHello and the deadline as `Timeout` (`http_client_https_failures`);
+  the bundled roots not trusting the test CA
+  (`https_without_the_test_roots_is_unknown_issuer`); resumption, the
+  close's `close_notify` and its never waiting, and the runtime's words
+  (`tls.rs`'s unit tests); `STD_ONLY` (`the_net_builtins_are_std_only`);
+  no signature changed (the stability snapshots); native only
+  (`get_on_wasm_is_e0092`). **Held in part:** "Mozilla's root
+  certificates, from `webpki-roots` 1.0.12" (that they do not trust the
+  test CA is held, that they are Mozilla's 112 is the crate's); the
+  CDLA text in the release archive (`install_scripts.rs`'s `pack` copies
+  the file, and `release.yml`'s step runs in the Release workflow alone);
+  "the same framing, redirects and limits" over TLS (framing and
+  redirects held, the limits through the same `exchanged` unheld over
+  TLS); a chunked body accepted without `close_notify` (the
+  `content-length` one is held); an end before a body is whole (held at
+  the runtime by `the_end_alone_is_invalid_data_in_the_runtimes_words`,
+  not through the client, and after `close_notify` by 6.5a's goldens over
+  plain HTTP alone); `cookie` and `host` dropped from `http` to `https`
+  (`authorization` is held, the rest by the same `redirected` rule, held
+  for another host by 6.5a's goldens); "invalid dns name" (held at the
+  runtime by `a_host_is_a_name_or_an_address_and_a_bad_one_is_invalid_dns_name`;
+  such a host reaches its lookup first through the client); `<host>:<port>`
+  with an IPv6 host in brackets (IPv4 held; no IPv6 here); and the list
+  of what is not built. **Held by none, true of the code:** "443 for
+  `https`", no test being able to listen on 443 (R22); each program
+  carrying the roots of the `nova` that built it; no system store, no
+  revocation check and no client certificate (the configuration's code);
+  the socket's own failure during the handshake; a TLS failure after the
+  handshake, `TLS failed: ` and `rustls`'s words, on a read or a write;
+  and the pinned version's words carrying the time of the check (the
+  expired leaf's unit test checks the start of its message alone).
+- **`std/http`'s module docs** (part 3; the spec's §3.4): the module doc,
+  the client sending over HTTP and HTTPS, TLS 1.3 or 1.2, the
+  certificate checked against Mozilla's roots carried from the `nova`
+  that built the program; `Tls`'s doc; `HttpError.message`'s, with
+  `TLS with <host>:<port> failed: `, `a redirect from https to http is
+  refused` and `the connection closed without TLS close_notify`;
+  `ClientRequest`'s, "the port is 80 for `http` and 443 for `https`";
+  `send`'s errors; the client's header comment, the handshake among the
+  waits under the deadline; and `redirect_url`'s comment. No new doc test
+  (R22). Their claims are the amendment's; unheld among them: 443, the
+  roots being Mozilla's and carried from the `nova` that built the
+  program, and a `content-length` or chunked body cut short without
+  `close_notify`.
+- **`nova-spec/14-CODEGEN.md`:** §11 has a dated amendment after
+  2026-11-20's: S0's and N's flag, MSVC's `/OPT:REF` default, and N
+  knowing macOS by `uname -s`. Held: S0's flag on Linux
+  (`programs_are_linked_without_dead_code`) and N's line equal to S0's on
+  Linux (the `cc` probe and `s1_builds_the_golden_suite`). Held by none:
+  `-Wl,-dead_strip` on macOS until CI runs it there (§14); N's `Darwin`
+  path, which part 1 checked by hand with a `uname` that printed `Darwin`
+  (GNU `ld` then refused the flag, as it should off macOS), with one that
+  exited 1 and with one that could not run; and `/OPT:REF`, general
+  knowledge, for Windows' `gate.sh` line to show.
+- **The runtime's own docs,** checked against the code after the trait
+  object and H31: `net.rs`'s module doc (a third kind of entry, the trait
+  object), `Sock`'s, `try_read`'s and `try_write`'s; `stage_io_park`'s
+  count of production sites (six in `net.rs` and a seventh in `tls.rs`,
+  true); `tls.rs`'s module doc (the steps, the invariants, the
+  configuration, the test roots and why they are loopback-only and
+  unpromised); and `lib.rs`'s module list. The docs' commit corrected
+  four passages, in doc comments alone, changing no code: `net.rs`'s
+  module doc still called the listener "the table's other kind of entry",
+  and said that every accessor names its kind, which `with_entry`, taking
+  any entry for the read and the write, does not; `Sock`'s first line
+  still read "either a connected stream or a listening socket", with "both
+  kinds" and a two-kind list of accessors below it; and `tls.rs`'s module
+  doc said every handshake park carries the deadline, which none does for
+  an `ms` below 0.
+- **`docs/stability.md`:** no change, and no stability snapshot changes.
+  **The READMEs:** no change; none names the client, TLS or the link.
+- **The CHANGELOG:** `[Unreleased]`'s Added and Changed, each line ending
+  "(6.5b, ADR 0068)".
+
+### 10. Departures
+
+From the spec's §3.10, each as the spec records it:
+1. **`webpki-roots` 1.0.12, not 1.0.9** (H16), against H3's gloss in
+   6.5a's spec and the plan's decision 12 (`docs/phase-6-plan.md:372`):
+   112 roots, nine fewer (Buypass Class 2 and Class 3 Root CA, Certigna
+   Root CA, DigiCert Trusted Root G4, QuoVadis Root CA 1 G3 and 3 G3,
+   emSign ECC Root CA C3 and G3, and emSign Root CA C1; none added).
+   `ureq`'s moves too, so `nova`'s own index and downloads trust the same
+   112. ADR 0062's decision 12 has a dated note.
+2. **N's driver changes too** (H19's gloss names "the driver's link"): N
+   ports S0's link, so its line gains the flag in this pull request, and
+   N learns macOS from `uname`. ADR 0059 and `14-CODEGEN.md` §11 have
+   notes.
+3. **The test roots follow the peer, not the host's spelling** (H20's
+   analogy with `NOVA_GITHUB_API`, which checks a URL's literal
+   `127.0.0.1` or `[::1]`): any loopback peer, `localhost` included.
+4. **More than a CA and a leaf** (H21): the failure goldens need a leaf
+   with another name and a leaf of a second CA, and one unit test an
+   expired leaf, each with its key.
+5. **The deadline in a handshake is `Timeout`, not `Tls`** (H22's "every
+   handshake ... failure `Tls`"), as H8's one deadline gives `Timeout`
+   for every wait; a socket's failure or end during the handshake is
+   `Tls`.
+6. **`Transport`'s words for a TLS connection that ends early without
+   `close_notify`** are the runtime's, not 6.5a's "connection closed
+   mid-head" or "mid-body", which stay for an end after `close_notify`
+   and for plain HTTP.
+7. **`https` lines leave two 6.5a goldens:** `http_client_api`'s
+   `https://127.0.0.1/`, which would now connect to port 443, and its
+   `HTTPS://127.0.0.1:PORT/`, which would speak TLS to a plain server;
+   and `http_client_redirects`' `/r/https`, which would follow to one.
+   They go, and the new goldens hold `HTTPS://`, the redirect to `https`
+   and a plain server answering TLS. ADR 0067's mutant "`https` refused
+   as `InvalidUrl`" has nothing left to catch; ADR 0067 has a dated note.
+8. **The write future gains a slot, and `ReadStep` an interest:** inside
+   the runtime; the builtins' signatures stay, so H18's "reads, writes and
+   close unchanged for std" holds.
+9. **Size:** the spec estimated 2,000 to 3,000 lines with their tests.
+   This plan's Tasks 1 to 3, the code, its tests, the certificates and
+   the manifests, add 3,630 lines and remove 173: `tls.rs` 1,847 (732 of
+   production and 1,115 of unit tests, against the spec's 500 to 800 and
+   700 to 1,000), `run_tests.rs` 562, the two goldens and their outputs
+   344, `net.rs` 298, `gen.sh` and the certificates 197, `std/http` 78,
+   and the CDLA text 61.
+
+**From the prototype,** where the spec proved wrong or was silent, each
+for the spec's dated amendment at plan time:
+1. **The TLS steps behind a trait object made by the handshake alone,**
+   within H18: `Sock::Tls(Box<dyn TlsSession>)`, boxed in `start_tls`
+   alone, in place of the spec's `Sock::Tls(Box<TlsSock>)` with `try_read`
+   and `try_write` calling the steps by name. Part 2 built the spec's
+   enum and found that every program that reads, writes or closes a socket
+   then linked `rustls`'s record layer, which the flag cannot drop while a
+   plain path names it: `http_client_api`, with no HTTPS in std yet, grew
+   from 6,712,272 bytes to 7,028,944 (+316,672; stripped +237,568), 376 of
+   `rustls`'s symbols in it. Behind the trait object only the handshake
+   names the steps: 6,727,152 bytes (stripped 734,280, against the flag's
+   726,088), 6 of `rustls`'s symbols left; hello world within 112 bytes.
+   The session stays in the socket table, and there is still one builtin.
+   This was decided in the prototype after part 2's figures, and is
+   recorded here for the user.
+2. **`handshake_step` on the trait:** the handshake's later polls reach
+   the session through the table as a trait object (`with_tls`,
+   `net.rs:277`), so the trait carries the handshake's steps too, beside
+   the read, the write and the close (`tls.rs:145-163`); a test-only
+   `conn_for_test` looks inside the session.
+3. **The dev-profile tables** (H31) in the workspace's `Cargo.toml`, which
+   the spec's §3.8 left alone: part 2 found the debug runtime's programs
+   nearly doubled by `rustls`'s debug info, part 4a measured four variants
+   (§11), and the user took the three crates without debug info.
+4. **`install_scripts.rs`'s `pack` copies the CDLA text** as
+   `release.yml`'s step does; the spec's cut named the step alone.
+5. **The harness's four servers and one ports file:** `TLS_SERVERS`
+   (`crates/nova-cli/tests/run_tests.rs:10425-10430`), the trusted server,
+   one speaking TLS 1.2 alone, one with the second CA's leaf and one with
+   the `example.test` leaf, all four started for each golden by
+   `https_golden` (`:10713`), their ports written in that order to one
+   file, `nova_<name>_ports.txt`, from which each golden reads the two it
+   uses. `https_golden` returns what the servers saw, and the tests assert
+   it: every connection served for `http_client_https`, and for
+   `http_client_https_failures` the client's alerts, `UnknownCA` and
+   `BadCertificate`, once a run. The servers shut their write side and
+   read to the end before they close, since a socket closed with bytes
+   unread resets its connection, which cut the client's reading short in
+   part 2; the failures golden's own servers hold a connection 15 s at
+   most. `https_golden` prints each run's time on standard error, to keep
+   or drop at plan time.
+6. **The goldens' lines beyond the spec's list,** in `http_client_https`:
+   `put`, a `PUT` with `authorization` and a body through `ClientRequest`;
+   `by its length`, a `content-length` body of its own beside the echo's;
+   and the echo's `auth` field, which shows `authorization` dropped from
+   `http` to `https` and kept on the TLS server's redirect to itself.
+7. **`https_with_a_bad_test_roots_file_is_tls` checks only the start of
+   the missing file's message,** up to `cannot read <path>: `, the
+   system's words after it differing by system; the file with no
+   certificate is checked whole.
+8. **`ms` 0 gives up at the first park,** where the spec said "at once";
+   the client never gives 0.
+9. **`stage_io_park` has seven production sites, not eight:** the
+   handshake's poll function stages whichever interest its step names, at
+   one site, and the TLS read's write park goes through `poll_read`'s and
+   `poll_read_timeout`'s own sites.
+10. **The unit tests' servers send no TLS 1.3 tickets where the client
+    writes a large body or closes:** a ticket the client has not read
+    makes its close a reset, which cut the server's reading short. And
+    the handshake's park test has its server wait 50 ms, a loopback server
+    having once answered within the first poll, leaving no park to
+    inspect.
+
+### 11. The figures
+
+Measured in the prototype on one Linux machine (x86_64, 4 cores, Rust
+1.97.0, `gcc` 13.3 as `cc`, `clang-18` 18.1.3, Node v22, no `wasm-opt`,
+no IPv6), on 2026-12-11 and 2026-12-12. Parts 4a and 4b each measured the
+base and the tip in one session, so compare figures within a session; the
+machine ran slower in part 4a's session than in part 3's.
+
+**The check cost, before and after** (H11), from part 4a: the base,
+`1a332917`, checked out beside the tip of parts 1 to 3, each figure
+measured in turn in one session, as ADR 0067 §11 measured 6.5a's:
+
+| Figure | Base | Tip | Change |
+|---|---|---|---|
+| S0's `nova check` of hello world, debug, median of 21 interleaved runs, two sets | 0.165 / 0.163 s | 0.164 / 0.164 s | -1% / +1%, within the spread |
+| the same, release | 0.055 / 0.054 s | 0.055 / 0.055 s | 0% / +2% |
+| N's check of hello world, median of 15 interleaved, two sets | 0.908 / 0.929 s | 0.928 / 0.940 s | +2.2% / +1.2% |
+| native std's code (lines neither blank nor `//`) | 7,235 | 7,249 | +14; `std/http` 1,533 to 1,547, of 3,524 to 3,555 lines |
+| `cargo test --workspace`, CI's three parts | 2,948 passed, 1 failed, 9 ignored; 475.9 s | 2,976, 1, 9; 499.6 s | +28 tests, +5.0%; the failure the IPv6 test, no IPv6 here |
+| `selfhost.rs`, four runs each, interleaved | 228.98, 232.73, 236.54, 234.20 s | 237.84, 236.31, 244.67, 240.93 s | medians 233.5 to 239.4 s, **+2.5%**; the pairs +1.5% to +3.9% (§13) |
+
+**The playground** (H33), from part 4b, after the `wasm32-unknown-unknown`
+target was installed, the base's tree beside the tip's, the page built by
+its `build.mjs` without `wasm-opt`: `nova_playground.wasm` 732,855 bytes
+gzipped (2,368,379 raw) at the base and 733,405 (2,370,437) at the tip,
++550 bytes, `std/http`'s text parsed for E0092's names; hello world's
+first compile, the median of ten fresh processes run in turn, 114.1 ms
+and 114.05 ms; the median of ten medians of five, 70.75 ms and 71.15 ms.
+The playground's graph reaches neither `ring` nor the runtime (the
+research's `cargo tree`).
+
+**`nova-bench-http`** (H32), from part 4b, by
+`docs/benchmarks/README.md`'s procedure (a release `nova`, the Cranelift
+backend, 200 connections, 30 s after a 5 s warm-up, loopback, the
+generator's `--self-test` ceiling first, 321,315 requests a second),
+against its server, which reads and writes through `std/http`'s
+`read_request` and `write_response` over `std/net`, the base's beside the
+tip's, a fresh server each round, four rounds:
+the base 50,154, 51,261, 49,037 and 50,211 requests a second, median
+50,182.8; the tip 50,601, 51,461, 50,901 and 51,184, median 51,042.7:
+**+1.7%**, each round +0.4% to +3.8%, errors 0 in every run. The servers
+were 8,300,200 and 6,444,368 bytes. So the third kind of entry costs a
+plain server's reads and writes nothing measurable.
+
+**What every program links,** from part 4a: each tree's release `nova`,
+built with its runtime embedded, building `--release` with `clang-18`, as
+an installed `nova` links a program:
+
+| Program | Base | Tip | Change |
+|---|---|---|---|
+| hello world | 8,270,848 B; stripped 1,918,344; `.text` 1,267,183 | 6,245,280; 365,408; 258,930 | **-2,025,568 (-24.5%)**; stripped -81% |
+| hello world, the tip's driver and the base's runtime | | 6,243,136; 365,408 | TLS in the runtime adds 2,144 bytes to it, none stripped |
+| `http_client_api` | 8,406,144; stripped 2,041,224 | 8,524,960; 2,225,240 | +118,816 (+1.4%); stripped +9.0%: `rustls` 985 symbols and 456,038 bytes, `rustls-webpki` 61,122, `rustls-pki-types` 33,538 added; 831 of `std`'s symbols and 279 of `ring`'s dropped, among others |
+| the release `nova` | 28,473,656 | 29,734,096 | +1,260,440 |
+| its gzipped runtime payload | 7,571,215 | 8,642,534 | +1,071,319 |
+| the nested release runtime build, three rounds | 2.88, 2.89, 2.21 s | 3.84, 4.11, 4.22 s | best of three 2.21 to 3.84 s |
+
+With the tip's driver and the base's runtime `http_client_api` does not
+link, `std/http` calling `nova_rt_net_tls_handshake_future`.
+
+**The link, step by step** (parts 1 to 3), each part's tree building with
+`nova build` and the release runtime from its own nested build, sizes in
+bytes, whole and stripped:
+
+| Step | hello world | `http_client_api` |
+|---|---|---|
+| the base (part 1) | 8,270,872; 1,918,344 | 8,431,712; 2,057,608 |
+| the flag (part 1) | 6,243,152; 365,408 | 6,712,272; 726,088 |
+| TLS in the runtime, the steps named (part 2) | 6,245,184; 365,408 | 7,028,944; 963,656 |
+| the steps behind the trait object (part 3) | 6,245,296; 365,408 | 6,727,152; 734,280 |
+| the client over HTTPS (part 3) | 6,245,296; 365,408 | 8,546,432; 2,237,528 |
+
+The two HTTPS goldens built so are 8,455,472 and 8,421,488 bytes. Hello
+world's link, best of five, with the release runtime and the debug one:
+117 and 207 ms at the base, 104 and 177 ms with the flag (part 1); 139
+and 377 ms with TLS in the runtime (part 2); with the debug runtime 357 ms
+as parts 2 and 3 left it and 259 ms with H31's tables (part 4a), 272 ms
+in part 4b's session. `http_client_api`'s: 124 and 214 ms at the base,
+110 and 194 ms with the flag. `gate.sh`'s program, with an embedded
+release runtime, was 8,270,904 bytes at the base and 6,243,192 with the
+flag (part 1).
+
+**The debug runtime** (the runtime `cargo test` and the Selfhost job
+link), from part 4a: hello world's `.debug_*` sections grew from 9.5 MB
+to 18.7 MB with TLS, `rustls` 2.91 MB of `.debug_info`, `rustls-webpki`
+0.43 MB, `nova_runtime` 0.29 MB more, `rustls-pki-types` 0.11 MB, and
+`.debug_str` 3.6 MB more; `ring`'s did not change, so no variant took
+`ring`. The variants, each on the tip, restored after:
+
+| Variant | hello world, debug runtime | S1 == S2 == S3 | hello's link, best of five |
+|---|---|---|---|
+| parts 2 and 3, all debug info | 19,416,848 | 21,275,608 | 357 ms |
+| `rustls` `debug = false` | 12,168,968 | 14,023,632 | 272 ms |
+| **the three crates `debug = false`** (H31) | **10,970,944** | **12,825,360** | **259 ms** |
+| `rustls` `debug = "line-tables-only"` | 13,796,344 | 15,646,696 | 291 ms |
+| the three `line-tables-only` | 12,905,512 | 14,760,176 | 281 ms |
+
+In every variant a backtrace named the runtime's own frames with file and
+line. For comparison: 13,728,992 bytes for hello world at the base, and
+10,179,992 with the flag alone (part 1). Part 4b checked H31's tables
+committed: the build recompiled nothing and warned of nothing, hello
+world 10,970,944 bytes, and a test's backtrace still named the runtime's
+frames with file and line.
+
+**The bootstrap and N's `.ll`,** with the debug runtime, from the clang
+command: S1 == S2 == S3 at 14,887,040 bytes at the base and 12,005,848
+with the flag (part 1), N's `.ll` 13,035,726 to 13,041,229 (+5,503, N's
+flag and `uname`); 21,408,152 with TLS (part 2), N's `.ll` 13,046,383
+(+5,154, N's seven entries and S0's new `declare`, which every `.ll`
+carries); 21,275,608 behind the trait object (part 3); in part 4a's
+session 14,887,112 at the base and 21,275,608 at the tip, in 60.96 and
+60.93 s; and with H31's tables **12,825,360**, N's `.ll` unchanged at
+13,046,383, in 85.09 s (part 4b).
+
+**The handshake on loopback** (part 2, `rustls` 0.23.45 on both sides,
+300 handshakes each, a test-only measuring module, since removed):
+
+| Handshake | Median | p10 to p90 | Parks |
+|---|---|---|---|
+| TLS 1.3, full, by address | 1,228 µs | 1,165 to 1,380 µs | 1 |
+| TLS 1.3, resumed, by name | 1,342 µs | 1,261 to 2,001 µs | 1 |
+| TLS 1.2, full, by address | 1,303 µs | 1,226 to 1,523 µs | 2 |
+| TLS 1.2, resumed, by name | 456 µs | 415 to 508 µs | 1 |
+
+A resumed TLS 1.3 handshake took no less time here than a full one; a
+resumed TLS 1.2 one took about a third of a full one's.
+
+**The words on 0.23.45** (part 2), each failure's text as the runtime
+reports it: `invalid peer certificate: UnknownIssuer`; `invalid peer
+certificate: certificate not valid for name "localhost"; certificate is
+only valid for DnsName("example.test")`; for an IP address the
+certificate does not name, `... certificate is only valid for
+DnsName("localhost"), IpAddress(127.0.0.1) or IpAddress(0::1)`; an expired
+leaf, `invalid peer certificate: certificate expired: verification time
+...`, the time of the check in it; one not yet valid, `certificate not
+valid yet: ...`, likewise; a CA as the leaf, `invalid peer certificate:
+Other(OtherError(CaUsedAsEndEntity))`; a leaf for client authentication
+alone, `invalid peer certificate: certificate does not allow extended key
+usage for server authentication, allows client authentication`; a plain
+HTTP server, `received corrupt message of type InvalidContentType`; an end
+after the ClientHello, the runtime's `the connection closed during the TLS
+handshake`; and an end after a body without `close_notify`, the runtime's
+`the connection closed without TLS close_notify`. Each handshake failure
+took 0 or 1 ms and at most one park. The goldens' and unit tests' words
+are the spec's, which the research read on 0.23.48: none differs.
+
+**The goldens** (part 3, three runs each; `nova run` / `nova build` /
+the binary / `nova run` under GC stress / `nova build --release` / its
+binary): `http_client_https` 0.70 to 0.76 / 0.96 to 1.05 / 0.12 to 0.13 /
+2.73 to 2.83 / 1.14 to 1.33 / 0.13 s; `http_client_https_failures` 0.80
+to 0.83 / 0.83 to 0.88 / 0.33 / 0.84 to 0.86 / 0.95 to 1.08 / 0.33 s,
+its silent server's 300 ms deadline among them. Neither nears 20 s under
+GC stress, so both keep it.
+
+**The suites:** `cargo test --workspace` with the debug runtime, 2,948
+passed, 1 failed and 9 ignored at the base in 399.9 s, and 2,949, 1, 9
+with the flag in 379.0 s (part 1, one run each); 2,972 with the runtime's
+TLS (part 2); 2,976 with the client (part 3). The release walk "164
+passed, 9 excluded" at the base and "164 passed, 11 excluded" from part 3
+on. `selfhost.rs` 73 passed and 3 ignored throughout. The suite's count
+grows by 28: 23 unit tests in `tls.rs` and 5 run tests.
+
+**Elsewhere at the tip** (part 4b, with H31's tables): `cargo test
+--workspace` 2,976 passed, 1 failed (the IPv6 test) and 9 ignored, in
+507.0 s; `selfhost.rs` 73 passed, 3 ignored, in 239.14 s;
+`s1_builds_the_golden_suite`, `n_build_answers_as_s0_does_with_clang`
+and `the_bootstrap_holds_s1_s2_s3` with `clang-18`, 3 passed; the release
+walk "164 passed, 11 excluded"; `cargo fmt`, both of CI's Clippy commands,
+CI's `wasm32` Clippy command, the playground's build and `nova fmt
+--check std examples selfhost` clean; the stability snapshots current,
+none changed; `Cargo.lock` as §8 has it.
+
+### 12. The mutants
+
+Each a throwaway edit, the named tests run, the tree restored and checked
+after each. Parts 1 to 3:
+
+| Mutant | Caught by |
+|---|---|
+| the flag left out of S0 (part 1's red, the base's `link_cc`) | `programs_are_linked_without_dead_code`: `cc`'s arguments end at `-lm` |
+| the flag left out of N alone (part 1) | `n_build_answers_as_s0_does_with_clang` (4 of 16 probes: the binaries differ), `s1_builds_the_golden_suite` (164 of 164 differ) and the bootstrap (S2 14,887,040 bytes, S1 12,005,800) |
+| a verifier that takes any certificate | `each_handshake_failure_has_its_status_and_words`, `without_the_test_roots_the_test_ca_is_an_unknown_issuer` (part 2); `http_client_https_failures_runs`, its first two lines `200` (part 3) |
+| the test roots for every peer | `a_loopback_peer_gets_the_test_roots_and_any_other_peer_the_bundled_roots`, `a_test_roots_file_that_cannot_be_used_names_the_variable_and_why` |
+| the test roots never used | 18 of the 23 unit tests (part 2); `http_client_https_runs`, every line `UnknownIssuer` (part 3) |
+| ALPN not set | four unit tests, the configuration's among them (part 2); `http_client_https_runs`, `alpn -` (part 3) |
+| TLS 1.3 alone | `a_tls_1_2_only_server_is_answered` (part 2); `http_client_https_runs`, its TLS 1.2 line `received fatal alert: ProtocolVersion` (part 3) |
+| a read that reads the socket before the session's plaintext | `two_reads_of_4_from_one_record_of_10_the_second_with_no_park` (parts 2 and 3) |
+| a read that does not flush first | `a_read_flushes_what_the_session_holds_before_it_reads`, at its read's 5 s deadline (parts 2 and 3) |
+| a write that queues on every poll | `a_large_write_to_a_server_that_reads_late_queues_each_byte_once` (parts 2 and 3) |
+| close without `close_notify` | `close_sends_close_notify_and_the_server_reads_a_clean_end` and three others (parts 2 and 3) |
+| a close that waits on the socket | **not at first:** `close_returns_at_once_against_a_server_that_never_reads` passed, writing until one write parked, the kernel making room again within microseconds; the test now writes until a write has stayed parked 200 ms, and catches it at its 20 s bound (parts 2 and 3) |
+| an end without `close_notify` read as the end of the stream | `bytes_before_an_end_without_close_notify_come_first`, `the_end_alone_is_invalid_data_in_the_runtimes_words` (parts 2 and 3); `http_client_https_runs`, "to the close, no close_notify: 200" (part 3) |
+| the handshake parked without its deadline | the by-address handshake test and `a_silent_server_times_the_handshake_out_never_before_its_deadline`, at their 20 s bound (part 2); `http_client_https_failures_runs`, "a silent server: Tls ... the connection closed during the TLS handshake bounded false", after its server's 15 s hold (part 3) |
+| the handshake's deadline floored to the millisecond | the by-address handshake test (its park's deadline before 10 s from its start) and the silent server's test: caught, so no slip is left to name as uncaught |
+| the handshake's status 6 read as `Tls` | `http_client_https_failures_runs`, "a silent server: Tls ... the TLS handshake took longer than its deadline" (part 3) |
+| a message built with `format!` in `tls.rs` | `no_tls_intrinsic_can_panic` |
+| no `catch_unwind` around the read step | `a_step_made_to_panic_is_a_tls_failure_and_its_entry_is_gone` (parts 2 and 3) |
+| `NetTlsHandshake` left out of S0's `STD_ONLY` | `the_net_builtins_are_std_only` |
+| N: `NetTlsHandshake` out of `BUILTIN_VARIANTS` | `the_selfhost_tests_pass` (N's count of runtime functions), and the resolution, HIR and MIR differentials |
+| N: out of `BUILTIN_NAMES` | the resolution, HIR and MIR differentials |
+| N: in `GLOBAL`, not `STD_ONLY` | the resolution, HIR and MIR differentials |
+| N: `typeck_call.nova`'s signature wrong | **none in part 2,** no std code calling the builtin yet; in part 3, with `hop_to`'s call, the HIR and MIR differentials, N's diagnostics on std |
+| N: out of `BUILTIN_LOWERING` | `the_selfhost_tests_pass` and the MIR differential |
+| N: out of `RT_FUNC_VARIANTS` | `the_selfhost_tests_pass` (three of N's tests) and the MIR differential |
+| N: `RT_FUNC_SIGNATURES`' entry wrong | `the_mir_dumps_agree_on_the_corpus_and_the_cases` |
+| `hop_to` skipping the handshake for `https` | `http_client_https_runs`: every line `BadResponse the response's head is malformed` |
+| `https` to `http` followed | `http_client_https_runs`: `Connect cannot connect to 127.0.0.1:1` |
+| `http` to `https` refused | `http_client_https_runs`: "from http to https: Tls ..." |
+| `LL_UNREACHABLE` keeping its entry once `hop_to` calls the builtin | `every_form_the_emitter_handles_occurs_in_the_compared_ll`: "occur, yet LL_UNREACHABLE lists them" |
+
+Part 2 ran 24 (16 of the runtime, the close that waits twice, one of S0's
+and seven of N's); part 3 ran 19, part 2's seven of the read, the write
+and the close again on the trait object, and twelve of the client's
+commit, seven of them part 2's again, at the goldens or, for N's
+signature, at the differentials. All are caught, but for
+the close that waits on its first run, caught once its test was tightened,
+and N's wrong signature, which has nothing to catch before std calls the
+builtin. The spec's last slip, the handshake's deadline floored to the
+millisecond, is caught.
+
+### 13. The Selfhost job's lines (H11, H15)
+
+The Selfhost job's lines are 80, 100 and 110 s on Linux, macOS and
+Windows (ADR 0067 §13). On `main`'s run at `1a332917` it took 60.59,
+89.41 and 72.62 s; on Sakeerin/nova#159's last run, 67.34, 115.84 and
+91.17 s, the macOS line crossed and accepted under 6.2's choice. Locally
+`selfhost.rs` grew **+2.5%** (§11's interleaved runs, the pairs +1.5% to
++3.9%), against 6.5a's +13.7%: 14 lines of `std/http` code and two
+client goldens join the corpus, and N's check of hello world grew +2.2%
+and +1.2%. Applied to `main`'s run at `1a332917`, +2.5% gives about 62,
+92 and 74 s, and the largest pair, +3.9%, 63, 93 and 75 s: each under its
+line, macOS by less than the 26 s between two runs of one tree, 89.41 s
+on `main` and 115.84 s on the pull request. By H15
+this pull request's CI settles it: if its Selfhost job crosses a line,
+the figures go to the user, 6.2's choice first, to accept the time,
+record it in the ledger and look again at `main`'s next run.
+
+### 14. What the prototype could not run, and what this pull request's CI runs first
+
+Every part ran on one Linux machine. Not run there, so first run by this
+pull request's CI:
+- **macOS:** `-Wl,-dead_strip`, for the first time, in the Test job (every
+  golden under `nova build`, `programs_are_linked_without_dead_code`), the
+  Selfhost job's N on the release runtime, Installed and Packaged nova's
+  `gate.sh` and the Release smoke test, whose `nova` is the first
+  installed macOS `nova` to link so; `select` under TLS. N's `uname` path
+  has no test there, N's builds running on Linux alone.
+- **Windows:** MSVC's link, unchanged, and whether `/OPT:REF` leaves
+  `rustls` out of a program that never calls the client, which `gate.sh`'s
+  size line shows; `WSAPoll` under TLS, in the unit tests and the
+  goldens; and the PEM files' line ends on a checkout that would give them
+  CR LF, which `*.pem text eol=lf` prevents and `rustls-pki-types`'
+  reader would skip anyway. `programs_are_linked_without_dead_code` is
+  Unix only.
+- **IPv6:** this machine has none; `::1` is held as a name alone, and
+  TLS over IPv6, and `<host>:<port>` with a bracketed host in a TLS
+  message, have never run.
+- **`localhost` resolving to `::1` first** on a runner whose test servers
+  listen on `127.0.0.1` alone: the goldens' `localhost` lines would then
+  find `::1` refused and connect to `127.0.0.1`, as the client tries
+  every address (ADR 0067 §5), and the handshake then sees a loopback
+  peer either way; here `localhost` is `127.0.0.1` alone, so that path is
+  untested.
+- **The Release workflow,** which runs on this pull request because it
+  changes `Cargo.toml`, `Cargo.lock` and two crates' manifests (H1): the
+  four targets built with TLS in the embedded runtime, the Linux `nova`
+  held to glibc 2.35, the archive packed with
+  `LICENSE-CDLA-PERMISSIVE-2.0`, and the smoke test with its size line on
+  the three runnable targets. Its figures are the pull request's, in its
+  body and its checks.
+- **The counts:** the Test job should count 28 tests more on Linux and
+  macOS and 27 on Windows, where `programs_are_linked_without_dead_code`
+  does not run; `selfhost.rs` keeps its count, the new cases being data;
+  the release walk reads "164 passed, 11 excluded"; and `index_complete`
+  counts 204 programs and 239 files. The plan writes each as its replay
+  finds it.
+- **The Selfhost job's lines** under H15 (§13).
+
+The figures of those first runs are the pull request's, not this
+record's: they are in its body and its checks.
+
+### 15. The rule
+
+A TLS session lives in the runtime's socket table under its stream's
+descriptor, made by the handshake alone and reached by the read, the
+write and the close through a trait object, so a program that never
+shakes hands links none of `rustls`. Every wait of the handshake carries
+the request's deadline, and no TLS step unwinds into a poll. Every native
+program is linked without the code it never reaches, in S0 and N alike.
+`rustls` and the roots move only with a record, by exact pins, and a
+dependency's debug info that the debug runtime's programs would carry is
+left out of dev builds. A test variable that changes what a program
+trusts is honoured for loopback peers alone and stays outside the
+promise. Every claim of a std module's `20-STDLIB.md` amendment is held
+by a golden line, a unit test or a run test, or named in its record as
+held in part or by none. The records name `main`'s commits only, by 8
+characters, and pull request numbers; no local path, no person's name or
+email, no model identifier.
+
+## Consequences
+
+- **6.5 is done** once this pull request merges: the client over HTTP and
+  HTTPS, and handlers that await (ADR 0067), its tests passing with no
+  internet, against servers the tests start, plain and with a checked-in
+  test certificate.
+- **6.6's threat model gains** the handshake (`rustls` over the poller,
+  its panics caught, its failures `Tls`), the roots (built in, and stale
+  in built programs), the test variable (loopback peers alone,
+  unpromised; misusing it needs code already running on the machine) and
+  the link (what a program carries, and what it no longer does).
+- **The roots go stale in built programs:** a program keeps the roots of
+  the `nova` that built it (`docs/stability.md:177-178`), and 1.0.9 to
+  1.0.12 alone removed nine. There is no system store, by H17; a program
+  rebuilt with a later `nova` gets that `nova`'s roots.
+- **6.6's licence check meets CDLA-Permissive-2.0,** its text already in
+  the release archive (H28).
+- **Every native program that does not use the client is smaller,**
+  hello world by about 2 MB with the release runtime; one that does
+  carries about 0.55 MB of `rustls`, `rustls-webpki` and
+  `rustls-pki-types`, and is about as large as before, `http_client_api`
+  +1.4%.
+- **H31's tables hold only where this workspace is the root,** `cargo
+  test` and CI: a dev build of the runtime from the packaged crates would
+  carry `rustls`'s debug info again.
+- **The Selfhost job** is settled by this pull request's CI under H15
+  (§13).
+- **The spec's §10 items are additions:** client certificates, roots a
+  program chooses, the system's store or verifier, revocation, pinning,
+  any way to skip verification; HTTP/2 and ALPN `h2`, keep-alive and
+  pools, a `Client` with settings; a TLS server, TLS streams in
+  `std/net`, TLS on WASM; proxies, `HTTPS_PROXY` and `CONNECT`; 0-RTT,
+  Encrypted Client Hello, a key log, post-quantum key exchange; FIPS;
+  IDN; and `NOVA_TEST_TLS_ROOTS` as a promise.
+- **Frozen at `1.0.0`:** nothing new: the API is 6.5a's, and `Tls` keeps
+  its place among the seventeen kinds, now meaning a failed TLS handshake
+  or a refused redirect from `https` to `http`.
+
+## References
+
+- Spec: `docs/superpowers/specs/2026-12-11-phase-6-5b-https-for-the-http-client-design.md`,
+  and the plan cut from this prototype,
+  `docs/superpowers/plans/2026-12-12-phase-6-5b-https-for-the-http-client.md`
+- `docs/phase-6-plan.md` §3 decisions 11 and 12, §4's 6.5, §6's risk 3
+- ADRs 0009 (the thread-local tables), 0013 (the poller), 0059 (N's link),
+  0060 (the bootstrap), 0062 (decision 12), 0064 (`docs/stability.md`),
+  0067 (the client over plain HTTP)
+- `nova-spec/20-STDLIB.md` §1 and §6; `nova-spec/14-CODEGEN.md` §10.3 and
+  §11
+- `rustls` 0.23.45, `rustls-pki-types` 1.15.1, `rustls-webpki` 0.103.15,
+  `webpki-roots` 1.0.12, `ring` 0.17.14; the Community Data License
+  Agreement, Permissive, Version 2.0
+- RFC 8446 (TLS 1.3), RFC 5246 (TLS 1.2), RFC 7301 (ALPN), RFC 6066 (SNI)
diff --git a/docs/phase-6-plan.md b/docs/phase-6-plan.md
index b4ee84c4..5b83716b 100644
--- a/docs/phase-6-plan.md
+++ b/docs/phase-6-plan.md
@@ -704,6 +704,47 @@ measured in the prototype on Linux on 2026-12-08.
 6.5b is next, on the user's word. This plan's `path:line`s stay
 `4fe11d55`'s.
 
+**Amended 2026-12-.. (6.5b, branch `claude/loving-archimedes-frtf5q-65b`,
+ADR 0068; spec
+`docs/superpowers/specs/2026-12-11-phase-6-5b-https-for-the-http-client-design.md`):**
+6.5 is done with 6.5b, on the user's H16 to H33. `std/http`'s client
+sends an `https` URL over TLS 1.3 or 1.2, by `rustls` 0.23.45 on `ring`
+in the runtime, the server's certificate checked against Mozilla's roots
+from `webpki-roots` 1.0.12, built in (H16, H17, H25); the TLS session is
+kept in the runtime's socket table under its stream's descriptor, made by
+one new runtime function, `net_tls_handshake`, in S0's and N's tables,
+within the request's one deadline (H9, H18); every handshake and
+certificate failure is `Tls` with `rustls`'s words, and a redirect from
+`https` to `http` is refused as `Tls` (H8, H22); a missing `close_notify`
+is an error only for a body read to the close (H23); resumption is
+`rustls`'s, ALPN `http/1.1`, and `close_notify` is sent without waiting
+(H24, H26, H27). The tests need no internet: TLS servers the tests start,
+and test certificates checked in, trusted through `NOVA_TEST_TLS_ROOTS`
+for loopback peers alone and outside the promise (H20, H21, H30). Every
+native program is now linked without the code it never reaches, in S0
+and N, N knowing macOS by `uname -s` (H19, H29), and the agreement for
+the roots, CDLA-Permissive-2.0, ships in the release archive (H28). No
+API changes. Decision 12's row for 6.5 (`:372`) named `webpki-roots`
+1.0.9; H16 took 1.0.12, nine roots fewer, `ureq`'s with it, and no
+package is added. Risk 3 (`:934-937`) is answered: TLS costs only the
+programs that use the client, hello world built with the release runtime
+falling from 8,270,848 to 6,245,280 bytes, and a program that uses the
+client carrying about 0.55 MB of TLS code; the test certificates last
+until 2126; the roots still go stale in built programs. **The check
+cost** (H11), the base and the tip measured side by side: S0's check of
+hello world unchanged, N's +2.2% and +1.2% (two sets), native std's code
+7,235 to 7,249 lines, the playground's compiler 732,855 to 733,405 bytes
+gzipped, the suite +5.0%, and `selfhost.rs` 233.5 s to 239.4 s (+2.5%,
+medians of four runs each, interleaved), which H15 leaves to the pull
+request's CI. `nova-bench-http`'s server, over `std/http`'s
+`read_request` and `write_response`, serves as many requests a second
+as before. The code and tests of this plan's Tasks 1 to 3 add 3,630
+lines and remove 173, against the spec's 2,000 to 3,000; ADR 0068
+records the spec's departures, the TLS steps behind a trait object
+made by the handshake alone among them, with the figures, each measured
+in the prototype on Linux on 2026-12-11 and 2026-12-12. This plan's
+`path:line`s stay `4fe11d55`'s.
+
 ### 6.6 — Hardening
 - **Goal:** what an auditor is handed, and checks that keep it true.
 - **Deliverables:** a threat model (`docs/security/`, name per spec):
diff --git a/nova-spec/00-MASTER-SPEC.md b/nova-spec/00-MASTER-SPEC.md
index 854d78fa..e05fe45e 100644
--- a/nova-spec/00-MASTER-SPEC.md
+++ b/nova-spec/00-MASTER-SPEC.md
@@ -1028,6 +1028,16 @@ which the server awaits under the request's deadline. A host name is
 looked up on a thread of the runtime's that touches no Nova object.
 HTTPS waits for 6.5b, with its own spec, by the user's H1.
 
+**Amended 2026-12-.. (branch `claude/loving-archimedes-frtf5q-65b`, ADR
+0068):** the plan's P9 has its client speak HTTPS
+(`docs/superpowers/specs/2026-12-11-phase-6-5b-https-for-the-http-client-design.md`):
+an `https` URL is sent over TLS 1.3 or 1.2 by `rustls` in the runtime,
+the server's certificate checked against Mozilla's root certificates from
+`webpki-roots`, which each program that uses the client carries; a
+redirect from `https` to `http` is refused, and no API changes. Every
+native program is now linked without the code it never reaches, so TLS
+costs only the programs that use the client.
+
 ---
 
 ## 4. Files in This Spec Bundle
````

- [ ] **Step 3: The day** (ruling (a), decision 55). `bash
  "$P/exec65b/redate.sh" records "$(date -u +%F)"`. Expected, `DAY` the
  commit's UTC day:

  ```
  redate: ADR 0068's Status (docs/adr/0068-https-for-the-http-client.md): DAY
  redate: the plan's 6.5b note (docs/phase-6-plan.md): DAY
  redate: the note in nova-spec/00-MASTER-SPEC.md (nova-spec/00-MASTER-SPEC.md): DAY
  redate: the note in docs/adr/0059-the-self-hosted-driver-build-and-check.md (docs/adr/0059-the-self-hosted-driver-build-and-check.md): DAY
  redate: the note in docs/adr/0060-the-bootstrap-gate-and-its-tolerances.md (docs/adr/0060-the-bootstrap-gate-and-its-tolerances.md): DAY
  redate: the note in docs/adr/0062-phase-6-scope.md (docs/adr/0062-phase-6-scope.md): DAY
  redate: the note in docs/adr/0067-the-http-client-and-handlers-that-await.md (docs/adr/0067-the-http-client-and-handlers-that-await.md): DAY
  redate: history in docs/adr/0068-https-for-the-http-client.md, /which the user approved on (DATE) with H28 to H30/: 2026-12-11
  redate: history in docs/adr/0068-https-for-the-http-client.md, /Linux machine on (DATE) and (DATE) and labelled/: 2026-12-11, 2026-12-12
  redate: history in docs/adr/0068-https-for-the-http-client.md, /\*\*Of (DATE)\*\* \(6\.5's brainstorm\)/: 2026-12-07
  redate: history in docs/adr/0068-https-for-the-http-client.md, /\*\*Of (DATE):\*\* \*\*H15\*\*/: 2026-12-08
  redate: history in docs/adr/0068-https-for-the-http-client.md, /\*\*Of (DATE),\*\* 6\.5b's brainstorm/: 2026-12-11
  redate: history in docs/adr/0068-https-for-the-http-client.md, /\*\*On the spec's draft, (DATE):\*\*/: 2026-12-11
  redate: history in docs/adr/0068-https-for-the-http-client.md, /\*\*Of (DATE),\*\* on part 4a's figures/: 2026-12-12
  redate: history in docs/adr/0068-https-for-the-http-client.md, /So the research of (DATE) measured/: 2026-12-11
  redate: history in docs/adr/0068-https-for-the-http-client.md, /36,500 days from (DATE), so\nuntil (DATE):/: 2026-12-12, 2126-11-18
  redate: history in docs/adr/0068-https-for-the-http-client.md, /valid from (DATE) to (DATE)\. The CAs'/: 2020-01-01, 2021-01-01
  redate: history in docs/adr/0068-https-for-the-http-client.md, /(DATE)'s, before the section's code block/: 2026-12-10
  redate: history in docs/adr/0068-https-for-the-http-client.md, /(DATE)'s: S0's and N's flag/: 2026-11-20
  redate: history in docs/adr/0068-https-for-the-http-client.md, /no IPv6\), on (DATE) and (DATE)\. Parts 4a/: 2026-12-11, 2026-12-12
  redate: history in docs/phase-6-plan.md, /in the prototype on Linux on (DATE) and (DATE)\. This plan's/: 2026-12-11, 2026-12-12
  redate: ok
  ```

  The block carries the placeholder `2026-12-..` in each of the seven
  places (decision 55); the command writes the execution's own day, and
  Step 4's `--check` reads each from its file.
- [ ] **Step 4: The checks.** Run, before the commit, each a command of
  its own (the fourth reads a day from a file and uses it in the same
  line; each tool call is a fresh shell):

  ```sh
  python3 -I "$P/exec65b/cites68.py" | tail -n 1
  python3 -I "$P/exec65b/recchk68.py" "$P/exec65b/msg-65b-t5.txt" | tail -n 2
  bash "$P/exec65b/redate.sh" --check records 2026-01-01 | tail -n 1; bash "$P/exec65b/redate.sh" --check records "$(date -u +%F)" | tail -n 1
  D4=$(sed -n 's/^\*\*Amended \([0-9-]*\) (branch `claude\/loving-archimedes-frtf5q-65b`, ADR$/\1/p' nova-spec/14-CODEGEN.md); echo "$D4"; bash "$P/exec65b/redate.sh" --check docs "$D4" | tail -n 1
  python3 -I "$P/exec65b/claims68.py" | tail -n 1; python3 -I "$P/exec65b/claims68.py" | grep -c '^ok in part\|^ok by none'
  bash .github/scripts/release-notes.sh Unreleased CHANGELOG.md > "$P/exec65b/t5-unreleased.txt"; echo "exit $? $(wc -l < "$P/exec65b/t5-unreleased.txt") lines"
  git show 50a3f890:CHANGELOG.md > "$P/exec65b/cl-base.md"
  diff <(bash .github/scripts/release-notes.sh 0.5.0 "$P/exec65b/cl-base.md") <(bash .github/scripts/release-notes.sh 0.5.0 CHANGELOG.md) && echo "0.5.0 unchanged $(bash .github/scripts/release-notes.sh 0.5.0 CHANGELOG.md | wc -l) lines"
  ```

  Expected: `cites: ok 72`; `recchk: 1207 lines read, 2 hex words, 7
  branch names (the records'), 2 pull request references, 2 names built,
  0 pending; files [...]`, the eight records, and `recchk: ok` (with the
  message, before the commit; after it, with `BASE68` Task 4's commit and
  no message, the same files give 1203; a record that does not differ,
  another file that does, or a date placeholder left, fails it);
  `redate: FAILED` (a wrong day) then `redate: ok`; Task 4's day and
  `redate: ok`; `claims: 26 held, 10 in part, 9 by none; ok` and `19`,
  ADR 0068's §9 naming each claim held in part or by none; `exit 0 177
  lines` (155 before: `### Added`'s and `### Changed`'s 6.5b entries,
  the section the next release's notes come from); `0.5.0 unchanged 627
  lines`: the Release workflow's `prepare` job writes this pull
  request's notes from the workspace's version, 0.5.0
  (`.github/workflows/release.yml:308` reads it from `Cargo.toml` and
  `:326` runs `release-notes.sh` on it, at `50a3f890`; `:312` and
  `:330` after Task 2's pack step), and this branch leaves that section
  as it was. **If the day turned
  since Step 3,** the third line's second `--check` prints `redate:
  FAILED` too, the seven places holding the day before: Step 3 runs
  again, as written, then this step, before Step 5. The two hex words are
  `1a332917` and `4fe11d55`, `main`'s commits the records cite; the two
  pull request references are ADR 0068's to #159. No build or test reads
  the records (decision 57): the suite does not run. The rehearsal ran
  these with every day 2026-12-12 and then 2026-12-13, and the replay on
  2026-12-13, Task 4's day too, line for line as here: Step 3's 22 lines
  with `DAY` 2026-12-13; this step's, `2026-12-13` the day read for Task
  4; and Step 5's `redate: ok`, `recchk: 1203 lines read, ...` and
  `recchk: ok`, and `9 files changed, 10 insertions(+), 10
  deletions(-)`. The mixed-day rehearsal turned the day after Step 3 and
  before the commit, and these steps' own commands set each right
  (decision 56).
- [ ] **Step 5: Commit.** `git add -A`; `git status --short` lists one `A`
  and seven `M`; `git commit -F "$P/exec65b/msg-65b-t5.txt"`; then `bash
  "$P/exec65b/redate.sh" --check records "$(TZ=UTC git log -1
  --date=format-local:%Y-%m-%d --format=%ad)" | tail -n 1` prints
  `redate: ok`, and `BASE68=HEAD~1 python3 -I
  "$P/exec65b/recchk68.py" | tail -n 1` prints `recchk: ok`. `git diff
  --stat c69161e0 HEAD -- . ':(exclude)docs/superpowers' | tail -n 1`
  prints `9 files changed, 10 insertions(+), 10 deletions(-)`: the dated
  lines alone, Task 4's three and this task's seven, in nine files.
  **If the day turned between Step 3 and the commit** (the first check
  prints `redate: FAILED`), the seven places take the commit's own day,
  which the amend keeps, and the commit is amended, before Task 6, each a
  command of its own:

  ```sh
  bash "$P/exec65b/redate.sh" records "$(TZ=UTC git log -1 --date=format-local:%Y-%m-%d --format=%ad)" | tail -n 1
  git add -A; git status --short
  git commit --amend -F "$P/exec65b/msg-65b-t5.txt"
  git status --short
  bash "$P/exec65b/redate.sh" --check records "$(TZ=UTC git log -1 --date=format-local:%Y-%m-%d --format=%ad)" | tail -n 1
  BASE68=HEAD~1 python3 -I "$P/exec65b/recchk68.py" | tail -n 1
  git diff --stat c69161e0 HEAD -- . ':(exclude)docs/superpowers' | tail -n 1
  ```

  Expected: `redate: ok`; seven `M` (ADR 0068 among them, now the
  commit's); the amended commit, its `Date:` the first commit's; nothing
  (a file the amend left out would be listed); `redate: ok`; `recchk:
  ok`; and `9 files changed, 10 insertions(+), 10 deletions(-)`.

### Task 6: Verification, the mutants, the review, the pull request and the merge

**Files:** none in the repository but the review's fixes (Step 8) and a
fix that this pull request's CI calls for (Step 10). Everything else
under `$P/exec65b/`.

- [ ] **Step 1: The mutants' script.** `mutants68.py`, the 30 mutants
  (decision 64, ruling (m)), each with its edits, its runs and the tests
  that must fail, and the runner that 6.5a split into `mutrun65.py`, in
  one script:

```sh
cat > "$P/exec65b/mutants68.py" <<'NOVA_65B_EOF'
#!/usr/bin/env python3
"""mutants68.py --list | --check | --precheck ID... | --precheck all | ID... | all:
the plan's 30 mutants (decision 64, M1 to M30, the 6.5b spec's §5 as the
prototype ran them, part 1's two and parts 2 and 3's runs; the main
session's ruling (m)), one script for what 6.5a's mutants65.py and
mutrun65.py did. Run from the repository's root, in the foreground, at the
tree's HEAD, one mutant at a time. An entry is

    (ID, what, edits, runs, expect)

edits: (path, old, new), `old` occurring exactly once in the file, else
nothing is written and the run stops. runs: (kind, filters), each kind a
command: "rt", run_tests and doc_test under CI=1 and NOVA_REQUIRE_NODE=1;
"lib", the libraries' tests; "sh", tests of selfhost.rs by exact name;
"s1", selfhost.rs's ignored tests by exact name under NOVA_REQUIRE_CLANG=1
with clang-18. expect: the exact set of failing tests, each `test NAME ...
FAILED` line of the runs, N's own tests' lines that the_selfhost_tests_pass
prints among them.

Each mutant: the tree checked clean; its edits made; `cargo build --locked
--workspace` and its runs' test executables built (the rebuild after
applying); its runs, each under a time limit, each in a process group of
its own, killed whole on the limit; its files restored with `git checkout
--`; the build and the executables again (the rebuild after restoring);
the tree checked clean. A runtime mutant that reaches the client runs the
runtime's unit tests and the golden that the prototype saw fail, and
expects both. `--list` prints how many there are; `--check` only checks
that each edit's old text occurs once; `--precheck` applies each mutant,
builds, checks that `nova check` of hello world prints its one line (so std
still type-checks), or, for N's files, that S0 checks N with no error or
warning, then restores and rebuilds. Results are appended to
$EXEC/mut/results.txt, each mutant's log in $EXEC/mut/ID.log ($EXEC is
$P/exec65b unless set); the disk is logged before each build and run in
$EXEC/logs/df.log, after TMPDIR is emptied, but only when its real path
lies inside $P's: an empty value, `/`, `/tmp`, $P itself or a path
outside it is refused, nothing is removed, and the mutant's log says so;
under 6,451 MiB the run stops. SIGTERM (an outer `timeout`) kills the
running command's group and restores the mutant's files before it exits."""
import os
import re
import signal
import subprocess
import sys
import time

LINK = "crates/nova-driver/src/link.rs"
DRIVER = "selfhost/src/driver.nova"
TLS = "crates/nova-runtime/src/tls.rs"
RES = "crates/nova-resolver/src/lib.rs"
H = "std/http/lib.nova"
BI = "selfhost/src/builtins.nova"
TC = "selfhost/src/typeck_call.nova"
LC = "selfhost/src/lower_call.nova"
MIR = "selfhost/src/mir.nova"
SELFHOST = "crates/nova-cli/tests/selfhost.rs"

T = "tls::tests::"
HTTPS, FAILURES = "http_client_https_runs", "http_client_https_failures_runs"
D_RES, D_HIR, D_MIR = ("the_resolution_dumps_agree_on_std_the_corpus_and_the_cases",
                       "the_hir_dumps_agree_on_std_the_corpus_and_the_cases",
                       "the_mir_dumps_agree_on_the_corpus_and_the_cases")
PASS = "the_selfhost_tests_pass"
N_RUN = [("sh", f"{D_RES} {D_HIR} {D_MIR} {PASS}")]
N_LOWERINGS = "the_lowerings_runtime_functions_are_named_as_s0_names_them"
LIB_TLS = ("lib", "tls::")

READ_FLUSH = ("        match flush(tls) {\n"
              "            Flushed::Done => {}\n"
              "            Flushed::Park(socket) => return ReadStep::WouldBlock(socket, Interest::Write),\n"
              "            Flushed::Failed(status) => return ReadStep::Done(status),\n"
              "        }\n")
READ_SOCKET = ("        match tls.conn.read_tls(&mut tls.tcp) {\n"
               "            Ok(_) => {}\n"
               "            Err(e) if e.kind() == ErrorKind::WouldBlock => {\n"
               "                return ReadStep::WouldBlock(raw_socket_of(&tls.tcp), Interest::Read);\n"
               "            }\n"
               "            Err(e) => return ReadStep::Done(fail(&e)),\n"
               "        }\n"
               "        if let Err(e) = tls.conn.process_new_packets() {\n"
               "            return ReadStep::Done(tls_failed(&e.to_string()));\n"
               "        }\n")
TAKES_ANY = (
    "\n#[derive(Debug)]\n"
    "struct TakesAny(Arc<rustls::crypto::CryptoProvider>);\n"
    "impl rustls::client::danger::ServerCertVerifier for TakesAny {\n"
    "    fn verify_server_cert(&self, _: &CertificateDer<'_>, _: &[CertificateDer<'_>], _: &ServerName<'_>, "
    "_: &[u8], _: rustls::pki_types::UnixTime) -> Result<rustls::client::danger::ServerCertVerified, "
    "rustls::Error> { Ok(rustls::client::danger::ServerCertVerified::assertion()) }\n"
    "    fn verify_tls12_signature(&self, m: &[u8], c: &CertificateDer<'_>, d: &rustls::DigitallySignedStruct) "
    "-> Result<rustls::client::danger::HandshakeSignatureValid, rustls::Error> { "
    "rustls::crypto::verify_tls12_signature(m, c, d, &self.0.signature_verification_algorithms) }\n"
    "    fn verify_tls13_signature(&self, m: &[u8], c: &CertificateDer<'_>, d: &rustls::DigitallySignedStruct) "
    "-> Result<rustls::client::danger::HandshakeSignatureValid, rustls::Error> { "
    "rustls::crypto::verify_tls13_signature(m, c, d, &self.0.signature_verification_algorithms) }\n"
    "    fn supported_verify_schemes(&self) -> Vec<rustls::SignatureScheme> { "
    "self.0.signature_verification_algorithms.supported_schemes() }\n"
    "}\n")
ALPN = '    config.alpn_protocols = vec![b"http/1.1".to_vec()];\n    Ok(Arc::new(config))'
CLOSE = "            self.conn.send_close_notify();\n            let _ = self.conn.write_tls(&mut self.tcp);"
EOF_ERR = ("            Err(e) if e.kind() == ErrorKind::UnexpectedEof => {\n"
           "                return ReadStep::Done(invalid_data(String::from(NO_CLOSE_NOTIFY)));\n"
           "            }")
READ_GUARD = ("        catch_unwind(AssertUnwindSafe(|| {\n"
              "            #[cfg(test)]\n"
              "            panic_if_asked_for_test();\n"
              "            read_steps(self, buf)\n"
              "        }))\n"
              "        .map_err(|_| Panicked)")
UNREACHABLE_ENTRY = ("    (\n"
                     '        "call @nova_rt_net_tls_handshake_future",\n'
                     '        "NetTlsHandshake: no std code calls it before the client\'s HTTPS",\n'
                     "    ),\n")

MUTANTS = [
    # The link (Task 1). The flag's place holds ld's default instead, so no variable goes unused.
    ("M1", "the flag left out of S0's link_cc (ld's default, --no-gc-sections, in its place)",
     [(LINK, '    } else {\n        "-Wl,--gc-sections"\n    };\n    let mut cmd = Command::new(cc);',
       '    } else {\n        "-Wl,--no-gc-sections"\n    };\n    let mut cmd = Command::new(cc);')],
     [("rt", "programs_are_linked_without_dead_code")], {"programs_are_linked_without_dead_code"}),
    ("M2", "the flag left out of N alone (ld's default, --no-gc-sections, in its place)",
     [(DRIVER, '    if system == "Darwin" { "-Wl,-dead_strip" } else { "-Wl,--gc-sections" }',
       '    if system == "Darwin" { "-Wl,-dead_strip" } else { "-Wl,--no-gc-sections" }')],
     [("s1", "n_build_answers_as_s0_does_with_clang s1_builds_the_golden_suite the_bootstrap_holds_s1_s2_s3")],
     {"n_build_answers_as_s0_does_with_clang", "s1_builds_the_golden_suite", "the_bootstrap_holds_s1_s2_s3"}),
    # The runtime (Task 2), and, where the prototype ran one, the golden it reaches (Task 3).
    ("M3", "a verifier that takes any certificate",
     [(TLS, ALPN, '    config.alpn_protocols = vec![b"http/1.1".to_vec()];\n'
       "    config.dangerous().set_certificate_verifier(Arc::new(TakesAny(Arc::new("
       "rustls::crypto::ring::default_provider()))));\n    Ok(Arc::new(config))"),
      (TLS, "/// A client configuration over `roots`", TAKES_ANY + "/// A client configuration over `roots`")],
     [LIB_TLS, ("rt", FAILURES)],
     {T + "each_handshake_failure_has_its_status_and_words",
      T + "without_the_test_roots_the_test_ca_is_an_unknown_issuer", FAILURES}),
    ("M4", "the test roots for every peer",
     [(TLS, "    if peer.is_loopback() {\n        LOOPBACK", "    if peer.is_loopback() || true {\n        LOOPBACK")],
     [LIB_TLS],
     {T + "a_loopback_peer_gets_the_test_roots_and_any_other_peer_the_bundled_roots",
      T + "a_test_roots_file_that_cannot_be_used_names_the_variable_and_why"}),
    ("M5", "the test roots never used",
     [(TLS, "        Some(path) => config_with(with_test_roots(&path)?),", "        Some(_path) => bundled_config(),")],
     [LIB_TLS, ("rt", HTTPS)],
     {T + n for n in [
         "a_large_write_to_a_server_that_reads_late_queues_each_byte_once",
         "a_handshake_on_what_is_not_a_plain_stream_is_socket_is_not_open",
         "a_loopback_peer_gets_the_test_roots_and_any_other_peer_the_bundled_roots",
         "a_handshake_by_name_sends_it_as_sni",
         "a_read_flushes_what_the_session_holds_before_it_reads",
         "a_second_handshake_to_the_same_server_is_resumed",
         "a_test_roots_file_that_cannot_be_used_names_the_variable_and_why",
         "a_step_made_to_panic_is_a_tls_failure_and_its_entry_is_gone",
         "a_tls_1_2_only_server_is_answered",
         "a_write_is_done_with_nothing_left_to_flush",
         "bytes_before_an_end_without_close_notify_come_first",
         "close_notify_and_then_the_end_is_an_empty_read",
         "close_returns_at_once_against_a_server_that_never_reads",
         "close_sends_close_notify_and_the_server_reads_a_clean_end",
         "the_end_alone_is_invalid_data_in_the_runtimes_words",
         "each_handshake_failure_has_its_status_and_words",
         "two_reads_of_4_from_one_record_of_10_the_second_with_no_park",
         "a_handshake_by_address_parks_on_one_interest_at_a_time_each_with_its_deadline"]} | {HTTPS}),
    ("M6", "ALPN not set",
     [(TLS, ALPN, "    Ok(Arc::new(config))")],
     [LIB_TLS, ("rt", HTTPS)],
     {T + "a_handshake_by_name_sends_it_as_sni", T + "a_tls_1_2_only_server_is_answered",
      T + "a_handshake_by_address_parks_on_one_interest_at_a_time_each_with_its_deadline",
      T + "the_configuration_is_built_once_a_thread", HTTPS}),
    ("M7", "TLS 1.3 alone",
     [(TLS, ".with_protocol_versions(rustls::ALL_VERSIONS)", ".with_protocol_versions(&[&rustls::version::TLS13])")],
     [LIB_TLS, ("rt", HTTPS)], {T + "a_tls_1_2_only_server_is_answered", HTTPS}),
    ("M8", "a read that reads the socket before the session's plaintext",
     [(TLS, "    loop {\n        match tls.conn.reader().read(buf.as_mut_slice()) {",
       "    loop {\n" + READ_FLUSH + READ_SOCKET + "        match tls.conn.reader().read(buf.as_mut_slice()) {")],
     [LIB_TLS], {T + "two_reads_of_4_from_one_record_of_10_the_second_with_no_park"}),
    ("M9", "a read that does not flush first",
     [(TLS, "            Err(e) => return ReadStep::Done(fail(&e)),\n        }\n" + READ_FLUSH
       + "        match tls.conn.read_tls(&mut tls.tcp) {",
       "            Err(e) => return ReadStep::Done(fail(&e)),\n        }\n"
       "        match tls.conn.read_tls(&mut tls.tcp) {")],
     [LIB_TLS], {T + "a_read_flushes_what_the_session_holds_before_it_reads"}),
    ("M10", "a write that queues on every poll",
     [(TLS, "    if *queued < 0 {", "    if *queued < 0 || true {")],
     [LIB_TLS], {T + "a_large_write_to_a_server_that_reads_late_queues_each_byte_once"}),
    ("M11", "close without close_notify",
     [(TLS, CLOSE, "            let _ = self.conn.write_tls(&mut self.tcp);")],
     [LIB_TLS],
     {T + "a_large_write_to_a_server_that_reads_late_queues_each_byte_once",
      T + "a_write_is_done_with_nothing_left_to_flush", T + "a_second_handshake_to_the_same_server_is_resumed",
      T + "close_sends_close_notify_and_the_server_reads_a_clean_end"}),
    ("M12", "a close that waits on the socket",
     [(TLS, CLOSE, "            self.conn.send_close_notify();\n            while self.conn.wants_write() {\n"
       "                let _ = self.conn.write_tls(&mut self.tcp);\n            }")],
     [LIB_TLS], {T + "close_returns_at_once_against_a_server_that_never_reads"}),
    ("M13", "an end without close_notify read as the end of the stream",
     [(TLS, EOF_ERR, "            Err(e) if e.kind() == ErrorKind::UnexpectedEof => {\n"
       "                stash(Slot::Buffer, crate::bytes::gc_bytes(&[]));\n"
       "                return ReadStep::Done(OK);\n            }")],
     [LIB_TLS, ("rt", HTTPS)],
     {T + "bytes_before_an_end_without_close_notify_come_first",
      T + "the_end_alone_is_invalid_data_in_the_runtimes_words", HTTPS}),
    ("M14", "the handshake parked without its deadline",
     [(TLS, "            stage_io_park(socket, interest, at);\n            Handshake::Pending",
       "            let _ = at;\n            stage_io_park(socket, interest, None);\n            Handshake::Pending")],
     [("lib", "tls::tests::a_handshake_by_address tls::tests::a_silent_server"), ("rt", FAILURES)],
     {T + "a_handshake_by_address_parks_on_one_interest_at_a_time_each_with_its_deadline",
      T + "a_silent_server_times_the_handshake_out_never_before_its_deadline", FAILURES}),
    ("M15", "the handshake's deadline floored to the millisecond",
     [(TLS, "    crate::time::now_nanos().saturating_add(ms.saturating_mul(1_000_000))",
       "    (crate::time::now_nanos() / 1_000_000 * 1_000_000).saturating_add(ms.saturating_mul(1_000_000))")],
     [LIB_TLS],
     {T + "a_handshake_by_address_parks_on_one_interest_at_a_time_each_with_its_deadline",
      T + "a_silent_server_times_the_handshake_out_never_before_its_deadline"}),
    ("M16", "a message built with format! in tls.rs",
     [(TLS, "fn invalid_data(message: String) -> i64 {\n    fail(",
       'fn invalid_data(message: String) -> i64 {\n    let message = format!("{message}");\n    fail(')],
     [LIB_TLS], {T + "no_tls_intrinsic_can_panic"}),
    ("M17", "no catch_unwind around the read step",
     [(TLS, READ_GUARD, "        Ok({\n            #[cfg(test)]\n            panic_if_asked_for_test();\n"
       "            read_steps(self, buf)\n        })")],
     [LIB_TLS], {T + "a_step_made_to_panic_is_a_tls_failure_and_its_entry_is_gone"}),
    # The tables (Task 2): S0's STD_ONLY, then N's seven.
    ("M18", "NetTlsHandshake out of S0's STD_ONLY",
     [(RES, "    pub const STD_ONLY: [Builtin; 103] = [", "    pub const STD_ONLY: [Builtin; 102] = ["),
      (RES, "        Builtin::HttpParseResponse,\n        Builtin::NetTlsHandshake,\n    ];",
       "        Builtin::HttpParseResponse,\n    ];")],
     [("lib", "the_net_builtins_are_std_only")], {"tests::the_net_builtins_are_std_only"}),
    ("M19", "NetTlsHandshake out of N's BUILTIN_VARIANTS",
     [(BI, '    "NetConnectTimeout",\n    "NetTlsHandshake",\n    "BytesLen",',
       '    "NetConnectTimeout",\n    "BytesLen",')],
     N_RUN, {PASS, D_RES, D_HIR, D_MIR, N_LOWERINGS}),
    ("M20", "net_tls_handshake out of N's BUILTIN_NAMES",
     [(BI, '    "net_tls_handshake",\n', "")], N_RUN, {D_RES, D_HIR, D_MIR}),
    ("M21", "NetTlsHandshake in N's GLOBAL, not its STD_ONLY",
     [(BI, 'pub const GLOBAL: [String] = ["Println", "Print", "EPrint", "EPrintln", "Panic"]',
       'pub const GLOBAL: [String] = ["Println", "Print", "EPrint", "EPrintln", "Panic", "NetTlsHandshake"]'),
      (BI, '    "HttpParseResponse",\n    "NetTlsHandshake",\n]', '    "HttpParseResponse",\n]')],
     N_RUN, {D_RES, D_HIR, D_MIR}),
    ("M22", "net_tls_handshake's signature wrong in N's typeck_call.nova",
     [(TC, '"NetTlsHandshake" => (Vec::from_array([TyInt, TyString, TyInt]), TyFuture(TyInt))',
       '"NetTlsHandshake" => (Vec::from_array([TyInt, TyInt, TyInt]), TyFuture(TyInt))')],
     N_RUN, {D_HIR, D_MIR}),
    ("M23", "NetTlsHandshake out of N's BUILTIN_LOWERING",
     [(LC, '    "NetTlsHandshake",\n', "")], N_RUN, {PASS, D_MIR, N_LOWERINGS}),
    ("M24", "NetTlsHandshake out of N's RT_FUNC_VARIANTS",
     [(MIR, '    "NetTlsHandshake",\n', "")], N_RUN,
     {PASS, D_MIR, N_LOWERINGS, "every_runtime_function_has_a_distinct_symbol_and_its_signatures_declaration",
      "a_generic_function_instantiated_twice_keeps_its_own_nodes"}),
    ("M25", "net_tls_handshake's RT_FUNC_SIGNATURES entry wrong in N's mir.nova",
     [(MIR, '("nova_rt_net_tls_handshake_future", "(I64, Ptr, I64) -> Ptr")',
       '("nova_rt_net_tls_handshake_future", "(I64, Ptr) -> Ptr")')],
     N_RUN, {D_MIR}),
    # The client (Task 3).
    ("M26", "hop_to skipping the handshake for https",
     [(H, '    if u.scheme == "https" {\n        let left = r.deadline_ms',
       '    if u.scheme == "never" {\n        let left = r.deadline_ms')],
     [("rt", HTTPS)], {HTTPS}),
    ("M27", "https to http followed",
     [(H, '    if from.scheme == "https" && u.scheme == "http" {\n'
          '        return Err(HttpError { kind: Tls, message: "a redirect from https to http is refused" })\n'
          "    }\n", "")],
     [("rt", HTTPS)], {HTTPS}),
    ("M28", "http to https refused",
     [(H, '    if from.scheme == "https" && u.scheme == "http" {',
       '    if u.scheme == "https" || (from.scheme == "https" && u.scheme == "http") {')],
     [("rt", HTTPS)], {HTTPS}),
    ("M29", "the handshake's status 6 read as Tls",
     [(H, "            if shook == 6 { return Err(too_late(r.deadline_ms)) }\n", "")],
     [("rt", FAILURES)], {FAILURES}),
    ("M30", "LL_UNREACHABLE keeping its entry once hop_to calls the builtin",
     [(SELFHOST, "const LL_UNREACHABLE: [(&str, &str); 7] = [\n",
       "const LL_UNREACHABLE: [(&str, &str); 8] = [\n" + UNREACHABLE_ENTRY)],
     [("sh", "every_form_the_emitter_handles_occurs_in_the_compared_ll")],
     {"every_form_the_emitter_handles_occurs_in_the_compared_ll"}),
]

P = os.environ.get("P", "")
EXEC = os.environ.get("EXEC", f"{P}/exec65b")
MUT = f"{EXEC}/mut"
TEST = "cargo test --locked --workspace --no-fail-fast"
BUILD = "cargo test --locked --workspace"
CLANG = "NOVA_REQUIRE_CLANG=1 NOVA_CLANG=clang-18"
RUN = {
    "rt": (f"CI=1 NOVA_REQUIRE_NODE=1 {TEST} --test run_tests --test doc_test -- ",
           f"{BUILD} --test run_tests --test doc_test --no-run"),
    "lib": (f"{TEST} --lib -- ", f"{BUILD} --lib --no-run"),
    "sh": (f"{TEST} --test selfhost -- --exact ", f"{BUILD} --test selfhost --no-run"),
    "s1": (f"{CLANG} {TEST} --test selfhost -- --ignored --exact ", f"{BUILD} --test selfhost --no-run"),
}
HELLO = "examples/01-hello-world/src/main.nova"
CHILD = []
EDITED = []


def on_term(signum, frame):
    """SIGTERM (an outer `timeout`): the running command's group killed, then
    SystemExit, so that the mutant's `finally` restores its files."""
    for c in CHILD:
        try:
            os.killpg(c.pid, signal.SIGKILL)
        except ProcessLookupError:
            pass
    raise SystemExit("terminated: the files restored, nova not rebuilt")


def sh(cmd, log, limit=400):
    with open(log, "a") as f:
        f.write(f"$ {cmd}\n")
        f.flush()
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


def write(texts):
    EDITED[:] = sorted(texts)
    for path, text in texts.items():
        open(path, "w", encoding="utf-8").write(text)


def restore():
    if EDITED:
        subprocess.run(["git", "checkout", "--", *EDITED], check=True)
        EDITED[:] = []


def precheck(mid, edits, log):
    write(edit(mid, edits))
    probe = None
    try:
        dfchk(f"precheck {mid}", log)
        ok = sh("cargo build --locked --workspace", log) == 0
        hello = subprocess.run(["target/debug/nova", "check", HELLO], capture_output=True, text=True, timeout=300)
        out = (hello.stdout + hello.stderr).strip()
        ok &= hello.returncode == 0 and out == f"ok: {HELLO}"
        probe = hello
        if any(p.startswith("selfhost/") for p, _, _ in edits):
            probe = subprocess.run(["target/debug/nova", "check", "selfhost/src/main.nova"],
                                   capture_output=True, text=True, timeout=300)
            ok &= probe.returncode == 0 and "error[" not in probe.stderr and "warning" not in probe.stderr
        with open(log, "a") as f:
            f.write(f"precheck: nova check hello: {out!r}; probe rc {probe.returncode}: "
                    f"{(probe.stdout + probe.stderr).strip()[:300]!r}\n")
    finally:
        restore()
    rebuilt = sh("cargo build --locked --workspace", log) == 0
    said = (probe.stdout + probe.stderr).strip()[:120] if probe else ""
    print(f"precheck {mid}: {'ok' if ok else 'FAILED'}; probe: {said!r}; "
          f"rebuilt {'ok' if rebuilt else 'FAILED'}; tree {'clean' if clean() else 'NOT CLEAN'}", flush=True)
    return ok and rebuilt and clean()


def main():
    table = {m[0]: m for m in MUTANTS}
    args = sys.argv[1:]
    if args == ["--list"]:
        print(f"{len(MUTANTS)} mutants")
        return
    if args == ["--check"]:
        for mid, _, edits, _, _ in MUTANTS:
            edit(mid, edits)
        print(f"mutants: the old text of each edit of the {len(MUTANTS)} mutants occurs once")
        return
    if not P:
        sys.exit("P is not set: source the env file first")
    signal.signal(signal.SIGTERM, on_term)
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
    if not ids or any(i not in table for i in ids):
        sys.exit("usage: mutants68.py --list | --check | --precheck ID... | --precheck all | ID... | all")
    res = open(f"{MUT}/results.txt", "a")
    for mid in ids:
        if not clean():
            sys.exit("the tree is not clean: stop")
        _, what, edits, runs, expect = table[mid]
        log = f"{MUT}/{mid}.log"
        open(log, "w").close()
        t = time.time()
        write(edit(mid, edits))
        try:
            start = os.path.getsize(log)
            if build(mid, runs, log, "after applying"):
                for kind, filters in runs:
                    dfchk(f"mutant {mid}, before its {kind} run", log)
                    sh(RUN[kind][0] + filters, log)
                out = open(log).read()[start:]
                failed = set(re.findall(r"^test (\S+) \.\.\. FAILED$", out, re.M))
                if "[exit timeout" in out:
                    failed.add("(a run's time limit)")
            else:
                failed = {"(the build)"}
        finally:
            restore()
        rebuilt = build(mid, runs, log, "after restoring")
        verdict = "caught, as expected" if failed == set(expect) else "CAUGHT OTHERWISE" if failed else "SURVIVES"
        if failed != set(expect):
            verdict += f" (missing {sorted(set(expect) - failed)}, extra {sorted(failed - set(expect))})"
        tree = "clean" if clean() else "NOT CLEAN"
        line = (f"{mid} {what}: {verdict}; failed: {sorted(failed)}; {time.time() - t:.0f}s; "
                f"rebuilt: {'ok' if rebuilt else 'FAILED'}; tree {tree}")
        print(line, flush=True)
        res.write(line + "\n")
        res.flush()
        if tree != "clean" or not rebuilt:
            sys.exit("stop")


main()
NOVA_65B_EOF
```

  Then, each a command of its own: `python3 -I -m py_compile
  "$P/exec65b/mutants68.py"; echo "exit $?"`, `python3 -I
  "$P/exec65b/mutants68.py" --list` and `python3 -I
  "$P/exec65b/mutants68.py" --check`. Expected: `exit 0`; `30 mutants`;
  `mutants: the old text of each edit of the 30 mutants occurs once` (as
  at the split's `c69161e0`, where this plan's draft checked it).
- [ ] **Step 2: The suite, as CI's jobs run it.** With `export
  RUST_BACKTRACE=1` after the env file in each tool call of this step, as
  in Steps 3 and 4 (Global Constraints): the build (the disk check,
  `cargo build --locked --workspace`, `cargo test --locked --workspace
  --no-run`, each a command of its own), then `S` in three runs (prefix
  `s6`), with this step's labels. Expected: each `Finished`, no warning;
  `1370 1 8`, `2 0 0` and `1604 0 1` (136.8, 1.4 and 244.6 s, the
  replay's on this machine): `2976 1 9 117`, as at Task 3; `grep -c
  'Running tests/selfhost.rs'` `0`; the IPv6 test the one failure, its
  output now holding a `stack backtrace`. Then `cleantmp`.
- [ ] **Step 3: `selfhost.rs`, fmt and Clippy.** With `export
  RUST_BACKTRACE=1` after the env file in each tool call of this step, as
  CI's Selfhost job runs `selfhost.rs` (Global Constraints): `SH >
  "$P/exec65b/sh-6.txt" 2>&1` with its build, as the Conventions' block
  writes it, with this step's labels; then Task 1, Step 4's checks but its
  first, with this step's labels. Then the Playground job's wasm32 Clippy
  (decision 58), as `ci.yml` writes it, on the local stable, whose wasm32
  target H33 installed (`-p` as for `PGW`, Global Constraints), each a
  command of its own:

  ```sh
  dfchk "Task 6 Step 3, before the wasm32 clippy"
  cargo clippy --locked -p nova-playground --target wasm32-unknown-unknown -- -D warnings > "$P/exec65b/clippy-wasm32.txt" 2>&1; echo "exit $?"; grep -c '^warning\|^error' "$P/exec65b/clippy-wasm32.txt"; tail -n 1 "$P/exec65b/clippy-wasm32.txt"
  ```

  Expected: `SH` `73 passed; 0 failed; 3 ignored`, `finished in` about
  190 s (190.58 s in the second replay, as written here; 177.19 s in the
  first, under `RUST_BACKTRACE=0`; 164.4 to 261.02 s in the prototype's
  sessions and the replay's: decision 50); `cargo fmt` and `nova fmt`
  print nothing; both Clippy commands `Finished`, no warning; the lock's
  `aa688d5a...`; `0` (no `.snap.new`); the wasm32 Clippy `exit 0`, `0`
  and `Finished` (2.44 s in the second replay, 9.37 s in the first). The
  second replay read 32,788 MiB before `SH` and 32,698 right after it.
- [ ] **Step 4: Rust 1.78, the manifests, `clang-18`, the playground and
  the Browser job's two.** With `export RUST_BACKTRACE=1` after the env
  file in each tool call of this step, as CI's jobs run the `clang-18`
  command, the release walk and the goldens (Global Constraints), each a
  command of its own:

  ```sh
  dfchk "Task 6 Step 4, before the Rust 1.78 check"
  RUSTUP_TOOLCHAIN=1.78 RUSTFLAGS="-D warnings" CARGO_TARGET_DIR="$P/exec65b/msrv-target" cargo check --locked --workspace --offline > "$P/exec65b/msrv.txt" 2>&1; echo "exit $?"; grep -c '^warning' "$P/exec65b/msrv.txt"; tail -n 1 "$P/exec65b/msrv.txt"
  rm -rf "${P:?}/exec65b/msrv-target"
  dfchk "Task 6 Step 4, after msrv-target removed"
  git diff --stat 50a3f890 HEAD -- Cargo.lock '*Cargo.toml' | tail -n 1
  git diff 50a3f890 HEAD -- Cargo.lock | grep '^[-+][^-+]'
  git diff --name-only 50a3f890 HEAD -- .github crates/nova-cli/build.rs crates/nova-cli/build_support.rs crates/nova-runtime/build.rs tools
  sha256sum Cargo.lock
  cleantmp; dfchk "Task 6 Step 4, before the clang-18 command"
  NOVA_REQUIRE_CLANG=1 NOVA_CLANG=clang-18 cargo test --locked --workspace --all-features --no-fail-fast --test selfhost -- --ignored --exact --nocapture s1_builds_the_golden_suite n_build_answers_as_s0_does_with_clang the_bootstrap_holds_s1_s2_s3 > "$P/exec65b/clang-6.txt" 2>&1; echo "exit $?"
  grep -E '^test result|^s1 golden|^bootstrap: S1' "$P/exec65b/clang-6.txt"
  dfchk "Task 6 Step 4, right after the clang-18 command"
  cleantmp; dfchk "Task 6 Step 4, before the release walk"
  NOVA_REQUIRE_CLANG=1 NOVA_CLANG=clang-18 S --test run_tests -- release_golden_suite --nocapture > "$P/exec65b/release-6.txt" 2>&1; echo "exit $?"; grep 'release golden' "$P/exec65b/release-6.txt"
  cleantmp; dfchk "Task 6 Step 4, before the goldens with --release"
  NOVA_REQUIRE_CLANG=1 NOVA_CLANG=clang-18 S --test run_tests -- --exact http_client_https_runs http_client_https_failures_runs > "$P/exec65b/goldens-6.txt" 2>&1; echo "exit $?"; grep '^test result' "$P/exec65b/goldens-6.txt"
  dfchk "Task 6 Step 4, before the playground"
  PGW
  W=target/wasm32-unknown-unknown/playground/nova_playground.wasm; echo "raw $(stat -c %s "$W")"
  rm -rf "${P:?}/exec65b/page"; node tools/playground/build.mjs target/wasm32-unknown-unknown/playground/nova_playground.wasm "$P/exec65b/page" > "$P/exec65b/pg-build.txt" 2>&1; echo "exit $?"; cat "$P/exec65b/pg-build.txt"
  node tests/playground/node.mjs "$P/exec65b/page" > "$P/exec65b/pg-node.txt" 2>&1; echo "exit $?"; cat "$P/exec65b/pg-node.txt"
  dfchk "Task 6 Step 4, before the Chromium tests"
  PLAYWRIGHT_BROWSERS_PATH="${PLAYWRIGHT_BROWSERS_PATH:-/opt/pw-browsers}" timeout 300 node tests/browser/playground.mjs "$P/exec65b/page" /opt/node-tools > "$P/exec65b/pg-browser.txt" 2>&1; echo "exit $?"; cat "$P/exec65b/pg-browser.txt"
  cleantmp; PLAYWRIGHT_BROWSERS_PATH="${PLAYWRIGHT_BROWSERS_PATH:-/opt/pw-browsers}" timeout 300 node tests/browser/blog.mjs target/debug/nova "$TMPDIR/blog" /opt/node-tools > "$P/exec65b/blog.txt" 2>&1; echo "exit $?"; tail -n 1 "$P/exec65b/blog.txt" | cut -c1-120
  PLAYWRIGHT_BROWSERS_PATH="${PLAYWRIGHT_BROWSERS_PATH:-/opt/pw-browsers}" timeout 300 node tests/browser/ssr.mjs target/debug/nova "$TMPDIR/ssr" /opt/node-tools > "$P/exec65b/ssr.txt" 2>&1; echo "exit $?"; grep -m 1 'Route is already handled\|ssr:' "$P/exec65b/ssr.txt"
  for pid in $(pgrep -f "$TMPDIR/ssr/ssr-app/target/debug/ssr-app-server"); do kill "$pid"; timeout 10 tail --pid="$pid" -f /dev/null; done; ps -eo stat=,comm= | grep -v '^ *Z' | grep -c 'chrome\|ssr-app-server'
  rm -rf "${P:?}/exec65b/page"; cleantmp; dfchk "Task 6 Step 4, right after the browser tests"
  dfchk "Task 6 Step 4, before the cargo build"
  cargo build --locked --workspace
  ```

  Expected: every reading at least 6,451 MiB; Rust 1.78's check `exit 0`,
  `0` and `Finished` (ruling (j), decision 58: 26.32 s offline in the
  second replay, 37.09 s in the first; 19 s at the split, 28 s online at
  part 3's tip; its own target directory, removed after); if it cannot read the
  index offline (`no matching package
  named ...`), that line stops there, the ledger says so, the pull
  request's body says CI's MSRV job settles it (Step 9), and no step goes
  online; then `4 files changed, 48 insertions(+), 2 deletions(-)` (the
  workspace's `Cargo.toml` 21 insertions, `nova-runtime`'s 14,
  `nova-cli`'s 8, the lock 5 insertions and 2 deletions) and exactly
  these seven lock lines, the Tech Stack's:

  ```
  + "rustls",
  + "rustls",
  + "webpki-roots",
  -version = "1.0.9"
  +version = "1.0.12"
  -checksum = "7dcd9d09a39985f5344844e66b0c530a33843579125f23e21e9f0f220850f22a"
  +checksum = "7265c9301c16a8711c992c2d8da90ee77ef54b1ed51482d6dfeb00dc756b1297"
  ```

  then `.github/scripts/gate.sh` and `.github/workflows/release.yml`, the
  two lines the Release workflow's paths name with the manifests and the
  lock (decision 62); the lock's
  `aa688d5a602a1804590a8ac52d4ee6f3c834f887ea1fd47aaeff4b7cdad5afd2`;
  `exit 0`, `test result: ok. 3 passed`, `s1 golden: 164 passed, 11
  excluded, ...` and `bootstrap: S1 == S2 == S3, 12825376 bytes each; N's
  .ll the same from S0, S1 and S2, 13046383 bytes` (the debug runtime;
  CI's job links the release one, a size recorded, not expected); `exit
  0` and `release golden: 164 passed, 11 excluded, ...`; `exit 0` and
  `test result: ok. 2 passed`; `PGW` `Finished`; `raw 2370437` (part 4b's
  tip, whose playground inputs are this tree's); the page, without
  `wasm-opt` (binaryen is not here), `exit 0`, `the playground's page in
  …/exec65b/page: 8 files, 9 examples` and `nova_playground.wasm:
  2,370,437 bytes raw; wasm-opt not run; 733,405 bytes gzipped (zlib level
  9), the limit 5,000,000` (part 4b's; `1a332917`'s 2,368,379 and
  732,855, +2,058 and +550, `std/http`'s text); the Node test, `exit 0`
  and its one line, `playground (Node v22.23.5): loaded in …`, with
  `depth: 42 kinds, 15 ran right at 128, all P0002 at 129`; the Chromium
  test, `exit 0` and its six lines: `the compiler ready … ms after
  navigation; hello world's first compile … ms` (under 2,000), `depth in
  the worker: 84 cases, no throw, 15 kinds ran right at 128, all P0002 at
  129`, the loop stopped by Stop and by the limit, the cap on printing,
  the page without its compiler saying so, and `102 Runs, 8 requests, all
  for the page's files`; `blog.mjs` `exit 0` and its `blog: every page
  hydrates in place ...` line, its server linked with the flag; `ssr.mjs`
  `exit 1` and `route.continue: Route is already handled!` (decision 67:
  the installed Playwright's, at 6.5a's base too; CI's pinned 1.56.1
  decides), then `0` once its leftover server is stopped and has ended
  (the line waits up to 10 s for each, about 2 s in the second replay; a
  zombie is left out; the count reads the processes' names, `comm`, so
  that it cannot count the shell whose command line holds it: decision
  50); and `Finished`, so that `target/debug/nova` is `cargo build`'s
  again after the `--all-features` build (the second replay's compiled
  `nova-playground` first, 0.59 s). **A count above `0`** is every
  process so named on this machine, not this plan's alone: it may be
  another's browser. List them into the ledger, each with its id, its
  state and its command line (a `Z` among them is not counted):

  ```sh
  pgrep -d, 'chrome|ssr-app-server' | xargs -r ps -o pid=,stat=,args= -p
  ```

  Only a server whose path in that list lies under `$P/exec65b/` is this
  plan's: it is stopped by that path and waited for, as the line above
  stops `ssr-app-server`, and the count runs again. Nothing else is
  stopped, whoever started it (Global Constraints): the ledger names it,
  and the main session decides whether the step goes on. Neither
  replay's count needed this listing (decision 50). If Task 0, Step 2
  found no Chromium where `PLAYWRIGHT_BROWSERS_PATH` points, or a test
  stops because Playwright finds no browser there, the browser tests are
  not run here: the ledger says so, CI's jobs alone run them, and the pull
  request's body says so (Step 9). The check cost is not measured again
  (ruling (k), decision 65). The figures go in the ledger. The second
  replay (2026-12-13, at `37b4dc11`, after decision 50's fixes) ran Steps
  3 and 4 as written here and printed each line as they give it, but the
  count: as then written, it stopped the server and counted at once, and
  printed `1`, the server not yet ended (none was listed a moment
  later); the line now waits, and so printed `0` against a server
  `ssr.mjs` had left, the count alone having printed `1` before the stop
  (decision 50). No test run of these two steps compiled anything (each
  log began `Finished`, the release walk's among them); `PGW` compiled
  seven crates (6.81 s), the last `cargo build` `nova-playground` (0.59
  s), and the wasm32 Clippy checked seven (2.44 s); Rust 1.78's check took 157 crates,
  `rustls` 0.23.45, `webpki-roots` 1.0.12 and `zeroize` 1.8.2 among them,
  the index read offline and no `1.78.0` toolchain made, its target 297
  MiB, in 26.32 s; the `clang-18` command 106.54 s, with `bootstrap: S1
  by S0 14.84 s`; the release walk 30.58 s; the goldens 6.45 s; Node's
  line `loaded in 7.3 ms, ... hello 87.5 ms, ... 3974.4 ms in all`;
  Chromium's `the compiler ready 92 ms after navigation; hello world's
  first compile 119.0 ms` and `102 Runs, 8 requests, all for the page's
  files; 28319 ms in all`; `blog.mjs` 8 s; `ssr.mjs` `exit 1` in 2 s. It
  read 32,698 to 32,788 MiB through Step 4. The first replay (the same
  day, Steps 3 and 4 under the env file's `RUST_BACKTRACE=0`, the count
  then by the command lines, `args`) printed the same lines but the
  count's, `1` (the tool's own shell, whose command line held the
  server's path) and `0` run alone, `pgrep` finding no server; it took
  the wasm32 Clippy 9.37 s (11 crates), Rust 1.78's check 37.09 s, the
  `clang-18` command 103.3 s (`S1 by S0 15.49 s`), the release walk
  31.9 s, the goldens 7.3 s, `PGW` 11.97 s, Node's hello 89.8 ms,
  Chromium's 112 ms and 111.1 ms in 29.0 s, `blog.mjs` 8.3 s and
  `ssr.mjs` 2.0 s; it read 32,971 MiB before each of `S`'s runs, 30,750
  right after the third, the lowest of Task 6, 32,881 right after `SH`,
  and 32,881 to 32,971 through Step 4.
- [ ] **Step 5: The mutants** (decision 64), on the committed tree, one a
  command, each its own tool call under `timeout 590` (Conventions):
  `mutants68.py` checks the tree clean before and after each mutant,
  rebuilds after applying and after restoring, checks the disk before
  each build and run, after emptying `TMPDIR` only if it lies inside `$P`
  (Global Constraints), and stops under 6,451 MiB; a killed command is
  restored as the Conventions say. For each `N` from 1 to 30, in order:

  ```sh
  timeout 590 python3 -I "$P/exec65b/mutants68.py" MN; git status --short; dfchk "Task 6 Step 5, right after MN"
  ```

  (`M1`, then `M2`, ..., `M30`, each written out in its own call). Then:

  ```sh
  last() { awk '{last[$1] = $0} END {for (k in last) print last[k]}' "$P/exec65b/mut/results.txt" | grep -c -- "$1"; }; echo "$(last 'caught, as expected') $(awk '{print $1}' "$P/exec65b/mut/results.txt" | sort -u | wc -l)"
  ```

  Expected: each mutant's line ends `rebuilt: ok; tree clean`, its verdict
  `caught, as expected`; nothing from `git status --short`; each reading
  at least 6,451 MiB; then `30 30`. A mutant `CAUGHT OTHERWISE` or
  `SURVIVES` is recorded in the ledger with its failing set and goes to
  the user; nothing is changed to make it pass. The expected sets are the
  prototype's (parts 1 to 3), taken at the last commit, where a runtime
  mutant runs the unit tests and the golden it reaches; M19 to M25's are
  part 2's, before `hop_to` called the builtin, and M22's part 3's. Then
  the build, each a command of its own: `dfchk "Task 6 Step 5, the last
  build"`, `cargo build --locked --workspace`, `cargo test --locked
  --workspace --no-run` and `git status --short`, which prints nothing.
  The mutants, each with what it changes, its runs (`lib`: the libraries'
  tests; `rt`: `run_tests` and `doc_test` under `CI=1` and
  `NOVA_REQUIRE_NODE=1`; `sh`: `selfhost.rs` by exact name; `s1`:
  `selfhost.rs`' ignored tests by exact name under `clang-18`), and what
  must fail, exactly; `tls::` is the 23 unit tests, and `T::` names
  `tls::tests::`:
  - **M1**, the flag left out of S0's `link_cc` (`link.rs`: ld's default,
    `-Wl,--no-gc-sections`, in `-Wl,--gc-sections`' place); `rt`
    `programs_are_linked_without_dead_code`; fails: that test.
  - **M2**, the flag left out of N alone (`driver.nova`'s
    `dead_code_flag`, the same); `s1` `n_build_answers_as_s0_does_with_clang
    s1_builds_the_golden_suite the_bootstrap_holds_s1_s2_s3`; fails: all
    three.
  - **M3**, a verifier that takes any certificate (`tls.rs`: a
    `ServerCertVerifier` that accepts, set on the configuration); `lib`
    `tls::` and `rt` `http_client_https_failures_runs`; fails:
    `T::each_handshake_failure_has_its_status_and_words`,
    `T::without_the_test_roots_the_test_ca_is_an_unknown_issuer`,
    `http_client_https_failures_runs`.
  - **M4**, the test roots for every peer (`config_for`'s `||
    true`); `lib` `tls::`; fails:
    `T::a_loopback_peer_gets_the_test_roots_and_any_other_peer_the_bundled_roots`,
    `T::a_test_roots_file_that_cannot_be_used_names_the_variable_and_why`.
  - **M5**, the test roots never used (`loopback_config` gives the
    bundled one); `lib` `tls::` and `rt` `http_client_https_runs`; fails:
    18 unit tests, all but `no_tls_intrinsic_can_panic`,
    `a_host_is_a_name_or_an_address_and_a_bad_one_is_invalid_dns_name`,
    `a_silent_server_times_the_handshake_out_never_before_its_deadline`,
    `the_configuration_is_built_once_a_thread` and
    `without_the_test_roots_the_test_ca_is_an_unknown_issuer`, and
    `http_client_https_runs`.
  - **M6**, ALPN not set; `lib` `tls::` and `rt` `http_client_https_runs`;
    fails: `T::a_handshake_by_name_sends_it_as_sni`,
    `T::a_tls_1_2_only_server_is_answered`,
    `T::a_handshake_by_address_parks_on_one_interest_at_a_time_each_with_its_deadline`,
    `T::the_configuration_is_built_once_a_thread`,
    `http_client_https_runs`.
  - **M7**, TLS 1.3 alone; `lib` `tls::` and `rt`
    `http_client_https_runs`; fails: `T::a_tls_1_2_only_server_is_answered`,
    `http_client_https_runs`.
  - **M8**, a read that reads the socket before the session's plaintext;
    `lib` `tls::`; fails:
    `T::two_reads_of_4_from_one_record_of_10_the_second_with_no_park`.
  - **M9**, a read that does not flush first; `lib` `tls::`; fails:
    `T::a_read_flushes_what_the_session_holds_before_it_reads`, at its
    read's 5 s deadline.
  - **M10**, a write that queues on every poll; `lib` `tls::`; fails:
    `T::a_large_write_to_a_server_that_reads_late_queues_each_byte_once`.
  - **M11**, close without `close_notify`; `lib` `tls::`; fails:
    `T::a_large_write_to_a_server_that_reads_late_queues_each_byte_once`,
    `T::a_write_is_done_with_nothing_left_to_flush`,
    `T::a_second_handshake_to_the_same_server_is_resumed`,
    `T::close_sends_close_notify_and_the_server_reads_a_clean_end`.
  - **M12**, a close that waits on the socket; `lib` `tls::`; fails:
    `T::close_returns_at_once_against_a_server_that_never_reads`, at its
    20 s bound.
  - **M13**, an end without `close_notify` read as the end of the
    stream; `lib` `tls::` and `rt` `http_client_https_runs`; fails:
    `T::bytes_before_an_end_without_close_notify_come_first`,
    `T::the_end_alone_is_invalid_data_in_the_runtimes_words`,
    `http_client_https_runs`.
  - **M14**, the handshake parked without its deadline; `lib`
    `tls::tests::a_handshake_by_address tls::tests::a_silent_server` and
    `rt` `http_client_https_failures_runs`; fails:
    `T::a_handshake_by_address_parks_on_one_interest_at_a_time_each_with_its_deadline`,
    `T::a_silent_server_times_the_handshake_out_never_before_its_deadline`,
    at their 20 s bound, and `http_client_https_failures_runs`, after its
    silent server's 15 s hold.
  - **M15**, the handshake's deadline floored to the millisecond; `lib`
    `tls::`; fails: the same two unit tests.
  - **M16**, a message built with `format!` in `tls.rs`; `lib` `tls::`;
    fails: `T::no_tls_intrinsic_can_panic`.
  - **M17**, no `catch_unwind` around the read step; `lib` `tls::`;
    fails: `T::a_step_made_to_panic_is_a_tls_failure_and_its_entry_is_gone`.
  - **M18**, `NetTlsHandshake` out of S0's `STD_ONLY`; `lib`
    `the_net_builtins_are_std_only`; fails:
    `tests::the_net_builtins_are_std_only`.
  - **M19** to **M25**, N's seven tables, each run as `sh` with the
    three differentials and `the_selfhost_tests_pass`: M19 out of
    `BUILTIN_VARIANTS` (fails: `the_selfhost_tests_pass`, N's own
    `the_lowerings_runtime_functions_are_named_as_s0_names_them`, and the
    resolution, HIR and MIR differentials); M20 out of `BUILTIN_NAMES`
    (the three differentials); M21 in `GLOBAL`, not `STD_ONLY` (the
    three); M22 `typeck_call.nova`'s signature wrong (the HIR and MIR
    differentials); M23 out of `BUILTIN_LOWERING`
    (`the_selfhost_tests_pass`, N's
    `the_lowerings_runtime_functions_are_named_as_s0_names_them`, the MIR
    differential); M24 out of `RT_FUNC_VARIANTS`
    (`the_selfhost_tests_pass`, N's three,
    `the_lowerings_runtime_functions_are_named_as_s0_names_them`,
    `every_runtime_function_has_a_distinct_symbol_and_its_signatures_declaration`
    and `a_generic_function_instantiated_twice_keeps_its_own_nodes`, the
    MIR differential); M25 `RT_FUNC_SIGNATURES`' entry wrong (the MIR
    differential).
  - **M26**, `hop_to` skipping the handshake for `https`; `rt`
    `http_client_https_runs`; fails: that test.
  - **M27**, `https` to `http` followed; `rt` `http_client_https_runs`;
    fails: that test.
  - **M28**, `http` to `https` refused; `rt` `http_client_https_runs`;
    fails: that test.
  - **M29**, the handshake's status 6 read as `Tls`; `rt`
    `http_client_https_failures_runs`; fails: that test.
  - **M30**, `LL_UNREACHABLE` keeping its entry once `hop_to` calls the
    builtin; `sh` `every_form_the_emitter_handles_occurs_in_the_compared_ll`;
    fails: that test.

  The replay (2026-12-13, at `37b4dc11`): each of the 30 lines `caught,
  as expected`, its failing set exactly the one above, and `rebuilt: ok;
  tree clean`; nothing from `git status --short` after each; `30 30`; in
  24 s (M1), 108, 37, 25, 40, 40, 36, 25, 29, 30 (M10), 29, 45, 38, 74,
  23, 26, 28, 35, 129, 103 (M20), 109, 122, 93, 87, 98, 34, 33, 29, 29
  and 58 s (M30), 1,616 s in all, M19's the longest, each far under
  `timeout 590`; every reading 32,973 to 32,998 MiB; then the last
  build `Finished` and its test build in 22.0 s (it compiled
  `nova-resolver` to `nova-cli`, the restoring builds having built only
  their runs' executables), no warning, the tree clean.
- [ ] **Step 6: The tree, counted.** Each a command of its own:

  ```sh
  git diff --stat 50a3f890 HEAD -- . ':(exclude)docs/superpowers' | tail -n 1
  git diff --check 50a3f890 HEAD -- . ':(exclude)docs/superpowers'; echo "check $?"
  git diff --stat c69161e0 HEAD -- . ':(exclude)docs/superpowers' | tail -n 1
  ```

  Expected: `60 files changed, 4929 insertions(+), 173 deletions(-)`, the
  split's last commit's (`docs/superpowers` is left out: the spec's
  amendment and this plan, whose patch blocks hold the one-space context
  lines `--check` would report); `check 0`; and `9 files changed, 10
  insertions(+), 10 deletions(-)`, the dated lines alone (Task 5, Step 5).
- [ ] **Step 7: The review.** One fresh read-only reviewer (a subagent with
  no part in the work) reads the branch's diff from `50a3f890`, the spec
  with its amendment, and this plan, for correctness against the spec,
  the Review Focus first: the configuration and the certificate check
  against §3.3, R14 and `rustls`' own verifier; the test roots against
  §3.3, H20 and H30 and spec §9 risk 10; `catch_unwind` and the poll
  functions against §3.1 and R13; the reads, the writes and the close
  against §3.1, H23, H27 and §3.4's framings; the handshake's deadline
  against §3.2, H9 and R25; the trait object's boundary against §3.1 and
  the amendment's items 1 to 3; `redirect_url` and `redirected` against
  §3.4, R7 and R24; the link against §3.6, H19 and H29, on three systems;
  the pins, the lock and the CDLA text against §3.8; S0's places and N's
  tables against §3.7; the docs against §3.9 and the claims ADR 0068 §9
  names held in part or by none (Review Focus 10); ADR 0068, the
  CHANGELOG and the notes against §8 and rulings (a) to (c) and (i)
  (`main`'s commits alone, citations that resolve, each date the
  commit's, the plan's path, no CI run named). It writes its findings to
  `$P/exec65b/review.md`, each with its place and its severity, and
  changes nothing. If that write is refused, the reviewer puts its full
  report in its final message instead; the main session does not save a
  refused report, and restates the findings in the brief for Step 8's
  fixes (decision 68).
- [ ] **Step 8: The review's fixes.** Each finding is fixed in the smallest
  way or answered in the ledger; every fix is test first where a test can
  show it; then what the fix touches runs again (below), and, after the
  commit, the mutants it touches. The records come before this step
  (decision 68), so a fix that changes what a record says, or moves a
  line ADR 0068 cites, brings the record (and `cites68.py`'s rows) up to
  date in the same commit; the fix commit leaves each record's day as
  Tasks 4 and 5 wrote it. **A fix that adds a dated line** to a record or
  to `20-STDLIB.md` or `14-CODEGEN.md` adds a `HISTORY` row to
  `$P/exec65b/redate.sh` for it, finding that date by its own words as the
  other rows do, and records the row in the ledger; then `redate.sh
  --check` on a wrong day (`2026-01-01`) must still print `redate:
  FAILED`, and on the record's own day `redate: ok`. A fix that changes a
  claim of the docs brings `claims68.py`'s list up to date with it. First
  the commit's message, which the checks read:

```sh
cat > "$P/exec65b/msg-65b-fix.txt" <<'EOF'
6.5b: the review's fixes

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  Then, if the fix changed a file a build reads (code, a test, a case, a
  golden, a certificate or std; decision 57), the build, `S` in three runs
  (prefix `s6`) and `SH > "$P/exec65b/sh-6.txt" 2>&1` with its build, so
  that Step 9 reads the last runs; Step 3's checks; and, if it touched the
  link, the runtime or N, Step 4's `clang-18` command and release walk;
  each tool call with `export RUST_BACKTRACE=1`, as in Steps 2 to 4.
  Expected: as in Steps
  2 to 4, the counts up by any test the fix adds, each clean. Then, before
  the commit, each line a command of its own (the first two read a day
  from a file and use it in the same line; the sixth finds Task 4's
  commit by its subject, `BASE68`):

  ```sh
  D=$(sed -n 's/^Accepted (\([0-9-]*\))\. Branch .*/\1/p' docs/adr/0068-https-for-the-http-client.md); echo "$D"; bash "$P/exec65b/redate.sh" --check records "$D" | tail -n 1
  D4=$(sed -n 's/^\*\*Amended \([0-9-]*\) (branch `claude\/loving-archimedes-frtf5q-65b`, ADR$/\1/p' nova-spec/14-CODEGEN.md); echo "$D4"; bash "$P/exec65b/redate.sh" --check docs "$D4" | tail -n 1
  bash "$P/exec65b/redate.sh" --check records 2026-01-01 | tail -n 1
  bash "$P/exec65b/redate.sh" --check docs 2026-01-01 | tail -n 1
  python3 -I "$P/exec65b/cites68.py" | tail -n 1
  BASE68=$(git log -1 --format=%H -F --grep='docs: HTTPS in 20-STDLIB.md, and the link in 14-CODEGEN.md') python3 -I "$P/exec65b/recchk68.py" "$P/exec65b/msg-65b-fix.txt" | tail -n 2
  python3 -I "$P/exec65b/claims68.py" | tail -n 1
  ```

  Expected: Task 5's day and `redate: ok`; Task 4's day and `redate: ok`;
  `redate: FAILED` twice (a wrong day, for the records and for the docs);
  `cites: ok N` (72 if no citation was added); `recchk: ok`, or, if the
  fix changed files outside the eight records, `FAIL files: not records:
  [...]` naming exactly those files, any other `FAIL` line being on one
  of them (code or a document the records' rule does not bind), each
  judged in the ledger, none on a record or the message; and `claims: 26
  held, 10 in part, 9 by none; ok` (or the list's new counts). Then one
  commit, `6.5b: the review's fixes`: `git add -A`, `git status --short`,
  `git commit -F "$P/exec65b/msg-65b-fix.txt"`. No finding, no commit.

  Then the mutants the fix touches, on the committed tree:
  `mutants68.py` is brought up to date first for any mutant whose old
  text the fix changed (`mutants68.py --check` names each one whose old
  text is not there exactly once), each change in the ledger; then
  `timeout 590 python3 -I "$P/exec65b/mutants68.py" <a mutant the fix
  touches>`, one a command, as in Step 5. Expected: each as in Step 5;
  nothing to commit. The results go in the ledger and in
  `mut/results.txt`, whose last line for each mutant Step 9 counts.
- [ ] **Step 9: The pull request, on the user's word** (decision 69).
  Write the body:

```sh
cat > "$P/exec65b/pr65b-body.md" <<'EOF'
## Summary

Phase 6.5b, HTTPS for the HTTP client, with rustls (spec `docs/superpowers/specs/2026-12-11-phase-6-5b-https-for-the-http-client-design.md` with its dated amendment of @AMENDED@; plan `docs/superpowers/plans/2026-12-12-phase-6-5b-https-for-the-http-client.md`; ADR 0068). `std/http`'s `get`, `post` and `ClientRequest`'s `send` take an `https` URL: a TLS 1.3 or 1.2 handshake after the connect, within the request's one deadline, the server's certificate checked against Mozilla's roots from `webpki-roots` 1.0.12, which the runtime carries. `rustls` 0.23.45 on `ring` keeps the session in the runtime's socket table, made by one new runtime function in both compilers' tables. Every native program is now linked without the code it never reaches. No API changes.

## Changes

- `std/http/lib.nova`: `hop_to` runs the handshake after the connect, under what is left of the deadline, its deadline `Timeout` and every other failure `Tls`, `TLS with <host>:<port> failed: ` and `rustls`'s words; a redirect from `https` to `http` is refused with `Tls`, and one from `http` to `https` followed; a body read to the close that ends without `close_notify` is `Transport`; the module's docs.
- The runtime: `tls.rs` (new): the configurations (`ring`'s provider, TLS 1.3 and 1.2, ALPN `http/1.1`, resumption as `rustls` sets it, Mozilla's 112 roots, and for loopback peers alone the roots `NOVA_TEST_TLS_ROOTS` names, outside the stability promise); the session behind a trait object that the handshake alone makes, so a program that never shakes hands links none of `rustls`; every step inside `catch_unwind`; `close_notify` sent once, without waiting. `net.rs`'s third kind of entry and its dispatch; `net_tls_handshake` in S0's and N's tables.
- The link: S0's `link_cc` and N's `compile_and_link` give `cc` `-Wl,--gc-sections` on Linux and `-Wl,-dead_strip` on macOS, N knowing macOS by `uname -s`; `gate.sh` prints the size of the program it builds.
- Dependencies, each the user's: `rustls` `=0.23.45` (`ring`, `std`, `tls12`, no default features) and `webpki-roots` `=1.0.12` for `nova-runtime`; `rustls` a dev-dependency of `nova-cli`, for the tests' TLS servers; `webpki-roots` 1.0.9 to 1.0.12 in `Cargo.lock`, `ureq`'s with it, and no package added; the workspace's dev profile builds `rustls`, `rustls-webpki` and `webpki-roots` without debug info; `LICENSE-CDLA-PERMISSIVE-2.0`, the roots' licence, at the root and in the release archive.
- Tests: `tests/tls/`, a test CA and its leaves and the script that made them; the harness's TLS servers; the goldens `http_client_https` and `http_client_https_failures` under `run`, `build`, GC stress and, on Linux, `--release`; `https_without_the_test_roots_is_unknown_issuer`, `https_with_a_bad_test_roots_file_is_tls` and `programs_are_linked_without_dead_code`; 23 runtime unit tests; the differential's new cases.
- `nova-spec/20-STDLIB.md` §6's dated amendment and §1's note; `nova-spec/14-CODEGEN.md` §11's; ADR 0068; `CHANGELOG.md`'s `[Unreleased]`; dated notes in the Phase 6 plan, the master spec and ADRs 0059, 0060, 0062 and 0067.

## Testing

- [x] `cargo test --workspace` passes: `@SUITE@` (passed, failed, ignored) here, with `RUST_BACKTRACE=1`, the one failure an IPv6 test this machine cannot run. Expected on CI: `2977 0 9`, `2974 0 9` and `2950 0 9` on Linux, macOS and Windows.
- [x] `cargo test --workspace --test selfhost` passes: 73 passed, 3 ignored, in @SH@ s here.
- [x] `cargo fmt --all -- --check` passes.
- [x] `cargo clippy --all-targets --all-features -- -D warnings` passes, on the local stable, as does the Playground job's Clippy for wasm32.
- [x] `cargo clippy --all-features --test selfhost -- -D warnings` passes.
- [x] New tests added for new functionality: 28 in the workspace, the differential's new cases and two goldens; @MUTANTS@ mutants, @CAUGHT@ caught, each by exactly its expected tests (the plan's decision 64).
- [x] CHANGELOG.md updated.
- Rust 1.78: `cargo check --locked --workspace` under `-D warnings`, @MSRV@. The manifests and the lock change only as the plan's Tech Stack has them. With `clang-18`: `--release`'s golden suite (164 passed, 11 excluded), the two new goldens with `--release`, the bootstrap (S1 == S2 == S3) and S1's golden suite pass.

## Stability

- [x] Changes nothing the stability promise covers
- [ ] Changes std's public API or a command's `--help`: the snapshots are updated, and the diff is meant
- [ ] Needs an RFC (docs/rfcs/README.md): RFC ____
- [ ] Breaks the promise, or is an exception: recorded in CHANGELOG.md and an ADR

No public item and no snapshot changes; `HttpErrorKind::Tls`, there since 6.5a, gains its producers, and an `https` URL that 6.5a refused is now sent. `NOVA_TEST_TLS_ROOTS` stays outside the promise, as `docs/stability.md` leaves the other `NOVA_` variables. A program keeps the roots of the `nova` that built it, which `CHANGELOG.md` says.

## Phase Gate Criteria

Phase 6.5b's gate (spec §12). Run here, on Linux: the tests pass with no internet, against servers the tests start, plain and with a checked-in test certificate; the golden suite, the WASM suite, the blog in Chromium and the playground still pass; `20-STDLIB.md` §6 is up to date and ADR 0068 is written; the dependencies and the lock as the plan's Tech Stack has them, no package added; `Tls` with its producers and no new kind; H8's defaults, `https` to `http` refused; the handshake under the one deadline; the check cost measured in the prototype, the base beside the tip; the roots built in; one builtin, in S0 and N; the flags in both links, with the sizes on Linux; the test roots for loopback peers alone; the certificates as H21 has them; `close_notify` as H23 and H27 have it; resumption, TLS 1.3 and 1.2, and ALPN; the CDLA text at the root and in the archive the install tests pack; fmt, Clippy, the differential and the bootstrap. For this pull request's CI to show, not yet run: the suite, the differential and the link on macOS and Windows (`-Wl,-dead_strip`, `/OPT:REF` in `gate.sh`'s size line, `select` and `WSAPoll` under TLS), IPv6, the Release workflow (four targets with TLS in the embedded runtime, glibc 2.35, the archive with the CDLA text, the smoke test's size line), the Selfhost job's times against its lines (the user's H15), the Browser job's SSR test under its pinned Playwright, the blog's release build with `wasm-opt` and the Lighthouse gate, the MSRV job's wasm32 check, the package gate and the Playground job's optimised size.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  Then its figures, from this branch's last runs (Steps 2 to 5, or Step
  8's if it ran them again), all in one tool call, since the variables
  live in its shell alone (a variable set in one call is empty in the
  next, and the placeholders would be filled with nothing):

  ```sh
  suite=$(cat "$P/exec65b/s6-a.txt" "$P/exec65b/s6-b.txt" "$P/exec65b/s6-c.txt" | grep '^test result' | awk '{p += $4; f += $6; i += $8} END {print p, f, i}')
  sh=$(grep -ho 'finished in [0-9.]*s' "$P/exec65b/sh-6.txt" | sed 's/finished in //; s/s$//')
  amended=$(sed -n 's/^## Amendment (\([0-9-]*\))$/\1/p' docs/superpowers/specs/2026-12-11-phase-6-5b-https-for-the-http-client-design.md)
  msrv="not run here, its index unreadable offline: CI's MSRV job settles it"; tail -n 1 "$P/exec65b/msrv.txt" | grep -q Finished && [ "$(grep -c '^warning' "$P/exec65b/msrv.txt")" = 0 ] && msrv="clean, offline"
  last() { awk '{last[$1] = $0} END {for (k in last) print last[k]}' "$P/exec65b/mut/results.txt" | grep -c -- "$1"; }
  caught=$(last 'caught, as expected'); total=$(awk '{print $1}' "$P/exec65b/mut/results.txt" | sort -u | wc -l)
  echo "suite '$suite'; selfhost '$sh'; amended '$amended'; msrv '$msrv'; mutants $total, caught $caught"
  sed -i "s/@SUITE@/$suite/; s/@SH@/$sh/; s/@AMENDED@/$amended/; s/@MSRV@/$msrv/; s/@MUTANTS@/$total/; s/@CAUGHT@/$caught/" "$P/exec65b/pr65b-body.md"
  grep -c '@[A-Z_]*@' "$P/exec65b/pr65b-body.md"
  grep -cE '`[0-9]+ [0-9]+ [0-9]+` \(passed|3 ignored, in [0-9.]+ s here|amendment of 20[0-9]{2}-[0-9]{2}-[0-9]{2};|; [1-9][0-9]* mutants, [1-9][0-9]* caught|-D warnings`, (clean|not run)' "$P/exec65b/pr65b-body.md"
  ```

  Expected: `suite '2976 1 9'; selfhost '<Step 3's time>'; amended '<the
  plan's commit's day>'; msrv 'clean, offline'; mutants 30, caught 30`, or
  this run's own figures, none empty; then `0` (no placeholder left) and
  `5` (the five lines hold values where the placeholders were; an empty
  variable fails this count). Any other count: the body is written again
  from its here-document and this block run again, in one tool call. If
  Step 8 added tests, the "Expected on CI" counts and the new tests' line
  are brought up to date first, and recorded in the ledger. If Step 4's
  browser tests did not run here, the body names them among what CI is to
  show, not what ran here, each a command of its own:

  ```sh
  sed -i "s/ the blog in Chromium and the playground still pass;/ the playground's Node test still passes;/; s/ and the Playground job's optimised size\./, the Playground job's optimised size and its Chromium step, and the blog in Chromium./" "$P/exec65b/pr65b-body.md"
  grep -c "playground's Node test still passes;\|the blog in Chromium\.$" "$P/exec65b/pr65b-body.md"
  ```

  Expected: nothing, then `1` (both on the one line). Check it: no
  local path (`grep -c '/tmp\|/home\|/root\|exec65b' "$P/exec65b/pr65b-body.md"`
  prints 0), no person, no model identifier, the last three lines as
  written.

  Then the main session asks the user for the push and the pull request,
  with the branch's head and the figures. **Stop here until the user
  answers.** On their word, each a command of its own:

  ```sh
  git push -u origin claude/loving-archimedes-frtf5q-65b
  gh api -X POST 'repos/{owner}/{repo}/pulls' -f title='Phase 6.5b: HTTPS for the HTTP client, with rustls' -f head=claude/loving-archimedes-frtf5q-65b -f base=main -F body=@"$P/exec65b/pr65b-body.md" --jq '.number, .html_url, .head.sha, .draft'
  gh api 'repos/{owner}/{repo}/pulls/<n>' --jq .body > "$P/exec65b/pr65b-body-back.md"; diff "$P/exec65b/pr65b-body.md" "$P/exec65b/pr65b-body-back.md" > "$P/exec65b/pr65b-body-diff.txt"; echo "diff $?"; tail -n 3 "$P/exec65b/pr65b-body-back.md"
  gh api 'repos/{owner}/{repo}' --jq '.owner.login, .name'
  ```

  The push is retried with backoff on a network error (2, 4, 8, 16 s,
  four times). Expected: the pull request's number and address, the
  head's 40 hex digits (`git rev-parse HEAD`'s) and `false` (not a
  draft, R20); `diff 0` and the body's last three lines as written. If the
  server changed the body's end (decision 63): `gh api -X PATCH
  'repos/{owner}/{repo}/pulls/<n>' -F body=@"$P/exec65b/pr65b-body.md" --jq
  .number` once, the read-back and `diff` again, and the main session
  tells the user what the body ends with, whatever it is; no more sends.
  Then `subscribe_pr_activity` with the owner and the repository the last
  command printed, and the number. A 403 from the proxy on any of these
  is a denial: the main session tells the user and stops.
- [ ] **Step 10: CI and the Release workflow on the pull request.** When
  the runs finish (the subscription wakes the session), the main session
  finds CI's run for the head and the Release workflow's (Conventions:
  `ci.yml` and `release.yml`, `event=pull_request`, the run whose
  `head_sha` is the head's), and their jobs; the helper (Conventions),
  given each run's id and its jobs' ids, writes `$P/exec65b/ci-<run>.txt`.
  Expected (decision 62; spec §4):
  - **CI: 20 jobs, all green.** Test: `2977/0/9`, `2974/0/9` and
    `2950/0/9` on Linux, macOS and Windows (`main`'s `2949/0/9`,
    `2946/0/9` and `2923/0/9` at `1a332917`, with 28 new tests on Linux
    and macOS and 27 on Windows, where
    `programs_are_linked_without_dead_code` does not run; the IPv6 test
    passes there), 117 `test result:` lines each; on Linux, under
    `NOVA_REQUIRE_CLANG=1`, the release walk "164 passed, 11 excluded"
    and the two goldens' `--release` runs; the advisory `--ignored` step
    runs 9 tests on Linux and Windows (macOS's three GC registry tests may
    fail there, as on `main`: advisory). Selfhost: 73, 71 and 67 passed, 3
    ignored; the bootstrap S1 == S2 == S3, smaller than `main`'s 9,613,776
    bytes by the flag, its size recorded, and N's `.ll` 13,046,383 bytes
    from each; the `clang-18` pair passes. Installed nova and Packaged
    nova: `gate.sh`'s line "gate: the program nova build wrote is N
    bytes" on each system, the first figures for macOS and Windows (about
    6.2 MB on Linux, part 1's 6,243,192 bytes with the embedded release
    runtime); Windows' shows whether `/OPT:REF` leaves TLS out of a
    program that never shakes hands; the package gate's lock comparison
    holds with the new lines.
  - **The Selfhost job's times** (ruling (e), decision 39; H11, H15):
    against the lines of 80, 100 and 110 s, `main`'s 60.59, 89.41 and
    72.62 s at `1a332917` times part 4a's ratio, ×1.025, give about 62, 92
    and 74 s (×1.039, the largest pair: 63, 93 and 75 s), each under its
    line, macOS's by less than the spread of two runs of one tree (89.41 s
    on `main`, 115.84 s on #159's last run, whose times give about 69, 119
    and 93 s, macOS's over). The lines are this plan's budgets, which CI
    does not enforce (the job stays green past one). A time past its line
    is not a failure the executor fixes: the main session puts it to the
    user with the pull request's three times, `main`'s last, part 4a's
    ratio and the merge question, **6.2's choice first** (accept the time,
    record it in the ledger, and look again at `main`'s next run), then
    the alternatives (reduce the time first, or raise the lines in a
    record, each a change the user words); nothing in CI changes without
    the user's word, and the merge waits for it (Step 11).
  - **The Release workflow, 8 jobs** (H1; decision 62): `Build
    (x86_64-unknown-linux-gnu)` on ubuntu-22.04, `Build
    (x86_64-apple-darwin)` (built, not run), `Build
    (aarch64-apple-darwin)`, `Build (x86_64-pc-windows-msvc)`, `Package
    the VS Code extension`, `Write std's documentation site` and `Prepare
    the release` green; `Publish the release` skipped, a `v*` tag alone
    running it, and nothing published and no tag made. Each build embeds
    the runtime with TLS; the Linux `nova` needs glibc 2.35 at most; each
    archive holds `LICENSE-CDLA-PERMISSIVE-2.0` beside `README.md` and both
    licences; the smoke test, `gate.sh`, passes with its size line on the
    three runnable targets, the first link with `-dead_strip` by an
    installed macOS `nova`; `prepare` writes the notes of the
    workspace's version, `CHANGELOG.md`'s 0.5.0, 627 lines, as at
    `50a3f890` (`.github/workflows/release.yml:312` and `:330` at the
    last commit; Task 5, Step 4), not `[Unreleased]`. The archives'
    sizes, the payload's (part 4a: +1,071,319 bytes gzipped on Linux) and
    the smoke tests' lines go in the ledger.
  - **Playground:** its graph reaches neither `ring` nor the runtime;
    `nova_playground.wasm` within about 0.1% of `main`'s run at
    `1a332917` (part 4b's ratios, ×1.00087 raw and ×1.00075 gzipped),
    under ADR 0062's limit, 5,000,000 bytes gzipped; under Node, `depth:
    42 kinds, 15 ran right at 128, all P0002 at 129`; in Chromium, hello
    world's first compile under 2,000 ms, which the test checks; `84
    cases, no throw`; 102 Runs.
  - **Browser:** each step green, `ssr.mjs` and `blog.mjs` among them,
    their servers linked with the flag, the release builds with
    `wasm-opt`, and the Lighthouse gate, a median Performance score of at
    least 95 over three runs on each page it measures (decisions 62 and
    67).
  - **MSRV (1.78):** the workspace's check and `nova-playground`'s wasm32
    check, each with no warning, `rustls` 0.23.45 with no deprecation; the
    `rust-cache` post step's error under cargo 1.78 recorded, not a
    failure, if it appears (it did on #158's run and `main`'s after it).
  - **Clippy** on three systems, **Rustfmt** and **VS Code:** green.
  - **The first runs on macOS and Windows** (ADR 0068 §14; Review Focus 8
    and 12): `-Wl,-dead_strip` in the Test job (every golden under `nova
    build`, `programs_are_linked_without_dead_code`), the Selfhost job's N
    on the release runtime, Installed and Packaged nova and the Release
    smoke test; `select` under TLS on macOS and `WSAPoll` on Windows, in
    the unit tests and the goldens; MSVC's link and its size line; the PEM
    files' line ends; a runner whose `localhost` gives `::1` first,
    refused, then `127.0.0.1`. A failure on either system, or any other
    difference from these figures (but a Selfhost time, above): the helper
    copies the failing test's output into the summary; the main session
    reports it to the user, and a fix waits for their word: a forward
    commit, test first, as in Step 8, the records brought up to date in
    the same commit. Its message first, then its subject set to what it
    fixes in place of the angle brackets' words, each a command of its
    own:

```sh
cat > "$P/exec65b/msg-65b-ci.txt" <<'EOF'
6.5b: <what this pull request's CI showed, fixed>

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

    `sed -i '1s/<.*>/WORDS/' "$P/exec65b/msg-65b-ci.txt"` with the subject's
    words, which hold no `/`, `&` or backslash (`sed` would read each as
    its own), then `head -n 1 "$P/exec65b/msg-65b-ci.txt" | grep -c
    '[<>]'`, which prints `0` (it catches the rest: a `/` stops the `sed`
    and an `&` puts the angle brackets back, either way `1`), and `head
    -n 1 "$P/exec65b/msg-65b-ci.txt"`, the subject as meant. Then, before
    the commit, what runs again, each with this step's labels: always
    `cargo fmt --all -- --check` and both Clippy commands (Task 1, Step
    4); for a change to a crate's code, a test or std, the build and the
    whole `S` in three runs (prefix `s6`); `SH` with its build if it
    touches `selfhost/`, std or the differential (`selfhost.rs` and its
    cases); CI's `clang-18` command and the release walk if it touches
    the link, the runtime or N; each of these with `RUST_BACKTRACE=1`, as
    in Steps 2 to 4; `nova fmt --check std
    examples selfhost` if it touches a `.nova` file; Step 8's record
    checks if it touches a record (`BASE68` Task 4's commit, as in Step 8,
    so that the eight records differ, as `recchk68.py` asks), with a
    `HISTORY` row in `redate.sh` and a wrong day still failing, as in Step
    8, if it adds a dated line; and the mutants whose files it changes,
    after the commit, as in Step 8. Then `git add -A`, `git status
    --short`, `git commit -F "$P/exec65b/msg-65b-ci.txt"`, the push on
    the user's word, and this step again.

  The figures go in the ledger.
- [ ] **Step 11: The merge, on the user's word** (decision 70).
  - The main session asks the user to merge, with CI's and the Release
    workflow's figures and anything past a line (a Selfhost time over its
    line asked as Step 10 says, 6.2's choice first). **Stop here until the
    user answers.**
  - **Has `main` moved?** `git fetch origin main` (retried with backoff),
    then `git rev-parse origin/main`, which must print
    `1a332917eccc54ecefcc173a998b7a368fa589c1`, the spec commit's parent.
    If it prints another, `main` moved: stop, and the main session asks
    the user, with `git log --oneline 1a332917..origin/main`; nothing is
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
    1a332917..origin/main` lists the pull request's commits (the spec's
    approval, this plan's, Tasks 1 to 5's, and the review's and CI's
    fixes if any), each with a new hash; `main`'s hashes go in the ledger.
  - **If a fetch is refused** (by a permission or safety rule, or a
    network error after the retries), read only: `gh api
    'repos/{owner}/{repo}/commits/main' --jq '.sha, .commit.tree.sha'`
    gives `main`'s head and its tree, which stand for `origin/main` in the
    checks above (before the merge, its head against `1a332917`; after
    it, its tree against `git rev-parse 'HEAD^{tree}'`). Record the
    refusal and the comparison in the ledger.

## After the merge

### Task 7: `main`'s CI, the checks on `main`, and 6.5b's gate

- [ ] **Step 1: `main`'s CI.** Arm a check-in (`send_later`, about 17
  minutes: `main`'s run after #159 took at least 16, its Windows Test job
  alone 16 minutes 8 seconds; Conventions); when it
  fires, find `main`'s CI run for the merged head (Conventions: the runs
  of `ci.yml` with `branch=main&event=push`, the one whose `head_sha` is
  `main`'s head after Task 6, Step 11), read its `status` and
  `conclusion`, and arm another check-in if it is not `completed`. It is
  accepted by its conclusion, `success`, and its tree: `git diff --stat
  HEAD origin/main` prints nothing (the rebase changes the commits'
  hashes, not the tree), or, if the fetch was refused, the tree of `gh api
  'repos/{owner}/{repo}/commits/<its head_sha>' --jq .commit.tree.sha` is
  `git rev-parse 'HEAD^{tree}'`. The helper summarises its logs as for
  Task 6, Step 10; the figures go in the ledger, each against Task 6, Step
  10's (the same counts, the bootstrap's size, `gate.sh`'s size lines, the
  times against their lines). A push to `main` runs no Release workflow
  (it runs on a tag or a pull request), and the Benchmarks workflow runs,
  as after every merge. A Selfhost time over its line on `main`'s run goes
  to the user as ruling (e) says (decision 39; the lines are this plan's
  budgets, which CI does not enforce), 6.2's choice offered first: accept
  it, record it in the ledger, and look again at the next run; nothing
  changes in CI without the user's word.
- [ ] **Step 2: The checks on `main`.** On a detached `origin/main` (`git
  checkout --detach origin/main`, then back to the branch; if the fetch
  was refused, on the branch itself, whose tree Step 1 found to be
  `main`'s), each a command of its own:

  ```sh
  dfchk "Task 7 Step 2, before the build"
  cargo build --locked --workspace
  cargo test --locked --workspace --no-run
  cleantmp; dfchk "Task 7 Step 2, before the gate's tests"
  S --test run_tests --test wasm_tests -- http_client https_with programs_are_linked_without_dead_code left_out > "$P/exec65b/main-gate.txt" 2>&1; echo "exit $?"; grep '^test result' "$P/exec65b/main-gate.txt" | awk '{p += $4; f += $6; i += $8; n += 1} END {print p, f, i, n}'
  cleantmp; dfchk "Task 7 Step 2, before the runtime's TLS tests"
  S --lib -- tls:: > "$P/exec65b/main-tls.txt" 2>&1; echo "exit $?"; grep -c '^test tls::tests::.* ok$' "$P/exec65b/main-tls.txt"
  cleantmp; dfchk "Task 7 Step 2, before the release walk"
  NOVA_REQUIRE_CLANG=1 NOVA_CLANG=clang-18 S --test run_tests -- release_golden_suite --nocapture > "$P/exec65b/main-clang.txt" 2>&1; echo "exit $?"; grep 'release golden' "$P/exec65b/main-clang.txt"
  sha256sum Cargo.lock
  python3 -I "$P/exec65b/cites68.py" | tail -n 1
  python3 -I "$P/exec65b/claims68.py" | tail -n 1
  git status --short
  ```

  and the first two lines of Task 6, Step 8's checks (two `redate.sh
  --check` runs). Expected: each `Finished`; `exit 0` and `12 0 0 2`
  (`run_tests.rs`' ten: 6.5a's five client goldens', the two new
  goldens', the two new run tests, `https_with` matching both, and
  `programs_are_linked_without_dead_code`; and `wasm_tests.rs`' two
  `LEFT_OUT` tests); `exit 0` and `23`; `exit 0` and `release golden: 164
  passed, 11 excluded, ...`; the lock's `aa688d5a...`; `cites: ok 72` (or
  Task 6, Step 8's count); `claims: 26 held, 10 in part, 9 by none; ok`;
  nothing from `git status --short`; and `redate: ok` each. Then back to
  the branch, and `cleantmp`.
- [ ] **Step 3: The gate** (spec §12, decision 71), for the user, item by
  item, from the ledger: merged by rebase on their word, CI green on the
  pull request and on `main`'s merged commit, and the Release workflow
  green on the pull request; the plan's gate for 6.5 as it applies to 6.5b
  (`docs/phase-6-plan.md:652-654`: the tests on three systems with no
  internet, against servers the tests start, plain and with a checked-in
  test certificate; the golden suite, the WASM suite and the Browser job;
  `20-STDLIB.md` §6 up to date and ADR 0068); what H1 to H33 add (the
  dependencies and the dev-dependency as the Tech Stack has them, and the
  lock's diff exactly its lines, no package added; `Tls` with its
  producers and no new kind; H8's defaults unchanged and `https` to
  `http` refused; the handshake under the one deadline; the check cost
  measured, and the Selfhost job within its lines or as the user ruled
  under H15; the roots built in; one builtin in S0 and N; the flags in
  S0's and N's links, and the sizes recorded for three systems from
  `gate.sh`'s lines; the test roots for loopback peers alone; the
  certificates as H21 has them; `close_notify` as H23 and H27 have it;
  resumption, TLS 1.3 and 1.2, and ALPN as H24 to H26 have them; the CDLA
  text at the root and in the release archive; H31's tables); fmt,
  Clippy, MSRV 1.78 and the package gate; the differential on three
  systems and the bootstrap, S1 == S2 == S3; ADR 0068 and spec §8's
  notes merged. Then 6.6 waits for the user's word.
