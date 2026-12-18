# Phase 6.6, Hardening, Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use
superpowers:subagent-driven-development (recommended) or
superpowers:executing-plans to implement this plan task-by-task. Steps use
checkbox (`- [ ]`) syntax for tracking.

**Goal:** the Phase 6 plan's 6.6 (`docs/phase-6-plan.md:748-772`), "what an
auditor is handed, and checks that keep it true" (`:749`), as the spec has
it on the user's K1 to K30: three pages in `docs/security/`, the threat
model, the `unsafe` inventory and the dependency inventory (K18), their
tables held by tests that read the code, `Cargo.lock`, the manifests,
`deny.toml` and the extension's lock (K11); `#![forbid(unsafe_code)]` at
the roots of the 20 crates with no `unsafe`, `nova-lexer` with `logos`'s
`forbid_unsafe` feature, the lock unchanged (K10), and
`#![deny(unsafe_code)]` at `nova-cli`'s and `nova-codegen-cranelift`'s
roots with an `allow` on their one item each (R4); `THIRD-PARTY-NOTICES`,
the licence texts of the 125 crates linked into the release `nova`, made by
a script of the repository's own and copied into every release archive
(K12); the dependency check, `cargo-deny` 0.22.3 (K1), installed by
`cargo install --locked` and cached by its version (K2), with `deny.toml`:
licences, bans and sources on every pull request in a new Dependencies job,
duplicates warning (K16), and RustSec's advisories daily, on a pull request
that changes `Cargo.lock` or `deny.toml`, and in `release.yml` before the
publish, which they gate, so that no upstream advisory fails an unrelated
pull request (K14), each advisory met decided by the user (K13); six fuzz
targets in `cargo test` on fixed seeds, the lexer and the parser in
process, and `std/json`, `std/regex`, `std/http`'s request parser and its
client's URL and response-head parsers through generated Nova programs,
each target's inputs in one program compiled once, about 30 s for all of
them on each system (K3, K5, K9), the five programs run under a new
test-only runtime variable, `NOVA_TEST_LOOPBACK_ONLY`, under which every
lookup but `localhost`'s fails at once with no DNS (K20) and every connect
to an address outside loopback fails before its socket is made (K24);
`permissions: contents: read` at the top of every workflow, writes only on
the jobs that write (K8); every action pinned by its full commit, its tag
in a comment (K7); GitHub's artifact attestations for every release asset,
their form checked here and their first run the next real release's (K6,
K22); the MSRV job without `Swatinem/rust-cache` (K15); the lock off its
four yanked versions (K4) and off the advisories the prototype's first run
found, `rustls` 0.23.47, `rustls-webpki` 0.103.17, `serde_json` 1.0.157 and
`pulldown-cmark` 0.13.6, and `mach`'s notice ignored with its reason (K25
to K28); `SECURITY.md` saying that no external audit is done and none is
booked (K19), and how to verify a release; `CHANGELOG.md`'s Security
heading for the advisories that reached 0.5.0's `nova` (K30); ADR 0069 and
the dated notes. One pull request, its size a departure recorded in ADR
0069 (K23, K29). No change to the language, std, the CLI or any error a
program meets; no public item, error kind or snapshot changes. After the
merge, on the user's word: `main`'s CI, the checks on `main`, spec §12's
gate, and K17's checklist of GitHub's settings for the user; then 6.7 waits
for the user's word.

**Architecture** (S0 is the Rust compiler under `crates/`, N the Nova
compiler under `selfhost/`, std `std/`, the runtime `crates/nova-runtime/`;
one task a commit of spec §7's cut, items 3 to 10, with the review's fixes
in Task 9):
- **Task 1, the lock:** `Cargo.lock`'s sixteen lines, eight for K4
  (`serde`, `serde_core` and `serde_derive` 1.0.229 to 1.0.230,
  `pin-project-lite` 0.2.17 to 0.2.19) and eight for K25 to K28
  (`pulldown-cmark` 0.13.6, `rustls` 0.23.47, `rustls-webpki` 0.103.17,
  `serde_json` 1.0.157), each with its checksum; the workspace's
  `pulldown-cmark` pin and `nova-runtime`'s and `nova-cli`'s `rustls` pins
  moved, their comments with them. One block, after the main session's own
  step the day of the commit: the eight packages' index entries read, and
  K4's two `cargo update`s run again on the base's lock and undone (ruling
  (ae)); the executor runs no `cargo update`. First, so that the inventory
  is written once, from the final lock.
- **Task 2, the `unsafe` inventory:** `crates/nova-cli/tests/security.rs`
  (new: the scanner that blanks comments and literals, its units,
  `every_unsafe_is_in_the_inventory` and
  `nova_lexer_takes_logos_with_forbid_unsafe`); `docs/security/unsafe.md`
  (new: the tables outside tests and in tests, the native sources, the
  crates' lints); `#![forbid(unsafe_code)]` at the 20 roots;
  `#![deny(unsafe_code)]` at `crates/nova-cli/src/main.rs` and
  `crates/nova-codegen-cranelift/src/lib.rs`, with `#[allow(unsafe_code)]`
  on `run.rs`'s `unsafe impl Send for Compiled` and on the function holding
  the JIT entry's `transmute`; `nova-lexer`'s `logos` line with
  `features = ["forbid_unsafe"]`.
- **Task 3, the dependency inventory:** `.github/scripts/inventory.sh`
  (new; bash, `sed`, `awk` and `cargo`), `deny.toml` (new, `mach`'s notice
  its one `ignore`), `docs/security/dependencies.md` (new: the summaries,
  the 231-row crates table, the npm table) and `release.yml`'s pack step
  copying `THIRD-PARTY-NOTICES`; `security.rs`'s
  `the_dependency_inventory_matches_the_lock`,
  `every_crate_in_nova_is_in_the_notices` and
  `a_licence_is_read_as_spdx_with_the_old_slash`, and
  `install_scripts.rs`'s `pack` copying the notices. `THIRD-PARTY-NOTICES`
  is then written by `bash .github/scripts/inventory.sh` after the code
  block, not patched (decision 71).
- **Task 4, `NOVA_TEST_LOOPBACK_ONLY`:** in
  `crates/nova-runtime/src/resolve.rs`, the module doc's section,
  `loopback_only()`, `may_connect_to`, the lookup rule in
  `Entry::poll_lookup` and the `#[cfg(test)]` switch
  `set_loopback_only_for_test`; in `net.rs`, `open_connect` asking
  `may_connect_to` first; the four unit tests and the child test, in the
  two files' `mod tests`.
- **Task 5, the fuzz targets:** `crates/nova-cli/tests/fuzz.rs` (new: the
  six targets, the JSON comparator and its unit test, the canary,
  `NOVA_FUZZ`), and the proptests' fixed seeds in
  `crates/nova-lexer/tests/lexer_tests.rs` and
  `crates/nova-parser/tests/parser_tests.rs`. One block, its files all
  tests (ruling (y)).
- **Task 6, CI:** `.github/workflows/advisories.yml` (new); `ci.yml`'s top
  `permissions:`, its pins, the Dependencies job and the MSRV job without
  `rust-cache`; `release.yml`'s pins, its `advisories` caller and `attest`
  job, and `publish`'s `needs`; `benchmarks.yml`'s `permissions:` and pins;
  `release-gate.yml`'s and `publish-crates.yml`'s pins; `security.rs`'s
  `the_workflows_are_pinned_read_only_and_wired`.
- **Task 7, the pages:** `docs/security/threat-model.md` (new),
  `unsafe.md`'s arguments by area, `dependencies.md`'s prose (the licences'
  reasons, the duplicates, the pins, the yanked versions, the sources, the
  advisory policy and the advisories met); `SECURITY.md`'s "Verifying a
  release", "Scope" and "Audits"; `README.md`, `docs/releasing.md` and
  `CONTRIBUTING.md`; `security.rs`'s `the_security_pages_cite_what_exists`
  and `a_span_is_read_as_what_it_cites`; the pages' own days by `redate.sh`
  (decision 72).
- **Task 8, the records:** ADR 0069 (new), `CHANGELOG.md`'s `[Unreleased]`
  (Added, Changed and the Security heading, K30), and dated notes in the
  Phase 6 plan, the master spec, `50-TESTING.md`, `10-LEXER.md`,
  `11-PARSER.md` and ADRs 0025 and 0062 to 0068; their own days by
  `redate.sh`.
- **Task 9, the verification, the mutants, the review, the pull request and
  the merge:** the suite as CI's jobs run it, `selfhost.rs`, Clippy, the
  wasm32 Clippy, Rust 1.78, `clang-18`'s builds, the bootstrap and the
  release walk, `PGW`, the inventory's `--check` and `cargo-deny`'s checks
  at the last commit; the 154 mutants; one fresh review and its fixes; the
  push and the pull request on the user's word; CI, the Advisories workflow
  and the Release workflow on it; the merge by rebase on the user's word.
- **After the merge, Task 10:** `main`'s CI, the checks on `main`, spec
  §12's gate for the user, what it shows of the attestations and what it
  cannot (K22), and K17's checklist of GitHub's settings, which the user
  sets.

**Tech Stack:**
- Rust (MSRV 1.78, edition 2021) for the tests, the runtime's variable and
  the roots' attributes; Nova for the programs `fuzz.rs` generates; bash,
  `sed`, `awk` and `cargo tree`/`cargo metadata` for `inventory.sh` (`mawk`
  alone here, `gawk` first on CI's Ubuntu: ruling (k)); the workflows' YAML
  read as text by the tests, and `deny.toml`, `Cargo.lock` and the
  manifests parsed by `toml_edit` and `package-lock.json` by `serde_json`,
  both `nova-cli`'s already; Python 3 for this plan's checks; `clang-18`
  for the release walk and the bootstrap; Node 22 for the WASM tests `S`
  requires.
- **The dependency changes, each the user's, and nothing else** (K4, K10,
  K25 to K28): in `Cargo.lock`, sixteen lines, 255 packages before and
  after: `serde`, `serde_core` and `serde_derive` 1.0.229 to 1.0.230 and
  `pin-project-lite` 0.2.17 to 0.2.19 (K4); `rustls` 0.23.45 to 0.23.47
  (K25), `rustls-webpki` 0.103.15 to 0.103.17 (K26), `serde_json` 1.0.151
  to 1.0.157 (K27) and `pulldown-cmark` 0.13.4 to 0.13.6 (K28), each with
  its checksum (Task 1); in the manifests, `nova-runtime`'s `rustls` and
  `nova-cli`'s `rustls` dev-dependency `=0.23.45` to `=0.23.47`, the newest
  0.23 whose `ring` provider carries no deprecation, which `-D warnings`
  would refuse, and the workspace's `pulldown-cmark` `=0.13.4` to `=0.13.6`
  (Task 1); `nova-lexer`'s `logos = { workspace = true, features =
  ["forbid_unsafe"] }`, which turns on no optional dependency, the lock
  unchanged (K10, Task 2); `deny.toml`'s one `ignore`, `RUSTSEC-2020-0168`,
  `mach` 0.3.2 unmaintained, with K28's reason (Task 3). `zeroize` stays at
  1.8.2. No package is added; no crate, nightly, `cargo-fuzz` or rustup
  target comes into the repository's builds (K3).
- **CI's tool and actions, each the user's** (K1, K2, K6, K7): `cargo-deny`
  0.22.3, the newest on crates.io when the main session first installed it
  (it declares Rust 1.95; the runner's stable builds it), by `cargo install
  --locked --root ~/.cargo-deny cargo-deny@"$CARGO_DENY_VERSION"` in the
  Dependencies and Advisories jobs, its binary alone cached by
  `actions/cache`, keyed by its version, the system and the architecture
  (R9); two new actions, both GitHub's: `actions/cache` at v6.1.0,
  `55cc8345863c7cc4c66a329aec7e433d2d1c52a9`, the newest release of its
  newest major (ruling (s)), and `actions/attest-build-provenance` at
  v4.2.2, `4d101475d8b20a2381f78447822ac1eab6504dd8` (K6); every `uses:` by
  its commit (K7): `actions/checkout`
  `11d5960a326750d5838078e36cf38b85af677262` ×20, `actions/setup-node`
  `49933ea5288caeca8642d1e84afbd3f7d6820020` ×5, `actions/upload-artifact`
  `ea165f8d65b6e75b540449e92b4886f43607fa02` ×6 and
  `actions/download-artifact` `d3f86a106a0bac45b974a628896c90dbdf5c8093`
  ×3, each `# v4`; `dtolnay/rust-toolchain`
  `e3de266d830a87de7ef0d2a8fd0427848d6e58f1` ×13,
  `# stable, read 2026-12-13`, and
  `0e59212cf88c6551a3acd6a78030b7a19ff88cb8` ×1, `# 1.78, read 2026-12-13`,
  each use naming its `toolchain:`; `Swatinem/rust-cache`
  `d1527c8f67ef9af357290475d4af4b0fab8f12e0` ×11, `# v2`, the commit its
  annotated tag names; `actions/cache` ×2 and
  `actions/attest-build-provenance` ×1: 62 pins and one local call,
  `./.github/workflows/advisories.yml`. No other tool, action or workflow
  line.
- **RustSec's advisory database,** read here offline at its commit
  `9af89d8dc6de67777f9d58b78106c8add835ea2b` of 2026-12-11, the main
  session's clone (K21); every Advisories run on GitHub fetches its own.

**Spec:**
`docs/superpowers/specs/2026-12-13-phase-6-6-hardening-design.md`, approved
by the user on 2026-12-13 with K20 to K24 applied (`b99e0134`), with its
dated amendment, which this plan's commit appends, dated that commit's day
(decision 77).
- Read its header, §1 to §12, and the amendment, before Task 1.
- The user's decisions are decisions 1 to 31 here: K1 to K24, the spec's
  approval (decision 25), K25 to K28 (decisions 26 to 29) and K29 and K30
  (decisions 30 and 31); the main session's rulings (a) to (ah) on the
  prototype, the split and the replay, of 2026-12-14, 2026-12-16 and
  2026-12-17, are decisions 32 to 65.

**Base:** `b99e0134` ("docs: the Phase 6.6 spec is approved"), on `main`
`1b267032` (6.5b, #160, ADR 0068), whose whole suite gives `2979 1 9` here
(117 `test result:` lines, the IPv6 test the only failure) and
`selfhost.rs` 73 passed and 3 ignored, apart: so 6.5b's last run found them
at `1b267032`'s tree, and the split at Task 1's, the lock alone apart
(Checked). At the base the third run of `S` takes two globs, `'[!s]*'` and
`'s[!e]*'`: `security.rs` does not exist before Task 2, and cargo stops at
once on a glob that matches no target (ruling (z), decision 57).
`Cargo.lock`'s sha256 there is `aa688d5a...`. The branch is
`claude/loving-archimedes-frtf5q-66`, local, never pushed, at `b99e0134`,
then this plan's commit (decision 77).

**Checked on 2026-12-13, 2026-12-14, 2026-12-16 and 2026-12-17, before
execution:**
- **The network steps** (K21), the main session's alone, each logged in its
  record, all on 2026-12-13: `cargo install --locked` of `cargo-deny` into
  a scratch root, no version named, built 0.22.3 in 1 min 41 s, which
  became CI's `CARGO_DENY_VERSION` (R9); a shallow clone of RustSec's
  database, at `9af89d8dc6de67777f9d58b78106c8add835ea2b`
  (2026-12-11T09:57:40+01:00), copied where 0.22.3 looks for it; the index
  entries of the four yanked packages read (1.0.229 and 0.2.17 yanked;
  1.0.230, declaring Rust 1.71, and 0.2.19, Rust 1.37, not; the checksums
  spec §3.12's), then `cargo update -p serde --precise 1.0.230` and `cargo
  update -p pin-project-lite --precise 0.2.19`, the lock's diff exactly
  §3.12's eight lines, and, on K25 to K28, the four updates against
  crates.io and their index entries (each declaring Rust 1.71, or 1.71.1
  for `pulldown-cmark`), the lock's diff eight lines more, and Rust 1.78's
  `cargo check --locked --workspace` under `-D warnings`, online, clean in
  21.75 s; the actions' commits, which `gh api` refused for every action's
  repository (HTTP 403, not worked around), read instead by anonymous
  `git ls-remote` of each public repository. One more use of the network,
  unlogged, was found in writing this plan: prototype part 1's Rust 1.78
  check named the toolchain `1.78.0`, and rustup installed it from the
  network on 2026-12-14 at 02:45 UTC (its log's first lines), outside K21's
  four steps, as 6.5b's prototype once did; the main session removed it
  again on 2026-12-16 and turned rustup's auto-install off (ruling (ab),
  decision 59). On 2026-12-16 the main session read the actions' nine refs
  again by anonymous `git ls-remote`, each the same (ruling (ad), decision
  61).
- **A prototype built 6.6 whole** on a local branch from `b99e0134`, never
  pushed: the lock's two commits, `a6e7537f` (K4) and `0c4ce526` (K25 to
  K28), the main session's; part 1 `5cccf3e8` (spec §7's commit 4: the
  scanner, `unsafe.md`, the 20 `forbid`s and two `deny`s, `logos`'s
  feature); ruling (a), `ae4fa416`; part 2 `877af7af` (commit 5:
  `inventory.sh`, `deny.toml`, `dependencies.md`, the notices, the pack
  step); part 3 `5a16ef43` (commit 6) and `094836f2` (commit 7, first made
  as `ae5303db` and amended for a harness bug, the depth oracle reading
  `nova_parser::MAX_DEPTH`, now a written 128); ruling (m), `f8dbc2b4`;
  part 4 `c6edc952` (commit 8); ruling (q), `04fb6294`; part 5 `4f7709a5`
  (commit 9) and `db8e6be7` (commit 10); part 6 `be21af6d` (K29 and K30);
  then the main session's rulings (u) and (x) and the plan's path, records
  alone, `16afa2aa`; and its forward commit for rulings (ab), (ad) and
  (ae), ADR 0069's §14 and §16 alone, `02072cd0`, the fixed tip, tree
  `9c44f33b`. Against `b99e0134`, 66 files, 11,284 lines added and 121
  removed; 8,689 and 121 without `THIRD-PARTY-NOTICES` (`be21af6d`'s,
  before the last two commits' 16 lines: 11,268 and 8,673). Each part's
  state was checked by the main session
  against its logs, and each of its rulings is a decision here.
- **The prototype's figures** (each the record's, on this machine, debug
  builds): the scanner's counts equal the research's script's on every
  file, outside tests 22 files, 180 blocks, 99 `unsafe fn`s, 1
  `unsafe impl`, 2 `unsafe fn` types, 120 `#[no_mangle]`, 2 `extern`
  blocks, 3 `transmute`s, and in tests 15 files and 494 `unsafe`s; the
  inventory test 0.85 to 1.07 s. `forbid` in `nova-lexer` builds without
  `logos`'s feature, the derive writing no unchecked read for this grammar;
  the feature takes `logos`'s own unchecked code (`<str as
  Source>::slice_unchecked`, a `ManuallyDrop` take) out of `nova-lexer`'s
  object code (ruling (a)). The lexer's bench +3.56% (the median of seven
  interleaved medians, 366.19 to 379.22 µs), under R5's 10%;
  `nova parse --dump-tokens` over std's 26 sources +6.8%, the dumps
  identical; `selfhost.rs`, four interleaved runs each, median 209.47 to
  211.34 s (+0.9%); the playground's `nova_playground.wasm` 2,371,027 to
  2,370,100 bytes (`PGW`, no `wasm-opt`). The dependency table's 231 rows
  and every count of spec §2.3 equal; three crates without a licence file,
  given the commonest shipped text, named (ruling (i));
  `THIRD-PARTY-NOTICES` 129,728 bytes, 64 texts, 2,595 lines;
  `inventory.sh` 6.3 to 6.7 s, its `--check` passing and failing on one
  altered text; `cargo-deny` 0.22.3 offline: licences, bans and sources ok
  with four duplicates warned (ruling (j)), advisories ok with `mach`'s
  notice ignored. The fuzz binary 13.75 to 15.01 s in part 3's three
  measured runs (front end 11.17, JSON 1.66, regex 4.66, request 2.45,
  response 2.61 and URL 3.10 s alone), 12.51 to 15.01 s over the
  prototype's thirteen measured and suite runs (decision 80); about 9% of
  the JSON inputs parsed, half the patterns compiled, 20% of the heads
  accepted, 14% of the responses `ok`, and of the URLs 71% refused, 15 to
  16% names, 2.5 to 3.1% outside loopback, 8 to 8.6% to the listener and 2
  to 2.7% dropped, each name and outside address refused at once (14 ms the
  slowest); under `strace` every connect of all ten programs to
  `127.0.0.1`, no DNS; with the connect rule taken out, the canary's one
  connect to `0.0.0.0:<port>`, which the program's own `127.0.0.1` listener
  accepted, and the program stopped before its first input. The workflows:
  62 pins and one local call, each commit in the main session's
  `git ls-remote` list; PyYAML 6.0.1 (local only) parsed every workflow.
  The citations test 0.47 to 0.50 s. `v0.5.0`'s lock against the same
  database, nothing ignored: twelve advisories, `RUSTSEC-2026-0381`
  (`webpki-roots` 1.0.9, closed by 6.5b's 1.0.12) among them; of the eleven
  vulnerabilities, 0381 and 0382 reach 0.5.0's `nova`, and its built
  programs carry none (part 6). The suite after each part: `2987`, `2992`,
  `2997`, `3003`, `3005` and `3007` passed, the IPv6 test the one failure;
  `selfhost.rs` 73 passed, 3 ignored, each time, in 191.53 to 220.10 s.
- **The mutants in the prototype** (decision 82): 152 in six groups, one a
  task's, each seen red by the tests it names but six: three caught by none
  (the runtime's response-head limit alone, the JSON target's call site
  taking any difference, and every use of an action moved together to
  another well-formed commit) and three green by design; every one
  restored, the tree clean after each. This plan added two, for two tests
  no run had shown red (decision 69): 154 at the last commit.
- **The split** (decisions 67 to 71): a local branch, `split/6-6-p`, from
  `b99e0134`, one commit a patch, thirteen patches: Task 1 `dd1c5c16`
  (`t1-deps`); Task 2 `e2f655e7` (tests), `67d1ac4a` (code); Task 3
  `1d355187`, `389beb59`; Task 4 `a52772e9`, `6173b41c`; Task 5 `4f2dcbf1`
  (`t5-tests`, its one block, ruling (y)); Task 6 `b93421e9`, `68220868`;
  Task 7 `b2c145bc` (tests), `2d22978e` (docs); Task 8 `12af225d`
  (`t8-records`, cut again from `f645e274` after `02072cd0`; `split/6-6-p`
  there). Each task's last tree is the prototype's: Task 1
  `0c4ce526`'s, Task 2 `ae4fa416`'s, Task 3 `877af7af`'s once the notices
  are written (`bash .github/scripts/inventory.sh`, 6.71 s,
  `THIRD-PARTY-NOTICES` sha256
  `b0143910a018cea790211d33cdd21f99fe5a3415178da2cf84dc0b98225ca487`,
  `877af7af`'s), Task 4 `5a16ef43`'s, Task 5 `f8dbc2b4`'s, Task 6
  `04fb6294`'s, Task 7 `4f7709a5`'s with the later changes to its own three
  pages (tree `25ba0465`), and Task 8 the fixed tip's, `9c44f33b`. Every
  patch applies with plain `git apply`, in order, on `b99e0134`, printing
  nothing; 10,186 lines in all, 8,741 added and 173 removed as commits
  (decision 68); no added line holds a CR, a NUL, trailing whitespace, a
  backslash-u escape, a local path, a prototype's or split's commit, an
  email, a model identifier, a CI run or a binary, and no patch ends a file
  with a blank line. The lock's sha256 is `aa688d5a...` at `b99e0134` and
  `b21f30d1...` from Task 1 on.
- **The reds and the greens,** at each commit of the split, detached, on
  2026-12-14 and 2026-12-16 (decision 69):
  - **Task 1** `dd1c5c16`: the build and the test build with no warning. No
    test can fail first; the red is `cargo-deny`'s advisories, run offline
    with Task 3's `deny.toml` from outside the tree: at `b99e0134`, exit 1,
    "advisories FAILED", ten `error[vulnerability]` (`RUSTSEC-2026-0346` to
    `0349`, `0382`, `0414`, `0433`, `0649`, `0650` and `0659`) and four
    `error[yanked]` (`serde`, `serde_core`, `serde_derive`,
    `pin-project-lite`); at `dd1c5c16`, exit 0, "advisories ok". `S`
    `1371 1 8` (24 result lines), `2 0 0` (22) and `1606 0 1` (71),
    `2979 1 9 117`, in 165, about 1 and 307 s; the third run with three
    globs stopped at once, "no test target matches pattern `se[!l]*`", exit
    101, so it ran with two (ruling (z)); `SH` 73 passed, 3 ignored, 254.31
    s; `cargo fmt`, both Clippy commands and `nova fmt --check std examples
    selfhost` clean; no `.snap.new`; the lock `b21f30d1...`.
  - **Task 2's tests** `e2f655e7`: the builds clean; `S --test security` 7
    passed and 2 failed: `every_unsafe_is_in_the_inventory`, "panicked at
    crates/nova-cli/tests/security.rs:23:29: <the
    repository>/crates/nova-cli/../../docs/security/unsafe.md: No such file
    or directory (os error 2)", and
    `nova_lexer_takes_logos_with_forbid_unsafe`, "panicked at
    crates/nova-cli/tests/security.rs:858:5: crates/nova-lexer/Cargo.toml:
    the `logos` dependency must turn on `logos`'s `forbid_unsafe` feature
    (it has [])". The scanner's six units and
    `a_root_lint_is_read_from_its_inner_attributes` pass before the code:
    part 1's run with the scanner stubbed failed four of the units and the
    lint unit, and passed the other two, whose reds are M2.16 and this
    plan's M2.19 (decision 69). **Its code** `67d1ac4a`: `S` `2988 1 9 118`
    (`1615 0 1` in the third run's 72 lines, `security` 9 passed), in 184,
    about 1 and 311 s; `SH` 73, 233.94 s; CI's `clang-18` command 3 passed,
    139.47 s, "s1 golden: 164 passed, 11 excluded", S1 == S2 == S3
    12,828,752 bytes, N's `.ll` 13,046,383; the wasm32 Clippy clean; `PGW`
    2,370,100 bytes, part 1's tip's byte for byte.
  - **Task 3's tests** `1d355187`: `install_scripts` 2 passed and 8 failed,
    seven "copy THIRD-PARTY-NOTICES, a release file: No such file or
    directory (os error 2)" (`install_scripts.rs:173:33`) and
    `pack_copies_what_release_yml_packs`, "release.yml's pack step copies
    ["README.md", "LICENSE-MIT", "LICENSE-APACHE",
    "LICENSE-CDLA-PERMISSIVE-2.0"] into each archive, and this test's
    `pack` [... "THIRD-PARTY-NOTICES"]: keep them the same" (`:651:5`);
    `security` 10 passed and 2 failed,
    `every_crate_in_nova_is_in_the_notices` and
    `the_dependency_inventory_matches_the_lock`, each
    "...docs/security/dependencies.md: No such file or directory (os error
    2)" (`security.rs:29:29`). Pass before the code:
    `a_licence_is_read_as_spdx_with_the_old_slash` (its red this plan's
    M3.23, decision 69), Task 2's nine, and `install_scripts`' two that
    copy no release file. **Its code** `389beb59`, the notices written: `S`
    `2992 1 9 118`, in 176, about 1 and 318 s; `inventory.sh --check` exit
    0 in 7 s, "inventory: docs/security/dependencies.md and
    THIRD-PARTY-NOTICES match the lock".
  - **Task 4's tests** `a52772e9`: the workspace's build clean (the hunks
    are `#[cfg(test)]`); the test build fails, "error: could not compile
    `nova-runtime` (lib test) due to 12 previous errors": four `E0425`,
    "cannot find function `may_connect_to` in this scope" (`resolve.rs`'s
    tests), two "cannot find function `set_loopback_only_for_test` in
    module `crate::resolve`" (`net.rs:4870:25`, `:4928:25`) and six "... in
    this scope" (`resolve.rs:589:9`, `:622:13`, `:638:9`, `:658:9`, ...).
    **Its code** `6173b41c`: `S` `2997 1 9 118`, in 167, about 1 and 331 s,
    the four tests and the child test passing; `S`'s first run failed once,
    `1375 2 8`,
    `tls::tests::tickets_without_end_leave_a_read_its_deadline`, "tickets
    read: Some(0)" (`tls.rs:1739:9`), 6.5b's test under the whole run's
    load, passing in eight runs alone and in the first run again (ruling
    (aa)); `SH` 73, 261.60 s; the `clang-18` command 3 passed, 142.83 s, S1
    == S2 == S3 12,856,536 bytes, N's `.ll` 13,046,383; the release walk
    "release golden: 164 passed, 11 excluded", 35.94 s; the wasm32 Clippy
    and `inventory.sh --check` clean.
  - **Task 5** `4f2dcbf1`: the builds clean, 97 test executables
    (`fuzz.rs`' the one more); no test can fail first (decision 69): by
    name, the six targets and the comparator's unit test, 7 passed in 12.80
    s, and two of the three reseeded proptests (two in the lexer's block,
    one in the parser's), `prop::lex_never_panics` and
    `prop::parse_never_panics`, each passed, at once, their subjects there
    before them, the third, `prop::lex_never_panics_on_interpolation_soup`,
    passing in `S`; their red is part 3's and part 4's mutants. `S`
    `3004 1 9 119` (`1626 0 1` in the third run's 73 lines, `fuzz.rs` 7
    passed in 11.15 s), in 175, 32 and 324 s; `SH` 73 passed, 3 ignored,
    214.07 s; `cargo fmt`, both Clippy commands, `nova fmt --check` and
    `inventory.sh --check` (7 s) clean; the lock `b21f30d1...`; no
    `.snap.new`. Its tree is `f8dbc2b4`'s, where part 4 ran `3004 1 9 119`
    too.
  - **Task 6's tests** `b93421e9`: the builds clean; `S --test security` 12
    passed and 1 failed, `the_workflows_are_pinned_read_only_and_wired`,
    "panicked at crates/nova-cli/tests/security.rs:2200:5:" and "72
    breach(es) of the workflows' rules (spec §3.9):", then a line a breach,
    "benchmarks.yml:1: rule 1: no top-level `permissions: contents: read`",
    "benchmarks.yml:12: rule 3: `actions/checkout@v4`: not pinned by a full
    commit, 40 lowercase hex digits", ...: rule 1 twice (`benchmarks.yml`,
    `ci.yml`), rule 2 twice (`release.yml` has no job `attest` and no job
    `advisories`), rule 3 57 times (every ref by tag or branch), rule 4
    twice ("CARGO_DENY_VERSION set [], not once to a version", in `ci.yml`
    and `advisories.yml`), rule 5 three times (no `advisories.yml`, and so
    no job `advisories`; no job `dependencies` in `ci.yml`), rule 6 five
    times and rule 8 once, "ci.yml:488: rule 8: rust-cache in the MSRV
    job": part 4's list line for line, the panic's line apart. The block
    adds this one test and its helpers, so none of its tests passes before
    its code; the 12 that pass are Tasks 2 and 3's. **Its code**
    `68220868`: `S` `3005 1 9 119` (`1627 0 1` in the third run's 73 lines,
    `security` 13 passed), in 157, 2 and 288 s; no `SH` (Task 6); the
    checks clean, the wasm32 Clippy among them and `inventory.sh --check`
    in 6 s; the lock `b21f30d1...`. Part 5 ran `3005 1 9 119` on its tree.
  - **Task 7's tests** `b2c145bc`: the builds clean; `S --test security` 14
    passed and 1 failed, `the_security_pages_cite_what_exists`, "panicked
    at crates/nova-cli/tests/security.rs:2489:5:" and "6 citation(s) in the
    security pages cite nothing (spec §3.1): cite a file by its path from
    the repository's root, and keep each line and function cited there:",
    then "docs/security/threat-model.md: No such file or directory (os
    error 2)" and `unsafe.md`'s five bare names,
    "docs/security/unsafe.md:45: `gc_stack.c`: no such file or directory",
    then `:95` and `:102` `build.rs`, `:111` `security.rs` and `:134`
    `abi.rs`: part 5's six, the panic's line apart. **Pass before the
    docs:** `a_span_is_read_as_what_it_cites`, the citation reader being
    the test file's own, on fixed strings (its red part 5's code mutants),
    and Tasks 2, 3 and 6's 13. **Its docs** `2d22978e`: `S` `3007 1 9 119`
    (`1629 0 1` in 73 lines, `security` 15 passed), in 158, 2 and 296 s; no
    `SH`; the checks clean, `inventory.sh --check` in 6 s; part 6 ran
    `3007 1 9 119` on the same tests.
  - **Task 8** `f645e274`, as first cut: `S` `3007 1 9 119` (`1629 0 1` in
    73 lines), in 138, 4 and 283 s; `SH` 73 passed, 3 ignored, 215.45 s;
    the checks clean, `inventory.sh --check` in 6 s; the lock
    `b21f30d1...`. Its cut again, `12af225d`, after `02072cd0`, changes ADR
    0069's text alone (§14 and §16: 16 lines added, 5 removed), which no
    build or test reads (decision 74): the main session ran
    `S --test security` on it, 15 passed. Every check clean at every
    commit; no failure outside a block but the IPv6 test and ruling (aa)'s
    one flake; the JSON target passed in every run; the split's lowest disk
    reading 18,513 MiB, right after `S` at Task 7's docs.
- **The replays** (decision 66), each step as this plan then wrote it,
  under the process limit, on a local branch from `b99e0134`, its name in
  place of this plan's branch, every step and commit on 2026-12-16 (UTC),
  no day turning. **Replay A,** from the step before Task 0 to Task 8: the
  plan's commit `acdd556b` (03:25Z; the plan byte for byte
  `$P/plan66/plan-inlined.md`, the amendment headed with its day), Task 0,
  and the eight tasks' commits `2f6c42e7`, `0054ab29`, `8808103c`,
  `85ca5550`, `1a4f4831`, `464ecf7a`, `f0e50f93` and `1dc0d735` (04:54Z),
  each task's tree its split commit's but for `docs/superpowers` and the
  dated lines (none at Tasks 1 to 6; three at Task 7 and twenty-one at Task
  8, each the placeholder written as 2026-12-16), the rehearsal's
  2026-12-16 trees hash for hash; Task 1, Step 1 offline (decision 66).
  Every red and green as the tasks give them: Task 1's advisories, ten
  vulnerabilities and four yanked versions, exit 1, then `advisories ok`;
  Task 2's `7 passed; 2 failed`; Task 3's `2 passed; 8 failed` and
  `10 passed; 2 failed`; Task 4's twelve compile errors; Task 6's 72
  breaches (`2 2 57 2 3 5 0 1`, part 4's list line for line); Task 7's six
  citations. `S` `2979 1 9 117` at the base and Task 1, `2988 1 9 118` at
  Task 2, `2992` at Task 3, `2997` at Task 4, `3004 1 9 119` at Task 5,
  `3005` at Task 6 and `3007` at Task 7, the IPv6 test the one failure, and
  no TLS tickets flake at Task 4 (ruling (aa) not needed); `SH` 73 passed,
  3 ignored, at the base and Tasks 1, 2, 4 and 5, in 166.09 to 205.02 s;
  CI's `clang-18` command 3 passed at Tasks 2 and 4, S1 == S2 == S3
  12,828,752 and then 12,856,536 bytes, N's `.ll` 13,046,383, in 106.37 and
  98.61 s; the release walk at Task 4, "164 passed, 11 excluded"; `PGW`
  2,370,100 bytes at Task 2; the notices `b0143910...` by `inventory.sh` at
  Task 3 (5.685 s), `dependencies.md` unchanged by it;
  `inventory.sh --check` and `cargo-deny`'s licences, bans and sources at
  Tasks 3 to 7; the lock `b21f30d1...` from Task 1 on; `redate.sh` writing
  2026-12-16 at Tasks 7 and 8, and a wrong day `redate: FAILED`; Task 8's
  `cites: ok 7, paths 26`, `thai: ok 31` and the CHANGELOG's notes, 253
  lines and 0.5.0's 627 unchanged; `recchk69.py` `recchk: FAILED (1)`, on
  ADR 0069's `--repo <owner>/nova` (ruling (ag), decision 64). The lowest
  disk reading 16,402 MiB, right after `S`'s third run at Task 7; at least
  18,660 before every third run; no `dedup.py`. **Replay B,** Task 9's
  Steps 1 to 6 at `1dc0d735` (below). What the two found was this plan's
  text, eleven points, each fixed in it (decision 66).
- **At the last commit** (Task 9, Steps 1 to 6, replay B, at `1dc0d735`,
  2026-12-16, with ruling (ag)'s `recchk69.py`): `mutants69.py` `152
  mutants, 65 of them code mutants`, as it then stood, every old text
  there; the suite with `RUST_BACKTRACE=1` exported, `1376 1 8`, `2 0 0`
  and `1629 0 1`: `3007 1 9 119`, the IPv6 test the one failure (its
  backtrace printed), in 135.9, 1.4 and 263.1 s, `fuzz.rs` 7 passed in
  10.66 s; `selfhost.rs` 73 passed, 3 ignored, in 185.37 s; `cargo fmt`,
  both Clippy commands, the wasm32 Clippy and `nova fmt --check std
  examples selfhost` clean; no `.snap.new`; Rust 1.78's `cargo check
  --locked --workspace --offline` under `-D warnings` clean in 38.89 s, 157
  crates, nothing downloaded, its target 297 MiB, removed; against
  `b99e0134`, the manifests and the lock exactly the Tech Stack's (the
  lock's 32 lines), the workflows and the script exactly Tasks 3 and 6's,
  and no `.nova` file, snapshot, build script or tool; CI's `clang-18`
  command 3 passed in 103.97 s, S1 == S2 == S3 12,856,536 bytes (the debug
  runtime), N's `.ll` 13,046,383, S1 by S0 14.96 s; the release walk "164
  passed, 11 excluded" in 27.25 s; `PGW` 2,370,100 bytes;
  `inventory.sh --check` passing (5.87 s); `cargo-deny`'s licences, bans
  and sources ok, four duplicates warned, and its advisories ok, offline;
  the records' checks (each day `redate: ok`, a wrong day `redate: FAILED`,
  `cites: ok 7, paths 26`, `thai: ok 31`, `recchk: ok`); the 152 mutants,
  150 as expected (144 caught by exactly the tests or checks they name,
  M5.11, M5.29 and M6.50 surviving and M2.9, M6.51 and M7.13 green, each as
  named), M2.15 and M5.31 `CAUGHT OTHERWISE`, the first by the script's
  name for its build and the second by the hash seed, both now fixed in
  this plan's script (decision 66), every tree clean after each, 1,567 s by
  the lines (M5.6 the longest, 152 s); against `b99e0134`, `66 files
  changed, 11284 insertions(+), 121 deletions(-)`, `git diff --check` clean
  outside the notices, whose two lines of licence text it reports
  (`THIRD-PARTY-NOTICES:282`, `:2197`); against `12af225d`, the 21 dated
  lines. The lowest disk reading 16,399 MiB, right after `S`'s third run.
  On 2026-12-17, at the same commit, this plan's two added mutants ran once
  each, M2.19 and M3.23 `caught, as expected`, the script now `154 mutants,
  67 of them code mutants` (decisions 66 and 69).
- **The rehearsal** (decision 73): this plan's text as replay A followed
  it, its patches inlined, in a detached worktree on `b99e0134` under
  `$P/plan66/rehearsal/`, removed after, with no build: 105 of the plan's
  commands, each checked against the plan's text, and 21 of the rehearsal's
  own (the here-documents sourced by line range, both ends checked; the env
  file; the index files copied in place of `curl`; the tree checks), every
  commit dated the run's day at 12:00 UTC; once with every day 2026-12-16
  and once with every day 2026-12-17 (`$P/plan66/rehearsal-2026-12-16.log`
  and `-17.log`), each ending `treecheck: ok`: the plan's commit with the
  amendment headed with the day; Tasks 1 to 6's trees `dd1c5c16`'s to
  `68220868`'s exactly; Task 7's `2d22978e`'s but for 3 dated lines in 3
  files and Task 8's `12af225d`'s but for 21 in 17, each the placeholder
  made that day; `docs/superpowers` the plan and the spec's amendment as
  written; each message decision 67's subject and the two trailers. Across
  a turned day, on this plan's text after fact-check 1, six runs on
  2026-12-17, the day turning at the plan's commit, Task 7's and Task 8's,
  each dated before midnight and checked or committed after: each turn set
  right by this plan's own commands, each run ending `treecheck: ok`, every
  dated line its own task's day (decision 73).
- **What the checks left standing,** each handed on: macOS and Windows (the
  fuzz programs' loopback exchanges, `nova run`'s cost per program, the
  canary's `0.0.0.0` there, the scanner and the inventory over CRLF
  checkouts); `inventory.sh` under `gawk` (ruling (k)); the Dependencies
  job's first build of `cargo-deny` and its cache; the advisories against
  the database of the pull request's day (K13); GitHub's reading of every
  workflow and the pins' commits at each job's set-up (ruling (r)); the
  `attest` and `publish` jobs and the `advisories` caller, which run on a
  tag alone, their first run the next real release's (K22); the MSRV job's
  cold check, with no `rust-cache`; the Selfhost lines (decision 80); the
  optimised playground and the browser tests (decision 84); the package
  gate, which needs the network; and what no test holds (decision 85).

## Global Constraints

- **The workspace's minimum Rust stays 1.78,** edition 2021. CI's MSRV job
  runs `cargo check --locked --workspace` under `RUSTUP_TOOLCHAIN=1.78.0`
  with `RUSTFLAGS=-D warnings`, which checks the code but not the tests.
  **Here that toolchain is named `1.78`,** and every command names it so,
  `RUSTUP_TOOLCHAIN=1.78`: the name `1.78.0` makes rustup install a
  toolchain from the network, as it did in 6.5b's prototype and again in
  this one's part 1 (Checked), and the env file's `RUSTUP_AUTO_INSTALL=0`
  makes such a slip fail, "not installed", instead (ruling (ab), decision
  59). The diff adds 5,445 lines of Rust in 30 files and removes 17: 483 in
  `src` files (`resolve.rs`' 317, its unit tests among them, `net.rs`' 98,
  and the roots' attributes) and 4,962 in test files (`security.rs`' 2,496
  and `fuzz.rs`' 2,385 among them). A scan of the patches' added Rust lines
  (this plan's, 2026-12-16) for the forms stabilised after 1.78
  (`Option::is_none_or`, `LazyLock` and `LazyCell`, `std::path::absolute`,
  inline `const` blocks as expressions, `&raw`, `unsafe extern` blocks,
  `Option::take_if`, `split_at_checked`, `iter::repeat_n`, `#[expect]`,
  `core::error`, `fs::exists`, `isqrt`, `get_or_insert_default`,
  `is_sorted`, `trim_ascii`, `Vec::pop_if`, `get_disjoint_mut`, let chains,
  async closures, `as_chunks`, `extract_if`, `NonZero<T>`, `unbounded_shl`,
  `iter::chain`, `PanicHookInfo`) found none outside a string: the three
  `unsafe extern` lines are the scanner's unit's snippet, inside a raw
  string, and the one `const { ... }` is a `thread_local!` initialiser
  (1.59). The newest forms are 1.74's `io::Error::other` (a `resolve.rs`
  test) and 1.73's `div_ceil` (`fuzz.rs`), beside 1.70's `is_some_and` and
  `is_ok_and` and 1.65's `let ... else`. `rustls` 0.23.47, `rustls-webpki`
  0.103.17, `serde` and `serde_core` 1.0.230 and `serde_json` 1.0.157
  declare Rust 1.71, `pulldown-cmark` 0.13.6 1.71.1 and `pin-project-lite`
  0.2.19 1.37; `zeroize` stays at 1.8.2 (1.9 asks for 1.85), and
  `.cargo/config.toml`'s `incompatible-rust-versions = "fallback"` keeps a
  stable `cargo update` on what 1.78 builds, though no step here runs one.
  1.78's check ran clean on the final lock, online, in 21.75 s (the main
  session, 2026-12-13), and with cargo offline in prototype part 1 (33.89 s
  by cargo; the run's 42 s of wall time held rustup's download of the
  toolchain `1.78.0` it named, ruling (ab)) and in the replay (38.89 s);
  Task 9 runs it offline at the last commit (decision 75).
- **The dependencies are the user's, and the lock moves only as Task 1's
  block moves it** (K4, K25 to K28; decision 70). `Cargo.lock`'s sha256 is
  `aa688d5a602a1804590a8ac52d4ee6f3c834f887ea1fd47aaeff4b7cdad5afd2` at
  `b99e0134` (`git show b99e0134:Cargo.lock | sha256sum`) and in Task 0;
  Task 1's block makes it
  `b21f30d13219b7313eed2c08d60796d84afaffa8b292b7d70fc5ccc1813043d7`, and
  so it stays to the end: Task 2's feature line in `nova-lexer`'s manifest
  leaves it as it is. Every cargo command passes `--locked`, so none can
  rewrite it (the main session's two `cargo update`s at Task 1 aside, the
  lock restored at once: decision 70); each task checks the sha256 after
  its blocks, and Task 9 checks that no manifest, lock, workflow or
  `.github` script line differs from `b99e0134` but the Tech Stack's and
  Tasks 3 and 6's (Task 3's `inventory.sh` and `release.yml`'s pack step,
  Task 6's workflows). If a step seems to need another change of the kind,
  stop that task and ask the user, through the main session.
- **No `unwrap()` outside test files and `#[cfg(test)]`** in Rust. **No
  runtime function the compiled code calls can panic or unwind into a
  poll:** Task 4's code keeps to what `no_resolve_function_can_panic` and
  `no_net_intrinsic_can_panic` allow, no `format!` and no `unwrap()`, the
  connect rule's words a constant. No `.nova` file changes, std's or any
  other (the stability snapshots stay): `std/lib.rs`, the `nova-std`
  crate's Rust root, gains its `forbid` alone.
- **Host builds select the whole workspace,** `--workspace`, with
  `--test NAME`, `--lib` or `--exclude CRATE` to narrow it, never `-p`
  (cargo would build and link a copy of every test executable for each `-p`
  selection). The wasm32 commands alone take `-p nova-playground`, as CI's
  Playground job writes them: `PGW` (Conventions) and the job's wasm32
  Clippy, each into the wasm32 target's own directory. `cargo fmt --all` is
  written as CI writes it, and the Clippy commands as CI writes them with
  `--workspace` added.
- **No new rustup target or toolchain, no npm install, and no network but
  what a step names; the executor's steps name none.** Here: Rust 1.97.0
  (stable) with the `wasm32-unknown-unknown` target and 1.78 (`x86_64`
  alone); Node 22; `clang-18` 18.1.3; `mawk` 1.3.4 as `awk`, and no `gawk`;
  no `wasm-opt`. The env file exports `CARGO_NET_OFFLINE=true`, so no cargo
  command reaches the network, Task 9's Rust 1.78 check among them;
  `inventory.sh` runs offline, every package of the lock being in cargo's
  cache here (the split's runs). **`cargo-deny` runs offline,** as
  prototype part 2 ran it: the prototype's binary, 0.22.3, and its copy of
  RustSec's database at `9af89d8dc6de67777f9d58b78106c8add835ea2b`
  (2026-12-11), each copied into `$P/exec66/` by Task 0, with `--frozen`,
  its advisories through a copy of `deny.toml` that names that copy as its
  `db-path`, outside the tree (Conventions; decision 76). The steps that
  reach the network are the main session's: Task 1's first step, the index
  entries read and K4's two updates run again and undone (decision 70), and
  its GitHub steps (decision 81).
  **Tests never touch the internet:** the inventory, workflow and citation
  tests read files; the five fuzz programs listen and connect on
  `127.0.0.1` alone, under `NOVA_TEST_LOOPBACK_ONLY`, so that every lookup
  but `localhost`'s fails at once with no DNS and every connect to an
  address outside loopback fails before its socket, and the two that
  connect check the connect rule by their canary before any input; each
  program stops with exit 2, before any request, if the variable is unset;
  the runtime's new unit tests answer every lookup with the tests' resolver
  and make every connect the rule should refuse under
  `CONNECT_PENDS_FOR_TEST`, and take `192.0.2.1`, `2001:db8::1`, `0.0.0.0`,
  `::`, `::ffff:127.0.0.1`, `127.1.2.3` and `::1` as addresses alone, with
  no packet off the machine; the URL target's seeds name `example.com`,
  `192.0.2.7` and `2001:db8::7`, which the rules refuse before any lookup
  or socket. No step runs `cargo update`, `cargo fetch`, `cargo install`,
  `nova login`, fetches a package or calls GitHub but the main session's.
- **Temporary names are fixed.** The tests the diff adds use these, each
  under the system's temporary directory (`TMPDIR`, Conventions):
  `nova-fuzz-<target>-<seed>` and `nova-fuzz-<target>-<seed>-home`, each
  target's program and its fresh `NOVA_HOME`, made afresh for each run;
  `nova-fuzz-<target>-<seed>-<index>.txt`, the input a failure names, to
  replay; and `nova-fuzz-front-end.current`, the in-process target's next
  index. `inventory.sh --check` works in a `mktemp -d` directory under
  `TMPDIR`, which its `trap` removes. `$NOVA_HOME` is the env file's, and
  each test that needs a fresh one makes its own, as before.
- **Never clean the system's own temporary directory's `nova-*` entries:**
  `nova test` keeps built binaries in `nova-test-bin` under the temporary
  directory, and other runs' directories, outside this plan's `TMPDIR`, are
  there; `cleantmp` empties this plan's `TMPDIR` alone.
- **insta writes nothing here.** No snapshot changes in 6.6 (spec §3.13:
  the pull request's diff holds no `.snap` file). The env file unsets `CI`,
  `TF_BUILD` and every `INSTA_` variable insta 1.48.0 reads, so no run
  updates one. No mutant's run reaches an insta snapshot: the mutants run
  `security.rs`', `install_scripts.rs`' and `fuzz.rs`' tests by exact name,
  the runtime's library tests by name (`resolve::tests::` and one
  `net::tests::` test), `inventory.sh --check` and `cargo-deny`, none of
  which uses insta, and nothing sets `CI=1` for them; `mutants69.py`'s
  clean-tree check after each mutant would list a `.snap.new` (decision
  66). `git status --short` lists only the task's files after every run,
  and each task's checks count the `.snap.new` files, `0`.
- **`RUST_BACKTRACE` is `0` in every shell here** (Conventions), and `1`
  for Task 9's runs at the last commit: CI's workflow sets
  `RUST_BACKTRACE: 1` for every job (`.github/workflows/ci.yml`'s top
  `env:`), so the whole suite, `selfhost.rs`, the `clang-18` command and
  the release walk run once with it, as the Test and Selfhost jobs run
  them.
- **The process limit.** Every test, mutant and suite runs under the cap of
  the Conventions. libtest runs `fuzz.rs`' six targets on threads of their
  own; the in-process target runs each input on a worker thread with a 5 s
  deadline, a late one left behind; each of the five programs is one
  `nova run`, the URL and response-head targets' with a server task over
  loopback. `resolve.rs`' child test runs the test binary once more.
- **Work in one tree.** Never build in another worktree, and never run two
  suites, or a suite and `SH`, at once: the tests' fixed directories are
  shared.
- **Keep `df -m /` at 6,451 MiB or more at every reading,** so that no
  build comes near 6,144 MiB (6 GiB), the floor 5.6a's and 5.6c's plans set
  for this machine. `S`'s third run makes about 2.5 GB of the tests' fixed
  temporary directories under `TMPDIR` (part 4's `cleantmp` removed 2,640
  MB), so `cleantmp` (the env file's) removes them before each of `S`'s
  three runs and before `SH`; the disk check (Conventions) runs before
  every build and every run, one reading before a `cargo build` and the
  workspace's test build that follows it at once, and is logged again right
  after every run of `S` and every `SH`. **Before `S`'s third run it must
  read at least 9,000 MiB** (6.5a's decision 34): under 9,050, first `rm
  -rf "${P:?}/exec66/msrv-target"` if it is there, then `dedup.py` (Task 0,
  Step 1), each between commands, never while one runs, then the check
  again; still under 9,000: stop and ask the main session. **Any reading
  under 6,451 MiB,** before or after anything, is a stop: `cleantmp`, the
  reading in the ledger, and the main session asks the user. Never
  `cargo clean`. This machine read 19,116 MiB on 2026-12-16 with the
  split's runs beside it; the prototype's lowest was 19,786 (part 1, with
  the base's worktree and its target beside the tip's) the split's 18,513
  (right after `S`'s third run at Task 7's docs) and the replays' 16,399
  (right after `S`'s third run at the last commit), so neither stop is
  expected (decision 78).
- **The plan's removals, each by a literal path or a `"${VAR:?}"` one,**
  never the system temporary directory's `nova-*`: `cleantmp`'s
  `find "${TMPDIR:?}" ...` (the env file); `dedup.py`'s, each executable by
  its literal path (Task 0, Step 1); the mutants' script's emptying of
  `TMPDIR` before each build and run, only when `TMPDIR`'s real path lies
  inside `$P`'s (an empty value, `/`, the system's temporary directory,
  `$P`
  itself or a path outside it is refused, nothing is removed and the
  mutant's log says so); and the directories Task 9 makes for itself under
  `$P/exec66/` (Rust 1.78's target, `"${P:?}/exec66/msrv-target"`), each
  removed by its full path in the step that made it. Nothing else is
  removed, and nothing under `$P/proto66/`, `$P/split66/`, `$P/r66/` or
  `$P/plan66/` is written or removed.
- **Never use the Write or Edit tool for text that holds a backslash-u
  escape,** a backslash and `u` followed by four hex digits or by a code in
  braces: they decode the escape into the character. None of this plan's
  blocks or scripts holds one, and none may come in; copy the blocks by
  `patch_block`, from the committed plan, and never retype a block or edit
  this plan with those tools.
- **No patch adds a CR, a NUL or trailing whitespace,** and none ends a
  file with a blank line, so `git apply` prints nothing (decision 68).
- **Nothing writes into the repository but this plan's commit** (the step
  before Task 0: the plan and the spec's amendment), **the main session's
  two `cargo update`s at Task 1, the lock restored by
  `git checkout -- Cargo.lock` at once (decision 70), the patches,
  `inventory.sh`'s writing of `THIRD-PARTY-NOTICES` (Task 3), `redate.sh`
  (Tasks 7 and 8), the mutants' script,** whose mutants each edit files for
  the length of a run and restore them with `git checkout --`, the tree
  checked clean before and after each (Task 9), **and the fixes of Task 9:
  the review's, and what this pull request's CI calls for, on the user's
  word,** each committed as its step says.
- **The records' rule** (the spec's header): every record names `main`'s
  commits only, by 8 characters, and other repositories' commits where they
  are the subject (the advisory database's, the actions' pins: ruling (v));
  pull request numbers and the repository's own name, `<owner>/nova`, are
  allowed (ruling (ag), decision 64); no `proto/` or `split/` branch or
  commit, no local or scratch path, no person's name or email, no model
  identifier; no record names a CI run of its own pull request; the user's
  words quoted as given, in Thai (ruling (t)). The records name `1b267032`
  and `4fe11d55`, and #160; Task 8's checks hold the rule.
- **Push and open the pull request on the user's word only.** Task 9 stops
  before any push, and the main session asks the user. **After the push,
  nothing is amended or force-pushed without the user's word.**
- **Merge by rebase, on the user's word only,** pinned to the head (`sha`,
  the full 40 hex digits), after checking that `main` has not moved
  (`1b267032`). Never enable auto-merge. Nothing is published and no tag is
  made (K22): the Release workflow runs on this pull request, its
  `advisories`, `attest` and `publish` jobs on a `v*` tag alone (decision
  80).
- **The main session, not a subagent, does every GitHub action and asks the
  user each question:** how to execute this plan (the step before Task 0),
  a target yanked on the day of Task 1's step (K4, decision 70), an
  advisory that CI finds and the prototype did not (K13), the push and
  the pull request, a Selfhost line crossed, the fuzz binary past about 30
  s on a system (K5), and the merge (Task 9). It pushes and fetches with
  git (`git push -u origin claude/loving-archimedes-frtf5q-66`,
  `git fetch origin main`, each retried with backoff on a network error)
  and does everything else with `gh api` REST (decision 81): GraphQL is
  refused, so `gh pr`, `gh issue` and the other porcelain fail, and none is
  used. A push, fetch or write refused by a permission or safety rule, or
  by the proxy (an HTTP 403 on a write), stops that action: the main
  session tells the user and never works around it. A helper agent that
  reads CI's logs is read-only and writes nothing to GitHub.
- **This machine is Linux,** with `mawk` and no `gawk`. macOS and Windows
  results come from CI, and `gawk`'s, on CI's Ubuntu, from the Dependencies
  job (ruling (k)); what differs there is reasoned from the code (Review
  Focus 12).

## Conventions

- **Scratch directory:** `$P` is the session's scratch directory, outside
  the repository, exported by the env file below: the plan's scripts read
  it from the environment.
- **The executor's directory:** `$P/exec66/`. Every script this plan
  writes, every commit's message, every output and every log goes there:
  the mutants' `mut/`, the temporary files' `tmp/`, the fresh `home/`, the
  disk checks' `logs/df.log`, `cargo-deny`'s copy and the database's,
  `adb-root/` (Task 0), CI's summaries `ci-<run>.txt` and their logs `ci/`.
  Two things are kept outside it: the ledger, `$P/ledger-66.md`, and the
  env file, `$P/env66-exec.sh`. `$P/r66/` (the research), `$P/proto66/`
  (the prototype), `$P/split66/` (the split) and `$P/plan66/` (this plan's
  drafts) hold the evidence this plan cites: nothing here writes into them,
  and Task 0 copies from `$P/proto66/` what it needs.
- **The ledger:** `$P/ledger-66.md`. Every ruling made while executing goes
  there, with its cost if wrong; so do each task's figures, and each of the
  user's words in the step before Task 0, Task 9 and Task 10, in their
  words.
- **The env file:** `$P/env66-exec.sh`, sourced at the start of every tool
  call (`source "$P/env66-exec.sh"`): each tool call is a fresh shell. Its
  text, with `P` the scratch directory's path and the repository's own:

  ```sh
  # Phase 6.6 execution shell setup: the plan's Conventions (root, cgroup v1), with PLAN the committed plan.
  P=<the scratch directory>; export P; cd <the repository>
  CG=/sys/fs/cgroup/pids/nova-limit; mkdir -p "$CG" && echo 600 > "$CG/pids.max" && echo $$ > "$CG/cgroup.procs"
  grep -q nova-limit /proc/self/cgroup || { echo "NOT IN nova-limit: stop"; return 1 2>/dev/null || exit 1; }
  mkdir -p "$P/exec66/logs" "$P/exec66/tmp" "$P/exec66/home"
  export CARGO_INCREMENTAL=0 NO_COLOR=1 RUST_BACKTRACE=0 NOVA_HOME="$P/exec66/home" CARGO_NET_OFFLINE=true RUSTUP_AUTO_INSTALL=0
  export PYTHONUTF8=1 GIT_PAGER=cat TMPDIR="$P/exec66/tmp"
  unset NOVA_RUNTIME_LIB NOVA_REQUIRE_NODE NOVA_REQUIRE_CLANG NOVA_CLANG NOVA_EMBED_RUNTIME CARGO_PROFILE_DEV_OPT_LEVEL RUSTFLAGS
  unset NOVA_TEST_TLS_ROOTS NOVA_TEST_LOOPBACK_ONLY NOVA_FUZZ NOVA_SELFHOST_FUZZ NOVA_GC_STRESS RUSTUP_TOOLCHAIN
  unset CI TF_BUILD INSTA_UPDATE INSTA_FORCE_UPDATE INSTA_FORCE_UPDATE_SNAPSHOTS INSTA_FORCE_PASS INSTA_REQUIRE_FULL_MATCH INSTA_OUTPUT
  unset INSTA_WORKSPACE_ROOT INSTA_PENDING_DIR INSTA_GLOB_FAIL_FAST INSTA_GLOB_FILTER INSTA_TEST_RUNNER INSTA_TEST_RUNNER_FALLBACK
  unset INSTA_SNAPSHOT_REFERENCES_FILE INSTA_WARNINGS_FILE INSTA_DIFF_TOOL INSTA_CARGO_INSTA INSTA_YAML_BLOCK_STYLE
  export PLAN=docs/superpowers/plans/2026-12-14-phase-6-6-hardening.md
  SH() { cargo test --locked --workspace --test selfhost -- "$@"; }
  S() { NOVA_REQUIRE_NODE=1 cargo test --locked --workspace --no-fail-fast "$@"; }
  PGW() { cargo build --locked -p nova-playground --profile playground --target wasm32-unknown-unknown "$@"; }
  cleantmp() { find "${TMPDIR:?}" -mindepth 1 -maxdepth 1 -exec rm -rf {} +; }
  dfchk() { { echo "$1"; df -m / | tail -1; } >> "$P/exec66/logs/df.log"; tail -n 1 "$P/exec66/logs/df.log"; }
  deny() { "$P/exec66/cargo-deny" --frozen "$@"; }
  denyadv() {
    sed "s|^\[advisories\]\$|[advisories]\ndb-path = \"$P/exec66/adb-root\"|" "$1" > "$P/exec66/deny-adv.toml" &&
    [ "$(grep -c '^db-path = ' "$P/exec66/deny-adv.toml")" = 1 ] &&
    deny --config "$P/exec66/deny-adv.toml" check advisories
  }
  block() {
    awk -v name="$1" '
      $0 == "<!-- patch " name " -->" { grab = 1; next }
      grab && /^````diff$/ { inside = 1; next }
      inside && /^````$/ { exit }
      inside { print }
    ' "$PLAN" > "$P/exec66/$1.patch"
  }
  patch_block() {
    block "$1" && git apply --check "$P/exec66/$1.patch" && git apply "$P/exec66/$1.patch"
  }
  ```

  So `S` runs the whole suite without `selfhost.rs`, as the Test job runs
  it; `SH` runs `selfhost.rs`, as the Selfhost job does; `PGW` builds the
  playground for the browser as the Playground job does (`-p` for the
  wasm32 commands alone, Global Constraints); `cleantmp` removes the tests'
  fixed directories and files under `TMPDIR` (nothing else is kept there);
  `dfchk LABEL` is the disk check (below); `deny ARGS` runs `cargo-deny`
  0.22.3 offline (`--frozen`: `--locked` and `--offline`) on the tree's
  `deny.toml`, and `denyadv FILE` its advisories with `FILE`, a `deny.toml`
  outside the tree, given the database's copy as its `db-path` (below); and
  `patch_block NAME` writes a block of this plan to `$P/exec66/NAME.patch`
  and applies it with plain `git apply`. `TMPDIR` keeps every temporary
  file under `$P/exec66/`; `NOVA_HOME` keeps a run by hand off `~/.nova`;
  `CARGO_NET_OFFLINE` keeps cargo, and `cargo-deny`'s own `cargo metadata`,
  off the network; `RUSTUP_AUTO_INSTALL=0` keeps rustup from installing a
  toolchain a command names that is not here, which then fails, "not
  installed" (ruling (ab)); `PLAN` is exported, so a script started from
  the shell
  reads it. The `unset` lines name, beside 6.5b's,
  `NOVA_TEST_LOOPBACK_ONLY` (the fuzz harness sets it on each program it
  runs, and `resolve.rs`' child test sets it on the child, whose test does
  nothing when it is unset: set in the shell, the parent would run the
  child's checks too), `NOVA_FUZZ` (set, it runs one target on another seed
  and count, never the fixed seeds) and `NOVA_SELFHOST_FUZZ` (the same for
  `selfhost.rs`' fuzzers); then 6.5b's `NOVA_TEST_TLS_ROOTS`,
  `NOVA_GC_STRESS` and `RUSTUP_TOOLCHAIN` (only Task 9's Rust 1.78 command
  sets it, to `1.78`), `CI`, `TF_BUILD` (insta's other sign of CI) and the
  seventeen `INSTA_` variables insta 1.48.0 reads.
- **The process limit.** The env file joins the pids control group
  `nova-limit` (root, cgroup v1, as the prototype and the split ran) capped
  at 600 tasks, threads as well as processes, and stops if the shell is not
  in it. The 5.6a plan's Conventions
  (`docs/superpowers/plans/2026-11-22-phase-5-6a-the-bootstrap-gate.md`)
  give the forms for cgroup v2 and for a user other than root. A container
  that restarts loses the group: the env file makes it again.
- **The disk check,** logged, one line, its label naming the task, the step
  and what comes next: `dfchk "Task 4 Step 5, before S's third run"`. It
  prints the line just logged; its fourth field is the MiB free. It runs
  before every build (each toolchain's: `cargo build`, `cargo test`,
  `cargo clippy`, `cargo check`, `PGW`, and the mutants' runs, which build
  and log their own; a `cargo build --locked --workspace` and the `cargo
  test --locked --workspace --no-run` that follows it at once, as each
  step's build writes them, take one reading, before the pair) and before
  each of `S`'s three runs and `SH`, each after `cleantmp`; and again right
  after each of `S`'s runs and each `SH`. Each step that builds writes it
  as a command in the step's own block, just before the build, with the
  step's own label. Every reading must be at least 6,451 MiB: one under it,
  before or after anything, is a stop (`cleantmp`, the reading in the
  ledger, and the main session asks the user). Before `S`'s third run it
  must be at least 9,000 MiB, and under 9,050 `rm -rf
  "${P:?}/exec66/msrv-target"` if it is there, then `python3 -I
  "$P/exec66/dedup.py"` (Task 0, Step 1), then the check again; still under
  9,000, stop and ask the main session.
- **Commits.** Each task's message is written to
  `$P/exec66/msg-66-<task>.txt` by its here-document: the subject the task
  names (spec §7's, as the amendment has item 3's), a blank line, and these
  two trailer lines, exactly:

  ```
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
  ```

  Then `git add -A`; `git status --short` lists only the task's files; and
  `git commit -F "$P/exec66/msg-66-<task>.txt"`. **A task with a tests
  block and a code block makes one commit, after both** (decision 67), Task
  3's with the notices it writes after its code block; the split's commits
  are one a patch so that each can be applied and checked, and `main`'s
  history keeps one green commit a task. Every commit of this plan ends
  with those two lines: the plan's own, each task's and the review's fixes
  (Task 9). The pull request's body ends as Task 9 gives it. No model's
  name or identifier goes in any artifact but those two trailer lines,
  wherever this plan writes them (each commit's message, the here-document
  that writes it, the block above, and the records' check's list of the two
  lines it skips in the message it reads, Task 8), and the pull request
  body's last three lines, its attribution (Task 9, in the body and its
  here-document): no other line of a commit, file, pull request, comment or
  the ledger names one.
- **Timeouts, and nothing in the background.**
  - **A tool's timeout is in milliseconds:** at least the command's stated
    time plus half again, never under 120000 (120 s) and at most 600000
    (600 s). A command whose stated time, with half again, passes 600 s is
    split into runs that each fit.
  - Run every command in the foreground: never with `&`, `nohup` or a
    tool's background mode. A block of several commands runs one command at
    a time. Long runs write their output to a log under `$P/exec66/`, read
    after.
  - If a command is killed by its timeout, or the shell or the container
    restarts, restore what it left: after a killed mutant run,
    `git checkout --` of the mutant's files (the mutants' script names
    them); then `git status --short` must list only the task's applied
    patches' files before anything goes on, and the build runs again, so
    that no stale `nova` is left in `target/debug`.
  - **Nothing is left running.** No step starts a server or a browser of
    its own; the fuzz programs' listeners are their own `nova run`'s, which
    each program ends, and a program past its child limit (60 s) is killed
    by the harness. After a killed command, `ps -eo stat=,args= | grep -v
    '^ *Z' | grep -c '[t]arget/debug/nova'` prints 0 (a zombie, state `Z`,
    is left out) before anything goes on.
- **`S` in three runs,** everywhere, as CI's Test job counts it and the
  prototype ran it, each run a tool call of its own, holding three lines of
  this block: `cleantmp` and the disk check before the run (at least 9,000
  MiB before the third, and `dedup.py` first under 9,050), the run, and the
  check again right after it; each step's own label in place of
  `Task 4 Step 5`, and its own prefix in place of `s4`; then the count:

  ```sh
  cleantmp; dfchk "Task 4 Step 5, before S's first run"
  S --lib --bins > "$P/exec66/s4-a.txt" 2>&1                                       # the libraries' and binaries' tests
  dfchk "Task 4 Step 5, right after S's first run"
  cleantmp; dfchk "Task 4 Step 5, before S's second run"
  S --doc > "$P/exec66/s4-b.txt" 2>&1                                              # the doc tests
  dfchk "Task 4 Step 5, right after S's second run"
  cleantmp; dfchk "Task 4 Step 5, before S's third run"
  S --test '[!s]*' --test 's[!e]*' --test 'se[!l]*' > "$P/exec66/s4-c.txt" 2>&1    # every integration test but selfhost.rs
  dfchk "Task 4 Step 5, right after S's third run"
  cat "$P/exec66/s4-a.txt" "$P/exec66/s4-b.txt" "$P/exec66/s4-c.txt" | grep '^test result' | awk '{p += $4; f += $6; i += $8; n += 1} END {print p, f, i, n}'
  grep -c 'Running tests/selfhost.rs' "$P/exec66/s4-c.txt"                          # 0
  grep '^test .* FAILED$' "$P/exec66/s4-a.txt" "$P/exec66/s4-c.txt" | sed 's/^[^:]*://'
  ```

  The third glob, `'se[!l]*'`, is `security.rs`', which `'s[!e]*'` leaves
  out (ruling (b)); **at Task 0 and Task 1 the third run takes the first
  two globs alone,** since before Task 2 no target matches `'se[!l]*'`, and
  cargo stops at once, "no test target matches pattern `se[!l]*`", exit 101
  (ruling (z)). From Task 2 on, `grep -c 'Running tests/security.rs'` on
  the third run's log prints 1, and from Task 5 on `grep -c 'Running
  tests/fuzz.rs'` prints 1. The last line but two prints the passed, failed
  and ignored tests and the `test result:` lines; the last, the failures:
  on this machine
  `net::tests::an_ipv6_connect_parks_on_its_first_poll_and_then_establishes`
  alone (it has no IPv6). A difference from an Expected is recorded in the
  ledger; a failure of any other test is decision 86's: that run once more,
  then the test alone five times, each logged, and a stop if it fails
  again. The prototype's and the split's times varied by tens of seconds
  from session to session (`SH` 191.53 to 261.60 s on trees that differ by
  documents and tests), and the replays' times differed from theirs (`SH`
  166.09 to 205.02 s; decision 66): a time is a record, not a check, and
  each step gives the split's and the replay's, on this machine.
- **The build.** Each "Run" step starts with the disk check, then `cargo
  build --locked --workspace`, which ends with `Finished` and no warning,
  then `cargo test --locked --workspace --no-run`, each a command of its
  own, so that none of `S`'s three runs holds a build. A narrower run after
  them, one that selects a test target or two (`S --test security ...`,
  `S --test fuzz ...`, the release walk), may first compile `nova-cli`
  again for a few seconds: expected, not a difference (6.5b's replay: 1.10
  to 3.91 s). **`SH`** has a build of its own, `cargo test --locked
  --workspace --test selfhost --no-run`, and runs as the prototype ran it,
  each line a command of its own, each step's own label and log in place of
  `Task 4 Step 5` and `sh-4.txt`:

  ```sh
  dfchk "Task 4 Step 5, before the selfhost build"
  cargo test --locked --workspace --test selfhost --no-run
  cleantmp; dfchk "Task 4 Step 5, before SH"
  SH > "$P/exec66/sh-4.txt" 2>&1
  dfchk "Task 4 Step 5, right after SH"
  grep '^test result' "$P/exec66/sh-4.txt"
  ```

  **CI's `clang-18` command,** at Tasks 2 and 4 and at the last commit, the
  Selfhost job's two Linux steps' tests in one command, its log read for
  S1's size and N's `.ll`:

  ```sh
  cleantmp; dfchk "Task 4 Step 5, before the clang-18 command"
  NOVA_REQUIRE_CLANG=1 NOVA_CLANG=clang-18 cargo test --locked --workspace --all-features --no-fail-fast --test selfhost -- --ignored --exact --nocapture s1_builds_the_golden_suite n_build_answers_as_s0_does_with_clang the_bootstrap_holds_s1_s2_s3 > "$P/exec66/clang-4.txt" 2>&1
  grep -E '^test result|^s1 golden|^bootstrap: S1' "$P/exec66/clang-4.txt"
  ```

  It prints "s1 golden: 164 passed, N excluded, ..." and "bootstrap: S1 ==
  S2 == S3, N bytes each; N's .ll the same from S0, S1 and S2, N bytes",
  with the debug runtime, here as in the split. Then **the release walk,**
  at Task 4 and at the last commit, with its disk check:

  ```sh
  cleantmp; dfchk "Task 4 Step 5, before the release walk"
  NOVA_REQUIRE_CLANG=1 NOVA_CLANG=clang-18 S --test run_tests -- release_golden_suite --nocapture > "$P/exec66/release-4.txt" 2>&1
  grep 'release golden' "$P/exec66/release-4.txt"
  ```

  It prints "release golden: 164 passed, N excluded, ...".
- **`cargo-deny` and the inventory** (decision 76). Each a command of its
  own, from the repository's root, as the steps write them:
  - `deny check licenses bans sources`, from Task 3 on: the tree's
    `deny.toml`, offline; it prints four `warning[duplicate]` blocks
    (`bitflags`, `hashbrown`, `syn`, `windows-sys`) and ends `bans ok,
    licenses ok, sources ok`, exit 0.
  - `denyadv FILE`: the advisories, offline, against the database's copy,
    with `FILE` (the tree's `deny.toml` from Task 3 on; at Task 1, Task
    3's, taken out of the plan's `t3-code` block, below) copied to
    `$P/exec66/deny-adv.toml` with its `db-path`, never into the tree. It
    ends `advisories ok` and exits 0 when no advisory fails,
    `advisories FAILED` and 1 otherwise. Task 3's `deny.toml` out of its
    block, byte for byte the file the block creates (sha256
    `6ba332bbffa8ca734b2f1014d3fc800e6d7463dc2429674b9decbf46f9a4477f`),
    each a command of its own:

    ```sh
    block t3-code
    awk '/^diff --git a\/deny.toml b\/deny.toml$/ { f = 1; next } f && /^diff --git / { exit } f && /^\+/ && !/^\+\+\+ / { print substr($0, 2) }' "$P/exec66/t3-code.patch" > "$P/exec66/deny-t3.toml"
    sha256sum "$P/exec66/deny-t3.toml"
    ```

  - `bash .github/scripts/inventory.sh --check`, from Task 3 on, about 5 to
    7 s (4.91 to 6.0 s in the replay): it writes
    `docs/security/dependencies.md`'s tables and `THIRD-PARTY-NOTICES`
    afresh in a temporary directory, from `cargo tree` and
    `cargo metadata`, offline, and prints "inventory:
    docs/security/dependencies.md and THIRD-PARTY-NOTICES match the lock",
    exit 0. Without `--check`, at Task 3 alone, it writes both files in the
    tree (decision 71).
- **The patches.** Each task's code is in patch blocks below, each marked
  `<!-- patch NAME -->` and fenced with four backticks, thirteen in all:
  `t1-deps`; `t2-tests`, `t2-code`; `t3-tests`, `t3-code`; `t4-tests`,
  `t4-code`; `t5-tests`; `t6-tests`, `t6-code`; `t7-tests`, `t7-docs`;
  `t8-records`. They are the split's commits, so apply them; do not retype
  them: `patch_block NAME`, which prints nothing. A blank line of a file's
  context is a line holding one space in a patch, as `git diff` writes it
  (11, 0, 26, 12, 0, 4, 3, 2, 1, 9, 1, 25 and 24 in the thirteen blocks, in
  order): expected, not trailing whitespace an added line holds. No block
  ends a file without a final newline, and none holds a line of four
  backticks. The non-ASCII characters the patches add are `§` (every block
  but `t1-deps`), `…` (three, `t2-tests`, in the scanner's messages), `é`,
  `中`, `😀`, `文` and `ſ` (`t5-tests`, the fuzz inputs' atoms), `µ` (two) and
  `—` (one) in `t8-records`, and the Thai of the user's decisions (464
  characters, `t8-records`, ADR 0069's quotes); no block holds a
  backslash-u escape (Global Constraints). `THIRD-PARTY-NOTICES` is in no
  block: Task 3 writes it (decision 71). A block that does not apply means
  the tree differs from the plan's: stop, and record why in the ledger.
- **The scripts.** Every script, and every commit's message, is written by
  a here-document at column 0, each in its own fenced block, into
  `$P/exec66/`: copy each block out by script, its line range checked at
  both ends, or run it as it stands; never retype it.
- **Each task** is test first: Tasks 2, 3, 4, 6 and 7 by their tests'
  block, its run and the expected failure, then the code's or the docs'
  block, its run and the expected pass; where a test cannot fail before its
  code (Task 1, which has no test; Task 4's unit tests, which cannot
  compile before the rule they call; Task 5's targets, whose code exists),
  the step says so, and a run outside the tree, part 3's stubbed run or a
  mutant shows its red (decision 69); Task 8 by its records' checks. Tasks
  1 to 7 then run their checks, each a command of its own:
  - `cargo fmt --all -- --check`, which prints nothing;
  - `cargo clippy --locked --workspace --all-targets --all-features -- -D
    warnings` and `cargo clippy --locked --workspace --all-features --test
    selfhost -- -D warnings`, CI's two commands with `--workspace`, each
    ending with `Finished` and no warning; at Tasks 2, 4 and 6, the
    Playground job's wasm32 Clippy too, as `ci.yml` writes it;
  - `./target/debug/nova fmt --check std examples selfhost`, as the Test
    job's step does, which prints nothing and exits 0;
  - from Task 3 on, `bash .github/scripts/inventory.sh --check` and `deny
    check licenses bans sources`, as above;
  - `sha256sum Cargo.lock`, the task's value (Global Constraints); and
    `find . -name '*.snap.new' -not -path './target/*' | wc -l`, `0`.

  Task 8 changes no file a build or a test reads (decision 74): it runs its
  own checks, and Task 9's suite at the last commit holds it. A difference
  from an `Expected:` is fixed in the smallest way and recorded in the
  ledger as a ruling, with its cost if wrong; a failure outside a task's
  blocks is decision 86's.
- **GitHub, as it is now** (the main session's steps, decision 81). The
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
    'repos/{owner}/{repo}/actions/workflows/ci.yml/runs?branch=claude/loving-archimedes-frtf5q-66&event=pull_request'`
    (for `main` after the merge, `branch=main&event=push`) lists CI's runs,
    `.../workflows/advisories.yml/runs?branch=claude/loving-archimedes-frtf5q-66&event=pull_request`
    the Advisories workflow's and
    `.../workflows/release.yml/runs?branch=claude/loving-archimedes-frtf5q-66&event=pull_request`
    the Release workflow's, both of which run on this pull request
    (decision 80); the one whose `head_sha` is the head's full 40 hex
    digits (`git rev-parse HEAD`, or `main`'s merged head) is the head's,
    the newest if there are more. `gh api
    'repos/{owner}/{repo}/actions/runs/<run>/jobs?per_page=100'` gives a
    run's jobs, each with its id, name and conclusion (one page holds CI's
    21, the Advisories workflow's one and the Release workflow's 10); `gh
    api repos/{owner}/{repo}/actions/runs/<run>` its `status` and
    `conclusion`; `gh api
    'repos/{owner}/{repo}/commits/<sha>/check-runs?per_page=100'` the
    head's checks; `gh api
    'repos/{owner}/{repo}/actions/runs?head_sha=<sha>'` every workflow's
    runs for the head.
  - **Reading the logs.** The main session does not pull whole job logs
    into its own context. A read-only helper agent, given the run's id and
    its jobs' ids, fetches each job log a check needs with `gh api
    repos/{owner}/{repo}/actions/jobs/<job>/logs`, into
    `$P/exec66/ci/<job>.log`, and writes a summary,
    `$P/exec66/ci-<run>.txt`: each log's length; each job's conclusion; the
    `test result:` counts summed for each Test job's main `cargo test` step
    and, apart, its advisory `--ignored` step's; `fuzz.rs`' "finished in"
    line in each Test job; the Selfhost job's passed counts and
    `finished in` lines; the bootstrap's lines; the Playground job's
    printed figures; the MSRV job's steps and its time; the Dependencies
    job's steps, the install's time on a cache miss, `cargo-deny`'s
    warnings and summary line and `inventory.sh`'s; the Advisories job's
    summary line and every advisory it names; the Browser job's steps;
    `gate.sh`'s "gate: the program nova build wrote is N bytes" line in
    each Installed nova and Packaged nova job and each Release smoke test;
    the Release workflow's build, glibc, pack and smoke steps, each
    archive's file list with `THIRD-PARTY-NOTICES`, and the skipped jobs;
    and the step lines Task 9's Expected names. It writes nothing to
    GitHub. A check that reads a log is made against that summary.
  - **Writes.** The pull request is opened with `gh api -X POST
    repos/{owner}/{repo}/pulls` (`-f title=... -f head=... -f base=main -F
    body=@<file>`), its body re-sent with `gh api -X PATCH
    repos/{owner}/{repo}/pulls/<n> -F body=@<file>`; its review threads and
    draft state are under `repos/{owner}/{repo}/pulls/<n>/ccr/`
    (`review_threads`, `ready_for_review`, `convert_to_draft`); the merge
    is `gh api -X PUT repos/{owner}/{repo}/pulls/<n>/merge -f
    merge_method=rebase -f sha=<the head's 40 hex digits>` (Task 9). A
    write the proxy refuses (HTTP 403, "Write access to this GitHub API
    path is not permitted through this proxy") is a denial: the main
    session tells the user and does not retry it another way.

## Review Focus

The inputs most likely to bite, most likely first. Each has its check in
the task that owns it; mutants are decision 82's; line numbers are the last
commit's:

1. **The `unsafe` scanner's blind spots** (K11, R3, spec §3.2; rulings (c),
   (d), (f)): `security.rs`' `blank` (`:80`), `raw_string` (`:131`),
   `string` (`:163`) and `char_literal` (`:180`) turning comments (nested
   ones too), strings (plain, byte, raw with any number of `#`) and
   character literals into spaces, lines kept, a lifetime told from a
   character by its closing quote; `test_code` (`:245`) finding
   `#[cfg(test)]` and `#[test]` items by brace matching over the blanked
   text, skipping `()` and `[]` to an item's body, a `#![cfg(test)]` file
   and a file a `#[cfg(test)] mod x;` names; `unsafe_form` (`:296`) sorting
   each `unsafe` by what follows and refusing a form it does not know. The
   review asks what the text scan cannot see: an `unsafe` inside a
   `macro_rules!` body counts where it is written, not where it expands
   (none today; spec §9 risk 12, which `unsafe.md` states); a raw string
   whose body holds `"#`; an `unsafe extern` block (Rust 1.82, so none
   under 1.78; its column guards that); attributes inside an item
   (`#[allow(unsafe_code)]` on an item, `#[cfg(test)]` on a function
   outside a test module, an attribute between `unsafe` and `fn`); a
   `#[path]` module; `unsafe` written in a string that a `concat!` or
   `include_str!` makes code. **The inventory's tables against the code:**
   22 files outside tests by kind, 15 in tests by total, the native sources
   (`gc_stack.c`), the 24 crate roots' lints; the counts equal the
   research's independent script's on every file (Checked). →
   `every_unsafe_is_in_the_inventory`, the scanner's six units,
   `test_files_and_modules_are_found_by_their_paths` among them (its red
   M2.19); Task 2's mutants.
2. **`forbid` and the two `deny` roots** (K10, R4, spec §3.3; ruling (a)):
   `#![forbid(unsafe_code)]` after each root's `//!` docs at the 20 roots
   (`src/lib.rs` of 18, `nova-bench-http`'s `src/main.rs`, `nova-std`'s
   `std/lib.rs`), each with its comment naming `unsafe.md`;
   `#![deny(unsafe_code)]` at `nova-cli`'s `src/main.rs` and
   `nova-codegen-cranelift`'s `src/lib.rs`, with `#[allow(unsafe_code)]` on
   exactly one item each, `crates/nova-cli/src/cmd/run.rs`' `unsafe impl
   Send for Compiled` and the cranelift function holding the JIT entry's
   `transmute`; `nova-playground`'s `deny` and `abi.rs`' `allow` as they
   were; `nova-runtime` unlinted; a crate's `tests/`, benches and
   `build.rs` roots of their own, outside K10, the inventory catching any
   `unsafe` there. `logos`'s `forbid_unsafe` in `nova-lexer`'s own manifest
   line (R5), and what it buys: `forbid` builds without it, the derive
   writing no unchecked read for this grammar, and it takes `logos`'s own
   unchecked code out of `nova-lexer`'s object code (ruling (a)); the
   manifest's comment, `unsafe.md` and ADR 0069 say so, and claim no lint
   error. → the crate-lint half of `every_unsafe_is_in_the_inventory`,
   `nova_lexer_takes_logos_with_forbid_unsafe`, the compiler; the mutants
   on the roots, the feature and the item `allow`.
3. **`deny.toml`** (K1, K13, K16, K28, R8, spec §3.6): `[licenses]`' six
   code licences allowed generally and two one-crate exceptions,
   `CDLA-Permissive-2.0` for `webpki-roots` and `Unicode-3.0` for
   `unicode-ident`, `confidence-threshold = 0.93`, every workspace member
   `MIT OR Apache-2.0`; `[sources]` crates.io alone, an unknown registry or
   git source denied; `[bans]` duplicates warning (four: `bitflags`,
   `hashbrown`, `syn`, `windows-sys`; ruling (j)) and wildcards denied but
   the path dev-dependencies; `[advisories]` every kind failing
   (`yanked = "deny"`, `unmaintained = "all"`) and **the one ignore**,
   `RUSTSEC-2020-0168`, `mach` 0.3.2, with the user's reason (K28);
   `[graph]` `all-features`, no target filter; no `db-path` in the
   committed file. → `the_dependency_inventory_matches_the_lock`'s licence
   half, `deny check licenses bans sources` and `denyadv` here, the
   Dependencies and Advisories jobs; the test's licence reader, SPDX's
   precedence with the old `/` read as `OR`, as `cargo-deny` reads it
   (`a_licence_is_read_as_spdx_with_the_old_slash`); Task 3's mutants (an
   allow-list or exception out, the ignore out, the old `/` read as `AND`).
4. **`inventory.sh`'s parsing and its portability** (K11, K12, R6, spec
   §3.4; ruling (k)): bash with `set -euo pipefail` and `LC_ALL=C`; the
   release's four targets read from `release.yml`'s matrix; `cargo tree
   --locked -e normal,no-proc-macro --target T` for `nova`'s set,
   `-p nova-runtime` for the runtime's, the playground's for wasm32,
   `-e normal,build` for the build-time set; `cargo metadata` read by a
   token grep and `awk`, every JSON string whole, escapes undone; the
   tables written between their markers alone; `--check` in a `mktemp`
   directory removed by its `trap`, comparing line ends aside. **Its
   portability:** run here by `mawk` alone; `gawk` first runs it on CI's
   Ubuntu (the Dependencies job), and the workflows' test keeps that job on
   Ubuntu; a construct one `awk` reads otherwise (`length` of an array,
   `gsub` on a field, regular-expression intervals, `substr` with zero) is
   the review's to look for; it is never run on macOS or Windows. →
   `--check` here at Tasks 3 to 9, the Dependencies job; the script's
   mutants.
5. **The notices' completeness** (K12, R7, R29, spec §3.5; rulings (h),
   (i), (l)): the 125 crates linked into the release `nova` on the four
   targets, the 27 in the runtime marked `(runtime)`; one text per crate,
   MIT first under an `OR`, each under an `AND`, the LLVM exception's text
   where it applies, `NOTICE` files always, identical texts once (64,
   129,728 bytes); the three crates with no licence file given the
   commonest shipped text for their licence, named; `crossbeam-channel`'s
   `LICENSE-THIRD-PARTY` left out, its texts covering files not compiled
   into Nova (ruling (h)); `webpki-roots`' agreement named, its text in
   `LICENSE-CDLA-PERMISSIVE-2.0`; the playground's wasm and the `.vsix`'s
   npm packages not covered (spec §10). `release.yml`'s pack step copies
   five files, and `install_scripts.rs`' `pack` the same, held by
   `pack_copies_what_release_yml_packs` alone (rulings (l), (s)). →
   `every_crate_in_nova_is_in_the_notices`, `--check`,
   `pack_copies_what_release_yml_packs`, the Release workflow's archives on
   this pull request.
6. **`NOVA_TEST_LOOPBACK_ONLY`'s rule, and that nothing outside tests can
   widen a program's reach through it** (K20, K24, R11, spec §3.7):
   `resolve.rs`' `loopback_only` (`:186`) on when the variable is set and
   not empty, read at each lookup and at each address a connect tries, the
   `#[cfg(test)]` seam standing in for it on a test's thread; the lookup
   rule in `poll_lookup` (`:319`) before a thread starts or the cap is
   counted, `localhost` matched whole, ASCII case aside, a refused name
   `NotFound` with `cannot look up <host>: ` and the rule's words;
   `may_connect_to` (`:199`) refusing every address `IpAddr::is_loopback`
   refuses (`0.0.0.0`, `::`, `::ffff:127.0.0.1` and every address off the
   machine) with `PermissionDenied` and a constant; `net.rs`'
   `open_connect` (`:1231-1232`) asking it first, before
   `CONNECT_PENDS_FOR_TEST` and the socket, so that one check covers both
   connect futures and every address, numeric or looked up. **The review
   asks** whether any path reaches a socket or `getaddrinfo` without
   passing these two places; whether the variable can only take lookups and
   connects away, never add a peer, a root or an address (it is unset in
   every program a user runs unless the user sets it, which needs code
   already on the machine; spec §9 risk 17); and whether it is documented
   in `resolve.rs`' module doc, the threat model and ADR 0069 alone, not in
   the docs that serve programs, nor in `CHANGELOG.md`, and outside the
   promise (`docs/stability.md`'s "Other `NOVA_` environment variables"). →
   the four unit tests and the child test, the canary of the two fuzz
   programs that connect, `no_resolve_function_can_panic` and
   `no_net_intrinsic_can_panic`; Task 4's ten mutants and the canary's
   four.
7. **The fuzz targets' oracles, and that they touch no network** (K3, K5,
   K9, R10, R12, spec §3.7; rulings (m), (n), (p)): the front end's single
   `Eof`, spans within the source and in order, and P0002 exactly past a
   written depth of 128 (not `nova_parser::MAX_DEPTH`, which a mutant could
   move with it); JSON's round trip compared as values with member order
   free, numbers and strings by their texts, a duplicate key in
   `stringify`'s output a failure, an `Err`'s `at` within the input, the
   depth family's verdicts; regex's subset rule against the `regex` crate
   and `is_match` on ASCII texts; the request head's 8,192 bytes, 100
   headers, two `Content-Length`s and the stricter limits; the response
   head's 64 KiB, 100 headers, a short body never `ok`, a `Location` never
   followed (the server's count); the URL model, its four outcomes and the
   listener's count. Each program stops before any request if the variable
   is unset, and the two that connect run the canary to `0.0.0.0:<port>`
   first. **What the oracles cannot see,** each accepted and named in ADR
   0069: the runtime's `MAX_HEADER_COUNT` raised alone (the request-head
   target; the response-head target fails on it, M5.9) and
   `RESPONSE_MAX_HEAD_BYTES` raised alone, std's own checks holding the
   limits (ruling (n)); the JSON target's call site taking any difference,
   which a correct std never shows (ruling (r)). The time: about 10 to 16 s
   here (decision 80), about 30 s or less on each of CI's systems (K5). →
   the six targets, the comparator's unit test; Task 5's mutants.
8. **The workflows** (K2, K6 to K8, K14, K15, R9, R15 to R17, spec §3.8 to
   §3.12; rulings (q), (r), (s)): `permissions: contents: read` at the top
   of all six workflows, and job-level blocks on exactly three jobs,
   `release.yml`'s `publish` (`contents: write`), `attest`
   (`contents: read`, `id-token: write`, `attestations: write`) and the
   `advisories` caller (`contents: read`); every `uses:` a 40-hex commit
   with its tag comment, one commit per action and tag,
   `dtolnay/rust-toolchain` naming its `toolchain:`; `advisories.yml`'s
   triggers exactly the schedule, the three paths, `workflow_dispatch` and
   `workflow_call`, and no advisory check in `ci.yml`; the `advisories`
   caller and `attest` on a `v*` tag alone, `publish` needing `prepare`,
   `advisories` and `attest`; `attest` downloading what `publish`
   downloads, to the same path, and attesting the glob `publish` releases
   (ruling (q)); `CARGO_DENY_VERSION` equal in the two jobs that install,
   their cache key by that version, both on Ubuntu, the install `--locked`;
   the MSRV job without `rust-cache` and its comment. **What the test
   cannot see:** every use of an action moved together to another
   well-formed commit (ruling (r)); whether GitHub accepts a file at all,
   which the pull request's runs show; the three tag-only jobs, first run
   at the next real release (K22). →
   `the_workflows_are_pinned_read_only_and_wired`; Task 6's mutants;
   GitHub's reading of each workflow on this pull request.
9. **The pages' claims against the code, and the citations test** (K11,
   K18, K19, R2, R20, R25, spec §3.1, §3.13; rulings (g), (u)): every
   defence the threat model names ends in "Held by" and a test or file, or
   is marked unheld with why; the 18 surfaces in §2.1's order, the plan's
   ten first, and the dependencies' section; `unsafe.md`'s arguments by
   area, each a pointer to its SAFETY comments and ADR; `dependencies.md`'s
   prose against `deny.toml`, the lock and the advisories met;
   `SECURITY.md`'s "Audits" saying that no external audit is done or
   booked, "Verifying a release" and its `gh attestation verify` (flags
   from memory, first used at the next real release), and "Scope";
   `README.md`, `docs/releasing.md` and `CONTRIBUTING.md`. The citations
   test resolves each cited path, `::fn` (defined outside comments and
   strings), line and range, directory and bare name with a cited
   extension, over the three pages and `SECURITY.md`; it cannot judge
   whether a claim is true, which is the review's. →
   `the_security_pages_cite_what_exists`,
   `a_span_is_read_as_what_it_cites`; Task 7's mutants.
10. **The CHANGELOG's Security claims against the advisories** (K13, K30;
    ruling (x)): its bullets say which advisories reached 0.5.0's `nova`
    (`RUSTSEC-2026-0381`, `webpki-roots` 1.0.9's root, and `0382`,
    `rustls-webpki`'s path checks, both through `ureq`'s HTTPS to the index
    and downloads), and which touch no Nova, each with its reason: `0346`
    (a session store of an application's own that formats the values with
    `Debug`; neither Nova nor `ureq` writes one, and `rustls`'s own store
    leaves the sessions out of its `Debug`), `0347` (ECH, never on), `0348`
    (brotli, not in the lock), `0349` (a post-quantum share downgraded,
    where 0.23.45's `ring` provider offers none), `0649` and `0650`
    (`serde_json`'s `raw_value` feature, off), `0659` (a map keyed by
    `bool`, none in the crates), `0414` and `0433` (wikilinks, off in
    `nova-doc`); `mach`'s notice; the versions now; that 0.5.0's built
    programs carry none. The record has each verdict and its source
    (prototype part 6, read in the advisory files and the crates' sources;
    the 0346 wording read in `rustls` 0.23.45's `handy.rs` and
    `client_conn.rs` and `ureq` 3.2.1's source). → the review against
    `dependencies.md`'s table of advisories met and ADR 0069's §5;
    `release-notes.sh 0.5.0`, which this section must not change.
11. **The lock and the pins** (K4, K25 to K28, spec §3.12): the lock's
    sixteen lines exactly, 255 packages, `zeroize` 1.8.2; `rustls`
    `=0.23.47` with `default-features = false` and `ring`, `std`, `tls12`
    in both manifests, so that no stray feature brings `aws-lc-rs`;
    `ring::default_provider` undeprecated in 0.23.47 (0.23.48 deprecates
    it); the goldens' and unit tests' `rustls` texts unchanged;
    `pulldown-cmark` `=0.13.6` with wikilinks off; 1.78. → each task's lock
    sha256, Task 9's diff of the manifests, the lock and the workflows, the
    TLS unit tests and the HTTPS goldens in `S`, the MSRV job.
12. **What differs by system** (6.3's Windows lesson, #157): the scanner,
    the inventory and the citations test reading files with `\r\n` on a
    Windows checkout and normalising them; `inventory.sh` on Ubuntu alone;
    the fuzz programs on macOS and Windows: `nova run`'s cost a program,
    the loopback exchanges, the canary's `0.0.0.0` (Linux and macOS take it
    as the machine; Windows refuses it, from memory: only a broken rule
    would differ there); a runner whose `localhost` gives `::1` first; the
    fuzz binary's "finished in" at about 30 s or less on each (K5); the
    6.5b test that flaked once here under load (ruling (aa)). → this pull
    request's CI (Task 9); a failure there goes to the user.
13. **The records** (spec §8; rulings (t), (u), (v), (w), (x)): `main`'s
    commits only, other repositories' where they are the subject; the
    user's words quoted in Thai as given, byte for byte; each own date the
    commit's, history kept; the plan's path in ADR 0069; no pending CI
    section and no CI run of this pull request; the figures the prototype's
    and the split's, on this machine; §3.15's departures, the size among
    them (K23, K29). → Task 8's checks, Task 7's and Task 8's
    `redate.sh --check`; the review.
14. **CI and the Release and Advisories workflows green with the Expected
    counts,** each system's own (decision 80), the fuzz binary's time
    against K5's 30 s, and the Selfhost job's times against its lines,
    which are this plan's budgets and not CI's. → Task 9; a time past its
    line goes to the user with the figures and the merge question, 6.2's
    choice first, and nothing changes in CI without their word; an advisory
    CI finds and the prototype did not goes to the user (K13) before the
    merge.
15. **The user's parts and the merge, each on the user's word:** how to
    execute, an advisory found on GitHub, the push and the pull request, a
    Selfhost line or the fuzz time crossed, the merge, and K17's settings
    after it. → the step before Task 0; Task 9; Task 10.

## Decisions

The user's first (1 to 31), quoted as given: each option's name in Thai
ends "(แนะนำ)", "recommended"; the text after it says what was chosen, as
the spec's §11 has it for K1 to K24 and the record for K25 to K30. Then the
main session's rulings on the prototype, the split and the replay (32 to
65), then what the replays changed (66), then the plan's (67 to 91), each
departure from the spec or from the model plan (6.5b's) marked
**(differs)**.

1. **K1** (2026-12-13, 6.6's brainstorm), "cargo-deny (แนะนำ)": the
   dependency check's tool is `cargo-deny`, one tool for licences, bans,
   sources and advisories, with one `deny.toml` (spec §3.6, §3.8; Tasks 3
   and 6).
2. **K2,** "cargo install --locked + cache (แนะนำ)": installed by
   `cargo install --locked` at a pinned version from crates.io, no
   third-party action, the binary cached by its version (§3.8; Task 6).
3. **K3,** "ไม่ใช้ (แนะนำ)": no `cargo-fuzz`: fixed-seed targets in
   `cargo test` only; no nightly, crate or tool (§3.7, §10; Task 5).
4. **K4,** "อัปเดตใน 6.6 (แนะนำ)": the four yanked packages updated in 6.6,
   `serde` to 1.0.230 and `pin-project-lite` to 0.2.19 by
   `cargo update --precise`, a `Cargo.lock` change the user approved, MSRV
   1.78 kept; the yank status and the target versions checked when the work
   was done, the main session's network step (§3.12, §4; Task 1).
5. **K5,** "ทุกระบบ รวมไม่เกิน ~30 วินาที (แนะนำ)": the fuzz targets in the
   Test job on Linux, macOS and Windows, on fixed seeds, at most about 30 s
   for all of them together (§3.7, §4; Tasks 5 and 9).
6. **K6,** "GitHub artifact attestations (แนะนำ)": attestations in
   `release.yml`; `id-token: write` and `attestations: write` on the job
   that makes them alone; no key; verifiable with `gh attestation verify`
   (§3.11; Tasks 6 and 7).
7. **K7,** "ทุกตัว ด้วย SHA + tag ใน comment (แนะนำ)": every `uses:` by its
   40-character commit, the tag in a comment (§3.10, §4; Task 6).
8. **K8,** "contents: read ระดับ workflow (แนะนำ)": `contents: read` at the
   top of every workflow; writes only on the jobs that write;
   `benchmarks.yml` kept (§3.9; Task 6).
9. **K9,** "ตาม plan + parser ของ client (แนะนำ)": the Nova-program targets
   the plan names, `std/json`, `std/regex` and the HTTP request parser, and
   the client's URL and response-head parsers; inputs embedded in a
   generated program, one compile per target (§3.7; Task 5).
10. **K10,** "attribute ที่ root + logos forbid_unsafe (แนะนำ)":
    `#![forbid(unsafe_code)]` at the library and binary roots of every
    crate without `unsafe`; `nova-lexer` turns on `logos`'s `forbid_unsafe`
    feature, the lock unchanged, the lexer's speed measured before and
    after, a large slowdown back to the user (§3.3; Task 2). The speed came
    to +3.56% on the bench, under R5's 10% (Checked).
11. **K11,** "ตารางในเอกสาร + test เทียบ (แนะนำ)": the inventories as
    tables in `docs/security/`, and tests that read the code and
    `Cargo.lock` and compare (§3.2, §3.4; Tasks 2 and 3).
12. **K12,** "มี ทำเองไม่ใช้เครื่องมือใหม่ (แนะนำ)": a
    `THIRD-PARTY-NOTICES` file, made by a small script of the repository's
    own from the licence texts of the crates in `nova` and the runtime, in
    the release archive, with a test that every such crate is in it (§3.5;
    Task 3).
13. **K13,** "นำมาให้คุณตัดสินทีละตัว (แนะนำ)": each advisory the first run
    finds is read for whether it reaches Nova and brought to the user, to
    update or to ignore with a reason, each the user's decision (§3.6,
    §3.8); K25 to K28 are the first run's; one that CI finds first goes to
    the user too, before the merge (Task 9).
14. **K14,** "ตามรอบ + lock เปลี่ยน + ก่อน release (แนะนำ)": the advisory
    check daily, on pull requests that change `Cargo.lock` or `deny.toml`,
    and in `release.yml` before the publish, which it gates; never failing
    an unrelated pull request (§3.8; Task 6).
15. **K15,** "ไม่ใช้ rust-cache ใน job MSRV (แนะนำ)": ADR 0064's R6 fixed
    by taking `Swatinem/rust-cache` out of the MSRV job (§3.12; Task 6).
16. **K16,** "warn (แนะนำ)": duplicate versions warn (§3.6; Task 3).
17. **K17,** "เปิดหลัง 6.6 merge (แนะนำ)": after the merge the main session
    gives the user a checklist, Dependabot alerts, `main`'s protection with
    required checks and no force push, and secret scanning; the user sets
    them, and the records note them after, in a later change (§3.14; Task
    10, decision 91).
18. **K18,** "3 หน้าใน docs/security/ (แนะนำ)": three pages,
    `threat-model.md`, `unsafe.md` and `dependencies.md`, and
    `SECURITY.md`'s "Audits" updated (§3.1, §3.13; Tasks 2, 3 and 7).
19. **K19,** "ยังไม่จ้าง (แนะนำ)": no external audit is booked;
    `SECURITY.md` says so, says what 6.6 did, and that the pages are ready
    for a future auditor (§3.13; Task 7).
20. **K20** (2026-12-13, on the spec's draft),
    "เพิ่ม env var test-only ปิด lookup (แนะนำ)": a test-only environment
    variable the runtime reads, named `NOVA_TEST_` as `NOVA_TEST_TLS_ROOTS`
    is (`NOVA_TEST_LOOPBACK_ONLY` since K24), read where `resolve.rs` looks
    names up: under it every lookup but `localhost`'s fails at once, with a
    fixed error and no DNS; outside the stability promise; documented in
    the threat model; the URL target runs under it, so that a parser bug
    shows as that error and no test reaches DNS; its own unit tests and
    mutants; in place of R11's guard (§3.1, §3.7, §5; Tasks 4 and 5).
21. **K21,** "อนุญาตทั้ง 4 อย่าง (แนะนำ)": the four network steps allowed,
    the main session's alone, each logged: `cargo install --locked` of
    `cargo-deny` at the version CI pins; a clone of the RustSec advisory
    database; the two `cargo update --precise` commands against crates.io
    for K4; `gh api` GETs of the actions' commits for K7; all four in the
    prototype, the lock's update again at its commit; CI does the rest (§4,
    §6). Done on 2026-12-13, the fourth by `git ls-remote` where `gh api`
    was refused (Checked). No step of this plan's executor uses the network
    (Global Constraints; decision 76).
22. **K22,** "รอ release จริงครั้งถัดไป (แนะนำ)": no tag now; the
    attestations are proven at the next real release; this pull request
    checks the workflow's form alone, and ADR 0069 says they have not run
    (§3.11, §8, §9; Tasks 6, 8 and 9, decision 90).
23. **K23,** "ยอมรับ PR เดียว (แนะนำ)": one pull request, of about 3,500 to
    5,000 lines, its size a departure from the plan's estimate (§3.15 item
    1, §7); K29 keeps it one at its measured size.
24. **K24,** "ห้ามด้วย (แนะนำ)": the test-only variable of K20 also refuses
    a connect to any address outside loopback, IPv4 and IPv6, numeric
    addresses that need no lookup among them, with a fixed error before any
    socket is made; renamed to fit both rules, `NOVA_TEST_LOOPBACK_ONLY`;
    everything K20 says kept. It closes §9 risk 8, takes the place of R11's
    alternative and of the address filter, and its connect rule sits where
    every address a connect tries passes, `net.rs`' `open_connect` (§1,
    §3.1, §3.7, §5, §9; Task 4).
25. **The spec,** "อนุมัติ (แนะนำ)" (2026-12-13): approved with K24 applied
    and its thirty recommendations, R1 to R30, R11 as K20 and K24 change it
    and R21 as K21 changes it (`b99e0134`).
26. **K25** (2026-12-13, on the prototype's first advisories run, K13),
    "อัปเดตเป็น =0.23.47 (แนะนำ)": `rustls` 0.23.45's `RUSTSEC-2026-0346`
    to `0349`, patched from 0.23.46: `nova-runtime`'s pin and `nova-cli`'s
    dev-dependency's `=0.23.45` to `=0.23.47`, which keeps
    `ring::default_provider` undeprecated (H16's reason), the goldens'
    `rustls` texts checked unchanged (Task 1).
27. **K26,** "อัปเดตเป็น 0.103.17 (แนะนำ)": `rustls-webpki` 0.103.15's
    `RUSTSEC-2026-0382`: 0.103.17, the lock alone (Task 1).
28. **K27,** "อัปเดตเป็น 1.0.157 (แนะนำ)": `serde_json` 1.0.151's
    `RUSTSEC-2026-0649`, `0650` and `0659`: 1.0.157, the lock alone (Task
    1).
29. **K28,** "อัปเดต cmark + ignore mach (แนะนำ)": `pulldown-cmark`
    0.13.4's `RUSTSEC-2026-0414` and `0433`: the workspace's pin `=0.13.4`
    to `=0.13.6`; and `mach` 0.3.2's `RUSTSEC-2020-0168` in `deny.toml`'s
    `ignore` with its reason: unmaintained, no vulnerability, on macOS
    alone through `cranelift-jit`'s `region`, no safe upgrade (Tasks 1 and
    3).
30. **K29** (2026-12-14, on the prototype's size),
    "PR เดียวตามเดิม (แนะนำ)": one pull request still, 8,570 lines added
    without `THIRD-PARTY-NOTICES` and 11,165 with it as then measured,
    against K23's 3,500 to 5,000; each task its own commits, tests and
    code; ADR 0069 records the overrun (Task 8).
31. **K30** (2026-12-14), "เพิ่มหัวข้อ Security (แนะนำ)": a Security
    heading under `CHANGELOG.md`'s `[Unreleased]`: which advisories reached
    0.5.0's `nova`, by RUSTSEC id, which do not touch Nova (ECH, brotli,
    wikilinks off, and the rest with their reasons), and the versions now;
    R23 amended (Task 8).
32. **The main session's ruling (a), of 2026-12-14, `logos`'s feature held
    by a test:** part 1's mutant removing the feature survived, the build
    clean under `forbid` without it, so the spec's claim that `forbid`
    fails without the feature (§3.3, §5) is wrong. `security.rs` gains
    `nova_lexer_takes_logos_with_forbid_unsafe`, which reads `nova-lexer`'s
    manifest (the mutant then red); the manifest's comment, `unsafe.md` and
    ADR 0069 say what the feature buys, `logos`'s unchecked code out of
    `nova-lexer`, not a lint error. Made forward (`ae4fa416`) and folded
    into spec §7's commit 4, so into Task 2's blocks.
33. **Ruling (b), `S`'s third glob:** `'s[!e]*'` leaves out `security`, so
    the local suite adds `--test 'se[!l]*'`; the Conventions' block writes
    the three globs.
34. **Ruling (c):** `unsafe.md`'s crates table under `<!-- inventory: crate
    lints -->`, its columns crate, root, lint and why, 24 rows: accepted.
35. **Ruling (d):** no `#[no_mangle]` or `allow` columns in the tests
    table, test code having none today: accepted; `unsafe.md` says so.
36. **Ruling (e):** `security.rs`' size, 1,025 lines for commit 4 alone,
    and its test's time, about 1 s in a debug build: accepted; the
    amendment gives the figures.
37. **Ruling (f):** the scanner's two departures, a `#![cfg(test)]` file
    read as test code and `()` and `[]` skipped to an item's body:
    accepted.
38. **Ruling (g):** `unsafe.md`'s arguments by area at commit 9, as planned
    (Task 7).
39. **Ruling (h), of 2026-12-14:** `crossbeam-channel`'s
    `LICENSE-THIRD-PARTY` stays out of the notices (R7 takes a crate's own
    licence file): its four texts (CC-BY-3.0 for `matching.go`, Go's
    licence, Rust's MIT and Apache-2.0) cover `examples/matching.rs`,
    `tests/golang.rs` and `tests/mpsc.rs`, none compiled into Nova (`src/`
    cites neither; read in the registry copy). Not the user's question;
    `dependencies.md` says so (Task 7).
40. **Ruling (i):** each crate without a licence file takes the commonest
    text its licence ships with among the set, named (`codespan-reporting`
    gets `ahash`'s Apache-2.0, not `cranelift-codegen`'s, which carries the
    LLVM exception): accepted; §3.5's example amended.
41. **Ruling (j):** `cargo-deny` warns of four duplicates, not §2.3's and
    §3.6's five: `getrandom` 0.3.4 is a dev-dependency's, and
    `multiple-versions-include-dev` is off by default: the amendment.
42. **Ruling (k):** `inventory.sh` is 459 lines (§7's estimate 150 to 250),
    and only `mawk` runs here (no `gawk` on this machine): CI's Ubuntu
    runner is its first `gawk` run, the Dependencies job (Task 6) runs it,
    and a failure there is fixed in the review's fixes (Task 9).
43. **Ruling (l):** the pack check in `install_scripts.rs` overlapped the
    workflows' test's rule 7; part 4 was to keep one and say which (ruling
    (s)).
44. **Ruling (m), of 2026-12-14, the JSON round trip:** part 3's finding
    F-1, the JSON target failing in about 30% of runs, is not Nova's: R12's
    oracle, `stringify(parse(t)) == t`, is wrong for objects, `std/json`
    documenting member order as unspecified (a per-process hash seed and
    insertion order); 13 inputs over both seeds, each the same value with
    its members reordered. The round trip compares as values with member
    order free: a comparator in `fuzz.rs` over `t` and `u`, both
    `stringify`'s output, read into trees with numbers and strings kept as
    their texts and object members compared as sorted lists, a duplicate
    key in `stringify`'s output a failure; no `serde_json` (R12's reasons:
    surrogates, numbers, its recursion limit). Made forward (`f8dbc2b4`)
    and folded into spec §7's commit 7, so into Task 5's block.
    Deterministic member order would change std: outside 6.6.
45. **Ruling (n):** the two survivors of part 3, the runtime's
    `MAX_HEADER_COUNT` raised alone (the request-head target; the
    response-head target fails on it, M5.9) and `RESPONSE_MAX_HEAD_BYTES`
    raised alone, each masked by std's own check of the same limit (each
    red with both raised): accepted, named in ADR 0069 as defence in depth
    that the targets cannot tell apart.
46. **Ruling (o):** the sizes then, the runtime +415 lines (§7: 150 to 220)
    and `fuzz.rs` 2,165 (900 to 1,300), the prototype past K23's estimate
    before commits 8 to 10: to the user with the prototype's figure, which
    K29 answered.
47. **Ruling (p):** std's "26 sources" are every `.nova` under `std/`
    (`std/*/lib.nova` gives 21); "the five programs" under the variable are
    commit 7's; the proptests' seeds `0x0006_0006_5EED_0701` and `_0702`
    (the spec names none): accepted.
48. **Ruling (q), of 2026-12-14, `attest` held to `publish`:** part 4's two
    survivors, `attest`'s `subject-path` changed and its download removed,
    are caught: the workflows' test also checks that `attest` downloads
    exactly what `publish` downloads, to the same path, and that its
    `subject-path` is the glob `publish` releases (`release/dist/*`), read
    from `publish`'s `gh release create`, not written twice. Made forward
    (`04fb6294`) and folded into spec §7's commit 8, so into Task 6's
    blocks.
49. **Ruling (r):** every use of an action moved together to another
    well-formed commit passes the test, which knows a pin's form and not
    which commit a tag names: accepted, GitHub resolving each pin at a
    job's set-up, where a commit it cannot find fails; named in ADR 0069;
    the commits read again at plan time. And the JSON call site taking any
    difference (O2c), which nothing on a correct std shows: accepted,
    named.
50. **Ruling (s):** `actions/cache` at v6.1.0, the newest release of its
    newest major (§3.10's rule for a new action), kept; the tag comments
    `# v4` and `# v2` for the old majors, whose release tags were not read,
    and `# stable, read 2026-12-13` for `dtolnay/rust-toolchain`; the pack
    check in `install_scripts.rs` alone, rule 7 not repeated; the test's
    rules beyond R30's eight: accepted.
51. **Ruling (t), of 2026-12-14, Thai in ADR 0069:** ADRs 0063 to 0068
    quote the user's Thai words (154 to 418 Thai characters each); the
    brief's "no Thai" for part 5 was the main session's slip. ADR 0069
    quotes K1 to K30 as given, byte for byte from the record (part 6, by
    script).
52. **Ruling (u):** the pages' "as of" days, 2026-12-14 in the prototype,
    are set by `redate.sh` at execution, as the records' `2026-12-..`
    placeholders are (decision 72); `16afa2aa` made them the placeholder.
53. **Ruling (v):** other repositories' commits in ADR 0069 (the advisory
    database's `9af89d8d`, the actions' pins) are allowed: the records'
    rule is about this repository's commits, `main`'s only, never the
    prototype's, the split's or a CI run's.
54. **Ruling (w):** §2.3's "all four in `nova`, the runtime and the
    playground" is wrong for `serde_derive`, a proc macro, build-time only:
    the amendment.
55. **Ruling (x), of 2026-12-14, checked on 2026-12-16:** part 6 changed
    `dependencies.md`'s "reaches" cells for `0346`, `0349`, `0650` and
    `0659` to "no", with the code's reasons, beyond its brief: accepted.
    The `0346` cell's words ("`rustls`'s, which redacts them") were then
    rewritten from the source, in `dependencies.md` and the CHANGELOG
    (`16afa2aa`): `rustls` 0.23.45's `ClientSessionMemoryCache` leaves its
    sessions out of its own `Debug` (`handy.rs:183-189`), and is the
    default store (`client_conn.rs:530-542`); neither `ureq` 3.2.1 nor Nova
    writes a store of its own. ADR 0069's wording holds no such claim and
    stayed.
56. **Ruling (y), of 2026-12-16, Task 5 one block:** Task 5's files are all
    tests (`fuzz.rs` and the two proptest files), so its code block would
    be empty: one block, `t5-tests`, thirteen patches, not fourteen; its
    red is the prototype's mutants (decision 69).
57. **Ruling (z):** the third run of `S` at Task 0 and Task 1 takes two
    globs, `'[!s]*'` and `'s[!e]*'`: `'se[!l]*'` matches no target before
    `security.rs` exists, and cargo stops at once, exit 101; from Task 2
    on, three (Conventions).
58. **Ruling (aa), a load flake of a 6.5b test:**
    `tls::tests::tickets_without_end_leave_a_read_its_deadline` failed once
    at the split's Task 4 code under the whole library run's load ("tickets
    read: Some(0)"; the test needs 100 tickets within a 50 ms read
    deadline) and passed in eight runs alone and in the run again: recorded
    as a load flake of 6.5b's test, not 6.6's code, and 6.6 changes no code
    for it. This plan's rule for a failure outside a block, decision 86:
    that run of `S` once more, then the test alone five times, each logged,
    and a stop for the main session if it fails again; decision 80 names it
    for CI.
59. **Ruling (ab), of 2026-12-16, the toolchain `1.78.0`:** part 1 of this
    plan's writing found that prototype part 1's Rust 1.78 check named the
    toolchain as CI does, `RUSTUP_TOOLCHAIN=1.78.0`, which this machine no
    longer had (the user had it removed in 6.5b, H33), so rustup
    auto-installed it from the network on 2026-12-14, between 02:44:55 and
    02:45:01 UTC (`$P/proto66/p1/checks/msrv.log`'s first lines: "syncing
    channel updates for 1.78.0", "downloading 3 components", "the missing
    active toolchain ... has been auto-installed"), outside K21's four
    steps and unlogged; a search of every prototype and split log for
    downloads found no other (the main session's online 1.78 check of K25
    to K28, on 2026-12-13, logged, aside). The main session removed it
    again (`rustup toolchain uninstall 1.78.0`, H33's state; `1.78` kept)
    and turned rustup's auto-install off in its shells,
    `RUSTUP_AUTO_INSTALL=0`, under which a command naming a toolchain that
    is not here fails, "not installed", instead of downloading it. This
    plan's env file exports the same (Conventions), and every 1.78 step
    names `1.78`, never `1.78.0`; CI's own `RUSTUP_TOOLCHAIN: "1.78.0"` in
    `ci.yml` is CI's and stays. ADR 0069 §14 states it (`02072cd0`, so Task
    8's block), and the amendment's item 13; the main session tells the
    user (decision 75).
60. **Ruling (ac):** the intermediate "as of 2026-12-14" in `t2-code`'s
    `unsafe.md` and `t3-code`'s `dependencies.md` stay: Tasks 2 and 3
    commit them as their blocks have them, and Task 7's docs block puts the
    placeholder in their place, which `redate.sh` dates (decision 72 as
    written).
61. **Ruling (ad), ruling (r)'s re-read:** on 2026-12-16 the main session
    read the nine refs again, K21's fourth step, by anonymous
    `git ls-remote` (`$P/proto66/net/actions-lsremote-2026-12-16.txt`):
    each the same commit as on 2026-12-13, `actions/checkout` v4
    `11d5960a`, `actions/setup-node` v4 `49933ea5`,
    `actions/upload-artifact` v4 `ea165f8d`, `actions/download-artifact` v4
    `d3f86a10`, `Swatinem/rust-cache` v2 (its annotated tag's commit)
    `d1527c8f`, `dtolnay/rust-toolchain`'s `stable` `e3de266d` and `1.78`
    `0e59212c`, `actions/cache` v6.1.0 `55cc8345` and
    `actions/attest-build-provenance` v4.2.2 `4d101475`. ADR 0069 §14 says
    so; GitHub resolves each again at a job's set-up (ruling (r)).
62. **Ruling (ae), of 2026-12-16, the lock's step again at its commit:**
    the approved spec has the main session run the yanked packages' update
    again on the day the lock's commit is made, the four index entries
    read, and a stop to the user if a target is yanked (§3.12, :1486-1494;
    §4 item 3, :1671-1674; K21, :2238-2244); this plan's first draft had
    carried the lines with no second update, which this ruling reverses. So
    Task 1 opens with the main session's own logged network step (decision
    70): the index entries of the eight packages the block moves, K4's
    `serde`, `serde_core`, `serde_derive` and `pin-project-lite` and K25 to
    K28's `rustls`, `rustls-webpki`, `serde_json` and `pulldown-cmark`,
    each target's `yanked`, `rust_version` and checksum, the checksum
    against the block's lock line; then, on the clean branch at
    `b99e0134`'s lock, the two K4 commands, `cargo update -p serde
    --precise 1.0.230` and `cargo update -p pin-project-lite --precise
    0.2.19`, after which the lock's sha256 must be
    `d49b4c122c303ba1d56585d50afb817a05c9036b5f445293e6c9ad92b66b2435`
    (`a6e7537f`'s) with the spec's eight lines; `Cargo.lock` restored with
    `git checkout -- Cargo.lock`; then the executor applies the block. A
    target yanked that day: stop, and the main session brings it to the
    user. The executor never goes online.
63. **Ruling (af):** this plan's commit takes the subject spec §7's item 2
    writes, `Plan Phase 6.6: hardening, and the spec's dated amendment`
    (decision 77).
64. **Ruling (ag), of 2026-12-16, the repository's own name in the
    records:** the replay found `recchk69.py` failing at Task 8, Steps 4
    and 5, `recchk: FAILED (1)`, on one line of `t8-records`, ADR 0069's
    `gh attestation verify ... --repo <owner>/nova`
    (`docs/adr/0069-hardening.md:496`): the script builds the owner's login
    from git (`origin`'s URL, `Cargo.toml`'s `repository` and the commits'
    names) and allowed it only in a pull request's reference,
    `<owner>/nova#<number>`. The main session's ruling fixes this plan's
    script, not the record: the repository's own name, `<owner>/nova`, is
    taken out of a line before the name rule, as the pull request's
    reference already was; `main`'s records already name the repository
    (ADRs 0036, 0037, 0047 and 0061, and the CHANGELOG), and `main`'s
    `SECURITY.md` names it in its private-reporting link (`SECURITY.md:21`
    at `1b267032`); the verify line, `gh attestation verify ... --repo
    <owner>/nova`, comes with Task 7's `t7-docs`. The script's output lines
    and the pull request body's check (Task 9, Step 9) are unchanged. The
    main session changed the script here (Task 8, Step 1) and ran it on the
    replay's Task 8 commit: `recchk: ok`, with `BASE69=HEAD~1`, with the
    message and without it; a bare login and `<owner>/nova-index` still
    fail (decision 66).
65. **Ruling (ah), of 2026-12-17, ADR 0069's times:** ADR 0069's time
    figures, §7's "the binary 13.75 s to 15.01 s here" and §17's "the fuzz
    binary 14 s to 15 s" and "between 191.53 s and 220.10 s a run across
    the parts", are the prototype's measured runs, as §17 says of
    `selfhost.rs` ("across the parts"); a time is a record, not a check
    (the Conventions); the split is not cut again for them, `t8-records`
    staying as it is; and this plan gives each source's range, the
    replays', the split's and the prototype's (decision 80). If the review
    (Task 9, Step 7) asks for wider ranges in the ADR, that is the review's
    fix commit (Step 8; decision 87).
66. **The replays, and what they changed** (as 6.5b's decision 50 records
    its own; this plan's text, not the code): this plan, its patches
    inlined (`$P/plan66/plan-inlined.md`, the text the step before Task 0
    commits), was followed step by step on a local branch from `b99e0134`,
    its name in place of this plan's branch, from the step before Task 0 to
    Task 9, Step 6, every step and commit on 2026-12-16 (UTC), no day
    turning: replay A from the step before Task 0 to Task 8 (the plan's
    commit `acdd556b` at 03:25Z; Tasks 1 to 8, `2f6c42e7`, `0054ab29`,
    `8808103c`, `85ca5550`, `1a4f4831`, `464ecf7a`, `f0e50f93` and
    `1dc0d735`, the last at 04:54Z), the rehearsal before it (decision 73);
    replay B, Task 9's Steps 1 to 6 at `1dc0d735`, with ruling (ag)'s
    `recchk69.py` (decision 64). The user's question of the step before
    Task 0 was reached and not asked, the subagent-driven default taken.
    Task 1, Step 1, the main session's network step, ran offline: each
    `curl` a copy of the main session's index files of 2026-12-13
    (`$P/proto66/net/idx-*.jsonl`), `idx69.py` printing its nine lines, and
    K4's two `cargo update`s from cargo's local index cache under
    `CARGO_NET_OFFLINE=true`, each `exit 0` with the four `Updating` lines,
    the lock `d49b4c12...` with §3.12's eight lines, then restored,
    `aa688d5a...`: the step as written but for its network, which is the
    main session's on the day. Steps 7 to 11 and Task 10 are the main
    session's and the user's, and were not replayed. Each task's tree is
    its split commit's but for `docs/superpowers` and the dated lines, the
    rehearsal's 2026-12-16 trees hash for hash, and every count, red,
    green, figure and check held but the points below (Checked); no code or
    test differed and no task stopped. What they found was this plan's
    text, each point now fixed here:
    - **An untracked directory** (replay A's finding 1; Task 2, Steps 3 and
      5): after `t2-code`, `git status --short` lists `?? docs/security/`,
      git naming a new directory that holds no tracked file, not its file;
      after `git add -A`, `A  docs/security/unsafe.md`. Steps 3 and 5 now
      say so.
    - **The repository's own name** (finding 2; Task 8, Steps 1, 4 and 5):
      `recchk69.py` printed `recchk: FAILED (1)` at Steps 4 and 5, on ADR
      0069's `--repo <owner>/nova`; the draft had run its rules on copies
      of the records in a scratch repository with no `origin`, where no
      login was built. Ruling (ag) allows the repository's own name
      (decision 64); with that script, `recchk: ok` on the replay's Task 8
      commit (990 lines) and at Task 9, Step 4. Step 1's words now say what
      the script allows and what happened.
    - **The tools' padding** (finding 3; Task 3, Step 4; Task 6, Step 4):
      `wc -l -c` pads its first count, and `grep` prints the workflow's
      line with the file's four-space indent; both Expecteds now say so in
      words, the text quoted as before.
    - **The FAILED lines' order** (finding 4; Task 3, Step 2): libtest
      prints a `test ... FAILED` line as its test's thread finishes, so the
      eight and the two came in another order than the step listed, and the
      split's log has a third; the step now checks each set and its count,
      not the order.
    - **Each target's time** (finding 5; Task 5, Step 2): libtest keeps a
      test's own output back without `--nocapture`, so the step's log held
      the binary's time alone; the step now runs the binary once more with
      `-- --nocapture` into `t5-fuzz-nocapture.txt`, whose twelve
      `fuzz ... seed ...` lines (six targets, two seeds each) give each
      target's time: the command replay A ran for its figures (11.45 s
      wall, `finished in 11.29s`), now a command of the step's own; its
      first command and greps are as they were.
    - **The times** (findings 6 and 8; every step that gives one): each ran
      faster than the split's figures the steps quoted: `S`'s first run
      132.5 to 157.3 s wall (the split's 138 to 184 s), the third 250.5 to
      273.6 s (283 to 331 s); `SH` 166.09 to 205.02 s, and 185.37 s at the
      last commit (214.07 to 261.60 s; Task 0's "about 250 s" and Task 9's
      "about 215 to 260 s"); the `clang-18` command 98.61 to 106.37 s
      (139.47 and 142.83 s), S1 by S0 14.01 to 14.96 s (19.08 and 19.83 s);
      the release walk 25.23 and 27.25 s (35.94 s); the fuzz binary 9.94 to
      10.66 s (11.15 to 12.80 s); `inventory.sh` 4.91 to 6.0 s ("about 7
      s"). A time is a record, not a check (Conventions): each step now
      gives the replay's, on this machine, beside the split's, and each
      "about" holds it.
    - **The advisories named twice** (finding 7; Task 1, Step 4): the
      step's words named `cargo-deny`'s advisories as a run of their own
      before `S`, and its checks' block ran them again; the replay ran them
      once. The block keeps them, its first check; the words no longer name
      them apart.
    - **insta and `CI=1`** (finding 9; Global Constraints): the plan said
      that the mutants set `CI=1`, and nothing does, neither `mutants69.py`
      nor Task 9, Step 5's command. None needs to: no mutant's run reaches
      an insta snapshot (they run `security.rs`', `install_scripts.rs`' and
      `fuzz.rs`' tests by exact name, the runtime's library tests by name,
      `inventory.sh --check` and `cargo-deny`, none of which uses insta),
      and the script's clean-tree check after each mutant would list a
      `.snap.new`. The words are now true; the script is as it was.
    - **Two things named `BUILD`** (finding 10; Task 9, Step 5):
      `mutants69.py` bound `BUILD` to `"(the build)"`, M2.15's expected
      set, and later to the runner's `cargo test --locked --workspace`
      prefix, so a code mutant whose build failed was named by the prefix:
      M2.15, caught by the build exactly as designed ("implementation of an
      `unsafe` trait", `crates/nova-cli/src/cmd/run.rs:146`), read
      `CAUGHT OTHERWISE`. The runner's prefix is now `TBUILD`, in its line
      and the four `RUN` entries, nothing else changed.
    - **M5.31 and the hash seed** (finding 11; Task 9, Step 5; decision
      82): with the comparator's sort removed,
      `std_json_survives_its_fuzz_inputs` fails only when its process's
      hash seed makes a round trip give an object's members in another
      order (`std/json/lib.nova:11-13`): prototype part 4's run met six
      such inputs, replay B's none (its line "0 of them read back in
      another member order"), and the comparator's unit test failed each
      time. M5.31 now runs that unit test alone, its expected set `{TJ}`, a
      comment in the script saying why. Replay B's summary read
      `150 144 3 3 152`, M2.15 and M5.31 its only differences; it stays as
      written, `152 146 3 3 152` then and, with the two mutants this plan
      added after fact-check 1 (below), `154 148 3 3 154`.
    - **What ran after these fixes, and in which form:** the replays ran
      this plan as it then stood, ruling (ag)'s script aside, so a fix
      above that changes a command or a script is not in their figures but
      as said here. The `--nocapture` run is replay A's own command for its
      figures. `mutants69.py` with `TBUILD` and M5.31's new run printed
      `152 mutants, 65 of them code mutants` and its `--check` line at
      `1dc0d735` (2026-12-17, read-only); the main session then ran M2.15
      and M5.31 with it there the same day, after the build, each a call of
      its own as Step 5 writes it (its `EXEC` a directory of its own):
      M2.15 `caught, as expected; failed: ['(the build)']; 34s; rebuilt:
      ok; tree clean`, M5.31 `caught, as expected` with TJ alone failing, 3
      s, `rebuilt: ok; tree clean`. The fixes in words alone (findings 1,
      3, 4 and 6 to 9) changed no command. After fact-check 1 this plan
      added M2.19 and M3.23, for two tests no run had shown red (decision
      69), and ran each once at `1dc0d735` on 2026-12-17, after the build
      (`cargo build --locked --workspace` 0.25 s, nothing to compile;
      `cargo test --locked --workspace --no-run` 5.5 s), each a call of its
      own as Step 5 writes it, its `EXEC` `$P/plan66/fix1run/`: M2.19
      `caught, as expected; failed:
      ['test_files_and_modules_are_found_by_their_paths']; 7s; rebuilt: ok;
      tree clean`, the unit's `benches/` assertion failing
      (`security.rs:1586`); M3.23 `caught, as expected; failed:
      ['a_licence_is_read_as_spdx_with_the_old_slash',
      'the_dependency_inventory_matches_the_lock']; 4s; rebuilt: ok; tree
      clean`, the unit on `Apache-2.0/MIT` (`:1408`) and the inventory test
      on `same-file` 1.0.6's and `walkdir` 2.5.0's `Unlicense/MIT`. Each
      expected set is what its run showed, nothing came from
      `git status --short` after either, and the lowest disk reading was
      18,628 MiB; `--list` then printed `154 mutants, 67 of them code
      mutants` and `--check` its line for the 154.
67. **One task a cut item, one commit a task** (spec §7, items 3 to 10):
    Tasks 1 to 8, each committed once, after its blocks, with spec §7's
    subject: Task 1 `deps: serde 1.0.230 and pin-project-lite 0.2.19, off
    yanked versions, and rustls 0.23.47, rustls-webpki 0.103.17, serde_json
    1.0.157 and pulldown-cmark 0.13.6, off their advisories` (item 3 as the
    amendment has it, K25 to K28); Task 2 `security: the unsafe inventory,
    forbid(unsafe_code), and their test`; Task 3 `security: the dependency
    inventory, deny.toml, THIRD-PARTY-NOTICES, their script and tests`;
    Task 4 `runtime: NOVA_TEST_LOOPBACK_ONLY, lookups but localhost's and
    connects outside loopback off for tests`; Task 5 `test: fuzz targets on
    fixed seeds for the lexer, the parser, JSON, regex, and std/http's
    request, URL and response parsers`; Task 6 `ci: the dependency check,
    read-only permissions, actions pinned by commit, attestations, and the
    MSRV job without rust-cache`; Task 7 `docs: the threat model,
    SECURITY.md, and the pages' citations test`; Task 8 `docs: ADR 0069,
    hardening, and the notes for 6.6`. Items 1 and 2 are the spec's commit
    and this plan's, item 11 the review's fixes, `6.6: the review's fixes`
    (Task 9). Tasks 2, 3, 4 and 6 are a tests block and a code block, Task
    7 a tests block and a docs block; Tasks 1, 5 and 8 one block each, Task
    5's by ruling (y). Each commit leaves the workspace's tests, the
    differential, `nova fmt --check` and the snapshots passing (§7). The
    split's commits are one a patch so that each can be applied and checked
    alone; `main` keeps one green commit a task. The rulings' forward
    commits of the prototype ((a), (m), (q), and (u) with (x)) are folded
    into the tasks whose files they change.
68. **The split** (6.5b's decision 52) is of the fixed tip's tree
    (`02072cd0`, `9c44f33b`) against `b99e0134`, not a replay of the
    prototype's history: the task trees are the prototype's commits 3 to 10
    (Checked), each ruling's forward commit in the task whose files it
    changes, and Task 7's tree `4f7709a5`'s with every later change to its
    own three pages (`be21af6d`'s and `16afa2aa`'s, to `dependencies.md`,
    `threat-model.md` and `unsafe.md`), which the split checked file by
    file: no commit after `4f7709a5` touches a file of Tasks 1 to 6
    (`$P/split66/trees/ownership.txt`). A code task's
    tests block is the test half of its tree against the one before: whole
    files under `crates/*/tests/` (`security.rs`, `fuzz.rs`,
    `install_scripts.rs`, `lexer_tests.rs`, `parser_tests.rs`), and, in a
    Rust source under `crates/*/src/`, the hunks inside a top-level
    `#[cfg(test)]` module: Task 4's tests in `resolve.rs`' `mod tests` (one
    hunk) and `net.rs`' (its test, its two helpers `outcome_for_test` and
    `stashed_message_for_test`, and the `PERMISSION_DENIED` import); Task
    2's 25 source hunks are all outside test modules (the roots'
    attributes, the two item `allow`s), so code. `resolve.rs`'
    `#[cfg(test)] pub(crate) fn set_loopback_only_for_test` sits outside
    the module, so it is code, and Task 4's tests block cannot compile
    without it (decision 69). Manifests, the lock, workflows, scripts,
    `deny.toml` and documents are code; `THIRD-PARTY-NOTICES` is in no
    block (decision 71). The patches, lines, files, added and removed:
    `t1-deps` 161, 4, +27, -25; `t2-tests` 1,057, 1, +1,051, -0; `t2-code`
    487, 25, +219, -1; `t3-tests` 800, 2, +654, -35; `t3-code` 903, 4,
    +872, -2; `t4-tests` 365, 2, +318, -4; `t4-code` 142, 2, +97, -1;
    `t5-tests` 2,435, 3, +2,403, -0; `t6-tests` 608, 1, +590, -3; `t6-code`
    553, 6, +237, -59; `t7-tests` 307, 1, +291, -1; `t7-docs` 1,177, 7,
    +992, -42; `t8-records` 1,191, 15, +990, -0 (cut again after
    `02072cd0`; its first cut, `f645e274`'s, 1,180 lines, +979): 10,186
    lines; as commits 8,741 added and 173 removed, 11,336 added with the
    notices' 2,595, where the fixed tip's net diff is 8,689 and 121 without
    them (11,284 with them), and Tasks 1 to 7's 7,699 and 121: 52 lines
    a task adds and a later one rewrites (`security.rs`' 27 at Tasks 3, 6
    and 7; `unsafe.md`'s 13 and `dependencies.md`'s 12 at Task 7). The
    split's check (`$P/split66/chk.log`): no added line holds a CR, a NUL,
    trailing whitespace, a backslash-u escape, a local path, a `proto/` or
    `split/` commit, an email, a model identifier, a CI run or a binary; no
    `\ No newline` marker; no file left ending with a blank line.
69. **Test first, and where a test cannot fail first** **(differs: spec §5
    asks that each test be seen to fail before its code, or a mutant show
    its red, or the plan say that none does):** each tests block is seen
    failing for the stated reason, except where its subject is already
    there, its failure is the compiler's, or the task has no test:
    - **Task 1** has no test: its red is `cargo-deny`'s advisories, run
      offline with Task 3's `deny.toml` taken from the plan's `t3-code`
      block and kept outside the tree (`denyadv`, Conventions): before the
      block, exit 1, "advisories FAILED", ten `error[vulnerability]` and
      four `error[yanked]`; after it, exit 0, "advisories ok". Task 3's
      file ignores `mach`'s notice (K28), so it does not show there; part
      2's mutant shows it (M3.10).
    - **Task 2:** `every_unsafe_is_in_the_inventory` fails on the missing
      `unsafe.md`, and `nova_lexer_takes_logos_with_forbid_unsafe` on the
      missing feature. **Pass before the code:** the scanner's six units
      and `a_root_lint_is_read_from_its_inner_attributes`, the scanner and
      the lint reader being `security.rs`' own, on fixed snippets. Part 1's
      run with the scanner stubbed to find no marks
      (`$P/proto66/p1/red/R1-stub-scanner.log`: 2 passed, 6 failed) failed
      four of the units,
      `the_scanner_tells_a_char_from_a_lifetime_and_keeps_lines`,
      `the_scanner_tells_each_kind`,
      `the_scanner_refuses_an_unsafe_it_does_not_know` and
      `the_scanner_finds_test_code`, the lint unit and
      `every_unsafe_is_in_the_inventory` (no page); it passed the other two
      units, `the_scanner_counts_no_unsafe_in_a_comment_or_a_literal`,
      which asks for no marks, and
      `test_files_and_modules_are_found_by_their_paths`, whose path rules
      the stub left as they were. Their reds are mutants: M2.16 (raw
      strings not blanked) the first's, and this plan's M2.19 (`benches/`
      not read as test code: that unit alone fails, run once on 2026-12-17,
      decision 66) the second's. The inventory's crate-lint half cannot
      fail apart, the page's read failing first; its red is part 1's run
      with the table written and no attribute yet
      (`$P/proto66/p1/red/R4-table-written.log`: the 22 crate lints and the
      two item `allow`s).
    - **Task 3:** eight of `install_scripts`' ten and two of `security`'s
      twelve fail (Checked). **Pass before the code:**
      `a_licence_is_read_as_spdx_with_the_old_slash`, a parser over fixed
      strings in the test file, which no run of the prototype or the split
      showed red: its red is this plan's M3.23, the old `/` read as `AND`
      (the unit fails, and `the_dependency_inventory_matches_the_lock` on
      `same-file`'s and `walkdir`'s `Unlicense/MIT`; run once on
      2026-12-17, decision 66); Task 2's nine; and `install_scripts`'
      `the_scripts_are_plain_ascii` and
      `install_sh_on_an_unknown_system_names_cargo_install`, which copy no
      release file. Whether each text in the notices is the crate's own is
      the script's `--check`, red on an altered text (M3.14).
    - **Task 4:** the tests block's red is a compile failure, twelve errors
      in `nova-runtime`'s test build: the tests call `may_connect_to` and
      the switch `set_loopback_only_for_test`, which the code block makes.
      **Each test's own red** is part 3's run against stubs
      (`$P/proto66/p3/red/R1-stubs.log`: a thread started for
      `example.com`; `192.0.2.1:80` allowed; the child's lookup reaching
      the tests' resolver; `net.rs`' four numeric connects pending, a
      socket more each, and the looked-up one `TimedOut` at 2.00 s) and its
      ten mutants (M4.1 to M4.10).
    - **Task 5:** no test can fail first: its subjects exist (the lexer,
      the parser, `std/json`, `std/regex`, `std/http`, and Task 4's rule),
      so the six targets and the comparator's unit test pass at once, and
      the proptests' fixed seeds are a configuration change, with no red.
      Their reds are the prototype's: part 3's mutants
      (`$P/proto66/p3/mutants/c7-*.log`), part 4's
      (`$P/proto66/p4/mutants/A-*.log`), and the comparator's unit test
      against two stubs (`$P/proto66/p4/red/A1-stub-text-equality.log`,
      `A2-stub-always-equal.log`) (M5.1 to M5.32).
    - **Task 6:** `the_workflows_are_pinned_read_only_and_wired` fails on
      the old workflows with 72 breaches, rule by rule (Checked), part 4's
      list line for line (`$P/proto66/p4/red/B1-workflows-today.log`, made
      before ruling (q) added `attest`'s checks to rule 6, which the old
      workflows, having no `attest`, fail either way). **Pass before the
      code:** none of the block's own, which is that one test and its
      helpers; the 12 that pass are Tasks 2 and 3's, their subjects
      unchanged.
    - **Task 7:** `the_security_pages_cite_what_exists` fails on the
      missing `threat-model.md` and `unsafe.md`'s five bare names, six
      citations (Checked), part 5's six
      (`$P/proto66/p5/red/B1-citations-before-pages.log`). **Pass before
      the docs:** `a_span_is_read_as_what_it_cites`, the citation reader on
      fixed strings in the test file, whose red is part 5's code mutants
      (`$P/proto66/p5/mutants/C9-U1-*.log` to `C9-U5-*.log`), and Tasks 2,
      3 and 6's 13.
    - **Task 8** by its checks (decision 74).
    Each such step says so, with its run.
70. **The dependencies and the lock at each task** (K4, K10, K21, K25 to
    K28; ruling (ae), decision 62): **Task 1 opens with the main session's
    own step,** logged in its record, on the day Task 1's commit is made,
    as spec §3.12, §4 item 3 and §7 item 3 ask: the index entries of the
    eight packages the block moves, each target's `yanked` (false),
    `rust_version` (1.71, 1.37 for `pin-project-lite`, 1.71.1 for
    `pulldown-cmark`) and checksum, equal to the block's lock line; then,
    on the branch at this plan's commit, whose lock is `b99e0134`'s, K4's
    two commands, after which the lock's sha256 is `d49b4c12...`,
    `a6e7537f`'s, its diff spec §3.12's eight lines; then
    `git checkout -- Cargo.lock`, the sha256 `aa688d5a...` again. K25 to
    K28's updates are not run again: the block carries their lines, each
    read against its index entry. A target yanked that day, a checksum or a
    line that differs: stop, and the main session brings it to the user
    (K4, K13). **Then the executor's block,** the lock's sixteen lines and
    the three manifests' pins, sha256 `b21f30d1...`; Task 2's code block,
    `nova-lexer`'s feature line, the lock unchanged (the feature turns on
    no optional dependency, and a version 3 lock records no features);
    nothing after. The executor never goes online: `--locked` refuses a
    build whose lock would differ, and each task checks the sha256. The
    yank flags and advisories of the pull request's own day are also the
    Advisories run's on this pull request (`yanked = "deny"`), whose
    finding goes to the user (K13, decision 80). 255 packages before and
    after; every other version stays, `zeroize` 1.8.2 among them.
71. **`THIRD-PARTY-NOTICES`, written at Task 3, not patched:** after
    `t3-code`, `bash .github/scripts/inventory.sh` from the repository's
    root, offline, about 5 to 7 s (6.71 s at the split, 5.685 s in the
    replay), prints "inventory: wrote docs/security/dependencies.md and
    THIRD-PARTY-NOTICES"; the notices' sha256 is
    `b0143910a018cea790211d33cdd21f99fe5a3415178da2cf84dc0b98225ca487`
    (2,595 lines, 129,728 bytes, 64 texts), and `dependencies.md` is
    written as the block made it, so the tree is then the prototype's
    commit 5's (the split, 2026-12-14). The task's commit holds the file. A
    generated file of 2,595 lines stays out of the plan; the script that
    writes it is the one the Dependencies job's `--check` runs, so the
    commit holds what CI checks.
72. **The records' days** (ruling (u); 6.5b's decision 55): the split
    carries the placeholder `2026-12-..` in every own date, 21 places
    (`$P/split66/step1/dates-placeholder.txt`, lines at the fixed tip);
    `redate.sh`, written in Task 7, writes the commit's day at Task 7
    (`pages`, three: the "as of" day of `docs/security/threat-model.md:4`,
    `unsafe.md:6` and `dependencies.md:7`) and at Task 8 (`records`,
    eighteen: ADR 0069's Status, `docs/adr/0069-hardening.md:5`; the dated
    notes' openings in ADR 0025 `:255`, ADR 0062 `:201`, ADR 0063 `:848`,
    ADR 0064 `:265` and `:652`, ADR 0065 `:529`, ADR 0066 `:606`, ADR 0067
    `:857` and ADR 0068 `:1180` and `:1193`; `docs/phase-6-plan.md:774`;
    `nova-spec/00-MASTER-SPEC.md:1041` and `:1096`; `10-LEXER.md:180`;
    `11-PARSER.md:636`; `50-TESTING.md:89` and `:238`), checks each by its
    words, and leaves the 58 lines of history as they are
    (`$P/split66/step1/dates-kept.txt`'s 56, at `16afa2aa`, and the two
    `02072cd0` added to ADR 0069's §14, the auto-install's day, 2026-12-14,
    and the pins' second read, 2026-12-16; rulings (ab) and (ad)): the
    spec's and this plan's file
    names (2026-12-13, 2026-12-14) in comments and references; the actions'
    refs, "read 2026-12-13"; the advisory database's day, 2026-12-11; the
    user's decisions (2026-12-13, 2026-12-14) and the spec's approval; the
    prototype's runs (2026-12-13, 2026-12-14) and the index cache's day
    (2026-12-12); the auto-install (2026-12-14) and the pins read again
    (2026-12-16). `SECURITY.md` writes no "as of" day, and the CHANGELOG's
    entries carry none. On 2026-12-13, 2026-12-14 and 2026-12-16 history
    and an own day could be one: only the words tell them apart. A day that
    turns between
    `redate.sh` and the task's checks shows as `redate: FAILED` on the new
    day, and `redate.sh` runs again first; a commit that falls on a later
    day than its `redate.sh` takes its own day, which an amend keeps, by
    `redate.sh` again, and is amended before the next task,
    `git status --short` empty after. **Two days the split keeps in Tasks 2
    and 3** (outside ruling (u)'s three): `unsafe.md`'s first form opens
    "as of 2026-12-14" (`t2-code`) and `dependencies.md`'s "as of
    2026-12-14" (`t3-code`), the prototype's days of parts 1 and 2, which
    Task 7's docs block replaces with the placeholder and so with Task 7's
    own day; `redate.sh` does not touch them, and Tasks 2 and 3 commit them
    as the blocks have them.
73. **The rehearsal** (6.5b's decision 56): this plan's own text, applied
    in a detached tree on `b99e0134` (removed after; no build there): the
    plan's commit, every block by `patch_block`, the notices written at
    Task 3, the dates by `redate.sh`, Task 8's checks and each commit;
    every tree its split commit's but for `docs/superpowers` and the dated
    lines, which hold each task's own day where the split holds the
    placeholder; first on one day, then across a turned day (the plan's
    commit, Task 7's and Task 8's dated before midnight and checked or
    committed after), the clock set for each step. The single-day runs, on
    2026-12-16 before replay A, on this plan's text as replay A followed
    it: every day 2026-12-16, then every day 2026-12-17, `$(date -u +%F)`
    answered with the run's day and each commit dated it at 12:00 UTC
    (`$P/plan66/rehearsal-2026-12-16.log` and `-17.log`, the rehearsal's
    tools in `$P/plan66/rehearsal/`), each ending `treecheck: ok`
    (Checked), the two logs the same but for the day, the hashes and the
    times: the plan's commit and its heading on the run's day; `idx69.py`'s
    nine lines; the thirteen blocks, each printing nothing; the notices
    `b0143910...` (5.343 and 5.664 s); `redate.sh` `redate: ok` at each
    place, history as written, and `redate: FAILED` on 2026-01-01;
    `cites: ok 7, paths 26`, `thai: ok 31` and the CHANGELOG's checks as
    Task 8 gives them; and `recchk69.py` `recchk: FAILED (1)` at Task 8,
    Steps 4 and 5, which ruling (ag) then fixed (decision 64). Each command
    and script those runs used stands here as written but `recchk69.py`.
    Across a turned day, on this plan's text after fact-check 1, its
    patches inlined as the step before Task 0 commits it: six runs on
    2026-12-17, each in a detached tree on `b99e0134` under
    `$P/plan66/rehearsal-turn/` (removed after; no build), every day before
    the turn 2026-12-17 and every day after it 2026-12-18, the clock set
    for each step (`$(date -u +%F)`'s day and each commit's author and
    committer dates), run before this plan's words below were written and
    again on this text, the same but for hashes, line numbers and times
    (the last round's six logs in `$P/plan66/rehearsal-turn.log`, the tools
    beside them): the plan's heading dated at 23:59 and counted and
    committed after midnight (run 1), or dated and counted before midnight
    and committed after (run 2); Task 7's pages dated by `redate.sh` before
    midnight and checked after (run 3), or checked before and committed
    after (run 4); and Task 8's records the same (runs 5 and 6). Each turn
    was set right by this plan's own commands as written: the heading by
    the step before Task 0's turned-day commands, the commit's day twice
    after the amend; Task 7's pages by Step 5 again and Step 6's checks
    (run 3) or by Step 7's turned-day commands (run 4); Task 8's records by
    Step 3 again and Step 4 (run 5) or by Step 5's turned-day commands (run
    6); each amend kept its commit's author day and committed nothing else,
    `git status --short` empty after it. Every other line was as on one
    day: the thirteen blocks printing nothing, the notices `b0143910...`,
    `cites: ok 7, paths 26`, `recchk: ok`, `thai: ok 31` and the
    CHANGELOG's checks. Each run ended `treecheck: ok`: each task's tree
    its split commit's but for `docs/superpowers` and the dated lines, each
    dated line its own task's day (Task 7's three on 2026-12-18 and Task
    8's eighteen on 2026-12-18 in runs 1 to 4; Task 7's on 2026-12-17 and
    Task 8's on 2026-12-18 in runs 5 and 6), the heading its commit's day,
    each commit's message as written. Its one finding was this plan's
    words: in run 1 the heading's count after midnight printed `0` against
    the step's `1`, with no word on what that meant; the step before Task 0
    now says that it is the turn its commands set right, and that the
    append is not run again.
74. **What Tasks 7 and 8 run:** Task 7 changes a test and the pages it
    reads, so it runs as a code task does, `S` and its checks, no `SH`
    (decision 69; the split's `3007 1 9 119` at its docs). **Task 8 runs no
    suite**
    (6.5b's decision 57): no build or test reads `docs/adr/*`, the Phase 6
    plan, the master spec, `nova-spec/*.md` or `CHANGELOG.md` (their
    mentions in `crates/` are comments and messages; part 5 searched
    `crates/*/tests` and `.github/scripts`); its checks are `redate.sh`,
    the records' citations (every path cited exists, every line range
    within its file, at the commit), the records' rule (no `proto/` or
    `split/` commit, no local path, email or model identifier, no CI run,
    no placeholder, `main`'s commits `1b267032` and `4fe11d55`), the Thai
    quotes of ADR 0069 against this plan's decisions 1 to 31, byte for
    byte, and `.github/scripts/release-notes.sh 0.5.0`, whose output does
    not change (the Security heading is under `[Unreleased]`). Task 9's
    suite at the last commit holds it. **(differs from the split,** which
    ran `S` and `SH` at `t8-records` as first cut, `f645e274`:
    `3007 1 9 119` and 73 passed, 3 ignored, in 215.45 s; at its cut again,
    `12af225d`, `S --test security` alone, 15 passed, the main session's.)
75. **The toolchains** **(differs from 6.5b's decision 58 in where the
    wasm32 Clippy runs):** both Clippy commands on the local stable (1.97)
    at each of Tasks 1 to 7, as CI writes them with `--workspace` added;
    there is no other stable here, so CI's Clippy job is the first on CI's.
    The Playground job's wasm32 Clippy, as `ci.yml` writes it, at Tasks 2
    (`logos`'s feature reaches the playground's compiler), 4 and 6 and at
    the last commit, as the split ran it. Rust 1.78's `cargo check --locked
    --workspace --offline` under `RUSTUP_TOOLCHAIN=1.78` and
    `RUSTFLAGS="-D warnings"` once, at the last commit, as the executor's
    step, its own target directory `$P/exec66/msrv-target`, removed after:
    the main session's online check on the final lock (2026-12-13) filled
    the 1.78 cargo's cache, and prototype part 1's cargo ran offline after
    it, 33.89 s, though rustup first downloaded the toolchain that run
    named (below); if 1.78 cannot read the index offline, the executor
    stops that line, records it in the ledger and the pull request's body,
    and CI's MSRV job settles it; no step goes online for it. **The
    toolchain `1.78.0`** (ruling (ab), decision 59): prototype part 1's
    check named it, and rustup installed it from the network on 2026-12-14
    at 02:45 UTC; the main session removed it again on 2026-12-16 and
    turned rustup's auto-install off. The env file exports
    `RUSTUP_AUTO_INSTALL=0` (Conventions), so a command naming a toolchain
    that is not here fails, "not installed", and downloads nothing; every
    1.78 step of this plan names `1.78`, never `1.78.0`; CI's
    `RUSTUP_TOOLCHAIN: "1.78.0"` in `ci.yml` is CI's and stays. Task 0
    checks that `1.78.0` is not there and that the variable is set; the
    main session tells the user of the auto-install, which ADR 0069 §14
    records.
76. **`cargo-deny` here** (K1, K21; ruling (j)): the executor runs the
    prototype's binary, 0.22.3 (sha256
    `7fae21cfca321e4d391fb38bfe9d1af667b2e0587253d8e00fdc571b70bd9f2f`),
    and its copy of the database at `9af89d8d`, both copied into
    `$P/exec66/` by Task 0, always with `--frozen`, so nothing is fetched.
    0.22.3 has no flag that points at a local database, so its advisories
    read a copy of the file being checked with a `db-path` line added, kept
    outside the tree (`denyadv`), as the split's Task 1 run did; part 2
    wrote the line into the tree's file for its runs and restored it after,
    which this plan does not (no file in the tree changes for a check). The
    findings are of the database's day: K25 to K28 decided each; one
    published since is CI's to find (decision 80). Where it runs: Task 1
    (the red, Task 3's file before and after the block); Tasks 3 to 9,
    `deny check licenses bans sources`; Task 3 and the last commit,
    `denyadv` on the tree's file, "advisories ok", `mach`'s notice ignored;
    the mutants on `deny.toml` (Task 9).
77. **This plan's commit and its day:** the file
    `docs/superpowers/plans/2026-12-14-phase-6-6-hardening.md`, the name
    ADR 0069 gives it (its Status and References, `16afa2aa`), the day the
    prototype was finished; its text `$P/plan66/plan-inlined.md`, the draft
    with its thirteen patch blocks inlined, which the main session writes
    and checks before that step (each block taken back out by the env
    file's `block`, byte for byte its patch); the spec's amendment appended
    in the same commit, headed `## Amendment (DAY)`, DAY the commit's UTC
    day, set by `sed` at the commit from the draft's
    `## Amendment (2026-12-..)` and checked (the step before Task 0); its
    items hold no day that a later step would make false. Its subject is
    spec §7's item 2 as written (ruling (af)): `Plan Phase 6.6: hardening,
    and the spec's dated amendment`.
78. **The disk:** 6.5a's rule, a reading of at least 6,451 MiB everywhere
    and 9,000 before `S`'s third run, `dedup.py` under 9,050 (6.5a's
    decision 34), kept so that a smaller disk stops in time; this machine
    reads far more (Global Constraints), so **(differs from 6.5a's
    Expected)** no `dedup.py` run is expected.
79. **The new tests, counted:** 28 in the workspace, and two test binaries
    (`S` from `2979` to `3007` passed, 117 result lines to 119): nine at
    Task 2 (`security.rs`' six scanner units,
    `a_root_lint_is_read_from_its_inner_attributes`,
    `every_unsafe_is_in_the_inventory` and
    `nova_lexer_takes_logos_with_forbid_unsafe`; `security.rs` the 118th
    result line); four at Task 3
    (`the_dependency_inventory_matches_the_lock`,
    `every_crate_in_nova_is_in_the_notices`,
    `a_licence_is_read_as_spdx_with_the_old_slash`, and
    `install_scripts.rs`' `pack_copies_what_release_yml_packs`); five at
    Task 4 (`resolve.rs`'
    `only_localhost_is_looked_up_under_the_test_variable`,
    `only_loopback_addresses_may_be_connected_to_under_the_test_variable`,
    `the_test_variable_is_read_from_the_environment` and
    `the_test_variable_as_a_child_process`, which does nothing unless the
    variable is set, and `net.rs`'
    `a_connect_outside_loopback_is_refused_before_any_socket`); seven at
    Task 5 (`fuzz.rs`' six targets and
    `the_json_round_trip_compares_values_with_member_order_free`; `fuzz.rs`
    the 119th result line); one at Task 6
    (`the_workflows_are_pinned_read_only_and_wired`); two at Task 7
    (`the_security_pages_cite_what_exists`,
    `a_span_is_read_as_what_it_cites`). So `S` reads `2979 1 9 117` at
    Tasks 0 and 1, `2988 1 9 118` at Task 2, `2992` at Task 3, `2997` at
    Task 4, `3004 1 9 119` at Task 5, `3005` at Task 6 and `3007` from Task
    7 on. None has an `ignore`, none needs Node, and no added line holds
    `cfg(unix)`, `cfg(windows)` or `cfg(target_os)`: CI's Test job counts
    28 more on each system, and two more result lines.
80. **CI's Expected,** for this pull request (Task 9) and `main` after it
    (Task 10), from `main`'s run at `1b267032` (20 jobs, all green: Test
    `2980/0/9`, `2977/0/9` and `2951/0/9` on Linux, macOS and Windows, 117
    result lines each; Selfhost 73, 71 and 67 passed, 3 ignored, in 80.78,
    61.82 and 86.28 s, Linux's past its 80 s line, which the user took as
    6.2's choice (H36); the bootstrap S1 == S2 == S3 7,792,088 bytes, N's
    `.ll` 13,046,383; `gate.sh`'s sizes 6,264,760 and 6,264,736 bytes on
    Linux, 559,160 on macOS and 469,504 on Windows; the playground 727,205
    bytes gzipped; MSRV 46 s; Lighthouse 100):
    - **CI, 21 jobs, all green.** Test `3008/0/9`, `3005/0/9` and
      `2979/0/9`, 119 result lines each (decision 79; the IPv6 test passes
      there); `fuzz.rs`' "finished in" at about 30 s or less on each system
      (K5; about 10 to 16 s here: the replays' six runs 9.60 to 11.29 s,
      the split's seven 11.15 to 16.18 s, the prototype's thirteen measured
      and suite runs 12.51 to 15.01 s), the job's time growing by about
      that; above 30 s anywhere, the counts are cut in the review's fixes
      and the user told (spec §4). On Linux, under `NOVA_REQUIRE_CLANG=1`,
      the release walk "164 passed, 11 excluded". The advisory `--ignored`
      step as before (9 on Linux and Windows; macOS's three GC registry
      tests may fail there, advisory). 6.5b's
      `tickets_without_end_leave_a_read_its_deadline` may flake under a
      runner's load (ruling (aa)): a failure of it alone goes to the user
      with a rerun of the job offered. Selfhost 73, 71 and 67 passed, 3
      ignored, no input of its own changed, `nova-lexer`'s checked reads
      the one change S0 sees: part 1's +0.9% gives about 81.5, 62.4 and
      87.1 s, Linux's past its line as on `main`; a line crossed goes to
      the user with the figures and the merge question, 6.2's choice first.
      The bootstrap S1 == S2 == S3, a little larger than `main`'s 7,792,088
      bytes by Task 4's runtime code (here, with the debug runtime,
      12,828,752 at Task 2 and 12,856,536 at Task 4); N's `.ll` 13,046,383
      bytes. **MSRV (1.78):** no `rust-cache` step, so no post-step error
      in its log; the check cold, its time recorded; the 20 `forbid`s, the
      two `deny`s, `logos`'s feature and the new lock under 1.78 with
      `-D warnings`, and `nova-playground`'s wasm32 check. **Dependencies
      (licences, bans, sources), new:** its first run builds `cargo-deny`
      0.22.3 (1 min 41 s on this machine's four cores; minutes on the
      runner) and saves its cache; `cargo deny --locked check licenses bans
      sources` passes with four `warning[duplicate]`s;
      `cargo fetch --locked`; `inventory.sh --check` passes, its first run
      under `gawk` (ruling (k)). **Installed nova** and **Packaged nova**
      (three systems each): the nested runtime build with the new lock;
      `gate.sh`'s size lines about `main`'s; the package gate's lock
      comparison holds. **Playground:** `nova_playground.wasm` within about
      0.1% of `main`'s (here 927 bytes smaller raw), under ADR 0062's
      5,000,000 bytes gzipped; its Node and Chromium steps as on `main`.
      **Browser, Clippy** (three systems), **Rustfmt** and **VS Code:**
      green.
    - **Advisories, one job,** `advisories.yml`, whose paths this pull
      request changes: `cargo-deny` installed as the Dependencies job does
      (the same key, so a cache the first of them saves); `cargo deny
      --locked check advisories` against the database of the day passes if
      nothing published since `9af89d8d` (2026-12-11) touches the lock; a
      finding goes to the user (K13), and the pull request is not merged
      until it is decided, an update (a lock change) or an `ignore` with a
      reason; no yanked version is left (K4).
    - **Release, ten jobs,** started by this pull request's changes to its
      paths (`release.yml` itself, `.github/scripts/**` with
      `inventory.sh`, `Cargo.toml`, `Cargo.lock`, and `nova-runtime`'s and
      `nova-cli`'s manifests): `Build` for the four targets, `Package the
      VS Code extension`, `Write std's documentation site` and
      `Prepare the release` green; each archive with `THIRD-PARTY-NOTICES`
      beside `README.md`, both licences and `LICENSE-CDLA-PERMISSIVE-2.0`;
      the Linux `nova` held to glibc 2.35; the smoke tests, `gate.sh` with
      its size line, on the three runnable targets; `prepare` writes
      0.5.0's notes from `CHANGELOG.md`, a section this branch leaves as it
      was. `Advisories` (the caller), `Attest the release's assets` and
      `Publish the release` are skipped, a `v*` tag alone running them, so
      `advisories.yml` does not run through `release.yml` here, only on its
      own paths (above): GitHub's reading of the file on this run and the
      workflows' test are all that check `attest` and the caller before the
      next real release (K22).
    - **Not run on this pull request:** `benchmarks.yml` (a push to
      `main`), `release-gate.yml` and `publish-crates.yml` (by hand). On
      `main` after the merge, CI and `benchmarks.yml` run; the Advisories
      workflow's first scheduled run follows at 05:41 UTC.
81. **GitHub, as it is now:** the main session does every push and GitHub
    action, `gh api` REST only (GraphQL and the porcelain refused): review
    threads and draft state under `repos/{owner}/{repo}/pulls/{n}/ccr/`;
    CI's, the Advisories workflow's and the Release workflow's runs and
    jobs by the actions endpoints and `commits/{sha}/check-runs`; a job's
    log by a read-only helper into `$P/exec66/ci/`; the merge by `gh api -X
    PUT .../pulls/<n>/merge` with `merge_method=rebase` and the full head,
    after checking `main` has not moved; `subscribe_pr_activity` and
    `send_later` for waiting; a proxy 403 on a write a denial, told to the
    user, never worked around. The server rewrote a pull request body's
    last lines on #157 and #160: the body is sent once as Task 9 gives it,
    re-sent once, read back, and the user told what it ends with; no loop.
82. **The mutants:** 154, in six groups, one a task's: 152 as the prototype
    ran them (spec §5's list and what the parts and rulings (a), (m) and
    (q) added) and two this plan added for two tests no run had shown red
    (M2.19 and M3.23, decision 69), each a throwaway edit run at the last
    commit by this plan's script, the tree clean after each, each run under
    a time limit, its process group killed whole on it. A text mutant (a
    page, a table, `deny.toml`, the notices, a workflow) runs the built
    test binaries, `inventory.sh --check` or `cargo-deny` as it names, with
    no rebuild; a code mutant (a root's attribute, the runtime, std, the
    parser, the lexer, `fuzz.rs`' oracles) rebuilds after applying and
    after restoring. No mutant changes `Cargo.lock` (part 2 left those
    out). The lookup rule's own mutants (M4.1, M4.2) run against the unit
    tests alone, never the fuzz programs, whose accepted names would go to
    the system's resolver (spec §5); the canary's (M5.19 to M5.22) run the
    two programs that connect, each stopped before its first input. By
    task, each with the tests the prototype saw fail:
    - **Task 2, the `unsafe` inventory** (part 1's and ruling (a)'s,
      `$P/proto66/p1/mutants/`, `$P/proto66/p2/red/A-M12.log`): M2.1 an
      `unsafe {}` in `crates/nova-runtime/src/time.rs`
      (`every_unsafe_is_in_the_inventory`, block 0 to 1, its line named);
      M2.2 an `unsafe fn` in `nova-hir`, its `forbid` removed so that it
      compiles (the same: no row, and the lint `forbid` against none); M2.3
      an `extern "C" {}` block, M2.4 a `transmute` and M2.5 a
      `#[no_mangle]` in the runtime (each count, its lines listed); M2.6 a
      `.c` file (a native source not in the list); M2.7 `ui.rs`' row
      deleted; M2.8 `net.rs`' block count 49 to 50 in the table ("the table
      says 50, the code has 49"); M2.9 `unsafe` in a comment, a doc
      comment, a string and a raw string: **green by design**, counted by
      none; M2.10 `forbid` removed from `nova-parser`, M2.11 made `deny` in
      `nova-lsp`, M2.14 `deny` removed from `nova-cli` (the crate-lint
      half); M2.12 `logos`'s feature removed
      (`nova_lexer_takes_logos_with_forbid_unsafe`); M2.13 an `unsafe`
      block in `signal_sigint.rs` (the tests table, 2 to 3); M2.15
      `run.rs`' item `allow` removed (the compiler: "implementation of an
      `unsafe` trait"); M2.16 raw strings not blanked (the units and the
      inventory), M2.17 characters not blanked (two units and the
      inventory), M2.18 `#[test]` not recognised (its unit alone); this
      plan's M2.19, `benches/` not read as test code (the paths unit
      alone).
    - **Task 3, the dependency inventory** (part 2's D1 to D22,
      `$P/proto66/p2/mutants/`): M3.1 a crates row removed, M3.2 a row's
      version changed and M3.3 a row's licence `GPL-3.0-only` (each
      `the_dependency_inventory_matches_the_lock` and
      `every_crate_in_nova_is_in_the_notices`); M3.4 an exception for a
      crate not in the table, M3.5 an npm version, and M3.6 and M3.7 a
      summary's count (each `the_dependency_inventory_matches_the_lock`);
      M3.8 `ISC` out of the allow-list (the test, and `deny check licenses`
      on `ring`, `rustls-webpki` and `untrusted`); M3.9 `webpki-roots`'
      exception out (the test and `cargo-deny`); M3.10 `mach`'s ignore out
      (`denyadv`, `error[unmaintained]`); M3.11 a crate out of the notices,
      M3.12 a `(runtime)` mark, M3.13 a text's header renumbered, M3.18 a
      crate's licence in the notices differing from its row
      (`every_crate_in_nova_is_in_the_notices`); M3.14 a text altered,
      M3.19 and M3.20 the script changed (`--check`); M3.15 the notices out
      of `release.yml`'s pack step (`pack_copies_what_release_yml_packs`);
      M3.16 a row's `where` `nova` to `dev`
      (`the_dependency_inventory_matches_the_lock` and
      `every_crate_in_nova_is_in_the_notices`); M3.17 `runtime` `yes` on a
      dev row and M3.21 an npm row removed
      (`the_dependency_inventory_matches_the_lock`); M3.22 a dev row's
      licence and its summary changed together: the tests pass and
      `--check` fails, **by design** (spec §3.4: where a package goes is
      the script's); this plan's M3.23, the licence reader's old `/` read
      as `AND` (its unit, and `the_dependency_inventory_matches_the_lock`
      on `same-file`'s and `walkdir`'s `Unlicense/MIT`).
    - **Task 4, the test variable** (part 3's M1 to M10,
      `$P/proto66/p3/mutants/c6-*.log`): M4.1 the lookup rule out of
      `poll_lookup` (the lookup test and the child test); M4.2 `localhost`
      matched as a prefix (the lookup test, on `localhost.`); M4.3 the
      connect rule out of `open_connect` (the `net.rs` test: four numeric
      connects pending, a socket more each, the looked-up one `TimedOut` at
      2.00 s); M4.4 the rule after the tests' seam (the same, four sockets
      left); M4.5 the rule in `target_of`'s numeric branch alone (the
      `net.rs` test, the looked-up one); M4.6 IPv4 alone (the connect test
      on `[2001:db8::1]:80`, and the `net.rs` test); M4.7 the unspecified
      address allowed (the connect test on `0.0.0.0:80`); M4.8
      `ConnectionRefused` for `PermissionDenied` (the connect test's kind,
      the `net.rs` test's status, the child); M4.9 the variable's name
      misspelt and M4.10 its read made `false` (the child test).
    - **Task 5, the fuzz targets** (part 3's,
      `$P/proto66/p3/mutants/c7-*.log`, and part 4's,
      `$P/proto66/p4/mutants/A-*.log`): M5.1 a `panic!` in the parser's
      `advance` on two `..=` (the front end, 13 inputs); M5.2 a lexer loop
      on `€€` (the front end, at its 5 s deadline, the thread left behind);
      M5.3 `nova-parser`'s `MAX_DEPTH` 129 (the depth oracle, "P0002 at
      depth 129"); M5.4 `std/json`'s `MAX_DEPTH` 1,000 (the JSON target,
      nesting of 129 parsed); M5.5 `stringify` dropping an object's last
      key (the JSON target, "not one value"); M5.6 a JSON loop on `中` (the
      child limit, its index named); M5.7 an `.unwrap()` in `std/regex` on
      a count over 1,000 (`nova: panic:` and its index); M5.8 `\1` read as
      a literal (the subset oracle); M5.9 the runtime's `MAX_HEADER_COUNT`
      1,000 (the response target; the request target **survives**, std's
      own check holding the limit: ruling (n)); M5.10 the same with std's
      check out (the request target); M5.11 the runtime's
      `RESPONSE_MAX_HEAD_BYTES` 128 KiB alone: **survives**, std's
      `CLIENT_HEAD_BYTES` still capping (ruling (n)); M5.12 both raised (a
      head of 65,537 bytes `ok`); M5.13 a redirect followed at
      `max_redirects(0)` (the response target's oracle and the server's
      count); M5.14 `url_of`'s check of a port below 1 out; M5.15 the
      host's case kept (`cannot look up Example.com`); M5.16 the host with
      a port sliced a character late (the URL target through its canary,
      `0.0.0.0` read as `.0.0.0`); M5.17 the same with the canary on `:80`
      (the mutant's own crash); M5.18 late only for a non-empty host, the
      canary on `:80` (`cannot connect to 27.0.0.1:<port>` and the connect
      rule's words); M5.19 to M5.22 the runtime with the connect rule out,
      `0.0.0.0` allowed, the variable's name misspelt, its read made
      `false` (targets 5 and 6 "stopped before input 0: canary"); M5.23
      `fuzz.rs` not setting the variable (all five programs stop before
      input 0); M5.24 the URL model taking user information; M5.25 the JSON
      oracle comparing with `""` (the same-text rule); M5.26 the regex
      subset rule reversed; M5.27 the request head's oracle at more than 99
      headers; M5.28 the comparator comparing `t` with itself and M5.30
      M5.25's oracle with the same-text rule out (the unit test red, the
      target green); M5.29 the call site taking any difference:
      **survives** (ruling (r)); M5.31 members compared unsorted (the
      comparator's unit test, run alone: the JSON target fails too only
      when its process's hash seed makes a round trip give an object's
      members in another order, six inputs in part 4's run and none in
      replay B's; decision 66); M5.32 duplicate keys allowed (the unit
      test).
    - **Task 6, CI** (part 4's W1 to W23, `$P/proto66/p4/mutants/B-*.log`,
      and part 5's, `$P/proto66/p5/mutants/A-*.log`), each
      `the_workflows_are_pinned_read_only_and_wired` but M6.37: rule 3,
      M6.1 a `@v4` back, M6.2 a commit of 39 characters, M6.3 upper case,
      M6.4 not hex, M6.5 no comment, M6.6 `# latest`, M6.7 a branch's
      comment without its day, M6.38 a `toolchain:` input removed, M6.39
      the wrong toolchain, M6.40 one checkout on another commit; rule 1,
      M6.8 no top block, M6.9 `contents: write` at `ci.yml`'s top, M6.10
      `read-all`, M6.11 `packages: read` added; rule 2, M6.12 the
      Dependencies job given `contents: write`, M6.13 `id-token: write` on
      `publish`, M6.14 `attest` without `attestations: write`, M6.15 the
      `advisories` caller without its block; rule 8, M6.16 `rust-cache`
      back in the MSRV job; rules 2 and 6, M6.17 `attest`'s `if` removed,
      M6.18 `attest` on every push, M6.19 the `advisories` job removed,
      M6.20 it calling another workflow; rule 6, M6.21 `attest` out of
      `publish`'s `needs`, M6.22 `advisories` out of them, M6.23
      `publish`'s `if` removed, and ruling (q)'s M6.42 `attest`'s
      `subject-path` changed, M6.43 its download removed, M6.44 its
      download's path, M6.45 its name, M6.46 `publish`'s glob changed
      alone, M6.47 a narrower subject, M6.48 `publish` downloading
      elsewhere, M6.49 a second `subject-path`; rule 5, M6.24 the schedule,
      M6.25 the paths, M6.26 `workflow_call` out, M6.27 a push trigger,
      M6.28 the inventory's `--check` out, M6.29 `cargo fetch` out, M6.30
      `advisories` in `ci.yml`'s check, M6.31 an advisories step in
      `ci.yml`, M6.32 the cache key without the version, M6.33 the
      Dependencies job on Windows, M6.34 the install without `--locked`;
      rule 4, M6.35 two `CARGO_DENY_VERSION`s, M6.36 `latest`; rules 3 and
      6, M6.41 a local call to a missing file; M6.37 `THIRD-PARTY-NOTICES`
      out of the pack step (`pack_copies_what_release_yml_packs`); M6.50
      every checkout moved to one other well-formed commit: **survives**
      (ruling (r)); M6.51 both globs changed together: **green by design**,
      the glob read from `publish`.
    - **Task 7, the pages** (part 5's, `$P/proto66/p5/mutants/C9-*.log`),
      each `the_security_pages_cite_what_exists` but the test's own: M7.1 a
      cited test renamed in `crates/nova-index/tests/pack.rs`; M7.2 the
      same with the old name left in a comment; M7.3 a cited golden moved;
      M7.4 a page citing a missing file; M7.5 a line past the end; M7.6 a
      range reversed; M7.7 a range's end past the end; M7.8 line 0; M7.9 a
      `fn` named by its prefix; M7.10 `threat-model.md` removed; M7.11 a
      bare `build.rs`; M7.12 a missing directory; M7.13 a citation inside a
      fenced block: **green by design**; M7.14 `SECURITY.md` citing a
      missing file; and the test's code, each red in
      `a_span_is_read_as_what_it_cites`: M7.15 a citation that reads
      nothing, M7.16 no blanking, M7.17 fences read, M7.18 the line check
      removed (red once the unit gained its `citation_problems` case),
      M7.19 a `fn`'s boundary dropped. Three survive, each accepted and
      named in ADR 0069 (M5.11, M5.29, M6.50), one is caught by one of its
      two targets (M5.9), and three are green by design (M2.9, M6.51,
      M7.13); M3.22 is caught by `--check` alone, by design. All 152 of the
      prototype's ran again at the last commit by this plan's script,
      replay B's (`1dc0d735`, 2026-12-16), a code mutant a call and the
      text mutants in eight calls, every tree clean after each and every
      code mutant rebuilt: 150 as expected, 144 caught by exactly the tests
      or checks they name and the three survivors and three green ones as
      above; M2.15 and M5.31 read `CAUGHT OTHERWISE`, M2.15 caught by the
      build as designed but named by the runner's prefix, and M5.31 by the
      comparator's unit test alone, the JSON target passing in that run:
      both this plan's script, now fixed (decision 66); with this plan's
      two more, each run once at `1dc0d735` on 2026-12-17 and
      `caught, as expected` (decision 66), Task 9, Step 5 reads
      `154 148 3 3 154`. Times by the results' lines, the replay's on this
      machine: 1,567 s in all (code mutants 1,513 s, text 54 s; about 30.5
      min of wall time); the longest M5.6, 152 s (its fuzz run 120.2 s),
      then M5.2 50 s, M5.1 45 s, M5.3 42 s and M5.12 41 s; a code mutant on
      the runtime or std 25 to 38 s, on a test file 1 to 8 s; a text mutant
      0 to 7 s (`$P/plan66/replay/exec66/mut/results.txt`).
83. **The measures not made again** (K10, R5; 6.5b's decision 65): the
    lexer's bench, `--dump-tokens` over std's 26 sources and `selfhost.rs`'
    base and tip are part 1's, the base beside the tip in one session, and
    ADR 0069 keeps them; this plan does not measure them again, the base's
    binaries having gone with part 1's worktree and this plan working in
    one tree. `PGW` builds the playground's wasm at Task 2 and at the last
    commit, its size to the ledger (2,370,100 bytes at the split's Task 2,
    part 1's tip's byte for byte).
84. **No browser test here** **(differs from 6.5b's decisions 65 and 67):**
    6.6 changes no file the playground's page, its tests or the Browser
    job's tests read, but `nova-lexer`'s checked reads inside the
    playground's compiler, whose wasm `PGW` builds and measures and whose
    lexing the workspace's lexer tests and the front-end target hold
    natively. The playground's Node and Chromium tests and the Browser
    job's are CI's (the Playground and Browser jobs); Playwright 1.63.0
    here is not CI's pinned 1.56.1 in any case.
85. **What no test holds, and what is left to CI:** the attestations' first
    run and `gh attestation verify` on their statements (K22), and the
    three tag-only jobs; GitHub's reading of each workflow, and the pins'
    commits, which it resolves at each job's set-up (ruling (r));
    `inventory.sh` under `gawk` (ruling (k)); the advisories and yank flags
    of the pull request's day (K13); the Dependencies job's first build and
    its cache; macOS and Windows (Review Focus 12); the MSRV job's cold
    time; the optimised playground (no `wasm-opt` here) and the browser
    tests (decision 84); the package gate, whose script fetches; the threat
    model's items marked unheld (spec §3.1), the scanner's blindness to
    macros (spec §9 risk 12), and GitHub's disabling of a scheduled
    workflow after 60 days without activity (spec §9 risk 10); GitHub's
    settings, the user's after the merge (K17).
86. **A fuzz finding, and a failure outside a block** (R28; ruling (aa)): a
    fuzz target that fails is a finding, not a flake: the executor stops
    that task, keeps the input it names,
    `temp_dir()/nova-fuzz-<target>-<seed>-<index>.txt`, and its log, and
    the main session brings it to the user with the input, to be fixed in
    6.6 with a golden or recorded as unheld (R28). The JSON target failing
    even once is such a stop. A failure of any other test outside the
    task's blocks, the IPv6 test aside: that run of `S` once more; then the
    test alone five times, `S --lib -- <name> --exact` for a library's test
    or `S --test <target> -- <name> --exact` for an integration test's,
    each logged; passing each time, it goes in the ledger as a flake, as
    ruling (aa) did, and the task goes on; failing again, stop for the main
    session. No code changes for it.
87. **The review and its fixes:** the records come before the review (spec
    §7 as approved), so one fresh read-only reviewer reads the branch's
    diff from `b99e0134`, the spec with its amendment, this plan and the
    records, the Review Focus first. A fix is test first where a test can
    show it; a fix that changes what a page or a record says, or moves a
    line one cites, brings it and its citations' check up to date in the
    same commit, `6.6: the review's fixes`, each keeping the day Tasks 7
    and 8 gave it; a fix that adds a dated line adds its row to
    `redate.sh`'s history; a fix that changes an `unsafe` or a table's
    subject updates `unsafe.md` or runs `inventory.sh` in the same commit;
    a change to the lock or a manifest is the user's (decision 70). If the
    reviewer's report file is refused, its final message carries the
    report.
88. **The pull request:** its title spec §7's, "Phase 6.6: hardening"; not
    a draft (R21); its body as 6.5b's (Summary, Changes, Testing,
    Stability, Phase Gate Criteria), from the ledger, naming the spec with
    its amendment's day, this plan and ADR 0069, no local path, no person,
    no model identifier outside its last three lines (the Conventions); it
    says what this pull request's CI and its Advisories and Release runs
    show first (decision 85), that the attestations have not run and when
    they will (K22), the advisories decided and how one found now is
    handled (K13, K25 to K28), and the size (K23, K29); it ends as Task 9
    gives it; sent once, re-sent once if the server changed its end, read
    back (decision 81).
89. **The merge:** by rebase, on the user's word, pinned to the head's full
    40 hex digits, after `git fetch origin main` shows `main` at
    `1b267032`, the spec commit's parent; if it moved, stop and ask the
    user. Never auto-merge. `main`'s new hashes go in the ledger; Task 10
    follows.
90. **The gate** (spec §12), after `main`'s CI and the checks on `main`
    (Task 10), for the user, item by item, from the ledger: merged by
    rebase on their word, CI green on the pull request and on `main`'s
    merged commit; the plan's gate for 6.6
    (`docs/phase-6-plan.md:762-763`): the documents merged, the inventory
    tests and the fuzz targets passing in CI, the dependency check passing
    with each exception reasoned; with it gate item 1's in-repository part
    (`:41-46`), the external audit recorded as not done (K19); what K1 to
    K30 add, each by its evidence (spec §12's list, with K25 to K30: the
    lock's sixteen lines, the pins, `mach`'s ignore, one pull request, the
    Security heading); fmt, Clippy, MSRV 1.78 and the package gate; the
    differential on three systems and the bootstrap; the Release workflow
    green on this pull request; ADR 0069 and spec §8's notes merged. **What
    it shows of the attestations, and what it cannot** (K22): it shows the
    `attest` job's form, held by the workflows' test, and that GitHub read
    `release.yml` on this pull request and skipped `attest`, the
    `advisories` caller and `publish` as tag-only jobs; it cannot show that
    `attest` runs, that its statement is made or that
    `gh attestation verify` accepts it, which is the next real release's
    first run and `docs/releasing.md`'s release check, and ADR 0069 says
    that they have not run. Then K17's checklist (decision 91), and 6.7
    waits for the user's word.
91. **K17's checklist, after the merge** (spec §3.14, R24): the main
    session gives the user the list and sets nothing itself: 1. Dependabot
    alerts on (off when the research read them); security updates the
    user's choice, each a pull request that changes the lock. 2. `main`
    protected by a ruleset or branch protection: no force push, no
    deletion; the required checks `ci.yml`'s jobs and the new Dependencies
    job, by the names GitHub shows on `main`'s run (`Test (ubuntu-24.04)`
    and the rest), not Advisories or Release, which run only on some paths
    and would hold every other pull request; whether a branch must be up
    to date first, the user's. 3. Secret scanning and push protection on;
    the keys under `tests/tls/` are public by design (6.5b's H21), and an
    alert on them is closed as used in tests. 4. Actions: the default
    token "read repository contents", and Actions not allowed to approve
    pull requests. 5. Private vulnerability reporting stays on. A later
    change's records note what the user set (K17).

### Before Task 0: the plan's commit and the user's answer (the main session's step)

The main session does this itself, before any task runs; it is no
subagent's step.

- [ ] **Step 1: This plan's commit** (decision 77), on
  `claude/loving-archimedes-frtf5q-66` at `b99e0134`, `git status --short`
  empty: the plan at the path `PLAN` names (the env file's, Conventions);
  the amendment appended to the spec, a blank line before it, its heading
  dated with the commit's UTC day; then the check that the heading carries
  that day, and the commit with its two trailer lines, its subject §7's
  item 2 as decision 77 writes it. The env file comes in Task 0, so every
  tool call of this step starts with `P=<the scratch directory>; export P;
  cd <the repository>`, the two paths the main session's own. First the
  branch, each a command of its own:

  ```sh
  git status --short
  git checkout claude/loving-archimedes-frtf5q-66
  git rev-parse --short=8 HEAD; git log --oneline -1
  ```

  Expected: nothing; the checkout; `b99e0134` and `b99e0134 docs: the Phase
  6.6 spec is approved`. Another head, or a tree that is not clean: stop,
  and nothing is committed. Then the message:

```sh
mkdir -p "$P/exec66"
cat > "$P/exec66/msg-66-plan.txt" <<'EOF'
Plan Phase 6.6: hardening, and the spec's dated amendment

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  Then, each a command of its own (the plan's and the amendment's drafts
  are the main session's, in `$P/plan66/`. The plan committed is
  `$P/plan66/plan-inlined.md`, not `plan-draft.md`, whose thirteen patch
  blocks each hold a one-line placeholder: before this step the main
  session writes `plan-inlined.md` from the draft, each placeholder line
  replaced by its patch's text, `$P/split66/patches/<name>.patch`, and
  checks that the env file's `block` takes each patch out of it byte for
  byte, so that the committed plan holds no placeholder. `cp` copies the
  plan byte for byte; the amendment's draft heading reads
  `## Amendment (2026-12-..)`, which the `sed` matches with its dots):

  ```sh
  mkdir -p docs/superpowers/plans; cp "$P/plan66/plan-inlined.md" docs/superpowers/plans/2026-12-14-phase-6-6-hardening.md
  sed -n '1p' "$P/plan66/spec-amendment.md"
  { printf '\n'; sed "1s/^## Amendment ([0-9.-]*)$/## Amendment ($(date -u +%F))/" "$P/plan66/spec-amendment.md"; } >> docs/superpowers/specs/2026-12-13-phase-6-6-hardening-design.md
  grep -c "^## Amendment ($(date -u +%F))$" docs/superpowers/specs/2026-12-13-phase-6-6-hardening-design.md
  git add docs/superpowers; git status --short
  git commit -F "$P/exec66/msg-66-plan.txt"
  TZ=UTC git log -1 --date=format-local:%Y-%m-%d --format=%ad; sed -n 's/^## Amendment (\([0-9-]*\))$/\1/p' docs/superpowers/specs/2026-12-13-phase-6-6-hardening-design.md
  ```

  Expected: `## Amendment (2026-12-..)`; then `1`, or `0` if the day turned
  between the `sed` and the count, the heading holding the day before: not
  a stop, and the append is not run again; the steps go on, the last line
  shows the two days, and the turn's commands below set the heading right
  (decision 73); `A` the plan and `M` the spec, alone; the commit; then the
  same day twice (the commit's and the heading's). **If the day turned
  between the heading and the commit** (the two days differ), the heading
  takes the commit's own day, which an amend keeps, and the commit is
  amended, before Task 0, each a command of its own. The `sed` rewrites the
  one heading in place; running the append again would add a second
  amendment:

  ```sh
  sed -i "s/^## Amendment ([0-9]\{4\}-[0-9][0-9]-[0-9][0-9])$/## Amendment ($(TZ=UTC git log -1 --date=format-local:%Y-%m-%d --format=%ad))/" docs/superpowers/specs/2026-12-13-phase-6-6-hardening-design.md
  git add docs/superpowers; git status --short
  git commit --amend -F "$P/exec66/msg-66-plan.txt"
  git status --short; grep -c '^## Amendment (' docs/superpowers/specs/2026-12-13-phase-6-6-hardening-design.md
  TZ=UTC git log -1 --date=format-local:%Y-%m-%d --format=%ad; sed -n 's/^## Amendment (\([0-9-]*\))$/\1/p' docs/superpowers/specs/2026-12-13-phase-6-6-hardening-design.md
  ```

  Expected: nothing; `M` the spec alone; the amended commit, its `Date:`
  the first commit's; nothing and `1` (one amendment); then the commit's
  day twice.
- [ ] **Step 2: One question.** The main session asks the user how to
  execute this plan: subagent-driven, which its header recommends, or
  inline. Nothing starts until the user has answered. The answer goes in
  the ledger (Task 0, Step 5).

### Task 0: The baseline

**Files:** none in the repository. `$P/env66-exec.sh`, `$P/exec66/`,
`$P/ledger-66.md`.

- [ ] **Step 1: The env file, the disk's script, and `cargo-deny`'s
  copies.** Write `$P/env66-exec.sh` with the Conventions' text, `P` and
  the repository's path filled in; `bash -n` it; then, in every tool call
  from here on, `source "$P/env66-exec.sh"` first. It prints nothing; `grep
  nova-limit /proc/self/cgroup` prints `N:pids:/nova-limit`. Then
  `dedup.py`, 6.5b's, its directory this plan's, which the disk check calls
  for when `S`'s third run would start under 9,050 MiB; still under 9,000
  after it, the run does not start: stop and ask the main session (Global
  Constraints):

```sh
cat > "$P/exec66/dedup.py" <<'NOVA_66_EOF'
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
$EXEC/logs/dedup.log ($EXEC is $P/exec66 unless set); it prints how many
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
EXEC = os.environ.get("EXEC", f"{P}/exec66")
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
NOVA_66_EOF
```

  Then the prototype's `cargo-deny` and its database, copied, so that
  nothing this plan runs writes under `$P/proto66/` (`cargo-deny` takes a
  lock file beside the database it reads), each a command of its own:

  ```sh
  [ -e "$P/exec66/cargo-deny" ] || cp "$P/proto66/cd-root/bin/cargo-deny" "$P/exec66/cargo-deny"
  [ -e "$P/exec66/adb-root" ] || cp -a "$P/proto66/adb-root" "$P/exec66/adb-root"
  sha256sum "$P/exec66/cargo-deny"; "$P/exec66/cargo-deny" --version
  git -C "$P/exec66/adb-root/advisory-db-3157b0e258782691" log -1 --format='%H %cI'
  ```

  Expected:
  `7fae21cfca321e4d391fb38bfe9d1af667b2e0587253d8e00fdc571b70bd9f2f`, then
  `cargo-deny 0.22.3`; `9af89d8dc6de67777f9d58b78106c8add835ea2b
  2026-12-11T09:57:40+01:00`. The directory's name is the one 0.22.3
  derives from `deny.toml`'s `db-urls`, so a `db-path` of
  `$P/exec66/adb-root` finds it (decision 76).
- [ ] **Step 2: The branch, the tools and the disk.** Each a command of its
  own: `git log --oneline -2` shows this plan's commit on `b99e0134`;
  `git status --short` prints nothing; `rustup toolchain list` lists
  `stable-x86_64-unknown-linux-gnu` and `1.78-x86_64-unknown-linux-gnu`,
  and no `1.78.0-x86_64-unknown-linux-gnu` (the main session removed it on
  2026-12-16; ruling (ab), decision 75), and `echo "$RUSTUP_AUTO_INSTALL"`
  prints `0` (the env file's); `rustup target list --installed` lists
  `wasm32-unknown-unknown` and `x86_64-unknown-linux-gnu`; `rustc -V` is
  1.97 (`rustc 1.97.0 (2d8144b78 2026-07-07)` on 2026-12-16) and
  `RUSTUP_TOOLCHAIN=1.78 rustc -V` is 1.78 (`rustc 1.78.0 (9b00956e5
  2024-04-29)`); `node -v` is v22 (v22.23.5); `clang-18 --version` is 18
  (18.1.3); `awk -W version 2>&1 | head -n 1` prints `mawk 1.3.4 20240123`
  and `command -v gawk` prints nothing (ruling (k)); `command -v wasm-opt`
  prints nothing (decision 85); `sha256sum Cargo.lock` prints
  `aa688d5a602a1804590a8ac52d4ee6f3c834f887ea1fd47aaeff4b7cdad5afd2`;
  `nproc` prints 4. The disk check, the log's first line: `dfchk "Task 0
  Step 2, the start"`. Expected: at least 6,451 MiB (19,116 on 2026-12-16,
  with the split's runs beside it; 18,851 at the replay's start, the same
  day; decision 78).
- [ ] **Step 3: The build.** Each a command of its own:

  ```sh
  dfchk "Task 0 Step 3, before the baseline's build"
  cargo build --locked --workspace
  cargo test --locked --workspace --no-run
  dfchk "Task 0 Step 3, after the build"
  ```

  Expected: each build `Finished`, with no warning (20.6 and 37.7 s in the
  replay); each reading at least 6,451 MiB.
- [ ] **Step 4: The suite at the base.** `S` in three runs (prefix `s0`),
  its third with the first two globs alone, `S --test '[!s]*' --test
  's[!e]*'` (ruling (z)), then `SH > "$P/exec66/sh-0.txt" 2>&1` with its
  build, each as the Conventions' blocks write them, with this step's
  labels. Expected: `1371 1 8` (24 result lines), `2 0 0` (22) and
  `1606 0 1` (71): `2979 1 9 117`, the IPv6 test the one failure, as 6.5b's
  last run gave it at `1b267032`'s tree and the split at Task 1's, whose
  test files are these (165, about 1 and 307 s there, 2026-12-14; 144.8,
  1.8 and 252.4 s wall in the replay, 2026-12-16, its finished-in sums
  144.57, 0.29 and 252.11 s); `grep -c 'Running tests/security.rs'` prints
  0 and so does `grep -c 'Running tests/selfhost.rs'`; `SH`:
  `73 passed; 0 failed; 3 ignored`, `finished in` about 190 to 255 s (the
  split's 254.31 s at Task 1's tree; prototype part 1's 204.42 to 210.12 s
  at its base; the replay's 193.54 s, its selfhost build 11.1 s: a time is
  a record, not a check); the disk at least 9,000 MiB before the third run
  (the replay read 18,851 MiB before each of `S`'s runs, 18,821 and 18,851
  after the first two, 16,596 right after the third, 18,851 before `SH` and
  18,761 right after it). No `dedup.py` before the third run is expected
  (decision 78); the Conventions' rule holds if the disk reads under 9,050.
  Then `cleantmp`.
- [ ] **Step 5: The ledger.** Start `$P/ledger-66.md` with the date, the
  branch's head, the toolchains (`rustc -V` of stable and of 1.78,
  `rustup toolchain list`, and the stable's targets), `node -v`,
  `clang-18 --version`'s first line, `awk`'s version, `cargo-deny`'s
  version and sha256 and the database's commit (Step 1), the lock's sha256,
  the CPUs (`nproc`), the disk, Steps 3 and 4's figures, and the execution
  style the user chose.

### Task 1: The lock: serde 1.0.230 and pin-project-lite 0.2.19, off yanked versions, and rustls 0.23.47, rustls-webpki 0.103.17, serde_json 1.0.157 and pulldown-cmark 0.13.6, off their advisories

**Files:** modify `Cargo.lock` (sixteen lines: the version and checksum of
`serde`, `serde_core`, `serde_derive`, `pin-project-lite`,
`pulldown-cmark`, `rustls`, `rustls-webpki` and `serde_json`; no dependency
list changes, 255 packages before and after), `Cargo.toml` (the workspace's
`pulldown-cmark` `=0.13.4` to `=0.13.6`, its comment),
`crates/nova-runtime/Cargo.toml` (`rustls` `=0.23.45` to `=0.23.47`, its
comment) and `crates/nova-cli/Cargo.toml` (`rustls`, a dev-dependency, the
same, its comment); spec §7's item 3 as the amendment's item 2 has it. One
block, `t1-deps`, no test file: the red is `cargo-deny`'s, outside the tree
(decision 69). No workflow, script or source line.

- [ ] **Step 1: The main session's step, the day of this task's commit**
  (ruling (ae), decision 70; K4, K21; spec §3.12, §4 item 3). The main
  session does this itself, logged in its record with each command, its
  exit status and what it fetched; no subagent and no executor runs it, and
  nothing else of this plan reaches the network. Every tool call starts
  with `source "$P/env66-exec.sh"`; the branch is at this plan's commit,
  `git status --short` empty. First the eight index entries and the block's
  lock lines, each a command of its own:

  ```sh
  mkdir -p "$P/exec66/idx"; block t1-deps
  for p in se/rd/serde se/rd/serde_core se/rd/serde_derive pi/n-/pin-project-lite ru/st/rustls ru/st/rustls-webpki se/rd/serde_json pu/ld/pulldown-cmark; do curl -sS --fail -o "$P/exec66/idx/${p##*/}.jsonl" "https://index.crates.io/$p"; echo "${p##*/} exit $?"; done
  python3 -I "$P/exec66/idx69.py" "$P/exec66/idx" "$P/exec66/t1-deps.patch"; echo "exit $?"
  ```

  with `idx69.py` written first (its here-document below, then `python3 -I
  -m py_compile "$P/exec66/idx69.py"; echo "exit $?"`, `exit 0`):

```sh
cat > "$P/exec66/idx69.py" <<'NOVA_66_EOF'
#!/usr/bin/env python3
"""idx69.py DIR PATCH: the index entries of the eight packages Task 1's block
moves (the main session's step, ruling (ae)), read from the files DIR holds,
one a package, each crates.io's sparse index entry as `curl` fetched it,
against the block's lock lines in PATCH (the env file's `block t1-deps`).

For each package the block gives a version and a checksum (its `+version`
and `+checksum` lines, under its ` name = ` line): the index's entry for that
version must say `"yanked":false`, its `rust_version` must be what the plan
gives, and its `cksum` must be the block's checksum. Prints a line a package
and `idx: ok` or `idx: FAILED`; a yanked target is a stop for the user."""
import json
import os
import re
import sys

WANT = {"serde": "1.71", "serde_core": "1.71", "serde_derive": "1.71", "pin-project-lite": "1.37",
        "rustls": "1.71", "rustls-webpki": "1.71", "serde_json": "1.71", "pulldown-cmark": "1.71.1"}
idx_dir, patch = sys.argv[1:3]
lock, name, ver, inlock = {}, None, None, False
for l in open(patch, encoding="utf-8").read().split("\n"):
    if l.startswith("diff --git "):
        inlock = l == "diff --git a/Cargo.lock b/Cargo.lock"
    elif inlock and re.match(r'^ name = "', l):
        name = l.split('"')[1]
    elif inlock and l.startswith('+version = "'):
        ver = l.split('"')[1]
    elif inlock and l.startswith('+checksum = "') and name and ver:
        lock[name] = (ver, l.split('"')[1])
        name = ver = None
bad = 0
if set(lock) != set(WANT):
    print(f"idx: FAILED: the block moves {sorted(lock)}, not the eight")
    sys.exit(1)
for n in sorted(WANT):
    ver, ck = lock[n]
    path = os.path.join(idx_dir, f"{n}.jsonl")
    rows = [json.loads(l) for l in open(path, encoding="utf-8") if l.strip()] if os.path.exists(path) else []
    e = next((r for r in rows if r.get("vers") == ver), None)
    if e is None:
        print(f"FAIL {n} {ver}: not in the index's entry ({len(rows)} versions read)")
        bad += 1
        continue
    ok = e.get("yanked") is False and e.get("rust_version") == WANT[n] and e.get("cksum") == ck
    bad += not ok
    same = "the block's" if e.get("cksum") == ck else "NOT the block's"
    print(f"{'ok' if ok else 'FAIL'} {n} {ver}: yanked {str(e.get('yanked')).lower()}, rust_version "
          f"{e.get('rust_version')}, cksum {e.get('cksum', '')[:8]}..., {same}")
print("idx: ok" if not bad else "idx: FAILED")
sys.exit(1 if bad else 0)
NOVA_66_EOF
```

  Expected: `exit 0` for each of the eight; then these nine lines and
  `exit 0`, as the main session's read of 2026-12-13 gave them
  (`$P/proto66/net/idx-*.jsonl`):

  ```
  ok pin-project-lite 0.2.19: yanked false, rust_version 1.37, cksum f120c8d5..., the block's
  ok pulldown-cmark 0.13.6: yanked false, rust_version 1.71.1, cksum 3db2be46..., the block's
  ok rustls 0.23.47: yanked false, rust_version 1.71, cksum 4ac0e747..., the block's
  ok rustls-webpki 0.103.17: yanked false, rust_version 1.71, cksum e3a0760a..., the block's
  ok serde 1.0.230: yanked false, rust_version 1.71, cksum 8437a8b4..., the block's
  ok serde_core 1.0.230: yanked false, rust_version 1.71, cksum 10d1b8f4..., the block's
  ok serde_derive 1.0.230: yanked false, rust_version 1.71, cksum b0ae7ca7..., the block's
  ok serde_json 1.0.157: yanked false, rust_version 1.71, cksum debc07d7..., the block's
  idx: ok
  ```

  **A `FAIL` line** (a target yanked that day, another `rust_version`, or a
  checksum not the block's) is a stop: the main session brings the line,
  and the versions of that package the index holds that are not yanked, to
  the user (K4, K13), and nothing more of this task runs until they answer.
  Then K4's two commands, on the base's lock, each a command of its own
  (`CARGO_NET_OFFLINE=false` for these two alone, the env file's `true`
  being the rule):

  ```sh
  git status --short; sha256sum Cargo.lock
  CARGO_NET_OFFLINE=false cargo update -p serde --precise 1.0.230 > "$P/exec66/t1-update.txt" 2>&1; echo "exit $?"
  CARGO_NET_OFFLINE=false cargo update -p pin-project-lite --precise 0.2.19 >> "$P/exec66/t1-update.txt" 2>&1; echo "exit $?"
  grep -E '^ *Updating [a-z_-]+ v' "$P/exec66/t1-update.txt"
  sha256sum Cargo.lock
  git diff Cargo.lock | grep '^[-+][^-+]'
  git checkout -- Cargo.lock; sha256sum Cargo.lock; git status --short
  ```

  Expected: nothing and
  `aa688d5a602a1804590a8ac52d4ee6f3c834f887ea1fd47aaeff4b7cdad5afd2
  Cargo.lock`; `exit 0` twice; four `Updating` lines, `serde`, `serde_core`
  and `serde_derive` v1.0.229 -> v1.0.230 and `pin-project-lite` v0.2.17 ->
  v0.2.19 (cargo's words, as the replay's offline run printed them: the
  four names and versions are what counts);
  `d49b4c122c303ba1d56585d50afb817a05c9036b5f445293e6c9ad92b66b2435
  Cargo.lock`, the prototype's first lock commit's (`a6e7537f`); then
  exactly spec §3.12's eight lines, old and new:

  ```
  -version = "0.2.17"
  +version = "0.2.19"
  -checksum = "a89322df9ebe1c1578d689c92318e070967d1042b512afbe49518723f4e6d5cd"
  +checksum = "f120c8d5021b34abd2f2ffd7ee96687cbcd6c54a3e68d86b6169f4a5cd480ffe"
  -version = "1.0.229"
  +version = "1.0.230"
  -checksum = "4148590afebada386688f18773da617792bf2ef03ffc1e4cbd2b1d45b023e0ba"
  +checksum = "8437a8b4601ee770ce0c773480d21c760ee62f8fd64acfa662c4ab70a984f7a9"
  -version = "1.0.229"
  +version = "1.0.230"
  -checksum = "67dca2c9c51e58a4791a4b1ed58308b39c64224d349a935ab5039aa360942a48"
  +checksum = "10d1b8f4d9b0d838d1d99669695e4f1624eee663c864b8082bf19e9ee97d9d28"
  -version = "1.0.229"
  +version = "1.0.230"
  -checksum = "e7a5d71263a5a7d47b41f6b3f06ba276f10cc18b0931f1799f710578e2309348"
  +checksum = "b0ae7ca74a3d1f19b1f0505dd53c9be96d8f4b54175516764124da7422cfb85e"
  ```

  and `aa688d5a...` again, the tree clean. A command that fails, another
  sum or another line: stop, the lock restored by
  `git checkout -- Cargo.lock`, and the main session asks the user. K25 to
  K28's four updates are not run again: the block carries their lines, each
  read above against its index entry (decision 70). The record names each
  command, its exit status and the day; the ledger takes the nine lines and
  the two sums. Then the executor's steps.
- [ ] **Step 2: The red, outside the tree** (decision 69; decision 76).
  Task 3's `deny.toml`, taken out of this plan's `t3-code` block
  (Conventions, "`cargo-deny` and the inventory"), then `cargo-deny`'s
  advisories on the base's lock, each a command of its own:

  ```sh
  block t3-code
  awk '/^diff --git a\/deny.toml b\/deny.toml$/ { f = 1; next } f && /^diff --git / { exit } f && /^\+/ && !/^\+\+\+ / { print substr($0, 2) }' "$P/exec66/t3-code.patch" > "$P/exec66/deny-t3.toml"
  sha256sum "$P/exec66/deny-t3.toml"
  dfchk "Task 1 Step 2, before cargo-deny's advisories"
  denyadv "$P/exec66/deny-t3.toml" > "$P/exec66/t1-red.txt" 2>&1; echo "exit $?"
  grep -c '^error\[vulnerability\]' "$P/exec66/t1-red.txt"; grep -c '^error\[yanked\]' "$P/exec66/t1-red.txt"
  grep -o 'RUSTSEC-[0-9]*-[0-9]*' "$P/exec66/t1-red.txt" | LC_ALL=C sort -u | tr '\n' ' '; echo
  grep -o 'detected yanked crate (.*' "$P/exec66/t1-red.txt" | LC_ALL=C sort
  tail -n 1 "$P/exec66/t1-red.txt"; git status --short
  ```

  Expected:
  `6ba332bbffa8ca734b2f1014d3fc800e6d7463dc2429674b9decbf46f9a4477f`; the
  reading at least 6,451 MiB; `exit 1`; `10` and `4`; `RUSTSEC-2026-0346
  RUSTSEC-2026-0347 RUSTSEC-2026-0348 RUSTSEC-2026-0349 RUSTSEC-2026-0382
  RUSTSEC-2026-0414 RUSTSEC-2026-0433 RUSTSEC-2026-0649 RUSTSEC-2026-0650
  RUSTSEC-2026-0659 ` (no `RUSTSEC-2020-0168`: the file ignores `mach`'s
  notice, K28); these four lines, cargo-deny's words, sorted:

  ```
  detected yanked crate (`cargo update -p serde_core` will most likely not work)
  detected yanked crate (try `cargo update -p pin-project-lite`)
  detected yanked crate (try `cargo update -p serde_derive`)
  detected yanked crate (try `cargo update -p serde`)
  ```

  then `advisories FAILED`; nothing from `git status --short` (the file and
  its copy are outside the tree). So the split's run at `b99e0134`
  (`$P/split66/runs/t1-deps/deny-adv-T0.log`). Any other output: stop,
  record it in the ledger, and ask the main session before going on; a test
  failing outside the task's blocks is decision 86's. The replay printed
  each line as here, its log the split's but for the path, `denyadv` in
  0.59 s, and read 18,849 MiB before it.
- [ ] **Step 3: The block.** `patch_block t1-deps` (the block below), then
  `git status --short` and `sha256sum Cargo.lock`. Expected: nothing from
  `patch_block`; ` M Cargo.lock`, ` M Cargo.toml`,
  ` M crates/nova-cli/Cargo.toml` and ` M crates/nova-runtime/Cargo.toml`;
  `b21f30d13219b7313eed2c08d60796d84afaffa8b292b7d70fc5ccc1813043d7
  Cargo.lock`.

<!-- patch t1-deps -->
````diff
diff --git a/Cargo.lock b/Cargo.lock
index 571a772e..d89fba33 100644
--- a/Cargo.lock
+++ b/Cargo.lock
@@ -1323,9 +1323,9 @@ checksum = "9b4f627cb1b25917193a259e49bdad08f671f8d9708acfd5fe0a8c1455d87220"
 
 [[package]]
 name = "pin-project-lite"
-version = "0.2.17"
+version = "0.2.19"
 source = "registry+https://github.com/rust-lang/crates.io-index"
-checksum = "a89322df9ebe1c1578d689c92318e070967d1042b512afbe49518723f4e6d5cd"
+checksum = "f120c8d5021b34abd2f2ffd7ee96687cbcd6c54a3e68d86b6169f4a5cd480ffe"
 
 [[package]]
 name = "plotters"
@@ -1422,9 +1422,9 @@ dependencies = [
 
 [[package]]
 name = "pulldown-cmark"
-version = "0.13.4"
+version = "0.13.6"
 source = "registry+https://github.com/rust-lang/crates.io-index"
-checksum = "e9f068eba8e7071c5f9511831b44f32c740d5adf574e990f946ddb53db2f314e"
+checksum = "3db2be46835f013dd3f4fa7f5f7402c537787b54ebb6fe2b94bbdd7e2669bb7b"
 dependencies = [
  "bitflags 2.13.1",
  "memchr",
@@ -1620,9 +1620,9 @@ dependencies = [
 
 [[package]]
 name = "rustls"
-version = "0.23.45"
+version = "0.23.47"
 source = "registry+https://github.com/rust-lang/crates.io-index"
-checksum = "0d41d731c7d2f962d1ccc364cec258de3c0e93b38c2fb3ba97ac74513048d634"
+checksum = "4ac0e747c10d93d873fd4c50b26ef47ad92d1bfb48f6922003bb514070f6e88c"
 dependencies = [
  "log",
  "once_cell",
@@ -1644,9 +1644,9 @@ dependencies = [
 
 [[package]]
 name = "rustls-webpki"
-version = "0.103.15"
+version = "0.103.17"
 source = "registry+https://github.com/rust-lang/crates.io-index"
-checksum = "f3c3cf1d8b1e7d4927e2d154c3fcb02979afb9939629c62cd9048d4f07b60ac2"
+checksum = "e3a0760a887c14823fca5a1c970b01d47c328c696c0c64829d1df50e8f853fd5"
 dependencies = [
  "ring",
  "rustls-pki-types",
@@ -1688,9 +1688,9 @@ checksum = "8a7852d02fc848982e0c167ef163aaff9cd91dc640ba85e263cb1ce46fae51cd"
 
 [[package]]
 name = "serde"
-version = "1.0.229"
+version = "1.0.230"
 source = "registry+https://github.com/rust-lang/crates.io-index"
-checksum = "4148590afebada386688f18773da617792bf2ef03ffc1e4cbd2b1d45b023e0ba"
+checksum = "8437a8b4601ee770ce0c773480d21c760ee62f8fd64acfa662c4ab70a984f7a9"
 dependencies = [
  "serde_core",
  "serde_derive",
@@ -1698,18 +1698,18 @@ dependencies = [
 
 [[package]]
 name = "serde_core"
-version = "1.0.229"
+version = "1.0.230"
 source = "registry+https://github.com/rust-lang/crates.io-index"
-checksum = "67dca2c9c51e58a4791a4b1ed58308b39c64224d349a935ab5039aa360942a48"
+checksum = "10d1b8f4d9b0d838d1d99669695e4f1624eee663c864b8082bf19e9ee97d9d28"
 dependencies = [
  "serde_derive",
 ]
 
 [[package]]
 name = "serde_derive"
-version = "1.0.229"
+version = "1.0.230"
 source = "registry+https://github.com/rust-lang/crates.io-index"
-checksum = "e7a5d71263a5a7d47b41f6b3f06ba276f10cc18b0931f1799f710578e2309348"
+checksum = "b0ae7ca74a3d1f19b1f0505dd53c9be96d8f4b54175516764124da7422cfb85e"
 dependencies = [
  "proc-macro2",
  "quote",
@@ -1718,9 +1718,9 @@ dependencies = [
 
 [[package]]
 name = "serde_json"
-version = "1.0.151"
+version = "1.0.157"
 source = "registry+https://github.com/rust-lang/crates.io-index"
-checksum = "c841b55ecdae098c80dcae9cf767f6f8a0c2cdb3416bbef72181df4d0fe73f14"
+checksum = "debc07d7854b58dfc9e9b75c1ed833dbc8fa7e5a1458fc0c7e33d217567eb9cc"
 dependencies = [
  "itoa",
  "memchr",
diff --git a/Cargo.toml b/Cargo.toml
index 240417dd..505936fb 100644
--- a/Cargo.toml
+++ b/Cargo.toml
@@ -127,13 +127,14 @@ lsp-types = "0.97"
 # `nova doc` renders `///` docs as Markdown (spec
 # docs/superpowers/specs/2026-10-11-phase-3-5a-the-documentation-site-design.md
 # §9.1; ADR 0034). pulldown-cmark is the CommonMark crate rustdoc and mdBook
-# use. 0.13.4 declares Rust 1.71.1, and it is pinned so that `cargo update`
+# use. 0.13.6 (6.6: 0.13.4 had RUSTSEC-2026-0414 and 0433, wikilinks only,
+# off here) declares Rust 1.71.1, and it is pinned so that `cargo update`
 # cannot take a release with a higher minimum. Default features are off:
 # they bring getopts, for its command-line tool. `html` brings
 # pulldown-cmark-escape 0.11.0 (Rust 1.70). Its other dependencies are
 # unicase 2.10.0, which declares no minimum and builds on 1.78 (checked
 # 2026-10-11), and bitflags 2 and memchr, already locked.
-pulldown-cmark = { version = "=0.13.4", default-features = false, features = ["html"] }
+pulldown-cmark = { version = "=0.13.6", default-features = false, features = ["html"] }
 
 # The playground's compiler, `nova-playground` built for
 # wasm32-unknown-unknown (spec
diff --git a/crates/nova-cli/Cargo.toml b/crates/nova-cli/Cargo.toml
index 84ff6b37..1c158f9c 100644
--- a/crates/nova-cli/Cargo.toml
+++ b/crates/nova-cli/Cargo.toml
@@ -86,8 +86,8 @@ regex = "=1.13.1"
 # The TLS servers the HTTPS goldens' tests start on 127.0.0.1 (spec
 # docs/superpowers/specs/2026-12-11-phase-6-5b-https-for-the-http-client-design.md
 # section 3.8, ADR 0068): `rustls` as the runtime has it, pinned exactly to
-# the lock's 0.23.45. `default-features = false`, since the default
+# the runtime's 0.23.47. `default-features = false`, since the default
 # features would bring in `aws-lc-rs` and give `rustls` two providers in a
 # test build; `tls12` lets one server speak TLS 1.2 alone. No package is
 # added.
-rustls = { version = "=0.23.45", default-features = false, features = ["ring", "std", "tls12"] }
+rustls = { version = "=0.23.47", default-features = false, features = ["ring", "std", "tls12"] }
diff --git a/crates/nova-runtime/Cargo.toml b/crates/nova-runtime/Cargo.toml
index 79ebde78..6cec67c8 100644
--- a/crates/nova-runtime/Cargo.toml
+++ b/crates/nova-runtime/Cargo.toml
@@ -46,15 +46,16 @@ ring = "0.17"
 # `tls.rs`'s TLS client for `std/http`'s HTTPS (spec
 # `docs/superpowers/specs/2026-12-11-phase-6-5b-https-for-the-http-client-design.md`
 # section 3.8, ADR 0068): `rustls` on the `ring` above, with Mozilla's roots
-# from `webpki-roots` built in. Both pinned exactly. `rustls` 0.23.45 is the
-# version the lock already holds for `ureq`, and its `ring` provider carries
-# no deprecation, which a later 0.23 adds and `-D warnings` would refuse; its
-# error texts, which the client's messages carry, change between versions.
+# from `webpki-roots` built in. Both pinned exactly. `rustls` 0.23.47 (6.6:
+# 0.23.45 had RUSTSEC-2026-0346 to 0349, patched in 0.23.46) is the newest
+# whose `ring` provider carries no deprecation, which 0.23.48 adds and `-D
+# warnings` would refuse; its error texts, which the client's messages
+# carry, change between versions. One `rustls` serves `ureq` too.
 # `default-features = false` keeps out `aws-lc-rs`, post-quantum preference
 # and logging: `ring` is the provider, `std` gives the I/O, `tls12` lets a
 # TLS 1.2 server answer. The roots are pinned so they never move without a
 # record; one `webpki-roots` serves `ureq` too. Both declare Rust 1.71.
-rustls = { version = "=0.23.45", default-features = false, features = ["ring", "std", "tls12"] }
+rustls = { version = "=0.23.47", default-features = false, features = ["ring", "std", "tls12"] }
 webpki-roots = "=1.0.12"
 
 # `poll.rs`'s platform shim: `select`'s `fd_set` has a different bit-mask
````

- [ ] **Step 4: The green.** The build (Conventions), each a command of its
  own, with this step's labels; `S` in three runs (prefix `s1`), **its
  third with the first two globs alone,** `S --test '[!s]*' --test
  's[!e]*'` (ruling (z)), and `SH > "$P/exec66/sh-1.txt" 2>&1` with its
  build, as the Conventions' blocks write them, with this step's labels;
  then the checks (Conventions, "Each task"), the first of them
  `cargo-deny`'s advisories again, each a command of its own:

  ```sh
  denyadv "$P/exec66/deny-t3.toml" > "$P/exec66/t1-green.txt" 2>&1; echo "exit $?"; tail -n 1 "$P/exec66/t1-green.txt"
  git diff Cargo.lock | grep -c '^[-+][^-+]'
  grep -c 'Running tests/security.rs' "$P/exec66/s1-c.txt"
  cargo fmt --all -- --check
  dfchk "Task 1 Step 4, before clippy"
  cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
  dfchk "Task 1 Step 4, before the selfhost clippy"
  cargo clippy --locked --workspace --all-features --test selfhost -- -D warnings
  ./target/debug/nova fmt --check std examples selfhost; echo "exit $?"
  sha256sum Cargo.lock
  find . -name '*.snap.new' -not -path './target/*' | wc -l
  ```

  Expected: each build `Finished`, no warning; `S` `2979 1 9 117`, its runs
  `1371 1 8` (24 result lines), `2 0 0` (22) and `1606 0 1` (71), the IPv6
  test the one failure, and `0` from the selfhost count, as the split's at
  `dd1c5c16` (165, about 1 and 307 s); `SH`
  `73 passed; 0 failed; 3 ignored` (254.31 s at the split); then `exit 0`
  and `advisories ok`; `32` (sixteen lines, old and new); `0` (no
  `security.rs` yet); `cargo fmt` and `nova fmt` print nothing, `exit 0`;
  each Clippy command `Finished`, no warning; `b21f30d1...`; `0`. The
  goldens' and the TLS unit tests' `rustls` texts are among `S`'s,
  unchanged by 0.23.47 (K25). Any other output: stop, record it in the
  ledger, and ask the main session before going on; a test failing outside
  the task's blocks is decision 86's. The replay printed each line as here
  (2026-12-16): the builds 14.6 s (22 crates compiled again) and 38.1 s;
  `S` in 157.3, 1.5 and 263.2 s wall (finished-in sums 157.00, 0.24 and
  262.82 s), no run compiling anything; the selfhost build 11.9 s and `SH`
  186.44 s; `denyadv` 0.62 s; the two Clippy commands 12.9 and 2.1 s. It
  read 18,849 MiB before the build, 18,850 before each of `S`'s runs,
  16,596 right after the third, 18,850 before `SH` and 18,760 right after
  it. A test failing outside the block, the IPv6 test aside, is decision
  86's: that run once more, then the test alone five times, each logged; a
  stop for the main session if it fails again. Then `cleantmp`.
- [ ] **Step 5: Commit.** The message:

```sh
cat > "$P/exec66/msg-66-t1.txt" <<'EOF'
deps: serde 1.0.230 and pin-project-lite 0.2.19, off yanked versions, and rustls 0.23.47, rustls-webpki 0.103.17, serde_json 1.0.157 and pulldown-cmark 0.13.6, off their advisories

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  Then `git add -A`; `git status --short` lists 4 `M` (the files above);
  `git commit -F "$P/exec66/msg-66-t1.txt"`; then `git diff --stat dd1c5c16
  HEAD -- . ':(exclude)docs/superpowers'`, which prints nothing: the
  split's tree, but for `docs/superpowers`, where this plan and the spec's
  amendment are the branch's own. The main session's record names the
  commit's day beside Step 1's: the same UTC day (ruling (ae)); if the day
  turned between Step 1 and the commit, the main session says so in its
  record, and Step 1 is not run again unless the user asks.

### Task 2: The unsafe inventory, forbid(unsafe_code), and their test

**Files:** create `crates/nova-cli/tests/security.rs` (the tests block,
1,051 lines: the scanner that blanks comments, strings and characters,
`test_code`, `unsafe_form`, the lint reader, the six units
`the_scanner_counts_no_unsafe_in_a_comment_or_a_literal`,
`the_scanner_tells_a_char_from_a_lifetime_and_keeps_lines`,
`the_scanner_tells_each_kind`,
`the_scanner_refuses_an_unsafe_it_does_not_know`,
`the_scanner_finds_test_code` and
`test_files_and_modules_are_found_by_their_paths`, and
`a_root_lint_is_read_from_its_inner_attributes`,
`every_unsafe_is_in_the_inventory` and
`nova_lexer_takes_logos_with_forbid_unsafe`) and `docs/security/unsafe.md`
(the code block: the tables outside tests and in tests, the native sources,
the crates' lints, its first form's "as of 2026-12-14", ruling (ac));
modify the 20 roots, each gaining `#![forbid(unsafe_code)]` after its `//!`
docs with a comment naming `unsafe.md` (`src/lib.rs` of `nova-ast`,
`nova-bundler`, `nova-codegen-llvm`, `nova-codegen-wasm`,
`nova-diagnostics`, `nova-doc`, `nova-driver`, `nova-fmt`, `nova-hir`,
`nova-index`, `nova-lexer`, `nova-lsp`, `nova-mir`, `nova-parser`,
`nova-pm`, `nova-resolver`, `nova-test` and `nova-typeck`,
`nova-bench-http`'s `src/main.rs` and `nova-std`'s `std/lib.rs`),
`crates/nova-cli/src/main.rs` and
`crates/nova-codegen-cranelift/src/lib.rs` (`#![deny(unsafe_code)]`),
`crates/nova-cli/src/cmd/run.rs` (`#[allow(unsafe_code)]` on
`unsafe impl Send for Compiled`), the cranelift function holding the JIT
entry's `transmute` (its `#[allow(unsafe_code)]`), and
`crates/nova-lexer/Cargo.toml` (`logos = { workspace = true, features =
["forbid_unsafe"] }`, its comment; the lock unchanged). The tests block is
`security.rs` alone; the code block the rest, 25 files (decision 68).

- [ ] **Step 1: The tests.** `patch_block t2-tests` (the block below), then
  `git status --short`. Expected: nothing from `patch_block`; `??
  crates/nova-cli/tests/security.rs` alone.

<!-- patch t2-tests -->
````diff
diff --git a/crates/nova-cli/tests/security.rs b/crates/nova-cli/tests/security.rs
new file mode 100644
index 00000000..5730d64d
--- /dev/null
+++ b/crates/nova-cli/tests/security.rs
@@ -0,0 +1,1051 @@
+//! The `unsafe` inventory (spec
+//! `docs/superpowers/specs/2026-12-13-phase-6-6-hardening-design.md` §3.2,
+//! §3.3): every `unsafe` in the repository's Rust, found by a scanner blind
+//! to comments and literals, file by file and kind by kind, against
+//! `docs/security/unsafe.md`'s tables; every native source against its
+//! list; each crate root's `unsafe_code` lint against its table of
+//! crates; and `nova-lexer`'s `logos` feature. The files are read when the
+//! test runs, never by `include_str!`, so packaging sees nothing new;
+//! nothing here uses the network.
+
+use std::collections::{BTreeMap, BTreeSet};
+use std::path::{Path, PathBuf};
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
+/// What the outside-tests table counts, in its columns' order: the six
+/// forms an `unsafe` keyword takes, then four marks beside them.
+const KINDS: [&str; 10] = [
+    "block",
+    "fn",
+    "impl",
+    "fn type",
+    "trait",
+    "extern unsafe",
+    "#[no_mangle]",
+    "extern {}",
+    "transmute",
+    "allow(unsafe_code)",
+];
+
+/// How many of [`KINDS`], from the first, are forms of the keyword: the
+/// tests' table counts them as one, `unsafe`.
+const FORMS: usize = 6;
+
+/// One mark the scanner found: its kind, one of [`KINDS`]; its line; and
+/// whether it is in test code inside its file.
+#[derive(Clone, Debug, PartialEq, Eq)]
+struct Mark {
+    kind: &'static str,
+    line: usize,
+    test: bool,
+}
+
+/// One file's marks, and the modules a `#[cfg(test)] mod x;` in it names.
+struct Scan {
+    marks: Vec<Mark>,
+    test_mods: Vec<String>,
+    /// Whether the file is `#![cfg(test)]`.
+    test_file: bool,
+}
+
+fn is_ident(c: char) -> bool {
+    c.is_alphanumeric() || c == '_'
+}
+
+/// `src` with every comment (line, block, nested, doc), string (plain,
+/// byte, raw with any number of `#`) and character or byte literal made
+/// spaces, newlines kept: an `unsafe` in prose or in a literal is not
+/// counted, and every index keeps its line.
+fn blank(src: &str) -> Vec<char> {
+    let s: Vec<char> = src.chars().collect();
+    let mut out = s.clone();
+    let at = |i: usize, pat: &str| {
+        pat.chars()
+            .enumerate()
+            .all(|(k, c)| s.get(i + k) == Some(&c))
+    };
+    let mut i = 0;
+    while i < s.len() {
+        let start = i;
+        if at(i, "//") {
+            while i < s.len() && s[i] != '\n' {
+                i += 1;
+            }
+        } else if at(i, "/*") {
+            let mut depth = 0;
+            while i < s.len() {
+                if at(i, "/*") {
+                    depth += 1;
+                    i += 2;
+                } else if at(i, "*/") {
+                    depth -= 1;
+                    i += 2;
+                    if depth == 0 {
+                        break;
+                    }
+                } else {
+                    i += 1;
+                }
+            }
+        } else if let Some(end) = raw_string(&s, i)
+            .or_else(|| string(&s, i))
+            .or_else(|| char_literal(&s, i))
+        {
+            i = end;
+        } else {
+            i += 1;
+            continue;
+        }
+        for c in &mut out[start..i.min(s.len())] {
+            if *c != '\n' {
+                *c = ' ';
+            }
+        }
+    }
+    out
+}
+
+/// Where a raw string that starts at `i` ends: `r"…"`, `br#"…"#`, `cr"…"`,
+/// any number of `#`.
+fn raw_string(s: &[char], i: usize) -> Option<usize> {
+    if i > 0 && is_ident(s[i - 1]) {
+        return None;
+    }
+    let mut j = i;
+    if matches!(s[j], 'b' | 'c') {
+        j += 1;
+    }
+    if s.get(j) != Some(&'r') {
+        return None;
+    }
+    j += 1;
+    let hashes = s[j..].iter().take_while(|&&c| c == '#').count();
+    j += hashes;
+    if s.get(j) != Some(&'"') {
+        return None;
+    }
+    j += 1;
+    while j < s.len() {
+        let closes = s
+            .get(j + 1..j + 1 + hashes)
+            .is_some_and(|h| h.iter().all(|&c| c == '#'));
+        if s[j] == '"' && closes {
+            return Some(j + 1 + hashes);
+        }
+        j += 1;
+    }
+    Some(s.len())
+}
+
+/// Where a string or byte string that starts at `i` ends, its escapes
+/// skipped.
+fn string(s: &[char], i: usize) -> Option<usize> {
+    let mut j = i;
+    if matches!(s[i], 'b' | 'c') && s.get(i + 1) == Some(&'"') && (i == 0 || !is_ident(s[i - 1])) {
+        j += 1;
+    }
+    if s[j] != '"' {
+        return None;
+    }
+    j += 1;
+    while j < s.len() && s[j] != '"' {
+        j += if s[j] == '\\' { 2 } else { 1 };
+    }
+    Some(j + 1)
+}
+
+/// Where a character or byte literal that starts at `i` ends, told from a
+/// lifetime or a label by its closing quote; `None` for those.
+fn char_literal(s: &[char], i: usize) -> Option<usize> {
+    if s[i] != '\'' {
+        return None;
+    }
+    let end = match s.get(i + 1)? {
+        '\\' => match s.get(i + 2)? {
+            'u' => i + 3 + s.get(i + 3..)?.iter().take(10).position(|&c| c == '}')? + 1,
+            'x' => i + 5,
+            _ => i + 3,
+        },
+        '\'' | '\n' => return None,
+        _ => i + 2,
+    };
+    (s.get(end) == Some(&'\'')).then_some(end + 1)
+}
+
+fn skip_ws(b: &[char], mut i: usize) -> usize {
+    while b.get(i).is_some_and(|c| c.is_whitespace()) {
+        i += 1;
+    }
+    i
+}
+
+/// The index after the tokens `toks`, matched from `i` with whitespace
+/// allowed before each, a word whole; or `None`.
+fn tokens(b: &[char], mut i: usize, toks: &[&str]) -> Option<usize> {
+    for tok in toks {
+        i = skip_ws(b, i);
+        let t: Vec<char> = tok.chars().collect();
+        if b.get(i..i + t.len())? != t.as_slice() {
+            return None;
+        }
+        i += t.len();
+        if t.last().is_some_and(|&c| is_ident(c)) && b.get(i).is_some_and(|&c| is_ident(c)) {
+            return None;
+        }
+    }
+    Some(i)
+}
+
+/// The index of the bracket that closes the one at `open`.
+fn closing(b: &[char], open: usize) -> usize {
+    let (up, down) = match b[open] {
+        '(' => ('(', ')'),
+        '[' => ('[', ']'),
+        _ => ('{', '}'),
+    };
+    let mut depth = 0;
+    for (k, &c) in b.iter().enumerate().skip(open) {
+        if c == up {
+            depth += 1;
+        } else if c == down {
+            depth -= 1;
+            if depth == 0 {
+                return k;
+            }
+        }
+    }
+    b.len()
+}
+
+/// The test code in blanked text: the spans of the items after each
+/// `#[cfg(test)]` or `#[test]`, to the `}` that closes the item's first `{`
+/// (or to its `;`); the modules a `#[cfg(test)] mod x;` names; and whether
+/// the file is `#![cfg(test)]`.
+fn test_code(b: &[char]) -> (Vec<(usize, usize)>, Vec<String>, bool) {
+    let (mut spans, mut mods, mut whole) = (Vec::new(), Vec::new(), false);
+    for i in (0..b.len()).filter(|&i| b[i] == '#') {
+        if tokens(b, i, &["#", "!", "[", "cfg", "(", "test", ")", "]"]).is_some() {
+            whole = true;
+            continue;
+        }
+        let Some(mut j) = tokens(b, i, &["#", "[", "cfg", "(", "test", ")", "]"])
+            .or_else(|| tokens(b, i, &["#", "[", "test", "]"]))
+        else {
+            continue;
+        };
+        while let Some(k) = tokens(b, j, &["#", "["]) {
+            j = closing(b, k - 1) + 1;
+        }
+        let mut k = tokens(b, j, &["pub"]).unwrap_or(j);
+        if let Some(open) = tokens(b, k, &["("]) {
+            k = closing(b, open - 1) + 1;
+        }
+        if let Some(m) = tokens(b, k, &["mod"]) {
+            let start = skip_ws(b, m);
+            let end = start + b[start..].iter().take_while(|&&c| is_ident(c)).count();
+            if tokens(b, end, &[";"]).is_some() {
+                mods.push(b[start..end].iter().collect());
+                continue;
+            }
+        }
+        let mut depth = 0;
+        let mut k = j;
+        while k < b.len() {
+            match b[k] {
+                '(' | '[' => depth += 1,
+                ')' | ']' => depth -= 1,
+                '{' if depth == 0 => {
+                    k = closing(b, k);
+                    break;
+                }
+                ';' if depth == 0 => break,
+                _ => {}
+            }
+            k += 1;
+        }
+        spans.push((i, k + 1));
+    }
+    (spans, mods, whole)
+}
+
+/// The form of an `unsafe` whose keyword ends at `after`, by what follows
+/// it: `{`; `fn` and a name, or `extern "abi" fn` and a name; `fn(` or
+/// `extern "abi" fn(`; `impl`; `trait`; `extern "abi" {`. In blanked text
+/// the ABI's string is spaces.
+fn unsafe_form(b: &[char], after: usize) -> Option<&'static str> {
+    if tokens(b, after, &["{"]).is_some() {
+        return Some("block");
+    }
+    let function = |j: usize| {
+        tokens(b, j, &["fn"]).map(|k| {
+            if tokens(b, k, &["("]).is_some() {
+                "fn type"
+            } else {
+                "fn"
+            }
+        })
+    };
+    if let Some(form) = function(after) {
+        return Some(form);
+    }
+    if tokens(b, after, &["impl"]).is_some() {
+        return Some("impl");
+    }
+    if tokens(b, after, &["trait"]).is_some() {
+        return Some("trait");
+    }
+    let abi = tokens(b, after, &["extern"])?;
+    function(abi).or_else(|| tokens(b, abi, &["{"]).map(|_| "extern unsafe"))
+}
+
+/// The level (`allow`, `warn`, `deny` or `forbid`) an attribute at `i`
+/// sets for `unsafe_code`, if it names that lint, and whether the
+/// attribute is inner (`#![...]`).
+fn unsafe_code_level(b: &[char], i: usize) -> Option<(&'static str, bool)> {
+    let (j, inner) = match tokens(b, i, &["#", "!", "["]) {
+        Some(j) => (j, true),
+        None => (tokens(b, i, &["#", "["])?, false),
+    };
+    for level in ["allow", "warn", "deny", "forbid"] {
+        if let Some(open) = tokens(b, j, &[level, "("]) {
+            let close = closing(b, open - 1);
+            let lints: String = b[open..close].iter().collect();
+            return lints
+                .split(',')
+                .any(|lint| lint.trim() == "unsafe_code")
+                .then_some((level, inner));
+        }
+    }
+    None
+}
+
+/// Whether the word that ends just before `i`, whitespace aside, is
+/// `unsafe`.
+fn after_unsafe(b: &[char], i: usize) -> bool {
+    let mut k = i;
+    while k > 0 && b[k - 1].is_whitespace() {
+        k -= 1;
+    }
+    let start = k - b[..k].iter().rev().take_while(|&&c| is_ident(c)).count();
+    b[start..k].iter().collect::<String>() == "unsafe"
+}
+
+/// Scan one file's text. `Err` names an `unsafe` the scanner does not know.
+fn scan(path: &str, src: &str) -> Result<Scan, String> {
+    let b = blank(src);
+    let (spans, test_mods, test_file) = test_code(&b);
+    let newlines: Vec<usize> = (0..b.len()).filter(|&i| b[i] == '\n').collect();
+    let line = |i: usize| newlines.partition_point(|&n| n < i) + 1;
+    let mut marks = Vec::new();
+    let mut mark = |kind: &'static str, i: usize| {
+        marks.push(Mark {
+            kind,
+            line: line(i),
+            test: spans.iter().any(|&(start, end)| start <= i && i < end),
+        })
+    };
+    let mut i = 0;
+    while i < b.len() {
+        if b[i] == '#' {
+            if tokens(&b, i, &["#", "[", "no_mangle", "]"]).is_some() {
+                mark("#[no_mangle]", i);
+            }
+            if let Some(("allow", _)) = unsafe_code_level(&b, i) {
+                mark("allow(unsafe_code)", i);
+            }
+        }
+        if !is_ident(b[i]) {
+            i += 1;
+            continue;
+        }
+        let end = i + b[i..].iter().take_while(|&&c| is_ident(c)).count();
+        let word: String = b[i..end].iter().collect();
+        match word.as_str() {
+            "unsafe" => match unsafe_form(&b, end) {
+                Some(form) => mark(form, i),
+                None => {
+                    let rest: String = b[i..b.len().min(i + 40)].iter().collect();
+                    return Err(format!(
+                        "{path}:{}: an `unsafe` the scanner does not know: `{}`",
+                        line(i),
+                        rest.split_whitespace().collect::<Vec<_>>().join(" ")
+                    ));
+                }
+            },
+            "extern" if !after_unsafe(&b, i) && tokens(&b, end, &["{"]).is_some() => {
+                mark("extern {}", i)
+            }
+            "transmute" => mark("transmute", i),
+            _ => {}
+        }
+        i = end;
+    }
+    Ok(Scan {
+        marks,
+        test_mods,
+        test_file,
+    })
+}
+
+/// Whether a file, given from the repository's root with `/` between its
+/// parts, is test code as a whole: under a crate's `tests/`, `benches/` or
+/// `examples/` (`crates/<crate>/tests/...`, or `std/tests/...`).
+fn under_tests(rel: &str) -> bool {
+    let parts: Vec<&str> = rel.split('/').collect();
+    let at = if parts[0] == "crates" { 2 } else { 1 };
+    parts.len() > at + 1 && matches!(parts[at], "tests" | "benches" | "examples")
+}
+
+/// The two files a `mod name;` in the file `rel` may name.
+fn module_files(rel: &str, name: &str) -> [String; 2] {
+    let (dir, file) = rel.rsplit_once('/').unwrap_or(("", rel));
+    let stem = file.trim_end_matches(".rs");
+    let base = if matches!(stem, "lib" | "main" | "mod") {
+        dir.to_string()
+    } else {
+        format!("{dir}/{stem}")
+    };
+    [format!("{base}/{name}.rs"), format!("{base}/{name}/mod.rs")]
+}
+
+/// Every file under `dir` (from the repository's root), `/`-separated and
+/// sorted, skipping any directory named `target` or `node_modules`.
+fn files(root: &Path, dir: &str, out: &mut Vec<String>) {
+    let mut entries: Vec<_> = std::fs::read_dir(root.join(dir))
+        .unwrap_or_else(|e| panic!("{dir}: {e}"))
+        .map(|e| e.unwrap_or_else(|e| panic!("{dir}: {e}")))
+        .collect();
+    entries.sort_by_key(|e| e.file_name());
+    for entry in entries {
+        let name = entry.file_name().to_string_lossy().into_owned();
+        let rel = format!("{dir}/{name}");
+        let kind = entry.file_type().unwrap_or_else(|e| panic!("{rel}: {e}"));
+        if kind.is_dir() {
+            if name != "target" && name != "node_modules" {
+                files(root, &rel, out);
+            }
+        } else {
+            out.push(rel);
+        }
+    }
+}
+
+/// Each file's marks, by kind, each with its lines.
+type Counts = BTreeMap<String, BTreeMap<&'static str, Vec<usize>>>;
+
+/// Every `.rs` file under `crates/` and `std/`, scanned: the marks outside
+/// tests, and the marks in tests; or the `unsafe`s the scanner does not
+/// know.
+fn scan_repository(root: &Path) -> Result<(Counts, Counts), Vec<String>> {
+    let mut all = Vec::new();
+    files(root, "crates", &mut all);
+    files(root, "std", &mut all);
+    let mut scans = BTreeMap::new();
+    let mut unknown = Vec::new();
+    for rel in all.iter().filter(|f| f.ends_with(".rs")) {
+        match scan(rel, &read(&root.join(rel))) {
+            Ok(found) => {
+                scans.insert(rel.clone(), found);
+            }
+            Err(e) => unknown.push(e),
+        }
+    }
+    if !unknown.is_empty() {
+        return Err(unknown);
+    }
+    let named: BTreeSet<String> = scans
+        .iter()
+        .flat_map(|(rel, found)| {
+            found
+                .test_mods
+                .iter()
+                .flat_map(move |name| module_files(rel, name))
+        })
+        .collect();
+    let (mut outside, mut tests) = (Counts::new(), Counts::new());
+    for (rel, found) in &scans {
+        let whole = under_tests(rel) || named.contains(rel) || found.test_file;
+        for mark in &found.marks {
+            let side = if whole || mark.test {
+                &mut tests
+            } else {
+                &mut outside
+            };
+            side.entry(rel.clone())
+                .or_default()
+                .entry(mark.kind)
+                .or_default()
+                .push(mark.line);
+        }
+    }
+    Ok((outside, tests))
+}
+
+/// The text of `page` between `marker` and the next `<!-- end -->`.
+fn section<'a>(page: &'a str, marker: &str) -> &'a str {
+    let start = page
+        .find(marker)
+        .unwrap_or_else(|| panic!("docs/security/unsafe.md has no `{marker}`"))
+        + marker.len();
+    let len = page[start..]
+        .find("<!-- end -->")
+        .unwrap_or_else(|| panic!("docs/security/unsafe.md: no `<!-- end -->` after `{marker}`"));
+    &page[start..start + len]
+}
+
+/// A Markdown table row's cells, trimmed, backticks removed.
+fn cells(line: &str) -> Vec<String> {
+    let line = line.trim();
+    let line = line.strip_prefix('|').unwrap_or(line);
+    let line = line.strip_suffix('|').unwrap_or(line);
+    line.split('|')
+        .map(|cell| cell.trim().replace('`', ""))
+        .collect()
+}
+
+/// The rows of the table after `marker`, its header held to `columns`.
+fn table(page: &str, marker: &str, columns: &[&str]) -> Vec<Vec<String>> {
+    let mut rows = section(page, marker)
+        .lines()
+        .filter(|line| line.trim_start().starts_with('|'))
+        .map(cells);
+    let header = rows
+        .next()
+        .unwrap_or_else(|| panic!("docs/security/unsafe.md: no table after `{marker}`"));
+    assert_eq!(
+        header, columns,
+        "docs/security/unsafe.md: the columns of the table after `{marker}`"
+    );
+    rows.filter(|row| {
+        !row.iter()
+            .all(|cell| !cell.is_empty() && cell.chars().all(|c| matches!(c, '-' | ':')))
+    })
+    .inspect(|row| {
+        assert!(
+            row.len() >= columns.len(),
+            "docs/security/unsafe.md: a row with too few cells after `{marker}`: {row:?}"
+        )
+    })
+    .collect()
+}
+
+/// A table's rows as each file's counts, by the columns named.
+fn table_counts(
+    rows: &[Vec<String>],
+    columns: &[&'static str],
+    what: &str,
+) -> BTreeMap<String, BTreeMap<&'static str, usize>> {
+    let mut out = BTreeMap::new();
+    for row in rows {
+        let counts = columns
+            .iter()
+            .enumerate()
+            .map(|(k, &kind)| {
+                let cell = &row[k + 1];
+                let n = cell.parse().unwrap_or_else(|_| {
+                    panic!(
+                        "docs/security/unsafe.md, {what}: {}: `{cell}` is no count",
+                        row[0]
+                    )
+                });
+                (kind, n)
+            })
+            .collect();
+        let again = out.insert(row[0].clone(), counts);
+        assert!(
+            again.is_none(),
+            "docs/security/unsafe.md, {what}: {} has two rows",
+            row[0]
+        );
+    }
+    out
+}
+
+/// Compare a table with the code, file by file and kind by kind, both
+/// ways, adding a line to `problems` for each difference.
+fn compare(
+    what: &str,
+    table: &BTreeMap<String, BTreeMap<&'static str, usize>>,
+    code: &BTreeMap<String, BTreeMap<&'static str, Vec<usize>>>,
+    problems: &mut Vec<String>,
+) {
+    let files: BTreeSet<&String> = table.keys().chain(code.keys()).collect();
+    for file in files {
+        let none = BTreeMap::new();
+        let lines = code.get(file).unwrap_or(&none);
+        let Some(said) = table.get(file) else {
+            let found: Vec<String> = lines
+                .iter()
+                .map(|(kind, at)| format!("{kind} {} (lines {})", at.len(), list(at)))
+                .collect();
+            problems.push(format!(
+                "{file}: no row {what}, the code has {}",
+                found.join(", ")
+            ));
+            continue;
+        };
+        if lines.is_empty() {
+            problems.push(format!("{file}: a row {what}, and the code has none there"));
+            continue;
+        }
+        for (&kind, &n) in said {
+            let at = lines.get(kind).map_or(&[][..], Vec::as_slice);
+            if at.len() != n {
+                problems.push(format!(
+                    "{file}: {kind}, the table says {n}, the code has {} (lines {})",
+                    at.len(),
+                    list(at)
+                ));
+            }
+        }
+    }
+}
+
+fn list(lines: &[usize]) -> String {
+    if lines.is_empty() {
+        return "none".to_string();
+    }
+    lines
+        .iter()
+        .map(usize::to_string)
+        .collect::<Vec<_>>()
+        .join(", ")
+}
+
+/// The native sources under `crates/` and `std/`.
+fn native_sources(root: &Path) -> BTreeSet<String> {
+    let mut all = Vec::new();
+    files(root, "crates", &mut all);
+    files(root, "std", &mut all);
+    all.into_iter()
+        .filter(|f| {
+            [".c", ".h", ".cc", ".cpp", ".S", ".s", ".asm"]
+                .iter()
+                .any(|ext| f.ends_with(ext))
+        })
+        .collect()
+}
+
+/// Each workspace member's library and binary roots, with its name:
+/// `[lib]`'s `path` or `src/lib.rs`, each `[[bin]]`'s `path` or
+/// `src/main.rs`, and `src/bin/*.rs`.
+fn crate_roots(root: &Path) -> BTreeSet<(String, String)> {
+    let workspace: toml_edit::DocumentMut = read(&root.join("Cargo.toml"))
+        .parse()
+        .expect("the root Cargo.toml parses");
+    let members = workspace["workspace"]["members"]
+        .as_array()
+        .expect("[workspace] members");
+    let mut dirs = Vec::new();
+    for member in members {
+        let member = member.as_str().expect("a member is a path");
+        if let Some(parent) = member.strip_suffix("/*") {
+            let mut all = Vec::new();
+            files(root, parent, &mut all);
+            dirs.extend(
+                all.iter()
+                    .filter_map(|f| f.strip_suffix("/Cargo.toml"))
+                    .filter(|d| d.matches('/').count() == 1)
+                    .map(str::to_string),
+            );
+        } else {
+            dirs.push(member.to_string());
+        }
+    }
+    let mut roots = BTreeSet::new();
+    for dir in dirs {
+        let manifest: toml_edit::DocumentMut = read(&root.join(&dir).join("Cargo.toml"))
+            .parse()
+            .unwrap_or_else(|e| panic!("{dir}/Cargo.toml: {e}"));
+        let name = manifest["package"]["name"]
+            .as_str()
+            .expect("a package name")
+            .to_string();
+        let mut add = |path: &str| roots.insert((name.clone(), format!("{dir}/{path}")));
+        let exists = |path: &str| root.join(&dir).join(path).is_file();
+        match manifest.get("lib").and_then(|lib| lib.get("path")) {
+            Some(path) => {
+                add(path.as_str().expect("[lib] path"));
+            }
+            None if exists("src/lib.rs") => {
+                add("src/lib.rs");
+            }
+            None => {}
+        }
+        match manifest.get("bin").and_then(|bin| bin.as_array_of_tables()) {
+            Some(bins) => {
+                for bin in bins {
+                    add(bin
+                        .get("path")
+                        .and_then(|p| p.as_str())
+                        .unwrap_or("src/main.rs"));
+                }
+            }
+            None if exists("src/main.rs") => {
+                add("src/main.rs");
+            }
+            None => {}
+        }
+        if let Ok(entries) = std::fs::read_dir(root.join(&dir).join("src/bin")) {
+            for entry in entries {
+                let file = entry.expect("src/bin").file_name();
+                let file = file.to_string_lossy();
+                if file.ends_with(".rs") {
+                    add(&format!("src/bin/{file}"));
+                }
+            }
+        }
+    }
+    roots
+}
+
+/// The level each inner attribute of `src` that names `unsafe_code` sets,
+/// in order, joined by `, `; or `none`.
+fn root_lint(src: &str) -> String {
+    let b = blank(src);
+    let levels: Vec<&str> = (0..b.len())
+        .filter(|&i| b[i] == '#')
+        .filter_map(|i| unsafe_code_level(&b, i))
+        .filter(|&(_, inner)| inner)
+        .map(|(level, _)| level)
+        .collect();
+    if levels.is_empty() {
+        "none".to_string()
+    } else {
+        levels.join(", ")
+    }
+}
+
+#[test]
+fn every_unsafe_is_in_the_inventory() {
+    let root = root();
+    let page = read(&root.join("docs/security/unsafe.md"));
+    let mut problems = Vec::new();
+
+    let (outside, tests) = match scan_repository(&root) {
+        Ok(counts) => counts,
+        Err(unknown) => panic!(
+            "forms of `unsafe` the scanner does not know; teach it (and \
+             docs/security/unsafe.md) each:\n{}",
+            unknown.join("\n")
+        ),
+    };
+
+    let mut columns = vec!["file"];
+    columns.extend(KINDS);
+    columns.push("for");
+    let rows = table(&page, "<!-- inventory: unsafe outside tests -->", &columns);
+    let said = table_counts(&rows, &KINDS, "outside tests");
+    compare("outside tests", &said, &outside, &mut problems);
+
+    let test_kinds = ["unsafe", "extern {}", "transmute"];
+    let mut columns = vec!["file"];
+    columns.extend(test_kinds);
+    let rows = table(&page, "<!-- inventory: unsafe in tests -->", &columns);
+    let said = table_counts(&rows, &test_kinds, "in tests");
+    let tests: Counts = tests
+        .into_iter()
+        .map(|(file, by_kind)| {
+            let mut merged: BTreeMap<&'static str, Vec<usize>> = BTreeMap::new();
+            for (kind, lines) in by_kind {
+                let column = if KINDS[..FORMS].contains(&kind) {
+                    "unsafe"
+                } else {
+                    kind
+                };
+                if test_kinds.contains(&column) {
+                    merged.entry(column).or_default().extend(lines);
+                }
+            }
+            for lines in merged.values_mut() {
+                lines.sort_unstable();
+            }
+            (file, merged)
+        })
+        .filter(|(_, merged)| !merged.is_empty())
+        .collect();
+    compare("in tests", &said, &tests, &mut problems);
+
+    let listed: BTreeSet<String> = section(&page, "<!-- inventory: native sources -->")
+        .lines()
+        .filter_map(|line| line.trim().strip_prefix("- "))
+        .map(|item| match item.split('`').nth(1) {
+            Some(path) => path.to_string(),
+            None => item.trim().to_string(),
+        })
+        .collect();
+    let found = native_sources(&root);
+    for file in found.difference(&listed) {
+        problems.push(format!("{file}: a native source not in the list"));
+    }
+    for file in listed.difference(&found) {
+        problems.push(format!(
+            "{file}: in the native sources' list, and not there"
+        ));
+    }
+
+    let rows = table(
+        &page,
+        "<!-- inventory: crate lints -->",
+        &["crate", "root", "lint", "why"],
+    );
+    let mut said = BTreeMap::new();
+    for row in &rows {
+        let again = said.insert((row[0].clone(), row[1].clone()), row[2].clone());
+        assert!(
+            again.is_none(),
+            "docs/security/unsafe.md, crate lints: {} {} has two rows",
+            row[0],
+            row[1]
+        );
+    }
+    let roots = crate_roots(&root);
+    for (name, file) in &roots {
+        let lint = root_lint(&read(&root.join(file)));
+        match said.get(&(name.clone(), file.clone())) {
+            None => problems.push(format!(
+                "{name} ({file}): a root with no row in the crates' table, its lint {lint}"
+            )),
+            Some(want) if *want != lint => problems.push(format!(
+                "{name} ({file}): the table says {want}, the root has {lint}"
+            )),
+            Some(_) => {}
+        }
+    }
+    for (name, file) in said.keys() {
+        if !roots.contains(&(name.clone(), file.clone())) {
+            problems.push(format!(
+                "{name} ({file}): a row in the crates' table, and no such root"
+            ));
+        }
+    }
+
+    assert!(
+        problems.is_empty(),
+        "the `unsafe` inventory differs from the code:\n{}\nupdate \
+         docs/security/unsafe.md, with what the new `unsafe` is for",
+        problems.join("\n")
+    );
+}
+
+/// `nova-lexer` takes `logos` with its `forbid_unsafe` feature. Its derive
+/// writes no `unsafe` for this grammar, so the crate's `forbid` builds
+/// without it; the feature keeps `logos`'s own unchecked reads, which its
+/// generic code would compile into the crate, out of it.
+#[test]
+fn nova_lexer_takes_logos_with_forbid_unsafe() {
+    let file = "crates/nova-lexer/Cargo.toml";
+    let manifest: toml_edit::DocumentMut = read(&root().join(file))
+        .parse()
+        .unwrap_or_else(|e| panic!("{file}: {e}"));
+    let features: Vec<&str> = manifest["dependencies"]["logos"]
+        .get("features")
+        .and_then(|f| f.as_array())
+        .map(|f| f.iter().filter_map(|v| v.as_str()).collect())
+        .unwrap_or_default();
+    assert!(
+        features.contains(&"forbid_unsafe"),
+        "{file}: the `logos` dependency must turn on `logos`'s `forbid_unsafe` \
+         feature (it has {features:?}): it keeps `logos`'s unchecked reads \
+         (`Source::slice_unchecked`, the token's `ManuallyDrop` take) out of the \
+         code `nova-lexer` compiles from its grammar, so that the crate's \
+         `#![forbid(unsafe_code)]` covers all of it; see docs/security/unsafe.md"
+    );
+}
+
+/// The kinds, lines and test flags `scan` finds in `src`.
+fn marks(src: &str) -> Vec<(&'static str, usize, bool)> {
+    let found = scan("snippet.rs", src).unwrap_or_else(|e| panic!("{e}"));
+    found
+        .marks
+        .iter()
+        .map(|m| (m.kind, m.line, m.test))
+        .collect()
+}
+
+#[test]
+fn the_scanner_counts_no_unsafe_in_a_comment_or_a_literal() {
+    let src = r###"// unsafe { a() }
+/// unsafe fn b() {}
+//! unsafe impl
+/* one /* nested */ unsafe { c() } */
+let s = "unsafe { d() } \" unsafe { e() }";
+let t = b"unsafe { f() }";
+let u = r#"a "quoted" unsafe { g() } "#;
+let v = r##"# unsafe "# unsafe { h() }"##;
+let w = br#"unsafe"#;
+"###;
+    assert_eq!(marks(src), []);
+}
+
+#[test]
+fn the_scanner_tells_a_char_from_a_lifetime_and_keeps_lines() {
+    let src = concat!(
+        "let a = '{'; unsafe { a() }\n",
+        "let q = '\"'; unsafe { b() }\n",
+        "fn f<'a>(x: &'a u8) { unsafe { c() } }\n",
+        "fn g() -> char { 'x' }\n",
+        "let e = ['\\'', '\\\\', '\\x7f', '\\",
+        "u{7f}']; unsafe { d() }\n",
+        "let url = \"http://x\"; unsafe { e() }\n",
+        "// a \"quote\n",
+        "unsafe { f() }\n",
+        "let s = \"two\n",
+        "lines\"; unsafe { g() }\n",
+    );
+    assert_eq!(
+        marks(src),
+        [
+            ("block", 1, false),
+            ("block", 2, false),
+            ("block", 3, false),
+            ("block", 5, false),
+            ("block", 6, false),
+            ("block", 8, false),
+            ("block", 10, false),
+        ]
+    );
+}
+
+#[test]
+fn the_scanner_tells_each_kind() {
+    let src = r#"unsafe { a() }
+unsafe fn b() {}
+pub unsafe extern "C" fn c() {}
+type D = unsafe fn(u8);
+type E = unsafe extern "C" fn();
+unsafe impl Send for F {}
+unsafe trait G {}
+unsafe extern "C" { fn h(); }
+#[no_mangle]
+extern "C" { fn i(); }
+extern { fn j(); }
+let k: u32 = std::mem::transmute(l);
+#[allow(unsafe_code)]
+#![allow(dead_code, unsafe_code)]
+#![deny(unsafe_code)]
+fn is_unsafe(unsafe_code: u8) {}
+"#;
+    assert_eq!(
+        marks(src),
+        [
+            ("block", 1, false),
+            ("fn", 2, false),
+            ("fn", 3, false),
+            ("fn type", 4, false),
+            ("fn type", 5, false),
+            ("impl", 6, false),
+            ("trait", 7, false),
+            ("extern unsafe", 8, false),
+            ("#[no_mangle]", 9, false),
+            ("extern {}", 10, false),
+            ("extern {}", 11, false),
+            ("transmute", 12, false),
+            ("allow(unsafe_code)", 13, false),
+            ("allow(unsafe_code)", 14, false),
+        ]
+    );
+}
+
+#[test]
+fn the_scanner_refuses_an_unsafe_it_does_not_know() {
+    let err = scan("snippet.rs", "macro_rules! m {\n    () => { unsafe };\n}\n")
+        .err()
+        .expect("an `unsafe` followed by `}` is refused");
+    assert!(err.starts_with("snippet.rs:2: "), "{err}");
+}
+
+#[test]
+fn the_scanner_finds_test_code() {
+    let src = r#"unsafe fn a() {}
+#[cfg(test)]
+mod tests {
+    unsafe fn b() {}
+    #[test]
+    fn t() { unsafe { c() } }
+}
+#[test]
+fn u() { let c = '}'; unsafe { d() } }
+unsafe fn e() {}
+#[cfg(test)]
+mod more;
+#[cfg(test)]
+#[allow(dead_code)]
+fn helper(x: [u8; 2]) { unsafe { f() } }
+unsafe fn g() {}
+"#;
+    assert_eq!(
+        marks(src),
+        [
+            ("fn", 1, false),
+            ("fn", 4, true),
+            ("block", 6, true),
+            ("block", 9, true),
+            ("fn", 10, false),
+            ("block", 15, true),
+            ("fn", 16, false),
+        ]
+    );
+    let found = scan("snippet.rs", src).unwrap();
+    assert_eq!(found.test_mods, ["more"]);
+    assert!(!found.test_file);
+    assert!(
+        scan("x.rs", "#![cfg(test)]\nunsafe fn a() {}\n")
+            .unwrap()
+            .test_file
+    );
+}
+
+#[test]
+fn test_files_and_modules_are_found_by_their_paths() {
+    assert!(under_tests("crates/nova-cli/tests/run_tests.rs"));
+    assert!(under_tests("crates/nova-cli/tests/selfhost/fuzz.rs"));
+    assert!(under_tests("crates/nova-lexer/benches/lex.rs"));
+    assert!(!under_tests("crates/nova-runtime/src/net.rs"));
+    assert!(!under_tests("crates/nova-cli/build_support.rs"));
+    assert!(!under_tests("crates/nova-runtime/src/tests.rs"));
+    assert!(!under_tests("std/lib.rs"));
+    assert_eq!(
+        module_files("crates/nova-typeck/src/check.rs", "std_tests"),
+        [
+            "crates/nova-typeck/src/check/std_tests.rs",
+            "crates/nova-typeck/src/check/std_tests/mod.rs"
+        ]
+    );
+    assert_eq!(
+        module_files("crates/nova-mir/src/lib.rs", "tests"),
+        [
+            "crates/nova-mir/src/tests.rs",
+            "crates/nova-mir/src/tests/mod.rs"
+        ]
+    );
+}
+
+#[test]
+fn a_root_lint_is_read_from_its_inner_attributes() {
+    assert_eq!(
+        root_lint("//! Docs.\n\n// Why.\n#![forbid(unsafe_code)]\n\nmod a;\n"),
+        "forbid"
+    );
+    assert_eq!(
+        root_lint("#![deny(unsafe_code)]\n#[allow(unsafe_code)]\nfn f() {}\n"),
+        "deny"
+    );
+    assert_eq!(root_lint("// #![forbid(unsafe_code)]\nmod a;\n"), "none");
+    assert_eq!(
+        root_lint("#![forbid(missing_docs)]\n#![warn(unsafe_code)]\n"),
+        "warn"
+    );
+}
````

- [ ] **Step 2: Their failure.** Each a command of its own:

  ```sh
  dfchk "Task 2 Step 2, before the build"
  cargo build --locked --workspace
  cargo test --locked --workspace --no-run > "$P/exec66/t2-fail.txt" 2>&1; echo "exit $?"; grep -c '^warning\|^error' "$P/exec66/t2-fail.txt"
  cleantmp; dfchk "Task 2 Step 2, before security"
  S --test security > "$P/exec66/t2-red.txt" 2>&1; echo "exit $?"
  grep '^test result\|^test .* FAILED$' "$P/exec66/t2-red.txt"; grep -c '^test .* ok$' "$P/exec66/t2-red.txt"
  grep -A1 'panicked at' "$P/exec66/t2-red.txt" | sed "s/^thread .* panicked at/panicked at/; s|$PWD|<the repository>|" | grep -v '^--$' | cut -c1-160
  ```

  Expected: the build `Finished`, no warning; `exit 0` and `0`; then
  `exit 101`; `test every_unsafe_is_in_the_inventory ... FAILED`, `test
  nova_lexer_takes_logos_with_forbid_unsafe ... FAILED` and `test result:
  FAILED. 7 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out;
  finished in ...`, then `7`; and these four lines:

  ```
  panicked at crates/nova-cli/tests/security.rs:23:29:
  <the repository>/crates/nova-cli/../../docs/security/unsafe.md: No such file or directory (os error 2)
  panicked at crates/nova-cli/tests/security.rs:858:5:
  crates/nova-lexer/Cargo.toml: the `logos` dependency must turn on `logos`'s `forbid_unsafe` feature (it has []): it keeps `logos`'s unchecked reads (`Source::sl
  ```

  as the split's at `e2f655e7` (`$P/split66/runs/t2-tests/security.txt`):
  no page yet, and the feature not yet on. **The seven that pass** are the
  scanner's six units and `a_root_lint_is_read_from_its_inner_attributes`,
  `security.rs`' own on fixed snippets. Part 1's run with the scanner
  stubbed (`$P/proto66/p1/red/R1-stub-scanner.log`: 2 passed, 6 failed)
  failed four of the units
  (`the_scanner_tells_a_char_from_a_lifetime_and_keeps_lines`,
  `the_scanner_tells_each_kind`,
  `the_scanner_refuses_an_unsafe_it_does_not_know`,
  `the_scanner_finds_test_code`) and the lint unit, beside
  `every_unsafe_is_in_the_inventory`; it passed the other two,
  `the_scanner_counts_no_unsafe_in_a_comment_or_a_literal` and
  `test_files_and_modules_are_found_by_their_paths`, whose reds are M2.16
  and this plan's M2.19. The inventory test's crate-lint half, which cannot
  fail apart here (the page's read fails first), has part 1's run with the
  table written and no attribute yet as its red
  (`$P/proto66/p1/red/R4-table-written.log`); mutants M2.1 to M2.19 show
  each again at the last commit (decision 69). Any other output: stop,
  record it in the ledger, and ask the main session before going on; a test
  failing outside the task's blocks is decision 86's. The replay printed
  each line as here, `S --test security` in 0.91 s wall
  (`finished in 0.00s`; the run first compiling `nova-cli`, Conventions,
  "The build"), and read 18,849 MiB before the build and before the run.
  Then `cleantmp`.
- [ ] **Step 3: The code.** `patch_block t2-code` (the block below), then
  `git status --short` and `sha256sum Cargo.lock`. Expected: nothing; 24
  ` M` lines (the 20 roots, the two `deny` roots, `run.rs` and
  `nova-lexer`'s manifest; `nova-codegen-cranelift`'s root holds its `deny`
  and the item `allow`), `?? crates/nova-cli/tests/security.rs` and
  `?? docs/security/`, git naming the new directory, which holds no tracked
  file yet, and not its file, `unsafe.md`; `b21f30d1...`, unchanged (K10).

<!-- patch t2-code -->
````diff
diff --git a/crates/nova-ast/src/lib.rs b/crates/nova-ast/src/lib.rs
index 9a314246..93f13b77 100644
--- a/crates/nova-ast/src/lib.rs
+++ b/crates/nova-ast/src/lib.rs
@@ -11,6 +11,9 @@
 //!
 //! `dump` renders a tree as the canonical text both parsers print (ADR 0052).
 
+// No `unsafe` in this crate (docs/security/unsafe.md).
+#![forbid(unsafe_code)]
+
 pub mod dump;
 pub mod expr;
 pub mod item;
diff --git a/crates/nova-bench-http/src/main.rs b/crates/nova-bench-http/src/main.rs
index 95960fd1..a7548da5 100644
--- a/crates/nova-bench-http/src/main.rs
+++ b/crates/nova-bench-http/src/main.rs
@@ -20,6 +20,9 @@
 //! each blocked on I/O most of the time. Nova has no HTTP client of its own --
 //! `std/http` shipped the server half only -- so this must be Rust regardless.
 
+// No `unsafe` in this crate (docs/security/unsafe.md).
+#![forbid(unsafe_code)]
+
 use std::io::{Read, Write};
 use std::net::{TcpListener, TcpStream};
 use std::sync::atomic::{AtomicBool, Ordering};
diff --git a/crates/nova-bundler/src/lib.rs b/crates/nova-bundler/src/lib.rs
index 53d33de7..d1bcb5d2 100644
--- a/crates/nova-bundler/src/lib.rs
+++ b/crates/nova-bundler/src/lib.rs
@@ -1 +1,4 @@
 //! See ARCHITECTURE.md for crate purpose and pipeline context.
+
+// No `unsafe` in this crate (docs/security/unsafe.md).
+#![forbid(unsafe_code)]
diff --git a/crates/nova-cli/src/cmd/run.rs b/crates/nova-cli/src/cmd/run.rs
index 9cb0a623..1c0c8d55 100644
--- a/crates/nova-cli/src/cmd/run.rs
+++ b/crates/nova-cli/src/cmd/run.rs
@@ -143,6 +143,7 @@ pub struct Compiled {
 // executor, its file and socket tables) is per thread, made on first use
 // by the thread that runs the program: compiling calls nothing of the
 // runtime but its symbol table, and `set_args` is process-wide (ADR 0052).
+#[allow(unsafe_code)] // against the crate's `deny`: docs/security/unsafe.md
 unsafe impl Send for Compiled {}
 
 impl Compiled {
diff --git a/crates/nova-cli/src/main.rs b/crates/nova-cli/src/main.rs
index f1019d44..97cfff6b 100644
--- a/crates/nova-cli/src/main.rs
+++ b/crates/nova-cli/src/main.rs
@@ -17,6 +17,9 @@
 //! and Phase 4.5 `nova dev` (spec
 //! `docs/superpowers/specs/2026-10-18-phase-4-5-router-and-nova-dev-design.md`).
 
+// One `unsafe` item, allowed where it stands (docs/security/unsafe.md).
+#![deny(unsafe_code)]
+
 mod bundle;
 mod cmd;
 mod dev;
diff --git a/crates/nova-codegen-cranelift/src/lib.rs b/crates/nova-codegen-cranelift/src/lib.rs
index 2f2567f2..31e3146b 100644
--- a/crates/nova-codegen-cranelift/src/lib.rs
+++ b/crates/nova-codegen-cranelift/src/lib.rs
@@ -13,6 +13,9 @@
 //! inserts block parameters (phis) at join points automatically. Unit-class
 //! temps carry no runtime value and are never materialized.
 
+// One `unsafe` item, allowed where it stands (docs/security/unsafe.md).
+#![deny(unsafe_code)]
+
 use anyhow::{anyhow, Context, Result};
 use cranelift::codegen::ir::{types, AbiParam, InstBuilder, MemFlags, Signature, Value};
 use cranelift::codegen::isa::TargetIsa;
@@ -56,6 +59,7 @@ pub struct CompiledProgram {
 
 impl CompiledProgram {
     /// Execute the program's `main` function.
+    #[allow(unsafe_code)] // against the crate's `deny`: docs/security/unsafe.md
     pub fn run(&self) {
         // SAFETY: `main` was compiled from a `fn main()` with no params and
         // unit return, and `_module` keeps its memory alive.
diff --git a/crates/nova-codegen-llvm/src/lib.rs b/crates/nova-codegen-llvm/src/lib.rs
index 9f90ba8b..976f1985 100644
--- a/crates/nova-codegen-llvm/src/lib.rs
+++ b/crates/nova-codegen-llvm/src/lib.rs
@@ -19,6 +19,9 @@
 //! at every use/def. LLVM's `mem2reg` promotes these to SSA registers with
 //! phis during optimization, keeping this emitter simple and obviously correct.
 
+// No `unsafe` in this crate (docs/security/unsafe.md).
+#![forbid(unsafe_code)]
+
 use anyhow::{bail, Result};
 use nova_hir::BinOp;
 use nova_mir::{Function, MirTy, Module, OperandClass, RtFunc, Stmt, Temp, Terminator};
diff --git a/crates/nova-codegen-wasm/src/lib.rs b/crates/nova-codegen-wasm/src/lib.rs
index 7a186f08..50c6e831 100644
--- a/crates/nova-codegen-wasm/src/lib.rs
+++ b/crates/nova-codegen-wasm/src/lib.rs
@@ -12,6 +12,9 @@
 //! `docs/superpowers/specs/2026-10-15-phase-4-1-the-language-on-wasm-design.md`
 //! §4.3); and none.
 
+// No `unsafe` in this crate (docs/security/unsafe.md).
+#![forbid(unsafe_code)]
+
 mod shim;
 mod structure;
 
diff --git a/crates/nova-diagnostics/src/lib.rs b/crates/nova-diagnostics/src/lib.rs
index e9809702..bf97a516 100644
--- a/crates/nova-diagnostics/src/lib.rs
+++ b/crates/nova-diagnostics/src/lib.rs
@@ -4,6 +4,9 @@
 //! `codespan-reporting`. Every compiler crate that produces user-facing errors
 //! depends on this crate.
 
+// No `unsafe` in this crate (docs/security/unsafe.md).
+#![forbid(unsafe_code)]
+
 pub mod files;
 pub mod line_index;
 pub mod lines;
diff --git a/crates/nova-doc/src/lib.rs b/crates/nova-doc/src/lib.rs
index c332bea4..2a8e7189 100644
--- a/crates/nova-doc/src/lib.rs
+++ b/crates/nova-doc/src/lib.rs
@@ -2,6 +2,9 @@
 //! `docs/superpowers/specs/2026-10-11-phase-3-5a-the-documentation-site-design.md`;
 //! ADR 0034).
 
+// No `unsafe` in this crate (docs/security/unsafe.md).
+#![forbid(unsafe_code)]
+
 mod doctest;
 mod highlight;
 mod links;
diff --git a/crates/nova-driver/src/lib.rs b/crates/nova-driver/src/lib.rs
index c9d3fdd5..9f28ab7f 100644
--- a/crates/nova-driver/src/lib.rs
+++ b/crates/nova-driver/src/lib.rs
@@ -6,6 +6,9 @@
 //! `nova-diagnostics`. This is the crate behind `nova run`,
 //! `nova build`, and `nova check`.
 
+// No `unsafe` in this crate (docs/security/unsafe.md).
+#![forbid(unsafe_code)]
+
 mod analyze;
 mod link;
 mod program;
diff --git a/crates/nova-fmt/src/lib.rs b/crates/nova-fmt/src/lib.rs
index f0c4c437..a874a222 100644
--- a/crates/nova-fmt/src/lib.rs
+++ b/crates/nova-fmt/src/lib.rs
@@ -1,6 +1,9 @@
 //! The Nova formatter (spec
 //! `docs/superpowers/specs/2026-10-07-phase-3-1-formatter-design.md`).
 
+// No `unsafe` in this crate (docs/security/unsafe.md).
+#![forbid(unsafe_code)]
+
 mod check;
 mod comments;
 mod doc;
diff --git a/crates/nova-hir/src/lib.rs b/crates/nova-hir/src/lib.rs
index 42c76b41..29337da8 100644
--- a/crates/nova-hir/src/lib.rs
+++ b/crates/nova-hir/src/lib.rs
@@ -13,6 +13,9 @@
 //! inference (it can contain [`Ty::Var`] inference variables); a fully
 //! checked module contains no `Var` types.
 
+// No `unsafe` in this crate (docs/security/unsafe.md).
+#![forbid(unsafe_code)]
+
 use nova_diagnostics::Span;
 use nova_resolver::{Builtin, DefId};
 
diff --git a/crates/nova-index/src/lib.rs b/crates/nova-index/src/lib.rs
index 71b1c9b6..d7110917 100644
--- a/crates/nova-index/src/lib.rs
+++ b/crates/nova-index/src/lib.rs
@@ -5,6 +5,9 @@
 //! and publishing. Everything nova does on the network is in this crate.
 //! See ARCHITECTURE.md for its place in the pipeline.
 
+// No `unsafe` in this crate (docs/security/unsafe.md).
+#![forbid(unsafe_code)]
+
 mod cache;
 mod credentials;
 mod download;
diff --git a/crates/nova-lexer/Cargo.toml b/crates/nova-lexer/Cargo.toml
index 7bd49b6c..2af457d4 100644
--- a/crates/nova-lexer/Cargo.toml
+++ b/crates/nova-lexer/Cargo.toml
@@ -17,7 +17,16 @@ bench = false
 
 [dependencies]
 nova-diagnostics = { workspace = true }
-logos = { workspace = true }
+# `forbid_unsafe`: `logos`'s checked reads, so that its unchecked ones
+# (`Source::slice_unchecked`, the token's `ManuallyDrop` take), which its
+# generic code would otherwise compile into this crate, stay out of it, and
+# the crate's `#![forbid(unsafe_code)]` covers all it compiles from its
+# grammar. The derive writes no `unsafe` for this grammar either way, so
+# `forbid` would build without it (spec
+# docs/superpowers/specs/2026-12-13-phase-6-6-hardening-design.md §3.3,
+# docs/security/unsafe.md; held by nova-cli's tests/security.rs). It turns
+# on no optional dependency: the lock does not change.
+logos = { workspace = true, features = ["forbid_unsafe"] }
 thiserror = { workspace = true }
 
 [dev-dependencies]
diff --git a/crates/nova-lexer/src/lib.rs b/crates/nova-lexer/src/lib.rs
index 1f537de3..31875384 100644
--- a/crates/nova-lexer/src/lib.rs
+++ b/crates/nova-lexer/src/lib.rs
@@ -23,6 +23,9 @@
 //! assert!(errors.is_empty());
 //! ```
 
+// No `unsafe` in this crate (docs/security/unsafe.md).
+#![forbid(unsafe_code)]
+
 mod dump;
 mod error;
 mod token;
diff --git a/crates/nova-lsp/src/lib.rs b/crates/nova-lsp/src/lib.rs
index 14220aa8..fab8e3d7 100644
--- a/crates/nova-lsp/src/lib.rs
+++ b/crates/nova-lsp/src/lib.rs
@@ -6,6 +6,9 @@
 //! analyses run on the checker thread. Stdout carries only protocol
 //! messages; logs go through `tracing`, which `nova lsp` sends to stderr.
 
+// No `unsafe` in this crate (docs/security/unsafe.md).
+#![forbid(unsafe_code)]
+
 mod analysis;
 mod checker;
 mod code_action;
diff --git a/crates/nova-mir/src/lib.rs b/crates/nova-mir/src/lib.rs
index 4f20c06c..d2db3b77 100644
--- a/crates/nova-mir/src/lib.rs
+++ b/crates/nova-mir/src/lib.rs
@@ -14,6 +14,9 @@
 //! Sum values are boxed: `{ tag: i64, fields: 8 bytes each }`, allocated
 //! through the runtime. Strings and function values are opaque pointers.
 
+// No `unsafe` in this crate (docs/security/unsafe.md).
+#![forbid(unsafe_code)]
+
 mod async_lower;
 pub mod dump;
 mod lower;
diff --git a/crates/nova-parser/src/lib.rs b/crates/nova-parser/src/lib.rs
index 59ca954e..5abd5c1c 100644
--- a/crates/nova-parser/src/lib.rs
+++ b/crates/nova-parser/src/lib.rs
@@ -21,6 +21,9 @@
 //! let (ast, _parse_errs) = parse(&tokens, file_id);
 //! ```
 
+// No `unsafe` in this crate (docs/security/unsafe.md).
+#![forbid(unsafe_code)]
+
 mod dump;
 mod error;
 mod grammar;
diff --git a/crates/nova-pm/src/lib.rs b/crates/nova-pm/src/lib.rs
index efb7df1a..dcecbaea 100644
--- a/crates/nova-pm/src/lib.rs
+++ b/crates/nova-pm/src/lib.rs
@@ -8,6 +8,9 @@
 //! `docs/superpowers/specs/2026-10-09-phase-3-3b-index-and-publishing-design.md`
 //! §4, §5). See ARCHITECTURE.md for the crate's place in the pipeline.
 
+// No `unsafe` in this crate (docs/security/unsafe.md).
+#![forbid(unsafe_code)]
+
 mod graph;
 mod home;
 mod index_name;
diff --git a/crates/nova-resolver/src/lib.rs b/crates/nova-resolver/src/lib.rs
index ab6cd9f0..e2e1ff67 100644
--- a/crates/nova-resolver/src/lib.rs
+++ b/crates/nova-resolver/src/lib.rs
@@ -11,6 +11,9 @@
 //! namespace and the shared [`DefId`] / [`Res`] vocabulary used by the rest
 //! of the pipeline.
 
+// No `unsafe` in this crate (docs/security/unsafe.md).
+#![forbid(unsafe_code)]
+
 use indexmap::IndexMap;
 use nova_ast::item::{AttrArg, Attribute, ExternItem, Import, ImportKind, TypeDef};
 use nova_ast::{File, Function, Item, Type};
diff --git a/crates/nova-test/src/lib.rs b/crates/nova-test/src/lib.rs
index 53d33de7..d1bcb5d2 100644
--- a/crates/nova-test/src/lib.rs
+++ b/crates/nova-test/src/lib.rs
@@ -1 +1,4 @@
 //! See ARCHITECTURE.md for crate purpose and pipeline context.
+
+// No `unsafe` in this crate (docs/security/unsafe.md).
+#![forbid(unsafe_code)]
diff --git a/crates/nova-typeck/src/lib.rs b/crates/nova-typeck/src/lib.rs
index 06dcf112..f370aaf8 100644
--- a/crates/nova-typeck/src/lib.rs
+++ b/crates/nova-typeck/src/lib.rs
@@ -13,6 +13,9 @@
 //! encountering them reports an `E0900` "not supported yet" diagnostic
 //! rather than panicking.
 
+// No `unsafe` in this crate (docs/security/unsafe.md).
+#![forbid(unsafe_code)]
+
 mod check;
 pub mod dump;
 mod infer;
diff --git a/docs/security/unsafe.md b/docs/security/unsafe.md
new file mode 100644
index 00000000..a3da4990
--- /dev/null
+++ b/docs/security/unsafe.md
@@ -0,0 +1,141 @@
+# The `unsafe` inventory
+
+Every `unsafe` in the repository's Rust, file by file and kind by kind;
+its native sources; and each crate's `unsafe_code` lint, as of 2026-12-14.
+`crates/nova-cli/tests/security.rs`'s `every_unsafe_is_in_the_inventory`
+holds each table below to the code, both ways: a file with a count and no
+row, a row whose file has none, a count that differs, a native source added
+or gone, or a crate root whose lint is not its row's, fails it, naming the
+file, the kind and the lines. An `unsafe` added or removed updates this
+page in the same change, with what it is for.
+
+## How the test counts
+
+It reads every `.rs` file under `crates/` and `std/`, skipping any
+directory named `target` or `node_modules`, with every comment, string and
+character literal blanked first, so an `unsafe` in prose, a doc comment or
+a string is not counted. **Test code** is a file under a crate's `tests/`,
+`benches/` or `examples/`; elsewhere, the item after `#[cfg(test)]` or
+`#[test]`; and a file a `#[cfg(test)] mod x;` names. Each `unsafe` keyword
+is counted by what follows it: a **block**; an unsafe **fn**, with an ABI
+or not; an unsafe **impl**; a **fn type** (`unsafe fn(...)`, `unsafe
+extern "C" fn(...)`); an unsafe **trait**; an **extern unsafe** block
+(`unsafe extern "C" { ... }`, from Rust 1.82, so none under the MSRV,
+1.78); any other form fails the test until the scanner and this page learn
+it. Beside the keyword: **`#[no_mangle]`**, which the `unsafe_code` lint
+counts too; **`extern {}`** blocks, foreign declarations whose calls are
+`unsafe`; the word **`transmute`**; and attributes that **allow
+`unsafe_code`**. The test counts text, not what `rustc` expands: an
+`unsafe` a `macro_rules!` body writes counts where it is written (none
+does), and a derive's output is not seen (none here writes `unsafe`; for
+`logos`'s, see "Crates" below).
+
+## Outside tests
+
+<!-- inventory: unsafe outside tests -->
+| file | block | fn | impl | fn type | trait | extern unsafe | `#[no_mangle]` | `extern {}` | `transmute` | `allow(unsafe_code)` | for |
+|---|---|---|---|---|---|---|---|---|---|---|---|
+| `crates/nova-cli/src/cmd/run.rs` | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | `unsafe impl Send for Compiled`: the program `nova run` compiled, moved to the main thread to run (ADR 0052); allowed on the item against the crate's `deny` |
+| `crates/nova-codegen-cranelift/src/lib.rs` | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 1 | the JIT's entry: the compiled `main`'s address made an `extern "C" fn()` and called; allowed on `CompiledProgram::run` against the crate's `deny` |
+| `crates/nova-playground/src/abi.rs` | 2 | 2 | 0 | 0 | 0 | 0 | 4 | 0 | 0 | 1 | the C ABI the playground's page calls on wasm32: the source's buffer by raw pointer, the exports by `#[no_mangle]` (ADR 0063); allowed in the module against the crate's `deny` |
+| `crates/nova-runtime/src/bytes.rs` | 14 | 11 | 0 | 0 | 0 | 0 | 10 | 0 | 0 | 0 | `std/bytes`'s intrinsics, exported to compiled code: buffers by raw pointer and length |
+| `crates/nova-runtime/src/crypto.rs` | 8 | 5 | 0 | 0 | 0 | 0 | 5 | 0 | 0 | 0 | `std/crypto`'s intrinsics, exported: inputs and outputs by raw pointer |
+| `crates/nova-runtime/src/file.rs` | 2 | 5 | 0 | 0 | 0 | 0 | 5 | 0 | 0 | 0 | open files' intrinsics, exported: paths and buffers by raw pointer |
+| `crates/nova-runtime/src/fs.rs` | 15 | 12 | 0 | 0 | 0 | 0 | 17 | 0 | 0 | 0 | `std/fs`'s intrinsics, exported: paths in, results out, by raw pointer |
+| `crates/nova-runtime/src/gc.rs` | 8 | 0 | 0 | 0 | 0 | 0 | 1 | 2 | 0 | 0 | the collector: allocation, the conservative scan of stacks and heap, and `gc_stack.c`'s root walk declared (ADRs 0009, 0010, 0020, 0024) |
+| `crates/nova-runtime/src/gc/pages.rs` | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | the collector's size-class pages, allocated, zeroed and freed by hand |
+| `crates/nova-runtime/src/http.rs` | 5 | 2 | 0 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | `std/http`'s head parsers, exported: the head in, the parsed words out, by raw pointer |
+| `crates/nova-runtime/src/io.rs` | 2 | 5 | 0 | 0 | 0 | 0 | 5 | 0 | 0 | 0 | the standard streams' intrinsics, exported: buffers by raw pointer |
+| `crates/nova-runtime/src/jit.rs` | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | `nova run`'s JIT finding a C function: `dlopen` and `dlsym` (ADR 0065) |
+| `crates/nova-runtime/src/lib.rs` | 7 | 23 | 0 | 0 | 0 | 0 | 31 | 0 | 0 | 0 | the runtime's core, exported: strings, allocation, printing and panics |
+| `crates/nova-runtime/src/log.rs` | 0 | 0 | 0 | 0 | 0 | 0 | 3 | 0 | 0 | 0 | the logger's configuration, exported |
+| `crates/nova-runtime/src/net.rs` | 49 | 14 | 0 | 0 | 0 | 0 | 9 | 0 | 0 | 0 | sockets: the descriptor table, the connect, read and write futures, exported (ADR 0013, ADR 0067) |
+| `crates/nova-runtime/src/poll.rs` | 13 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | the poller: `select` over the sockets' descriptors (ADR 0013) |
+| `crates/nova-runtime/src/process.rs` | 4 | 2 | 0 | 0 | 0 | 0 | 9 | 0 | 0 | 0 | `std/process`'s intrinsics, exported: arguments, the environment, child processes |
+| `crates/nova-runtime/src/signal.rs` | 3 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | the shutdown flag: the termination signals' handler installed |
+| `crates/nova-runtime/src/task.rs` | 35 | 16 | 0 | 1 | 0 | 0 | 9 | 0 | 2 | 0 | the executor: futures and tasks as raw words, their poll functions' type and calls |
+| `crates/nova-runtime/src/time.rs` | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | the clock's readings, exported |
+| `crates/nova-runtime/src/tls.rs` | 7 | 2 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | TLS steps as futures on the poller, by raw pointer (ADR 0068) |
+| `crates/nova-runtime/src/ui.rs` | 0 | 0 | 0 | 0 | 0 | 0 | 6 | 0 | 0 | 0 | `std/ui`'s state, exported |
+<!-- end -->
+
+## In tests
+
+One count for every form of the keyword together, by file. The table has
+no `#[no_mangle]` or `allow(unsafe_code)` column because test code has
+neither today, and the test compares only the columns the table lists.
+
+<!-- inventory: unsafe in tests -->
+| file | unsafe | `extern {}` | `transmute` |
+|---|---|---|---|
+| `crates/nova-cli/tests/run_tests.rs` | 2 | 2 | 0 |
+| `crates/nova-runtime/src/bytes.rs` | 8 | 0 | 0 |
+| `crates/nova-runtime/src/file.rs` | 42 | 0 | 0 |
+| `crates/nova-runtime/src/fs.rs` | 3 | 0 | 0 |
+| `crates/nova-runtime/src/gc.rs` | 7 | 0 | 0 |
+| `crates/nova-runtime/src/gc/pages.rs` | 7 | 0 | 0 |
+| `crates/nova-runtime/src/http.rs` | 3 | 0 | 0 |
+| `crates/nova-runtime/src/io.rs` | 8 | 0 | 0 |
+| `crates/nova-runtime/src/jit.rs` | 1 | 0 | 1 |
+| `crates/nova-runtime/src/lib.rs` | 34 | 0 | 0 |
+| `crates/nova-runtime/src/net.rs` | 143 | 0 | 2 |
+| `crates/nova-runtime/src/task.rs` | 207 | 0 | 6 |
+| `crates/nova-runtime/src/tls.rs` | 23 | 0 | 1 |
+| `crates/nova-runtime/tests/signal_sigint.rs` | 2 | 0 | 0 |
+| `crates/nova-runtime/tests/signal_sigterm.rs` | 4 | 0 | 0 |
+<!-- end -->
+
+## Native sources
+
+Every file under `crates/` and `std/` whose name ends `.c`, `.h`, `.cc`,
+`.cpp`, `.S`, `.s` or `.asm`.
+
+<!-- inventory: native sources -->
+- `crates/nova-runtime/src/gc_stack.c`: the collector's root walk, built by
+  the runtime's `build.rs` with `cc`.
+<!-- end -->
+
+## Crates
+
+Each workspace member's library and binary roots and the `unsafe_code`
+lint each sets. A root covers its crate's library or binary alone; a
+crate's `tests/`, benches and `build.rs` are roots of their own, left
+unlinted, the tables above counting any `unsafe` there. An inner `allow`
+cannot loosen `forbid`, so a crate with `unsafe` takes `deny` and allows
+it where it stands. `nova-lexer`'s `logos` dependency turns on `logos`'s
+`forbid_unsafe` feature, which keeps `logos`'s unchecked reads
+(`Source::slice_unchecked`, the token's `ManuallyDrop` take), compiled
+from its generic code into whatever uses it, out of `nova-lexer`'s code,
+so that the crate's `forbid` covers all it compiles from its grammar. The
+`Logos` derive writes no `unsafe` for this grammar with the feature or
+without it, so the lint does not need the feature to build; `security.rs`'s
+`nova_lexer_takes_logos_with_forbid_unsafe` holds the manifest's line.
+
+<!-- inventory: crate lints -->
+| crate | root | lint | why |
+|---|---|---|---|
+| `nova-ast` | `crates/nova-ast/src/lib.rs` | forbid | no `unsafe` |
+| `nova-bench-http` | `crates/nova-bench-http/src/main.rs` | forbid | no `unsafe` |
+| `nova-bundler` | `crates/nova-bundler/src/lib.rs` | forbid | no `unsafe` |
+| `nova-cli` | `crates/nova-cli/src/main.rs` | deny | one `unsafe impl`, allowed on its item |
+| `nova-codegen-cranelift` | `crates/nova-codegen-cranelift/src/lib.rs` | deny | the JIT entry's `transmute`, allowed on its function |
+| `nova-codegen-llvm` | `crates/nova-codegen-llvm/src/lib.rs` | forbid | no `unsafe` |
+| `nova-codegen-wasm` | `crates/nova-codegen-wasm/src/lib.rs` | forbid | no `unsafe` |
+| `nova-diagnostics` | `crates/nova-diagnostics/src/lib.rs` | forbid | no `unsafe` |
+| `nova-doc` | `crates/nova-doc/src/lib.rs` | forbid | no `unsafe` |
+| `nova-driver` | `crates/nova-driver/src/lib.rs` | forbid | no `unsafe` |
+| `nova-fmt` | `crates/nova-fmt/src/lib.rs` | forbid | no `unsafe` |
+| `nova-hir` | `crates/nova-hir/src/lib.rs` | forbid | no `unsafe` |
+| `nova-index` | `crates/nova-index/src/lib.rs` | forbid | no `unsafe` |
+| `nova-lexer` | `crates/nova-lexer/src/lib.rs` | forbid | no `unsafe`; `logos` with `forbid_unsafe`, its checked reads |
+| `nova-lsp` | `crates/nova-lsp/src/lib.rs` | forbid | no `unsafe` |
+| `nova-mir` | `crates/nova-mir/src/lib.rs` | forbid | no `unsafe` |
+| `nova-parser` | `crates/nova-parser/src/lib.rs` | forbid | no `unsafe` |
+| `nova-playground` | `crates/nova-playground/src/lib.rs` | deny | `abi.rs`, wasm32's C ABI, allowed in that module |
+| `nova-pm` | `crates/nova-pm/src/lib.rs` | forbid | no `unsafe` |
+| `nova-resolver` | `crates/nova-resolver/src/lib.rs` | forbid | no `unsafe` |
+| `nova-runtime` | `crates/nova-runtime/src/lib.rs` | none | its `unsafe` is its purpose: the functions compiled code calls |
+| `nova-std` | `std/lib.rs` | forbid | no `unsafe` |
+| `nova-test` | `crates/nova-test/src/lib.rs` | forbid | no `unsafe` |
+| `nova-typeck` | `crates/nova-typeck/src/lib.rs` | forbid | no `unsafe` |
+<!-- end -->
diff --git a/std/lib.rs b/std/lib.rs
index 3ccac611..59310a24 100644
--- a/std/lib.rs
+++ b/std/lib.rs
@@ -7,6 +7,9 @@
 //! `docs/superpowers/specs/2026-10-07-phase-3-0-foundations-design.md` §3).
 //! `nova-resolver` gives each module its `$std.*` name and its place.
 
+// No `unsafe` in this crate (docs/security/unsafe.md).
+#![forbid(unsafe_code)]
+
 /// `std/bytes/lib.nova`.
 pub const BYTES: &str = include_str!("bytes/lib.nova");
 /// `std/collections/lib.nova`.
````

- [ ] **Step 4: The green.** The build, `S` in three runs (prefix `s2`, all
  three globs from here on) and `SH > "$P/exec66/sh-2.txt" 2>&1` with its
  build, CI's `clang-18` command (`clang-2.txt`), as the Conventions write
  them, with this step's labels; then Task 1, Step 4's checks from
  `cargo fmt` on, with this step's labels, and these, each a command of its
  own:

  ```sh
  grep -c 'Running tests/security.rs' "$P/exec66/s2-c.txt"; awk '/Running tests\/security.rs/ {f = 1} f && /^test result/ {print; exit}' "$P/exec66/s2-c.txt"
  dfchk "Task 2 Step 4, before the wasm32 clippy"
  cargo clippy --locked -p nova-playground --target wasm32-unknown-unknown -- -D warnings > "$P/exec66/clippy-wasm32-2.txt" 2>&1; echo "exit $?"; grep -c '^warning\|^error' "$P/exec66/clippy-wasm32-2.txt"; tail -n 1 "$P/exec66/clippy-wasm32-2.txt"
  dfchk "Task 2 Step 4, before the playground"
  PGW
  stat -c %s target/wasm32-unknown-unknown/playground/nova_playground.wasm
  ```

  Expected: each build `Finished`, no warning (24 crates compile again:
  every root changed); `S` `2988 1 9 118`, its runs `1371 1 8` (24),
  `2 0 0` (22) and `1615 0 1` (72), the IPv6 test the one failure (184,
  about 1 and 311 s at the split, `67d1ac4a`); `SH`
  `73 passed; 0 failed; 3 ignored` (233.94 s); the `clang-18` command
  `test result: ok. 3 passed`, `s1 golden: 164 passed, 11 excluded, ...`
  and `bootstrap: S1 == S2 == S3, 12828752 bytes each; N's .ll the same
  from S0, S1 and S2, 13046383 bytes` with the debug runtime, and
  `bootstrap: S1 by S0 ... s` (139.47 s in all, S1 by S0 19.83 s); then `1`
  and `test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0
  filtered out; finished in ...`, `security.rs`' nine (about 1 s, spec
  §3.2's "well under a second" by a little: ruling (e)); the checks clean,
  the lock `b21f30d1...`, `0`; the wasm32 Clippy `exit 0`, `0` and
  `Finished` (`logos`'s feature reaches the playground's compiler); `PGW`
  `Finished` and `2370100`, part 1's tip's byte for byte (the base's
  2,371,027: decision 83). Any other output: stop, record it in the ledger,
  and ask the main session before going on; a test failing outside the
  task's blocks is decision 86's. The replay printed each line as here
  (2026-12-16): the builds 10.0 and 34.3 s (24 crates); `S` in 144.1, 1.4
  and 257.3 s wall (finished-in sums 143.85, 0.20 and 256.96 s),
  `security.rs`' nine in 0.87 s; the selfhost build 10.2 s and `SH` 190.13
  s; the `clang-18` command 106.37 s, `bootstrap: S1 by S0 14.01 s`; the
  Clippy commands 8.7 and 1.7 s, the wasm32 Clippy 8.0 s and `PGW` 11.0 s.
  It read 18,849 MiB before the build, 18,856, 18,855 and 18,855 before
  `S`'s runs, 16,602 right after the third, 18,669 before `SH` and 18,580
  right after it, 18,669 before the `clang-18` command and 18,657 before
  the Clippy commands and `PGW`. Then `cleantmp`.
- [ ] **Step 5: Commit.** The message:

```sh
cat > "$P/exec66/msg-66-t2.txt" <<'EOF'
security: the unsafe inventory, forbid(unsafe_code), and their test

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  Then `git add -A`; `git status --short` lists 2 `A`, `security.rs` and
  now the file, `A  docs/security/unsafe.md`, and 24 `M`; `git commit -F
  "$P/exec66/msg-66-t2.txt"`; `git diff --stat 67d1ac4a HEAD -- .
  ':(exclude)docs/superpowers'` prints nothing. `unsafe.md` opens "as of
  2026-12-14", the prototype's day, which Task 7's docs block replaces
  (ruling (ac)).

### Task 3: The dependency inventory, deny.toml, THIRD-PARTY-NOTICES, their script and tests

**Files:** create `.github/scripts/inventory.sh` (459 lines: bash, `sed`,
`awk` and `cargo`; `--check`), `deny.toml` (58 lines: the licences, the two
exceptions, the sources, the bans, `mach`'s one `ignore` with K28's
reason), `docs/security/dependencies.md` (the code block: the summaries,
the 231-row crates table and the npm table between their markers, the first
form's "as of 2026-12-14", ruling (ac)) and `THIRD-PARTY-NOTICES` (Step 4,
written by the script, not patched: decision 71); modify
`.github/workflows/release.yml` (the pack step copies
`THIRD-PARTY-NOTICES`, its comment),
`crates/nova-cli/tests/install_scripts.rs` (`pack` copies the notices;
`pack_copies_what_release_yml_packs`, which reads `release.yml`'s pack
step) and `crates/nova-cli/tests/security.rs`
(`the_dependency_inventory_matches_the_lock`,
`every_crate_in_nova_is_in_the_notices`,
`a_licence_is_read_as_spdx_with_the_old_slash` and their readers of
`Cargo.lock`, the manifests, `deny.toml`, the npm lock and the notices).
The tests block holds the two test files; the code block the rest.

- [ ] **Step 1: The tests.** `patch_block t3-tests` (the block below), then
  `git status --short`. Expected: nothing; ` M
  crates/nova-cli/tests/install_scripts.rs` and ` M
  crates/nova-cli/tests/security.rs`.

<!-- patch t3-tests -->
````diff
diff --git a/crates/nova-cli/tests/install_scripts.rs b/crates/nova-cli/tests/install_scripts.rs
index a44b3e0d..4e22ba7c 100644
--- a/crates/nova-cli/tests/install_scripts.rs
+++ b/crates/nova-cli/tests/install_scripts.rs
@@ -144,25 +144,33 @@ fn sha256(path: &Path) -> String {
 /// Unix shell refuses them as a binary ("Exec format error").
 const NOT_A_PROGRAM: &[u8] = b"\x7fELF\x02\x01\x01\0\0\0\0\0\0\0\0\0 not a nova\n";
 
+/// The files release.yml's pack step copies beside `nova` into each
+/// archive: `README.md`, both licences, `LICENSE-CDLA-PERMISSIVE-2.0`, the
+/// agreement of the root certificates `nova` carries, and
+/// `THIRD-PARTY-NOTICES`, the licence texts of the crates linked into
+/// `nova` (spec
+/// `docs/superpowers/specs/2026-12-13-phase-6-6-hardening-design.md` §3.5).
+const RELEASE_FILES: [&str; 5] = [
+    "README.md",
+    "LICENSE-MIT",
+    "LICENSE-APACHE",
+    "LICENSE-CDLA-PERMISSIVE-2.0",
+    "THIRD-PARTY-NOTICES",
+];
+
 /// Pack release `version`'s archive for `target` in `dir` as release.yml
 /// does: one directory, `nova-<version>-<target>`, holding `binary` as
-/// `nova` (or `nova.exe`), `README.md`, both licences and
-/// `LICENSE-CDLA-PERMISSIVE-2.0`, the agreement of the root certificates
-/// `nova` carries; `tar -czf` on Unix and `Compress-Archive` on Windows.
-/// Returns the archive's path. The packed directory is removed, as each
-/// copy of a debug `nova` is large.
+/// `nova` (or `nova.exe`) and [`RELEASE_FILES`]; `tar -czf` on Unix and
+/// `Compress-Archive` on Windows. Returns the archive's path. The packed
+/// directory is removed, as each copy of a debug `nova` is large.
 fn pack(dir: &Path, version: &str, target: &str, binary: &Path) -> PathBuf {
     let name = format!("nova-{version}-{target}");
     let stage = dir.join(format!("stage-{version}"));
     let inner = stage.join(&name);
     std::fs::create_dir_all(&inner).expect("create the archive's directory");
-    for file in [
-        "README.md",
-        "LICENSE-MIT",
-        "LICENSE-APACHE",
-        "LICENSE-CDLA-PERMISSIVE-2.0",
-    ] {
-        std::fs::copy(repo().join(file), inner.join(file)).expect("copy a release file");
+    for file in RELEASE_FILES {
+        std::fs::copy(repo().join(file), inner.join(file))
+            .unwrap_or_else(|e| panic!("copy {file}, a release file: {e}"));
     }
     std::fs::copy(binary, inner.join(format!("nova{EXE_SUFFIX}"))).expect("copy nova");
     let archive = archive_name(version, target);
@@ -610,6 +618,49 @@ fn install_ps1_on_an_unknown_system_names_cargo_install() {
     assert!(!dir.join("nova-home").exists());
 }
 
+/// `pack` copies what release.yml's pack step copies, [`RELEASE_FILES`],
+/// so the scripts meet the archive a release publishes; and each is in the
+/// repository.
+#[test]
+fn pack_copies_what_release_yml_packs() {
+    let path = repo().join(".github").join("workflows").join("release.yml");
+    let text = std::fs::read_to_string(&path)
+        .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
+        .replace("\r\n", "\n");
+    let lines: Vec<&str> = text.lines().collect();
+    let step = lines
+        .iter()
+        .position(|line| line.trim() == "- name: Pack the archive")
+        .expect("release.yml has no step `- name: Pack the archive`");
+    let copies: Vec<&str> = lines[step + 1..]
+        .iter()
+        .take_while(|line| !line.trim_start().starts_with("- "))
+        .filter_map(|line| line.trim().strip_prefix("cp "))
+        .filter(|rest| rest.ends_with("\"dist/$name/\"") && !rest.contains("target/"))
+        .collect();
+    assert_eq!(
+        copies.len(),
+        1,
+        "release.yml's pack step: one `cp` of the repository's files into \"dist/$name/\", \
+         found {copies:?}"
+    );
+    let files: Vec<&str> = copies[0]
+        .split_whitespace()
+        .filter(|word| *word != "\"dist/$name/\"")
+        .collect();
+    assert_eq!(
+        files, RELEASE_FILES,
+        "release.yml's pack step copies {files:?} into each archive, and this test's `pack` \
+         {RELEASE_FILES:?}: keep them the same"
+    );
+    for file in RELEASE_FILES {
+        assert!(
+            repo().join(file).is_file(),
+            "{file}: copied into each archive, and not in the repository"
+        );
+    }
+}
+
 /// Windows PowerShell 5.1 reads a script that has no byte-order mark in
 /// the system's code page, and `irm | iex` would choke on a mark, so both
 /// scripts are plain ASCII; `install.sh` also has Unix line ends, for `sh`.
diff --git a/crates/nova-cli/tests/security.rs b/crates/nova-cli/tests/security.rs
index 5730d64d..0aef92b7 100644
--- a/crates/nova-cli/tests/security.rs
+++ b/crates/nova-cli/tests/security.rs
@@ -1,16 +1,22 @@
-//! The `unsafe` inventory (spec
-//! `docs/superpowers/specs/2026-12-13-phase-6-6-hardening-design.md` §3.2,
-//! §3.3): every `unsafe` in the repository's Rust, found by a scanner blind
-//! to comments and literals, file by file and kind by kind, against
-//! `docs/security/unsafe.md`'s tables; every native source against its
-//! list; each crate root's `unsafe_code` lint against its table of
-//! crates; and `nova-lexer`'s `logos` feature. The files are read when the
-//! test runs, never by `include_str!`, so packaging sees nothing new;
-//! nothing here uses the network.
+//! The inventories (spec
+//! `docs/superpowers/specs/2026-12-13-phase-6-6-hardening-design.md`
+//! §3.2 to §3.5). The `unsafe` inventory: every `unsafe` in the
+//! repository's Rust, found by a scanner blind to comments and literals,
+//! file by file and kind by kind, against `docs/security/unsafe.md`'s
+//! tables; every native source against its list; each crate root's
+//! `unsafe_code` lint against its table of crates; and `nova-lexer`'s
+//! `logos` feature. The dependency inventory:
+//! `docs/security/dependencies.md`'s tables against `Cargo.lock`,
+//! `deny.toml`'s licences and the VS Code extension's lock, and
+//! `THIRD-PARTY-NOTICES` against the crates in `nova`. The files are read
+//! when the tests run, never by `include_str!`, so packaging sees nothing
+//! new; nothing here uses the network.
 
 use std::collections::{BTreeMap, BTreeSet};
 use std::path::{Path, PathBuf};
 
+const UNSAFE_MD: &str = "docs/security/unsafe.md";
+
 fn root() -> PathBuf {
     PathBuf::from(env!("CARGO_MANIFEST_DIR"))
         .join("..")
@@ -493,15 +499,16 @@ fn scan_repository(root: &Path) -> Result<(Counts, Counts), Vec<String>> {
     Ok((outside, tests))
 }
 
-/// The text of `page` between `marker` and the next `<!-- end -->`.
-fn section<'a>(page: &'a str, marker: &str) -> &'a str {
+/// The text of `page` (the file `path`) between `marker` and the next
+/// `<!-- end -->`.
+fn section<'a>(path: &str, page: &'a str, marker: &str) -> &'a str {
     let start = page
         .find(marker)
-        .unwrap_or_else(|| panic!("docs/security/unsafe.md has no `{marker}`"))
+        .unwrap_or_else(|| panic!("{path} has no `{marker}`"))
         + marker.len();
     let len = page[start..]
         .find("<!-- end -->")
-        .unwrap_or_else(|| panic!("docs/security/unsafe.md: no `<!-- end -->` after `{marker}`"));
+        .unwrap_or_else(|| panic!("{path}: no `<!-- end -->` after `{marker}`"));
     &page[start..start + len]
 }
 
@@ -515,18 +522,19 @@ fn cells(line: &str) -> Vec<String> {
         .collect()
 }
 
-/// The rows of the table after `marker`, its header held to `columns`.
-fn table(page: &str, marker: &str, columns: &[&str]) -> Vec<Vec<String>> {
-    let mut rows = section(page, marker)
+/// The rows of the table after `marker` in `page` (the file `path`), its
+/// header held to `columns`.
+fn table(path: &str, page: &str, marker: &str, columns: &[&str]) -> Vec<Vec<String>> {
+    let mut rows = section(path, page, marker)
         .lines()
         .filter(|line| line.trim_start().starts_with('|'))
         .map(cells);
     let header = rows
         .next()
-        .unwrap_or_else(|| panic!("docs/security/unsafe.md: no table after `{marker}`"));
+        .unwrap_or_else(|| panic!("{path}: no table after `{marker}`"));
     assert_eq!(
         header, columns,
-        "docs/security/unsafe.md: the columns of the table after `{marker}`"
+        "{path}: the columns of the table after `{marker}`"
     );
     rows.filter(|row| {
         !row.iter()
@@ -535,7 +543,7 @@ fn table(page: &str, marker: &str, columns: &[&str]) -> Vec<Vec<String>> {
     .inspect(|row| {
         assert!(
             row.len() >= columns.len(),
-            "docs/security/unsafe.md: a row with too few cells after `{marker}`: {row:?}"
+            "{path}: a row with too few cells after `{marker}`: {row:?}"
         )
     })
     .collect()
@@ -731,7 +739,7 @@ fn root_lint(src: &str) -> String {
 #[test]
 fn every_unsafe_is_in_the_inventory() {
     let root = root();
-    let page = read(&root.join("docs/security/unsafe.md"));
+    let page = read(&root.join(UNSAFE_MD));
     let mut problems = Vec::new();
 
     let (outside, tests) = match scan_repository(&root) {
@@ -746,14 +754,24 @@ fn every_unsafe_is_in_the_inventory() {
     let mut columns = vec!["file"];
     columns.extend(KINDS);
     columns.push("for");
-    let rows = table(&page, "<!-- inventory: unsafe outside tests -->", &columns);
+    let rows = table(
+        UNSAFE_MD,
+        &page,
+        "<!-- inventory: unsafe outside tests -->",
+        &columns,
+    );
     let said = table_counts(&rows, &KINDS, "outside tests");
     compare("outside tests", &said, &outside, &mut problems);
 
     let test_kinds = ["unsafe", "extern {}", "transmute"];
     let mut columns = vec!["file"];
     columns.extend(test_kinds);
-    let rows = table(&page, "<!-- inventory: unsafe in tests -->", &columns);
+    let rows = table(
+        UNSAFE_MD,
+        &page,
+        "<!-- inventory: unsafe in tests -->",
+        &columns,
+    );
     let said = table_counts(&rows, &test_kinds, "in tests");
     let tests: Counts = tests
         .into_iter()
@@ -778,7 +796,7 @@ fn every_unsafe_is_in_the_inventory() {
         .collect();
     compare("in tests", &said, &tests, &mut problems);
 
-    let listed: BTreeSet<String> = section(&page, "<!-- inventory: native sources -->")
+    let listed: BTreeSet<String> = section(UNSAFE_MD, &page, "<!-- inventory: native sources -->")
         .lines()
         .filter_map(|line| line.trim().strip_prefix("- "))
         .map(|item| match item.split('`').nth(1) {
@@ -797,6 +815,7 @@ fn every_unsafe_is_in_the_inventory() {
     }
 
     let rows = table(
+        UNSAFE_MD,
         &page,
         "<!-- inventory: crate lints -->",
         &["crate", "root", "lint", "why"],
@@ -865,6 +884,555 @@ fn nova_lexer_takes_logos_with_forbid_unsafe() {
     );
 }
 
+// The dependency inventory (spec §3.4, §3.5):
+// `docs/security/dependencies.md`'s tables against `Cargo.lock`,
+// `deny.toml` and the VS Code extension's lock, and `THIRD-PARTY-NOTICES`
+// against the table. Where each package goes needs `cargo tree`, so every
+// package's manifest: that half is `.github/scripts/inventory.sh
+// --check`'s, in CI.
+
+const DEPENDENCIES_MD: &str = "docs/security/dependencies.md";
+const NOTICES: &str = "THIRD-PARTY-NOTICES";
+const CRATES_IO: &str = "registry+https://github.com/rust-lang/crates.io-index";
+const CRATE_COLUMNS: [&str; 6] = [
+    "crate",
+    "version",
+    "licence",
+    "where",
+    "runtime",
+    "playground",
+];
+/// Where a crates.io package goes, as the script sorts them: the first
+/// that reaches it.
+const WHERE: [&str; 5] = ["nova", "build", "other", "dev", "none"];
+const RUN_THE_SCRIPT: &str = "run .github/scripts/inventory.sh";
+
+/// A licence expression: SPDX's, with the old `/` read as `OR`, as
+/// cargo-deny reads it; `A WITH B` one licence.
+#[derive(Debug, PartialEq)]
+enum Licence {
+    Id(String),
+    And(Box<Licence>, Box<Licence>),
+    Or(Box<Licence>, Box<Licence>),
+}
+
+impl Licence {
+    fn read(expr: &str) -> Result<Licence, String> {
+        let spaced = expr
+            .replace('/', " OR ")
+            .replace('(', " ( ")
+            .replace(')', " ) ");
+        let words: Vec<&str> = spaced.split_whitespace().collect();
+        let mut at = 0;
+        let read = Licence::any(&words, &mut at).map_err(|e| format!("`{expr}`: {e}"))?;
+        match words.get(at) {
+            None => Ok(read),
+            Some(word) => Err(format!("`{expr}`: `{word}` after the whole expression")),
+        }
+    }
+
+    fn any(words: &[&str], at: &mut usize) -> Result<Licence, String> {
+        let mut read = Licence::all(words, at)?;
+        while words.get(*at) == Some(&"OR") {
+            *at += 1;
+            read = Licence::Or(Box::new(read), Box::new(Licence::all(words, at)?));
+        }
+        Ok(read)
+    }
+
+    fn all(words: &[&str], at: &mut usize) -> Result<Licence, String> {
+        let mut read = Licence::one(words, at)?;
+        while words.get(*at) == Some(&"AND") {
+            *at += 1;
+            read = Licence::And(Box::new(read), Box::new(Licence::one(words, at)?));
+        }
+        Ok(read)
+    }
+
+    fn one(words: &[&str], at: &mut usize) -> Result<Licence, String> {
+        match words.get(*at) {
+            Some(&"(") => {
+                *at += 1;
+                let read = Licence::any(words, at)?;
+                if words.get(*at) != Some(&")") {
+                    return Err("a `(` not closed".to_string());
+                }
+                *at += 1;
+                Ok(read)
+            }
+            Some(&id) if !matches!(id, "AND" | "OR" | "WITH" | ")") => {
+                *at += 1;
+                if words.get(*at) != Some(&"WITH") {
+                    return Ok(Licence::Id(id.to_string()));
+                }
+                let exception = words.get(*at + 1).ok_or("`WITH` and no exception")?;
+                *at += 2;
+                Ok(Licence::Id(format!("{id} WITH {exception}")))
+            }
+            Some(word) => Err(format!("`{word}` where a licence should be")),
+            None => Err("a licence missing at the end".to_string()),
+        }
+    }
+
+    fn allowed_by(&self, allowed: &BTreeSet<String>) -> bool {
+        match self {
+            Licence::Id(id) => allowed.contains(id),
+            Licence::And(a, b) => a.allowed_by(allowed) && b.allowed_by(allowed),
+            Licence::Or(a, b) => a.allowed_by(allowed) || b.allowed_by(allowed),
+        }
+    }
+}
+
+/// `deny.toml`'s `[licenses]`: the allow-list, and each exception's crate
+/// and the licences it allows that crate alone.
+fn deny_licences(root: &Path) -> (BTreeSet<String>, Vec<(String, BTreeSet<String>)>) {
+    let deny: toml_edit::DocumentMut = read(&root.join("deny.toml"))
+        .parse()
+        .unwrap_or_else(|e| panic!("deny.toml: {e}"));
+    let licenses = deny
+        .get("licenses")
+        .and_then(|item| item.as_table())
+        .expect("deny.toml has no [licenses]");
+    let strings = |value: Option<&toml_edit::Value>, what: &str| -> BTreeSet<String> {
+        value
+            .and_then(|v| v.as_array())
+            .unwrap_or_else(|| panic!("deny.toml: {what} is no array"))
+            .iter()
+            .map(|v| {
+                v.as_str()
+                    .unwrap_or_else(|| panic!("deny.toml: {what} holds a value that is no string"))
+                    .to_string()
+            })
+            .collect()
+    };
+    let allow = strings(
+        licenses.get("allow").and_then(|item| item.as_value()),
+        "[licenses] allow",
+    );
+    let mut exceptions = Vec::new();
+    if let Some(item) = licenses.get("exceptions") {
+        let list = item
+            .as_array()
+            .expect("deny.toml: [licenses] exceptions is no array of inline tables");
+        for exception in list {
+            let exception = exception
+                .as_inline_table()
+                .expect("deny.toml: an exception is no inline table");
+            let krate = exception
+                .get("crate")
+                .and_then(|v| v.as_str())
+                .expect("deny.toml: an exception names no `crate`");
+            let krate = krate.split('@').next().unwrap_or(krate).to_string();
+            let allowed = strings(exception.get("allow"), "an exception's allow");
+            exceptions.push((krate, allowed));
+        }
+    }
+    (allow, exceptions)
+}
+
+/// The crates table's rows, by crate and version: licence, where, runtime,
+/// playground.
+fn inventory_rows(page: &str) -> BTreeMap<(String, String), [String; 4]> {
+    let mut rows = BTreeMap::new();
+    for row in table(
+        DEPENDENCIES_MD,
+        page,
+        "<!-- inventory: crates -->",
+        &CRATE_COLUMNS,
+    ) {
+        let again = rows.insert(
+            (row[0].clone(), row[1].clone()),
+            [
+                row[2].clone(),
+                row[3].clone(),
+                row[4].clone(),
+                row[5].clone(),
+            ],
+        );
+        assert!(
+            again.is_none(),
+            "{DEPENDENCIES_MD}: {} {} has two rows; {RUN_THE_SCRIPT}",
+            row[0],
+            row[1]
+        );
+    }
+    rows
+}
+
+/// A summary table's rows: its first cell, and its counts.
+fn summary(page: &str, marker: &str, columns: &[&str]) -> BTreeMap<String, Vec<usize>> {
+    let mut out = BTreeMap::new();
+    for row in table(DEPENDENCIES_MD, page, marker, columns) {
+        let counts = row[1..columns.len()]
+            .iter()
+            .filter(|cell| cell.chars().all(|c| c.is_ascii_digit()) && !cell.is_empty())
+            .map(|cell| cell.parse().expect("digits"))
+            .collect();
+        out.insert(row[0].clone(), counts);
+    }
+    out
+}
+
+/// A line for each row of a summary whose counts are not the table's.
+fn summary_differences(
+    what: &str,
+    said: &BTreeMap<String, Vec<usize>>,
+    counted: &BTreeMap<String, Vec<usize>>,
+    problems: &mut Vec<String>,
+) {
+    let keys: BTreeSet<&String> = said.keys().chain(counted.keys()).collect();
+    for key in keys {
+        let (says, counts) = (said.get(key), counted.get(key));
+        if says != counts {
+            let show =
+                |v: Option<&Vec<usize>>| v.map_or("nothing".to_string(), |v| format!("{v:?}"));
+            problems.push(format!(
+                "the summary by {what}: `{key}` says {}, the table counts {}",
+                show(says),
+                show(counts)
+            ));
+        }
+    }
+}
+
+#[test]
+fn the_dependency_inventory_matches_the_lock() {
+    let root = root();
+    let page = read(&root.join(DEPENDENCIES_MD));
+    let mut problems = Vec::new();
+
+    // 1. The table's packages are the lock's crates.io packages, each
+    //    once; the lock has no other source but the workspace's members.
+    let members: BTreeSet<String> = crate_roots(&root)
+        .into_iter()
+        .map(|(name, _)| name)
+        .collect();
+    let lock: toml_edit::DocumentMut = read(&root.join("Cargo.lock"))
+        .parse()
+        .unwrap_or_else(|e| panic!("Cargo.lock: {e}"));
+    let mut locked = BTreeSet::new();
+    for package in lock["package"]
+        .as_array_of_tables()
+        .expect("Cargo.lock has [[package]]s")
+    {
+        let field = |key: &str| package.get(key).and_then(|v| v.as_str());
+        let (name, version) = (
+            field("name").expect("a package's name").to_string(),
+            field("version").expect("a package's version").to_string(),
+        );
+        match field("source") {
+            Some(CRATES_IO) => {
+                if !locked.insert((name.clone(), version.clone())) {
+                    problems.push(format!("Cargo.lock: {name} {version} twice"));
+                }
+            }
+            None if members.contains(&name) => {}
+            None => problems.push(format!(
+                "Cargo.lock: {name} {version} has no source and is no workspace member"
+            )),
+            Some(source) => problems.push(format!(
+                "Cargo.lock: {name} {version} is from {source}, not crates.io"
+            )),
+        }
+    }
+    let rows = inventory_rows(&page);
+    for (name, version) in locked.iter().filter(|key| !rows.contains_key(*key)) {
+        problems.push(format!("{name} {version}: in Cargo.lock, and no row"));
+    }
+    for (name, version) in rows.keys().filter(|key| !locked.contains(*key)) {
+        problems.push(format!("{name} {version}: a row, and not in Cargo.lock"));
+    }
+    for ((name, version), [_, place, runtime, playground]) in &rows {
+        if !WHERE.contains(&place.as_str()) {
+            problems.push(format!(
+                "{name} {version}: where `{place}`, not one of {WHERE:?}"
+            ));
+        }
+        for (column, cell) in [("runtime", runtime), ("playground", playground)] {
+            if cell != "yes" && cell != "no" {
+                problems.push(format!(
+                    "{name} {version}: {column} `{cell}`, not yes or no"
+                ));
+            } else if cell == "yes" && place != "nova" {
+                problems.push(format!(
+                    "{name} {version}: in the {column} and not in `nova`, where both are"
+                ));
+            }
+        }
+    }
+
+    // 2. Each row's licence is allowed by deny.toml, or by its crate's
+    //    exception; each exception serves a row that needs it.
+    let (allow, exceptions) = deny_licences(&root);
+    for ((name, version), [licence, ..]) in &rows {
+        let mut allowed = allow.clone();
+        for (krate, extra) in &exceptions {
+            if krate == name {
+                allowed.extend(extra.iter().cloned());
+            }
+        }
+        match Licence::read(licence) {
+            Ok(read) if read.allowed_by(&allowed) => {}
+            Ok(_) => problems.push(format!(
+                "{name} {version}: its licence `{licence}` is not allowed by deny.toml's \
+                 allow-list or an exception for the crate"
+            )),
+            Err(e) => problems.push(format!("{name} {version}: its licence {e}")),
+        }
+    }
+    for (krate, extra) in &exceptions {
+        let mut with = allow.clone();
+        with.extend(extra.iter().cloned());
+        let serves = rows.iter().any(|((name, _), [licence, ..])| {
+            name == krate
+                && Licence::read(licence)
+                    .map(|read| !read.allowed_by(&allow) && read.allowed_by(&with))
+                    .unwrap_or(false)
+        });
+        if !serves {
+            problems.push(format!(
+                "deny.toml: the exception for {krate} ({extra:?}) serves no row of the table"
+            ));
+        }
+    }
+
+    // 3. The npm table is what the .vsix ships: package-lock.json's
+    //    packages but the root and those marked `dev`.
+    let npm: serde_json::Value =
+        serde_json::from_str(&read(&root.join("tools/vscode-nova/package-lock.json")))
+            .expect("tools/vscode-nova/package-lock.json parses");
+    let shipped: BTreeSet<(String, String, String)> = npm["packages"]
+        .as_object()
+        .expect("package-lock.json has `packages`")
+        .iter()
+        .filter(|(path, package)| !path.is_empty() && package["dev"] != serde_json::json!(true))
+        .map(|(path, package)| {
+            let name = path.rsplit("node_modules/").next().unwrap_or(path);
+            let text = |key: &str| package[key].as_str().unwrap_or("").to_string();
+            (name.to_string(), text("version"), text("license"))
+        })
+        .collect();
+    let listed: BTreeSet<(String, String, String)> = table(
+        DEPENDENCIES_MD,
+        &page,
+        "<!-- inventory: npm -->",
+        &["package", "version", "licence"],
+    )
+    .into_iter()
+    .map(|row| (row[0].clone(), row[1].clone(), row[2].clone()))
+    .collect();
+    for (name, version, licence) in shipped.difference(&listed) {
+        problems.push(format!(
+            "npm: {name} {version} ({licence}) ships in the .vsix, and has no row"
+        ));
+    }
+    for (name, version, licence) in listed.difference(&shipped) {
+        problems.push(format!(
+            "npm: {name} {version} ({licence}): a row, and not what the .vsix ships"
+        ));
+    }
+
+    // 4. The summaries count the table.
+    let mut counts: BTreeMap<String, Vec<usize>> = BTreeMap::new();
+    let mut count = |key: &str| counts.entry(key.to_string()).or_insert_with(|| vec![0])[0] += 1;
+    for [_, place, runtime, playground] in rows.values() {
+        count(place);
+        count("all");
+        if runtime == "yes" {
+            count("runtime");
+        }
+        if playground == "yes" {
+            count("playground");
+        }
+    }
+    for key in WHERE.iter().chain(&["runtime", "playground"]) {
+        counts.entry(key.to_string()).or_insert_with(|| vec![0]);
+    }
+    let said = summary(
+        &page,
+        "<!-- inventory: where -->",
+        &["where", "crates", "what it is"],
+    );
+    summary_differences("where", &said, &counts, &mut problems);
+    let mut counts: BTreeMap<String, Vec<usize>> = BTreeMap::new();
+    for [licence, place, ..] in rows.values() {
+        for key in [licence.as_str(), "all"] {
+            let entry = counts.entry(key.to_string()).or_insert_with(|| vec![0, 0]);
+            entry[0] += 1;
+            entry[1] += usize::from(place == "nova");
+        }
+    }
+    let said = summary(
+        &page,
+        "<!-- inventory: licences -->",
+        &["licence", "crates", "in nova"],
+    );
+    summary_differences("licence", &said, &counts, &mut problems);
+
+    assert!(
+        problems.is_empty(),
+        "{DEPENDENCIES_MD} differs from Cargo.lock, deny.toml or the extension's lock:\n{}\n\
+         {RUN_THE_SCRIPT} (a licence or a source deny.toml does not allow is the user's to allow)",
+        problems.join("\n")
+    );
+}
+
+#[test]
+fn every_crate_in_nova_is_in_the_notices() {
+    let root = root();
+    let rows = inventory_rows(&read(&root.join(DEPENDENCIES_MD)));
+    let want: BTreeMap<(String, String), (String, bool)> = rows
+        .into_iter()
+        .filter(|(_, [_, place, ..])| place == "nova")
+        .map(|(key, [licence, _, runtime, _])| (key, (licence, runtime == "yes")))
+        .collect();
+    let notices = read(&root.join(NOTICES));
+    let lines: Vec<&str> = notices.lines().collect();
+    let crates_at = lines
+        .iter()
+        .position(|line| line.starts_with("Crates ("))
+        .unwrap_or_else(|| panic!("{NOTICES} has no `Crates (` line; {RUN_THE_SCRIPT}"));
+    let texts_at = lines
+        .iter()
+        .position(|line| line.starts_with("Texts ("))
+        .unwrap_or_else(|| panic!("{NOTICES} has no `Texts (` line; {RUN_THE_SCRIPT}"));
+    let count = |line: &str, head: &str| -> usize {
+        line[head.len()..]
+            .trim_end_matches(')')
+            .parse()
+            .unwrap_or_else(|_| panic!("{NOTICES}: `{line}` gives no count"))
+    };
+    let rule = "=".repeat(80);
+    let texts: BTreeSet<usize> = (texts_at + 1..lines.len())
+        .filter(|&i| lines[i - 1] == rule)
+        .filter_map(|i| lines[i].strip_prefix("Text "))
+        .filter_map(|rest| rest.split(':').next()?.parse().ok())
+        .collect();
+
+    let mut problems = Vec::new();
+    let mut listed = BTreeMap::new();
+    let mut used = BTreeSet::new();
+    for line in &lines[crates_at + 1..texts_at] {
+        let Some(entry) = line.strip_prefix("- ") else {
+            continue;
+        };
+        let Some((head, rest)) = entry.split_once(": ") else {
+            problems.push(format!("`{line}`: no `: `"));
+            continue;
+        };
+        let (head, runtime) = match head.strip_suffix(" (runtime)") {
+            Some(head) => (head, true),
+            None => (head, false),
+        };
+        let Some((name, version)) = head.split_once(' ') else {
+            problems.push(format!("`{line}`: no crate and version"));
+            continue;
+        };
+        let parts: Vec<&str> = rest.split("; ").collect();
+        if parts.len() < 3 {
+            problems.push(format!("`{line}`: no licence, repository and texts"));
+            continue;
+        }
+        for reference in parts[2].split(", ") {
+            match reference.strip_prefix("text ").map(str::parse::<usize>) {
+                Some(Ok(n)) if texts.contains(&n) => {
+                    used.insert(n);
+                }
+                Some(_) => {
+                    problems.push(format!("{name} {version}: no `{reference}` in {NOTICES}"))
+                }
+                None if root.join(reference).is_file() => {}
+                None => problems.push(format!(
+                    "{name} {version}: its text `{reference}` is no file of the repository"
+                )),
+            }
+        }
+        listed.insert(
+            (name.to_string(), version.to_string()),
+            (parts[0].to_string(), runtime),
+        );
+    }
+    if count(lines[crates_at], "Crates (") != listed.len() {
+        problems.push(format!(
+            "`{}`, and {} listed",
+            lines[crates_at],
+            listed.len()
+        ));
+    }
+    if count(lines[texts_at], "Texts (") != texts.len() {
+        problems.push(format!("`{}`, and {} headed", lines[texts_at], texts.len()));
+    }
+    for n in texts.difference(&used) {
+        problems.push(format!("text {n}: headed, and no crate points to it"));
+    }
+    for ((name, version), (licence, runtime)) in &want {
+        match listed.get(&(name.clone(), version.clone())) {
+            None => problems.push(format!("{name} {version}: in `nova`, and not in {NOTICES}")),
+            Some((said, marked)) => {
+                if said != licence {
+                    problems.push(format!(
+                        "{name} {version}: {NOTICES} says `{said}`, the table `{licence}`"
+                    ));
+                }
+                if marked != runtime {
+                    problems.push(format!(
+                        "{name} {version}: (runtime) {}, and the table's runtime {}",
+                        if *marked { "marked" } else { "not marked" },
+                        if *runtime { "yes" } else { "no" }
+                    ));
+                }
+            }
+        }
+    }
+    for (name, version) in listed.keys().filter(|key| !want.contains_key(*key)) {
+        problems.push(format!("{name} {version}: in {NOTICES}, and not in `nova`"));
+    }
+    assert!(
+        problems.is_empty(),
+        "{NOTICES} differs from {DEPENDENCIES_MD}'s crates in `nova`:\n{}\n{RUN_THE_SCRIPT}",
+        problems.join("\n")
+    );
+}
+
+#[test]
+fn a_licence_is_read_as_spdx_with_the_old_slash() {
+    let allowed: BTreeSet<String> = ["MIT", "ISC", "Apache-2.0 WITH LLVM-exception"]
+        .iter()
+        .map(|s| s.to_string())
+        .collect();
+    let allows = |expr: &str| Licence::read(expr).unwrap().allowed_by(&allowed);
+    assert!(allows("MIT"));
+    assert!(allows("Apache-2.0/MIT"));
+    assert!(allows("Unlicense OR MIT"));
+    assert!(allows("Apache-2.0 WITH LLVM-exception"));
+    assert!(allows("(MIT OR Apache-2.0) AND ISC"));
+    assert!(!allows("Apache-2.0"));
+    assert!(!allows("Apache-2.0 AND ISC"));
+    assert!(!allows("MIT AND Unicode-3.0"));
+    assert!(!allows("GPL-3.0-only"));
+    assert_eq!(
+        Licence::read("A OR B AND C"),
+        Ok(Licence::Or(
+            Box::new(Licence::Id("A".into())),
+            Box::new(Licence::And(
+                Box::new(Licence::Id("B".into())),
+                Box::new(Licence::Id("C".into()))
+            ))
+        ))
+    );
+    for bad in [
+        "",
+        "MIT OR",
+        "(MIT",
+        "MIT)",
+        "MIT WITH",
+        "AND MIT",
+        "MIT Apache-2.0",
+    ] {
+        assert!(Licence::read(bad).is_err(), "`{bad}` read");
+    }
+}
+
 /// The kinds, lines and test flags `scan` finds in `src`.
 fn marks(src: &str) -> Vec<(&'static str, usize, bool)> {
     let found = scan("snippet.rs", src).unwrap_or_else(|e| panic!("{e}"));
````

- [ ] **Step 2: Their failure.** Each a command of its own:

  ```sh
  dfchk "Task 3 Step 2, before the build"
  cargo build --locked --workspace
  cargo test --locked --workspace --no-run > "$P/exec66/t3-fail.txt" 2>&1; echo "exit $?"; grep -c '^warning\|^error' "$P/exec66/t3-fail.txt"
  cleantmp; dfchk "Task 3 Step 2, before the two targets"
  S --test security --test install_scripts > "$P/exec66/t3-red.txt" 2>&1; echo "exit $?"
  grep '^test result\|^test .* FAILED$' "$P/exec66/t3-red.txt"
  grep -c '^copy THIRD-PARTY-NOTICES, a release file: No such file or directory (os error 2)$' "$P/exec66/t3-red.txt"
  grep -o 'panicked at [^ ]*' "$P/exec66/t3-red.txt" | LC_ALL=C sort | uniq -c
  grep -o "release.yml's pack step copies .*: keep them the same" "$P/exec66/t3-red.txt"
  grep -A1 'panicked at crates/nova-cli/tests/security.rs' "$P/exec66/t3-red.txt" | grep -v 'panicked at\|^--$' | sed "s|$PWD|<the repository>|" | LC_ALL=C sort | uniq -c
  ```

  Expected: the build `Finished`, no warning; `exit 0` and `0`; `exit 101`;
  `install_scripts`' eight FAILED lines,
  `a_checksum_mismatch_installs_nothing`,
  `a_nova_that_cannot_run_here_replaces_nothing`,
  `an_archive_missing_from_sha256sums_installs_nothing`,
  `install_sh_prints_the_path_line_only_when_the_directory_is_not_on_path`,
  `installs_the_latest_release_found_through_the_redirect`,
  `nova_version_fetches_that_version_and_never_asks_for_latest`,
  `running_it_again_replaces_the_binary` and
  `pack_copies_what_release_yml_packs`, and `test result: FAILED. 2 passed;
  8 failed; 0 ignored; 0 measured; 0 filtered out; finished in ...`;
  `security`'s two, `every_crate_in_nova_is_in_the_notices` and
  `the_dependency_inventory_matches_the_lock`, and `test result: FAILED. 10
  passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in
  ...`, each set's FAILED lines in no fixed order, the order in which the
  tests' threads finish (the split's log and the replay's each have their
  own), so the step checks the two sets and their counts, not the order;
  then `7`; `7 panicked at
  crates/nova-cli/tests/install_scripts.rs:173:33:`, `1 panicked at
  crates/nova-cli/tests/install_scripts.rs:651:5:` and `2 panicked at
  crates/nova-cli/tests/security.rs:29:29:`; the pack test's words,
  `release.yml's pack step copies ["README.md", "LICENSE-MIT",
  "LICENSE-APACHE", "LICENSE-CDLA-PERMISSIVE-2.0"] into each archive, and
  this test's `pack` ["README.md", "LICENSE-MIT", "LICENSE-APACHE",
  "LICENSE-CDLA-PERMISSIVE-2.0", "THIRD-PARTY-NOTICES"]: keep them the
  same`; and `2 <the
  repository>/crates/nova-cli/../../docs/security/dependencies.md: No such
  file or directory (os error 2)`: no notices, no pack line, no page yet,
  as the split's at `1d355187` (`$P/split66/runs/t3-tests/tests.txt`) and
  part 2's (`$P/proto66/p2/red/B1-*.log`). **Pass before the code**
  (decision 69): `a_licence_is_read_as_spdx_with_the_old_slash`, a parser
  over fixed strings in the test file, its red this plan's M3.23 (Task 9);
  Task 2's nine; and `install_scripts`' `the_scripts_are_plain_ascii` and
  `install_sh_on_an_unknown_system_names_cargo_install`, which copy no
  release file. Whether each text in the notices is the crate's own is the
  script's `--check` (M3.14). Any other output: stop, record it in the
  ledger, and ask the main session before going on; a test failing outside
  the task's blocks is decision 86's. The replay printed each line as here,
  each set in its own order, `S --test security --test install_scripts` in
  2.38 s wall (the run first compiling `nova-cli`; `install_scripts`
  `finished in 0.01s`, `security` `0.87s`), and read 18,669 MiB before the
  build and 18,664 before the run. Then `cleantmp`.
- [ ] **Step 3: The code.** `patch_block t3-code` (the block below), then
  `git status --short`. Expected: nothing; ` M
  .github/workflows/release.yml` and the two test files; `??
  .github/scripts/inventory.sh`, `?? deny.toml` and `??
  docs/security/dependencies.md`.

<!-- patch t3-code -->
````diff
diff --git a/.github/scripts/inventory.sh b/.github/scripts/inventory.sh
new file mode 100644
index 00000000..8ac2bee8
--- /dev/null
+++ b/.github/scripts/inventory.sh
@@ -0,0 +1,459 @@
+#!/usr/bin/env bash
+# The dependency inventory (spec
+# docs/superpowers/specs/2026-12-13-phase-6-6-hardening-design.md §3.4,
+# §3.5): every crates.io package of Cargo.lock with its licence and where
+# it goes, and the packages the VS Code extension's .vsix ships, written as
+# docs/security/dependencies.md's tables between their markers; and
+# THIRD-PARTY-NOTICES, the licence texts of the crates linked into the
+# release `nova`. It reads `cargo tree` and `cargo metadata`, which need
+# every package downloaded (`cargo fetch --locked`), and runs from the
+# repository's root: by whoever changes Cargo.lock, and in CI's
+# Dependencies job with --check. crates/nova-cli/tests/security.rs holds
+# what it writes to the lock, deny.toml and package-lock.json, offline.
+#
+# Usage: inventory.sh [--check]
+#   --check  write both to a temporary directory and fail on any difference
+#            from the committed files, line ends aside
+set -euo pipefail
+export LC_ALL=C
+
+check=0
+case "$#:${1:-}" in
+  0:) ;;
+  1:--check) check=1 ;;
+  *)
+    echo "usage: inventory.sh [--check]" >&2
+    exit 2
+    ;;
+esac
+page=docs/security/dependencies.md
+notices=THIRD-PARTY-NOTICES
+crates_io="registry+https://github.com/rust-lang/crates.io-index"
+work=$(mktemp -d)
+trap 'rm -rf "$work"' EXIT
+fail() {
+  echo "inventory: $*" >&2
+  exit 1
+}
+
+# The release's targets, from release.yml's build matrix, so that there is
+# one list.
+targets=()
+while IFS= read -r target; do
+  targets+=("$target")
+done < <(tr -d '\r' < .github/workflows/release.yml | sed -n 's/^ *target: \([A-Za-z0-9_.-]*\)$/\1/p')
+[ "${#targets[@]}" -eq 4 ] || fail "expected release.yml's 4 targets, found ${#targets[@]}"
+
+# JSON, one token a line, each string whole; then, for every element of
+# the root's array or object `top`, its key (an object's) and the scalar
+# fields named, tab-separated, `null` as empty.
+json_fields() { # FILE TOP FIELD...
+  local file=$1 top=$2
+  shift 2
+  grep -oE '"([^"\\]|\\.)*"|[][{}:,]|-?[0-9][0-9.eE+-]*|true|false|null' "$file" |
+    awk -v top="$top" -v fields="$*" '
+      function unq(s) {
+        if (s == "null") return ""
+        if (s !~ /^"/) return s
+        s = substr(s, 2, length(s) - 2)
+        gsub(/\\"/, "\"", s); gsub(/\\\//, "/", s); gsub(/\\\\/, "\\", s)
+        return s
+      }
+      BEGIN { nf = split(fields, want, " ") }
+      $0 == ":" { next }
+      $0 == "," { if (kind[d] == "{") wantkey[d] = 1; next }
+      $0 == "{" || $0 == "[" {
+        d++; kind[d] = $0; wantkey[d] = ($0 == "{"); key[d] = ""
+        if (d == 3 && key[1] == top) { inside = 1; split("", val) }
+        next
+      }
+      $0 == "}" || $0 == "]" {
+        if (d == 3 && inside) {
+          line = key[2]
+          for (i = 1; i <= nf; i++) line = line "\t" val[want[i]]
+          print line
+          inside = 0
+        }
+        d--; next
+      }
+      kind[d] == "{" && wantkey[d] { key[d] = unq($0); wantkey[d] = 0; next }
+      d == 3 && inside { val[key[3]] = unq($0) }'
+}
+
+# Every package: name, version, source, licence, licence file, manifest,
+# repository.
+cargo metadata --locked --format-version 1 > "$work/metadata.json"
+json_fields "$work/metadata.json" packages \
+  name version source license license_file manifest_path repository |
+  cut -f 2- > "$work/packages.tsv"
+
+# The packages a `cargo tree` reaches, as `name version`.
+reach() { # SET ARGS...
+  local set=$1
+  shift
+  cargo tree --locked --prefix none -f '{p}' "$@" |
+    awk -v set="$set" 'NF >= 2 { print set, $1, substr($2, 2) }'
+}
+{
+  for target in "${targets[@]}"; do
+    reach nova -p nova-cli -e normal,no-proc-macro --target "$target"
+    reach runtime -p nova-runtime -e normal,no-proc-macro --target "$target"
+    reach build -p nova-cli -e normal,build --target "$target"
+  done
+  reach playground -p nova-playground -e normal,no-proc-macro --target wasm32-unknown-unknown
+  reach other --workspace -e normal,build --target all
+  reach dev --workspace -e normal,build,dev --target all
+} > "$work/reached.txt"
+
+# One row for each crates.io package: crate, version, licence, where (the
+# first of nova, build, other, dev that reaches it, else none), runtime,
+# playground, directory, repository, licence file, "-" for none; sorted by
+# crate, then version.
+awk -F '\t' -v crates_io="$crates_io" '
+  function or_none(s) { return s == "" ? "-" : s }
+  FNR == NR { split($0, w, " "); in_set[w[1], w[2] " " w[3]] = 1; next }
+  $3 != crates_io {
+    if ($3 != "") { print "inventory: " $1 " " $2 " is from " $3 ", not crates.io" > "/dev/stderr"; bad = 1 }
+    next
+  }
+  {
+    k = $1 " " $2
+    where = "none"
+    if ((("nova", k) in in_set)) where = "nova"
+    else if ((("build", k) in in_set)) where = "build"
+    else if ((("other", k) in in_set)) where = "other"
+    else if ((("dev", k) in in_set)) where = "dev"
+    dir = $6; sub(/[\/\\]Cargo\.toml$/, "", dir)
+    print $1 "\t" $2 "\t" or_none($4) "\t" where "\t" ((("runtime", k) in in_set) ? "yes" : "no") "\t" \
+      ((("playground", k) in in_set) ? "yes" : "no") "\t" dir "\t" or_none($7) "\t" or_none($5)
+  }
+  END { if (bad) exit 1 }' "$work/reached.txt" "$work/packages.tsv" |
+  sort -t "$(printf '\t')" -k1,1 -k2,2 > "$work/rows.tsv"
+[ -s "$work/rows.tsv" ] || fail "no crates.io package found"
+if grep -q '|' "$work/rows.tsv"; then
+  fail "a package's field holds '|', which a table cannot"
+fi
+
+# The page's generated parts, each between its marker and `<!-- end -->`.
+{
+  awk -F '\t' '
+    { n[$4]++; all++; if ($5 == "yes") rt++; if ($6 == "yes") pg++ }
+    END {
+      print "<!-- inventory: where -->"
+      print "| where | crates | what it is |"
+      print "|---|---|---|"
+      print "| `nova` | " (n["nova"] + 0) " | linked into the release `nova` on one of its four targets |"
+      print "| `runtime` | " (rt + 0) " | of those, also in the runtime archive, so in every native program `nova` builds |"
+      print "| `playground` | " (pg + 0) " | in the wasm of the playground |"
+      print "| `build` | " (n["build"] + 0) " | at the build time of `nova` alone: proc macros, their dependencies, and the dependencies of build scripts |"
+      print "| `other` | " (n["other"] + 0) " | normal or build dependencies of the other members, or of other targets |"
+      print "| `dev` | " (n["dev"] + 0) " | tests, benches and examples alone |"
+      print "| `none` | " (n["none"] + 0) " | in the lock, reached by no build here |"
+      print "| all | " all " | every crates.io package of `Cargo.lock` |"
+      print "<!-- end -->"
+    }' "$work/rows.tsv"
+  echo "<!-- inventory: licences -->"
+  echo "| licence | crates | in \`nova\` |"
+  echo "|---|---|---|"
+  awk -F '\t' '{ n[$3]++; if ($4 == "nova") v[$3]++; all++; nova += ($4 == "nova") }
+    END {
+      for (l in n) printf "%d\t%s\t%d\n", n[l], l, v[l]
+      printf "-1\tall\t%d\t%d\n", all, nova
+    }' "$work/rows.tsv" |
+    sort -t "$(printf '\t')" -k1,1nr -k2,2 |
+    awk -F '\t' '$1 == -1 { print "| all | " $3 " | " $4 " |"; next } { print "| " $2 " | " $1 " | " $3 " |" }'
+  echo "<!-- end -->"
+  echo "<!-- inventory: crates -->"
+  echo "| crate | version | licence | where | runtime | playground |"
+  echo "|---|---|---|---|---|---|"
+  awk -F '\t' '{ print "| " $1 " | " $2 " | " $3 " | " $4 " | " $5 " | " $6 " |" }' "$work/rows.tsv"
+  echo "<!-- end -->"
+  echo "<!-- inventory: npm -->"
+  echo "| package | version | licence |"
+  echo "|---|---|---|"
+  json_fields tools/vscode-nova/package-lock.json packages version license dev |
+    awk -F '\t' '$1 != "" && $4 != "true" { name = $1; sub(/.*node_modules\//, "", name); print name "\t" $2 "\t" $3 }' |
+    sort -t "$(printf '\t')" -k1,1 -k2,2 |
+    awk -F '\t' '{ print "| " $1 " | " $2 " | " $3 " |" }'
+  echo "<!-- end -->"
+} > "$work/sections.md"
+[ -f "$page" ] || fail "no $page"
+mkdir "$work/out"
+tr -d '\r' < "$page" | awk '
+  FNR == NR {
+    if ($0 ~ /^<!-- inventory: .* -->$/) { cur = $0; have[cur] = 1; body[cur] = ""; next }
+    if ($0 != "<!-- end -->") body[cur] = body[cur] $0 "\n"
+    next
+  }
+  skip && $0 == "<!-- end -->" { skip = 0; print; next }
+  skip { next }
+  $0 in have { print; printf "%s", body[$0]; done[$0] = 1; skip = 1; next }
+  { print }
+  END {
+    if (skip) { print "inventory: no <!-- end --> after a marker" > "/dev/stderr"; exit 1 }
+    for (m in have) if (!(m in done)) { print "inventory: the page has no " m > "/dev/stderr"; exit 1 }
+  }' "$work/sections.md" - > "$work/out/dependencies.md"
+
+# The licence files of each crate in `nova`: name, version, file, and the
+# digest of its text, line ends normalised; each text kept once.
+digest() {
+  if command -v sha256sum > /dev/null 2>&1; then
+    sha256sum | cut -d ' ' -f 1
+  else
+    shasum -a 256 | cut -d ' ' -f 1
+  fi
+}
+mkdir "$work/texts"
+text_of() { # FILE: print its digest, keeping its text
+  local h
+  tr -d '\r' < "$1" > "$work/text"
+  # A text that does not end its last line gets a line end.
+  if [ -s "$work/text" ] && [ -n "$(tail -c 1 "$work/text")" ]; then
+    echo >> "$work/text"
+  fi
+  h=$(digest < "$work/text")
+  [ -f "$work/texts/$h" ] || cp "$work/text" "$work/texts/$h"
+  echo "$h"
+}
+own=$(text_of LICENSE-CDLA-PERMISSIVE-2.0)
+while IFS="$(printf '\t')" read -r name version licence where runtime playground dir repository license_file; do
+  [ "$where" = nova ] || continue
+  if [ "$license_file" != - ]; then
+    printf '%s %s\t%s\t%s\n' "$name" "$version" "${license_file##*/}" "$(text_of "$dir/$license_file")"
+    continue
+  fi
+  for file in "$dir"/*; do
+    [ -f "$file" ] || continue
+    base=${file##*/}
+    case "$(printf '%s' "$base" | tr 'a-z' 'A-Z')" in
+      LICENSE* | LICENCE* | COPYING* | NOTICE* | UNLICENSE*) ;;
+      *) continue ;;
+    esac
+    printf '%s %s\t%s\t%s\n' "$name" "$version" "$base" "$(text_of "$file")"
+  done
+done < "$work/rows.tsv" > "$work/files.tsv"
+
+# Which texts each crate takes (R7): under OR, the term whose licences the
+# crate ships files for, the first of MIT, Apache-2.0, then deny.toml's
+# allow-list's order; under AND, each; a file named for the licence where a
+# crate ships several, else its files named for none; every NOTICE file
+# always. A crate that ships no text for a licence takes the text the
+# other crates here most often ship for it, named; a crate with neither
+# stops the script. The notices are printed with `@text DIGEST` where each
+# text goes.
+awk -F '\t' -v own="$own" '
+  function pref(id) {
+    if (id == "MIT") return 1
+    if (id == "Apache-2.0") return 2
+    if (id == "Apache-2.0 WITH LLVM-exception") return 3
+    if (id == "ISC") return 4
+    if (id == "BSD-2-Clause") return 5
+    if (id == "BSD-3-Clause") return 6
+    if (id == "CDLA-Permissive-2.0") return 7
+    if (id == "Unicode-3.0") return 8
+    return 100
+  }
+  # An SPDX expression, `/` read as OR, as terms joined by "|", each its
+  # licences joined by "&".
+  function dnf(s,   e) {
+    gsub(/\//, " OR ", s); gsub(/\(/, " ( ", s); gsub(/\)/, " ) ", s)
+    ntok = split(s, tok, " "); pos = 1
+    e = p_or()
+    if (pos <= ntok || e == "") { print "inventory: cannot read the licence " s > "/dev/stderr"; exit 1 }
+    return e
+  }
+  function p_or(   a) {
+    a = p_and()
+    while (pos <= ntok && tok[pos] == "OR") { pos++; a = a "|" p_and() }
+    return a
+  }
+  function p_and(   a, b, i, j, na, nb, ta, tb, r) {
+    a = p_one()
+    while (pos <= ntok && tok[pos] == "AND") {
+      pos++; b = p_one(); r = ""
+      na = split(a, ta, "|"); nb = split(b, tb, "|")
+      for (i = 1; i <= na; i++) for (j = 1; j <= nb; j++) r = r (r == "" ? "" : "|") ta[i] "&" tb[j]
+      a = r
+    }
+    return a
+  }
+  function p_one(   a) {
+    if (tok[pos] == "(") { pos++; a = p_or(); if (tok[pos] != ")") return ""; pos++; return a }
+    if (pos > ntok || tok[pos] ~ /^(AND|OR|WITH|\))$/) return ""
+    a = tok[pos++]
+    if (pos < ntok && tok[pos] == "WITH") { a = a " WITH " tok[pos + 1]; pos += 2 }
+    return a
+  }
+  # The word a licence file is named by: LICENSE-MIT by MIT.
+  function key(id,   k) {
+    if (id ~ /^Apache-2\.0/) return "APACHE"
+    if (id ~ /^BSD-/) return "BSD"
+    if (id ~ /^CDLA-/) return "CDLA"
+    if (id ~ /^Unicode-/) return "UNICODE"
+    k = toupper(id); sub(/-.*/, "", k)
+    return k
+  }
+  # A file by its name: "notice", the key it is named by, or "" for none.
+  function kind(base,   u, n, t, i) {
+    u = toupper(base); gsub(/[^A-Z0-9]+/, " ", u); n = split(u, t, " ")
+    for (i = 1; i <= n; i++) if (t[i] == "NOTICE") return "notice"
+    for (i = 1; i <= n; i++) if (t[i] in known) return t[i]
+    return ""
+  }
+  function ships(c, id,   i) {
+    for (i = 1; i <= nfile[c]; i++) if (fkind[c, i] == key(id) || fkind[c, i] == "") return 1
+    return 0
+  }
+  function choose(c,   terms, n, i, ids, m, j, worst, rank, best, bestrank) {
+    n = split(dnf(lic[c]), terms, "|"); bestrank = 1e9
+    for (i = 1; i <= n; i++) {
+      m = split(terms[i], ids, "&"); worst = 0
+      for (j = 1; j <= m; j++) {
+        rank = pref(ids[j]) + (ships(c, ids[j]) ? 0 : 1000)
+        if (rank > worst) worst = rank
+      }
+      if (worst < bestrank) { bestrank = worst; best = terms[i] }
+    }
+    return best
+  }
+  function take(c, h, why) {
+    if ((c, h) in took) { if (index(", " tlabel[c, h] ", ", ", " why ", ") == 0) tlabel[c, h] = tlabel[c, h] ", " why; return }
+    took[c, h] = 1; ntake[c]++; tdig[c, ntake[c]] = h; tlabel[c, h] = why
+  }
+  function wrap(s, width,   out, line, n, w, i) {
+    n = split(s, w, " "); line = ""; out = ""
+    for (i = 1; i <= n; i++) {
+      if (line != "" && length(line) + 1 + length(w[i]) > width) { out = out line "\n"; line = "    " w[i] }
+      else line = (line == "" ? w[i] : line " " w[i])
+    }
+    return out line
+  }
+  BEGIN {
+    split("MIT APACHE ISC BSD 0BSD ZLIB UNLICENSE CDLA UNICODE BSL LGPL GPL MPL", k, " ")
+    for (i in k) known[k[i]] = 1
+    split("MIT APACHE ISC ZLIB UNLICENSE 0BSD", k, " ")
+    split("MIT Apache-2.0 ISC Zlib Unlicense 0BSD", v, " ")
+    for (i in k) canon[k[i]] = v[i]
+  }
+  FNR == NR {
+    i = ++nfile[$1]; fname[$1, i] = $2; fhash[$1, i] = $3; fkind[$1, i] = kind($2)
+    next
+  }
+  $4 == "nova" {
+    c = $1 " " $2; order[++nc] = c; lic[c] = $3; rt[c] = $5; repo[c] = ($8 == "-" ? "no repository given" : $8)
+  }
+  END {
+    # The texts each licence is shipped as, for a crate that ships none:
+    # files named for it, and the files of crates under it alone.
+    for (ci = 1; ci <= nc; ci++) {
+      c = order[ci]
+      for (i = 1; i <= nfile[c]; i++) {
+        f = fkind[c, i]; l = ""
+        if (f in canon) l = canon[f]
+        else if (f == "" && dnf(lic[c]) == lic[c]) l = lic[c]
+        if (l == "" || (l, fhash[c, i], c) in pooled) continue
+        pooled[l, fhash[c, i], c] = 1; count[l, fhash[c, i]]++
+        if (!((l, fhash[c, i]) in first)) { first[l, fhash[c, i]] = ci; firstc[l, fhash[c, i]] = c }
+      }
+    }
+    for (ci = 1; ci <= nc; ci++) {
+      c = order[ci]; m = split(choose(c), ids, "&")
+      for (j = 1; j <= m; j++) {
+        id = ids[j]; got = 0
+        for (i = 1; i <= nfile[c]; i++) if (fkind[c, i] == key(id)) { take(c, fhash[c, i], id); got = 1 }
+        if (!got) for (i = 1; i <= nfile[c]; i++) if (fkind[c, i] == "") { take(c, fhash[c, i], id); got = 1 }
+        if (got) continue
+        best = ""; bestn = 0; besti = 0
+        for (pk in count) {
+          split(pk, p, SUBSEP)
+          if (p[1] != id) continue
+          if (count[pk] > bestn || (count[pk] == bestn && first[pk] < besti)) { best = p[2]; bestn = count[pk]; besti = first[pk] }
+        }
+        if (best == "") {
+          print "inventory: " c " ships no licence file, and no crate here ships a " id " text: it needs an entry by hand, which the user approves" > "/dev/stderr"
+          exit 1
+        }
+        take(c, best, id)
+        note[c] = (note[c] == "" ? "" : note[c] "; ") "no licence file in the package: the " id " text as " firstc[id, best] " ships it"
+      }
+      for (i = 1; i <= nfile[c]; i++) if (fkind[c, i] == "notice") take(c, fhash[c, i], "notice")
+    }
+    for (ci = 1; ci <= nc; ci++) {
+      c = order[ci]; refs = ""
+      for (j = 1; j <= ntake[c]; j++) {
+        h = tdig[c, j]
+        if (h == own) { refs = refs (refs == "" ? "" : ", ") "LICENSE-CDLA-PERMISSIVE-2.0"; continue }
+        if (!(h in num)) { num[h] = ++nt; dig[nt] = h }
+        nls = split(tlabel[c, h], ls, ", ")
+        for (x = 1; x <= nls; x++) if (index(", " label[h] ", ", ", " ls[x] ", ") == 0) label[h] = (label[h] == "" ? "" : label[h] ", ") ls[x]
+        covers[h] = (covers[h] == "" ? "" : covers[h] ", ") c
+        refs = refs (refs == "" ? "" : ", ") "text " num[h]
+      }
+      line[ci] = "- " c (rt[c] == "yes" ? " (runtime)" : "") ": " lic[c] "; " repo[c] "; " refs (note[c] == "" ? "" : "; " note[c])
+    }
+    print "Crates (" nc ")"
+    print ""
+    for (ci = 1; ci <= nc; ci++) print line[ci]
+    print ""
+    print "Texts (" nt ")"
+    for (t = 1; t <= nt; t++) {
+      h = dig[t]
+      print ""
+      print "================================================================================"
+      print "Text " t ": " label[h]
+      print wrap("For " covers[h] ".", 80)
+      print "================================================================================"
+      print ""
+      print "@text " h
+    }
+  }' "$work/files.tsv" "$work/rows.tsv" > "$work/notices.plan"
+
+{
+  cat << 'EOF'
+THIRD-PARTY-NOTICES
+
+The `nova` in this archive is built from Nova's own code, under
+LICENSE-MIT and LICENSE-APACHE beside this file, and from the third-party
+crates below, each under its own licence. Those marked "(runtime)" are also
+in the runtime that `nova` links into every native program it builds.
+
+This file is made by .github/scripts/inventory.sh from Cargo.lock and each
+crate's own licence files (spec
+docs/superpowers/specs/2026-12-13-phase-6-6-hardening-design.md §3.5); do
+not edit it by hand. Each crate is listed with its version, its licence
+expression, its repository and the texts that apply: under OR, the text of
+the first of MIT, Apache-2.0 and the others that it offers and ships a file
+for; under AND, each; any NOTICE file it ships; and, for a crate that
+ships no licence file, the text the other crates here most often ship for
+its licence, named. Identical texts are written once, headed by the crates
+they cover. The CDLA-Permissive-2.0 agreement of webpki-roots' root
+certificates is LICENSE-CDLA-PERMISSIVE-2.0, beside this file, named here
+and not repeated.
+
+EOF
+  while IFS= read -r plan; do
+    case "$plan" in
+      "@text "*) cat "$work/texts/${plan#@text }" ;;
+      *) printf '%s\n' "$plan" ;;
+    esac
+  done < "$work/notices.plan"
+} > "$work/out/$notices"
+
+if [ "$check" -eq 1 ]; then
+  status=0
+  for file in "$page" "$notices"; do
+    if ! tr -d '\r' < "$file" | cmp -s - "$work/out/${file##*/}"; then
+      echo "inventory: $file differs from what the lock gives:" >&2
+      tr -d '\r' < "$file" | diff -u - "$work/out/${file##*/}" | head -n 40 >&2 || true
+      status=1
+    fi
+  done
+  if [ "$status" -ne 0 ]; then
+    fail "run .github/scripts/inventory.sh and commit what it writes"
+  fi
+  echo "inventory: $page and $notices match the lock"
+else
+  cp "$work/out/dependencies.md" "$page"
+  cp "$work/out/$notices" "$notices"
+  echo "inventory: wrote $page and $notices"
+fi
diff --git a/.github/workflows/release.yml b/.github/workflows/release.yml
index 07f8d653..ecc65a1a 100644
--- a/.github/workflows/release.yml
+++ b/.github/workflows/release.yml
@@ -104,8 +104,13 @@ jobs:
           # LICENSE-CDLA-PERMISSIVE-2.0: nova, and every program it builds
           # that reaches the HTTP client, carry Mozilla's root certificates
           # from webpki-roots, whose agreement asks that its text go with
-          # the data (ADR 0068).
-          cp README.md LICENSE-MIT LICENSE-APACHE LICENSE-CDLA-PERMISSIVE-2.0 "dist/$name/"
+          # the data (ADR 0068). THIRD-PARTY-NOTICES: the licence texts of
+          # the crates linked into nova and its runtime, which
+          # .github/scripts/inventory.sh writes (spec
+          # docs/superpowers/specs/2026-12-13-phase-6-6-hardening-design.md
+          # §3.5). crates/nova-cli/tests/install_scripts.rs's `pack` copies
+          # the same files.
+          cp README.md LICENSE-MIT LICENSE-APACHE LICENSE-CDLA-PERMISSIVE-2.0 THIRD-PARTY-NOTICES "dist/$name/"
           if [ "${{ runner.os }}" = "Windows" ]; then
             cp "target/${{ matrix.target }}/release/nova.exe" "dist/$name/"
             (cd dist && 7z a -tzip "$name.zip" "$name" > /dev/null)
diff --git a/deny.toml b/deny.toml
new file mode 100644
index 00000000..0682e308
--- /dev/null
+++ b/deny.toml
@@ -0,0 +1,58 @@
+# cargo-deny's checks (ADR 0069; spec
+# docs/superpowers/specs/2026-12-13-phase-6-6-hardening-design.md §3.6),
+# written for the version CI pins, 0.22.3: licences, bans and sources on
+# every pull request; advisories daily, on a change to Cargo.lock or this
+# file, and before each release, which they gate (K14).
+
+[graph]
+# Every target and every feature: the lock's every package, as
+# docs/security/dependencies.md lists them, whatever builds it.
+all-features = true
+
+[advisories]
+# The RustSec database, fetched by the job that checks (K14).
+db-urls = ["https://github.com/rustsec/advisory-db"]
+# Each advisory fails until the user decides on it (K13): an update, which
+# changes Cargo.lock, or an entry below with the user's reason.
+yanked = "deny"
+unmaintained = "all"
+ignore = [
+    { id = "RUSTSEC-2020-0168", reason = "mach 0.3.2 is unmaintained: a notice, with no vulnerability; it reaches the build on macOS alone, through cranelift-jit's region, and has no safe upgrade; the user ruled to ignore it in 6.6 (K28)" },
+]
+
+[licenses]
+# Six code licences, allowed to any crate, since each linked crate's text
+# reaches THIRD-PARTY-NOTICES whatever its licence (R8). An expression with
+# OR passes when one of its licences is allowed.
+allow = [
+    "MIT",
+    "Apache-2.0",
+    "Apache-2.0 WITH LLVM-exception",
+    "ISC",
+    "BSD-2-Clause",
+    "BSD-3-Clause",
+]
+confidence-threshold = 0.93
+# Each for one crate, so a new crate under either fails the check:
+# webpki-roots' CDLA-Permissive-2.0 is a data agreement, whose text ships
+# beside the data as LICENSE-CDLA-PERMISSIVE-2.0 (ADR 0068); unicode-ident's
+# Unicode-3.0 covers the Unicode tables it carries, and it is a dependency
+# of the proc macros, used at build time and never shipped.
+exceptions = [
+    { crate = "webpki-roots", allow = ["CDLA-Permissive-2.0"] },
+    { crate = "unicode-ident", allow = ["Unicode-3.0"] },
+]
+
+[bans]
+# Two versions of one crate warn, printed on every run, failing none (K16).
+multiple-versions = "warn"
+# No wildcard requirement, but the path-only dev-dependencies, which
+# `cargo package` strips (R8).
+wildcards = "deny"
+allow-wildcard-paths = true
+
+[sources]
+# crates.io alone: another registry, or a git source, fails.
+unknown-registry = "deny"
+unknown-git = "deny"
+allow-registry = ["https://github.com/rust-lang/crates.io-index"]
diff --git a/docs/security/dependencies.md b/docs/security/dependencies.md
new file mode 100644
index 00000000..48642f81
--- /dev/null
+++ b/docs/security/dependencies.md
@@ -0,0 +1,348 @@
+# The dependency inventory
+
+Every package `Cargo.lock` takes from crates.io, with its licence and where
+it goes, and the npm packages the VS Code extension's `.vsix` ships, as of
+2026-12-14. `crates/nova-cli/tests/security.rs` holds the tables below:
+`the_dependency_inventory_matches_the_lock` checks that the crates table
+lists each crates.io package of `Cargo.lock` once and nothing else, that
+the lock has no other source, that `deny.toml` allows each licence, that
+the npm table is what `tools/vscode-nova/package-lock.json` ships, and that
+the summaries count the tables; `every_crate_in_nova_is_in_the_notices`
+holds `THIRD-PARTY-NOTICES` to the crates in `nova`. Where each package
+goes needs `cargo tree`, so every package downloaded, which a test may not
+assume: CI's Dependencies job holds it, by `.github/scripts/inventory.sh
+--check`.
+
+## How to update
+
+`.github/scripts/inventory.sh`, run from the repository's root with every
+package downloaded (`cargo fetch --locked`), writes the tables below
+between their markers, and `THIRD-PARTY-NOTICES`. Run it after any change
+to `Cargo.lock` and commit what it writes. A licence or a source that
+`deny.toml` does not allow is the user's to allow.
+
+## Where each package goes
+
+`where` is the first of these that reaches a package, each by `cargo tree
+--locked`:
+- `nova`: `-p nova-cli -e normal,no-proc-macro` on one of the release's
+  four targets, the build matrix of `.github/workflows/release.yml`: linked
+  into the release `nova`;
+- `build`: `-p nova-cli -e normal,build` on those targets: proc macros,
+  their dependencies and the dependencies of build scripts;
+- `other`: `--workspace -e normal,build --target all`: the other members'
+  dependencies, and other targets';
+- `dev`: `--workspace -e normal,build,dev --target all`: tests, benches and
+  examples;
+- `none`: in the lock, and reached by none of these.
+
+`runtime` is `yes` where `-p nova-runtime -e normal,no-proc-macro` reaches
+the package on one of the four targets: the runtime archive, which `nova`
+links into every native program it builds. `playground` is `yes` where `-p
+nova-playground -e normal,no-proc-macro --target wasm32-unknown-unknown`
+reaches it: the playground's wasm.
+
+<!-- inventory: where -->
+| where | crates | what it is |
+|---|---|---|
+| `nova` | 125 | linked into the release `nova` on one of its four targets |
+| `runtime` | 27 | of those, also in the runtime archive, so in every native program `nova` builds |
+| `playground` | 21 | in the wasm of the playground |
+| `build` | 18 | at the build time of `nova` alone: proc macros, their dependencies, and the dependencies of build scripts |
+| `other` | 11 | normal or build dependencies of the other members, or of other targets |
+| `dev` | 74 | tests, benches and examples alone |
+| `none` | 3 | in the lock, reached by no build here |
+| all | 231 | every crates.io package of `Cargo.lock` |
+<!-- end -->
+
+## Licences
+
+Each manifest's expression as written, and how many packages, and of them
+how many in `nova`, take it. `deny.toml` allows six licences to any crate
+and two to one crate each; an expression with `OR`, or the old `/`, passes
+when one of its licences is allowed.
+
+<!-- inventory: licences -->
+| licence | crates | in `nova` |
+|---|---|---|
+| MIT OR Apache-2.0 | 125 | 67 |
+| MIT | 31 | 19 |
+| Apache-2.0 WITH LLVM-exception | 16 | 14 |
+| Apache-2.0 OR MIT | 13 | 6 |
+| MIT/Apache-2.0 | 12 | 3 |
+| Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | 7 | 1 |
+| Apache-2.0 | 6 | 1 |
+| Unlicense OR MIT | 4 | 3 |
+| BSD-2-Clause OR Apache-2.0 OR MIT | 2 | 1 |
+| ISC | 2 | 2 |
+| Unlicense/MIT | 2 | 0 |
+| (MIT OR Apache-2.0) AND Unicode-3.0 | 1 | 0 |
+| 0BSD OR MIT OR Apache-2.0 | 1 | 1 |
+| Apache-2.0 / MIT | 1 | 0 |
+| Apache-2.0 AND ISC | 1 | 1 |
+| Apache-2.0 OR ISC OR MIT | 1 | 1 |
+| Apache-2.0/MIT | 1 | 1 |
+| BSD-2-Clause | 1 | 1 |
+| BSD-3-Clause | 1 | 1 |
+| CDLA-Permissive-2.0 | 1 | 1 |
+| MIT OR Apache-2.0 OR LGPL-2.1-or-later | 1 | 0 |
+| MIT OR Zlib OR Apache-2.0 | 1 | 1 |
+| all | 231 | 125 |
+<!-- end -->
+
+## Crates
+
+<!-- inventory: crates -->
+| crate | version | licence | where | runtime | playground |
+|---|---|---|---|---|---|
+| adler2 | 2.0.1 | 0BSD OR MIT OR Apache-2.0 | nova | no | no |
+| ahash | 0.8.12 | MIT OR Apache-2.0 | nova | no | no |
+| aho-corasick | 1.1.5 | Unlicense OR MIT | dev | no | no |
+| anes | 0.1.6 | MIT OR Apache-2.0 | dev | no | no |
+| anstream | 1.0.0 | MIT OR Apache-2.0 | nova | no | no |
+| anstyle | 1.0.14 | MIT OR Apache-2.0 | nova | no | no |
+| anstyle-parse | 1.0.0 | MIT OR Apache-2.0 | nova | no | no |
+| anstyle-query | 1.1.5 | MIT OR Apache-2.0 | nova | no | no |
+| anstyle-wincon | 3.0.11 | MIT OR Apache-2.0 | nova | no | no |
+| anyhow | 1.0.104 | MIT OR Apache-2.0 | nova | yes | yes |
+| arbitrary | 1.4.2 | MIT OR Apache-2.0 | nova | no | no |
+| ariadne | 0.4.1 | MIT | nova | yes | yes |
+| assert_cmd | 2.2.1 | MIT OR Apache-2.0 | dev | no | no |
+| autocfg | 1.5.1 | Apache-2.0 OR MIT | dev | no | no |
+| base64 | 0.22.1 | MIT OR Apache-2.0 | nova | no | no |
+| beef | 0.5.2 | MIT OR Apache-2.0 | build | no | no |
+| bit-set | 0.8.0 | Apache-2.0 OR MIT | dev | no | no |
+| bit-vec | 0.8.0 | Apache-2.0 OR MIT | dev | no | no |
+| bitflags | 1.3.2 | MIT/Apache-2.0 | nova | no | no |
+| bitflags | 2.13.1 | MIT OR Apache-2.0 | nova | no | no |
+| bstr | 1.13.1 | MIT OR Apache-2.0 | dev | no | no |
+| bumpalo | 3.20.3 | MIT OR Apache-2.0 | nova | no | no |
+| bytes | 1.12.1 | MIT | nova | no | no |
+| cast | 0.3.0 | MIT OR Apache-2.0 | dev | no | no |
+| cc | 1.4.3 | MIT OR Apache-2.0 | nova | no | no |
+| cfg-if | 1.0.4 | MIT OR Apache-2.0 | nova | yes | no |
+| ciborium | 0.2.2 | Apache-2.0 | dev | no | no |
+| ciborium-io | 0.2.2 | Apache-2.0 | dev | no | no |
+| ciborium-ll | 0.2.2 | Apache-2.0 | dev | no | no |
+| clap | 4.5.61 | MIT OR Apache-2.0 | nova | no | no |
+| clap_builder | 4.5.61 | MIT OR Apache-2.0 | nova | no | no |
+| clap_derive | 4.5.61 | MIT OR Apache-2.0 | build | no | no |
+| clap_lex | 1.0.1 | MIT OR Apache-2.0 | nova | no | no |
+| codespan-reporting | 0.11.1 | Apache-2.0 | nova | yes | yes |
+| colorchoice | 1.0.5 | MIT OR Apache-2.0 | nova | no | no |
+| console | 0.16.4 | MIT | dev | no | no |
+| cranelift | 0.105.4 | Apache-2.0 WITH LLVM-exception | nova | no | no |
+| cranelift-bforest | 0.105.4 | Apache-2.0 WITH LLVM-exception | nova | no | no |
+| cranelift-codegen | 0.105.4 | Apache-2.0 WITH LLVM-exception | nova | no | no |
+| cranelift-codegen-meta | 0.105.4 | Apache-2.0 WITH LLVM-exception | build | no | no |
+| cranelift-codegen-shared | 0.105.4 | Apache-2.0 WITH LLVM-exception | nova | no | no |
+| cranelift-control | 0.105.4 | Apache-2.0 WITH LLVM-exception | nova | no | no |
+| cranelift-entity | 0.105.4 | Apache-2.0 WITH LLVM-exception | nova | no | no |
+| cranelift-frontend | 0.105.4 | Apache-2.0 WITH LLVM-exception | nova | no | no |
+| cranelift-isle | 0.105.4 | Apache-2.0 WITH LLVM-exception | build | no | no |
+| cranelift-jit | 0.105.4 | Apache-2.0 WITH LLVM-exception | nova | no | no |
+| cranelift-module | 0.105.4 | Apache-2.0 WITH LLVM-exception | nova | no | no |
+| cranelift-native | 0.105.4 | Apache-2.0 WITH LLVM-exception | nova | no | no |
+| cranelift-object | 0.105.4 | Apache-2.0 WITH LLVM-exception | nova | no | no |
+| crc32fast | 1.5.0 | MIT OR Apache-2.0 | nova | no | no |
+| criterion | 0.5.1 | Apache-2.0 OR MIT | dev | no | no |
+| criterion-plot | 0.5.0 | MIT/Apache-2.0 | dev | no | no |
+| crossbeam-channel | 0.5.17 | MIT OR Apache-2.0 | nova | no | no |
+| crossbeam-deque | 0.8.7 | MIT OR Apache-2.0 | dev | no | no |
+| crossbeam-epoch | 0.9.20 | MIT OR Apache-2.0 | dev | no | no |
+| crossbeam-utils | 0.8.22 | MIT OR Apache-2.0 | nova | no | no |
+| crunchy | 0.2.4 | MIT | dev | no | no |
+| difflib | 0.4.0 | MIT | dev | no | no |
+| either | 1.17.0 | MIT OR Apache-2.0 | dev | no | no |
+| encode_unicode | 1.0.0 | Apache-2.0 OR MIT | dev | no | no |
+| equivalent | 1.0.2 | Apache-2.0 OR MIT | nova | no | yes |
+| errno | 0.3.14 | MIT OR Apache-2.0 | dev | no | no |
+| fallible-iterator | 0.3.0 | MIT/Apache-2.0 | none | no | no |
+| fastrand | 2.5.0 | Apache-2.0 OR MIT | dev | no | no |
+| filetime | 0.2.29 | MIT/Apache-2.0 | nova | no | no |
+| find-msvc-tools | 0.1.11 | MIT OR Apache-2.0 | nova | no | no |
+| flate2 | 1.1.10 | MIT OR Apache-2.0 | nova | no | no |
+| fluent-uri | 0.1.4 | MIT | nova | no | no |
+| fnv | 1.0.7 | Apache-2.0 / MIT | build | no | no |
+| futures-core | 0.3.34 | MIT OR Apache-2.0 | dev | no | no |
+| futures-task | 0.3.34 | MIT OR Apache-2.0 | dev | no | no |
+| futures-util | 0.3.34 | MIT OR Apache-2.0 | dev | no | no |
+| getrandom | 0.2.17 | MIT OR Apache-2.0 | nova | yes | no |
+| getrandom | 0.3.4 | MIT OR Apache-2.0 | dev | no | no |
+| gimli | 0.28.1 | MIT OR Apache-2.0 | nova | no | no |
+| half | 2.4.1 | MIT OR Apache-2.0 | dev | no | no |
+| hashbrown | 0.13.2 | MIT OR Apache-2.0 | nova | no | no |
+| hashbrown | 0.14.5 | MIT OR Apache-2.0 | nova | no | no |
+| hashbrown | 0.16.1 | MIT OR Apache-2.0 | nova | no | yes |
+| heck | 0.5.0 | MIT OR Apache-2.0 | build | no | no |
+| hermit-abi | 0.5.2 | MIT OR Apache-2.0 | dev | no | no |
+| http | 1.5.0 | MIT OR Apache-2.0 | nova | no | no |
+| httparse | 1.10.1 | MIT OR Apache-2.0 | nova | yes | no |
+| indexmap | 2.11.4 | Apache-2.0 OR MIT | nova | no | yes |
+| insta | 1.48.0 | Apache-2.0 | dev | no | no |
+| is-terminal | 0.4.17 | MIT | dev | no | no |
+| is_terminal_polyfill | 1.70.2 | MIT OR Apache-2.0 | nova | no | no |
+| itertools | 0.10.5 | MIT/Apache-2.0 | dev | no | no |
+| itoa | 1.0.18 | MIT OR Apache-2.0 | nova | no | no |
+| js-sys | 0.3.104 | MIT OR Apache-2.0 | dev | no | no |
+| lazy_static | 1.5.0 | MIT OR Apache-2.0 | nova | no | no |
+| leb128fmt | 0.1.0 | MIT OR Apache-2.0 | nova | no | yes |
+| libc | 0.2.189 | MIT OR Apache-2.0 | nova | yes | no |
+| linux-raw-sys | 0.12.1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | dev | no | no |
+| log | 0.4.33 | MIT OR Apache-2.0 | nova | no | no |
+| logos | 0.14.4 | MIT OR Apache-2.0 | nova | no | yes |
+| logos-codegen | 0.14.4 | MIT OR Apache-2.0 | build | no | no |
+| logos-derive | 0.14.4 | MIT OR Apache-2.0 | build | no | no |
+| lsp-server | 0.7.8 | MIT OR Apache-2.0 | nova | no | no |
+| lsp-types | 0.97.0 | MIT | nova | no | no |
+| mach | 0.3.2 | BSD-2-Clause | nova | no | no |
+| matchers | 0.2.0 | MIT | nova | no | no |
+| memchr | 2.8.3 | Unlicense OR MIT | nova | no | no |
+| miniz_oxide | 0.9.1 | MIT OR Zlib OR Apache-2.0 | nova | no | no |
+| nu-ansi-term | 0.50.3 | MIT | nova | no | no |
+| num-traits | 0.2.19 | MIT OR Apache-2.0 | dev | no | no |
+| object | 0.32.2 | Apache-2.0 OR MIT | nova | no | no |
+| once_cell | 1.21.4 | MIT OR Apache-2.0 | nova | yes | yes |
+| once_cell_polyfill | 1.70.2 | MIT OR Apache-2.0 | nova | no | no |
+| oorandom | 11.1.5 | MIT | dev | no | no |
+| percent-encoding | 2.3.2 | MIT OR Apache-2.0 | nova | no | no |
+| pin-project-lite | 0.2.19 | Apache-2.0 OR MIT | nova | yes | yes |
+| plotters | 0.3.7 | MIT | dev | no | no |
+| plotters-backend | 0.3.7 | MIT | dev | no | no |
+| plotters-svg | 0.3.7 | MIT | dev | no | no |
+| ppv-lite86 | 0.2.21 | MIT OR Apache-2.0 | dev | no | no |
+| predicates | 3.1.4 | MIT OR Apache-2.0 | dev | no | no |
+| predicates-core | 1.0.10 | MIT OR Apache-2.0 | dev | no | no |
+| predicates-tree | 1.0.13 | MIT OR Apache-2.0 | dev | no | no |
+| proc-macro2 | 1.0.107 | MIT OR Apache-2.0 | build | no | no |
+| proptest | 1.8.0 | MIT OR Apache-2.0 | dev | no | no |
+| pulldown-cmark | 0.13.6 | MIT | nova | no | no |
+| pulldown-cmark-escape | 0.11.0 | MIT | nova | no | no |
+| quick-error | 1.2.3 | MIT/Apache-2.0 | dev | no | no |
+| quote | 1.0.47 | MIT OR Apache-2.0 | build | no | no |
+| r-efi | 5.3.0 | MIT OR Apache-2.0 OR LGPL-2.1-or-later | dev | no | no |
+| rand | 0.9.5 | MIT OR Apache-2.0 | dev | no | no |
+| rand_chacha | 0.9.0 | MIT OR Apache-2.0 | dev | no | no |
+| rand_core | 0.9.5 | MIT OR Apache-2.0 | dev | no | no |
+| rand_xorshift | 0.4.0 | MIT OR Apache-2.0 | dev | no | no |
+| rayon | 1.10.0 | MIT OR Apache-2.0 | dev | no | no |
+| rayon-core | 1.12.1 | MIT OR Apache-2.0 | dev | no | no |
+| regalloc2 | 0.9.3 | Apache-2.0 WITH LLVM-exception | nova | no | no |
+| regex | 1.13.1 | MIT OR Apache-2.0 | dev | no | no |
+| regex-automata | 0.4.18 | MIT OR Apache-2.0 | nova | no | no |
+| regex-syntax | 0.8.11 | MIT OR Apache-2.0 | nova | no | no |
+| region | 2.2.0 | MIT | nova | no | no |
+| ring | 0.17.14 | Apache-2.0 AND ISC | nova | yes | no |
+| ron | 0.12.2 | MIT OR Apache-2.0 | dev | no | no |
+| rustc-hash | 1.1.0 | Apache-2.0/MIT | nova | no | yes |
+| rustix | 1.1.4 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | dev | no | no |
+| rustls | 0.23.47 | Apache-2.0 OR ISC OR MIT | nova | yes | no |
+| rustls-pki-types | 1.15.1 | MIT OR Apache-2.0 | nova | yes | no |
+| rustls-webpki | 0.103.17 | ISC | nova | yes | no |
+| rustversion | 1.0.23 | MIT OR Apache-2.0 | dev | no | no |
+| rusty-fork | 0.3.1 | MIT/Apache-2.0 | dev | no | no |
+| same-file | 1.0.6 | Unlicense/MIT | dev | no | no |
+| semver | 1.0.28 | MIT OR Apache-2.0 | nova | no | no |
+| serde | 1.0.230 | MIT OR Apache-2.0 | nova | yes | yes |
+| serde_core | 1.0.230 | MIT OR Apache-2.0 | nova | yes | yes |
+| serde_derive | 1.0.230 | MIT OR Apache-2.0 | build | no | no |
+| serde_json | 1.0.157 | MIT OR Apache-2.0 | nova | no | no |
+| serde_repr | 0.1.21 | MIT OR Apache-2.0 | build | no | no |
+| sharded-slab | 0.1.7 | MIT | nova | no | no |
+| shlex | 2.0.1 | MIT OR Apache-2.0 | nova | no | no |
+| simd-adler32 | 0.3.10 | MIT | nova | no | no |
+| similar | 2.7.0 | Apache-2.0 | dev | no | no |
+| slab | 0.4.12 | MIT | dev | no | no |
+| slice-group-by | 0.3.1 | MIT | nova | no | no |
+| smallvec | 1.15.2 | MIT OR Apache-2.0 | nova | no | no |
+| smol_str | 0.2.2 | MIT OR Apache-2.0 | nova | no | yes |
+| stable_deref_trait | 1.2.1 | MIT OR Apache-2.0 | none | no | no |
+| strsim | 0.11.1 | MIT | nova | no | no |
+| subtle | 2.6.1 | BSD-3-Clause | nova | yes | no |
+| syn | 2.0.119 | MIT OR Apache-2.0 | build | no | no |
+| syn | 3.0.3 | MIT OR Apache-2.0 | build | no | no |
+| tar | 0.4.46 | MIT OR Apache-2.0 | nova | no | no |
+| target-lexicon | 0.12.16 | Apache-2.0 WITH LLVM-exception | nova | no | no |
+| tempfile | 3.27.0 | MIT OR Apache-2.0 | dev | no | no |
+| termcolor | 1.4.1 | Unlicense OR MIT | nova | yes | yes |
+| termtree | 0.5.1 | MIT | dev | no | no |
+| thiserror | 1.0.69 | MIT OR Apache-2.0 | nova | no | yes |
+| thiserror-impl | 1.0.69 | MIT OR Apache-2.0 | build | no | no |
+| thread_local | 1.1.10 | MIT OR Apache-2.0 | nova | no | no |
+| tinytemplate | 1.2.1 | Apache-2.0 OR MIT | dev | no | no |
+| toml_datetime | 0.6.11 | MIT OR Apache-2.0 | nova | no | no |
+| toml_edit | 0.22.27 | MIT OR Apache-2.0 | nova | no | no |
+| toml_write | 0.1.2 | MIT OR Apache-2.0 | nova | no | no |
+| tracing | 0.1.44 | MIT | nova | yes | yes |
+| tracing-attributes | 0.1.31 | MIT | build | no | no |
+| tracing-core | 0.1.36 | MIT | nova | yes | yes |
+| tracing-log | 0.2.0 | MIT | nova | no | no |
+| tracing-subscriber | 0.3.23 | MIT | nova | no | no |
+| typeid | 1.0.3 | MIT OR Apache-2.0 | dev | no | no |
+| unarray | 0.1.4 | MIT OR Apache-2.0 | dev | no | no |
+| unicase | 2.10.0 | MIT OR Apache-2.0 | nova | no | no |
+| unicode-ident | 1.0.24 | (MIT OR Apache-2.0) AND Unicode-3.0 | build | no | no |
+| unicode-width | 0.1.14 | MIT OR Apache-2.0 | nova | yes | yes |
+| untrusted | 0.9.0 | ISC | nova | yes | no |
+| ureq | 3.2.1 | MIT OR Apache-2.0 | nova | no | no |
+| ureq-proto | 0.5.3 | MIT OR Apache-2.0 | nova | no | no |
+| utf8-zero | 0.8.1 | MIT OR Apache-2.0 | nova | no | no |
+| utf8parse | 0.2.2 | Apache-2.0 OR MIT | nova | no | no |
+| valuable | 0.1.1 | MIT | none | no | no |
+| version_check | 0.9.5 | MIT/Apache-2.0 | build | no | no |
+| wait-timeout | 0.2.1 | MIT/Apache-2.0 | dev | no | no |
+| walkdir | 2.5.0 | Unlicense/MIT | dev | no | no |
+| wasi | 0.11.1+wasi-snapshot-preview1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | other | no | no |
+| wasip2 | 1.0.4+wasi-0.2.12 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | dev | no | no |
+| wasm-bindgen | 0.2.127 | MIT OR Apache-2.0 | dev | no | no |
+| wasm-bindgen-macro | 0.2.127 | MIT OR Apache-2.0 | dev | no | no |
+| wasm-bindgen-macro-support | 0.2.127 | MIT OR Apache-2.0 | dev | no | no |
+| wasm-bindgen-shared | 0.2.127 | MIT OR Apache-2.0 | dev | no | no |
+| wasm-encoder | 0.243.0 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | nova | no | yes |
+| wasmparser | 0.243.0 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | dev | no | no |
+| wasmtime-jit-icache-coherence | 18.0.4 | Apache-2.0 WITH LLVM-exception | nova | no | no |
+| web-sys | 0.3.104 | MIT OR Apache-2.0 | dev | no | no |
+| webpki-roots | 1.0.12 | CDLA-Permissive-2.0 | nova | yes | no |
+| winapi | 0.3.9 | MIT/Apache-2.0 | nova | no | no |
+| winapi-i686-pc-windows-gnu | 0.4.0 | MIT/Apache-2.0 | other | no | no |
+| winapi-util | 0.1.11 | Unlicense OR MIT | nova | yes | no |
+| winapi-x86_64-pc-windows-gnu | 0.4.0 | MIT/Apache-2.0 | other | no | no |
+| windows-link | 0.2.1 | MIT OR Apache-2.0 | nova | yes | no |
+| windows-sys | 0.52.0 | MIT OR Apache-2.0 | nova | no | no |
+| windows-sys | 0.61.2 | MIT OR Apache-2.0 | nova | yes | no |
+| windows-targets | 0.52.6 | MIT OR Apache-2.0 | nova | no | no |
+| windows_aarch64_gnullvm | 0.52.6 | MIT OR Apache-2.0 | other | no | no |
+| windows_aarch64_msvc | 0.52.6 | MIT OR Apache-2.0 | other | no | no |
+| windows_i686_gnu | 0.52.6 | MIT OR Apache-2.0 | other | no | no |
+| windows_i686_gnullvm | 0.52.6 | MIT OR Apache-2.0 | other | no | no |
+| windows_i686_msvc | 0.52.6 | MIT OR Apache-2.0 | other | no | no |
+| windows_x86_64_gnu | 0.52.6 | MIT OR Apache-2.0 | other | no | no |
+| windows_x86_64_gnullvm | 0.52.6 | MIT OR Apache-2.0 | other | no | no |
+| windows_x86_64_msvc | 0.52.6 | MIT OR Apache-2.0 | nova | no | no |
+| winnow | 0.7.15 | MIT | nova | no | no |
+| wit-bindgen | 0.57.1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | dev | no | no |
+| yansi | 1.0.1 | MIT OR Apache-2.0 | nova | yes | yes |
+| zerocopy | 0.8.56 | BSD-2-Clause OR Apache-2.0 OR MIT | nova | no | no |
+| zerocopy-derive | 0.8.56 | BSD-2-Clause OR Apache-2.0 OR MIT | other | no | no |
+| zeroize | 1.8.2 | Apache-2.0 OR MIT | nova | yes | no |
+| zmij | 1.0.23 | MIT | nova | no | no |
+<!-- end -->
+
+## npm packages in the `.vsix`
+
+`tools/vscode-nova/package-lock.json`'s packages but those marked `dev`:
+what the extension's `.vsix` ships.
+
+<!-- inventory: npm -->
+| package | version | licence |
+|---|---|---|
+| balanced-match | 4.0.4 | MIT |
+| brace-expansion | 5.0.12 | MIT |
+| minimatch | 10.2.6 | BlueOak-1.0.0 |
+| semver | 7.8.5 | ISC |
+| vscode-jsonrpc | 9.0.3 | MIT |
+| vscode-languageclient | 10.1.2 | MIT |
+| vscode-languageserver-protocol | 3.18.4 | MIT |
+| vscode-languageserver-textdocument | 1.0.15 | MIT |
+| vscode-languageserver-types | 3.18.4 | MIT |
+<!-- end -->
````

- [ ] **Step 4: The notices** (decision 71). The script writes
  `THIRD-PARTY-NOTICES` and the page's tables from the lock, offline; the
  tables are the block's already. Each a command of its own:

  ```sh
  sha256sum docs/security/dependencies.md
  TIMEFORMAT='%R s'; time bash .github/scripts/inventory.sh; echo "exit $?"
  sha256sum docs/security/dependencies.md THIRD-PARTY-NOTICES; wc -l -c THIRD-PARTY-NOTICES
  grep -c '^Text [0-9]*: ' THIRD-PARTY-NOTICES
  git status --short
  ```

  Expected:
  `5af48264e7173bb0544385992813d980c6151b2ee4c791e7558858b92ae90650
  docs/security/dependencies.md`; `inventory: wrote
  docs/security/dependencies.md and THIRD-PARTY-NOTICES`, its time (about 5
  to 7 s; 6.71 s at the split, 5.685 s in the replay) and `exit 0`; the
  page's sum again, unchanged, and
  `b0143910a018cea790211d33cdd21f99fe5a3415178da2cf84dc0b98225ca487
  THIRD-PARTY-NOTICES`, the prototype's commit 5's (`877af7af`) and the
  split's `389beb59`'s; `2595 129728 THIRD-PARTY-NOTICES`, with `wc`'s
  padding before the first count; `64`, the texts; and the Step 3 lines
  with `?? THIRD-PARTY-NOTICES` beside them. Another sum: stop, the file
  kept for the main session (`cp THIRD-PARTY-NOTICES
  "$P/exec66/notices-differ.txt"`), and nothing committed. Any other
  output: stop, record it in the ledger, and ask the main session before
  going on; a test failing outside the task's blocks is decision 86's. The
  replay printed each line as here, the script in 5.685 s (the rehearsal's
  runs, with no build beside them, 5.343 and 5.664 s).
- [ ] **Step 5: The green.** The build, `S` in three runs (prefix `s3`), as
  the Conventions write them, with this step's labels; then Task 1, Step
  4's checks from `cargo fmt` on, with this step's labels, and these, each
  a command of its own:

  ```sh
  awk '/Running tests\/security.rs/ {f = 1} f && /^test result/ {print; exit}' "$P/exec66/s3-c.txt"; awk '/Running tests\/install_scripts.rs/ {f = 1} f && /^test result/ {print; exit}' "$P/exec66/s3-c.txt"
  bash .github/scripts/inventory.sh --check; echo "exit $?"
  deny check licenses bans sources > "$P/exec66/t3-lbs.txt" 2>&1; echo "exit $?"; grep '^warning\[duplicate\]' "$P/exec66/t3-lbs.txt"; tail -n 1 "$P/exec66/t3-lbs.txt"
  denyadv deny.toml > "$P/exec66/t3-adv.txt" 2>&1; echo "exit $?"; tail -n 1 "$P/exec66/t3-adv.txt"
  git status --short
  ```

  Expected: each build `Finished`, no warning; `S` `2992 1 9 118`, its runs
  `1371 1 8` (24), `2 0 0` (22) and `1619 0 1` (72) (176, about 1 and 318 s
  at the split, `389beb59`); `test result: ok. 12 passed; ...` (`security`)
  and `test result: ok. 10 passed; ...` (`install_scripts`); the checks
  clean, the lock `b21f30d1...`, `0`; `inventory:
  docs/security/dependencies.md and THIRD-PARTY-NOTICES match the lock` and
  `exit 0` (about 5 to 7 s); `exit 0`, four lines, `warning[duplicate]:
  found 2 duplicate entries for crate 'bitflags'`, `... 3 ... 'hashbrown'`,
  `... 2 ... 'syn'` and `... 2 ... 'windows-sys'` (ruling (j)), and `bans
  ok, licenses ok, sources ok`; `exit 0` and `advisories ok`, its whole
  output (the file ignores `mach`'s notice with its reason, K28, and the
  check names no ignored notice); then the Step 4 lines (the tree's only
  changes, `deny-adv.toml` being outside it). Any other output: stop,
  record it in the ledger, and ask the main session before going on; a test
  failing outside the task's blocks is decision 86's. The replay printed
  each line as here (2026-12-16): the builds 0.5 and 1.0 s; `S` in 133.4,
  1.4 and 250.5 s wall (finished-in sums 133.17, 0.23 and 250.10 s),
  `security` in 0.84 s and `install_scripts` in 15.21 s;
  `inventory.sh --check` 5.47 s, `deny check licenses bans sources` 0.56 s
  and `denyadv deny.toml` 0.54 s. It read 18,665 MiB before the build and
  before each of `S`'s runs, and 16,412 right after the third. Then
  `cleantmp`.
- [ ] **Step 6: Commit.** The message:

```sh
cat > "$P/exec66/msg-66-t3.txt" <<'EOF'
security: the dependency inventory, deny.toml, THIRD-PARTY-NOTICES, their script and tests

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  Then `git add -A`; `git status --short` lists 4 `A` (`inventory.sh`,
  `deny.toml`, `dependencies.md` and `THIRD-PARTY-NOTICES`) and 3 `M`; `git
  commit -F "$P/exec66/msg-66-t3.txt"`; `git diff --stat 389beb59 HEAD -- .
  ':(exclude)docs/superpowers'` prints nothing: the split's tree, its
  notices among it.

### Task 4: NOVA_TEST_LOOPBACK_ONLY, lookups but localhost's and connects outside loopback off for tests

**Files:** modify `crates/nova-runtime/src/resolve.rs` (code: the module
doc's section on the variable, outside the stability promise;
`LOOPBACK_ONLY_VAR`, the lookup rule's and the connect rule's words,
constants; `loopback_only()`, on when the variable is set and not empty,
read at each lookup and each address; `may_connect_to`, refusing with
`PermissionDenied` every address `IpAddr::is_loopback` refuses; the lookup
rule in `Entry::poll_lookup`, before a thread starts or the cap is counted,
`localhost` matched whole, ASCII case aside; and the switch `#[cfg(test)]
pub(crate) fn set_loopback_only_for_test`, outside the test module; tests:
`only_localhost_is_looked_up_under_the_test_variable`,
`only_loopback_addresses_may_be_connected_to_under_the_test_variable`,
`the_test_variable_is_read_from_the_environment` and the child test
`the_test_variable_as_a_child_process`, in its `mod tests`) and
`crates/nova-runtime/src/net.rs` (code: `open_connect` asking
`may_connect_to` first, before `CONNECT_PENDS_FOR_TEST` and the socket;
tests: `a_connect_outside_loopback_is_refused_before_any_socket`, its
helpers `outcome_for_test` and `stashed_message_for_test`, and the
`PERMISSION_DENIED` import, in its `mod tests`). No `.nova` file, no
workflow and no manifest line; no `format!` and no `unwrap()` outside the
tests (Global Constraints).

- [ ] **Step 1: The tests.** `patch_block t4-tests` (the block below), then
  `git status --short`. Expected: nothing; ` M
  crates/nova-runtime/src/net.rs` and ` M
  crates/nova-runtime/src/resolve.rs`.

<!-- patch t4-tests -->
````diff
diff --git a/crates/nova-runtime/src/net.rs b/crates/nova-runtime/src/net.rs
index f8a2152d..fe7e6790 100644
--- a/crates/nova-runtime/src/net.rs
+++ b/crates/nova-runtime/src/net.rs
@@ -1993,7 +1993,7 @@ pub unsafe extern "C-unwind" fn nova_rt_net_accept_future(fd: i64) -> *mut u8 {
 #[cfg(test)]
 mod tests {
     use super::*;
-    use crate::fs::{CONNECTION_REFUSED, NOT_FOUND, OTHER, TIMED_OUT};
+    use crate::fs::{CONNECTION_REFUSED, NOT_FOUND, OTHER, PERMISSION_DENIED, TIMED_OUT};
 
     /// Test-only: a `Future<unit>` that completes on its very first poll --
     /// used only to "pump" this thread's executor queue in
@@ -4456,7 +4456,13 @@ mod tests {
     /// was), read back under its own task's id.
     fn outcome_for_test(fut: *mut u8) -> (i64, String) {
         let (id, status) = spawn_and_pump_for_test(fut);
-        let message = with_test_current(id, || {
+        (status, stashed_message_for_test(id))
+    }
+
+    /// Test-only: the message task `id`'s last poll stashed, taken, or empty
+    /// when nothing was.
+    fn stashed_message_for_test(id: i64) -> String {
+        with_test_current(id, || {
             let ptr = crate::fs::take_for_test(Slot::Message) as *const NovaStr;
             if ptr.is_null() {
                 String::new()
@@ -4465,8 +4471,7 @@ mod tests {
                 // poll stashed, taken just now with nothing allocated since.
                 unsafe { crate::as_str(ptr) }.to_string()
             }
-        });
-        (status, message)
+        })
     }
 
     /// Test-only: a gate the replaced resolvers wait at, so that a lookup
@@ -4845,6 +4850,89 @@ mod tests {
         assert_eq!(crate::resolve::entries_for_test(), 0);
     }
 
+    /// `NOVA_TEST_LOOPBACK_ONLY`'s connect rule, where it sits (spec 6.6
+    /// §3.7, §5 item 3): first in `open_connect`, before the tests' seam and
+    /// the socket, so it covers every address a connect tries. On, through
+    /// the seam: a numeric address outside loopback, through both connect
+    /// futures, finished at the first poll; and an address a lookup gave
+    /// (the tests' resolver answering `192.0.2.1:80` for `localhost`, as this
+    /// module's other tests write the name), through the deadline's future
+    /// with 2 s; each `PERMISSION_DENIED` with the rule's words, no socket
+    /// made and no entry left. A loopback listener is still connected. The
+    /// refused ones run with `CONNECT_PENDS_FOR_TEST` on, so a check that is
+    /// missing, or placed after the seam, gives the seam's local socket and a
+    /// pending connect, never a packet; every wrong outcome is collected, so
+    /// a red names them all.
+    #[test]
+    fn a_connect_outside_loopback_is_refused_before_any_socket() {
+        const WORDS: &str =
+            "NOVA_TEST_LOOPBACK_ONLY is set, so only loopback addresses are connected to";
+        crate::resolve::set_loopback_only_for_test(Some(true));
+        CONNECT_PENDS_FOR_TEST.with(|c| c.set(true));
+        let before = sockets_for_test();
+        let mut wrong: Vec<String> = Vec::new();
+        for addr in ["192.0.2.1:80", "[2001:db8::1]:80"] {
+            for (what, fut) in [
+                ("connect", connect_future_for_test(addr)),
+                (
+                    "connect_timeout",
+                    connect_timeout_future_for_test(addr, 2_000),
+                ),
+            ] {
+                let sockets = sockets_for_test();
+                if poll_by_hand_for_test(fut) != POLL_READY {
+                    drain_stray_pending_park_for_test();
+                    wrong.push(format!(
+                        "{what} to {addr}: pending after its first poll, {} socket(s) more",
+                        sockets_for_test() - sockets
+                    ));
+                    continue;
+                }
+                let status = state_slot_of(fut, STATE_SLOT_OUTPUT);
+                let message = stashed_message_for_test(0);
+                if status != PERMISSION_DENIED || message != WORDS {
+                    wrong.push(format!("{what} to {addr}: status {status}, {message:?}"));
+                }
+                if sockets_for_test() != sockets {
+                    wrong.push(format!("{what} to {addr}: a socket was made"));
+                }
+            }
+        }
+        crate::resolve::set_resolver_for_test(Some(std::sync::Arc::new(
+            |_host: &str, _port: u16| Ok(vec![SocketAddr::from(([192, 0, 2, 1], 80))]),
+        )));
+        let fut = connect_timeout_future_for_test("localhost:80", 2_000);
+        let started = Instant::now();
+        let (status, message) = outcome_for_test(fut);
+        let elapsed = started.elapsed();
+        if status != PERMISSION_DENIED || message != WORDS || elapsed >= Duration::from_secs(1) {
+            wrong.push(format!(
+                "localhost:80, looked up as 192.0.2.1:80: status {status}, {message:?}, after {elapsed:?}"
+            ));
+        }
+        CONNECT_PENDS_FOR_TEST.with(|c| c.set(false));
+        if sockets_for_test() != before {
+            wrong.push(format!("{} socket(s) left", sockets_for_test() - before));
+        }
+        if crate::resolve::entries_for_test() != 0 {
+            wrong.push(format!(
+                "{} entry(ies) left",
+                crate::resolve::entries_for_test()
+            ));
+        }
+        crate::resolve::set_resolver_for_test(None);
+        await_no_lookup_thread_for_test();
+        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
+        let fd = connect_blocking_for_test(&listener.local_addr().expect("addr").to_string());
+        remove_socket(fd);
+        crate::resolve::set_loopback_only_for_test(None);
+        assert!(
+            wrong.is_empty(),
+            "under the test variable:\n{}",
+            wrong.join("\n")
+        );
+    }
+
     /// This module's own panic-freedom claim, pinned the same mechanical way
     /// `file.rs`'s `no_file_intrinsic_can_panic` and this crate's other
     /// sibling guards pin theirs: nothing in this file's production code may
diff --git a/crates/nova-runtime/src/resolve.rs b/crates/nova-runtime/src/resolve.rs
index 482577e5..a045e430 100644
--- a/crates/nova-runtime/src/resolve.rs
+++ b/crates/nova-runtime/src/resolve.rs
@@ -530,6 +530,232 @@ mod tests {
         }
     }
 
+    /// `NOVA_TEST_LOOPBACK_ONLY`'s lookup rule's words, after `cannot look up
+    /// <host>: `, written out so a change to them fails here.
+    const LOOKUP_RULE_WORDS: &str =
+        "NOVA_TEST_LOOPBACK_ONLY is set, so only localhost is looked up";
+
+    /// `NOVA_TEST_LOOPBACK_ONLY`'s connect rule's words, written out.
+    const CONNECT_RULE_WORDS: &str =
+        "NOVA_TEST_LOOPBACK_ONLY is set, so only loopback addresses are connected to";
+
+    /// What a look at a lookup came to, for a failure's message.
+    fn described(step: &LookupStep) -> String {
+        match step {
+            LookupStep::Found => String::from("found"),
+            LookupStep::Failed(e) => format!("failed: {:?}: {e}", e.kind()),
+            LookupStep::Wait(_) => String::from("waiting for its thread's answer"),
+            LookupStep::TimedOut => String::from("timed out"),
+        }
+    }
+
+    /// Look at `entry`'s lookup until it is no longer waiting, at most 10 s.
+    fn looked_up_to_its_end(entry: &mut Entry) -> LookupStep {
+        let deadline = Instant::now() + Duration::from_secs(10);
+        loop {
+            match entry.poll_lookup(Instant::now()) {
+                LookupStep::Wait(_) if Instant::now() < deadline => {
+                    std::thread::sleep(Duration::from_millis(1));
+                }
+                step => return step,
+            }
+        }
+    }
+
+    /// Wait, at most 10 s, until no lookup thread this thread started is
+    /// alive.
+    fn no_lookup_thread_left() {
+        let deadline = Instant::now() + Duration::from_secs(10);
+        while alive() != 0 {
+            assert!(Instant::now() < deadline, "lookup threads still alive");
+            std::thread::sleep(Duration::from_millis(1));
+        }
+    }
+
+    /// The tests' resolver for the variable's tests: every lookup that
+    /// reaches it is answered at once with `127.0.0.1`, so not even a broken
+    /// rule sends a name to the system.
+    fn answering_resolver() -> Resolver {
+        Arc::new(|_host: &str, port: u16| Ok(vec![SocketAddr::from(([127, 0, 0, 1], port))]))
+    }
+
+    /// The lookup rule, through the seam (spec 6.6 §3.7, §5 item 3): on,
+    /// every name but `localhost` (the whole name, ASCII case aside) fails at
+    /// its first poll, `NotFound`, with no thread started; `localhost` in any
+    /// case starts its thread; off, any name does.
+    #[test]
+    fn only_localhost_is_looked_up_under_the_test_variable() {
+        set_resolver_for_test(Some(answering_resolver()));
+        set_loopback_only_for_test(Some(true));
+        for host in [
+            "example.com",
+            "localhost.",
+            "localhost.example",
+            "xlocalhost",
+            "LOCALHOST.example",
+        ] {
+            let before = started_for_test();
+            let mut entry = Entry::named(host, 80, None);
+            let step = entry.poll_lookup(Instant::now());
+            let started = started_for_test() - before;
+            match step {
+                LookupStep::Failed(e) => {
+                    assert_eq!(e.kind(), io::ErrorKind::NotFound, "{host}");
+                    assert_eq!(
+                        e.to_string(),
+                        format!("cannot look up {host}: {LOOKUP_RULE_WORDS}")
+                    );
+                }
+                other => panic!(
+                    "{host}: on, a name but localhost fails at its first poll, but the \
+                     lookup is {} with {started} thread(s) started",
+                    described(&other)
+                ),
+            }
+            assert_eq!(started, 0, "{host}: no lookup thread");
+        }
+        for (host, on) in [
+            ("localhost", true),
+            ("LocalHost", true),
+            ("example.com", false),
+        ] {
+            set_loopback_only_for_test(Some(on));
+            let before = started_for_test();
+            let mut entry = Entry::named(host, 80, None);
+            let step = looked_up_to_its_end(&mut entry);
+            assert_eq!(
+                started_for_test() - before,
+                1,
+                "{host}, the variable {}: its thread starts",
+                if on { "on" } else { "off" }
+            );
+            assert!(
+                matches!(step, LookupStep::Found),
+                "{host}: {}",
+                described(&step)
+            );
+        }
+        set_loopback_only_for_test(None);
+        set_resolver_for_test(None);
+        no_lookup_thread_left();
+    }
+
+    /// The connect rule, through the seam, on `may_connect_to` alone, which
+    /// makes no socket (spec 6.6 §3.7, §5 item 3): on, an address
+    /// `IpAddr::is_loopback` refuses is `PermissionDenied` with the rule's
+    /// words, a loopback one allowed; off, every one allowed.
+    #[test]
+    fn only_loopback_addresses_may_be_connected_to_under_the_test_variable() {
+        let refused = [
+            "192.0.2.1:80",
+            "0.0.0.0:80",
+            "[2001:db8::1]:80",
+            "[::]:80",
+            "[::ffff:127.0.0.1]:80",
+        ];
+        let allowed = ["127.0.0.1:80", "127.1.2.3:80", "[::1]:80"];
+        let parsed = |addr: &str| addr.parse::<SocketAddr>().unwrap();
+        set_loopback_only_for_test(Some(true));
+        for addr in refused {
+            match may_connect_to(parsed(addr)) {
+                Err(e) => {
+                    assert_eq!(e.kind(), io::ErrorKind::PermissionDenied, "{addr}");
+                    assert_eq!(e.to_string(), CONNECT_RULE_WORDS, "{addr}");
+                }
+                Ok(()) => panic!("{addr}: on, an address outside loopback is refused"),
+            }
+        }
+        for addr in allowed {
+            assert!(
+                may_connect_to(parsed(addr)).is_ok(),
+                "{addr}: on, loopback is allowed"
+            );
+        }
+        set_loopback_only_for_test(Some(false));
+        for addr in refused.iter().chain(allowed.iter()) {
+            assert!(
+                may_connect_to(parsed(addr)).is_ok(),
+                "{addr}: off, every address is allowed"
+            );
+        }
+        set_loopback_only_for_test(None);
+    }
+
+    /// The variable itself, read from the environment by a child run of this
+    /// test binary, since the test threads share the process's environment
+    /// (spec 6.6 §3.7, §5 item 3; as `nova-driver`'s
+    /// `unpack_as_a_child_process`). The child's output is piped, so its own
+    /// `test result:` line stays out of this run's.
+    #[test]
+    fn the_test_variable_is_read_from_the_environment() {
+        let me = std::env::current_exe().unwrap();
+        let output = std::process::Command::new(me)
+            .args([
+                "--exact",
+                "resolve::tests::the_test_variable_as_a_child_process",
+                "--nocapture",
+                "--test-threads=1",
+            ])
+            .env("NOVA_TEST_LOOPBACK_ONLY", "1")
+            .stdout(std::process::Stdio::piped())
+            .stderr(std::process::Stdio::piped())
+            .output()
+            .unwrap();
+        let stdout = String::from_utf8_lossy(&output.stdout);
+        let stderr = String::from_utf8_lossy(&output.stderr);
+        assert!(
+            output.status.success(),
+            "the child failed:\n{stdout}\n{stderr}"
+        );
+        assert!(
+            stdout.contains("the child checked both rules") && stdout.contains("1 passed"),
+            "the child must run its checks:\n{stdout}\n{stderr}"
+        );
+    }
+
+    /// Does nothing unless `NOVA_TEST_LOOPBACK_ONLY` is set, which only the
+    /// test above sets, for its child. Set, with no seam: a lookup of
+    /// `example.com` fails at once with the lookup rule's error and no thread,
+    /// and `192.0.2.1:80` is refused by the connect rule. The lookup is
+    /// answered by the tests' resolver, so a read that is broken sends no name
+    /// to the system.
+    #[test]
+    fn the_test_variable_as_a_child_process() {
+        if std::env::var_os("NOVA_TEST_LOOPBACK_ONLY").is_none() {
+            return;
+        }
+        set_resolver_for_test(Some(Arc::new(|host: &str, _port: u16| {
+            Err(io::Error::other(format!(
+                "the tests' resolver was asked for {host}"
+            )))
+        })));
+        let before = started_for_test();
+        let mut entry = Entry::named("example.com", 80, None);
+        let step = looked_up_to_its_end(&mut entry);
+        let started = started_for_test() - before;
+        match step {
+            LookupStep::Failed(e) => {
+                assert_eq!(e.kind(), io::ErrorKind::NotFound);
+                assert_eq!(
+                    e.to_string(),
+                    format!("cannot look up example.com: {LOOKUP_RULE_WORDS}")
+                );
+            }
+            other => panic!("example.com: the lookup is {}", described(&other)),
+        }
+        assert_eq!(started, 0, "no lookup thread for example.com");
+        match may_connect_to("192.0.2.1:80".parse().unwrap()) {
+            Err(e) => {
+                assert_eq!(e.kind(), io::ErrorKind::PermissionDenied);
+                assert_eq!(e.to_string(), CONNECT_RULE_WORDS);
+            }
+            Ok(()) => panic!("192.0.2.1:80 must be refused with the variable set"),
+        }
+        set_resolver_for_test(None);
+        no_lookup_thread_left();
+        println!("the child checked both rules");
+    }
+
     /// This module's panic-freedom claim, pinned the same mechanical way
     /// `net.rs`'s `no_net_intrinsic_can_panic` pins its own: nothing in this
     /// file's production code may panic, since it runs inside a connect's
````

- [ ] **Step 2: Their failure, a compile failure** (decision 69). Each a
  command of its own:

  ```sh
  dfchk "Task 4 Step 2, before the build"
  cargo build --locked --workspace > "$P/exec66/t4-build.txt" 2>&1; echo "exit $?"; grep -c '^warning\|^error' "$P/exec66/t4-build.txt"; tail -n 1 "$P/exec66/t4-build.txt"
  cargo test --locked --workspace --no-run > "$P/exec66/t4-fail.txt" 2>&1; echo "exit $?"
  grep -E '^error' "$P/exec66/t4-fail.txt" | LC_ALL=C sort | uniq -c
  grep -o 'crates/nova-runtime/src/[a-z]*\.rs:[0-9]*:[0-9]*' "$P/exec66/t4-fail.txt" | LC_ALL=C sort -u | tr '\n' ' '; echo
  ```

  Expected: `exit 0`, `0` and `Finished` (the hunks are `#[cfg(test)]`);
  then `exit 101` and exactly these four lines:

  ```
        1 error: could not compile `nova-runtime` (lib test) due to 12 previous errors
        4 error[E0425]: cannot find function `may_connect_to` in this scope
        2 error[E0425]: cannot find function `set_loopback_only_for_test` in module `crate::resolve`
        6 error[E0425]: cannot find function `set_loopback_only_for_test` in this scope
  ```

  and `crates/nova-runtime/src/net.rs:4870:25
  crates/nova-runtime/src/net.rs:4928:25
  crates/nova-runtime/src/resolve.rs:589:9
  crates/nova-runtime/src/resolve.rs:622:13
  crates/nova-runtime/src/resolve.rs:638:9
  crates/nova-runtime/src/resolve.rs:658:9
  crates/nova-runtime/src/resolve.rs:660:19
  crates/nova-runtime/src/resolve.rs:670:17
  crates/nova-runtime/src/resolve.rs:674:9
  crates/nova-runtime/src/resolve.rs:677:17
  crates/nova-runtime/src/resolve.rs:681:9
  crates/nova-runtime/src/resolve.rs:747:15 `: the tests call the rule and
  its switch, which the code block makes, as the split's at `a52772e9`
  (`$P/split66/runs/t4-tests/norun.txt`). No test of the block can run
  before its code; **each test's own red** is part 3's run against stubs
  (`$P/proto66/p3/red/R1-stubs.log`: a thread started for `example.com`;
  `192.0.2.1:80` allowed; the child's lookup reaching the tests' resolver;
  `net.rs`' four numeric connects pending, a socket more each, and the
  looked-up one `TimedOut` at 2.00 s) and mutants M4.1 to M4.10 at the last
  commit (decision 82). Any other output: stop, record it in the ledger,
  and ask the main session before going on; a test failing outside the
  task's blocks is decision 86's. The replay printed each line as here,
  `cargo build` in 6.4 s and `cargo test --no-run` in 2.4 s, and read
  18,665 MiB before them.
- [ ] **Step 3: The code.** `patch_block t4-code` (the block below), then
  `git status --short`. Expected: nothing; the same two ` M` lines.

<!-- patch t4-code -->
````diff
diff --git a/crates/nova-runtime/src/net.rs b/crates/nova-runtime/src/net.rs
index fe7e6790..b69927b1 100644
--- a/crates/nova-runtime/src/net.rs
+++ b/crates/nova-runtime/src/net.rs
@@ -1223,8 +1223,13 @@ fn settle(fd: i64) -> Settled {
 }
 
 /// Start a connect to `addr`: [`platform_connect`], or in a test that asked
-/// for it, a socket that never becomes writable.
+/// for it, a socket that never becomes writable. First, before either, the
+/// connect rule of `NOVA_TEST_LOOPBACK_ONLY` (`resolve.rs`'s module doc):
+/// with that variable on, an address outside loopback is refused here,
+/// `PermissionDenied`, with no socket made. Every address a connect tries
+/// comes through here, numeric or looked up.
 fn open_connect(addr: SocketAddr) -> std::io::Result<TcpStream> {
+    crate::resolve::may_connect_to(addr)?;
     #[cfg(test)]
     if CONNECT_PENDS_FOR_TEST.with(Cell::get) {
         return never_writable_for_test();
diff --git a/crates/nova-runtime/src/resolve.rs b/crates/nova-runtime/src/resolve.rs
index a045e430..2fb80d08 100644
--- a/crates/nova-runtime/src/resolve.rs
+++ b/crates/nova-runtime/src/resolve.rs
@@ -65,6 +65,42 @@
 //! deadline (`std/net`'s `connect`) an abandoned entry stays until the
 //! program exits, as that connect's socket always has.
 //!
+//! # `NOVA_TEST_LOOPBACK_ONLY`: lookups but `localhost`'s, and connects outside loopback, off for tests
+//!
+//! Nova's own tests set this variable on the programs they run, so that no
+//! lookup of theirs reaches DNS and no connect of theirs leaves the machine
+//! (spec `docs/superpowers/specs/2026-12-13-phase-6-6-hardening-design.md`
+//! §3.7). It is on when set and not empty, as `tls.rs` reads
+//! `NOVA_TEST_TLS_ROOTS`; unset or empty, nothing here changes. One function
+//! reads it, [`loopback_only`], at each lookup's start and at each address a
+//! connect tries, and two rules follow from it:
+//!
+//! - **The lookup rule,** in [`Entry::poll_lookup`], before a lookup thread
+//!   starts or is counted against the cap: a host other than `localhost`
+//!   (the whole name, ASCII case aside) fails at once, `NotFound`, `cannot
+//!   look up <host>: NOVA_TEST_LOOPBACK_ONLY is set, so only localhost is
+//!   looked up`, with no thread, no `getaddrinfo` and no DNS. `localhost`
+//!   goes on to the system's lookup as before.
+//! - **The connect rule,** [`may_connect_to`], which `net.rs`'s
+//!   `open_connect` asks first, before its tests' seam and the socket, for
+//!   every address a connect tries, numeric or looked up: an address that
+//!   `IpAddr::is_loopback` refuses (anything but `127.0.0.0/8` and `::1`, so
+//!   `0.0.0.0`, `::` and `::ffff:127.0.0.1` too) fails, `PermissionDenied`,
+//!   `NOVA_TEST_LOOPBACK_ONLY is set, so only loopback addresses are
+//!   connected to`, with no socket, no system call and no packet. The words
+//!   name no address, as a system's connect error names none: `std/http`
+//!   puts `cannot connect to <host>:<port>: ` in front. `PermissionDenied`,
+//!   not `ConnectionRefused`, so the rule's refusal never reads as a real
+//!   one from a loopback port.
+//!
+//! In this crate's tests a seam stands in for the variable on the test's
+//! thread (`set_loopback_only_for_test`), as `tls.rs`'s does for its own,
+//! since the test threads would share the process's environment. **It is not
+//! promised**: like every `NOVA_` variable that serves Nova's own tests and
+//! tools (`docs/stability.md`), it may change or go without notice, and it is
+//! documented here, in ADR 0069 and in the threat model alone, not in the
+//! docs that serve programs.
+//!
 //! # Panic-freedom
 //!
 //! Everything here but the thread's own body runs inside a connect's poll
@@ -128,6 +164,46 @@ thread_local! {
     /// The resolver the next lookup threads call in place of `std`'s, for
     /// the tests.
     static RESOLVER_FOR_TEST: RefCell<Option<Resolver>> = const { RefCell::new(None) };
+    /// The tests' seam for `NOVA_TEST_LOOPBACK_ONLY`: `Some` stands in for
+    /// the variable on this thread, on or off; `None` reads the variable.
+    static LOOPBACK_ONLY_FOR_TEST: Cell<Option<bool>> = const { Cell::new(None) };
+}
+
+/// The variable both of the tests' rules read (the module doc's
+/// `NOVA_TEST_LOOPBACK_ONLY`).
+const LOOPBACK_ONLY_VAR: &str = "NOVA_TEST_LOOPBACK_ONLY";
+
+/// The lookup rule's words, after `cannot look up <host>: `.
+const LOOKUP_RULE: &str = "NOVA_TEST_LOOPBACK_ONLY is set, so only localhost is looked up";
+
+/// The connect rule's words, a constant, so the rule formats nothing.
+const CONNECT_RULE: &str =
+    "NOVA_TEST_LOOPBACK_ONLY is set, so only loopback addresses are connected to";
+
+/// Whether `NOVA_TEST_LOOPBACK_ONLY` is on: set and not empty, as `tls.rs`
+/// reads `NOVA_TEST_TLS_ROOTS`; in a test, the seam's when it is set. Read
+/// at each lookup's start and at each address a connect tries.
+fn loopback_only() -> bool {
+    #[cfg(test)]
+    if let Some(on) = LOOPBACK_ONLY_FOR_TEST.with(Cell::get) {
+        return on;
+    }
+    matches!(std::env::var_os(LOOPBACK_ONLY_VAR), Some(value) if !value.is_empty())
+}
+
+/// The connect rule: with `NOVA_TEST_LOOPBACK_ONLY` on, an address
+/// `IpAddr::is_loopback` refuses is `PermissionDenied` with the rule's words;
+/// any other, or any at all with the variable off, may be connected to.
+/// Asked by `net.rs`'s `open_connect` before its socket, for every address a
+/// connect tries.
+pub(crate) fn may_connect_to(addr: SocketAddr) -> io::Result<()> {
+    if loopback_only() && !addr.ip().is_loopback() {
+        return Err(io::Error::new(
+            io::ErrorKind::PermissionDenied,
+            CONNECT_RULE,
+        ));
+    }
+    Ok(())
 }
 
 /// A connect's address, as its string gives it.
@@ -245,6 +321,14 @@ impl Entry {
         let Some(lookup) = self.lookup.as_mut() else {
             return LookupStep::Found;
         };
+        // The lookup rule of `NOVA_TEST_LOOPBACK_ONLY` (the module doc), at
+        // the lookup's start: before a thread starts or is counted.
+        if lookup.slot.is_none()
+            && loopback_only()
+            && !lookup.host.eq_ignore_ascii_case("localhost")
+        {
+            return LookupStep::Failed(cannot_look_up(&lookup.host, LOOKUP_RULE));
+        }
         if lookup.slot.is_none() && alive() < MAX_LOOKUP_THREADS {
             match start(&lookup.host, lookup.port) {
                 Ok(slot) => lookup.slot = Some(slot),
@@ -443,6 +527,13 @@ pub(crate) fn set_resolver_for_test(resolver: Option<Resolver>) {
     });
 }
 
+/// Stand in for `NOVA_TEST_LOOPBACK_ONLY` on this thread, on or off, or with
+/// `None` go back to reading the variable.
+#[cfg(test)]
+pub(crate) fn set_loopback_only_for_test(on: Option<bool>) {
+    LOOPBACK_ONLY_FOR_TEST.with(|seam| seam.set(on));
+}
+
 /// How many lookup threads this thread has started.
 #[cfg(test)]
 pub(crate) fn started_for_test() -> usize {
````

- [ ] **Step 4: The green.** The build, `S` in three runs (prefix `s4`),
  `SH > "$P/exec66/sh-4.txt" 2>&1` with its build, CI's `clang-18` command
  (`clang-4.txt`) and the release walk (`release-4.txt`), as the
  Conventions write them, with this step's labels; then Task 1, Step 4's
  checks from `cargo fmt` on, Task 2, Step 4's wasm32 Clippy (into
  `clippy-wasm32-4.txt`) and Task 3, Step 5's `inventory.sh --check` and
  `deny check licenses bans sources`, with this step's labels, and this, a
  command of its own:

  ```sh
  grep -cE '^test (resolve::tests::(only_localhost_is_looked_up_under_the_test_variable|only_loopback_addresses_may_be_connected_to_under_the_test_variable|the_test_variable_is_read_from_the_environment|the_test_variable_as_a_child_process)|net::tests::a_connect_outside_loopback_is_refused_before_any_socket) \.\.\. ok$' "$P/exec66/s4-a.txt"
  ```

  Expected: each build `Finished`, no warning; `S` `2997 1 9 118`, its runs
  `1376 1 8` (24), `2 0 0` (22) and `1619 0 1` (72), the IPv6 test the one
  failure (167, about 1 and 331 s at the split, `6173b41c`); `5`, the four
  tests and the child test (which does nothing in the parent run: the
  variable is unset, Conventions); `SH` `73 passed; 0 failed; 3 ignored`
  (261.60 s); the `clang-18` command `3 passed`, `s1 golden: 164 passed, 11
  excluded, ...` and `bootstrap: S1 == S2 == S3, 12856536 bytes each; N's
  .ll the same from S0, S1 and S2, 13046383 bytes` (142.83 s, S1 by S0
  19.08 s), 27,784 bytes more than Task 2's by the rule's code in the debug
  runtime; `release golden: 164 passed, 11 excluded, ...` (35.94 s); the
  checks clean, the lock `b21f30d1...`, `0`; the wasm32 Clippy `exit 0`,
  `0` and `Finished`; `--check` and `cargo-deny` as at Task 3. **6.5b's
  `tls::tests::tickets_without_end_leave_a_read_its_deadline`** failed once
  in the split's first run here under the whole library run's load
  ("tickets read: Some(0)", `tls.rs:1739:9`) and passed in eight runs alone
  and in the run again (ruling (aa)): if it fails, decision 86's rule,
  `S --lib --bins` once more, then `S --lib --
  tls::tests::tickets_without_end_leave_a_read_its_deadline --exact` five
  times, each logged into `$P/exec66/tickets-<n>.txt`; passing each time,
  the ledger records the flake and the task goes on; failing again, stop
  for the main session. No code changes for it. Any other output: stop,
  record it in the ledger, and ask the main session before going on; a test
  failing outside the task's blocks is decision 86's. The replay printed
  each line as here (2026-12-16): the builds 7.4 and 20.8 s (7 crates
  each); `S` in 132.5, 1.6 and 256.2 s wall (finished-in sums 132.27, 0.25
  and 255.71 s), the TLS tickets test passing; the selfhost build 6.1 s and
  `SH` 166.09 s; the `clang-18` command 98.61 s,
  `bootstrap: S1 by S0 14.24 s`; the release walk 25.23 s (28.0 s wall,
  compiling `nova-cli` first); `inventory.sh --check` 5.50 s. It read
  18,665 MiB before the build and each of `S`'s runs, 16,409 right after
  the third, 18,665 before `SH` and 18,575 right after it, and 18,665
  before the `clang-18` command and the release walk. Then `cleantmp`.
- [ ] **Step 5: Commit.** The message:

```sh
cat > "$P/exec66/msg-66-t4.txt" <<'EOF'
runtime: NOVA_TEST_LOOPBACK_ONLY, lookups but localhost's and connects outside loopback off for tests

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  Then `git add -A`; `git status --short` lists 2 `M`; `git commit -F
  "$P/exec66/msg-66-t4.txt"`; `git diff --stat 6173b41c HEAD -- .
  ':(exclude)docs/superpowers'` prints nothing.

### Task 5: Fuzz targets on fixed seeds for the lexer, the parser, JSON, regex, and std/http's request, URL and response parsers

**Files:** create `crates/nova-cli/tests/fuzz.rs` (2,385 lines:
`the_lexer_and_the_parser_survive_their_fuzz_inputs`, in process, each
input on a worker thread with a 5 s deadline, its depth oracle a written
128; `std_json_survives_its_fuzz_inputs`,
`std_regex_survives_its_fuzz_inputs`,
`std_http_parses_its_fuzz_request_heads`,
`the_client_reads_its_fuzz_response_heads` and
`the_client_reads_its_fuzz_urls`, each target's inputs embedded in one
generated Nova program, compiled once and run by `nova run` under
`NOVA_TEST_LOOPBACK_ONLY`, a program stopping with exit 2 before any
request if the variable is unset; the canary of the two that connect, to
`0.0.0.0:<port>` first; the JSON comparator, values with member order free,
and its unit test
`the_json_round_trip_compares_values_with_member_order_free` (ruling (m));
`NOVA_FUZZ` for another seed and count; the fixed temporary names of Global
Constraints) and modify `crates/nova-lexer/tests/lexer_tests.rs` and
`crates/nova-parser/tests/parser_tests.rs` (the proptests' fixed seeds,
`0x0006_0006_5EED_0701` and `0x0006_0006_5EED_0702`, ruling (p)). One
block, `t5-tests`: every file is a test (ruling (y)).

- [ ] **Step 1: The tests.** `patch_block t5-tests` (the block below), then
  `git status --short`. Expected: nothing; ` M
  crates/nova-lexer/tests/lexer_tests.rs`, ` M
  crates/nova-parser/tests/parser_tests.rs` and `??
  crates/nova-cli/tests/fuzz.rs`.

<!-- patch t5-tests -->
````diff
diff --git a/crates/nova-cli/tests/fuzz.rs b/crates/nova-cli/tests/fuzz.rs
new file mode 100644
index 00000000..2313ce88
--- /dev/null
+++ b/crates/nova-cli/tests/fuzz.rs
@@ -0,0 +1,2385 @@
+//! Fuzz targets on fixed seeds (spec
+//! `docs/superpowers/specs/2026-12-13-phase-6-6-hardening-design.md` §3.7;
+//! ADR 0069): six tests in one test binary, each one target, so that
+//! libtest's `finished in` line for this binary is the time of all six
+//! together.
+//!
+//! - **The front end, in process:** `nova_lexer::lex` and
+//!   `nova_parser::parse` on a 64 MB thread, as `nova-parser`'s `depth.rs`
+//!   runs them, each input under a 5 s deadline and a panic caught.
+//! - **Five programs:** each target's inputs embedded in one generated Nova
+//!   program that `nova run` runs once: `std/json`, `std/regex`, `std/http`'s
+//!   request-head parser, and the client's response-head and URL parsers,
+//!   the last two over loopback alone. A program prints `<index> <verdict>`
+//!   for each input in order, so an abort is named by the index after the
+//!   last line.
+//!
+//! **Seeds:** two a target, `0x0006_0006_5EED_0n01` and `_0n02` for the n-th,
+//! each naming the same inputs on every system. `NOVA_FUZZ=TARGET:SEED:COUNT`
+//! runs one target alone on SEED with COUNT as its drawn count, locally,
+//! never in CI, as `NOVA_SELFHOST_FUZZ` does for the differential; TARGET is
+//! one of [`TARGETS`], SEED decimal or `0x` hexadecimal.
+//!
+//! **A failure** is a panic, a crash, a hang past its bound (5 s an input in
+//! process, [`CHILD_LIMIT`] a program) or a verdict an oracle refuses. It
+//! names the target, the seed, the index and the input's first 300
+//! characters, escaped, and writes the whole input to
+//! `temp_dir()/nova-fuzz-<target>-<seed>-<index>.txt`, a fixed name, to
+//! replay.
+//!
+//! **No input leaves the machine:** every program runs under
+//! `NOVA_TEST_LOOPBACK_ONLY` (`crates/nova-runtime/src/resolve.rs`), under
+//! which a lookup of any name but `localhost`, and a connect to any address
+//! outside loopback, fail at once with no DNS and no socket. Each program
+//! exits 2 before any input if the variable is not set, and the two that
+//! connect first send a canary to `0.0.0.0`, which the connect rule must
+//! refuse, so a runtime without the rule stops them before any input.
+
+#[allow(dead_code)]
+#[path = "selfhost/fuzz.rs"]
+mod gen;
+
+use gen::SplitMix64;
+use nova_diagnostics::FileId;
+use nova_lexer::Token;
+use std::fmt::Write as _;
+use std::io::Read;
+use std::net::SocketAddr;
+use std::path::{Path, PathBuf};
+use std::process::{Command, Output, Stdio};
+use std::sync::{mpsc, Arc};
+use std::thread::JoinHandle;
+use std::time::{Duration, Instant};
+
+/// A backslash, so that no escape spelled with one is written in this file
+/// as a Rust escape by mistake.
+const BS: &str = "\\";
+
+/// The targets' names, as `NOVA_FUZZ` and the replay files write them.
+const TARGETS: [&str; 6] = ["front-end", "json", "regex", "request", "response", "url"];
+
+/// The seeds' common part: target n's are this plus `n * 0x100 + 1` and `+ 2`.
+const SEED_BASE: u64 = 0x0006_0006_5EED_0000;
+
+/// How long one program may run, compile included: about ten times the
+/// slowest target's seconds here.
+const CHILD_LIMIT: Duration = Duration::from_secs(60);
+
+/// How long one input may take in process.
+const INPUT_LIMIT: Duration = Duration::from_secs(5);
+
+/// The parser's declared depth limit (ADR 0052), written out rather than
+/// read from `nova_parser::MAX_DEPTH`, so that a change to it fails here.
+const PARSER_DEPTH_LIMIT: usize = 128;
+
+/// The runtime's lookup rule's words, after `cannot look up <host>: `.
+const LOOKUP_WORDS: &str = "NOVA_TEST_LOOPBACK_ONLY is set, so only localhost is looked up";
+
+/// The runtime's connect rule's words, after `cannot connect to <addr>: `.
+const CONNECT_WORDS: &str =
+    "NOVA_TEST_LOOPBACK_ONLY is set, so only loopback addresses are connected to";
+
+/// Drawn inputs a seed, each target's (spec §3.7, §6 item 5): the front
+/// end, in process and the binary's longest, at 4,000 soups (and 666
+/// mutations), and the programs at twice the spec's starting counts, so
+/// that the binary takes about 14 s on the prototype's machine (4 cores,
+/// debug `nova`) and CI's slower systems stay within about 30 s.
+const FRONT_END_SOUPS: usize = 4_000;
+const JSON_DRAWN: usize = 2_000;
+const REGEX_DRAWN: usize = 1_000;
+const REQUEST_DRAWN: usize = 2_000;
+const RESPONSE_DRAWN: usize = 300;
+const URL_DRAWN: usize = 1_000;
+
+// ---------------------------------------------------------------------------
+// The harness.
+// ---------------------------------------------------------------------------
+
+/// The seeds `target`, the `number`-th, runs on, each with its drawn count:
+/// its two fixed seeds, or under `NOVA_FUZZ=TARGET:SEED:COUNT` the named
+/// target alone on SEED with COUNT, and the others none.
+fn runs(target: &str, number: u64, count: usize) -> Vec<(u64, usize)> {
+    let Ok(spec) = std::env::var("NOVA_FUZZ") else {
+        return (1..=2)
+            .map(|m| (SEED_BASE + number * 0x100 + m, count))
+            .collect();
+    };
+    let parts: Vec<&str> = spec.split(':').collect();
+    let seed = parts.get(1).and_then(|s| match s.strip_prefix("0x") {
+        Some(hex) => u64::from_str_radix(&hex.replace('_', ""), 16).ok(),
+        None => s.parse::<u64>().ok(),
+    });
+    let n = parts.get(2).and_then(|c| c.parse::<usize>().ok());
+    match (parts.len(), seed, n) {
+        (3, Some(seed), Some(n)) if parts[0] == target => vec![(seed, n)],
+        (3, Some(_), Some(_)) if TARGETS.contains(&parts[0]) => Vec::new(),
+        _ => panic!("NOVA_FUZZ is TARGET:SEED:COUNT, TARGET one of {TARGETS:?}"),
+    }
+}
+
+/// A failure's report, with the whole input written to replay.
+fn failure(target: &str, seed: u64, index: usize, what: &str, input: &[u8]) -> String {
+    let file = std::env::temp_dir().join(format!("nova-fuzz-{target}-{seed:#x}-{index}.txt"));
+    let _ = std::fs::write(&file, input);
+    let shown: String = String::from_utf8_lossy(input).chars().take(300).collect();
+    format!(
+        "{target}, seed {seed:#x}, input {index}: {what}\n    input (first 300 characters): \
+         {shown:?}\n    whole input: {}",
+        file.display()
+    )
+}
+
+/// Fails with every failure found, the first 20 shown in full.
+fn report(target: &str, failures: &[String]) {
+    if failures.is_empty() {
+        return;
+    }
+    let shown: Vec<&str> = failures.iter().take(20).map(String::as_str).collect();
+    panic!(
+        "the {target} target: {} failure(s)\n{}",
+        failures.len(),
+        shown.join("\n")
+    );
+}
+
+/// `n` of `total`, as a share.
+fn share(n: usize, total: usize) -> String {
+    format!(
+        "{n}/{total} ({:.1}%)",
+        100.0 * n as f64 / total.max(1) as f64
+    )
+}
+
+/// A fresh, empty directory of this name under the system temp dir: fixed,
+/// so each run replaces the last run's.
+fn fresh(name: &str) -> PathBuf {
+    let dir = std::env::temp_dir().join(name);
+    let _ = std::fs::remove_dir_all(&dir);
+    std::fs::create_dir_all(&dir).expect("create the test directory");
+    dir
+}
+
+/// `cmd`'s output, as `Command::output` gives it, if it exits and its stdout
+/// and stderr close within `limit`; otherwise it is killed and the error
+/// names it by `what`, with what it printed so far. Copied from
+/// `selfhost.rs`'s `output_within`, which says why each step is as it is;
+/// the one change is the output kept after a kill, so a hang is named by
+/// the index after the last line.
+fn output_within(
+    cmd: &mut Command,
+    limit: Duration,
+    what: &str,
+) -> Result<Output, (String, Vec<u8>)> {
+    fn drain<R: Read + Send + 'static>(pipe: Option<R>) -> JoinHandle<Vec<u8>> {
+        std::thread::spawn(move || {
+            let mut bytes = Vec::new();
+            if let Some(mut pipe) = pipe {
+                let _ = pipe.read_to_end(&mut bytes);
+            }
+            bytes
+        })
+    }
+    let mut child = cmd
+        .stdout(Stdio::piped())
+        .stderr(Stdio::piped())
+        .spawn()
+        .map_err(|e| (format!("{what} could not start: {e}"), Vec::new()))?;
+    let stdout = drain(child.stdout.take());
+    let stderr = drain(child.stderr.take());
+    let deadline = Instant::now() + limit;
+    let killed = |child: &mut std::process::Child, why: String| {
+        let _ = child.kill();
+        let _ = child.wait();
+        (why, Vec::new())
+    };
+    let status = loop {
+        match child.try_wait() {
+            Ok(Some(status)) => break status,
+            Ok(None) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(5)),
+            Ok(None) => {
+                let (why, _) = killed(
+                    &mut child,
+                    format!("{what} did not finish within {limit:?}: killed"),
+                );
+                let printed = read_by([stdout, stderr], Instant::now() + Duration::from_secs(5))
+                    .map(|[out, _]| out)
+                    .unwrap_or_default();
+                return Err((why, printed));
+            }
+            Err(e) => {
+                return Err(killed(
+                    &mut child,
+                    format!("{what} could not be waited for: {e}: killed"),
+                ))
+            }
+        }
+    };
+    let [stdout, stderr] = read_by([stdout, stderr], deadline).ok_or_else(|| {
+        (
+            format!(
+                "{what} exited ({status}), but its stdout or stderr was still open at {limit:?}"
+            ),
+            Vec::new(),
+        )
+    })?;
+    Ok(Output {
+        status,
+        stdout,
+        stderr,
+    })
+}
+
+/// What each of `readers` read, once both have finished, if they finish by
+/// `deadline`; `None` if either is still reading then.
+fn read_by(readers: [JoinHandle<Vec<u8>>; 2], deadline: Instant) -> Option<[Vec<u8>; 2]> {
+    while readers.iter().any(|reader| !reader.is_finished()) {
+        if Instant::now() >= deadline {
+            return None;
+        }
+        std::thread::sleep(Duration::from_millis(5));
+    }
+    Some(readers.map(|reader| reader.join().expect("read a pipe")))
+}
+
+/// `s` as a Nova string literal: `\\`, `\"`, `\n`, `\t`, `\r`, and as its
+/// scalar value's escape every other character outside printable ASCII
+/// and `$`, which a normal string reads as the start of `${`. Extended from
+/// the regex oracle's `nova_string` (`regex_oracle.rs`).
+fn nova_string(s: &str) -> String {
+    let mut out = String::from("\"");
+    for c in s.chars() {
+        match c {
+            '\\' => out.push_str("\\\\"),
+            '"' => out.push_str("\\\""),
+            '\n' => out.push_str("\\n"),
+            '\t' => out.push_str("\\t"),
+            '\r' => out.push_str("\\r"),
+            ' '..='~' if c != '$' => out.push(c),
+            c => {
+                let _ = write!(out, "{BS}u{{{:x}}}", c as u32);
+            }
+        }
+    }
+    out.push('"');
+    out
+}
+
+/// `b` as a Nova expression of type `Bytes`: hexadecimal, a run of 32 or
+/// more of one byte written as `fill`, so a 64 KiB head stays short.
+fn nova_bytes(b: &[u8]) -> String {
+    let mut parts: Vec<String> = Vec::new();
+    let mut hex = String::new();
+    let mut i = 0;
+    while i < b.len() {
+        let mut j = i;
+        while j < b.len() && b[j] == b[i] {
+            j += 1;
+        }
+        if j - i >= 32 {
+            if !hex.is_empty() {
+                parts.push(format!("h(\"{hex}\")"));
+                hex.clear();
+            }
+            parts.push(format!("fill(\"{:02x}\", {})", b[i], j - i));
+        } else {
+            for byte in &b[i..j] {
+                let _ = write!(hex, "{byte:02x}");
+            }
+        }
+        i = j;
+    }
+    if !hex.is_empty() || parts.is_empty() {
+        parts.push(format!("h(\"{hex}\")"));
+    }
+    let mut expr = parts.remove(0);
+    for part in parts {
+        expr = format!("{expr}.concat({part})");
+    }
+    expr
+}
+
+/// What every program starts with: the check of the runtime's test variable,
+/// and the byte helpers `nova_bytes` writes.
+const PRELUDE: &str = r#"// Generated by crates/nova-cli/tests/fuzz.rs (spec 6.6 section 3.7): one
+// line of output an input, `<index> <verdict>`, in order.
+
+// Exit 2 before any input unless NOVA_TEST_LOOPBACK_ONLY is set and not
+// empty, so a harness that forgot it makes no lookup and no connect.
+fn loopback_only_or_exit() {
+    let on = match env("NOVA_TEST_LOOPBACK_ONLY") {
+        Some(v) => v != ""
+        None => false
+    }
+    if !on {
+        println("NOVA_TEST_LOOPBACK_ONLY is not set: no input is run")
+        exit(2)
+    }
+}
+
+fn h(hex: String) -> Bytes {
+    match bytes_from_hex(hex) {
+        Some(b) => b
+        None => panic("the harness wrote bad hex")
+    }
+}
+
+fn fill(hex: String, n: Int) -> Bytes { h(hex.repeat(n)) }
+
+fn bit(b: Bool) -> String { if b { "1" } else { "0" } }
+"#;
+
+/// `std/http`'s error kinds by name, for the three `std/http` programs.
+const KIND_NAMES: &str = r#"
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
+"#;
+
+/// What the two programs that connect share: the writes, the listener and
+/// the canary, which sends one request to `0.0.0.0` on the listener's port
+/// before any input and exits 2 unless the connect rule refuses it.
+const NET_PARTS: &str = r#"
+async fn written(conn: TcpStream, wire: Bytes) {
+    let mut at = 0
+    while at < wire.len() {
+        match conn.write(wire.slice(at, wire.len())).await {
+            Ok(n) => { if n <= 0 { return } else { at = at + n } }
+            Err(_) => return
+        }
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
+async fn canary(port: Int) {
+    let url = "http://0.0.0.0:${port}/canary"
+    let want = "Connect cannot connect to 0.0.0.0:${port}: @WORDS@"
+    let got = match ClientRequest::new(Get, url).timeout_ms(2000).max_redirects(0).send().await {
+        Ok(r) => "ok ${r.status} ${r.body.len()}"
+        Err(e) => "${kind_name(e.kind)} ${e.message}"
+    }
+    if got != want {
+        println("canary: ${got}")
+        exit(2)
+    }
+    println("canary ok")
+}
+"#;
+
+/// One program's verdicts, `<index> <verdict>` with the index taken off, in
+/// order, and its other lines; or a failure, named by the input after the
+/// last verdict.
+fn run_program(
+    target: &str,
+    seed: u64,
+    source: &str,
+    inputs: &dyn Fn(usize) -> Vec<u8>,
+    n: usize,
+) -> Result<(Vec<String>, Vec<String>), String> {
+    let dir = fresh(&format!("nova-fuzz-{target}-{seed:#x}"));
+    let home = fresh(&format!("nova-fuzz-{target}-{seed:#x}-home"));
+    std::fs::write(dir.join("main.nova"), source).expect("write the program");
+    let mut cmd = Command::new(env!("CARGO_BIN_EXE_nova"));
+    cmd.current_dir(&dir)
+        .args(["run", "main.nova"])
+        .env("NOVA_HOME", &home)
+        .env("NO_COLOR", "1")
+        .env("RUST_BACKTRACE", "0")
+        .env("NOVA_TEST_LOOPBACK_ONLY", "1")
+        .stdin(Stdio::null());
+    let what = format!("the {target} program for seed {seed:#x}");
+    let (printed, ended) = match output_within(&mut cmd, CHILD_LIMIT, &what) {
+        Ok(out) => {
+            let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
+            let ended = if stderr.contains("nova: panic:") || !out.status.success() {
+                Some(format!(
+                    "{what} ended ({}): {}",
+                    out.status,
+                    stderr.trim_end()
+                ))
+            } else {
+                None
+            };
+            (out.stdout, ended)
+        }
+        Err((why, printed)) => (printed, Some(why)),
+    };
+    let text = String::from_utf8_lossy(&printed).replace("\r\n", "\n");
+    let mut verdicts = Vec::new();
+    let mut other = Vec::new();
+    for line in text.lines() {
+        match line.split_once(' ') {
+            Some((index, verdict)) if index.parse::<usize>() == Ok(verdicts.len()) => {
+                verdicts.push(verdict.to_string());
+            }
+            _ => other.push(line.to_string()),
+        }
+    }
+    if let Some(stop) = other
+        .iter()
+        .find(|l| l.starts_with("canary: ") || l.starts_with("NOVA_TEST_"))
+    {
+        return Err(format!(
+            "{what} stopped before input {}: {stop}",
+            verdicts.len()
+        ));
+    }
+    let at = verdicts.len();
+    if let Some(ended) = ended {
+        let input = if at < n { inputs(at) } else { Vec::new() };
+        return Err(failure(target, seed, at, &ended, &input));
+    }
+    if at != n {
+        return Err(format!(
+            "{what} printed {at} verdicts for {n} inputs; besides them: {other:?}"
+        ));
+    }
+    if source.contains("canary(port).await") && !other.iter().any(|l| l == "canary ok") {
+        return Err(format!("{what} printed no `canary ok`: {other:?}"));
+    }
+    Ok((verdicts, other))
+}
+
+/// A Nova program: the prelude, `parts`, then the input calls `calls`, a
+/// function of a hundred each (`async` with `awaited`), and `main` running
+/// `start`, every part in turn with `arg`, then `end`.
+fn program(
+    parts: &[&str],
+    calls: &[String],
+    awaited: bool,
+    start: &str,
+    arg: &str,
+    end: &str,
+) -> String {
+    let mut s = String::from(PRELUDE);
+    for part in parts {
+        s.push_str(part);
+    }
+    let chunks: Vec<&[String]> = calls.chunks(100).collect();
+    for (k, chunk) in chunks.iter().enumerate() {
+        let (kw, param) = if awaited {
+            ("async fn", "port: Int")
+        } else {
+            ("fn", "")
+        };
+        let _ = writeln!(s, "\n{kw} part{k}({param}) {{");
+        for call in chunk.iter() {
+            let _ = writeln!(s, "    {call}");
+        }
+        s.push_str("}\n");
+    }
+    s.push_str("\nasync fn main() {\n    loopback_only_or_exit()\n");
+    s.push_str(start);
+    for k in 0..chunks.len() {
+        if awaited {
+            let _ = writeln!(s, "    part{k}({arg}).await");
+        } else {
+            let _ = writeln!(s, "    part{k}()\n    yield_now().await");
+        }
+    }
+    s.push_str(end);
+    s.push_str("}\n");
+    s
+}
+
+// ---------------------------------------------------------------------------
+// 1. The lexer and the parser, in process.
+// ---------------------------------------------------------------------------
+
+/// What one input came to: what the oracle refuses, and how many P0002s.
+type FrontEndFacts = (Vec<String>, usize);
+
+/// `src` lexed and parsed, and what the oracle says of it: one `Eof`, last;
+/// every token's and error's span within the source, the tokens' in order.
+fn front_end_facts(src: &str) -> FrontEndFacts {
+    let len = src.len() as u32;
+    let mut wrong = Vec::new();
+    let (tokens, lex_errors) = nova_lexer::lex(src, FileId::DUMMY);
+    let eofs = tokens
+        .iter()
+        .filter(|t| matches!(t.value, Token::Eof))
+        .count();
+    if eofs != 1 || !matches!(tokens.last().map(|t| &t.value), Some(Token::Eof)) {
+        wrong.push(format!(
+            "{eofs} Eof tokens, the last {:?}",
+            tokens.last().map(|t| &t.value)
+        ));
+    }
+    let mut end = 0;
+    for (k, t) in tokens.iter().enumerate() {
+        let span = t.span;
+        if span.start > span.end || span.end > len || span.start < end {
+            wrong.push(format!(
+                "token {k} {:?} spans {}..{} after {end}, in {len} bytes",
+                t.value, span.start, span.end
+            ));
+            break;
+        }
+        end = span.end;
+    }
+    for e in &lex_errors {
+        let span = e.span();
+        if span.start > span.end || span.end > len {
+            wrong.push(format!(
+                "lex error {e:?} spans {}..{} in {len} bytes",
+                span.start, span.end
+            ));
+        }
+    }
+    let (_, errors) = nova_parser::parse(&tokens, FileId::DUMMY);
+    for e in &errors {
+        let span = e.span();
+        if span.start > span.end || span.end > len {
+            wrong.push(format!(
+                "{} spans {}..{} in {len} bytes",
+                e.code(),
+                span.start,
+                span.end
+            ));
+        }
+    }
+    let p0002 = errors.iter().filter(|e| e.code() == "P0002").count();
+    (wrong, p0002)
+}
+
+/// std's sources, every `.nova` file under `std/`, in path order: 26 (the
+/// spec's `std/*/lib.nova` misses the five under `std/ui/`'s folders).
+fn std_sources() -> Vec<String> {
+    fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
+        for entry in std::fs::read_dir(dir).expect("read a std folder") {
+            let path = entry.expect("a std entry").path();
+            if path.is_dir() {
+                walk(&path, out);
+            } else if path.extension().is_some_and(|e| e == "nova") {
+                out.push(path);
+            }
+        }
+    }
+    let mut paths = Vec::new();
+    walk(
+        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../std"),
+        &mut paths,
+    );
+    paths.sort();
+    paths
+        .iter()
+        .map(|p| std::fs::read_to_string(p).expect("read a std source"))
+        .collect()
+}
+
+/// Literals at the edges of what the lexer reads.
+fn literal_edges() -> Vec<String> {
+    let mut edges: Vec<String> = [
+        "9223372036854775807",
+        "9223372036854775808",
+        "-9223372036854775808",
+        "0x",
+        "0xffffffffffffffffffff",
+        "0b2",
+        "0o9",
+        "1e999",
+        "1e",
+        "1.",
+        ".5",
+        "1__0",
+        "1_",
+        "'",
+        "''",
+        "'ab'",
+        "\"unterminated",
+        "\"${",
+        "\"${}\"",
+        "\"\\q\"",
+        "r#\"raw\"#",
+        "r#\"open",
+        "/* open",
+        "*/",
+    ]
+    .iter()
+    .map(|s| s.to_string())
+    .collect();
+    edges.push(format!("'{BS}u{{110000}}'"));
+    edges.push(format!("\"{BS}u{{d800}}\""));
+    edges.push(format!("\"{BS}u{{}}\""));
+    edges
+}
+
+/// The research's hostile set (spec §3.7 item 1), and random bytes made
+/// text by `from_utf8_lossy`.
+fn hostile_sources(rng: &mut SplitMix64) -> Vec<String> {
+    let mut out = vec![
+        "(".repeat(50_000),
+        "{".repeat(50_000),
+        "\"${".repeat(5_000),
+        "/*".repeat(20_000),
+        format!("fn f() -> Int {{ {} }}\n", vec!["1"; 20_000].join(" + ")),
+        format!("fn f() {{ a{} }}\n", ".b()".repeat(20_000)),
+        format!("fn f() {{ let x = {}0 }}\n", "-".repeat(20_000)),
+    ];
+    for lit in literal_edges() {
+        out.push(format!("fn f() {{ let x = {lit} }}\n"));
+        out.push(lit);
+    }
+    for _ in 0..20 {
+        let n = rng.below(2_000);
+        let bytes: Vec<u8> = (0..n).map(|_| rng.next_u64() as u8).collect();
+        out.push(String::from_utf8_lossy(&bytes).into_owned());
+    }
+    out
+}
+
+/// The front end's inputs for `seed`, each with the depth `gen::deep` gave
+/// it, if any.
+fn front_end_inputs(seed: u64, soups: usize, sources: &[String]) -> Vec<(String, Option<usize>)> {
+    let mut rng = SplitMix64::new(!seed);
+    let mut inputs: Vec<(String, Option<usize>)> = gen::soups(seed, soups)
+        .into_iter()
+        .map(|s| (s, None))
+        .collect();
+    for _ in 0..soups / 6 {
+        let source = rng.pick(sources).clone();
+        inputs.push((gen::mutate(&mut rng, &source), None));
+    }
+    for kind in gen::DEEP_KINDS {
+        for depth in [127, 128, 129, 1_000, 20_000] {
+            inputs.push((gen::deep(&mut rng, kind, depth), Some(depth)));
+        }
+    }
+    inputs.extend(gen::edges().into_iter().map(|s| (s, None)));
+    inputs.extend(hostile_sources(&mut rng).into_iter().map(|s| (s, None)));
+    inputs
+}
+
+/// The panic's message, from its payload.
+fn panic_message(payload: &(dyn std::any::Any + Send)) -> String {
+    payload
+        .downcast_ref::<&str>()
+        .map(|s| s.to_string())
+        .or_else(|| payload.downcast_ref::<String>().cloned())
+        .unwrap_or_else(|| String::from("a panic"))
+}
+
+/// Every input of `seed` through the front end on a 64 MB worker thread,
+/// one at a time, each waited for at most [`INPUT_LIMIT`]; the index about
+/// to run written first to `temp_dir()/nova-fuzz-front-end.current`, so a
+/// crash of this binary still names it.
+fn front_end_run(seed: u64, inputs: Vec<(String, Option<usize>)>, failures: &mut Vec<String>) {
+    let current = std::env::temp_dir().join("nova-fuzz-front-end.current");
+    let inputs = Arc::new(inputs);
+    let (to_worker, work) = mpsc::channel::<usize>();
+    let (done, from_worker) = mpsc::channel::<Result<FrontEndFacts, String>>();
+    let theirs = Arc::clone(&inputs);
+    let _worker = std::thread::Builder::new()
+        .name(String::from("fuzz-front-end"))
+        .stack_size(64 << 20)
+        .spawn(move || {
+            for i in work {
+                let src = &theirs[i].0;
+                let facts = std::panic::catch_unwind(|| front_end_facts(src))
+                    .map_err(|payload| panic_message(payload.as_ref()));
+                if done.send(facts).is_err() {
+                    return;
+                }
+            }
+        })
+        .expect("start the front end's thread");
+    for (i, (src, depth)) in inputs.iter().enumerate() {
+        let _ = std::fs::write(&current, format!("seed {seed:#x} input {i}\n"));
+        let fail = |what: &str| failure("front-end", seed, i, what, src.as_bytes());
+        to_worker
+            .send(i)
+            .expect("the front end's thread takes input");
+        match from_worker.recv_timeout(INPUT_LIMIT) {
+            Ok(Ok((wrong, p0002))) => {
+                if !wrong.is_empty() {
+                    failures.push(fail(&wrong.join("; ")));
+                }
+                if let Some(depth) = depth {
+                    let want = usize::from(*depth > PARSER_DEPTH_LIMIT);
+                    if p0002 != want {
+                        failures.push(fail(&format!("{p0002} P0002 at depth {depth}, not {want}")));
+                    }
+                }
+            }
+            Ok(Err(message)) => failures.push(fail(&format!("panicked: {message}"))),
+            Err(_) => {
+                failures.push(fail(&format!(
+                    "did not finish within {INPUT_LIMIT:?}: its thread is left behind"
+                )));
+                return;
+            }
+        }
+    }
+}
+
+#[test]
+fn the_lexer_and_the_parser_survive_their_fuzz_inputs() {
+    let sources = std_sources();
+    assert_eq!(
+        sources.len(),
+        26,
+        "std's sources: the mutations' starting points"
+    );
+    let mut failures = Vec::new();
+    for (seed, soups) in runs("front-end", 1, FRONT_END_SOUPS) {
+        let started = Instant::now();
+        let inputs = front_end_inputs(seed, soups, &sources);
+        let n = inputs.len();
+        front_end_run(seed, inputs, &mut failures);
+        println!(
+            "fuzz front-end seed {seed:#x}: {n} inputs, {:.2} s",
+            started.elapsed().as_secs_f64()
+        );
+    }
+    report("front-end", &failures);
+}
+
+// ---------------------------------------------------------------------------
+// 2. std/json.
+// ---------------------------------------------------------------------------
+
+/// A character of its own, by its scalar value.
+fn ch(n: u32) -> String {
+    char::from_u32(n).map(String::from).unwrap_or_default()
+}
+
+/// JSON's atoms, good and bad (spec §3.7 item 2).
+fn json_atoms() -> Vec<String> {
+    let mut atoms: Vec<String> = [
+        "{",
+        "}",
+        "[",
+        "]",
+        ":",
+        ",",
+        "\"",
+        "\"a\"",
+        "\"k\":",
+        "1",
+        "-0",
+        "0.5",
+        "1e400",
+        "-1e-400",
+        "1.",
+        ".5",
+        "+1",
+        "01",
+        "-",
+        "1234567890123456789012345",
+        "true",
+        "false",
+        "null",
+        "nul",
+        " ",
+        "\t",
+        "\n",
+        "\r",
+        "\x01",
+        "\x7f",
+        "\"\x01\"",
+        "\"a\tb\"",
+        "é",
+        "中",
+        "😀",
+        "/",
+        "\\",
+        "1E5",
+        "0e0",
+        "-0.0e-0",
+    ]
+    .iter()
+    .map(|s| s.to_string())
+    .collect();
+    for escape in [
+        "u0041", "ud800", "udc00", "u0000", "uZZZZ", "u12", "x", "n", "\"", "/", "b",
+    ] {
+        atoms.push(format!("\"{BS}{escape}\""));
+    }
+    atoms.push(format!("\"{BS}ud83d{BS}ude00\""));
+    atoms.push(ch(0xFEFF));
+    atoms.push(ch(0x2028));
+    atoms
+}
+
+/// Documents the mutations start from.
+fn json_seeds() -> Vec<String> {
+    vec![
+        r#"{"a":[1,2,{"b":null}],"c":"x\"y","d":-0.5e3}"#.to_string(),
+        r#"[true,false,null,"é",1E-7,0,-0,0.0,123456789012]"#.to_string(),
+        r#"{"k":{"k":{"k":[[],{}]}}}"#.to_string(),
+        format!(
+            r#"["a\nb","{BS}u00e9{BS}ud83d{BS}ude00","{BS}"{BS}{BS}{BS}/{BS}b{BS}f{BS}r{BS}t"]"#
+        ),
+        "123".to_string(),
+        "\"s\"".to_string(),
+        r#"{"a":1,"a":2}"#.to_string(),
+        format!("{}[1]", ch(0xFEFF)),
+        "  [ 1 , 2 ]  ".to_string(),
+    ]
+}
+
+/// `doc`, edited one to three times: an atom inserted, characters deleted,
+/// one replaced by an atom, or a run doubled.
+fn json_mutate(rng: &mut SplitMix64, doc: &str, atoms: &[String]) -> String {
+    let mut cs: Vec<char> = doc.chars().collect();
+    for _ in 0..1 + rng.below(3) {
+        let at = rng.below(cs.len() + 1);
+        match rng.below(4) {
+            0 => {
+                let atom: Vec<char> = rng.pick(atoms).chars().collect();
+                cs.splice(at..at, atom);
+            }
+            1 => {
+                let end = (at + 1 + rng.below(3)).min(cs.len());
+                cs.drain(at..end);
+            }
+            2 if at < cs.len() => {
+                let atom: Vec<char> = rng.pick(atoms).chars().collect();
+                cs.splice(at..at + 1, atom);
+            }
+            _ => {
+                let end = (at + 1 + rng.below(8)).min(cs.len());
+                let run: Vec<char> = cs[at..end].to_vec();
+                cs.splice(at..at, run);
+            }
+        }
+    }
+    cs.into_iter().collect()
+}
+
+/// JSON's inputs for `seed`, each with its nesting when the family knows
+/// it: the depth, and whether every level is closed.
+fn json_inputs(seed: u64, drawn: usize) -> Vec<(String, Option<(usize, bool)>)> {
+    let mut rng = SplitMix64::new(seed);
+    let atoms = json_atoms();
+    let seeds = json_seeds();
+    let mut inputs: Vec<(String, Option<(usize, bool)>)> = Vec::new();
+    for _ in 0..drawn / 2 {
+        let n = 1 + rng.below(30);
+        let soup: String = (0..n).map(|_| rng.pick(&atoms).as_str()).collect();
+        inputs.push((soup, None));
+    }
+    for _ in 0..drawn - drawn / 2 {
+        let doc = rng.pick(&seeds).clone();
+        inputs.push((json_mutate(&mut rng, &doc, &atoms), None));
+    }
+    for depth in [127, 128, 129, 130, 500, 5_000] {
+        for shape in 0..3 {
+            let level = |k: usize| match (shape, k % 2) {
+                (0, _) | (2, 0) => ("[", "]"),
+                _ => ("{\"a\":", "}"),
+            };
+            let opens: String = (0..depth).map(|k| level(k).0).collect();
+            let closes: String = (0..depth).rev().map(|k| level(k).1).collect();
+            inputs.push((format!("{opens}1{closes}"), Some((depth, true))));
+            inputs.push((format!("{opens}1"), Some((depth, false))));
+        }
+    }
+    inputs.extend(atoms.iter().chain(seeds.iter()).map(|s| (s.clone(), None)));
+    inputs
+}
+
+const JSON_CHECK: &str = r#"
+fn check(i: Int, s: String) {
+    match parse(s) {
+        Err(e) => println("${i} err ${e.at}")
+        Ok(v) => {
+            let t = stringify(v)
+            match parse(t) {
+                Err(e) => println("${i} unread ${e.at} ${t}")
+                Ok(w) => {
+                    let u = stringify(w)
+                    if u == t { println("${i} ok") } else { println("${i} differs ${t} ${u}") }
+                }
+            }
+        }
+    }
+}
+"#;
+
+/// A value as `stringify` writes it, for the round trip's comparison: a
+/// number, a string or a literal kept as its exact text (no number read,
+/// no escape undone), an array's items in order, and an object's members
+/// sorted by their keys' texts, since `stringify` documents its member
+/// order as one that can change from one run to the next.
+#[derive(Debug, PartialEq)]
+enum JsonTree {
+    Text(String),
+    Array(Vec<JsonTree>),
+    Object(Vec<(String, JsonTree)>),
+}
+
+/// How deep the comparison reads: past std's 128 levels with room to
+/// spare, and shallow enough for a test thread's stack.
+const JSON_TREE_DEPTH: usize = 1_000;
+
+/// The value at `at` in `s`, `at` moved past it.
+fn json_tree(s: &str, at: &mut usize, depth: usize) -> Result<JsonTree, String> {
+    let b = s.as_bytes();
+    if depth > JSON_TREE_DEPTH {
+        return Err(format!("nested past {JSON_TREE_DEPTH} levels"));
+    }
+    let close = match b.get(*at) {
+        Some(b'[') => b']',
+        Some(b'{') => b'}',
+        Some(b'"') => return json_string(s, at).map(JsonTree::Text),
+        _ => {
+            let start = *at;
+            while b
+                .get(*at)
+                .is_some_and(|c| c.is_ascii_alphanumeric() || b"+-.".contains(c))
+            {
+                *at += 1;
+            }
+            if *at == start {
+                return Err(format!("no value at byte {start}"));
+            }
+            return Ok(JsonTree::Text(s[start..*at].to_string()));
+        }
+    };
+    *at += 1;
+    let mut items = Vec::new();
+    let mut members = Vec::new();
+    if b.get(*at) != Some(&close) {
+        loop {
+            if close == b'}' {
+                let key = json_string(s, at)?;
+                if b.get(*at) != Some(&b':') {
+                    return Err(format!("no `:` at byte {}", *at));
+                }
+                *at += 1;
+                members.push((key, json_tree(s, at, depth + 1)?));
+            } else {
+                items.push(json_tree(s, at, depth + 1)?);
+            }
+            match b.get(*at) {
+                Some(b',') => *at += 1,
+                Some(c) if *c == close => break,
+                _ => return Err(format!("no `,` or `{}` at byte {}", close as char, *at)),
+            }
+        }
+    }
+    *at += 1;
+    if close == b']' {
+        return Ok(JsonTree::Array(items));
+    }
+    members.sort_by(|x, y| x.0.cmp(&y.0));
+    if let Some(pair) = members.windows(2).find(|pair| pair[0].0 == pair[1].0) {
+        return Err(format!("the key {} twice", pair[0].0));
+    }
+    Ok(JsonTree::Object(members))
+}
+
+/// The string at `at` in `s`, its quotes and escapes kept as written.
+fn json_string(s: &str, at: &mut usize) -> Result<String, String> {
+    let b = s.as_bytes();
+    let start = *at;
+    if b.get(start) != Some(&b'"') {
+        return Err(format!("no string at byte {start}"));
+    }
+    let mut i = start + 1;
+    loop {
+        match b.get(i) {
+            Some(b'"') => break,
+            Some(b'\\') => i += 2,
+            Some(_) => i += 1,
+            None => return Err(format!("the string at byte {start} is not closed")),
+        }
+    }
+    *at = i + 1;
+    Ok(s[start..*at].to_string())
+}
+
+/// `s` read as one value and nothing after it.
+fn json_whole(s: &str) -> Result<JsonTree, String> {
+    let mut at = 0;
+    let tree = json_tree(s, &mut at, 0).map_err(|why| format!("{why} in {s}"))?;
+    if at != s.len() {
+        return Err(format!("text after the value at byte {at} in {s}"));
+    }
+    Ok(tree)
+}
+
+/// The verdict `differs <t> <u>`'s two texts: `t`, read as a value, up to
+/// the one space between them (`stringify` writes none of its own outside
+/// a string).
+fn json_texts(both: &str) -> Result<(&str, &str), String> {
+    let mut at = 0;
+    json_tree(both, &mut at, 0).map_err(|why| format!("{why} in {both}"))?;
+    match both.as_bytes().get(at) {
+        Some(b' ') => Ok((&both[..at], &both[at + 1..])),
+        _ => Err(format!(
+            "no space after the first text at byte {at} in {both}"
+        )),
+    }
+}
+
+/// `t` and `u` compared as values with member order free: `Ok` when they
+/// are one value; a key twice in either fails.
+fn json_same(t: &str, u: &str) -> Result<(), String> {
+    if json_whole(t)? != json_whole(u)? {
+        return Err(String::from("not one value, member order aside"));
+    }
+    Ok(())
+}
+
+/// The verdict `differs <t> <u>` judged: `Ok` when its two texts are one
+/// value with its members in another order. The same text twice fails
+/// too, since the program found them different.
+fn json_round_trip(both: &str) -> Result<(), String> {
+    let (t, u) = json_texts(both)?;
+    if t == u {
+        return Err(String::from("the program found the same text different"));
+    }
+    json_same(t, u)
+}
+
+#[test]
+fn the_json_round_trip_compares_values_with_member_order_free() {
+    let same = [
+        (r#"{"a":1,"b":[1,2]}"#, r#"{"b":[1,2],"a":1}"#),
+        (
+            r#"[{"x":{"p":1,"q":"2"}},[]]"#,
+            r#"[{"x":{"q":"2","p":1}},[]]"#,
+        ),
+        (
+            r#"{"中c":"x\"y","d":-500,"a":[1,2,{"b":null}]}"#,
+            r#"{"d":-500,"a":[1,2,{"b":null}],"中c":"x\"y"}"#,
+        ),
+        (r#"{"":2,"a":1}"#, r#"{"a":1,"":2}"#),
+        ("-0.5", "-0.5"),
+        ("{}", "{}"),
+    ];
+    let differ = [
+        (r#"{"a":1,"b":2}"#, r#"{"b":2,"a":1.0}"#),
+        (r#"{"a":-0}"#, r#"{"a":0}"#),
+        (r#"{"a":"x\"y"}"#, r#"{"a":"x\"z"}"#),
+        (r#"{"a":"1"}"#, r#"{"a":1}"#),
+        ("[1,2]", "[2,1]"),
+        (r#"[{"a":1},{"b":2}]"#, r#"[{"b":2},{"a":1}]"#),
+        (r#"{"a":1,"b":2}"#, r#"{"a":1}"#),
+        (r#"{"a":1}"#, r#"{"b":1,"a":1}"#),
+        (r#"{"a":1,"a":1}"#, r#"{"a":1,"a":1}"#),
+        (r#"{"a":1,"a":2}"#, r#"{"a":2}"#),
+        (r#"{"b":0,"a":1}"#, r#"{"a":1,"b":0,"a":1}"#),
+        ("[]", "{}"),
+        ("[1]", "[1"),
+        (r#"["a]"#, r#"["a]"#),
+        ("[1]x", "[1]x"),
+    ];
+    let mut wrong = Vec::new();
+    for (t, u) in same {
+        if let Err(why) = json_same(t, u) {
+            wrong.push(format!("{t} and {u}: unequal ({why}), but one value"));
+        }
+    }
+    for (t, u) in differ {
+        if json_same(t, u).is_ok() {
+            wrong.push(format!("{t} and {u}: equal, but not one value"));
+        }
+    }
+    let both = r#"{"a b":" "} [" ",{"c d":1}]"#;
+    match json_texts(both) {
+        Ok((t, u)) if t == r#"{"a b":" "}"# && u == r#"[" ",{"c d":1}]"# => {}
+        other => wrong.push(format!("{both} split as {other:?}")),
+    }
+    for (both, ok) in [
+        (r#"{"b":[1],"a":2} {"a":2,"b":[1]}"#, true),
+        (r#"{"a":2,"b":[1]} {"a":2,"b":[1]}"#, false),
+        (r#"{"a":2,"b":[1]} {"b":[1]}"#, false),
+        (r#"{"a":2}"#, false),
+    ] {
+        if json_round_trip(both).is_ok() != ok {
+            wrong.push(format!(
+                "the round trip on {both}: {:?}",
+                json_round_trip(both)
+            ));
+        }
+    }
+    // 130 levels, past `serde_json`'s 128, read; 5,000 refused, not overflowed.
+    let nested = |n: usize| format!("{}1{}", "[{\"a\":".repeat(n / 2), "}]".repeat(n / 2));
+    if let Err(why) = json_same(&nested(130), &nested(130)) {
+        wrong.push(format!("130 levels: {why}"));
+    }
+    if json_same(&nested(5_000), &nested(5_000)).is_ok() {
+        wrong.push(String::from(
+            "5,000 levels read, past the comparison's limit",
+        ));
+    }
+    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
+}
+
+#[test]
+fn std_json_survives_its_fuzz_inputs() {
+    let mut failures = Vec::new();
+    for (seed, drawn) in runs("json", 2, JSON_DRAWN) {
+        let started = Instant::now();
+        let inputs = json_inputs(seed, drawn);
+        let calls: Vec<String> = inputs
+            .iter()
+            .enumerate()
+            .map(|(i, (s, _))| format!("check({i}, {})", nova_string(s)))
+            .collect();
+        let source = program(&[JSON_CHECK], &calls, false, "", "", "");
+        let input = |i: usize| inputs[i].0.as_bytes().to_vec();
+        let verdicts = match run_program("json", seed, &source, &input, inputs.len()) {
+            Ok((verdicts, _)) => verdicts,
+            Err(e) => {
+                failures.push(e);
+                continue;
+            }
+        };
+        let (mut parsed, mut reordered) = (0, 0);
+        for (i, ((s, nesting), verdict)) in inputs.iter().zip(&verdicts).enumerate() {
+            let fail = |what: String| failure("json", seed, i, &what, s.as_bytes());
+            let chars = s.chars().count();
+            // The round trip compares values, member order free: `differs`
+            // passes when its two texts are one value.
+            let trip = verdict.strip_prefix("differs ").map(json_round_trip);
+            let ok = verdict == "ok" || matches!(trip, Some(Ok(())));
+            parsed += usize::from(ok);
+            reordered += usize::from(matches!(trip, Some(Ok(()))));
+            match verdict.strip_prefix("err ").map(str::parse::<usize>) {
+                Some(Ok(at)) if at <= chars => {}
+                Some(_) => failures.push(fail(format!(
+                    "{verdict}: not within its {chars} characters"
+                ))),
+                None if ok => {}
+                None => failures.push(fail(match trip {
+                    Some(Err(why)) => format!("the round trip: {verdict}: {why}"),
+                    _ => format!("the round trip: {verdict}"),
+                })),
+            }
+            match nesting {
+                Some((depth, _)) if *depth > 128 && ok => {
+                    failures.push(fail(format!("nested {depth} deep, past 128, and parsed")))
+                }
+                Some((depth, true)) if *depth <= 128 && !ok => failures.push(fail(format!(
+                    "nested {depth} deep, within 128, and refused: {verdict}"
+                ))),
+                _ => {}
+            }
+        }
+        println!(
+            "fuzz json seed {seed:#x}: {} inputs, parsed {}, {reordered} of them read \
+             back in another member order, {:.2} s",
+            inputs.len(),
+            share(parsed, inputs.len()),
+            started.elapsed().as_secs_f64()
+        );
+    }
+    report("json", &failures);
+}
+
+// ---------------------------------------------------------------------------
+// 3. std/regex.
+// ---------------------------------------------------------------------------
+
+/// The research's hostile atoms (spec §3.7 item 3): look-around,
+/// back-references, counts past the limits, flags, Unicode and POSIX
+/// classes, set operations and escapes.
+fn regex_hostile() -> Vec<String> {
+    let mut atoms: Vec<String> = [
+        "(?=a)",
+        "(?!a)",
+        "(?<=a)",
+        "(?<!a)",
+        "a{1001}",
+        "x{99999999999999999999}",
+        "a{2,1}",
+        "a{,3}",
+        "(?i)",
+        "(?-i)",
+        "(?i:ab)",
+        "(?x)",
+        "(?U)",
+        "(?R)",
+        "(?#c)",
+        "[[:alpha:]]",
+        "[[:^digit:]]",
+        "[a-z&&[^b]]",
+        "[a--b]",
+        "[]",
+        "[^]",
+        "(",
+        ")",
+        "[",
+        "]",
+        "{",
+        "}",
+        "*",
+        "a**",
+        "a+?",
+        "a??",
+        "(?P=n1)",
+        "(?P<n1>a)",
+        "(?<n1>b)",
+    ]
+    .iter()
+    .map(|s| s.to_string())
+    .collect();
+    for escape in [
+        "1",
+        "2",
+        "k<n1>",
+        "p{L}",
+        "P{L}",
+        "pL",
+        "p{Greek}",
+        "x{110000}",
+        "x{41}",
+        "Q",
+        "E",
+        "z",
+        "Z",
+        "G",
+        "",
+    ] {
+        atoms.push(format!("{BS}{escape}"));
+    }
+    atoms
+}
+
+/// A pattern after the regex oracle's grammar (`regex_oracle.rs`'s `Gen`):
+/// an alternation of concatenations of atoms, groups four deep at most, a
+/// hostile atom one time in seven.
+fn regex_pattern(rng: &mut SplitMix64, hostile: &[String], depth: usize) -> String {
+    let n = if rng.one_in(4) { 2 + rng.below(2) } else { 1 };
+    let branches: Vec<String> = (0..n)
+        .map(|_| {
+            let pieces = rng.below(4) + usize::from(depth == 0);
+            (0..pieces)
+                .map(|_| regex_piece(rng, hostile, depth))
+                .collect()
+        })
+        .collect();
+    branches.join("|")
+}
+
+fn regex_piece(rng: &mut SplitMix64, hostile: &[String], depth: usize) -> String {
+    let atom = match rng.below(if depth < 4 { 14 } else { 11 }) {
+        0..=3 => rng
+            .pick(&["a", "b", "c", "x", "A", "0", "1", "_", " ", "-"])
+            .to_string(),
+        4 => ".".to_string(),
+        5 => rng
+            .pick(&[
+                "[abc]", "[^a]", "[a-x]", "[-a]", "[a-]", "[]a]", "[\\d_]", "[A-c]",
+            ])
+            .to_string(),
+        6 => rng
+            .pick(&["\\d", "\\D", "\\w", "\\W", "\\s", "\\S"])
+            .to_string(),
+        7 => rng
+            .pick(&["^", "$", "\\A", "\\z", "\\b", "\\B"])
+            .to_string(),
+        8 => rng
+            .pick(&["\\.", "\\*", "\\(", "\\n", "\\t", "\\x61", "\\-"])
+            .to_string(),
+        9 | 10 => rng.pick(hostile).clone(),
+        11 => format!("({})", regex_pattern(rng, hostile, depth + 1)),
+        12 => format!("(?:{})", regex_pattern(rng, hostile, depth + 1)),
+        _ => format!("(?P<g{depth}>{})", regex_pattern(rng, hostile, depth + 1)),
+    };
+    if rng.one_in(3) {
+        let q = rng.pick(&["*", "+", "?", "{2}", "{1,}", "{0,3}", "*?", "+?", "{1,2}?"]);
+        format!("{atom}{q}")
+    } else {
+        atom
+    }
+}
+
+/// The regex oracle's soup: 1 to 10 characters, metacharacters among them.
+fn regex_soup(rng: &mut SplitMix64) -> String {
+    const SOUP_CHARS: [char; 36] = [
+        'a', 'b', 'x', '(', ')', '[', ']', '{', '}', '|', '*', '+', '?', '.', '^', '$', '\\', '-',
+        ',', ':', '<', '>', '=', '!', 'P', '0', '1', '2', 'i', 's', 'm', 'd', 'w', '#', '&', '~',
+    ];
+    let n = 1 + rng.below(10);
+    (0..n).map(|_| *rng.pick(&SOUP_CHARS)).collect()
+}
+
+/// One regex input: the pattern, three ASCII texts, one that is not, and a
+/// replacement.
+struct RegexCase {
+    pattern: String,
+    ascii: Vec<String>,
+    other: String,
+    replacement: String,
+}
+
+fn regex_inputs(seed: u64, drawn: usize) -> Vec<RegexCase> {
+    const TEXT_CHARS: [char; 15] = [
+        'a', 'b', 'c', 'x', 'A', 'B', '0', '1', '_', ' ', '-', '.', '\n', 'a', 'b',
+    ];
+    let mut rng = SplitMix64::new(seed);
+    let hostile = regex_hostile();
+    let mut patterns: Vec<String> = (0..drawn)
+        .map(|_| {
+            if rng.one_in(3) {
+                regex_soup(&mut rng)
+            } else {
+                regex_pattern(&mut rng, &hostile, 0)
+            }
+        })
+        .collect();
+    patterns.extend(hostile.iter().cloned());
+    patterns.push(format!("{}a{}", "(".repeat(300), ")".repeat(300)));
+    patterns.push(format!("{}a{}", "(?:".repeat(300), ")".repeat(300)));
+    patterns
+        .into_iter()
+        .map(|pattern| {
+            let ascii = (0..3)
+                .map(|_| (0..rng.below(13)).map(|_| *rng.pick(&TEXT_CHARS)).collect())
+                .collect();
+            let other = rng
+                .pick(&["aé中😀x", "ééé\n中文", "😀😀b", "xé", "ſK"])
+                .to_string();
+            let replacement = rng
+                .pick(&[
+                    "$0", "${1}", "$n1", "${g0}", "x", "$$", "${", "$", "é", "", "$1$2",
+                ])
+                .to_string();
+            RegexCase {
+                pattern,
+                ascii,
+                other,
+                replacement,
+            }
+        })
+        .collect()
+}
+
+const REGEX_CHECK: &str = r#"
+import regex::{Regex}
+
+fn used(re: Regex, t: String, r: String) -> Int {
+    let n = re.find_all(t).len() + re.captures_all(t).len() + re.split(t).len()
+    n + re.replace_all(t, r).len()
+}
+
+fn check(i: Int, p: String, ascii: [String], other: String, r: String) {
+    match Regex::new(p) {
+        Err(e) => println("${i} err ${e.at}")
+        Ok(re) => {
+            let mut bits = ""
+            let mut n = used(re, other, r)
+            for t in ascii {
+                bits = bits + bit(re.is_match(t))
+                n = n + used(re, t, r)
+            }
+            println("${i} ok ${bits} ${n}")
+        }
+    }
+}
+"#;
+
+#[test]
+fn std_regex_survives_its_fuzz_inputs() {
+    let mut failures = Vec::new();
+    for (seed, drawn) in runs("regex", 3, REGEX_DRAWN) {
+        let started = Instant::now();
+        let cases = regex_inputs(seed, drawn);
+        let calls: Vec<String> = cases
+            .iter()
+            .enumerate()
+            .map(|(i, c)| {
+                let ascii: Vec<String> = c.ascii.iter().map(|t| nova_string(t)).collect();
+                format!(
+                    "check({i}, {}, [{}], {}, {})",
+                    nova_string(&c.pattern),
+                    ascii.join(", "),
+                    nova_string(&c.other),
+                    nova_string(&c.replacement)
+                )
+            })
+            .collect();
+        let source = program(&[REGEX_CHECK], &calls, false, "", "", "");
+        let input = |i: usize| cases[i].pattern.as_bytes().to_vec();
+        let verdicts = match run_program("regex", seed, &source, &input, cases.len()) {
+            Ok((verdicts, _)) => verdicts,
+            Err(e) => {
+                failures.push(e);
+                continue;
+            }
+        };
+        let (mut compiled, mut too_big) = (0, 0);
+        for (i, (case, verdict)) in cases.iter().zip(&verdicts).enumerate() {
+            let fail = |what: String| failure("regex", seed, i, &what, case.pattern.as_bytes());
+            if let Some(at) = verdict.strip_prefix("err ") {
+                let chars = case.pattern.chars().count();
+                if !matches!(at.parse::<usize>(), Ok(at) if at <= chars) {
+                    failures.push(fail(format!(
+                        "err at {at}: not within its {chars} characters"
+                    )));
+                }
+                continue;
+            }
+            compiled += 1;
+            let bits = verdict.split(' ').nth(1).unwrap_or("");
+            match regex::RegexBuilder::new(&case.pattern)
+                .nest_limit(1_000)
+                .build()
+            {
+                Ok(re) => {
+                    let want: String = case
+                        .ascii
+                        .iter()
+                        .map(|t| if re.is_match(t) { '1' } else { '0' })
+                        .collect();
+                    if bits != want {
+                        failures.push(fail(format!(
+                            "is_match on {:?}: Nova {bits}, the regex crate {want}",
+                            case.ascii
+                        )));
+                    }
+                }
+                Err(regex::Error::CompiledTooBig(_)) => too_big += 1,
+                Err(e) => failures.push(fail(format!(
+                    "Nova accepts a pattern the regex crate refuses: {e}"
+                ))),
+            }
+        }
+        println!(
+            "fuzz regex seed {seed:#x}: {} patterns, compiled {} ({too_big} too big for the crate to compare), {:.2} s",
+            cases.len(),
+            share(compiled, cases.len()),
+            started.elapsed().as_secs_f64()
+        );
+    }
+    report("regex", &failures);
+}
+
+// ---------------------------------------------------------------------------
+// 4. std/http's request heads.
+// ---------------------------------------------------------------------------
+
+/// A head's first part, as `httparse` reads it: empty lines before the
+/// first line skipped, then lines to the first empty one (a CR before each
+/// LF optional). Its byte length through that empty line, or the whole
+/// input's if there is none, and its header lines, each name and value.
+fn head_of(b: &[u8]) -> (usize, Vec<(String, String)>) {
+    let mut lines = Vec::new();
+    let mut start = 0;
+    let mut first = true;
+    while let Some(nl) = b[start..].iter().position(|&c| c == b'\n') {
+        let line = &b[start..start + nl];
+        let line = line.strip_suffix(b"\r").unwrap_or(line);
+        start += nl + 1;
+        if line.is_empty() {
+            if first {
+                continue;
+            }
+            return (start, lines);
+        }
+        if !first {
+            let text = String::from_utf8_lossy(line);
+            let (name, value) = text.split_once(':').unwrap_or((&text, ""));
+            lines.push((
+                name.to_ascii_lowercase(),
+                value.trim_matches([' ', '\t']).to_string(),
+            ));
+        }
+        first = false;
+    }
+    (b.len(), lines)
+}
+
+/// Whether `headers` hold two `Content-Length`s that differ.
+fn two_lengths(headers: &[(String, String)]) -> bool {
+    let mut lengths = headers
+        .iter()
+        .filter(|(n, _)| n == "content-length")
+        .map(|(_, v)| v);
+    match lengths.next() {
+        Some(first) => lengths.any(|v| v != first),
+        None => false,
+    }
+}
+
+/// Bytes the request and response heads are edited and made of: the
+/// protocol's atoms (spec §3.7 items 4 and 5).
+fn http_atoms(response: bool) -> Vec<Vec<u8>> {
+    let mut atoms: Vec<Vec<u8>> = [
+        &b"\r"[..],
+        b"\n",
+        b"\r\n",
+        b"\t",
+        b"\0",
+        &[0x80u8],
+        &[0xffu8],
+        b"%zz",
+        b" ",
+        b":",
+        b"/",
+        b"Content-Length: -1\r\n",
+        b"Content-Length: 1234567890123456789012345\r\n",
+        b"Content-Length: 5\r\n",
+        b"Content-Length: 6\r\n",
+        b"content-length: 0\r\n",
+        b"Transfer-Encoding: chunked\r\n",
+        b"Host: a\r\n",
+        b"\r\n\r\n",
+        b"x-a: b\r\n",
+        b" folded\r\n",
+        b"HTTP/1.1",
+        b"HTTP/1.0",
+    ]
+    .iter()
+    .map(|a| a.to_vec())
+    .collect();
+    let mut long = b"X-Long: ".to_vec();
+    long.extend(std::iter::repeat(b'v').take(9_000));
+    long.extend(b"\r\n");
+    atoms.push(long);
+    if response {
+        for a in [
+            &b"HTTP/1.1 200 OK\r\n"[..],
+            b"HTTP/1.1 301 Moved\r\n",
+            b"HTTP/1.1 100 Continue\r\n\r\n",
+            b"location: http://example.com/x\r\n",
+            b"location: /elsewhere\r\n",
+            b"5\r\nhello\r\n",
+            b"0\r\n\r\n",
+            b"zz\r\n",
+            b"ffffffffffffffffff\r\n",
+            b"-1\r\n",
+            b"1;ext\r\n",
+        ] {
+            atoms.push(a.to_vec());
+        }
+    } else {
+        for a in [
+            &b"GET "[..],
+            b"POST ",
+            b"GET / HTTP/1.1\r\n",
+            b"?q=1",
+            b"#f",
+        ] {
+            atoms.push(a.to_vec());
+        }
+    }
+    atoms
+}
+
+/// `b`, edited one to four times: an atom inserted, bytes deleted, a byte
+/// replaced, or a run doubled.
+fn bytes_mutate(rng: &mut SplitMix64, b: &[u8], atoms: &[Vec<u8>]) -> Vec<u8> {
+    let mut b = b.to_vec();
+    for _ in 0..1 + rng.below(4) {
+        let at = rng.below(b.len() + 1);
+        match rng.below(4) {
+            0 => {
+                let atom = rng.pick(atoms).clone();
+                b.splice(at..at, atom);
+            }
+            1 => {
+                let end = (at + 1 + rng.below(6)).min(b.len());
+                b.drain(at..end);
+            }
+            2 if at < b.len() => b[at] = *rng.pick(b"\r\n\t\0 :/;%\x80\xff0aZ"),
+            _ => {
+                let end = (at + 1 + rng.below(16)).min(b.len());
+                let run = b[at..end].to_vec();
+                b.splice(at..at, run);
+            }
+        }
+    }
+    b
+}
+
+/// A head of `n` headers after `first`, `last` the final one if any.
+fn with_headers(first: &str, n: usize, last: &str) -> Vec<u8> {
+    let mut s = String::from(first);
+    for i in 0..n {
+        let _ = write!(s, "x-h{i}: v\r\n");
+    }
+    s.push_str(last);
+    s.push_str("\r\n");
+    s.into_bytes()
+}
+
+/// A head of exactly `n` bytes: `first`, a header padded to fit, `last`.
+fn sized_head(first: &str, n: usize, last: &str) -> Vec<u8> {
+    let fixed = first.len() + "x-pad: \r\n".len() + last.len() + 2;
+    let mut s = format!("{first}x-pad: {}\r\n{last}\r\n", "a".repeat(n - fixed));
+    assert_eq!(s.len(), n);
+    s.shrink_to_fit();
+    s.into_bytes()
+}
+
+fn request_inputs(seed: u64, drawn: usize) -> Vec<Vec<u8>> {
+    let mut rng = SplitMix64::new(seed);
+    let atoms = http_atoms(false);
+    let seeds: Vec<&[u8]> = vec![
+        b"GET / HTTP/1.1\r\nHost: a\r\n\r\n",
+        b"POST /submit?x=1 HTTP/1.1\r\nHost: shop\r\nContent-Length: 5\r\nContent-Type: text/plain\r\n\r\nhello",
+        b"PUT /a%20b HTTP/1.0\r\nTransfer-Encoding: chunked\r\nX-Long: vvv\r\n\r\n",
+        b"GET /x HTTP/1.1\nHost: lf\n\n",
+        b"DELETE /items/7 HTTP/1.1\r\nHost: h\r\nCookie: a=b; c=d\r\nAccept: */*\r\n\r\n",
+        b"\r\nGET /after-blank HTTP/1.1\r\nHost: a\r\n\r\n",
+    ];
+    let mut inputs: Vec<Vec<u8>> = Vec::new();
+    for _ in 0..drawn / 2 {
+        let from = *rng.pick(&seeds);
+        inputs.push(bytes_mutate(&mut rng, from, &atoms));
+    }
+    for _ in 0..drawn - drawn / 2 {
+        let mut b = b"GET / HTTP/1.1\r\n".to_vec();
+        for _ in 0..rng.below(12) {
+            b.extend(rng.pick(&atoms));
+        }
+        if !rng.one_in(4) {
+            b.extend(b"\r\n");
+        }
+        inputs.push(b);
+    }
+    for n in [99, 100, 101, 1_000] {
+        inputs.push(with_headers("GET / HTTP/1.1\r\n", n, ""));
+    }
+    for n in [8_191, 8_192, 8_193] {
+        inputs.push(sized_head("GET / HTTP/1.1\r\n", n, "Host: a\r\n"));
+    }
+    inputs.push(b"POST / HTTP/1.1\r\nContent-Length: 1\r\nContent-Length: 2\r\n\r\nab".to_vec());
+    inputs.push(b"POST / HTTP/1.1\r\nContent-Length: 2\r\ncontent-length: 2\r\n\r\nab".to_vec());
+    inputs.extend(seeds.iter().map(|s| s.to_vec()));
+    inputs
+}
+
+const REQUEST_CHECK: &str = r#"
+fn verdict(r: Result<Option<Request>, HttpError>) -> String {
+    match r {
+        Ok(Some(_)) => "some"
+        Ok(None) => "none"
+        Err(e) => kind_name(e.kind)
+    }
+}
+
+fn check(i: Int, b: Bytes) {
+    let strict = Limits { max_head_bytes: 1024, max_header_count: 100, max_body_bytes: 1048576 }
+    let wide = verdict(parse_request_head(b, Limits::default()))
+    println("${i} ${wide} ${verdict(parse_request_head(b, strict))}")
+}
+"#;
+
+#[test]
+fn std_http_parses_its_fuzz_request_heads() {
+    let mut failures = Vec::new();
+    for (seed, drawn) in runs("request", 4, REQUEST_DRAWN) {
+        let started = Instant::now();
+        let inputs = request_inputs(seed, drawn);
+        let calls: Vec<String> = inputs
+            .iter()
+            .enumerate()
+            .map(|(i, b)| format!("check({i}, {})", nova_bytes(b)))
+            .collect();
+        let source = program(&[KIND_NAMES, REQUEST_CHECK], &calls, false, "", "", "");
+        let input = |i: usize| inputs[i].clone();
+        let verdicts = match run_program("request", seed, &source, &input, inputs.len()) {
+            Ok((verdicts, _)) => verdicts,
+            Err(e) => {
+                failures.push(e);
+                continue;
+            }
+        };
+        let mut accepted = 0;
+        for (i, (b, verdict)) in inputs.iter().zip(&verdicts).enumerate() {
+            let fail = |what: String| failure("request", seed, i, &what, b);
+            let (wide, strict) = verdict.split_once(' ').unwrap_or((verdict, ""));
+            let (_, headers) = head_of(b);
+            accepted += usize::from(wide == "some");
+            if wide == "some" && b.len() > 8_192 {
+                failures.push(fail(format!("accepted at {} bytes, over 8,192", b.len())));
+            }
+            if wide == "some" && headers.len() > 100 {
+                failures.push(fail(format!(
+                    "accepted with {} headers, over 100",
+                    headers.len()
+                )));
+            }
+            if wide == "some" && two_lengths(&headers) {
+                failures.push(fail(String::from(
+                    "accepted with two different Content-Lengths",
+                )));
+            }
+            if strict == "some" && (wide != "some" || b.len() > 1_024) {
+                failures.push(fail(format!(
+                    "the stricter limits accept {} bytes the default gives {wide}",
+                    b.len()
+                )));
+            }
+        }
+        println!(
+            "fuzz request seed {seed:#x}: {} heads, accepted {}, {:.2} s",
+            inputs.len(),
+            share(accepted, inputs.len()),
+            started.elapsed().as_secs_f64()
+        );
+    }
+    report("request", &failures);
+}
+
+// ---------------------------------------------------------------------------
+// 5. The client's response heads, over loopback.
+// ---------------------------------------------------------------------------
+
+/// One response the server writes: its bytes, the verdict it must get when
+/// it is a seed as written, and whether its body is cut short.
+struct ResponseCase {
+    wire: Vec<u8>,
+    exact: Option<&'static str>,
+    cut: bool,
+}
+
+fn response_inputs(seed: u64, drawn: usize) -> Vec<ResponseCase> {
+    let mut rng = SplitMix64::new(seed);
+    let atoms = http_atoms(true);
+    let seeds: [(&'static [u8], &'static str); 7] = [
+        (b"HTTP/1.1 200 OK\r\ncontent-length: 5\r\n\r\nhello", "ok 200 5"),
+        (
+            b"HTTP/1.1 200 OK\r\ntransfer-encoding: chunked\r\n\r\n4\r\nWiki\r\n5\r\npedia\r\n0\r\n\r\n",
+            "ok 200 9",
+        ),
+        (b"HTTP/1.1 200 OK\r\ncontent-type: text/plain\r\n\r\nall of it", "ok 200 9"),
+        (b"HTTP/1.1 204 No Content\r\ncontent-length: 5\r\n\r\nhello", "ok 204 0"),
+        (b"HTTP/1.1 304 Not Modified\r\ncontent-length: 5\r\n\r\nhello", "ok 304 0"),
+        (
+            b"HTTP/1.1 301 Moved Permanently\r\nlocation: http://example.com/next\r\ncontent-length: 0\r\n\r\n",
+            "ok 301 0",
+        ),
+        (b"HTTP/1.1 302 Found\r\nlocation: /elsewhere\r\ncontent-length: 0\r\n\r\n", "ok 302 0"),
+    ];
+    let case =
+        |wire: Vec<u8>, exact: Option<&'static str>, cut: bool| ResponseCase { wire, exact, cut };
+    let mut inputs = Vec::new();
+    for _ in 0..drawn / 2 {
+        let (from, _) = *rng.pick(&seeds);
+        inputs.push(case(bytes_mutate(&mut rng, from, &atoms), None, false));
+    }
+    for _ in 0..drawn - drawn / 2 {
+        let mut b = Vec::new();
+        for _ in 0..1 + rng.below(10) {
+            b.extend(rng.pick(&atoms));
+        }
+        inputs.push(case(b, None, false));
+    }
+    for n in [99, 100, 101, 1_000] {
+        inputs.push(case(
+            with_headers("HTTP/1.1 200 OK\r\n", n - 1, "content-length: 0\r\n"),
+            None,
+            false,
+        ));
+    }
+    for n in [65_535, 65_536, 65_537] {
+        inputs.push(case(
+            sized_head("HTTP/1.1 200 OK\r\n", n, "content-length: 0\r\n"),
+            None,
+            false,
+        ));
+    }
+    for bad in [
+        &b"HTTP/1.1 2000 OK\r\ncontent-length: 0\r\n\r\n"[..],
+        b"HTTP/1.1 20 OK\r\ncontent-length: 0\r\n\r\n",
+        b"HTTP/1.1 abc OK\r\ncontent-length: 0\r\n\r\n",
+        b"HTTP/2 200 OK\r\ncontent-length: 0\r\n\r\n",
+        b"HTTP/1.1 200\r\ncontent-length: 0\r\n\r\n",
+        b"HTTP/1.1 200 OK\ncontent-length: 2\n\nhi",
+        b"HTTP/1.1 200 OK\r\nx-a: b\r\n  c\r\ncontent-length: 0\r\n\r\n",
+        b"HTTP/1.1 200 OK\r\ntransfer-encoding: chunked\r\n\r\nzz\r\nab\r\n0\r\n\r\n",
+        b"HTTP/1.1 200 OK\r\ntransfer-encoding: chunked\r\n\r\n-1\r\nab\r\n0\r\n\r\n",
+        b"HTTP/1.1 200 OK\r\ntransfer-encoding: chunked\r\n\r\nffffffffffffffffff\r\nab\r\n0\r\n\r\n",
+    ] {
+        inputs.push(case(bad.to_vec(), None, false));
+    }
+    inputs.push(case(
+        b"HTTP/1.1 200 OK\r\ncontent-length: 10\r\n\r\nabcd".to_vec(),
+        None,
+        true,
+    ));
+    inputs.push(case(
+        b"HTTP/1.1 200 OK\r\ntransfer-encoding: chunked\r\n\r\n5\r\nab".to_vec(),
+        None,
+        true,
+    ));
+    inputs.extend(
+        seeds
+            .iter()
+            .map(|&(wire, exact)| case(wire.to_vec(), Some(exact), false)),
+    );
+    inputs
+}
+
+const RESPONSE_PARTS: &str = r#"
+fn index_of(path: String) -> Int {
+    let mut n = 0
+    let cs = path.chars()
+    let mut k = 1
+    if cs.len() < 2 || cs[0] != '/' { return -1 }
+    while k < cs.len() {
+        let d = cs[k].to_int() - 48
+        if d < 0 || d > 9 { return -1 }
+        n = n * 10 + d
+        k = k + 1
+    }
+    n
+}
+
+async fn answer(conn: TcpStream, wire: Vec<Bytes>, mut log: Vec<Int>) {
+    log.push(1)
+    match read_request(conn, Limits::default()).await {
+        Ok(req) => {
+            let k = index_of(req.path)
+            let none = bytes_from_string("HTTP/1.1 404 Not Found\r\ncontent-length: 0\r\n\r\n")
+            let out = if k >= 0 && k < wire.len() { wire.get(k).unwrap_or(none) } else { none }
+            written(conn, out).await
+        }
+        Err(_) => {}
+    }
+    let _ = conn.close().await
+}
+
+async fn serve(l: TcpListener, wire: Vec<Bytes>, log: Vec<Int>) {
+    let mut open = true
+    while open {
+        match l.accept().await {
+            Ok(conn) => { let _ = spawn(answer(conn, wire, log)) }
+            Err(_) => open = false
+        }
+    }
+}
+
+async fn fetched(i: Int, port: Int) {
+    let started = Instant::now()
+    let url = "http://127.0.0.1:${port}/${i}"
+    let r = ClientRequest::new(Get, url).timeout_ms(2000).max_redirects(0).max_body_bytes(65536).send().await
+    let ms = started.elapsed().as_millis()
+    match r {
+        Ok(resp) => println("${i} ${ms} ok ${resp.status} ${resp.body.len()}")
+        Err(e) => println("${i} ${ms} err ${kind_name(e.kind)}")
+    }
+}
+"#;
+
+#[test]
+fn the_client_reads_its_fuzz_response_heads() {
+    let mut failures = Vec::new();
+    for (seed, drawn) in runs("response", 5, RESPONSE_DRAWN) {
+        let started = Instant::now();
+        let cases = response_inputs(seed, drawn);
+        let mut loads: Vec<String> = cases
+            .iter()
+            .map(|c| format!("w.push({})", nova_bytes(&c.wire)))
+            .collect();
+        // The loads go first, in functions of their own, before the listener.
+        let mut parts = String::new();
+        for (k, chunk) in loads.chunks(100).enumerate() {
+            let _ = writeln!(
+                parts,
+                "\nfn load{k}(mut w: Vec<Bytes>) {{\n    {}\n}}",
+                chunk.join("\n    ")
+            );
+        }
+        let mut start = String::from("    let wire: Vec<Bytes> = Vec::new()\n");
+        for k in 0..loads.len().div_ceil(100) {
+            let _ = writeln!(start, "    load{k}(wire)");
+        }
+        start.push_str(
+            "    let l = listener()\n    let port = port_of(l)\n    let log: Vec<Int> = Vec::new()\n    \
+             let _ = spawn(serve(l, wire, log))\n    canary(port).await\n",
+        );
+        loads = (0..cases.len())
+            .map(|i| format!("fetched({i}, port).await"))
+            .collect();
+        let net = NET_PARTS.replace("@WORDS@", CONNECT_WORDS);
+        let source = program(
+            &[KIND_NAMES, net.as_str(), RESPONSE_PARTS, parts.as_str()],
+            &loads,
+            true,
+            &start,
+            "port",
+            "    println(\"connections ${log.len()}\")\n    exit(0)\n",
+        );
+        let input = |i: usize| cases[i].wire.clone();
+        let (verdicts, other) = match run_program("response", seed, &source, &input, cases.len()) {
+            Ok(run) => run,
+            Err(e) => {
+                failures.push(e);
+                continue;
+            }
+        };
+        let mut ok = 0;
+        let mut slowest = 0;
+        for (i, (c, line)) in cases.iter().zip(&verdicts).enumerate() {
+            let fail = |what: String| failure("response", seed, i, &what, &c.wire);
+            let (ms, verdict) = line.split_once(' ').unwrap_or(("0", line));
+            slowest = slowest.max(ms.parse::<u64>().unwrap_or(u64::MAX));
+            let (head, headers) = head_of(&c.wire);
+            let is_ok = verdict.starts_with("ok ");
+            ok += usize::from(is_ok);
+            if is_ok && head > 65_536 {
+                failures.push(fail(format!(
+                    "{verdict} with a head of {head} bytes, over 64 KiB"
+                )));
+            }
+            if is_ok && headers.len() > 100 {
+                failures.push(fail(format!(
+                    "{verdict} with {} headers, over 100",
+                    headers.len()
+                )));
+            }
+            if is_ok && c.cut {
+                failures.push(fail(format!("{verdict} with its body cut short")));
+            }
+            if let Some(exact) = c.exact {
+                if verdict != exact {
+                    failures.push(fail(format!("{verdict}, not {exact}")));
+                }
+            }
+        }
+        let count = format!("connections {}", cases.len());
+        if !other.contains(&count) {
+            failures.push(format!(
+                "response, seed {seed:#x}: the server's count is not {count} (one an input, no Location followed): {other:?}"
+            ));
+        }
+        println!(
+            "fuzz response seed {seed:#x}: {} responses, ok {}, slowest {slowest} ms, {:.2} s",
+            cases.len(),
+            share(ok, cases.len()),
+            started.elapsed().as_secs_f64()
+        );
+    }
+    report("response", &failures);
+}
+
+// ---------------------------------------------------------------------------
+// 6. The client's URLs, under the runtime's test variable.
+// ---------------------------------------------------------------------------
+
+/// The port a generated URL names the listener by: the program puts the
+/// listener's own in its place.
+const SENTINEL: u16 = 54_321;
+
+/// A URL as the model reads it (6.5a spec §3.3.1, as `url_of` implements it,
+/// `std/http/lib.nova`): where its scheme ends, its scheme and host
+/// lowercased, its port, its target, and whether its host was bracketed.
+struct ModelUrl {
+    scheme_end: usize,
+    scheme: String,
+    host: String,
+    port: u16,
+    target: String,
+    bracketed: bool,
+}
+
+/// The model of the URL grammar: `None` where `url_of` refuses.
+fn url_model(url: &str) -> Option<ModelUrl> {
+    if !url.bytes().all(|b| (33..=126).contains(&b)) {
+        return None;
+    }
+    let scheme_end = url.find("://")?;
+    let scheme = url[..scheme_end].to_ascii_lowercase();
+    if scheme != "http" && scheme != "https" {
+        return None;
+    }
+    let rest = &url[scheme_end + 3..];
+    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
+    let authority = &rest[..end];
+    if authority.contains('@') {
+        return None;
+    }
+    let bracketed = authority.starts_with('[');
+    let (host, port_text) = if bracketed {
+        let close = authority.find(']')?;
+        let after = &authority[close + 1..];
+        let port = match after {
+            "" => None,
+            _ => Some(after.strip_prefix(':')?),
+        };
+        let host = &authority[1..close];
+        let ok = |c: char| c.is_ascii_hexdigit() || c == ':' || c == '.';
+        if host.is_empty() || !host.chars().all(ok) || !host.contains(':') {
+            return None;
+        }
+        (host, port)
+    } else {
+        let (host, port) = match authority.split_once(':') {
+            Some((host, port)) => (host, Some(port)),
+            None => (authority, None),
+        };
+        let ok = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '.';
+        if host.is_empty() || !host.chars().all(ok) {
+            return None;
+        }
+        (host, port)
+    };
+    let port = match port_text {
+        None if scheme == "https" => 443,
+        None => 80,
+        Some(text) => {
+            let digits =
+                !text.is_empty() && text.len() <= 5 && text.bytes().all(|b| b.is_ascii_digit());
+            match text.parse::<u16>() {
+                Ok(port) if digits && port >= 1 => port,
+                _ => return None,
+            }
+        }
+    };
+    let tail = &rest[end..];
+    let tail = &tail[..tail.find('#').unwrap_or(tail.len())];
+    let target = if tail.starts_with('/') {
+        tail.to_string()
+    } else {
+        format!("/{tail}")
+    };
+    Some(ModelUrl {
+        scheme_end,
+        scheme,
+        host: host.to_ascii_lowercase(),
+        port,
+        target,
+        bracketed,
+    })
+}
+
+/// What the client must do with a URL, by what the model says of it, its
+/// host read with its port by Rust's `SocketAddr` parser as the runtime's
+/// `target_of` reads it (spec §3.7 item 6).
+enum UrlKind {
+    /// `InvalidUrl`, and nothing reaches the listener.
+    Refused,
+    /// `Resolve`: `cannot look up <host>: ` and the lookup rule's words.
+    Name(String),
+    /// `Connect`: `cannot connect to <addr>: ` and the connect rule's words.
+    Outside(String),
+    /// `http` to `127.0.0.1` on the listener's port: the listener gets the
+    /// target, which it answers with. The URL's text before and after the
+    /// port.
+    Listener(String, String, String),
+    /// Never written into the program: why.
+    Dropped(&'static str),
+}
+
+fn url_kind(url: &str) -> UrlKind {
+    let Some(u) = url_model(url) else {
+        return UrlKind::Refused;
+    };
+    let shown = if u.host.contains(':') {
+        format!("[{}]", u.host)
+    } else {
+        u.host.clone()
+    };
+    let addr = format!("{shown}:{}", u.port);
+    match addr.parse::<SocketAddr>() {
+        Ok(at) if !at.ip().is_loopback() => UrlKind::Outside(addr),
+        Ok(_) if u.scheme == "http" && u.host == "127.0.0.1" && u.port == SENTINEL => {
+            let before = u.scheme_end + 3 + "127.0.0.1:".len();
+            let after = before + SENTINEL.to_string().len();
+            UrlKind::Listener(
+                url[..before].to_string(),
+                url[after..].to_string(),
+                u.target,
+            )
+        }
+        Ok(_) if u.scheme == "https" => UrlKind::Dropped("https to loopback"),
+        Ok(_) => UrlKind::Dropped("loopback, not the listener"),
+        Err(_) if u.bracketed => UrlKind::Dropped("bracketed, not an address"),
+        Err(_) if u.host == "localhost" => UrlKind::Dropped("localhost"),
+        Err(_) => UrlKind::Name(u.host),
+    }
+}
+
+/// URL atoms (spec §3.7 item 6).
+const URL_ATOMS: [&str; 38] = [
+    "://",
+    ":",
+    "@",
+    "[",
+    "]",
+    "::1",
+    "%",
+    "?",
+    "#",
+    ".",
+    "-",
+    "/",
+    "Example",
+    "EXAMPLE.COM",
+    "localhost",
+    "LocalHost",
+    " ",
+    "\t",
+    "\x01",
+    "\x7f",
+    "é",
+    "0",
+    "65535",
+    "65536",
+    "99999",
+    "00080",
+    "54321",
+    "HTTPS",
+    "https",
+    "http",
+    "ftp",
+    "127.0.0.1",
+    "192.0.2.7",
+    "[2001:db8::7]",
+    "x",
+    "1",
+    "a.b",
+    "::",
+];
+
+/// `url`, edited one to three times: an atom inserted, characters deleted,
+/// one replaced by an atom, one's case changed, or a run doubled.
+fn url_mutate(rng: &mut SplitMix64, url: &str) -> String {
+    let mut cs: Vec<char> = url.chars().collect();
+    for _ in 0..1 + rng.below(3) {
+        let at = rng.below(cs.len() + 1);
+        match rng.below(5) {
+            0 => {
+                let atom: Vec<char> = rng.pick(&URL_ATOMS).chars().collect();
+                cs.splice(at..at, atom);
+            }
+            1 => {
+                let end = (at + 1 + rng.below(3)).min(cs.len());
+                cs.drain(at..end);
+            }
+            2 if at < cs.len() => {
+                let atom: Vec<char> = rng.pick(&URL_ATOMS).chars().collect();
+                cs.splice(at..at + 1, atom);
+            }
+            3 if at < cs.len() => {
+                let c = cs[at];
+                cs[at] = if c.is_ascii_lowercase() {
+                    c.to_ascii_uppercase()
+                } else {
+                    c.to_ascii_lowercase()
+                };
+            }
+            _ => {
+                let end = (at + 1 + rng.below(6)).min(cs.len());
+                let run: Vec<char> = cs[at..end].to_vec();
+                cs.splice(at..at, run);
+            }
+        }
+    }
+    cs.into_iter().collect()
+}
+
+fn url_inputs(seed: u64, drawn: usize) -> Vec<String> {
+    let mut rng = SplitMix64::new(seed);
+    let seeds = [
+        format!("http://127.0.0.1:{SENTINEL}/path?q#f"),
+        String::from("http://example.com/a?b"),
+        String::from("http://192.0.2.7:81/"),
+        String::from("http://[2001:db8::7]/"),
+    ];
+    let mut urls: Vec<String> = seeds.to_vec();
+    // Half the mutations start from the listener's URL, so that a fair
+    // share of the inputs reach it and the target is checked there too.
+    for k in 0..drawn / 2 {
+        let from = if k % 2 == 0 {
+            seeds[0].clone()
+        } else {
+            rng.pick(&seeds).clone()
+        };
+        urls.push(url_mutate(&mut rng, &from));
+    }
+    for _ in 0..drawn - drawn / 2 {
+        let mut s = String::new();
+        if !rng.one_in(4) {
+            s.push_str(rng.pick(&["http", "https", "HTTP", "HTTPS", "ftp", "", "Http"]));
+            s.push_str("://");
+        }
+        for _ in 0..rng.below(8) {
+            s.push_str(rng.pick(&URL_ATOMS));
+        }
+        urls.push(s);
+    }
+    urls
+}
+
+const URL_PARTS: &str = r#"
+async fn answer(conn: TcpStream, mut log: Vec<Int>) {
+    log.push(1)
+    match read_request(conn, Limits::default()).await {
+        Ok(req) => {
+            let body = req.path
+            let head = "HTTP/1.1 200 OK\r\ncontent-length: ${bytes_from_string(body).len()}\r\n\r\n"
+            written(conn, bytes_from_string("${head}${body}")).await
+        }
+        Err(_) => written(conn, bytes_from_string("HTTP/1.1 400 Bad\r\ncontent-length: 0\r\n\r\n")).await
+    }
+    let _ = conn.close().await
+}
+
+async fn serve(l: TcpListener, log: Vec<Int>) {
+    let mut open = true
+    while open {
+        match l.accept().await {
+            Ok(conn) => { let _ = spawn(answer(conn, log)) }
+            Err(_) => open = false
+        }
+    }
+}
+
+async fn sent(i: Int, url: String) {
+    let started = Instant::now()
+    let r = ClientRequest::new(Get, url).timeout_ms(2000).max_redirects(0).send().await
+    let ms = started.elapsed().as_millis()
+    match r {
+        Ok(resp) => {
+            let body = match resp.body.to_string() {
+                Some(s) => s
+                None => "(not UTF-8)"
+            }
+            println("${i} ${ms} ok ${resp.status} ${body}")
+        }
+        Err(e) => println("${i} ${ms} ${kind_name(e.kind)} ${e.message}")
+    }
+}
+
+async fn sent_here(i: Int, before: String, port: Int, after: String) {
+    sent(i, "${before}${port}${after}").await
+}
+"#;
+
+#[test]
+fn the_client_reads_its_fuzz_urls() {
+    let mut failures = Vec::new();
+    for (seed, drawn) in runs("url", 6, URL_DRAWN) {
+        let started = Instant::now();
+        let mut kinds = [0usize; 5];
+        let mut dropped: std::collections::BTreeMap<&str, usize> = Default::default();
+        let mut sent: Vec<(String, UrlKind)> = Vec::new();
+        for url in url_inputs(seed, drawn) {
+            let kind = url_kind(&url);
+            let k = match &kind {
+                UrlKind::Refused => 0,
+                UrlKind::Name(_) => 1,
+                UrlKind::Outside(_) => 2,
+                UrlKind::Listener(..) => 3,
+                UrlKind::Dropped(why) => {
+                    *dropped.entry(why).or_default() += 1;
+                    4
+                }
+            };
+            kinds[k] += 1;
+            if k != 4 {
+                sent.push((url, kind));
+            }
+        }
+        let calls: Vec<String> = sent
+            .iter()
+            .enumerate()
+            .map(|(i, (url, kind))| match kind {
+                UrlKind::Listener(before, after, _) => {
+                    format!(
+                        "sent_here({i}, {}, port, {}).await",
+                        nova_string(before),
+                        nova_string(after)
+                    )
+                }
+                _ => format!("sent({i}, {}).await", nova_string(url)),
+            })
+            .collect();
+        let start = "    let l = listener()\n    let port = port_of(l)\n    let log: Vec<Int> = Vec::new()\n    \
+                     let _ = spawn(serve(l, log))\n    canary(port).await\n";
+        let net = NET_PARTS.replace("@WORDS@", CONNECT_WORDS);
+        let source = program(
+            &[KIND_NAMES, net.as_str(), URL_PARTS],
+            &calls,
+            true,
+            start,
+            "port",
+            "    println(\"connections ${log.len()}\")\n    exit(0)\n",
+        );
+        let input = |i: usize| sent[i].0.as_bytes().to_vec();
+        let (verdicts, other) = match run_program("url", seed, &source, &input, sent.len()) {
+            Ok(run) => run,
+            Err(e) => {
+                failures.push(e);
+                continue;
+            }
+        };
+        let mut slowest_refused = 0;
+        for (i, ((url, kind), line)) in sent.iter().zip(&verdicts).enumerate() {
+            let fail = |what: String| failure("url", seed, i, &what, url.as_bytes());
+            let (ms, verdict) = line.split_once(' ').unwrap_or(("0", line));
+            let ms = ms.parse::<u64>().unwrap_or(u64::MAX);
+            let want = match kind {
+                UrlKind::Refused => {
+                    if !verdict.starts_with("InvalidUrl ") {
+                        failures.push(fail(format!("{verdict}, where the model refuses it")));
+                    }
+                    continue;
+                }
+                UrlKind::Name(host) => format!("Resolve cannot look up {host}: {LOOKUP_WORDS}"),
+                UrlKind::Outside(addr) => {
+                    format!("Connect cannot connect to {addr}: {CONNECT_WORDS}")
+                }
+                UrlKind::Listener(_, _, target) => format!("ok 200 {target}"),
+                UrlKind::Dropped(_) => unreachable!("dropped URLs are not sent"),
+            };
+            if verdict != want {
+                failures.push(fail(format!("{verdict}, where the model says {want}")));
+            }
+            if matches!(kind, UrlKind::Name(_) | UrlKind::Outside(_)) {
+                slowest_refused = slowest_refused.max(ms);
+                if ms >= 1_000 {
+                    failures.push(fail(format!("refused after {ms} ms, not at once")));
+                }
+            }
+        }
+        let count = format!("connections {}", kinds[3]);
+        if !other.contains(&count) {
+            failures.push(format!(
+                "url, seed {seed:#x}: the listener's count is not {count}, the model's: {other:?}"
+            ));
+        }
+        let total = kinds.iter().sum::<usize>();
+        println!(
+            "fuzz url seed {seed:#x}: {total} URLs: refused {}, names {}, outside loopback {}, \
+             the listener {}, dropped {} {dropped:?}; a name or an address outside loopback refused in {slowest_refused} ms at most; {:.2} s",
+            share(kinds[0], total),
+            share(kinds[1], total),
+            share(kinds[2], total),
+            share(kinds[3], total),
+            share(kinds[4], total),
+            started.elapsed().as_secs_f64()
+        );
+    }
+    report("url", &failures);
+}
diff --git a/crates/nova-lexer/tests/lexer_tests.rs b/crates/nova-lexer/tests/lexer_tests.rs
index 22775046..30298d04 100644
--- a/crates/nova-lexer/tests/lexer_tests.rs
+++ b/crates/nova-lexer/tests/lexer_tests.rs
@@ -130,8 +130,17 @@ mod prop {
     use nova_diagnostics::FileDb;
     use nova_lexer::lex;
     use proptest::prelude::*;
+    use proptest::test_runner::RngSeed;
 
     proptest! {
+        // A fixed seed, so that every target CI runs is on fixed seeds (spec
+        // docs/superpowers/specs/2026-12-13-phase-6-6-hardening-design.md
+        // §3.7, R13); 256 cases, as before.
+        #![proptest_config(ProptestConfig {
+            rng_seed: RngSeed::Fixed(0x0006_0006_5EED_0701),
+            ..ProptestConfig::default()
+        })]
+
         #[test]
         fn lex_never_panics(s in ".*") {
             let mut db = FileDb::new();
diff --git a/crates/nova-parser/tests/parser_tests.rs b/crates/nova-parser/tests/parser_tests.rs
index 5bd8a104..e73ccda8 100644
--- a/crates/nova-parser/tests/parser_tests.rs
+++ b/crates/nova-parser/tests/parser_tests.rs
@@ -892,8 +892,17 @@ mod prop {
     use nova_lexer::lex;
     use nova_parser::parse;
     use proptest::prelude::*;
+    use proptest::test_runner::RngSeed;
 
     proptest! {
+        // A fixed seed, so that every target CI runs is on fixed seeds (spec
+        // docs/superpowers/specs/2026-12-13-phase-6-6-hardening-design.md
+        // §3.7, R13); 256 cases, as before.
+        #![proptest_config(ProptestConfig {
+            rng_seed: RngSeed::Fixed(0x0006_0006_5EED_0702),
+            ..ProptestConfig::default()
+        })]
+
         #[test]
         fn parse_never_panics(s in ".*") {
             let mut db = FileDb::new();
````

- [ ] **Step 2: No red here** (decision 69): the targets' subjects are
  there already, the lexer, the parser, `std/json`, `std/regex`, `std/http`
  and Task 4's rules, so the six targets and the comparator's unit test
  pass at once, and the proptests' seeds are a configuration change. Each a
  command of its own:

  ```sh
  dfchk "Task 5 Step 2, before the build"
  cargo build --locked --workspace
  cargo test --locked --workspace --no-run > "$P/exec66/t5-build.txt" 2>&1; echo "exit $?"; grep -c '^warning\|^error' "$P/exec66/t5-build.txt"; grep -c 'Executable tests/fuzz.rs' "$P/exec66/t5-build.txt"
  cleantmp; dfchk "Task 5 Step 2, before the fuzz binary"
  S --test fuzz > "$P/exec66/t5-fuzz.txt" 2>&1; echo "exit $?"; grep -c '^test .* ok$' "$P/exec66/t5-fuzz.txt"; grep '^test result' "$P/exec66/t5-fuzz.txt"
  cleantmp; dfchk "Task 5 Step 2, before the fuzz binary's own lines"
  S --test fuzz -- --nocapture > "$P/exec66/t5-fuzz-nocapture.txt" 2>&1; echo "exit $?"
  grep -c '^fuzz .* seed ' "$P/exec66/t5-fuzz-nocapture.txt"
  cleantmp; dfchk "Task 5 Step 2, before the proptests"
  S --test lexer_tests --test parser_tests -- --exact prop::lex_never_panics prop::parse_never_panics > "$P/exec66/t5-prop.txt" 2>&1; echo "exit $?"; grep '^test result' "$P/exec66/t5-prop.txt"
  ```

  Expected: the build `Finished`, no warning; `exit 0`, `0` and `1`;
  `exit 0`, `7` and `test result: ok. 7 passed; 0 failed; 0 ignored; 0
  measured; 0 filtered out; finished in ...` (12.80 s at the split,
  `4f2dcbf1`; about 10 to 16 s here, decision 80's range, K5's 30 s CI's
  line); then `exit 0` and `12`, a line for each target and seed (six
  targets, two seeds each), such as `fuzz json seed 0x600065eed0201: 2099
  inputs, parsed 184/2099 (8.8%), 0 of them read back in another member
  order, 0.69 s`, each ending with that target's time on that seed (libtest
  prints a test's own lines only under `--nocapture`: decision 66);
  `exit 0` and `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured;
  50 filtered out; finished in ...` and the same with `62 filtered out`:
  two of the three reseeded proptests, by name; the third,
  `prop::lex_never_panics_on_interpolation_soup` in the lexer's block, runs
  in Step 3's `S`. Their reds are the prototype's: part 3's mutants
  (`$P/proto66/p3/mutants/c7-*.log`), part 4's
  (`$P/proto66/p4/mutants/A-*.log`) and the comparator's unit test against
  two stubs (`$P/proto66/p4/red/A1-stub-text-equality.log`,
  `A2-stub-always-equal.log`), each shown again at the last commit by M5.1
  to M5.32 (decision 82). **A target that fails is a finding, not a flake**
  (decision 86): stop, keep the input it names under `TMPDIR`
  (`nova-fuzz-<target>-<seed>-<index>.txt`) and its log, and the main
  session brings it to the user; the JSON target failing even once is such
  a stop. Any other output: stop, record it in the ledger, and ask the main
  session before going on; a test failing outside the task's blocks is
  decision 86's. The replay printed each line as here (2026-12-16): the
  fuzz binary 11.0 s wall, `finished in 9.94s`; each target's time from the
  `--nocapture` run (11.45 s wall, `finished in 11.29s`; its lines' form in
  `$P/plan66/replay/exec66/t5-fuzz-nocapture.txt`), seed `...01` then
  `...02`: the front end 4.93 and 4.28 s (4,920 inputs a seed), JSON 0.69
  and 0.69 s (2,099 inputs; parsed 8.8% and 9.6%; none read back in another
  member order), regex 1.96 and 2.23 s (1,051 patterns; compiled 50.0% and
  50.2%), request heads 1.07 and 1.06 s (2,015; accepted 21.0% and 19.6%),
  response heads 1.03 and 1.05 s (326; `ok` 14.4% and 14.1%), URLs 1.36 and
  1.62 s (1,004; refused 71.0% and 70.7%, names 16.4% and 14.9%, outside
  loopback 2.5% and 3.1%, the listener 8.0% and 8.6%, dropped 2.1% and
  2.7%; the slowest refusal 4 and 18 ms); the proptests 0.16 s wall. It
  read 18,664 MiB at each reading. Then `cleantmp`.
- [ ] **Step 3: The green.** `S` in three runs (prefix `s5`) and
  `SH > "$P/exec66/sh-5.txt" 2>&1` with its build, as the Conventions write
  them, with this step's labels; then Task 1, Step 4's checks from
  `cargo fmt` on and Task 3, Step 5's `inventory.sh --check` and `deny
  check licenses bans sources`, with this step's labels, and this, a
  command of its own:

  ```sh
  grep -c 'Running tests/fuzz.rs' "$P/exec66/s5-c.txt"; awk '/Running tests\/fuzz.rs/ {f = 1} f && /^test result/ {print; exit}' "$P/exec66/s5-c.txt"
  ```

  Expected: `S` `3004 1 9 119`, its runs `1376 1 8` (24), `2 0 0` (22) and
  `1626 0 1` (73), the IPv6 test the one failure (175, 32 and 324 s at the
  split; part 4's suite at `f8dbc2b4`, this tree, gave the same sums); `1`
  and `test result: ok. 7 passed; ...; finished in ...` (11.15 s at the
  split); `SH` `73 passed; 0 failed; 3 ignored` (214.07 s); the checks
  clean, the lock `b21f30d1...`, `0`, `--check` and `cargo-deny` as Task 3
  printed them. Any other output: stop, record it in the ledger, and ask
  the main session before going on; a test failing outside the task's
  blocks is decision 86's. The replay printed each line as here
  (2026-12-16): `S` in 133.2, 1.6 and 273.6 s wall (finished-in sums
  133.00, 0.26 and 273.24 s), `fuzz.rs` in the third run
  `finished in 10.46s`; `SH` 205.02 s; `inventory.sh --check` 6.0 s. It
  read 18,664 MiB before each of `S`'s runs, 16,406 right after the third,
  18,664 before `SH` and 18,574 right after it. Then `cleantmp`.
- [ ] **Step 4: Commit.** The message:

```sh
cat > "$P/exec66/msg-66-t5.txt" <<'EOF'
test: fuzz targets on fixed seeds for the lexer, the parser, JSON, regex, and std/http's request, URL and response parsers

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  Then `git add -A`; `git status --short` lists 1 `A` and 2 `M`; `git
  commit -F "$P/exec66/msg-66-t5.txt"`; `git diff --stat 4f2dcbf1 HEAD -- .
  ':(exclude)docs/superpowers'` prints nothing.

### Task 6: The dependency check, read-only permissions, actions pinned by commit, attestations, and the MSRV job without rust-cache

**Files:** create `.github/workflows/advisories.yml` (51 lines: on the
schedule `41 5 * * *`, on a pull request that changes `Cargo.lock`,
`deny.toml` or the file itself, by hand and by `workflow_call`;
`permissions: contents: read`; one job on Ubuntu, `cargo-deny` at
`CARGO_DENY_VERSION` 0.22.3 installed by `cargo install --locked --root
~/.cargo-deny`, its binary cached by `actions/cache` keyed by the version,
the system and the architecture, then `cargo deny --locked check
advisories`); modify `.github/workflows/ci.yml`
(`permissions: contents: read` at the top; every `uses:` by its commit with
its tag comment; the Dependencies job, the same install and cache, `cargo
deny --locked check licenses bans sources`, `cargo fetch --locked` and
`bash .github/scripts/inventory.sh --check`; the MSRV job without
`Swatinem/rust-cache`, its comment saying why; no advisory check),
`.github/workflows/release.yml` (pins; the `advisories` job calling
`./.github/workflows/advisories.yml` on a `v*` tag, `contents: read`;
`attest` on a `v*` tag, `contents: read`, `id-token: write` and
`attestations: write`, downloading what `publish` downloads, to the same
path, and attesting `release/dist/*` with
`actions/attest-build-provenance`; `publish` needing `prepare`,
`advisories` and `attest`), `.github/workflows/benchmarks.yml`
(`permissions: contents: read` at the top, pins),
`.github/workflows/release-gate.yml` and
`.github/workflows/publish-crates.yml` (pins); tests: `security.rs`'
`the_workflows_are_pinned_read_only_and_wired` and its readers of the
workflows as text (decision 68). 62 pins and one local call (Tech Stack);
the actions' commits read again on 2026-12-16, each the same (ruling (ad)).

- [ ] **Step 1: The tests.** `patch_block t6-tests` (the block below), then
  `git status --short`. Expected: nothing; ` M
  crates/nova-cli/tests/security.rs` alone.

<!-- patch t6-tests -->
````diff
diff --git a/crates/nova-cli/tests/security.rs b/crates/nova-cli/tests/security.rs
index 0aef92b7..17b5cfe9 100644
--- a/crates/nova-cli/tests/security.rs
+++ b/crates/nova-cli/tests/security.rs
@@ -8,9 +8,11 @@
 //! `logos` feature. The dependency inventory:
 //! `docs/security/dependencies.md`'s tables against `Cargo.lock`,
 //! `deny.toml`'s licences and the VS Code extension's lock, and
-//! `THIRD-PARTY-NOTICES` against the crates in `nova`. The files are read
-//! when the tests run, never by `include_str!`, so packaging sees nothing
-//! new; nothing here uses the network.
+//! `THIRD-PARTY-NOTICES` against the crates in `nova`. The workflows
+//! (§3.8 to §3.12): read-only, every action pinned by its commit, and the
+//! dependency check, the advisories and the attestations wired. The files
+//! are read when the tests run, never by `include_str!`, so packaging sees
+//! nothing new; nothing here uses the network.
 
 use std::collections::{BTreeMap, BTreeSet};
 use std::path::{Path, PathBuf};
@@ -1617,3 +1619,588 @@ fn a_root_lint_is_read_from_its_inner_attributes() {
         "warn"
     );
 }
+
+// The workflows (spec §3.8 to §3.12, R30): each file in
+// `.github/workflows/` read as text, by lines, as `release_manifests.rs`
+// reads `release-gate.yml`, since no YAML crate is in the lock. The rules
+// are numbered as the spec numbers them; rule 7, the files the pack step
+// copies, is `install_scripts.rs`'s `pack_copies_what_release_yml_packs`,
+// which holds that test's own `pack` to the same step.
+
+const WORKFLOWS: &str = ".github/workflows";
+
+/// The condition of `release.yml`'s jobs that run on a `v*` tag alone.
+const ON_A_TAG: &str = "github.event_name == 'push' && startsWith(github.ref, 'refs/tags/v')";
+
+/// The jobs that raise the token's permissions above the workflow's
+/// `contents: read`, each with exactly these entries (K6, K8, R15).
+const RAISED: [(&str, &str, &[&str]); 3] = [
+    ("release.yml", "publish", &["contents: write"]),
+    (
+        "release.yml",
+        "attest",
+        &["contents: read", "id-token: write", "attestations: write"],
+    ),
+    ("release.yml", "advisories", &["contents: read"]),
+];
+
+/// `advisories.yml`'s triggers (K14, §3.8).
+const ADVISORIES_ON: [&str; 7] = [
+    "on:",
+    "  schedule:",
+    "    - cron: \"41 5 * * *\"",
+    "  pull_request:",
+    "    paths: [Cargo.lock, deny.toml, .github/workflows/advisories.yml]",
+    "  workflow_dispatch:",
+    "  workflow_call:",
+];
+
+/// `cargo-deny`'s install, from its cache or by `cargo install --locked`
+/// at the pinned version (K2), and its place on `PATH`.
+const INSTALL: &str =
+    "cargo install --locked --root ~/.cargo-deny cargo-deny@\"$CARGO_DENY_VERSION\"";
+const ON_PATH: &str = "echo \"$HOME/.cargo-deny/bin\" >> \"$GITHUB_PATH\"";
+const CACHE_KEY: &str =
+    "key: cargo-deny-${{ env.CARGO_DENY_VERSION }}-${{ runner.os }}-${{ runner.arch }}";
+
+/// The two jobs that check, and the commands each runs, in order (K1,
+/// K14, §3.8): licences, bans and sources and the inventory's `--check`
+/// on every pull request; advisories in their own workflow.
+const CHECKS: [(&str, &str, &[&str]); 2] = [
+    (
+        "ci.yml",
+        "dependencies",
+        &[
+            INSTALL,
+            ON_PATH,
+            "cargo deny --locked check licenses bans sources",
+            "cargo fetch --locked",
+            "bash .github/scripts/inventory.sh --check",
+        ],
+    ),
+    (
+        "advisories.yml",
+        "advisories",
+        &[INSTALL, ON_PATH, "cargo deny --locked check advisories"],
+    ),
+];
+
+fn indent(line: &str) -> usize {
+    line.len() - line.trim_start().len()
+}
+
+/// Whether a line holds YAML: neither blank nor a comment.
+fn is_yaml(line: &str) -> bool {
+    let text = line.trim();
+    !text.is_empty() && !text.starts_with('#')
+}
+
+/// A line's key and value, a list item's `- ` aside.
+fn key_value(line: &str) -> Option<(&str, &str)> {
+    let text = line.trim_start();
+    let text = text.strip_prefix("- ").unwrap_or(text);
+    text.split_once(':').map(|(k, v)| (k.trim(), v.trim()))
+}
+
+/// The YAML lines under line `at`: those after it, indented further, up
+/// to the first that is not.
+fn under(lines: &[&str], at: usize) -> Vec<usize> {
+    let mut out = Vec::new();
+    for (i, line) in lines.iter().enumerate().skip(at + 1) {
+        if is_yaml(line) {
+            if indent(line) <= indent(lines[at]) {
+                break;
+            }
+            out.push(i);
+        }
+    }
+    out
+}
+
+/// The line of the key `name` directly under line `at` (or at the top,
+/// for `None`).
+fn child(lines: &[&str], at: Option<usize>, name: &str) -> Option<usize> {
+    let (depth, candidates) = match at {
+        Some(at) => (indent(lines[at]) + 2, under(lines, at)),
+        None => (0, (0..lines.len()).filter(|&i| is_yaml(lines[i])).collect()),
+    };
+    candidates
+        .into_iter()
+        .find(|&i| indent(lines[i]) == depth && key_value(lines[i]).map(|kv| kv.0) == Some(name))
+}
+
+/// A `permissions:` block's entries: its value when inline, or its lines.
+fn entries(lines: &[&str], at: usize) -> Vec<String> {
+    match key_value(lines[at]) {
+        Some((_, value)) if !value.is_empty() => vec![value.to_string()],
+        _ => under(lines, at)
+            .into_iter()
+            .map(|i| lines[i].trim().to_string())
+            .collect(),
+    }
+}
+
+/// A workflow's jobs: each one's id and line.
+fn jobs<'a>(lines: &[&'a str]) -> Vec<(&'a str, usize)> {
+    let Some(at) = child(lines, None, "jobs") else {
+        return Vec::new();
+    };
+    under(lines, at)
+        .into_iter()
+        .filter(|&i| indent(lines[i]) == 2)
+        .filter_map(|i| key_value(lines[i]).map(|(k, _)| (k, i)))
+        .collect()
+}
+
+/// The commands a job runs, in order: each `run:`'s line, or the lines of
+/// its block.
+fn commands(lines: &[&str], job: usize) -> Vec<String> {
+    let mut out = Vec::new();
+    for i in under(lines, job) {
+        if let Some(("run", value)) = key_value(lines[i]) {
+            if value == "|" {
+                out.extend(
+                    under(lines, i)
+                        .into_iter()
+                        .map(|j| lines[j].trim().to_string()),
+                );
+            } else {
+                out.push(value.to_string());
+            }
+        }
+    }
+    out
+}
+
+/// The `with:` entries of each step in the job at line `job` whose action
+/// is `action`, step by step: `["name: release", "path: release"]`.
+fn step_inputs(lines: &[&str], job: usize, action: &str) -> Vec<Vec<String>> {
+    under(lines, job)
+        .into_iter()
+        .filter(|&i| {
+            matches!(key_value(lines[i]), Some(("uses", v))
+                if v.split('@').next() == Some(action))
+        })
+        .map(|i| {
+            child(lines, Some(i), "with")
+                .map(|w| {
+                    under(lines, w)
+                        .into_iter()
+                        .map(|j| lines[j].trim().to_string())
+                        .collect()
+                })
+                .unwrap_or_default()
+        })
+        .collect()
+}
+
+/// The files the job at line `job` releases: the last word of its `gh
+/// release create` command, its lines joined where they end in `\`.
+fn released(lines: &[&str], job: usize) -> Option<String> {
+    let mut joined: Vec<String> = Vec::new();
+    let mut continued = false;
+    for command in commands(lines, job) {
+        let (text, more) = match command.strip_suffix('\\') {
+            Some(text) => (text.trim_end().to_string(), true),
+            None => (command, false),
+        };
+        match joined.last_mut() {
+            Some(last) if continued => {
+                last.push(' ');
+                last.push_str(&text);
+            }
+            _ => joined.push(text),
+        }
+        continued = more;
+    }
+    joined
+        .iter()
+        .find(|c| c.starts_with("gh release create "))
+        .and_then(|c| c.split_whitespace().last())
+        .map(str::to_string)
+}
+
+/// A tag comment: `v4` to `v4.2.2`, or a branch and the day its commit was
+/// read, `stable, read 2026-12-13`.
+fn is_tag_comment(tag: &str) -> bool {
+    let version = |s: &str| {
+        let parts: Vec<&str> = s.split('.').collect();
+        parts.len() <= 3
+            && parts
+                .iter()
+                .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
+    };
+    match tag.split_once(", read ") {
+        Some((branch, day)) => {
+            !branch.is_empty()
+                && branch
+                    .bytes()
+                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'.')
+                && day.len() == 10
+                && day.bytes().enumerate().all(|(i, b)| match i {
+                    4 | 7 => b == b'-',
+                    _ => b.is_ascii_digit(),
+                })
+        }
+        None => tag.strip_prefix('v').is_some_and(version),
+    }
+}
+
+/// Every rule's breaches in `workflows`, each file's name and text, each
+/// naming the file, the line and the rule.
+fn workflow_problems(root: &Path, workflows: &BTreeMap<String, String>) -> Vec<String> {
+    let mut problems = Vec::new();
+    let mut pins: BTreeMap<(String, String), (String, String)> = BTreeMap::new();
+    for (file, text) in workflows {
+        let lines: Vec<&str> = text.lines().collect();
+        let mut problem = |line: usize, rule: u8, what: String| {
+            problems.push(format!("{file}:{}: rule {rule}: {what}", line + 1));
+        };
+        // 1. The token reads, and no more, unless a job raises it.
+        match child(&lines, None, "permissions") {
+            Some(at) if entries(&lines, at) == ["contents: read"] => {}
+            Some(at) => problem(
+                at,
+                1,
+                format!(
+                    "the top-level permissions are {:?}, not `contents: read` alone",
+                    entries(&lines, at)
+                ),
+            ),
+            None => problem(
+                0,
+                1,
+                String::from("no top-level `permissions: contents: read`"),
+            ),
+        }
+        // 2. Only the jobs that write raise it, by exactly their entries.
+        for (job, at) in jobs(&lines) {
+            let want = RAISED
+                .iter()
+                .find(|(f, j, _)| f == file && *j == job)
+                .map(|(_, _, want)| want.iter().map(|e| e.to_string()).collect::<BTreeSet<_>>());
+            let have = child(&lines, Some(at), "permissions")
+                .map(|p| entries(&lines, p).into_iter().collect::<BTreeSet<_>>());
+            if have != want {
+                problem(
+                    at,
+                    2,
+                    format!(
+                        "the job `{job}` has the permissions {have:?}, and the spec allows \
+                         it {want:?}"
+                    ),
+                );
+            }
+        }
+        for (_, job, _) in RAISED.iter().filter(|(f, _, _)| f == file) {
+            if !jobs(&lines).iter().any(|(j, _)| j == job) {
+                problem(
+                    0,
+                    2,
+                    format!("no job `{job}`, which the spec gives its own permissions"),
+                );
+            }
+        }
+        // 3. Every action by its full commit, its tag in a comment;
+        // dtolnay/rust-toolchain's toolchain written out.
+        for (i, line) in lines.iter().enumerate().filter(|(_, l)| is_yaml(l)) {
+            let Some(("uses", value)) = key_value(line) else {
+                continue;
+            };
+            if let Some(local) = value.strip_prefix("./") {
+                if !(local.starts_with(".github/workflows/") && local.ends_with(".yml"))
+                    || !root.join(local).is_file()
+                {
+                    problem(
+                        i,
+                        3,
+                        format!("`{value}`: not a workflow of this repository"),
+                    );
+                }
+                continue;
+            }
+            let (reference, tag) = value.split_once(" # ").unwrap_or((value, ""));
+            let (action, commit) = reference.split_once('@').unwrap_or((reference, ""));
+            let hex = |b: u8| matches!(b, b'0'..=b'9' | b'a'..=b'f');
+            if commit.len() != 40 || !commit.bytes().all(hex) {
+                problem(
+                    i,
+                    3,
+                    format!("`{reference}`: not pinned by a full commit, 40 lowercase hex digits"),
+                );
+                continue;
+            }
+            if !is_tag_comment(tag) {
+                problem(
+                    i,
+                    3,
+                    format!(
+                        "`{reference}`: no tag in a comment (`# v4`, or `# stable, read \
+                         <day>`), found {tag:?}"
+                    ),
+                );
+                continue;
+            }
+            let here = format!("{file}:{}", i + 1);
+            let pinned = pins
+                .entry((action.to_string(), tag.to_string()))
+                .or_insert_with(|| (commit.to_string(), here));
+            if pinned.0 != commit {
+                problem(
+                    i,
+                    3,
+                    format!(
+                        "`{action}` at `{tag}` is pinned to {commit} here and to {} at {}",
+                        pinned.0, pinned.1
+                    ),
+                );
+            }
+            if action == "dtolnay/rust-toolchain" {
+                let branch = tag.split(',').next().unwrap_or("");
+                let toolchain =
+                    under(&lines, i)
+                        .into_iter()
+                        .find_map(|j| match key_value(lines[j]) {
+                            Some(("toolchain", v)) => Some(v.trim_matches('"').to_string()),
+                            _ => None,
+                        });
+                if toolchain.as_deref() != Some(branch) {
+                    problem(
+                        i,
+                        3,
+                        format!(
+                            "`{action}` pinned at `{branch}` gives the toolchain \
+                             {toolchain:?}, not `{branch}`"
+                        ),
+                    );
+                }
+            }
+        }
+    }
+    let lines_of =
+        |file: &str| -> Option<Vec<&str>> { workflows.get(file).map(|t| t.lines().collect()) };
+    let job_of = |lines: &[&str], job: &str| {
+        jobs(lines)
+            .into_iter()
+            .find(|(j, _)| *j == job)
+            .map(|(_, at)| at)
+    };
+    // 4. One version of cargo-deny, in both workflows that install it.
+    let mut versions = BTreeSet::new();
+    for file in ["ci.yml", "advisories.yml"] {
+        let found: Vec<String> = lines_of(file)
+            .unwrap_or_default()
+            .iter()
+            .filter(|l| is_yaml(l))
+            .filter_map(|l| match key_value(l) {
+                Some(("CARGO_DENY_VERSION", v)) => Some(v.trim_matches('"').to_string()),
+                _ => None,
+            })
+            .collect();
+        let is_version = |v: &String| {
+            let parts: Vec<&str> = v.split('.').collect();
+            parts.len() == 3
+                && parts
+                    .iter()
+                    .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
+        };
+        if found.len() != 1 || !found.iter().all(is_version) {
+            problems.push(format!(
+                "{file}: rule 4: CARGO_DENY_VERSION set {found:?}, not once to a version"
+            ));
+        }
+        versions.extend(found);
+    }
+    if versions.len() > 1 {
+        problems.push(format!(
+            "ci.yml, advisories.yml: rule 4: CARGO_DENY_VERSION differs: {versions:?}"
+        ));
+    }
+    // 5. Advisories on their own triggers, in their own workflow alone; and
+    // each check's commands, the inventory's among them.
+    match lines_of("advisories.yml") {
+        None => problems.push(String::from("advisories.yml: rule 5: no such workflow")),
+        Some(lines) => {
+            let on: Vec<&str> = child(&lines, None, "on")
+                .map(|at| {
+                    std::iter::once(at)
+                        .chain(under(&lines, at))
+                        .map(|i| lines[i].trim_end())
+                        .collect()
+                })
+                .unwrap_or_default();
+            if on != ADVISORIES_ON {
+                problems.push(format!(
+                    "advisories.yml: rule 5: its triggers are {on:#?}, not {ADVISORIES_ON:#?}"
+                ));
+            }
+        }
+    }
+    for (i, line) in lines_of("ci.yml").unwrap_or_default().iter().enumerate() {
+        if is_yaml(line) && line.to_lowercase().contains("advisories") {
+            problems.push(format!(
+                "ci.yml:{}: rule 5: an advisory check in ci.yml: {}",
+                i + 1,
+                line.trim()
+            ));
+        }
+    }
+    for (file, job, want) in CHECKS {
+        let lines = lines_of(file).unwrap_or_default();
+        let Some(at) = job_of(&lines, job) else {
+            problems.push(format!("{file}: rule 5: no job `{job}`"));
+            continue;
+        };
+        let have = commands(&lines, at);
+        if have != want {
+            problems.push(format!(
+                "{file}:{}: rule 5: the job `{job}` runs {have:#?}, not {want:#?}",
+                at + 1
+            ));
+        }
+        if !under(&lines, at)
+            .iter()
+            .any(|&i| lines[i].trim() == CACHE_KEY)
+        {
+            problems.push(format!(
+                "{file}:{}: rule 5: the job `{job}` caches cargo-deny by no `{CACHE_KEY}`",
+                at + 1
+            ));
+        }
+        let runs_on = child(&lines, Some(at), "runs-on")
+            .and_then(|i| key_value(lines[i]))
+            .map(|kv| kv.1);
+        if !runs_on.is_some_and(|r| r.starts_with("ubuntu-")) {
+            problems.push(format!(
+                "{file}:{}: rule 5: the job `{job}` runs on {runs_on:?}, not Ubuntu",
+                at + 1
+            ));
+        }
+    }
+    // 6. The release calls the advisories and attests, on a tag alone, and
+    // waits for both before it publishes.
+    let release = lines_of("release.yml").unwrap_or_default();
+    let value = |job: &str, name: &str| -> Option<String> {
+        let at = job_of(&release, job)?;
+        let line = child(&release, Some(at), name)?;
+        key_value(release[line]).map(|kv| kv.1.to_string())
+    };
+    for job in ["advisories", "attest", "publish"] {
+        if value(job, "if").as_deref() != Some(ON_A_TAG) {
+            problems.push(format!(
+                "release.yml: rule 6: the job `{job}` runs on {:?}, not on a tag alone \
+                 (`{ON_A_TAG}`)",
+                value(job, "if")
+            ));
+        }
+    }
+    if value("advisories", "uses").as_deref() != Some("./.github/workflows/advisories.yml") {
+        problems.push(format!(
+            "release.yml: rule 6: the job `advisories` calls {:?}, not \
+             ./.github/workflows/advisories.yml",
+            value("advisories", "uses")
+        ));
+    }
+    let needs = |job: &str| -> BTreeSet<String> {
+        value(job, "needs")
+            .unwrap_or_default()
+            .trim_matches(|c| c == '[' || c == ']')
+            .split(',')
+            .map(|n| n.trim().to_string())
+            .filter(|n| !n.is_empty())
+            .collect()
+    };
+    for (job, wanted) in [
+        ("attest", &["prepare"][..]),
+        ("publish", &["prepare", "advisories", "attest"][..]),
+    ] {
+        let have = needs(job);
+        if !wanted.iter().all(|w| have.contains(*w)) {
+            problems.push(format!(
+                "release.yml: rule 6: the job `{job}` needs {have:?}, not all of {wanted:?}"
+            ));
+        }
+    }
+    // And `attest` attests what `publish` releases: the artifact `publish`
+    // downloads, to the same path, and the files its `gh release create`
+    // names, read from that command rather than written here again.
+    const DOWNLOAD: &str = "actions/download-artifact";
+    const ATTEST: &str = "actions/attest-build-provenance";
+    if let (Some(attest), Some(publish)) = (job_of(&release, "attest"), job_of(&release, "publish"))
+    {
+        let fetched = step_inputs(&release, publish, DOWNLOAD);
+        let attested = step_inputs(&release, attest, DOWNLOAD);
+        if fetched.is_empty() || attested != fetched {
+            problems.push(format!(
+                "release.yml:{}: rule 6: the job `attest` downloads {attested:?}, not what \
+                 `publish` downloads, {fetched:?}",
+                attest + 1
+            ));
+        }
+        let files = released(&release, publish);
+        let subjects: Vec<String> = step_inputs(&release, attest, ATTEST)
+            .into_iter()
+            .flatten()
+            .filter_map(|e| {
+                e.strip_prefix("subject-path:")
+                    .map(|v| v.trim().to_string())
+            })
+            .collect();
+        match files {
+            None => problems.push(format!(
+                "release.yml:{}: rule 6: the job `publish` runs no `gh release create` that \
+                 names its files",
+                publish + 1
+            )),
+            Some(files) if subjects != [files.clone()] => problems.push(format!(
+                "release.yml:{}: rule 6: the job `attest` attests {subjects:?}, not `{files}`, \
+                 the files `publish` releases",
+                attest + 1
+            )),
+            Some(_) => {}
+        }
+    }
+    // 8. The MSRV job without rust-cache (K15).
+    let ci = lines_of("ci.yml").unwrap_or_default();
+    match job_of(&ci, "msrv") {
+        None => problems.push(String::from("ci.yml: rule 8: no job `msrv`")),
+        Some(at) => {
+            for i in under(&ci, at) {
+                if matches!(key_value(ci[i]), Some(("uses", v)) if v.contains("rust-cache")) {
+                    problems.push(format!(
+                        "ci.yml:{}: rule 8: rust-cache in the MSRV job",
+                        i + 1
+                    ));
+                }
+            }
+        }
+    }
+    problems
+}
+
+/// The workflows are read-only but where a job writes, every action is
+/// pinned by its commit, and the dependency check, the advisories and the
+/// attestations are wired as the spec has them (§3.8 to §3.12, R30).
+#[test]
+fn the_workflows_are_pinned_read_only_and_wired() {
+    let root = root();
+    let dir = root.join(WORKFLOWS);
+    let mut workflows = BTreeMap::new();
+    for entry in std::fs::read_dir(&dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display())) {
+        let path = entry.expect("a workflow's entry").path();
+        let name = path
+            .file_name()
+            .map(|n| n.to_string_lossy().into_owned())
+            .unwrap_or_default();
+        if name.ends_with(".yml") || name.ends_with(".yaml") {
+            workflows.insert(name, read(&path));
+        }
+    }
+    let problems = workflow_problems(&root, &workflows);
+    assert!(
+        problems.is_empty(),
+        "{} breach(es) of the workflows' rules (spec §3.9):\n{}",
+        problems.len(),
+        problems.join("\n")
+    );
+}
````

- [ ] **Step 2: Their failure.** Each a command of its own:

  ```sh
  dfchk "Task 6 Step 2, before the build"
  cargo build --locked --workspace
  cargo test --locked --workspace --no-run > "$P/exec66/t6-fail.txt" 2>&1; echo "exit $?"; grep -c '^warning\|^error' "$P/exec66/t6-fail.txt"
  cleantmp; dfchk "Task 6 Step 2, before security"
  S --test security > "$P/exec66/t6-red.txt" 2>&1; echo "exit $?"
  grep '^test result\|^test .* FAILED$' "$P/exec66/t6-red.txt"
  grep -A1 'panicked at' "$P/exec66/t6-red.txt" | sed 's/^thread .* panicked at/panicked at/'
  for r in 1 2 3 4 5 6 7 8; do printf '%s ' "$(grep -c ": rule $r: " "$P/exec66/t6-red.txt")"; done; echo
  diff <(grep -E ': rule [0-9]: ' "$P/exec66/t6-red.txt") <(grep -E ': rule [0-9]: ' "$P/proto66/p4/red/B1-workflows-today.log") && echo "part 4's list"
  ```

  Expected: the build `Finished`, no warning; `exit 0` and `0`; `exit 101`;
  `test the_workflows_are_pinned_read_only_and_wired ... FAILED` and `test
  result: FAILED. 12 passed; 1 failed; 0 ignored; 0 measured; 0 filtered
  out; finished in ...`; `panicked at
  crates/nova-cli/tests/security.rs:2200:5:` and `72 breach(es) of the
  workflows' rules (spec §3.9):`; `2 2 57 2 3 5 0 1 `: rule 1 twice (no top
  `permissions:` in `benchmarks.yml` and `ci.yml`), rule 2 twice (no
  `attest`, no `advisories` in `release.yml`), rule 3 57 times (every ref
  by tag or branch), rule 4 twice (no `CARGO_DENY_VERSION` in `ci.yml` and
  `advisories.yml`), rule 5 three times (no `advisories.yml`, and so no job
  `advisories`; no job `dependencies` in `ci.yml`), rule 6 five times (the
  tag-only jobs and `publish`'s needs) and rule 8 once, `ci.yml:488: rule
  8: rust-cache in the MSRV job`; rule 7 is `install_scripts.rs`' (ruling
  (s)); then `part 4's list`: the breaches line for line as the prototype's
  (`$P/proto66/p4/red/B1-workflows-today.log`) and the split's at
  `b93421e9`. **None of the block's tests passes before its code**: the
  block is this one test and its helpers; the 12 that pass are Tasks 2 and
  3's, their subjects unchanged (decision 69). Any other output: stop,
  record it in the ledger, and ask the main session before going on; a test
  failing outside the task's blocks is decision 86's. The replay printed
  each line as here, `S --test security` in 2.68 s wall
  (`finished in 0.92s`), and read 18,664 MiB before the build and 18,663
  before the run. Then `cleantmp`.
- [ ] **Step 3: The code.** `patch_block t6-code` (the block below), then
  `git status --short`. Expected: nothing; six ` M` lines
  (`benchmarks.yml`, `ci.yml`, `publish-crates.yml`, `release-gate.yml`,
  `release.yml` and `security.rs`) and `??
  .github/workflows/advisories.yml`.

<!-- patch t6-code -->
````diff
diff --git a/.github/workflows/advisories.yml b/.github/workflows/advisories.yml
new file mode 100644
index 00000000..4b58c51e
--- /dev/null
+++ b/.github/workflows/advisories.yml
@@ -0,0 +1,51 @@
+name: Advisories
+
+# RustSec's advisories against Cargo.lock, by cargo-deny with deny.toml
+# (spec
+# docs/superpowers/specs/2026-12-13-phase-6-6-hardening-design.md
+# §3.6, §3.8; ADR 0069): daily, on a pull request that changes Cargo.lock,
+# deny.toml or this file, by hand from the Actions tab, and called by
+# release.yml on a `v*` tag before the publish, which it gates (K14). Kept
+# apart from ci.yml's Dependencies job, so that an advisory published
+# upstream fails no unrelated pull request: the daily run on `main` is the
+# maintainer's notice. Each run fetches the database afresh. An advisory
+# found is read against Nova and brought to the user, to update the lock or
+# to ignore it in deny.toml with a reason (K13). 05:41 UTC is an arbitrary
+# quiet minute.
+on:
+  schedule:
+    - cron: "41 5 * * *"
+  pull_request:
+    paths: [Cargo.lock, deny.toml, .github/workflows/advisories.yml]
+  workflow_dispatch:
+  workflow_call:
+
+# Only a job that writes is given more; this one does not.
+permissions:
+  contents: read
+
+env:
+  CARGO_TERM_COLOR: always
+
+jobs:
+  # cargo-deny installed as ci.yml's Dependencies job installs it (K2): the
+  # same version, which crates/nova-cli/tests/security.rs holds equal, and
+  # the same cache.
+  advisories:
+    name: Advisories
+    runs-on: ubuntu-latest
+    env:
+      CARGO_DENY_VERSION: "0.22.3"
+    steps:
+      - uses: actions/checkout@11d5960a326750d5838078e36cf38b85af677262 # v4
+      - uses: actions/cache@55cc8345863c7cc4c66a329aec7e433d2d1c52a9 # v6.1.0
+        id: cargo-deny
+        with:
+          path: ~/.cargo-deny
+          key: cargo-deny-${{ env.CARGO_DENY_VERSION }}-${{ runner.os }}-${{ runner.arch }}
+      - name: Install cargo-deny ${{ env.CARGO_DENY_VERSION }}
+        if: steps.cargo-deny.outputs.cache-hit != 'true'
+        run: cargo install --locked --root ~/.cargo-deny cargo-deny@"$CARGO_DENY_VERSION"
+      - run: echo "$HOME/.cargo-deny/bin" >> "$GITHUB_PATH"
+      - name: cargo deny check advisories
+        run: cargo deny --locked check advisories
diff --git a/.github/workflows/benchmarks.yml b/.github/workflows/benchmarks.yml
index ed8e0efd..2733f993 100644
--- a/.github/workflows/benchmarks.yml
+++ b/.github/workflows/benchmarks.yml
@@ -4,14 +4,21 @@ on:
   push:
     branches: [main]
 
+# Only a job that writes is given more; this one does not (spec
+# docs/superpowers/specs/2026-12-13-phase-6-6-hardening-design.md §3.9).
+permissions:
+  contents: read
+
 jobs:
   bench:
     name: Run Benchmarks
     runs-on: ubuntu-latest
     steps:
-      - uses: actions/checkout@v4
-      - uses: dtolnay/rust-toolchain@stable
-      - uses: Swatinem/rust-cache@v2
+      - uses: actions/checkout@11d5960a326750d5838078e36cf38b85af677262 # v4
+      - uses: dtolnay/rust-toolchain@e3de266d830a87de7ef0d2a8fd0427848d6e58f1 # stable, read 2026-12-13
+        with:
+          toolchain: stable
+      - uses: Swatinem/rust-cache@d1527c8f67ef9af357290475d4af4b0fab8f12e0 # v2
       # Runs the workspace's `[[bench]]` targets. Every crate's lib and bin
       # carries `bench = false`, without which `cargo bench` builds them under
       # libtest's harness and that harness rejects `--output-format`.
diff --git a/.github/workflows/ci.yml b/.github/workflows/ci.yml
index e8d9ead9..3a01d617 100644
--- a/.github/workflows/ci.yml
+++ b/.github/workflows/ci.yml
@@ -5,6 +5,15 @@ on:
     branches: [main]
   pull_request:
 
+# Only a job that writes is given more; none here does (spec
+# docs/superpowers/specs/2026-12-13-phase-6-6-hardening-design.md
+# §3.9). Every action below is pinned by its full commit, its tag in a
+# comment (§3.10): `dtolnay/rust-toolchain`'s refs are branches, so each of
+# its steps names its toolchain rather than take the branch's default, and
+# its comment names the branch and the day its commit was read.
+permissions:
+  contents: read
+
 env:
   CARGO_TERM_COLOR: always
   RUST_BACKTRACE: 1
@@ -35,16 +44,17 @@ jobs:
             require_clang: "1"
             clang: clang-18
     steps:
-      - uses: actions/checkout@v4
-      - uses: dtolnay/rust-toolchain@stable
+      - uses: actions/checkout@11d5960a326750d5838078e36cf38b85af677262 # v4
+      - uses: dtolnay/rust-toolchain@e3de266d830a87de7ef0d2a8fd0427848d6e58f1 # stable, read 2026-12-13
         with:
+          toolchain: stable
           components: rustfmt, clippy
-      - uses: Swatinem/rust-cache@v2
+      - uses: Swatinem/rust-cache@d1527c8f67ef9af357290475d4af4b0fab8f12e0 # v2
       # The WASM target's tests run what they build under Node, and must not
       # pass without it (spec
       # docs/superpowers/specs/2026-10-14-phase-4-0-foundations-design.md
       # §9.1).
-      - uses: actions/setup-node@v4
+      - uses: actions/setup-node@49933ea5288caeca8642d1e84afbd3f7d6820020 # v4
         with:
           node-version: 22
       # The golden suite through LLVM (`release_golden_suite`, spec
@@ -181,9 +191,11 @@ jobs:
       # differential ran past the job's lines at opt-level 0 (ADR 0056 §14).
       CARGO_PROFILE_DEV_OPT_LEVEL: "1"
     steps:
-      - uses: actions/checkout@v4
-      - uses: dtolnay/rust-toolchain@stable
-      - uses: Swatinem/rust-cache@v2
+      - uses: actions/checkout@11d5960a326750d5838078e36cf38b85af677262 # v4
+      - uses: dtolnay/rust-toolchain@e3de266d830a87de7ef0d2a8fd0427848d6e58f1 # stable, read 2026-12-13
+        with:
+          toolchain: stable
+      - uses: Swatinem/rust-cache@d1527c8f67ef9af357290475d4af4b0fab8f12e0 # v2
       - name: cargo build (a release runtime embedded in nova)
         run: cargo build --locked --workspace
       - name: cargo test --test selfhost (N on the release runtime)
@@ -285,10 +297,12 @@ jobs:
     # ("Playwright does not support chromium on ubuntu26.04-x64").
     runs-on: ubuntu-24.04
     steps:
-      - uses: actions/checkout@v4
-      - uses: dtolnay/rust-toolchain@stable
-      - uses: Swatinem/rust-cache@v2
-      - uses: actions/setup-node@v4
+      - uses: actions/checkout@11d5960a326750d5838078e36cf38b85af677262 # v4
+      - uses: dtolnay/rust-toolchain@e3de266d830a87de7ef0d2a8fd0427848d6e58f1 # stable, read 2026-12-13
+        with:
+          toolchain: stable
+      - uses: Swatinem/rust-cache@d1527c8f67ef9af357290475d4af4b0fab8f12e0 # v2
+      - uses: actions/setup-node@49933ea5288caeca8642d1e84afbd3f7d6820020 # v4
         with:
           node-version: 22
       # `nova-runtime` too: cargo leaves `libnova_runtime.a` in
@@ -376,13 +390,14 @@ jobs:
     name: Playground
     runs-on: ubuntu-24.04
     steps:
-      - uses: actions/checkout@v4
-      - uses: dtolnay/rust-toolchain@stable
+      - uses: actions/checkout@11d5960a326750d5838078e36cf38b85af677262 # v4
+      - uses: dtolnay/rust-toolchain@e3de266d830a87de7ef0d2a8fd0427848d6e58f1 # stable, read 2026-12-13
         with:
+          toolchain: stable
           targets: wasm32-unknown-unknown
           components: clippy
-      - uses: Swatinem/rust-cache@v2
-      - uses: actions/setup-node@v4
+      - uses: Swatinem/rust-cache@d1527c8f67ef9af357290475d4af4b0fab8f12e0 # v2
+      - uses: actions/setup-node@49933ea5288caeca8642d1e84afbd3f7d6820020 # v4
         with:
           node-version: 22
       - name: Build the compiler for wasm32
@@ -403,7 +418,7 @@ jobs:
         run: node tests/playground/node.mjs "$RUNNER_TEMP/playground"
       - name: The page in Chromium
         run: node tests/browser/playground.mjs "$RUNNER_TEMP/playground" "$RUNNER_TEMP/pw"
-      - uses: actions/upload-artifact@v4
+      - uses: actions/upload-artifact@ea165f8d65b6e75b540449e92b4886f43607fa02 # v4
         if: ${{ !cancelled() && steps.page.outcome == 'success' }}
         with:
           name: playground
@@ -414,9 +429,10 @@ jobs:
     name: Rustfmt
     runs-on: ubuntu-latest
     steps:
-      - uses: actions/checkout@v4
-      - uses: dtolnay/rust-toolchain@stable
+      - uses: actions/checkout@11d5960a326750d5838078e36cf38b85af677262 # v4
+      - uses: dtolnay/rust-toolchain@e3de266d830a87de7ef0d2a8fd0427848d6e58f1 # stable, read 2026-12-13
         with:
+          toolchain: stable
           components: rustfmt
       - run: cargo fmt --all -- --check
 
@@ -439,11 +455,12 @@ jobs:
       matrix:
         os: [ubuntu-latest, windows-latest, macos-latest]
     steps:
-      - uses: actions/checkout@v4
-      - uses: dtolnay/rust-toolchain@stable
+      - uses: actions/checkout@11d5960a326750d5838078e36cf38b85af677262 # v4
+      - uses: dtolnay/rust-toolchain@e3de266d830a87de7ef0d2a8fd0427848d6e58f1 # stable, read 2026-12-13
         with:
+          toolchain: stable
           components: clippy
-      - uses: Swatinem/rust-cache@v2
+      - uses: Swatinem/rust-cache@d1527c8f67ef9af357290475d4af4b0fab8f12e0 # v2
       - run: cargo clippy --locked --all-targets --all-features -- -D warnings
       # `--all-targets` takes only the targets `cargo test` runs, so it
       # skips `tests/selfhost.rs`, whose target says `test = false` (the
@@ -480,12 +497,20 @@ jobs:
       RUSTUP_TOOLCHAIN: "1.78.0"
 
     steps:
-      - uses: actions/checkout@v4
+      - uses: actions/checkout@11d5960a326750d5838078e36cf38b85af677262 # v4
       # wasm32 too, for the playground's check below.
-      - uses: dtolnay/rust-toolchain@1.78
+      - uses: dtolnay/rust-toolchain@0e59212cf88c6551a3acd6a78030b7a19ff88cb8 # 1.78, read 2026-12-13
         with:
+          toolchain: "1.78"
           targets: wasm32-unknown-unknown
-      - uses: Swatinem/rust-cache@v2
+      # No Swatinem/rust-cache here (spec
+      # docs/superpowers/specs/2026-12-13-phase-6-6-hardening-design.md
+      # §3.12; ADR 0063 §14, R6; ADR 0064): its post step runs `cargo
+      # metadata` under 1.78, which cannot parse `assert_cmd` 2.2.1's or
+      # `wit-bindgen` 0.57.1's `edition2024` manifests, so the step failed in
+      # every run and saved a cache of about 1,700 bytes, from which each run
+      # started cold anyway. The checks below compile the workspace from
+      # nothing, each run.
 
       # A job called "MSRV (1.78)" that silently runs a different compiler is
       # worse than no job at all, because it reports success. This step is what
@@ -533,6 +558,47 @@ jobs:
         env:
           RUSTFLAGS: -D warnings
 
+  # The dependency check (spec
+  # docs/superpowers/specs/2026-12-13-phase-6-6-hardening-design.md
+  # §3.6, §3.8; ADR 0069): cargo-deny's licences, bans and sources against
+  # deny.toml, then the dependency inventory's `--check`, which writes
+  # docs/security/dependencies.md's tables and THIRD-PARTY-NOTICES afresh
+  # and fails on any difference from the committed ones. Neither reads the
+  # RustSec database or the index's yank flags, so nothing upstream can fail
+  # this job: it changes with the lock, the manifests, deny.toml and the
+  # committed files alone. RustSec's advisories are advisories.yml's: daily,
+  # on a pull request that changes Cargo.lock or deny.toml, and before each
+  # release, which they gate (K14). cargo-deny is built by `cargo install
+  # --locked` at the version below, on the stable toolchain
+  # rust-toolchain.toml selects, so no toolchain action runs, and its binary
+  # alone is cached, keyed by that version (K2): a new version is a new key.
+  # advisories.yml installs the same version; crates/nova-cli/tests/security.rs
+  # holds the two equal. On Ubuntu: inventory.sh is bash, sed and awk.
+  dependencies:
+    name: Dependencies (licences, bans, sources)
+    runs-on: ubuntu-latest
+    env:
+      CARGO_DENY_VERSION: "0.22.3"
+    steps:
+      - uses: actions/checkout@11d5960a326750d5838078e36cf38b85af677262 # v4
+      - uses: actions/cache@55cc8345863c7cc4c66a329aec7e433d2d1c52a9 # v6.1.0
+        id: cargo-deny
+        with:
+          path: ~/.cargo-deny
+          key: cargo-deny-${{ env.CARGO_DENY_VERSION }}-${{ runner.os }}-${{ runner.arch }}
+      - name: Install cargo-deny ${{ env.CARGO_DENY_VERSION }}
+        if: steps.cargo-deny.outputs.cache-hit != 'true'
+        run: cargo install --locked --root ~/.cargo-deny cargo-deny@"$CARGO_DENY_VERSION"
+      - run: echo "$HOME/.cargo-deny/bin" >> "$GITHUB_PATH"
+      - name: cargo deny check licenses bans sources
+        run: cargo deny --locked check licenses bans sources
+      # inventory.sh reads `cargo tree` and `cargo metadata`, which need every
+      # package downloaded.
+      - name: cargo fetch
+        run: cargo fetch --locked
+      - name: The dependency inventory and THIRD-PARTY-NOTICES are up to date
+        run: bash .github/scripts/inventory.sh --check
+
   # The Phase 3.0 gate (spec
   # docs/superpowers/specs/2026-10-07-phase-3-0-foundations-design.md §8):
   # `nova`, installed with nothing beside it and no NOVA_ variable set,
@@ -547,9 +613,11 @@ jobs:
       matrix:
         os: [ubuntu-latest, windows-latest, macos-latest]
     steps:
-      - uses: actions/checkout@v4
-      - uses: dtolnay/rust-toolchain@stable
-      - uses: Swatinem/rust-cache@v2
+      - uses: actions/checkout@11d5960a326750d5838078e36cf38b85af677262 # v4
+      - uses: dtolnay/rust-toolchain@e3de266d830a87de7ef0d2a8fd0427848d6e58f1 # stable, read 2026-12-13
+        with:
+          toolchain: stable
+      - uses: Swatinem/rust-cache@d1527c8f67ef9af357290475d4af4b0fab8f12e0 # v2
       - name: Install nova from this checkout
         shell: bash
         run: cargo install --locked --path crates/nova-cli --root "$RUNNER_TEMP/nova"
@@ -607,9 +675,11 @@ jobs:
       matrix:
         os: [ubuntu-latest, windows-latest, macos-latest]
     steps:
-      - uses: actions/checkout@v4
-      - uses: dtolnay/rust-toolchain@stable
-      - uses: Swatinem/rust-cache@v2
+      - uses: actions/checkout@11d5960a326750d5838078e36cf38b85af677262 # v4
+      - uses: dtolnay/rust-toolchain@e3de266d830a87de7ef0d2a8fd0427848d6e58f1 # stable, read 2026-12-13
+        with:
+          toolchain: stable
+      - uses: Swatinem/rust-cache@d1527c8f67ef9af357290475d4af4b0fab8f12e0 # v2
       - name: Package the 20 crates, install nova from them, run the gate
         shell: bash
         run: bash .github/scripts/package-gate.sh "$RUNNER_TEMP/package-gate"
@@ -623,12 +693,14 @@ jobs:
     name: VS Code extension
     runs-on: ubuntu-latest
     steps:
-      - uses: actions/checkout@v4
-      - uses: dtolnay/rust-toolchain@stable
-      - uses: Swatinem/rust-cache@v2
+      - uses: actions/checkout@11d5960a326750d5838078e36cf38b85af677262 # v4
+      - uses: dtolnay/rust-toolchain@e3de266d830a87de7ef0d2a8fd0427848d6e58f1 # stable, read 2026-12-13
+        with:
+          toolchain: stable
+      - uses: Swatinem/rust-cache@d1527c8f67ef9af357290475d4af4b0fab8f12e0 # v2
       - name: cargo build -p nova-cli
         run: cargo build --locked -p nova-cli
-      - uses: actions/setup-node@v4
+      - uses: actions/setup-node@49933ea5288caeca8642d1e84afbd3f7d6820020 # v4
         with:
           node-version: 22
           cache: npm
@@ -649,7 +721,7 @@ jobs:
           set -euo pipefail
           version=$(node -p "require('./package.json').version")
           npx vsce package --out "nova-vscode-$version.vsix"
-      - uses: actions/upload-artifact@v4
+      - uses: actions/upload-artifact@ea165f8d65b6e75b540449e92b4886f43607fa02 # v4
         with:
           name: vsix
           path: tools/vscode-nova/*.vsix
diff --git a/.github/workflows/publish-crates.yml b/.github/workflows/publish-crates.yml
index 4a812880..db0aaecd 100644
--- a/.github/workflows/publish-crates.yml
+++ b/.github/workflows/publish-crates.yml
@@ -55,7 +55,7 @@ jobs:
     # hosted runner's job may last 360.
     timeout-minutes: 345
     steps:
-      - uses: actions/checkout@v4
+      - uses: actions/checkout@11d5960a326750d5838078e36cf38b85af677262 # v4
         with:
           persist-credentials: false
       # The input reaches the shell through `env:` only, never pasted into
diff --git a/.github/workflows/release-gate.yml b/.github/workflows/release-gate.yml
index 0c9bcd4d..13158bae 100644
--- a/.github/workflows/release-gate.yml
+++ b/.github/workflows/release-gate.yml
@@ -42,10 +42,12 @@ jobs:
             exit 1
           fi
       # The gate scripts and examples/05-geometry, as the tag has them.
-      - uses: actions/checkout@v4
+      - uses: actions/checkout@11d5960a326750d5838078e36cf38b85af677262 # v4
         with:
           ref: v${{ inputs.version }}
-      - uses: dtolnay/rust-toolchain@stable
+      - uses: dtolnay/rust-toolchain@e3de266d830a87de7ef0d2a8fd0427848d6e58f1 # stable, read 2026-12-13
+        with:
+          toolchain: stable
       # No Swatinem/rust-cache here, unlike CI: a restored cache would fill
       # ~/.cargo/registry before the install, and the nested runtime build
       # must resolve offline from what this install itself downloaded
@@ -117,7 +119,7 @@ jobs:
             exit 1
           fi
       # The gate scripts, as the tag has them.
-      - uses: actions/checkout@v4
+      - uses: actions/checkout@11d5960a326750d5838078e36cf38b85af677262 # v4
         with:
           ref: v${{ inputs.version }}
       # NOVA_VERSION is set for the script alone: gate.sh refuses to run
diff --git a/.github/workflows/release.yml b/.github/workflows/release.yml
index ecc65a1a..65607c1e 100644
--- a/.github/workflows/release.yml
+++ b/.github/workflows/release.yml
@@ -26,7 +26,10 @@ on:
       - tools/vscode-nova/**
       - tools/install/**
 
-# Only `publish` may write to the repository.
+# Only a job that writes is given more: `publish`, the release, and
+# `attest`, the release's attestations (spec
+# docs/superpowers/specs/2026-12-13-phase-6-6-hardening-design.md
+# §3.9, §3.11).
 permissions:
   contents: read
 
@@ -57,15 +60,16 @@ jobs:
             target: x86_64-pc-windows-msvc
             smoke: true
     steps:
-      - uses: actions/checkout@v4
-      - uses: dtolnay/rust-toolchain@stable
+      - uses: actions/checkout@11d5960a326750d5838078e36cf38b85af677262 # v4
+      - uses: dtolnay/rust-toolchain@e3de266d830a87de7ef0d2a8fd0427848d6e58f1 # stable, read 2026-12-13
         with:
+          toolchain: stable
           targets: ${{ matrix.target }}
       # rust-cache's key names the system (Linux) but not the image, so
       # without the runner's label a cache saved on ubuntu-latest could
       # restore build scripts and proc macros linked against glibc 2.39
       # into the ubuntu-22.04 build.
-      - uses: Swatinem/rust-cache@v2
+      - uses: Swatinem/rust-cache@d1527c8f67ef9af357290475d4af4b0fab8f12e0 # v2
         with:
           key: ${{ matrix.os }}
       - name: Build release binary
@@ -237,7 +241,7 @@ jobs:
           } finally {
             Stop-Process -Id $server.Id -Force -ErrorAction SilentlyContinue
           }
-      - uses: actions/upload-artifact@v4
+      - uses: actions/upload-artifact@ea165f8d65b6e75b540449e92b4886f43607fa02 # v4
         with:
           name: archive-${{ matrix.target }}
           path: ${{ env.ARCHIVE }}
@@ -251,8 +255,8 @@ jobs:
     name: Package the VS Code extension
     runs-on: ubuntu-latest
     steps:
-      - uses: actions/checkout@v4
-      - uses: actions/setup-node@v4
+      - uses: actions/checkout@11d5960a326750d5838078e36cf38b85af677262 # v4
+      - uses: actions/setup-node@49933ea5288caeca8642d1e84afbd3f7d6820020 # v4
         with:
           node-version: 22
       - name: Package
@@ -264,7 +268,7 @@ jobs:
           npm run compile
           version=$(node -p "require('./package.json').version")
           npx vsce package --out "nova-vscode-$version.vsix"
-      - uses: actions/upload-artifact@v4
+      - uses: actions/upload-artifact@ea165f8d65b6e75b540449e92b4886f43607fa02 # v4
         with:
           name: archive-vsix
           path: tools/vscode-nova/*.vsix
@@ -278,9 +282,11 @@ jobs:
     name: Write std's documentation site
     runs-on: ubuntu-latest
     steps:
-      - uses: actions/checkout@v4
-      - uses: dtolnay/rust-toolchain@stable
-      - uses: Swatinem/rust-cache@v2
+      - uses: actions/checkout@11d5960a326750d5838078e36cf38b85af677262 # v4
+      - uses: dtolnay/rust-toolchain@e3de266d830a87de7ef0d2a8fd0427848d6e58f1 # stable, read 2026-12-13
+        with:
+          toolchain: stable
+      - uses: Swatinem/rust-cache@d1527c8f67ef9af357290475d4af4b0fab8f12e0 # v2
       - name: Build nova
         run: cargo build --locked -p nova-cli
       - name: Write and pack the site
@@ -293,7 +299,7 @@ jobs:
           (cd "$site" && "$GITHUB_WORKSPACE/target/debug/nova" doc --std)
           mkdir -p dist
           tar -C "$site/target" -czf "dist/nova-std-docs-$version.tar.gz" doc
-      - uses: actions/upload-artifact@v4
+      - uses: actions/upload-artifact@ea165f8d65b6e75b540449e92b4886f43607fa02 # v4
         with:
           name: archive-std-docs
           path: dist/nova-std-docs-*.tar.gz
@@ -304,8 +310,8 @@ jobs:
     needs: [build, vsix, std-docs]
     runs-on: ubuntu-latest
     steps:
-      - uses: actions/checkout@v4
-      - uses: actions/download-artifact@v4
+      - uses: actions/checkout@11d5960a326750d5838078e36cf38b85af677262 # v4
+      - uses: actions/download-artifact@d3f86a106a0bac45b974a628896c90dbdf5c8093 # v4
         with:
           pattern: archive-*
           path: release/dist
@@ -375,21 +381,61 @@ jobs:
             echo "::error::the nova install.sh installed does not carry its runtime library"
             exit 1
           fi
-      - uses: actions/upload-artifact@v4
+      - uses: actions/upload-artifact@ea165f8d65b6e75b540449e92b4886f43607fa02 # v4
         with:
           name: release
           path: release
           if-no-files-found: error
 
+  # RustSec's advisories against Cargo.lock, before the publish, which they
+  # gate: advisories.yml's job, called on a `v*` tag alone (spec
+  # docs/superpowers/specs/2026-12-13-phase-6-6-hardening-design.md
+  # §3.8; K14). The pull requests that run this workflow change how nova is
+  # built or released, which a new advisory has nothing to do with;
+  # advisories.yml runs on those that change Cargo.lock or deny.toml.
+  advisories:
+    name: Advisories
+    if: github.event_name == 'push' && startsWith(github.ref, 'refs/tags/v')
+    permissions:
+      contents: read
+    uses: ./.github/workflows/advisories.yml
+
+  # GitHub's artifact attestations for every file the release publishes,
+  # SHA256SUMS among them, on a `v*` tag alone (spec §3.11; K6, K22): one
+  # build-provenance statement, signed by a short-lived certificate bound to
+  # this run, with no key to keep, which `gh attestation verify` checks. This
+  # job alone holds `id-token: write` and `attestations: write`, and nothing
+  # on a pull request attests, so no build that is not a release gets a
+  # statement. Its first run is the next real release's.
+  attest:
+    name: Attest the release's assets
+    needs: prepare
+    if: github.event_name == 'push' && startsWith(github.ref, 'refs/tags/v')
+    runs-on: ubuntu-latest
+    permissions:
+      contents: read
+      id-token: write
+      attestations: write
+    steps:
+      - uses: actions/download-artifact@d3f86a106a0bac45b974a628896c90dbdf5c8093 # v4
+        with:
+          name: release
+          path: release
+      - uses: actions/attest-build-provenance@4d101475d8b20a2381f78447822ac1eab6504dd8 # v4.2.2
+        with:
+          subject-path: release/dist/*
+
+  # After the advisories and the attestations: an advisory, or an attestation
+  # that fails, stops the release before anything is published.
   publish:
     name: Publish the release
-    needs: prepare
+    needs: [prepare, advisories, attest]
     if: github.event_name == 'push' && startsWith(github.ref, 'refs/tags/v')
     runs-on: ubuntu-latest
     permissions:
       contents: write
     steps:
-      - uses: actions/download-artifact@v4
+      - uses: actions/download-artifact@d3f86a106a0bac45b974a628896c90dbdf5c8093 # v4
         with:
           name: release
           path: release
````

- [ ] **Step 4: The green.** The build, `S` in three runs (prefix `s6`), as
  the Conventions write them, with this step's labels; no `SH`, Task 6
  changing nothing `selfhost.rs` or the differential reads (as the split
  ran it); then Task 1, Step 4's checks from `cargo fmt` on, Task 2, Step
  4's wasm32 Clippy (into `clippy-wasm32-6.txt`) and Task 3, Step 5's
  `inventory.sh --check` and `deny check licenses bans sources`, with this
  step's labels, and these, each a command of its own:

  ```sh
  awk '/Running tests\/security.rs/ {f = 1} f && /^test result/ {print; exit}' "$P/exec66/s6-c.txt"
  cat .github/workflows/*.yml | grep -c 'uses: [^ ]*@[0-9a-f]\{40\} # '
  cat .github/workflows/*.yml | grep 'uses: ' | grep -v '@[0-9a-f]\{40\} # '
  grep -c '^permissions:$' .github/workflows/*.yml
  ```

  Expected: each build `Finished`, no warning; `S` `3005 1 9 119`, its runs
  `1376 1 8` (24), `2 0 0` (22) and `1627 0 1` (73), the IPv6 test the one
  failure (157, 2 and 288 s at the split, `68220868`); `test result: ok. 13
  passed; ...`; the checks clean, the lock `b21f30d1...`, `0`; the wasm32
  Clippy `exit 0`, `0` and `Finished`; `--check` and `cargo-deny` as at
  Task 3; then `62`; `uses: ./.github/workflows/advisories.yml` alone,
  indented as in the file (four spaces, `release.yml`'s `advisories` job);
  and a `:1` for each of the six workflows (their top-level blocks; the
  three job-level ones are indented). Whether GitHub reads each file, and
  resolves each pin, is this pull request's CI (decision 85). Any other
  output: stop, record it in the ledger, and ask the main session before
  going on; a test failing outside the task's blocks is decision 86's. The
  replay printed each line as here (2026-12-16): the builds 0.4 and 0.9 s;
  `S` in 139.6, 1.3 and 262.9 s wall (finished-in sums 139.33, 0.21 and
  262.53 s); `inventory.sh --check` 5.52 s. It read 18,661 MiB before the
  build and each of `S`'s runs, 16,403 right after the third, and 18,661
  before the checks. Then `cleantmp`.
- [ ] **Step 5: Commit.** The message:

```sh
cat > "$P/exec66/msg-66-t6.txt" <<'EOF'
ci: the dependency check, read-only permissions, actions pinned by commit, attestations, and the MSRV job without rust-cache

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  Then `git add -A`; `git status --short` lists 1 `A` and 6 `M`; `git
  commit -F "$P/exec66/msg-66-t6.txt"`; `git diff --stat 68220868 HEAD -- .
  ':(exclude)docs/superpowers'` prints nothing.

### Task 7: The threat model, SECURITY.md, and the pages' citations test

**Files:** create `docs/security/threat-model.md` (619 lines: the 18
surfaces in spec §2.1's order, the plan's ten first, then the dependencies;
each defence ending in what holds it, or marked unheld with why;
`NOVA_TEST_LOOPBACK_ONLY`'s rules); modify `docs/security/unsafe.md` (the
arguments by area, each a pointer to its SAFETY comments and ADR, ruling
(g); its bare file names cited by path), `docs/security/dependencies.md`
(the licences' reasons, the duplicates, the pins, the yanked versions, the
sources, the advisory policy, and the advisories met with the user's
decisions, ruling (x)'s cells among them), `SECURITY.md` ("Verifying a
release", with `gh attestation verify`; "Scope"; "Audits", no external
audit done or booked, K19), `README.md`, `docs/releasing.md` and
`CONTRIBUTING.md`; tests: `security.rs`'
`the_security_pages_cite_what_exists` and `a_span_is_read_as_what_it_cites`
and the citation reader (decision 68). The three pages' "as of" lines carry
the placeholder `2026-12-..`, which `redate.sh` dates in Step 5 (ruling
(u), decision 72); `unsafe.md`'s and `dependencies.md`'s "as of 2026-12-14"
of Tasks 2 and 3 go with it (ruling (ac)).

- [ ] **Step 1: `redate.sh`,** each own day (ruling (u), decision 72), for
  this task's pages and Task 8's records (6.5b's, its places, history and
  base 6.6's; the places are `$P/split66/step1/dates-placeholder.txt`'s 21,
  the history its `dates-kept.txt`'s lines in these files and the two that
  `02072cd0` added to ADR 0069's §14):

```sh
cat > "$P/exec66/redate.sh" <<'NOVA_66_EOF'
#!/usr/bin/env bash
# redate.sh [--check] pages|records DATE: date a commit's own pages and records
# DATE (YYYY-MM-DD, the commit's day in UTC), as the main session's ruling
# (u) has it: the three security pages' "as of" day, ADR 0069's Status and
# every dated note take the day of the commit that writes them. The split
# carries the placeholder 2026-12-.. in each place; this script writes DATE
# there. 6.5b's redate.sh, for 6.6's places and history.
#   pages:   Task 7's commit, three places: docs/security/threat-model.md's
#            "It describes the repository as of DATE, Phase 6.6",
#            unsafe.md's "as of" and DATE ", Phase 6.6 (ADR 0069), from
#            `main` at `1b267032`; the test" on the next line, and
#            dependencies.md's "It describes the repository as of DATE,
#            Phase 6.6 (ADR 0069), from". SECURITY.md, README.md,
#            docs/releasing.md and CONTRIBUTING.md, the task's other files,
#            write no day.
#   records: Task 8's commit, eighteen places: ADR 0069's Status,
#            "Accepted (DATE). Branch `...`"; the plan's 6.6 note,
#            "**Amended DATE (6.6, branch `...`,"; and the notes
#            "**Amended DATE (branch `...`, ADR" in ADRs 0025, 0062, 0063,
#            0064 (two), 0065, 0066, 0067 and 0068 (two), the master spec
#            (two), 10-LEXER.md, 11-PARSER.md and 50-TESTING.md (two). The
#            CHANGELOG's entries carry no day.
# Each place is found by the words around it, never by its date alone, and
# rewritten whatever date (or placeholder) it holds, so the script can run
# again; with --check nothing is written, and a place holding the
# placeholder or another day fails. Then it checks, against 1b267032 (main,
# the spec commit's parent; the spec commit changes no file of either set),
# over the set's files alone: each place holds DATE; no line the set removes
# holds a date; and every other date in the lines it adds is history, each
# found by its own words and exactly as written, whatever DATE is: in
# dependencies.md the cargo-deny check of 2026-12-14, the index cache's day
# and the index's (2026-12-12, 2026-12-13), and the first advisories run,
# the database's day and the user's decisions (2026-12-13, 2026-12-11,
# 2026-12-13); in the CHANGELOG the database's day; in ADR 0069 the spec's
# approval, the prototype's measures, the user's decisions, the first
# advisories run and the database's day, the two toolchain refs' reads, the
# network steps' day, the auto-install's (2026-12-14) and the refs' second
# read (2026-12-16), and the day after which an advisory is new; in the
# plan's note the prototype's measures. A row's pattern may hold more than
# one date, each a group, checked in order. On 2026-12-13, 2026-12-14 or
# 2026-12-16 the history's day could be a record's own: only the words tell
# them apart. Dates in file names (DATE-phase-...) are names, not dates. A
# removed line that holds a date is named by its file and the date, never by
# its text. Run from the repository's root, after the set's block is
# applied, before or after its commit.
set -euo pipefail
MODE=write
if [ "${1:-}" = --check ]; then MODE=check; shift; fi
SET=${1:-}; D=${2:-}
case "$SET" in pages|records) ;; *) echo "usage: redate.sh [--check] pages|records DATE" >&2; exit 1 ;; esac
[[ $D =~ ^20[0-9][0-9]-[01][0-9]-[0-3][0-9]$ ]] && [ "$(date -u -d "$D" +%F 2>/dev/null)" = "$D" ] ||
  { echo "redate: not a date: $D" >&2; exit 1; }
MODE=$MODE SET=$SET D=$D python3 - <<'PY'
import collections, os, re, subprocess, sys
D, MODE, SET = os.environ["D"], os.environ["MODE"], os.environ["SET"]
BASE = "1b267032"
DATE = r"\d{4}-\d{2}-\d{2}"
OWN = r"\d{4}-\d{2}-\d{2}|2026-12-\.\."
B = re.escape("`claude/loving-archimedes-frtf5q-66`")
TMD, UMD, DMD = "docs/security/threat-model.md", "docs/security/unsafe.md", "docs/security/dependencies.md"
ADR, PLAN, CL = "docs/adr/0069-hardening.md", "docs/phase-6-plan.md", "CHANGELOG.md"
MS, LEX, PARSE, TEST = ("nova-spec/00-MASTER-SPEC.md", "nova-spec/10-LEXER.md", "nova-spec/11-PARSER.md",
                        "nova-spec/50-TESTING.md")
A25, A62, A63 = "docs/adr/0025-phase-2-boundary.md", "docs/adr/0062-phase-6-scope.md", "docs/adr/0063-the-playground.md"
A64, A65, A66 = ("docs/adr/0064-the-stability-promise.md", "docs/adr/0065-before-the-freeze.md",
                 "docs/adr/0066-std-regex.md")
A67, A68 = "docs/adr/0067-the-http-client-and-handlers-that-await.md", "docs/adr/0068-https-for-the-http-client.md"
NOTE = r"(?m)^([ \t]*\*\*Amended )(%s)( \(branch %s, ADR)$" % (OWN, B)
SETS = {
    "pages": ([TMD, UMD, DMD, "SECURITY.md", "README.md", "docs/releasing.md", "CONTRIBUTING.md"], [
        ("threat-model.md's day", TMD, r"(?m)^(what is left\. It describes the repository as of )(%s)(, Phase 6\.6)$" % OWN, 1),
        ("unsafe.md's day", UMD, r"(?m)(as of\n)(%s)(, Phase 6\.6 \(ADR 0069\), from `main` at `1b267032`; the test)$" % OWN, 1),
        ("dependencies.md's day", DMD, r"(?m)^(It describes the repository as of )(%s)(, Phase 6\.6 \(ADR 0069\), from)$" % OWN, 1),
    ]),
    "records": ([ADR, CL, PLAN, MS, LEX, PARSE, TEST, A25, A62, A63, A64, A65, A66, A67, A68], [
        ("ADR 0069's Status", ADR, r"(?m)^(Accepted \()(%s)(\)\. Branch %s)$" % (OWN, B), 1),
        ("the plan's 6.6 note", PLAN, r"(?m)^(\*\*Amended )(%s)( \(6\.6, branch %s,)$" % (OWN, B), 1),
    ] + [(f"the notes in {p}", p, NOTE, n) for p, n in
         [(MS, 2), (LEX, 1), (PARSE, 1), (TEST, 2), (A25, 1), (A62, 1), (A63, 1), (A64, 2), (A65, 1), (A66, 1),
          (A67, 1), (A68, 2)]]),
}
# History, each by its words: (file, pattern whose groups are its dates, the dates in order, how many).
G = "(%s)" % DATE
HISTORY = [
    (DMD, r"accepts the file \(checked offline on %s\)\." % G, ("2026-12-14",), 1),
    (DMD, r"index cache of %s and in the index on %s, when they were" % (G, G), ("2026-12-12", "2026-12-13"), 1),
    (DMD, r"\*\*Met so far,\*\* in the first run, on %s, against the database of\n%s \(its commit `9af89d8d`\), "
          r"each decided by the maintainer on\n%s \(ADR 0069\):" % (G, G, G), ("2026-12-13", "2026-12-11", "2026-12-13"), 1),
    (CL, r"database at its commit `9af89d8d`, of %s: eleven" % G, ("2026-12-11",), 1),
    (ADR, r"which the user approved on %s with K20 to K24 applied" % G, ("2026-12-13",), 1),
    (ADR, r"machine on %s, and name no CI run of this pull request" % G, ("2026-12-14",), 1),
    (ADR, r"K1 to K28 of %s and K29 and K30 of\n%s, quoted in the user's words" % (G, G), ("2026-12-13", "2026-12-14"), 1),
    (ADR, r"by the prototype's first run, on %s,\nagainst RustSec's database at its commit `9af89d8d` \(of %s\)" % (G, G),
     ("2026-12-13", "2026-12-11"), 1),
    (ADR, r"`# stable, read %s`" % G, ("2026-12-13",), 1),
    (ADR, r"`# 1\.78, read %s`" % G, ("2026-12-13",), 1),
    (ADR, r"all on\n%s, and no test touches the network" % G, ("2026-12-13",), 1),
    (ADR, r"auto-install downloaded it on %s\. It was found" % G, ("2026-12-14",), 1),
    (ADR, r"read again the same way on %s, as the plan was written" % G, ("2026-12-16",), 1),
    (ADR, r"any finding new since\n%s going to the user before the merge" % G, ("2026-12-13",), 1),
    (PLAN, r"in the prototype on Linux on %s\. This plan's" % G, ("2026-12-14",), 1),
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
NOVA_66_EOF
```

  Then `bash -n "$P/exec66/redate.sh"; echo "exit $?"`. Expected: `exit 0`.
  This plan's draft ran its logic on copies of the split's trees
  (`2d22978e`'s pages, `12af225d`'s records, against `1b267032`'s), in a
  scratch repository: the placeholder fails, the write prints each place
  and history line, a wrong day fails, the day written passes, and so do
  days that are history's own (2026-12-13, 2026-12-14, 2026-12-16).
- [ ] **Step 2: The tests.** `patch_block t7-tests` (the block below), then
  `git status --short`. Expected: nothing; ` M
  crates/nova-cli/tests/security.rs` alone.

<!-- patch t7-tests -->
````diff
diff --git a/crates/nova-cli/tests/security.rs b/crates/nova-cli/tests/security.rs
index 17b5cfe9..bbc25e6b 100644
--- a/crates/nova-cli/tests/security.rs
+++ b/crates/nova-cli/tests/security.rs
@@ -10,7 +10,8 @@
 //! `deny.toml`'s licences and the VS Code extension's lock, and
 //! `THIRD-PARTY-NOTICES` against the crates in `nova`. The workflows
 //! (§3.8 to §3.12): read-only, every action pinned by its commit, and the
-//! dependency check, the advisories and the attestations wired. The files
+//! dependency check, the advisories and the attestations wired. The pages
+//! (§3.1): every file, line and function the security pages cite. The files
 //! are read when the tests run, never by `include_str!`, so packaging sees
 //! nothing new; nothing here uses the network.
 
@@ -2204,3 +2205,292 @@ fn the_workflows_are_pinned_read_only_and_wired() {
         problems.join("\n")
     );
 }
+
+// The pages' citations (spec §3.1, R2): every claim in the security pages
+// ends in the test or the file that holds it, and this test holds the
+// citations themselves to the repository, so that a test renamed or a file
+// moved leaves no page citing nothing.
+
+/// The pages whose citations are held: the three in `docs/security/`, and
+/// `SECURITY.md`, which points an auditor to them.
+const PAGES: [&str; 4] = [
+    "docs/security/threat-model.md",
+    "docs/security/unsafe.md",
+    "docs/security/dependencies.md",
+    "SECURITY.md",
+];
+
+/// The extensions of the files a page names by their paths.
+const CITED: [&str; 16] = [
+    "rs", "nova", "md", "toml", "lock", "yml", "yaml", "sh", "ps1", "c", "js", "mjs", "ts", "json",
+    "html", "txt",
+];
+
+/// What a backticked span of a page cites.
+#[derive(Debug, PartialEq)]
+enum Cite {
+    /// A file or a directory, by its path from the repository's root.
+    Path(String),
+    /// Lines of a file, `path:12` or `path:12-34`, the first and the last.
+    Lines(String, usize, usize),
+    /// A function a file defines, `path::name`.
+    Fn(String, String),
+}
+
+/// Each backticked span of a page outside its fenced code blocks, with
+/// the line it starts on. A span may run over a line's end; it then holds
+/// whitespace and cites nothing.
+fn spans(page: &str) -> Vec<(usize, String)> {
+    let mut fenced = false;
+    let text: Vec<&str> = page
+        .lines()
+        .map(|line| {
+            if line.trim_start().starts_with("```") {
+                fenced = !fenced;
+                ""
+            } else if fenced {
+                ""
+            } else {
+                line
+            }
+        })
+        .collect();
+    let text = text.join("\n");
+    let mut out = Vec::new();
+    let mut line = 1;
+    for (i, part) in text.split('`').enumerate() {
+        if i % 2 == 1 {
+            out.push((line, part.to_string()));
+        }
+        line += part.matches('\n').count();
+    }
+    out
+}
+
+/// What a span cites, if it is a citation: a span made of path characters
+/// whose path either holds a `/` and starts with an entry of the
+/// repository's root, or is a bare name with a cited extension, or carries
+/// a line or a function. Anything else (a command, a Rust path, a licence
+/// such as `MIT/Apache-2.0`, a glob) is not one.
+fn citation(span: &str, root_entries: &BTreeSet<String>) -> Option<Cite> {
+    let path_char = |c: char| c.is_ascii_alphanumeric() || "._-/:".contains(c);
+    if span.is_empty() || !span.chars().all(path_char) || span.starts_with([':', '/']) {
+        return None;
+    }
+    let extension = |p: &str| {
+        p.rsplit('/')
+            .next()
+            .and_then(|name| name.rsplit_once('.'))
+            .is_some_and(|(stem, ext)| !stem.is_empty() && CITED.contains(&ext))
+    };
+    let rooted = |p: &str| match p.split_once('/') {
+        Some((first, _)) => root_entries.contains(first),
+        None => extension(p),
+    };
+    if let Some((path, name)) = span.split_once("::") {
+        let ident = !name.is_empty()
+            && !name.starts_with(|c: char| c.is_ascii_digit())
+            && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
+        return (extension(path) && rooted(path) && ident)
+            .then(|| Cite::Fn(path.to_string(), name.to_string()));
+    }
+    if let Some((path, lines)) = span.rsplit_once(':') {
+        let number = |s: &str| {
+            (!s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
+                .then(|| s.parse::<usize>().ok())
+                .flatten()
+        };
+        let (first, last) = match lines.split_once('-') {
+            Some((a, b)) => (number(a)?, number(b)?),
+            None => (number(lines)?, number(lines)?),
+        };
+        return rooted(path).then(|| Cite::Lines(path.to_string(), first, last));
+    }
+    rooted(span).then(|| Cite::Path(span.trim_end_matches('/').to_string()))
+}
+
+/// Whether `src` defines `fn name`, read with its comments and literals
+/// blanked for Rust, as the inventory reads it, and as written for Nova.
+fn defines(path: &str, src: &str, name: &str) -> bool {
+    let text: Vec<char> = if path.ends_with(".rs") {
+        blank(src)
+    } else {
+        src.chars().collect()
+    };
+    let name: Vec<char> = name.chars().collect();
+    (0..text.len()).any(|i| {
+        let at_word = i == 0 || !is_ident(text[i - 1]);
+        if !at_word || text.get(i..i + 2) != Some(&['f', 'n'][..]) {
+            return false;
+        }
+        let mut j = i + 2;
+        if !text.get(j).is_some_and(|c| c.is_whitespace()) {
+            return false;
+        }
+        while text.get(j).is_some_and(|c| c.is_whitespace()) {
+            j += 1;
+        }
+        text.get(j..j + name.len()) == Some(&name[..])
+            && !text.get(j + name.len()).is_some_and(|&c| is_ident(c))
+    })
+}
+
+/// Every citation of `page`, at `path`, that does not hold, each naming
+/// the page's line and what it cites.
+fn citation_problems(root: &Path, path: &str, page: &str) -> Vec<String> {
+    let root_entries: BTreeSet<String> = std::fs::read_dir(root)
+        .map(|dir| {
+            dir.filter_map(|e| e.ok())
+                .map(|e| e.file_name().to_string_lossy().into_owned())
+                .collect()
+        })
+        .unwrap_or_default();
+    let mut problems = Vec::new();
+    for (line, span) in spans(page) {
+        let Some(cite) = citation(&span, &root_entries) else {
+            continue;
+        };
+        let file = match &cite {
+            Cite::Path(p) | Cite::Lines(p, _, _) | Cite::Fn(p, _) => root.join(p),
+        };
+        let at = format!("{path}:{line}: `{span}`");
+        if !file.exists() {
+            problems.push(format!("{at}: no such file or directory"));
+            continue;
+        }
+        match &cite {
+            Cite::Path(_) => {}
+            Cite::Lines(_, first, last) => {
+                let count = std::fs::read_to_string(&file)
+                    .map(|t| t.lines().count())
+                    .unwrap_or(0);
+                if *first == 0 || first > last || *last > count {
+                    problems.push(format!(
+                        "{at}: lines {first} to {last}, and the file has {count}"
+                    ));
+                }
+            }
+            Cite::Fn(p, name) => {
+                if !std::fs::read_to_string(&file).is_ok_and(|t| defines(p, &t, name)) {
+                    problems.push(format!("{at}: the file defines no `fn {name}`"));
+                }
+            }
+        }
+    }
+    problems
+}
+
+#[test]
+fn a_span_is_read_as_what_it_cites() {
+    let roots: BTreeSet<String> = ["crates", "docs", ".github", ".cargo", "SECURITY.md"]
+        .iter()
+        .map(|s| s.to_string())
+        .collect();
+    let path = |s: &str| Some(Cite::Path(s.to_string()));
+    assert_eq!(
+        citation("crates/a/src/lib.rs", &roots),
+        path("crates/a/src/lib.rs")
+    );
+    assert_eq!(citation("docs/security/", &roots), path("docs/security"));
+    assert_eq!(
+        citation(".github/workflows/ci.yml", &roots),
+        path(".github/workflows/ci.yml")
+    );
+    assert_eq!(citation("deny.toml", &roots), path("deny.toml"));
+    assert_eq!(
+        citation(".cargo/config.toml", &roots),
+        path(".cargo/config.toml")
+    );
+    assert_eq!(
+        citation("crates/a/src/lib.rs:12-34", &roots),
+        Some(Cite::Lines("crates/a/src/lib.rs".into(), 12, 34))
+    );
+    assert_eq!(
+        citation("SECURITY.md:65", &roots),
+        Some(Cite::Lines("SECURITY.md".into(), 65, 65))
+    );
+    assert_eq!(
+        citation("crates/a/tests/t.rs::a_test", &roots),
+        Some(Cite::Fn("crates/a/tests/t.rs".into(), "a_test".into()))
+    );
+    for not_one in [
+        "std::panic::catch_unwind",
+        "MIT/Apache-2.0",
+        "release/dist/*",
+        "refs/tags/v",
+        "contents: read",
+        "#[no_mangle]",
+        "$NOVA_HOME/std/",
+        "~/.cargo-deny",
+        ":166",
+        "nova_lexer::lex",
+        "crates/a/src/lib.rs:x",
+        "wasm32-unknown-unknown",
+        "SHA256SUMS",
+        ".vsix",
+        "./x.rs",
+        "target-dir/x.rs",
+    ] {
+        assert_eq!(citation(not_one, &roots), None, "{not_one}");
+    }
+    let src = "// fn hidden() {}\nconst S: &str = \"fn quoted()\";\npub fn found(x: u8) {}\nfn foundling() {}\n";
+    assert!(defines("x.rs", src, "found"));
+    assert!(defines("x.rs", src, "foundling"));
+    assert!(!defines("x.rs", src, "hidden"));
+    assert!(!defines("x.rs", src, "quoted"));
+    assert!(!defines("x.rs", src, "foun"));
+    let problems = citation_problems(
+        &root(),
+        "page.md",
+        "`Cargo.toml:1` `Cargo.toml:1-99999` `Cargo.toml:0` `crates/nope.rs`\n\
+         `crates/nova-cli/tests/security.rs::a_span_is_read_as_what_it_cites`\n\
+         `crates/nova-cli/tests/security.rs::a_span_is_read`\n",
+    );
+    let count = read(&root().join("Cargo.toml")).lines().count();
+    assert_eq!(
+        problems,
+        [
+            format!("page.md:1: `Cargo.toml:1-99999`: lines 1 to 99999, and the file has {count}"),
+            format!("page.md:1: `Cargo.toml:0`: lines 0 to 0, and the file has {count}"),
+            String::from("page.md:1: `crates/nope.rs`: no such file or directory"),
+            String::from(
+                "page.md:3: `crates/nova-cli/tests/security.rs::a_span_is_read`: the file \
+                 defines no `fn a_span_is_read`"
+            ),
+        ]
+    );
+    let page = "a `crates/x.rs:1` b\n```\n`fenced.rs`\n```\nc `d\ne` `deny.toml`\n";
+    assert_eq!(
+        spans(page),
+        vec![
+            (1, "crates/x.rs:1".to_string()),
+            (5, "d\ne".to_string()),
+            (6, "deny.toml".to_string())
+        ]
+    );
+}
+
+/// Every file, line and function the security pages cite exists: a
+/// backticked path from the repository's root names a file or directory
+/// that is there, `path:12-34` lines within it, and `path::name` a file
+/// that defines `fn name` outside its comments and strings (spec §3.1, R2).
+#[test]
+fn the_security_pages_cite_what_exists() {
+    let root = root();
+    let mut problems = Vec::new();
+    for page in PAGES {
+        match std::fs::read_to_string(root.join(page)) {
+            Ok(text) => {
+                problems.extend(citation_problems(&root, page, &text.replace("\r\n", "\n")))
+            }
+            Err(e) => problems.push(format!("{page}: {e}")),
+        }
+    }
+    assert!(
+        problems.is_empty(),
+        "{} citation(s) in the security pages cite nothing (spec §3.1): cite a file by its \
+         path from the repository's root, and keep each line and function cited there:\n{}",
+        problems.len(),
+        problems.join("\n")
+    );
+}
````

- [ ] **Step 3: Their failure.** Each a command of its own:

  ```sh
  dfchk "Task 7 Step 3, before the build"
  cargo build --locked --workspace
  cargo test --locked --workspace --no-run > "$P/exec66/t7-fail.txt" 2>&1; echo "exit $?"; grep -c '^warning\|^error' "$P/exec66/t7-fail.txt"
  cleantmp; dfchk "Task 7 Step 3, before security"
  S --test security > "$P/exec66/t7-red.txt" 2>&1; echo "exit $?"
  grep '^test result\|^test .* FAILED$' "$P/exec66/t7-red.txt"; grep -c '^test a_span_is_read_as_what_it_cites ... ok$' "$P/exec66/t7-red.txt"
  grep -A7 'panicked at' "$P/exec66/t7-red.txt" | sed 's/^thread .* panicked at/panicked at/'
  ```

  Expected: the build `Finished`, no warning; `exit 0` and `0`; `exit 101`;
  `test the_security_pages_cite_what_exists ... FAILED` and `test result:
  FAILED. 14 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out;
  finished in ...`; `1`; and these eight lines, as the split's at
  `b2c145bc` and part 5's six
  (`$P/proto66/p5/red/B1-citations-before-pages.log`):

  ```
  panicked at crates/nova-cli/tests/security.rs:2489:5:
  6 citation(s) in the security pages cite nothing (spec §3.1): cite a file by its path from the repository's root, and keep each line and function cited there:
  docs/security/threat-model.md: No such file or directory (os error 2)
  docs/security/unsafe.md:45: `gc_stack.c`: no such file or directory
  docs/security/unsafe.md:95: `build.rs`: no such file or directory
  docs/security/unsafe.md:102: `build.rs`: no such file or directory
  docs/security/unsafe.md:111: `security.rs`: no such file or directory
  docs/security/unsafe.md:134: `abi.rs`: no such file or directory
  ```

  **Pass before the docs** (decision 69):
  `a_span_is_read_as_what_it_cites`, the reader on fixed strings in the
  test file (its red part 5's code mutants,
  `$P/proto66/p5/mutants/C9-U1-*.log` to `C9-U5-*.log`, M7.15 to M7.19 at
  the last commit), and Tasks 2, 3 and 6's 13. Any other output: stop,
  record it in the ledger, and ask the main session before going on; a test
  failing outside the task's blocks is decision 86's. The replay printed
  each line as here, `S --test security` in 2.65 s wall
  (`finished in 0.90s`), and read 18,661 MiB before the build and before
  the run. Then `cleantmp`.
- [ ] **Step 4: The docs.** `patch_block t7-docs` (the block below), then
  `git status --short`. Expected: nothing; seven ` M` lines
  (`CONTRIBUTING.md`, `README.md`, `SECURITY.md`, `docs/releasing.md`,
  `docs/security/dependencies.md`, `docs/security/unsafe.md` and
  `security.rs`) and `?? docs/security/threat-model.md`.

<!-- patch t7-docs -->
````diff
diff --git a/CONTRIBUTING.md b/CONTRIBUTING.md
index 5261e5e3..8be30f4d 100644
--- a/CONTRIBUTING.md
+++ b/CONTRIBUTING.md
@@ -97,6 +97,13 @@ decision, as `docs/stability.md` says.
 - Include tests for new functionality
 - Update CHANGELOG.md
 - Update the snapshots when std's API or a command's `--help` changes
+- Update `docs/security/unsafe.md` when you add or remove an `unsafe`,
+  saying what a new one is for; `crates/nova-cli/tests/security.rs` fails
+  until the page matches the code
+- Run `.github/scripts/inventory.sh` after changing `Cargo.lock`, with
+  every package downloaded (`cargo fetch --locked`), and commit what it
+  writes; a licence or a source that `deny.toml` refuses is the
+  maintainer's to allow
 
 ## Security and conduct
 
diff --git a/README.md b/README.md
index 660db218..73ff2d33 100644
--- a/README.md
+++ b/README.md
@@ -37,9 +37,11 @@ to your PATH:
 irm https://github.com/Sakeerin/nova/releases/latest/download/install.ps1 | iex
 ```
 
-Each release also attaches the archives the scripts install from. `nova
-build` and `nova test` need a C linker: `cc` on Linux and macOS, the
-Visual Studio Build Tools on Windows. `nova run` needs nothing else.
+Each release also attaches the archives the scripts install from, each
+with GitHub's attestation from the first release after Phase 6.6 on:
+[`SECURITY.md`](SECURITY.md#verifying-a-release) says how to verify one.
+`nova build` and `nova test` need a C linker: `cc` on Linux and macOS,
+the Visual Studio Build Tools on Windows. `nova run` needs nothing else.
 
 ### Editor support
 
diff --git a/SECURITY.md b/SECURITY.md
index e44933b8..f8c3b728 100644
--- a/SECURITY.md
+++ b/SECURITY.md
@@ -57,20 +57,62 @@ server, the package client, the documentation generator and the dev
 server); std and the runtime, which every program carries (a flaw in
 std's HTTP request parser or JSON reader, for example); the install
 scripts and the release archives (the scripts check an archive against
-the release's `SHA256SUMS`, which shows it is intact, not who made it);
-the VS Code extension; and the playground's sandbox. The Rust crates'
-API is outside the stability promise, but a vulnerability in them is in
-scope.
+the release's `SHA256SUMS`, which shows it is intact, not who made it;
+its attestation shows who did, as "Verifying a release" says); the VS
+Code extension; and the playground's sandbox. The Rust crates' API is
+outside the stability promise, but a vulnerability in them is in scope.
 
 Out of scope: bugs in programs written in Nova; packages in the package
 index, which their authors maintain; N in `selfhost/`, which is not
 shipped; and running a program or its tests, which runs that program's
 code by design.
 
+## Verifying a release
+
+Each file a release publishes, from the first release made after Phase
+6.6 on, has a GitHub artifact attestation: a build-provenance statement
+that this repository's release workflow
+(`.github/workflows/release.yml`), run for the release's tag, made the
+file, signed for that run with no key to keep. It covers the four
+archives, the VS Code extension, std's documentation, the two install
+scripts and `SHA256SUMS`. With the GitHub CLI, for each file:
+
+```sh
+gh attestation verify <file> --repo Sakeerin/nova
+```
+
+An attestation shows where a file was built, not that its code is sound;
+and it covers the release's files, not a `nova` built from crates.io by
+`cargo install`. Since `SHA256SUMS` is attested, and the install scripts
+check the archive they install against it, an attested `SHA256SUMS`
+vouches for the archive the scripts installed. Releases made before
+then have no attestation, only `SHA256SUMS`.
+
 ## Audits
 
-No external security audit has been done. Before `1.0.0` the repository
-adds its own hardening: a threat model, inventories of `unsafe` code and
-of dependencies, fuzzing, and a dependency check in CI. This page will
-say when each is in place, and where an audit's report is, if one is
-done.
+No external security audit has been done, and none is booked. Before
+`1.0.0` the repository has its own hardening, from Phase 6.6 (ADR 0069),
+written for an auditor who has the repository and nothing else:
+- **a threat model,** `docs/security/threat-model.md`: each surface, what
+  defends it and the test or file that holds each defence, and what is
+  left;
+- **the inventories** of `unsafe` code, `docs/security/unsafe.md`, and of
+  dependencies, `docs/security/dependencies.md`, each held to the code
+  and to `Cargo.lock` by a test, and `#![forbid(unsafe_code)]` in every
+  crate with no `unsafe`;
+- **fuzz targets on fixed seeds** in every CI run
+  (`crates/nova-cli/tests/fuzz.rs`): the lexer, the parser, `std/json`,
+  `std/regex`, `std/http`'s request parser, and its client's URL and
+  response-head parsers;
+- **a dependency check,** `cargo-deny` with `deny.toml`: licences, sources
+  and duplicate versions on every pull request; RustSec's advisories
+  daily, on a change to `Cargo.lock` or `deny.toml`, and before each
+  release, which they gate;
+- **`THIRD-PARTY-NOTICES`** in each release archive: the licences of the
+  crates in `nova` and in the runtime every program carries;
+- **attestations** for each release's files (above);
+- **CI's actions pinned** by their commits, and its token read-only but in
+  the jobs that write.
+
+These pages are written for an auditor; if an audit is done, this page
+will link its report and say what was done about each finding.
diff --git a/docs/releasing.md b/docs/releasing.md
index 6e747bd8..09149c7b 100644
--- a/docs/releasing.md
+++ b/docs/releasing.md
@@ -226,21 +226,29 @@ tree that CI had passed on the pull request, but wait for it.
 The tag starts `release.yml`, which builds the four targets (Linux on
 Ubuntu 22.04, failing if its `nova` needs a glibc newer than 2.35),
 smoke-tests three of them, installs the Windows archive with
-`install.ps1` (PATH on) and the Linux one with `install.sh`, and creates
+`install.ps1` (PATH on) and the Linux one with `install.sh`, checks the
+lock against RustSec's advisories (the job **Advisories**, which calls
+`.github/workflows/advisories.yml`), attests every file of the release
+(the job **Attest the release's assets**), and only after both creates
 the GitHub release `v0.3.0` (not a draft, and a prerelease only if the
-version has a `-`). Follow it with `gh run watch`, picking the Release
-run. Then check the release:
+version has a `-`). An advisory, or an attestation that fails, stops the
+release before anything is published. Follow it with `gh run watch`,
+picking the Release run. Then check the release:
 
 ```sh
 gh release view "v$version" --repo Sakeerin/nova --json isPrerelease,assets --jq '.isPrerelease, .assets[].name'
 mkdir "release-$version" && cd "release-$version"
 gh release download "v$version" --repo Sakeerin/nova
 sha256sum --check SHA256SUMS   # macOS: shasum -a 256 --check SHA256SUMS
+for f in *; do gh attestation verify "$f" --repo Sakeerin/nova; done
 curl -sSI https://github.com/Sakeerin/nova/releases/latest | grep -i '^location'
 ```
 
-There are eight assets and `SHA256SUMS`, and every line of the check says
-`OK`:
+There are eight assets and `SHA256SUMS`, every line of the check says
+`OK`, and `gh attestation verify` verifies each of the nine files. The
+first release made after Phase 6.6 is the attestations' first run, and
+this check their first proof (ADR 0069); a release made before then has
+none to verify. The files are:
 
 ```
 nova-0.3.0-aarch64-apple-darwin.tar.gz
diff --git a/docs/security/dependencies.md b/docs/security/dependencies.md
index 48642f81..86d69e3c 100644
--- a/docs/security/dependencies.md
+++ b/docs/security/dependencies.md
@@ -1,17 +1,30 @@
 # The dependency inventory
 
 Every package `Cargo.lock` takes from crates.io, with its licence and where
-it goes, and the npm packages the VS Code extension's `.vsix` ships, as of
-2026-12-14. `crates/nova-cli/tests/security.rs` holds the tables below:
-`the_dependency_inventory_matches_the_lock` checks that the crates table
-lists each crates.io package of `Cargo.lock` once and nothing else, that
-the lock has no other source, that `deny.toml` allows each licence, that
-the npm table is what `tools/vscode-nova/package-lock.json` ships, and that
-the summaries count the tables; `every_crate_in_nova_is_in_the_notices`
-holds `THIRD-PARTY-NOTICES` to the crates in `nova`. Where each package
-goes needs `cargo tree`, so every package downloaded, which a test may not
-assume: CI's Dependencies job holds it, by `.github/scripts/inventory.sh
---check`.
+it goes, and the npm packages the VS Code extension's `.vsix` ships; the
+licences `deny.toml` allows, and why; the duplicates, the pins, the yanked
+versions met, the sources; and the advisories met, with what was decided.
+It describes the repository as of 2026-12-.., Phase 6.6 (ADR 0069), from
+`main` at `1b267032`; the tests below hold its tables to the lock whatever
+the date. Written for an auditor, with `docs/security/threat-model.md` and
+`docs/security/unsafe.md`.
+
+**Held by:**
+`crates/nova-cli/tests/security.rs::the_dependency_inventory_matches_the_lock`,
+which checks that the crates table lists each crates.io package of
+`Cargo.lock` once and nothing else, that the lock has no other source,
+that `deny.toml` allows each licence and that each of its exceptions names
+a crate of the table with that licence, that the npm table is what
+`tools/vscode-nova/package-lock.json` ships, and that the summaries count
+the tables; and
+`crates/nova-cli/tests/security.rs::every_crate_in_nova_is_in_the_notices`,
+which holds `THIRD-PARTY-NOTICES` to the crates in `nova`. Where each
+package goes needs `cargo tree`, so every package downloaded, which a test
+may not assume: CI's Dependencies job holds it
+(`.github/workflows/ci.yml`), by `.github/scripts/inventory.sh --check`,
+which also holds each text of the notices to the crate's own file. The
+licences, bans and sources are also checked by `cargo-deny`, in the same
+job; the advisories by `.github/workflows/advisories.yml` (below).
 
 ## How to update
 
@@ -19,7 +32,9 @@ assume: CI's Dependencies job holds it, by `.github/scripts/inventory.sh
 package downloaded (`cargo fetch --locked`), writes the tables below
 between their markers, and `THIRD-PARTY-NOTICES`. Run it after any change
 to `Cargo.lock` and commit what it writes. A licence or a source that
-`deny.toml` does not allow is the user's to allow.
+`deny.toml` does not allow is the maintainer's to allow, with a reason in
+`deny.toml` and here. The script is bash, cargo, awk and the usual tools
+alone; it runs in about six seconds with the packages downloaded.
 
 ## Where each package goes
 
@@ -90,6 +105,147 @@ when one of its licences is allowed.
 | all | 231 | 125 |
 <!-- end -->
 
+### What `deny.toml` allows
+
+Six code licences, to any crate: MIT, Apache-2.0, Apache-2.0 WITH
+LLVM-exception, ISC, BSD-2-Clause and BSD-3-Clause. They are allowed
+generally, not crate by crate, since the text of every crate linked into
+`nova` reaches `THIRD-PARTY-NOTICES` whatever its licence. Two more, each
+to one crate alone, so that a new crate under either fails the check:
+- **CDLA-Permissive-2.0, to `webpki-roots`:** a data agreement, not a code
+  licence, for the root certificates it carries, whose text ships beside
+  the data in every release archive as `LICENSE-CDLA-PERMISSIVE-2.0` (ADR
+  0068);
+- **Unicode-3.0, to `unicode-ident`:** the licence of the Unicode tables it
+  carries; it is a dependency of the proc macros (`build` above), used at
+  build time and never shipped.
+
+An expression with `OR`, or the old `/` form, passes when one of its
+licences is allowed, so `LGPL-2.1-or-later` (`r-efi`, `dev` alone), `0BSD`,
+`Zlib` and `Unlicense` need nothing; an `AND` needs both. Every workspace
+member is `MIT OR Apache-2.0`. `cargo-deny` 0.22.3 reads every expression
+in the table so, and accepts the file (checked offline on 2026-12-14).
+
+### `THIRD-PARTY-NOTICES`
+
+At the repository's root, and in every release archive beside
+`LICENSE-MIT`, `LICENSE-APACHE` and `LICENSE-CDLA-PERMISSIVE-2.0`
+(`.github/workflows/release.yml:117`; held by
+`crates/nova-cli/tests/install_scripts.rs::pack_copies_what_release_yml_packs`):
+the 125 crates linked into `nova`, the 27 of the runtime marked, each with
+its version, licence expression and repository, then each distinct text
+once, headed by the crates it covers, 64 texts in 129,728 bytes. Build-time,
+`dev`, `other` and `none` packages are not distributed and are left out,
+and so are the playground's wasm, which ships with the site, and the
+`.vsix`'s npm packages. The text for each crate is the crate's own file:
+under `OR`, the first of MIT, Apache-2.0 and the others the crate offers
+and ships a file for; under `AND`, each; any `NOTICE` file always.
+- **Three crates ship no licence file:** `codespan-reporting` 0.11.1
+  (Apache-2.0), `wasm-encoder` 0.243.0 and `wasmtime-jit-icache-coherence`
+  18.0.4. Each takes the text the other crates of the set most often ship
+  for its licence, and says whose: `codespan-reporting` the Apache-2.0
+  text as `ahash` 0.8.12 ships it, `wasm-encoder` the MIT text as `adler2`
+  2.0.1 ships it, and `wasmtime-jit-icache-coherence` the Apache-2.0 WITH
+  LLVM-exception text as `cranelift` 0.105.4 ships it. A crate with no file
+  and no such text elsewhere stops the script, for an entry by hand.
+- **`crossbeam-channel`'s `LICENSE-THIRD-PARTY`** is left out: its four
+  texts (CC-BY-3.0 for a Go example, Go's licence, and Rust's MIT and
+  Apache-2.0) cover `crossbeam-channel-0.5.17/examples/matching.rs`,
+  `crossbeam-channel-0.5.17/tests/golang.rs` and
+  `crossbeam-channel-0.5.17/tests/mpsc.rs` in the crate's package, none of
+  which is compiled into Nova, since its `src/` uses none of them; the
+  crate's own MIT text is in the notices.
+
+The notices are made by the script, not judged by a lawyer.
+
+## Duplicates
+
+Two or more versions of one crate warn on every run and fail none
+(`deny.toml`'s `multiple-versions = "warn"`). Four are warned: `bitflags`
+1.3.2 and 2.13.1; `hashbrown` 0.13.2, 0.14.5 and 0.16.1; `syn` 2.0.119 and
+3.0.3, at build time; and `windows-sys` 0.52.0 and 0.61.2. `getrandom`
+0.2.17 and 0.3.4 are two versions too, but 0.3.4 is a dev-dependency's
+alone, and `cargo-deny` leaves dev-dependencies out of the count by
+default.
+
+## Pins
+
+Exact versions in the manifests, each with its reason in a comment beside
+it:
+- **held by the minimum Rust, 1.78:** `wasm-encoder` and `wasmparser`
+  `=0.243.0` (`Cargo.toml:72-73`), `lsp-server` `=0.7.8`
+  (`Cargo.toml:124`), `pulldown-cmark` `=0.13.6` (`Cargo.toml:137`), and
+  `ureq` `=3.2.1` (`crates/nova-index/Cargo.toml:37`); and
+  `.cargo/config.toml` has Cargo pick, for every other dependency, the
+  newest version whose minimum Rust is 1.78 or less;
+- **held for a record:** `rustls` `=0.23.47`
+  (`crates/nova-runtime/Cargo.toml:58`, and the same as `nova-cli`'s
+  dev-dependency, `crates/nova-cli/Cargo.toml:93`), the newest whose
+  `ring` provider carries no deprecation, and whose error texts the
+  client's messages carry; `webpki-roots` `=1.0.12`
+  (`crates/nova-runtime/Cargo.toml:59`), so the roots never move without
+  a record; and `regex` `=1.13.1` (`crates/nova-cli/Cargo.toml:85`), the
+  oracle `std/regex` is compared with.
+
+## Yanked versions
+
+None is locked now; `cargo-deny`'s advisory check fails on a yanked
+version (`yanked = "deny"`). Met so far: `serde`, `serde_core` and
+`serde_derive` 1.0.229, and `pin-project-lite` 0.2.17, yanked in cargo's
+index cache of 2026-12-12 and in the index on 2026-12-13, when they were
+moved, by `cargo update --precise`, to 1.0.230 and 0.2.19, versions not
+yanked that day, whose minimum Rust is 1.71 and 1.37. `serde`,
+`serde_core` and `pin-project-lite` are in `nova`, the runtime and the
+playground; `serde_derive`, a proc macro, is used at build time.
+
+## Sources
+
+crates.io alone: `Cargo.lock` names no git source and no other registry,
+and `deny.toml` refuses both (`unknown-registry` and `unknown-git`
+`deny`). The workspace's 24 members are path packages; 13
+dev-dependencies are paths alone, which `cargo package` strips, and
+`deny.toml`'s `allow-wildcard-paths` lets them through the ban on
+wildcard versions.
+
+## Advisories
+
+**The policy:** RustSec's database is read against the lock by `cargo
+deny --locked check advisories`, in `.github/workflows/advisories.yml`:
+every day at 05:41 UTC; on a pull request that changes `Cargo.lock`,
+`deny.toml` or the workflow; and in the release workflow before the
+publish, which it gates. `.github/workflows/ci.yml` runs no advisory
+check, so a new
+advisory fails no unrelated pull request. Every kind fails the check:
+a vulnerability, unsoundness, an unmaintained crate, a notice, a yanked
+version. A finding is read against Nova (whether the affected code is
+reached, from the `where` column and the code), and the maintainer
+decides: an update, which changes the lock, or an `ignore` in `deny.toml`
+with its reason; either is entered in the table below, with its date.
+GitHub disables the scheduled runs of a public repository after 60 days
+without activity; the release's check still gates (unheld: nothing
+here watches the schedule).
+
+**Met so far,** in the first run, on 2026-12-13, against the database of
+2026-12-11 (its commit `9af89d8d`), each decided by the maintainer on
+2026-12-13 (ADR 0069):
+
+| advisory | crate, as locked | what | reaches | decision |
+|---|---|---|---|---|
+| RUSTSEC-2026-0346 | `rustls` 0.23.45 | `Debug` of client session values shows TLS secrets | no: only in a session store of an application's own that formats the values with `Debug`; neither Nova nor `ureq` writes one, and `rustls`'s own store, which both keep, leaves the sessions out of its `Debug` | updated to 0.23.47 |
+| RUSTSEC-2026-0347 | `rustls` 0.23.45 | data sent to the outer server after an ECH rejection | no: Nova configures no ECH | updated to 0.23.47 |
+| RUSTSEC-2026-0348 | `rustls` 0.23.45 | brotli certificate decompression allocates up to 1 GiB first | no: no brotli in the lock | updated to 0.23.47 |
+| RUSTSEC-2026-0349 | `rustls` 0.23.45 | an unauthenticated ServerHello downgrades later key exchanges | no: it takes away a post-quantum key exchange, and the `ring` provider has none, only X25519, P-256 and P-384 | updated to 0.23.47 |
+| RUSTSEC-2026-0382 | `rustls-webpki` 0.103.15 | verification may accept distrusted intermediates | `nova` and the runtime | updated to 0.103.17, the lock alone |
+| RUSTSEC-2026-0649 | `serde_json` 1.0.151 | `RawValue` from a `Map` skips validation | no: no crate enables `raw_value` | updated to 1.0.157, the lock alone |
+| RUSTSEC-2026-0650 | `serde_json` 1.0.151 | parsing a `Value` from untrusted input can overflow the stack | no: the key it needs is read only under `raw_value`, as above | updated to 1.0.157, the lock alone |
+| RUSTSEC-2026-0659 | `serde_json` 1.0.151 | a `bool` map key's error message may not be UTF-8 | no: Nova reads no JSON into a map keyed by `bool` | updated to 1.0.157, the lock alone |
+| RUSTSEC-2026-0414 | `pulldown-cmark` 0.13.4 | events grow exponentially with wikilinks on | no: `nova doc` turns on tables and strikethrough alone (`crates/nova-doc/src/markdown.rs:14-16`) | updated to 0.13.6, its pin with it |
+| RUSTSEC-2026-0433 | `pulldown-cmark` 0.13.4 | nested image wikilinks parse in quadratic time | no, as above | updated to 0.13.6, its pin with it |
+| RUSTSEC-2020-0168 | `mach` 0.3.2 | unmaintained: a notice, with no vulnerability | `nova` on macOS, through `cranelift-jit`'s `region` | ignored, `deny.toml` giving the reason: no vulnerability, macOS alone, no safe upgrade |
+
+`rustls` stops at 0.23.47 because 0.23.48 deprecates the `ring` provider,
+which `-D warnings` refuses (ADR 0068's reason for the exact pin).
+
 ## Crates
 
 <!-- inventory: crates -->
@@ -346,3 +502,10 @@ what the extension's `.vsix` ships.
 | vscode-languageserver-textdocument | 1.0.15 | MIT |
 | vscode-languageserver-types | 3.18.4 | MIT |
 <!-- end -->
+
+They are not in `THIRD-PARTY-NOTICES`, which covers `nova` and its
+runtime: the `.vsix` carries them under their own licences, `minimatch`'s
+BlueOak-1.0.0 and `semver`'s ISC among them (unheld: no check reads the
+`.vsix`'s licences). CI also installs three npm tools by exact version, for
+its own runs alone, never shipped: `playwright@1.56.1`, `lighthouse@13.5.0`
+and `binaryen@132.0.0` (`.github/workflows/ci.yml:322`).
diff --git a/docs/security/threat-model.md b/docs/security/threat-model.md
new file mode 100644
index 00000000..4d220df2
--- /dev/null
+++ b/docs/security/threat-model.md
@@ -0,0 +1,619 @@
+# The threat model
+
+What Nova's code and its release defend, against whom, with what, and
+what is left. It describes the repository as of 2026-12-.., Phase 6.6
+(ADR 0069), from `main` at `1b267032`, and is written for an auditor who
+has the repository and nothing else. Its companions are
+`docs/security/unsafe.md`, the `unsafe` inventory and where each area's
+`unsafe` is argued, and `docs/security/dependencies.md`, the dependency
+inventory and the advisories met. `SECURITY.md` says how to report a
+vulnerability and what is in scope.
+
+**The rule:** no claim here says more than the code does. Each defence
+ends in **Held by** and the test or the file that holds it, or is marked
+**unheld**, with why. A test is cited `path::name`, a function of that
+file; a file by its path from the repository's root, with lines where it
+helps. `crates/nova-cli/tests/security.rs::the_security_pages_cite_what_exists`
+holds the citations themselves: each file cited exists, each line range
+lies within its file, and each test cited is a function its file
+defines. That a cited test checks what the sentence says is this page's
+claim, read by a reviewer, not by a test.
+
+## 1. What it covers
+
+- **`nova` and its tools on a developer's machine:** the compiler, the
+  formatter, the language server, the package client, the documentation
+  generator and the dev server.
+- **std and the runtime inside every program `nova` builds:** a native
+  program carries both, so a deployed program's process meets its peers
+  through them.
+- **The playground in a visitor's browser:** the compiler built to
+  wasm32, and the frame a shared program runs in.
+- **The release and the install scripts:** the archives, the VS Code
+  extension, std's documentation, `SHA256SUMS`, and the scripts that
+  install from them.
+- **CI and GitHub:** the workflows, their token and actions, and the
+  repository's settings.
+
+Out of scope, as `SECURITY.md:65-68` has it: bugs in programs written in
+Nova; the packages in the package index, which their authors maintain;
+N, the compiler in `selfhost/`, which is not shipped; and running a
+program or its tests, which runs that program's code by design.
+
+## 2. What is protected, and from whom
+
+- **A developer's machine,** from source and packages they did not write:
+  a dependency, a cloned project, a file opened in an editor. Compiling,
+  formatting, documenting or opening such a file must not run its code
+  (running the program is another matter, §1), crash `nova` in a way
+  that matters, or write outside the project and `$NOVA_HOME`.
+- **A deployed program's process,** from its network peers: a client of
+  a `Server`, a server the client reaches, a peer that lies about TLS.
+  std's parsers and the runtime must refuse what they cannot read, within
+  their limits, without a panic that aborts the process or an unbounded
+  wait or allocation.
+- **A playground visitor's origin,** from a program a shared link holds.
+- **What users install,** from a compromised build, action or dependency.
+- **The maintainer's tokens:** the crates.io token in the GitHub
+  environment `crates-io` (`docs/releasing.md`), the token `nova login`
+  stores for publishing to the index (ADR 0031,
+  `docs/adr/0031-package-index-and-publishing.md`), and the workflows'
+  `GITHUB_TOKEN`.
+
+## 3. The surfaces
+
+The ten the plan names first (`docs/phase-6-plan.md:163-166`), as it
+names them, then the others, each with what an attacker controls, the
+defences, and what is left. "Unheld" marks a defence no test or file
+holds, and "accepted" what is left by an ADR's decision.
+
+### 3.1 `std/http`'s parsing (the server)
+
+**The attacker controls** every byte a client sends to a program's
+`Server`: the request line, the headers, the body, and how slowly they
+arrive.
+
+**Defences:**
+- `parse_request_head` (`std/http/lib.nova:672`) and `read_request`
+  (`std/http/lib.nova:1403`) parse the head through the runtime's
+  `nova_rt_http_parse_request` (`crates/nova-runtime/src/http.rs:164`,
+  `httparse` 1.10.1). A head of at most 8 KiB and 100 headers are hard
+  ceilings in the runtime (`crates/nova-runtime/src/http.rs:45`,
+  `crates/nova-runtime/src/http.rs:53`); a caller's `Limits` can only be
+  stricter, and the body is 1 MiB by default
+  (`std/http/lib.nova:343-363`). **Held by** the goldens
+  `tests/runtime/http_malformed.nova`, `tests/runtime/http_limits.nova`,
+  `tests/runtime/http_partial.nova`, `tests/runtime/http_offsets.nova` and
+  `tests/runtime/http_server_wire.nova`.
+- A request has 10 s to arrive (`std/http/lib.nova:1677`), and one that
+  stalls is dropped at its deadline. **Held by**
+  `crates/nova-cli/tests/run_tests.rs::http_server_example_drops_a_stalled_request_at_its_deadline`.
+- From 6.6, a fuzz target on two fixed seeds, 2,000 request heads a
+  seed, mutated from seed heads and drawn from the protocol's atoms (bare
+  CR and LF, NUL, `0xff`, two `Content-Length`s, 99 to 1,000 headers,
+  heads around 8,192 bytes), each through `parse_request_head` with the default limits
+  and with a 1,024-byte head; no panic, no head over 8,192 bytes or with
+  more than 100 headers accepted, no two different `Content-Length`s
+  accepted, the stricter limits never accepting what the default refuses.
+  **Held by**
+  `crates/nova-cli/tests/fuzz.rs::std_http_parses_its_fuzz_request_heads`.
+
+**Left:** one core, and `FD_SETSIZE` sockets at once on Unix's `select`,
+accepted by ADR 0013 (`docs/adr/0013-io-poller.md`) and ADR 0067 until
+6.9. The limits are checked twice, by the runtime and again by std: a
+change to one of the two alone passes the fuzz target, since the other
+still holds the limit (defence in depth, which the target cannot tell
+apart; ADR 0069).
+
+### 3.2 `std/json`'s depth
+
+**The attacker controls** a JSON text a program parses.
+
+**Defences:**
+- `parse` (`std/json/lib.nova:642`) returns a `JsonError` with the place
+  it stopped, never a panic, and refuses nesting past 128 levels
+  (`std/json/lib.nova:114`). **Held by**
+  `tests/runtime/json_depth_empty.nova`,
+  `tests/runtime/json_depth_leaf.nova` and the goldens
+  `tests/runtime/json_parse_values.nova`,
+  `tests/runtime/json_parse_numbers.nova` and
+  `tests/runtime/json_parse_strings.nova`.
+- `stringify` panics past 100,000 levels, with a message that names why
+  (`std/json/lib.nova:302`), which `parse`'s output cannot reach, and
+  renders a value nested deeper than a stack frame a level would allow.
+  **Held by**
+  `crates/nova-cli/tests/run_tests.rs::json_render_guard_panics_with_a_named_message`
+  and `tests/runtime/json_render_deep.nova`.
+- From 6.6, a fuzz target on two fixed seeds, 2,000 inputs a seed (soups
+  of JSON atoms, mutated documents, nesting of 127 to 130, 500 and 5,000
+  levels, lone surrogates, numbers of 25 digits and `1e400`, control characters, a
+  byte order mark, trailing content, duplicate keys). No panic; an error's
+  place lies within the input; past 128 levels is an error, within it a
+  well-formed input parses; and what parses round-trips: with `t` the
+  text `stringify` gives for it, `stringify(parse(t))` is the same value
+  as `t`, compared as values with object members in any order, since std
+  leaves member order unspecified. **Held by**
+  `crates/nova-cli/tests/fuzz.rs::std_json_survives_its_fuzz_inputs` and,
+  for the comparison,
+  `crates/nova-cli/tests/fuzz.rs::the_json_round_trip_compares_values_with_member_order_free`.
+
+**Left:** a target that accepted every round trip it judged to differ,
+without the comparison, would pass on a correct std, so the comparison's
+use at the call site is held by review alone (unheld; ADR 0069).
+
+### 3.3 `std/crypto` on `ring`
+
+**The attacker controls** the inputs a program hashes, signs or derives
+keys from, and their sizes.
+
+**Defences:** `ring` 0.17 does the cryptography; the runtime caps random
+bytes and PBKDF2's output at 64 KiB a call
+(`crates/nova-runtime/src/crypto.rs:94`,
+`crates/nova-runtime/src/crypto.rs:103`), and no crypto intrinsic can
+panic across the C ABI. **Held by**
+`crates/nova-runtime/src/crypto.rs::no_crypto_intrinsic_can_panic`.
+
+**Left:** `ring`'s own soundness, read by its authors and RustSec's
+advisories (§3.18); no fuzzing of the intrinsics (unheld).
+
+### 3.4 The blog's sessions
+
+**The attacker controls** requests to the example blog
+(`examples/07-fullstack-blog`, ADR 0046,
+`docs/adr/0046-the-blog-and-what-std-gains-for-it.md`): forms, cookies,
+and text a visitor posts.
+
+**Defences:**
+- A comment needs its session's CSRF token. **Held by**
+  `crates/nova-cli/tests/blog_tests.rs::a_comment_needs_its_sessions_csrf_token`.
+- Visitor text comes back escaped, and a script in a title stays text.
+  **Held by** `crates/nova-cli/tests/blog_tests.rs::visitor_text_comes_back_escaped`
+  and, in a browser, `tests/browser/blog.mjs` in CI's Browser job
+  (`.github/workflows/ci.yml:336`).
+- A name no user has takes as long to refuse as a wrong password, and the
+  admin's pages need the admin. **Held by**
+  `crates/nova-cli/tests/blog_tests.rs::a_name_no_user_has_takes_as_long_as_a_wrong_password`
+  and `crates/nova-cli/tests/blog_tests.rs::the_admin_pages_need_the_admin`.
+- The session key must be 32 bytes. **Held by**
+  `crates/nova-cli/tests/blog_tests.rs::a_key_file_without_32_bytes_in_hex_is_refused`.
+
+**Left:** the blog is an example, not a framework; what it shows is that
+std can carry these defences, not that a program written with std has
+them.
+
+### 3.5 The collector and executor
+
+**The attacker controls** nothing of them directly: they run the
+program's own code, so what reaches them is what the program passes
+through std, and a peer's input only through std's parsers (§3.1, §3.2,
+§3.10).
+
+**Defences:**
+- A conservative, non-moving collector and a single-threaded executor,
+  their `unsafe` argued area by area in `docs/security/unsafe.md` (ADRs
+  0009, 0010, 0020 and 0024). Every `unsafe` is in the inventory, and
+  every crate with none forbids it. **Held by**
+  `crates/nova-cli/tests/security.rs::every_unsafe_is_in_the_inventory`;
+  the arguments themselves are **unheld** (no Miri, §5).
+- No exported intrinsic can panic across the C ABI. **Held by** a source
+  scan in each module, the nine listed in `docs/security/unsafe.md`. An
+  index out of bounds or a Nova panic prints its message and aborts the
+  process (`crates/nova-runtime/src/lib.rs:1008-1024`), so nothing runs
+  on after it; the fuzz programs read that line (§3.2, §3.12).
+
+**Left:** no Miri or sanitizer run (unheld, §5); the collector's root
+scan has tests that may flake, run in an advisory step that fails no job
+(`.github/workflows/ci.yml:129-131`, ADR 0010).
+
+### 3.6 `nova dev`
+
+**The attacker controls** a web page in the developer's browser, which
+can send requests to `127.0.0.1`, and a project's files.
+
+**Defences:**
+- The server listens on `127.0.0.1` alone
+  (`crates/nova-cli/src/dev/server.rs:1-8`); the tests reach it there
+  (`crates/nova-cli/tests/dev_tests.rs::it_serves_the_page_and_files_and_refuses_what_it_must`),
+  but none holds that it listens nowhere else (**unheld**).
+- The `Host` header must name the server and its port, against DNS
+  rebinding. **Held by**
+  `crates/nova-cli/src/dev/server.rs::the_host_must_name_the_server_and_its_port`.
+- A path stays inside the output directory: one that leaves it, or holds
+  a backslash or a NUL, is 403, and so is a link out of it. **Held by**
+  `crates/nova-cli/src/dev/server.rs::a_path_that_leaves_the_directory_or_holds_a_backslash_or_nul_is_403`
+  and
+  `crates/nova-cli/src/dev/server.rs::a_link_out_of_the_directory_is_403_and_one_inside_is_served`.
+- A head is at most 16 KiB (`crates/nova-cli/src/dev/server.rs:35`).
+  **Held by** `crates/nova-cli/src/dev/server.rs::a_head_over_16_kib_is_invalid`.
+
+**Left:** `nova dev` builds and serves the project, so a project's own
+code runs in the page, by design (§1).
+
+### 3.7 The WASM shim
+
+**The attacker controls** nothing beyond its own program: a program
+built for the browser is trusted code in its page, and std's DOM
+bindings call the page's JavaScript through externs (ADR 0041,
+`docs/adr/0041-std-dom-and-the-boundary-with-js.md`).
+
+**Defences:** none of its own; the playground puts a shared program in a
+sandboxed frame (§3.9).
+
+**Left:** a site that runs a program it did not write is that site's
+choice (accepted, ADR 0041).
+
+### 3.8 The index and downloads
+
+**The attacker controls** a package's tarball and its index line, if
+they can publish, and anything on the network path, if they can.
+
+**Defences** (ADR 0031, its decision 6):
+- A package's SHA-256 must match the lock's before it is unpacked, and a
+  locked version's checksum never changes. **Held by**
+  `crates/nova-index/tests/sync.rs::a_locked_versions_checksum_never_changes`.
+- At most 100 MiB and 10,000 entries (`crates/nova-index/src/cache.rs:19-22`).
+  **Held by** `crates/nova-index/tests/pack.rs::limits_stop_unpacking`.
+- Entries are files and directories inside the package, with names every
+  system can hold; a symbolic link is refused. **Held by**
+  `crates/nova-index/tests/pack.rs::unpacking_refuses_what_could_escape_or_merge`
+  and `crates/nova-index/tests/pack.rs::a_symbolic_link_is_refused`.
+- At most five redirects (`crates/nova-index/src/http.rs:8`), and the
+  publishing token is sent to GitHub's API hosts alone, never on a
+  redirect (ADR 0031, its decision 8). **Unheld** by a test cited here.
+- A package's manifest takes `package`, `dependencies` and
+  `dev-dependencies` alone (`crates/nova-pm/src/manifest.rs:111`), so it
+  has no build script to run. **Unheld** by a test cited here.
+
+**Left:** the index's integrity is GitHub's; there are no signatures; the
+unpacker and the index's lines are not fuzzed (unheld; §5).
+
+### 3.9 The playground
+
+**The attacker controls** a program a shared link holds, run in a
+visitor's browser.
+
+**Defences:**
+- The page's policy is `default-src 'none'`, with the runner admitted by
+  its hash (`tools/playground/index.html:12`). **Unheld** as a policy:
+  CI's Playground job runs the page under it
+  (`tests/browser/playground.mjs`), which shows the runner's hash is
+  right, not that the policy is strict.
+- Each run is a fresh iframe with `sandbox="allow-scripts"` alone, an
+  opaque origin, its own policy with a nonce and `connect-src 'none'`
+  (`tools/playground/page.js:187-199`). **Held by**
+  `tests/browser/playground.mjs:189-192`, in CI's Playground job, which
+  checks the frame's origin is opaque and its sandbox exactly
+  `allow-scripts`.
+- What a `std/dom` program cannot do in the frame, as the review's probes
+  found in Chromium's headless shell: run a script it inserts, even one
+  carrying the runner's nonce; navigate the frame elsewhere; open a link
+  to `_top` or `_blank`, or send a form; or reach the network (ADR 0063,
+  `docs/adr/0063-the-playground.md:936-949`). The probes are a record,
+  not a test (unheld but for the sandbox's value, above).
+- The compiler crate denies `unsafe_code` but in its C ABI module
+  (`crates/nova-playground/src/lib.rs:15`,
+  `crates/nova-playground/src/abi.rs`). **Held by**
+  `crates/nova-cli/tests/security.rs::every_unsafe_is_in_the_inventory`.
+
+**Left:** a site's project pages share one origin on GitHub Pages, so a
+program run outside the frame could read what the account's other sites
+keep (`docs/phase-6-plan.md:924-926`); the playground never runs a share
+link on open, and runs every program in the frame.
+
+### 3.10 The client
+
+**The attacker controls** a server a program's client reaches, a
+redirect's `Location`, and, where a program builds its URL from input, the
+URL itself.
+
+**Defences:**
+- **The URL parser** (`std/http/lib.nova:3293`) refuses what the grammar
+  does not allow, before any connect. From 6.6, a fuzz target sends 1,000
+  URLs a seed, on two fixed seeds, mutated from four seed URLs and drawn
+  from URL atoms, and checks each against a model of the grammar: refused
+  where the model refuses,
+  `cannot look up <host>` where the host is a name, `cannot connect to
+  <host>:<port>` where it is an address outside loopback, and the target
+  the model gives where it is the test's own listener. **Held by**
+  `crates/nova-cli/tests/fuzz.rs::the_client_reads_its_fuzz_urls`.
+- **The response parser and its walls:** a head of at most 64 KiB
+  (`crates/nova-runtime/src/http.rs:59`), at most 100 headers, and the
+  body limit, 10 MiB by default (`std/http/lib.nova:2362-2366`); a body cut
+  short is an error. **Held by** `tests/runtime/http_client_framing.nova`
+  (the head and trailers past 64 KiB), `tests/runtime/http_client_api.nova`
+  (the body limit) and, from 6.6, 300 responses a seed, on two fixed
+  seeds, from a loopback server, no head over 64 KiB or with more than 100
+  headers and no short body accepted:
+  `crates/nova-cli/tests/fuzz.rs::the_client_reads_its_fuzz_response_heads`.
+- **Redirects:** at most 10 by default; across hosts, `authorization`,
+  `cookie` and `host` are dropped (`std/http/lib.nova:3514-3516`); from
+  `https` to `http` is refused as `Tls` (`std/http/lib.nova:3442`); with
+  `max_redirects(0)` a redirect is returned as it is, never followed.
+  **Held by** `tests/runtime/http_client_redirects.nova`, and the response
+  target, whose server counts one connection an input.
+- **One deadline over every wait,** 30 s by default: the lookup, the
+  connect, the handshake, the head and the body. **Held by**
+  `tests/runtime/http_client_timeouts.nova`.
+- **The lookup thread:** a name is looked up on a thread of the
+  runtime's that touches no Nova object, at most eight at once
+  (`crates/nova-runtime/src/resolve.rs:121`). **Held by**
+  `crates/nova-runtime/src/net.rs::nine_lookups_that_never_end_start_eight_threads_and_the_ninth_waits_at_the_cap`;
+  its soundness argument, ADR 0067's §5
+  (`docs/adr/0067-the-http-client-and-handlers-that-await.md`) and
+  `docs/security/unsafe.md`, is **unheld** by a test.
+- **TLS** (ADR 0068, `docs/adr/0068-https-for-the-http-client.md`):
+  `rustls` on `ring` over the runtime's poller, TLS 1.3 and 1.2, the
+  server's certificate checked against Mozilla's roots, built in from
+  `webpki-roots`; a panic in a step is caught and made a `Tls` failure.
+  **Held by** `tests/runtime/http_client_https.nova`,
+  `tests/runtime/http_client_https_failures.nova` and
+  `crates/nova-runtime/src/tls.rs::a_step_made_to_panic_is_a_tls_failure_and_its_entry_is_gone`.
+  A native program is linked without the code it never calls, so one that
+  does not use the client carries no TLS (ADR 0068).
+- **`NOVA_TEST_TLS_ROOTS`,** a test-only variable naming a file of roots
+  added for loopback peers alone. **Held by**
+  `crates/nova-runtime/src/tls.rs::a_loopback_peer_gets_the_test_roots_and_any_other_peer_the_bundled_roots`.
+  It is outside the stability promise (`docs/stability.md:77-78`);
+  misusing it needs code already running on the machine.
+- **`NOVA_TEST_LOOPBACK_ONLY`,** from 6.6, a test-only variable read by
+  any program `nova` builds, at each lookup and at each address a connect
+  tries. Set and not empty, every lookup but `localhost`'s fails at once,
+  with no thread and no DNS, `cannot look up <host>: NOVA_TEST_LOOPBACK_ONLY
+  is set, so only localhost is looked up`; and every connect to an address
+  outside loopback, IPv4 or IPv6, numeric or looked up, fails before its
+  socket is made, `PermissionDenied`, `NOVA_TEST_LOOPBACK_ONLY is set, so
+  only loopback addresses are connected to`
+  (`crates/nova-runtime/src/resolve.rs:174-207`, and `open_connect`,
+  `crates/nova-runtime/src/net.rs:1231-1232`). It only takes lookups and
+  connects away, never adds a peer, a root or an address, so whoever sets
+  it can at most stop a program's lookups and connects, and setting a
+  program's environment already needs code running on the machine. Nova's
+  own fuzz programs run under it, so that no fuzzed URL reaches DNS or
+  leaves the machine. It is outside the promise (`docs/stability.md:77-78`)
+  and documented in `crates/nova-runtime/src/resolve.rs`'s module doc,
+  ADR 0069 and this page alone, not in the docs that serve programs.
+  **Held by**
+  `crates/nova-runtime/src/resolve.rs::only_localhost_is_looked_up_under_the_test_variable`,
+  `crates/nova-runtime/src/resolve.rs::only_loopback_addresses_may_be_connected_to_under_the_test_variable`,
+  `crates/nova-runtime/src/resolve.rs::the_test_variable_is_read_from_the_environment`
+  and
+  `crates/nova-runtime/src/net.rs::a_connect_outside_loopback_is_refused_before_any_socket`;
+  and in a built program by the canary of the two fuzz programs that
+  connect, which ask for `http://0.0.0.0:<port>/` before any input and
+  stop unless the connect rule refuses it.
+
+**Left** (ADR 0068): the roots go stale in a built program, which keeps
+the roots of the `nova` that built it until it is rebuilt
+(`docs/stability.md:177-178`); no revocation check, no system store, no
+pinning (accepted, ADR 0068). A lookup rule broken in a built program
+alone, its code the same as in the unit tests' build but for their seam,
+would send the URL target's accepted names to the system's resolver; the
+unit tests hold the rule, and nothing holds it in a built program
+(unheld).
+
+### 3.11 The compiler on untrusted source
+
+**The attacker controls** a source file `nova` compiles, formats,
+documents or opens in an editor: a dependency's, a cloned project's.
+
+**Defences:**
+- The lexer takes `&str` (`crates/nova-lexer/src/lib.rs::lex`), so a file
+  that is not UTF-8 is refused before it; the parser
+  (`crates/nova-parser/src/lib.rs::parse`) stops at 128 levels of nesting
+  with P0002 (`crates/nova-parser/src/lib.rs:42`, ADR 0052); both run on a
+  64 MB thread (`crates/nova-driver/src/lib.rs:774`). **Held by**
+  `crates/nova-parser/tests/depth.rs::every_kind_of_nesting_parses_at_the_limit`.
+- The lexer and the parser never panic: on random text, by three
+  proptests, on fixed seeds from 6.6; and on the differential's fuzz
+  inputs, S0's front end run as a subprocess in CI's Selfhost job.
+  **Held by** `crates/nova-lexer/tests/lexer_tests.rs::lex_never_panics`,
+  `crates/nova-lexer/tests/lexer_tests.rs::lex_never_panics_on_interpolation_soup`,
+  `crates/nova-parser/tests/parser_tests.rs::parse_never_panics` and
+  `crates/nova-cli/tests/selfhost/fuzz.rs`.
+- From 6.6, an in-process target on two fixed seeds: 4,000 soups a seed,
+  mutations of std's 26 sources, every kind of nesting at 127, 128, 129,
+  1,000 and 20,000 levels, and a hostile set (50,000 unbalanced brackets, 20,000
+  comment openers, sums and method chains of 20,000 terms, random bytes
+  made text). No panic, no input past 5 s; the tokens end in one `Eof`;
+  every span lies within the source; a nesting past 128 gives P0002 once,
+  and one within it none. **Held by**
+  `crates/nova-cli/tests/fuzz.rs::the_lexer_and_the_parser_survive_their_fuzz_inputs`.
+
+**Left:** no bound on a whole compile's time or memory past the front
+end; a `nova` panic is exit 101, "a bug to report"
+(`docs/stability.md:49-50`); the type checker has no target of its own,
+its inputs fed by the differential's mutators in the Selfhost job
+(accepted, ADR 0069).
+
+### 3.12 `std/regex`
+
+**The attacker controls** a pattern a program compiles, where it takes
+one from input, and the text it matches.
+
+**Defences:** `Regex::new` (`std/regex/lib.nova:158`) returns a
+`RegexError`, never a panic; at most 10,000 instructions
+(`std/regex/lib.nova:1439`), 128 open groups (`std/regex/lib.nova:576`)
+and counts of 1,000 (`std/regex/lib.nova:578`); a Pike VM, linear in the
+text. **Held by** `tests/runtime/regex_limits.nova`,
+`tests/runtime/regex_linear.nova` and the oracle against the `regex`
+crate (`crates/nova-cli/tests/regex_oracle.rs`); from 6.6, a fuzz target
+of 1,000 patterns a seed, on two fixed seeds (the oracle's soup,
+look-around, back-references, `{1001}`, groups nested to 300, classes),
+each through five operations on ASCII and other texts: no panic, every
+pattern Nova accepts accepted by the crate too, `is_match` agreeing on
+ASCII texts. **Held by**
+`crates/nova-cli/tests/fuzz.rs::std_regex_survives_its_fuzz_inputs`.
+
+### 3.13 The language server
+
+**The attacker controls** the files of a workspace the editor opens.
+
+**Defences:** `nova lsp` speaks over standard input and output; it starts
+no process and opens no connection (`crates/nova-lsp/Cargo.toml` names no
+network crate). It writes std's sources, for navigation, read-only under
+`$NOVA_HOME/std/` (`crates/nova-lsp/src/std_cache.rs`). **Held by**
+`crates/nova-cli/tests/lsp_navigation.rs::std_cache_is_reused_and_a_damaged_file_is_replaced`.
+
+**Left:** untrusted workspace files reach the front end (§3.11) and the
+type checker.
+
+### 3.14 Release assets and install scripts
+
+**The attacker controls** the network path to a download, and, if they
+could compromise a build, an action or a dependency, the files
+themselves.
+
+**Defences:**
+- `.github/workflows/release.yml` publishes four archives, the `.vsix`,
+  std's documentation, the two install scripts and `SHA256SUMS`, made on
+  the tag's own run. The install scripts check the archive against
+  `SHA256SUMS` from the same release (`tools/install/install.sh:114-123`)
+  and install nothing on a mismatch. **Held by**
+  `crates/nova-cli/tests/install_scripts.rs::a_checksum_mismatch_installs_nothing`
+  and
+  `crates/nova-cli/tests/install_scripts.rs::an_archive_missing_from_sha256sums_installs_nothing`.
+- Each archive carries `THIRD-PARTY-NOTICES` beside the licences. **Held
+  by**
+  `crates/nova-cli/tests/install_scripts.rs::pack_copies_what_release_yml_packs`.
+- From 6.6, GitHub artifact attestations: the job `attest`, after
+  `prepare` and on a `v*` tag alone, makes one build-provenance statement
+  for every file the release publishes, `SHA256SUMS` among them, signed by
+  a short-lived certificate bound to the run, with no key to keep; it
+  alone holds `id-token: write` and `attestations: write`, and `publish`
+  waits for it. `SECURITY.md` says how a user verifies a file, and
+  `docs/releasing.md`'s release check verifies each. They show that this
+  repository's workflow made the file at that tag; not that the code is
+  sound, and nothing for a `nova` built from crates.io. **Held by**, for
+  their form alone,
+  `crates/nova-cli/tests/security.rs::the_workflows_are_pinned_read_only_and_wired`:
+  the job's permissions, its tag condition, `publish`'s `needs`, and that
+  it attests what `publish` releases, downloaded as `publish` downloads it.
+
+**Left:** no attestation has run yet: the first is the next real
+release's, and a failure there stops that release before `publish`
+(accepted, ADR 0069). No signing key, no reproducible builds, no SBOM
+(§5); the install scripts check checksums, not attestations, since that
+would need the GitHub CLI.
+
+### 3.15 `extern` in programs, and the JIT's `dlopen`
+
+**The attacker controls** nothing here that is not already the program's
+own code.
+
+**Defences:** none by design. A program's `extern` functions are its own
+code; `nova run`'s JIT finds them by `dlsym`, then in `libm.so.6`
+(`crates/nova-runtime/src/jit.rs`, ADR 0065), and the JIT's entry calls
+the compiled `main` through a `transmute`
+(`crates/nova-codegen-cranelift/src/lib.rs:62-68`); both are in
+`docs/security/unsafe.md`.
+
+**Left:** running a program runs its code (out of scope, `SECURITY.md:65-68`).
+
+### 3.16 External tools `nova` runs
+
+**The attacker controls** the tools on the developer's `PATH`, if they
+can write there.
+
+**Defences:** none of `nova`'s own: it runs `cc` (or `CC`), `clang` or
+`llc` (or `NOVA_CLANG`, `NOVA_LLC`) to link and compile
+(`crates/nova-driver/src/link.rs:24-36`,
+`crates/nova-driver/src/link.rs:205-216`), `wasm-opt` for a browser build
+(`crates/nova-cli/src/bundle.rs:304`), and the system's opener for a
+browser (`crates/nova-cli/src/cmd/dev.rs:362-366`), each found on `PATH`.
+
+**Left:** whoever controls `PATH` controls those tools (accepted: the
+developer's machine is theirs).
+
+### 3.17 The VS Code extension
+
+**The attacker controls** the files of a workspace the editor opens,
+which reach the language server (§3.13).
+
+**Defences:** the extension starts `nova lsp` and nothing else
+(`tools/vscode-nova/src/extension.ts`; read, **unheld** by a test); its nine
+npm packages, by version and licence, are in
+`docs/security/dependencies.md`, held to
+`tools/vscode-nova/package-lock.json` by
+`crates/nova-cli/tests/security.rs::the_dependency_inventory_matches_the_lock`.
+
+**Left:** no advisory check reads the npm packages, and the notices do
+not cover them (unheld; §5).
+
+### 3.18 The dependencies
+
+**The attacker controls** a crate's next release, or its repository.
+
+**Defences:**
+- The lock is the build's: every job passes `--locked`, and a package is
+  checked against the lock's checksum. The inventory lists every package
+  and where it goes; `deny.toml` allows six code licences and two one-crate
+  exceptions, crates.io alone, and warns on duplicates. **Held by**
+  `crates/nova-cli/tests/security.rs::the_dependency_inventory_matches_the_lock`,
+  and by `cargo-deny` and `.github/scripts/inventory.sh --check` in CI's
+  Dependencies job (`.github/workflows/ci.yml:577-600`).
+- RustSec's advisories, daily, on a change to `Cargo.lock` or `deny.toml`,
+  and before each release, which they gate; never on an unrelated pull
+  request. **Held by** `.github/workflows/advisories.yml`, and its wiring
+  by `crates/nova-cli/tests/security.rs::the_workflows_are_pinned_read_only_and_wired`.
+  Each advisory met, and what was decided, is in
+  `docs/security/dependencies.md`.
+
+**Left:** an advisory is known only once RustSec has it; GitHub disables
+a public repository's scheduled runs after 60 days without activity,
+and the release's check still gates (unheld: nothing watches the
+schedule).
+
+### 3.19 CI and GitHub
+
+**The attacker controls** a pull request's code, and, if they could
+compromise one, an action's repository.
+
+**Defences:**
+- Every workflow's token is `contents: read` at the top; only `publish`
+  writes contents, and only `attest` holds `id-token: write` and
+  `attestations: write`; every action is pinned by its full commit, its
+  tag in a comment, and `dtolnay/rust-toolchain` names its toolchain; the
+  MSRV job runs without a cache (ADR 0064's R6). **Held by**
+  `crates/nova-cli/tests/security.rs::the_workflows_are_pinned_read_only_and_wired`,
+  which reads every file in `.github/workflows/`.
+- No workflow runs on `pull_request_target`, `workflow_run` or
+  `issue_comment`, and none puts `${{ github.event.* }}` in a script, so
+  a pull request's text never reaches a shell with a token that writes.
+  **Unheld:** read, not tested.
+
+**Left:** a pin is a commit of the right form, which GitHub resolves when
+a job starts; the test does not know which commit a tag names (accepted,
+ADR 0069). Pins get no fixes by themselves: updates are by hand. GitHub's
+settings, unheld by any test, are the maintainer's: after 6.6, Dependabot
+alerts, `main` protected with required checks and no force push, secret
+scanning with push protection, the default token read-only, and private
+vulnerability reporting kept on.
+
+## 4. Where an auditor might start
+
+1. The runtime's `unsafe` and its `#[no_mangle]` surface:
+   `docs/security/unsafe.md`, `crates/nova-runtime/src/net.rs`,
+   `crates/nova-runtime/src/task.rs`, `crates/nova-runtime/src/gc.rs`.
+2. `std/http`'s parsers: `std/http/lib.nova`,
+   `crates/nova-runtime/src/http.rs`.
+3. The client: `std/http/lib.nova:3293`, `crates/nova-runtime/src/resolve.rs`,
+   `crates/nova-runtime/src/tls.rs`.
+4. The package unpacker: `crates/nova-index/src/cache.rs`.
+5. The playground's frame: `tools/playground/page.js`.
+6. The release path: `.github/workflows/release.yml`,
+   `tools/install/install.sh`, `tools/install/install.ps1`.
+
+## 5. What is not done
+
+- **No external audit** has been done, and none is booked (`SECURITY.md`).
+- **No Miri or sanitizer run** over the runtime.
+- **No coverage-guided fuzzing:** the targets run on fixed seeds in
+  `cargo test`, about 15 s together on one Linux machine in a debug
+  build; longer runs are local and by hand
+  (`NOVA_FUZZ=TARGET:SEED:COUNT`). No `cargo-fuzz` or nightly toolchain.
+- **No fuzzing** of the package unpacker, the index's lines or the crypto
+  intrinsics.
+- **No signing key, no SBOM, no reproducible builds;** the install
+  scripts do not verify attestations.
+- **No notices or advisory check** for the playground's wasm or the
+  `.vsix`'s npm packages.
diff --git a/docs/security/unsafe.md b/docs/security/unsafe.md
index a3da4990..56cff958 100644
--- a/docs/security/unsafe.md
+++ b/docs/security/unsafe.md
@@ -1,13 +1,21 @@
 # The `unsafe` inventory
 
 Every `unsafe` in the repository's Rust, file by file and kind by kind;
-its native sources; and each crate's `unsafe_code` lint, as of 2026-12-14.
-`crates/nova-cli/tests/security.rs`'s `every_unsafe_is_in_the_inventory`
-holds each table below to the code, both ways: a file with a count and no
-row, a row whose file has none, a count that differs, a native source added
-or gone, or a crate root whose lint is not its row's, fails it, naming the
-file, the kind and the lines. An `unsafe` added or removed updates this
-page in the same change, with what it is for.
+its native sources; each crate's `unsafe_code` lint; and, by area, where
+the `unsafe` is argued sound. It describes the repository as of
+2026-12-.., Phase 6.6 (ADR 0069), from `main` at `1b267032`; the test
+below holds its tables to the code whatever the date. Written for an
+auditor, with `docs/security/threat-model.md`.
+
+**Held by:**
+`crates/nova-cli/tests/security.rs::every_unsafe_is_in_the_inventory`,
+which holds each table below to the code, both ways: a file with a count
+and no row, a row whose file has none, a count that differs, a native
+source added or gone, or a crate root whose lint is not its row's, fails
+it, naming the file, the kind and the lines. An `unsafe` added or removed
+updates this page in the same change, with what it is for. The arguments
+at the end are prose: no test holds them, and no Miri or sanitizer run
+checks them (`docs/security/threat-model.md`, "What is not done").
 
 ## How the test counts
 
@@ -42,7 +50,7 @@ does), and a derive's output is not seen (none here writes `unsafe`; for
 | `crates/nova-runtime/src/crypto.rs` | 8 | 5 | 0 | 0 | 0 | 0 | 5 | 0 | 0 | 0 | `std/crypto`'s intrinsics, exported: inputs and outputs by raw pointer |
 | `crates/nova-runtime/src/file.rs` | 2 | 5 | 0 | 0 | 0 | 0 | 5 | 0 | 0 | 0 | open files' intrinsics, exported: paths and buffers by raw pointer |
 | `crates/nova-runtime/src/fs.rs` | 15 | 12 | 0 | 0 | 0 | 0 | 17 | 0 | 0 | 0 | `std/fs`'s intrinsics, exported: paths in, results out, by raw pointer |
-| `crates/nova-runtime/src/gc.rs` | 8 | 0 | 0 | 0 | 0 | 0 | 1 | 2 | 0 | 0 | the collector: allocation, the conservative scan of stacks and heap, and `gc_stack.c`'s root walk declared (ADRs 0009, 0010, 0020, 0024) |
+| `crates/nova-runtime/src/gc.rs` | 8 | 0 | 0 | 0 | 0 | 0 | 1 | 2 | 0 | 0 | the collector: allocation, the conservative scan of stacks and heap, and the root walk of `crates/nova-runtime/src/gc_stack.c` declared (ADRs 0009, 0010, 0020, 0024) |
 | `crates/nova-runtime/src/gc/pages.rs` | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | the collector's size-class pages, allocated, zeroed and freed by hand |
 | `crates/nova-runtime/src/http.rs` | 5 | 2 | 0 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | `std/http`'s head parsers, exported: the head in, the parsed words out, by raw pointer |
 | `crates/nova-runtime/src/io.rs` | 2 | 5 | 0 | 0 | 0 | 0 | 5 | 0 | 0 | 0 | the standard streams' intrinsics, exported: buffers by raw pointer |
@@ -92,14 +100,14 @@ Every file under `crates/` and `std/` whose name ends `.c`, `.h`, `.cc`,
 
 <!-- inventory: native sources -->
 - `crates/nova-runtime/src/gc_stack.c`: the collector's root walk, built by
-  the runtime's `build.rs` with `cc`.
+  the runtime's build script, `crates/nova-runtime/build.rs`, with `cc`.
 <!-- end -->
 
 ## Crates
 
 Each workspace member's library and binary roots and the `unsafe_code`
 lint each sets. A root covers its crate's library or binary alone; a
-crate's `tests/`, benches and `build.rs` are roots of their own, left
+crate's `tests/`, benches and build script are roots of their own, left
 unlinted, the tables above counting any `unsafe` there. An inner `allow`
 cannot loosen `forbid`, so a crate with `unsafe` takes `deny` and allows
 it where it stands. `nova-lexer`'s `logos` dependency turns on `logos`'s
@@ -108,8 +116,9 @@ it where it stands. `nova-lexer`'s `logos` dependency turns on `logos`'s
 from its generic code into whatever uses it, out of `nova-lexer`'s code,
 so that the crate's `forbid` covers all it compiles from its grammar. The
 `Logos` derive writes no `unsafe` for this grammar with the feature or
-without it, so the lint does not need the feature to build; `security.rs`'s
-`nova_lexer_takes_logos_with_forbid_unsafe` holds the manifest's line.
+without it, so the lint does not need the feature to build;
+`crates/nova-cli/tests/security.rs::nova_lexer_takes_logos_with_forbid_unsafe`
+holds the manifest's line.
 
 <!-- inventory: crate lints -->
 | crate | root | lint | why |
@@ -131,7 +140,7 @@ without it, so the lint does not need the feature to build; `security.rs`'s
 | `nova-lsp` | `crates/nova-lsp/src/lib.rs` | forbid | no `unsafe` |
 | `nova-mir` | `crates/nova-mir/src/lib.rs` | forbid | no `unsafe` |
 | `nova-parser` | `crates/nova-parser/src/lib.rs` | forbid | no `unsafe` |
-| `nova-playground` | `crates/nova-playground/src/lib.rs` | deny | `abi.rs`, wasm32's C ABI, allowed in that module |
+| `nova-playground` | `crates/nova-playground/src/lib.rs` | deny | `crates/nova-playground/src/abi.rs`, wasm32's C ABI, allowed in that module |
 | `nova-pm` | `crates/nova-pm/src/lib.rs` | forbid | no `unsafe` |
 | `nova-resolver` | `crates/nova-resolver/src/lib.rs` | forbid | no `unsafe` |
 | `nova-runtime` | `crates/nova-runtime/src/lib.rs` | none | its `unsafe` is its purpose: the functions compiled code calls |
@@ -139,3 +148,103 @@ without it, so the lint does not need the feature to build; `security.rs`'s
 | `nova-test` | `crates/nova-test/src/lib.rs` | forbid | no `unsafe` |
 | `nova-typeck` | `crates/nova-typeck/src/lib.rs` | forbid | no `unsafe` |
 <!-- end -->
+
+## The arguments, by area
+
+Where each area's `unsafe` is argued: the SAFETY comment beside each
+block, `unsafe fn` and `unsafe impl`, and the ADR that settled the design.
+They are the reading an audit would check; they are prose, held by no
+test.
+
+- **The collector** (`crates/nova-runtime/src/gc.rs`,
+  `crates/nova-runtime/src/gc/pages.rs` and
+  `crates/nova-runtime/src/gc_stack.c`): a conservative, non-moving mark
+  and sweep. A word on the stack, in a callee-saved register that
+  `crates/nova-runtime/src/gc_stack.c` spills, in a scanned object, or
+  registered as a root keeps the allocation it points into alive; small
+  objects live in size-class pages, large ones in allocations of their
+  own; the heap is the thread's own, in a `thread_local!`. Argued in
+  `crates/nova-runtime/src/gc.rs`'s module doc and the SAFETY comments of
+  both files, and in ADRs 0009 (`docs/adr/0009-async-execution-model.md`),
+  0010 (`docs/adr/0010-conservative-scan-root-test-gating.md`), 0020
+  (`docs/adr/0020-size-class-page-heap.md`) and 0024
+  (`docs/adr/0024-gc-stack-bounds-on-unix.md`). The scan's own tests are
+  ignored by default and run in CI's advisory step, which may flake and
+  fails no job (`.github/workflows/ci.yml:129-131`, ADR 0010).
+- **The executor and its futures** (`crates/nova-runtime/src/task.rs`,
+  115 SAFETY comments): single-threaded by construction, since the
+  collector's heap is the thread's: its queue and tasks are
+  `thread_local!`, and no task moves between threads. A compiled `async
+  fn` is a poll function over its state's raw words, called through the
+  `unsafe fn` type the table counts; a parked task's state is pinned by a
+  registered root. ADR 0009, and `crates/nova-runtime/src/task.rs`'s
+  module doc.
+- **The descriptor tables and the poller**
+  (`crates/nova-runtime/src/file.rs`, `crates/nova-runtime/src/net.rs`,
+  `crates/nova-runtime/src/poll.rs`, and the result slots of
+  `crates/nova-runtime/src/fs.rs`): open files and sockets in
+  `thread_local!` tables keyed by a descriptor number, never a pointer,
+  numbers never reused, so a closed, stale or forged number from a
+  program misses the lookup and is an error, not memory (the module doc of
+  `crates/nova-runtime/src/net.rs`); the tables and slots are taken with
+  `try_borrow_mut`, so a reentrant access is an error status, not a panic
+  (held for the slots by
+  `crates/nova-runtime/src/fs.rs::no_slot_access_can_panic_on_a_borrow`);
+  the poller waits with `select` on Unix and `WSAPoll` on Windows over the
+  tables' sockets. ADR 0012 (`docs/adr/0012-file-descriptor-lifecycle.md`)
+  and ADR 0013 (`docs/adr/0013-io-poller.md`).
+- **The exported intrinsics** (every file with `#[no_mangle]` above): the
+  functions compiled code calls, their arguments by raw pointer and
+  length, each `unsafe fn`'s SAFETY comment naming what the code the two
+  compilers emit promises. A Rust panic must not cross the C ABI: a
+  source scan in each module's tests holds that none of its intrinsics
+  can panic, by
+  `crates/nova-runtime/src/bytes.rs::no_bytes_intrinsic_can_panic`,
+  `crates/nova-runtime/src/crypto.rs::no_crypto_intrinsic_can_panic`,
+  `crates/nova-runtime/src/file.rs::no_file_intrinsic_can_panic`,
+  `crates/nova-runtime/src/fs.rs::no_slot_access_can_panic_on_a_borrow`,
+  `crates/nova-runtime/src/http.rs::no_http_intrinsic_can_panic`,
+  `crates/nova-runtime/src/io.rs::no_stream_intrinsic_can_panic`,
+  `crates/nova-runtime/src/net.rs::no_net_intrinsic_can_panic`,
+  `crates/nova-runtime/src/resolve.rs::no_resolve_function_can_panic` and
+  `crates/nova-runtime/src/tls.rs::no_tls_intrinsic_can_panic`. An index
+  out of bounds and a Nova panic print their message and abort the
+  process (`crates/nova-runtime/src/lib.rs:1008-1024`), so nothing runs on
+  after them.
+- **The lookup thread** (`crates/nova-runtime/src/resolve.rs`, no `unsafe`
+  of its own): the one thread besides the program's that the runtime
+  starts, in a runtime whose soundness rests on one thread per heap. It is
+  given the host as an owned `String`, touches no Nova object, and hands
+  its answer back through a mutex the executor polls with `try_lock`; at
+  most eight are alive at once (`crates/nova-runtime/src/resolve.rs:121`).
+  ADR 0067's §5
+  (`docs/adr/0067-the-http-client-and-handlers-that-await.md`).
+- **TLS** (`crates/nova-runtime/src/tls.rs`): a `rustls` session kept in
+  `crates/nova-runtime/src/net.rs`'s socket table beside its stream, its
+  steps futures over raw pointers as the other connects are; each step
+  that calls into `rustls` runs inside `catch_unwind`, so a panic there is
+  a `Tls` failure and its entry is removed (held by
+  `crates/nova-runtime/src/tls.rs::a_step_made_to_panic_is_a_tls_failure_and_its_entry_is_gone`).
+  ADR 0068's §1 (`docs/adr/0068-https-for-the-http-client.md`).
+- **`dlsym` and `dlopen` in `crates/nova-runtime/src/jit.rs`:** `nova
+  run`'s JIT finds a C function a program declares `extern` by
+  `dlsym(RTLD_DEFAULT, name)`, then in `libm.so.6`, opened once; each
+  call's SAFETY comment says what the handle and the name are. What the
+  function does is the program's own code, trusted by design
+  (`SECURITY.md:65-68`). ADR 0065's §9
+  (`docs/adr/0065-before-the-freeze.md`).
+- **The playground's `crates/nova-playground/src/abi.rs`:** the C ABI the
+  page calls on wasm32, the source's buffer by raw pointer from
+  JavaScript, its exports by `#[no_mangle]`; a module-level `allow`
+  against the crate's `deny`. ADR 0063 (`docs/adr/0063-the-playground.md`).
+- **`unsafe impl Send for Compiled`** (`crates/nova-cli/src/cmd/run.rs`):
+  the program `nova run` compiled, moved to the thread that runs it. Its
+  comment argues that the JIT's memory is the process's, used by one
+  thread at a time, and that the runtime's state is made by the thread
+  that runs the program (`crates/nova-cli/src/cmd/run.rs:137-147`, ADR
+  0052).
+- **The JIT entry's `transmute`**
+  (`crates/nova-codegen-cranelift/src/lib.rs:62-68`): the compiled `main`'s
+  address, from a `fn main()` with no parameters and no result, made an
+  `extern "C" fn()` and called; the module that owns the code lives as
+  long as the value that calls it.
````

- [ ] **Step 5: The day** (ruling (u), decision 72). `bash
  "$P/exec66/redate.sh" pages "$(date -u +%F)"`. Expected, `DAY` the
  commit's UTC day:

  ```
  redate: threat-model.md's day (docs/security/threat-model.md): DAY
  redate: unsafe.md's day (docs/security/unsafe.md): DAY
  redate: dependencies.md's day (docs/security/dependencies.md): DAY
  redate: history in docs/security/dependencies.md, /accepts the file \(checked offline on (DATE)\)\./: 2026-12-14
  redate: history in docs/security/dependencies.md, /index cache of (DATE) and in the index on (DATE), when they were/: 2026-12-12, 2026-12-13
  redate: history in docs/security/dependencies.md, /\*\*Met so far,\*\* in the first run, on (DATE), against the database of\n(DATE) \(its commit `9af89d8d`\), each decided by the maintainer on\n(DATE) \(ADR 0069\):/: 2026-12-13, 2026-12-11, 2026-12-13
  redate: ok
  ```

  The block carries the placeholder `2026-12-..` in each of the three
  places; the command writes the execution's own day.
- [ ] **Step 6: The green.** The build, `S` in three runs (prefix `s7`), as
  the Conventions write them, with this step's labels; no `SH` (decision
  74); then Task 1, Step 4's checks from `cargo fmt` on and Task 3, Step
  5's `inventory.sh --check` and `deny check licenses bans sources`, with
  this step's labels, and these, each a command of its own:

  ```sh
  awk '/Running tests\/security.rs/ {f = 1} f && /^test result/ {print; exit}' "$P/exec66/s7-c.txt"
  bash "$P/exec66/redate.sh" --check pages 2026-01-01 | tail -n 1; bash "$P/exec66/redate.sh" --check pages "$(date -u +%F)" | tail -n 1
  git status --short
  ```

  Expected: each build `Finished`, no warning; `S` `3007 1 9 119`, its runs
  `1376 1 8` (24), `2 0 0` (22) and `1629 0 1` (73), the IPv6 test the one
  failure (158, 2 and 296 s at the split, `2d22978e`); `test result: ok. 15
  passed; ...`, the citations test and its unit among them; the checks
  clean, the lock `b21f30d1...`, `0`; `--check` and `cargo-deny` as at Task
  3; `redate: FAILED` (a wrong day) then `redate: ok`; the Step 4 lines.
  **If the day turned since Step 5,** the second `--check` prints
  `redate: FAILED` too, the three places holding the day before: Step 5
  runs again, as written, then this step's last three lines, before Step 7.
  Any other output: stop, record it in the ledger, and ask the main session
  before going on; a test failing outside the task's blocks is decision
  86's. The replay printed each line as here (2026-12-16): Step 5 at 04:46Z
  wrote 2026-12-16, the day its commit fell on, so no amend; the builds 0.5
  and 1.1 s; `S` in 135.5, 1.3 and 260.6 s wall (finished-in sums 135.23,
  0.20 and 260.19 s); `inventory.sh --check` 4.91 s. It read 18,660 MiB
  before the build and each of `S`'s runs, and 16,402 right after the
  third, replay A's lowest reading. Then `cleantmp`.
- [ ] **Step 7: Commit.** The message:

```sh
cat > "$P/exec66/msg-66-t7.txt" <<'EOF'
docs: the threat model, SECURITY.md, and the pages' citations test

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  Then `git add -A`; `git status --short` lists 1 `A` and 7 `M`; `git
  commit -F "$P/exec66/msg-66-t7.txt"`; then `bash "$P/exec66/redate.sh"
  --check pages "$(TZ=UTC git log -1 --date=format-local:%Y-%m-%d
  --format=%ad)" | tail -n 1` prints `redate: ok`, and `git diff --stat
  2d22978e HEAD -- . ':(exclude)docs/superpowers' | tail -n 1` prints ` 3
  files changed, 3 insertions(+), 3 deletions(-)`: the three "as of" lines
  alone, the day where the split holds the placeholder. **If the day turned
  between Step 5 and the commit** (the check prints `redate: FAILED`), the
  three places take the commit's own day, which the amend keeps, and the
  commit is amended, before Task 8, each a command of its own:

  ```sh
  bash "$P/exec66/redate.sh" pages "$(TZ=UTC git log -1 --date=format-local:%Y-%m-%d --format=%ad)" | tail -n 1
  git add -A; git status --short
  git commit --amend -F "$P/exec66/msg-66-t7.txt"
  git status --short
  bash "$P/exec66/redate.sh" --check pages "$(TZ=UTC git log -1 --date=format-local:%Y-%m-%d --format=%ad)" | tail -n 1
  git diff --stat 2d22978e HEAD -- . ':(exclude)docs/superpowers' | tail -n 1
  ```

  Expected: `redate: ok`; the three pages' `M`; the amended commit, its
  `Date:` the first commit's; nothing (a file the amend left out would be
  listed); `redate: ok`; and ` 3 files changed, 3 insertions(+), 3
  deletions(-)`.

### Task 8: ADR 0069, hardening, and the notes for 6.6

**Files:** create `docs/adr/0069-hardening.md` (778 lines: Status with K1
to K30 and the spec's approval in the user's words, ruling (t); Context;
Decision in numbered sections with their K labels, §14 the network steps as
they were, the auto-install and the second read of the pins among them,
rulings (ab) and (ad), and §16 the departures, the size among them;
Consequences; References); modify `CHANGELOG.md` (`[Unreleased]`:
`### Added`'s five and `### Changed`'s two, K25 to K28's versions among
them, and `### Security` after `### Fixed`, seven bullets, K30; each "(6.6,
ADR 0069)"), `docs/phase-6-plan.md` (the 6.6 note after its entry),
`nova-spec/00-MASTER-SPEC.md` (under Phase 6 and at §5.2),
`nova-spec/50-TESTING.md` (§1.7 and §4.2), `nova-spec/10-LEXER.md`,
`nova-spec/11-PARSER.md`, and ADRs 0025, 0062 (decision 12), 0063 (§14),
0064 (two), 0065, 0066, 0067 and 0068 (two): dated notes, not edits (spec
§8). 15 files, 990 lines added (decision 68). No build or test reads them
(decision 74): the suite does not run; Task 9's holds them. They come
before the review (spec §7), so the review reads them too.

- [ ] **Step 1: The message and the records' scripts.**

```sh
cat > "$P/exec66/msg-66-t8.txt" <<'EOF'
docs: ADR 0069, hardening, and the notes for 6.6

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  `cites69.py`, every `path:line` the records add, each with the words its
  lines must hold, and every path they name (6.5b's `cites68.py`, its rows
  the records' seven citations, read from the split's `12af225d` and
  checked against its tree when this plan was written, with
  `docs/stability.md` and the plan's path; the records cite little by line,
  the rest by path):

```sh
cat > "$P/exec66/cites69.py" <<'NOVA_66_EOF'
#!/usr/bin/env python3
"""cites69.py: the citation check of 6.6's records (Task 8), run from the
repository's root (6.5b's cites68.py, for every record Task 8 writes).

Usage: python3 -I cites69.py

Every backticked `path:line` (or `:line`, `:a-b`) in the lines the records
add against BASE (1b267032, main, the spec commit's parent; the whole file
for one BASE lacks, ADR 0069), in order, record by record, is a row of ROWS:
(the record, the citation's text, the file it names, words that must occur
in the cited lines). A bare `:line` names the file the record named last;
each row says which file, read in the working tree (Task 8's, with the
records; or `main`'s at Task 10). Each row's file must exist, its lines must
exist, the first and last cited lines must not be blank, and every word must
occur within the cited lines. A citation in a record not in ROWS, or out of
order, fails. Then every backticked path the records add (a word with a `/`,
read as a path from the repository's root, `./` aside; a glob must match
something) must exist, but NOT_PATHS (an action's repository, the branch, a
licence's old form, the runner's paths, a lone `/`) and ABSENT, which the
records name as not there and which must not exist. Prints each row and
a last line `cites: ok N, paths M` or `cites: FAILED`.
"""
import glob
import os
import re
import subprocess
import sys

BASE = "1b267032"
ADR, PLAN = "docs/adr/0069-hardening.md", "docs/phase-6-plan.md"
RECORDS = [ADR, "CHANGELOG.md", PLAN, "nova-spec/00-MASTER-SPEC.md", "nova-spec/10-LEXER.md",
           "nova-spec/11-PARSER.md", "nova-spec/50-TESTING.md", "docs/adr/0025-phase-2-boundary.md",
           "docs/adr/0062-phase-6-scope.md", "docs/adr/0063-the-playground.md",
           "docs/adr/0064-the-stability-promise.md", "docs/adr/0065-before-the-freeze.md",
           "docs/adr/0066-std-regex.md", "docs/adr/0067-the-http-client-and-handlers-that-await.md",
           "docs/adr/0068-https-for-the-http-client.md"]
GATE1 = ["1. **The audit, as in-repo hardening:** `SECURITY.md`, a threat model",
         "audit recorded as done, with its findings' disposition, or not done."]
FED = ["the dependency inventory; fuzz targets in `cargo test` on fixed",
       "HTTP request parser through small Nova programs fed random input, as"]
ROWS = [
    (ADR, "`docs/phase-6-plan.md:749`", PLAN, ["- **Goal:** what an auditor is handed, and checks that keep it true."]),
    (ADR, "`docs/phase-6-plan.md:41-46`", PLAN, GATE1),
    (ADR, "`docs/phase-6-plan.md:748-772`", PLAN,
     ["### 6.6 — Hardening", "for the release's assets; actions pinned by commit."]),
    (ADR, "`docs/stability.md:77-78`", "docs/stability.md",
     ["- **Other `NOVA_` environment variables,** which serve Nova's own tests",
      "and tools; and anything else this page does not name."]),
    (ADR, "`docs/phase-6-plan.md:754-758`", PLAN, FED),
    # The plan's 6.6 note cites the plan's own lines.
    (PLAN, "`:41-46`", PLAN, GATE1),
    ("docs/adr/0066-std-regex.md", "`docs/phase-6-plan.md:754-758`", PLAN, FED),
]
NOT_PATHS = {"/", "MIT/Apache-2.0", "claude/loving-archimedes-frtf5q-66", "~/.cargo-deny", "release/dist/*"}
REPOS = ("actions/", "Swatinem/", "dtolnay/")
ABSENT = {"fuzz/"}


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
NOVA_66_EOF
```

  `recchk69.py`, the hashes and the privacy of the lines the records add,
  that no date placeholder or pending figure is left, and that exactly the
  fifteen records differ (6.5b's `recchk68.py`, for 6.6's records: the
  other repositories' commits classified, ruling (v); the runner's
  `~/.cargo-deny`, which ADR 0069 names, allowed; the token rule read with
  case, so that no lower-case hex is one; a pull request's reference
  allowed, and the repository's own name, `<owner>/nova`, which ADR 0069's
  `gh attestation verify --repo` line holds, as `SECURITY.md`'s does:
  ruling (ag), decision 64):

```sh
cat > "$P/exec66/recchk69.py" <<'NOVA_66_EOF'
#!/usr/bin/env python3
"""recchk69.py [FILE]...: Task 8's hash and privacy checks (6.5b's
recchk68.py, for 6.6's fifteen records), run from the repository's root,
before the records commit. It reads the lines Task 8 adds against BASE,
HEAD (Task 7's commit) unless BASE69 names another (every line of an
untracked file too), and every line of each FILE given (the commit's
message, its two trailer lines skipped).

hash: every word of 7 to 40 hex digits is a commit on `main` at the
  branch's base (an ancestor of 1b267032) named by 8 characters, or a word
  CLASSIFIED says is not this repository's commit: the advisory database's
  and the actions' pinned commits, which the records name as their subject
  (the main session's ruling (v)).
privacy: no local or scratch path (the runner's `~/.cargo-deny`, which ADR
  0069 names as CI's, aside), no branch but the records' own, no email, no
  model identifier or session link, no token, and no person's name built
  from git (never written here) or the owner's login, but in a pull
  request's reference, `<owner>/nova#<number>`, which the records' rule
  allows, or in the repository's own name, `<owner>/nova`, which ADR
  0069 gives `gh attestation verify` as SECURITY.md does (replay A's
  finding). CLASSIFIED's words are taken out of a line before these rules.
pending: no "(pending)", "pending)" or "filled at execution", no
  `<CI_RUN>` (no pending CI section; the records name no CI run of their
  own pull request), and no date placeholder `2026-12-..` (ruling (u):
  redate.sh writes the day first).
files: exactly the fifteen record files differ from BASE: each of them is
  changed or untracked, and no other file is.
Prints what it found and `recchk: ok` or `recchk: FAILED`. A failing line
is named by its file, its line number and the rule, never by its text.
"""
import os
import re
import subprocess
import sys

BASE = os.environ.get("BASE69", "HEAD")
MAIN = "1b267032"
BRANCH = "claude/loving-archimedes-frtf5q-66"
FILES = {"docs/adr/0069-hardening.md", "CHANGELOG.md", "docs/phase-6-plan.md", "nova-spec/00-MASTER-SPEC.md",
         "nova-spec/10-LEXER.md", "nova-spec/11-PARSER.md", "nova-spec/50-TESTING.md",
         "docs/adr/0025-phase-2-boundary.md", "docs/adr/0062-phase-6-scope.md", "docs/adr/0063-the-playground.md",
         "docs/adr/0064-the-stability-promise.md", "docs/adr/0065-before-the-freeze.md", "docs/adr/0066-std-regex.md",
         "docs/adr/0067-the-http-client-and-handlers-that-await.md", "docs/adr/0068-https-for-the-http-client.md"}
TRAILERS = {"Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>",
            "Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN"}
CLASSIFIED = {
    "9af89d8d": "RustSec's advisory database's commit, the records' subject (ruling (v))",
    "11d5960a326750d5838078e36cf38b85af677262": "actions/checkout v4's commit, pinned",
    "49933ea5288caeca8642d1e84afbd3f7d6820020": "actions/setup-node v4's commit, pinned",
    "ea165f8d65b6e75b540449e92b4886f43607fa02": "actions/upload-artifact v4's commit, pinned",
    "d3f86a106a0bac45b974a628896c90dbdf5c8093": "actions/download-artifact v4's commit, pinned",
    "e3de266d830a87de7ef0d2a8fd0427848d6e58f1": "dtolnay/rust-toolchain's stable branch's commit, pinned",
    "0e59212cf88c6551a3acd6a78030b7a19ff88cb8": "dtolnay/rust-toolchain's 1.78 branch's commit, pinned",
    "d1527c8f67ef9af357290475d4af4b0fab8f12e0": "Swatinem/rust-cache v2's commit, pinned",
    "55cc8345863c7cc4c66a329aec7e433d2d1c52a9": "actions/cache v6.1.0's commit, pinned",
    "4d101475d8b20a2381f78447822ac1eab6504dd8": "actions/attest-build-provenance v4.2.2's commit, pinned",
}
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
         r"|\b(?:proto|split|exec|plan|r|s|env|fc|fix|ledger-?)6[4-9][ab]?\d?\b", re.I),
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
NOVA_66_EOF
```

  `thai69.py`, ADR 0069's quotes of the user's decisions against this
  plan's decisions 1 to 31, byte for byte (ruling (t); prototype part 6's
  `$P/proto66/p6/adr/thai_check.py`, reading the committed plan in place of
  the record):

```sh
cat > "$P/exec66/thai69.py" <<'NOVA_66_EOF'
#!/usr/bin/env python3
"""thai69.py: ADR 0069's quotes of the user's decisions against this plan's
decisions 1 to 31, byte for byte (the main session's ruling (t); prototype
part 6's thai_check.py, reading the committed plan in place of the record).
Run from the repository's root, PLAN set (the env file's).

Each of the plan's decisions 1 to 31 quotes the user's words first, in
double quotes, ending "(แนะนำ)": 1 to 24 are K1 to K24, 25 the spec's
approval, 26 to 29 K25 to K28 and 30 and 31 K29 and K30. In ADR 0069 each
K's quote follows its label, `**Kn**`, and the approval's follows "spec,":
each must be there once, the same bytes. Every run of Thai in ADR 0069
must lie inside one of those quotes or the intro's "(แนะนำ)". Prints a
line a decision and `thai: ok 31` or `thai: FAILED`."""
import os
import re
import sys

ADR = "docs/adr/0069-hardening.md"
THAI = re.compile("[฀-๿]+")
plan = open(os.environ["PLAN"], encoding="utf-8").read()
adr = open(ADR, encoding="utf-8").read()
sec = plan[plan.index("\n## Decisions\n"):plan.index("\n### Before Task 0")]
items = {int(m.group(1)): m.group(2) for m in re.finditer(r"(?ms)^(\d+)\. (.*?)(?=^\d+\. |\Z)", sec)}
label = {n: f"K{n}" for n in range(1, 25)}
label.update({25: "spec", 26: "K25", 27: "K26", 28: "K27", 29: "K28", 30: "K29", 31: "K30"})
bad, quotes = 0, []
for n in range(1, 32):
    m = re.search(r'"([^"\n]*[฀-๿][^"\n]*)"', items.get(n, ""))
    if not m:
        print(f"FAIL decision {n}: no quote in Thai")
        bad += 1
        continue
    q = '"%s"' % m.group(1)
    quotes.append(q)
    lab = r"spec,\s+" if label[n] == "spec" else r"\*\*%s\*\*\s+" % label[n]
    found = len(re.findall(lab + re.escape(q), adr))
    ok = found == 1
    bad += not ok
    print(f"{'ok' if ok else 'FAIL'} decision {n} ({label[n]}): {len(q.encode('utf-8'))} bytes, in ADR 0069 {found} time(s)")
spans = [(m.start(), m.end()) for q in quotes + ['"(แนะนำ)"'] for m in re.finditer(re.escape(q), adr)]
stray = [adr.count("\n", 0, m.start()) + 1 for m in THAI.finditer(adr)
         if not any(a < m.start() and m.end() < b for a, b in spans)]
if stray:
    print(f"FAIL Thai outside the quotes in ADR 0069, lines {stray}")
    bad += 1
print(f"thai: ok {len(quotes)}" if not bad else f"thai: FAILED ({bad})")
sys.exit(1 if bad else 0)
NOVA_66_EOF
```

  Then `python3 -I -m py_compile "$P/exec66/cites69.py"
  "$P/exec66/recchk69.py" "$P/exec66/thai69.py"; echo "exit $?"`. Expected:
  `exit 0`. This plan's draft ran `cites69.py` and `thai69.py` on copies of
  `12af225d`'s records (`cites: ok 7, paths 26` with the plan's path there,
  `thai: ok 31` against the draft's decisions) and `recchk69.py`'s rules on
  their lines in a scratch repository with no `origin`, where the script
  built no owner's login. The replay's run, in this repository, built it
  and found ADR 0069's `--repo <owner>/nova`
  (`docs/adr/0069-hardening.md:496`): `recchk: FAILED (1)` at Step 4 and
  again at Step 5. Ruling (ag) allowed the repository's own name (decision
  64), and the script as written here then printed `recchk: ok` on the
  replay's Task 8 commit (990 lines, `BASE69=HEAD~1`) and among Task 9,
  Step 4's checks.
- [ ] **Step 2: The records.** `patch_block t8-records` (the block below),
  then `git status --short`. Expected: nothing; fourteen ` M` lines and
  `?? docs/adr/0069-hardening.md`.

<!-- patch t8-records -->
````diff
diff --git a/CHANGELOG.md b/CHANGELOG.md
index 56819627..8964b7a6 100644
--- a/CHANGELOG.md
+++ b/CHANGELOG.md
@@ -120,6 +120,24 @@ changes yet.
   The roots' licence, CDLA-Permissive-2.0, ships in the release archive
   as `LICENSE-CDLA-PERMISSIVE-2.0`. No API changes; native only, as
   before (6.5b, ADR 0068).
+- **A threat model and inventories** of `unsafe` code and of dependencies,
+  in `docs/security/`, written for an auditor: each defence with the test
+  or file that holds it, and each inventory held to the code and to
+  `Cargo.lock` by a test; every crate with no `unsafe` forbids it (6.6,
+  ADR 0069).
+- **Fuzz targets on fixed seeds** for the lexer, the parser, `std/json`,
+  `std/regex` and `std/http`'s request, URL and response-head parsers, in
+  every CI run (6.6, ADR 0069).
+- **A dependency check,** `cargo-deny` with `deny.toml`: licences, sources
+  and duplicate versions on every pull request; RustSec's advisories
+  daily, on a change to `Cargo.lock` and before each release, which they
+  gate (6.6, ADR 0069).
+- **`THIRD-PARTY-NOTICES`** in each release archive: the licences of the
+  crates in `nova` and in the runtime every native program carries (6.6,
+  ADR 0069).
+- **Attestations** for every file a release publishes, from the next
+  release on, and in `SECURITY.md` how to verify them with `gh
+  attestation verify` (6.6, ADR 0069).
 
 ### Changed
 
@@ -171,6 +189,12 @@ changes yet.
   close_notify` (6.5b, ADR 0068).
 - **`nova` trusts `webpki-roots` 1.0.12's 112 root certificates** for its
   own index and downloads, nine fewer than 1.0.9's (6.5b, ADR 0068).
+- **`serde` 1.0.230 and `pin-project-lite` 0.2.19,** off yanked versions;
+  and `rustls` 0.23.47, `rustls-webpki` 0.103.17, `serde_json` 1.0.157
+  and `pulldown-cmark` 0.13.6, off the RustSec advisories against the
+  versions before (6.6, ADR 0069).
+- **CI's token is read-only but where a job writes, and its actions are
+  pinned by commit** (6.6, ADR 0069).
 
 ### Fixed
 
@@ -186,6 +210,58 @@ changes yet.
 - **`nova run` finds libm's functions on Linux,** `sqrt`, `pow`, `fmod`
   and the rest, where each was E0902. Fixes issue #3 (6.3, ADR 0065).
 
+### Security
+
+- **RustSec's advisories against `nova` 0.5.0,** read in RustSec's
+  database at its commit `9af89d8d`, of 2026-12-11: eleven
+  vulnerabilities in versions of five crates that 0.5.0's `nova` was
+  built from, each below with the version now, two of which touch Nova,
+  and one notice. The programs 0.5.0 builds carry none of them: the
+  runtime a native program links has no TLS, JSON or Markdown crate,
+  and a WASM build carries no crate. The runtime's HTTPS, 6.5b's, not
+  released yet, takes `rustls` and its roots at the versions below
+  (6.6, ADR 0069).
+- **RUSTSEC-2026-0381, `webpki-roots` 1.0.9:** its roots include emSign
+  ECC Root CA - G3, through which a certificate from a distrusted emSign
+  intermediate, whose private key is now known, can be accepted. It
+  touches 0.5.0, whose `nova` trusts these roots for its own HTTPS, to
+  the package index and for downloads. Now 1.0.12, without that root,
+  moved in 6.5b as ADR 0068 records (6.6, ADR 0069).
+- **RUSTSEC-2026-0382, `rustls-webpki` 0.103.15:** verification may
+  accept a certificate path through those distrusted intermediates when
+  the trusted roots allow it, as 0.5.0's do. It touches the same HTTPS.
+  Now 0.103.17, which rejects such paths (6.6, ADR 0069).
+- **`rustls` 0.23.45, four, none of which touches Nova:**
+  RUSTSEC-2026-0346, `Debug` of client session values shows TLS secrets,
+  only in a session store an application writes itself that formats the
+  values with `Debug`; neither Nova nor `ureq`, through which `nova`
+  makes its own HTTPS requests, writes one, and `rustls`'s own store,
+  which both keep, leaves the sessions out of its `Debug`;
+  RUSTSEC-2026-0347, data sent to the outer server after an ECH
+  rejection, only with ECH turned on, which Nova never does;
+  RUSTSEC-2026-0348, brotli certificate decompression can allocate 1 GiB,
+  only with `rustls`'s `brotli` feature, which nothing in Nova turns on;
+  RUSTSEC-2026-0349, an unauthenticated ServerHello can move later
+  connections from a post-quantum key exchange to a classical one, where
+  the `ring` provider Nova's `rustls` runs on has no post-quantum one,
+  only X25519, P-256 and P-384. Now 0.23.47 (6.6, ADR 0069).
+- **`serde_json` 1.0.151, three, none of which touches Nova:**
+  RUSTSEC-2026-0649, a `RawValue` read from a `Map` skips validation, and
+  RUSTSEC-2026-0650, a crafted input overflows the stack when a `Value`
+  is parsed, both only with `serde_json`'s `raw_value` feature, which
+  nothing in Nova turns on; RUSTSEC-2026-0659, an error message may not
+  be UTF-8, only for a map keyed by `bool` read from JSON text, which
+  Nova has none of. Now 1.0.157 (6.6, ADR 0069).
+- **`pulldown-cmark` 0.13.4, two, neither of which touches Nova:**
+  RUSTSEC-2026-0414, events growing exponentially, and RUSTSEC-2026-0433,
+  nested image wikilinks parsed in quadratic time, both only with
+  wikilinks turned on, which `nova doc` never does: it turns on tables
+  and strikethrough alone. Now 0.13.6 (6.6, ADR 0069).
+- **RUSTSEC-2020-0168, `mach` 0.3.2,** in `nova` on macOS alone, through
+  `cranelift-jit`'s `region`, is a notice that the crate is unmaintained,
+  not a vulnerability. No version fixes it; `deny.toml` ignores it with
+  that reason, and it is still 0.3.2 (6.6, ADR 0069).
+
 ## [0.5.0] - 2026-11-24
 
 **Phase 5, "Self-hosting", is released.** This is the `v0.{phase}.0`
diff --git a/docs/adr/0025-phase-2-boundary.md b/docs/adr/0025-phase-2-boundary.md
index 82bcaf02..3ba38e21 100644
--- a/docs/adr/0025-phase-2-boundary.md
+++ b/docs/adr/0025-phase-2-boundary.md
@@ -252,6 +252,15 @@ queries pay off (`nova-spec/40-TOOLING.md`).
 §5.2 and `nova-spec/50-TESTING.md` §1.7 list more. There is no `fuzz/`
 directory. Phase 6, beside its security audit.
 
+**Amended 2026-12-.. (branch `claude/loving-archimedes-frtf5q-66`, ADR
+0069):** Phase 6.6 builds them, and the table's row
+above with them, as tests in `cargo test` on fixed seeds, not in `fuzz/`:
+`crates/nova-cli/tests/fuzz.rs`'s six targets, the lexer and the parser
+in process, and JSON, regex and `std/http`'s parsers through generated
+Nova programs, in every CI run. There is no type-checker target, the
+differential's mutators feeding it in the Selfhost job, and no `cargo
+fuzz` or nightly toolchain (K3).
+
 #### chumsky: decided, the hand-written parser stays
 
 2.5 asks for "chumsky 0.10", and the master spec's Phase 0 position 6 says to
diff --git a/docs/adr/0062-phase-6-scope.md b/docs/adr/0062-phase-6-scope.md
index 02ae554c..d3f56a5d 100644
--- a/docs/adr/0062-phase-6-scope.md
+++ b/docs/adr/0062-phase-6-scope.md
@@ -198,6 +198,14 @@ on the page.
     alone, `ureq`'s with it. No rustup target or CI tool was added to the
     repository; the user's H33 allowed `wasm32-unknown-unknown` locally,
     to measure the playground in 6.5b's prototype.
+    **Amended 2026-12-.. (branch `claude/loving-archimedes-frtf5q-66`, ADR
+    0069):** for 6.6 the user's word came as K1, K2 and K3: the
+    dependency check's tool is `cargo-deny`, 0.22.3, installed by CI with
+    `cargo install --locked` and cached by its version; two new actions,
+    both GitHub's, `actions/cache` and `actions/attest-build-provenance`;
+    no `cargo-fuzz`, crate or nightly toolchain. No package was added; the
+    lock moved four packages off yanked versions (K4) and four more off
+    RustSec's advisories (K25 to K28).
 
 ### The spike's figures
 
diff --git a/docs/adr/0063-the-playground.md b/docs/adr/0063-the-playground.md
index 17b81226..5ad30e4e 100644
--- a/docs/adr/0063-the-playground.md
+++ b/docs/adr/0063-the-playground.md
@@ -845,6 +845,12 @@ first to run them.
   `Cargo.lock` at `9142d541`: the changed lock made a new key and the
   step tried a save, where on #153 it found the cache up to date.
   Recorded and not fixed in 6.1, by the user's ruling.
+  **Amended 2026-12-.. (branch `claude/loving-archimedes-frtf5q-66`, ADR
+  0069):** fixed in 6.6 by the user's K15: the MSRV job no
+  longer uses `Swatinem/rust-cache`, and compiles its check from nothing
+  each run. 6.6's threat model takes up the frame
+  (`docs/security/threat-model.md`), and its `unsafe` inventory reads
+  `abi.rs` (`docs/security/unsafe.md`).
 - **Linux `selfhost.rs` over its line** (R5): 83.04 s on #154 against
   80 s (macOS 72.14 against 100, Windows 79.28 against 110). 6.1 changes
   neither `selfhost/` nor the native path, and the run was cold. The
diff --git a/docs/adr/0064-the-stability-promise.md b/docs/adr/0064-the-stability-promise.md
index 5b4a678b..cd9e5d9f 100644
--- a/docs/adr/0064-the-stability-promise.md
+++ b/docs/adr/0064-the-stability-promise.md
@@ -262,6 +262,10 @@ together. This confirms ADR 0062 decision 11. **R6,** the MSRV job's
 cache step under cargo 1.78 (ADR 0063 §14), is 6.6's (S10): 6.2 changes
 no workflow.
 
+**Amended 2026-12-.. (branch `claude/loving-archimedes-frtf5q-66`, ADR
+0069):** 6.6 fixed it (K15): the MSRV job runs without
+`Swatinem/rust-cache`.
+
 ### 8. The RFC process (S4, S5)
 
 `docs/rfcs/README.md` and `docs/rfcs/template.md`, the template not
@@ -645,6 +649,10 @@ the TLS handshake with no request sent, and that case was then removed.
   server, with its code, and a deprecated mark in the outline.
 - **6.6** updates `SECURITY.md`'s "Audits" as each part of the hardening
   lands, and fixes R6.
+  **Amended 2026-12-.. (branch `claude/loving-archimedes-frtf5q-66`, ADR
+  0069):** 6.6 lands as one pull request, so "Audits" was
+  rewritten once, with all of it: no external audit, the hardening and
+  its pages in `docs/security/`; and R6 is fixed (K15).
 - **6.7a's error index** keeps retired codes, marked retired, and puts
   `std/dom` on the site and in the snapshots; **6.7b's CLI reference**
   repeats the exit codes.
diff --git a/docs/adr/0065-before-the-freeze.md b/docs/adr/0065-before-the-freeze.md
index c8d7931f..7d4b9356 100644
--- a/docs/adr/0065-before-the-freeze.md
+++ b/docs/adr/0065-before-the-freeze.md
@@ -526,6 +526,10 @@ inside std.
 - **6.5 may deprecate rather than break** the handler type, when it
   decides its handler change.
 - **6.6's `unsafe` inventory** gains `jit.rs`'s `dlopen` and `dlsym`.
+  **Amended 2026-12-.. (branch `claude/loving-archimedes-frtf5q-66`, ADR
+  0069):** it does: `crates/nova-runtime/src/jit.rs`'s two
+  blocks are a row of `docs/security/unsafe.md`, whose arguments point to
+  §9 here.
 - **6.7a's error index** gains E0106 and E0107.
 - **std's bodies check alike in every program,** so the shared path
   serves all of them, and the guard ran about 11 s faster without the
diff --git a/docs/adr/0066-std-regex.md b/docs/adr/0066-std-regex.md
index 563bcd66..294985ad 100644
--- a/docs/adr/0066-std-regex.md
+++ b/docs/adr/0066-std-regex.md
@@ -603,6 +603,12 @@ person's name or email, no model identifier.
 
 - **6.6 fuzzes regex through Nova programs** (`docs/phase-6-plan.md:671-674`),
   the oracle's generator and its P1 rule its starting point.
+  **Amended 2026-12-.. (branch `claude/loving-archimedes-frtf5q-66`, ADR
+  0069):** it does, the oracle's soup and the research's
+  hostile atoms through one generated program,
+  `std_regex_survives_its_fuzz_inputs` in `crates/nova-cli/tests/fuzz.rs`;
+  P1 does not arise, since only `is_match` is compared. The lines this
+  cites in the plan now read `docs/phase-6-plan.md:754-758`.
 - **Compiling an imported std module only when imported,** in both
   compilers, goes to the backlog: the check cost is every program's
   until then (§10).
diff --git a/docs/adr/0067-the-http-client-and-handlers-that-await.md b/docs/adr/0067-the-http-client-and-handlers-that-await.md
index ef023b9f..d6c11648 100644
--- a/docs/adr/0067-the-http-client-and-handlers-that-await.md
+++ b/docs/adr/0067-the-http-client-and-handlers-that-await.md
@@ -854,6 +854,12 @@ numbers; no local path, no person's name or email, no model identifier.
 - **6.6's threat model gains the client and the lookup thread:** the
   URL parser, the response parser and its walls, redirects across
   hosts, the deadline, and the thread's soundness argument (§5).
+  **Amended 2026-12-.. (branch `claude/loving-archimedes-frtf5q-66`, ADR
+  0069):** it does (`docs/security/threat-model.md`), and
+  6.6 fuzzes the URL and response-head parsers through the client, under a
+  test-only variable, `NOVA_TEST_LOOPBACK_ONLY`, that keeps every lookup
+  but `localhost`'s and every connect outside loopback away, beside
+  `NOVA_TEST_TLS_ROOTS` and as unpromised.
 - **6.9 builds on the awaiting handler:** each request builds two state
   objects, about 6% fewer requests a second here; one core and
   `FD_SETSIZE` remain 6.9's (ADR 0013).
diff --git a/docs/adr/0068-https-for-the-http-client.md b/docs/adr/0068-https-for-the-http-client.md
index d2634e06..c1d832f3 100644
--- a/docs/adr/0068-https-for-the-http-client.md
+++ b/docs/adr/0068-https-for-the-http-client.md
@@ -1177,12 +1177,24 @@ path, no person's name or email, no model identifier.
   in built programs), the test variable (loopback peers alone,
   unpromised; misusing it needs code already running on the machine) and
   the link (what a program carries, and what it no longer does).
+  **Amended 2026-12-.. (branch `claude/loving-archimedes-frtf5q-66`, ADR
+  0069):** it does (`docs/security/threat-model.md`),
+  with a second test-only variable beside `NOVA_TEST_TLS_ROOTS`,
+  `NOVA_TEST_LOOPBACK_ONLY`, for lookups and connects (K20, K24). `rustls`
+  moved to 0.23.47 and `rustls-webpki` to 0.103.17, off RustSec's
+  advisories (K25, K26), 0.23.47 the newest whose `ring` provider carries
+  no deprecation, as H16's reason asks.
 - **The roots go stale in built programs:** a program keeps the roots of
   the `nova` that built it (`docs/stability.md:177-178`), and 1.0.9 to
   1.0.12 alone removed nine. There is no system store, by H17; a program
   rebuilt with a later `nova` gets that `nova`'s roots.
 - **6.6's licence check meets CDLA-Permissive-2.0,** its text already in
   the release archive (H28).
+  **Amended 2026-12-.. (branch `claude/loving-archimedes-frtf5q-66`, ADR
+  0069):** it does: `deny.toml` allows it to `webpki-roots`
+  alone, as a one-crate exception with its reason, and
+  `THIRD-PARTY-NOTICES` names `LICENSE-CDLA-PERMISSIVE-2.0` rather than
+  repeating it.
 - **Every native program that does not use the client is smaller,**
   hello world by about 2 MB with the release runtime; one that does
   carries about 0.55 MB of `rustls`, `rustls-webpki` and
diff --git a/docs/adr/0069-hardening.md b/docs/adr/0069-hardening.md
new file mode 100644
index 00000000..21e8d42a
--- /dev/null
+++ b/docs/adr/0069-hardening.md
@@ -0,0 +1,778 @@
+# ADR 0069 — Hardening
+
+## Status
+
+Accepted (2026-12-..). Branch `claude/loving-archimedes-frtf5q-66`
+(`docs/superpowers/specs/2026-12-13-phase-6-6-hardening-design.md`,
+which the user approved on 2026-12-13 with K20 to K24 applied, and the
+plan cut from its prototype,
+`docs/superpowers/plans/2026-12-14-phase-6-6-hardening.md`),
+written as 6.6's prototype was built, from
+`main` at `1b267032` (6.5b, Sakeerin/nova#160, ADR 0068). It carries out
+the plan's 6.6, "what an auditor is handed, and checks that keep it true"
+(`docs/phase-6-plan.md:749`), and with it the in-repository part of the
+plan's gate item 1 (`docs/phase-6-plan.md:41-46`); the external audit is
+recorded as not done. There was no draft pull request, by the spec's
+R21; the figures here are local, measured in the prototype on one Linux
+machine on 2026-12-14, and name no CI run of this pull request (§19). It
+names `main`'s commits only.
+
+The user's decisions, K1 to K28 of 2026-12-13 and K29 and K30 of
+2026-12-14, quoted in the user's words, as the spec's §11 quotes K1 to
+K24; each option's name ends "(แนะนำ)", "recommended", and the words
+after it say what was chosen, a Thai name given in English:
+- **From 6.6's brainstorm, K1 to K19:** **K1** "cargo-deny (แนะนำ)": one
+  tool for licences, bans, sources and advisories, with one `deny.toml`
+  (§5, §6). **K2** "cargo install --locked + cache (แนะนำ)": installed
+  at a pinned version, no third-party action, the binary cached by its
+  version (§6). **K3** "ไม่ใช้ (แนะนำ)" ("not used"): no `cargo-fuzz`;
+  fixed-seed targets in `cargo test` alone, no nightly, crate or tool
+  (§7). **K4** "อัปเดตใน 6.6 (แนะนำ)" ("update in 6.6"): the four yanked
+  packages updated, MSRV 1.78 kept (§13). **K5**
+  "ทุกระบบ รวมไม่เกิน ~30 วินาที (แนะนำ)" ("every system, together at
+  most about 30 seconds"): the targets in the Test job on Linux, macOS
+  and Windows (§7). **K6** "GitHub artifact attestations (แนะนำ)": the
+  job that makes them alone holds their two permissions; no key (§11).
+  **K7** "ทุกตัว ด้วย SHA + tag ใน comment (แนะนำ)" ("every one, by SHA
+  with the tag in a comment") (§10). **K8**
+  "contents: read ระดับ workflow (แนะนำ)" ("contents: read at the
+  workflow level"): writes only on the jobs that write; `benchmarks.yml`
+  kept (§9). **K9** "ตาม plan + parser ของ client (แนะนำ)" ("as the
+  plan, and the client's parsers"): JSON, regex and the request parser,
+  and the client's URL and response-head parsers, through generated
+  programs, one compile a target (§7). **K10**
+  "attribute ที่ root + logos forbid_unsafe (แนะนำ)" ("the attribute at
+  the root, and logos's forbid_unsafe") (§3). **K11**
+  "ตารางในเอกสาร + test เทียบ (แนะนำ)" ("tables in the documents, and a
+  test that compares") (§2, §4). **K12**
+  "มี ทำเองไม่ใช้เครื่องมือใหม่ (แนะนำ)" ("yes, made by our own script,
+  no new tool"): `THIRD-PARTY-NOTICES` in the release archive, with a
+  test (§4). **K13** "นำมาให้คุณตัดสินทีละตัว (แนะนำ)" ("brought to you
+  to decide one by one"): each advisory read against Nova and decided by
+  the user (§5). **K14** "ตามรอบ + lock เปลี่ยน + ก่อน release (แนะนำ)"
+  ("on a schedule, on a lock change, and before a release"): never
+  failing an unrelated pull request (§6). **K15**
+  "ไม่ใช้ rust-cache ใน job MSRV (แนะนำ)" ("no rust-cache in the MSRV
+  job") (§12). **K16** "warn (แนะนำ)": duplicate versions warn (§5).
+  **K17** "เปิดหลัง 6.6 merge (แนะนำ)" ("turned on after 6.6 merges"):
+  GitHub's settings, the user's, from a checklist after the merge
+  (Consequences). **K18** "3 หน้าใน docs/security/ (แนะนำ)" ("three
+  pages in docs/security/") (§1). **K19** "ยังไม่จ้าง (แนะนำ)" ("not
+  hired yet"): no external audit; `SECURITY.md` says so and what 6.6 did
+  (§15).
+- **On the spec's draft, K20 to K24, and the approval:** **K20**
+  "เพิ่ม env var test-only ปิด lookup (แนะนำ)" ("add a test-only
+  variable that shuts lookups") (§8). **K21**
+  "อนุญาตทั้ง 4 อย่าง (แนะนำ)" ("allow all four"): the four network
+  steps, the main session's alone, each logged (§14). **K22**
+  "รอ release จริงครั้งถัดไป (แนะนำ)" ("wait for the next real
+  release"): no tag now; the attestations' first run is the next real
+  release's, and this record says they have not run (§11). **K23**
+  "ยอมรับ PR เดียว (แนะนำ)" ("accept one pull request"): about 3,500 to
+  5,000 lines, a departure (§16). **K24** "ห้ามด้วย (แนะนำ)" ("forbid
+  those too"): the variable also refuses a connect to any address
+  outside loopback, renamed `NOVA_TEST_LOOPBACK_ONLY` (§8). And the
+  spec, "อนุมัติ (แนะนำ)" ("approve"), with R1 to R30, R11 as K20 and
+  K24 change it, R21 as K21 changes it.
+- **On the advisories the prototype's first run found** (§5), K25 to
+  K28: **K25** "อัปเดตเป็น =0.23.47 (แนะนำ)" ("update to =0.23.47"):
+  `rustls`'s exact pins moved from 0.23.45, off RUSTSEC-2026-0346 to
+  0349. **K26** "อัปเดตเป็น 0.103.17 (แนะนำ)" ("update to 0.103.17"):
+  `rustls-webpki`, the lock alone, off RUSTSEC-2026-0382. **K27**
+  "อัปเดตเป็น 1.0.157 (แนะนำ)" ("update to 1.0.157"): `serde_json`, the
+  lock alone, off RUSTSEC-2026-0649, 0650 and 0659. **K28**
+  "อัปเดต cmark + ignore mach (แนะนำ)" ("update cmark, and ignore
+  mach"): `pulldown-cmark`'s pin moved from 0.13.4 to 0.13.6, off
+  RUSTSEC-2026-0414 and 0433, and `mach`'s RUSTSEC-2020-0168 ignored in
+  `deny.toml` with its reason.
+- **On the prototype's size and the CHANGELOG, K29 and K30:** **K29**
+  "PR เดียวตามเดิม (แนะนำ)" ("one pull request, as before"): one pull
+  request, each task in commits of its own with its tests and code, at
+  the size the prototype measured, about 8,570 lines added without
+  `THIRD-PARTY-NOTICES` and 11,165 with it, against K23's 3,500 to
+  5,000, the overrun recorded here (§16). **K30**
+  "เพิ่มหัวข้อ Security (แนะนำ)" ("add a Security heading"): a
+  "Security" heading in the CHANGELOG's `[Unreleased]`, saying which
+  RustSec advisories named versions that `nova` 0.5.0 carried, which of
+  them do not touch Nova, and the versions now; the spec's R23, which
+  had no such heading, amended (§5, §16).
+
+The prototype was built in six parts on one Linux machine, on a local
+branch from the spec's commit, never pushed, after the main session's
+network steps (§14) had moved the lock: part 1 the `unsafe` inventory,
+`forbid` and `logos`, with the lexer's speed and `selfhost.rs` base and
+tip; part 2 the dependency inventory, `deny.toml` and the notices; part 3
+the runtime's test variable, then the fuzz targets; part 4 the JSON round
+trip's ruling, then CI; part 5 the attest job's ruling, then the pages,
+`SECURITY.md` and these records; part 6, on K29 and K30, the CHANGELOG's
+"Security" heading and the user's words in this record. Each part's
+rulings by the main session went in as forward commits, folded into the
+commit they amend.
+
+## Context
+
+The plan's 6.6 (`docs/phase-6-plan.md:748-772`) asks for a threat model,
+the `unsafe` inventory held by a test, `#![forbid(unsafe_code)]` where
+there is no `unsafe`, the dependency inventory, fuzz targets in `cargo
+test` on fixed seeds, the dependency check in CI, `permissions:` in every
+workflow, and an ADR; its gate, the documents merged, the inventory
+tests and the targets passing in CI, and the dependency check passing,
+each exception reasoned. Its P7 and §3 decision 12 left the tool to 6.6's
+spec, on the user's word (ADR 0062's decision 12). At `1b267032` no
+threat model existed; `unsafe` was uncounted and no crate forbade it but
+by the playground's `deny`; no workflow but three set `permissions:`; 57
+`uses:` named a tag or a branch; the MSRV job's cache step failed under
+1.78 (ADR 0063 §14, ADR 0064's R6); four locked packages were yanked;
+and fuzzing was the differential's, through S0 as a subprocess, and the
+regex oracle's. The ADRs before it handed 6.6 the playground's `abi.rs`
+and its frame (ADR 0063), R6 and "Audits" (ADR 0064), `jit.rs`'s `dlopen`
+and `dlsym` (ADR 0065), regex fuzzed through programs (ADR 0066), the
+client, its parsers and its lookup thread (ADR 0067), and the handshake,
+the roots, the test roots' variable, the link and the licence of the
+roots (ADR 0068).
+
+## Decision
+
+### 1. The three pages and their rule (K18, K11, K19)
+
+`docs/security/threat-model.md` (619 lines), `docs/security/unsafe.md`
+(250) and `docs/security/dependencies.md` (511), each opening with the
+date and the commit of `main` it was cut from, `1b267032`, since a page
+cannot name the commit that holds it. **The rule** (the spec's §3.1): no
+page claims more than the code does; each defence ends in "Held by" and
+the test or file that holds it, or is marked unheld, with why. The threat
+model covers `nova` on a developer's machine, std and the runtime in
+every program, the playground, the release and CI; says what is
+protected from whom; takes the plan's ten surfaces first, as the plan
+names them, then the other eight of the spec's §2.1 and the dependencies,
+each with what an attacker controls, the defences and what is left;
+names where an auditor might start; and says what is not done.
+
+**The citations test,**
+`crates/nova-cli/tests/security.rs::the_security_pages_cite_what_exists`,
+reads the three pages and `SECURITY.md`, which points to them (the spec
+named the three). A backticked span is a citation when it is made of
+path characters and its path holds a `/` and starts with an entry of
+the repository's root, or is a bare name with a known extension, or
+carries `:N`, `:N-M` or `::name`; each file and directory must exist,
+each line range lie within its file (line 0, a reversed range and a line
+past the end fail), and each `path::name` name a file that defines `fn
+name` outside its comments and strings, read with the `unsafe`
+scanner's blanking. A span inside a fenced block, a command, a Rust path,
+a licence such as `MIT/Apache-2.0` or a glob cites nothing. The spec
+asked for `path::name` and paths with a known extension; the test also
+holds line ranges, directories and bare names, so a file a page names
+is always findable from the root (`build.rs` alone fails; the runtime's
+is `crates/nova-runtime/build.rs`). A unit,
+`crates/nova-cli/tests/security.rs::a_span_is_read_as_what_it_cites`,
+holds the reading. The test takes about 0.5 s in a debug build.
+
+What a cited test checks is the page's claim, read by a reviewer: the
+test holds that the citation exists, not that it proves the sentence.
+
+### 2. The `unsafe` inventory and its test (K11)
+
+`docs/security/unsafe.md`'s tables between their markers: outside tests,
+one row per file and a column per kind (block, fn, impl, fn type, trait,
+extern unsafe, `#[no_mangle]`, `extern {}`, `transmute`,
+`allow(unsafe_code)`) with what each file's `unsafe` is for; in tests, one
+count per file with `extern {}` and `transmute`, and no `#[no_mangle]` or
+`allow` column, since test code has neither; the native sources; and,
+under `<!-- inventory: crate lints -->`, each of the 24 crate roots with
+its lint and why (the marker and its columns are the prototype's). The
+page ends with the arguments by area: the collector, the executor, the
+descriptor tables and the poller, the exported intrinsics and their
+no-panic scans, the lookup thread, TLS, `jit.rs`'s `dlsym` and `dlopen`,
+the playground's `abi.rs`, `unsafe impl Send for Compiled` and the JIT
+entry's `transmute`, each a pointer to its SAFETY comments and ADR, and
+held by no test.
+
+`every_unsafe_is_in_the_inventory`, in `crates/nova-cli/tests/security.rs`,
+scans every `.rs` file under `crates/` and `std/` with comments, strings
+and character literals blanked, tells test code by its path, by
+`#[cfg(test)]` and `#[test]`, by a `#[cfg(test)] mod x;` and, beyond the
+spec, by a file's own `#![cfg(test)]`; skips `()` and `[]` to an item's
+body; and compares both ways, naming each difference and the lines. Its
+counts agreed, file by file, with the research's script, written apart:
+outside tests 22 files, 180 blocks, 99 fns, 1 impl, 2 fn types, 120
+`#[no_mangle]`, 2 `extern {}`, 3 `transmute`; in tests 15 files. It takes
+about 1 s in a debug build. `security.rs` holds the scanner and its five
+units; at the end of the prototype it is 2,496 lines, the inventories,
+the workflows' test and the citations test together, 1,025 of them the
+`unsafe` inventory's (the spec's estimate for the whole file, 700 to
+1,000).
+
+### 3. `forbid` and `logos` (K10)
+
+`#![forbid(unsafe_code)]` at the roots of the 20 crates with no `unsafe`,
+each with a comment naming `docs/security/unsafe.md`; `#![deny]` with an
+item's `#[allow]` in `nova-cli` and `nova-codegen-cranelift` (R4); the
+playground's `deny` and `abi.rs`'s `allow` kept; the runtime unlinted.
+`nova-lexer` takes `logos` with `forbid_unsafe`, in its own manifest's
+line (R5); the lock does not change.
+
+**What the prototype found, against the spec:** `forbid` builds without
+the feature. The spec (§3.3, §5) expected the derive's `unsafe` to trip
+the lint; for this grammar the derive writes none, with the feature or
+without it. What the feature buys is `logos`'s own unchecked code,
+compiled from its generic methods into `nova-lexer`'s object code
+(`<str as logos::Source>::slice_unchecked` and the token's
+`ManuallyDrop` take): with the feature, `nova-lexer` compiles none, so
+its `forbid` covers all it compiles from its grammar. The mutant that
+removes the feature survived the lint, so a test holds the manifest's
+line instead,
+`crates/nova-cli/tests/security.rs::nova_lexer_takes_logos_with_forbid_unsafe`.
+**Its cost** (the spec's 10% line, R5): `cargo bench` of `nova-lexer`'s
+`lex`, median of seven interleaved runs' medians, 366.19 µs to 379.22 µs
+(+3.56%); `nova parse --dump-tokens` over std's 26 sources, 31
+interleaved runs, 59.6 ms to 63.6 ms (+6.8%), the dumps identical;
+`selfhost.rs`, four runs each interleaved, medians 209.47 s to 211.34 s
+(+0.9%). The playground's wasm 2,371,027 to 2,370,100 bytes. Rust 1.78's
+check of the workspace under `-D warnings`: clean.
+
+### 4. The dependency inventory, the notices and the script (K11, K12)
+
+`.github/scripts/inventory.sh` (459 lines, the spec's 150 to 250), bash,
+cargo and awk alone, writes `docs/security/dependencies.md`'s tables
+between their markers (the summaries by where and by licence, the 231
+crates, the nine npm packages) and `THIRD-PARTY-NOTICES`; with `--check`
+it writes both to a temporary directory and fails on any difference. It
+runs in about 6.4 s with the packages downloaded. Every count of the
+spec's §2.3 held: 125 crates in `nova`, 27 in the runtime, 21 in the
+playground, 18 build-time, 11 other, 74 dev, 3 none. It ran here under
+mawk alone (no gawk on the machine): CI's Dependencies job is its first
+run under gawk.
+
+**The notices:** 125 crates, the 27 of the runtime marked, 64 distinct
+texts, 129,728 bytes (the spec's estimate about 95 KB). The three crates
+with no licence file take the text the other crates of the set most often
+ship for their licence, named: `codespan-reporting` 0.11.1 the Apache-2.0
+text as `ahash` 0.8.12 ships it, not `cranelift-codegen`'s, which carries
+the LLVM exception (the spec's §3.5 example); `wasm-encoder` 0.243.0 the
+MIT text as `adler2` 2.0.1 ships it; `wasmtime-jit-icache-coherence`
+18.0.4 the Apache-2.0 WITH LLVM-exception text as `cranelift` 0.105.4
+ships it. `crossbeam-channel`'s `LICENSE-THIRD-PARTY` stays out: its
+four texts (CC-BY-3.0, Go's licence, Rust's MIT and Apache-2.0) cover an
+example and two tests of the crate's package, none compiled into Nova;
+the crate's own MIT text is in. `release.yml`'s pack step copies the
+file with the four it copied before, and `install_scripts.rs`'s `pack`
+mirrors it.
+
+**The tests:**
+`crates/nova-cli/tests/security.rs::the_dependency_inventory_matches_the_lock`
+(the table's pairs against `Cargo.lock`'s crates.io packages, crates.io
+and the workspace the lock's only sources, each licence read as SPDX
+with `/` as `OR` and allowed by `deny.toml` or its crate's exception,
+every exception naming a crate of the table with that licence, the npm
+table against `tools/vscode-nova/package-lock.json`, the summaries
+against the table) and
+`crates/nova-cli/tests/security.rs::every_crate_in_nova_is_in_the_notices`;
+where each package goes, and whether each text is the crate's own, is
+the script's `--check`, in CI.
+
+### 5. `deny.toml` and the advisories met (K1, K13, K16, K25 to K28, K30)
+
+The file is the spec's §3.6 with one change, the `ignore` entry of K28:
+six code licences allowed to any crate (MIT, Apache-2.0, Apache-2.0 WITH
+LLVM-exception, ISC, BSD-2-Clause, BSD-3-Clause), since each linked
+crate's text reaches the notices; two one-crate exceptions,
+CDLA-Permissive-2.0 to `webpki-roots` (a data agreement, its text in the
+archive since ADR 0068) and Unicode-3.0 to `unicode-ident` (its Unicode
+tables, a build-time dependency of the proc macros, never shipped);
+`multiple-versions = "warn"` (K16); `wildcards = "deny"` with
+`allow-wildcard-paths` for the 13 path-only dev-dependencies, which
+`cargo-deny` 0.22.3 accepts; crates.io alone; every advisory kind
+failing. Every key was accepted as written by 0.22.3. **Duplicates:**
+four warned, `bitflags`, `hashbrown`, `syn` and `windows-sys`, not the
+spec's five: `getrandom` 0.3.4 is a dev-dependency's alone, and
+`cargo-deny` counts no dev-dependency by default.
+
+**The advisories met** by the prototype's first run, on 2026-12-13,
+against RustSec's database at its commit `9af89d8d` (of 2026-12-11), each
+read against Nova and decided by the user: `rustls` 0.23.45, four
+(RUSTSEC-2026-0346, 0347, 0348 and 0349; 0347 needs ECH and 0348 brotli,
+neither used here), updated to 0.23.47, the newest whose `ring` provider
+carries no deprecation (K25); `rustls-webpki` 0.103.15, RUSTSEC-2026-0382,
+updated to 0.103.17 (K26); `serde_json` 1.0.151, RUSTSEC-2026-0649, 0650
+and 0659, updated to 1.0.157 (K27); `pulldown-cmark` 0.13.4,
+RUSTSEC-2026-0414 and 0433, both for wikilinks, which `nova doc` does not
+turn on, updated to 0.13.6 with its pin (K28); and `mach` 0.3.2,
+RUSTSEC-2020-0168, unmaintained, a notice with no vulnerability, reached
+on macOS alone through `cranelift-jit`'s `region`, with no safe upgrade,
+ignored with that reason (K28). `docs/security/dependencies.md`'s table
+of advisories met holds each, with what it reaches and the decision.
+After the updates, `cargo deny --frozen check` against the same database:
+advisories, bans, licences and sources ok.
+
+**What 0.5.0 carried** (K30): `v0.5.0`'s lock, the last release's, read
+against the same database by `cargo-deny` 0.22.3 with nothing ignored,
+gives twelve advisories, the eleven above and RUSTSEC-2026-0381, against
+`webpki-roots` 1.0.9, whose roots include emSign ECC Root CA - G3, which
+6.5b's move to 1.0.12 (ADR 0068's H16) had closed; and the four yanked
+packages (§13). Each of the twelve is in `nova`'s own build alone:
+0.5.0's runtime, the part of `nova` a native program links, holds none
+of these crates, and a WASM build carries no crate. Read against each
+advisory's own text and the code, two touch 0.5.0's `nova`,
+RUSTSEC-2026-0381 and 0382, on its own HTTPS to the index and for
+downloads, through `ureq` 3.2.1, whose roots then held that emSign root.
+The other nine need what Nova does not have: a session store of its own
+that prints its values (0346), ECH (0347), `rustls`'s `brotli` feature
+(0348), a post-quantum key exchange to lose, which the `ring` provider
+does not offer (0349), wikilinks (0414, 0433), `serde_json`'s
+`raw_value` feature, without which there is no `RawValue` and its key
+is not read (0649, 0650), and a JSON map keyed by `bool` (0659);
+`mach`'s is a notice. The CHANGELOG's `[Unreleased]` says so under
+"Security", each line with the version now, and the table of advisories
+met says which reach Nova.
+
+### 6. The CI jobs and their triggers (K1, K2, K14)
+
+`cargo-deny` 0.22.3, the newest on crates.io when the main session
+installed it (R9), is `CARGO_DENY_VERSION` in both workflows; each job
+restores `~/.cargo-deny` from `actions/cache` keyed by that version, the
+OS and the architecture, or builds it by `cargo install --locked`, on the
+runner's stable (0.22.3 declares Rust 1.95). **Dependencies**, a new job
+in `ci.yml` on Ubuntu: `cargo deny --locked check licenses bans
+sources`, `cargo fetch --locked`, `bash .github/scripts/inventory.sh
+--check`. **Advisories**, `.github/workflows/advisories.yml`: daily at
+05:41 UTC, on a pull request that changes `Cargo.lock`, `deny.toml` or
+the workflow, by hand, and called by `release.yml`'s `advisories` job on
+a `v*` tag, which `publish` needs. `ci.yml` runs no advisory check, so a
+new advisory fails no unrelated pull request.
+
+**The workflows' test,**
+`crates/nova-cli/tests/security.rs::the_workflows_are_pinned_read_only_and_wired`,
+reads each file as text, by lines. Its rules are the spec's R30 (rule 7,
+the pack step's files, stays in `install_scripts.rs`'s
+`pack_copies_what_release_yml_packs`, not written twice), and, beyond
+them: `dtolnay/rust-toolchain`'s `toolchain:` equal to the branch it is
+pinned at; one commit per action and tag across the files; a local call
+naming a workflow that exists; the tag comment's form; the two checking
+jobs' commands exactly, the inventory's `--check` among them; their cache
+key by version; both on Ubuntu; `publish`'s own tag condition; the three
+raised jobs present. And, by the main session's ruling on part 4, the
+`attest` job downloads exactly what `publish` downloads, to the same path,
+and attests the glob `publish`'s `gh release create` names, read from
+that command, not written twice. It failed on the workflows of
+`1b267032` with 72 breaches.
+
+### 7. The fuzz targets, their oracles and their time (K3, K5, K9)
+
+`crates/nova-cli/tests/fuzz.rs` (2,385 lines, the spec's 900 to 1,300),
+its own test binary, six targets on two fixed seeds each,
+`0x0006_0006_5EED_0n0m`, and `NOVA_FUZZ=TARGET:SEED:COUNT` for longer
+runs by hand:
+- **The lexer and the parser,** in process on a 64 MB thread, 5 s an
+  input: 4,000 soups a seed, mutations of std's 26 sources (every
+  `.nova` file under `std/`: the spec's `std/*/lib.nova` gives 21), every
+  nesting kind at 127, 128, 129, 1,000 and 20,000, the edges and a
+  hostile set. Oracle: one `Eof`, spans within the source and in order,
+  P0002 once past 128 and never within it. The depth limit is written
+  out, 128 (ADR 0052), not read from `nova_parser::MAX_DEPTH`, since an
+  oracle that reads the code's constant would follow a changed limit.
+- **`std/json`,** 2,000 inputs a seed. Oracle: an error's place within
+  the input, the depth rule, and the round trip. **The round trip
+  compares values, member order free:** the spec's R12 asked that
+  `stringify(parse(t))` give `t` back, and that failed on about one run
+  in three, std's `stringify` leaving member order unspecified (a
+  per-process hash seed); 13 inputs over both seeds, each the same value
+  with its members reordered. Not a fault of std, so no finding under
+  R28. By the main session's ruling the target compares `t` and `u`,
+  both `stringify`'s output, parsed into trees with numbers and strings
+  kept as their texts, arrays in order and object members sorted, a
+  duplicate key in `stringify`'s output failing, and depth past 1,000
+  refused; a `differs` whose two texts are equal fails. Held by
+  `crates/nova-cli/tests/fuzz.rs::the_json_round_trip_compares_values_with_member_order_free`.
+  The 13 inputs, replayed 200 times each, were read back reordered 67
+  times and failed none; the target passed 30 runs of 30.
+- **`std/regex`,** 1,000 patterns a seed, five operations on ASCII and
+  other texts. Oracle: what Nova accepts the `regex` crate accepts, and
+  `is_match` agrees on ASCII texts.
+- **The request head,** 2,000 a seed, with the default limits and a
+  1,024-byte head. Oracle: no head over 8,192 bytes or with more than
+  100 headers accepted, no two `Content-Length`s, the stricter limits
+  never accepting what the default refuses.
+- **The response head,** 300 a seed, over a loopback listener, with
+  `max_redirects(0)`. Oracle: no head over 64 KiB or with more than 100
+  headers, no short body, no redirect followed, the listener counting
+  one connection an input.
+- **The URL,** 1,000 a seed, against a model of `url_of`'s grammar.
+  Oracle: refused as the model refuses; a name fails at once with the
+  lookup rule's error naming the model's host; an address outside
+  loopback fails at once with the connect rule's error naming the
+  model's address and port; the listener's own URLs reach it with the
+  model's target.
+
+The counts are twice the spec's starting points for the programs, and
+the front end's soups 4,000 a seed, toward the spec's 15 s here. The
+three proptests run on fixed seeds, `0x0006_0006_5EED_0701` and `_0702`
+(the spec named none). **The time:** the binary 13.75 s to 15.01 s here,
+debug; alone, the front end 11.17 s, JSON 1.66 s, regex 4.66 s, request
+2.45 s, response 2.61 s, URL 3.10 s. **What each accepts:** 8.8% to 9.6%
+of JSON inputs parse, about half the patterns compile, 19.6% to 21.0% of
+heads and 14.1% to 14.4% of responses are accepted; of the URLs, 71% are
+refused, 15% to 16% are names, 2.5% to 3.1% addresses outside loopback,
+8% to 8.6% the listener's, and 2% to 2.7% dropped; a name or an address
+outside loopback failed within 14 ms at the slowest. Under `strace`, all
+ten programs' connects went to `127.0.0.1`, and none sent a lookup.
+**No target found a fault in Nova.**
+
+### 8. The runtime's test variable (K20, K24)
+
+`NOVA_TEST_LOOPBACK_ONLY`, read by `loopback_only()` in
+`crates/nova-runtime/src/resolve.rs` (set and not empty is on), at each
+lookup and at each address a connect tries. **The lookup rule,** in
+`Entry::poll_lookup` before a thread starts or is counted: a host other
+than `localhost`, the whole name with ASCII case aside, fails at once,
+`NotFound`, `cannot look up <host>: NOVA_TEST_LOOPBACK_ONLY is set, so
+only localhost is looked up`, with no thread and no DNS. **The connect
+rule,** `may_connect_to`, first in `net.rs`'s `open_connect`, before the
+tests' seam and the socket: an address `IpAddr::is_loopback` refuses
+fails, `PermissionDenied`, `NOVA_TEST_LOOPBACK_ONLY is set, so only
+loopback addresses are connected to`. It only takes lookups and connects
+away; **it promises nothing** (`docs/stability.md:77-78`), and is
+documented in `resolve.rs`'s module doc, this record and the threat model
+alone. Held by four unit tests and a child run,
+`only_localhost_is_looked_up_under_the_test_variable`,
+`only_loopback_addresses_may_be_connected_to_under_the_test_variable`,
+`the_test_variable_is_read_from_the_environment` (with its child,
+`the_test_variable_as_a_child_process`) and
+`a_connect_outside_loopback_is_refused_before_any_socket`, each seen red
+first; and in a built program by the canary: the two fuzz programs that
+connect ask for `http://0.0.0.0:<port>/` before any input and stop unless
+the connect rule refuses it. Every fuzz program stops before any request
+if the variable is not set. With the connect rule taken out, the canary's
+connect to `0.0.0.0` reached the program's own `127.0.0.1` listener on
+Linux, and nothing left the machine. The change is 415 lines with its
+module doc and tests (the spec's 150 to 220).
+
+### 9. Permissions (K8)
+
+`permissions: contents: read` at the top of every workflow, with a
+comment; job-level blocks only on `release.yml`'s `publish` (`contents:
+write`), `attest` (`contents: read`, `id-token: write`, `attestations:
+write`) and `advisories` (`contents: read`). `benchmarks.yml` stays.
+
+### 10. The pins (K7)
+
+Every `uses:` by its 40-character commit, its tag in a comment: 62 pins
+and one local call (`./.github/workflows/advisories.yml`), each commit
+read by the main session (§14):
+
+| Action | Uses | Commit | Comment |
+|---|---|---|---|
+| `actions/checkout` | 20 | `11d5960a326750d5838078e36cf38b85af677262` | `# v4` |
+| `actions/setup-node` | 5 | `49933ea5288caeca8642d1e84afbd3f7d6820020` | `# v4` |
+| `actions/upload-artifact` | 6 | `ea165f8d65b6e75b540449e92b4886f43607fa02` | `# v4` |
+| `actions/download-artifact` | 3 | `d3f86a106a0bac45b974a628896c90dbdf5c8093` | `# v4` |
+| `dtolnay/rust-toolchain` | 13 | `e3de266d830a87de7ef0d2a8fd0427848d6e58f1` | `# stable, read 2026-12-13` |
+| `dtolnay/rust-toolchain` | 1 | `0e59212cf88c6551a3acd6a78030b7a19ff88cb8` | `# 1.78, read 2026-12-13` |
+| `Swatinem/rust-cache` | 11 | `d1527c8f67ef9af357290475d4af4b0fab8f12e0` | `# v2` |
+| `actions/cache` | 2 | `55cc8345863c7cc4c66a329aec7e433d2d1c52a9` | `# v6.1.0` |
+| `actions/attest-build-provenance` | 1 | `4d101475d8b20a2381f78447822ac1eab6504dd8` | `# v4.2.2` |
+
+The six old actions are pinned at the commits their current refs name,
+the commits CI resolved on `main` where the research read them, so their
+behaviour does not change; the comments name the major tags read, `# v4`
+and `# v2`, not a release tag, which the refs read did not give.
+`Swatinem/rust-cache`'s `v2` is an annotated tag, pinned at its commit.
+The two new actions take the newest release of their newest major, by
+the spec's §3.10: `actions/cache` 6.1.0 and `attest-build-provenance`
+4.2.2. Each `dtolnay/rust-toolchain` use names its toolchain. **What the
+test cannot see** (accepted by the main session): every use of an action
+moved together to another well-formed commit passes, since the test
+knows the form, not which commit a tag names; GitHub resolves each pin
+when a job starts, and a commit it cannot find fails there.
+
+### 11. Attestations (K6, K22)
+
+A job `attest` in `release.yml`, after `prepare`, on a `v*` tag alone,
+downloads the release artifact and attests `release/dist/*` with
+`actions/attest-build-provenance`: every file the release publishes,
+`SHA256SUMS` among them, in one build-provenance statement signed by a
+short-lived certificate bound to the run, with no key. It alone holds
+`id-token: write` and `attestations: write`; `publish` needs it.
+`SECURITY.md` gains "Verifying a release" (`gh attestation verify <file>
+--repo Sakeerin/nova`) and `docs/releasing.md`'s release check verifies
+each file. **The attestations have not run.** This pull request checks
+their form alone, by the workflows' test and GitHub's reading of
+`release.yml` on this pull request, where `attest` is skipped as a
+tag-only job; the next real release is their first run and their proof,
+and an `attest` that fails there stops that release before `publish`.
+
+### 12. The MSRV job (K15)
+
+`Swatinem/rust-cache` is gone from the MSRV job, with a comment saying
+why: its post step ran `cargo metadata` under 1.78, which cannot read
+`assert_cmd` 2.2.1's `edition2024` manifest, and saved a cache that
+started every run cold (ADR 0063 §14, ADR 0064's R6, now closed). The
+job compiles its check from nothing each run.
+
+### 13. The lock (K4, K25 to K28)
+
+`serde`, `serde_core` and `serde_derive` 1.0.229 to 1.0.230 and
+`pin-project-lite` 0.2.17 to 0.2.19, off yanked versions, by `cargo
+update --precise`: the spec's eight lines exactly. Then K25 to K28:
+`pulldown-cmark` 0.13.6, `rustls` 0.23.47, `rustls-webpki` 0.103.17 and
+`serde_json` 1.0.157, eight lines more, with the pins of `rustls` (the
+runtime's, and `nova-cli`'s dev-dependency) and `pulldown-cmark` moved in
+the manifests; 255 packages before and after; `zeroize` 1.8.2 kept. The
+goldens' `rustls` texts did not change. Rust 1.78's check: clean.
+
+### 14. The network steps (K21)
+
+The main session's alone, each logged in its own record, all on
+2026-12-13, and no test touches the network. One step more did, that
+no one chose: the prototype's Rust 1.78 check named the toolchain as
+CI does, `1.78.0`, which this machine did not have, and rustup's
+auto-install downloaded it on 2026-12-14. It was found while the plan
+was written and removed; the plan's checks name `1.78`, with rustup's
+auto-install turned off. No other step of the prototype touched the
+network. The four:
+1. **`cargo-deny`:** `cargo install --locked cargo-deny` into a
+   temporary root, no version given: 0.22.3, built in 1 min 41 s.
+2. **RustSec's database:** a shallow clone, at its commit `9af89d8d`.
+   `cargo-deny` 0.22.3 has no flag to point at a local copy: the check
+   ran with a temporary `db-path` copy of `deny.toml`, removed after.
+3. **The yanked packages:** the four index entries read (1.0.229 and
+   0.2.17 yanked; 1.0.230, Rust 1.71, and 0.2.19, Rust 1.37, not), then
+   the two `cargo update --precise` commands. And, on K25 to K28, the
+   updates of §13, their crates fetched, and Rust 1.78's check. The
+   step runs again, the main session's, the day the lock's commit is
+   made.
+4. **The actions' commits:** the spec's `gh api` reads were refused for
+   the actions' repositories; the commits were read instead by `git
+   ls-remote` of each public repository, anonymously and read-only (§10),
+   and read again the same way on 2026-12-16, as the plan was written:
+   each the same.
+
+### 15. `SECURITY.md` and the docs (K19)
+
+`SECURITY.md`'s "Audits": no external audit has been done and none is
+booked; the hardening of 6.6, each part with its page; the pages written
+for an auditor, and that an audit's report will be linked with what was
+done about each finding. "Verifying a release" is new, before it, and
+"Scope" says an attestation shows who made a file. `README.md` points to
+"Verifying a release"; `docs/releasing.md` names the two new jobs the
+tag starts and verifies each file's attestation; `CONTRIBUTING.md` asks
+for `docs/security/unsafe.md` with each `unsafe`, and the inventory's
+script after each change to the lock. `docs/stability.md` does not
+change: its "Other `NOVA_` environment variables" already leave the new
+variable outside the promise.
+
+### 16. Departures
+
+From the plan, and from the spec, each the user's or the main session's
+ruling:
+1. **Size** (K23, K29): one pull request of about 3,500 to 5,000 lines
+   by the spec's estimate, against the plan's 1,000 to 2,000. **The
+   prototype:** commits 3 to 9 add 7,699 lines and remove 121,
+   `THIRD-PARTY-NOTICES`' 2,595 aside: the lock 27 and 25; the `unsafe`
+   inventory and `forbid` 1,284 and 15; the dependency inventory 1,526
+   and 37; the runtime's variable 415 and 5; the fuzz targets 2,407 and
+   4; CI 827 and 62; the pages 1,283 and 43. This record and the notes
+   add about 870 more, so about 8,570 lines added before the review's
+   fixes: above K23's figure, on which the user had accepted one pull
+   request. Shown these figures, the user kept one pull request (K29);
+   the overrun is this departure. With K29's and K30's own text and the
+   later rulings, the split measures 8,689 lines added, 990 of them this
+   record and the notes, and 11,284 with `THIRD-PARTY-NOTICES`.
+2. **The plan's "fed random input":** each target's inputs are embedded
+   in one generated program, compiled once (K9).
+3. **The client's URL and response-head parsers** join the plan's
+   targets (K9), under the runtime's variable (K20, K24).
+4. **No type-checker target:** the differential's mutators feed S0's
+   checker on fixed seeds in the Selfhost job.
+5. **`nova-cli` and `nova-codegen-cranelift` under `#![deny]`** (R4).
+6. **The proptests' seeds fixed** (R13).
+7. **Two new actions, both GitHub's,** `actions/cache` and
+   `actions/attest-build-provenance`, beside one new tool.
+8. **The advisory check in `release.yml` on a tag alone.**
+9. **The notices cover `nova` and the runtime,** not the playground's
+   wasm or the `.vsix`'s npm packages.
+10. **ADR 0066's citation** of the plan for 6.6's fuzzing now reads
+    `docs/phase-6-plan.md:754-758` (its dated note).
+11. **A change to the runtime, test-only** (K20, K24).
+12. **The attestations merged unrun** (K22).
+13. **The prototype's findings against the spec:** `forbid` builds
+    without `logos`'s feature, and a test holds the manifest (§3); the
+    JSON round trip compares values (§7); four duplicates, not five (§5);
+    the fallback texts and `crossbeam-channel`'s third-party file (§4);
+    `serde_derive` is build-time, not in `nova`, the runtime and the
+    playground as the spec's §2.3 has it; K25 to K28's versions and
+    `mach`'s ignore, which the spec's §3.6, §3.12 and §7 did not have;
+    the commits read by `git ls-remote`, not `gh api` (§14); the
+    citations test beyond the spec's two forms, and over `SECURITY.md`
+    (§1); the workflows' test beyond R30's rules (§6).
+14. **A "Security" heading in the CHANGELOG** (K30), where R23 had none:
+    under `[Unreleased]`, what 0.5.0 carried, which advisories touch
+    Nova, and the versions now (§5). `SECURITY.md`'s "Disclosure", which
+    names that heading for a release fixing a vulnerability in Nova
+    itself, does not change.
+
+### 17. The figures
+
+All local, on one Linux machine, debug builds unless named:
+- **The suite,** in three runs (`--lib --bins`, `--doc`, and the
+  integration tests by three globs, `security` its own): 2,979 passed, 1
+  failed, 9 ignored in 117 binaries at the base of the prototype; 3,007,
+  1 and 9 in 119 after the pages. The one failure, on this machine alone,
+  is an IPv6 test, red at the base too, the machine having no IPv6.
+- **`selfhost.rs`:** 73 passed and 3 ignored throughout; between 191.53 s
+  and 220.10 s a run across the parts.
+- **The tests' own times:** the `unsafe` inventory about 1 s; the whole
+  `security` binary about 1 s; the citations test about 0.5 s; the fuzz
+  binary 14 s to 15 s; the inventory's `--check` about 6.4 s.
+- **The lexer's cost** (§3); **the fuzz targets'** (§7).
+- **The notices:** 129,728 bytes, 64 texts (§4).
+- **fmt, both Clippy commands, CI's wasm32 Clippy, `nova fmt --check`
+  over `std`, `examples` and `selfhost`, and Rust 1.78's check:** clean at
+  each commit; the lock's sha256 unchanged from the K25 to K28 commit on.
+
+### 18. The mutants
+
+Each run once in the prototype, each restored; red unless named:
+- **The `unsafe` inventory:** an `unsafe {}` in `time.rs`; an `unsafe fn`
+  in `nova-hir` with its `forbid` removed; an `extern "C" {}`; a
+  `transmute`; a `#[no_mangle]`; a `.c` file; a row deleted; a count
+  changed in a row; `forbid` removed from `nova-parser`, and `deny` for
+  it in `nova-lsp`; `deny` removed from `nova-cli`; an `unsafe` block in a
+  test file. An `unsafe` in a comment, a doc comment, a string and a raw
+  string counted by none (green, as meant). The scanner's units: raw
+  strings or characters left unblanked, `#[test]` unread. `logos`'s
+  feature removed: the lint passed, and the manifest's test is red.
+- **The dependency inventory:** a row removed, a version changed, a
+  licence outside the list, a stale exception, an npm version, the
+  summaries, ISC out of the allow-list (`cargo-deny` too), the
+  `webpki-roots` exception out (both), `mach`'s ignore out (`cargo-deny`'s
+  advisories), a crate out of the notices, a runtime mark, a text
+  renumbered or altered (`--check`), the notices out of the pack step, a
+  row's `where` or `runtime` changed, a notice's licence, the script
+  changed. A dev row's licence changed with its summary: the tests pass
+  and `--check` is red, by design.
+- **The runtime's variable:** the lookup rule out; `localhost` as a
+  prefix; the connect rule out of `open_connect`; after the seam; in
+  `target_of`'s numeric branch alone; IPv4 alone; the unspecified
+  address allowed; `ConnectionRefused`; the name misspelt; the read
+  `false`. The canary stopped both connecting programs before any input
+  under each of the last four; `fuzz.rs` not setting the variable
+  stopped all five.
+- **The fuzz targets:** a panic on a rare token pair in the parser;
+  `MAX_DEPTH` 129; a lexer loop on a rare character; `std/json`'s
+  `MAX_DEPTH` 1,000; `stringify` dropping the last key; a loop in `parse`
+  on a rare character (the child limit naming the index); an `.unwrap()`
+  in `std/regex`'s compiler; `\1` read as a literal; a redirect followed
+  at `max_redirects(0)`; `url_of`'s port check out; the host's case kept;
+  the host sliced a character late (the connect rule's error naming
+  `27.0.0.1`). Each oracle broken in turn: the URL model taking user
+  information, the JSON round trip comparing nothing, the regex subset
+  reversed, the request head's oracle at 101 headers. **Survived, by
+  design:** `MAX_HEADER_COUNT` raised in the runtime alone (the request
+  target) and `RESPONSE_MAX_HEAD_BYTES` raised alone, since std checks
+  the same limit again; each red with both sides raised. These are
+  defence in depth that the targets cannot tell apart. **Survived,
+  accepted:** the JSON target accepting any `differs` without the
+  comparison, which nothing on a correct std shows.
+- **The workflows:** 41 red, among them `@v4` restored, a commit of 39
+  characters or with an uppercase or non-hex digit, no tag comment,
+  `contents: write` at a top, `read-all`, a scope added, `id-token` on
+  `publish`, `attest` without `attestations: write`, rust-cache back in
+  MSRV, the tag conditions removed, the advisories job removed or
+  calling another file, the triggers changed, the inventory's check or
+  the fetch removed, `attest` or `advisories` out of `publish`'s `needs`,
+  an advisory check in `ci.yml`, two versions of `cargo-deny`, the notices
+  out of the pack step, the toolchain input removed or wrong, one pin on
+  another commit. And, after the main session's ruling, `attest`'s
+  `subject-path` changed, its download removed, its path or artifact
+  changed, `publish`'s glob changed alone, a second subject: all red; both
+  globs changed together: green, as meant. **Survived, accepted:** every
+  use of an action moved to one other well-formed commit.
+- **The citations test:** a cited test renamed in
+  `crates/nova-index/tests/pack.rs`, with its old name left in a comment
+  too; a cited golden moved; a page citing a missing file or directory;
+  a line past the end, line 0, a reversed range, a range past the end; a
+  function named by a prefix; a page removed; a bare `build.rs`; and its
+  reading broken: citations read as nothing, no blanking, fences read,
+  the line check removed, the name's end unchecked (the unit). A citation
+  inside a fenced block: green, as meant.
+
+### 19. What this pull request's CI runs first
+
+The prototype could not run the workflows, macOS or Windows, or the
+tag-only jobs. This pull request's CI runs first: the fuzz binary's time
+on three systems, against K5's 30 s, and the two client targets'
+loopback exchanges on macOS and Windows; the Dependencies job's first
+build of `cargo-deny` and its cache, and the inventory under gawk; the
+Advisories job against the database of its day, any finding new since
+2026-12-13 going to the user before the merge; the MSRV job without its
+cache; the Selfhost lines with the lexer's checked reads; the Release
+workflow, with `THIRD-PARTY-NOTICES` in every archive, and `advisories`,
+`attest` and `publish` skipped. The figures of those first runs are the
+pull request's, not this record's.
+
+### 20. The rule
+
+The `unsafe` in the repository's Rust, its native sources and each
+crate's lint are in `docs/security/unsafe.md`, held both ways by a test;
+every crate with no `unsafe` forbids it. Every crates.io package of the
+lock is in `docs/security/dependencies.md` with its licence and where it
+goes, and every crate in `nova` is in `THIRD-PARTY-NOTICES`, held by
+tests and by the script's `--check`; a licence, a source or an advisory
+`deny.toml` does not allow fails, and each exception and ignore carries
+its reason. The fuzz targets run on fixed seeds in every CI run, under
+the runtime's test variable, so no input reaches DNS or leaves the
+machine. Every workflow's token reads but where a job writes, every
+action is pinned by its commit, and the release attests what it
+publishes. Every claim of the security pages is held by a test or a
+file, or named unheld, and every file, line and function they cite
+exists. The records name `main`'s commits only, by 8 characters, and
+pull request numbers; no local path, no person's name or email, no model
+identifier.
+
+## Consequences
+
+- **The audit is not done:** the pages are what an auditor is handed,
+  and 6.11's boundary ADR records the external audit as not done (the
+  plan's risk 4), unless one is booked.
+- **An advisory can fail the daily run at any time:** it is read against
+  Nova and brought to the user, an update or an ignore with a reason,
+  entered in `deny.toml` and the table of advisories met; a release
+  waits for a clean check. GitHub stops a public repository's scheduled
+  runs after 60 days without activity; the release's check still gates.
+- **The next real release runs the attestations for the first time,**
+  by 6.10's runbook, which verifies each file (K22).
+- **The user's settings after the merge** (K17), a checklist from the
+  main session: Dependabot alerts on; `main` protected, no force push,
+  the required checks `ci.yml`'s jobs and Dependencies, not Advisories
+  or Release; secret scanning and push protection, the test keys under
+  `tests/tls/` public by design; the default token read-only and Actions
+  not approving pull requests; private vulnerability reporting kept on.
+  Later records note what was set.
+- **ADR 0064's R6 is closed** (§12).
+- **Pins move by hand,** each a pull request; the Node 20 majors stay
+  until a change of their own.
+- **An `unsafe` added, a lock changed, a page's citation moved** each
+  fails a test until its page follows.
+- **The spec's §10 items are additions:** `cargo-fuzz` and a nightly
+  toolchain, Miri, sanitizers, a type-checker target, fuzzing the
+  unpacker and the index; signing with a key, install scripts that
+  verify attestations, reproducible builds, an SBOM; Dependabot's
+  version updates; notices for the playground's wasm and the `.vsix`;
+  new lints in the runtime; more from the test variable than K20 and K24
+  give it.
+
+## References
+
+- Spec: `docs/superpowers/specs/2026-12-13-phase-6-6-hardening-design.md`,
+  and the plan cut from this prototype,
+  `docs/superpowers/plans/2026-12-14-phase-6-6-hardening.md`
+- `docs/phase-6-plan.md` §4's 6.6, gate item 1, P7, §3 decisions 7 and 12,
+  risk 4
+- `docs/security/threat-model.md`, `docs/security/unsafe.md`,
+  `docs/security/dependencies.md`, `SECURITY.md`, `deny.toml`,
+  `THIRD-PARTY-NOTICES`
+- ADRs 0009, 0010, 0020 and 0024 (the collector), 0013 (the poller), 0025
+  (fuzzing mapped to Phase 6), 0031 (the index), 0052 (the depth limit),
+  0062 (decision 12), 0063 (the playground, R6), 0064 (the stability
+  promise, R6), 0065 (`jit.rs`), 0066 (`std/regex`), 0067 (the client),
+  0068 (HTTPS)
diff --git a/docs/phase-6-plan.md b/docs/phase-6-plan.md
index bed11f49..393646cb 100644
--- a/docs/phase-6-plan.md
+++ b/docs/phase-6-plan.md
@@ -771,6 +771,40 @@ in the prototype on Linux on 2026-12-11 and 2026-12-12. This plan's
   `cargo-fuzz` too, or not; the fuzz targets' time in CI; attestations
   for the release's assets; actions pinned by commit.
 
+**Amended 2026-12-.. (6.6, branch `claude/loving-archimedes-frtf5q-66`,
+ADR 0069; spec
+`docs/superpowers/specs/2026-12-13-phase-6-6-hardening-design.md`):**
+6.6 is done, on the user's K1 to K30. What an auditor is handed is in
+`docs/security/`: a threat model of 19 surfaces, the plan's ten first,
+each defence with the test or file that holds it or marked unheld; the
+`unsafe` inventory, held to the code file by file and kind by kind, with
+`#![forbid(unsafe_code)]` in the 20 crates that have none, `nova-lexer`
+taking `logos`'s `forbid_unsafe`; and the dependency inventory, the
+lock's 231 crates.io packages with their licences and where each goes,
+held to `Cargo.lock` by a test and by its script's `--check` in CI, with
+`THIRD-PARTY-NOTICES` in every release archive. A test holds every file,
+line and function the pages cite. Fuzz targets run in `cargo test` on
+fixed seeds, in every CI run: the lexer and the parser in process, and
+JSON, regex, the request parser and the client's URL and response-head
+parsers through generated Nova programs, under a test-only runtime
+variable that keeps every lookup but `localhost`'s and every connect off
+loopback away, so no input reaches DNS or leaves the machine; about 15 s
+together here, debug. The dependency check is `cargo-deny` 0.22.3 (§3
+decision 12's tool, K1): licences, bans and sources on every pull
+request, and RustSec's advisories daily, on a change to the lock and
+before each release, which they gate; its first run found 11 advisories,
+ten closed by updates and `mach`'s, unmaintained, ignored with its
+reason. Every workflow's token reads but where a job writes, every
+action is pinned by its commit, and the release attests its files, their
+first run the next real release's. The four yanked packages moved off.
+Gate item 1's in-repository part (`:41-46`) is met; the external audit
+is not done, and none is booked. The code, tests and pages add 7,699
+lines and remove 121, `THIRD-PARTY-NOTICES` aside, against this plan's
+1,000 to 2,000 and the spec's 3,500 to 5,000 (K23 and K29, one pull
+request); ADR 0069 records the departures and the figures, each measured
+in the prototype on Linux on 2026-12-14. This plan's `path:line`s stay
+`4fe11d55`'s.
+
 ### 6.7 — Documentation 100%
 Two pull requests, in order (§3 decision 6).
 - **6.7a, the measurable parts:** `missing_docs` on every library crate,
diff --git a/nova-spec/00-MASTER-SPEC.md b/nova-spec/00-MASTER-SPEC.md
index dbf6ba17..3a828553 100644
--- a/nova-spec/00-MASTER-SPEC.md
+++ b/nova-spec/00-MASTER-SPEC.md
@@ -1038,6 +1038,17 @@ redirect from `https` to `http` is refused, and no API changes. Every
 native program is now linked without the code it never reaches, so TLS
 costs only the programs that use the client.
 
+**Amended 2026-12-.. (branch `claude/loving-archimedes-frtf5q-66`, ADR
+0069):** the plan's 6.6 hardens the repository for an audit
+(`docs/superpowers/specs/2026-12-13-phase-6-6-hardening-design.md`): a
+threat model and the inventories of `unsafe` code and of dependencies in
+`docs/security/`, each held by a test; `#![forbid(unsafe_code)]` in every
+crate with no `unsafe`; fuzz targets on fixed seeds in `cargo test`; a
+dependency check, `cargo-deny`, in CI; `THIRD-PARTY-NOTICES` in the
+release archive; the workflows' token read-only but where a job writes,
+every action pinned by its commit, and the release's files attested. No
+external audit has been done.
+
 ---
 
 ## 4. Files in This Spec Bundle
@@ -1082,6 +1093,11 @@ This master file references these companions. Read them in order during implemen
 - Fuzz targets in `fuzz/` for parser, lexer, JSON, regex
   **Amended 2026-10-06 (branch `phase-2-closeout`):** there is no `fuzz/`
   directory; `docs/adr/0025-phase-2-boundary.md` maps fuzz targets to Phase 6.
+  **Amended 2026-12-.. (branch `claude/loving-archimedes-frtf5q-66`, ADR
+  0069):** the fuzz targets are tests in `cargo test`, on fixed seeds, in
+  `crates/nova-cli/tests/fuzz.rs`: the lexer and the parser in process,
+  and JSON, regex and `std/http`'s parsers through generated Nova
+  programs; still no `fuzz/`, `cargo fuzz` or nightly toolchain.
 
 ### 5.3 Errors (user-facing)
 - Style: Elm/Rust quality. Every error has:
diff --git a/nova-spec/10-LEXER.md b/nova-spec/10-LEXER.md
index 9bdd0b0c..7fc33e62 100644
--- a/nova-spec/10-LEXER.md
+++ b/nova-spec/10-LEXER.md
@@ -177,6 +177,12 @@ In `crates/nova-lexer/tests/`:
    - Roundtrip: `tokens.iter().map(|t| t.text()).collect::<String>() == original` (when no whitespace involved)
 
 3. **Fuzz target** in `fuzz/fuzz_targets/lex.rs`: feed random bytes, must not panic.
+   **Amended 2026-12-.. (branch `claude/loving-archimedes-frtf5q-66`, ADR
+   0069):** the target is a test,
+   `the_lexer_and_the_parser_survive_their_fuzz_inputs` in
+   `crates/nova-cli/tests/fuzz.rs`, on fixed seeds; the lexer takes
+   `&str`, so random bytes are made text first. No `fuzz/`, and no `cargo
+   fuzz`.
 
 4. **Snapshot of error messages** for each error case.
 
diff --git a/nova-spec/11-PARSER.md b/nova-spec/11-PARSER.md
index 58ae238b..c28f14fe 100644
--- a/nova-spec/11-PARSER.md
+++ b/nova-spec/11-PARSER.md
@@ -633,6 +633,12 @@ and the index are evaluated once
 3. **Roundtrip tests:** `parse(format(parse(s)))` produces same AST (after Phase 3 formatter exists)
 4. **Property tests:** generate random valid AST → format → reparse → assert equal
 5. **Fuzz target:** `fuzz/fuzz_targets/parse.rs` — never panic
+   **Amended 2026-12-.. (branch `claude/loving-archimedes-frtf5q-66`, ADR
+   0069):** the target is a test,
+   `the_lexer_and_the_parser_survive_their_fuzz_inputs` in
+   `crates/nova-cli/tests/fuzz.rs`, on fixed seeds: never a panic, and
+   P0002 once for a nesting past 128 levels and never within it. No
+   `fuzz/`, and no `cargo fuzz`.
 
 ---
 
diff --git a/nova-spec/50-TESTING.md b/nova-spec/50-TESTING.md
index b25f5d6e..ff1825af 100644
--- a/nova-spec/50-TESTING.md
+++ b/nova-spec/50-TESTING.md
@@ -86,6 +86,17 @@ exists, there is no `fuzz/` directory, and §4.2's nightly fuzz job is not in
 `.github/workflows/`. `docs/adr/0025-phase-2-boundary.md` maps fuzz targets
 to Phase 6, beside its security audit.
 
+**Amended 2026-12-.. (branch `claude/loving-archimedes-frtf5q-66`, ADR
+0069):** Phase 6.6 builds them as tests, not `cargo fuzz` targets: six in
+`crates/nova-cli/tests/fuzz.rs`, on two fixed seeds each, in every CI
+run on Linux, macOS and Windows: the lexer and the parser called in
+process, and `std/json`, `std/regex`, `std/http`'s request parser and its
+client's URL and response-head parsers through generated Nova programs.
+`NOVA_FUZZ=TARGET:SEED:COUNT` runs one longer, by hand. There is no
+type-checker target: the self-hosting differential's mutators feed it on
+fixed seeds in the Selfhost job. No `fuzz/`, no `cargo fuzz` and no
+nightly toolchain.
+
 ### 1.8 Benchmarks
 Location: `benches/` per crate
 - Use `criterion`
@@ -224,6 +235,10 @@ jobs:
       - run: cargo fuzz run ${{ matrix.target }} -- -max_total_time=600
 ```
 
+**Amended 2026-12-.. (branch `claude/loving-archimedes-frtf5q-66`, ADR
+0069):** there is no nightly fuzz job; the fuzz targets run on fixed seeds
+in the Test job of every CI run (§1.7's note), and longer runs are local.
+
 ### 4.3 Release pipeline
 On tag `v*`:
 - Build binaries for: linux-x86_64, linux-aarch64, macos-x86_64, macos-aarch64, windows-x86_64
````

- [ ] **Step 3: The day** (ruling (u), decision 72). `bash
  "$P/exec66/redate.sh" records "$(date -u +%F)"`. Expected, `DAY` the
  commit's UTC day:

  ```
  redate: ADR 0069's Status (docs/adr/0069-hardening.md): DAY
  redate: the plan's 6.6 note (docs/phase-6-plan.md): DAY
  redate: the notes in nova-spec/00-MASTER-SPEC.md (nova-spec/00-MASTER-SPEC.md): DAY, DAY
  redate: the notes in nova-spec/10-LEXER.md (nova-spec/10-LEXER.md): DAY
  redate: the notes in nova-spec/11-PARSER.md (nova-spec/11-PARSER.md): DAY
  redate: the notes in nova-spec/50-TESTING.md (nova-spec/50-TESTING.md): DAY, DAY
  redate: the notes in docs/adr/0025-phase-2-boundary.md (docs/adr/0025-phase-2-boundary.md): DAY
  redate: the notes in docs/adr/0062-phase-6-scope.md (docs/adr/0062-phase-6-scope.md): DAY
  redate: the notes in docs/adr/0063-the-playground.md (docs/adr/0063-the-playground.md): DAY
  redate: the notes in docs/adr/0064-the-stability-promise.md (docs/adr/0064-the-stability-promise.md): DAY, DAY
  redate: the notes in docs/adr/0065-before-the-freeze.md (docs/adr/0065-before-the-freeze.md): DAY
  redate: the notes in docs/adr/0066-std-regex.md (docs/adr/0066-std-regex.md): DAY
  redate: the notes in docs/adr/0067-the-http-client-and-handlers-that-await.md (docs/adr/0067-the-http-client-and-handlers-that-await.md): DAY
  redate: the notes in docs/adr/0068-https-for-the-http-client.md (docs/adr/0068-https-for-the-http-client.md): DAY, DAY
  redate: history in CHANGELOG.md, /database at its commit `9af89d8d`, of (DATE): eleven/: 2026-12-11
  redate: history in docs/adr/0069-hardening.md, /which the user approved on (DATE) with K20 to K24 applied/: 2026-12-13
  redate: history in docs/adr/0069-hardening.md, /machine on (DATE), and name no CI run of this pull request/: 2026-12-14
  redate: history in docs/adr/0069-hardening.md, /K1 to K28 of (DATE) and K29 and K30 of\n(DATE), quoted in the user's words/: 2026-12-13, 2026-12-14
  redate: history in docs/adr/0069-hardening.md, /by the prototype's first run, on (DATE),\nagainst RustSec's database at its commit `9af89d8d` \(of (DATE)\)/: 2026-12-13, 2026-12-11
  redate: history in docs/adr/0069-hardening.md, /`# stable, read (DATE)`/: 2026-12-13
  redate: history in docs/adr/0069-hardening.md, /`# 1\.78, read (DATE)`/: 2026-12-13
  redate: history in docs/adr/0069-hardening.md, /all on\n(DATE), and no test touches the network/: 2026-12-13
  redate: history in docs/adr/0069-hardening.md, /auto-install downloaded it on (DATE)\. It was found/: 2026-12-14
  redate: history in docs/adr/0069-hardening.md, /read again the same way on (DATE), as the plan was written/: 2026-12-16
  redate: history in docs/adr/0069-hardening.md, /any finding new since\n(DATE) going to the user before the merge/: 2026-12-13
  redate: history in docs/phase-6-plan.md, /in the prototype on Linux on (DATE)\. This plan's/: 2026-12-14
  redate: ok
  ```

  The block carries the placeholder `2026-12-..` in each of the eighteen
  places (decision 72); the command writes the execution's own day, and
  Step 4's `--check` reads each from its file.
- [ ] **Step 4: The checks.** Run, before the commit, each a command of its
  own (the fourth reads a day from a file and uses it in the same line;
  each tool call is a fresh shell):

  ```sh
  python3 -I "$P/exec66/cites69.py" | tail -n 1
  python3 -I "$P/exec66/recchk69.py" "$P/exec66/msg-66-t8.txt" | tail -n 2
  bash "$P/exec66/redate.sh" --check records 2026-01-01 | tail -n 1; bash "$P/exec66/redate.sh" --check records "$(date -u +%F)" | tail -n 1
  D7=$(sed -n 's/^It describes the repository as of \([0-9-]*\), Phase 6\.6 (ADR 0069), from$/\1/p' docs/security/dependencies.md); echo "$D7"; bash "$P/exec66/redate.sh" --check pages "$D7" | tail -n 1
  python3 -I "$P/exec66/thai69.py" | tail -n 1
  awk '/^## \[/ {s = $0} /^### Security$/ {print s}' CHANGELOG.md
  bash .github/scripts/release-notes.sh Unreleased CHANGELOG.md > "$P/exec66/t8-unreleased.txt"; echo "exit $? $(wc -l < "$P/exec66/t8-unreleased.txt") lines"
  git show 1b267032:CHANGELOG.md > "$P/exec66/cl-base.md"
  diff <(bash .github/scripts/release-notes.sh 0.5.0 "$P/exec66/cl-base.md") <(bash .github/scripts/release-notes.sh 0.5.0 CHANGELOG.md) && echo "0.5.0 unchanged $(bash .github/scripts/release-notes.sh 0.5.0 CHANGELOG.md | wc -l) lines"
  ```

  Expected: `cites: ok 7, paths 26`; `recchk: 994 lines read, 12 hex words,
  18 branch names (the records'), 1 pull request references, 2 names built,
  0 pending; files [...]`, the fifteen records, and `recchk: ok` (with the
  message, before the commit; after it, with `BASE69` Task 7's commit and
  no message, the same files give 990: ADR 0069 read from the diff, not
  whole, and the message's three lines gone; a record that does not differ,
  another file that does, or a date placeholder left, fails it);
  `redate: FAILED` (a wrong day) then `redate: ok`; Task 7's day and
  `redate: ok`; `thai: ok 31`; `## [Unreleased]`, the one Security heading;
  `exit 0 253 lines` (177 before: `### Added`'s, `### Changed`'s and
  `### Security`'s 6.6 entries, the section the next release's notes come
  from); `0.5.0 unchanged 627 lines`: the Release workflow's `prepare` job
  writes this pull request's notes from the workspace's version, 0.5.0
  (`.github/workflows/release.yml:323` reads it from `Cargo.toml` and
  `:341` runs `release-notes.sh` on it), and this branch leaves that
  section as it was. **If the day turned since Step 3,** the third line's
  second `--check` prints `redate: FAILED` too, the eighteen places holding
  the day before: Step 3 runs again, as written, then this step, before
  Step 5. The twelve hex words are `1b267032` and `4fe11d55`, `main`'s
  commits the records cite, the advisory database's `9af89d8d` and the nine
  actions' commits, classified; the one pull request reference is ADR
  0069's to #160. No build or test reads the records (decision 74): the
  suite does not run. Any other output: stop, record it in the ledger, and
  ask the main session before going on; a test failing outside the task's
  blocks is decision 86's. The replay ran Step 3 at 04:54Z,
  `redate.sh records 2026-12-16`, each line above with that day, and Step
  4's lines as here but `recchk69.py`'s second, `recchk: FAILED (1)`, its
  first line exactly as above (994 lines, the fifteen files): its one
  `FAIL` line was ADR 0069's `--repo <owner>/nova`, which ruling (ag)
  allows (Step 1; decision 64), the script as now written printing
  `recchk: ok` on that commit; Step 5's run the same (990 lines). The
  commit fell on Step 3's day: no amend.
- [ ] **Step 5: Commit.** `git add -A`; `git status --short` lists one `A`
  and fourteen `M`; `git commit -F "$P/exec66/msg-66-t8.txt"`; then `bash
  "$P/exec66/redate.sh" --check records "$(TZ=UTC git log -1
  --date=format-local:%Y-%m-%d --format=%ad)" | tail -n 1` prints
  `redate: ok`, and `BASE69=HEAD~1 python3 -I "$P/exec66/recchk69.py" |
  tail -n 1` prints `recchk: ok`. `git diff --stat 12af225d HEAD -- .
  ':(exclude)docs/superpowers' | tail -n 1` prints ` 17 files changed, 21
  insertions(+), 21 deletions(-)`: the dated lines alone, Task 7's three
  and this task's eighteen, in seventeen files. **If the day turned between
  Step 3 and the commit** (the first check prints `redate: FAILED`), the
  eighteen places take the commit's own day, which the amend keeps, and the
  commit is amended, before Task 9, each a command of its own:

  ```sh
  bash "$P/exec66/redate.sh" records "$(TZ=UTC git log -1 --date=format-local:%Y-%m-%d --format=%ad)" | tail -n 1
  git add -A; git status --short
  git commit --amend -F "$P/exec66/msg-66-t8.txt"
  git status --short
  bash "$P/exec66/redate.sh" --check records "$(TZ=UTC git log -1 --date=format-local:%Y-%m-%d --format=%ad)" | tail -n 1
  BASE69=HEAD~1 python3 -I "$P/exec66/recchk69.py" | tail -n 1
  git diff --stat 12af225d HEAD -- . ':(exclude)docs/superpowers' | tail -n 1
  ```

  Expected: `redate: ok`; fourteen `M` (ADR 0069 among them, now the
  commit's); the amended commit, its `Date:` the first commit's; nothing (a
  file the amend left out would be listed); `redate: ok`; `recchk: ok`; and
  ` 17 files changed, 21 insertions(+), 21 deletions(-)`.

### Task 9: Verification, the mutants, the review, the pull request and the merge

**Files:** none in the repository but the review's fixes (Step 8) and a fix
that this pull request's CI calls for (Step 10), each on its own commit.
Everything else under `$P/exec66/`.

- [ ] **Step 1: The mutants' script.** `mutants69.py`, the 154 mutants
  (decision 82), each with its edits, its runs and what must fail, and the
  runner, in one script, as 6.5b's `mutants68.py`:

```sh
cat > "$P/exec66/mutants69.py" <<'NOVA_66_EOF'
#!/usr/bin/env python3
"""mutants69.py --list | --check | ID...: the plan's 154 mutants (decision 82),
152 as the prototype ran them in its parts 1 to 5
(`$P/proto66/p1/mutants/mut.py`, `p2/mutants/mut.py`, `p3/mutants/mut6.py` and
`mut7.py`, `p4/mutants/mutA.py` and `mutB.py`, `p5/mutants/mut9.py` and
`mutA.py`) and two this plan added for two tests no run had shown red (M2.19
and M3.23, decision 69), each edit's old text taken at the plan's last commit,
one script for what 6.5b's mutants68.py did.
Run from the repository's root, in the foreground, at the tree's HEAD, after
the build. An entry is

    (ID, what, edits, runs, expect, kind)

edits: (path, old, new), `old` occurring exactly once in the file;
(path, old, new, "all"), `old` occurring at least once, every one replaced;
(path, "append", text); (path, "create", text), the file not there before;
(path, "remove"); (path, "move", to); (path, "after", anchor, old, new), the
first `old` after `anchor`, which occurs once. If an old text is not there as
asked, nothing is written and the run stops. runs: (kind, names): "sec", the
security tests by exact name; "pack", install_scripts' pack test; "lib", the
libraries' tests whose names hold one of the filters; "fuzz", the fuzz targets
by exact name; "check", `inventory.sh --check`; "lic", `cargo-deny check
licenses`; "adv", `cargo-deny check advisories` against the database's copy,
through a copy of deny.toml with its `db-path`, outside the tree. expect: the
exact set of what fails: each `test NAME ... FAILED` of the runs, and
"(inventory.sh --check)", "(cargo-deny licenses)", "(cargo-deny advisories)"
or "(the build)" for a check or a build that fails. kind: "caught", or
"survives" (accepted, named in ADR 0069) or "green" (by design), whose expect
is empty.

Each mutant: the tree checked clean; its edits made; if it edits Rust, Nova or
a manifest (a code mutant), `cargo build --locked --workspace` and its runs'
test executables built (the rebuild after applying); its runs, each under a
time limit, each in a process group of its own, killed whole on the limit;
its files restored (`git checkout --`, a created file removed, a moved file
moved back); a code mutant's build and executables again (the rebuild after
restoring); the tree checked clean. A text mutant (a page, a table,
deny.toml, the notices, a workflow, the script) runs what it names on the
built binaries, with no rebuild. `--list` prints how many there are and how
many are code mutants; `--check` only checks that each edit's old text is
there as asked. Results are appended to $EXEC/mut/results.txt, each mutant's
log in $EXEC/mut/ID.log ($EXEC is $P/exec66 unless set); the disk is logged
before each build and run in $EXEC/logs/df.log, after TMPDIR is emptied, but
only when its real path lies inside $P's: an empty value, `/`, the system's
temporary directory, $P itself or a path outside it is refused, nothing is
removed, and the mutant's log says so; under 6,451 MiB the run stops. SIGTERM
(an outer `timeout`) kills the running command's group and restores the
mutant's files before it exits. No mutant touches Cargo.lock."""
import os
import re
import signal
import subprocess
import sys
import time

# Files.
TIME, HIR = "crates/nova-runtime/src/time.rs", "crates/nova-hir/src/lib.rs"
UM, DM, TM, SM = ("docs/security/unsafe.md", "docs/security/dependencies.md", "docs/security/threat-model.md",
                  "SECURITY.md")
SR, FZ = "crates/nova-cli/tests/security.rs", "crates/nova-cli/tests/fuzz.rs"
N, INV, DENY = "THIRD-PARTY-NOTICES", ".github/scripts/inventory.sh", "deny.toml"
RES, NET, RTH = "crates/nova-runtime/src/resolve.rs", "crates/nova-runtime/src/net.rs", "crates/nova-runtime/src/http.rs"
PAR, PLIB, LEX = "crates/nova-parser/src/grammar.rs", "crates/nova-parser/src/lib.rs", "crates/nova-lexer/src/lib.rs"
JSON, RX, HTTP = "std/json/lib.nova", "std/regex/lib.nova", "std/http/lib.nova"
W = ".github/workflows/"
REL = W + "release.yml"

# Tests.
U = ["the_scanner_counts_no_unsafe_in_a_comment_or_a_literal",
     "the_scanner_tells_a_char_from_a_lifetime_and_keeps_lines", "the_scanner_tells_each_kind",
     "the_scanner_refuses_an_unsafe_it_does_not_know", "the_scanner_finds_test_code",
     "test_files_and_modules_are_found_by_their_paths"]
INVT, LOGOS, LINT = ("every_unsafe_is_in_the_inventory", "nova_lexer_takes_logos_with_forbid_unsafe",
                     "a_root_lint_is_read_from_its_inner_attributes")
DEPS, NOTICES, SPDX = ("the_dependency_inventory_matches_the_lock", "every_crate_in_nova_is_in_the_notices",
                       "a_licence_is_read_as_spdx_with_the_old_slash")
WF, CITE, SPAN = ("the_workflows_are_pinned_read_only_and_wired", "the_security_pages_cite_what_exists",
                  "a_span_is_read_as_what_it_cites")
PACK = "pack_copies_what_release_yml_packs"
SEC2 = [("sec", U + [LINT, INVT, LOGOS])]
SEC3 = [("sec", U + [LINT, INVT, LOGOS, DEPS, NOTICES, SPDX])]
WFR = [("sec", [WF]), ("pack", [PACK])]
CITES = [("sec", [CITE, SPAN])]
T1, T2, T3 = ("the_lexer_and_the_parser_survive_their_fuzz_inputs", "std_json_survives_its_fuzz_inputs",
              "std_regex_survives_its_fuzz_inputs")
T4, T5, T6 = ("std_http_parses_its_fuzz_request_heads", "the_client_reads_its_fuzz_response_heads",
              "the_client_reads_its_fuzz_urls")
TJ = "the_json_round_trip_compares_values_with_member_order_free"
R1, R2, R3, R4 = ("resolve::tests::only_localhost_is_looked_up_under_the_test_variable",
                  "resolve::tests::only_loopback_addresses_may_be_connected_to_under_the_test_variable",
                  "resolve::tests::the_test_variable_is_read_from_the_environment",
                  "resolve::tests::the_test_variable_as_a_child_process")
N1 = "net::tests::a_connect_outside_loopback_is_refused_before_any_socket"
VAR = [("lib", ["resolve::tests::", "net::tests::a_connect_outside_loopback"])]
CHECK, LIC, ADV, BUILD = "(inventory.sh --check)", "(cargo-deny licenses)", "(cargo-deny advisories)", "(the build)"

# Texts the edits share.
CO = "actions/checkout@11d5960a326750d5838078e36cf38b85af677262 # v4"
OTHER = "actions/checkout@0057852bfaa89a56745cba8c7296529d2fc39830 # v4"
TAG = "github.event_name == 'push' && startsWith(github.ref, 'refs/tags/v')"
DL = "actions/download-artifact@d3f86a106a0bac45b974a628896c90dbdf5c8093 # v4"
A_HEAD = "      attestations: write\n    steps:\n      - uses: " + DL + "\n        with:\n          name: release\n          path: release\n"
P_HEAD = "      contents: write\n    steps:\n      - uses: " + DL + "\n        with:\n          name: release\n          path: release\n"
FENCE = "`" * 3  # a code fence, written so that no fence breaks the plan's own


def expr(name):
    """A GitHub expression around `name`, a dollar and two braces each side, written so that no
    double brace stands in this plan's text, where it would read as a placeholder."""
    return "$" + "{" + "{ " + name + " }" + "}"


GH_END = '${prerelease[@]+"${prerelease[@]}"} release/dist/*'
STUB = "    if s.len() < usize::MAX {\n        return None;\n    }\n"
CANARY = ('    let url = "http://0.0.0.0:${port}/canary"\n'
          '    let want = "Connect cannot connect to 0.0.0.0:${port}: @WORDS@"\n')
CANARY_80 = ('    let url = "http://0.0.0.0/canary"\n'
             '    let want = "Connect cannot connect to 0.0.0.0:80: @WORDS@"\n')
LOOKUP_RULE = ("        if lookup.slot.is_none()\n            && loopback_only()\n"
               "            && !lookup.host.eq_ignore_ascii_case(\"localhost\")\n        {\n"
               "            return LookupStep::Failed(cannot_look_up(&lookup.host, LOOKUP_RULE));\n        }\n")
SEAM = ("    crate::resolve::may_connect_to(addr)?;\n    #[cfg(test)]\n    if CONNECT_PENDS_FOR_TEST.with(Cell::get) {\n"
        "        return never_writable_for_test();\n    }\n")
SEAM_AFTER = ("    #[cfg(test)]\n    if CONNECT_PENDS_FOR_TEST.with(Cell::get) {\n        return never_writable_for_test();\n"
              "    }\n    crate::resolve::may_connect_to(addr)?;\n")
RULE = "if loopback_only() && !addr.ip().is_loopback() {"
NAME = 'const LOOPBACK_ONLY_VAR: &str = "NOVA_TEST_LOOPBACK_ONLY";'
READ = "    matches!(std::env::var_os(LOOPBACK_ONLY_VAR), Some(value) if !value.is_empty())"
IGNORE = ('ignore = [\n    { id = "RUSTSEC-2020-0168", reason = "mach 0.3.2 is unmaintained: a notice, with no '
          "vulnerability; it reaches the build on macOS alone, through cranelift-jit's region, and has no safe "
          'upgrade; the user ruled to ignore it in 6.6 (K28)" },\n]\n')

MUTANTS = [
    # Task 2, the unsafe inventory (part 1's M1 to M15 and S1 to S3, ruling (a)'s M12; M2.19 this plan's).
    ("M2.1", "an unsafe block in the runtime's time.rs", [(TIME, "append", "\npub fn mutant_m1() {\n    unsafe {}\n}\n")],
     SEC2, {INVT}, "caught"),
    ("M2.2", "an unsafe fn in nova-hir, its forbid removed so that it compiles",
     [(HIR, "#![forbid(unsafe_code)]\n", ""), (HIR, "append", "\npub unsafe fn mutant_m2() {}\n")], SEC2, {INVT}, "caught"),
    ("M2.3", "an extern \"C\" block in the runtime", [(TIME, "append", '\nextern "C" {\n    fn mutant_m3();\n}\n')],
     SEC2, {INVT}, "caught"),
    ("M2.4", "a transmute in the runtime",
     [(TIME, "append", "\npub fn mutant_m4(x: u32) -> f32 {\n    unsafe { std::mem::transmute(x) }\n}\n")],
     SEC2, {INVT}, "caught"),
    ("M2.5", "a #[no_mangle] in the runtime", [(TIME, "append", '\n#[no_mangle]\npub extern "C" fn nova_rt_mutant_m5() {}\n')],
     SEC2, {INVT}, "caught"),
    ("M2.6", "a .c file in the runtime", [("crates/nova-runtime/src/mutant_m6.c", "create",
                                          "int mutant_m6(void) { return 0; }\n")], SEC2, {INVT}, "caught"),
    ("M2.7", "ui.rs's row deleted from unsafe.md",
     [(UM, "| `crates/nova-runtime/src/ui.rs` | 0 | 0 | 0 | 0 | 0 | 0 | 6 | 0 | 0 | 0 | `std/ui`'s state, exported |\n", "")],
     SEC2, {INVT}, "caught"),
    ("M2.8", "net.rs's block count 49 to 50 in the table",
     [(UM, "| `crates/nova-runtime/src/net.rs` | 49 |", "| `crates/nova-runtime/src/net.rs` | 50 |")], SEC2, {INVT}, "caught"),
    ("M2.9", "unsafe in a comment, a doc comment, a string and a raw string",
     [(TIME, "append", '\n// unsafe { a() }\n/// unsafe fn b() {}\npub const MUTANT_M9_S: &str = "unsafe { c() }";\n'
       'pub const MUTANT_M9_R: &str = r#"unsafe { "d" }"#;\n')], SEC2, set(), "green"),
    ("M2.10", "forbid removed from nova-parser", [(PLIB, "#![forbid(unsafe_code)]\n", "")], SEC2, {INVT}, "caught"),
    ("M2.11", "forbid made deny in nova-lsp",
     [("crates/nova-lsp/src/lib.rs", "#![forbid(unsafe_code)]\n", "#![deny(unsafe_code)]\n")], SEC2, {INVT}, "caught"),
    ("M2.12", "logos's forbid_unsafe feature removed",
     [("crates/nova-lexer/Cargo.toml", 'logos = { workspace = true, features = ["forbid_unsafe"] }\n',
       "logos = { workspace = true }\n")], SEC2, {LOGOS}, "caught"),
    ("M2.13", "an unsafe block in a test file",
     [("crates/nova-runtime/tests/signal_sigint.rs", "append", "\n#[test]\nfn mutant_m13() {\n    unsafe {}\n}\n")],
     SEC2, {INVT}, "caught"),
    ("M2.14", "deny removed from nova-cli's root", [("crates/nova-cli/src/main.rs", "#![deny(unsafe_code)]\n", "")],
     SEC2, {INVT}, "caught"),
    ("M2.15", "run.rs's item allow removed",
     [("crates/nova-cli/src/cmd/run.rs", "#[allow(unsafe_code)] // against the crate's `deny`: docs/security/unsafe.md\n", "")],
     SEC2, {BUILD}, "caught"),
    ("M2.16", "the scanner: raw strings not blanked",
     [(SR, "fn raw_string(s: &[char], i: usize) -> Option<usize> {\n",
       "fn raw_string(s: &[char], i: usize) -> Option<usize> {\n" + STUB)], SEC2, {INVT, U[0]}, "caught"),
    ("M2.17", "the scanner: characters not blanked",
     [(SR, "fn char_literal(s: &[char], i: usize) -> Option<usize> {\n",
       "fn char_literal(s: &[char], i: usize) -> Option<usize> {\n" + STUB)], SEC2, {INVT, U[1], U[4]}, "caught"),
    ("M2.18", "the scanner: #[test] items not test code",
     [(SR, '.or_else(|| tokens(b, i, &["#", "[", "test", "]"]))', '.or_else(|| tokens(b, i, &["#", "[", "tset", "]"]))')],
     SEC2, {U[4]}, "caught"),
    ("M2.19", "the scanner's paths: benches/ not test code",
     [(SR, '"tests" | "benches" | "examples"', '"tests" | "examples"')], SEC2, {U[5]}, "caught"),
    # Task 3, the dependency inventory (part 2's D1 to D22; M3.23 this plan's).
    ("M3.1", "a crates row removed", [(DM, "| adler2 | 2.0.1 | 0BSD OR MIT OR Apache-2.0 | nova | no | no |\n", "")],
     SEC3, {DEPS, NOTICES}, "caught"),
    ("M3.2", "a row's version changed", [(DM, "| adler2 | 2.0.1 |", "| adler2 | 2.0.2 |")], SEC3, {DEPS, NOTICES}, "caught"),
    ("M3.3", "a row's licence GPL-3.0-only",
     [(DM, "| ahash | 0.8.12 | MIT OR Apache-2.0 |", "| ahash | 0.8.12 | GPL-3.0-only |")], SEC3, {DEPS, NOTICES}, "caught"),
    ("M3.4", "an exception for a crate not in the table",
     [(DENY, '    { crate = "unicode-ident", allow = ["Unicode-3.0"] },\n',
       '    { crate = "unicode-ident", allow = ["Unicode-3.0"] },\n    { crate = "no-such-crate", allow = ["GPL-3.0-only"] },\n')],
     SEC3, {DEPS}, "caught"),
    ("M3.5", "an npm package's version", [(DM, "| semver | 7.8.5 | ISC |", "| semver | 7.8.6 | ISC |")], SEC3, {DEPS}, "caught"),
    ("M3.6", "the summary by where", [(DM, "| `nova` | 125 |", "| `nova` | 124 |")], SEC3, {DEPS}, "caught"),
    ("M3.7", "the summary by licence", [(DM, "| MIT | 31 | 19 |", "| MIT | 31 | 18 |")], SEC3, {DEPS}, "caught"),
    ("M3.8", "ISC out of the allow-list", [(DENY, '    "ISC",\n', "")], SEC3 + [("lic", [])], {DEPS, LIC}, "caught"),
    ("M3.9", "webpki-roots' exception out",
     [(DENY, '    { crate = "webpki-roots", allow = ["CDLA-Permissive-2.0"] },\n', "")], SEC3 + [("lic", [])],
     {DEPS, LIC}, "caught"),
    ("M3.10", "mach's ignore out", [(DENY, IGNORE, "ignore = []\n")], [("adv", [])], {ADV}, "caught"),
    ("M3.11", "a crate out of the notices",
     [(N, "- adler2 2.0.1: 0BSD OR MIT OR Apache-2.0; https://github.com/oyvindln/adler2; text 1\n", "")],
     SEC3, {NOTICES}, "caught"),
    ("M3.12", "a (runtime) mark removed", [(N, "- anyhow 1.0.104 (runtime): ", "- anyhow 1.0.104: ")], SEC3, {NOTICES}, "caught"),
    ("M3.13", "a text's header renumbered", [(N, "\nText 5: MIT\n", "\nText 99: MIT\n")], SEC3, {NOTICES}, "caught"),
    ("M3.14", "a licence text altered",
     [(N, "after", "\nText 12: ", "Licensed under the Apache License", "Licenced under the Apache License")],
     [("check", [])], {CHECK}, "caught"),
    ("M3.15", "THIRD-PARTY-NOTICES out of release.yml's pack step",
     [(REL, 'LICENSE-CDLA-PERMISSIVE-2.0 THIRD-PARTY-NOTICES "dist/$name/"', 'LICENSE-CDLA-PERMISSIVE-2.0 "dist/$name/"')],
     [("pack", [PACK])], {PACK}, "caught"),
    ("M3.16", "a row's where nova to dev",
     [(DM, "| adler2 | 2.0.1 | 0BSD OR MIT OR Apache-2.0 | nova |", "| adler2 | 2.0.1 | 0BSD OR MIT OR Apache-2.0 | dev |")],
     SEC3, {DEPS, NOTICES}, "caught"),
    ("M3.17", "runtime yes on a dev row",
     [(DM, "| aho-corasick | 1.1.5 | Unlicense OR MIT | dev | no |", "| aho-corasick | 1.1.5 | Unlicense OR MIT | dev | yes |")],
     SEC3, {DEPS}, "caught"),
    ("M3.18", "a crate's licence in the notices differing from its row",
     [(N, "- ahash 0.8.12: MIT OR Apache-2.0;", "- ahash 0.8.12: MIT;")], SEC3, {NOTICES}, "caught"),
    ("M3.19", "the script: MIT and Apache-2.0 swapped in its preference",
     [(INV, '    if (id == "MIT") return 1\n    if (id == "Apache-2.0") return 2\n',
       '    if (id == "MIT") return 2\n    if (id == "Apache-2.0") return 1\n')], [("check", [])], {CHECK}, "caught"),
    ("M3.20", "the script: where's order, build before nova",
     [(INV, '    if ((("nova", k) in in_set)) where = "nova"\n    else if ((("build", k) in in_set)) where = "build"',
       '    if ((("build", k) in in_set)) where = "build"\n    else if ((("nova", k) in in_set)) where = "nova"')],
     [("check", [])], {CHECK}, "caught"),
    ("M3.21", "an npm row removed", [(DM, "| minimatch | 10.2.6 | BlueOak-1.0.0 |\n", "")], SEC3, {DEPS}, "caught"),
    ("M3.22", "a dev row's licence and its summary changed together",
     [(DM, "| anes | 0.1.6 | MIT OR Apache-2.0 | dev |", "| anes | 0.1.6 | MIT | dev |"),
      (DM, "| MIT OR Apache-2.0 | 125 | 67 |", "| MIT OR Apache-2.0 | 124 | 67 |"),
      (DM, "| MIT | 31 | 19 |", "| MIT | 32 | 19 |")], SEC3 + [("check", [])], {CHECK}, "caught"),
    ("M3.23", "the licence reader: the old slash read as AND",
     [(SR, ".replace('/', \" OR \")", ".replace('/', \" AND \")")], SEC3, {SPDX, DEPS}, "caught"),
    # Task 4, the test variable (part 3's M1 to M10).
    ("M4.1", "the lookup rule out of poll_lookup", [(RES, LOOKUP_RULE, "")], VAR, {R1, R3, R4}, "caught"),
    ("M4.2", "localhost matched as a prefix",
     [(RES, '!lookup.host.eq_ignore_ascii_case("localhost")', '!lookup.host.to_ascii_lowercase().starts_with("localhost")')],
     VAR, {R1}, "caught"),
    ("M4.3", "the connect rule out of open_connect",
     [(NET, "    crate::resolve::may_connect_to(addr)?;\n    #[cfg(test)]", "    #[cfg(test)]")], VAR, {N1}, "caught"),
    ("M4.4", "the connect rule after the tests' seam", [(NET, SEAM, SEAM_AFTER)], VAR, {N1}, "caught"),
    ("M4.5", "the connect rule in target_of's numeric branch alone",
     [(NET, "    crate::resolve::may_connect_to(addr)?;\n    #[cfg(test)]", "    #[cfg(test)]"),
      (RES, "    if let Ok(numeric) = addr.parse::<SocketAddr>() {\n        return Ok(Target::Numeric(numeric));",
       "    if let Ok(numeric) = addr.parse::<SocketAddr>() {\n        may_connect_to(numeric)?;\n"
       "        return Ok(Target::Numeric(numeric));")], VAR, {N1}, "caught"),
    ("M4.6", "IPv4 alone", [(RES, RULE, "if loopback_only() && addr.is_ipv4() && !addr.ip().is_loopback() {")],
     VAR, {N1, R2}, "caught"),
    ("M4.7", "the unspecified address allowed",
     [(RES, RULE, "if loopback_only() && !(addr.ip().is_loopback() || addr.ip().is_unspecified()) {")], VAR, {R2}, "caught"),
    ("M4.8", "ConnectionRefused for PermissionDenied",
     [(RES, "            io::ErrorKind::PermissionDenied,\n            CONNECT_RULE,",
       "            io::ErrorKind::ConnectionRefused,\n            CONNECT_RULE,")], VAR, {N1, R2, R3, R4}, "caught"),
    ("M4.9", "the variable's name misspelt", [(RES, NAME, NAME.replace("_ONLY\"", "_ONYL\""))], VAR, {R3, R4}, "caught"),
    ("M4.10", "the variable's read made false", [(RES, READ, "    let _ = LOOPBACK_ONLY_VAR;\n    false")], VAR,
     {R3, R4}, "caught"),
    # Task 5, the fuzz targets (part 3's and part 4's).
    ("M5.1", "a panic in the parser's advance on two ..=",
     [(PAR, "        if self.pos < self.tokens.len() {\n            self.pos += 1;\n        }\n        tok\n",
       "        if matches!(tok.value, Token::DotDotEq) && matches!(self.tokens.get(self.pos + 1).map(|t| &t.value), "
       "Some(Token::DotDotEq)) {\n            panic!(\"planted: ..= then ..=\");\n        }\n"
       "        if self.pos < self.tokens.len() {\n            self.pos += 1;\n        }\n        tok\n")],
     [("fuzz", [T1])], {T1}, "caught"),
    ("M5.2", "a lexer loop on two euro signs",
     [(LEX, "        self.skip_trivia()?;\n\n        if self.pos >= self.source.len() {\n            return Ok(None);\n        }\n",
       "        self.skip_trivia()?;\n\n        if self.pos >= self.source.len() {\n            return Ok(None);\n        }\n"
       "        #[allow(clippy::empty_loop)]\n        if self.source[self.pos..].starts_with(\"€€\") {\n"
       "            loop {}\n        }\n")], [("fuzz", [T1])], {T1}, "caught"),
    ("M5.3", "nova-parser's MAX_DEPTH 129", [(PLIB, "pub const MAX_DEPTH: usize = 128;", "pub const MAX_DEPTH: usize = 129;")],
     [("fuzz", [T1])], {T1}, "caught"),
    ("M5.4", "std/json's MAX_DEPTH 1,000", [(JSON, "const MAX_DEPTH: Int = 128\n", "const MAX_DEPTH: Int = 1000\n")],
     [("fuzz", [T2])], {T2}, "caught"),
    ("M5.5", "stringify dropping an object's last key",
     [(JSON, "                            let mut i = ks.len() - 1\n", "                            let mut i = ks.len() - 2\n")],
     [("fuzz", [T2])], {T2}, "caught"),
    ("M5.6", "a JSON loop on a rare character",
     [(JSON, "            let c = self.peek()\n            if c == ' ' || c == '\\t' || c == '\\n' || c == '\\r' {\n",
       "            let c = self.peek()\n            while c == '中' { going = true }\n"
       "            if c == ' ' || c == '\\t' || c == '\\n' || c == '\\r' {\n")], [("fuzz", [T2])], {T2}, "caught"),
    ("M5.7", "an unwrap in std/regex on a count over 1,000",
     [(RX, "        if n > COUNT_LIMIT {\n            self.fail(\"repetition count too large: the limit is 1,000\", first)\n",
       "        if n > COUNT_LIMIT {\n            let none: Option<Int> = None\n            let _ = none.unwrap()\n"
       "            self.fail(\"repetition count too large: the limit is 1,000\", first)\n")], [("fuzz", [T3])], {T3}, "caught"),
    ("M5.8", "a back-reference read as a literal",
     [(RX, "        if is_digit(c) || c == 'k' || c == 'g' {\n            self.fail(\"backreferences are not supported\", at)\n",
       "        if c == '1' { return RxEsc { kind: ESC_CHAR, value: 49, ranges: [] } }\n"
       "        if is_digit(c) || c == 'k' || c == 'g' {\n            self.fail(\"backreferences are not supported\", at)\n")],
     [("fuzz", [T3])], {T3}, "caught"),
    ("M5.9", "the runtime's MAX_HEADER_COUNT 1,000",
     [(RTH, "pub(crate) const MAX_HEADER_COUNT: usize = 100;", "pub(crate) const MAX_HEADER_COUNT: usize = 1000;")],
     [("fuzz", [T4, T5])], {T5}, "caught"),
    ("M5.10", "the same, with std's check out",
     [(RTH, "pub(crate) const MAX_HEADER_COUNT: usize = 100;", "pub(crate) const MAX_HEADER_COUNT: usize = 1000;"),
      (HTTP, "    let n = t[6]\n    if n > limits.max_header_count {\n", "    let n = t[6]\n    if n > 100000 {\n")],
     [("fuzz", [T4])], {T4}, "caught"),
    ("M5.11", "the runtime's RESPONSE_MAX_HEAD_BYTES 128 KiB alone",
     [(RTH, "pub(crate) const RESPONSE_MAX_HEAD_BYTES: usize = 64 * 1024;",
       "pub(crate) const RESPONSE_MAX_HEAD_BYTES: usize = 128 * 1024;")], [("fuzz", [T5])], set(), "survives"),
    ("M5.12", "both head limits raised",
     [(RTH, "pub(crate) const RESPONSE_MAX_HEAD_BYTES: usize = 64 * 1024;",
       "pub(crate) const RESPONSE_MAX_HEAD_BYTES: usize = 128 * 1024;"),
      (HTTP, "const CLIENT_HEAD_BYTES: Int = 65536\n", "const CLIENT_HEAD_BYTES: Int = 131072\n")],
     [("fuzz", [T5])], {T5}, "caught"),
    ("M5.13", "a redirect followed at max_redirects(0)",
     [(HTTP, "        if hop.redirect_limit == 0 || !is_redirect(resp.status) { return Ok(resp) }\n"
             "        if followed == hop.redirect_limit {\n",
       "        if !is_redirect(resp.status) { return Ok(resp) }\n        if followed > hop.redirect_limit {\n")],
     [("fuzz", [T5])], {T5}, "caught"),
    ("M5.14", "url_of's check of a port below 1 out",
     [(HTTP, "        if port < 1 { return Err(bad_url(\"the port is not a number from 1 to 65535\")) }\n", "")],
     [("fuzz", [T6])], {T6}, "caught"),
    ("M5.15", "the host's case kept",
     [(HTTP, "    Ok(ClientUrl { scheme: scheme, host: host.to_lower(), port: port, target: target })",
       "    Ok(ClientUrl { scheme: scheme, host: host, port: port, target: target })")], [("fuzz", [T6])], {T6}, "caught"),
    ("M5.16", "a host with a port sliced a character late",
     [(HTTP, "                host = authority.slice(0, at)\n", "                host = authority.slice(1, at)\n")],
     [("fuzz", [T6])], {T6}, "caught"),
    ("M5.17", "the same, the canary on :80",
     [(HTTP, "                host = authority.slice(0, at)\n", "                host = authority.slice(1, at)\n"),
      (FZ, CANARY, CANARY_80)], [("fuzz", [T6])], {T6}, "caught"),
    ("M5.18", "late for a non-empty host alone, the canary on :80",
     [(HTTP, "                host = authority.slice(0, at)\n",
       "                host = if at > 0 { authority.slice(1, at) } else { authority.slice(0, at) }\n"),
      (FZ, CANARY, CANARY_80)], [("fuzz", [T6])], {T6}, "caught"),
    ("M5.19", "the runtime with the connect rule out",
     [(NET, "    crate::resolve::may_connect_to(addr)?;\n    #[cfg(test)]", "    #[cfg(test)]")], [("fuzz", [T5, T6])],
     {T5, T6}, "caught"),
    ("M5.20", "the runtime allowing 0.0.0.0",
     [(RES, RULE, "if loopback_only() && !(addr.ip().is_loopback() || addr.ip().is_unspecified()) {")],
     [("fuzz", [T5, T6])], {T5, T6}, "caught"),
    ("M5.21", "the runtime's variable misspelt", [(RES, NAME, NAME.replace("_ONLY\"", "_ONYL\""))], [("fuzz", [T5, T6])],
     {T5, T6}, "caught"),
    ("M5.22", "the runtime's read made false", [(RES, READ, "    let _ = LOOPBACK_ONLY_VAR;\n    false")],
     [("fuzz", [T5, T6])], {T5, T6}, "caught"),
    ("M5.23", "fuzz.rs not setting the variable", [(FZ, '        .env("NOVA_TEST_LOOPBACK_ONLY", "1")\n', "")],
     [("fuzz", [T2, T3, T4, T5, T6])], {T2, T3, T4, T5, T6}, "caught"),
    ("M5.24", "the URL model taking user information",
     [(FZ, "    if authority.contains('@') {\n        return None;\n    }\n",
       "    let authority = authority.rsplit_once('@').map_or(authority, |(_, host)| host);\n")],
     [("fuzz", [T6])], {T6}, "caught"),
    ("M5.25", "the JSON oracle comparing with an empty text",
     [(FZ, 'if u == t { println("${i} ok") }', 'if u == "" { println("${i} ok") }')], [("fuzz", [T2, TJ])], {T2}, "caught"),
    ("M5.26", "the regex subset rule reversed",
     [(FZ, "            if let Some(at) = verdict.strip_prefix(\"err \") {\n",
       "            if let Some(at) = verdict.strip_prefix(\"err \") {\n"
       "                if let Ok(_) = regex::RegexBuilder::new(&case.pattern).nest_limit(1_000).build() {\n"
       "                    failures.push(fail(String::from(\"Nova refuses a pattern the regex crate accepts\")));\n"
       "                }\n")], [("fuzz", [T3])], {T3}, "caught"),
    ("M5.27", "the request head's oracle at more than 99 headers",
     [(FZ, "            if wide == \"some\" && headers.len() > 100 {\n", "            if wide == \"some\" && headers.len() > 99 {\n")],
     [("fuzz", [T4])], {T4}, "caught"),
    ("M5.28", "the comparator comparing t with itself",
     [(FZ, "    if json_whole(t)? != json_whole(u)? {\n", "    if json_whole(t)? != json_whole(t)? {\n")],
     [("fuzz", [T2, TJ])], {TJ}, "caught"),
    ("M5.29", "the JSON call site taking any difference",
     [(FZ, '            let ok = verdict == "ok" || matches!(trip, Some(Ok(())));\n',
       '            let ok = verdict == "ok" || trip.is_some();\n')], [("fuzz", [T2, TJ])], set(), "survives"),
    ("M5.30", "M5.25's oracle with the same-text rule out",
     [(FZ, 'if u == t { println("${i} ok") }', 'if u == "" { println("${i} ok") }'),
      (FZ, '    if t == u {\n        return Err(String::from("the program found the same text different"));\n    }\n', "")],
     [("fuzz", [T2, TJ])], {TJ}, "caught"),
    # M5.31 runs the comparator's unit test alone: with the sort removed, T2 fails only when its process's
    # hash seed makes a round trip give an object's members in another order (std/json/lib.nova:11-13),
    # which prototype part 4's run met six times and the replay's never, so T2 would fail by chance.
    ("M5.31", "members compared unsorted", [(FZ, "    members.sort_by(|x, y| x.0.cmp(&y.0));\n", "")],
     [("fuzz", [TJ])], {TJ}, "caught"),
    ("M5.32", "duplicate keys allowed",
     [(FZ, '        return Err(format!("the key {} twice", pair[0].0));\n', "        let _ = pair;\n")],
     [("fuzz", [T2, TJ])], {TJ}, "caught"),
    # Task 6, CI (part 4's W1 to W23 and S1, part 5's S2, S3, A1 to A6 and G1).
    ("M6.1", "a @v4 back", [(W + "benchmarks.yml", CO, "actions/checkout@v4")], WFR, {WF}, "caught"),
    ("M6.2", "a commit of 39 characters", [(W + "publish-crates.yml", CO, CO.replace("677262 ", "67726 "))], WFR, {WF}, "caught"),
    ("M6.3", "a commit in upper case", [(W + "publish-crates.yml", CO, CO.replace("@11d5", "@11D5"))], WFR, {WF}, "caught"),
    ("M6.4", "a commit not hex", [(W + "publish-crates.yml", CO, CO.replace("@11d5", "@11g5"))], WFR, {WF}, "caught"),
    ("M6.5", "no tag comment", [(W + "publish-crates.yml", CO, CO.replace(" # v4", ""))], WFR, {WF}, "caught"),
    ("M6.6", "a comment not a tag", [(W + "publish-crates.yml", CO, CO.replace("# v4", "# latest"))], WFR, {WF}, "caught"),
    ("M6.7", "a branch's comment without its day", [(W + "benchmarks.yml", "# stable, read 2026-12-13", "# stable")],
     WFR, {WF}, "caught"),
    ("M6.8", "no top permissions", [(W + "benchmarks.yml", "permissions:\n  contents: read\n\njobs:", "jobs:")],
     WFR, {WF}, "caught"),
    ("M6.9", "contents: write at ci.yml's top",
     [(W + "ci.yml", "permissions:\n  contents: read\n\nenv:", "permissions:\n  contents: write\n\nenv:")], WFR, {WF}, "caught"),
    ("M6.10", "read-all at ci.yml's top",
     [(W + "ci.yml", "permissions:\n  contents: read\n\nenv:", "permissions: read-all\n\nenv:")], WFR, {WF}, "caught"),
    ("M6.11", "packages: read added at the top",
     [(W + "release-gate.yml", "permissions:\n  contents: read\n", "permissions:\n  contents: read\n  packages: read\n")],
     WFR, {WF}, "caught"),
    ("M6.12", "the Dependencies job given contents: write",
     [(W + "ci.yml", "    name: Dependencies (licences, bans, sources)\n",
       "    name: Dependencies (licences, bans, sources)\n    permissions:\n      contents: write\n")], WFR, {WF}, "caught"),
    ("M6.13", "id-token: write on publish",
     [(REL, "    permissions:\n      contents: write\n", "    permissions:\n      contents: write\n      id-token: write\n")],
     WFR, {WF}, "caught"),
    ("M6.14", "attest without attestations: write",
     [(REL, "      id-token: write\n      attestations: write\n", "      id-token: write\n")], WFR, {WF}, "caught"),
    ("M6.15", "the advisories caller without its permissions",
     [(REL, "    permissions:\n      contents: read\n    uses: ./.github/workflows/advisories.yml\n",
       "    uses: ./.github/workflows/advisories.yml\n")], WFR, {WF}, "caught"),
    ("M6.16", "rust-cache back in the MSRV job",
     [(W + "ci.yml", '          toolchain: "1.78"\n          targets: wasm32-unknown-unknown\n',
       '          toolchain: "1.78"\n          targets: wasm32-unknown-unknown\n'
       "      - uses: Swatinem/rust-cache@d1527c8f67ef9af357290475d4af4b0fab8f12e0 # v2\n")], WFR, {WF}, "caught"),
    ("M6.17", "attest's if removed",
     [(REL, "    needs: prepare\n    if: " + TAG + "\n    runs-on: ubuntu-latest\n    permissions:\n      contents: read\n      id-token",
       "    needs: prepare\n    runs-on: ubuntu-latest\n    permissions:\n      contents: read\n      id-token")],
     WFR, {WF}, "caught"),
    ("M6.18", "attest on every push",
     [(REL, "    needs: prepare\n    if: " + TAG + "\n    runs-on: ubuntu-latest\n    permissions:\n      contents: read\n      id-token",
       "    needs: prepare\n    if: github.event_name == 'push'\n    runs-on: ubuntu-latest\n    permissions:\n"
       "      contents: read\n      id-token")], WFR, {WF}, "caught"),
    ("M6.19", "the advisories job removed",
     [(REL, "  advisories:\n    name: Advisories\n    if: " + TAG + "\n    permissions:\n      contents: read\n"
            "    uses: ./.github/workflows/advisories.yml\n", ""),
      (REL, "needs: [prepare, advisories, attest]", "needs: [prepare, attest]")], WFR, {WF}, "caught"),
    ("M6.20", "the advisories job calling another workflow",
     [(REL, "uses: ./.github/workflows/advisories.yml", "uses: ./.github/workflows/benchmarks.yml")], WFR, {WF}, "caught"),
    ("M6.21", "attest out of publish's needs",
     [(REL, "needs: [prepare, advisories, attest]", "needs: [prepare, advisories]")], WFR, {WF}, "caught"),
    ("M6.22", "advisories out of publish's needs",
     [(REL, "needs: [prepare, advisories, attest]", "needs: [prepare, attest]")], WFR, {WF}, "caught"),
    ("M6.23", "publish's if removed",
     [(REL, "    needs: [prepare, advisories, attest]\n    if: " + TAG + "\n", "    needs: [prepare, advisories, attest]\n")],
     WFR, {WF}, "caught"),
    ("M6.24", "the schedule changed", [(W + "advisories.yml", '    - cron: "41 5 * * *"', '    - cron: "41 5 * * 1"')],
     WFR, {WF}, "caught"),
    ("M6.25", "the paths without deny.toml",
     [(W + "advisories.yml", "paths: [Cargo.lock, deny.toml, .github/workflows/advisories.yml]",
       "paths: [Cargo.lock, .github/workflows/advisories.yml]")], WFR, {WF}, "caught"),
    ("M6.26", "workflow_call out",
     [(W + "advisories.yml", "  workflow_dispatch:\n  workflow_call:\n", "  workflow_dispatch:\n")], WFR, {WF}, "caught"),
    ("M6.27", "a push trigger added",
     [(W + "advisories.yml", "  workflow_dispatch:\n  workflow_call:\n",
       "  push:\n    branches: [main]\n  workflow_dispatch:\n  workflow_call:\n")], WFR, {WF}, "caught"),
    ("M6.28", "the inventory's --check out",
     [(W + "ci.yml", "      - name: The dependency inventory and THIRD-PARTY-NOTICES are up to date\n"
                     "        run: bash .github/scripts/inventory.sh --check\n", "")], WFR, {WF}, "caught"),
    ("M6.29", "cargo fetch out", [(W + "ci.yml", "      - name: cargo fetch\n        run: cargo fetch --locked\n", "")],
     WFR, {WF}, "caught"),
    ("M6.30", "advisories in ci.yml's check",
     [(W + "ci.yml", "run: cargo deny --locked check licenses bans sources\n",
       "run: cargo deny --locked check licenses bans sources advisories\n")], WFR, {WF}, "caught"),
    ("M6.31", "an advisories step in ci.yml",
     [(W + "ci.yml", "      - name: cargo fetch\n", "      - run: cargo deny --locked check advisories\n      - name: cargo fetch\n")],
     WFR, {WF}, "caught"),
    ("M6.32", "the cache key without the version",
     [(W + "advisories.yml", "key: cargo-deny-" + expr("env.CARGO_DENY_VERSION") + "-" + expr("runner.os") + "-"
       + expr("runner.arch"), "key: cargo-deny-" + expr("runner.os") + "-" + expr("runner.arch"))], WFR, {WF}, "caught"),
    ("M6.33", "the Dependencies job on Windows",
     [(W + "ci.yml", "    name: Dependencies (licences, bans, sources)\n    runs-on: ubuntu-latest\n",
       "    name: Dependencies (licences, bans, sources)\n    runs-on: windows-latest\n")], WFR, {WF}, "caught"),
    ("M6.34", "the install without --locked",
     [(W + "ci.yml", 'run: cargo install --locked --root ~/.cargo-deny cargo-deny@"$CARGO_DENY_VERSION"',
       'run: cargo install --root ~/.cargo-deny cargo-deny@"$CARGO_DENY_VERSION"')], WFR, {WF}, "caught"),
    ("M6.35", "two CARGO_DENY_VERSIONs",
     [(W + "advisories.yml", 'CARGO_DENY_VERSION: "0.22.3"', 'CARGO_DENY_VERSION: "0.22.2"')], WFR, {WF}, "caught"),
    ("M6.36", "CARGO_DENY_VERSION latest",
     [(W + "ci.yml", 'CARGO_DENY_VERSION: "0.22.3"', 'CARGO_DENY_VERSION: "latest"'),
      (W + "advisories.yml", 'CARGO_DENY_VERSION: "0.22.3"', 'CARGO_DENY_VERSION: "latest"')], WFR, {WF}, "caught"),
    ("M6.37", "THIRD-PARTY-NOTICES out of the pack step",
     [(REL, 'cp README.md LICENSE-MIT LICENSE-APACHE LICENSE-CDLA-PERMISSIVE-2.0 THIRD-PARTY-NOTICES "dist/$name/"',
       'cp README.md LICENSE-MIT LICENSE-APACHE LICENSE-CDLA-PERMISSIVE-2.0 "dist/$name/"')], WFR, {PACK}, "caught"),
    ("M6.38", "a toolchain input removed",
     [(W + "release-gate.yml", "        with:\n          toolchain: stable\n", "")], WFR, {WF}, "caught"),
    ("M6.39", "the wrong toolchain", [(W + "ci.yml", '          toolchain: "1.78"\n', "          toolchain: stable\n")],
     WFR, {WF}, "caught"),
    ("M6.40", "one checkout on another commit", [(W + "publish-crates.yml", CO, OTHER)], WFR, {WF}, "caught"),
    ("M6.41", "a local call to a missing file",
     [(REL, "uses: ./.github/workflows/advisories.yml", "uses: ./.github/workflows/advisory.yml")], WFR, {WF}, "caught"),
    ("M6.42", "attest's subject-path changed",
     [(REL, "subject-path: release/dist/*", "subject-path: release/notes.md")], [("sec", [WF])], {WF}, "caught"),
    ("M6.43", "attest's download removed", [(REL, A_HEAD, "      attestations: write\n    steps:\n")], [("sec", [WF])],
     {WF}, "caught"),
    ("M6.44", "attest's download path changed",
     [(REL, A_HEAD, A_HEAD.replace("path: release\n", "path: release/dist\n"))], [("sec", [WF])], {WF}, "caught"),
    ("M6.45", "attest's download name changed",
     [(REL, A_HEAD, A_HEAD.replace("name: release\n", "name: archive-std-docs\n"))], [("sec", [WF])], {WF}, "caught"),
    ("M6.46", "publish releasing another glob alone",
     [(REL, GH_END, GH_END.replace("release/dist/*", "release/dist/nova-*"))], [("sec", [WF])], {WF}, "caught"),
    ("M6.47", "attest's subject narrower",
     [(REL, "subject-path: release/dist/*", "subject-path: release/dist/*.tar.gz")], [("sec", [WF])], {WF}, "caught"),
    ("M6.48", "publish downloading elsewhere",
     [(REL, P_HEAD, P_HEAD.replace("path: release\n", "path: out\n"))], [("sec", [WF])], {WF}, "caught"),
    ("M6.49", "a second subject-path",
     [(REL, "          subject-path: release/dist/*\n",
       "          subject-path: release/dist/*\n          subject-path: release/notes.md\n")], [("sec", [WF])], {WF}, "caught"),
    ("M6.50", "every checkout moved to one other well-formed commit",
     [(W + f, CO, OTHER, "all") for f in ["advisories.yml", "benchmarks.yml", "ci.yml", "publish-crates.yml",
                                          "release-gate.yml", "release.yml"]], WFR, set(), "survives"),
    ("M6.51", "both globs changed together",
     [(REL, "subject-path: release/dist/*", "subject-path: release/dist/nova-*"),
      (REL, GH_END, GH_END.replace("release/dist/*", "release/dist/nova-*"))], [("sec", [WF])], set(), "green"),
    # Task 7, the pages (part 5's C1 to C13 and U1 to U5).
    ("M7.1", "a cited test renamed",
     [("crates/nova-index/tests/pack.rs", "fn a_symbolic_link_is_refused()", "fn a_symlink_is_refused()")], CITES, {CITE},
     "caught"),
    ("M7.2", "the same, the old name left in a comment",
     [("crates/nova-index/tests/pack.rs", "fn a_symbolic_link_is_refused()",
       "// was: fn a_symbolic_link_is_refused()\nfn a_symlink_is_refused()")], CITES, {CITE}, "caught"),
    ("M7.3", "a cited golden moved", [("tests/runtime/http_limits.nova", "move", "tests/runtime/http_limits_moved.nova")],
     CITES, {CITE}, "caught"),
    ("M7.4", "a page citing a missing file",
     [(TM, "`tests/runtime/http_limits.nova`", "`tests/runtime/http_limit.nova`")], CITES, {CITE}, "caught"),
    ("M7.5", "a line past the end",
     [(TM, "`crates/nova-index/src/http.rs:8`", "`crates/nova-index/src/http.rs:9999`")], CITES, {CITE}, "caught"),
    ("M7.6", "a range reversed", [(TM, "`std/http/lib.nova:343-363`", "`std/http/lib.nova:363-343`")], CITES, {CITE},
     "caught"),
    ("M7.7", "a range's end past the end", [(TM, "`docs/stability.md:49-50`", "`docs/stability.md:49-5000`")], CITES,
     {CITE}, "caught"),
    ("M7.8", "line 0", [(DM, "`Cargo.toml:124`", "`Cargo.toml:0`")], CITES, {CITE}, "caught"),
    ("M7.9", "a fn named by its prefix",
     [(TM, "`crates/nova-cli/tests/fuzz.rs::the_client_reads_its_fuzz_urls`",
       "`crates/nova-cli/tests/fuzz.rs::the_client_reads_its_fuzz_url`")], CITES, {CITE}, "caught"),
    ("M7.10", "threat-model.md removed", [(TM, "remove")], CITES, {CITE}, "caught"),
    ("M7.11", "a bare build.rs",
     [(UM, "the runtime's build script, `crates/nova-runtime/build.rs`", "the runtime's `build.rs`")], CITES, {CITE},
     "caught"),
    ("M7.12", "a missing directory", [(SM, "`docs/security/threat-model.md`", "`docs/securty/threat-model.md`")], CITES,
     {CITE}, "caught"),
    ("M7.13", "a citation inside a fenced block",
     [(SM, FENCE + "sh\ngh attestation verify <file>", FENCE + "sh\n`crates/none.rs:5`\ngh attestation verify <file>")], CITES,
     set(), "green"),
    ("M7.14", "SECURITY.md citing a missing file",
     [(SM, "(`crates/nova-cli/tests/fuzz.rs`)", "(`crates/nova-cli/tests/fuzzing.rs`)")], CITES, {CITE}, "caught"),
    ("M7.15", "a citation that reads nothing",
     [(SR, "fn citation(span: &str, root_entries: &BTreeSet<String>) -> Option<Cite> {\n",
       "fn citation(span: &str, root_entries: &BTreeSet<String>) -> Option<Cite> {\n"
       "    if !span.is_empty() {\n        return None;\n    }\n")], CITES, {SPAN}, "caught"),
    ("M7.16", "definitions read without blanking",
     [(SR, '    let text: Vec<char> = if path.ends_with(".rs") {\n        blank(src)\n    } else {',
       '    let text: Vec<char> = if path.ends_with(".nothing") {\n        blank(src)\n    } else {')], CITES, {SPAN},
     "caught"),
    ("M7.17", "fences read",
     [(SR, '            } else if fenced {\n                ""\n            } else {',
       "            } else if fenced {\n                line\n            } else {")], CITES, {SPAN}, "caught"),
    ("M7.18", "the line check removed",
     [(SR, "                if *first == 0 || first > last || *last > count {",
       "                if *first == 0 || first > last {")], CITES, {SPAN}, "caught"),
    ("M7.19", "a fn's boundary dropped",
     [(SR, "        text.get(j..j + name.len()) == Some(&name[..])\n"
           "            && !text.get(j + name.len()).is_some_and(|&c| is_ident(c))",
       "        text.get(j..j + name.len()) == Some(&name[..])")], CITES, {SPAN}, "caught"),
]

P = os.environ.get("P", "")
EXEC = os.environ.get("EXEC", f"{P}/exec66")
MUT = f"{EXEC}/mut"
TEST = "cargo test --locked --workspace --no-fail-fast"
TBUILD = "cargo test --locked --workspace"
RUN = {
    "sec": (f"{TEST} --test security -- --exact ", f"{TBUILD} --test security --no-run"),
    "pack": (f"{TEST} --test install_scripts -- --exact ", f"{TBUILD} --test install_scripts --no-run"),
    "lib": (f"{TEST} --lib -- ", f"{TBUILD} --lib --no-run"),
    "fuzz": (f"{TEST} --test fuzz -- --exact ", f"{TBUILD} --test fuzz --no-run"),
}
CHILD = []
EDITED, MADE, MOVED = [], [], []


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
    if real in ("/", "/tmp") or top in ("/", "/tmp") or real == top or not real.startswith(top + os.sep):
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


def is_code(edits):
    return any(e[0].endswith((".rs", ".nova")) or os.path.basename(e[0]) == "Cargo.toml" for e in edits)


def build(mid, runs, log, when):
    dfchk(f"mutant {mid}, before the build {when}", log)
    bad = sh("cargo build --locked --workspace", log, 500) != 0
    for kind in sorted({k for k, _ in runs if k in RUN}):
        bad |= sh(RUN[kind][1], log, 500) != 0
    return not bad


def plan(mid, edits):
    """What each edit does, checked before anything is written: (writes, creates, removes, moves)."""
    texts, creates, removes, moves = {}, {}, [], []
    for e in edits:
        path, op = e[0], e[1]
        if op == "create":
            if os.path.exists(path):
                sys.exit(f"{mid}: {path} is there already: stop")
            creates[path] = e[2]
        elif op == "remove":
            if not os.path.isfile(path):
                sys.exit(f"{mid}: {path} is not there: stop")
            removes.append(path)
        elif op == "move":
            if not os.path.isfile(path) or os.path.exists(e[2]):
                sys.exit(f"{mid}: {path} cannot move to {e[2]}: stop")
            moves.append((path, e[2]))
        else:
            text = texts.get(path) or open(path, encoding="utf-8").read()
            if op == "append":
                texts[path] = text + e[2]
            elif op == "after":
                anchor, old, new = e[2], e[3], e[4]
                if text.count(anchor) != 1 or old not in text[text.index(anchor):]:
                    sys.exit(f"{mid}: its anchor or old text is not there as asked in {path}: stop")
                at = text.index(old, text.index(anchor))
                texts[path] = text[:at] + new + text[at + len(old):]
            else:
                old, new = e[1], e[2]
                every = len(e) > 3 and e[3] == "all"
                n = text.count(old)
                if (n < 1) if every else (n != 1):
                    sys.exit(f"{mid}: its old text occurs {n} times in {path}: stop")
                texts[path] = text.replace(old, new)
    return texts, creates, removes, moves


def apply(texts, creates, removes, moves):
    EDITED[:] = sorted(set(texts) | set(removes) | {a for a, _ in moves})
    for path, text in texts.items():
        open(path, "w", encoding="utf-8").write(text)
    for path, text in creates.items():
        MADE.append(path)
        open(path, "w", encoding="utf-8").write(text)
    for path in removes:
        os.remove(path)
    for a, b in moves:
        os.rename(a, b)
        MOVED.append((a, b))


def restore():
    for a, b in reversed(MOVED):
        if os.path.exists(b) and not os.path.exists(a):
            os.rename(b, a)
    MOVED[:] = []
    for path in MADE:
        if os.path.exists(path):
            os.remove(path)
    MADE[:] = []
    if EDITED:
        subprocess.run(["git", "checkout", "--", *EDITED], check=True)
        EDITED[:] = []


def advisories(log):
    """cargo-deny's advisories offline against the database's copy, through a
    copy of deny.toml with its db-path, outside the tree (the env file's denyadv)."""
    text = open("deny.toml", encoding="utf-8").read()
    if text.count("[advisories]\n") != 1:
        return sh("false", log)
    copy = f"{EXEC}/deny-adv-mutant.toml"
    open(copy, "w", encoding="utf-8").write(text.replace("[advisories]\n", f'[advisories]\ndb-path = "{EXEC}/adb-root"\n'))
    return sh(f'"{EXEC}/cargo-deny" --frozen --config "{copy}" check advisories', log)


def run_one(kind, names, log):
    """The names that failed in one run."""
    start = os.path.getsize(log)
    if kind in RUN:
        rc = sh(RUN[kind][0] + " ".join(names), log)
        out = open(log, encoding="utf-8", errors="replace").read()[start:]
        failed = set(re.findall(r"^test (\S+) \.\.\. FAILED$", out, re.M))
        if rc == "timeout":
            failed.add("(a run's time limit)")
        return failed
    if kind == "check":
        rc = sh("bash .github/scripts/inventory.sh --check", log)
        return {CHECK} if rc != 0 else set()
    if kind == "lic":
        rc = sh(f'"{EXEC}/cargo-deny" --frozen check licenses', log)
        return {LIC} if rc != 0 else set()
    if kind == "adv":
        return {ADV} if advisories(log) != 0 else set()
    sys.exit(f"no run kind {kind}")


def main():
    table = {m[0]: m for m in MUTANTS}
    args = sys.argv[1:]
    if len(table) != len(MUTANTS):
        sys.exit("an ID twice")
    if args == ["--list"]:
        code = sum(is_code(m[2]) for m in MUTANTS)
        print(f"{len(MUTANTS)} mutants, {code} of them code mutants")
        return
    if args == ["--check"]:
        for mid, _, edits, _, expect, kind in MUTANTS:
            plan(mid, edits)
            if (kind == "caught") != bool(expect):
                sys.exit(f"{mid}: its kind and its expected set disagree")
        print(f"mutants: each edit's old text of the {len(MUTANTS)} mutants is there as asked")
        return
    if not P:
        sys.exit("P is not set: source the env file first")
    if not args or any(i not in table for i in args):
        sys.exit("usage: mutants69.py --list | --check | ID...")
    signal.signal(signal.SIGTERM, on_term)
    os.makedirs(MUT, exist_ok=True)
    res = open(f"{MUT}/results.txt", "a")
    for mid in args:
        if not clean():
            sys.exit("the tree is not clean: stop")
        _, what, edits, runs, expect, kind = table[mid]
        code = is_code(edits)
        log = f"{MUT}/{mid}.log"
        open(log, "w").close()
        t = time.time()
        steps = plan(mid, edits)
        failed = set()
        try:
            apply(*steps)
            if code and not build(mid, runs, log, "after applying"):
                failed = {BUILD}
            else:
                for k, names in runs:
                    dfchk(f"mutant {mid}, before its {k} run", log)
                    failed |= run_one(k, names, log)
        finally:
            restore()
        rebuilt = build(mid, runs, log, "after restoring") if code else None
        if failed == set(expect):
            verdict = {"caught": "caught, as expected", "survives": "survives, as expected",
                       "green": "green by design, as expected"}[kind]
        else:
            verdict = "CAUGHT OTHERWISE" if failed else "SURVIVES"
            verdict += f" (missing {sorted(set(expect) - failed)}, extra {sorted(failed - set(expect))})"
        tree = "clean" if clean() else "NOT CLEAN"
        state = "not needed" if rebuilt is None else "ok" if rebuilt else "FAILED"
        line = f"{mid} {what}: {verdict}; failed: {sorted(failed)}; {time.time() - t:.0f}s; rebuilt: {state}; tree {tree}"
        print(line, flush=True)
        res.write(line + "\n")
        res.flush()
        if tree != "clean" or rebuilt is False:
            sys.exit("stop")


main()
NOVA_66_EOF
```

  Then, each a command of its own: `python3 -I -m py_compile
  "$P/exec66/mutants69.py"; echo "exit $?"`, `python3 -I
  "$P/exec66/mutants69.py" --list` and `python3 -I "$P/exec66/mutants69.py"
  --check`. Expected: `exit 0`; `154 mutants, 67 of them code mutants`;
  `mutants: each edit's old text of the 154 mutants is there as asked` (as
  at the replay's last commit, `1dc0d735`, on 2026-12-17, with decision
  66's changes and the two mutants this plan added; this plan's draft first
  checked its 152 on copies of the split's `12af225d` files, and replay B
  at that commit). A mutant whose old text a review's fix moved is brought
  up to date in Step 8, each change in the ledger.
- [ ] **Step 2: The suite, as CI's jobs run it.** With
  `export RUST_BACKTRACE=1` after the env file in each tool call of this
  step, as in Steps 3 and 4 (Global Constraints): the build (the disk
  check, `cargo build --locked --workspace`, `cargo test --locked
  --workspace --no-run`, each a command of its own), then `S` in three runs
  (prefix `s9`), with this step's labels, and these, each a command of its
  own:

  ```sh
  grep -c 'Running tests/security.rs' "$P/exec66/s9-c.txt"; grep -c 'Running tests/fuzz.rs' "$P/exec66/s9-c.txt"
  awk '/Running tests\/fuzz.rs/ {f = 1} f && /^test result/ {print; exit}' "$P/exec66/s9-c.txt"
  grep -c 'stack backtrace' "$P/exec66/s9-a.txt"
  ```

  Expected: each `Finished`, no warning; `1376 1 8` (24), `2 0 0` (22) and
  `1629 0 1` (73): `3007 1 9 119`, as at Task 7 and the split's `12af225d`;
  `grep -c 'Running tests/selfhost.rs'` `0`; `1` and `1`; `fuzz.rs`' `test
  result: ok. 7 passed; ...; finished in ...` (11.19 s at the split's last
  commit); at least `1`, the IPv6 test's output now holding a backtrace;
  the IPv6 test the one failure. Any other output: stop, record it in the
  ledger, and ask the main session before going on; a test failing outside
  the task's blocks is decision 86's. The replay printed each line as here
  (replay B, 2026-12-16, at `1dc0d735`): the builds 0.8 and 1.2 s, no
  warning; `S` in 135.9, 1.4 and 263.1 s wall (finished-in sums 135.66,
  0.22 and 262.61 s), `fuzz.rs` `finished in 10.66s`, `stack backtrace`
  `1`. It read 18,657 MiB before the build and each of `S`'s runs, 18,627
  after the first, 18,657 after the second and 16,399 right after the
  third. Then `cleantmp`.
- [ ] **Step 3: `selfhost.rs`, fmt, Clippy, the inventory and
  `cargo-deny`.** With `export RUST_BACKTRACE=1` after the env file in each
  tool call of this step: `SH > "$P/exec66/sh-9.txt" 2>&1` with its build,
  as the Conventions' block writes it, with this step's labels; then Task
  1, Step 4's checks from `cargo fmt` on, Task 2, Step 4's wasm32 Clippy
  (into `clippy-wasm32-9.txt`), and Task 3, Step 5's
  `inventory.sh --check`, `deny check licenses bans sources` and
  `denyadv deny.toml`, with this step's labels. Expected: `SH`
  `73 passed; 0 failed; 3 ignored`, `finished in` about 165 to 260 s
  (215.45 s at the split's last commit; 191.53 to 261.60 s over the
  prototype's and the split's sessions, 166.09 to 205.02 s over replay A's
  and 185.37 s in replay B's: a time is a record); `cargo fmt` and
  `nova fmt` print nothing; both Clippy commands and the wasm32 Clippy
  `Finished`, no warning; the lock `b21f30d1...`; `0` (no `.snap.new`);
  `inventory: docs/security/dependencies.md and THIRD-PARTY-NOTICES match
  the lock`; the four `warning[duplicate]` lines and `bans ok, licenses ok,
  sources ok`; `advisories ok`, against the database's copy of 2026-12-11
  (decision 76: a finding of the pull request's own day is its Advisories
  run's, Step 10). Any other output: stop, record it in the ledger, and ask
  the main session before going on; a test failing outside the task's
  blocks is decision 86's. The replay printed each line as here (replay B):
  `SH` in 185.37 s (185.6 s wall; its build 0.17 s); `cargo fmt` 1.3 s; the
  Clippy commands 0.3 and 0.2 s and the wasm32 Clippy 0.14 s, nothing to
  compile again; `inventory.sh --check` 5.87 s; `deny check licenses bans
  sources` and `denyadv deny.toml` 0.56 s each. It read 18,656 MiB before
  `SH`, and 18,567 right after it and before the Clippy commands.
- [ ] **Step 4: Rust 1.78, the manifests, `clang-18`, the release walk, the
  playground and the records.** With `export RUST_BACKTRACE=1` after the
  env file in each tool call of this step, as CI's jobs run the `clang-18`
  command and the release walk (Global Constraints), each a command of its
  own:

  ```sh
  dfchk "Task 9 Step 4, before the Rust 1.78 check"
  RUSTUP_TOOLCHAIN=1.78 RUSTFLAGS="-D warnings" CARGO_TARGET_DIR="$P/exec66/msrv-target" cargo check --locked --workspace --offline > "$P/exec66/msrv.txt" 2>&1; echo "exit $?"; grep -c '^warning' "$P/exec66/msrv.txt"; tail -n 1 "$P/exec66/msrv.txt"
  rm -rf "${P:?}/exec66/msrv-target"
  dfchk "Task 9 Step 4, after msrv-target removed"
  git diff --numstat b99e0134 HEAD -- Cargo.lock '*Cargo.toml'
  git diff b99e0134 HEAD -- Cargo.lock | grep -c '^[-+][^-+]'
  git diff --numstat b99e0134 HEAD -- .github
  git diff --name-only b99e0134 HEAD -- '*.nova' '*.snap' crates/nova-cli/build.rs crates/nova-runtime/build.rs tools
  sha256sum Cargo.lock
  cleantmp; dfchk "Task 9 Step 4, before the clang-18 command"
  NOVA_REQUIRE_CLANG=1 NOVA_CLANG=clang-18 cargo test --locked --workspace --all-features --no-fail-fast --test selfhost -- --ignored --exact --nocapture s1_builds_the_golden_suite n_build_answers_as_s0_does_with_clang the_bootstrap_holds_s1_s2_s3 > "$P/exec66/clang-9.txt" 2>&1; echo "exit $?"
  grep -E '^test result|^s1 golden|^bootstrap: S1' "$P/exec66/clang-9.txt"
  dfchk "Task 9 Step 4, right after the clang-18 command"
  cleantmp; dfchk "Task 9 Step 4, before the release walk"
  NOVA_REQUIRE_CLANG=1 NOVA_CLANG=clang-18 S --test run_tests -- release_golden_suite --nocapture > "$P/exec66/release-9.txt" 2>&1; echo "exit $?"; grep 'release golden' "$P/exec66/release-9.txt"
  dfchk "Task 9 Step 4, before the playground"
  PGW
  stat -c %s target/wasm32-unknown-unknown/playground/nova_playground.wasm
  dfchk "Task 9 Step 4, before the cargo build"
  cargo build --locked --workspace
  ```

  then the records' and the pages' checks, each a command of its own:

  ```sh
  D7=$(sed -n 's/^It describes the repository as of \([0-9-]*\), Phase 6\.6 (ADR 0069), from$/\1/p' docs/security/dependencies.md); echo "$D7"; bash "$P/exec66/redate.sh" --check pages "$D7" | tail -n 1
  D8=$(sed -n 's/^Accepted (\([0-9-]*\))\. Branch .*/\1/p' docs/adr/0069-hardening.md); echo "$D8"; bash "$P/exec66/redate.sh" --check records "$D8" | tail -n 1
  bash "$P/exec66/redate.sh" --check pages 2026-01-01 | tail -n 1; bash "$P/exec66/redate.sh" --check records 2026-01-01 | tail -n 1
  python3 -I "$P/exec66/cites69.py" | tail -n 1; python3 -I "$P/exec66/thai69.py" | tail -n 1
  BASE69=$(git log -1 --format=%H -F --grep='docs: the threat model, SECURITY.md') python3 -I "$P/exec66/recchk69.py" | tail -n 1
  ```

  Expected: every reading at least 6,451 MiB; Rust 1.78's check `exit 0`,
  `0` and `Finished` (decision 75: 33.89 s by cargo, offline, in prototype
  part 1, after rustup's download of `1.78.0` that this step's `1.78` and
  `RUSTUP_AUTO_INSTALL=0` rule out, ruling (ab); 38.89 s in the replay; its
  own target directory, removed after; the toolchain `1.78`, never
  `1.78.0`, `RUSTUP_AUTO_INSTALL=0` keeping any slip from downloading); if
  it cannot read the index offline (`no matching package named ...`), that
  line stops there, the ledger says so, the pull request's body says CI's
  MSRV job settles it (Step 9), and no step goes online; then the
  manifests, exactly the Tech Stack's:

  ```
  16	16	Cargo.lock
  3	2	Cargo.toml
  2	2	crates/nova-cli/Cargo.toml
  10	1	crates/nova-lexer/Cargo.toml
  6	5	crates/nova-runtime/Cargo.toml
  ```

  `32`; the workflows and the script:

  ```
  459	0	.github/scripts/inventory.sh
  51	0	.github/workflows/advisories.yml
  10	3	.github/workflows/benchmarks.yml
  107	35	.github/workflows/ci.yml
  1	1	.github/workflows/publish-crates.yml
  5	3	.github/workflows/release-gate.yml
  70	19	.github/workflows/release.yml
  ```

  (each line as at the split's last commit unless Step 8's fixes changed
  one, which the ledger then names); nothing from the `--name-only` line
  (no `.nova` file, snapshot, build script or tool changes: Global
  Constraints); the lock's `b21f30d1...`; `exit 0`,
  `test result: ok. 3 passed`, `s1 golden: 164 passed, 11 excluded, ...`,
  `bootstrap: S1 == S2 == S3, 12856536 bytes each; N's .ll the same from
  S0, S1 and S2, 13046383 bytes` (the debug runtime, as at Task 4: no
  runtime, std or N line changed since; CI's job links the release one, a
  size recorded, not expected) and `bootstrap: S1 by S0 ... s`; `exit 0`
  and `release golden: 164 passed, 11 excluded, ...`; `PGW` `Finished` and
  `2370100` (decision 83); and `Finished`, so that `target/debug/nova` is
  `cargo build`'s again after the `--all-features` build. Then Task 7's day
  and `redate: ok`; Task 8's day and `redate: ok`; `redate: FAILED` twice;
  `cites: ok 7, paths 26` and `thai: ok 31`; `recchk: ok` (the fifteen
  records against Task 7's commit; after Step 8's fixes, files they change
  outside the records are named as Step 8 says). Any other output: stop,
  record it in the ledger, and ask the main session before going on; a test
  failing outside the task's blocks is decision 86's. The replay printed
  each line as here (replay B): Rust 1.78's check `Finished` in 38.89 s
  (40.3 s wall), 157 crates (112 checked, 45 compiled: build scripts and
  proc macros), nothing downloaded, its target 297 MiB; the `clang-18`
  command 104.1 s wall (`finished in 103.97s`),
  `bootstrap: S1 by S0 14.96 s`; the release walk 27.4 s wall
  (`finished in 27.25s`); `PGW` nothing to build (0.09 s); the last
  `cargo build` 0.49 s; `recchk: ok` with ruling (ag)'s script. It read
  18,566 MiB before the 1.78 check and after its target's removal, 18,656
  before the `clang-18` command and 18,644 right after it, 18,656 before
  the release walk and 18,655 before `PGW` and the build. The figures go in
  the ledger.
- [ ] **Step 5: The mutants** (decision 82), on the committed tree.
  `mutants69.py` checks the tree clean before and after each mutant,
  rebuilds a code mutant after applying and after restoring, runs a text
  mutant's tests and checks on the built binaries, checks the disk before
  each build and run, after emptying `TMPDIR` only if it lies inside `$P`
  (Global Constraints), and stops under 6,451 MiB; a killed command is
  restored as the Conventions say. **Each code mutant is a tool call of its
  own,** in this order, `ID` each of `M2.1 M2.2 M2.3 M2.4 M2.5 M2.9 M2.10
  M2.11 M2.12 M2.13 M2.14 M2.15 M2.16 M2.17 M2.18 M2.19`, `M3.23`, `M4.1`
  to `M4.10`, `M5.1` to `M5.32` and `M7.1 M7.2 M7.3 M7.15 M7.16 M7.17 M7.18
  M7.19`, each written out in its own call:

  ```sh
  timeout 590 python3 -I "$P/exec66/mutants69.py" ID; git status --short; dfchk "Task 9 Step 5, right after ID"
  ```

  **The text mutants, several to a call,** each call a command as above
  with its IDs in place of `ID` and its last ID in the label:
  `M2.6 M2.7 M2.8`; `M3.1` to `M3.11`; `M3.12` to `M3.22`; `M6.1` to
  `M6.13`; `M6.14` to `M6.26`; `M6.27` to `M6.39`; `M6.40` to `M6.51`;
  `M7.4` to `M7.14` (each ID written out). Then:

  ```sh
  last() { awk '{last[$1] = $0} END {for (k in last) print last[k]}' "$P/exec66/mut/results.txt" | grep -c -- "$1"; }; echo "$(last ', as expected') $(last 'caught, as expected') $(last 'survives, as expected') $(last 'green by design, as expected') $(awk '{print $1}' "$P/exec66/mut/results.txt" | LC_ALL=C sort -u | wc -l)"
  ```

  Expected: each mutant's line ends `rebuilt: ok; tree clean` (a code
  mutant) or `rebuilt: not needed; tree clean` (a text mutant), its verdict
  `caught, as expected`, but `survives, as expected` for M5.11, M5.29 and
  M6.50 (rulings (n) and (r)) and `green by design, as expected` for M2.9,
  M6.51 and M7.13; nothing from `git status --short`; each reading at least
  6,451 MiB; then `154 148 3 3 154`. M2.15's caught set is `(the build)`,
  the compiler refusing `run.rs`' `unsafe impl` without its `allow`
  ("implementation of an `unsafe` trait"), the script naming a failed build
  so (its runner's own prefix is `TBUILD`: decision 66); M5.31's the
  comparator's unit test, which it runs alone (decision 82); M2.19's the
  paths unit alone, and M3.23's the licence unit and
  `the_dependency_inventory_matches_the_lock` (decision 69); M3.10's
  `(cargo-deny advisories)`, `mach`'s notice as `error[unmaintained]`;
  M3.14, M3.19, M3.20 and M3.22's `(inventory.sh --check)`, M3.22's tests
  passing by design (spec §3.4); M3.8's and M3.9's the inventory test and
  `(cargo-deny licenses)`; M3.15's and M6.37's
  `pack_copies_what_release_yml_packs` alone. A mutant `CAUGHT OTHERWISE`
  or `SURVIVES` is recorded in the ledger with its failing set and goes to
  the user; nothing is changed to make it pass. The expected sets are the
  prototype's (parts 1 to 5, ruling (a)'s and part 4's mutants among them),
  and M2.19's and M3.23's their own runs' (decision 66), each mutant
  running the tests that part ran, by exact name, at the last commit
  (decision 82 gives each in words). Then the build, each a command of its
  own: `dfchk "Task 9 Step 5, the last build"`, `cargo build --locked
  --workspace`, `cargo test --locked --workspace --no-run` and
  `git status --short`, which prints nothing. Any other output: stop,
  record it in the ledger, and ask the main session before going on; a test
  failing outside the task's blocks is decision 86's. Replay B ran this
  step as then written (2026-12-16, at `1dc0d735`), every line ending
  `rebuilt: ok; tree clean` (65) or `rebuilt: not needed; tree clean` (87),
  nothing from `git status --short` after any call, no call cut off:
  `150 144 3 3 152`, M2.15 and M5.31 `CAUGHT OTHERWISE`, the two points
  decision 66 fixes (M2.15 `missing ['(the build)'], extra ['cargo test
  --locked --workspace']`, its build failing with "implementation of an
  `unsafe` trait"; M5.31 `missing ['std_json_survives_its_fuzz_inputs']`,
  the JSON target passing in that run), every other verdict as above. Times
  by the results' lines, the replay's on this machine: 1,567 s in all (code
  mutants 1,513 s, text 54 s; about 30.5 min of wall time), the longest
  M5.6 152 s (its fuzz run 120.2 s), then M5.2 50 s, M5.1 45 s, M5.3 42 s
  and M5.12 41 s; a code mutant on the runtime or std 25 to 38 s, on a test
  file 1 to 8 s; a text mutant 0 to 7 s. The lowest of the step's 399 disk
  readings 18,676 MiB. The last build: `cargo build` 0.17 s, nothing to
  compile; `cargo test --no-run` 31.6 s, 19 crates compiled again, no
  warning.
- [ ] **Step 6: The tree, counted.** Each a command of its own:

  ```sh
  git diff --stat b99e0134 HEAD -- . ':(exclude)docs/superpowers' | tail -n 1
  git diff --check b99e0134 HEAD -- . ':(exclude)docs/superpowers' ':(exclude)THIRD-PARTY-NOTICES'; echo "check $?"
  git diff --check b99e0134 HEAD -- THIRD-PARTY-NOTICES | grep -c 'trailing whitespace'
  git diff --stat 12af225d HEAD -- . ':(exclude)docs/superpowers' | tail -n 1
  ```

  Expected: ` 66 files changed, 11284 insertions(+), 121 deletions(-)`, the
  split's last commit's (`docs/superpowers` is left out: the spec's
  amendment and this plan, whose patch blocks hold the one-space context
  lines `--check` would report); `check 0`; `2`: two lines of the licence
  texts the notices copy byte for byte (`THIRD-PARTY-NOTICES:282` and
  `:2197`), which `inventory.sh --check` holds, not git; and ` 17 files
  changed, 21 insertions(+), 21 deletions(-)`, the dated lines alone (Task
  8, Step 5). After Step 8's fixes, the first and the last count by the
  fix's lines, which the ledger names. The replay printed each line as here
  (replay B).
- [ ] **Step 7: The review.** One fresh read-only reviewer (a subagent with
  no part in the work) reads the branch's diff from `b99e0134`, the spec
  with its amendment, this plan and the records, for correctness against
  the spec, the Review Focus first (its 15 items): the `unsafe` scanner's
  blind spots and the tables against the code (§3.2, rulings (c), (d),
  (f)); `forbid`, the two `deny` roots and their item `allow`s, and what
  `logos`'s feature buys (§3.3, ruling (a)); `deny.toml` against §3.6, K16,
  K28 and ruling (j); `inventory.sh`'s parsing and its portability, `mawk`
  here and `gawk` on CI (§3.4, ruling (k)); the notices' completeness
  (§3.5, rulings (h), (i), (l)); `NOVA_TEST_LOOPBACK_ONLY`'s two rules in
  `resolve.rs` and `net.rs`, and that nothing outside tests can widen a
  program's reach through it (§3.7, K20, K24); the fuzz targets' oracles
  and that they touch no network (§3.7, rulings (m), (n), (p)); the
  workflows' permissions, pins, triggers and wiring (§3.8 to §3.12, rulings
  (q), (r), (s)); the pages' claims against the code and the citations test
  (§3.1, §3.13, rulings (g), (u)); the CHANGELOG's Security claims against
  the advisories (K30, ruling (x)); the lock and the pins (K4, K25 to K28);
  what differs by system; and the records against §8 and rulings (t) to
  (x), (ab) to (ad), (ag) and (ah) (`main`'s commits alone, other
  repositories' where they are the subject, citations that resolve, each
  date the commit's, the user's words byte for byte, the plan's path, no CI
  run named, ADR 0069's times the prototype's runs). It writes its findings
  to `$P/exec66/review.md`, each with its place and its severity, and
  changes nothing. If that write is refused, the reviewer puts its full
  report in its final message instead; the main session does not save a
  refused report, and restates the findings in the brief for Step 8's fixes
  (decision 87).
- [ ] **Step 8: The review's fixes.** Each finding is fixed in the smallest
  way or answered in the ledger; every fix is test first where a test can
  show it; then what the fix touches runs again (below), and, after the
  commit, the mutants it touches. The records come before this step
  (decision 87), so a fix that changes what a record or a page says, or
  moves a line one cites, brings it (and `cites69.py`'s rows, or the
  citations test's pages) up to date in the same commit; the fix commit
  leaves each record's and page's day as Tasks 7 and 8 wrote it. **A fix
  that adds a dated line** to a page or a record adds a `HISTORY` row to
  `$P/exec66/redate.sh` for it, finding that date by its own words as the
  other rows do, and records the row in the ledger; then
  `redate.sh --check` on a wrong day (`2026-01-01`) must still print
  `redate: FAILED`, and on the page's or record's own day `redate: ok`. A
  fix that changes an `unsafe` or a table's subject updates `unsafe.md` or
  runs `inventory.sh` (and commits what it writes) in the same commit; a
  change to the lock or a manifest is the user's (decision 70). First the
  commit's message, which the checks read:

```sh
cat > "$P/exec66/msg-66-fix.txt" <<'EOF'
6.6: the review's fixes

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  Then, if the fix changed a file a build reads (code, a test, std, a
  manifest; decision 74), the build, `S` in three runs (prefix `s9`) and
  `SH > "$P/exec66/sh-9.txt" 2>&1` with its build, so that Step 9 reads the
  last runs; Step 3's checks; and, if it touched the runtime, std or N,
  Step 4's `clang-18` command and release walk; if it touched a workflow,
  the script or `deny.toml`, `S --test security --test install_scripts`,
  `inventory.sh --check` and both `cargo-deny` checks; each tool call with
  `export RUST_BACKTRACE=1`, as in Steps 2 to 4. Expected: as in Steps 2 to
  4, the counts up by any test the fix adds, each clean. Then, before the
  commit, Step 4's records' and pages' checks, with the message (`python3
  -I "$P/exec66/recchk69.py" "$P/exec66/msg-66-fix.txt"`, `BASE69` as
  there). Expected: as in Step 4; `recchk: ok`, or, if the fix changed
  files outside the fifteen records, `FAIL files: not records: [...]`
  naming exactly those files, any other `FAIL` line being on one of them
  (code or a page the records' rule does not bind), each judged in the
  ledger, none on a record or the message. Then one commit,
  `6.6: the review's fixes`: `git add -A`, `git status --short`, `git
  commit -F "$P/exec66/msg-66-fix.txt"`. No finding, no commit.

  Then the mutants the fix touches, on the committed tree: `mutants69.py`
  is brought up to date first for any mutant whose old text the fix changed
  (`mutants69.py --check` stops at the first whose old text is not there as
  asked and names it; that one is brought up to date and `--check` run
  again, until it passes), each change in the ledger; then `timeout 590
  python3 -I "$P/exec66/mutants69.py" <a mutant the fix touches>`, one a
  command, as in Step 5. Expected: each as in Step 5; nothing to commit.
  The results go in the ledger and in `mut/results.txt`, whose last line
  for each mutant Step 9 counts.
- [ ] **Step 9: The pull request, on the user's word** (decision 88). Write
  the body:

```sh
cat > "$P/exec66/pr66-body.md" <<'EOF'
## Summary

Phase 6.6, hardening (spec `docs/superpowers/specs/2026-12-13-phase-6-6-hardening-design.md` with its dated amendment of @AMENDED@; plan `docs/superpowers/plans/2026-12-14-phase-6-6-hardening.md`; ADR 0069): what an auditor is handed, and checks that keep it true. A threat model and inventories of the `unsafe` code and the dependencies, in `docs/security/`, their tables held to the code and the lock by tests; `#![forbid(unsafe_code)]` at the 20 crate roots with no `unsafe`, and `deny` with one item's `allow` at the other two; `THIRD-PARTY-NOTICES` in every release archive; `cargo-deny` 0.22.3 in CI, licences, bans and sources on every pull request and RustSec's advisories daily, on lock changes and before each release; six fuzz targets in `cargo test` on fixed seeds; CI's token read-only but where a job writes, every action pinned by its commit, and attestations for every release asset, whose first run is the next real release's. The lock moves off four yanked versions and off the advisories the first run found, each the maintainer's decision. One pull request, as the maintainer kept it at its measured size against the spec's estimate of about 3,500 to 5,000 lines: the plan's Tasks 1 to 8 add 11,284 lines, 8,689 without `THIRD-PARTY-NOTICES`, the spec and the plan aside; and an advisory CI finds first goes to the maintainer before the merge, to update or to ignore with a reason. No change to the language, std, the CLI or any error a program meets.

## Changes

- `docs/security/threat-model.md`, `unsafe.md` and `dependencies.md` (new): the threat model, its 18 surfaces each with what holds it or why nothing does; every `unsafe` by file and kind, the crates' lints, and where each area is argued sound; every package of the lock with its licence and where it goes, the npm packages the `.vsix` ships, the licences allowed and why, the duplicates, the pins, the yanked versions, the advisory policy and the advisories met.
- `crates/nova-cli/tests/security.rs` (new): the `unsafe` scanner and the inventory test; the dependency inventory and notices tests; the workflows' test (permissions, pins, triggers, the attest job held to the publish job); the pages' citations test.
- The crate roots: `#![forbid(unsafe_code)]` at 20; `#![deny(unsafe_code)]` at `nova-cli` and `nova-codegen-cranelift`, each with one item's `allow`; `nova-lexer` takes `logos`'s `forbid_unsafe` feature, the lock unchanged.
- `.github/scripts/inventory.sh` and `deny.toml` (new); `THIRD-PARTY-NOTICES` (generated: 125 crates, 64 texts); `release.yml`'s pack step copies it, and `install_scripts.rs`' `pack` with it.
- The runtime: `NOVA_TEST_LOOPBACK_ONLY`, a test-only variable outside the stability promise, under which every lookup but `localhost`'s fails at once with no DNS and every connect outside loopback fails before its socket; four unit tests and a child test.
- `crates/nova-cli/tests/fuzz.rs` (new): the lexer and the parser in process; `std/json`, `std/regex`, `std/http`'s request parser and its client's response-head and URL parsers through generated programs under the variable, the two that connect checked by a canary first; the proptests on fixed seeds.
- CI: `advisories.yml` (new); `ci.yml`'s Dependencies job, its top `permissions:`, its pins and the MSRV job without `rust-cache`; `release.yml`'s `advisories` caller, `attest` job and `publish`'s needs; every workflow's actions pinned by commit, their tags in comments.
- Dependencies, each the maintainer's: `serde`, `serde_core` and `serde_derive` 1.0.230 and `pin-project-lite` 0.2.19, off yanked versions; `rustls` 0.23.47, `rustls-webpki` 0.103.17, `serde_json` 1.0.157 and `pulldown-cmark` 0.13.6, off their advisories, with `rustls` `=0.23.47` in `nova-runtime` and `nova-cli` and `pulldown-cmark` `=0.13.6` in the workspace; `mach`'s unmaintained notice ignored in `deny.toml` with its reason. No package added.
- `SECURITY.md` ("Verifying a release", "Scope", and "Audits": no external audit done, none booked), `README.md`, `docs/releasing.md`, `CONTRIBUTING.md`; ADR 0069; `CHANGELOG.md`'s `[Unreleased]`, its Security heading among them; dated notes in the Phase 6 plan, the master spec, `50-TESTING.md`, `10-LEXER.md`, `11-PARSER.md` and ADRs 0025 and 0062 to 0068.

## Testing

- [x] `cargo test --workspace` passes: `@SUITE@` (passed, failed, ignored) here, with `RUST_BACKTRACE=1`, the one failure an IPv6 test this machine cannot run. Expected on CI: `3008 0 9`, `3005 0 9` and `2979 0 9` on Linux, macOS and Windows.
- [x] `cargo test --workspace --test selfhost` passes: 73 passed, 3 ignored, in @SH@ s here.
- [x] `cargo fmt --all -- --check` passes.
- [x] `cargo clippy --all-targets --all-features -- -D warnings` passes, on the local stable, as does the Playground job's Clippy for wasm32.
- [x] `cargo clippy --all-features --test selfhost -- -D warnings` passes.
- [x] New tests added for new functionality: 28 in the workspace; @MUTANTS@ mutants, @ASEXPECTED@ as expected, each caught by exactly its expected tests or checks but three accepted survivors and three green by design, named in ADR 0069.
- [x] CHANGELOG.md updated.
- `cargo-deny` 0.22.3 offline, against RustSec's database at `9af89d8d` (2026-12-11): licences, bans and sources ok, four duplicates warned; advisories ok, `mach`'s notice ignored. `inventory.sh --check` passes (run here by `mawk`; the Dependencies job is its first `gawk` run). The fuzz binary takes about 10 to 16 s here. Rust 1.78: `cargo check --locked --workspace` under `-D warnings`, @MSRV@. The manifests and the lock change only as the plan's Tech Stack has them. With `clang-18`: `--release`'s golden suite (164 passed, 11 excluded), the bootstrap (S1 == S2 == S3) and S1's golden suite pass.

## Stability

- [x] Changes nothing the stability promise covers
- [ ] Changes std's public API or a command's `--help`: the snapshots are updated, and the diff is meant
- [ ] Needs an RFC (docs/rfcs/README.md): RFC ____
- [ ] Breaks the promise, or is an exception: recorded in CHANGELOG.md and an ADR

No public item, error kind or snapshot changes. `NOVA_TEST_LOOPBACK_ONLY` stays outside the promise, as `docs/stability.md` leaves the other `NOVA_` variables, and only takes lookups and connects away. `nova-lexer` reads its source with checks (its bench +3.56%, under the 10% the spec allows); a program's behaviour does not change.

## Phase Gate Criteria

Phase 6.6's gate (spec §12). Run here, on Linux: the three pages, their tables held by the inventory tests and their citations by the citations test; `forbid` at the 20 roots and `logos`'s feature, the lock unchanged by it; the notices in the archive the install tests pack, and their test; `deny.toml` with each exception reasoned and `cargo-deny`'s checks passing offline; the six fuzz targets and their mutants, under `NOVA_TEST_LOOPBACK_ONLY`, no test reaching the network; the variable's two rules and their mutants, the canary stopping the two programs that connect on a runtime without the connect rule; every workflow read-only at the top, writes only where a job writes, every action by commit; the lock's sixteen lines and no yanked package; `SECURITY.md` saying that no audit is done; fmt, Clippy, the differential and the bootstrap. For this pull request's CI to show, not yet run: the suite and the fuzz binary's time (about 30 s or less) on macOS and Windows, the Dependencies job (its first `cargo-deny` build and cache, and `inventory.sh` under `gawk`), the Advisories job against the database of its day, GitHub's reading of every workflow and its pins, the MSRV job without its cache, the Selfhost lines with the lexer's checked reads, the Release workflow (each archive with `THIRD-PARTY-NOTICES`), the playground's optimised size and the browser tests, and the package gate. The attestations have not run: no tag is made, the `advisories`, `attest` and `publish` jobs run on a `v*` tag alone, and their first run is the next real release's; this pull request shows their form, held by the workflows' test, and GitHub's reading of `release.yml`.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  Then its figures, from this branch's last runs (Steps 2 to 5, or Step 8's
  if it ran them again), all in one tool call, since the variables live in
  its shell alone (a variable set in one call is empty in the next, and the
  placeholders would be filled with nothing):

  ```sh
  suite=$(cat "$P/exec66/s9-a.txt" "$P/exec66/s9-b.txt" "$P/exec66/s9-c.txt" | grep '^test result' | awk '{p += $4; f += $6; i += $8} END {print p, f, i}')
  sh=$(grep -ho 'finished in [0-9.]*s' "$P/exec66/sh-9.txt" | sed 's/finished in //; s/s$//')
  amended=$(sed -n 's/^## Amendment (\([0-9-]*\))$/\1/p' docs/superpowers/specs/2026-12-13-phase-6-6-hardening-design.md)
  msrv="not run here, its index unreadable offline: CI's MSRV job settles it"; tail -n 1 "$P/exec66/msrv.txt" | grep -q Finished && [ "$(grep -c '^warning' "$P/exec66/msrv.txt")" = 0 ] && msrv="clean, offline"
  last() { awk '{last[$1] = $0} END {for (k in last) print last[k]}' "$P/exec66/mut/results.txt" | grep -c -- "$1"; }
  asexpected=$(last ', as expected'); total=$(awk '{print $1}' "$P/exec66/mut/results.txt" | LC_ALL=C sort -u | wc -l)
  echo "suite '$suite'; selfhost '$sh'; amended '$amended'; msrv '$msrv'; mutants $total, as expected $asexpected"
  sed -i "s/@SUITE@/$suite/; s/@SH@/$sh/; s/@AMENDED@/$amended/; s/@MSRV@/$msrv/; s/@MUTANTS@/$total/; s/@ASEXPECTED@/$asexpected/" "$P/exec66/pr66-body.md"
  grep -c '@[A-Z_]*@' "$P/exec66/pr66-body.md"
  grep -cE '`[0-9]+ [0-9]+ [0-9]+` \(passed|3 ignored, in [0-9.]+ s here|amendment of 20[0-9]{2}-[0-9]{2}-[0-9]{2};|; [1-9][0-9]* mutants, [1-9][0-9]* as expected|-D warnings`, (clean|not run)' "$P/exec66/pr66-body.md"
  ```

  Expected: `suite '3007 1 9'; selfhost '<Step 3's time>'; amended '<the
  plan's commit's day>'; msrv 'clean, offline'; mutants 154, as expected
  154`, or this run's own figures, none empty; then `0` (no placeholder
  left) and `5` (the five lines hold values where the placeholders were; an
  empty variable fails this count). Any other count: the body is written
  again from its here-document and this block run again, in one tool call.
  If Step 8 added tests, the "Expected on CI" counts and the new tests'
  line are brought up to date first, and recorded in the ledger. Check it:
  no local path (`grep -c '/tmp\|/home\|/root\|exec66'
  "$P/exec66/pr66-body.md"` prints 0), no person, no model identifier, the
  last three lines as written.

  Then the main session asks the user for the push and the pull request,
  with the branch's head and the figures. **Stop here until the user
  answers.** On their word, each a command of its own:

  ```sh
  git push -u origin claude/loving-archimedes-frtf5q-66
  gh api -X POST 'repos/{owner}/{repo}/pulls' -f title='Phase 6.6: hardening' -f head=claude/loving-archimedes-frtf5q-66 -f base=main -F body=@"$P/exec66/pr66-body.md" --jq '.number, .html_url, .head.sha, .draft'
  gh api 'repos/{owner}/{repo}/pulls/<n>' --jq .body > "$P/exec66/pr66-body-back.md"; diff "$P/exec66/pr66-body.md" "$P/exec66/pr66-body-back.md" > "$P/exec66/pr66-body-diff.txt"; echo "diff $?"; tail -n 3 "$P/exec66/pr66-body-back.md"
  gh api 'repos/{owner}/{repo}' --jq '.owner.login, .name'
  ```

  The push is retried with backoff on a network error (2, 4, 8, 16 s, four
  times). Expected: the pull request's number and address, the head's 40
  hex digits (`git rev-parse HEAD`'s) and `false` (not a draft, R21);
  `diff 0` and the body's last three lines as written. If the server
  changed the body's end (decision 81): `gh api -X PATCH
  'repos/{owner}/{repo}/pulls/<n>' -F body=@"$P/exec66/pr66-body.md" --jq
  .number` once, the read-back and `diff` again, and the main session tells
  the user what the body ends with, whatever it is; no more sends. Then
  `subscribe_pr_activity` with the owner and the repository the last
  command printed, and the number. A 403 from the proxy on any of these is
  a denial: the main session tells the user and stops.
- [ ] **Step 10: CI, the Advisories workflow and the Release workflow on
  the pull request.** When the runs finish (the subscription wakes the
  session), the main session finds CI's run for the head, the Advisories
  workflow's and the Release workflow's (Conventions: `ci.yml`,
  `advisories.yml` and `release.yml`, `event=pull_request`, the run whose
  `head_sha` is the head's), and their jobs; the helper (Conventions),
  given each run's id and its jobs' ids, writes `$P/exec66/ci-<run>.txt`.
  Expected (decision 80; spec §4):
  - **CI: 21 jobs, all green.** Test: `3008/0/9`, `3005/0/9` and `2979/0/9`
    on Linux, macOS and Windows (`main`'s `2980/0/9`, `2977/0/9` and
    `2951/0/9` at `1b267032`, with 28 new tests on each: no new test is
    limited to a system; the IPv6 test passes there), 119 `test result:`
    lines each; `fuzz.rs`' "finished in" at about 30 s or less on each
    system (K5; about 10 to 16 s here, decision 80), the job's time growing
    by about that: above 30 s anywhere, the counts are cut in a fix and the
    user told (spec §4); on Linux, under `NOVA_REQUIRE_CLANG=1`, the
    release walk "164 passed, 11 excluded"; the advisory `--ignored` step
    as on `main` (9 on Linux and Windows; macOS's three GC registry tests
    may fail there, advisory). 6.5b's
    `tickets_without_end_leave_a_read_its_deadline` may flake under a
    runner's load (ruling (aa)): a failure of it alone goes to the user
    with a rerun of the job offered. Selfhost: 73, 71 and 67 passed, 3
    ignored; the bootstrap S1 == S2 == S3, a little larger than `main`'s
    7,792,088 bytes by Task 4's runtime code, its size recorded, and N's
    `.ll` 13,046,383 bytes from each; the `clang-18` pair passes. **MSRV
    (1.78):** no `rust-cache` step, so no post-step error in its log (K15);
    the check cold, its time recorded against `main`'s 46 s; the 20
    `forbid`s, the two `deny`s, `logos`'s feature and the new lock under
    1.78 with `-D warnings`, and `nova-playground`'s wasm32 check.
    **Dependencies (licences, bans, sources), new:** its first run builds
    `cargo-deny` 0.22.3 (1 min 41 s on this machine's four cores; minutes
    on the runner) and saves its cache; `cargo deny --locked check licenses
    bans sources` passes with four `warning[duplicate]`s;
    `cargo fetch --locked`; `inventory.sh --check` passes, **its first run
    under `gawk`** (ruling (k)): a failure there is the script's, fixed in
    a commit as below, test first by the job itself, and its words and the
    fix go in the ledger. **Installed nova** and **Packaged nova** (three
    systems each): the nested runtime build with the new lock; `gate.sh`'s
    size lines about `main`'s; the package gate's lock comparison holds.
    **Playground:** `nova_playground.wasm` within about 0.1% of `main`'s
    run (here 927 bytes smaller raw, `PGW`), under ADR 0062's 5,000,000
    bytes gzipped; its Node and Chromium steps as on `main`. **Browser,
    Clippy** (three systems), **Rustfmt** and **VS Code:** green.
  - **The Selfhost job's times** against the lines of 80, 100 and 110 s
    (spec §4): `main`'s 80.78, 61.82 and 86.28 s at `1b267032` times part
    1's +0.9% give about 81.5, 62.4 and 87.1 s, Linux's past its line as on
    `main`, where the user took it as 6.2's choice (6.5b's H36). The lines
    are this plan's budgets, which CI does not enforce (the job stays green
    past one). A time past its line is not a failure the executor fixes:
    the main session puts it to the user with the pull request's three
    times, `main`'s last and the merge question, **6.2's choice first**
    (accept the time, record it in the ledger, and look again at `main`'s
    next run), then the alternatives (reduce the time first, or raise the
    lines in a record, each a change the user words); nothing in CI changes
    without the user's word, and the merge waits for it (Step 11).
  - **Advisories, one job** (`advisories.yml`, whose paths this pull
    request changes): `cargo-deny` installed as the Dependencies job does,
    the same key, so a cache the first of them saves; `cargo deny --locked
    check advisories` against the database of the day passes if nothing
    published since `9af89d8d` (2026-12-11) touches the lock, and no yanked
    version is left (K4). **A finding goes to the user** (K13), with the
    advisory, whether it reaches Nova and the choices (an update, a lock
    change on their word; or an `ignore` with a reason): the pull request
    is not merged until it is decided, and the decision lands as a fix
    commit as below, its record in ADR 0069, `dependencies.md` and the
    CHANGELOG with it.
  - **Release, ten jobs** (decision 80), started by this pull request's
    changes to its paths (`release.yml` itself, `.github/scripts/**` with
    `inventory.sh`, `Cargo.toml`, `Cargo.lock`, and `nova-runtime`'s and
    `nova-cli`'s manifests): `Build` for the four targets
    (`x86_64-unknown-linux-gnu` on ubuntu-22.04, the two macOS targets,
    `x86_64-pc-windows-msvc`), `Package the VS Code extension`,
    `Write std's documentation site` and `Prepare the release` green; each
    archive with `THIRD-PARTY-NOTICES` beside `README.md`, both licences
    and `LICENSE-CDLA-PERMISSIVE-2.0`; the Linux `nova` held to glibc 2.35;
    the smoke tests, `gate.sh` with its size line, on the three runnable
    targets; `prepare` writes 0.5.0's notes, 627 lines, a section this
    branch leaves as it was (Task 8, Step 4). `Advisories` (the caller),
    `Attest the release's assets` and `Publish the release` are
    **skipped**, a `v*` tag alone running them: `advisories.yml` runs here
    on its own paths, not through `release.yml`, and GitHub's reading of
    the file on this run and the workflows' test are all that check
    `attest` and the caller before the next real release (K22). The
    archives' file lists and sizes, and the smoke tests' lines, go in the
    ledger.
  - **Not run on this pull request:** `benchmarks.yml` (a push to `main`),
    `release-gate.yml` and `publish-crates.yml` (by hand). GitHub resolves
    every pinned commit at each job's set-up: a pin it cannot find fails
    that job's set-up (ruling (r)), a failure the main session brings to
    the user.
  - **The first runs on macOS and Windows** (Review Focus 12): the scanner,
    the inventory and the citations tests on CRLF checkouts; the fuzz
    programs' loopback exchanges, `nova run`'s cost a program and the
    canary's `0.0.0.0`; a runner whose `localhost` gives `::1` first. A
    failure on either system, or any other difference from these figures
    (but a Selfhost time, above): the helper copies the failing test's
    output into the summary; the main session reports it to the user, and a
    fix waits for their word: a forward commit, test first, as in Step 8,
    the records brought up to date in the same commit. Its message first,
    then its subject set to what it fixes in place of the angle brackets'
    words, each a command of its own:

```sh
cat > "$P/exec66/msg-66-ci.txt" <<'EOF'
6.6: <what this pull request's CI showed, fixed>

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

    `sed -i '1s/<.*>/WORDS/' "$P/exec66/msg-66-ci.txt"` with the subject's
    words, which hold no `/`, `&` or backslash (`sed` would read each as
    its own), then `head -n 1 "$P/exec66/msg-66-ci.txt" | grep -c '[<>]'`,
    which prints `0` (it catches the rest: a `/` stops the `sed` and an `&`
    puts the angle brackets back, either way `1`), and `head -n 1
    "$P/exec66/msg-66-ci.txt"`, the subject as meant. Then, before the
    commit, what runs again, each with this step's labels: always
    `cargo fmt --all -- --check` and both Clippy commands (Task 1, Step 4);
    for a change to a crate's code, a test or std, the build and the whole
    `S` in three runs (prefix `s9`); `SH` with its build if it touches std
    or the runtime; CI's `clang-18` command and the release walk if it
    touches the runtime, std or N; for a workflow, the script, `deny.toml`
    or the lock, `S --test security --test install_scripts`,
    `inventory.sh --check` and both `cargo-deny` checks; each of these with
    `RUST_BACKTRACE=1`, as in Steps 2 to 4; `nova fmt --check std examples
    selfhost` if it touches a `.nova` file; Step 4's records' and pages'
    checks if it touches a record or a page, with a `HISTORY` row in
    `redate.sh` and a wrong day still failing, as in Step 8, if it adds a
    dated line; and the mutants whose files it changes, after the commit,
    as in Step 8. Then `git add -A`, `git status --short`, `git commit -F
    "$P/exec66/msg-66-ci.txt"`, the push on the user's word, and this step
    again.

  The figures go in the ledger.
- [ ] **Step 11: The merge, on the user's word** (decision 89).
  - The main session asks the user to merge, with CI's, the Advisories
    workflow's and the Release workflow's figures and anything past a line
    (a Selfhost time over its line asked as Step 10 says, 6.2's choice
    first; the fuzz binary's times against K5's 30 s). **Stop here until
    the user answers.**
  - **Has `main` moved?** `git fetch origin main` (retried with backoff),
    then `git rev-parse origin/main`, which must print the 40 hex digits of
    `1b267032`, the spec commit's parent (`git rev-parse 1b267032` prints
    them). If it prints another, `main` moved: stop, and the main session
    asks the user, with `git log --oneline 1b267032..origin/main`; nothing
    is merged until they answer.
  - **The merge,** each a command of its own:

    ```sh
    gh api 'repos/{owner}/{repo}/pulls/<n>' --jq '.head.sha, .state, .mergeable'
    git rev-parse HEAD
    gh api -X PUT 'repos/{owner}/{repo}/pulls/<n>/merge' -f merge_method=rebase -f sha="$(git rev-parse HEAD)" --jq '.merged, .sha'
    ```

    Expected: the head's 40 hex digits twice, `open`, `true`; then `true`
    and `main`'s new head. `.mergeable` can read `null` while GitHub
    computes it: then read it again with the first command in the next tool
    call, and again on the next event, never with a `sleep`, and merge only
    once it reads `true`. Never auto-merge. Then `unsubscribe_pr_activity`
    for the pull request.
  - **Then `main` again:** `git fetch origin main` (retried with backoff);
    `git diff --stat HEAD origin/main` prints nothing (the merged tree is
    the branch's), and `git log --format='%H %s' 1b267032..origin/main`
    lists the pull request's commits (the spec's approval, this plan's,
    Tasks 1 to 8's, and the review's and CI's fixes if any), each with a
    new hash; `main`'s hashes go in the ledger.
  - **If a fetch is refused** (by a permission or safety rule, or a network
    error after the retries), read only: `gh api
    'repos/{owner}/{repo}/commits/main' --jq '.sha, .commit.tree.sha'`
    gives `main`'s head and its tree, which stand for `origin/main` in the
    checks above (before the merge, its head against `1b267032`; after it,
    its tree against `git rev-parse 'HEAD^{tree}'`). Record the refusal and
    the comparison in the ledger.

## After the merge

### Task 10: `main`'s CI, the checks on `main`, 6.6's gate, and K17's checklist

- [ ] **Step 1: `main`'s CI.** Arm a check-in (`send_later`, about 20
  minutes: `main`'s run after #160 took at least 16, and the Dependencies
  job builds `cargo-deny` once more on `main`, a pull request's cache not
  being `main`'s; Conventions); when it fires, find `main`'s CI run for the
  merged head (Conventions: the runs of `ci.yml` with
  `branch=main&event=push`, the one whose `head_sha` is `main`'s head after
  Task 9, Step 11), read its `status` and `conclusion`, and arm another
  check-in if it is not `completed`. It is accepted by its conclusion,
  `success`, and its tree: `git diff --stat HEAD origin/main` prints
  nothing (the rebase changes the commits' hashes, not the tree), or, if
  the fetch was refused, the tree of `gh api
  'repos/{owner}/{repo}/commits/<its head_sha>' --jq .commit.tree.sha` is
  `git rev-parse 'HEAD^{tree}'`. The helper summarises its logs as for Task
  9, Step 10; the figures go in the ledger, each against Task 9, Step 10's
  (the same counts, 21 jobs, the bootstrap's size, `gate.sh`'s size lines,
  the fuzz binary's times against K5's 30 s, the Selfhost times against
  their lines, the Dependencies job's `cargo-deny` build and `gawk` run). A
  push to `main` runs no Release or Advisories workflow (their triggers are
  a tag, a pull request's paths, the schedule and a hand), and the
  Benchmarks workflow runs, as after every merge, now pinned and read-only.
  The Advisories workflow's first scheduled run follows at 05:41 UTC: its
  result goes in the ledger when the main session next reads it, and a
  finding goes to the user (K13). A Selfhost time over its line on `main`'s
  run goes to the user, 6.2's choice offered first: accept it, record it in
  the ledger, and look again at the next run; nothing changes in CI without
  the user's word.
- [ ] **Step 2: The checks on `main`.** On a detached `origin/main` (`git
  checkout --detach origin/main`, then back to the branch; if the fetch was
  refused, on the branch itself, whose tree Step 1 found to be `main`'s),
  each a command of its own:

  ```sh
  dfchk "Task 10 Step 2, before the build"
  cargo build --locked --workspace
  cargo test --locked --workspace --no-run
  cleantmp; dfchk "Task 10 Step 2, before the gate's tests"
  S --test security --test fuzz --test install_scripts > "$P/exec66/main-gate.txt" 2>&1; echo "exit $?"; grep '^test result' "$P/exec66/main-gate.txt" | awk '{p += $4; f += $6; i += $8; n += 1} END {print p, f, i, n}'
  cleantmp; dfchk "Task 10 Step 2, before the runtime's variable"
  S --lib -- resolve::tests:: net::tests::a_connect_outside_loopback > "$P/exec66/main-var.txt" 2>&1; echo "exit $?"; grep -cE '^test (resolve::tests::(only_localhost_is_looked_up_under_the_test_variable|only_loopback_addresses_may_be_connected_to_under_the_test_variable|the_test_variable_is_read_from_the_environment|the_test_variable_as_a_child_process)|net::tests::a_connect_outside_loopback_is_refused_before_any_socket) \.\.\. ok$' "$P/exec66/main-var.txt"
  bash .github/scripts/inventory.sh --check; echo "exit $?"
  deny check licenses bans sources 2>&1 | tail -n 1
  denyadv deny.toml 2>&1 | tail -n 1
  sha256sum Cargo.lock
  python3 -I "$P/exec66/cites69.py" | tail -n 1; python3 -I "$P/exec66/thai69.py" | tail -n 1
  git status --short
  ```

  and Task 9, Step 4's first two record checks (two `redate.sh --check`
  runs). Expected: each `Finished`; `exit 0` and `32 0 0 3` (`security.rs`'
  15, `fuzz.rs`' 7 and `install_scripts.rs`' 10, as Task 9's, or more by
  Task 9's fixes); `exit 0` and `5`; `inventory:
  docs/security/dependencies.md and THIRD-PARTY-NOTICES match the lock` and
  `exit 0`; `bans ok, licenses ok, sources ok`; `advisories ok` (against
  the database's copy of 2026-12-11: CI's daily run reads the day's); the
  lock's `b21f30d1...`; `cites: ok 7, paths 26` (or Task 9's count) and
  `thai: ok 31`; nothing from `git status --short`; and `redate: ok` each.
  Then back to the branch, and `cleantmp`.
- [ ] **Step 3: The gate** (spec §12, decision 90), for the user, item by
  item, from the ledger: merged by rebase on their word, CI green on the
  pull request and on `main`'s merged commit, and the Advisories and
  Release workflows green on the pull request; the plan's gate for 6.6
  (`docs/phase-6-plan.md:762-763`): the documents merged, the inventory
  tests and the fuzz targets passing in CI on three systems, the dependency
  check passing with each exception reasoned (the two licence exceptions
  and `mach`'s ignore); with it gate item 1's in-repository part
  (`docs/phase-6-plan.md:41-46`), the external audit recorded as not done
  (K19); what K1 to K30 add, each by its evidence (spec §12's list, and K25
  to K30: the lock's sixteen lines and no yanked package, the pins,
  `mach`'s ignore with its reason, one pull request at its measured size,
  the Security heading); fmt, Clippy, MSRV 1.78 and the package gate; the
  differential on three systems and the bootstrap, S1 == S2 == S3; ADR 0069
  and spec §8's notes merged. **What it shows of the attestations, and what
  it cannot** (K22): it shows the `attest` job's form, held by the
  workflows' test (its permissions, its tag-only condition, its download
  matching `publish`'s and its subject the glob `publish` releases), and
  that GitHub read `release.yml` on this pull request and skipped `attest`,
  the `advisories` caller and `publish`; it cannot show that `attest` runs,
  that its statement is made, or that `gh attestation verify` accepts it:
  that is the next real release's first run and `docs/releasing.md`'s
  release check, and ADR 0069 says that they have not run.
- [ ] **Step 4: K17's checklist, for the user** (spec §3.14, decision 91).
  The main session gives the user the list and sets nothing itself: 1.
  Dependabot alerts on; security updates the user's choice, each a pull
  request that changes the lock. 2. `main` protected by a ruleset or branch
  protection: no force push, no deletion; the required checks `ci.yml`'s
  jobs and the new Dependencies job, by the names GitHub shows on `main`'s
  run (`Test (ubuntu-24.04)` and the rest), not Advisories or Release,
  which run only on some paths and would hold every other pull request;
  whether a branch must be up to date first, the user's. 3. Secret scanning
  and push protection on; the keys under `tests/tls/` are public by design
  (6.5b's H21), and an alert on them is closed as used in tests. 4.
  Actions: the default token "read repository contents", and Actions not
  allowed to approve pull requests. 5. Private vulnerability reporting
  stays on. The user's answers go in the ledger, in their words; a later
  change's records note what they set (K17). Then 6.7 waits for the user's
  word.
