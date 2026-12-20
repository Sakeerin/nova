# Phase 6.7a: `missing_docs` on every library crate

- **Date:** 2026-12-19. **Status:** approved by the user on 2026-12-19,
  with R1 to R15 (§11), their answers on R10 and R7 quoted there.
- **The user's decisions** that bind 6.7a, all of 2026-12-19, L1 to L8,
  each quoted in §11 with this spec's own recommendations, R1 to R15,
  for the user to approve or change. L2, L3 and L4 are 6.7b's; this
  spec records them as decisions taken and builds nothing on them.
- **What 6.7 now is** (L1): three pull requests, in order, where the
  plan has two (`docs/phase-6-plan.md:808-832`): **6.7a**, Rust's
  `missing_docs`, this spec; **6.7b**, the error index, the link in each
  diagnostic and the language server's, and `std/dom` in std's
  documentation; **6.7c**, the references (the language, the CLI,
  `nova.toml`), which were the plan's 6.7b. ADR 0070 records the split
  (§8).
- **Branch:** `claude/loving-archimedes-frtf5q-67a` (R1), from `main` at
  `07027df9` (6.6 merged at `e5901d9c`, ADR 0069, then five Dependabot
  updates of `tools/vscode-nova` and their inventory line). Nothing is
  pushed without the user's word.
- **The records' rule:** every record this pull request writes names
  `main`'s commits only, by 8 characters; pull request numbers are
  allowed; no local or scratch path, no person's name or email, no model
  identifier; the user is "the user".
- **Inputs:** `docs/phase-6-plan.md`'s 6.7 (`:808-832`), gate item 3
  (`:54-58`), §2 item 3 (`:192-205`), §3 decision 6 (`:331-337`), the
  order (`:395-398`) and risk 5 (`:976-979`); ADR 0062's decision 6
  (`docs/adr/0062-phase-6-scope.md:157-162`); `CONTRIBUTING.md:46-52`;
  `docs/stability.md:65-66`; the 6.6 spec and ADR 0069, whose shape this
  one keeps; the research of 2026-12-19 at `07027df9`, read-only, with
  one offline `cargo check` of the workspace's library targets in a
  scratch worktree of that commit (Linux, stable rustc 1.97.0 from
  `rust-toolchain.toml`), and probes of the lint on toy files under
  stable and 1.78. What it could not check is marked "unverified here",
  and §6 and §4 say who checks it, when, and with what.

## 1. What 6.7a delivers

The plan's 6.7a opens with "`missing_docs` on every library crate, its
gaps filled" (`docs/phase-6-plan.md:810-811`), the part of gate item 3
that reads "`missing_docs` denied on every library crate" (`:55-56`).
With L1 to L8, 6.7a delivers:
1. **`#![deny(missing_docs)]` at the root of all 22 library crates**
   (L5): the 21 `src/lib.rs` under `crates/` with a library and
   `std/lib.rs`, the three unpublished libraries, `nova-bundler`,
   `nova-test` and `nova-playground`, among them (§3.1). `nova-cli` and
   `nova-bench-http`, binaries alone, are untouched (§3.7).
2. **The 755 gaps filled** that rustc reports today, mostly one line per
   field and variant, saying what it holds (L6, §3.2), and any the
   Windows and macOS legs add (§3.3). No item's visibility changes (L8,
   §3.8).
3. **A test holding the attribute,** `every_library_denies_missing_docs`
   in `crates/nova-cli/tests/security.rs`, on 6.6's root reader: every
   library root denies the lint, and no other attribute in a library's
   sources names it (R4, §3.5).
4. **rustdoc in CI** (L7): `cargo doc --locked --workspace --no-deps`
   under `RUSTDOCFLAGS=-D warnings`, a step of the Clippy job on its
   three systems (R6), so a broken intra-doc link fails; the warnings
   rustdoc finds in today's docs fixed first (R10, §3.6).
5. **The review** (L7): the plan's fresh reviewer reads every new doc
   line against the code (§5).
6. **ADR 0070,** for 6.7a and L1's split; the plan's 6.7 entry amended
   for L1; `CONTRIBUTING.md`, the CHANGELOG and the dated notes (§8).

**What changes, and what does not.** No change to the language, std,
the CLI, any diagnostic or any dump; no new crate, tool, action, target
or lock line (plan §5, `:917-920`). The Rust crates gain doc comments
and one attribute each; their API is not promised
(`docs/stability.md:65-66`) and does not change (L8). A local `cargo
build` of a library now fails on an undocumented public item, where
today nothing warns (§9 risk 4). CI gains one step on three systems and
one test. N, in `selfhost/`, is untouched: a Rust doc comment is
nothing N ports (`CONTRIBUTING.md:54-66` covers behaviour and
diagnostics).

## 2. The starting point

Read at `07027df9`. "S0" is the Rust compiler under `crates/`, "N" the
Nova compiler under `selfhost/`.

### 2.1 The crates and their roots

The workspace is `members = ["crates/*", "std"]` (`Cargo.toml:2`), 24
members: 22 with a library, two binaries alone. Each library root opens
with `//!` docs, so the lint finds no crate without them. Root
attributes now:

| Crate | Root | Attributes now | `missing_docs` |
|---|---|---|---|
| `nova-ast` | `crates/nova-ast/src/lib.rs` | `#![forbid(unsafe_code)]` `:15` | 219 |
| `nova-bundler` (unpublished) | `crates/nova-bundler/src/lib.rs` | forbid `:4` | 0 |
| `nova-codegen-cranelift` | `src/lib.rs` | `#![deny(unsafe_code)]` `:17` | 0 |
| `nova-codegen-llvm` | `src/lib.rs` | forbid `:23` | 0 |
| `nova-codegen-wasm` | `src/lib.rs` | forbid `:16` | 0 |
| `nova-diagnostics` | `src/lib.rs` | forbid `:8` | 36 |
| `nova-doc` | `src/lib.rs` | forbid `:6` | 0 |
| `nova-driver` | `src/lib.rs` | forbid `:10` | 8 |
| `nova-fmt` | `src/lib.rs` | forbid `:5` | 6 |
| `nova-hir` | `src/lib.rs` | forbid `:17` | 147 |
| `nova-index` | `src/lib.rs` | forbid `:9` | 27 |
| `nova-lexer` | `src/lib.rs` | forbid `:27` | 96 |
| `nova-lsp` | `src/lib.rs` | forbid `:10` | 0 |
| `nova-mir` | `src/lib.rs` | forbid `:18` | 97 |
| `nova-parser` | `src/lib.rs` | forbid `:25` | 16 |
| `nova-playground` (unpublished; `cdylib`, `rlib`) | `src/lib.rs` | `#![deny(unsafe_code)]` `:15` | 7 |
| `nova-pm` | `src/lib.rs` | forbid `:12` | 29 |
| `nova-resolver` | `src/lib.rs` | forbid `:15` | 45 |
| `nova-runtime` (`rlib`, `staticlib`) | `src/lib.rs` | **none** (`//!` ends `:13`, `use` at `:14`) | 13 |
| `nova-test` (unpublished) | `src/lib.rs` | forbid `:4` | 0 |
| `nova-typeck` | `src/lib.rs` | forbid `:17` | 9 |
| `nova-std` | `std/lib.rs` (`[lib] path = "lib.rs"`) | forbid `:11` | 0 |
| `nova-cli` | `src/main.rs`, binary alone (`Cargo.toml:14-20`) | `#![deny(unsafe_code)]` `:21` | not a library |
| `nova-bench-http` | `src/main.rs`, binary alone, unpublished | forbid `:24` | not a library |

Every `forbid` and `deny` above carries a comment line naming
`docs/security/unsafe.md` (e.g. `crates/nova-ast/src/lib.rs:14`,
`std/lib.rs:10`), except the playground's (`src/lib.rs:15`), and
`unsafe.md`'s table of crate lints (`:129-156`) holds them, through
`every_unsafe_is_in_the_inventory`.

### 2.2 The 755

