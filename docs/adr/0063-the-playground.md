# ADR 0063 — The playground

## Status

Accepted (2026-11-29). Branch `claude/loving-archimedes-frtf5q-61`
(`docs/superpowers/specs/2026-11-28-phase-6-1-the-playground-design.md`,
which the user approved on 2026-11-28 as drafted, and its plan
`docs/superpowers/plans/2026-11-28-phase-6-1-the-playground.md`),
written as 6.1's prototype was built, from `main` at `9142d541` (6.0,
#153). It carries out ADR 0062 decision 3. CI's figures (§12) are from
the prototype's draft pull request #154, measurement only, closed
unmerged, as 5.5a's #144; every job passed. It names `main`'s commits
only.

The user's decisions, each of 2026-11-28, quoted in the spec's §11 and
its dated amendment:
- **B1 to B12,** the brainstorm's: a new crate, not published (B1); the
  target in a Playground job and in the MSRV job on 1.78 (B2, B3);
  `[profile.playground]` (B4); `std/dom` in a sandboxed frame with one
  example (B5); a `<textarea>`, no npm package (B6); no share links
  (B7); a fixed list of eight (B8); the compiler in a worker (B9); no
  network for programs (B10); no release asset (B11); the limits
  asserted in CI (B12).
- **The spec,** "อนุมัติตามร่าง (แนะนำ)", approved as drafted; **the
  prototype's resources,** "ให้ draft PR หาคำตอบ (แนะนำ)": no local 1.78
  target and no local binaryen, the draft pull request measuring them.
- **R1,** "ใช้ z ไม่มี LTO (แนะนำ)": `z` without LTO (§4). **R2,** "ใช้
  classic worker (แนะนำ)": console programs in a classic worker (§6).
  **R3,** "ยอมรับ + บันทึก (แนะนำ)": a looping `std/dom` program in the
  headless shell, accepted and recorded (§13). **R4:** the push and the
  draft pull request, allowed. **R5,** "บันทึก ดูอีกทีใน PR จริง
  (แนะนำ)": Linux `selfhost.rs` over its line on #154, the runner's
  (§14). **R6,** "บันทึกไว้ แก้ทีหลัง (แนะนำ)": MSRV's cache step under
  cargo 1.78, recorded and not fixed in 6.1 (§14).

