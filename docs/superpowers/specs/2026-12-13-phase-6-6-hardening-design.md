# Phase 6.6: Hardening

- **Date:** 2026-12-13. **Status:** approved by the user on 2026-12-13,
  with their answers K20 to K24 on the draft (§11), R1 to R30 approved
  with it (R11 as K20 and K24 change it, R21 as K21 changes it).
- **The user's decisions** that bind 6.6, all of 2026-12-13: from 6.6's
  brainstorm, K1 to K19, and on this draft, K20 to K24. Each is quoted in
  §11, with this spec's own recommendations, R1 to R30, for the user to
  approve or change.
- **Branch:** `claude/loving-archimedes-frtf5q-66` (R1), from `main` at
  `1b267032` (6.5b merged, Sakeerin/nova#160, ADR 0068). Nothing is
  pushed without the user's word.
- **The records' rule:** every record this pull request writes names
  `main`'s commits only, by 8 characters; pull request numbers are
  allowed; no local or scratch path, no person's name or email, no model
  identifier; the user is "the user".
- **Inputs:** `docs/phase-6-plan.md`'s 6.6 (`:748-772`), gate item 1
  (`:41-46`), P7 (`:107-111`), §2 item 1 (`:141-167`), §3 decisions 7
  (`:339-343`) and 12 (`:373`), the order (`:394-395`), §5's testing,
  dependencies, CI time and GitHub's settings (`:879-910`) and risk 4
  (`:938-941`); ADR 0062's decisions 7 and 12, and what ADRs 0063 to
  0068 hand to 6.6 (§2.8); `SECURITY.md`; `docs/stability.md`; the 6.5a
  and 6.5b specs, whose shape this one keeps; the research of 2026-12-13
  at `1b267032`, read-only: the `unsafe` count by a scan blind to
  comments and strings, the lock and `cargo tree` for the four release
  targets, cargo's local index cache, hostile inputs through an existing
  debug `nova`, and read-only reads of the repository's settings. What
  the research could not check on its machine is marked "unverified
  here", and §4 says who checks it, when, and with what. Facts about a
  crate are read from the version `Cargo.lock` holds and cited "crate",
  with the file and line in that crate.

## 1. What 6.6 delivers

The plan's 6.6 asks for "what an auditor is handed, and checks that
keep it true" (`docs/phase-6-plan.md:749`): a threat model, the
`unsafe` inventory held by a test, `#![forbid(unsafe_code)]` where there
is no `unsafe`, the dependency inventory, fuzz targets in `cargo test` on
fixed seeds, the dependency check in CI, `permissions:` in every
workflow and an ADR (`:750-761`). With K1 to K24, 6.6 delivers:
1. **Three pages in `docs/security/`** (K18): `threat-model.md`, each
   surface of the plan's §2 item 1 and of ADRs 0063 to 0068, its
   defences and what is left; `unsafe.md`, the `unsafe` inventory as a
   table; `dependencies.md`, the dependency inventory as tables (K11).
   Every claim in them is held by a test or a file, or named as unheld
   (§3.1).
2. **Tests that hold the inventories** (K11): the `unsafe` table against
   the code, file by file and kind by kind; the dependency table against
   `Cargo.lock`, the manifests, `deny.toml` and the VS Code extension's
   lock (§3.2, §3.4).
3. **`#![forbid(unsafe_code)]`** at the library and binary roots of the
   20 crates with no `unsafe`, `nova-lexer` among them with `logos`'s
   `forbid_unsafe` feature, the lock unchanged (K10, §3.3).
4. **`THIRD-PARTY-NOTICES`,** the licence texts of the 125 crates linked
   into `nova`, the runtime's 27 among them, made by a small script of
   the repository's own, in the release archive, and a test that every
   such crate is in it (K12, §3.5).
5. **The dependency check, `cargo-deny`** (K1), installed by `cargo
   install --locked` at a pinned version and cached by that version
   (K2), with `deny.toml`: licences, bans and sources on every pull
   request; advisories daily, on a pull request that changes
   `Cargo.lock` or `deny.toml`, and in `release.yml` before the publish,
   which it gates, so that an upstream advisory fails no unrelated pull
   request (K14, K16, §3.6, §3.9).
6. **Fuzz targets in `cargo test`, on fixed seeds** (K3, K5, K9): the
   lexer and the parser called directly; `std/json`, `std/regex`, the
   HTTP request parser, and the client's URL and response-head parsers
   through generated Nova programs, each target's inputs embedded in one
   program compiled once; on Linux, macOS and Windows, about 30 s for
   all of them together (§3.7). The programs run under a new test-only
   runtime variable, `NOVA_TEST_LOOPBACK_ONLY`, under which every lookup
   but `localhost`'s fails at once, with a fixed error and no DNS (K20),
   and every connect to an address outside loopback, IPv4 or IPv6,
   fails with a fixed error of its own before any socket is made (K24),
   so that no fuzzed URL can reach DNS or leave the machine even on a
   parser bug (§3.7).
7. **The workflows hardened:** `permissions: contents: read` at the top
   of every workflow, writes granted only to the jobs that write (K8);
   every action pinned by its commit, the tag in a comment (K7); GitHub
   artifact attestations for the release's assets (K6), first run at the
   next real release (K22); the MSRV job
   without `Swatinem/rust-cache` (K15, ADR 0064's R6) (§3.8 to §3.11).
8. **The four yanked packages updated** (K4): `serde`, `serde_core` and
   `serde_derive` 1.0.229 to 1.0.230, and `pin-project-lite` 0.2.17 to
   0.2.19, by `cargo update --precise`, MSRV 1.78 kept (§3.12).
9. **`SECURITY.md`** (K19): no external audit yet; what 6.6 did; the
   pages ready for a future auditor; how to verify a release (§3.13).
10. **ADR 0069** and the notes (§8); after the merge, the main session
    hands the user a checklist of GitHub's settings (K17, §3.14).

**What changes, and what does not.** No change to the language, std,
the CLI or any error a program meets. The runtime gains one test-only
variable (K20, K24): unset, nothing changes; set, a lookup of any name
but `localhost` fails at once with an error of its own, and so does a
connect to any address outside loopback, before its socket; like
`NOVA_TEST_TLS_ROOTS` it is not promised (`docs/stability.md:77-78`).
The lock changes by
eight lines, four versions and their checksums (K4); no package is
added. `nova-lexer`'s manifest turns on a feature of a crate it has
(K10). One new CI tool, `cargo-deny`, installed by CI at a pinned
version (K1, K2); two new actions, both GitHub's, `actions/cache` (K2)
and `actions/attest-build-provenance` (K6); one new workflow; no
rustup target, nightly toolchain or new crate (K3). The release archive
gains one file. Before `1.0.0` the promise is not in force
(`docs/stability.md:197-202`); nothing here touches what it covers.
All of it is one pull request, larger than the plan's estimate (K23,
§3.15 item 1). The network steps outside CI are four, the main
session's alone, each logged (K21, §4).

## 2. The starting point

Read at `1b267032`; nothing built in the repository. "S0" is the Rust
compiler under `crates/`, "N" the Nova compiler under `selfhost/`.

### 2.1 The surfaces

No threat model exists (`docs/security/` does not exist; the 6.0 plan
names it "6.6's, to come",
`docs/superpowers/plans/2026-11-27-phase-6-0-the-plan-and-adr-0062.md:1245`).
The plan's §2 item 1 lists the surfaces: `std/http`'s parsing,
`std/json`'s depth, `std/crypto` on `ring`, the blog's sessions (ADR
0046), the collector and executor, `nova dev`, the WASM shim (ADR 0041),
the index and downloads, and this phase's playground and client; and,
outside the repository, the firm and GitHub's settings
(`docs/phase-6-plan.md:163-167`). The research found 18, each with
where it lives, what defends it now and what is left (that last its
reading, not a test's):
1. **The compiler on untrusted source.** `nova_lexer::lex`
   (`crates/nova-lexer/src/lib.rs:53`), `nova_parser::parse`
   (`crates/nova-parser/src/lib.rs:46`), on a 64 MB thread
   (`crates/nova-driver/src/lib.rs:771`). Defences: the parser's depth
   limit of 128, P0002 past it (`crates/nova-parser/src/lib.rs:39`, ADR
   0052, `crates/nova-parser/tests/depth.rs`); invalid UTF-8 refused
   before the lexer; three proptests "never panics" on random seeds
   (`crates/nova-lexer/tests/lexer_tests.rs:127-157`,
   `crates/nova-parser/tests/parser_tests.rs:888-905`); the
   differential's fuzzers through S0 as a subprocess (§2.4). Left: no
   in-process fuzz target; no time or memory bound on a compile; a
   `nova` panic is exit 101, "a bug to report" (`docs/stability.md:49-50`).
2. **The package manager, the index and downloads**
   (`crates/nova-index/src/`, `ureq` `=3.2.1` with `rustls`, ADR 0031).
   Defences (ADR 0031 `:48-53`, `:64-68`): SHA-256 against the lock
   before unpacking; 100 MiB and 10,000 entries
   (`crates/nova-index/src/cache.rs:20-23`); entries confined, no
   symbolic links; at most 5 redirects, no token on one; tests in
   `crates/nova-index/tests/pack.rs` (`a_symbolic_link_is_refused`,
   `:166`; `unpacking_refuses_what_could_escape_or_merge`, `:199`;
   `limits_stop_unpacking`, `:279`) and `sync.rs`
   (`a_locked_versions_checksum_never_changes`, `:426`); no build
   scripts in `nova.toml` (`crates/nova-pm/src/manifest.rs:111`). Left:
   the index's integrity is GitHub's; no signatures; no fuzzing of the
   unpacker or the index's lines.
3. **The runtime's FFI and `unsafe`** (`crates/nova-runtime/src/`, 116
   `#[no_mangle]` functions called by compiled code, `gc_stack.c`).
   Defences: SAFETY comments; source scans that the intrinsics cannot
   panic (`no_bytes_intrinsic_can_panic`, `bytes.rs:434`, and eight
   more: `crypto.rs:511`, `file.rs:587`, `fs.rs:949`, `http.rs:672`,
   `io.rs:369`, `net.rs:4860`, `resolve.rs:539`, `tls.rs:2052`); bounds
   checks and a Nova panic abort (`lib.rs:1008-1024`); the GC's ignored
   scan tests, advisory in CI (`.github/workflows/ci.yml:120-121`, ADR
   0010). Left: no Miri or sanitizer run; the collector's soundness
   argued in ADRs 0009, 0010, 0020 and 0024.
4. **`std/http`'s server:** `parse_request_head`
   (`std/http/lib.nova:672`) and `read_request` (`:1403`) over
   `nova_rt_http_parse_request` (`crates/nova-runtime/src/http.rs:164`,
   `httparse` 1.10.1). Defences: a head of at most 8 KiB and 100
   headers, hard ceilings (`http.rs:45`, `:53`), `Limits` only stricter,
   a body of 1 MiB by default (`std/http/lib.nova:343-363`); 10 s for a
   request (`SERVER_REQUEST_MS`, `:1677`); goldens `http_malformed`,
   `http_limits`, `http_partial`, `http_offsets`, `http_server_wire`.
   Left: one core and `FD_SETSIZE` (ADR 0013, ADR 0067 `:859`); no
   fuzzing.
5. **The client, its lookup thread and TLS** (6.5a, 6.5b). Defaults of
   30 s, a 10 MiB body, 10 redirects; a response head of at most 64 KiB
   (`http.rs:59`); at most 8 lookup threads
   (`crates/nova-runtime/src/resolve.rs:85`); TLS steps inside
   `catch_unwind` (`a_step_made_to_panic_is_a_tls_failure_and_its_entry_is_gone`,
   `tls.rs:2021`); `NOVA_TEST_TLS_ROOTS` for loopback peers alone
   (`a_loopback_peer_gets_the_test_roots_and_any_other_peer_the_bundled_roots`,
   `tls.rs:1926`); `https` to `http` refused. Left (ADR 0068
   `:1180-1183`): roots stale in built programs; no revocation, no
   system store, no pinning; the variable outside the promise
   (`docs/stability.md:77-78`); no fuzzing of the URL or response-head
   parsers.
6. **`std/json`:** `parse` (`std/json/lib.nova:642`) returns
   `JsonError` (`:67-73`); depth at most 128 (`MAX_DEPTH`, `:114`);
   `stringify` panics past 100,000 levels (`:209`, `:411-414`), which
   `parse`'s output cannot reach. Goldens `json_depth_*`, `json_parse_*`.
7. **`std/regex`:** `Regex::new` returns `RegexError`
   (`std/regex/lib.nova:158`); at most 10,000 instructions (`:181-184`),
   128 open groups (`:576`) and counts of 1,000 (`:578`); a linear-time
   Pike VM; goldens `regex_limits`, `regex_linear`; the oracle's soup,
   "where Nova must not panic" (`crates/nova-cli/tests/regex_oracle.rs:19-21`).
8. **`std/crypto` on `ring`** (`crates/nova-runtime/src/crypto.rs`,
   64 KiB caps at `:94`, `:103`; `no_crypto_intrinsic_can_panic`).
9. **The blog's sessions and SSR** (ADR 0046): CI's `blog.mjs` checks
   that a script in a title stays text and a form without its CSRF token
   is refused (`.github/workflows/ci.yml:259-265`).
10. **`nova dev`** (`crates/nova-cli/src/dev/server.rs`): `127.0.0.1`
    only (`:4`), the `Host` checked against DNS rebinding, paths kept in
    `dist`, a head of at most 16 KiB (`:35`).
11. **The playground and its frame** (6.1): the page's policy
    `default-src 'none'`, the runner by hash
    (`tools/playground/index.html:12`); each Run in an iframe with
    `sandbox="allow-scripts"`, a nonce and `connect-src 'none'`
    (`tools/playground/page.js:190-199`), held by
    `tests/browser/playground.mjs:191-192`; the compiler crate under
    `#![deny(unsafe_code)]` (`crates/nova-playground/src/lib.rs:15`).
    Left: one origin for the account's project sites (plan `:924-927`).
12. **The WASM shim** (ADR 0041): a program is trusted code in its page.
13. **The language server** (`crates/nova-lsp/`): stdio, no process or
    network; std's sources written read-only under `$NOVA_HOME/std/`.
    Left: untrusted workspace files reach item 1's front end.
14. **Release assets and install scripts:** `release.yml` publishes 4
    archives, the `.vsix`, std's docs, the two scripts and `SHA256SUMS`
    (`.github/workflows/release.yml:297-402`); the scripts check the
    archive against `SHA256SUMS` from the same base
    (`tools/install/install.sh:114-123`; tests
    `a_checksum_mismatch_installs_nothing`,
    `crates/nova-cli/tests/install_scripts.rs:417`, and
    `an_archive_missing_from_sha256sums_installs_nothing`, `:441`).
    Left: no signature or attestation; "intact, not who made it"
    (`SECURITY.md:59-60`).
15. **`extern` in Nova programs and the JIT's `dlopen`**
    (`crates/nova-runtime/src/jit.rs:33-66`; the JIT entry's `transmute`,
    `crates/nova-codegen-cranelift/src/lib.rs:62`): out of scope by
    `SECURITY.md:65-68`, "running a program ... runs that program's code
    by design".
16. **External tools `nova` runs:** `cc`, `clang`, `llc`
    (`crates/nova-driver/src/link.rs`), `wasm-opt`, browsers.
17. **The VS Code extension** (`tools/vscode-nova/`): 9 npm packages
    ship in the `.vsix` (§2.3).
18. **CI and GitHub** (§2.5, §2.6).

### 2.2 `unsafe` today

Counted by the research with every comment, string and character
literal blanked first; test code is a file under a crate's `tests/`,
`benches/` or `examples/`, an item after `#[cfg(test)]` or `#[test]`,
and a file a `#[cfg(test)] mod x;` names (five
`crates/nova-typeck/src/check/*_tests.rs`). Re-run for this spec, the
same figures. **Outside test code:** 180 `unsafe` blocks, 99 `unsafe
fn`s, 1 `unsafe impl`, 2 `unsafe fn` pointer types, no `unsafe trait`
and no `unsafe extern` block; 120 `#[no_mangle]` (116 in the runtime, 4
in the playground); 2 `extern` blocks (`gc.rs`, for `gc_stack.c`); 3
`transmute`s (`crates/nova-codegen-cranelift/src/lib.rs:62` and two in
`crates/nova-runtime/src/task.rs`). **In tests:** 466 blocks, 28
`unsafe fn`s, 2 `extern` blocks, 10 `transmute`s. Plus
`crates/nova-runtime/src/gc_stack.c`, C built by `build.rs`.

| File (outside tests) | block | fn | impl | fn type | `#[no_mangle]` | `extern {}` | `transmute` |
|---|---|---|---|---|---|---|---|
| `crates/nova-cli/src/cmd/run.rs` | 0 | 0 | 1 | 0 | 0 | 0 | 0 |
| `crates/nova-codegen-cranelift/src/lib.rs` | 1 | 0 | 0 | 0 | 0 | 0 | 1 |
| `crates/nova-playground/src/abi.rs` | 2 | 2 | 0 | 0 | 4 | 0 | 0 |
| `crates/nova-runtime/src/bytes.rs` | 14 | 11 | 0 | 0 | 10 | 0 | 0 |
| `crates/nova-runtime/src/crypto.rs` | 8 | 5 | 0 | 0 | 5 | 0 | 0 |
| `crates/nova-runtime/src/file.rs` | 2 | 5 | 0 | 0 | 5 | 0 | 0 |
| `crates/nova-runtime/src/fs.rs` | 15 | 12 | 0 | 0 | 17 | 0 | 0 |
| `crates/nova-runtime/src/gc.rs` | 8 | 0 | 0 | 0 | 1 | 2 | 0 |
| `crates/nova-runtime/src/gc/pages.rs` | 3 | 0 | 0 | 0 | 0 | 0 | 0 |
| `crates/nova-runtime/src/http.rs` | 5 | 2 | 0 | 0 | 2 | 0 | 0 |
| `crates/nova-runtime/src/io.rs` | 2 | 5 | 0 | 0 | 5 | 0 | 0 |
| `crates/nova-runtime/src/jit.rs` | 2 | 0 | 0 | 0 | 0 | 0 | 0 |
| `crates/nova-runtime/src/lib.rs` | 7 | 23 | 0 | 0 | 31 | 0 | 0 |
| `crates/nova-runtime/src/log.rs` | 0 | 0 | 0 | 0 | 3 | 0 | 0 |
| `crates/nova-runtime/src/net.rs` | 49 | 14 | 0 | 0 | 9 | 0 | 0 |
| `crates/nova-runtime/src/poll.rs` | 13 | 0 | 0 | 0 | 0 | 0 | 0 |
| `crates/nova-runtime/src/process.rs` | 4 | 2 | 0 | 0 | 9 | 0 | 0 |
| `crates/nova-runtime/src/signal.rs` | 3 | 0 | 0 | 1 | 1 | 0 | 0 |
| `crates/nova-runtime/src/task.rs` | 35 | 16 | 0 | 1 | 9 | 0 | 2 |
| `crates/nova-runtime/src/time.rs` | 0 | 0 | 0 | 0 | 2 | 0 | 0 |
| `crates/nova-runtime/src/tls.rs` | 7 | 2 | 0 | 0 | 1 | 0 | 0 |
| `crates/nova-runtime/src/ui.rs` | 0 | 0 | 0 | 0 | 6 | 0 | 0 |

In tests, by file: `run_tests.rs` 2 blocks and 2 `extern` blocks;
`bytes.rs` 7 and 1 fn; `file.rs` 42; `fs.rs` 3; `gc.rs` 7; `gc/pages.rs`
7; `http.rs` 3; `io.rs` 8; `jit.rs` 1; `lib.rs` 30 and 4 fns; `net.rs`
142 and 1 fn; `task.rs` 186 and 21 fns; `tls.rs` 22 and 1 fn;
`signal_sigint.rs` 2; `signal_sigterm.rs` 4. Every other file: none.

**Crates.** Four have `unsafe`: `nova-runtime`; `nova-cli` (one
`unsafe impl Send for Compiled`, `crates/nova-cli/src/cmd/run.rs:146`,
and two test blocks); `nova-codegen-cranelift` (the JIT entry's
`transmute`, `crates/nova-codegen-cranelift/src/lib.rs:62`); and
`nova-playground` (in `abi.rs`, for wasm32). **Twenty have none in any
target:** `nova-ast`, `nova-bench-http`, `nova-bundler`,
`nova-codegen-llvm`, `nova-codegen-wasm`, `nova-diagnostics`,
`nova-doc`, `nova-driver`, `nova-fmt`, `nova-hir`, `nova-index`,
`nova-lexer`, `nova-lsp`, `nova-mir`, `nova-parser`, `nova-pm`,
`nova-resolver`, `nova-test`, `nova-typeck` and `nova-std`
(`std/lib.rs`). Their roots: `src/lib.rs` for 18, `src/main.rs` for
`nova-bench-http`, `std/lib.rs` for `nova-std`.

**Lint attributes:** only `#![deny(unsafe_code)]` at
`crates/nova-playground/src/lib.rs:15` and `#![allow(unsafe_code)]` at
`crates/nova-playground/src/abi.rs:15`, whose comment says "6.6
inventories `unsafe` by file"; no other crate root has an inner
attribute; no `[lints]` table anywhere. The lint counts `#[no_mangle]`
(`docs/superpowers/plans/2026-11-28-phase-6-1-the-playground.md:1716`).

**`logos`:** `nova-lexer`'s `#[derive(logos::Logos)]`
(`crates/nova-lexer/src/lib.rs:651`) expands to `unsafe {
lex.read_byte_unchecked(..) }` in the deriving crate unless `logos`'s
`forbid_unsafe` feature is on (crate
`logos-codegen-0.14.4/src/generator/context.rs:67-72`); the feature runs
`logos` → `logos-derive` → `logos-codegen` (crate
`logos-0.14.4/Cargo.toml` `[features]`, `logos-derive-0.14.4/Cargo.toml:58`,
`logos-codegen-0.14.4/Cargo.toml:86`) and turns on no optional
dependency, so the lock does not change; `logos`'s own reader takes the
checked path too (crate `logos-0.14.4/src/lexer.rs:16-18` and four more
pairs). `nova-lexer` takes `logos` from the workspace, `logos = "0.14"`
(`Cargo.toml:52`; `crates/nova-lexer/Cargo.toml:20`), and is its only
user. Whether `forbid` fires on the derive's output, and the checked
reads' cost, are unverified here.

### 2.3 Dependencies and licences

- **`Cargo.lock`:** `version = 3`; 255 packages, 231 from crates.io and
  24 workspace members; no git source, no other registry. Every member
  is `MIT OR Apache-2.0`; four are unpublished
  (`crates/nova-cli/tests/release_manifests.rs:26-31`).
- **Where each goes** (`cargo tree --locked --offline -e
  normal,no-proc-macro --target T -p nova-cli` for the four release
  targets; re-run for this spec for `nova`, the runtime and the
  playground, the other counts the research's): **125 packages are linked into the
  release `nova`; 27 of them into the runtime archive**, so into every
  native program (anyhow, ariadne, cfg-if, codespan-reporting,
  getrandom 0.2.17, httparse, libc, once_cell, pin-project-lite, ring,
  rustls, rustls-pki-types, rustls-webpki, serde, serde_core, subtle,
  termcolor, tracing, tracing-core, unicode-width, untrusted,
  webpki-roots, winapi-util, windows-link, windows-sys 0.61.2, yansi,
  zeroize); 21 into the playground's wasm; 18 are build-time only for
  `nova` (proc macros, build dependencies); 74 dev, test and bench only;
  11 serve other targets; 3 are reached by no build here.
- **Licences of the 231** (as written): 125 `MIT OR Apache-2.0`, 31
  `MIT`, 16 `Apache-2.0 WITH LLVM-exception`, 13 `Apache-2.0 OR MIT`, 12
  `MIT/Apache-2.0`, and 17 rarer expressions; 16 use the old `/` form.
  **Eight licence identifiers satisfy all 231:** MIT, Apache-2.0,
  Apache-2.0 WITH LLVM-exception, ISC, BSD-2-Clause, BSD-3-Clause,
  Unicode-3.0 and CDLA-Permissive-2.0. Those that MIT or Apache-2.0
  alone cannot satisfy, and where they go (re-checked for `nova`'s 125):
  `Apache-2.0 WITH LLVM-exception`, the 11 `cranelift*` crates linked
  into `nova`, `regalloc2`, `target-lexicon` and
  `wasmtime-jit-icache-coherence` (and `cranelift-codegen-meta`,
  `cranelift-isle`, build time); `ISC`, `rustls-webpki` 0.103.15 and
  `untrusted` 0.9.0 (`nova` and the runtime); `Apache-2.0 AND ISC`,
  `ring` 0.17.14 (both); `BSD-3-Clause`, `subtle` 2.6.1 (both);
  `BSD-2-Clause`, `mach` 0.3.2 (`nova` on macOS, through `region` and
  `cranelift-jit`); `(MIT OR Apache-2.0) AND Unicode-3.0`,
  `unicode-ident` 1.0.24 (build time only); `CDLA-Permissive-2.0`,
  `webpki-roots` 1.0.12 (both). `LGPL-2.1-or-later` appears only as an
  alternative (`r-efi`, dev only).
- **The release archive** holds `README.md`, `LICENSE-MIT`,
  `LICENSE-APACHE` and `LICENSE-CDLA-PERMISSIVE-2.0`
  (`.github/workflows/release.yml:108`, H28 of 6.5b); no notice for the
  BSD, ISC or LLVM-exception crates in `nova`, nor for the runtime's in
  every program. `crates/nova-cli/tests/install_scripts.rs:147-186`'s
  `pack` copies the same four files "as release.yml does".
- **Licence files on disk** for the 125: three crates ship none
  (`codespan-reporting` 0.11.1, `Apache-2.0`; `wasm-encoder` 0.243.0;
  `wasmtime-jit-icache-coherence` 18.0.4). One text per crate, MIT
  where offered, and identical texts kept once: 64 texts, about 95 KB
  (this spec's estimate, not the script's output).
- **Duplicates:** `bitflags` 1.3.2 and 2.13.1; `getrandom` 0.2.17 and
  0.3.4 (dev only); `hashbrown` 0.13.2, 0.14.5 and 0.16.1; `syn` 2.0.119
  and 3.0.3 (build time); `windows-sys` 0.52.0 and 0.61.2.
- **Path-only dev-dependencies:** 13, in `nova-codegen-llvm` (4),
  `nova-doc` (2), `nova-driver` (1), `nova-mir` (3), `nova-playground`
  (1) and `nova-typeck` (2), "which `cargo package` strips"
  (`Cargo.toml:26`).
- **Pins held by MSRV 1.78:** `wasm-encoder`/`wasmparser` `=0.243.0`,
  `lsp-server` `=0.7.8`, `pulldown-cmark` `=0.13.4`, `ureq` `=3.2.1`,
  `regex` `=1.13.1` and `rustls` `=0.23.45` (dev), `webpki-roots`
  `=1.0.12`; `.cargo/config.toml:6-7` sets
  `incompatible-rust-versions = "fallback"`.
- **Yanked,** per cargo's local index cache of 2026-12-12 02:04 UTC, not
  crates.io now: `serde`, `serde_core`, `serde_derive` 1.0.229
  (`Cargo.lock:1690-1717`) and `pin-project-lite` 0.2.17
  (`Cargo.lock:1325-1328`); not yanked there: 1.0.230 (declaring Rust
  1.71) and 0.2.19 (Rust 1.37), whose dependency lists equal the locked
  versions'. All four are in `nova`, the runtime and the playground.
  The new versions are not downloaded on the research's machine.
- **Outside Cargo:** `tools/vscode-nova/package-lock.json`, lockfile v3,
  270 packages from the npm registry, 9 shipped in the `.vsix`
  (`vscode-languageclient` 10.1.2, `vscode-jsonrpc` 9.0.3,
  `vscode-languageserver-protocol` 3.18.4, `-textdocument` 1.0.15,
  `-types` 3.18.4, `balanced-match` 4.0.4, `brace-expansion` 5.0.12,
  `minimatch` 10.2.6 under BlueOak-1.0.0, `semver` 7.8.5 under ISC); CI
  installs `playwright@1.56.1`, `lighthouse@13.5.0` and
  `binaryen@132.0.0` by exact version.
- **Advisories:** unknown here; no database on disk, no network. From
  memory only, `mach` is named unmaintained by RUSTSEC-2020-0168
  (unverified).

### 2.4 Fuzzing today

- **The differential's fuzzers** (`crates/nova-cli/tests/selfhost/fuzz.rs`,
  2,090 lines): splitmix64, "so that no crate is needed and a seed names
  the same soup on every system" (`:1-8`, `:63-95`); `soup`, `mutate`,
  `deep`, `edges` and seven more kinds; every input through S0 as a
  subprocess beside N, so a panic in S0's front end already fails the
  Selfhost job. Only there (`test = false`, `crates/nova-cli/Cargo.toml:24-30`).
  `fuzz.rs` imports `nova_diagnostics::FileId` alone (`:61`), and
  `selfhost.rs` takes it by `#[path]` (`:147-152`).
- **The regex oracle** (`crates/nova-cli/tests/regex_oracle.rs`, 858
  lines): splitmix64 copied (`:52-80`); seeds `0x0006_0004_5EED_0001`
  and `_0002` (`:38`); every case in one generated program, literals
  escaped by `nova_string` (`:497-519`), one function per hundred cases
  and an `async fn main` that yields between them (`:587-612`); run by
  `nova run` with a fresh `NOVA_HOME` (`:742-764`); 9.81 s in the suite
  (ADR 0066 `:474`).
- **proptest** 1.8.0: the three tests of §2.1 item 1, 256 cases on a
  random seed each run (crate `proptest-1.8.0/src/test_runner/config.rs:164`,
  `:183`), fixable by `rng_seed: RngSeed::Fixed(n)` (`:201-212`); no
  `proptest-regressions/` tracked.
- **A bound on a child:** `selfhost.rs`'s `CHILD_LIMIT`, 120 s, and its
  helper that kills a child past it (`:210-260`).
- **No `fuzz/`, `cargo-fuzz`, nightly toolchain or libFuzzer;**
  `.gitignore:2` holds `/fuzz/target` from the master spec's plan.
- **Reaching std from a program:** `json::parse` gives `Err(JsonError)`,
  `Regex::new` `Err(RegexError)`, `parse_request_head` `Err(HttpError)`
  or `Ok(None)`; a Nova panic prints `nova: panic: ...` and aborts the
  whole process (`crates/nova-runtime/src/lib.rs:1008-1024`), so the
  inputs after it go untested. The client's parsers are private:
  `url_of` (`std/http/lib.nova:3293`) and `redirect_url` (`:3416`) are
  `fn`, and `http_parse_response` is "Std-only"
  (`crates/nova-resolver/src/lib.rs:881-893`); a program reaches them
  only through `send`. `exchange` refuses a deadline below 1 ms before
  it reads the URL (`std/http/lib.nova:2750`, `url_of` at `:2768`), and
  a request with `max_redirects(0)` returns a redirect as it is
  (`:2785`, `:2615-2620`).
- **Measured by the research** with an existing debug `nova` (its match
  with this tree unverified), fixed seeds: 296 hostile front-end inputs
  (1.6 MB) through `--dump-tokens` and `--dump-ast`, no crash, 0.23 s
  for all through the AST; 2,000 JSON inputs, no panic, 1.8 s with the
  check; 1,000 regex patterns with five operations each, no panic, 2.0
  s; 2,000 request heads, no panic, 3.2 s.

### 2.5 The workflows

| Workflow | Triggers | Jobs | `permissions:` |
|---|---|---|---|
| `ci.yml` (656 lines) | push to `main`, every pull request | 20 | none |
| `benchmarks.yml` (43) | push to `main` | 1 | none |
| `release.yml` (402) | a `v*` tag; a pull request on 11 paths (`:12-27`) | build ×4, vsix, std-docs, prepare, publish | `contents: read` (`:30-31`); `publish` `contents: write` (`:384-385`) |
| `release-gate.yml` (171) | `workflow_dispatch` | 6 | `contents: read` (`:19-20`) |
| `publish-crates.yml` (101) | `workflow_dispatch` | 1 | `contents: read` (`:36-37`) |

- **57 `uses:`, none by commit:** `actions/checkout@v4` ×18,
  `actions/setup-node@v4` ×5, `actions/upload-artifact@v4` ×6,
  `actions/download-artifact@v4` ×2, `dtolnay/rust-toolchain@stable`
  ×13, `dtolnay/rust-toolchain@1.78` ×1, `Swatinem/rust-cache@v2` ×12;
  by file, `ci.yml` 35, `release.yml` 15, `benchmarks.yml` 3,
  `release-gate.yml` 3, `publish-crates.yml` 1 (`grep -c`; the
  research's total of 63 was a slip, its parts are right).
  `dtolnay/rust-toolchain`'s refs are branches, "whose branch ref could
  change under it" (`publish-crates.yml:87-91`). The commits CI
  resolved on `main`'s run of 2026-12-13, read by the research from its
  logs: checkout `11d5960a326750d5838078e36cf38b85af677262`, rust-cache
  `d1527c8f67ef9af357290475d4af4b0fab8f12e0`, rust-toolchain@stable
  `e3de266d830a87de7ef0d2a8fd0427848d6e58f1`, @1.78
  `0e59212cf88c6551a3acd6a78030b7a19ff88cb8`, setup-node
  `49933ea5288caeca8642d1e84afbd3f7d6820020`, upload-artifact
  `ea165f8d65b6e75b540449e92b4886f43607fa02`; `download-artifact`'s
  was not read. Every job warns that the `v4` actions target Node 20.
- **The token:** a `ci.yml` run logged "Contents: read, Metadata: read,
  Packages: read" with no `permissions:` block, so the repository's
  default appears read-only (inference). No `pull_request_target`,
  `workflow_run` or `issue_comment` trigger; no `${{ github.event.* }}`
  in a script; `persist-credentials: false` only at
  `publish-crates.yml:59-60`.
- **The MSRV job** (`ci.yml:454-541`) sets `RUSTUP_TOOLCHAIN: "1.78.0"`
  job-wide (`:480`) and uses `Swatinem/rust-cache@v2` (`:488`), whose
  post step runs `cargo metadata` under 1.78, fails on `assert_cmd`
  2.2.1's `edition2024` manifest and saves a cache of 1,700 bytes; the
  job passes (ADR 0063 §14, R6; ADR 0064 `:261-263`, S10).
- **Tests that read workflow text:**
  `crates/nova-cli/tests/release_manifests.rs:348-400` (release-gate's
  steps by their six-space `- ` indent) and
  `crates/nova-cli/tests/selfhost.rs:7168-7340` (`ci.yml`'s steps).
- **Job times,** `main`'s run of 2026-12-13: Test 725, 748 and 779 s
  (Linux, macOS, Windows); Selfhost's `selfhost.rs` 80.78, 61.82 and
  86.28 s against its lines of 80, 100 and 110 (ADR 0061 `:205`); MSRV
  46 s.

### 2.6 GitHub's settings, as far as read

Read-only reads of 2026-12-13: the repository is public; private
vulnerability reporting is **on**; Dependabot alerts are **off**
("Dependabot alerts are disabled for this repository."); `main` is not
protected and there are no rulesets; no security advisories;
`security_and_analysis` came back empty. Secret scanning, vulnerability
alerts, Actions' permissions and environments were refused by the
session's proxy or the integration: unknown.

### 2.7 `SECURITY.md`

76 lines: supported versions (`:3-15`), reporting (`:17-25`, through the
Security tab, which works now), what to expect (`:27-39`), disclosure
(`:41-51`), scope (`:53-68`), and **"Audits"** (`:70-76`): "No external
security audit has been done. Before `1.0.0` the repository adds its own
hardening: a threat model, inventories of `unsafe` code and of
dependencies, fuzzing, and a dependency check in CI. This page will say
when each is in place, and where an audit's report is, if one is done."

### 2.8 What earlier ADRs hand to 6.6

- **ADR 0062:** decision 7, hardening as the audit's in-repository gate
  (`:163-167`); decision 12, "the dependency check's tool in 6.6"
  (`:186-191`).
- **ADR 0063:** the playground's `unsafe` is all in `abi.rs`, "for 6.6's
  inventory" (`:143-145`); "6.6's threat model takes up the frame", what
  a `std/dom` program cannot do in it (`:936-949`); R6, the MSRV job's
  cache step (`:33-34`, §14).
- **ADR 0064:** R6 is 6.6's (`:36`, `:261-263`); "6.6 updates
  `SECURITY.md`'s 'Audits' as each part of the hardening lands, and
  fixes R6" (`:646-647`).
- **ADR 0065:** `jit.rs`'s `dlopen` and `dlsym`, "each commented, for
  6.6's inventory" (`:344-345`, `:528`).
- **ADR 0066:** "6.6 fuzzes regex through Nova programs
  (`docs/phase-6-plan.md:671-674`), the oracle's generator and its P1
  rule its starting point" (`:604-605`); the lines it cites now read
  `:754-758`.
- **ADR 0067:** "6.6's threat model gains the client and the lookup
  thread: the URL parser, the response parser and its walls, redirects
  across hosts, the deadline, and the thread's soundness argument (§5)"
  (`:854-856`).
- **ADR 0068:** the threat model gains "the handshake ..., the roots
  ..., the test variable ... and the link" (`:1175-1179`); "6.6's
  licence check meets CDLA-Permissive-2.0, its text already in the
  release archive (H28)" (`:1184-1185`).
- **The 6.5b spec:** "No licence check runs before 6.6's"
  (`docs/superpowers/specs/2026-12-11-phase-6-5b-https-for-the-http-client-design.md:906-907`).

## 3. The design

### 3.1 The three pages (K18, K11, K19)

Three Markdown pages in a new `docs/security/`, written for an auditor
who has the repository and nothing else, each opening with the commit
and date it describes. **The rule** (6.4's V2, 6.5b's §3.9 item 7): no
page claims more than the code does. Each defence a page names ends in
"Held by" and the test or file that holds it, as
`` `crates/nova-index/tests/pack.rs::a_symbolic_link_is_refused` `` or
`` `.github/workflows/ci.yml` ``, or is marked **unheld**, with why. A
test holds the citations themselves (§3.2's test file,
`the_security_pages_cite_what_exists`): every backticked `path::name`
names a file that exists and defines `fn name`, and every backticked
repository path with a known extension exists (R2).

**`docs/security/threat-model.md`** (about 400 to 600 lines):
1. **What it covers:** `nova` and its tools on a developer's machine;
   std and the runtime inside every program `nova` builds; the
   playground in a visitor's browser; the release and the install
   scripts; CI and GitHub. Out of scope, as `SECURITY.md:65-68` has it:
   programs written in Nova, the index's packages, N, and running a
   program's own code.
2. **What is protected, and from whom:** a developer's machine, from
   source and packages they did not write (a dependency, a cloned
   project, a file opened in an editor); a deployed program's process,
   from its network peers (a client of a `Server`, a server the client
   reaches, a peer that lies about TLS); a playground visitor's origin,
   from a program a shared link holds; what users install, from a
   compromised build, action or dependency; the maintainer's tokens.
3. **The surfaces,** one section each, in §2.1's order, with the plan's
   ten first named as the plan names them. Each section: what an
   attacker controls; the defences, each held; what is left, unheld or
   accepted, with the ADR that accepted it. Beyond §2.1, they take up
   what the ADRs hand on:
   - the client (ADR 0067 `:854-856`): the URL parser and what it
     refuses; the response parser and its walls (64 KiB, 100 headers,
     the body limit); redirects across hosts, with `authorization`,
     `cookie` and `host` dropped and `https` to `http` refused; the one
     deadline over every wait; the lookup thread and its soundness
     argument (ADR 0067 §5), at most 8 threads; held by the client's
     goldens and the runtime's unit tests, and from 6.6 by §3.7's two
     client targets;
   - TLS (ADR 0068 `:1175-1179`): `rustls` over the poller, a step's
     panic caught and made `Tls`; Mozilla's roots built in, stale in
     built programs; `NOVA_TEST_TLS_ROOTS`, loopback peers alone,
     outside the promise, "misusing it needs code already running on
     the machine"; the link, and what a program no longer carries;
   - the runtime's test-only variables (K20, K24), in the client's
     section: `NOVA_TEST_TLS_ROOTS` (above) and, from 6.6,
     `NOVA_TEST_LOOPBACK_ONLY` (§3.7): read by any program `nova` builds,
     at each lookup and at each address a connect tries; set, every
     lookup but `localhost`'s fails at once, no thread and no DNS (K20),
     and every connect to an address outside loopback, IPv4 or IPv6,
     numeric or looked up, fails before its socket is made, no system
     call and no packet (K24); it only takes lookups and connects away,
     never adds a peer, a root or an address, so whoever sets it can at
     most stop a program's lookups and connects, and setting a program's
     environment already needs code running on the machine; outside the
     promise (`docs/stability.md:77-78`), documented in `resolve.rs`'s
     module doc, ADR 0069 and this page alone, not in the docs that
     serve programs; held by its four unit tests in
     `crates/nova-runtime/src/resolve.rs` and
     `crates/nova-runtime/src/net.rs` (§5), and in a built program by
     the canary of the two fuzz programs that connect (§3.7);
   - the playground's frame (ADR 0063 `:936-949`): what a `std/dom`
     program cannot do in it, held by `tests/browser/playground.mjs`;
   - the runtime's `unsafe` and the JIT's `dlopen` (ADR 0063 `:143-145`,
     ADR 0065 `:528`): a pointer to `unsafe.md`;
   - `std/regex` (6.4): limits and linearity, held by the goldens and
     the oracle, and from 6.6 by §3.7's regex target;
   - the release (K6, §3.11): attestations, what they show and what
     they do not, and that none has run before the next real release
     (K22), their form alone held, by the workflows' test;
   - the dependencies: a pointer to `dependencies.md`, the dependency
     check and the advisory policy (K13, K14);
   - CI and GitHub (K7, K8, K17): permissions, pins, the settings the
     user sets after the merge, each named as unheld by any test.
4. **Where an auditor might start:** the runtime's `unsafe` and its
   `#[no_mangle]` surface; `std/http`'s parsers; the client; the
   package unpacker; the playground's frame; the release path.
5. **What is not done** (§10): no external audit (K19); no Miri or
   sanitizer run; no coverage-guided fuzzing (K3); no signing key; no
   SBOM.

**`docs/security/unsafe.md`** (§3.2): how the test counts; the table
outside tests, file by file, with a column saying what each file's
`unsafe` is for; the table of test code; the C file; each crate's lint
(§3.3); and the arguments, by area, each a pointer to its SAFETY
comments and ADR: the collector (ADRs 0009, 0010, 0020, 0024), the
executor and its futures (`task.rs`), the descriptor tables and the
poller (`fs.rs`, `net.rs`, `poll.rs`, ADR 0013), the exported
intrinsics and their no-panic scans (§2.1 item 3), the lookup thread
(ADR 0067 §5), TLS (ADR 0068 §1), `jit.rs`'s `dlsym` and `dlopen` (ADR
0065), the playground's `abi.rs` (ADR 0063), `nova-cli`'s `unsafe impl
Send for Compiled` (its comment, `crates/nova-cli/src/cmd/run.rs:137-146`)
and the JIT entry's `transmute`.

**`docs/security/dependencies.md`** (§3.4): the counts by where each
package goes; the licences by expression and `deny.toml`'s allow-list,
each exception with its reason; the duplicates (K16); the pins held by
MSRV 1.78; the yanked history (K4); the sources; the advisory policy
(K13, K14) and a table of the advisories met, each with whether it
reaches Nova, the decision and its date; the 231-row table; the 9 npm
packages the `.vsix` ships, and CI's three pinned npm tools; and how to
update the tables (§3.4).

### 3.2 The `unsafe` inventory and its test (K11)

**The table** is §2.2's, in `docs/security/unsafe.md` between two
marker lines, `<!-- inventory: unsafe outside tests -->` and `<!--
end -->`, one row per file with any count above zero, its columns
`file`, `block`, `fn`, `impl`, `fn type`, `trait`, `extern unsafe`,
`#[no_mangle]`, `extern {}`, `transmute`, `allow(unsafe_code)` and
`for`, the last prose the test ignores. A second table, `<!--
inventory: unsafe in tests -->`, one row per file with its `unsafe`
total (blocks and fns together), `extern {}` and `transmute` (R3: the
auditor reads production code by kind; a test's count by file alone
keeps test churn to one number). A third list, `<!-- inventory: native
sources -->`, names every file under `crates/` and `std/` whose name
ends `.c`, `.h`, `.cc`, `.cpp`, `.S`, `.s` or `.asm`: today
`crates/nova-runtime/src/gc_stack.c`.

**The test,** `every_unsafe_is_in_the_inventory`, in a new
`crates/nova-cli/tests/security.rs`, where the repository-wide tests
live (`release_manifests.rs`, `stability.rs`):
1. **Which files:** every `.rs` file under `crates/` and `std/`,
   walking the directories, skipping any directory named `target` or
   `node_modules`; files read at run time, never by `include_str!`, so
   `cargo package` and the package gate see nothing new.
2. **Blanking:** a scanner of about 150 lines, the research's method in
   Rust: line comments, nested block comments, string literals (plain,
   byte, raw with any number of `#`), byte and character literals (told
   from lifetimes by their closing quote) become spaces, newlines kept,
   so `unsafe` in prose, a doc comment or a string is not counted
   (`nova-ast`'s, `nova-lexer`'s and `nova-typeck`'s are of that kind).
3. **Test code:** a file under a crate's `tests/`, `benches/` or
   `examples/`; in `src/`, the item after `#[cfg(test)]` or `#[test]`,
   brace-matched over the blanked text; a file that a `#[cfg(test)] mod
   x;` names, as `x.rs` or `x/mod.rs` beside its parent.
4. **Kinds:** each `unsafe` keyword by what follows it: `{` a block;
   `fn` and a name, or `extern "abi" fn` and a name, an `unsafe fn`;
   `fn(` or `extern "abi" fn(`, a fn type; `impl`; `trait`; `extern ...
   {`, an `unsafe extern` block (Rust 1.82, so none can appear under
   MSRV 1.78, and the column guards that); anything else fails the test
   as a form it does not know. Also counted: `#[no_mangle]`,
   `extern {` and `extern "C" {` blocks, the word `transmute`, and
   `allow(unsafe_code)` in an attribute.
5. **What it compares:** its counts with the tables, file by file and
   kind by kind, both ways: a file with a count and no row, a row whose
   file has no count, a count that differs, or a native source missing
   from the list, or listed and gone. **How it fails:** one message
   listing every difference, `crates/nova-runtime/src/net.rs: block, the
   table says 49, the code has 50`, and the line numbers of every
   occurrence in a file that differs, ending "update
   docs/security/unsafe.md, with what the new `unsafe` is for".
6. **Its own check:** a unit of the scanner on fixed snippets (an
   `unsafe` in a comment, a doc comment, a string, a raw string with
   `#`s, a `'{'` char, a lifetime, a nested comment; each kind), so a
   scanner that miscounts fails before the inventory does.

The test reads the repository's files, never the network, and takes
well under a second (the research's script read every file in about a
second, in Python).

### 3.3 `#![forbid(unsafe_code)]` (K10)

- **Where:** `#![forbid(unsafe_code)]` at the root of each of §2.2's 20
  crates: `src/lib.rs` of `nova-ast`, `nova-bundler`,
  `nova-codegen-llvm`, `nova-codegen-wasm`, `nova-diagnostics`,
  `nova-doc`, `nova-driver`, `nova-fmt`, `nova-hir`, `nova-index`,
  `nova-lexer`, `nova-lsp`, `nova-mir`, `nova-parser`, `nova-pm`,
  `nova-resolver`, `nova-test` and `nova-typeck`; `src/main.rs` of
  `nova-bench-http`; `std/lib.rs` of `nova-std`; after each root's
  `//!` docs, before any item, with a one-line comment naming
  `docs/security/unsafe.md`, as the playground's `#![deny]` stands
  (`crates/nova-playground/src/lib.rs:15`). A root covers its crate's
  library or binary alone; a crate's `tests/`, benches and `build.rs`
  are roots of their own, and K10 leaves them, the inventory test
  catching any `unsafe` there.
- **`nova-lexer`:** `logos = { workspace = true, features =
  ["forbid_unsafe"] }` in `crates/nova-lexer/Cargo.toml:20`, so the
  derive writes checked reads (§2.2), and only the crate that needs it
  says so (R5); `logos` has no other user. The lock does not change
  (the feature turns on no optional dependency; Cargo.lock v3 records
  no features). **Its speed,** before and after, in the prototype (§6):
  `cargo bench -p nova-lexer` (criterion, `benches/lex.rs`, which lexes
  `nova-lexer`'s own source), and `nova parse --dump-tokens` over std's
  26 sources, median of interleaved runs; and `selfhost.rs`'s time,
  base and tip. **"A large slowdown"** (K10) is, by this spec's
  measure, more than 10% on the bench's median, or a Selfhost line
  crossed (R5): then the figures go to the user before the plan, with
  the choice of the feature and its cost, or `nova-lexer` left out of
  `forbid` with the reason in `unsafe.md`.
- **The four with `unsafe`:** `nova-runtime` keeps no lint (its
  `unsafe` is its purpose); `nova-playground` keeps `#![deny]` and
  `abi.rs`'s `#![allow]`, since an inner `allow` cannot loosen
  `forbid`; and, beyond K10, `nova-cli` and `nova-codegen-cranelift`
  gain `#![deny(unsafe_code)]` at their roots with `#[allow(unsafe_code)]`
  on their one item each (the `unsafe impl` at
  `crates/nova-cli/src/cmd/run.rs:146`; the function holding the
  `transmute` at `crates/nova-codegen-cranelift/src/lib.rs:62`), as
  the playground does (R4).
- **Held by** the compiler, and by `every_unsafe_is_in_the_inventory`,
  which also reads each crate root and checks its lint against
  `unsafe.md`'s table of crates: `forbid` for the 20, `deny` for the
  three, none for the runtime. Removing a `forbid` compiles; the test
  is what fails (§5's mutant).
- **Rust 1.78:** the attribute and the feature are old; the MSRV job
  checks the workspace under `-D warnings`. Whether `forbid` fires on
  the derive's output is unverified here: the prototype builds it
  first (§6 item 1).

### 3.4 The dependency inventory and its test (K11)

**The table,** in `docs/security/dependencies.md` between `<!--
inventory: crates -->` and `<!-- end -->`: one row per crates.io
package of `Cargo.lock`, 231, sorted by name and version, with columns
`crate`, `version`, `licence` (the manifest's expression, as written),
`where` (`nova`, `build`, `dev`, `other` or `none`, §2.3's categories,
which do not overlap), `runtime` and `playground` (`yes` where the
package is in the runtime archive or the playground's wasm, both inside
`nova`'s 125). A second table, `<!-- inventory: npm -->`, the 9
packages the `.vsix` ships, with version and licence. Summaries above
them, by category and by licence, written by the same script.

**The script,** `.github/scripts/inventory.sh` (R6), bash and cargo
alone, as the release's other scripts are: `cargo tree --locked -e
normal,no-proc-macro --target T -p nova-cli --prefix none -f '{p}|{l}'`
for the four release targets gives `nova`'s set; `-p nova-runtime` the
runtime's; `-p nova-playground --target wasm32-unknown-unknown` the
playground's; `-e normal,build` from `nova-cli`, less `nova`'s set, the
build-time set (proc macros, their dependencies and build scripts');
the workspace's other members and targets the rest; `cargo metadata
--locked --format-version 1` each package's licence and directory. It
writes the tables between their markers and `THIRD-PARTY-NOTICES`
(§3.5); with `--check` it writes both to a temporary directory and
fails on any difference from the committed files. It needs every
package downloaded (`cargo fetch --locked`), so a network or a full
cache: run by whoever changes the lock, and in CI (§3.8).

**The test,** `the_dependency_inventory_matches_the_lock`, in
`security.rs`, offline:
1. the table's `(crate, version)` pairs equal `Cargo.lock`'s crates.io
   packages, each once, and the lock names no source but crates.io and
   the workspace (`Cargo.lock` parsed with `toml_edit`, already
   `nova-cli`'s dependency, `release_manifests.rs:47`);
2. each row's licence, read as an SPDX expression (`/` as `OR`, as
   cargo-deny reads the old form leniently, unverified here), is
   satisfied by `deny.toml`'s allow-list, or by the row's crate's
   exception there; and every exception names a crate in the table with
   that licence, so a stale exception fails;
3. the npm table equals `tools/vscode-nova/package-lock.json`'s
   packages without `dev: true`, name, version and `license` (read with
   `serde_json`, already a dependency);
4. the summaries' counts equal the table's.
It cannot see where a package goes without `cargo tree`, which needs
every package's manifest; that half is the script's `--check`, in CI's
Dependencies job (§3.8), which has the network (R6). Failing messages
name each row added, gone or changed, and end "run
.github/scripts/inventory.sh".

### 3.5 `THIRD-PARTY-NOTICES` (K12)

- **Which crates:** the 125 linked into the release `nova` on any of
  the four targets, marked where they are also in the runtime archive
  (27), which every native program carries. Build-time, dev and other
  targets' packages are not distributed and are left out; the
  playground's wasm is not in the archive (it ships with the site, 6.8,
  whose spec takes it up). `webpki-roots`' agreement stays in
  `LICENSE-CDLA-PERMISSIVE-2.0` (H28) and is named, not repeated.
- **The file:** `THIRD-PARTY-NOTICES` at the repository's root, plain
  text: a header saying what it is, how it is made, and that Nova's own
  code is under `LICENSE-MIT` and `LICENSE-APACHE`; a list of the crates
  with version, licence expression, repository and "(runtime)" where it
  applies; then each distinct licence text once, headed by the crates
  it covers.
- **Which text,** for each crate (R7): under an `OR`, the first of MIT,
  Apache-2.0, then the others in the allow-list's order that the crate
  offers; under `AND`, each; with `WITH LLVM-exception`, the text that
  carries the exception. The text is the crate's own file, found in its
  directory (`cargo metadata`'s `manifest_path`) by a name beginning,
  case aside, `LICENSE`, `LICENCE`, `COPYING`, `NOTICE` or `UNLICENSE`,
  narrowed to the chosen licence by its name where a crate ships
  several (`LICENSE-MIT`, `LICENSE-APACHE`), and any `NOTICE` file
  always; the crate's `license-file` where it sets one (none does now).
  Identical texts, byte for byte after line ends are normalised, are
  written once. **Three crates ship no file** (§2.3): each takes the
  standard text as another crate in the set ships it, named ("no
  licence file in the package; the Apache-2.0 text as cranelift-codegen
  0.105.4 ships it"); a crate with neither fails the script, for a hand
  entry the user approves. Size: about 95 KB by this spec's estimate;
  the prototype gives the figure.
- **In the release:** `release.yml`'s pack step copies it with the
  four files it copies now (`:108`), and the comment above names this
  spec; `install_scripts.rs`'s `pack` copies it too, as it mirrors the
  step (`:154-166`); and the workflows' text test (§3.9) checks that
  the step's `cp` line names exactly the five files.
- **The test,** `every_crate_in_nova_is_in_the_notices`, in
  `security.rs`: the crates the notices list equal the dependency
  table's rows with `where` `nova`, versions included, and "(runtime)"
  marks exactly the rows with `runtime` `yes`; every licence text a
  crate's entry points to is present. Whether each text is the crate's
  own is the script's `--check`, in CI (§3.8).

### 3.6 `deny.toml` (K1, K13, K16)

At the repository's root, where `cargo-deny` looks by default, each
section with a comment naming ADR 0069 and its reason (R8). Written for
the version the workflows pin (§3.8); the keys below follow
`cargo-deny`'s schema as known from memory, which changed across
versions (the two `deny.toml` files on disk, in `untrusted-0.9.0` and
`regalloc2-0.9.3`, use an older one), so the prototype checks them
against the pinned version, which the main session installs there
(K21, §6 item 6), the pull request's first run again, and the plan
writes what it finds.

```toml
[graph]
# Every target and every feature: the lock's every package, as
# docs/security/dependencies.md lists them, whatever builds it.
all-features = true

[advisories]
# The RustSec database, fetched by the job that checks (K14).
db-urls = ["https://github.com/rustsec/advisory-db"]
# Each advisory fails until the user decides on it (K13).
yanked = "deny"
unmaintained = "all"
ignore = []

[licenses]
allow = [
    "MIT",
    "Apache-2.0",
    "Apache-2.0 WITH LLVM-exception",
    "ISC",
    "BSD-2-Clause",
    "BSD-3-Clause",
]
confidence-threshold = 0.93
exceptions = [
    { crate = "webpki-roots", allow = ["CDLA-Permissive-2.0"] },
    { crate = "unicode-ident", allow = ["Unicode-3.0"] },
]

[bans]
multiple-versions = "warn"
wildcards = "deny"
allow-wildcard-paths = true

[sources]
unknown-registry = "deny"
unknown-git = "deny"
allow-registry = ["https://github.com/rust-lang/crates.io-index"]
```

- **`[graph]`:** no `targets` list, so the check sees every target's
  packages, as the lock holds them; `all-features`, as the lock is
  resolved and CI's tests build (`ci.yml:78`).
- **`[licenses]`** (R8): the six permissive code licences that §2.3's
  crates need, allowed generally, since each crate's text reaches the
  notices (§3.5) whatever its licence; and two **exceptions**, each for
  one crate, so that a new crate under either fails the check:
  `CDLA-Permissive-2.0` for `webpki-roots`, a data agreement, not a code
  licence, whose text ships beside the data (H28, ADR 0068 `:1184-1185`);
  `Unicode-3.0` for `unicode-ident`, the licence of the Unicode tables
  it carries, a build-time dependency of the proc macros, never shipped.
  Expressions with `OR` pass when one branch is allowed, so
  `LGPL-2.1-or-later` (`r-efi`), `0BSD`, `Zlib`, `Unlicense` and the old
  `/` form need nothing (§2.3; unverified here for the pinned version).
  Every workspace member is `MIT OR Apache-2.0`, so none needs
  `private`.
- **`[bans]`:** duplicates warn (K16), the five of §2.3 printed on every
  run, none failing; `wildcards = "deny"` with `allow-wildcard-paths`
  for the 13 path-only dev-dependencies, which `cargo package` strips.
  If the pinned version still flags them, `wildcards = "warn"`, recorded
  (R8). No crate is banned.
- **`[sources]`:** crates.io alone; any other registry or a git source
  fails, which the lock has none of today.
- **`[advisories]`:** every kind fails (vulnerability, unsound,
  unmaintained, notice, yanked), so the first run brings each finding
  to the user (K13); an `ignore` entry is `{ id = "RUSTSEC-...", reason
  = "..." }`, its reason the user's decision, repeated with its date in
  `dependencies.md`'s table of advisories met. A finding fixed by an
  update is a lock change, the user's word (plan `:883-886`).

### 3.7 The fuzz targets (K3, K5, K9, K20, K24)

**One new test file,** `crates/nova-cli/tests/fuzz.rs`, its own test
binary, so libtest's "finished in" line for it in the Test job's log is
the time of all targets together, K5's measure (R10). It holds six
tests, each one target; libtest runs them on parallel threads. No new
crate: the generator is the differential's, taken by
`#[allow(dead_code)] #[path = "selfhost/fuzz.rs"] mod gen;` as
`selfhost.rs` takes it (`:147-152`); the child limit and its helper are
copied from `selfhost.rs` (`:210-260`); string literals are written by
a copy of the oracle's `nova_string` (`regex_oracle.rs:497-519`),
extended to escape every control character and the rest of what a Nova
literal cannot hold raw.

**Seeds** (R10): two per target, `0x0006_0006_5EED_0101` and `_0102`
for the first, `_0201` and `_0202` for the second, and so on, each
naming the same inputs on every system. `NOVA_FUZZ=TARGET:SEED:COUNT`
runs one target longer on another seed, locally, never in CI, as
`NOVA_SELFHOST_FUZZ` does (`selfhost.rs:133-134`): the plan's "fixed
seeds in CI and longer locally" (`docs/phase-6-plan.md:881-882`).

**What counts as a failure,** in every target:
1. **A panic:** in the in-process target, a Rust panic, caught by
   `std::panic::catch_unwind` around each input; in a program, a `nova:
   panic:` line on standard error, which a Nova panic prints before it
   aborts (`crates/nova-runtime/src/lib.rs:1008-1024`).
2. **A crash:** the program ends other than with status 0, or by a
   signal; for the in-process target, the test binary dying, which a
   stack overflow on its 64 MB thread would do.
3. **A hang past a bound:** in process, each input runs on a worker
   thread that the test waits for with a deadline (5 s an input,
   R10), and a late input fails naming itself, the thread left behind;
   a program is killed at the child limit (60 s, R10).
4. **A wrong verdict where an oracle exists** (below).
**Naming the input:** a program prints `<index> <verdict>` for each
input in order, so an abort is named by the index after the last line;
a failure names the target, the seed, the index and the input's first
300 characters, escaped, and writes the whole input to
`temp_dir()/nova-fuzz-<target>-<seed>-<index>.txt`, a fixed name, to
replay. The in-process target writes the index it is about to run to
`temp_dir()/nova-fuzz-front-end.current` before each, so even a crash
leaves the input's name.

**The targets** (K9). Counts are the prototype's to set (§6), toward
about 15 s for the binary on its machine, so that CI's slower systems
stay within about 30 s; the figures below are the starting points, from
the research's measurements (§2.4).
1. **`the_lexer_and_the_parser_survive_their_fuzz_inputs`**, in
   process: `nova_lexer::lex` and `nova_parser::parse` on a 64 MB
   thread, as `depth.rs` runs them. Inputs: `gen::soups` (2 × 3,000);
   `gen::mutate` over std's 26 sources, read from `std/*/lib.nova`
   (2 × 500); `gen::deep` for each of `gen::DEEP_KINDS` at 127, 128,
   129, 1,000 and 20,000 levels; `gen::edges()`; and a fixed hostile
   set, the research's: 50,000 unbalanced `(` and `{`, 5,000 `"${`,
   20,000 `/*`, sums and method chains of 20,000 terms, literal edges,
   and random bytes made text by `String::from_utf8_lossy` (the lexer
   takes `&str`; invalid UTF-8 is the driver's, refused before it).
   **Oracle:** the tokens end in one `Eof`; every token's and error's
   span lies within the source, the tokens' in order; a `deep` input
   gives P0002 once when deeper than `MAX_DEPTH` and never otherwise,
   as `depth.rs` holds for its own inputs.
2. **`std_json_survives_its_fuzz_inputs`**, one program: soups of JSON
   atoms; seed documents mutated; nesting of `[`, `{"a":` and the two
   mixed at 127 to 130, 500 and 5,000 levels, closed and unclosed;
   escapes, lone surrogates `\ud800` among them, `\u0000` and bad ones;
   numbers of 25 digits, `1e400`, `-0`, leading zeros, `.5`, `1.`,
   `+1`; raw control characters; non-ASCII; a byte order mark; trailing
   commas and content; duplicate keys (2 × 1,000). Each input: `match
   parse(s)`, and for `Ok(v)`, `t = stringify(v)`, then `parse(t)` and
   `stringify` again. **Oracle** (R12): the round trip gives `t` back;
   an `Err`'s `at` lies within the input's characters; an input nested
   past 128 levels is `Err`, and one within 128 that is otherwise valid
   is `Ok`, the nesting family knowing its depth. A round trip that
   differs (a number printed and read back otherwise, say) goes to the
   user with the inputs, as 6.4's P1 did.
3. **`std_regex_survives_its_fuzz_inputs`**, one program: the oracle's
   soup, its starting point as ADR 0066 asks (`:604-605`), with the
   research's hostile atoms: look-around, back-references, `{1001}`,
   `{99999999999999999999}`, groups nested to 300, `(?i)`, `\p{L}`,
   `[[:alpha:]]`, escapes; each pattern on texts ASCII and not, through
   `is_match`, `find_all`, `captures_all`, `replace_all` with a drawn
   replacement, and `split` (2 × 500). **Oracle:** where Nova accepts a
   pattern, the `regex` crate, `nova-cli`'s dev-dependency, accepts it
   too, Nova's syntax being a subset (`regex_oracle.rs:19-21`), and
   `is_match` agrees on the ASCII texts, where the classes and folding
   agree (6.4's R5); an `Err`'s `at` lies within the pattern. P1 does
   not arise: it is about where a match starts, and only `is_match` is
   compared.
4. **`std_http_parses_its_fuzz_request_heads`**, one program, each input
   embedded as `bytes_from_hex` of its bytes: seed heads mutated; soups
   of the protocol's atoms (CR and LF alone, tabs, NUL, `0x80`, `0xff`,
   `%zz`, `Content-Length` of `-1` and 25 digits, two of them,
   `Transfer-Encoding: chunked`, values of 9,000 bytes); 99, 100, 101 and
   1,000 headers; heads of 8,191, 8,192 and 8,193 bytes (2 × 1,000).
   Each through `parse_request_head(buf, Limits::default())` and again
   with `max_head_bytes` 1,024. **Oracle:** a head over 8,192 bytes or
   with more than 100 headers is never `Ok(Some)`; two different
   `Content-Length`s are never accepted; the stricter limits never
   accept what the default refuses.
5. **`the_client_reads_its_fuzz_response_heads`**, one program, over
   loopback alone: it binds `127.0.0.1:0` and spawns a server task that,
   for each input, accepts one connection, reads the request's head,
   writes the input's bytes and closes; the main task sends, for each,
   `ClientRequest::new(Get, url).timeout_ms(2000).max_redirects(0)
   .max_body_bytes(65536)` and prints `ok <status> <body length>` or
   `err <kind>`. Inputs: responses mutated from seeds (a
   `content-length` body, a chunked one, one read to the close, a 204, a
   304, a 301 whose `Location` names another host, by name); soups; 99
   to 101 and 1,000 headers; heads around 65,536 bytes; bad status
   lines, bare LF,
   folded headers, bad chunk sizes, a body shorter than its length
   (2 × 150). **Oracle:** a head over 64 KiB or with more than 100
   headers is never `ok`; a body cut short is never `ok`; a `Location`
   is never followed, the server counting one connection an input and
   printing the count last. `max_redirects(0)` returns a redirect as it
   is (`std/http/lib.nova:2785`), so no other host is ever asked for;
   and the program runs under the runtime's test variable too (below,
   R11), so a redirect followed by mistake could neither look up the
   name in its `Location` (K20) nor connect to an address outside
   loopback (K24).
6. **`the_client_reads_its_fuzz_urls`**, one program, its listener as in
   5 answering `200` with the request line's target as the body, run
   under the runtime's test variable (K20, K24, below). The Rust side
   holds a model of the URL grammar (the 6.5a spec's §3.3.1, as `url_of`
   implements it, `std/http/lib.nova:3291-3361`), about 60 lines,
   giving each input "refused" or its scheme, host (lowercased, as
   `url_of` gives it, `:3360`), port and target: the target's oracle,
   no longer its guard (R11, superseded by K20). Inputs:
   `http://127.0.0.1:PORT/path?q#f`, `http://example.com/a?b`,
   `http://192.0.2.7:81/` and `http://[2001:db8::7]/` mutated (the last
   two in the ranges kept for documentation, RFC 5737 and RFC 3849, so
   that not even a seed names a real host), and soups of URL atoms
   (`://`, `:`, `@`, `[`, `]`, `::1`, `%`, `?`, `#`, `.`, `-`, names in
   either case, `localhost`, spaces, tabs, controls, non-ASCII, ports 0,
   65535, 65536, 99999, empty and with leading zeros, `HTTPS`, `ftp`, an
   empty host) (2 × 500). **What is sent, and the oracle,** by what the
   model says of the input, its host read with its port by Rust's
   `SocketAddr` parser as `target_of` reads it
   (`crates/nova-runtime/src/resolve.rs:148-163`):
   - **refused:** sent as it is; the result is `InvalidUrl`, and
     nothing reaches the listener;
   - **accepted, its host a name** (not bracketed, and not read as an
     address) **other than `localhost`,** any scheme and port: sent as
     it is; the result is `Resolve` with exactly
     `cannot look up <the model's host>: ` and the lookup rule's words,
     at once, and nothing reaches the listener. The rule answers before
     any thread or DNS (below), so the host the client parsed is in the
     error, and a parser bug that names another host shows there, as
     K20 has it;
   - **accepted, its host an address outside loopback** (one
     `IpAddr::is_loopback` refuses: `0.0.0.0`, `::`,
     `::ffff:127.0.0.1` and every address off the machine), any scheme
     and port: sent as it is; the result is `Connect` with exactly
     `cannot connect to <the model's host, bracketed if IPv6>:<the
     model's port>: ` and the connect rule's words, at once, and nothing
     reaches the listener (K24). The rule answers before any socket
     (below), so the address and port the client parsed are in the
     error, and a parser bug that reads another address shows there, as
     a name does;
   - **accepted, `http`, its host `127.0.0.1`, its port `PORT`:** sent
     with the listener's port in its place; the listener gets the
     model's target;
   - **accepted otherwise** (`https` to a loopback address; a loopback
     address other than `127.0.0.1`, or with a port of its own;
     `localhost`; a bracketed host Rust does not read as an address,
     whose `invalid socket address` is `target_of`'s, not the parser's):
     dropped by the generator, never written into the program: an
     `https` handshake with the plain listener would wait out its 2 s,
     another port or address on the machine is not the test's, and
     `localhost`, which the variable lets through to the system, could
     reach `::1` first, a refused connect that costs about a second on
     Windows (from memory, unmeasured here).
   The listener counts its connections, and the program prints the
   count last, which equals the number of the fourth kind. **No address
   outside the machine** (K24): a numeric address needs no lookup, so
   the lookup rule (K20) does not cover it; the connect rule does, for
   every address a connect tries, numeric or looked up (below). So a
   client that accepts what the model refuses, or reads another host,
   address or port than the model, the failures the target exists to
   find, meets a name, which fails at once, an address outside
   loopback, which fails at once too, or an address on the machine,
   bounded by its 2 s and the child limit: no input reaches DNS or
   leaves the machine (plan `:879-882`). The case K20 left (§9 risk 8),
   a bug that takes part of `127.0.0.1` as the host, `27.0.0.1` or
   `7.0.0.1`, now fails at once with the connect rule's error, naming
   that address where the model expects the listener. **No address
   filter:** before K24 the generator was to drop every input, of this
   target and of target 5, holding an address outside the machine.
   Under the connect rule that filter is unneeded, and kept as a second
   guard it would hide those inputs from the oracle, so there is none:
   they are sent, and their errors are the oracle's, so the client's
   reading of addresses is checked as its reading of names is. What the
   filter would have guarded against, a rule that does not work, is
   held by the unit tests and, in a built program, by the canary
   (below), which runs before any input.

**The runtime's test variable** (K20, K24, R11),
`NOVA_TEST_LOOPBACK_ONLY`, named as `NOVA_TEST_TLS_ROOTS` is, has one
read and two rules:
- **The read:** one function in `crates/nova-runtime/src/resolve.rs`,
  `loopback_only()`, which both rules call: on when the variable is set
  and not empty (unset and empty alike are off, as
  `NOVA_TEST_TLS_ROOTS` reads its own, `tls.rs:467-480`); in this
  crate's tests a seam stands in for it on the thread, as
  `TEST_ROOTS_FOR_TEST` does (`tls.rs:408-425`). It is read at each
  lookup's start and at each address a connect tries, a
  `std::env::var_os` beside a thread start and `getaddrinfo`, or a
  socket and its `connect`.
- **The lookup rule** (K20): in `resolve.rs`, where names are looked
  up: `Entry::poll_lookup` (`:243-277`), before it starts a lookup
  thread (`start`, `:345`) or counts one against the cap (`:248`). When
  the variable is on and the host is not `localhost` (the whole name,
  ASCII case aside), the lookup fails at once, `LookupStep::Failed` with
  `NotFound`, `cannot look up <host>: NOVA_TEST_LOOPBACK_ONLY is set, so
  only localhost is looked up`, through `cannot_look_up` (`:296-303`):
  no thread, no `getaddrinfo`, no DNS. `std/http` reports it as
  `Resolve` with that message (`std/http/lib.nova:2814-2819`) and
  `std/net`'s `connect` as its failed lookup, since both connects go
  through `start_connect` (`crates/nova-runtime/src/net.rs:1088-1121`).
  `localhost` goes on to the system's lookup as before.
- **The connect rule** (K24): in `net.rs`'s `open_connect`
  (`:1227-1233`), as its first statement, before the tests'
  `CONNECT_PENDS_FOR_TEST` seam (`:1228-1231`) and `platform_connect`
  (`:732`, `:855`), whose `socket` call (`:741`, `:871`) makes the
  socket. `open_connect` is the one function that every address a
  connect tries passes through: a numeric address's one (`start_connect`
  makes it an `Entry::numeric`, `net.rs:1099-1100`,
  `resolve.rs:202-211`, with no lookup) and each a lookup gave
  (`connecting`'s loop, `net.rs:1177-1203`). It calls `resolve.rs`'s
  `may_connect_to(addr)`, beside `cannot_look_up`: when the variable is
  on and the address is not loopback by `IpAddr::is_loopback`
  (`127.0.0.0/8` and `::1`, so `0.0.0.0`, `::`, `::ffff:127.0.0.1` and
  every address off the machine are refused), that gives
  `PermissionDenied` with the fixed words `NOVA_TEST_LOOPBACK_ONLY is
  set, so only loopback addresses are connected to`, and `open_connect`
  returns it: no socket, no system call, no packet. `connecting` treats
  it as any address that failed: the next address a lookup gave, if
  any, else the connect fails with it at once (a numeric address on its
  first poll), no entry left, status `PERMISSION_DENIED` (`fail`,
  `crates/nova-runtime/src/fs.rs:404-417`). `std/net`'s `connect`
  returns an `IoError` of kind `PermissionDenied` with the words
  (`std/net/lib.nova:114-118`, `std/io/lib.nova:153-162`); `std/http`
  reports `Connect`, `cannot connect to <host>:<port>: ` and the words
  (`std/http/lib.nova:2823`), its address the one the client parsed. The
  words name no address, as a system's connect error names none, since
  `std/http` already puts it in front. Why `open_connect` and not
  `target_of`'s numeric branch: one check then covers both connects and
  every address, numeric or looked up, so a `localhost` that a hosts
  file maps off the machine is refused too; and before the tests' seam,
  a unit test can turn the rule off with no packet sent (§5).
  `PermissionDenied`, not `ConnectionRefused`, so that the rule's
  refusal never reads as a real one from a loopback port.
- **Panic-freedom:** the new code keeps to what
  `no_resolve_function_can_panic` (`resolve.rs:538-557`) and
  `no_net_intrinsic_can_panic` (`net.rs:4860`) allow, no `format!` or
  `unwrap()`; the connect rule's words are a constant.
- **What it promises:** nothing. Like every `NOVA_` variable that
  serves Nova's own tests (`docs/stability.md:77-78`), it may change or
  go without notice; `resolve.rs`'s module doc gains a section for it
  and its two rules, as `tls.rs`'s has for `NOVA_TEST_TLS_ROOTS`
  (`:91-108`), and `open_connect`'s doc comment points there; it is
  documented there, in ADR 0069 and in the threat model (§3.1) alone,
  not in the docs that serve programs, nor in `CHANGELOG.md`, which does
  not name `NOVA_TEST_TLS_ROOTS` either.
- **Who sets it:** `fuzz.rs`, on the `nova run` of each of its five
  programs (R11): the URL target needs it (K20, K24); the others need
  no lookup and no connect outside loopback, and with it the
  response-head target's `Location`s can be neither looked up nor
  connected to. Each program's first lines read it with
  `std/process`'s `env` and, if it is not set, print why and exit 2
  before any request, so a harness that forgot it fails with no lookup
  or connect made. **The canary:** the two that connect (targets 5 and
  6) then send one request before any input, to `http://0.0.0.0:<their
  listener's port>/`, and require `Connect` with exactly `cannot connect
  to 0.0.0.0:<port>: ` and the connect rule's words; anything else
  prints why and exits 2 before any input. It is the one check of the
  rule, and of the read both rules share, in a built program, whose
  runtime is built without the tests' seam. An unspecified address is
  not loopback, so the rule refuses it; were the rule broken, the
  connect would still stay on the machine: Linux and macOS take
  `0.0.0.0` as the machine itself, and Windows refuses it (from memory,
  unverified here; the prototype sees Linux's, §6 item 5). No other
  test or golden sets the variable; the client's goldens that name
  `localhost` (`tests/runtime/http_client_https.nova:66`) are as before.
- **Held by** four unit tests (§5): in `resolve.rs`'s `mod tests`, one
  through the seam for the lookup rule, one through the seam for
  `may_connect_to`, and one through the real environment, in a child
  run of the test binary, as `runtime_cache.rs`'s
  `unpack_as_a_child_process` (`crates/nova-driver/src/runtime_cache.rs:322-364`),
  for the name and the read, both rules; in `net.rs`'s, one through the
  seam and both connect futures, for where the connect rule sits. Every
  lookup in them is answered by the tests' resolver
  (`set_resolver_for_test`, `resolve.rs:437-444`), and every connect the
  rule should refuse is made under `CONNECT_PENDS_FOR_TEST`
  (`net.rs:997-1004`), so not even a broken switch sends a name to the
  system or a packet off the machine.

**What stays:** the differential's fuzzers in the Selfhost job,
unchanged; the regex oracle, unchanged; the three proptests, with their
seeds fixed by `ProptestConfig { rng_seed: RngSeed::Fixed(..), ..
ProptestConfig::default() }` (R13), so that every target CI runs is on
fixed seeds, as the gate asks (`docs/phase-6-plan.md:43-44`). The
programs run natively under `nova run` alone, not under Node (R14): the
oracle already runs `std/regex` on WASM, and the parsers under test in
items 4 to 6 are native.

### 3.8 The dependency check in CI (K1, K2, K14)

**The install** (K2, R9), the same steps in each job that checks:

```yaml
    env:
      CARGO_DENY_VERSION: "X.Y.Z"
    steps:
      - uses: actions/checkout@<commit> # <tag>
      - uses: actions/cache@<commit> # <tag>
        id: cargo-deny
        with:
          path: ~/.cargo-deny
          key: cargo-deny-${{ env.CARGO_DENY_VERSION }}-${{ runner.os }}-${{ runner.arch }}
      - name: Install cargo-deny ${{ env.CARGO_DENY_VERSION }}
        if: steps.cargo-deny.outputs.cache-hit != 'true'
        run: cargo install --locked --root ~/.cargo-deny cargo-deny@"$CARGO_DENY_VERSION"
      - run: echo "$HOME/.cargo-deny/bin" >> "$GITHUB_PATH"
```

`cargo install --locked` builds the pinned version from crates.io with
its own lock, on the stable toolchain `rust-toolchain.toml` selects and
the runner's rustup has, so no toolchain action runs, as
`publish-crates.yml:87-91` does; the cache holds the binary alone, keyed
by its version, so a new version is a new key and an old binary is never
reused (R9). **The version** is the newest on crates.io when the main
session first installs it (§4), its own minimum Rust within the
runner's stable, written as `CARGO_DENY_VERSION` in both workflows and
held equal by a test (§3.9). A first run builds it, minutes
(unverified here); later runs restore it.

**On every pull request and push to `main`:** a new job in `ci.yml`,
**Dependencies** ("Dependencies (licences, bans, sources)"), on
`ubuntu-latest`, after the install: `cargo deny --locked check licenses
bans sources` (the flag's place per the pinned version), then `cargo
fetch --locked` and `bash .github/scripts/inventory.sh --check` (§3.4,
§3.5). None of these reads the advisory database or the index's yank
flags, so nothing upstream can fail it: it changes only with the lock,
the manifests, `deny.toml` and the committed tables.

**Advisories,** in a new workflow, `.github/workflows/advisories.yml`
(K14, R9):

```yaml
on:
  schedule:
    - cron: "41 5 * * *"
  pull_request:
    paths: [Cargo.lock, deny.toml, .github/workflows/advisories.yml]
  workflow_dispatch:
  workflow_call:
permissions:
  contents: read
```

one job, **Advisories**, the install and `cargo deny --locked check
advisories`, which fetches the RustSec database each run. **In
`release.yml`:** a job `advisories` that calls it, `uses:
./.github/workflows/advisories.yml`, only on a `v*` tag (the `if` that
`publish` has, `:382`), with `permissions: contents: read`; `publish`
gains it in `needs`, so an advisory stops the publish (K14). On a pull
request `release.yml` does not run it: `release.yml` runs on pull
requests that touch `tools/vscode-nova/**` or `.github/scripts/**`
(`:15-27`), which a new advisory has nothing to do with.

**So no advisory fails an unrelated pull request:** `ci.yml` runs no
advisory check; `advisories.yml` runs on a pull request only when it
changes `Cargo.lock`, `deny.toml` or the workflow, which is when an
advisory concerns it; the daily run is on `main`, and its failure is
GitHub's notice to the maintainer (to whom GitHub sends it, unverified
here); a release waits for a clean check. The daily run's time, 05:41
UTC, is an arbitrary quiet minute (R9).

**When an advisory is found** (K13): the main session, or the
maintainer, reads it against Nova (whether the affected function is
reached, from `dependencies.md`'s `where` column and the code), and
brings it to the user with a recommendation: an update (a lock change)
or an `ignore` with a reason; each is the user's decision, recorded in
`deny.toml` and `dependencies.md`'s table. The first run is the
prototype's, by the main session against the database it clones (K21,
§6 item 6), its findings to the user before the plan; CI's first is
this pull request's, against the database of its day (§4).

### 3.9 `permissions:` (K8) and the workflows' test

- **Top level,** `permissions: contents: read`, with a comment, "Only a
  job that writes is given more", in `ci.yml` and `benchmarks.yml`
  (none now) and in the new `advisories.yml`; `release.yml`,
  `release-gate.yml` and `publish-crates.yml` have it already. Every
  scope not named is then none, so `Packages: read`, which the default
  token carries now (§2.5), goes; no job uses it.
- **Job level, only where a job writes:** `release.yml`'s `publish`,
  `contents: write`, as now; its new `attest`, `id-token: write` and
  `attestations: write` beside `contents: read` (K6, §3.11); its
  `advisories` caller, `contents: read`. Nothing else: caches and
  artifacts use the runner's own token, not `GITHUB_TOKEN`'s scopes
  (unverified here; the pull request's run shows it, every job reading
  only).
- **`benchmarks.yml` stays** (K8): it still catches a benchmark that
  stops compiling or running (its own comment).
- **The test,** `the_workflows_are_pinned_read_only_and_wired`, in
  `security.rs`, reading each file in `.github/workflows/` as text, by
  lines, as `release_manifests.rs:348-400` reads `release-gate.yml`
  (no YAML crate is in the lock): (1) a top-level `permissions:` whose
  only entry is `contents: read`; (2) a job-level `permissions:` only in
  the three jobs above, with exactly their entries; (3) every `uses:`
  either a local `./.github/workflows/*.yml` or
  `owner/repo@<40 lowercase hex> # <tag>` (§3.10); (4) the same
  `CARGO_DENY_VERSION` in `ci.yml` and `advisories.yml`; (5)
  `advisories.yml`'s triggers exactly as §3.8 has them, and no
  `advisories` check in `ci.yml`; (6) `publish`'s `needs` holding
  `prepare`, `advisories` and `attest`, and both new jobs' `if` the tag
  condition; (7) the pack step's `cp` naming `README.md`,
  `LICENSE-MIT`, `LICENSE-APACHE`, `LICENSE-CDLA-PERMISSIVE-2.0` and
  `THIRD-PARTY-NOTICES`; (8) no `rust-cache` in the MSRV job (K15). Its
  messages name the file, the line and the rule.

### 3.10 Actions pinned by commit (K7)

Every `uses:` names a full 40-character commit, its tag in a comment:
`uses: actions/checkout@<commit> # v4.x.y`. The list, as it stands and
as it will (R16):

| Action | Ref now | `ci` / `release` / `benchmarks` / `release-gate` / `publish-crates` | Commit CI resolved on `main`, 2026-12-13 |
|---|---|---|---|
| `actions/checkout` | `v4` | 10 / 4 / 1 / 2 / 1 | `11d5960a326750d5838078e36cf38b85af677262` |
| `actions/setup-node` | `v4` | 4 / 1 / 0 / 0 / 0 | `49933ea5288caeca8642d1e84afbd3f7d6820020` |
| `actions/upload-artifact` | `v4` | 2 / 4 / 0 / 0 / 0 | `ea165f8d65b6e75b540449e92b4886f43607fa02` |
| `actions/download-artifact` | `v4` | 0 / 2 / 0 / 0 / 0 | not read |
| `dtolnay/rust-toolchain` | `stable`, a branch | 9 / 2 / 1 / 1 / 0 | `e3de266d830a87de7ef0d2a8fd0427848d6e58f1` |
| `dtolnay/rust-toolchain` | `1.78`, a branch | 1 / 0 / 0 / 0 / 0 | `0e59212cf88c6551a3acd6a78030b7a19ff88cb8` |
| `Swatinem/rust-cache` | `v2` | 9 / 2 / 1 / 0 / 0 | `d1527c8f67ef9af357290475d4af4b0fab8f12e0` |

57 today; the MSRV job's `rust-cache` goes (K15); new: `actions/cache`
twice (the Dependencies and Advisories jobs), `actions/checkout` twice
(the same), `actions/download-artifact` and
`actions/attest-build-provenance` once each (`attest`), so 62 pinned,
and the one local call of `advisories.yml`, which names a file of the
same commit and cannot take a hash.

- **The majors stay** (R16): the pins are of the commits the current
  refs name, so behaviour does not change with them; moving off the
  Node 20 majors that every job warns about is a change of its own,
  outside 6.6 (§10).
- **`dtolnay/rust-toolchain`:** its refs are branches whose action
  carries the toolchain as an input's default (from memory, unverified
  here); pinned, each use also says `toolchain: stable` or `toolchain:
  "1.78"`, so the pin does not depend on that default, and the comment
  names the branch and the day read (`# stable, read 2026-12-..`). The
  MSRV job's guard step (`ci.yml:497-508`) fails loudly on a wrong
  compiler.
- **How the commits are found** (network, §4): for each tag, `gh api
  repos/<owner>/<repo>/git/ref/tags/<tag>`, and for an annotated tag
  its object, `git/tags/<sha>`, to the commit; the release tag on the
  same commit, from `repos/<owner>/<repo>/tags`, for the comment; for
  `dtolnay/rust-toolchain`, `git/ref/heads/stable` and `heads/1.78`;
  each of the six above checked against the commit the research read
  from CI's logs; for the two new actions, the latest release of the
  current major. By the main session alone, read-only GETs, logged, in
  the prototype, so that the plan carries every commit (K21, §4); then
  CI proves them, since a commit GitHub cannot resolve fails the job at
  set-up.
- **Held by** `the_workflows_are_pinned_read_only_and_wired` (§3.9's
  rule 3). Later updates are by hand, each a pull request (§10 for
  Dependabot's).

### 3.11 Attestations (K6)

A new job in `release.yml`, after `prepare`, on a `v*` tag alone:

```yaml
  attest:
    name: Attest the release's assets
    needs: prepare
    if: github.event_name == 'push' && startsWith(github.ref, 'refs/tags/v')
    runs-on: ubuntu-latest
    permissions:
      contents: read
      id-token: write
      attestations: write
    steps:
      - uses: actions/download-artifact@<commit> # <tag>
        with:
          name: release
          path: release
      - uses: actions/attest-build-provenance@<commit> # <tag>
        with:
          subject-path: release/dist/*
```

and `publish` waits for it (`needs: [prepare, advisories, attest]`).
- **What is attested:** every file the release publishes: the four
  archives, the `.vsix`, std's docs, `install.sh`, `install.ps1` and
  `SHA256SUMS`, each by its SHA-256, in one build-provenance statement
  signed by a short-lived certificate bound to the run's identity (this
  repository, `release.yml`, the tag, the commit), with no key to keep
  (K6); how GitHub signs and stores it is from memory, unverified here.
- **What it shows, and what not:** that this repository's `release.yml`
  at that tag made the file; not that the code is sound, and nothing
  for a `nova` built by `cargo install` from crates.io. `SHA256SUMS` is
  attested too, so a user who checks it can trust every line in it,
  which is what the install scripts check the archive against.
- **How a user verifies:** `gh attestation verify <file> --repo
  Sakeerin/nova` (flags from memory, unverified here; the runbook's
  first use confirms them), written in `SECURITY.md` (§3.13) and run on
  every asset by `docs/releasing.md`'s release check (§3.13). The
  install scripts do not change: they would need `gh` (R17).
- **Only the job that attests** holds `id-token: write` and
  `attestations: write` (K6); `publish` keeps `contents: write` alone.
- **When it first runs** (K22): at the next real release, whose tag the
  user makes as the runbook has it; no tag is made for it now, and no
  pre-release. Nothing on a pull request attests, so a pull request's
  build never gets a statement a user could mistake for a release's.
  **What this pull request checks is the workflow's form alone:** the
  workflows' test (§3.9: the job's permissions, its pinned actions, its
  tag condition, `publish`'s `needs`), and GitHub's reading of
  `release.yml` when the Release workflow runs on this pull request,
  `attest` skipped as a tag-only job (§4). ADR 0069 says the
  attestations have not run (§8). `docs/releasing.md` gains the check,
  and the next real release, which runs it, is their proof; an
  `attest` job that fails there stops that release before `publish`,
  which needs it (§9).

### 3.12 The MSRV job's cache (K15) and the yanked packages (K4)

**The MSRV job** loses `- uses: Swatinem/rust-cache@v2` (`ci.yml:488`)
and gains a comment saying why: the post step runs `cargo metadata`
under 1.78, which cannot parse `assert_cmd` 2.2.1's or `wit-bindgen`
0.57.1's `edition2024` manifests, and saves a cache that starts every
run cold (ADR 0063 §14, R6; ADR 0064 `:646-647`). The job then
compiles the workspace's check from nothing each run: 46 s now, a
minute or two more expected, measured on the pull request (§4).
`RUSTUP_TOOLCHAIN` stays job-wide; nothing else in the job changes.

**The yanked packages** (K4, R19): after the manifests and before the
inventory, the main session runs

```sh
cargo update -p serde --precise 1.0.230
cargo update -p pin-project-lite --precise 0.2.19
```

`serde` 1.0.230 asks `serde_core` `=1.0.230`, which asks `serde_derive`
`=1.0.230`, so the first command moves all three. **The expected
diff,** eight lines, from the index cache's entries:

| Package | Version | Checksum |
|---|---|---|
| `pin-project-lite` | 0.2.17 → 0.2.19 | `a89322df…` → `f120c8d5021b34abd2f2ffd7ee96687cbcd6c54a3e68d86b6169f4a5cd480ffe` |
| `serde` | 1.0.229 → 1.0.230 | `4148590a…` → `8437a8b4601ee770ce0c773480d21c760ee62f8fd64acfa662c4ab70a984f7a9` |
| `serde_core` | 1.0.229 → 1.0.230 | `67dca2c9…` → `10d1b8f4d9b0d838d1d99669695e4f1624eee663c864b8082bf19e9ee97d9d28` |
| `serde_derive` | 1.0.229 → 1.0.230 | `e7a5d712…` → `b0ae7ca74a3d1f19b1f0505dd53c9be96d8f4b54175516764124da7422cfb85e` |

No dependency list changes (the new versions ask what the old asked,
`syn` `^3` for `serde_derive`); 255 packages still; `version = 3`.
**MSRV 1.78:** `serde` and `serde_core` 1.0.230 declare 1.71 (1.0.229
declared 1.56), `serde_derive` 1.71 as before, `pin-project-lite`
0.2.19 1.37; the MSRV job checks it. **The network step** (K21, §4),
the main session's alone and logged, in the prototype (§6 item 3) and
again at the lock's commit (§7 item 3): the
two commands fetch the index and the crates; cargo refuses a yanked
version given to `--precise` (from memory, unverified here), and the
main session reads the four packages' index entries (`yanked` and
`rust_version`) the day it runs them. If either target is yanked by
then, the main session stops and brings the versions that are not to
the user, since K4 named these. CI's
advisory run on this pull request (`yanked = "deny"`) confirms that no
yanked version is left. The Release workflow runs (§4).

### 3.13 `SECURITY.md` and the other docs (K19)

- **`SECURITY.md`'s "Audits"** (`:70-76`) becomes, in substance: no
  external security audit has been done, and none is booked; before
  `1.0.0` the repository has its own hardening (ADR 0069), each part
  named with its page: the threat model; the inventories of `unsafe`
  code and of dependencies, each held by a test; fuzz targets on fixed
  seeds in every CI run (the lexer, the parser, `std/json`,
  `std/regex`, `std/http`'s request parser and its client's URL and
  response-head parsers); the dependency check (licences, sources and
  duplicate versions on every pull request; RustSec advisories daily,
  on a change to `Cargo.lock` and before each release, which it gates);
  `THIRD-PARTY-NOTICES` in each archive; attestations; actions pinned
  and a read-only token. "These pages are written for an auditor; if an
  audit is done, this page will link its report and say what was done
  about each finding." (K19, R20.)
- **A new section, "Verifying a release",** before "Audits": the
  command of §3.11, and that `SHA256SUMS`, attested, covers the archives
  the install scripts check; attestations begin with the first release
  made after 6.6, and earlier releases have none (K22). **"Scope"**
  (`:59-60`): "which shows it is intact, not who made it" gains "; its
  attestation shows who did".
- **`README.md`:** after the install commands (`:26-37`), one sentence
  pointing to "Verifying a release".
- **`docs/releasing.md`:** the release check (`:233-257`) gains `gh
  attestation verify` for each asset, and "Advisories" and "Attest the
  release's assets" among the jobs the tag starts (`:225-230`); its
  first use, at the next real release, is the attestations' first run
  and their proof (K22).
- **`CONTRIBUTING.md`:** under "Pull Requests" (`:94-99`), two items: an
  `unsafe` added or removed updates `docs/security/unsafe.md`; a change
  to `Cargo.lock` runs `.github/scripts/inventory.sh`, and a licence or
  source the check refuses is the user's to allow.
- **`docs/stability.md`: no change.** Nothing promised changes; the
  snapshots stay, and the pull request's diff holds no `.snap` file.

### 3.14 GitHub's settings, after the merge (K17)

Not in the pull request: GitHub's settings are the user's (plan
`:909-910`). Once 6.6 is merged, the main session gives the user this
checklist (R24), and a later change's records note what was set:
1. **Dependabot alerts** on (off now, §2.6); security updates are the
   user's choice, each one a pull request that changes the lock.
2. **`main` protected** by a ruleset or branch protection: no force
   push, no deletion; required checks: `ci.yml`'s jobs and the new
   Dependencies job, by the names GitHub shows (`Test (ubuntu-24.04)`
   and the rest); not Advisories or Release, which run only on some
   paths and would block every other pull request waiting for them.
   Whether a branch must be up to date first is the user's.
3. **Secret scanning and push protection** on (unknown now). The keys
   under `tests/tls/` are public by design (6.5b's H21); an alert on
   them is closed as used in tests (6.5b's risk 6).
4. **Actions:** the default token "read repository contents" (read-only
   by inference now), and Actions not allowed to approve pull requests.
5. **Private vulnerability reporting** stays on (on now).

### 3.15 Departures, in one place

Each is recorded in ADR 0069 (§8):
1. **Size** (K23): about 3,500 to 5,000 lines with the documents (§7),
   `THIRD-PARTY-NOTICES` aside, in one pull request as the plan has it,
   against the plan's "about 1,000 to 2,000 lines of tests and CI, with
   the documents" (`docs/phase-6-plan.md:768-769`): K9 adds two targets
   the plan did not list, K11 makes the inventories tables a test reads,
   K12 adds the notices and their script, K6 a job, and K20 and K24 a
   runtime variable and its tests. The user accepted one pull request
   of that size (K23); ADR 0069 records it as a departure.
2. **The plan's "fed random input"** (`:754-757`): each target's inputs
   are embedded in one generated program, compiled once (K9), as the
   regex oracle does, not read at run time.
3. **The client's URL and response-head parsers** join the plan's
   targets (K9; ADR 0067 `:854-856`), the URL target under the
   runtime's test variable (K20, K24, §3.7).
4. **No type-checker target,** which `nova-spec/50-TESTING.md` §1.7
   lists (`:80`): the differential's `type_mutate`, `body_mutate` and
   `mir_mutate` already feed S0's checker on fixed seeds in the
   Selfhost job.
5. **`nova-cli` and `nova-codegen-cranelift` under `#![deny]`** (R4),
   beyond K10's `forbid` for the crates without `unsafe`.
6. **The proptests' seeds fixed** (R13), random since they were
   written.
7. **Two new actions, both GitHub's,** `actions/cache` (K2) and
   `actions/attest-build-provenance` (K6), beside the one new tool.
8. **The advisory check in `release.yml` on a tag alone** (§3.8), not
   on the pull requests that run that workflow.
9. **The notices cover `nova` and the runtime,** not the playground's
   wasm, which ships with the site in 6.8, nor the `.vsix`'s npm
   packages (§10).
10. **ADR 0066's citation** of `docs/phase-6-plan.md:671-674` for 6.6's
    fuzzing now reads `:754-758` (a dated note, §8).
11. **A change to the runtime, test-only** (K20, K24): the plan's 6.6
    names tests, documents and CI, no runtime code; `resolve.rs` and
    `net.rs` gain `NOVA_TEST_LOOPBACK_ONLY`, its lookup rule and its
    connect rule, and its four unit tests (§3.7). Unset, nothing a
    program does changes; it is not promised.
12. **The attestations merged unrun** (K22): the other new jobs are
    seen on this pull request, `release.yml`'s `advisories` through the
    workflow it calls; `attest` is checked for its form alone, its first
    run the next real release's, and ADR 0069 says so (§3.11).

## 4. CI

**What runs on this pull request:** `ci.yml`, with its new Dependencies
job; `advisories.yml`, whose paths the pull request changes
(`Cargo.lock`, `deny.toml` and the file itself), its first run; and the
Release workflow, since `release.yml`, `Cargo.lock` and
`.github/scripts/**` change (`release.yml:15-27`), every job but those
that run on a tag alone (`advisories`, `attest`, `publish`).

**Each job's expected result:**
- **Test** (three systems, `ci.yml:24-163`): green, with the new
  `security.rs` tests, the six targets of `fuzz.rs`, its five programs
  under the runtime's test variable, and the runtime's four new unit
  tests in `resolve.rs` and `net.rs` (K20, K24); the proptests on fixed
  seeds. The `fuzz.rs` binary's "finished in" line at about 30 s or
  less on each system (K5); the
  job's 725 to 779 s grow by about that. Above 30 s anywhere, the counts
  are cut in the review's fixes and the user told.
- **Selfhost** (three systems): no input of its own changes; S0's lexer
  reads with checks (K10), so `selfhost.rs`'s time may move. The lines
  are 80, 100 and 110 s, Linux's already 80.78 s on `main` (§2.5); the
  prototype measures base and tip (§6), and a line crossed on the pull
  request goes to the user with the figures, as in 6.5a and 6.5b.
- **Clippy** (three systems): the two new test files and the attributes,
  under `-D warnings`; the `#[path]` module carries
  `#[allow(dead_code)]`.
- **MSRV:** no rust-cache step, so no post-step error in its log, and a
  cold check each run, a minute or two longer than its 46 s
  (unmeasured); the 20 `forbid`s, the two `deny`s, `logos`'s feature
  and `serde` 1.0.230 under 1.78 with `-D warnings`.
- **Installed** and **Packaged nova** (three systems): the nested
  runtime build with `pin-project-lite` 0.2.19 and `serde` 1.0.230; the
  package gate's lock comparison holds, the packaged locks following the
  workspace's.
- **Playground:** its compiler takes `nova-lexer` with checked reads;
  its size, a little larger or not, measured in the prototype.
- **Browser, Rustfmt, VS Code extension:** as before.
- **Dependencies** (new): the first run builds `cargo-deny` (minutes,
  unmeasured) and caches it; `check licenses bans sources` passes with
  §3.6's file, five duplicates warned; the inventory's `--check` passes.
- **Advisories** (new): its first run on GitHub reads the database of
  its day against the lock. The prototype's local run (K21) has brought
  each finding of its own day to the user (K13), so this run's result
  is expected to be those decisions applied; a finding new since then
  goes to the user too, and this pull request is not merged until each
  is decided, as an update or an `ignore` with a reason. No yanked
  version is left (K4).
- **Release:** the four builds with the moved lock; each archive with
  `THIRD-PARTY-NOTICES`; the smoke tests on three; `install.ps1` and
  `install.sh` against the archives; the `.vsix` and std's docs;
  `prepare`. Expected green. `advisories`, `attest` and `publish` are
  skipped, as on every pull request; GitHub's reading of the file on
  this run and the workflows' test are all that check `attest` before
  the next real release (K22, §3.11).

**What needs the network, and who does it** (K21). Outside CI, four
steps, the main session's alone, never a helper's or an executor's;
each logged in the main session's record the day it runs, with the
command, its exit status and what it fetched. No other step of the
prototype, the plan or its tasks uses the network:
1. **`cargo-deny`'s install** (K1, K2), in the prototype (§6 item 6):
   `cargo install --locked` into a temporary root, the command CI runs
   (§3.8). Run without a version, it installs the newest on crates.io
   and names it; that version becomes CI's `CARGO_DENY_VERSION` (R9),
   so the version run here is the one CI pins, its minimum Rust read
   against the runner's stable. `check licenses bans sources` then
   runs offline on the local registry, which holds every package (the
   research's `cargo metadata --offline` read all 255).
2. **The RustSec advisory database** (K13), in the prototype: a clone
   from GitHub into a temporary directory, for `check advisories`
   against the lock (the flags that point it at a local copy per the
   pinned version, unverified here); its commit logged and named in ADR
   0069; each finding to the user before the plan (K13).
3. **The yanked packages' update** (K4): the two `cargo update
   --precise` commands against crates.io, and the four index entries
   read (§3.12), in the prototype (§6 item 3) and again at the lock's
   commit (§7 item 3), the day that commit is made.
4. **The actions' commits** (K7): `gh api` REST GETs, read-only
   (§3.10), in the prototype (§6 item 8), each of the six read from
   CI's logs checked; the plan carries every commit.

**CI does the rest:** the Dependencies job builds `cargo-deny` on a
cache miss and fetches the crates for the inventory's `--check`; every
Advisories run fetches the database itself, daily, on this pull
request and in `release.yml` on a tag (K14), and so confirms that no
yanked version is left (K4); GitHub resolves each pinned commit at a
job's set-up, which proves it (K7); and the attestations first run at
the next real release (K22). No test reaches the network (§5).

**The Selfhost lines and the Test job's time** (K5): the targets' time
is libtest's "finished in" line for `fuzz.rs` in each Test job's log,
read on this pull request and recorded in ADR 0069 with the
prototype's local figure; the Selfhost lines as above.

**macOS and Windows:** the two client targets' loopback exchanges and
`nova run`'s cost per program on Windows are first measured by this pull
request's CI; the runtime's test variable acts before any system call,
a lookup's or a connect's, the same on all three, so the canary's
result is the same on each; only a broken connect rule would differ by
system there (§3.7); the scanner and the inventory tests read files
with `\r\n` on a Windows checkout and normalise them, as `fuzz.rs`'s
`mutate` does.

## 5. Testing

Test first: each test seen to fail before its code; where it cannot fail
first, a mutant shows its red, or the plan says that none does (6.5a's
amendment item 55). **No test touches the internet:** the inventory and
workflow tests read files; the fuzz programs listen and connect on
`127.0.0.1` alone, under the runtime's test variable, so that every
lookup but `localhost`'s fails at once with no DNS (K20) and every
connect to an address outside loopback fails before its socket (K24),
the two that connect checking the connect rule by their canary before
any input (§3.7); the variable's own tests answer every lookup with the
tests' resolver and make every connect the rule should refuse under the
tests' seam, so that none sends a packet off the machine. Fixed temporary
names (`nova-fuzz-<target>-<seed>`, its `-home` beside it for a fresh
`NOVA_HOME`, as `regex_oracle.rs:735-764` does); `NO_COLOR` and
`RUST_BACKTRACE=0` for every `nova` run; standard output's CR LF
normalised; wide bounds (a target's child limit 60 s against its
seconds).

**New tests, and their reds** (R26):
1. `crates/nova-cli/tests/security.rs`:
   - the scanner's units, on fixed snippets (§3.2 item 6): red before
     the scanner;
   - `every_unsafe_is_in_the_inventory`: red before `unsafe.md` exists
     (no table), then green with §2.2's table; its crate-lint part red
     until the 20 `forbid`s and two `deny`s are in;
   - `the_dependency_inventory_matches_the_lock`: red before
     `dependencies.md`, and before `deny.toml` (no allow-list);
   - `every_crate_in_nova_is_in_the_notices`: red before
     `THIRD-PARTY-NOTICES`;
   - `the_workflows_are_pinned_read_only_and_wired`: red on today's
     workflows, rule by rule (no top-level `permissions:` in `ci.yml`;
     57 refs by tag or branch; no `advisories.yml`; MSRV's rust-cache);
   - `the_security_pages_cite_what_exists`: red before the pages.
2. `crates/nova-cli/tests/fuzz.rs`, the six targets: green on today's
   std (the research's runs found nothing), so each shows its red by a
   mutant; the canary of targets 5 and 6 (§3.7): red against a runtime
   without the connect rule (a mutant, below), each program stopping
   before any input.
3. The test variable (K20, K24, §3.7), in
   `crates/nova-runtime/src/resolve.rs` and
   `crates/nova-runtime/src/net.rs`, with every lookup answered by the
   tests' resolver and every connect the rule should refuse made under
   `CONNECT_PENDS_FOR_TEST`:
   - `only_localhost_is_looked_up_under_the_test_variable`
     (`resolve.rs`), through the seam: on, `example.com`, `localhost.`,
     `localhost.example`, `xlocalhost` and `LOCALHOST.example` each fail
     at the first poll, `NotFound` with exactly `cannot look up <host>: `
     and the lookup rule's words, no thread started
     (`started_for_test`); on, `localhost` and `LocalHost` start their
     thread; off, `example.com` starts its thread. Red before the
     switch: a thread starts for `example.com`;
   - `only_loopback_addresses_may_be_connected_to_under_the_test_variable`
     (`resolve.rs`), through the seam, on `may_connect_to` alone, which
     makes no socket: on, `192.0.2.1:80`, `0.0.0.0:80`,
     `[2001:db8::1]:80`, `[::]:80` and `[::ffff:127.0.0.1]:80` each
     refused, `PermissionDenied` with exactly the connect rule's words;
     `127.0.0.1:80`, `127.1.2.3:80` and `[::1]:80` allowed; off, every
     one allowed. Red before the rule: `192.0.2.1:80` allowed;
   - `a_connect_outside_loopback_is_refused_before_any_socket`
     (`net.rs`), through the seam: on, `192.0.2.1:80` and
     `[2001:db8::1]:80`, through both connect futures, each finished at
     the first poll (`poll_by_hand_for_test`, `:4447`); and
     `localhost:80`, with the tests' resolver answering `192.0.2.1:80`
     (an address a lookup gave, the name written `localhost` as the
     module's other tests write it, `net.rs:4416-4420`), through the
     deadline's future with 2 s, driven to its end once the answer is
     taken (`outcome_for_test`, `:4457`); each with status
     `PERMISSION_DENIED` and the words stashed, the socket table
     unchanged (`sockets_for_test`, `:4426`), no entry left
     (`entries_for_test`); on, a listener's `127.0.0.1` port connected.
     The refused ones run with `CONNECT_PENDS_FOR_TEST` on, so a check
     that is missing, or placed after the seam, gives the seam's local
     socket and a pending connect, never a packet. Red before the check:
     the numeric ones pending after their first poll, one socket more
     each, and the looked-up one `TimedOut` at its 2 s;
   - `the_test_variable_is_read_from_the_environment` (`resolve.rs`),
     which runs the test binary again on its child test,
     `the_test_variable_as_a_child_process`, with the variable set to
     `1`; the child does nothing unless it is set, as
     `unpack_as_a_child_process` does, and when set, with no seam, polls
     a lookup of `example.com` and expects the lookup rule's error and
     no thread, and asks `may_connect_to` for `192.0.2.1:80` and expects
     the connect rule's error. Red before the read: the child's lookup
     reaches the tests' resolver, whose answer the test does not expect,
     and the address is allowed.
4. The three proptests on fixed seeds: a configuration change; no red
   (as the plan says of each such step).

**Mutants,** once in the prototype, recorded in ADR 0069, each caught by
the test named:
- an `unsafe {}` block added to `crates/nova-runtime/src/time.rs`; an
  `unsafe fn` to `nova-hir` (with its `forbid` removed so it compiles);
  an `extern "C" {}` block, a `transmute`, a `#[no_mangle]` added to the
  runtime; a `.c` file added; a row of `unsafe.md` deleted
  (`every_unsafe_is_in_the_inventory`);
- an `unsafe` written in a comment, a doc comment, a string and a raw
  string: counted by none (the scanner's units; the inventory unchanged);
- `#![forbid(unsafe_code)]` removed from `nova-parser`, and turned into
  `#![deny]` in `nova-lsp` (the crate-lint part); `logos`'s feature
  removed (the build fails under `forbid`, unverified here: §6);
- a licence outside the list in a row (`GPL-3.0-only`); an exception
  for a crate not in the table; a row's version changed; a row
  removed; an npm package's version changed
  (`the_dependency_inventory_matches_the_lock`);
- a crate removed from the notices, and a "(runtime)" mark removed
  (`every_crate_in_nova_is_in_the_notices`); the script's `--check`
  against a notices file with one text altered (the Dependencies job's
  step, run locally);
- `contents: write` at `ci.yml`'s top; `id-token: write` on `publish`;
  one `@v4` restored; a SHA cut to 39 characters; `attest` taken out of
  `publish`'s `needs`; `advisories` added to `ci.yml`'s check; two
  `CARGO_DENY_VERSION`s; rust-cache back in MSRV; `THIRD-PARTY-NOTICES`
  dropped from the pack step
  (`the_workflows_are_pinned_read_only_and_wired`);
- a cited test renamed in `crates/nova-index/tests/pack.rs`; a cited file
  moved (`the_security_pages_cite_what_exists`);
- `panic!` planted in the parser on a rare token pair the soups reach;
  `MAX_DEPTH` raised to 129 in `nova-parser` (the front-end target, by
  catch and by the depth oracle);
- `std/json`'s `MAX_DEPTH` raised to 1,000; `stringify` dropping an
  object's last key; a loop that never ends on a rare character (the
  JSON target: the depth oracle, the round trip, the child limit naming
  the last index);
- an `.unwrap()` on a rare path in `std/regex`'s compiler (the regex
  target: `nova: panic:` and the index); Nova reading `\1` as a literal
  `1`, a back-reference the crate refuses (the subset oracle);
- `MAX_HEADER_COUNT` raised to 1,000 in the runtime (the request-head
  target and the response-head target's oracle);
- `RESPONSE_MAX_HEAD_BYTES` raised; a redirect followed when
  `max_redirects` is 0 (the response-head target: its oracle and the
  server's count);
- `url_of`'s check of a port below 1 removed, so
  `http://127.0.0.1:0/` is sent to port 0 on loopback and fails as
  `Connect` where the model says `InvalidUrl` (the URL target);
  `url_of` keeping the host's case (`host` for `host.to_lower()`,
  `std/http/lib.nova:3360`), so an accepted `http://Example.com/`
  fails `cannot look up Example.com: ...` where the model says
  `example.com`, at once and with no lookup (the URL target): a parser
  bug shown by the lookup rule's error, as K20 has it; and `url_of`
  slicing a host that has a port one character late
  (`authority.slice(1, at)` for `authority.slice(0, at)`,
  `std/http/lib.nova:3338`), so that `127.0.0.1:PORT` reads as
  `27.0.0.1`, refused at once by the connect rule and named in its error
  where the model expects the listener, and `example.com:81` as
  `xample.com`, named in the lookup rule's (the URL target): a parser
  bug shown by the connect rule's error, as K24 has it, a mutant run
  now that no input can leave the machine (§9 risk 8, closed);
- **the test variable** (K20, K24): the lookup rule taken out of
  `poll_lookup` (`only_localhost_is_looked_up_under_the_test_variable`
  and the child test); `localhost` matched as a prefix (the first, on
  `localhost.example`); the connect rule taken out of `open_connect`
  (`a_connect_outside_loopback_is_refused_before_any_socket`, and the
  canary of targets 5 and 6, each program stopped before any input);
  the check moved after the tests' seam in `open_connect`, or into
  `target_of`'s numeric branch alone (the `net.rs` test: the seam's
  socket, for every refused address or for the looked-up one);
  `is_loopback` asked of IPv4 addresses alone, every IPv6 one allowed,
  or `0.0.0.0` allowed as unspecified
  (`only_loopback_addresses_may_be_connected_to_under_the_test_variable`,
  on `[2001:db8::1]:80` and `0.0.0.0:80`; the second also by the
  canary); `ConnectionRefused` for `PermissionDenied` (the `net.rs`
  test's status alone: `std/http` gives `Connect` for both); the
  variable's name misspelt in the runtime, or its read made `false`
  (the child test, and the canary);
  `fuzz.rs` not setting it (each program's first lines, exit 2 before
  any request). The two targets that connect are run against a
  runtime mutant only where their canary stops them before any input:
  the connect rule taken out, `0.0.0.0` allowed, the name misspelt, the
  read made `false`. They are not run against the lookup rule's own
  mutants, under which their accepted names would go to the system's
  resolver; the unit tests hold those;
- **each oracle broken in turn,** to show it is consulted: the URL model
  accepting user information; the JSON round trip comparing nothing; the
  regex subset rule reversed; the request-head limit oracle at 101
  headers (each target red against today's std).
A slip that no test shows is tried in the prototype and, if nothing
catches it, named in ADR 0069 as uncaught.

## 6. The prototype

A local branch from the spec's commit, never pushed, before the plan, as
6.5b's was; **no draft pull request** (R21): what Linux cannot run is
first run by the pull request's CI and fixed in the review's fixes. Its
network steps are §4's four, the main session's alone, each logged
(K21). It finds out, in this order:
1. **`forbid` and `logos`:** the 20 roots with `forbid`, without the
   feature first (whether the derive's `unsafe` trips the lint), then
   with it; the build, Clippy and 1.78's check where the machine has
   1.78 and the crates; **the lexer's speed** before and after
   (`cargo bench -p nova-lexer`, medians; `nova parse --dump-tokens`
   over std's 26 sources, median of interleaved runs); `selfhost.rs`
   base and tip, four interleaved runs each; the playground's wasm size.
   More than 10% on the bench, or a line crossed, goes to the user
   before the plan (K10, R5).
2. **The `unsafe` inventory:** the Rust scanner's counts against §2.2's
   (two scanners, written apart, agreeing), and the test's time.
3. **The lock** (K4), the main session's network step (K21, §4 item
   3): the four index entries read that day; the diff exactly §3.12's
   eight lines; `cargo test` and the snapshots.
4. **The dependency inventory and the notices:** the script's run and
   its time; the table's 231 rows and the summaries against §2.3; the
   notices' size, its count of texts, and the three crates without a
   file; `--check` passing, and failing on one altered text.
5. **The fuzz targets:** each target's time and inputs on this machine,
   debug `nova`; the binary's "finished in"; counts set toward about 15 s
   for the binary; what each accepts and refuses (the share of JSON
   inputs parsed, of patterns compiled, of heads, responses and URLs
   accepted), so that a target that refuses everything shows; for the
   URL target, the share of each of §3.7's five kinds, and that the
   inputs whose host is a name or an address outside loopback fail at
   once, none waiting out its 2 s. **The test variable** (K20, K24): its
   four unit tests red, then green; the five programs under it; the
   canary seen to stop targets 5 and 6 before any input on a runtime
   without the connect rule, its connect to `0.0.0.0` then seen to stay
   on the machine (Linux; macOS and Windows unverified, §3.7). A real
   failure found goes to the user with its input (R28).
6. **`cargo-deny`,** installed and the database cloned by the main
   session (K21, §4 items 1 and 2): its version and install time;
   `check licenses bans sources` with §3.6's file, the schema's keys
   confirmed or fixed; `check advisories` against the clone, each
   finding to the user before the plan (K13). If the version cannot be
   built here, the research's SPDX evaluation of the 231 licences
   against the allow-list, the lock's sources and its duplicates
   (§2.3) stand in, and CI's first run decides.
7. **The mutants of §5,** each seen red.
8. **The actions' commits** (K7), the main session's `gh api` reads
   (K21, §4 item 4): each tag's commit, the six checked against CI's
   logs, the two new actions' latest releases; the 62 pins and their
   comments into the plan.
9. **What it cannot run:** the workflows (no runner; YAML is checked
   only by the text test, and by GitHub when the pull request runs);
   macOS and Windows; the tag-only jobs, the attestations among them,
   whose first run is the next real release's (K22).

## 7. The cut

One pull request, "Phase 6.6: hardening" (K23: one, of the size below,
a departure, §3.15 item 1), in tasks, test first, each a commit, merged
by rebase on the user's word (R22):
1. `docs: the Phase 6.6 spec is approved`;
2. `Plan Phase 6.6: hardening, and the spec's dated amendment`;
3. `deps: serde 1.0.230 and pin-project-lite 0.2.19, off yanked
   versions` (K4, §3.12), first, so the inventory is written once, from
   the final lock; its `cargo update`s the main session's (K21);
4. `security: the unsafe inventory, forbid(unsafe_code), and their test`
   (§3.2, §3.3: `security.rs`'s scanner and test, `unsafe.md`, the
   roots' attributes, `logos`'s feature);
5. `security: the dependency inventory, deny.toml, THIRD-PARTY-NOTICES,
   their script and tests` (§3.4 to §3.6, and the pack step in
   `release.yml` and `install_scripts.rs`);
6. `runtime: NOVA_TEST_LOOPBACK_ONLY, lookups but localhost's and
   connects outside loopback off for tests` (K20, K24, §3.7: the read,
   the lookup rule in `resolve.rs`, the connect rule in `net.rs`'s
   `open_connect`, `resolve.rs`'s module doc and the four unit tests),
   before the targets that run under it;
7. `test: fuzz targets on fixed seeds for the lexer, the parser, JSON,
   regex, and std/http's request, URL and response parsers` (§3.7, the
   canary, and the proptests' seeds);
8. `ci: the dependency check, read-only permissions, actions pinned by
   commit, attestations, and the MSRV job without rust-cache` (§3.8 to
   §3.12, and the workflows' test);
9. `docs: the threat model, SECURITY.md, and the pages' citations test`
   (§3.1, §3.13);
10. `docs: ADR 0069, hardening, and the notes for 6.6` (§8), before the
    review, so that the review reads the records too;
11. `6.6: the review's fixes`.

Each commit leaves the workspace's tests, the differential, `nova fmt
--check` and the snapshots passing. About 3,500 to 5,000 lines, with the
documents (K23): `security.rs` 700 to 1,000 (the scanner 200, the tests
and their parsing of Markdown, TOML, JSON and YAML text 500 to 800);
`fuzz.rs` 900 to 1,300 (generators 400, program writers 300, the URL
model 60, the harness and the canary 250); the runtime's switch in
`resolve.rs` and `net.rs`, its doc and its four tests 150 to 220;
`inventory.sh` 150 to 250;
`deny.toml` about 60; the workflows 150 to 200; the three pages 900 to
1,300, the 231-row table among them; ADR 0069 600 to 900;
`THIRD-PARTY-NOTICES` generated, apart (§3.15 item 1).

## 8. Records

- **ADR 0069, `docs/adr/0069-hardening.md`** (R1, R23): Status, with K1
  to K24 quoted and the spec's approval; Context (the plan's 6.6, P7,
  decision 12, what ADRs 0063 to 0068 handed on); Decision, in numbered
  sections tagged with the K labels: the three pages and their rule; the
  `unsafe` inventory and its test; `forbid` and `logos`; the dependency
  inventory, the notices and the script; `deny.toml`, each exception
  reasoned; the CI jobs and their triggers; the fuzz targets, their
  oracles and their time; the runtime's test variable, its two rules
  and that it is not promised (K20, K24); permissions; the pins, with
  the full list of commits; attestations, saying that they have not run, their
  form alone checked, their first run the next real release's (K22);
  the MSRV job; the lock; the network steps the main session took, each
  with its date and what it fetched: `cargo-deny`'s version, the
  database's commit, the lock's index entries, the refs read (K21);
  `SECURITY.md`; §3.15's departures, the size among them (K23); the
  figures (the prototype's, and this pull request's CI
  for the Test job's targets, the new jobs and MSRV); the mutants; the
  advisories met and their decisions (K13); what CI ran first; the
  rule. Consequences: the audit is not done, and 6.11's boundary ADR
  records it so (plan `:863`, risk 4); the daily advisory run and how a
  finding is handled; 6.10's runbook verifies the attestations, the
  next real release being their first run (K22); the
  user's settings after the merge (K17); R6 closed; §10's items are
  additions. References.
- **`CHANGELOG.md`'s `[Unreleased]`,** after 6.5b's lines, each ending
  "(6.6, ADR 0069)". **Added:** **a threat model and inventories** of
  `unsafe` code and dependencies, in `docs/security/`; **fuzz targets**
  on fixed seeds for the lexer, the parser, `std/json`, `std/regex`
  and `std/http`'s parsers, in every CI run; **a dependency check**
  (licences, sources, duplicate versions on every pull request;
  advisories daily, on lock changes and before each release);
  **`THIRD-PARTY-NOTICES`** in each release archive; **attestations**
  for every release asset, with how to verify them. **Changed:**
  `serde` 1.0.230 and `pin-project-lite` 0.2.19, off yanked versions;
  CI's token read-only but where a job writes, and its actions pinned by
  commit. No "Security" section: `SECURITY.md:45-46` keeps that heading
  for fixed vulnerabilities.
- **`SECURITY.md`, `README.md`, `docs/releasing.md`, `CONTRIBUTING.md`**
  (§3.13).
- **The plan:** a dated note after 6.6's entry (`docs/phase-6-plan.md:772`):
  6.6 done, on the user's K1 to K24; what it built; the figures and
  departures; gate item 1 met but for the audit, recorded as not done;
  "This plan's `path:line`s stay `4fe11d55`'s."
- **The master spec:** a dated note under Phase 6 after 6.5b's
  (`nova-spec/00-MASTER-SPEC.md:1031`), and one at §5.2 (`:1083-1085`):
  fuzz targets in `cargo test` on fixed seeds, no `fuzz/`.
- **`nova-spec/50-TESTING.md`** §1.7 (`:76-87`) and §4.2 (`:210-225`),
  **`nova-spec/10-LEXER.md:179`** and **`nova-spec/11-PARSER.md:635`:**
  dated notes: the targets are in `crates/nova-cli/tests/fuzz.rs`, on
  fixed seeds; no `cargo fuzz`, no nightly job (K3).
- **Dated notes, not edits:** ADR 0025 (`:124`, `:249-253`), its fuzz
  targets built in 6.6; ADR 0062's decision 12 (`:186-191`), 6.6's tool
  (`cargo-deny`, K1, K2), its two actions, no `cargo-fuzz` (K3); ADR
  0063 §14 and ADR 0064 (`:261-263`, `:646-647`), R6 fixed by K15 and
  "Audits" updated; ADR 0065 (`:528`), `jit.rs` in the inventory; ADR
  0066 (`:604-605`), regex fuzzed through a program, and its citation's
  lines now `:754-758`; ADR 0067 (`:854-856`) and ADR 0068
  (`:1175-1179`, `:1184-1185`), their items in the threat model, the
  runtime's test-only variable for lookups and connects beside
  `NOVA_TEST_TLS_ROOTS` (K20, K24), and the licence check meeting
  CDLA-Permissive-2.0 as an exception.
  `docs/stability.md` does not change: its "Other `NOVA_` environment
  variables" (`:77-78`) already leaves the new variable outside the
  promise; nor does `CHANGELOG.md` name it (§3.7).

Each note and the ADR take the day of the commit that writes them, by
the plan's `redate.sh` (6.5a's amendment item 39); the user's decisions
keep theirs.

## 9. Risks

1. **A fuzz target finds a real crash** now or later: the research's
   handful found none (§2.4); `std/http`'s 113 `.unwrap()`s are the
   likeliest sites. A finding goes to the user, with its input: fixed in
   6.6 with a golden that holds it, or recorded as unheld (R28).
2. **The first advisory run finds something** (§2.3: unknown; `mach`
   perhaps): the prototype's local run (K21) brings each to the user
   before the plan (K13), and the pull request waits for any CI finds
   later. A fix
   that needs a version past Rust 1.78 meets the MSRV policy: an
   advisory may force a raise, the user's (`docs/stability.md:190-192`).
3. **`cargo-deny`'s schema and flags** in §3.6 and §3.8 are from memory:
   a wrong key fails the first run, fixed in the prototype, which
   installs the pinned version (K21), or in the review's fixes; the
   version is pinned, so it does not move under the file.
4. **`forbid` and `logos`:** the checked reads may slow the lexer (K10's
   rule sends a large slowdown to the user); or the lint may not fire on
   the derive at all, and the feature buys nothing; the prototype finds
   which.
5. **Workflow mistakes show only on GitHub:** no YAML parser is in the
   lock, and no runner here. The pull request's CI runs every changed
   job but the three tag-only ones (`advisories` in `release.yml`,
   `attest`, `publish`), whose mistakes would show at the next tag. The
   text test holds their wiring; the called workflow runs on its own
   triggers; no tag is made to run them sooner (K22), so the next real
   release is their first run, and a mistake there stops that release
   before `publish`, for a fix and a new tag.
6. **Pinned actions** get no fixes by themselves: updates are by hand
   (§10); a wrong commit fails at set-up, visibly.
7. **CI time:** the Test job about 30 s more on each system (K5); the
   Dependencies job's first build in minutes, then seconds and its
   check; the Advisories job daily; the MSRV job cold each run.
8. **The URL target and the network,** closed by K24: under the
   runtime's test variable no fuzzed name is looked up (K20) and no
   connect leaves loopback (K24), so the case K20 left, a parser bug
   that takes part of `127.0.0.1` as the host (`27.0.0.1`, `7.0.0.1`),
   now fails at once with the connect rule's error, the failure the
   target exists to find, and its mutant is run (§5). What is left is
   the rules themselves: the unit tests hold both, and in a built
   program the canary holds the connect rule and the read before any
   input (§3.7); a lookup rule broken in a built program alone, its
   code the same in both builds but for the tests' seam, would send
   accepted names to the system's resolver.
9. **Windows and macOS** run the two client targets' loopback exchanges
   first in this pull request's CI; their counts may need cutting.
10. **The daily run can stop:** GitHub disables a public repository's
    scheduled workflows after 60 days without activity (from memory,
    unverified here); the release's check still gates, and the threat
    model says so.
11. **The notices** are made by a script, not judged by a lawyer; the
    playground's wasm and the `.vsix`'s npm packages are not covered
    (§10).
12. **The scanner counts text,** not what `rustc` sees: an `unsafe`
    inside a `macro_rules!` body counts where it is written, not where it
    expands (none today, §2.2); `unsafe.md` says so.
13. **The Selfhost line on Linux** is 80.78 s against 80 on `main`
    already; 6.6's checked reads may add to it; a line crossed is the
    user's ruling.
14. **The attestations are unproven** until the next real release runs
    them (K22): this pull request checks their form alone, and ADR 0069
    says they have not run; a failure at that release is fixed then.
15. **K4's versions** may be yanked or superseded by the time the plan
    runs: the main session stops and asks (§3.12).
16. **Fixed seeds find what they find:** longer runs are local and by
    hand (`NOVA_FUZZ`), as the plan has it.
17. **The test variable in every built program** (K20, K24): whoever
    can set a program's environment can turn its lookups off but
    `localhost`'s and its connects off but loopback's; that is someone
    already running code on the machine, and the variable can only take
    lookups and connects away, never add a peer, a root or an address
    (§3.1). A variable read at each lookup and at each address a connect
    tries is one more environment read beside a thread and
    `getaddrinfo`, or a socket and its `connect`.
18. **The network steps** (K21) are the main session's, so their
    results are as of the days it runs them: an advisory or a yank after
    the prototype is CI's to find, on this pull request or the daily
    run.

## 10. Not in 6.6

- `cargo-fuzz`, `libfuzzer-sys`, a nightly toolchain or a `fuzz/`
  directory (K3); Miri; sanitizers; a type-checker target (§3.15 item
  4); fuzzing the package unpacker and the index's lines (named in the
  threat model as unheld).
- Signing with a key (GPG, minisign, cosign with a key); install scripts
  that verify attestations; reproducible builds; an SBOM; a tag or
  pre-release made only to run the attestations before the next real
  release (K22).
- An external audit (K19); GitHub's settings, which the user sets after
  the merge (K17); Dependabot's version updates for actions (a
  `dependabot.yml`), which would keep the pins fresh by pull request,
  the user's to ask for.
- Moving the actions off their Node 20 majors.
- Notices for the playground's wasm (6.8, with the site) and the
  `.vsix`'s npm packages.
- `#![deny(unsafe_op_in_unsafe_fn)]` or any new lint in the runtime.
- More from the runtime's test variable than K20 and K24 give it: it
  shuts lookups but `localhost`'s and connects outside loopback, for
  Nova's own tests; it allows no list of hosts, does not touch
  listeners, is not offered to programs, and is not named in the docs
  that serve them.

## 11. Decisions

The user's, quoted as given: each option's name in Thai ends "(แนะนำ)",
"recommended"; the text after it says what was chosen. All are of
2026-12-13: K1 to K19 from 6.6's brainstorm, K20 to K24 on this draft:

- **K1** "cargo-deny (แนะนำ)": the dependency check's tool is
  `cargo-deny`, one tool for licences, bans, sources and advisories,
  with one `deny.toml` (§3.6, §3.8).
- **K2** "cargo install --locked + cache (แนะนำ)": installed by `cargo
  install --locked` at a pinned version from crates.io, no third-party
  action, the binary cached by its version (§3.8).
- **K3** "ไม่ใช้ (แนะนำ)": no `cargo-fuzz`: fixed-seed targets in `cargo
  test` only; no nightly, crate or tool (§3.7, §10).
- **K4** "อัปเดตใน 6.6 (แนะนำ)": the four yanked packages updated in
  6.6, `serde` to 1.0.230 and `pin-project-lite` to 0.2.19 by `cargo
  update --precise`, a `Cargo.lock` change the user approved here, MSRV
  1.78 kept; the yank status and the target versions checked when the
  work is done (§3.12, §4).
- **K5** "ทุกระบบ รวมไม่เกิน ~30 วินาที (แนะนำ)": the fuzz targets in
  the Test job on Linux, macOS and Windows, on fixed seeds, at most
  about 30 s for all of them together (§3.7, §4).
- **K6** "GitHub artifact attestations (แนะนำ)": attestations in
  `release.yml`; `id-token: write` and `attestations: write` on the job
  that makes them alone; no key; verifiable with `gh attestation verify`
  (§3.11).
- **K7** "ทุกตัว ด้วย SHA + tag ใน comment (แนะนำ)": every `uses:` by its
  40-character commit, the tag in a comment (§3.10, §4).
- **K8** "contents: read ระดับ workflow (แนะนำ)": `contents: read` at the
  top of every workflow; writes only on the jobs that write;
  `benchmarks.yml` kept (§3.9).
- **K9** "ตาม plan + parser ของ client (แนะนำ)": the Nova-program
  targets the plan names, `std/json`, `std/regex` and the HTTP request
  parser, and the client's URL and response-head parsers; inputs
  embedded in a generated program, one compile per target (§3.7).
- **K10** "attribute ที่ root + logos forbid_unsafe (แนะนำ)":
  `#![forbid(unsafe_code)]` at the library and binary roots of every
  crate without `unsafe`; `nova-lexer` turns on `logos`'s
  `forbid_unsafe` feature, the lock unchanged, the lexer's speed
  measured before and after, a large slowdown back to the user (§3.3).
- **K11** "ตารางในเอกสาร + test เทียบ (แนะนำ)": the inventories as tables
  in `docs/security/`, and tests that read the code and `Cargo.lock` and
  compare (§3.2, §3.4).
- **K12** "มี ทำเองไม่ใช้เครื่องมือใหม่ (แนะนำ)": a `THIRD-PARTY-NOTICES`
  file, made by a small script of the repository's own from the licence
  texts of the crates in `nova` and the runtime, in the release archive,
  with a test that every such crate is in it (§3.5).
- **K13** "นำมาให้คุณตัดสินทีละตัว (แนะนำ)": each advisory the first run
  finds is read for whether it reaches Nova and brought to the user, to
  update or to ignore with a reason, each the user's decision (§3.6,
  §3.8).
- **K14** "ตามรอบ + lock เปลี่ยน + ก่อน release (แนะนำ)": the advisory
  check daily, on pull requests that change `Cargo.lock` or
  `deny.toml`, and in `release.yml` before the publish, which it gates;
  never failing an unrelated pull request (§3.8).
- **K15** "ไม่ใช้ rust-cache ใน job MSRV (แนะนำ)": ADR 0064's R6 fixed by
  taking `Swatinem/rust-cache` out of the MSRV job (§3.12).
- **K16** "warn (แนะนำ)": duplicate versions warn (§3.6).
- **K17** "เปิดหลัง 6.6 merge (แนะนำ)": after the merge the main session
  gives the user a checklist, Dependabot alerts, `main`'s protection
  with required checks and no force push, and secret scanning; the user
  sets them, and the records note them after, in a later change
  (§3.14).
- **K18** "3 หน้าใน docs/security/ (แนะนำ)": three pages,
  `threat-model.md`, `unsafe.md` and `dependencies.md`, and
  `SECURITY.md`'s "Audits" updated (§3.1, §3.13).
- **K19** "ยังไม่จ้าง (แนะนำ)": no external audit is booked;
  `SECURITY.md` says so, says what 6.6 did, and that the pages are ready
  for a future auditor (§3.13).

**The user's answers on this draft** (2026-12-13), to its open
questions, with the approval of the spec and of R1 to R30 (R11 as K20
and K24 change it, R21 as K21 changes it):

- **K20** "เพิ่ม env var test-only ปิด lookup (แนะนำ)": a test-only
  environment variable the runtime reads, named `NOVA_TEST_` as
  `NOVA_TEST_TLS_ROOTS` is (`NOVA_TEST_LOOPBACK_ONLY` since K24, R11),
  read where `resolve.rs` looks names up: under it every lookup but
  `localhost`'s fails at once, with a fixed error and no DNS; outside
  the stability promise; documented in the threat model; the URL target
  runs under it, so that a parser bug shows as that error and no test
  reaches DNS; its own unit tests and mutants. In place of R11's guard
  (§3.1, §3.7, §5).
- **K21** "อนุญาตทั้ง 4 อย่าง (แนะนำ)": the four network steps are
  allowed, the main session's alone, each logged: `cargo install
  --locked` of `cargo-deny` at the version CI pins; a clone of the
  RustSec advisory database; the two `cargo update --precise` commands
  against crates.io for K4; `gh api` GETs of the actions' commits for
  K7; all four in the prototype, the lock's update again at its commit.
  CI does the rest (§4, §6).
- **K22** "รอ release จริงครั้งถัดไป (แนะนำ)": no tag now; the
  attestations are proven at the next real release; this pull request
  checks the workflow's form alone, and ADR 0069 says they have not run
  (§3.11, §8, §9).
- **K23** "ยอมรับ PR เดียว (แนะนำ)": one pull request, of about 3,500 to
  5,000 lines, its size a departure from the plan's estimate (§3.15
  item 1, §7).
- **K24** "ห้ามด้วย (แนะนำ)": the test-only variable of K20 also
  refuses a connect to any address outside loopback, IPv4 and IPv6,
  numeric addresses that need no lookup among them, with a fixed error
  before any socket is made; renamed to fit both rules,
  `NOVA_TEST_LOOPBACK_ONLY`; everything K20 says kept. It closes §9
  risk 8, takes the place of R11's alternative and of the address
  filter, and its connect rule sits where every address a connect tries
  passes, `net.rs`'s `open_connect` (§1, §3.1, §3.7, §5, §9).
- The spec: "อนุมัติ (แนะนำ)" (2026-12-13), with K24 applied and R1 to R30 approved
  (R11 as K20 and K24 change it, R21 as K21 changes it).

**Made in this spec, each a recommendation for the user to approve or
change,** with its alternatives and their costs:

- **R1. Names:** this spec,
  `docs/superpowers/specs/2026-12-13-phase-6-6-hardening-design.md`;
  ADR 0069, `hardening`; the branch `claude/loving-archimedes-frtf5q-66`;
  the decision labels K. *Alternatives:* any; no cost.
- **R2. The pages' rule and its test:** every defence held by a test or
  file, or marked unheld; `the_security_pages_cite_what_exists` resolving
  each cited path and `fn`. *Alternative:* the rule kept by review
  alone: a renamed test would leave a page citing nothing, unseen.
- **R3. The `unsafe` tables:** outside tests by file and kind, in tests
  by file as one total; `#[no_mangle]`, `extern` blocks, `transmute` and
  `allow(unsafe_code)` counted; non-Rust sources listed; the scanner in
  Rust inside `security.rs`. *Alternatives:* an insta snapshot of the
  counts (`stability.rs`'s way): no table an auditor reads in the page;
  test code by kind too: churn whenever a test changes; counting by
  `rustc` (a lint pass or `-Zunpretty`): a nightly, against K3.
- **R4. `#![deny(unsafe_code)]` in `nova-cli` and
  `nova-codegen-cranelift`,** with `#[allow(unsafe_code)]` on their one
  item each, as the playground does; the runtime unlinted.
  *Alternative:* leave both as they are, K10 covering only crates
  without `unsafe`: a second `unsafe` there would need no `allow`, but
  the inventory test would still catch it. Cost of the recommendation:
  four lines.
- **R5. `logos`'s feature in `nova-lexer`'s own line,** not the
  workspace's `logos = "0.14"`; **"a large slowdown"** is more than 10%
  on the lexer's bench, or a Selfhost line crossed. *Alternatives:* the
  feature in the workspace table (one more place that names it, no
  other user); another threshold (5% would send noise to the user; 25%
  would let a real cost pass).
- **R6. The dependency table** with 231 rows (crate, version, licence,
  where, runtime, playground) and the 9 npm rows; written by
  `.github/scripts/inventory.sh`, bash and `cargo tree`; the offline test
  holding the set, licences and npm rows; where each package goes held
  by the script's `--check` in CI's Dependencies job. *Alternatives:* a
  summary table only (cheaper; an auditor cannot look a crate up); the
  test running `cargo tree` itself (it needs every package's manifest,
  so the network or a full cache, which a test may not assume);
  Python or a Nova program for the script (Python is no tool of this
  repository's; a Nova program would need `cargo`'s JSON and a process
  call, more code).
- **R7. The notices' texts:** one per crate, MIT first under an `OR`,
  each under an `AND`, the crate's own file, identical texts once; the
  three crates with no file given the standard text another crate ships,
  named; `NOTICE` files always. *Alternatives:* every licence file of
  every crate (about 1.19 MB by this spec's count, mostly repeated
  Apache-2.0); the SPDX standard texts kept in the repository (a copy
  to maintain).
- **R8. `deny.toml`:** six code licences allowed generally,
  CDLA-Permissive-2.0 and Unicode-3.0 as one-crate exceptions; no
  target filter; `wildcards = "deny"` with path dev-dependencies
  allowed, `warn` if the pinned version still flags them; every
  advisory kind failing. *Alternatives:* every licence beyond MIT and
  Apache-2.0 as a per-crate exception (stricter: a new ISC crate would
  need a line; 20-odd lines); the release targets alone in `[graph]`
  (fewer packages checked than the inventory lists).
- **R9. The CI wiring:** the binary under `~/.cargo-deny`, cached by
  `actions/cache` on its version, OS and architecture; the newest
  version when first installed; the Dependencies job in `ci.yml`, with
  the inventory's `--check`; `advisories.yml` on a schedule at 05:41
  UTC, on pull requests by path, by hand, and called by `release.yml` on
  a tag; no run on a push to `main`, the schedule covering it.
  *Alternatives:* `Swatinem/rust-cache`'s own binary cache (keyed by the
  lock, not the tool); one workflow for both checks (an advisory could
  then fail every pull request, against K14); a push trigger as well
  (the same check a day early).
- **R10. The fuzz harness:** one test binary with six tests; two seeds a
  target, `0x0006_0006_5EED_0n0m`; `NOVA_FUZZ` for local runs; 5 s an
  input in process, 60 s a program; counts toward about 15 s locally.
  *Alternatives:* a binary per target (no single "finished in" for K5);
  one seed a target (half the inputs at the same cost per seed).
- **R11. The URL target's guard: superseded by K20, its alternative
  taken by K24.** The draft's guard, a Rust model of the grammar
  deciding which inputs were sent (only refused ones and those for
  `127.0.0.1`), gives way to the runtime's test variable; the model
  stays as the target's oracle (§3.7). What K20 and K24 leave to this
  spec, recommended, and approved with it: the name
  `NOVA_TEST_LOOPBACK_ONLY`, K24's own, in `NOVA_TEST_TLS_ROOTS`'s
  style; on when set and not empty, as `NOVA_TEST_TLS_ROOTS` reads its
  own, in one function both rules call; `localhost` matched whole,
  ASCII case aside; the lookup rule in `Entry::poll_lookup` before a
  thread starts or the cap is counted, its words `NOVA_TEST_LOOPBACK_ONLY
  is set, so only localhost is looked up` after `cannot look up <host>: `;
  the connect rule first in `net.rs`'s `open_connect`, before the tests'
  seam and the socket, so it covers every address a connect tries,
  numeric or looked up; loopback as `IpAddr::is_loopback` has it;
  `PermissionDenied` with the words `NOVA_TEST_LOOPBACK_ONLY is set, so
  only loopback addresses are connected to`, `std/http` putting
  `cannot connect to <host>:<port>: ` in front; read at each lookup and
  at each address a connect tries; four unit tests, three in
  `resolve.rs` (two through the seam, one in a child process) and one
  in `net.rs`; all five fuzz programs under it, each stopping before
  any request if it is unset, the two that connect also on a failed
  canary to `0.0.0.0`; accepted names and addresses now sent, their
  errors the oracle's; no address filter. *Alternatives:* the lookup
  check in `system_lookup`, on the thread (a thread still started for
  every name, its failure a poll later); only the value `1` turning it
  on (a harness that sets another value would get real lookups and
  connects); the URL target alone under it (K20's minimum: the
  response-head target's `Location`s would rest on `max_redirects(0)`
  alone); the connect rule in `target_of`'s numeric branch
  (`resolve.rs:148-163`), where R11's alternative first put it (numeric
  addresses alone: an address a lookup gives, such as a `localhost` a
  hosts file maps elsewhere, would still be connected to);
  `ConnectionRefused` for its kind (the rule's refusal would read as a
  real one from a loopback port); the address filter kept as a second
  guard (no input would name an address off the machine even with the
  rule broken, but the client's reading of those addresses would go
  unchecked; the canary holds the rule in a built program instead); no
  canary (the rule in a built program held by the unit tests alone,
  whose runtime has the seam).
- **R12. The oracles:** JSON's round trip and depth; regex's subset
  rule and `is_match` on ASCII texts; the request head's limits; the
  response head's limits and no follow; the URL model; the front end's
  `Eof`, spans and depth. *Alternative for JSON:* `serde_json`, already
  `nova-cli`'s dependency, as a verdict oracle: stronger, but every
  difference in number or surrogate handling would need a ruling first,
  as 6.4's P1 did.
- **R13. The proptests' seeds fixed,** so every target CI runs is on
  fixed seeds. *Alternative:* left random: a little more search, and a
  failure that may not repeat.
- **R14. The programs run natively only.** *Alternative:* under Node
  too, as the oracle does: time against K5's 30 s, for parsers that
  are native (`httparse`) or already run on WASM by the oracle.
- **R15. The job permissions:** `attest` with `contents: read`,
  `id-token: write`, `attestations: write`; the `advisories` caller
  `contents: read`; `publish` as now. No alternative weighed.
- **R16. The pins:** the commits today's refs name, majors kept;
  `dtolnay/rust-toolchain` with its `toolchain:` written out; the
  commits read by `gh api` and checked against CI's logs.
  *Alternatives:* moving to the newest majors at the same time (Node 20
  off, but behaviour changes beside the pinning); dropping
  `dtolnay/rust-toolchain` where `rust-toolchain.toml` suffices, as
  `publish-crates.yml` does (fewer actions; more change).
- **R17. Attestations:** a job of their own after `prepare`, on a tag;
  every asset with `SHA256SUMS` a subject; `publish` waits for it; the
  install scripts unchanged; verification in `SECURITY.md` and the
  release check. *Alternatives:* attesting in `publish` (that job would
  hold `contents: write` and `id-token: write` together); on pull
  requests too (statements for builds that are not releases).
- **R18. The MSRV job:** rust-cache out, nothing else.
  *Alternative:* `RUSTUP_TOOLCHAIN` on the steps rather than the job
  (research), keeping the cache: the guard's comment and the job's
  reasoning would change with it.
- **R19. The yanked update's procedure:** the two commands, the index
  read the same day, a stop and the user's word if a target has moved.
  No alternative weighed.
- **R20. The docs:** `SECURITY.md`'s "Audits", a "Verifying a release"
  section and one change to "Scope"; one sentence in `README.md`; the
  release check in `docs/releasing.md`; two items in `CONTRIBUTING.md`.
  *Alternative:* `SECURITY.md` alone (K19's minimum).
- **R21. No draft pull request;** the prototype local and never pushed;
  `cargo-deny` installed and the advisory database cloned locally by the
  main session, as K21 allows (§4, §6 item 6). *Alternative:* a draft,
  to see the workflows and the first advisory run on GitHub before the
  plan: a branch pushed before the plan.
- **R22. The cut** (§7): the lock first, then the inventories, the
  targets, CI and the pages. *Alternative:* CI first: the pinning would
  wait on the network step and block the rest.
- **R23. The records** (§8), dated notes where history stands, and no
  "Security" heading in the CHANGELOG.
- **R24. The settings checklist** (§3.14), required checks naming
  `ci.yml`'s jobs and Dependencies, not Advisories or Release.
  *Alternative:* requiring Advisories too (every pull request that does
  not touch the lock would wait for a check that never runs).
- **R25. The threat model's shape:** all 18 surfaces, the plan's ten
  first, one template each. *Alternative:* the plan's ten alone (the
  language server, the extension, the external tools and CI would go
  unnamed).
- **R26. The test files:** `crates/nova-cli/tests/security.rs` and
  `crates/nova-cli/tests/fuzz.rs`, beside the repository's other
  repository-wide tests. *Alternative:* the front-end target in
  `nova-parser`'s tests (it would need the differential's generator from
  another crate's directory).
- **R27. An advisory's path:** read against Nova by the main session or
  the maintainer, recommended, decided by the user, recorded in
  `deny.toml` and `dependencies.md`. From K13; no alternative weighed.
- **R28. A real failure a target finds:** to the user with its input,
  then fixed in 6.6 with a golden, or recorded as unheld.
  *Alternative:* fixed without asking: a change to std's behaviour
  outside the spec.
- **R29. `THIRD-PARTY-NOTICES`:** plain text at the root, beside the
  licences. *Alternative:* `docs/security/` (not where a user of the
  archive looks).
- **R30. The workflows' test,** its eight rules (§3.9). *Alternative:*
  fewer rules (the wiring of K14 and K6 held by review alone).

## 12. Gate

6.6 is done when its pull request is merged by rebase on the user's
word, CI green on it and on `main`'s merged commit, and:
- **the plan's gate for 6.6** (`docs/phase-6-plan.md:762-763`): the
  documents merged; the inventory tests and the fuzz targets pass in CI;
  the dependency check passes, each exception reasoned; and with it gate
  item 1's in-repository part (`:41-46`), the external audit recorded
  as not done;
- **what the decisions add:** `cargo-deny` at its pinned version,
  installed by `cargo install --locked` and cached by version (K1, K2);
  no `cargo-fuzz`, nightly or new crate (K3); the lock's eight lines and
  no yanked package left (K4); the fuzz binary at about 30 s or less on
  three systems (K5); the `attest` job, alone holding its two write
  permissions (K6); every `uses:` by commit with its tag (K7);
  `contents: read` at the top of every workflow, writes only in the
  jobs that write, `benchmarks.yml` kept (K8); the six targets (K9);
  `forbid` at the 20 roots, `logos`'s feature, the lock unchanged by
  it, the lexer's speed measured (K10); the tables and their tests
  (K11); the notices in the archive and their test (K12); each advisory
  met decided by the user (K13); the advisory check on its three
  triggers and nowhere else (K14); the MSRV job without rust-cache
  (K15); duplicates warning (K16); the three pages (K18); `SECURITY.md`
  saying no audit is done (K19); `NOVA_TEST_LOOPBACK_ONLY` in
  `resolve.rs` and `net.rs`, every lookup but `localhost`'s failing at
  once with its fixed error and no DNS (K20), and every connect to an
  address outside loopback, IPv4 or IPv6, numeric or looked up, failing
  with its own before any socket is made (K24); its four unit tests and
  its mutants red; the URL target and the other fuzz programs under
  it, the two that connect stopped by their canary on a runtime
  without the connect rule; no address filter; outside the promise and
  documented in the threat model (K20, K24); the four network steps the
  main session's alone, each logged, and every other network use CI's
  (K21); the `attest` job's form held by the workflows' test and
  GitHub's reading of `release.yml` on this pull request, no tag made,
  ADR 0069 saying the attestations have not run, their proof the next
  real release (K22); one pull request, its size recorded as a
  departure (K23);
- fmt, Clippy, MSRV 1.78 and the package gate pass; the differential
  holds on three systems, and the bootstrap, S1 == S2 == S3; the Release
  workflow green on this pull request;
- **ADR 0069 and §8's notes are merged;**
- after the merge, the checklist of §3.14 handed to the user (K17).

**The user's answers on this draft** (2026-12-13): K20, the lookups
shut for tests; K21, the four network steps; K22, the attestations
proven at the next real release; K23, one pull request; K24, the
connects outside loopback refused too, the variable renamed
`NOVA_TEST_LOOPBACK_ONLY`; and the spec approved with R1 to R30, R11 as
K20 and K24 change it, R21 as K21 changes it (§11).

## Amendment (2026-12-18)

Dated, with the plan
`docs/superpowers/plans/2026-12-14-phase-6-6-hardening.md`, after the
prototype's two lock commits of 2026-12-13 and its six parts of 2026-12-14;
the user's K25 to K28 on its first advisories run, of 2026-12-13, and K29
and K30 on its size and the CHANGELOG, of 2026-12-14; the main session's
check of each part and its rulings (a) to (x), of 2026-12-14, (y) to (ag),
of 2026-12-16, and (ah), of 2026-12-17, which the plan carries out; and the
plan's split, of 2026-12-14 and 2026-12-16, its replays, of 2026-12-16, and
the two mutants it added, of 2026-12-17. Where this section and the text
above differ, this section holds; ADR 0069 records each point. It names
`main`'s commits only, other repositories' where they are the subject, and
the plan's tasks where it names where a change lands. Line numbers are this
spec's own, as approved.

### The user's decisions after this spec

1. **The advisories the first run found, and K25 to K28** (§2.3, :392-393,
   "Advisories: unknown here"; §9 risk 2, :2058-2063). The main session's
   run of 2026-12-13, `cargo-deny` 0.22.3 offline against RustSec's
   database at `9af89d8d` (2026-12-11), §3.6's file, found eleven: `mach`
   0.3.2's `RUSTSEC-2020-0168`, unmaintained, with no safe upgrade, reached
   on macOS alone through `cranelift-jit`'s `region`; `rustls` 0.23.45's
   `RUSTSEC-2026-0346` to `0349`, patched from 0.23.46; `rustls-webpki`
   0.103.15's `0382`, from 0.103.16; `pulldown-cmark` 0.13.4's `0414` (from
   0.13.5) and `0433` (from 0.13.6), both in wikilinks, which `nova-doc`
   leaves off; and `serde_json` 1.0.151's `0649` and `0650` (from 1.0.157)
   and `0659` (from 1.0.156). The user decided each the same day (K13):
   `rustls` `=0.23.47` in `nova-runtime`'s pin and `nova-cli`'s
   dev-dependency (K25), the newest 0.23 whose `ring::default_provider`
   carries no deprecation, which 0.23.48 adds and `-D warnings` would
   refuse, H16's reason; `rustls-webpki` 0.103.17 (K26) and `serde_json`
   1.0.157 (K27), the lock alone; `pulldown-cmark`'s workspace pin
   `=0.13.6`, and `mach`'s notice in `deny.toml`'s `ignore` with its reason
   (K28). Each new version declares Rust 1.71 (`pulldown-cmark` 1.71.1),
   and 1.78's check stayed clean; the HTTPS goldens' and the TLS unit
   tests' `rustls` texts did not change. The plan's Task 1 and Task 3.
2. **The lock** (§1, :97-99, "The lock changes by eight lines"; §3.12,
   :1452-1496; §7 item 3, :1943-1945; §12, the lock's eight lines). Sixteen
   lines: §3.12's eight (K4), exactly as its table gives them, and eight
   for K25 to K28: `pulldown-cmark` 0.13.4 to 0.13.6, `rustls` 0.23.45 to
   0.23.47, `rustls-webpki` 0.103.15 to 0.103.17 and `serde_json` 1.0.151
   to 1.0.157, each with its checksum. 255 packages still; `zeroize` 1.8.2
   kept; the sha256 `aa688d5a...` to `b21f30d1...`. Three manifest pins
   move with them (§2.3's pins, :372-375: `pulldown-cmark` `=0.13.6`,
   `rustls` `=0.23.47`), beside `nova-lexer`'s feature (§3.3). Spec §7's
   item 3 becomes `deps: serde 1.0.230 and pin-project-lite 0.2.19, off
   yanked versions, and rustls 0.23.47, rustls-webpki 0.103.17, serde_json
   1.0.157 and pulldown-cmark 0.13.6, off their advisories`, the plan's
   Task 1.
3. **`deny.toml`'s `ignore`** (§3.6, :865, `ignore = []`): one entry,
   `RUSTSEC-2020-0168`, with the reason K28 gives (unmaintained, a notice
   with no vulnerability, on macOS alone through `cranelift-jit`'s
   `region`, no safe upgrade). `dependencies.md`'s table of advisories met
   names each of the eleven, whether it reaches Nova, the decision and its
   day (§3.1).
4. **K29, the size** (§3.15 item 1, :1557-1564; §7, :1970-1979; K23): the
   prototype measured 8,570 lines added without `THIRD-PARTY-NOTICES` and
   11,165 with it, against K23's 3,500 to 5,000; the user kept one pull
   request (K29, 2026-12-14), each task its own commits, tests and code,
   and ADR 0069 records the overrun. The final figures are item 37's.
5. **K30, a Security heading in the CHANGELOG** (§8, :2017-2019, "No
   "Security" section: `SECURITY.md:45-46` keeps that heading for fixed
   vulnerabilities"; R23, :2423-2424). The advisories of item 1 reached a
   released `nova`: 0.5.0's lock holds `rustls` 0.23.45, `rustls-webpki`
   0.103.15, `serde_json` 1.0.151, `pulldown-cmark` 0.13.4 and `mach`
   0.3.2, and, read against the same database with nothing ignored, a
   twelfth, `RUSTSEC-2026-0381` (`webpki-roots` 1.0.9's emSign ECC Root
   CA - G3; closed by 6.5b's 1.0.12). So `CHANGELOG.md`'s `[Unreleased]`
   gains a Security heading after Fixed (K30, 2026-12-14), seven bullets
   each ending "(6.6, ADR 0069)": the two that reached 0.5.0's `nova`,
   `0381` and `0382`, through `ureq`'s HTTPS to the index and downloads;
   those that touch no Nova, each with its reason, `0346` (a session
   store of an application's own that formats the values with `Debug`;
   neither Nova nor `ureq` writes one, and `rustls`'s own store, which
   both keep, leaves the sessions out of its `Debug`), `0347` (ECH, never
   on), `0348` (brotli, not in the lock), `0349` (a post-quantum key
   share downgraded, where 0.23.45's `ring` provider offers X25519, P-256
   and P-384 alone), `0649` and `0650` (`serde_json`'s `raw_value` paths,
   a feature off here), `0659` (a map keyed by `bool`, none in the
   crates), `0414` and `0433` (wikilinks, off); `mach`'s notice; and the
   versions now. 0.5.0's built programs carry none of these crates.
   `dependencies.md`'s "reaches" cells say the same (the main session's
   ruling (x)); R23 is amended.

### Where the spec is wrong

6. **`forbid` and `logos`'s feature** (§2.2, :314-316; §3.3, :716-735 and
   :745-747; §5's mutant "`logos`'s feature removed (the build fails under
   `forbid`, unverified here)"; §9 risk 4). The derive writes no
   `read_byte_unchecked` for Nova's grammar, so `#![forbid(unsafe_code)]`
   builds in `nova-lexer` without the feature, with no warning. What the
   feature buys is the rest: without it, `nova-lexer`'s object code holds
   `logos`'s own generic unchecked code (`<str as
   Source>::slice_unchecked`, a `ManuallyDrop` take), and with it the
   checked `Source::slice` alone. So §5's mutant survived, and the main
   session's ruling (a) added `nova_lexer_takes_logos_with_forbid_unsafe`
   to `security.rs`, which reads `nova-lexer`'s manifest and fails without
   the feature; the manifest's comment, `unsafe.md` and ADR 0069 say what
   the feature buys and claim no lint error. The lock does not change (§3.3
   holds). Its cost, by §3.3's measures: the lexer's bench +3.56% (the
   median of seven interleaved medians, 366.19 to 379.22 µs; +3.28% a byte,
   the input 81 bytes longer), `nova parse --dump-tokens` over std's 26
   sources +6.8% with identical dumps, and `selfhost.rs` +0.9% (four
   interleaved runs each, medians 209.47 and 211.34 s): under R5's 10%, so
   not the user's question.
7. **The JSON round trip** (§3.7 target 2, :992-996, "the round trip gives
   `t` back"; R12). `std/json` documents an object's member order as
   unspecified, which a per-process hash seed and the insertion order make
   it, so `stringify(parse(t))` gives `t`'s members in another order now
   and then: the target failed in about 30% of runs, 13 inputs over both
   seeds, each the same value reordered (the prototype's finding F-1, not
   Nova's). The main session's ruling (m): the round trip compares values,
   member order free, by a comparator in `fuzz.rs` that reads `t` and `u`,
   both `stringify`'s output, into trees with numbers and strings kept as
   their texts and an object's members compared as a sorted list; a
   duplicate key in `stringify`'s output fails, and so does a `differs`
   with the same text twice; no `serde_json`, for R12's reasons. 30 runs of
   the target then passed, 8 of them reading some input back in another
   order; the 13 inputs replayed 200 times each, 67 reordered, none
   failing.
8. **Four duplicates, not five** (§2.3, :365-369; §3.6, :909-910; §4, "five
   duplicates warned"). `cargo-deny` 0.22.3 warns of `bitflags`,
   `hashbrown`, `syn` and `windows-sys`: `getrandom` 0.3.4 is a
   dev-dependency's, and `multiple-versions-include-dev` is off by default
   (the main session's ruling (j)).
9. **`serde_derive` is build-time only** (§2.3, :382, "All four are in
   `nova`, the runtime and the playground"): `serde`, `serde_core` and
   `pin-project-lite` are; `serde_derive`, a proc macro, is not (ruling
   (w)). §2.3's counts are right: the dependency table's 231 rows give each
   of them.
10. **The fallback licence text** (§3.5, :823-826, "the Apache-2.0 text as
    cranelift-codegen 0.105.4 ships it"): `cranelift-codegen`'s text
    carries the LLVM exception. Each crate without a file takes the
    commonest text its licence ships with in the set, named:
    `codespan-reporting` gets `ahash`'s Apache-2.0 (ruling (i)). The three
    crates are §2.3's.
11. **§3.10's tag comments and how the commits were read** (§3.10, :1349,
    `# v4.x.y`, and :1380-1393; §4 item 4; §6 item 8; K21's fourth step).
    `gh api` was refused for every action's repository (HTTP 403, "GitHub
    access to this repository is not enabled for this session"), and not
    worked around; the commits were read by anonymous `git ls-remote` of
    each public repository, the six of §2.5 the same commits CI resolved.
    No release tag was read for the six old actions, so their comments name
    the major tags read, `# v4` and `# v2`; `Swatinem/rust-cache`'s `v2` is
    an annotated tag, pinned at the commit it names, `d1527c8f...`;
    `actions/download-artifact`'s, which the research did not read (§2.5,
    :465-466), is `d3f86a106a0bac45b974a628896c90dbdf5c8093`;
    `dtolnay/rust-toolchain`'s comments read `# stable, read 2026-12-13`
    and `# 1.78, read 2026-12-13`. For the two new actions (:1386-1387,
    "the latest release of the current major"), `actions/cache` takes
    v6.1.0 (`55cc8345863c7cc4c66a329aec7e433d2d1c52a9`), the newest release
    of its newest major, and `actions/attest-build-provenance` v4.2.2
    (`4d101475d8b20a2381f78447822ac1eab6504dd8`) (ruling (s)). 62 pins and
    one local call, as §3.10 counts them: `actions/checkout` 20,
    `setup-node` 5, `upload-artifact` 6, `download-artifact` 3,
    `dtolnay/rust-toolchain` 13 and 1, `rust-cache` 11, `actions/cache` 2,
    `attest-build-provenance` 1. The nine refs were read again the same way
    on 2026-12-16, as the plan was written, each the same commit (the main
    session's ruling (ad)).
12. **`cargo-deny` and a local database** (§4 item 2, :1668-1669, "the
    flags that point it at a local copy per the pinned version, unverified
    here"; §6 item 6). 0.22.3 has no such flag: its advisories read the
    database named by a `db-path` in the configuration, so the prototype
    ran them with a copy of `deny.toml` holding one, outside the committed
    file, which has none. The rest of §3.6's keys hold for 0.22.3 as
    written (licences, bans and sources pass; the old `/` form and `OR`
    expressions pass as §3.6 says; `wildcards = "deny"` with
    `allow-wildcard-paths` raises nothing, so §3.6's fallback to `warn`,
    :912, is not needed). 0.22.3 declares Rust 1.95.0, which CI's stable
    builds (§3.8, :1254-1257).
13. **The network steps** (§4, :1652-1657, "No other step of the prototype,
    the plan or its tasks uses the network"). The main session's steps for
    K25 to K28 on 2026-12-13 were outside §4's four steps too, each on the
    user's word and logged: the four updates against crates.io, their
    `cargo fetch --locked`, the new packages' index entries and Rust 1.78's
    online check. One more use, unlogged, was found when the plan was
    written: prototype part 1's Rust 1.78 check named the toolchain
    `1.78.0`, and rustup installed that toolchain from the network on
    2026-12-14 (its log: "syncing channel updates for 1.78.0", "downloading
    3 components"), outside K21's four steps and unlogged at the time. It
    fetched a toolchain, no crate, database or repository content. The main
    session removed it again on 2026-12-16 and turned rustup's auto-install
    off in its shells; the plan's env file exports `RUSTUP_AUTO_INSTALL=0`,
    so that a command naming a toolchain that is not there fails instead of
    downloading it, and its commands name the existing `1.78` alone (the
    main session's ruling (ab); the plan's decision 75). ADR 0069 §14
    states it.

### Where the spec is silent, and what the prototype chose

14. **The `unsafe` tables** (§3.2, :643-699; §3.3, :741): the crates' lints
    are a table of their own under `<!-- inventory: crate lints -->`, its
    columns crate, root, lint and why, 24 rows (ruling (c)); the tests
    table has no `#[no_mangle]` or `allow(unsafe_code)` column, test code
    having none (ruling (d)); the scanner reads a file under
    `#![cfg(test)]` as test code and skips `()` and `[]` to an item's body
    (ruling (f)); its counts equal §2.2's on every file (outside tests 22
    files, 180 blocks, 99 `unsafe fn`s, 1 `unsafe impl`, 2 `unsafe fn`
    types, 120 `#[no_mangle]`, 2 `extern` blocks, 3 `transmute`s; in tests
    15 files and 494, 466 blocks and 28 functions), the research's script
    and the Rust scanner agreeing. The inventory test takes 0.85 to 1.07 s
    in a debug build, "well under a second" (:697-699) by a little more
    (ruling (e)).
15. **The citations test** (§3.1, :548-550): beyond a backticked
    `path::name` and a path with a known extension, it reads line numbers
    and ranges (`:N`, `:N-M`, each within its file), directories, and bare
    names with a cited extension; it reads `SECURITY.md` too, which cites
    the pages; a `fn name` must be defined outside comments and strings.
    0.47 to 0.50 s.
16. **The workflows' test** (§3.9, :1329-1345; R30, its eight rules): rule
    7 stays in `install_scripts.rs`'s `pack_copies_what_release_yml_packs`,
    the pack check not repeated (rulings (l), (s)); beyond the eight,
    `dtolnay/rust-toolchain`'s `toolchain:` input equal to its branch, one
    commit for each action and tag, local calls to workflows that exist,
    the tag comment's form, the two checking jobs' commands exactly (the
    inventory's `--check` among them), their cache key by the version, both
    on Ubuntu, `publish`'s own `if`, and the three raised jobs' blocks
    present; and, by the main session's ruling (q), `attest` downloading
    exactly what `publish` downloads, to the same path, and attesting the
    glob `publish` releases, read from `publish`'s `gh release create`.
    What it cannot see: every use of an action moved together to another
    well-formed commit, which GitHub's set-up checks (ruling (r)).
17. **The fuzz targets' counts and seeds** (§3.7, :966-969, "the figures
    below are the starting points"): front end 2 × 4,000 soups with 666
    mutations of std's sources and the deep and hostile sets, 4,920 inputs
    a seed; JSON 2 × 2,000; regex 2 × 1,000; request heads 2 × 2,000;
    response heads 2 × 300; URLs 2 × 1,000, the programs at twice the
    starting counts, the front end at its bound. The proptests' seeds
    (:1222) are `0x0006_0006_5EED_0701` (the lexer's) and `_0702` (the
    parser's); std's 26 sources (:973) are every `.nova` under `std/`,
    `std/*/lib.nova` giving 21 (ruling (p)).
18. **The front end's depth oracle** (§3.7 target 1, :981-983): the limit
    is written out, 128 (ADR 0052), not read from `nova_parser::MAX_DEPTH`,
    which a mutant raising it would move along (found by that mutant, in
    the prototype).
19. **Two mutants the targets cannot see** (§5, :1828-1831): the runtime's
    `MAX_HEADER_COUNT` raised to 1,000 alone fails the response-head target
    but not the request-head target, std's `parse_request_head` holding the
    limit itself; `RESPONSE_MAX_HEAD_BYTES` raised alone fails neither,
    std's `CLIENT_HEAD_BYTES` still capping the head; each is caught with
    std's check raised too. Accepted as defence in depth, named in ADR 0069
    (ruling (n)). And the JSON target's call site taking any difference,
    which a correct std never shows (ruling (r)).
20. **The canary on Linux** (§3.7, :1202-1205; §6 item 5): with the connect
    rule taken out, the canary's one connect went to `0.0.0.0:<port>`,
    accepted by the program's own `127.0.0.1` listener, the program
    stopping before its first input; under `strace`, every connect of the
    ten programs went to `127.0.0.1`, with no DNS. macOS and Windows are
    the pull request's CI's.
21. **`crossbeam-channel`'s `LICENSE-THIRD-PARTY`** (§3.5's `NOTICE` files
    and R7): left out of the notices, its four texts covering
    `examples/matching.rs`, `tests/golang.rs` and `tests/mpsc.rs`, none
    compiled into Nova (ruling (h)); `dependencies.md` says so.
22. **The user's words in ADR 0069** (§8, :1983-1985, "K1 to K24 quoted"):
    K1 to K30, in Thai as given, byte for byte, as ADRs 0063 to 0068 quote
    theirs (ruling (t)).
23. **The pages' days** (§3.1, :541, "each opening with the commit and date
    it describes"): a page cannot name its own commit, so each names
    `main`'s `1b267032` and its own day, which the plan's `redate.sh`
    writes at the plan's Task 7 as §8's notes take theirs (:2048-2049;
    ruling (u)). The records name other repositories' commits where those
    are the subject, the advisory database's `9af89d8d` and the actions'
    pins (the spec's header, :13-16; ruling (v)).
24. **`RUSTSEC-2026-0346`'s cell** (§3.1's advisories table): written from
    `rustls` 0.23.45's source, its in-memory store's `Debug`
    (`handy.rs:183-189`) and its default (`client_conn.rs:530-542`), and
    from `ureq` 3.2.1's and Nova's sources, which write no store of their
    own (ruling (x)).

### The plan's cut, and its departures

25. **The cut in blocks** (§7, :1936-1979): the plan's Tasks 1 to 8 are
    §7's items 3 to 10, one commit a task, the review's fixes Task 9; Tasks
    2, 3, 4 and 6 a tests block and a code block, Task 7 a tests block and
    a docs block, Tasks 1, 5 and 8 one block each: thirteen blocks. Item
    7's files are all tests (`fuzz.rs` and the two proptest files), so it
    is one block, `t5-tests`, with no code block (the main session's ruling
    (y)). Each ruling's forward commit in the prototype ((a), (m), (q), and
    (u) with (x)) is folded into the task whose files it changes.
26. **`THIRD-PARTY-NOTICES` is generated, not carried** (§3.5; §7 item 5):
    the plan's Task 3 writes it with `bash .github/scripts/inventory.sh`
    after its code block, offline, and the task's commit holds it: 2,595
    lines, 129,728 bytes, 64 texts, sha256
    `b0143910a018cea790211d33cdd21f99fe5a3415178da2cf84dc0b98225ca487`, the
    prototype's byte for byte.
27. **The lock's step at its commit, and K25 to K28's lines** (§3.12,
    :1486-1496; §4 item 3, :1671-1674; §7 item 3; K21): as §3.12 says, the
    main session runs its step again on the day the plan's Task 1 commit is
    made, before the block: it reads the index entries of the eight
    packages the block moves (`yanked`, `rust_version`, and the checksum
    against the block's lock line: §3.12's four and K25 to K28's `rustls`,
    `rustls-webpki`, `serde_json` and `pulldown-cmark`), runs §3.12's two
    commands on this spec's lock, which must then be the prototype's first
    lock commit's, §3.12's eight lines, and restores the lock; a target
    yanked that day goes to the user. K25 to K28's updates are not run
    again: the block carries their lines, each read against its index
    entry, so the executor runs no `cargo update` and reaches no registry;
    `--locked` refuses any other lock, and each task checks the sha256. The
    yank flags and advisories of the pull request's day are also its
    Advisories run's (`yanked = "deny"`), and a finding there goes to the
    user (K13). The main session's ruling (ae).
28. **The reds** (§5, :1703-1706: each test seen to fail before its code, a
    mutant showing its red, or the plan saying that none does). Item 3 (the
    lock) has no test: its red is `cargo-deny`'s advisories with Task 3's
    `deny.toml`, run outside the tree, failing at this spec's commit (ten
    vulnerabilities and four yanked versions) and passing after the block.
    Item 4's tests fail on the missing page and the missing feature; the
    scanner's six units and the lint reader's pass before the code, being
    `security.rs`' own. The prototype's run with the scanner stubbed failed
    four of the units and the lint reader's (§5's "red before the scanner"
    holds there for those five) and passed two: the unit on comments and
    literals, which asks for no marks, and the unit on test paths, whose
    rules the stub left. A mutant shows each of the two red at the plan's
    last commit, raw strings not blanked and `benches/` not read as test
    code, the second the plan's own. Item 5's fail on the missing release
    file and page, eight of `install_scripts`' ten and two of `security`'s
    twelve; its licence reader's unit, a parser over fixed strings, passes
    before the code, and a mutant the plan added shows its red (the old `/`
    read as `AND`). Item 6's do not compile before the code
    (`may_connect_to` and the `#[cfg(test)]` switch they call are the
    code's), so each test's own red is the prototype's run against stubs
    and its ten mutants. Item 7's pass at once, their subjects there (§5
    item 2 says so), and the mutants are their red. Item 8's test fails on
    the old workflows with 72 breaches of its rules, as the prototype saw
    it, and none of item 8's tests passes before the code; item 9's
    citations test fails on the missing threat model and `unsafe.md`'s five
    bare names, and its span reader passes before the pages, being the test
    file's own, its red the prototype's code mutants.
29. **Two days the cut keeps** (§3.1, :541; §8, :2048-2049): `unsafe.md`'s
    first form, in item 4, opens "as of 2026-12-14", and
    `dependencies.md`'s, in item 5, the same, the prototype's days for
    those tables; item 9 (the plan's Task 7) rewrites both openings with
    the placeholder its `redate.sh` dates. The records' own days, and the
    three pages', are the day of the commit that writes them; 21 places,
    history kept.
30. **No browser test on the plan's machine** (§4's Playground and Browser
    jobs, :1631-1634): 6.6 changes nothing those tests read but
    `nova-lexer`'s checked reads, whose effect on the playground the
    prototype measured by its wasm's size (item 35); CI's Playground and
    Browser jobs run them.

### The main session's rulings

31. **Rulings (a) to (x)** stand in the items above where each changes what
    this spec says (items 5 to 24 and 29), and the plan's decisions 32 to
    55 give each with its day; rulings (ab), (ac), (ad) and (ae), of
    2026-12-16, stand in items 13, 29, 11 and 27, and the plan's decisions
    59 to 62 give them, and ruling (af) keeps the plan's commit's subject
    as §7's item 2 writes it; ruling (ag), on the replay, changes the
    plan's own records check, which now takes the repository's own name,
    `<owner>/nova`, out of a line as it takes a pull request's reference
    (ADR 0069 gives `gh attestation verify` that name, as `SECURITY.md`
    does), and nothing this spec says (the plan's decision 64); ruling
    (ah), of 2026-12-17, keeps ADR 0069's times as the prototype's measured
    runs, each a record and not a check, where items 35 and 36 give each
    source's range, and changes nothing this spec says (the plan's decision
    65); ruling (g), `unsafe.md`'s arguments by area in item 9, is §3.1 as
    written. **Ruling (k):** `inventory.sh` is bash, `sed` and `awk`, and
    only `mawk` ran it on the plan's machine; CI's Dependencies job on
    Ubuntu is its first run under `gawk`, and a failure there is the
    review's fixes'. **Ruling (o):** the sizes went to the user with the
    prototype's figure (K29, item 4).
32. **Ruling (z), the local suite's globs:** the plan runs `cargo test` as
    CI's Test job counts it, in three runs, the third `--test '[!s]*'
    --test 's[!e]*' --test 'se[!l]*'` (`'s[!e]*'` leaves `security` out:
    ruling (b)); before `security.rs` exists the third glob matches no
    target and cargo stops at once, so the base's and the lock's runs take
    two.
33. **Ruling (aa), a load flake of a 6.5b test:**
    `tls::tests::tickets_without_end_leave_a_read_its_deadline` failed once
    in the split's run of the whole library suite at item 6's code
    ("tickets read: Some(0)"; it needs 100 tickets within a 50 ms read
    deadline) and passed in eight runs alone and in the run again. 6.6
    changes no code for it; the plan reruns a failure outside a block once,
    then the test alone five times, and stops if it fails again; CI may
    meet it too (§9's risks).

### Figures against the spec's expectations

34. **The counts** (§2.2, §2.3): every `unsafe` count of §2.2, file by file
    and kind by kind, and every count of §2.3, in the 231-row table (125 in
    `nova`, 27 of them in the runtime, 21 in the playground, 18 build-time,
    74 dev, 11 other, 3 none; the eight licences), as the spec gives them:
    item 8 is about what `cargo-deny` warns of, and item 9 about one
    sentence, not a count.
35. **The lexer, `selfhost.rs` and the playground** (§3.3, :721-735; §4,
    :1617-1633; §6 item 1): item 6's figures; the playground's
    `nova_playground.wasm` 2,371,027 to 2,370,100 bytes, 927 smaller (no
    `wasm-opt`); `selfhost.rs` 73 passed throughout, the prototype's runs
    191.53 to 220.10 s and the split's 214.07 to 261.60 s, sessions apart.
36. **The fuzz binary** (§3.7, :966-969, "toward about 15 s"; §6 item 5):
    about 10 to 16 s here: the prototype's thirteen measured and suite runs
    12.51 to 15.01 s, part 3's three measured ones 13.75 to 15.01 s (front
    end 11.17, JSON 1.66, regex 4.66, request 2.45, response 2.61 and URL
    3.10 s alone), the plan's split's seven 11.15 to 16.18 s and its
    replays' six 9.60 to 11.29 s; about 9% of the JSON inputs parsed, half
    the patterns compiled, 20% of the request heads and 14% of the
    responses accepted; of the URLs 71% refused, 15 to 16% names, 2.5 to
    3.1% outside loopback, 8 to 8.6% to the listener and 2 to 2.7% dropped
    by the generator, each name and outside address refused at once (14 ms
    the slowest), none waiting out its 2 s.
37. **The size** (§7, :1970-1979, "About 3,500 to 5,000 lines"; §3.15 item
    1). Against this spec's commit, the prototype's last tree adds 11,284
    lines and removes 121 in 66 files, 8,689 and 121 without
    `THIRD-PARTY-NOTICES` (11,268 and 8,673 before the main session's last
    two forward commits of records, 16 lines), 7,699 and 121 of them items
    3 to 9's; by file, against §7's estimates: `security.rs` 2,496 lines
    (700 to 1,000), `fuzz.rs` 2,385 (900 to 1,300), the runtime's variable
    415 added and 5 removed (150 to 220: `resolve.rs` 317, its tests among
    them, and `net.rs` 98 and 5), `inventory.sh` 459 (150 to 250),
    `deny.toml` 58 (about 60), the workflows 244 and 61 (150 to 200; item
    8's 237 and 59, and item 5's pack step in `release.yml` 7 and 2), the
    three pages 1,380 (900 to 1,300: `threat-model.md` 619, `unsafe.md`
    250, `dependencies.md` 511), ADR 0069 778 (600 to 900), and
    `THIRD-PARTY-NOTICES`, apart, 2,595 lines and 129,728 bytes (§2.3's
    estimate, :363, about 95 KB). The plan's thirteen blocks: `t1-deps` 27
    added and 25 removed; `t2-tests` 1,051; `t2-code` 219 and 1; `t3-tests`
    654 and 35; `t3-code` 872 and 2; `t4-tests` 318 and 4; `t4-code` 97 and
    1; `t5-tests` 2,403; `t6-tests` 590 and 3; `t6-code` 237 and 59;
    `t7-tests` 291 and 1; `t7-docs` 992 and 42; `t8-records` 990: 8,741
    added and 173 removed as commits, 52 of each rewritten by a later
    block, and 10,186 lines of patch. K29 kept one pull request at this
    size.
38. **The tests** (§5; §4's Test job): 28 new tests in the workspace, two
    new test binaries: nine in item 4, four in item 5
    (`install_scripts.rs`' `pack_copies_what_release_yml_packs` among
    them), five in item 6 (§5's four and the child test, a test of its
    own that does nothing unless the variable is set), seven in item 7
    (six targets and the comparator's unit test), one in item 8 and two
    in item 9. `cargo test --workspace` on the plan's machine from 2,979
    passed to 3,007, 117 result lines to 119, the IPv6 test the one
    failure; none is limited to a system, so CI's Test job counts 28 more
    on each.
39. **Times of the checks** (§3.2, :697-699; §3.8, :1257-1258, "minutes
    (unverified here)"; §6 items 2, 4 and 6): `cargo-deny` 0.22.3 built in
    1 min 41 s on four cores; `inventory.sh` 6.3 to 6.7 s, its `--check`
    about 7 s; the `unsafe` inventory's test 0.85 to 1.07 s and the
    citations test 0.47 to 0.50 s in a debug build; Rust 1.78's check
    clean, 21.75 s online on the final lock, and offline 33.89 s by cargo
    in the prototype (its 42 s of wall time held rustup's download of the
    toolchain `1.78.0`, item 13) and 38.89 s in the plan's replay.

### The plan's split, its reds and its replays

40. **The split** (§7): a local branch from this spec's commit, one commit
    a block, each block applying with plain `git apply` in order and
    printing nothing; each task's tree the prototype's, Task 3's once its
    notices are written; no added line holds a CR, a NUL, trailing
    whitespace, a backslash-u escape, a local path, a prototype's commit,
    an email, a model identifier or a CI run.
41. **The suite at each commit of the split:** `2979 1 9` at item 3 (the
    lock), `2988 1 9` at item 4, `2992 1 9` at item 5 and `2997 1 9` at
    item 6, 117 and then 118 result lines; `3004 1 9` at item 7, `3005 1 9`
    at item 8 and `3007 1 9` at items 9 and 10, 119 result lines; the IPv6
    test the one failure; `selfhost.rs` 73 passed and 3 ignored at items 3,
    4, 6, 7 and 10; item 10's commit, cut again after the main session's
    last forward commit, changes ADR 0069's text alone, and `security.rs`'
    15 tests passed on it; CI's `clang-18` command 3 passed at
    items 4 and 6, S1 == S2 == S3 12,828,752 and 12,856,536 bytes with the
    debug runtime, N's `.ll` 13,046,383 bytes; the release walk "164
    passed, 11 excluded" at item 6; `inventory.sh --check` passing from
    item 5 on.
42. **The replays:** the plan, its patches inlined, followed step by step
    on a local branch from this spec's commit, every step and commit on
    2026-12-16: from the plan's commit to item 10, then the plan's checks
    and mutants at the last commit, before its review. Each item's tree was
    the split's but for the plan, this amendment and the dated lines, each
    the day written; every red and green as item 28 gives them, and the
    suite and `selfhost.rs` at each item as item 41 gives them, the IPv6
    test the one failure; the lowest disk reading 16,399 MiB. What they
    found was the plan's own text, eleven points: expected lines quoted
    unlike their tools' output, its words on times and on insta, a step's
    missing run, two points of its mutants' script, and its records check,
    which the main session's ruling (ag) fixed (item 31); each is fixed in
    the plan (its decision 66), and none changes what this spec says.
43. **At the plan's last commit,** in its replay: `cargo test --workspace`
    with `RUST_BACKTRACE=1` `3007 1 9`, 119 result lines; `selfhost.rs` 73
    passed and 3 ignored in 185.37 s; `cargo fmt`, both Clippy commands,
    the wasm32 Clippy and `nova fmt --check` clean; Rust 1.78's check clean
    offline in 38.89 s; the manifests and the lock, against this spec's
    commit, as item 2 gives them; CI's `clang-18` command 3 passed, S1 ==
    S2 == S3 12,856,536 bytes with the debug runtime, N's `.ll` 13,046,383
    bytes; the release walk "164 passed, 11 excluded";
    `nova_playground.wasm` 2,370,100 bytes; `inventory.sh --check` passing;
    `cargo-deny`'s licences, bans and sources ok with four duplicates
    warned, and its advisories ok against the database of 2026-12-11; of
    the 152 mutants 150 as expected, and the other two caught as well, by
    the build and by the comparator's unit test, which the plan's script
    then named otherwise (its decision 66), in 1,567 s in all; the fuzz
    binary 10.66 s in the suite. The plan's two more (item 28), run once
    each at that commit on 2026-12-17, were caught as expected: 154 in all.