The research's check: `RUSTFLAGS="-W missing_docs" cargo check --locked
--workspace --lib --all-features --offline`, exit 0, 18.2 s, no other
warning; the 22 library targets, Linux, stable 1.97.0. **755
warnings:** 468 struct fields (fields of struct-like variants among
them), 243 variants, 19 methods, 11 constants, 10 associated functions,
2 functions, 1 enum, 1 struct; no module, trait, type alias, static,
macro or crate.

| Crate | All | Field | Variant | Method | Assoc. fn | Const | Fn | Enum | Struct |
|---|---|---|---|---|---|---|---|---|---|
| `nova-ast` | 219 | 142 | 76 | | 1 | | | | |
| `nova-hir` | 147 | 106 | 41 | | | | | | |
| `nova-mir` | 97 | 84 | 13 | | | | | | |
| `nova-lexer` | 96 | 1 | 92 | 2 | 1 | | | | |
| `nova-resolver` | 45 | 37 | 6 | 2 | | | | | |
| `nova-diagnostics` | 36 | 17 | 4 | 9 | 6 | | | | |
| `nova-pm` | 29 | 26 | | 3 | | | | | |
| `nova-index` | 27 | 17 | 3 | 2 | 2 | | 2 | | 1 |
| `nova-parser` | 16 | 11 | 4 | 1 | | | | | |
| `nova-runtime` | 13 | 2 | | | | 11 | | | |
| `nova-typeck` | 9 | 6 | 2 | | | | | 1 | |
| `nova-driver` | 8 | 8 | | | | | | | |
| `nova-playground` | 7 | 7 | | | | | | | |
| `nova-fmt` | 6 | 4 | 2 | | | | | | |

- **At 0 already, 8:** `nova-std`, `nova-codegen-cranelift`,
  `nova-codegen-llvm`, `nova-codegen-wasm`, `nova-doc`, `nova-lsp`,
  `nova-bundler`, `nova-test`.
- **Four files hold 432, five 501:** `crates/nova-hir/src/lib.rs` 147,
  `crates/nova-ast/src/expr.rs` 106, `crates/nova-mir/src/lib.rs` 94,
  `crates/nova-lexer/src/token.rs` 85, `crates/nova-ast/src/item.rs` 69.
  The four big crates hold 559 (74%).
- **What they look like:** `Token`'s keywords, one per line with no doc
  (`crates/nova-lexer/src/token.rs:7-38`); a documented variant whose
  fields are not (`Ty::Fn { params, ret }`,
  `crates/nova-hir/src/lib.rs:49-53`); the eight `fs` status codes after
  `OK`, whose doc covers `OK` alone (`crates/nova-runtime/src/fs.rs:121-129`);
  `MemberKind` (`crates/nova-typeck/src/lib.rs:90-94`).
- **The plan's heuristic,** "113 of 832 item-level `pub` declarations
  lack `///` ... fields and variants not counted" (`:200-202`), is
  replaced by rustc's count: the lint checks only items reachable from
  outside the crate, so a `pub` item in a private module that is not
  re-exported is not counted, while fields and variants are.

### 2.3 Lints in CI today

- **No `[lints]` or `[workspace.lints]` table** in any manifest; no
  attribute names `missing_docs` anywhere but one assertion in
  `security.rs` (`:1707`), which checks that `#![forbid(missing_docs)]`
  is not read as an `unsafe_code` level. `missing_docs` is
  allow-by-default. `clippy.toml` sets only `large-error-threshold`.
- **Clippy** (`.github/workflows/ci.yml:450-469`), ubuntu, windows and
  macos, stable, with `Swatinem/rust-cache`: `cargo clippy --locked
  --all-targets --all-features -- -D warnings` (`:464`) and the same for
  `--test selfhost` (`:469`). Three legs because a `cfg(windows)` or
  `cfg(target_os = "macos")` region compiles on its system alone
  (`:439-449`). `--all-targets` builds each library's `cfg(test)` build
  too.
- **Playground:** `cargo clippy --locked -p nova-playground --target
  wasm32-unknown-unknown -- -D warnings` (`:406`).
- **MSRV (1.78)** (`:471-559`), no rust-cache (K15 of 6.6): `cargo check
  --locked --workspace` with `RUSTFLAGS: -D warnings` (`:550-552`), and
  the playground for wasm32 the same way (`:557-559`). Library and
  binary targets, no tests.
- **Test** (`:33-163`): `cargo test --locked --workspace --all-features`
  (`:88`) on three systems, which builds every library's `cfg(test)`
  build and runs its Rust doc tests.
- **No `cargo doc` anywhere:** no workflow, script or manifest runs it
  or sets `RUSTDOCFLAGS` (`git grep` over `.github/`, the manifests,
  `CONTRIBUTING.md` and `docs/releasing.md`). `release.yml`'s
  `std-docs` job runs `nova doc --std`, Nova's generator, not rustdoc.
  The 1,176 doc lines in the libraries that hold intra-doc-link-shaped
  text (`` [`…`] ``, by `git grep`, a heuristic) have never been
  checked by rustdoc in CI.

### 2.4 What the records say

- `CONTRIBUTING.md:52`: "All public items have rustdoc", a rule nothing
  enforces (§2.2). `:48-50` names the two Clippy commands.
- The plan's decision 6: "Rust, by `missing_docs`, denied through
  clippy's `-D warnings`" (`:333-334`); ADR 0062's decision 6:
  "`missing_docs` on the Rust library crates" (`:159`).
- The plan's 6.7 question "`nova-cli` and the lint" (`:832`), answered
  by L5.
- `docs/stability.md:65-66`: "The Rust crates (`nova-*` on crates.io),
  published so that `cargo install nova-cli` works; their API changes
  with every release."

## 3. The design

### 3.1 The attribute (L5)

- **Form and place:** in each of the 22 library roots, directly after
  the `unsafe_code` attribute (or, in `nova-runtime`, after the `//!`
  docs, `crates/nova-runtime/src/lib.rs:13`), before any item, with a
  one-line comment, as 6.6's attributes stand (R2):
  ```rust
  // No `unsafe` in this crate (docs/security/unsafe.md).
  #![forbid(unsafe_code)]
  // Every public item has a doc comment (ADR 0070).
  #![deny(missing_docs)]
  ```
- **`deny`, not `forbid` or `warn`:** L5 chose `deny`. `warn` would hold
  only under `-D warnings`, in CI, as the plan's decision 6 has it; `deny`
  fails a plain `cargo build` too, and the MSRV job's check without
  further flags. `forbid` would refuse any inner `allow`, which §3.5's
  test refuses anyway in the libraries' sources.
- **Where it reaches:** a root's attribute covers its library target and
  that library's `cfg(test)` build (the research's probe: a lib built
  with `--test` warns as the lib does), so the Test job and Clippy's
  `--all-targets` hold it on three systems; MSRV holds it under 1.78 (the
  lint is old; the probe ran under `rustc +1.78` with the same output);
  the Playground job holds `nova-playground` on wasm32. Integration tests
  (`tests/*.rs`), benches and `build.rs` are crates of their own, which
  the attribute does not reach (§10).
- **No `[lints]` table** (L5: at the root): a `[workspace.lints]` entry
  would reach tests, benches and the two binaries unless each opted out.
- **The unsafe test is unaffected:** `root_lint` reads `unsafe_code`
  alone (`security.rs:753-766`), as `:1707` already shows.

### 3.2 The doc style, by item kind (L6)

One rule over all: say what the item holds or does, in the code's own
terms, in one line where one line does it; name a spec, ADR or the
master spec's section where the rule behind it is not plain from the
code (L6). No code block, no indented block (each would become a Rust
doc test, §3.4), no promise beyond `docs/stability.md:65-66`.
- **A field,** a struct's or a struct-like variant's: one line, what it
  holds; its unit, its order, or who sets it, if the type does not say:
  `Ty::Fn`'s `params`, "The parameters' types, in order."; `ret`, "The
  return type." (`crates/nova-hir/src/lib.rs:51-52`).
- **A variant:** one line, what it stands for; a tuple variant's line
  names its payload: `Token::Let`, "The keyword `let`."
  (`crates/nova-lexer/src/token.rs:7`).
