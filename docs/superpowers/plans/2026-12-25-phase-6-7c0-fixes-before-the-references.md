# Phase 6.7c0, fixes before the references, Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use
superpowers:subagent-driven-development (recommended) or
superpowers:executing-plans to implement this plan task-by-task. Steps use
checkbox (`- [ ]`) syntax for tracking.

**Goal:** mend, in both compilers, what the references that come next (6.7c,
of the commands and `nova.toml`; 6.7c2, of the language) could not describe
honestly, as the spec has it on the user's decisions Q1 to Q4, P1 to P4, R9,
R11 and R12, and as its amendment has it on the answers of 2026-12-26 to
2026-12-29. An integer division by zero, and `MIN / -1`, panic with a
message on every backend; `MIN % -1` is 0; a shift's amount is taken modulo
64 in a release build too. `main` returns nothing and is not a constant
(E0601). A name declared twice in one list is E0403. The parser refuses
malformed text and open range patterns; `self` comes first, once and with no
type; `pub` stands only where it means something. The lexer refuses a number
run into a word, one too large, and a lone carriage return. A value whose
type is not yet known is no longer taken for one that never comes, and a
`match` of guarded arms alone is E0020. Each change is in S0 and in N, but
for the few that the spec's §3.11 and the amendment's item 8 name as S0's
alone. One pull request of twelve commits, this plan's and the spec's apart.
No new crate, dependency, flag, command, workflow or CI job. After the
merge, on the user's word: `main`'s CI, the checks on `main`, and spec §12's
gate; then 6.7c waits for the user's word.

**Architecture** (S0 is the Rust compiler under `crates/`, N the Nova
compiler under `selfhost/`; `MIN` is the smallest `Int`; one task a commit,
the cut of the amendment's item 16):

| Task | The commit's subject | Tests block | Code block | The commit |
|---|---|---|---|---|
| 1 | `test: the differential's children may run for 300 seconds` | `t1-tests` | none | 1 file, +9 -7 |
| 2 | `fix: integer division by zero panics on every backend` | `t2-tests` | `t2-code` | 23, +747 -86 |
| 3 | `fix: a shift's amount is taken modulo 64 in a release build` | `t3-tests` | `t3-code` | 8, +177 -25 |
| 4 | `main returns nothing, and is not a constant (E0601)` | `t4-tests` | `t4-code` | 25, +451 -87 |
| 5 | `A name declared twice in one list is E0403` | `t5-tests` | `t5-code` | 24, +799 -78 |
| 6 | `The parser refuses malformed text and half-open ranges` | `t6-tests` | `t6-code` | 45, +1226 -186 |
| 7 | `self comes first, once and untyped, and pub goes where it means something` | `t7-tests` | `t7-code` | 17, +362 -36 |
| 8 | `The lexer refuses a number run into a word, one too large, and a lone CR` | `t8-tests` | `t8-code` | 25, +779 -150 |
| 9 | `fix: an operation or a call with an operand that never returns` | `t9-tests` | `t9-code` | 12, +434 -20 |
| 10 | `fix: a value whose type is not yet known is a value` | `t10-tests` | `t10-code` | 21, +1843 -89 |
| 11 | `fix: guarded arms alone cover no value (E0020)` | `t11-tests` | `t11-code` | 7, +172 -18 |
| 12 | `docs: ADR 0073, and the notes for 6.7c0` | none | `t12-records` | 14, +1142 |

- **Task 13, at the last commit:** the suite and `SH` again, the bootstrap,
  the playground, Rust 1.78, the records' checks, spec §5.3's mutants, the
  review by two fresh readers and one fix pass (`6.7c0: the review's
  fixes`), the push and the pull request on the user's word, CI, and the
  merge by rebase on the user's word.
- **Task 14, after the merge:** `main`'s CI, the checks on `main`, and spec
  §12's gate for the user.

**Tech Stack:**
- Rust (MSRV 1.78, edition 2021) for S0 and the tests; Nova for N, its own
  tests, the cases and the golden programs; JavaScript for the WASM shim's
  test under Node 22; clang 18.1.3 for the release builds; Markdown for the
  pages and the records; Python 3 and bash for this plan's checks, the
  standard library alone.
- **No new crate, and no lock change:** no manifest changes, and
  `Cargo.lock`'s sha256 is
  `b21f30d13219b7313eed2c08d60796d84afaffa8b292b7d70fc5ccc1813043d7` at
  `afca12ae`, at every task and at the last commit.

**Spec:**
`docs/superpowers/specs/2026-12-25-phase-6-7c0-fixes-before-the-references-design.md`,
approved by the user on 2026-12-25 with R1 to R24, as drafted (`afca12ae`),
with its dated amendment, which this plan's commit appends (decision 23).
Read the spec's header, §1 to §12, and the amendment, before Task 1. Where
the two differ, the amendment holds.

**Base:** `afca12ae` ("docs: the Phase 6.7c0 spec is approved"), on `main`
`f42ebda2` (6.7b2 merged, #169, ADR 0072). The whole suite there gives
`3026 1 9 121` (passed, failed, ignored, and `test result:` lines), the
IPv6 test the only failure, as 6.7b2's last runs gave it (its ledger);
`selfhost.rs` 73 passed and 3 ignored; N's own tests 124. The branch is
`claude/loving-archimedes-frtf5q-67c0`, local, never pushed, at `afca12ae`,
then this plan's commit (decision 23).

**Checked on 2026-12-31, before execution:**
- **The prototype** (spec §6), on a local branch, `proto/6-7c0`, from
  `afca12ae`, never pushed, from 2026-12-25 to 2026-12-29: 27 commits, the
  tip `bf92342f`, tree `184c5e9f`. Against `afca12ae`, 182 files, 8,091
  lines added and 732 removed: the code, the tests and the pages 6,949 and
  732 (S0's sources with their unit tests 1,828 and 342, N's 768 and 211,
  S0's other tests 1,605 and 84, N's tests 729 and 22, the cases 1,041 and
  12, the golden programs 899 and 23, the pages 79 and 38), the records
  1,142. What it found is ADR 0073's §13 and §14; in short, on one Linux
  machine with four CPUs:
  - N executes 0.22% more instructions to check its own source (the stop is
    3%); a loop whose divisor or amount is a literal compiles to the same
    bytes; a loop of nothing but remainders by a variable executes 23% more.
  - S0's lexer takes 2% to 3% longer on real files; `cargo bench -p
    nova-lexer` is 46% to 59% slower, the one stop reached, accepted by the
    user (decision 6).
  - Hello world on WASM, with its page's script, is 5,332 bytes gzipped
    (5,124 before; the stop is 8 KB). The playground's module is 741,226
    bytes gzipped without `wasm-opt` (736,257 before).
  - The bootstrap: S1 == S2 == S3, 7,670,616 bytes, N's `.ll` 13,212,082.
  - 117 mutants in 259 runs, 255 caught, 4 of two mutants that change
    nothing that can be seen (decision 16).
- **The split** (decision 12): a local branch, `split/6-7c0-p`, from
  `afca12ae`, 22 commits, one a patch, its last tree the prototype's,
  `184c5e9f`. Every patch applies with plain `git apply`, in order, on
  `afca12ae`; 13,346 lines in the blocks of this plan.
- **The reds and the greens,** at each commit of the split (decision 13).
  Each task's Expected holds its figures. At each code commit the lints, the
  documentation, N's own tests, the whole suite and `SH` ran clean but for
  the IPv6 test: `3026` tests passed after Task 1, then `3040`, `3041`,
  `3045`, `3053`, `3066`, `3069`, `3078`, `3087`, `3109` and `3111` after
  Tasks 2 to 11, and `3111` after Task 12.
- **The times,** on this machine, three parts side by side: the suite 5.2 to
  8.5 minutes where its parts one after another would take 12.5 to 21; `SH`
  3.5 to 5.6 minutes where they would take 9 to 15.
- **The disk:** 10,190 MiB free when the split's runs began; the lowest
  reading while a suite ran, 8,114.

## Global Constraints

- **The workspace's minimum Rust stays 1.78,** edition 2021. CI's MSRV job
  runs `cargo check --locked --workspace` under it with `RUSTFLAGS=-D
  warnings`. **Here that toolchain is named `1.78`,** and every command
  names it so, `RUSTUP_TOOLCHAIN=1.78`: the name `1.78.0` would make rustup
  install a toolchain from the network, and the env file's
  `RUSTUP_AUTO_INSTALL=0` makes such a slip fail instead. The prototype's
  check was clean at its tip; Task 13 runs it at the last commit, offline,
  in a target directory of its own.
- **No dependency or lock change.** No manifest, lock or workflow line
  changes. Every cargo command passes `--locked`; `checks` compares
  `Cargo.lock`'s sha256 with the one above at every task. If a step seems to
  need a dependency, a tool or an action, stop that task and ask the user,
  through the main session.
- **No network in any step.** Nothing here installs, fetches or updates; the
  env file exports `CARGO_NET_OFFLINE=true`. Every `nova`, started by a test
  or by hand, has a `NOVA_INDEX` that is a local empty directory and a
  `NOVA_HOME` of this plan's own, both from the env file: a `NOVA_INDEX` unset
  or empty names the default index on GitHub
  (`crates/nova-index/src/location.rs:6`). The only network use is the main
  session's steps on GitHub (decision 19), each write on the user's word but
  for that decision's one re-run.
- **The disk: every reading at 6,451 MiB or more,** so that no build comes
  near 6,144 MiB, the floor for this machine; at least 9,000 before the
  whole suite (decision 22). `dfchk` reads it, and a `stop` it prints is a
  stop for the task: nothing more runs, the reading goes in the ledger, and
  the main session asks the user. Never `cargo clean`, and never remove what
  `target/` holds. **`/tmp/nova-*` is never cleaned,** nor anything else
  outside `$P/exec67c0/`; freeing more is the user's to say.
- **The process limit.** Every shell joins the pids control group
  `nova-limit`, 600 tasks, through the env file; the split ran three parts
  side by side within it.
- **The toolchains here,** and nothing new: Rust 1.97.0 (stable, from
  `rust-toolchain.toml`) with the `wasm32-unknown-unknown` target, and 1.78
  (`x86_64` alone); Node 22; clang 18.1.3, as CI pins it; Python 3, its
  standard library alone.
- **One tree, one build at a time.** Never build in another worktree. Never
  run two cargo builds into `target/` at once: `build` ends before any part
  starts, so that the parts only run what is built. At most three parts run
  side by side, each with a `TMPDIR` of its own, since the tests' fixed
  directories lie under it; never the suite beside `SH`, and never either
  beside the mutants (decision 14).
- **Host builds select the whole workspace,** `--workspace`, but where the
  mutants' script runs one crate's tests, `boot` builds the release runtime
  by `-p nova-runtime`, and Task 13 builds and lints the playground as
  `ci.yml` writes it, with `-p nova-playground`. Never `-p` beside
  `--workspace`: that selects everything, as the split once found.
- **insta writes nothing here:** no step sets `INSTA_UPDATE`, the env file
  unsets every variable that insta reads, and `checks` finds no `.snap.new`.
- **What this pull request changes** is each task's blocks and
  `docs/superpowers/`, exactly: after each commit, `same` compares the tree
  with the split's commit of that task; Task 12 compares before it writes its
  dates (decision 12).
- **The plan's removals.** `cleantmp` empties the temporary directory, and
  only when `TMPDIR` is the executor's own, `$P/exec67c0/tmp`; any other value
  (`/tmp`, empty or unset) makes it print `cleantmp: TMPDIR is not the
  executor's: stop` and return 1 before its `find`. `dfchk` calls it, and
  every function that builds or tests calls `dfchk`, but `ntests`, which
  follows a `build`. `mutants73.py` empties the same directory under the same
  guard. Task 13 names each directory of its own that it removes, by its
  literal path. Nothing else is removed, and nothing is written under
  `$P/proto67c0/`, `$P/split67c0/` or `$P/plan67c0/`, but by `assemble.py`
  before the plan's commit: it builds the draft and the inlined plan anew from
  `build/`, where alone the text is mended.
- **Never use the Write or Edit tool for text that holds a backslash-u
  escape,** a backslash and `u` followed by four hex digits or by a code in
  braces: they decode the escape into the character. `t8-tests`, `t12-records`
  and `mutants73.py` hold some. The blocks go into the tree by `patch_block`
  alone, from the committed plan; never retype one, and never edit this plan
  with those tools.
- **Raw carriage returns.** `t8-tests` holds seventeen, on seven lines of
  five cases that show a lone one; the committed plan holds them too. Never
  open and save this plan with a tool that changes line ends; copy it with
  `cp` alone.
- **Nothing writes into the repository but** this plan's commit, the blocks
  (each whole by `patch_block`), `redate.sh` (Task 12), the mutants' script
  (each edit restored by `git checkout --`, the tree checked clean before
  and after), and Task 13's fixes.
- **The records' rule** (the spec's §8): every record names `main`'s commits
  only, by 8 characters; pull requests as `<owner>/nova#N`; no `proto/` or
  `split/` branch or commit, no local or scratch path, no person's name or
  email, no model identifier, no CI run of its own pull request; the user's
  words as given, in Thai. Task 12's checks hold it.
- **Push, open the pull request and merge on the user's word only,** each
  asked by itself. After the push, nothing is amended or force-pushed
  without the user's word. The merge is by rebase, pinned to the head, after
  checking that `main` has not moved. Never auto-merge, never a draft (R22).
  Nothing is published, and no tag is made.
- **The main session, not a subagent, does every GitHub action and asks the
  user each question.** A push, fetch or write that a permission or safety
  rule, or the proxy, refuses stops that action: the main session tells the
  user and never works around it. A helper that reads CI's logs is read-only
  and writes nothing to GitHub.
- **This machine is Linux.** macOS and Windows are first seen in this pull
  request's CI (decision 30).

## Conventions

- **Scratch directory:** `$P`, the session's, outside the repository.
  `$P/exec67c0/`, which the functions below call `$X`, is the executor's:
  every script, message, log and temporary file goes there. Two files are
  beside it: the ledger, `$P/ledger-67c0.md`, and the env file,
  `$P/env67c0-exec.sh`. `$P/proto67c0/` (the prototype), `$P/split67c0/` (the
  split), `$P/plan67c0/` (this plan's drafts) and `$P/s65-answers.md` (the
  main session's record of the user's answers) hold the evidence this plan
  cites; nothing here writes into them, but for `assemble.py` (Global
  Constraints) and the main session in its record.
- **The ledger:** each task's figures and times; every ruling made while
  executing, with its cost if wrong; every reading of the disk that stopped
  something; and each of the user's words, as given.
- **The env file,** sourced at the start of every tool call, since each is a
  fresh shell: `source "$P/env67c0-exec.sh"`, with `$P` written out. Task 0
  writes it, by the here-document below at column 0, and then fills in the
  two paths that stand as `@P@` and `@REPO@`:

```sh
cat > "$P/env67c0-exec.sh" <<'NOVA_67C0_EOF'
# Phase 6.7c0 execution shell setup: the plan's Conventions (root, cgroup v1), with PLAN the committed plan.
P='@P@'; X="$P/exec67c0"; export P X; cd '@REPO@' || return 1
CG=/sys/fs/cgroup/pids/nova-limit; mkdir -p "$CG" && echo 600 > "$CG/pids.max" && echo $$ > "$CG/cgroup.procs"
grep -q nova-limit /proc/self/cgroup || { echo "NOT IN nova-limit: stop"; return 1 2>/dev/null || exit 1; }
mkdir -p "$X/logs" "$X/tmp" "$X/home" "$X/index-empty"
export CARGO_INCREMENTAL=0 NO_COLOR=1 RUST_BACKTRACE=0 NOVA_HOME="$X/home" CARGO_NET_OFFLINE=true RUSTUP_AUTO_INSTALL=0
export PYTHONUTF8=1 GIT_PAGER=cat TMPDIR="$X/tmp" NOVA_INDEX="$X/index-empty"
unset NOVA_RUNTIME_LIB NOVA_REQUIRE_NODE NOVA_REQUIRE_CLANG NOVA_CLANG NOVA_EMBED_RUNTIME CARGO_PROFILE_DEV_OPT_LEVEL RUSTFLAGS RUSTDOCFLAGS
unset NOVA_TEST_TLS_ROOTS NOVA_TEST_LOOPBACK_ONLY NOVA_FUZZ NOVA_SELFHOST_FUZZ NOVA_GC_STRESS RUSTUP_TOOLCHAIN
unset CI TF_BUILD INSTA_UPDATE INSTA_FORCE_UPDATE INSTA_FORCE_UPDATE_SNAPSHOTS INSTA_FORCE_PASS INSTA_REQUIRE_FULL_MATCH INSTA_OUTPUT
unset INSTA_WORKSPACE_ROOT INSTA_PENDING_DIR INSTA_GLOB_FAIL_FAST INSTA_GLOB_FILTER INSTA_TEST_RUNNER INSTA_TEST_RUNNER_FALLBACK
unset INSTA_SNAPSHOT_REFERENCES_FILE INSTA_WARNINGS_FILE INSTA_DIFF_TOOL INSTA_CARGO_INSTA INSTA_YAML_BLOCK_STYLE
export PLAN=docs/superpowers/plans/2026-12-25-phase-6-7c0-fixes-before-the-references.md
IPV6=net::tests::an_ipv6_connect_parks_on_its_first_poll_and_then_establishes
HIRD=the_hir_dumps_agree_on_std_the_corpus_and_the_cases
LOCK=b21f30d13219b7313eed2c08d60796d84afaffa8b292b7d70fc5ccc1813043d7

# The disk and the temporary directory.
cleantmp() { [ "${TMPDIR:-}" = "$P/exec67c0/tmp" ] || { echo "cleantmp: TMPDIR is not the executor's: stop"; return 1; }; find "${TMPDIR:?}" -mindepth 1 -maxdepth 1 -exec rm -rf {} +; }
dfchk() { cleantmp || return 1; local l f; l=$(df -m / | tail -1); f=$(echo "$l" | awk '{print $4}'); printf '%s\n%s\n' "$1" "$l" >> "$X/logs/df.log"; echo "$f MiB free: $1"; [ "$f" -ge "${2:-6451}" ] || { echo "dfchk: $f MiB free, under ${2:-6451}: stop"; return 1; }; }

# The plan's blocks and the commits.
block() {
  LC_ALL=C awk -v name="$1" '
    $0 == "<!-- patch " name " -->" { grab = 1; next }
    grab && /^````diff$/ { inside = 1; next }
    inside && /^````$/ { exit }
    inside { print }
  ' "$PLAN" > "$X/$1.patch"
  [ -s "$X/$1.patch" ] || { echo "block: no block $1: stop"; return 1; }
}
patch_block() { block "$1" && git apply --check "$X/$1.patch" && git apply "$X/$1.patch" && git status --short; }
commit() {
  cat > "$X/msg-$1.txt" <<MSG
$2

Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
MSG
  git add -A && git commit -qF "$X/msg-$1.txt" && git show --shortstat --format='%h %s' HEAD && git status --short
}
same() { git diff --stat "$1" HEAD -- . ':(exclude)docs/superpowers'; }

# The build, and the tests. A log is $X/TAG-<part>.txt.
build() {
  dfchk "$1, before the build" || return 1
  { cargo build --locked --workspace && cargo test --locked --workspace --no-run && cargo test --locked --workspace --test selfhost --no-run; } > "$X/$1-build.txt" 2>&1
  local r=$?; grep '^error' "$X/$1-build.txt" | sort | uniq -c; echo "$1 build: exit $r, $(grep -c '^warning' "$X/$1-build.txt") warnings"; dfchk "$1, after the build" && return $r
}
SH() { cargo test --locked --workspace --test selfhost -- "$@"; }
S() { NOVA_REQUIRE_NODE=1 cargo test --locked --workspace --no-fail-fast "$@"; }
part() {
  case $1 in
    1) S --lib --bins; S --doc;;
    2) NOVA_REQUIRE_CLANG=1 S --test run_tests;;
    3) S --test '[!sr]*' --test 's[!e]*' --test 'se[!l]*' --test 'r[!u]*';;
    5) SH --exact "$HIRD"; SH hir --skip "$HIRD";;
    6) SH mir ll_ every_form --skip hir --test-threads=1;;
    7) SH --skip hir --skip mir --skip ll_ --skip every_form;;
  esac
}
side() {
  local t=$1 p; shift; [ $# -le 3 ] || { echo "side: more than three parts: stop"; return 1; }
  for p; do ( mkdir -p "$X/tmp/p$p"; export TMPDIR="$X/tmp/p$p"; time part "$p" ) > "$X/$t-$p.txt" 2>&1 & done; wait
}
tally() { cat "$@" | grep '^test result: .* measured' | awk '{p += $4; f += $6; i += $8; n += 1} END {print p + 0, f + 0, i + 0, n + 0}'; }
judge() {
  local t=$1 want=$2 p got bad f=(); shift 2
  for p; do f+=("$X/$t-$p.txt"); echo "$t part $p: $(tally "$X/$t-$p.txt"), $(grep '^real' "$X/$t-$p.txt" | tr '\t' ' ')"; done
  got=$(tally "${f[@]}"); bad=$(cat "${f[@]}" | grep '^test .* FAILED$' | grep -vF "test $IPV6 ... FAILED" | sort -u)
  [ -z "$bad" ] || echo "$bad"
  if [ "$got" = "$want" ] && [ -z "$bad" ]; then echo "$t: ok, $got"; else echo "$t: FAILED, $got, not $want"; return 1; fi
}
S3() { dfchk "$1, before S3" 9000 && side "$1" 1 2 3 && judge "$1" "$2" 1 2 3; local r=$?; dfchk "$1, after S3" && return $r; }
SH3() { dfchk "$1, before SH3" && side "$1" 5 6 7 && judge "$1" "${2:-73 0 3 4}" 5 6 7; local r=$?; dfchk "$1, after SH3" && return $r; }
pick() {
  local t=$1 want=$2 got; shift 2; dfchk "$t, before pick" || return 1
  NOVA_REQUIRE_CLANG=1 S "$@" > "$X/$t.txt" 2>&1; got=$(tally "$X/$t.txt")
  grep '^test .* FAILED$' "$X/$t.txt" | sort -u | sed 's/^test //; s/ \.\.\. FAILED$//'
  if [ "$got" = "$want" ]; then echo "$t: ok, $got"; else echo "$t: FAILED, $got, not $want"; return 1; fi
}
ntests() {
  local log="$X/$1-ntests.txt" nova="$PWD/target/debug/nova" lib="$PWD/target/debug/libnova_runtime.a" got
  (cd selfhost && NOVA_RUNTIME_LIB="$lib" timeout 280 "$nova" test) > "$log" 2>&1
  got=$(grep '^test result: ' "$log" | tail -n 1 | sed 's/^test result: [A-Za-z]*\. \([0-9]*\) passed; \([0-9]*\) failed;.*/\1 \2/')
  grep '^test .* FAILED$' "$log"
  if [ "$got" = "$2" ]; then echo "$1 ntests: ok, $got"; else echo "$1 ntests: FAILED, $got, not $2"; return 1; fi
}
boot() {
  local log="$X/$1-boot.txt" lib="$PWD/target/release/libnova_runtime.a" bad=0; dfchk "$1, before the bootstrap" || return 1
  { cargo build --locked --release -p nova-runtime &&
    NOVA_RUNTIME_LIB="$lib" NOVA_REQUIRE_CLANG=1 NOVA_CLANG=clang-18 SH --ignored --nocapture --exact the_bootstrap_holds_s1_s2_s3 &&
    NOVA_RUNTIME_LIB="$lib" NOVA_REQUIRE_CLANG=1 NOVA_CLANG=clang-18 SH --ignored --nocapture --exact s1_builds_the_golden_suite n_build_answers_as_s0_does_with_clang
  } > "$log" 2>&1 || bad=1
  grep -o 'bootstrap: .*' "$log"; [ $bad = 0 ] && [ "$(tally "$log")" = "3 0 0 2" ] && echo "$1 boot: ok" || { echo "$1 boot: FAILED"; bad=1; }
  dfchk "$1, after the bootstrap" && return $bad
}
checks() {
  local t=$1 bad=0; : > "$X/$t-checks.txt"; dfchk "$t, before the checks" || return 1
  try() { echo "\$ $*" >> "$X/$t-checks.txt"; if "$@" >> "$X/$t-checks.txt" 2>&1; then echo "ok: $*"; else echo "FAILED: $*"; bad=1; fi; }
  try cargo fmt --all -- --check
  try target/debug/nova fmt --check std examples selfhost
  try cargo clippy --locked --all-targets --all-features -- -D warnings
  try cargo clippy --locked --all-features --test selfhost -- -D warnings
  try env RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps
  try test "$(sha256sum < Cargo.lock)" = "$LOCK  -"
  try test -z "$(find . -name '*.snap.new' -not -path './target/*')"
  dfchk "$t, after the checks" && return $bad
}
NOVA_67C0_EOF
```

  What its functions do. A function that judges, with a WANT or a list, says
  `ok` or `FAILED`, before the last reading of the disk where it takes one,
  and returns 0 or 1 (`checks` says it a line for each of its seven); `build`
  ends with its exit status and its warnings:

  | Function | What it does |
  |---|---|
  | `dfchk LABEL [FLOOR]` | empties the temporary directory, then reads the disk; prints `N MiB free: LABEL` and logs it; under FLOOR (6,451) prints `stop` and returns 1 |
  | `patch_block NAME` | takes the block out of the committed plan, `$X/NAME.patch`, checks it and applies it with plain `git apply`, then prints `git status --short` |
  | `build TAG` | `cargo build --locked --workspace`, then `cargo test --locked --workspace --no-run`, and the same for `selfhost.rs`, which a plain `cargo test` leaves out: the errors, the exit status and the count of warnings |
  | `pick TAG "WANT" ARGS...` | one selection of the suite, `cargo test --locked --workspace --no-fail-fast ARGS`, with Node and clang required; prints the names that failed, then whether the sum is WANT |
  | `ntests TAG "WANT"` | N's own tests by this tree's `nova`; WANT is passed and failed, as in `"125 0"` |
  | `checks TAG` | `cargo fmt`, `nova fmt --check`, CI's two Clippy commands, `cargo doc` with warnings denied, the lock's sha256, and no `.snap.new`: seven lines, each `ok:` |
  | `S3 TAG "WANT"` | the whole suite but `selfhost.rs`, in three parts side by side, after a reading of at least 9,000 MiB |
  | `SH3 TAG` | `selfhost.rs`, in three parts side by side; WANT is `73 0 3 4` unless given |
  | `boot TAG` | the bootstrap, S1 == S2 == S3, and `selfhost.rs`' two other clang tests, on a runtime built just before |
  | `commit TAG "SUBJECT"` | writes the message with the two trailer lines, adds everything, commits, prints the commit's figures and what is left, nothing |
  | `same COMMIT` | what differs between this commit and COMMIT outside `docs/superpowers/`: nothing |

  WANT is always `passed failed ignored lines`, the lines being cargo's
  `test result:` lines. **The one failure `S3` allows is the IPv6 test,**
  `net::tests::an_ipv6_connect_parks_on_its_first_poll_and_then_establishes`:
  this machine has no IPv6. Any other failure is named and is a `FAILED`,
  and so is a sum that is not WANT.
- **The parts.** `S3` runs 1, the units, the binaries' tests and the doc
  tests; 2, `run_tests` with clang, which holds the golden programs under
  `--release`; and 3, every other test binary but `selfhost`. `SH3` runs 5,
  the HIR differential, its longest test first and alone; 6, the MIR and
  `.ll` differentials, one test at a time; and 7, the rest. Together they
  are every test that `S` and `SH` run, each once: nothing is left out
  (decision 14). A part's log is `$X/TAG-N.txt`, and its wall time is in the
  line that `S3` or `SH3` prints for it. The shell may print a line of its own
  for each part that ends, `[1]   Done   ( mkdir ...`: it says nothing. The
  split's times:

  | | 1 | 2 | 3 | 5 | 6 | 7 |
  |---|---|---|---|---|---|---|
  | least | 4m10 | 3m04 | 5m13 | 2m47 | 3m29 | 2m52 |
  | most | 7m03 | 5m12 | 8m29 | 4m40 | 5m35 | 4m50 |

- **Timeouts.** Every tool call sets its own, in milliseconds: 600000 for
  `S3`, `SH3`, `build`, `pick`, `checks`, `boot` and the mutants; 300000 for
  `ntests`; never under 120000. `S3` is a call of its own, and so is `SH3`.
  **A call that passes its time is not killed: it goes on in the background**
  (after 120 s, if it was left at the tool's default; `S3`'s third part has
  taken up to 8m29 of the ten minutes). Start nothing beside it, not a `dfchk`
  either, which would empty its temporary directory: it is waited for, its end
  wakes the session, and its verdict counts as any other. If it must be ended,
  or was, end it as the next but one item says; then, for `S3`, the parts that
  ended stand and the third runs alone, `dfchk "TAG, part 3" 9000 && side TAG
  3 && judge TAG "WANT" 1 2 3`.
- **Nothing in the background, with one exception:** `side`, inside `S3` and
  `SH3`, starts its parts with `&` and waits for all of them before it
  returns. No other command uses `&`, `nohup` or a tool's background mode;
  nothing ever uses `sleep`, and no step starts a server or a browser of its
  own.
- **After a call that was killed,** or a restart of the shell or the
  container: `ps -eo pid=,stat=,args= | grep -v ' Z' | grep -E
  '[m]utants73|[c]argo (test|build|clippy|doc|check)|[b]in/rust(c|doc)|[t]arget/debug/(nova|deps/)|[e]xec67c0/tmp/'`
  lists what the call left running. **What drives them ends first:** the call
  itself, by the tool's own stop, then `mutants73.py`; alive, either goes on
  to its next command. Then those the list names, by their process ids, and
  those alone; the list is read again until it prints nothing. Then `git
  status --short` must show only the task's applied blocks: a mutant's edit is
  restored by `git checkout --` of the files its line in the script names. A
  run that was ended by hand may have been written as if it had finished: its
  line, the last of `$X/mut/results-<tag>.txt`, is taken out, so that it runs
  again. Then `build` again.
- **Logs are read, not streamed:** a function prints its verdict; the log is
  read only where the verdict is `FAILED`, or where an Expected names a line
  of it. Never put backquotes inside a double-quoted `echo`.
- **The blocks.** Each task's changes are in the blocks below, marked `<!--
  patch NAME -->` and fenced with four backquotes: 22 blocks, the split's
  commits. Apply them; never retype them. No block holds a line that begins
  with four backquotes, so the env file's `block` ends each where it should.
  A blank line of a file's context is a line that holds one space, as `git
  diff` writes it. `patch_block` prints nothing but `git status --short`,
  with one exception: for `t8-tests`, `git apply` also names three lines and
  prints `warning: 3 lines add whitespace errors.`, and exits 0, since three
  of its added lines end in the lone carriage return they are there to show.
  A block that does not apply means that the tree is not this plan's: stop,
  and record why.
- **The steps every task from 2 to 11 has,** named by the task with its own
  figures:
  - **The tests:** `patch_block tN-tests`, then `build tN-red`. The tests
    build before their code, in every task.
  - **Their reds:** `pick` and `ntests`. A test that fails must be one the
    Expected names, and for the reason it gives; read each red's first lines
    in the log. A `pick` that runs `the_selfhost_tests_pass` prints N's own
    failing names as well, since that test's message holds N's whole run: the
    figures count it as one, and `ntests` names the same. A test named as
    green before the code is there with its reason (decision 13).
  - **The code:** `patch_block tN-code`, then `build tN`, and the same `pick`
    and `ntests` again, now green.
  - **The close,** four calls, one after another:

    ```sh
    checks tN
    S3 tN "WANT"
    SH3 tN
    commit tN "SUBJECT" && same SPLIT-COMMIT
    ```

    Expected: seven `ok:` lines (the split took 14 to 53 s for them); the
    suite's WANT; `73 0 3 4`; the commit with the figures of the table in the
    header, `git status --short` empty, and nothing from `same`.
  A task makes one commit, after both its blocks: between them the tests are
  red.
- **A difference from an `Expected:`** is fixed in the smallest way and
  recorded in the ledger as a ruling, or, where the fix is not plain, is a
  stop for the main session. A failure of a test outside the task's blocks is
  decision 25's. A time is a record, not a check.
- **The scripts.** Every script, and every message that `commit` does not
  write, is written by a here-document at column 0 into `$P/exec67c0/`: copy
  each block out by script, or run it as it stands; never retype it.
- **The trailers.** Every commit of this plan ends with a blank line and
  these two lines, exactly:

  ```
  Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
  ```

  No model's name or identifier goes into any other line of a commit, a
  file, the pull request, a comment or the ledger.
- **GitHub** (the main session's steps, decision 19). `gh api` REST alone:
  GraphQL is refused, and `gh pr` and `gh issue` with it. `gh api` fills in
  `{owner}` and `{repo}` from `origin`.
  - **Waiting.** For the pull request, `subscribe_pr_activity` once it is
    open: CI's results wake the session; and one scheduled check-in
    (`send_later`) of about 50 minutes beside it, armed anew while the run is
    not `completed`, since a lost or missing event would wake nothing. It is
    deleted at the merge. For `main`'s run after the merge, one scheduled
    check-in (`send_later`) for about the run's time, and another if its
    `status` is not `completed`. Never a foreground wait.
  - **The runs and jobs.** `gh api
    'repos/{owner}/{repo}/actions/workflows/ci.yml/runs?branch=claude/loving-archimedes-frtf5q-67c0&event=pull_request'`
    (for `main`, `branch=main&event=push`) lists CI's runs; the one whose
    `head_sha` is the head's 40 hex digits is the head's, the newest if there
    are more. `actions/runs/<run>/jobs?per_page=100` gives its jobs, each
    with id, name and conclusion; `commits/<sha>/check-runs?per_page=100` the
    head's checks; `actions/runs?head_sha=<sha>` every workflow's runs for
    the head.
  - **The logs.** A read-only helper, given the run's and the jobs' ids,
    fetches each log a check needs (`actions/jobs/<job>/logs`) into
    `$P/exec67c0/ci/<job>.log` and writes `$P/exec67c0/ci-<run>.txt`: each
    job's conclusion; the counts of each Test job's main `cargo test` step,
    and apart those of its advisory `--ignored` step; the Selfhost job's
    counts, times and bootstrap lines; the Playground job's figures; any
    `warning:`, `error:` or `FAILED` line; and what Task 13's Expected names.
    The main session reads that summary, not the logs.
  - **Writes.** `gh api -X POST repos/{owner}/{repo}/pulls` opens the pull
    request; `-X PATCH .../pulls/<n>` re-sends its body; `-X POST
    .../actions/runs/<run>/rerun-failed-jobs` re-runs a job; `-X PUT
    .../pulls/<n>/merge -f merge_method=rebase -f sha=<the head's 40 hex
    digits>` merges. A write the proxy refuses (HTTP 403) is a denial: the
    main session tells the user and does not try another way.

## Review Focus

The places where a doubt is left, the most likely to bite first. The line
numbers are the last commit's (`bf92342f`'s, whose tree it has). The review
is two fresh read-only readers, side by side (decision 17): **R1** reads
items 1 to 5 and the last two, **R2** items 6 to 10 and the last two.

**For R1, the parsers, the lexers and their errors, `main` and names twice:**

1. **One mistake, one error** (amendment, item 7). The parser remembers one
   token at which it has spoken: `told` (`crates/nova-parser/src/grammar.rs:85`,
   `:400`, `:414-420`; `selfhost/src/parser.nova:144`, `:389`, `:397-407`).
   Is it cleared wherever the cursor goes back or a tree is dropped
   (`grammar.rs:1368`, `:1904`; `parse_item.nova:663`,
   `parse_type.nova:191`)? Can it ever hide an error that nothing else says,
   so that a file is refused with no message, or accepted?
2. **`>>`** (`grammar.rs:1866-1892`; `selfhost/src/parse_type.nova:154-178`):
   the count of open lists, `open_args`, set to 0 inside `(...)` and
   `[...]` and put back after (`grammar.rs:1728-1730`,
   `parse_type.nova:48-51`), and `in_cast`, where a `>>` may be a shift. A
   list inside a parameter of a function type inside a list; a cast inside a
   type argument's array length.
3. **The words of an open range** (`grammar.rs:3358-3374`;
   `selfhost/src/parse_pattern.nova:50-55`), and what follows: the lower end
   alone stays the pattern. `for 1..-1 in xs` gives more errors than one, and
   is left so (ADR 0073 §10).
4. **`self` and `pub`** (`grammar.rs:1044-1058`, `:1066-1089`;
   `selfhost/src/parse_item.nova:383`, `:400`). `self` with a type is known by
   its type's span not being its name's: does any other path give a parameter
   a type at another span? An editor goes on to the checker over a file with a
   P0001 (the amendment's item 5): what does it say there twice, or wrongly?
5. **Numbers and carriage returns** (`crates/nova-lexer/src/lib.rs:212-218`,
   `:507-525`, `:943`; `selfhost/src/lexer.nova:406`, `:672`, `:910`, `:964`).
   A number run into a letter that is not ASCII; `1..2` and `1.max(2)`, which
   stay as they are; a carriage return at the end of a file, in a block
   comment, in a doc comment, and in a hole of a string. S0's renderer draws
   a lone one as a space (`crates/nova-diagnostics/src/render.rs:43-52`), and
   no span moves. **Then `main`** (`crates/nova-mir/src/mono.rs:93-105`;
   `selfhost/src/mono.nova:576`; `doc_mains_that_return`,
   `crates/nova-driver/src/lib.rs:1013-1033`, called at `:1621` before the
   renaming at `:993-1008`, whose copy is
   `crates/nova-playground/src/lib.rs:329-344`): a dependency's `main`, a
   constant `main` beside a function's, `nova test` on a file whose `main`
   returns a value. **And names twice** (`crates/nova-typeck/src/check.rs:486`,
   `:513`; `selfhost/src/typeck.nova:638`, `:664`): the names of an
   or-pattern's alternatives, which each hold the same ones.

**For R2, the arithmetic, what never returns, guarded arms, and the
records:**

6. **The rule of `!`** (`crates/nova-typeck/src/infer.rs:200-207`, `:219-226`;
   `selfhost/src/infer.nova:98-109`, `:167`, `:183-192`): `!` binds no
   variable; one that it met and that nothing solved is `!` at the function's
   end. Is `settle_never` called wherever a function's types are read for the
   last time, closures, constants and components with it? Is `part` asked
   wherever an expression's type goes into a larger one? The mutants of the
   prototype hold the places it is; they cannot name one that is missing.
   `settle_never` asks of each unsolved variable against each that `!` met:
   does a long function feel it?
7. **A `match`'s type** (`check.rs:7960-7971`;
   `selfhost/src/typeck_pattern.nova:93-151`): `!` only when every arm
   diverges, and the arms' order says nothing. **A known limit is left**
   (ADR 0073 §9): a call's result that is itself a type parameter with a
   bound falls to `!` beside an arm that diverges, E0013 at the callee's
   declaration. **And a closure that never returns** (`check.rs:3828`,
   `:4587`, `:8896-8914`; `selfhost/src/typeck_body.nova:698-730`): what is
   refused now is what the user was asked about, and no more.
8. **What MIR leaves out** (`crates/nova-mir/src/lower.rs:159`, `:1020-1027`;
   `selfhost/src/lower_call.nova:305`, `:318`, `:518`): the operands are still
   lowered, in order, so that what the first does happens; the callee's
   instance is still asked for (`lower.rs:242`), so that an error in it is
   still given. A unary operator, an index, the value indexed, an array's
   length and a callee that never return still break a native build (ADR 0073
   §10), and are left.
9. **The division** (`lower.rs:1111-1138`, `:1319`;
   `selfhost/src/lower_call.nova:373`, `:495`): both checks come after both
   operands and before the operation, in a compound assignment too; the test
   `(l ^ MIN) | (r ^ -1)` is 0 for `MIN / -1` alone; a literal divisor other
   than 0 needs neither. Each check opens blocks: does an `async fn` still
   carry its values across them and an `.await`? **The emitters**
   (`crates/nova-codegen-llvm/src/lib.rs:720-734`;
   `selfhost/src/emit_ll.nova:639-647`): `srem`'s `select` and the mask of 63.
   **Guarded arms** (`check.rs:8005`; `typeck_pattern.nova:183`): E0020 for a
   type parameter and for a type not yet known.
10. **The records** (Task 12): ADR 0073 against the code and against the
    amendment; the CHANGELOG, which must say for every refusal what to write
    instead; the notes in the older ADRs and in `nova-spec`; the user's words
    byte for byte. The records' scripts hold the citations, the days and the
    quotes; they cannot say whether a sentence is true.

**For both:**

11. **S0 against N.** Every rule stands twice. The differential holds the
    two alike on every case it has, and 21 of the mutants of N alone are held
    by it and by nothing else; what no case shows, only a reader sees. Each
    reader lays S0's change beside N's, for the tasks that are theirs.
12. **What this plan's tests do not hold** (decision 26), and whether
    anything outside `docs/` depends on a program that is refused now.

## Decisions

The user's first (1 to 6), quoted as given. Each is the name of the option
the user chose, which ends "(แนะนำ)", "recommended", but the first words of
4, which the user typed; the text after each quote says what was chosen, as
the spec's §11 and its amendment have it. Then the main session's (7 to 10),
then the plan's (11 to 30); a departure from the spec or from the model plan
(6.7b2's) is marked **(differs)**.

1. **The first brainstorm, 2026-12-24,** which began with "เริ่ม 6.7c (references) ต่อได้เลย"
   ("go on with 6.7c, the references"):
   - **Q1** "แก้ก่อนเขียน reference (แนะนำ)": the release build's division by zero
     and its shifts are mended before the reference is written, in both
     compilers, in a small pull request of its own (Tasks 2 and 3).
   - **Q2** "ให้เป็น error ก่อน 1.0 (แนะนำ)": `main` with a value, a name twice,
     open range patterns and malformed text are errors, each saying the fix
     (Tasks 4, 5 and 6).
   - **Q3** "บันทึกไว้ใน backlog (แนะนำ)": B3, B15 and B19 go to the backlog, and
     the reference states them (Task 12).
   - **Q4** "สอง PR (แนะนำ)": 6.7c and 6.7c2 come after this one. The name
     6.7c0 is the main session's, told to the user that day.
2. **6.7c0's brainstorm, 2026-12-25:**
   - **P1** "panic พร้อมข้อความ (แนะนำ)": a division by zero panics with a message
     on every backend, and `@test(should_panic)` accepts it; `MIN / -1`
     too; `MIN % -1` is 0 (Task 2).
   - **P2** "ปฏิเสธใน 6.7c0 (แนะนำ)": `self` not first, twice, or with a type
     (Task 7).
   - **P3** "ขยาย E0403 (แนะนำ)": the code of a name twice (Task 5).
   - **P4** "ปฏิเสธทั้งหมดนี้ (แนะนำ)": numbers run into words, `1e400`, `pub` where it
     does nothing, `\u{+41}`, a lone carriage return, and `fn f<>()` (Tasks
     6, 7 and 8).
3. **The spec's review, 2026-12-25:** **R11** "ปฏิเสธ (แนะนำ)", on `fn a()` beside
   `fn a(self)` in one `impl` (Task 5); **R9** "ปฏิเสธด้วย (แนะนำ)", on a
   documentation example whose `main` returns a value (Task 4); **R12**
   "ปฏิเสธทุกแบบ (แนะนำ)", on a method's `self` with any type written (Task 7); and
   the spec, "อนุมัติ (แนะนำ)", with R1 to R24, as drafted (`afca12ae`).
4. **During the prototype, 2026-12-26:**
   - "ทำต่อได้เลย ขยาย CHILD_LIMIT เป็น 300 วินาทีได้เลย" ("go on; go ahead and
     extend `CHILD_LIMIT` to 300 seconds") (Task 1).
   - "แก้ต้นเหตุใน 6.7c0 (แนะนำ)" ("mend the cause in 6.7c0"): a value whose
     type was not yet known, taken for one that never comes: the type
     inference mended in both compilers, tested on every backend, in this pull
     request, with one more section in the spec (Task 10). What MIR leaves out
     (Task 9) is not in that option: the review had mended the operation
     before the answer, and the call came with the cause's mend.
5. **From its reviews, 2026-12-28:** "ยอมให้ปฏิเสธ (แนะนำ)" ("let them be
   refused"), on a closure that never returns, used at two types through
   `let mut`, a copy, an array or two arguments (Task 10); "แก้ใน 6.7c0 (แนะนำ)"
   ("mend it in 6.7c0"), on a `match` of guarded arms alone (Task 11).
6. **On its results, 2026-12-29:** "ยอมรับ และบันทึกเหตุผล (แนะนำ)" ("accept it, and
   record the reason"), on the lexer's benchmark, over the spec's stop
   (Task 8's code stays; ADR 0073 has the reason); "ยอมให้ปฏิเสธทั้งสองแบบ (แนะนำ)"
   ("let both kinds be refused"), on the same closure through a tuple, a
   `Some`, a block or an `if`, and on a holder that only `panic(..)` was put
   in, used at two types (Task 10); "PR เดียว แยก commit (แนะนำ)" ("one pull
   request, separate commits"), on the size, 6,949 lines where the spec
   estimated 1,400 to 1,700 (decision 11).
7. **The records' own dates** (the main session, as in 6.7b2): each is the
   placeholder `2026-12-..` in the split, 20 places, which `redate.sh`
   writes as the day of the commit; the 23 places of history stay (decision
   18).
8. **The prototype, accepted** (the main session, 2026-12-29): its figures
   checked against its logs, its reviews' findings closed, one stop reached
   and put to the user (decision 6).
9. **The split, accepted** (the main session, 2026-12-29): 22 commits, the
   last tree the prototype's (decision 12); and the amendment, read in full
   on 2026-12-30.
10. **The slips, owned** (the record), none touching the repository's
    commits:
    - **The spec's draft:** read-only calls with no timeout of their own; a
      probe of `nova test` that hung until its 100 s timeout ended it.
    - **The research:** one `nova parse --dump-tokens` without the env file;
      it read files alone.
    - **The prototype:** one call of `cargo fmt` and `cargo test` with `P`
      unset, so without the env file, run again with it; one denial, of a
      stray `rm -f /dev/null` in a snippet, not worked around; calls that
      passed their time and were moved to the background, two of them for want
      of a timeout; the bootstraps up to 2026-12-28 on a runtime older than
      its sources (that day's again on a runtime built the same day: S1 == S2
      == S3, 128 bytes smaller, the `.ll`'s size the same), and one with a
      relative path, which failed; instruction counts taken three at once; the
      lexer's stop looked into for some minutes before it was reported; 260
      probe binaries of one agent took the disk to 4,578 MiB on 2026-12-28,
      under the floor: another agent stopped at its check, rightly, and the
      main session removed those files; a mutant left in the tree by a pause,
      found and restored by the main session.
    - **The split:** `--workspace` beside `-p`, which ran the whole suite for
      a small selection.
    - **The amendment:** its check ran a second time when the work resumed,
      found three points more, and they were mended after the main session
      had read it: it read the three on 2026-12-31 and found them right.
    - **This plan's draft:** a here-document whose end word its own text
      held, so that the rest of the text ran as shell in the drafts'
      directory; its Git commands failed, there being no repository there.
    - **The fact-checks,** the first: a denial, of a snippet that would have called
      `cleantmp` with false values of `TMPDIR`, not worked around; one
      read-only `git ls-remote`; a file named that is not there; read-only
      calls with no timeout. The second: such calls again, and lines read
      that its brief does not list.

    Hence the rules here: every call sets its timeout; `dfchk` stops a line
    under its floor; `boot` builds the runtime first and names it by its
    full path; `git status --short` is read after every pause.
11. **One task a commit, twelve commits** (decision 6's "PR เดียว แยก commit";
    the amendment's item 16) **(differs from the spec's §7 and R22,** eleven
    with this plan's and the review's): in the header's order, each green by
    itself. A tests block and its code block make one commit, since between
    them the tests are red.
12. **The split** is of the prototype's last tree, not a replay of its
    history: each patch is the difference of two stages, and each stage
    builds. `same` proves each task: after its commit, nothing outside
    `docs/superpowers/` may differ from the split's commit of that task,
    `ea14ad71`, `9c73861d`, `93163c85`, `91f5dd9c`, `7c023147`, `47ce6232`,
    `c6596d1a`, `e07cec34`, `ca5e4ae7`, `eff8797d` and `ed123e6c` for Tasks
    1 to 11, and for Task 12 `624f9812`, but for the 20 dated places
    **(differs from 6.7b2's plan,** whose `diffrule72.py` held a list of
    files at every task: an equal tree says more; the list, `diffrule73.py`,
    is checked on the whole diff from Task 12 on). If the split's commits
    are not in the repository, the figures of the header's table and each
    task's file list stand in for `same`, and the ledger says so.
    - Two things are split across tasks: the test
      `an_argument_that_panics_is_the_programs_panic` (`run_tests.rs`) has the
      forms that Task 9 mends, and two of its twelve, the seventh and the
      eleventh, at Task 10; and `index_complete.rs`' two counts move with
      Tasks 2, 9 and 10.
13. **Test first; each block's reds.** Every tests block builds before its
    code. What a task's Expected names as green before the code is there for
    one of two reasons: it guards what must not change, or another part of
    the compilers already did right what it holds.
    - **Task 1** has no red: it raises a limit in the tests alone.
    - **Task 2:** 17 red and one of N's own, a panic's message missing or
      `MIN % -1` failing under `--release`. Green before: what Cranelift
      gave already, a `Float` division, a hard trap's report.
    - **Task 3:** 4 and one of N's own: the mask missing from the `.ll`, and
      the release build's answers. Green before: Cranelift and WASM, which
      mask already.
    - **Task 4:** 8 and one of N's own: no E0601 for such a `main`.
    - **Task 5:** 8 and three of N's own: no E0403 but for a generic parameter
      declared twice, which had it already. Green before: the programs that
      stay right, and the differential over the new cases, since both
      compilers accepted such a program alike. **One red the spec asks is not
      shown** (§5.1, item 13): the page's new example comes with the page, in
      `t5-code`; the units above show the same fault.
    - **Task 6:** 16 and eight of N's own. Green before: the differential
      over its 30 new cases alone, for the same reason.
    - **Task 7:** 4 and two of N's own. Green before: the parameter named
      `self` outside a method, a guard, and the differential over its eight
      new cases.
    - **Task 8:** 11 and seven of N's own. Green before: the guards of
      numbers that are right and of CRLF, `fuzz` over its new edges, and the
      differential over the 13 new or changed cases.
    - **Task 9:** 9 and none of N's own. Green before: the WASM gate of
      `argument_that_panics`, whose dead text the engine never reads, and the
      MIR differential.
    - **Task 10:** 16 and four of N's own. Green before: nine guards of what
      was right, and the HIR differential, both compilers being wrong alike.
    - **Task 11:** 2 and one of N's own. Green before: a guard, and the HIR
      differential.
    - **Task 12** has none: no code changes.

    In each count, `the_selfhost_tests_pass` is one of the Rust tests: it
    runs N's own.
14. **Speed, with no check dropped** **(differs from 6.7b2's plan,** whose
    `S` ran its three parts one after another, and `SH` whole): `S3` and
    `SH3` start their parts side by side. The split ran every task so, with
    the same counts as the prototype's runs one after another. What makes it
    safe: everything is built before, so no part builds; each part has its
    own `TMPDIR`; three at once, on four CPUs, is the most. The parts of
    `SH3` are cut so that the longest differential runs first and alone in
    its part, and the MIR and `.ll` differentials run one test at a time.
    One task's close took 9 to 15 minutes.
15. **The bootstrap** runs at Task 8, Task 11 and after the review's fixes
    (the amendment's item 16), by `boot`: Task 8 closes the parsers' and
    lexers' changes, Task 11 the last of the code. It runs once more at the
    last commit (Task 13, Step 2), whose log the pull request's body quotes.
    The split's: at Task 8, S1 == S2 == S3, 7,666,192 bytes, N's `.ll`
    13,172,762, in 32 s; at Task 11, 7,670,616 and 13,212,082, in 33 s, the
    prototype's own sizes; the two other clang tests 43 and 44 s.
16. **The mutants,** at the last commit, by `mutants73.py` (Task 13): spec
    §5.3's 28 rows, `spec`, 63 mutants in 132 runs, each run with S0's edit
    alone, with N's alone, or with both, as the amendment's item 14 says.
    They took 3,459 s in the prototype, the longest 66: about nine calls.
    The other 54 are the prototype's own, run on this same tree (its notes
    have them): of all 117 mutants' 259 runs, 255 are caught, and the four
    others are of two mutants, R3 in N and N8r, that change nothing that can
    be seen (ADR 0073 §14) **(differs from the spec's §5.3,** "each in
    both": nine rows, the amendment's item 14). **After a fix of the
    review's, every mutant of a file it touched runs again,** of all 117:
    `--tag fix1 --files PATH...`, and `--tag fix2` after a second pass. The
    script goes on where it stopped, begins no run after 420 s of a call,
    and ends by itself before 600.
17. **The review** (R23): two fresh readers, side by side, read-only, who run
    no cargo and no `nova`; each has the spec with its amendment, this plan,
    ADR 0073 and the diff. **The 6,949 lines are divided by commit,** which
    gives two nearly equal halves:
    - **R1:** Tasks 1 and 4 to 8, 3,626 lines added: both parsers, both
      lexers and their errors, `main`, and names twice; Review Focus 1 to 5.
    - **R2:** Tasks 2, 3 and 9 to 12: 3,373 lines added by Tasks 2, 3 and 9
      to 11, the arithmetic, what never returns and guarded arms; then Task
      12's records, 1,142 lines that the scripts have checked for form;
      Review Focus 6 to 10.

    The two sums are 50 more than 6,949, since a few lines that one task adds
    a later one changes. Each reader reads S0 against N within its own half
    **(differs from the spec's §5.4,** whose halves are the arithmetic, `main`
    and MIR, and the lexer, the parsers and the checkers; the amendment's item
    16; **and from the ruling's outline,** which had R2 read all of the
    checker, and a third reading of S0 against N given to one of the two: with
    names twice and `main` in R1's half the two are even, and a third reading
    by one reader would make one half twice the other). Then one fix pass,
    `6.7c0: the review's fixes`: test first where a test can show the fault,
    in both compilers, with a case; a fix that changes what a record says, or
    moves a line that one cites, mends it in the same commit.
18. **The records' days** (decision 7): `redate.sh`, the split's, byte for
    byte, writes the commit's day in the 20 places at Task 12, each known by
    its words, and leaves the 23 of history. If the day turns before the
    commit is made, Task 12 dates them again, by an amend. After that
    nothing is dated again, neither for the review's fixes nor for a merge
    on a later day: a record keeps the day of the commit that wrote it, as
    6.7b2's do.
19. **GitHub:** the main session alone, by `gh api` REST (Conventions). The
    push and the pull request on the user's word, no draft (R22). The merge on
    the user's word, by rebase, pinned to the head's 40 hex digits, after `git
    fetch origin main` shows `main` at `f42ebda2`; if it moved, stop and ask.
    No auto-merge. **One re-run of a macOS job that got no runner needs no
    word;** any further re-run is asked for **(differs from 6.7b2's plan,**
    where each was).
20. **The pull request:** the title "Phase 6.7c0: fixes before the
    references"; the body Summary, Changes, Testing, Stability and Phase
    Gate Criteria, from the ledger. It names the spec with its amendment's
    day, this plan and ADR 0073; it says first what programs are refused
    now, with what to write instead; it says what this pull request's CI
    shows first (decision 26). No local path, no person (the user is "the
    maintainer"), no model identifier outside its last lines, and no `#![`,
    which the server once rewrote. The server also rewrote the last lines of
    three bodies (#161, #167 and #168): the body is sent once, read back,
    re-sent once if it came back changed, and the user is told what it says.
21. **CI's counts.** This pull request adds 85 tests to the suite and none to
    `selfhost.rs`; none of them has a gate on the system, so all run on the
    three. From `main`'s run on `f42ebda2`:

    | Test job | `main` | here |
    |---|---|---|
    | ubuntu | 3027 passed, 0 failed, 9 ignored | 3112, 0, 9 |
    | macOS | 3024, 0, 9 | 3109, 0, 9 |
    | Windows | 2998, 0, 9 | 3083, 0, 9 |

    121 result lines each, as now. The Selfhost job: 73 passed and 3 ignored
    on ubuntu, 71 and 67 passed on macOS and Windows, as on `main`: its new
    cases are inside its tests; `the_selfhost_tests_pass` runs 156 of N's own
    where it ran 124. The bootstrap there was 7,792,288 bytes and grows a
    little; the playground's module too. `ci.yml` alone runs: no path of
    `release.yml`'s list (`.github/workflows/release.yml:15-27`), no lock and
    no `deny.toml` changes. The advisory `--ignored` step has three known
    failures on macOS. Any other difference goes to the user.
22. **The disk:** the floor is 6,144 MiB; `dfchk` stops below 6,451, and
    below 9,000 before `S3`, whose parts took about 1,900 MiB while they
    ran; the reading at the start is about 10,000. Under 9,000, the main
    session is told before anything is removed.
23. **This plan's commit and its day:** the plan committed is
    `$P/plan67c0/plan-inlined.md`, the draft with its 22 patches in place,
    which `assemble.py --inline` writes, taking each block out again by the
    env file's own `awk` and comparing it with its patch byte for byte. The
    amendment is appended to the spec in the same commit, its heading dated
    with the commit's day. The subject: `Plan Phase 6.7c0: fixes before the
    references, and the spec's dated amendment`.
24. **The toolchains:** the local stable, 1.97.0, for every check, as CI
    writes each command. Rust 1.78's `cargo check --locked --workspace
    --offline` and the playground's build, Clippy and `node` run once, at the
    last commit (Task 13).
25. **A failure outside a task's blocks,** the IPv6 test aside: its part once
    more, alone; then the test alone, five times, each logged. Passing each
    time, it goes in the ledger as a flake, and the task goes on; failing
    again, stop for the main session. No code changes for it.
26. **What no test here holds:** C's `abort` in `nova test`'s fixtures on
    Windows, which may print or show a dialog (spec §9 item 3), and a native
    division on macOS, where the machine code is AArch64's: both are first
    seen in CI, the second by `nova run` and `nova build` alone. **A release
    build's division on macOS or Windows is shown by nothing:** the tests
    that need clang run on ubuntu alone
    (`crates/nova-cli/tests/run_tests.rs:1918`). The 15 rows of spec §5.3
    not run with both compilers' checks removed at once (the amendment's
    item 14). Programs outside this repository that are refused now (spec §9
    item 4). Whether a sentence of the records is true (the review's).
27. **The replay** (as 6.7b2's): before execution, this plan's own text, its
    patches in place, is followed step by step on a local branch from
    `afca12ae`, `replay/6-7c0`, up to the review, the user's question reached
    and not asked. Its figures fill the `REPLAY` places of the text; what it
    finds wrong in the text is mended here and named. It ran on 2026-12-31
    (UTC), from 08:34 to 12:40, on this plan's text of that hour: thirteen
    commits, `69c5e83a` (the plan's) to `7facb855`, each task's tree its split
    commit's outside `docs/superpowers/`, but for Task 12's twenty dated
    lines. Every red, green and count was the one written here. Beside it, in
    a worktree of its own, "Before Task 0" and Task 12 were run across a
    turned day: every line as here. What it found is this plan's text or its
    scripts', none of it the code's, and is mended: (1) the shell's job lines
    (Conventions); (2) `build` did not build `selfhost.rs`, and now does; (3)
    a golden program's own failing test among Task 2's names; (4) a phrase of
    Task 5's red, E0403 being there already for generic parameters; (5) `boot`
    ran the golden suite without `--nocapture`, so that its line was not in
    the log; (6) `nova-playground` is compiled again by every `build`; (7)
    `mutants73.py` counted 12.S and 23.S as bad, and would N4a.S. Its
    departures from the steps: the golden suite once more with `--nocapture`
    (Task 8), `cargo build -v` twice (Task 12), and the mended `mutants73.py`
    read against the finished results (Task 13). The replay ran the text
    before these mendings; the mended `build` and `boot` were then run once on
    `7facb855`: `exit 0, 0 warnings`, `selfhost.rs` among what was built, and
    `boot: ok`, with `s1 golden: 168 passed, 11 excluded` in its log. The
    fact-checks changed two scripts more, `routes73.sh` (the two kept forms,
    the builds' exit statuses) and `mutants73.py` (`--files`), each run once
    after, on the same commit: the seven lines of Task 13, Step 4, `routes:
    ok`, in 9 s; and a stop for a file that is not there.
28. **What this plan leaves out of 6.7b2's, and what it adds** **(differs):**
    no `NV` (every `nova` has a local empty index and a home of its own from
    the env file, as in the split), no network cut (no new test starts
    anything that could reach the network), no site written for the review
    (the pages are Markdown), no file rule at each task (`same`, decision
    12). It adds `S3`, `SH3`, `pick`, `checks`, `ntests`, `boot`, `commit`
    and `same` as functions, so that a task names a check in one line.
29. **The gate** (spec §12, with the amendment's item 19), after `main`'s CI
    and the checks on `main` (Task 14), for the user, item by item, from the
    ledger. The amendment adds one point, that the program that opens "What
    never returns" prints 4 on four routes; and "or the user has accepted it"
    is met by decision 6. Then 6.7c waits for the user's word.
30. **What Windows or macOS finds:** a failure there goes to the user with
    the job's lines. A fix waits for their word and comes in a commit of its
    own after the review's fixes, in both compilers where it is the
    compilers', never as a gate on a test; the records say so if they state
    the figure.

### Before Task 0: the plan's commit and the user's answer (the main session's step)

The main session does this itself, before any task runs.

- [ ] **Step 1: This plan's commit** (decision 23), on
  `claude/loving-archimedes-frtf5q-67c0` at `afca12ae`. The env file comes in
  Task 0, so every tool call of this step starts with `P=<the scratch
  directory>; export P; cd <the repository>`. First, each a command of its
  own:

  ```sh
  git status --short
  git checkout claude/loving-archimedes-frtf5q-67c0
  git rev-parse --short=8 HEAD; git log --oneline -1
  python3 -I "$P/plan67c0/build/assemble.py" --inline
  ```

  Expected: nothing; the checkout; `afca12ae` and `afca12ae docs: the Phase
  6.7c0 spec is approved`; then `parts ...` and `inlined: ok 22 blocks`.
  Another head, or a tree that is not clean: stop. Then the message:

```sh
mkdir -p "$P/exec67c0"
cat > "$P/exec67c0/msg-plan.txt" <<'EOF'
Plan Phase 6.7c0: fixes before the references, and the spec's dated amendment

Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
EOF
```

  Then, each a command of its own. `cp` keeps the plan's bytes, its
  carriage returns among them; the amendment follows the spec's last line
  after a blank one, its heading's day the commit's:

  ```sh
  mkdir -p docs/superpowers/plans; cp "$P/plan67c0/plan-inlined.md" docs/superpowers/plans/2026-12-25-phase-6-7c0-fixes-before-the-references.md
  sed -n '1p' "$P/plan67c0/spec-amendment.md"
  { printf '\n'; sed "1s/^## Amendment ([0-9.-]*)$/## Amendment ($(date -u +%F))/" "$P/plan67c0/spec-amendment.md"; } >> docs/superpowers/specs/2026-12-25-phase-6-7c0-fixes-before-the-references-design.md
  grep -c "^## Amendment ($(date -u +%F))$" docs/superpowers/specs/2026-12-25-phase-6-7c0-fixes-before-the-references-design.md
  git add docs/superpowers; git status --short
  git show :docs/superpowers/plans/2026-12-25-phase-6-7c0-fixes-before-the-references.md | cmp - "$P/plan67c0/plan-inlined.md"; echo "exit $?"
  git commit -F "$P/exec67c0/msg-plan.txt"
  TZ=UTC git log -1 --date=format-local:%Y-%m-%d --format=%ad; sed -n 's/^## Amendment (\([0-9-]*\))$/\1/p' docs/superpowers/specs/2026-12-25-phase-6-7c0-fixes-before-the-references-design.md
  ```

  Expected: `## Amendment (2026-12-..)`; `1`; `A` the plan and `M` the spec,
  alone; `exit 0` (Git changed no line end); the commit, ` 2 files changed,
  17514 insertions(+)`, which are the plan's 17,204
  lines (the draft's 3,880, its placeholder lines replaced by the
  patches' 13,346), 1, and the amendment's 309; then the
  same day twice. The replay printed each line as here, on its text of that
  hour: `69c5e83a`, 2026-12-31 08:34 (UTC), 17,370 lines (17,066, 1 and 303),
  and one day twice. The same step was run apart with the day turned before
  the commit, and turned before the count: the amend mended both.
  **If the day turned between the heading and the commit** (the two days
  differ, or the count was `0`), the heading takes the commit's day, which an
  amend keeps; the append is never run a second time:

  ```sh
  sed -i "s/^## Amendment ([0-9]\{4\}-[0-9][0-9]-[0-9][0-9])$/## Amendment ($(TZ=UTC git log -1 --date=format-local:%Y-%m-%d --format=%ad))/" docs/superpowers/specs/2026-12-25-phase-6-7c0-fixes-before-the-references-design.md
  git add docs/superpowers; git status --short
  git commit --amend -F "$P/exec67c0/msg-plan.txt"
  git status --short; grep -c '^## Amendment (' docs/superpowers/specs/2026-12-25-phase-6-7c0-fixes-before-the-references-design.md
  TZ=UTC git log -1 --date=format-local:%Y-%m-%d --format=%ad; sed -n 's/^## Amendment (\([0-9-]*\))$/\1/p' docs/superpowers/specs/2026-12-25-phase-6-7c0-fixes-before-the-references-design.md
  ```

  Expected: `M` the spec alone; the amended commit; nothing and `1`; the
  commit's day twice.
- [ ] **Step 2: One question.** The main session asks the user how to
  execute this plan: subagent-driven, which its header recommends, or
  inline. Nothing starts until the user has answered. The answer goes in the
  ledger, in their words.

### Task 0: The baseline

**Files:** none in the repository. `$P/env67c0-exec.sh`, `$P/exec67c0/`,
`$P/ledger-67c0.md`.

- [ ] **Step 1: The env file.** In a shell with `P` set, at the repository's
  root, run the Conventions' here-document as it stands; then:

  ```sh
  sed -i "s|@P@|$P|; s|@REPO@|$PWD|" "$P/env67c0-exec.sh"; sed -n 2p "$P/env67c0-exec.sh"; bash -n "$P/env67c0-exec.sh"; echo "exit $?"
  ```

  Expected: the line with the two paths filled in, and `exit 0`. From here on
  every tool call starts with `source "$P/env67c0-exec.sh"`, `$P` written
  out, and sets its own timeout. Then, each a command of its own:

  ```sh
  grep nova-limit /proc/self/cgroup
  (TMPDIR="$X/no-such"; cleantmp; echo "exit $?")
  for n in t{1..11}-tests t{2..11}-code t12-records; do block "$n" && cmp "$X/$n.patch" "$P/split67c0/patches/$n.patch" && echo "ok $n"; done | grep -c '^ok'
  ```

  Expected: `N:pids:/nova-limit`; `cleantmp: TMPDIR is not the executor's:
  stop` and `exit 1`; `22`: every block of the committed plan is its patch,
  byte for byte, `t8-tests`' carriage returns with it.
- [ ] **Step 2: The branch, the tools and the disk.** Each a command of its
  own: `git log --oneline -2` shows this plan's commit on `afca12ae`; `git
  status --short` prints nothing; `git rev-parse --short=8
  '624f9812^{tree}'` prints `184c5e9f` (the split's last tree; decision 12);
  `rustup toolchain list` lists `stable-x86_64-unknown-linux-gnu` and
  `1.78-x86_64-unknown-linux-gnu`, and no `1.78.0-...`; `rustup target list
  --installed` lists `wasm32-unknown-unknown` and
  `x86_64-unknown-linux-gnu`; `rustc -V`, `node -v` and `clang-18 --version`
  print 1.97.0, v22 and 18.1.3; `sha256sum Cargo.lock` the lock's; `nproc`
  4; `dfchk "Task 0, the start"` about 10,000 MiB and no `stop`. Another
  version, or fewer CPUs: record it; the times then differ, the counts not.
- [ ] **Step 3: The baseline.** Four calls, one after another:

  ```sh
  build t0
  ntests t0 "124 0"
  S3 t0 "3026 1 9 121"
  SH3 t0
  ```

  Expected: `t0 build: exit 0, 0 warnings`; `t0 ntests: ok, 124 0`; `t0: ok,
  3026 1 9 121`; and `t0: ok, 73 0 3 4`, **or** a `FAILED` of one test alone,
  `the_hir_dumps_agree_on_std_the_corpus_and_the_cases`, whose log says that
  a child `did not finish within 120s: killed`. That test needs about two
  minutes here and its limit is 120 s: on a slow day it passed one run in
  four. Task 1 raises the limit; the timeout is not a stop, and is not run
  again here. Anything else that fails is decision 25's. The replay printed
  each line as here, without that exception: the build 52 s (`target/` held
  part of it), `ntests` 7 s, `S3` 5m15, `SH3` 3m34.
- [ ] **Step 4: The ledger.** Start `$P/ledger-67c0.md` with the date, the
  branch's head, the versions, the lock's sha256, the CPUs, the disk, Step
  3's figures and times, and the execution style the user chose.

### Task 1: the differential's children may run for 300 seconds

**Files:** `t1-tests`: `crates/nova-cli/tests/selfhost.rs` (+9 -7:
`CHILD_LIMIT` 300 s where it was 120, and two comments that name it). The
user's word of 2026-12-26 (decision 4). There is no code block and no red:
the test it cures passes on a fast day.

- [ ] **Step 1: The limit.** `patch_block t1-tests`, then `build t1`.
  Expected: ` M crates/nova-cli/tests/selfhost.rs`; `t1 build: exit 0, 0
  warnings`.

<!-- patch t1-tests -->
````diff
diff --git a/crates/nova-cli/tests/selfhost.rs b/crates/nova-cli/tests/selfhost.rs
index a7811c92..3ff1726e 100644
--- a/crates/nova-cli/tests/selfhost.rs
+++ b/crates/nova-cli/tests/selfhost.rs
@@ -208,10 +208,12 @@ fn root() -> PathBuf {
 }
 
 /// How long one process a test starts may run: `nova test`, `nova build`,
-/// or one side on one batch. Each takes a second or two here, and CI's
-/// Windows runners are several times slower; a lexer that loops forever
-/// fails its test at this limit rather than holding CI for hours.
-const CHILD_LIMIT: Duration = Duration::from_secs(120);
+/// or one side on one batch. Most take a second or two here; the HIR
+/// dumps' children start together, and on a loaded machine with four CPUs
+/// take about two minutes, and CI's Windows runners are slower still. A
+/// lexer that loops forever fails its test at this limit rather than
+/// holding CI for hours.
+const CHILD_LIMIT: Duration = Duration::from_secs(300);
 
 /// `cmd`'s output, as `Command::output` gives it, if it exits and its
 /// stdout and stderr close within `limit`; otherwise an error that names it
@@ -4662,9 +4664,9 @@ fn loose_hir() -> &'static String {
 /// on a thread of its own ([`agree_in_parts`]): N's own 44 package roots,
 /// each a dump of all of N, are most of the corpus's dump. Six since 5.4,
 /// where three gave a process about 40 s alone on N's debug runtime and
-/// 103 to 111 s in a full local run, near [`CHILD_LIMIT`], before the MIR
-/// dump's N side ran beside it; eight once N's MIR dump compared both
-/// forms, when six gave 103 to 105 s.
+/// 103 to 111 s in a full local run, near [`CHILD_LIMIT`], 120 s then,
+/// before the MIR dump's N side ran beside it; eight once N's MIR dump
+/// compared both forms, when six gave 103 to 105 s.
 const HIR_PACKAGE_PARTS: usize = 8;
 
 /// How many parts the files with tests are dealt into under test mode, as
````

- [ ] **Step 2: The close** (Conventions): `checks t1`; `ntests t1 "124 0"`;
  `S3 t1 "3026 1 9 121"`; `SH3 t1`; then

  ```sh
  commit t1 "test: the differential's children may run for 300 seconds" && same ea14ad71
  ```

  Expected: each `ok`, `SH3` now without the exception of Task 0; the
  commit, ` 1 file changed, 9 insertions(+), 7 deletions(-)`; nothing more.
  The replay printed each line as here, `43fc9de2`: `checks` 37 s, `S3` 5m35,
  `SH3` 4m17; the HIR differential took 156 s, past the old limit.

### Task 2: integer division by zero panics on every backend

**Files:** `t2-tests` (18 files, +636 -68):
- the golden programs `tests/runtime/divide_by_zero.nova`,
  `remainder_by_zero.nova`, `divide_overflow.nova` and
  `int_arithmetic_edges.nova` with its `.stdout`; `nova_test.nova` and its
  `.stdout`, whose hard trap is now C's `abort`;
- `crates/nova-cli/tests/run_tests.rs`, `wasm_tests.rs` and `selfhost.rs`
  (the `.ll` forms gain the remainder's `select`), the new case
  `cases/mir/mir_divisions_and_remainders.nova`, and two `resolve-test`
  cases that follow `run_tests.rs`;
- `crates/nova-codegen-llvm/tests/ir_tests.rs`,
  `crates/nova-codegen-wasm/src/shim.rs` (the shim's trap path, tested by
  itself), `crates/nova-driver/tests/index_complete.rs` (its two counts),
  `crates/nova-mir/tests/lower_tests.rs`, `selfhost/src/emit_ll_tests.nova`.

`t2-code` (5 files, +111 -18): `crates/nova-mir/src/lower.rs` and
`selfhost/src/lower_call.nova` (`check_division`, by the `panic_if` that an
array's length has already), `crates/nova-codegen-llvm/src/lib.rs` and
`selfhost/src/emit_ll.nova` (`srem`'s divisor), and
`crates/nova-cli/src/cmd/test.rs` (comments on what a trap is).

- [ ] **Step 1: The tests.** `patch_block t2-tests`, then `build t2-red`.
  Expected: 18 files, twelve ` M` and six `??`; `exit 0, 0 warnings`.

<!-- patch t2-tests -->
````diff
diff --git a/crates/nova-cli/tests/run_tests.rs b/crates/nova-cli/tests/run_tests.rs
index cc4741dc..8354c2e8 100644
--- a/crates/nova-cli/tests/run_tests.rs
+++ b/crates/nova-cli/tests/run_tests.rs
@@ -5261,7 +5261,7 @@ fn nova_test_reports_a_pass_and_a_failure_distinctly() {
 /// compiled test binary. Shared by
 /// `a_hard_trap_is_reported_as_a_trap_and_does_not_satisfy_should_panic` and
 /// `a_trapping_tests_captured_output_is_shown_not_discarded` — both trap the
-/// process the same way (a division by zero) and both need this pair to
+/// process the same way (C's `abort`) and both need this pair to
 /// build their expected string, so a divergence between them would only
 /// mean one had bit-rotted.
 ///
@@ -5271,9 +5271,9 @@ fn nova_test_reports_a_pass_and_a_failure_distinctly() {
 /// not portable, so measured rather than hard-coded).
 ///
 /// On Unix, POSIX makes "exited normally" and "killed by a signal" mutually
-/// exclusive, and a hard trap (a CPU-raised fault — SIGFPE, SIGILL, ...) is
-/// the latter, so `.code()` is unconditionally `None` here: there is no code
-/// to measure. `classify` (`crates/nova-cli/src/cmd/test.rs:112`) already
+/// exclusive, and a hard trap (`abort`'s SIGABRT here, or a CPU-raised fault —
+/// SIGFPE, SIGILL, ...) is the latter, so `.code()` is unconditionally `None`
+/// here: there is no code to measure. `classify` (`crates/nova-cli/src/cmd/test.rs:112`) already
 /// handles exactly this via `output.status.code().unwrap_or(-1)`, so `-1`
 /// (`0xFFFFFFFF`) asserted below deliberately duplicates that production
 /// constant rather than measuring anything — asserted because that is
@@ -5313,9 +5313,11 @@ fn expect_trap_exit_code(status: &std::process::ExitStatus) -> (i32, u32) {
 }
 
 /// The load-bearing test on this branch (design doc §5, §9 risk 4; brief
-/// step 3). A division by zero exits nonzero with **no** `nova: panic:` line
-/// on stderr — a hard trap, not a checked panic — measured directly below
-/// rather than assumed. `@test(should_panic)` must NOT be satisfied by it:
+/// step 3). C's `abort` ends the process with **no** `nova: panic:` line on
+/// stderr — a hard trap, not a checked panic — measured directly below
+/// rather than assumed. (A division by zero was the trap here until 6.7c0
+/// made it a checked panic, ADR 0073: `should_panic_passes_on_a_division_by_
+/// zero`.) `@test(should_panic)` must NOT be satisfied by it:
 /// the report must call it "TRAPPED", never "ok" or plain "FAILED", and the
 /// summary must count it under `trapped`, not `passed` or `failed`.
 ///
@@ -5332,17 +5334,11 @@ fn expect_trap_exit_code(status: &std::process::ExitStatus) -> (i32, u32) {
 /// different aborts through Git Bash on this same project), so pinning a
 /// literal number here would test one shell's translation of the exit code
 /// rather than what `nova test` itself observed through Rust's own process
-/// API. Measured once, independently, while building this test: the raw
-/// code Windows reports for this exact program is `-1073741795`
-/// (`0xC000001D`, `STATUS_ILLEGAL_INSTRUCTION` — Cranelift lowers a checked
-/// `sdiv` with a `ud2`-style trap rather than letting the hardware `#DE`
-/// fault propagate, which is also consistent with Git Bash's "Illegal
-/// instruction" wording for the same program) — a different value from both
-/// this project's own 127/132 Git Bash figures and this task's 0xC0000409 /
-/// 0xC0000005 figures, because none of the three measured the same thing:
-/// different program, different platform-vs-shell layer. That mismatch is
-/// why Windows measures its own expectation rather than hard-coding one of
-/// those unrelated figures.
+/// API. While the trap was `1 / 0`, the raw code Windows reported was
+/// `-1073741795` (`0xC000001D`, `STATUS_ILLEGAL_INSTRUCTION`), a different
+/// value from every other figure measured on this project, each for another
+/// program or through another layer. That is why Windows measures its own
+/// expectation rather than hard-coding one of them.
 ///
 /// Unix has no figure to measure in the first place: a signal-terminated
 /// process reports no exit code at all. Below asserts a fatal signal was
@@ -5360,7 +5356,7 @@ fn expect_trap_exit_code(status: &std::process::ExitStatus) -> (i32, u32) {
 fn a_hard_trap_is_reported_as_a_trap_and_does_not_satisfy_should_panic() {
     let dir = write_test_project(
         "nova-test-cli-hard-trap",
-        "@test(should_panic)\nfn divides_by_zero() { let _ = 1 / 0 }\n",
+        "extern \"C\" { fn abort() }\n\n@test(should_panic)\nfn aborts() { abort() }\n",
     );
 
     // On Windows, measure the real exit code directly, the same way `nova
@@ -5373,16 +5369,13 @@ fn a_hard_trap_is_reported_as_a_trap_and_does_not_satisfy_should_panic() {
         .expect("test binary compiles and links");
     assert_eq!(
         tests.iter().map(|t| t.name.as_str()).collect::<Vec<_>>(),
-        vec!["divides_by_zero"]
+        vec!["aborts"]
     );
     let direct = Command::new(&exe)
         .env("NOVA_TEST_INDEX", "0")
         .output()
         .expect("run the trap directly");
-    assert!(
-        !direct.status.success(),
-        "a division by zero must exit nonzero"
-    );
+    assert!(!direct.status.success(), "C's `abort` must exit nonzero");
     let direct_stderr = String::from_utf8_lossy(&direct.stderr);
     assert!(
         !direct_stderr.contains("nova: panic:"),
@@ -5397,7 +5390,7 @@ fn a_hard_trap_is_reported_as_a_trap_and_does_not_satisfy_should_panic() {
         stdout,
         format!(
             "running 1 test\n\
-             test divides_by_zero ... TRAPPED (exit code {code} (0x{hex:08X}))\n\
+             test aborts ... TRAPPED (exit code {code} (0x{hex:08X}))\n\
              \n\
              test result: FAILED. 0 passed; 0 failed; 1 trapped; 1 total\n"
         )
@@ -5428,6 +5421,34 @@ fn should_panic_passes_on_a_checked_panic() {
     );
 }
 
+/// An `Int` division by zero, a remainder by zero and `MIN / -1` are checked
+/// panics (6.7c0, ADR 0073), so each satisfies `should_panic`; without it,
+/// one is reported as FAILED with its message, not as a trap.
+#[test]
+fn should_panic_passes_on_a_division_by_zero() {
+    let dir = write_test_project(
+        "nova-test-cli-should-panic-division",
+        "@test(should_panic)\nfn divides() { let _ = 1 / 0 }\n\
+         @test(should_panic)\nfn takes_the_remainder() { let _ = 1 % 0 }\n\
+         @test(should_panic)\nfn overflows() { let _ = (-9223372036854775807 - 1) / -1 }\n\
+         @test\nfn is_not_expected_to() { let _ = 1 / 0 }\n",
+    );
+
+    let assert = nova().current_dir(&dir).arg("test").assert().failure();
+    let stdout = String::from_utf8_lossy(&assert.get_output().stdout).replace("\r\n", "\n");
+    assert_eq!(
+        stdout,
+        "running 4 tests\n\
+         test divides ... ok\n\
+         test takes_the_remainder ... ok\n\
+         test overflows ... ok\n\
+         test is_not_expected_to ... FAILED\n\
+         \x20\x20\x20\x20nova: panic: divide by zero\n\
+         \n\
+         test result: FAILED. 3 passed; 1 failed; 0 trapped; 4 total\n"
+    );
+}
+
 /// Not one of the four required tests, but the same "should_panic passes on
 /// the middle row only" rule (design doc §5) has a second edge this project's
 /// own gate list never separately exercises: a `should_panic` test that
@@ -5748,7 +5769,7 @@ fn a_filter_matches_a_substring_anywhere_not_only_as_a_prefix() {
 // `nova_test_build_standalone` therefore tests the compiled binary directly —
 // bypassing the `nova` CLI subprocess for the compile-and-orchestrate step,
 // the same way `a_hard_trap_is_reported_as_a_trap_and_does_not_satisfy_
-// should_panic` above does for a single test, generalized here to all four.
+// should_panic` above does for a single test, generalized here to all five.
 //
 // Two of the task brief's seven gate items are deliberately NOT inside
 // `nova_test.nova` itself:
@@ -5760,8 +5781,8 @@ fn a_filter_matches_a_substring_anywhere_not_only_as_a_prefix() {
 //   - An unknown attribute rejected as `E0082` is
 //     `nova_test_reports_e0082_for_an_unknown_attribute` below, against its
 //     own single-line fixture. It cannot live in `nova_test.nova`: `E0082` is
-//     a compile error, and that file must compile cleanly for its other four
-//     tests to run at all.
+//     a compile error, and that file must compile cleanly for its five tests
+//     to run at all.
 
 /// Copies the checked-in gate fixture's source into a temp project's
 /// `src/main.nova`, since `nova test`'s only positional argument is a filter
@@ -5792,8 +5813,9 @@ fn read_gate_expected() -> String {
 /// full literal stdout, which is what makes it able to catch a collapsed
 /// panicked/trapped distinction. But one token in it cannot be portable:
 /// Windows translates a hardware fault into an NTSTATUS exit code
-/// (`0xC000001D`, `STATUS_ILLEGAL_INSTRUCTION`), while on Linux and macOS the
-/// same program dies from `SIGFPE` with no exit code at all, which
+/// (`0xC000001D`, `STATUS_ILLEGAL_INSTRUCTION`), and C's `abort`, the trap
+/// the fixture makes, into a code of its own, while on Linux and macOS the
+/// same program dies from a signal with no exit code at all, which
 /// `classify` (`cmd/test.rs:112`'s `unwrap_or(-1)`) renders as `-1`. CI's
 /// matrix (`.github/workflows/ci.yml`) runs ubuntu, windows and macos, so a
 /// fixture pinning either raw value cannot hold on the other two platforms.
@@ -5910,7 +5932,7 @@ fn normalize_trap_codes_elides_only_the_platform_specific_numbers() {
 /// Through the full `nova` CLI, exactly as a user would invoke it.
 /// `.failure()` is correct, not a mistake: the fixture deliberately contains
 /// a failing assertion and a hard trap (see its own header comment), so
-/// `nova test` itself must exit nonzero even though two of its four tests
+/// `nova test` itself must exit nonzero even though three of its five tests
 /// pass. The full stdout is asserted — not a pass/fail count and not a
 /// substring — because a runner that collapsed the panicked/trapped
 /// distinction would still exit nonzero here (the unrelated failing
@@ -6087,7 +6109,7 @@ fn nova_test_under_gc_stress() {
 /// the filter *mechanism* (substring match, anywhere in the name, proven not
 /// to be merely a prefix check); this test's job is narrower — confirm
 /// filtering still composes correctly against this specific fixture.
-/// `"is_correct"` is a substring of exactly one of the four names, so a
+/// `"is_correct"` is a substring of exactly one of the five names, so a
 /// selected count other than 1 is immediately visible.
 #[test]
 fn nova_test_filter_run() {
@@ -6112,8 +6134,8 @@ fn nova_test_filter_run() {
 /// through `nova test` specifically rather than only `nova check` / the
 /// resolver's own unit tests (which already cover `E0082` exhaustively —
 /// Task 2). It cannot live inside `nova_test.nova`: `E0082` is a compile
-/// error, and that file must compile cleanly for its other four tests to run
-/// at all. Asserts the diagnostic's actual text, not only its code, matching
+/// error, and that file must compile cleanly for its five tests to run at
+/// all. Asserts the diagnostic's actual text, not only its code, matching
 /// this branch's standing rule that a bare code check would still pass if
 /// the message body were replaced with something unrelated.
 #[test]
@@ -6391,9 +6413,10 @@ fn a_failing_tests_own_stdout_is_no_longer_discarded() {
 fn a_trapping_tests_captured_output_is_shown_not_discarded() {
     let dir = write_test_project(
         "nova-test-cli-captured-output-on-trap",
-        "@test(should_panic)\nfn prints_then_traps() {\n\
+        "extern \"C\" { fn abort() }\n\n\
+         @test(should_panic)\nfn prints_then_traps() {\n\
          \x20\x20\x20\x20println(\"about to trap\")\n\
-         \x20\x20\x20\x20let _ = 1 / 0\n\
+         \x20\x20\x20\x20abort()\n\
          }\n",
     );
 
@@ -14123,6 +14146,114 @@ fn float_remainder_runs() {
     golden_three_ways("float_remainder", false);
 }
 
+/// `Int`'s `/` and `%` at their edges (6.7c0, ADR 0073), `MIN % -1` among
+/// them, on constants, on values and after an `.await`, under `nova run`,
+/// `nova build` and GC stress; `release_golden_suite` builds it with
+/// `--release`, where `MIN % -1` was undefined.
+#[test]
+fn int_arithmetic_edges_runs() {
+    golden_three_ways("int_arithmetic_edges", true);
+}
+
+/// `tests/runtime/<name>.nova`, then `main`s that divide as `forms` say,
+/// each printing `before` first, under `nova run`, `nova build` and, with
+/// `NOVA_REQUIRE_CLANG=1`, `nova build --release`: each keeps what it
+/// printed, writes `message` alone on standard error, and fails. How it
+/// fails is the platform's (ADR 0008 §2).
+fn a_division_panics(name: &str, forms: &[&str], message: &str) {
+    let dir = std::env::temp_dir().join(format!("nova-division-{name}"));
+    let _ = std::fs::remove_dir_all(&dir);
+    std::fs::create_dir_all(&dir).expect("temp dir");
+    let mut programs = vec![repo_root().join(format!("tests/runtime/{name}.nova"))];
+    for (i, form) in forms.iter().enumerate() {
+        let file = dir.join(format!("form{i}.nova"));
+        let text = format!(
+            "const MIN: Int = -9223372036854775807 - 1\nconst ZERO: Int = 0\n\
+             const NEVER: Int = 1 / 0\n\n\
+             fn main() {{\n    println(\"before\")\n    {form}\n    println(\"after\")\n}}\n"
+        );
+        std::fs::write(&file, text).expect("write a form");
+        programs.push(file);
+    }
+    let panics = |mut cmd: Command, what: &str| {
+        let a = cmd.assert().failure();
+        let text = |b: &[u8]| String::from_utf8_lossy(b).replace("\r\n", "\n");
+        let out = a.get_output();
+        assert_eq!(text(&out.stderr), format!("{message}\n"), "{what}");
+        assert_eq!(text(&out.stdout), "before\n", "{what}");
+    };
+    let release = std::env::var("NOVA_REQUIRE_CLANG").as_deref() == Ok("1");
+    if !release {
+        eprintln!("{name} --release: not run (set NOVA_REQUIRE_CLANG=1 to run it)");
+    }
+    for (i, program) in programs.iter().enumerate() {
+        let form = i.checked_sub(1).map_or("the file", |k| forms[k]);
+        let mut run = nova();
+        run.arg("run").arg(program);
+        panics(run, &format!("nova run, {form}"));
+        for flags in [&[][..], &["--release"]] {
+            if !flags.is_empty() && !release {
+                continue;
+            }
+            let exe = dir.join(format!("main{}", std::env::consts::EXE_SUFFIX));
+            nova()
+                .arg("build")
+                .args(flags)
+                .arg(program)
+                .arg("-o")
+                .arg(&exe)
+                .assert()
+                .success();
+            panics(Command::new(&exe), &format!("nova build {flags:?}, {form}"));
+        }
+    }
+    let _ = std::fs::remove_dir_all(&dir);
+}
+
+/// An `Int` division by zero is a panic with a message on every native
+/// backend (6.7c0, ADR 0073), a constant's included, which nothing folds.
+#[test]
+fn a_division_by_zero_panics_with_its_message() {
+    a_division_panics(
+        "divide_by_zero",
+        &[
+            "println(\"${1 / 0}\")",
+            "println(\"${1 / ZERO}\")",
+            "println(\"${NEVER}\")",
+            "let _x = 1 / ZERO",
+            "let mut xs = [6, 7]\n    xs[1] /= ZERO\n    println(\"${xs[1]}\")",
+        ],
+        "nova: panic: divide by zero",
+    );
+}
+
+/// A remainder by zero, the same.
+#[test]
+fn a_remainder_by_zero_panics_with_its_message() {
+    a_division_panics(
+        "remainder_by_zero",
+        &[
+            "println(\"${1 % 0}\")",
+            "println(\"${MIN % ZERO}\")",
+            "let mut n = 7\n    n %= ZERO\n    println(\"${n}\")",
+        ],
+        "nova: panic: remainder by zero",
+    );
+}
+
+/// `MIN / -1`, the one quotient that does not fit, the same.
+#[test]
+fn a_division_that_overflows_panics_with_its_message() {
+    a_division_panics(
+        "divide_overflow",
+        &[
+            "println(\"${MIN / -1}\")",
+            "let mut n = MIN\n    n /= -1\n    println(\"${n}\")",
+        ],
+        "nova: panic: divide overflow",
+    );
+}
+
 /// std's bodies see std's impls alone (6.3): a trait of the program's own
 /// on `Stdout` with a `flush`, as `Write`'s, which `ui::ssr`'s body calls
 /// on `stdout()`, no longer E0015 inside std, the program's `flush` its own,
diff --git a/crates/nova-cli/tests/selfhost.rs b/crates/nova-cli/tests/selfhost.rs
index 3ff1726e..dde13e82 100644
--- a/crates/nova-cli/tests/selfhost.rs
+++ b/crates/nova-cli/tests/selfhost.rs
@@ -6239,7 +6239,9 @@ const LL_UNREACHABLE: [(&str, &str); 7] = [
 /// a value)` and `(Return _)`, `(Temp Unit)`, `(Function takes_env=true)`
 /// and `(Call an extern)`; in the `.ll`, `call @SYMBOL` of each of
 /// `runtime`, a string global with each escape (`\22`, `\5C`, `a control
-/// byte`, `a byte past ASCII`), `c"\00"` and `declare an extern`; and each
+/// byte`, `a byte past ASCII`), `c"\00"`, `declare an extern` and `a
+/// remainder's select`, by which an `Int` `%` divides by 1 where its divisor
+/// is -1 (6.7c0, ADR 0073); and each
 /// of [`LL_ERRORS`].
 fn ll_forms(runtime: &[String]) -> Vec<String> {
     let mut forms: Vec<String> = LL_STATEMENTS
@@ -6268,6 +6270,7 @@ fn ll_forms(runtime: &[String]) -> Vec<String> {
             "a byte past ASCII",
             "c\"\\00\"",
             "declare an extern",
+            "a remainder's select",
         ]
         .map(String::from),
     );
@@ -6381,6 +6384,8 @@ fn ll_forms_of(mir: &str, ll: &str, found: &mut std::collections::BTreeMap<Strin
             }
         } else if line.starts_with("declare ") && line.contains(" @\"") {
             add("declare an extern".to_string());
+        } else if line.contains(" = select i1 ") && line.contains(", i64 1, i64 ") {
+            add("a remainder's select".to_string());
         }
     }
 }
diff --git a/crates/nova-cli/tests/selfhost/cases/mir/mir_divisions_and_remainders.nova b/crates/nova-cli/tests/selfhost/cases/mir/mir_divisions_and_remainders.nova
new file mode 100644
index 00000000..6357aa6e
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/mir/mir_divisions_and_remainders.nova
@@ -0,0 +1,51 @@
+// `Int`'s `/` and `%` in every form that MIR checks or leaves alone
+// (6.7c0, ADR 0073): by a name, by a literal, by a literal 0, by a
+// negated literal, by a constant and by a call; compound, on a name, a
+// field and an element; with an operand that never returns; and in an
+// `async fn`, on both sides of an `.await`. `Float`'s are never checked.
+
+const BY: Int = 7
+
+record R { v: Int }
+
+fn by_names(a: Int, b: Int) -> Int { a / b + a % b }
+
+fn by_literals(a: Int) -> Int { a / 10 + a % 10 + a / 0 + a % 0 + a / -1 + a % -1 }
+
+fn by_a_constant(a: Int) -> Int { a / BY + a % BY + a / by_names(a, 1) }
+
+fn compound(a: Int, b: Int) -> Int {
+    let mut n = a
+    n /= b
+    n %= 3
+    let mut r = R { v: a }
+    r.v /= b
+    r.v %= b
+    let mut xs = [a, b]
+    xs[0] /= 2
+    xs[1] %= b
+    n + r.v + xs[0] + xs[1]
+}
+
+fn never(a: Int) -> Int {
+    if a > 0 { return a / panic("no divisor") }
+    a % { return 1 }
+}
+
+fn floats(a: Float, b: Float) -> Float { a / b + a % b }
+
+async fn give(n: Int) -> Int { n }
+
+async fn awaited(a: Int, b: Int) -> Int {
+    let before = a / b
+    let between = give(before).await % give(b).await
+    let mut n = between
+    while n > 0 { n /= give(b).await }
+    n + before % b
+}
+
+async fn main() {
+    println("${by_names(7, 2)} ${by_literals(7)} ${by_a_constant(7)}")
+    println("${compound(7, 2)} ${never(0)} ${floats(7.0, 2.0)}")
+    println("${awaited(7, 2).await}")
+}
diff --git a/crates/nova-cli/tests/selfhost/cases/resolve-test/run_tests__a_hard_trap_is_reported_as_a_trap_and_does_not_satisfy_should_panic.nova b/crates/nova-cli/tests/selfhost/cases/resolve-test/run_tests__a_hard_trap_is_reported_as_a_trap_and_does_not_satisfy_should_panic.nova
index 4ad3ed4b..c75bcdac 100644
--- a/crates/nova-cli/tests/selfhost/cases/resolve-test/run_tests__a_hard_trap_is_reported_as_a_trap_and_does_not_satisfy_should_panic.nova
+++ b/crates/nova-cli/tests/selfhost/cases/resolve-test/run_tests__a_hard_trap_is_reported_as_a_trap_and_does_not_satisfy_should_panic.nova
@@ -1,2 +1,4 @@
+extern "C" { fn abort() }
+
 @test(should_panic)
-fn divides_by_zero() { let _ = 1 / 0 }
+fn aborts() { abort() }
diff --git a/crates/nova-cli/tests/selfhost/cases/resolve-test/run_tests__a_trapping_tests_captured_output_is_shown_not_discarded.nova b/crates/nova-cli/tests/selfhost/cases/resolve-test/run_tests__a_trapping_tests_captured_output_is_shown_not_discarded.nova
index 2fbb92c0..429c559c 100644
--- a/crates/nova-cli/tests/selfhost/cases/resolve-test/run_tests__a_trapping_tests_captured_output_is_shown_not_discarded.nova
+++ b/crates/nova-cli/tests/selfhost/cases/resolve-test/run_tests__a_trapping_tests_captured_output_is_shown_not_discarded.nova
@@ -1,5 +1,7 @@
+extern "C" { fn abort() }
+
 @test(should_panic)
 fn prints_then_traps() {
     println("about to trap")
-    let _ = 1 / 0
+    abort()
 }
diff --git a/crates/nova-cli/tests/wasm_tests.rs b/crates/nova-cli/tests/wasm_tests.rs
index 44ff2566..0b5964cf 100644
--- a/crates/nova-cli/tests/wasm_tests.rs
+++ b/crates/nova-cli/tests/wasm_tests.rs
@@ -1103,11 +1103,13 @@ fn a_panic_exits_134_with_its_message() {
     assert_eq!(stderr(&a), "nova: panic: boom\n");
 }
 
-/// A trap, here a division by zero, ends it with a trap's status, 132.
+/// A division by zero is a panic, as natively (6.7c0, ADR 0073), not the
+/// engine's trap, whose status is 132: `nova-codegen-wasm`'s
+/// `a_trap_exits_132_with_the_engines_words` holds that one.
 #[test]
-fn a_trap_exits_132() {
+fn a_division_by_zero_exits_134_with_its_message() {
     let Some(node) = node() else { return };
-    let dir = fresh("trap");
+    let dir = fresh("division");
     write(
         &dir,
         &[(
@@ -1116,8 +1118,8 @@ fn a_trap_exits_132() {
         )],
     );
     let dist = build_wasm(&dir, Path::new("main.nova"));
-    let a = run_wasm(node, &dist).code(132);
-    assert_eq!(stderr(&a), "nova: trap: divide by zero\n");
+    let a = run_wasm(node, &dist).code(134);
+    assert_eq!(stderr(&a), "nova: panic: divide by zero\n");
 }
 
 /// Recursion deeper than V8's stack ends as a native stack overflow does:
@@ -2212,6 +2214,7 @@ mod gate {
         // Float `%` (6.3): the `env.float_rem` import, JS's `%`, which is
         // C's `fmod`.
         float_remainder,
+        int_arithmetic_edges,
         // `std/regex` (6.4): Nova over existing MIR, so WASM needs nothing.
         regex_api,
         regex_errors,
@@ -2226,6 +2229,9 @@ mod gate {
     /// The programs a test of their own in this module checks, by its name.
     pub const ALSO: &[&str] = &[
         "panic_unwrap",
+        "divide_by_zero",
+        "remainder_by_zero",
+        "divide_overflow",
         "bytes_from_ints_too_high",
         "bytes_from_ints_too_low",
         "json_render_guard",
@@ -2461,6 +2467,29 @@ mod gate {
         });
     }
 
+    #[test]
+    fn divide_by_zero() {
+        super::gate_panics("divide_by_zero", "nova: panic: divide by zero\n", |out| {
+            out == "before\n"
+        });
+    }
+
+    #[test]
+    fn remainder_by_zero() {
+        super::gate_panics(
+            "remainder_by_zero",
+            "nova: panic: remainder by zero\n",
+            |out| out == "before\n",
+        );
+    }
+
+    #[test]
+    fn divide_overflow() {
+        super::gate_panics("divide_overflow", "nova: panic: divide overflow\n", |out| {
+            out == "before\n"
+        });
+    }
+
     #[test]
     fn bytes_from_ints_too_high() {
         super::gate_panics(
@@ -3115,7 +3144,10 @@ const LEFT_OUT: &[(&str, &str)] = &[
     ("net_refused", "std/fs, std/io, std/net"),
     ("net_roundtrip", "std/fs, std/net"),
     ("net_timeout", "std/fs, std/io, std/net"),
-    ("nova_test", "E0601 (a test file, which `nova test` runs)"),
+    (
+        "nova_test",
+        "E0090 (a test file, which `nova test` runs, and which calls C's `abort`)",
+    ),
     ("process_args", "std/process"),
     ("process_env", "std/fs, std/process"),
     ("process_exit", "std/io, std/process"),
diff --git a/crates/nova-codegen-llvm/tests/ir_tests.rs b/crates/nova-codegen-llvm/tests/ir_tests.rs
index 0cd5525b..02496c44 100644
--- a/crates/nova-codegen-llvm/tests/ir_tests.rs
+++ b/crates/nova-codegen-llvm/tests/ir_tests.rs
@@ -199,6 +199,39 @@ fn a_float_remainder_is_frem() {
     assert_well_formed(&ir);
 }
 
+/// An `Int` `%` takes a divisor of 1 where its divisor is -1 (6.7c0, ADR
+/// 0073): the remainder is 0 for both, and LLVM's `srem` is undefined for
+/// `MIN` by -1. MIR has made sure that the divisor is not 0. A `/`, whose
+/// checks are all in MIR, and a float `%` have no such step.
+#[test]
+fn an_int_remainder_by_minus_one_divides_by_one() {
+    let ir = ir_for(
+        "fn rem(a: Int, b: Int) -> Int { a % b }\n\
+         fn div(a: Int, b: Int) -> Int { a / b }\n\
+         fn frem(a: Float, b: Float) -> Float { a % b }\n\
+         fn main() { println(\"${rem(7, 2)} ${div(7, 2)} ${frem(7.0, 2.0)}\") }",
+    );
+    let body = function_body(&ir, "\"rem");
+    let lines: Vec<&str> = body.lines().map(str::trim).collect();
+    let at = lines
+        .iter()
+        .position(|l| l.contains(" = srem i64 "))
+        .unwrap_or_else(|| panic!("no `srem`:\n{body}"));
+    // `%A = icmp eq i64 %B, -1`, `%C = select i1 %A, i64 1, i64 %B`,
+    // `%D = srem i64 %L, %C`.
+    let (is, rest) = lines[at - 2]
+        .split_once(" = icmp eq i64 ")
+        .unwrap_or_else(|| panic!("no compare:\n{body}"));
+    let divisor = rest.strip_suffix(", -1").expect("compared with -1");
+    let (safe, chosen) = lines[at - 1]
+        .split_once(" = ")
+        .unwrap_or_else(|| panic!("no `select`:\n{body}"));
+    assert_eq!(chosen, format!("select i1 {is}, i64 1, i64 {divisor}"));
+    assert!(lines[at].ends_with(&format!(", {safe}")), "{body}");
+    assert_eq!(ir.matches("= select ").count(), 1, "{ir}");
+    assert_well_formed(&ir);
+}
+
 /// The `.ll` emitter writes each float constant as the hex of its bits,
 /// which is what `Float.to_bits` gives at run time (5.0 spec §5.4): every
 /// literal `tests/runtime/float_bits.nova` shows is in its IR as the hex its
diff --git a/crates/nova-codegen-wasm/src/shim.rs b/crates/nova-codegen-wasm/src/shim.rs
index f68cda20..9462e3c6 100644
--- a/crates/nova-codegen-wasm/src/shim.rs
+++ b/crates/nova-codegen-wasm/src/shim.rs
@@ -405,6 +405,38 @@ mod tests {
         );
     }
 
+    /// A trap ends the program with the engine's words on standard error and,
+    /// under Node, a trap's status, 132, not an abort's 134. Since a division
+    /// by zero became a panic (6.7c0, ADR 0073), it is what a compiler's bug
+    /// shows, so the module here is written by hand, a `main` that is
+    /// `unreachable`.
+    #[test]
+    fn a_trap_exits_132_with_the_engines_words() {
+        let Some(mut node) = crate::test_node() else {
+            return;
+        };
+        let module: &[u8] = &[
+            0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00, // the header
+            0x01, 0x04, 0x01, 0x60, 0x00, 0x00, // one type, () -> ()
+            0x03, 0x02, 0x01, 0x00, // one function of that type
+            0x07, 0x08, 0x01, 0x04, b'm', b'a', b'i', b'n', 0x00, 0x00, // exported
+            0x0a, 0x05, 0x01, 0x03, 0x00, 0x00, 0x0b, // its body: unreachable
+        ];
+        let dir = std::env::temp_dir().join("nova-codegen-wasm-trap");
+        let _ = std::fs::remove_dir_all(&dir);
+        std::fs::create_dir_all(&dir).expect("a scratch directory");
+        let js = shim(&["println"]).expect("a shim");
+        std::fs::write(dir.join("app.wasm"), module).expect("the module");
+        std::fs::write(dir.join("app.mjs"), js).expect("the shim");
+        let out = node.arg(dir.join("app.mjs")).output().expect("node runs");
+        assert_eq!(
+            String::from_utf8_lossy(&out.stderr),
+            "nova: trap: unreachable\n"
+        );
+        assert_eq!(out.status.code(), Some(132), "{:?}", out.status);
+        assert!(out.stdout.is_empty(), "{:?}", out.stdout);
+    }
+
     /// An import the shim cannot provide is refused, not left undefined.
     #[test]
     fn an_unknown_import_is_refused() {
diff --git a/crates/nova-driver/tests/index_complete.rs b/crates/nova-driver/tests/index_complete.rs
index eb0232e9..c5ecc70f 100644
--- a/crates/nova-driver/tests/index_complete.rs
+++ b/crates/nova-driver/tests/index_complete.rs
@@ -261,8 +261,10 @@ fn every_name_in_the_corpora_is_indexed() {
     // `http_client_api`, `http_client_framing`, `http_client_timeouts` and
     // `http_client_large`, 201 after `http_client_redirects`, 202 after
     // `http_handler_awaits`; 204 after 6.5b added `http_client_https` and
-    // `http_client_https_failures`.
-    assert_eq!(programs.len(), 204, "{programs:#?}");
+    // `http_client_https_failures`; 208 after 6.7c0 added
+    // `int_arithmetic_edges`, `divide_by_zero`, `remainder_by_zero` and
+    // `divide_overflow`.
+    assert_eq!(programs.len(), 208, "{programs:#?}");
     let mut files = 0;
     let mut failures: Vec<String> = Vec::new();
     for (k, path) in programs.iter().enumerate() {
@@ -301,8 +303,10 @@ fn every_name_in_the_corpora_is_indexed() {
     // `http_client_api`, `http_client_framing`, `http_client_timeouts` and
     // `http_client_large`, 236 after `http_client_redirects`, 237 after
     // `http_handler_awaits`; 239 after 6.5b added `http_client_https` and
-    // `http_client_https_failures`.
-    assert_eq!(files, 239);
+    // `http_client_https_failures`; 243 after 6.7c0 added
+    // `int_arithmetic_edges`, `divide_by_zero`, `remainder_by_zero` and
+    // `divide_overflow`.
+    assert_eq!(files, 243);
     failures.sort();
     failures.dedup();
     assert!(
diff --git a/crates/nova-mir/tests/lower_tests.rs b/crates/nova-mir/tests/lower_tests.rs
index 739b54af..1322308a 100644
--- a/crates/nova-mir/tests/lower_tests.rs
+++ b/crates/nova-mir/tests/lower_tests.rs
@@ -2553,3 +2553,106 @@ fn ordered_map_key_without_hash_reports_e0013() {
     );
     assert!(codes.contains(&"E0013".to_string()), "codes: {codes:?}");
 }
+
+/// The messages of the panics in the function named `name`, in block order,
+/// after asserting that it holds one `Int` `op` and that every panic's block
+/// comes before that operation's.
+fn panics_before(src: &str, name: &str, op: nova_hir::BinOp) -> Vec<String> {
+    let mir = mir_for(src);
+    let instance = format!("{name}.");
+    let f = mir
+        .functions
+        .iter()
+        .find(|f| f.name == name || f.name.starts_with(&instance))
+        .unwrap_or_else(|| panic!("no function `{name}`: {:?}", function_names(&mir)));
+    let holds: Vec<usize> = (0..f.blocks.len())
+        .filter(|&i| {
+            f.blocks[i].stmts.iter().any(|s| {
+                matches!(s, nova_mir::Stmt::Bin { op: o, class: nova_mir::OperandClass::Int, .. }
+                    if *o == op)
+            })
+        })
+        .collect();
+    assert_eq!(holds.len(), 1, "one `{op:?}`: {f:?}");
+    let mut messages = Vec::new();
+    for (i, block) in f.blocks.iter().enumerate() {
+        if !matches!(block.term, nova_mir::Terminator::Trap) {
+            continue;
+        }
+        for s in &block.stmts {
+            if let nova_mir::Stmt::ConstStr(_, words) = s {
+                assert!(i < holds[0], "`{words}` comes after the `{op:?}`: {f:?}");
+                messages.push(words.clone());
+            }
+        }
+    }
+    messages
+}
+
+/// An `Int` `/` or `%` has its checks before it (6.7c0, ADR 0073): a zero
+/// divisor panics for both, and a quotient that does not fit, `MIN / -1`,
+/// for `/` alone.
+#[test]
+fn a_division_is_checked_before_it_runs() {
+    use nova_hir::BinOp::{Div, Rem};
+    let zero_and_overflow = ["divide by zero", "divide overflow"];
+    let main = "fn main() { println(\"${f(7, 2)}\") }";
+    for (body, op, want) in [
+        ("a / b", Div, &zero_and_overflow[..]),
+        ("a % b", Rem, &["remainder by zero"]),
+        // A literal divisor other than 0 needs no check; 0 needs both.
+        ("a / 3", Div, &[]),
+        ("a % 3", Rem, &[]),
+        ("a / 0", Div, &zero_and_overflow),
+        ("a % 0", Rem, &["remainder by zero"]),
+        // `-1` is a literal's negation, not a literal.
+        ("a / -1", Div, &zero_and_overflow),
+    ] {
+        let src = format!("fn f(a: Int, b: Int) -> Int {{ {body} }}\n{main}");
+        assert_eq!(panics_before(&src, "f", op), want, "{body}");
+    }
+}
+
+/// A compound assignment to a name, a field and an element divides through
+/// the same checks.
+#[test]
+fn a_compound_division_is_checked_too() {
+    use nova_hir::BinOp::{Div, Rem};
+    for (stmts, result) in [
+        ("let mut x = a\n x OP b", "x"),
+        ("let mut r = R { v: a }\n r.v OP b", "r.v"),
+    ] {
+        for (op, bin, want) in [
+            ("/=", Div, &["divide by zero", "divide overflow"][..]),
+            ("%=", Rem, &["remainder by zero"]),
+        ] {
+            let stmts = stmts.replace("OP", op);
+            let src = format!(
+                "record R {{ v: Int }}\nfn f(a: Int, b: Int) -> Int {{\n {stmts}\n {result}\n}}\n\
+                 fn main() {{ println(\"${{f(7, 2)}}\") }}"
+            );
+            assert_eq!(panics_before(&src, "f", bin), want, "{stmts}");
+        }
+    }
+    let element = "fn f(a: Int, b: Int) -> Int {\n let mut xs = [a]\n xs[0] /= b\n xs[0]\n}\n\
+                   fn main() { println(\"${f(7, 2)}\") }";
+    assert_eq!(
+        panics_before(element, "f", Div),
+        ["divide by zero", "divide overflow"]
+    );
+}
+
+/// A `Float`'s `/` and `%` are never checked: they give an infinity or a
+/// NaN.
+#[test]
+fn a_float_division_is_not_checked() {
+    let mir = mir_for(
+        "fn f(a: Float, b: Float) -> Float { a / b + a % b }\n\
+         fn main() { println(\"${f(1.0, 0.0)}\") }",
+    );
+    assert_eq!(
+        count_rt(&stmts_of(&mir, "f"), nova_mir::RtFunc::Panic),
+        0,
+        "{mir:?}"
+    );
+}
diff --git a/selfhost/src/emit_ll_tests.nova b/selfhost/src/emit_ll_tests.nova
index 8a5ee109..f66dd565 100644
--- a/selfhost/src/emit_ll_tests.nova
+++ b/selfhost/src/emit_ll_tests.nova
@@ -42,6 +42,16 @@ fn float_bin(op: HirBinOp) -> MirModule {
     )
 }
 
+// `main` applying `op` to two integers.
+fn int_bin(op: HirBinOp) -> MirModule {
+    module_of(
+        "main",
+        [MIR_I64, MIR_I64, MIR_I64],
+        [SConstInt(0, 7), SConstInt(1, 2), SBin(2, op, OC_INT, 0, 1)],
+        [],
+    )
+}
+
 fn escaped(text: String) -> String {
     let mut out = StringBuilder::new()
     escape_bytes(out, text)
@@ -200,3 +210,20 @@ fn each_error_of_the_emitter_is_in_s0s_words() {
     let rem = ir_of(float_bin(OpRem))
     assert(rem.contains("\n  %r2 = frem double %r0, %r1\n"), rem)
 }
+
+/// An `Int` `%` takes a divisor of 1 where its divisor is -1 (6.7c0, ADR
+/// 0073), as S0's: LLVM's `srem` is undefined for `MIN` by -1. A `/` is
+/// checked in MIR alone, and a float `%` needs nothing.
+@test
+fn an_int_remainder_by_minus_one_divides_by_one() {
+    let rem = ir_of(int_bin(OpRem))
+    assert(
+        rem.contains(
+            "\n  %r2 = icmp eq i64 %r1, -1\n  %r3 = select i1 %r2, i64 1, i64 %r1\n  %r4 = srem i64 %r0, %r3\n",
+        ),
+        rem,
+    )
+    let div = ir_of(int_bin(OpDiv))
+    assert(div.contains("\n  %r2 = sdiv i64 %r0, %r1\n"), div)
+    assert(!ir_of(float_bin(OpRem)).contains(" select "), "a float `%` has no `select`")
+}
diff --git a/tests/runtime/divide_by_zero.nova b/tests/runtime/divide_by_zero.nova
new file mode 100644
index 00000000..72c87c85
--- /dev/null
+++ b/tests/runtime/divide_by_zero.nova
@@ -0,0 +1,11 @@
+// An `Int` division by zero is a checked panic on every backend, `nova
+// build --release` included (6.7c0, ADR 0073): the line printed before it
+// stays, standard error says `nova: panic: divide by zero`, and nothing
+// after it runs.
+
+fn zero() -> Int { 0 }
+
+fn main() {
+    println("before")
+    println("after ${1 / zero()}")
+}
diff --git a/tests/runtime/divide_overflow.nova b/tests/runtime/divide_overflow.nova
new file mode 100644
index 00000000..1191f6c3
--- /dev/null
+++ b/tests/runtime/divide_overflow.nova
@@ -0,0 +1,10 @@
+// The smallest `Int` divided by -1 is one past the largest, so it is a
+// checked panic on every backend (6.7c0, ADR 0073): `nova: panic: divide
+// overflow`. Its remainder is 0, with no panic (`int_arithmetic_edges.nova`).
+
+fn min() -> Int { -9223372036854775807 - 1 }
+
+fn main() {
+    println("before")
+    println("after ${min() / -1}")
+}
diff --git a/tests/runtime/int_arithmetic_edges.nova b/tests/runtime/int_arithmetic_edges.nova
new file mode 100644
index 00000000..90ec700d
--- /dev/null
+++ b/tests/runtime/int_arithmetic_edges.nova
@@ -0,0 +1,73 @@
+// `Int`'s `/` and `%` at their edges (6.7c0, ADR 0073): every backend gives
+// one answer, `nova build --release` included. `/` truncates toward zero and
+// `%` takes the left operand's sign; `MIN % -1` is 0, the mathematical
+// remainder, though the CPU's own instruction stops there and LLVM's is
+// undefined. Each is computed on constants, which an optimiser folds, on
+// values from a function, which it may or may not inline, and in an
+// `async fn` after an `.await`, where they are read back from its state.
+// The divisions that panic are in `divide_by_zero.nova`,
+// `remainder_by_zero.nova` and `divide_overflow.nova`.
+
+const MIN: Int = -9223372036854775807 - 1
+
+fn show(from: String, what: String, n: Int) { println("${from}: ${what} = ${n}") }
+
+fn constants() {
+    let at = "constants"
+    show(at, "MIN % -1", MIN % -1)
+    show(at, "MIN / 1", MIN / 1)
+    show(at, "MIN / 2", MIN / 2)
+    show(at, "MIN % 10", MIN % 10)
+    show(at, "7 / -1", 7 / -1)
+    show(at, "7 % -1", 7 % -1)
+    show(at, "-7 / 2", -7 / 2)
+    show(at, "-7 % 2", -7 % 2)
+    show(at, "7 / -2", 7 / -2)
+    show(at, "7 % -2", 7 % -2)
+}
+
+fn divided(from: String, min: Int, seven: Int, two: Int, one: Int) {
+    show(from, "MIN % -1", min % -one)
+    show(from, "MIN / 1", min / one)
+    show(from, "MIN / 2", min / two)
+    show(from, "MIN % 10", min % (seven + two + one))
+    show(from, "7 / -1", seven / -one)
+    show(from, "7 % -1", seven % -one)
+    show(from, "-7 / 2", -seven / two)
+    show(from, "-7 % 2", -seven % two)
+    show(from, "7 / -2", seven / -two)
+    show(from, "7 % -2", seven % -two)
+    let mut n = min
+    n %= -one
+    show(from, "MIN %= -1", n)
+    let mut xs = [min, seven]
+    xs[0] /= two
+    xs[1] %= two
+    show(from, "MIN /= 2, in an array", xs[0])
+    show(from, "7 %= 2, in an array", xs[1])
+}
+
+async fn give(n: Int) -> Int { n }
+
+async fn after_awaits() {
+    let at = "async"
+    let min = give(MIN).await
+    let minus_one = give(-1).await
+    show(at, "MIN % -1", min % minus_one)
+    show(at, "7 / -1", give(7).await / minus_one)
+    let mut n = min
+    n %= give(-1).await
+    show(at, "MIN %= -1", n)
+    let mut left = give(-1000).await
+    while left != 0 {
+        let by = give(10).await
+        show(at, "${left} % 10", left % by)
+        left /= by
+    }
+}
+
+fn main() {
+    constants()
+    divided("values", MIN, 7, 2, 1)
+    block_on(after_awaits())
+}
diff --git a/tests/runtime/int_arithmetic_edges.stdout b/tests/runtime/int_arithmetic_edges.stdout
new file mode 100644
index 00000000..19440753
--- /dev/null
+++ b/tests/runtime/int_arithmetic_edges.stdout
@@ -0,0 +1,30 @@
+constants: MIN % -1 = 0
+constants: MIN / 1 = -9223372036854775808
+constants: MIN / 2 = -4611686018427387904
+constants: MIN % 10 = -8
+constants: 7 / -1 = -7
+constants: 7 % -1 = 0
+constants: -7 / 2 = -3
+constants: -7 % 2 = -1
+constants: 7 / -2 = -3
+constants: 7 % -2 = 1
+values: MIN % -1 = 0
+values: MIN / 1 = -9223372036854775808
+values: MIN / 2 = -4611686018427387904
+values: MIN % 10 = -8
+values: 7 / -1 = -7
+values: 7 % -1 = 0
+values: -7 / 2 = -3
+values: -7 % 2 = -1
+values: 7 / -2 = -3
+values: 7 % -2 = 1
+values: MIN %= -1 = 0
+values: MIN /= 2, in an array = -4611686018427387904
+values: 7 %= 2, in an array = 1
+async: MIN % -1 = 0
+async: 7 / -1 = -7
+async: MIN %= -1 = 0
+async: -1000 % 10 = 0
+async: -100 % 10 = 0
+async: -10 % 10 = 0
+async: -1 % 10 = -1
diff --git a/tests/runtime/nova_test.nova b/tests/runtime/nova_test.nova
index 5f873ea3..f5efa0f6 100644
--- a/tests/runtime/nova_test.nova
+++ b/tests/runtime/nova_test.nova
@@ -20,26 +20,33 @@
 //     `nova_test_reports_e0082_for_an_unknown_attribute` (`run_tests.rs`),
 //     against its own single-line fixture — it cannot appear here, because
 //     E0082 is a compile error and this file must compile cleanly for its
-//     other four tests to run at all.
+//     five tests to run at all.
 //
 // Item order below is source order, which is dispatch order
 // (`nova_resolver::TestFn`'s collection order, `nova_driver`'s synthesized
 // `main`): a passing test, a failing one whose whole rendered message is
-// pinned, a `should_panic` test that panics via a *checked* path (array
-// bounds), and a `should_panic` test that does not — the one this fixture
-// exists to protect.
+// pinned, two `should_panic` tests that panic via a *checked* path (array
+// bounds, a division by zero), and a `should_panic` test that does not —
+// the one this fixture exists to protect.
 //
-// **`division_by_zero_traps` is the load-bearing test in this file** (task
-// brief). `1 / 0` traps directly on this compiler rather than reaching the
-// runtime's checked-panic path — measured: no `nova: panic:` line appears on
-// stderr at all (ADR 0008 §2) — so `should_panic` must NOT be satisfied by
-// it. It is reported as `TRAPPED`, never `ok` and never plain `FAILED`. Every
-// *other* test in this file would render identically under a runner that
-// collapsed the panicked/trapped distinction (treating any nonzero exit as
-// "panicked as expected"); only this line tells the two runners apart, which
-// is exactly what the task brief means by "items 1-3 all pass against a
-// runner that treats any nonzero exit as failure, which is the design this
-// increment rejects."
+// **`an_abort_traps` is the load-bearing test in this file** (task brief).
+// C's `abort` ends the process without the runtime's checked-panic path, so
+// no `nova: panic:` line appears on stderr at all (ADR 0008 §2), and
+// `should_panic` must NOT be satisfied by it. It is reported as `TRAPPED`,
+// never `ok` and never plain `FAILED`. Every *other* test in this file would
+// render identically under a runner that collapsed the panicked/trapped
+// distinction (treating any nonzero exit as "panicked as expected"); only
+// this line tells the two runners apart, which is exactly what the task
+// brief means by "items 1-3 all pass against a runner that treats any
+// nonzero exit as failure, which is the design this increment rejects."
+//
+// Until 6.7c0 the trap here was `1 / 0`, which stopped with no message.
+// Since then it is a checked panic on every backend (ADR 0073), and
+// `division_by_zero_panics` holds that `should_panic` takes it.
+
+extern "C" {
+    fn abort()
+}
 
 @test
 fn addition_is_correct() {
@@ -58,6 +65,11 @@ fn array_out_of_bounds_panics() {
 }
 
 @test(should_panic)
-fn division_by_zero_traps() {
+fn division_by_zero_panics() {
     let _ = 1 / 0
 }
+
+@test(should_panic)
+fn an_abort_traps() {
+    abort()
+}
diff --git a/tests/runtime/nova_test.stdout b/tests/runtime/nova_test.stdout
index cda19a08..f8807034 100644
--- a/tests/runtime/nova_test.stdout
+++ b/tests/runtime/nova_test.stdout
@@ -1,8 +1,9 @@
-running 4 tests
+running 5 tests
 test addition_is_correct ... ok
 test addition_is_wrong ... FAILED
     nova: panic: assertion failed: 4 != 5
 test array_out_of_bounds_panics ... ok
-test division_by_zero_traps ... TRAPPED (exit code <CODE> (<HEX>))
+test division_by_zero_panics ... ok
+test an_abort_traps ... TRAPPED (exit code <CODE> (<HEX>))
 
-test result: FAILED. 2 passed; 1 failed; 1 trapped; 4 total
+test result: FAILED. 3 passed; 1 failed; 1 trapped; 5 total
diff --git a/tests/runtime/remainder_by_zero.nova b/tests/runtime/remainder_by_zero.nova
new file mode 100644
index 00000000..812a4c4d
--- /dev/null
+++ b/tests/runtime/remainder_by_zero.nova
@@ -0,0 +1,9 @@
+// An `Int` remainder by zero is a checked panic on every backend, as a
+// division is (`divide_by_zero.nova`): `nova: panic: remainder by zero`.
+
+fn zero() -> Int { 0 }
+
+fn main() {
+    println("before")
+    println("after ${7 % zero()}")
+}
````

- [ ] **Step 2: Their reds.** Three calls:

  ```sh
  pick t2-red "25 15 0 27" --lib --test run_tests --test wasm_tests --test ir_tests --test lower_tests --test index_complete -- division remainder_by divide_ overflow should_panic int_arithmetic nova_test trap release_golden_suite every_name
  pick t2-red-sh "0 2 0 1" --test selfhost -- --exact every_form_the_emitter_handles_occurs_in_the_compared_ll the_selfhost_tests_pass
  ntests t2-red "124 1"
  ```

  Expected: each `ok`, and these names, 15, 2 and 1 (the first call also
  prints `addition_is_wrong`, a test of the golden program `nova_test`, whose
  report stands in the messages of the three `nova_test_*` tests):
  - `run_tests`: `a_division_by_zero_panics_with_its_message`,
    `a_remainder_by_zero_panics_with_its_message`,
    `a_division_that_overflows_panics_with_its_message` (standard error is
    empty where it should be `nova: panic: divide by zero` and the like),
    `should_panic_passes_on_a_division_by_zero`, `nova_test_run`,
    `nova_test_build_standalone` and `nova_test_under_gc_stress` (the
    program's division still traps), and `release_golden_suite`: "1 of 165
    release golden programs failed: int_arithmetic_edges";
  - `wasm_tests`: `a_division_by_zero_exits_134_with_its_message`,
    `gate::divide_by_zero`, `gate::remainder_by_zero` and
    `gate::divide_overflow` (132 where 134 is asked);
  - `ir_tests`: `an_int_remainder_by_minus_one_divides_by_one` ("no
    compare"); `lower_tests`: `a_division_is_checked_before_it_runs` and
    `a_compound_division_is_checked_too` (no panic before the operation);
  - `selfhost`: `every_form_the_emitter_handles_occurs_in_the_compared_ll`
    ("no compared .ll holds" a remainder's select) and
    `the_selfhost_tests_pass`; N's own
    `an_int_remainder_by_minus_one_divides_by_one`.

  Green before the code: `int_arithmetic_edges_runs` (Cranelift gave these
  values already), `a_float_division_is_not_checked`,
  `a_trap_exits_132_with_the_engines_words`,
  `every_name_in_the_corpora_is_indexed`, and the tests whose trap was
  rewritten.
- [ ] **Step 3: The code.** `patch_block t2-code`, then `build t2`.
  Expected: the 23 files; `exit 0, 0 warnings`.

<!-- patch t2-code -->
````diff
diff --git a/crates/nova-cli/src/cmd/test.rs b/crates/nova-cli/src/cmd/test.rs
index 3b835d6a..1a441070 100644
--- a/crates/nova-cli/src/cmd/test.rs
+++ b/crates/nova-cli/src/cmd/test.rs
@@ -90,15 +90,14 @@ enum Outcome {
     /// anything the runtime did not choose to do. Carries the raw exit code
     /// for the report, but classification never depends on its *value* —
     /// the mapping from a hard trap to an exit code is platform- and
-    /// shell-dependent (`1 / 0` measured as `132` via Git Bash and
-    /// `-1073741795` / `0xC000001D` via Rust's own process API for the
-    /// identical program — see ADR 0008 §2 — and neither figure is portable).
-    /// This is a genuine trap, not an `abort()`: a checked panic reaches
-    /// `nova_rt_panic_str`'s `std::process::abort()` and is `Panicked`
-    /// above; a trap like `1 / 0` is an illegal-instruction fault the CPU
-    /// raises directly and never reaches `abort()` at all, which is exactly
-    /// why it needs its own stderr (it has none of `Panicked`'s marker) as
-    /// well as its own stdout.
+    /// shell-dependent (one illegal instruction measured as `132` via Git
+    /// Bash and `-1073741795` / `0xC000001D` via Rust's own process API — see
+    /// ADR 0008 §2 — and neither figure is portable). A checked panic, a
+    /// division by zero among them since 6.7c0 (ADR 0073), writes its line
+    /// before it aborts and is `Panicked` above; a trap ends the process
+    /// without the runtime, by a fault or C's `abort`, which is exactly why
+    /// it needs its own stderr (it has none of `Panicked`'s marker) as well
+    /// as its own stdout.
     Trapped {
         code: i32,
         stdout: String,
@@ -137,7 +136,7 @@ fn classify(output: &Output) -> Outcome {
 
 /// Print a non-passing test's captured output, the way `cargo test` prints
 /// captured output for a failure — but only ever for a stream that actually
-/// has something in it. An ordinary `assert_eq` failure or a `1 / 0` trap
+/// has something in it. An ordinary `assert_eq` failure or a hard trap
 /// writes nothing to stdout and (for the trap) nothing to stderr either, so
 /// this prints nothing extra for either and every existing test's exact
 /// rendered output is unaffected; it only ever *adds* lines, for a test that
@@ -160,8 +159,8 @@ fn print_captured(label: &str, output: &str) {
 /// the raw code — on Windows a fault arrives as an NTSTATUS reinterpreted as a
 /// signed `i32`, so `0xC0000005` (`STATUS_ACCESS_VIOLATION`, the process never
 /// reached its entry point) shows up as `-1073741819`, and `0xC000001D`
-/// (`STATUS_ILLEGAL_INSTRUCTION`, the deterministic fault a trapping test
-/// raises) as `-1073741795`. Decimal alone is unrecognizable.
+/// (`STATUS_ILLEGAL_INSTRUCTION`, an illegal instruction, as `1 / 0` gave
+/// until 6.7c0) as `-1073741795`. Decimal alone is unrecognizable.
 ///
 /// The `as u32` cast is measured to be a no-op at this type, not a fix for
 /// sign extension: Rust's `UpperHex` for a *signed* integer already formats
@@ -780,9 +779,9 @@ mod tests {
             format_exit_code(-1073741819),
             "code -1073741819 (0xC0000005)"
         );
-        // STATUS_ILLEGAL_INSTRUCTION -- the deterministic trap fault this must
-        // be told apart from. If these two rendered the same, ADR 0008's whole
-        // argument would be unverifiable.
+        // STATUS_ILLEGAL_INSTRUCTION -- an illegal instruction, as `1 / 0` gave
+        // until 6.7c0, which this must be told apart from. If these two
+        // rendered the same, ADR 0008's whole argument would be unverifiable.
         assert_ne!(format_exit_code(-1073741819), format_exit_code(-1073741795));
         assert_eq!(
             format_exit_code(-1073741795),
diff --git a/crates/nova-codegen-llvm/src/lib.rs b/crates/nova-codegen-llvm/src/lib.rs
index c9028c5e..a535bf81 100644
--- a/crates/nova-codegen-llvm/src/lib.rs
+++ b/crates/nova-codegen-llvm/src/lib.rs
@@ -712,6 +712,20 @@ impl<'a> FnEmit<'a> {
             (_, Shr) => "ashr",
             (_, Eq | Ne | Lt | Le | Gt | Ge) => unreachable!("handled as comparison above"),
         };
+        // `srem` is undefined for `MIN` by -1, whose remainder is 0, as it is
+        // by 1: a divisor of -1 becomes 1. MIR checked for zero, and for `/`
+        // for `MIN` by -1 too (6.7c0, ADR 0073).
+        let r = if instr == "srem" {
+            let minus = self.fresh();
+            self.line(format!("  {minus} = icmp eq {opnd} {r}, -1"));
+            let safe = self.fresh();
+            self.line(format!(
+                "  {safe} = select i1 {minus}, {opnd} 1, {opnd} {r}"
+            ));
+            safe
+        } else {
+            r.to_string()
+        };
         let d = self.fresh();
         self.line(format!("  {d} = {instr} {opnd} {l}, {r}"));
         Ok(d)
diff --git a/crates/nova-mir/src/lower.rs b/crates/nova-mir/src/lower.rs
index d1944246..917bc3f9 100644
--- a/crates/nova-mir/src/lower.rs
+++ b/crates/nova-mir/src/lower.rs
@@ -1064,6 +1064,9 @@ impl<'a> Lowerer<'a> {
                 _ => MirTy::I64,
             },
         };
+        if class == OperandClass::Int && matches!(op, hir::BinOp::Div | hir::BinOp::Rem) {
+            self.check_division(op, l, r, rhs);
+        }
         let t = self.new_temp(result);
         self.push(Stmt::Bin {
             dst: t,
@@ -1075,6 +1078,40 @@ impl<'a> Lowerer<'a> {
         t
     }
 
+    /// The checks before an `Int` `l / r` or `l % r`: a panic where the
+    /// divisor is zero, and for `/` where the quotient, `MIN / -1`, does
+    /// not fit (6.7c0, ADR 0073). `MIN % -1` is 0, which each backend
+    /// gives. A divisor written as a literal other than 0 needs none: a
+    /// literal is never negative.
+    fn check_division(&mut self, op: hir::BinOp, l: Temp, r: Temp, rhs: &hir::Expr) {
+        if matches!(rhs.kind, hir::ExprKind::IntLit(n) if n != 0) {
+            return;
+        }
+        let is_div = matches!(op, hir::BinOp::Div);
+        let zero = self.new_temp(MirTy::I64);
+        self.push(Stmt::ConstInt(zero, 0));
+        let by_zero = self.bin_i64(hir::BinOp::Eq, r, zero, MirTy::I8);
+        let words = if is_div {
+            "divide by zero"
+        } else {
+            "remainder by zero"
+        };
+        self.panic_if(by_zero, words);
+        if !is_div {
+            return;
+        }
+        // `(l ^ MIN) | (r ^ -1)` is 0 for `MIN / -1` alone: one branch.
+        let min = self.new_temp(MirTy::I64);
+        self.push(Stmt::ConstInt(min, i64::MIN));
+        let minus_one = self.new_temp(MirTy::I64);
+        self.push(Stmt::ConstInt(minus_one, -1));
+        let a = self.bin_i64(hir::BinOp::BitXor, l, min, MirTy::I64);
+        let b = self.bin_i64(hir::BinOp::BitXor, r, minus_one, MirTy::I64);
+        let both = self.bin_i64(hir::BinOp::BitOr, a, b, MirTy::I64);
+        let overflows = self.bin_i64(hir::BinOp::Eq, both, zero, MirTy::I8);
+        self.panic_if(overflows, "divide overflow");
+    }
+
     fn lower_logical(&mut self, lhs: &hir::Expr, rhs: &hir::Expr, is_and: bool) -> Temp {
         let result = self.new_temp(MirTy::I8);
         let l = self.lower_expr(lhs);
@@ -1251,8 +1288,9 @@ impl<'a> Lowerer<'a> {
 
     /// `if bad { nova_rt_panic_str(msg) }`, continuing in a fresh block.
     ///
-    /// Shared by `[init; n]`'s two length guards so both abort through exactly
-    /// one code path, with only the message differing.
+    /// Shared by `[init; n]`'s two length guards and a division's checks, so
+    /// all abort through exactly one code path, with only the message
+    /// differing.
     fn panic_if(&mut self, bad: Temp, msg: &str) {
         let panic_b = self.new_block();
         let ok_b = self.new_block();
diff --git a/selfhost/src/emit_ll.nova b/selfhost/src/emit_ll.nova
index dfbf8d1b..ff4c311c 100644
--- a/selfhost/src/emit_ll.nova
+++ b/selfhost/src/emit_ll.nova
@@ -630,8 +630,18 @@ impl FnEmit {
                 _ => panic("handled as comparison above")
             }
         }
+        // `srem` is undefined for `MIN` by -1, whose remainder is 0, as it is
+        // by 1: a divisor of -1 becomes 1. MIR checked for zero, and for `/`
+        // for `MIN` by -1 too (6.7c0, ADR 0073).
+        let mut by = r
+        if instr == "srem" {
+            let minus = self.fresh()
+            self.line("  ${minus} = icmp eq ${opnd} ${r}, -1")
+            by = self.fresh()
+            self.line("  ${by} = select i1 ${minus}, ${opnd} 1, ${opnd} ${r}")
+        }
         let d = self.fresh()
-        self.line("  ${d} = ${instr} ${opnd} ${l}, ${r}")
+        self.line("  ${d} = ${instr} ${opnd} ${l}, ${by}")
         Ok(d)
     }
 
diff --git a/selfhost/src/lower_call.nova b/selfhost/src/lower_call.nova
index d906bb76..4de203d3 100644
--- a/selfhost/src/lower_call.nova
+++ b/selfhost/src/lower_call.nova
@@ -340,11 +340,43 @@ impl Lowerer {
         } else {
             MIR_I64
         }
+        if class == OC_INT { self.check_division(op, l, r, rhs) }
         let t = self.new_temp(result)
         self.push(SBin(t, op, class, l, r))
         t
     }
 
+    /// The checks before an `Int` `l / r` or `l % r`: a panic where the
+    /// divisor is zero, and for `/` where the quotient, `MIN / -1`, does not
+    /// fit; none for a divisor written as a literal other than 0, which is
+    /// never negative (`check_division`, 6.7c0, ADR 0073).
+    fn check_division(mut self, op: HirBinOp, l: Int, r: Int, rhs: HirExpr) {
+        let is_div = match op {
+            OpDiv => true
+            OpRem => false
+            _ => return
+        }
+        match rhs.kind {
+            EkIntLit(n) if n != 0 => return
+            _ => ()
+        }
+        let zero = self.new_temp(MIR_I64)
+        self.push(SConstInt(zero, 0))
+        let by_zero = self.bin_i64(OpEq, r, zero, MIR_I8)
+        self.panic_if(by_zero, if is_div { "divide by zero" } else { "remainder by zero" })
+        if !is_div { return }
+        // `(l ^ MIN) | (r ^ -1)` is 0 for `MIN / -1` alone: one branch.
+        let min = self.new_temp(MIR_I64)
+        self.push(SConstInt(min, -9223372036854775807 - 1))
+        let minus_one = self.new_temp(MIR_I64)
+        self.push(SConstInt(minus_one, -1))
+        let a = self.bin_i64(OpBitXor, l, min, MIR_I64)
+        let b = self.bin_i64(OpBitXor, r, minus_one, MIR_I64)
+        let both = self.bin_i64(OpBitOr, a, b, MIR_I64)
+        let overflows = self.bin_i64(OpEq, both, zero, MIR_I8)
+        self.panic_if(overflows, "divide overflow")
+    }
+
     /// `&&` (`is_and`) or `||`, as control flow (`lower_logical`).
     pub fn lower_logical(mut self, lhs: HirExpr, rhs: HirExpr, is_and: Bool) -> Int {
         let result = self.new_temp(MIR_I8)
````

- [ ] **Step 4: Their greens.** Step 2's three calls, with the tags `t2-green`,
  `t2-green-sh` and `t2` and the figures `"40 0 0 27"`, `"2 0 0 1"` and `"125
  0"`. Expected: no name, each `ok`.
- [ ] **Step 5: The close:** `checks t2`; `S3 t2 "3040 1 9 121"`; `SH3 t2`;
  then

  ```sh
  commit t2 "fix: integer division by zero panics on every backend" && same 9c73861d
  ```

  Expected: each `ok`; ` 23 files changed, 747 insertions(+), 86
  deletions(-)`; nothing more. The replay printed each line as here,
  `87e6b386`: the builds 20 s and 20 s, `checks` 15 s, `S3` 5m20, `SH3` 3m24.

### Task 3: a shift's amount is taken modulo 64 in a release build

**Files:** `t3-tests` (6 files, +148 -9): `int_arithmetic_edges.nova` and its
`.stdout` (shifts by 64, 65, -1 and their like), the case
`cases/mir/mir_shifts.nova`, `crates/nova-cli/tests/selfhost.rs` (the `.ll`
forms gain the mask), `crates/nova-codegen-llvm/tests/ir_tests.rs` and
`selfhost/src/emit_ll_tests.nova`. `t3-code` (2 files, +29 -16):
`crates/nova-codegen-llvm/src/lib.rs` and `selfhost/src/emit_ll.nova`, an
`and` with 63 before `shl` and `ashr`.

- [ ] **Step 1: The tests.** `patch_block t3-tests`, then `build t3-red`.
  Expected: five ` M` and one `??`; `exit 0, 0 warnings`.

<!-- patch t3-tests -->
````diff
diff --git a/crates/nova-cli/tests/selfhost.rs b/crates/nova-cli/tests/selfhost.rs
index dde13e82..ed9cd3d5 100644
--- a/crates/nova-cli/tests/selfhost.rs
+++ b/crates/nova-cli/tests/selfhost.rs
@@ -6239,9 +6239,9 @@ const LL_UNREACHABLE: [(&str, &str); 7] = [
 /// a value)` and `(Return _)`, `(Temp Unit)`, `(Function takes_env=true)`
 /// and `(Call an extern)`; in the `.ll`, `call @SYMBOL` of each of
 /// `runtime`, a string global with each escape (`\22`, `\5C`, `a control
-/// byte`, `a byte past ASCII`), `c"\00"`, `declare an extern` and `a
+/// byte`, `a byte past ASCII`), `c"\00"`, `declare an extern`, `a
 /// remainder's select`, by which an `Int` `%` divides by 1 where its divisor
-/// is -1 (6.7c0, ADR 0073); and each
+/// is -1, and `a shift's mask`, of its amount (6.7c0, ADR 0073); and each
 /// of [`LL_ERRORS`].
 fn ll_forms(runtime: &[String]) -> Vec<String> {
     let mut forms: Vec<String> = LL_STATEMENTS
@@ -6271,6 +6271,7 @@ fn ll_forms(runtime: &[String]) -> Vec<String> {
             "c\"\\00\"",
             "declare an extern",
             "a remainder's select",
+            "a shift's mask",
         ]
         .map(String::from),
     );
@@ -6386,6 +6387,8 @@ fn ll_forms_of(mir: &str, ll: &str, found: &mut std::collections::BTreeMap<Strin
             add("declare an extern".to_string());
         } else if line.contains(" = select i1 ") && line.contains(", i64 1, i64 ") {
             add("a remainder's select".to_string());
+        } else if line.contains(" = and i64 ") && line.ends_with(", 63") {
+            add("a shift's mask".to_string());
         }
     }
 }
diff --git a/crates/nova-cli/tests/selfhost/cases/mir/mir_shifts.nova b/crates/nova-cli/tests/selfhost/cases/mir/mir_shifts.nova
new file mode 100644
index 00000000..ea90899f
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/mir/mir_shifts.nova
@@ -0,0 +1,41 @@
+// `<<` and `>>` (6.7c0, ADR 0073): by names, literals past 63 and a
+// negative one, constants and calls; compound, on a name, a field and an
+// element; and in an `async fn`. The `.ll` masks each amount, and MIR is as
+// written.
+
+const BY: Int = 65
+
+record R { v: Int }
+
+fn by_names(a: Int, b: Int) -> Int { (a << b) + (a >> b) }
+
+fn by_literals(a: Int) -> Int { (a << 3) + (a << 64) + (a >> 65) + (a << -1) }
+
+fn by_a_constant(a: Int) -> Int { (a << BY) ^ (a >> BY) ^ (a << by_names(a, 1)) }
+
+fn compound(a: Int, b: Int) -> Int {
+    let mut n = a
+    n <<= b
+    n >>= 1
+    let mut r = R { v: a }
+    r.v <<= b
+    r.v >>= 70
+    let mut xs = [a, b]
+    xs[0] <<= 2
+    xs[1] >>= b
+    n + r.v + xs[0] + xs[1]
+}
+
+async fn give(n: Int) -> Int { n }
+
+async fn awaited(a: Int, b: Int) -> Int {
+    let before = a << b
+    let mut n = give(before).await >> give(b).await
+    n <<= give(65).await
+    n + (before >> b)
+}
+
+async fn main() {
+    println("${by_names(7, 2)} ${by_literals(7)} ${by_a_constant(7)}")
+    println("${compound(7, 2)} ${awaited(7, 2).await}")
+}
diff --git a/crates/nova-codegen-llvm/tests/ir_tests.rs b/crates/nova-codegen-llvm/tests/ir_tests.rs
index 02496c44..49e634c4 100644
--- a/crates/nova-codegen-llvm/tests/ir_tests.rs
+++ b/crates/nova-codegen-llvm/tests/ir_tests.rs
@@ -232,6 +232,33 @@ fn an_int_remainder_by_minus_one_divides_by_one() {
     assert_well_formed(&ir);
 }
 
+/// A shift's amount is masked to its low six bits (6.7c0, ADR 0073), so
+/// modulo 64, as every other backend takes it: LLVM's `shl` and `ashr` give
+/// poison past 63.
+#[test]
+fn a_shifts_amount_is_masked() {
+    let ir = ir_for(
+        "fn left(a: Int, b: Int) -> Int { a << b }\n\
+         fn right(a: Int, b: Int) -> Int { a >> b }\n\
+         fn main() { println(\"${left(1, 65)} ${right(256, 65)}\") }",
+    );
+    for (name, instr) in [("\"left", "shl"), ("\"right", "ashr")] {
+        let body = function_body(&ir, name);
+        let lines: Vec<&str> = body.lines().map(str::trim).collect();
+        let at = lines
+            .iter()
+            .position(|l| l.contains(&format!(" = {instr} i64 ")))
+            .unwrap_or_else(|| panic!("no `{instr}`:\n{body}"));
+        let (masked, rest) = lines[at - 1]
+            .split_once(" = and i64 ")
+            .unwrap_or_else(|| panic!("no `and`:\n{body}"));
+        assert!(rest.ends_with(", 63"), "{body}");
+        assert!(lines[at].ends_with(&format!(", {masked}")), "{body}");
+    }
+    assert_eq!(ir.matches(" = and i64 ").count(), 2, "{ir}");
+    assert_well_formed(&ir);
+}
+
 /// The `.ll` emitter writes each float constant as the hex of its bits,
 /// which is what `Float.to_bits` gives at run time (5.0 spec §5.4): every
 /// literal `tests/runtime/float_bits.nova` shows is in its IR as the hex its
diff --git a/selfhost/src/emit_ll_tests.nova b/selfhost/src/emit_ll_tests.nova
index f66dd565..7b91015e 100644
--- a/selfhost/src/emit_ll_tests.nova
+++ b/selfhost/src/emit_ll_tests.nova
@@ -227,3 +227,13 @@ fn an_int_remainder_by_minus_one_divides_by_one() {
     assert(div.contains("\n  %r2 = sdiv i64 %r0, %r1\n"), div)
     assert(!ir_of(float_bin(OpRem)).contains(" select "), "a float `%` has no `select`")
 }
+
+/// A shift's amount is masked to its low six bits, so modulo 64 (6.7c0, ADR
+/// 0073), as S0's: LLVM's `shl` and `ashr` give poison past 63.
+@test
+fn a_shifts_amount_is_masked() {
+    for (op, instr) in [(OpShl, "shl"), (OpShr, "ashr")].iter() {
+        let text = ir_of(int_bin(op))
+        assert(text.contains("\n  %r2 = and i64 %r1, 63\n  %r3 = ${instr} i64 %r0, %r2\n"), text)
+    }
+}
diff --git a/tests/runtime/int_arithmetic_edges.nova b/tests/runtime/int_arithmetic_edges.nova
index 90ec700d..220e28bc 100644
--- a/tests/runtime/int_arithmetic_edges.nova
+++ b/tests/runtime/int_arithmetic_edges.nova
@@ -1,10 +1,12 @@
-// `Int`'s `/` and `%` at their edges (6.7c0, ADR 0073): every backend gives
-// one answer, `nova build --release` included. `/` truncates toward zero and
-// `%` takes the left operand's sign; `MIN % -1` is 0, the mathematical
-// remainder, though the CPU's own instruction stops there and LLVM's is
-// undefined. Each is computed on constants, which an optimiser folds, on
-// values from a function, which it may or may not inline, and in an
-// `async fn` after an `.await`, where they are read back from its state.
+// `Int`'s `/`, `%`, `<<` and `>>` at their edges (6.7c0, ADR 0073): every
+// backend gives one answer, `nova build --release` included. `/` truncates
+// toward zero and `%` takes the left operand's sign; `MIN % -1` is 0, the
+// mathematical remainder, though the CPU's own instruction stops there and
+// LLVM's is undefined. A shift's amount is taken modulo 64, a negative one
+// too, though LLVM's shifts are undefined past 63. Each is computed on
+// constants, which an optimiser folds, on values from a function, which it
+// may or may not inline, and in an `async fn` after an `.await`, where they
+// are read back from its state.
 // The divisions that panic are in `divide_by_zero.nova`,
 // `remainder_by_zero.nova` and `divide_overflow.nova`.
 
@@ -24,6 +26,14 @@ fn constants() {
     show(at, "-7 % 2", -7 % 2)
     show(at, "7 / -2", 7 / -2)
     show(at, "7 % -2", 7 % -2)
+    show(at, "1 << 63", 1 << 63)
+    show(at, "1 << 64", 1 << 64)
+    show(at, "1 << 65", 1 << 65)
+    show(at, "1 << -1", 1 << -1)
+    show(at, "MIN >> 63", MIN >> 63)
+    show(at, "256 >> 64", 256 >> 64)
+    show(at, "256 >> 65", 256 >> 65)
+    show(at, "MIN >> -1", MIN >> -1)
 }
 
 fn divided(from: String, min: Int, seven: Int, two: Int, one: Int) {
@@ -47,6 +57,25 @@ fn divided(from: String, min: Int, seven: Int, two: Int, one: Int) {
     show(from, "7 %= 2, in an array", xs[1])
 }
 
+fn shifted(from: String, one: Int, by: Int) {
+    show(from, "1 << 63", one << by)
+    show(from, "1 << 64", one << (by + 1))
+    show(from, "1 << 65", one << (by + 2))
+    show(from, "1 << -1", one << (by - 64))
+    show(from, "MIN >> 63", MIN >> by)
+    show(from, "256 >> 64", 256 >> (by + 1))
+    show(from, "256 >> 65", 256 >> (by + 2))
+    show(from, "MIN >> -1", MIN >> (by - 64))
+    let mut n = one
+    n <<= by + 3
+    show(from, "1 <<= 66", n)
+    n >>= by + 2
+    show(from, "4 >>= 65", n)
+    let mut xs = [one]
+    xs[0] <<= by + 4
+    show(from, "1 <<= 67, in an array", xs[0])
+}
+
 async fn give(n: Int) -> Int { n }
 
 async fn after_awaits() {
@@ -64,10 +93,17 @@ async fn after_awaits() {
         show(at, "${left} % 10", left % by)
         left /= by
     }
+    show(at, "1 << 65", give(1).await << give(65).await)
+    show(at, "MIN >> -1", min >> minus_one)
+    n = give(1).await
+    n <<= give(66).await
+    n >>= give(65).await
+    show(at, "1 <<= 66 >>= 65", n)
 }
 
 fn main() {
     constants()
     divided("values", MIN, 7, 2, 1)
+    shifted("values", 1, 63)
     block_on(after_awaits())
 }
diff --git a/tests/runtime/int_arithmetic_edges.stdout b/tests/runtime/int_arithmetic_edges.stdout
index 19440753..d6f8f87e 100644
--- a/tests/runtime/int_arithmetic_edges.stdout
+++ b/tests/runtime/int_arithmetic_edges.stdout
@@ -8,6 +8,14 @@ constants: -7 / 2 = -3
 constants: -7 % 2 = -1
 constants: 7 / -2 = -3
 constants: 7 % -2 = 1
+constants: 1 << 63 = -9223372036854775808
+constants: 1 << 64 = 1
+constants: 1 << 65 = 2
+constants: 1 << -1 = -9223372036854775808
+constants: MIN >> 63 = -1
+constants: 256 >> 64 = 256
+constants: 256 >> 65 = 128
+constants: MIN >> -1 = -1
 values: MIN % -1 = 0
 values: MIN / 1 = -9223372036854775808
 values: MIN / 2 = -4611686018427387904
@@ -21,6 +29,17 @@ values: 7 % -2 = 1
 values: MIN %= -1 = 0
 values: MIN /= 2, in an array = -4611686018427387904
 values: 7 %= 2, in an array = 1
+values: 1 << 63 = -9223372036854775808
+values: 1 << 64 = 1
+values: 1 << 65 = 2
+values: 1 << -1 = -9223372036854775808
+values: MIN >> 63 = -1
+values: 256 >> 64 = 256
+values: 256 >> 65 = 128
+values: MIN >> -1 = -1
+values: 1 <<= 66 = 4
+values: 4 >>= 65 = 2
+values: 1 <<= 67, in an array = 8
 async: MIN % -1 = 0
 async: 7 / -1 = -7
 async: MIN %= -1 = 0
@@ -28,3 +47,6 @@ async: -1000 % 10 = 0
 async: -100 % 10 = 0
 async: -10 % 10 = 0
 async: -1 % 10 = -1
+async: 1 << 65 = 2
+async: MIN >> -1 = -1
+async: 1 <<= 66 >>= 65 = 2
````

- [ ] **Step 2: Their reds.** Three calls:

  ```sh
  pick t3-red "2 2 0 3" --test ir_tests --test run_tests --test wasm_tests -- shift release_golden_suite int_arithmetic
  pick t3-red-sh "0 2 0 1" --test selfhost -- --exact every_form_the_emitter_handles_occurs_in_the_compared_ll the_selfhost_tests_pass
  ntests t3-red "125 1"
  ```

  Expected: each `ok`; `a_shifts_amount_is_masked` ("no `and`") and
  `release_golden_suite` (`int_arithmetic_edges`: its standard output
  differs); the two of `selfhost` ("no compared .ll holds" a shift's mask);
  and N's own `a_shifts_amount_is_masked`. Green before the code:
  `int_arithmetic_edges` under Cranelift and WASM, which mask already, and
  the MIR differential over `mir_shifts`, since the MIR does not change.
- [ ] **Step 3: The code.** `patch_block t3-code`, then `build t3`.
  Expected: eight files; `exit 0, 0 warnings`.

<!-- patch t3-code -->
````diff
diff --git a/crates/nova-codegen-llvm/src/lib.rs b/crates/nova-codegen-llvm/src/lib.rs
index a535bf81..3ef90a21 100644
--- a/crates/nova-codegen-llvm/src/lib.rs
+++ b/crates/nova-codegen-llvm/src/lib.rs
@@ -712,19 +712,27 @@ impl<'a> FnEmit<'a> {
             (_, Shr) => "ashr",
             (_, Eq | Ne | Lt | Le | Gt | Ge) => unreachable!("handled as comparison above"),
         };
-        // `srem` is undefined for `MIN` by -1, whose remainder is 0, as it is
-        // by 1: a divisor of -1 becomes 1. MIR checked for zero, and for `/`
-        // for `MIN` by -1 too (6.7c0, ADR 0073).
-        let r = if instr == "srem" {
-            let minus = self.fresh();
-            self.line(format!("  {minus} = icmp eq {opnd} {r}, -1"));
-            let safe = self.fresh();
-            self.line(format!(
-                "  {safe} = select i1 {minus}, {opnd} 1, {opnd} {r}"
-            ));
-            safe
-        } else {
-            r.to_string()
+        // Two of LLVM's operations are undefined where Nova's have an answer
+        // (6.7c0, ADR 0073). `srem` for `MIN` by -1, whose remainder is 0, as
+        // it is by 1: a divisor of -1 becomes 1; MIR checked for zero, and
+        // for `/` for `MIN` by -1 too. `shl` and `ashr` past 63: Nova takes
+        // the amount modulo 64.
+        let r = match instr {
+            "srem" => {
+                let minus = self.fresh();
+                self.line(format!("  {minus} = icmp eq {opnd} {r}, -1"));
+                let safe = self.fresh();
+                self.line(format!(
+                    "  {safe} = select i1 {minus}, {opnd} 1, {opnd} {r}"
+                ));
+                safe
+            }
+            "shl" | "ashr" => {
+                let masked = self.fresh();
+                self.line(format!("  {masked} = and {opnd} {r}, 63"));
+                masked
+            }
+            _ => r.to_string(),
         };
         let d = self.fresh();
         self.line(format!("  {d} = {instr} {opnd} {l}, {r}"));
diff --git a/selfhost/src/emit_ll.nova b/selfhost/src/emit_ll.nova
index ff4c311c..13652276 100644
--- a/selfhost/src/emit_ll.nova
+++ b/selfhost/src/emit_ll.nova
@@ -630,15 +630,20 @@ impl FnEmit {
                 _ => panic("handled as comparison above")
             }
         }
-        // `srem` is undefined for `MIN` by -1, whose remainder is 0, as it is
-        // by 1: a divisor of -1 becomes 1. MIR checked for zero, and for `/`
-        // for `MIN` by -1 too (6.7c0, ADR 0073).
+        // Two of LLVM's operations are undefined where Nova's have an answer
+        // (6.7c0, ADR 0073). `srem` for `MIN` by -1, whose remainder is 0, as
+        // it is by 1: a divisor of -1 becomes 1; MIR checked for zero, and
+        // for `/` for `MIN` by -1 too. `shl` and `ashr` past 63: Nova takes
+        // the amount modulo 64.
         let mut by = r
         if instr == "srem" {
             let minus = self.fresh()
             self.line("  ${minus} = icmp eq ${opnd} ${r}, -1")
             by = self.fresh()
             self.line("  ${by} = select i1 ${minus}, ${opnd} 1, ${opnd} ${r}")
+        } else if instr == "shl" || instr == "ashr" {
+            by = self.fresh()
+            self.line("  ${by} = and ${opnd} ${r}, 63")
         }
         let d = self.fresh()
         self.line("  ${d} = ${instr} ${opnd} ${l}, ${by}")
````

- [ ] **Step 4: Their greens.** Step 2's three calls, with the tags `t3-green`,
  `t3-green-sh` and `t3` and the figures `"4 0 0 3"`, `"2 0 0 1"` and `"126
  0"`. Expected: no name, each `ok`.
- [ ] **Step 5: The close:** `checks t3`; `S3 t3 "3041 1 9 121"`; `SH3 t3`;
  then

  ```sh
  commit t3 "fix: a shift's amount is taken modulo 64 in a release build" && same 93163c85
  ```

  Expected: each `ok`; ` 8 files changed, 177 insertions(+), 25
  deletions(-)`; nothing more. The replay printed each line as here,
  `450061be`: the builds 1 s and 18 s, `checks` 12 s, `S3` 5m20, `SH3` 3m26.

### Task 4: main returns nothing, and is not a constant (E0601)

**Files:** `t4-tests` (13 files, +269 -39): `crates/nova-cli/tests/doc_test.rs`
and `selfhost.rs` (the differential asks for the new message in a case), five
new cases `cases/mir/mir_e0601_*.nova` (a component, a constant, a future, a
`Result`, an `async` one with an `Int`), the units of
`crates/nova-doc/src/doctest.rs` and `crates/nova-playground/src/lib.rs`,
`crates/nova-driver/tests/analyze.rs` and `packages.rs`,
`crates/nova-mir/tests/lower_tests.rs`, and `selfhost/src/mir_tests.nova`.

`t4-code` (14 files, +182 -48):
- the check, `main_returns_a_value`, in `crates/nova-mir/src/mono.rs` (made
  public in `lib.rs`) and `selfhost/src/mono.nova`, with its three notes;
- `is_component` in `crates/nova-hir/src/lib.rs`,
  `crates/nova-typeck/src/check.rs` and `check/items.rs`, and in N's
  `hir.nova`, `splice.nova`, `typeck_body.nova` and `typeck_closure.nova`;
- the constant's renaming and the documentation examples' check
  (`doc_mains_that_return`) in `crates/nova-driver/src/lib.rs`, the renaming
  again in `crates/nova-playground/src/lib.rs`, a comment in `doctest.rs`,
  and the page `docs/errors/E0601.md`.

- [ ] **Step 1: The tests.** `patch_block t4-tests`, then `build t4-red`.
  Expected: eight ` M` and five `??`; `exit 0, 0 warnings`.

<!-- patch t4-tests -->
````diff
diff --git a/crates/nova-cli/tests/doc_test.rs b/crates/nova-cli/tests/doc_test.rs
index d4d79dac..1149e139 100644
--- a/crates/nova-cli/tests/doc_test.rs
+++ b/crates/nova-cli/tests/doc_test.rs
@@ -353,21 +353,35 @@ fn a_helper_that_asserts_breaks_neither_section() {
 }
 
 #[test]
-fn an_example_whose_main_returns_a_value_passes() {
-    // Spec §5.2: a block that declares `fn main` runs as a program would,
-    // whatever `main` returns.
+fn an_example_whose_main_returns_a_value_is_refused() {
+    // 6.7c0 spec §3.3: an example is a program, so its `main` returns
+    // nothing, and the error is at the example's own line. The second
+    // example, whose module is not the first root, is refused alike.
     let lib = "/// Twice `x`.\n///\n/// ```\n/// fn main() -> Int { 1 }\n/// ```\n\
-               pub fn twice(x: Int) -> Int { x * 2 }\n";
+               pub fn twice(x: Int) -> Int { x * 2 }\n\n\
+               /// Thrice `x`.\n///\n/// ```\n/// async fn main() -> Int { 1 }\n/// ```\n\
+               pub fn thrice(x: Int) -> Int { x * 3 }\n";
     let dir = package("main-value", &[("src/lib.nova", lib)]);
-    let a = nova_test(&dir, &["--doc"]).success();
+    let a = nova_test(&dir, &["--doc"]).failure();
+    assert_eq!(stdout(&a), "");
+    let err = stderr(&a);
     assert_eq!(
-        stdout(&a),
-        "running 1 doc test\n\
-         test calc::twice (src/lib.nova:3) ... ok\n\
-         \n\
-         test result: ok. 1 passed; 0 failed; 0 trapped; 1 total\n"
+        err.matches("error[E0601]: `main` cannot return a value")
+            .count(),
+        2,
+        "{err}"
+    );
+    for (place, line) in [
+        ("lib.nova:4:8", "4 │ /// fn main() -> Int { 1 }"),
+        ("lib.nova:11:14", "11 │ /// async fn main() -> Int { 1 }"),
+    ] {
+        assert!(err.contains(place), "{err}");
+        assert!(err.contains(line), "{err}");
+    }
+    assert!(
+        err.contains("could not compile due to 2 previous errors"),
+        "{err}"
     );
-    assert_eq!(stderr(&a), "");
 }
 
 #[test]
diff --git a/crates/nova-cli/tests/selfhost.rs b/crates/nova-cli/tests/selfhost.rs
index ed9cd3d5..d728b9d7 100644
--- a/crates/nova-cli/tests/selfhost.rs
+++ b/crates/nova-cli/tests/selfhost.rs
@@ -5865,15 +5865,17 @@ fn both_sides_refuse_the_mir_dumps_shapes_alike() {
 }
 
 /// The codes MIR gives natively from source (5.4, spec §7.3), each with
-/// its site's words, which the cases print: E0601 with no `main` and with
-/// one that is generic or takes parameters (`mono.rs`'s two), E0013 at the
+/// its site's words, which the cases print: E0601 with no `main`, with one
+/// that is generic or takes parameters and with one that returns a value
+/// (`mono.rs`'s three), E0013 at the
 /// bound check of monomorphization, E0075, E0078 at both of its limits and
 /// E0079. E0013's other site, an unresolvable trait call in lowering
 /// (`lower.rs`), is unreachable from source, as monomorphization's E0011
 /// is, and E0091 is the WASM target's (ADR 0057).
-const MIR_CODES: [(&str, &str); 7] = [
+const MIR_CODES: [(&str, &str); 8] = [
     ("E0601", "no `main` function found"),
     ("E0601", "`main` cannot be generic or take parameters"),
+    ("E0601", "`main` cannot return a value"),
     ("E0013", "is not satisfied when instantiating"),
     ("E0075", "is declared with conflicting signatures"),
     ("E0078", "the chain of bindings is more than"),
diff --git a/crates/nova-cli/tests/selfhost/cases/mir/mir_e0601_a_component_main.nova b/crates/nova-cli/tests/selfhost/cases/mir/mir_e0601_a_component_main.nova
new file mode 100644
index 00000000..1768b51c
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/mir/mir_e0601_a_component_main.nova
@@ -0,0 +1,8 @@
+import ui
+import ui::html::{div}
+
+component main() {
+    view {
+        div { text("a") }
+    }
+}
diff --git a/crates/nova-cli/tests/selfhost/cases/mir/mir_e0601_a_constant_main.nova b/crates/nova-cli/tests/selfhost/cases/mir/mir_e0601_a_constant_main.nova
new file mode 100644
index 00000000..0f325d63
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/mir/mir_e0601_a_constant_main.nova
@@ -0,0 +1 @@
+const main: Int = 3
diff --git a/crates/nova-cli/tests/selfhost/cases/mir/mir_e0601_a_main_that_returns_a_future.nova b/crates/nova-cli/tests/selfhost/cases/mir/mir_e0601_a_main_that_returns_a_future.nova
new file mode 100644
index 00000000..5fc06b1f
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/mir/mir_e0601_a_main_that_returns_a_future.nova
@@ -0,0 +1,7 @@
+async fn go() {
+    println("never")
+}
+
+fn main() -> Future<()> {
+    go()
+}
diff --git a/crates/nova-cli/tests/selfhost/cases/mir/mir_e0601_a_main_that_returns_a_result.nova b/crates/nova-cli/tests/selfhost/cases/mir/mir_e0601_a_main_that_returns_a_result.nova
new file mode 100644
index 00000000..f78687fd
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/mir/mir_e0601_a_main_that_returns_a_result.nova
@@ -0,0 +1,3 @@
+fn main() -> Result<(), String> {
+    Err("disk full")
+}
diff --git a/crates/nova-cli/tests/selfhost/cases/mir/mir_e0601_an_async_main_that_returns_an_int.nova b/crates/nova-cli/tests/selfhost/cases/mir/mir_e0601_an_async_main_that_returns_an_int.nova
new file mode 100644
index 00000000..d4c15fe9
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/mir/mir_e0601_an_async_main_that_returns_an_int.nova
@@ -0,0 +1,3 @@
+async fn main() -> Int {
+    1
+}
diff --git a/crates/nova-doc/src/doctest.rs b/crates/nova-doc/src/doctest.rs
index 945580cb..b3a0f2d5 100644
--- a/crates/nova-doc/src/doctest.rs
+++ b/crates/nova-doc/src/doctest.rs
@@ -544,36 +544,38 @@ mod tests {
     }
 
     #[test]
-    fn a_main_that_returns_a_value_runs_as_a_program_would() {
-        // Spec §5.2: the test calls `main` and drops what it returns, so a
-        // `main` that returns a value checks, as it does in a program.
-        for (block, call) in [
-            ("fn main() -> Int { 1 }", "let _ = main()"),
-            ("async fn main() -> Int { 1 }", "let _ = block_on(main())"),
-            ("fn main() {}", "let _ = main()"),
+    fn a_main_is_called_and_may_return_nothing_alone() {
+        // Spec §5.2: the test calls `main` and drops what it returns; as in
+        // a program, that is nothing, or E0601 (6.7c0 spec §3.3).
+        for (block, call, errors) in [
+            ("fn main() -> Int { 1 }", "let _ = main()", &["E0601"][..]),
+            (
+                "async fn main() -> Int { 1 }",
+                "let _ = block_on(main())",
+                &["E0601"],
+            ),
+            ("fn main() {}", "let _ = main()", &[]),
+            ("async fn main() {}", "let _ = block_on(main())", &[]),
         ] {
             let (text, _) = module(None, lines(&[block]));
-            let program = nova_driver::Program::doc_tests(
-                None,
-                vec![PathBuf::from("<doc tests>").join("doc0.nova")],
-            );
-            let options = nova_driver::Options {
-                tests: true,
-                ..nova_driver::Options::default()
-            };
-            let a = nova_driver::analyze_program(program, &Memory(text.clone()), &options)
-                .expect("the module reads");
-            let errors: Vec<&str> = a
-                .diagnostics
-                .iter()
-                .filter(|d| d.severity == nova_diagnostics::Severity::Error)
-                .map(|d| d.message.as_str())
-                .collect();
-            assert_eq!(errors, Vec::<&str>::new(), "{block}");
             assert_eq!(
                 text,
                 format!("{block}\n@test fn nova_doctest() {{ {call} }}\n")
             );
+            // One path a block: the test binary's directory is named by it.
+            let path = PathBuf::from("<doc tests>")
+                .join(format!("main{}", block.len()))
+                .join("doc0.nova");
+            let program = nova_driver::Program::doc_tests(None, vec![path]);
+            let seen = std::cell::RefCell::new(Vec::new());
+            let map = |_: &mut FileDb, d: &mut nova_diagnostics::Diagnostic| {
+                seen.borrow_mut().push(d.code.clone());
+                true
+            };
+            let built =
+                nova_driver::build_test_program_with(program, &Memory(text.clone()), Some(&map));
+            assert_eq!(seen.into_inner(), errors, "{block}");
+            assert_eq!(built.is_ok(), errors.is_empty(), "{block}");
         }
     }
 
diff --git a/crates/nova-driver/tests/analyze.rs b/crates/nova-driver/tests/analyze.rs
index 298af1b8..5625dc1a 100644
--- a/crates/nova-driver/tests/analyze.rs
+++ b/crates/nova-driver/tests/analyze.rs
@@ -126,6 +126,34 @@ fn mir_runs_on_a_clean_program_unless_module_only() {
     assert!(a.diagnostics.is_empty(), "{:?}", codes(&a));
 }
 
+/// A constant named `main` is not the program (6.7c0 spec §3.3): not the
+/// entry's own, whatever its type, nor an imported module's.
+#[test]
+fn a_constant_named_main_is_not_the_program() {
+    for (entry, other) in [
+        ("const main: Int = 3\n", ""),
+        ("const main: () = ()\n", ""),
+        ("import other\n", "const main: Int = 3\n"),
+        ("import other\n", "pub const main: () = ()\n"),
+    ] {
+        let files = mem(&[("c/main.nova", entry), ("c/other.nova", other)]);
+        let a = analyze(Path::new("c/main.nova"), &files, &Options::default()).unwrap();
+        let errors: Vec<&str> = a.diagnostics.iter().map(|d| d.message.as_str()).collect();
+        assert_eq!(
+            errors,
+            ["no `main` function found; `nova run` needs a `fn main()` entry point"],
+            "{entry:?} {other:?}"
+        );
+    }
+    // The entry's `fn main` is found past another module's constant.
+    let files = mem(&[
+        ("c/main.nova", "import other\nfn main() {}\n"),
+        ("c/other.nova", "const main: Int = 3\n"),
+    ]);
+    let a = analyze(Path::new("c/main.nova"), &files, &Options::default()).unwrap();
+    assert!(a.diagnostics.is_empty(), "{:?}", codes(&a));
+}
+
 const DOM_MAIN: &str =
     "import dom\n\nfn main() {\n    body().append_child(create_element(\"p\"))\n}\n";
 
diff --git a/crates/nova-driver/tests/packages.rs b/crates/nova-driver/tests/packages.rs
index 4e0e9800..57cd2ac9 100644
--- a/crates/nova-driver/tests/packages.rs
+++ b/crates/nova-driver/tests/packages.rs
@@ -4,7 +4,9 @@
 
 use std::path::{Path, PathBuf};
 
-use nova_driver::{analyze, analyze_program, Analysis, DiskSources, Options, Program, Roots};
+use nova_driver::{
+    analyze, analyze_program, build_test_program, Analysis, DiskSources, Options, Program, Roots,
+};
 use nova_pm::PackageId;
 
 /// A fresh, empty directory with a fixed name, so each run replaces the last.
@@ -364,6 +366,29 @@ fn an_entry_without_main_is_e0601_even_when_a_dependency_has_one() {
     assert_eq!(codes(&a), ["E0601"], "{}", messages(&a));
 }
 
+/// `nova test`'s program has a `main` of its own, so a package's `main`
+/// that returns a value refuses the program, not its tests (6.7c0 spec
+/// §3.3).
+#[test]
+fn a_main_that_returns_a_value_does_not_stop_the_packages_tests() {
+    let dir = fresh("main-value");
+    write(
+        &dir,
+        &[
+            ("nova.toml", manifest("app", "").as_str()),
+            (
+                "src/main.nova",
+                "fn main() -> Int { 1 }\n\n@test\nfn t() { assert(true, \"it runs\") }\n",
+            ),
+        ],
+    );
+    let a = check(Program::for_package(&dir, Roots::Program));
+    assert_eq!(codes(&a), ["E0601"], "{}", messages(&a));
+    let (_, tests) =
+        build_test_program(Program::for_package(&dir, Roots::Test)).expect("the tests build");
+    assert_eq!(tests.len(), 1);
+}
+
 #[test]
 fn a_dependencys_tests_are_stripped_and_the_roots_kept() {
     let dir = fresh("strip");
diff --git a/crates/nova-mir/tests/lower_tests.rs b/crates/nova-mir/tests/lower_tests.rs
index 1322308a..eee52037 100644
--- a/crates/nova-mir/tests/lower_tests.rs
+++ b/crates/nova-mir/tests/lower_tests.rs
@@ -2656,3 +2656,89 @@ fn a_float_division_is_not_checked() {
         "{mir:?}"
     );
 }
+
+/// `src`'s first MIR diagnostic, as `code: message | label | notes`; empty
+/// when it lowers.
+fn first_diagnostic(src: &str) -> String {
+    let file_id = FileId::DUMMY;
+    let (tokens, _) = lex(src, file_id);
+    let (ast, _) = parse(&tokens, file_id);
+    let resolved = resolve(&ast.expect("no AST"));
+    let checked = check(&resolved.file, &resolved.definitions);
+    assert!(checked.diagnostics.is_empty(), "{:?}", checked.diagnostics);
+    match lower_module(&checked.module) {
+        Ok(_) => String::new(),
+        Err(diags) => {
+            assert_eq!(diags.len(), 1, "{diags:?}");
+            let d = &diags[0];
+            let labels: Vec<String> = d
+                .labels
+                .iter()
+                .map(|l| format!("{}..{} {}", l.span.start, l.span.end, l.message))
+                .collect();
+            format!(
+                "{}: {} | {} | {}",
+                d.code,
+                d.message,
+                labels.join(", "),
+                d.notes.join(", ")
+            )
+        }
+    }
+}
+
+/// `main` returns nothing (6.7c0 spec §3.3): its return type, or the type
+/// in an `async fn main`'s `Future`, is `()`, or E0601 says how a program
+/// reports a failure, or runs a future; one note, never both.
+#[test]
+fn a_main_that_returns_a_value_is_e0601() {
+    let fails = "when `main` returns, the program has succeeded: to report a failure, \
+                 print it with `eprintln` and call `exit(1)`";
+    let future = "to run a future, write `async fn main()` and `.await` it there";
+    for (src, start, note) in [
+        (
+            "fn main() -> Result<(), String> { Err(\"disk full\") }",
+            3,
+            fails,
+        ),
+        ("fn main() -> Int { 1 }", 3, fails),
+        ("async fn main() -> Int { 1 }", 9, fails),
+        (
+            "fn main() -> Future<()> { go() }\nasync fn go() {}",
+            3,
+            future,
+        ),
+        (
+            "async fn main() -> Future<()> { go() }\nasync fn go() {}",
+            9,
+            fails,
+        ),
+    ] {
+        let end = start + 4;
+        assert_eq!(
+            first_diagnostic(src),
+            format!(
+                "E0601: `main` cannot return a value | \
+                 {start}..{end} invalid `main` signature | {note}"
+            ),
+            "{src}"
+        );
+    }
+    // A component returns a view, which it does not write: how to report a
+    // failure is no answer to it.
+    assert_eq!(
+        first_diagnostic(
+            "import ui\nimport ui::html::{div}\ncomponent main() { view { div { } } }"
+        ),
+        "E0601: `main` cannot return a value | 43..47 invalid `main` signature | a component is \
+         not a program: give it another name, and mount it from `fn main()`"
+    );
+    for src in [
+        "fn main() {}",
+        "fn main() -> () {}",
+        "async fn main() {}",
+        "async fn main() -> () {}",
+    ] {
+        assert_eq!(first_diagnostic(src), "", "{src}");
+    }
+}
diff --git a/crates/nova-playground/src/lib.rs b/crates/nova-playground/src/lib.rs
index ca34c7ac..ed060af4 100644
--- a/crates/nova-playground/src/lib.rs
+++ b/crates/nova-playground/src/lib.rs
@@ -418,4 +418,20 @@ mod tests {
         assert_eq!(errors, 1, "{text}");
         assert!(text.starts_with("error[E0601]: "), "{text}");
     }
+
+    /// `main` returns nothing, and is not a constant (6.7c0 spec §3.3).
+    #[test]
+    fn a_main_that_is_a_constant_or_returns_a_value_fails() {
+        for (source, words) in [
+            ("const main: Int = 3\n", "no `main` function found"),
+            ("fn main() -> Int { 1 }\n", "`main` cannot return a value"),
+        ] {
+            let (text, errors) = failed(source);
+            assert_eq!(errors, 1, "{text}");
+            assert!(
+                text.starts_with(&format!("error[E0601]: {words}")),
+                "{text}"
+            );
+        }
+    }
 }
diff --git a/selfhost/src/mir_tests.nova b/selfhost/src/mir_tests.nova
index e108e639..0f9faf2f 100644
--- a/selfhost/src/mir_tests.nova
+++ b/selfhost/src/mir_tests.nova
@@ -181,6 +181,41 @@ fn a_generic_function_instantiated_twice_keeps_its_own_nodes() {
     assert(program.function(0).unwrap().generics == 1, "still generic")
 }
 
+// The one diagnostic lowering `source` gives, an E0601, as `message |
+// notes`, its `main`s renamed first as the driver does; empty when it
+// lowers.
+fn main_error(source: String) -> String {
+    let c = check_bodies_of(source)
+    if !c.diagnostics.is_empty() { panic("a test source does not check") }
+    let program = full_module(c)
+    keep_the_entry_main(program, c.defs)
+    match lower_module_with(program, true) {
+        Ok(_) => ""
+        Err(diagnostics) => {
+            let d = diagnostics.at(0)
+            if diagnostics.len() != 1 || d.code != "E0601" { panic("not one E0601") }
+            "${d.message} | ${", ".join(d.notes.to_array())}"
+        }
+    }
+}
+
+@test
+fn a_main_returns_nothing_and_is_not_a_constant() {
+    let fails = "`main` cannot return a value | when `main` returns, the program has succeeded: to report a failure, print it with `eprintln` and call `exit(1)`"
+    assert_eq(main_error("fn main() -> Int { 1 }\n"), fails)
+    assert_eq(main_error("async fn main() -> Int { 1 }\n"), fails)
+    assert_eq(
+        main_error("async fn go() {}\nfn main() -> Future<()> { go() }\n"),
+        "`main` cannot return a value | to run a future, write `async fn main()` and `.await` it there",
+    )
+    assert_eq(
+        main_error("const main: Int = 3\n"),
+        "no `main` function found; `nova run` needs a `fn main()` entry point | ",
+    )
+    assert_eq(main_error("fn main() -> () {}\n"), "")
+    assert_eq(main_error("async fn main() {}\n"), "")
+}
+
 // --- std's functions spliced in ---
 
 // A std of one module, `$std.zz`, holding a function with a closure and
````

- [ ] **Step 2: Their reds.** Three calls:

  ```sh
  pick t4-red "10 6 0 27" --lib --test lower_tests --test analyze --test packages --test doc_test -- main
  pick t4-red-sh "0 2 0 1" --test selfhost -- --exact the_mir_dumps_agree_on_the_corpus_and_the_cases the_selfhost_tests_pass
  ntests t4-red "126 1"
  ```

  Expected: each `ok`, and every new test red, since E0601 is not yet given
  for a `main` that returns a value or is a constant:
  - `an_example_whose_main_returns_a_value_is_refused` (`doc_test`,
    "Unexpected success");
    `doctest::tests::a_main_is_called_and_may_return_nothing_alone`
    (nova-doc); `a_constant_named_main_is_not_the_program` (`analyze`);
    `a_main_that_returns_a_value_does_not_stop_the_packages_tests`
    (`packages`); `a_main_that_returns_a_value_is_e0601` (`lower_tests`);
    `tests::a_main_that_is_a_constant_or_returns_a_value_fails`
    (nova-playground, "not failed: Compiled");
  - `the_mir_dumps_agree_on_the_corpus_and_the_cases`, whose message
    says that E0601 with "cannot return a value" occurs in no case: both
    compilers took the five new cases alike, and the test asks that the
    message be seen;
  - `the_selfhost_tests_pass`, and N's own
    `a_main_returns_nothing_and_is_not_a_constant`.
- [ ] **Step 3: The code.** `patch_block t4-code`, then `build t4`.
  Expected: the 25 files; `exit 0, 0 warnings`.

<!-- patch t4-code -->
````diff
diff --git a/crates/nova-doc/src/doctest.rs b/crates/nova-doc/src/doctest.rs
index b3a0f2d5..31190d49 100644
--- a/crates/nova-doc/src/doctest.rs
+++ b/crates/nova-doc/src/doctest.rs
@@ -271,7 +271,8 @@ fn module(import: Option<&str>, lines: Vec<RunLine>) -> (String, Vec<Origin>) {
     match main {
         Some(is_async) => {
             out.extend(rest.map(|l| (l.text, l.origin)));
-            // What `main` returns is dropped, as a program drops it.
+            // `main` returns nothing: the driver refuses one that returns
+            // a value, as it refuses the program (6.7c0 spec §3.3).
             let call = if is_async {
                 "let _ = block_on(main())"
             } else {
diff --git a/crates/nova-driver/src/lib.rs b/crates/nova-driver/src/lib.rs
index ecaa37d9..16a05bf9 100644
--- a/crates/nova-driver/src/lib.rs
+++ b/crates/nova-driver/src/lib.rs
@@ -942,8 +942,8 @@ pub fn build_program_release(program: Program, output: &Path) -> Result<Outcome<
 /// source declares one, so it cannot be mistaken for the synthesized one.
 const SHADOWED_USER_MAIN_NAME: &str = "main.shadowed_by_nova_test";
 
-/// What every function called `main` outside the entry module is renamed
-/// to (spec
+/// What every function called `main` outside the entry module, and every
+/// constant named `main`, the entry's own too, is renamed to (spec
 /// `docs/superpowers/specs/2026-10-08-phase-3-3a-local-packages-design.md`
 /// §4.6): a name the lexer cannot produce, like
 /// [`SHADOWED_USER_MAIN_NAME`].
@@ -986,27 +986,52 @@ fn mir_options(runtime: Option<&nova_mir::RuntimeImpls>) -> nova_mir::Options<'_
 }
 
 /// Rename every `main` declared outside the entry module, `ModuleId(0)`,
-/// so that `nova_mir::lower_module`'s search by name finds the entry's own
-/// `main`, or reports E0601 (spec 3.3a §4.6). A call reaches its function
-/// by `DefId`, so the rename breaks no call.
+/// and every constant named `main`, the entry's too (6.7c0 spec §3.3), so
+/// that `nova_mir::lower_module`'s search by name finds the entry's own
+/// `fn main`, or reports E0601 (spec 3.3a §4.6). A call reaches its
+/// function by `DefId`, so the rename breaks no call.
 fn keep_the_entry_main(module: &mut hir::Module, definitions: &Definitions) {
     for function in &mut module.functions {
         if function.name != "main" {
             continue;
         }
         let def = definitions.defs().get(function.def_id.0 as usize);
-        if let Some(Def {
-            kind: DefKind::Fn { item_index },
-            ..
-        }) = def
-        {
-            if definitions.module_of(*item_index) != ModuleId(0) {
-                function.name = NOT_THE_ENTRY_MAIN.to_string();
-            }
+        let the_entrys = match def.map(|def| &def.kind) {
+            Some(DefKind::Fn { item_index }) => definitions.module_of(*item_index) == ModuleId(0),
+            Some(DefKind::Const { .. }) => false,
+            _ => true,
+        };
+        if !the_entrys {
+            function.name = NOT_THE_ENTRY_MAIN.to_string();
         }
     }
 }
 
+/// E0601 for each documentation example whose `main` returns a value: an
+/// example is a program (6.7c0 spec §3.3). Every example's `main`, so
+/// before [`keep_the_entry_main`] renames all but the first root's.
+fn doc_mains_that_return(
+    module: &hir::Module,
+    definitions: &Definitions,
+    modules: &[Loaded],
+) -> Vec<Diagnostic> {
+    let an_examples = |f: &hir::Function| match definitions.defs().get(f.def_id.0 as usize) {
+        Some(Def {
+            kind: DefKind::Fn { item_index },
+            ..
+        }) => modules
+            .get(definitions.module_of(*item_index).0 as usize)
+            .is_some_and(|m| m.doc),
+        _ => false,
+    };
+    module
+        .functions
+        .iter()
+        .filter(|f| f.name == "main" && an_examples(f))
+        .filter_map(nova_mir::main_returns_a_value)
+        .collect()
+}
+
 /// Name each test of a `tests/` file `<file stem>::<function>` (spec 3.3a
 /// §4.6). The synthesized `main` prints these names as its inventory, so
 /// `nova test` and the binary agree on them.
@@ -1312,6 +1337,7 @@ fn synthesize_test_main(main_id: DefId, tests: &[TestFn]) -> hir::Function {
         // dispatch code (a chain of `if sel == i { test_i() }`), never a
         // user-written `async fn` — so it is never async.
         is_async: false,
+        is_component: false,
         body: expr(
             hir::ExprKind::Block {
                 stmts,
@@ -1592,6 +1618,11 @@ impl<'a> FrontendContext<'a> {
             return Ok(None);
         }
         let mut module = checked.module;
+        let returning = doc_mains_that_return(&module, &resolved.definitions, &modules);
+        self.render(&returning);
+        if self.errors > 0 {
+            return Ok(None);
+        }
         keep_the_entry_main(&mut module, &resolved.definitions);
         if self.target == Target::Wasm {
             self.runtime = Some(runtime_impls(&module, &resolved.definitions));
diff --git a/crates/nova-hir/src/lib.rs b/crates/nova-hir/src/lib.rs
index 7f02becf..e5b59cea 100644
--- a/crates/nova-hir/src/lib.rs
+++ b/crates/nova-hir/src/lib.rs
@@ -1091,6 +1091,10 @@ pub struct Function {
     /// (`nova-mir/src/async_lower.rs`), not restated here, for the reason
     /// [`ExprKind::Await`]'s doc gives.
     pub is_async: bool,
+    /// Whether this function was declared with `component`, whose return
+    /// type, a view, is not written: a `main` that is one has words of its
+    /// own (E0601).
+    pub is_component: bool,
     /// The function's body.
     pub body: Expr,
     /// Where the function is in the source; a declared function's is its name's.
diff --git a/crates/nova-mir/src/lib.rs b/crates/nova-mir/src/lib.rs
index 490275b8..75a061d4 100644
--- a/crates/nova-mir/src/lib.rs
+++ b/crates/nova-mir/src/lib.rs
@@ -24,7 +24,7 @@ pub mod dump;
 mod lower;
 mod mono;
 
-pub use mono::{lower_module, lower_module_with, Options, RuntimeImpls};
+pub use mono::{lower_module, lower_module_with, main_returns_a_value, Options, RuntimeImpls};
 /// The operators of [`Stmt::Bin`], re-exported so a backend needs no
 /// dependency on `nova-hir` to name them.
 pub use nova_hir::{BinOp, ExternAbi};
diff --git a/crates/nova-mir/src/mono.rs b/crates/nova-mir/src/mono.rs
index 543686c0..2a9f930d 100644
--- a/crates/nova-mir/src/mono.rs
+++ b/crates/nova-mir/src/mono.rs
@@ -86,6 +86,35 @@ type JsRoot = (&'static str, DefId, String);
 /// roots, since only the shim calls them (spec 4.1 §6.3).
 const RT_EXPORTS: [(&str, &str); 1] = [("nova_alloc_leaf", "rt_alloc_leaf")];
 
+/// E0601 if `main` returns a value: what a program's `main` returned would
+/// be lost, a failure's `Err` with it (ADR 0073). What an `async fn main`
+/// returns is the type inside its `Future`. Public for the driver, which
+/// asks it of each documentation example's `main`.
+pub fn main_returns_a_value(main: &hir::Function) -> Option<Diagnostic> {
+    let (returned, note) = match &main.ret_ty {
+        ty if main.is_component => (ty, MAIN_MOUNTS),
+        Ty::Future(output) if main.is_async => (&**output, MAIN_FAILS),
+        Ty::Future(_) => (&main.ret_ty, MAIN_AWAITS),
+        ty => (ty, MAIN_FAILS),
+    };
+    (*returned != Ty::Unit).then(|| {
+        Diagnostic::error("E0601", "`main` cannot return a value")
+            .with_primary_label(main.span, "invalid `main` signature")
+            .with_note(note)
+    })
+}
+
+/// How a program reports a failure, which its `main` cannot return.
+const MAIN_FAILS: &str = "when `main` returns, the program has succeeded: to report a failure, \
+                          print it with `eprintln` and call `exit(1)`";
+
+/// How a program shows the component its `main` is.
+const MAIN_MOUNTS: &str = "a component is not a program: give it another name, and mount it \
+                           from `fn main()`";
+
+/// How a program runs the future its `main` returns.
+const MAIN_AWAITS: &str = "to run a future, write `async fn main()` and `.await` it there";
+
 /// Lower a typed HIR module to monomorphized MIR.
 ///
 /// Instances are discovered from `main` outward, so unreferenced functions
@@ -114,6 +143,10 @@ pub fn lower_module_with(
         );
         return Err(diagnostics);
     }
+    if let Some(value) = main_returns_a_value(main) {
+        diagnostics.push(value);
+        return Err(diagnostics);
+    }
 
     let entry = main.def_id;
     let main_span = main.span;
@@ -735,6 +768,7 @@ impl Specializer<'_> {
                 .collect(),
             ret_ty: self.ty(&func.ret_ty),
             is_async: func.is_async,
+            is_component: func.is_component,
             body: self.expr(&func.body),
             span: func.span,
         }
@@ -1002,6 +1036,7 @@ mod tests {
             }],
             ret_ty: Ty::Unit,
             is_async: false,
+            is_component: false,
             body,
             span: dummy_span(),
         };
@@ -1016,6 +1051,7 @@ mod tests {
             locals: Vec::new(),
             ret_ty: Ty::Unit,
             is_async: false,
+            is_component: false,
             body: expr(
                 K::Block {
                     stmts: vec![expr(
diff --git a/crates/nova-playground/src/lib.rs b/crates/nova-playground/src/lib.rs
index ed060af4..7f9266e1 100644
--- a/crates/nova-playground/src/lib.rs
+++ b/crates/nova-playground/src/lib.rs
@@ -285,8 +285,9 @@ fn register_std(db: &mut FileDb) -> Vec<FileId> {
         .collect()
 }
 
-/// What every function called `main` outside the entry module is renamed
-/// to: a name the lexer cannot produce. Copied verbatim from `nova-driver`'s
+/// What every function called `main` outside the entry module, and every
+/// constant named `main`, the entry's own too, is renamed to: a name the
+/// lexer cannot produce. Copied verbatim from `nova-driver`'s
 /// `NOT_THE_ENTRY_MAIN`.
 const NOT_THE_ENTRY_MAIN: &str = "main.not_the_entry";
 
@@ -321,23 +322,23 @@ fn mir_options(runtime: Option<&nova_mir::RuntimeImpls>) -> nova_mir::Options<'_
 }
 
 /// Rename every `main` declared outside the entry module, `ModuleId(0)`,
-/// so that MIR's search by name finds the entry's own `main`, or reports
-/// E0601. A call reaches its function by `DefId`, so the rename breaks no
-/// call. Copied verbatim from `nova-driver`'s `keep_the_entry_main`.
+/// and every constant named `main`, so that MIR's search by name finds the
+/// entry's own `fn main`, or reports E0601. A call reaches its function by
+/// `DefId`, so the rename breaks no call. Copied verbatim from
+/// `nova-driver`'s `keep_the_entry_main`.
 fn keep_the_entry_main(module: &mut nova_hir::Module, definitions: &Definitions) {
     for function in &mut module.functions {
         if function.name != "main" {
             continue;
         }
         let def = definitions.defs().get(function.def_id.0 as usize);
-        if let Some(Def {
-            kind: DefKind::Fn { item_index },
-            ..
-        }) = def
-        {
-            if definitions.module_of(*item_index) != ModuleId(0) {
-                function.name = NOT_THE_ENTRY_MAIN.to_string();
-            }
+        let the_entrys = match def.map(|def| &def.kind) {
+            Some(DefKind::Fn { item_index }) => definitions.module_of(*item_index) == ModuleId(0),
+            Some(DefKind::Const { .. }) => false,
+            _ => true,
+        };
+        if !the_entrys {
+            function.name = NOT_THE_ENTRY_MAIN.to_string();
         }
     }
 }
diff --git a/crates/nova-typeck/src/check.rs b/crates/nova-typeck/src/check.rs
index 78bcec13..f88316e9 100644
--- a/crates/nova-typeck/src/check.rs
+++ b/crates/nova-typeck/src/check.rs
@@ -3505,6 +3505,7 @@ impl<'a> Checker<'a> {
             locals: fcx.locals,
             ret_ty: sig.ret,
             is_async: f.is_async,
+            is_component: f.is_component,
             body,
             span: f.name.span,
         };
@@ -3582,6 +3583,7 @@ impl<'a> Checker<'a> {
             locals: fcx.locals,
             ret_ty: sig.ret,
             is_async: false,
+            is_component: false,
             body: value,
             span: value_ast.span,
         };
@@ -5766,6 +5768,7 @@ impl<'a> Checker<'a> {
             // Nova has no `async` closure syntax (see the reset in
             // `check_closure`), so a lifted closure body is never async.
             is_async: false,
+            is_component: false,
             body: lifted_body,
             span,
         };
@@ -5843,6 +5846,7 @@ impl<'a> Checker<'a> {
             // `.await` — irrespective of whether `target` itself is async
             // (then `ret` is already its `Future<_>`, forwarded unchanged).
             is_async: false,
+            is_component: false,
             body,
             span,
         };
diff --git a/crates/nova-typeck/src/check/items.rs b/crates/nova-typeck/src/check/items.rs
index b5bfdc82..d7c7bf37 100644
--- a/crates/nova-typeck/src/check/items.rs
+++ b/crates/nova-typeck/src/check/items.rs
@@ -326,6 +326,7 @@ impl Shift {
             locals,
             ret_ty,
             is_async: f.is_async,
+            is_component: f.is_component,
             body,
             span: f.span,
         }
diff --git a/docs/errors/E0601.md b/docs/errors/E0601.md
index 638bfbd2..b3d32ac0 100644
--- a/docs/errors/E0601.md
+++ b/docs/errors/E0601.md
@@ -1,22 +1,31 @@
 # E0601: A missing or invalid `main` function
 
-**Error.** A program has no `main` function, or its `main` is generic or
-takes parameters.
+**Error.** A program has no `main` function, or its `main` is generic,
+takes parameters or returns a value.
 
-A program starts at `fn main()`, which takes nothing. E0601 is given in
-two cases:
+A program starts at `fn main()`, which takes nothing and returns nothing.
+E0601 is given in three cases:
 
 - the program has no function named `main`: the name must be exactly
-  `main`, in lower case. This diagnostic has no source label, since
-  there is no place to point at;
+  `main`, in lower case, and a constant named `main` is not one. This
+  diagnostic has no source label, since there is no place to point at;
 - its `main` has generic parameters or parameters, which nothing could
   supply when the program starts; the error is labelled at `main`. A
   program reads its command line with `args()`, from std's `process`
-  module, instead.
+  module, instead;
+- its `main` returns a value, such as an `Int` or a `Result`, or is an
+  `async fn main` that does. When `main` returns, the program has
+  succeeded, so an `Err` it returned would be lost: to report a failure,
+  print it with `eprintln` and call `exit(1)`; in WebAssembly, which has
+  no `exit`, call `panic`. A `main` that is not `async` and returns a
+  `Future` would never run it: write `async fn main()`, and `.await` the
+  future there. A `component main()` returns a view, which nothing would
+  show: give the component another name, and mount it from `fn main()`.
 
 Only a program needs `main`: a loose `.nova` file, which `nova run` can
 run, or a package's `src/main.nova`. A library, a package with only
-`src/lib.nova`, has none. E0601 is found when `nova` prepares the
+`src/lib.nova`, has none. An example in a documentation comment that
+declares `main` is a program too. E0601 is found when `nova` prepares the
 program to run, after the other checks, so it is given only when the
 program has no other error.
 
diff --git a/selfhost/src/hir.nova b/selfhost/src/hir.nova
index b7440c9f..38b4b6c9 100644
--- a/selfhost/src/hir.nova
+++ b/selfhost/src/hir.nova
@@ -644,6 +644,7 @@ pub record HirFunction {
     pub locals: Vec<Local>,
     pub ret_ty: Ty,
     pub is_async: Bool,
+    pub is_component: Bool,
     pub body: HirExpr,
     pub span: FileSpan,
 }
diff --git a/selfhost/src/mono.nova b/selfhost/src/mono.nova
index 12df2f01..c6331d4e 100644
--- a/selfhost/src/mono.nova
+++ b/selfhost/src/mono.nova
@@ -67,6 +67,13 @@ pub fn lower_module_with(
         )
         return Err(diagnostics)
     }
+    match main_returns_a_value(main) {
+        Some(value) => {
+            diagnostics.push(value)
+            return Err(diagnostics)
+        }
+        None => ()
+    }
     let entry = main.def_id
     let mut functions: Vec<MirFunction> = Vec::new()
     let mut externs: Vec<ExternDecl> = Vec::new()
@@ -437,6 +444,7 @@ impl Specializer {
             locals: locals,
             ret_ty: ret_ty,
             is_async: func.is_async,
+            is_component: func.is_component,
             body: body,
             span: func.span,
         }
@@ -562,13 +570,47 @@ impl Specializer {
     }
 }
 
+/// E0601 if `main` returns a value: what a program's `main` returned would
+/// be lost, a failure's `Err` with it (ADR 0073). What an `async fn main`
+/// returns is the type inside its `Future`.
+fn main_returns_a_value(main: HirFunction) -> Option<Diagnostic> {
+    let fails = "when `main` returns, the program has succeeded: to report a failure, print it with `eprintln` and call `exit(1)`"
+    let (returned, note) = match main.ret_ty {
+        ty if main.is_component => (
+            ty,
+            "a component is not a program: give it another name, and mount it from `fn main()`",
+        )
+        TyFuture(output) => if main.is_async {
+            (output, fails)
+        } else {
+            (main.ret_ty, "to run a future, write `async fn main()` and `.await` it there")
+        }
+        ty => (ty, fails)
+    }
+    match returned {
+        TyUnit => None
+        _ => {
+            let mut d = error_at(
+                "E0601",
+                "`main` cannot return a value",
+                main.span.file,
+                main.span.span,
+                "invalid `main` signature",
+            )
+            d.add_note(note)
+            Some(d)
+        }
+    }
+}
+
 /// The name a `main` declared outside the entry module takes
 /// (`NOT_THE_ENTRY_MAIN`).
 pub const NOT_THE_ENTRY_MAIN: String = "main.not_the_entry"
 
-/// Rename every `main` declared outside the entry module, module 0, so
-/// that `lower_module_with`'s search by name finds the entry's own `main`
-/// or reports E0601 (the driver's `keep_the_entry_main`). A call reaches
+/// Rename every `main` declared outside the entry module, module 0, and
+/// every constant named `main`, the entry's too, so that
+/// `lower_module_with`'s search by name finds the entry's own `fn main` or
+/// reports E0601 (the driver's `keep_the_entry_main`). A call reaches
 /// its function by id, so the rename breaks no call. The renamed function
 /// is a new record, in the old one's place.
 pub fn keep_the_entry_main(mut program: HirModule, definitions: Definitions) {
@@ -576,16 +618,14 @@ pub fn keep_the_entry_main(mut program: HirModule, definitions: Definitions) {
         let f = program.functions.at(i)
         if f.name != "main" { continue }
         if f.def_id < 0 || f.def_id >= definitions.defs.len() { continue }
-        let item = match definitions.defs.at(f.def_id).kind {
-            DefKindFn(item) => item
-            _ => continue
-        }
-        let m = if item >= 0 && item < definitions.item_module.len() {
-            definitions.item_module.at(item)
-        } else {
-            0
+        let the_entrys = match definitions.defs.at(f.def_id).kind {
+            DefKindFn(item) => item < 0
+                || item >= definitions.item_module.len()
+                || definitions.item_module.at(item) == 0
+            DefKindConst(_) => false
+            _ => true
         }
-        if m != 0 {
+        if !the_entrys {
             program.functions.set(
                 i,
                 HirFunction {
@@ -599,6 +639,7 @@ pub fn keep_the_entry_main(mut program: HirModule, definitions: Definitions) {
                     locals: f.locals,
                     ret_ty: f.ret_ty,
                     is_async: f.is_async,
+                    is_component: f.is_component,
                     body: f.body,
                     span: f.span,
                 },
diff --git a/selfhost/src/splice.nova b/selfhost/src/splice.nova
index 52c7fc2d..032583fe 100644
--- a/selfhost/src/splice.nova
+++ b/selfhost/src/splice.nova
@@ -120,6 +120,7 @@ impl Shift {
             locals: locals,
             ret_ty: self.ty(f.ret_ty),
             is_async: f.is_async,
+            is_component: f.is_component,
             body: self.expr(f.body),
             span: f.span,
         }
diff --git a/selfhost/src/typeck_body.nova b/selfhost/src/typeck_body.nova
index 1b4b97eb..1fc682cf 100644
--- a/selfhost/src/typeck_body.nova
+++ b/selfhost/src/typeck_body.nova
@@ -317,6 +317,7 @@ impl Checker {
             locals: fcx.locals,
             ret_ty: ret,
             is_async: f.is_async,
+            is_component: f.is_component,
             body: body,
             span: FileSpan { file: self.cur_file, span: f.name.span },
         }
@@ -373,6 +374,7 @@ impl Checker {
             locals: fcx.locals,
             ret_ty: sig.ret,
             is_async: false,
+            is_component: false,
             body: value,
             span: FileSpan { file: self.cur_file, span: c.value.span },
         }
diff --git a/selfhost/src/typeck_closure.nova b/selfhost/src/typeck_closure.nova
index 9a469050..b80d0d2a 100644
--- a/selfhost/src/typeck_closure.nova
+++ b/selfhost/src/typeck_closure.nova
@@ -139,6 +139,7 @@ impl Checker {
             ret_ty: ret_ty,
             // A lifted closure's body is never async.
             is_async: false,
+            is_component: false,
             body: body,
             span: FileSpan { file: self.cur_file, span: span },
         }
@@ -189,6 +190,7 @@ impl Checker {
             ret_ty: ret,
             // A forwarding call, never a `.await`.
             is_async: false,
+            is_component: false,
             body: body,
             span: FileSpan { file: self.cur_file, span: span },
         }
````

- [ ] **Step 4: Their greens.** Step 2's three calls, with the tags `t4-green`,
  `t4-green-sh` and `t4` and the figures `"16 0 0 27"`, `"2 0 0 1"` and `"127
  0"`. Expected: no name, each `ok`.
- [ ] **Step 5: The close:** `checks t4`; `S3 t4 "3045 1 9 121"`; `SH3 t4`;
  then

  ```sh
  commit t4 "main returns nothing, and is not a constant (E0601)" && same 91f5dd9c
  ```

  Expected: each `ok`; ` 25 files changed, 451 insertions(+), 87
  deletions(-)`; nothing more. The replay printed each line as here,
  `d9b92ea3`: the builds 16 s and 25 s, `checks` 20 s, `S3` 5m40, `SH3` 3m29.

### Task 5: a name declared twice in one list is E0403

**Files:** `t5-tests` (14 files, +557 -5): the units of
`crates/nova-typeck/src/check.rs`, nine new cases
`cases/check/names_twice_*.nova`, `crates/nova-cli/tests/selfhost.rs` and
`selfhost/fuzz.rs` (E0403 among the codes the bodies must show, and two
more of the fuzzer's items), and N's
`typeck_tests.nova` and `typeck_pattern_tests.nova`.

`t5-code` (11 files, +242 -73): `check_duplicate_params` and
`name_used_twice` in `crates/nova-typeck/src/check.rs` and
`selfhost/src/typeck.nova`; the patterns' names in `check/patterns.rs` and
`typeck_pattern.nova`; their callers in N's `typeck_body.nova`,
`typeck_closure.nova`, `typeck_for.nova`, `typeck_traits.nova` and
`typeck_ty.nova`; the pages `docs/errors/E0403.md` and `README.md`.

- [ ] **Step 1: The tests.** `patch_block t5-tests`, then `build t5-red`.
  Expected: five ` M` and nine `??`; `exit 0, 0 warnings`.

<!-- patch t5-tests -->
````diff
diff --git a/crates/nova-cli/tests/selfhost.rs b/crates/nova-cli/tests/selfhost.rs
index d728b9d7..293901f4 100644
--- a/crates/nova-cli/tests/selfhost.rs
+++ b/crates/nova-cli/tests/selfhost.rs
@@ -69,7 +69,7 @@
 //! as S0 does: the same full dump on every input set above, the cases with
 //! both line endings too, the body fuzzer's inputs, and 45 programs nested
 //! 128 levels deep, or as deep as the parser takes them, which N checks on
-//! a 1 MB main thread; each of the type checker's 38 codes occurs, and N
+//! a 1 MB main thread; each of the type checker's 39 codes occurs, and N
 //! given a std whose items or bodies give a diagnostic checks std for each
 //! program.
 //!
@@ -4075,10 +4075,10 @@ const ITEM_CODES: [&str; 17] = [
 /// The type checker's body codes (spec 5.3 §4.4), beside the item codes
 /// ([`ITEM_CODES`]): each of the 39 occurs among the HIR dumps of the
 /// cases and the corpus.
-const BODY_CODES: [&str; 23] = [
+const BODY_CODES: [&str; 24] = [
     "E0011", "E0013", "E0014", "E0016", "E0020", "E0021", "E0022", "E0060", "E0080", "E0081",
     "E0086", "E0087", "E0094", "E0095", "E0096", "E0097", "E0098", "E0099", "E0100", "E0101",
-    "E0103", "E0104", "E0106",
+    "E0103", "E0104", "E0106", "E0403",
 ];
 
 /// The type checker's cases under `mode` (5.3a): `cases/check/` under
@@ -4480,7 +4480,7 @@ fn every_run_of_a_hir_dump_settles_e0004s_paths_on_windows() {
 /// most reach the type checker; every form the dump prints is listed,
 /// every listed form of the item part and of the functions occurs, and
 /// none of [`nova_driver::hir_dump::LATER_KINDS`]; std's parts each hold
-/// their functions and name no program's id; and each of the 38 codes
+/// their functions and name no program's id; and each of the 39 codes
 /// occurs, the item passes' E0092 only for the WASM target.
 #[test]
 fn the_hir_dumps_agree_on_std_the_corpus_and_the_cases() {
diff --git a/crates/nova-cli/tests/selfhost/cases/check/names_twice_before_other_errors.nova b/crates/nova-cli/tests/selfhost/cases/check/names_twice_before_other_errors.nova
new file mode 100644
index 00000000..9c567ca6
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/check/names_twice_before_other_errors.nova
@@ -0,0 +1,34 @@
+// Names are read before types: E0403 comes after the generic parameters'
+// and before the E0001 of the same declaration.
+record R<T, T> { a: Nope, a: Int, b: Gone }
+
+record S {}
+
+impl S {
+    fn m(self) {}
+
+    fn m<U, U>(self, a: Nope, a: U) -> Gone {}
+}
+
+trait T {
+    fn n<U, U>(self, a: Nope, a: U) -> Gone
+
+    async fn w(self, a: Nope, a: Int)
+}
+
+fn f<T, T>(a: Nope, a: T) -> Gone {}
+
+extern "C" {
+    fn labs(n: Nope, n: String) -> Int
+    fn nova_x(n: Int, n: Int)
+    fn generic<T>(n: Int, n: Int)
+}
+
+fn main() {
+    let g = |a: Nope, a: Gone| 1
+    let (x, x) = (1, 2, 3)
+    match (1, true) {
+        (y, 1) | (y, y) => println("${y}")
+        (Nome, Nome) => ()
+    }
+}
diff --git a/crates/nova-cli/tests/selfhost/cases/check/names_twice_closure_parameters.nova b/crates/nova-cli/tests/selfhost/cases/check/names_twice_closure_parameters.nova
new file mode 100644
index 00000000..f0136f18
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/check/names_twice_closure_parameters.nova
@@ -0,0 +1,12 @@
+// A closure's parameters, given at each name as it is bound.
+fn main() {
+    let f = |a: Int, a: Int, b: Int, a: Int| a + b
+    let g = |x, x| x
+    let h = |_, _| 3
+    // Two closures, and one inside the other, each with its own list.
+    let k = |a: Int| {
+        let inner = |a: Int, b: Int| a + b
+        inner(a, a)
+    }
+    println("${f(1, 2, 3, 4)}${g(1, 2)}${h(1, 2)}${k(1)}")
+}
diff --git a/crates/nova-cli/tests/selfhost/cases/check/names_twice_function_parameters.nova b/crates/nova-cli/tests/selfhost/cases/check/names_twice_function_parameters.nova
new file mode 100644
index 00000000..898a0390
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/check/names_twice_function_parameters.nova
@@ -0,0 +1,26 @@
+// A parameter's name twice in one list is E0403 at each later one, in a
+// function, a component and an `extern` function; `_` binds nothing.
+import ui
+import ui::html::{div}
+
+fn f(a: Int, a: Int, b: Int, a: Bool, b: Int) -> Int { b }
+
+fn g(_: Int, _: Int, _c: Int, _c: Int) -> Int { _c }
+
+fn not_a_method(self: Int, self: Int) -> Int { self }
+
+component Card(title: String, title: String) {
+    view {
+        div {
+            text(title)
+        }
+    }
+}
+
+extern "C" {
+    fn labs(n: Int, n: Int) -> Int
+}
+
+fn main() {
+    println("${f(1, 2, 3, true, 5)}${g(1, 2, 3, 4)}${not_a_method(1, 2)}")
+}
diff --git a/crates/nova-cli/tests/selfhost/cases/check/names_twice_impl_methods.nova b/crates/nova-cli/tests/selfhost/cases/check/names_twice_impl_methods.nova
new file mode 100644
index 00000000..871bf736
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/check/names_twice_impl_methods.nova
@@ -0,0 +1,34 @@
+// The methods of one `impl`, on the name alone: `fn a()` beside
+// `fn a(self)` would make `a` two things by how it is called.
+record R { v: Int }
+
+impl R {
+    fn a(self) -> Int { 1 }
+
+    fn a(self) -> Bool { true }
+
+    fn both() -> Int { 1 }
+
+    fn both(self) -> Int { 2 }
+
+    fn other(self) -> Int { self.a() }
+
+    fn other() -> Int { 3 }
+
+    fn a() {}
+}
+
+trait T {
+    fn m(self) -> Int
+}
+
+impl T for R {
+    fn m(self) -> Int { 1 }
+
+    fn m(self) -> Int { 2 }
+}
+
+fn main() {
+    let r = R { v: 1 }
+    println("${r.a()}${r.both()}${R::both()}${r.m()}${r.v}")
+}
diff --git a/crates/nova-cli/tests/selfhost/cases/check/names_twice_in_patterns_hide_nothing.nova b/crates/nova-cli/tests/selfhost/cases/check/names_twice_in_patterns_hide_nothing.nova
new file mode 100644
index 00000000..836af599
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/check/names_twice_in_patterns_hide_nothing.nova
@@ -0,0 +1,34 @@
+// A name twice in a pattern is E0403 beside what the `match`, the `let` and
+// the `for` say of the pattern: not every value covered, a pattern that may
+// not match, and an arm that nothing reaches.
+
+type S = | V(Int, Int) | W
+
+type O = | One(Int, Int) | Two
+
+fn f(s: S) -> Int {
+    match s {
+        V(a, a) => a
+    }
+}
+
+fn g(o: O) { let One(a, a) = o }
+
+fn h(o: O) { for One(a, a) in [o] {} }
+
+fn i(s: S) -> Int {
+    match s {
+        _ => 1
+        V(a, a) => a
+    }
+}
+
+fn j(s: S) -> Int {
+    match s {
+        W => 0
+        W => 1
+        V(a, (a | a)) => a
+    }
+}
+
+fn main() {}
diff --git a/crates/nova-cli/tests/selfhost/cases/check/names_twice_method_parameters.nova b/crates/nova-cli/tests/selfhost/cases/check/names_twice_method_parameters.nova
new file mode 100644
index 00000000..c3c17909
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/check/names_twice_method_parameters.nova
@@ -0,0 +1,30 @@
+// The parameters of an `impl`'s methods and associated functions, and of a
+// trait's, required and provided.
+record R { v: Int }
+
+impl R {
+    fn new(v: Int, v: Int) -> R { R { v: v } }
+
+    fn add(self, a: Int, a: Int) -> Int { self.v + a }
+
+    fn right(self, _: Int, _: Int) -> Int { self.v }
+}
+
+trait T {
+    fn required(self, a: Int, b: Int, a: Int) -> Int
+
+    fn provided(self, a: Int, a: Int) -> Int { a }
+
+    fn made(a: Int, a: Int) -> Int
+}
+
+impl T for R {
+    fn required(self, a: Int, b: Int, b: Int) -> Int { a + b }
+
+    fn made(b: Int, b: Int) -> Int { b }
+}
+
+fn main() {
+    let r = R::new(1, 2)
+    println("${r.add(1, 2)}${r.right(1, 2)}${r.required(1, 2, 3)}${r.provided(1, 2)}")
+}
diff --git a/crates/nova-cli/tests/selfhost/cases/check/names_twice_pattern_bindings.nova b/crates/nova-cli/tests/selfhost/cases/check/names_twice_pattern_bindings.nova
new file mode 100644
index 00000000..7a208cf7
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/check/names_twice_pattern_bindings.nova
@@ -0,0 +1,29 @@
+// A name bound twice in one pattern: in a tuple, a variant, nested, in a
+// `let`, a `for` and an arm, once in each alternative it repeats in, and
+// after an or-pattern, whose first alternative's names stay bound.
+fn main() {
+    let (a, a) = (1, 2)
+    let (b, (b, b)) = (1, (2, 3))
+    let mut (c, c) = (1, 2)
+    for (d, d) in [(1, 2)] { println("${d}") }
+    match Some((1, 2)) {
+        Some((e, e)) => println("${e}")
+        None => ()
+    }
+    match (1, 2) {
+        (g, g) | (g, g) => println("${g}")
+    }
+    match ((1, 2), 3) {
+        ((h, 1) | (1, h), h) => println("${h}")
+        _ => ()
+    }
+    match (3, (1, 2)) {
+        (i, (i, 1) | (1, i)) => println("${i}")
+        _ => ()
+    }
+    match ((1, 2), (3, 4)) {
+        ((j, 1) | (1, j), (j, 3) | (3, j)) => println("${j}")
+        _ => ()
+    }
+    println("${a}${b}${c}")
+}
diff --git a/crates/nova-cli/tests/selfhost/cases/check/names_twice_record_fields.nova b/crates/nova-cli/tests/selfhost/cases/check/names_twice_record_fields.nova
new file mode 100644
index 00000000..61c159b1
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/check/names_twice_record_fields.nova
@@ -0,0 +1,14 @@
+// A record's fields: each later one is E0403. `_` is a field's name like
+// any other.
+record R { a: Int, b: Int, a: Bool, a: Int, b: Int }
+
+record U { _: Int, _: Int }
+
+record Pair<T> { left: T, right: T }
+
+fn main() {
+    let r = R { a: 1, b: 2 }
+    let u = U { _: 1 }
+    let p = Pair { left: r.a, right: r.b }
+    println("${p.left}${p.right}${u._}")
+}
diff --git a/crates/nova-cli/tests/selfhost/cases/check/names_twice_that_are_right.nova b/crates/nova-cli/tests/selfhost/cases/check/names_twice_that_are_right.nova
new file mode 100644
index 00000000..d5c97afc
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/check/names_twice_that_are_right.nova
@@ -0,0 +1,50 @@
+// What may be written twice: `_`, a name in each alternative, in two
+// patterns, in two lists, a pattern that shadows, a field and a method of
+// one name, and variants, which bind nothing.
+record R { a: Int }
+
+impl R {
+    fn a(self, b: Int) -> Int { self.a + b }
+
+    fn new(a: Int) -> R { R { a: a } }
+}
+
+record S { a: Int }
+
+impl S {
+    fn a(self, b: Int) -> Int { self.a + b }
+}
+
+trait T {
+    fn m(self, _: Int, _: Int) -> Int { 1 }
+}
+
+impl T for R {}
+
+fn f(_: Int, _: Int, _: Int) -> Int { 1 }
+
+fn shadow(a: Int) -> Int {
+    let g = |a: Int| a
+    let (a, b) = (g(a), a)
+    let (b, a) = (a, b)
+    a + b
+}
+
+fn main() {
+    let (_, _) = (1, 2)
+    match (1, 2) {
+        (a, 1) | (1, a) => println("${a}")
+        (a, _) => println("${a}")
+    }
+    match ((1, 2), 3) {
+        ((a, 1) | (1, a), b) => println("${a}${b}")
+        ((_, _), a) => println("${a}")
+    }
+    let p: (Option<Int>, Option<Int>) = (None, None)
+    match p {
+        (None, None) => println("none")
+        (Some(a), None) | (None, Some(a)) => println("${a}")
+        (Some(a), Some(b)) => println("${a}${b}")
+    }
+    println("${R::new(1).a(2)}${S { a: 1 }.a(2)}${R::new(1).m(1, 2)}${f(1, 2, 3)}${shadow(4)}")
+}
diff --git a/crates/nova-cli/tests/selfhost/fuzz.rs b/crates/nova-cli/tests/selfhost/fuzz.rs
index 32450804..6a11dd9a 100644
--- a/crates/nova-cli/tests/selfhost/fuzz.rs
+++ b/crates/nova-cli/tests/selfhost/fuzz.rs
@@ -1058,7 +1058,7 @@ const TYPE_REPLACEMENTS: [&str; 10] = [
 /// Items [`type_mutate`] appends, `{n}` replaced by a number of the
 /// input's own so that no name repeats, each aimed at an item code: the
 /// code it gives, then the text; `{chain}` is [`binding_chain`]'s.
-pub const TYPE_ITEMS: [(&str, &str); 24] = [
+pub const TYPE_ITEMS: [(&str, &str); 26] = [
     ("E0001", "fn fz_missing{n}(x: FzNowhere{n}) {}"),
     ("E0001", "impl FzNoTrait{n} for Int {}"),
     ("E0001", "fn fz_bound{n}<T: FzNoBound{n}>(x: T) {}"),
@@ -1076,6 +1076,8 @@ pub const TYPE_ITEMS: [(&str, &str); 24] = [
     ("E0077", "trait FzCyc{n} {\n    type A\n    type B\n}\nrecord FzY{n} {}\nimpl FzCyc{n} for FzY{n} {\n    type A = Self::B\n    type B = Self::A\n}"),
     ("E0078", "{chain}"),
     ("E0403", "record FzDup{n}<T, T> { t: T }"),
+    ("E0403", "record FzField{n} { a: Int, a: Bool }"),
+    ("E0403", "fn fz_param{n}(a: Int, a: Bool) {}"),
     ("E0403", "trait FzBind{n} {\n    type Item\n}\nimpl FzBind{n} for Bool {\n    type Item = Int\n    type Item = Int\n}"),
     ("E0105", "trait FzLast{n} {\n    fn last(self) -> Int\n}\nimpl<T> FzLast{n} for Vec<T> {\n    fn last(self) -> Int { 0 }\n}"),
     ("E0010", "impl (Int, Bool) {}"),
diff --git a/crates/nova-typeck/src/check.rs b/crates/nova-typeck/src/check.rs
index f88316e9..5e6c8d32 100644
--- a/crates/nova-typeck/src/check.rs
+++ b/crates/nova-typeck/src/check.rs
@@ -9998,6 +9998,231 @@ mod tests {
         assert!(error_codes(&r).contains(&"E0403"), "{:?}", r.diagnostics);
     }
 
+    /// Each error of `src`, in order: its code, its words, and the text of
+    /// `src` its label is at, with where that text starts.
+    fn errors_at(src: &str) -> Vec<(String, String, String, usize)> {
+        check_src(src)
+            .diagnostics
+            .iter()
+            .filter(|d| d.severity == nova_diagnostics::Severity::Error)
+            .map(|d| {
+                let span = d.labels[0].span;
+                let (start, end) = (span.start as usize, span.end as usize);
+                assert_eq!(d.labels.len(), 1, "{d:?}");
+                assert!(d.code != "E0403" || d.notes.is_empty(), "{d:?}");
+                let at = src[start..end].to_string();
+                (d.code.clone(), d.message.clone(), at, start)
+            })
+            .collect()
+    }
+
+    /// `src`, whose names marked `«…»` are each E0403 with these words, and
+    /// which has no other error.
+    #[track_caller]
+    fn assert_names_twice(marked: &str, words: &str) {
+        let mut src = String::new();
+        let mut want = Vec::new();
+        let mut rest = marked;
+        while let Some((before, after)) = rest.split_once('«') {
+            let (name, after) = after.split_once('»').expect("a closed mark");
+            src.push_str(before);
+            let message = words.replace("{}", name);
+            want.push(("E0403".to_string(), message, name.to_string(), src.len()));
+            src.push_str(name);
+            rest = after;
+        }
+        src.push_str(rest);
+        assert_eq!(errors_at(&src), want, "{src}");
+    }
+
+    #[test]
+    fn a_parameter_declared_twice_is_e0403() {
+        let of = |owner: &str| {
+            format!("the name `{{}}` is already used for a parameter of this {owner}")
+        };
+        let main = "\nfn main() {}";
+        for (text, owner) in [
+            ("fn f(a: Int, «a»: Int) -> Int { a }", "function"),
+            // One error for each later name, each at its own.
+            (
+                "fn f(a: Int, «a»: Int, b: Int, «a»: Bool, «b»: Int) {}",
+                "function",
+            ),
+            ("fn f(_a: Int, «_a»: Int) {}", "function"),
+            // Outside a method `self` is a name like any other.
+            ("fn f(self: Int, «self»: Int) {}", "function"),
+            (
+                "record R {}\nimpl R { fn m(self, a: Int, «a»: Int) {} }",
+                "method",
+            ),
+            (
+                "record R {}\nimpl R { fn new(a: Int, «a»: Int) -> R { R {} } }",
+                "method",
+            ),
+            ("trait T { fn m(self, a: Int, «a»: Int) }", "method"),
+            ("trait T { fn m(self, a: Int, «a»: Int) {} }", "method"),
+            (
+                "extern \"C\" { fn labs(a: Int, «a»: Int) -> Int }",
+                "function",
+            ),
+        ] {
+            assert_names_twice(&format!("{text}{main}"), &of(owner));
+        }
+        assert_names_twice(
+            "fn main() { let f = |a: Int, «a»: Int, «a»: Int| a\n println(\"${f(1, 2, 3)}\") }",
+            &of("closure"),
+        );
+    }
+
+    #[test]
+    fn a_components_parameter_declared_twice_is_e0403() {
+        assert_names_twice(
+            "import ui\nimport ui::html::{div}\n\
+             component C(a: Int, «a»: Int) { view { div { text(\"${a}\") } } }\nfn main() {}",
+            "the name `{}` is already used for a parameter of this component",
+        );
+    }
+
+    #[test]
+    fn a_field_declared_twice_is_e0403() {
+        assert_names_twice(
+            "record R { a: Int, b: Int, «a»: Bool, «a»: Int }\n\
+             fn main() { let r = R { a: 1, b: 2 }\n println(\"${r.a}\") }",
+            "the name `{}` is already used for a field of this record",
+        );
+        // `_` names a field, which `r._` reads.
+        assert_names_twice(
+            "record R { _: Int, «_»: Int }\nfn main() { println(\"${R { _: 1 }._}\") }",
+            "the name `{}` is already used for a field of this record",
+        );
+    }
+
+    #[test]
+    fn a_method_declared_twice_in_one_impl_is_e0403() {
+        let words = "the name `{}` is already used for a method of this impl";
+        for text in [
+            "record R {}\nimpl R { fn a(self) {}\n fn «a»(self) {}\n fn «a»(self) {} }",
+            // `R::a()` and `r.a()` would be two things by how they are called.
+            "record R {}\nimpl R { fn a() -> Int { 1 }\n fn «a»(self) -> Int { 2 } }",
+            "record R {}\nimpl R { fn a(self) -> Int { 1 }\n fn «a»() -> Int { 2 } }",
+            "trait T { fn a(self) }\nrecord R {}\n\
+             impl T for R { fn a(self) {}\n fn «a»(self) {} }",
+        ] {
+            assert_names_twice(&format!("{text}\nfn main() {{}}"), words);
+        }
+    }
+
+    #[test]
+    fn a_name_bound_twice_in_one_pattern_is_e0403() {
+        let words = "the name `{}` is already bound in this pattern";
+        for body in [
+            "let (a, «a») = (1, 2)\n println(\"${a}\")",
+            "let (a, («a», «a»)) = (1, (2, 3))\n println(\"${a}\")",
+            "for (a, «a») in [(1, 2)] { println(\"${a}\") }",
+            "match (1, 2) { (a, «a») => println(\"${a}\") }",
+            "match Some((1, 2)) { Some((a, «a»)) => println(\"${a}\")\n None => () }",
+            // Once an alternative, and once after the or-pattern.
+            "match (1, 2) { (a, «a») | (a, «a») => println(\"${a}\") }",
+            "match ((1, 2), 3) { ((a, 1) | (1, a), «a») => println(\"${a}\")\n _ => () }",
+            "match (3, (1, 2)) { (a, («a», 1) | (1, «a»)) => println(\"${a}\")\n _ => () }",
+            "let (_a, «_a») = (1, 2)",
+        ] {
+            assert_names_twice(&format!("fn main() {{ {body} }}"), words);
+        }
+    }
+
+    /// The pattern is kept whole, so a name twice in it hides none of what
+    /// the `match`, the `let` and the `for` say of it (6.7c0 spec §3.4).
+    #[test]
+    fn a_name_twice_in_a_pattern_hides_no_other_error() {
+        let codes = |x: &str| -> Vec<(String, String)> {
+            let src = format!(
+                "type S = | V(Int, Int) | W\n\
+                 fn f(s: S) -> Int {{ match s {{ V(a, {x}) => a }} }}\n\
+                 fn g(s: S) {{ let V(a, {x}) = s }}\n\
+                 fn h(s: S) {{ for V(a, {x}) in [s] {{}} }}\n\
+                 fn i(s: S) -> Int {{ match s {{ _ => 1\n V(a, {x}) => a }} }}\nfn main() {{}}"
+            );
+            check_src(&src)
+                .diagnostics
+                .iter()
+                .map(|d| (d.code.clone(), d.message.clone()))
+                .collect()
+        };
+        let mut twice = codes("a");
+        let all = twice.len();
+        twice.retain(|(code, _)| code != "E0403");
+        assert_eq!(all - twice.len(), 4);
+        assert_eq!(twice, codes("b"));
+        let found: Vec<&str> = twice.iter().map(|(code, _)| code.as_str()).collect();
+        assert_eq!(found, ["E0020", "E0022", "E0022", "E0021"]);
+    }
+
+    #[test]
+    fn a_name_that_may_be_written_twice_is_accepted() {
+        for text in [
+            "fn f(_: Int, _: Int) {}\nfn main() { f(1, 2) }",
+            "trait T { fn m(self, _: Int, _: Int) }\nfn main() {}",
+            "fn main() { let (_, _) = (1, 2)\n let f = |_: Int, _: Int| 3\n println(\"${f(1, 2)}\") }",
+            // Every alternative binds the same names.
+            "fn main() { match (1, 2) { (a, 1) | (1, a) => println(\"${a}\")\n _ => () } }",
+            // Two patterns, and a pattern that shadows an outer name.
+            "fn main() { let (a, b) = (1, 2)\n let (b, a) = (a, b)\n println(\"${a}${b}\") }",
+            "fn main() { match (1, 2) { (a, 1) => println(\"${a}\")\n (a, b) => println(\"${a}${b}\") } }",
+            "fn f(a: Int) -> Int { let g = |a: Int| a\n g(a) }\nfn main() { println(\"${f(1)}\") }",
+            // A field and a method of one name; one name in two lists.
+            "record R { a: Int }\nimpl R { fn a(self, b: Int) -> Int { self.a + b } }\n\
+             record S { a: Int }\nimpl S { fn a(self, b: Int) -> Int { self.a + b } }\n\
+             fn main() { println(\"${R { a: 1 }.a(2)}${S { a: 1 }.a(2)}\") }",
+            // Variants, which bind nothing.
+            "fn main() { let p: (Option<Int>, Option<Int>) = (None, None)\n \
+             match p { (None, None) => println(\"n\")\n _ => () } }",
+        ] {
+            assert_eq!(errors_at(text), [], "{text}");
+        }
+    }
+
+    /// The names are read before any type is (6.7c0 spec §3.4), after the
+    /// generic parameters, and the checker goes on as if the first field and
+    /// the last parameter were alone.
+    #[test]
+    fn a_name_twice_comes_before_its_declarations_other_errors() {
+        let codes = |src: &str| -> Vec<String> {
+            errors_at(src)
+                .into_iter()
+                .map(|(c, m, _, _)| format!("{c} {m}"))
+                .collect()
+        };
+        assert_eq!(
+            codes("fn f<T, T>(a: Nope, a: T) {}\nfn main() {}"),
+            [
+                "E0403 the name `T` is already used for a generic parameter of this function",
+                "E0403 the name `a` is already used for a parameter of this function",
+                "E0001 cannot find type `Nope`",
+            ]
+        );
+        assert_eq!(
+            codes("record R<T, T> { a: Nope, a: Int }\nfn main() {}"),
+            [
+                "E0403 the name `T` is already used for a generic parameter of this type",
+                "E0403 the name `a` is already used for a field of this record",
+                "E0001 cannot find type `Nope`",
+            ]
+        );
+        assert_eq!(
+            codes(
+                "record R {}\nimpl R { fn m(self) {}\n fn m<T, T>(self, a: Nope, a: T) {} }\n\
+                 fn main() {}"
+            ),
+            [
+                "E0403 the name `m` is already used for a method of this impl",
+                "E0403 the name `T` is already used for a generic parameter of this method",
+                "E0403 the name `a` is already used for a parameter of this method",
+                "E0001 cannot find type `Nope`",
+            ]
+        );
+    }
+
     #[test]
     fn distinct_generics_are_accepted() {
         // Guard: distinct names on a function must not trip the duplicate check.
diff --git a/selfhost/src/typeck_pattern_tests.nova b/selfhost/src/typeck_pattern_tests.nova
index f8b54d05..a4e09def 100644
--- a/selfhost/src/typeck_pattern_tests.nova
+++ b/selfhost/src/typeck_pattern_tests.nova
@@ -335,6 +335,37 @@ fn alternatives_bind_the_same_names_and_a_range_is_not_empty() {
     assert(m == "", m)
 }
 
+@test
+fn a_name_bound_twice_in_one_pattern_is_e0403_once_an_alternative() {
+    let c = check_bodies_of(
+        "fn f(p: (Int, Int), q: ((Int, Int), Int)) -> Int {\n    let (a, a) = p\n    let (_, _) = p\n    let g = |b: Int, b: Int, _: Int, _: Int| b\n    match p {\n        (c, 1) | (1, c) => c\n        (d, d) | (d, d) => d\n    } + match q {\n        ((e, 1) | (1, e), e) => e\n        ((a, _), _) => a\n    }\n}\n",
+    )
+    let bound = "is already bound in this pattern"
+    let m = mismatch(
+        c,
+        [
+            "E0403 the name `a` ${bound} 63..64 here",
+            "E0403 the name `b` is already used for a parameter of this closure 110..111 here",
+            "E0403 the name `d` ${bound} 191..192 here",
+            "E0403 the name `d` ${bound} 200..201 here",
+            "E0021 unreachable alternative 196..202 this alternative is never reached",
+            "  note: an earlier arm, or an earlier alternative of this or-pattern, already matches every value this one would",
+            "E0403 the name `e` ${bound} 252..253 here",
+        ],
+    )
+    assert(m == "", m)
+}
+
+@test
+fn a_name_twice_in_a_pattern_hides_no_other_error() {
+    let c = check_bodies_of(
+        "type S = | V(Int, Int) | W\nfn f(s: S) -> Int { match s { V(a, a) => a } }\nfn g(s: S) { let V(a, a) = s }\nfn h(s: S) { for V(a, a) in [s] {} }\nfn i(s: S) -> Int { match s { _ => 1\n V(a, a) => a } }\n",
+    )
+    let mut codes = StringBuilder::new()
+    for d in c.diagnostics.iter() { codes.push("${d.code} ") }
+    assert_eq(codes.to_string(), "E0403 E0020 E0403 E0022 E0403 E0022 E0403 E0021 ")
+}
+
 @test
 fn a_string_column_needs_a_catch_all() {
     let c = check_bodies_of(
diff --git a/selfhost/src/typeck_tests.nova b/selfhost/src/typeck_tests.nova
index 090e6060..0c8e354a 100644
--- a/selfhost/src/typeck_tests.nova
+++ b/selfhost/src/typeck_tests.nova
@@ -190,6 +190,37 @@ fn generic_parameters_named_self_or_twice_are_reported_by_pass() {
     assert_eq(c.diagnostics.at(0).labels.at(0).span.start, 51)
 }
 
+@test
+fn a_name_twice_in_one_declaration_is_e0403_at_each_later_one() {
+    // Every list's own words, each error before its declaration's types
+    // are read; `_` binds nothing, so parameters may repeat it.
+    let c = check_sources(
+        [
+            (
+                "main",
+                "record R { a: Int, a: Nope }\nimpl R {\n    fn m(self, x: Int, x: Int) {}\n    fn m() {}\n}\ntrait T { fn n(self, y: Int, y: Int) }\nfn f(z: Nope, z: Int, z: Int, _: Int, _: Int) {}\nextern \"C\" { fn labs(n: Int, n: Int) -> Int }\nfn main() {}\n",
+            ),
+        ],
+    )
+    assert_eq(
+        messages(c),
+        lines(
+            [
+                "E0403 the name `a` is already used for a field of this record",
+                "E0001 cannot find type `Nope`",
+                "E0403 the name `y` is already used for a parameter of this method",
+                "E0403 the name `x` is already used for a parameter of this method",
+                "E0403 the name `m` is already used for a method of this impl",
+                "E0403 the name `z` is already used for a parameter of this function",
+                "E0403 the name `z` is already used for a parameter of this function",
+                "E0001 cannot find type `Nope`",
+                "E0403 the name `n` is already used for a parameter of this function",
+            ],
+        ),
+    )
+    assert_eq(c.diagnostics.at(0).labels.at(0).span.start, 19)
+}
+
 @test
 fn a_types_arguments_are_counted() {
     let c = check_sources(
````

- [ ] **Step 2: Their reds.** Three calls:

  ```sh
  pick t5-red "7 7 0 22" --lib -- twice
  pick t5-red-sh "1 1 0 1" --test selfhost -- --exact the_hir_dumps_agree_on_the_cases_with_windows_line_endings the_selfhost_tests_pass
  ntests t5-red "127 3"
  ```

  Expected: each `ok`, and, since E0403 is given only for a
  generic parameter declared twice as yet:
  - seven units of `check::tests::`: `a_parameter_declared_twice_is_e0403`,
    `a_components_parameter_declared_twice_is_e0403`,
    `a_field_declared_twice_is_e0403`,
    `a_method_declared_twice_in_one_impl_is_e0403`,
    `a_name_bound_twice_in_one_pattern_is_e0403`,
    `a_name_twice_in_a_pattern_hides_no_other_error` and
    `a_name_twice_comes_before_its_declarations_other_errors`;
  - `the_selfhost_tests_pass`, and three of N's own:
    `a_name_bound_twice_in_one_pattern_is_e0403_once_an_alternative`,
    `a_name_twice_in_a_pattern_hides_no_other_error` and
    `a_name_twice_in_one_declaration_is_e0403_at_each_later_one`.

  Green before the code: `a_name_that_may_be_written_twice_is_accepted`,
  which guards what stays right, and the HIR differential over the nine new
  cases, since both compilers took such a program alike.
- [ ] **Step 3: The code.** `patch_block t5-code`, then `build t5`.
  Expected: the 24 files; `exit 0, 0 warnings`.

<!-- patch t5-code -->
````diff
diff --git a/crates/nova-typeck/src/check.rs b/crates/nova-typeck/src/check.rs
index 5e6c8d32..16fd3507 100644
--- a/crates/nova-typeck/src/check.rs
+++ b/crates/nova-typeck/src/check.rs
@@ -469,23 +469,48 @@ impl<'a> Checker<'a> {
     }
 
     fn check_duplicate_generics(&mut self, generics: &[ast::TypeParam], owner: &str) {
+        self.check_duplicate_names(
+            generics.iter().map(|g| &g.name),
+            &format!("a generic parameter of this {owner}"),
+        );
+    }
+
+    /// E0403 for each parameter whose name repeats in one list; `_` binds
+    /// nothing, so it may.
+    fn check_duplicate_params(&mut self, params: &[ast::Param], owner: &str) {
+        self.check_duplicate_names(
+            params.iter().map(|p| &p.name).filter(|n| n.value != "_"),
+            &format!("a parameter of this {owner}"),
+        );
+    }
+
+    /// E0403 at each name after the first of its spelling in one list, whose
+    /// members are each `what`. The caller goes on as if there were no error
+    /// (6.7c0 spec §3.4).
+    fn check_duplicate_names<'n>(
+        &mut self,
+        names: impl Iterator<Item = &'n Spanned<String>>,
+        what: &str,
+    ) {
         let mut seen: Vec<&str> = Vec::new();
-        for g in generics {
-            let name = g.name.value.as_str();
-            if seen.contains(&name) {
-                self.error(
-                    "E0403",
-                    format!(
-                        "the name `{name}` is already used for a generic parameter of this {owner}"
-                    ),
-                    g.name.span,
-                );
+        for name in names {
+            if seen.contains(&name.value.as_str()) {
+                self.name_used_twice(name, what);
             } else {
-                seen.push(name);
+                seen.push(&name.value);
             }
         }
     }
 
+    /// E0403 at `name`, which its list already uses for `what`.
+    fn name_used_twice(&mut self, name: &Spanned<String>, what: &str) {
+        self.error(
+            "E0403",
+            format!("the name `{}` is already used for {what}", name.value),
+            name.span,
+        );
+    }
+
     /// Reject a trait bound written on a sum type's *own* generic parameter
     /// (`type Wrap<T: Hash> = …`).
     ///
@@ -562,6 +587,10 @@ impl<'a> Checker<'a> {
             };
             self.cur_module = self.defs.module_of(*item_index);
             self.check_duplicate_generics(&decl.generics, "type");
+            self.check_duplicate_names(
+                decl.fields.iter().map(|f| &f.name),
+                "a field of this record",
+            );
             let generics = generic_scope(&decl.generics);
             self.enter_type_params(&[&decl.generics]);
             for (fi, field) in decl.fields.iter().enumerate() {
@@ -958,6 +987,7 @@ impl<'a> Checker<'a> {
                 }
                 self.enter_type_params(&[generics.as_slice()]);
                 self.check_duplicate_generics(generics, "method");
+                self.check_duplicate_params(params, "method");
                 // A generic trait method (`fn map<U>(self, …)`) binds `Self` at
                 // Param(0) and its own generic parameters at Param(1..).
                 let mut m_scope = self_scope.clone();
@@ -1403,6 +1433,14 @@ impl<'a> Checker<'a> {
                 let Some(def_id) = impl_methods.get(&(item_index, mi)).copied() else {
                     continue;
                 };
+                // On the name alone, as for a trait's methods: `fn a()` beside
+                // `fn a(self)` would make `a` two things by how it is called.
+                if methods
+                    .iter()
+                    .any(|(n, _): &(String, DefId)| *n == f.name.value)
+                {
+                    self.name_used_twice(&f.name, "a method of this impl");
+                }
                 self.enter_type_params(&[&block.generics, &f.generics]);
                 // The method's generic scope: the impl's parameters (`impl<T> …`)
                 // at indices [0, impl_count), then the method's own parameters
@@ -1434,6 +1472,7 @@ impl<'a> Checker<'a> {
                     seen.push(gname);
                     scope.insert(g.name.value.clone(), impl_count + j as u32);
                 }
+                self.check_duplicate_params(&f.params, "method");
                 bounds.extend(self.resolve_bounds(&f.generics));
                 let method_generic_count = f.generics.len() as u32;
                 // A method's `where` clause may constrain the impl's or its own
@@ -2454,6 +2493,12 @@ impl<'a> Checker<'a> {
             };
             self.cur_module = self.defs.module_of(item_index);
             self.check_duplicate_generics(&f.generics, "function");
+            let owner = if f.is_component {
+                "component"
+            } else {
+                "function"
+            };
+            self.check_duplicate_params(&f.params, owner);
             let generics = generic_scope(&f.generics);
             self.enter_type_params(&[&f.generics]);
             let mut bounds = self.resolve_bounds(&f.generics);
@@ -2572,6 +2617,7 @@ impl<'a> Checker<'a> {
                 continue;
             }
 
+            self.check_duplicate_params(&sig.params, "function");
             self.enter_type_params(&[]);
             self.note_params(&sig.params);
             let empty = FxHashMap::default();
@@ -3739,11 +3785,11 @@ impl<'a> Checker<'a> {
                             // makes each of its bindings mutable.
                             self.pats.mutable = *is_mut;
                             self.pats.let_head = Some(patterns::let_head(&pattern.value));
-                            let errors = self.error_count();
-                            let pat = self.check_pattern(fcx, pattern, &value.ty);
+                            let errors = self.pattern_errors();
+                            let pat = self.check_whole_pattern(fcx, pattern, &value.ty);
                             self.pats.mutable = false;
                             self.pats.let_head = None;
-                            if self.error_count() == errors {
+                            if self.pattern_errors() == errors {
                                 self.require_irrefutable(
                                     fcx,
                                     &pat,
@@ -5646,12 +5692,16 @@ impl<'a> Checker<'a> {
         fcx.scopes.push(FxHashMap::default());
         let mut param_locals = Vec::new();
         let mut param_types = Vec::new();
-        for p in params {
+        for (i, p) in params.iter().enumerate() {
             let ty = if matches!(p.ty.value, ast::Type::Infer) {
                 fcx.icx.fresh()
             } else {
                 self.convert_ty(&p.ty, &generics_scope, &fcx.param_bounds)
             };
+            let twice = params[..i].iter().any(|q| q.name.value == p.name.value);
+            if twice && p.name.value != "_" {
+                self.name_used_twice(&p.name, "a parameter of this closure");
+            }
             let local = self.bind_local(
                 fcx,
                 p.name.value.clone(),
@@ -7812,9 +7862,9 @@ impl<'a> Checker<'a> {
         for arm in arms {
             let guarded = arm.guard.is_some();
             fcx.scopes.push(FxHashMap::default());
-            let errors = self.error_count();
-            let pattern = self.check_pattern(fcx, &arm.pattern, &scrut.ty);
-            bad_pattern |= self.error_count() > errors;
+            let errors = self.pattern_errors();
+            let pattern = self.check_whole_pattern(fcx, &arm.pattern, &scrut.ty);
+            bad_pattern |= self.pattern_errors() > errors;
             let upat = to_useful_pat(&pattern);
             let mut or_spans = Vec::new();
             patterns::or_alternative_spans(&arm.pattern, &pattern, &mut or_spans);
@@ -8049,6 +8099,17 @@ impl<'a> Checker<'a> {
         }
     }
 
+    /// A `let`'s, a `for`'s or an arm's pattern, whose names are its own.
+    fn check_whole_pattern(
+        &mut self,
+        fcx: &mut FnCtx,
+        pattern: &Spanned<ast::Pattern>,
+        scrut_ty: &Ty,
+    ) -> hir::Pattern {
+        self.pats.names.clear();
+        self.check_pattern(fcx, pattern, scrut_ty)
+    }
+
     fn check_pattern(
         &mut self,
         fcx: &mut FnCtx,
@@ -8587,11 +8648,13 @@ impl<'a> Checker<'a> {
         display_ty(&fcx.icx.apply(ty), self.defs)
     }
 
-    /// How many errors have been reported so far.
-    fn error_count(&self) -> usize {
+    /// How many errors have been reported so far that put `_` in a
+    /// pattern's place: every one but a name bound twice in it (E0403),
+    /// which keeps the pattern whole.
+    fn pattern_errors(&self) -> usize {
         self.diagnostics
             .iter()
-            .filter(|d| d.severity == Severity::Error)
+            .filter(|d| d.severity == Severity::Error && d.code != "E0403")
             .count()
     }
 
diff --git a/crates/nova-typeck/src/check/patterns.rs b/crates/nova-typeck/src/check/patterns.rs
index 99b2497f..4afde160 100644
--- a/crates/nova-typeck/src/check/patterns.rs
+++ b/crates/nova-typeck/src/check/patterns.rs
@@ -29,6 +29,10 @@ pub(super) struct PatState {
     /// can make mutable (E0060's note says so): its head as E0060's note
     /// quotes it, `(…)` or `W(…)`.
     pub(super) let_head: Option<String>,
+    /// The names the pattern has bound so far, for E0403. The alternatives
+    /// of an or-pattern each start from the names before it, and it leaves
+    /// its first alternative's.
+    pub(super) names: Vec<String>,
 }
 
 /// One or-pattern being checked.
@@ -131,6 +135,15 @@ impl<'a> Checker<'a> {
         ty: &Ty,
         is_mut: bool,
     ) -> hir::Pattern {
+        if self.pats.names.contains(&name.value) {
+            self.error(
+                "E0403",
+                format!("the name `{}` is already bound in this pattern", name.value),
+                name.span,
+            );
+        } else {
+            self.pats.names.push(name.value.clone());
+        }
         let first = self
             .pats
             .frames
@@ -358,10 +371,16 @@ impl<'a> Checker<'a> {
         scrut_ty: &Ty,
     ) -> hir::Pattern {
         self.pats.frames.push(OrFrame::default());
+        let before = self.pats.names.len();
+        let mut names = Vec::new();
         let mut out = Vec::new();
         for (i, alt) in alts.iter().enumerate() {
             self.pats.frames.last_mut().expect("pushed").current.clear();
+            self.pats.names.truncate(before);
             out.push(self.check_pattern(fcx, alt, scrut_ty));
+            if i == 0 {
+                names = self.pats.names.clone();
+            }
             let frame = self.pats.frames.last_mut().expect("pushed");
             match &frame.first {
                 None if i == 0 => frame.first = Some(frame.current.clone()),
@@ -389,6 +408,7 @@ impl<'a> Checker<'a> {
             }
         }
         self.pats.frames.pop();
+        self.pats.names = names;
         hir::Pattern::Or(out)
     }
 
@@ -520,9 +540,9 @@ impl<'a> Checker<'a> {
                 Binding::Other,
             )),
             _ => {
-                let errors = self.error_count();
-                let pat = self.check_pattern(fcx, pattern, ty);
-                if self.error_count() == errors {
+                let errors = self.pattern_errors();
+                let pat = self.check_whole_pattern(fcx, pattern, ty);
+                if self.pattern_errors() == errors {
                     self.require_irrefutable(fcx, &pat, ty, pattern.span, "a `for` loop");
                 }
                 LoopBind::Pattern(pat)
diff --git a/docs/errors/E0403.md b/docs/errors/E0403.md
index 7e198af2..940b390f 100644
--- a/docs/errors/E0403.md
+++ b/docs/errors/E0403.md
@@ -1,46 +1,56 @@
-# E0403: A name declared twice among generic parameters or trait members
-
-**Error.** One list of generic parameters, or one trait or `impl`,
-declares the same name twice.
-
-Each name in these lists must name one thing, so `nova` keeps the first
-and gives E0403 at each later one:
-
-- a generic parameter used twice in one list, as in `fn pair<T, T>`, on
-  a function, a method, a record, a sum type or an `impl`;
+# E0403: A name declared twice in one list
+
+**Error.** One list of names, such as a function's parameters, a
+record's fields or an `impl`'s methods, declares the same name twice.
+
+Each name in these lists must mean one thing, so `nova` gives E0403 at
+each one after the first:
+
+- a parameter of a function, a method, a component, an `extern` function
+  or a closure;
+- a field of a record;
+- a method or an associated function in one `impl`, `fn a()` beside
+  `fn a(self)` included;
+- a name bound in one pattern, as in `let (a, a) = pair`, on its own in
+  each alternative of an or-pattern;
+- a generic parameter in one list, as in `fn pair<T, T>`, on a function,
+  a method, a record, a sum type or an `impl`;
 - a method's generic parameter with the name of one of its `impl`'s, as
   in `impl<T> Stack<T> { fn map<T>(...) }`, where the method's would
   hide the `impl`'s;
-- two associated types of one name in a trait;
-- two methods of one name in a trait;
+- two associated types, or two methods, of one name in a trait;
 - an associated type bound twice in one trait `impl`.
 
-The error is labelled at the second name.
+These are right, and not E0403: `_` for a parameter or in a pattern, any
+number of times, since it binds nothing; one name in each alternative of
+an or-pattern, as in `(a, 1) | (1, a)`, which must bind the same names;
+a `let`, a pattern or a closure's parameter that shadows an outer name;
+and a field and a method of one name.
 
 ## Example
 
-Both of `pair`'s generic parameters are named `T`:
+Both of `area`'s parameters are named `w`:
 
 ```nova,error=E0403
-fn pair<T, T>(a: T, b: T) -> (T, T) {
-    (a, b)
+fn area(w: Int, w: Int) -> Int {
+    w * w
 }
 
-fn main() {}
+fn main() {
+    println("${area(3, 4)}")
+}
 ```
 
 ## Fix
 
-Give each generic parameter its own name. If the two values were meant
-to have one type, one parameter is enough: `fn pair<T>(a: T, b: T)`.
-Here they may differ:
+Give each its own name, or `_` to a parameter that is not used:
 
 ```nova,fixed
-fn pair<A, B>(a: A, b: B) -> (A, B) {
-    (a, b)
+fn area(w: Int, h: Int) -> Int {
+    w * h
 }
 
 fn main() {
-    let p = pair(1, "two")
+    println("${area(3, 4)}")
 }
 ```
diff --git a/docs/errors/README.md b/docs/errors/README.md
index b3c6fdb2..e86f2673 100644
--- a/docs/errors/README.md
+++ b/docs/errors/README.md
@@ -74,7 +74,7 @@ how codes may change between releases.
 | [E0105](E0105.md) | A trait method hidden by one of std's inherent methods |
 | [E0106](E0106.md) | Use of a deprecated item |
 | [E0107](E0107.md) | A misplaced or malformed `@deprecated` |
-| [E0403](E0403.md) | A name declared twice among generic parameters or trait members |
+| [E0403](E0403.md) | A name declared twice in one list |
 | [E0601](E0601.md) | A missing or invalid `main` function |
 | [E0900](E0900.md) | A feature not supported yet |
 | [E0902](E0902.md) | An external symbol that cannot be found at run time |
diff --git a/selfhost/src/typeck.nova b/selfhost/src/typeck.nova
index 09447b1d..646556c5 100644
--- a/selfhost/src/typeck.nova
+++ b/selfhost/src/typeck.nova
@@ -627,21 +627,39 @@ impl Checker {
     /// E0403 for each generic parameter whose name repeats in one
     /// declaration (`check_duplicate_generics`).
     pub fn check_duplicate_generics(mut self, generics: Vec<TypeParam>, owner: String) {
+        let mut names: Vec<Spanned<String>> = Vec::new()
+        for g in generics.iter() { names.push(g.name) }
+        self.check_duplicate_names(names, "a generic parameter of this ${owner}")
+    }
+
+    /// E0403 for each parameter whose name repeats in one list; `_` binds
+    /// nothing, so it may (`check_duplicate_params`).
+    pub fn check_duplicate_params(mut self, params: Vec<Param>, owner: String) {
+        let mut names: Vec<Spanned<String>> = Vec::new()
+        for p in params.iter() { if p.name.value != "_" { names.push(p.name) } }
+        self.check_duplicate_names(names, "a parameter of this ${owner}")
+    }
+
+    // E0403 at each name after the first of its spelling in one list, whose
+    // members are each `what`; the caller goes on as if there were no error
+    // (`check_duplicate_names`).
+    fn check_duplicate_names(mut self, names: Vec<Spanned<String>>, what: String) {
         let mut seen: Vec<String> = Vec::new()
-        for g in generics.iter() {
-            let name = g.name.value
-            if holds(seen.to_array(), name) {
-                self.error(
-                    "E0403",
-                    "the name `${name}` is already used for a generic parameter of this ${owner}",
-                    g.name.span,
-                )
+        for name in names.iter() {
+            if holds(seen.to_array(), name.value) {
+                self.name_used_twice(name, what)
             } else {
-                seen.push(name)
+                seen.push(name.value)
             }
         }
     }
 
+    /// E0403 at `name`, which its list already uses for `what`
+    /// (`name_used_twice`).
+    pub fn name_used_twice(mut self, name: Spanned<String>, what: String) {
+        self.error("E0403", "the name `${name.value}` is already used for ${what}", name.span)
+    }
+
     // E0900 for a bound on a sum type's own parameter
     // (`reject_type_param_bounds`).
     fn reject_type_param_bounds(mut self, generics: Vec<TypeParam>, owner: String) {
@@ -678,6 +696,9 @@ impl Checker {
             }
             self.enter_item(item_index)
             self.check_duplicate_generics(decl.generics, "type")
+            let mut names: Vec<Spanned<String>> = Vec::new()
+            for f in decl.fields.iter() { names.push(f.name) }
+            self.check_duplicate_names(names, "a field of this record")
             let generics = generic_scope(decl.generics)
             let bounds = self.resolve_bounds(decl.generics)
             self.expand_bounds(bounds)
diff --git a/selfhost/src/typeck_body.nova b/selfhost/src/typeck_body.nova
index 1fc682cf..791c9486 100644
--- a/selfhost/src/typeck_body.nova
+++ b/selfhost/src/typeck_body.nova
@@ -483,11 +483,11 @@ impl Checker {
                             // its bindings mutable.
                             self.pats.mutable = is_mut
                             self.pats.let_head = Some(let_head(pattern.value))
-                            let errors = self.error_count()
-                            let pat = self.check_pattern(fcx, pattern, value.ty)
+                            let errors = self.pattern_errors()
+                            let pat = self.check_whole_pattern(fcx, pattern, value.ty)
                             self.pats.mutable = false
                             self.pats.let_head = None
-                            if self.error_count() == errors {
+                            if self.pattern_errors() == errors {
                                 self.require_irrefutable(fcx, pat, value.ty, pattern.span, "`let`")
                             }
                             stmts.push(let_pattern(pat, value, stmt.span))
diff --git a/selfhost/src/typeck_closure.nova b/selfhost/src/typeck_closure.nova
index b80d0d2a..fcb97d76 100644
--- a/selfhost/src/typeck_closure.nova
+++ b/selfhost/src/typeck_closure.nova
@@ -41,7 +41,8 @@ impl Checker {
         fcx.scopes.push(Map::new())
         let mut param_count = 0
         let mut param_types: Vec<Ty> = Vec::new()
-        for p in params.iter() {
+        for i in 0..params.len() {
+            let p = params.at(i)
             let infer = match p.ty.value {
                 TypeInfer => true
                 _ => false
@@ -51,6 +52,11 @@ impl Checker {
             } else {
                 self.convert_ty(p.ty, generics_scope, fcx.param_bounds)
             }
+            let mut twice = false
+            for k in 0..i { if params.at(k).name.value == p.name.value { twice = true } }
+            if twice && p.name.value != "_" {
+                self.name_used_twice(p.name, "a parameter of this closure")
+            }
             let _ = self.bind_local(fcx, p.name.value, ty, p.is_mut, p.name.span, BindingParam)
             param_count += 1
             param_types.push(ty)
diff --git a/selfhost/src/typeck_for.nova b/selfhost/src/typeck_for.nova
index fee93d40..1beecebe 100644
--- a/selfhost/src/typeck_for.nova
+++ b/selfhost/src/typeck_for.nova
@@ -342,9 +342,9 @@ impl Checker {
                 self.bind_local(fcx, "_", ty, false, pattern.span, BindingOther),
             )
             _ => {
-                let errors = self.error_count()
-                let pat = self.check_pattern(fcx, pattern, ty)
-                if self.error_count() == errors {
+                let errors = self.pattern_errors()
+                let pat = self.check_whole_pattern(fcx, pattern, ty)
+                if self.pattern_errors() == errors {
                     self.require_irrefutable(fcx, pat, ty, pattern.span, "a `for` loop")
                 }
                 LoopBindPattern(pat)
diff --git a/selfhost/src/typeck_pattern.nova b/selfhost/src/typeck_pattern.nova
index 28ee5677..5bfbb3c0 100644
--- a/selfhost/src/typeck_pattern.nova
+++ b/selfhost/src/typeck_pattern.nova
@@ -23,6 +23,7 @@
 // - The language server's index (`note_use`) is not ported (decision 8).
 
 import ast
+import builtins
 import diagnostic
 import fixes
 import hir
@@ -38,12 +39,20 @@ import usefulness
 /// The checker's state while it checks one pattern (`PatState`): the
 /// or-patterns being checked, innermost last; whether every binding is
 /// mutable, for `let mut P`; and, for a destructuring `let`'s pattern, its
-/// head as E0060's note quotes it, `(…)` or `W(…)`.
-pub record PatState { pub frames: Vec<OrFrame>, pub mutable: Bool, pub let_head: Option<String> }
+/// head as E0060's note quotes it, `(…)` or `W(…)`; and the names the
+/// pattern has bound so far, for E0403. The alternatives of an or-pattern
+/// each start from the names before it, and it leaves its first
+/// alternative's.
+pub record PatState {
+    pub frames: Vec<OrFrame>,
+    pub mutable: Bool,
+    pub let_head: Option<String>,
+    pub names: Vec<String>,
+}
 
 /// No pattern being checked (`PatState::default`).
 pub fn new_pat_state() -> PatState {
-    PatState { frames: Vec::new(), mutable: false, let_head: None }
+    PatState { frames: Vec::new(), mutable: false, let_head: None, names: Vec::new() }
 }
 
 /// One or-pattern being checked (`OrFrame`): the first alternative's
@@ -86,9 +95,9 @@ impl Checker {
         for arm in arms.iter() {
             let guarded = arm.guard.is_some()
             fcx.scopes.push(Map::new())
-            let errors = self.error_count()
-            let pattern = self.check_pattern(fcx, arm.pattern, scrut.ty)
-            if self.error_count() > errors { bad_pattern = true }
+            let errors = self.pattern_errors()
+            let pattern = self.check_whole_pattern(fcx, arm.pattern, scrut.ty)
+            if self.pattern_errors() > errors { bad_pattern = true }
             let upat = to_useful_pat(pattern)
             let mut or_spans: Vec<Vec<Span>> = Vec::new()
             or_alternative_spans(arm.pattern, pattern, or_spans)
@@ -294,6 +303,18 @@ impl Checker {
 
     // --- Patterns ---
 
+    /// A `let`'s, a `for`'s or an arm's pattern, whose names are its own
+    /// (`check_whole_pattern`).
+    pub fn check_whole_pattern(
+        mut self,
+        mut fcx: FnCtx,
+        pattern: Spanned<Pattern>,
+        scrut_ty: Ty,
+    ) -> HirPattern {
+        self.pats.names = Vec::new()
+        self.check_pattern(fcx, pattern, scrut_ty)
+    }
+
     /// A pattern against a value of type `scrut_ty` (`check_pattern`).
     pub fn check_pattern(
         mut self,
@@ -587,10 +608,12 @@ impl Checker {
         }
     }
 
-    /// How many errors have been reported so far (`error_count`).
-    pub fn error_count(self) -> Int {
+    /// How many errors have been reported so far that put `_` in a
+    /// pattern's place: every one but a name bound twice in it (E0403),
+    /// which keeps the pattern whole (`pattern_errors`).
+    pub fn pattern_errors(self) -> Int {
         let mut n = 0
-        for d in self.diagnostics.iter() { if d.is_error() { n += 1 } }
+        for d in self.diagnostics.iter() { if d.is_error() && d.code != "E0403" { n += 1 } }
         n
     }
 
@@ -606,6 +629,15 @@ impl Checker {
         ty: Ty,
         is_mut: Bool,
     ) -> HirPattern {
+        if holds(self.pats.names.to_array(), name.value) {
+            self.error(
+                "E0403",
+                "the name `${name.value}` is already bound in this pattern",
+                name.span,
+            )
+        } else {
+            self.pats.names.push(name.value)
+        }
         // The innermost or-pattern whose first alternative is checked, and
         // its binding of this name.
         let mut has_first = false
@@ -830,12 +862,16 @@ impl Checker {
         scrut_ty: Ty,
     ) -> HirPattern {
         self.pats.frames.push(OrFrame { first: None, current: Vec::new() })
+        let before = self.pats.names.to_array()
+        let mut names = self.pats.names
         let mut out: Vec<HirPattern> = Vec::new()
         for i in 0..alts.len() {
             let alt = alts.at(i)
             let mut top = self.pats.frames.last()
             top.current = Vec::new()
+            self.pats.names = Vec::from_array(before)
             out.push(self.check_pattern(fcx, alt, scrut_ty))
+            if i == 0 { names = self.pats.names }
             let mut frame = self.pats.frames.last()
             match frame.first {
                 None => {
@@ -868,6 +904,7 @@ impl Checker {
             }
         }
         let _ = self.pats.frames.pop()
+        self.pats.names = names
         PatOr(out)
     }
 
diff --git a/selfhost/src/typeck_traits.nova b/selfhost/src/typeck_traits.nova
index 8c9031f0..8bd21aa7 100644
--- a/selfhost/src/typeck_traits.nova
+++ b/selfhost/src/typeck_traits.nova
@@ -147,6 +147,7 @@ impl Checker {
                     )
                 }
                 self.check_duplicate_generics(generics, "method")
+                self.check_duplicate_params(params, "method")
                 let mut m_scope = copy_scope(self_scope)
                 for j in 0..generics.len() {
                     let _ = m_scope.insert(generics.at(j).name.value, 1 + j)
@@ -418,6 +419,11 @@ impl Checker {
                     Some(d) => d
                     None => continue
                 }
+                // On the name alone, as for a trait's methods: `fn a()` beside
+                // `fn a(self)` would make `a` two things by how it is called.
+                let mut twice = false
+                for (n, _) in methods.iter() { if n == f.name.value { twice = true } }
+                if twice { self.name_used_twice(f.name, "a method of this impl") }
                 let mut scope = copy_scope(impl_generics)
                 let mut bounds = copy_bounds(impl_bounds)
                 let mut seen: Vec<String> = Vec::new()
@@ -440,6 +446,7 @@ impl Checker {
                     seen.push(gname)
                     let _ = scope.insert(gname, impl_count + j)
                 }
+                self.check_duplicate_params(f.params, "method")
                 for b in self.resolve_bounds(f.generics).iter() { bounds.push(b) }
                 let method_generic_count = f.generics.len()
                 self.apply_where(bounds, f.where_clause, scope)
diff --git a/selfhost/src/typeck_ty.nova b/selfhost/src/typeck_ty.nova
index 6f4c4190..2b7724ca 100644
--- a/selfhost/src/typeck_ty.nova
+++ b/selfhost/src/typeck_ty.nova
@@ -340,6 +340,10 @@ impl Checker {
             }
             self.enter_item(item_index)
             self.check_duplicate_generics(f.generics, "function")
+            self.check_duplicate_params(
+                f.params,
+                if f.is_component { "component" } else { "function" },
+            )
             let generics = generic_scope(f.generics)
             let bounds = self.resolve_bounds(f.generics)
             self.apply_where(bounds, f.where_clause, generics)
@@ -432,6 +436,7 @@ impl Checker {
                 self.unsupported(sig.name.span, "generic extern functions")
                 continue
             }
+            self.check_duplicate_params(sig.params, "function")
             let empty: Map<String, Int> = Map::new()
             let mut params: Vec<Ty> = Vec::new()
             for p in sig.params.iter() {
````

- [ ] **Step 4: Their greens.** Step 2's three calls, with the tags `t5-green`,
  `t5-green-sh` and `t5` and the figures `"14 0 0 22"`, `"2 0 0 1"` and `"130
  0"`. Expected: no name, each `ok`.
- [ ] **Step 5: The close:** `checks t5`; `S3 t5 "3053 1 9 121"`; `SH3 t5`;
  then

  ```sh
  commit t5 "A name declared twice in one list is E0403" && same 7c023147
  ```

  Expected: each `ok`; ` 24 files changed, 799 insertions(+), 78
  deletions(-)`; nothing more. The replay printed each line as here,
  `ec9b67dc`: the builds 25 s and 23 s, `checks` 16 s, `S3` 5m41, `SH3` 3m37.

### Task 6: the parser refuses malformed text and half-open ranges

**Files:** `t6-tests` (36 files, +827 -3):
- 30 new cases under `crates/nova-cli/tests/selfhost/cases/`: six
  `type_parameters_*`, four `type_arguments_*`, three `bounds_*`, four
  `paths_*`, five `range_patterns_*`, three `an_impls_trait_*`,
  `a_variants_fields_with_no_closing_parenthesis`,
  `optional_types_after_two_closed_lists`, `shifts_after_as`,
  `a_failure_where_an_error_was_before_a_crossing_taken_back`, and
  `check/shift_after_as_is_a_comparison`;
- `crates/nova-parser/tests/parser_tests.rs` (ten new tests) and `depth.rs`,
  `crates/nova-fmt/tests/layout.rs`, whose
  `an_impl_keeps_its_traits_type_arguments` becomes
  `an_impl_whose_trait_has_type_arguments_is_refused`, and
  `crates/nova-cli/tests/fmt.rs` and `lsp.rs`;
- `selfhost/src/parser_tests.nova` (eight new tests).

`t6-code` (9 files, +399 -183):
- `crates/nova-parser/src/grammar.rs`, and in N `parser.nova`,
  `parse_expr.nova`, `parse_item.nova`, `parse_pattern.nova`,
  `parse_stmt.nova` and `parse_type.nova`: the refusals, one error for one
  mistake (`expected`, `expected_once`), the count of open lists that says
  whose the second half of a `>>` is, and `half_open_range`;
- `crates/nova-fmt/src/print/item.rs` (a comment that no longer holds) and
  the page `docs/errors/P0001.md`.

- [ ] **Step 1: The tests.** `patch_block t6-tests`, then `build t6-red`.
  Expected: six ` M` and thirty `??`; `exit 0, 0 warnings`.

<!-- patch t6-tests -->
````diff
diff --git a/crates/nova-cli/tests/fmt.rs b/crates/nova-cli/tests/fmt.rs
index 44cd8ba0..ac9badaf 100644
--- a/crates/nova-cli/tests/fmt.rs
+++ b/crates/nova-cli/tests/fmt.rs
@@ -160,6 +160,15 @@ fn a_file_with_a_syntax_error_is_left_untouched_and_the_rest_are_formatted() {
     assert!(stderr(&out).contains("P0001"), "{}", stderr(&out));
     assert_eq!(read(&broken), bad);
     assert_eq!(read(&good), FORMATTED);
+    // A pattern has no `-`: this was `let 1` and `-1 = n`, and written so.
+    let bad = "fn main() {\n    let 1..-1 = n\n}\n";
+    write(&dir, "a.nova", bad);
+    let out = nova().arg("fmt").arg(&dir).assert().code(2);
+    let said = "error[P0001]: a pattern has no negative numbers: use a guard, such as \
+                `n if n >= -5 && n <= -1`";
+    assert!(stderr(&out).contains(said), "{}", stderr(&out));
+    assert_eq!(stderr(&out).matches("error[").count(), 1);
+    assert_eq!(read(&broken), bad);
     // With `--check`, the error outranks a file that would change.
     write(&dir, "b.nova", UNFORMATTED);
     nova().arg("fmt").arg("--check").arg(&dir).assert().code(2);
diff --git a/crates/nova-cli/tests/lsp.rs b/crates/nova-cli/tests/lsp.rs
index 989d7fe7..08cc6ddb 100644
--- a/crates/nova-cli/tests/lsp.rs
+++ b/crates/nova-cli/tests/lsp.rs
@@ -439,6 +439,25 @@ fn completion_works_in_a_file_with_a_syntax_error() {
     assert_eq!(push["detail"], "fn push(mut self, x: T)");
 }
 
+/// A path being typed, `Shape::`, is a P0001 (6.7c0 spec §3.7), and the tree
+/// keeps the path before it, so its completions are there all the same.
+#[test]
+fn completion_after_a_path_with_no_name_yet_offers_the_variants() {
+    let text = "type Shape = | Circle(Int) | Empty\n\nfn main() {\n    let s = Shape::\n}\n";
+    let (mut client, uri) = loose("path-typed", text);
+    let names = labels(&complete(&mut client, &uri, after(text, "Shape::")));
+    for want in ["Circle", "Empty"] {
+        assert!(names.contains(&want.to_string()), "{want}: {names:?}");
+    }
+    let diagnostics = client.diagnostics(&uri, nonempty);
+    let codes = codes(&diagnostics);
+    assert_eq!(
+        codes.iter().filter(|c| *c == "P0001").count(),
+        1,
+        "{diagnostics}"
+    );
+}
+
 #[test]
 fn completion_after_a_dot_followed_by_a_name_on_the_next_line() {
     let text = "fn main() {\n    let s = \"a\"\n    s.\n    println(\"x\")\n}\n";
diff --git a/crates/nova-cli/tests/selfhost/cases/a_failure_where_an_error_was_before_a_crossing_taken_back.nova b/crates/nova-cli/tests/selfhost/cases/a_failure_where_an_error_was_before_a_crossing_taken_back.nova
new file mode 100644
index 00000000..efad2c75
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/a_failure_where_an_error_was_before_a_crossing_taken_back.nova
@@ -0,0 +1,3 @@
+// The cast's type passes the depth limit after an error, and is read again as
+// comparisons, which fail at the same `>`: so P0002 stands (ADR 0052).
+fn f() { x as A<(B<>), (((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((leaf)))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))> }
diff --git a/crates/nova-cli/tests/selfhost/cases/a_variants_fields_with_no_closing_parenthesis.nova b/crates/nova-cli/tests/selfhost/cases/a_variants_fields_with_no_closing_parenthesis.nova
new file mode 100644
index 00000000..d9554717
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/a_variants_fields_with_no_closing_parenthesis.nova
@@ -0,0 +1,8 @@
+// A variant's fields with no `)`: at the token found there, once.
+type A = | X(Int | Y
+type B = | X(Int, Bool
+fn f() {}
+type C = | X(Int Bool)
+fn g() {}
+type D = | X(Int, | Y
+type E = | X() | Y(Int,)
diff --git a/crates/nova-cli/tests/selfhost/cases/an_impls_trait_that_is_no_name.nova b/crates/nova-cli/tests/selfhost/cases/an_impls_trait_that_is_no_name.nova
new file mode 100644
index 00000000..56debae4
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/an_impls_trait_that_is_no_name.nova
@@ -0,0 +1,8 @@
+// A type that is no name where the trait's should be: the body is read, with its
+// own errors, the `impl` is left out of the tree, and what follows is read.
+impl [A] for Int { fn m(self) -> Int { = } }
+impl A? for Int {}
+fn main() {
+    impl (A, B) for Int { fn m(self) {} }
+    let x = { 1 }
+}
diff --git a/crates/nova-cli/tests/selfhost/cases/an_impls_trait_that_is_no_name_and_no_brace.nova b/crates/nova-cli/tests/selfhost/cases/an_impls_trait_that_is_no_name_and_no_brace.nova
new file mode 100644
index 00000000..dd4fbe09
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/an_impls_trait_that_is_no_name_and_no_brace.nova
@@ -0,0 +1,3 @@
+// The body's missing `}` is an error of its own.
+impl &A for Int {
+    fn m(self) {}
diff --git a/crates/nova-cli/tests/selfhost/cases/an_impls_trait_with_type_arguments.nova b/crates/nova-cli/tests/selfhost/cases/an_impls_trait_with_type_arguments.nova
new file mode 100644
index 00000000..2511afc7
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/an_impls_trait_with_type_arguments.nova
@@ -0,0 +1,5 @@
+// A trait takes no type arguments: the `impl` stays in the tree without them.
+impl A<Int, String> for Int { fn m(self) {} }
+impl<T> a::B<T> for c::D {}
+impl<T> A<T> for Vec<T> {}
+fn main() {}
diff --git a/crates/nova-cli/tests/selfhost/cases/bounds_that_name_no_trait.nova b/crates/nova-cli/tests/selfhost/cases/bounds_that_name_no_trait.nova
new file mode 100644
index 00000000..498ba598
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/bounds_that_name_no_trait.nova
@@ -0,0 +1,2 @@
+// A bound that is a number or a tuple: one error at it.
+fn f<T: 3>(x: T) {}
diff --git a/crates/nova-cli/tests/selfhost/cases/bounds_with_no_trait_after_the_colon.nova b/crates/nova-cli/tests/selfhost/cases/bounds_with_no_trait_after_the_colon.nova
new file mode 100644
index 00000000..772ca126
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/bounds_with_no_trait_after_the_colon.nova
@@ -0,0 +1,8 @@
+// A `:` with no trait after it: P0001 at the token found there.
+fn f<T:>(x: T) {}
+fn g<T:, U>(x: T) {}
+trait A: { fn m(self) }
+fn h<T>(x: T) where T: {}
+trait B { type I:
+ fn m(self) }
+fn main() {}
diff --git a/crates/nova-cli/tests/selfhost/cases/bounds_with_no_trait_after_the_plus.nova b/crates/nova-cli/tests/selfhost/cases/bounds_with_no_trait_after_the_plus.nova
new file mode 100644
index 00000000..29c4a2cd
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/bounds_with_no_trait_after_the_plus.nova
@@ -0,0 +1,5 @@
+// A `+` with no trait after it.
+fn f<T: A + >(x: T) {}
+trait C: A + B + {}
+fn h<T>(x: T) where T: A + {}
+fn main() {}
diff --git a/crates/nova-cli/tests/selfhost/cases/check/shift_after_as_is_a_comparison.nova b/crates/nova-cli/tests/selfhost/cases/check/shift_after_as_is_a_comparison.nova
new file mode 100644
index 00000000..3bf1c7b8
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/check/shift_after_as_is_a_comparison.nova
@@ -0,0 +1,12 @@
+// `as` is not supported yet (E0900), which is all there is to say of a
+// comparison with a shift after it.
+
+fn f(a: Bool, b: Int) {}
+
+fn main() {
+    let x = 1
+    let b = 2
+    let c = 8
+    let y = x as Int < b >> 1
+    f(x as Int < b, c >> 1)
+}
diff --git a/crates/nova-cli/tests/selfhost/cases/optional_types_after_two_closed_lists.nova b/crates/nova-cli/tests/selfhost/cases/optional_types_after_two_closed_lists.nova
new file mode 100644
index 00000000..b6428a5f
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/optional_types_after_two_closed_lists.nova
@@ -0,0 +1,12 @@
+// A `?` after a `>>` is the whole type's, as after `> >`, and one between
+// them the inner type's.
+
+fn a(x: Vec<Vec<Int>>?) {}
+
+fn b(x: Vec<Vec<Int> >?) {}
+
+fn c(x: Vec<Vec<Int>?>) {}
+
+fn d(x: Vec<Vec<Vec<Int>>?>??) {}
+
+fn e(x: Vec<(Vec<Vec<Int>>?, Int)>?) -> Option<Option<Int>>? { x }
diff --git a/crates/nova-cli/tests/selfhost/cases/paths_of_an_import_before_a_list.nova b/crates/nova-cli/tests/selfhost/cases/paths_of_an_import_before_a_list.nova
new file mode 100644
index 00000000..7acf26cb
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/paths_of_an_import_before_a_list.nova
@@ -0,0 +1,5 @@
+// An import's `::` before `{` is the one that needs no name after it.
+import a::{b, c}
+import a::b::{c}
+import a::{}
+fn main() {}
diff --git a/crates/nova-cli/tests/selfhost/cases/paths_whose_last_colons_end_the_file.nova b/crates/nova-cli/tests/selfhost/cases/paths_whose_last_colons_end_the_file.nova
new file mode 100644
index 00000000..72544b0f
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/paths_whose_last_colons_end_the_file.nova
@@ -0,0 +1,2 @@
+// The file ends after a `::`.
+import a::b::
\ No newline at end of file
diff --git a/crates/nova-cli/tests/selfhost/cases/paths_with_a_line_break_after_the_colons.nova b/crates/nova-cli/tests/selfhost/cases/paths_with_a_line_break_after_the_colons.nova
new file mode 100644
index 00000000..6d7da7af
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/paths_with_a_line_break_after_the_colons.nova
@@ -0,0 +1,5 @@
+// A line break does not end a path: this is `x::println(1)`.
+fn main() {
+    let a = x::
+    println(1)
+}
diff --git a/crates/nova-cli/tests/selfhost/cases/paths_with_no_name_after_the_colons.nova b/crates/nova-cli/tests/selfhost/cases/paths_with_no_name_after_the_colons.nova
new file mode 100644
index 00000000..89c0c64b
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/paths_with_no_name_after_the_colons.nova
@@ -0,0 +1,9 @@
+// A `::` with no name after it, in an expression, a type, a bound and a module.
+// In an expression the path is what came before, and the text goes on from there.
+module a::
+import b::c:: as d
+fn f(x: Int::) { x:: }
+fn g() { h(x::) + x::y::(1) }
+fn i<T: A::>(x: T) {}
+fn j() { x::=1
+    let r = R:: { a: 1 } }
diff --git a/crates/nova-cli/tests/selfhost/cases/range_patterns_at_the_end.nova b/crates/nova-cli/tests/selfhost/cases/range_patterns_at_the_end.nova
new file mode 100644
index 00000000..962a6855
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/range_patterns_at_the_end.nova
@@ -0,0 +1,2 @@
+// The file ends where the upper end should be.
+fn f(x: Int) -> Int { match x { 1..
\ No newline at end of file
diff --git a/crates/nova-cli/tests/selfhost/cases/range_patterns_of_characters_with_no_upper_end.nova b/crates/nova-cli/tests/selfhost/cases/range_patterns_of_characters_with_no_upper_end.nova
new file mode 100644
index 00000000..7a863bfa
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/range_patterns_of_characters_with_no_upper_end.nova
@@ -0,0 +1,8 @@
+// The same of a character, and inside another pattern.
+fn f(x: Char, y: Option<(Int, Int)>) -> Int {
+    match x { 'a'..= => 1
+        _ => 2 }
+    match y { Some((1..=, 2)) => 1
+        Some((_, 1..)) => 2
+        None => 3 }
+}
diff --git a/crates/nova-cli/tests/selfhost/cases/range_patterns_whose_upper_end_is_negative.nova b/crates/nova-cli/tests/selfhost/cases/range_patterns_whose_upper_end_is_negative.nova
new file mode 100644
index 00000000..c0d2c80d
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/range_patterns_whose_upper_end_is_negative.nova
@@ -0,0 +1,20 @@
+// A range pattern with both its ends written, the upper one negative: the
+// error is at the `-`, once, and says that no pattern has one, not that an
+// end is missing. `let 1` and `-1 = n` would be two statements, with none.
+
+fn arm(n: Int) -> Int {
+    match n {
+        0..=-1 => 1
+        _ => 4
+    }
+}
+
+fn nested(n: Int) -> Int { match n { Some('a'..=-1) => 3, _ => 4 } }
+
+fn or(n: Int) -> Int { match n { 5 | 1..-1 => 3, _ => 4 } }
+
+fn bound(n: Int) {
+    let 1..-1 = n
+    let (a, 1..=-1) = (n, n)
+    for 'a'..=-1 in n {}
+}
diff --git a/crates/nova-cli/tests/selfhost/cases/range_patterns_whose_upper_end_is_no_literal.nova b/crates/nova-cli/tests/selfhost/cases/range_patterns_whose_upper_end_is_no_literal.nova
new file mode 100644
index 00000000..5b5340ab
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/range_patterns_whose_upper_end_is_no_literal.nova
@@ -0,0 +1,5 @@
+// A name, or a literal of another kind, at the upper end: the missing `=>` is
+// then the second error.
+fn f(x: Int) -> Int { match x { 1..N => 1 } }
+fn g(x: Int) -> Int { match x { 1.. =2 => 1 } }
+fn h(x: Int) -> Int { match x { 1..='a' => 1 } }
diff --git a/crates/nova-cli/tests/selfhost/cases/range_patterns_with_no_upper_end.nova b/crates/nova-cli/tests/selfhost/cases/range_patterns_with_no_upper_end.nova
new file mode 100644
index 00000000..945e0f68
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/range_patterns_with_no_upper_end.nova
@@ -0,0 +1,11 @@
+// A range pattern with one end: P0001 at the token found there. The number alone
+// is then the pattern, and what follows reads as before.
+fn f(x: Int) -> Int {
+    match x {
+        1.. => 1
+        2..= => 2
+        3.. | 5 => 3
+        6.. if true => 4
+        _ => 5
+    }
+}
diff --git a/crates/nova-cli/tests/selfhost/cases/shifts_after_as.nova b/crates/nova-cli/tests/selfhost/cases/shifts_after_as.nova
new file mode 100644
index 00000000..64b3f790
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/shifts_after_as.nova
@@ -0,0 +1,15 @@
+// After an expression's `as`, a `<` whose list only a `>>` could close is a
+// comparison, and the `>>` a shift. What the list tried first says inside
+// parentheses stands, as it always has.
+
+fn main() {
+    let x = 1
+    let b = 2
+    let c = 8
+    let y = x as Int < b >> 1
+    f(x as Int < b, c >> 1)
+    let z = x as Int < (b >> 1)
+    let w = x as Vec<Vec<Int>>
+    let v = x as Vec<(Int, Vec<Int>)>
+    x as Int < (b < c >> d)
+}
diff --git a/crates/nova-cli/tests/selfhost/cases/type_arguments_closed_as_they_should_be.nova b/crates/nova-cli/tests/selfhost/cases/type_arguments_closed_as_they_should_be.nova
new file mode 100644
index 00000000..cdc550cf
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/type_arguments_closed_as_they_should_be.nova
@@ -0,0 +1,5 @@
+// Each of these closes the lists that are open.
+fn f(a: Vec<Vec<Int>>, b: Vec<Vec<Vec<Int>>>, c: Vec<fn() -> Vec<Int>>, d: Vec<(Int, Vec<Int>)>) {}
+fn g() { let a = 256 >> 2
+    let b: Vec<Vec<Int>> = c >> d
+    let e = x as Int < y }
diff --git a/crates/nova-cli/tests/selfhost/cases/type_arguments_closed_twice.nova b/crates/nova-cli/tests/selfhost/cases/type_arguments_closed_twice.nova
new file mode 100644
index 00000000..d1addca1
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/type_arguments_closed_twice.nova
@@ -0,0 +1,8 @@
+// The second `>` of a `>>` that closes one list and no other, at each place a
+// type stands, in a method that is read twice, and in the brackets of another
+// kind. The list after it is closed by its own `>`.
+fn f(x: Vec<Int>>, y: Vec<Int>, z: Vec<Vec<Int>>) -> Option<Int>> { let a: Vec<Int>> = b }
+trait A { fn m(self, x: Vec<Int>>) {}
+    fn n(self, x: Vec<Int>) {} }
+fn g(x: Vec<(Vec<Int>>, Int)>, y: Vec<fn(Vec<Int>>) -> Int>, z: Vec<[Vec<Int>>]>) {}
+fn main() {}
diff --git a/crates/nova-cli/tests/selfhost/cases/type_arguments_in_an_expression.nova b/crates/nova-cli/tests/selfhost/cases/type_arguments_in_an_expression.nova
new file mode 100644
index 00000000..05f09807
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/type_arguments_in_an_expression.nova
@@ -0,0 +1,3 @@
+// Type arguments are not written in an expression: the name after the `::` is
+// missing, and what follows reads as comparisons, as before.
+fn main() { let v = Vec::<Int>::new() }
diff --git a/crates/nova-cli/tests/selfhost/cases/type_arguments_that_are_empty.nova b/crates/nova-cli/tests/selfhost/cases/type_arguments_that_are_empty.nova
new file mode 100644
index 00000000..0498645d
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/type_arguments_that_are_empty.nova
@@ -0,0 +1,3 @@
+// A type's `<>`, alone and as the last of a `>>`.
+fn f(x: Vec<>, y: Vec<Vec<>>) -> Map<Int, Vec<>> { x }
+fn main() { let a: Option<> = None }
diff --git a/crates/nova-cli/tests/selfhost/cases/type_parameters_closed_by_nothing_at_the_end.nova b/crates/nova-cli/tests/selfhost/cases/type_parameters_closed_by_nothing_at_the_end.nova
new file mode 100644
index 00000000..3681978c
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/type_parameters_closed_by_nothing_at_the_end.nova
@@ -0,0 +1,2 @@
+// The file ends inside a type parameter list: one error for the `>`.
+fn f<T
\ No newline at end of file
diff --git a/crates/nova-cli/tests/selfhost/cases/type_parameters_that_are_empty.nova b/crates/nova-cli/tests/selfhost/cases/type_parameters_that_are_empty.nova
new file mode 100644
index 00000000..398bf8d0
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/type_parameters_that_are_empty.nova
@@ -0,0 +1,8 @@
+// `<>` holds no name, which is an error on each of the declarations that take a
+// list; a comma after the last name is right.
+fn f<>() {}
+record R<> { a: Int }
+type S<> = Int
+trait A<> { fn m<>(self) {} }
+impl<> R { fn n<>(self) {} }
+fn main() {}
diff --git a/crates/nova-cli/tests/selfhost/cases/type_parameters_with_a_bound_that_has_arguments.nova b/crates/nova-cli/tests/selfhost/cases/type_parameters_with_a_bound_that_has_arguments.nova
new file mode 100644
index 00000000..49d391d4
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/type_parameters_with_a_bound_that_has_arguments.nova
@@ -0,0 +1,4 @@
+// A trait takes no type arguments: the list ends before the `<`, and the `(` it
+// lacks there too is not a second error.
+fn f<T: Iterator<Int>>(x: T) -> Int { 1 }
+fn main() {}
diff --git a/crates/nova-cli/tests/selfhost/cases/type_parameters_with_a_comma_after_the_last.nova b/crates/nova-cli/tests/selfhost/cases/type_parameters_with_a_comma_after_the_last.nova
new file mode 100644
index 00000000..5467983f
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/type_parameters_with_a_comma_after_the_last.nova
@@ -0,0 +1,4 @@
+// A comma after the last name is right.
+fn f<T,>(x: T) {}
+record R<A, B,> { a: A, b: B }
+fn main() {}
diff --git a/crates/nova-cli/tests/selfhost/cases/type_parameters_with_a_name_missing.nova b/crates/nova-cli/tests/selfhost/cases/type_parameters_with_a_name_missing.nova
new file mode 100644
index 00000000..e6befb63
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/type_parameters_with_a_name_missing.nova
@@ -0,0 +1,4 @@
+// A missing name is the one error: the missing `>` after it is not a second.
+fn f<T, (x: T) {}
+fn g<A, , B>() {}
+fn main() {}
diff --git a/crates/nova-cli/tests/selfhost/cases/type_parameters_with_no_closing_bracket.nova b/crates/nova-cli/tests/selfhost/cases/type_parameters_with_no_closing_bracket.nova
new file mode 100644
index 00000000..96db4340
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/type_parameters_with_no_closing_bracket.nova
@@ -0,0 +1,8 @@
+// A type parameter list with no `>`: P0001 at the token found there, and the
+// function is read on.
+fn f<T(x: T) -> T { x }
+record R<T { a: T }
+type S<T = Int
+trait A { fn m<U(self, x: U) {} }
+impl R<Int> { fn n<U: A(self) {} }
+fn main() {}
diff --git a/crates/nova-fmt/tests/layout.rs b/crates/nova-fmt/tests/layout.rs
index 19cb8ab6..06e5a821 100644
--- a/crates/nova-fmt/tests/layout.rs
+++ b/crates/nova-fmt/tests/layout.rs
@@ -225,11 +225,25 @@ fn a_long_where_clause_takes_lines_of_its_own() {
 }
 
 #[test]
-fn an_impl_keeps_its_traits_type_arguments() {
+fn an_impl_whose_trait_has_type_arguments_is_refused() {
+    let source = "impl Into<String> for Name { fn into(self) -> String { self.value } }\n";
+    match nova_fmt::format(source) {
+        Err(nova_fmt::FormatError::Syntax { rendered, .. }) => assert!(
+            rendered.contains("a trait takes no type arguments: write `impl Into for Name`"),
+            "{rendered}"
+        ),
+        other => panic!("{other:?}"),
+    }
+}
+
+/// `>>?` once printed as `>?>`, another type, and `> >?` was refused.
+#[test]
+fn an_optional_type_that_ends_in_two_lists_keeps_its_question_mark() {
     assert_formats(
-        "impl Into<String> for Name { fn into(self) -> String { self.value } }\n",
-        "impl Into<String> for Name {\n    fn into(self) -> String { self.value }\n}\n",
+        "fn f(x: Vec<Vec<Int> >?, y: Vec<Vec<Int>?>) {}\n",
+        "fn f(x: Vec<Vec<Int>>?, y: Vec<Vec<Int>?>) {}\n",
     );
+    assert_stable("fn f(x: Vec<Vec<Int>>?) {}\n");
 }
 
 #[test]
diff --git a/crates/nova-parser/tests/depth.rs b/crates/nova-parser/tests/depth.rs
index 2905b2d2..8eeaac71 100644
--- a/crates/nova-parser/tests/depth.rs
+++ b/crates/nova-parser/tests/depth.rs
@@ -409,6 +409,26 @@ fn a_rolled_back_crossing_stands_only_if_the_tokens_fail_the_other_way() {
     }
 }
 
+/// Read the other way, the tokens may fail where the abandoned attempt
+/// already gave an error, one before its crossing, which stays: they fail
+/// there all the same, so the crossing stands.
+#[test]
+fn a_failure_where_an_error_was_given_before_the_crossing_lets_it_stand() {
+    let body = |n: usize| format!("x as A<(B<>), {}leaf{}>", rep("(", n), rep(")", n));
+    for (n, codes) in [
+        (MAX_DEPTH - 2, vec!["P0001"]),
+        (MAX_DEPTH - 1, vec!["P0001", "P0002"]),
+    ] {
+        let src = in_body(body(n));
+        let (names, errors) = parse_src(src.clone());
+        let found: Vec<&str> = errors.iter().map(|e| e.code()).collect();
+        assert_eq!(found, codes, "{n}: {errors:?}");
+        let at = src.find(">)").expect("the empty list's end");
+        assert_eq!(errors[0].span().start as usize, at);
+        assert_eq!(names.len(), 2 - codes.len());
+    }
+}
+
 /// A call directly after any `.` postfix, `.await` or a tuple index as
 /// well as a field, counts with it, as a method call's `(…)` with its
 /// `.name`: after a name, 129 `.await()`s or `.0()`s parse, and 130 are
diff --git a/crates/nova-parser/tests/parser_tests.rs b/crates/nova-parser/tests/parser_tests.rs
index e73ccda8..3f1df00d 100644
--- a/crates/nova-parser/tests/parser_tests.rs
+++ b/crates/nova-parser/tests/parser_tests.rs
@@ -1335,3 +1335,376 @@ fn a_named_argument_outside_a_view_is_an_error() {
     let (_, errs) = parse_str("fn main() { f(a: 1) }\n");
     assert!(!errs.is_empty());
 }
+
+/// Parse `marked`, whose errors stand at the texts in `«…»`, in order, and
+/// say `messages`: those errors and no other.
+#[track_caller]
+fn assert_refused(marked: &str, messages: &[&str]) {
+    let mut source = String::new();
+    let mut want = Vec::new();
+    let mut said = messages.iter();
+    let mut rest = marked;
+    while let Some((before, after)) = rest.split_once('«') {
+        let (text, after) = after.split_once('»').expect("a closed mark");
+        source.push_str(before);
+        let start = source.len();
+        source.push_str(text);
+        let message = said.next().expect("a message for each mark");
+        want.push(((*message).to_owned(), start, source.len()));
+        rest = after;
+    }
+    source.push_str(rest);
+    assert!(said.next().is_none(), "a mark for each message");
+    let (_, errs) = parse_str(&source);
+    let got: Vec<(String, usize, usize)> = errs
+        .iter()
+        .map(|e| {
+            let span = e.span();
+            (e.to_string(), span.start as usize, span.end as usize)
+        })
+        .collect();
+    assert_eq!(got, want, "{source}");
+}
+
+#[track_caller]
+fn assert_parses(source: &str) {
+    let (_, errs) = parse_str(source);
+    assert!(errs.is_empty(), "{source}: {errs:?}");
+}
+
+#[test]
+fn a_type_parameter_list_needs_its_closing_bracket() {
+    for (source, found) in [
+        ("fn f<T«(»x: T) {}", "`(`"),
+        ("record R<T «{» a: T }", "`{`"),
+        ("type S<T «=» Int", "`=`"),
+        ("trait A<T «{» }", "`{`"),
+        ("impl<T «R»<T> {}", "identifier"),
+        ("impl R { fn m<T: A«(»self) {} }", "`(`"),
+        ("trait A { fn m<T«(»self) {} }", "`(`"),
+        ("trait A { fn m<T«(»self) }", "`(`"),
+    ] {
+        assert_refused(
+            source,
+            &[&format!("expected `>` (in type parameters), found {found}")],
+        );
+    }
+    // The token is not what the list is followed by either: said once.
+    assert_refused(
+        "fn f<T«»",
+        &["expected `>` (in type parameters), found end of file"],
+    );
+    let (_, errs) = parse_str("fn f<T: Iterator<Int>>(x: T)");
+    assert_eq!(
+        errs[0].to_string(),
+        "expected `>` (in type parameters), found `<`"
+    );
+    assert_eq!(errs.len(), 1, "{errs:?}");
+    // A parameter's name is missing: that is the one error.
+    assert_refused(
+        "fn f<T, «(»x: T) {}",
+        &["expected identifier (in type parameter), found `(`"],
+    );
+}
+
+#[test]
+fn an_empty_type_parameter_list_is_refused() {
+    for source in [
+        "fn f<«>»() {}",
+        "record R<«>» {}",
+        "type T<«>» = Int",
+        "trait A<«>» {}",
+        "impl<«>» R {}",
+        "impl R { fn m<«>»(self) {} }",
+        "trait A { fn m<«>»(self) {} }",
+    ] {
+        assert_refused(
+            source,
+            &["expected identifier (in type parameter), found `>`"],
+        );
+    }
+    assert_parses("fn f<T,>() {}\nrecord R<A, B,> {}");
+}
+
+#[test]
+fn a_bound_needs_a_trait_after_its_colon_and_each_plus() {
+    for (source, after, found) in [
+        ("fn f<T:«>»() {}", "`:`", "`>`"),
+        ("fn f<T:«,» U>() {}", "`:`", "`,`"),
+        ("trait A: «{» }", "`:`", "`{`"),
+        ("fn f<T>() where T: «{» }", "`:`", "`{`"),
+        ("trait A { type I:«}»", "`:`", "`}`"),
+        ("trait A { type I:\n «fn» m(self) }", "`:`", "`fn`"),
+        ("fn f<T: A +«>»() {}", "`+`", "`>`"),
+        ("trait A: B + «{» }", "`+`", "`{`"),
+        ("fn f<T>() where T: A + B + «{» }", "`+`", "`{`"),
+    ] {
+        assert_refused(
+            source,
+            &[&format!("expected a trait (after {after}), found {found}")],
+        );
+    }
+    assert_parses("trait A: B + C { type I: D + E }\nfn f<T: A + B, U>() where T: A, U: B + C, {}");
+}
+
+#[test]
+fn a_path_needs_a_name_after_each_colons() {
+    for (source, found) in [
+        ("fn f() { x::«}»", "`}`"),
+        ("fn f() { g(x::«)» }", "`)`"),
+        ("fn f() { x::y::«(»1) }", "`(`"),
+        ("fn f() { let r = R:: «{» a: 1 } }", "`{`"),
+        ("fn f(x: Int::«)» {}", "`)`"),
+        ("fn f(x: Vec::«<»Int>) {}", "`<`"),
+        ("fn f<T: A::«>»() {}", "`>`"),
+        ("trait A: B:: «{» }", "`{`"),
+        ("import regex::\n«fn» f() {}", "`fn`"),
+        ("import a::b::«as» c", "`as`"),
+        ("module a::«»", "end of file"),
+        ("import a::«*»", "`*`"),
+    ] {
+        assert_refused(
+            source,
+            &[&format!("expected a name (after `::`), found {found}")],
+        );
+    }
+    assert_parses("import a::{b, c}\nimport a::b::{c}\nimport a::{}\nimport a::b as c");
+    // A line break does not end a path: the call is `x::println`'s.
+    assert_parses("fn f() { let a = x::\n println(1) }");
+}
+
+#[test]
+fn type_arguments_are_not_empty_and_close_no_other_list() {
+    assert_refused(
+        "fn f(x: Int<«>») {}",
+        &["expected a type (in type arguments), found `>`"],
+    );
+    assert_refused(
+        "fn f(x: Vec<Vec<«>>») {}",
+        &["expected a type (in type arguments), found `>>`"],
+    );
+    for source in [
+        "fn f(x: Vec<Int>«>») {}",
+        "fn f() { let x: Option<Int>«>» = None }",
+        // The next list is closed by its own `>`, not by the one too many.
+        "fn f(x: Vec<Int>«>», y: Vec<Int>, z: Vec<Vec<Int>>) {}",
+        // Brackets of another kind between the two lists.
+        "fn f(x: Vec<(Vec<Int>«>», Int)>) {}",
+        "fn f(x: Vec<fn(Vec<Int>«>») -> Int>) {}",
+        "fn f(x: Vec<[Vec<Int>«>»]>) {}",
+        // A trait's method with a body is read twice.
+        "trait A { fn m(self, x: Vec<Int>«>») {}\n fn n(self, y: Vec<Int>) {} }",
+    ] {
+        assert_refused(source, &["this `>` closes no list of type arguments"]);
+    }
+    // After an expression's `as`, a `>>` that closes one list is a shift,
+    // and the `<` before it a comparison.
+    assert_parses(
+        "fn f() { let a = x as Int < b >> 1\n g(x as Int < b, c >> 1)\n \
+         let d = x as Vec<Vec<Int>>\n let e = x as Int < b >> 1 & 3 }",
+    );
+    assert_refused(
+        "fn f() { x as Int < (b «<» c >> d) }",
+        &["expected `)` (in tuple type), found `<`"],
+    );
+    assert_parses(
+        "fn f(a: Vec<Vec<Int>>, b: Vec<Vec<Vec<Int>>>, c: Vec<Vec<Vec<Vec<Int>>>>) {}\n\
+         fn g(a: Vec<fn() -> Vec<Int>>, b: Vec<(Int, Vec<Int>)>, c: Vec<Vec<Int,>,>) {}\n\
+         fn h() { let a = 256 >> 2\n let b: Vec<Vec<Int>> = c >> d }",
+    );
+}
+
+/// The `?` after a `>>` is the whole type's, as it is after `> >`.
+#[test]
+fn a_question_mark_after_two_closed_lists_is_the_outer_types() {
+    let shape = |ty: &str| {
+        let (file, errs) = parse_str(&format!("fn f(x: {ty}) {{}}"));
+        assert!(errs.is_empty(), "{ty}: {errs:?}");
+        let nova_ast::Item::Function(f) = &file.items[0].value else {
+            panic!("a function")
+        };
+        // Which type holds the `?`, outermost first.
+        let mut words = String::new();
+        let mut at = &f.params[0].ty.value;
+        loop {
+            match at {
+                nova_ast::Type::Optional(inner) => {
+                    words.push('?');
+                    at = &inner.value;
+                }
+                nova_ast::Type::Path { args, .. } if !args.is_empty() => {
+                    words.push('<');
+                    at = &args[0].value;
+                }
+                _ => return words,
+            }
+        }
+    };
+    for (ty, want) in [
+        ("Vec<Vec<Int>>?", "?<<"),
+        ("Vec<Vec<Int> >?", "?<<"),
+        ("Vec<Vec<Int>?>", "<?<"),
+        ("Vec<Vec<Int>?>?", "?<?<"),
+        ("Vec<Vec<Vec<Int>>?>", "<?<<"),
+        ("Vec<Vec<Int?>>??", "??<<?"),
+    ] {
+        assert_eq!(shape(ty), want, "{ty}");
+    }
+}
+
+#[test]
+fn a_variants_fields_need_their_closing_parenthesis() {
+    for (source, found) in [
+        ("type T = | X(Int «|» Y", "`|`"),
+        ("type T = | X(Int\n«fn» main() {}", "`fn`"),
+        ("type T = | X(Int,«»", "end of file"),
+    ] {
+        assert_refused(
+            source,
+            &[&format!("expected `)` (in variant fields), found {found}")],
+        );
+    }
+    // A field that is no type is the one error.
+    assert_refused(
+        "type T = | X(Int, «|» Y",
+        &["expected type (in variant field type), found `|`"],
+    );
+    assert_parses("type T = | X() | Y(Int,) | Z(Int, Bool);");
+}
+
+#[test]
+fn an_impls_trait_is_a_name_with_no_type_arguments() {
+    for (source, shown) in [
+        ("impl «A<Int, String>» for Int {}", "impl A for Int"),
+        (
+            "impl «Into<String>» for Name { fn m(self) {} }",
+            "impl Into for Name",
+        ),
+        ("impl<T> «a::B<T>» for c::D {}", "impl a::B for c::D"),
+        ("impl<T> «A<T>» for Vec<T> {}", "impl A for …"),
+        ("impl «A<Int>» for (Int, Int) {}", "impl A for …"),
+    ] {
+        assert_refused(
+            source,
+            &[&format!("a trait takes no type arguments: write `{shown}`")],
+        );
+    }
+    for source in [
+        "impl «[A]» for Int {}",
+        "impl «A?» for Int {}",
+        "impl «&A» for Int {}",
+        "impl «(A, B)» for Int {}",
+        "impl «fn() -> A» for Int {}",
+        // The body is read, for its own errors, and what follows it.
+        "impl «[A]» for Int { fn m(self) -> Int { 1 } }\nfn main() {}",
+        "fn main() {\n impl «[A]» for Int { fn m(self) {} }\n let x = { 1 }\n}",
+        "fn main() { impl «[A]» for Int {} }",
+        "impl «[A]» for Int {}",
+    ] {
+        assert_refused(source, &["expected a trait's name before `for`"]);
+    }
+    assert_refused(
+        "impl «[A]» for Int { fn m(self) { «=» } }",
+        &[
+            "expected a trait's name before `for`",
+            "expected expression (in statement), found `=`",
+        ],
+    );
+    // Not closed: the text after it no longer vanishes without a word.
+    assert_refused(
+        "impl «[A]» for Int {\nfn m(self) {}\n«»",
+        &[
+            "expected a trait's name before `for`",
+            "expected `}` (in impl block), found end of file",
+        ],
+    );
+    let (file, _) = parse_str("impl [A] for Int { fn m(self) {} }\nfn main() {}");
+    assert_eq!(file.items.len(), 1);
+    assert_parses("impl A for Vec<Int> {}\nimpl Vec<Int> {}\nimpl a::A for [Int] {}");
+}
+
+#[test]
+fn a_range_pattern_has_both_its_ends() {
+    let both = "a range pattern needs a number or a character at both ends: write `1..=9`, \
+                or `n if n >= 1` for no upper end";
+    for pattern in [
+        "1.. «=>» 1",
+        "1..= «=>» 1",
+        "'a'..= «=>» 1",
+        "Some(1..«)» => 1",
+        "(1..=«,» 2) => 1",
+        "1.. «|» 2 => 1",
+        "1.. «if» true => 1",
+    ] {
+        assert_refused(&format!("fn f() {{ match x {{ {pattern} }} }}"), &[both]);
+    }
+    for (pattern, second) in [
+        ("1..«N» => 1", "identifier"),
+        ("1..=«N» => 1", "identifier"),
+        ("1.. «=»2 => 1", "`=`"),
+        ("1..«'a'» => 1", "char literal"),
+        ("'a'..=«3» => 1", "integer literal"),
+    ] {
+        let source = format!("fn f() {{ match x {{ {pattern} }} }}").replace(['«', '»'], "");
+        let (_, errs) = parse_str(&source);
+        assert_eq!(errs[0].to_string(), both, "{source}");
+        assert_eq!(
+            errs[1].to_string(),
+            format!("expected `=>` (in match arm), found {second}"),
+            "{source}"
+        );
+        assert_eq!(errs[0].span().start, errs[1].span().start);
+    }
+    // Both ends are written: what is wrong is that a pattern has no `-`,
+    // said once, and where nothing else would be too: `let 1` and `-1 = n`
+    // are two statements.
+    let negative = "a pattern has no negative numbers: use a guard, such as \
+                    `n if n >= -5 && n <= -1`";
+    for source in [
+        "fn f() { match x { 0..=«-»1 => 1 } }",
+        "fn f() { match x { 1..«-»1 => 1 } }",
+        "fn f() { match x { 'a'..=«-»1 => 1 } }",
+        "fn f() { match x { Some(1..«-»1) => 1 } }",
+        "fn f() { let 1..«-»1 = n }",
+        "fn f() { let 1..=«-»1 = n }",
+        "fn f() { let (a, 1..«-»1) = n }",
+    ] {
+        assert_refused(source, &[negative]);
+    }
+    assert_parses(
+        "fn f() { match x { 1..2 => 1\n 1..=2 | 5..=9 => 1\n 'a'..='z' => 1\n 3 => 1\n _ => 1 } }",
+    );
+}
+
+/// Each malformed form at the end of the file, nested and many times over:
+/// the parser ends, with at least one error and at most a few for each.
+#[test]
+fn malformed_text_ends_and_does_not_cascade() {
+    let forms = [
+        "fn f<T(x: T) {}\n",
+        "fn f<>() {}\n",
+        "trait A: {}\n",
+        "trait A: B + {}\n",
+        "fn f() { let a = x:: }\n",
+        "fn f(x: Int<>) {}\n",
+        "fn f(x: Vec<Int>>) {}\n",
+        "type T = | X(Int\n",
+        "impl A<Int> for Int {}\n",
+        "impl [A] for Int {}\n",
+        "fn f() { match x { 1.. => 1 } }\n",
+    ];
+    for form in forms {
+        let (_, errs) = parse_str(&form.repeat(200));
+        assert_eq!(errs.len(), 200, "{form}: {:?}", &errs[..2]);
+        // Cut off after each of its characters.
+        for (end, _) in form.char_indices() {
+            let _ = parse_str(&form[..end]);
+        }
+    }
+    let nested = format!("fn f(x: {}Int{}) {{}}", "Vec<".repeat(61), ">".repeat(62));
+    let (_, errs) = parse_str(&nested);
+    assert_eq!(errs.len(), 1, "{errs:?}");
+    let nested = format!("fn f(x: {}{}) {{}}", "Vec<".repeat(60), ">".repeat(60));
+    let (_, errs) = parse_str(&nested);
+    assert_eq!(errs.len(), 1, "{errs:?}");
+}
diff --git a/selfhost/src/parser_tests.nova b/selfhost/src/parser_tests.nova
index e0adaae3..099a2daf 100644
--- a/selfhost/src/parser_tests.nova
+++ b/selfhost/src/parser_tests.nova
@@ -181,6 +181,21 @@ fn one_hundred_and_twenty_eight_parentheses_parse_and_129_are_p0002() {
     assert_eq(dump_ast(parenthesised(129)), expected)
 }
 
+@test
+fn a_failure_where_an_error_was_given_before_the_crossing_lets_it_stand() {
+    // The cast's type passes the limit after an error, and is read again as
+    // comparisons, which fail at that error's `>`: P0002 stands beside it.
+    let deep = "(".repeat(127) + "1" + ")".repeat(127)
+    let expected = ast_lines(
+        [
+            "(File)",
+            "PARSE 19 20 expected a type (in type arguments), found `>`",
+            "PARSE 150 151 this is nested too deeply (more than 128 levels)",
+        ],
+    )
+    assert_eq(dump_ast("fn f() { x as A<(B<>), " + deep + "> }\n"), expected)
+}
+
 @test
 fn attributes_take_strings_and_go_before_members() {
     // An attribute's argument is an identifier or a string, plain or raw,
@@ -258,3 +273,180 @@ fn an_attributes_missing_name_and_missing_paren_say_in_once() {
     )
     assert_eq(dump_ast("@x(a\nfn main() { }\n"), expected)
 }
+
+/// The parse errors of `source`, as a dump lists them.
+fn parse_errors(source: String) -> String {
+    let mut errors = StringBuilder::new()
+    for line in dump_ast(source).split("\n") {
+        if line.starts_with("PARSE ") {
+            errors.push(line)
+            errors.push("\n")
+        }
+    }
+    errors.to_string()
+}
+
+@test
+fn a_type_parameter_list_needs_a_name_and_its_closing_bracket() {
+    // A `>` that is missing is said once, and not after a missing name.
+    assert_eq(
+        parse_errors("fn f<T(x: T) {}"),
+        "PARSE 6 7 expected `>` (in type parameters), found `(`\n",
+    )
+    assert_eq(
+        parse_errors("fn f<T"),
+        "PARSE 6 6 expected `>` (in type parameters), found end of file\n",
+    )
+    assert_eq(
+        parse_errors("fn f<T: A<Int>>(x: T)"),
+        "PARSE 9 10 expected `>` (in type parameters), found `<`\n",
+    )
+    assert_eq(
+        parse_errors("fn f<T, (x: T) {}"),
+        "PARSE 8 9 expected identifier (in type parameter), found `(`\n",
+    )
+    assert_eq(
+        parse_errors("fn f<>() {}"),
+        "PARSE 5 6 expected identifier (in type parameter), found `>`\n",
+    )
+    assert_eq(
+        parse_errors("trait A { fn m<T(self) {} }"),
+        "PARSE 16 17 expected `>` (in type parameters), found `(`\n",
+    )
+    assert_eq(parse_errors("fn f<T,>() {}"), "")
+}
+
+@test
+fn a_bound_needs_a_trait_and_a_path_a_name() {
+    // An import's `::` before `{` is the one that needs no name.
+    assert_eq(parse_errors("fn f<T:>() {}"), "PARSE 7 8 expected a trait (after `:`), found `>`\n")
+    assert_eq(
+        parse_errors("trait A: B + { }"),
+        "PARSE 13 14 expected a trait (after `+`), found `{`\n",
+    )
+    assert_eq(
+        parse_errors("trait A { type I: }"),
+        "PARSE 18 19 expected a trait (after `:`), found `}`\n",
+    )
+    assert_eq(
+        parse_errors("fn f() { x::y:: }"),
+        "PARSE 16 17 expected a name (after `::`), found `}`\n",
+    )
+    assert_eq(
+        parse_errors("fn f() { let r = R:: { a: 1 } }"),
+        "PARSE 21 22 expected a name (after `::`), found `{`\n",
+    )
+    assert_eq(
+        parse_errors("import a::b::as c"),
+        "PARSE 13 15 expected a name (after `::`), found `as`\n",
+    )
+    assert_eq(parse_errors("import a::{b}\nimport a::{}"), "")
+}
+
+@test
+fn type_arguments_are_not_empty_and_close_no_other_list() {
+    // The `>>` that closes one list and no other is an error at its second
+    // half, inside other brackets and in a method that is read twice too.
+    assert_eq(
+        parse_errors("fn f(x: Int<>) {}"),
+        "PARSE 12 13 expected a type (in type arguments), found `>`\n",
+    )
+    assert_eq(
+        parse_errors("fn f(x: Vec<Int>>, y: Vec<Vec<Int>>) {}"),
+        "PARSE 16 17 this `>` closes no list of type arguments\n",
+    )
+    assert_eq(
+        parse_errors("fn f(x: Vec<(Vec<Int>>, Int)>) {}"),
+        "PARSE 21 22 this `>` closes no list of type arguments\n",
+    )
+    assert_eq(
+        parse_errors("trait A { fn m(self, x: Vec<Int>>) {}\n fn n(self, y: Vec<Int>) {} }"),
+        "PARSE 32 33 this `>` closes no list of type arguments\n",
+    )
+    assert_eq(parse_errors("fn f(a: Vec<Vec<Vec<Int>>>, b: Vec<fn() -> Vec<Int>>) {}"), "")
+    // After an expression's `as` it is a shift, and the `<` a comparison.
+    assert_eq(
+        parse_errors(
+            "fn f() { let a = x as Int < b >> 1\n g(x as Int < b, c >> 1)\n let d = x as Vec<Vec<Int>> }",
+        ),
+        "",
+    )
+}
+
+@test
+fn a_question_mark_after_two_closed_lists_is_the_outer_types() {
+    let glued = dump_ast("fn f(x: Vec<Vec<Int>>?) {}")
+    assert(glued.contains("(Type.Optional 8..22"), glued)
+    assert(!glued.contains("(Type.Optional 12"), glued)
+    let inner = dump_ast("fn f(x: Vec<Vec<Int>?>) {}")
+    assert(inner.contains("(Type.Optional 12..21"), inner)
+}
+
+@test
+fn a_variants_fields_need_their_closing_parenthesis() {
+    assert_eq(
+        parse_errors("type T = | X(Int | Y"),
+        "PARSE 17 18 expected `)` (in variant fields), found `|`\n",
+    )
+    assert_eq(
+        parse_errors("type T = | X(Int, | Y"),
+        "PARSE 18 19 expected type (in variant field type), found `|`\n",
+    )
+    assert_eq(parse_errors("type T = | X(Int,) | Y()"), "")
+}
+
+@test
+fn an_impls_trait_is_a_name_with_no_type_arguments() {
+    // The `impl` with no trait's name is read to its end and left out, at the
+    // top and in a block.
+    assert_eq(
+        parse_errors("impl a::B<Int> for c::D {}"),
+        "PARSE 5 14 a trait takes no type arguments: write `impl a::B for c::D`\n",
+    )
+    assert_eq(
+        parse_errors("impl<T> A<T> for Vec<T> {}"),
+        "PARSE 8 12 a trait takes no type arguments: write `impl A for …`\n",
+    )
+    assert_eq(
+        parse_errors("impl [A] for Int { fn m(self) -> Int { = } }\nfn main() {}"),
+        "PARSE 5 8 expected a trait's name before `for`\nPARSE 39 40 expected expression (in statement), found `=`\n",
+    )
+    assert_eq(
+        parse_errors("fn main() {\n impl (A, B) for Int { fn m(self) {} }\n let x = { 1 }\n}"),
+        "PARSE 18 24 expected a trait's name before `for`\n",
+    )
+}
+
+@test
+fn a_range_pattern_has_both_its_ends() {
+    assert_eq(
+        parse_errors("fn f() { match x { 1.. => 1 } }"),
+        "PARSE 23 25 a range pattern needs a number or a character at both ends: write `1..=9`, or `n if n >= 1` for no upper end\n",
+    )
+    assert_eq(
+        parse_errors("fn f() { match x { (1..=, 2) => 1 } }"),
+        "PARSE 24 25 a range pattern needs a number or a character at both ends: write `1..=9`, or `n if n >= 1` for no upper end\n",
+    )
+    assert_eq(
+        parse_errors("fn f() { match x { 'a'..= => 1 } }"),
+        "PARSE 26 28 a range pattern needs a number or a character at both ends: write `1..=9`, or `n if n >= 1` for no upper end\n",
+    )
+    assert_eq(
+        parse_errors("fn f() { match x { 1..N => 1 } }"),
+        "PARSE 22 23 a range pattern needs a number or a character at both ends: write `1..=9`, or `n if n >= 1` for no upper end\nPARSE 22 23 expected `=>` (in match arm), found identifier\n",
+    )
+    assert_eq(
+        parse_errors("fn f() { match x { 1.. =2 => 1 } }"),
+        "PARSE 23 24 a range pattern needs a number or a character at both ends: write `1..=9`, or `n if n >= 1` for no upper end\nPARSE 23 24 expected `=>` (in match arm), found `=`\n",
+    )
+    // Both ends are written: what is wrong is that a pattern has no `-`.
+    assert_eq(
+        parse_errors("fn f() { match x { 0..=-1 => 1 } }"),
+        "PARSE 23 24 a pattern has no negative numbers: use a guard, such as `n if n >= -5 && n <= -1`\n",
+    )
+    assert_eq(
+        parse_errors("fn f() { let 1..-1 = n }"),
+        "PARSE 16 17 a pattern has no negative numbers: use a guard, such as `n if n >= -5 && n <= -1`\n",
+    )
+    assert_eq(parse_errors("fn f() { match x { 1..2 | 3..=4 => 1\n 'a'..='z' => 2 } }"), "")
+}
````

- [ ] **Step 2: Their reds.** Three calls, the first two whole test binaries
  and the differentials that read the new cases, as the split ran them:

  ```sh
  pick t6-red "159 15 1 5" --test layout --test depth --test parser_tests --test fmt --test lsp
  pick t6-red-sh "7 1 0 1" --test selfhost -- the_fixed_cases the_corpus_dumps the_edge the_deep the_selfhost_tests_pass the_hir_dumps_agree_on_the_cases
  ntests t6-red "130 8"
  ```

  Expected: each `ok`. The first names 15, every new or changed Rust test:
  - ten of `parser_tests`: `a_type_parameter_list_needs_its_closing_bracket`,
    `an_empty_type_parameter_list_is_refused`,
    `a_bound_needs_a_trait_after_its_colon_and_each_plus`,
    `a_path_needs_a_name_after_each_colons`,
    `type_arguments_are_not_empty_and_close_no_other_list`,
    `a_variants_fields_need_their_closing_parenthesis`,
    `an_impls_trait_is_a_name_with_no_type_arguments` and
    `a_range_pattern_has_both_its_ends` (no error, `left: []`, where one is
    wanted), `malformed_text_ends_and_does_not_cascade` (too few errors: "out
    of range for slice of length 0"), and
    `a_question_mark_after_two_closed_lists_is_the_outer_types` (the `?` goes
    to the inner list);
  - `a_failure_where_an_error_was_given_before_the_crossing_lets_it_stand`
    (`depth`, no error); `an_impl_whose_trait_has_type_arguments_is_refused`
    (it is formatted) and
    `an_optional_type_that_ends_in_two_lists_keeps_its_question_mark` ("the
    AST changed"), both of `layout`;
    `a_file_with_a_syntax_error_is_left_untouched_and_the_rest_are_formatted`
    (`fmt`, exit 0 where 2 is wanted, on `let 1..-1 = n`);
    `completion_after_a_path_with_no_name_yet_offers_the_variants` (`lsp`, no
    P0001).

  The second names `the_selfhost_tests_pass`, and with it the eight of N's
  own that failed, since its message holds N's whole run; the third names the
  same eight:
  - `a_type_parameter_list_needs_a_name_and_its_closing_bracket`,
    `a_bound_needs_a_trait_and_a_path_a_name`,
    `type_arguments_are_not_empty_and_close_no_other_list`,
    `a_question_mark_after_two_closed_lists_is_the_outer_types`,
    `a_variants_fields_need_their_closing_parenthesis`,
    `an_impls_trait_is_a_name_with_no_type_arguments`,
    `a_range_pattern_has_both_its_ends` and
    `a_failure_where_an_error_was_given_before_the_crossing_lets_it_stand`.

  Green before the code: the differential over the 30 new cases, and that
  alone, since both compilers took such text alike.
- [ ] **Step 3: The code.** `patch_block t6-code`, then `build t6`.
  Expected: the 45 files; `exit 0, 0 warnings`.

<!-- patch t6-code -->
````diff
diff --git a/crates/nova-fmt/src/print/item.rs b/crates/nova-fmt/src/print/item.rs
index 3d198126..1af989bf 100644
--- a/crates/nova-fmt/src/print/item.rs
+++ b/crates/nova-fmt/src/print/item.rs
@@ -403,10 +403,6 @@ impl<'s, 't> Printer<'s, 't> {
             text(" "),
         ];
         if let Some(tr) = &i.trait_ {
-            // As written: the parser keeps the trait's path but drops its
-            // type arguments (`grammar.rs:2511-2515`), so `impl Into<String>
-            // for X` printed from the AST would lose `<String>`, and the
-            // self-check could not notice.
             head.push(self.leading(tr.span.start));
             head.push(self.verbatim(tr.span));
             head.push(text(" for "));
diff --git a/crates/nova-parser/src/grammar.rs b/crates/nova-parser/src/grammar.rs
index e0122cbf..2eee4fd8 100644
--- a/crates/nova-parser/src/grammar.rs
+++ b/crates/nova-parser/src/grammar.rs
@@ -73,6 +73,19 @@ struct Parser<'a> {
     /// into one token, so closing an inner list splits it: one `>` closes the
     /// inner list now, the remainder is recorded here for the enclosing list.
     pending_gt: usize,
+    /// How many lists of type arguments are open around the cursor, back to
+    /// the innermost bracket of another kind: a `>>` closes two of them.
+    open_args: usize,
+    /// The type after an expression's `as` is being read, where a `<` may be
+    /// a comparison: a `>>` that would close one list and no other is then a
+    /// shift.
+    in_cast: bool,
+    /// The token at which [`Parser::expected_once`], or
+    /// [`Parser::half_open_range`] at a `-`, gave its error.
+    told: Option<usize>,
+    /// An `impl` was read to its end and left out of the tree, so there is
+    /// nothing to skip after it. The loop that reads the items takes it.
+    left_out: bool,
     /// The names of top-level items that failed to parse after their names
     /// were read: `fn f(x: Int {` drops `f` (spec
     /// `docs/superpowers/specs/2026-10-08-phase-3-2-lsp-core-design.md`
@@ -115,6 +128,10 @@ impl<'a> Parser<'a> {
             no_struct_literal: false,
             stmt_ctx: false,
             pending_gt: 0,
+            open_args: 0,
+            in_cast: false,
+            told: None,
+            left_out: false,
             dropped: Vec::new(),
             splits: Vec::new(),
             halt: None,
@@ -372,16 +389,36 @@ impl<'a> Parser<'a> {
         if std::mem::discriminant(self.peek()) == std::mem::discriminant(tok) {
             Some(self.advance())
         } else {
-            let span = self.peek_span();
-            self.errors.push(ParseError::Expected {
-                expected: format!("{} (in {})", tok.description(), ctx),
-                found: self.peek().description().to_owned(),
-                span,
-            });
+            self.expected(&format!("{} (in {})", tok.description(), ctx));
             None
         }
     }
 
+    /// "expected `what`, found …" at the token at the cursor, unless an error
+    /// there has said so ([`Parser::expected_once`]).
+    fn expected(&mut self, what: &str) {
+        if self.told == Some(self.pos) {
+            return;
+        }
+        self.errors.push(ParseError::Expected {
+            expected: what.to_owned(),
+            found: self.peek().description().to_owned(),
+            span: self.peek_span(),
+        });
+    }
+
+    /// [`Parser::expected`] for text that the parser then reads on from as
+    /// if `what` were there: the one error of that kind at this token,
+    /// before or after (6.7c0 spec §3.7). `fn f<T: A<Int>>(x: T)` lacks a
+    /// `>` before its second `<`, and is not told that it lacks a `(` too.
+    fn expected_once(&mut self, what: &str) {
+        let here = self.peek_span();
+        if self.errors.last().map(ParseError::span) != Some(here) {
+            self.expected(what);
+        }
+        self.told = Some(self.pos);
+    }
+
     fn is_at_end(&self) -> bool {
         matches!(self.peek(), Token::Eof)
     }
@@ -607,6 +644,7 @@ impl<'a> Parser<'a> {
             let start = self.pos;
             match self.try_parse_item() {
                 Some(item) => items.push(item),
+                None if std::mem::take(&mut self.left_out) => {}
                 None => {
                     self.note_dropped_item(start);
                     // Progress, guaranteed here rather than assumed from the
@@ -790,11 +828,7 @@ impl<'a> Parser<'a> {
                 AttrArgParse::Arg(AttrArg::Str(Spanned::new(text, start.merge(end))))
             }
             _ => {
-                self.errors.push(ParseError::Expected {
-                    expected: "identifier or string (in attribute arguments)".into(),
-                    found: self.peek().description().to_owned(),
-                    span: start,
-                });
+                self.expected("identifier or string (in attribute arguments)");
                 AttrArgParse::Missing
             }
         }
@@ -875,18 +909,14 @@ impl<'a> Parser<'a> {
                 Item::Function(func)
             }
             _ => {
-                let span = self.peek_span();
                 if let Some(first) = docs.first() {
                     // Docs with no item after them (spec §4).
                     self.misplaced_doc(first.span);
                     return None;
                 }
-                self.errors.push(ParseError::Expected {
-                    expected: "item (fn, record, type, trait, impl, const, import, module, extern)"
-                        .into(),
-                    found: self.peek().description().to_owned(),
-                    span,
-                });
+                self.expected(
+                    "item (fn, record, type, trait, impl, const, import, module, extern)",
+                );
                 return None;
             }
         };
@@ -1044,7 +1074,8 @@ impl<'a> Parser<'a> {
         }
         self.advance(); // <
         let mut params = Vec::new();
-        while !self.check(&Token::Gt) && !self.is_at_end() {
+        // `<>` holds no name, which is an error; `<T,>` is right.
+        while params.is_empty() || (!self.check(&Token::Gt) && !self.is_at_end()) {
             let name = match self.parse_ident("type parameter") {
                 Some(n) => n,
                 None => break,
@@ -1058,22 +1089,28 @@ impl<'a> Parser<'a> {
                 break;
             }
         }
-        self.eat(&Token::Gt);
+        if self.eat(&Token::Gt).is_none() {
+            self.expected_once("`>` (in type parameters)");
+        }
         params
     }
 
+    /// The traits after a `:`, one or more, with a `+` between them.
     fn parse_trait_bounds(&mut self) -> Vec<Spanned<Path>> {
         let mut bounds = Vec::new();
+        let mut after = "`:`";
         loop {
             let span = self.peek_span();
-            if let Some(path) = self.try_parse_path() {
+            if let Some(path) = self.try_parse_path(false) {
                 bounds.push(Spanned::new(path, span));
             } else {
+                self.expected_once(&format!("a trait (after {after})"));
                 break;
             }
             if self.eat(&Token::Plus).is_none() {
                 break;
             }
+            after = "`+`";
         }
         bounds
     }
@@ -1192,7 +1229,9 @@ impl<'a> Parser<'a> {
                             break;
                         }
                     }
-                    self.eat(&Token::RParen);
+                    if self.eat(&Token::RParen).is_none() {
+                        self.expected_once("`)` (in variant fields)");
+                    }
                 }
                 variants.push(Variant {
                     docs,
@@ -1271,6 +1310,7 @@ impl<'a> Parser<'a> {
                     // Roll back and parse as full function.
                     self.pos = saved_pos;
                     self.errors.truncate(saved_errors_len);
+                    self.told = None;
                     let func_vis = Visibility::Private;
                     if let Some(mut func) = self.parse_function(func_vis) {
                         func.docs = docs;
@@ -1309,12 +1349,37 @@ impl<'a> Parser<'a> {
         // We need lookahead to distinguish. Try to parse a type; if followed
         // by `for`, treat it as the trait path.
         let first_ty = self.parse_type("impl target")?;
+        let mut named = true;
         let (trait_, ty) = if self.eat(&Token::For).is_some() {
             let for_ty = self.parse_type("impl target type")?;
             // Convert first_ty (Type) to a path for the trait
-            let trait_path = type_to_path(&first_ty)?;
             let trait_span = first_ty.span;
-            (Some(Spanned::new(trait_path, trait_span)), for_ty)
+            match first_ty.value {
+                Type::Path { path, args } => {
+                    if !args.is_empty() {
+                        let message = format!(
+                            "a trait takes no type arguments: write `impl {} for {}`",
+                            path_text(&path),
+                            type_text(&for_ty.value),
+                        );
+                        self.errors.push(ParseError::Custom {
+                            message,
+                            span: trait_span,
+                        });
+                    }
+                    (Some(Spanned::new(path, trait_span)), for_ty)
+                }
+                _ => {
+                    // The body is read all the same, for its own errors, and
+                    // the `impl` is then left out of the tree.
+                    self.errors.push(ParseError::Custom {
+                        message: "expected a trait's name before `for`".into(),
+                        span: trait_span,
+                    });
+                    named = false;
+                    (None, for_ty)
+                }
+            }
         } else {
             (None, first_ty)
         };
@@ -1342,12 +1407,7 @@ impl<'a> Parser<'a> {
                     // Attributes with no member after them: the error the
                     // fallthrough arm below gives, without consuming the
                     // `}` that closes the impl.
-                    let span = self.peek_span();
-                    self.errors.push(ParseError::Expected {
-                        expected: "fn or const inside impl".into(),
-                        found: self.peek().description().to_owned(),
-                        span,
-                    });
+                    self.expected("fn or const inside impl");
                 }
                 continue;
             }
@@ -1409,12 +1469,7 @@ impl<'a> Parser<'a> {
                     }
                 }
                 _ => {
-                    let span = self.peek_span();
-                    self.errors.push(ParseError::Expected {
-                        expected: "fn or const inside impl".into(),
-                        found: self.peek().description().to_owned(),
-                        span,
-                    });
+                    self.expected("fn or const inside impl");
                     // Consume the offending token before syncing. This is the
                     // arm's half of the loop invariant above, and it is not
                     // optional: `sync_to_item_boundary` breaks at any of ten
@@ -1433,6 +1488,10 @@ impl<'a> Parser<'a> {
             }
         }
         self.expect(&Token::RBrace, "impl block")?;
+        if !named {
+            self.left_out = true;
+            return None;
+        }
         Some(ImplBlock {
             docs: Vec::new(),
             attrs: Vec::new(),
@@ -1465,7 +1524,7 @@ impl<'a> Parser<'a> {
 
     fn parse_import(&mut self) -> Option<Import> {
         let start = self.peek_span();
-        let path = self.parse_path("import path")?;
+        let path = self.parse_path("import path", true)?;
         let path_span = start.merge(
             self.tokens
                 .get(self.pos.saturating_sub(1))
@@ -1503,7 +1562,7 @@ impl<'a> Parser<'a> {
 
     fn parse_module(&mut self) -> Option<Module> {
         let start = self.peek_span();
-        let path = self.parse_path("module path")?;
+        let path = self.parse_path("module path", false)?;
         let span = start.merge(
             self.tokens
                 .get(self.pos.saturating_sub(1))
@@ -1589,7 +1648,8 @@ impl<'a> Parser<'a> {
     fn parse_optional_chain(&mut self, start: Span, ctx: &str) -> Option<Spanned<Type>> {
         let mut ty = self.parse_type_atom(ctx)?;
         let mut first = true;
-        while self.eat(&Token::Question).is_some() {
+        // After a split `>>`, the `?` is of the list its other `>` closes.
+        while self.pending_gt == 0 && self.eat(&Token::Question).is_some() {
             if !first && !self.deeper() {
                 return None;
             }
@@ -1604,6 +1664,15 @@ impl<'a> Parser<'a> {
         Some(ty)
     }
 
+    /// `parse_type` between brackets that are not `<` and `>`, where no list
+    /// of type arguments around them can close.
+    fn parse_type_in_brackets(&mut self, ctx: &str) -> Option<Spanned<Type>> {
+        let open_args = std::mem::take(&mut self.open_args);
+        let ty = self.parse_type(ctx);
+        self.open_args = open_args;
+        ty
+    }
+
     fn parse_type_atom(&mut self, ctx: &str) -> Option<Spanned<Type>> {
         let start = self.peek_span();
         match self.peek().clone() {
@@ -1635,7 +1704,7 @@ impl<'a> Parser<'a> {
             }
             Token::LBracket => {
                 self.advance();
-                let inner = self.parse_type(ctx)?;
+                let inner = self.parse_type_in_brackets(ctx)?;
                 self.expect(&Token::RBracket, "array type")?;
                 let end = self
                     .tokens
@@ -1655,7 +1724,7 @@ impl<'a> Parser<'a> {
                         .unwrap_or(start);
                     return Some(Spanned::new(Type::Tuple(vec![]), start.merge(end)));
                 }
-                let first = self.parse_type(ctx)?;
+                let first = self.parse_type_in_brackets(ctx)?;
                 if self.eat(&Token::RParen).is_some() {
                     // Single-element paren — not a tuple, just the type
                     let end = self
@@ -1668,7 +1737,7 @@ impl<'a> Parser<'a> {
                 // Tuple
                 let mut elems = vec![first];
                 while self.eat(&Token::Comma).is_some() && !self.check(&Token::RParen) {
-                    if let Some(t) = self.parse_type(ctx) {
+                    if let Some(t) = self.parse_type_in_brackets(ctx) {
                         elems.push(t);
                     }
                 }
@@ -1685,7 +1754,7 @@ impl<'a> Parser<'a> {
                 self.expect(&Token::LParen, "fn type params")?;
                 let mut params = Vec::new();
                 while !self.check(&Token::RParen) && !self.is_at_end() {
-                    if let Some(t) = self.parse_type(ctx) {
+                    if let Some(t) = self.parse_type_in_brackets(ctx) {
                         params.push(t);
                     }
                     if self.eat(&Token::Comma).is_none() {
@@ -1709,7 +1778,7 @@ impl<'a> Parser<'a> {
                 ))
             }
             Token::Ident(_) | Token::SelfUpper => {
-                let path = self.parse_path(ctx)?;
+                let path = self.parse_path(ctx, false)?;
                 // Generic args `<T, U>`
                 let args = self.parse_generic_args_opt(ctx);
                 let end = self
@@ -1720,12 +1789,7 @@ impl<'a> Parser<'a> {
                 Some(Spanned::new(Type::Path { path, args }, start.merge(end)))
             }
             _ => {
-                let span = self.peek_span();
-                self.errors.push(ParseError::Expected {
-                    expected: format!("type (in {})", ctx),
-                    found: self.peek().description().to_owned(),
-                    span,
-                });
+                self.expected(&format!("type (in {})", ctx));
                 None
             }
         }
@@ -1739,7 +1803,8 @@ impl<'a> Parser<'a> {
 
     /// Consume one closing `>`. A glued `>>` token yields one `>` now and
     /// records the other in `pending_gt` for the enclosing list, so
-    /// `Option<Option<Int>>` closes correctly. Returns false if not at a `>`.
+    /// `Option<Option<Int>>` closes correctly; with no enclosing list open,
+    /// the other is an error. Returns false if not at a `>` that closes one.
     fn eat_generic_close(&mut self) -> bool {
         if self.pending_gt > 0 {
             self.pending_gt -= 1;
@@ -1750,9 +1815,18 @@ impl<'a> Parser<'a> {
                 self.advance();
                 true
             }
+            // After an expression's `as`, a shift, and the `<` a comparison.
+            Token::GtGt if self.in_cast && self.open_args == 1 => false,
             Token::GtGt => {
-                self.advance();
-                self.pending_gt += 1;
+                let span = self.advance().span;
+                if self.open_args > 1 {
+                    self.pending_gt += 1;
+                } else {
+                    self.errors.push(ParseError::Custom {
+                        message: "this `>` closes no list of type arguments".into(),
+                        span: Span::new(span.start + 1, span.end, span.file),
+                    });
+                }
                 true
             }
             _ => false,
@@ -1769,6 +1843,7 @@ impl<'a> Parser<'a> {
     fn roll_back(&mut self, pos: usize, pending_gt: usize, too_deep: Option<(usize, Span)>) {
         if let (None, Some((errors, span))) = (too_deep, self.too_deep) {
             self.errors.truncate(errors);
+            self.told = None;
             self.rolled_back = Some((errors, span, self.pos));
         }
         self.pos = pos;
@@ -1780,6 +1855,15 @@ impl<'a> Parser<'a> {
         if !self.check(&Token::Lt) {
             return Vec::new();
         }
+        self.open_args += 1;
+        let args = self.parse_generic_args(ctx);
+        self.open_args -= 1;
+        args
+    }
+
+    /// The type arguments from the `<` at the cursor; none, with the cursor
+    /// still there, if they do not parse as such.
+    fn parse_generic_args(&mut self, ctx: &str) -> Vec<Spanned<Type>> {
         // Peek ahead: if next after `<` looks like a type, treat as generic args.
         // Otherwise this `<` might be a comparison operator.
         let saved = self.pos;
@@ -1787,6 +1871,9 @@ impl<'a> Parser<'a> {
         let saved_deep = self.too_deep;
         self.advance(); // consume `<`
         let mut args = Vec::new();
+        if self.at_generic_close() {
+            self.expected_once("a type (in type arguments)");
+        }
         while !self.at_generic_close() && !self.is_at_end() {
             if let Some(t) = self.parse_type(ctx) {
                 args.push(t);
@@ -1864,7 +1951,7 @@ impl<'a> Parser<'a> {
                         stmts.push(stmt);
                     }
                 }
-            } else {
+            } else if !std::mem::take(&mut self.left_out) {
                 self.sync_to_stmt_boundary();
             }
         }
@@ -2281,7 +2368,10 @@ impl<'a> Parser<'a> {
                 if !self.deeper() {
                     return None;
                 }
-                let ty = self.parse_type_here(ctx)?;
+                self.in_cast = true;
+                let ty = self.parse_type_here(ctx);
+                self.in_cast = false;
+                let ty = ty?;
                 let span = start.merge(ty.span);
                 expr = Spanned::new(
                     Expr::Cast {
@@ -2483,11 +2573,7 @@ impl<'a> Parser<'a> {
                         // editor can complete after the `.` (spec
                         // docs/superpowers/specs/2026-10-08-phase-3-2-lsp-core-design.md
                         // §3.4). The error is the one `parse_ident` reports.
-                        self.errors.push(ParseError::Expected {
-                            expected: "identifier (in field access)".to_owned(),
-                            found: self.peek().description().to_owned(),
-                            span: self.peek_span(),
-                        });
+                        self.expected("identifier (in field access)");
                         let dot_end = self.tokens[self.pos - 1].span.end;
                         let gap = Span::new(dot_end, dot_end, self.file);
                         expr = Spanned::new(
@@ -2657,7 +2743,7 @@ impl<'a> Parser<'a> {
 
             // Path or record literal
             Token::Ident(_) | Token::SelfLower | Token::SelfUpper => {
-                let path = self.parse_path(ctx)?;
+                let path = self.parse_path(ctx, false)?;
                 let path_end = self
                     .tokens
                     .get(self.pos.saturating_sub(1))
@@ -2674,12 +2760,7 @@ impl<'a> Parser<'a> {
             }
 
             _ => {
-                let span = self.peek_span();
-                self.errors.push(ParseError::Expected {
-                    expected: format!("expression (in {})", ctx),
-                    found: self.peek().description().to_owned(),
-                    span,
-                });
+                self.expected(&format!("expression (in {})", ctx));
                 None
             }
         }
@@ -3211,6 +3292,29 @@ impl<'a> Parser<'a> {
         Some(pat)
     }
 
+    /// P0001 at the token where a range pattern's upper end should be; its
+    /// lower end alone is then the pattern, so what follows reads as before.
+    /// A `-` there is no end that is missing, but one no pattern can have:
+    /// it has an error of its own, the one error at the `-`. Without one,
+    /// `let 1..-1 = n` was `let 1` and `-1 = n`, and `nova fmt` wrote that.
+    fn half_open_range(&mut self) {
+        let negative = self.check(&Token::Minus);
+        let message = if negative {
+            "a pattern has no negative numbers: use a guard, such as \
+             `n if n >= -5 && n <= -1`"
+        } else {
+            "a range pattern needs a number or a character at both ends: write \
+             `1..=9`, or `n if n >= 1` for no upper end"
+        };
+        self.errors.push(ParseError::Custom {
+            message: message.into(),
+            span: self.peek_span(),
+        });
+        if negative {
+            self.told = Some(self.pos);
+        }
+    }
+
     fn parse_pattern_atom(&mut self, ctx: &str) -> Option<Spanned<Pattern>> {
         let start = self.peek_span();
         match self.peek().clone() {
@@ -3222,7 +3326,6 @@ impl<'a> Parser<'a> {
                 self.advance();
                 // Range pattern?
                 if self.eat(&Token::DotDot).is_some() {
-                    let inclusive = self.eat(&Token::Eq).is_some();
                     let hi_start = self.peek_span();
                     if let Token::Int(hi) = self.peek().clone() {
                         self.advance();
@@ -3235,11 +3338,12 @@ impl<'a> Parser<'a> {
                             Pattern::Range {
                                 lo: Box::new(Spanned::new(Pattern::Lit(Literal::Int(n)), start)),
                                 hi: Box::new(Spanned::new(Pattern::Lit(Literal::Int(hi)), end)),
-                                inclusive,
+                                inclusive: false,
                             },
                             start.merge(end),
                         ));
                     }
+                    self.half_open_range();
                 } else if self.eat(&Token::DotDotEq).is_some() {
                     let hi_start = self.peek_span();
                     if let Token::Int(hi) = self.peek().clone() {
@@ -3258,6 +3362,7 @@ impl<'a> Parser<'a> {
                             start.merge(end),
                         ));
                     }
+                    self.half_open_range();
                 }
                 Some(Spanned::new(Pattern::Lit(Literal::Int(n)), start))
             }
@@ -3286,6 +3391,7 @@ impl<'a> Parser<'a> {
                             start.merge(end),
                         ));
                     }
+                    self.half_open_range();
                 }
                 Some(Spanned::new(Pattern::Lit(Literal::Char(c)), start))
             }
@@ -3506,12 +3612,7 @@ impl<'a> Parser<'a> {
                 ))
             }
             _ => {
-                let span = self.peek_span();
-                self.errors.push(ParseError::Expected {
-                    expected: format!("pattern (in {})", ctx),
-                    found: self.peek().description().to_owned(),
-                    span,
-                });
+                self.expected(&format!("pattern (in {})", ctx));
                 None
             }
         }
@@ -3540,17 +3641,15 @@ impl<'a> Parser<'a> {
                 Some(Spanned::new("Self".into(), span))
             }
             _ => {
-                self.errors.push(ParseError::Expected {
-                    expected: format!("identifier (in {})", ctx),
-                    found: self.peek().description().to_owned(),
-                    span,
-                });
+                self.expected(&format!("identifier (in {})", ctx));
                 None
             }
         }
     }
 
-    fn try_parse_path(&mut self) -> Option<Path> {
+    /// A path, if a name is at the cursor. `import` says that it is an
+    /// import's, where a `{` after a `::` begins the list of names.
+    fn try_parse_path(&mut self, import: bool) -> Option<Path> {
         let span = self.peek_span();
         let first = match self.peek().clone() {
             Token::Ident(s) => {
@@ -3577,22 +3676,21 @@ impl<'a> Parser<'a> {
                     self.advance();
                     path.segments.push(Spanned::new(s, seg_span));
                 }
-                _ => break,
+                Token::LBrace if import => break,
+                _ => {
+                    self.expected_once("a name (after `::`)");
+                    break;
+                }
             }
         }
         Some(path)
     }
 
-    fn parse_path(&mut self, ctx: &str) -> Option<Path> {
-        match self.try_parse_path() {
+    fn parse_path(&mut self, ctx: &str, import: bool) -> Option<Path> {
+        match self.try_parse_path(import) {
             Some(p) => Some(p),
             None => {
-                let span = self.peek_span();
-                self.errors.push(ParseError::Expected {
-                    expected: format!("path (in {})", ctx),
-                    found: self.peek().description().to_owned(),
-                    span,
-                });
+                self.expected(&format!("path (in {})", ctx));
                 None
             }
         }
@@ -3603,11 +3701,17 @@ impl<'a> Parser<'a> {
 // Helpers
 // ---------------------------------------------------------------------------
 
-/// Try to convert a `Type::Path` to a `Path` (for trait-impl disambiguation).
-fn type_to_path(ty: &Spanned<Type>) -> Option<Path> {
-    match &ty.value {
-        Type::Path { path, args: _ } => Some(path.clone()),
-        _ => None,
+/// `path` as it is written, `a::b`.
+fn path_text(path: &Path) -> String {
+    let names: Vec<&str> = path.segments.iter().map(|s| s.value.as_str()).collect();
+    names.join("::")
+}
+
+/// `ty` as an error quotes it: a type's name, or `…` for any other.
+fn type_text(ty: &Type) -> String {
+    match ty {
+        Type::Path { path, args } if args.is_empty() => path_text(path),
+        _ => "…".to_owned(),
     }
 }
 
diff --git a/docs/errors/P0001.md b/docs/errors/P0001.md
index 0ea00ff8..bf778a7a 100644
--- a/docs/errors/P0001.md
+++ b/docs/errors/P0001.md
@@ -14,6 +14,13 @@ or the end of the file. The other forms are:
 - an unexpected end of file, where the file ends inside a string
   literal;
 - chained comparisons, as in `a < b < c`, which need parentheses;
+- a range pattern with one end, such as `1..`: write both, `1..=9`, or a
+  guard, `n if n >= 1`. A pattern has no negative numbers: use a guard,
+  `n if n >= -5 && n <= -1`;
+- `impl A<Int> for B`: a trait takes no type arguments, so write
+  `impl A for B`; and an `impl` whose trait is no name, such as
+  `impl [A] for B`;
+- a `>` too many after a type, such as the second in `Vec<Int>>`;
 - a few errors that say in full what is wrong, such as a `component`
   that writes its return type, or an associated type binding in an
   `impl` marked `pub`.
diff --git a/selfhost/src/parse_expr.nova b/selfhost/src/parse_expr.nova
index d240140c..8b7d2339 100644
--- a/selfhost/src/parse_expr.nova
+++ b/selfhost/src/parse_expr.nova
@@ -264,7 +264,10 @@ impl Parser {
         while true {
             if self.eat(As).is_some() {
                 if !self.deeper() { return None }
-                let ty = self.parse_type_here(ctx)?
+                self.in_cast = true
+                let read = self.parse_type_here(ctx)
+                self.in_cast = false
+                let ty = read?
                 let span = start.merge(ty.span)
                 expr = Spanned::new(ExprCast(expr, ty), span)
             } else {
@@ -439,13 +442,7 @@ impl Parser {
                                 // An unfinished `foo.` keeps its receiver, so
                                 // an editor can complete after the `.`. The
                                 // error is the one `parse_ident` reports.
-                                self.errors.push(
-                                    Expected(
-                                        "identifier (in field access)",
-                                        self.peek().description(),
-                                        self.peek_span(),
-                                    ),
-                                )
+                                self.expected("identifier (in field access)")
                                 let dot_end = self.tokens.at(self.pos - 1).span.end
                                 let gap = Span { start: dot_end, end: dot_end }
                                 expr = Spanned::new(
@@ -602,7 +599,7 @@ impl Parser {
 
             // Path or record literal
             Ident(_) | SelfLower | SelfUpper => {
-                let path = self.parse_path(ctx)?
+                let path = self.parse_path(ctx, false)?
                 let path_end = self.prev_span_or(start)
 
                 // Record literal: `Type { field: val, ... }`, only when not
@@ -616,10 +613,7 @@ impl Parser {
             }
 
             _ => {
-                let span = self.peek_span()
-                self.errors.push(
-                    Expected("expression (in ${ctx})", self.peek().description(), span),
-                )
+                self.expected("expression (in ${ctx})")
                 None
             }
         }
diff --git a/selfhost/src/parse_item.nova b/selfhost/src/parse_item.nova
index ecd7a12f..0355a761 100644
--- a/selfhost/src/parse_item.nova
+++ b/selfhost/src/parse_item.nova
@@ -30,6 +30,7 @@ impl Parser {
         while !self.is_at_end() {
             match self.try_parse_item() {
                 Some(item) => items.push(item)
+                None if self.take_left_out() => ()
                 None => {
                     // Progress, guaranteed here rather than assumed from the
                     // two halves: neither `try_parse_item`'s fallthrough nor
@@ -143,13 +144,7 @@ impl Parser {
                 ArgParsed(AttrStr(Spanned::new(text, start.merge(self.prev_span_or(start)))))
             }
             _ => {
-                self.errors.push(
-                    Expected(
-                        "identifier or string (in attribute arguments)",
-                        self.peek().description(),
-                        start,
-                    ),
-                )
+                self.expected("identifier or string (in attribute arguments)")
                 ArgMissing
             }
         }
@@ -242,13 +237,7 @@ impl Parser {
                     self.misplaced_doc(docs.at(0).span)
                     return None
                 }
-                self.errors.push(
-                    Expected(
-                        "item (fn, record, type, trait, impl, const, import, module, extern)",
-                        self.peek().description(),
-                        span,
-                    ),
-                )
+                self.expected("item (fn, record, type, trait, impl, const, import, module, extern)")
                 return None
             }
         }
@@ -414,7 +403,8 @@ impl Parser {
         let mut params: Vec<TypeParam> = Vec::new()
         if !self.check(Lt) { return params }
         let _ = self.advance()
-        while !self.check(Gt) && !self.is_at_end() {
+        // `<>` holds no name, which is an error; `<T,>` is right.
+        while params.is_empty() || !self.check(Gt) && !self.is_at_end() {
             let name = match self.parse_ident("type parameter") {
                 Some(n) => n
                 None => break
@@ -424,19 +414,25 @@ impl Parser {
             params.push(TypeParam { name: name, bounds: bounds })
             if self.eat(Comma).is_none() { break }
         }
-        let _ = self.eat(Gt)
+        if self.eat(Gt).is_none() { self.expected_once("`>` (in type parameters)") }
         params
     }
 
+    /// The traits after a `:`, one or more, with a `+` between them.
     pub fn parse_trait_bounds(mut self) -> Vec<Spanned<Path>> {
         let mut bounds: Vec<Spanned<Path>> = Vec::new()
+        let mut after = "`:`"
         while true {
             let span = self.peek_span()
-            match self.try_parse_path() {
+            match self.try_parse_path(false) {
                 Some(path) => bounds.push(Spanned::new(path, span))
-                None => break
+                None => {
+                    self.expected_once("a trait (after ${after})")
+                    break
+                }
             }
             if self.eat(Plus).is_none() { break }
+            after = "`+`"
         }
         bounds
     }
@@ -542,7 +538,7 @@ impl Parser {
                         }
                         if self.eat(Comma).is_none() { break }
                     }
-                    let _ = self.eat(RParen)
+                    if self.eat(RParen).is_none() { self.expected_once("`)` (in variant fields)") }
                 }
                 variants.push(Variant { docs: docs, name: vname, fields: fields })
             }
@@ -615,6 +611,7 @@ impl Parser {
                         // function.
                         self.pos = saved_pos
                         while self.errors.len() > saved_errors_len { let _ = self.errors.pop() }
+                        self.told = -1
                         let func_vis = VisibilityPrivate
                         match self.parse_function(func_vis) {
                             Some(func) => {
@@ -659,11 +656,27 @@ impl Parser {
         let first_ty = self.parse_type("impl target")?
         let mut trait_: Option<Spanned<Path>> = None
         let mut ty = first_ty
+        let mut named = true
         if self.eat(For).is_some() {
             let for_ty = self.parse_type("impl target type")?
-            let trait_path = type_to_path(first_ty)?
+            // The trait's path is the type's that was read for it.
             let trait_span = first_ty.span
-            trait_ = Some(Spanned::new(trait_path, trait_span))
+            match first_ty.value {
+                TypePath(path, args) => {
+                    if !args.is_empty() {
+                        self.errors.push(
+                            Custom(trait_arguments_text(path, for_ty.value), trait_span),
+                        )
+                    }
+                    trait_ = Some(Spanned::new(path, trait_span))
+                }
+                _ => {
+                    // The body is read all the same, for its own errors, and
+                    // the `impl` is then left out of the tree.
+                    self.errors.push(Custom("expected a trait's name before `for`", trait_span))
+                    named = false
+                }
+            }
             ty = for_ty
         }
 
@@ -683,10 +696,7 @@ impl Parser {
                 } else if !attrs.is_empty() {
                     // Attributes with no member after them: the fallthrough
                     // arm's error, without consuming the impl's `}`.
-                    let span = self.peek_span()
-                    self.errors.push(
-                        Expected("fn or const inside impl", self.peek().description(), span),
-                    )
+                    self.expected("fn or const inside impl")
                 }
                 continue
             }
@@ -751,10 +761,7 @@ impl Parser {
                     }
                 }
                 _ => {
-                    let span = self.peek_span()
-                    self.errors.push(
-                        Expected("fn or const inside impl", self.peek().description(), span),
-                    )
+                    self.expected("fn or const inside impl")
                     // Consume the offending token before syncing: the arm's
                     // half of the loop invariant above.
                     let _ = self.advance()
@@ -763,6 +770,10 @@ impl Parser {
             }
         }
         let _ = self.expect(RBrace, "impl block")?
+        if !named {
+            self.left_out = true
+            return None
+        }
         Some(
             ImplBlock {
                 docs: Vec::new(),
@@ -799,7 +810,7 @@ impl Parser {
 
     pub fn parse_import(mut self) -> Option<Import> {
         let start = self.peek_span()
-        let path = self.parse_path("import path")?
+        let path = self.parse_path("import path", true)?
         let path_span = start.merge(self.prev_span_or(start))
 
         let kind = if self.eat(As).is_some() {
@@ -833,7 +844,7 @@ impl Parser {
 
     pub fn parse_module(mut self) -> Option<Module> {
         let start = self.peek_span()
-        let path = self.parse_path("module path")?
+        let path = self.parse_path("module path", false)?
         let span = start.merge(self.prev_span_or(start))
         let _ = self.eat(Semicolon)
         Some(Module { docs: Vec::new(), attrs: Vec::new(), path: Spanned::new(path, span) })
diff --git a/selfhost/src/parse_pattern.nova b/selfhost/src/parse_pattern.nova
index 43e2e547..cf0defcb 100644
--- a/selfhost/src/parse_pattern.nova
+++ b/selfhost/src/parse_pattern.nova
@@ -6,6 +6,12 @@ import ast
 import parser
 import token
 
+/// P0001 where a range pattern has one end.
+const HALF_OPEN_RANGE: String = "a range pattern needs a number or a character at both ends: write `1..=9`, or `n if n >= 1` for no upper end"
+
+/// P0001 where a range pattern's upper end is negative.
+const NEGATIVE_IN_PATTERN: String = "a pattern has no negative numbers: use a guard, such as `n if n >= -5 && n <= -1`"
+
 impl Parser {
     pub fn parse_pattern(mut self, ctx: String) -> Option<Spanned<Pattern>> {
         // `nested`
@@ -37,6 +43,17 @@ impl Parser {
         Some(pat)
     }
 
+    /// P0001 at the token where a range pattern's upper end should be; its
+    /// lower end alone is then the pattern, so what follows reads as before.
+    /// A `-` there is no end that is missing, but one no pattern can have:
+    /// it has an error of its own, the one error at the `-`.
+    pub fn half_open_range(mut self) {
+        let negative = self.check(Minus)
+        let message = if negative { NEGATIVE_IN_PATTERN } else { HALF_OPEN_RANGE }
+        self.errors.push(Custom(message, self.peek_span()))
+        if negative { self.told = self.pos }
+    }
+
     pub fn parse_pattern_atom(mut self, ctx: String) -> Option<Spanned<Pattern>> {
         let start = self.peek_span()
         match self.peek() {
@@ -48,7 +65,6 @@ impl Parser {
                 let _ = self.advance()
                 // Range pattern?
                 if self.eat(DotDot).is_some() {
-                    let inclusive = self.eat(Eq).is_some()
                     let hi_start = self.peek_span()
                     match self.peek() {
                         Int(hi) => {
@@ -59,13 +75,13 @@ impl Parser {
                                     PatternRange(
                                         Spanned::new(PatternLit(LiteralInt(n)), start),
                                         Spanned::new(PatternLit(LiteralInt(hi)), end),
-                                        inclusive,
+                                        false,
                                     ),
                                     start.merge(end),
                                 ),
                             )
                         }
-                        _ => ()
+                        _ => self.half_open_range()
                     }
                 } else if self.eat(DotDotEq).is_some() {
                     let hi_start = self.peek_span()
@@ -84,7 +100,7 @@ impl Parser {
                                 ),
                             )
                         }
-                        _ => ()
+                        _ => self.half_open_range()
                     }
                 }
                 Some(Spanned::new(PatternLit(LiteralInt(n)), start))
@@ -113,7 +129,7 @@ impl Parser {
                                 ),
                             )
                         }
-                        _ => ()
+                        _ => self.half_open_range()
                     }
                 }
                 Some(Spanned::new(PatternLit(LiteralChar(c)), start))
@@ -277,8 +293,7 @@ impl Parser {
                 Some(Spanned::new(PatternIdent(false, name), start))
             }
             _ => {
-                let span = self.peek_span()
-                self.errors.push(Expected("pattern (in ${ctx})", self.peek().description(), span))
+                self.expected("pattern (in ${ctx})")
                 None
             }
         }
diff --git a/selfhost/src/parse_stmt.nova b/selfhost/src/parse_stmt.nova
index 20845de1..0bef9074 100644
--- a/selfhost/src/parse_stmt.nova
+++ b/selfhost/src/parse_stmt.nova
@@ -44,7 +44,7 @@ impl Parser {
                         _ => stmts.push(stmt)
                     }
                 }
-                None => self.sync_to_stmt_boundary()
+                None => if !self.take_left_out() { self.sync_to_stmt_boundary() }
             }
         }
 
diff --git a/selfhost/src/parse_type.nova b/selfhost/src/parse_type.nova
index 6cc5fe95..06d615e6 100644
--- a/selfhost/src/parse_type.nova
+++ b/selfhost/src/parse_type.nova
@@ -32,7 +32,8 @@ impl Parser {
     pub fn parse_optional_chain(mut self, start: Span, ctx: String) -> Option<Spanned<Type>> {
         let mut ty = self.parse_type_atom(ctx)?
         let mut first = true
-        while self.eat(Question).is_some() {
+        // After a split `>>`, the `?` is of the list its other `>` closes.
+        while self.pending_gt == 0 && self.eat(Question).is_some() {
             if !first && !self.deeper() { return None }
             first = false
             let end = self.prev_span_or(start)
@@ -41,6 +42,16 @@ impl Parser {
         Some(ty)
     }
 
+    /// `parse_type` between brackets that are not `<` and `>`, where no list
+    /// of type arguments around them can close.
+    pub fn parse_type_in_brackets(mut self, ctx: String) -> Option<Spanned<Type>> {
+        let open_args = self.open_args
+        self.open_args = 0
+        let ty = self.parse_type(ctx)
+        self.open_args = open_args
+        ty
+    }
+
     pub fn parse_type_atom(mut self, ctx: String) -> Option<Spanned<Type>> {
         let start = self.peek_span()
         match self.peek() {
@@ -60,7 +71,7 @@ impl Parser {
             }
             LBracket => {
                 let _ = self.advance()
-                let inner = self.parse_type(ctx)?
+                let inner = self.parse_type_in_brackets(ctx)?
                 let _ = self.expect(RBracket, "array type")?
                 let end = self.prev_span_or(start)
                 Some(Spanned::new(TypeArray(inner), start.merge(end)))
@@ -72,7 +83,7 @@ impl Parser {
                     let end = self.prev_span_or(start)
                     return Some(Spanned::new(TypeTuple(Vec::new()), start.merge(end)))
                 }
-                let first = self.parse_type(ctx)?
+                let first = self.parse_type_in_brackets(ctx)?
                 if self.eat(RParen).is_some() {
                     // Single-element paren: not a tuple, just the type
                     let end = self.prev_span_or(start)
@@ -82,7 +93,7 @@ impl Parser {
                 let mut elems: Vec<Spanned<Type>> = Vec::new()
                 elems.push(first)
                 while self.eat(Comma).is_some() && !self.check(RParen) {
-                    match self.parse_type(ctx) {
+                    match self.parse_type_in_brackets(ctx) {
                         Some(t) => elems.push(t)
                         None => ()
                     }
@@ -96,7 +107,7 @@ impl Parser {
                 let _ = self.expect(LParen, "fn type params")?
                 let mut params: Vec<Spanned<Type>> = Vec::new()
                 while !self.check(RParen) && !self.is_at_end() {
-                    match self.parse_type(ctx) {
+                    match self.parse_type_in_brackets(ctx) {
                         Some(t) => params.push(t)
                         None => ()
                     }
@@ -113,15 +124,14 @@ impl Parser {
                 Some(Spanned::new(TypeFn(params, ret), start.merge(end)))
             }
             Ident(_) | SelfUpper => {
-                let path = self.parse_path(ctx)?
+                let path = self.parse_path(ctx, false)?
                 // Generic args `<T, U>`
                 let args = self.parse_generic_args_opt(ctx)
                 let end = self.prev_span_or(start)
                 Some(Spanned::new(TypePath(path, args), start.merge(end)))
             }
             _ => {
-                let span = self.peek_span()
-                self.errors.push(Expected("type (in ${ctx})", self.peek().description(), span))
+                self.expected("type (in ${ctx})")
                 None
             }
         }
@@ -139,8 +149,8 @@ impl Parser {
 
     /// Consume one closing `>`. A glued `>>` token yields one `>` now and
     /// records the other in `pending_gt` for the enclosing list, so
-    /// `Option<Option<Int>>` closes correctly. Returns false if not at a
-    /// `>`.
+    /// `Option<Option<Int>>` closes correctly; with no enclosing list open,
+    /// the other is an error. Returns false if not at a `>` that closes one.
     pub fn eat_generic_close(mut self) -> Bool {
         if self.pending_gt > 0 {
             self.pending_gt -= 1
@@ -151,9 +161,16 @@ impl Parser {
                 let _ = self.advance()
                 true
             }
+            // After an expression's `as`, a shift, and the `<` a comparison.
+            GtGt if self.in_cast && self.open_args == 1 => false
             GtGt => {
-                let _ = self.advance()
-                self.pending_gt += 1
+                let span = self.advance().span
+                if self.open_args > 1 {
+                    self.pending_gt += 1
+                } else {
+                    let second = Span { start: span.start + 1, end: span.end }
+                    self.errors.push(Custom("this `>` closes no list of type arguments", second))
+                }
                 true
             }
             _ => false
@@ -171,6 +188,7 @@ impl Parser {
         match (too_deep, self.too_deep) {
             (None, Some((errors, span))) => {
                 while self.errors.len() > errors { let _ = self.errors.pop() }
+                self.told = -1
                 self.rolled_back = Some((errors, span, self.pos))
             }
             _ => ()
@@ -181,8 +199,17 @@ impl Parser {
     }
 
     pub fn parse_generic_args_opt(mut self, ctx: String) -> Vec<Spanned<Type>> {
+        if !self.check(Lt) { return Vec::new() }
+        self.open_args += 1
+        let args = self.parse_generic_args(ctx)
+        self.open_args -= 1
+        args
+    }
+
+    /// The type arguments from the `<` at the cursor; none, with the cursor
+    /// still there, if they do not parse as such.
+    pub fn parse_generic_args(mut self, ctx: String) -> Vec<Spanned<Type>> {
         let mut args: Vec<Spanned<Type>> = Vec::new()
-        if !self.check(Lt) { return args }
         // Peek ahead: if next after `<` looks like a type, treat as generic
         // args. Otherwise this `<` might be a comparison operator. A rollback
         // restores the position, and keeps the errors pushed meanwhile
@@ -191,6 +218,7 @@ impl Parser {
         let saved_pending = self.pending_gt
         let saved_deep = self.too_deep
         let _ = self.advance()
+        if self.at_generic_close() { self.expected_once("a type (in type arguments)") }
         while !self.at_generic_close() && !self.is_at_end() {
             match self.parse_type(ctx) {
                 Some(t) => args.push(t)
diff --git a/selfhost/src/parser.nova b/selfhost/src/parser.nova
index 65e0b184..b94b3897 100644
--- a/selfhost/src/parser.nova
+++ b/selfhost/src/parser.nova
@@ -132,6 +132,19 @@ pub record Parser {
     // Count of closing `>` "borrowed" from a `>>` token while closing
     // nested generic argument lists (`Option<Option<Int>>`).
     pending_gt: Int,
+    // How many lists of type arguments are open around the cursor, back to
+    // the innermost bracket of another kind: a `>>` closes two of them.
+    open_args: Int,
+    // The type after an expression's `as` is being read, where a `<` may be
+    // a comparison: a `>>` that would close one list and no other is then a
+    // shift.
+    in_cast: Bool,
+    // The token at which `expected_once`, or `half_open_range` at a `-`,
+    // gave its error, or -1.
+    told: Int,
+    // An `impl` was read to its end and left out of the tree, so there is
+    // nothing to skip after it. The loop that reads the items takes it.
+    left_out: Bool,
     // Each place the newline rule ended a statement the parser before it
     // would have continued, for the checker's E0103.
     splits: Vec<NewlineSplit>,
@@ -170,6 +183,10 @@ pub fn new_parser(tokens: Tokens) -> Parser {
         no_struct_literal: false,
         stmt_ctx: false,
         pending_gt: 0,
+        open_args: 0,
+        in_cast: false,
+        told: -1,
+        left_out: false,
         splits: Vec::new(),
         halt: -1,
         arm_end_split: None,
@@ -362,13 +379,40 @@ impl Parser {
 
     pub fn expect(mut self, tok: Token, ctx: String) -> Option<Spanned<Token>> {
         if self.peek().kind() == tok.kind() { return Some(self.advance()) }
-        let span = self.peek_span()
-        self.errors.push(
-            Expected("${tok.description()} (in ${ctx})", self.peek().description(), span),
-        )
+        self.expected("${tok.description()} (in ${ctx})")
         None
     }
 
+    /// "expected `what`, found …" at the token at the cursor, unless an
+    /// error there has said so (`expected_once`).
+    pub fn expected(mut self, what: String) {
+        if self.told == self.pos { return }
+        self.errors.push(Expected(what, self.peek().description(), self.peek_span()))
+    }
+
+    /// `expected` for text that the parser then reads on from as if `what`
+    /// were there: the one error of that kind at this token, before or
+    /// after. `fn f<T: A<Int>>(x: T)` lacks a `>` before its second `<`,
+    /// and is not told that it lacks a `(` too.
+    pub fn expected_once(mut self, what: String) {
+        let here = self.peek_span()
+        let count = self.errors.len()
+        let mut said = false
+        if count > 0 {
+            let last = self.errors.at(count - 1).span()
+            said = last.start == here.start && last.end == here.end
+        }
+        if !said { self.expected(what) }
+        self.told = self.pos
+    }
+
+    /// Whether an `impl` was just left out of the tree (`left_out`), once.
+    pub fn take_left_out(mut self) -> Bool {
+        let was = self.left_out
+        self.left_out = false
+        was
+    }
+
     pub fn is_at_end(self) -> Bool { self.check(Eof) }
 
     /// The span of the token just consumed, or `fallback` at the start.
@@ -564,15 +608,15 @@ impl Parser {
                 Some(Spanned::new("Self", span))
             }
             _ => {
-                self.errors.push(
-                    Expected("identifier (in ${ctx})", self.peek().description(), span),
-                )
+                self.expected("identifier (in ${ctx})")
                 None
             }
         }
     }
 
-    pub fn try_parse_path(mut self) -> Option<Path> {
+    /// A path, if a name is at the cursor. `import_` says that it is an
+    /// import's, where a `{` after a `::` begins the list of names.
+    pub fn try_parse_path(mut self, import_: Bool) -> Option<Path> {
         let span = self.peek_span()
         let first = match self.peek() {
             Ident(s) => {
@@ -597,18 +641,21 @@ impl Parser {
                     let _ = self.advance()
                     path.segments.push(Spanned::new(s, seg_span))
                 }
-                _ => break
+                LBrace if import_ => break
+                _ => {
+                    self.expected_once("a name (after `::`)")
+                    break
+                }
             }
         }
         Some(path)
     }
 
-    pub fn parse_path(mut self, ctx: String) -> Option<Path> {
-        match self.try_parse_path() {
+    pub fn parse_path(mut self, ctx: String, import_: Bool) -> Option<Path> {
+        match self.try_parse_path(import_) {
             Some(p) => Some(p)
             None => {
-                let span = self.peek_span()
-                self.errors.push(Expected("path (in ${ctx})", self.peek().description(), span))
+                self.expected("path (in ${ctx})")
                 None
             }
         }
@@ -619,13 +666,27 @@ impl Parser {
 // Helpers
 // ---------------------------------------------------------------------------
 
-/// Try to convert a `Type::Path` to a `Path` (for trait-impl
-/// disambiguation).
-pub fn type_to_path(ty: Spanned<Type>) -> Option<Path> {
-    match ty.value {
-        TypePath(path, _) => Some(path)
-        _ => None
+/// `path` as it is written, `a::b`.
+fn path_text(path: Path) -> String {
+    let mut text = ""
+    for segment in path.segments.iter() {
+        if text != "" { text = text + "::" }
+        text = text + segment.value
     }
+    text
+}
+
+/// `ty` as an error quotes it: a type's name, or `…` for any other.
+fn type_text(ty: Type) -> String {
+    match ty {
+        TypePath(path, args) if args.is_empty() => path_text(path)
+        _ => "…"
+    }
+}
+
+/// The error of an `impl` whose trait, `path`, has type arguments, on `ty`.
+pub fn trait_arguments_text(path: Path, ty: Type) -> String {
+    "a trait takes no type arguments: write `impl ${path_text(path)} for ${type_text(ty)}`"
 }
 
 /// Whether `tok` can begin an expression: a literal, a name, a bracket, a
````

- [ ] **Step 4: Their greens.** Step 2's three calls, with the tags `t6-green`,
  `t6-green-sh` and `t6` and the figures `"174 0 1 5"`, `"8 0 0 1"` and `"138
  0"`. Expected: no name, each `ok`.
- [ ] **Step 5: The close:** `checks t6`; `S3 t6 "3066 1 9 121"`; `SH3 t6`;
  then

  ```sh
  commit t6 "The parser refuses malformed text and half-open ranges" && same 47ce6232
  ```

  Expected: each `ok` (13 tests more than after Task 5: 14 new ones, less the
  one of `layout.rs` that was replaced); ` 45 files changed, 1226
  insertions(+), 186 deletions(-)`; nothing more. The replay printed each line
  as here, `849e50fb`: the builds 2 s and 31 s, `checks` 24 s, `S3` 6m45,
  `SH3` 3m37.

### Task 7: self comes first, once and untyped, and pub goes where it means something

**Files:** `t7-tests` (13 files, +228 -21):
- eight new cases, `pub_on_an_import`, `pub_on_an_impl`, `pub_on_a_module`,
  `pub_on_an_extern_block`, `self_that_does_not_come_first`, `self_twice`,
  `self_with_a_type` and `self_outside_a_method_is_a_name`;
- `crates/nova-parser/tests/parser_tests.rs`, `crates/nova-cli/tests/lsp.rs`
  and `selfhost/src/parser_tests.nova`;
- and, taken away, the unit test
  `misplaced_mut_self_receiver_is_still_a_mutator` of
  `crates/nova-typeck/src/check.rs` and its case under `cases/check/`: the
  parser refuses such a method from this task on, and
  `self_that_does_not_come_first` holds the same text.

`t7-code` (5 files, +134 -15): `refuse_pub` and `check_receiver` in
`crates/nova-parser/src/grammar.rs` and `selfhost/src/parse_item.nova`;
`check_duplicate_params` in `crates/nova-typeck/src/check.rs` and
`selfhost/src/typeck.nova`, which leaves a method's second `self` to the
parser, with the comments there that said the parser takes one; and
`docs/errors/P0001.md`.

- [ ] **Step 1: The tests.** `patch_block t7-tests`, then `build t7-red`.
  Expected: four ` M`, one ` D` and eight `??`; `exit 0, 0 warnings`.

<!-- patch t7-tests -->
````diff
diff --git a/crates/nova-cli/tests/lsp.rs b/crates/nova-cli/tests/lsp.rs
index 08cc6ddb..5567d136 100644
--- a/crates/nova-cli/tests/lsp.rs
+++ b/crates/nova-cli/tests/lsp.rs
@@ -73,6 +73,41 @@ fn a_planted_error_gets_its_diagnostic_with_an_exact_utf16_range() {
     assert_eq!(client.shutdown_and_exit().code(), Some(0));
 }
 
+/// The checker reads a file the parser refused: a method's second `self` is
+/// the parser's error alone, not a parameter's name used twice as well.
+#[test]
+fn a_second_self_is_one_error() {
+    let dir = fresh_dir("second-self");
+    let file = dir.join("main.nova");
+    let text = "record R { v: Int }\nimpl R { fn m(self, self, a: Int, a: Int) -> Int { a } }\n\
+                trait T { fn n(self, x: Int, self) -> Int { x } }\nfn main() {}\n";
+    std::fs::write(&file, text).unwrap();
+    let uri = file_uri(&file);
+    let mut client = Client::start(&dir, false);
+    open(&mut client, &uri, text);
+    let params = client.diagnostics(&uri, nonempty);
+    let mut got: Vec<(u64, u64, &str)> = params["diagnostics"]
+        .as_array()
+        .unwrap()
+        .iter()
+        .map(|d| {
+            let at = &d["range"]["start"];
+            let place = (at["line"].as_u64(), at["character"].as_u64());
+            (
+                place.0.unwrap(),
+                place.1.unwrap(),
+                d["code"].as_str().unwrap(),
+            )
+        })
+        .collect();
+    got.sort_unstable();
+    assert_eq!(
+        got,
+        [(1, 20, "P0001"), (1, 34, "E0403"), (2, 29, "P0001")],
+        "{params}"
+    );
+}
+
 #[test]
 fn a_crlf_document_gets_exact_ranges() {
     let dir = fresh_dir("crlf");
diff --git a/crates/nova-cli/tests/selfhost/cases/check/check__misplaced_mut_self_receiver_is_still_a_mutator.nova b/crates/nova-cli/tests/selfhost/cases/check/check__misplaced_mut_self_receiver_is_still_a_mutator.nova
deleted file mode 100644
index 1db89599..00000000
--- a/crates/nova-cli/tests/selfhost/cases/check/check__misplaced_mut_self_receiver_is_still_a_mutator.nova
+++ /dev/null
@@ -1,4 +0,0 @@
-record P { v: Int }
-impl P { fn odd(x: Int, mut self) -> Int { x } }
-fn main() { let p = P { v: 1 }
- println("${p.odd(1)}") }
\ No newline at end of file
diff --git a/crates/nova-cli/tests/selfhost/cases/pub_on_a_module.nova b/crates/nova-cli/tests/selfhost/cases/pub_on_a_module.nova
new file mode 100644
index 00000000..7bc59643
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/pub_on_a_module.nova
@@ -0,0 +1,3 @@
+// `pub` on a module declaration, and on one with an error of its own.
+pub module a
+pub module b::
diff --git a/crates/nova-cli/tests/selfhost/cases/pub_on_an_extern_block.nova b/crates/nova-cli/tests/selfhost/cases/pub_on_an_extern_block.nova
new file mode 100644
index 00000000..b7e9f5e8
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/pub_on_an_extern_block.nova
@@ -0,0 +1,4 @@
+// `pub` on an `extern` block.
+pub extern "C" { fn f(); }
+pub extern { fn g(x: Int) -> Int }
+pub fn h() {}
diff --git a/crates/nova-cli/tests/selfhost/cases/pub_on_an_impl.nova b/crates/nova-cli/tests/selfhost/cases/pub_on_an_impl.nova
new file mode 100644
index 00000000..a7ea62d8
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/pub_on_an_impl.nova
@@ -0,0 +1,8 @@
+// `pub` on an `impl`, at the top and in a block, with docs and an attribute.
+record R { a: Int }
+pub impl R { pub fn m(self) {} }
+/// Said.
+@a
+pub impl A for R {}
+fn main() { pub impl R { fn n(self) {} }
+    let x = 1 }
diff --git a/crates/nova-cli/tests/selfhost/cases/pub_on_an_import.nova b/crates/nova-cli/tests/selfhost/cases/pub_on_an_import.nova
new file mode 100644
index 00000000..25368572
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/pub_on_an_import.nova
@@ -0,0 +1,5 @@
+// `pub` does nothing on an import, and is an error at the `pub`; the import is
+// read as today.
+pub import a::{b}
+pub import c as d
+fn main() {}
diff --git a/crates/nova-cli/tests/selfhost/cases/self_outside_a_method_is_a_name.nova b/crates/nova-cli/tests/selfhost/cases/self_outside_a_method_is_a_name.nova
new file mode 100644
index 00000000..3d513f3d
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/self_outside_a_method_is_a_name.nova
@@ -0,0 +1,9 @@
+// A function, a component, an `extern` function and a closure may have a
+// parameter named `self`, wherever it stands: it is a name like any other.
+fn f(a: Int, self: Int, self: Int) {}
+component C(a: Int, self: Int) { text("") }
+extern "C" { fn g(a: Int, self: Int); }
+record P { self: Int }
+impl P { fn m(self) { let h = |a: Int, self: Int| 1
+    fn n(a: Int, self: Int) {} } }
+fn main() { let self = 1 }
diff --git a/crates/nova-cli/tests/selfhost/cases/self_that_does_not_come_first.nova b/crates/nova-cli/tests/selfhost/cases/self_that_does_not_come_first.nova
new file mode 100644
index 00000000..10b87b0d
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/self_that_does_not_come_first.nova
@@ -0,0 +1,14 @@
+// `self` after another parameter is the parser's error, on a method of an `impl`
+// and of a trait, `mut self` too: the checker once read it as the receiver,
+// wherever it stood (ADR 0005).
+record P { v: Int }
+impl P {
+    fn odd(x: Int, mut self) -> Int { x }
+    fn b(x: Int, self) {}
+}
+trait A {
+    fn c(x: Int, self)
+    fn d(x: Int, self) {}
+}
+fn main() { let p = P { v: 1 }
+ println("${p.odd(1)}") }
diff --git a/crates/nova-cli/tests/selfhost/cases/self_twice.nova b/crates/nova-cli/tests/selfhost/cases/self_twice.nova
new file mode 100644
index 00000000..1d39d7e6
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/self_twice.nova
@@ -0,0 +1,9 @@
+// A method has one `self`: an error at each later one.
+record P { v: Int }
+impl P {
+    fn a(self, self) -> Int { 1 }
+    fn b(self, x: Int, mut self, self) {}
+}
+trait A { fn c(self, self)
+    fn d(self, self) {} }
+fn main() {}
diff --git a/crates/nova-cli/tests/selfhost/cases/self_with_a_type.nova b/crates/nova-cli/tests/selfhost/cases/self_with_a_type.nova
new file mode 100644
index 00000000..2db36a8d
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/self_with_a_type.nova
@@ -0,0 +1,13 @@
+// `self` takes no type, the right one or another; with two of the three
+// mistakes, the first of twice, not first and typed is said.
+record P { v: Int }
+impl P {
+    fn a(self: String) {}
+    fn b(mut self: P) {}
+    fn c(x: Int, self: P) {}
+    fn d(self, self: P) {}
+    fn e(self: P, self: P) {}
+}
+trait A { fn f(self: Int)
+    fn g(self: Int) { let x = } }
+fn main() {}
diff --git a/crates/nova-parser/tests/parser_tests.rs b/crates/nova-parser/tests/parser_tests.rs
index 3f1df00d..01a4534d 100644
--- a/crates/nova-parser/tests/parser_tests.rs
+++ b/crates/nova-parser/tests/parser_tests.rs
@@ -1708,3 +1708,84 @@ fn malformed_text_ends_and_does_not_cascade() {
     let (_, errs) = parse_str(&nested);
     assert_eq!(errs.len(), 1, "{errs:?}");
 }
+
+#[test]
+fn a_methods_self_comes_first_once_and_without_a_type() {
+    let first = "`self` comes first: write it before the other parameters";
+    let once = "a method has one `self`";
+    let untyped = "`self` takes no type: it is always the type the method is for";
+    for (params, messages) in [
+        ("a: Int, «self»", vec![first]),
+        ("a: Int, mut «self»", vec![first]),
+        ("self, «self»", vec![once]),
+        ("self, a: Int, mut «self»", vec![once]),
+        ("self, «self», «self»", vec![once, once]),
+        ("«self»: String", vec![untyped]),
+        ("mut «self»: R", vec![untyped]),
+        ("«self»: Vec<Int>, a: Int", vec![untyped]),
+        // At most one for each `self`: twice, then not first, then typed.
+        ("a: Int, «self»: R", vec![first]),
+        ("self, «self»: R", vec![once]),
+        ("a: Int, «self», «self»: R", vec![first, once]),
+        ("«self»: R, «self»: R", vec![untyped, once]),
+    ] {
+        for member in [
+            format!("impl R {{ fn m({params}) {{}} }}"),
+            format!("impl A for R {{ pub async fn m({params}) {{}} }}"),
+            format!("trait A {{ fn m({params}) }}"),
+            // Read twice, and said once.
+            format!("trait A {{ fn m({params}) {{}} }}"),
+            format!("fn f() {{ impl R {{ fn m({params}) {{}} }} }}"),
+        ] {
+            assert_refused(&member, &messages);
+        }
+    }
+    assert_parses(
+        "impl R { fn a(self) {}\n fn b(mut self, x: Int) {}\n fn c() {}\n fn d(selfish: Int) {} }",
+    );
+}
+
+#[test]
+fn a_parameter_named_self_outside_a_method_is_a_name() {
+    for source in [
+        "fn f(self: Int) {}",
+        "fn f(a: Int, self: Int, self: Int) {}",
+        "fn f(a: Int, self) {}",
+        "component C(a: Int, self: Int) {}",
+        "extern \"C\" { fn f(a: Int, self: Int); }",
+        "fn f() { let g = |a, self| 1\n let self = 1 }",
+        "impl R { fn m(self) { let g = |a: Int, self: Int| 1\n fn n(a: Int, self: Int) {} } }",
+    ] {
+        assert_parses(source);
+    }
+}
+
+#[test]
+fn pub_is_refused_where_it_does_nothing() {
+    let import = "an import cannot be `pub`: Nova has no re-exports";
+    let impl_ = "an impl block cannot be `pub`: mark its methods `pub`";
+    let module = "a module declaration cannot be `pub`";
+    let extern_ = "an extern block cannot be `pub`: write a `pub fn` that calls its function";
+    for (source, message) in [
+        ("«pub» import a::{b}", import),
+        ("«pub» impl R { pub fn m(self) {} }", impl_),
+        ("«pub» impl A for R {}", impl_),
+        ("«pub» module a", module),
+        ("«pub» extern \"C\" { fn f(); }", extern_),
+        ("/// Said.\n@a «pub» impl R {}", impl_),
+        ("fn f() { «pub» impl R {} }", impl_),
+    ] {
+        assert_refused(source, &[message]);
+    }
+    assert_refused(
+        "«pub» import a::b::«»",
+        &[import, "expected a name (after `::`), found end of file"],
+    );
+    let (file, _) = parse_str("pub impl R { fn m(self) {} }\npub import a\nfn main() {}");
+    assert_eq!(file.items.len(), 3);
+    assert_parses(
+        "pub fn f() {}\npub record R {}\npub type T = Int\npub trait A {}\npub const C: Int = 1\npub component D() {}",
+    );
+    let (_, errs) = parse_str(&"pub impl R { fn m(a: Int, self) {} }\n".repeat(200));
+    assert_eq!(errs.len(), 400);
+}
diff --git a/crates/nova-typeck/src/check.rs b/crates/nova-typeck/src/check.rs
index 16fd3507..ae1e14a2 100644
--- a/crates/nova-typeck/src/check.rs
+++ b/crates/nova-typeck/src/check.rs
@@ -11910,23 +11910,6 @@ mod tests {
         assert!(error_codes(&r).contains(&"E0060"), "{:?}", r.diagnostics);
     }
 
-    #[test]
-    fn misplaced_mut_self_receiver_is_still_a_mutator() {
-        // `mut_self` must use the same `.any(…)` scan as `has_self`, because
-        // `method_sig_parts` strips a `self` at *any* position and the parser
-        // accepts a misplaced receiver. A `params[0]`-shaped predicate would
-        // classify this method as a non-mutator while the signature machinery
-        // still treated it as having a receiver — the two disagreeing about the
-        // same parameter. Everything else about this shape is pre-existing
-        // garbage (`self` ends up typed `Int`), so only the E0060 is asserted.
-        let r = check_src(
-            "record P { v: Int }\n\
-             impl P { fn odd(x: Int, mut self) -> Int { x } }\n\
-             fn main() { let p = P { v: 1 }\n println(\"${p.odd(1)}\") }",
-        );
-        assert!(error_codes(&r).contains(&"E0060"), "{:?}", r.diagnostics);
-    }
-
     #[test]
     fn mut_self_method_on_immutable_receiver_suggests_let_mut() {
         // The note is the actionable half of the diagnostic; pin it so a
diff --git a/selfhost/src/parser_tests.nova b/selfhost/src/parser_tests.nova
index 099a2daf..2159012a 100644
--- a/selfhost/src/parser_tests.nova
+++ b/selfhost/src/parser_tests.nova
@@ -450,3 +450,50 @@ fn a_range_pattern_has_both_its_ends() {
     )
     assert_eq(parse_errors("fn f() { match x { 1..2 | 3..=4 => 1\n 'a'..='z' => 2 } }"), "")
 }
+
+@test
+fn a_methods_self_comes_first_once_and_without_a_type() {
+    // At most one error for each `self`: twice, then not first, then typed;
+    // and once in a trait's method, which is read twice. Outside a method
+    // `self` is a name.
+    assert_eq(
+        parse_errors("impl R { fn m(a: Int, mut self) {} }"),
+        "PARSE 26 30 `self` comes first: write it before the other parameters\n",
+    )
+    assert_eq(
+        parse_errors("impl R { fn m(self, a: Int, self) {} }"),
+        "PARSE 28 32 a method has one `self`\n",
+    )
+    assert_eq(
+        parse_errors("impl R { fn m(self: R) {} }"),
+        "PARSE 14 18 `self` takes no type: it is always the type the method is for\n",
+    )
+    assert_eq(
+        parse_errors("trait A { fn m(self: R, self: R)\n fn n(a: Int, self: R) {} }"),
+        "PARSE 15 19 `self` takes no type: it is always the type the method is for\nPARSE 24 28 a method has one `self`\nPARSE 47 51 `self` comes first: write it before the other parameters\n",
+    )
+    assert_eq(
+        parse_errors(
+            "fn f(a: Int, self: Int) {}\nimpl R { fn m(mut self) { let g = |a, self| 1 } }",
+        ),
+        "",
+    )
+}
+
+@test
+fn pub_is_refused_where_it_does_nothing() {
+    assert_eq(
+        parse_errors("pub import a::{b}"),
+        "PARSE 0 3 an import cannot be `pub`: Nova has no re-exports\n",
+    )
+    assert_eq(
+        parse_errors("pub impl R { pub fn m(self) {} }"),
+        "PARSE 0 3 an impl block cannot be `pub`: mark its methods `pub`\n",
+    )
+    assert_eq(parse_errors("pub module a"), "PARSE 0 3 a module declaration cannot be `pub`\n")
+    assert_eq(
+        parse_errors("pub extern \"C\" { fn f(); }"),
+        "PARSE 0 3 an extern block cannot be `pub`: write a `pub fn` that calls its function\n",
+    )
+    assert_eq(parse_errors("pub fn f() {}\npub const C: Int = 1"), "")
+}
````

- [ ] **Step 2: Their reds.** Three calls:

  ```sh
  pick t7-red "113 3 1 2" --test parser_tests --test lsp
  pick t7-red-sh "7 1 0 1" --test selfhost -- the_fixed_cases the_corpus_dumps the_edge the_deep the_selfhost_tests_pass the_hir_dumps_agree_on_the_cases
  ntests t7-red "138 2"
  ```

  Expected: each `ok`, and these names, the second call's with N's own two
  beside it, as at Task 6:
  - `parser_tests`: `a_methods_self_comes_first_once_and_without_a_type` and
    `pub_is_refused_where_it_does_nothing` (no error, `left: []`);
    `lsp`: `a_second_self_is_one_error` (E0403, Task 5's, where P0001 is
    wanted);
  - `the_selfhost_tests_pass`, and N's own
    `a_methods_self_comes_first_once_and_without_a_type` and
    `pub_is_refused_where_it_does_nothing`.

  Green before the code: `a_parameter_named_self_outside_a_method_is_a_name`,
  which guards what stays right, and the differential over the eight new
  cases, since both compilers took such text alike.
- [ ] **Step 3: The code.** `patch_block t7-code`, then `build t7`.
  Expected: the 17 files; `exit 0, 0 warnings`.

<!-- patch t7-code -->
````diff
diff --git a/crates/nova-parser/src/grammar.rs b/crates/nova-parser/src/grammar.rs
index 2eee4fd8..2df6499c 100644
--- a/crates/nova-parser/src/grammar.rs
+++ b/crates/nova-parser/src/grammar.rs
@@ -837,7 +837,13 @@ impl<'a> Parser<'a> {
     fn try_parse_item(&mut self) -> Option<Spanned<Item>> {
         let start = self.peek_span();
         let (docs, attrs) = self.parse_item_prefix();
+        // Captured before `parse_visibility` consumes it, so that `pub` where
+        // it does nothing is an error at the `pub`.
+        let vis_span = self.peek_span();
         let vis = self.parse_visibility();
+        if vis == Visibility::Pub {
+            self.refuse_pub(vis_span);
+        }
 
         let item = match self.peek() {
             Token::Fn | Token::Async => {
@@ -1033,6 +1039,55 @@ impl<'a> Parser<'a> {
         })
     }
 
+    /// P0001 at a `pub`, `span`, before an item that `pub` does nothing for:
+    /// the item is read as if it were not there.
+    fn refuse_pub(&mut self, span: Span) {
+        let message = match self.peek() {
+            Token::Import => "an import cannot be `pub`: Nova has no re-exports",
+            Token::Impl => "an impl block cannot be `pub`: mark its methods `pub`",
+            Token::Module => "a module declaration cannot be `pub`",
+            Token::Extern => {
+                "an extern block cannot be `pub`: write a `pub fn` that calls its function"
+            }
+            _ => return,
+        };
+        self.errors.push(ParseError::Custom {
+            message: message.into(),
+            span,
+        });
+    }
+
+    /// P0001 at each `self` of a method's `params` that is a second one, that
+    /// does not come first, or that has a type: one for each, the first of
+    /// the three that it is (6.7c0 spec §3.5). Only a method's `self` is the
+    /// value it is called on: a function, a component, an `extern` function
+    /// and a closure may have a parameter of that name, which is one like any
+    /// other, so the loops over an `impl`'s and a trait's members ask.
+    fn check_receiver(&mut self, params: &[Param]) {
+        let mut seen = false;
+        for (i, param) in params.iter().enumerate() {
+            if param.name.value != "self" {
+                continue;
+            }
+            let message = if seen {
+                "a method has one `self`"
+            } else if i > 0 {
+                "`self` comes first: write it before the other parameters"
+            } else if param.ty.span != param.name.span {
+                // With no type written, `parse_param` puts one at the name.
+                "`self` takes no type: it is always the type the method is for"
+            } else {
+                seen = true;
+                continue;
+            };
+            seen = true;
+            self.errors.push(ParseError::Custom {
+                message: message.into(),
+                span: param.name.span,
+            });
+        }
+    }
+
     fn parse_params(&mut self) -> Vec<Param> {
         let mut params = Vec::new();
         while !self.check(&Token::RParen) && !self.is_at_end() {
@@ -1313,6 +1368,7 @@ impl<'a> Parser<'a> {
                     self.told = None;
                     let func_vis = Visibility::Private;
                     if let Some(mut func) = self.parse_function(func_vis) {
+                        self.check_receiver(&func.params);
                         func.docs = docs;
                         func.attrs = attrs;
                         items.push(TraitItem::Provided(func));
@@ -1320,6 +1376,7 @@ impl<'a> Parser<'a> {
                 } else {
                     // Required method — expect semicolon.
                     self.eat(&Token::Semicolon);
+                    self.check_receiver(&sig.params);
                     sig.docs = docs;
                     sig.attrs = attrs;
                     items.push(TraitItem::Required(sig));
@@ -1418,6 +1475,7 @@ impl<'a> Parser<'a> {
             match self.peek() {
                 Token::Fn | Token::Async => {
                     if let Some(mut f) = self.parse_function(vis) {
+                        self.check_receiver(&f.params);
                         f.docs = docs;
                         f.attrs = attrs;
                         functions.push(f);
diff --git a/crates/nova-typeck/src/check.rs b/crates/nova-typeck/src/check.rs
index ae1e14a2..60988da1 100644
--- a/crates/nova-typeck/src/check.rs
+++ b/crates/nova-typeck/src/check.rs
@@ -476,10 +476,12 @@ impl<'a> Checker<'a> {
     }
 
     /// E0403 for each parameter whose name repeats in one list; `_` binds
-    /// nothing, so it may.
+    /// nothing, so it may. A method's second `self` is the parser's error
+    /// already, which an editor shows beside the checker's.
     fn check_duplicate_params(&mut self, params: &[ast::Param], owner: &str) {
+        let exempt = |name: &str| name == "_" || (owner == "method" && name == "self");
         self.check_duplicate_names(
-            params.iter().map(|p| &p.name).filter(|n| n.value != "_"),
+            params.iter().map(|p| &p.name).filter(|n| !exempt(&n.value)),
             &format!("a parameter of this {owner}"),
         );
     }
@@ -1041,10 +1043,11 @@ impl<'a> Checker<'a> {
                     params: m_params,
                     ret: m_ret,
                     // `any`, not `first`: `method_sig_parts` strips *every*
-                    // parameter named `self`, and the parser accepts a misplaced
-                    // receiver (`fn m(x: Int, self)`), so the same predicate must
-                    // decide both or `params` and `has_self` disagree. Mirrors
-                    // `collect_impls`.
+                    // parameter named `self`, so the same predicate must decide
+                    // both or `params` and `has_self` disagree. The parser
+                    // refuses a misplaced or a second `self` (P0001) but keeps
+                    // it in the tree, which an editor has checked all the same.
+                    // Mirrors `collect_impls`.
                     has_self: params.iter().any(|p| p.name.value == "self"),
                     // The same predicate `collect_impls` uses for the impl side
                     // of this flag, for the same reason `has_self` uses `any`:
@@ -1504,13 +1507,10 @@ impl<'a> Checker<'a> {
                 // `check_fn_body` zips positionally. The predicate mirrors
                 // `method_sig_parts`, which strips *every* param named `self`, so
                 // `sig.params.len()` equals `f.params.len()` for a method with
-                // zero or exactly one `self` parameter — the only shapes this
-                // insert re-aligns. Nothing enforces that shape: a duplicated
-                // receiver (`impl P { fn g(self, self) -> Int { 1 } }`) still
-                // checks `ok`, because `method_sig_parts` strips both `self`s but
-                // only one is re-inserted here, leaving `sig.params` one short of
-                // `f.params` and desynchronising the positional zip again —
-                // calling `p.g()` ICEs in codegen. Pre-existing, not fixed here.
+                // zero or exactly one `self` parameter, and the parser gives no
+                // other: a second `self`, or one that is not first, is its
+                // P0001 (6.7c0, ADR 0073). A file with one is checked only for
+                // an editor, which builds nothing from it.
                 let has_self = f.params.iter().any(|p| p.name.value == "self");
                 if has_self {
                     params.insert(0, self_ty.clone());
diff --git a/docs/errors/P0001.md b/docs/errors/P0001.md
index bf778a7a..11907e7a 100644
--- a/docs/errors/P0001.md
+++ b/docs/errors/P0001.md
@@ -20,6 +20,10 @@ or the end of the file. The other forms are:
 - `impl A<Int> for B`: a trait takes no type arguments, so write
   `impl A for B`; and an `impl` whose trait is no name, such as
   `impl [A] for B`;
+- a method's `self` out of place: it comes first, once and without a type,
+  `fn m(self, n: Int)`;
+- `pub` where it does nothing: on an `import`, an `impl`, a `module` or an
+  `extern` block;
 - a `>` too many after a type, such as the second in `Vec<Int>>`;
 - a few errors that say in full what is wrong, such as a `component`
   that writes its return type, or an associated type binding in an
diff --git a/selfhost/src/parse_item.nova b/selfhost/src/parse_item.nova
index 0355a761..2df02414 100644
--- a/selfhost/src/parse_item.nova
+++ b/selfhost/src/parse_item.nova
@@ -159,7 +159,14 @@ impl Parser {
     pub fn try_parse_item(mut self) -> Option<Spanned<Item>> {
         let start = self.peek_span()
         let (docs, attrs) = self.parse_item_prefix()
+        // Captured before `parse_visibility` consumes it, so that `pub` where
+        // it does nothing is an error at the `pub`.
+        let vis_span = self.peek_span()
         let vis = self.parse_visibility()
+        match vis {
+            VisibilityPub => self.refuse_pub(vis_span)
+            VisibilityPrivate => ()
+        }
 
         let item = match self.peek() {
             Fn | Async => {
@@ -371,6 +378,48 @@ impl Parser {
         )
     }
 
+    /// P0001 at a `pub`, `span`, before an item that `pub` does nothing for:
+    /// the item is read as if it were not there.
+    pub fn refuse_pub(mut self, span: Span) {
+        let message = match self.peek() {
+            Import => "an import cannot be `pub`: Nova has no re-exports"
+            Impl => "an impl block cannot be `pub`: mark its methods `pub`"
+            Module => "a module declaration cannot be `pub`"
+            Extern => "an extern block cannot be `pub`: write a `pub fn` that calls its function"
+            _ => return
+        }
+        self.errors.push(Custom(message, span))
+    }
+
+    /// P0001 at each `self` of a method's `params` that is a second one, that
+    /// does not come first, or that has a type: one for each, the first of
+    /// the three that it is. Only a method's `self` is the value it is called
+    /// on: a function, a component, an `extern` function and a closure may
+    /// have a parameter of that name, which is one like any other, so the
+    /// loops over an `impl`'s and a trait's members ask.
+    pub fn check_receiver(mut self, params: Vec<Param>) {
+        let mut seen = false
+        let mut i = 0
+        while i < params.len() {
+            let param = params.at(i)
+            if param.name.value == "self" {
+                let at = param.name.span
+                if seen {
+                    self.errors.push(Custom("a method has one `self`", at))
+                } else if i > 0 {
+                    let message = "`self` comes first: write it before the other parameters"
+                    self.errors.push(Custom(message, at))
+                } else if param.ty.span.start != at.start {
+                    // With no type written, `parse_param` puts one at the name.
+                    let message = "`self` takes no type: it is always the type the method is for"
+                    self.errors.push(Custom(message, at))
+                }
+                seen = true
+            }
+            i += 1
+        }
+    }
+
     pub fn parse_params(mut self) -> Vec<Param> {
         let mut params: Vec<Param> = Vec::new()
         while !self.check(RParen) && !self.is_at_end() {
@@ -615,6 +664,7 @@ impl Parser {
                         let func_vis = VisibilityPrivate
                         match self.parse_function(func_vis) {
                             Some(func) => {
+                                self.check_receiver(func.params)
                                 let mut func = func
                                 func.docs = docs
                                 func.attrs = attrs
@@ -625,6 +675,7 @@ impl Parser {
                     } else {
                         // Required method: expect semicolon.
                         let _ = self.eat(Semicolon)
+                        self.check_receiver(sig.params)
                         sig.docs = docs
                         sig.attrs = attrs
                         items.push(TraitItemRequired(sig))
@@ -708,6 +759,7 @@ impl Parser {
                 Fn | Async => {
                     match self.parse_function(vis) {
                         Some(f) => {
+                            self.check_receiver(f.params)
                             let mut f = f
                             f.docs = docs
                             f.attrs = attrs
diff --git a/selfhost/src/typeck.nova b/selfhost/src/typeck.nova
index 646556c5..68edd281 100644
--- a/selfhost/src/typeck.nova
+++ b/selfhost/src/typeck.nova
@@ -633,10 +633,15 @@ impl Checker {
     }
 
     /// E0403 for each parameter whose name repeats in one list; `_` binds
-    /// nothing, so it may (`check_duplicate_params`).
+    /// nothing, so it may, and a method's second `self` is the parser's
+    /// error already (`check_duplicate_params`).
     pub fn check_duplicate_params(mut self, params: Vec<Param>, owner: String) {
         let mut names: Vec<Spanned<String>> = Vec::new()
-        for p in params.iter() { if p.name.value != "_" { names.push(p.name) } }
+        for p in params.iter() {
+            let name = p.name.value
+            let exempt = name == "_" || (owner == "method" && name == "self")
+            if !exempt { names.push(p.name) }
+        }
         self.check_duplicate_names(names, "a parameter of this ${owner}")
     }
 
````

- [ ] **Step 4: Their greens.** Step 2's three calls, with the tags `t7-green`,
  `t7-green-sh` and `t7` and the figures `"116 0 1 2"`, `"8 0 0 1"` and `"140
  0"`. Expected: no name, each `ok`.
- [ ] **Step 5: The close:** `checks t7`; `S3 t7 "3069 1 9 121"`; `SH3 t7`;
  then

  ```sh
  commit t7 "self comes first, once and untyped, and pub goes where it means something" && same c6596d1a
  ```

  Expected: each `ok` (3 tests more than after Task 6: four new ones, less
  the unit test taken away); ` 17 files changed, 362 insertions(+), 36
  deletions(-)`; nothing more. The replay printed each line as here,
  `90ef652e`: the builds 23 s and 30 s, `checks` 21 s, `S3` 5m43, `SH3` 3m30.

### Task 8: the lexer refuses a number run into a word, one too large, and a lone CR

**Files:** `t8-tests` (19 files, +489 -35):
- ten new cases, five `a_lone_carriage_return_*`, `numbers_run_into_a_word`
  and the same `_and_too_large`, `numbers_that_are_too_large`,
  `numbers_as_they_stay` and `unicode_escapes_hold_hex_digits_alone`; and
  three changed, `float_underscore_after_zero`, `floats_and_exponents` and
  `integers_at_the_edges`;
- `crates/nova-lexer/tests/lexer_tests.rs`, the units of
  `crates/nova-diagnostics/src/lib.rs`, `crates/nova-cli/tests/fuzz.rs` (its
  literals' edges), and `selfhost.rs` and `selfhost/fuzz.rs`, where the soup
  must hold eleven lex errors where it held seven;
- `selfhost/src/lexer_tests.nova`.

`t8-code` (6 files, +290 -115): `number` and `carriage_return` in
`crates/nova-lexer/src/lib.rs` and `selfhost/src/lexer.nova`, a `//` or `///`
comment that ends at a lone carriage return, and the braces of a Unicode
escape that hold hex digits alone; the errors in `error.rs` and the same
`lexer.nova`; a lone carriage return drawn as a space in
`crates/nova-diagnostics/src/render.rs`, S0's alone (N shows no line of the
source); the page `docs/errors/L0001.md`; and a comment of
`tests/runtime/json_traits.nova`.

- [ ] **Step 1: The tests.** `patch_block t8-tests`, then `build t8-red`.
  Expected: this block's own lines of `git apply` first, then nine ` M` and
  ten `??`; `exit 0, 0 warnings`.

  **The raw carriage returns.** The block holds 17, on seven lines of the
  five `a_lone_carriage_return_*` cases. Three of those lines end in one, so
  `git apply` names them, and these alone: `$X/t8-tests.patch:83`, `:106` and
  `:107`, each `trailing whitespace.` with the line after it, then `warning: 3
  lines add whitespace errors.` It exits 0 and changes no byte. The last of
  the five cases, and it alone in this block, has no newline at its end. No
  other block prints anything of the kind. That the bytes came through:

  ```sh
  cat crates/nova-cli/tests/selfhost/cases/a_lone_carriage_return_*.nova | tr -dc '\r' | wc -c
  ```

  Expected: `17`. Another number means that something between the split and
  here changed line ends: stop, and find what did.

<!-- patch t8-tests -->
````diff
diff --git a/crates/nova-cli/tests/fuzz.rs b/crates/nova-cli/tests/fuzz.rs
index 30a0b1fc..bf9697fb 100644
--- a/crates/nova-cli/tests/fuzz.rs
+++ b/crates/nova-cli/tests/fuzz.rs
@@ -621,6 +621,10 @@ fn literal_edges() -> Vec<String> {
         "0x",
         "0xffffffffffffffffffff",
         "0b2",
+        "0b12",
+        "5i64",
+        "1.5e+",
+        "99999999999999999999x",
         "0o9",
         "1e999",
         "1e",
@@ -639,6 +643,8 @@ fn literal_edges() -> Vec<String> {
         "r#\"open",
         "/* open",
         "*/",
+        "// a\r// b\r",
+        "/* a\r",
     ]
     .iter()
     .map(|s| s.to_string())
@@ -646,6 +652,7 @@ fn literal_edges() -> Vec<String> {
     edges.push(format!("'{BS}u{{110000}}'"));
     edges.push(format!("\"{BS}u{{d800}}\""));
     edges.push(format!("\"{BS}u{{}}\""));
+    edges.push(format!("\"{BS}u{{+41}}\""));
     edges
 }
 
diff --git a/crates/nova-cli/tests/selfhost.rs b/crates/nova-cli/tests/selfhost.rs
index 293901f4..98fe109a 100644
--- a/crates/nova-cli/tests/selfhost.rs
+++ b/crates/nova-cli/tests/selfhost.rs
@@ -190,15 +190,19 @@ const MUTATION_COUNT: usize = 250;
 const DEEP_SEEDS: [u64; 2] = [201, 202];
 const DEEP_MIXED: usize = 20;
 
-/// The beginning of each of the seven lex errors' messages
+/// Words of each of the eleven lex errors' messages, no other's
 /// (nova-lexer's `error.rs`).
-const LEX_ERRORS: [&str; 7] = [
+const LEX_ERRORS: [&str; 11] = [
     "unterminated string literal",
     "unterminated string interpolation",
     "unterminated block comment",
     "invalid escape sequence",
     "invalid unicode escape sequence",
-    "invalid numeric literal",
+    "expected `\"` after the `#`s of a raw string",
+    "invalid number `",
+    "is too large for an `Int`",
+    "is too large for a `Float`",
+    "a carriage return with no line feed after it",
     "unexpected character",
 ];
 
@@ -952,7 +956,7 @@ fn the_soup_agrees_and_holds_every_lex_error() {
                 && line
                     .splitn(4, ' ')
                     .nth(3)
-                    .is_some_and(|m| m.starts_with(error))
+                    .is_some_and(|m| m.contains(error))
         });
         assert!(found, "no `{error}` in the soup of seeds {SOUP_SEEDS:?}");
     }
diff --git a/crates/nova-cli/tests/selfhost/cases/a_lone_carriage_return_after_a_comment.nova b/crates/nova-cli/tests/selfhost/cases/a_lone_carriage_return_after_a_comment.nova
new file mode 100644
index 00000000..72f79c71
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/a_lone_carriage_return_after_a_comment.nova
@@ -0,0 +1 @@
+// The comment ends at it, so this is not hidden:fn main() { f() } // c//// d/* e  */ fn g() {}
diff --git a/crates/nova-cli/tests/selfhost/cases/a_lone_carriage_return_after_a_doc_comment.nova b/crates/nova-cli/tests/selfhost/cases/a_lone_carriage_return_after_a_doc_comment.nova
new file mode 100644
index 00000000..9f32062d
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/a_lone_carriage_return_after_a_doc_comment.nova
@@ -0,0 +1,3 @@
+/// The doc comment ends at it./// So does this.fn main() {}
+/// And this.
+fn f() {}
diff --git a/crates/nova-cli/tests/selfhost/cases/a_lone_carriage_return_in_a_block_comment.nova b/crates/nova-cli/tests/selfhost/cases/a_lone_carriage_return_in_a_block_comment.nova
new file mode 100644
index 00000000..66554004
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/a_lone_carriage_return_in_a_block_comment.nova
@@ -0,0 +1,2 @@
+/* A lone carriage return:  the comment does not end at it. */
+fn main() {}
diff --git a/crates/nova-cli/tests/selfhost/cases/a_lone_carriage_return_in_a_string.nova b/crates/nova-cli/tests/selfhost/cases/a_lone_carriage_return_in_a_string.nova
new file mode 100644
index 00000000..cf75b04a
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/a_lone_carriage_return_in_a_string.nova
@@ -0,0 +1 @@
+fn main() { f("ab", r"ab", '', "${a}") }
diff --git a/crates/nova-cli/tests/selfhost/cases/a_lone_carriage_return_in_white_space.nova b/crates/nova-cli/tests/selfhost/cases/a_lone_carriage_return_in_white_space.nova
new file mode 100644
index 00000000..58cc89d8
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/a_lone_carriage_return_in_white_space.nova
@@ -0,0 +1,2 @@
+fn main() {    let a = 1
+    let b = 2}
\ No newline at end of file
diff --git a/crates/nova-cli/tests/selfhost/cases/float_underscore_after_zero.nova b/crates/nova-cli/tests/selfhost/cases/float_underscore_after_zero.nova
index 846f06ec..11fb0e96 100644
--- a/crates/nova-cli/tests/selfhost/cases/float_underscore_after_zero.nova
+++ b/crates/nova-cli/tests/selfhost/cases/float_underscore_after_zero.nova
@@ -1,5 +1,7 @@
 // The 5.0 spike's one difference: its float workaround trimmed the leading
-// zeros before it removed the `_`, and misread `0_81.5`.
+// zeros before it removed the `_`, and misread `0_81.5`. An exponent's
+// digits have no `_`: `00_1.25e1_0` is one invalid number.
 let a = 0_81.5
 let b = 00_1.25e1_0
+let b = 00_1.25e10
 let c = 0_0.5
diff --git a/crates/nova-cli/tests/selfhost/cases/floats_and_exponents.nova b/crates/nova-cli/tests/selfhost/cases/floats_and_exponents.nova
index 9359dc18..68c67182 100644
--- a/crates/nova-cli/tests/selfhost/cases/floats_and_exponents.nova
+++ b/crates/nova-cli/tests/selfhost/cases/floats_and_exponents.nova
@@ -1,4 +1,6 @@
-// Floats: exponents with and without a sign, `_` in each part, and the
-// texts that are not one float: `1.e5`, `1._0`, `.5`, `5.`, `1.5e`.
+// Floats: exponents with and without a sign, `_` in the digits before the
+// exponent, one too large and one so small that it is 0; and the texts that
+// are not one float: `1._0`, `.5`, `5.` are more tokens, and `1.5e`, `1e_5`
+// and `1.0e1_0` run into a word, since an exponent has no `_`.
 let a = 1e5 1E+5 1e-5 1_000.5e1_0 1.0e10 1e400 1.0e-400 00.5 1_.5
 let b = 1.e5 1._0 .5 5. 5.. 5..6 1.5.6 0.1e 1.5e 1.5e+ 1e_5 1e+_5
diff --git a/crates/nova-cli/tests/selfhost/cases/integers_at_the_edges.nova b/crates/nova-cli/tests/selfhost/cases/integers_at_the_edges.nova
index f9aa7bb7..22617fb1 100644
--- a/crates/nova-cli/tests/selfhost/cases/integers_at_the_edges.nova
+++ b/crates/nova-cli/tests/selfhost/cases/integers_at_the_edges.nova
@@ -1,6 +1,7 @@
-// Integers at Int's edges: one past the largest overflows, in each radix,
-// so its first digit is an unexpected character and lexing moves on one
-// character; `_` after a prefix, and a prefix with no digit, are no integer.
+// Integers at Int's edges: one past the largest is too large, in each radix,
+// and is one token and one error; `_` after a prefix, a prefix with no digit
+// and a digit of another radix run the number into a word, which is one
+// error over the whole run.
 let a = 9223372036854775807
 let b = 9223372036854775808
 let c = -9223372036854775808
diff --git a/crates/nova-cli/tests/selfhost/cases/numbers_as_they_stay.nova b/crates/nova-cli/tests/selfhost/cases/numbers_as_they_stay.nova
new file mode 100644
index 00000000..03b2c293
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/numbers_as_they_stay.nova
@@ -0,0 +1,4 @@
+// `.` ends a number, `_` is one of its digits, and a leading 0 is one.
+fn main() { f(t.0.1, 1.max(2), 1_000, 1_, 007, 0x1_F, 1e-400)
+    for i in 1..5 { }
+    for i in 1..=5 { } }
diff --git a/crates/nova-cli/tests/selfhost/cases/numbers_run_into_a_word.nova b/crates/nova-cli/tests/selfhost/cases/numbers_run_into_a_word.nova
new file mode 100644
index 00000000..36bcdf01
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/numbers_run_into_a_word.nova
@@ -0,0 +1,7 @@
+// A letter, a digit or a `_` straight after a number: one error over the
+// whole run, one token, and none from the parser after it.
+fn f() -> Int { 0b12 + 0o78 + 0xfg + 0XFF + 1abc + 5i64 }
+fn g() -> Float { 1.5e + 1.5f64 * 1e5x }
+fn main() { f(1st, 2nd)
+    match x { 1..9z => 1
+        3k => 2 } }
diff --git a/crates/nova-cli/tests/selfhost/cases/numbers_run_into_a_word_and_too_large.nova b/crates/nova-cli/tests/selfhost/cases/numbers_run_into_a_word_and_too_large.nova
new file mode 100644
index 00000000..9319ffbd
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/numbers_run_into_a_word_and_too_large.nova
@@ -0,0 +1,2 @@
+// Both at once is the first error alone.
+fn main() { f(99999999999999999999x, 1e400x, 0xFFFFFFFFFFFFFFFFFz) }
diff --git a/crates/nova-cli/tests/selfhost/cases/numbers_that_are_too_large.nova b/crates/nova-cli/tests/selfhost/cases/numbers_that_are_too_large.nova
new file mode 100644
index 00000000..ce77fe39
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/numbers_that_are_too_large.nova
@@ -0,0 +1,7 @@
+// Past `Int` and past `Float`, once each, and none from the parser: in a
+// pattern, a range, a tuple's index and behind a `-` too.
+const A: Int = 9_223_372_036_854_775_808
+const B: Float = 1e400 + 1_0.0e999
+fn main() { let x = -9223372036854775808
+    match x { 1..=99999999999999999999 => t.99999999999999999999
+        0xFFFFFFFFFFFFFFFFF => 1e-400 } }
diff --git a/crates/nova-cli/tests/selfhost/cases/unicode_escapes_hold_hex_digits_alone.nova b/crates/nova-cli/tests/selfhost/cases/unicode_escapes_hold_hex_digits_alone.nova
new file mode 100644
index 00000000..965bde1d
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/unicode_escapes_hold_hex_digits_alone.nova
@@ -0,0 +1,3 @@
+// A `+`, a `-`, a space or a `_` in the braces is no hex digit; leading
+// zeros are.
+fn main() { f("\u{+41}", "a\u{-41}b", "\u{ 41}", "\u{4_1}", "\u{000000000041}") }
diff --git a/crates/nova-cli/tests/selfhost/fuzz.rs b/crates/nova-cli/tests/selfhost/fuzz.rs
index 6a11dd9a..b9f6f941 100644
--- a/crates/nova-cli/tests/selfhost/fuzz.rs
+++ b/crates/nova-cli/tests/selfhost/fuzz.rs
@@ -9,7 +9,7 @@
 //!
 //! 1. [`soup`]: lexical soup, as the 5.0 spike's `gen.py` made it, with
 //!    more atoms and an unterminated tail now and then, weighted so that
-//!    all seven lex errors occur among the fixed seeds' inputs.
+//!    all eleven lex errors occur among the fixed seeds' inputs.
 //! 2. [`mutate`]: a corpus file, lexed by S0's lexer into its tokens'
 //!    spans, then edited a few times: a whole token deleted, duplicated,
 //!    swapped with another or inserted elsewhere, or one ASCII byte
@@ -237,7 +237,7 @@ fn atoms() -> Vec<String> {
 
 /// Endings that leave something open at the end of the file: what
 /// `UnterminatedInterpolation`, `UnterminatedBlockComment`,
-/// `UnterminatedString` and `InvalidNumberLiteral` need, and random soup
+/// `UnterminatedString` and `InvalidRawString` need, and random soup
 /// rarely makes.
 const TAILS: [&str; 12] = [
     "\"${",
diff --git a/crates/nova-diagnostics/src/lib.rs b/crates/nova-diagnostics/src/lib.rs
index 7b66d4a2..95185ac8 100644
--- a/crates/nova-diagnostics/src/lib.rs
+++ b/crates/nova-diagnostics/src/lib.rs
@@ -367,6 +367,45 @@ mod tests {
         assert!(help < see, "{out}");
     }
 
+    /// A carriage return with no line feed after it would send a terminal
+    /// back over the line's start, and has no width for a caret.
+    #[test]
+    fn a_lone_carriage_return_is_shown_as_a_space() {
+        let mut db = FileDb::new();
+        let mac = db.add("mac.nova", "fn main() {\r    a()\r}\r");
+        let thai = db.add("t.nova", "let ก = 1\r\nlet b\r\r\n");
+        let d = Diagnostic::error("E0000", "a carriage return")
+            .with_primary_label(Span::new(11, 12, mac), "here")
+            .with_secondary_label(Span::new(16, 17, mac), "`a`")
+            .with_secondary_label(Span::new(21, 22, mac), "the last");
+        let crlf = Diagnostic::warning("E0000", "after a CRLF line")
+            .with_primary_label(Span::new(18, 19, thai), "here");
+        let out = render::render_to_string(&db, &[d, crlf]);
+        let want = [
+            "error[E0000]: a carriage return",
+            "  ┌─ mac.nova:1:12",
+            "  │",
+            "1 │ fn main() {     a() } ",
+            "  │            ^    -    - the last",
+            "  │            │    │     ",
+            "  │            │    `a`",
+            "  │            here",
+            "  │",
+            "  = see https://sakeerin.github.io/nova/errors/E0000.html",
+            "",
+            "warning[E0000]: after a CRLF line",
+            "  ┌─ t.nova:2:6",
+            "  │",
+            "2 │ let b ",
+            "  │      ^ here",
+            "  │",
+            "  = see https://sakeerin.github.io/nova/errors/E0000.html",
+            "",
+            "",
+        ];
+        assert_eq!(out, want.join("\n"));
+    }
+
     #[test]
     fn a_code_s_url_is_its_page_on_the_site() {
         // 6.7b spec §3.5.6: the address written out, so that a change to
diff --git a/crates/nova-lexer/tests/lexer_tests.rs b/crates/nova-lexer/tests/lexer_tests.rs
index 30298d04..f6e4a8d6 100644
--- a/crates/nova-lexer/tests/lexer_tests.rs
+++ b/crates/nova-lexer/tests/lexer_tests.rs
@@ -717,7 +717,14 @@ fn the_marks_leave_the_tokens_as_they_were() {
 
 #[test]
 fn a_lone_carriage_return_is_a_line_break() {
-    assert_eq!(marks("b\r(d)")[1], ("(".to_string(), true));
+    // It is an error too, once a file (6.7c0), and the marks stay.
+    let source = "b\r(d)";
+    let mut db = FileDb::new();
+    let file = db.add("<test>", source);
+    let (tokens, errs) = lex(source, file);
+    assert_eq!(errs.len(), 1, "{errs:?}");
+    assert!(tokens.line_break_before(1));
+    assert!(!tokens.line_break_before(2));
 }
 
 // ── Tuple indexes: the split after a `.` (5.0 spec §4.2) ───────────────────
@@ -911,3 +918,256 @@ fn the_token_dump_of_nothing_is_eof() {
     assert_eq!(dump_tokens(""), "0 0 Eof\n");
     assert_eq!(dump_tokens("\r\n1"), "2 3 Int 1 NL PD\n3 3 Eof\n");
 }
+
+/// Lex `source` and say `want`: each token but the last, with its text, and
+/// each error, with its text.
+#[track_caller]
+fn assert_lexes(source: &str, toks: &[(Token, &str)], errors: &[(&str, &str)]) {
+    let mut db = FileDb::new();
+    let file = db.add("<test>", source);
+    let (got, errs) = lex(source, file);
+    let text = |s: nova_diagnostics::Span| &source[s.start as usize..s.end as usize];
+    let got: Vec<(Token, &str)> = got
+        .into_iter()
+        .filter(|t| t.value != Token::Eof)
+        .map(|t| (t.value, text(t.span)))
+        .collect();
+    assert_eq!(got, toks, "{source:?}");
+    let errs: Vec<(String, &str)> = errs
+        .iter()
+        .map(|e| (e.to_string(), text(e.span())))
+        .collect();
+    let want: Vec<(String, &str)> = errors.iter().map(|(m, t)| ((*m).to_owned(), *t)).collect();
+    assert_eq!(errs, want, "{source:?}");
+}
+
+#[test]
+fn a_number_run_into_a_word_is_one_error_over_the_whole_run() {
+    for (run, token) in [
+        ("0b12", Token::Int(1)),
+        ("0b2", Token::Int(0)),
+        ("0o78", Token::Int(7)),
+        ("0xfg", Token::Int(15)),
+        ("0xff_z1", Token::Int(255)),
+        ("0XFF", Token::Int(0)),
+        ("0x", Token::Int(0)),
+        ("0x_1", Token::Int(0)),
+        ("1abc", Token::Int(1)),
+        ("5i64", Token::Int(5)),
+        ("1_000k", Token::Int(1000)),
+        ("1e", Token::Int(1)),
+        ("1.5e", Token::Float(1.5)),
+        ("1.5f64", Token::Float(1.5)),
+        ("1e5x", Token::Float(1e5)),
+        ("1.0e1_0", Token::Float(10.0)),
+        // Too large as well: that is not said too.
+        ("99999999999999999999x", Token::Int(i64::MAX)),
+        ("1e400x", Token::Float(f64::INFINITY)),
+    ] {
+        let message =
+            format!("invalid number `{run}`: it has a character that is not one of its digits");
+        for (before, after) in [("", ""), ("(", ")"), ("-", "+ 2")] {
+            let source = format!("{before}{run}{after}");
+            let mut toks = Vec::new();
+            match before {
+                "(" => toks.push((Token::LParen, "(")),
+                "-" => toks.push((Token::Minus, "-")),
+                _ => {}
+            }
+            toks.push((token.clone(), run));
+            match after {
+                ")" => toks.push((Token::RParen, ")")),
+                "+ 2" => toks.extend([(Token::Plus, "+"), (Token::Int(2), "2")]),
+                _ => {}
+            }
+            assert_lexes(&source, &toks, &[(&message, run)]);
+        }
+    }
+}
+
+#[test]
+fn a_number_too_large_is_one_error_over_all_of_it() {
+    for run in [
+        "9223372036854775808",
+        "99_999_999_999_999_999_999",
+        "0x8000000000000000",
+        "0b1000000000000000000000000000000000000000000000000000000000000000",
+        "0o1000000000000000000000",
+    ] {
+        let message = format!("the number `{run}` is too large for an `Int`");
+        assert_lexes(run, &[(Token::Int(i64::MAX), run)], &[(&message, run)]);
+        assert_lexes(
+            &format!("-{run};"),
+            &[
+                (Token::Minus, "-"),
+                (Token::Int(i64::MAX), run),
+                (Token::Semicolon, ";"),
+            ],
+            &[(&message, run)],
+        );
+    }
+    for run in ["1e400", "1_0.5e999", "1e99999999999999999999"] {
+        let message = format!("the number `{run}` is too large for a `Float`");
+        assert_lexes(
+            run,
+            &[(Token::Float(f64::INFINITY), run)],
+            &[(&message, run)],
+        );
+    }
+}
+
+#[test]
+fn numbers_that_are_right_stay_as_they_were() {
+    assert_lexes(
+        "1_000 1_ 007 0x7FFF_FFFF_FFFF_FFFF 9223372036854775807 1e-400 0_81.5 1e308",
+        &[
+            (Token::Int(1000), "1_000"),
+            (Token::Int(1), "1_"),
+            (Token::Int(7), "007"),
+            (Token::Int(i64::MAX), "0x7FFF_FFFF_FFFF_FFFF"),
+            (Token::Int(i64::MAX), "9223372036854775807"),
+            (Token::Float(0.0), "1e-400"),
+            (Token::Float(81.5), "0_81.5"),
+            (Token::Float(1e308), "1e308"),
+        ],
+        &[],
+    );
+    assert_lexes(
+        "t.0.1 1..5 1.max(2)",
+        &[
+            (ident("t"), "t"),
+            (Token::Dot, "."),
+            (Token::Int(0), "0"),
+            (Token::Dot, "."),
+            (Token::Int(1), "1"),
+            (Token::Int(1), "1"),
+            (Token::DotDot, ".."),
+            (Token::Int(5), "5"),
+            (Token::Int(1), "1"),
+            (Token::Dot, "."),
+            (ident("max"), "max"),
+            (Token::LParen, "("),
+            (Token::Int(2), "2"),
+            (Token::RParen, ")"),
+        ],
+        &[],
+    );
+}
+
+#[test]
+fn a_raw_strings_broken_start_says_what_is_missing() {
+    let message = "expected `\"` after the `#`s of a raw string";
+    assert_lexes("r#a", &[(ident("a"), "a")], &[(message, "r#")]);
+    assert_lexes("r##", &[], &[(message, "r##")]);
+}
+
+#[test]
+fn a_unicode_escape_holds_hex_digits_alone() {
+    let message = "invalid unicode escape sequence";
+    for hex in ["+41", "-41", " 41", "4_1", "", "zz", "+", "110000", "d800"] {
+        let source = format!("\"\\u{{{hex}}}\"");
+        let escape = &source[1..source.len() - 1];
+        assert_lexes(
+            &source,
+            &[(Token::StrStart, "\""), (Token::StrEnd, "\"")],
+            &[(message, escape)],
+        );
+    }
+    let source = "\"\\u{000000000041}\"";
+    assert_lexes(
+        source,
+        &[
+            (Token::StrStart, "\""),
+            (part("A"), &source[1..source.len() - 1]),
+            (Token::StrEnd, "\""),
+        ],
+        &[],
+    );
+}
+
+const LONE_CR: &str = "a carriage return with no line feed after it: save the file with LF or \
+                       CRLF line ends";
+
+#[test]
+fn a_lone_carriage_return_is_an_error_once_a_file() {
+    let (a, b) = ((ident("a"), "a"), (ident("b"), "b"));
+    // The first alone, and not one that a line feed follows.
+    assert_lexes("a\rb", &[a.clone(), b.clone()], &[(LONE_CR, "\r")]);
+    assert_lexes("a\r\nb\r\n", &[a.clone(), b.clone()], &[]);
+    assert_lexes("a\r\r\nb\r", &[a.clone(), b.clone()], &[(LONE_CR, "\r")]);
+    assert_lexes("\r", &[], &[(LONE_CR, "\r")]);
+    // A comment ends at it, so what follows is not hidden.
+    assert_lexes(
+        "// c\ra\r// d\rb",
+        &[a.clone(), b.clone()],
+        &[(LONE_CR, "\r")],
+    );
+    assert_lexes(
+        "/// c \ra\r/// d\rb",
+        &[
+            (Token::DocComment(" c".into()), "/// c "),
+            a.clone(),
+            (Token::DocComment(" d".into()), "/// d"),
+            b.clone(),
+        ],
+        &[(LONE_CR, "\r")],
+    );
+    // With CRLF, a doc comment's token goes to the line feed, as before.
+    assert_lexes(
+        "/// c\r\nb",
+        &[(Token::DocComment(" c".into()), "/// c\r"), b.clone()],
+        &[],
+    );
+    // In a block comment it is outside a string too, and an error by itself.
+    assert_lexes("/* \r */ a", std::slice::from_ref(&a), &[(LONE_CR, "\r")]);
+    assert_lexes("/* \r */ a\rb", &[a.clone(), b.clone()], &[(LONE_CR, "\r")]);
+    assert_lexes("/* \r\n */ a", std::slice::from_ref(&a), &[]);
+    assert_lexes("/* \r", &[], &[("unterminated block comment", "/* \r")]);
+}
+
+#[test]
+fn a_carriage_return_in_a_strings_text_is_kept() {
+    for (source, toks) in [
+        (
+            "\"a\rb\"",
+            vec![
+                (Token::StrStart, "\""),
+                (part("a\rb"), "a\rb"),
+                (Token::StrEnd, "\""),
+            ],
+        ),
+        (
+            "r\"a\rb\"",
+            vec![(Token::RawStr("a\rb".into()), "r\"a\rb\"")],
+        ),
+        ("'\r'", vec![(Token::Char('\r'), "'\r'")]),
+    ] {
+        assert_lexes(source, &toks, &[]);
+    }
+    // In a hole it is not the string's text.
+    assert_lexes(
+        "\"${a\r}\"",
+        &[
+            (Token::StrStart, "\""),
+            (Token::InterpOpen, "${"),
+            (ident("a"), "a"),
+            (Token::InterpClose, "}"),
+            (Token::StrEnd, "\""),
+        ],
+        &[(LONE_CR, "\r")],
+    );
+}
+
+#[test]
+fn comments_end_at_a_lone_carriage_return_as_at_a_line_break() {
+    let source = "// a\r// b\r\n// c\n// d";
+    let mut db = FileDb::new();
+    let file = db.add("<test>", source);
+    let (_, comments, errors) = lex_with_comments(source, file);
+    let texts: Vec<&str> = comments
+        .iter()
+        .map(|c| &source[c.span.start as usize..c.span.end as usize])
+        .collect();
+    assert_eq!(texts, ["// a", "// b", "// c", "// d"]);
+    assert_eq!(errors.len(), 1, "{errors:?}");
+}
diff --git a/selfhost/src/lexer_tests.nova b/selfhost/src/lexer_tests.nova
index f722ced1..e9257fad 100644
--- a/selfhost/src/lexer_tests.nova
+++ b/selfhost/src/lexer_tests.nova
@@ -23,7 +23,8 @@ fn u(rest: String) -> String { "\\" + "u" + rest }
 fn escapes_are_decoded_and_bad_ones_reported() {
     // Each escape decodes into the segment's text; `\q` is an error that drops
     // the text before it, after which the string goes on (lib.rs's
-    // `lex_string_content`).
+    // `lex_string_content`). The braces of a Unicode escape hold hex digits
+    // alone, so a `+` before them, which Rust's own reading takes, is one.
     let source = "\"a\\n\\t\\r\\\"\\\\\\0b\" \""
         + u("{41}")
         + u("{1F600}")
@@ -51,22 +52,21 @@ fn escapes_are_decoded_and_bad_ones_reported() {
             "56 57 StrPart \"Z\"",
             "57 58 StrEnd",
             "59 60 StrStart",
-            "60 67 StrPart \"A\"",
             "67 68 StrEnd",
             "68 68 Eof",
             "ERR 36 38 invalid escape sequence `\\q`",
             "ERR 43 51 invalid unicode escape sequence",
             "ERR 54 56 invalid escape sequence `\\u`",
+            "ERR 60 67 invalid unicode escape sequence",
         ],
     )
     assert_eq(dump_tokens(source), expected)
 }
 
 @test
-fn raw_strings_and_the_one_invalid_number_literal() {
+fn raw_strings_and_their_two_errors() {
     // A raw string ends at a `"` with as many `#`s as opened it. `r#` with no
-    // `"` is `InvalidNumberLiteral`, the only source of it; an unterminated
-    // raw string runs to the end.
+    // `"` is `InvalidRawString`; an unterminated raw string runs to the end.
     let source = "r\"a\\nb\" r#\"say \"hi\"\"# r##\"x\"#y\"## r#abc r\"open"
     let expected = dump_lines(
         [
@@ -75,7 +75,7 @@ fn raw_strings_and_the_one_invalid_number_literal() {
             "22 33 RawStr \"x\\x22#y\"",
             "36 39 Ident \"abc\"",
             "46 46 Eof",
-            "ERR 34 36 invalid numeric literal",
+            "ERR 34 36 expected `\"` after the `#`s of a raw string",
             "ERR 40 46 unterminated string literal",
         ],
     )
@@ -124,24 +124,24 @@ fn interpolation_holes_nest_and_count_their_braces() {
 }
 
 @test
-fn an_overflowing_integer_is_an_unexpected_first_digit() {
-    // logos's callback refuses an integer past `Int`, which is an
-    // `UnexpectedCharacter` at its first digit; lexing then moves on one
-    // character, so 20 nines give two errors and an integer of 18.
-    let source = "99999999999999999999 0xFFFFFFFFFFFFFFFFF 9223372036854775807 0b2 0x_1"
+fn a_number_too_large_is_one_error_over_all_of_it() {
+    // An integer past `Int` and a float past `Float` stay one token each, so
+    // that the parser gives no second error; a float that is too small is 0.
+    let source = "99999999999999999999 0xFFFFFFFFFFFFFFFFF 9223372036854775807 1e400 -1_0.0e999 1e-400"
     let expected = dump_lines(
         [
-            "2 20 Int 999999999999999999 PD",
-            "22 40 Ident \"xFFFFFFFFFFFFFFFFF\"",
+            "0 20 Int 9223372036854775807 PD",
+            "21 40 Int 9223372036854775807",
             "41 60 Int 9223372036854775807 PD",
-            "61 62 Int 0 PD",
-            "62 64 Ident \"b2\"",
-            "65 66 Int 0 PD",
-            "66 69 Ident \"x_1\"",
-            "69 69 Eof",
-            "ERR 0 1 unexpected character `9`",
-            "ERR 1 2 unexpected character `9`",
-            "ERR 21 22 unexpected character `0`",
+            "61 66 Float 7ff0000000000000",
+            "67 68 Minus",
+            "68 77 Float 7ff0000000000000",
+            "78 84 Float 0000000000000000",
+            "84 84 Eof",
+            "ERR 0 20 the number `99999999999999999999` is too large for an `Int`",
+            "ERR 21 40 the number `0xFFFFFFFFFFFFFFFFF` is too large for an `Int`",
+            "ERR 61 66 the number `1e400` is too large for a `Float`",
+            "ERR 68 77 the number `1_0.0e999` is too large for a `Float`",
         ],
     )
     assert_eq(dump_tokens(source), expected)
@@ -199,7 +199,8 @@ fn a_float_after_a_dot_splits_into_tuple_indexes() {
 @test
 fn line_breaks_are_marked_through_comments() {
     // A `\n` or a lone `\r` between two tokens marks the second, also inside
-    // a comment; a line comment's span stops before a `\r\n`.
+    // a comment; a line comment's span stops before a `\r\n`. The lone `\r`
+    // is an error too.
     let source = "a\n// c\nb /* x\n */ c\r d /* e */ f // g\r\nh \"i\nj\" k"
     let expected = dump_lines(
         [
@@ -214,6 +215,7 @@ fn line_breaks_are_marked_through_comments() {
             "45 46 StrEnd",
             "47 48 Ident \"k\"",
             "48 48 Eof",
+            "ERR 19 20 a carriage return with no line feed after it: save the file with LF or CRLF line ends",
             "COMMENT 2 6 Line",
             "COMMENT 9 17 Block",
             "COMMENT 23 30 Block",
@@ -327,3 +329,108 @@ fn descriptions_are_the_rust_ones() {
     assert_eq(Ident("a").description(), "identifier")
     assert_eq(Eof.description(), "end of file")
 }
+
+@test
+fn a_number_run_into_a_word_is_one_error_over_the_whole_run() {
+    // A letter, a digit or a `_` straight after a number is part of none: the
+    // run is one token and one error, too large as well or not. `.` ends a
+    // number.
+    let source = "0b12 0o78 0xfg 0XFF 0x 0x_1 1abc 5i64 1.5e 1.5e+ 1.0e1_0 99999999999999999999x 1e400x 1_000 007 1.max t.0.1 1..5"
+    let expected = dump_lines(
+        [
+            "0 4 Int 1",
+            "5 9 Int 7",
+            "10 14 Int 15",
+            "15 19 Int 0",
+            "20 22 Int 0",
+            "23 27 Int 0",
+            "28 32 Int 1",
+            "33 37 Int 5",
+            "38 42 Float 3ff8000000000000",
+            "43 47 Float 3ff8000000000000",
+            "47 48 Plus",
+            "49 56 Float 4024000000000000",
+            "57 78 Int 9223372036854775807",
+            "79 85 Float 7ff0000000000000",
+            "86 91 Int 1000",
+            "92 95 Int 7",
+            "96 97 Int 1 PD",
+            "97 98 Dot",
+            "98 101 Ident \"max\"",
+            "102 103 Ident \"t\"",
+            "103 104 Dot",
+            "104 105 Int 0 PD",
+            "105 106 Dot",
+            "106 107 Int 1 PD",
+            "108 109 Int 1 PD",
+            "109 111 DotDot",
+            "111 112 Int 5 PD",
+            "112 112 Eof",
+            "ERR 0 4 invalid number `0b12`: it has a character that is not one of its digits",
+            "ERR 5 9 invalid number `0o78`: it has a character that is not one of its digits",
+            "ERR 10 14 invalid number `0xfg`: it has a character that is not one of its digits",
+            "ERR 15 19 invalid number `0XFF`: it has a character that is not one of its digits",
+            "ERR 20 22 invalid number `0x`: it has a character that is not one of its digits",
+            "ERR 23 27 invalid number `0x_1`: it has a character that is not one of its digits",
+            "ERR 28 32 invalid number `1abc`: it has a character that is not one of its digits",
+            "ERR 33 37 invalid number `5i64`: it has a character that is not one of its digits",
+            "ERR 38 42 invalid number `1.5e`: it has a character that is not one of its digits",
+            "ERR 43 47 invalid number `1.5e`: it has a character that is not one of its digits",
+            "ERR 49 56 invalid number `1.0e1_0`: it has a character that is not one of its digits",
+            "ERR 57 78 invalid number `99999999999999999999x`: it has a character that is not one of its digits",
+            "ERR 79 85 invalid number `1e400x`: it has a character that is not one of its digits",
+        ],
+    )
+    assert_eq(dump_tokens(source), expected)
+}
+
+@test
+fn a_lone_carriage_return_is_an_error_once_a_file() {
+    // At the first outside a string's and a character's text, and comments
+    // end there; one that a line feed follows is none.
+    let source = "/// a\r// b\r/* c \r */ d \"e\rf\" '\r'\r\ng\r"
+    let expected = dump_lines(
+        [
+            "0 5 DocComment \" a\"",
+            "21 22 Ident \"d\" NL",
+            "23 24 StrStart",
+            "24 27 StrPart \"e\\x0df\"",
+            "27 28 StrEnd",
+            "29 32 Char 13",
+            "34 35 Ident \"g\" NL",
+            "36 36 Eof NL",
+            "ERR 5 6 a carriage return with no line feed after it: save the file with LF or CRLF line ends",
+            "COMMENT 6 10 Line",
+            "COMMENT 11 20 Block",
+        ],
+    )
+    assert_eq(dump_tokens(source), expected)
+}
+
+@test
+fn a_lone_carriage_return_in_a_block_comment_is_an_error_by_itself() {
+    let expected = dump_lines(
+        [
+            "8 9 Ident \"a\" NL",
+            "9 9 Eof",
+            "ERR 3 4 a carriage return with no line feed after it: save the file with LF or CRLF line ends",
+            "COMMENT 0 7 Block",
+        ],
+    )
+    assert_eq(dump_tokens("/* \r */ a"), expected)
+}
+
+@test
+fn a_file_with_crlf_line_ends_has_no_lone_carriage_return() {
+    let source = "/// a\r\n// b\r\n/* c\r\n */ d\r\n"
+    let expected = dump_lines(
+        [
+            "0 6 DocComment \" a\"",
+            "23 24 Ident \"d\" NL",
+            "26 26 Eof NL",
+            "COMMENT 7 11 Line",
+            "COMMENT 13 22 Block",
+        ],
+    )
+    assert_eq(dump_tokens(source), expected)
+}
````

- [ ] **Step 2: Their reds.** Four calls:

  ```sh
  pick t8-red "58 8 0 2" --test lexer_tests --test fuzz
  pick t8-red-lib "0 1 0 22" --lib -- a_lone_carriage_return_is_shown_as_a_space
  pick t8-red-sh "7 2 0 1" --test selfhost -- the_fixed_cases the_corpus_dumps the_edge the_soup the_mutated the_mutations a_long_decimal the_selfhost_tests_pass
  ntests t8-red "137 7"
  ```

  Expected: each `ok`, and these names, the third call's with N's own seven
  beside them, as at Task 6:
  - eight of `lexer_tests`:
    `a_number_run_into_a_word_is_one_error_over_the_whole_run` (`0b12` is two
    numbers), `a_number_too_large_is_one_error_over_all_of_it` (its first
    digit is lost), `a_raw_strings_broken_start_says_what_is_missing` ("invalid
    numeric literal"), `a_unicode_escape_holds_hex_digits_alone` (a `+` in the
    braces is taken), `a_lone_carriage_return_is_an_error_once_a_file`,
    `a_carriage_return_in_a_strings_text_is_kept` and
    `a_lone_carriage_return_is_a_line_break`, a changed one (each: no error),
    and `comments_end_at_a_lone_carriage_return_as_at_a_line_break` (two
    comments read as one);
  - nova-diagnostics' `tests::a_lone_carriage_return_is_shown_as_a_space`
    (the carriage returns stand in the output);
  - `selfhost`: `the_soup_agrees_and_holds_every_lex_error` (the raw string's
    new message is in no soup) and `the_selfhost_tests_pass`;
  - N's own: `escapes_are_decoded_and_bad_ones_reported`,
    `raw_strings_and_their_two_errors`,
    `a_number_too_large_is_one_error_over_all_of_it`,
    `line_breaks_are_marked_through_comments`,
    `a_number_run_into_a_word_is_one_error_over_the_whole_run`,
    `a_lone_carriage_return_is_an_error_once_a_file` and
    `a_lone_carriage_return_in_a_block_comment_is_an_error_by_itself`.

  Green before the code: `numbers_that_are_right_stay_as_they_were` and N's
  `a_file_with_crlf_line_ends_has_no_lone_carriage_return`, which guard what
  stays right; the seven of `fuzz`, one of them over the new edges, which
  ask that nothing crashes; and the differential over the 13 new or changed
  cases, since both compilers took such text alike.
- [ ] **Step 3: The code.** `patch_block t8-code`, then `build t8`.
  Expected: the 25 files; `exit 0, 0 warnings`.

<!-- patch t8-code -->
````diff
diff --git a/crates/nova-diagnostics/src/render.rs b/crates/nova-diagnostics/src/render.rs
index 5095b7e9..eec54337 100644
--- a/crates/nova-diagnostics/src/render.rs
+++ b/crates/nova-diagnostics/src/render.rs
@@ -10,27 +10,50 @@ use codespan_reporting::{
     },
 };
 
-use crate::{Diagnostic, FileDb, Severity};
+use std::{
+    borrow::Cow,
+    collections::hash_map::{Entry, HashMap},
+};
 
-/// Render a slice of diagnostics to stderr.
-pub fn emit_all(db: &FileDb, diagnostics: &[Diagnostic]) {
-    let mut files: SimpleFiles<&str, &str> = SimpleFiles::new();
-    let mut id_map = std::collections::HashMap::new();
-
-    // Build codespan file db from our FileDb.
-    for (raw_id, diag) in diagnostics.iter().enumerate() {
-        let _ = raw_id;
-        for label in &diag.labels {
-            let fid = label.span.file;
-            if let std::collections::hash_map::Entry::Vacant(e) = id_map.entry(fid) {
-                if let (Some(name), Some(src)) = (db.get_name(fid), db.get_source(fid)) {
-                    let cs_id = files.add(name, src);
-                    e.insert(cs_id);
-                }
+use crate::{Diagnostic, FileDb, FileId, Severity};
+
+/// The files `diagnostics` have labels in, as codespan reads them, and each
+/// one's id there.
+fn shown_files<'a>(
+    db: &'a FileDb,
+    diagnostics: &[Diagnostic],
+) -> (SimpleFiles<&'a str, Cow<'a, str>>, HashMap<FileId, usize>) {
+    let mut files = SimpleFiles::new();
+    let mut id_map = HashMap::new();
+    for label in diagnostics.iter().flat_map(|d| &d.labels) {
+        let fid = label.span.file;
+        if let Entry::Vacant(e) = id_map.entry(fid) {
+            if let (Some(name), Some(src)) = (db.get_name(fid), db.get_source(fid)) {
+                e.insert(files.add(name, shown_source(src)));
             }
         }
     }
+    (files, id_map)
+}
+
+/// `source` with a space for each carriage return that no line feed
+/// follows, of the same length, so that no span moves: printed, it would
+/// send a terminal back over the line's start, and a caret under it would
+/// have no width (6.7c0, ADR 0073).
+fn shown_source(source: &str) -> Cow<'_, str> {
+    let lone = |at: usize| source.as_bytes().get(at + 1) != Some(&b'\n');
+    if !source.match_indices('\r').any(|(at, _)| lone(at)) {
+        return Cow::Borrowed(source);
+    }
+    let shown = source
+        .char_indices()
+        .map(|(at, c)| if c == '\r' && lone(at) { ' ' } else { c });
+    Cow::Owned(shown.collect())
+}
 
+/// Render a slice of diagnostics to stderr.
+pub fn emit_all(db: &FileDb, diagnostics: &[Diagnostic]) {
+    let (files, id_map) = shown_files(db, diagnostics);
     let writer = StandardStream::stderr(ColorChoice::Auto);
     let config = Config::default();
 
@@ -73,21 +96,7 @@ pub fn render_to_string(db: &FileDb, diagnostics: &[Diagnostic]) -> String {
     use codespan_reporting::term::termcolor::NoColor;
     use std::io::Write;
 
-    let mut files: SimpleFiles<&str, &str> = SimpleFiles::new();
-    let mut id_map = std::collections::HashMap::new();
-
-    for diag in diagnostics {
-        for label in &diag.labels {
-            let fid = label.span.file;
-            if let std::collections::hash_map::Entry::Vacant(e) = id_map.entry(fid) {
-                if let (Some(name), Some(src)) = (db.get_name(fid), db.get_source(fid)) {
-                    let cs_id = files.add(name, src);
-                    e.insert(cs_id);
-                }
-            }
-        }
-    }
-
+    let (files, id_map) = shown_files(db, diagnostics);
     let mut buf = Vec::new();
     let mut writer = NoColor::new(&mut buf);
     let config = Config::default();
diff --git a/crates/nova-lexer/src/error.rs b/crates/nova-lexer/src/error.rs
index ec293f15..b4eeab52 100644
--- a/crates/nova-lexer/src/error.rs
+++ b/crates/nova-lexer/src/error.rs
@@ -35,10 +35,33 @@ pub enum LexError {
     #[error("invalid unicode escape sequence")]
     InvalidUnicodeEscape(Span),
 
-    /// A literal the lexer could not read, and its span; raised today only for
-    /// an `r` and `#`s with no `"` after them, a raw string's broken start.
-    #[error("invalid numeric literal")]
-    InvalidNumberLiteral(Span),
+    /// An `r` and `#`s with no `"` after them, a raw string's broken start,
+    /// and their span.
+    #[error("expected `\"` after the `#`s of a raw string")]
+    InvalidRawString(Span),
+
+    /// A number with a letter, a digit that is not one of its digits or a `_`
+    /// straight after it, as in `0b12` and `5i64`: the text from the number's
+    /// start to the end of that run, and its span.
+    #[error("invalid number `{0}`: it has a character that is not one of its digits")]
+    InvalidNumberLiteral(String, Span),
+
+    /// An integer past `Int`'s range: its text and span.
+    #[error("the number `{0}` is too large for an `Int`")]
+    IntTooLarge(String, Span),
+
+    /// A number with a `.` or an exponent that is past `Float`'s range: its
+    /// text and span.
+    #[error("the number `{0}` is too large for a `Float`")]
+    FloatTooLarge(String, Span),
+
+    /// The first carriage return of the file, outside a string's and a
+    /// character's text, that no line feed follows, and its span. The file's
+    /// others are not said: one from an old editor has one a line.
+    #[error(
+        "a carriage return with no line feed after it: save the file with LF or CRLF line ends"
+    )]
+    LoneCarriageReturn(Span),
 
     /// A character at which no token could be read, and its span.
     #[error("unexpected character `{0}`")]
@@ -54,7 +77,11 @@ impl LexError {
             LexError::UnterminatedBlockComment(s) => *s,
             LexError::InvalidEscapeSequence(_, s) => *s,
             LexError::InvalidUnicodeEscape(s) => *s,
-            LexError::InvalidNumberLiteral(s) => *s,
+            LexError::InvalidRawString(s) => *s,
+            LexError::InvalidNumberLiteral(_, s) => *s,
+            LexError::IntTooLarge(_, s) => *s,
+            LexError::FloatTooLarge(_, s) => *s,
+            LexError::LoneCarriageReturn(s) => *s,
             LexError::UnexpectedCharacter(_, s) => *s,
         }
     }
diff --git a/crates/nova-lexer/src/lib.rs b/crates/nova-lexer/src/lib.rs
index 0c35e343..e8e7ff81 100644
--- a/crates/nova-lexer/src/lib.rs
+++ b/crates/nova-lexer/src/lib.rs
@@ -76,8 +76,8 @@ pub fn lex_with_comments(source: &str, file: FileId) -> (Tokens, Vec<Comment>, V
 pub struct Comment {
     /// Whether it is a line or a block comment.
     pub kind: CommentKind,
-    /// From `//` to the end of its line, without the line break or a `\r`
-    /// before it; or from `/*` through `*/`.
+    /// From `//` to the end of its line, without the line break, which is a
+    /// `\n`, a `\r\n` or a lone `\r`; or from `/*` through `*/`.
     pub span: Span,
 }
 
@@ -114,6 +114,12 @@ pub struct Lexer<'src> {
     in_string: bool,
     // Every comment skipped so far, in source order.
     comments: Vec<Comment>,
+    // Every error so far, in source order but for two: an unterminated
+    // hole, which `tokenize` gives at the end, and a lone `\r` inside an
+    // unterminated block comment, which comes before the comment's own.
+    errors: Vec<LexError>,
+    // Whether the file's one error for a lone `\r` has been given.
+    cr_told: bool,
 }
 
 impl<'src> Lexer<'src> {
@@ -126,6 +132,8 @@ impl<'src> Lexer<'src> {
             interp: Vec::new(),
             in_string: false,
             comments: Vec::new(),
+            errors: Vec::new(),
+            cr_told: false,
         }
     }
 
@@ -133,13 +141,12 @@ impl<'src> Lexer<'src> {
     /// every error met, none of which stops it.
     pub fn tokenize(&mut self) -> (Vec<Spanned<Token>>, Vec<LexError>) {
         let mut tokens = Vec::new();
-        let mut errors = Vec::new();
 
         while self.pos < self.source.len() {
             match self.next_token() {
                 Ok(Some(tok)) => tokens.push(tok),
                 Ok(None) => {}
-                Err(e) => errors.push(e),
+                Err(e) => self.errors.push(e),
             }
         }
 
@@ -148,9 +155,8 @@ impl<'src> Lexer<'src> {
         // parser guess at a stream that just stops mid-expression.
         if let Some(frame) = self.interp.last() {
             let end = (frame.open + 2).min(self.source.len());
-            errors.push(LexError::UnterminatedInterpolation(
-                self.span(frame.open, end),
-            ));
+            let span = self.span(frame.open, end);
+            self.errors.push(LexError::UnterminatedInterpolation(span));
         }
 
         let mut tokens = self.split_tuple_indexes(tokens);
@@ -159,7 +165,7 @@ impl<'src> Lexer<'src> {
             Span::point(self.source.len() as u32, self.file),
         ));
 
-        (tokens, errors)
+        (tokens, std::mem::take(&mut self.errors))
     }
 
     /// After a `.`, a float whose text is digits, `.`, digits becomes an
@@ -201,8 +207,19 @@ impl<'src> Lexer<'src> {
         Span::new(start as u32, end as u32, self.file)
     }
 
+    /// The `\r` at `at`, outside a string's text: an error, the file's first
+    /// alone, unless a `\n` follows it.
+    fn carriage_return(&mut self, at: usize) {
+        if !self.cr_told && self.source.as_bytes().get(at + 1) != Some(&b'\n') {
+            self.cr_told = true;
+            let span = self.span(at, at + 1);
+            self.errors.push(LexError::LoneCarriageReturn(span));
+        }
+    }
+
     /// Advance past whitespace, `//` line comments, and `/* */` block
-    /// comments, recording each comment. A `///` doc comment, exactly three
+    /// comments, recording each comment. A line comment ends at a `\r` as at a
+    /// `\n`, so that a lone one hides nothing. A `///` doc comment, exactly three
     /// slashes, is *not* trivia: it is left for the tokenizer to emit as a
     /// `DocComment`. Four or more slashes make a plain comment, as in Rust. A
     /// `/*` with no `*/` before the end of the file is an error (10-LEXER.md
@@ -212,7 +229,11 @@ impl<'src> Lexer<'src> {
         loop {
             while self.pos < b.len() {
                 match b[self.pos] {
-                    b' ' | b'\t' | b'\n' | b'\r' => self.pos += 1,
+                    b' ' | b'\t' | b'\n' => self.pos += 1,
+                    b'\r' => {
+                        self.carriage_return(self.pos);
+                        self.pos += 1;
+                    }
                     _ => break,
                 }
             }
@@ -222,17 +243,12 @@ impl<'src> Lexer<'src> {
                     break;
                 }
                 let start = self.pos;
-                while self.pos < b.len() && b[self.pos] != b'\n' {
-                    self.pos += 1;
-                }
-                let end = if self.pos > start && b[self.pos - 1] == b'\r' {
-                    self.pos - 1
-                } else {
-                    self.pos
-                };
+                let text = &b[start..];
+                let end = text.iter().position(|&c| c == b'\n' || c == b'\r');
+                self.pos += end.unwrap_or(text.len());
                 self.comments.push(Comment {
                     kind: CommentKind::Line,
-                    span: self.span(start, end),
+                    span: self.span(start, self.pos),
                 });
                 continue;
             }
@@ -240,6 +256,9 @@ impl<'src> Lexer<'src> {
                 let start = self.pos;
                 self.pos += 2;
                 while self.pos + 1 < b.len() && !(b[self.pos] == b'*' && b[self.pos + 1] == b'/') {
+                    if b[self.pos] == b'\r' {
+                        self.carriage_return(self.pos);
+                    }
                     self.pos += 1;
                 }
                 if self.pos + 1 >= b.len() {
@@ -387,7 +406,13 @@ impl<'src> Lexer<'src> {
                             if self.pos < src.len() {
                                 self.pos += 1;
                             } // skip `}`
-                            match u32::from_str_radix(hex, 16).ok().and_then(char::from_u32) {
+                              // `from_str_radix` alone takes a `+` before them.
+                            let code = if hex.bytes().all(|b| b.is_ascii_hexdigit()) {
+                                u32::from_str_radix(hex, 16).ok()
+                            } else {
+                                None
+                            };
+                            match code.and_then(char::from_u32) {
                                 Some(c) => buf.push(c),
                                 None => {
                                     return Err(LexError::InvalidUnicodeEscape(
@@ -441,7 +466,7 @@ impl<'src> Lexer<'src> {
         }
 
         if self.pos >= src.len() || src[self.pos] != b'"' {
-            return Err(LexError::InvalidNumberLiteral(self.span(start, self.pos)));
+            return Err(LexError::InvalidRawString(self.span(start, self.pos)));
         }
         self.pos += 1; // skip `"`
 
@@ -474,6 +499,31 @@ impl<'src> Lexer<'src> {
         )))
     }
 
+    /// A number, `tok`, was read from `start` to the cursor. A letter, a digit
+    /// or a `_` straight after it is part of no number: the error is over the
+    /// whole run, and so is the token, so the parser gives no second one. So
+    /// it is over a number past its type's range, which `too_large` says: of
+    /// the two errors, the first alone.
+    fn number(&mut self, tok: Token, start: usize, too_large: bool) -> Spanned<Token> {
+        let b = self.source.as_bytes();
+        let end = self.pos;
+        while self.pos < b.len() && (b[self.pos].is_ascii_alphanumeric() || b[self.pos] == b'_') {
+            self.pos += 1;
+        }
+        let span = self.span(start, self.pos);
+        if self.pos > end || too_large {
+            let text = self.source[start..self.pos].to_owned();
+            self.errors.push(if self.pos > end {
+                LexError::InvalidNumberLiteral(text, span)
+            } else if matches!(tok, Token::Float(_)) {
+                LexError::FloatTooLarge(text, span)
+            } else {
+                LexError::IntTooLarge(text, span)
+            });
+        }
+        Spanned::new(tok, span)
+    }
+
     /// Decide what a `}` means. It closes the innermost `${…}` hole only when
     /// that hole has no unmatched `{` of its own; otherwise it is the ordinary
     /// `RBrace` closing one of those (a record literal, a block, …).
@@ -514,9 +564,7 @@ impl<'src> Lexer<'src> {
                 // prefix, otherwise `pos` drifts into the comment text.
                 let tok_span = lex.span();
                 let tok_start = self.pos + tok_span.start;
-                let tok_end = self.pos + tok_span.end;
-                self.pos = tok_end;
-                let span = self.span(tok_start, tok_end);
+                self.pos += tok_span.end;
 
                 // Braces are the one pair that interacts with interpolation:
                 // a `{` opened inside a hole has to be matched before that
@@ -528,16 +576,34 @@ impl<'src> Lexer<'src> {
                         }
                     }
                     RawToken::RBrace => return Ok(Some(self.maybe_close_interp(tok_start))),
+                    RawToken::Int(n) => {
+                        return Ok(Some(self.number(Token::Int(n), tok_start, false)));
+                    }
+                    RawToken::Float(f) => {
+                        let tok = Token::Float(f);
+                        return Ok(Some(self.number(tok, tok_start, f.is_infinite())));
+                    }
+                    // `///[^\n\r]*`, and the `\r` of a `\r\n` after it.
+                    RawToken::DocComment if remaining[tok_span.end..].starts_with("\r\n") => {
+                        self.pos += 1;
+                    }
                     _ => {}
                 }
 
                 let tok = raw_to_token(raw, lex.slice());
-                Ok(Some(Spanned::new(tok, span)))
+                Ok(Some(Spanned::new(tok, self.span(tok_start, self.pos))))
             }
             Some(Err(())) => {
                 // Skip any trivia before the offending character so the
                 // error span points at the character itself.
                 let err_offset = lex.span().start;
+                if remaining.as_bytes()[err_offset].is_ascii_digit() {
+                    // An integer matched whole, and its callback refused it:
+                    // it is past `Int`'s range.
+                    let start = self.pos + err_offset;
+                    self.pos += lex.span().end;
+                    return Ok(Some(self.number(Token::Int(i64::MAX), start, true)));
+                }
                 let ch = remaining[err_offset..].chars().next().unwrap_or('?');
                 let err_start = self.pos + err_offset;
                 self.pos = err_start + ch.len_utf8();
@@ -659,7 +725,7 @@ fn raw_to_token(raw: RawToken, slice: &str) -> Token {
 
 #[derive(logos::Logos, Debug, Clone, PartialEq)]
 #[logos(skip r"[ \t\n\r]+")]
-#[logos(skip r"//[^\n]*")] // line comment
+#[logos(skip r"//[^\n\r]*")] // line comment
 #[logos(skip r"/\*([^*]|\*[^/])*\*/")] // block comment (non-recursive)
 enum RawToken {
     // Keywords (must come before Ident)
@@ -847,7 +913,7 @@ enum RawToken {
     Char(char),
 
     // Doc comments (/// ...)
-    #[regex(r"///[^\n]*")]
+    #[regex(r"///[^\n\r]*")]
     DocComment,
 
     // Identifiers (after keywords)
diff --git a/docs/errors/L0001.md b/docs/errors/L0001.md
index 3e658f58..bb611596 100644
--- a/docs/errors/L0001.md
+++ b/docs/errors/L0001.md
@@ -1,8 +1,8 @@
 # L0001: A lexical error
 
 **Error.** The source has text that cannot be read as Nova's tokens: a
-character Nova does not use, an unterminated literal or comment, or an
-invalid escape.
+character Nova does not use, an unterminated literal or comment, a
+number that is none, or an invalid escape.
 
 Before parsing, `nova` splits each file into tokens: names, keywords,
 numbers, strings, operators and punctuation. L0001 is every error of that
@@ -16,9 +16,18 @@ step, and the message says which:
 - an unterminated block comment, a `/*` with no `*/`;
 - an invalid escape sequence in a string, a backslash followed by a
   character that is not an escape;
-- an invalid Unicode escape, whose braces hold no valid character code;
-- an invalid numeric literal, given today only for a raw string's broken
-  start, an `r` and `#`s with no `"` after them.
+- an invalid Unicode escape, whose braces hold no valid character code:
+  they take hex digits alone;
+- an invalid number, one with a letter, a digit that is not one of its
+  digits or a `_` straight after it, such as `0b12`, `0XFF`, `5i64` or
+  `1.5e`: the error is over the whole run;
+- a number too large for an `Int`, past `9223372036854775807`, or for a
+  `Float`, such as `1e400`;
+- a carriage return with no line feed after it, outside a string's or a
+  character's text: save the file with LF or CRLF line ends. A `//` or
+  `///` comment ends at one; a `/* */` comment goes on to its `*/`. It is
+  given once a file, at the first;
+- a raw string's broken start, an `r` and `#`s with no `"` after them.
 
 The lexer goes on after each error, so a file can give several L0001s,
 and a string left open can also give the parser's [P0001](P0001.md)
diff --git a/selfhost/src/lexer.nova b/selfhost/src/lexer.nova
index 798a555d..a1ce6dd5 100644
--- a/selfhost/src/lexer.nova
+++ b/selfhost/src/lexer.nova
@@ -10,9 +10,9 @@
 // The Rust lexer hands most tokens to `logos` 0.14. Here `lex_logos` and
 // the functions after it are that recognizer written by hand, with logos's
 // rules: the longest match wins, a keyword beats an identifier of the same
-// text, and a match that no regex makes, or whose callback refuses it (an
-// integer that overflows), is `UnexpectedCharacter` of its first character,
-// after which lexing moves on one character.
+// text, and a match that no regex makes, or whose callback refuses it, is
+// `UnexpectedCharacter` of its first character, after which lexing moves on
+// one character.
 //
 // The source is read a byte at a time with `String.byte_at`, and every span
 // is a byte offset, as in Rust.
@@ -64,6 +64,9 @@ const LBRACE: Int = 123
 
 const RBRACE: Int = 125
 
+// The largest finite `Float`.
+const LARGEST_FLOAT: Float = 1.7976931348623157e308
+
 // ---------------------------------------------------------------------------
 // error.rs
 // ---------------------------------------------------------------------------
@@ -76,7 +79,11 @@ pub type LexError =
     | UnterminatedBlockComment(Span)
     | InvalidEscapeSequence(Char, Span)
     | InvalidUnicodeEscape(Span)
-    | InvalidNumberLiteral(Span)
+    | InvalidRawString(Span)
+    | InvalidNumberLiteral(String, Span)
+    | IntTooLarge(String, Span)
+    | FloatTooLarge(String, Span)
+    | LoneCarriageReturn(Span)
     | UnexpectedCharacter(Char, Span)
 
 impl LexError {
@@ -88,7 +95,11 @@ impl LexError {
             UnterminatedBlockComment(s) => s
             InvalidEscapeSequence(_, s) => s
             InvalidUnicodeEscape(s) => s
-            InvalidNumberLiteral(s) => s
+            InvalidRawString(s) => s
+            InvalidNumberLiteral(_, s) => s
+            IntTooLarge(_, s) => s
+            FloatTooLarge(_, s) => s
+            LoneCarriageReturn(s) => s
             UnexpectedCharacter(_, s) => s
         }
     }
@@ -105,7 +116,15 @@ impl Display for LexError {
             UnterminatedBlockComment(_) => "unterminated block comment"
             InvalidEscapeSequence(c, _) => "invalid escape sequence `\\${c}`"
             InvalidUnicodeEscape(_) => "invalid unicode escape sequence"
-            InvalidNumberLiteral(_) => "invalid numeric literal"
+            InvalidRawString(_) => "expected `\"` after the `#`s of a raw string"
+            InvalidNumberLiteral(text, _) => {
+                "invalid number `${text}`: it has a character that is not one of its digits"
+            }
+            IntTooLarge(text, _) => "the number `${text}` is too large for an `Int`"
+            FloatTooLarge(text, _) => "the number `${text}` is too large for a `Float`"
+            LoneCarriageReturn(_) => {
+                "a carriage return with no line feed after it: save the file with LF or CRLF line ends"
+            }
             UnexpectedCharacter(c, _) => "unexpected character `${c}`"
         }
     }
@@ -160,8 +179,8 @@ pub type CommentKind =
     | Block
 
 /// A comment the lexer skipped (lib.rs's `Comment`): from `//` to the end
-/// of its line, without the line break or a `\r` before it; or from `/*`
-/// through `*/`.
+/// of its line, without the line break, which is a `\n`, a `\r\n` or a lone
+/// `\r`; or from `/*` through `*/`.
 pub record Comment { pub kind: CommentKind, pub span: Span }
 
 /// The tokens of `source` and the errors found (lib.rs's `lex`).
@@ -280,6 +299,12 @@ pub record Lexer {
     in_string: Bool,
     // Every comment skipped so far, in source order.
     comments: Vec<Comment>,
+    // Every error so far, in source order but for two: an unterminated
+    // hole, which `tokenize` gives at the end, and a lone `\r` inside an
+    // unterminated block comment, which comes before the comment's own.
+    errors: Vec<LexError>,
+    // Whether the file's one error for a lone `\r` has been given.
+    cr_told: Bool,
 }
 
 /// A lexer at the start of `source` (lib.rs's `Lexer::new`).
@@ -291,6 +316,8 @@ pub fn new_lexer(source: String) -> Lexer {
         interp: Vec::new(),
         in_string: false,
         comments: Vec::new(),
+        errors: Vec::new(),
+        cr_told: false,
     }
 }
 
@@ -298,12 +325,11 @@ impl Lexer {
     /// Every token, `Eof` last, and every error (lib.rs's `tokenize`).
     pub fn tokenize(mut self) -> (Vec<Spanned<Token>>, Vec<LexError>) {
         let mut tokens: Vec<Spanned<Token>> = Vec::new()
-        let mut errors: Vec<LexError> = Vec::new()
         while self.pos < self.len {
             match self.next_token() {
                 Ok(Some(tok)) => tokens.push(tok)
                 Ok(None) => ()
-                Err(e) => errors.push(e)
+                Err(e) => self.errors.push(e)
             }
         }
         // A hole still open at the end never found its `}`: report the
@@ -311,11 +337,11 @@ impl Lexer {
         if !self.interp.is_empty() {
             let frame = self.interp.last()
             let end = min(frame.open + 2, self.len)
-            errors.push(UnterminatedInterpolation(Span { start: frame.open, end: end }))
+            self.errors.push(UnterminatedInterpolation(Span { start: frame.open, end: end }))
         }
         let mut out = self.split_tuple_indexes(tokens)
         out.push(spanned(Eof, self.len, self.len))
-        (out, errors)
+        (out, self.errors)
     }
 
     // After a `.`, a float whose text is digits, `.`, digits, both parts
@@ -375,8 +401,18 @@ impl Lexer {
         if i < self.len { self.source.byte_at(i) } else { 0 - 1 }
     }
 
+    // The `\r` at `at`, outside a string's text: an error, the file's first
+    // alone, unless a `\n` follows it (lib.rs's `carriage_return`).
+    fn carriage_return(mut self, at: Int) {
+        if !self.cr_told && self.byte_or_none(at + 1) != NEWLINE {
+            self.cr_told = true
+            self.errors.push(LoneCarriageReturn(Span { start: at, end: at + 1 }))
+        }
+    }
+
     // Advance past whitespace, `//` line comments and `/* */` block
-    // comments, recording each comment (lib.rs's `skip_trivia`). A `///` doc
+    // comments, recording each comment (lib.rs's `skip_trivia`). A line
+    // comment ends at a `\r` as at a `\n`. A `///` doc
     // comment, exactly three slashes, is left for the tokenizer; four or
     // more make a plain comment. A `/*` with no `*/` is an error.
     fn skip_trivia(mut self) -> Result<(), LexError> {
@@ -385,7 +421,10 @@ impl Lexer {
         while true {
             while self.pos < n {
                 let c = b.byte_at(self.pos)
-                if c == SPACE || c == TAB || c == NEWLINE || c == CR {
+                if c == SPACE || c == TAB || c == NEWLINE {
+                    self.pos += 1
+                } else if c == CR {
+                    self.carriage_return(self.pos)
                     self.pos += 1
                 } else {
                     break
@@ -398,13 +437,12 @@ impl Lexer {
                     && self.byte_or_none(self.pos + 3) != SLASH
                 if doc { break }
                 let start = self.pos
-                while self.pos < n && b.byte_at(self.pos) != NEWLINE { self.pos += 1 }
-                let end = if self.pos > start && b.byte_at(self.pos - 1) == CR {
-                    self.pos - 1
-                } else {
-                    self.pos
+                while self.pos < n && b.byte_at(self.pos) != NEWLINE && b.byte_at(self.pos) != CR {
+                    self.pos += 1
                 }
-                self.comments.push(Comment { kind: Line, span: Span { start: start, end: end } })
+                self.comments.push(
+                    Comment { kind: Line, span: Span { start: start, end: self.pos } },
+                )
                 continue
             }
             if self.pos + 1 < n && b.byte_at(self.pos) == SLASH && b.byte_at(self.pos + 1) == STAR {
@@ -412,6 +450,7 @@ impl Lexer {
                 self.pos += 2
                 while self.pos + 1 < n
                     && !(b.byte_at(self.pos) == STAR && b.byte_at(self.pos + 1) == SLASH) {
+                    if b.byte_at(self.pos) == CR { self.carriage_return(self.pos) }
                     self.pos += 1
                 }
                 if self.pos + 1 >= n {
@@ -553,13 +592,11 @@ impl Lexer {
         Ok(Some(spanned(StrPart(buf.to_string()), start, self.pos)))
     }
 
-    // `u32::from_str_radix(hex, 16)`: the value of the text `start..end`,
-    // an optional `+` then one or more hex digits; or -1 if it is anything
-    // else or past `u32::MAX`. `char_from_int` then refuses what
+    // The value of the text `start..end`, one or more hex digits; or -1 if
+    // it is anything else or past `u32::MAX`. `char_from_int` then refuses what
     // `char::from_u32` refuses.
     fn hex_u32(self, start: Int, end: Int) -> Int {
         let mut i = start
-        if i < end && self.source.byte_at(i) == PLUS { i += 1 }
         if i >= end { return 0 - 1 }
         let mut v = 0
         while i < end {
@@ -573,8 +610,7 @@ impl Lexer {
     }
 
     // `r"…"` and `r#"…"#`, with any number of `#`s (lib.rs's
-    // `lex_raw_string`). An `r#` with no `"` after its `#`s is the one
-    // source of `InvalidNumberLiteral`.
+    // `lex_raw_string`).
     fn lex_raw_string(mut self) -> Result<Option<Spanned<Token>>, LexError> {
         let src = self.source
         let n = self.len
@@ -586,7 +622,7 @@ impl Lexer {
             self.pos += 1
         }
         if self.pos >= n || src.byte_at(self.pos) != QUOTE {
-            return Err(InvalidNumberLiteral(Span { start: start, end: self.pos }))
+            return Err(InvalidRawString(Span { start: start, end: self.pos }))
         }
         self.pos += 1
         let content_start = self.pos
@@ -628,11 +664,39 @@ impl Lexer {
         spanned(InterpClose, start, self.pos)
     }
 
+    // A number, `tok`, ends at `end`. A letter, a digit or a `_` straight
+    // after it is part of no number: the error is over the whole run, and so
+    // is the token, so the parser gives no second one. So it is over a number
+    // past its type's range, which `too_large` says: of the two errors, the
+    // first alone (lib.rs's `number`).
+    fn number(mut self, tok: Token, start: Int, end: Int, too_large: Bool) -> Spanned<Token> {
+        let b = self.source
+        self.pos = end
+        while self.pos < self.len && is_ident_continue(b.byte_at(self.pos)) { self.pos += 1 }
+        if self.pos > end || too_large {
+            let text = b.byte_slice(start, self.pos)
+            let span = Span { start: start, end: self.pos }
+            let error = if self.pos > end {
+                InvalidNumberLiteral(text, span)
+            } else if is_float(tok) {
+                FloatTooLarge(text, span)
+            } else {
+                IntTooLarge(text, span)
+            }
+            self.errors.push(error)
+        }
+        spanned(tok, start, self.pos)
+    }
+
     // What logos recognizes, at `pos` (lib.rs's `lex_logos`). Braces are
     // the one pair that interacts with interpolation: a `{` opened inside a
     // hole must be matched before the hole's own `}`.
     fn lex_logos(mut self) -> Result<Option<Spanned<Token>>, LexError> {
         let start = self.pos
+        if is_digit(self.source.byte_at(start)) {
+            let (tok, end, too_large) = self.lex_number(start)
+            return Ok(Some(self.number(tok, start, end, too_large)))
+        }
         match self.raw_token(start) {
             Some((tok, end)) => {
                 self.pos = end
@@ -660,7 +724,7 @@ impl Lexer {
 
     // logos's longest match at `start`, after its callback: the token and
     // its end, or `None` where logos reports an error (lib.rs's `RawToken`,
-    // and `raw_to_token`).
+    // and `raw_to_token`). `lex_logos` reads a number itself.
     fn raw_token(self, start: Int) -> Option<(Token, Int)> {
         let b = self.source
         let c = b.byte_at(start)
@@ -670,17 +734,17 @@ impl Lexer {
             while i < self.len && is_ident_continue(b.byte_at(i)) { i += 1 }
             return Some((keyword_or_ident(b.byte_slice(start, i), c, i - start), i))
         }
-        if is_digit(c) { return self.lex_number(start) }
         if c == APOSTROPHE { return self.lex_char(start) }
         if c == SLASH
             && self.byte_or_none(start + 1) == SLASH
             && self.byte_or_none(start + 2) == SLASH {
-            // `///[^\n]*`. Leading whitespace kept, so indentation inside a
-            // doc's Markdown survives; trailing whitespace, `\r` included,
-            // dropped (`trim_end`).
+            // `///[^\n\r]*`, and the `\r` of a `\r\n` after it. Leading
+            // whitespace kept, so indentation inside a doc's Markdown
+            // survives; trailing whitespace dropped (`trim_end`).
             let mut i = start + 3
-            while i < self.len && b.byte_at(i) != NEWLINE { i += 1 }
+            while i < self.len && b.byte_at(i) != NEWLINE && b.byte_at(i) != CR { i += 1 }
             let text_end = self.trim_end(start + 3, i)
+            if self.byte_or_none(i) == CR && self.byte_or_none(i + 1) == NEWLINE { i += 1 }
             return Some((DocComment(b.byte_slice(start + 3, text_end)), i))
         }
         self.punct(start)
@@ -841,7 +905,9 @@ impl Lexer {
     //   `[0-9][0-9_]*[eE][+-]?[0-9]+`, floats;
     //   `[0-9][0-9_]*`, a decimal integer.
     // A prefixed integer, when its regex matches, is always the longest.
-    fn lex_number(self, start: Int) -> Option<(Token, Int)> {
+    // The token, its end, and whether it is past its type's range: an integer
+    // that is, is the largest, and a float infinite.
+    fn lex_number(self, start: Int) -> (Token, Int, Bool) {
         let b = self.source
         let n = self.len
         if b.byte_at(start) == ZERO && start + 2 < n {
@@ -855,8 +921,8 @@ impl Lexer {
                 }
                 // lex_hex_int, lex_bin_int, lex_oct_int
                 return match self.int_value(start + 2, i, radix) {
-                    Some(v) => Some((Int(v), i))
-                    None => None
+                    Some(v) => (Int(v), i, false)
+                    None => (Int(9223372036854775807), i, true)
                 }
             }
         }
@@ -871,8 +937,8 @@ impl Lexer {
         if e > i { return self.lex_float(start, e) }
         // lex_dec_int
         match self.int_value(start, i, 10) {
-            Some(v) => Some((Int(v), i))
-            None => None
+            Some(v) => (Int(v), i, false)
+            None => (Int(9223372036854775807), i, true)
         }
     }
 
@@ -895,7 +961,7 @@ impl Lexer {
 
     // lib.rs's `lex_float`: the text without its underscores, read as Rust
     // reads an `f64`.
-    fn lex_float(self, start: Int, end: Int) -> Option<(Token, Int)> {
+    fn lex_float(self, start: Int, end: Int) -> (Token, Int, Bool) {
         let mut text = StringBuilder::new()
         let mut run = start
         let mut i = start
@@ -907,10 +973,9 @@ impl Lexer {
             i += 1
         }
         text.push(self.source.byte_slice(run, end))
-        match text.to_string().parse_float() {
-            Some(f) => Some((Float(f), end))
-            None => None
-        }
+        // Digits, `.` and an exponent always read as one.
+        let f = text.to_string().parse_float().unwrap()
+        (Float(f), end, f > LARGEST_FLOAT)
     }
 
     // `'([^'\\]|\\.)'`, where `[^'\\]` is any character but those two, and
diff --git a/tests/runtime/json_traits.nova b/tests/runtime/json_traits.nova
index 2624af79..f992f1b1 100644
--- a/tests/runtime/json_traits.nova
+++ b/tests/runtime/json_traits.nova
@@ -110,10 +110,9 @@ fn main() {
     // reads the digits before the sign is applied, and
     // `9223372036854775808` alone overflows `i64::MAX` -- measured against
     // this compiler: `-9223372036854775808` as a literal is
-    // error[L0001]: unexpected character `9` -- the backticks are the
-    // lexer's own, its format string quoting the character that way rather
-    // than in single quotes. `int_min` below computes it instead, the
-    // ordinary way this limitation is worked around.
+    // error[L0001]: the number `9223372036854775808` is too large for an
+    // `Int`. `int_min` below computes it instead, the ordinary way this
+    // limitation is worked around.
     let int_min = -9223372036854775807 - 1
     report_int(int_min.to_json())
 
````

- [ ] **Step 4: Their greens.** Step 2's four calls, with the tags `t8-green`,
  `t8-green-lib`, `t8-green-sh` and `t8` and the figures `"66 0 0 2"`, `"1 0 0
  22"`, `"9 0 0 1"` and `"144 0"`. Expected: no name, each `ok`.
- [ ] **Step 5: The bootstrap** (decision 15): `boot t8`.
  Expected: seven `bootstrap:` lines, then `t8 boot: ok`. The first is
  `bootstrap: S1 == S2 == S3, 7666192 bytes each; N's .ll the same from S0, S1
  and S2, 13172762 bytes`; the second names clang 18.1.3; the third the
  runtime, `target/release/libnova_runtime.a` of this checkout; the rest are
  times, 32.18 s in all at the split, whose two other clang tests took 43 s
  more. In `$X/t8-boot.txt`, `s1 golden: 165 passed, 11 excluded`. S1, S2 and
  S3 that differ are a `FAILED` and a stop; the same three at another size go
  in the ledger.
- [ ] **Step 6: The close:** `checks t8`; `S3 t8 "3078 1 9 121"`; `SH3 t8`;
  then

  ```sh
  commit t8 "The lexer refuses a number run into a word, one too large, and a lone CR" && same e07cec34
  ```

  Expected: each `ok` (the 9 tests more than after Task 7 are this task's
  new ones); ` 25 files changed, 779 insertions(+), 150 deletions(-)`; nothing
  more. The lexer's benchmark is not run again: the user has accepted its
  figures (decision 6). The replay printed each line as here, `1c304db4`: the
  builds 32 s and 33 s, `checks` 29 s, `S3` 5m40, `SH3` 3m32, `boot` 1m24.

### Task 9: an operation or a call with an operand that never returns

**Files:** `t9-tests` (9 files, +372 -9):
- the golden programs `tests/runtime/operands_that_never_return.nova` with
  its `.stdout`, and two that must panic, `operand_that_panics.nova` and
  `argument_that_panics.nova`;
- `crates/nova-cli/tests/run_tests.rs`, where
  `an_argument_that_panics_is_the_programs_panic` has ten of its twelve
  forms (the other two are Task 10's: decision 12), and `wasm_tests.rs`;
- the new case `cases/mir/mir_operands_that_never_return.nova`,
  `crates/nova-mir/tests/lower_tests.rs`, and
  `crates/nova-driver/tests/index_complete.rs` (its two counts, now 211 and
  246).

`t9-code` (3 files, +62 -11): `crates/nova-mir/src/lower.rs`, and N's
`selfhost/src/lower.nova` and `lower_call.nova`. A binary operation with an
operand that never returns, and a call with such an argument, are left out of
the MIR: the operands are lowered in order all the same, the callee's
instance is still asked for, and what is left of the dead path has a temp of
the result's type.

- [ ] **Step 1: The tests.** `patch_block t9-tests`, then `build t9-red`.
  Expected: four ` M` and five `??`; `exit 0, 0 warnings`.

<!-- patch t9-tests -->
````diff
diff --git a/crates/nova-cli/tests/run_tests.rs b/crates/nova-cli/tests/run_tests.rs
index 8354c2e8..5a5a904a 100644
--- a/crates/nova-cli/tests/run_tests.rs
+++ b/crates/nova-cli/tests/run_tests.rs
@@ -14155,7 +14155,7 @@ fn int_arithmetic_edges_runs() {
     golden_three_ways("int_arithmetic_edges", true);
 }
 
-/// `tests/runtime/<name>.nova`, then `main`s that divide as `forms` say,
+/// `tests/runtime/<name>.nova`, then `main`s that hold each of `forms`,
 /// each printing `before` first, under `nova run`, `nova build` and, with
 /// `NOVA_REQUIRE_CLANG=1`, `nova build --release`: each keeps what it
 /// printed, writes `message` alone on standard error, and fails. How it
@@ -14254,6 +14254,59 @@ fn a_division_that_overflows_panics_with_its_message() {
     );
 }
 
+/// A binary operation on an operand that never returns (6.7c0), under
+/// `nova run`, `nova build` and GC stress: the operands run in order up to
+/// the one that leaves by `return`, `break` or `continue`, and a function
+/// that holds one builds where it is not reached too, which no native
+/// backend did; `release_golden_suite` builds it with `--release`.
+#[test]
+fn operands_that_never_return_runs() {
+    golden_three_ways("operands_that_never_return", true);
+}
+
+/// The same with an operand that panics: its message alone, never the
+/// division's, for each kind of operator and place.
+#[test]
+fn an_operand_that_panics_is_the_programs_panic() {
+    a_division_panics(
+        "operand_that_panics",
+        &[
+            "let a = 7\n    println(\"${a / panic(\"no\")}\")",
+            "let a = 7\n    println(\"${a % panic(\"no\")}\")",
+            "let a = 7\n    println(\"${a * panic(\"no\")}\")",
+            "let a = 7\n    println(\"${a == panic(\"no\")}\")",
+            "let a = 7.0\n    println(\"${a / panic(\"no\")}\")",
+            "let a = 7\n    let _x = panic(\"no\") / a",
+            "let mut a = 7\n    a /= panic(\"no\")\n    println(\"${a}\")",
+            "let mut xs = [6, 7]\n    xs[1] %= panic(\"no\")\n    println(\"${xs[1]}\")",
+        ],
+        "nova: panic: no",
+    );
+}
+
+/// An argument that panics, in each kind of call, and what panics where a
+/// variant, a tuple or an array takes a value: its message alone, and
+/// nothing of what takes it.
+#[test]
+fn an_argument_that_panics_is_the_programs_panic() {
+    a_division_panics(
+        "argument_that_panics",
+        &[
+            "println(panic(\"no\"))",
+            "let f = |x: Int, y: Int| x + y\n    println(\"${f(1, panic(\"no\"))}\")",
+            "let f = |x: Int| panic(\"no\")\n    let n: Int = f(1)\n    println(\"${n}\")",
+            "println(\"${\"abc\".slice(1, panic(\"no\"))}\")",
+            "println(\"${[1, 2].iter().map(|x| panic(\"no\")).fold(0, |a, b| a + b)}\")",
+            "let b: Option<Int> = Some(panic(\"no\"))\n    println(\"${b.unwrap()}\")",
+            "let t: (Int, String) = (1, panic(\"no\"))\n    println(t.1)",
+            "let f = |x: Int| -> Int { panic(\"no\") }\n    println(\"${f(1)}\")",
+            "let f = |x: Int| -> String { panic(\"no\") }\n    println(\"${f(1).len()}\")",
+            "for x in [panic(\"no\")] { match x { Some(w) => println(\"w\"), None => println(\"n\") } }",
+        ],
+        "nova: panic: no",
+    );
+}
+
 /// std's bodies see std's impls alone (6.3): a trait of the program's own
 /// on `Stdout` with a `flush`, as `Write`'s, which `ui::ssr`'s body calls
 /// on `stdout()`, no longer E0015 inside std, the program's `flush` its own,
diff --git a/crates/nova-cli/tests/selfhost/cases/mir/mir_operands_that_never_return.nova b/crates/nova-cli/tests/selfhost/cases/mir/mir_operands_that_never_return.nova
new file mode 100644
index 00000000..c9cd8d2e
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/mir/mir_operands_that_never_return.nova
@@ -0,0 +1,58 @@
+// Binary operations on an operand that never returns (6.7c0): the operands
+// are lowered in order, and neither the operation nor a division's checks,
+// for every kind of operator, on either side, compound, and in an `async
+// fn` across an `.await`.
+
+record R { v: Int }
+
+fn ints(a: Int, how: Int) -> Int {
+    if how == 0 { return a / panic("no") }
+    if how == 1 { return a % { return 1 } }
+    if how == 2 { return a * panic("no") }
+    if how == 3 { return a << { return 2 } };
+    { return 3 } / a
+}
+
+fn others(a: Float, s: String) -> Bool {
+    let _ = a / panic("no")
+    let _ = s + panic("no")
+    let _ = () == { return true }
+    s == panic("no") || a < { return false }
+}
+
+fn compound(a: Int) -> Int {
+    let mut n = a
+    n /= if a > 0 { panic("no") } else { return n }
+    let mut r = R { v: a }
+    r.v %= panic("no")
+    let mut xs = [a, a]
+    xs[0] /= { return r.v }
+    n + xs[0]
+}
+
+fn in_a_loop(a: Int) -> Int {
+    let mut n = a
+    while true {
+        let _ = n
+            / if n > 9 {
+                break
+            } else {
+                n += 1
+                continue
+            }
+    }
+    n
+}
+
+async fn give(n: Int) -> Int { n }
+
+async fn awaited(a: Int) -> Int {
+    let before = give(a).await
+    if a == 1 { return before / { return give(before).await } }
+    before / { return 20 } + give(a).await
+}
+
+async fn main() {
+    println("${ints(7, 1)} ${others(7.0, "a")} ${compound(0)} ${in_a_loop(7)}")
+    println("${awaited(7).await}")
+}
diff --git a/crates/nova-cli/tests/wasm_tests.rs b/crates/nova-cli/tests/wasm_tests.rs
index 0b5964cf..d29b479f 100644
--- a/crates/nova-cli/tests/wasm_tests.rs
+++ b/crates/nova-cli/tests/wasm_tests.rs
@@ -1122,6 +1122,38 @@ fn a_division_by_zero_exits_134_with_its_message() {
     assert_eq!(stderr(&a), "nova: panic: divide by zero\n");
 }
 
+/// An operand that never returns leaves a module the engine accepts, and
+/// the panic is the program's own (6.7c0): the division's checks once read
+/// a value nothing had made, also where the division was never reached.
+#[test]
+fn an_operand_that_panics_exits_134_with_its_message() {
+    let Some(mut node) = node() else { return };
+    let dir = fresh("operand-that-panics");
+    let forms = [
+        "println(\"${a / panic(\"no\")}\")",
+        "println(\"${a % panic(\"no\")}\")",
+        "println(\"${a * panic(\"no\")}\")",
+        "println(\"${a < panic(\"no\")}\")",
+        "println(\"${1.5 / panic(\"no\")}\")",
+        "let _x = panic(\"no\") / a",
+        "a /= panic(\"no\")",
+        "let mut xs = [a]\n    xs[0] %= panic(\"no\")",
+    ];
+    for form in forms {
+        let main = format!(
+            "fn reached(b: Int) -> Int {{\n    if b < 0 {{ return b / panic(\"negative\") }}\n    \
+             b + 1\n}}\n\nfn main() {{\n    let mut a = reached(6)\n    println(\"${{a}}\")\n    \
+             {form}\n    println(\"after ${{a}}\")\n}}\n"
+        );
+        write(&dir, &[("main.nova", main.as_str())]);
+        let dist = build_wasm(&dir, Path::new("main.nova"));
+        let a = run_wasm(node, &dist).code(134);
+        assert_eq!(stdout(&a), "7\n", "{form}");
+        assert_eq!(stderr(&a), "nova: panic: no\n", "{form}");
+        node = Command::new("node");
+    }
+}
+
 /// Recursion deeper than V8's stack ends as a native stack overflow does:
 /// the message, and an abort's status (spec §6, plan decision 17).
 #[test]
@@ -2215,6 +2247,7 @@ mod gate {
         // C's `fmod`.
         float_remainder,
         int_arithmetic_edges,
+        operands_that_never_return,
         // `std/regex` (6.4): Nova over existing MIR, so WASM needs nothing.
         regex_api,
         regex_errors,
@@ -2232,6 +2265,8 @@ mod gate {
         "divide_by_zero",
         "remainder_by_zero",
         "divide_overflow",
+        "operand_that_panics",
+        "argument_that_panics",
         "bytes_from_ints_too_high",
         "bytes_from_ints_too_low",
         "json_render_guard",
@@ -2490,6 +2525,20 @@ mod gate {
         });
     }
 
+    #[test]
+    fn operand_that_panics() {
+        super::gate_panics("operand_that_panics", "nova: panic: no\n", |out| {
+            out == "before\n"
+        });
+    }
+
+    #[test]
+    fn argument_that_panics() {
+        super::gate_panics("argument_that_panics", "nova: panic: no\n", |out| {
+            out == "before\n"
+        });
+    }
+
     #[test]
     fn bytes_from_ints_too_high() {
         super::gate_panics(
diff --git a/crates/nova-driver/tests/index_complete.rs b/crates/nova-driver/tests/index_complete.rs
index c5ecc70f..e607f558 100644
--- a/crates/nova-driver/tests/index_complete.rs
+++ b/crates/nova-driver/tests/index_complete.rs
@@ -261,10 +261,11 @@ fn every_name_in_the_corpora_is_indexed() {
     // `http_client_api`, `http_client_framing`, `http_client_timeouts` and
     // `http_client_large`, 201 after `http_client_redirects`, 202 after
     // `http_handler_awaits`; 204 after 6.5b added `http_client_https` and
-    // `http_client_https_failures`; 208 after 6.7c0 added
-    // `int_arithmetic_edges`, `divide_by_zero`, `remainder_by_zero` and
-    // `divide_overflow`.
-    assert_eq!(programs.len(), 208, "{programs:#?}");
+    // `http_client_https_failures`; 211 after 6.7c0 added
+    // `int_arithmetic_edges`, `divide_by_zero`, `remainder_by_zero`,
+    // `divide_overflow`, `operands_that_never_return`,
+    // `operand_that_panics` and `argument_that_panics`.
+    assert_eq!(programs.len(), 211, "{programs:#?}");
     let mut files = 0;
     let mut failures: Vec<String> = Vec::new();
     for (k, path) in programs.iter().enumerate() {
@@ -303,10 +304,11 @@ fn every_name_in_the_corpora_is_indexed() {
     // `http_client_api`, `http_client_framing`, `http_client_timeouts` and
     // `http_client_large`, 236 after `http_client_redirects`, 237 after
     // `http_handler_awaits`; 239 after 6.5b added `http_client_https` and
-    // `http_client_https_failures`; 243 after 6.7c0 added
-    // `int_arithmetic_edges`, `divide_by_zero`, `remainder_by_zero` and
-    // `divide_overflow`.
-    assert_eq!(files, 243);
+    // `http_client_https_failures`; 246 after 6.7c0 added
+    // `int_arithmetic_edges`, `divide_by_zero`, `remainder_by_zero`,
+    // `divide_overflow`, `operands_that_never_return`,
+    // `operand_that_panics` and `argument_that_panics`.
+    assert_eq!(files, 246);
     failures.sort();
     failures.dedup();
     assert!(
diff --git a/crates/nova-mir/tests/lower_tests.rs b/crates/nova-mir/tests/lower_tests.rs
index eee52037..0e168c13 100644
--- a/crates/nova-mir/tests/lower_tests.rs
+++ b/crates/nova-mir/tests/lower_tests.rs
@@ -2657,6 +2657,81 @@ fn a_float_division_is_not_checked() {
     );
 }
 
+/// A binary operation on an operand that never returns is not lowered: its
+/// place is a dead one, and the operand's temp holds nothing to compute on
+/// or to check (6.7c0).
+#[test]
+fn an_operand_that_never_returns_leaves_no_operation() {
+    for body in [
+        "a / panic(\"no\")",
+        "a % { return 1 }",
+        "a * panic(\"no\")",
+        "{ return 1 } / a",
+        "if a == panic(\"no\") { 1 } else { 2 }",
+        "let mut n = a\n n /= panic(\"no\")\n n",
+        "if \"s\" == panic(\"no\") { 1 } else { 2 }",
+    ] {
+        let mir = mir_for(&format!(
+            "fn f(a: Int) -> Int {{ {body} }}\nfn main() {{ println(\"${{f(7)}}\") }}"
+        ));
+        let stmts = stmts_of(&mir, "f");
+        let computes = stmts
+            .iter()
+            .any(|s| matches!(s, nova_mir::Stmt::Bin { .. }));
+        assert!(!computes, "{body}: {stmts:?}");
+        assert_eq!(count_rt(&stmts, nova_mir::RtFunc::StrEq), 0, "{body}");
+    }
+}
+
+/// Nor does a call with an argument that never returns: a function's, a
+/// builtin's, a closure's, an inherent or a trait method's. What stands
+/// before the argument is still called. MIR asks the same of a trait
+/// method's receiver, which no body here holds: no source is known to give
+/// it one that never returns.
+#[test]
+fn an_argument_that_never_returns_leaves_no_call() {
+    for body in [
+        "g(h(), panic(\"no\"))",
+        "g(h(), { return 1 })",
+        "{ let f = |x: Int, y: Int| x + y\n f(h(), panic(\"no\")) }",
+        "R { v: h() }.own(panic(\"no\"))",
+        "R { v: h() }.its(panic(\"no\"))",
+        "{ h()\n println(panic(\"no\"))\n 1 }",
+    ] {
+        let mir = mir_for(&format!(
+            "record R {{ v: Int }}\ntrait T {{ fn its(self, n: Int) -> Int }}\n\
+             impl R {{ fn own(self, n: Int) -> Int {{ self.v + n }} }}\n\
+             impl T for R {{ fn its(self, n: Int) -> Int {{ self.v - n }} }}\n\
+             fn g(a: Int, b: Int) -> Int {{ a + b }}\nfn h() -> Int {{ 3 }}\n\
+             fn f(a: Int) -> Int {{ {body} }}\nfn main() {{ println(\"${{f(7)}}\") }}"
+        ));
+        let stmts = stmts_of(&mir, "f");
+        let called: Vec<&str> = stmts
+            .iter()
+            .filter_map(|s| match s {
+                nova_mir::Stmt::Call { callee, .. } => Some(callee.as_str()),
+                nova_mir::Stmt::CallIndirect { .. } => Some("indirect"),
+                _ => None,
+            })
+            .collect();
+        assert_eq!(called.len(), 1, "{body}: {called:?}");
+        assert!(called[0].starts_with("h."), "{body}: {called:?}");
+        assert_eq!(count_rt(&stmts, nova_mir::RtFunc::Println), 0, "{body}");
+        // The function that is not called is lowered all the same.
+        let named = if body.starts_with("g(") {
+            Some("g.")
+        } else if body.contains(".own(") {
+            Some("own.")
+        } else {
+            None
+        };
+        if let Some(named) = named {
+            let names: Vec<&str> = mir.functions.iter().map(|f| f.name.as_str()).collect();
+            assert!(names.iter().any(|n| n.contains(named)), "{body}: {names:?}");
+        }
+    }
+}
+
 /// `src`'s first MIR diagnostic, as `code: message | label | notes`; empty
 /// when it lowers.
 fn first_diagnostic(src: &str) -> String {
diff --git a/tests/runtime/argument_that_panics.nova b/tests/runtime/argument_that_panics.nova
new file mode 100644
index 00000000..3cfd4a7b
--- /dev/null
+++ b/tests/runtime/argument_that_panics.nova
@@ -0,0 +1,18 @@
+// An argument that panics is the program's own panic on every backend, and
+// the call around it never happens (6.7c0). The type of `xs`'s elements is
+// known only after the call.
+
+fn add(a: Int, b: Int) -> Int { a + b }
+
+fn unless_negative(a: Int) -> Int {
+    if a < 0 { return add(a, panic("negative")) }
+    a + 1
+}
+
+fn main() {
+    println("before")
+    let mut xs = Vec::new()
+    if unless_negative(1) == 2 { xs.push(panic("no")) }
+    let n: Int = xs.pop().unwrap()
+    println("after ${n}")
+}
diff --git a/tests/runtime/operand_that_panics.nova b/tests/runtime/operand_that_panics.nova
new file mode 100644
index 00000000..339aa74d
--- /dev/null
+++ b/tests/runtime/operand_that_panics.nova
@@ -0,0 +1,12 @@
+// An operand that panics is the program's own panic on every backend, and
+// the division around it never happens, nor its checks (6.7c0).
+
+fn unless_negative(a: Int) -> Int {
+    if a < 0 { return a / panic("negative") }
+    a + 1
+}
+
+fn main() {
+    println("before")
+    println("after ${unless_negative(1) / panic("no")}")
+}
diff --git a/tests/runtime/operands_that_never_return.nova b/tests/runtime/operands_that_never_return.nova
new file mode 100644
index 00000000..608f5835
--- /dev/null
+++ b/tests/runtime/operands_that_never_return.nova
@@ -0,0 +1,87 @@
+// A binary operation on an operand that never returns never happens: the
+// operands run in order up to the one that leaves, on every backend, and
+// the function around it builds, whether or not it is reached (6.7c0).
+
+record R { v: Int }
+
+fn seen(n: Int) -> Int {
+    println("seen ${n}")
+    n
+}
+
+fn not_reached(a: Int) -> Int {
+    if a < 0 { return a / panic("negative") }
+    a + 1
+}
+
+fn divides(a: Int) -> Int { seen(a) / { return 1 } }
+
+fn remainder(a: Int) -> Int { a % { return 2 } }
+
+fn multiplies(a: Int) -> Int { a * { return 3 } }
+
+fn on_the_left(a: Int) -> Int { { return 4 } / seen(a) }
+
+fn on_both_sides() -> Int { { return 5 } + { return 6 } }
+
+fn shifts(a: Int) -> Int { a << { return 7 } }
+
+fn floats(a: Float) -> Float { a / { return 8.5 } }
+
+fn compares(a: Int) -> Bool { a < { return true } }
+
+fn equals(a: Int) -> Bool { a == { return true } }
+
+fn units() -> Bool { () == { return true } }
+
+fn joins(a: String) -> String { a + { return "joined" } }
+
+fn equal_strings(a: String) -> Bool { a != { return true } }
+
+fn a_name(a: Int) -> Int {
+    let mut n = a
+    n /= { return n + 1 }
+    n
+}
+
+fn a_field(r: R) -> Int {
+    let mut s = r
+    s.v %= { return s.v + 2 }
+    s.v
+}
+
+fn an_element(a: Int) -> Int {
+    let mut xs = [a, a]
+    xs[1] /= { return xs[1] + 3 }
+    xs[1]
+}
+
+fn in_a_loop(a: Int) -> Int {
+    let mut n = a
+    while true {
+        n += 1
+        let _ = n * if n > 9 { break } else { continue }
+    }
+    n
+}
+
+fn on_one_path(a: Int) -> Int { 60 / if a == 0 { return -1 } else { a } }
+
+async fn give(n: Int) -> Int { n }
+
+async fn awaited(a: Int) -> Int {
+    let before = give(a).await
+    if a == 1 { return before / { return give(before + 10).await } }
+    before / { return 20 } + give(a).await
+}
+
+async fn main() {
+    println("${not_reached(1)}")
+    println("${divides(7)} ${remainder(7)} ${multiplies(7)}")
+    println("${on_the_left(7)} ${on_both_sides()} ${shifts(7)} ${floats(7.0)}")
+    println("${compares(7)} ${equals(7)} ${units()}")
+    println("${joins("a")} ${equal_strings("a")}")
+    println("${a_name(7)} ${a_field(R { v: 7 })} ${an_element(7)}")
+    println("${in_a_loop(7)} ${on_one_path(0)} ${on_one_path(6)}")
+    println("${awaited(1).await} ${awaited(2).await}")
+}
diff --git a/tests/runtime/operands_that_never_return.stdout b/tests/runtime/operands_that_never_return.stdout
new file mode 100644
index 00000000..73f78093
--- /dev/null
+++ b/tests/runtime/operands_that_never_return.stdout
@@ -0,0 +1,9 @@
+2
+seen 7
+1 2 3
+4 5 7 8.5
+true true true
+joined true
+8 9 10
+10 -1 10
+11 20
````

- [ ] **Step 2: Their reds.** Two calls:

  ```sh
  pick t9-red "2 9 0 4" --test run_tests --test wasm_tests --test lower_tests --test index_complete -- never_return that_panics release_golden_suite every_name_in
  ntests t9-red "144 0"
  ```

  Expected: each `ok`, and these nine names from the first, none from the
  second:
  - `lower_tests`: `an_operand_that_never_returns_leaves_no_operation` and
    `an_argument_that_never_returns_leaves_no_call` (the operation and the
    call are still in the MIR);
  - `wasm_tests`: `an_operand_that_panics_exits_134_with_its_message`,
    `gate::operand_that_panics` and `gate::operands_that_never_return` (Node
    refuses the module: "not enough arguments on the stack for i64.xor");
  - `run_tests`: `operands_that_never_return_runs` and
    `an_operand_that_panics_is_the_programs_panic` ("attempted to read a unit
    temp"), `an_argument_that_panics_is_the_programs_panic` ("Verifier
    errors"), each an "internal codegen error" under `nova run`; and
    `release_golden_suite`: "1 of 166 release golden programs failed:
    operands_that_never_return", clang refusing a `void` in the `.ll`.

  Green before the code:
  - `gate::argument_that_panics`. The WASM backend writes `unreachable` right
    after a panic, so the engine takes what follows in that block for dead,
    and a call short of an argument is valid there. A division's checks open
    new blocks, which is why `gate::operand_that_panics` is red;
  - `every_name_in_the_corpora_is_indexed`, whose counts move with the three
    programs, which check cleanly already;
  - the MIR differential over the new case, since both compilers lowered it
    alike, which `SH3` runs; and N's own tests, to which this task adds none.
    So `selfhost.rs` has no red here.
- [ ] **Step 3: The code.** `patch_block t9-code`, then `build t9`.
  Expected: the 12 files; `exit 0, 0 warnings`.

<!-- patch t9-code -->
````diff
diff --git a/crates/nova-mir/src/lower.rs b/crates/nova-mir/src/lower.rs
index 917bc3f9..8d522fb4 100644
--- a/crates/nova-mir/src/lower.rs
+++ b/crates/nova-mir/src/lower.rs
@@ -461,7 +461,7 @@ impl<'a> Lowerer<'a> {
                 receiver.as_deref(),
                 args,
             ),
-            K::Binary { op, lhs, rhs } => self.lower_binary(*op, lhs, rhs),
+            K::Binary { op, lhs, rhs } => self.lower_binary(e, *op, lhs, rhs),
             K::LogicalAnd { lhs, rhs } => self.lower_logical(lhs, rhs, true),
             K::LogicalOr { lhs, rhs } => self.lower_logical(lhs, rhs, false),
             K::Unary { op, expr } => {
@@ -681,6 +681,16 @@ impl<'a> Lowerer<'a> {
             MirTy::Unit => None,
             other => Some(self.new_temp(other)),
         };
+        // With an argument that never returns the call never happens, and
+        // that argument's temp holds nothing a parameter could take, as with
+        // an operand in `lower_binary`. The callee is asked for all the
+        // same, so that what is wrong with that instance is still reported.
+        if args.iter().any(diverges) {
+            if let hir::Callee::Def(def) = func {
+                self.callee_name(*def, type_args);
+            }
+            return dst.unwrap_or_else(|| self.unit_temp());
+        }
         match func {
             hir::Callee::Def(def) => {
                 let callee = self.callee_name(*def, type_args);
@@ -989,17 +999,32 @@ impl<'a> Lowerer<'a> {
         // expects.
         type_args.extend(method_type_args.iter().cloned());
         let callee = self.callee_name(target, &type_args);
-        self.push(Stmt::Call {
-            dst,
-            callee,
-            args: arg_temps,
-        });
+        // Not called with an argument that never returns (`lower_call`).
+        if !receiver.into_iter().chain(args).any(diverges) {
+            self.push(Stmt::Call {
+                dst,
+                callee,
+                args: arg_temps,
+            });
+        }
         dst.unwrap_or_else(|| self.unit_temp())
     }
 
-    fn lower_binary(&mut self, op: hir::BinOp, lhs: &hir::Expr, rhs: &hir::Expr) -> Temp {
+    fn lower_binary(
+        &mut self,
+        e: &hir::Expr,
+        op: hir::BinOp,
+        lhs: &hir::Expr,
+        rhs: &hir::Expr,
+    ) -> Temp {
         let l = self.lower_expr(lhs);
         let r = self.lower_expr(rhs);
+        // The operation never happens. The operand's temp is a unit one or
+        // holds nothing, which no backend may compute on or check, so what
+        // is left of this dead path has a temp of the result's type.
+        if diverges(lhs) || diverges(rhs) {
+            return self.new_temp(mir_ty(&e.ty));
+        }
 
         // String equality is a runtime call, not a machine instruction.
         //
diff --git a/selfhost/src/lower.nova b/selfhost/src/lower.nova
index b8358c4e..517d5dc9 100644
--- a/selfhost/src/lower.nova
+++ b/selfhost/src/lower.nova
@@ -336,7 +336,7 @@ impl Lowerer {
                 receiver,
                 args,
             ) => self.lower_trait_call(e, trait_id, method, self_ty, type_args, receiver, args)
-            EkBinary(op, lhs, rhs) => self.lower_binary(op, lhs, rhs)
+            EkBinary(op, lhs, rhs) => self.lower_binary(e, op, lhs, rhs)
             EkLogicalAnd(lhs, rhs) => self.lower_logical(lhs, rhs, true)
             EkLogicalOr(lhs, rhs) => self.lower_logical(lhs, rhs, false)
             EkUnary(op, inner) => {
diff --git a/selfhost/src/lower_call.nova b/selfhost/src/lower_call.nova
index 4de203d3..3433be4e 100644
--- a/selfhost/src/lower_call.nova
+++ b/selfhost/src/lower_call.nova
@@ -191,6 +191,17 @@ impl Lowerer {
         for i in 0..args.len() { arg_temps.push(self.lower_expr(args.at(i))) }
         let ret_class = mir_ty(e.ty)
         let dst = if ret_class == MIR_UNIT { -1 } else { self.new_temp(ret_class) }
+        // With an argument that never returns the call never happens, and
+        // that argument's temp holds nothing a parameter could take, as with
+        // an operand in `lower_binary`. The callee is asked for all the same,
+        // so that what is wrong with that instance is still reported.
+        if any_diverges(args) {
+            match func {
+                CalleeDef(def) => { let _ = self.callee_name(def, type_args) }
+                _ => ()
+            }
+            return if dst < 0 { self.unit_temp() } else { dst }
+        }
         match func {
             CalleeDef(def) => {
                 let callee = self.callee_name(def, type_args)
@@ -290,15 +301,24 @@ impl Lowerer {
         let mut all = type_args
         for t in method_type_args.iter() { all.push(t) }
         let callee = self.callee_name(target, all)
-        self.push(SCall(dst, callee, arg_temps))
+        // Not called with an argument that never returns (`lower_call`).
+        let mut dead = any_diverges(args)
+        match receiver {
+            Some(r) => if diverges(r) { dead = true }
+            None => ()
+        }
+        if !dead { self.push(SCall(dst, callee, arg_temps)) }
         if dst >= 0 { dst } else { self.unit_temp() }
     }
 
     /// A binary operation (`lower_binary`): string equality and `+` are
-    /// runtime calls, a unit comparison a constant, every other one `Bin`.
-    pub fn lower_binary(mut self, op: HirBinOp, lhs: HirExpr, rhs: HirExpr) -> Int {
+    /// runtime calls, a unit comparison a constant, every other one `Bin`;
+    /// with an operand that never returns there is no operation, only a temp
+    /// of the result's type for what is left of the dead path.
+    pub fn lower_binary(mut self, e: HirExpr, op: HirBinOp, lhs: HirExpr, rhs: HirExpr) -> Int {
         let l = self.lower_expr(lhs)
         let r = self.lower_expr(rhs)
+        if diverges(lhs) || diverges(rhs) { return self.new_temp(mir_ty(e.ty)) }
         let is_string = match lhs.ty {
             TyString => true
             _ => false
@@ -494,6 +514,12 @@ impl Lowerer {
     }
 }
 
+// Whether one of `args` never returns.
+fn any_diverges(args: Vec<HirExpr>) -> Bool {
+    for a in args.iter() { if diverges(a) { return true } }
+    false
+}
+
 /// Whether `op` compares, giving a `Bool`.
 pub fn is_comparison(op: HirBinOp) -> Bool {
     match op {
````

- [ ] **Step 4: Their greens.** Step 2's two calls, with the tags `t9-green`
  and `t9` and the figures `"11 0 0 4"` and `"144 0"`. Expected: no name,
  each `ok`.
- [ ] **Step 5: The close:** `checks t9`; `S3 t9 "3087 1 9 121"`; `SH3 t9`;
  then

  ```sh
  commit t9 "fix: an operation or a call with an operand that never returns" && same ca5e4ae7
  ```

  Expected: each `ok`; ` 12 files changed, 434 insertions(+), 20
  deletions(-)`; nothing more. The replay printed each line as here,
  `d45934ab`: the builds 3 s and 20 s, `checks` 16 s, `S3` 5m23, `SH3` 3m47.

### Task 10: a value whose type is not yet known is a value

**Files:** `t10-tests` (13 files, +1365 -8):
- the golden programs `tests/runtime/match_before_its_type_is_known.nova` and
  `never_before_a_value.nova`, each with its `.stdout`;
- `crates/nova-typeck/src/check/never_tests.rs`, 14 units, which `check.rs`
  names;
- three new cases under `cases/check/`:
  `diverging_arm_gives_no_part_a_type.nova`,
  `what_never_returns_and_the_type_that_comes_later.nova` and
  `what_never_returns_leaves_types_to_be_known.nova`;
- `crates/nova-cli/tests/run_tests.rs` (the other two forms of
  `an_argument_that_panics_is_the_programs_panic`, an annotated `let` whose
  block panics and a `match` on such a value) and `wasm_tests.rs`,
  `crates/nova-driver/tests/index_complete.rs` (213 and 248), and N's
  `typeck_pattern_tests.nova`, with seven tests.

`t10-code` (9 files, +478 -81), alike in S0 and N:
- `crates/nova-typeck/src/infer.rs` and `selfhost/src/infer.nova`: `!` binds
  no variable but marks it; `part`, for a type that goes into a larger one;
  and `settle_never`, at the function's end;
- `crates/nova-typeck/src/check.rs`, and N's `typeck_pattern.nova` (a
  `match` is `!` only when every arm diverges, and its patterns see a marked
  variable), `typeck_body.nova` (the `let`, the closure that never returns,
  `finalize_body`), `typeck_call.nova`, `typeck_expr.nova` (a tuple, an
  array) and `typeck_method.nova` (a record's field);
- four units of `part` and `settle_never` in each compiler, S0's in
  `infer.rs` and N's in `selfhost/src/typeck_body_tests.nova`. They are here
  and not in `t10-tests` because these functions do not exist before the code:
  they would keep every other test of `nova-typeck`, and of N, from building.

What is refused now is what the user was asked about (decisions 5 and 6),
and what follows from the rule: the amendment's "What never returns".

- [ ] **Step 1: The tests.** `patch_block t10-tests`, then `build t10-red`.
  Expected: five ` M` and eight `??`; `exit 0, 0 warnings`.

<!-- patch t10-tests -->
````diff
diff --git a/crates/nova-cli/tests/run_tests.rs b/crates/nova-cli/tests/run_tests.rs
index 5a5a904a..6099f6bf 100644
--- a/crates/nova-cli/tests/run_tests.rs
+++ b/crates/nova-cli/tests/run_tests.rs
@@ -14284,9 +14284,26 @@ fn an_operand_that_panics_is_the_programs_panic() {
     );
 }
 
+/// A `match` whose value has no type yet where the `match` ends (6.7c0,
+/// ADR 0073), under `nova run`, `nova build` and GC stress: `check` called it
+/// one that never returns, so its value was left out, silently, or the
+/// program trapped; `release_golden_suite` builds it with `--release`.
+#[test]
+fn match_before_its_type_is_known_runs() {
+    golden_three_ways("match_before_its_type_is_known", true);
+}
+
+/// The same where a `panic(..)` or a `return` gave a variable, or a part of
+/// a tuple, an array or a function's type, the type of what never returns,
+/// and a value came after it.
+#[test]
+fn never_before_a_value_runs() {
+    golden_three_ways("never_before_a_value", true);
+}
+
 /// An argument that panics, in each kind of call, and what panics where a
-/// variant, a tuple or an array takes a value: its message alone, and
-/// nothing of what takes it.
+/// variant, a tuple, an annotated local or a `match` takes a value: its
+/// message alone, and nothing of what takes it.
 #[test]
 fn an_argument_that_panics_is_the_programs_panic() {
     a_division_panics(
@@ -14298,9 +14315,11 @@ fn an_argument_that_panics_is_the_programs_panic() {
             "println(\"${\"abc\".slice(1, panic(\"no\"))}\")",
             "println(\"${[1, 2].iter().map(|x| panic(\"no\")).fold(0, |a, b| a + b)}\")",
             "let b: Option<Int> = Some(panic(\"no\"))\n    println(\"${b.unwrap()}\")",
+            "let n: Int = { let _s = \"a\".trim(); panic(\"no\") }\n    println(\"${n}\")",
             "let t: (Int, String) = (1, panic(\"no\"))\n    println(t.1)",
             "let f = |x: Int| -> Int { panic(\"no\") }\n    println(\"${f(1)}\")",
             "let f = |x: Int| -> String { panic(\"no\") }\n    println(\"${f(1).len()}\")",
+            "match Some(1).map(|x| panic(\"no\")) { Some(Ok(v)) => (), Some(Err(e)) => (), None => () }",
             "for x in [panic(\"no\")] { match x { Some(w) => println(\"w\"), None => println(\"n\") } }",
         ],
         "nova: panic: no",
diff --git a/crates/nova-cli/tests/selfhost/cases/check/diverging_arm_gives_no_part_a_type.nova b/crates/nova-cli/tests/selfhost/cases/check/diverging_arm_gives_no_part_a_type.nova
new file mode 100644
index 00000000..a5c4676a
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/check/diverging_arm_gives_no_part_a_type.nova
@@ -0,0 +1,30 @@
+// An arm that never returns says nothing of what the other arms leave to be
+// known, whichever comes first (6.7c0, ADR 0073): each such result is E0011
+// where it is made, in a function that is called and in one that is not.
+
+fn called(o: Option<Int>) -> Int {
+    let seen = match o { None => { return 0 }, Some(_) => Map::new() }
+    let gone = match o { Some(_) => Map::new(), None => { return 0 } }
+    seen.len() + gone.len()
+}
+
+fn first(n: Int) {
+    let a = match n { 0 => { return }, _ => None }
+    let b = match n { 0 => { return }, _ => Vec::new() }
+    let c = match n { 0 => panic("c"), _ => |k| n }
+    let d = match n { 0 => panic("d"), 1 => { return }, _ => (n, []) }
+}
+
+fn last(n: Int) {
+    let a = match n { 1 => None, _ => { return } }
+    let b = match n { 1 => Vec::new(), _ => { return } }
+    let c = match n { 1 => |k| n, _ => panic("c") }
+    let d = match n { 1 => (n, []), 0 => { return }, _ => panic("d") }
+}
+
+fn between(n: Int) {
+    let a = match n { 0 => { return }, 1 => None, _ => { return } }
+    for i in 0..n { let b = match i { 1 => { continue }, 2 => { break }, _ => Err(i) } }
+}
+
+fn main() { println("${called(Some(1))}") }
diff --git a/crates/nova-cli/tests/selfhost/cases/check/what_never_returns_and_the_type_that_comes_later.nova b/crates/nova-cli/tests/selfhost/cases/check/what_never_returns_and_the_type_that_comes_later.nova
new file mode 100644
index 00000000..bbe46f8e
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/check/what_never_returns_and_the_type_that_comes_later.nova
@@ -0,0 +1,127 @@
+// What `!` leaves to a value's type (6.7c0, ADR 0073), clean, so MIR's
+// dump holds it too: a `match` whose value has no type where it ends, a
+// variable, a tuple's or an array's part and a function's parameter that
+// met `!`, a closure that never returns, one that says what it would, a
+// field and an annotated local that hold nothing, calls with an argument
+// that never returns, a trait's method's too, what no value ever gives a
+// type, or the return type alone, and what a pattern binds in one.
+
+record Box<T> { v: T }
+
+fn no() -> Bool { false }
+
+fn later() -> Int {
+    let mut o = None
+    if no() { o = Some(panic("x")) }
+    let n = match o { Some(v) => v, None => return 1 }
+    o = Some(2)
+    n
+}
+
+fn parts() {
+    let mut a = None
+    if no() { a = Some((panic("x"), [panic("x"); 2], { return })) }
+    a = Some((1, ["s"], 'c'))
+    let mut b = None
+    if no() { b = Some([panic("x"), 1.5]) }
+    let f = |g, h| { if no() { g({ return }, h) } else { g(6, "k") } }
+    f(|n, s| (), "j")
+    let _only = Some((panic("x"), None, 1)).map(|t| match t { (_, Some(y), _) => y, (a, _, _) => a })
+}
+
+fn closures(c: Bool) -> String {
+    let id = |v| match v { w => w }
+    let back = |o| { return o }
+    let n: Int = id(5) + back(6)
+    let die = |m| panic(m)
+    let a: Int = if c { die("a") } else { n }
+    let b = if c { die("b") } else { "${a}" }
+    if c { die("c") }
+    let mut may = |m| panic(m)
+    may = |m| println(m)
+    let early = |k: Int| { if k > 0 { return "e" }; panic("x") }
+    let both = |k: Int| { if k > 0 { return panic("f") }; panic("g") }
+    if c { both(1) }
+    let _f: Int = if c { both(1) } else { 1 }
+    let nested = |k: Int| { let inner = |j: Int| { return j }; panic("${inner(k)}") }
+    if c { nested(1) }
+    b + early(1)
+}
+
+fn todo(c: Bool) -> Int {
+    let int = |x: Int| -> Int { panic("todo") }
+    let text = |x: Int| -> String { panic("todo") }
+    let s = if c { "${int(1)}" } else { "${text(1).len()}" }
+    let mut x = int(3)
+    x = 5
+    match int(x) { 1 => (), _ => () }
+    return -int(s.len())
+}
+
+fn load<T>(f: fn() -> T) -> T { f() }
+
+fn no_value_ever(c: Bool) -> Int {
+    let mut o = None
+    if c { o = Some(panic("x")) }
+    let n = match o { Some(p) => match p { Some(w) => 1, None => 2 }, None => 3 }
+    let m = match load(|| panic("x")) { Ok((a, _)) => 1, Err(e) => 2 }
+    let mut xs = Vec::new()
+    if c { xs.push(panic("x")) }
+    match xs.pop() { Some(Some(w)) => (), _ => () }
+    let mut h = None
+    if c { h = Some(panic("x")) }
+    h = Some(|k, l| 1)
+    let mut last = None
+    for i in 0..3 { last = Some(match last { Some(v) => v, None => break }) }
+    let none = None
+    let _p = match none { Some(v) => v, None => return n }
+    m
+}
+
+fn taken_apart(c: Bool) -> Int {
+    let mut o = None
+    if c { o = Some(match panic("x") { Some(v) => v, None => panic("y") }) }
+    if c { o = Some(match { return 1 } { (Ok(v), _) | (Err(v), _) if v > 1 => v, (_, w) => w }) }
+    o = Some(5)
+    let mut t = None
+    if c {
+        let (a, (b, _)) = panic("x")
+        t = Some((a, b))
+    }
+    if c {
+        let Ok(p) | Err(p) = { return 2 }
+        t = Some(p)
+    }
+    t = Some((1.5, "s"))
+    match panic("x") { Some(_) => (), None => () }
+    let (_e, _f) = panic("x")
+    match panic("x") { 1 => 2 }
+}
+
+fn nothing_to_read(c: Bool) -> Int {
+    let b = Box { v: { return 1 } }
+    let n: Int = { println("a"); panic("x") }
+    let (p, q): (Int, String) = { return 2 }
+    let mut xs = Vec::new()
+    xs.push(panic("x"))
+    let m: Int = b.v
+    xs.push(p + n + m)
+    println(panic("x"))
+    xs.at(0)
+}
+
+trait Less { fn less(self, n: Int) -> Int }
+impl Less for Int { fn less(self, n: Int) -> Int { self - n } }
+
+fn from_the_return_type(c: Bool) -> Option<Int> {
+    let mut o = None
+    if c { o = Some(panic("x")) }
+    if c { return Some(5.less({ return None })) }
+    o
+}
+
+fn main() {
+    println("${from_the_return_type(false).is_some()}")
+    parts()
+    println("${later()} ${closures(false)} ${todo(true)} ${no_value_ever(false)} ${taken_apart(false)} ${nothing_to_read(true)}")
+}
diff --git a/crates/nova-cli/tests/selfhost/cases/check/what_never_returns_leaves_types_to_be_known.nova b/crates/nova-cli/tests/selfhost/cases/check/what_never_returns_leaves_types_to_be_known.nova
new file mode 100644
index 00000000..01938f46
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/check/what_never_returns_leaves_types_to_be_known.nova
@@ -0,0 +1,76 @@
+// The messages of a value whose type is not known, of which `!` says
+// nothing (6.7c0, ADR 0073), and of a closure that has one type: none names
+// `!`, but the last function's, whose value is one.
+
+record Box<T> { v: T }
+
+fn unmet() {
+    let o = None
+    let p = match o { Some(v) => Some(v), None => None }
+    let q = match o { Some(v) => panic("some"), None => None }
+    let id = |v| match v { w => w }
+}
+
+fn too_early() {
+    let mut o = None
+    let p = match o { Some(v) => v, None => return }
+    let s = "${p}"
+    let n = p.len()
+    let f = p.field
+    let g = p + 1
+    o = Some("s")
+}
+
+fn two_types(c: Bool) {
+    let mut o = None
+    if c { o = Some(panic("x")) }
+    o = Some(5)
+    o = Some("s")
+    let mut t = None
+    if c { t = Some((panic("x"), 1)) }
+    t = Some(("a", 2))
+    t = Some((3, 4))
+    let mut die = |m| panic(m)
+    let a: Int = die("a")
+    let b: String = die("b")
+}
+
+fn taken_apart(c: Bool) {
+    let mut o = None
+    if c { o = Some(match panic("x") { Some(v) => v, None => panic("y") }) }
+    o = Some(5)
+    o = Some("s")
+    let mut t = None
+    if c { let (a, b) = panic("x") ; t = Some(a) }
+    t = Some(5)
+    t = Some("s")
+    let n = match panic("x") { Some(v) => v.len(), None => 1 }
+    let s = match panic("x") { Ok(v) => "${v}", Err(e) => e }
+    match panic("x") { Some(v) => (), 3 => (), _ => () }
+}
+
+fn one_type(c: Bool) -> Int {
+    let f = |k: Int| { if k > 0 { return }; panic("neg") }
+    let n: Int = if c { f(1) } else { 3 }
+    let die: fn(String) -> Int = |m| panic(m)
+    let b: String = die("a")
+    let todo = |x: Int| -> Int { panic("todo") }
+    let s: String = todo(1)
+    match todo(2) { 1 => () }
+    if c { todo(3) }
+    n
+}
+
+fn no_else(c: Bool) {
+    let mut o = None
+    if c { match o { Some(v) => v, None => panic("x") } }
+    o = Some(1)
+}
+
+fn all_diverge(o: Option<Int>) -> Int {
+    let x = match o { Some(v) => { return v }, None => panic("x") }
+    let y = "${x}"
+    x + "s"
+}
+
+fn main() {}
diff --git a/crates/nova-cli/tests/wasm_tests.rs b/crates/nova-cli/tests/wasm_tests.rs
index d29b479f..e4455168 100644
--- a/crates/nova-cli/tests/wasm_tests.rs
+++ b/crates/nova-cli/tests/wasm_tests.rs
@@ -2248,6 +2248,8 @@ mod gate {
         float_remainder,
         int_arithmetic_edges,
         operands_that_never_return,
+        match_before_its_type_is_known,
+        never_before_a_value,
         // `std/regex` (6.4): Nova over existing MIR, so WASM needs nothing.
         regex_api,
         regex_errors,
diff --git a/crates/nova-driver/tests/index_complete.rs b/crates/nova-driver/tests/index_complete.rs
index e607f558..7e147931 100644
--- a/crates/nova-driver/tests/index_complete.rs
+++ b/crates/nova-driver/tests/index_complete.rs
@@ -261,11 +261,12 @@ fn every_name_in_the_corpora_is_indexed() {
     // `http_client_api`, `http_client_framing`, `http_client_timeouts` and
     // `http_client_large`, 201 after `http_client_redirects`, 202 after
     // `http_handler_awaits`; 204 after 6.5b added `http_client_https` and
-    // `http_client_https_failures`; 211 after 6.7c0 added
+    // `http_client_https_failures`; 213 after 6.7c0 added
     // `int_arithmetic_edges`, `divide_by_zero`, `remainder_by_zero`,
     // `divide_overflow`, `operands_that_never_return`,
-    // `operand_that_panics` and `argument_that_panics`.
-    assert_eq!(programs.len(), 211, "{programs:#?}");
+    // `operand_that_panics`, `argument_that_panics`,
+    // `match_before_its_type_is_known` and `never_before_a_value`.
+    assert_eq!(programs.len(), 213, "{programs:#?}");
     let mut files = 0;
     let mut failures: Vec<String> = Vec::new();
     for (k, path) in programs.iter().enumerate() {
@@ -304,11 +305,12 @@ fn every_name_in_the_corpora_is_indexed() {
     // `http_client_api`, `http_client_framing`, `http_client_timeouts` and
     // `http_client_large`, 236 after `http_client_redirects`, 237 after
     // `http_handler_awaits`; 239 after 6.5b added `http_client_https` and
-    // `http_client_https_failures`; 246 after 6.7c0 added
+    // `http_client_https_failures`; 248 after 6.7c0 added
     // `int_arithmetic_edges`, `divide_by_zero`, `remainder_by_zero`,
     // `divide_overflow`, `operands_that_never_return`,
-    // `operand_that_panics` and `argument_that_panics`.
-    assert_eq!(files, 246);
+    // `operand_that_panics`, `argument_that_panics`,
+    // `match_before_its_type_is_known` and `never_before_a_value`.
+    assert_eq!(files, 248);
     failures.sort();
     failures.dedup();
     assert!(
diff --git a/crates/nova-typeck/src/check.rs b/crates/nova-typeck/src/check.rs
index 60988da1..a9952cfb 100644
--- a/crates/nova-typeck/src/check.rs
+++ b/crates/nova-typeck/src/check.rs
@@ -26,6 +26,8 @@ mod items;
 #[cfg(test)]
 mod lang_tests;
 #[cfg(test)]
+mod never_tests;
+#[cfg(test)]
 mod pattern_tests;
 mod patterns;
 #[cfg(test)]
diff --git a/crates/nova-typeck/src/check/never_tests.rs b/crates/nova-typeck/src/check/never_tests.rs
new file mode 100644
index 00000000..6effe464
--- /dev/null
+++ b/crates/nova-typeck/src/check/never_tests.rs
@@ -0,0 +1,424 @@
+//! The checker's tests of what never returns (6.7c0, ADR 0073): `!` is the
+//! type of an expression that cannot return, and of nothing else. A `match`
+//! whose value has no type yet keeps its variable; a variable, or a part of
+//! a larger type, that met `!` takes the type of the value that comes later,
+//! and `!` only when none does.
+
+use super::*;
+use nova_diagnostics::{FileId, Severity};
+use nova_lexer::lex;
+use nova_parser::parse;
+use nova_resolver::resolve;
+
+const NO: &str = "fn no() -> Bool { false }\n";
+
+fn checked(src: &str) -> (CheckResult, Definitions) {
+    let file_id = FileId::DUMMY;
+    let (tokens, lex_errors) = lex(&format!("{NO}{src}"), file_id);
+    assert!(lex_errors.is_empty(), "lex errors: {lex_errors:?}");
+    let (ast, parse_errors) = parse(&tokens, file_id);
+    assert!(parse_errors.is_empty(), "parse errors: {parse_errors:?}");
+    let resolved = resolve(&ast.expect("an AST"));
+    let diagnostics = &resolved.diagnostics;
+    assert!(diagnostics.is_empty(), "{diagnostics:?}");
+    let result = check(&resolved.file, &resolved.definitions);
+    (result, resolved.definitions)
+}
+
+/// Each error of `src`, as `code: message`.
+fn errors(src: &str) -> Vec<String> {
+    let (result, _) = checked(src);
+    let errors = result.diagnostics.into_iter();
+    errors
+        .filter(|d| d.severity == Severity::Error)
+        .map(|d| format!("{}: {}", d.code, d.message))
+        .collect()
+}
+
+fn refused_as(src: &str, code: &str) {
+    let all = errors(src);
+    assert!(!all.is_empty(), "accepted: {src}");
+    assert!(all.iter().all(|e| e.starts_with(code)), "{src}\n{all:#?}");
+}
+
+/// The type of the local `name`, the first of that name in any function.
+fn type_of(src: &str, name: &str) -> String {
+    let (result, defs) = checked(src);
+    assert!(result.diagnostics.is_empty(), "{:#?}", result.diagnostics);
+    let local = result
+        .module
+        .functions
+        .iter()
+        .flat_map(|f| &f.locals)
+        .find(|l| l.name == name)
+        .expect("the local");
+    display_ty(&local.ty, &defs)
+}
+
+fn assert_type(src: &str, name: &str, ty: &str) {
+    assert_eq!(type_of(src, name), ty, "{src}");
+}
+
+#[test]
+fn a_match_with_an_arm_that_yields_takes_the_type_solved_later() {
+    for (none, after) in [
+        ("panic(\"none\")", "o = Some(1)"),
+        ("return", "o = Some(1)"),
+        ("panic(\"none\")", "let n: Int = p"),
+    ] {
+        assert_type(
+            &format!(
+                "fn main() {{\n    let mut o = None\n    let p = match o {{ Some(v) => v, None => {none} }}\n    {after}\n}}\n"
+            ),
+            "p",
+            "Int",
+        );
+    }
+    assert_type(
+        "fn main() {\n    let id = |v| match v { w => w }\n    let n = id(5)\n}\n",
+        "n",
+        "Int",
+    );
+    assert_type(
+        "fn main() {\n    let back = |o| { return o }\n    let n = back(5)\n}\n",
+        "n",
+        "Int",
+    );
+}
+
+#[test]
+fn a_match_whose_arms_all_diverge_is_still_never() {
+    assert_type(
+        "fn main() {\n    let o = Some(1)\n    let p = match o { Some(v) => { return }, None => panic(\"none\") }\n}\n",
+        "p",
+        "!",
+    );
+    // It says nothing of the other branch's type.
+    assert_type(
+        "fn main() {\n    let o = Some(1)\n    let p = if no() { match o { Some(v) => { return }, None => panic(\"\") } } else { \"s\" }\n}\n",
+        "p",
+        "String",
+    );
+    // No value reaches the outer `match`, so no arm of it is missed.
+    assert_type(
+        "fn main() {\n    let o = Some(1)\n    match match o { Some(v) => { return }, None => panic(\"\") } { 1 => () }\n}\n",
+        "o",
+        "Option<Int>",
+    );
+}
+
+#[test]
+fn a_variable_that_met_never_first_takes_the_value_s_type() {
+    let after = [
+        ("Some(panic(\"x\"))", "Some(5)", "Option<Int>"),
+        (
+            "Some((panic(\"x\"), 1))",
+            "Some((\"a\", 2))",
+            "Option<(String, Int)>",
+        ),
+        ("Some([panic(\"x\"); 2])", "Some([5])", "Option<[Int]>"),
+        ("Some([panic(\"x\")])", "Some([5])", "Option<[Int]>"),
+        (
+            "Some(|n: Int| panic(\"x\"))",
+            "Some(|n: Int| \"s\")",
+            "Option<fn(Int) -> String>",
+        ),
+    ];
+    for (never, value, ty) in after {
+        assert_type(
+            &format!(
+                "fn main() {{\n    let mut o = None\n    if no() {{ o = {never} }}\n    o = {value}\n}}\n"
+            ),
+            "o",
+            ty,
+        );
+        assert_type(
+            &format!("fn main() {{\n    let mut o = {never}\n    o = {value}\n}}\n"),
+            "o",
+            ty,
+        );
+    }
+    assert_type(
+        "fn main() {\n    let f = |g| { if no() { g(panic(\"x\")) } else { g(6) } }\n    let n = f(|k| k + 1)\n}\n",
+        "k",
+        "Int",
+    );
+    // The parameter's type is the later call's, though nothing the closure
+    // given does with it says so.
+    assert_type(
+        "fn main() {\n    let f = |g| { if no() { g(panic(\"x\")) } else { g(6) } }\n    let n = f(|k| Some(k))\n}\n",
+        "n",
+        "Option<Int>",
+    );
+}
+
+/// The function's own return type comes last, and is one more that gives a
+/// type to what `!` met.
+#[test]
+fn a_variable_that_met_never_takes_the_return_type() {
+    for (ret, met, ty) in [
+        ("Option<Int>", "panic(\"x\")", "Option<Int>"),
+        (
+            "Option<fn(Int) -> Int>",
+            "|x| panic(\"x\")",
+            "Option<fn(Int) -> Int>",
+        ),
+        (
+            "Option<Option<Int>>",
+            "Some({ return None })",
+            "Option<Option<Int>>",
+        ),
+    ] {
+        let src = format!(
+            "fn f() -> {ret} {{\n    let mut o = None\n    if no() {{ o = Some({met}) }}\n    o\n}}\nfn main() {{}}\n"
+        );
+        assert_type(&src, "o", ty);
+    }
+}
+
+#[test]
+fn a_variable_met_by_never_alone_falls_to_never() {
+    for src in [
+        "fn main() {\n    let mut o = None\n    if no() { o = Some(panic(\"x\")) }\n}\n",
+        "fn main() {\n    let mut o = None\n    let q = None\n    if no() { o = q }\n    if no() { o = Some({ return }) }\n}\n",
+        "fn main() {\n    let q = None\n    let mut o = q\n    if no() { o = Some({ return }) }\n}\n",
+    ] {
+        assert_type(src, "o", "Option<!>");
+    }
+    assert_type(
+        "fn main() {\n    let f = |x: Int| panic(\"x\")\n}\n",
+        "f",
+        "fn(Int) -> !",
+    );
+}
+
+/// What `!` met may have been given a type by a pattern, or by a value that
+/// is empty, and hold a part nothing solved: that is `!` too.
+#[test]
+fn a_part_of_what_never_met_falls_to_never() {
+    let load = "fn load<T>(f: fn() -> T) -> T { f() }\n";
+    for (body, name, ty) in [
+        (
+            "let mut o = None\n    if no() { o = Some(panic(\"x\")) }\n    let r = match o { Some(p) => match p { Some(w) => 1, None => 2 }, None => 3 }",
+            "o",
+            "Option<Option<!>>",
+        ),
+        (
+            "let r = load(|| panic(\"x\"))\n    match r { Ok(v) => (), Err(e) => () }",
+            "r",
+            "Result<!, !>",
+        ),
+        (
+            "let xs = [panic(\"x\")]\n    for x in xs { match x { Some((a, _)) => (), None => () } }",
+            "xs",
+            "[Option<(!, !)>]",
+        ),
+        (
+            "let mut o = Some(panic(\"x\"))\n    o = Some(None)",
+            "o",
+            "Option<Option<!>>",
+        ),
+        (
+            "let mut o = Some(panic(\"x\"))\n    o = Some(|k| 1)",
+            "o",
+            "Option<fn(!) -> Int>",
+        ),
+    ] {
+        let src = format!("{load}fn main() {{\n    {body}\n}}\n");
+        assert_type(&src, name, ty);
+    }
+}
+
+/// An arm that yields what no value ever gave a type, beside one that
+/// diverges: `!` met the result, as an assignment's place.
+#[test]
+fn a_match_that_never_yields_falls_to_never() {
+    let last = "fn main() {\n    let mut last = None\n    for i in 0..3 {\n        last = Some(match last { Some(v) => v, None => break })\n    }\n}\n";
+    assert_type(last, "last", "Option<!>");
+    for arms in [
+        "Some(v) => v, None => panic(\"none\")",
+        "None => { return }, Some(v) => v",
+    ] {
+        let src = format!("fn main() {{\n    let o = None\n    let p = match o {{ {arms} }}\n}}\n");
+        assert_type(&src, "o", "Option<!>");
+        assert_type(&src, "p", "!");
+    }
+}
+
+/// What an arm leaves inside its value to be known is not given by an arm
+/// that never returns, before it or after it.
+#[test]
+fn an_arm_that_diverges_gives_no_part_of_another_a_type() {
+    for value in ["None", "[]", "|k| 1", "(1, None)", "Err(1)"] {
+        for arms in [
+            format!("0 => {{ return }}, _ => {value}"),
+            format!("0 => {value}, _ => {{ return }}"),
+            format!("0 => panic(\"x\"), 1 => {value}, _ => {{ return }}"),
+        ] {
+            let of = |rest: &str| {
+                format!("fn f(n: Int) {{\n    let a = match n {{ {arms} }}\n{rest}}}\nfn main() {{ f(1) }}\n")
+            };
+            refused_as(&of(""), "E0011");
+        }
+    }
+    for arms in ["0 => { return }, _ => None", "0 => None, _ => { return }"] {
+        let src =
+            format!("fn main() {{\n    let mut a = match 1 {{ {arms} }}\n    a = Some(5)\n}}\n");
+        assert_type(&src, "a", "Option<Int>");
+    }
+}
+
+#[test]
+fn a_variable_nothing_met_is_still_e0011() {
+    refused_as("fn main() {\n    let o = None\n}\n", "E0011");
+    for body in [
+        "let p = match None { Some(v) => Some(v), None => None }",
+        "let p = match None { Some(v) => panic(\"some\"), None => None }",
+        "let mut o = Some(panic(\"x\"))\n    let q = None",
+        "let q = match Some(1) { Some(v) => { let r = None ; panic(\"x\") }, None => 1 }",
+    ] {
+        refused_as(&format!("fn main() {{\n    {body}\n}}\n"), "E0011");
+    }
+    refused_as(
+        "fn main() {\n    let id = |v| match v { w => w }\n}\n",
+        "E0011",
+    );
+}
+
+/// The words name no `!` where the value has a type, only not yet.
+#[test]
+fn a_message_shows_no_never_for_something_with_a_value() {
+    for use_ in ["\"${p}\"", "p.len(1)", "p.field"] {
+        let all = errors(&format!(
+            "fn main() {{\n    let mut o = None\n    let p = match o {{ Some(v) => v, None => return }}\n    let q = {use_}\n    o = Some(1)\n}}\n"
+        ));
+        assert!(!all.is_empty(), "{use_}");
+        assert!(!all.iter().any(|e| e.contains('!')), "{use_}: {all:#?}");
+    }
+    // One that does have two types is refused, where its value was lost.
+    refused_as(
+        "fn main() {\n    let mut o = None\n    if no() { o = Some(panic(\"x\")) }\n    o = Some(5)\n    o = Some(\"s\")\n}\n",
+        "E0010",
+    );
+}
+
+/// A closure bound by `let` that never returns goes on standing where any
+/// type is wanted, and an `Int` one takes the type it is given as.
+#[test]
+fn a_closure_that_never_returns_stands_where_any_type_is_wanted() {
+    let die = "fn main() {\n    let die = |m| panic(m)\n    let a = if no() { die(\"a\") } else { 1 }\n    let b = if no() { die(\"b\") } else { \"s\" }\n    if no() { die(\"c\") }\n}\n";
+    assert_type(die, "a", "Int");
+    assert_type(die, "b", "String");
+    assert_type(
+        "fn app(f: fn(Int) -> Int) -> Int { f(1) }\nfn main() {\n    let stop = |x| panic(\"stop\")\n    if no() { stop(1) }\n    let n = app(stop)\n}\n",
+        "stop",
+        "fn(Int) -> Int",
+    );
+    assert_type(
+        "fn main() {\n    let f = |x: Int| { if x > 0 { return panic(\"a\") }; panic(\"b\") }\n    if no() { f(1) }\n    let s = if no() { f(1) } else { \"s\" }\n}\n",
+        "s",
+        "String",
+    );
+    // One that can be assigned, or that returns somewhere, is no such.
+    assert_type(
+        "fn main() {\n    let mut h = |x| panic(\"none\")\n    h = |x| x + 1\n    let y = h(4)\n}\n",
+        "y",
+        "Int",
+    );
+    assert_type(
+        "fn main() {\n    let f = |x: Int| { if x > 0 { return x }; panic(\"none\") }\n    let y = f(4)\n}\n",
+        "y",
+        "Int",
+    );
+}
+
+/// A return type written on it is its type: such a closure is a value's
+/// like any other, `todo`s and all.
+#[test]
+fn a_closure_with_a_return_type_has_that_type() {
+    let f = "    let f = |x: Int| -> Int { panic(\"todo\") }\n";
+    for (use_, ty) in [
+        ("f(1)", "Int"),
+        ("-f(1)", "Int"),
+        ("\"${f(1)}\"", "String"),
+        ("if no() { f(1) } else { 2 }", "Int"),
+    ] {
+        let src = format!("fn main() {{\n{f}    let y = {use_}\n}}\n");
+        assert_type(&src, "y", ty);
+    }
+    assert_type(
+        "fn main() {\n    let f = |x: Int| -> String { panic(\"todo\") }\n    let n = f(1).len()\n}\n",
+        "n",
+        "Int",
+    );
+    for (use_, code) in [
+        ("let s: String = f(1)", "E0010"),
+        ("let b = f(1) == \"x\"", "E0010"),
+        ("if no() { f(1) }", "E0010"),
+        ("match f(1) { 1 => () }", "E0020"),
+    ] {
+        refused_as(&format!("fn main() {{\n{f}    {use_}\n}}\n"), code);
+    }
+}
+
+/// Nor does one that may return `()`, or whose `let` names its type, stand
+/// for a value of any type.
+#[test]
+fn a_closure_with_one_type_stands_for_no_other() {
+    refused_as(
+        "fn pick(c: Bool) -> Int {\n    let f = |k: Int| { if k > 0 { return }; panic(\"neg\") }\n    let n: Int = if c { f(1) } else { 3 }\n    n\n}\nfn main() {}\n",
+        "E0010",
+    );
+    refused_as(
+        "fn main() {\n    let die: fn(String) -> Int = |m| panic(m)\n    let b: String = die(\"a\")\n}\n",
+        "E0010",
+    );
+}
+
+/// A pattern takes what never returns for a value of its own type: what it
+/// binds has the type of the value it later stands beside, and no other.
+#[test]
+fn what_a_pattern_binds_in_what_never_returns_has_a_type() {
+    let main = |body: &str, after: &str| {
+        format!(
+            "type Res = | Good(Int) | Bad(Int)\ntype Opt<T> = | Has(T) | Not\nfn main() {{\n    let mut o = None\n    if no() {{ {body} }}\n{after}}}\n"
+        )
+    };
+    for body in [
+        "o = Some(match panic(\"x\") { Has(a) => a, Not => panic(\"y\") })",
+        "match { return } { Has((a, _)) => { o = Some(a) }, _ => () }",
+        "o = Some(match panic(\"x\") { (a, _) => a })",
+        "let q = panic(\"x\")\n match q { Has(a) if no() => { o = Some(a) }, _ => () }",
+        "let (a, b) = panic(\"x\")\n o = Some(a)",
+        "let (Has(a), _) | (_, Has(a)) = { return }\n o = Some(a)",
+    ] {
+        assert_type(&main(body, ""), "a", "!");
+        assert_type(&main(body, "    o = Some(5)\n"), "a", "Int");
+        refused_as(
+            &main(body, "    o = Some(5)\n    o = Some(\"s\")\n"),
+            "E0010",
+        );
+    }
+    for (body, code) in [
+        (
+            "let n = match panic(\"x\") { Has(a) => 1, 3 => 2, _ => 3 }",
+            "E0010",
+        ),
+        (
+            "let s = match panic(\"x\") { Has(a) => \"${a}\", Not => \"\" }",
+            "E0013",
+        ),
+    ] {
+        refused_as(&main(body, "    o = Some(5)\n"), code);
+    }
+    // There is no value that no arm covers, as before.
+    for body in [
+        "match panic(\"x\") { Good(a) => () }",
+        "match panic(\"x\") { 1 => () }",
+        "match panic(\"x\") { a if no() => () }",
+        "match panic(\"x\") { }",
+        "let Has(a) = panic(\"x\")",
+    ] {
+        assert_type(&main(body, "    o = Some(5)\n"), "o", "Option<Int>");
+    }
+}
diff --git a/selfhost/src/typeck_pattern_tests.nova b/selfhost/src/typeck_pattern_tests.nova
index a4e09def..aaf24d04 100644
--- a/selfhost/src/typeck_pattern_tests.nova
+++ b/selfhost/src/typeck_pattern_tests.nova
@@ -427,6 +427,134 @@ fn a_witness_escapes_the_marks_spaces_and_unassigned_points_rust_escapes() {
     assert(debug_char(' ', t) == "'${u}{a0}'", debug_char(' ', t))
 }
 
+// --- what never returns ---
+
+// The type of the first local `name` of `source`'s functions, after the
+// types and functions the sources share.
+fn type_of(source: String, name: String) -> String {
+    let c = check_bodies_of("type Opt<T> = | Some(T) | None\nfn no() -> Bool { false }\n" + source)
+    if !c.diagnostics.is_empty() { panic(source + report(c)) }
+    for f in c.functions.iter() {
+        for l in f.locals.iter() { if l.name == name { return display_ty(l.ty, c.defs) } }
+    }
+    "no local"
+}
+
+@test
+fn a_match_is_never_only_when_every_arm_is() {
+    let head = "fn main() {\n    let mut o = None\n    let p = match o { Some(v) => "
+    let table = [
+        (head + "v, None => panic(\"none\") }\n    o = Some(1)\n}\n", "Int"),
+        (head + "v, None => return }\n    let n: Int = p\n}\n", "Int"),
+        (head + "{ return }, None => panic(\"none\") }\n    o = Some(1)\n}\n", "!"),
+    ]
+    for (source, want) in table { assert_eq(type_of(source, "p"), want) }
+    // No value reaches the outer `match`, so no arm of it is missed.
+    let outer = "fn main() {\n    let o = Some(1)\n    match match o { Some(v) => { return }, None => panic(\"\") } { 1 => () }\n}\n"
+    assert_eq(type_of(outer, "o"), "Opt<Int>")
+}
+
+@test
+fn a_type_that_never_met_takes_the_type_of_the_value() {
+    let table = [
+        ("Some(panic(\"x\"))", "Some(5)", "Opt<Int>"),
+        ("Some((panic(\"x\"), 1))", "Some((true, 2))", "Opt<(Bool, Int)>"),
+        ("Some([panic(\"x\"); 2])", "Some([5])", "Opt<[Int]>"),
+        ("Some(|n: Int| panic(\"x\"))", "Some(|n: Int| 1.5)", "Opt<fn(Int) -> Float>"),
+        ("Some(panic(\"x\"))", "Some({ return })", "Opt<!>"),
+    ]
+    for (first, second, want) in table {
+        assert_eq(
+            type_of("fn main() {\n    let mut o = ${first}\n    o = ${second}\n}\n", "o"),
+            want,
+        )
+    }
+    // A parameter's type is the later call's, and what is left when the body
+    // ends takes the return type's.
+    let call = "fn main() {\n    let f = |g| { if no() { g(panic(\"x\")) } else { g(6) } }\n    let n = f(|k| Some(k))\n}\n"
+    assert_eq(type_of(call, "n"), "Opt<Int>")
+    let ret = "fn f() -> Opt<Int> {\n    let mut o = None\n    if no() { o = Some(panic(\"x\")) }\n    o\n}\n"
+    assert_eq(type_of(ret, "o"), "Opt<Int>")
+}
+
+@test
+fn a_closure_that_never_returns_stands_where_any_type_is_wanted() {
+    let source = "fn main() {\n    let die = |m| panic(m)\n    let a = if no() { die(\"a\") } else { 1 }\n    let b = if no() { die(\"b\") } else { 1.5 }\n}\n"
+    assert_eq(type_of(source, "a") + type_of(source, "b"), "IntFloat")
+}
+
+@test
+fn a_part_that_nothing_solved_of_what_never_met_is_never() {
+    let table = [
+        (
+            "None\n    if no() { o = Some(panic(\"x\")) }\n    let r = match o { Some(p) => match p { Some(w) => 1, None => 2 }, None => 3 }",
+            "Opt<Opt<!>>",
+        ),
+        ("Some(panic(\"x\"))\n    o = Some(|k| 1)", "Opt<fn(!) -> Int>"),
+        ("None\n    for i in 0..3 { o = Some(match o { Some(v) => v, None => break }) }", "Opt<!>"),
+        ("None\n    let p = match o { None => { return }, Some(v) => v }", "Opt<!>"),
+    ]
+    for (body, want) in table {
+        assert_eq(type_of("fn main() {\n    let mut o = ${body}\n}\n", "o"), want)
+    }
+}
+
+@test
+fn what_a_pattern_binds_in_what_never_returns_has_a_type() {
+    let head = "fn main() {\n    let mut o = None\n    if no() { "
+    let table = [
+        "o = Some(match panic(\"x\") { Some(a) => a, None => panic(\"y\") })",
+        "o = Some(match panic(\"x\") { (a, _) => a })",
+        "let (a, b) = panic(\"x\")\n o = Some(a)",
+        "let (Some(a), _) | (_, Some(a)) = { return }\n o = Some(a)",
+    ]
+    for body in table {
+        assert_eq(type_of("${head}${body} }\n}\n", "a"), "!")
+        assert_eq(type_of("${head}${body} }\n    o = Some(5)\n}\n", "a"), "Int")
+        let two = "    o = Some(5)\n    o = Some(\"s\")\n"
+        assert_eq(codes_of("type Opt<T> = | Some(T) | None\n${head}${body} }\n${two}}\n"), "E0010 ")
+    }
+    // No arm is missed: there is no value.
+    let one = "match panic(\"x\") { Some(a) => () }"
+    assert_eq(type_of("${head}${one} }\n    o = Some(5)\n}\n", "o"), "Opt<Int>")
+}
+
+// The errors' codes, in order.
+fn codes_of(source: String) -> String {
+    let c = check_bodies_of("fn no() -> Bool { false }\n" + source)
+    let mut out = ""
+    for d in c.diagnostics.iter() { out = out + d.code + " " }
+    out
+}
+
+@test
+fn an_arm_that_diverges_gives_no_part_of_another_a_type() {
+    for value in ["None", "[]", "|k| 1", "(1, None)"] {
+        for arms in ["0 => { return }, _ => ${value}", "0 => ${value}, _ => { return }"] {
+            let codes = codes_of(
+                "type Opt<T> = | Some(T) | None\nfn f(n: Int) {\n    let a = match n { ${arms} }\n}\n",
+            )
+            assert(codes.contains("E0011 "), "${arms}: ${codes}")
+        }
+    }
+}
+
+@test
+fn a_closure_with_one_type_stands_for_no_other() {
+    let f = "    let f = |x: Int| -> Int { panic(\"todo\") }\n"
+    let source = "fn main() {\n${f}    let y = if no() { f(1) } else { 2 }\n    let z = -f(1)\n}\n"
+    assert_eq(type_of(source, "y") + type_of(source, "z"), "IntInt")
+    let table = [
+        ("${f}    let s: String = f(1)", "E0010 "),
+        (
+            "    let f = |k: Int| { if k > 0 { return }; panic(\"neg\") }\n    let n: Int = if no() { f(1) } else { 3 }",
+            "E0010 E0010 ",
+        ),
+        ("    let die: fn(String) -> Int = |m| panic(m)\n    let b: String = die(\"a\")", "E0010 "),
+    ]
+    for (body, want) in table { assert_eq(codes_of("fn main() {\n${body}\n}\n"), want) }
+}
+
 // --- `for` ---
 
 // The names of `f`'s locals, in order.
diff --git a/tests/runtime/match_before_its_type_is_known.nova b/tests/runtime/match_before_its_type_is_known.nova
new file mode 100644
index 00000000..e9b35348
--- /dev/null
+++ b/tests/runtime/match_before_its_type_is_known.nova
@@ -0,0 +1,265 @@
+// A `match` whose value has no type yet where it ends is not one that never
+// returns: its value was lost, or the program trapped (6.7c0). The type is
+// solved after the `match`, between its uses or before it.
+
+record R { v: Int }
+
+record Box<T> { v: T }
+
+fn assigned() -> Int {
+    let mut prev = None
+    let mut last = 0
+    for x in [1, 4, 6].iter() {
+        if prev.is_some() {
+            last = match prev {
+                Some(p) => p
+                None => panic("none")
+            }
+        }
+        prev = Some(x)
+    }
+    last
+}
+
+fn in_an_operator() -> Int {
+    let mut prev = None
+    let mut total = 0
+    for x in [1, 4, 6, 10].iter() {
+        if prev.is_some() {
+            let p = match prev {
+                Some(p) => p
+                None => panic("none")
+            }
+            total += x - p
+        }
+        prev = Some(x)
+    }
+    total
+}
+
+fn on_both_sides() -> Int {
+    let mut a = None
+    let mut b = None
+    let mut sum = 0
+    for x in [2, 3].iter() {
+        if a.is_some() {
+            let v = match x {
+                2 => a.unwrap()
+                _ => b.unwrap()
+            }
+            if v + x == 5 && v * 10 > 15 { sum = v * v + x / (v - 1) + -v }
+        }
+        a = Some(x)
+        b = Some(x)
+    }
+    sum
+}
+
+fn joined() -> String {
+    let mut a = None
+    let mut out = ""
+    for x in ["l", "r", "s"].iter() {
+        if a.is_some() {
+            let l = match x {
+                "q" => panic("q")
+                _ => a.unwrap()
+            }
+            out = out + "<" + (l + x)
+        }
+        a = Some(x)
+    }
+    out
+}
+
+fn as_the_tail(c: Bool) -> Int {
+    let mut o = None
+    if c { o = Some(8) }
+    match o {
+        Some(n) => n
+        None => return -1
+    }
+}
+
+fn twice(n: Int) -> Int { n * 2 }
+
+fn passed() -> Int {
+    let mut o = None
+    let mut out = 0
+    for x in 0..3 {
+        if x > 0 {
+            out = twice(match o {
+                Some(n) => n
+                None => return -1
+            })
+        }
+        o = Some(x + 5)
+    }
+    out
+}
+
+fn stored() -> Int {
+    let mut o = None
+    let mut r = R { v: 0 }
+    let mut b = Box { v: 0 }
+    let mut t = (0, "a")
+    let mut xs = [0, 0]
+    for x in 0..3 {
+        if x > 0 {
+            r.v = match o { Some(n) => n, None => continue }
+            b = Box { v: match o { Some(n) => n, None => continue } }
+            t = (match o { Some(n) => n, None => continue }, "b")
+            xs[1] = match o { Some(n) => n, None => continue }
+        }
+        o = Some(x + 5)
+    }
+    r.v * 1000 + b.v * 100 + t.0 * 10 + xs[1]
+}
+
+fn captured() -> Int {
+    let mut o = None
+    let mut out = 0
+    for x in 0..3 {
+        if x > 0 {
+            let n = match o { Some(n) => n, None => break }
+            let add = |k: Int| n + k
+            out = add(100)
+        }
+        o = Some(x)
+    }
+    out
+}
+
+fn closures() -> Int {
+    let id = |v| match v { w => w }
+    let or_none = |o| match o { Some(v) => v, None => panic("none") }
+    let back = |o| { return o }
+    let mut s = 0
+    s = id(5)
+    s = s * 10 + or_none(Some(7))
+    s = s * 10 + back(3)
+    s
+}
+
+fn given(xs: Vec<Int>) -> Int {
+    xs.iter().map(|o| match o { 3 => o, _ => o + 1 }).fold(0, |a, b| a + b)
+}
+
+fn from_a_vec() -> Int {
+    let mut xs = Vec::new()
+    let mut last = 0
+    let mut i = 0
+    while i < 3 {
+        if i > 0 { last = match xs.get(i - 1) { Some(v) => v, None => return -1 } }
+        xs.push(i * 10)
+        i += 1
+    }
+    last
+}
+
+fn from_a_map() -> Int {
+    let mut m = Map::new()
+    let mut last = 0
+    for i in 0..3 {
+        if i > 0 { last = match m.get("k") { Some(v) => v, None => return -1 } }
+        let _ = m.insert("k", i * 10)
+    }
+    last
+}
+
+fn broken_out_of() -> Int {
+    let mut stack = Vec::new()
+    let mut sum = 0
+    for i in [1, 2, 3, 4].iter() {
+        if i > 1 {
+            let top = match stack.pop() { Some(t) => t, None => break }
+            if top > 1 { sum += 10 }
+            sum += top
+        }
+        stack.push(i)
+    }
+    sum
+}
+
+fn nested() -> Int {
+    let mut o = None
+    let mut out = 0
+    for x in 0..4 {
+        if x > 0 {
+            out += match o {
+                Some(a) => match a {
+                    Some(n) => match x { 9 => return -1, _ => n }
+                    None => continue
+                }
+                None => return -2
+            }
+        }
+        o = Some(if x == 1 { None } else { Some(x + 1) })
+    }
+    out
+}
+
+fn first<T>(xs: Vec<T>, last: Bool) -> T {
+    let mut seen = None
+    let mut i = 0
+    while i < xs.len() {
+        if last || seen.is_none() { seen = xs.get(i) }
+        i += 1
+    }
+    match seen { Some(v) => v, None => panic("empty") }
+}
+
+fn generic_in_the_middle<T>(xs: Vec<T>, none: T) -> T {
+    let mut prev = None
+    let mut out = none
+    for x in xs.iter() {
+        if prev.is_some() { out = match prev { Some(p) => p, None => panic("none") } }
+        prev = Some(x)
+    }
+    out
+}
+
+fn a_statement() -> Int {
+    let mut o = None
+    for x in 0..2 {
+        match o { Some(n) => n, None => { o = Some(x + 4); continue } }
+        return match o { Some(n) => n, None => 0 }
+    }
+    return -1
+}
+
+fn floats() -> Float {
+    let mut o = None
+    let mut f = 0.5
+    for x in [1.5, 2.5].iter() {
+        if o.is_some() { f = match o { Some(n) => n, None => panic("none") } }
+        o = Some(x)
+    }
+    f
+}
+
+async fn give(n: Int) -> Int { n }
+
+async fn awaited() -> Int {
+    let mut o = None
+    let mut out = 0
+    for x in 0..3 {
+        if x > 0 {
+            let p = match o { Some(n) => n, None => return -1 }
+            let q = give(x).await
+            out = out * 10 + p + q
+        }
+        o = Some(give(x + 2).await)
+    }
+    out
+}
+
+async fn main() {
+    println("${assigned()} ${in_an_operator()} ${on_both_sides()} ${joined()}")
+    println("${as_the_tail(true)} ${as_the_tail(false)} ${passed()} ${stored()} ${captured()}")
+    println("${closures()} ${given(Vec::from_array([3, 4]))}")
+    println("${from_a_vec()} ${from_a_map()} ${broken_out_of()} ${nested()}")
+    let xs = Vec::from_array([7, 8, 9])
+    println("${first(xs, false)} ${first(xs, true)} ${generic_in_the_middle(xs, 0)}")
+    println("${generic_in_the_middle(Vec::from_array(["a", "b"]), "z")}")
+    println("${a_statement()} ${floats()} ${awaited().await}")
+}
diff --git a/tests/runtime/match_before_its_type_is_known.stdout b/tests/runtime/match_before_its_type_is_known.stdout
new file mode 100644
index 00000000..1ed47f84
--- /dev/null
+++ b/tests/runtime/match_before_its_type_is_known.stdout
@@ -0,0 +1,7 @@
+4 9 5 <lr<rs
+8 -1 12 6666 101
+573 8
+10 10 26 1
+7 9 8
+a
+4 1.5 35
diff --git a/tests/runtime/never_before_a_value.nova b/tests/runtime/never_before_a_value.nova
new file mode 100644
index 00000000..700040f0
--- /dev/null
+++ b/tests/runtime/never_before_a_value.nova
@@ -0,0 +1,268 @@
+// What never returns says nothing of a type: a variable, a part of a tuple,
+// an array or a function's type that met `panic(..)` or `return` first takes
+// the type of the value that comes after it, and holds that value (6.7c0).
+// Where none ever comes, the program runs as far as it is right.
+
+record Box<T> { v: T }
+
+fn no() -> Bool { false }
+
+fn some() -> Int {
+    let mut o = None
+    if no() { o = Some(panic("x")) }
+    o = Some(5)
+    let mut y = 0
+    y = match o { Some(n) => n, None => 0 }
+    y
+}
+
+fn err(how: Int) -> Int {
+    let mut r = Ok(1)
+    if how == 0 { r = Err({ return 9 }) }
+    if how == 1 { r = Err(4) }
+    match r { Ok(n) => n, Err(n) => n + 1 }
+}
+
+fn a_tuple() -> Int {
+    let mut a = None
+    if no() { a = Some((panic("x"), 1)) }
+    a = Some((7, 8))
+    let mut t = 0
+    t = a.unwrap().0
+    t
+}
+
+fn an_array() -> Int {
+    let mut a = None
+    if no() { a = Some([panic("x"); 2]) }
+    a = Some([7, 8])
+    let mut t = 0
+    t = a.unwrap()[1]
+    if no() { a = Some([panic("x"), 1]) }
+    t
+}
+
+fn an_array_walked() -> Int {
+    let mut a = None
+    if no() { a = Some([panic("x"); 2]) }
+    a = Some([7, 8])
+    let mut t = 0
+    for x in a.unwrap() { t = t * 10 + x }
+    t
+}
+
+fn a_record() -> Int {
+    let mut b = None
+    if no() { b = Some(Box { v: { return -1 } }) }
+    b = Some(Box { v: 6 })
+    let mut t = 0
+    t = b.unwrap().v
+    t
+}
+
+fn a_vec() -> Int {
+    let mut xs = Vec::new()
+    if no() { xs.push(panic("x")) }
+    xs.push(3)
+    if no() { xs.push({ return -1 }) }
+    let mut t = 0
+    t = xs.pop().unwrap()
+    t
+}
+
+fn a_handler() -> Int {
+    let mut h = |x| panic("no handler")
+    h = |x| x + 1
+    let mut y = 0
+    y = h(4)
+    y
+}
+
+fn a_handler_chosen() -> Int {
+    let f = if no() { |x| panic("none") } else { |x| x + 1 }
+    let g = if no() { |x| x + 1 } else { |x| x + 2 }
+    let mut y = f(4)
+    y = y * 10 + g(4)
+    y
+}
+
+fn a_handler_called() -> Int {
+    let call = |g| { if no() { g(panic("x")) } else { g(6) } }
+    let mut y = 0
+    y = call(|n| n + 1)
+    y
+}
+
+// Only the call says what the handler is given.
+fn a_handler_s_answer() -> String {
+    let call = |g| { if no() { g(panic("x")) } else { g(6) } }
+    let o = call(|n| Some(n))
+    shown(o.unwrap())
+}
+
+trait Less { fn less(self, n: Int) -> Int }
+impl Less for Int { fn less(self, n: Int) -> Int { self - n } }
+
+fn not_less(n: Int) -> Int {
+    if n < 5 { return n.less(1) }
+    if n < 6 { return n.less(panic("x")) }
+    n.less({ return 9 })
+}
+
+fn applied(f: fn(Int) -> Int, x: Int) -> Int { if x > 0 { x } else { f(x) } }
+
+// One closure that never returns, where an `Int`, a `String` and nothing
+// are wanted, and as a `fn(Int) -> Int`.
+fn dies(n: Int) -> String {
+    let die = |m| panic(m)
+    let a: Int = if n > 2 { n } else { die("a") }
+    let b: String = if n > 2 { "b" } else { die("b") }
+    if n < 2 { die("c") }
+    let stop = |x| panic("stop")
+    let c = applied(stop, a)
+    if n < 2 { stop(1) }
+    "${a}${b}${c}"
+}
+
+fn or_else() -> Int {
+    let o = Some(4)
+    o.unwrap_or(if no() { panic("x") } else { 5 })
+}
+
+trait Show { fn show(self) -> String }
+impl Show for Int { fn show(self) -> String { "i${self}" } }
+
+fn shown<T: Show>(x: T) -> String { x.show() }
+
+// A closure that names its return type gives a value of that type, though
+// its body has none yet.
+fn todos(n: Int) -> Int {
+    let todo = |x: Int| -> Int { panic("todo") }
+    let text = |x: Int| -> String { panic("todo") }
+    if n > 8 { println("${todo(1)} ${text(1).len()} ${shown(todo(n))}") }
+    if n > 7 {
+        let mut x = todo(3)
+        x = 5
+        println("${x}")
+    }
+    if n > 6 { return -todo(n) }
+    n
+}
+
+// What only `!` met, and a pattern gave a type with a part no value has.
+fn no_value_inside() -> Int {
+    let mut o = None
+    if no() { o = Some(panic("x")) }
+    let a = match o {
+        Some(p) => match p {
+            Some(w) => 1
+            None => 2
+        }
+        None => 3
+    }
+    o = Some(None)
+    let b = match o {
+        Some(p) => match p {
+            Some(w) => 1
+            None => 2
+        }
+        None => 3
+    }
+    let mut xs = Vec::new()
+    if no() { xs.push(panic("x")) }
+    let c = match xs.pop() {
+        Some(p) => match p {
+            Ok(v) => 4
+            Err(e) => 5
+        }
+        None => 6
+    }
+    let mut h = None
+    if no() { h = Some(panic("x")) }
+    h = Some(|k| 7)
+    let d = if h.is_some() { 7 } else { 8 }
+    a * 1000 + b * 100 + c * 10 + d
+}
+
+// No round gives `last` a value.
+fn no_value_at_all() -> Int {
+    let mut last = None
+    let mut rounds = 0
+    for i in 0..3 {
+        rounds += 1
+        last = Some(
+            match last {
+                Some(v) => v
+                None => break
+            },
+        )
+    }
+    if last.is_none() { rounds } else { 9 }
+}
+
+// What a pattern would bind in what never returns gives no variable a type
+// of its own.
+fn matched() -> Int {
+    let mut last = None
+    if no() {
+        last = Some(
+            match panic("x") {
+                Some(v) => v
+                None => panic("y")
+            },
+        )
+    }
+    last = Some(5)
+    let mut n = 0
+    n = match last {
+        Some(k) => k
+        None => 7
+    }
+    n
+}
+
+fn split() -> Int {
+    let mut last = None
+    if no() {
+        let Ok(v) | Err(v) = panic("x")
+        last = Some(v)
+    }
+    if no() {
+        let (a, b) = panic("x")
+        last = Some((a, b))
+    }
+    last = Some((6, "s"))
+    let mut n = 0
+    n = last.unwrap().0
+    n
+}
+
+async fn give<T>(x: T) -> T { x }
+
+async fn no_value_awaited() -> Int {
+    let mut last = None
+    let mut n = 0
+    while n < 3 {
+        n = give(n).await + 1
+        let was = give(last).await
+        if n > 1 {
+            last = Some(
+                match was {
+                    Some(v) => v
+                    None => return n * 10
+                },
+            )
+        }
+    }
+    n
+}
+
+async fn main() {
+    println("${some()} ${err(0)} ${err(1)} ${err(2)}")
+    println("${a_tuple()} ${an_array()} ${a_record()} ${a_vec()}")
+    println("${a_handler()} ${a_handler_chosen()} ${a_handler_called()}")
+    println("${an_array_walked()} ${a_handler_s_answer()} ${not_less(4)} ${not_less(7)}")
+    println("${dies(3)} ${or_else()}")
+    println("${matched()} ${split()}")
+    println("${todos(4)} ${no_value_inside()} ${no_value_at_all()} ${no_value_awaited().await}")
+}
diff --git a/tests/runtime/never_before_a_value.stdout b/tests/runtime/never_before_a_value.stdout
new file mode 100644
index 00000000..d58786ac
--- /dev/null
+++ b/tests/runtime/never_before_a_value.stdout
@@ -0,0 +1,7 @@
+5 9 5 1
+7 8 6 3
+5 56 7
+78 i6 3 9
+3b3 4
+5 6
+4 3267 1 20
````

- [ ] **Step 2: Their reds.** Three calls:

  ```sh
  pick t10-red "19 15 0 25" --lib --test index_complete --test wasm_tests --test run_tests -- never_tests infer::tests match_before never_before_a_value an_argument_that release_golden_suite every_name_in
  pick t10-red-sh "1 1 0 1" --test selfhost -- --exact the_hir_dumps_agree_on_the_cases_with_windows_line_endings the_selfhost_tests_pass
  ntests t10-red "147 4"
  ```

  Expected: each `ok`, and these names, 15, 1 and 4:
  - eight of the 14 units of `check::never_tests::`, six by a type that is
    `!`, or holds one, in the place of a value's:
    `a_match_with_an_arm_that_yields_takes_the_type_solved_later`,
    `a_variable_that_met_never_first_takes_the_value_s_type`,
    `a_variable_that_met_never_takes_the_return_type`,
    `a_part_of_what_never_met_falls_to_never`,
    `a_message_shows_no_never_for_something_with_a_value` and
    `a_closure_that_never_returns_stands_where_any_type_is_wanted`; then
    `a_match_that_never_yields_falls_to_never` (E0011) and
    `what_a_pattern_binds_in_what_never_returns_has_a_type` (`{error}` where
    `!` is right);
  - `every_name_in_the_corpora_is_indexed` (`index_complete`),
    `gate::never_before_a_value` (`wasm_tests`) and
    `never_before_a_value_runs` (`run_tests`): that program does not check
    yet, E0011;
  - `gate::match_before_its_type_is_known` (Node refuses the module) and
    `match_before_its_type_is_known_runs` ("attempted to read a unit temp");
  - `an_argument_that_panics_is_the_programs_panic`, at the first of its two
    new forms, the annotated `let` (the same words); and
    `release_golden_suite`: "2 of 168 release golden programs failed", the
    two new ones;
  - `the_selfhost_tests_pass`, and four of N's own:
    `a_match_is_never_only_when_every_arm_is`,
    `a_type_that_never_met_takes_the_type_of_the_value`,
    `a_part_that_nothing_solved_of_what_never_met_is_never` and
    `what_a_pattern_binds_in_what_never_returns_has_a_type`.

  Green before the code: the other six of `never_tests`, and N's other three,
  which guard what was right already:
  `a_match_whose_arms_all_diverge_is_still_never`,
  `a_variable_met_by_never_alone_falls_to_never`,
  `an_arm_that_diverges_gives_no_part_of_another_a_type` (N's too),
  `a_variable_nothing_met_is_still_e0011`,
  `a_closure_with_a_return_type_has_that_type` and
  `a_closure_with_one_type_stands_for_no_other` (N's too); and N's
  `a_closure_that_never_returns_stands_where_any_type_is_wanted`, which holds
  only the calls by the closure's name, where S0's test of that name asks
  more. Then the 13 units that `infer::tests` has already, and the HIR
  differential over the three new cases, since both compilers were wrong
  alike.
- [ ] **Step 3: The code.** `patch_block t10-code`, then `build t10`.
  Expected: the 21 files; `exit 0, 0 warnings`.

<!-- patch t10-code -->
````diff
diff --git a/crates/nova-typeck/src/check.rs b/crates/nova-typeck/src/check.rs
index a9952cfb..6ee88ada 100644
--- a/crates/nova-typeck/src/check.rs
+++ b/crates/nova-typeck/src/check.rs
@@ -339,6 +339,9 @@ struct FnCtx {
     /// Closure / wrapper functions lifted out while checking this function's
     /// body; finalized with this context's `icx` and then emitted.
     pending_closures: Vec<hir::Function>,
+    /// The locals an immutable `let` bound to a closure that never returns,
+    /// so that calling one is an expression that never returns.
+    never_returning: Vec<LocalId>,
     /// Whether the body being checked is `main`'s or a `@test` function's,
     /// which return `()`: E0099's note says so. `false` inside a closure.
     entry: bool,
@@ -3512,6 +3515,7 @@ impl<'a> Checker<'a> {
             loop_depth: 0,
             in_async: f.is_async,
             pending_closures: Vec::new(),
+            never_returning: Vec::new(),
             entry: name == "main" || f.attrs.iter().any(|a| a.name.value == "test"),
             in_const: false,
         };
@@ -3550,24 +3554,30 @@ impl<'a> Checker<'a> {
             takes_env: false,
             capture_count: 0,
             params: f.params.len() as u32,
-            locals: fcx.locals,
+            locals: std::mem::take(&mut fcx.locals),
             ret_ty: sig.ret,
             is_async: f.is_async,
             is_component: f.is_component,
             body,
             span: f.name.span,
         };
-        self.finalize_function(&mut func, &fcx.icx);
-        self.note_local_types(&func.locals, &names);
-        // Finalize and emit any closures/wrappers lifted from this body,
-        // using the same inference context so their types resolve.
+        self.finalize_body(&mut func, fcx, &names);
+        Some(func)
+    }
+
+    /// The end of `func`'s inference: the variables only `Never` met become
+    /// `Never`, then every type of the function, and of the closures and
+    /// wrappers lifted from its body, is read for the last time.
+    fn finalize_body(&mut self, func: &mut hir::Function, mut fcx: FnCtx, names: &[String]) {
+        fcx.icx.settle_never();
+        self.finalize_function(func, &fcx.icx);
+        self.note_local_types(&func.locals, names);
         let mut closures = std::mem::take(&mut fcx.pending_closures);
         for c in &mut closures {
             self.finalize_function(c, &fcx.icx);
-            self.note_local_types(&c.locals, &names);
+            self.note_local_types(&c.locals, names);
         }
         self.extra_functions.append(&mut closures);
-        Some(func)
     }
 
     /// Allocate a fresh synthetic `DefId` for a closure/wrapper function.
@@ -3605,6 +3615,7 @@ impl<'a> Checker<'a> {
             // has no `is_async` field), so `.await` is always illegal in one.
             in_async: false,
             pending_closures: Vec::new(),
+            never_returning: Vec::new(),
             entry: false,
             in_const: true,
         };
@@ -3628,21 +3639,14 @@ impl<'a> Checker<'a> {
             takes_env: false,
             capture_count: 0,
             params: 0,
-            locals: fcx.locals,
+            locals: std::mem::take(&mut fcx.locals),
             ret_ty: sig.ret,
             is_async: false,
             is_component: false,
             body: value,
             span: value_ast.span,
         };
-        self.finalize_function(&mut func, &fcx.icx);
-        self.note_local_types(&func.locals, &[]);
-        let mut closures = std::mem::take(&mut fcx.pending_closures);
-        for cl in &mut closures {
-            self.finalize_function(cl, &fcx.icx);
-            self.note_local_types(&cl.locals, &[]);
-        }
-        self.extra_functions.append(&mut closures);
+        self.finalize_body(&mut func, fcx, &[]);
         Some(func)
     }
 
@@ -3753,15 +3757,18 @@ impl<'a> Checker<'a> {
                     };
                     let mut value = self.check_expr(fcx, init);
                     self.judge_split(fcx, &value, next);
+                    let mut bound_ty = value.ty.clone();
                     if let Some(annot) = ty {
                         let annot_ty =
                             self.convert_ty(annot, &fcx.generics.clone(), &fcx.param_bounds);
                         // Normalization seam: a projection written in a `let`
                         // annotation. Needed twice over — for the unify just
-                        // below, and because `value.ty = annot_ty` *replaces* the
-                        // initializer's type with the annotation, so an
-                        // unnormalized projection would become the binding's type
-                        // and propagate to every later use of the local.
+                        // below, and because the annotation *replaces* the
+                        // initializer's type, so an unnormalized projection would
+                        // become the binding's type and propagate to every later
+                        // use of the local. An initializer that never returns
+                        // stays `Never`: there is no value of the annotation's
+                        // type to bind.
                         let annot_ty = self.normalize(&annot_ty, annot.span);
                         if !fcx.icx.unify(&value.ty, &annot_ty) {
                             self.error(
@@ -3774,7 +3781,10 @@ impl<'a> Checker<'a> {
                                 init.span,
                             );
                         }
-                        value.ty = annot_ty;
+                        if !matches!(fcx.icx.apply(&value.ty), Ty::Never) {
+                            value.ty = annot_ty.clone();
+                        }
+                        bound_ty = annot_ty;
                     }
                     let (name, pat_mut, name_span) = match &pattern.value {
                         ast::Pattern::Ident { is_mut, name } => {
@@ -3788,14 +3798,16 @@ impl<'a> Checker<'a> {
                             self.pats.mutable = *is_mut;
                             self.pats.let_head = Some(patterns::let_head(&pattern.value));
                             let errors = self.pattern_errors();
-                            let pat = self.check_whole_pattern(fcx, pattern, &value.ty);
+                            // As a `match`'s patterns see it (`check_match`).
+                            let matched_ty = fcx.icx.part(&bound_ty);
+                            let pat = self.check_whole_pattern(fcx, pattern, &matched_ty);
                             self.pats.mutable = false;
                             self.pats.let_head = None;
                             if self.pattern_errors() == errors {
                                 self.require_irrefutable(
                                     fcx,
                                     &pat,
-                                    &value.ty,
+                                    &bound_ty,
                                     pattern.span,
                                     "`let`",
                                 );
@@ -3807,11 +3819,14 @@ impl<'a> Checker<'a> {
                     let local = self.bind_local(
                         fcx,
                         name,
-                        value.ty.clone(),
+                        bound_ty,
                         *is_mut || pat_mut,
                         name_span,
                         Binding::Let,
                     );
+                    if !*is_mut && !pat_mut && never_returns(&value, fcx) {
+                        fcx.never_returning.push(local);
+                    }
                     stmts.push(hir::Expr {
                         kind: hir::ExprKind::Let {
                             local,
@@ -4013,7 +4028,7 @@ impl<'a> Checker<'a> {
                 // A tuple literal, an anonymous record (spec §4.1): its
                 // elements left to right, its type theirs.
                 let elems: Vec<hir::Expr> = items.iter().map(|e| self.check_expr(fcx, e)).collect();
-                let ty = Ty::Tuple(elems.iter().map(|e| e.ty.clone()).collect());
+                let ty = Ty::Tuple(elems.iter().map(|e| fcx.icx.part(&e.ty)).collect());
                 hir::Expr {
                     kind: hir::ExprKind::MakeTuple { elems },
                     ty,
@@ -4542,7 +4557,7 @@ impl<'a> Checker<'a> {
         let checked: Vec<hir::Expr> = args.iter().map(|a| self.check_expr(fcx, a)).collect();
         let ret = fcx.icx.fresh();
         let expected = Ty::Fn {
-            params: checked.iter().map(|a| a.ty.clone()).collect(),
+            params: checked.iter().map(|a| fcx.icx.part(&a.ty)).collect(),
             ret: Box::new(ret.clone()),
         };
         if !fcx.icx.unify(&callee_expr.ty, &expected) {
@@ -4560,7 +4575,7 @@ impl<'a> Checker<'a> {
         // local, use it directly; otherwise bind it to a fresh local first
         // (evaluated before the arguments, preserving left-to-right order).
         if let hir::ExprKind::Local(local) = callee_expr.kind {
-            return hir::Expr {
+            let call = hir::Expr {
                 kind: hir::ExprKind::Call {
                     func: hir::Callee::Local(local),
                     type_args: Vec::new(),
@@ -4569,6 +4584,20 @@ impl<'a> Checker<'a> {
                 ty: ret,
                 span,
             };
+            if !fcx.never_returning.contains(&local) {
+                return call;
+            }
+            // `{ die("no"); }`, typed `!`: the call keeps the closure's own
+            // type, which gives it its calling convention, and nothing here
+            // asks what that type is.
+            return hir::Expr {
+                kind: hir::ExprKind::Block {
+                    stmts: vec![call],
+                    trailing: None,
+                },
+                ty: Ty::Never,
+                span,
+            };
         }
         let callee_ty = callee_expr.ty.clone();
         let tmp =
@@ -4937,7 +4966,8 @@ impl<'a> Checker<'a> {
         let init_hir = self.check_expr(fcx, init);
         let len_hir = self.check_expr(fcx, len);
         self.expect_ty(fcx, &len_hir, &Ty::Int, "an array length");
-        let elem_ty = fcx.icx.apply(&init_hir.ty);
+        let elem_ty = fcx.icx.part(&init_hir.ty);
+        let elem_ty = fcx.icx.apply(&elem_ty);
         hir::Expr {
             kind: hir::ExprKind::ArrayRepeat {
                 init: Box::new(init_hir),
@@ -6119,9 +6149,16 @@ impl<'a> Checker<'a> {
             // paying a redundant call to avoid.
             let field_ty = self.instantiate(&field.ty, &type_args, &fcx.icx, span);
             if let Some(local) = provided.get(&field.name) {
+                // A value that never returns leaves its local with nothing
+                // in it, whatever the field's type: read as that type, it
+                // would be a value no backend can find.
+                let ty = match fcx.locals[local.0 as usize].ty {
+                    Ty::Never => Ty::Never,
+                    _ => field_ty,
+                };
                 ordered.push(hir::Expr {
                     kind: hir::ExprKind::Local(*local),
-                    ty: field_ty,
+                    ty,
                     span,
                 });
             } else if let Some(base_local) = base_local {
@@ -7849,6 +7886,10 @@ impl<'a> Checker<'a> {
         span: Span,
     ) -> hir::Expr {
         let scrut = self.check_expr(fcx, scrutinee);
+        // `Never` takes any pattern and gives what it binds no type: read as
+        // the error type, that then bound a variable whose value came later
+        // (6.7c0, ADR 0073). So the arms see a variable that `Never` met.
+        let matched_ty = fcx.icx.part(&scrut.ty);
         let result_ty = fcx.icx.fresh();
         let mut hir_arms = Vec::new();
         // Normalized (pattern, has-guard, its pattern's span, the whole arm's
@@ -7860,12 +7901,14 @@ impl<'a> Checker<'a> {
         // would report the arms after it unreachable, a second diagnostic
         // for one mistake, so the analysis is skipped.
         let mut bad_pattern = false;
+        let mut diverges = true;
+        let mut some_diverge = false;
 
         for arm in arms {
             let guarded = arm.guard.is_some();
             fcx.scopes.push(FxHashMap::default());
             let errors = self.pattern_errors();
-            let pattern = self.check_whole_pattern(fcx, &arm.pattern, &scrut.ty);
+            let pattern = self.check_whole_pattern(fcx, &arm.pattern, &matched_ty);
             bad_pattern |= self.pattern_errors() > errors;
             let upat = to_useful_pat(&pattern);
             let mut or_spans = Vec::new();
@@ -7879,12 +7922,13 @@ impl<'a> Checker<'a> {
             });
             let body = self.check_expr(fcx, &arm.body);
             fcx.scopes.pop();
-            // A diverging arm (`Never`) imposes no constraint on the result
-            // type; only unify arms that actually produce a value, so a
-            // `break`/`return`/`continue` arm does not pin the match to
-            // `Never`.
-            if !matches!(fcx.icx.apply(&body.ty), Ty::Never) && !fcx.icx.unify(&body.ty, &result_ty)
-            {
+            // A diverging arm (`Never`) says nothing of the result type; any
+            // other gives the match a value, whether its type is known here
+            // or not.
+            let never = matches!(fcx.icx.apply(&body.ty), Ty::Never);
+            diverges &= never;
+            some_diverge |= never;
+            if !never && !fcx.icx.unify(&body.ty, &result_ty) {
                 self.error(
                     "E0010",
                     format!(
@@ -7910,17 +7954,21 @@ impl<'a> Checker<'a> {
             });
         }
 
+        // `Never` meets the result once every arm has said its type, so that
+        // the arms' order tells nothing: only a result no arm gave a type may
+        // fall to `Never`, and `Map::new()`'s parts, say, stay to be known.
+        if some_diverge {
+            fcx.icx.unify(&result_ty, &Ty::Never);
+        }
+
         if !bad_pattern {
             self.check_match_usefulness(fcx, &scrut, &arm_pats, span);
         }
 
-        // If every arm diverged the result was never constrained; it is then
-        // itself `Never`.
-        let result_ty = if matches!(fcx.icx.apply(&result_ty), Ty::Var(_)) {
-            Ty::Never
-        } else {
-            result_ty
-        };
+        // `Never` is the match's type only when every arm diverges. A result
+        // that is still a variable is a value whose type comes later: read as
+        // `Never`, it was a value MIR left out (6.7c0, ADR 0073).
+        let result_ty = if diverges { Ty::Never } else { result_ty };
         hir::Expr {
             kind: hir::ExprKind::Match {
                 scrutinee: Box::new(scrut),
@@ -8831,6 +8879,31 @@ fn collect_captures(expr: &hir::Expr, snapshot: u32, out: &mut Vec<LocalId>) {
     }
 }
 
+/// Whether `value` is a closure literal, just checked, that never returns:
+/// nothing gave it a return type (one written on it or on its `let`, or the
+/// `()` of a bare `return`), its body is `Never`, and no `return` in it has
+/// a value to give.
+fn never_returns(value: &hir::Expr, fcx: &FnCtx) -> bool {
+    fn diverges(e: &hir::Expr, fcx: &FnCtx) -> bool {
+        matches!(fcx.icx.apply(&e.ty), Ty::Never)
+    }
+    fn returns(e: &hir::Expr, fcx: &FnCtx) -> bool {
+        match &e.kind {
+            hir::ExprKind::Return(Some(v)) if !diverges(v, fcx) => true,
+            _ => child_exprs(e).into_iter().any(|c| returns(c, fcx)),
+        }
+    }
+    let hir::ExprKind::MakeClosure { func, .. } = &value.kind else {
+        return false;
+    };
+    let mut lifted = fcx.pending_closures.iter().rev();
+    lifted.find(|c| c.def_id == *func).is_some_and(|c| {
+        matches!(fcx.icx.apply(&c.ret_ty), Ty::Var(_))
+            && diverges(&c.body, fcx)
+            && !returns(&c.body, fcx)
+    })
+}
+
 /// Rewrite every local id in a lifted closure body through `map`.
 fn remap_locals(expr: &mut hir::Expr, map: &FxHashMap<u32, u32>) {
     use hir::ExprKind as K;
@@ -15317,6 +15390,7 @@ mod tests {
             loop_depth: 0,
             in_async: false,
             pending_closures: Vec::new(),
+            never_returning: Vec::new(),
             entry: false,
             in_const: false,
         };
@@ -15405,6 +15479,7 @@ mod tests {
             loop_depth: 0,
             in_async: false,
             pending_closures: Vec::new(),
+            never_returning: Vec::new(),
             entry: false,
             in_const: false,
         };
diff --git a/crates/nova-typeck/src/infer.rs b/crates/nova-typeck/src/infer.rs
index 19ac8ecc..5cc1a215 100644
--- a/crates/nova-typeck/src/infer.rs
+++ b/crates/nova-typeck/src/infer.rs
@@ -9,6 +9,9 @@ use nova_hir::Ty;
 #[derive(Debug, Default)]
 pub struct InferCtx {
     vars: Vec<Option<Ty>>,
+    /// The variables `Never` met while they were unsolved, which
+    /// [`InferCtx::settle_never`] reads.
+    met_never: Vec<u32>,
 }
 
 impl InferCtx {
@@ -81,10 +84,22 @@ impl InferCtx {
     ///
     /// `Never` unifies with anything (it is the bottom type), and `Error`
     /// unifies with anything to suppress cascading diagnostics.
+    ///
+    /// **`Never` binds no variable** (6.7c0, ADR 0073). What never returns
+    /// says nothing of the type of the place it stands in: bound to it, `o`
+    /// in `o = Some(panic("x"))` was an `Option<!>` that took `Some(5)` too,
+    /// and whatever read the 5 was compiled as code that is never reached.
+    /// The variable is remembered instead, for [`InferCtx::settle_never`].
+    /// So no variable ever holds `Never`, and no type built here may hold it
+    /// inside: see [`InferCtx::part`].
     pub fn unify(&mut self, a: &Ty, b: &Ty) -> bool {
         let a = self.shallow_resolve(a);
         let b = self.shallow_resolve(b);
         match (&a, &b) {
+            (Ty::Var(v), Ty::Never) | (Ty::Never, Ty::Var(v)) => {
+                self.met_never.push(*v);
+                true
+            }
             (Ty::Var(v), _) => {
                 if let Ty::Var(w) = b {
                     if *v == w {
@@ -176,6 +191,39 @@ impl InferCtx {
             _ => false,
         }
     }
+
+    /// `ty`, an expression's type, as a part of a larger one: an element's of
+    /// a tuple or an array, or a parameter's of a function. `Never` there is
+    /// a fresh variable that `Never` met, so that `(panic("x"), 1)` is a
+    /// `(?0, Int)` that a later `(7, 8)` makes a `(Int, Int)`: `unify`
+    /// passes over a `Never` inside a type, and the type would keep it.
+    pub fn part(&mut self, ty: &Ty) -> Ty {
+        if self.shallow_resolve(ty) != Ty::Never {
+            return ty.clone();
+        }
+        let var = self.fresh();
+        self.unify(&var, &Ty::Never);
+        var
+    }
+
+    /// Bind each variable that is still unsolved, and that `Never` met, to
+    /// `Never`: once a function, after all of its unification and before its
+    /// types are read for the last time. A variable `Never` met and that was
+    /// then bound to another unsolved one settles that one, so the memory
+    /// needs no care when two variables become one; and one bound to a type,
+    /// as a pattern's `Some(w)` makes it an `Option<?1>`, settles what is
+    /// unsolved in that.
+    ///
+    /// No value ever came to such a variable's type, or the value's own type
+    /// would have solved it, so an expression of that type cannot return.
+    pub fn settle_never(&mut self) {
+        let met = std::mem::take(&mut self.met_never);
+        for v in 0..self.vars.len() as u32 {
+            if self.vars[v as usize].is_none() && met.iter().any(|m| self.occurs(v, &Ty::Var(*m))) {
+                self.vars[v as usize] = Some(Ty::Never);
+            }
+        }
+    }
 }
 
 #[cfg(test)]
@@ -214,6 +262,90 @@ mod tests {
         assert!(cx.unify(&Ty::String, &Ty::Never));
     }
 
+    // `Never` binds nothing, on either side: the value that comes next does.
+    #[test]
+    fn never_leaves_a_variable_to_the_next_value() {
+        let mut cx = InferCtx::default();
+        let (v, w) = (cx.fresh(), cx.fresh());
+        assert!(cx.unify(&v, &Ty::Never));
+        assert!(cx.unify(&Ty::Never, &w));
+        assert_eq!(cx.apply(&v), v);
+        assert!(cx.unify(&v, &Ty::Int));
+        assert!(cx.unify(&Ty::String, &w));
+        cx.settle_never();
+        assert_eq!(cx.apply(&v), Ty::Int);
+        assert_eq!(cx.apply(&w), Ty::String);
+    }
+
+    // One that nothing else solves is `Never` once settled, whichever of two
+    // variables made one met it, and whether before or after; one that never
+    // met it stays unsolved.
+    #[test]
+    fn a_variable_only_never_met_settles_to_never() {
+        for (first, swap, late) in [
+            (true, false, false),
+            (true, true, false),
+            (false, false, false),
+            (false, true, false),
+            (true, false, true),
+            (false, false, true),
+        ] {
+            let mut cx = InferCtx::default();
+            let (v, w, other) = (cx.fresh(), cx.fresh(), cx.fresh());
+            let met = if first { &v } else { &w };
+            if !late {
+                assert!(cx.unify(met, &Ty::Never));
+            }
+            assert!(if swap {
+                cx.unify(&w, &v)
+            } else {
+                cx.unify(&v, &w)
+            });
+            if late {
+                assert!(cx.unify(met, &Ty::Never));
+            }
+            cx.settle_never();
+            assert_eq!(cx.apply(&v), Ty::Never, "{first} {swap} {late}");
+            assert_eq!(cx.apply(&w), Ty::Never, "{first} {swap} {late}");
+            assert_eq!(cx.apply(&other), other);
+        }
+    }
+
+    // A part of a larger type that never returns is a variable, solved by
+    // the part that stands in its place later; any other part is itself.
+    #[test]
+    fn never_as_a_part_is_a_variable() {
+        let mut cx = InferCtx::default();
+        let known = cx.fresh();
+        assert!(cx.unify(&known, &Ty::Bool));
+        assert_eq!(cx.part(&Ty::Int), Ty::Int);
+        assert_eq!(cx.part(&known), known);
+        let pair = Ty::Tuple(vec![cx.part(&Ty::Never), cx.part(&Ty::Never)]);
+        assert!(cx.unify(&pair, &Ty::Tuple(vec![Ty::Int, Ty::Never])));
+        cx.settle_never();
+        assert_eq!(cx.apply(&pair), Ty::Tuple(vec![Ty::Int, Ty::Never]));
+    }
+
+    // So is each unsolved part of what one it met was solved to; a part that
+    // was solved keeps its type, and what is no part of it is left.
+    #[test]
+    fn settling_reaches_the_parts_of_what_never_met() {
+        let mut cx = InferCtx::default();
+        let (v, a, b, other) = (cx.fresh(), cx.fresh(), cx.fresh(), cx.fresh());
+        assert!(cx.unify(&v, &Ty::Never));
+        let f = Ty::Fn {
+            params: vec![a.clone(), Ty::Array(Box::new(b.clone()))],
+            ret: Box::new(Ty::Tuple(vec![Ty::Int, a.clone()])),
+        };
+        assert!(cx.unify(&v, &f));
+        assert!(cx.unify(&b, &Ty::Bool));
+        cx.settle_never();
+        assert_eq!(cx.apply(&a), Ty::Never);
+        assert_eq!(cx.apply(&b), Ty::Bool);
+        assert_eq!(cx.apply(&other), other);
+        assert!(!cx.apply(&v).has_vars());
+    }
+
     #[test]
     fn fn_types_unify_structurally() {
         let mut cx = InferCtx::default();
diff --git a/selfhost/src/infer.nova b/selfhost/src/infer.nova
index ede72e0c..e17e6011 100644
--- a/selfhost/src/infer.nova
+++ b/selfhost/src/infer.nova
@@ -13,11 +13,12 @@
 import hir
 
 /// A function body's inference variables and their solutions
-/// (`InferCtx`): `vars[v]` is what `?v` is bound to, or `None`.
-pub record InferCtx { pub vars: Vec<Option<Ty>> }
+/// (`InferCtx`): `vars[v]` is what `?v` is bound to, or `None`, and
+/// `met_never` the variables `!` met while they were unsolved.
+pub record InferCtx { pub vars: Vec<Option<Ty>>, met_never: Vec<Int> }
 
 /// No variable yet (`InferCtx::default`).
-pub fn new_infer() -> InferCtx { InferCtx { vars: Vec::new() } }
+pub fn new_infer() -> InferCtx { InferCtx { vars: Vec::new(), met_never: Vec::new() } }
 
 impl InferCtx {
     /// A new unsolved variable (`fresh`).
@@ -91,11 +92,21 @@ impl InferCtx {
 
     /// Unify `a` and `b`, binding variables; `false` on a mismatch, which
     /// the caller reports (`unify`). `!` and the error type unify with
-    /// anything; a projection only with the same projection.
+    /// anything; a projection only with the same projection. `!` binds no
+    /// variable, since what never returns says nothing of the type of the
+    /// place it stands in: the variable is remembered for `settle_never`.
     pub fn unify(mut self, a: Ty, b: Ty) -> Bool {
         let a = self.shallow_resolve(a)
         let b = self.shallow_resolve(b)
         match (a, b) {
+            (TyVar(v), TyNever) => {
+                self.met_never.push(v)
+                true
+            }
+            (TyNever, TyVar(v)) => {
+                self.met_never.push(v)
+                true
+            }
             (TyVar(v), _) => {
                 match b {
                     TyVar(w) => if v == w { return true }
@@ -149,4 +160,34 @@ impl InferCtx {
         }
         true
     }
+
+    /// `ty`, an expression's type, as a part of a larger one: `!` there is a
+    /// fresh variable that `!` met, since `unify` passes over a `!` inside a
+    /// type and the type would keep it (`part`).
+    pub fn part(mut self, ty: Ty) -> Ty {
+        match self.shallow_resolve(ty) {
+            TyNever => {
+                let v = self.fresh()
+                let _ = self.unify(v, TyNever)
+                v
+            }
+            _ => ty
+        }
+    }
+
+    /// Each variable still unsolved that `!` met, or that stands in what one
+    /// it met was bound to, becomes `!`: once a function, after all of its
+    /// unification and before its types are read for the last time
+    /// (`settle_never`). No value ever came to such a variable's type, so an
+    /// expression of that type cannot return.
+    pub fn settle_never(mut self) {
+        let mut met: Vec<Ty> = Vec::new()
+        for v in self.met_never.iter() { met.push(TyVar(v)) }
+        for v in 0..self.vars.len() {
+            if self.vars.at(v).is_none() && self.occurs_any(v, met) {
+                self.vars.set(v, Some(TyNever))
+            }
+        }
+        self.met_never = Vec::new()
+    }
 }
diff --git a/selfhost/src/typeck_body.nova b/selfhost/src/typeck_body.nova
index 791c9486..552414e9 100644
--- a/selfhost/src/typeck_body.nova
+++ b/selfhost/src/typeck_body.nova
@@ -42,7 +42,8 @@ import typeck_ty
 /// variables, its locals, its scopes of names, its generic parameters and
 /// their bounds, the type its `return`s must have, how many loops enclose
 /// the expression being checked, whether `.await` is allowed, the closures
-/// lifted from it so far, whether it is `main`'s or a test's, and whether
+/// lifted from it so far, the locals an immutable `let` bound to a closure
+/// that never returns, whether it is `main`'s or a test's, and whether
 /// it is a constant's value.
 pub record FnCtx {
     pub icx: InferCtx,
@@ -54,6 +55,7 @@ pub record FnCtx {
     pub loop_depth: Int,
     pub in_async: Bool,
     pub pending_closures: Vec<HirFunction>,
+    pub never_returning: Vec<Int>,
     pub entry: Bool,
     pub in_const: Bool,
 }
@@ -79,6 +81,7 @@ pub fn new_fn_ctx(
         loop_depth: 0,
         in_async: in_async,
         pending_closures: Vec::new(),
+        never_returning: Vec::new(),
         entry: entry,
         in_const: in_const,
     }
@@ -321,14 +324,20 @@ impl Checker {
             body: body,
             span: FileSpan { file: self.cur_file, span: f.name.span },
         }
+        self.finalize_body(func, fcx)
+        Some(func)
+    }
+
+    // The end of `func`'s inference: the variables only `!` met become `!`,
+    // then every type of the function, and of the closures and wrappers
+    // lifted from its body, is read for the last time (`finalize_body`).
+    fn finalize_body(mut self, func: HirFunction, mut fcx: FnCtx) {
+        fcx.icx.settle_never()
         self.finalize_function(func, fcx.icx)
-        // The closures and wrappers lifted from this body, finalized with
-        // its inference context.
         for c in fcx.pending_closures.iter() {
             self.finalize_function(c, fcx.icx)
             self.extra_functions.push(c)
         }
-        Some(func)
     }
 
     /// A new id for a closure or a wrapper, past every definition
@@ -378,11 +387,7 @@ impl Checker {
             body: value,
             span: FileSpan { file: self.cur_file, span: c.value.span },
         }
-        self.finalize_function(func, fcx.icx)
-        for cl in fcx.pending_closures.iter() {
-            self.finalize_function(cl, fcx.icx)
-            self.extra_functions.push(cl)
-        }
+        self.finalize_body(func, fcx)
         Some(func)
     }
 
@@ -457,11 +462,13 @@ impl Checker {
                     }
                     let mut value = self.check_expr(fcx, init)
                     self.judge_split(fcx, value, next)
+                    let mut bound_ty = value.ty
                     match annotation {
                         Some(annot) => {
                             let annot_ty = self.convert_ty(annot, fcx.generics, fcx.param_bounds)
                             // Normalization seam: the annotation replaces
-                            // the value's type.
+                            // the value's type, but for one that never
+                            // returns, which has no value to bind.
                             let annot_ty = self.normalize(annot_ty, self.cur_file, annot.span)
                             if !fcx.icx.unify(value.ty, annot_ty) {
                                 self.error(
@@ -470,7 +477,11 @@ impl Checker {
                                     init.span,
                                 )
                             }
-                            value.ty = annot_ty
+                            match fcx.icx.apply(value.ty) {
+                                TyNever => ()
+                                _ => value.ty = annot_ty
+                            }
+                            bound_ty = annot_ty
                         }
                         None => ()
                     }
@@ -484,11 +495,13 @@ impl Checker {
                             self.pats.mutable = is_mut
                             self.pats.let_head = Some(let_head(pattern.value))
                             let errors = self.pattern_errors()
-                            let pat = self.check_whole_pattern(fcx, pattern, value.ty)
+                            // As a `match`'s patterns see it (`check_match`).
+                            let matched_ty = fcx.icx.part(bound_ty)
+                            let pat = self.check_whole_pattern(fcx, pattern, matched_ty)
                             self.pats.mutable = false
                             self.pats.let_head = None
                             if self.pattern_errors() == errors {
-                                self.require_irrefutable(fcx, pat, value.ty, pattern.span, "`let`")
+                                self.require_irrefutable(fcx, pat, bound_ty, pattern.span, "`let`")
                             }
                             stmts.push(let_pattern(pat, value, stmt.span))
                             continue
@@ -497,11 +510,14 @@ impl Checker {
                     let local = self.bind_local(
                         fcx,
                         name,
-                        value.ty,
+                        bound_ty,
                         is_mut || pat_mut,
                         name_span,
                         BindingLet,
                     )
+                    if !is_mut && !pat_mut && never_returns(value, fcx) {
+                        fcx.never_returning.push(local)
+                    }
                     stmts.push(HirExpr { kind: EkLet(local, value), ty: TyUnit, span: stmt.span })
                 }
                 StmtExpr(e) => {
@@ -675,6 +691,44 @@ pub fn body_result_span(body: Spanned<Block>) -> Span {
     }
 }
 
+// Whether `value` is a closure literal, just checked, that never returns:
+// nothing gave it a return type (one written on it or on its `let`, or the
+// `()` of a bare `return`), its body is `!`, and no `return` in it has a
+// value to give (`never_returns`).
+fn never_returns(value: HirExpr, fcx: FnCtx) -> Bool {
+    match value.kind {
+        EkMakeClosure(func, _, _) => {
+            for c in fcx.pending_closures.iter() {
+                if c.def_id == func {
+                    let untyped = match fcx.icx.apply(c.ret_ty) {
+                        TyVar(_) => true
+                        _ => false
+                    }
+                    return untyped && is_never(c.body, fcx) && !returns(c.body, fcx)
+                }
+            }
+            false
+        }
+        _ => false
+    }
+}
+
+fn is_never(e: HirExpr, fcx: FnCtx) -> Bool {
+    match fcx.icx.apply(e.ty) {
+        TyNever => true
+        _ => false
+    }
+}
+
+fn returns(e: HirExpr, fcx: FnCtx) -> Bool {
+    match e.kind {
+        EkReturn(Some(v)) => if !is_never(v, fcx) { return true }
+        _ => ()
+    }
+    for c in child_exprs(e).iter() { if returns(c, fcx) { return true } }
+    false
+}
+
 /// `expr` with the substitution applied to every type it holds, each place
 /// whose type still holds a variable added to `residual`
 /// (`finalize_expr`).
diff --git a/selfhost/src/typeck_body_tests.nova b/selfhost/src/typeck_body_tests.nova
index cf6ffda7..ccc3e4a9 100644
--- a/selfhost/src/typeck_body_tests.nova
+++ b/selfhost/src/typeck_body_tests.nova
@@ -54,6 +54,79 @@ fn never_unifies_with_anything() {
     assert(cx.unify(TyString, TyNever), "it unifies")
 }
 
+// `!` binds nothing, on either side: the value that comes next does.
+@test
+fn never_leaves_a_variable_to_the_next_value() {
+    let mut cx = new_infer()
+    let v = cx.fresh()
+    let w = cx.fresh()
+    assert(cx.unify(v, TyNever), "it unifies")
+    assert(cx.unify(TyNever, w), "it unifies")
+    assert(ty_eq(cx.apply(v), v), "it is not bound")
+    assert(cx.unify(v, TyInt), "it unifies")
+    assert(cx.unify(TyString, w), "it unifies")
+    cx.settle_never()
+    assert(ty_eq(cx.apply(v), TyInt), "the value's type")
+    assert(ty_eq(cx.apply(w), TyString), "the value's type")
+}
+
+// One that nothing else solves is `!` once settled, whichever of two
+// variables made one met it, and whether before or after; one that never met
+// it stays unsolved.
+@test
+fn a_variable_only_never_met_settles_to_never() {
+    for i in 0..8 {
+        let mut cx = new_infer()
+        let v = cx.fresh()
+        let w = cx.fresh()
+        let other = cx.fresh()
+        let met = if i % 2 == 0 { v } else { w }
+        let late = i >= 4
+        if !late { assert(cx.unify(met, TyNever), "it unifies") }
+        let one = if i / 2 % 2 == 0 { cx.unify(v, w) } else { cx.unify(w, v) }
+        assert(one, "it unifies")
+        if late { assert(cx.unify(met, TyNever), "it unifies") }
+        cx.settle_never()
+        assert(ty_eq(cx.apply(v), TyNever), "${i}: the first")
+        assert(ty_eq(cx.apply(w), TyNever), "${i}: the second")
+        assert(ty_eq(cx.apply(other), other), "${i}: the other")
+    }
+}
+
+// A part of a larger type that never returns is a variable, solved by the
+// part that stands in its place later; any other part is itself.
+@test
+fn never_as_a_part_is_a_variable() {
+    let mut cx = new_infer()
+    assert(ty_eq(cx.part(TyInt), TyInt), "itself")
+    let a = cx.part(TyNever)
+    let b = cx.part(TyNever)
+    let pair = TyTuple(tys([a, b]))
+    assert(cx.unify(pair, TyTuple(tys([TyInt, TyNever]))), "it unifies")
+    cx.settle_never()
+    assert(ty_eq(cx.apply(pair), TyTuple(tys([TyInt, TyNever]))), "each its own")
+}
+
+// So is each unsolved part of what one it met was solved to; a part that was
+// solved keeps its type, and what is no part of it is left.
+@test
+fn settling_reaches_the_parts_of_what_never_met() {
+    let mut cx = new_infer()
+    let v = cx.fresh()
+    let a = cx.fresh()
+    let b = cx.fresh()
+    let other = cx.fresh()
+    assert(cx.unify(v, TyNever), "it unifies")
+    let f = TyFn(tys([a, TyArray(b)]), TyTuple(tys([TyInt, a])))
+    assert(cx.unify(v, f), "it unifies")
+    assert(cx.unify(b, TyBool), "it unifies")
+    cx.settle_never()
+    assert(ty_eq(cx.apply(a), TyNever), "a part nothing solved")
+    assert(ty_eq(cx.apply(b), TyBool), "a part a value solved")
+    assert(ty_eq(cx.apply(other), other), "no part of it")
+    assert(!has_vars(cx.apply(v)), "none is left")
+}
+
 @test
 fn fn_types_unify_structurally() {
     let mut cx = new_infer()
diff --git a/selfhost/src/typeck_call.nova b/selfhost/src/typeck_call.nova
index 9b23d9c7..e330a5b7 100644
--- a/selfhost/src/typeck_call.nova
+++ b/selfhost/src/typeck_call.nova
@@ -150,7 +150,7 @@ impl Checker {
         let checked = self.check_args(fcx, args)
         let ret = fcx.icx.fresh()
         let mut params: Vec<Ty> = Vec::new()
-        for a in checked.iter() { params.push(a.ty) }
+        for a in checked.iter() { params.push(fcx.icx.part(a.ty)) }
         let expected = TyFn(params, ret)
         if !fcx.icx.unify(callee_expr.ty, expected) {
             self.error(
@@ -163,10 +163,18 @@ impl Checker {
         // Through a local, or a new one bound to the callee first, which is
         // evaluated before the arguments.
         match callee_expr.kind {
-            EkLocal(local) => return HirExpr {
-                kind: EkCall(CalleeLocal(local), Vec::new(), checked),
-                ty: ret,
-                span: span,
+            EkLocal(local) => {
+                let call = HirExpr {
+                    kind: EkCall(CalleeLocal(local), Vec::new(), checked),
+                    ty: ret,
+                    span: span,
+                }
+                if !int_in(fcx.never_returning, local) { return call }
+                // `{ die("no"); }`, typed `!`: the call keeps the closure's
+                // own type, and nothing here asks what that is.
+                let mut stmts: Vec<HirExpr> = Vec::new()
+                stmts.push(call)
+                return HirExpr { kind: EkBlock(stmts, None), ty: TyNever, span: span }
             }
             _ => ()
         }
diff --git a/selfhost/src/typeck_expr.nova b/selfhost/src/typeck_expr.nova
index 6cded207..ec90fcaa 100644
--- a/selfhost/src/typeck_expr.nova
+++ b/selfhost/src/typeck_expr.nova
@@ -82,7 +82,7 @@ impl Checker {
                 let mut elems: Vec<HirExpr> = Vec::new()
                 for e in items.iter() { elems.push(self.check_expr(fcx, e)) }
                 let mut tys: Vec<Ty> = Vec::new()
-                for e in elems.iter() { tys.push(e.ty) }
+                for e in elems.iter() { tys.push(fcx.icx.part(e.ty)) }
                 HirExpr { kind: EkMakeTuple(elems), ty: TyTuple(tys), span: span }
             }
             ExprFor(pattern, iter, body) => self.check_for(fcx, pattern, iter, body, span)
@@ -576,7 +576,7 @@ impl Checker {
         let init_hir = self.check_expr(fcx, init)
         let len_hir = self.check_expr(fcx, len)
         self.expect_ty(fcx, len_hir, TyInt, "an array length")
-        let elem_ty = fcx.icx.apply(init_hir.ty)
+        let elem_ty = fcx.icx.apply(fcx.icx.part(init_hir.ty))
         HirExpr { kind: EkArrayRepeat(init_hir, len_hir), ty: TyArray(elem_ty), span: span }
     }
 
diff --git a/selfhost/src/typeck_method.nova b/selfhost/src/typeck_method.nova
index 4c3a9f38..256184c7 100644
--- a/selfhost/src/typeck_method.nova
+++ b/selfhost/src/typeck_method.nova
@@ -168,9 +168,15 @@ impl Checker {
             // The same seam, defence in depth (S0's comment).
             let field_ty = self.instantiate(field.ty, type_args, fcx.icx, span)
             match provided.get(field.name) {
-                Some(local) => ordered.push(
-                    HirExpr { kind: EkLocal(local), ty: field_ty, span: span },
-                )
+                Some(local) => {
+                    // A value that never returns leaves its local with
+                    // nothing in it, whatever the field's type.
+                    let ty = match fcx.locals.at(local).ty {
+                        TyNever => TyNever
+                        _ => field_ty
+                    }
+                    ordered.push(HirExpr { kind: EkLocal(local), ty: ty, span: span })
+                }
                 None => {
                     if base_local >= 0 {
                         let target = HirExpr {
diff --git a/selfhost/src/typeck_pattern.nova b/selfhost/src/typeck_pattern.nova
index 5bfbb3c0..249e66a3 100644
--- a/selfhost/src/typeck_pattern.nova
+++ b/selfhost/src/typeck_pattern.nova
@@ -83,6 +83,9 @@ impl Checker {
         span: Span,
     ) -> HirExpr {
         let scrut = self.check_expr(fcx, scrutinee)
+        // `!` takes any pattern and gives what it binds no type, so the arms
+        // see a variable that `!` met.
+        let matched_ty = fcx.icx.part(scrut.ty)
         let result_ty = fcx.icx.fresh()
         let mut hir_arms: Vec<HirArm> = Vec::new()
         // Each arm's normalized pattern, for the exhaustiveness and
@@ -92,11 +95,13 @@ impl Checker {
         // would report the arms after it unreachable, so the analysis is
         // skipped.
         let mut bad_pattern = false
+        let mut diverges = true
+        let mut some_diverge = false
         for arm in arms.iter() {
             let guarded = arm.guard.is_some()
             fcx.scopes.push(Map::new())
             let errors = self.pattern_errors()
-            let pattern = self.check_whole_pattern(fcx, arm.pattern, scrut.ty)
+            let pattern = self.check_whole_pattern(fcx, arm.pattern, matched_ty)
             if self.pattern_errors() > errors { bad_pattern = true }
             let upat = to_useful_pat(pattern)
             let mut or_spans: Vec<Vec<Span>> = Vec::new()
@@ -112,12 +117,14 @@ impl Checker {
             }
             let body = self.check_expr(fcx, arm.body)
             let _ = fcx.scopes.pop()
-            // A diverging arm imposes no constraint on the result type.
-            let diverges = match fcx.icx.apply(body.ty) {
+            // A diverging arm says nothing of the result type; any other
+            // gives the match a value, whether its type is known here or not.
+            let never = match fcx.icx.apply(body.ty) {
                 TyNever => true
                 _ => false
             }
-            if !diverges && !fcx.icx.unify(body.ty, result_ty) {
+            if never { some_diverge = true } else { diverges = false }
+            if !never && !fcx.icx.unify(body.ty, result_ty) {
                 self.error(
                     "E0010",
                     "match arms have incompatible types: expected `${self.show(result_ty, fcx)}`, found `${self.show(body.ty, fcx)}`",
@@ -137,13 +144,14 @@ impl Checker {
                 HirArm { pattern: pattern, guard: guard, body: body, span: arm.pattern.span },
             )
         }
+        // `!` meets the result once every arm has said its type, so that the
+        // arms' order tells nothing: only a result no arm gave a type may
+        // fall to `!`.
+        if some_diverge { let _ = fcx.icx.unify(result_ty, TyNever) }
         if !bad_pattern { self.check_match_usefulness(fcx, scrut, arm_pats, span) }
-        // If every arm diverged the result was never constrained; it is then
-        // itself `Never`.
-        let ty = match fcx.icx.apply(result_ty) {
-            TyVar(_) => TyNever
-            _ => result_ty
-        }
+        // `!` only when every arm diverges: a result that is still a variable
+        // is a value whose type comes later.
+        let ty = if diverges { TyNever } else { result_ty }
         HirExpr { kind: EkMatch(scrut, hir_arms), ty: ty, span: span }
     }
 
````

- [ ] **Step 4: Their greens.** Step 2's three calls, with the tags
  `t10-green`, `t10-green-sh` and `t10` and the figures `"38 0 0 25"`, `"2 0 0
  1"` and `"155 0"`: four more of `infer::tests` and four more of N's own came
  with the code. Expected: no name, each `ok`.
- [ ] **Step 5: The close:** `checks t10`; `S3 t10 "3109 1 9 121"`; `SH3
  t10`; then

  ```sh
  commit t10 "fix: a value whose type is not yet known is a value" && same eff8797d
  ```

  Expected: each `ok`; ` 21 files changed, 1843 insertions(+), 89
  deletions(-)`; nothing more. The replay printed each line as here,
  `6d85e301`: the builds 28 s and 25 s, `checks` 16 s, `S3` 6m57, `SH3` 4m26.

### Task 11: guarded arms alone cover no value (E0020)

**Files:** `t11-tests` (4 files, +129): two new cases,
`cases/check/guarded_arms_alone_cover_nothing.nova` and
`one_arm_without_a_guard_covers_a_type_not_known.nova`, two units in
`crates/nova-typeck/src/check/pattern_tests.rs`, and one of N's own in
`selfhost/src/typeck_pattern_tests.nova`. `t11-code` (3 files, +43 -18):
`check_match_usefulness` in `crates/nova-typeck/src/check.rs` and
`selfhost/src/typeck_pattern.nova`, for a value whose type is a type
parameter or is not yet known, and the page `docs/errors/E0020.md`. The
user's word of 2026-12-28 (decision 5).

- [ ] **Step 1: The tests.** `patch_block t11-tests`, then `build t11-red`.
  Expected: two ` M` and two `??`; `exit 0, 0 warnings`.

<!-- patch t11-tests -->
````diff
diff --git a/crates/nova-cli/tests/selfhost/cases/check/guarded_arms_alone_cover_nothing.nova b/crates/nova-cli/tests/selfhost/cases/check/guarded_arms_alone_cover_nothing.nova
new file mode 100644
index 00000000..e0e9e221
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/check/guarded_arms_alone_cover_nothing.nova
@@ -0,0 +1,40 @@
+// A `match` whose arms all have guards covers no value, whatever its type:
+// one that is known, a parameter, a projection, or not known where the
+// `match` ends (6.7c0). Nothing else is said of such arms.
+
+trait Weighs { fn weight(self) -> Int }
+
+fn known(n: Int, c: Bool) -> Int { match n { w if c => w } }
+
+fn parameter<T>(x: T, c: Bool) -> Int { match x { w if c => 1, _ | _ if !c => 2 } }
+
+fn bounded<T: Weighs>(x: T) -> Int { match x { w if w.weight() > 1 => 1 } }
+
+fn projected<I: Iterator>(it: I, c: Bool) -> Int {
+    let mut it = it
+    match it.next() { Some(v) => match v { w if c => 1 }, None => 0 }
+}
+
+fn inside<T>(x: T, c: Bool) -> Int {
+    let a = match Some(x) { Some(w) if c => 1, None => 2 }
+    match (x, 1) { (w, _) if c => a }
+}
+
+fn not_known(c: Bool) -> Int {
+    let f = |v| match v { w if c => 1 }
+    let mut u = None
+    let n = match u.unwrap() { a | a if c => 1 }
+    u = Some("s")
+    let mut late = None
+    let m = match late.unwrap() { w if w > 1 => 1 }
+    late = Some(2)
+    let mut never = None
+    if c { never = Some(panic("x")) }
+    match never.unwrap() { w if c => 1 }
+    f(5) + n + m
+}
+
+// The pattern that is refused is the one mistake.
+fn refused<T>(x: T, c: Bool) -> Int { match x { w if c => 1, Some(_) if c => 2 } }
+
+fn main() {}
diff --git a/crates/nova-cli/tests/selfhost/cases/check/one_arm_without_a_guard_covers_a_type_not_known.nova b/crates/nova-cli/tests/selfhost/cases/check/one_arm_without_a_guard_covers_a_type_not_known.nova
new file mode 100644
index 00000000..011a8af2
--- /dev/null
+++ b/crates/nova-cli/tests/selfhost/cases/check/one_arm_without_a_guard_covers_a_type_not_known.nova
@@ -0,0 +1,22 @@
+// An arm without a guard covers a value whose type is a parameter or is not
+// known where the `match` ends, and its order says nothing new (6.7c0). What
+// never returns needs no arm.
+
+fn parameter<T>(x: T, c: Bool) -> Int { match x { w if c => 1, _ => 2 } }
+
+fn first<T>(x: T, c: Bool) -> Int { match x { _ | _ => 1, w if c => 2, _ => 3 } }
+
+fn not_known(c: Bool) -> Int {
+    let f = |v| match v { w if c => w, w => w }
+    let mut u = None
+    if c { u = Some(panic("x")) }
+    let n = match u { Some(v) => match v { a | a if c => 1, _ => 2 }, None => 3 }
+    u = Some("s")
+    f(5) + n
+}
+
+fn never(c: Bool) -> Int { match { return 1 } { w if c => 1 } }
+
+fn main() {
+    println("${parameter(1, false)} ${first("a", true)} ${not_known(false)} ${never(true)}")
+}
diff --git a/crates/nova-typeck/src/check/pattern_tests.rs b/crates/nova-typeck/src/check/pattern_tests.rs
index fd0d4ce9..a7637597 100644
--- a/crates/nova-typeck/src/check/pattern_tests.rs
+++ b/crates/nova-typeck/src/check/pattern_tests.rs
@@ -646,6 +646,47 @@ fn a_guarded_arm_covers_nothing() {
     assert!(d.message.contains("`Yes(_)`"), "{d:?}");
 }
 
+/// A value whose type is a parameter, or not known where the `match` ends,
+/// is not covered by guarded arms alone either: with every guard false the
+/// program had no arm to run, and died (6.7c0).
+#[test]
+fn guarded_arms_alone_cover_no_value_of_a_type_not_known() {
+    for body in [
+        "fn f<T>(x: T, c: Bool) -> Int { match x { w if c => 1 } }",
+        "fn f<T>(x: T, c: Bool) -> Int { match x { _ | _ if c => 1, w if !c => 2 } }",
+        "fn f(c: Bool) -> Int {\n    let g = |v| match v { w if c => 1 }\n    g(5)\n}",
+        "fn f(c: Bool) {\n    let mut u = No\n    match u { Yes(v) => match v { w if c => 1 }, No => 2 }\n    u = Yes(3)\n}",
+    ] {
+        let src = with_sums(body);
+        let d = only(&src, "E0020");
+        assert_eq!(
+            d.message, "non-exhaustive match: pattern `_` not covered",
+            "{body}"
+        );
+        assert_eq!(d.notes, ["add the missing arms or a `_ => ...` catch-all"]);
+        assert!(labelled(&src, &d).starts_with("match "), "{d:?}");
+        assert!(of(&src, Severity::Warning).is_empty(), "{body}");
+    }
+}
+
+/// One arm without a guard covers every such value, since a pattern that
+/// gave the value no type matches it whatever it is; and what never returns
+/// needs no arm.
+#[test]
+fn an_unguarded_arm_covers_every_value_of_a_type_not_known() {
+    for body in [
+        "fn f<T>(x: T, c: Bool) -> Int { match x { w if c => 1, _ => 2 } }",
+        "fn f<T>(x: T, c: Bool) -> Int { match x { a | a => 1, _ if c => 2 } }",
+        "fn f(c: Bool) -> Int {\n    let g = |v| match v { w if c => w, w => w }\n    g(5)\n}",
+        "fn f(c: Bool) -> Int { match { return 1 } { w if c => 1 } }",
+    ] {
+        clean(&with_sums(body));
+    }
+    // A pattern refused says no more than that, whichever arms are guarded.
+    let src = with_sums("fn f<T>(x: T, c: Bool) -> Int { match x { w if c => 1, Yes(_) => 2 } }");
+    only(&src, "E0010");
+}
+
 #[test]
 fn literals_and_ranges_need_a_catch_all() {
     let src = with_sums("fn f(c: Char) -> Int {\n    match c {\n        'a'..='z' => 1\n        'A'..='Z' => 2\n    }\n}");
diff --git a/selfhost/src/typeck_pattern_tests.nova b/selfhost/src/typeck_pattern_tests.nova
index aaf24d04..95beb64f 100644
--- a/selfhost/src/typeck_pattern_tests.nova
+++ b/selfhost/src/typeck_pattern_tests.nova
@@ -266,6 +266,32 @@ fn a_missing_nested_variant_is_the_witness() {
     assert(m == "", m)
 }
 
+// Nor do guarded arms alone cover a value whose type is a parameter, or is
+// not known where the `match` ends; one arm without a guard does.
+@test
+fn guarded_arms_alone_cover_no_value_of_a_type_not_known() {
+    let table = [
+        ("fn f<T>(x: T, c: Bool) -> Int { match x { w if c => 1 } }\n", "32..55"),
+        ("fn f<T>(x: T, c: Bool) -> Int { match x { _ | _ if c => 1, w if c => 2 } }\n", "32..72"),
+        ("fn f(c: Bool) -> Int { let g = |v| match v { w if c => 1 }\n g(5) }\n", "35..58"),
+    ]
+    let note = "  note: add the missing arms or a `_ => ...` catch-all"
+    for (source, place) in table {
+        let want = ["E0020 non-exhaustive match: pattern `_` not covered ${place} here", note]
+        let m = mismatch(check_bodies_of(source), want)
+        assert(m == "", source + m)
+    }
+    let covered = [
+        "fn f<T>(x: T, c: Bool) -> Int { match x { w if c => 1, _ => 2 } }\n",
+        "fn f(c: Bool) -> Int { let g = |v| match v { w if c => w, w => w }\n g(5) }\n",
+        "fn f(c: Bool) -> Int { match { return 1 } { w if c => 1 } }\n",
+    ]
+    for source in covered {
+        let m = mismatch(check_bodies_of(source), [""])
+        assert(m == "", source + m)
+    }
+}
+
 @test
 fn an_unreachable_arm_has_its_line_removed() {
     let c = check_bodies_of(
````

- [ ] **Step 2: Their reds.** Three calls:

  ```sh
  pick t11-red "3 1 0 22" --lib -- guarded_arm
  pick t11-red-sh "1 1 0 1" --test selfhost -- --exact the_hir_dumps_agree_on_the_cases_with_windows_line_endings the_selfhost_tests_pass
  ntests t11-red "155 1"
  ```

  Expected: each `ok`;
  `check::pattern_tests::guarded_arms_alone_cover_no_value_of_a_type_not_known`
  ("one error in []": the program is accepted); `the_selfhost_tests_pass`; and
  N's own test of the first one's name. Green before the code:
  `an_unguarded_arm_covers_every_value_of_a_type_not_known`, which guards what
  stays right, two older units of guarded arms, and the HIR differential over
  the two new cases, since both compilers took guarded arms alone alike.
- [ ] **Step 3: The code.** `patch_block t11-code`, then `build t11`.
  Expected: the seven files; `exit 0, 0 warnings`.

<!-- patch t11-code -->
````diff
diff --git a/crates/nova-typeck/src/check.rs b/crates/nova-typeck/src/check.rs
index 6ee88ada..2f105f7f 100644
--- a/crates/nova-typeck/src/check.rs
+++ b/crates/nova-typeck/src/check.rs
@@ -7994,22 +7994,32 @@ impl<'a> Checker<'a> {
         let scrut_ty = fcx.icx.apply(&scrut.ty);
         // A type we cannot yet resolve to constructors (an unresolved inference
         // variable or generic parameter) carries no enumerable signature, so we
-        // cannot analyze its arms — with one exception: a match with *no* arms
-        // still leaves every value of an inhabited type uncovered. `Never` is
-        // uninhabited (an empty match is fine) and `Error` already reported a
-        // type error, so neither should pile on here.
+        // cannot analyze its arms — but for this: a pattern that left the type
+        // so is `_`, a name or an or-pattern of these, which matches every
+        // value. So a match with an unguarded arm covers them all, and one
+        // with none, or with guarded arms alone, covers no value of an
+        // inhabited type. `Never` is uninhabited (an empty match is fine) and
+        // `Error` already reported a type error, so neither should pile on
+        // here.
         if matches!(scrut_ty, Ty::Var(_) | Ty::Param(_) | Ty::Error | Ty::Never) {
-            if arm_pats.is_empty() && matches!(scrut_ty, Ty::Var(_) | Ty::Param(_)) {
-                self.error(
-                    "E0020",
-                    "non-exhaustive match: this match has no arms",
-                    span,
-                );
+            if matches!(scrut_ty, Ty::Var(_) | Ty::Param(_)) && arm_pats.iter().all(|a| a.guarded) {
+                let (message, note) = if arm_pats.is_empty() {
+                    (
+                        "non-exhaustive match: this match has no arms",
+                        "a `match` on an inhabited type needs at least one arm",
+                    )
+                } else {
+                    (
+                        "non-exhaustive match: pattern `_` not covered",
+                        "add the missing arms or a `_ => ...` catch-all",
+                    )
+                };
+                self.error("E0020", message, span);
                 self.diagnostics
                     .last_mut()
                     .expect("just pushed")
                     .notes
-                    .push("a `match` on an inhabited type needs at least one arm".to_string());
+                    .push(note.to_string());
             }
             return;
         }
diff --git a/docs/errors/E0020.md b/docs/errors/E0020.md
index 0b4eb9a9..852ebe4a 100644
--- a/docs/errors/E0020.md
+++ b/docs/errors/E0020.md
@@ -13,7 +13,9 @@ missing variant or `_`. A `match` with no arms at all is E0020 too.
 
 Patterns that only cover a value in part count as they should: an arm
 `Some(1)` does not cover `Some(2)`, and a guard (`if ...`) does not count
-toward covering its pattern.
+toward covering its pattern. So a `match` whose arms all have guards is
+E0020, a type parameter's value included, unless the value never comes: if
+every guard is false, no arm is left to run. Add a last arm with no guard.
 
 ## Example
 
diff --git a/selfhost/src/typeck_pattern.nova b/selfhost/src/typeck_pattern.nova
index 249e66a3..329d1bb1 100644
--- a/selfhost/src/typeck_pattern.nova
+++ b/selfhost/src/typeck_pattern.nova
@@ -168,8 +168,10 @@ impl Checker {
     ) {
         let scrut_ty = fcx.icx.apply(scrut.ty)
         // A type not yet resolved to constructors has no signature to
-        // analyze, but a match on it with no arm still misses every value;
-        // `Never` is uninhabited and `Error` already reported.
+        // analyze, but a pattern that left it so matches every value: a match
+        // on it with no arm, or with guarded arms alone, misses them all, and
+        // any other none. `Never` is uninhabited and `Error` already
+        // reported.
         let (unknown, inhabited) = match scrut_ty {
             TyVar(_) => (true, true)
             TyParam(_) => (true, true)
@@ -178,11 +180,22 @@ impl Checker {
             _ => (false, false)
         }
         if unknown {
-            if arm_pats.is_empty() && inhabited {
-                self.error("E0020", "non-exhaustive match: this match has no arms", span)
-                let mut d = self.diagnostics.last()
-                d.notes.push("a `match` on an inhabited type needs at least one arm")
+            for ap in arm_pats.iter() { if !ap.guarded { return } }
+            if !inhabited { return }
+            let (message, note) = if arm_pats.is_empty() {
+                (
+                    "non-exhaustive match: this match has no arms",
+                    "a `match` on an inhabited type needs at least one arm",
+                )
+            } else {
+                (
+                    "non-exhaustive match: pattern `_` not covered",
+                    "add the missing arms or a `_ => ...` catch-all",
+                )
             }
+            self.error("E0020", message, span)
+            let mut d = self.diagnostics.last()
+            d.notes.push(note)
             return
         }
         let cx = new_match_cx(self.sums)
````

- [ ] **Step 4: Their greens.** Step 2's three calls, with the tags
  `t11-green`, `t11-green-sh` and `t11` and the figures `"4 0 0 22"`, `"2 0 0
  1"` and `"156 0"`. Expected: no name, each `ok`.
- [ ] **Step 5: The close, with the bootstrap** (decision 15), since this is
  the last of the code: `checks t11`; `S3 t11 "3111 1 9 121"`; `SH3 t11`;
  `boot t11`; then

  ```sh
  commit t11 "fix: guarded arms alone cover no value (E0020)" && same ed123e6c
  ```

  Expected: each `ok`; from `boot`, among its lines, `bootstrap: S1 == S2 ==
  S3, 7670616 bytes each; N's .ll the same from S0, S1 and S2, 13212082
  bytes`, then `t11 boot: ok` (the split took 34 s for it, and 44 s for the
  two clang tests after it), and in `$X/t11-boot.txt` `s1 golden: 168 passed,
  11 excluded`, three more than at Task 8; ` 7 files changed, 172
  insertions(+), 18 deletions(-)`; nothing more. The replay printed each line
  as here, `f6bb67b0`: the builds 5 s and 23 s, `checks` 15 s, `S3` 6m58,
  `SH3` 5m02, `boot` 1m27.

### Task 12: ADR 0073, and the notes for 6.7c0

**Files:** `t12-records` (14 files, +1142, nothing removed):
- `docs/adr/0073-fixes-before-the-references.md` (831 lines, new): Status,
  with the user's words; Context; Decision in fifteen sections, §9 what never
  returns, §10 what stays, §11 the departures, §13 the figures, §14 the
  mutants; Consequences; References, this plan's path among them;
- `CHANGELOG.md` (+96): 19 entries of `[Unreleased]`, each ending "(6.7c0,
  ADR 0073)", 12 under Changed, which say for every refusal what to write
  instead, and 7 under Fixed;
- dated notes, not edits: `docs/phase-6-plan.md` (+37), ADRs 0005 (+8), 0008
  (+12), 0035 (+6), 0039 (+8) and 0071 (+6), and in `nova-spec/`
  `00-MASTER-SPEC.md` (+14), `10-LEXER.md` (+24), `11-PARSER.md` (+31),
  `12-TYPESYSTEM.md` (+49, with two rows of its table of codes),
  `14-CODEGEN.md` (+13) and `20-STDLIB.md` (+7).

There is no code block and no red. The records come before the review, so
that R2 reads them too.

- [ ] **Step 1: The records' scripts,** five, the split's, byte for byte.
  They read the repository and write nothing, but for `redate.sh` without
  `--check`. First `diffrule73.py`, the list of files this pull request may
  change (decision 12). `thai73.py` finds each of the user's seven later
  answers in `$P/s65-answers.md` by the words before it there (its `LATER`),
  which with the answer after them must stand there once, and once only: the
  main session does not copy those lines of its record while this plan runs.

```sh
cat > "$P/exec67c0/diffrule73.py" <<'NOVA_67C0_EOF'
#!/usr/bin/env python3
"""diffrule73.py [BASE [TIP]]: 6.7c0's file rule (6.7b2's diffrule72.py, its
copy adapted).

The files that differ between BASE (default afca12ae, the spec's commit)
and TIP (a commit; when no TIP is given, the working tree, its untracked
files included) are only this change's: S0's sources, N's sources, S0's
tests, N's tests, the golden programs, the pages of docs/errors/ and their
index, and the fourteen records, each file named here; and any `.nova` file
under the differential's `crates/nova-cli/tests/selfhost/cases/`, whose
files added, changed and deleted are counted. So: no Cargo.toml or
Cargo.lock, no snapshot, and nothing under std/, examples/, tools/ or
.github/. `docs/superpowers/` (the spec and the plan) is left out. A file
deleted and one added are two files, never a rename. Prints each group's
count, the cases' line and `diffrule: ok N files` or `diffrule: FAILED
(N)`; it reads with `git diff` and `git ls-files`, and writes nothing."""
import subprocess
import sys

args = sys.argv[1:]
BASE = args[0] if args else "afca12ae"
TIP = args[1] if len(args) > 1 else None
CASES = "crates/nova-cli/tests/selfhost/cases/"
S0 = {"crates/nova-cli/src/cmd/test.rs", "crates/nova-codegen-llvm/src/lib.rs",
      "crates/nova-codegen-wasm/src/shim.rs", "crates/nova-diagnostics/src/lib.rs",
      "crates/nova-diagnostics/src/render.rs", "crates/nova-doc/src/doctest.rs", "crates/nova-driver/src/lib.rs",
      "crates/nova-fmt/src/print/item.rs", "crates/nova-hir/src/lib.rs", "crates/nova-lexer/src/error.rs",
      "crates/nova-lexer/src/lib.rs", "crates/nova-mir/src/lib.rs", "crates/nova-mir/src/lower.rs",
      "crates/nova-mir/src/mono.rs", "crates/nova-parser/src/grammar.rs", "crates/nova-playground/src/lib.rs",
      "crates/nova-typeck/src/check.rs", "crates/nova-typeck/src/check/items.rs",
      "crates/nova-typeck/src/check/patterns.rs", "crates/nova-typeck/src/infer.rs"}
N = {"selfhost/src/emit_ll.nova", "selfhost/src/hir.nova", "selfhost/src/infer.nova", "selfhost/src/lexer.nova",
     "selfhost/src/lower.nova", "selfhost/src/lower_call.nova", "selfhost/src/mono.nova",
     "selfhost/src/parse_expr.nova", "selfhost/src/parse_item.nova", "selfhost/src/parse_pattern.nova",
     "selfhost/src/parse_stmt.nova", "selfhost/src/parse_type.nova", "selfhost/src/parser.nova",
     "selfhost/src/splice.nova", "selfhost/src/typeck.nova", "selfhost/src/typeck_body.nova",
     "selfhost/src/typeck_call.nova", "selfhost/src/typeck_closure.nova", "selfhost/src/typeck_expr.nova",
     "selfhost/src/typeck_for.nova", "selfhost/src/typeck_method.nova", "selfhost/src/typeck_pattern.nova",
     "selfhost/src/typeck_traits.nova", "selfhost/src/typeck_ty.nova"}
S0_TESTS = {"crates/nova-cli/tests/doc_test.rs", "crates/nova-cli/tests/fmt.rs", "crates/nova-cli/tests/fuzz.rs",
            "crates/nova-cli/tests/lsp.rs", "crates/nova-cli/tests/run_tests.rs", "crates/nova-cli/tests/selfhost.rs",
            "crates/nova-cli/tests/selfhost/fuzz.rs", "crates/nova-cli/tests/wasm_tests.rs",
            "crates/nova-codegen-llvm/tests/ir_tests.rs", "crates/nova-driver/tests/analyze.rs",
            "crates/nova-driver/tests/index_complete.rs", "crates/nova-driver/tests/packages.rs",
            "crates/nova-fmt/tests/layout.rs", "crates/nova-lexer/tests/lexer_tests.rs",
            "crates/nova-mir/tests/lower_tests.rs", "crates/nova-parser/tests/depth.rs",
            "crates/nova-parser/tests/parser_tests.rs", "crates/nova-typeck/src/check/never_tests.rs",
            "crates/nova-typeck/src/check/pattern_tests.rs"}
N_TESTS = {"selfhost/src/emit_ll_tests.nova", "selfhost/src/lexer_tests.nova", "selfhost/src/mir_tests.nova",
           "selfhost/src/parser_tests.nova", "selfhost/src/typeck_body_tests.nova",
           "selfhost/src/typeck_pattern_tests.nova", "selfhost/src/typeck_tests.nova"}
GOLDENS = {"tests/runtime/argument_that_panics.nova", "tests/runtime/divide_by_zero.nova",
           "tests/runtime/divide_overflow.nova", "tests/runtime/int_arithmetic_edges.nova",
           "tests/runtime/int_arithmetic_edges.stdout", "tests/runtime/json_traits.nova",
           "tests/runtime/match_before_its_type_is_known.nova", "tests/runtime/match_before_its_type_is_known.stdout",
           "tests/runtime/never_before_a_value.nova", "tests/runtime/never_before_a_value.stdout",
           "tests/runtime/nova_test.nova", "tests/runtime/nova_test.stdout", "tests/runtime/operand_that_panics.nova",
           "tests/runtime/operands_that_never_return.nova", "tests/runtime/operands_that_never_return.stdout",
           "tests/runtime/remainder_by_zero.nova"}
PAGES = {"docs/errors/E0020.md", "docs/errors/E0403.md", "docs/errors/E0601.md", "docs/errors/L0001.md",
         "docs/errors/P0001.md", "docs/errors/README.md"}
RECORDS = {"CHANGELOG.md", "docs/adr/0005-mutable-receivers-and-one-shot-hash.md",
           "docs/adr/0008-attributes-and-test-isolation.md", "docs/adr/0035-doc-tests.md",
           "docs/adr/0039-the-wasm-backend.md", "docs/adr/0071-the-error-index-and-its-link.md",
           "docs/adr/0073-fixes-before-the-references.md", "docs/phase-6-plan.md", "nova-spec/00-MASTER-SPEC.md",
           "nova-spec/10-LEXER.md", "nova-spec/11-PARSER.md", "nova-spec/12-TYPESYSTEM.md", "nova-spec/14-CODEGEN.md",
           "nova-spec/20-STDLIB.md"}
GROUPS = [("S0", S0), ("N", N), ("S0's tests", S0_TESTS), ("N's tests", N_TESTS), ("goldens", GOLDENS), ("pages", PAGES),
          ("records", RECORDS)]


def git(*a):
    return subprocess.run(["git", "-c", "core.quotepath=off", *a], capture_output=True, text=True,
                          encoding="utf-8", check=True).stdout


def files():
    """{file: A, M or D} (T, a changed type, too), git's letters."""
    out = {}
    for l in git("diff", "--no-renames", "--name-status", BASE, *([TIP] if TIP else [])).split("\n"):
        if l:
            how, f = l.split("\t")
            out[f] = how
    if not TIP:
        out |= {f: "A" for f in git("ls-files", "--others", "--exclude-standard").split("\n") if f}
    return {f: how for f, how in sorted(out.items()) if not f.startswith("docs/superpowers/")}


bad = 0
counts, cases = {}, {}
fs = files()
for f, how in fs.items():
    if f.startswith(CASES) and f.endswith(".nova"):
        g = "cases"
        cases[how] = cases.get(how, 0) + 1
    else:
        g = next((name for name, members in GROUPS if f in members), None)
    counts[g] = counts.get(g, 0) + 1
    if g is None:
        print(f"diffrule: FAIL {f}: not a file 6.7c0 changes")
        bad += 1
print(f"diffrule: {BASE}..{TIP or 'the working tree'}: {len(fs)} files"
      + "".join(f"{', ' if i else ': '}{g} {n}" for i, (g, n) in enumerate(sorted(counts.items(), key=str))))
print(f"diffrule: the cases: {cases.get('A', 0)} added, {cases.get('M', 0)} changed, {cases.get('D', 0)} deleted")
print(f"diffrule: ok {len(fs)} files" if not bad else f"diffrule: FAILED ({bad})")
sys.exit(1 if bad else 0)
NOVA_67C0_EOF
```

  `python3 -I "$X/diffrule73.py" | tail -n 2`, before anything else of this
  task. Expected: `diffrule: the cases: 70 added, 5 changed, 1 deleted` and
  `diffrule: ok 168 files`: every file of Tasks 1 to 11 is in the list.

  `redate.sh`, the records' own days (decision 18):

```sh
cat > "$P/exec67c0/redate.sh" <<'NOVA_67C0_EOF'
#!/usr/bin/env bash
# redate.sh [--check] DATE: date 6.7c0's records DATE (YYYY-MM-DD, the commit's
# day in UTC, any 20NN year): ADR 0073's Status and each dated note take the day
# of the commit that writes them. The split carries the placeholder 2026-12-..
# in each place; this script writes DATE there (DATE may also be the placeholder
# itself). 6.7b2's redate.sh, for 6.7c0's 20 places and its history:
#   ADR 0073's Status, "Accepted (DATE). Branch `...`"; the plan's 6.7c0 note,
#   "**Amended DATE (6.7c0, branch `...`,"; the notes "**Amended DATE (branch
#   `...`, ADR" in ADRs 0005, 0008, 0035, 0039 and 0071, the master spec, and
#   nova-spec's 10 (two), 11, 12 (four), 14 and 20; the master spec's "(added
#   DATE)"; and 12-TYPESYSTEM.md's two rows, "(row added DATE, Phase 6.7c0; ...".
#   The CHANGELOG's entry and docs/errors/ carry no day.
# Each place is found by the words around it, never by its date alone, and
# rewritten whatever date (or placeholder) it holds, so the script can run
# again; with --check nothing is written, and a place holding another value
# than DATE fails. Then it checks, against afca12ae (the spec's commit), over
# the records alone: each place holds DATE; no line the records remove holds a
# date; and every other date in the lines they add is history, each found by
# its own words and exactly as written, whatever DATE is: the spec's approval,
# the brainstorms, the user's decisions, and the prototype's days. Dates in
# file names (DATE-phase-...) are names, not dates. Run from the repository's
# root. BASE73 names another base.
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
BASE = os.environ.get("BASE73", "afca12ae")
DATE = r"\d{4}-\d{2}-\d{2}"
OWN = r"\d{4}-\d{2}-\d{2}|2026-12-\.\."
B = re.escape("`claude/loving-archimedes-frtf5q-67c0`")
ADR, PLAN, CL = "docs/adr/0073-fixes-before-the-references.md", "docs/phase-6-plan.md", "CHANGELOG.md"
A05, A08 = "docs/adr/0005-mutable-receivers-and-one-shot-hash.md", "docs/adr/0008-attributes-and-test-isolation.md"
A35, A39 = "docs/adr/0035-doc-tests.md", "docs/adr/0039-the-wasm-backend.md"
A71 = "docs/adr/0071-the-error-index-and-its-link.md"
MS, LX, PA = "nova-spec/00-MASTER-SPEC.md", "nova-spec/10-LEXER.md", "nova-spec/11-PARSER.md"
TY, CG, SL = "nova-spec/12-TYPESYSTEM.md", "nova-spec/14-CODEGEN.md", "nova-spec/20-STDLIB.md"
PAGES = [f"docs/errors/{p}.md" for p in ("E0020", "E0403", "E0601", "L0001", "P0001", "README")]
NOTE = r"(?m)^([ \t]*\*\*Amended )(%s)( \(branch %s, ADR)$" % (OWN, B)
FILES = [ADR, CL, PLAN, A05, A08, A35, A39, A71, MS, LX, PA, TY, CG, SL, *PAGES]
PLACES = [
    ("ADR 0073's Status", ADR, r"(?m)^(Accepted \()(%s)(\)\. Branch %s)$" % (OWN, B), 1),
    ("the plan's 6.7c0 note", PLAN, r"(?m)^(\*\*Amended )(%s)( \(6\.7c0, branch %s,)$" % (OWN, B), 1),
    *[(f"the note in {f}", f, NOTE, 1) for f in (A05, A08, A35, A39, A71, MS, PA, CG, SL)],
    (f"the words added in {MS}", MS, r"(unless the value never comes \(added\s)(%s)(\)\. The companions' notes)" % OWN, 1),
    (f"the notes in {LX}", LX, NOTE, 2),
    (f"the notes in {TY}", TY, NOTE, 4),
    (f"the rows in {TY}", TY, r"(?m)^(\| E0(?:403|601) \| .* \(row added )(%s)(, Phase 6\.7c0; the code is older\) \|)$" % OWN, 2),
]
# History, each by its words: (file, pattern whose groups are its dates, the dates in order, how many).
G = "(%s)" % DATE
D24, D25, D26, D28, D29 = ("2026-12-%d" % d for d in (24, 25, 26, 28, 29))
HISTORY = [
    (ADR, r"which the user approved on %s with R1 to R24" % G, (D25,), 1),
    (ADR, r"the prototype on one Linux machine from %s to %s, and\nname no CI run" % (G, G), (D25, D29), 1),
    (ADR, r"From 6\.7c's first brainstorm, %s:\*\* \*\*Q1\*\*" % G, (D24,), 1),
    (ADR, r"From 6\.7c0's brainstorm, %s:\*\* \*\*P1\*\*" % G, (D25,), 1),
    (ADR, r"From the spec's review, %s,\*\* three questions" % G, (D25,), 1),
    (ADR, r"During the prototype, %s:\*\*" % G, (D26,), 1),
    (ADR, r"first's mend refuses\. \*\*%s:\*\*" % G, (D26,), 1),
    (ADR, r"one more section in the spec\. \*\*%s:\*\*" % G, (D28,), 1),
    (ADR, r"\{ panic\(m\) \}` still work\. \*\*%s:\*\*" % G, (D28,), 1),
    (ADR, r"After the records were read again, %s,\*\* two questions" % G, (D29,), 1),
    (ADR, r"On the prototype's figures, %s:\*\*" % G, (D29,), 1),
    (ADR, r"told to the user on %s; they are not a choice" % G, (D24,), 1),
    (ADR, r"user decided it, on %s and, for the other forms, on %s\." % (G, G), (D28, D29), 1),
    (ADR, r"decided this kind on %s\." % G, (D29,), 1),
    (ADR, r"\nof %s\), \"non-exhaustive match: pattern" % G, (D28,), 1),
    (ADR, r"stays one pull request, by the user's word of %s\." % G, (D29,), 1),
    (ADR, r"are the user's decisions of %s and %s\." % (G, G), (D26, D28), 1),
    (ADR, r"where it was 120 s, by the user's word of %s\." % G, (D26,), 1),
    (ADR, r"user's word of %s\. `cargo bench -p nova-lexer`" % G, (D29,), 1),
    (A71, r"by the user's Q4 of %s\." % G, (D24,), 1),
    (PLAN, r"split is the user's Q4 of %s;" % G, (D24,), 1),
    (PLAN, r"by the user's decisions of %s and %s: a" % (G, G), (D26, D28), 1),
    (PLAN, r"the prototype on Linux from %s to %s\. This plan's" % (G, G), (D25, D29), 1),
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
NOVA_67C0_EOF
```

  `recchk73.py`, the records' rule (Global Constraints): the hashes, the
  names, the paths, the placeholders and the fourteen files:

```sh
cat > "$P/exec67c0/recchk73.py" <<'NOVA_67C0_EOF'
#!/usr/bin/env python3
"""recchk73.py [FILE]...: the hash and privacy checks of 6.7c0's fourteen
records (6.7b2's recchk72.py, its copy adapted: MAIN, BRANCH, FILES,
CLASSIFIED; with PLACEHOLDER_OK=1, the split's form, the date placeholder is
counted, not failed: redate.sh --check holds where it stands), run from the
repository's root, before the records commit. It reads the lines the records
add against BASE, HEAD (Task 11's commit) unless BASE73 names another (every line of an untracked file too), and every line
of each FILE given (the commit's message, its two trailer lines skipped).

hash: every word of 7 to 40 hex digits is a commit on `main` at the
  branch's base (an ancestor of f42ebda2) named by 8 characters, or a
  number that CLASSIFIED names.
privacy: no local or scratch path, no branch but the records' own, no
  email, no model identifier or session link, no token, and no person's
  name built from git or the owner's login, but in a pull request's
  reference, `<owner>/nova#<number>`, or the repository's own name.
pending: no "(pending)", "pending)" or "filled at execution", no
  `<CI_RUN>`, and no date placeholder `2026-12-..`.
files: exactly the fourteen record files differ from BASE: each of them is
  changed or untracked, and no other file is.
Prints what it found and `recchk: ok` or `recchk: FAILED`. A failing line
is named by its file, its line number and the rule, never by its text.
"""
import os
import re
import subprocess
import sys

BASE = os.environ.get("BASE73", "HEAD")
MAIN = "f42ebda2"
BRANCH = "claude/loving-archimedes-frtf5q-67c0"
FILES = {"docs/adr/0073-fixes-before-the-references.md", "CHANGELOG.md", "docs/phase-6-plan.md",
         "docs/adr/0005-mutable-receivers-and-one-shot-hash.md", "docs/adr/0008-attributes-and-test-isolation.md",
         "docs/adr/0035-doc-tests.md", "docs/adr/0039-the-wasm-backend.md",
         "docs/adr/0071-the-error-index-and-its-link.md", "nova-spec/00-MASTER-SPEC.md", "nova-spec/10-LEXER.md",
         "nova-spec/11-PARSER.md", "nova-spec/12-TYPESYSTEM.md", "nova-spec/14-CODEGEN.md", "nova-spec/20-STDLIB.md"}
TRAILERS = {"Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>",
            "Claude-Session: https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN"}
CLASSIFIED = {"9223372036854775807": "a number, the largest Int", "9223372036854775808": "a number, 2 to the 63rd",
              "1000003": "a number, a loop's divisor"}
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
NOVA_67C0_EOF
```

  `cites73.py`, what the records cite: lines, paths and sections:

```sh
cat > "$P/exec67c0/cites73.py" <<'NOVA_67C0_EOF'
#!/usr/bin/env python3
"""cites73.py: the citation check of 6.7c0's records (6.7b2's cites72.py,
its copy adapted: BASE, RECORDS, ROWS, NOT_PATHS, SHORT, ABSENT, LATER; the
cited lines read at BASE, main's lines, as the records cite them), run from
the repository's root.

Usage: python3 -I cites73.py

Every backticked `path:line` (or `:line`, `:a-b`) in the lines the records
add against BASE (afca12ae, the spec's commit on main's f42ebda2; the whole
file for one BASE lacks, ADR 0073), in order, record by record, is a row of
ROWS: (the record, the citation's text, the file it names, words that must
occur in the cited lines). A bare `:line` names the record's own file: the
plan's note cites the plan's gate. Each row's lines are read in BASE's
file; each row also says whether the working tree's lines are the same.
Each row's file must exist, its lines must exist, the first and last cited
lines must not be blank, and every word must occur within the cited lines.
A citation in a record not in ROWS, or out of order, fails. Then every
backticked path the records add (a word with a `/`) must exist in the
working tree, but NOT_PATHS, ABSENT and LATER (the plan, which its own
commit adds). Then every section of an ADR or of a companion that the
records add by its number (`ADR 0056 §16`, `docs/phase-6-plan.md` §4's)
must be a heading or a numbered item of that file in the working tree.
Prints each row and a last line `cites: ok N, paths M, sections K` or
`cites: FAILED`.
"""
import glob
import os
import re
import subprocess
import sys

BASE = "afca12ae"
ADR, PLAN, STAB = "docs/adr/0073-fixes-before-the-references.md", "docs/phase-6-plan.md", "docs/stability.md"
RECORDS = [ADR, "CHANGELOG.md", PLAN, "docs/adr/0005-mutable-receivers-and-one-shot-hash.md",
           "docs/adr/0008-attributes-and-test-isolation.md", "docs/adr/0035-doc-tests.md",
           "docs/adr/0039-the-wasm-backend.md", "docs/adr/0071-the-error-index-and-its-link.md",
           "nova-spec/00-MASTER-SPEC.md", "nova-spec/10-LEXER.md", "nova-spec/11-PARSER.md",
           "nova-spec/12-TYPESYSTEM.md", "nova-spec/14-CODEGEN.md", "nova-spec/20-STDLIB.md"]
ROWS = [
    (ADR, "`docs/stability.md:10-11`", STAB, ["A program that one 1.x release",
                                              "accepts is accepted by every later 1.x release, and does what it did."]),
    (PLAN, "`:54-58`", PLAN, ["3. **Documentation 100%:**", "reference's and the book's code blocks run as doc tests."]),
]
NOT_PATHS = {"claude/loving-archimedes-frtf5q-67c0",
             "/", "/=", "//", "///", "*/"}  # Nova's operators and comments
SHORT = {}
REPOS = ("https://",)
ABSENT = set()
LATER = {"docs/superpowers/plans/2026-12-25-phase-6-7c0-fixes-before-the-references.md"}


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


def sections():
    """Each `ADR NNNN §S` and `path` §S the records add: S in that file."""
    good, failed = 0, 0
    seen = set()
    for rec in RECORDS:
        text = re.sub(r"\s+", " ", added(rec))
        for name, first, more in re.findall(r"(ADR \d{4}(?:'s)?|`[\w./-]+\.md`) (?:at )?§(\d+(?:\.\d+)*)((?:(?:,| and|, and) §\d+(?:\.\d+)*)*)", text):
            for s in [first, *re.findall(r"§(\d+(?:\.\d+)*)", more)]:
                seen.add((rec, name.strip("`").removesuffix("'s"), s))
    for rec, name, s in sorted(seen):
        got = glob.glob(f"docs/adr/{name[4:]}-*.md") if name.startswith("ADR ") else [name]
        t = open(got[0], encoding="utf-8").read() if len(got) == 1 and os.path.exists(got[0]) else ""
        if re.search(rf"(?m)^#+ (?:§)?{re.escape(s)}(?:\.? |\.?$)", t):
            good += 1
        else:
            print(f"FAIL section {name} §{s} ({rec}): no such heading")
            failed += 1
    return good, failed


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
    k, failed = sections()
    bad += failed
    print(f"cites: ok {n}, paths {m}, sections {k}" if not bad else f"cites: FAILED ({bad})")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
NOVA_67C0_EOF
```

  and `thai73.py`, the user's words in ADR 0073 against the spec, its
  amendment and the main session's record:

```sh
cat > "$P/exec67c0/thai73.py" <<'NOVA_67C0_EOF'
#!/usr/bin/env python3
"""thai73.py: ADR 0073's quotes of the user's words, byte for byte (6.7b2's
thai72.py, its copy adapted; the Thai range written as its characters, as
thai72.py has it). Run from the repository's root; RECORD names the main
session's record of the user's answers.

Twelve quotes have two sources, the spec's §11 (Q1 to Q4, P1 to P4, R11,
R9, R12 and the approval, "**The spec:**") and RECORD. Seven were given
during the prototype, after the spec: each is found in RECORD by the words
before it there (LATER), and, once the spec has its section "## Amendment
(...)", must be in that section once too. In ADR 0073 each of the nineteen
follows its own words, and must be there once, the same bytes (whitespace
read as one space, as a quote may break across lines). The first of the
seven is a part of the user's sentence: the ADR leaves out the words before
it, "go on". Every run of Thai in ADR 0073 must lie inside one of those
quotes or the intro's "(แนะนำ)", and the other thirteen
records hold as many runs as at BASE (ADR 0071 has its own). Prints a line
a quote and `thai: ok 19` or `thai: FAILED`."""
import os
import re
import subprocess
import sys

BASE = "afca12ae"  # the spec's commit
SPEC = "docs/superpowers/specs/2026-12-25-phase-6-7c0-fixes-before-the-references-design.md"
ADR = "docs/adr/0073-fixes-before-the-references.md"
OTHERS = ["CHANGELOG.md", "docs/phase-6-plan.md", "docs/adr/0005-mutable-receivers-and-one-shot-hash.md",
          "docs/adr/0008-attributes-and-test-isolation.md", "docs/adr/0035-doc-tests.md",
          "docs/adr/0039-the-wasm-backend.md", "docs/adr/0071-the-error-index-and-its-link.md",
          "nova-spec/00-MASTER-SPEC.md", "nova-spec/10-LEXER.md", "nova-spec/11-PARSER.md",
          "nova-spec/12-TYPESYSTEM.md", "nova-spec/14-CODEGEN.md", "nova-spec/20-STDLIB.md"]
THAI = re.compile("[฀-๿]+")
QUOTE = r'("[^"]*[฀-๿][^"]*")'


def flat(s):
    return re.sub(r"\s+", " ", s)


spec = open(SPEC, encoding="utf-8").read()
record = flat(open(os.environ["RECORD"], encoding="utf-8").read())
adr = flat(open(ADR, encoding="utf-8").read())
sec = flat(spec[spec.index("\n## 11. Decisions\n"):spec.index("\n## 12. Gate\n")])
at = spec.find("\n## Amendment (")
amendment = flat(spec[at:]) if at >= 0 else None

LABELS = [f"Q{n}" for n in range(1, 5)] + [f"P{n}" for n in range(1, 5)] + ["R11", "R9", "R12"]
# (name, the words before the quote in RECORD, the words before it in the ADR, a part of the record's quote?)
LATER = [
    ("CHILD_LIMIT", "2026-12-26: resumed; the user's words, verbatim: ",
     "**During the prototype, 2026-12-26:** ", True),
    ("the cause of `!`", "2026-12-26 (UTC) the user's answer, verbatim: ",
     "the first's mend refuses. **2026-12-26:** ", False),
    ("a closure at two types", "and `fn die<T>(m) -> T` still work): ",
     "one more section in the spec. **2026-12-28:** ", False),
    ("guarded arms alone", "not yet known type (SIGILL, no message): ", "still work. **2026-12-28:** ", False),
    ("the wider refusals", "was put in, used at two types): ", "2026-12-29,** two questions. ", False),
    ("the size", "against 1,400 to 1,700): ", "are now E0010 (§9). And ", False),
    ("the lexer's stop", "real files +2 to 3%): ", "**On the prototype's figures, 2026-12-29:** ", False),
]


def one(text, lead, what):
    m = re.findall(re.escape(lead) + QUOTE, text)
    if len(m) != 1:
        print(f"FAIL {what}: {len(m)} quotes after {lead!r}")
        return None
    return m[0]


bad, quotes = 0, []


def judge(name, q, source, lead, extra=""):
    """The ADR's quote after LEAD is Q, and stands there once."""
    global bad
    got = one(adr, lead, f"{name} in ADR 0073")
    ok = q is not None and got == q
    bad += not ok
    if got is not None:
        quotes.append(got)
    size = len(got.encode("utf-8")) if got else 0
    print(f"{'ok' if ok else 'FAIL'} {name}: {size} bytes in ADR 0073, {'the same as' if ok else 'not'} {source}{extra}")


for label in LABELS + ["The spec"]:
    lead = "**The spec:** " if label == "The spec" else f"**{label}** "
    q = one(sec, lead, f"{label} in the spec")
    n = record.count(q) if q else 0
    if q and not n:
        print(f"FAIL {label}: the spec's quote is not in the record")
        q = None
    judge(label, q, "the spec's §11", "And the spec: " if label == "The spec" else lead, f"; in the record {n} time(s)")
for name, rlead, alead, part in LATER:
    q = one(record, rlead, f"{name} in the record")
    got = one(adr, alead, f"{name} in ADR 0073")
    if part and q and got and got[1:] and q.endswith(got[1:]):
        q = got
    extra = "; the spec has no amendment yet"
    if amendment is not None and got:
        n = amendment.count(got)
        extra = f"; in the spec's amendment {n} time(s)"
        if n != 1:
            q = None
    judge(name, q, "a part of the record's" if part else "the record's", alead, extra)
spans = [(m.start(), m.end()) for q in quotes + ['"(แนะนำ)"'] for m in re.finditer(re.escape(q), adr)]
stray = [m.group(0) for m in THAI.finditer(adr) if not any(a < m.start() and m.end() < b for a, b in spans)]
if stray:
    print(f"FAIL Thai outside the quotes in ADR 0073: {len(stray)} runs")
    bad += 1
for f in OTHERS:
    old = subprocess.run(["git", "show", f"{BASE}:{f}"], capture_output=True, text=True, encoding="utf-8", check=True).stdout
    n, was = len(THAI.findall(open(f, encoding="utf-8").read())), len(THAI.findall(old))
    if n != was:
        print(f"FAIL {f}: {n} runs of Thai, {was} at {BASE}")
        bad += 1
print(f"thai: ok {len(quotes)}" if not bad and len(quotes) == 19 else f"thai: FAILED ({bad})")
sys.exit(0 if not bad and len(quotes) == 19 else 1)
NOVA_67C0_EOF
```

  Then:

  ```sh
  bash -n "$X/redate.sh"; echo "exit $?"
  for s in diffrule73 recchk73 cites73 thai73; do python3 -I -c 'import ast,sys; ast.parse(open(sys.argv[1], encoding="utf-8").read())' "$X/$s.py" && echo "ok $s"; done
  test -s "$P/s65-answers.md"; echo "exit $?"
  ```

  Expected: `exit 0`; four `ok`; `exit 0`, the record that `thai73.py`
  reads.
- [ ] **Step 2: The records.** `patch_block t12-records`, then, before
  anything is dated, the tree against the split's last commit:

  ```sh
  git add -A; git diff --cached --stat 624f9812 -- . ':(exclude)docs/superpowers'; echo "exit $?"
  ```

  Expected: thirteen ` M` and `??` ADR 0073; then `exit 0` alone: outside
  `docs/superpowers/` the tree is the split's. **This is Task 12's `same`:**
  the commit's own tree differs from it by the days of Step 3.

<!-- patch t12-records -->
````diff
diff --git a/CHANGELOG.md b/CHANGELOG.md
index 0fa66c89..3dd75091 100644
--- a/CHANGELOG.md
+++ b/CHANGELOG.md
@@ -209,6 +209,74 @@ changes yet.
   versions before (6.6, ADR 0069).
 - **CI's token is read-only but where a job writes, and its actions are
   pinned by commit** (6.6, ADR 0069).
+- **An integer division by zero is a panic,** `divide by zero` or
+  `remainder by zero`, under `nova run`, `nova build`, `nova build
+  --release` and `--target wasm`, and so is the smallest `Int` divided by
+  -1, `divide overflow`. `@test(should_panic)` accepts it, where the test
+  was `TRAPPED`, and the exit status is 134 on Unix and under Node, where
+  it was 132 or 136 (6.7c0, ADR 0073).
+- **`main` returns nothing:** one that returns a value, a `Result` among
+  them, is E0601, in an example of a documentation comment too; what it
+  returned was lost. To report a failure, print it with `eprintln` and
+  call `exit(1)`; in WebAssembly, which has no `exit`, `panic`. For a
+  `Future`, write `async fn main()` and `.await` it there; for a
+  `component main()`, give the component another name and mount it from
+  `fn main()`. A constant named `main` is not a program: write `fn main()`
+  (6.7c0, ADR 0073).
+- **A name declared twice in one list is E0403:** among the parameters of
+  a function, a method, a component, an `extern` function or a closure,
+  the fields of a record, the methods of an `impl`, or the names a pattern
+  binds. Give one of them another name, or `_` to a parameter or a binding
+  that is not used. `fn a()` beside `fn a(self)` in one `impl`, which
+  worked, needs another name for one of the two (6.7c0, ADR 0073).
+- **A method's `self` comes first, once, and has no type:** write
+  `fn m(self, a: Int)` for `fn m(a: Int, self)`, whose arguments were
+  swapped, and `self` for `self: T`, whose type was ignored (6.7c0, ADR
+  0073).
+- **A range pattern has both its ends:** `1..` and `'a'..=` were the
+  pattern `1` and `'a'`. Write the upper end, `1..=9`, or a guard,
+  `n if n >= 1` (6.7c0, ADR 0073).
+- **Malformed text that was read as if it were whole is refused,** by
+  `nova fmt` too. Write the missing `>` after type parameters, `)` after a
+  variant's fields, name after `::` or trait after `:` or `+`; take out an
+  empty `<>` and a `>` too many; and give a trait no type arguments:
+  `impl A for B`, not `impl A<Int> for B` (6.7c0, ADR 0073).
+- **A number run into a word is refused:** `0b12`, `5i64` and `1.0e1_0`
+  were a number and then another number or a name. Write the number
+  alone, with its own digits: Nova has no number suffixes, and an exponent
+  takes no `_`. **A `Float` too large,** `1e400`, was infinite: write a
+  smaller one, or `1.0 / 0.0` for infinity. An `Int` too large says that
+  it is, where it was an unexpected character (6.7c0, ADR 0073).
+- **`pub` is refused where it did nothing:** on an `import`, an `impl`, a
+  `module` and an `extern` block. Take it out, and mark an `impl`'s methods
+  `pub`; for an `extern` function, write a `pub fn` that calls it (6.7c0,
+  ADR 0073).
+- **A carriage return with no line feed after it is refused** outside a
+  string's or a character's text; one after a `//` comment hid the code
+  that followed. Save the file with LF or CRLF line ends. **`\u{+41}`** is
+  refused: write `\u{41}` (6.7c0, ADR 0073).
+- **A closure that never returns has one type** unless a plain `let` binds
+  the closure itself and it is called by that name, as with
+  `let die = |m| panic(m)`. Bound by `let mut`, copied to another name,
+  put in an array, a tuple or a `Some`, given by a block or an `if`, or
+  passed to two functions, and used there as if it returned an `Int` and
+  also a `String`, it is E0010. Write a generic function in its place,
+  `fn die<T>(m: String) -> T { panic(m) }` (6.7c0, ADR 0073).
+- **A value whose type is found only later is checked as that type:** with `let
+  mut prev = None` and `prev = Some(1)` further on, `if c { match prev {
+  Some(p) => p, None => panic("none") } }` is E0010, since an `if` with no
+  `else` gives `()`. Write the type on the value, `let mut prev: Option<Int> =
+  None`, to see what does not fit it, and here `Some(_) => ()`. A `Vec`, an
+  `Option` or a `Result` that only `panic(..)` was put in, as by
+  `xs.push(panic("todo"))`, has one type too: given as a `Vec<Int>` and also as
+  a `Vec<String>`, it is E0010. Make one value for each. In code that is never
+  reached, what a pattern binds in a value that never comes, `match panic("x")
+  { Some(v) => .. }`, has one type too, and may need its arms or its type
+  (6.7c0, ADR 0073).
+- **A `match` whose arms all have guards is E0020** also when the value's
+  type is a type parameter or is not yet known. It was accepted, and the
+  program died when every guard was false, in a native build with no
+  message. Add a last arm with no guard, `_ => ..` (6.7c0, ADR 0073).
 
 ### Fixed
 
@@ -223,6 +291,34 @@ changes yet.
   compiler error on every backend (6.3, ADR 0065).
 - **`nova run` finds libm's functions on Linux,** `sqrt`, `pow`, `fmod`
   and the rest, where each was E0902. Fixes issue #3 (6.3, ADR 0065).
+- **`nova build --release` computes what `nova run` does:** a division by
+  zero and the smallest `Int` by -1 could go on with a meaningless value;
+  the smallest `Int` `%` -1, which is 0, could stop the program or be
+  wrong; and a shift by 64 bits or more, or by a negative amount, could
+  give a value that was an address of the program's memory. A shift's
+  amount is taken modulo 64, as elsewhere (6.7c0, ADR 0073).
+- **A value is no longer lost when its type is found only later.** After
+  `let mut prev = None`, `last = match prev { Some(p) => p, None =>
+  panic("none") }` left `last` as it was, with no message, in every build;
+  others of its kind stopped with an illegal instruction or did not build.
+  Such programs now compute what they say (6.7c0, ADR 0073).
+- **A binary operation with an operand that never returns, and a call with
+  such an argument,** as in `a * panic("no")`, `a + { return 1 }` or `g(1,
+  panic("no"))`, work in every build, where `nova run` and `nova build`,
+  and for some `nova build --release`, gave an internal compiler error; so
+  do a record's field and a `let` with a type whose value never returns
+  (6.7c0, ADR 0073).
+- **Programs that E0011 or E0013 refused for no fault of theirs** are
+  accepted: `match xs.pop() { Some(v) => v, None => return }` on a vector
+  that nothing is put in, `let (a, b) = panic("x")`, and a closure that
+  only panics, in a `let mut`, given another body later (6.7c0, ADR 0073).
+- **`let 1..-1 = n`** is an error at the `-` that says what to write, a
+  guard; `nova fmt` had split it into two statements. `1..-1` in a `match`
+  has the same words (6.7c0, ADR 0073).
+- **`nova fmt` keeps the `?` of `Vec<Vec<Int>>?`** on the outer type, where
+  it moved it to the inner one (6.7c0, ADR 0073).
+- **`fn m(self, self)`** no longer passes `nova check` and then breaks
+  code generation: it is refused, as above (6.7c0, ADR 0073).
 
 ### Security
 
diff --git a/docs/adr/0005-mutable-receivers-and-one-shot-hash.md b/docs/adr/0005-mutable-receivers-and-one-shot-hash.md
index 3d2e442b..fc77c881 100644
--- a/docs/adr/0005-mutable-receivers-and-one-shot-hash.md
+++ b/docs/adr/0005-mutable-receivers-and-one-shot-hash.md
@@ -67,6 +67,14 @@ place.** Concretely, in `crates/nova-typeck/src/check.rs`:
   `self` at *any* position and the parser accepts a misplaced receiver
   (`fn f(x: Int, mut self)`). Two predicates that disagree about the same
   parameter is how `has_self` bugs happen; both scan the whole list.
+
+  **Amended 2026-12-.. (branch `claude/loving-archimedes-frtf5q-67c0`, ADR
+  0073):** the parser no longer accepts a misplaced receiver: a method's
+  `self` that is not first, a second one, and one with a type are P0001.
+  Both still scan the whole list, since the parser keeps such a `self` in
+  the tree, which the language server has checked all the same; a program
+  with one is never built.
+
 - `hir::TraitMethod::mut_self` is the trait-side counterpart, populated in
   `collect_traits` with the identical scan. It has to be a flag on the trait
   rather than a lookup into `mut_self`, because trait dispatch resolves to
diff --git a/docs/adr/0008-attributes-and-test-isolation.md b/docs/adr/0008-attributes-and-test-isolation.md
index 2b1476e2..f8289fd2 100644
--- a/docs/adr/0008-attributes-and-test-isolation.md
+++ b/docs/adr/0008-attributes-and-test-isolation.md
@@ -277,6 +277,18 @@ that a test panics, without resuming after it and without inspecting the
 value — is what process isolation *can* support, and is the only supported
 way to assert that something panics.
 
+**Amended 2026-12-.. (branch `claude/loving-archimedes-frtf5q-67c0`, ADR
+0073): a division by zero is a checked panic,** by the user's decision P1,
+which reverses this section on that one point. `1 / 0`, `1 % 0` and the
+smallest `Int` divided by -1 print `nova: panic: divide by zero`,
+`remainder by zero` or `divide overflow`, then abort, on every backend, so
+each is `Panicked` and satisfies `@test(should_panic)`. The classification
+above stands as it is, with its reasons: by the line on stderr, never by
+the exit code. The figures for `1 / 0`, `132` and `0xC000001D`, are
+history, of the illegal-instruction trap it was then. The gate fixture's
+`division_by_zero_traps` is now `an_abort_traps`, which calls C's `abort`
+and is `TRAPPED`, beside a new `division_by_zero_panics`, which is `ok`.
+
 ### Residual gaps, stated plainly rather than left to be inferred
 
 - **No per-test timeout.** A test that hangs is indistinguishable from one
diff --git a/docs/adr/0035-doc-tests.md b/docs/adr/0035-doc-tests.md
index 5196586a..7a0dfbbd 100644
--- a/docs/adr/0035-doc-tests.md
+++ b/docs/adr/0035-doc-tests.md
@@ -49,6 +49,12 @@ held a closure, or a function passed as a value, did not build.
      `async`, so what `main` returns is dropped, as a program drops it.
      Any other block is the body of the test function, so its last line
      is no value.
+
+     **Amended 2026-12-.. (branch `claude/loving-archimedes-frtf5q-67c0`, ADR
+     0073):** `main` returns nothing, so nothing is dropped. A block whose
+     `main` returns a value is refused with E0601, at its line in the
+     source file, as the program it shows would be. The test's body is
+     unchanged.
    - The test is `@test fn nova_doctest`. In a program of doc test
      modules only that function is collected, so a `@test` the block
      declares does not run.
diff --git a/docs/adr/0039-the-wasm-backend.md b/docs/adr/0039-the-wasm-backend.md
index 76f9f11f..ba8e55ee 100644
--- a/docs/adr/0039-the-wasm-backend.md
+++ b/docs/adr/0039-the-wasm-backend.md
@@ -91,6 +91,14 @@ program:
    zero. (Natively, `i64::MIN / -1` can end otherwise: by `SIGFPE` on
    x86-64.) Tests run WASM builds under Node, which CI installs on all
    three systems; with `NOVA_REQUIRE_NODE=1` a test fails without it.
+
+   **Amended 2026-12-.. (branch `claude/loving-archimedes-frtf5q-67c0`, ADR
+   0073):** a division by zero and `MIN / -1` are no longer traps, native
+   or WASM: each is a panic with a message, checked in MIR, and exits with
+   134 under Node. The shim's trap path stays for a compiler's bug, held by
+   a unit test. One such bug is known: a guard that assigns the local being
+   matched can leave a `match` with no arm to run (ADR 0073 §10), which
+   still ends with `nova: trap: unreachable` and 132.
 9. **WebAssembly's limits are the program's to meet:** a function needing
    more than 50,000 locals, one per value temporary, is refused when it is
    built, naming the function. Structuring recurses once per nested join
diff --git a/docs/adr/0071-the-error-index-and-its-link.md b/docs/adr/0071-the-error-index-and-its-link.md
index 5c4ccd0b..f1df8e6e 100644
--- a/docs/adr/0071-the-error-index-and-its-link.md
+++ b/docs/adr/0071-the-error-index-and-its-link.md
@@ -111,6 +111,12 @@ under ADR 0062's note for 6.7a, which gave 6.7b `std/dom`; 6.7b2 and
 std's site, its outline snapshot, the two READMEs' "Web" lines, and ADR
 0047's and ADR 0064's notes, with gate item 3's `std/dom` part.
 
+**Amended 2026-12-.. (branch `claude/loving-archimedes-frtf5q-67c0`, ADR
+0073):** 6.7 is six pull requests: 6.7a, 6.7b and 6.7b2, merged;
+**6.7c0,** ADR 0073, what Nova accepted or computed that a reference could
+not have described; **6.7c,** the command and `nova.toml` references; and
+**6.7c2,** the language reference, by the user's Q4 of 2026-12-24.
+
 ### 2. The pages (L2, M5, M6)
 
 `docs/errors/<CODE>.md` for each of the 75 emitted codes, and for E0088:
diff --git a/docs/adr/0073-fixes-before-the-references.md b/docs/adr/0073-fixes-before-the-references.md
new file mode 100644
index 00000000..b2545bd2
--- /dev/null
+++ b/docs/adr/0073-fixes-before-the-references.md
@@ -0,0 +1,831 @@
+# ADR 0073 — Fixes before the references
+
+## Status
+
+Accepted (2026-12-..). Branch `claude/loving-archimedes-frtf5q-67c0`
+(`docs/superpowers/specs/2026-12-25-phase-6-7c0-fixes-before-the-references-design.md`,
+which the user approved on 2026-12-25 with R1 to R24, as drafted; plan
+`docs/superpowers/plans/2026-12-25-phase-6-7c0-fixes-before-the-references.md`),
+from `main` at `f42ebda2`, where 6.7b2 is merged (ADR 0072,
+Sakeerin/nova#169). It mends, before the language reference is written,
+what the reference could not have described honestly. There is no draft
+pull request, by the spec's R22; the figures here are local, measured in
+the prototype on one Linux machine from 2026-12-25 to 2026-12-29, and
+name no CI run of this pull request: CI's figures come with the pull
+request (§13). It names `main`'s commits only.
+
+"S0" is the Rust compiler under `crates/`, "N" the Nova compiler under
+`selfhost/`; `MIN` is the smallest `Int`, -9223372036854775808. "B1" and
+the like are the numbers the research for the references gave the
+behaviours it found.
+
+The user's decisions, quoted in the user's words, as the spec's §11
+quotes them; each option's name ends "(แนะนำ)", "recommended", and the
+words after it say what the option read:
+- **From 6.7c's first brainstorm, 2026-12-24:** **Q1** "แก้ก่อนเขียน reference (แนะนำ)"
+  ("fix them before writing the reference"), on division by zero (B1)
+  and a shift past 63 bits (B2) in a release build, in both compilers and
+  in a small pull request of its own (§1, §2). **Q2** "ให้เป็น error ก่อน 1.0 (แนะนำ)"
+  ("make them errors before 1.0"), on `main` returning a value (B4),
+  names twice (B8), open range patterns (B16) and malformed text (B17)
+  (§3, §4, §6, §7). **Q3** "บันทึกไว้ใน backlog (แนะนำ)" ("record them in
+  the backlog"), on B3, B15 and B19: the reference states the limits
+  (§10). **Q4** "สอง PR (แนะนำ)" ("two pull requests"), on 6.7c, the
+  fixes' own not counted: 6.7c, the command and `nova.toml` references,
+  and 6.7c2, the language reference.
+- **From 6.7c0's brainstorm, 2026-12-25:** **P1** "panic พร้อมข้อความ (แนะนำ)"
+  ("a panic, with a message"), on how a division by zero stops, on every
+  backend, which `@test(should_panic)` accepts; `MIN / -1` panics too,
+  and `MIN % -1` is 0 (§1). **P2** "ปฏิเสธใน 6.7c0 (แนะนำ)" ("refuse it in
+  6.7c0"), on `self` not first, twice, or with a type (B9) (§5). **P3**
+  "ขยาย E0403 (แนะนำ)" ("widen E0403"), on B8's code (§4). **P4**
+  "ปฏิเสธทั้งหมดนี้ (แนะนำ)" ("refuse all of these"), on numbers run into
+  words, `1e400`, `pub` where it does nothing, `\u{+41}`, a lone carriage
+  return and `fn f<>()` (§8), while `let self`, `module any::thing` and
+  what `nova check` reads are stated in the reference as they are (§10).
+- **From the spec's review, 2026-12-25,** three questions asked by
+  themselves, since each refuses a program that works today: **R11**
+  "ปฏิเสธ (แนะนำ)" ("refuse"), on `fn a()` beside `fn a(self)` in one
+  `impl` (§4); **R9** "ปฏิเสธด้วย (แนะนำ)" ("refuse it too"), on a
+  documentation example whose `main` returns a value (§3); **R12**
+  "ปฏิเสธทุกแบบ (แนะนำ)" ("refuse every form"), on a method's `self` with a
+  type written, the right one included (§5). And the spec: "อนุมัติ (แนะนำ)"
+  ("approve").
+- **During the prototype, 2026-12-26:** "ขยาย CHILD_LIMIT เป็น 300 วินาทีได้เลย"
+  ("go ahead and extend `CHILD_LIMIT` to 300 seconds") (§12).
+- **From the prototype's reviews,** three questions (§9): the first and the
+  third on faults older than this change, the second on programs that ran
+  right and that the first's mend refuses. **2026-12-26:** "แก้ต้นเหตุใน 6.7c0
+  (แนะนำ)" ("mend the cause in 6.7c0"), on a `match` that had the type `!`
+  though an arm gives a value: the type inference mended in both
+  compilers, with tests on every backend, in this pull request, which
+  grows by it, and with one more section in the spec. **2026-12-28:**
+  "ยอมให้ปฏิเสธ (แนะนำ)" ("let them be refused"), on a closure that never
+  returns, used at two types through `let mut`, a copy, an array or two
+  arguments, which ran and is now E0010; `let die = |m| panic(m)` and `fn
+  die<T>(m: String) -> T { panic(m) }` still work. **2026-12-28:**
+  "แก้ใน 6.7c0 (แนะนำ)" ("mend it in 6.7c0"), on a `match` with guarded arms
+  alone on a value whose type is a type parameter or is not yet known:
+  E0020, where the program died of an illegal instruction.
+- **After the records were read again, 2026-12-29,** two questions.
+  "ยอมให้ปฏิเสธทั้งสองแบบ (แนะนำ)" ("let both kinds be refused"), on a closure
+  that never returns, used at two types through a tuple, a `Some`, a block
+  or an `if`, and on a `Vec`, an `Option` or a `Result` that only
+  `panic(..)` was put in, used at two types: both ran, and are now E0010
+  (§9). And "PR เดียว แยก commit (แนะนำ)" ("one pull request, separate
+  commits"), on a change four to five times the size the spec estimated
+  (§11).
+- **On the prototype's figures, 2026-12-29:** "ยอมรับ และบันทึกเหตุผล (แนะนำ)"
+  ("accept it, and record the reason"), on the spec's stop for a lexer
+  over 5% slower, which its benchmark reached: the time to lex real files,
+  2% to 3% longer, decides, and the benchmark, which measures another
+  thing, goes to the backlog (§10, §13).
+
+That the first of the reviews' three covers a pattern against what never
+returns too, whose value could be lost in the same way, was a reading of it
+made while building, not a further word of the user's. The other refusals
+of §9 follow from its rule, and were not asked about one by one.
+
+The name 6.7c0, and its place before 6.7c and 6.7c2, were made while
+planning and told to the user on 2026-12-24; they are not a choice of
+the user's.
+
+## Context
+
+From `1.0.0` "a program that one 1.x release accepts is accepted by every
+later 1.x release, and does what it did" (`docs/stability.md:10-11`). The
+research for 6.7c's references found that Nova accepts programs a
+reference could not describe honestly, and gives some of them another
+answer in a release build. 6.7c0's own research then read both compilers
+and ran 212 small programs on each: S0 and N accepted and refused the same
+ones, with the same codes, so each fault was in both.
+
+At `f42ebda2`:
+- **`1 / 0`** stopped under `nova run` and `nova build` with an illegal
+  instruction and no message, stopped in WebAssembly with the engine's
+  words, and in `nova build --release` **went on, with a meaningless
+  value,** where LLVM could see enough of it. `MIN / -1` and `7 % 0` were
+  alike, but natively their signal was an arithmetic fault's, SIGFPE (136),
+  not an illegal instruction's (132). `MIN % -1` was 0 everywhere but in a
+  release build, where it could be wrong or stop.
+- **`1 << 65`** was 2 everywhere but in a release build, which printed 1 or
+  a number that looked like an address, new on each run.
+- **`fn main() -> Result<(), String> { Err("disk full") }`** printed
+  nothing and exited 0; `const main: Int = 3` was a whole program.
+- **A name declared twice** in one list of parameters, fields, methods or
+  pattern bindings was accepted, one of the two in silence out of reach.
+- **`fn m(a: Int, self)`** swapped its two arguments in silence; `fn
+  m(self, self)` passed `nova check` and broke code generation; the type
+  in `self: String` was ignored.
+- **`1.. =>`** was the pattern `1`, not "1 and up".
+- **Nine forms of malformed text** were read as if they were whole, one of
+  which dropped an `impl` and all the text to the next item.
+- `0b12` was `0b1`, then `2`; `1e400` was infinite; a `//` comment hid all
+  the code after it in a file whose lines end in a lone carriage return.
+- **A value whose type was not yet known** could be taken for one that
+  never comes, and lost: a loop that should print 4 printed 0, in every
+  build (§9). The prototype's reviews found this one, not the research.
+
+LLVM's `sdiv` and `srem` are undefined for a zero divisor and for `MIN`
+by -1, and `shl` and `ashr` give poison for an amount past 63: that is
+the one cause of the first two.
+
+## Decision
+
+Everything here is in S0 and in N alike, each change in both in one
+commit (ADR 0056 §16), but for the documentation tests, the formatter,
+the language server, the renderer and the playground, which are S0's
+alone. No new error code: five pages of `docs/errors/` change, and the
+codes stay 75.
+
+### 1. An integer division never goes on (Q1, P1, R2 to R7)
+
+For `/`, `%`, `/=` and `%=` on `Int`, on every backend:
+- by zero: a panic, `divide by zero` or `remainder by zero`;
+- `MIN / -1`: a panic, `divide overflow`;
+- `MIN % -1`: 0, the mathematical remainder;
+- anything else as before: `/` truncates toward zero, `%` takes the left
+  operand's sign; `+`, `-`, `*` and unary `-` wrap; `Float` never panics.
+
+**The checks are in MIR** (R2): `check_division`, called by
+`lower_binary` between the operands and the operation, so one place in
+each compiler gives one message on every backend. `/` has two branches:
+`r == 0`, and `(l ^ MIN) | (r ^ -1) == 0`, which holds for `MIN / -1`
+alone; `%` has the first. A divisor written as a literal other than 0 has
+no check (R4), since a literal is never negative; `1 / 0` compiles, and
+panics when it runs. The panic is `RtFunc::Panic`'s, by the `panic_if`
+that `[x; n]`'s length checks use.
+
+**`MIN % -1`** is right in Cranelift and in WebAssembly. LLVM's `srem` is
+undefined there, so both `.ll` emitters give it a divisor of 1 when it is
+-1, by a `select`, with no branch (R5).
+
+**So a division by zero is a checked panic:** `nova: panic: divide by
+zero` on standard error, and an abort's exit status, 134 on Unix and
+under Node, where it was 132 or 136. `@test(should_panic)` accepts it,
+with no change to how `nova test` classifies a result. A hard trap is
+still `TRAPPED`; the fixtures that need one call C's `abort` (R6). The
+WASM shim's trap path stays, for a compiler's bug, and has a test of its
+own (R7).
+
+*Rejected:* a check in each of four backends (four places to keep
+alike); in MIR for native code alone, with WebAssembly's own trap kept
+(two answers to one mistake); a bare trap in the release text (silent;
+P1 decided against it); a check for every literal too (Cranelift and
+WebAssembly have no optimizer that would drop it); Rust's words, "attempt
+to divide by zero" (WebAssembly's users already knew the engine's).
+
+### 2. A shift's amount is taken modulo 64 (Q1, R5)
+
+As three of the four builds had it, a negative amount included: `1 << 65`
+is 2, `1 << -1` is `MIN`. Both `.ll` emitters write `and i64 …, 63`
+before `shl` and `ashr`; MIR, Cranelift and WebAssembly do not change.
+
+### 3. `main` returns nothing (Q2, R8, R9)
+
+**A `main` whose type is not `()` is E0601,** "`main` cannot return a
+value", for an `async fn main` too, whose type is the one inside its
+`Future`. One note says what to write: `eprintln` and `exit(1)` to report
+a failure; for a `main` that returns a `Future` and is not `async`,
+`async fn main()` and `.await`; for a `component main()`, whose view
+nothing would show, another name, mounted from `fn main()`. It is given
+where the E0601 for parameters and generics is, when there is no other
+error.
+
+**A constant named `main` is not the program** (R8): it is renamed out of
+the way with the `main`s of other modules, so the search finds the
+entry's `fn main` or says that there is none.
+
+**A documentation example is a program** (R9): one whose `main` returns a
+value is refused, at its line in the source file. This undoes ADR 0035's
+"what `main` returns is dropped".
+
+*Rejected:* the check in the type checker (an error for a library's
+`main` too); a new code; a warning; giving the value a meaning now,
+which stays possible in 1.x, since no program can rely on its being
+dropped.
+
+### 4. A name declared twice in one list is E0403 (Q2, P3, R10, R11)
+
+E0403 widens from generic parameters and a trait's members to the
+parameters of a function, a method, a component, an `extern` function and
+a closure; a record's fields; an `impl`'s methods; and the names bound in
+one pattern. One error for each later name, at that name, with no note
+and no fix. The alternatives of an or-pattern each bind the same names,
+so `(a, 1) | (1, a)` is right and `(a, a) | (a, a)` is two errors.
+
+**The error changes nothing after it:** the checker goes on as it did,
+with the last parameter and the first field, and a `match`, a `let` or a
+`for` whose pattern has a name twice is still checked for what it misses
+(E0020, E0021, E0022).
+
+**`_`** is right any number of times among parameters and in a pattern,
+where it binds nothing. As a field, a method or a generic parameter `_`
+is a name like any other, which `r._` reads, so twice there is E0403.
+
+**`fn a()` beside `fn a(self)` in one `impl` is refused** (R11), though
+it worked and was no fault by itself: a trait refuses the pair already,
+and so do two `impl`s (E0074).
+
+*Rejected:* a new code; a second label at the first name (the older
+E0403s would want it too).
+
+### 5. `self` comes first, once, and has no type (P2, R12)
+
+In a method, of an `impl` or a trait, P0001 at that `self`: "`self` comes
+first: write it before the other parameters"; "a method has one `self`";
+"`self` takes no type: it is always the type the method is for". A
+function, a component, an `extern` function and a closure may still have a
+parameter named `self`, a name like any other there. The tree keeps the
+`self` as it was written, for an editor; a second `self` is the parser's
+error alone, not E0403 too.
+
+*Rejected:* the rule in the checker; `self: R` allowed where `R` is the
+method's type; the rule for every function.
+
+### 6. A range pattern has both its ends (Q2, R13)
+
+`1..`, `1..=`, `'a'..=` and `1..N` are P0001, "a range pattern needs a
+number or a character at both ends: write `1..=9`, or `n if n >= 1` for
+no upper end"; `1.. =2`, with a space, is no longer read as `1..=2`. The
+text left after the range is still read, so `1..N` and `1.. =2` in a
+`match` give "expected `=>`" too.
+
+**An upper end that starts with `-`,** `1..-1`, has one error of its own,
+at the `-`, wherever the pattern stands: "a pattern has no negative
+numbers: use a guard, such as `n if n >= -5 && n <= -1`". In a `match` it
+was "expected `=>`", and in `let 1..-1 = n` the parser said nothing: it
+read `let 1` and then `-1 = n`, and `nova fmt` wrote the file so. A lower
+end that starts with `-` is refused as before, "expected pattern".
+
+*Rejected:* giving a range with one end its meaning, several hundred
+lines in the two compilers; it can still be added.
+
+### 7. Malformed text is refused (Q2, R14 to R16)
+
+Each P0001, the tree kept as it was and the parser going on from the same
+token, so that most of these give one error. Text left after the place is
+still read, and can give more: `Vec::<Int>::new()` has the two errors it
+had beside the new one.
+
+| Text | Message |
+|---|---|
+| `fn f<T(x: T)` | expected `>` (in type parameters), found … |
+| `<T:>` | expected a trait (after `:`), found … |
+| `<T: A +>` | expected a trait (after `+`), found … |
+| `Int::`, `x::` | expected a name (after `::`), found … |
+| `Int<>` | expected a type (in type arguments), found `>` |
+| `x: Vec<Int>>` | this `>` closes no list of type arguments |
+| `\| X(Int \| Y` | expected `)` (in variant fields), found … |
+| `impl A<Int> for B` | a trait takes no type arguments: write `impl A for B` |
+| `impl [A] for B` | expected a trait's name before `for` |
+| `fn f<>()`, `record R<>` | expected identifier (in type parameter), found `>` |
+
+`nova fmt` refuses each of these files, where it rewrote them in silence;
+`impl Into<String> for Name`, which it formatted, is among them. Of
+`impl [A] for B` that holds for one with no closing `}`, which it dropped;
+a closed one was refused already, with an error at its `}`.
+
+*Rejected:* a code of its own; dropping the item from the tree (more
+errors after one mistake, and the editor's outline would lose it); the
+trait's arguments refused by the checker (truer words, about 80 lines
+more); `<>` refused on `fn` alone.
+
+### 8. Numbers, escapes, carriage returns and `pub` (P4, R17 to R19)
+
+- **A number run into a word,** a letter, a digit that is not one of its
+  own or a `_` straight after it, is one L0001 over the whole run:
+  `0b12`, `5i64`, `1.5e`, and `1.0e1_0`, since an exponent's digits take
+  no `_`. **A number too large** for a `Float`, `1e400`, or for an `Int`
+  says so over the whole number; the `Int`'s was "unexpected character
+  `9`" (B5). The number stays a token, with the value of what came before
+  the word, or the largest `Int` or infinity.
+- **`\u{+41}`** is an invalid escape: the braces take hex digits alone.
+- **A lone carriage return** outside a string's or a character's text is
+  L0001, at the first in the file alone; `//` and `///` comments end at
+  one, so the text after is read. One inside a `/* */` comment counts too.
+  A raw string's broken start has words of its own.
+- **`pub`** on an `import`, an `impl`, a `module` or an `extern` block is
+  P0001 at the `pub`, each with its message.
+
+*Rejected:* one error for each lone carriage return (a thousand for one
+wrong setting); refusing one in a string too (a program that holds one
+works today); one message for every `pub`; quick fixes, which the
+parser's and the lexer's errors have no way to carry (R20).
+
+### 9. What never returns, and a `match` of guarded arms alone
+
+Outside the spec's design. The prototype's review found that an operation
+with an operand that never returns broke a build, and a second review
+found the cause beneath it, older than this change, which could lose a
+value with no message.
+
+**At `f42ebda2`** a value whose type was not yet known could be taken for
+one that never comes. The checker gave a `match` the type `!`, that of
+`panic("x")` and `return`, when no arm had yet shown another type, though
+an arm gave a value; and a variable of inference that met `!` first kept
+it for good. What read such a value was then compiled as code that is
+never reached:
+
+```nova
+fn main() {
+    let mut prev = None
+    let mut last = 0
+    for x in [1, 4, 6].iter() {
+        if prev.is_some() {
+            last = match prev { Some(p) => p, None => panic("none") }
+        }
+        prev = Some(x)
+    }
+    println("${last}")
+}
+```
+
+This printed 0 under `nova run`, under `nova build --release` and in
+WebAssembly; it prints 4. Other programs of the same cause died of an
+illegal instruction, `s = f(7)` with `let f = |v| match v { w => w }`
+among them, or did not build. And a pattern with a variant against what
+never returns, `match panic("x") { Some(v) => v, None => .. }`, gave `v`
+the type that stands for an error already reported, so that a value put
+later in the same place could be lost, silently under `--release`.
+
+**The rule,** in both compilers:
+- **A `match` is `!` only when every arm diverges.** An arm that diverges
+  has no part in what the others' types must agree on. After the last
+  arm, if any diverged, `!` meets the result once, so the order of the
+  arms tells nothing.
+- **`!` binds no variable.** One that is wholly unsolved when `!` meets it
+  is marked, and the value that comes later gives it its type. One that
+  was solved is not marked, nor are its parts: `[panic("x"), None]` is
+  accepted, since `!` comes while the elements' type is unknown, and
+  `[None, panic("x")]` is E0011, since it comes when that is an `Option`
+  of something. An element of a tuple or an array, or an argument of a call
+  through a value, that never returns is a new variable, marked. An `if`
+  marks nothing.
+- **At the function's end,** once all its types are known, a variable still
+  unsolved that was marked, or that is a part of what a marked one was
+  solved to, is `!`. One that `!` never met is E0011, as before.
+- **A pattern against what never returns** takes it for a value of the
+  pattern's own type: what it binds has the type of the value it later
+  stands beside, or `!` when none comes. Whether the arms cover every
+  value is still asked of `!`, which has none, so no arm is missed.
+- **A closure literal** bound by a `let` with no `mut` and no type, that
+  never returns, stands where any type is wanted at each call by its name,
+  as before: `let die = |m| panic(m)`. So it is only when nothing gave it
+  a return type: none is written on it, and no `return` in it is bare or
+  gives a value. Any other closure has one type, and one with a return type
+  written, `|x: Int| -> Int { panic("todo") }`, has that type.
+- **MIR leaves out what cannot happen:** a binary operation with an operand
+  that never returns, and a call, of a function, a method or a closure,
+  with such an argument. What is left of the dead path has a temp of the
+  result's type. A record's field and an annotated `let` whose value never
+  returns are not read. So `a / panic("no")`, `g(a, panic("no"))` and `let
+  n: Int = { println("b"); panic("no") }` run in every build, where each
+  was an internal error under `nova run` at least.
+
+Nothing is lost by the third rule: a value's own type would have solved
+the variable, so at the function's end no value of such a type exists, and
+whatever had asked for the type before then, a method, a field, an
+operator, was refused.
+
+**Refused now,** where `nova check` accepted it:
+
+| Program | Code | Write instead |
+|---|---|---|
+| a closure that never returns, used at two types in any way but calls by the name of a plain `let` that binds it: through `let mut`, a copy, an array, a tuple, a `Some`, a block or an `if`, or as arguments of two types | E0010 | a generic function, `fn die<T>(m: String) -> T { panic(m) }`, or calls by the name of a plain `let` |
+| over a value whose type comes later, read by a `match` with an arm that never returns, such as `match prev { Some(p) => p, None => panic("none") }`: an `if` with no `else`, an outer `match` with a `()` arm, `else { "q" }` where it is an `Int`, `+ 1` where it is a `String` | E0010 | the value's type, `let mut prev: Option<Int> = None`, and what that type asks for, such as `Some(_) => ()` |
+| a `match` with no arm, or one that misses values, or a `let` whose pattern misses some, on such a value | E0020, E0022 | the arms it misses, or a `match` for the `let` |
+| two types for one binding of a pattern against what never returns, or two such patterns, `Some(v)` and `3` | E0010 | one type |
+| two types for one holder that only `!` had met: `o = Some(5)` and `o = Some("s")` after `o = Some(panic("x"))`, or a vector that only `xs.push(panic("x"))` names a type for, given as a `Vec<Int>` and as a `Vec<String>` | E0010 | two values, each with its type |
+| on such a binding, whose type nothing gives: `"${v}"`, `v.len()`, `for i in v`, `v.a`, `v?`, `v.await` | E0013, E0011, E0900, E0014, E0098, E0087 | the type of what is matched, `let r: Option<Int> = panic("x")` |
+| a `match` or a `let` that misses values, on such a binding or on a value only `!` met, once a pattern gives it a type | E0020, E0022 | the arms it misses |
+| a `match` of guarded arms alone, below | E0020 | a last arm with no guard |
+
+Those of the second and third rows `f42ebda2` refuses too, once the
+value's type is written: the error was there, and hidden. The closure's
+row is of programs that ran right, with nothing wrong in them, and the
+user decided it, on 2026-12-28 and, for the other forms, on 2026-12-29.
+Those of the fourth, the sixth and the seventh could run right only in
+code that is never reached.
+
+**The fifth row's could run right too,** also in code that is reached,
+where no value of either type was read out of the holder. `f42ebda2` took
+them only because `!` hid the holder's type. Without the line that puts
+`panic("x")` in, `let xs = Vec::new()`, given to a function of a
+`Vec<Int>` and to one of a `Vec<String>`, is E0010 there too. The user
+decided this kind on 2026-12-29.
+
+**Accepted now,** where it was refused:
+- an empty value, or a closure with a parameter nothing gives a type, put
+  where only `!` had been: `o = Some(panic("x"))`, then `o = Some(None)`,
+  `Some(Vec::new())` or `Some(|k| 1)`;
+- a `match` with an arm that diverges and no arm that gives its result a
+  type: one that gets it later, as in `let t: Int = match x { 0 => {
+  return }, _ => make() }`, and one that nothing ever gives, as on `o`,
+  a bare `None`, in `match o { Some(v) => v, None => panic("none") }`, or
+  on `xs.pop()` of an empty `Vec::new()`;
+- `let (a, b) = panic("x")`, and `for (a, b) in [panic("x")]`;
+- a closure that only panics, given another body later: `let mut f = |x|
+  panic("none")`, then `f = |x| x + 1`, whose result had been `!`.
+
+**A limit, left.** A result that is itself the type parameter of a call,
+where that parameter has a bound, falls to `!`: `match x { 0 => { return },
+_ => make() }`, with `fn make<T: Mk>() -> T`, is E0013 at `make`'s
+declaration and not at the `match`, and no error in a function that
+nothing calls; both were E0011. A type written on the result mends it.
+
+**A message may show** `?0`, or another number, for a type that is not
+known where the message is made, in the place of `!`: "expected `String`,
+found `(?0, Int)`" for `(panic("x"), 1)`.
+
+**A `match` whose arms all have guards is E0020** (the user's second decision
+of 2026-12-28), "non-exhaustive match: pattern `_` not covered", also when the
+value's type is a type parameter or is not known where the `match` ends, as in
+`fn f<T>(x: T, c: Bool) -> Int { match x { w if c => 1 } }`. It was accepted,
+and when every guard was false the program died: of an illegal instruction,
+with no message, in a native build, and in WebAssembly with `nova: trap:
+unreachable`. The rule is exact but in one place. A literal, a range, a variant
+and a tuple each give such a value a type, or are refused against a type
+parameter, so the patterns left are `_`, a name and an or-pattern of these, and
+one arm of them with no guard covers every value. The one place is a value
+whose type falls to `!` only at the function's end, as `never.unwrap()` where
+`never` was given nothing but `Some(panic("x"))`: guarded arms alone on it are
+E0020, though it has no value. A `match` on `panic("x")` itself needs no arm.
+
+*Rejected:* `!` meeting a `match`'s result at each arm that diverges (the
+same arms would be accepted in one order and refused in the other, and a
+type the author forgot would go unreported beside such an arm); never
+letting a variable with a bound fall to `!` (it refuses calls in code that
+is never reached, which run today), or a `match`'s result alone (25 to 35
+lines a compiler, for the limit above alone).
+
+### 10. What stays accepted, and what waits
+
+**Stated in 6.7c2's reference as they are,** by P4 `self` as a name
+outside a method, `module any::thing`, which does nothing, and what `nova
+check` reads; and by the research comments that do not nest; `007` and
+`1_`; `| X()` for a variant with no fields; `import a {b}`; two statements
+on one line; a repeated bound, and `@test` twice.
+
+**The backlog,** none of it changed here:
+- **B3** (Q3): a private trait of one module can make another module's
+  method call ambiguous. **B15:** `nova check` does not end on a program
+  that calls a generic function that calls itself at an ever larger type.
+  **B19:** a closure's parameter does not take its type from where the
+  closure is passed.
+- **An operand that never returns, in the places §9 leaves:** of a unary
+  operator, `-panic("no")`; the value that is indexed, `panic("no")[0]`; as
+  an index, `a[panic("no")]`; as an array's length, `[0; panic("no")]`; and
+  as the callee, `let n: Int = panic("no")(1)`. Each passes `nova check` and
+  fails with an internal error in a native build. In WebAssembly the first
+  two run, and the other three run with `{ return 7 }` in the place of
+  `panic("no")` and fail with `panic("no")`. All are older than this change.
+- **A local is read in place, not copied, when an expression first names
+  it.** With `a` 1, `a + { a = 5; a }` is 10, where left to right gives 6;
+  and a guard that assigns the local being matched changes what the later
+  arms read, so that `match o { Some(v) => 1, None if { o = Some(3); false
+  } => 2, None => 3 }` on `None` finds no arm to run, and dies: of an
+  illegal instruction in a native build, and in WebAssembly with `nova:
+  trap: unreachable`. A `match` on an `Int` takes an arm that is not its
+  value's, in silence. It is so on every backend, and of one cause. Which of
+  the two readings is Nova's is to be decided before 6.7c2 describes the
+  order of evaluation.
+- **`for 1..-1 in xs`** gives more errors than the one at the `-`, for the
+  statements after the loop and the `}` that ends the function, as it did.
+- **`let v: Vec<Int>= e`,** with no space before the `=`, is refused with
+  an error at the `<`: the `>=` is one token.
+- **In an editor,** a second `self` with a parameter after it takes that
+  parameter's type, so the file can show an E0014 beside the P0001. And a
+  second refused number in one `match` can show E0021, where the two keep
+  one value, as `0b12` and `0b13` both keep 1.
+- **After a `.`,** a number run into a word, `t.5x`, gives a second error
+  from the parser.
+- **`cargo bench -p nova-lexer`** lexes the lexer's own `lib.rs`, a Rust
+  text that gives a hundred errors and changes with the lexer, in a loop
+  whose time is as much the allocator's as the lexer's (§13).
+- **A function with thousands of divisions by a variable** reaches
+  WebAssembly's 50,000 locals (ADR 0039 item 9) sooner; only generated
+  code has one.
+- **Two blocks of `nova-spec`** that never parsed fail with other words
+  now: the fifth of `12-TYPESYSTEM.md` and the fourth of
+  `60-EXAMPLES.md`.
+
+### 11. Departures and corrections
+
+**From earlier records:**
+1. **ADR 0008 §2 is reversed on one point:** a division by zero is a
+   checked panic, not a trap (P1). Its classification stands.
+2. **ADR 0039 item 8's example** of a trap, a division by zero, and its
+   note on `MIN / -1` no longer hold.
+3. **ADR 0035's** "what `main` returns is dropped": there is nothing to
+   drop (R9).
+4. **ADR 0005's** reason for scanning every parameter for `self`, that
+   the parser accepts a misplaced one, no longer holds; the scan stays.
+5. **6.7 is six pull requests,** where ADR 0071 §1 has four (Q4, and
+   6.7c0).
+6. **The size:** Q1's option says "a small pull request", and the spec
+   estimated 1,400 to 1,700 lines.
+   The code, tests and pages alone are four to five times that (§13); it
+   stays one pull request, by the user's word of 2026-12-29.
+
+**From the spec,** which the prototype corrected:
+7. **The documentation examples' check** is not in
+   `build_test_program_with`, as §3.3 has it: by then every `main` but the
+   first example's has been renamed. It is `doc_mains_that_return`, in the
+   driver's `FrontendContext::check`, just before that renaming.
+8. **`async fn main() -> Future<()>`** is E0601, with the note on
+   `eprintln` and `exit(1)`; the spec does not name it.
+9. **`_` twice** as a field or an `impl`'s method is E0403, as it was for a
+   generic parameter; the spec says "`_` is never a duplicate" (§4).
+10. **`1.0e1_0` is an error;** the spec says of a number only that "`_` is
+    one of its digits", which holds before an exponent.
+11. **A lone carriage return in a block comment counts;** the spec names
+    line comments and white space.
+12. **What never returns, and guarded arms alone** (§9), are no part of the
+    spec's design. An operation or a call with an operand or an argument
+    that never returns is left out, by the review; the type checker's rule
+    of `!` and E0020 are the user's decisions of 2026-12-26 and 2026-12-28.
+13. **"LLVM drops the `and`"** of a shift by a run-time amount holds only
+    where the amount can be any value: in a loop that it unrolls, where it
+    knows the amount's low bits, it keeps a smaller mask, one instruction.
+14. **One mistake, one error** needed more than the spec's design: an
+    error for something missing is the one "expected …" error at its
+    token, before or after.
+15. **The language server checks a file that has a P0001,** which the
+    spec's §3.5 overlooks: a method's second `self` is left out of E0403's
+    check.
+16. **A `>>` after an expression's `as`** may be a shift, so there it
+    closes no list alone: `x as Int < b >> 1` is a comparison with a shift,
+    refused only for its `as` (E0900). In an `if` or in brackets it was
+    P0001 before.
+17. **A negative upper end** of a range pattern has a message of its own
+    (§6), where the spec's §3.6 has one message for whatever follows the
+    `..`; "write `1..=9`" does not help whoever wrote `1..-1`.
+18. **The pages and notes** are more than the spec's §3.9 lists: E0020's
+    page says that guarded arms alone cover nothing, and
+    `nova-spec/12-TYPESYSTEM.md` has notes in §4.3, §4.5 and §6.2.
+19. **What N changes** is more than the spec's §3.11 lists. For §9:
+    `infer.nova`, `lower.nova`, `typeck_body.nova`, `typeck_call.nova`,
+    `typeck_expr.nova` and `typeck_method.nova`. For the parser's errors:
+    `parse_expr.nova` and `parse_stmt.nova`. For a name twice in a `for`'s
+    pattern: `typeck_for.nova`. For `component main()`'s note: `hir.nova`
+    and `splice.nova`.
+
+**Mended beyond the decisions:** the words for a large `Int` and for a
+raw string's broken start (R17); the operations and the calls that §9
+leaves out, which came before the user's word on their cause, and the
+pattern against what never returns, by a reading of it; the words for a
+negative upper end (§6); `Vec<Vec<Int>>?`, whose `?` went to the inner
+list, so that `nova fmt` wrote another type; `component main()`'s own
+note, a third beside the spec's two, for which `hir::Function` has a new
+field, `is_component`, in both compilers and in neither HIR dump; and a
+lone carriage return in a line that a diagnostic shows, now drawn as a
+space, where it sent a terminal back over the line.
+
+### 12. The differential's limit on a child process
+
+`CHILD_LIMIT`, how long one process that `selfhost.rs` starts may run, is
+300 s, where it was 120 s, by the user's word of 2026-12-26. The test of
+the HIR dumps starts about ten processes at once, each of which checks
+much of N; on the prototype's machine, with four CPUs and slower that day
+than before, they took up to 105 s with N as it was at `f42ebda2`, and
+often passed 120 s beside S0's own. No dump differed, and the count
+of instructions has hardly moved (§13): the limit was near, not the change
+slow. It is there to stop a compiler that loops forever, which 300 s does
+too. ADRs 0051, 0056 and 0057 give 120 s as the limit of their day.
+
+### 13. The figures
+
+All local, on one Linux machine with four CPUs; CI's figures, Windows'
+and macOS's among them, come with the pull request. "Before" is
+`f42ebda2`.
+
+**Instructions executed,** counted by `valgrind`, which the machine's
+load does not move; two runs each, the mean given, but where said. Both
+builds read the same text, N's source and std as at `f42ebda2`, so the
+growth of N itself is not in these figures, nor in the times below:
+
+| | before | after | |
+|---|---|---|---|
+| N, `--release`, checking its own source | 9,479,466,432 | 9,500,246,268 | +0.22% |
+| N, `--release`, building it, to the `.ll` | 12,791,223,306 | 12,645,691,567 | -1.1% |
+| N by `nova build`, unoptimised, checking its own source | 61,376,989,435 | 61,516,636,102 | +0.23% |
+| `std/json`'s `parse`, 5,000 times | 270,614,593 | 270,576,175 | -0.01% |
+| `std/http`'s request heads, six runs | 90,916,705 | 91,111,893 | +0.21% |
+| a loop of `x % y` alone, in `gcd` | 96,189,699 | 118,526,308 | +23.2% |
+| a loop of `i / d`, `d` fixed | 215,343,368 | 215,343,557 | level |
+| a loop of `i % 1000003` | 305,343,600 | 305,343,586 | level |
+| loops of `<<` and `>>`, by a variable, by a literal | 175,343,293, 130,343,594 | 175,343,081, 130,343,381 | level |
+| S0's lexer, all of N's source | 108,662,311 | 111,090,235 | +2.2% |
+| S0's lexer, all of std | 45,440,902 | 47,335,694 | +4.2% |
+| N's lexer, all of N's source | 2,180,060,647 | 2,191,116,945 | +0.5% |
+| N's lexer, all of std | 855,324,321 | 868,302,502 | +1.5% |
+
+- Two runs of one build differ by up to 0.01% for N, 0.2% for `parse`
+  and 2.1% for the request heads, whose maps are seeded anew each run.
+  Why N builds in fewer instructions was not looked into.
+- **`gcd`'s loop** is the worst case, nothing but remainders by a
+  variable: three instructions more for each. No program in the
+  repository has such a loop. Where the divisor does not change in the
+  loop, LLVM moves the check out of it.
+- **A loop whose divisor or amount is a literal** compiles to the same
+  object file, byte for byte, for negative literals and for AArch64 too.
+- **S0's lexer,** with the reading of the file taken off, executes 2.4%
+  more on N's source and 4.8% more on std. The spec's stop of 5% is of
+  time, which follows.
+
+**Time,** before and after, nothing else running:
+- **N, `--release`,** 20 runs of each build, interleaved, in seconds.
+  Checking its own source, the minimum 1.297 and 1.323 (+2.0%), the median
+  1.352 and 1.347 (-0.4%); building it, to the `.ll`, 1.827 and 1.755
+  (-3.9%), 1.895 and 1.904 (+0.5%). One build against itself differs by
+  1.6% and 0.4%, and by 0.4% and 0.5%. The whole build, with clang, ten runs
+  of each: 12.829 and 12.832, 13.399 and 13.496 (+0.7%). No stop.
+- **S0's lexer takes 2% to 3% longer** on real files, each lexed by a
+  fresh process, as `nova` does. The median lap is 2.6% longer on std, in
+  two series of 500 rounds, and 1.8% and 2.8% longer on N's source, in two
+  of 250: about 0.2 ms, and 0.4 to 0.6. One build against itself differs
+  by at most 0.6%.
+- **Its benchmark is over the spec's stop of 5%,** and is accepted, on the
+  user's word of 2026-12-29. `cargo bench -p nova-lexer`, both sides lexing
+  the text of `f42ebda2`, gives 238 to 249 µs before and 355 to 388 µs
+  after, 46% to 59% more in each of 13 pairs; an earlier three, on the
+  same code, were level.
+  - **It measures the allocator,** which gives the end of the heap back
+    to the system after a lap, and takes it again in the next, or does
+    not, by where the heap's blocks happen to lie. With one block of small
+    allocations held before the loop, of ten sizes from none to 120,000
+    bytes, the lexer as it was at `f42ebda2` takes from 262 to 377 µs a
+    lap, and the new one from 316 to 382. At the three sizes where both
+    take 97 to 100 page faults a lap, the old takes 333 to 342 µs and the
+    new 331 to 338.
+  - **Told to keep its memory,** the allocator costs neither a page fault,
+    and the benchmark gives 254 and 251 µs before, 237 and 239 after, 5% to
+    7% less. Fresh processes with the same setting still take 3.1% longer
+    on std, 3.5% on N's source and 7.4% on the benchmark's text.
+  - **The text is Rust,** and gives 103 errors before and 104 after, each
+    now of 40 bytes for 20, since three kinds hold the number's text. N's
+    source and std give none.
+- **The loops,** 20 runs of each, the minimum: `gcd` 29.8 and 35.7 ms
+  (+20%), `i / d` 38.6 and 38.6, the shifts by a variable 22.4 and 22.3.
+  The request heads take 8.1 and 8.4 ms (+2.7%; +3.3% in 40 runs more),
+  one build against itself 0.8%. The other twelve of the 16 programs,
+  nine JSON and HTTP goldens among them, are the same bytes from both
+  compilers.
+- **HTTP,** by `docs/benchmarks/README.md`'s procedure, three runs of
+  each, in requests a second: 49,521, 49,221 and 49,980 before, 50,055,
+  49,375 and 50,161 after, with no error; the generator's own ceiling is
+  342,642. Level: the two servers are the same bytes.
+
+**Sizes,** in bytes, before and after:
+- hello world for WASM, `app.wasm`: 4,120 to 4,516; with `app.js`, gzipped:
+  5,124 to 5,332 (the gate is 30 KB, the spec's stop 8).
+- the counter's `app.wasm`: 40,491 to 41,972.
+- N's `.ll`: 13,046,383 to 13,212,082.
+- N's binary, its new code in it: 7,651,248 to 7,669,048.
+- the playground's module, `wasm-opt` not run: 2,381,223 to 2,392,627;
+  gzipped, 736,257 to 741,226, against the 5,000,000 limit.
+
+**The suite,** against 3,026 passed, 1 failed and 9 ignored in 121
+binaries and doc-test sets at 6.7b2: 3,111, 1 and 9, in 121. The one
+failure, on this machine alone, is an IPv6 test, red before too.
+- `selfhost.rs`, the differential, counted by itself: 73 passed, 3
+  ignored.
+- The differential's cases, more than before: 69.
+- N's own tests, 124 before: 156.
+
+fmt, both Clippy commands, rustdoc under `-D warnings`, `nova fmt --check`
+over `std`, `examples` and `selfhost`, Rust 1.78's check of the workspace,
+and the playground for wasm32 with its Clippy and its Node test: clean.
+`Cargo.lock` unchanged. The bootstrap holds: S1 == S2 == S3, byte for
+byte, and S1 builds the golden suite.
+
+**What never returns** (§9): programs were made at random that put `!`
+where a value's type comes later, the values worked out beforehand. At the
+last change to the rule, 341 functions gave those values, and of 2,100
+others, none of a kind in §9's table, none that `f42ebda2` accepts is
+refused.
+
+**Every program in the repository** was checked, formatted and, where it
+has a `main`, run, natively and as WASM, by the build before and the build
+after, the documentation's blocks among them: 2,891 checked by both, 2,784
+formatted, 969 run. What newly fails, or fails with other words, does so by
+a rule above, and each is a test of the old behaviour or a block that never
+parsed, but for one program that WebAssembly refuses before and after, now
+with five errors fewer (§9). No source of `std/`, `examples/`, `selfhost/`
+or `docs/` had to change for a refusal.
+
+**The size,** lines added and removed from `f42ebda2`, before these
+records and `docs/superpowers` aside:
+- S0's sources, unit tests among them: 1,828 and 342.
+- N's sources: 768 and 211.
+- S0's other tests: 1,605 and 84.
+- N's tests: 729 and 22.
+- the differential's cases: 1,041 and 12.
+- the golden programs: 899 and 23.
+- the pages of `docs/errors/` and their index: 79 and 38.
+- in all: 6,949 and 732.
+
+### 14. The mutants
+
+Each run in the prototype by a script that applies it, runs the checks
+named, and restores the tree, clean after each. **117 mutants, in 259
+runs:** 115 in S0 alone, 113 in N alone and 31 in both compilers at once,
+which only a test of behaviour can catch. 255 are caught, each by a named
+test; the other four, of two mutants, change nothing that can be seen.
+- **The spec's §5.3,** its 28 in 63 forms, 132 runs, all caught. In one
+  compiler, by the differential's dumps of the MIR, the HIR or the tree,
+  and nearly always by that compiler's own tests; but the shim's, the
+  playground's and the documentation tests', which S0 alone has, by their
+  own tests. In both, by the panics' own tests, `int_arithmetic_edges`,
+  `run_drives_an_async_main` for an `async fn main` and, for the `select`
+  and the masks, `release_golden_suite`. Of the 24 rows the spec marks
+  "both", 9 were run in both at once. The other 15, the literal rule
+  dropped, `main`'s check and every refusal of the checker, the parser and
+  the lexer, were not: S0's own tests catch each in S0 alone, so they would
+  catch it in both.
+- **The review's fixes and the parser's inner rules,** 16, 34 runs: an
+  operand that never returns, E0403 beside a pattern's other errors, `>>`
+  after `as`, `Vec<Vec<Int>>?`, one mistake for one error. 33 are caught.
+- **What never returns, and guarded arms alone** (§9), 38, 93 runs: when a
+  type falls to `!`, each place where a part of a value is met, a `match`'s
+  arms, a closure, the calls left out, E0020. 90 are caught.
+
+**The two not caught:**
+- **A method's second `self` given E0403 too,** in N alone: every command
+  of N stops at the parser's error before names are checked. In S0 the
+  language server goes on, and its test catches it.
+- **A trait method's call that does not ask whether its receiver never
+  returns,** in S0, in N and in both: `!` has no such method, so the
+  lowering has given E0013 and returned before the question. The question
+  is redundant in both compilers, and stays.
+
+**Ten runs found a gap,** each now closed by a test, with no change to a
+compiler: a lone carriage return in a block comment, which every test had
+beside another; the memory of an error given, kept after the parser goes
+back; the fall to `!` made before the body meets the return type; a trait
+method's call with an argument that never returns; and, in both compilers
+at once, an array's repeat and a call through a value.
+
+**Held by one kind of test:** in N, 21 of those caught are caught by the
+differential alone, among them the division's checks. So the same fault
+put into both compilers there is for S0's tests and the goldens to find.
+
+### 15. The rule
+
+An operation of Nova's has one result on every backend, and in every
+build, or a panic that names it; a backend whose own operation is
+undefined for a value is given one that is not. What the parser reads as
+a program is whole: text it would have to guess at is refused, with an
+error that says what to write. A name in one list means one thing. A type
+that is not known is not `!`: only what cannot return is compiled as code
+that is never reached, and a `match` whose arms all have guards is refused,
+unless its value never comes. (One `match` can still find no arm: §10's
+guard that assigns the local being matched.) A refusal is made in both
+compilers in one commit, with a case for the differential, and the
+CHANGELOG says what to write instead. The records name `main`'s commits
+only, by 8 characters; no local path, no person's name or email, no model
+identifier.
+
+## Consequences
+
+- **6.7c2's reference** says one thing about arithmetic and `main` for
+  every backend, and its grammar is what the parser holds to.
+- **Programs that built stop building,** each by a rule of §3 to §9 that
+  the CHANGELOG names. Nova is at 0.x, where a minor release may
+  (`docs/stability.md`, "Before 1.0.0").
+- **§9 refuses programs that ran right,** beside those that lost a value:
+  a closure that never returns, used at two types, for which a generic
+  function is what to write; a holder that only `!` had met, used at two
+  types, for which two values are; a branch of the wrong type over a value
+  whose type is found later; and dead code that reads what a pattern binds
+  in what never returns. A type written on the value shows the error where it
+  is.
+- **`@test(should_panic)` accepts a division by zero,** for good.
+- **A division by a variable costs a compare and a branch,** beside a
+  64-bit division. One by a literal other than 0 has no check; one by a
+  negative literal, `x / -3`, has the checks, since its divisor is a `-`
+  and a literal: LLVM folds them away, and Cranelift and WebAssembly keep
+  them.
+- **Free to come later,** each now an addition: a range pattern with one
+  end, re-exports, type arguments on a trait, number suffixes, a `main`
+  that returns a `Result`.
+- **An editor shows P0001** on a path being typed, `Shape::`, beside the
+  completions it offered before.
+- **6.7c follows,** on the user's word, then 6.7c2.
+
+## References
+
+- Spec: `docs/superpowers/specs/2026-12-25-phase-6-7c0-fixes-before-the-references-design.md`
+- Plan: `docs/superpowers/plans/2026-12-25-phase-6-7c0-fixes-before-the-references.md`
+- `docs/phase-6-plan.md` §4's 6.7
+- `crates/nova-mir/src/lower.rs` and `mono.rs`,
+  `crates/nova-codegen-llvm/src/lib.rs`, `crates/nova-lexer/src/lib.rs`,
+  `crates/nova-parser/src/grammar.rs`, `crates/nova-typeck/src/check.rs`
+  and `infer.rs`, and their counterparts in `selfhost/src/`
+- `docs/errors/E0020.md`, `E0403.md`, `E0601.md`, `L0001.md`, `P0001.md`
+- `nova-spec/12-TYPESYSTEM.md` §4.3, §4.5 and §6.2
+- `docs/stability.md`, `CONTRIBUTING.md` (the two compilers' rule)
+- ADRs 0005, 0008, 0035 and 0039 (each amended here), 0056 §16, 0060 (the
+  bootstrap), 0065 (the fixes before the freeze), 0071 §1 (6.7's pull
+  requests)
diff --git a/docs/phase-6-plan.md b/docs/phase-6-plan.md
index 5d2027d7..b781916c 100644
--- a/docs/phase-6-plan.md
+++ b/docs/phase-6-plan.md
@@ -920,6 +920,43 @@ snapshot 80; `nova doc` takes about 0.15 s more for the second analysis.
 ADR 0072 records the departures and the figures, each measured in the prototype
 on Linux on 2026-12-23. This plan's `path:line`s stay `4fe11d55`'s.
 
+**Amended 2026-12-.. (6.7c0, branch `claude/loving-archimedes-frtf5q-67c0`,
+ADR 0073; spec
+`docs/superpowers/specs/2026-12-25-phase-6-7c0-fixes-before-the-references-design.md`):**
+6.7 is six pull requests, in order: 6.7a, 6.7b and 6.7b2, as above;
+**6.7c0,** fixes before the references; **6.7c,** the command and
+`nova.toml` references; **6.7c2,** the language reference, with its
+coverage and grammar tests. 6.7c's split is the user's Q4 of 2026-12-24;
+6.7c0 is what the research for the references found, which the user's Q1,
+Q2 and P1 to P4 have mended first, since from `1.0.0` a program that one
+release accepts stays accepted. Gate item 3's references (`:54-58`) are
+6.7c's and 6.7c2's.
+
+6.7c0 is done, in both compilers: an integer division by zero and
+`MIN / -1` panic with a message, and `MIN % -1` is 0, on every backend,
+where a release build went on with a meaningless value; a shift's amount
+is taken modulo 64 in a release build too; `main` returns nothing, and is
+no constant (E0601); a name declared twice in one list is E0403; a
+method's `self` comes first, once and untyped, a range pattern has both
+its ends, and malformed text is refused (P0001); so are a number run into
+a word, one too large and a lone carriage return (L0001). Outside the
+spec's design, by the user's decisions of 2026-12-26 and 2026-12-28: a
+value whose type is not yet known is no longer taken for one that never
+comes, which could lose it with no message, and a `match` whose arms all
+have guards is E0020 whatever its value's type, unless the value never
+comes (ADR 0073 §9). No code is new. B3, B15 and B19 stay in the backlog,
+by Q3. A loop of nothing but remainders by a variable takes 23% more
+instructions, and one by a literal none.
+The compiler written in Nova checks its source as it was at `f42ebda2` in
+0.2% more instructions. The Rust compiler's lexer takes 2% to 3% longer on
+real files; its benchmark, which measures the allocator more than the
+lexer, is over the spec's stop of 5%, and the user accepted it (ADR 0073
+§13). The change adds 6,949 lines and removes 732, these records aside,
+where the spec estimated 1,400 to 1,700 in all.
+ADR 0073 records the departures, the figures and the backlog, measured in
+the prototype on Linux from 2026-12-25 to 2026-12-29. This plan's
+`path:line`s stay `4fe11d55`'s.
+
 ### 6.8 — The book, and the site on GitHub Pages
 - **Goal:** the tutorial site, hosting the docs and the playground.
 - **Deliverables:** `nova-doc` renders a book from
diff --git a/nova-spec/00-MASTER-SPEC.md b/nova-spec/00-MASTER-SPEC.md
index effeb471..b586ec77 100644
--- a/nova-spec/00-MASTER-SPEC.md
+++ b/nova-spec/00-MASTER-SPEC.md
@@ -1080,6 +1080,20 @@ examples are built for WebAssembly by a test, and its outline is among
 the stability snapshots. This meets §7's documentation of the new public
 surface for `std/dom`, which ADR 0047 left to its source.
 
+**Amended 2026-12-.. (branch `claude/loving-archimedes-frtf5q-67c0`, ADR
+0073):** 6.7c0, fixes before the references
+(`docs/superpowers/specs/2026-12-25-phase-6-7c0-fixes-before-the-references-design.md`),
+is done, and 6.7 is six pull requests: 6.7c is the command and
+`nova.toml` references, and 6.7c2 the language reference. In both
+compilers, integer division by zero panics on every backend, a shift's
+amount is taken modulo 64, `main` returns nothing, and text that the
+parser and the lexer read by guessing is refused, as is a name declared
+twice in one list. A value whose type is not yet known is no longer taken
+for one that never comes, and a `match` whose arms all have guards is
+refused whatever its value's type, unless the value never comes (added
+2026-12-..). The companions' notes say what each means
+for their text.
+
 ---
 
 ## 4. Files in This Spec Bundle
diff --git a/nova-spec/10-LEXER.md b/nova-spec/10-LEXER.md
index a5839eea..60dc6a2b 100644
--- a/nova-spec/10-LEXER.md
+++ b/nova-spec/10-LEXER.md
@@ -55,6 +55,16 @@ CHAR_LIT      — 'a', '\n', '\u{1F600}'
 RAW_STRING    — r"raw\nstring", r#"with "quotes""#
 ```
 
+**Amended 2026-12-.. (branch `claude/loving-archimedes-frtf5q-67c0`, ADR
+0073):** a number ends where its digits end, and a letter, a digit that is
+not one of its own or a `_` straight after it makes the whole run an
+invalid number: `0b12`, `0XFF`, `5i64`, `1.5e`. `_` may stand among an
+integer's digits and a float's before its exponent, and not in an
+exponent: `1.0e1_0` is invalid. `1..5`, `1.max(2)` and `t.0.1` are as
+before. An integer past 9223372036854775807 and a float that is not
+finite, `1e400`, are errors; `1e-400` is 0. `\u{…}` takes hex digits
+alone, one or more, which must be a character's code.
+
 ### 2.4 Identifiers
 ```
 IDENT         — [a-zA-Z_][a-zA-Z0-9_]*
@@ -158,6 +168,20 @@ the file. Until 3.1 an unterminated `/*` silently commented out the rest of
 the file (`docs/superpowers/specs/2026-10-07-phase-3-1-formatter-design.md`
 §3.3).
 
+**Amended 2026-12-.. (branch `claude/loving-archimedes-frtf5q-67c0`, ADR
+0073):** `InvalidNumberLiteral`, which until now meant only a raw
+string's broken start, is a number run into a word, and holds its text.
+New: `InvalidRawString`, an `r` and `#`s with no `"` after them;
+`IntTooLarge` and `FloatTooLarge`, each with its text; and
+`LoneCarriageReturn`, a carriage return with no line feed after it,
+outside a string's and a character's text, reported at the file's first
+alone. A `//` or `///` comment ends at one, so it hides no text; a
+`/* */` comment goes on to its `*/`. A number that is an error stays a
+token, so that the parser gives no second error for it but after a `.`.
+`docs/superpowers/specs/2026-12-25-phase-6-7c0-fixes-before-the-references-design.md`
+§3.8 has the messages. `UnterminatedInterpolation`, which the list above
+never had, is older.
+
 ---
 
 ## 7. Tests Required
diff --git a/nova-spec/11-PARSER.md b/nova-spec/11-PARSER.md
index 502ac51c..b756c36b 100644
--- a/nova-spec/11-PARSER.md
+++ b/nova-spec/11-PARSER.md
@@ -353,6 +353,37 @@ usual. A record field, a variant and an `extern` block's function take
 docs only, as before. `FunctionSig`, a trait's required method, gains
 `attrs`, which an `extern` block's function leaves empty.
 
+**Amended 2026-12-.. (branch `claude/loving-archimedes-frtf5q-67c0`, ADR
+0073):** the parser holds to the grammar above where it had read text by
+guessing
+(`docs/superpowers/specs/2026-12-25-phase-6-7c0-fixes-before-the-references-design.md`
+§3.5 to §3.8). Each of these is P0001, and most were never in the grammar:
+a list of type parameters without its `>`, or empty, `<>`; a `:` or a `+`
+with no trait after it; a path that ends in `::`, but an import's before
+its `{`; empty type arguments, `Int<>`; a `>` that closes no list; a
+variant's fields without their `)`; type arguments on an `impl`'s trait,
+whose `trait_path`, never defined above, is a `path`; anything but a name
+for that trait; and a range pattern with one end, `1..`, or with a
+negative upper end, `1..-1`, each with its message. `pub` before an
+`import`, an `impl`, a `module` or an `extern` block is P0001 too. A
+bound has no type arguments, though `trait_bound` gives it some: `<T:
+A<Int>>` is P0001, as it was. A comma after the last type parameter,
+`<T,>`, is accepted, as in `params`. The tree is as it was in every case,
+and the parser goes on from the same token, so most of these give one
+error. Text left after the place is still read, and can give more: `1..N`
+gives "expected `=>`" too, and `Vec::<Int>::new()` the two errors it had.
+`param`, as it is built, with a method's `self` first, once, and with no
+type:
+
+```ebnf
+param       = [ "mut" ] ident ":" type
+            | [ "mut" ] "self" ;     (* a method's first parameter alone *)
+```
+
+In a function, a component, an `extern` function or a closure, `self` is a
+name like any other. A `?` after a type that ends in `>>` belongs to the
+outer list: `Vec<Vec<Int>>?` is `(Vec<Vec<Int>>)?`.
+
 ---
 
 ## 3. AST Node Definitions (Rust)
diff --git a/nova-spec/12-TYPESYSTEM.md b/nova-spec/12-TYPESYSTEM.md
index 1c62678b..77e77a24 100644
--- a/nova-spec/12-TYPESYSTEM.md
+++ b/nova-spec/12-TYPESYSTEM.md
@@ -151,6 +151,22 @@ Standard Robinson:
 - `Record(d, args1) = Record(d, args2)` → unify args pairwise
 - Otherwise → mismatch error
 
+**Amended 2026-12-.. (branch `claude/loving-archimedes-frtf5q-67c0`, ADR
+0073):** `!` unifies with every type and binds no variable. `Var(v) = !`
+leaves `v` to the value that comes later, and marks it when it is wholly
+unsolved; §4.5 says what becomes of a marked one. An element of a tuple or
+an array, or an argument of a call through a value, that never returns
+goes into the larger type as a new marked variable, so no type is built
+with `!` inside it. A `match` has the type `!` only when every arm
+diverges; an arm that diverges is left out of the arms' unification, and
+after the last arm, if any diverged, `!` meets the result once, so the
+arms' order says nothing. The patterns of a `match` and of a `let` whose
+value never returns see a marked variable too; whether they cover every
+value is still asked of `!`. A closure literal that never returns, bound by
+a `let` with neither `mut` nor a type, and given no return type by an
+annotation or a `return`, stands where any type is wanted when it is called
+by its name; any other closure has one type.
+
 ### 4.4 Generalization (limited)
 - Functions are explicitly generic (no let-polymorphism for closures)
 - Top-level fn signatures fully annotated
@@ -162,6 +178,13 @@ After unification, unresolved numeric variables default:
 - Float literal var → `Float`
 - Otherwise unresolved → "cannot infer type" error with annotation suggestion
 
+**Amended 2026-12-.. (branch `claude/loving-archimedes-frtf5q-67c0`, ADR
+0073):** before that error, at the function's end, a variable that `!` met
+(§4.3) and that nothing solved becomes `!`, and so does each unsolved part
+of what a marked variable was solved to: no value has such a type. A
+variable `!` never met is E0011 as above. A message made before the
+function's end may show an unsolved variable as `?0`.
+
 ---
 
 ## 5. Traits & Resolution
@@ -233,6 +256,14 @@ match opt {
 }
 ```
 
+**Amended 2026-12-.. (branch `claude/loving-archimedes-frtf5q-67c0`, ADR
+0073):** an arm with a guard covers nothing, whatever the value's type. A
+`match` whose arms all have guards is E0020 also on a value whose type is
+a type parameter, or is not known where the `match` ends: it was accepted,
+and a program died there when every guard was false. One arm with no guard
+covers such a value, since its pattern can only be `_`, a name or an
+or-pattern of these. What never returns needs no arm.
+
 ### 6.3 Refutability
 - `let pattern = expr` requires irrefutable pattern (or `let else` form — v2)
 - `match` arms can be refutable
@@ -317,6 +348,8 @@ types differ.
 | E0105 | One of std's inherent methods hides a program's trait method of the same name; a warning (added 2026-10-29, Phase 5.0c) |
 | E0106 | A use, outside its module, of an item marked `@deprecated`, the note in the message; a warning (added 2026-12-03, Phase 6.3) |
 | E0107 | `@deprecated` where it cannot go, twice, on an item that is not public, or without one non-empty string as its note (added 2026-12-03, Phase 6.3) |
+| E0403 | A name declared twice in one list (row added 2026-12-.., Phase 6.7c0; the code is older) |
+| E0601 | A missing or invalid `main` function (row added 2026-12-.., Phase 6.7c0; the code is older) |
 | L0001 | Any lexical error: an unexpected character, an unterminated string, interpolation or block comment, an invalid escape or numeric literal (row added 2026-10-31, Phase 5.1b; the code is older) |
 | P0001 | Any syntax error but P0002: expected one thing, found another; an unexpected end of file; chained comparisons (row added 2026-10-31, Phase 5.1b; the code is older) |
 | P0002 | This is nested too deeply (more than 128 levels): a parser code, beside P0001, any other syntax error, and L0001, any lexical error (added 2026-10-31, Phase 5.1b; `11-PARSER.md` §5) |
@@ -486,6 +519,22 @@ ends with a link to its code's page. E0003, E0030, E0031, E0040 and
 E0050 in the table above were never emitted by any release, so they
 have no page.
 
+**Amended 2026-12-.. (branch `claude/loving-archimedes-frtf5q-67c0`, ADR
+0073):** two codes older than their rows
+(`docs/superpowers/specs/2026-12-25-phase-6-7c0-fixes-before-the-references-design.md`
+§3.3, §3.4). **E0403** was for generic parameters, a trait's members and
+an associated type bound twice; it is now for each later name of one
+spelling in any one list: the parameters of a function, a method, a
+component, an `extern` function or a closure, a record's fields, an
+`impl`'s methods (`fn a()` beside `fn a(self)` included), and the names
+one pattern binds. `_` among parameters and in a pattern binds nothing
+and is never one; the alternatives of an or-pattern are each a list of
+their own. Nothing else changes: the checker goes on with the last
+parameter and the first field. **E0601** is a program with no `fn main`, a
+constant of that name not being one; a `main` that is generic or takes
+parameters; and, new, one whose type is not `()`, an `async fn main`'s
+being the type inside its `Future`.
+
 ---
 
 ## 9. Examples — Test Cases
diff --git a/nova-spec/14-CODEGEN.md b/nova-spec/14-CODEGEN.md
index cf79a025..8f201d4a 100644
--- a/nova-spec/14-CODEGEN.md
+++ b/nova-spec/14-CODEGEN.md
@@ -99,6 +99,19 @@ a known limit. The `.ll` dump's case is
 `cases/mir/ll_a_float_remainder.nova`, and no case of the differential's
 gives `(Ll error "…")` now.
 
+**Amended 2026-12-.. (branch `claude/loving-archimedes-frtf5q-67c0`, ADR
+0073):** an `Int` operation has one result on every backend
+(`docs/superpowers/specs/2026-12-25-phase-6-7c0-fixes-before-the-references-design.md`
+§3.1, §3.2). MIR checks each `/` and `%` whose divisor is not a literal
+other than 0: by zero, and for `/` `MIN` by -1, is `RtFunc::Panic`, before
+the operation, so Cranelift's and WebAssembly's own traps are never
+reached. Both `.ll` emitters write `icmp eq i64 …, -1` and `select i1 …,
+i64 1, i64 …` before `srem`, whose result for `MIN` by -1 LLVM leaves
+undefined and Nova has as 0, and `and i64 …, 63` before `shl` and `ashr`,
+whose amount Nova takes modulo 64, as Cranelift and WebAssembly do. A
+binary operation with an operand that never returns, and a call with such
+an argument, are not written: MIR leaves each a temp of the result's type.
+
 **Amended 2026-11-20 (branch `claude/loving-archimedes-frtf5q-55b`, ADR
 0059):** the self-hosted compiler runs `clang` as `nova build --release`
 does, on Linux and macOS: `selfhost build` writes `<out>.nova.ll` beside
diff --git a/nova-spec/20-STDLIB.md b/nova-spec/20-STDLIB.md
index b55227a5..fa5153cd 100644
--- a/nova-spec/20-STDLIB.md
+++ b/nova-spec/20-STDLIB.md
@@ -2433,6 +2433,13 @@ satisfy `should_panic`, which is why it replaces the earlier example above.
 See `docs/adr/0008-attributes-and-test-isolation.md` §2 for the full
 classification rule and the measurement behind it.
 
+**Amended 2026-12-.. (branch `claude/loving-archimedes-frtf5q-67c0`, ADR
+0073):** an integer division by zero is a checked panic now, on every
+backend: it writes `nova: panic: divide by zero` (`remainder by zero` for
+`%`, and `divide overflow` for the smallest `Int` by -1), and satisfies
+`should_panic`. The rule is as it was; what does not satisfy it is a hard
+trap, such as C's `abort` called through an `extern` block.
+
 `assert_throws` is **not implemented, and cannot be, under this compiler's
 test isolation.** The runtime has no unwinding anywhere — a panic calls
 `std::process::abort()` directly (`nova_rt_panic_str`) — so there is no way
````

- [ ] **Step 3: The day** (decision 18). The block carries the placeholder
  `2026-12-..` in twenty places; each takes the day of this commit, in UTC:

  ```sh
  bash "$X/redate.sh" "$(date -u +%F)" > "$X/t12-redate.txt"; grep -c 'FAILED' "$X/t12-redate.txt"; tail -n 1 "$X/t12-redate.txt"
  ```

  Expected: `0` and `redate: ok 20 places, 23 history`. The log names each
  place with its day and each line of history, 39 lines in all.
- [ ] **Step 4: The records' checks.** Each a command of its own. **`BASE73`
  is never exported:** `recchk73.py` and `redate.sh` both read it, and mean
  different commits by it. Before the commit `recchk73.py` needs none, since
  it compares with `HEAD`, Task 11's commit; `PLACEHOLDER_OK`, which it also
  reads, was for the split's undated form and is not used here:

  ```sh
  bash "$X/redate.sh" --check 2026-01-01 | tail -n 1; bash "$X/redate.sh" --check "$(date -u +%F)" | tail -n 1
  python3 -I "$X/recchk73.py" | tail -n 2
  python3 -I "$X/cites73.py" | tail -n 2
  RECORD="$P/s65-answers.md" python3 -I "$X/thai73.py" | tail -n 1
  python3 -I "$X/diffrule73.py"
  bash .github/scripts/release-notes.sh Unreleased CHANGELOG.md | wc -l
  diff <(git show afca12ae:CHANGELOG.md | sed -n '/^## \[0\.5\.0\]/,$p') <(sed -n '/^## \[0\.5\.0\]/,$p' CHANGELOG.md) && echo "0.5.0 and before: unchanged"
  ```

  Expected:
  - `redate: FAILED`, as a wrong day must, then `redate: ok 20 places, 23
    history`;
  - `recchk: 1142 lines read, 5 hex words, 17 branch names (the records'), 1
    pull request references, 4 names built, 0 pending, 0 date placeholders;
    files [...]`, the fourteen, and `recchk: ok`;
  - ``later `docs/superpowers/plans/2026-12-25-phase-6-7c0-fixes-before-the-references.md`:
    present`` (this plan) and `cites: ok 2, paths 21, sections 16`;
  - `thai: ok 19`;
  - `diffrule: afca12ae..the working tree: 182 files: N's tests 7, S0's tests
    19, N 24, S0 20, cases 76, goldens 16, pages 6, records 14`, the cases'
    line as in Step 1, and `diffrule: ok 182 files`;
  - `363`, the lines of the next release's notes (267 at `f42ebda2`), and
    `0.5.0 and before: unchanged`.

  The split's last lines were the same, and this draft ran Steps 1 to 5's
  scripts on a copy of the tree, dated and committed there. If the second
  `--check` says `FAILED` because the day turned since Step 3, Step 3 and
  this step run again. Another line: stop, and ask the main session.
- [ ] **Step 5: The close.** One test alone reads one of the fourteen files:
  `security`, for the lines that the security pages cite in
  `docs/phase-6-plan.md`. It and the others that read the repository's
  documents run first by themselves, since they take seconds; then the close
  (Conventions), whose last call is `commit` alone:

  ```sh
  build t12
  pick t12-docs "27 0 0 3" --test errors --test security --test stability
  checks t12
  ntests t12 "156 0"
  S3 t12 "3111 1 9 121"
  SH3 t12
  commit t12 "docs: ADR 0073, and the notes for 6.7c0"
  ```

  Expected: `t12 build: exit 0, 0 warnings`, with nothing to compile
  but `nova-playground`, which every `build` compiles again (`cargo build` and
  `cargo test --no-run` undo each other's build of it); each `ok`, the suite's figures Task 11's; ` 14 files changed, 1142
  insertions(+)`, and nothing left. Then, in one call:

  ```sh
  D=$(TZ=UTC git log -1 --date=format-local:%Y-%m-%d --format=%ad); echo "$D"; bash "$X/redate.sh" --check "$D" | tail -n 1
  BASE73=HEAD~1 python3 -I "$X/recchk73.py" "$X/msg-t12.txt" | tail -n 1
  git diff --stat 624f9812 HEAD -- . ':(exclude)docs/superpowers' | tail -n 1
  ```

  Expected: the commit's day and `redate: ok 20 places, 23 history`; `recchk:
  ok`, the message read with the records; and ` 13 files changed, 20
  insertions(+), 20 deletions(-)`: the twenty dated lines alone, since Step 2
  found nothing else to differ (the CHANGELOG has no day of its own).
  **If the day turned between Step 3 and the commit,** the first check prints
  `redate: FAILED`: the places take the commit's own day, which an amend
  keeps, and the three lines above run again:

  ```sh
  bash "$X/redate.sh" "$(TZ=UTC git log -1 --date=format-local:%Y-%m-%d --format=%ad)" | tail -n 1
  git add -A; git status --short
  git commit --amend -qF "$X/msg-t12.txt"; git status --short
  ```

  Expected: `redate: ok 20 places, 23 history`; thirteen `M`; nothing.
  The replay printed each line as here, `7facb855`, on one day, 2026-12-31,
  so without the amend: `t12-docs` 9 s, `S3` 7m14, `SH3` 4m11. The turned day
  was run apart, before the commit and between Steps 3 and 4: each line as
  here.


### Task 13: Verification at the last commit, the mutants, the review, the pull request and the merge

**Files:** none in the repository but the review's fixes (Step 8) and a fix
that this pull request's CI calls for (Step 10), each a commit of its own.
Everything else is under `$P/exec67c0/`, which the functions call `$X`.
Steps 1 to 6 are the executor's; Steps 7 and 9 to 11 are the main session's.

- [ ] **Step 1: The mutants' script** (decision 16), written now so that
  its check stands before the long runs:

```sh
cat > "$P/exec67c0/mutants73.py" <<'NOVA_67C0_EOF'
#!/usr/bin/env python3
"""mutants73.py --list | --check
mutants73.py [--tag T] [--clean] spec | all | --files PATH... | ID[.S|.N|.B]...

Phase 6.7c0's mutants: spec section 5.3's 28 rows (`spec`: 63 mutants, the ids
that begin with a digit, 132 sides) and the reviews' and what never returns
(`all`: 117 mutants, 259 sides). `--files` picks every mutant that edits one of
the files named. Run from the repository's root, in the foreground, with the
env file sourced, one call after another until it says `mutants: ok`.

An entry: id, what, S (edits of S0), N (edits of N), and the checks: `diff` (a
test of selfhost.rs, for S alone and N alone), `unit` ((selection, filter),
S0's own tests), `both` ((selection, filter, env), a test of behaviour with
both edits made). An edit is (path, old, new), `old` occurring once, or (path,
old, new, k, n): the k-th of n. `--check` says whether each still applies.

A side is run so: the tree checked clean, or the script stops; the temporary
directory emptied, only when it is the executor's own; the disk read, a stop
under 6,451 MiB; the edits made; the checks run; the files restored by `git
checkout --`; the tree checked clean again. "caught" needs a non-zero exit and
a named test that FAILED (a crate that does not compile is a fault of the
mutant, said as BUILD). Its line goes to $OUT/results-T.txt (T is `last` if no
tag is given), its log to $OUT/T-ID.log. A side that T's file already holds is
not run again; no side begins after 420 s, and one that meets the call's end
(585 s) is restored, not written, and run by the next call. `--clean` runs each
check once with no edit, which must pass. The last line is `mutants: ok`,
`mutants: FAILED` or `time: stopped, N left`; exit 0, 1 or 2."""
import os, re, shutil, subprocess, sys, time

P = os.environ["P"]
OUT = os.path.join(P, "exec67c0", "mut")
TMP = os.path.join(P, "exec67c0", "tmp")
MIN_MIB, LAST_START, CALL, RUN = 6451, 420, 585, 300
START = time.time()
# Not caught, and they change nothing that can be seen (ADR 0073 section 14).
EQUIVALENT = {"N8r.B", "N8r.N", "N8r.S", "R3.N"}

LOW, LCALL = "crates/nova-mir/src/lower.rs", "selfhost/src/lower_call.nova"
MONO, NMONO = "crates/nova-mir/src/mono.rs", "selfhost/src/mono.nova"
LL, NLL = "crates/nova-codegen-llvm/src/lib.rs", "selfhost/src/emit_ll.nova"
SHIM = "crates/nova-codegen-wasm/src/shim/run.js"
DRV, PLAY = "crates/nova-driver/src/lib.rs", "crates/nova-playground/src/lib.rs"
CHK, PAT = "crates/nova-typeck/src/check.rs", "crates/nova-typeck/src/check/patterns.rs"
NTY, NTT, NTR = "selfhost/src/typeck.nova", "selfhost/src/typeck_ty.nova", "selfhost/src/typeck_traits.nova"
NCL, NPA = "selfhost/src/typeck_closure.nova", "selfhost/src/typeck_pattern.nova"
GR = "crates/nova-parser/src/grammar.rs"
NPI, NPP, NPT = "selfhost/src/parse_item.nova", "selfhost/src/parse_pattern.nova", "selfhost/src/parse_type.nova"
NPE, NPR = "selfhost/src/parse_expr.nova", "selfhost/src/parser.nova"
INF, NIN = "crates/nova-typeck/src/infer.rs", "selfhost/src/infer.nova"
NTB, NTC, NTE, NTM = "selfhost/src/typeck_body.nova", "selfhost/src/typeck_call.nova", "selfhost/src/typeck_expr.nova", "selfhost/src/typeck_method.nova"
LX, NLX = "crates/nova-lexer/src/lib.rs", "selfhost/src/lexer.nova"
REN = "crates/nova-diagnostics/src/render.rs"

AST = "the_fixed_cases_agree"
HIR = "the_hir_dumps_agree_on_the_cases_with_windows_line_endings"
MIR = "the_mir_dumps_agree_on_the_cases_with_windows_line_endings"
UMIR = (["-p", "nova-mir", "--test", "lower_tests"], "")
ULL = (["-p", "nova-codegen-llvm", "--test", "ir_tests"], "")
UPAR = (["-p", "nova-parser", "--test", "parser_tests"], "")
ULEX = (["-p", "nova-lexer", "--test", "lexer_tests"], "")
UTY = (["-p", "nova-typeck", "--lib"], "twice")
UNEV = (["-p", "nova-typeck", "--lib"], "never_tests infer::")
UGRD = (["-p", "nova-typeck", "--lib"], "never_tests pattern_tests")
CLANG = {"NOVA_REQUIRE_CLANG": "1", "NOVA_CLANG": "clang-18"}
RT = ["--workspace", "--test", "run_tests"]
def G(f, env=CLANG): return (RT, f, env)

NEVB = (RT, "never_before_a_value match_before_its_type an_argument_that_panics", {})

TRAP_S = """        let trap_b = self.new_block();
        let ok_b = self.new_block();
        self.terminate(Terminator::Branch { cond: %s, then_: trap_b, else_: ok_b });
        self.switch_to(trap_b);
        self.terminate(Terminator::Trap);
        self.switch_to(ok_b);
"""
TRAP_N = """        let trap_%s = self.new_block()
        let ok_%s = self.new_block()
        self.terminate(TermBranch(%s, trap_%s, ok_%s))
        self.switch_to(trap_%s)
        self.terminate(TermTrap)
        self.switch_to(ok_%s)
"""
S_ZERO, S_OVER = "        self.panic_if(by_zero, words);\n", '        self.panic_if(overflows, "divide overflow");\n'
N_ZERO = '        self.panic_if(by_zero, if is_div { "divide by zero" } else { "remainder by zero" })\n'
N_OVER = '        self.panic_if(overflows, "divide overflow")\n'
tn = lambda t, v: TRAP_N % (t, t, v, t, t, t, t)
CR_S = """            if src[self.pos] == b'\\\\' {
                self.pos += 1;
                if self.pos >= src.len() {
                    return Err(LexError::UnterminatedString(self.span(start, self.pos)));"""
CR_N = """            if src.byte_at(self.pos) == BACKSLASH {
                if self.pos > run { buf.push(src.byte_slice(run, self.pos)) }"""

S_MET = """            (Ty::Var(v), Ty::Never) | (Ty::Never, Ty::Var(v)) => {
                self.met_never.push(*v);
                true
            }
"""
N_MET1 = "            (TyVar(v), TyNever) => {\n                self.met_never.push(v)\n                true\n            }\n"
N_MET2 = "            (TyNever, TyVar(v)) => {\n                self.met_never.push(v)\n                true\n            }\n"
S_BODY = "        let body = self.check_block(&mut fcx, &f.body.value, f.body.span);\n"
N_BODY = "        let body = self.check_block(fcx, f.body.value, f.body.span)\n"
S_ANY = "        if some_diverge {\n            fcx.icx.unify(&result_ty, &Ty::Never);\n        }\n"
N_ANY = "        if some_diverge { let _ = fcx.icx.unify(result_ty, TyNever) }\n"
S_DIV, N_DIV = "let result_ty = if diverges { Ty::Never } else { result_ty };", "let ty = if diverges { TyNever } else { result_ty }"
N_GRD = "for ap in arm_pats.iter() { if !ap.guarded { return } }"
N_ROOT = """    fn root_any(self, v: Int, tys: Vec<Ty>) -> Bool {
        for t in tys.iter() {
            match self.shallow_resolve(t) {
                TyVar(w) => if w == v { return true }
                _ => ()
            }
        }
        false
    }

"""

def pub_s(tok, msg): return (GR, "            Token::%s => %s,\n" % (tok, msg), "            Token::%s => return,\n" % tok)
def pub_n(tok, msg): return (NPI, "            %s => %s\n" % (tok, msg), "            %s => return\n" % tok)
IMP, IMPL_ = '"an import cannot be `pub`: Nova has no re-exports"', '"an impl block cannot be `pub`: mark its methods `pub`"'
MOD_, EXT = '"a module declaration cannot be `pub`"', '"an extern block cannot be `pub`: write a `pub fn` that calls its function"'

def m(id, what, S=None, N=None, diff=None, unit=None, both=None):
    return dict(id=id, what=what, S=S, N=N, diff=diff, unit=unit, both=both)

FORM = lambda n, what, S, N: m("22." + n, "form: " + what, S, N, AST, UPAR)
M = [
 m("1a", "the zero check dropped for `/`", [(LOW, S_ZERO, "        if !is_div {\n    " + S_ZERO + "        }\n")],
   [(LCALL, N_ZERO, "        if !is_div {\n    " + N_ZERO + "        }\n")], MIR, UMIR, G("a_division_by_zero_panics")),
 m("1b", "the zero check dropped for `%`", [(LOW, S_ZERO, "        if is_div {\n    " + S_ZERO + "        }\n")],
   [(LCALL, N_ZERO, "        if is_div {\n    " + N_ZERO + "        }\n")], MIR, UMIR, G("a_remainder_by_zero_panics")),
 m("2", "the overflow check dropped", [(LOW, S_OVER, "        let _ = overflows;\n")], [(LCALL, N_OVER, "        let _ = overflows\n")],
   MIR, UMIR, G("a_division_that_overflows")),
 m("3", "the overflow test as `r == -1` alone",
   [(LOW, "        let both = self.bin_i64(hir::BinOp::BitOr, a, b, MirTy::I64);\n", "        let _ = a;\n        let both = b;\n")],
   [(LCALL, "        let both = self.bin_i64(OpBitOr, a, b, MIR_I64)\n", "        let _ = a\n        let both = b\n")],
   MIR, UMIR, G("int_arithmetic_edges")),
 m("4", "the literal rule taking 0 too", [(LOW, "hir::ExprKind::IntLit(n) if n != 0)", "hir::ExprKind::IntLit(_))")],
   [(LCALL, "            EkIntLit(n) if n != 0 => return\n", "            EkIntLit(_) => return\n")], MIR, UMIR, G("by_zero_panics")),
 m("5", "the literal rule dropped", [(LOW, "hir::ExprKind::IntLit(n) if n != 0)", "hir::ExprKind::IntLit(n) if n == 0 && n == 1)")],
   [(LCALL, "            EkIntLit(n) if n != 0 => return\n", "            EkIntLit(n) if n == 0 && n == 1 => return\n")], MIR, UMIR),
 m("6", "the panic back to a trap", [(LOW, S_ZERO, "        let _ = words;\n" + TRAP_S % "by_zero"), (LOW, S_OVER, TRAP_S % "overflows")],
   [(LCALL, N_ZERO, tn("z", "by_zero")), (LCALL, N_OVER, tn("o", "overflows"))], MIR, UMIR,
   (["--workspace", "--test", "run_tests", "--test", "wasm_tests"], "panics should_panic nova_test exits_134", dict(CLANG, NOVA_REQUIRE_NODE="1"))),
 m("7", "the shim's trap arm dropped", [(SHIM, "e instanceof WebAssembly.RuntimeError", "e instanceof WebAssembly.RuntimeError && false")], None, None,
   (["-p", "nova-codegen-wasm", "--lib"], "")),
 m("8", "the `select` dropped", [(LL, '            "srem" => {\n', '            "srem?" => {\n')],
   [(NLL, '        if instr == "srem" {\n', '        if instr == "srem?" {\n')], MIR, ULL, G("release_golden_suite")),
 m("9a", "the mask dropped for `shl`", [(LL, '            "shl" | "ashr" => {\n', '            "ashr" => {\n')],
   [(NLL, 'instr == "shl" || instr == "ashr"', 'instr == "ashr"')], MIR, ULL, G("release_golden_suite")),
 m("9b", "the mask dropped for `ashr`", [(LL, '            "shl" | "ashr" => {\n', '            "shl" => {\n')],
   [(NLL, 'instr == "shl" || instr == "ashr"', 'instr == "shl"')], MIR, ULL, G("release_golden_suite")),
 m("10", "the mask 31 for 63", [(LL, "= and {opnd} {r}, 63", "= and {opnd} {r}, 31")], [(NLL, "= and ${opnd} ${r}, 63", "= and ${opnd} ${r}, 31")],
   MIR, ULL, G("release_golden_suite")),
 m("11", "`main`'s check dropped", [(MONO, "= main_returns_a_value(main) {", "= main_returns_a_value(main).filter(|_| false) {")],
   [(NMONO, "        Some(value) => {\n            diagnostics.push(value)\n            return Err(diagnostics)\n        }\n", "        Some(_) => ()\n")], MIR, UMIR),
 m("12", "an `async fn main`'s `Future` not opened", [(MONO, "=> (&**output, MAIN_FAILS)", "=> { let _ = output; (&main.ret_ty, MAIN_FAILS) }")],
   [(NMONO, "            (output, fails)\n", "            let _ = output\n            (main.ret_ty, fails)\n")], MIR, UMIR, G("async_main", {})),
 m("13a", "the constant's rename dropped in the driver", [(DRV, "Some(DefKind::Const { .. }) => false", "Some(DefKind::Const { .. }) => true")],
   [(NMONO, "            DefKindConst(_) => false\n", "            DefKindConst(_) => true\n")], MIR, (["-p", "nova-driver", "--test", "analyze"], "main")),
 m("13b", "the constant's rename dropped in the playground", [(PLAY, "Some(DefKind::Const { .. }) => false", "Some(DefKind::Const { .. }) => true")],
   None, None, (["-p", "nova-playground", "--lib"], "")),
 m("14", "the documentation tests' check dropped", [(DRV, "        self.render(&returning);\n", "        let _ = returning;\n")], None, None,
   (["--workspace", "--test", "doc_test", "--test", "packages"], "returns_a_value")),
 m("15a", "E0403 dropped: a function's, a component's parameters", [(CHK, "self.check_duplicate_params(&f.params, owner);", "let _ = owner;")],
   [(NTT, "            self.check_duplicate_params(\n                f.params,\n                if f.is_component { \"component\" } else { \"function\" },\n            )\n", "")], HIR, UTY),
 m("15b", "E0403 dropped: an impl's method's parameters", [(CHK, 'self.check_duplicate_params(&f.params, "method");', "")],
   [(NTR, '                self.check_duplicate_params(f.params, "method")\n', "")], HIR, UTY),
 m("15c", "E0403 dropped: a trait's method's parameters", [(CHK, 'self.check_duplicate_params(params, "method");', "")],
   [(NTR, '                self.check_duplicate_params(params, "method")\n', "")], HIR, UTY),
 m("15d", "E0403 dropped: an `extern` function's parameters", [(CHK, 'self.check_duplicate_params(&sig.params, "function");', "")],
   [(NTT, '            self.check_duplicate_params(sig.params, "function")\n', "")], HIR, UTY),
 m("15e", "E0403 dropped: a closure's parameters", [(CHK, 'if twice && p.name.value != "_" {', 'if twice && p.name.value == "_" && false {')],
   [(NCL, 'if twice && p.name.value != "_" {', "if twice && false {")], HIR, UTY),
 m("15f", "E0403 dropped: a record's fields", [(CHK, "                decl.fields.iter().map(|f| &f.name),\n", "                decl.fields.iter().map(|f| &f.name).take(0),\n")],
   [(NTY, "for f in decl.fields.iter() { names.push(f.name) }", "")], HIR, UTY),
 m("15g", "E0403 dropped: an impl's methods", [(CHK, 'self.name_used_twice(&f.name, "a method of this impl");', "")],
   [(NTR, 'if twice { self.name_used_twice(f.name, "a method of this impl") }', "let _ = twice")], HIR, UTY),
 m("15h", "E0403 dropped: a pattern's names", [(PAT, "if self.pats.names.contains(&name.value) {", "if self.pats.names.contains(&name.value) && false {")],
   [(NPA, "if holds(self.pats.names.to_array(), name.value) {", "if holds(self.pats.names.to_array(), name.value) && false {")], HIR, UTY),
 m("16a", "`_` counted as a name in parameters", [(CHK, 'let exempt = |name: &str| name == "_" || (', "let exempt = |name: &str| (")],
   [(NTY, 'let exempt = name == "_" || (', "let exempt = (")], HIR, UTY and (["-p", "nova-typeck", "--lib"], "a_name")),
 m("16b", "`_` counted as a name in a closure's parameters", [(CHK, 'if twice && p.name.value != "_" {', "if twice {")],
   [(NCL, 'if twice && p.name.value != "_" {', "if twice {")], HIR, (["-p", "nova-typeck", "--lib"], "a_name")),
 m("17", "the names of an earlier alternative kept", [(PAT, "            self.pats.names.truncate(before);\n", "            let _ = before;\n")],
   [(NPA, "            self.pats.names = Vec::from_array(before)\n", "            let _ = before\n")], HIR, (["-p", "nova-typeck", "--lib"], "a_name")),
 m("18", "the first alternative's names lost after the or-pattern", [(PAT, "        self.pats.names = names;\n", "        let _ = names;\n        self.pats.names.truncate(before);\n")],
   [(NPA, "        self.pats.names = names\n", "        let _ = names\n        self.pats.names = Vec::from_array(before)\n")], HIR, (["-p", "nova-typeck", "--lib"], "a_name")),
 m("19a", "`self` comes first: dropped", [(GR, "                \"`self` comes first: write it before the other parameters\"\n", "                seen = true;\n                continue;\n")],
   [(NPI, "                    let message = \"`self` comes first: write it before the other parameters\"\n                    self.errors.push(Custom(message, at))\n", "                    ()\n")], AST, UPAR),
 m("19b", "a second `self`: dropped", [(GR, "                \"a method has one `self`\"\n", "                continue;\n")],
   [(NPI, "self.errors.push(Custom(\"a method has one `self`\", at))", "()")], AST, UPAR),
 m("19c", "`self` takes no type: dropped", [(GR, "                \"`self` takes no type: it is always the type the method is for\"\n", "                seen = true;\n                continue;\n")],
   [(NPI, "                    let message = \"`self` takes no type: it is always the type the method is for\"\n                    self.errors.push(Custom(message, at))\n", "                    ()\n")], AST, UPAR),
 m("20", "`self`'s rules for every function", [(GR, "                break;\n            }\n        }\n        params\n    }\n\n    fn parse_param(", "                break;\n            }\n        }\n        self.check_receiver(&params);\n        params\n    }\n\n    fn parse_param(")],
   [(NPI, "            if self.eat(Comma).is_none() { break }\n        }\n        params\n    }\n\n    pub fn parse_param(", "            if self.eat(Comma).is_none() { break }\n        }\n        self.check_receiver(params)\n        params\n    }\n\n    pub fn parse_param(")], AST, UPAR),
] + [
 m("21" + "abc"[k - 1], "a range pattern's error dropped at " + w, [(GR, "                    self.half_open_range();\n", "", k, 3)],
   [(NPP, "                        _ => self.half_open_range()\n", "                        _ => ()\n", k, 3)], AST, UPAR)
 for k, w in ((1, "`1..`"), (2, "`1..=`"), (3, "`'a'..=`"))
] + [
 FORM("1", "no `>` after type parameters", [(GR, "            self.expected_once(\"`>` (in type parameters)\");\n", "")],
      [(NPI, "if self.eat(Gt).is_none() { self.expected_once(\"`>` (in type parameters)\") }", "let _ = self.eat(Gt)")]),
 FORM("2", "no trait after `:`", [(GR, '                self.expected_once(&format!("a trait (after {after})"));\n', '                if after != "`:`" {\n                    self.expected_once(&format!("a trait (after {after})"));\n                }\n')],
      [(NPI, '                    self.expected_once("a trait (after ${after})")\n', '                    if after != "`:`" { self.expected_once("a trait (after ${after})") }\n')]),
 FORM("3", "no trait after `+`", [(GR, '                self.expected_once(&format!("a trait (after {after})"));\n', '                if after == "`:`" {\n                    self.expected_once(&format!("a trait (after {after})"));\n                }\n')],
      [(NPI, '                    self.expected_once("a trait (after ${after})")\n', '                    if after == "`:`" { self.expected_once("a trait (after ${after})") }\n')]),
 FORM("4", "no name after `::`", [(GR, '                    self.expected_once("a name (after `::`)");\n', "")], [(NPR, '                    self.expected_once("a name (after `::`)")\n', "")]),
 FORM("5", "empty type arguments", [(GR, '            self.expected_once("a type (in type arguments)");\n', "")],
      [(NPT, 'if self.at_generic_close() { self.expected_once("a type (in type arguments)") }', "")]),
 FORM("6", "a `>` that closes no list", [(GR, "                    self.errors.push(ParseError::Custom {\n                        message: \"this `>` closes no list of type arguments\".into(),\n                        span: Span::new(span.start + 1, span.end, span.file),\n                    });\n", "                    let _ = span;\n")],
      [(NPT, '                    self.errors.push(Custom("this `>` closes no list of type arguments", second))\n', "                    let _ = second\n")]),
 FORM("7", "no `)` after a variant's fields", [(GR, '                        self.expected_once("`)` (in variant fields)");\n', "")],
      [(NPI, 'if self.eat(RParen).is_none() { self.expected_once("`)` (in variant fields)") }', "let _ = self.eat(RParen)")]),
 FORM("8", "type arguments on an impl's trait", [(GR, "                    if !args.is_empty() {\n", "                    if !args.is_empty() && false {\n")],
      [(NPI, "                    if !args.is_empty() {\n                        self.errors.push(\n                            Custom(trait_arguments_text", "                    if !args.is_empty() && false {\n                        self.errors.push(\n                            Custom(trait_arguments_text")]),
 FORM("9", "an impl's trait that is no name", [(GR, "                    self.errors.push(ParseError::Custom {\n                        message: \"expected a trait's name before `for`\".into(),\n                        span: trait_span,\n                    });\n", "")],
      [(NPI, "                    self.errors.push(Custom(\"expected a trait's name before `for`\", trait_span))\n", "")]),
 FORM("10", "empty type parameters", [(GR, "while params.is_empty() || (!self.check(&Token::Gt) && !self.is_at_end()) {", "while !self.check(&Token::Gt) && !self.is_at_end() {")],
      [(NPI, "while params.is_empty() || !self.check(Gt) && !self.is_at_end() {", "while !self.check(Gt) && !self.is_at_end() {")]),
 m("23", "an import's `{` not excepted", [(GR, "                Token::LBrace if import => break,\n", "")], [(NPR, "                LBrace if import_ => break\n", "")], AST, UPAR),
 m("24", "form 6's count never lowered", [(GR, "        self.open_args -= 1;\n", "")], [(NPT, "        self.open_args -= 1\n", "")], AST, UPAR),
 m("25a", "a number run into a word: accepted", [(LX, "while self.pos < b.len() && (b[self.pos].is_ascii_alphanumeric() || b[self.pos] == b'_') {", "while self.pos < b.len() && b[self.pos] == b'?' && false {")],
   [(NLX, "while self.pos < self.len && is_ident_continue(b.byte_at(self.pos)) { self.pos += 1 }\n        if self.pos > end", "if self.pos > end")], AST, ULEX),
 m("25b", "an `Int` too large: accepted", [(LX, "self.number(Token::Int(i64::MAX), start, true)", "self.number(Token::Int(i64::MAX), start, false)")],
   [(NLX, "None => (Int(9223372036854775807), i, true)", "None => (Int(9223372036854775807), i, false)", 2, 2)], AST, ULEX),
 m("25b2", "a prefixed `Int` too large: accepted, in N", None, [(NLX, "None => (Int(9223372036854775807), i, true)", "None => (Int(9223372036854775807), i, false)", 1, 2)], AST),
 m("25c", "a `Float` too large: accepted", [(LX, "self.number(tok, tok_start, f.is_infinite())", "self.number(tok, tok_start, f.is_nan())")],
   [(NLX, "f > LARGEST_FLOAT)", "f > LARGEST_FLOAT && false)")], AST, ULEX),
 m("25d", "`\\u{+41}` accepted", [(LX, "if hex.bytes().all(|b| b.is_ascii_hexdigit()) {", "if !hex.is_empty() {")],
   [(NLX, "        let mut i = start\n        if i >= end { return 0 - 1 }\n", "        let mut i = start\n        if i < end && self.source.byte_at(i) == PLUS { i += 1 }\n        if i >= end { return 0 - 1 }\n")], AST, ULEX),
 m("25e", "a lone CR accepted", [(LX, "if !self.cr_told && self", "if !self.cr_told && false && self")], [(NLX, "if !self.cr_told && self", "if !self.cr_told && false && self")], AST, ULEX),
 m("25f", "each lone CR an error, not the first alone", [(LX, "if !self.cr_told && self", "if self")], [(NLX, "if !self.cr_told && self", "if self")], AST, ULEX),
 m("25g", "a `//` comment not ended by a lone CR", [(LX, "text.iter().position(|&c| c == b'\\n' || c == b'\\r')", "text.iter().position(|&c| c == b'\\n')")],
   [(NLX, "while self.pos < n && b.byte_at(self.pos) != NEWLINE && b.byte_at(self.pos) != CR {", "while self.pos < n && b.byte_at(self.pos) != NEWLINE {")], AST, ULEX),
 m("25h", "a lone CR in a block comment accepted", [(LX, "                    if b[self.pos] == b'\\r' {\n                        self.carriage_return(self.pos);\n                    }\n", "")],
   [(NLX, "                    if b.byte_at(self.pos) == CR { self.carriage_return(self.pos) }\n", "")], AST, ULEX),
 m("26", "a lone CR refused in a string", [(LX, CR_S, "            if src[self.pos] == b'\\r' {\n                self.carriage_return(self.pos);\n            }\n" + CR_S)],
   [(NLX, CR_N, "            if src.byte_at(self.pos) == CR { self.carriage_return(self.pos) }\n" + CR_N)], AST, ULEX),
 m("27a", "`pub import` accepted", [pub_s("Import", IMP)], [pub_n("Import", IMP)], AST, UPAR),
 m("27b", "`pub impl` accepted", [pub_s("Impl", IMPL_)], [pub_n("Impl", IMPL_)], AST, UPAR),
 m("27c", "`pub module` accepted", [pub_s("Module", MOD_)], [pub_n("Module", MOD_)], AST, UPAR),
 m("27d", "`pub extern` accepted", [(GR, "                " + EXT + "\n            }\n            _ => return,", "                return;\n            }\n            _ => return,")], [pub_n("Extern", EXT)], AST, UPAR),
 m("28", "one word of one message changed in N", None, [(NPI, '"a method has one `self`"', '"a method has only one `self`"')], AST),
 # The review's fixes, and the parser's inner rules.
 m("R1", "an operation with an operand that never returns: lowered", [(LOW, "if diverges(lhs) || diverges(rhs) {", "if false && (diverges(lhs) || diverges(rhs)) {")],
   [(LCALL, "if diverges(lhs) || diverges(rhs) {", "if false && (diverges(lhs) || diverges(rhs)) {")], MIR, UMIR, G("operand")),
 m("R1l", "the left operand alone asked", [(LOW, "if diverges(lhs) || diverges(rhs) {", "if diverges(lhs) {")], [(LCALL, "if diverges(lhs) || diverges(rhs) {", "if diverges(lhs) {")], MIR, UMIR, G("operand")),
 m("R1r", "the right operand alone asked", [(LOW, "if diverges(lhs) || diverges(rhs) {", "if diverges(rhs) {")], [(LCALL, "if diverges(lhs) || diverges(rhs) {", "if diverges(rhs) {")], MIR, UMIR, G("operand")),
 m("R2", "E0403 counted by `pattern_errors`", [(CHK, 'd.severity == Severity::Error && d.code != "E0403")', "d.severity == Severity::Error)")],
   [(NPA, 'if d.is_error() && d.code != "E0403" {', "if d.is_error() {")], HIR, UTY),
 m("R3", "a method's second `self` E0403 too", [(CHK, ' || (owner == "method" && name == "self");', ' || (owner == "method?" && name == "self");')],
   [(NTY, '(owner == "method" && name == "self")', '(owner == "method?" && name == "self")')], HIR, (["--workspace", "--test", "lsp"], "self")),
 m("R4", "`in_cast` never set", [(GR, "                self.in_cast = true;\n", "")], [(NPE, "                self.in_cast = true\n", "")], AST, UPAR),
 m("R5", "`?` taken with a `>` still pending", [(GR, "while self.pending_gt == 0 && self.eat(&Token::Question)", "while self.eat(&Token::Question)")],
   [(NPT, "while self.pending_gt == 0 && self.eat(Question)", "while self.eat(Question)")], AST, UPAR),
 m("R6", "the `-` not excepted in `half_open_range`", [(GR, "let negative = self.check(&Token::Minus);", "let negative = self.check(&Token::Minus) && false;")],
   [(NPP, "let negative = self.check(Minus)\n", "let negative = self.check(Minus) && false\n")], AST, UPAR),
 m("R7", "a lone CR drawn as it is", [(REN, "if c == '\\r' && lone(at) { ' ' } else { c }", "if c == '\\r' && lone(at) { '\\r' } else { c }")], None, None, (["-p", "nova-diagnostics", "--lib"], "")),
 m("R8a", "a component `main` given a function's note", [(MONO, "=> (ty, MAIN_MOUNTS)", "=> (ty, if ty == ty { MAIN_FAILS } else { MAIN_MOUNTS })")],
   [(NMONO, '            "a component is not a program: give it another name, and mount it from `fn main()`",\n', "            fails,\n")], MIR, UMIR),
 m("R8b", "a `Future` from a `main` not async given a function's note", [(MONO, "=> (&main.ret_ty, MAIN_AWAITS)", "=> (&main.ret_ty, if main.is_async { MAIN_AWAITS } else { MAIN_FAILS })")],
   [(NMONO, '(main.ret_ty, "to run a future, write `async fn main()` and `.await` it there")', "(main.ret_ty, fails)")], MIR, UMIR),
 m("R9", "`expected_once` not remembered (a second error)", [(GR, "            self.expected(what);\n        }\n        self.told = Some(self.pos);\n", "            self.expected(what);\n        }\n")], [(NPR, "        self.told = self.pos\n", "")], AST, UPAR),
 m("R10", "an `impl` left out followed by a skip", [(GR, "            self.left_out = true;\n", "")], [(NPI, "            self.left_out = true\n", "")], AST, UPAR),
 m("R11", "form 6's count kept inside other brackets", [(GR, "std::mem::take(&mut self.open_args)", "self.open_args")], [(NPT, "        self.open_args = 0\n        let ty = self.parse_type(ctx)\n", "        let ty = self.parse_type(ctx)\n")], AST, UPAR),
 m("R12", "`told` kept over a rollback", [(GR, "            self.told = None;\n            self.rolled_back", "            self.rolled_back")], [(NPT, "                self.told = -1\n", "")], AST, (["-p", "nova-parser", "--test", "parser_tests", "--test", "depth"], "")),
 m("R13", "`told` kept over a trait member's second reading", [(GR, "                    self.told = None;\n", "")], [(NPI, "                        self.told = -1\n", "")], AST, UPAR),
 # 8088ced3 to da669c88: what never returns, a negative end, guarded arms alone.
 m("N1", "`unify` binds a variable to `!`", [(INF, S_MET, "")], [(NIN, N_MET1 + N_MET2, "")], HIR, UNEV, NEVB),
 m("N1l", "`unify` binds a variable on the left to `!`", [(INF, "(Ty::Var(v), Ty::Never) | (Ty::Never, Ty::Var(v)) => {", "(Ty::Never, Ty::Var(v)) => {")], [(NIN, N_MET1, "")], HIR, UNEV),
 m("N1r", "`unify` binds a variable on the right to `!`", [(INF, "(Ty::Var(v), Ty::Never) | (Ty::Never, Ty::Var(v)) => {", "(Ty::Var(v), Ty::Never) => {")], [(NIN, N_MET2, "")], HIR, UNEV),
 m("N2", "`settle_never` not called", [(CHK, "        fcx.icx.settle_never();\n", "")], [(NTB, "        fcx.icx.settle_never()\n", "")], HIR, UNEV, NEVB),
 m("N2e", "`settle_never` called too early, before the body meets the return type", [(CHK, S_BODY, S_BODY + "        fcx.icx.settle_never();\n")],
   [(NTB, N_BODY, N_BODY + "        fcx.icx.settle_never()\n")], HIR, UNEV),
 m("N2m", "`settle_never` called too early, at each match's end", [(CHK, S_ANY, S_ANY + "        fcx.icx.settle_never();\n")],
   [(NPA, N_ANY, N_ANY + "        fcx.icx.settle_never()\n")], HIR, UNEV, NEVB),
 m("N2l", "`settle_never` called too late, after the function is finalized", [(CHK, "        fcx.icx.settle_never();\n        self.finalize_function(func, &fcx.icx);\n", "        self.finalize_function(func, &fcx.icx);\n        fcx.icx.settle_never();\n")],
   [(NTB, "        fcx.icx.settle_never()\n        self.finalize_function(func, fcx.icx)\n", "        self.finalize_function(func, fcx.icx)\n        fcx.icx.settle_never()\n")], HIR, UNEV),
 m("N2i", "`settle_never` does not reach inside what a marked variable became", [(INF, "met.iter().any(|m| self.occurs(v, &Ty::Var(*m)))", "met.iter().any(|m| self.shallow_resolve(&Ty::Var(*m)) == Ty::Var(v))")],
   [(NIN, "self.occurs_any(v, met)", "self.root_any(v, met)"), (NIN, "    /// Each variable still unsolved that `!` met", N_ROOT + "    /// Each variable still unsolved that `!` met")], HIR, UNEV),
 m("N3t", "`part` left out in a tuple", [(CHK, "Ty::Tuple(elems.iter().map(|e| fcx.icx.part(&e.ty)).collect())", "Ty::Tuple(elems.iter().map(|e| e.ty.clone()).collect())")],
   [(NTE, "tys.push(fcx.icx.part(e.ty))", "tys.push(e.ty)")], HIR, UNEV, NEVB),
 m("N3r", "`part` left out in an array repeat", [(CHK, "let elem_ty = fcx.icx.part(&init_hir.ty);", "let elem_ty = init_hir.ty.clone();")],
   [(NTE, "fcx.icx.apply(fcx.icx.part(init_hir.ty))", "fcx.icx.apply(init_hir.ty)")], HIR, UNEV, NEVB),
 m("N3c", "`part` left out in an indirect call", [(CHK, "params: checked.iter().map(|a| fcx.icx.part(&a.ty)).collect(),", "params: checked.iter().map(|a| a.ty.clone()).collect(),")],
   [(NTC, "params.push(fcx.icx.part(a.ty))", "params.push(a.ty)")], HIR, UNEV, NEVB),
 m("N3m", "`part` left out in a match", [(CHK, "let matched_ty = fcx.icx.part(&scrut.ty);", "let matched_ty = scrut.ty.clone();")],
   [(NPA, "let matched_ty = fcx.icx.part(scrut.ty)", "let matched_ty = scrut.ty")], HIR, UNEV, NEVB),
 m("N3l", "`part` left out in a `let`", [(CHK, "let matched_ty = fcx.icx.part(&bound_ty);", "let matched_ty = bound_ty.clone();")],
   [(NTB, "let matched_ty = fcx.icx.part(bound_ty)", "let matched_ty = bound_ty")], HIR, UNEV, NEVB),
 m("N3k", "a `let`'s pattern: coverage asked of the variable, not of `!`", [(CHK, "&pat,\n                                    &bound_ty,", "&pat,\n                                    &matched_ty,")],
   [(NTB, "self.require_irrefutable(fcx, pat, bound_ty, pattern.span, \"`let`\")", "self.require_irrefutable(fcx, pat, matched_ty, pattern.span, \"`let`\")")], HIR, UNEV),
 m("N4a", "a match is `!` when any arm diverges", [(CHK, S_DIV, "let result_ty = if diverges || some_diverge { Ty::Never } else { result_ty };")],
   [(NPA, N_DIV, "let ty = if diverges || some_diverge { TyNever } else { result_ty }")], HIR, UNEV, NEVB),
 m("N4n", "a match whose arms all diverge is not `!`", [(CHK, S_DIV, "let result_ty = if diverges && false { Ty::Never } else { result_ty };")],
   [(NPA, N_DIV, "let ty = if diverges && false { TyNever } else { result_ty }")], HIR, UNEV),
 m("N4v", "a match whose type is not yet known is `!`", [(CHK, S_DIV, "let result_ty = if diverges || matches!(fcx.icx.apply(&result_ty), Ty::Var(_)) { Ty::Never } else { result_ty };")],
   [(NPA, N_DIV, "let unknown = match fcx.icx.apply(result_ty) { TyVar(_) => true, _ => false }\n        let ty = if diverges || unknown { TyNever } else { result_ty }")], HIR, UNEV, NEVB),
 m("N4o", "each diverging arm meets the result in its turn", [(CHK, "if !never && !fcx.icx.unify(", "if !fcx.icx.unify(")], [(NPA, "if !never && !fcx.icx.unify(", "if !fcx.icx.unify(")], HIR, UNEV),
 m("N4s", "no diverging arm meets the result", [(CHK, "        if some_diverge {\n", "        if some_diverge && false {\n")], [(NPA, "if some_diverge { let _", "if some_diverge && false { let _")], HIR, UNEV),
 m("N5", "no local is known to hold a closure that never returns", [(CHK, "if !fcx.never_returning.contains(&local) {", "if true || !fcx.never_returning.contains(&local) {")],
   [(NTC, "if !int_in(fcx.never_returning, local) {", "if true || !int_in(fcx.never_returning, local) {")], HIR, UNEV),
 m("N5m", "a `mut` local let in", [(CHK, "if !*is_mut && !pat_mut && never_returns(", "if never_returns(")], [(NTB, "if !is_mut && !pat_mut && never_returns(", "if never_returns(")], HIR, UNEV),
 m("N5r", "a `return` with a value ignored", [(CHK, "            && !returns(&c.body, fcx)\n", "")], [(NTB, " && !returns(c.body, fcx)", "")], HIR, UNEV),
 m("N5p", "a `return` of what never returns counted", [(CHK, "Return(Some(v)) if !diverges(v, fcx) => true", "Return(Some(v)) if true || !diverges(v, fcx) => true")],
   [(NTB, "EkReturn(Some(v)) => if !is_never(v, fcx) { return true }", "EkReturn(Some(_)) => return true")], HIR, UNEV),
 m("N5b", "the closure's body not asked", [(CHK, "            && diverges(&c.body, fcx)\n", "")], [(NTB, "is_never(c.body, fcx) && ", "")], HIR, UNEV),
 m("N5w", "a written return type not asked", [(CHK, "        matches!(fcx.icx.apply(&c.ret_ty), Ty::Var(_))\n            && diverges", "        diverges")], [(NTB, "return untyped && is_never", "return is_never")], HIR, UNEV, NEVB),
 m("N6", "an annotated `let` gives its type to what never returns", [(CHK, "if !matches!(fcx.icx.apply(&value.ty), Ty::Never) {\n", "if true || !matches!(fcx.icx.apply(&value.ty), Ty::Never) {\n")],
   [(NTB, "                                TyNever => ()\n                                _ => value.ty = annot_ty\n", "                                _ => value.ty = annot_ty\n")], HIR, UNEV, NEVB),
 m("N6b", "an annotated `let` binds the initializer's type", [(CHK, "                        bound_ty = annot_ty;\n", "                        let _ = &mut bound_ty;\n")], [(NTB, "                            bound_ty = annot_ty\n", "")], HIR, UNEV, NEVB),
 m("N7", "a record's field gives its type to what never returns", [(CHK, "                    Ty::Never => Ty::Never,\n                    _ => field_ty,\n", "                    _ => field_ty,\n")],
   [(NTM, "                        TyNever => TyNever\n                        _ => field_ty\n", "                        _ => field_ty\n")], HIR, UNEV, NEVB),
 m("N8", "a call with an argument that never returns pushed", [(LOW, "        if args.iter().any(diverges) {\n", "        if false && args.iter().any(diverges) {\n")],
   [(LCALL, "        if any_diverges(args) {\n", "        if false && any_diverges(args) {\n")], MIR, UMIR, NEVB),
 m("N8c", "the callee of such a call not asked", [(LOW, "                self.callee_name(*def, type_args);\n            }\n            return", "                let _ = def;\n            }\n            return")],
   [(LCALL, "CalleeDef(def) => { let _ = self.callee_name(def, type_args) }", "CalleeDef(_) => ()")], MIR, UMIR),
 m("N8t", "a trait method's call with an argument that never returns pushed", [(LOW, "receiver.into_iter().chain(args).any(diverges)", "receiver.into_iter().any(diverges)")],
   [(LCALL, "        let mut dead = any_diverges(args)\n", "        let mut dead = false\n")], MIR, UMIR, NEVB),
 m("N8r", "a trait method's call: the receiver not asked", [(LOW, "receiver.into_iter().chain(args).any(diverges)", "args.iter().any(diverges)")],
   [(LCALL, "            Some(r) => if diverges(r) { dead = true }\n", "            Some(_) => ()\n")], MIR, UMIR, NEVB),
 m("N9", "a range pattern's `-` told nothing", [(GR, "        let negative = self.check(&Token::Minus);\n", "        let negative = self.check(&Token::Minus);\n        if negative {\n            return;\n        }\n")],
   [(NPP, "        let negative = self.check(Minus)\n", "        let negative = self.check(Minus)\n        if negative { return }\n")], AST, UPAR),
 m("N9t", "a range pattern's `-`: `told` not set (a second error)", [(GR, "        if negative {\n            self.told = Some(self.pos);\n        }\n", "")], [(NPP, "        if negative { self.told = self.pos }\n", "")], AST, UPAR),
 m("N10", "guarded arms alone cover a value of no known type", [(CHK, "&& arm_pats.iter().all(|a| a.guarded) {", "&& arm_pats.is_empty() {")],
   [(NPA, N_GRD, "if !arm_pats.is_empty() { return }")], HIR, UGRD),
 m("N10a", "one guarded arm is enough for E0020", [(CHK, "&& arm_pats.iter().all(|a| a.guarded) {", "&& (arm_pats.is_empty() || arm_pats.iter().any(|a| a.guarded)) {")],
   [(NPA, N_GRD, "let mut any = arm_pats.is_empty()\n            for ap in arm_pats.iter() { if ap.guarded { any = true } }\n            if !any { return }")], HIR, UGRD),
 m("N10v", "a type not yet known not asked for E0020", [(CHK, "if matches!(scrut_ty, Ty::Var(_) | Ty::Param(_)) && arm", "if matches!(scrut_ty, Ty::Param(_)) && arm")], [(NPA, "TyVar(_) => (true, true)", "TyVar(_) => (true, false)")], HIR, UGRD),
 m("N10p", "a type parameter not asked for E0020", [(CHK, "if matches!(scrut_ty, Ty::Var(_) | Ty::Param(_)) && arm", "if matches!(scrut_ty, Ty::Var(_)) && arm")], [(NPA, "TyParam(_) => (true, true)", "TyParam(_) => (true, false)")], HIR, UGRD),
]

def sh(cmd, env=None, limit=580):
    t = time.time()
    try:
        r = subprocess.run(cmd, capture_output=True, text=True, timeout=limit, env=dict(os.environ, **(env or {})), errors="replace")
        return r.returncode, r.stdout + r.stderr, time.time() - t
    except subprocess.TimeoutExpired as e:
        return -1, "TIMEOUT " + str(e), time.time() - t

def clean():
    a, b = sh(["git", "status", "--porcelain"]), sh(["git", "diff"])
    return a[0] == 0 and not a[1].strip() and b[0] == 0 and not b[1].strip()

def edited(edits):
    texts = {}
    for e in edits:
        path, old, new = e[:3]
        k, n = e[3:] if len(e) == 5 else (1, 1)
        t = texts.get(path) or open(path, encoding="utf-8", newline="").read()
        if t.count(old) != n:
            return None, "%s: %r occurs %d times, not %d" % (path, old[:70], t.count(old), n)
        at = -1
        for _ in range(k): at = t.index(old, at + 1)
        texts[path] = t[:at] + new + t[at + len(old):]
    return texts, None

def tmp_clean():
    if os.path.realpath(os.environ.get("TMPDIR", "")) != os.path.realpath(TMP): sys.exit("TMPDIR is not the executor's: stop")
    for name in os.listdir(TMP):
        full = os.path.join(TMP, name)
        shutil.rmtree(full) if os.path.isdir(full) and not os.path.islink(full) else os.remove(full)

def cargo(sel, flt, exact=False):
    return ["cargo", "test", "--locked", "--no-fail-fast"] + sel + ["--"] + (["--exact"] if exact else []) + flt.split()

def sides(e):
    out = []
    SHT = ["--workspace", "--test", "selfhost"]
    if e["S"]:
        runs = []
        if e["diff"]: runs.append((cargo(SHT, e["diff"], True), None))
        if e["unit"]: runs.append((cargo(*e["unit"]), None))
        out.append(("S", e["S"], runs))
    if e["N"]:
        out.append(("N", e["N"], [(cargo(SHT, e["diff"] + " the_selfhost_tests_pass", True), None)]))
    if e["both"]:
        out.append(("B", e["S"] + e["N"], [(cargo(*e["both"][:2]), e["both"][2])]))
    return out

def verdict(rc, text):
    failed = sorted(set(re.findall(r"^test (.+?) \.\.\. FAILED", text, re.M)) - {""})
    passed = sum(int(x) for x in re.findall(r"(\d+) passed;", text))
    build = "error: could not compile `" in text or rc == -1
    nbuild = "nova build of selfhost/ failed" in text
    word = "BUILD" if build else "caught" if rc and failed else "survived" if rc == 0 and passed else "NONE RUN" if rc == 0 else "ODD"
    return word + (" (N does not build)" if nbuild else ""), failed, passed

def pick(args):
    ids = {e["id"] for e in M}
    if args == ["all"]: return [(e, s) for e in M for s in sides(e)]
    if args == ["spec"]: return [(e, s) for e in M if e["id"][0].isdigit() for s in sides(e)]
    if args[:1] == ["--files"]:
        want = {os.path.normpath(p) for p in args[1:]}
        gone = sorted(p for p in want if not os.path.isfile(p))
        if gone or not want: sys.exit("no such file: %s: stop" % " ".join(gone or ["(none named)"]))
        held = {d[0] for e in M for d in (e["S"] or []) + (e["N"] or [])}
        for p in sorted(want - held): print("no mutant of", p)
        return [(e, s) for e in M if want & {d[0] for d in (e["S"] or []) + (e["N"] or [])} for s in sides(e)]
    names = {e["id"] + "." + s[0] for e in M for s in sides(e)}
    unknown = [a for a in args if a not in ids and a not in names]
    if not args or unknown: sys.exit("no such mutant: %s: stop" % " ".join(unknown or ["(none named)"]))
    return [(e, s) for e in M for s in sides(e) if e["id"] in args or e["id"] + "." + s[0] in args]

def room():
    if time.time() - START > LAST_START: return False
    if not clean(): sys.exit("the tree is not clean: stop")
    tmp_clean()
    free = int(sh(["df", "-m", "/"])[1].strip().splitlines()[-1].split()[3])
    if free < MIN_MIB: sys.exit("disk %d MiB: stop" % free)
    return True

def run(cmd, env):
    """One check: its verdict and text, or None when the call's end cut it short."""
    left = CALL - (time.time() - START)
    rc, text, t = sh(cmd, env, max(1, min(RUN, left)))
    return None if rc == -1 and left < RUN else (rc, text, t)

def main():
    args, tag, base = sys.argv[1:], "last", False
    if args == ["--list"]:
        for e in M: print(e["id"], "|", e["what"], "|", " ".join(s[0] for s in sides(e)))
        return 0
    if args == ["--check"]:
        bad = 0
        for e in M:
            for s, ed, _ in sides(e):
                err = edited(ed)[1]
                if err: print(e["id"], s, err); bad += 1
        print(len(M), "mutants,", sum(len(sides(e)) for e in M), "sides,", bad, "bad")
        return 1 if bad else 0
    if args[:1] == ["--tag"]: tag, args = args[1], args[2:]
    if args[:1] == ["--clean"]: base, args = True, args[1:]
    if not re.fullmatch(r"[\w-]+", tag): sys.exit("a tag is letters, digits, `-` and `_`: stop")
    want = pick(args)
    os.makedirs(OUT, exist_ok=True)
    path = os.path.join(OUT, "results-%s.txt" % tag)
    log = open(path, "a", encoding="utf-8")
    def say(s): print(s, flush=True); log.write(s + "\n"); log.flush()
    done = {}
    for l in open(path, encoding="utf-8"):
        p = l.rstrip("\n").split(" | ")
        if len(p) > 2: done[" | ".join(p[:2]) if p[0] == "clean" else p[0]] = p
    if base:
        checks = []
        for _, (_, _, runs) in want:
            for r in runs:
                if r not in checks: checks.append(r)
        for cmd, env in checks:
            key = "clean | " + " ".join(cmd[4:])
            if key in done: continue
            got = run(cmd, env) if room() else None
            if got is None: break
            rc, text, t = got
            w, f, p = verdict(rc, text)
            good = rc == 0 and p > 0
            done[key] = [key, "", "ok" if good else "FAILED"]
            say("%s | %s, %d passed %s| %.0f s" % (key, "ok" if good else "FAILED", p, "%s " % f if f else "", t))
        keys = ["clean | " + " ".join(c[4:]) for c, _ in checks]
        bad = [k for k in keys if k in done and not done[k][2].startswith("ok")]
    else:
        for e, (s, ed, runs) in want:
            name = e["id"] + "." + s
            if name in done: continue
            if not room(): break
            texts, err = edited(ed)
            if err: done[name] = [name, e["what"], "NOT MADE"]; say(name + " | " + e["what"] + " | NOT MADE: " + err); continue
            parts, full, cut = [], "", False
            try:
                for p, t in texts.items(): open(p, "w", encoding="utf-8", newline="").write(t)
                full = sh(["git", "diff"])[1]
                for cmd, env in runs:
                    got = run(cmd, env)
                    if got is None: cut = True; break
                    rc, text, t = got
                    w, f, p = verdict(rc, text)
                    full += "\n$ " + " ".join(cmd) + "\n" + text
                    parts.append("%s rc %d [%s] %.0f s" % (w, rc, ", ".join(f[:4]) + (" +%d" % (len(f) - 4) if len(f) > 4 else ""), t))
            finally:
                sh(["git", "checkout", "--"] + sorted(texts))
            if not clean(): sys.exit("the tree is not clean after " + name + ": stop")
            if cut: print("the call's end cut", name, "short: restored, not written"); break
            open(os.path.join(OUT, "%s-%s.log" % (tag, name)), "w", encoding="utf-8").write(full)
            done[name] = [name, e["what"], " ; ".join(parts)]
            say("%s | %s | %s" % (name, e["what"], done[name][2]))
        keys = [e["id"] + "." + s[0] for e, s in want]
        bad = [k for k in keys if k in done and k not in EQUIVALENT
               and (not re.search(r"(^|; )caught rc", done[k][2]) or re.search(r"BUILD|NOT MADE" if k.endswith(".S") else r"BUILD|not build|NOT MADE", done[k][2]))]
    left = len([k for k in keys if k not in done])
    known = [k for k in keys if k in EQUIVALENT and k in done]
    if bad: print("not as expected:", *bad)
    if left: print("time: stopped, %d left: run the same command again" % left); return 2
    print("mutants: %s, %d %s%s" % ("FAILED" if bad else "ok", len(keys), "checks with no edit" if base else "sides",
                                     ", %d equivalent" % len(known) if known else ""))
    return 1 if bad else 0

sys.exit(main())
NOVA_67C0_EOF
```

  Then `python3 -I "$X/mutants73.py" --check`. Expected: `117 mutants, 259
  sides, 0 bad`: each edit's old text stands in this tree as often as the
  script asks. This plan's draft checked the same on the files of
  `bf92342f`, and ran the script with a false `cargo`; it ran no mutant.
  The replay printed that line, in 0.1 s.
- [ ] **Step 2: The suite, `SH`, the checks and the bootstrap, at the last
  commit.** CI runs with `RUST_BACKTRACE=1`, and the env file sets 0; so here,
  once, the env file is sourced and then `export RUST_BACKTRACE=1` is run,
  in each of these calls. One call a line:

  ```sh
  build t13
  ntests t13 "156 0"
  S3 t13 "3111 1 9 121"; grep -c 'stack backtrace' "$X/t13-1.txt"
  SH3 t13
  checks t13
  boot t13
  ```

  Expected: `t13 build: exit 0, 0 warnings`; `t13 ntests: ok, 156 0`; `t13:
  ok, 3111 1 9 121`, whose parts are `1414 1 8 46`, `397 0 0 1` and `1300 0
  1 74`, then a count of at least 1, the IPv6 test's failure now carrying a
  backtrace; `t13: ok, 73 0 3 4`; seven `ok:` lines; and from `boot`, among
  its lines, `bootstrap: S1 == S2 == S3, 7670616 bytes each; N's .ll the
  same from S0, S1 and S2, 13212082 bytes`, then `t13 boot: ok`, Task 11's
  figures, since Task 12 changed no code. Step 7's readers and the
  pull request's body take their figures from these logs. Anything else is a
  stop for the main session; a test that fails outside every block is
  decision 25's. The replay printed each line as here, at `7facb855`, the
  count being 1: `S3` 6m40, `SH3` 4m50, `boot` 1m37.
- [ ] **Step 3: The playground, built for wasm32, under Node** (decision
  24). The compiler that the playground builds is this one, so what is
  refused, and what a division does, is the page's too. Each a command of its
  own:

  ```sh
  dfchk "t13, before the playground" && cargo build --locked -p nova-playground --profile playground --target wasm32-unknown-unknown > "$X/pg-build.txt" 2>&1; echo "exit $?"; grep -c '^warning\|^error' "$X/pg-build.txt"; tail -n 1 "$X/pg-build.txt"
  dfchk "t13, before the wasm32 clippy" && cargo clippy --locked -p nova-playground --target wasm32-unknown-unknown -- -D warnings > "$X/pg-clippy.txt" 2>&1; echo "exit $?"; grep -c '^warning\|^error' "$X/pg-clippy.txt"
  rm -rf "${P:?}/exec67c0/playground"
  node tools/playground/build.mjs target/wasm32-unknown-unknown/playground/nova_playground.wasm "$X/playground" > "$X/pg-page.txt" 2>&1; echo "exit $?"; tail -n 1 "$X/pg-page.txt"
  node tests/playground/node.mjs "$X/playground" > "$X/pg-node.txt" 2>&1; echo "exit $?"; tail -n 1 "$X/pg-node.txt" | cut -c1-37
  ```

  Expected: `exit 0`, `0` and a `Finished` line; `exit 0` and `0`; `exit 0`
  and `nova_playground.wasm: 2,392,627 bytes raw; wasm-opt not run; 741,226
  bytes gzipped (zlib level 9), the limit 5,000,000`, the
  prototype's figures and the split's; `exit 0`
  and `playground (Node v22.23.5): loaded in`, the last line without its
  time: Node compiled every example and compared each with its `.txt`.
  `wasm-opt` is not on this machine; CI's Playground job runs it. A Node of
  another patch number is recorded, no more. The replay printed each line as
  here: 9, 3, 1 and 4 s.
- [ ] **Step 4: The program of "What never returns", on four routes** (the
  amendment's item 19). It is ADR 0073 §9's first program, which printed 0.
  The script is kept, since Task 14 runs it on `main`:

```sh
cat > "$P/exec67c0/routes73.sh" <<'NOVA_67C0_EOF'
# routes73.sh TAG: ADR 0073 section 9's first program on four routes, each
# to print 4; then two forms that the spec's 3.10 keeps, `module any::thing`
# and `import a {b}`, by both compilers: N is built here, in debug. Run from
# the repository's root, with the env file sourced.
W="$X/routes-$1"; N="$PWD/target/debug/nova"; mkdir -p "$W"; bad=0
export NOVA_RUNTIME_LIB="$PWD/target/debug/libnova_runtime.a" NOVA_CLANG=clang-18
cat > "$W/main.nova" <<'PROGRAM'
fn main() {
    let mut prev = None
    let mut last = 0
    for x in [1, 4, 6].iter() {
        if prev.is_some() {
            last = match prev { Some(p) => p, None => panic("none") }
        }
        prev = Some(x)
    }
    println("${last}")
}
PROGRAM
printf 'module any::thing\n\nimport four {four}\n\nfn main() {\n    println("${four()}")\n}\n' > "$W/kept.nova"
printf 'pub fn four() -> Int { 4 }\n' > "$W/four.nova"
R="$PWD"; cd "$W" || exit 1
say() { echo "$1: $2"; [ "$2" = 4 ] || bad=1; }
say "nova run" "$(timeout 100 "$N" run main.nova 2>&1)"
timeout 100 "$N" build main.nova -o debug.out > build.txt 2>&1 || bad=1
say "nova build" "$(timeout 20 ./debug.out 2>&1)"
timeout 100 "$N" build --release main.nova -o release.out >> build.txt 2>&1 || bad=1
say "nova build --release" "$(timeout 20 ./release.out 2>&1)"
timeout 100 "$N" build --target wasm main.nova -o dist >> build.txt 2>&1 || bad=1
say "nova build --target wasm" "$(timeout 60 node dist/app.js 2>&1)"
say "kept, by S0" "$(timeout 100 "$N" run kept.nova 2>&1)"
(cd "$R/selfhost" && timeout 100 "$N" build -o "$W/n") >> build.txt 2>&1 || bad=1
kept=$(timeout 100 ./n check kept.nova --std "$R/std" 2>&1); echo "kept, by N: $kept"; [ "$kept" = "ok: kept.nova" ] || bad=1
[ $bad = 0 ] && echo "routes: ok" || { echo "routes: FAILED"; exit 1; }
NOVA_67C0_EOF
```

  Then `dfchk "t13, before the four routes" && bash "$X/routes73.sh" t13`.
  Expected: `nova run: 4`, `nova build: 4`, `nova build --release: 4`, `nova
  build --target wasm: 4`; then `kept, by S0: 4` and `kept, by N: ok:
  kept.nova`; and `routes: ok`. The two `kept` lines are the forms of the
  spec's §3.10 that no test has, `module any::thing` and `import a {b}`, which
  Task 6 changed the reading beside. The same loop is the first of the golden
  program `match_before_its_type_is_known`, which `run_tests` runs natively
  and with `--release`, `wasm_tests` as WASM, and N's own compiler in
  `s1_builds_the_golden_suite` (Step 2). That both compilers refuse what the
  section says is held by `SH3`, over the cases of `cases/check/`. The replay
  printed the four routes' lines and the last, in 1 s; the two between came
  after it and were run on its last commit (decision 27).
- [ ] **Step 5: Rust 1.78, the manifests, the records and the tree,
  counted.** Each a command of its own:

  ```sh
  dfchk "t13, before Rust 1.78" && RUSTUP_TOOLCHAIN=1.78 RUSTFLAGS="-D warnings" CARGO_TARGET_DIR="$X/msrv-target" cargo check --locked --workspace --offline > "$X/msrv.txt" 2>&1; echo "exit $?"; grep -c '^warning\|^error' "$X/msrv.txt"; tail -n 1 "$X/msrv.txt"
  rm -rf "${P:?}/exec67c0/msrv-target"
  git diff --numstat f42ebda2 HEAD -- Cargo.lock '*Cargo.toml' .github
  git diff --name-only f42ebda2 HEAD -- std examples tools '*.snap' '*/build.rs' tests/playground tests/browser
  git diff --shortstat afca12ae HEAD -- . ':(exclude)docs/superpowers'
  git diff --check afca12ae HEAD -- . ':(exclude)docs/superpowers' | grep -c 'trailing whitespace'
  git diff --check afca12ae HEAD -- . ':(exclude)docs/superpowers' | grep '^crates/' | grep -vc '/a_lone_carriage_return_'
  git diff --stat 624f9812 HEAD -- . ':(exclude)docs/superpowers' | tail -n 1
  git log --oneline afca12ae..HEAD | wc -l
  ```

  then the records' checks, by Task 12's scripts, each a command of its own:

  ```sh
  D=$(sed -n 's/^Accepted (\([0-9-]*\))\. Branch .*/\1/p' docs/adr/0073-fixes-before-the-references.md); echo "$D"; bash "$X/redate.sh" --check "$D" | tail -n 1
  bash "$X/redate.sh" --check 2026-01-01 | tail -n 1
  python3 -I "$X/cites73.py" | tail -n 1
  RECORD="$P/s65-answers.md" python3 -I "$X/thai73.py" | tail -n 1
  BASE73=$(git log -1 --format=%H -F --grep='fix: guarded arms alone cover no value (E0020)') python3 -I "$X/recchk73.py" | tail -n 1
  python3 -I "$X/diffrule73.py" afca12ae HEAD | tail -n 1
  ```

  Expected: Rust 1.78's check `exit 0`, `0` and a `Finished` line (52 s in
  the prototype, 40 in the split; its target, about 300 MiB, removed after);
  nothing from `--numstat` (no manifest, lock or workflow line) and nothing
  from `--name-only` (no std module, example, snapshot or build script
  changed); ` 182 files changed, 8091 insertions(+), 732 deletions(-)`; `3`
  and `0`: the three lines that `--check` reports are the raw carriage
  returns of two cases, `a_lone_carriage_return_after_a_doc_comment.nova`
  and `a_lone_carriage_return_in_white_space.nova`, which are there to hold
  them; ` 13 files changed, 20 insertions(+), 20 deletions(-)`, the dated
  places alone; `13`, this plan's commit and the twelve tasks'. Then Task
  12's day and `redate: ok 20 places, 23 history`; `redate: FAILED`, as a
  wrong day must; and `cites: ok 2, paths 21, sections 16`, `thai: ok 19`,
  `recchk: ok` and `diffrule: ok 182 files`, as at Task 12. If Rust 1.78
  cannot read its index offline (`no matching package named ...`), that line
  stops there, the ledger says so, and the pull request's body says that
  CI's MSRV job settles it; no step goes online. After Step 8's fixes the
  counts move by the fixes' lines, which the ledger names. The replay printed
  each line as here: Rust 1.78 took 29 s, and its target, 297 MiB, was
  removed; the disk's lowest reading, 9,630 MiB, was with it there.
- [ ] **Step 6: The mutants** (decision 16), on the committed tree. First
  every check once with no edit, then spec §5.3's 28 rows, the same command
  again until its last line is `mutants: ok`. Each call's timeout is 600000;
  no other build or test runs meanwhile, and nobody reads the working tree,
  which holds a mutant's edit between two lines:

  ```sh
  python3 -I "$X/mutants73.py" --clean spec; echo "exit $?"
  python3 -I "$X/mutants73.py" spec; echo "exit $?"; git status --short
  ```

  Expected: from the first, twenty-four `ok` lines, `mutants: ok, 24 checks
  with no edit` and `exit 0` (in more than one call if it says `time:
  stopped, N left: run the same command again` and `exit 2`). From the
  second, a line for each run, `caught` in each (12.S and 23.S also say `N
  does not build`: S0 with the edit refuses N's own source, as it should);
  `time: stopped, N left: run the same command again` and `exit 2` until the
  last call, which ends `mutants: ok, 132 sides` and `exit 0`; nothing from
  `git status --short` after any. The 132 runs took 3,459 s in the prototype, 66 s the longest:
  about nine calls. A run that says anything but `caught`, or a last line
  `mutants: FAILED`, goes in the ledger with its log,
  `$X/mut/last-<ID>.log`, and to the main session; nothing is changed to make
  it pass. After a call that was killed, what the Conventions say, then the
  same command again: a run that was not written is run anew. Then `build
  t13-after`, since the last mutant's object files are not the tree's.
  The replay ran the first in one call, 4m27, and the second in eight, 3,031
  s of checks, 60 s the longest: all 132 `caught`. Its script then counted
  12.S and 23.S as bad for the words above and ended `mutants: FAILED, 132
  sides`; the script here, mended, read the same results as `mutants: ok, 132
  sides` (decision 27).
- [ ] **Step 7: The review** (decision 17). **Two fresh readers, side by
  side,** subagents with no part in the work, started once Step 5 is green.
  They may read while Step 6 runs, for one reason: they read the commits
  alone, never the working tree. What each is told:
  - **To read:** the branch's head, by its 8 characters; the spec with its
    amendment; this plan, its Review Focus and decisions 13, 16, 17 and 26
    first; ADR 0073; the ledger; and the diff, one commit at a time, by `git
    show <commit>`, the commits as `git log --reverse --format='%h %s'
    afca12ae..HEAD` names them. **R1:** Tasks 1 and 4 to 8, Review Focus 1 to
    5. **R2:** Tasks 2, 3 and 9 to 12, Task 12's records last, Review Focus 6
    to 10. Both: Review Focus 11 and 12, S0's change laid
    beside N's within the reader's own tasks.
  - **What to look for:** a program that is refused with no word on what to
    write, accepted against the spec, or answered differently by the two
    compilers or by two builds; a rule that stands in one place and is
    missing in another; an `unwrap()` outside tests (`CONTRIBUTING.md:52`);
    what Rust 1.78 does not have (`is_none_or`, `LazyLock`,
    `std::path::absolute`); a comment or a page that no longer holds. **R2,
    for the records:** each sentence true of the code, each refusal of the
    CHANGELOG with what to write instead, the user's words as given.
  - **What they may use:** `git show`, `git diff`, `git log`, `git grep` and
    `git blame` against named commits; the logs `$X/t13-*.txt` and
    `$X/mut/results-last.txt`; the prototype's notes. **No cargo, no `nova`,
    no test, no build, no checkout, no working tree, no network;** nothing in
    the background; each call with its own timeout; no snippet that removes
    anything. A program whose answer a reader cannot settle by reading goes in
    the report as a question, with the program, and the main session runs it.
  - **What to write:** `$P/exec67c0/review-R1.md` and `review-R2.md`, and
    nothing else. Each finding is numbered, the most serious first, with its
    place (`path:line` at the head), its severity (**blocking:** wrong, or
    breaks a rule or a test; **should fix:** inexact or incomplete; **nit**),
    the evidence, the smallest fix, and whether it holds for S0, N or both;
    then what was read and found right. If the write is refused, the whole
    report is the reader's final message, and the main session restates its
    findings in the fixer's brief instead of saving it by another way. No
    person's name, no contact line of the code of conduct. A denial: stop
    there, and report its words.

  Expected: two reports. The main session weighs each finding itself, runs
  the programs asked about, after Step 6, and rules on each in the ledger:
  fixed, or answered with the reason. **A finding that would refuse or accept
  other programs than the spec and its amendment do is not the main session's
  to decide: it goes to the user first.** The replay stopped here, at
  `7facb855`, with no reader started.
- [ ] **Step 8: The review's fixes,** one pass, one commit. No finding to
  fix, no commit. The fixer, a subagent, is told the findings with their
  rulings, this step, the Global Constraints and the Conventions, and that it
  never touches GitHub. Each fix is the smallest; **test first** where a test
  can show the fault: the test, `build fix1-red`, its red for the reason the
  finding gives, then the code. A fix to a compiler's rule is made in S0 and
  in N, with a case under `crates/nova-cli/tests/selfhost/cases/` where the
  two can be compared.
  - **The records in the same commit.** They were written before this step:
    a fix that changes what one says, or moves a line that one cites, mends it
    and `cites73.py`'s rows. **They keep the day Task 12 wrote;** nothing is
    dated again because a fix comes later. A fix that adds a dated line of its
    own adds a `HISTORY` row to `$X/redate.sh` that finds that date by its
    words, as the other rows do; `redate.sh --check` on a wrong day must still
    print `redate: FAILED`. `redate.sh` without `--check` is not run again.
  - **What runs again,** one call a line, the suite's with `RUST_BACKTRACE=1`
    as in Step 2:

    | The fix touches | What runs again |
    |---|---|
    | S0 or N, or any test, case or golden program | `build fix1`, `ntests fix1 "156 0"`, `S3 fix1 "3111 1 9 121"`, `SH3 fix1`, `checks fix1`, `boot fix1` |
    | the same, where a crate's sources changed | also Step 3, Step 4 with the tag `fix1`, and Step 5's Rust 1.78 lines |
    | a page of `docs/errors/` alone | `build fix1`, `pick fix1 "3 0 0 2" --test errors --test index_complete`, `checks fix1` |
    | a record | `build fix1`, `pick fix1 "27 0 0 3" --test errors --test security --test stability` |

    Expected: as in Steps 2 to 5, each figure up by the tests that the fixes
    add, which the ledger counts by name; the bootstrap's sizes may move, S1
    == S2 == S3 may not. `recchk73.py` and `diffrule73.py` name the files that
    the fixes change outside the records and the list: each named file must be
    one of the fixes'.
  - **The commit:** `commit fix1 "6.7c0: the review's fixes"`, then `git show
    --stat HEAD`, whose files are the fixes' alone. Before it, whatever the
    fixes touch, the records' checks, Step 5's last six lines, `diffrule73.py`
    with no arguments: so they read the working tree.
  - **The mutants of every file touched,** of all 117, after the commit:

    ```sh
    python3 -I "$X/mutants73.py" --check
    python3 -I "$X/mutants73.py" --tag fix1 --files PATH...; echo "exit $?"; git status --short
    ```

    `--check` names each edit whose old text a fix moved: it is brought up to
    date in `$X/mutants73.py`, each change in the ledger, until `0 bad`. PATH
    is each file of S0 and of N that the commit changed (the script stops at
    one that is not there, and names one that has no mutant); the second line
    is run again until `mutants: ok`, its four equivalent sides said as such
    if they are among them, and N4a.S, of `check.rs`, with the words of 12.S
    and 23.S (Step 6). All 259 took 6,982 s in the prototype; `check.rs` alone
    has 91 of them, 2,491 s, and `grammar.rs` 66, 1,307 s. A mutant that a
    fix's own rule deserves is added to the script and to the ledger. Then
    `build fix1-after`. A second pass, if one is needed, takes the tag `fix2`
    throughout.
- [ ] **Step 9: The pull request, on the user's word** (decisions 19 and
  20). The body, written by a here-document as every script is:

```sh
cat > "$P/exec67c0/pr67c0-body.md" <<'NOVA_67C0_EOF'
## Summary

Phase 6.7c0, fixes before the references (spec `docs/superpowers/specs/2026-12-25-phase-6-7c0-fixes-before-the-references-design.md` with its dated amendment of @AMENDED@; plan `docs/superpowers/plans/2026-12-25-phase-6-7c0-fixes-before-the-references.md`; ADR 0073). The references come next: 6.7c, of the command and `nova.toml`, and 6.7c2, of the language. This mends, in both compilers, what they could not have described honestly: programs whose answer depended on the build, and text the compilers read as something else than was written.

**Some programs that compiled are refused now.** What to write instead:

- **`main` that returns a value** (E0601), also in a doc example: what it returned was lost. Print with `eprintln` and call `exit(1)`; for a `Future`, write `async fn main()`. A constant named `main` is not a program.
- **A name declared twice in one list** (E0403): parameters, a record's fields, an `impl`'s methods, a pattern's bindings. Give one another name, or `_` to a parameter or a binding that is not used. `fn a()` beside `fn a(self)` in one `impl`, which worked, is one of these.
- **`self` that is not first, comes twice, or has a type** (P0001): write `fn m(self, a: Int)`.
- **A range pattern with one end,** `1..` or `'a'..=` (P0001), which was the pattern `1` or `'a'`: write both ends, `1..=9`, or a guard, `n if n >= 1`.
- **Malformed text that was read as if whole** (P0001): a missing `>` or `)`, an empty `<>`, a `>` too many, nothing after `::`, `:` or `+`, `impl A<Int> for B`; and `pub` on an `import`, an `impl`, a `module` or an `extern` block, where it did nothing. Write the token that is missing, take out an empty `<>` or a `>` too many, write `impl A for B`; take the `pub` out, mark an `impl`'s methods `pub`, or write a `pub fn` that calls the `extern` function.
- **A number run into a word,** `0b12` or `5i64`; **a `Float` too large,** `1e400`; a `+` inside a Unicode escape's braces; **a carriage return with no line feed after it** outside a string's or a character's text (L0001): write the number alone, `1.0 / 0.0` for infinity, `\u{41}` with no `+`, and save the file with LF or CRLF line ends.
- **A closure that never returns, used at two types** otherwise than by calls by its `let`'s name; a holder that only `panic(..)` was put in, used at two types; what a pattern binds in a value that never comes, used at two types or where its type must be known; and a branch that does not fit a value whose type is found later (E0010, some E0020 or E0022, and for such a binding E0011, E0013 and others): write a generic function, `fn die<T>(m: String) -> T { panic(m) }`, one value for each type, or the type on the value.
- **A `match` whose arms all have guards,** also when the value's type is a type parameter or not yet known (E0020): add a last arm with no guard, `_ => ..`.

**What programs do changes in three places.** An integer division by zero, and the smallest `Int` divided by -1, panic with a message on every backend, exit status 134 on Unix and under Node, and `@test(should_panic)` accepts them; they trapped, or, under `nova build --release`, went on with a meaningless value. A shift's amount is taken modulo 64 in a release build too. And a value whose type is found only later is no longer lost: such a program could print a wrong answer, with no message, in every build; others stopped with an illegal instruction or did not build.

One pull request of twelve commits, as the maintainer chose, each building and passing its tests by itself, after the spec's commit and the plan's.

## Changes

- **Arithmetic:** checks before `/`, `/=`, `%` and `%=` in MIR, in both compilers; the smallest `Int` `%` -1 is 0; the LLVM emitters mask a shift's amount; the WebAssembly shim's hard trap keeps status 132.
- **`main` and names twice:** both checkers and both monomorphisers; `nova test --doc`; the playground's copy of the renaming that keeps the program's own `main`.
- **Both parsers:** one error for one mistake; `>>` closes two lists, the second of which may take a `?`; `nova fmt` refuses what they refuse.
- **Both lexers:** numbers, escapes, carriage returns, each with its own message; the diagnostics' renderer draws a lone carriage return as a space.
- **What never returns:** `!` binds no type variable; a `match` is `!` only when every arm diverges; a binary operation with an operand that never returns, and a call with such an argument, build.
- **The error index:** E0020, E0403, E0601, L0001 and P0001 say what is new. No code is added.
- **Tests:** nine new golden programs, run natively, with `--release` and as WebAssembly; new cases for the two compilers' comparison; the comparison's children may run for 300 seconds, for slow machines.
- **Records:** ADR 0073; `CHANGELOG.md`'s `[Unreleased]`, with what to write for each refusal; dated notes in the Phase 6 plan, the master spec, the lexer's, the grammar's and other chapters of `nova-spec/`, and ADRs 0005, 0008, 0035, 0039 and 0071.

## Testing

- [x] `cargo test --workspace` passes: `@SUITE@` (passed, failed, ignored) here, the one failure an IPv6 test this machine cannot run. Expected on CI: `3112 0 9`, `3109 0 9` and `3083 0 9` on Linux, macOS and Windows.
- [x] `cargo test --workspace --test selfhost` passes: `@SELFHOST@`, the self-hosted compiler's own 156 tests inside one of them. The bootstrap: S1 == S2 == S3, @BOOT@ each.
- [x] `cargo fmt --all -- --check` passes.
- [x] `cargo clippy --all-targets --all-features -- -D warnings` passes, as does the Playground job's Clippy for wasm32.
- [x] `cargo clippy --all-features --test selfhost -- -D warnings` passes.
- [x] New tests added for new functionality: 85 more in the workspace and 32 more of the self-hosted compiler's own. The spec's mutants, in one compiler, in the other or in both: @SIDES@ runs, @CAUGHT@ caught.
- [x] CHANGELOG.md updated.
- `RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps`: no warning. The playground built for wasm32 and run under Node: green, @PG@ without `wasm-opt`. Rust 1.78: `cargo check --locked --workspace` under `-D warnings`, @MSRV@. No manifest, lock or workflow changes.
- **The cost:** the self-hosted compiler executes 0.22% more instructions to check its own source. The Rust lexer takes 2% to 3% longer on real files; its benchmark, which lexes one text that gives a hundred errors, is 46% to 59% slower, over the spec's stop, which the maintainer accepted; ADR 0073 has the reason.

## Stability

- [ ] Changes nothing the stability promise covers
- [ ] Changes std's public API or a command's `--help`: the snapshots are updated, and the diff is meant
- [ ] Needs an RFC (docs/rfcs/README.md): RFC ____
- [x] Breaks the promise, or is an exception: recorded in CHANGELOG.md and an ADR

The promise takes effect at `1.0.0`. Until then a minor release may break things, each break through an approved design spec and its ADR (`docs/stability.md`, "Before 1.0.0"), which these are, ADR 0073. The language at edition `"2026"` is narrowed now so that the promise need not carry these programs. std's public API and every `--help` are unchanged; no snapshot moves.

## Phase Gate Criteria

Phase 6.7c0's gate (spec §12). Run here, on Linux: one answer for every program of the spec's §2.1 under `nova run`, `nova build`, `nova build --release` by both compilers, and `--target wasm`; the three panics' messages; `should_panic` on a division by zero, and a hard trap still `TRAPPED`; each refusal above, by both compilers with the same code, but a doc example's `main`, which the Rust compiler alone reads; the two compilers alike on every new case; what the spec keeps still compiles, and nothing in std, the self-hosted compiler, the examples or the documentation needed a change; the cost, within its stops or accepted; the mutants; the pages and the records.

**For this pull request's CI to show, not yet run:** the suite and the two compilers' comparison on macOS and Windows; a native division on macOS, where the machine code is AArch64's; on Windows, C's `abort` in a test's fixture under `nova test`, which the report must call `TRAPPED`; the Playground job's optimised module and its browser run; `nova` installed and packaged. The references, whose code blocks gate item 3 asks to run as doc tests, are 6.7c's and 6.7c2's.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01VzjWoMjudJFFEx1oAg4fTN
NOVA_67C0_EOF
```

  Then its figures, from this branch's last logs, in one call; `T` is `fix1`
  if Step 8 ran them again:

  ```sh
  T=t13; B="$X/pr67c0-body.md"
  AMENDED=$(sed -n 's/^## Amendment (\([0-9-]*\))$/\1/p' docs/superpowers/specs/2026-12-25-phase-6-7c0-fixes-before-the-references-design.md)
  SUITE=$(tally "$X/$T-"{1,2,3}.txt | cut -d' ' -f1-3); SELFHOST=$(tally "$X/$T-"{5,6,7}.txt | cut -d' ' -f1-3)
  BOOT=$(grep -o 'S1 == S2 == S3, [0-9]* bytes' "$X/$T-boot.txt" | head -n 1 | grep -o '[0-9]* bytes'); PG=$(tail -n 1 "$X/pg-page.txt" | grep -o '[0-9,]* bytes gzipped')
  SIDES=$(grep -vc '^clean' "$X/mut/results-last.txt"); CAUGHT=$(grep -v '^clean' "$X/mut/results-last.txt" | grep -c '| caught rc\|; caught rc')
  MSRV="not run here, its index unreadable offline: CI's MSRV job settles it"; tail -n 1 "$X/msrv.txt" | grep -q Finished && [ "$(grep -c '^warning\|^error' "$X/msrv.txt")" = 0 ] && MSRV="clean, offline"
  for v in AMENDED SUITE SELFHOST BOOT PG SIDES CAUGHT MSRV; do echo "$v '${!v}'"; [ -n "${!v}" ] && sed -i "s|@$v@|${!v}|" "$B"; done
  grep -c '@[A-Z]*@' "$B"; grep -c '/tmp\|/home\|/root\|exec67c0\|#!\[' "$B"; tail -n 3 "$B"
  ```

  Expected: `AMENDED '<the plan's commit's day>'`, `SUITE '3111 1 9'`,
  `SELFHOST '73 0 3'`, `BOOT '7670616 bytes'`, `PG '741,226 bytes gzipped'`,
  `SIDES '132'`, `CAUGHT '132'` and `MSRV 'clean, offline'`, or this run's
  own; then `0`, no place left unfilled; `0`, no local path and no inner
  attribute; and the last three lines as written. Any other count: the body is
  written again from its here-document and this block run again. If Step 8
  added tests, the three counts expected on CI, the "85 more", N's "own 156
  tests" and "32 more" and the line of the suite go up with them; a fix commit
  adds a line under Changes, and "twelve commits" says so. The main session
  reads the body once in full, for a person's name and for a claim that the
  ledger does not hold.

  Then the main session asks the user for the push and the pull request, with
  the head, the figures, and the box ticked under Stability. **Stop here
  until the user answers.** On their word, each a command of its own:

  ```sh
  git status --short; git log --oneline f42ebda2..HEAD | wc -l
  git push -u origin claude/loving-archimedes-frtf5q-67c0
  gh api -X POST 'repos/{owner}/{repo}/pulls' -f title='Phase 6.7c0: fixes before the references' -f head=claude/loving-archimedes-frtf5q-67c0 -f base=main -F body=@"$X/pr67c0-body.md" --jq '.number, .html_url, .head.sha, .draft'
  gh api 'repos/{owner}/{repo}/pulls/<n>' --jq .body > "$X/pr67c0-body-back.md"; diff "$X/pr67c0-body.md" "$X/pr67c0-body-back.md" > "$X/pr67c0-body-diff.txt"; echo "diff $?"; tail -n 4 "$X/pr67c0-body-back.md"
  gh api 'repos/{owner}/{repo}' --jq '.owner.login, .name'
  ```

  Expected: nothing, and `14` (the spec's commit, this plan's and the twelve;
  15 with the review's fixes); the push; the pull request's number and
  address, the head's 40 hex digits, those of `git rev-parse HEAD`, and
  `false`; then, most likely, `diff 1`, since the server rewrites the body's
  last lines, `pr67c0-body-diff.txt` showing those lines and nothing else. If
  the body came back changed it is sent once more, `gh api -X PATCH
  'repos/{owner}/{repo}/pulls/<n>' -F body=@"$X/pr67c0-body.md" --jq .number`,
  and read back; no more sends, and the user is told what it says (decision
  20). Then `subscribe_pr_activity` with the owner and the name that the last
  command printed, and the number, and the check-in of 50 minutes
  (Conventions, "Waiting"). A push that a network error stopped is tried
  again, at most four times, each a later call, never after a `sleep`. A 403
  on any of these is a denial: the main session tells the user and stops. If
  the answer to the `POST` was lost, or the session began again there, look
  before sending: `gh api 'repos/{owner}/{repo}/pulls?state=all&per_page=100'
  --jq '.[] | select(.head.ref == "claude/loving-archimedes-frtf5q-67c0") |
  .number, .state'`; a number means that it was opened, and the word after it
  is its state.
- [ ] **Step 10: CI on the pull request.** When the run ends, the
  subscription, or the check-in, wakes the session: the main session finds the
  head's run and its jobs (Conventions), and the helper writes
  `$X/ci-<run>.txt`. Expected (decision 21), `ci.yml`'s workflow alone, **21
  jobs, all green:**
  - **Test:** `3112 0 9` on ubuntu, `3109 0 9` on macOS and `3083 0 9` on
    Windows, 121 `test result:` lines each, up by what Step 8 added. The
    advisory `--ignored` step, 121 lines each: 9 passed on ubuntu and on
    Windows, 6 passed and 3 failed on macOS, the three it had on `main`.
  - **Selfhost:** 73, 71 and 67 passed on ubuntu, macOS and Windows, 3
    ignored on each, N's own 156 inside one of them; on ubuntu, S1 == S2 ==
    S3, a little over `main`'s 7,792,288 bytes. The `finished in` of the
    Windows job, beside `main`'s, goes in the ledger: a child killed at Task
    1's limit of 300 s fails its test, and the message says so.
  - **Clippy,** three legs, with the `cargo doc` step; **MSRV (1.78),** with
    its wasm32 check of the playground; **Rustfmt; Dependencies:** no warning.
  - **Playground:** green, `node.mjs` and the browser as on `main`, the
    module a little over `main`'s 730,202 bytes gzipped after `wasm-opt`,
    under its limit. **Browser, Installed nova, Packaged nova, VS Code
    extension:** green, their figures about `main`'s.
  - **What Windows and macOS show first** (decisions 26 and 30): `nova_test`'s
    tests of a hard trap on Windows, where C's `abort` may print or stop on a
    dialog (a hang there is the job's time limit); on macOS, a native
    division, `int_arithmetic_edges` and the three panics by `nova run` and
    `nova build`. **The release build is tested on ubuntu alone:** the tests
    that need clang run there only (`crates/nova-cli/tests/run_tests.rs:1918`).
    Both go to the user with the figures, whatever they are.
  - **A macOS job that GitHub cancelled for want of a runner:** its failed
    jobs are re-run once without asking (decision 19), when the whole run has
    ended; a further re-run is asked for.
  - **Any other failure or difference** goes to the user, with the job's
    lines. A fix waits for their word (decision 30): a commit of its own after
    the review's, made as in Step 8 with the tag `ci1`, `commit ci1 "6.7c0:
    <what CI showed, mended>"`, the push on the user's word, and this step
    again for the new head. The body goes with it, on the same word: made
    again as in Step 9, with the new commit under Changes, its count, and what
    CI has shown, then sent by the `PATCH` of Step 9 and read back. Never an
    amend, a forced push or a gate on a test.
- [ ] **Step 11: The merge, on the user's word** (decision 19). The main
  session asks, with CI's figures and what Windows and macOS showed. **Stop
  here until the user answers.** On their word:

  ```sh
  git fetch origin main; git rev-parse f42ebda2 origin/main
  gh api 'repos/{owner}/{repo}/pulls/<n>' --jq '.head.sha, .state, .mergeable'; git rev-parse HEAD
  gh api -X PUT 'repos/{owner}/{repo}/pulls/<n>/merge' -f merge_method=rebase -f sha="$(git rev-parse HEAD)" --jq '.merged, .sha'
  ```

  each line a call of its own, the next only when the one before says what it
  should. Expected: the same 40 hex digits twice, `main` where this branch
  began; the head's digits, `open` and `true`, then the head's digits again;
  `true` and `main`'s new head. If `main` has moved, stop: the user is shown
  `git log --oneline f42ebda2..origin/main`, and nothing is rebased or merged
  until they answer. `mergeable` reads `null` while GitHub computes it: read
  it again in a later call. If the merge's answer was lost, `gh api
  'repos/{owner}/{repo}/pulls/<n>' --jq '.merged, .merge_commit_sha'` is read
  before anything is sent again; a 405 or a 409 is a stop, told to the user.
  **Nothing is dated again at the merge** (decision 18): the records and the
  amendment keep the days of the commits that wrote them, though the merge
  falls on a later one, and a rebase keeps each commit's own author date.

  Then `unsubscribe_pr_activity`, the check-in deleted, and `git fetch origin
  main`; `git diff --stat HEAD origin/main` prints nothing, the merged tree
  being the branch's; `git log --reverse --format='%h %s'
  f42ebda2..origin/main` lists the same subjects with new hashes, which go in
  the ledger. If a fetch is refused, the refusal is recorded and told, and `gh
  api 'repos/{owner}/{repo}/commits/main' --jq '.sha, .commit.tree.sha'` gives
  the head and the tree to compare with `git rev-parse 'HEAD^{tree}'`; that
  reads what the merge's own answer already named, and nothing more is tried.

## After the merge

### Task 14: `main`'s CI, the checks on `main`, 6.7c0's gate and the clean-up

**Files:** none in the repository. The main session's own steps; Step 2 may
go to an executor.

- [ ] **Step 1: `main`'s CI.** Arm a check-in (`send_later`, about 25
  minutes; Conventions). When it fires, find the run of `ci.yml` with
  `branch=main&event=push` whose `head_sha` is `main`'s head after Task 13,
  Step 11; if it is not `completed`, arm another. It is accepted by its
  conclusion, `success`, and by its tree, the branch's (Task 13, Step 11). The
  helper writes its summary as for the pull request. Expected: Task 13, Step
  10's 21 jobs and counts: `3112 0 9`, `3109 0 9` and `3083 0 9`, 73, 71 and
  67 of `selfhost.rs`, S1 == S2 == S3 with the pull request's size. The
  Benchmarks workflow runs too, as after every merge; its lexer figures are
  the slower ones the user accepted (decision 6), and it compares nothing. A
  macOS job with no runner is re-run once without asking, when the run has
  ended (decision 19); a further re-run is asked for. Any other difference
  goes to the user. The figures go in the ledger.
- [ ] **Step 2: The checks on `main`.** `git status --short`, which prints
  nothing, then `git checkout --detach origin/main`; if the fetch was refused,
  on the branch itself, whose tree is `main`'s. One call a line:

  ```sh
  build main
  pick main "27 0 0 2" --test run_tests --test wasm_tests -- division divide_ remainder_by int_arithmetic that_never never_return never_before before_its_type that_panics release_golden_suite should_panic
  pick main-rules "240 0 0 6" --test parser_tests --test lexer_tests --test lower_tests --test ir_tests --test errors --test index_complete
  ntests main "156 0"
  dfchk "main, before the four routes" && bash "$X/routes73.sh" main
  checks main
  ```

  then Task 13, Step 5's records' checks, its last six lines, and `git status
  --short`. Expected: `main build: exit 0, 0 warnings`; `main: ok, 27 0 0 2`,
  16 tests of `run_tests`, `release_golden_suite` among them, and 11 of
  `wasm_tests`; `main-rules: ok, 240 0 0 6` (76, 59, 80, 22, 2 and 1); `main
  ntests: ok, 156 0`; `routes73.sh`'s seven lines as at Task 13, Step 4; seven
  `ok:` lines; the records' lines as in Task 13; nothing. The figures are the
  last commit's of the split, computed from its logs, up by what Task 13's
  fixes added. Then `git checkout claude/loving-archimedes-frtf5q-67c0`. The
  replay printed the same lines, but for the two `kept`, at `7facb855`, its last
  commit, in place of `origin/main`: `main` 35 s, `main-rules` 41 s, `checks` 26 s.
- [ ] **Step 3: The gate** (spec §12 with the amendment's item 19; decision
  29), for the user, item by item, from the ledger, each with what holds it:

  | The gate asks | What holds it |
  |---|---|
  | Merged by rebase on the user's word; CI green on the pull request and on `main` | Task 13, Steps 10 and 11; Step 1 |
  | **Q1, P1:** one answer on `nova run`, `nova build`, `--release` by S0 and by N, and WASM; three panics that say what they are; `should_panic` accepts a division by zero; a hard trap is still `TRAPPED` | `int_arithmetic_edges_runs`, the three `..._panics_with_its_message`, `release_golden_suite`, `wasm_tests`' `gate::`, `s1_builds_the_golden_suite` (`boot`), `should_panic_passes_on_a_division_by_zero`, `a_hard_trap_is_reported_as_a_trap_and_does_not_satisfy_should_panic` |
  | **Q2, P3:** `main` with a value, a name twice, a range pattern with one end, §3.7's nine forms, each refused by both, with what to write | Tasks 4, 5 and 6: their units, their cases in the differentials, the mutants. **Said to the user as a departure:** E0403's message says what is wrong alone; its page and the CHANGELOG say what to write (the amendment's item 4) |
  | **P2, P4:** the three of `self`, and §3.8's programs | Tasks 6, 7 and 8, held the same way |
  | Both compilers agree on every new case; S1 == S2 == S3 | `SH3` and `boot`, at the last commit and on CI |
  | What §3.10 keeps still compiles; nothing in `std/`, `selfhost/`, `examples/` or the documentation needed a change | the suite; for `module any::thing` and `import a {b}`, which no test has, the two `kept` lines of `routes73.sh`; Task 13, Step 5's empty list; `selfhost/` changed for the rules, not for a refusal (the amendment's item 15) |
  | The cost, within §6's stops or accepted | ADR 0073 §13; the one stop reached, the lexer's benchmark, accepted on 2026-12-29 (decision 6) |
  | Each mutant of §5.3 caught, or recorded with its reason | Task 13, Step 6: 132 runs; after the fixes, Step 8's |
  | CI green on three systems: Test, Clippy with rustdoc, Selfhost, Installed nova; Playground and Browser; MSRV 1.78; Rustfmt and the package gate | the two runs, 21 jobs each |
  | The pages, ADR 0073 and §8's notes merged; the CHANGELOG says for every refusal what to write | Task 12's scripts on `main` (Step 2), and R2's reading |
  | The amendment's point: the program of "What never returns" prints 4 on four routes, and both compilers refuse what that section says | `routes73.sh` on `main` (Step 2); the cases of Tasks 10 and 11 |

  With it the user is told: what Windows and macOS showed first; what no test
  holds still (decision 26); what the review found and how each finding was
  ruled; and what is left as it was, by name (ADR 0073 §10 and the backlog's
  B3, B15 and B19). An item that is not met is said first, as not met.
- [ ] **Step 4: The clean-up.** The ledger gets the merge's hashes, the
  gate and the user's words. Nothing in the repository is removed by this
  plan. **On the user's word only,** each asked for by name: the local
  branches `proto/6-7c0`, `proto/6-7c0-records` (with its worktree),
  `split/6-7c0-p` and `replay/6-7c0`, whose commits no
  record names but this plan (`same` and decision 12 need them until here);
  the merged branch, here and on GitHub; and what `$P/proto67c0/`,
  `$P/split67c0/` and `$P/exec67c0/` take on the disk, with the disk's reading
  beside the question. `/tmp/nova-*` and `target/` stay (Global Constraints).
- [ ] **Step 5: Then stop.** 6.7c begins on the user's word, from `main` as
  it now is: the runner for the documentation's code blocks, and the
  references of the commands and of `nova.toml`. The language reference, with
  its coverage and grammar tests, is 6.7c2's: one arithmetic, one `main`, and
  a grammar that the parser holds to. Together they are gate item 3's
  references (`docs/phase-6-plan.md:54-58`).
