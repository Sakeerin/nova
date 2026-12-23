# Phase 6.7b2: `std/dom` in std's documentation

- **Date:** 2026-12-23. **Status:** approved by the user on 2026-12-23,
  with R1 to R20 (§11), as drafted.
- **The user's decisions** that bind 6.7b2: M1 of 6.7b's brainstorm of
  2026-12-20, recorded in ADR 0071; and N1 to N6 of 6.7b2's brainstorm of
  2026-12-23. Each is quoted in §11, with this spec's own
  recommendations, R1 to R20, for the user to approve or change.
- **What 6.7b2 is** (M1): the third of 6.7's four pull requests, after
  6.7a (Rust's `missing_docs`, ADR 0070) and 6.7b (the error index and
  its link, ADR 0071), before 6.7c (the references). ADR 0071 §1 gives it
  "`std/dom` in std's documentation: its examples built for WASM, its
  page on std's site, its outline snapshot, the two READMEs' "Web"
  lines, and ADR 0047's and ADR 0064's notes"
  (`docs/adr/0071-the-error-index-and-its-link.md:95-107`), and gate
  item 3's "std's documentation tests cover every public module,
  `std/dom` included" (`docs/phase-6-plan.md:54-55`).
- **Branch:** `claude/loving-archimedes-frtf5q-67b2` (R1), from `main` at
  `2e754929` (6.7b merged, ADR 0071). Nothing is pushed without the
  user's word.
- **The records' rule:** every record this pull request writes names
  `main`'s commits only, by 8 characters; pull requests as
  `Sakeerin/nova#N`; no local or scratch path, no person's name or
  email, no model identifier; the user is "the user".
- **Inputs:** `docs/phase-6-plan.md`'s 6.7 (`:808-832`) and its dated
  notes for 6.7a (`:834-864`) and 6.7b (`:866-899`), gate item 3
  (`:54-58`), §3 decision 6 (`:331-338`); ADR 0047 (`:86`, `:169-184`,
  `:466`); ADR 0064 (`:104-110`, `:427-428`, `:656-663`); ADR 0062's
  (`:157-159`, `:169-173`), ADR 0070's (`:84-100`) and ADR 0071's
  (`:95-107`) 6.7 notes; `docs/stability.md`; the two READMEs; 6.7b's
  spec, with its amendment, and 6.7a's, whose shape this one keeps; and
  the research of 2026-12-23 at `2e754929`, read-only, with probes of the
  built debug `nova` on scratch files. No build or test was run for this
  spec. What it could not check is marked "unverified here", and §6 says
  who checks it, when, and with what.

## 1. What 6.7b2 delivers

With M1 and N1 to N6:
1. **A target in `nova_driver::Options`** (N1): `pub target: Target`,
   native by default; `analyze_program` then analyses against that
   target's std, under its rules, and, for WASM, lowers MIR with `std/rt`,
   as `nova check --target wasm` does (§3.1). Every existing caller keeps
   its behaviour.
2. **`std/dom` on std's site** (N1): `nova doc --std`, and every
   project's `nova doc`, analyses std a second time for WASM and adds
   each module only WASM's std has, `std/dom` today, to std's package:
   one page, `std/dom/index.html`, its 67 items with typed signatures
   linked to the native pages of `Option`, `Result`, `String` and the
   rest; in the sidebar, the search index and the outline (§3.2). `nova
   test --doc --std` stays native and never sees it.
3. **`std/dom` in `nova_std::ALL`** (N5): 23 modules, so that
   `std_is_documented`, `every_std_module_has_an_example` and `gate.rs`'s
   pages and anchors hold it; `common::anchors` fixed so that dom's
   `Response` and http's each keep their own page (§3.3, §3.4).
4. **dom's examples** (N2, N4): one in its `//!` docs and ten on its main
   items, plain ` ```nova ` blocks, no new syntax (§3.5).
5. **A test that builds every example for WASM** (N2, N3): a nova-cli
   test takes every block of dom's docs, wraps it in `fn main() { … }`
   unless it declares `main`, and runs `nova build --target wasm`,
   requiring success and no diagnostic (§3.6).
6. **`stability__std_dom.snap`** (N6): dom's page in the outline
   snapshots, 24 std pages where there are 23 (§3.7).
7. **The records** (§3.8, §8): ADR 0072; the two READMEs; dated notes in
   ADRs 0047, 0062, 0064, 0070 and 0071, the plan's 6.7 entry and the
   master spec; the CHANGELOG.
8. **The review:** one fresh reviewer reads every example and doc line of
   dom against dom's code, and the Rust against §3 (R19, §5).

**What changes, and what does not.** std's site gains a page and its
sidebar a module; `nova doc --std` and a project's `nova doc` take one
std analysis more (§6 measures it). No language, std, CLI flag,
`--help`, diagnostic, dump, manifest or lock changes; std's code does
not change, only dom's doc comments. `nova_driver::Options` gains a
field, an API change of a crate the promise leaves out
(`docs/stability.md:65-66`). N, in `selfhost/`, is untouched: it reads
`std/dom/lib.nova` from disk (`selfhost/src/builtins.nova:492`), and
the new lines are comments. No new crate, dependency, lock line, CI job,
workflow or network reach.

## 2. The starting point

Read at `2e754929`.

### 2.1 `std/dom`

- **The file:** `std/dom/lib.nova`, 444 lines. Its `//!` docs
  (`:1-13`) say what it is, that a module imports it (`import dom`, or
  `import dom::{Element, create_element}`), that only a WASM build has
  it and natively `import dom` is E0092, that handles are released at
  the end of a turn, and that a JS exception is a panic. **No code block
  anywhere in the file.**