- **A method, associated function or function:** one line on what it
  returns or does; a second for its errors or panics where it has them;
  at most three (the research's estimate; §6 counts them): `Span::new`
  (`crates/nova-diagnostics/src/lib.rs:30`).
- **A constant:** what its value means and where it is read; a run of
  constants that share one meaning, as `fs`'s codes
  (`crates/nova-runtime/src/fs.rs:121-129`), one line each naming its
  case, the shared paragraph kept on the first.
- **An enum or struct:** one line on what it is; `MemberKind`, "Whether
  a member is a field or a method." (`crates/nova-typeck/src/lib.rs:91`).
- **The crate doc:** every root has `//!` docs already; none changes but
  where rustdoc's check finds a warning in it (§3.6).
- **Intra-doc links** (`` [`Ty`] ``) are welcome where they name an item
  the reader would look up, since rustdoc now checks them (§3.6); a link
  from a public item's doc to a private one is not (rustdoc's
  `private_intra_doc_links`, from memory, unverified here).

Estimate: 711 one-line fields and variants, and 44 other items at one
to three lines, about 800 to 850 lines of `///`, and 44 lines of
attributes and comments; §6 measures it by crate.

### 3.3 Per target: Windows, macOS, wasm32, `cfg(test)`

The lint runs per target, and the research's count is Linux's library
build alone.
- **Windows and macOS:** by text, the platform-gated public items of the
  libraries are `nova_runtime::jit` and its `lookup`, Linux's alone
  (`crates/nova-runtime/src/lib.rs:63-68`, `jit.rs:33`), and
  `nova_runtime::signal::console_handler`, Windows' alone
  (`signal.rs:150-151`); all three carry `///`. The other
  `cfg(windows)`/`cfg(unix)`/`target_os` lines in the libraries gate
  private items or code inside bodies (`git grep`; unverified by a
  build). So the two legs are expected to add nothing; **Clippy's
  windows and macos legs are what check it**, on this pull request
  (§4), and what they report is fixed in the review's fixes with the
  count recorded in ADR 0070.
- **wasm32:** `nova-playground`'s `abi` module is private and wasm32's
  alone (`src/lib.rs:17-18`); its four exported functions carry `///`
  (`src/abi.rs:56-58`, `:69-71`, `:86-88`, `:128-130`). The Playground
  job and MSRV's wasm32 check hold it.
- **`cfg(test)`:** a `#[cfg(test)] pub` item reachable from the crate
  root would warn only in the test build, which the research did not
  check. By text there is one, `Checked::items`
  (`crates/nova-typeck/src/check/items.rs:166-167`, re-exported by
  `lib.rs:24-27`), and it carries `///`. The prototype checks
  `--all-targets` (§6 item 1).

### 3.4 Generated code

- **logos:** `#[derive(logos::Logos)]` is on `RawToken`, private
  (`crates/nova-lexer/src/lib.rs:654-658`); the derive writes impls,
  which the lint does not check. The research's 755 hold no warning in
  generated code.
- **`macro_rules!`:** one macro writes public items, `rt_funcs!`
  (`crates/nova-mir/src/lib.rs:159-181`), and it passes each variant's
  doc through (`$(#[$doc:meta])*`); the enum and `ALL` carry `///` in
  the macro. None of `nova-mir`'s 13 variant warnings is in it
  (`lib.rs:139-141`, `:1131-1148`, `:1355-1367`). A variant added later
  takes its `///` at the call (`:183-…`).
- **`include!`:** none in the libraries (`git grep 'include!('`);
  `std/lib.rs` uses `include_str!`, which makes strings, not items.
- **Doc tests:** rustdoc makes a Rust doc test of every fenced block
  without a language other than Rust, and of every indented block; the
  rule of §3.2 adds neither, so the Test job's doc-test count does not
  change (§6 item 6 checks it).

### 3.5 The test (L5)

**`every_library_denies_missing_docs`,** in
`crates/nova-cli/tests/security.rs` beside the root reader it reuses
(R4):
- **Its roots:** `crate_roots` (`:681-749`), which reads the workspace's
  members and each manifest's `[lib]`/`[[bin]]`, gains each root's kind,
  library or binary; `every_unsafe_is_in_the_inventory` ignores it. A
  library added later is found the same way and must deny the lint.
- **Its reader:** `unsafe_code_level` (`:328-344`) and `root_lint`
  (`:753-766`) take the lint's name as an argument, `unsafe_code` for the
  unsafe test, `missing_docs` for this one; they already read only inner
  attributes, through `blank`, so an attribute in a comment or a string
  is not read (`:1705`).
- **Rule 1:** each library root's inner attributes naming
  `missing_docs` are exactly `deny`. `warn`, `allow`, `forbid` or none
  fails, naming the crate and the root.
- **Rule 2:** in a library's sources (its root's directory's `.rs`
  files, test code aside as the unsafe scan finds it, by `test_code`,
  `:246`, and `under_tests`, `:440`), no attribute but the root's names
  `missing_docs`: no `#[allow(missing_docs)]`, inner
  `#![warn(missing_docs)]` in a module, or `cfg_attr` holding one (the
  reader `allows_under_a_condition`, `:348-362`, takes the lint's name
  too; `#[expect]` is past 1.78 and refused by MSRV anyway). So the
  root's `deny` is the only word on the lint, and no item is excused
  quietly.
- **The binaries** are not read (L5: untouched).
- **Its unit:** `a_root_lint_is_read_from_its_inner_attributes`
  (`:1695-1710`) gains `missing_docs` cases: `#![deny(missing_docs)]`
  read as `deny`, one in a comment as `none`, `#![forbid(unsafe_code)]`
  beside it unread.
- **Seen red first** (R5): it lands before the docs, with a list,
  `NOT_YET`, of the 14 libraries still to be documented; a library on
  the list must not deny the lint yet (so the list cannot go stale), one
  off it must. Each crate commit (§7) takes its crates off; the last
  removes the list. Its red: before the first commit's eight attributes,
  the eight roots named.

Size: about 80 to 120 lines, the reader's change included.

### 3.6 The rustdoc check (L7)

- **The command:** `cargo doc --locked --workspace --no-deps` with
  `RUSTDOCFLAGS: -D warnings` in the step's `env:`, so every rustdoc
  warning fails, as `RUSTFLAGS` does for MSRV (`ci.yml:550-552`).
- **Where (R6):** a step of the Clippy job, after its two Clippy runs,
  on ubuntu, windows and macos. It shares the job's cache and the
  dependencies' check builds (Clippy builds them with plain rustc; only
  the workspace's crates go through `clippy-driver`, from memory,
  unverified here), and it reads each system's `cfg` regions, as Clippy
  does (`:439-449`). No new job, action or tool: rustdoc ships with the
  toolchain the job installs.
- **What it catches,** rustdoc's warn-by-default lints, from memory, to
  be listed in the prototype by the toolchain's `rustdoc -W help`:
  `broken_intra_doc_links`, `private_intra_doc_links`,
  `invalid_codeblock_attributes`, `invalid_html_tags` (a bare `Vec<T>`
  outside backticks), `invalid_rust_codeblocks`, `bare_urls`,
  `redundant_explicit_links`. Allow-by-default and not turned on:
  `missing_crate_level_docs` (every root has `//!`),
  `unescaped_backticks`, `private_doc_tests`; `missing_doc_code_examples`
  is nightly's.
- **What it does not check:** whether a doc is true; that is the
  review's (L7, §5). Private items' docs in the libraries, which rustdoc
  does not render without `--document-private-items`.
- **The binaries** (R7): `cargo doc` documents a binary's private items
  by default (cargo's documented default, from memory, unverified here),
  so the step also checks the links in `nova-cli`'s and
  `nova-bench-http`'s docs (23 doc lines with a link-shaped text in
  them, by `git grep`). It runs `nova-cli`'s build script, which in a
  debug build embeds no runtime (`crates/nova-cli/build_support.rs:14-21`),
  so no nested runtime build.
- **Today's warnings** (R10): no rustdoc has checked these docs in CI
  (§2.3), and some will fail: the runtime's crate doc links
  `` [`gc`] `` and `` [`gc::alloc`] `` (`crates/nova-runtime/src/lib.rs:11-12`),
  a private module (`:49`), which `private_intra_doc_links` reports
  (from memory). The prototype runs the check on `07027df9` first and
  counts them by lint and crate (§6 item 4); 6.7a fixes them in a commit
  of their own (§7), each a doc-comment change. If they exceed about 100
  warnings or 200 changed lines, the figures go to the user before the
  plan.