The review of the branch (the plan's Task 6, Step 9) found ten things,
R1 to R10, fixed in a commit of their own after the records and
recorded where each falls. The user ruled on two: **R1,** "รวม write +
เพดาน 1 MB แล้วหยุด (แนะนำ)": a program's output batched in its frame and
capped at 1 MB in the pane, the program stopped past that (§6); **R4
and R5,** "แก้ R4 + บันทึก R5 (แนะนำ)": `import main` named as `nova`
names it (§1), and the equality test's comparison with the native front
end recorded (§9).

Part 1 (the Rust side and the shim) built what §1 to §5 record: the
crate, codegen's thread on wasm32, the shadow stack, the profile and the
print hook, with the host tests (§9). Part 2 (the page, its tests and
CI) built §6 to §10: R1's profile, the page and its build, the fixed
list, the Node and Chromium tests, the CI job and the MSRV step. Part 3
wrote the records: §11 to §16 and the Consequences, with CI's figures.

## Context

ADR 0062 decision 3 makes the playground S0 in the browser: S0's front
end, from the lexer to MIR, and its WASM backend, built for
`wasm32-unknown-unknown`, compile one source text in the page, std
embedded, into diagnostics or `app.wasm` and `app.js`; the program runs
in a sandbox away from the site's origin, through hand-written JS glue,
with no `wasm-bindgen` (`docs/adr/0062-phase-6-scope.md:114-139`). Its
limits: the compiler under 5 MB gzipped; hello world compiled in under
2 s in Chromium; every depth case at the parser's limit, 128, survived
with no trap; 6.1's gate measures the size and hello world's time again,
in CI (`:125-128`). A long function body, which overflows codegen's
recursion in the browser, is caught on the page (Q1), and S0's codegen
does not change before the freeze (`:129-134`). Decision 12 asks the
crate and the CI target in 6.1's spec (`:186-191`), which B1 to B3
answered.

The spike of 2026-11-26, its code not committed, measured S0's parts
built for wasm32 on Rust 1.97 (ADR 0062's figures, `:193-228`): at `z`
with LTO, one codegen unit and `strip`, 519,967 bytes gzipped (1,534,479
raw), hello world's first compile 126 ms in Chromium, the compiler ready
60 ms after navigation; every depth case at 128 survived on the main
thread and in a worker; Rust's shadow stack, 1 MiB by default, passed
at 768 KiB and trapped at 512 KiB at 128; in a worker 1,500 `if`s in a
row compile and 2,000 overflow, 600 `while` loops and 800. It left
unmeasured a build on 1.78, the size after `wasm-opt`, Chromium in CI, a
worker's exact headroom and `std/dom` programs (`:225-228`). The spec's §6 gave the
prototype those, and how `cdylib` and `rlib` build under the profile,
what a sandboxed `srcdoc` frame allows, and whether `Cargo.lock` keeps
`version = 3`.

## Decision

### 1. The crate `nova-playground` (B1)

**Files,** in `crates/nova-playground/`: `Cargo.toml`; `build.rs` (§3);
`src/lib.rs`, 405 lines, the API, the copied front end and six unit
tests; `src/abi.rs`, 149 lines, the C ABI; `tests/` (§9).

**The manifest:** the workspace's version, edition, `rust-version`,
licence and links; `publish = false` under a comment saying why
(`crates/nova-playground/Cargo.toml:10-14`); `crate-type = ["cdylib",
"rlib"]` and `bench = false` (`:16-23`); `nova-ast`,
`nova-codegen-wasm`, `nova-diagnostics`, `nova-hir`, `nova-lexer`,
`nova-mir`, `nova-parser`, `nova-resolver` and `nova-typeck` as `{
workspace = true }` (`:25-34`), the exact pins `release_manifests.rs`
asks, `nova-std` coming through the resolver; the dev-dependency
`nova-driver` by path (`:36-39`). It is not in `[workspace.dependencies]`,
which holds the published crates. **`cdylib` and `rlib`:** on wasm32 the
`cdylib` is the module, with its exports; the `rlib` is what the host
tests link. Host builds also link an export-less shared library: 0.5 s
for the member locally.

**The API, on every target** (`crates/nova-playground/src/lib.rs:28-57`):
`FILE_NAME`, `"main.nova"`; `Outcome`, `Compiled { wasm, js, page,
warnings }`, `Failed { text, errors }` or `Internal { text }`; and
`compile(source: &str) -> Outcome`, which compiles `source` as `nova
build --target wasm` compiles a loose `main.nova` alone in its
directory, std embedded.
- **`page`** is true when MIR imports one of `std/dom`'s functions, an
  extern of `ExternAbi::Js` whose symbol starts with `dom_` (`:117-125`);
  all 58 of `std/dom`'s externs are `dom_…`, and `std/rt`'s own `host_…`
  externs, which every program that collects reaches, do not count.
- **A `Limit`** of WebAssembly's is `Failed`: the warnings, then
  `Error: ` and its words, as `nova` ends with it, and one error
  (`:70-77`). **Any other error of the backend's or the shim's** is
  `Internal`, under `build_program_wasm`'s context, "internal WASM
  codegen error (this is a compiler bug)", laid out as `anyhow` reports
  `main`'s error, with its "Caused by:" lines and never a backtrace
  (`:78-115`); it is built from the error's chain, so the crate needs no
  `anyhow`.

**The C ABI** (`src/abi.rs`), compiled on wasm32 alone (`lib.rs:17-18`):

| Export | Signature | What it does |
|---|---|---|
| `alloc` | `(len: usize) -> *mut u8` | a buffer for the source's UTF-8 (`abi.rs:55-63`) |
| `dealloc` | `(ptr: *mut u8, len: usize)` | frees it (`:65-74`) |
| `compile` | `(ptr: *const u8, len: usize) -> *const u32` | nine words: the status; `app.wasm`'s, `app.js`'s and the text's address and length; the error count; `page`, 0 or 1 (`:76-125`) |
| `panic_info` | `() -> *const u32` | two words a panic hook fills: the message's address and length, zero until a panic (`:127-132`) |

Status 0 is compiled, the text holding the warnings; 1 failed; 2
internal. A compile first copies its source, invalid UTF-8 replaced, not
refused (`:90-92`), then drops the last compile's buffers (`:93-94`),
which live until then: so a caller may pass one of them back as the
source, as `compile`'s `# Safety` says (the review's R9). The module
imports nothing and exports `memory` with the four. The panic hook is
set at the first compile (`:134-149`); a panic traps after it (`panic =
"abort"` on wasm32), so JS takes `panic_info`'s address when it
instantiates (`tools/playground/compiler.js:56-62`) and reads the
message from memory after a trap, never calling the dead instance. **All
the crate's `unsafe` is in `abi.rs`,** allowed there (`abi.rs:15`)
against the crate's `#![deny(unsafe_code)]` (`lib.rs:15`), for 6.6's
inventory; `#[no_mangle]`, the form 1.78 takes.

**The front end, copied:** `nova-driver` cannot be the entry (it
depends on the native backends and runtime, and its front end is private
and prints to standard error), so its steps are copied, about 160 lines
of code after rustfmt, each copy's doc comment naming its original in
`crates/nova-driver/src/` (unchanged):

| Step (`nova-playground/src/lib.rs`) | Copied from |
|---|---|
| lex and parse, their diagnostics (`:205-223`) | `program.rs:437-447`, in `load_program` |
| what the imports name: `import main` the module itself, any other nothing (`:225-245`, the review's R4) | `load_program`'s loop over a module's imports, `program.rs:451-473` and `:489-500`, and `Loader::find_place`'s loose case, `:653-662`, which finds `main.nova` beside the entry |
| every `@test` function dropped (`:247-256`) | `strip_test_functions`, `lib.rs:1697-1714`, a loose root's case |
| WASM's std registered (`:258-270`) | `register_std`, `lib.rs:747-758` |
| resolve, check, the entry's `main`, `std/rt`'s functions, MIR (`:157-203`) | `FrontendContext::check`, `lib.rs:1579-1615`; `lower_to_mir_for`, `:1349-1361` |
| verbatim (`:272-327`) | `NOT_THE_ENTRY_MAIN` `:967`, `runtime_impls` `:978-995`, `mir_options` `:998-1003`, `keep_the_entry_main` `:1009-1025` |
| errors counted, diagnostics kept, rendered once by `render_to_string` (`:127-155`) | `FrontendContext::render`, `lib.rs:1460-1481` |
| the module and its shim (`:66-94`) | `build_program_wasm`, `lib.rs:866-878` |

Each stage stops on an error, as `check` does. The equality test holds
the copy to the driver (§9).

**`Cargo.lock`:** one block of 16 lines, `nova-playground` 0.5.0 with
its ten member dependencies, the nine and `nova-driver`, between
`nova-parser`'s and `nova-pm`'s (`Cargo.lock:1183-1197`); 255 packages;
`version = 3` kept (`Cargo.lock:3`), by cargo 1.97 locally and read by
1.78. **`UNPUBLISHED`** is `[&str; 4]` with `nova-playground`
(`crates/nova-cli/tests/release_manifests.rs:20-31`), its test
`exactly_the_four_crates_nova_does_not_need_are_unpublished` (`:169`);
the 20 published crates, `publish-crates.sh` and the package gate are
unchanged. `ARCHITECTURE.md`'s table has the crate's row
(`ARCHITECTURE.md:49`).

### 2. Codegen's thread on wasm32

At the start of `compile_module`
(`crates/nova-codegen-wasm/src/lib.rs:199-203`): on wasm32, which has
no threads to start, `compile` runs on the caller's stack, which the
playground's build sets; elsewhere the 256 MB thread, its stack and the
panic's resume run as before. `cfg!`, not `#[cfg]`: `cfg!` is a
constant `false` natively, both branches type-check on every target, and
`STACK` stays used on wasm32, where `-D warnings` would refuse a dead
constant. Before the patch every compile on wasm32 was status 2,
"starting the compiling thread: operation not supported on this
platform" (part 1, the patch's test first). Natively the backend's tests
and the WASM suite, unchanged, hold it; on wasm32 every compile of the
Node and Chromium tests.

### 3. The shadow stack

`crates/nova-playground/build.rs:10-14` prints
`cargo:rustc-link-arg-cdylib=-zstack-size=4194304` when
`CARGO_CFG_TARGET_ARCH` is `wasm32`, else nothing: no host linker sees
it, no `RUSTFLAGS` drops it (the MSRV job sets one), and a local build
equals CI's. **4 MiB:** a fresh instance's memory is 84 pages, 5,505,024
bytes (36 pages, 2,359,296 bytes, without the argument). Every overflow
whose error was read, the depth cases under a reduced V8 stack in Node
and 10,000 `if`s in a row, was V8's `RangeError`, never Rust's
out-of-bounds trap, and no depth case threw at V8's full stack: V8 runs
out first, so an overflow is one kind of error (§7), and the spec's 8
MiB was not needed.
**Held by** the Node test: a fresh instance's memory is over 4 MiB
(`tests/playground/node.mjs:46`).

### 4. The profile and `wasm-opt` (B4, R1)

**The profile** (`Cargo.toml:138-151`): `[profile.playground]`,
`inherits = "release"`, `opt-level = "z"`, `codegen-units = 1`, `strip =
true`, under a comment naming the spec and the ruling. Only `cargo build
--profile playground` uses it; no other profile exists, and no line
starts with `version = `, which the release scripts read.

**No LTO (R1).** Cargo does not apply LTO to a crate whose types
include `rlib`: with B4's `lto = true`, the verbose build passed `-C
opt-level=z -C codegen-units=1 -C strip=symbols` and no `-C lto`. Part
1 measured both, Node 22, the module as cargo writes it:

| | `z`, both crate types, no LTO (as built) | `z` with LTO, `cdylib` alone (measured, reverted) |
|---|---|---|
| Size, raw / zlib level 9 | 2,107,926 / 665,686 bytes | 1,518,906 / 515,370 bytes |
| Hello world's first compile / median of five | 115 / 62.9 ms | 99.6 / 52.8 ms |
| V8's stack depth 128 needs (Node's 984 KB) | 300 to 350 KB | 400 to 450 KB |

The user's ruling, R1: keep the one crate with both types, as the spec
has it, drop the `lto = true` Cargo ignores and say why in the comment;
B4's fallback becomes opt-level 3 without LTO. `z` without LTO is about
150 KB larger gzipped, well within the limit, and leaves V8 more room at
depth 128. A `cdylib`-only crate (a fifth unpublished crate, a second
block) and `cargo rustc --crate-type cdylib` (local and CI builds
differing) were the options not taken. After R1: 2,106,835 bytes raw,
665,462 gzipped locally (cargo's metadata hashes move a few bytes).

**`wasm-opt`** (`tools/playground/build.mjs:28-34`, `:53-57`): binaryen
132.0.0, `wasm-opt -Oz --enable-bulk-memory --enable-multivalue
--enable-nontrapping-float-to-int --enable-reference-types`, the
spec's expected flags, stable's wasm32 features beyond binaryen's
defaults. In CI it ran silently and the module it wrote passed the Node
and Chromium tests: 2,104,192 bytes raw, 1,928,580 after it (8.35% less),
657,316 gzipped (§12). B4's fallback was not needed: depth 128 survived
in CI's worker, and the long-body limits are above the spike's (§11).

### 5. The shim's print hook

`init({ wasm, print })`: `print(fd, text)` takes each write to standard
output (1) and error (2) whole. `let print = null;` beside `pending`,
and `write` hands every write to it first, before Node's streams
(`crates/nova-codegen-wasm/src/shim/core.js:34-43`); `init` sets it
from `options.print ?? null` (`shim/run.js:116-119`). Every `app.js`
grows by 328 bytes (`core.js` 163, `run.js` 165). **Without `print`**
every byte goes where it went: `node app.js`'s streams, the console a
whole line at a time, the rest at the end. `nova build --target wasm`'s
output, the WASM suite, `tests/dom/` and the Browser job are otherwise
unchanged; `nova-codegen-wasm`'s packaged crate is 195 bytes larger
(§12).

### 6. The page (B5 to B10)

**Files,** in `tools/playground/`, beside `tools/vscode-nova/`:

| File | What it holds |
|---|---|
| `index.html` | the examples' `<select>`, Run, Stop, the status line, the editor, the output pane, the program's frame, and the page's policy |
| `style.css` | the look, light and dark |
| `page.js` | the worker, Run, Stop, the limits, each Run's frame, the messages |
| `compiler.js` | the compiler's driver, shared with the Node test: compile the module once, instantiate, call the ABI, classify a throw (§7), instantiate afresh |
| `worker.js` | the compiler's module worker over `compiler.js` |
| `runner.js` | the script of each Run's frame |
| `examples.txt`, `examples/` | the fixed list (§8); `type_error.nova` and `.txt`, `hello.stdout`, `producer_consumer.stdout` |
| `build.mjs` | `node tools/playground/build.mjs <compiler.wasm> <out> [--wasm-opt]` |

**The build,** on Node's built-in modules alone: `wasm-opt` when asked
(§4); the six page files and the module, as `nova_playground.wasm`;
the runner's SHA-256 written into `index.html`'s policy in place of
`sha256-RUNNER_HASH`, refusing a runner that holds a closing script tag
or `<!--` (`build.mjs:61-76`); `examples.json` from `examples.txt`, each
source and expected text read where it lives, so the sources are kept
once (`:78-93`): eight files in all. It prints the raw, optimised and
gzipped sizes (zlib level 9, as `tests/browser/spa.mjs` measures) and
fails at 5,000,000 bytes gzipped or more (B12; `:95-105`). Every URL in
the page is relative, for 6.8's `/nova/` base.

**The editor (B6, B7):** a `<textarea>` (`index.html:30`); Tab inserts
four spaces, Ctrl or Cmd with Enter runs (`page.js:256-264`); it opens
on hello world. Nothing is stored or read from the URL: no share links.
The status line's `data-state`, `data-run`, `data-ready-ms` and
`data-compile-ms` are what the tests read (`page.js:7-11`).

**The compiler (B9):** `worker.js`, a module worker of the page's
origin, fetches `nova_playground.wasm`, `WebAssembly.compile`s the bytes
once, whatever the MIME type, and instantiates; it posts `ready` with
its time, or `load-error`, and answers each `{ id, source }` with
`compiled` (`wasm`, `js`, `page`, `warnings`), `failed` (`text`,
`errors`), `too-long` or `internal` (`text`), each with `ms`
(`worker.js:14-32`; `compiler.js:76-110`). After a throw the next
compile runs on a fresh instance of the module already compiled.

**The program (B5, B10).** Each Run removes the last frame and makes a
fresh `<iframe sandbox="allow-scripts">`, no `allow-same-origin`, so its
origin is opaque; its `srcdoc` holds its own policy, `<div id="app">`
and the runner inline under a nonce made for that Run
(`page.js:187-206`). The runner posts `ready`; the page posts `{ js,
wasm, page }`, the module's buffer transferred; the runner loads
`app.js` from a `blob:` URL, since the page's policy, which the frame
also obeys, refuses inline code the runner would make, and calls
`init({ wasm, print })`. It posts the writes in batches (the review's
R1), each `{ kind: "write", runs }`, a run `[fd, text]` joining one
stream's writes in a row: once 65,536 characters have gathered, or 16
ms after the batch's first write, the time read at each write, since a
program that never yields leaves no turn for a timer, and by a timer
while a program waits; the last batch goes before `end`, when `init`
resolves, or `error`, if it rejects (`runner.js:32-74`). The page takes
only messages whose `source` is that frame's window and shows them by
`textContent`, never as HTML, standard error styled apart
(`page.js:225-254`).
- **A program that draws** (`page`) runs on the frame's thread, the
  frame shown (`runner.js:90-93`): a `std/dom` program draws there, and
  its listeners live until Stop or the next Run.
- **A console program runs in a classic worker** the runner starts from
  a `blob:` URL, revoked once the worker is made (the review's R8),
  which imports `app.js` itself (`runner.js:94-100`), the frame hidden
  (R2): Chromium does not start a module worker from a
  `blob:` URL in an opaque origin, even with no policy at all, where a
  classic worker starts, instantiates WebAssembly, imports a `blob:`
  module and is refused `fetch`. Removing the frame closes the worker.

**The policies, as written.** The page's (`index.html:12`):

```
default-src 'none'; script-src 'self' 'sha256-RUNNER_HASH' blob: 'wasm-unsafe-eval'; worker-src 'self' blob:; connect-src 'self'; style-src 'self'; base-uri 'none'; form-action 'none'
```

with the runner's hash in place of `RUNNER_HASH`. Each frame's
(`page.js:191`), the nonce 32 hexadecimal digits:

```
default-src 'none'; script-src 'nonce-…' blob: 'wasm-unsafe-eval'; worker-src blob:; connect-src 'none'
```

A `srcdoc` frame obeys both: the page's admits the runner by its hash,
the frame's by its nonce, and both `blob:` for `app.js` and the worker
and `'wasm-unsafe-eval'` for the program's module. **Nothing reaches
the network:** a program's `fetch` fails, and the server sees no
request. The page's policy alone, `connect-src 'self'`, would let a
frame reach the page's own origin; the frame's own policy is what stops
it. Neither allows inline styles, so a `std/dom` program's `style`
attribute does nothing.

**The limits and Stop** (`page.js:13-16`). A program not at `end` 10 s
after its frame was made is stopped (`:205`); a program whose output
would take the pane past 1,000,000 bytes, counted in UTF-8 for each Run,
is stopped as Stop stops it, the part that fits shown (a character cut
at the limit left out), with "Stopped: the program printed more than 1
MB." (`:80-97`; the review's R1); a compile past 30 s, or Stop during
one, replaces the worker (`:136-160`, `:268-276`); Stop works at any
time; each removes the frame and its worker and says so. A program whose
`init` resolved, a `std/dom` program waiting on clicks, is not timed,
though the cap still holds. Before the cap and the batches, a program
printing without end flooded the page with one message and one element a
write, and Stop went unanswered (the review's probe: past 3,000 MiB of
Chromium's memory within 6 s of the click, the click never done, in the
headless shell and in full Chromium); now the cap stops such a program
within a second, the pane holding 1,000,000 bytes in 16 elements and the
note, and Stop answers in about 10 to 50 ms (§11). **No npm package:**
the browser alone.

### 7. Long function bodies (Q1)

The structurer recurses once per sequential join or loop
(`crates/nova-codegen-wasm/src/lib.rs:61-63`), so a long body runs out
of stack in the browser where natively it builds. **Caught in the
worker** by `compiler.js` (`:28-38`), which drops the instance: a
`RangeError` about the call stack (Firefox's `InternalError`, "too much
recursion", the review's R10, untested in Firefox), or a `RuntimeError`
"memory access out of bounds", with no panic message, is `too-long`; any
other throw, one with a panic message, or status 2 is `internal`. Part
1's 10,000 `if`s in a row: `RangeError: Maximum call stack size
exceeded` with no panic message in 230 ms, a fresh instance in 2.5 ms,
hello world after it. 10,000 `while` loops reach WebAssembly's locals
limit first, a `Limit`: "Error: function `main` needs 80005 locals, but
WebAssembly allows 50000", one error.

**The page's messages,** as the spec drafts them, and the cap's
(`page.js:18-25`, `:99-108`, `:171-173`):
- *Too long:* "The playground's compiler ran out of stack on this
  program: one of its functions is probably too long for the compiler in
  the browser. Splitting it into smaller functions should help, and
  `nova build --target wasm` compiles it as it is on your own machine."
- *Internal:* "The compiler failed on this program: an internal error, a
  bug in Nova. Please report it with the program. The compiler said:"
  and the panic's message or the error.
- *Diagnostics:* the text, then "could not compile due to N previous
  error(s)", `nova`'s words without its `Error: `.
- *The limits:* "Stopped: the program was still running after 10
  seconds."; "Stopped."; "The compiler took more than 30 seconds and was
  restarted."; "Stopped: the program printed more than 1 MB."

The program's own overflow stays the shim's `nova: stack overflow`.
**No new error code:** JS, not the compiler, says it, and the playground
is outside the stability promise (ADR 0062 decision 5); 6.7's index
needs no entry. The iterative structurer stays on the backlog.

### 8. The fixed list (B8)

`tools/playground/examples.txt:7-14`, one line each, `name | label |
source | expected`, each path from the repository's root, each program
within WASM's std:

| Name | Source | Expected |
|---|---|---|
| hello | `examples/01-hello-world/src/main.nova` | `tools/playground/examples/hello.stdout`, `Hello, World!` |
| producer-consumer | `examples/03-producer-consumer/src/main.nova` | `tools/playground/examples/producer_consumer.stdout`, `got 1` to `got 5`, `done` |
| traits | `tests/runtime/traits.nova` | its `.stdout` |
| json_round_trip | `tests/runtime/json_round_trip.nova` | its `.stdout` |
| collections | `tests/runtime/collections.nova` | its `.stdout` |
| iterator | `tests/runtime/iterator.nova` | its `.stdout` |
| counter | `examples/06-counter-spa/src/main.nova` | `-`: it draws, `Count: 2` after `+` three times and `-` once |
| type_error | `tools/playground/examples/type_error.nova` (new) | `tools/playground/examples/type_error.txt`, E0010 at `main.nova:5:21` |

`hello.stdout` and `producer_consumer.stdout` copy `run_tests.rs`'s
strings. `type_error.txt` is `nova run`'s standard error on the file
named `main.nova`, its closing `Error: could not compile due to 1
previous error` line with it, which the page writes in its own words
(§7): the tests compare the diagnostics with the file less that line.

**Amended 2026-12-06 (branch `claude/loving-archimedes-frtf5q-64`, ADR
0066):** the fixed list holds nine. `regex | Regular expressions |
tests/runtime/regex_tour.nova | tests/runtime/regex_tour.stdout` stands
after `iterator` and before `counter`: a tour of `std/regex`, a golden
with a synchronous `main` and WASM's std alone. The list's test is
`the_fixed_list_holds_nine_examples_each_path_there`, and `build.mjs`
prints "8 files, 9 examples". In 6.4's prototype the compiler was
715,930 bytes gzipped, without `wasm-opt`, and compiled hello world the
first time in 120.3 ms in Chromium.

### 9. The tests

Each was seen to fail first: the unit tests and five equality tests
against a stub `compile`, the list's test with `examples.txt` moved
aside, the print hook's first test before the shim's change (its second
keeps the old behaviour, and failed under a mutant), the manifests' with
four unpublished against three, the Node and Chromium tests on an empty
page directory. Five checks came later, each for one of the plan's
mutants that the prototype's tests let pass (the table below): the
equality test's seventh, the Node test's checks of the classification,
of a fresh instance after a throw and of `build.mjs`'s limit, and the
Chromium test's program printing HTML. Three more came with the plan's
first fact-check: the Node test's check that the ABI keeps `compile`'s
buffers until the next compile (the mutant freeing `app.wasm`'s buffer
early, first thought unreachable, fails it) and of `build.mjs`'s two
guards, and the Chromium test's page without its compiler; and two with
its second: the runner guard's `<!--`, and the Chromium test's `write`
from another window (the mutant taking any window's messages, also first
thought unreachable, fails it). The review's fixes came with seven more
checks. Six were seen to fail first, on the page and module before the
fixes or on a copy of the page: the equality test's `import main`
("cannot find module" against `nova`'s "imports itself"); the Node
test's Firefox error (`tooLong` false); the Chromium test's program
printing without end (Stop not handled within 1 s), its program printing
over 1 MB (it ran to its end, 2,288,890 bytes shown), the limit's value
(a copy with a 3 s limit: 3,138 ms) and the frame's `sandbox` (a copy
with four flags more). The seventh widens the Node test's lifetime check
from `app.wasm` to `app.js` and the text, and passed before, as the
buffers were kept. No test touches the internet: the page is served from
127.0.0.1, port 0. Fixed temporary names, `nova-playground-test-<name>`,
the equality test's `import-main` among them.
1. **Six unit tests** (`crates/nova-playground/src/lib.rs:354-404`):
   hello world compiles (`\0asm`, the shim's `init`, `page` false, no
   warnings); a type error fails with one error in `main.nova`; warnings
   travel with a success; an `@test` function is dropped; the counter
   draws; an empty source fails (E0601).
2. **The equality test,** `tests/the_same_as_nova_driver.rs`, eight tests,
   each case on a thread of `nova_driver::PIPELINE_STACK` (`:59-67`),
   written as `main.nova` in a fresh directory and built by
   `nova_driver::build_program_wasm` (`:69-118`): every program of
   `examples.txt`, and inline sources with an `@test` function, an
   import of a missing module, an import of `main`, which imports
   itself as `nova` finds it (`:234-248`), a lex error, a parse error,
   and an `impl String` overlapping std's, whose E0074 names
   `<std/strings>` as `nova`'s does (`:268-282`). A
   success's `app.wasm` and `app.js` equal `compile`'s byte for byte; a
   failure's error count equals `Outcome::Failed`'s, and its text
   `render_to_string` over `nova_driver::analyze`'s diagnostics, the
   file named `main.nova`; type_error's text, with `nova`'s closing
   line, equals `type_error.txt`; `page` is set for the counter alone;
   `examples.txt` holds the eight, each path there (`:146-207`).
   **A failure's text is held to the native front end's,** `analyze`'s,
   with the native std and target, not to what `nova build --target
   wasm` prints, as the test's header says (`:12-20`; the review's R5):
   a diagnostic only the WASM target gives, such as an `import fs`,
   which `analyze` lets through, is untested by it (the review compared
   the playground's text and count with `nova build --target wasm`'s by
   hand: the same), and so is a limit of WebAssembly's, the driver's own
   error, on which the test panics.
3. **The print hook,** `tests/print_hook.rs`, two tests, skipped without
   `node` unless `NOVA_REQUIRE_NODE=1`, as CI sets: `print("a")`,
   `println("b")`, `eprintln("c")`, `print("d")`, compiled by `compile`
   and run by Node with `init({ wasm, print })`, give the hook
   `[1,"a"]`, `[1,"b\n"]`, `[2,"c\n"]`, `[1,"d"]` in order, and Node's
   streams nothing (`:86-112`); without `print`, `node app.js` prints
   `ab\nd` and `c\n` as before (`:114-125`).
4. **Codegen's `cfg`:** natively, the backend's tests and the WASM
   suite, unchanged; on wasm32, every compile of 6 and 7. **5. The
   manifests:** `release_manifests.rs`, eight tests, four unpublished.
6. **The Node test,** `tests/playground/node.mjs <page>`, on the shipped
   module through the page's `compiler.js`: a fresh instance's memory
   over 4 MiB (`:46`); each console example run by `init({ wasm, print
   })` from a `data:` import, against its text, standard error empty;
   `page` for the counter alone; type_error's text and one error
   (`:63-80`); hello world, then type_error, compiled through the ABI's
   own calls, then 64 buffers of 64 KiB allocated and filled, and hello
   world's `app.wasm` and `app.js`, then type_error's text, read again
   through the nine words, unchanged: the ABI keeps `compile`'s buffers
   until the next compile (`:82-109`); the depth cases of
   `tests/playground/depth.mjs`, 5.1b's
   26 kinds of `crates/nova-parser/tests/depth.rs` and 16 that
   type-check, written afresh: at 128 no throw, 15 typed kinds printing
   what they should and nested `fn` items E0900, as natively; at 129
   all P0002 (`:111-135`); 10,000 `if`s `too-long`, the instance's memory
   a fresh one's after it, then hello world; 10,000 `while` loops at the
   locals limit (`:137-151`); `tooLong` itself, a throw with a panic's
   message internal whatever the throw, and Firefox's `InternalError`,
   "too much recursion", made here, too-long (`:153-162`); `build.mjs` on
   5,000,000 random bytes, in `nova-playground-test-limit`, failing
   with its limit's message (`:164-174`); and its two guards, a runner
   holding a closing script tag, one holding `<!--`, and an `index.html`
   without its placeholder, each on a copy of the page's files with no
   examples, in `nova-playground-test-guards`, each stopping the build
   with its message (`:176-201`). A script, not a Rust test: the module
   exists only in the Playground job.
7. **The Chromium test,** `tests/browser/playground.mjs <page>
   <modules>`, on the real page, served as `counter.mjs` serves its
   `dist/`: the ready time and hello world's first compile, read from
   the status line, printed, failing at 2,000 ms (`:163-169`); Tab's
   four spaces; each console example's pane; type_error's diagnostics
   and closing line (`:176-186`); the counter clicked to `Count: 2` in
   its frame, whose origin is `"null"` and whose `sandbox` is exactly
   `allow-scripts` (`:187-199`; the review's R3); the 84 depth cases
   through the editor, in the worker, failing on any throw at 128
   (`:201-226`); 10,000 `if`s showing the too-long message, then hello
   world by the keys (`:228-233`); a loop stopped by Stop, then by the
   10 s limit, which the test reads while polling and holds to 10,000 to
   11,500 ms from the click (the review's R2), its worker gone each time
   and the page answering throughout, and a `write` the page's own
   window posts while the loop runs kept out of the pane, only the
   frame's messages counting (`:235-290`); a program printing without
   end, for 1 s, then Stop handled within 1 s, unless the cap stopped
   it first, its frame and worker gone, the pane holding at most
   1,000,000 bytes of its lines in order, and a program printing 200,000
   lines, about 2.3 MB, stopped at the cap with its message, the pane
   holding its first 1,000,000 bytes exactly (`:292-337`; the review's
   R1); a `std/dom` `fetch` to the test's server failing, the server
   seeing no request (`:339-344`); a program printing
   `<b>bold</b> &amp; <i>`, shown as text, no element made
   (`:346-349`); every request one of the page's files, none to another
   host, no console error (`:351-356`); and the page served again with
   bytes that are not a module for its compiler, its status line saying
   the compiler could not be loaded (the worker's `load-error`), Run
   off (`:359-366`).

**The mutants,** each once, each restored:

| Mutant | Caught by |
|---|---|
| no `@test` strip in the copy | the unit test and the equality test |
| the hook ignoring `fd` | `print_takes_every_write_whole_and_in_order` |
| the hook's null check broken | `without_print_node_app_js_prints_as_before` |
| `build.rs` without its argument | the Node test: a fresh instance of 2,359,296 bytes |
| the classification reversed | the Node test and the Chromium test |
| `allow-same-origin` added | the Chromium test: the frame's origin is not `"null"` |
| `connect-src 'none'` removed alone | none: the frame's `default-src 'none'` still refuses the `fetch` (§15) |
| `connect-src *` in its place | the Chromium test: the server saw the program's request |
| no time limit | the Chromium test |
| `register_std` naming std's files otherwise | the equality test's seventh (added) |
| a panic's throw classified too-long | the Node test's checks of `tooLong` (added) |
| no fresh instance after a throw | the Node test: the memory after the overflow (added) |
| `build.mjs`'s limit ten times higher | the Node test's oversized build (added) |
| output by `innerHTML` | the Chromium test's program printing HTML (added) |
| `app.wasm`'s buffer freed before the next compile | the Node test's check of the ABI (added) |
| `build.mjs`'s runner guard, either pattern, or its placeholder check, dropped | the Node test's guards (added) |
| the worker's `load-error` never posted | the Chromium test's page without its compiler (added) |
| the page taking any window's messages | the Chromium test's `write` from another window (added) |
| every write posted at once, no batches | the Chromium test's program printing without end: Stop not handled within 1 s (the review's) |
| no 1 MB cap | the same check: Stop not handled within 1 s (the review's) |
| the run limit at 3 s | the Chromium test's limit, read while polling: 3,127 ms (the review's) |
| `allow-top-navigation` added to the sandbox | the Chromium test's `sandbox` check (the review's) |
| `import main` mapped to nothing | the equality test's `import main` (the review's) |
| Firefox's `InternalError` not too-long | the Node test's check of `tooLong` (the review's) |
| `app.js`'s or the text's buffer freed before the next compile | the Node test's check of the ABI (the review's) |

**The plan's mutants** (its decision 27): 43 at the last commit, each
one text replaced once in one file, run alone against the tests it
should trip. 39 are caught, each by exactly those tests; 4 are accepted:
`keep_the_entry_main` not called (no std module defines a `main` and a
loose program imports no file but itself, so nothing is renamed:
equivalent here); `build.rs`'s argument on every target (Linux's linker
takes `-z stack-size`, macOS's would refuse it: CI's to see);
`connect-src 'none'` removed (the frame's `default-src 'none'` still
refuses `fetch`, §15); the 30 s compile limit (a test would need a
compile past 30 s; serving `page.js` with a lower limit, as the Chromium
test serves a broken module, could hold it, and is not done). CI's YAML
is held by a check of the workflow's shape and by the runs. **The
review's mutants,** nine, eight on its new checks (two on the lifetime
check, `app.js`'s buffer and the text's) and one on R9's order, run the
same way with the fixes: 8 caught, each by exactly the test it should be
(the table's last seven rows), and 1 accepted: the last compile's
buffers freed before the source is read, R9's order undone (no test
passes one of them back: a probe of the module before the fix, passing
each of the three back as the source, got the same diagnostics as from a
copy, as nothing had yet reused the freed bytes). These are apart from
the plan's 43. Of the 43, the 26 on the files the fixes change (the
copy's, the ABI's, the classification's, the page's and the worker's)
ran again with the fixes, as before: 23 caught as the plan expects them,
and 3 accepted, the plan's 4 less `build.rs`'s, which no fix touches.

**Untested,** each named: the 30 s compile limit, checked once on a
copy of the page with the limit at 400 ms and 20,000 functions (the
message, the worker replaced and ready, hello world after it); Stop
during a compile, which on that copy said "Stopped.", in neither test;
a real panic, its message read through `panic_info` after the trap and
shown as an internal error (no program is known to make the compiler
panic; `tooLong` is tested on made errors); a program's own error at
run time (the runner's `error` message, "The program could not run."),
and the runner's worker failing to start; the worker failing to start,
and the page failing to start; `build.mjs`'s usage check, its check
that each line of `examples.txt` has four fields, and its making the
runner's CRLF line ends LF (a Windows checkout's; the job runs on
Linux); the worker's check of the module's HTTP status (the test's
broken module is served with 200); the page's check that a message is
an object, its ignoring a replaced worker's messages, and the runner's
check that the message it takes is the page's; the page's own policy
made looser (`index.html`: the tests run under it, and none tries what
it refuses); `build.mjs --wasm-opt` and `build.rs` on macOS and
Windows, which run in CI only. From the review's fixes: Firefox's own
`InternalError` (no Firefox here; `tooLong` is tested on a made one);
the worker's `blob:` URL revoked (no test can see a URL's revocation);
R9's order, the source read before the last buffers go (above); the
batches' timer, which posts what a program leaves while it waits, and
standard error kept apart in a batch (no test's program waits after
printing, or writes to standard error through the page); a character
cut at the cap, left out (the tests print ASCII); and, in the equality
test, a diagnostic only the WASM target gives and a limit's error
(§9, 2).

### 10. CI (B2, B3)

**The Playground job** (`.github/workflows/ci.yml:358-411`), `name:
Playground`, on `ubuntu-24.04`, the Browser job's image, which
Playwright 1.56.1 needs:
1. `actions/checkout@v4`; `dtolnay/rust-toolchain@stable` with
   `targets: wasm32-unknown-unknown` and `components: clippy`, the
   target from the action's input, not `rust-toolchain.toml`, which
   every local rustup would follow; `Swatinem/rust-cache@v2`; Node 22.
2. `cargo build --locked -p nova-playground --profile playground
   --target wasm32-unknown-unknown`.
3. `cargo clippy --locked -p nova-playground --target
   wasm32-unknown-unknown -- -D warnings`: the Clippy job's hosts never
   compile `abi.rs`. Neither command takes `--all-targets`, which would
   build `nova-driver` and the native runtime for wasm32.
4. `npm install --no-save --prefix "$RUNNER_TEMP/pw" playwright@1.56.1
   binaryen@132.0.0`, then Chromium, as the Browser job installs them.
5. The page (`id: page`), binaryen on `PATH` for this step alone:
   `wasm-opt --version`, then `build.mjs` with `--wasm-opt` into
   `$RUNNER_TEMP/playground`.
6. `node tests/playground/node.mjs "$RUNNER_TEMP/playground"`.
7. `node tests/browser/playground.mjs "$RUNNER_TEMP/playground"
   "$RUNNER_TEMP/pw"`.
8. `actions/upload-artifact@v4`, `name: playground`, the built page,
   when the page built and the run was not cancelled (B11): for anyone
   to try with a static server; no release carries it, and `release.yml`
   is unchanged.

**The MSRV job:** `targets: wasm32-unknown-unknown` on
`dtolnay/rust-toolchain@1.78` (`:484-487`), and after the workspace's
check `cargo check --locked -p nova-playground --target
wasm32-unknown-unknown` under the same `RUSTFLAGS: -D warnings`
(`:528-534`), the only place 1.78 sees the wasm32 code. 1.78 emits an
MVP module where stable enables six features; the page ships stable's
build, and 1.78 only checks.

**CI has 20 jobs.** Test, Selfhost, Clippy, Installed nova and Packaged
nova build the new member for their host; the Test job runs its host
tests on three systems; the package gate still packages 20 crates. The
Release workflow runs on the pull request, as `Cargo.toml` and
`Cargo.lock` change; none of its jobs builds the crate.

### 11. The figures of parts 1 and 2

One machine, 2026-11-28: Rust 1.97, Node 22.23.4, Chromium
153.0.8010.12, Playwright 1.63's headless shell; the module as cargo
writes it, without `wasm-opt` (no binaryen locally); first compiles on a
fresh instance, medians of five.

| Measure | Figure |
|---|---|
| Size, raw / zlib level 9 (after R1) | 2,106,835 / 665,462 bytes |
| The wasm32 build | 18.9 s cold, 17.6 s after R1's change; 1.7 s after a change to `nova-codegen-wasm` |
| The compiler ready after navigation, 5 loads | 57.8 to 95.4 ms, median 65.6 |
| Hello world's first compile in Chromium's worker, 5 loads | 124.9 to 156.0 ms, median 131.7 |
| Hello world's first compile: Node / Chromium's main thread | 92.3 / 150.0 ms |
| The eight examples, later compiles: Node / Chromium's worker | 46.8 to 55.2 / 34.9 to 47.6 ms |
| Memory: fresh / after the first compile | 5,505,024 bytes / 13,303,808 to 14,090,240 bytes |
| Depth 128, 42 kinds: Node, Chromium's worker and main thread | no throw in any |
| V8's stack depth 128 needs, Node | 300 to 350 KB of 984 KB |
| A long body, Chromium's worker | 2,000 `if`s compile, 2,149 overflow; 997 `while` loops compile, 1,074 overflow |
| A long body, Chromium's main thread | 3,822 and 4,107; 1,954 and 2,105 |
| A long body, Node | 4,743 and 5,097; 1,682 and 1,813 |
| The Node test / the Chromium test (98 Runs) | 3.9 to 4.0 s / 26.0 to 26.8 s |

The spike's worker limits were 1,500 and 2,000 `if`s, 600 and 800
loops, at `z` with LTO, whose frames need more of V8's stack (§4). Each
pair is the largest count seen to compile and the smallest seen to
overflow in a narrowing search. A worker's JS stack is
about half the main thread's (6,380 against 13,879 frames of plain JS
recursion). **Verification:** the full suite, Node required, 2,851
passed, 1 failed (the IPv6 test, no IPv6 on this machine), 10 ignored:
5.6b's 2,837 and 14 new (6 unit, 2 hook, 6 equality); `selfhost.rs` 71
passed, 3 ignored; `cargo fmt`, both of CI's clippy commands and the
wasm32 clippy clean; 1.78's `cargo check --locked --workspace` with `-D
warnings` clean, the crate checked for the host. The diff from `main`
outside the spec, the plan and the records, with §9's later checks and
the review's fixes: 29 files, 2,802 lines added and 6 removed, of them
1,287 lines of tests (the five test files, `lib.rs`'s unit-test module
of 77 lines and `release_manifests.rs`'s 12) and 154 of CSS.

**After the review's fixes,** on the same machine: the module 2,108,332
bytes raw, 665,744 gzipped; the Node test 4.0 s; the Chromium test 29.2
s, 101 Runs, the limit at 10,065 ms; the full suite, Node required,
2,853 passed, 1 failed (the IPv6 test), 10 ignored; `selfhost.rs` 71
passed, 3 ignored. The review's flood probe, a program printing `line
N` without end and Stop after 1 s of it, Chromium's memory summed over
its processes: before the fixes, the headless shell 392 MiB at the
start and 874 at Stop, past 3,000 MiB 5,841 ms after the click, which
never completed; full Chromium 987, 1,572, and past 3,000 at 4,406 ms,
likewise. After them the cap had stopped the program before the click,
the pane holding 1,000,000 bytes, and the click was answered in 49 and
10 ms, the peak 806 and 1,348 MiB; Stop clicked at once, before the
cap, was answered in 12 and 13 ms.

### 12. CI's figures

The prototype went, on the user's word (R4), to a draft pull request,
#154, measurement only, closed unmerged. Its CI run 46121925044 passed
all 20 jobs, 12m15s of wall time; its Release run 46121924978 passed,
Publish skipped. Stable was rustc 1.100.1 (#153's run 45954286014 had
1.100.0), and with the new `Cargo.lock` no cache was restored but
MSRV's: the run was cold. The base, `main` at `9142d541`, passed its 19
jobs in run 45958198922. #154 ran the prototype before its records and
before the mutants' five checks of §9, and so before the five after them
and the review's fixes: CI has not yet run ADR 0063 and the notes,
`type_error.txt` with its closing line and the three tests' comparisons
with it, the equality test's seventh case, the Node test's checks of the
classification, of a fresh instance, of `build.mjs`'s limit and guards
and of the ABI's buffers, or the Chromium test's program printing HTML,
its `write` from another window and its page without the compiler, or
the review's fixes and their checks. The pull request's own run is the
first to run them.

**Against ADR 0062's limits,** in the Playground job (Chromium
141.0.7390.37, Playwright 1.56.1's headless shell; Node 22.23.5):

| Measure | #154 | ADR 0062's limit | The spike's |
|---|---|---|---|
| Size: raw / after `wasm-opt` / gzipped | 2,104,192 / 1,928,580 / **657,316** bytes, 13.1% of the limit | under 5 MB gzipped | 1,534,479 / — / 519,967 (`z`, LTO) |
| Hello world's first compile in Chromium's worker | **82.2 ms** | under 2 s | 126 ms (`z`, LTO) |
| The compiler ready after navigation | 70 ms | | 60 ms |
| Depth 128 in the worker | **84 cases, no throw**: 15 typed kinds ran right at 128, nested `fn` items E0900, all P0002 at 129 | survived | survived |

**And:**
- **Stop and the limit:** the loop stopped by Stop, then by the limit
  after 10,030 ms, the page answering within 3 ms; 98 Runs, 8 requests,
  all for the page's files; the test 25.9 s.
- **The Node test:** loaded in 4.8 ms, fresh memory 5,505,024 bytes;
  compiles: hello 83.6 ms, the others 32.6 to 42.7 ms; 10,000 `if`s too
  long in 116.2 ms, then hello; 10,000 `while` loops at the locals
  limit; 2.4 s in all.
- **The Playground job: 2m14s,** 14th of the 20 and off the critical
  path (Test on Windows, 12m12s): the toolchain 12 s, the build 10.43 s,
  wasm32 clippy 6.64 s, Playwright, Chromium and binaryen 41 s, the page
  with `wasm-opt` 13 s, the Node test 2.45 s, the Chromium test 26 s,
  the artifact 2 s (`playground`, 686,416 bytes, 8 files).
- **MSRV (1.78): 54 s** (#153: 49 s): the workspace's check 28.56 s, 24
  crates; **1.78 checks `nova-playground` for wasm32 under `-D warnings`
  in 9.59 s,** with no warning.
- **Test:** 2852/0/10, 2852/0/9 and 2829/0/9 on Linux, macOS and
  Windows, 14 more each than #153's (6 unit, 2 hook, 6 equality) and
  115 result lines (+4); the other 111 equal #153's;
  `release_manifests.rs` 8, its test renamed; the advisory `--ignored`
  step as #153's.
- **Selfhost:** 71/0/3, 69/0/3 and 65/0/3, as #153's; `selfhost.rs`
  finished in 83.04, 72.14 and 79.28 s against lines of 80, 100 and 110
  s (#153's 57.68, 60.47 and 88.90): Linux over by 3.04 s (§14). The
  golden step's 2 passed; the bootstrap step 38.07 s (line 75 s), S1 ==
  S2 == S3, 9,544,304 bytes each (§14).
- **Packaged nova:** 20 crates on three systems, the gate passed;
  `nova-codegen-wasm`'s crate 195 bytes larger (Windows 178). Clippy on
  three hosts, Rustfmt, Installed nova, Browser (Lighthouse medians 95
  or more) and the VS Code extension: green, as #153's.
- **Release:** four builds, the VS Code extension, std's site and
  Prepare passed; none compiles `nova-playground`.
- **The pull request** differs from #154 by `type_error.txt`, §9's ten
  later checks and the review's fixes with their seven: two more host
  tests on each system, the equality test's seventh and eighth; three
  more Runs in the Chromium test, one of §9's and the review's two (a
  program printing without end, one printing over 1 MB); its page
  without the compiler and its `write` from another window.

### 13. Known limits

- **A looping `std/dom` program freezes the tab in the headless shell**
  (R3). A program that draws runs on its frame's thread, and the
  headless shell that Playwright's `chromium.launch()` gives, which CI's
  test uses too, ran a sandboxed `srcdoc` frame on the page's thread
  (Chromium 153, locally), so a `std/dom` program that never yields
  stops the page before Stop or the limit can act. Full Chromium runs
  the frame in another process: the page answered in 1 ms during a spin,
  and the frame was removed in 9 ms. Accepted and recorded by the user's
  ruling, with no test of it. Console programs run in the frame's
  worker, so Stop and the limit stop a loop in either.
- **A long body:** in the worker 2,000 `if`s in a row and 997 `while`
  loops compile locally, more on the main thread, all natively; past
  them the page says so (§7).
- **The worker's headroom:** depth 128 needs 300 to 350 KB of V8's
  stack, and a worker has about half the main thread's; all 84 depth
  cases survived in CI's worker. Unmeasured: other browsers, phones,
  slow machines, a real network, the history router inside
  `about:srcdoc`.
- **A program waiting on JS** past 10 s, `init` not resolved, is
  stopped; none of the fixed list does it.
- **A program's output:** the pane holds 1,000,000 bytes of it, and a
  program printing more is stopped (§6); its writes reach the pane in
  batches, up to 16 ms late.

### 14. Found outside 6.1

- **MSRV's cache under cargo 1.78** (R6). In #154's MSRV job, the
  post-job step of `Swatinem/rust-cache@v2` ran `cargo metadata
  --all-features`, which cargo 1.78 cannot finish: `assert_cmd` 2.2.1's
  manifest needs `edition2024`. It logged the error and saved a
  1,682-byte cache under the new key, so later MSRV runs on that key
  start cold; the job passed. `assert_cmd` 2.2.1 is in `main`'s
  `Cargo.lock` at `9142d541`: the changed lock made a new key and the
  step tried a save, where on #153 it found the cache up to date.
  Recorded and not fixed in 6.1, by the user's ruling.
  **Amended 2026-12-18 (branch `claude/loving-archimedes-frtf5q-66`, ADR
  0069):** fixed in 6.6 by the user's K15: the MSRV job no
  longer uses `Swatinem/rust-cache`, and compiles its check from nothing
  each run. 6.6's threat model takes up the frame
  (`docs/security/threat-model.md`), and its `unsafe` inventory reads
  `abi.rs` (`docs/security/unsafe.md`).
- **Linux `selfhost.rs` over its line** (R5): 83.04 s on #154 against
  80 s (macOS 72.14 against 100, Windows 79.28 against 110). 6.1 changes
  neither `selfhost/` nor the native path, and the run was cold. The
  user's ruling: the runner's; if the pull request is over a line again,
  the user is asked with the merge question.
- **The bootstrap's S1 and runtime directory moved:** S1 == S2 == S3 is
  9,544,304 bytes (#153's 9,539,848, 4,456 more), and the runtime's
  directory `0.5.0-150687bb` (#153's `0.5.0-4f8a6f1b`), while N's `.ll`
  is the same 12,760,111 bytes. 6.1 changes neither `nova-runtime` nor
  `selfhost/`; CI's stable, rustc 1.100.1, building the runtime library
  S1 links is the likely cause, not proven.

### 15. Departures from the spec, and decisions it does not settle

**From the spec,** each recorded where it falls and in the spec's dated
amendment:
- **No LTO** (§4; spec §3.4, B4): Cargo ignores `lto` for a crate whose
  types include `rlib`; R1.
- **A classic worker for console programs** (§6; spec §3.6): Chromium
  starts no module worker from a `blob:` URL in an opaque origin; R2.
- **The `connect-src 'none'` mutant cannot be caught** (§9; spec §5)
  while the frame's `default-src 'none'` stays, which refuses `fetch`
  as well; `connect-src *` is the mutant caught.
- **The figures** differ from the spec's estimates: 657,316 bytes
  gzipped after `wasm-opt`, not the spike's 519,967 with LTO; the
  Playground job 2m14s, not 5 to 8 minutes; MSRV 5 s longer, not a
  minute; the long-body limits above the spike's; the copy about 160
  lines of code, not about 60; 2,802 lines added outside the spec, the
  plan and the records (§11), not 1,200 to 1,700.

**Decisions the spec does not settle,** each with its cost if wrong
(all cheap):
- `type_error.txt` holds `nova run`'s standard error whole; the page
  writes its closing line as "could not compile due to 1 previous
  error", without `Error: `, and the tests compare the diagnostics with
  the file less that line (one file, three assertions).
- A `Limit` counts as one error, so the page closes it with "could not
  compile due to 1 previous error", which `nova` does not print (one
  line).
- `build.mjs` writes the runner's hash into the page's policy; the page
  always needs the build.
- The 10 s limit runs from the frame's creation, after the compile, not
  from the click (one line).
- A program's output goes to the page in batches, of 65,536 characters
  or 16 ms, and the pane holds 1,000,000 bytes of it, the program
  stopped past that: the user's ruling on the review's R1 (three
  constants). `import main` names the entry, as `nova` finds
  `main.nova` beside it: the ruling on R4 (one function).
- `examples.json` carries the expected texts, which the tests read:
  about 3.5 KB more shipped.
- Neither policy allows inline styles, so a `std/dom` program's `style`
  attribute does nothing (one directive in each policy).
- The Chromium test sets the editor's value, as a paste would, where
  Playwright's `fill` passed 30 s on 10,000 lines.
- The status line's data attributes are the tests' interface; invalid
  UTF-8 is replaced in the ABI; `examples.txt`'s paths are from the
  root, `-` for the counter, the labels the prototype's; `build.rs` has
  no `rerun-if-changed`; the equality test reads files with `\r\n` as
  `\n`, for Windows checkouts.

### 16. The rule

From 6.1 the steps of `nova-driver`'s front end that §1's table lists
exist twice: in the driver and in `nova-playground`'s copy, each copy
naming its original. A change to one of them (the lex and parse
diagnostics, what the imports name, the `@test` strip, std's
registration, resolving and checking, the entry's `main` and `std/rt`'s
functions, MIR's options, the backend's and the shim's calls) changes
the copy in the same pull request; the equality test holds them equal on
the fixed list and its inline cases, a failure's text against the native
front end's (§9). The front-end crates and `nova-codegen-wasm` use
nothing the browser lacks (a thread, a file, a process) without a wasm32
path, as codegen's `cfg!` gives one; the Playground job and the MSRV
job's wasm32 check hold them. The shim's `write` gives `print` every
write when it is set.

## Consequences

- **The master spec's Phase 6 item 5 is built:** a page that compiles
  Nova in the browser with S0's own front end and WASM backend, within
  ADR 0062's limits in CI (§12). It is a CI artifact until 6.8 deploys
  it with the site, built from the release's commit, under `/nova/`; no
  release carries it.
- **Every `app.js` takes `print`;** without it nothing a program prints
  changes.
- **CI has 20 jobs:** the Playground job, about two minutes, runs beside
  the others; MSRV checks the crate for wasm32 on 1.78.
- **The front end's copy** is held by its test and §16's rule.
- **6.6's threat model takes up the frame:** a `std/dom` program draws
  in its own frame through `std/dom`'s externs, `dom_set_property`
  among them. What it cannot do there, as the review's probes found in
  Chromium's headless shell: run a script it inserts, even one carrying
  the runner's nonce, which the page's policy, inherited by the frame
  and admitting only the runner by its hash, refuses; navigate the frame
  elsewhere, which the page's `default-src 'none'`, its `frame-src`,
  refuses; open a link to `_top` or `_blank`, or send a form, which the
  sandbox refuses; or reach the network (the server saw only the page's
  files). The opaque origin, `connect-src 'none'`, no
  `allow-same-origin`, no popups or top navigation keep the site's
  origin and the network out of reach; the Chromium test holds the
  sandbox to `allow-scripts` alone. 6.6's `unsafe` inventory reads
  `abi.rs`.
- **The iterative structurer stays on the backlog;** a long body is
  caught and named (§7).
- **R6's cache step is to fix later; R5's line is watched** in the pull
  request.

## References

- Spec: `docs/superpowers/specs/2026-11-28-phase-6-1-the-playground-design.md`,
  and its plan, `docs/superpowers/plans/2026-11-28-phase-6-1-the-playground.md`
- `docs/phase-6-plan.md` §1's gate item 5 and §4's 6.1
- ADRs 0039 (the WASM backend and its shim), 0040 (the event loop),
  0041 (`std/dom`), 0052 (the depth limit) and 0062 (Phase 6's scope,
  decision 3)
- `crates/nova-playground/`; `crates/nova-codegen-wasm/src/lib.rs:199-203`;
  `crates/nova-codegen-wasm/src/shim/core.js:34-43` and
  `shim/run.js:116-119`; `Cargo.toml:138-151`
- `tools/playground/`; `tests/playground/`;
  `tests/browser/playground.mjs`; `.github/workflows/ci.yml`'s
  Playground and MSRV jobs
