# The `unsafe` inventory

Every `unsafe` in the repository's Rust, file by file and kind by kind;
its native sources; and each crate's `unsafe_code` lint, as of 2026-12-14.
`crates/nova-cli/tests/security.rs`'s `every_unsafe_is_in_the_inventory`
holds each table below to the code, both ways: a file with a count and no
row, a row whose file has none, a count that differs, a native source added
or gone, or a crate root whose lint is not its row's, fails it, naming the
file, the kind and the lines. An `unsafe` added or removed updates this
page in the same change, with what it is for.

## How the test counts

It reads every `.rs` file under `crates/` and `std/`, skipping any
directory named `target` or `node_modules`, with every comment, string and
character literal blanked first, so an `unsafe` in prose, a doc comment or
a string is not counted. **Test code** is a file under a crate's `tests/`,
`benches/` or `examples/`; elsewhere, the item after `#[cfg(test)]` or
`#[test]`; and a file a `#[cfg(test)] mod x;` names. Each `unsafe` keyword
is counted by what follows it: a **block**; an unsafe **fn**, with an ABI
or not; an unsafe **impl**; a **fn type** (`unsafe fn(...)`, `unsafe
extern "C" fn(...)`); an unsafe **trait**; an **extern unsafe** block
(`unsafe extern "C" { ... }`, from Rust 1.82, so none under the MSRV,
1.78); any other form fails the test until the scanner and this page learn
it. Beside the keyword: **`#[no_mangle]`**, which the `unsafe_code` lint
counts too; **`extern {}`** blocks, foreign declarations whose calls are
`unsafe`; the word **`transmute`**; and attributes that **allow
`unsafe_code`**. The test counts text, not what `rustc` expands: an
`unsafe` a `macro_rules!` body writes counts where it is written (none
does), and a derive's output is not seen (none here writes `unsafe`; for
`logos`'s, see "Crates" below).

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
| `crates/nova-runtime/src/gc.rs` | 8 | 0 | 0 | 0 | 0 | 0 | 1 | 2 | 0 | 0 | the collector: allocation, the conservative scan of stacks and heap, and `gc_stack.c`'s root walk declared (ADRs 0009, 0010, 0020, 0024) |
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
  the runtime's `build.rs` with `cc`.
<!-- end -->

## Crates

Each workspace member's library and binary roots and the `unsafe_code`
lint each sets. A root covers its crate's library or binary alone; a
crate's `tests/`, benches and `build.rs` are roots of their own, left
unlinted, the tables above counting any `unsafe` there. An inner `allow`
cannot loosen `forbid`, so a crate with `unsafe` takes `deny` and allows
it where it stands. `nova-lexer`'s `logos` dependency turns on `logos`'s
`forbid_unsafe` feature, which keeps `logos`'s unchecked reads
(`Source::slice_unchecked`, the token's `ManuallyDrop` take), compiled
from its generic code into whatever uses it, out of `nova-lexer`'s code,
so that the crate's `forbid` covers all it compiles from its grammar. The
`Logos` derive writes no `unsafe` for this grammar with the feature or
without it, so the lint does not need the feature to build; `security.rs`'s
`nova_lexer_takes_logos_with_forbid_unsafe` holds the manifest's line.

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
| `nova-playground` | `crates/nova-playground/src/lib.rs` | deny | `abi.rs`, wasm32's C ABI, allowed in that module |
| `nova-pm` | `crates/nova-pm/src/lib.rs` | forbid | no `unsafe` |
| `nova-resolver` | `crates/nova-resolver/src/lib.rs` | forbid | no `unsafe` |
| `nova-runtime` | `crates/nova-runtime/src/lib.rs` | none | its `unsafe` is its purpose: the functions compiled code calls |
| `nova-std` | `std/lib.rs` | forbid | no `unsafe` |
| `nova-test` | `crates/nova-test/src/lib.rs` | forbid | no `unsafe` |
| `nova-typeck` | `crates/nova-typeck/src/lib.rs` | forbid | no `unsafe` |
<!-- end -->