- **Time:** unmeasured; the prototype measures it cold and after a
  `cargo check` on Linux (§6), and this pull request's Clippy logs on
  three systems (§4).
- **MSRV** (R8): not under 1.78. The lint itself runs there (§3.1);
  rustdoc's lint set moves with its version, nobody builds these docs
  with 1.78 (docs.rs uses its own nightly), and the MSRV job is cold each
  run (K15 of 6.6).
- **Held by** the workflows' test (R9):
  `the_workflows_are_pinned_read_only_and_wired` (`security.rs:2274`)
  gains rule 9: `ci.yml`'s `clippy` job runs `cargo doc --locked
  --workspace --no-deps` with `RUSTDOCFLAGS: -D warnings` in its step.

### 3.7 `nova-cli` and `nova-bench-http` (L5)

Untouched. Both are binaries with no library (`nova-cli`'s
`Cargo.toml:14-20`, `[[bin]] nova`; `nova-bench-http` likewise, `publish
= false`), so the gate's "every library crate" (`:55-56`) does not name
them. And the lint reaches no item in them: `missing_docs` checks the
items reachable from the crate's root, and in a binary those are the
`pub` items of `pub` modules and the root's own (the research's probe,
on stable and 1.78); `nova-cli`'s modules are all private
(`src/main.rs:23-28`) and its root has no `pub` item, nor has
`nova-bench-http`'s. Its `pub` items (`bundle.rs`, `dev/server.rs`,
`cmd/run.rs` among them) are crate-internal; the attribute there would
find nothing and hold nothing. The prototype confirms it by a check of
both with `-W missing_docs` (§6 item 1), now that a debug build of
`nova-cli` is known to build no runtime (§3.6).

### 3.8 Visibility (L8)

No item's visibility changes, even where a `pub` item has no user
outside its crate: the doc says what it holds, as for any other.
**Held by** a rule of the plan's review (R11): outside `security.rs`,
the pull request's diff in `.rs` files adds or changes only comment
lines (`//`, `///`, `//!`) and the 22 attributes; a script in the plan
lists every other changed line, and the list must be empty. A test
cannot hold a diff.

### 3.9 What changes in the records

- **The plan** (`docs/phase-6-plan.md`): a dated note after 6.7's entry
  (`:832`) for L1: three pull requests, 6.7a, 6.7b and 6.7c, and what
  each holds and gates; decision 6's "denied through clippy's `-D
  warnings`" (`:333-334`) noted as the root's `deny` with CI's
  `-D warnings` (L5); and the note that 6.7a is done, with its figures.
- **`CONTRIBUTING.md:52`:** "Every public item of a library crate has a
  doc comment, which `#![deny(missing_docs)]` at its root requires: one
  line for a field or variant, saying what it holds (ADR 0070)"; and
  `:48-50` gains `RUSTDOCFLAGS="-D warnings" cargo doc --workspace
  --no-deps` beside the Clippy commands.
- **ADR 0070,** the CHANGELOG, the master spec and ADR 0062: §8.

### 3.10 Departures, in one place

Each is recorded in ADR 0070 (§8):
1. **Three pull requests, not two** (L1): the plan's 6.7a
   (`:810-816`) splits into 6.7a, Rust's `missing_docs`, and 6.7b, the
   error index, the link and `std/dom`; the plan's 6.7b (`:817-822`)
   becomes 6.7c. The plan's gate for 6.7 (`:823`) is split with them
   (§12). Risk 5 allows it (`:976-979`).
2. **The lint denied at the root,** not "through clippy's `-D
   warnings`" (`:333-334`): a plain `cargo build` and MSRV's check hold
   it too (L5).
3. **rustdoc in CI** (L7): a check the plan does not name, and with it
   the fixes to today's rustdoc warnings, in the libraries and the
   binaries' docs (R7, R10).
4. **The workflows' test gains a rule** (R9), beyond 6.6's eight.
5. **The count:** rustc's 755 in place of §2's heuristic (`:200-202`).
6. **The unpublished libraries included** (L5): not a departure from
   the gate's words, "every library crate", but recorded, since the set
   is 22 libraries, not the 20 crates a release publishes
   (`docs/releasing.md:6`), which hold 19 of them and `nova-cli`.

## 4. CI

**What runs on this pull request:** `ci.yml` alone. None of
`release.yml`'s pull request paths changes (`release.yml:15-27`: no
manifest, lock, build script, script or workflow of its list), nor
`advisories.yml`'s.

**Each job's expected result:**
- **Test** (three systems): green; the workspace's test count up by one,
  `every_library_denies_missing_docs` (the unit's new cases are
  assertions in an existing test); the doc-test count unchanged (§3.4);
  every library's `cfg(test)` build under the `deny`.
- **Clippy** (three systems): green, the 22 attributes under `-D
  warnings` on each; **the new `cargo doc` step,** its time read from
  each leg's log and recorded in ADR 0070. The windows and macos legs
  are the first build of the lint on those systems: what they report
  (expected nothing, §3.3) is fixed in the review's fixes, with the
  count.
- **MSRV:** `cargo check --workspace` under 1.78 with the 22 `deny`s and
  `-D warnings`; the playground's wasm32 check likewise.
- **Playground:** wasm32 Clippy with `nova-playground`'s `deny`.
- **Selfhost, Browser, Installed, Packaged nova, Rustfmt, Dependencies,
  VS Code extension:** as before; no input of theirs changes but doc
  comments.

**The network:** none outside CI. The prototype is offline (the
registry the research used holds every crate). No draft pull request
(R12): what Linux cannot run is first run by this pull request's CI.

## 5. Testing

Test first: each test seen to fail before its code; where it cannot,
a mutant shows its red. No test touches the network.

**New tests, and their reds:**
1. `every_library_denies_missing_docs`: red before the first commit's
   eight attributes, naming the eight roots (§3.5); then green, the 14
   on `NOT_YET`; each later commit green with its crates taken off.
2. `a_root_lint_is_read_from_its_inner_attributes`'s new cases: red
   before the reader takes the lint's name.
3. The workflows' test's rule 9: red before the step (§3.6).
4. **Each crate's docs:** red by the compiler: the attribute added
   first, the crate's `cargo check` fails with its count of
   `missing documentation` errors (§2.2's table), then green with the
   docs.

**Mutants,** once in the prototype, recorded in ADR 0070, each caught by
the check named:
- `#![deny(missing_docs)]` removed from `nova-hir`'s root, and from
  `std/lib.rs` (a root outside `src/`): rule 1, naming the root; the
  build passes, so the test is what fails;
- turned into `#![warn(missing_docs)]` in `nova-lsp`: rule 1 (Clippy's
  `-D warnings` would also fail on a gap, a plain build would not);
- `#![deny(missing_docs)]` written in a comment in `nova-pm`'s root:
  rule 1 (read as none);
- `#[allow(missing_docs)]` on a field of `nova-ast`, and
  `#![allow(missing_docs)]` at the top of a module of `nova-mir`, and a
  `#[cfg_attr(test, allow(missing_docs))]`: rule 2;
- an undocumented `pub fn` added to `nova-ast`, and an undocumented
  field to a public struct of `nova-runtime`: the build fails, `cargo
  check -p` red with `missing documentation for` it;
- a crate taken off `NOT_YET` without its attribute: rule 1; with its
  attribute but before its docs: its build fails; one left on the list
  after its attribute: rule 1's stale-list check;
- **rustdoc:** `` [`NoSuchItem`] `` in a doc of `nova-hir`
  (`broken_intra_doc_links`); a link from a public doc to a private item
  in `nova-diagnostics` (`private_intra_doc_links`); a bare
  `Vec<T>` outside backticks (`invalid_html_tags`); a bare
  `https://` address (`bare_urls`): each fails `cargo doc` under
  `RUSTDOCFLAGS=-D warnings`, and passes without it;
