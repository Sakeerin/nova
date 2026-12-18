# The `unsafe` inventory

Every `unsafe` in the repository's Rust, file by file and kind by kind;
its native sources; each crate's `unsafe_code` lint; and, by area, where
the `unsafe` is argued sound. It describes the repository as of
2026-12-18, Phase 6.6 (ADR 0069), from `main` at `1b267032`; the test
below holds its tables to the code whatever the date. Written for an
auditor, with `docs/security/threat-model.md`.

**Held by:**
`crates/nova-cli/tests/security.rs::every_unsafe_is_in_the_inventory`,
which holds each table below to the code, both ways: a file with a count
and no row, a row whose file has none, a count that differs, a native
source added or gone, or a crate root whose lint is not its row's, fails
it, naming the file, the kind and the lines. An `unsafe` added or removed
updates this page in the same change, with what it is for. The arguments
at the end are prose: no test holds them, and no Miri or sanitizer run
checks them (`docs/security/threat-model.md`, "What is not done").

## How the test counts

It reads every `.rs` file under `crates/` and `std/`, skipping any
directory named `target` or `node_modules`, with every comment, string and
character literal blanked first, so an `unsafe` in prose, a doc comment or
a string is not counted. **Test code** is a file under a crate's `tests/`,
`benches/` or `examples/`; a file that is `#![cfg(test)]` at its top,
outside every `{` (one inside an inline module is not read); elsewhere,
the item after `#[cfg(test)]` or `#[test]`, to the `}` that closes its
first `{` or to its `;`, and, for a field or an argument, to the `}`, `)`
or `]` that closes its list; and a file a `#[cfg(test)] mod x;` names.
Each `unsafe` keyword is counted by what follows it: a **block**; an
unsafe **fn**, with an ABI or not; an unsafe **impl**; a **fn type**
(`unsafe fn(...)`, `unsafe extern "C" fn(...)`); an unsafe **trait**; an
**extern unsafe** block (`unsafe extern "C" { ... }`, from Rust 1.82, so
none under the MSRV, 1.78); any other form fails the test until the
scanner and this page learn it. Beside the keyword: **`#[no_mangle]`**,
which the `unsafe_code` lint counts too, and in its column
`#[export_name]` and `#[link_section]`, which the lint counts as well
(none is written today); **`extern {}`** blocks, foreign declarations
whose calls are `unsafe`; the word **`transmute`**; and attributes that
**allow `unsafe_code`**, under a `cfg_attr` too (none is written today).
The test counts text, not what `rustc` expands: an `unsafe` a
`macro_rules!` body writes counts where it is written (none does), and a
derive's output is not seen (none here writes `unsafe`; for `logos`'s,
see "Crates" below).

## Outside tests