- **67 public items, all with `///` docs:** 8 `pub record`s (`Element
  :85`, `Event :88`, `Listener :92`, `Timer :96`, `Header :99`,
  `FetchInit :107`, `Response :117`, `FetchError :128`); 9 `pub`
  fields (`Header` 2, `FetchInit` 3, `Response` 3, `FetchError` 1; the
  other four records' fields are private); 20 free `pub fn`s
  (`:169-285`), two of them `async` (`fetch :199`, `fetch_with :205`);
  30 methods (`impl Element :287` 21, `impl Listener :386` 1,
  `remove(mut self)`, `impl Event :401` 6, `impl Timer :425` 1,
  `impl FetchInit :438` 1, `new`). No `pub type`, trait or const; no
  trait impl; no impl on another module's type or a primitive.
- **The `extern "js"` block** (`:18-77`, 58 functions) is private; a
  native build refuses it (E0900).
- **One name shared with another std module:** `pub record Response`, at
  `std/dom/lib.nova:117` and `std/http/lib.nova:841`, http's with `impl
  Response` (`:857`, `pub fn ok`, `pub fn text`).
- **No test pins a line of dom** (`git grep` for `std/dom>:` and
  `dom/lib.nova:<digit>`), so doc lines added move nothing a test
  holds.

### 2.2 `nova_std` (`std/lib.rs`)

- `DOM` (`:23-28`): "Not in [`ALL`]: only a WASM build compiles it, and
  the documentation site is native std's" (the 4.2 spec's §3.2).
- `ALL: [(&str, &str); 22]` (`:83-108`), "all but [`RT`], [`DOM`] and
  `std/ui`'s backend".
- Its tests: `every_std_module_is_embedded` (`:118-158`) compares `ALL`
  plus four extras (`rt`, `dom`, the two ui backends) with the 26 `.nova`
  files on disk; `each_entry_is_its_own_file` (`:161-178`) checks `ALL`'s
  entries and the four extras, `DOM` at `:171`.
- **Who reads `ALL`:** `crates/nova-doc/tests/common/mod.rs:150`,
  `gate.rs:61`, `std_docs.rs:11` and `:33`, and `std/lib.rs`'s own tests.
  Nothing outside tests. **`DOM`:** `WASM_STD_MODULES`
  (`crates/nova-resolver/src/lib.rs:3023`) and `std/lib.rs:171`.

### 2.3 std's documentation tests

- **`std_is_documented`** (`crates/nova-doc/tests/std_docs.rs:7-27`):
  for each module of `ALL`, non-blank `//!` docs and `///` on every
  entry of `common::needing_docs`. With dom in `ALL` it would pass (67 of
  67 have `///`, a script's check; the test itself unrun).
- **`every_std_module_has_an_example`** (`:29-47`): a `Block::Test`
  among the `//!` docs' blocks. With dom in `ALL` today: red, "1
  module(s) without an example in their `//!` docs: std/dom".
- **`std_has_every_anchor_and_no_broken_link`**
  (`crates/nova-doc/tests/gate.rs:46-75`): `document_std()` written,
  every anchor of `common::anchors(std_sources())` present,
  `check_links` empty, `std/{name}/index.html` for each module of `ALL`.
  **`the_example_has_every_anchor_and_no_broken_link`** (`:77-122`)
  documents `examples/05-geometry` with `document_package` and extends
  its expected anchors with `std_sources()` (`:113`).
- **`common::anchors`** (`crates/nova-doc/tests/common/mod.rs:161-263`)
  finds an impl's type by package and name alone (`:249-252`): the
  first type of that name in `ALL`'s order. With dom in `ALL`
  alphabetically (between `crypto` and `fmt`), http's `impl Response`
  methods would be expected at `std/dom/index.html#record.Response.method.*`:
  false "missing" lines, and http's method anchors unchecked. Its
  comment "std's 17 modules" (`:148`) is stale (22).
- **`nova test --doc --std`** (`crates/nova-cli/src/cmd/test.rs:186-188`,
  `:250-253`) runs `nova_doc::std_doc_tests()`
  (`crates/nova-doc/src/doctest.rs:100-104`): `model::std_package()`,
  native, each `Block::Test` wrapped as `@test fn nova_doctest()` (or a
  declared `main` kept and called), all built into one native test
  program. It runs 133 doc tests over the 22 modules, all passing (the
  research's run). dom is outside it: the native analysis has no
  `$std.dom`. **If dom's docs reached `std_package()`,** each block would
  build natively and fail with E0092; and `doc_tests_of` reads each doc
  text's `FileId` against the native analysis's `FileDb`
  (`doctest.rs:192-207`), which a module from another analysis does not
  share.
- **`doc_std_runs_stds_doc_tests_inside_a_project_or_not`**
  (`crates/nova-cli/tests/doc_test.rs:394-450`): at least 32 doc tests,
  all passing, one per module of its `MODULES` (19, no `dom`) and of
  `ui::html`, `ui::router`, `ui::ssr`, nothing on stderr.

### 2.4 std's site

- **`document_std`** (`crates/nova-doc/src/model.rs:341-351`) takes
  `std_package()` (`:297-301`): `std_analysis()` (`:367-383`),
  `analyze_program` of a loose entry `fn main() {}` that no file holds
  (`StdEntry`, `:354-365`) with `tests`, `index` and `module_only` on,
  native; then `Ctx::new(&std, true, false)?.std_package()`
  (`:1278-1319`), every std module of that analysis, impls placed
  (`place`, `:1036-1216`), modules sorted by name, the primitives and
  builtins. **`document_package`** (`:264-279`) runs its own
  `std_analysis()` and pushes the same std package (`:266-268`).
- **`Ctx`** gives every std module the page `std/{path}/index.html`
  (`page`, `:555-571`), none for `STD_INTERNAL` (`std_path`,
  `:520-525`); `url` (`:606-664`) links a name to its page and anchor
  through the analysis's own `Definitions`. Pages follow module names,
  not indices, so a WASM analysis's `Ctx` links `Option` to
  `std/core/index.html#type.Option`, the native site's page. A private
  `extern` block is rendered only when the module documents everything
  (`module`, `:759-771`), never for std.
- **`model.rs` already names a `Target`:** the index's,
  `nova_resolver::Target` (`:17`). The compile target is
  `nova_resolver::CompileTarget`, which `nova_driver` re-exports as
  `Target` (`crates/nova-driver/src/lib.rs:27`).
- **Today's site,** `nova doc --std`: 35 files (22 module pages, 7
  primitive pages, std's front page and five at the root), 928 KB, in
  279 to 315 ms; "dom" appears once, in `std/ui/ssr/index.html`'s prose
  (the research's run). The release's `std-docs` job
  (`.github/workflows/release.yml:277-306`) packs what `nova doc --std`
  writes, so a dom page joins its tarball with no change to the job.

### 2.5 `nova_driver::Options`

- `Options` (`crates/nova-driver/src/analyze.rs:44-61`):
  `keep_going`, `tests`, `module_only`, `probe`, `index`; `Debug`,
  `Clone`, `Default`. **No target.** `analyze_program` (`:118-237`)
  hard-codes native std (`nova_resolver::STD_MODULES`, `:160-166`), the
  native resolver (`resolve_program`, `:184`), and MIR without a runtime
  (`nova_mir::lower_module`, `:220`), whose `Options.runtime` "`None`
  lowers natively" (`crates/nova-mir/src/mono.rs:23-29`, `:93-95`).
- **What `nova check --target wasm` does instead**
  (`check_program_counted_for`, `crates/nova-driver/src/lib.rs:111-125`;
  `FrontendContext::check`, `:1550`, `:1574`, `:1596-1598`):
  `register_std(db, target)` (`:730-741`), `resolve_program_for(target,
  …)`, and, for WASM, `runtime_impls` (`:961-978`) passed to
  `lower_module_with` through `mir_options` (`:981-986`). All three
  helpers are private items of the crate's root, visible to its
  `analyze` module.
- **Struct literals without `..`:** two, in nova-lsp
  (`crates/nova-lsp/src/analysis.rs:35-41`,
  `crates/nova-lsp/src/checker.rs:169-175`); every other literal ends
  with `..Options::default()` or a helper's `..`.
- **`CompileTarget`** derives `Default`, native (`#[default]`,
  `crates/nova-resolver/src/lib.rs:2978-2985`); `std_modules()`
  (`:2988-2993`): `STD_MODULES` (22) or `WASM_STD_MODULES` (17,
  `:3012-3031`). WASM's has `$std.dom` and `$std.rt` and not io, fs,
  net, http, crypto, process or ui/ssr. `STD_INTERNAL = ["$std.rt",
  "$std.ui.backend"]` (`:3054`); `$std.ui.backend` is in both lists.

### 2.6 Building a dom program, by the probes

With the built binary, `nova check --target wasm` (and `nova build
--target wasm` for three) on scratch files, 120 to 155 ms each:
- `import dom` and a `fn main` using `create_element`, `set_text`,
  `body().append_child` and `add_event_listener`: clean, and E0092
  natively; built, `app.js`, `app.wasm`, `index.html`, `manifest.json`,
  `package.json`, 127 ms. `import dom::{…}` the same.
- `async fn main` with `fetch(…).await`: clean, built in 155 ms; with
  `FetchInit::new()`, `Header { … }` and `fetch_with(…).await`: clean,
  built in 140 ms.
- **What fails:** `dom::create_element("p")`, E0900 ("module-qualified
  paths are not supported yet") and three E0011; no `main`, E0601; no
  `import dom`, E0001; `create_element(3)`, E0010; `let l =
  window_add_event_listener(…)` then `l.remove()`, E0060 (`let mut` is
  clean); `.await` in a plain `fn main`, E0086.
- **An `@test` body is not checked outside test mode:** `@test fn
  nova_doctest() { let x: Int = "s" }` beside `fn main() {}` checks
  clean for WASM. And test mode is native only: `nova test` has no
  `--target`, and the dumps refuse `--test` with `--target wasm`
  (`crates/nova-cli/src/cmd/run.rs:681-684`).
- `nova build --target wasm FILE` on a loose file syncs nothing
  (`crates/nova-cli/src/project.rs:146-149`) and prints `built <dir>` on
  stdout (`crates/nova-cli/src/cmd/run.rs:218`). **6.7b's binary route**
  (`crates/nova-cli/tests/errors.rs:551-579`) runs `nova check --target
  wasm` with a fresh `NOVA_HOME`, the test's `NOVA_INDEX`, `NO_COLOR`
  and `RUST_BACKTRACE=0`, on threads (`:705-721`).

### 2.7 The outline snapshots

- `std_public_signatures_match_their_snapshots`
  (`crates/nova-cli/tests/stability.rs:77-92`): `document_std()`,
  `site.outline()`, one snapshot per page named by its title,
  `std::dom` → `stability__std_dom.snap`; `assert_all` (`:29-75`)
  fails on a page with no snapshot and on a `stability__std*.snap`
  that no page asserted.
- **23 `stability__std*.snap` today,** 905 lines: the front page
  (builtins and primitives alone, `crates/nova-doc/src/outline.rs:44-63`)
  and 22 module pages.
- **A projected `stability__std_dom.snap`,** written by a script from
  dom's source, not by nova-doc: 80 lines with its 4-line header, the
  eight records (four with `(private fields)`, each impl's methods
  sorted), then the 20 functions, `pub async fn fetch(url: String) ->
  Result<Response, FetchError>` among them.

### 2.8 What the records say

- **ADR 0047** left `std/dom` off the site (`:86`, `:169-184`, the
  backlog `:466`); ADR 0062 took it off the backlog (`:157-159`); the
  plan's decision 6 amends ADR 0047 (`docs/phase-6-plan.md:331-332`).
- **ADR 0064** promises "std's public API on both targets, `std/dom`
  included" (`:104-110`; `docs/stability.md:12-15`); its outline "does
  not hold … `std/dom` until 6.7a documents it" (`:427-428`); its note
  (`:659-663`) gives dom's page and snapshot to 6.7b2.
- **The READMEs** (`README.md:113-116`, `crates/nova-cli/README.md:69-72`)
  say dom is not on the site and point at its source.
  **`docs/stability.md`** names dom at `:15` and `:130`, "one snapshot
  per module" at `:213-214`, and nowhere says the site is native std's.
  The CHANGELOG's 6.2 line says "(22)" snapshots (`CHANGELOG.md:52-57`;
  23 since 6.4); 6.7b's lines are at `:144-150`. The next ADR is 0072.

## 3. The design

### 3.1 A target in `Options` (N1)

**The field** (`crates/nova-driver/src/analyze.rs`, after `index`):
```rust
    /// What the program is analysed for: that target's std modules and
    /// rules, and, for WASM, MIR lowered with `std/rt`, as `nova check
    /// --target wasm` lowers it (6.7b2 spec §3.1). Native by default, as
    /// the language server and every command but `--target wasm` check.
    pub target: Target,
```
`Target` is the crate's `nova_resolver::CompileTarget` (`lib.rs:27`);
its `Default` is `Native`, so `Options::default()` and every literal
ending in `..` keep their behaviour.

**What `analyze_program` does with it,** three changes, no other:
1. **std's modules:** `options.target.std_modules()` where it reads
   `nova_resolver::STD_MODULES` (`:160`), each registered as
   `<std/{short}>` as now; `std/test` under `tests` as now.
2. **The resolver:** `nova_resolver::resolve_program_for(options.target,
   …)` where it calls `resolve_program` (`:184`), the target's rules
   (E0092, E0900 for an `extern` the target refuses, `WASM_ONLY`
   builtins).
3. **MIR,** when it runs (`!module_only`, a program that runs, no
   error): after `keep_the_entry_main`, for WASM
   `crate::runtime_impls(&module, &resolved.definitions)`, then
   `nova_mir::lower_module_with(&module, &crate::mir_options(runtime.as_ref()))`;
   natively `runtime` is `None` and `lower_module_with` with default
   options is `lower_module` (`crates/nova-mir/src/mono.rs:93-95`).
   This is `check_program_counted_for`'s order.

The module's `//!` (`:4-8`, "`analyze` runs what `check_file` runs")
gains "for the target `Options::target` names". `analyze` (`:108-114`)
is unchanged.

**nova-lsp:** its two literals gain `target: Target::Native`, written
out (R3): the language server checks natively, as it does today
(`docs/errors/E0092.md:19-22`).

**Who passes WASM:** nova-doc's std analysis for the site (§3.2), with
`module_only` on, so MIR does not run there. The MIR part serves the
next caller that analyses a WASM program, and the driver's test (§3.9).

**Cost:** about 15 to 25 lines with docs in nova-driver, 2 to 4 in
nova-lsp.

### 3.2 dom on std's site (N1)

**Which modules: by rule, not by name** (R4). A std module joins the
site from the WASM analysis when its name is in `WASM_STD_MODULES`, is
not in `STD_MODULES`, and is not in `STD_INTERNAL`. Today that is
`$std.dom` alone (`$std.rt` is internal; `$std.ui.backend` is in both
lists and internal). A later WASM-only module joins the same way, with
its own page; one only native std has (`ui/ssr`) stays as it is, from
the native analysis.

**The WASM analysis** (R6), in `crates/nova-doc/src/model.rs`:
`std_analysis_for(target)` replaces `std_analysis()`, its body the
same with `target` in `Options` and `tests` on for native alone:
```rust
    let options = Options {
        tests: target == CompileTarget::Native,
        index: true,
        module_only: true,
        target,
        ..Options::default()
    };
```
`std/test` is native std's to document; dom needs no test module. An
error in the WASM analysis is a `Failure::Diagnostics`, as the native
one's (`:376-381`): std must check clean for both targets. `CompileTarget`
is imported as `nova_resolver::CompileTarget`, since `Target` in
`model.rs` is the index's (§2.4).

**The modules** (R7): a new `Ctx` method beside `std_package`
(`:1278`):
```rust
    /// The modules of this analysis that only WASM's std has, as std's
    /// site documents them (6.7b2 spec §3.2): `std/dom` today.
    fn wasm_only_modules(&self) -> Vec<Module> {
        let native = |n: &str| nova_resolver::STD_MODULES.iter().any(|(m, _)| *m == n);
        let mut pending = Vec::new();
        let mut modules: Vec<Module> = (self.users..self.defs.module_count())
            .map(|i| ModuleId(i as u32))
            .filter(|&m| {
                let n = self.defs.module_name(m);
                !native(n) && !nova_resolver::STD_INTERNAL.contains(&n)
            })
            .filter_map(|m| self.module(m, &mut pending))
            .collect();
        self.place(&mut modules, &mut [], pending);
        modules
    }
```
Its impls are placed among its own modules: dom's five are on its own
records (`Dest::Item`). An impl of a WASM-only module on a primitive or
on another module's type would find no page here and be dropped; dom
has none (§2.1), and `common::anchors`, which expects such a method on
its primitive's page, would fail if one came (§3.4).

**Where it is merged: the site's two builders alone** (R5). One
function, `std_site_package()`:
```rust
/// std's package as its site shows it: native std's, and each module
/// only WASM's std has (6.7b2 spec §3.2). The doc tests read
/// [`std_package`], native std's alone.
fn std_site_package() -> Result<Package, Failure> {
    let (mut package, _) = std_package()?;
    let wasm = std_analysis_for(CompileTarget::Wasm)?;
    package.modules.extend(Ctx::new(&wasm, true, false)?.wasm_only_modules());
    package.modules.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(package)
}
```
`document_std` takes `std_site_package()?` where it takes
`std_package()?`'s package; `document_package` pushes it where it
pushes `Ctx::new(&std, true, false)?.std_package()` (`:266-268`), its
own `std_analysis()` call removed. `std_package()` (`:297-301`), which
`std_doc_tests` reads, is unchanged: `nova test --doc --std` stays
native, and no doc text from the WASM analysis reaches its `FileDb`
(§2.3).

**What the page holds** (projected from `common::anchors`' scheme and
the outline; rendered first by the prototype, §6):
- **67 anchors:** `record.Element` … `record.FetchError`, the nine
  `record.R.field.f`, the 20 `fn.f`, the 30 `record.R.method.m`
  (`record.Element.method.query_selector` beside `fn.query_selector`;
  `record.Listener.method.remove` beside `record.Element.method.remove`).
- **Signatures with links,** each relative to `std/dom/index.html`:
  `Option` and `Result` to `../../std/core/index.html#type.Option` and
  `#type.Result`; `String`, `Int`, `Bool` to
  `../../std/primitive.String.html` and the like; dom's own records
  within the page (`relative`, `model.rs:685-688`, gives `../../`
  from a page two levels deep).
- **The docs:** `//!` and `///` rendered as Markdown, the examples
  highlighted as Nova.
- **No native page links into it:** no native std signature names a dom
  type; `std/ui/backend/wasm.nova` is internal and has no page.

**What else changes on the site:** every std page's sidebar lists `dom`
between `crypto` and `fmt`; the search index gains about 68 entries
(`std::dom::Response` beside `std::http::Response`); the outline gains
the page `std::dom` (§3.7), the front page's unchanged; a project's
site carries the page too; 36 files where there are 35.

**Cost:** 40 to 70 lines in `model.rs`, with the unit test's line
(§3.9). One std analysis more per `document_std` and
`document_package`; a WASM check of an empty `main` takes 129 ms
through the binary, so the research expects about 0.1 s more, unverified
here (§6).

### 3.3 `ALL` gains dom (N5)

- **`ALL: [(&str, &str); 23]`,** `("dom", DOM)` between `("crypto",
  CRYPTO)` and `("fmt", FMT)`, in the order its names sort (R8).
- **`DOM`'s doc** (`:23-27`) becomes: "`std/dom/lib.nova`, the page of a
  WASM build, which a program imports. Only a WASM build compiles it;
  std's site documents it from a WASM analysis of std (spec
  `docs/superpowers/specs/2026-12-23-phase-6-7b2-std-dom-design.md`
  §3.2; ADR 0072)."
- **`ALL`'s doc** (`:83-84`): "Every documented module, by its directory
  under `std/`: all but [`RT`] and `std/ui`'s backend, which only std's
  modules see. [`DOM`] is WASM's alone."
- **Its tests:** `every_std_module_is_embedded`'s extras lose
  `"dom/lib.nova"` (it is `ALL`'s now; the count stays 26), and
  `each_entry_is_its_own_file`'s lose `("dom/lib.nova", super::DOM)`;
  their doc comments follow.
- **Who sees the change:** nova-doc's three tests (§2.2). `std_is_documented`
  holds dom's 67 docs; `every_std_module_has_an_example` its `//!`
  example (§3.5); `gate.rs` its page, its 67 anchors and its links, on
  std's site and on the example's (`:113`), which `document_package`
  now carries (§3.2).
- **`every_std_module_has_an_example`'s doc** ("hold an example that
  runs", `std_docs.rs:29`) becomes "hold an example: one that runs as a
  doc test, or, for `std/dom`, one that `dom_docs.rs` builds for WASM"
  (R20).

### 3.4 `common::anchors` (N5)

The impl's type is looked up on the impl's own page first, then in its
package, `crates/nova-doc/tests/common/mod.rs:249-252` (R9):
```rust
                } else if let Some((_, _, page, prefix)) = types
                    .iter()
                    .find(|(p, n, at, _)| *p == s.package && *n == on && *at == s.page)
                    .or_else(|| types.iter().find(|(p, n, _, _)| *p == s.package && *n == on))
```
A Nova impl may name a type of another module of its package, which the
second lookup keeps (a project's site); std's impls are all beside their
types, so each finds its own page: http's `Response` methods
on `std/http/index.html`, and dom's records' on `std/dom/index.html`.
The comment "std's 17 modules" (`:148`) becomes "std's documented
modules, `nova_std::ALL`". About 5 to 8 lines.

This lands before dom joins `ALL` (§7): today it changes no expected
anchor, as no two std types share a name.

### 3.5 dom's examples (N2, N4)

**The form** (R10): plain ` ```nova ` blocks (`Block::Test`), no new
info word, no new block kind. Each is a whole program to build for WASM:
it imports what it uses, as std's other imported module, regex, shows
(`std/regex/lib.nova:54-56`, `:143-145`): `import dom` in the module
example, `import dom::{…}` naming each item an item example uses.
Hidden `# ` lines are allowed by the test (§3.6) but none is planned:
a reader copies the import. A block that awaits declares `async fn main`
itself (E0086 otherwise); a block that keeps state across events keeps
it in a record, as `tests/dom/counter.nova` does; `Listener.remove`
needs `let mut` (E0060). No `dom::` path (E0900).

**The `//!` example** (`:1-13`), after the paragraph on imports, with
one sentence before it: "Each example here is a program, which `nova
build --target wasm` builds." A counter, the 4.2 gate's program
(`tests/dom/counter.nova`), shortened:
```nova
import dom

// What the click handler changes, in a record it shares.
record Count { n: Int }

fn main() {
    let label = create_element("p")
    label.set_text("0 clicks")
    let button = create_element("button")
    button.set_text("Add one")
    let mut count = Count { n: 0 }
    button.add_event_listener(
        "click",
        |e: Event| {
            count.n = count.n + 1
            label.set_text("${count.n} clicks")
        },
    )
    body().append_child(label)
    body().append_child(button)
}
```

**Ten item examples** (N4), each under the item's `///` docs, after
its prose, drafts the prototype builds (§6):

| # | Item | What it shows |
|---|---|---|
| 1 | `create_element` (`:271`) | a list built off the page, `set_attribute`, `set_text`, `append_child`, then added to `body()` |
| 2 | `query_selector` (`:277`) | `match` on its `Option`: `Some(app)` gets text, `None` writes `console_error` |
| 3 | `query_selector_all` (`:282`) | a `while` over the array, a class set on each match |
| 4 | `element_by_id` (`:285`) | an `<input>`'s `property("value")` read, `set_property` to clear it |
| 5 | `Element.add_event_listener` (`:375`) | a link's `click` with `e.modified()`, `e.prevent_default()` and `history_push` |
| 6 | `Listener.remove` (`:389`) | `let mut listener = …`, removed after its first event |
| 7 | `set_timeout` (`:177`) | a message after a second, and a second timer `clear`ed before it runs |
| 8 | `set_interval` (`:192`) | a tick count in a record, the interval cleared from inside on the third tick |
| 9 | `fetch` (`:199`) | `async fn main`, `match` on the `Result`: `r.ok`, `r.status`, `r.body`; `e.message` |
| 10 | `fetch_with` (`:205`) | `FetchInit::new()`, `method`, a `Header`, `body`, a POST, its reply |

**Why these ten:** the items a program starts from (create, find, listen,
time, fetch) and the four that carry a rule a reader meets once:
`Option` from a lookup, `let mut` for `remove`, `async fn main` for
`.await`, a record for state a closure changes. `Event`'s methods, the
location and history functions and `console_error` appear inside them
(5 uses `history_push`; 2 `console_error`). Each `Timer`, `Listener` and
`FetchInit` method is either an example's subject or used in one.

**Two in full,** to fix the shape:
```nova
import dom::{FetchInit, Header, fetch_with}

async fn main() {
    let mut init = FetchInit::new()
    init.method = "POST"
    init.headers = [Header { name: "Content-Type", value: "text/plain" }]
    init.body = "Hello"
    match fetch_with("/api/notes", init).await {
        Ok(r) => println("${r.status}: ${r.body}")
        Err(e) => println("no reply: ${e.message}")
    }
}
```
```nova
import dom::{Event, history_push, location_pathname, window_add_event_listener}

fn main() {
    let mut listener = window_add_event_listener(
        "popstate",
        |e: Event| println("now at ${location_pathname()}"),
    )
    history_push("/settings")
    // The handler runs no more.
    listener.remove()
}
```
(After the research's `j_fetch_with` and `n_mut_listener` probes, with
`println`, as `tests/dom/fetch.nova` uses it.) Each example's text and
build is the prototype's (§6 item 1), its final text the plan's.

**What an example must not claim:** behaviour dom's docs do not state.
The examples are built, never run (N3, §10); the browser suites
(`crates/nova-cli/tests/wasm_tests.rs`, CI's `browser` job) hold dom's
behaviour.

**Size:** the module example about 20 lines, the ten 6 to 14 each,
with the fences and a lead-in line: 120 to 180 lines in
`std/dom/lib.nova`, comments all.

### 3.6 The examples test (N2, N3)

**The file:** `crates/nova-cli/tests/dom_docs.rs` (R11), one test,
`every_example_in_dom_s_docs_builds_for_wasm`, beside 6.7b's
`errors.rs`, through the binary.

**What it reads:** `std/dom/lib.nova` from the repository, at run time,
`\r\n` read as `\n`, never by `include_str!` (as `errors.rs` reads its
pages). A text scan, no parser (R12): each run of consecutive lines
whose text, less leading blanks, starts `//!` or `///` is one doc
text, its lines less that prefix; its owner is the first line after it
that is not blank, trimmed at its first `(`, `{` or `=`, or "the
module" for the `//!` run. Each doc text's blocks are
`nova_doc::code_blocks`; a block's line in the file is its run's first
line plus the line breaks before its `start` in the joined text.

**Its rules, each a failure naming `std/dom/lib.nova:<line> (<owner>)`:**
1. **Every block is plain:** `Block::Test` with no unknown word. An
   `ignore` block, another language, an error-index example
   (`nova,fixed,…`) or an unknown word is refused, so nothing in dom's
   docs escapes the build.
2. **No `@test`:** a line of the block that starts `@test` is refused,
   since a WASM build does not check an `@test` body (§2.6).
3. **The program:** hidden lines' `# ` cut (`nova_doc::hidden`, the doc
   tests' rule); leading `import` lines first; if a line starts `fn
   main(` or `async fn main(`, the rest as written, else the rest
   inside `fn main() {` … `}`. No `std/test`, no `@test` wrapper, no
   `block_on`.
4. **The build:** the program written to `main.nova` in a fresh
   directory with a fixed name, `nova-dom-docs-<k>` under the system's
   temporary directory, `k` the block's number; `nova build --target
   wasm -o out main.nova` run there, with `NOVA_HOME` fresh
   (`nova-dom-docs-<k>-home`), `NOVA_INDEX` a fresh empty directory of
   its own, `NO_COLOR=1`, `RUST_BACKTRACE=0` (6.7b's environment,
   `errors.rs:564-571`).
5. **Clean:** exit status success, stderr empty (no error, no warning),
   and `out/app.wasm` written. A failure prints the program and the
   stderr under its place.
6. **A floor:** at least 9 blocks, one in the `//!` docs and 8 on items
   (N4's lower bound), so that a scan that reads nothing fails.

**How it runs:** on threads, `std::thread::available_parallelism`, a
queue under a `Mutex`, every failure collected, sorted and asserted
once, as `errors.rs:705-729`.

**Cost:** 11 builds at 127 to 155 ms (§2.6), about 1.6 s serial and
under 1 s on four threads on Linux (estimate; §6 item 4), plus one more
test binary to link. About 120 to 180 lines.

**The native doc tests keep dom out,** and a line holds it:
`doc_std_runs_stds_doc_tests_inside_a_project_or_not`
(`doc_test.rs:394-450`) gains `assert!(!out.contains("\ntest
std::dom "), "{out}")` (R13), so dom's blocks merged into
`std_package()` by mistake are a red with a reason, beside the E0092
failures they would give.

### 3.7 The snapshot (N6)

`crates/nova-cli/tests/snapshots/stability__std_dom.snap`, written by
`INSTA_UPDATE=always cargo test -p nova-cli --test stability` once the
site holds dom (§7), its description `"std::dom"`. The prototype
compares it with the research's projection (§2.7) line by line; a
difference is a finding, not a fix to the snapshot. 24 std snapshots;
`stability__std.snap` unchanged. `std_public_signatures_match_their_snapshots`
then holds dom's signatures, and `assert_all` fails if the page goes
(the file belongs to no page) or the file does (a page with none). This
closes ADR 0064's "`std/dom` until 6.7a documents it" (`:427-428`); the
outline still holds no docs, so it does not say dom is WASM's alone
(its `//!` does).

### 3.8 The records

- **ADR 0072,** `docs/adr/0072-the-dom-module-in-std-s-documentation.md`
  (R1): §8.
- **The READMEs** (R15): the sentences that say dom is not on the site
  are rewritten in place, as they describe what is. `README.md:114-116`:
  "`import dom`, the WASM-only layer beneath them (elements, listeners,
  `location` and `history`, timers, `fetch`), is on the site too, with
  examples built for WebAssembly." `crates/nova-cli/README.md:69-72`:
  "std's documentation site, attached to each GitHub release, documents
  them, and `dom`, the WASM-only layer beneath them."
- **ADR 0047:** a dated note under "`std/dom` on std's site: decided, a
  pointer to its source" (after `:184`): `std/dom` is on std's site
  since 6.7b2, from a WASM analysis of std, with its examples built for
  WASM; ADR 0062 took it off the backlog; the table's row (`:86`) and
  the backlog's line (`:466`) are history.
- **ADR 0064:** a dated note under "What the outline does not hold"
  (after `:428`): `std/dom` is in the outline since 6.7b2,
  `stability__std_dom.snap`; which target has a module still is not.
  And one under the note at `:659-663`: done by 6.7b2.
- **ADR 0062** (after `:173`), **ADR 0070 §1** (after `:100`) and **ADR
  0071 §1** (after `:107`): one dated note each, `std/dom` in std's
  documentation done by 6.7b2.
- **The plan:** a dated note after 6.7b's (`:866-899`): 6.7b2 is done,
  with its figures; gate item 3's dom part held by the tests of §3.3 and
  §3.6. "This plan's `path:line`s stay `4fe11d55`'s."
- **The master spec:** a Phase-6 note after 6.7b's
  (`nova-spec/00-MASTER-SPEC.md:1063-1074`).
- **`docs/stability.md`:** checked, unchanged (R16): `:15` already
  promises `std/dom` on WebAssembly, and "one snapshot per module"
  (`:213-214`) now holds for dom too.
- **`std/lib.rs`'s words:** §3.3.
- **The CHANGELOG:** §8.

### 3.9 The Rust tests

- **nova-driver** (`crates/nova-driver/tests/analyze.rs`, beside
  `mir_runs_on_a_clean_program_unless_module_only`, `:107-128`), two
  tests on in-memory buffers (`mem`, `:22-29`):
  - `a_target_s_std_is_the_one_analysed`: `import dom` and a `main`
    calling `body().append_child(create_element("p"))`: native, E0092
    alone; `target: Target::Wasm`, no diagnostic, `module_only` off, so
    MIR runs with the runtime.
  - `a_wasm_analysis_lowers_mir`: a WASM program with no `main` but a
    `pub fn`: E0601 with `module_only` off, nothing with it on.
- **nova-doc's unit test** `std_is_one_package_of_modules_primitives_and_builtins`
  (`model.rs:1472-1532`): `"dom"` in its list between `"crypto"` and
  `"fmt"`; and a new unit test,
  `a_wasm_only_module_is_on_the_site_and_not_in_the_doc_tests`:
  `document_std()`'s std holds `std/dom/index.html` with
  `record.Element.method.append_child` and `fn.fetch`, `query_selector`'s
  signature links `core`'s `Option` page; `std_package()`'s modules
  hold no `dom`.
- **`std/lib.rs`'s two tests:** §3.3.

### 3.10 Departures, in one place

Each recorded in ADR 0072 (§8):
1. **std's site is no longer native std's alone** (N1): ADR 0047
   (`:169-184`), the 4.2 spec's §3.2 and `std/lib.rs`'s words said it
   was; one module comes from a WASM analysis.
2. **dom's examples are built, not run as doc tests** (N2, N3), unlike
   every other std module's: the plan's own words for them, "built for
   WASM, not run" (`docs/phase-6-plan.md:811-812`), and gate item 3's
   "std's documentation tests cover every public module, `std/dom`
   included" (`:54-55`) are met by `std_docs.rs`, `gate.rs` and
   `dom_docs.rs`, not by `nova test --doc --std`, which stays native.
3. **`every_std_module_has_an_example`** counts a block that a test
   builds for WASM as dom's example (R20), where its doc says "an
   example that runs" (3.5b §9.2).
4. **`nova_driver::Options` gains a field,** a public API change outside
   the promise (`docs/stability.md:65-66`).
5. **The READMEs are rewritten,** not given dated notes (R15).

## 4. CI

**What runs on this pull request:** `ci.yml` alone. No path of
`release.yml`'s pull request list (`release.yml:15-27`) changes: no
manifest, lock, build script, script, workflow or `tools/vscode-nova/`.

**Each job's expected result:**
- **Test** (three systems, `cargo test --locked --workspace
  --all-features`, `ci.yml:83-88`): green; one new test binary,
  `dom_docs`; the workspace's tests up by four (one in `dom_docs.rs`,
  two in nova-driver's `analyze.rs`, one in `model.rs`); the existing
  ones that now hold dom (`std_docs.rs`'s two, `gate.rs`'s two,
  `stability.rs`'s std test, `std/lib.rs`'s two, `doc_test.rs`'s std
  test) green. **Added time:** the dom examples, under 1 s on Linux on
  four threads, Windows' and macOS' read from their logs; the second
  std analysis in each `document_std`/`document_package` call, about
  0.1 s each (four calls: `gate.rs` 2, `stability.rs` 1, `model.rs`'s
  units 2 or more), all measured in §6.
- **Clippy and rustdoc** (three systems): Clippy under `-D warnings` on
  the new code and tests; `cargo doc` under `RUSTDOCFLAGS=-D warnings`
  reads `Options::target`'s doc, whose link-like words are in backticks.
- **MSRV (1.78):** `cargo check --locked --workspace` builds the
  libraries and binaries: `bool::then` (1.50) and a field are all the
  new code needs. The test uses `std::thread::scope` (1.63) and
  `available_parallelism` (1.59), no `LazyLock` (1.80) or
  `Option::is_none_or` (1.82).
- **Playground** (Linux): the compiler built for wasm32 embeds WASM's
  std, dom's new comments with it (about 6 KB, some 2 KB gzipped,
  estimated), under ADR 0063's 5,000,000-byte budget.
- **Selfhost** (three systems): unchanged; N reads the new lines as
  comments; no case is added. **Browser, Installed nova, Packaged nova,
  Rustfmt, Dependencies, VS Code extension:** as before; `nova fmt
  --check std` reads dom's new comments (§6 item 6 runs it).

**The network:** none. Each build of a loose file syncs nothing, and
runs under a local empty `NOVA_INDEX` and a fresh `NOVA_HOME` all the
same (§3.6); the prototype runs the test once inside a network cut (§6).
No draft pull request (R18).

## 5. Testing

Test first: each test seen to fail before its code; where it cannot,
a mutant shows its red. No test touches the network.

**New and changed tests and their reds:**
1. **nova-driver's two:** red at build before `Options.target` exists
   (E0560, no field `target`), then green; their runtime reds are
   mutants 6 and 7.
2. **`common::anchors`' lookup:** green before and after on today's 22
   modules (no shared name); its red is mutant 4, with dom in `ALL`.
3. **`dom_docs.rs`:** red on today's file (no block: the floor, rule
   6); green with the examples.
4. **`ALL` with dom:** `gate.rs`'s two red ("missing" dom's 67 anchors,
   `std/dom/index.html` absent) before the site merges dom; the model's
   unit tests red likewise; `std_docs.rs`'s two green, the examples
   being in (§7).
5. **`stability__std_dom.snap`:** red before it is written (a page with
   none), then green.
6. **`doc_test.rs`'s added line:** green before and after; its red is
   mutant 8.

**Mutants,** once in the prototype, by a script that applies each, runs
the named check, and restores the tree, recorded in ADR 0072, each
caught by the check named:
1. **An example that does not build** (`create_element(3)` in item 1):
   `dom_docs`, naming its line, its owner and E0010.
2. **An example in an `@test` wrapper of its own** (the block's body
   inside `@test fn t() { … }`, `fn main() {}` beside it): `dom_docs`'
   rule 2. With rule 2 dropped and mutant 1's error inside, the build is
   clean: the probe of §2.6, recorded as the rule's reason.
3. **dom dropped from the site** (`document_std` back to
   `std_package()`): `gate.rs`'s std test (67 missing, no page), the
   model's unit tests, and `stability.rs` (`stability__std_dom.snap`
   belongs to no page).
4. **The anchors' lookup reverted** (§3.4), dom in `ALL`: `gate.rs`'s
   std test, http's `record.Response.method.ok` and `.text` "missing" on
   `std/dom/index.html`.
5. **A `dom::` path in an example** (`dom::create_element("p")`):
   `dom_docs`, E0900.
6. **The target ignored by `analyze_program`'s std and resolver**
   (`STD_MODULES` and `resolve_program` kept): nova-driver's first test
   (E0092 on WASM); nova-doc's WASM analysis has no `$std.dom`: the unit
   tests, `gate.rs` and `stability.rs`.
7. **The target ignored by MIR** (`lower_module` kept, no runtime for
   WASM): nova-driver's first test only if native lowering of a dom
   program gives a diagnostic, which is unverified here; if no check
   catches it, ADR 0072 names it uncaught, held by the review (§9 risk
   5).
8. **dom merged into `std_package()`** (the doc tests' package):
   `doc_test.rs`'s std test, its new line and the E0092 failures.
9. **The snapshot changed** (a signature edited) or **deleted:**
   `stability.rs`.
10. **`import dom` dropped from an example:** `dom_docs`, E0001.
11. **`Listener.remove` on a `let`** (item 6): `dom_docs`, E0060.
12. **An `ignore` block, or a `nova,fixed,target=wasm` block,** in dom's
    docs: `dom_docs`' rule 1.
13. **The scan reading `//!` alone** (the `///` runs skipped):
    `dom_docs`' floor.
14. **dom dropped from `ALL`:** `std/lib.rs`'s
    `every_std_module_is_embedded` (dom no longer among the extras).
15. **The `//!` example removed:** `every_std_module_has_an_example`.
16. **A `dom_docs` run without its `NOVA_INDEX`:** not caught by a check
    (a loose file syncs nothing either way); named uncaught in ADR 0072.

A doc line or example that says what dom does not do is the review's
alone: the tests hold that each example builds, not what it shows.

**The review** (R19): the plan's one fresh reviewer reads every example
and every changed doc line of `std/dom/lib.nova` against dom's code
(each item an example uses, its signature, its docs' claims, the
`extern "js"` function it calls), that each example is the smallest
that shows its item and uses no item it does not import; reads the
rendered dom page once (the prototype's or its own `nova doc --std`);
and reads the Rust against §3. Its findings are fixed in one pass.

## 6. The prototype

A local branch from the spec's commit, never pushed, offline, before
the plan, as 6.7a's and 6.7b's were. It finds out, in this order:
1. **Every example, built for WASM:** the eleven of §3.5 written into
   dom's docs, each built by `dom_docs.rs`; each one's build time and
   any diagnostic; an example that needs a change to build is changed
   and the change recorded; one that cannot show its item cleanly goes
   to the user with the finding.
2. **The site's dom page:** `nova doc --std` with §3.1 to §3.3: the page,
   its 67 anchors (`gate.rs`), `check_links` empty, the relative form of
   its links to `core` and the primitives (§3.2), the sidebar, the
   search index's new entries; and a project's site (`gate.rs`'s
   example).
3. **The outline and the snapshot:** `stability__std_dom.snap` as
   written, against the projection (§2.7), line by line; `stability__std.snap`
   unchanged.
4. **Time:** `nova doc --std` before and after, three runs, median;
   `gate.rs`, `stability.rs`'s std test, `std_docs.rs`, the model's
   unit tests and `dom_docs.rs`, threaded and on one CPU, three runs,
   median; the new binary's build and link time.
5. **MIR for WASM in `analyze_program`:** what `lower_module` without a
   runtime gives on a WASM-resolved dom program (mutant 7), and the same
   with §3.1's runtime: no diagnostic.
6. **Green on Linux:** `cargo build`, `cargo test --workspace` (its
   counts before and after: four tests and one binary more), both
   Clippy commands, `cargo fmt --check`, `cargo doc` under `-D
   warnings`, `nova fmt --check` over `std`, `examples` and `selfhost`,
   the differential (`--test selfhost`); the playground for wasm32 and
   its gzipped size against `2e754929`'s, where the machine builds it.
7. **MSRV:** `cargo +1.78 check --locked --workspace` under
   `RUSTFLAGS=-D warnings`, where the machine has 1.78.
8. **The mutants of §5,** each seen red (or, for 7 and 16, recorded as
   not caught), the tree clean after each.
9. **The lines per part** (`git diff --numstat`): nova-driver and its
   tests; nova-lsp; `model.rs` and its tests; `std/lib.rs`;
   `common/mod.rs`; `dom_docs.rs`; `doc_test.rs`; dom's docs; the
   snapshot; the records.
10. **No network:** `dom_docs` run once inside a network cut, as 6.7b's
    examples were (ADR 0071 §14), green.
11. **What it cannot run:** Windows and macOS (this pull request's Test
    and Clippy legs, the examples' time there); a browser on the dom
    page (the review reads it as text, §5).

## 7. The cut

One pull request, "Phase 6.7b2: `std/dom` in std's documentation", in
tasks, test first, each a commit that leaves the workspace's tests, the
differential, `nova fmt --check`, Clippy, rustdoc and the snapshots
passing, merged by rebase on the user's word (R17):
1. `docs: the Phase 6.7b2 spec is approved`;
2. `Plan Phase 6.7b2: std/dom in std's documentation, and the spec's
   dated amendment`;
3. `feat: nova_driver's Options name a target` (§3.1, §3.9: the field,
   `analyze_program`, nova-lsp's two literals, nova-driver's two
   tests);
4. `test: common::anchors finds an impl's type on its own page first`
   (§3.4);
5. `docs: std/dom's examples, built for WASM by a test` (§3.5, §3.6:
   `dom_docs.rs`, red on the floor, then the eleven examples and the
   `//!` sentence; the `doc_test.rs` line, §3.6);
6. `feat: std/dom on std's site` (§3.2, §3.3, §3.7, §3.9: `ALL` with
   dom and `std/lib.rs`'s words and tests, red in `gate.rs`; then
   `std_analysis_for`, `wasm_only_modules`, `std_site_package` and the
   two builders; the unit tests; `every_std_module_has_an_example`'s
   doc; `stability__std_dom.snap`);
7. `docs: ADR 0072, the READMEs, and the notes for 6.7b2` (§8), before
   the review, so that the review reads the records too;
8. `6.7b2: the review's fixes`.

Task 5 before task 6, so that `every_std_module_has_an_example` holds
dom's example the moment dom joins `ALL`; task 4 before task 6, so that
the anchors are right the moment two std types share a name.

**Size** (estimate; §6 item 9 measures): the Rust 230 to 380 lines:
nova-driver 15 to 25 and its tests 30 to 45, nova-lsp 2 to 4,
`model.rs` 40 to 70 and its tests 20 to 35, `std/lib.rs` 8 to 12,
`common/mod.rs` 5 to 8, `dom_docs.rs` 120 to 180, `doc_test.rs` 3;
dom's docs 120 to 180 lines of comments; the snapshot 80; ADR 0072 150
to 300; the READMEs, notes and CHANGELOG 50 to 90. Smaller than 6.7a's
1,312 lines of code and far smaller than 6.7b's.

## 8. Records

- **ADR 0072, `docs/adr/0072-the-dom-module-in-std-s-documentation.md`**
  (R1): Status, with M1 and N1 to N6 quoted and the spec's approval;
  Context (the plan's 6.7 and gate item 3, ADR 0047's decision and ADR
  0062's reversal, ADR 0064's promise and its outline's exception, ADR
  0071 §1); Decision, in numbered sections tagged with the labels: the
  target in `Options` (N1, R2, R3); the WASM-only rule and the merge in
  the site's builders (N1, R4 to R7); `ALL` and the anchors (N5, R8,
  R9); the examples and their form (N2, N4, R10); the test, its rules and
  its route (N2, N3, R11 to R13); the snapshot (N6); the records (R15,
  R16); §3.10's departures; the figures (the prototype's counts and
  times); the mutants, the two uncaught named; the rule. Consequences:
  std's site is documented from two analyses; a WASM-only module joins
  it by the rule; dom's examples are held by a build, not a run; 6.7c
  and 6.8 follow, on the user's word. References.
- **`CHANGELOG.md`'s `[Unreleased]`,** after 6.7b's lines (`:144-150`),
  under **Added** (R16): "**`std/dom` on std's documentation site:** its
  page in `nova doc --std` and every project's `nova doc`, with
  signatures linked to std's other pages, examples that CI builds for
  WebAssembly, and its outline among the stability snapshots (6.7b2, ADR
  0072)." The 6.2 line's "(22)" (`:52-57`) is left as written then.
- **The READMEs, ADRs 0047, 0062, 0064, 0070 and 0071, the plan, the
  master spec, `docs/stability.md`, `std/lib.rs`:** §3.8.

Each note and the ADR take the day of the commit that writes them, by
the plan's `redate.sh`; the user's decisions keep theirs.

## 9. Risks

1. **dom's blocks in the native doc tests:** if the merge reached
   `std_package()`, `nova test --doc --std` would build them natively
   (E0092) and read their doc texts against the wrong `FileDb`. Held by
   the merge's place (§3.2), `doc_test.rs`'s line and mutant 8.
2. **An `@test` body is unchecked on WASM** (§2.6): a wrapper as the doc
   tests write it would pass a broken example. Held by the `fn main`
   wrapper and rule 2 (mutant 2).
3. **The `Response` clash in `common::anchors`:** false "missing" lines
   and http's method anchors unchecked. Held by §3.4, landed first
   (mutant 4).
4. **A WASM std that does not check clean:** the site would fail for
   every `nova doc`, a project's included, since a WASM analysis error is
   a `Failure`. Today a WASM check of an empty `main` is clean (§2.6);
   any change to WASM std that breaks it breaks `nova doc` at once, in
   `gate.rs` and `doc.rs`'s tests, which is where it should show.
5. **MIR for WASM in `analyze_program`:** unused by 6.7b2's callers
   (`module_only`); its only diagnostic difference from native lowering
   may be none a program gives (E0091 has no example,
   `crates/nova-cli/tests/errors.rs:26-30`), so a mutant may go
   uncaught (§5 mutant 7, §6 item 5); the review reads it against
   `check_program_counted_for`.
6. **Examples that build but mislead:** never run; the review reads each
   against dom's code (R19); the browser suites hold behaviour.
7. **A second std analysis per `nova doc`:** about 0.1 s, unmeasured
   (§6 item 4); `nova doc` for a project pays it too.
8. **A module only WASM's std has, with an impl on a primitive or on
   another module's type,** would lose that impl's page entry (§3.2);
   none exists; `common::anchors` would show it.
9. **Snapshot discipline:** with `INSTA_UPDATE` unset a missing
   snapshot's first run writes a `.snap.new` and fails (insta's default,
   not run here); the file is committed with task 6.
10. **The editor is unchanged:** the language server checks natively,
    so `import dom` is E0092 in an editor (`docs/errors/E0092.md:19-22`).
11. **`nova_driver::Options` gains a field:** a literal outside the
    workspace without `..` breaks; the crates' API is not promised.
12. **Stale counts nearby,** left as dated records: the plan's audit
    (`docs/phase-6-plan.md:195-199`) and the CHANGELOG's "(22)".

## 10. Not in 6.7b2

- **Running dom's examples,** in a browser or under the fake DOM: they
  are built (N3); the browser suites run dom's behaviour.
- **A WASM test mode** (`nova test --target wasm`), or a doc-test mode
  for WASM: a promised flag and a harness, out of scale.
- **A new block kind or info word** for WASM examples (N2).
- **dom in `nova test --doc --std`.**
- **The language server's target** (hover and checks on dom's names for
  WASM programs).
- **The site's build and deploy:** 6.8's, which renders std's site with
  the rest; the release's `std-docs` job is unchanged.
- **The references** (the language, the CLI, `nova.toml`): 6.7c's.
- **Saying on the page or in the outline which target has a module,**
  beyond dom's own `//!` prose.
- **Changes to dom's code, signatures or behaviour.**

## 11. Decisions

The user's, quoted as given: each option's name in Thai ends "(แนะนำ)",
"recommended"; the words after it say what was chosen.

**From 6.7b's brainstorm of 2026-12-20,** recorded in ADR 0071:
- **M1** "แยก std/dom เป็น 6.7b2 (แนะนำ)" ("split `std/dom` off as
  6.7b2"): `std/dom` in std's documentation is its own pull request,
  6.7b2, after 6.7b and before 6.7c (§1).

**From 6.7b2's brainstorm of 2026-12-23:**
- **N1** "วิเคราะห์ std แบบ WASM เพิ่ม (แนะนำ)" ("analyse std for WASM as
  well"): `nova_driver::Options` gains a target; nova-doc analyses std a
  second time for WASM and merges the WASM-only module, `dom`, into
  std's site, with typed signatures and links to the native pages of
  `Option`, `String` and the rest (§3.1, §3.2).
- **N2** "block nova ธรรมดา + test เฉพาะ (แนะนำ)" ("plain nova blocks
  and a test of their own"): dom's examples are plain ` ```nova `
  blocks, no new syntax; `dom` stays out of the native doc tests (`nova
  test --doc --std`); a nova-cli test takes every block of dom's docs,
  wraps it in `fn main() { … }` unless it declares `main`, and builds it
  for WASM, requiring no diagnostic (§3.5, §3.6).
- **N3** "build เต็ม (แนะนำ)" ("a full build"): the test runs `nova
  build --target wasm`, not `nova check` (§3.6).
- **N4** "module + 8–12 item หลัก (แนะนำ)" ("the module and 8 to 12 main
  items"): one example in dom's `//!` docs and about 8 to 12 on its main
  items (§3.5: ten).
- **N5** "ใส่ + แก้ test helper (แนะนำ)" ("put it in, and fix the test
  helper"): `dom` joins `nova_std::ALL`, so `std_is_documented`,
  `every_std_module_has_an_example` and `gate.rs`'s pages and anchors
  hold it; `common::anchors` is fixed so that dom's `Response` and
  http's each keep their own page; dom's examples stay out of the native
  doc tests (§3.3, §3.4).
- **N6** "เพิ่ม snapshot (แนะนำ)" ("add a snapshot"): a new
  `stability__std_dom.snap` from the site's outline (§3.7).

**Made in this spec, each a recommendation for the user to approve or
change,** with its alternatives and their costs:

- **R1. Names:** this spec,
  `docs/superpowers/specs/2026-12-23-phase-6-7b2-std-dom-design.md`;
  the plan, `docs/superpowers/plans/2026-12-23-phase-6-7b2-std-dom.md`;
  ADR 0072, `the-dom-module-in-std-s-documentation`; the branch
  `claude/loving-archimedes-frtf5q-67b2`; the labels N and R.
  *Alternatives:* any; a shorter ADR slug, `std-dom-on-std-s-site`
  (the ADR covers the examples and the test too).
- **R2. `Options.target`, one field, native by default,** and
  `analyze_program` following `check_program_counted_for` in all three
  places, MIR's runtime included. *Alternatives:* std and resolver only,
  MIR left native (a WASM analysis that runs MIR would not be what
  `nova check --target wasm` runs); a separate
  `analyze_program_for(…, target)` (two entry points to keep in step;
  `Options` already carries what the analysis is for); nova-doc
  resolving WASM std itself (it would copy the driver's pipeline).
- **R3. nova-lsp's two literals name `target: Target::Native`.**
  *Alternative:* `..Options::default()` (two lines shorter; a later
  field would no longer break the literal on purpose, which is how
  these two read today).
- **R4. The WASM-only rule** ("in `WASM_STD_MODULES`, not in
  `STD_MODULES`, not in `STD_INTERNAL`"), computed in nova-doc.
  *Alternatives:* naming `$std.dom` (a later WASM-only module would be
  silently off the site); a constant in nova-resolver (a third list to
  keep beside the two it is derived from).
- **R5. The merge in `document_std` and `document_package` alone,**
  through `std_site_package()`; `std_package()` stays native for the doc
  tests. *Alternative:* the merge in `std_package()` and a skip in
  `doctest::collect` for modules the native analysis lacks (5 to 10
  lines more, and the doc tests' `FileDb` would meet a doc text from
  another analysis, §2.3).
- **R6. The WASM analysis:** `index` and `module_only` on, `tests` off;
  its errors a `Failure`. *Alternatives:* `tests` on (resolves
  `std/test` under WASM's rules for nothing); errors as warnings, the
  site built without dom (a broken WASM std would ship a site without
  dom, unseen).
- **R7. `wasm_only_modules` places impls among its own modules,** no
  primitives. *Alternative:* building the WASM `Ctx`'s whole std package
  and keeping its WASM-only modules (every WASM std module rendered
  again for nothing; a WASM-only module's impl on a primitive would then
  land on a page the site never writes).
- **R8. `ALL` alphabetical, `dom` between `crypto` and `fmt`.**
  *Alternative:* `dom` last (it would hide the anchors' clash, §3.4, by
  order alone).
- **R9. `common::anchors` looks on the impl's own page first,** then in
  its package. *Alternative:* the package and module both required (a
  project's impl on another module's type would lose its anchors).
- **R10. The examples' form:** plain blocks, each a whole program with
  its import written out, `import dom` in the `//!` example and `import
  dom::{…}` in the others, as regex's docs do; no hidden line planned.
  *Alternatives:* `# import dom` hidden (shorter blocks; a reader who
  copies one gets E0001); examples without `main` throughout (the
  wrapper allows it; a block with a record or `async fn main` needs one
  anyway, so one form reads more evenly).
- **R11. The test in a new file, `crates/nova-cli/tests/dom_docs.rs`,**
  through the binary. *Alternatives:* a test in `wasm_tests.rs` (no
  new binary to link; a 3,185-line file gains a scanner); in
  `doc_test.rs` (no new binary; the file is about `nova test --doc`,
  which dom's examples are not part of); in process through
  `analyze_program` with R2's target (no process per example, rendered
  diagnostics in memory; not N3's full build, and no codegen).
- **R12. The scan is textual,** doc runs and their owners by lines.
  *Alternative:* the parser's `docs` on each item (exact names; nova-cli
  has nova-parser, and about 40 lines more to walk records, fields and
  impls).
- **R13. `doc_test.rs`'s std test asserts no `std::dom` doc test.**
  *Alternative:* none (mutant 8 is red by the E0092 failures alone, its
  reason left to the reader).
- **R14. The examples test's environment:** a fixed temporary name per
  block, a fresh `NOVA_HOME` and an empty `NOVA_INDEX` of its own per
  build, `NO_COLOR`, threads, every failure collected; clean means exit
  success, empty stderr and `app.wasm` written; a floor of 9 blocks.
  *Alternatives:* serial (about 1.6 s on Linux, more on Windows); an
  exact count of blocks (every added example edits the test); no floor
  (a scan that finds nothing passes).
- **R15. The READMEs rewritten in place,** not given dated notes: they
  describe what is. *Alternative:* dated notes under the old sentences
  (a reader meets the history of a README).
- **R16. `docs/stability.md` unchanged; the CHANGELOG under Added,** one
  bullet; the 6.2 line's "(22)" left. *Alternatives:* a line in "How the
  promise is held" naming dom's snapshot (`:213-214` already says one
  per module); "(22)" corrected to 24 (an edit of a dated entry).
- **R17. The cut of §7,** test first, eight commits, the anchors and the
  examples before `ALL`. *Alternative:* the site and the examples in one
  commit (fewer commits; a red in `every_std_module_has_an_example` and
  one in `gate.rs` would then be one step).
- **R18. One pull request, no draft.** *Alternative:* a draft for
  Windows and macOS first (one more CI round, for a test whose route
  6.7b's `errors.rs` already runs on three systems).
- **R19. One fresh review,** reading every example and doc line of dom
  against dom's code, the rendered page once, and the Rust against §3;
  one fix pass. *Alternative:* two readers, docs and Rust (the docs are
  about 150 lines; one reader holds both).
- **R20. The Rust tests of §3.3 and §3.9:** nova-driver's two in
  `tests/analyze.rs` on in-memory buffers; the merge's unit test in
  `model.rs` beside `gate.rs`; `every_std_module_has_an_example`'s doc
  naming dom's built example, its body unchanged. *Alternatives:* the
  driver's change tested only through nova-doc's site; `gate.rs` alone
  (it holds anchors and links, not that the doc tests' package lacks
  dom); a dom-only branch in `every_std_module_has_an_example` (a second
  reader of `dom_docs.rs`' rule).

**The user's answer on this draft, 2026-12-23, verbatim:**
- **On the spec:** "อนุมัติครับ", with R1 to R20 as drafted.

## 12. Gate

6.7b2 is done when its pull request is merged by rebase on the user's
word, CI green on it and on `main`'s merged commit, and:
- **the plan's gate item 3, its part that is 6.7b2's**
  (`docs/phase-6-plan.md:54-55`): **std's documentation tests cover
  every public module, `std/dom` included:** dom in `nova_std::ALL`,
  its `//!` docs and its 67 items' docs held by `std_is_documented`, its
  `//!` example by `every_std_module_has_an_example`, its page, its 67
  anchors and its links by `gate.rs`'s two tests, every example built
  for WASM by `every_example_in_dom_s_docs_builds_for_wasm`, and its
  signatures by `stability__std_dom.snap`;
- **what the decisions add:** `Options.target`, held by nova-driver's
  two tests (N1); dom out of the native doc tests, held by `doc_test.rs`
  (N2); a full build, not a check (N3); the module example and ten item
  examples (N4); the anchors' lookup by page (N5); the snapshot (N6);
  every example and doc line read against dom's code by the fresh
  review (R19);
- **CI green on three systems:** Test, Clippy with rustdoc, Selfhost,
  Installed nova; Playground and Browser; MSRV 1.78; fmt and the
  package gate; the differential holds, and the bootstrap, S1 == S2 ==
  S3;
- **ADR 0072 and §3.8's notes are merged,** the READMEs saying dom is on
  the site.

Gate item 3's other parts: 6.7a's and 6.7b's are done; the references'
doc tests are 6.7c's; the book's is 6.8's, as is gate item 4's site
with `std/dom` (`:59-62`), which renders the page this pull request
adds.

## Amendment (2026-12-23)

What the prototype (`proto/6-7b2`, local, from `1807a61c`) and the split
(`split/6-7b2-p`) found where this spec is wrong, incomplete or departed
from, each with its evidence, as the main session's record of 2026-12-23
has it. The plan (`docs/superpowers/plans/2026-12-23-phase-6-7b2-std-dom.md`)
carries each one out; ADR 0072 records the figures. Every figure is local:
one Linux machine, four CPUs, stable Rust, debug builds but the
playground's figures (item 13's), from `--profile playground`.

1. **`nova doc`'s second analysis costs about 0.15 s, not 0.1 s** (§3.2's
   cost, §6 item 4, §9 risk 7). `nova doc --std`, three runs each, the
   debug binary: 250, 255 and 251 ms before (median 251), 396, 402 and 401
   ms after (median 401): +150 ms. The base itself read 251 ms, not §2.4's
   279 to 315 ms (the research's run). A project's site
   (`examples/05-geometry`) 606 ms (median), its 39 files holding the dom
   page. The tests that document std pay it in each call: `gate.rs` 0.46 s
   to 0.69 s (+0.23 s), `nova-doc`'s units 1.80 s to 2.88 s (+1.08 s),
   `stability.rs` 0.24 s to 0.44 s for its std test (+0.20 s) (four
   threads, the medians of three runs after; the "before" figures from
   single cargo runs, `stability.rs`' for its three tests).
2. **Mutant 4 finds nine of http's methods missing, not two** (§5 mutant 4,
   which names `record.Response.method.ok` and `.text`): with the old
   lookup and dom in `ALL`, every method of http's `impl Response` is
   expected on `std/dom/index.html`: `html`, `json`, `json_body`,
   `not_found`, `ok`, `redirect`, `text`, `to_bytes` and `with_cookie`, on
   both `gate.rs` tests (the prototype's mutant 4, and the split's
   throwaway at its `t4-code`, the lookup's hunk reversed). The plan runs
   mutant 4 at its Task 4, the moment dom is in `ALL`, as Task 2's red
   (§5 item 2).
3. **Mutant 8 is caught by the doc tests' build, before R13's line**
   (§5 items 6 and 8, §3.6's last paragraph, R13, §9 risk 1): with dom
   merged into `std_package()`, `nova test --doc --std` fails to build,
   `Unexpected failure` and 14 `error[E0092]`, each pointing into another
   std file (`std/time/lib.nova:10:68` among them): the `FileDb` mismatch of
   risk 1, made visible. The new `assert!(!out.contains("\ntest std::dom
   "))` is never the line that fires: it is a backstop never seen red
   first, its reason the risk it names.
4. **The scan's doc runs are by prefix, and `////` is not a doc line**
   (§3.6, "each run of consecutive lines whose text ... starts `//!` or
   `///`"): a change from `//!` to `///` starts a new doc text, and a line
   starting `////`, a plain comment as the lexer reads it, ends a run
   (`dom_docs.rs`' `doc_line` and `examples`). No effect on dom's file.
5. **Sizes beyond the estimates** (§3.5, §3.6, §7's size, §8), `git diff
   --numstat 1807a61c..` the prototype: `dom_docs.rs` 241 lines (120 to
   180); dom's docs 185 (120 to 180); ADR 0072 362 (150 to 300); nova-lsp
   4 added and 2 removed (2 to 4); `std/lib.rs` 10 and 10 (8 to 12);
   `common/mod.rs` 10 and 2 (5 to 8); the code and tests in all 404 and 29
   (230 to 380). Within them: nova-driver 19 and 4, its tests 39 and 1,
   `model.rs` 41 and 9 and its units 34, `doc_test.rs` 3, `std_docs.rs` 3
   and 1, the snapshot 80, the notes 66 and 5. The patches: 1,602 lines;
   the tree from `1807a61c`, 23 files, 1,097 lines added, 34 removed.
6. **Mutant 16 runs only inside the network cut** (§5 mutant 16, §6 item
   10): a `dom_docs` build without its `NOVA_INDEX` would mean the default
   index if it reached for one, so it is never run with the network up.
   Inside the cut, `NOVA_INDEX` unset, it passed (0.35 s), no line saying
   the network is unreachable: uncaught, as §5 says, a loose file's build
   syncing nothing either way. The committed `dom_docs` passed there too
   (0.36 s), after a proof in a namespace of its own and again inside:
   interfaces `lo` alone, connects to 192.0.2.1:443 and 127.0.0.1:443 each
   `ENETUNREACH` at once. The plan's script exits 1 if mutant 16 fails
   there, or prints such a line, since that would be a finding.
7. **Mutant 7 stays uncaught, and §6 item 5 is answered:** with
   `lower_module` kept for WASM, nova-driver's tests are all green; a probe
   beyond §5 (7p) analysed three dom programs for WASM with MIR on, the
   counter, `fetch_with` and a timer cleared, and each gave no diagnostic,
   and its control without the mutant (7c) the same: native lowering of a
   WASM-resolved dom program gives no diagnostic a program shows today,
   nor does §3.1's runtime. Held by the review (§9 risk 5). A probe beside
   mutant 2 (2b), rule 2 dropped with mutant 1's error inside an `@test`
   wrapper, built clean: rule 2's reason (§2.6), seen.
8. **The snapshot equals the projection, and its red in the cut is the
   other half of `assert_all`** (§2.7, §3.7, §5 item 5): written by
   `INSTA_UPDATE=always` once the site held dom, `stability__std_dom.snap`
   is the research's projection byte for byte (80 lines, `diff` empty); 24
   `stability__std*.snap`, `stability__std.snap` unchanged. The split puts
   the file in the site's tests block, before the code, so its red there is
   "these snapshot files belong to no page", not "a page with none"; the
   plan applies the file as the prototype wrote it and never sets
   `INSTA_UPDATE` (no `.snap.new` is written).
9. **ADR 0047's section is `:170-184`, and the Rust crates' item in
   `docs/stability.md` is `:66-67`** (this spec's header, §2.8 and §3.10
   item 1 cite `:169-184`; §1 and §3.10 item 4 cite `:65-66`): at
   `1807a61c` ADR 0047's line 169 is blank and its section starts at 170;
   `docs/stability.md`'s line 65 ends the item before, and "The Rust
   crates ... their API changes with every release" is 66 to 67. ADR
   0072 carried the spec's ranges until the split's `cites72.py` failed on
   them (`cites: FAILED (3)`, two `:169-184` and one `:65-66`); the main
   session fixed the three in ADR 0072 (`cites: ok 17, paths 24`). Read
   this spec's own citations as `:170-184` and `:66-67`.
10. **The mutants as run:** twenty entries by one script: §5's 1 to 15,
    with 9 (the snapshot edited, deleted) and 12 (`nova,ignore`,
    `nova,fixed,target=wasm`) in two forms each, and the three probes of
    items 7 and 2 (2b, 7p, 7c); sixteen caught as expected, one uncaught as
    allowed (7), the probes as tried, 0.3 to 15.8 s each, the tree clean
    after each; and mutant 16 in the cut (item 6): 21 runs, as ADR 0072
    §10 counts them. §5's "each caught by the check named" holds for all
    but 7 and 16, which §5 itself names. The plan writes the script at its
    Task 4, whose tree first holds every file it edits, and runs it whole at
    the last commit.
11. **The examples' words beyond §3.5's drafts:** three lead-in sentences
    of the prototype's, the counter's "This one is a counter: a button, and
    a line that counts its clicks.", `fetch`'s "Awaiting it takes an `async
    fn`, here `main`." and `remove`'s "`remove` changes the listener, so a
    program holds it with `let mut`."; two `let _ =` dropped (set_timeout's
    and add_event_listener's examples) to match the counter; `fetch`'s `Ok`
    arm and one comment rewrapped within 80 columns. Every example built
    clean on its first draft, so none needed a change to build (§6 item 1).
    §3.5's table says item 6 (`Listener.remove`) removes the listener
    "after its first event"; its full text, which §3.5 gives and the
    prototype kept, removes it after `history_push`, before any event: the
    full text stands, and the review (R19) reads it against `remove`'s docs.
12. **The examples' and the test's times are within §2.6's and §3.6's
    estimates:** each example built in 111 to 119 ms through the binary
    (§2.6's 120 to 155 ms were `nova check`s and three builds of the
    research's), `app.wasm` 5,105 to 28,377 bytes; the test, threaded, 0.33
    to 0.37 s, and on one CPU 1.19 to 1.30 s (§3.6: under 1 s on four
    threads, about 1.6 s serial); its binary built and linked in 6.0 s.
13. **The playground's module grows by 2,457 bytes gzipped, 10,240 raw**
    (§4: about 6 KB and some 2 KB gzipped): 2,381,223 bytes raw and 736,257
    gzipped (`build.mjs` without `wasm-opt`, binaryen not being here),
    against 6.7b's last local figures, 2,370,983 and 733,800, not a build of
    `2e754929` (§6 item 6's base was not rebuilt; the prototype worked on
    its own branch). Under ADR 0063's 5,000,000.
14. **The suite's base is 6.7b's figure, not a run** (§6 item 6, "its
    counts before and after"): the prototype ran only the four crates' tests
    at `1807a61c`, and took `3022 1 9 120` from 6.7b's last local runs
    (the plan's replay, at its Task 0 on `1807a61c`'s tree, ran the whole
    suite: `3022 1 9 120`, the same); the
    split ran the whole suite at its Task 1 (`3024 1 9 120`) and from its
    Task 4 on (`3026 1 9 121`): four tests and one binary more, as §4
    says. Rust 1.78's check ran here (`cargo +1.78 check --locked
    --workspace` under `-D warnings`, clean); CI's MSRV job's wasm32 check
    did not (1.78 has no wasm32 target here, §6 item 7).
15. **R18's reason, corrected** (§11 R18, "a test whose route 6.7b's
    `errors.rs` already runs on three systems"; found by the plan's
    second fact-check): `errors.rs` runs `nova check --target wasm` on its
    `target=wasm` examples (`crates/nova-cli/tests/errors.rs:551` at
    `2e754929`), not a build; the route `dom_docs` takes, `nova build
    --target wasm` on a loose file, is `wasm_tests.rs`'
    (`a_single_file_gets_the_generated_page_and_a_manifest`, `:686`), run
    on the three systems. R18 stands.