- `RUSTDOCFLAGS` taken out of the Clippy job's step, and the step moved
  to the `fmt` job: rule 9.

A slip no check shows is tried in the prototype and, if nothing catches
it, named in ADR 0070 as uncaught: a doc that is wrong is the review's
alone (L7).

**The review** (L7): the plan's one fresh review reads every new and
changed doc line against the code it documents, crate by crate (R15):
that it says what the item holds or does; that it is true of the code
(type, unit, order, who sets it); that it cites a spec or ADR where the
rule is not plain; that it has no code block or indented block; and
§3.8's diff rule. Its findings are fixed in the one fix pass.

## 6. The prototype

A local branch from the spec's commit, never pushed, offline, before
the plan, as 6.6's was. It finds out, in this order:
1. **The count with the attribute on:** the 22 attributes added; `cargo
   check --locked --workspace --lib` must report exactly §2.2's 755, now
   as errors, by crate and kind, against the research's list; then
   `cargo check --locked --workspace --all-targets` (each library's
   `cfg(test)` build) for any more; and `nova-cli` and `nova-bench-http`
   checked with `RUSTFLAGS=-W missing_docs`, expected 0 (§3.7). A
   difference goes into the plan with its items.
2. **The docs,** written by §3.2's rule; the lines added by crate
   (`git diff --numstat`), and the totals by kind against §3.2's
   estimate.
3. **Green on Linux:** `cargo build`, `cargo test --workspace` (its
   counts before and after: one test more), `cargo clippy` with both
   commands of `ci.yml:464`, `:469`, `cargo fmt --check`; **MSRV:** `cargo
   +1.78 check --locked --workspace` under `RUSTFLAGS=-D warnings`, where
   the machine has 1.78 and the crates (the research's probe ran under
   it); the playground for wasm32 where the target is installed.
4. **rustdoc:** `rustdoc -W help`'s default lints, recorded; `cargo doc
   --locked --workspace --no-deps` under `RUSTDOCFLAGS=-D warnings` on
   `07027df9` first, its warnings counted by lint and crate, binaries
   apart (R7, R10); after the fixes and the docs, green; its time cold,
   and after a `cargo check`, three runs each, median.
5. **The test:** red, then green, by §5's steps; its time.
6. **Doc tests:** `cargo test --workspace --doc`'s count before and
   after, equal (§3.4).
7. **The mutants of §5,** each seen red.
8. **What it cannot run:** Windows and macOS (their Clippy legs on this
   pull request, §4); the workflow (the rule-9 text test only, and
   GitHub when the pull request runs).

## 7. The cut

One pull request, "Phase 6.7a: missing_docs on every library crate",
in tasks, test first, each a commit that leaves the workspace's tests,
the differential, `nova fmt --check`, Clippy and the snapshots passing,
merged by rebase on the user's word (R13):
1. `docs: the Phase 6.7a spec is approved`;
2. `Plan Phase 6.7a: missing_docs, and the spec's dated amendment`;
3. `test: every library denies missing_docs` (§3.5: the reader, the test
   with `NOT_YET`'s 14, the unit's cases; the eight roots at 0 take the
   attribute);
4. `docs: nova-ast's public items` (219);
5. `docs: nova-hir's public items` (147);
6. `docs: nova-mir's public items` (97);
7. `docs: nova-lexer's public items` (96);
8. `docs: the resolver's, the type checker's and the parser's public
   items` (45, 9, 16: 70);
9. `docs: the diagnostics', the driver's and the formatter's public
   items` (36, 8, 6: 50);
10. `docs: the package manager's and the index's public items` (29, 27:
    56);
11. `docs: the runtime's and the playground's public items` (13, 7: 20),
    `NOT_YET` removed;
12. `docs: rustdoc's warnings fixed` (§3.6, R10);
13. `ci: cargo doc with warnings denied, in the Clippy job` (§3.6, rule
    9 of the workflows' test, red before the step);
14. `docs: ADR 0070, 6.7 in three pull requests, CONTRIBUTING and the
    notes for 6.7a` (§8), before the review, so that the review reads the
    records too;
15. `6.7a: the review's fixes`.

Each of tasks 4 to 11 adds its crates' attributes and docs together and
takes them off `NOT_YET`; 4 + 4 crates' commits, the four big crates
apart. About 1,100 to 1,500 lines: the doc comments 800 to 850 (§3.2);
the attributes 44; the test 80 to 120; the workflow step and its rule
30 to 40; rustdoc's fixes, unknown until §6 item 4; ADR 0070 250 to
400; the notes, `CONTRIBUTING.md` and the CHANGELOG 50 to 80. Within the
plan's 1,000 to 2,000 for its 6.7a (`:825-826`).

## 8. Records

- **ADR 0070, `docs/adr/0070-rust-docs-and-6-7-in-three.md`** (R1):
  Status, with L1 to L8 quoted and the spec's approval; Context (the
  plan's 6.7, gate item 3, decision 6, `CONTRIBUTING.md:52`); Decision,
  in numbered sections tagged with the L labels: 6.7 in three pull
  requests, what each holds and gates (L1), with L2, L3 and L4 recorded
  for 6.7b; the attribute and its place (L5); `nova-cli` and
  `nova-bench-http` left, and why (L5); the doc style (L6); the test;
  the rustdoc check, its place, its lints and its time (L7); the
  review (L7); visibility (L8); §3.10's departures; the figures (the
  prototype's counts and times, and this pull request's Clippy legs on
  three systems, with what windows and macos found); the mutants; the
  rule. Consequences: a new public item in a library needs its doc or
  the build fails; rustdoc's lints, on the stable channel, may move
  under the step as Clippy's do; 6.7b and 6.7c follow, on the user's
  word. References.
- **`CHANGELOG.md`'s `[Unreleased]`,** after 6.6's lines (R14), under
  **Added:** "**Every public item of the Rust library crates is
  documented,** and the build requires it: `missing_docs` is denied at
  each library's root, and CI checks the docs with rustdoc, warnings
  denied (6.7a, ADR 0070)."
- **`CONTRIBUTING.md`** (§3.9).
- **The plan:** the dated notes of §3.9, after 6.7's entry (`:832`),
  ending "This plan's `path:line`s stay `4fe11d55`'s."
- **The master spec:** a dated note under Phase 6 after 6.6's
  (`nova-spec/00-MASTER-SPEC.md:1050`): item 3's Rust part done, by
  `missing_docs` and rustdoc in CI; 6.7 in three pull requests.
- **Dated notes, not edits:** ADR 0062's decision 6 (`:157-162`), 6.7
  in three pull requests (L1), the lint denied at the root (L5).
  ADR 0047 (`:180-184`) and `nova-spec/12-TYPESYSTEM.md`'s catalog are
  6.7b's.

Each note and the ADR take the day of the commit that writes them, by
the plan's `redate.sh` (6.5a's amendment item 39); the user's decisions
keep theirs.

## 9. Risks

1. **Windows and macOS** may report items Linux does not (§3.3): seen
   first on this pull request's Clippy legs, fixed in the review's
   fixes; by text, none is expected.
2. **Today's rustdoc warnings** are uncounted (§2.3): 1,176 link-shaped
   doc lines in the libraries never checked; at least the runtime's
   crate doc is expected to fail (§3.6). The prototype counts them;
   above §3.6's line, the user decides before the plan.
3. **Wrong docs:** the lint and rustdoc see that a doc exists and that
   its links resolve, not that it is true (L7). The review reads every
   line; a doc that rots later has the same guard as any comment.
4. **A local build fails** on an undocumented public item, by L5's
   design: friction for a contributor, which `CONTRIBUTING.md` names.
5. **Hollow docs:** 711 one-line docs on fields and variants can restate
   their names ("The name."). §3.2 asks what the item holds; the review
   refuses a line that says nothing the name and type do not.
6. **rustdoc's lints move with stable,** as Clippy's do: a new
   warn-by-default lint can fail the step on an unrelated pull request;
   fixed then, as for Clippy.
7. **CI time:** the `cargo doc` step on three systems, unmeasured;
   measured in the prototype and on this pull request.