<!-- inventory: unsafe outside tests -->
| file | block | fn | impl | fn type | trait | extern unsafe | `#[no_mangle]` | `extern {}` | `transmute` | `allow(unsafe_code)` | for |
|---|---|---|---|---|---|---|---|---|---|---|---|
| `crates/nova-cli/src/cmd/run.rs` | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | `unsafe impl Send for Compiled`: the program `nova run` compiled, moved to the main thread to run (ADR 0052); allowed on the item against the crate's `deny` |
| `crates/nova-codegen-cranelift/src/lib.rs` | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 1 | the JIT's entry: the compiled `main`'s address made an `extern "C" fn()` and called; allowed on `CompiledProgram::run` against the crate's `deny` |
| `crates/nova-playground/src/abi.rs` | 2 | 2 | 0 | 0 | 0 | 0 | 4 | 0 | 0 | 1 | the C ABI the playground's page calls on wasm32: the source's buffer by raw pointer, the exports by `#[no_mangle]` (ADR 0063); allowed in the module against the crate's `deny` |
| `crates/nova-runtime/src/bytes.rs` | 14 | 11 | 0 | 0 | 0 | 0 | 10 | 0 | 0 | 0 | `std/bytes`'s intrinsics, exported to compiled code: buffers by raw pointer and length |
| `crates/nova-runtime/src/crypto.rs` | 8 | 5 | 0 | 0 | 0 | 0 | 5 | 0 | 0 | 0 | `std/crypto`'s intrinsics, exported: inputs and outputs by raw pointer |
| `crates/nova-runtime/src/file.rs` | 2 | 5 | 0 | 0 | 0 | 0 | 5 | 0 | 0 | 0 | open files' intrinsics, exported: paths and buffers by raw pointer |
| `crates/nova-runtime/src/fs.rs` | 15 | 12 | 0 | 0 | 0 | 0 | 17 | 0 | 0 | 0 | `std/fs`'s intrinsics, exported: paths in, results out, by raw pointer |
| `crates/nova-runtime/src/gc.rs` | 8 | 0 | 0 | 0 | 0 | 0 | 1 | 2 | 0 | 0 | the collector: allocation, the conservative scan of stacks and heap, and the root walk of `crates/nova-runtime/src/gc_stack.c` declared (ADRs 0009, 0010, 0020, 0024) |
| `crates/nova-runtime/src/gc/pages.rs` | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | the collector's size-class pages, allocated, zeroed and freed by hand |
| `crates/nova-runtime/src/http.rs` | 5 | 2 | 0 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | `std/http`'s head parsers, exported: the head in, the parsed words out, by raw pointer |
| `crates/nova-runtime/src/io.rs` | 2 | 5 | 0 | 0 | 0 | 0 | 5 | 0 | 0 | 0 | the standard streams' intrinsics, exported: buffers by raw pointer |
| `crates/nova-runtime/src/jit.rs` | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | `nova run`'s JIT finding a C function: `dlopen` and `dlsym` (ADR 0065) |
| `crates/nova-runtime/src/lib.rs` | 7 | 23 | 0 | 0 | 0 | 0 | 31 | 0 | 0 | 0 | the runtime's core, exported: strings, allocation, printing and panics |
| `crates/nova-runtime/src/log.rs` | 0 | 0 | 0 | 0 | 0 | 0 | 3 | 0 | 0 | 0 | the logger's configuration, exported |
| `crates/nova-runtime/src/net.rs` | 49 | 14 | 0 | 0 | 0 | 0 | 9 | 0 | 0 | 0 | sockets: the descriptor table, the connect, read and write futures, exported (ADR 0013, ADR 0067) |
| `crates/nova-runtime/src/poll.rs` | 13 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | the poller: `select` over the sockets' descriptors (ADR 0013) |
| `crates/nova-runtime/src/process.rs` | 4 | 2 | 0 | 0 | 0 | 0 | 9 | 0 | 0 | 0 | `std/process`'s intrinsics, exported: arguments, the environment, child processes |
| `crates/nova-runtime/src/signal.rs` | 3 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | the shutdown flag: the termination signals' handler installed |
| `crates/nova-runtime/src/task.rs` | 35 | 16 | 0 | 1 | 0 | 0 | 9 | 0 | 2 | 0 | the executor: futures and tasks as raw words, their poll functions' type and calls |
| `crates/nova-runtime/src/time.rs` | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | the clock's readings, exported |
| `crates/nova-runtime/src/tls.rs` | 7 | 2 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | TLS steps as futures on the poller, by raw pointer (ADR 0068) |
| `crates/nova-runtime/src/ui.rs` | 0 | 0 | 0 | 0 | 0 | 0 | 6 | 0 | 0 | 0 | `std/ui`'s state, exported |
<!-- end -->

## In tests

One count for every form of the keyword together, by file. The table has
no `#[no_mangle]` or `allow(unsafe_code)` column because test code has
neither today, and the test compares only the columns the table lists.

