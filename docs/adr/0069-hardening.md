# ADR 0069 — Hardening

## Status

Accepted (2026-12-18). Branch `claude/loving-archimedes-frtf5q-66`
(`docs/superpowers/specs/2026-12-13-phase-6-6-hardening-design.md`,
which the user approved on 2026-12-13 with K20 to K24 applied, and the
plan cut from its prototype,
`docs/superpowers/plans/2026-12-14-phase-6-6-hardening.md`),
written as 6.6's prototype was built, from
`main` at `1b267032` (6.5b, Sakeerin/nova#160, ADR 0068). It carries out
the plan's 6.6, "what an auditor is handed, and checks that keep it true"
(`docs/phase-6-plan.md:749`), and with it the in-repository part of the
plan's gate item 1 (`docs/phase-6-plan.md:41-46`); the external audit is
recorded as not done. There was no draft pull request, by the spec's
R21; the figures here are local, measured in the prototype on one Linux
machine on 2026-12-14, and name no CI run of this pull request (§19). It
names `main`'s commits only.

The user's decisions, K1 to K28 of 2026-12-13 and K29 and K30 of
2026-12-14, quoted in the user's words, as the spec's §11 quotes K1 to
K24; each option's name ends "(แนะนำ)", "recommended", and the words
after it say what was chosen, a Thai name given in English:
- **From 6.6's brainstorm, K1 to K19:** **K1** "cargo-deny (แนะนำ)": one
  tool for licences, bans, sources and advisories, with one `deny.toml`
  (§5, §6). **K2** "cargo install --locked + cache (แนะนำ)": installed
  at a pinned version, no third-party action, the binary cached by its
  version (§6). **K3** "ไม่ใช้ (แนะนำ)" ("not used"): no `cargo-fuzz`;
  fixed-seed targets in `cargo test` alone, no nightly, crate or tool
  (§7). **K4** "อัปเดตใน 6.6 (แนะนำ)" ("update in 6.6"): the four yanked
  packages updated, MSRV 1.78 kept (§13). **K5**
  "ทุกระบบ รวมไม่เกิน ~30 วินาที (แนะนำ)" ("every system, together at
  most about 30 seconds"): the targets in the Test job on Linux, macOS
  and Windows (§7). **K6** "GitHub artifact attestations (แนะนำ)": the
  job that makes them alone holds their two permissions; no key (§11).
  **K7** "ทุกตัว ด้วย SHA + tag ใน comment (แนะนำ)" ("every one, by SHA
  with the tag in a comment") (§10). **K8**
  "contents: read ระดับ workflow (แนะนำ)" ("contents: read at the
  workflow level"): writes only on the jobs that write; `benchmarks.yml`
  kept (§9). **K9** "ตาม plan + parser ของ client (แนะนำ)" ("as the
  plan, and the client's parsers"): JSON, regex and the request parser,
  and the client's URL and response-head parsers, through generated
  programs, one compile a target (§7). **K10**
  "attribute ที่ root + logos forbid_unsafe (แนะนำ)" ("the attribute at
  the root, and logos's forbid_unsafe") (§3). **K11**
  "ตารางในเอกสาร + test เทียบ (แนะนำ)" ("tables in the documents, and a
  test that compares") (§2, §4). **K12**
  "มี ทำเองไม่ใช้เครื่องมือใหม่ (แนะนำ)" ("yes, made by our own script,
  no new tool"): `THIRD-PARTY-NOTICES` in the release archive, with a
  test (§4). **K13** "นำมาให้คุณตัดสินทีละตัว (แนะนำ)" ("brought to you
  to decide one by one"): each advisory read against Nova and decided by
  the user (§5). **K14** "ตามรอบ + lock เปลี่ยน + ก่อน release (แนะนำ)"
  ("on a schedule, on a lock change, and before a release"): never
  failing an unrelated pull request (§6). **K15**
  "ไม่ใช้ rust-cache ใน job MSRV (แนะนำ)" ("no rust-cache in the MSRV
  job") (§12). **K16** "warn (แนะนำ)": duplicate versions warn (§5).
  **K17** "เปิดหลัง 6.6 merge (แนะนำ)" ("turned on after 6.6 merges"):
  GitHub's settings, the user's, from a checklist after the merge
  (Consequences). **K18** "3 หน้าใน docs/security/ (แนะนำ)" ("three
  pages in docs/security/") (§1). **K19** "ยังไม่จ้าง (แนะนำ)" ("not
  hired yet"): no external audit; `SECURITY.md` says so and what 6.6 did
  (§15).
- **On the spec's draft, K20 to K24, and the approval:** **K20**
  "เพิ่ม env var test-only ปิด lookup (แนะนำ)" ("add a test-only
  variable that shuts lookups") (§8). **K21**
  "อนุญาตทั้ง 4 อย่าง (แนะนำ)" ("allow all four"): the four network
  steps, the main session's alone, each logged (§14). **K22**
  "รอ release จริงครั้งถัดไป (แนะนำ)" ("wait for the next real
  release"): no tag now; the attestations' first run is the next real
  release's, and this record says they have not run (§11). **K23**
  "ยอมรับ PR เดียว (แนะนำ)" ("accept one pull request"): about 3,500 to
  5,000 lines, a departure (§16). **K24** "ห้ามด้วย (แนะนำ)" ("forbid
  those too"): the variable also refuses a connect to any address
  outside loopback, renamed `NOVA_TEST_LOOPBACK_ONLY` (§8). And the
  spec, "อนุมัติ (แนะนำ)" ("approve"), with R1 to R30, R11 as K20 and
  K24 change it, R21 as K21 changes it.
- **On the advisories the prototype's first run found** (§5), K25 to
  K28: **K25** "อัปเดตเป็น =0.23.47 (แนะนำ)" ("update to =0.23.47"):
  `rustls`'s exact pins moved from 0.23.45, off RUSTSEC-2026-0346 to
  0349. **K26** "อัปเดตเป็น 0.103.17 (แนะนำ)" ("update to 0.103.17"):
  `rustls-webpki`, the lock alone, off RUSTSEC-2026-0382. **K27**
  "อัปเดตเป็น 1.0.157 (แนะนำ)" ("update to 1.0.157"): `serde_json`, the
  lock alone, off RUSTSEC-2026-0649, 0650 and 0659. **K28**
  "อัปเดต cmark + ignore mach (แนะนำ)" ("update cmark, and ignore
  mach"): `pulldown-cmark`'s pin moved from 0.13.4 to 0.13.6, off
  RUSTSEC-2026-0414 and 0433, and `mach`'s RUSTSEC-2020-0168 ignored in
  `deny.toml` with its reason.
- **On the prototype's size and the CHANGELOG, K29 and K30:** **K29**
  "PR เดียวตามเดิม (แนะนำ)" ("one pull request, as before"): one pull
  request, each task in commits of its own with its tests and code, at
  the size the prototype measured, about 8,570 lines added without
  `THIRD-PARTY-NOTICES` and 11,165 with it, against K23's 3,500 to
  5,000, the overrun recorded here (§16). **K30**
  "เพิ่มหัวข้อ Security (แนะนำ)" ("add a Security heading"): a
  "Security" heading in the CHANGELOG's `[Unreleased]`, saying which
  RustSec advisories named versions that `nova` 0.5.0 carried, which of
  them do not touch Nova, and the versions now; the spec's R23, which
  had no such heading, amended (§5, §16).

The prototype was built in six parts on one Linux machine, on a local
branch from the spec's commit, never pushed, after the main session's
network steps (§14) had moved the lock: part 1 the `unsafe` inventory,
`forbid` and `logos`, with the lexer's speed and `selfhost.rs` base and
tip; part 2 the dependency inventory, `deny.toml` and the notices; part 3
the runtime's test variable, then the fuzz targets; part 4 the JSON round
trip's ruling, then CI; part 5 the attest job's ruling, then the pages,
`SECURITY.md` and these records; part 6, on K29 and K30, the CHANGELOG's
"Security" heading and the user's words in this record. Each part's
rulings by the main session went in as forward commits, folded into the
commit they amend.

## Context

The plan's 6.6 (`docs/phase-6-plan.md:748-772`) asks for a threat model,
the `unsafe` inventory held by a test, `#![forbid(unsafe_code)]` where
there is no `unsafe`, the dependency inventory, fuzz targets in `cargo
test` on fixed seeds, the dependency check in CI, `permissions:` in every
workflow, and an ADR; its gate, the documents merged, the inventory
tests and the targets passing in CI, and the dependency check passing,
each exception reasoned. Its P7 and §3 decision 12 left the tool to 6.6's
spec, on the user's word (ADR 0062's decision 12). At `1b267032` no
threat model existed; `unsafe` was uncounted and no crate forbade it but
by the playground's `deny`; no workflow but three set `permissions:`; 57
`uses:` named a tag or a branch; the MSRV job's cache step failed under
1.78 (ADR 0063 §14, ADR 0064's R6); four locked packages were yanked;
and fuzzing was the differential's, through S0 as a subprocess, and the
regex oracle's. The ADRs before it handed 6.6 the playground's `abi.rs`
and its frame (ADR 0063), R6 and "Audits" (ADR 0064), `jit.rs`'s `dlopen`
and `dlsym` (ADR 0065), regex fuzzed through programs (ADR 0066), the
client, its parsers and its lookup thread (ADR 0067), and the handshake,
the roots, the test roots' variable, the link and the licence of the
roots (ADR 0068).

## Decision

### 1. The three pages and their rule (K18, K11, K19)

`docs/security/threat-model.md` (619 lines), `docs/security/unsafe.md`
(250) and `docs/security/dependencies.md` (511), each opening with the
date and the commit of `main` it was cut from, `1b267032`, since a page
cannot name the commit that holds it. **The rule** (the spec's §3.1): no
page claims more than the code does; each defence ends in "Held by" and
the test or file that holds it, or is marked unheld, with why. The threat
model covers `nova` on a developer's machine, std and the runtime in
every program, the playground, the release and CI; says what is
protected from whom; takes the plan's ten surfaces first, as the plan
names them, then the other eight of the spec's §2.1 and the dependencies,
each with what an attacker controls, the defences and what is left;
names where an auditor might start; and says what is not done.

**The citations test,**
`crates/nova-cli/tests/security.rs::the_security_pages_cite_what_exists`,
reads the three pages and `SECURITY.md`, which points to them (the spec
named the three). A backticked span is a citation when it is made of
path characters and its path holds a `/` and starts with an entry of
the repository's root, or is a bare name with a known extension, or
carries `:N`, `:N-M` or `::name`; each file and directory must exist,
each line range lie within its file (line 0, a reversed range and a line
past the end fail), and each `path::name` name a file that defines `fn
name` outside its comments and strings, read with the `unsafe`
scanner's blanking. A span inside a fenced block, a command, a Rust path,
a licence such as `MIT/Apache-2.0` or a glob cites nothing. The spec
asked for `path::name` and paths with a known extension; the test also
holds line ranges, directories and bare names, so a file a page names
is always findable from the root (`build.rs` alone fails; the runtime's
is `crates/nova-runtime/build.rs`). A unit,
`crates/nova-cli/tests/security.rs::a_span_is_read_as_what_it_cites`,
holds the reading. The test takes about 0.5 s in a debug build.

What a cited test checks is the page's claim, read by a reviewer: the
test holds that the citation exists, not that it proves the sentence.

### 2. The `unsafe` inventory and its test (K11)

`docs/security/unsafe.md`'s tables between their markers: outside tests,
one row per file and a column per kind (block, fn, impl, fn type, trait,
extern unsafe, `#[no_mangle]`, `extern {}`, `transmute`,
`allow(unsafe_code)`) with what each file's `unsafe` is for; in tests, one
count per file with `extern {}` and `transmute`, and no `#[no_mangle]` or
`allow` column, since test code has neither; the native sources; and,
under `<!-- inventory: crate lints -->`, each of the 24 crate roots with
its lint and why (the marker and its columns are the prototype's). The
page ends with the arguments by area: the collector, the executor, the
descriptor tables and the poller, the exported intrinsics and their
no-panic scans, the lookup thread, TLS, `jit.rs`'s `dlsym` and `dlopen`,
the playground's `abi.rs`, `unsafe impl Send for Compiled` and the JIT
entry's `transmute`, each a pointer to its SAFETY comments and ADR, and
held by no test.

`every_unsafe_is_in_the_inventory`, in `crates/nova-cli/tests/security.rs`,
scans every `.rs` file under `crates/` and `std/` with comments, strings
and character literals blanked, tells test code by its path, by
`#[cfg(test)]` and `#[test]`, by a `#[cfg(test)] mod x;` and, beyond the
spec, by a file's own `#![cfg(test)]`, at its top alone; skips `()` and
`[]` to an item's body, and ends a field's or an argument's span with its
list (both since the review, §21); and compares both ways, naming each
difference and the lines. Its counts agreed, file by file, with the
research's script, written apart: outside tests 22 files, 180 blocks, 99
fns, 1 impl, 2 fn types, 120 `#[no_mangle]`, 2 `extern {}`, 3
`transmute`; in tests 15 files. It takes about 1 s in a debug build.
`security.rs` holds the scanner, its five units and the review's three;
at the end of the prototype it is 2,496 lines, the inventories,
the workflows' test and the citations test together, 1,025 of them the
`unsafe` inventory's (the spec's estimate for the whole file, 700 to
1,000).

### 3. `forbid` and `logos` (K10)

`#![forbid(unsafe_code)]` at the roots of the 20 crates with no `unsafe`,
each with a comment naming `docs/security/unsafe.md`; `#![deny]` with an
item's `#[allow]` in `nova-cli` and `nova-codegen-cranelift` (R4); the
playground's `deny` and `abi.rs`'s `allow` kept; the runtime unlinted.
`nova-lexer` takes `logos` with `forbid_unsafe`, in its own manifest's
line (R5); the lock does not change.

**What the prototype found, against the spec:** `forbid` builds without
the feature. The spec (§3.3, §5) expected the derive's `unsafe` to trip
the lint; for this grammar the derive writes none, with the feature or
without it. What the feature buys is `logos`'s own unchecked code,
compiled from its generic methods into `nova-lexer`'s object code
(`<str as logos::Source>::slice_unchecked` and the token's
`ManuallyDrop` take): with the feature, `nova-lexer` compiles none, so
its `forbid` covers all it compiles from its grammar. The mutant that
removes the feature survived the lint, so a test holds the manifest's
line instead,
`crates/nova-cli/tests/security.rs::nova_lexer_takes_logos_with_forbid_unsafe`.
**Its cost** (the spec's 10% line, R5): `cargo bench` of `nova-lexer`'s
`lex`, median of seven interleaved runs' medians, 366.19 µs to 379.22 µs
(+3.56%); `nova parse --dump-tokens` over std's 26 sources, 31
interleaved runs, 59.6 ms to 63.6 ms (+6.8%), the dumps identical;
`selfhost.rs`, four runs each interleaved, medians 209.47 s to 211.34 s
(+0.9%). The playground's wasm 2,371,027 to 2,370,100 bytes. Rust 1.78's
check of the workspace under `-D warnings`: clean.

### 4. The dependency inventory, the notices and the script (K11, K12)

`.github/scripts/inventory.sh` (459 lines, the spec's 150 to 250), bash,
cargo and awk alone, writes `docs/security/dependencies.md`'s tables
between their markers (the summaries by where and by licence, the 231
crates, the nine npm packages) and `THIRD-PARTY-NOTICES`; with `--check`
it writes both to a temporary directory and fails on any difference. It
runs in about 6.4 s with the packages downloaded. Every count of the
spec's §2.3 held: 125 crates in `nova`, 27 in the runtime, 21 in the
playground, 18 build-time, 11 other, 74 dev, 3 none. It ran here under
mawk alone (no gawk on the machine): CI's Dependencies job is its first
run under gawk.

**The notices:** 125 crates, the 27 of the runtime marked, 64 distinct
texts, 129,728 bytes (the spec's estimate about 95 KB). The three crates
with no licence file take the text the other crates of the set most often
ship for their licence, named: `codespan-reporting` 0.11.1 the Apache-2.0
text as `ahash` 0.8.12 ships it, not `cranelift-codegen`'s, which carries
the LLVM exception (the spec's §3.5 example); `wasm-encoder` 0.243.0 the
MIT text as `adler2` 2.0.1 ships it; `wasmtime-jit-icache-coherence`
18.0.4 the Apache-2.0 WITH LLVM-exception text as `cranelift` 0.105.4
ships it. `crossbeam-channel`'s `LICENSE-THIRD-PARTY` stays out: its
four texts (CC-BY-3.0, Go's licence, Rust's MIT and Apache-2.0) cover an
example and two tests of the crate's package, none compiled into Nova;
the crate's own MIT text is in. `release.yml`'s pack step copies the
file with the four it copied before, and `install_scripts.rs`'s `pack`
mirrors it.

**The tests:**
`crates/nova-cli/tests/security.rs::the_dependency_inventory_matches_the_lock`
(the table's pairs against `Cargo.lock`'s crates.io packages, crates.io
and the workspace the lock's only sources, each licence read as SPDX
with `/` as `OR` and allowed by `deny.toml` or its crate's exception,
every exception naming a crate of the table with that licence, the npm
table against `tools/vscode-nova/package-lock.json`, the summaries
against the table) and
`crates/nova-cli/tests/security.rs::every_crate_in_nova_is_in_the_notices`;
where each package goes, and whether each text is the crate's own, is
the script's `--check`, in CI.

### 5. `deny.toml` and the advisories met (K1, K13, K16, K25 to K28, K30)

The file is the spec's §3.6 with one change, the `ignore` entry of K28:
six code licences allowed to any crate (MIT, Apache-2.0, Apache-2.0 WITH
LLVM-exception, ISC, BSD-2-Clause, BSD-3-Clause), since each linked
crate's text reaches the notices; two one-crate exceptions,
CDLA-Permissive-2.0 to `webpki-roots` (a data agreement, its text in the
archive since ADR 0068) and Unicode-3.0 to `unicode-ident` (its Unicode
tables, a build-time dependency of the proc macros, never shipped);
`multiple-versions = "warn"` (K16); `wildcards = "deny"` with
`allow-wildcard-paths` for the 13 path-only dev-dependencies, which
`cargo-deny` 0.22.3 accepts; crates.io alone; every advisory kind
failing. Every key was accepted as written by 0.22.3. **Duplicates:**
four warned, `bitflags`, `hashbrown`, `syn` and `windows-sys`, not the
spec's five: `getrandom` 0.3.4 is a dev-dependency's alone, and
`cargo-deny` counts no dev-dependency by default.

**The advisories met** by the prototype's first run, on 2026-12-13,
against RustSec's database at its commit `9af89d8d` (of 2026-12-11), each
read against Nova and decided by the user: `rustls` 0.23.45, four
(RUSTSEC-2026-0346, 0347, 0348 and 0349; 0347 needs ECH and 0348 brotli,
neither used here), updated to 0.23.47, the newest whose `ring` provider
carries no deprecation (K25); `rustls-webpki` 0.103.15, RUSTSEC-2026-0382,
updated to 0.103.17 (K26); `serde_json` 1.0.151, RUSTSEC-2026-0649, 0650
and 0659, updated to 1.0.157 (K27); `pulldown-cmark` 0.13.4,
RUSTSEC-2026-0414 and 0433, both for wikilinks, which `nova doc` does not
turn on, updated to 0.13.6 with its pin (K28); and `mach` 0.3.2,
RUSTSEC-2020-0168, unmaintained, a notice with no vulnerability, reached
on macOS alone through `cranelift-jit`'s `region`, with no safe upgrade,
ignored with that reason (K28). `docs/security/dependencies.md`'s table
of advisories met holds each, with what it reaches and the decision.
After the updates, `cargo deny --frozen check` against the same database:
advisories, bans, licences and sources ok.

**What 0.5.0 carried** (K30): `v0.5.0`'s lock, the last release's, read
against the same database by `cargo-deny` 0.22.3 with nothing ignored,
gives twelve advisories, the eleven above and RUSTSEC-2026-0381, against
`webpki-roots` 1.0.9, whose roots include emSign ECC Root CA - G3, which
6.5b's move to 1.0.12 (ADR 0068's H16) had closed; and the four yanked
packages (§13). Each of the twelve is in `nova`'s own build alone:
0.5.0's runtime, the part of `nova` a native program links, holds none
of these crates, and a WASM build carries no crate. Read against each
advisory's own text and the code, two touch 0.5.0's `nova`,
RUSTSEC-2026-0381 and 0382, on its own HTTPS to the index and for
downloads, through `ureq` 3.2.1, whose roots then held that emSign root.
The other nine need what Nova does not have: a session store of its own
that prints its values (0346), ECH (0347), `rustls`'s `brotli` feature
(0348), a post-quantum key exchange to lose, which the `ring` provider
does not offer (0349), wikilinks (0414, 0433), `serde_json`'s
`raw_value` feature, without which there is no `RawValue` and its key
is not read (0649, 0650), and a JSON map keyed by `bool` (0659);
`mach`'s is a notice. The CHANGELOG's `[Unreleased]` says so under
"Security", each line with the version now, and the table of advisories
met says which reach Nova.

### 6. The CI jobs and their triggers (K1, K2, K14)

`cargo-deny` 0.22.3, the newest on crates.io when the main session
installed it (R9), is `CARGO_DENY_VERSION` in both workflows; each job
restores `~/.cargo-deny` from `actions/cache` keyed by that version, the
OS and the architecture, or builds it by `cargo install --locked`, on the
runner's stable (0.22.3 declares Rust 1.95). **Dependencies**, a new job
in `ci.yml` on Ubuntu: `cargo deny --locked check licenses bans
sources`, `cargo fetch --locked`, `bash .github/scripts/inventory.sh
--check`. **Advisories**, `.github/workflows/advisories.yml`: daily at
05:41 UTC, on a pull request that changes `Cargo.lock`, `deny.toml` or
the workflow, by hand, and called by `release.yml`'s `advisories` job on
a `v*` tag, which `publish` needs. `ci.yml` runs no advisory check, so a
new advisory fails no unrelated pull request.

**The workflows' test,**
`crates/nova-cli/tests/security.rs::the_workflows_are_pinned_read_only_and_wired`,
reads each file as text, by lines. Its rules are the spec's R30 (rule 7,
the pack step's files, stays in `install_scripts.rs`'s
`pack_copies_what_release_yml_packs`, not written twice), and, beyond
them: `dtolnay/rust-toolchain`'s `toolchain:` equal to the branch it is
pinned at; one commit per action and tag across the files; a local call
naming a workflow that exists; the tag comment's form; the two checking
jobs' commands exactly, the inventory's `--check` among them; their cache
key by version; both on Ubuntu; `publish`'s own tag condition; the three
raised jobs present. And, by the main session's ruling on part 4, the
`attest` job downloads exactly what `publish` downloads, to the same path,
and attests the glob `publish`'s `gh release create` names, read from
that command, not written twice. It failed on the workflows of
`1b267032` with 72 breaches.

### 7. The fuzz targets, their oracles and their time (K3, K5, K9)

`crates/nova-cli/tests/fuzz.rs` (2,385 lines, the spec's 900 to 1,300),
its own test binary, six targets on two fixed seeds each,
`0x0006_0006_5EED_0n0m`, and `NOVA_FUZZ=TARGET:SEED:COUNT` for longer
runs by hand:
- **The lexer and the parser,** in process on a 64 MB thread, 5 s an
  input: 4,000 soups a seed, mutations of std's 26 sources (every
  `.nova` file under `std/`: the spec's `std/*/lib.nova` gives 21), every
  nesting kind at 127, 128, 129, 1,000 and 20,000, the edges and a
  hostile set. Oracle: one `Eof`, spans within the source and in order,
  P0002 once past 128 and never within it. The depth limit is written
  out, 128 (ADR 0052), not read from `nova_parser::MAX_DEPTH`, since an
  oracle that reads the code's constant would follow a changed limit.
- **`std/json`,** 2,000 inputs a seed. Oracle: an error's place within
  the input, the depth rule, and the round trip. **The round trip
  compares values, member order free:** the spec's R12 asked that
  `stringify(parse(t))` give `t` back, and that failed on about one run
  in three, std's `stringify` leaving member order unspecified (a
  per-process hash seed); 13 inputs over both seeds, each the same value
  with its members reordered. Not a fault of std, so no finding under
  R28. By the main session's ruling the target compares `t` and `u`,
  both `stringify`'s output, parsed into trees with numbers and strings
  kept as their texts, arrays in order and object members sorted, a
  duplicate key in `stringify`'s output failing, and depth past 1,000
  refused; a `differs` whose two texts are equal fails. Held by
  `crates/nova-cli/tests/fuzz.rs::the_json_round_trip_compares_values_with_member_order_free`.
  The 13 inputs, replayed 200 times each, were read back reordered 67
  times and failed none; the target passed 30 runs of 30.
- **`std/regex`,** 1,000 patterns a seed, five operations on ASCII and
  other texts. Oracle: what Nova accepts the `regex` crate accepts, and
  `is_match` agrees on ASCII texts.
- **The request head,** 2,000 a seed, with the default limits and a
  1,024-byte head. Oracle: no head over 8,192 bytes or with more than
  100 headers accepted, no two `Content-Length`s, the stricter limits
  never accepting what the default refuses.
- **The response head,** 300 a seed, over a loopback listener, with
  `max_redirects(0)`. Oracle: no head over 64 KiB or with more than 100
  headers, no short body, no redirect followed, the listener counting
  one connection an input.
- **The URL,** 1,000 a seed, against a model of `url_of`'s grammar.
  Oracle: refused as the model refuses; a name fails at once with the
  lookup rule's error naming the model's host; an address outside
  loopback fails at once with the connect rule's error naming the
  model's address and port; the listener's own URLs reach it with the
  model's target.

The counts are twice the spec's starting points for the programs, and
the front end's soups 4,000 a seed, toward the spec's 15 s here. The
three proptests run on fixed seeds, `0x0006_0006_5EED_0701` and `_0702`
(the spec named none). **The time:** the binary 13.75 s to 15.01 s here,
debug; alone, the front end 11.17 s, JSON 1.66 s, regex 4.66 s, request
2.45 s, response 2.61 s, URL 3.10 s. **What each accepts:** 8.8% to 9.6%
of JSON inputs parse, about half the patterns compile, 19.6% to 21.0% of
heads and 14.1% to 14.4% of responses are accepted; of the URLs, 71% are
refused, 15% to 16% are names, 2.5% to 3.1% addresses outside loopback,
8% to 8.6% the listener's, and 2% to 2.7% dropped; a name or an address
outside loopback failed within 14 ms at the slowest. Under `strace`, all
ten programs' connects went to `127.0.0.1`, and none sent a lookup.
**No target found a fault in Nova.**

### 8. The runtime's test variable (K20, K24)

`NOVA_TEST_LOOPBACK_ONLY`, read by `loopback_only()` in
`crates/nova-runtime/src/resolve.rs` (set and not empty is on), at each
lookup a connect makes and at each address it tries. **The lookup
rule,** in `Entry::poll_lookup` before a thread starts or is counted: a
host other than `localhost`, the whole name with ASCII case aside, fails
at once, `NotFound`, `cannot look up <host>: NOVA_TEST_LOOPBACK_ONLY is
set, so only localhost is looked up`, with no thread and no DNS. **The
connect rule,** `may_connect_to`, first in `net.rs`'s `open_connect`,
before the tests' seam and the socket: an address `IpAddr::is_loopback`
refuses fails, `PermissionDenied`, `NOVA_TEST_LOOPBACK_ONLY is set, so
only loopback addresses are connected to`. `bind`'s own lookup,
`TcpListener::bind` in `nova_rt_net_listen`, and listeners are outside
both rules, as the spec's §10 has it; the fuzz programs bind
`127.0.0.1`, port 0. It only takes lookups and connects
away; **it promises nothing** (`docs/stability.md:77-78`), and is
documented in `resolve.rs`'s module doc, this record and the threat model
alone. Held by four unit tests and a child run,
`only_localhost_is_looked_up_under_the_test_variable`,
`only_loopback_addresses_may_be_connected_to_under_the_test_variable`,
`the_test_variable_is_read_from_the_environment` (with its child,
`the_test_variable_as_a_child_process`) and
`a_connect_outside_loopback_is_refused_before_any_socket`, each seen red
first; and in a built program by the canary: the two fuzz programs that
connect ask for `http://0.0.0.0:<port>/`, and since the review
`http://canary.invalid/`, before any input and stop unless the connect
rule refuses the first and the lookup rule the second. Every fuzz program
stops before any request if the variable is not set. With the connect
rule taken out, the canary's connect to `0.0.0.0` reached the program's
own `127.0.0.1` listener on Linux, and nothing left the machine. The
change is 415 lines with its module doc and tests (the spec's 150 to
220), 418 with the review's sentence on `bind` (§21).

### 9. Permissions (K8)

`permissions: contents: read` at the top of every workflow, with a
comment; job-level blocks only on `release.yml`'s `publish` (`contents:
write`), `attest` (`contents: read`, `id-token: write`, `attestations:
write`) and `advisories` (`contents: read`). `benchmarks.yml` stays.

### 10. The pins (K7)

Every `uses:` by its 40-character commit, its tag in a comment: 62 pins
and one local call (`./.github/workflows/advisories.yml`), each commit
read by the main session (§14):

| Action | Uses | Commit | Comment |
|---|---|---|---|
| `actions/checkout` | 20 | `11d5960a326750d5838078e36cf38b85af677262` | `# v4` |
| `actions/setup-node` | 5 | `49933ea5288caeca8642d1e84afbd3f7d6820020` | `# v4` |
| `actions/upload-artifact` | 6 | `ea165f8d65b6e75b540449e92b4886f43607fa02` | `# v4` |
| `actions/download-artifact` | 3 | `d3f86a106a0bac45b974a628896c90dbdf5c8093` | `# v4` |
| `dtolnay/rust-toolchain` | 13 | `e3de266d830a87de7ef0d2a8fd0427848d6e58f1` | `# stable, read 2026-12-13` |
| `dtolnay/rust-toolchain` | 1 | `0e59212cf88c6551a3acd6a78030b7a19ff88cb8` | `# 1.78, read 2026-12-13` |
| `Swatinem/rust-cache` | 11 | `d1527c8f67ef9af357290475d4af4b0fab8f12e0` | `# v2` |
| `actions/cache` | 2 | `55cc8345863c7cc4c66a329aec7e433d2d1c52a9` | `# v6.1.0` |
| `actions/attest-build-provenance` | 1 | `4d101475d8b20a2381f78447822ac1eab6504dd8` | `# v4.2.2` |

The six old actions are pinned at the commits their current refs name,
the commits CI resolved on `main` where the research read them, so their
behaviour does not change; the comments name the major tags read, `# v4`
and `# v2`, not a release tag, which the refs read did not give.
`Swatinem/rust-cache`'s `v2` is an annotated tag, pinned at its commit.
The two new actions take the newest release of their newest major, by
the spec's §3.10: `actions/cache` 6.1.0 and `attest-build-provenance`
4.2.2. Each `dtolnay/rust-toolchain` use names its toolchain. **What the
test cannot see** (accepted by the main session): every use of an action
moved together to another well-formed commit passes, since the test
knows the form, not which commit a tag names; GitHub resolves each pin
when a job starts, and a commit it cannot find fails there.

### 11. Attestations (K6, K22)

A job `attest` in `release.yml`, after `prepare`, on a `v*` tag alone,
downloads the release artifact and attests `release/dist/*` with
`actions/attest-build-provenance`: every file the release publishes,
`SHA256SUMS` among them, in one build-provenance statement signed by a
short-lived certificate bound to the run, with no key. It alone holds
`id-token: write` and `attestations: write`; `publish` needs it.
`SECURITY.md` gains "Verifying a release" (`gh attestation verify <file>
--repo Sakeerin/nova`) and `docs/releasing.md`'s release check verifies
each file. **The attestations have not run.** This pull request checks
their form alone, by the workflows' test and GitHub's reading of
`release.yml` on this pull request, where `attest` is skipped as a
tag-only job; the next real release is their first run and their proof,
and an `attest` that fails there stops that release before `publish`.

### 12. The MSRV job (K15)

`Swatinem/rust-cache` is gone from the MSRV job, with a comment saying
why: its post step ran `cargo metadata` under 1.78, which cannot read
`assert_cmd` 2.2.1's `edition2024` manifest, and saved a cache that
started every run cold (ADR 0063 §14, ADR 0064's R6, now closed). The
job compiles its check from nothing each run.

### 13. The lock (K4, K25 to K28)

`serde`, `serde_core` and `serde_derive` 1.0.229 to 1.0.230 and
`pin-project-lite` 0.2.17 to 0.2.19, off yanked versions, by `cargo
update --precise`: the spec's eight lines exactly. Then K25 to K28:
`pulldown-cmark` 0.13.6, `rustls` 0.23.47, `rustls-webpki` 0.103.17 and
`serde_json` 1.0.157, eight lines more, with the pins of `rustls` (the
runtime's, and `nova-cli`'s dev-dependency) and `pulldown-cmark` moved in
the manifests; 255 packages before and after; `zeroize` 1.8.2 kept. The
goldens' `rustls` texts did not change. Rust 1.78's check: clean.

### 14. The network steps (K21)

The main session's alone, each logged in its own record, all on
2026-12-13, and no test touches the network. One step more did, that
no one chose: the prototype's Rust 1.78 check named the toolchain as
CI does, `1.78.0`, which this machine did not have, and rustup's
auto-install downloaded it on 2026-12-14. It was found while the plan
was written and removed; the plan's checks name `1.78`, with rustup's
auto-install turned off. No other step of the prototype touched the
network. The four:
1. **`cargo-deny`:** `cargo install --locked cargo-deny` into a
   temporary root, no version given: 0.22.3, built in 1 min 41 s.
2. **RustSec's database:** a shallow clone, at its commit `9af89d8d`.
   `cargo-deny` 0.22.3 has no flag to point at a local copy: the check
   ran with a temporary `db-path` copy of `deny.toml`, removed after.
3. **The yanked packages:** the four index entries read (1.0.229 and
   0.2.17 yanked; 1.0.230, Rust 1.71, and 0.2.19, Rust 1.37, not), then
   the two `cargo update --precise` commands. And, on K25 to K28, the
   updates of §13, their crates fetched, and Rust 1.78's check. The
   step runs again, the main session's, the day the lock's commit is
   made.
4. **The actions' commits:** the spec's `gh api` reads were refused for
   the actions' repositories; the commits were read instead by `git
   ls-remote` of each public repository, anonymously and read-only (§10),
   and read again the same way on 2026-12-16, as the plan was written:
   each the same.

### 15. `SECURITY.md` and the docs (K19)

`SECURITY.md`'s "Audits": no external audit has been done and none is
booked; the hardening of 6.6, each part with its page; the pages written
for an auditor, and that an audit's report will be linked with what was
done about each finding. "Verifying a release" is new, before it, and
"Scope" says an attestation shows who made a file. `README.md` points to
"Verifying a release"; `docs/releasing.md` names the two new jobs the
tag starts and verifies each file's attestation; `CONTRIBUTING.md` asks
for `docs/security/unsafe.md` with each `unsafe`, and the inventory's
script after each change to the lock. `docs/stability.md` does not
change: its "Other `NOVA_` environment variables" already leave the new
variable outside the promise.

### 16. Departures

From the plan, and from the spec, each the user's or the main session's
ruling:
1. **Size** (K23, K29): one pull request of about 3,500 to 5,000 lines
   by the spec's estimate, against the plan's 1,000 to 2,000. **The
   prototype:** commits 3 to 9 add 7,699 lines and remove 121,
   `THIRD-PARTY-NOTICES`' 2,595 aside: the lock 27 and 25; the `unsafe`
   inventory and `forbid` 1,284 and 15; the dependency inventory 1,526
   and 37; the runtime's variable 415 and 5; the fuzz targets 2,407 and
   4; CI 827 and 62; the pages 1,283 and 43. This record and the notes
   add about 870 more, so about 8,570 lines added before the review's
   fixes: above K23's figure, on which the user had accepted one pull
   request. Shown these figures, the user kept one pull request (K29);
   the overrun is this departure. With K29's and K30's own text and the
   later rulings, the split measures 8,689 lines added, 990 of them this
   record and the notes, and 11,284 with `THIRD-PARTY-NOTICES`. The
   review's fixes (§21) bring it to 8,881 lines added and 121 removed, and
   11,476 with `THIRD-PARTY-NOTICES`, by `git diff --shortstat` from the
   spec's commit, `docs/superpowers` aside.
2. **The plan's "fed random input":** each target's inputs are embedded
   in one generated program, compiled once (K9).
3. **The client's URL and response-head parsers** join the plan's
   targets (K9), under the runtime's variable (K20, K24).
4. **No type-checker target:** the differential's mutators feed S0's
   checker on fixed seeds in the Selfhost job.
5. **`nova-cli` and `nova-codegen-cranelift` under `#![deny]`** (R4).
6. **The proptests' seeds fixed** (R13).
7. **Two new actions, both GitHub's,** `actions/cache` and
   `actions/attest-build-provenance`, beside one new tool.
8. **The advisory check in `release.yml` on a tag alone.**
9. **The notices cover `nova` and the runtime,** not the playground's
   wasm or the `.vsix`'s npm packages.
10. **ADR 0066's citation** of the plan for 6.6's fuzzing now reads
    `docs/phase-6-plan.md:754-758` (its dated note).
11. **A change to the runtime, test-only** (K20, K24).
12. **The attestations merged unrun** (K22).
13. **The prototype's findings against the spec:** `forbid` builds
    without `logos`'s feature, and a test holds the manifest (§3); the
    JSON round trip compares values (§7); four duplicates, not five (§5);
    the fallback texts and `crossbeam-channel`'s third-party file (§4);
    `serde_derive` is build-time, not in `nova`, the runtime and the
    playground as the spec's §2.3 has it; K25 to K28's versions and
    `mach`'s ignore, which the spec's §3.6, §3.12 and §7 did not have;
    the commits read by `git ls-remote`, not `gh api` (§14); the
    citations test beyond the spec's two forms, and over `SECURITY.md`
    (§1); the workflows' test beyond R30's rules (§6).
14. **A "Security" heading in the CHANGELOG** (K30), where R23 had none:
    under `[Unreleased]`, what 0.5.0 carried, which advisories touch
    Nova, and the versions now (§5). `SECURITY.md`'s "Disclosure", which
    names that heading for a release fixing a vulnerability in Nova
    itself, does not change.

### 17. The figures

All local, on one Linux machine, debug builds unless named:
- **The suite,** in three runs (`--lib --bins`, `--doc`, and the
  integration tests by three globs, `security` its own): 2,979 passed, 1
  failed, 9 ignored in 117 binaries at the base of the prototype; 3,007,
  1 and 9 in 119 after the pages, and 3,010, 1 and 9 with the review's
  three units (§21). The one failure, on this machine alone, is an IPv6
  test, red at the base too, the machine having no IPv6.
- **`selfhost.rs`:** 73 passed and 3 ignored throughout; between 191.53 s
  and 220.10 s a run across the parts.
- **The tests' own times:** the `unsafe` inventory about 1 s; the whole
  `security` binary about 1 s; the citations test about 0.5 s; the fuzz
  binary 14 s to 15 s; the inventory's `--check` about 6.4 s.
- **The lexer's cost** (§3); **the fuzz targets'** (§7).
- **The notices:** 129,728 bytes, 64 texts (§4).
- **fmt, both Clippy commands, CI's wasm32 Clippy, `nova fmt --check`
  over `std`, `examples` and `selfhost`, and Rust 1.78's check:** clean at
  each commit; the lock's sha256 unchanged from the K25 to K28 commit on.

### 18. The mutants

Each run once in the prototype, each restored; red unless named:
- **The `unsafe` inventory:** an `unsafe {}` in `time.rs`; an `unsafe fn`
  in `nova-hir` with its `forbid` removed; an `extern "C" {}`; a
  `transmute`; a `#[no_mangle]`; a `.c` file; a row deleted; a count
  changed in a row; `forbid` removed from `nova-parser`, and `deny` for
  it in `nova-lsp`; `deny` removed from `nova-cli`; an `unsafe` block in a
  test file. An `unsafe` in a comment, a doc comment, a string and a raw
  string counted by none (green, as meant). The scanner's units: raw
  strings or characters left unblanked, `#[test]` unread; and, after the
  review (§21), a field's span no longer ended at its `}`, and a nested
  `#![cfg(test)]` read as its file's, each red by its new unit alone.
  `logos`'s feature removed: the lint passed, and the manifest's test is
  red.
- **The dependency inventory:** a row removed, a version changed, a
  licence outside the list, a stale exception, an npm version, the
  summaries, ISC out of the allow-list (`cargo-deny` too), the
  `webpki-roots` exception out (both), `mach`'s ignore out (`cargo-deny`'s
  advisories), a crate out of the notices, a runtime mark, a text
  renumbered or altered (`--check`), the notices out of the pack step, a
  row's `where` or `runtime` changed, a notice's licence, the script
  changed. A dev row's licence changed with its summary: the tests pass
  and `--check` is red, by design.
- **The runtime's variable:** the lookup rule out; `localhost` as a
  prefix; the connect rule out of `open_connect`; after the seam; in
  `target_of`'s numeric branch alone; IPv4 alone; the unspecified
  address allowed; `ConnectionRefused`; the name misspelt; the read
  `false`. The canary stopped both connecting programs before any input
  under each of the last four; `fuzz.rs` not setting the variable
  stopped all five.
- **The fuzz targets:** a panic on a rare token pair in the parser;
  `MAX_DEPTH` 129; a lexer loop on a rare character; `std/json`'s
  `MAX_DEPTH` 1,000; `stringify` dropping the last key; a loop in `parse`
  on a rare character (the child limit naming the index); an `.unwrap()`
  in `std/regex`'s compiler; `\1` read as a literal; a redirect followed
  at `max_redirects(0)`; `url_of`'s port check out; the host's case kept;
  the host sliced a character late (the connect rule's error naming
  `27.0.0.1`). Each oracle broken in turn: the URL model taking user
  information, the JSON round trip comparing nothing, the regex subset
  reversed, the request head's oracle at 101 headers. **Survived, by
  design:** `MAX_HEADER_COUNT` raised in the runtime alone (the request
  target) and `RESPONSE_MAX_HEAD_BYTES` raised alone, since std checks
  the same limit again; each red with both sides raised. These are
  defence in depth that the targets cannot tell apart. **Survived,
  accepted:** the JSON target accepting any `differs` without the
  comparison, which nothing on a correct std shows.
- **The workflows:** 41 red, among them `@v4` restored, a commit of 39
  characters or with an uppercase or non-hex digit, no tag comment,
  `contents: write` at a top, `read-all`, a scope added, `id-token` on
  `publish`, `attest` without `attestations: write`, rust-cache back in
  MSRV, the tag conditions removed, the advisories job removed or
  calling another file, the triggers changed, the inventory's check or
  the fetch removed, `attest` or `advisories` out of `publish`'s `needs`,
  an advisory check in `ci.yml`, two versions of `cargo-deny`, the notices
  out of the pack step, the toolchain input removed or wrong, one pin on
  another commit. And, after the main session's ruling, `attest`'s
  `subject-path` changed, its download removed, its path or artifact
  changed, `publish`'s glob changed alone, a second subject: all red; both
  globs changed together: green, as meant. **Survived, accepted:** every
  use of an action moved to one other well-formed commit.
- **The citations test:** a cited test renamed in
  `crates/nova-index/tests/pack.rs`, with its old name left in a comment
  too; a cited golden moved; a page citing a missing file or directory;
  a line past the end, line 0, a reversed range, a range past the end; a
  function named by a prefix; a page removed; a bare `build.rs`; and its
  reading broken: citations read as nothing, no blanking, fences read,
  the line check removed, the name's end unchecked (the unit). A citation
  inside a fenced block: green, as meant.

### 19. What this pull request's CI runs first

The prototype could not run the workflows, macOS or Windows, or the
tag-only jobs. This pull request's CI runs first: the fuzz binary's time
on three systems, against K5's 30 s, and the two client targets'
loopback exchanges on macOS and Windows; the Dependencies job's first
build of `cargo-deny` and its cache, and the inventory under gawk; the
Advisories job against the database of its day, any finding new since
2026-12-13 going to the user before the merge; the MSRV job without its
cache; the Selfhost lines with the lexer's checked reads; the Release
workflow, with `THIRD-PARTY-NOTICES` in every archive, and `advisories`,
`attest` and `publish` skipped. The figures of those first runs are the
pull request's, not this record's.

### 20. The rule

The `unsafe` in the repository's Rust, its native sources and each
crate's lint are in `docs/security/unsafe.md`, held both ways by a test;
every crate with no `unsafe` forbids it. Every crates.io package of the
lock is in `docs/security/dependencies.md` with its licence and where it
goes, and every crate in `nova` is in `THIRD-PARTY-NOTICES`, held by
tests and by the script's `--check`; a licence, a source or an advisory
`deny.toml` does not allow fails, and each exception and ignore carries
its reason. The fuzz targets run on fixed seeds in every CI run, under
the runtime's test variable, so no input reaches DNS or leaves the
machine. Every workflow's token reads but where a job writes, every
action is pinned by its commit, and the release attests what it
publishes. Every claim of the security pages is held by a test or a
file, or named unheld, and every file, line and function they cite
exists. The records name `main`'s commits only, by 8 characters, and
pull request numbers; no local path, no person's name or email, no model
identifier.

### 21. The review's findings and their fixes

The plan's one fresh review of the branch's whole diff found eight
things, numbered here as it numbered them: two to fix and six small,
none blocking. Each was fixed in the smallest way or answered, test
first where a test could show it, in one commit after the records, and
the mutants the fixes touch ran again on that commit, with two more.
1. **The scanner's test spans ran past a `}`** (to fix). A
   `#[cfg(test)]` on a field ran past the `}` around it and took the next
   `{...}` as test code; one on an argument, whose `)` took the depth
   below 0, ran to the file's end. An `unsafe` there would have gone to
   the tests' table, a count by file, and not to the table an auditor
   reads. Two spans in `crates/nova-runtime/src/gc.rs` ran so; no mark
   was filed wrong. The span now ends at a `}` at depth 0, or where a `)`
   or `]` would take the depth below 0; the tables did not change.
   **Held by**
   `crates/nova-cli/tests/security.rs::the_scanner_ends_a_test_field_or_argument_with_its_list`,
   red before the fix, and a mutant that takes the `}` away.
2. **"Every lookup" said more than the code** (to fix). `bind`'s own
   lookup, `TcpListener::bind` in `nova_rt_net_listen`, and listeners
   are outside the variable, as the spec's §10 has it. §8, the threat
   model, `resolve.rs`'s module doc, and ADR 0067's and the Phase 6
   plan's notes now say a lookup a connect makes. No code changed.
3. **A nested `#![cfg(test)]` made its whole file test code.** It counts
   at the file's top alone, outside every `{`; `docs/security/unsafe.md`
   names the rule. **Held by**
   `crates/nova-cli/tests/security.rs::a_nested_cfg_test_leaves_the_file_outside_tests`,
   red before the fix, and a mutant.
4. **`#[export_name]`, `#[link_section]` and an `allow(unsafe_code)`
   under a `cfg_attr` went uncounted.** The lint flags the first two as
   it flags `#[no_mangle]`, in whose column they are counted now, and
   the third is an allow. None is written in the tree, so no table
   changed. **Held by**
   `crates/nova-cli/tests/security.rs::the_scanner_counts_export_name_link_section_and_a_conditional_allow`,
   red before the fix.
5. **The canary held the connect rule alone.** After its connect to
   `0.0.0.0` it asks for `http://canary.invalid/`, a reserved name, and
   stops the program unless the lookup rule refuses it. No run has shown
   this check red: no mutant takes the lookup rule alone out of a built
   program, and one that takes both out stops at the connect, first.
6. **`attest` runs before the advisories gate:** as the spec's §3.11 has
   it. An attestation of a file that is never published harms nothing,
   and `publish` still waits for the advisories. Not changed.
7. **"Duplicate versions on every pull request":** duplicates warn
   (K16), and the check of bans that fails is the wildcards'. `SECURITY.md`
   and the CHANGELOG now say so.
8. **Three small points.** The plan's index path for pulldown-cmark, its
   second pair of letters written ld for ll, a slip found and read right
   when the main session took the step; the plan stays as committed.
   `inventory.sh`'s reader of JSON strings undoes three escapes alone, and
   no field it reads holds another; a change would show, since `--check`
   compares bytes. The fallback text's choice, which a tie left to awk's
   order of `for (pk in count)`, now breaks a tie by the lower digest; the
   script then wrote `THIRD-PARTY-NOTICES` and
   `docs/security/dependencies.md` byte for byte as before.

## Consequences

- **The audit is not done:** the pages are what an auditor is handed,
  and 6.11's boundary ADR records the external audit as not done (the
  plan's risk 4), unless one is booked.
- **An advisory can fail the daily run at any time:** it is read against
  Nova and brought to the user, an update or an ignore with a reason,
  entered in `deny.toml` and the table of advisories met; a release
  waits for a clean check. GitHub stops a public repository's scheduled
  runs after 60 days without activity; the release's check still gates.
- **The next real release runs the attestations for the first time,**
  by 6.10's runbook, which verifies each file (K22).
- **The user's settings after the merge** (K17), a checklist from the
  main session: Dependabot alerts on; `main` protected, no force push,
  the required checks `ci.yml`'s jobs and Dependencies, not Advisories
  or Release; secret scanning and push protection, the test keys under
  `tests/tls/` public by design; the default token read-only and Actions
  not approving pull requests; private vulnerability reporting kept on.
  Later records note what was set.
- **ADR 0064's R6 is closed** (§12).
- **Pins move by hand,** each a pull request; the Node 20 majors stay
  until a change of their own.
- **An `unsafe` added, a lock changed, a page's citation moved** each
  fails a test until its page follows.
- **The spec's §10 items are additions:** `cargo-fuzz` and a nightly
  toolchain, Miri, sanitizers, a type-checker target, fuzzing the
  unpacker and the index; signing with a key, install scripts that
  verify attestations, reproducible builds, an SBOM; Dependabot's
  version updates; notices for the playground's wasm and the `.vsix`;
  new lints in the runtime; more from the test variable than K20 and K24
  give it.

## References

- Spec: `docs/superpowers/specs/2026-12-13-phase-6-6-hardening-design.md`,
  and the plan cut from this prototype,
  `docs/superpowers/plans/2026-12-14-phase-6-6-hardening.md`
- `docs/phase-6-plan.md` §4's 6.6, gate item 1, P7, §3 decisions 7 and 12,
  risk 4
- `docs/security/threat-model.md`, `docs/security/unsafe.md`,
  `docs/security/dependencies.md`, `SECURITY.md`, `deny.toml`,
  `THIRD-PARTY-NOTICES`
- ADRs 0009, 0010, 0020 and 0024 (the collector), 0013 (the poller), 0025
  (fuzzing mapped to Phase 6), 0031 (the index), 0052 (the depth limit),
  0062 (decision 12), 0063 (the playground, R6), 0064 (the stability
  promise, R6), 0065 (`jit.rs`), 0066 (`std/regex`), 0067 (the client),
  0068 (HTTPS)