8. **Conflicts with 6.7b:** 6.7b changes `nova-diagnostics`' renderer
   and `nova-lsp`'s converters, where 6.7a adds docs
   (`crates/nova-diagnostics/src/lib.rs`, 33 items). 6.7a lands first
   (L1's order).
9. **Clippy's doc lints** (`empty_docs`, `doc_lazy_continuation`, from
   memory) apply to the new lines; the Clippy job finds them.

## 10. Not in 6.7a

- **6.7b's:** the error index (`docs/errors/`, a page per code, L2), the
  link in each rendered diagnostic, added by the renderer from the code
  (L4), and the language server's `codeDescription`; `std/dom` in std's
  documentation tests, on its site and in the snapshots; ADR 0047's
  note; the type system's catalog.
- **6.7c's:** the language reference, the CLI and `nova.toml`
  references, and their doc tests.
- **`nova explain`** (L3: not in 1.0).
- **`clippy::missing_docs_in_private_items`,** and rustdoc with
  `--document-private-items` on the libraries.
- `missing_docs` on `nova-cli`, `nova-bench-http`, integration tests,
  benches or build scripts; a `[lints]` table.
- Any change of visibility (L8); any change of code but the attributes
  and the test.
- Doc examples (Rust code blocks) in the new docs; rustdoc's
  `missing_crate_level_docs` or other allow-by-default lints; a docs.rs
  configuration.

## 11. Decisions

The user's, quoted as given: each option's name in Thai ends "(แนะนำ)",
"recommended"; the words after it say what was chosen. All are of
2026-12-19, from 6.7's brainstorm:

- **L1** "แยกเป็น 6.7a และ 6.7b (แนะนำ)" ("split into 6.7a and 6.7b"):
  the plan's 6.7a, which held both the Rust docs and the error index,
  splits in two, so 6.7 is three pull requests, in order: 6.7a, Rust's
  `missing_docs`; 6.7b, the error index, the link and `std/dom`; 6.7c,
  the references (the language, the CLI, `nova.toml`). It amends the
  plan's two (`docs/phase-6-plan.md:808-824`); ADR 0070 records it
  (§3.10 item 1).
- **L2** "หน้าละ code (แนะนำ)" ("a page per code"): the link is
  `https://sakeerin.github.io/nova/errors/E0001.html`, its source
  `docs/errors/E0001.md`. 6.7b's; recorded here.
- **L3** "ไม่ใส่ใน 1.0 (แนะนำ)" ("not in 1.0"): no `nova explain` in
  1.0. 6.7b's; recorded here (§10).