<!-- inventory: unsafe in tests -->
| file | unsafe | `extern {}` | `transmute` |
|---|---|---|---|
| `crates/nova-cli/tests/run_tests.rs` | 2 | 2 | 0 |
| `crates/nova-runtime/src/bytes.rs` | 8 | 0 | 0 |
| `crates/nova-runtime/src/file.rs` | 42 | 0 | 0 |
| `crates/nova-runtime/src/fs.rs` | 3 | 0 | 0 |
| `crates/nova-runtime/src/gc.rs` | 7 | 0 | 0 |
| `crates/nova-runtime/src/gc/pages.rs` | 7 | 0 | 0 |
| `crates/nova-runtime/src/http.rs` | 3 | 0 | 0 |
| `crates/nova-runtime/src/io.rs` | 8 | 0 | 0 |
| `crates/nova-runtime/src/jit.rs` | 1 | 0 | 1 |
| `crates/nova-runtime/src/lib.rs` | 34 | 0 | 0 |
| `crates/nova-runtime/src/net.rs` | 143 | 0 | 2 |
| `crates/nova-runtime/src/task.rs` | 207 | 0 | 6 |
| `crates/nova-runtime/src/tls.rs` | 23 | 0 | 1 |
| `crates/nova-runtime/tests/signal_sigint.rs` | 2 | 0 | 0 |
| `crates/nova-runtime/tests/signal_sigterm.rs` | 4 | 0 | 0 |
<!-- end -->

## Native sources

Every file under `crates/` and `std/` whose name ends `.c`, `.h`, `.cc`,
`.cpp`, `.S`, `.s` or `.asm`.

<!-- inventory: native sources -->
- `crates/nova-runtime/src/gc_stack.c`: the collector's root walk, built by
  the runtime's build script, `crates/nova-runtime/build.rs`, with `cc`.
<!-- end -->

## Crates

