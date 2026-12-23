# Phase 6.7b2, std/dom in std's documentation, Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use
superpowers:subagent-driven-development (recommended) or
superpowers:executing-plans to implement this plan task-by-task. Steps use
checkbox (`- [ ]`) syntax for tracking.

**Goal:** the part of the plan's 6.7 that ADR 0071 §1 gives 6.7b2,
"`std/dom` in std's documentation: its examples built for WASM, its page
on std's site, its outline snapshot, the two READMEs' "Web" lines, and ADR
0047's and ADR 0064's notes" (`docs/adr/0071-the-error-index-and-its-link.md:95-107`),
and the part of gate item 3 that says "std's documentation tests cover
every public module, `std/dom` included" (`docs/phase-6-plan.md:54-55`), as
the spec has it on the user's M1 and N1 to N6: `nova_driver::Options`
gains `target`, native by default, and `analyze_program` analyses for it
(that target's std, its resolver's rules and, for WASM, MIR lowered with
`std/rt`), nova-lsp's two literals naming `Target::Native` (N1); `nova
doc --std` and every project's `nova doc` analyse std a second time for
WASM and add each module only WASM's std has, `std/dom` today, to std's
site, `std/dom/index.html` with its 67 items' anchors and signatures
linked to native std's pages, while `nova test --doc --std` stays native
(N1); `dom` joins `nova_std::ALL`, 23 modules, and the tests'
`common::anchors` finds an impl's type on its own page first, so dom's
`Response` and http's each keep their methods (N5); eleven examples in
dom's docs, one in its `//!` docs and ten on its main items, plain
` ```nova ` blocks (N2, N4), each built for WASM with no diagnostic by a
new nova-cli test, `crates/nova-cli/tests/dom_docs.rs`, through `nova
build --target wasm` (N2, N3), and `doc_test.rs`' std test asserting no
`std::dom` doc test; `stability__std_dom.snap`, dom's outline (N6); the
review reading every example and doc line of dom against dom's code (R19);
ADR 0072, the two READMEs rewritten in place, the CHANGELOG and dated
notes in ADRs 0047, 0062, 0064, 0070 and 0071, the plan's 6.7 entry and
the master spec. One pull request. N, in `selfhost/`, is untouched: it
reads `std/dom/lib.nova` from disk and the new lines are comments. No
language, std code, CLI flag, `--help`, diagnostic, dump, manifest or lock
change; no crate, tool, action, target, workflow or CI job. After the
merge, on the user's word: `main`'s CI, the checks on `main` and spec
§12's gate; then 6.7c (the references) waits for the user's word.

**Architecture** (S0 is the Rust compiler under `crates/`, N the Nova
compiler under `selfhost/`; one task a commit of spec §7's cut, items 3 to
7, with the review's fixes, item 8, in Task 6):
- **Task 1, the target:** nova-driver's two tests in
  `crates/nova-driver/tests/analyze.rs`, `a_target_s_std_is_the_one_analysed`
  and `a_wasm_analysis_lowers_mir` (the tests block); `Options::target`,
  `analyze_program`'s three changes, and nova-lsp's two literals (the code
  block). Then the whole suite.
- **Task 2, the anchors:** `common::anchors` in
  `crates/nova-doc/tests/common/mod.rs`, the impl's type on its own page
  first; green before and after on today's 22 modules, its red mutant 4,
  run at Task 4, Step 8, once dom is in `ALL`.
- **Task 3, the examples and their test:** `dom_docs.rs` and
  `doc_test.rs`' line (the tests block, red on the floor: no example yet);
  the eleven examples and the `//!` sentence in `std/dom/lib.nova` (the
  docs block).
- **Task 4, dom on std's site:** `ALL` with dom and `std/lib.rs`' words and
  tests, the model's two unit tests, `every_std_module_has_an_example`'s
  doc and `stability__std_dom.snap` (the tests block, red in the units,
  `gate.rs` and `stability.rs`); `std_analysis_for`, `std_site_package`,
  `wasm_only_modules` and the two builders (the code block). Then the
  whole suite, the commit, and `mutants72.py` written and its mutant 4 run,
  Task 2's red.
- **Task 5, the records:** ADR 0072 (new), the two READMEs, `CHANGELOG.md`
  and the dated notes; their own days by `redate.sh`.
- **Task 6, the verification, the mutants, the network cut, the site, the
  review, the pull request and the merge:** the suite as CI's jobs run it,
  `selfhost.rs`, fmt, both Clippy commands, the wasm32 Clippy, `cargo doc`
  with warnings denied, `nova fmt --check`, the playground built for
  wasm32 and `node tests/playground/node.mjs`, Rust 1.78, the file rule and
  the records' checks at the last commit; the twenty entries of
  `mutants72.py`; `dom_docs` and mutant 16 inside a proven network cut; std's
  site written once for the review (again after a fix that touches it);
  one fresh reviewer and one fix pass;
  the push and the pull request on the user's word; CI on it; the merge by
  rebase on the user's word.
- **After the merge, Task 7:** `main`'s CI, the checks on `main`, and spec
  §12's gate for the user.

**Tech Stack:**
- Rust (MSRV 1.78, edition 2021) for the target, the site's second
  analysis and the tests; Nova doc comments for dom's examples; Markdown
  for the records; Node 22 for the playground's page and `node.mjs`;
  Python 3 and bash for this plan's checks, the standard library alone.
- **No new crate, and no lock change:** no manifest changes, and
  `Cargo.lock`'s sha256 is
  `b21f30d13219b7313eed2c08d60796d84afaffa8b292b7d70fc5ccc1813043d7` at
  `1807a61c`, at every task and at the last commit, 6.7b's lock as merged.
- **No new tool or action:** the new test uses `std::thread::scope`,
  `available_parallelism` and `assert_cmd` (already a dev-dependency of
  `nova-cli`); the network cut is `unshare` (util-linux, here), a check of
  this plan's, never a test's.

**Spec:** `docs/superpowers/specs/2026-12-23-phase-6-7b2-std-dom-design.md`,
approved by the user on 2026-12-23 with R1 to R20, as drafted (`1807a61c`),
with its dated amendment, which this plan's commit appends, dated that
commit's day (decision 21).
- Read its header, §1 to §12, and the amendment, before Task 1.
- The user's decisions are decisions 1 to 8 here: M1, N1 to N6 and the
  answer on the spec; the main session's rulings and checks on the
  prototype and the split, of 2026-12-23, are decisions 9 to 14.

**Base:** `1807a61c` ("docs: the Phase 6.7b2 spec is approved"), on `main`
`2e754929` (6.7b merged, #168, ADR 0071). The whole suite there gives
`3022 1 9 120` (`1381 1 8` in 24 result lines, `2 0 0` in 22 and `1639 0
1` in 74, the IPv6 test the only failure): 6.7b's last local runs (its
ledger, Task 11), whose tree `2e754929` is but for the review's fixes,
which added no test, and `1807a61c` adds the spec alone; the replay's
own run at its Task 0 (2026-12-23, `1807a61c`'s tree and this plan) gave
the same, `3022 1 9 120` (decision 34); `selfhost.rs` 73 passed and 3
ignored (`SH`, apart). `Cargo.lock`'s sha256 is `b21f30d1...`. The branch is `claude/loving-archimedes-frtf5q-67b2`, local,
never pushed, at `1807a61c`, then this plan's commit (decision 21).

**Checked on 2026-12-23, before execution:**
- **The prototype** (spec §6), on a local branch, `proto/6-7b2`, from
  `1807a61c`, never pushed, offline, one agent's run and the main
  session's steps, each checked by the main session against its logs:
  `85cb6e63` (the target), `2386b1b4` (the anchors), `af50a249` (dom's
  examples and `dom_docs.rs`), `e582849b` (dom on std's site, `ALL`, the
  snapshot), `dec98296` (the records, ADR 0072 362 lines); then the split
  agent's `1d1af2c1` (the records' own dates as `2026-12-..`, decision 9)
  and the main session's `d7d7a3b0` (ADR 0072's three citations, decision
  10): the tip, tree `a5d72591`. Against `1807a61c`, 23 files, 1,097 lines
  added and 34 removed (`docs/superpowers` unchanged): the code and tests
  404 and 29, dom's docs 185, the snapshot 80, the records 428 and 5.
- **The prototype's figures** (each the record's, on this machine, stable
  1.97.0, debug builds but the playground's, which is
  `--profile playground`, four CPUs):
  - **The examples:** eleven, each built for WASM with no diagnostic on
    its first draft (two lead-ins reworded, two `let _ =` dropped and two
    lines rewrapped after, rebuilt green), 111 to 119 ms each through the
    binary, three runs; `app.wasm` 5,105 to 6,690 bytes for the four
    without a closure or a future, 22,319 to 22,561 for those with a
    listener or a timer, 28,250 and 28,377 for `fetch` and `fetch_with`;
    stderr empty for all. The test, threaded, 0.33 to 0.37 s in two sets of
    three runs (medians 0.35 and 0.37); on one CPU (`taskset -c 0`), 1.19
    to 1.30 s (medians 1.20 and 1.30); the new binary built and linked in
    6.0 s.
  - **The site:** `nova doc --std` wrote 36 files where it wrote 35, 988
    KB where 928, in 396, 402 and 401 ms (median 401) where it took 250,
    255 and 251 (median 251): the WASM analysis costs about 0.15 s.
    `std/dom/index.html` 46,264 bytes: 67 item and member anchors (73
    ids in all), 11 `<pre class="code">` (the examples, highlighted) and
    72 `<pre class="signature">`; every link relative, `../../std/core/index.html#type.Option`
    and `#type.Result`, the primitives' pages and the 23 module pages;
    `dom` in the sidebar between `crypto` and `fmt` on all 31 std pages;
    `search-index.js` 585 lines to 653, 68 `std::dom` entries,
    `std::dom::Response` and `std::http::Response` each to its own page.
    A project's site (`examples/05-geometry`): 39 files, the dom page among
    them, 606 ms (median). `gate.rs` 0.69 s where 0.46, the model's units
    2.88 s where 1.80, `stability.rs`' std test 0.44 s where 0.24 (medians
    of three runs after; the "before" figures from single cargo runs,
    `stability.rs`' its three tests').
  - **The snapshot:** `stability__std_dom.snap`, 80 lines, written by
    `INSTA_UPDATE=always` once the site held dom, identical to the
    research's projection (`diff` empty); 24 `stability__std*.snap`,
    `stability__std.snap` unchanged.
  - **The suite** (at `e582849b`): `1382 1 8` (24), `2 0 0` (22) and `1642
    0 1` (75): `3026 1 9 121`, four tests and one binary (`dom_docs`) more
    than the base, the IPv6 test the one failure; `SH` 73 passed, 3
    ignored, 165 s. Both Clippy commands, `cargo fmt`, `cargo doc` under
    `-D warnings` (7 s), `nova fmt --check` over `std`, `examples` and
    `selfhost`: clean. The playground for wasm32 (`--profile playground`)
    and its wasm32 Clippy: clean; its module 2,381,223 bytes raw, 736,257
    gzipped (`build.mjs` without `--wasm-opt`: binaryen is not here),
    10,240 and 2,457 more than 6.7b's ledger's last figures, 2,370,983 and
    733,800; `node tests/playground/node.mjs` passed (Node 22.23.5). Rust
    1.78's check of the workspace under `-D warnings`: clean (24 s).
    `Cargo.lock` unchanged.
  - **The mutants** (spec §5; decision 25): the prototype's
    `mutants72.py`, twenty entries at `e582849b`'s tree: the spec's 1 to
    15, its 9 and 12 in two forms each, and three probes beyond them, 2b
    (rule 2 dropped, the build of an `@test` body clean: the rule's
    reason), 7p and 7c (three dom programs analysed for WASM with MIR, with
    mutant 7 and without it: no diagnostic either way); every caught one
    red as expected, 7 uncaught as the spec allows, the probes as tried,
    the tree clean after each, 0.3 to 15.8 s each
    (`$P/proto67b2/p1/mutants.txt`).
  - **The network cut** (spec §6 item 10; mutant 16): `unshare -rn`, a
    namespace whose `/proc/net/dev` lists `lo` alone, connects to
    192.0.2.1:443 and 127.0.0.1:443 failing at once (`ENETUNREACH`, 0.0003
    and 0.0000 s), first in a namespace of its own and again inside; the
    `dom_docs` binary inside it `1 passed` (0.36 s); mutant 16 (the build's
    `NOVA_INDEX` dropped, `NOVA_INDEX` unset) `1 passed` (0.35 s), no line
    saying the network is unreachable: uncaught, as the spec says; never
    run with the network up.
- **The split** (decision 16): a local branch, `split/6-7b2-p`, from
  `1807a61c`, one commit a patch, eight patches: Task 1 `271110f8`
  (`t1-tests`) and `7ce6b6db` (`t1-code`); Task 2 `18f1d625` (`t2-tests`);
  Task 3 `c9382a17` (`t3-tests`) and `4c423998` (`t3-docs`); Task 4
  `0b564198` (`t4-tests`) and `5e92324a` (`t4-code`); Task 5 `4008dbce`
  (`t5-records`, the re-cut of decision 10, for `dd01e9d3`), its tree
  `a5d72591`, the prototype's. Every patch applies with plain `git apply`,
  in order, on `1807a61c`, printing nothing
  (`$P/split67b2/patches/SHA256SUMS.txt`, eight `OK`); 1,602 lines in all;
  no added line holds a CR, trailing whitespace or a backslash-u escape
  (`$P/split67b2/textchk.log`, `textchk: ok`). The lock `b21f30d1...` at
  `1807a61c` and at the tip.
- **The reds and the greens,** at each commit of the split, detached, on
  2026-12-23 (`$P/split67b2/runs/`; decision 17):
  - **Task 1's tests** `271110f8`: `cargo test --workspace --no-run` exit
    101, "could not compile `nova-driver` (test "analyze") due to 2
    previous errors", two E0560, "struct `nova_driver::Options` has no
    field named `target`" (`analyze.rs:141` and `:154`). **Its code**
    `7ce6b6db`: `analyze` 14 passed, `nova-lsp`'s units 37; `S` `1381 1 8`
    (24), `2 0 0` (22) and `1641 0 1` (74): `3024 1 9 120`; `SH` 73 passed,
    3 ignored, 155.02 s.
  - **Task 2's tests** `18f1d625`: `gate` 2 passed, `std_docs` 2, green
    on 22 modules, where no two std types share a name. Its red, a
    throwaway at `5e92324a` (the lookup's hunk reversed, then restored,
    the tree clean): both `gate.rs` tests "9 missing:", every method of
    http's `impl Response` expected on `std/dom/index.html`.
  - **Task 3's tests** `c9382a17`: `dom_docs` red on the floor, "std/dom/lib.nova:
    0 example(s) in its `//!` docs and 0 on its items, where at least 1 and
    8 are expected"; `doc_test` 18 passed, its new line green before the
    docs. **Its docs** `4c423998`: `dom_docs` 1 passed (0.32 s), `doc_test`
    18, `nova fmt --check` clean.
  - **Task 4's tests** `0b564198`: the build clean; the model's two units
    red ("no page std/dom/index.html"; the 22 names against the 23),
    `nova-doc`'s units `68 passed; 2 failed`; both `gate.rs` tests "67
    missing:", from `std/dom/index.html#fn.body`; `stability.rs`' std test
    "these snapshot files belong to no page, so delete them:
    ["tests/snapshots/stability__std_dom.snap"]", no `.snap.new`;
    `std_docs` 2 and `nova-std`'s units 2 green before the code. **Its
    code** `5e92324a`: `nova-doc`'s units 70, `gate` 2, `std_docs` 2,
    `stability` 3, `doc_test` 18, `dom_docs` 1, `nova-std` 2; `S` `1382 1 8`
    (24), `2 0 0` (22), `1642 0 1` (75): `3026 1 9 121`; `SH` 73, 3, 160.58 s.
  - **Task 5** `dd01e9d3`, as first cut: the checks clean; `S` `3026 1 9
    121`; `SH` 73, 3, 163.56 s; Rust 1.78 clean (3.46 s, from its cache);
    the playground for wasm32, its Clippy and `node.mjs` as the
    prototype's; `recchk: ok` (431 lines, the split's form, 9 date
    placeholders), `thai: ok 8`, `redate: ok 9 places, 5 history`,
    `diffrule: ok 23 files`, and `cites: FAILED (3)`: ADR 0072's three
    citations, which the main session fixed (`4008dbce`, decision 10:
    `cites: ok 17, paths 24`).
  - Every code and records commit's checks: `cargo fmt` clean, both Clippy
    commands clean, `cargo doc` under `-D warnings` clean, the lock
    `b21f30d1...`, no `.snap.new`; at Task 1's tests commit the first
    Clippy command fails, by the same compile errors as the build, which is
    why a task is committed after both its blocks (decision 15).
  - The split's lowest disk reading 12,855 MiB, after the main session
    freed 5,560 MiB on 2026-12-23 (decision 14).
- **The replay** (decision 34), this plan's text with its patches inlined,
  followed step by step on a local branch from `1807a61c`, `replay/6-7b2`,
  in place of this plan's branch, before execution: the branch made by
  `git branch replay/6-7b2 1807a61c` and then checked out; the plan's commit
  `d858116c` (07:04:07 UTC) and Tasks 1 to 5, `1dac2869`, `ce21fe42`,
  `61847fa9`, `04ae0b3d` and `a529b9a5` (07:42:48 UTC), all on 2026-12-23,
  no amend; each task's tree its split commit's outside `docs/superpowers`
  (`git diff --stat` empty), Task 5's `4008dbce`'s but for the nine dated
  lines, 2026-12-23 (` 8 files changed, 9 insertions(+), 9 deletions(-)`);
  and, before the replay, Task 5's days across a turned day, 2026-12-23 to
  2026-12-24, set right by Task 5, Step 5's own commands (decision 34);
  every red, green and figure as the tasks give them, from
  the step before Task 0 to Task 6, Step 9, each step's figures in its
  Expected ("The replay printed"); one point found, this plan's text, now
  fixed: a narrower run compiled several crates again first, 14 before `S
  --test analyze` and 11 before `S --test dom_docs` (in 5.89 s), not `nova-cli`
  alone (Conventions, "The build"; decision 34); no test, code or record
  differed, and no task stopped; the lowest disk reading 12,562 MiB (Task 6,
  Step 6).
- **What the checks leave standing,** each handed on: Windows and macOS
  (the eleven builds there, `dom_docs`' time, and the second analysis's
  cost on `gate.rs` and `stability.rs`; spec §9); the MSRV job's wasm32
  check of the playground (1.78 has no wasm32 target here); the Playground
  job's `wasm-opt` and its pinned Playwright; a browser on the dom page
  (the review reads it as text, decision 28); and whether each example
  and doc line is true of dom, which is the review's alone (R19).

## Global Constraints

- **The workspace's minimum Rust stays 1.78,** edition 2021. CI's MSRV job
  runs `cargo check --locked --workspace` under `RUSTUP_TOOLCHAIN=1.78.0`
  with `RUSTFLAGS=-D warnings`, which checks the libraries and binaries, not
  the tests. **Here that toolchain is named `1.78`,** and every command
  names it so, `RUSTUP_TOOLCHAIN=1.78`: the name `1.78.0` makes rustup
  install a toolchain from the network, as it did in 6.5b's and 6.6's
  prototypes, and the env file's `RUSTUP_AUTO_INSTALL=0` makes such a slip
  fail, "not installed", instead. The libraries' new code uses `bool::then`
  (1.50) and a field; the test uses `std::thread::scope` (1.63),
  `available_parallelism` (1.59) and `let ... else`, and no `LazyLock`
  (1.80) or `Option::is_none_or` (1.82) (spec §4). Rust 1.78's check ran
  clean in the prototype (24 s) and at the split's last commit (3.46 s,
  from its cache); Task 6 runs it at the last commit, offline, in a target
  of its own.
- **No dependency or lock change.** No manifest changes; `Cargo.lock`'s
  sha256 is `b21f30d13219b7313eed2c08d60796d84afaffa8b292b7d70fc5ccc1813043d7`
  at `1807a61c` (`git show 1807a61c:Cargo.lock | sha256sum`) and stays so to
  the end. Every cargo command passes `--locked`, so none can rewrite it;
  each task checks the sha256 after its blocks, and Task 6 checks that no
  manifest, lock or workflow line differs from `2e754929`. If a step seems
  to need a dependency, a lock line, a tool or an action, stop that task
  and ask the user, through the main session.
- **No network in any step.** Nothing here installs, fetches or updates:
  no `cargo update`, `cargo fetch`, `cargo install`, `rustup` download, npm
  install, Playwright or binaryen install, or `nova login`; the env file
  exports `CARGO_NET_OFFLINE=true`, so no cargo command reaches the network,
  Task 6's Rust 1.78 check among them, every crate of the lock being in
  cargo's cache here (the prototype's and the split's runs). **Every `nova`
  run by hand has a local `NOVA_INDEX` and a home of its own:** a
  `NOVA_INDEX` unset or empty names the default index on GitHub
  (`crates/nova-index/src/location.rs:6`), which 6.7b's research once
  reached by a probe. The examples test sets both on every build it runs
  (spec §3.6 rule 4, R14). The env file unsets `NOVA_INDEX`, so that the
  test binaries inherit none (mutant 16 is a build without it), and sets
  `NOVA_HOME` to `$P/exec67b2/home`: so a run by hand with the env file
  alone would mean the default index. **One rule for every run of `nova` by
  hand,** the executor's and the reviewer's alike: through the env file's
  `NV`, which, for that one command and before it starts, sets `NOVA_INDEX`
  to `$P/exec67b2/index-empty`, a local empty directory, and `NOVA_HOME` to
  a fresh directory with a fixed name, `$P/exec67b2/nv-home` (removed and
  made again), or `$P/exec67b2/nv-home-R` for the reviewer, whose shell sets
  `NVTAG=R` (Task 6, Step 10), as in `NV ./target/debug/nova fmt --check
  std examples selfhost`. Its home's path starts with `"${P:?}"`, so with
  `P` unset `NV` stops before it removes anything. Never a bare `nova` or
  `./target/debug/nova`, and never `NOVA_INDEX` exported in a shell that
  runs cargo. This plan runs `nova` by hand only as `nova fmt --check`,
  which reads files, and as `nova doc --std` once (Task 6, Step 8), and
  again after a review's fix to dom's docs or a `.rs` file (Step 11), which
  writes std's site into a scratch directory and syncs nothing. The only
  network use while this plan is executed is the main session's GitHub
  steps (the push, the pull request, CI, the merge; decision 24), each on
  the user's word.
- **Tests never touch the internet.** `dom_docs.rs` builds each example as
  a loose file, which syncs nothing (`crates/nova-cli/src/project.rs:146-149`),
  under an empty local `NOVA_INDEX` and a `NOVA_HOME` of its own all the
  same; mutant 16, the build without its `NOVA_INDEX`, runs only inside the
  network cut, once `netcut72.sh` has proven it (Task 6, decision 25). The
  suite's other tests are 6.7b's, as 6.7b left them.
- **The disk: every reading at 6,451 MiB or more,** so that no build comes
  near 6,144 MiB (6 GiB), the floor 5.6a's and 5.6c's plans set for this
  machine; **before `S`'s third run at least 9,000 MiB** (6.5a's decision
  34; 6.7b's split measured that run at about 2,280 MiB while it ran,
  10,639 MiB before it and 8,358 right after). The env file's
  `dfchk` empties the tests' temporary directory first (`cleantmp`), then
  reads the disk, logs the reading, prints it, and, under its floor (6,451
  MiB, or the number given after the label), prints `dfchk: N MiB free,
  under FLOOR: stop` and returns 1; every build, run, `SH` and mutant call
  is chained after it with `&&`, so a low reading stops that tool call
  before anything else runs. **A `stop` from `dfchk` is a stop for the
  task** (decision 22): nothing more runs, the reading goes in the ledger,
  and the main session asks the user. Under 9,000 before the third run,
  first `rm -rf "${P:?}/exec67b2/msrv-target"` if it is there, then the
  check again; still under, stop. (The prototype read 5,344 MiB before
  `SH`, the suite's temporary files not yet removed, and went on: the slip
  this rule ends.) Never `cargo clean`, and never remove what `target/`
  holds: `target/debug/deps` keeps stale artifacts of earlier builds, and
  this plan leaves them; a smaller disk is the user's to free. The split
  read 12,855 MiB at its lowest, after the main session freed 5,560 MiB of
  finished phases' test directories on 2026-12-23 (decision 14).
- **The process limit.** Every test, mutant and suite runs under the cap of
  the Conventions (600 tasks, the pids control group `nova-limit`); the
  examples test's threads, one per CPU, and its builds, one at a time a
  thread, are within it, as the prototype and the split ran it.
- **The toolchains here,** and nothing new: Rust 1.97.0 (stable, from
  `rust-toolchain.toml`) with the `wasm32-unknown-unknown` target, and 1.78
  (`x86_64` alone, no wasm32 target, so the MSRV job's wasm32 check is CI's
  alone); Node 22, which `S` requires (`NOVA_REQUIRE_NODE=1`) and the
  playground's page needs; Python 3, its standard library alone; `unshare`
  (util-linux), for the network cut. No rustup target or toolchain is
  added, no npm package is installed, and no clang command runs.
- **Host builds select the whole workspace,** `--workspace`, with `--test
  NAME`, `--lib` or `--doc` to narrow it, never `-p`, but these, each as
  the split or CI ran it: `cargo test --locked -p nova-doc --lib`, `-p
  nova-lsp --lib` and `-p nova-std --lib` (a library's units alone, Tasks
  1 and 4; the mutants' runs too), and the Playground job's two commands,
  `cargo build --locked -p nova-playground --profile playground --target
  wasm32-unknown-unknown` and its wasm32 Clippy, as `ci.yml` writes them.
  `cargo fmt --all` is written as CI writes it, and the Clippy commands as
  CI writes them with `--workspace` added. Each `--test` name here is one
  test target in the workspace (`analyze`, `gate`, `std_docs`,
  `dom_docs`, `doc_test`, `stability`).
- **insta writes nothing here.** The one new snapshot,
  `stability__std_dom.snap`, comes whole in Task 4's tests block, the
  prototype's file, written there by `INSTA_UPDATE=always` and identical
  to the research's projection (spec §3.7); no step sets `INSTA_UPDATE`,
  whatever a test's message suggests, and the env file unsets `CI`,
  `TF_BUILD` and every `INSTA_` variable insta reads. Each task's checks
  count the `.snap.new` files, `0`.
- **`RUST_BACKTRACE` is `0` in every shell here** (Conventions), and `1`
  for Task 6's runs at the last commit, as CI's workflow sets it for every
  job.
- **Work in one tree.** Never build in another worktree, and never run two
  suites, or a suite and `SH`, or a suite and the mutants, at once: the
  tests' fixed directories (the examples' `nova-dom-docs-*` among them) are
  shared.
- **The file rule** (decision 31): the pull request changes only the files
  spec §3, §7 and §8 name: four source files (nova-driver's `analyze.rs`,
  nova-lsp's `analysis.rs` and `checker.rs`, nova-doc's `model.rs`); std's
  two (`std/lib.rs`, `std/dom/lib.nova`); five test files (nova-driver's
  `tests/analyze.rs`, nova-doc's `tests/common/mod.rs` and
  `tests/std_docs.rs`, nova-cli's `tests/dom_docs.rs` and
  `tests/doc_test.rs`) and the one snapshot; the eleven records; and
  `docs/superpowers/`, the spec's amendment and this plan.
  `diffrule72.py` (Task 0) holds it at every task.
- **The plan's removals, each by a literal path or a `"${VAR:?}"` one:**
  `cleantmp`'s `find "${TMPDIR:?}" ...` (the env file, `dfchk` through it,
  and `netcut72.sh`, which runs it itself; `mutants72.py` empties the same
  directory before each mutant), **each refusing, before it removes
  anything, unless `TMPDIR` is the executor's own, `$P/exec67b2/tmp`**
  (`cleantmp` returns 1, `dfchk` with it; `netcut72.sh` exits 1 before its
  proof, and again inside the namespace before its first `find`;
  `mutants72.py` stops, comparing the two paths' `realpath`s): a `TMPDIR`
  of `/tmp`, empty or unset never has anything removed; Rust 1.78's target,
  `"${P:?}/exec67b2/msrv-target"`, removed by the step that made it (Task
  6); the playground's page directory, `"${P:?}/exec67b2/playground"`, and
  std's site for the review, `"${P:?}/exec67b2/site"`, each before it is
  written again (Task 6); `netcut72.sh`'s two old binaries,
  `"${OUT:?}/dom_docs-final"` and `"${OUT:?}/dom_docs-mutant16"`, before it
  builds them again; each `stability__std_dom.snap.new` a mutant's run
  writes, by its literal path (`mutants72.py`); mutant 9b's deletion of
  the tracked `crates/nova-cli/tests/snapshots/stability__std_dom.snap`,
  by that literal path, restored by `git checkout --` after its run
  (`mutants72.py`); and `NV`'s home,
  `"${P:?}/exec67b2/nv-home${NVTAG:+-$NVTAG}"` (the env file), before each
  command it runs, made again at once. Nothing else is removed, and nothing
  under `$P/proto67b2/`, `$P/split67b2/`, `$P/r67b2/`, `$P/s67b2/` or
  `$P/plan67b2/` is written or removed. No prototype commit is read by a
  step: every throwaway takes its text from this plan's blocks or this
  branch's own commits.
- **Never use the Write or Edit tool for text that holds a backslash-u
  escape,** a backslash and `u` followed by four hex digits or by a code in
  braces: they decode the escape into the character. None of this plan's
  blocks or scripts holds one (`thai72.py` writes its Thai range as its
  characters); copy the blocks by `patch_block`, from the committed plan,
  and never retype a block or edit this plan with those tools.
- **No patch adds a CR, a NUL or trailing whitespace,** and none ends a
  file with a blank line, so `git apply` prints nothing.
- **Nothing writes into the repository but this plan's commit** (the step
  before Task 0: the plan and the spec's amendment), **the patches** (each
  whole by `patch_block`), **`redate.sh`** (Task 5), **the mutants' script,**
  whose mutants each edit files for the length of their runs, each restored
  with `git checkout --`, the tree checked clean before and after,
  **`netcut72.sh`** (mutant 16's one line, for a build, restored with `git
  checkout --`), **and the fixes of Task 6: the review's, and what this
  pull request's CI calls for, on the user's word,** each committed as its
  step says.
- **The records' rule** (the spec's header): every record names `main`'s
  commits only, by 8 characters; pull requests as `<owner>/nova#N`; no
  `proto/` or `split/` branch or commit, no local or scratch path, no
  person's name or email, no model identifier; no record names a CI run of
  its own pull request; the user's words quoted as given, in Thai. The
  records name `2e754929` and `4fe11d55`; Task 5's checks hold the rule.
- **Push and open the pull request on the user's word only.** Task 6 stops
  before any push, and the main session asks the user. **After the push,
  nothing is amended or force-pushed without the user's word.**
- **Merge by rebase, on the user's word only,** pinned to the head (`sha`,
  the full 40 hex digits), after checking that `main` has not moved
  (`2e754929`). Never enable auto-merge. Nothing is published, no tag is
  made, and the site is not deployed (6.8's).
- **The main session, not a subagent, does every GitHub action and asks the
  user each question:** how to execute this plan (the step before Task 0),
  what Windows and macOS report (spec §4), a rerun of a job GitHub
  cancelled with no runner, the push and the pull request, and the merge
  (Task 6). It pushes and fetches with git (`git push -u origin
  claude/loving-archimedes-frtf5q-67b2`, `git fetch origin main`, each
  retried on a network error, up to four times, each retry a later tool
  call, never after a `sleep`) and does everything else with
  `gh api` REST: GraphQL is refused, so `gh pr`, `gh issue` and the other
  porcelain fail, and none is used. A push, fetch or write refused by a
  permission or safety rule, or by the proxy (an HTTP 403 on a write),
  stops that action: the main session tells the user and never works
  around it. A helper agent that reads CI's logs is read-only and writes
  nothing to GitHub.
- **This machine is Linux.** macOS and Windows results come from CI; what
  differs there is reasoned from the code (Review Focus 7).

## Conventions

- **Scratch directory:** `$P` is the session's scratch directory, outside
  the repository, exported by the env file below: the plan's scripts read
  it from the environment.
- **The executor's directory:** `$P/exec67b2/`. Every script this plan
  writes, every commit's message, every output and every log goes there:
  the mutants' `mut/`, the network cut's `netcut/`, the playground's page
  `playground/`, std's site for the review `site/`, the reviewer's scratch
  directories `review-R/` (Task 6, Step 10), the temporary files'
  `tmp/`, the fresh `home/`, the empty index `index-empty/` and the homes
  of `NV`'s runs, `nv-home/` (the executor's) and `nv-home-R/` (the
  reviewer's, Task 6, Step 10), the disk checks' `logs/df.log`, CI's
  summaries `ci-<run>.txt` and their logs `ci/`. Two things are kept
  outside it: the ledger, `$P/ledger-67b2.md`, and the env file,
  `$P/env67b2-exec.sh`. `$P/r67b2/` (the research), `$P/s67b2/` (the
  spec's drafts), `$P/proto67b2/` (the prototype), `$P/split67b2/` (the
  split) and `$P/plan67b2/` (this plan's drafts) hold the evidence this
  plan cites, and `$P/s65-answers.md` the main session's record of the
  user's answers, which `thai72.py` reads: nothing here writes into them.
- **The ledger:** `$P/ledger-67b2.md`. Every ruling made while executing
  goes there, with its cost if wrong; so do each task's figures, and each
  of the user's words in the step before Task 0, Task 6 and Task 7, in
  their words.
- **The env file:** `$P/env67b2-exec.sh`, sourced at the start of every tool
  call (`source "$P/env67b2-exec.sh"`): each tool call is a fresh shell. Its
  text, with `P` the scratch directory's path and the repository's own
  (6.7b's `$P/env67b-exec.sh` with `exec67b2` for `exec67b`, this plan's
  `PLAN`, `dfchk` emptying the temporary directory first and returning
  1 under its floor, and `cleantmp` refusing any `TMPDIR` but the
  executor's own, decision 22):

  ```sh
  # Phase 6.7b2 execution shell setup: the plan's Conventions (root, cgroup v1), with PLAN the committed plan.
  P=<the scratch directory>; export P; cd <the repository>
  CG=/sys/fs/cgroup/pids/nova-limit; mkdir -p "$CG" && echo 600 > "$CG/pids.max" && echo $$ > "$CG/cgroup.procs"
  grep -q nova-limit /proc/self/cgroup || { echo "NOT IN nova-limit: stop"; return 1 2>/dev/null || exit 1; }
  mkdir -p "$P/exec67b2/logs" "$P/exec67b2/tmp" "$P/exec67b2/home"
  export CARGO_INCREMENTAL=0 NO_COLOR=1 RUST_BACKTRACE=0 NOVA_HOME="$P/exec67b2/home" CARGO_NET_OFFLINE=true RUSTUP_AUTO_INSTALL=0
  export PYTHONUTF8=1 GIT_PAGER=cat TMPDIR="$P/exec67b2/tmp"
  unset NOVA_RUNTIME_LIB NOVA_REQUIRE_NODE NOVA_REQUIRE_CLANG NOVA_CLANG NOVA_EMBED_RUNTIME CARGO_PROFILE_DEV_OPT_LEVEL RUSTFLAGS RUSTDOCFLAGS
  unset NOVA_TEST_TLS_ROOTS NOVA_TEST_LOOPBACK_ONLY NOVA_FUZZ NOVA_SELFHOST_FUZZ NOVA_GC_STRESS RUSTUP_TOOLCHAIN NOVA_INDEX
  unset CI TF_BUILD INSTA_UPDATE INSTA_FORCE_UPDATE INSTA_FORCE_UPDATE_SNAPSHOTS INSTA_FORCE_PASS INSTA_REQUIRE_FULL_MATCH INSTA_OUTPUT
  unset INSTA_WORKSPACE_ROOT INSTA_PENDING_DIR INSTA_GLOB_FAIL_FAST INSTA_GLOB_FILTER INSTA_TEST_RUNNER INSTA_TEST_RUNNER_FALLBACK
  unset INSTA_SNAPSHOT_REFERENCES_FILE INSTA_WARNINGS_FILE INSTA_DIFF_TOOL INSTA_CARGO_INSTA INSTA_YAML_BLOCK_STYLE
  export PLAN=docs/superpowers/plans/2026-12-23-phase-6-7b2-std-dom.md
  SH() { cargo test --locked --workspace --test selfhost -- "$@"; }
  S() { NOVA_REQUIRE_NODE=1 cargo test --locked --workspace --no-fail-fast "$@"; }
  NV() { local h="${P:?}/exec67b2/nv-home${NVTAG:+-$NVTAG}"; rm -rf -- "${h:?}"; mkdir -p "$P/exec67b2/index-empty" "$h" && NOVA_INDEX="$P/exec67b2/index-empty" NOVA_HOME="$h" "$@"; }
  cleantmp() { [ "${TMPDIR:-}" = "$P/exec67b2/tmp" ] || { echo "cleantmp: TMPDIR is not the executor's: stop"; return 1; }; find "${TMPDIR:?}" -mindepth 1 -maxdepth 1 -exec rm -rf {} +; }
  dfchk() { cleantmp || return 1; local l f; l=$(df -m / | tail -1); f=$(echo "$l" | awk '{print $4}'); printf '%s\n%s\n' "$1" "$l" >> "$P/exec67b2/logs/df.log"; echo "$l"; [ "$f" -ge "${2:-6451}" ] || { echo "dfchk: $f MiB free, under ${2:-6451}: stop"; return 1; }; }
  block() {
    awk -v name="$1" '
      $0 == "<!-- patch " name " -->" { grab = 1; next }
      grab && /^````diff$/ { inside = 1; next }
      inside && /^````$/ { exit }
      inside { print }
    ' "$PLAN" > "$P/exec67b2/$1.patch"
  }
  patch_block() {
    block "$1" && git apply --check "$P/exec67b2/$1.patch" && git apply "$P/exec67b2/$1.patch"
  }
  ```

  So `S` runs the whole suite without `selfhost.rs`, as the Test job runs
  it; `SH` runs `selfhost.rs`, as the Selfhost job does; `cleantmp` removes
  the tests' fixed directories and files under `TMPDIR` (the examples'
  `nova-dom-docs-*` among them; nothing else is kept there), and only when
  `TMPDIR` is the executor's own, `$P/exec67b2/tmp`: any other value
  (`/tmp`, empty or unset) prints
  `cleantmp: TMPDIR is not the executor's: stop` and returns 1 before its
  `find`, removing nothing, and `dfchk` returns 1 with it; `dfchk LABEL
  [FLOOR]` is the disk check (below); `block NAME` writes a block of this
  plan to `$P/exec67b2/NAME.patch`, and `patch_block NAME` applies it with
  plain `git apply`. `TMPDIR` keeps every temporary file, the examples'
  directories among them, under `$P/exec67b2/`; `NOVA_HOME` keeps a stray
  run off `~/.nova`; `NOVA_INDEX` is unset so that the test binaries
  inherit none, `dom_docs.rs` setting its own and mutant 16 being a build
  without it, which for a run by hand would mean the default index on
  GitHub; so `NV CMD...` runs `CMD` with `NOVA_INDEX` the empty local
  directory `$P/exec67b2/index-empty` and `NOVA_HOME` `$P/exec67b2/nv-home`,
  or `$P/exec67b2/nv-home-$NVTAG` when the shell sets `NVTAG` (the
  reviewer's `R`, so that its runs and the executor's never share a home),
  made afresh, for that command alone, and every run of `nova` by hand goes
  through it (Global Constraints); its `${P:?}` stops it, removing nothing,
  in a shell where `P` is unset or empty; `CARGO_NET_OFFLINE` keeps cargo
  off the network; `RUSTUP_AUTO_INSTALL=0` keeps rustup from installing a
  toolchain a command names that is not here; `RUSTDOCFLAGS` is unset so
  that only the commands that set it deny rustdoc's warnings; `PLAN` is
  exported, so a script started from the shell reads it.
- **The process limit.** The env file joins the pids control group
  `nova-limit` (root, cgroup v1, as the prototype and the split ran)
  capped at 600 tasks, threads as well as processes, and stops if the shell
  is not in it. The 5.6a plan's Conventions
  (`docs/superpowers/plans/2026-11-22-phase-5-6a-the-bootstrap-gate.md`)
  give the forms for cgroup v2 and for a user other than root. A container
  that restarts loses the group: the env file makes it again. `unshare
  -rn` (Task 6) keeps the group: a namespace's processes stay in it.
- **The disk check,** `dfchk LABEL [FLOOR]`, its label naming the task,
  the step and what comes next: `dfchk "Task 2 Step 3, before the
  check"`. It empties the temporary directory first (`cleantmp`), so no
  test's leftovers are counted against the floor, then logs and prints the
  line of `df -m /`, whose fourth field is the MiB free, and returns 1,
  printing `dfchk: N MiB free, under FLOOR: stop`, when that field is under
  FLOOR (6,451 when none is given). It runs before every build (`cargo
  build`, `cargo test`, `cargo check`, `cargo clippy`, `cargo doc`; a
  `cargo build --locked --workspace` and the `cargo test --locked
  --workspace --no-run` that follows it at once take one reading, before the
  pair; `netcut72.sh` logs the disk's reading to `logs/df.log` and prints
  it, Task 6, Step 7's `dfchk` guarding it, and the mutants' script reads
  the disk itself, stopping under its floor),
  before each of `S`'s three runs and `SH`, and again right after each of
  `S`'s runs and each `SH`; **each command it guards is written after it
  with `&&`,** in the same line, so a low reading stops the line there.
  Before `S`'s third run it is `dfchk "<label>" 9000`. A `stop` it prints
  is the task's stop (decision 22).
- **Commits.** Each task's message is written to
  `$P/exec67b2/msg-67b2-<task>.txt` by its here-document: the subject the
  task names (spec §7's), a blank line, and these two trailer lines,
  exactly:

  ```
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
  ```

  Then `git add -A`; `git status --short` lists only the task's files; and
  `git commit -F "$P/exec67b2/msg-67b2-<task>.txt"`. **A task with a tests
  block and a code or docs block makes one commit, after both** (Tasks 1,
  3 and 4; decision 15); the split's commits are one a patch so that each
  can be applied and checked, and `main`'s history keeps one green commit
  a task. Every commit of this plan ends with those two lines: the plan's
  own, each task's and the fixes' (Task 6). No model's name or identifier
  goes in any artifact but those two trailer lines, wherever this plan
  writes them (each commit's message, the here-document that writes it,
  the block above, and the records' check's list of the two lines it skips
  in the message it reads, Task 5), and the pull request body's last three
  lines, its attribution (Task 6): no other line of a commit, file, pull
  request, comment or the ledger names one.
- **Timeouts, and nothing in the background.**
  - **Every tool call sets its own timeout,** in milliseconds: at least the
    command's stated time plus half again, never under 120000 (120 s) and
    at most 600000 (600 s). A call left at the tool's default is moved to
    the background after 120 s, as one of the prototype's was (decision
    13): the timeout is set on every call, the short ones too. A command
    whose stated time, with half again, passes 600 s is split into runs
    that each fit.
  - Run every command in the foreground: never with `&`, `nohup` or a
    tool's background mode; never `sleep`. A block of several commands runs
    one command, or one `dfchk ... &&` line, at a time. Long runs write
    their output to a log under `$P/exec67b2/`, read after. Never put
    backticks inside a double-quoted `echo`: a note goes to a file by a
    here-document with a quoted delimiter.
  - If a command is killed by its timeout, or the shell or the container
    restarts, restore what it left: after a killed mutant or `netcut72.sh`,
    `git checkout --` of the files the script names (the mutant's, in its
    log's diff; `crates/nova-cli/tests/dom_docs.rs` for `netcut72.sh`) and
    the literal path of a `stability__std_dom.snap.new` if one is there;
    then `git status --short` must list only the task's applied patches'
    files before anything goes on, and the build runs again, so that no
    stale `nova` is left in `target/debug`.
  - **Nothing is left running.** No step starts a server or a browser of
    its own. After a killed command, `ps -eo stat=,args= | grep -v '^ *Z' |
    grep -c '[t]arget/debug/nova'` prints 0 (a zombie, state `Z`, is left
    out) before anything goes on.
- **`S` in three runs,** wherever the whole suite runs (Tasks 0, 1, 4 and
  6), as CI's Test job counts it and the prototype ran it, each run a tool
  call of its own, its timeout 600000 (600 s; the third run took 258.3 s
  in the replay), one line of this block: the disk check before the run
  (`9000` before the third), the run after it with `&&`, and the check again
  right after it; each step's own label in place of `Task 1 Step 6`, and its
  own prefix in place of `s1`; then the count, a tool call of its own:

  ```sh
  dfchk "Task 1 Step 6, before S's first run" && S --lib --bins > "$P/exec67b2/s1-a.txt" 2>&1; dfchk "Task 1 Step 6, right after S's first run"
  dfchk "Task 1 Step 6, before S's second run" && S --doc > "$P/exec67b2/s1-b.txt" 2>&1; dfchk "Task 1 Step 6, right after S's second run"
  dfchk "Task 1 Step 6, before S's third run" 9000 && S --test '[!s]*' --test 's[!e]*' --test 'se[!l]*' > "$P/exec67b2/s1-c.txt" 2>&1; dfchk "Task 1 Step 6, right after S's third run"
  cat "$P/exec67b2/s1-a.txt" "$P/exec67b2/s1-b.txt" "$P/exec67b2/s1-c.txt" | grep '^test result' | awk '{p += $4; f += $6; i += $8; n += 1} END {print p, f, i, n}'
  grep -c 'Running tests/selfhost.rs' "$P/exec67b2/s1-c.txt"
  grep -c 'Running tests/dom_docs.rs' "$P/exec67b2/s1-c.txt"
  grep '^test .* FAILED$' "$P/exec67b2/s1-a.txt" "$P/exec67b2/s1-c.txt" | sed 's/^[^:]*://'
  ```

  The third glob, `'se[!l]*'`, is `security.rs`', which `'s[!e]*'` leaves
  out (6.6's ruling (b)); `dom_docs.rs` falls under `'[!s]*'`. The first
  `Running` count is `0`; the second `0` before Task 3 and `1` from it on.
  The count prints the passed, failed and ignored tests and the `test
  result:` lines; the last line, the failures: on this machine
  `net::tests::an_ipv6_connect_parks_on_its_first_poll_and_then_establishes`
  alone (it has no IPv6), **the one failure allowed.** A difference from an
  Expected is recorded in the ledger; a failure of any other test is
  decision 27's, which re-runs it alone. A time is a record, not a check:
  each step gives the split's, on this machine.
- **The build.** Each step that runs the whole suite starts with
  `dfchk "<label>" && cargo build --locked --workspace`, which ends with
  `Finished` and no warning, then `cargo test --locked --workspace
  --no-run`, a command of its own, so that none of `S`'s three runs holds a
  build. A narrower run after them (`S --test analyze`, `S --test
  dom_docs`) may first compile several crates again, for a few seconds (the
  replay: 14 crates before `S --test analyze`, 11, in 5.89 s, before `S
  --test dom_docs`): expected, not a difference. **`SH`**
  has a build of its own, each line a tool call of its own, each step's own
  label and log in place of `Task 1 Step 6` and `sh-1.txt`, the `SH` line's
  timeout 600000 (600 s; `SH` about 150 to 200 s):

  ```sh
  dfchk "Task 1 Step 6, before the selfhost build" && cargo test --locked --workspace --test selfhost --no-run
  dfchk "Task 1 Step 6, before SH" && SH > "$P/exec67b2/sh-1.txt" 2>&1; dfchk "Task 1 Step 6, right after SH"
  grep '^test result' "$P/exec67b2/sh-1.txt"
  ```

- **The checks,** at the end of every task from 1 to 4, each line a tool
  call of its own, with the task's labels and its prefix in place of `1`:

  ```sh
  dfchk "Task 1 Step 5, before the check" && cargo check --locked --workspace --all-targets > "$P/exec67b2/check-1.txt" 2>&1; echo "exit $?"; grep -c '^warning\|^error' "$P/exec67b2/check-1.txt"
  cargo fmt --all -- --check; echo "exit $?"
  dfchk "Task 1 Step 5, before clippy" && cargo clippy --locked --workspace --all-targets --all-features -- -D warnings > "$P/exec67b2/clippy-1.txt" 2>&1; echo "exit $?"; grep -c '^warning\|^error' "$P/exec67b2/clippy-1.txt"
  dfchk "Task 1 Step 5, before clippy's second" && cargo clippy --locked --workspace --all-features --test selfhost -- -D warnings > "$P/exec67b2/clippy-1-sh.txt" 2>&1; echo "exit $?"; grep -c '^warning\|^error' "$P/exec67b2/clippy-1-sh.txt"
  dfchk "Task 1 Step 5, before cargo doc" && RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps > "$P/exec67b2/doc-1.txt" 2>&1; echo "exit $?"; grep -c '^warning\|^error' "$P/exec67b2/doc-1.txt"
  python3 -I "$P/exec67b2/diffrule72.py" | tail -n 2
  sha256sum Cargo.lock
  find . -name '*.snap.new' -not -path './target/*' | wc -l
  ```

  Expected: `exit 0` and `0`; `exit 0` from `cargo fmt`, which prints
  nothing; each Clippy command `exit 0` and `0`; `cargo doc` `exit 0` and
  `0` (the Clippy job's step since 6.7a; `Options::target`'s doc holds its
  link-like words in backticks, spec §4); `diffrule: 1807a61c..the working
  tree: N files: ...` with the task's figures (the split's, each task
  giving them), then `diffrule: ok N files` (decision 31);
  `b21f30d1...  Cargo.lock`; `0`. Where a task runs `S` or changes dom's
  docs it also runs `NV ./target/debug/nova fmt --check std examples
  selfhost; echo "exit $?"`, as the Test job's step does (by hand, so
  through `NV`), which prints `exit 0` alone. A difference from an
  `Expected:` is fixed in the smallest way and recorded in the ledger as a
  ruling, with its cost if wrong; a failure outside a task's blocks is
  decision 27's.
- **The patches.** Each task's code is in patch blocks below, each marked
  `<!-- patch NAME -->` and fenced with four backticks, eight in all:
  `t1-tests`, `t1-code`; `t2-tests`; `t3-tests`, `t3-docs`; `t4-tests`,
  `t4-code`; `t5-records`. They are the split's commits, so apply them; do
  not retype them: `patch_block NAME`, which prints nothing. A blank line
  of a file's context is a line holding one space in a patch, as `git diff`
  writes it (3, 10, 1, 0, 10, 4, 6 and 14 in the eight blocks, in order):
  expected, not trailing whitespace an added line holds. No block ends a
  file without a final newline, and none holds a line of four backticks
  (dom's examples' fences are three). The non-ASCII characters the patches
  add are `§` (2, 1, 1, 6, 0, 5 and 3 in the first seven blocks, 24 in
  `t5-records`), `…` (one in `t3-tests`, three in `t5-records`), `—` and
  `–` (one each, `t5-records`) and the Thai of the user's decisions (105
  characters, `t5-records`, ADR 0072's quotes); `t3-docs`, dom's examples,
  adds none (`$P/split67b2/textchk.log`); no block holds a backslash-u
  escape (Global Constraints). A block that does not apply means the tree
  differs from the plan's: stop, and record why in the ledger.
- **The scripts.** Every script, and every commit's message, is written by
  a here-document at column 0, each in its own fenced block, into
  `$P/exec67b2/`: copy each block out by script, its line range checked at
  both ends, or run it as it stands; never retype it. Seven scripts:
  `diffrule72.py` (Task 0), `mutants72.py` (Task 4), `redate.sh`,
  `cites72.py`, `recchk72.py` and `thai72.py` (Task 5), and
  `netcut72.sh` (Task 6).
- **Each task** is test first (decision 17): Task 1 by its tests block, its
  build red (the field does not exist yet), then the code block and the
  pass; Task 2 green before and after, its red mutant 4 at Task 4, Step 8;
  Task 3 by its tests block, red on the floor, then dom's examples and the
  pass; Task 4 by its tests block, red in the units, `gate.rs` and
  `stability.rs`, then the code block and the pass; Task 5 by its records'
  checks. Tasks 1 to 4 then run the checks above.
- **GitHub, as it is now** (the main session's steps, decision 24). The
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
    'repos/{owner}/{repo}/actions/workflows/ci.yml/runs?branch=claude/loving-archimedes-frtf5q-67b2&event=pull_request'`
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
    runs for the head (CI's alone is expected, decision 23).
  - **Reading the logs.** The main session does not pull whole job logs
    into its own context. A read-only helper agent, given the run's id and
    its jobs' ids, fetches each job log a check needs with `gh api
    repos/{owner}/{repo}/actions/jobs/<job>/logs`, into
    `$P/exec67b2/ci/<job>.log`, and writes a summary,
    `$P/exec67b2/ci-<run>.txt`: each log's length; each job's conclusion;
    the `test result:` counts summed for each Test job's main `cargo test`
    step and, apart, its advisory `--ignored` step's; the `dom_docs`
    binary's `test result:` line and time on each system, and any failing
    example's lines; `gate.rs`', `stability.rs`' and `nova-doc`'s units'
    times on each system; each Clippy leg's two Clippy steps, the `cargo
    doc` step's `Documenting` and `Generated` lines, any `warning:` or
    `error:` line, and its time; the MSRV job's steps and its time; the
    Selfhost job's passed counts, `finished in` lines and the bootstrap's
    lines; the Playground job's printed figures (the module's size,
    `node.mjs`'s `type_error` line, the browser's runs); and the step lines
    Task 6's Expected names. It writes nothing to GitHub. A check that reads
    a log is made against that summary.
  - **Writes.** The pull request is opened with `gh api -X POST
    repos/{owner}/{repo}/pulls` (`-f title=... -f head=... -f base=main -F
    body=@<file>`), its body re-sent with `gh api -X PATCH
    repos/{owner}/{repo}/pulls/<n> -F body=@<file>`; its review threads and
    draft state are under `repos/{owner}/{repo}/pulls/<n>/ccr/`; a job
    GitHub cancelled with no runner is re-run, on the user's word, with `gh
    api -X POST repos/{owner}/{repo}/actions/runs/<run>/rerun-failed-jobs`;
    the merge is `gh api -X PUT repos/{owner}/{repo}/pulls/<n>/merge -f
    merge_method=rebase -f sha=<the head's 40 hex digits>` (Task 6). A
    write the proxy refuses (HTTP 403, "Write access to this GitHub API
    path is not permitted through this proxy") is a denial: the main
    session tells the user and does not retry it another way.

## Review Focus

The inputs most likely to bite, most likely first. Each has its check in
the task that owns it; mutants are decision 25's; line numbers are the last
commit's. The review (Task 6, Step 10; decision 28) is one fresh read-only
reviewer, **R** (R19), reading items 1 to 8; then one fix pass.

1. **Every example against dom's API and the page it lands on** (R19,
   spec §5's review): the eleven blocks of `std/dom/lib.nova`, the `//!`
   counter (`:12`) and the ten on items, `set_timeout` (`:205`),
   `set_interval` (`:231`), `fetch` (`:266`), `fetch_with` (`:285`),
   `create_element` (`:366`), `query_selector` (`:386`),
   `query_selector_all` (`:402`), `element_by_id` (`:418`),
   `Element.add_event_listener` (`:523`) and `Listener.remove` (`:561`),
   185 lines of comments in all (the spec estimated 120 to 180). For each:
   - **every item it uses** is imported by its block (`import dom` in the
     `//!` example, `import dom::{…}` naming each in the others, R10), and
     is called as its signature says (its parameters' types and order, its
     `self` or `mut self`, its return type);
   - **what it shows** is true of the item: each claim of its comments and
     of the item's `///` docs against the item's body and the `extern "js"`
     function it calls (`:45-104`, private), never beyond what dom's docs
     state (spec §3.5 "What an example must not claim"); `Timer.clear`
     before a timer runs, `Listener.remove` and a second `remove`,
     `Event.modified` and `prevent_default`, `fetch`'s `Ok` for a reply of
     any status and `Err` for none, `FetchInit::new()`'s defaults;
   - **it is the smallest** that shows its item and the rule it carries
     (`Option` from a lookup, `let mut` for `remove`, `async fn main` for
     `.await`, a record for state a closure changes), and uses no item it
     does not import;
   - **the page it lands on:** the rendered `std/dom/index.html` (Task 6,
     Step 8, `$P/exec67b2/site/target/doc/std/dom/index.html`), read once
     as text: each example under its item, highlighted as Nova; each
     signature's links relative, `Option` and `Result` to `core`'s page,
     the primitives to theirs; `dom` in the sidebar; the `//!` docs first.
   The tests hold that each example builds, not what it shows (spec §5's
   last paragraph). → the review (Task 6, Step 10) alone; `dom_docs` and
   its mutants for the build.
2. **dom's doc lines** (R19): the sentence the `//!` docs gain before the
   counter, "Each example here is a program, which `nova build --target
   wasm` builds." (`:9`), and the three lead-ins the spec did not draft, the
   prototype's: the counter's "This one is a counter: a button, and a line
   that counts its clicks." (`:10`), `fetch`'s "Awaiting it takes an `async
   fn`, here `main`." (`:264`) and `remove`'s "`remove` changes the
   listener, so a program holds it with `let mut`." (`:559`); the comments
   inside the blocks (the spec's amendment, item 11). → the review.
3. **The Rust against spec §3** (R): **the target,** `Options::target`
   (`crates/nova-driver/src/analyze.rs:63-67`, its doc's words in
   backticks for rustdoc), `analyze_program`'s three changes and no other:
   `options.target.std_modules()` (`:167-170`), `resolve_program_for`
   (`:193-194`) and, after `keep_the_entry_main`, the runtime for WASM and
   `lower_module_with` (`:228-238`), against `check_program_counted_for`
   (`crates/nova-driver/src/lib.rs:111-126`) and `FrontendContext::check`;
   the module's `//!` (`:4-5`); nova-lsp's two literals,
   `Target::Native` written out (`crates/nova-lsp/src/analysis.rs:41`,
   `crates/nova-lsp/src/checker.rs:175`; R3); **the site,**
   `std_analysis_for` (`crates/nova-doc/src/model.rs:378-396`, `tests` on
   for native alone, an error a `Failure`), `std_package` unchanged but for
   its call (`:295-300`), `std_site_package` (`:302-313`),
   `document_package` (`:264-268`, its own `std_analysis()` call removed)
   and `document_std` (`:353-354`), `wasm_only_modules` (`:1333-1349`, the
   rule of R4: in `WASM_STD_MODULES`, not in `STD_MODULES`, not in
   `STD_INTERNAL`; impls placed among its own modules, R7); **`ALL`**
   (`std/lib.rs:83-110`, `("dom", DOM)` at `:91`, R8), `DOM`'s and `ALL`'s
   docs, and the two tests' extras (spec §3.3); **the anchors,**
   `common::anchors`' lookup (`crates/nova-doc/tests/common/mod.rs:239-260`,
   R9, its new comment `:239-241`; `anchors`' doc `:161-162` unchanged)
   and `std_sources`' doc (`:148`, "std's documented modules,
   `nova_std::ALL`.", where it said "std's 17 modules."); **`dom_docs.rs`**
   (`crates/nova-cli/tests/dom_docs.rs`):
   the scan (`doc_line`, `:64`; `examples`, `:78`: runs by prefix, `////`
   not a doc line, the owner, the block's line), rules 1 and 2
   (`program`, `:124-139`: a plain `nova` block alone, no `@test` line),
   rule 3 (hidden lines, imports first, the `fn main` wrapper unless the
   block declares one), rules 4 and 5 (`build`, `:170-203`: the fixed
   names `nova-dom-docs-<k>`, `-home`, `-index` under the system's
   temporary directory, `NOVA_INDEX`, `NOVA_HOME`, `NO_COLOR` and
   `RUST_BACKTRACE` set, `\r\n` read as `\n`; success, empty stderr and
   `app.wasm`), the floor (`FLOOR`, `:20`), the threads and every failure
   collected (`:205-241`); **`doc_test.rs`' line** (`:447-449`, R13); the
   unit tests (`model.rs:1503-1564` and `:1566-1597`) and nova-driver's
   two (`crates/nova-driver/tests/analyze.rs:129-165`). The departures the
   amendment lists, each against its reason. → the units, the tests and
   their mutants; the review.
4. **The doubts the spec and the prototype left** (R):
   - **Mutant 7 is caught by no check** (spec §9 risk 5): `lower_module`
     kept for WASM leaves every test green; the prototype's probes found
     no diagnostic from three dom programs with it or without it. Read
     `analyze_program`'s MIR lines against `check_program_counted_for`'s
     order: `keep_the_entry_main`, then `runtime_impls` on the module and
     its definitions, then `lower_module_with(&module, &mir_options(..))`.
   - **Mutant 16 is caught by no check:** a build without `NOVA_INDEX`
     passes inside the cut (a loose file syncs nothing). Read `build`'s
     `Command` (`:179-186`): both variables set, no other process started.
   - **The doc tests' `FileDb`** (spec §9 risk 1): `std_package()` stays
     native, and `std_doc_tests` reads it alone; mutant 8 (dom merged
     there) fails by `nova test --doc --std`'s build, 14 E0092 each
     pointing into another std file, before R13's line is reached: that line
     is a backstop never seen red first (amendment item 3).
   - **The snapshot** (N6): 80 lines, the prototype's, written once by
     `INSTA_UPDATE=always` and identical to the research's projection
     from dom's source (amendment item 8): read it against dom's 67 items
     (eight records, four with `(private fields)`, the nine fields, the 20
     functions sorted, `fetch` and `fetch_with` `async`).
   → mutants 7, 8 and 16; the review.
5. **The anchors' lookup and `ALL`'s order** (N5, R8, R9; R): with dom in
   `ALL` between `crypto` and `fmt`, the old lookup put every method of
   http's `impl Response` on dom's page: nine missing anchors (amendment
   item 2), Task 2's red shown at Task 4, Step 8. A project's impl on
   another module's type keeps its anchors through the second lookup.
   → mutant 4.
6. **The cost** (spec §9 risk 7; R): the second std analysis in every
   `document_std` and `document_package`: `nova doc --std` 0.15 s more
   (251 to 401 ms), a project's `nova doc` too; `gate.rs` +0.23 s, the
   model's units +1.08 s, `stability.rs` +0.20 s here (medians, amendment
   item 1);
   unmeasured on Windows and macOS. → Task 6, Step 13; the ledger.
7. **What differs by system** (spec §4, §9; R): only Linux ran here. On
   Windows and macOS `dom_docs` reads `std/dom/lib.nova` with `\r\n` as
   `\n`, builds each example in the system's temporary directory and
   finds `out/app.wasm` by `Path::join`; `nova build --target wasm` on a
   loose file there, which `wasm_tests.rs` already runs on three systems
   (`a_single_file_gets_the_generated_page_and_a_manifest`,
   `crates/nova-cli/tests/wasm_tests.rs:686` at `2e754929`); 6.7b's
   `errors.rs` runs `nova check --target wasm` for its `target=wasm`
   examples (`crates/nova-cli/tests/errors.rs:551`), not a build. Its time
   there is unmeasured (0.35 s threaded here). None of the four new tests is limited to a
   system. → the Test jobs on this pull request; what they report goes to
   the user (Task 6, Step 13; decision 33).
8. **The records** (spec §8; R): ADR 0072 (362 lines; the spec estimated
   150 to 300) against spec §8's list; the user's words quoted in Thai,
   byte for byte (`thai72.py`); each own date the commit's, history kept
   (`redate.sh`); this plan's path in ADR 0072's Status and References;
   `main`'s commits alone (`2e754929`, `4fe11d55`); no CI run named; the
   figures the prototype's; ADR 0072's three citations as the main session
   fixed them (decision 10); the two READMEs rewritten in place (R15);
   `docs/stability.md` unchanged (R16); the CHANGELOG's bullet under
   Added. → Task 5's checks; the review.
9. **CI green with the Expected counts** (decision 23): the Test jobs at
   `main`'s counts plus four and one result line more, `dom_docs` on three
   systems and its time, the Clippy legs' `cargo doc` step on
   `Options::target`'s doc, the Playground job's module a little larger;
   no other workflow. → Task 6, Step 13; a difference goes to the user.
10. **The user's parts and the merge, each on the user's word:** how to
    execute, what Windows and macOS report, a rerun, the push and the pull
    request, the merge. → the step before Task 0; Task 6.

## Decisions

The user's first (1 to 8), quoted as given. Each is the name of the option
the user chose, which ends "(แนะนำ)", "recommended", the option the
question recommended, but the answer on the spec, the user's own words,
typed. The text after each quote says what was chosen, as the spec's §11
has them. 6.7b2 began on 2026-12-23 with the user's
"เริ่ม 6.7b2 (std/dom) ต่อได้เลย" ("go on with 6.7b2, `std/dom`"), after
6.7b's gate. Then the main session's rulings and checks on the prototype
and the split (9 to 14), then the plan's (15 to 35), each departure from
the spec or from the model plan (6.7b's) marked **(differs)**.

1. **M1** (2026-12-20, 6.7b's brainstorm, recorded in ADR 0071),
   "แยก std/dom เป็น 6.7b2 (แนะนำ)": `std/dom` in std's documentation is
   its own pull request, 6.7b2, after 6.7b and before 6.7c (spec §1).
2. **N1** (2026-12-23, 6.7b2's brainstorm), "วิเคราะห์ std แบบ WASM เพิ่ม (แนะนำ)":
   `nova_driver::Options` gains a target; nova-doc analyses std a second
   time for WASM and merges the WASM-only module, `dom`, into std's site,
   with typed signatures linked to native std's pages (spec §3.1, §3.2;
   Tasks 1 and 4).
3. **N2,** "block nova ธรรมดา + test เฉพาะ (แนะนำ)": dom's examples are plain
   ` ```nova ` blocks, no new syntax; `dom` stays out of the native doc
   tests; a nova-cli test takes every block of dom's docs, wraps it in `fn
   main() { … }` unless it declares `main`, and builds it for WASM,
   requiring no diagnostic (spec §3.5, §3.6; Task 3).
4. **N3,** "build เต็ม (แนะนำ)": the test runs `nova build --target wasm`,
   not `nova check` (spec §3.6; Task 3).
5. **N4,** "module + 8–12 item หลัก (แนะนำ)": one example in dom's `//!`
   docs and about 8 to 12 on its main items, ten (spec §3.5; Task 3).
6. **N5,** "ใส่ + แก้ test helper (แนะนำ)": `dom` joins `nova_std::ALL`, so
   `std_is_documented`, `every_std_module_has_an_example` and `gate.rs`'s
   pages and anchors hold it; `common::anchors` keeps dom's `Response` and
   http's on their own pages; dom's examples stay out of the native doc
   tests (spec §3.3, §3.4; Tasks 2 and 4).
7. **N6,** "เพิ่ม snapshot (แนะนำ)": `stability__std_dom.snap` from the
   site's outline (spec §3.7; Task 4).
8. **The spec,** "อนุมัติครับ" (2026-12-23): approved with R1 to R20, as
   drafted (`1807a61c`). The main session had read the draft's §3.1 to
   §3.5 and given its defaults on the draft's five questions (R15, the
   READMEs rewritten in place; the spec's length; R11, a new test binary;
   R2, the WASM runtime kept in `analyze_program`, the prototype to see
   whether a test can show it; the ADR's slug); the user approved R1 to R20
   as drafted.
9. **The records' own dates** (the main session, 6.5b's ruling (a) of
   2026-12-12, as 6.7b's decision 15 applied it): each record's own date is
   the placeholder `2026-12-..` in the split, written by `redate.sh` as the
   day of the commit that writes it; history keeps its days. The split
   agent's forward commit on the prototype, `1d1af2c1`, set the nine places
   (decision 18), its `redate.sh` (6.7b's, adapted: nine places in eight
   files, five lines of history, base `1807a61c`) checking `ok 9 places, 5
   history`.
10. **ADR 0072's three citations, and the re-cut** (the main session,
    2026-12-23): `cites72.py` failed on the split's first `t5-records`
    (`dd01e9d3`), `cites: FAILED (3)`: ADR 0072 cited ADR 0047's
    `:169-184` twice, whose line 169 is blank (the section is `:170-184`),
    and `docs/stability.md:65-66` for the Rust crates' item, which is
    `:66-67`. The main session fixed them on the prototype (`d7d7a3b0`),
    cut `t5-records` again (`4008dbce`, its tree `a5d72591`, the
    prototype's; the old patch kept as `t5-records.dd01e9d3.patch.old`;
    `SHA256SUMS.txt` eight `OK`) and brought `cites72.py`'s rows up to date:
    `cites: ok 17, paths 24`, `recchk: ok`, `thai: ok 8`, `redate: ok 9
    places, 5 history`, `diffrule: ok 23 files`. The spec cites the same
    two ranges itself: the amendment's item 9.
11. **The prototype, accepted** (the main session's checks, 2026-12-23,
    against its logs): the tree clean, no local path or model identifier in
    added lines; the five commits and their figures (Checked); the mutants
    as the spec, 7 and 16 uncaught as it allows; `dom_docs` green inside a
    proven network cut; its departures (the amendment's items 1 to 8 and
    11 to 13).
12. **The split, accepted** (the main session, 2026-12-23): eight commits,
    each tree its stage's, the tip's the prototype's; `SHA256SUMS.txt`
    eight `OK`; the reds and greens of each block as expected (Checked);
    the cut as the brief's table, no departure needed.
13. **The slips, owned** (the record, 2026-12-23), none touching the
    repository or the evidence:
    - **The research:** `nova --help` run twice without the env file (the
      help's output alone; nothing synced).
    - **The prototype:** a baseline test call issued with the tool's
      default timeout, moved to the background after 120 s and let finish
      green; and a disk reading of 5,344 MiB before `SH`, under both
      floors, which the agent did not stop on: the suite's temporary files,
      7,538 MiB after `cleantmp`. Hence this plan's rules: every tool call
      sets its own timeout (Conventions), and `dfchk` empties the temporary
      directory first and stops the line under its floor (decision 22).
    - **The split:** two `python3 -I` script writes without the env file
      (no build).
    - **This plan's draft:** read-only `git status` and `git rev-parse`
      beyond the brief's commands; a `work/` directory of its own under
      `$P/plan67b2/`; `release-notes.sh` run on copies read by `git show`;
      two edit helpers that failed, nothing written.
    - **This plan's third part** (the replay's figures filled in): helper
      files in `$P/plan67b2/work/`; a `fill.py` run that stopped on its own
      check before writing anything.
    - **This plan's first fix pass:** its check files (the extracted
      scripts, their compiled copies and the filled env file) written to
      `$P/fix67b2-1/chk/`, outside `$P/plan67b2/`.
    - **This plan's second fact-check:** a read-only `grep` whose pattern
      held `rm`; and the repository owner's login seen in a tool's output,
      not repeated anywhere.
    - **The main session:** the third part's first dispatch pointed at a
      brief whose write had failed, holding 6.7b's commits and findings;
      that agent stopped at once by the main session, nothing written (the
      draft and the amendment byte-equal to their copies before it).
14. **The disk, freed** (the main session, 2026-12-23): finished phases'
    leftover test directories removed by their literal paths
    (`proto65b/tmp`, `proto66/tmp`, `proto67/tmp`, `proto67b/tmp` under
    `$P`): 7,301 MiB free before, 12,861 after.
15. **One task a cut item, one commit a task** (spec §7, items 3 to 7):
    Tasks 1 to 5, each committed once, after its blocks, with spec §7's
    subject: Task 1 `feat: nova_driver's Options name a target`; Task 2
    `test: common::anchors finds an impl's type on its own page first`;
    Task 3 `docs: std/dom's examples, built for WASM by a test`; Task 4
    `feat: std/dom on std's site`; Task 5 `docs: ADR 0072, the READMEs, and
    the notes for 6.7b2`. Items 1 and 2 are the spec's commit and this
    plan's, item 8 the review's fixes, `6.7b2: the review's fixes` (Task 6).
    Tasks 1, 3 and 4 are a tests block and a code or docs block, committed
    together after both: at Task 1's tests block alone the workspace's
    tests do not build (the field does not exist yet), and at Task 3's and
    Task 4's the tests are red, so a commit there would break §7's rule
    that each commit leaves the tests passing; Tasks 2 and 5 one block each.
16. **The split** (6.7b's decision 23) is of the fixed tip's tree
    (`d7d7a3b0`, `a5d72591`) against `1807a61c`, not a replay of the
    prototype's history, in stages built as detached commits
    (`$P/split67b2/stages.txt`, `build_stages.sh`), each patch the diff
    between two stages, whole files from the tip but `model.rs` at
    `t4-tests` (hunks 7 and 8 of `1807a61c..tip`, `hunks.py`: `"dom"` in
    `std_is_one_package_of_modules_primitives_and_builtins`' list and the
    new unit test), the rest of `model.rs` in `t4-code`. `common/mod.rs`
    whole in `t2-tests`, its "std's 17 modules" line among it. The patches,
    lines, files, added and removed: `t1-tests` 58, 1, +39, -1; `t1-code`
    111, 3, +23, -6; `t2-tests` 37, 1, +10, -2; `t3-tests` 261, 2, +244,
    -0; `t3-docs` 258, 1, +185, -0; `t4-tests` 216, 4, +127, -11;
    `t4-code` 105, 1, +41, -9; `t5-records` 556, 11, +428, -5: 1,602
    lines; as commits 1,097 added and 34 removed, the tip's net diff, 23
    files. The split's check (`$P/split67b2/textchk.log`): no added line
    holds a CR, a NUL, trailing whitespace, a backslash-u escape, a local
    path, a `proto/` or `split/` commit, an email or a model identifier; no
    `\ No newline` marker.
17. **Test first, and where a test cannot fail first** **(differs: spec §5
    asks that each test be seen to fail before its code, or a mutant show
    its red):**
    - **A compile error first, where the field does not exist yet:** Task
      1's two tests name `target` (E0560, twice). Their runtime reds are
      mutants 6 (caught) and 7 (uncaught, decision 25).
    - **Task 2, green before and after** (spec §5 item 2): on 22 modules no
      two std types share a name, so the lookup changes no anchor; its red
      is mutant 4, once dom is in `ALL`, which this plan runs at Task 4,
      Step 8, the moment it can show, by the same script Task 6 runs
      **(differs from the split,** which showed it by a throwaway at
      `5e92324a`, the hunk reversed: both `gate.rs` tests "9 missing:").
    - **Task 3, red on the floor:** `dom_docs` on today's file, no block
      (rule 6); `doc_test.rs`' new line green before and after (native `nova
      test --doc --std` never holds dom), its red mutant 8, where the build
      fails first (amendment item 3).
    - **Task 4, red in the units, `gate.rs` and `stability.rs`:** with
      `ALL` holding dom and the snapshot present, before the site merges
      dom: the model's two units, `gate.rs`' two ("67 missing:"), and
      `stability.rs`' std test, whose red is the snapshot **belonging to no
      page** **(differs from spec §5 item 5,** "red before it is written (a
      page with none)": the file comes whole in the tests block, the
      prototype's, so its red is the other half of `assert_all`; amendment
      item 8). **Green before their code, and why:** `std_docs.rs`' two
      (dom's docs and example since Task 3) and `nova-std`'s two (`ALL` and
      the embedded list move together in the block).
    - **Task 5** by its checks (decision 19).
18. **The records' days** (decision 9): the split carries the placeholder
    `2026-12-..` in the nine own dates: ADR 0072's Status
    (`docs/adr/0072-the-dom-module-in-std-s-documentation.md:5`); the plan's
    6.7b2 note (`docs/phase-6-plan.md:901`); the master spec's
    (`nova-spec/00-MASTER-SPEC.md:1074`); ADR 0047's
    (`docs/adr/0047-phase-4-boundary.md:186`), 0062's
    (`docs/adr/0062-phase-6-scope.md:174`), 0064's two (under its
    snapshots, `docs/adr/0064-the-stability-promise.md:436`, and under its
    6.7 list, `:667`), 0070's (`docs/adr/0070-rust-docs-and-6-7-in-three.md:103`)
    and 0071's (`docs/adr/0071-the-error-index-and-its-link.md:109`).
    `redate.sh`, written in Task 5, writes the commit's day there, checks
    each by its words, and leaves the five lines of history as they are:
    ADR 0072's spec approval (`:7`, 2026-12-23), the prototype's measures
    (`:17`, 2026-12-23), 6.7b's brainstorm (`:24`, 2026-12-20) and 6.7b2's
    (`:28`, 2026-12-23); and the plan note's prototype measures (`:922`,
    2026-12-23). File names that hold a day (the spec's and this plan's,
    `2026-12-23-phase-...`) are names. On 2026-12-23 history and an own day
    could be one: only the words tell them apart. A day that turns between
    `redate.sh` and the task's checks shows as `redate: FAILED` on the new
    day, and `redate.sh` runs again first; a commit that falls on a later
    day than its `redate.sh` takes its own day, which an amend keeps, by
    `redate.sh` again, and is amended before Task 6, `git status --short`
    empty after. The CHANGELOG's entry and the two READMEs carry no day.
    The split's `redate.sh` is this plan's, byte for byte.
19. **What Task 5 runs:** no build or test reads `docs/adr/*`, the Phase 6
    plan, the master spec, `CHANGELOG.md` or the two READMEs' changed lines
    (the tests that read the READMEs, `release_manifests`, `security`,
    `project` and `install_scripts`, ran green on them in the prototype),
    so **Task 5 runs no suite** (6.7b's decision 28): its checks are
    `redate.sh`, the records' citations (`cites72.py`), the records' rule
    (`recchk72.py`), the Thai quotes against the spec's §11 and the main
    session's record (`thai72.py`, `RECORD` the record), the file rule, and
    `release-notes.sh`, whose 0.5.0 output does not change. Task 6's suite
    at the last commit holds it. **(differs from the split,** which ran
    `S` and `SH` at `dd01e9d3`: `3026 1 9 121` and 73 passed, 3 ignored.)
20. **The toolchains:** both Clippy commands, `cargo doc` with warnings
    denied and the checks on the local stable (1.97.0) at each of Tasks 1
    to 4, as CI writes them with `--workspace` added. The Playground job's
    wasm32 Clippy, the playground built for wasm32 with its profile, its
    page by `tools/playground/build.mjs` without `--wasm-opt` (binaryen is
    not here, and nothing is installed), and `node tests/playground/node.mjs`
    on it, at Task 6, as the prototype and the split ran them: WASM's std,
    dom's new comments with it, is embedded in the compiler the playground
    builds. Rust 1.78's `cargo check --locked --workspace --offline` under
    `RUSTUP_TOOLCHAIN=1.78` and `RUSTFLAGS="-D warnings"` once, at the last
    commit, its own target directory `$P/exec67b2/msrv-target`, removed
    after; if 1.78 cannot read the index offline, the executor stops that
    line, records it, and CI's MSRV job settles it; no step goes online.
    Task 0 checks that `1.78.0` is not there, that `RUSTUP_AUTO_INSTALL` is
    `0`, and that `unshare -rn` runs.
21. **This plan's commit and its day:** the file
    `docs/superpowers/plans/2026-12-23-phase-6-7b2-std-dom.md`, the name
    ADR 0072 gives it (spec R1); its text `$P/plan67b2/plan-inlined.md`,
    the draft with its eight patch blocks inlined, which the main session
    writes and checks before that step (each block taken back out by the
    env file's `block`, byte for byte its patch); the spec's amendment
    appended in the same commit, headed `## Amendment (DAY)`, DAY the
    commit's UTC day, set by `sed` at the commit from the draft's `##
    Amendment (2026-12-..)` and checked (the step before Task 0); its items
    hold no day that a later step would make false. Its subject is spec
    §7's item 2: `Plan Phase 6.7b2: std/dom in std's documentation, and the
    spec's dated amendment`.
22. **The disk** **(differs from 6.7b's `dfchk`,** which logged and printed
    a reading and left the stop to the reader): 6.5a's floors, a reading of
    at least 6,451 MiB everywhere and 9,000 before `S`'s third run, kept so
    that a smaller disk stops in time; `dfchk` now empties the temporary
    directory before it reads, and returns 1 under its floor, each guarded
    command chained after it with `&&` (Conventions), so the prototype's
    slip, a low reading read past and `SH` run anyway (decision 13), cannot
    happen by a line. **A `stop` from `dfchk` stops the task:** the reading
    goes in the ledger, nothing more runs, and the main session asks the
    user; under 9,000 before the third run, `msrv-target` is removed first
    if it is there and the check made again. The stale artifacts in
    `target/debug/deps` are left (Global Constraints). The split read
    12,855 MiB at its lowest; Task 0 reads the disk before anything else.
    **Every place that empties `TMPDIR` refuses unless it is the
    executor's own, `$P/exec67b2/tmp`** (fact-check 1): `cleantmp`, before
    its `find`, printing `cleantmp: TMPDIR is not the executor's: stop` and
    returning 1, and `dfchk` returning 1 with it; `netcut72.sh`, before its
    proof, and its `--inside` part again before its first `find`, each
    exiting 1; `mutants72.py`'s `tmp_clean()`, stopping the script unless
    the `realpath`s of `$TMPDIR` and `$P/exec67b2/tmp` are equal. Without
    the guards, a run in a shell whose `TMPDIR` is `/tmp` (a shell without
    the env file may have it so) would have emptied `/tmp` (Global
    Constraints, the plan's removals).
23. **The new tests, counted, and CI's Expected:** four in the workspace,
    the spec's count: in nova-driver's `tests/analyze.rs`
    `a_target_s_std_is_the_one_analysed` and `a_wasm_analysis_lowers_mir`
    (Task 1); in nova-doc's units
    `a_wasm_only_module_is_on_the_site_and_not_in_the_doc_tests` (Task 4);
    and in the new `dom_docs.rs`, one more result line,
    `every_example_in_dom_s_docs_builds_for_wasm` (Task 3). So `S` goes
    from `3022 1 9 120` at Task 0 to `3024 1 9 120` at Task 1 and `3026 1 9
    121` from Task 4 on (Task 3's `dom_docs` and the unit counted in Task
    4's run). **None is limited to a system:** no `cfg(unix)`,
    `cfg(windows)`, `cfg(target_os)` or `#[ignore]` on any of them, and no
    file-level gate in their files (`model.rs`' units are under
    `#[cfg(test)]` alone); no Node. **The workflows on this pull request:**
    `ci.yml` alone, as spec §4 says: no path of `release.yml`'s pull
    request list (`.github/workflows/release.yml:15-27`) changes, and
    `advisories.yml` does not run (no `Cargo.lock` or `deny.toml` change).
    CI from `main`'s run at `2e754929` (run 51000583455, 21 jobs, all
    green after its re-runs: Test `3023/0/9`, `3020/0/9` and `2994/0/9`
    on Linux, macOS and Windows, 120 result lines each; the `errors` binary
    6.92, 5.99 and 10.81 s; the advisory `--ignored` step's macOS three
    known GC and task-root failures; Clippy's `cargo doc` step 9.64, 16.07
    and 16.72 s on Linux, macOS and Windows; MSRV about 63 s; the bootstrap
    S1 == S2 == S3 7,792,288 bytes):
    - **21 jobs, all green.** Test `3027/0/9`, `3024/0/9` and `2998/0/9`,
      121 result lines each (the IPv6 test passes there), the `dom_docs`
      binary's `1 passed` on each, its time read from each log (0.35 s
      threaded here, unmeasured there); the advisory step as on `main`.
      **Clippy,** three legs: both Clippy runs clean on the new code and
      tests, the `cargo doc` step clean on `Options::target`'s doc and the
      new functions' docs. **MSRV (1.78):** clean, about `main`'s 63 s.
      **Selfhost:** as on `main` (N reads the new lines as comments; no case
      added); the bootstrap's sizes unchanged. **Playground:** the compiler
      built for wasm32 embeds WASM's std with dom's new comments, its
      module about 2.5 KB larger gzipped (2,457 bytes here without
      `wasm-opt`), within ADR 0063's 5,000,000 bytes; `node.mjs` and the
      browser run as on `main`. **Browser, Installed nova, Packaged nova,
      Rustfmt, Dependencies, VS Code extension:** as on `main`.
    - **What goes to the user:** an example that does not build on Windows
      or macOS (decision 33); `dom_docs`', `gate.rs`' and `stability.rs`'
      times there; a workflow other than CI on the head; any other
      difference from the figures above; a job GitHub cancels with no
      runner, its rerun on the user's word (6.7b's #168 and `main` after it
      each lost a macOS job so). `main`'s ruleset is strict, the branch up
      to date with `main`: if `main` moves before the merge, the user
      decides (Task 6, Step 14).
24. **GitHub, as it is now:** the main session does every push and GitHub
    action, `gh api` REST only (GraphQL and the porcelain refused): review
    threads and draft state under `repos/{owner}/{repo}/pulls/{n}/ccr/`;
    CI's runs and jobs by the actions endpoints and
    `commits/{sha}/check-runs`; a job's log by a read-only helper into
    `$P/exec67b2/ci/`; the merge by `gh api -X PUT .../pulls/<n>/merge` with
    `merge_method=rebase` and the full head, after checking `main` has not
    moved; `subscribe_pr_activity` and `send_later` for waiting; a proxy
    403 on a write a denial, told to the user, never worked around. The
    server rewrote a pull request body's last lines on #161, #167 and
    #168, and every `#![` as `#[` on #161 only (#167's and #168's bodies
    held none): this body holds no `#![`, its last lines are
    expected to come back rewritten, and the body is sent once as Task 6
    gives it, re-sent once if it came back changed, read back, and the user
    told what it says; no loop.
25. **The mutants and the network cut:** `mutants72.py`, the prototype's
    twenty entries, adapted (its output under `$P/exec67b2/mut`, its cargo
    selections this plan's: `--workspace --test NAME`, or `-p nova-doc
    --lib` and `-p nova-std --lib`): the spec's 1 to 15, its 9 and 12 in two
    forms each, and the prototype's three probes, 2b, 7p and 7c, kept
    because ADR 0072 §10 records what they showed; each a throwaway edit,
    the tree clean after each, each run under a time limit of 590 s.
    Written at Task 4, whose committed tree is the first to hold every file
    it edits, where its mutant 4 is Task 2's red (decision 17); run whole
    at the last commit (Task 6). By kind, each with what the prototype saw:
    - **The examples:** 1 `create_element(3)` (`dom_docs`, its line
      `:366`, its owner and E0010); 2 the block in an `@test` function, `fn
      main() {}` beside it (rule 2); 2b, a probe, rule 2 dropped with 1's
      error inside: `dom_docs` green, the rule's reason; 5
      `dom::create_element` (E0900); 10 `import dom` dropped from the `//!`
      example (`(the module)`, E0001); 11 `let listener` (`(pub fn
      remove)`, E0060); 12a a `nova,ignore` block and 12b a
      `nova,fixed,target=wasm` one (rule 1); 13 the scan's `///` skipped
      (the floor, "1 example(s) in its `//!` docs and 0 on its items").
    - **The site:** 3 `document_std` back to `std_package()` (`gate.rs`, 67
      missing; both model units; `stability.rs`, the snapshot belonging to
      no page); 6 the target ignored by `analyze_program`'s std and resolver
      (nova-driver's first test, E0092 on WASM; the units; `gate.rs`;
      `stability.rs`); 8 dom merged into `std_package()` (`doc_test.rs`'
      std test, by `nova test --doc --std` failing with 14 E0092 in other
      std files).
    - **The anchors:** 4 the lookup reverted (`gate.rs`' std test, http's
      nine `Response` methods missing on dom's page).
    - **The snapshot:** 9a `body()`'s signature edited and 9b the file
      deleted (`stability.rs`, `["std_dom"]`).
    - **`ALL`:** 14 dom dropped (`every_std_module_is_embedded`); 15 the
      `//!` example removed (`every_std_module_has_an_example`).
    - **Uncaught, as the spec allows:** 7, MIR's target ignored
      (`lower_module` kept): nova-driver's tests green; 7p, a probe, a test
      added that analyses three dom programs for WASM with MIR under the
      mutant, and 7c, its control without it: no diagnostic either way.
    The prototype ran all twenty as expected, 0.3 to 15.8 s each
    (`$P/proto67b2/p1/mutants.txt`): sixteen `caught, as expected`, one
    `uncaught, as the spec allows`, three `probe: as tried`. **Mutant 16**
    (`dom_docs`' build without `NOVA_INDEX`) and **`dom_docs` with the
    network cut** are `netcut72.sh`'s (spec §6 item 10): 6.7b's
    `netcut.sh`, adapted: `unshare -rn`, the namespace proven (its
    interfaces `lo` alone, and a connect to 192.0.2.1:443 and one to
    127.0.0.1:443, the loopback where a session's HTTPS proxy listens, each
    failing at once), first in a namespace of its own before anything else
    runs but the check that `TMPDIR` is the executor's (decision 22), the
    script exiting 1 there, nothing built and nothing edited, and
    again first inside the one where the binaries run; the committed binary
    inside it green; mutant 16's binary inside it, `NOVA_INDEX` unset, which
    the spec expects to pass, uncaught (a loose file's build syncs nothing
    either way). **The script exits 0 only when all of that holds:** inside,
    a `dom_docs-final` that does not exit 0 with its one test passed exits
    1 before mutant 16 runs; a mutant 16 that fails, or prints a line saying
    the network is unreachable, exits 1, since a build that reached for an
    index would be a finding; outside, any status but 0 from the namespace
    exits 1. Mutant 16 never runs with the network up **(differs from the
    prototype's `netcut72.sh`,** which sourced the prototype's env file and
    recorded mutant 16's outcome whatever it was).
26. **What no test holds, and what is left to CI:** whether an example or
    a doc line is true of dom (the review's, R19); mutants 7 and 16, each
    named uncaught in ADR 0072 (the review's); Windows' and macOS' builds of
    the examples and their times; the MSRV job's wasm32 check under 1.78;
    the Playground job's `wasm-opt` build and its pinned Playwright; how a
    browser draws the dom page, which no test runs; the site's deploy
    (6.8's).
27. **A failure outside a block:** a failure of any test outside the
    task's blocks, the IPv6 test aside (6.6's decision 86): that run of `S`
    once more; then the test alone five times, `S --lib -- <name> --exact`
    for a library's test or `S --test <target> -- <name> --exact` for an
    integration test's, each logged; passing each time, it goes in the
    ledger as a flake (6.5b's TLS tickets test flaked once so under load),
    and the task goes on; failing again, stop for the main session. No code
    changes for it.
28. **The review and its fixes** (R19): the records come before the review
    (spec §7), so one fresh read-only reviewer, R, reads the branch's diff
    from `1807a61c`, the spec with its amendment, this plan and the
    records, the Review Focus first: every example and changed doc line of
    `std/dom/lib.nova` against dom's code, the rendered dom page once, the
    Rust against §3, the records against §8 (Review Focus 1 to 8). The
    rendered page is the one Task 6, Step 8 writes, `nova doc --std` at
    the last commit through `NV`, so the reviewer reads files alone. No
    reviewer runs cargo or a test: `dom_docs`' result is read from Step
    2's log; a `nova` run, if the reviewer wants one, goes through `NV` with
    `NVTAG=R` (Task 6, Step 10). Then one fix pass. A fix is test first
    where a test can show it (an example's text by `dom_docs`, red first on
    the old text where the finding says the example is wrong; a rule by a
    mutant); a fix that changes what a record says, or moves a line one
    cites, brings it and `cites72.py`'s rows up to date in the same commit,
    `6.7b2: the review's fixes`, each keeping the day Task 5 gave it; a fix
    that adds a dated line adds its row to `redate.sh`'s history. If the
    reviewer's report file is refused, its final message carries the
    report.
29. **The pull request:** its title spec §7's, "Phase 6.7b2: `std/dom` in
    std's documentation"; not a draft (R18); its body as 6.7b's (Summary,
    Changes, Testing, Stability, Phase Gate Criteria), from the ledger,
    naming the spec with its amendment's day, this plan and ADR 0072, no
    local path, no person (the user is "the maintainer"), no model
    identifier outside its last three lines, no `#![`; it says what this
    pull request's CI shows first (decision 26); it ends as Task 6 gives
    it; sent once, re-sent once if the server changed it, read back
    (decision 24).
30. **The merge:** by rebase, on the user's word, pinned to the head's full
    40 hex digits, after `git fetch origin main` shows `main` at
    `2e754929`, the spec commit's parent; if it moved, stop and ask the
    user (`main`'s ruleset asks for the branch up to date). Never
    auto-merge. `main`'s new hashes go in the ledger; Task 7 follows.
31. **What this plan leaves out of 6.7b's, and what it adds**
    **(differs from 6.7b's plan):** no `invred.sh` (6.7b's pages tasks had
    an inventory whose red each block showed; 6.7b2 has none), no
    rehearsal across a turned day of its own (the turned-day commands are
    6.7b's, which its rehearsal ran: the plan's heading and Task 5's
    records), no three-reviewer split (R19: one reader holds the docs'
    185 lines and the Rust), no `--build` step for the mutants (none needs
    a binary of another commit), no Release workflow run (no path of its
    pull request list changes); **the file rule** `diffrule72.py`, 23
    files (6.7b's `diffrule71.py`, its copy adapted); **it adds** `dfchk`'s
    stop (decision 22), the timeout on every tool call (Conventions),
    mutant 4 at Task 4 as Task 2's red (decision 17), and std's site written
    once at the last commit for the review (Task 6, Step 8). What stays is
    6.7b's form: the env file with `NV`, the ledger, `S` in three runs and
    `SH`, the checks at each task, the records' scripts, the mutants at the
    last commit, the network cut proven first, the review, the user's word
    for the push and the merge.
32. **The gate** (spec §12), after `main`'s CI and the checks on `main`
    (Task 7), for the user, item by item, from the ledger: merged by rebase
    on their word, CI green on the pull request and on `main`'s merged
    commit; the plan's gate item 3, its 6.7b2 part
    (`docs/phase-6-plan.md:54-55`): std's documentation tests cover every
    public module, `std/dom` included: dom in `nova_std::ALL`, its `//!`
    docs and its 67 items' docs held by `std_is_documented`, its `//!`
    example by `every_std_module_has_an_example`, its page, its 67 anchors
    and its links by `gate.rs`' two tests, every example built for WASM by
    `every_example_in_dom_s_docs_builds_for_wasm`, and its signatures by
    `stability__std_dom.snap`; what the decisions add: `Options.target`,
    held by nova-driver's two tests (N1); dom out of the native doc tests,
    held by `doc_test.rs` and the model's unit (N2); a full build, not a
    check (N3); the module example and ten item examples (N4); the anchors'
    lookup by page (N5); the snapshot (N6); every example and doc line read
    against dom's code by the fresh review (R19); CI green on three systems
    (Test, Clippy with rustdoc, Selfhost, Installed nova; Playground and
    Browser; MSRV 1.78; fmt and the package gate; the differential, and
    the bootstrap, S1 == S2 == S3); ADR 0072 and §3.8's notes merged, the
    READMEs saying dom is on the site. Gate item 3's other parts: 6.7a's
    and 6.7b's are done; the references' doc tests are 6.7c's; the book's
    and gate item 4's site with `std/dom` are 6.8's. Then 6.7c waits for
    the user's word.
33. **A failure Windows or macOS finds** (spec §4): those legs first run on
    this pull request's CI, after the review's fixes are pushed (no draft,
    R18). An example that does not build there, or builds with a
    diagnostic, is reported to the user with the job's lines; a fix waits
    for their word and comes in a forward commit (Task 6, Step 13)
    **(differs from R17,** whose cut is eight commits: such a commit is a
    ninth, after the review's fixes), the
    example narrowed, never a system gate on the test; the records brought
    up to date in the same commit if they state the figure (ADR 0072 §9
    says its figures are local and that CI's come with the pull request, so
    CI's times go to the ledger and the gate's report, not into the ADR).
34. **The replay** (6.7b's decision 26): before execution, this plan's own
    text, its patches inlined, is followed step by step on a local branch
    from `1807a61c`, `replay/6-7b2`, in place of this plan's branch, by
    the main session or an agent it names, from the step before Task 0 to
    Task 6, Step 9, every red, green and figure as the tasks give them,
    each step's figures written into its Expected ("The replay printed");
    the user's question of the step before Task 0 reached and not asked.
    What it finds is this plan's text, each point fixed here and named.
    The replay ran on 2026-12-23 (UTC), on this plan's text as
    `d858116c` committed it (`$P/plan67b2/plan-inlined.pre-fill.md`,
    byte for byte), its records in `$P/plan67b2/replay/` (the ledger, the
    env file and `exec67b2/`) and `$P/plan67b2/replaylogs/`: the plan's commit
    `d858116c` (07:04:07 UTC, ` 2 files changed, 5637 insertions(+)`) and
    Tasks 1 to 5, `1dac2869`, `ce21fe42`, `61847fa9`, `04ae0b3d` and
    `a529b9a5` (07:42:48 UTC), all that day, no amend needed; the user's
    question reached and not asked, the subagent-driven default taken;
    Tasks 1 to 4's trees their split commits' outside `docs/superpowers`,
    Task 5's `4008dbce`'s but for the nine dated lines, 2026-12-23; every
    red, green, count and check as the tasks give them, to Task 6, Step 9,
    each step's figures in its Expected; the lowest disk reading 12,562
    MiB (Task 6, Step 6). Fix pass 1's `TMPDIR` guards (decision 22:
    `cleantmp`'s, `netcut72.sh`'s and `mutants72.py`'s) were added after
    the replay and have never run: the replay ran the text before them,
    and each prints nothing and changes nothing when `TMPDIR` is the
    executor's, as the env file sets it (Task 0, Step 1 checks
    `cleantmp`'s refusal once).
    - **The turned-day check** (the main session's ruling on this plan's
      draft, 2026-12-23: no rehearsal of its own, since the step before
      Task 0's turned-day commands are 6.7b's, which its rehearsal ran,
      but Task 5's days checked across a turned day): before the replay,
      the same day, no build, in a detached worktree of `1807a61c` under
      `$P/plan67b2/turnday/` (removed after by `git worktree remove`):
      Tasks 1 to 4's blocks applied by `patch_block`, each `cmp`-equal to
      its patch, four throwaway commits, the tree `5e92324a`'s
      (`$P/plan67b2/turnday-setup.log`); then Task 5, Steps 2 to 5, as
      written, twice. Dated and committed on 2026-12-23
      (`turnday-run1.log`): `redate: ok 9 places, 5 history`, `recchk: ok`
      (432 lines), against `4008dbce` the nine lines alone, 2026-12-23.
      Dated on 2026-12-23 and committed on 2026-12-24 (`turnday-run2.log`):
      the first check after the commit `redate: FAILED`, then Step 5's
      turned-day commands as written: `redate: ok 9 places, 5 history`,
      eight `M`, the amended commit, its `Date:` 2026-12-24, nothing,
      `redate: ok 9 places, 5 history`, `recchk: ok` and ` 8 files changed,
      9 insertions(+), 9 deletions(-)`, the nine lines 2026-12-24.
    - **Its departures,** none touching a tree or a figure: its branch
      made by `git branch replay/6-7b2 1807a61c` before the checkout, in
      place of this plan's branch; the turned-day check's blocks taken out
      of the inlined plan (now `plan-inlined.pre-fill.md`) by the env
      file's own `awk` program, in the worktree, before the env file
      existed (Task 0 writes it), and its
      days simulated (`date -u +%F` answered by a shell function,
      `GIT_AUTHOR_DATE` and `GIT_COMMITTER_DATE` set; its scripts and
      message this plan's, byte for byte); several of this plan's
      commands of their own run in order within one tool call; and,
      read-only, each block compared with its patch by `cmp`, commands'
      wall times taken, their output kept in log files besides, and a
      directory of its own for those, `replaylogs/`.
    - **What it found,** one point, this plan's text, none the code or a
      script, now fixed: **a narrower run compiles more than `nova-cli`**
      (Conventions, "The build"). `S --test analyze` (Task 1, Step 4)
      compiled 14 crates first, `nova-diagnostics` to `nova-driver`, in
      4.82 s, and `S --test dom_docs` (Task 3, Step 4) 11, `nova-resolver`
      to `nova-cli`, in 5.89 s, where the text said that `nova-cli` might
      compile again; the tests' results as expected. The text now says
      that such a run may first compile several crates again.
35. **The site for the review** **(differs from spec §5's "the prototype's
    or its own `nova doc --std`"):** the executor writes std's site once at
    the last commit (Task 6, Step 8), and again after a review's fix to
    dom's docs or a `.rs` file (Step 11), through `NV`, into
    `$P/exec67b2/site/`, and checks its counts against the prototype's (36
    files, the dom page's 67 anchors, 11 examples, 68 search entries), so
    the reviewer reads the page this branch renders, as text, and runs
    nothing.

### Before Task 0: the plan's commit and the user's answer (the main session's step)

The main session does this itself, before any task runs; it is no
subagent's step.

- [ ] **Step 1: This plan's commit** (decision 21), on
  `claude/loving-archimedes-frtf5q-67b2` at `1807a61c`, `git status
  --short` empty: the plan at the path `PLAN` names (the env file's,
  Conventions); the amendment appended to the spec, a blank line before
  it, its heading dated with the commit's UTC day; then the check that the
  heading carries that day, and the commit with its two trailer lines, its
  subject §7's item 2. The env file comes in Task 0, so every tool call of
  this step starts with `P=<the scratch directory>; export P; cd <the
  repository>`, the two paths the main session's own. First the branch,
  each a command of its own:

  ```sh
  git status --short
  git checkout claude/loving-archimedes-frtf5q-67b2
  git rev-parse --short=8 HEAD; git log --oneline -1
  ```

  Expected: nothing; the checkout; `1807a61c` and `1807a61c docs: the Phase
  6.7b2 spec is approved`. Another head, or a tree that is not clean: stop,
  and nothing is committed. Then the message:

```sh
mkdir -p "$P/exec67b2"
cat > "$P/exec67b2/msg-67b2-plan.txt" <<'EOF'
Plan Phase 6.7b2: std/dom in std's documentation, and the spec's dated amendment

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  Then, each a command of its own (the plan's and the amendment's drafts
  are the main session's, in `$P/plan67b2/`. The plan committed is
  `$P/plan67b2/plan-inlined.md`, not `plan-draft.md`, whose eight patch
  blocks each hold a one-line placeholder: before this step the main
  session writes `plan-inlined.md` from the draft, each placeholder line
  replaced by its patch's text, `$P/split67b2/patches/<name>.patch`, and
  checks that the env file's `block` takes each patch out of it byte for
  byte, so that the committed plan holds no placeholder. `cp` copies the
  plan byte for byte; the amendment's draft heading reads `## Amendment
  (2026-12-..)`, which the `sed` matches with its dots):

  ```sh
  mkdir -p docs/superpowers/plans; cp "$P/plan67b2/plan-inlined.md" docs/superpowers/plans/2026-12-23-phase-6-7b2-std-dom.md
  sed -n '1p' "$P/plan67b2/spec-amendment.md"
  { printf '\n'; sed "1s/^## Amendment ([0-9.-]*)$/## Amendment ($(date -u +%F))/" "$P/plan67b2/spec-amendment.md"; } >> docs/superpowers/specs/2026-12-23-phase-6-7b2-std-dom-design.md
  grep -c "^## Amendment ($(date -u +%F))$" docs/superpowers/specs/2026-12-23-phase-6-7b2-std-dom-design.md
  git add docs/superpowers; git status --short
  git commit -F "$P/exec67b2/msg-67b2-plan.txt"
  TZ=UTC git log -1 --date=format-local:%Y-%m-%d --format=%ad; sed -n 's/^## Amendment (\([0-9-]*\))$/\1/p' docs/superpowers/specs/2026-12-23-phase-6-7b2-std-dom-design.md
  ```

  Expected: `## Amendment (2026-12-..)`; then `1`, or `0` if the day turned
  between the `sed` and the count, the heading holding the day before: not
  a stop, and the append is not run again; the steps go on, the last line
  shows the two days, and the turn's commands below set the heading right;
  `A` the plan and `M` the spec, alone; the commit, ` 2 files changed,
  5916 insertions(+)`: the committed plan's lines plus 1 (the
  blank line before the amendment) plus the amendment's, `wc -l` of
  `$P/plan67b2/plan-inlined.md`, 5,773 (this draft's
  4,179 lines, less its eight placeholder lines, plus the
  patches' 1,602), and of `$P/plan67b2/spec-amendment.md`,
  142; then the same day twice (the commit's and the
  heading's). **If the day turned between the heading and the commit**
  (the two days differ), the heading takes the commit's own day, which an
  amend keeps, and the commit is amended, before Task 0, each a command of
  its own. The `sed` rewrites the one heading in place; running the append
  again would add a second amendment:

  ```sh
  sed -i "s/^## Amendment ([0-9]\{4\}-[0-9][0-9]-[0-9][0-9])$/## Amendment ($(TZ=UTC git log -1 --date=format-local:%Y-%m-%d --format=%ad))/" docs/superpowers/specs/2026-12-23-phase-6-7b2-std-dom-design.md
  git add docs/superpowers; git status --short
  git commit --amend -F "$P/exec67b2/msg-67b2-plan.txt"
  git status --short; grep -c '^## Amendment (' docs/superpowers/specs/2026-12-23-phase-6-7b2-std-dom-design.md
  TZ=UTC git log -1 --date=format-local:%Y-%m-%d --format=%ad; sed -n 's/^## Amendment (\([0-9-]*\))$/\1/p' docs/superpowers/specs/2026-12-23-phase-6-7b2-std-dom-design.md
  ```

  Expected: nothing; `M` the spec alone; the amended commit, its `Date:`
  the first commit's; nothing and `1` (one amendment: the spec, as
  approved, has none); then the commit's day twice. These are 6.7b's
  commands, which its rehearsal ran across a turned day. The replay
  printed each line as here (2026-12-23), on `replay/6-7b2`, made by `git
  branch replay/6-7b2 1807a61c` before its checkout, in place of this plan's
  branch: nothing; `Switched to branch 'replay/6-7b2'`; `1807a61c` and
  `1807a61c docs: the Phase 6.7b2 spec is approved`; then `## Amendment
  (2026-12-..)`; `1`; `A` the plan and `M` the spec; `[replay/6-7b2
  d858116c] Plan Phase 6.7b2: std/dom in std's documentation, and the spec's
  dated amendment` at 07:04:07 UTC, ` 2 files changed, 5637 insertions(+)`
  (the replayed text's count: 5,507, 1 and 129) and `create mode 100644
  docs/superpowers/plans/2026-12-23-phase-6-7b2-std-dom.md`; then
  `2026-12-23` twice: the day did not turn, and the amend did not run.
- [ ] **Step 2: One question.** The main session asks the user how to
  execute this plan: subagent-driven, which its header recommends, or
  inline. Nothing starts until the user has answered. The answer goes in the
  ledger (Task 0, Step 5).

### Task 0: The baseline

**Files:** none in the repository. `$P/env67b2-exec.sh`, `$P/exec67b2/`,
`$P/ledger-67b2.md`.

- [ ] **Step 1: The env file, and the file rule.** Write
  `$P/env67b2-exec.sh` with the Conventions' text, `P` and the repository's
  path filled in; `bash -n` it; then, in every tool call from here on,
  `source "$P/env67b2-exec.sh"` first, and the tool's own timeout set
  (Conventions). It prints nothing; `grep nova-limit /proc/self/cgroup`
  prints `N:pids:/nova-limit`. Then `cleantmp`'s guard, once, in a
  subshell, so the shell's own `TMPDIR` is untouched:

  ```sh
  (TMPDIR="$P/exec67b2/no-such"; cleantmp; echo "exit $?")
  ```

  Expected: `cleantmp: TMPDIR is not the executor's: stop` and `exit 1`
  (a broken guard would only `find` in a directory that does not exist,
  removing nothing). Then `diffrule72.py`, the file rule
  (decision 31; the split's, byte for byte):

```sh
cat > "$P/exec67b2/diffrule72.py" <<'NOVA_67B2_EOF'
#!/usr/bin/env python3
"""diffrule72.py [BASE [TIP]]: 6.7b2's file rule (6.7b's diffrule71.py, its
copy adapted).

The files that differ between BASE (default 1807a61c, the spec's commit)
and TIP (a commit; when no TIP is given, the working tree, its untracked
files included) are only the spec's (§3, §7, §8): the four source files of
the target and the site (nova-driver's analyze.rs, nova-lsp's two
literals, nova-doc's model.rs); std's two (`std/lib.rs`'s `ALL`, its words
and tests, and `std/dom/lib.nova`'s docs); the five test files
(nova-driver's analyze.rs, nova-doc's common/mod.rs and std_docs.rs,
nova-cli's dom_docs.rs and doc_test.rs) and the one snapshot,
`stability__std_dom.snap`; and the eleven records. No Cargo.toml or
Cargo.lock, nothing under selfhost/, .github/, another crate or another
std module. `docs/superpowers/` (the spec and the plan) is left out.
Prints each group's count and `diffrule: ok N files` or `diffrule: FAILED
(N)`; it reads with `git diff` and `git ls-files`, and writes nothing."""
import subprocess
import sys

args = sys.argv[1:]
BASE = args[0] if args else "1807a61c"
TIP = args[1] if len(args) > 1 else None
CODE = {"crates/nova-driver/src/analyze.rs", "crates/nova-lsp/src/analysis.rs", "crates/nova-lsp/src/checker.rs",
        "crates/nova-doc/src/model.rs"}
STD = {"std/lib.rs", "std/dom/lib.nova"}
TESTS = {"crates/nova-driver/tests/analyze.rs", "crates/nova-doc/tests/common/mod.rs",
         "crates/nova-doc/tests/std_docs.rs", "crates/nova-cli/tests/dom_docs.rs", "crates/nova-cli/tests/doc_test.rs"}
SNAP = {"crates/nova-cli/tests/snapshots/stability__std_dom.snap"}
RECORDS = {"docs/adr/0072-the-dom-module-in-std-s-documentation.md", "CHANGELOG.md", "README.md",
           "crates/nova-cli/README.md", "docs/phase-6-plan.md", "nova-spec/00-MASTER-SPEC.md",
           "docs/adr/0047-phase-4-boundary.md", "docs/adr/0062-phase-6-scope.md",
           "docs/adr/0064-the-stability-promise.md", "docs/adr/0070-rust-docs-and-6-7-in-three.md",
           "docs/adr/0071-the-error-index-and-its-link.md"}
GROUPS = [("code", CODE), ("std", STD), ("tests", TESTS), ("snapshot", SNAP), ("records", RECORDS)]


def git(*a):
    return subprocess.run(["git", "-c", "core.quotepath=off", *a], capture_output=True, text=True,
                          encoding="utf-8", check=True).stdout


def files():
    if TIP:
        out = git("diff", "--name-only", BASE, TIP)
    else:
        out = git("diff", "--name-only", BASE) + git("ls-files", "--others", "--exclude-standard")
    return sorted({f for f in out.split("\n") if f and not f.startswith("docs/superpowers/")})


bad = 0
counts = {}
fs = files()
for f in fs:
    g = next((name for name, members in GROUPS if f in members), None)
    counts[g] = counts.get(g, 0) + 1
    if g is None:
        print(f"diffrule: FAIL {f}: not a file 6.7b2's spec changes")
        bad += 1
print(f"diffrule: {BASE}..{TIP or 'the working tree'}: {len(fs)} files"
      + "".join(f"{', ' if i else ': '}{g} {n}" for i, (g, n) in enumerate(sorted(counts.items(), key=str))))
print(f"diffrule: ok {len(fs)} files" if not bad else f"diffrule: FAILED ({bad})")
sys.exit(1 if bad else 0)
NOVA_67B2_EOF
```

  Then, each a command of its own:

  ```sh
  python3 -I -m py_compile "$P/exec67b2/diffrule72.py"; echo "exit $?"
  git cat-file -t 4008dbce; git rev-parse --short=8 '4008dbce^{tree}'
  python3 -I "$P/exec67b2/diffrule72.py" 1807a61c 4008dbce | tail -n 2
  python3 -I "$P/exec67b2/diffrule72.py" 7931762d 2e754929 | tail -n 1
  python3 -I "$P/exec67b2/diffrule72.py" | tail -n 2
  ```

  Expected: `exit 0`; `commit` and `a5d72591` (the split's last commit, the
  prototype's tree); `diffrule: 1807a61c..4008dbce: 23 files: code 4,
  records 11, snapshot 1, std 2, tests 5` and `diffrule: ok 23 files`;
  `diffrule: FAILED (95)` (6.7b's diff, its pages and `.rs` files among
  it, the rule's red); `diffrule: 1807a61c..the working tree: 0 files` and
  `diffrule: ok 0 files` (the working tree at the base, this plan and the
  amendment under `docs/superpowers`, which the rule leaves out). This
  plan's draft ran the first two `diffrule72.py` commit forms so on
  2026-12-23, and the rule at each split commit (each task's Expected
  below). The replay printed each line as here (2026-12-23), on the env
  file's text before fix pass 1's `TMPDIR` guard in `cleantmp`, which
  prints nothing when `TMPDIR` is right (decision 34): the env file 29
  lines, `bash -n` silent, nothing printed when sourced,
  `8:pids:/nova-limit`; the guard's check not run (added after); then
  `exit 0`; `commit` and `a5d72591`; and the file
  rule's five lines as above.
- [ ] **Step 2: The branch, the tools and the disk.** Each a command of
  its own: `git log --oneline -2` shows this plan's commit on `1807a61c`;
  `git status --short` prints nothing; `rustup toolchain list` lists
  `stable-x86_64-unknown-linux-gnu` and `1.78-x86_64-unknown-linux-gnu`,
  and no `1.78.0-x86_64-unknown-linux-gnu`, and `echo
  "$RUSTUP_AUTO_INSTALL"` prints `0` (the env file's; decision 20); `rustup
  target list --installed` lists `wasm32-unknown-unknown` and
  `x86_64-unknown-linux-gnu`; `rustc -V` is `rustc 1.97.0 (2d8144b78
  2026-07-07)` and `RUSTUP_TOOLCHAIN=1.78 rustc -V` is `rustc 1.78.0
  (9b00956e5 2024-04-29)`; `node -v` is `v22.23.5`; `unshare -rn true;
  echo "exit $?"` prints `exit 0` (a namespace can be made: Task 6's
  network cut); `echo "${NOVA_INDEX-unset}"` prints `unset`; `sha256sum
  Cargo.lock` prints
  `b21f30d13219b7313eed2c08d60796d84afaffa8b292b7d70fc5ccc1813043d7`;
  `nproc` prints 4. The disk check, the log's first line: `dfchk "Task 0
  Step 2, the start"`. Expected: no `stop`, at least 6,451 MiB (12,855 at
  the split's lowest, 2026-12-23; decision 22). Any other toolchain, Node
  or `nproc`: record it in the ledger; the times below then differ, the
  counts not. The replay printed each line as here (2026-12-23): `d858116c`
  on `1807a61c`; nothing; the two toolchains, no `1.78.0`; `0`; the two
  targets; `rustc 1.97.0 (2d8144b78 2026-07-07)` and `rustc 1.78.0
  (9b00956e5 2024-04-29)`; `v22.23.5`; `exit 0`; `unset`; the lock's sha256;
  `4`; and 12,965 MiB.
- [ ] **Step 3: The build.** Each a command of its own:

  ```sh
  dfchk "Task 0 Step 3, before the baseline's build" && cargo build --locked --workspace
  cargo test --locked --workspace --no-run
  dfchk "Task 0 Step 3, after the build"
  ```

  Expected: each build `Finished`, with no warning; no `stop`. The replay
  printed so (2026-12-23): 7.20 and 21.39 s, no warning; 12,965 and 12,960
  MiB.
- [ ] **Step 4: The suite at the base.** `S` in three runs (prefix `s0`),
  then `SH > "$P/exec67b2/sh-0.txt" 2>&1` with its build, each as the
  Conventions' blocks write them, with this step's labels; then `NV
  ./target/debug/nova fmt --check std examples selfhost; echo "exit $?"`.
  Expected: `1381 1 8` (24 result lines), `2 0 0` (22) and `1639 0 1` (74):
  `3022 1 9 120`, the IPv6 test the one failure, as 6.7b's last runs gave
  it (Base); `grep -c 'Running tests/selfhost.rs'` prints `0` and `grep -c
  'Running tests/dom_docs.rs'` `0`; `SH`: `73 passed; 0 failed; 3
  ignored`, `finished in` about 150 to 200 s (155 to 164 s in the split,
  197 s at 6.7b's last run: a time is a record, not a check); `exit 0`; no
  `stop` from any `dfchk`, the one before the third run at least 9,000
  MiB. The replay printed each line as here (2026-12-23): `S`'s runs in
  135.7, 1.2 and 254.1 s, `3022 1 9 120`, `0` and `0`; `SH`'s build 7.83 s
  (`nova-lsp` and `nova-cli` compiled again) and `SH` 168.80 s; `nova fmt`
  `exit 0`; 12,960 MiB before the third run and 12,960 right after it
  (`dfchk` empties the temporary directory first); every reading 12,960 to
  12,965.
- [ ] **Step 5: The ledger.** Start `$P/ledger-67b2.md` with the date, the
  branch's head, the toolchains (`rustc -V` of stable and of 1.78, `rustup
  toolchain list`, and the stable's targets), `node -v`, the lock's sha256,
  the CPUs (`nproc`), the disk, Steps 1, 3 and 4's figures, and the
  execution style the user chose.

### Task 1: nova_driver's Options name a target

**Files:** the tests block, `t1-tests`: `crates/nova-driver/tests/analyze.rs`
(+39 -1: `Target` imported; `DOM_MAIN`, `import dom` and a `main` calling
`body().append_child(create_element("p"))`;
`a_target_s_std_is_the_one_analysed`, natively E0092 alone, for WASM no
diagnostic and a module, MIR run; `a_wasm_analysis_lowers_mir`, a WASM
program with no `main` but a `pub fn`, E0601 with `module_only` off and
nothing with it on); the code block, `t1-code`:
`crates/nova-driver/src/analyze.rs` (+19 -4: the module's `//!`,
`Options::target` and its doc, and `analyze_program`'s three changes:
`options.target.std_modules()`, `resolve_program_for(options.target, …)`,
and the runtime for WASM with `lower_module_with`),
`crates/nova-lsp/src/analysis.rs` and `crates/nova-lsp/src/checker.rs`
(+2 -1 each: `Target` imported, `target: Target::Native` written out, R3).

- [ ] **Step 1: The tests.** `patch_block t1-tests` (the block below), then
  `git status --short`. Expected: nothing from `patch_block`; ` M
  crates/nova-driver/tests/analyze.rs`.

<!-- patch t1-tests -->
````diff
diff --git a/crates/nova-driver/tests/analyze.rs b/crates/nova-driver/tests/analyze.rs
index 0c92eac8..298af1b8 100644
--- a/crates/nova-driver/tests/analyze.rs
+++ b/crates/nova-driver/tests/analyze.rs
@@ -5,7 +5,7 @@
 use std::io;
 use std::path::{Path, PathBuf};
 
-use nova_driver::{analyze, Analysis, Options, Outcome, Probe, Sources};
+use nova_driver::{analyze, Analysis, Options, Outcome, Probe, Sources, Target};
 
 /// Buffers by path, then the disk: what the language server's overlay does.
 struct Buffers(Vec<(PathBuf, String)>);
@@ -126,6 +126,44 @@ fn mir_runs_on_a_clean_program_unless_module_only() {
     assert!(a.diagnostics.is_empty(), "{:?}", codes(&a));
 }
 
+const DOM_MAIN: &str =
+    "import dom\n\nfn main() {\n    body().append_child(create_element(\"p\"))\n}\n";
+
+/// The target names the std analysed and its rules: natively `import dom`
+/// is E0092; for WASM the program is clean, MIR lowered with `std/rt`
+/// (6.7b2 spec §3.1, §3.9).
+#[test]
+fn a_target_s_std_is_the_one_analysed() {
+    let files = mem(&[("d/main.nova", DOM_MAIN)]);
+    let native = analyze(Path::new("d/main.nova"), &files, &Options::default()).unwrap();
+    assert_eq!(codes(&native), ["E0092"]);
+    let wasm = Options {
+        target: Target::Wasm,
+        ..Options::default()
+    };
+    let a = analyze(Path::new("d/main.nova"), &files, &wasm).unwrap();
+    assert!(a.diagnostics.is_empty(), "{:?}", codes(&a));
+    assert!(a.module.is_some());
+}
+
+/// MIR runs for a WASM program unless `module_only`: its no-`main` check.
+#[test]
+fn a_wasm_analysis_lowers_mir() {
+    let files = mem(&[("w/lib.nova", "pub fn helper() -> Int { 1 }\n")]);
+    let program = Options {
+        target: Target::Wasm,
+        ..Options::default()
+    };
+    let a = analyze(Path::new("w/lib.nova"), &files, &program).unwrap();
+    assert_eq!(codes(&a), ["E0601"], "MIR's no-`main` check");
+    let module = Options {
+        module_only: true,
+        ..program
+    };
+    let a = analyze(Path::new("w/lib.nova"), &files, &module).unwrap();
+    assert!(a.diagnostics.is_empty(), "{:?}", codes(&a));
+}
+
 #[test]
 fn with_tests_a_test_body_is_checked() {
     let src = "@test\nfn t() {\n    let x: Int = \"s\"\n}\nfn main() {}\n";
````

- [ ] **Step 2: Their failure** (decision 17). Each a command of its own:

  ```sh
  dfchk "Task 1 Step 2, before the build" && cargo build --locked --workspace
  cargo test --locked --workspace --no-run > "$P/exec67b2/t1-build.txt" 2>&1; echo "exit $?"; grep '^error' "$P/exec67b2/t1-build.txt" | LC_ALL=C sort | uniq -c
  grep -A1 '^error\[E0560\]' "$P/exec67b2/t1-build.txt" | grep -o 'analyze\.rs:[0-9]*:[0-9]*'
  ```

  Expected: the build `Finished`, no warning (the libraries build: the
  tests are test code); then `exit 101` and, as the split's at `271110f8`
  (`$P/split67b2/runs/t1-tests/norun.log`):

  ```
        1 error: could not compile `nova-driver` (test "analyze") due to 2 previous errors
        2 error[E0560]: struct `nova_driver::Options` has no field named `target`
  ```

  then `analyze.rs:141:9` and `analyze.rs:154:9`: the two tests name a
  field that does not exist yet, each beside rustc's note "available fields
  are: `keep_going`, `tests`, `module_only`, `probe`, `index`". Their
  runtime reds are mutants 6 and 7 (decision 25). Any other output: stop,
  record it in the ledger, and ask the main session before going on. The
  replay printed each line as here (2026-12-23): the build 0.35 s, no
  warning; `--no-run` 0.40 s, `exit 101` and the two lines;
  `analyze.rs:141:9` and `analyze.rs:154:9`, rustc's note beside each;
  12,961 MiB.
- [ ] **Step 3: The code.** `patch_block t1-code` (the block below), then
  `git status --short`. Expected: nothing; ` M
  crates/nova-driver/src/analyze.rs`, ` M crates/nova-driver/tests/analyze.rs`,
  ` M crates/nova-lsp/src/analysis.rs` and ` M crates/nova-lsp/src/checker.rs`.

<!-- patch t1-code -->
````diff
diff --git a/crates/nova-driver/src/analyze.rs b/crates/nova-driver/src/analyze.rs
index 7f64ebd1..516db6dc 100644
--- a/crates/nova-driver/src/analyze.rs
+++ b/crates/nova-driver/src/analyze.rs
@@ -1,7 +1,8 @@
 //! The front end for the language server (spec
 //! `docs/superpowers/specs/2026-10-08-phase-3-2-lsp-core-design.md` §3).
 //!
-//! `analyze` runs what `check_file` runs, with three differences:
+//! `analyze` runs what `check_file` runs, for the target
+//! `Options::target` names, with three differences:
 //! - its sources come through [`Sources`], so an editor's unsaved buffers
 //!   are read;
 //! - with `keep_going`, every stage runs whatever the earlier ones found;
@@ -19,6 +20,7 @@ use nova_resolver::{Definitions, ModuleSource};
 use nova_typeck::{CheckOptions, ProbePoint, ProbeResult};
 
 use crate::program::{a_dependencys_warning, load_program, registry_files, Load, Program};
+use crate::Target;
 
 /// Where `analyze` reads a module's text.
 pub trait Sources {
@@ -58,6 +60,11 @@ pub struct Options {
     /// `docs/superpowers/specs/2026-10-10-phase-3-4a-navigation-design.md`
     /// §3, §3.6). Off for every CLI command.
     pub index: bool,
+    /// What the program is analysed for: that target's std modules and
+    /// rules, and, for WASM, MIR lowered with `std/rt`, as `nova check
+    /// --target wasm` lowers it (6.7b2 spec §3.1). Native by default, as
+    /// the language server and every command but `--target wasm` check.
+    pub target: Target,
 }
 
 /// A place in one of the program's files.
@@ -157,7 +164,9 @@ pub fn analyze_program(
     }
 
     crate::strip_test_functions(&mut modules, options.tests);
-    let std_files: Vec<FileId> = nova_resolver::STD_MODULES
+    let std_files: Vec<FileId> = options
+        .target
+        .std_modules()
         .iter()
         .map(|&(name, src)| {
             let short = name.strip_prefix("$std.").unwrap_or(name);
@@ -181,7 +190,8 @@ pub fn analyze_program(
             importable: m.importable.clone(),
         })
         .collect();
-    let resolved = nova_resolver::resolve_program(&module_sources, &std_files, extra_std);
+    let resolved =
+        nova_resolver::resolve_program_for(options.target, &module_sources, &std_files, extra_std);
     diagnostics.extend(resolved.diagnostics);
     let imports = resolved.imports;
     if stop(&diagnostics) {
@@ -217,7 +227,12 @@ pub fn analyze_program(
     let mut module = checked.module;
     if !module_only && !has_error(&diagnostics) {
         crate::keep_the_entry_main(&mut module, &resolved.definitions);
-        if let Err(mir) = nova_mir::lower_module(&module) {
+        // For WASM, `std/rt`'s functions, as `check_program_counted_for`
+        // lowers it; natively none, which is `lower_module`.
+        let runtime = (options.target == Target::Wasm)
+            .then(|| crate::runtime_impls(&module, &resolved.definitions));
+        let lowered = nova_mir::lower_module_with(&module, &crate::mir_options(runtime.as_ref()));
+        if let Err(mir) = lowered {
             diagnostics.extend(mir);
         }
     }
diff --git a/crates/nova-lsp/src/analysis.rs b/crates/nova-lsp/src/analysis.rs
index 383c6c3d..9347a147 100644
--- a/crates/nova-lsp/src/analysis.rs
+++ b/crates/nova-lsp/src/analysis.rs
@@ -5,7 +5,7 @@
 use std::path::{Path, PathBuf};
 
 use nova_diagnostics::FileId;
-use nova_driver::{analyze_program, Analysis, Options, Probe, Program, Roots};
+use nova_driver::{analyze_program, Analysis, Options, Probe, Program, Roots, Target};
 
 use crate::workspace::{Overlay, PathKey, ProjectKey};
 
@@ -38,6 +38,7 @@ pub fn options(probe: Option<Probe>, index: bool) -> Options {
         module_only: true,
         probe,
         index,
+        target: Target::Native,
     }
 }
 
diff --git a/crates/nova-lsp/src/checker.rs b/crates/nova-lsp/src/checker.rs
index 0667330c..d13b6b45 100644
--- a/crates/nova-lsp/src/checker.rs
+++ b/crates/nova-lsp/src/checker.rs
@@ -11,7 +11,7 @@ use std::path::{Path, PathBuf};
 use std::sync::{mpsc, Arc, Mutex};
 
 use nova_diagnostics::FileId;
-use nova_driver::{analyze_program, Analysis, Options, Program, Roots, Sources};
+use nova_driver::{analyze_program, Analysis, Options, Program, Roots, Sources, Target};
 use nova_pm::PackageId;
 
 use crate::convert;
@@ -172,6 +172,7 @@ fn run(program: Program, overlay: &Overlay, module_only: bool) -> Result<Analysi
         module_only,
         probe: None,
         index: false,
+        target: Target::Native,
     };
     match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
         analyze_program(program, overlay, &options)
````

- [ ] **Step 4: The green.** Each a command of its own:

  ```sh
  dfchk "Task 1 Step 4, before the build" && cargo build --locked --workspace
  cargo test --locked --workspace --no-run > "$P/exec67b2/t1-build2.txt" 2>&1; echo "exit $?"; grep -c '^warning\|^error' "$P/exec67b2/t1-build2.txt"
  dfchk "Task 1 Step 4, before analyze" && S --test analyze > "$P/exec67b2/t1-green.txt" 2>&1; echo "exit $?"; grep -E '^test (a_target|a_wasm)|^test result' "$P/exec67b2/t1-green.txt"
  dfchk "Task 1 Step 4, before nova-lsp's units" && cargo test --locked -p nova-lsp --lib > "$P/exec67b2/t1-lsp.txt" 2>&1; echo "exit $?"; grep '^test result' "$P/exec67b2/t1-lsp.txt"
  ```

  Expected: the build `Finished`, no warning; `exit 0` and `0`; `exit 0`,
  `test a_target_s_std_is_the_one_analysed ... ok` and `test
  a_wasm_analysis_lowers_mir ... ok` (in the order the threads finish) and
  `test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered
  out; finished in ...` (0.51 s at the split's `7ce6b6db`; the file's other
  tests print a rendered diagnostic or two of their own, as before); `exit
  0` and `test result: ok. 37 passed; ...` (nova-lsp's units, the two
  literals native; 1.00 s at the split). Any other output: stop, record it
  in the ledger, and ask the main session before going on. The replay
  printed each line as here (2026-12-23): the build 4.51 s, `--no-run` 13.99
  s; `analyze`'s two lines and `14 passed` in 0.70 s, its run compiling 14
  crates first (4.82 s; Conventions, "The build"); `nova-lsp`'s `37 passed`
  in 1.22 s, its build compiling 10 crates first; 12,961, 12,973 and 12,885
  MiB.
- [ ] **Step 5: The checks** (Conventions), with this step's labels and
  prefix `1`. Expected: as the Conventions give them, the file rule
  `diffrule: 1807a61c..the working tree: 4 files: code 3, tests 1` and
  `diffrule: ok 4 files`, as the split's at `7ce6b6db` (its Clippy commands
  3.26 and 1.38 s there, `cargo doc` 2.45 s). The replay printed
  so (2026-12-23), each command timed: `cargo check` 5.63 s, the two Clippy
  commands 5.57 and 1.47 s, `cargo doc` 6.54 s, each `exit 0` and `0`;
  `cargo fmt` `exit 0`; the file rule's two lines; the lock; `0`; 12,885 MiB
  at each reading.
- [ ] **Step 6: The suite.** The build (`dfchk "Task 1 Step 6, before the
  build" && cargo build --locked --workspace`, then `cargo test --locked
  --workspace --no-run`), `S` in three runs (prefix `s1`) and `SH > "$P/exec67b2/sh-1.txt"
  2>&1` with its build, each as the Conventions' blocks write them, with
  this step's labels; then `NV ./target/debug/nova fmt --check std
  examples selfhost; echo "exit $?"`. Expected: each build `Finished`, no
  warning; `1381 1 8` (24), `2 0 0` (22) and `1641 0 1` (74): `3024 1 9
  120`, Task 0's and the two new tests, as the split's at `7ce6b6db` (112
  and 229 s for its first and third runs); `0` and `0` from the two
  `Running` counts; the IPv6 test the one failure; `SH` `73 passed; 0
  failed; 3 ignored` (155.02 s at the split); `exit 0`; no `stop`. Any
  other output: stop, record it in the ledger, and ask the main session
  before going on; a test failing outside the task's blocks is decision
  27's. The replay printed each line as here (2026-12-23): the build 0.33 s,
  `--no-run` 0.77 s; `S`'s runs in 126.5, 1.2 and 249.8 s, `3024 1 9 120`,
  `0` and `0`; `SH`'s build 5.63 s and `SH` 164.21 s; `nova fmt` `exit 0`;
  12,885 MiB before the third run, 12,884 right after it, 12,886 before and
  after `SH`.
- [ ] **Step 7: Commit.** The message:

```sh
cat > "$P/exec67b2/msg-67b2-t1.txt" <<'EOF'
feat: nova_driver's Options name a target

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  Then `git add -A`; `git status --short` lists 4 `M` (the files above);
  `git commit -F "$P/exec67b2/msg-67b2-t1.txt"`, which prints ` 4 files
  changed, 62 insertions(+), 7 deletions(-)`; then `git diff --stat
  7ce6b6db HEAD -- . ':(exclude)docs/superpowers'`, which prints nothing:
  the split's tree, but for `docs/superpowers`, where this plan and the
  spec's amendment are the branch's own. The replay printed each line as
  here (2026-12-23): four `M`; `[replay/6-7b2 1dac2869] feat: nova_driver's
  Options name a target` at 07:26:43 UTC, ` 4 files changed, 62
  insertions(+), 7 deletions(-)`; nothing from the `diff`.

### Task 2: common::anchors finds an impl's type on its own page first

**Files:** the tests block, `t2-tests`: `crates/nova-doc/tests/common/mod.rs`
(+10 -2: `std_sources`' doc, "std's documented modules, `nova_std::ALL`",
where it said "std's 17 modules"; the impl's type looked up on the impl's
own page first, then in its package, with a three-line comment, spec
§3.4, R9). A test helper alone: no code block. Its red is mutant 4, run at
Task 4, Step 8, once dom is in `ALL` (decision 17).

- [ ] **Step 1: The test helper.** `patch_block t2-tests` (the block
  below), then `git status --short`. Expected: nothing; ` M
  crates/nova-doc/tests/common/mod.rs`.

<!-- patch t2-tests -->
````diff
diff --git a/crates/nova-doc/tests/common/mod.rs b/crates/nova-doc/tests/common/mod.rs
index 482e397c..bf79c1d8 100644
--- a/crates/nova-doc/tests/common/mod.rs
+++ b/crates/nova-doc/tests/common/mod.rs
@@ -145,7 +145,7 @@ pub struct Source {
     pub all: bool,
 }
 
-/// std's 17 modules.
+/// std's documented modules, `nova_std::ALL`.
 pub fn std_sources() -> Vec<Source> {
     nova_std::ALL
         .iter()
@@ -236,6 +236,9 @@ pub fn anchors(sources: &[Source]) -> BTreeSet<(String, String)> {
             let Some(on) = type_name(&imp.ty.value) else {
                 continue;
             };
+            // The impl's type on the impl's own page first, so that two
+            // types of one name, dom's `Response` and http's, each keep
+            // their methods; then anywhere in its package (6.7b2 spec §3.4).
             for f in imp
                 .functions
                 .iter()
@@ -248,7 +251,12 @@ pub fn anchors(sources: &[Source]) -> BTreeSet<(String, String)> {
                     ));
                 } else if let Some((_, _, page, prefix)) = types
                     .iter()
-                    .find(|(p, n, _, _)| *p == s.package && *n == on)
+                    .find(|(p, n, at, _)| *p == s.package && *n == on && *at == s.page)
+                    .or_else(|| {
+                        types
+                            .iter()
+                            .find(|(p, n, _, _)| *p == s.package && *n == on)
+                    })
                 {
                     out.insert((
                         page.to_string(),
````

- [ ] **Step 2: Green before and after.** Each a command of its own:

  ```sh
  awk '/Running tests\/(gate|std_docs)\.rs/ {f = 1} f && /^test result/ {print; f = 0}' "$P/exec67b2/s1-c.txt"
  dfchk "Task 2 Step 2, before gate and std_docs" && S --test gate --test std_docs > "$P/exec67b2/t2-green.txt" 2>&1; echo "exit $?"; grep '^test result' "$P/exec67b2/t2-green.txt"
  ```

  Expected: two lines `test result: ok. 2 passed; 0 failed; 0 ignored; 0
  measured; 0 filtered out; finished in ...`, before the block (Task 1's
  third run, `gate.rs` then `std_docs.rs`); then `exit 0` and the same two
  lines with the block (0.46 and 0.11 s at the split's `18f1d625`): on 22
  modules no two std types share a name, so the lookup finds the same page
  as before for every impl (spec §3.4). Any other output: stop, record it
  in the ledger, and ask the main session before going on. The replay
  printed each line as here (2026-12-23): before the block 0.49 and 0.11 s;
  with it `exit 0`, 0.48 and 0.11 s (the build 1.47 s first); 12,886 MiB.
- [ ] **Step 3: The checks** (Conventions), with this step's labels and
  prefix `2`. Expected: as the Conventions give them, the file rule
  `diffrule: 1807a61c..the working tree: 5 files: code 3, tests 2` and
  `diffrule: ok 5 files`, as the split's at `18f1d625`. The replay printed
  so (2026-12-23): `cargo check` 0.21 s, the two Clippy commands 0.24 and
  0.09 s, `cargo doc` 1.25 s, each `exit 0` and `0`; `cargo fmt` `exit 0`;
  the file rule's two lines; the lock; `0`; 12,686 MiB at each reading.
- [ ] **Step 4: Commit.** The message:

```sh
cat > "$P/exec67b2/msg-67b2-t2.txt" <<'EOF'
test: common::anchors finds an impl's type on its own page first

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  Then `git add -A`; `git status --short` lists 1 `M`; `git commit -F
  "$P/exec67b2/msg-67b2-t2.txt"`, which prints ` 1 file changed, 10
  insertions(+), 2 deletions(-)`; then `git diff --stat 18f1d625 HEAD -- .
  ':(exclude)docs/superpowers'`, which prints nothing. The replay printed
  each line as here (2026-12-23): one `M`; `[replay/6-7b2 ce21fe42] test:
  common::anchors finds an impl's type on its own page first` at 07:27:22
  UTC, ` 1 file changed, 10 insertions(+), 2 deletions(-)`; nothing from the
  `diff`.

### Task 3: std/dom's examples, built for WASM by a test

**Files:** the tests block, `t3-tests`: create
`crates/nova-cli/tests/dom_docs.rs` (241 lines: the text scan of dom's doc
comments, runs by prefix, `////` not a doc line, each block's line and
owner; rule 1, a plain `nova` block alone; rule 2, no `@test` line; rule 3,
the program, hidden lines cut, imports first, `fn main() { … }` unless the
block declares `main`; rules 4 and 5, `nova build --target wasm -o out
main.nova` in `nova-dom-docs-<k>` under the system's temporary directory,
with `NOVA_INDEX` and `NOVA_HOME` fresh directories of its own, `NO_COLOR`
and `RUST_BACKTRACE=0`, success, empty stderr and `out/app.wasm`; rule 6,
the floor, one block in the `//!` docs and eight on items; threads, every
failure collected, sorted and asserted once; spec §3.6, R11 to R14) and
modify `crates/nova-cli/tests/doc_test.rs` (+3: the std test asserts no
`\ntest std::dom ` line, R13); the docs block, `t3-docs`:
`std/dom/lib.nova` (+185, comments all: the `//!` sentence "Each example
here is a program, which `nova build --target wasm` builds." and the
counter, and ten examples, under `set_timeout`, `set_interval`, `fetch`,
`fetch_with`, `create_element`, `query_selector`, `query_selector_all`,
`element_by_id`, `Element.add_event_listener` and `Listener.remove`, spec
§3.5, N4, R10).

- [ ] **Step 1: The tests.** `patch_block t3-tests` (the block below), then
  `git status --short`. Expected: nothing; ` M
  crates/nova-cli/tests/doc_test.rs` and `??
  crates/nova-cli/tests/dom_docs.rs`.

<!-- patch t3-tests -->
````diff
diff --git a/crates/nova-cli/tests/doc_test.rs b/crates/nova-cli/tests/doc_test.rs
index e1c8a5c0..461e150d 100644
--- a/crates/nova-cli/tests/doc_test.rs
+++ b/crates/nova-cli/tests/doc_test.rs
@@ -444,6 +444,9 @@ fn doc_std_runs_stds_doc_tests_inside_a_project_or_not() {
             );
         }
         assert!(!out.contains("calc"), "{out}");
+        // std/dom's examples are built for WASM by `dom_docs.rs`, never run
+        // here (6.7b2 spec §3.6).
+        assert!(!out.contains("\ntest std::dom "), "{out}");
         assert_eq!(stderr(&a), "");
     }
 }
diff --git a/crates/nova-cli/tests/dom_docs.rs b/crates/nova-cli/tests/dom_docs.rs
new file mode 100644
index 00000000..3b93a477
--- /dev/null
+++ b/crates/nova-cli/tests/dom_docs.rs
@@ -0,0 +1,241 @@
+//! `std/dom`'s examples, built for WASM (spec
+//! `docs/superpowers/specs/2026-12-23-phase-6-7b2-std-dom-design.md` §3.6):
+//! every code block of `std/dom/lib.nova`'s doc comments is a program, which
+//! `nova build --target wasm` builds with no diagnostic. They are built, not
+//! run: `nova test --doc --std` is native and never sees them, and the
+//! browser suites hold what dom does. The file is read when the test runs,
+//! never by `include_str!`; nothing here uses the network: each build reads
+//! a local empty index and a `NOVA_HOME` of its own.
+
+use std::path::{Path, PathBuf};
+use std::process::Command;
+use std::sync::Mutex;
+
+use nova_doc::{code_blocks, hidden, Block};
+
+const DOM: &str = "std/dom/lib.nova";
+
+/// At least one block in the `//!` docs and eight on items (spec §3.6 rule
+/// 6), so that a scan that reads nothing fails.
+const FLOOR: (usize, usize) = (1, 8);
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
+    let dir = std::env::temp_dir().join(format!("nova-dom-docs-{name}"));
+    let _ = std::fs::remove_dir_all(&dir);
+    std::fs::create_dir_all(&dir).expect("create the test directory");
+    dir
+}
+
+/// A code block of dom's docs: where it is, whose docs hold it, and its
+/// lines.
+struct Example {
+    /// Its opening fence's line in the file, from 1.
+    line: usize,
+    /// The item whose docs hold it, as its declaration starts, or "the
+    /// module".
+    owner: String,
+    block: Block,
+    lines: Vec<String>,
+}
+
+impl Example {
+    fn place(&self) -> String {
+        format!("{DOM}:{} ({})", self.line, self.owner)
+    }
+}
+
+/// The doc comment's prefix of `line`, `//!` or `///` (not `////`, a plain
+/// comment), and the text after it.
+fn doc_line(line: &str) -> Option<(&str, &str)> {
+    let rest = line.trim_start();
+    if let Some(text) = rest.strip_prefix("//!") {
+        Some(("//!", text))
+    } else if rest.starts_with("////") {
+        None
+    } else {
+        rest.strip_prefix("///").map(|text| ("///", text))
+    }
+}
+
+/// Every code block of `text`'s doc comments, by a scan of its lines: each
+/// run of doc lines of one prefix is one doc text, whose owner is the first
+/// line after it that is not blank (spec §3.6).
+fn examples(text: &str) -> Vec<Example> {
+    let lines: Vec<&str> = text.lines().collect();
+    let mut out = Vec::new();
+    let mut i = 0;
+    while i < lines.len() {
+        let Some((prefix, _)) = doc_line(lines[i]) else {
+            i += 1;
+            continue;
+        };
+        let first = i;
+        let mut doc = Vec::new();
+        while let Some((p, line)) = lines.get(i).and_then(|l| doc_line(l)) {
+            if p != prefix {
+                break;
+            }
+            doc.push(line);
+            i += 1;
+        }
+        let owner = if prefix == "//!" {
+            "the module".to_string()
+        } else {
+            let decl = lines[i..]
+                .iter()
+                .map(|l| l.trim())
+                .find(|l| !l.is_empty())
+                .unwrap_or("");
+            decl[..decl.find(['(', '{', '=']).unwrap_or(decl.len())]
+                .trim_end()
+                .to_string()
+        };
+        let joined = doc.join("\n");
+        for b in code_blocks(&joined) {
+            out.push(Example {
+                line: first + 1 + joined[..b.start].matches('\n').count(),
+                owner: owner.clone(),
+                block: b.block,
+                lines: b.lines.into_iter().map(|l| l.text).collect(),
+            });
+        }
+    }
+    out
+}
+
+/// The program an example builds, or why it is refused (spec §3.6 rules 1
+/// to 3): its hidden lines' `# ` cut, its leading imports first, then the
+/// rest as written if it declares `main`, else inside `fn main() { … }`.
+fn program(example: &Example) -> Result<String, String> {
+    match &example.block {
+        Block::Test { unknown } if unknown.is_empty() => {}
+        other => {
+            return Err(format!(
+                "not a plain `nova` block, which this test builds: {other:?}"
+            ))
+        }
+    }
+    if example
+        .lines
+        .iter()
+        .any(|l| l.trim_start().starts_with("@test"))
+    {
+        return Err("an `@test` function, whose body a WASM build does not check".to_string());
+    }
+    let lines: Vec<String> = example
+        .lines
+        .iter()
+        .map(|l| match hidden(l) {
+            Some((cut, len)) => format!("{}{}", &l[..cut], &l[cut + len..]),
+            None => l.clone(),
+        })
+        .collect();
+    let imports = lines
+        .iter()
+        .take_while(|l| l.trim().is_empty() || l.starts_with("import "))
+        .count();
+    let (head, rest) = lines.split_at(imports);
+    let main = rest
+        .iter()
+        .any(|l| l.starts_with("fn main(") || l.starts_with("async fn main("));
+    let mut out: Vec<String> = head.to_vec();
+    if main {
+        out.extend(rest.iter().cloned());
+    } else {
+        out.push("fn main() {".to_string());
+        out.extend(rest.iter().cloned());
+        out.push("}".to_string());
+    }
+    Ok(out.join("\n") + "\n")
+}
+
+/// What is wrong with example `k`'s build: nothing when `nova build
+/// --target wasm` succeeds, prints nothing on stderr and writes `app.wasm`
+/// (spec §3.6 rules 4 and 5).
+fn build(k: usize, example: &Example) -> Option<String> {
+    let program = match program(example) {
+        Ok(p) => p,
+        Err(why) => return Some(format!("{}: {why}", example.place())),
+    };
+    let dir = fresh(&k.to_string());
+    let home = fresh(&format!("{k}-home"));
+    let index = fresh(&format!("{k}-index"));
+    std::fs::write(dir.join("main.nova"), &program).expect("write main.nova");
+    let out = Command::new(assert_cmd::cargo::cargo_bin("nova"))
+        .current_dir(&dir)
+        .env("NOVA_INDEX", &index)
+        .env("NOVA_HOME", &home)
+        .env("NO_COLOR", "1")
+        .env("RUST_BACKTRACE", "0")
+        .args(["build", "--target", "wasm", "-o", "out", "main.nova"])
+        .output()
+        .expect("nova runs");
+    let stderr = String::from_utf8_lossy(&out.stderr).replace("\r\n", "\n");
+    let wasm = dir.join("out").join("app.wasm").is_file();
+    if out.status.success() && stderr.is_empty() && wasm {
+        return None;
+    }
+    Some(format!(
+        "{}: `nova build --target wasm` {}{}; the program:\n{program}stderr:\n{stderr}",
+        example.place(),
+        if out.status.success() {
+            "succeeded"
+        } else {
+            "failed"
+        },
+        if wasm { "" } else { ", no app.wasm" },
+    ))
+}
+
+#[test]
+fn every_example_in_dom_s_docs_builds_for_wasm() {
+    let examples = examples(&read(&root().join(DOM)));
+    let module = examples.iter().filter(|e| e.owner == "the module").count();
+    let items = examples.len() - module;
+    assert!(
+        module >= FLOOR.0 && items >= FLOOR.1,
+        "{DOM}: {module} example(s) in its `//!` docs and {items} on its items, where at \
+         least {} and {} are expected",
+        FLOOR.0,
+        FLOOR.1
+    );
+    let queue = Mutex::new(examples.iter().enumerate());
+    let found = Mutex::new(Vec::new());
+    let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
+    std::thread::scope(|scope| {
+        for _ in 0..threads {
+            scope.spawn(|| loop {
+                let Some((k, example)) = queue.lock().expect("the queue").next() else {
+                    break;
+                };
+                if let Some(problem) = build(k, example) {
+                    found.lock().expect("the problems").push(problem);
+                }
+            });
+        }
+    });
+    let mut found = found.into_inner().expect("the problems");
+    found.sort();
+    assert!(
+        found.is_empty(),
+        "{} of std/dom's {} examples do not build for WASM:\n{}",
+        found.len(),
+        examples.len(),
+        found.join("\n")
+    );
+}
````

- [ ] **Step 2: Their failure** (decision 17). Each a command of its own:

  ```sh
  dfchk "Task 3 Step 2, before the build" && cargo build --locked --workspace
  cargo test --locked --workspace --no-run > "$P/exec67b2/t3-build.txt" 2>&1; echo "exit $?"; grep -c '^warning\|^error' "$P/exec67b2/t3-build.txt"
  dfchk "Task 3 Step 2, before dom_docs" && S --test dom_docs > "$P/exec67b2/t3-red.txt" 2>&1; echo "exit $?"; grep '^test result\|^test .* FAILED$' "$P/exec67b2/t3-red.txt"
  grep -A1 'panicked at' "$P/exec67b2/t3-red.txt" | sed 's/^thread .* panicked at/panicked at/'
  dfchk "Task 3 Step 2, before doc_test" && S --test doc_test > "$P/exec67b2/t3-doc.txt" 2>&1; echo "exit $?"; grep '^test result' "$P/exec67b2/t3-doc.txt"
  ```

  Expected: the build `Finished`, no warning; `exit 0` and `0` (the new
  binary builds: it calls nothing that does not exist); then `exit 101`,
  `test every_example_in_dom_s_docs_builds_for_wasm ... FAILED` and `test
  result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered
  out; finished in ...`, and these two lines, as the split's at `c9382a17`
  (`$P/split67b2/runs/t3-tests/red.log`):

  ```
  panicked at crates/nova-cli/tests/dom_docs.rs:210:5:
  std/dom/lib.nova: 0 example(s) in its `//!` docs and 0 on its items, where at least 1 and 8 are expected
  ```

  the floor (rule 6): dom's docs hold no code block yet; then `exit 0` and
  `test result: ok. 18 passed; ...` (8.05 s at the split): `doc_test.rs`'
  new line green before the docs, since native `nova test --doc --std`
  never holds dom; its red is mutant 8 (decision 25). Any other output:
  stop, record it in the ledger, and ask the main session before going on.
  The replay printed each line as here (2026-12-23): the build 0.33 s, no
  warning; `--no-run` 1.08 s, `exit 0` and `0`; `dom_docs`' red, `finished
  in 0.00s`, and the two lines; `doc_test`'s `18 passed` in 8.61 s; 12,686
  MiB, then 12,583 before `doc_test`.
- [ ] **Step 3: The examples.** `patch_block t3-docs` (the block below),
  then `git status --short`. Expected: nothing; ` M
  crates/nova-cli/tests/doc_test.rs`, ` M std/dom/lib.nova` and `??
  crates/nova-cli/tests/dom_docs.rs`.

<!-- patch t3-docs -->
````diff
diff --git a/std/dom/lib.nova b/std/dom/lib.nova
index 2575b0a0..803dccb3 100644
--- a/std/dom/lib.nova
+++ b/std/dom/lib.nova
@@ -6,6 +6,33 @@
 //! `import dom` for every name, or `import dom::{Element, create_element}`
 //! for some. Only a WASM build has it; natively, `import dom` is E0092.
 //!
+//! Each example here is a program, which `nova build --target wasm` builds.
+//! This one is a counter: a button, and a line that counts its clicks.
+//!
+//! ```nova
+//! import dom
+//!
+//! // What the click handler changes, in a record it shares.
+//! record Count { n: Int }
+//!
+//! fn main() {
+//!     let label = create_element("p")
+//!     label.set_text("0 clicks")
+//!     let button = create_element("button")
+//!     button.set_text("Add one")
+//!     let mut count = Count { n: 0 }
+//!     button.add_event_listener(
+//!         "click",
+//!         |e: Event| {
+//!             count.n = count.n + 1
+//!             label.set_text("${count.n} clicks")
+//!         },
+//!     )
+//!     body().append_child(label)
+//!     body().append_child(button)
+//! }
+//! ```
+//!
 //! Each `Element` holds a handle to a JS object, which a collection releases
 //! once no value holds it. Collections run at the end of a turn, so a program
 //! whose synchronous `main` adds no listener, timer or `fetch` never releases
@@ -174,6 +201,17 @@ pub fn window_add_event_listener(kind: String, handler: fn(Event)) -> Listener {
 
 /// Calls `f` once, `ms` milliseconds from now, unless the timer is cleared
 /// first.
+///
+/// ```nova
+/// import dom::{set_timeout}
+///
+/// fn main() {
+///     set_timeout(1000, || println("a second later"))
+///     // Cleared before it runs: its function never does.
+///     let never = set_timeout(2000, || println("never shown"))
+///     never.clear()
+/// }
+/// ```
 pub fn set_timeout(ms: Int, f: fn()) -> Timer {
     let mut slot = Entry { id: 0 }
     slot.id = rt_closure_register(
@@ -189,6 +227,32 @@ pub fn set_timeout(ms: Int, f: fn()) -> Timer {
 }
 
 /// Calls `f` every `ms` milliseconds until the timer is cleared.
+///
+/// ```nova
+/// import dom::{Timer, set_interval}
+///
+/// // The count, and the timer the function clears, in a record it shares.
+/// record Ticks { n: Int, timer: Option<Timer> }
+///
+/// fn main() {
+///     let mut ticks = Ticks { n: 0, timer: None }
+///     ticks.timer = Some(
+///         set_interval(
+///             1000,
+///             || {
+///                 ticks.n = ticks.n + 1
+///                 println("tick ${ticks.n}")
+///                 if ticks.n == 3 {
+///                     match ticks.timer {
+///                         Some(t) => t.clear()
+///                         None => {}
+///                     }
+///                 }
+///             },
+///         ),
+///     )
+/// }
+/// ```
 pub fn set_interval(ms: Int, f: fn()) -> Timer {
     let slot = Entry { id: rt_closure_register(closure_word(|unused: Int| f())) }
     Timer { slot: slot, js: rt_handle_box(dom_set_interval(ms, slot.id)), repeats: true }
@@ -196,12 +260,42 @@ pub fn set_interval(ms: Int, f: fn()) -> Timer {
 
 /// Sends a `GET` for `url`, relative to the page's address, and waits for
 /// the whole reply.
+///
+/// Awaiting it takes an `async fn`, here `main`.
+///
+/// ```nova
+/// import dom::{fetch}
+///
+/// async fn main() {
+///     match fetch("/api/status").await {
+///         Ok(r) => {
+///             if r.ok { println(r.body) } else { println("status ${r.status}") }
+///         }
+///         Err(e) => println("no reply: ${e.message}")
+///     }
+/// }
+/// ```
 pub async fn fetch(url: String) -> Result<Response, FetchError> {
     fetch_with(url, FetchInit::new()).await
 }
 
 /// Sends the request `init` describes to `url`, and waits for the whole
 /// reply. A reply of any status is `Ok`; `Err` is a request that got none.
+///
+/// ```nova
+/// import dom::{FetchInit, Header, fetch_with}
+///
+/// async fn main() {
+///     let mut init = FetchInit::new()
+///     init.method = "POST"
+///     init.headers = [Header { name: "Content-Type", value: "text/plain" }]
+///     init.body = "Hello"
+///     match fetch_with("/api/notes", init).await {
+///         Ok(r) => println("${r.status}: ${r.body}")
+///         Err(e) => println("no reply: ${e.message}")
+///     }
+/// }
+/// ```
 pub async fn fetch_with(url: String, init: FetchInit) -> Result<Response, FetchError> {
     let mut headers = ""
     let mut i = 0
@@ -268,20 +362,73 @@ pub fn console_error(message: String) { dom_console_error(message) }
 pub fn body() -> Element { node(dom_body()) }
 
 /// A new element named `tag`, such as `"div"`, not yet in the page.
+///
+/// ```nova
+/// import dom::{body, create_element}
+///
+/// fn main() {
+///     // A list built off the page, then added to it whole.
+///     let list = create_element("ul")
+///     list.set_attribute("class", "fruit")
+///     let item = create_element("li")
+///     item.set_text("Apple")
+///     list.append_child(item)
+///     body().append_child(list)
+/// }
+/// ```
 pub fn create_element(tag: String) -> Element { node(dom_create_element(tag)) }
 
 /// A new text node holding `text`, not yet in the page.
 pub fn create_text(text: String) -> Element { node(dom_create_text(text)) }
 
 /// The first node of the page that `selector` matches, a CSS selector.
+///
+/// ```nova
+/// import dom::{console_error, query_selector}
+///
+/// fn main() {
+///     match query_selector("#app") {
+///         Some(app) => app.set_text("Ready")
+///         None => console_error("no element matches #app")
+///     }
+/// }
+/// ```
 pub fn query_selector(selector: String) -> Option<Element> {
     maybe_node(dom_query_selector(selector))
 }
 
 /// Every node of the page that `selector` matches, in the page's order.
+///
+/// ```nova
+/// import dom::{query_selector_all}
+///
+/// fn main() {
+///     let links = query_selector_all("nav a")
+///     let mut i = 0
+///     while i < links.len() {
+///         links[i].set_attribute("class", "nav-link")
+///         i = i + 1
+///     }
+/// }
+/// ```
 pub fn query_selector_all(selector: String) -> [Element] { nodes(dom_query_all(selector)) }
 
 /// The element whose `id` attribute is `id`.
+///
+/// ```nova
+/// import dom::{element_by_id}
+///
+/// fn main() {
+///     // An `<input id="name">`: its value read, then cleared.
+///     match element_by_id("name") {
+///         Some(input) => {
+///             println("Hello, ${input.property("value")}")
+///             input.set_property("value", "")
+///         }
+///         None => {}
+///     }
+/// }
+/// ```
 pub fn element_by_id(id: String) -> Option<Element> { maybe_node(dom_element_by_id(id)) }
 
 impl Element {
@@ -372,6 +519,28 @@ impl Element {
     /// Calls `handler` with each event of kind `kind`, such as `"click"`,
     /// that reaches this node, its own or one bubbling up from inside it,
     /// until the listener is removed.
+    ///
+    /// ```nova
+    /// import dom::{Event, body, create_element, history_push}
+    ///
+    /// fn main() {
+    ///     let link = create_element("a")
+    ///     link.set_attribute("href", "/about")
+    ///     link.set_text("About")
+    ///     // A plain click moves to `/about` without loading it; one with a
+    ///     // key held, or another button, is left to the browser.
+    ///     link.add_event_listener(
+    ///         "click",
+    ///         |e: Event| {
+    ///             if !e.modified() {
+    ///                 e.prevent_default()
+    ///                 history_push("/about")
+    ///             }
+    ///         },
+    ///     )
+    ///     body().append_child(link)
+    /// }
+    /// ```
     pub fn add_event_listener(self, kind: String, handler: fn(Event)) -> Listener {
         let entry = event_entry(handler)
         let js = dom_listen(handle_of(self), kind, entry)
@@ -386,6 +555,22 @@ impl Element {
 impl Listener {
     /// Removes the listener: its handler runs no more. Removing it again
     /// does nothing.
+    ///
+    /// `remove` changes the listener, so a program holds it with `let mut`.
+    ///
+    /// ```nova
+    /// import dom::{Event, history_push, location_pathname, window_add_event_listener}
+    ///
+    /// fn main() {
+    ///     let mut listener = window_add_event_listener(
+    ///         "popstate",
+    ///         |e: Event| println("now at ${location_pathname()}"),
+    ///     )
+    ///     history_push("/settings")
+    ///     // The handler runs no more.
+    ///     listener.remove()
+    /// }
+    /// ```
     pub fn remove(mut self) {
         if self.entry == 0 { return }
         if self.target == 0 {
````

- [ ] **Step 4: The green.** Each a command of its own (std's text is
  embedded in `nova`, so the build compiles it again):

  ```sh
  dfchk "Task 3 Step 4, before the build" && cargo build --locked --workspace
  cargo test --locked --workspace --no-run > "$P/exec67b2/t3-build2.txt" 2>&1; echo "exit $?"; grep -c '^warning\|^error' "$P/exec67b2/t3-build2.txt"
  grep -c '```nova$' std/dom/lib.nova
  dfchk "Task 3 Step 4, before dom_docs" && S --test dom_docs > "$P/exec67b2/t3-green.txt" 2>&1; echo "exit $?"; grep '^test result' "$P/exec67b2/t3-green.txt"
  dfchk "Task 3 Step 4, before doc_test" && S --test doc_test > "$P/exec67b2/t3-doc2.txt" 2>&1; echo "exit $?"; grep '^test result' "$P/exec67b2/t3-doc2.txt"
  NV ./target/debug/nova fmt --check std examples selfhost; echo "exit $?"
  ```

  Expected: the build `Finished`, no warning; `exit 0` and `0`; `11` (the
  `//!` example and the ten on items); `exit 0` and `test result: ok. 1
  passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in ...`
  (0.32 s at the split's `4c423998`: eleven builds for WASM, each clean,
  on four threads); `exit 0` and `test result: ok. 18 passed; ...` (8.10 s
  at the split); `exit 0` (`nova fmt` reads dom's new comments as
  comments). Any other output: stop, record it in the ledger, and ask the
  main session before going on. The replay printed each line as here
  (2026-12-23): the build 6.05 s, `--no-run` 18.67 s; `11`; `dom_docs`' `1
  passed` in 0.35 s, its run compiling 11 crates first, `nova-resolver` to
  `nova-cli`, in 5.89 s (Conventions, "The build"); `doc_test`'s `18 passed`
  in 8.62 s; `nova fmt` `exit 0`; 12,583 MiB.
- [ ] **Step 5: The checks** (Conventions), with this step's labels and
  prefix `3`. Expected: as the Conventions give them, the file rule
  `diffrule: 1807a61c..the working tree: 8 files: code 3, std 1, tests 4`
  and `diffrule: ok 8 files`, as the split's at `4c423998` (its Clippy
  commands 4.85 and 1.38 s, `cargo doc` 5.66 s, the std crate rebuilt).
  The replay printed so (2026-12-23): `cargo check` 3.85 s, the two Clippy
  commands 6.07 and 1.48 s, `cargo doc` 6.52 s, each `exit 0` and `0`;
  `cargo fmt` `exit 0`; the file rule's two lines; the lock; `0`; 12,583 MiB
  at each reading.
- [ ] **Step 6: Commit.** The message:

```sh
cat > "$P/exec67b2/msg-67b2-t3.txt" <<'EOF'
docs: std/dom's examples, built for WASM by a test

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  Then `git add -A`; `git status --short` lists one `A`
  (`crates/nova-cli/tests/dom_docs.rs`) and two `M`; `git commit -F
  "$P/exec67b2/msg-67b2-t3.txt"`, which prints ` 3 files changed, 429
  insertions(+)` and `create mode 100644 crates/nova-cli/tests/dom_docs.rs`;
  then `git diff --stat 4c423998 HEAD -- . ':(exclude)docs/superpowers'`,
  which prints nothing. The replay printed each line as here (2026-12-23):
  one `A` and two `M`; `[replay/6-7b2 61847fa9] docs: std/dom's examples,
  built for WASM by a test` at 07:29:34 UTC, ` 3 files changed, 429
  insertions(+)` and the `create mode` line; nothing from the `diff`.

### Task 4: std/dom on std's site

**Files:** the tests block, `t4-tests`: create
`crates/nova-cli/tests/snapshots/stability__std_dom.snap` (80 lines, its
description `"std::dom"`: the eight records, four with `(private fields)`,
each impl named, then the 20 functions; the prototype's, written by
`INSTA_UPDATE=always` once the site held dom, identical to the research's
projection, spec §3.7, N6); modify `crates/nova-doc/src/model.rs` (+34:
`"dom"` in `std_is_one_package_of_modules_primitives_and_builtins`' list
between `"crypto"` and `"fmt"`, and the new unit
`a_wasm_only_module_is_on_the_site_and_not_in_the_doc_tests`: the site's
`std/dom/index.html`, `record.Element.method.append_child`, `fn.fetch`,
`query_selector`'s signature linking `core`'s `Option` page, and no `dom`
in `std_package()`'s modules; spec §3.9), `crates/nova-doc/tests/std_docs.rs`
(+3 -1: `every_std_module_has_an_example`'s doc, an example that runs as a
doc test or, for `std/dom`, one that `dom_docs.rs` builds for WASM, R20)
and `std/lib.rs` (+10 -10: `DOM`'s and `ALL`'s docs, `ALL: [(&str, &str);
23]` with `("dom", DOM)` between `crypto` and `fmt`, R8, and the two
tests' extras and docs without `dom`, spec §3.3); the code block,
`t4-code`: `crates/nova-doc/src/model.rs` (+41 -9: `CompileTarget`
imported; `std_analysis_for(target)` for `std_analysis()`, `tests` on for
native alone; `std_package` native, what the doc tests read;
`std_site_package`; `document_std` and `document_package` through it, the
latter's own `std_analysis()` call removed; `Ctx::wasm_only_modules`, the
rule of R4, impls placed among its own modules, R7; spec §3.2, R5 and R6).

- [ ] **Step 1: The tests.** `patch_block t4-tests` (the block below), then
  `git status --short`. Expected: nothing; ` M crates/nova-doc/src/model.rs`,
  ` M crates/nova-doc/tests/std_docs.rs`, ` M std/lib.rs` and `??
  crates/nova-cli/tests/snapshots/stability__std_dom.snap`.

<!-- patch t4-tests -->
````diff
diff --git a/crates/nova-cli/tests/snapshots/stability__std_dom.snap b/crates/nova-cli/tests/snapshots/stability__std_dom.snap
new file mode 100644
index 00000000..1f3e4286
--- /dev/null
+++ b/crates/nova-cli/tests/snapshots/stability__std_dom.snap
@@ -0,0 +1,80 @@
+---
+source: crates/nova-cli/tests/stability.rs
+description: "std::dom"
+---
+pub record Element
+  (private fields)
+  impl Element
+    pub fn add_event_listener(self, kind: String, handler: fn(Event)) -> Listener
+    pub fn append_child(self, child: Element)
+    pub fn attribute(self, name: String) -> Option<String>
+    pub fn click(self)
+    pub fn first_child(self) -> Option<Element>
+    pub fn insert_before(self, child: Element, before: Option<Element>)
+    pub fn is_same(self, other: Element) -> Bool
+    pub fn next_sibling(self) -> Option<Element>
+    pub fn parent(self) -> Option<Element>
+    pub fn property(self, name: String) -> String
+    pub fn property_bool(self, name: String) -> Bool
+    pub fn query_selector(self, selector: String) -> Option<Element>
+    pub fn remove(self)
+    pub fn remove_attribute(self, name: String)
+    pub fn remove_child(self, child: Element)
+    pub fn set_attribute(self, name: String, value: String)
+    pub fn set_property(self, name: String, value: String)
+    pub fn set_property_bool(self, name: String, value: Bool)
+    pub fn set_text(self, text: String)
+    pub fn tag(self) -> String
+    pub fn text(self) -> String
+pub record Event
+  (private fields)
+  impl Event
+    pub fn key(self) -> String
+    pub fn kind(self) -> String
+    pub fn modified(self) -> Bool
+    pub fn prevent_default(self)
+    pub fn stop_propagation(self)
+    pub fn target(self) -> Option<Element>
+pub record FetchError
+  pub message: String
+pub record FetchInit
+  pub method: String
+  pub headers: [Header]
+  pub body: String
+  impl FetchInit
+    pub fn new() -> FetchInit
+pub record Header
+  pub name: String
+  pub value: String
+pub record Listener
+  (private fields)
+  impl Listener
+    pub fn remove(mut self)
+pub record Response
+  pub status: Int
+  pub ok: Bool
+  pub body: String
+pub record Timer
+  (private fields)
+  impl Timer
+    pub fn clear(self)
+pub fn body() -> Element
+pub fn console_error(message: String)
+pub fn create_element(tag: String) -> Element
+pub fn create_text(text: String) -> Element
+pub fn element_by_id(id: String) -> Option<Element>
+pub async fn fetch(url: String) -> Result<Response, FetchError>
+pub async fn fetch_with(url: String, init: FetchInit) -> Result<Response, FetchError>
+pub fn history_back()
+pub fn history_push(url: String)
+pub fn history_replace(url: String)
+pub fn location_hash() -> String
+pub fn location_href() -> String
+pub fn location_pathname() -> String
+pub fn location_search() -> String
+pub fn query_selector(selector: String) -> Option<Element>
+pub fn query_selector_all(selector: String) -> [Element]
+pub fn set_interval(ms: Int, f: fn()) -> Timer
+pub fn set_location_hash(hash: String)
+pub fn set_timeout(ms: Int, f: fn()) -> Timer
+pub fn window_add_event_listener(kind: String, handler: fn(Event)) -> Listener
diff --git a/crates/nova-doc/src/model.rs b/crates/nova-doc/src/model.rs
index 7c575d09..08af9c6c 100644
--- a/crates/nova-doc/src/model.rs
+++ b/crates/nova-doc/src/model.rs
@@ -1485,6 +1485,7 @@ mod tests {
                 "collections",
                 "core",
                 "crypto",
+                "dom",
                 "fmt",
                 "fs",
                 "http",
@@ -1530,6 +1531,39 @@ mod tests {
         );
     }
 
+    /// A module only WASM's std has, `std/dom`, is on std's site with its
+    /// signatures linked to native std's pages, and not in the package the
+    /// doc tests read (6.7b2 spec §3.2, §3.9).
+    #[test]
+    fn a_wasm_only_module_is_on_the_site_and_not_in_the_doc_tests() {
+        let Ok(d) = document_std() else {
+            panic!("std is not documented")
+        };
+        let dom = module(&d.site, "std/dom/index.html");
+        assert_eq!(dom.name, "dom");
+        let element = item(dom, "record.Element");
+        assert!(element.impls.iter().any(|i| i
+            .methods
+            .iter()
+            .any(|m| m.anchor == "record.Element.method.append_child")));
+        item(dom, "fn.fetch");
+        let query = item(dom, "fn.query_selector");
+        assert!(
+            query
+                .signature
+                .contains("<a href=\"../../std/core/index.html#type.Option\">Option</a>"),
+            "{}",
+            query.signature
+        );
+        let Ok((native, _)) = std_package() else {
+            panic!("std's doc tests have no package")
+        };
+        assert!(
+            native.modules.iter().all(|m| m.name != "dom"),
+            "dom is in the doc tests' package"
+        );
+    }
+
     #[test]
     fn a_program_documents_every_item_and_its_library_only_its_exports() {
         let dir = fresh("program");
diff --git a/crates/nova-doc/tests/std_docs.rs b/crates/nova-doc/tests/std_docs.rs
index a7492ecb..d4294524 100644
--- a/crates/nova-doc/tests/std_docs.rs
+++ b/crates/nova-doc/tests/std_docs.rs
@@ -26,7 +26,9 @@ fn std_is_documented() {
     );
 }
 
-/// Each std module's `//!` docs hold an example that runs (spec 3.5b §9.2).
+/// Each std module's `//!` docs hold an example: one that runs as a doc
+/// test (spec 3.5b §9.2), or, for `std/dom`, one that `dom_docs.rs` builds
+/// for WASM (6.7b2 spec §3.3).
 #[test]
 fn every_std_module_has_an_example() {
     let mut missing = Vec::new();
diff --git a/std/lib.rs b/std/lib.rs
index 077289f8..95ef46cf 100644
--- a/std/lib.rs
+++ b/std/lib.rs
@@ -21,10 +21,10 @@ pub const CORE: &str = include_str!("core/lib.nova");
 /// `std/crypto/lib.nova`.
 pub const CRYPTO: &str = include_str!("crypto/lib.nova");
 /// `std/dom/lib.nova`, the page of a WASM build, which a program imports.
-/// Not in [`ALL`]: only a WASM build compiles it, and the documentation
-/// site is native std's (spec
-/// `docs/superpowers/specs/2026-10-16-phase-4-2-std-dom-and-the-shim-design.md`
-/// §3.2).
+/// Only a WASM build compiles it; std's site documents it from a WASM
+/// analysis of std (spec
+/// `docs/superpowers/specs/2026-12-23-phase-6-7b2-std-dom-design.md` §3.2;
+/// ADR 0072).
 pub const DOM: &str = include_str!("dom/lib.nova");
 /// `std/fmt/lib.nova`.
 pub const FMT: &str = include_str!("fmt/lib.nova");
@@ -81,12 +81,14 @@ pub const UI_BACKEND_WASM: &str = include_str!("ui/backend/wasm.nova");
 pub const RT: &str = include_str!("rt/lib.nova");
 
 /// Every documented module, by its directory under `std/`: all but
-/// [`RT`], [`DOM`] and `std/ui`'s backend.
-pub const ALL: [(&str, &str); 22] = [
+/// [`RT`] and `std/ui`'s backend, which only std's modules see. [`DOM`] is
+/// WASM's alone.
+pub const ALL: [(&str, &str); 23] = [
     ("bytes", BYTES),
     ("collections", COLLECTIONS),
     ("core", CORE),
     ("crypto", CRYPTO),
+    ("dom", DOM),
     ("fmt", FMT),
     ("fs", FS),
     ("http", HTTP),
@@ -113,8 +115,8 @@ mod tests {
     use std::path::Path;
 
     /// Every `.nova` file under `std/` is embedded, and nothing else:
-    /// [`super::ALL`]'s, `std/rt`'s as [`super::RT`], `std/dom`'s as
-    /// [`super::DOM`], and `std/ui`'s backend's two sources.
+    /// [`super::ALL`]'s, `std/rt`'s as [`super::RT`], and `std/ui`'s
+    /// backend's two sources.
     #[test]
     fn every_std_module_is_embedded() {
         fn walk(dir: &Path, under: &str, out: &mut BTreeSet<String>) {
@@ -146,7 +148,6 @@ mod tests {
             .chain(
                 [
                     "rt/lib.nova",
-                    "dom/lib.nova",
                     "ui/backend/native.nova",
                     "ui/backend/wasm.nova",
                 ]
@@ -168,7 +169,6 @@ mod tests {
         }
         for (path, source) in [
             ("rt/lib.nova", super::RT),
-            ("dom/lib.nova", super::DOM),
             ("ui/backend/native.nova", super::UI_BACKEND_NATIVE),
             ("ui/backend/wasm.nova", super::UI_BACKEND_WASM),
         ] {
````

- [ ] **Step 2: Their failure** (decision 17). Each a command of its own:

  ```sh
  dfchk "Task 4 Step 2, before the build" && cargo build --locked --workspace
  cargo test --locked --workspace --no-run > "$P/exec67b2/t4-build.txt" 2>&1; echo "exit $?"; grep -c '^warning\|^error' "$P/exec67b2/t4-build.txt"
  dfchk "Task 4 Step 2, before nova-doc's units" && cargo test --locked -p nova-doc --lib > "$P/exec67b2/t4-red-units.txt" 2>&1; echo "exit $?"; grep '^test result\|^test .* FAILED$' "$P/exec67b2/t4-red-units.txt"
  grep -A1 'a_wasm_only_module.* panicked at' "$P/exec67b2/t4-red-units.txt" | sed 's/^thread .* panicked at/panicked at/'
  grep -A3 'std_is_one_package.* panicked at' "$P/exec67b2/t4-red-units.txt" | sed 's/^thread .* panicked at/panicked at/'
  dfchk "Task 4 Step 2, before gate and std_docs" && S --test gate --test std_docs > "$P/exec67b2/t4-red-gate.txt" 2>&1; echo "exit $?"; grep '^test result\|^test .* FAILED$' "$P/exec67b2/t4-red-gate.txt"
  grep -A2 'panicked at' "$P/exec67b2/t4-red-gate.txt" | sed 's/^thread .* panicked at/panicked at/'
  dfchk "Task 4 Step 2, before stability" && S --test stability > "$P/exec67b2/t4-red-stab.txt" 2>&1; echo "exit $?"; grep '^test result\|^test .* FAILED$' "$P/exec67b2/t4-red-stab.txt"
  grep -A1 'panicked at' "$P/exec67b2/t4-red-stab.txt" | sed 's/^thread .* panicked at/panicked at/'
  dfchk "Task 4 Step 2, before nova-std's units" && cargo test --locked -p nova-std --lib > "$P/exec67b2/t4-std.txt" 2>&1; echo "exit $?"; grep '^test result' "$P/exec67b2/t4-std.txt"
  find . -name '*.snap.new' -not -path './target/*' | wc -l
  ```

  Expected: the build `Finished`, no warning; `exit 0` and `0` (the units
  call what exists: the site lacks dom, not an API); then, as the split's
  at `0b564198` (`$P/split67b2/runs/t4-tests/red-doc.log` and
  `red-std-stab.log`): `exit 101`, `test
  model::tests::a_wasm_only_module_is_on_the_site_and_not_in_the_doc_tests
  ... FAILED`, `test
  model::tests::std_is_one_package_of_modules_primitives_and_builtins ...
  FAILED` and `test result: FAILED. 68 passed; 2 failed; 0 ignored; 0
  measured; 0 filtered out; finished in ...`; these two lines:

  ```
  panicked at crates/nova-doc/src/model.rs:1457:32:
  no page std/dom/index.html
  ```

  and these four:

  ```
  panicked at crates/nova-doc/src/model.rs:1481:9:
  assertion `left == right` failed
    left: ["bytes", "collections", "core", "crypto", "fmt", "fs", "http", "io", "json", "log", "net", "process", "regex", "strings", "sync", "task", "test", "time", "ui", "ui/html", "ui/router", "ui/ssr"]
   right: ["bytes", "collections", "core", "crypto", "dom", "fmt", "fs", "http", "io", "json", "log", "net", "process", "regex", "strings", "sync", "task", "test", "time", "ui", "ui/html", "ui/router", "ui/ssr"]
  ```

  the site's 22 modules where the units want 23; then `exit 101`, `test
  std_has_every_anchor_and_no_broken_link ... FAILED`, `test
  the_example_has_every_anchor_and_no_broken_link ... FAILED`, `test
  result: FAILED. 0 passed; 2 failed; ...` (`gate.rs`) and `test result:
  ok. 2 passed; ...` (`std_docs.rs`: dom's docs and its `//!` example since
  Task 3), and these lines:

  ```
  panicked at crates/nova-doc/tests/gate.rs:54:5:
  67 missing:
  std/dom/index.html#fn.body
  --
  panicked at crates/nova-doc/tests/gate.rs:115:5:
  67 missing:
  std/dom/index.html#fn.body
  ```

  dom's 67 anchors expected, `ALL` holding dom, on a site without its page,
  std's and the example's; then `exit 101`, `test
  std_public_signatures_match_their_snapshots ... FAILED` and `test result:
  FAILED. 2 passed; 1 failed; ...`, and these two lines:

  ```
  panicked at crates/nova-cli/tests/stability.rs:67:5:
  these pages differ from their snapshots, or have none: []; these snapshot files belong to no page, so delete them: ["tests/snapshots/stability__std_dom.snap"]. If each change is meant, update the snapshots with `INSTA_UPDATE=always cargo test -p nova-cli --test stability`, and commit the .snap files with the change.
  ```

  the snapshot present and its page not yet (decision 17; the message's
  advice is not followed: insta writes nothing here, Global Constraints);
  then `exit 0` and `test result: ok. 2 passed; ...` (`nova-std`'s units:
  `ALL` and the embedded list move together); and `0` (no `.snap.new`).
  Any other output: stop, record it in the ledger, and ask the main
  session before going on. The replay printed each line as here
  (2026-12-23): the build 5.92 s, `--no-run` 17.95 s; `nova-doc`'s units red
  in 2.01 s, `gate.rs` in 0.45 s, `std_docs.rs` green in 0.12 s,
  `stability.rs` red in 0.25 s and `nova-std`'s units green in 0.00 s, each
  with its lines above; `0`; 12,582 to 12,584 MiB.
- [ ] **Step 3: The code.** `patch_block t4-code` (the block below), then
  `git status --short`. Expected: nothing; the same four lines as Step 1.

<!-- patch t4-code -->
````diff
diff --git a/crates/nova-doc/src/model.rs b/crates/nova-doc/src/model.rs
index 08af9c6c..ea6b6c82 100644
--- a/crates/nova-doc/src/model.rs
+++ b/crates/nova-doc/src/model.rs
@@ -14,7 +14,7 @@ use nova_driver::{analyze_program, Analysis, DiskSources, Options, Program, Root
 use nova_lexer::Token;
 use nova_pm::PackageId;
 use nova_resolver::index::rank;
-use nova_resolver::{Builtin, DefKind, Definitions, ModuleId, Role, Target};
+use nova_resolver::{Builtin, CompileTarget, DefKind, Definitions, ModuleId, Role, Target};
 
 use crate::highlight::highlight;
 use crate::markdown::{self, Docs};
@@ -263,9 +263,8 @@ const STD_ENTRY: &str = "<nova doc>/main.nova";
 /// current directory), its dependencies and std (spec §5.1).
 pub fn document_package(root: &Path) -> Result<Documented, Failure> {
     let (analysis, library) = package_analysis(root, false)?;
-    let std = std_analysis()?;
     let mut packages = Ctx::new(&analysis, false, !library)?.packages();
-    packages.push(Ctx::new(&std, true, false)?.std_package());
+    packages.push(std_site_package()?);
     clash(&packages)?;
     let start = format!("{}/index.html", packages[0].name);
     let warnings = analysis.diagnostics.clone();
@@ -293,13 +292,26 @@ pub(crate) fn library_package(root: &Path) -> Result<Option<(Package, Analysis)>
     Ok(package.map(|p| (p, analysis)))
 }
 
-/// std's package, as its site documents it, and std's analysis.
+/// Native std's package, and its analysis: what the doc tests read.
 pub(crate) fn std_package() -> Result<(Package, Analysis), Failure> {
-    let std = std_analysis()?;
+    let std = std_analysis_for(CompileTarget::Native)?;
     let package = Ctx::new(&std, true, false)?.std_package();
     Ok((package, std))
 }
 
+/// std's package as its site shows it: native std's, and each module only
+/// WASM's std has (6.7b2 spec §3.2). The doc tests read [`std_package`],
+/// native std's alone.
+fn std_site_package() -> Result<Package, Failure> {
+    let (mut package, _) = std_package()?;
+    let wasm = std_analysis_for(CompileTarget::Wasm)?;
+    package
+        .modules
+        .extend(Ctx::new(&wasm, true, false)?.wasm_only_modules());
+    package.modules.sort_by(|a, b| a.name.cmp(&b.name));
+    Ok(package)
+}
+
 /// The analysis a package's site reads, of its library when it has one,
 /// else of its program (spec §5.1), and whether it is a library. Errors
 /// are a failure. Under `tests`, `std/test` is in scope, as in a test
@@ -339,7 +351,7 @@ fn package_analysis(root: &Path, tests: bool) -> Result<(Analysis, bool), Failur
 
 /// Document std alone (spec §4.1, `--std`).
 pub fn document_std() -> Result<Documented, Failure> {
-    let (package, _) = std_package()?;
+    let package = std_site_package()?;
     Ok(Documented {
         site: Site {
             packages: vec![package],
@@ -363,12 +375,14 @@ impl Sources for StdEntry {
     }
 }
 
-/// An analysis of std alone, `std/test` included (plan decision 8).
-fn std_analysis() -> Result<Analysis, Failure> {
+/// An analysis of `target`'s std alone (plan decision 8), `std/test`
+/// included for native std, which documents it (6.7b2 spec §3.2).
+fn std_analysis_for(target: CompileTarget) -> Result<Analysis, Failure> {
     let options = Options {
-        tests: true,
+        tests: target == CompileTarget::Native,
         index: true,
         module_only: true,
+        target,
         ..Options::default()
     };
     let a = analyze_program(Program::loose(Path::new(STD_ENTRY)), &StdEntry, &options)
@@ -1315,6 +1329,24 @@ impl<'a> Ctx<'a> {
             builtins,
         }
     }
+
+    /// The modules of this analysis that only WASM's std has, as std's
+    /// site documents them (6.7b2 spec §3.2): `std/dom` today. Their impls
+    /// are placed among their own modules.
+    fn wasm_only_modules(&self) -> Vec<Module> {
+        let native = |n: &str| nova_resolver::STD_MODULES.iter().any(|(m, _)| *m == n);
+        let mut pending = Vec::new();
+        let mut modules: Vec<Module> = (self.users..self.defs.module_count())
+            .map(|i| ModuleId(i as u32))
+            .filter(|&m| {
+                let n = self.defs.module_name(m);
+                !native(n) && !nova_resolver::STD_INTERNAL.contains(&n)
+            })
+            .filter_map(|m| self.module(m, &mut pending))
+            .collect();
+        self.place(&mut modules, &mut [], pending);
+        modules
+    }
 }
 
 /// The item at `page`'s `anchor`.
````

- [ ] **Step 4: The green.** Each a command of its own:

  ```sh
  dfchk "Task 4 Step 4, before the build" && cargo build --locked --workspace
  cargo test --locked --workspace --no-run > "$P/exec67b2/t4-build2.txt" 2>&1; echo "exit $?"; grep -c '^warning\|^error' "$P/exec67b2/t4-build2.txt"
  dfchk "Task 4 Step 4, before nova-doc's units" && cargo test --locked -p nova-doc --lib > "$P/exec67b2/t4-units.txt" 2>&1; echo "exit $?"; grep '^test result' "$P/exec67b2/t4-units.txt"
  dfchk "Task 4 Step 4, before the five test binaries" && S --test gate --test std_docs --test stability --test doc_test --test dom_docs > "$P/exec67b2/t4-green.txt" 2>&1; echo "exit $?"; grep '^test result' "$P/exec67b2/t4-green.txt" | awk '{p += $4; f += $6; i += $8; n += 1} END {print p, f, i, n}'
  dfchk "Task 4 Step 4, before nova-std's units" && cargo test --locked -p nova-std --lib > "$P/exec67b2/t4-std2.txt" 2>&1; echo "exit $?"; grep '^test result' "$P/exec67b2/t4-std2.txt"
  find . -name '*.snap.new' -not -path './target/*' | wc -l; ls crates/nova-cli/tests/snapshots/stability__std*.snap | wc -l
  ```

  Expected: the build `Finished`, no warning; `exit 0` and `0`; `exit 0`
  and `test result: ok. 70 passed; ...` (`nova-doc`'s units, the new unit
  among them; 2.69 s at the split's `5e92324a`); `exit 0` and `26 0 0 5`
  (`gate.rs` 2, `std_docs.rs` 2, `stability.rs` 3, `doc_test.rs` 18,
  `dom_docs.rs` 1; at the split 0.62, 0.12, 0.39, 8.32 and 0.35 s); `exit
  0` and `test result: ok. 2 passed; ...`; `0` and `24` (the 23 std
  snapshots and dom's). Any other output: stop, record it in the ledger,
  and ask the main session before going on. The replay printed
  each line as here (2026-12-23): the build 4.07 s, `--no-run` 10.41 s;
  `nova-doc`'s `70 passed` in 2.85 s; `26 0 0 5`, `doc_test` 8.63 s,
  `dom_docs` 0.35, `stability` 0.39, `gate` 0.66 and `std_docs` 0.12 s (the
  build 4.13 s first); `nova-std`'s `2 passed`; `0` and `24`; 12,573 to
  12,584 MiB.
- [ ] **Step 5: The checks** (Conventions), with this step's labels and
  prefix `4`. Expected: as the Conventions give them, the file rule
  `diffrule: 1807a61c..the working tree: 12 files: code 4, snapshot 1, std
  2, tests 5` and `diffrule: ok 12 files`, as the split's at `5e92324a`
  (its Clippy commands 2.81 and 1.45 s, `cargo doc` 2.14 s). The replay
  printed so (2026-12-23): `cargo check` 4.43 s, the two Clippy commands
  6.07 and 1.71 s, `cargo doc` 7.43 s, each `exit 0` and `0`; `cargo fmt`
  `exit 0`; the file rule's two lines; the lock; `0`; 12,573 MiB.
- [ ] **Step 6: The suite.** The build, `S` in three runs (prefix `s4`)
  and `SH > "$P/exec67b2/sh-4.txt" 2>&1` with its build, as in Task 1, Step
  6, with this step's labels; then `NV ./target/debug/nova fmt --check std
  examples selfhost; echo "exit $?"`. Expected: each build `Finished`, no
  warning; `1382 1 8` (24), `2 0 0` (22) and `1642 0 1` (75): `3026 1 9
  121`, Task 1's and the model's unit and `dom_docs`, one result line
  more, as the split's at `5e92324a` (116 and 232 s for its first and third
  runs); `0` and `1` from the two `Running` counts; the IPv6 test the one
  failure; `SH` `73 passed; 0 failed; 3 ignored` (160.58 s at the split);
  `exit 0`; no `stop`. Any other output: stop, record it in the ledger,
  and ask the main session before going on; a test failing outside the
  task's blocks is decision 27's. The replay printed each line as here
  (2026-12-23): the build 0.40 s, `--no-run` 0.90 s; `S`'s runs in 127.2,
  1.2 and 256.9 s, `3026 1 9 121`, `0` and `1`; `SH`'s build 3.63 s and `SH`
  170.66 s; `nova fmt` `exit 0`; 12,573 MiB before the third run, 12,572
  right after it and before and after `SH`.
- [ ] **Step 7: Commit.** The message:

```sh
cat > "$P/exec67b2/msg-67b2-t4.txt" <<'EOF'
feat: std/dom on std's site

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  Then `git add -A`; `git status --short` lists one `A` (the snapshot) and
  three `M`; `git commit -F "$P/exec67b2/msg-67b2-t4.txt"`, which prints `
  4 files changed, 168 insertions(+), 20 deletions(-)` and `create mode
  100644 crates/nova-cli/tests/snapshots/stability__std_dom.snap`; then `git
  diff --stat 5e92324a HEAD -- . ':(exclude)docs/superpowers'`, which
  prints nothing. The replay printed each line as here (2026-12-23): one `A`
  and three `M`; `[replay/6-7b2 04ae0b3d] feat: std/dom on std's site` at
  07:41:54 UTC, ` 4 files changed, 168 insertions(+), 20 deletions(-)` and
  the `create mode` line; nothing from the `diff`.
- [ ] **Step 8: Task 2's red, by mutant 4** (decision 17), on the committed
  tree, the first that holds every file the mutants edit. `mutants72.py`,
  the twenty entries of decision 25 (the prototype's script, adapted: its
  output under `$P/exec67b2/mut`, its cargo selections this plan's; each
  entry's edits, its runs and what each must show; the runner, which
  checks the tree clean before and after each and the disk before each,
  stops under 6,451 MiB, empties the temporary directory, and runs each
  run under a time limit of 590 s):

```sh
cat > "$P/exec67b2/mutants72.py" <<'NOVA_67B2_EOF'
#!/usr/bin/env python3
"""mutants72.py --list | --check | ID...: Phase 6.7b2's mutants (spec
docs/superpowers/specs/2026-12-23-phase-6-7b2-std-dom-design.md §5), in the
style of 6.7b's mutants71.py: the prototype's script, adapted for the plan
(its output under $P/exec67b2/mut, its cargo selections the plan's). Written
at Task 4, whose committed tree is the first to hold every file it edits,
where mutant 4 is Task 2's red; run whole at Task 6. Mutant 16 (dom_docs
without its NOVA_INDEX) is not here: with the network up it would mean the
default index, so it runs only inside the network cut, by netcut72.sh.

Run from the repository's root, in the foreground, with the env file sourced.
An entry is

    (ID, what, edits, runs, kind)

edits: (path, old, new), `old` occurring exactly once in the file; or ("rm",
path), the file removed. runs: a list of (selection, filter, expect): `cargo
test --locked <selection> -- <filter>`, built from the mutated tree. expect:
("fail", s...) the run exits non-zero and its output holds every s; ("pass",
s...) it exits 0 and holds every s. kind: "caught" (every run as expected),
"uncaught" (the spec names it so: its runs are expected to pass), or "probe"
(a form tried beyond §5, its verdict whatever the runs show).

Each mutant: the tree checked clean (`git status --porcelain` and `git diff`
empty); the temporary directory emptied, only when $TMPDIR is the
executor's own, $P/exec67b2/tmp (any other, `/tmp` or empty or unset,
stops the script there, nothing removed); the disk read, a stop under 6,451
MiB; its edits made; its runs, each under 590 s; its files restored (`git
checkout --`), and each `stability__std_dom.snap.new` insta wrote removed by
its literal path; the tree checked clean. Its line goes to $OUT/results.txt
and its log to $OUT/ID.log ($OUT is $P/exec67b2/mut)."""
import os
import shutil
import subprocess
import sys
import time

P = os.environ["P"]
OUT = os.path.join(P, "exec67b2", "mut")
MIN_MIB = 6451
DOM = "std/dom/lib.nova"
DOMRS = "crates/nova-cli/tests/dom_docs.rs"
ANCH = "crates/nova-doc/tests/common/mod.rs"
MODEL = "crates/nova-doc/src/model.rs"
ANALYZE = "crates/nova-driver/src/analyze.rs"
ANALYZE_T = "crates/nova-driver/tests/analyze.rs"
STDLIB = "std/lib.rs"
SNAP = "crates/nova-cli/tests/snapshots/stability__std_dom.snap"
SNAP_NEW = SNAP + ".new"

F = lambda name: "%s ... FAILED" % name  # noqa: E731
OK = lambda name: "%s ... ok" % name  # noqa: E731
DOMDOCS = (["--workspace", "--test", "dom_docs"], "")
DD = "every_example_in_dom_s_docs_builds_for_wasm"
GATE_STD = "std_has_every_anchor_and_no_broken_link"
GATE_EX = "the_example_has_every_anchor_and_no_broken_link"
UNIT_DOM = "a_wasm_only_module_is_on_the_site_and_not_in_the_doc_tests"
UNIT_STD = "std_is_one_package_of_modules_primitives_and_builtins"
STAB = "std_public_signatures_match_their_snapshots"
DRV1, DRV2 = "a_target_s_std_is_the_one_analysed", "a_wasm_analysis_lowers_mir"
NOVADOC_LIB = ["-p", "nova-doc", "--lib"]
GATE = ["--workspace", "--test", "gate"]
STABT = ["--workspace", "--test", "stability"]
DRV = ["--workspace", "--test", "analyze"]

ITEM1_FN = "/// import dom::{body, create_element}\n///\n/// fn main() {\n"
ITEM1_LET = '///     let list = create_element("ul")\n'
RULE2 = '''    if example
        .lines
        .iter()
        .any(|l| l.trim_start().starts_with("@test"))
    {
        return Err("an `@test` function, whose body a WASM build does not check".to_string());
    }
'''
SITE = "    let package = std_site_package()?;\n"
NATIVE = "    let package = Ctx::new(&std, true, false)?.std_package();\n    Ok((package, std))\n"
MERGED = ("    let mut package = Ctx::new(&std, true, false)?.std_package();\n"
          "    let wasm = std_analysis_for(CompileTarget::Wasm)?;\n"
          "    package\n        .modules\n        .extend(Ctx::new(&wasm, true, false)?.wasm_only_modules());\n"
          "    Ok((package, std))\n")
LOOKUP = '''                    .find(|(p, n, at, _)| *p == s.package && *n == on && *at == s.page)
                    .or_else(|| {
                        types
                            .iter()
                            .find(|(p, n, _, _)| *p == s.package && *n == on)
                    })
'''
LOOKUP_OLD = "                    .find(|(p, n, _, _)| *p == s.package && *n == on)\n"
STD_FILES = "    let std_files: Vec<FileId> = options\n        .target\n        .std_modules()\n        .iter()\n"
RESOLVE = "        nova_resolver::resolve_program_for(options.target, &module_sources, &std_files, extra_std);\n"
MIR = ("        let runtime = (options.target == Target::Wasm)\n"
       "            .then(|| crate::runtime_impls(&module, &resolved.definitions));\n"
       "        let lowered = nova_mir::lower_module_with(&module, &crate::mir_options(runtime.as_ref()));\n")


def module_example():
    """The `//!` example, its lead-in to its closing fence and the blank line after."""
    text = open(DOM, encoding="utf-8").read()
    start = text.index("//! Each example here is a program")
    end = text.index("//! ```\n//!\n", start) + len("//! ```\n//!\n")
    return text[start:end]


def block_of(owner_decl):
    """The text of the code block just above `owner_decl`, fences included."""
    text = open(DOM, encoding="utf-8").read()
    at = text.index(owner_decl)
    close = text.rindex("```\n", 0, at)
    opened = text.rindex("```nova\n", 0, close)
    line = text.rindex("\n", 0, opened) + 1
    return text[line:close + 4]


# Mutant 7's probe test: three of dom's examples, the counter, fetch_with
# and set_timeout's, analysed for WASM with MIR, as `nova check --target
# wasm` lowers them.
PROBE7 = r'''
#[test]
fn probe_mutant_7_dom_programs_lower_for_wasm() {
    let counter = "import dom\n\nrecord Count { n: Int }\n\nfn main() {\n    let label = create_element(\"p\")\n    let mut count = Count { n: 0 }\n    body().add_event_listener(\n        \"click\",\n        |e: Event| {\n            count.n = count.n + 1\n            label.set_text(\"${count.n} clicks\")\n        },\n    )\n    body().append_child(label)\n}\n";
    let fetch = "import dom::{FetchInit, Header, fetch_with}\n\nasync fn main() {\n    let mut init = FetchInit::new()\n    init.method = \"POST\"\n    init.headers = [Header { name: \"Content-Type\", value: \"text/plain\" }]\n    match fetch_with(\"/api/notes\", init).await {\n        Ok(r) => println(\"${r.status}: ${r.body}\")\n        Err(e) => println(\"no reply: ${e.message}\")\n    }\n}\n";
    let timer = "import dom::{set_timeout}\n\nfn main() {\n    let t = set_timeout(10, || println(\"later\"))\n    t.clear()\n}\n";
    let mut found = Vec::new();
    for (name, src) in [("counter", counter), ("fetch_with", fetch), ("timer", timer)] {
        let path = format!("probe7/{name}.nova");
        let wasm = Options {
            target: Target::Wasm,
            ..Options::default()
        };
        let a = analyze(Path::new(&path), &mem(&[(&path, src)]), &wasm).unwrap();
        println!("probe 7: {name}: {:?}", codes(&a));
        if !a.diagnostics.is_empty() {
            found.push(format!("{name}: {:?}", codes(&a)));
        }
    }
    assert!(found.is_empty(), "probe 7: {found:?}");
}
'''
PROBE7_AT = "#[test]\nfn with_tests_a_test_body_is_checked() {\n"


def mutants():
    m1 = block_of("pub fn create_element(")
    return [
        ("1", "create_element(3) in create_element's example",
         [(DOM, ITEM1_LET, '///     let list = create_element(3)\n')],
         [(DOMDOCS[0], "", ("fail", F(DD), "(pub fn create_element)", "E0010"))], "caught"),
        ("2", "create_element's example inside an @test function, `fn main() {}` beside it",
         [(DOM, ITEM1_FN, "/// import dom::{body, create_element}\n///\n/// fn main() {}\n///\n/// @test fn t() {\n")],
         [(DOMDOCS[0], "", ("fail", F(DD), "(pub fn create_element)", "an `@test` function"))], "caught"),
        ("2b", "rule 2 dropped, mutant 2's @test with mutant 1's error inside (the rule's reason)",
         [(DOMRS, RULE2, ""),
          (DOM, ITEM1_FN, "/// import dom::{body, create_element}\n///\n/// fn main() {}\n///\n/// @test fn t() {\n"),
          (DOM, ITEM1_LET, '///     let list = create_element(3)\n')],
         [(DOMDOCS[0], "", ("pass", OK(DD)))], "probe"),
        ("3", "dom dropped from the site: document_std back to std_package()",
         [(MODEL, SITE, "    let (package, _) = std_package()?;\n")],
         [(GATE, GATE_STD, ("fail", F(GATE_STD), "67 missing", "std/dom/index.html#fn.body")),
          (NOVADOC_LIB, "model::tests::", ("fail", F("model::tests::" + UNIT_DOM), F("model::tests::" + UNIT_STD))),
          (STABT, STAB, ("fail", F(STAB), "tests/snapshots/stability__std_dom.snap"))], "caught"),
        ("4", "the anchors' lookup reverted, dom in ALL",
         [(ANCH, LOOKUP, LOOKUP_OLD)],
         [(GATE, GATE_STD, ("fail", F(GATE_STD), "std/dom/index.html#record.Response.method.ok",
                            "std/dom/index.html#record.Response.method.text"))], "caught"),
        ("5", "a dom:: path in create_element's example",
         [(DOM, ITEM1_LET, '///     let list = dom::create_element("ul")\n')],
         [(DOMDOCS[0], "", ("fail", F(DD), "(pub fn create_element)", "E0900"))], "caught"),
        ("6", "the target ignored by analyze_program's std and resolver",
         [(ANALYZE, STD_FILES, "    let std_files: Vec<FileId> = nova_resolver::STD_MODULES\n        .iter()\n"),
          (ANALYZE, RESOLVE, "        nova_resolver::resolve_program(&module_sources, &std_files, extra_std);\n")],
         [(DRV, DRV1, ("fail", F(DRV1), "E0092")),
          (NOVADOC_LIB, "model::tests::", ("fail", F("model::tests::" + UNIT_DOM), F("model::tests::" + UNIT_STD))),
          (GATE, GATE_STD, ("fail", F(GATE_STD), "std/dom/index.html")),
          (STABT, STAB, ("fail", F(STAB), "tests/snapshots/stability__std_dom.snap"))], "caught"),
        ("7", "the target ignored by MIR: lower_module, no runtime for WASM",
         [(ANALYZE, MIR, "        let lowered = nova_mir::lower_module(&module);\n")],
         [(DRV, "a_", ("pass", OK(DRV1), OK(DRV2)))], "uncaught"),
        ("7p", "mutant 7 with a probe test: three dom programs analysed for WASM with MIR",
         [(ANALYZE, MIR, "        let lowered = nova_mir::lower_module(&module);\n"),
          (ANALYZE_T, PROBE7_AT, PROBE7.lstrip("\n") + "\n" + PROBE7_AT)],
         [(DRV, "probe_mutant_7 --nocapture", ("pass", "probe 7: counter:"))], "probe"),
        ("7c", "control: the probe test alone, with §3.1's runtime",
         [(ANALYZE_T, PROBE7_AT, PROBE7.lstrip("\n") + "\n" + PROBE7_AT)],
         [(DRV, "probe_mutant_7 --nocapture", ("pass", "probe 7: counter: []", "probe 7: fetch_with: []",
                                                "probe 7: timer: []"))], "probe"),
        ("8", "dom merged into std_package(), the doc tests' package",
         [(MODEL, NATIVE, MERGED)],
         [(["--workspace", "--test", "doc_test"], "doc_std_runs",
           ("fail", F("doc_std_runs_stds_doc_tests_inside_a_project_or_not")))], "caught"),
        ("9a", "the snapshot changed: body() -> Element2",
         [(SNAP, "pub fn body() -> Element\n", "pub fn body() -> Element2\n")],
         [(STABT, STAB, ("fail", F(STAB), '["std_dom"]'))], "caught"),
        ("9b", "the snapshot deleted", [("rm", SNAP)],
         [(STABT, STAB, ("fail", F(STAB), '["std_dom"]'))], "caught"),
        ("10", "import dom dropped from the module example",
         [(DOM, "//! import dom\n//!\n//! // What the click", "//! // What the click")],
         [(DOMDOCS[0], "", ("fail", F(DD), "(the module)", "E0001"))], "caught"),
        ("11", "Listener.remove's example on a `let`",
         [(DOM, "    ///     let mut listener = window_add_event_listener(\n",
           "    ///     let listener = window_add_event_listener(\n")],
         [(DOMDOCS[0], "", ("fail", F(DD), "(pub fn remove)", "E0060"))], "caught"),
        ("12a", "create_element's example as an `ignore` block",
         [(DOM, "/// ```nova\n" + ITEM1_FN[:-len("///\n/// fn main() {\n")],
           "/// ```nova,ignore\n" + ITEM1_FN[:-len("///\n/// fn main() {\n")])],
         [(DOMDOCS[0], "", ("fail", F(DD), "(pub fn create_element)", "not a plain `nova` block", "Ignored"))],
         "caught"),
        ("12b", "create_element's example as a `nova,fixed,target=wasm` block",
         [(DOM, "/// ```nova\n" + ITEM1_FN[:-len("///\n/// fn main() {\n")],
           "/// ```nova,fixed,target=wasm\n" + ITEM1_FN[:-len("///\n/// fn main() {\n")])],
         [(DOMDOCS[0], "", ("fail", F(DD), "(pub fn create_element)", "not a plain `nova` block", "Example("))],
         "caught"),
        ("13", "the scan reading `//!` alone",
         [(DOMRS, '        rest.strip_prefix("///").map(|text| ("///", text))\n', "        None\n")],
         [(DOMDOCS[0], "", ("fail", F(DD), "1 example(s) in its `//!` docs and 0 on its items"))], "caught"),
        ("14", "dom dropped from ALL",
         [(STDLIB, '    ("dom", DOM),\n', ""), (STDLIB, "pub const ALL: [(&str, &str); 23]", "pub const ALL: [(&str, &str); 22]")],
         [(["-p", "nova-std", "--lib"], "", ("fail", F("tests::every_std_module_is_embedded")))], "caught"),
        ("15", "the `//!` example removed",
         [(DOM, module_example(), "")],
         [(["--workspace", "--test", "std_docs"], "",
           ("fail", F("every_std_module_has_an_example"), "1 module(s) without an example in their `//!` docs: std/dom"))],
         "caught"),
    ], m1


def sh(cmd, env=None, limit=590):
    start = time.time()
    try:
        r = subprocess.run(cmd, capture_output=True, text=True, timeout=limit, env=env)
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


def apply(edits, check_only=False):
    texts = {}
    removed = []
    for e in edits:
        if e[0] == "rm":
            if not os.path.isfile(e[1]):
                return "%s: no such file" % e[1]
            removed.append(e[1])
            continue
        path, old, new = e
        text = texts.get(path) or open(path, encoding="utf-8").read()
        n = text.count(old)
        if n != 1:
            return "%s: %r occurs %d times" % (path, old[:60], n)
        texts[path] = text.replace(old, new)
    if not check_only:
        for path, text in texts.items():
            open(path, "w", encoding="utf-8", newline="").write(text)
        for path in removed:
            os.remove(path)
    return None


def restore(edits):
    tracked = sorted({e[1] if e[0] == "rm" else e[0] for e in edits})
    if os.path.isfile(SNAP_NEW):
        os.remove(SNAP_NEW)
    if tracked:
        sh(["git", "checkout", "--"] + tracked)


def tmp_clean():
    tmp = os.environ.get("TMPDIR", "")
    if not tmp or os.path.realpath(tmp) != os.path.realpath(os.environ["P"] + "/exec67b2/tmp"):
        sys.exit("mutants72.py: TMPDIR (%r) is not the executor's, $P/exec67b2/tmp: stop; nothing removed" % tmp)
    for name in os.listdir(tmp):
        full = os.path.join(tmp, name)
        if os.path.isdir(full) and not os.path.islink(full):
            shutil.rmtree(full)
        else:
            os.remove(full)


def main():
    args = sys.argv[1:]
    table, _ = mutants()
    if args == ["--list"]:
        print(len(table), "mutants:", " ".join(m[0] for m in table))
        return 0
    if args == ["--check"]:
        bad = [(m[0], apply(m[2], True)) for m in table if apply(m[2], True)]
        print(bad or "mutants: each edit's old text of the %d mutants is there as asked" % len(table))
        return 1 if bad else 0
    unknown = [a for a in args if a not in {m[0] for m in table}]
    if not args or unknown:
        print("usage: mutants72.py --list | --check | ID...; unknown:", unknown)
        return 1
    os.makedirs(OUT, exist_ok=True)
    for mid, what, edits, runs, kind in [m for m in table if m[0] in args]:
        if not clean():
            print("tree not clean before", mid)
            return 1
        tmp_clean()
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
            for sel, filt, expect in runs:
                rc, out, secs = sh(["cargo", "test", "--locked"] + sel + (["--"] + filt.split() if filt else []))
                want = expect[0]
                found = all(s in out for s in expect[1:])
                ok = (rc != 0 and found) if want == "fail" else (rc == 0 and found)
                verdicts.append(ok)
                log.append("## %s -- %s: rc %d, %.1f s, want %s, %s" % (" ".join(sel), filt, rc, secs, want,
                                                                        "as expected" if ok else "NOT as expected"))
                log.append(out)
        restore(edits)
        tidy = clean()
        secs = time.time() - start
        if kind == "probe":
            verdict = "probe: " + ("as tried" if all(v is True for v in verdicts) else "NOT as tried")
        elif kind == "uncaught":
            verdict = "uncaught, as the spec allows" if all(v is True for v in verdicts) else "CAUGHT or failed"
        else:
            verdict = "caught, as expected" if all(v is True for v in verdicts) else "UNEXPECTED"
        shown = " + ".join("%s:%s" % (s[-1], f.split()[0] if f else "all") for s, f, _ in runs)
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
NOVA_67B2_EOF
```

  Then, each a command of its own:

  ```sh
  python3 -I -m py_compile "$P/exec67b2/mutants72.py"; echo "exit $?"
  python3 -I "$P/exec67b2/mutants72.py" --list
  python3 -I "$P/exec67b2/mutants72.py" --check
  dfchk "Task 4 Step 8, before mutant 4" && timeout 590 python3 -I "$P/exec67b2/mutants72.py" 4; git status --short
  grep -A9 '^9 missing:$' "$P/exec67b2/mut/4.log"
  ```

  Expected: `exit 0`; `20 mutants: 1 2 2b 3 4 5 6 7 7p 7c 8 9a 9b 10 11
  12a 12b 13 14 15`; `mutants: each edit's old text of the 20 mutants is
  there as asked` (this plan's draft ran `--list` and `--check` so on
  `5e92324a`'s and `4008dbce`'s files, read with `git show`, and ran no
  mutant); then mutant 4's line, tab-separated, `4`, `the anchors' lookup
  reverted, dom in ALL`, `gate:std_has_every_anchor_and_no_broken_link`,
  `caught, as expected [ok]`, its time (1.8 s in the prototype) and `tree
  clean`; nothing from `git status --short`; and these ten lines, as the
  split's throwaway at `5e92324a` (`$P/split67b2/runs/t2-tests/red-mutant4.log`):

  ```
  9 missing:
  std/dom/index.html#record.Response.method.html
  std/dom/index.html#record.Response.method.json
  std/dom/index.html#record.Response.method.json_body
  std/dom/index.html#record.Response.method.not_found
  std/dom/index.html#record.Response.method.ok
  std/dom/index.html#record.Response.method.redirect
  std/dom/index.html#record.Response.method.text
  std/dom/index.html#record.Response.method.to_bytes
  std/dom/index.html#record.Response.method.with_cookie
  ```

  with the old lookup, the first `Response` in `ALL`'s order is dom's, so
  every method of http's `impl Response` is expected on dom's page (spec
  §3.4; nine, where the spec named `ok` and `text`: amendment item 2).
  The mutant's line goes to `$P/exec67b2/mut/results.txt`, which Task 6
  reads again. A mutant `UNEXPECTED` is recorded in the ledger with its log
  and goes to the user; nothing is changed to make it pass. The replay
  printed each line as here (2026-12-23), the script written from this
  plan's here-document as the replay's text had it, before fix pass 1's
  `TMPDIR` check in `tmp_clean()`, which prints nothing when `TMPDIR` is
  right (decision 34): `exit 0`; the list; the
  check; mutant 4 `caught, as expected [ok]` in 2.1 s, `tree clean`;
  nothing; the ten lines; 12,572 MiB.

### Task 5: ADR 0072, the READMEs, and the notes for 6.7b2

**Files:** create `docs/adr/0072-the-dom-module-in-std-s-documentation.md`
(362 lines: Status with M1, N1 to N6 and the approval in the user's words;
Context; Decision in eleven sections, §8 the departures, §9 the figures,
§10 the mutants, the two uncaught named; Consequences; References, this
plan's path among them); modify `README.md` and
`crates/nova-cli/README.md` (+2 -2 and +2 -3: the sentences that said dom
is not on the site, rewritten in place, R15), `CHANGELOG.md`
(`[Unreleased]`, under Added, one bullet after 6.7b's, ending "(6.7b2, ADR
0072)"; +4), `docs/phase-6-plan.md` (+23: the 6.7b2 note after 6.7b's),
`nova-spec/00-MASTER-SPEC.md` (+9: a Phase-6 note after 6.7b's),
`docs/adr/0047-phase-4-boundary.md` (+6), `docs/adr/0062-phase-6-scope.md`
(+4), `docs/adr/0064-the-stability-promise.md` (+6: two notes, under its
snapshots and under its 6.7 list), `docs/adr/0070-rust-docs-and-6-7-in-three.md`
(+5) and `docs/adr/0071-the-error-index-and-its-link.md` (+5): dated
notes, not edits (spec §3.8, §8). 11 files, 428 lines added, 5 removed.
`docs/stability.md` is unchanged (R16). No build or test reads them
(decision 19): the suite does not run; Task 6's holds them. They come
before the review (spec §7), so the review reads them too.

- [ ] **Step 1: The message and the records' scripts.**

```sh
cat > "$P/exec67b2/msg-67b2-t5.txt" <<'EOF'
docs: ADR 0072, the READMEs, and the notes for 6.7b2

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  `redate.sh`, the records' own days (decision 18; the split's, byte for
  byte: 6.7b's, for 6.7b2's nine places and five lines of history):

```sh
cat > "$P/exec67b2/redate.sh" <<'NOVA_67B2_EOF'
#!/usr/bin/env bash
# redate.sh [--check] DATE: date 6.7b2's records DATE (YYYY-MM-DD, the commit's
# day in UTC): ADR 0072's Status and each dated note take the day of the
# commit that writes them. The split carries the placeholder 2026-12-.. in
# each place; this script writes DATE there (DATE may also be the placeholder
# itself). 6.7b's redate.sh, for 6.7b2's nine places and history:
#   ADR 0072's Status, "Accepted (DATE). Branch `...`"; the plan's 6.7b2 note,
#   "**Amended DATE (6.7b2, branch `...`,"; and the notes "**Amended DATE
#   (branch `...`, ADR" in the master spec, ADR 0047, ADR 0062, ADR 0064
#   (two: under its stability snapshots and under its 6.7 list), ADR 0070
#   and ADR 0071. The CHANGELOG's entry and the two READMEs carry no day.
# Each place is found by the words around it, never by its date alone, and
# rewritten whatever date (or placeholder) it holds, so the script can run
# again; with --check nothing is written, and a place holding another value
# than DATE fails. Then it checks, against 1807a61c (the spec's commit), over
# the eleven records alone: each place holds DATE; no line the records remove
# holds a date; and every other date in the lines they add is history, each
# found by its own words and exactly as written, whatever DATE is: in ADR 0072
# the spec's approval, the prototype's measures and the user's two
# brainstorms (2026-12-20 and 2026-12-23); in the plan's note the
# prototype's measures. Dates in file names (DATE-phase-...) are names, not
# dates. A removed line that holds a date is named by its file and the date,
# never by its text. Run from the repository's root. BASE72 names another
# base.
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
BASE = os.environ.get("BASE72", "1807a61c")
DATE = r"\d{4}-\d{2}-\d{2}"
OWN = r"\d{4}-\d{2}-\d{2}|2026-12-\.\."
B = re.escape("`claude/loving-archimedes-frtf5q-67b2`")
ADR, PLAN, CL = "docs/adr/0072-the-dom-module-in-std-s-documentation.md", "docs/phase-6-plan.md", "CHANGELOG.md"
RM, RC, MS = "README.md", "crates/nova-cli/README.md", "nova-spec/00-MASTER-SPEC.md"
A47, A62, A64, A70, A71 = ("docs/adr/0047-phase-4-boundary.md", "docs/adr/0062-phase-6-scope.md",
                           "docs/adr/0064-the-stability-promise.md", "docs/adr/0070-rust-docs-and-6-7-in-three.md",
                           "docs/adr/0071-the-error-index-and-its-link.md")
NOTE = r"(?m)^([ \t]*\*\*Amended )(%s)( \(branch %s, ADR(?: 0072\):\*\*.*)?)$" % (OWN, B)
FILES = [ADR, CL, RM, RC, PLAN, MS, A47, A62, A64, A70, A71]
PLACES = [
    ("ADR 0072's Status", ADR, r"(?m)^(Accepted \()(%s)(\)\. Branch %s)$" % (OWN, B), 1),
    ("the plan's 6.7b2 note", PLAN, r"(?m)^(\*\*Amended )(%s)( \(6\.7b2, branch %s,)$" % (OWN, B), 1),
    (f"the note in {MS}", MS, NOTE, 1),
    (f"the note in {A47}", A47, NOTE, 1),
    (f"the note in {A62}", A62, NOTE, 1),
    (f"the notes in {A64}", A64, NOTE, 2),
    (f"the note in {A70}", A70, NOTE, 1),
    (f"the note in {A71}", A71, NOTE, 1),
]
# History, each by its words: (file, pattern whose groups are its dates, the dates in order, how many).
G = "(%s)" % DATE
HISTORY = [
    (ADR, r"which the user approved on %s with R1 to R20" % G, ("2026-12-23",), 1),
    (ADR, r"the prototype on one\nLinux machine on %s, and name no CI run" % G, ("2026-12-23",), 1),
    (ADR, r"From 6\.7b's brainstorm of %s,\*\* recorded in ADR 0071" % G, ("2026-12-20",), 1),
    (ADR, r"From 6\.7b2's brainstorm of %s:\*\* \*\*N1\*\*" % G, ("2026-12-23",), 1),
    (PLAN, r"measured in the prototype\non Linux on %s\. This plan's" % G, ("2026-12-23",), 1),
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
NOVA_67B2_EOF
```

  `cites72.py`, the records' citations (the split's, its rows as the main
  session fixed them, decision 10; its docstring's ADR 0047 citation
  `:170-184` here, where the split's still says `:169-184`):

```sh
cat > "$P/exec67b2/cites72.py" <<'NOVA_67B2_EOF'
#!/usr/bin/env python3
"""cites72.py: the citation check of 6.7b2's records (6.7b's cites71.py,
its copy adapted: BASE, RECORDS, ROWS, NOT_PATHS, ABSENT, LATER; the cited
lines read at BASE, main's lines, as the records cite them), run from the
repository's root.

Usage: python3 -I cites72.py

Every backticked `path:line` (or `:line`, `:a-b`) in the lines the records
add against BASE (1807a61c, the spec's commit on main's 2e754929; the
whole file for one BASE lacks, ADR 0072), in order, record by record, is a
row of ROWS: (the record, the citation's text, the file it names, words
that must occur in the cited lines). A bare `:line` names the record's
subject as its sentence does: in ADR 0072, ADR 0047's (`:86`, `:170-184`,
`:466`), ADR 0062's (`:157-159`) and ADR 0064's (`:104-110`, `:427-428`);
in ADR 0047's and the plan's notes, their own file. Each row's lines are
read in BASE's file; each row also says whether the working tree's lines
are the same. Each row's file must exist, its lines must exist, the first
and last cited lines must not be blank, and every word must occur within
the cited lines. A citation in a record not in ROWS, or out of order,
fails. Then every backticked path the records add (a word with a `/`)
must exist in the working tree, but NOT_PATHS, ABSENT and LATER (the plan,
which its own commit adds). Prints each row and a last line `cites: ok N,
paths M` or `cites: FAILED`.
"""
import glob
import os
import re
import subprocess
import sys

BASE = "1807a61c"
ADR, PLAN, STAB = "docs/adr/0072-the-dom-module-in-std-s-documentation.md", "docs/phase-6-plan.md", "docs/stability.md"
A47, A62, A64 = ("docs/adr/0047-phase-4-boundary.md", "docs/adr/0062-phase-6-scope.md",
                 "docs/adr/0064-the-stability-promise.md")
RECORDS = [ADR, "CHANGELOG.md", "README.md", "crates/nova-cli/README.md", PLAN, "nova-spec/00-MASTER-SPEC.md", A47, A62,
           A64, "docs/adr/0070-rust-docs-and-6-7-in-three.md", "docs/adr/0071-the-error-index-and-its-link.md"]
GATE3 = ["3. **Documentation 100%:** std's documentation tests cover every public", "module, `std/dom` included;"]
BUILT = ["`std/dom` in the documentation tests and on std's", "its examples built for WASM, not run;"]
ROW86 = ["| `std/dom` on std's documentation site |", "left out: the site documents native std"]
SITE = ["#### `std/dom` on std's site: decided, a pointer to its source", "`std/dom` is not in `ALL`",
        "on the site goes to the backlog."]
BACKLOG = ["**Decided here:** `std/dom` on std's documentation site"]
ROWS = [
    (ADR, "`docs/phase-6-plan.md:54-55`", PLAN, GATE3),
    (ADR, "`docs/phase-6-plan.md:808-832`", PLAN, ["### 6.7 — Documentation 100%", "Two pull requests, in order"] + BUILT),
    (ADR, "`:86`", A47, ROW86),
    (ADR, "`:170-184`", A47, SITE),
    (ADR, "`:466`", A47, BACKLOG),
    (ADR, "`:157-159`", A62, ["6. **Documentation 100%** (P5)", "std's documentation on the site, with `std/dom`",
                              "off ADR 0047's backlog"]),
    (ADR, "`docs/phase-6-plan.md:331-332`", PLAN, ["6. **Documentation 100% (P5), each part held:** std with `std/dom`",
                                                   "(amending ADR 0047"]),
    (ADR, "`:104-110`", A64, ["std's public API on both targets,", "`std/dom` included"]),
    (ADR, "`docs/stability.md:12-15`", STAB, ["2. **std's public API, on both targets,**", "`std/dom` on WebAssembly too."]),
    (ADR, "`:427-428`", A64, ["**What the outline does not hold:**", "`std/dom` until 6.7a documents it"]),
    (ADR, "`:170-184`", A47, SITE),
    (ADR, "`docs/phase-6-plan.md:811-812`", PLAN, BUILT),
    # "a public API change of a crate the promise leaves out": the Rust crates' item.
    (ADR, "`docs/stability.md:66-67`", STAB, ["- **The Rust crates** (`nova-*` on crates.io)",
                                              "their API changes with every release."]),
    # ADR 0047's note cites ADR 0047's own lines; the plan's 6.7b2 note the plan's.
    (PLAN, "`:54-55`", PLAN, GATE3),
    (PLAN, "`:811-812`", PLAN, BUILT),
    (A47, "`:86`", A47, ROW86),
    (A47, "`:466`", A47, BACKLOG),
]
NOT_PATHS = {"claude/loving-archimedes-frtf5q-67b2",
             "std/dom/index.html", "../../std/core/index.html#type.Option",  # pages of the site, not files here
             "//!"}  # the doc comment's prefix
# Short names, as the ADR's lines-per-file list writes them beside `model.rs`.
SHORT = {"common/mod.rs": "crates/nova-doc/tests/common/mod.rs"}
REPOS = ("https://",)
ABSENT = set()
LATER = {"docs/superpowers/plans/2026-12-23-phase-6-7b2-std-dom.md"}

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
        p = SHORT.get(w, w[2:] if w.startswith("./") else w)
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
NOVA_67B2_EOF
```

  `recchk72.py`, the records' rule (the split's, its docstring naming
  Task 4's commit as the base):

```sh
cat > "$P/exec67b2/recchk72.py" <<'NOVA_67B2_EOF'
#!/usr/bin/env python3
"""recchk72.py [FILE]...: the hash and privacy checks of 6.7b2's eleven
records (6.7b's recchk71.py, its copy adapted: MAIN, BRANCH, FILES; with
PLACEHOLDER_OK=1, the split's form, the date placeholder is counted, not
failed: redate.sh --check holds where it stands), run from the repository's root, before the records commit. It reads
the lines the records add against BASE, HEAD (Task 4's commit) unless
BASE72 names another (every line of an untracked file too), and every line
of each FILE given (the commit's message, its two trailer lines skipped).

hash: every word of 7 to 40 hex digits is a commit on `main` at the
  branch's base (an ancestor of 2e754929) named by 8 characters.
privacy: no local or scratch path, no branch but the records' own, no
  email, no model identifier or session link, no token, and no person's
  name built from git or the owner's login, but in a pull request's
  reference, `<owner>/nova#<number>`, or the repository's own name.
pending: no "(pending)", "pending)" or "filled at execution", no
  `<CI_RUN>`, and no date placeholder `2026-12-..`.
files: exactly the eleven record files differ from BASE: each of them is
  changed or untracked, and no other file is.
Prints what it found and `recchk: ok` or `recchk: FAILED`. A failing line
is named by its file, its line number and the rule, never by its text.
"""
import os
import re
import subprocess
import sys

BASE = os.environ.get("BASE72", "HEAD")
MAIN = "2e754929"
BRANCH = "claude/loving-archimedes-frtf5q-67b2"
FILES = {"docs/adr/0072-the-dom-module-in-std-s-documentation.md", "CHANGELOG.md", "README.md",
         "crates/nova-cli/README.md", "docs/phase-6-plan.md", "nova-spec/00-MASTER-SPEC.md",
         "docs/adr/0047-phase-4-boundary.md", "docs/adr/0062-phase-6-scope.md",
         "docs/adr/0064-the-stability-promise.md", "docs/adr/0070-rust-docs-and-6-7-in-three.md",
         "docs/adr/0071-the-error-index-and-its-link.md"}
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
NOVA_67B2_EOF
```

  and `thai72.py`, the user's words in ADR 0072 against the spec's §11 and
  the main session's record (the split's, its Thai range written as its
  characters):

```sh
cat > "$P/exec67b2/thai72.py" <<'NOVA_67B2_EOF'
#!/usr/bin/env python3
"""thai72.py: ADR 0072's quotes of the user's words, byte for byte (6.7b's
thai71.py, its copy adapted; the Thai range written as its characters, as
thai71.py has it). Run from the repository's root; RECORD names
the main session's record of the user's answers.

The quotes' sources: the spec's §11 for M1 and N1 to N6 (each "**<label>**"
then its quote) and its answer on the spec ("**On the spec:**" then its
quote). In ADR 0072 each quote follows its label, `**<label>**`, the
approval "**On the spec:**": each must be there once, the same bytes
(whitespace read as one space, as a quote may break across lines). Each
quote must also be in RECORD, the same bytes, once whitespace is read the
same way. Every run of Thai in ADR 0072 must lie inside one of those
quotes or the intro's "(แนะนำ)". Prints a line a quote and `thai: ok 8` or
`thai: FAILED`."""
import os
import re
import sys

SPEC = "docs/superpowers/specs/2026-12-23-phase-6-7b2-std-dom-design.md"
ADR = "docs/adr/0072-the-dom-module-in-std-s-documentation.md"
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


LABELS = ["M1"] + [f"N{n}" for n in range(1, 7)]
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
    print(f"{'ok' if ok else 'FAIL'} {label}: {len(q.encode('utf-8'))} bytes, in ADR 0072 {found} time(s), "
          f"in the record {inrec} time(s)")
spans = [(m.start(), m.end()) for q in quotes + ['"(แนะนำ)"'] for m in re.finditer(re.escape(q), flat)]
stray = [m.group(0) for m in THAI.finditer(flat) if not any(a < m.start() and m.end() < b for a, b in spans)]
if stray:
    print(f"FAIL Thai outside the quotes in ADR 0072: {len(stray)} runs")
    bad += 1
print(f"thai: ok {len(quotes)}" if not bad else f"thai: FAILED ({bad})")
sys.exit(1 if bad else 0)
NOVA_67B2_EOF
```

  Then, each a command of its own: `bash -n "$P/exec67b2/redate.sh"; echo
  "exit $?"`, `python3 -I -m py_compile "$P/exec67b2/cites72.py"
  "$P/exec67b2/recchk72.py" "$P/exec67b2/thai72.py"; echo "exit $?"` and
  `test -s "$P/s65-answers.md"; echo "exit $?"` (the record `thai72.py`
  reads). Expected: `exit 0` three times. The split ran the four on its
  last commit, its tree clean, on 2026-12-23: `redate: ok 9 places, 5
  history` (`--check 2026-12-..`), and on a day written and checked then
  restored (`$P/split67b2/runs/t5-records/redate-write.log`), `thai: ok 8`
  and, with the split's form (`BASE72=HEAD~1 PLACEHOLDER_OK=1` and the
  split's message), `recchk: 431 lines read, ... 9 date placeholders` and
  `recchk: ok`; without the placeholder allowance, `recchk: FAILED (9)`, the
  nine placeholders; and, after the main session's re-cut (`4008dbce`,
  decision 10), `cites: ok 17, paths 24`. The replay printed so
  (2026-12-23), the message and each script byte for byte the draft's
  then (fix pass 1 has since changed `cites72.py`'s docstring citation
  alone, `:169-184` to `:170-184`): `exit 0` three times.
- [ ] **Step 2: The records.** `patch_block t5-records` (the block below),
  then `git status --short`. Expected: nothing; ten ` M` lines and `??
  docs/adr/0072-the-dom-module-in-std-s-documentation.md`.

<!-- patch t5-records -->
````diff
diff --git a/CHANGELOG.md b/CHANGELOG.md
index 8fd51d84..0fa66c89 100644
--- a/CHANGELOG.md
+++ b/CHANGELOG.md
@@ -148,6 +148,10 @@ changes yet.
   https://sakeerin.github.io/nova/errors/E0010.html`, and the language
   server sends it as `codeDescription`; the link answers once the site is
   published (6.7b, ADR 0071).
+- **`std/dom` on std's documentation site:** its page in `nova doc --std`
+  and every project's `nova doc`, with signatures linked to std's other
+  pages, examples that CI builds for WebAssembly, and its outline among
+  the stability snapshots (6.7b2, ADR 0072).
 
 ### Changed
 
diff --git a/README.md b/README.md
index 73ff2d33..916da29f 100644
--- a/README.md
+++ b/README.md
@@ -112,8 +112,8 @@ element builders a `view { … }` calls), `import ui::router` (`Router`,
 `HistoryRouter`, `link` and `navigate`) and, natively, `import ui::ssr`
 (`serve`, `page` and `Dist`, for the server). std's documentation site
 documents all four. `import dom`, the WASM-only layer beneath them
-(elements, listeners, `location` and `history`, timers, `fetch`), is not
-on the site: its documentation is its source, `std/dom/lib.nova`.
+(elements, listeners, `location` and `history`, timers, `fetch`), is on
+the site too, with examples built for WebAssembly.
 
 Two examples put it together: `examples/06-counter-spa`, a counter written
 as a component, runs with `nova dev` in its directory; and
diff --git a/crates/nova-cli/README.md b/crates/nova-cli/README.md
index c648631b..0cc974b4 100644
--- a/crates/nova-cli/README.md
+++ b/crates/nova-cli/README.md
@@ -67,9 +67,8 @@ nova run
 A program imports what it uses: `ui` (signals, effects, `mount`,
 `hydrate`), `ui::html` (the element builders `view { … }` calls),
 `ui::router` and, natively, `ui::ssr`; std's documentation site,
-attached to each GitHub release, documents them. `dom`, the WASM-only
-layer beneath them, is not on the site: read
-[`std/dom/lib.nova`](https://github.com/Sakeerin/nova/blob/main/std/dom/lib.nova).
+attached to each GitHub release, documents them, and `dom`, the WASM-only
+layer beneath them.
 The repository's
 [`examples/06-counter-spa`](https://github.com/Sakeerin/nova/tree/main/examples/06-counter-spa)
 and
diff --git a/docs/adr/0047-phase-4-boundary.md b/docs/adr/0047-phase-4-boundary.md
index 25915829..8a89d2da 100644
--- a/docs/adr/0047-phase-4-boundary.md
+++ b/docs/adr/0047-phase-4-boundary.md
@@ -183,6 +183,12 @@ the site, and point at `std/dom/lib.nova`. `std/ui` and its modules, which
 the site documents, are the surface a program is meant to use. `std/dom`
 on the site goes to the backlog.
 
+**Amended 2026-12-.. (branch `claude/loving-archimedes-frtf5q-67b2`, ADR 0072):** `std/dom` is
+on std's site since 6.7b2, documented from a WASM analysis of std, with
+its examples built for WASM by a test; ADR 0062's decision 6 took it off
+the backlog. This decision, the table's row (`:86`) and the backlog's line
+(`:466`) are history.
+
 #### "Lighthouse 95+": decided, a median of 95 or more over three mobile runs
 
 The master spec's gate reads "pass Lighthouse 95+". `60-EXAMPLES.md` §7
diff --git a/docs/adr/0062-phase-6-scope.md b/docs/adr/0062-phase-6-scope.md
index 8d8a913c..75a6c888 100644
--- a/docs/adr/0062-phase-6-scope.md
+++ b/docs/adr/0062-phase-6-scope.md
@@ -171,6 +171,10 @@ on the page.
    is the error index, the link in each rendered diagnostic and the
    language server's; `std/dom` moves to 6.7b2, before 6.7c, the
    references.
+   **Amended 2026-12-.. (branch `claude/loving-archimedes-frtf5q-67b2`, ADR 0072):** `std/dom`
+   in std's documentation is done, by 6.7b2: on std's site, from a WASM
+   analysis of std, its examples built for WASM by a test and its outline
+   among the stability snapshots.
 7. **The audit's in-repository gate is hardening** (P7): a threat model,
    the `unsafe` and dependency inventories, fuzz targets, a dependency
    check in CI and `SECURITY.md`. The external audit is the user's,
diff --git a/docs/adr/0064-the-stability-promise.md b/docs/adr/0064-the-stability-promise.md
index 17048d84..6f4bb357 100644
--- a/docs/adr/0064-the-stability-promise.md
+++ b/docs/adr/0064-the-stability-promise.md
@@ -433,6 +433,9 @@ whether a trait method has a default body, since one with a default
 prints as a required one, so removing a default passes the test though
 it is breaking. Closing these two, in the outline and the snapshots, is
 left to 6.3.
+**Amended 2026-12-.. (branch `claude/loving-archimedes-frtf5q-67b2`, ADR 0072):** the outline
+holds `std/dom` since 6.7b2, in `stability__std_dom.snap`; which target
+has a module it still does not hold.
 
 **Amended 2026-12-04 (branch `claude/loving-archimedes-frtf5q-63`, ADR
 0065):** both blind spots are closed. Under a trait impl's header, on
@@ -661,6 +664,9 @@ the TLS handshake with no request sent, and that case was then removed.
   is 6.7b's and is done: `docs/errors/`, a page per code, E0088's kept
   and marked retired, as §2's rule asks. `std/dom` on the site and in the
   snapshots is 6.7b2's; the CLI reference is 6.7c's.
+  **Amended 2026-12-.. (branch `claude/loving-archimedes-frtf5q-67b2`, ADR 0072):** `std/dom`
+  on the site and in the snapshots is done, by 6.7b2: its page, from a
+  WASM analysis of std, and `stability__std_dom.snap`.
 - **A raise of the minimum Rust version** is an ADR and a minor release
   (§7); an RFC, from `1.0.0`, takes the number 0002 or the next free one.
 
diff --git a/docs/adr/0070-rust-docs-and-6-7-in-three.md b/docs/adr/0070-rust-docs-and-6-7-in-three.md
index c9ca3d51..6724e773 100644
--- a/docs/adr/0070-rust-docs-and-6-7-in-three.md
+++ b/docs/adr/0070-rust-docs-and-6-7-in-three.md
@@ -100,6 +100,11 @@ server's, with every code's entry and link; `std/dom` in std's
 documentation tests and on its site moves to 6.7b2, before 6.7c, the
 references.
 
+**Amended 2026-12-.. (branch `claude/loving-archimedes-frtf5q-67b2`, ADR 0072):** `std/dom` in
+std's documentation is done, by 6.7b2: on std's site, from a WASM
+analysis of std; its docs and its `//!` example held by std's
+documentation tests; its examples built for WASM by a test.
+
 ### 2. The attribute and its place (L5)
 
 `#![deny(missing_docs)]` at the root of the 22 library crates: the 21
diff --git a/docs/adr/0071-the-error-index-and-its-link.md b/docs/adr/0071-the-error-index-and-its-link.md
index 5a0962c3..cd6ddef0 100644
--- a/docs/adr/0071-the-error-index-and-its-link.md
+++ b/docs/adr/0071-the-error-index-and-its-link.md
@@ -106,6 +106,11 @@ included" (`docs/phase-6-plan.md:54-55`) is 6.7b2's. ADR 0070 §1's
 under ADR 0062's note for 6.7a, which gave 6.7b `std/dom`; 6.7b2 and
 6.7c each have a spec of their own, on the user's word.
 
+**Amended 2026-12-.. (branch `claude/loving-archimedes-frtf5q-67b2`, ADR 0072):** 6.7b2 is done:
+`std/dom`'s examples built for WASM, its page on std's site, its outline
+snapshot, the two READMEs' "Web" lines, and ADR 0047's and ADR 0064's
+notes, with gate item 3's `std/dom` part.
+
 ### 2. The pages (L2, M5, M6)
 
 `docs/errors/<CODE>.md` for each of the 75 emitted codes, and for E0088:
diff --git a/docs/adr/0072-the-dom-module-in-std-s-documentation.md b/docs/adr/0072-the-dom-module-in-std-s-documentation.md
new file mode 100644
index 00000000..c5163400
--- /dev/null
+++ b/docs/adr/0072-the-dom-module-in-std-s-documentation.md
@@ -0,0 +1,362 @@
+# ADR 0072 — `std/dom` in std's documentation
+
+## Status
+
+Accepted (2026-12-..). Branch `claude/loving-archimedes-frtf5q-67b2`
+(`docs/superpowers/specs/2026-12-23-phase-6-7b2-std-dom-design.md`,
+which the user approved on 2026-12-23 with R1 to R20, as drafted; plan
+`docs/superpowers/plans/2026-12-23-phase-6-7b2-std-dom.md`), from `main`
+at `2e754929`, where 6.7b is merged (ADR 0071). It carries out the part
+of the plan's 6.7 that ADR 0071 §1 gives 6.7b2: `std/dom` in std's
+documentation, its examples built for WASM, its page on std's site, its
+outline snapshot, the two READMEs' "Web" lines, and ADR 0047's and ADR
+0064's notes; and the part of the plan's gate item 3 that says "std's
+documentation tests cover every public module, `std/dom` included"
+(`docs/phase-6-plan.md:54-55`). There was no draft pull request, by the
+spec's R18; the figures here are local, measured in the prototype on one
+Linux machine on 2026-12-23, and name no CI run of this pull request:
+CI's figures come with the pull request (§9). It names `main`'s commits
+only.
+
+The user's decisions, quoted in the user's words, as the spec's §11
+quotes them; where an option's name ends "(แนะนำ)", "recommended", the
+words after it say what was chosen:
+- **From 6.7b's brainstorm of 2026-12-20,** recorded in ADR 0071: **M1**
+  "แยก std/dom เป็น 6.7b2 (แนะนำ)" ("split `std/dom` off as 6.7b2"): `std/dom` in
+  std's documentation is its own pull request, after 6.7b and before
+  6.7c.
+- **From 6.7b2's brainstorm of 2026-12-23:** **N1** "วิเคราะห์ std แบบ WASM เพิ่ม (แนะนำ)"
+  ("analyse std for WASM as well"): `nova_driver::Options` gains a
+  target, and nova-doc analyses std a second time for WASM and adds its
+  WASM-only module, `dom`, to std's site, with typed signatures linked to
+  the native pages (§1, §2). **N2** "block nova ธรรมดา + test เฉพาะ (แนะนำ)" ("plain nova
+  blocks and a test of their own"): dom's examples are plain ` ```nova `
+  blocks; dom stays out of the native doc tests; a nova-cli test wraps
+  each block in `fn main` unless it declares one and builds it for WASM,
+  with no diagnostic (§4, §5). **N3** "build เต็ม (แนะนำ)" ("a full build"): the test
+  runs `nova build --target wasm`, not `nova check` (§5). **N4**
+  "module + 8–12 item หลัก (แนะนำ)" ("the module and 8 to 12 main items"): one
+  example in dom's `//!` docs and ten on its main items (§4). **N5**
+  "ใส่ + แก้ test helper (แนะนำ)" ("put it in, and fix the test helper"): `dom`
+  joins `nova_std::ALL`, and the tests' `common::anchors` keeps dom's
+  `Response` and http's on their own pages (§3). **N6** "เพิ่ม snapshot (แนะนำ)" ("add
+  a snapshot"): `stability__std_dom.snap` (§6).
+- **On the spec:** "อนุมัติครับ", with R1 to R20 as drafted.
+
+The prototype was built on one Linux machine, on a local branch from the
+spec's commit, never pushed, offline: the code, the eleven examples and
+their test, the site's page, the snapshot, the mutants, the run with the
+network cut, the suite, and these records. Nothing in this pull request
+used the network.
+
+## Context
+
+The plan's 6.7 (`docs/phase-6-plan.md:808-832`), as ADRs 0070 §1 and
+0071 §1 amend it, is four pull requests; 6.7b2 is the third. ADR 0047
+left `std/dom` off std's documentation site (`:86`, `:170-184`): only a
+WASM build compiles it, the site documented native std, and the READMEs
+pointed at its source; the site's place for it went to the backlog
+(`:466`). ADR 0062's decision 6 took it off that backlog (`:157-159`),
+and the plan's decision 6 amends ADR 0047 (`docs/phase-6-plan.md:331-332`).
+ADR 0064 promises std's public API on both targets, `std/dom` included
+(`:104-110`; `docs/stability.md:12-15`), while its outline did not hold
+`std/dom` (`:427-428`).
+
+At `2e754929`, `std/dom/lib.nova` had 444 lines and 67 public items, each
+with a `///` doc, and no code block anywhere; `nova_std::ALL` listed 22
+modules, dom not among them; `nova doc --std` wrote 35 files from one
+native analysis of std, and `nova_driver::Options` had no target, so the
+analysis the site reads could not hold dom (`import dom` is E0092
+natively, and its `extern "js"` block E0900).
+
+## Decision
+
+### 1. A target in `nova_driver::Options` (N1, R2, R3)
+
+`Options` gains `pub target: Target`, the crate's
+`nova_resolver::CompileTarget`, native by default, so
+`Options::default()` and every literal ending in `..` keep their
+behaviour. `analyze_program` analyses against that target's std modules
+(`target.std_modules()`), resolves with `resolve_program_for(target, …)`,
+the target's rules, and, when MIR runs, lowers with `std/rt`'s functions
+for WASM (`runtime_impls`, then `lower_module_with` and `mir_options`),
+`check_program_counted_for`'s order; natively the runtime is `None`,
+which is `lower_module`. The language server's two literals name
+`target: Target::Native`, written out (R3): it checks natively, as
+before. Held by `a_target_s_std_is_the_one_analysed` (`import dom`:
+E0092 alone natively, nothing for WASM, MIR run) and
+`a_wasm_analysis_lowers_mir` (a WASM program with no `main`: E0601 unless
+`module_only`), in `crates/nova-driver/tests/analyze.rs`.
+
+### 2. `std/dom` on std's site (N1, R4 to R7)
+
+**Which modules, by rule** (R4): a module of WASM's std that is not in
+native std's list and not internal: in `WASM_STD_MODULES`, not in
+`STD_MODULES`, not in `STD_INTERNAL`. Today that is `$std.dom` alone. A
+later WASM-only module joins the site the same way.
+
+**The analysis** (R6): `std_analysis_for(target)` replaces
+`std_analysis()`, with `index` and `module_only` on, and `tests` on for
+native std alone (`std/test` is native std's to document). An error in
+the WASM analysis is a `Failure`, as in the native one: std must check
+clean for both targets, or `nova doc` fails.
+
+**The modules** (R7): `Ctx::wasm_only_modules` builds each such module of
+the WASM analysis and places its impls among those modules; dom's five
+are on its own records. No primitive page is touched.
+
+**The merge** (R5): `std_site_package()` takes native std's package and
+adds the WASM-only modules, sorted by name; `document_std` and
+`document_package` read it, so `nova doc --std` and every project's
+`nova doc` carry the page. `std_package()`, which `nova test --doc
+--std` reads, stays native std's alone: dom's examples never reach the
+native doc tests, whose `FileDb` no WASM doc text shares.
+
+**The page:** `std/dom/index.html`, its 67 anchors (8 records, 9 fields,
+20 functions, 30 methods), its `//!` and `///` docs rendered, the eleven
+examples highlighted as Nova, and every signature linked: `Option` and
+`Result` to `../../std/core/index.html#type.Option` and `#type.Result`,
+`String`, `Int` and `Bool` to the primitives' pages, dom's own records
+within the page. The sidebar of every std page lists `dom` between
+`crypto` and `fmt`; the search index gains 68 entries, `std::dom::Response`
+beside `std::http::Response`. Held by `gate.rs`'s two tests (std's site
+and `examples/05-geometry`'s, every anchor present, `check_links` empty)
+and by the model's unit test
+`a_wasm_only_module_is_on_the_site_and_not_in_the_doc_tests`, which also
+holds that the doc tests' package has no `dom`.
+
+### 3. `ALL` and the anchors (N5, R8, R9)
+
+`nova_std::ALL` is 23 modules, `("dom", DOM)` between `crypto` and
+`fmt`, in the order its names sort (R8). `DOM`'s and `ALL`'s docs say
+that std's site documents dom from a WASM analysis, and that `ALL` leaves
+out `std/rt` and `std/ui`'s backend alone; `std/lib.rs`'s two tests lose
+dom from their extras, the 26 files on disk unchanged. So
+`std_is_documented` holds dom's `//!` docs and its 67 items' docs,
+`every_std_module_has_an_example` its `//!` example, and `gate.rs` its
+page, anchors and links. `common::anchors`, in nova-doc's tests, finds an
+impl's type on the impl's own page first, then anywhere in its package
+(R9), so http's `impl Response` methods are expected on http's page and
+dom's records' on dom's. That change landed first, changing no expected
+anchor while no two std types shared a name.
+
+### 4. The examples (N2, N4, R10)
+
+Eleven plain ` ```nova ` blocks in `std/dom/lib.nova`'s doc comments, no
+new syntax, comments only: dom's code does not change. Each is a whole
+program, with `fn main` (or `async fn main` where it awaits) and its
+import written out: `import dom` in the `//!` example, `import dom::{…}`
+naming each item used in the others, as `std/regex`'s docs do. The `//!`
+docs say "Each example here is a program, which `nova build --target
+wasm` builds", then a counter, the 4.2 gate's program shortened. Ten
+item examples: `create_element` (a list built off the page, then added),
+`query_selector` (a `match` on its `Option`, `console_error` for
+`None`), `query_selector_all` (a `while` over the matches),
+`element_by_id` (an input's `value` read and cleared), `Element`'s
+`add_event_listener` (a link's click, `modified`, `prevent_default`,
+`history_push`), `Listener`'s `remove` (`let mut`, a rule E0060 holds),
+`set_timeout` (and a timer cleared before it runs), `set_interval`
+(cleared from inside on the third tick, the state in a record),
+`fetch` (`async fn main`, `ok`, `status`, `body`, `message`) and
+`fetch_with` (a POST with a header and a body). The examples are built,
+never run: what dom does is held by the browser suites
+(`crates/nova-cli/tests/wasm_tests.rs`, CI's `browser` job), and what
+each example shows by the review (R19).
+
+### 5. The test (N2, N3, R11 to R14)
+
+`every_example_in_dom_s_docs_builds_for_wasm`, in the new
+`crates/nova-cli/tests/dom_docs.rs`, reads `std/dom/lib.nova` when it
+runs, `\r\n` as `\n`. A text scan (R12): each run of `//!` or `///` lines
+is a doc text, its owner the next line that is not blank, cut at its
+first `(`, `{` or `=`; its blocks are `nova_doc::code_blocks`. Its rules,
+each failure naming `std/dom/lib.nova:<line> (<owner>)`: every block is
+plain `nova`, so an `ignore` block, another language or an error-index
+example is refused; no `@test` line, since a WASM build does not check an
+`@test` body; the program is the block with its hidden lines' `# ` cut,
+its leading imports first, then the rest as written if it declares
+`main`, else inside `fn main() { … }`; `nova build --target wasm -o out
+main.nova` runs in a fresh directory with a fixed name under the system's
+temporary directory, with a fresh `NOVA_HOME`, an empty `NOVA_INDEX` of
+its own, `NO_COLOR` and `RUST_BACKTRACE=0`, 6.7b's environment; it must
+exit 0, print nothing on stderr and write `app.wasm`. A floor of one
+example in the `//!` docs and eight on items fails a scan that reads
+nothing. The builds run on threads, every failure collected and
+reported once. `doc_test.rs`'s std test also asserts that no `std::dom`
+doc test runs natively (R13).
+
+### 6. The snapshot (N6)
+
+`crates/nova-cli/tests/snapshots/stability__std_dom.snap`, written from
+the site's outline once the site held dom: 80 lines, the eight records,
+four of them `(private fields)`, each impl's methods sorted, then the 20
+functions. It matched the spec's projection, written by a script from
+dom's source, line for line. `std_public_signatures_match_their_snapshots`
+now holds dom's signatures; `stability__std.snap` is unchanged; std has
+24 snapshots. The outline still holds no docs, so it does not say that
+dom is WASM's alone; dom's `//!` docs say it.
+
+### 7. The records (R15, R16)
+
+The two READMEs' sentences that said dom is not on the site are
+rewritten in place, since they describe what is (R15). Dated notes:
+ADR 0047 under its decision on `std/dom` and the site, ADR 0064 under
+"What the outline does not hold" and under its note for 6.7, ADR 0062's
+decision 6, ADR 0070 §1, ADR 0071 §1, the plan's 6.7 entry and the master
+spec. `docs/stability.md` is unchanged (R16): it already promises
+`std/dom` on WebAssembly, and its "one snapshot per module" now holds
+for dom too. The CHANGELOG gains one line under **Added**; its 6.2 line's
+"(22)" is left as written then.
+
+### 8. Departures
+
+From the plan, the earlier records and the spec:
+1. **std's site is no longer native std's alone** (N1): ADR 0047
+   (`:170-184`), the 4.2 spec's §3.2 and `std/lib.rs`'s words said it
+   was; one module comes from a WASM analysis.
+2. **dom's examples are built, not run as doc tests** (N2, N3), unlike
+   every other std module's: the plan's own words for them, "built for
+   WASM, not run" (`docs/phase-6-plan.md:811-812`), and gate item 3's
+   `std/dom` part are met by `std_docs.rs`, `gate.rs` and `dom_docs.rs`,
+   not by `nova test --doc --std`, which stays native.
+3. **`every_std_module_has_an_example`** counts a block that a test
+   builds for WASM as dom's example (R20); its doc says so, where it said
+   "an example that runs" (3.5b §9.2).
+4. **`nova_driver::Options` gains a field,** a public API change of a
+   crate the promise leaves out (`docs/stability.md:66-67`): a literal
+   outside the workspace without `..` stops compiling.
+5. **The READMEs are rewritten,** not given dated notes (R15).
+6. **The scan's runs are by prefix,** found in the prototype: a change
+   from `//!` to `///` starts a new doc text, and `////`, a plain comment
+   as the lexer reads it, is not a doc line; the spec said a run of lines
+   starting `//!` or `///`. No effect on dom's file.
+7. **`nova doc` takes about 0.15 s more,** where the spec estimated 0.1 s
+   (§9).
+8. **Sizes** beyond the spec's estimates: `dom_docs.rs`, 241 lines (120
+   to 180), and dom's docs, 185 (120 to 180) (§9).
+
+### 9. The figures
+
+All local, on one Linux machine with four CPUs, stable Rust, debug
+builds; CI's figures, Windows' and macOS's among them, come with the
+pull request:
+- **The examples:** eleven, each built for WASM with no diagnostic on its
+  first draft, in 111 to 119 ms each through the binary; `app.wasm` of
+  5,105 to 6,690 bytes for the four without a closure or a future, about
+  22,300 to 22,600 for those with a listener or a timer, 28,250 and
+  28,377 for `fetch` and `fetch_with`. The test, threaded, 0.33 s to
+  0.37 s; on one CPU, 1.19 s to 1.30 s; its binary built and linked in
+  about 6 s.
+- **The site:** `nova doc --std` writes 36 files where it wrote 35,
+  988 KB where it wrote 928, in a median of 401 ms where it took 251, in
+  three runs each: the WASM analysis costs about 0.15 s. A project's
+  `nova doc` (`examples/05-geometry`) writes the dom page too, in a median
+  of 606 ms. `gate.rs` takes 0.69 s where it took 0.46 s, the model's
+  unit tests 2.9 s where they took 1.8 s, `stability.rs` 0.43 s where its
+  three tests took 0.24 s.
+- **The suite,** in three runs (`--lib --bins`, `--doc`, and the
+  integration tests by three globs): 3,026 passed, 1 failed, 9 ignored,
+  in 121 binaries and doc-test sets, against 3,022, 1 and 9 in 120 at
+  6.7b: four tests and one binary (`dom_docs`) more, the spec's count.
+  The one failure, on this machine alone, is an IPv6 test, red at the
+  base too. `selfhost.rs`: 73 passed, 3 ignored.
+- **fmt, both Clippy commands, rustdoc under `-D warnings`, `nova fmt
+  --check` over `std`, `examples` and `selfhost`, and Rust 1.78's check
+  of the workspace under `-D warnings`:** clean. The playground for
+  wasm32 and its wasm32 Clippy: clean; its module 2,381,223 bytes raw,
+  736,257 gzipped (wasm-opt not run), 10,240 and 2,457 more than at
+  6.7b, dom's new comments embedded with WASM's std, against the
+  5,000,000 limit; `node tests/playground/node.mjs` passed.
+  `Cargo.lock` unchanged.
+- **No network:** `dom_docs` passed with the network cut (a network
+  namespace holding only an unconfigured loopback, a connect to a
+  documentation address and one to the loopback failing at once).
+- **The size,** from `2e754929`, `docs/superpowers` aside, before the
+  review: nova-driver 19 lines added and 4 removed, its tests 39 and 1;
+  nova-lsp 4 and 2; `model.rs` 41 and 9, its unit tests 34; `std/lib.rs`
+  10 and 10; `common/mod.rs` 10 and 2; `std_docs.rs` 3 and 1;
+  `dom_docs.rs` 241; `doc_test.rs` 3; dom's docs 185, comments all; the
+  snapshot 80.
+
+### 10. The mutants
+
+Each run once in the prototype by a script that applies it, runs the
+check named, and restores the tree, clean after each; each red as
+expected, naming what it should:
+- **The examples:** `create_element(3)` in an example (`dom_docs`, its
+  line and owner, E0010); a block inside an `@test` function with `fn
+  main() {}` beside it (the `@test` rule); `dom::create_element` (E0900);
+  `import dom` dropped from the `//!` example (E0001); `Listener`'s
+  `remove` on a `let` (E0060); a `nova,ignore` block, and a
+  `nova,fixed,target=wasm` one (the plain-block rule); the scan reading
+  `//!` alone (the floor). **A probe:** with the `@test` rule dropped, a
+  wrapped block holding `create_element(3)` builds clean, the rule's
+  reason.
+- **The site:** `document_std` back to native std's package (`gate.rs`,
+  67 missing; the model's unit tests; `stability.rs`, the dom snapshot
+  belonging to no page); the target ignored by `analyze_program`'s std
+  and resolver (nova-driver's first test, E0092 on WASM; the unit tests,
+  `gate.rs`, `stability.rs`); dom merged into the doc tests' package
+  (`doc_test.rs`'s std test: `nova test --doc --std` fails with 14 E0092,
+  each pointing into another std file, the doc texts read against the
+  wrong `FileDb`, before the new `std::dom` line is reached).
+- **The anchors:** the lookup reverted with dom in `ALL`: `gate.rs` finds
+  all nine of http's `Response` methods missing on dom's page.
+- **The snapshot** edited, and deleted (`stability.rs`).
+- **`ALL`:** dom dropped (`every_std_module_is_embedded`); the `//!`
+  example removed (`every_std_module_has_an_example`).
+
+**Two uncaught, as the spec allows:**
+- **MIR's target ignored** (`lower_module`, no runtime, for WASM): no
+  test is red. A probe beyond the list analysed three dom programs for
+  WASM with MIR on, a counter, `fetch_with` and a timer cleared: no
+  diagnostic, with the mutant and without it, so native lowering of a
+  WASM-resolved program gives none that a program shows today, as E0091
+  has no example (ADR 0071 §6). Held by the review, which reads
+  `analyze_program` against `check_program_counted_for`.
+- **`dom_docs` without its `NOVA_INDEX`:** run once with the network cut
+  and `NOVA_INDEX` unset, it passes: a loose file syncs nothing either
+  way. Held by the review: every build sets `NOVA_INDEX` and `NOVA_HOME`.
+
+21 runs: the spec's sixteen mutants, its 9 and 12 in two forms each, 2
+with its probe, 7 with its probe and control, and 16 in the cut. An example or doc line that
+says what dom does not do is the review's alone (R19): the test holds
+that each example builds, not what it shows.
+
+### 11. The rule
+
+Every module of std's public API is on std's site: native std's from a
+native analysis, and each module only WASM's std has from a WASM
+analysis, by the rule of §2. Every code block of dom's docs is a whole
+program that `nova build --target wasm` builds with no diagnostic, held
+in the Test job; dom's examples never reach `nova test --doc --std`.
+dom's signatures are held by `stability__std_dom.snap`. The records name
+`main`'s commits only, by 8 characters; no local path, no person's name
+or email, no model identifier.
+
+## Consequences
+
+- **std's site is documented from two analyses,** and `nova doc` takes
+  one std analysis more, about 0.15 s, for a project too.
+- **A WASM std that does not check clean breaks every `nova doc`,** a
+  project's included: `gate.rs` and `doc.rs`'s tests show it at once.
+- **A WASM-only module joins the site by the rule,** with its own page;
+  one with an impl on a primitive or on another module's type would lose
+  that impl's entries (none exists), and `common::anchors` would show it.
+- **dom's examples are held by a build, not a run;** what they show is
+  the review's, and later a doc comment's, to keep true.
+- **The editor is unchanged:** the language server checks natively, so
+  `import dom` is E0092 there (`docs/errors/E0092.md`).
+- **6.7c and 6.8 follow,** each on the user's word.
+
+## References
+
+- Spec: `docs/superpowers/specs/2026-12-23-phase-6-7b2-std-dom-design.md`
+- Plan: `docs/superpowers/plans/2026-12-23-phase-6-7b2-std-dom.md`
+- `docs/phase-6-plan.md` §4's 6.7, gate item 3, §3 decision 6
+- `std/dom/lib.nova`, `std/lib.rs`, `crates/nova-driver/src/analyze.rs`,
+  `crates/nova-doc/src/model.rs`, `crates/nova-cli/tests/dom_docs.rs`,
+  `crates/nova-cli/tests/stability.rs`, `crates/nova-doc/tests/`
+- `docs/stability.md`, the two READMEs
+- ADRs 0047 (std's documentation, `std/dom` left off), 0062 (decision 6),
+  0064 (the stability promise), 0070 and 0071 (6.7 in four)
diff --git a/docs/phase-6-plan.md b/docs/phase-6-plan.md
index 5e1bd486..5c398a9f 100644
--- a/docs/phase-6-plan.md
+++ b/docs/phase-6-plan.md
@@ -898,6 +898,29 @@ to 2,000, with 4,236 lines of pages; ADR 0071
 records the departures and the figures, each measured in the prototype
 on Linux on 2026-12-20. This plan's `path:line`s stay `4fe11d55`'s.
 
+**Amended 2026-12-.. (6.7b2, branch `claude/loving-archimedes-frtf5q-67b2`,
+ADR 0072; spec
+`docs/superpowers/specs/2026-12-23-phase-6-7b2-std-dom-design.md`):**
+6.7b2 is done, on the user's M1 and N1 to N6: `nova_driver::Options`
+names a target; `nova doc --std` and every project's `nova doc` analyse
+std a second time for WASM and add its WASM-only module, `std/dom`, to
+std's site, `std/dom/index.html` with its 67 items' anchors and
+signatures linked to native std's pages; `nova test --doc --std` stays
+native. dom's docs hold eleven examples, one in its `//!` docs and ten on
+its main items, each built for WASM with no diagnostic by
+`every_example_in_dom_s_docs_builds_for_wasm`, never run; dom is in
+`nova_std::ALL`, so `std_is_documented`, `every_std_module_has_an_example`
+and `gate.rs` hold its docs, its `//!` example, its page, anchors and
+links; `stability__std_dom.snap` holds its signatures. So gate item 3's
+"std's documentation tests cover every public module, `std/dom`
+included" (`:54-55`) is met, by those tests rather than by `nova test
+--doc --std`, as "built for WASM, not run" (`:811-812`) has it. The
+code and tests add 404 lines and remove 29, dom's docs 185 and the
+snapshot 80; `nova doc` takes about 0.15 s more for the second analysis.
+ADR 0072
+records the departures and the figures, each measured in the prototype
+on Linux on 2026-12-23. This plan's `path:line`s stay `4fe11d55`'s.
+
 ### 6.8 — The book, and the site on GitHub Pages
 - **Goal:** the tutorial site, hosting the docs and the playground.
 - **Deliverables:** `nova-doc` renders a book from
diff --git a/nova-spec/00-MASTER-SPEC.md b/nova-spec/00-MASTER-SPEC.md
index 04590698..e6a16c62 100644
--- a/nova-spec/00-MASTER-SPEC.md
+++ b/nova-spec/00-MASTER-SPEC.md
@@ -1071,6 +1071,15 @@ example; every rendered diagnostic with a code ends with a link to its
 page, and the language server sends the same address as
 `codeDescription`.
 
+**Amended 2026-12-.. (branch `claude/loving-archimedes-frtf5q-67b2`, ADR
+0072):** 6.7b2, `std/dom` in std's documentation
+(`docs/superpowers/specs/2026-12-23-phase-6-7b2-std-dom-design.md`), is
+done: std's documentation site holds `std/dom`, documented from a WASM
+analysis of std, with signatures linked to std's other pages; its
+examples are built for WebAssembly by a test, and its outline is among
+the stability snapshots. This meets §7's documentation of the new public
+surface for `std/dom`, which ADR 0047 left to its source.
+
 ---
 
 ## 4. Files in This Spec Bundle
````

- [ ] **Step 3: The day** (decision 18). `bash "$P/exec67b2/redate.sh"
  "$(date -u +%F)"`. Expected, `DAY` the commit's UTC day:

  ```
  redate: ADR 0072's Status (docs/adr/0072-the-dom-module-in-std-s-documentation.md): DAY
  redate: the plan's 6.7b2 note (docs/phase-6-plan.md): DAY
  redate: the note in nova-spec/00-MASTER-SPEC.md (nova-spec/00-MASTER-SPEC.md): DAY
  redate: the note in docs/adr/0047-phase-4-boundary.md (docs/adr/0047-phase-4-boundary.md): DAY
  redate: the note in docs/adr/0062-phase-6-scope.md (docs/adr/0062-phase-6-scope.md): DAY
  redate: the notes in docs/adr/0064-the-stability-promise.md (docs/adr/0064-the-stability-promise.md): DAY, DAY
  redate: the note in docs/adr/0070-rust-docs-and-6-7-in-three.md (docs/adr/0070-rust-docs-and-6-7-in-three.md): DAY
  redate: the note in docs/adr/0071-the-error-index-and-its-link.md (docs/adr/0071-the-error-index-and-its-link.md): DAY
  redate: history in docs/adr/0072-the-dom-module-in-std-s-documentation.md, /which the user approved on (DATE) with R1 to R20/: 2026-12-23
  redate: history in docs/adr/0072-the-dom-module-in-std-s-documentation.md, /the prototype on one\nLinux machine on (DATE), and name no CI run/: 2026-12-23
  redate: history in docs/adr/0072-the-dom-module-in-std-s-documentation.md, /From 6\.7b's brainstorm of (DATE),\*\* recorded in ADR 0071/: 2026-12-20
  redate: history in docs/adr/0072-the-dom-module-in-std-s-documentation.md, /From 6\.7b2's brainstorm of (DATE):\*\* \*\*N1\*\*/: 2026-12-23
  redate: history in docs/phase-6-plan.md, /measured in the prototype\non Linux on (DATE)\. This plan's/: 2026-12-23
  redate: ok 9 places, 5 history
  ```

  The block carries the placeholder `2026-12-..` in each of the nine
  places; the command writes the execution's own day, and Step 4's
  `--check` reads each from its file. As the split's `redate.sh` printed
  checking the placeholder (`$P/split67b2/runs/t5-records/redate-check.log`,
  `2026-12-..` where `DAY` stands here). The replay printed each line as
  here, `DAY` 2026-12-23: nothing from `patch_block`; the ten ` M` and the
  `??`; the fourteen lines, `redate: ok 9 places, 5 history` last.
- [ ] **Step 4: The checks.** Run, before the commit, each a command of its
  own (the third uses the day in the same line; each tool call is a fresh
  shell):

  ```sh
  python3 -I "$P/exec67b2/cites72.py" | tail -n 2
  python3 -I "$P/exec67b2/recchk72.py" "$P/exec67b2/msg-67b2-t5.txt" | tail -n 2
  bash "$P/exec67b2/redate.sh" --check 2026-01-01 | tail -n 1; bash "$P/exec67b2/redate.sh" --check "$(date -u +%F)" | tail -n 1
  RECORD="$P/s65-answers.md" python3 -I "$P/exec67b2/thai72.py" | tail -n 1
  python3 -I "$P/exec67b2/diffrule72.py" | tail -n 2
  bash .github/scripts/release-notes.sh Unreleased CHANGELOG.md > "$P/exec67b2/t5-unreleased.txt"; echo "exit $? $(wc -l < "$P/exec67b2/t5-unreleased.txt") lines"
  git show 2e754929:CHANGELOG.md > "$P/exec67b2/cl-base.md"
  diff <(bash .github/scripts/release-notes.sh 0.5.0 "$P/exec67b2/cl-base.md") <(bash .github/scripts/release-notes.sh 0.5.0 CHANGELOG.md) && echo "0.5.0 unchanged $(bash .github/scripts/release-notes.sh 0.5.0 CHANGELOG.md | wc -l) lines"
  ```

  Expected: `later `docs/superpowers/plans/2026-12-23-phase-6-7b2-std-dom.md`:
  present` (this plan's path, which its own commit added) and `cites: ok
  17, paths 24` (the split's at `4008dbce`: the seventeen citations read at
  `1807a61c`, the records citing `main`'s lines, and 24 paths); `recchk:
  432 lines read, 2 hex words, 9 branch names (the records'), 0 pull
  request references, 4 names built, 0 pending, 0 date placeholders; files
  [...]`, the eleven records, and `recchk: ok` (the two hex words
  `2e754929` and `4fe11d55`, `main`'s; of the 432 lines, 429 are the
  records', the ten tracked records' 66 added lines and ADR 0072 read
  whole, untracked, its 362 lines and the empty element after its last
  newline, and 3 the message's, its subject, the blank line and the empty
  element, its two trailers skipped; this draft's count, from the split's
  431 with the records committed and the message given, which the replay
  confirmed; "4 names built" is the split's, read from git's names and the
  remote here; a record that does not differ, another file that does, or a
  date placeholder left, fails it); `redate: FAILED` (a wrong day) then
  `redate: ok 9 places, 5 history`; `thai: ok 8`; `diffrule:
  1807a61c..the working tree: 23 files: code 4, records 11, snapshot 1,
  std 2, tests 5` and `diffrule: ok 23 files`; `exit 0 267 lines` (the
  section the next release's notes come from, 6.7b's lines and now
  6.7b2's bullet: 263 at `2e754929`, four more); `0.5.0 unchanged 627
  lines` (the Release workflow writes notes from the workspace's version,
  0.5.0, and this branch leaves that section as it was). This plan's draft
  computed the last two from `4008dbce`'s and `2e754929`'s `CHANGELOG.md`,
  read with `git show`, by `2e754929`'s `release-notes.sh`. **If the day
  turned since Step 3,** the third line's second `--check` prints `redate:
  FAILED` too, the nine places holding the day before: Step 3 runs again,
  as written, then this step, before Step 5. No build or test reads the
  records (decision 19): the suite does not run. Any other output: stop,
  record it in the ledger, and ask the main session before going on. The
  replay printed each line as here (2026-12-23): `cites: ok 17, paths 24`;
  `recchk: 432 lines read, ...`, the eleven records, and `recchk: ok`;
  `redate: FAILED`, then `redate: ok 9 places, 5 history`; `thai: ok 8`; the
  file rule's two lines; `exit 0 267 lines`; `0.5.0 unchanged 627 lines`.
- [ ] **Step 5: Commit.** `git add -A`; `git status --short` lists one `A`
  and ten `M`; `git commit -F "$P/exec67b2/msg-67b2-t5.txt"`, which prints
  ` 11 files changed, 428 insertions(+), 5 deletions(-)` and `create mode
  100644 docs/adr/0072-the-dom-module-in-std-s-documentation.md`; then `bash
  "$P/exec67b2/redate.sh" --check "$(TZ=UTC git log -1
  --date=format-local:%Y-%m-%d --format=%ad)" | tail -n 1` prints `redate:
  ok 9 places, 5 history`, and `BASE72=HEAD~1 python3 -I
  "$P/exec67b2/recchk72.py" | tail -n 1` prints `recchk: ok`. `git diff
  --stat 4008dbce HEAD -- . ':(exclude)docs/superpowers' | tail -n 1`
  prints ` 8 files changed, 9 insertions(+), 9 deletions(-)`: the nine
  dated lines alone, as the split's `redate.sh` printed writing a day
  (`redate-write.log`). **If the day turned between Step 3 and the commit**
  (the first check prints `redate: FAILED`), the nine places take the
  commit's own day, which the amend keeps, and the commit is amended,
  before Task 6, each a command of its own:

  ```sh
  bash "$P/exec67b2/redate.sh" "$(TZ=UTC git log -1 --date=format-local:%Y-%m-%d --format=%ad)" | tail -n 1
  git add -A; git status --short
  git commit --amend -F "$P/exec67b2/msg-67b2-t5.txt"
  git status --short
  bash "$P/exec67b2/redate.sh" --check "$(TZ=UTC git log -1 --date=format-local:%Y-%m-%d --format=%ad)" | tail -n 1
  BASE72=HEAD~1 python3 -I "$P/exec67b2/recchk72.py" | tail -n 1
  git diff --stat 4008dbce HEAD -- . ':(exclude)docs/superpowers' | tail -n 1
  ```

  Expected: `redate: ok 9 places, 5 history`; eight `M` (ADR 0072 among
  them, now the commit's); the amended commit, its `Date:` the first
  commit's; nothing (a file the amend left out would be listed); `redate:
  ok 9 places, 5 history`; `recchk: ok`; and ` 8 files changed, 9
  insertions(+), 9 deletions(-)`. These are 6.7b's commands, which its
  rehearsal ran across a turned day. The replay printed each line as here
  (2026-12-23): one `A` and ten `M`; `[replay/6-7b2 a529b9a5] docs: ADR
  0072, the READMEs, and the notes for 6.7b2` at 07:42:48 UTC, ` 11 files
  changed, 428 insertions(+), 5 deletions(-)` and the `create mode` line;
  `redate: ok 9 places, 5 history`; `recchk: ok`; ` 8 files changed, 9
  insertions(+), 9 deletions(-)`; the day did not turn, and the amend did
  not run. The turned-day check ran Steps 2 to 5 as written in a worktree of
  its own (decision 34): dated on 2026-12-23 and committed on 2026-12-24,
  the first check `redate: FAILED`, then the commands above, each line as
  here, the amended commit's `Date:` 2026-12-24 and the nine lines that day.

### Task 6: Verification, the mutants, the network cut, the site, the review, the pull request and the merge

**Files:** none in the repository but the review's fixes (Step 11) and a
fix that this pull request's CI calls for (Step 13), each on its own
commit. Everything else under `$P/exec67b2/`.

- [ ] **Step 1: The network cut's script.** `netcut72.sh`, `dom_docs` and
  mutant 16 inside a proven network cut (spec §6 item 10; decision 25;
  6.7b's `netcut.sh`, adapted):

```sh
cat > "$P/exec67b2/netcut72.sh" <<'NOVA_67B2_EOF'
#!/usr/bin/env bash
# netcut72.sh: the `dom_docs` test binary with the network cut, and the
# spec's mutant 16 (`dom_docs` without its `NOVA_INDEX`), run there alone,
# as the prototype ran them (6.7b2 spec §6 item 10 and §5's mutant 16;
# 6.7b's netcut.sh, adapted). The cut is `unshare -rn`: a new user and
# network namespace, whose only interface is an unconfigured loopback.
# The proof, `prove`, run in a namespace of its own: the interfaces
# /proc/net/dev lists, which must be `lo` alone; a TCP connect to
# 192.0.2.1:443 (a documentation address) and one to 127.0.0.1:443 (the
# loopback, where a session's HTTPS proxy may listen on the host), each of
# which must fail at once, under a second, by an error (a connect that
# succeeds, times out or takes a second is a failure). Any part failing
# prints its line, ending `stop`, and the script exits 1 there.
# First `$TMPDIR` checked to be the executor's own, $P/exec67b2/tmp, the
# only directory the script empties: any other value, `/tmp` or empty or
# unset, exits 1 there, nothing removed. Then the proof alone (--prove),
# before anything else runs: failing, the script exits 1, nothing built,
# nothing edited. Outside the namespace then: the tree checked clean; the
# disk read; the dom_docs binary as committed built (`cargo test --locked
# --workspace --test dom_docs --no-run`) and copied to
# $P/exec67b2/netcut/dom_docs-final, and the `nova` binary brought up to
# date (`cargo build --locked --workspace`);
# then mutant 16's edit made in crates/nova-cli/tests/dom_docs.rs (the
# build's `.env("NOVA_INDEX", &index)` dropped), that binary built and
# copied to dom_docs-mutant16, and the file restored by `git checkout --`,
# the tree checked clean (the two binaries' old copies removed first, by
# their paths). Then this script again, inside a fresh namespace
# (--inside): the proof again, first, which exits 1 before either binary
# runs if any part fails; `$TMPDIR` checked again, before the first thing
# it removes; then dom_docs-final, which must exit 0 with its one test
# passed, or the script exits 1 there, mutant 16 not run; and
# dom_docs-mutant16 with `NOVA_INDEX` unset, which the spec expects to
# pass, uncaught (a loose file's build syncs nothing either way): it must
# exit 0 with its one test passed and no line saying the network is
# unreachable, or the script exits 1 (a build that reached for an index
# would be a finding, not a pass). With the network up, mutant 16 would
# mean the default index, so it is never run outside a proven cut. The
# script exits 0 only when the proof held twice, dom_docs-final passed and
# mutant 16 passed so inside the cut; every other outcome exits 1. Then
# the dom_docs binary is built again from the committed tree. Logs in
# $P/exec67b2/netcut/. Run from the repository's root, in the foreground,
# with the env file sourced.
set -uo pipefail
OUT="$P/exec67b2/netcut"
DOMRS=crates/nova-cli/tests/dom_docs.rs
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
  [ "${TMPDIR:-}" = "$P/exec67b2/tmp" ] || { echo "netcut: inside: TMPDIR is not the executor's: stop"; exit 1; }
  export CARGO_BIN_EXE_nova="$PWD/target/debug/nova"
  find "${TMPDIR:?}" -mindepth 1 -maxdepth 1 -exec rm -rf {} +
  "$OUT/dom_docs-final" > "$OUT/final.txt" 2>&1
  final=$?
  echo "netcut: inside: dom_docs-final: exit $final; $(grep '^test result' "$OUT/final.txt")"
  [ "$final" -eq 0 ] && grep -q '^test result: ok\. 1 passed;' "$OUT/final.txt" || { echo "netcut: inside: dom_docs-final is not green: stop; mutant 16 not run"; exit 1; }
  find "${TMPDIR:?}" -mindepth 1 -maxdepth 1 -exec rm -rf {} +
  env -u NOVA_INDEX "$OUT/dom_docs-mutant16" > "$OUT/mutant16.txt" 2>&1
  m16=$?
  echo "netcut: inside: mutant 16 (NOVA_INDEX unset): exit $m16; $(grep '^test result' "$OUT/mutant16.txt")"
  unreachable=$(grep -c 'Network is unreachable' "$OUT/mutant16.txt")
  echo "netcut: inside: mutant 16: $unreachable lines say the network is unreachable"
  find "${TMPDIR:?}" -mindepth 1 -maxdepth 1 -exec rm -rf {} +
  [ "$m16" -eq 0 ] && grep -q '^test result: ok\. 1 passed;' "$OUT/mutant16.txt" && [ "$unreachable" -eq 0 ] || { echo "netcut: inside: mutant 16 did not pass as the spec expects: a build reached for an index: stop"; exit 1; }
  echo "netcut: inside: mutant 16: passed, uncaught, as the spec allows"
  exit 0
fi
[ "${TMPDIR:-}" = "$P/exec67b2/tmp" ] || { echo "netcut: TMPDIR is not the executor's: stop"; exit 1; }
unshare -rn bash "$0" --prove || { echo "netcut: the cut is not proven: stop; nothing built, nothing edited"; exit 1; }
[ -z "$(git status --porcelain)" ] || { echo "netcut: the tree is not clean: stop"; exit 1; }
mkdir -p "$OUT"; rm -f -- "${OUT:?}/dom_docs-final" "${OUT:?}/dom_docs-mutant16"
{ echo "netcut: before the builds"; df -m / | tail -1; } >> "$P/exec67b2/logs/df.log"; tail -n 1 "$P/exec67b2/logs/df.log"
dom_exe() {
  cargo test --locked --workspace --test dom_docs --no-run --message-format=json 2> "$OUT/build-$1.txt" |
    python3 -I -c 'import json, sys
exe = [j["executable"] for j in map(json.loads, (l for l in sys.stdin if l.startswith("{")))
       if j.get("reason") == "compiler-artifact" and j.get("target", {}).get("name") == "dom_docs" and j.get("executable")]
print(exe[0] if len(exe) == 1 else "")'
}
exe=$(dom_exe final)
[ -n "$exe" ] && cp "$exe" "$OUT/dom_docs-final" || { echo "netcut: the dom_docs binary did not build: stop"; exit 1; }
cargo build --locked --workspace > "$OUT/build-nova.txt" 2>&1 || { echo "netcut: nova did not build: stop"; exit 1; }
echo "netcut: dom_docs-final from ${exe#"$PWD"/}; nova built"
python3 -I -c 'import sys
p, old = sys.argv[1], "        .env(\"NOVA_INDEX\", &index)\n"
t = open(p, encoding="utf-8").read()
assert t.count(old) == 1, "mutant 16: its line is not there once"
open(p, "w", encoding="utf-8").write(t.replace(old, ""))
print("netcut: mutant 16: the build without NOVA_INDEX")' "$DOMRS" || { git checkout -- "$DOMRS"; echo "netcut: stop"; exit 1; }
exe=$(dom_exe mutant16)
[ -n "$exe" ] && cp "$exe" "$OUT/dom_docs-mutant16"
git checkout -- "$DOMRS"
[ -s "$OUT/dom_docs-mutant16" ] || { echo "netcut: mutant 16's binary did not build: stop"; exit 1; }
[ -z "$(git status --porcelain)" ] && echo "netcut: $DOMRS restored; tree clean" || { echo "netcut: the tree is not clean: stop"; exit 1; }
unshare -rn bash "$0" --inside
rc=$?
[ "$rc" -eq 0 ] || echo "netcut: inside: exit $rc: the cut not proven, the namespace not made, dom_docs-final not green or mutant 16 not as the spec expects: stop"
# The binaries were built from the mutated and the committed files; bring
# the build back to the committed tree's.
cargo test --locked --workspace --test dom_docs --no-run > "$OUT/build-after.txt" 2>&1
echo "netcut: after: tree $([ -z "$(git status --porcelain)" ] && echo clean || echo 'NOT CLEAN')"
[ "$rc" -eq 0 ] && exit 0
exit 1
NOVA_67B2_EOF
```

  Then, each a command of its own: `bash -n "$P/exec67b2/netcut72.sh"; echo
  "exit $?"`, `python3 -I "$P/exec67b2/mutants72.py" --list` and `python3
  -I "$P/exec67b2/mutants72.py" --check`. Expected: `exit 0`; `20 mutants:
  1 2 2b 3 4 5 6 7 7p 7c 8 9a 9b 10 11 12a 12b 13 14 15`; `mutants: each
  edit's old text of the 20 mutants is there as asked` (Task 5 changed no
  file a mutant edits). This plan's draft checked that mutant 16's line,
  `        .env("NOVA_INDEX", &index)`, is in `dom_docs.rs` once, and ran
  `bash -n` on the script; it ran no namespace, build or mutant. A mutant
  whose old text a review's fix moved is brought up to date in Step 11,
  each change in the ledger. The replay printed each line as here
  (2026-12-23), the script as the replay's text had it, before fix pass
  1's `TMPDIR` checks, which print nothing when `TMPDIR` is right
  (decision 34): `exit 0`; the list;
  the check; mutant 16's line in `dom_docs.rs` once.
- [ ] **Step 2: The suite, as CI's jobs run it.** With `export
  RUST_BACKTRACE=1` after the env file in each tool call of this step, as
  in Step 3 (Global Constraints; Steps 4 and 5 run no Rust test): the
  build (`dfchk "Task 6 Step 2, before the build" && cargo build --locked
  --workspace`, then `cargo test --locked --workspace --no-run`), then `S`
  in three runs (prefix `s6`), with this step's labels, and this:

  ```sh
  grep -c 'stack backtrace' "$P/exec67b2/s6-a.txt"
  ```

  Expected: each `Finished`, no warning; `1382 1 8` (24), `2 0 0` (22) and
  `1642 0 1` (75): `3026 1 9 121`, as at Task 4 and the split's last
  commit (117 and 235 s for its first and third runs at `dd01e9d3`); `0`
  and `1` from the two `Running` counts; at least `1`, the IPv6 test's
  output now holding a backtrace; the IPv6 test the one failure; no
  `stop`. Any other output: stop, record it in the ledger, and ask the
  main session before going on; a test failing outside the task's blocks
  is decision 27's. The replay printed each line as here (2026-12-23): the
  build 0.43 s, `--no-run` 1.05 s; `S`'s runs in 127.4, 1.3 and 258.3 s,
  `3026 1 9 121`, `0` and `1`; `1`; 12,570 MiB at each reading, before the
  third run among them.
- [ ] **Step 3: `selfhost.rs`, the checks and wasm32.** With `export
  RUST_BACKTRACE=1` after the env file in each tool call of this step:
  `SH > "$P/exec67b2/sh-6.txt" 2>&1` with its build, as the Conventions'
  block writes it, with this step's labels; then the checks (Conventions,
  prefix `6`, `cargo doc` with warnings denied among them), `NV
  ./target/debug/nova fmt --check std examples selfhost; echo "exit $?"`,
  and the Playground job's wasm32 Clippy:

  ```sh
  dfchk "Task 6 Step 3, before the wasm32 clippy" && cargo clippy --locked -p nova-playground --target wasm32-unknown-unknown -- -D warnings > "$P/exec67b2/clippy-wasm32-6.txt" 2>&1; echo "exit $?"; grep -c '^warning\|^error' "$P/exec67b2/clippy-wasm32-6.txt"
  ```

  Expected: `SH` `73 passed; 0 failed; 3 ignored`, `finished in` about 150
  to 200 s (163.56 s at the split's last commit); the check `exit 0` and
  `0`; `cargo fmt` and `nova fmt` `exit 0`; both Clippy commands and the
  wasm32 Clippy `exit 0` and `0`; `cargo doc` `exit 0` and `0`; the file
  rule `diffrule: 1807a61c..the working tree: 23 files: code 4, records 11,
  snapshot 1, std 2, tests 5` and `diffrule: ok 23 files`; the lock
  `b21f30d1...`; `0`. Any other output: stop, record it in the ledger, and
  ask the main session before going on. The replay printed each line as here
  (2026-12-23): `SH`'s build 0.11 s and `SH` 167.94 s; `cargo check` 0.22 s,
  the two Clippy commands 0.26 and 0.10 s, `cargo doc` 1.84 s and the wasm32
  Clippy 1.84 s, each `exit 0` and `0`; `cargo fmt` and `nova fmt` `exit 0`;
  the file rule's two lines; the lock; `0`; 12,570 MiB.
- [ ] **Step 4: The playground, built for wasm32, under Node** (spec §4:
  WASM's std, dom's new comments with it, is embedded in the compiler the
  playground builds). Each a command of its own:

  ```sh
  dfchk "Task 6 Step 4, before the playground's build" && cargo build --locked -p nova-playground --profile playground --target wasm32-unknown-unknown > "$P/exec67b2/pg-build.txt" 2>&1; echo "exit $?"; grep -c '^warning\|^error' "$P/exec67b2/pg-build.txt"; tail -n 1 "$P/exec67b2/pg-build.txt"
  rm -rf "${P:?}/exec67b2/playground"
  node tools/playground/build.mjs target/wasm32-unknown-unknown/playground/nova_playground.wasm "$P/exec67b2/playground" > "$P/exec67b2/pg-page.txt" 2>&1; echo "exit $?"; tail -n 1 "$P/exec67b2/pg-page.txt"
  node tests/playground/node.mjs "$P/exec67b2/playground" > "$P/exec67b2/pg-node.txt" 2>&1; echo "exit $?"; grep -o 'type_error [0-9.]* ms' "$P/exec67b2/pg-node.txt"; tail -n 1 "$P/exec67b2/pg-node.txt" | cut -c1-37
  ```

  Expected: `exit 0`, `0` and `Finished`; `exit 0` and `nova_playground.wasm:
  2,381,223 bytes raw; wasm-opt not run; 736,257 bytes gzipped (zlib level
  9), the limit 5,000,000` (the split's at `dd01e9d3`, whose crates and std
  are these; binaryen is not here, so the page is built without
  `--wasm-opt`, which CI's Playground job adds); `exit 0`, `type_error <N>
  ms` (49.5 ms at the split) and `playground (Node v22.23.5): loaded in`,
  the last line's first 37 characters, the time after them cut away: Node
  compiled every example and compared each with its `.txt`. Any other
  output: stop, record it in the ledger, and ask the main session before
  going on. The replay printed each line as here (2026-12-23): the build
  `Finished` in 5.82 s; the page's line in 0.17 s; `type_error 53.5 ms` and
  the line, `node.mjs` 4.08 s (wall); 12,570 MiB.
- [ ] **Step 5: Rust 1.78, the manifests and the workflows, and the
  records.** Each a command of its own:

  ```sh
  dfchk "Task 6 Step 5, before the Rust 1.78 check" && RUSTUP_TOOLCHAIN=1.78 RUSTFLAGS="-D warnings" CARGO_TARGET_DIR="$P/exec67b2/msrv-target" cargo check --locked --workspace --offline > "$P/exec67b2/msrv.txt" 2>&1; echo "exit $?"; grep -c '^warning\|^error' "$P/exec67b2/msrv.txt"; tail -n 1 "$P/exec67b2/msrv.txt"
  rm -rf "${P:?}/exec67b2/msrv-target"
  dfchk "Task 6 Step 5, after msrv-target removed"
  git diff --numstat 2e754929 HEAD -- Cargo.lock '*Cargo.toml' .github
  git diff --name-only 2e754929 HEAD -- '*.nova' '*.snap' '*/build.rs' tools selfhost std
  sha256sum Cargo.lock
  ```

  then the records' checks, each a command of its own:

  ```sh
  D5=$(sed -n 's/^Accepted (\([0-9-]*\))\. Branch .*/\1/p' docs/adr/0072-the-dom-module-in-std-s-documentation.md); echo "$D5"; bash "$P/exec67b2/redate.sh" --check "$D5" | tail -n 1
  bash "$P/exec67b2/redate.sh" --check 2026-01-01 | tail -n 1
  python3 -I "$P/exec67b2/cites72.py" | tail -n 1; RECORD="$P/s65-answers.md" python3 -I "$P/exec67b2/thai72.py" | tail -n 1
  BASE72=$(git log -1 --format=%H -F --grep="feat: std/dom on std's site") python3 -I "$P/exec67b2/recchk72.py" | tail -n 1
  ```

  Expected: no `stop`; Rust 1.78's check `exit 0`, `0` and `Finished` (24 s
  cold in the prototype, 3.46 s from the split's cache; here its own
  target, cold, removed after; the toolchain `1.78`, never `1.78.0`); if
  it cannot read the index offline (`no matching package named ...`), that
  line stops there, the ledger says so, the pull request's body says CI's
  MSRV job settles it (Step 12), and no step goes online; then nothing
  from the `numstat` line (no manifest, lock or workflow line);
  `crates/nova-cli/tests/snapshots/stability__std_dom.snap`,
  `std/dom/lib.nova` and `std/lib.rs` from the `--name-only` line (no
  other `.nova` file, snapshot, build script, tool or N source changes);
  the lock's `b21f30d1...`; then Task 5's day and `redate: ok 9 places, 5
  history`; `redate: FAILED`; `cites: ok 17, paths 24` and `thai: ok 8`;
  `recchk: ok` (the eleven records against Task 4's commit; after Step
  11's fixes, files they change outside the records are named as Step 11
  says). Any other output: stop, record it in the ledger, and ask the main
  session before going on. The figures go in the ledger. The replay
  printed each line as here (2026-12-23): Rust 1.78's check `Finished` in
  23.42 s (cold, offline), its target 297 MiB, removed; 12,568 MiB before
  and after; nothing; the three paths; the lock; `2026-12-23` and `redate:
  ok 9 places, 5 history`; `redate: FAILED`; `cites: ok 17, paths 24` and
  `thai: ok 8`; `recchk: ok`, its base `04ae0b3d`.
- [ ] **Step 6: The mutants** (decision 25), on the committed tree.
  `mutants72.py` checks the tree clean before and after each mutant and the
  disk before each, stops under 6,451 MiB, and runs each run under a time
  limit; a killed command is restored as the Conventions say. Three calls,
  each a command of its own, each tool call's timeout 600000:

  ```sh
  dfchk "Task 6 Step 6, before the examples' mutants" && timeout 590 python3 -I "$P/exec67b2/mutants72.py" 1 2 2b 5 10 11 12a 12b 13; git status --short
  dfchk "Task 6 Step 6, before the site's mutants" && timeout 590 python3 -I "$P/exec67b2/mutants72.py" 3 4 6 8 14 15; git status --short
  dfchk "Task 6 Step 6, before MIR's and the snapshot's" && timeout 590 python3 -I "$P/exec67b2/mutants72.py" 7 7p 7c 9a 9b; git status --short
  ```

  Then:

  ```sh
  last() { awk -F '\t' '{last[$1] = $0} END {for (k in last) print last[k]}' "$P/exec67b2/mut/results.txt" | grep -c -- "$1"; }; echo "$(last 'caught, as expected') $(last 'uncaught, as the spec allows') $(last 'probe: as tried') $(awk -F '\t' '{print $1}' "$P/exec67b2/mut/results.txt" | LC_ALL=C sort -u | wc -l)"
  ```

  Expected: each mutant's line ends `tree clean`, its verdict `caught, as
  expected` (1, 2, 3, 4, 5, 6, 8, 9a, 9b, 10, 11, 12a, 12b, 13, 14 and 15),
  `uncaught, as the spec allows` (7) or `probe: as tried` (2b, 7p and 7c);
  nothing from `git status --short`; no `stop`; then `16 1 3 20`. The
  expected texts are the prototype's (`$P/proto67b2/p1/mutants.txt` and
  its logs, 0.3 to 15.8 s each: the examples' about 7 s, a build of
  `nova` and eleven of the examples; 3 and 6 the longest, the site
  analysed in three test binaries), each mutant running a test binary by
  `--test` name or a library's units, a test by filter. A mutant
  `UNEXPECTED`, or 7 `CAUGHT or failed`, or a probe `NOT as tried`, is
  recorded in the ledger with its log (`$P/exec67b2/mut/ID.log`) and goes
  to the user; nothing is changed to make it pass. Then the build, each a
  command of its own: `dfchk "Task 6 Step 6, the last build" && cargo
  build --locked --workspace`, `cargo test --locked --workspace --no-run`
  and `git status --short`, which prints nothing. The replay printed
  each line as here (2026-12-23), each `tree clean`, nothing from `git
  status --short` after each call: 1 7.5 s, 2 6.9, 2b 7.4, 5 7.7, 10 8.0, 11
  7.6, 12a 7.0, 12b 6.9 and 13 6.5 s; 3 16.0 s, 4 2.1, 6 11.4, 8 5.0, 14 0.3
  and 15 3.9 s; 7 4.1 s, 7p and 7c 1.6 s each, 9a 7.2 and 9b 0.6 s; `16 1 3
  20` (`results.txt` 21 lines, mutant 4's twice, Task 4's and this); 12,568,
  12,566 and 12,562 MiB before the three calls; the last build 7.62 s and
  `--no-run` 21.47 s, no warning, at 12,563 MiB; nothing.
- [ ] **Step 7: The network cut** (spec §6 item 10; decision 25), on the
  committed tree. One command, its tool call's timeout 600000:

  ```sh
  dfchk "Task 6 Step 7, before the network cut" && timeout 590 bash "$P/exec67b2/netcut72.sh"; echo "exit $?"; git status --short
  ```

  Expected, as the prototype's (`$P/proto67b2/p1/netcut.log`), with the
  plan's checks of the inside's outcomes (decision 25):

  ```
  netcut: proof: interfaces: lo
  netcut: proof: a connect to 192.0.2.1:443: ENETUNREACH, 0.0003 s
  netcut: proof: a connect to 127.0.0.1:443: ENETUNREACH, 0.0000 s
  <the disk's line>
  netcut: dom_docs-final from target/debug/deps/dom_docs-<hash>; nova built
  netcut: mutant 16: the build without NOVA_INDEX
  netcut: crates/nova-cli/tests/dom_docs.rs restored; tree clean
  netcut: inside: interfaces: lo
  netcut: inside: a connect to 192.0.2.1:443: ENETUNREACH, 0.0000 s
  netcut: inside: a connect to 127.0.0.1:443: ENETUNREACH, 0.0000 s
  netcut: inside: dom_docs-final: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in ...
  netcut: inside: mutant 16 (NOVA_INDEX unset): exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in ...
  netcut: inside: mutant 16: 0 lines say the network is unreachable
  netcut: inside: mutant 16: passed, uncaught, as the spec allows
  netcut: after: tree clean
  ```

  then `exit 0` and nothing from `git status --short`. The proof comes
  first, twice, each time in a namespace of its own: by itself (`proof:`),
  before the tree check, the builds and mutant 16's edit, and again first
  inside the namespace where the two binaries run (`inside:`): the
  interfaces `lo` alone, and a connect to 192.0.2.1:443 (a documentation
  address) and one to 127.0.0.1:443 (the loopback, where a session's HTTPS
  proxy listens on the host) each failing at once, under a second (any
  error at once will do, `ENETUNREACH` here, the loopback being down).
  **A failed proof is a stop the script makes itself:** an interface but
  `lo`, a connect that succeeds, times out or takes a second prints its
  line ending `stop` and exits 1 there, before anything after it runs;
  outside, `netcut: the cut is not proven: stop; nothing built, nothing
  edited`, or, inside, `netcut: inside: exit 1: the cut not proven, the
  namespace not made, dom_docs-final not green or mutant 16 not as the spec
  expects: stop` and the tree's line, then `exit 1`. **So is a wrong
  outcome inside the cut:** `dom_docs-final` must exit 0 with `test result:
  ok. 1 passed`, or `netcut: inside: dom_docs-final is not green: stop;
  mutant 16 not run`; mutant 16 must exit 0 with its one test passed and no
  line saying the network is unreachable, or `netcut: inside: mutant 16 did
  not pass as the spec expects: a build reached for an index: stop`; each
  exits 1 inside, and the script then exits 1 with the inside's `stop` line
  and the tree's. The script exits 0 only when the proof held twice,
  `dom_docs-final` passed and mutant 16 passed so. The committed binary
  passes with the network cut (0.36 s in the prototype): every build read
  its local index and synced nothing; mutant 16's passes too (0.35 s), a
  loose file's build syncing nothing either way, which is why it is
  uncaught (spec §5 mutant 16; ADR 0072 §10). Mutant 16 is never run
  outside the cut. Any other output: stop, record it in the ledger, and
  ask the main session before going on. This script is the prototype's
  `netcut72.sh` with 6.7b's checks of the inside's outcomes and exit
  status, run whole first by the replay on its text before fix pass 1's
  `TMPDIR` checks, which print nothing when `TMPDIR` is right (decision
  34); its proof and its mutant 16 edit are the
  prototype's, which ran so on 2026-12-23. The replay printed each line as
  here (2026-12-23): the four connects 0.0000 s each, the proof's and the
  inside's; 12,565 MiB on the disk's line;
  `target/debug/deps/dom_docs-2d284e6b5bd20688`; `dom_docs-final` `1 passed`
  in 0.39 s and mutant 16 in 0.40 s; `0 lines`; `exit 0`; nothing. The
  builds inside the script 0.65 s (`dom_docs`), 0.39 s (`nova`), 0.67 s
  (mutant 16) and 0.67 s (after); the script about 4 s in all, from its
  files' times (the call itself was not timed).
- [ ] **Step 8: std's site, for the review** (decision 35), at the last
  commit, through `NV` (Global Constraints), in a scratch directory of its
  own. Each a command of its own:

  ```sh
  rm -rf "${P:?}/exec67b2/site"; mkdir -p "$P/exec67b2/site"
  (cd "$P/exec67b2/site" && NV "$OLDPWD/target/debug/nova" doc --std); echo "exit $?"
  D="$P/exec67b2/site/target/doc"; find "$D" -type f | wc -l; wc -c < "$D/std/dom/index.html"; grep -o 'id="\(record\|fn\)\.[^"]*"' "$D/std/dom/index.html" | wc -l; grep -o '<pre class="code">' "$D/std/dom/index.html" | wc -l; grep -o 'href="../../std/core/index.html#type.Option"' "$D/std/dom/index.html" | wc -l; grep -c 'std::dom' "$D/search-index.js"; grep -rl 'dom/index.html' "$D/std" | wc -l; find "$D/std" -name '*.html' | wc -l
  ```

  Expected: `target/doc/std/index.html` (where `nova doc` wrote the site)
  and `exit 0`; then, as the prototype's site at `e582849b`
  (`$P/proto67b2/p1/site-after`, the same `model.rs`, std and dom's docs):
  `36` files; `46264` bytes; `67` anchors (dom's eight records, nine fields,
  20 functions and 30 methods); `11` examples, highlighted; `9` links to
  `core`'s `Option`, relative; `68` search entries; `31` and `31` (every
  std page links dom's, its sidebar). The reviewer reads
  `$P/exec67b2/site/target/doc/std/dom/index.html` as text (Step 10). Any
  other output: stop, record it in the ledger, and ask the main session
  before going on. The replay printed each line as here (2026-12-23):
  `target/doc/std/index.html` and `exit 0`, `nova doc --std` 0.45 s (wall,
  one run, through `NV`); `36`, `46264`, `67`, `11`, `9`, `68`, `31` and
  `31`.
- [ ] **Step 9: The tree, counted.** Each a command of its own:

  ```sh
  git diff --stat 1807a61c HEAD -- . ':(exclude)docs/superpowers' | tail -n 1
  git diff --check 1807a61c HEAD -- . ':(exclude)docs/superpowers'; echo "check $?"
  git diff --stat 4008dbce HEAD -- . ':(exclude)docs/superpowers' | tail -n 1
  git log --oneline 1807a61c..HEAD | wc -l
  python3 -I "$P/exec67b2/diffrule72.py" 1807a61c HEAD | tail -n 1
  ```

  Expected: ` 23 files changed, 1097 insertions(+), 34 deletions(-)`, the
  split's last commit's (`docs/superpowers` is left out: the spec's
  amendment and this plan, whose patch blocks hold the one-space context
  lines `--check` would report); `check 0`; ` 8 files changed, 9
  insertions(+), 9 deletions(-)`, the dated lines alone; `6` (this plan's
  and Tasks 1 to 5's); `diffrule: ok 23 files`. After Step 11's fixes, the
  first and the third count by the fix's lines, which the ledger names. The
  replay printed each line as here (2026-12-23): ` 23 files changed, 1097
  insertions(+), 34 deletions(-)`; `check 0`; ` 8 files changed, 9
  insertions(+), 9 deletions(-)`; `6`; `diffrule: ok 23 files`.
- [ ] **Step 10: The review** (R19; decision 28). One fresh read-only
  reviewer, **R** (a subagent with no part in the work), reading the
  branch's diff from `1807a61c`, the spec with its amendment, this plan and
  the records, for correctness against the spec, the Review Focus first
  (its items 1 to 8): every example and changed doc line of
  `std/dom/lib.nova` against dom's code (each item an example uses, its
  signature, its docs' claims, the `extern "js"` function it calls), that
  each example is the smallest that shows its item and uses no item it
  does not import; the rendered dom page once, as text, from Step 8
  (`$P/exec67b2/site/target/doc/std/dom/index.html`); the Rust against
  spec §3 (the target and `analyze_program` against
  `check_program_counted_for`, the site's second analysis and its rule,
  `ALL`, the anchors, `dom_docs.rs`' scan, rules and route, `doc_test.rs`'
  line, the tests); the doubts (mutants 7 and 16 uncaught, the doc tests'
  `FileDb`, the snapshot); and the records against spec §8 (`main`'s
  commits alone, citations that resolve, each date the commit's, the
  user's words byte for byte, the plan's path, no CI run named). **No
  reviewer runs cargo or a test** (no `S`, `SH` or `cargo` command: the
  suite's directories are shared, Global Constraints); `dom_docs`' result is
  read from its log, Step 2's third run, `$P/exec67b2/s6-c.txt` (its
  `Running tests/dom_docs.rs` section), the mutants' from
  `$P/exec67b2/mut/results.txt` and their logs, the cut's from
  `$P/exec67b2/netcut/`, and, for a reading after Step 11's fixes, that
  step's `$P/exec67b2/s6-fix-dom.txt`. **Every run of `nova` by the
  reviewer follows the one rule** (Global Constraints): the env file
  sourced in that tool call, then `NVTAG=R` set, then the command through
  `NV`, `NV <the repository>/target/debug/nova build --target wasm -o out
  main.nova` run from a scratch directory of its own under
  `$P/exec67b2/review-R/`, the binary's path written in full, which sets
  `NOVA_INDEX` to the empty local `$P/exec67b2/index-empty` and
  `NOVA_HOME` to the reviewer's own `$P/exec67b2/nv-home-R`, made afresh,
  before `nova` starts; never `nova` bare, and never with `NOVA_INDEX`
  unset, which means the default index on GitHub; every tool call with
  its own timeout (Conventions). The reviewer's brief quotes this rule and
  its letter. It writes its findings to `$P/exec67b2/review-R.md`, each
  with its place and its severity, and changes nothing in the repository.
  If that write is refused, the reviewer puts its full report in its
  final message instead; the main session does not save a refused report,
  and restates the findings in the brief for Step 11's fixes.
- [ ] **Step 11: The review's fixes,** one pass. Each finding is fixed in
  the smallest way or answered in the ledger; every fix is test first
  where a test can show it (an example by `dom_docs`, red first on the old
  text where the finding says the example is wrong; a rule by a mutant);
  then what the fix touches runs again (below), and, after the commit, the
  mutants it touches. The records come before this step, so a fix that
  changes what a record says, or moves a line one cites, brings it (and
  `cites72.py`'s rows) up to date in the same commit, each record keeping
  the day Task 5 wrote. **A fix that adds a dated line** to a record adds a
  `HISTORY` row to `$P/exec67b2/redate.sh` for it, finding that date by its
  own words as the other rows do, and records the row in the ledger; then
  `redate.sh --check` on a wrong day must still print `redate: FAILED`, and
  on the record's own day `redate: ok`. First the commit's message, which
  the checks read:

```sh
cat > "$P/exec67b2/msg-67b2-fix.txt" <<'EOF'
6.7b2: the review's fixes

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  Then what runs again, with this step's labels, each tool call with
  `export RUST_BACKTRACE=1`, as in Steps 2 and 3: **for dom's docs alone,**
  the build (std's text is embedded in `nova`), `S --test dom_docs >
  "$P/exec67b2/s6-fix-dom.txt" 2>&1`, `S --test std_docs --test gate --test
  stability --test doc_test > "$P/exec67b2/s6-fix-site.txt" 2>&1`, `NV
  ./target/debug/nova fmt --check std examples selfhost`, Step 4 (the
  playground embeds dom's text) and Step 8 (the page the reviewer read);
  **for a `.rs` file,** Step 2's suite, Step 3's `SH` and checks, and Step
  8, and, for a library's or a binary's `.rs` file (not a test's), Step
  5's Rust 1.78 check (with its `msrv-target` removed after) and Step 4
  (the playground builds the compiler's crates for wasm32); **for a
  record,** Step 5's records' checks. Always the checks' file rule and
  the lock. Expected: as in Steps 2 to 5 and 8, the counts up by any test
  the fix adds, each
  clean (the site's byte count may move with a doc line; its anchors'
  and examples' counts do not unless the fix says so). Then, before the
  commit, Step 5's records' checks, with the message
  (`python3 -I "$P/exec67b2/recchk72.py" "$P/exec67b2/msg-67b2-fix.txt"`,
  `BASE72` as there). Expected: as in Step 5; `recchk: ok`, or, if the fix
  changed files outside the eleven records, `FAIL files: not records:
  [...]` naming exactly those files, any other `FAIL` line being on one of
  them (code, std and tests the records' rule does not bind), each judged in
  the ledger, none on a record or the message. Then one commit, `6.7b2: the
  review's fixes`: `git add -A`, `git status --short`, `git commit -F
  "$P/exec67b2/msg-67b2-fix.txt"`. No finding, no commit.

  Then the mutants the fix touches, on the committed tree: `mutants72.py`
  is brought up to date first for any mutant whose old text the fix
  changed (`--check` names the first whose old text is not there as asked;
  that one is brought up to date and `--check` run again, until it passes),
  each change in the ledger; then `dfchk "<label>" && timeout 590 python3
  -I "$P/exec67b2/mutants72.py" <the mutants the fix touches>`, as in Step
  6; `netcut72.sh` again if `dom_docs.rs` changed. Expected: each as in
  Steps 6 and 7; nothing to commit. The results go in the ledger and in
  `mut/results.txt`, whose last line for each mutant Step 12 counts.
- [ ] **Step 12: The pull request, on the user's word** (decision 29).
  Write the body:

```sh
cat > "$P/exec67b2/pr67b2-body.md" <<'EOF'
## Summary

Phase 6.7b2, `std/dom` in std's documentation (spec `docs/superpowers/specs/2026-12-23-phase-6-7b2-std-dom-design.md` with its dated amendment of @AMENDED@; plan `docs/superpowers/plans/2026-12-23-phase-6-7b2-std-dom.md`; ADR 0072): the part of the Phase 6 plan's documentation gate that says std's documentation tests cover every public module, `std/dom` included. `nova doc --std`, and every project's `nova doc`, now analyse std a second time for WebAssembly and add `std/dom`, the module only a WebAssembly build has, to std's site: its page, its 67 items with their signatures linked to std's other pages, the sidebar and the search index. dom's docs gain eleven examples, one for the module and ten on its main items, each a whole program that a new test builds for WebAssembly with no diagnostic; they are built, not run, and `nova test --doc --std` stays native. `stability__std_dom.snap` now holds dom's signatures. 6.7 is four pull requests, as the maintainer chose: this is the third, before the references (6.7c). No language, std code, command flag, diagnostic or dump changes; the self-hosted compiler is untouched; no dependency changes.

## Changes

- `nova-driver`: `Options::target`, native by default; `analyze_program` analyses for it: that target's std modules and resolver rules, and, for WebAssembly, MIR lowered with `std/rt`, as `nova check --target wasm` lowers it. `nova-lsp`'s two `Options` literals name the native target.
- `nova-doc`: std's site from two analyses, native std's modules and each module only WebAssembly's std has, by rule (`std/dom` today); the doc tests still read native std's package alone.
- `std/lib.rs`: `dom` in `ALL`, 23 modules. `std/dom/lib.nova`: eleven examples in its doc comments; its code unchanged.
- `crates/nova-cli/tests/dom_docs.rs` (new): every code block of dom's docs built with `nova build --target wasm`, each with a local empty package index and a home of its own. `doc_test.rs`: no `std::dom` doc test. nova-driver's two tests of the target, nova-doc's unit of the site, and the tests' `common::anchors`, which finds an impl's type on its own page first, so dom's `Response` and http's each keep their methods.
- `crates/nova-cli/tests/snapshots/stability__std_dom.snap` (new).
- ADR 0072; the two READMEs; `CHANGELOG.md`'s `[Unreleased]`; dated notes in the Phase 6 plan, the master spec and ADRs 0047, 0062, 0064, 0070 and 0071.

## Testing

- [x] `cargo test --workspace` passes: `@SUITE@` (passed, failed, ignored) here, with `RUST_BACKTRACE=1`, the one failure an IPv6 test this machine cannot run. Expected on CI: `3027 0 9`, `3024 0 9` and `2998 0 9` on Linux, macOS and Windows, one more test binary (`dom_docs`).
- [x] `cargo test --workspace --test selfhost` passes: 73 passed, 3 ignored, in @SH@ s here.
- [x] `cargo fmt --all -- --check` passes.
- [x] `cargo clippy --all-targets --all-features -- -D warnings` passes, on the local stable, as does the Playground job's Clippy for wasm32.
- [x] `cargo clippy --all-features --test selfhost -- -D warnings` passes.
- [x] New tests added for new functionality: 4 in the workspace; @MUTANTS@ mutant runs, @ASEXPECTED@ caught as expected, one uncaught as the spec allows (MIR's target ignored, which no program shows today) and three probes; the `dom_docs` binary run with the network cut, green, and its build without its package index passing there too (a loose file syncs nothing).
- [x] CHANGELOG.md updated.
- `RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps`: no warning. The playground built for wasm32 and `node tests/playground/node.mjs`: green, the module about 2.5 KB larger gzipped (dom's comments, embedded with WebAssembly's std). Rust 1.78: `cargo check --locked --workspace` under `-D warnings`, @MSRV@. The examples test: eleven builds, about 0.35 s on four threads here. `nova doc --std` takes about 0.15 s more, for the second analysis. No manifest, lock or workflow changes.

## Stability

- [x] Changes nothing the stability promise covers
- [ ] Changes std's public API or a command's `--help`: the snapshots are updated, and the diff is meant
- [ ] Needs an RFC (docs/rfcs/README.md): RFC ____
- [ ] Breaks the promise, or is an exception: recorded in CHANGELOG.md and an ADR

std's public API does not change: dom's signatures are as they were, and the new `stability__std_dom.snap` holds them, as `docs/stability.md` already promised std's API on both targets, `std/dom` included. std's site gains a page; `nova_driver::Options` gains a field, and the Rust crates' API is not promised.

## Phase Gate Criteria

Phase 6.7b2's gate (spec §12), the plan's gate item 3, its `std/dom` part. Run here, on Linux: dom in `nova_std::ALL`, its docs, its module example, its page, its 67 anchors and its links held by `std_is_documented`, `every_std_module_has_an_example` and `gate.rs`; every example built for WebAssembly by `every_example_in_dom_s_docs_builds_for_wasm`; dom's signatures by `stability__std_dom.snap`; the target by nova-driver's two tests; dom out of the native doc tests by `doc_test.rs` and nova-doc's unit; the mutants; fmt, Clippy, rustdoc, MSRV 1.78, the suite and `selfhost.rs`. Every example and doc line of dom was read against dom's code by the plan's fresh reviewer. For this pull request's CI to show, not yet run: the examples' builds on Windows and macOS, and their time there; the Playground job's optimised build and its browser run; the MSRV job's wasm32 check of the playground; the Test counts on three systems. Gate item 3's other parts: 6.7a's and 6.7b's are done, the references' are 6.7c's, and the book's and the site that serves std's pages are 6.8's.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  Then its figures, from this branch's last runs (Steps 2 to 6, or Step
  11's if it ran them again), all in one tool call, since the variables
  live in its shell alone:

  ```sh
  suite=$(cat "$P/exec67b2/s6-a.txt" "$P/exec67b2/s6-b.txt" "$P/exec67b2/s6-c.txt" | grep '^test result' | awk '{p += $4; f += $6; i += $8} END {print p, f, i}')
  sh=$(grep -ho 'finished in [0-9.]*s' "$P/exec67b2/sh-6.txt" | sed 's/finished in //; s/s$//')
  amended=$(sed -n 's/^## Amendment (\([0-9-]*\))$/\1/p' docs/superpowers/specs/2026-12-23-phase-6-7b2-std-dom-design.md)
  msrv="not run here, its index unreadable offline: CI's MSRV job settles it"; tail -n 1 "$P/exec67b2/msrv.txt" | grep -q Finished && [ "$(grep -c '^warning\|^error' "$P/exec67b2/msrv.txt")" = 0 ] && msrv="clean, offline"
  last() { awk -F '\t' '{last[$1] = $0} END {for (k in last) print last[k]}' "$P/exec67b2/mut/results.txt" | grep -c -- "$1"; }
  asexpected=$(last 'caught, as expected'); total=$(awk -F '\t' '{print $1}' "$P/exec67b2/mut/results.txt" | LC_ALL=C sort -u | wc -l)
  echo "suite '$suite'; selfhost '$sh'; amended '$amended'; msrv '$msrv'; mutants $total, caught as expected $asexpected"
  sed -i "s/@SUITE@/$suite/; s/@SH@/$sh/; s/@AMENDED@/$amended/; s/@MSRV@/$msrv/; s/@MUTANTS@/$total/; s/@ASEXPECTED@/$asexpected/" "$P/exec67b2/pr67b2-body.md"
  grep -c '@[A-Z_]*@' "$P/exec67b2/pr67b2-body.md"
  grep -cE '`[0-9]+ [0-9]+ [0-9]+` \(passed|3 ignored, in [0-9.]+ s here|amendment of 20[0-9]{2}-[0-9]{2}-[0-9]{2};|; [1-9][0-9]* mutant runs, [1-9][0-9]* caught as expected|-D warnings`, (clean|not run)' "$P/exec67b2/pr67b2-body.md"
  ```

  Expected: `suite '3026 1 9'; selfhost '<Step 3's time>'; amended '<the
  plan's commit's day>'; msrv 'clean, offline'; mutants 20, caught as
  expected 16`, or this run's own figures, none empty; then `0` (no
  placeholder left) and `5` (the five lines hold values where the
  placeholders were; an empty variable fails this count). Any other count:
  the body is written again from its here-document and this block run
  again, in one tool call. If Step 11 added tests, the "Expected on CI"
  counts and the new tests' line are brought up to date first, and
  recorded in the ledger; a fix commit adds a line under Changes. Check
  it: no local path (`grep -c '/tmp\|/home\|/root\|exec67b2'
  "$P/exec67b2/pr67b2-body.md"` prints 0), no inner attribute (`grep -c
  '#!\[' ...` prints 0), no person, no model identifier, the last three
  lines as written.

  Then the main session asks the user for the push and the pull request,
  with the branch's head and the figures. **Stop here until the user
  answers.** On their word, each a command of its own:

  ```sh
  git push -u origin claude/loving-archimedes-frtf5q-67b2
  gh api -X POST 'repos/{owner}/{repo}/pulls' -f title='Phase 6.7b2: `std/dom` in std'"'"'s documentation' -f head=claude/loving-archimedes-frtf5q-67b2 -f base=main -F body=@"$P/exec67b2/pr67b2-body.md" --jq '.number, .html_url, .head.sha, .draft'
  gh api 'repos/{owner}/{repo}/pulls/<n>' --jq .body > "$P/exec67b2/pr67b2-body-back.md"; diff "$P/exec67b2/pr67b2-body.md" "$P/exec67b2/pr67b2-body-back.md" > "$P/exec67b2/pr67b2-body-diff.txt"; echo "diff $?"; tail -n 3 "$P/exec67b2/pr67b2-body-back.md"
  gh api 'repos/{owner}/{repo}' --jq '.owner.login, .name'
  ```

  The push is retried on a network error, up to four times, each retry a
  later tool call of its own, never after a `sleep`. Expected: the pull request's number and address, the head's 40
  hex digits (`git rev-parse HEAD`'s) and `false` (not a draft, R18); then
  `diff 1`: the server is expected to rewrite the body's last lines
  (decision 24; on #161, #167 and #168 they came back as the session's
  address, a rule and the server's own "Generated by" line),
  `pr67b2-body-diff.txt` showing those lines and nothing else. The one
  re-send follows the plan's rule (decision 24): if the body came back
  changed, `gh api -X PATCH 'repos/{owner}/{repo}/pulls/<n>' -F
  body=@"$P/exec67b2/pr67b2-body.md" --jq .number` once, the read-back and
  `diff` again, and the main session tells the user what the body says,
  whatever it is; no more sends. Then `subscribe_pr_activity` with the
  owner and the repository the last command printed, and the number. A 403
  from the proxy on any of these is a denial: the main session tells the
  user and stops.
- [ ] **Step 13: CI on the pull request.** When the run finishes (the
  subscription wakes the session), the main session finds CI's run for the
  head (Conventions: `ci.yml`, `event=pull_request`, the run whose
  `head_sha` is the head's) and its jobs, and checks which workflows ran
  for the head (`actions/runs?head_sha=`: CI's alone, decision 23); the
  helper (Conventions), given the run's id and its jobs' ids, writes
  `$P/exec67b2/ci-<run>.txt`. Expected (decision 23; spec §4):
  - **21 jobs, all green.** Test: `3027/0/9`, `3024/0/9` and `2998/0/9` on
    Linux, macOS and Windows (`main`'s `3023/0/9`, `3020/0/9` and
    `2994/0/9` at `2e754929`, with the four new tests on each: none is
    limited to a system; the IPv6 test passes there), 121 `test result:`
    lines each; the `dom_docs` binary's `test result: ok. 1 passed` on
    each, its time in the ledger, and `gate.rs`', `stability.rs`' and
    `nova-doc`'s units' times beside `main`'s; the advisory `--ignored` step
    121 `test result:` lines on each system (`main`'s 120; `dom_docs`
    adds one, with no ignored test), with `main`'s counts: Linux `9/0/0`,
    macOS 6 passed and 3 failed (its three GC and task-root tests, advisory
    and old), Windows `9/0/0`. **Clippy** (three legs): both Clippy runs
    and the `cargo doc` step `Finished`, no warning. **MSRV (1.78):** `Finished`,
    about `main`'s 63 s. **Selfhost:** as on `main`, the bootstrap S1 == S2
    == S3, `main`'s 7,792,288 bytes. **Playground:** green, `node.mjs` and
    the browser run as on `main`, the module within its budget, about 2.5
    KB larger gzipped. **Browser, Installed nova, Packaged nova, Rustfmt,
    Dependencies, VS Code extension:** green, their figures about `main`'s.
  - **What Windows and macOS report** (spec §4; decision 33): an example
    that does not build there, its lines copied by the helper into the
    summary, goes to the user with the job's lines, and a fix waits for
    their word (below); `dom_docs`' times on the three systems go to the
    ledger and to the user with the gate, not into ADR 0072 (its §9's
    figures are local, and say CI's come with the pull request).
  - **A job GitHub cancelled with no runner:** the main session asks the
    user, and on their word re-runs the run's failed jobs once
    (Conventions, "Writes").
  - **Any other failure or difference** from these figures, a workflow
    other than CI among them: the helper copies the failing test's output
    into the summary; the main session reports it to the user, and a fix
    waits for their word: a forward commit, test first, as in Step 11, the
    records brought up to date in the same commit. Its message first, then
    its subject set to what it fixes in place of the angle brackets'
    words, each a command of its own:

```sh
cat > "$P/exec67b2/msg-67b2-ci.txt" <<'EOF'
6.7b2: <what this pull request's CI showed, fixed>

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

    `sed -i '1s/<.*>/WORDS/' "$P/exec67b2/msg-67b2-ci.txt"` with the
    subject's words, which hold no `/`, `&` or backslash, then `head -n 1
    "$P/exec67b2/msg-67b2-ci.txt" | grep -c '[<>]'`, which prints `0`, and
    `head -n 1 "$P/exec67b2/msg-67b2-ci.txt"`, the subject as meant. Then,
    before the commit, what runs again, as Step 11 lists it for the files
    the fix changes, always the checks' file rule and the lock, and the
    message's check, `python3 -I "$P/exec67b2/recchk72.py"
    "$P/exec67b2/msg-67b2-ci.txt"` with `BASE72` as in Step 5 (Expected as
    in Step 11); Step 5's other records' checks if it touches a record,
    with a `HISTORY` row in `redate.sh` if it adds a dated line; and the
    mutants whose files it changes, after the commit, as in Step 11. Then
    `git add -A`, `git status --short`, `git commit -F
    "$P/exec67b2/msg-67b2-ci.txt"`, the push on the user's word, and this
    step again.

  The figures go in the ledger.
- [ ] **Step 14: The merge, on the user's word** (decision 30).
  - The main session asks the user to merge, with CI's figures and what
    Windows and macOS reported. **Stop here until the user answers.**
  - **Has `main` moved?** `git fetch origin main` (retried as the push is),
    then `git rev-parse origin/main`, which must print the 40 hex digits of
    `2e754929`, the spec commit's parent (`git rev-parse 2e754929` prints
    them). If it prints another, `main` moved: stop, and the main session
    asks the user, with `git log --oneline 2e754929..origin/main`; `main`'s
    ruleset asks for the branch up to date, and nothing is merged until
    they answer.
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
  - **Then `main` again:** `git fetch origin main` (retried as the push is);
    `git diff --stat HEAD origin/main` prints nothing (the merged tree is
    the branch's), and `git log --format='%H %s' 2e754929..origin/main`
    lists the pull request's commits (the spec's approval, this plan's,
    Tasks 1 to 5's, and the review's and CI's fixes if any), each with a
    new hash; `main`'s hashes go in the ledger.
  - **If a fetch is refused** (by a permission or safety rule, or a network
    error after the retries), read only: `gh api
    'repos/{owner}/{repo}/commits/main' --jq '.sha, .commit.tree.sha'`
    gives `main`'s head and its tree, which stand for `origin/main` in the
    checks above (before the merge, its head against `2e754929`; after it,
    its tree against `git rev-parse 'HEAD^{tree}'`). Record the refusal and
    the comparison in the ledger.

## After the merge

### Task 7: `main`'s CI, the checks on `main`, and 6.7b2's gate

- [ ] **Step 1: `main`'s CI.** Arm a check-in (`send_later`, about 20
  minutes; Conventions); when it fires, find `main`'s CI run for the merged
  head (the runs of `ci.yml` with `branch=main&event=push`, the one whose
  `head_sha` is `main`'s head after Task 6, Step 14), read its `status`
  and `conclusion`, and arm another check-in if it is not `completed`. It
  is accepted by its conclusion, `success`, and its tree: `git diff --stat
  HEAD origin/main` prints nothing, or, if the fetch was refused, the tree
  of `gh api 'repos/{owner}/{repo}/commits/<its head_sha>' --jq
  .commit.tree.sha` is `git rev-parse 'HEAD^{tree}'`. A job GitHub cancels
  with no runner is re-run once on the user's word, as on the pull request.
  The helper summarises its logs as for Task 6, Step 13; the figures go in
  the ledger, each against Task 6, Step 13's (the same counts, 21 jobs,
  `dom_docs` and its times on three systems, the Playground job, the MSRV
  job's time, the bootstrap's size). The Benchmarks workflow runs, as
  after every merge.
- [ ] **Step 2: The checks on `main`.** On a detached `origin/main` (`git
  checkout --detach origin/main`, then back to the branch; if the fetch was
  refused, on the branch itself, whose tree Step 1 found to be `main`'s),
  each a command of its own:

  ```sh
  dfchk "Task 7 Step 2, before the build" && cargo build --locked --workspace
  cargo test --locked --workspace --no-run
  dfchk "Task 7 Step 2, before the gate's tests" && S --test dom_docs --test gate --test std_docs --test stability --test analyze > "$P/exec67b2/main-gate.txt" 2>&1; echo "exit $?"; grep '^test result' "$P/exec67b2/main-gate.txt" | awk '{p += $4; f += $6; i += $8; n += 1} END {print p, f, i, n}'
  dfchk "Task 7 Step 2, before nova-doc's units" && cargo test --locked -p nova-doc --lib > "$P/exec67b2/main-units.txt" 2>&1; echo "exit $?"; grep '^test result' "$P/exec67b2/main-units.txt"
  dfchk "Task 7 Step 2, before cargo doc" && RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps > "$P/exec67b2/main-doc.txt" 2>&1; echo "exit $?"; grep -c '^warning\|^error' "$P/exec67b2/main-doc.txt"
  python3 -I "$P/exec67b2/diffrule72.py" 1807a61c HEAD | tail -n 1
  sha256sum Cargo.lock
  python3 -I "$P/exec67b2/cites72.py" | tail -n 1; RECORD="$P/s65-answers.md" python3 -I "$P/exec67b2/thai72.py" | tail -n 1
  git status --short
  ```

  and Task 6, Step 5's first record check (`redate.sh --check` on ADR
  0072's day). Expected: each `Finished`; `exit 0` and `22 0 0 5`
  (`dom_docs.rs` 1, `gate.rs` 2, `std_docs.rs` 2, `stability.rs` 3 and
  nova-driver's `analyze.rs` 14, or more by Task 6's fixes); `exit 0` and
  `test result: ok. 70 passed; ...`; `exit 0` and `0`; `diffrule: ok 23
  files` (or Task 6's count); `b21f30d1...`; `cites: ok 17, paths 24` and
  `thai: ok 8`; nothing from `git status --short`; and `redate: ok 9
  places, 5 history`. Then back to the branch.
- [ ] **Step 3: The gate** (spec §12, decision 32), for the user, item by
  item, from the ledger: merged by rebase on their word, CI green on the
  pull request and on `main`'s merged commit; the plan's gate item 3, its
  `std/dom` part (`docs/phase-6-plan.md:54-55`), each held by its test;
  what the decisions add (N1 to N6, R19); CI green on three systems; ADR
  0072 and §3.8's notes merged; `dom_docs`' times on the three systems;
  anything Windows or macOS reported. Gate item 3's other parts are
  6.7c's (the references) and 6.8's (the book, and gate item 4's site with
  `std/dom`). Then 6.7c waits for the user's word.