- **L4** "Renderer เติมเองจาก code (แนะนำ)" ("the renderer adds it from
  the code"): the link is added by the renderer from the diagnostic's
  code, not as a note at each site. 6.7b's; recorded here.
- **L5** "ทุก lib crate, deny ที่ root (แนะนำ)" ("every lib crate, deny at
  the root"): `#![deny(missing_docs)]` at the root of all 22 library
  crates, the three unpublished ones included; a `security.rs` test
  holds that every library root carries it; `nova-cli`, a binary alone,
  is untouched, since the lint reaches no item there (§3.1, §3.5,
  §3.7).
- **L6** "บรรทัดเดียว บอกสิ่งที่เก็บ (แนะนำ)" ("one line, saying what it
  holds"): mostly one line per field or variant, saying what it holds,
  citing the spec where a rule is not plain (§3.2).
- **L7** "Review อ่านทุกบรรทัด + rustdoc ผ่าน (แนะนำ)" ("the review reads
  every line, and rustdoc passes"): `cargo doc` under `RUSTDOCFLAGS=-D
  warnings` in CI, broken intra-doc links failing; the plan's fresh
  reviewer reads every new doc line against the code (§3.6, §5).
- **L8** "เขียน doc ไม่เปลี่ยน visibility (แนะนำ)" ("write the doc, do
  not change visibility"): no item's visibility changes, even where a
  `pub` item has no user outside its crate (§3.8).

**Made in this spec, each a recommendation for the user to approve or
change,** with its alternatives and their costs:

- **R1. Names:** this spec,
  `docs/superpowers/specs/2026-12-19-phase-6-7a-missing-docs-design.md`;
  ADR 0070, `rust-docs-and-6-7-in-three`; the branch
  `claude/loving-archimedes-frtf5q-67a`; the decision labels L.
  *Alternatives:* any; no cost.
- **R2. The attribute's place and comment:** after the `unsafe_code`
  attribute, with "// Every public item has a doc comment (ADR 0070).".
  *Alternatives:* no comment (one line fewer per root; the reason only
  in the ADR); before the `unsafe_code` attribute (no difference to
  rustc).
- **R3. The doc style of §3.2,** by kind, no code blocks. *Alternatives:*
  fuller docs on the AST, HIR and MIR (more lines and review, a larger
  pull request, nearer a reference 6.7c writes anyway); examples as doc
  tests (new tests to keep, against L6's one line).
- **R4. The test in `security.rs`,** on its reader generalised by the
  lint's name, libraries alone, with rule 2 (no other attribute on the
  lint in a library's sources). *Alternatives:* a new test file (the
  reader and `crate_roots` copied or moved, churn in 6.6's file); no
  rule 2 (a `#[allow(missing_docs)]` on an item would pass unseen, the
  root's `deny` permitting it); `forbid` (the same effect by the
  compiler, against L5's word).
- **R5. `NOT_YET`,** the test landing first with the 14 libraries
  listed, shrinking commit by commit. *Alternatives:* the test in the
  last crate commit (no red before its code but by a mutant); one
  commit for all docs (no group per commit, a review in one piece).
- **R6. rustdoc as a step of the Clippy job,** on three systems.
  *Alternatives:* a job of its own (a clear name in the checks, three
  more runners, the dependencies built again, unmeasured); Linux alone
  (cheaper; docs inside `cfg(windows)` and `macos` regions unchecked).
- **R7. The whole workspace, the binaries' docs included.**
  *Alternative:* `--exclude nova-cli --exclude nova-bench-http` (their
  23 link-shaped lines and their private items' docs unchecked; fewer
  fixes).
- **R8. rustdoc on stable alone,** not under 1.78. *Alternative:* in
  the MSRV job too (cold each run, rustdoc's older lint set, a second
  list of fixes for a toolchain nobody documents with).
- **R9. Rule 9 in the workflows' test,** holding the step and its
  `RUSTDOCFLAGS`. *Alternative:* the review alone (a step removed later
  would go unseen).
- **R10. Today's rustdoc warnings fixed in 6.7a,** in a commit of their
  own, the figures to the user first if above about 100 warnings or 200
  changed lines. *Alternatives:* allowing the noisy lints
  (`-A rustdoc::private_intra_doc_links`; weaker than L7); a later
  pull request (the step could not land in 6.7a).
- **R11. L8 held by the review's diff rule** (§3.8). *Alternative:*
  review by eye alone.
- **R12. No draft pull request,** as 6.6's R21: windows and macos seen
  first on the pull request. *Alternative:* the plan's draft pull
  request (`:383-384`), one more CI round before the plan.
- **R13. The cut of §7,** eight crate commits, the four big crates
  apart. *Alternatives:* one commit per crate (14, smaller to review,
  more commits); fewer groups (larger commits).
- **R14. The CHANGELOG under Added,** one line. *Alternative:* Changed
  (the crates' API does not change; their documentation is new).
- **R15. The review by crate group,** every line read, one fresh review
  split among readers if its size needs it, one fix pass.
  *Alternative:* one reader for all 800 lines.

**The user's answers on this draft, 2026-12-19, verbatim:**
- **On R10** (today's rustdoc warnings): "แก้ใน commit แยก ถ้าเกิน ~100
  จุดนำมาถาม (แนะนำ)": fixed in a commit of their own; past about 100
  warnings, the figures go to the user first.
- **On R7** (the binaries' docs): "ตรวจทั้ง workspace รวม binary
  (แนะนำ)": the whole workspace, the binaries' docs included.
- **On the spec:** "อนุมัติ (แนะนำ)", with R1 to R15.

## 12. Gate

6.7a is done when its pull request is merged by rebase on the user's
word, CI green on it and on `main`'s merged commit, and:
- **the plan's gate item 3, its Rust part** (`docs/phase-6-plan.md:55-56`):
  `missing_docs` denied on every library crate, the 22, by
  `#![deny(missing_docs)]` at each root, held by
  `every_library_denies_missing_docs`, and no other attribute naming the
  lint in their sources (L5); `nova-cli` and `nova-bench-http`
  untouched (L5);
- **what the decisions add:** every gap the lint finds on Linux,
  Windows, macOS and wasm32 filled, mostly one line per field and
  variant (L6); `cargo doc --locked --workspace --no-deps` under
  `RUSTDOCFLAGS=-D warnings` green in the Clippy job on three systems,
  held by rule 9, and every new doc line read against the code by the
  fresh review (L7); no change of visibility, by §3.8's diff rule (L8);
  the plan's 6.7 amended into three pull requests, and ADR 0070
  recording L1 to L8 (L1 to L4);
- fmt, Clippy, MSRV 1.78 and the package gate pass; the differential
  holds on three systems, and the bootstrap, S1 == S2 == S3;
- **ADR 0070 and §8's notes are merged.**

The gate's other parts are 6.7b's (std's documentation tests with
`std/dom`, the error index and the link) and 6.7c's (the references'
doc tests); the book's is 6.8's.

## Amendment (2026-12-20)

Dated, with the plan
`docs/superpowers/plans/2026-12-19-phase-6-7a-missing-docs.md`, after the
prototype's four parts of 2026-12-19; the user's two answers on its
findings, the same day, on `BuildCmd`'s seven rustdoc warnings and on two
slips no check caught; the main session's check of each part and its
rulings, of 2026-12-19; the plan's split, of 2026-12-19; and the plan's
rehearsal and replay, of 2026-12-19 and 2026-12-20. Where this
section and the text above differ, this section holds; ADR 0070 records
each point but item 17, which came after it and says what of it reaches
the ADR. It names `main`'s commits only, and the plan's tasks where it
names where a change lands. Line numbers are this spec's own, as approved.

### The user's decisions after this spec

1. **`BuildCmd`'s allow** (§3.6, :393-401; §3.8, :434-437; §10, :711-712,
   "any change of code but the attributes and the test"). Of rustdoc's 71
   warnings at `07027df9` (item 4), seven are `invalid_html_tags` on
   `<name>`, `<profile>` and `<path>` in `BuildCmd`'s flag docs
   (`crates/nova-cli/src/cmd/run.rs`), which clap makes `nova build
   --help`'s text, held by
   `crates/nova-cli/tests/snapshots/stability__help_build.snap`; fixing
   them in the docs would change the help and its snapshot. The user, on
   2026-12-19: "ใช้ allow เฉพาะ BuildCmd ไม่แก้ข้อความ help" ("an allow on
   `BuildCmd` alone; the help text unchanged"). So
   `#[allow(rustdoc::invalid_html_tags)]` on `BuildCmd` alone, with a
   two-line comment: one line of code beyond the 22 attributes and the
   test, which §3.8's diff rule and §10 now allow, and the one rustdoc lint
   allowed in the workspace. It lands with rustdoc's fixes, in §7's item 12
   (the plan's Task 10), whose subject stays §7's.
2. **Two slips closed, U2 and U3** (§3.5, :339-347, rule 2; §5, :548-550,
   "A slip no check shows ... named in ADR 0070 as uncaught"). The
   prototype's mutants found two slips that passed the compiler and the
   test: a doc emptied to `///`, which the lint takes as a doc (U2), and
   `#[doc(hidden)]` on an undocumented `pub fn`, which the lint does not
   read past (U3); none is in the tree. The user, on 2026-12-19:
   "เพิ่ม rule ให้ test จับทั้งสอง (แนะนำ)" ("add a rule so the test catches
   both"). Rule 2 now also refuses, outside test code, an empty doc (a run of `///` lines
   on their own, each holding only whitespace, or `#[doc = ""]`; a blank
   `///` line inside a longer doc is not one) and `#[doc(hidden)]`, inner or
   outer, or among a `doc(...)` list's words. Its unit is new,
   `rule_2_reads_the_lint_s_attributes_and_empty_or_hidden_docs`, seen red
   one slip at a time before the rule. What the rule still cannot see, none
   in the tree: `#![doc = ""]`, a `/** */` or `/*! */` doc, and a doc a
   macro writes; and a blank `///` run separated from a real doc by an
   attribute line is flagged, a false alarm: the plan's review weighs
   them (its Review Focus 2).

### Where the spec is wrong, incomplete, or departed from

3. **U1, the spec's own rule 2** (§3.5, :343-345, "or `cfg_attr` holding
   one"). The first reader generalised 6.6's `allows_under_a_condition`,
   which reads a `cfg_attr`'s `allow` alone, so
   `#![cfg_attr(test, warn(missing_docs))]` at a root passed (U1): an
   implementation gap, not a change of rule. The reader,
   `levels_under_a_condition`, now reports a `cfg_attr` that sets the lint
   at any level; the `unsafe` scan keeps reading `allow` alone. Fixed with
   U2 and U3 (item 2), test first.
4. **Today's rustdoc warnings, counted and fixed** (§2.3, :189-195; §3.6,
   :393-401; §9 risk 2). On `07027df9`, `cargo doc --locked --workspace
   --no-deps` under `RUSTDOCFLAGS=-D warnings` exits 101, stopping at the
   first crate it reaches; without it, with `--keep-going`, 71 warnings on
   69 doc lines: `private_intra_doc_links` 41, `broken_intra_doc_links` 22,
   `invalid_html_tags` 8; by crate, `nova-runtime` 57, `nova-cli` (the
   binary `nova`) 8, `nova-resolver` 2, and one each in
   `nova-codegen-wasm`, `nova-driver`, `nova-index` and `nova-typeck`;
   `nova-bench-http` none. Under R10's line of about 100, so no question
   went to the user. 64 are fixed in a commit of their own, each a
   doc-comment change, 61 lines of 14 files: a link to a private or
   unresolved item keeps its backticks and loses its brackets, a
   placeholder or an address (`[::1]`) goes in backticks, and `nova-cli`'s
   link to `DumpResolutionCmd::from_args` names the function that exists,
   `DumpCmd::from_args`; the other seven are item 1's. rustdoc 1.97.0's
   warn-by-default lints, by `rustdoc -W help`, are exactly §3.6's seven,
   none deny-by-default (§3.6's "from memory", confirmed); `cargo doc`
   documents the binaries' private items (§3.6's R7 paragraph, confirmed by
   `nova-cli`'s eight).
5. **The runtime's `//!` and `///`** (§3.6, :393-397, which names the crate
   doc's `` [`gc`] `` and `` [`gc::alloc`] `` alone). Of the runtime's 57,
   22 are in the docs of its modules `io`, `jit`, `process`, `resolve`,
   `signal` and `task`: each has an outer `///` doc above its `mod` in
   `crates/nova-runtime/src/lib.rs` and a `//!` in its own file, and rustdoc
   joins the two and resolves the `//!` text's links in `lib.rs`'s scope,
   where its items are not, so they break, reported at the first lines of
   the outer `///` docs above those `mod`s (`lib.rs:57`, `:63`, `:91`,
   `:95`, `:99`, `:103`) though the text is in the module's file. Each such
   link is fixed in the module's file, as item 4 says.
6. **The diff rule reads modulo layout** (§3.8, :434-438, "adds or changes
   only comment lines (`//`, `///`, `//!`) and the 22 attributes"; R11).
   Thirteen struct-like variants written on one line had their fields laid
   one per line, rustfmt's form with a trailing comma, so that each field
   carries its doc (`nova-ast` 1, `nova-parser` 4, `nova-playground` 2,
   `nova-resolver` 6), and rustfmt re-aligned the trailing comments of
   `nova-ast`'s `BinOp` and `UnOp` (20 lines, whitespace alone). The main
   session's ruling: the rule reads modulo layout, whitespace and those
   fields' layout allowed, the token stream otherwise unchanged; with item
   1's allow, the rule is: outside `security.rs`, the `.rs` diff adds or
   changes comment lines, the 22 attributes and `BuildCmd`'s allow, and
   layout. The plan's script holds it: each `.rs` file's two sides, comment
   lines and those lines dropped, every whitespace character removed and
   `,}` read as `}`, must be equal; `git diff -w` shows the layouts alone.
7. **The test's size** (§3.5, :360, "about 80 to 120 lines"; §7, :626-627,
   "the test 80 to 120; the workflow step and its rule 30 to 40").
   `security.rs` gains 365 lines and loses 44 against `07027df9`: the
   readers taking the lint's name and each root's kind, rule 1, rule 2 with
   items 2 and 3's forms, its unit and the lint unit's cases, and rule 9
   (49 of the lines); the step is 8 lines of `ci.yml`. The whole, the
   records aside, adds 1,312 lines and removes 138 (the attributes 45, the
   docs 830 and 33, rustdoc's fixes 61 and 61, `BuildCmd`'s allow 3, the
   test 365 and 44, the step 8), within §7's 1,100 to 1,500; with the
   records 1,726 and 140 in 65 files, within the plan's 1,000 to 2,000. The
   docs, 830 lines of which 767 are `///` (§3.2's estimate, :273-275, 800 to
   850), and the attributes 45 (:274's 44 and the runtime's blank line).
8. **The suite: two new tests, 3,012** (§4, :483-485, "the workspace's test
   count up by one"; §5 item 2). Rule 2's unit (item 2) is a test of its
   own, so the workspace gains two, `every_library_denies_missing_docs` and
   `rule_2_reads_the_lint_s_attributes_and_empty_or_hidden_docs`: here
   `3010 1 9 119` at the base and `3012 1 9 119` from the plan's Task 1 on
   (the split ran it at its Tasks 1, 9 and 12, and the plan's replay at its
   Tasks 1, 9 and 13, `3010 1 9 119` at its Task 0), no new result line; on CI,
   `main`'s counts at `e5901d9c` plus two on each system, `3013`, `3010`
   and `2984`. The doc tests stay 2 (§3.4, confirmed).
9. **The lock** (§1, :64-66, "no ... lock line"). Not a change: the lock's
   sha256 at the base and throughout is
   `b21f30d13219b7313eed2c08d60796d84afaffa8b292b7d70fc5ccc1813043d7`,
   6.6's as merged, and the plan checks it at every task.
10. **The times** (§3.6, :402-404, "Time: unmeasured"; §9 risk 7). `cargo
    doc --locked --workspace --no-deps`, Linux, four CPUs: cold, in an
    empty target with the dependencies' check builds, 17.3 to 18.4 s,
    median 17.7 s (on `07027df9`, without `-D`); after a `cargo check`,
    under `-D warnings` at the end, 3.07 to 3.17 s, median 3.12 s; with
    nothing to do, 0.16 s; in the plan's replay, under `-D warnings`, 5.37
    s at the task that fixes the warnings, 1.32 s at the next, 0.18 s with
    nothing to do. Rust 1.78's `cargo check --locked --workspace` offline
    under `-D warnings`: 28.5 s cold in the prototype, 23.20 s at the split's
    last commit and 34.48 s cold at the replay's. CI's three legs give the
    step's time there.
11. **The count, as errors** (§6 item 1, :563-566, "`cargo check --locked
    --workspace --lib` must report exactly §2.2's 755, now as errors").
    With the 22 attributes the check stops after `nova-diagnostics`' 36
    errors, since every library but `nova-std` depends on it, and
    `--keep-going` cannot pass a failed dependency; the 755 were counted
    with `RUSTFLAGS=--cap-lints=warn` in a scratch target, equal to the
    research's list by crate, kind, file and line once the roots' shift is
    undone. `--all-targets` gives 1,510, each twice (the library and its
    `cfg(test)` build), nothing else; the binaries under `-W missing_docs`
    0 (§3.7, confirmed); wasm32's nine crates 672, Linux's for them (§3.3,
    confirmed). The runtime's first `use` is at `:15`, a blank line at
    `:14` (§2.1, :107).
12. **Each crate's red, alone** (§5 item 4, :516-519, "the crate's `cargo
    check` fails with its count"; §7's groups). In a group, a crate's
    dependents cannot build while it fails: with the parser's attribute on,
    the resolver and the type checker are blocked (16 reported, not 70);
    with the diagnostics', the driver and the formatter (36, not 50); with
    the package manager's, the index (29, not 56). So each crate's red is
    run with its attribute alone, its count §2.2's: the resolver 45, the
    type checker 9, the driver 8, the formatter 6, the index 27; the plan
    runs every crate so.
13. **`NOT_YET`'s form** (§3.5, :353-358; R5). A `const NOT_YET: [&str;
    N]` in `security.rs`, the 14 names sorted, under a doc naming this spec;
    a name on it whose root denies the lint fails ("take it off the list"),
    and so does a name of no library; each docs commit takes its crates off
    (rustfmt lays four names or fewer on one line); the last removes the
    list and its loop. Its red, before the eight attributes, names exactly
    the eight roots at 0 (`nova-bundler`, the three codegen crates,
    `nova-doc`, `nova-lsp`, `nova-std`, `nova-test`), as §3.5 says.
14. **Rule 9 cut into the step's task** (§3.6, :409-412; §7, :616-617).
    The prototype wrote rule 9 with the step; the plan's split puts it in
    Task 11's tests block, before the step, so that its red, "ci.yml:450:
    rule 9: the job `clippy` runs `cargo doc --locked --workspace
    --no-deps` 0 times", shows first, as §7's item 13 asks. The rule also
    holds the step after both Clippy runs, beyond §3.6's words. The fix for
    U1 to U3 (items 2 and 3), a forward commit in the prototype, is folded
    into Task 1's tests block.
15. **What the prototype could not run** (§6 item 8; §4). Windows and
    macOS (the 22 `deny`s and the step there, this pull request's Clippy
    legs); the MSRV job's wasm32 check of the playground (1.78 has no wasm32
    target on this machine, §6 item 3); the workflow itself (rule 9 and
    PyYAML's reading of the step alone, GitHub when the pull request
    runs).
16. **The mutants** (§5, :521-546). 26 in all, every one as expected
    with rule 2 extended. §5's list, 18, ran red as named: the attribute
    off two roots, turned into `warn` and written in a comment (rule 1,
    four); rule 2's three; the compiler's two; `NOT_YET`'s three;
    rustdoc's four; rule 9's two. Beside it: rule 9's third, the step
    before the Clippy runs (W3, red: the rule holds the step after both
    runs, item 14); items 2 and 3's three slips (U1 to U3), red, and two of
    them in a second form, a `cfg_attr` on `not(test)` in a module and
    `#[doc = ""]`; `#[allow(warnings)]` on an undocumented `pub fn`, caught
    by the compiler (it does not lower the root's explicit `deny`); and
    Task 1's tree under `NOT_YET`'s 14, the 14 without their attribute
    (N0), green by design, the list's form shown to pass. 18 + 1 + 3 + 2 +
    1 + 1 = 26: 25 caught and N0 green. The plan runs them again at its
    last commit, and its replay did: all 26 as expected, the tree clean
    after each.
17. **A gap on Windows or macOS, and the step's times** (§3.3, :288-291,
    and §4, :489-492, what the windows and macos legs report "is fixed in
    the review's fixes", with the count; §4, :488-489, the step's time
    "read from each leg's log and recorded in ADR 0070"; §8, :642-643, the
    ADR's figures with "this pull request's Clippy legs on three systems").
    Those legs first run on this pull request's CI, after the review's
    fixes are committed and pushed (no draft pull request, R12), and ADR
    0070's §12 repeats the spec's words. So a gap they report is fixed in a
    forward commit after the review's fixes, on the user's word, in doc
    lines alone (L8), and that commit brings ADR 0070 up to date by the
    records' rule: its §12, the count, by system, and where the fix is;
    and its Status, which otherwise says its figures name no CI run of this
    pull request. If they report nothing, no commit, and §12's sentence
    stays as written: with nothing reported, its condition never comes
    true. The step's times on the three systems go to the plan's ledger
    and, with the gate, to the user, not into ADR 0070, whose figures are
    local and name no CI run of this pull request; a later record may cite
    them. The plan's decision 39.