Each workspace member's library and binary roots and the `unsafe_code`
lint each sets. A root covers its crate's library or binary alone; a
crate's `tests/`, benches and build script are roots of their own, left
unlinted, the tables above counting any `unsafe` there. An inner `allow`
cannot loosen `forbid`, so a crate with `unsafe` takes `deny` and allows
it where it stands. `nova-lexer`'s `logos` dependency turns on `logos`'s
`forbid_unsafe` feature, which keeps `logos`'s unchecked reads
(`Source::slice_unchecked`, the token's `ManuallyDrop` take), compiled
from its generic code into whatever uses it, out of `nova-lexer`'s code,
so that the crate's `forbid` covers all it compiles from its grammar. The
`Logos` derive writes no `unsafe` for this grammar with the feature or
without it, so the lint does not need the feature to build;
`crates/nova-cli/tests/security.rs::nova_lexer_takes_logos_with_forbid_unsafe`
holds the manifest's line.

<!-- inventory: crate lints -->
| crate | root | lint | why |
|---|---|---|---|
| `nova-ast` | `crates/nova-ast/src/lib.rs` | forbid | no `unsafe` |
| `nova-bench-http` | `crates/nova-bench-http/src/main.rs` | forbid | no `unsafe` |
| `nova-bundler` | `crates/nova-bundler/src/lib.rs` | forbid | no `unsafe` |
| `nova-cli` | `crates/nova-cli/src/main.rs` | deny | one `unsafe impl`, allowed on its item |
| `nova-codegen-cranelift` | `crates/nova-codegen-cranelift/src/lib.rs` | deny | the JIT entry's `transmute`, allowed on its function |
| `nova-codegen-llvm` | `crates/nova-codegen-llvm/src/lib.rs` | forbid | no `unsafe` |
| `nova-codegen-wasm` | `crates/nova-codegen-wasm/src/lib.rs` | forbid | no `unsafe` |
| `nova-diagnostics` | `crates/nova-diagnostics/src/lib.rs` | forbid | no `unsafe` |
| `nova-doc` | `crates/nova-doc/src/lib.rs` | forbid | no `unsafe` |
| `nova-driver` | `crates/nova-driver/src/lib.rs` | forbid | no `unsafe` |
| `nova-fmt` | `crates/nova-fmt/src/lib.rs` | forbid | no `unsafe` |
| `nova-hir` | `crates/nova-hir/src/lib.rs` | forbid | no `unsafe` |
| `nova-index` | `crates/nova-index/src/lib.rs` | forbid | no `unsafe` |
| `nova-lexer` | `crates/nova-lexer/src/lib.rs` | forbid | no `unsafe`; `logos` with `forbid_unsafe`, its checked reads |
| `nova-lsp` | `crates/nova-lsp/src/lib.rs` | forbid | no `unsafe` |
| `nova-mir` | `crates/nova-mir/src/lib.rs` | forbid | no `unsafe` |
| `nova-parser` | `crates/nova-parser/src/lib.rs` | forbid | no `unsafe` |
| `nova-playground` | `crates/nova-playground/src/lib.rs` | deny | `crates/nova-playground/src/abi.rs`, wasm32's C ABI, allowed in that module |
| `nova-pm` | `crates/nova-pm/src/lib.rs` | forbid | no `unsafe` |
| `nova-resolver` | `crates/nova-resolver/src/lib.rs` | forbid | no `unsafe` |
| `nova-runtime` | `crates/nova-runtime/src/lib.rs` | none | its `unsafe` is its purpose: the functions compiled code calls |
| `nova-std` | `std/lib.rs` | forbid | no `unsafe` |
| `nova-test` | `crates/nova-test/src/lib.rs` | forbid | no `unsafe` |
| `nova-typeck` | `crates/nova-typeck/src/lib.rs` | forbid | no `unsafe` |
<!-- end -->

## The arguments, by area

Where each area's `unsafe` is argued: the SAFETY comment beside each
block, `unsafe fn` and `unsafe impl`, and the ADR that settled the design.
They are the reading an audit would check; they are prose, held by no
test.

- **The collector** (`crates/nova-runtime/src/gc.rs`,
  `crates/nova-runtime/src/gc/pages.rs` and
  `crates/nova-runtime/src/gc_stack.c`): a conservative, non-moving mark
  and sweep. A word on the stack, in a callee-saved register that
  `crates/nova-runtime/src/gc_stack.c` spills, in a scanned object, or
  registered as a root keeps the allocation it points into alive; small
  objects live in size-class pages, large ones in allocations of their
  own; the heap is the thread's own, in a `thread_local!`. Argued in
  `crates/nova-runtime/src/gc.rs`'s module doc and the SAFETY comments of
  both files, and in ADRs 0009 (`docs/adr/0009-async-execution-model.md`),
  0010 (`docs/adr/0010-conservative-scan-root-test-gating.md`), 0020
  (`docs/adr/0020-size-class-page-heap.md`) and 0024
  (`docs/adr/0024-gc-stack-bounds-on-unix.md`). The scan's own tests are
  ignored by default and run in CI's advisory step, which may flake and
  fails no job (`.github/workflows/ci.yml:129-131`, ADR 0010).
- **The executor and its futures** (`crates/nova-runtime/src/task.rs`,
  115 SAFETY comments): single-threaded by construction, since the
  collector's heap is the thread's: its queue and tasks are
  `thread_local!`, and no task moves between threads. A compiled `async
  fn` is a poll function over its state's raw words, called through the
  `unsafe fn` type the table counts; a parked task's state is pinned by a
  registered root. ADR 0009, and `crates/nova-runtime/src/task.rs`'s
  module doc.
- **The descriptor tables and the poller**
  (`crates/nova-runtime/src/file.rs`, `crates/nova-runtime/src/net.rs`,
  `crates/nova-runtime/src/poll.rs`, and the result slots of
  `crates/nova-runtime/src/fs.rs`): open files and sockets in
  `thread_local!` tables keyed by a descriptor number, never a pointer,
  numbers never reused, so a closed, stale or forged number from a
  program misses the lookup and is an error, not memory (the module doc of
  `crates/nova-runtime/src/net.rs`); the tables and slots are taken with
  `try_borrow_mut`, so a reentrant access is an error status, not a panic
  (held for the slots by
  `crates/nova-runtime/src/fs.rs::no_slot_access_can_panic_on_a_borrow`);
  the poller waits with `select` on Unix and `WSAPoll` on Windows over the
  tables' sockets. ADR 0012 (`docs/adr/0012-file-descriptor-lifecycle.md`)
  and ADR 0013 (`docs/adr/0013-io-poller.md`).
- **The exported intrinsics** (every file with `#[no_mangle]` above): the
  functions compiled code calls, their arguments by raw pointer and
  length, each `unsafe fn`'s SAFETY comment naming what the code the two
  compilers emit promises. A Rust panic must not cross the C ABI: a
  source scan in each module's tests holds that none of its intrinsics
  can panic, by
  `crates/nova-runtime/src/bytes.rs::no_bytes_intrinsic_can_panic`,
  `crates/nova-runtime/src/crypto.rs::no_crypto_intrinsic_can_panic`,
  `crates/nova-runtime/src/file.rs::no_file_intrinsic_can_panic`,
  `crates/nova-runtime/src/fs.rs::no_slot_access_can_panic_on_a_borrow`,
  `crates/nova-runtime/src/http.rs::no_http_intrinsic_can_panic`,
  `crates/nova-runtime/src/io.rs::no_stream_intrinsic_can_panic`,
  `crates/nova-runtime/src/net.rs::no_net_intrinsic_can_panic`,
  `crates/nova-runtime/src/resolve.rs::no_resolve_function_can_panic` and
  `crates/nova-runtime/src/tls.rs::no_tls_intrinsic_can_panic`. An index
  out of bounds and a Nova panic print their message and abort the
  process (`crates/nova-runtime/src/lib.rs:1008-1024`), so nothing runs on
  after them.
- **The lookup thread** (`crates/nova-runtime/src/resolve.rs`, no `unsafe`
  of its own): the one thread besides the program's that the runtime
  starts, in a runtime whose soundness rests on one thread per heap. It is
  given the host as an owned `String`, touches no Nova object, and hands
  its answer back through a mutex the executor polls with `try_lock`; at
  most eight are alive at once (`crates/nova-runtime/src/resolve.rs:124`).
  ADR 0067's §5
  (`docs/adr/0067-the-http-client-and-handlers-that-await.md`).
- **TLS** (`crates/nova-runtime/src/tls.rs`): a `rustls` session kept in
  `crates/nova-runtime/src/net.rs`'s socket table beside its stream, its
  steps futures over raw pointers as the other connects are; each step
  that calls into `rustls` runs inside `catch_unwind`, so a panic there is
  a `Tls` failure and its entry is removed (held by
  `crates/nova-runtime/src/tls.rs::a_step_made_to_panic_is_a_tls_failure_and_its_entry_is_gone`).
  ADR 0068's §1 (`docs/adr/0068-https-for-the-http-client.md`).
- **`dlsym` and `dlopen` in `crates/nova-runtime/src/jit.rs`:** `nova
  run`'s JIT finds a C function a program declares `extern` by
  `dlsym(RTLD_DEFAULT, name)`, then in `libm.so.6`, opened once; each
  call's SAFETY comment says what the handle and the name are. What the
  function does is the program's own code, trusted by design
  (`SECURITY.md:65-68`). ADR 0065's §9
  (`docs/adr/0065-before-the-freeze.md`).
- **The playground's `crates/nova-playground/src/abi.rs`:** the C ABI the
  page calls on wasm32, the source's buffer by raw pointer from
  JavaScript, its exports by `#[no_mangle]`; a module-level `allow`
  against the crate's `deny`. ADR 0063 (`docs/adr/0063-the-playground.md`).
- **`unsafe impl Send for Compiled`** (`crates/nova-cli/src/cmd/run.rs`):
  the program `nova run` compiled, moved to the thread that runs it. Its
  comment argues that the JIT's memory is the process's, used by one
  thread at a time, and that the runtime's state is made by the thread
  that runs the program (`crates/nova-cli/src/cmd/run.rs:137-147`, ADR
  0052).
- **The JIT entry's `transmute`**
  (`crates/nova-codegen-cranelift/src/lib.rs:62-68`): the compiled `main`'s
  address, from a `fn main()` with no parameters and no result, made an
  `extern "C" fn()` and called; the module that owns the code lives as
  long as the value that calls it.
