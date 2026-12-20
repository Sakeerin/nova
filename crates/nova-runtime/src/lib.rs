//! The Nova runtime: support functions linked into every Nova program.
//!
//! Phase 1 scope (spec `13-RUNTIME.md`, "minimal: panic, allocator, basic
//! types"): string values, console output, and sum-type allocation. All
//! functions use the C ABI so compiled Nova code (Cranelift/LLVM) can call
//! them directly; for `nova run` they are registered as JIT symbols via
//! [`symbols`].
//!
//! **Memory:** heap values (records, sums, arrays, closures, strings, and
//! `Bytes`) are managed by a conservative mark-and-sweep garbage
//! collector — see [`gc`] and `docs/adr/0002-phase1-leaking-allocator.md`.
//! All heap allocation routes through [`gc::alloc`], which reclaims
//! unreachable objects.

// Every public item has a doc comment (ADR 0070).
#![deny(missing_docs)]

use std::sync::OnceLock;

/// Byte-buffer intrinsics for `std/bytes`. `pub`, not private, for the same
/// reason as [`fs`]: its own doc comment explains the boundary it implements
/// (one representation, shared with `NovaStr`, distinguished only by
/// `hir::Ty`). Branch `byte-type`'s own Task 3
/// (`docs/superpowers/plans/2026-08-12-byte-type.md`) added the rest of the
/// byte surface beside this module's first four intrinsics, the same way
/// this crate's other modules build on `task`.
pub mod bytes;
/// SHA-256, SHA-512, HMAC-SHA-256 and its constant-time check, plus random
/// bytes and a bounded random integer, for `std/crypto`. Private, like
/// [`file`], [`http`], [`net`], [`poll`] and [`log`]: nothing outside this
/// crate names `crypto::` directly -- the three `nova_rt_crypto_*` symbols
/// reach the JIT and linked binaries through their `#[no_mangle]` C names and
/// through [`symbols`], which needs only this module's *items* public, not
/// the module path itself.
mod crypto;
/// The open-file table and its five intrinsics for `std/fs`'s `File`.
/// Private, not `pub` like [`fs`]/[`bytes`]/[`io`]: nothing outside this
/// crate names `file::` directly — the five `nova_rt_file_*` symbols reach
/// the JIT and linked binaries through their `#[no_mangle]` C names and
/// through [`symbols`], both of which need only this module's *items*
/// public, not the module path itself. Branch `file-open-openoptions`'s
/// Task 1 added this module beside `fs`, `io` and `bytes`, reusing `fs`'s
/// per-task slot table rather than owning a second one.
mod file;
/// Filesystem intrinsics for `std/fs`. `pub`, not private: its own doc
/// comment explains the boundary it implements; nothing about that requires
/// hiding the module itself. Branch `std-fs-strings`'s Task 3 and Task 4
/// (`docs/superpowers/plans/2026-08-11-std-fs-strings.md`) built most of this
/// module, and branch `byte-type`'s own Task 4 later added `read`/`write`
/// beside them, the same way this crate's other modules build on `task`.
pub mod fs;
mod gc;
/// The request-head and response-head parsers for `std/http`. Private, like
/// [`file`], [`net`], [`poll`] and [`time`]: nothing outside this crate names
/// `http::` directly -- the `nova_rt_http_parse_request` and
/// `nova_rt_http_parse_response` symbols reach the JIT and linked binaries
/// through their `#[no_mangle]` C names and through [`symbols`], which needs
/// only this module's *items* public, not the module path itself.
mod http;
/// The three standard streams' intrinsics for `std/io`. `pub`, not private,
/// for the same reason as [`fs`] and [`bytes`]: its own doc comment explains
/// the boundary it implements. Branch `read-write-stdio`'s Task 1 added this
/// module beside `fs` and `bytes`, reusing `fs`'s per-task slot table rather
/// than owning a second one.
pub mod io;
/// How `nova run`'s JIT finds the C math library's functions on Linux,
/// where the process does not load `libm.so.6` (issue #3). `pub` because
/// `nova-codegen-cranelift`'s `compile_jit` hands [`jit::lookup`] to
/// cranelift-jit; Linux's alone, since macOS and Windows find them already.
#[cfg(target_os = "linux")]
pub mod jit;
/// The logger's configuration cell for `std/log`. Private, like [`file`],
/// [`net`], [`poll`] and [`time`]: nothing outside this crate names `log::`
/// directly -- the three `nova_rt_log_*` symbols reach the JIT and linked
/// binaries through their `#[no_mangle]` C names and through [`symbols`].
mod log;
/// The open-socket table and the two-phase, non-blocking `connect` for
/// `std/net`'s `TcpStream`. Private, like [`file`]: nothing outside this
/// crate names `net::` directly -- the `nova_rt_net_*` symbols reach the JIT
/// and linked binaries through their `#[no_mangle]` C names and through
/// [`symbols`], both of which need only this module's *items* public, not
/// the module path itself. Branch `io-poller-std-net`'s Task 3 added this
/// module beside `file`, reusing `file`'s handle-table model rather than
/// inventing a second one, and `poll`'s `RawSocket`/`Interest`/
/// `set_nonblocking` rather than a second socket representation.
mod net;
/// The executor's third wake source (socket readiness), and the two types
/// (`RawSocket`, `Interest`) that let `task.rs` name a socket wait without
/// depending on this module's platform types. Private, like [`gc`] and
/// `file`: nothing outside this crate needs `poll::` directly -- its two
/// callers are both in this crate, `task.rs` (for `wait`) and `net.rs` (for
/// `set_nonblocking` and `wait`).
mod poll;
/// The program's arguments and `exit`, behind `std/process` (see its module
/// doc and `docs/adr/0023-program-arguments.md`). `pub` so the driver's JIT
/// path can set the list, and so `tests/process_args_*.rs` can drive it.
pub mod process;
/// Name lookups off the executor's thread, for `net`'s two connect futures:
/// the lookup threads, their cap, and the table of connects in progress.
/// Private, like [`net`]: nothing outside this crate names it.
mod resolve;
/// The process-wide shutdown flag `std/http`'s `Server::listen` polls (see
/// its module doc and `docs/adr/0022-process-shutdown-signals.md`). `pub`,
/// unlike [`time`], so `tests/signal_*.rs` can drive it.
pub mod signal;
/// `pub`, not private like [`gc`]: `task`'s ABI constants (`PollFn`,
/// `POLL_READY`, `STATE_SLOT_TAG`, `STATE_SLOT_TEMPS`) are not all read by
/// this crate's own runtime logic -- some exist purely as the documented
/// contract codegen (Task 5's `async_lower.rs`) must reproduce. A private
/// module would make those `pub` items unreachable from outside the crate,
/// which both defeats their purpose and makes rustc's `dead_code` lint treat
/// them as genuinely dead, since nothing inside this crate alone uses them.
pub mod task;
/// The monotonic clock behind `std/time`.
mod time;
/// TLS client sessions for `std/http`'s HTTPS: the configuration with
/// Mozilla's roots, the steps a TLS entry of [`net`]'s socket table takes
/// when it is read, written and closed, and the handshake that makes one,
/// `nova_rt_net_tls_handshake_future` (spec
/// `docs/superpowers/specs/2026-12-11-phase-6-5b-https-for-the-http-client-design.md`
/// §3.1 to §3.3, ADR 0068). Private, like [`net`]: its one symbol reaches the
/// JIT and linked binaries through its `#[no_mangle]` C name and through
/// [`symbols`]; [`net`] dispatches to the rest.
mod tls;
/// The state of `std/ui` and of `std/ui/router`, kept for the thread.
mod ui;

/// A Nova string value: immutable UTF-8, `{ len, ptr }`.
///
/// A runtime-made `String` or `Bytes` value is **one leaf GC object**: this
/// header at offset 0, and its bytes inline at offset 16, where `ptr` points
/// ([`alloc_str_object`]). A string literal's header from
/// [`nova_rt_str_new`] is a 16-byte leaf whose `ptr` targets static data.
///
/// **Invariant: `ptr` never points into another GC object.** Every header is
/// a leaf, so the collector never traces `ptr`. A header that pointed into a
/// different GC object would not keep it alive. A future zero-copy slice or
/// view must not reuse this type with a leaf header. Only
/// [`alloc_str_object`] and [`nova_rt_str_new`] write a `ptr`, and nothing
/// in this crate's production code calls `nova_rt_str_new`. The test
/// `only_the_two_builders_write_a_novastr_ptr` checks both by scanning the
/// source text; its doc names some of what such a scan cannot see. What the
/// code generators pass to `nova_rt_str_new` rests on its `# Safety`
/// contract.
///
/// **A convention, not an invariant: [`gc_str_filled`]'s `fill` does not
/// allocate GC memory.** Memory safety does not depend on it, since the new
/// object stays reachable from `gc_str_filled`'s own frame across `fill`.
/// It keeps `fill` cheap, and its liveness argument to the one allocation
/// before it. Every current writer only calls [`Fill::put`].
#[repr(C)]
pub struct NovaStr {
    /// The string's length in bytes.
    pub len: u64,
    /// The address of its bytes.
    pub ptr: *const u8,
}

/// The size of a [`NovaStr`] header, and the offset of a runtime-made
/// string's bytes inside its one object.
pub(crate) const STR_HEADER: usize = std::mem::size_of::<NovaStr>();

/// Allocate one leaf GC object for a `String` or `Bytes` value of `len` bytes:
/// the [`NovaStr`] header at offset 0, written here, then room for the bytes
/// at offset [`STR_HEADER`], which the caller fills. Returns the header and
/// the address of the bytes.
///
/// `max(len, 1)` keeps `ptr` inside the object even when `len` is 0; without
/// it an empty value's `ptr` would sit one past a 16-byte slot, in the next
/// object. The size saturates, so an overflowing `len` reaches `gc::alloc`'s
/// size-limit abort instead of wrapping to a too-small object.
///
/// One allocation where there were two: in
/// `examples/05-json-api/BENCHMARK.md`'s "(alloc-mix)", `String` and `Bytes`
/// buffers were 67.0 of 300.9 allocations per ten-user request, each with a
/// separate header.
pub(crate) fn alloc_str_object(len: usize) -> (*mut NovaStr, *mut u8) {
    let size = STR_HEADER.saturating_add(len.max(1));
    let base = gc::alloc(size, false);
    let node = base as *mut NovaStr;
    // SAFETY: `base` has `size` writable bytes: the header and at least one
    // byte after it.
    let bytes = unsafe { base.add(STR_HEADER) };
    // SAFETY: as above; nothing else refers to this object yet.
    unsafe {
        (*node).len = len as u64;
        (*node).ptr = bytes;
    }
    (node, bytes)
}

/// Store a Rust string as a GC-managed `NovaStr` value: one leaf object
/// holding the header and, inline after it, a copy of the bytes.
///
/// `pub(crate)`, not private: `fs`'s `gc_message` reuses this rather than
/// reproducing `NovaStr { len, ptr }`'s layout a second time, which is
/// precisely the drift class this shared helper exists to avoid.
pub(crate) fn gc_str(s: &str) -> *mut NovaStr {
    // SAFETY: the writer puts exactly `s.len()` bytes of valid UTF-8.
    unsafe { gc_str_filled(s.len(), |out| out.put(s.as_bytes())) }
}

/// Allocate a GC string of exactly `len` bytes as one leaf object -- the
/// header, then the bytes inline ([`alloc_str_object`]) -- and let `fill`
/// write the bytes straight into it.
///
/// The builtins that build a result from their arguments use this rather
/// than collecting into a Rust `String` and calling [`gc_str`]. That buffer
/// cost a system-heap allocation, a free and a second copy per call: in
/// `examples/05-json-api/BENCHMARK.md`'s "(reprofile-3)", the three largest
/// such builtins spent 3.5–3.6% of the server thread in the system heap.
///
/// GC safety: there is one allocation, and `fill` runs after it. That
/// allocation can run a collection, so whatever `fill` reads from the GC heap
/// must still be reachable then. A caller's arguments are: a pointer held in
/// the caller's frame or in a callee-saved register is a root, and marking is
/// range-based, so a pointer into a string's bytes keeps that string's whole
/// object alive (`gc.rs`'s module doc comment). [`nova_rt_str_chars`] relies
/// on the same. By convention `fill` does not allocate GC memory (see
/// [`NovaStr`]); every writer only calls [`Fill::put`].
///
/// # Safety
/// `fill` must write exactly `len` bytes of valid UTF-8 through
/// [`Fill::put`]. Writing more panics. Writing fewer leaves zero bytes in the
/// string, which a debug build catches.
pub(crate) unsafe fn gc_str_filled(len: usize, fill: impl FnOnce(&mut Fill<'_>)) -> *mut NovaStr {
    let (node, bytes) = alloc_str_object(len);
    // SAFETY: `alloc_str_object` reserved `len` writable bytes at `bytes`
    // that nothing else refers to yet.
    let mut out = Fill {
        out: unsafe { std::slice::from_raw_parts_mut(bytes, len) },
        at: 0,
    };
    fill(&mut out);
    debug_assert_eq!(
        out.at, len,
        "a GC string's writer filled a different length than it asked for"
    );
    node
}

/// The write position in a byte buffer [`gc_str_filled`] sized exactly.
pub(crate) struct Fill<'a> {
    out: &'a mut [u8],
    at: usize,
}

impl Fill<'_> {
    /// Append `bytes`. Past the buffer's end this panics rather than write
    /// out of bounds, and from an `extern "C"` builtin that panic aborts the
    /// process.
    pub(crate) fn put(&mut self, bytes: &[u8]) {
        self.out[self.at..self.at + bytes.len()].copy_from_slice(bytes);
        self.at += bytes.len();
    }
}

/// Test-only: allocate a `Bytes` payload, for a test that hands a runtime
/// intrinsic a `Bytes` argument directly rather than going through `std/
/// bytes`'s own Nova-level constructors.
///
/// Delegates to [`bytes::gc_bytes`], which already does exactly this and is
/// `pub(crate)` -- named at the crate root only so `io`'s own tests can reach
/// it as `crate::gc_bytes_for_test` without spelling out the `bytes` module
/// path at each call site.
///
/// `#[cfg(test)]` only, no platform gate: every caller is an ordinary,
/// cross-platform unit test.
#[cfg(test)]
pub(crate) fn gc_bytes_for_test(data: &[u8]) -> *mut NovaStr {
    bytes::gc_bytes(data)
}

/// Read a `NovaStr` back as a `&str`.
///
/// `pub(crate)`, not private: `fs`'s intrinsics read their `NovaStr`
/// arguments through this rather than a second copy of the same unsafe cast.
///
/// # Safety
/// `s` must point to a valid `NovaStr` whose `ptr`/`len` reference valid
/// UTF-8 (guaranteed for strings produced by the compiler and runtime).
pub(crate) unsafe fn as_str<'a>(s: *const NovaStr) -> &'a str {
    let s = &*s;
    std::str::from_utf8_unchecked(std::slice::from_raw_parts(s.ptr, s.len as usize))
}

/// Create a string value from raw bytes (used for string literals).
///
/// The header is a 16-byte **leaf**: its `ptr` targets static literal data,
/// which the collector never frees, so tracing it could never reach a GC
/// object. That depends on this function's safety contract.
///
/// # Safety
/// `ptr` must point to `len` bytes of valid UTF-8 that outlive the program
/// (string literal data emitted by codegen), never into the GC heap.
#[no_mangle]
pub unsafe extern "C" fn nova_rt_str_new(ptr: *const u8, len: u64) -> *mut NovaStr {
    let node = gc::alloc(STR_HEADER, false) as *mut NovaStr;
    (*node).len = len;
    (*node).ptr = ptr;
    node
}

/// Print a string followed by a newline to stdout.
///
/// # Safety
/// `s` must be a valid `NovaStr` pointer.
#[no_mangle]
pub unsafe extern "C" fn nova_rt_println(s: *const NovaStr) {
    println!("{}", as_str(s));
}

/// Print a string to stdout without a trailing newline.
///
/// # Safety
/// `s` must be a valid `NovaStr` pointer.
#[no_mangle]
pub unsafe extern "C" fn nova_rt_print(s: *const NovaStr) {
    use std::io::Write;
    let out = std::io::stdout();
    let mut lock = out.lock();
    let _ = lock.write_all(as_str(s).as_bytes());
    let _ = lock.flush();
}

/// Write `s` to stderr with no trailing newline.
///
/// Mirrors [`nova_rt_print`]'s explicit lock-and-flush shape rather than
/// [`nova_rt_println`]'s `println!`, but not its reason. Rust 1.95's
/// `Stdout` is a `LineWriter` unconditionally, so a partial line with no
/// trailing newline can sit in that buffer until something flushes it --
/// there, the explicit flush is load-bearing. `Stderr` carries no such
/// buffer at all (Rust's own source marks its raw handle "not buffered"),
/// so a write reaches the OS on contact regardless of a trailing newline;
/// the flush call below is a harmless no-op kept for symmetry with
/// [`nova_rt_print`], not a mechanism this stream needs.
///
/// # Safety
/// `s` must point to a live `NovaStr`.
#[no_mangle]
pub unsafe extern "C" fn nova_rt_eprint(s: *const NovaStr) {
    use std::io::Write;
    let err = std::io::stderr();
    let mut lock = err.lock();
    // SAFETY: forwarding this function's own contract.
    let _ = lock.write_all(unsafe { as_str(s) }.as_bytes());
    let _ = lock.flush();
}

/// Write `s` to stderr followed by a newline.
///
/// # Safety
/// `s` must point to a live `NovaStr`.
#[no_mangle]
pub unsafe extern "C" fn nova_rt_eprintln(s: *const NovaStr) {
    // SAFETY: forwarding this function's own contract.
    eprintln!("{}", unsafe { as_str(s) });
}

/// Concatenate two strings into a new string value.
///
/// GC safety: `a`'s and `b`'s bytes are read after the result's buffer is
/// allocated, kept alive across it as [`gc_str_filled`] describes.
///
/// # Safety
/// `a` and `b` must be valid `NovaStr` pointers.
#[no_mangle]
pub unsafe extern "C" fn nova_rt_str_concat(a: *const NovaStr, b: *const NovaStr) -> *mut NovaStr {
    let (a, b) = (as_str(a), as_str(b));
    gc_str_filled(a.len() + b.len(), |out| {
        out.put(a.as_bytes());
        out.put(b.as_bytes());
    })
}

/// Concatenate every string in `parts` into one new string: the n-ary form
/// string interpolation of three or more parts lowers to.
///
/// One copy of each part into one result, where pairwise concatenation made
/// a new string per part, each copying everything built so far. Each part is
/// copied straight into the result's bytes.
///
/// GC safety: the parts are read after the result's buffer is allocated.
/// `parts`, held in this frame, keeps the array and so every part alive
/// across that allocation, as [`gc_str_filled`] describes.
///
/// # Safety
/// `parts` must point to a Nova array `{ len: i64, elems… }` whose element
/// `i`, at byte offset `8 + 8*i`, is a valid `NovaStr` pointer. A negative
/// length is treated as zero, as `nova_rt_str_from_chars` does.
#[no_mangle]
pub unsafe extern "C" fn nova_rt_str_concat_n(parts: *const u8) -> *mut NovaStr {
    let words = parts as *const i64;
    let n = (*words).max(0) as usize;
    let part = |i: usize| as_str(*words.add(1 + i) as *const NovaStr);
    let total = (0..n).map(|i| part(i).len()).sum();
    gc_str_filled(total, |out| {
        for i in 0..n {
            out.put(part(i).as_bytes());
        }
    })
}

/// Join every string in `parts` with `sep` between each pair: the body of
/// `std/strings`' `String.join`.
///
/// One copy of each part and separator, straight into the result's buffer,
/// sized up front. The Nova-level `join` it replaces walked every part
/// character by character into a character array.
///
/// GC safety: the parts and `sep` are read after the result's buffer is
/// allocated, kept alive across it as in [`nova_rt_str_concat_n`].
///
/// # Safety
/// `sep` must be a valid `NovaStr` pointer. `parts` must point to a Nova
/// array laid out as [`nova_rt_str_concat_n`] requires. A negative length is
/// treated as zero, as there.
#[no_mangle]
pub unsafe extern "C" fn nova_rt_str_join(sep: *const NovaStr, parts: *const u8) -> *mut NovaStr {
    let words = parts as *const i64;
    let n = (*words).max(0) as usize;
    let sep = as_str(sep);
    let part = |i: usize| as_str(*words.add(1 + i) as *const NovaStr);
    let total = sep.len() * n.saturating_sub(1) + (0..n).map(|i| part(i).len()).sum::<usize>();
    gc_str_filled(total, |out| {
        for i in 0..n {
            if i > 0 {
                out.put(sep.as_bytes());
            }
            out.put(part(i).as_bytes());
        }
    })
}

/// The character index of the first occurrence of `needle` in `haystack`,
/// or `-1`: the body of `std/strings`' `String.index_of` and
/// `String.contains`. An empty needle occurs at `0`.
///
/// A byte search finds the same first match a character-by-character one
/// would. Both strings are valid UTF-8, and no character starts with a
/// continuation byte, so a byte match can only begin on a character
/// boundary. The characters before the match are then counted to turn its
/// byte offset into a character index. Nothing here allocates, and a miss
/// counts nothing. The Nova-level search this replaces built a `[Char]` for
/// each string first.
///
/// # Safety
/// `haystack` and `needle` must be valid `NovaStr` pointers.
#[no_mangle]
pub unsafe extern "C" fn nova_rt_str_index_of(
    haystack: *const NovaStr,
    needle: *const NovaStr,
) -> i64 {
    let h = as_str(haystack);
    match h.find(as_str(needle)) {
        Some(at) => h[..at].chars().count() as i64,
        None => -1,
    }
}

/// `s` as a JSON string literal, quotation marks included: the body of
/// `std/json`'s `quote`.
///
/// `"` and `\` take a backslash. The five control characters with a short
/// escape become `\n`, `\r`, `\t`, `\b` and `\f`, and every other byte below
/// `0x20` becomes `\u00XX` in lowercase hex (RFC 8259). Everything else is
/// copied as it is. Working on bytes is exact: every byte of a multi-byte
/// UTF-8 character is `0x80` or above, so none can be mistaken for one of
/// these, and every slice copied ends next to an ASCII byte, on a character
/// boundary. The Nova-level `quote` this replaces built a `[Char]` and
/// scanned it character by character.
///
/// The escaped length is counted first, so the result is written once,
/// straight into its GC buffer.
///
/// GC safety: `s`'s bytes are read after the result's buffer is allocated,
/// kept alive across it as [`gc_str_filled`] describes.
///
/// # Safety
/// `s` must be a valid `NovaStr` pointer.
#[no_mangle]
pub unsafe extern "C" fn nova_rt_json_quote(s: *const NovaStr) -> *mut NovaStr {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let src = as_str(s).as_bytes();
    // What each escape adds to its one source byte: one more byte for a
    // two-byte escape, five more for `\u00XX`.
    let extra: usize = src
        .iter()
        .map(|&b| match b {
            b'"' | b'\\' | b'\n' | b'\r' | b'\t' | 0x08 | 0x0c => 1,
            0x00..=0x1f => 5,
            _ => 0,
        })
        .sum();
    gc_str_filled(src.len() + 2 + extra, |out| {
        out.put(b"\"");
        let mut start = 0;
        for (i, &b) in src.iter().enumerate() {
            let short: &[u8] = match b {
                b'"' => b"\\\"",
                b'\\' => b"\\\\",
                b'\n' => b"\\n",
                b'\r' => b"\\r",
                b'\t' => b"\\t",
                0x08 => b"\\b",
                0x0c => b"\\f",
                0x00..=0x1f => b"",
                _ => continue,
            };
            out.put(&src[start..i]);
            if short.is_empty() {
                out.put(&[
                    b'\\',
                    b'u',
                    b'0',
                    b'0',
                    HEX[(b >> 4) as usize],
                    HEX[(b & 15) as usize],
                ]);
            } else {
                out.put(short);
            }
            start = i + 1;
        }
        out.put(&src[start..]);
        out.put(b"\"");
    })
}

/// Compare two strings for byte equality.
///
/// # Safety
/// `a` and `b` must be valid `NovaStr` pointers.
#[no_mangle]
pub unsafe extern "C" fn nova_rt_str_eq(a: *const NovaStr, b: *const NovaStr) -> i8 {
    (as_str(a) == as_str(b)) as i8
}

/// Byte-lexicographic comparison of two strings: `-1`, `0`, or `1`.
///
/// # Safety
/// `a` and `b` must be valid `NovaStr` pointers.
#[no_mangle]
pub unsafe extern "C" fn nova_rt_str_cmp(a: *const NovaStr, b: *const NovaStr) -> i64 {
    match as_str(a).as_bytes().cmp(as_str(b).as_bytes()) {
        std::cmp::Ordering::Less => -1,
        std::cmp::Ordering::Equal => 0,
        std::cmp::Ordering::Greater => 1,
    }
}

/// The per-process seed for [`nova_rt_str_hash`].
///
/// ONE value for the whole process. Not per thread and not per call: a `Map`
/// built under one seed and probed under another finds nothing, so a
/// thread-local would corrupt a map shared across threads and reseeding per
/// call would corrupt every map. `OnceLock` gives exactly that, and `gc.rs`
/// already uses the same pattern.
///
/// `RandomState` is `std`'s own `HashMap` seed source, so this draws OS
/// entropy with no new dependency and nothing above MSRV 1.78.
///
/// **Nova code CAN recover this value, exactly, in one call.** An earlier
/// version of this comment said it could not, on the grounds that no builtin
/// exposes it and that `collect_externs` refuses every `nova_`-prefixed
/// `extern` name. The `collect_externs` half is true; the closed world over
/// routes is not. `str_hash` is the builtin that exposes it: `("").hash()`
/// runs FNV's loop body zero times, so it returns [`splitmix64_finalize`]
/// applied to this raw seed, and that finalizer is a bijection with a
/// published inverse. Measured on this tree -- `("").hash()` from an ordinary
/// Nova program gave `-4152075758151904758`, inverting the finalizer gave the
/// seed `0xa3881b6692503399`, and that seed predicted `("abc").hash()` and
/// `("hello world").hash()` from the same process exactly; four processes gave
/// four different values, so the seed is live. What that costs and what it
/// does not is at [`nova_rt_str_hash`].
fn str_hash_seed() -> u64 {
    static SEED: OnceLock<u64> = OnceLock::new();
    *SEED.get_or_init(|| {
        use std::hash::{BuildHasher, Hasher};
        let mut h = std::collections::hash_map::RandomState::new().build_hasher();
        h.write_u64(0);
        h.finish()
    })
}

/// The per-process seed for `Int`, `Bool` and `Char` hashing.
///
/// A SEPARATE call from [`str_hash_seed`], deliberately. Were the two one
/// value, `(0).hash()` would equal `("").hash()` exactly, since both reduce to
/// [`splitmix64_finalize`] applied to the seed.
///
/// What the separate call buys is that the two seeds DIFFER, effectively
/// certainly. It does not buy independence, and an earlier version of this
/// comment claimed "two independent keys", which is false.
/// `RandomState::new()` caches one 128-bit OS draw per THREAD and hands out
/// `(k0, k1)` from it, storing `(k0 + 1, k1)` on each call — so two calls on a
/// thread share `k1` exactly and differ in `k0` by the number of calls between
/// them. `std`'s own comment says that increment exists to vary `HashMap`
/// iteration order, not to make keys independent. Each seed here is then the
/// same keyed hash over the same one-word message under those related keys, and
/// the two differ because those outputs do. The variant is deliberately not
/// named: `std` documents `DefaultHasher`'s algorithm as unspecified and free
/// to change, so naming it would go stale on a `std` upgrade, and the argument
/// holds for any keyed hash. (Whichever thread first reaches each `OnceLock`
/// supplies its draw, and neither initialiser pins a thread, so the two can
/// also come from two separate OS draws.)
///
/// Whether recovering one seed yields the other therefore rests on that keyed
/// hash's behaviour under a RELATED KEY, not on independence. This increment
/// does not verify that, and `int_and_str_hash_seeds_are_drawn_separately` does
/// not test it: that test pins only that the two differ.
///
/// One value for the whole process, for the same reason `str_hash_seed` gives:
/// a `Map` built under one seed and probed under another finds nothing.
fn int_hash_seed() -> u64 {
    static SEED: OnceLock<u64> = OnceLock::new();
    *SEED.get_or_init(|| {
        use std::hash::{BuildHasher, Hasher};
        let mut h = std::collections::hash_map::RandomState::new().build_hasher();
        h.write_u64(0);
        h.finish()
    })
}

/// The per-process seed for `std/core`'s `Int`, `Bool` and `Char` hashing,
/// XORed into the input before `mix64` runs.
///
/// **Nova code can recover this value in one call**, since those `Hash` impls
/// XOR it in: `(0).hash()` is `mix64(0 ^ seed)`, which is `mix64(seed)`, and
/// `mix64` is an invertible bijection. That is the same shape `("").hash()`
/// already has for the string seed, it follows from ADR 0005's one-shot `Hash`
/// returning a plain `Int`, and the gate claim already declines the adaptive
/// attacker for whom it matters. What the seed buys is precomputation
/// resistance. `tests/runtime/hash.nova` performs that recovery, to cancel the
/// seed when it asserts `mix64`'s canonical vectors.
///
/// Nullary and takes no pointer, so it needs no `unsafe`. Plain `"C"`, not
/// `"C-unwind"`: every caller is a compiled Nova frame — `std/core`'s three
/// `Hash` impls, reached from user code — and [`crate::task::PollFn`]'s doc
/// closes its constraint block by saying the permission `"C-unwind"` grants
/// exists for that module's Rust-side entry points, not for compiled Nova
/// frames. `task`'s `abort_with` states the general form in its own doc: a
/// generated frame carries no landing pads, no drop glue and no unwind table,
/// so an unwind that passed through one would have to be resolved against a
/// frame the unwinder has no description of.
///
/// The panic that would do it is real rather than hypothetical. `get_or_init`
/// runs `RandomState::new`, which draws OS entropy on the first call, and `std`
/// panics when that draw fails — unconditionally on Linux and on the
/// `getrandom`/`getentropy` platforms, and under a `debug_assert` on current
/// Windows. `(0).hash()` inside an `async fn` body puts that first call inside
/// a generated poll function. Plain `"C"` escalates such an unwind to `panic in
/// a function that cannot unwind` and aborts, making the prohibited case
/// structurally impossible instead of resting on the panic not happening.
///
/// [`nova_rt_str_hash`] is the precedent this follows: it makes the same
/// `RandomState::new` draw through the same `OnceLock` and is plain `"C"` too.
/// The nullary readers in `log` and `time` use `"C-unwind"` at this same
/// signature; that divergence is pre-existing, is not resolved here, and their
/// panic profiles differ from this one's. Earlier versions of this comment
/// specified `"C-unwind"` by reasoning from those readers' shape, which is the
/// inference [`nova_rt_float_fixed`]'s doc warns against — a neighbouring
/// family's ABI is not an argument — and one of them went further and asserted
/// that `task`'s rule was narrower than the module states. It is not.
#[no_mangle]
pub extern "C" fn nova_rt_int_hash_seed() -> i64 {
    int_hash_seed() as i64
}

/// splitmix64's finalizer — the same function `std/core`'s `mix64` computes.
///
/// `std/core` writes it in signed Nova with masked shifts, because Nova's `>>`
/// on a negative `Int` sign-extends; on `u64` here the plain form is the same
/// function. Its constants correspond: Nova's `-4658895280553007687` is
/// `0xbf58476d1ce4e5b9` and `-7723592293110705685` is `0x94d049bb133111eb`.
///
/// This is LOAD-BEARING, not decoration. `Map` selects buckets with
/// `hash & (cap - 1)` -- the low bits -- and FNV-1a's low bits barely depend on
/// its starting value: bit 0 of an FNV-1a result is bit 0 of the basis XOR the
/// parity of the input bytes' low bits, so changing the basis flips bit 0
/// identically for both keys of a colliding pair and leaves the collision
/// standing. Measured, seeding alone left 30 of a constructed 48-key attack in
/// one bucket and moved only 66.7% of keys at capacity 8; with this finalizer
/// the same attack falls to 3 and 87.3% of keys move, against an ideal of
/// 87.5%. The spec's section 2 carries the method and the full figures.
///
/// `pub` for one reason: `nova-driver`'s `async_end_to_end` tests tie this
/// function to `std/core`'s `mix64` by running Nova's `.hash()` through the
/// real pipeline and comparing against this one, over a seed both sides read
/// from the same process-global `OnceLock`. The records have long said the two
/// compute the same function and nothing asserted it.
///
/// **This is Rust-internal visibility and creates no Nova surface**, which is
/// what distinguishes it from ADR 0005's prohibition on publishing `mix64`.
/// That prohibition is about Nova's namespace: publishing `mix64` would make
/// its exact definition a compatibility surface and forecloses the freedom ADR
/// 0005 reserves to replace its constants or rounds. Nothing here reaches a
/// Nova program, and `mix64` stays module-private.
pub fn splitmix64_finalize(mut z: u64) -> u64 {
    z ^= z >> 30;
    z = z.wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z ^= z >> 27;
    z = z.wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

/// Seeded, finalized hash of a Nova string's bytes, as an `i64`.
///
/// `std/core`'s `impl Hash for String` reaches this through the `str_hash`
/// builtin. An earlier version of this comment justified that by saying Nova
/// cannot walk a string's bytes itself, on the grounds that `String` has no
/// length, indexing or iteration and is not FFI-safe. The FFI-safety half is
/// true. The byte-walking half was true when written and is now **stale**,
/// by two separate routes rather than the one an earlier draft of this
/// paragraph named. The byte and char BUILTINS -- `str_chars`,
/// `bytes_from_string_intrinsic`, `bytes_at` -- are `Builtin::STD_ONLY`
/// members, and the resolver seeds every member of that array into every std
/// module's scope, which is how `std/core` comes to walk a string at its own
/// `impl Debug for String`. Separately, `std/bytes` and `std/strings` are
/// `STD_MODULES` entries whose public items reach other modules through
/// `import_std_module`. `STD_ONLY` holds builtins, not modules; conflating
/// the two is what that earlier draft did.
/// The reason that survives does not rest on impossibility: the hash lives in
/// one place, and reimplementing FNV-1a in Nova would pin a second copy of it
/// free to diverge from this one. ADR 0005's 2026-08-27 amendment records the
/// same correction against the same sentence.
///
/// Seeded FNV-1a over the bytes, then splitmix64's finalizer. The seed is
/// per-process (see `str_hash_seed`) and the finalizer is what makes the seed
/// reach the low bits `Map` selects buckets from; the reasoning and the
/// measurements are at `splitmix64_finalize`. This used to be unseeded FNV-1a
/// alone, described here as "adequate for a hash map's bucket selection" --
/// true of an honest workload and false of an adversarial one, which is why it
/// changed.
///
/// STILL NOT COLLISION-RESISTANT, and still not for anything
/// security-sensitive. What the seed and finalizer buy is resistance to a
/// PRECOMPUTED collision set: the seed is drawn per process, so a colliding key
/// set cannot be built offline against a process that has not started yet, and
/// recovering the seed means first obtaining a hash from the running process.
/// This paragraph used to close "`mix64` -- the `Int`, `Bool` and `Char` impls
/// -- is not seeded at all." That is no longer true: those impls XOR
/// [`nova_rt_int_hash_seed`]'s separate per-process draw into `mix64`'s input,
/// so they carry the same precomputation resistance and the same recoverable
/// seed as this one does. `mix64` itself is still unseeded, which is a
/// different statement -- the seeding is in the impls that call it.
///
/// An adversary who can observe the process and adapt is OUT OF SCOPE, and the
/// route is concrete rather than a category: one string hash read out of this
/// process recovers the seed, because `("").hash()` is the finalizer applied to
/// the seed alone (see `str_hash_seed`), so an attacker who can obtain any
/// `String` hash from a running process can construct collisions for it. The
/// channel is ADR 0005's one-shot `fn hash(self) -> Int` returning a whole
/// 64-bit result in one call, which predates the seeding: seeding did not open
/// the channel, it made the value behind it worth recovering. Precomputation
/// resistance is the half that survives.
///
/// The `u64 -> i64` reinterpretation at the end means the result may be
/// negative, so a caller selecting buckets must mask (`hash & (cap - 1)`,
/// which is non-negative for any `i64`) rather than take a remainder.
///
/// # Safety
/// `s` must point to a valid `NovaStr`.
#[no_mangle]
pub unsafe extern "C" fn nova_rt_str_hash(s: *const NovaStr) -> i64 {
    let mut h: u64 = str_hash_seed();
    for b in as_str(s).as_bytes() {
        h ^= *b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    splitmix64_finalize(h) as i64
}

/// Number of Unicode scalar values in `s`.
///
/// Separate from [`nova_rt_str_chars`] so that asking a string's length does
/// not allocate an array of its characters.
///
/// # Safety
/// `s` must point to a valid `NovaStr`.
#[no_mangle]
pub unsafe extern "C" fn nova_rt_str_len_chars(s: *const NovaStr) -> i64 {
    as_str(s).chars().count() as i64
}

/// Decompose `s` into a Nova `[Char]`.
///
/// The result must match **exactly** what codegen emits for an array: one
/// block holding `{ len: i64, elem0, elem1, … }`, element `i` at byte offset
/// `8 + 8*i`, allocated *scanned* the way [`nova_rt_alloc`] allocates (it
/// takes no scan parameter and always scans). A `Char` element is its `i64`
/// Unicode scalar value, because `Ty::Char` and `Ty::Int` are both
/// `MirTy::I64`.
///
/// Scanning an array of scalars can retain garbage that happens to look like
/// a pointer. That is the conservative collector's existing behaviour for any
/// `[Int]`, not something new here.
///
/// # Safety
/// `s` must point to a valid `NovaStr`.
#[no_mangle]
pub unsafe extern "C" fn nova_rt_str_chars(s: *const NovaStr) -> *mut u8 {
    // Counted first and written straight into the GC array, rather than
    // collected into a `Vec<char>` and copied. The intermediate vector was a
    // system-heap allocation per call, regrown whenever the string outgrew
    // its first guess, and a free: 6.1–6.8% of the server thread in
    // `examples/05-json-api/BENCHMARK.md`'s "(reprofile)".
    let text = as_str(s);
    let n = text.chars().count();
    // `8` for the length header plus `8` per element — the same size
    // arithmetic `nova_rt_alloc` is asked for when codegen builds an array.
    // A char count cannot overflow this on a 64-bit target, and `gc::alloc`
    // rejects an undescribable size regardless.
    //
    // `text` is read again after this allocation, which can run a
    // collection. Its bytes stay alive because `text` itself, a pointer to
    // them held in this frame, is a root: the collector scans every frame on
    // the stack and the callee-saved registers (`gc.rs`'s module doc
    // comment). The `NovaStr` header is not read again.
    let block = gc::alloc(8 + 8 * n, true);
    let words = block as *mut i64;
    *words = n as i64;
    for (i, c) in text.chars().enumerate() {
        *words.add(1 + i) = c as i64;
    }
    block
}

/// Encode a Nova `[Char]` back into a string.
///
/// A word that is not a valid Unicode scalar value becomes
/// [`char::REPLACEMENT_CHARACTER`] rather than aborting, matching what
/// [`nova_rt_char_to_str`] already does. Nova source cannot produce one —
/// there is no `Int` → `Char` conversion in the language (`let c: Char = 65`
/// is `E0010`, `'a' + 1` is `E0010`, and no such builtin exists) — so this is
/// defensive only.
///
/// # Safety
/// `cs` must point to a Nova array of `Char`: `{ len: i64, elems… }` with
/// element `i` at byte offset `8 + 8*i`.
#[no_mangle]
pub unsafe extern "C" fn nova_rt_str_from_chars(cs: *const u8) -> *mut NovaStr {
    let words = cs as *const i64;
    let n = (*words).max(0) as usize;
    let mut out = String::new();
    for i in 0..n {
        let v = *words.add(1 + i);
        out.push(char::from_u32(v as u32).unwrap_or(char::REPLACEMENT_CHARACTER));
    }
    gc_str(&out)
}

/// Uppercase `s` with full Unicode case mapping.
///
/// Whole-string rather than `Char` → `Char` because the mapping is not 1:1 —
/// `ß` uppercases to `SS` — so a per-character signature could not express it
/// and would silently corrupt such input.
///
/// # Safety
/// `s` must point to a valid `NovaStr`.
#[no_mangle]
pub unsafe extern "C" fn nova_rt_str_to_upper(s: *const NovaStr) -> *mut NovaStr {
    gc_str(&as_str(s).to_uppercase())
}

/// Lowercase `s` with full Unicode case mapping. Whole-string for the same
/// reason as [`nova_rt_str_to_upper`].
///
/// # Safety
/// `s` must point to a valid `NovaStr`.
#[no_mangle]
pub unsafe extern "C" fn nova_rt_str_to_lower(s: *const NovaStr) -> *mut NovaStr {
    gc_str(&as_str(s).to_lowercase())
}

/// Parse decimal text as a `Float`.
///
/// Returns `0.0` for anything Rust's parser rejects. That fallback is
/// unreachable by construction: `std/json`'s `scan_number` validates the
/// number's lexical shape against JSON's grammar — `-?(0|[1-9][0-9]*)`
/// `(\.[0-9]+)?([eE][+-]?[0-9]+)?` — and only then slices the matched span and
/// calls this, so every input is a text Rust's `f64` parser also accepts (its
/// accepted grammar is a strict superset of JSON's).
///
/// The fallback exists because **this function must not panic.** It is
/// `extern "C"` with no `-unwind`, so a panic cannot unwind out of it: it
/// escalates to `panic in a function that cannot unwind` and aborts the
/// process. See [`nova_rt_float_fixed`]'s doc comment for the measured
/// behaviour of that escalation. Hence `unwrap_or`, never `unwrap`.
///
/// # Safety
/// `s` must point to a valid `NovaStr`.
#[no_mangle]
pub unsafe extern "C" fn nova_rt_str_to_float(s: *const NovaStr) -> f64 {
    as_str(s).parse::<f64>().unwrap_or(0.0)
}

/// Whether `s` is text `str::parse::<f64>` accepts, `1` or `0`.
///
/// The other half of `std/strings`' `String.parse_float`: where this says
/// yes, [`nova_rt_str_to_float`] gives the value, and where it says no, that
/// `0.0` is a refusal (5.0 spec §5.3). So the grammar, and the value, are
/// Rust's on both sides of the pair, and the shim's `str_is_float` tests the
/// same grammar on WASM.
///
/// # Safety
/// `s` must point to a valid `NovaStr`.
#[no_mangle]
pub unsafe extern "C" fn nova_rt_str_is_float(s: *const NovaStr) -> i8 {
    i8::from(as_str(s).parse::<f64>().is_ok())
}

/// The IEEE 754 bits of `v`, as `f64::to_bits`, read as a signed `Int`.
///
/// Backs `std/core`'s `Float.to_bits` (5.0 spec §5.4). A runtime call rather
/// than a bit cast in MIR, because one `RtFunc` is then a call natively and a
/// shim entry on WASM, the user's choice there, with no statement new to any
/// backend; a float constant's bits are asked for once per constant, so the
/// call costs nothing that matters.
#[no_mangle]
pub extern "C" fn nova_rt_float_to_bits(v: f64) -> i64 {
    v.to_bits() as i64
}

/// Format an `Int` as a string.
///
/// The digits are written on the stack and copied once into GC memory,
/// rather than through `to_string`'s heap `String`.
#[no_mangle]
pub extern "C" fn nova_rt_int_to_str(v: i64) -> *mut NovaStr {
    // Twenty bytes hold `i64::MIN`: a sign and nineteen digits.
    let mut text = [0u8; 20];
    let mut at = text.len();
    let mut rest = v.unsigned_abs();
    loop {
        at -= 1;
        text[at] = b'0' + (rest % 10) as u8;
        rest /= 10;
        if rest == 0 {
            break;
        }
    }
    if v < 0 {
        at -= 1;
        text[at] = b'-';
    }
    let text = &text[at..];
    // SAFETY: the writer puts exactly `text.len()` ASCII bytes.
    unsafe { gc_str_filled(text.len(), |out| out.put(text)) }
}

/// Format a `Float` as a string.
#[no_mangle]
pub extern "C" fn nova_rt_float_to_str(v: f64) -> *mut NovaStr {
    gc_str(&v.to_string())
}

/// Format a `Float` to a fixed number of decimal places.
///
/// `extern "C"` with no `unsafe` and no `-unwind`, matching
/// [`nova_rt_float_to_str`] directly above: this takes no pointer, and
/// `format!` on an `f64` cannot panic once `places` is clamped. Do not reach
/// for `extern "C-unwind"` here because the async intrinsics use it -- the two
/// families differ, and an earlier draft of this increment's spec got it wrong
/// by pattern-matching the wrong neighbour.
///
/// `places` is clamped to `0..=17`. The ceiling is where an `f64` stops
/// carrying information. **The floor is load-bearing in a stronger way than
/// "it would panic":** a negative precision reaches `format!` and panics
/// `Formatting argument out of range`, and because this function is
/// `extern "C"` with no `-unwind` that panic cannot unwind — it escalates to
/// `panic in a function that cannot unwind` and **aborts the process**
/// (measured: `STATUS_STACK_BUFFER_OVERRUN`, on both the direct Rust path and
/// the JIT-compiled path, where the backtrace truncates at this frame because
/// generated code carries no unwind tables).
///
/// That escalation is the argument *for* `extern "C"` here rather than against
/// it. [`crate::task`]'s module docs already set the rule this follows:
/// anything reachable from a generated call site must abort rather than
/// attempt to unwind. The clamp is what keeps this function inside that rule.
#[no_mangle]
pub extern "C" fn nova_rt_float_fixed(v: f64, places: i64) -> *mut NovaStr {
    let places = places.clamp(0, 17) as usize;
    gc_str(&format!("{:.*}", places, v))
}

/// Format a `Bool` as `true` / `false`.
#[no_mangle]
pub extern "C" fn nova_rt_bool_to_str(v: i8) -> *mut NovaStr {
    gc_str(if v != 0 { "true" } else { "false" })
}

/// Format a `Char` (Unicode scalar value) as a string.
#[no_mangle]
pub extern "C" fn nova_rt_char_to_str(v: i64) -> *mut NovaStr {
    let c = char::from_u32(v as u32).unwrap_or(char::REPLACEMENT_CHARACTER);
    gc_str(&c.to_string())
}

/// Allocate `size` zeroed bytes for a heap value — a sum `{ tag, fields... }`,
/// record `{ fields... }`, array `{ len, elems... }`, or closure environment.
/// The result is GC-managed and its slots are traced for further pointers.
///
/// Never returns null: a size too large to describe as a heap layout, and one
/// the system allocator cannot satisfy, both abort (see [`gc::alloc`]).
#[no_mangle]
pub extern "C" fn nova_rt_alloc(size: i64) -> *mut u8 {
    gc::alloc(size.max(8) as usize, true)
}

/// Abort if `index` is outside `0..len` (an array bounds violation).
#[no_mangle]
pub extern "C" fn nova_rt_check_bounds(index: i64, len: i64) {
    if index < 0 || index >= len {
        eprintln!("nova: panic: array index {index} out of bounds for length {len}");
        std::process::abort();
    }
}

/// Abort the program with a panic message given as a Nova string.
///
/// # Safety
/// `s` must point to a valid `NovaStr`.
#[no_mangle]
pub unsafe extern "C" fn nova_rt_panic_str(s: *const NovaStr) -> ! {
    let msg = if s.is_null() { "" } else { as_str(s) };
    eprintln!("nova: panic: {msg}");
    std::process::abort();
}

/// `test_selector() -> i64`. See `Builtin::TestSelector`.
#[no_mangle]
pub extern "C" fn nova_rt_test_selector() -> i64 {
    std::env::var(process::TEST_SELECTION)
        .ok()
        .and_then(|s| s.parse::<i64>().ok())
        .unwrap_or(-1)
}

/// All runtime symbols, for registration with the JIT (or a linker map).
///
/// **Every `nova_mir::RtFunc` must appear here.** A `RtFunc` variant is
/// declared to both codegen backends by the `rt_funcs!` macro, which guarantees
/// the two backends cannot disagree about the enum — but it says nothing about
/// this table, which is hand-maintained. A variant missing from here compiles
/// clean and only fails when the JIT tries to resolve the symbol, inside
/// `cranelift-jit`'s `finalize_definitions`, which `panic!`s rather than
/// returning an error. `nova-codegen-cranelift`'s
/// `every_rt_func_symbol_is_registered_with_the_jit` pins the containment,
/// since that crate is the one that depends on both this one and `nova-mir`.
pub fn symbols() -> Vec<(&'static str, *const u8)> {
    vec![
        ("nova_rt_str_new", nova_rt_str_new as *const u8),
        ("nova_rt_println", nova_rt_println as *const u8),
        ("nova_rt_print", nova_rt_print as *const u8),
        ("nova_rt_eprint", nova_rt_eprint as *const u8),
        ("nova_rt_eprintln", nova_rt_eprintln as *const u8),
        ("nova_rt_str_concat", nova_rt_str_concat as *const u8),
        ("nova_rt_str_concat_n", nova_rt_str_concat_n as *const u8),
        ("nova_rt_str_join", nova_rt_str_join as *const u8),
        ("nova_rt_str_index_of", nova_rt_str_index_of as *const u8),
        ("nova_rt_json_quote", nova_rt_json_quote as *const u8),
        ("nova_rt_str_eq", nova_rt_str_eq as *const u8),
        ("nova_rt_str_cmp", nova_rt_str_cmp as *const u8),
        ("nova_rt_str_hash", nova_rt_str_hash as *const u8),
        ("nova_rt_str_len_chars", nova_rt_str_len_chars as *const u8),
        ("nova_rt_str_chars", nova_rt_str_chars as *const u8),
        (
            "nova_rt_str_from_chars",
            nova_rt_str_from_chars as *const u8,
        ),
        ("nova_rt_str_to_upper", nova_rt_str_to_upper as *const u8),
        ("nova_rt_str_to_lower", nova_rt_str_to_lower as *const u8),
        ("nova_rt_int_to_str", nova_rt_int_to_str as *const u8),
        ("nova_rt_float_to_str", nova_rt_float_to_str as *const u8),
        ("nova_rt_float_fixed", nova_rt_float_fixed as *const u8),
        ("nova_rt_str_to_float", nova_rt_str_to_float as *const u8),
        ("nova_rt_str_is_float", nova_rt_str_is_float as *const u8),
        ("nova_rt_float_to_bits", nova_rt_float_to_bits as *const u8),
        ("nova_rt_bool_to_str", nova_rt_bool_to_str as *const u8),
        ("nova_rt_char_to_str", nova_rt_char_to_str as *const u8),
        ("nova_rt_alloc", nova_rt_alloc as *const u8),
        ("nova_rt_check_bounds", nova_rt_check_bounds as *const u8),
        ("nova_rt_panic_str", nova_rt_panic_str as *const u8),
        ("nova_rt_test_selector", nova_rt_test_selector as *const u8),
        ("nova_rt_task_spawn", task::nova_rt_task_spawn as *const u8),
        (
            "nova_rt_task_block_on",
            task::nova_rt_task_block_on as *const u8,
        ),
        (
            "nova_rt_task_is_done",
            task::nova_rt_task_is_done as *const u8,
        ),
        (
            "nova_rt_task_take_output",
            task::nova_rt_task_take_output as *const u8,
        ),
        (
            "nova_rt_task_release",
            task::nova_rt_task_release as *const u8,
        ),
        (
            "nova_rt_task_yield_future",
            task::nova_rt_task_yield_future as *const u8,
        ),
        (
            "nova_rt_task_sleep_future_nanos",
            task::nova_rt_task_sleep_future_nanos as *const u8,
        ),
        (
            "nova_rt_task_join_future",
            task::nova_rt_task_join_future as *const u8,
        ),
        (
            "nova_rt_task_timeout_future",
            task::nova_rt_task_timeout_future as *const u8,
        ),
        (
            "nova_rt_fs_read_to_string",
            fs::nova_rt_fs_read_to_string as *const u8,
        ),
        (
            "nova_rt_fs_write_string",
            fs::nova_rt_fs_write_string as *const u8,
        ),
        (
            "nova_rt_fs_take_string",
            fs::nova_rt_fs_take_string as *const u8,
        ),
        (
            "nova_rt_fs_last_error_message",
            fs::nova_rt_fs_last_error_message as *const u8,
        ),
        ("nova_rt_fs_temp_dir", fs::nova_rt_fs_temp_dir as *const u8),
        ("nova_rt_fs_exists", fs::nova_rt_fs_exists as *const u8),
        (
            "nova_rt_fs_create_dir",
            fs::nova_rt_fs_create_dir as *const u8,
        ),
        (
            "nova_rt_fs_create_dir_all",
            fs::nova_rt_fs_create_dir_all as *const u8,
        ),
        (
            "nova_rt_fs_remove_file",
            fs::nova_rt_fs_remove_file as *const u8,
        ),
        (
            "nova_rt_fs_remove_dir_all",
            fs::nova_rt_fs_remove_dir_all as *const u8,
        ),
        ("nova_rt_fs_rename", fs::nova_rt_fs_rename as *const u8),
        ("nova_rt_fs_read_dir", fs::nova_rt_fs_read_dir as *const u8),
        (
            "nova_rt_fs_take_string_array",
            fs::nova_rt_fs_take_string_array as *const u8,
        ),
        ("nova_rt_fs_kind", fs::nova_rt_fs_kind as *const u8),
        ("nova_rt_fs_read", fs::nova_rt_fs_read as *const u8),
        (
            "nova_rt_fs_take_bytes",
            fs::nova_rt_fs_take_bytes as *const u8,
        ),
        ("nova_rt_fs_write", fs::nova_rt_fs_write as *const u8),
        (
            "nova_rt_io_stdin_read",
            io::nova_rt_io_stdin_read as *const u8,
        ),
        (
            "nova_rt_io_stdout_write",
            io::nova_rt_io_stdout_write as *const u8,
        ),
        (
            "nova_rt_io_stderr_write",
            io::nova_rt_io_stderr_write as *const u8,
        ),
        (
            "nova_rt_io_stdout_flush",
            io::nova_rt_io_stdout_flush as *const u8,
        ),
        (
            "nova_rt_io_stderr_flush",
            io::nova_rt_io_stderr_flush as *const u8,
        ),
        ("nova_rt_file_open", file::nova_rt_file_open as *const u8),
        ("nova_rt_file_close", file::nova_rt_file_close as *const u8),
        ("nova_rt_file_read", file::nova_rt_file_read as *const u8),
        ("nova_rt_file_write", file::nova_rt_file_write as *const u8),
        ("nova_rt_file_flush", file::nova_rt_file_flush as *const u8),
        (
            "nova_rt_net_connect_future",
            net::nova_rt_net_connect_future as *const u8,
        ),
        ("nova_rt_net_close", net::nova_rt_net_close as *const u8),
        (
            "nova_rt_net_read_future",
            net::nova_rt_net_read_future as *const u8,
        ),
        (
            "nova_rt_net_write_future",
            net::nova_rt_net_write_future as *const u8,
        ),
        (
            "nova_rt_net_read_timeout_future",
            net::nova_rt_net_read_timeout_future as *const u8,
        ),
        ("nova_rt_net_listen", net::nova_rt_net_listen as *const u8),
        (
            "nova_rt_net_local_port",
            net::nova_rt_net_local_port as *const u8,
        ),
        (
            "nova_rt_net_accept_future",
            net::nova_rt_net_accept_future as *const u8,
        ),
        (
            "nova_rt_net_connect_timeout_future",
            net::nova_rt_net_connect_timeout_future as *const u8,
        ),
        (
            "nova_rt_net_tls_handshake_future",
            tls::nova_rt_net_tls_handshake_future as *const u8,
        ),
        ("nova_rt_bytes_len", bytes::nova_rt_bytes_len as *const u8),
        (
            "nova_rt_bytes_from_string",
            bytes::nova_rt_bytes_from_string as *const u8,
        ),
        (
            "nova_rt_bytes_is_utf8",
            bytes::nova_rt_bytes_is_utf8 as *const u8,
        ),
        (
            "nova_rt_bytes_to_string_unchecked",
            bytes::nova_rt_bytes_to_string_unchecked as *const u8,
        ),
        ("nova_rt_bytes_at", bytes::nova_rt_bytes_at as *const u8),
        (
            "nova_rt_bytes_slice",
            bytes::nova_rt_bytes_slice as *const u8,
        ),
        (
            "nova_rt_bytes_concat",
            bytes::nova_rt_bytes_concat as *const u8,
        ),
        (
            "nova_rt_bytes_to_ints",
            bytes::nova_rt_bytes_to_ints as *const u8,
        ),
        (
            "nova_rt_bytes_from_ints",
            bytes::nova_rt_bytes_from_ints as *const u8,
        ),
        ("nova_rt_bytes_eq", bytes::nova_rt_bytes_eq as *const u8),
        ("nova_rt_int_hash_seed", nova_rt_int_hash_seed as *const u8),
        (
            "nova_rt_http_parse_request",
            http::nova_rt_http_parse_request as *const u8,
        ),
        (
            "nova_rt_http_parse_response",
            http::nova_rt_http_parse_response as *const u8,
        ),
        (
            "nova_rt_crypto_hash",
            crypto::nova_rt_crypto_hash as *const u8,
        ),
        (
            "nova_rt_crypto_random_bytes",
            crypto::nova_rt_crypto_random_bytes as *const u8,
        ),
        (
            "nova_rt_crypto_random_int",
            crypto::nova_rt_crypto_random_int as *const u8,
        ),
        (
            "nova_rt_crypto_pbkdf2_sha256",
            crypto::nova_rt_crypto_pbkdf2_sha256 as *const u8,
        ),
        (
            "nova_rt_crypto_pbkdf2_sha256_verify",
            crypto::nova_rt_crypto_pbkdf2_sha256_verify as *const u8,
        ),
        (
            "nova_rt_time_now_nanos",
            time::nova_rt_time_now_nanos as *const u8,
        ),
        (
            "nova_rt_time_now_epoch_nanos",
            time::nova_rt_time_now_epoch_nanos as *const u8,
        ),
        (
            "nova_rt_log_config_level",
            log::nova_rt_log_config_level as *const u8,
        ),
        (
            "nova_rt_log_config_to_stderr",
            log::nova_rt_log_config_to_stderr as *const u8,
        ),
        (
            "nova_rt_log_set_config",
            log::nova_rt_log_set_config as *const u8,
        ),
        (
            "nova_rt_shutdown_requested",
            signal::nova_rt_shutdown_requested as *const u8,
        ),
        (
            "nova_rt_process_arg_count",
            process::nova_rt_process_arg_count as *const u8,
        ),
        (
            "nova_rt_process_arg",
            process::nova_rt_process_arg as *const u8,
        ),
        (
            "nova_rt_process_exit",
            process::nova_rt_process_exit as *const u8,
        ),
        (
            "nova_rt_process_run",
            process::nova_rt_process_run as *const u8,
        ),
        (
            "nova_rt_process_take_status",
            process::nova_rt_process_take_status as *const u8,
        ),
        (
            "nova_rt_process_take_stdout",
            process::nova_rt_process_take_stdout as *const u8,
        ),
        (
            "nova_rt_process_take_stderr",
            process::nova_rt_process_take_stderr as *const u8,
        ),
        (
            "nova_rt_process_env",
            process::nova_rt_process_env as *const u8,
        ),
        (
            "nova_rt_process_current_exe",
            process::nova_rt_process_current_exe as *const u8,
        ),
        (
            "nova_rt_ui_state_present",
            ui::nova_rt_ui_state_present as *const u8,
        ),
        (
            "nova_rt_ui_state_load",
            ui::nova_rt_ui_state_load as *const u8,
        ),
        (
            "nova_rt_ui_state_store",
            ui::nova_rt_ui_state_store as *const u8,
        ),
        (
            "nova_rt_router_state_present",
            ui::nova_rt_router_state_present as *const u8,
        ),
        (
            "nova_rt_router_state_load",
            ui::nova_rt_router_state_load as *const u8,
        ),
        (
            "nova_rt_router_state_store",
            ui::nova_rt_router_state_store as *const u8,
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    unsafe fn to_string(s: *mut NovaStr) -> String {
        as_str(s).to_string()
    }

    unsafe fn make_str(s: &'static str) -> *mut NovaStr {
        nova_rt_str_new(s.as_ptr(), s.len() as u64)
    }

    #[test]
    fn int_to_str_formats() {
        unsafe {
            assert_eq!(to_string(nova_rt_int_to_str(6765)), "6765");
            assert_eq!(to_string(nova_rt_int_to_str(-1)), "-1");
        }
    }

    /// Every digit count from one to nineteen, both signs, and both ends of
    /// `i64`, against Rust's own formatting. `i64::MIN` has no positive
    /// counterpart, so a sign handled by negating the value overflows there.
    #[test]
    fn int_to_str_matches_rust_at_every_digit_count_and_both_ends() {
        let mut cases = vec![0, i64::MAX, i64::MIN, i64::MIN + 1];
        let mut p: i64 = 1;
        for _ in 0..19 {
            cases.extend([p, p - 1, -p, 1 - p]);
            p = p.saturating_mul(10);
        }
        for v in cases {
            unsafe { assert_eq!(to_string(nova_rt_int_to_str(v)), v.to_string(), "{v}") };
        }
    }

    #[test]
    fn bool_to_str_formats() {
        unsafe {
            assert_eq!(to_string(nova_rt_bool_to_str(1)), "true");
            assert_eq!(to_string(nova_rt_bool_to_str(0)), "false");
        }
    }

    /// Build a Nova `[String]` array `{ len, elems… }` from `parts`, for
    /// `nova_rt_str_concat_n`. The parts are allocated first so the array is
    /// the last allocation before the call.
    unsafe fn str_array(parts: &[&'static str]) -> *const u8 {
        let ptrs: Vec<*mut NovaStr> = parts.iter().map(|p| make_str(p)).collect();
        let block = gc::alloc(8 + 8 * ptrs.len(), true) as *mut i64;
        *block = ptrs.len() as i64;
        for (i, p) in ptrs.iter().enumerate() {
            *block.add(1 + i) = *p as i64;
        }
        block as *const u8
    }

    /// The lengths every layout test covers: empty, short, one whose
    /// `16 + len` crosses a class boundary, the largest that stays a small
    /// object (`16 + 2032 = 2048`), the first that goes to the large path, and
    /// a large one at a class size.
    const STR_LENGTHS: [usize; 6] = [0, 2, 113, 2032, 2033, 2048];

    /// `len` ASCII bytes with a static lifetime, so `make_str` can take them.
    fn text_of(len: usize) -> &'static str {
        let s: String = "abcdefghij".repeat(len / 10 + 1)[..len].to_string();
        Box::leak(s.into_boxed_str())
    }

    /// One leaf object per runtime string: the header at its start, the bytes
    /// inline at offset 16
    /// (`docs/superpowers/specs/2026-10-04-one-allocation-strings-design.md`).
    unsafe fn assert_one_leaf_string(s: *mut NovaStr, expected: &str) {
        let len = expected.len();
        assert_eq!(
            gc::object_info(s as usize),
            Some((16 + len.max(1), false)),
            "len {len}: one leaf object of 16 + max(len, 1) bytes"
        );
        assert_eq!(
            (*s).ptr as usize,
            s as usize + 16,
            "len {len}: bytes inline at offset 16"
        );
        assert_eq!((*s).len, len as u64, "len {len}");
        assert_eq!(as_str(s), expected, "len {len}");
    }

    #[test]
    fn a_runtime_string_is_one_leaf_object_with_its_bytes_inline() {
        for len in STR_LENGTHS {
            let expected = text_of(len);
            unsafe {
                assert_one_leaf_string(gc_str(expected), expected);
                // `gc_str_filled` through a builtin, the text split across two
                // literals.
                let (a, b) = expected.split_at(len / 2);
                assert_one_leaf_string(nova_rt_str_concat(make_str(a), make_str(b)), expected);
            }
        }
    }

    #[test]
    fn a_literal_header_is_a_sixteen_byte_leaf() {
        unsafe {
            let s = make_str("literal");
            assert_eq!(gc::object_info(s as usize), Some((16, false)));
            assert_eq!(as_str(s), "literal");
        }
    }

    #[test]
    fn an_empty_strings_pointer_lies_inside_its_own_object() {
        unsafe {
            let s = gc_str("");
            let base = s as usize;
            let ptr = (*s).ptr as usize;
            let size = gc::object_info(base).expect("a live object").0;
            assert!(
                base + 16 <= ptr && ptr < base + size,
                "ptr {ptr:#x} must lie in [{:#x}, {:#x})",
                base + 16,
                base + size
            );
        }
    }

    /// A string reached only through a pointer into its bytes -- at offset 16
    /// and at its last byte -- survives a collection, with an unrooted control
    /// swept. Explicit roots, so it is deterministic on every platform.
    #[test]
    fn a_runtime_string_reached_only_through_its_bytes_survives_a_collection() {
        for len in [2usize, 113, 2033] {
            let expected = text_of(len);
            unsafe {
                let s = gc_str(expected);
                let control = gc_str(expected);
                assert!(gc::object_info(s as usize).is_some(), "len {len}");
                assert!(gc::object_info(control as usize).is_some(), "len {len}");
                for k in [0, len - 1] {
                    gc::sweep_with_roots_for_test(&[(*s).ptr as usize + k]);
                    assert_eq!(
                        gc::object_info(s as usize),
                        Some((16 + len, false)),
                        "len {len} k {k}: the whole object survives"
                    );
                }
                assert_eq!(
                    gc::object_info(control as usize),
                    None,
                    "len {len}: the unrooted control is swept"
                );
                assert_eq!(as_str(s), expected, "len {len}");
            }
        }
    }

    /// Every `.rs` file under this crate's `src`, found by walking the
    /// directory at test time, so a module added later is scanned without
    /// anyone listing it.
    fn runtime_sources() -> Vec<(String, String)> {
        fn walk(dir: &std::path::Path, out: &mut Vec<(String, String)>) {
            let mut entries: Vec<_> = std::fs::read_dir(dir)
                .expect("the crate's src directory is readable")
                .map(|e| e.expect("a readable directory entry").path())
                .collect();
            entries.sort();
            for path in entries {
                if path.is_dir() {
                    walk(&path, out);
                } else if path.extension().is_some_and(|x| x == "rs") {
                    let text = std::fs::read_to_string(&path).expect("a readable source file");
                    out.push((path.display().to_string(), text.replace("\r\n", "\n")));
                }
            }
        }
        let mut out = Vec::new();
        walk(
            &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
            &mut out,
        );
        out
    }

    /// A file's production code: the lines before the first line that is
    /// exactly `mod tests {`, with comment lines dropped. Matching the whole
    /// line, not a substring, keeps a mention of `mod tests {` in a comment
    /// from cutting the scan short.
    fn production_code(source: &str) -> String {
        source
            .lines()
            .take_while(|l| l.trim() != "mod tests {")
            .filter(|l| !l.trim_start().starts_with("//"))
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// `.ptr =` and `.ptr=` assignments in `code`, not counting a `==`
    /// comparison that starts the same way.
    fn ptr_assignments(code: &str) -> usize {
        [".ptr =", ".ptr="]
            .iter()
            .map(|needle| {
                code.match_indices(needle)
                    .filter(|(i, m)| !code[i + m.len()..].starts_with('='))
                    .count()
            })
            .sum()
    }

    /// **Where a `NovaStr`'s `ptr` may be written, pinned.** Every header is a
    /// leaf, so the collector never traces a `ptr`: a header pointing into
    /// another GC object would not keep it alive. Only [`alloc_str_object`]
    /// (`ptr` = its own bytes) and [`nova_rt_str_new`] (`ptr` = its caller's
    /// pointer, static literal data by its `# Safety` contract) write one.
    ///
    /// This scans the production code of every `.rs` file under the crate's
    /// `src` and fails on any of:
    /// - a `.ptr =` assignment outside those two builders;
    /// - a `.ptr` on a line that also takes an address (`&mut `,
    ///   `addr_of_mut!`, `addr_of!`, `&raw `), the start of a write through
    ///   `ptr::write`, `mem::replace`, `mem::swap` or a `cast_mut`;
    /// - a `NovaStr` struct literal, or an `impl` block on it;
    /// - a call to `nova_rt_str_new` from this crate's production code, so a
    ///   zero-copy slice cannot hand it a pointer into a GC string. Its only
    ///   callers are the code generators, for string literals.
    ///
    /// It is a text scan, not a proof, and what it cannot see is open-ended.
    /// Among it: a raw write at an offset (`*(p as *mut *const u8).add(1) =
    /// ...`), a header copied whole or built from raw words (`ptr::read`,
    /// `copy_nonoverlapping`, `transmute`), a call to `nova_rt_str_new`
    /// through a function pointer or alias, anything reached through a
    /// renamed path (`use ... as`, a type alias), a write split across lines,
    /// and code outside this crate.
    #[test]
    fn only_the_two_builders_write_a_novastr_ptr() {
        let sources = runtime_sources();
        // Coverage floor: a scan that found nothing would pass vacuously.
        assert!(
            sources.len() >= 14,
            "scanned only {} runtime source files",
            sources.len()
        );
        let lib_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("src")
            .join("lib.rs")
            .display()
            .to_string();
        let lib = sources
            .iter()
            .find(|(p, _)| *p == lib_path)
            .expect("lib.rs is among the scanned files");

        for (path, source) in &sources {
            let code = production_code(source);
            let writes = ptr_assignments(&code);
            if *path == lib_path {
                assert_eq!(
                    writes, 2,
                    "{path}: exactly two `.ptr =` writes, one per builder"
                );
            } else {
                assert_eq!(
                    writes, 0,
                    "{path}: writes a `NovaStr`'s `ptr` outside the two builders"
                );
            }
            let literals = code.matches("NovaStr {").count()
                - code.matches("struct NovaStr {").count()
                - code.matches("*mut NovaStr {").count()
                - code.matches("*const NovaStr {").count();
            assert_eq!(
                literals, 0,
                "{path}: builds or implements `NovaStr` outside its definition"
            );
            let borrows = code
                .lines()
                .filter(|l| {
                    l.contains(".ptr")
                        && ["&mut ", "addr_of_mut!", "addr_of!", "&raw "]
                            .iter()
                            .any(|b| l.contains(b))
                })
                .count();
            assert_eq!(
                borrows, 0,
                "{path}: takes the address of a `NovaStr`'s `ptr`"
            );
            // lib.rs holds the definition; nothing in production code calls it.
            let calls = code.matches("nova_rt_str_new(").count();
            let definitions = usize::from(*path == lib_path);
            assert_eq!(
                calls, definitions,
                "{path}: calls `nova_rt_str_new` from production code"
            );
        }

        let code = production_code(&lib.1);
        for builder in ["fn alloc_str_object(", "fn nova_rt_str_new("] {
            let start = code.find(builder).expect("the builder exists");
            let end = start
                + code[start..]
                    .find("\n}\n")
                    .expect("the builder's closing brace");
            assert_eq!(
                ptr_assignments(&code[start..end]),
                1,
                "`{builder}` writes `ptr` exactly once"
            );
        }
    }

    #[test]
    fn concat_n_joins_every_part_in_order() {
        unsafe {
            for parts in [
                &[][..],
                &["solo"][..],
                &["a", "b", "c"][..],
                &["", "x", ""][..],
                &["日本", "語", "🦀", "-", "é"][..],
            ] {
                let got = as_str(nova_rt_str_concat_n(str_array(parts))).to_string();
                assert_eq!(got, parts.concat(), "parts {parts:?}");
            }
        }
    }

    /// Against a character-level reference: the first `i` at which the
    /// needle's characters match the haystack's, or `-1`. Multi-byte text
    /// before a match is what tells a character index from a byte index.
    #[test]
    fn index_of_reports_the_first_match_as_a_character_index() {
        fn reference(h: &str, n: &str) -> i64 {
            let hc: Vec<char> = h.chars().collect();
            let nc: Vec<char> = n.chars().collect();
            if nc.len() > hc.len() {
                return -1;
            }
            (0..=hc.len() - nc.len())
                .find(|&i| hc[i..i + nc.len()] == nc[..])
                .map_or(-1, |i| i as i64)
        }
        unsafe {
            for (h, n) in [
                ("hello wörld, hello wörld", "wörld"),
                ("日本語のテキスト", "テキ"),
                ("aé🦀aé🦀", "🦀a"),
                ("axbab", "ab"),
                ("aaa", "aa"),
                ("abc", "abc"),
                ("ab", "abc"),
                ("application/json", "\r"),
                ("", "a"),
                ("", ""),
                ("é", ""),
                ("é", "e"),
            ] {
                let got = nova_rt_str_index_of(make_str(h), make_str(n));
                assert_eq!(got, reference(h, n), "haystack {h:?} needle {n:?}");
            }
        }
    }

    /// Against a character-level port of the Nova `quote` this replaced in
    /// `std/json`: every control character, both characters that need a
    /// backslash, the boundary at `0x7F`, and multi-byte text.
    #[test]
    fn json_quote_matches_the_character_level_escaper() {
        fn reference(s: &str) -> String {
            let mut out = String::from("\"");
            for c in s.chars() {
                let code = c as u32;
                match c {
                    '"' => out.push_str("\\\""),
                    '\\' => out.push_str("\\\\"),
                    _ if code < 32 => match code {
                        10 => out.push_str("\\n"),
                        13 => out.push_str("\\r"),
                        9 => out.push_str("\\t"),
                        8 => out.push_str("\\b"),
                        12 => out.push_str("\\f"),
                        _ => out.push_str(&format!("\\u00{code:02x}")),
                    },
                    _ => out.push(c),
                }
            }
            out.push('"');
            out
        }
        let controls: &'static str = Box::leak(
            (0u8..32)
                .map(|b| b as char)
                .collect::<String>()
                .into_boxed_str(),
        );
        unsafe {
            for s in [
                "",
                "User Number 7",
                "a\"b\\c\nd",
                controls,
                "\u{7f}",
                "é🦀日本",
                "x\u{1f}y\u{0}z",
                "\"\\\"",
                "tab\there",
                // Multi-byte text right before an escape: a copy measured in
                // characters instead of bytes would take the wrong run here.
                "é\"🦀\n",
                "日本\u{1}語",
            ] {
                let got = as_str(nova_rt_json_quote(make_str(s)));
                assert_eq!(got, reference(s), "input {s:?}");
            }
        }
    }

    /// Against Rust's own `join`, over `concat_n`'s shapes and separators
    /// from empty to multi-byte: a dropped, doubled or trailing separator,
    /// or a skipped part, changes the result for at least one pair.
    #[test]
    fn join_puts_the_separator_between_every_pair_of_parts() {
        unsafe {
            for sep in ["", ",", "->", "—🦀"] {
                for parts in [
                    &[][..],
                    &["solo"][..],
                    &["a", "b", "c"][..],
                    &["", "x", ""][..],
                    &["日本", "語", "🦀", "-", "é"][..],
                ] {
                    let got = as_str(nova_rt_str_join(make_str(sep), str_array(parts)));
                    assert_eq!(got, parts.join(sep), "sep {sep:?} parts {parts:?}");
                }
            }
        }
    }

    /// Against Rust's own concatenation, with either side empty and with
    /// multi-byte text on both.
    #[test]
    fn concat_keeps_both_sides_whole() {
        unsafe {
            for (a, b) in [
                ("", ""),
                ("", "x"),
                ("x", ""),
                ("foo", "bar"),
                ("日本", "🦀é"),
            ] {
                let got = as_str(nova_rt_str_concat(make_str(a), make_str(b)));
                assert_eq!(got, format!("{a}{b}"), "{a:?} + {b:?}");
            }
        }
    }

    #[test]
    fn concat_and_eq_work() {
        unsafe {
            let a = nova_rt_str_new("foo".as_ptr(), 3);
            let b = nova_rt_str_new("bar".as_ptr(), 3);
            let ab = nova_rt_str_concat(a, b);
            assert_eq!(to_string(ab), "foobar");
            let c = nova_rt_str_new("foobar".as_ptr(), 6);
            assert_eq!(nova_rt_str_eq(ab, c), 1);
            assert_eq!(nova_rt_str_eq(a, b), 0);
        }
    }

    #[test]
    fn alloc_is_writable() {
        let p = nova_rt_alloc(24);
        assert!(!p.is_null());
        unsafe {
            *(p as *mut i64) = 42;
            assert_eq!(*(p as *const i64), 42);
        }
    }

    #[test]
    fn str_cmp_orders_lexicographically() {
        unsafe {
            let a = make_str("abc");
            let b = make_str("abd");
            let c = make_str("abc");
            assert_eq!(nova_rt_str_cmp(a, b), -1);
            assert_eq!(nova_rt_str_cmp(b, a), 1);
            assert_eq!(nova_rt_str_cmp(a, c), 0);
        }
    }

    #[test]
    fn str_cmp_prefix_is_less() {
        unsafe {
            let a = make_str("ab");
            let b = make_str("abc");
            assert_eq!(nova_rt_str_cmp(a, b), -1);
        }
    }

    #[test]
    fn str_hash_is_deterministic_and_distinguishes() {
        unsafe {
            let a = make_str("hello");
            let b = make_str("hello");
            let c = make_str("world");
            assert_eq!(nova_rt_str_hash(a), nova_rt_str_hash(b));
            assert_ne!(nova_rt_str_hash(a), nova_rt_str_hash(c));
        }
    }

    #[test]
    fn str_hash_handles_empty() {
        unsafe {
            let e = make_str("");
            // Must not panic and must be stable.
            assert_eq!(nova_rt_str_hash(e), nova_rt_str_hash(make_str("")));
        }
    }

    #[test]
    fn int_hash_seed_is_stable_within_a_process() {
        // Whatever the value is, every call in one process must agree: a `Map`
        // built under one seed and probed under another finds nothing.
        let first = nova_rt_int_hash_seed();
        for _ in 0..64 {
            assert_eq!(nova_rt_int_hash_seed(), first);
        }
    }

    #[test]
    fn int_and_str_hash_seeds_are_drawn_separately() {
        // Were these one value, `(0).hash()` would equal `("").hash()` exactly
        // in Nova. This pins that they differ, which is what the separate
        // `RandomState::new()` call buys. It does NOT pin that recovering one
        // fails to yield the other: two calls on one thread share `k1` and differ
        // in `k0` by the calls between them, and these two may instead come from
        // separate draws, so that question is about a keyed hash
        // under a related key and is untested here. The variant is deliberately
        // not named, for the reason `int_hash_seed`'s doc comment gives: `std`
        // documents `DefaultHasher`'s algorithm as unspecified, and the
        // related-key argument holds for any keyed hash. See that comment.
        // Equality is possible by chance at about 2^-64, which is the same
        // order this project already accepts for the cross-process string test.
        assert_ne!(int_hash_seed(), str_hash_seed());
        // The line above compares the two PRIVATE helpers, so on its own it
        // would still pass if the export returned the string seed -- the other
        // test in this pair calls the export but compares it only against
        // itself. These two pin the export: the first rules out its returning
        // the string seed, and the second pins it to the int seed, which is
        // the wiring this intrinsic exists to get right. The second is the
        // stronger claim and implies the first given the assert above; both
        // are here because the `!=` names the specific confusion worth
        // excluding if the `==` is ever weakened.
        assert_ne!(nova_rt_int_hash_seed() as u64, str_hash_seed());
        assert_eq!(nova_rt_int_hash_seed() as u64, int_hash_seed());
    }

    #[test]
    fn str_len_chars_counts_scalars_not_bytes() {
        unsafe {
            assert_eq!(nova_rt_str_len_chars(make_str("café")), 4);
            assert_eq!(nova_rt_str_len_chars(make_str("日本語")), 3);
            assert_eq!(nova_rt_str_len_chars(make_str("")), 0);
            // A 4-byte scalar outside the BMP is still one character.
            assert_eq!(nova_rt_str_len_chars(make_str("🦀")), 1);
        }
    }

    #[test]
    fn str_chars_writes_the_array_layout_codegen_expects() {
        unsafe {
            let block = nova_rt_str_chars(make_str("a→🦀"));
            let words = block as *const i64;
            // Length header first, then one i64 scalar per element.
            assert_eq!(*words, 3);
            assert_eq!(*words.add(1), 'a' as i64);
            assert_eq!(*words.add(2), '→' as i64);
            assert_eq!(*words.add(3), '🦀' as i64);
            // Reading back the written words alone cannot tell a correctly
            // sized 32-byte block (8 header + 8*3 elements) from one that
            // merely has enough allocator slop past a *wrong* declared size
            // for these four words to still land in live memory, and cannot
            // observe the `scan` flag at all — it only affects GC behaviour,
            // not what's readable. Assert what `alloc` actually recorded.
            assert_eq!(gc::object_info(block as usize), Some((32, true)));
            // An empty string still yields a well-formed zero-length array.
            let empty = nova_rt_str_chars(make_str(""));
            assert_eq!(*(empty as *const i64), 0);
            assert_eq!(gc::object_info(empty as usize), Some((8, true)));
        }
    }

    /// A long string whose byte length and character count differ, so an
    /// array sized or filled by bytes instead of characters cannot pass: 100
    /// repetitions of `aé🦀` are 300 characters in 700 bytes.
    #[test]
    fn str_chars_sizes_and_fills_by_character_on_a_long_mixed_string() {
        unsafe {
            let text: &'static str = Box::leak("aé🦀".repeat(100).into_boxed_str());
            assert_eq!(text.len(), 700);
            let block = nova_rt_str_chars(make_str(text));
            let words = block as *const i64;
            assert_eq!(*words, 300);
            for (i, c) in text.chars().enumerate() {
                assert_eq!(*words.add(1 + i), c as i64, "element {i}");
            }
            assert_eq!(gc::object_info(block as usize), Some((8 + 8 * 300, true)));
        }
    }

    #[test]
    fn str_from_chars_round_trips_and_substitutes_invalid_scalars() {
        unsafe {
            for s in ["", "ascii", "café", "日本語", "🦀🇹🇭"] {
                let back = nova_rt_str_from_chars(nova_rt_str_chars(make_str(s)));
                assert_eq!(nova_rt_str_eq(back, make_str(s)), 1, "round-trip {s}");
            }
            // A surrogate is not a scalar value; substitute, do not abort.
            let block = gc::alloc(16, true) as *mut i64;
            *block = 1;
            *block.add(1) = 0xD800;
            let s = nova_rt_str_from_chars(block as *const u8);
            assert_eq!(as_str(s), "\u{FFFD}");
        }
    }

    #[test]
    fn case_mapping_handles_the_non_one_to_one_cases() {
        unsafe {
            assert_eq!(as_str(nova_rt_str_to_upper(make_str("Straße"))), "STRASSE");
            assert_eq!(as_str(nova_rt_str_to_lower(make_str("HÉLLO"))), "héllo");
            assert_eq!(as_str(nova_rt_str_to_upper(make_str(""))), "");
        }
    }

    /// `case_mapping_handles_the_non_one_to_one_cases` only proves the two
    /// directions are each individually *correct*; it does not by itself
    /// prove that `nova_rt_str_to_upper` and `nova_rt_str_to_lower` are
    /// distinguishable from EACH OTHER or from an identity function that
    /// just returns its input. Both are real mutations a one-character typo
    /// could introduce (swapping which `.to_*case()` call a body makes, or
    /// dropping the case-mapping call entirely), and neither would be caught
    /// by a test that only checks the "forward" direction of each function in
    /// isolation if a caller isn't careful to pick inputs that actually
    /// change under the wrong operation too. Every input below is chosen so
    /// upper/lower/identity all disagree, so any of the three mutations
    /// produces a visibly wrong string here.
    #[test]
    fn case_mapping_is_distinguishable_from_identity_and_from_each_other() {
        unsafe {
            let straße_upper = as_str(nova_rt_str_to_upper(make_str("Straße")));
            assert_eq!(straße_upper, "STRASSE");
            assert_ne!(straße_upper, "Straße"); // rules out identity
            assert_ne!(
                straße_upper,
                as_str(nova_rt_str_to_lower(make_str("Straße")))
            ); // rules out the swap

            let hello_lower = as_str(nova_rt_str_to_lower(make_str("HÉLLO")));
            assert_eq!(hello_lower, "héllo");
            assert_ne!(hello_lower, "HÉLLO"); // rules out identity
            assert_ne!(hello_lower, as_str(nova_rt_str_to_upper(make_str("HÉLLO")))); // rules out the swap

            // A string with no cased characters at all (distinct from a
            // mixed string like "abc123", which still has letters to
            // transform) is unchanged by either direction — the identity
            // outcome is *correct* here, so this specifically exercises that
            // neither wrapper corrupts input it has nothing to do to.
            assert_eq!(
                as_str(nova_rt_str_to_upper(make_str("123 456!"))),
                "123 456!"
            );
            assert_eq!(
                as_str(nova_rt_str_to_lower(make_str("123 456!"))),
                "123 456!"
            );
        }
    }

    /// The requested number of places, including a trailing zero the value does
    /// not itself carry.
    #[test]
    fn float_fixed_renders_the_requested_places() {
        unsafe {
            assert_eq!(to_string(nova_rt_float_fixed(100.0 / 3.0, 2)), "33.33");
            assert_eq!(to_string(nova_rt_float_fixed(1.5, 3)), "1.500");
            assert_eq!(to_string(nova_rt_float_fixed(33.333, 0)), "33");
        }
    }

    /// Every lexical shape `std/json`'s `scan_number` can hand this — an
    /// integer, a decimal, a negative, both exponent letters, and all three
    /// exponent signs — plus the rejection path.
    ///
    /// "Both exponent spellings" is what this used to say, and it covered only
    /// `e` versus `E`, leaving out the `[+-]?` the grammar quoted on
    /// [`nova_rt_str_to_float`] admits beside them. `scan_number` accepts an
    /// explicit `+` there, so `1e+3` is a shape it really can hand this, and
    /// before that case was added no explicit `+` exponent existed anywhere in
    /// the repository — grepped, not assumed.
    ///
    /// The rejection cases are the load-bearing ones. `unwrap_or(0.0)` rather
    /// than `unwrap` is not a style choice: `unwrap` here would abort the whole
    /// process rather than fail an assertion, because this function cannot
    /// unwind (see its doc comment). These two cases are what proves the
    /// fallback returns instead.
    #[test]
    fn str_to_float_parses_every_shape_the_json_scanner_produces() {
        unsafe {
            assert_eq!(nova_rt_str_to_float(make_str("12")), 12.0);
            assert_eq!(nova_rt_str_to_float(make_str("2.5")), 2.5);
            assert_eq!(nova_rt_str_to_float(make_str("-3.5")), -3.5);
            assert_eq!(nova_rt_str_to_float(make_str("1e3")), 1000.0);
            assert_eq!(nova_rt_str_to_float(make_str("1e+3")), 1000.0);
            assert_eq!(nova_rt_str_to_float(make_str("1.5E-2")), 0.015);

            // `-0` must not collapse to `0`: JSON writes both, they are
            // distinct `f64` bit patterns, and Display shows the sign. Compared
            // via the sign bit because `-0.0 == 0.0` is true, so an `assert_eq!`
            // against `-0.0` would pass even if the sign were lost.
            let neg_zero = nova_rt_str_to_float(make_str("-0"));
            assert_eq!(neg_zero, 0.0);
            assert!(neg_zero.is_sign_negative(), "-0 must keep its sign");

            // Rejected input: text that is not a number, and the empty string.
            assert_eq!(nova_rt_str_to_float(make_str("nope")), 0.0);
            assert_eq!(nova_rt_str_to_float(make_str("")), 0.0);
        }
    }

    /// `str_is_float` says yes exactly where Rust's parser does, so
    /// `parse_float` tells a refused text from a `0.0` (5.0 spec §5.3).
    #[test]
    fn str_is_float_is_rusts_grammar() {
        let taken = [
            "0", "-0", "+1", "1.", ".5", "1e5", "1E-5", "1e+5", "inf", "-INF", "infinity", "NaN",
            "+nan", "1e400", "4.9e-324",
        ];
        let refused = [
            "", "+", "-", ".", "e5", "1e", "1e+", "1.5.2", " 1", "1 ", "1_000", "0x1A", "infinit",
            "nanx", "--1",
        ];
        unsafe {
            for s in taken {
                assert_eq!(nova_rt_str_is_float(make_str(s)), 1, "{s:?} is a float");
            }
            for s in refused {
                assert_eq!(nova_rt_str_is_float(make_str(s)), 0, "{s:?} is not a float");
            }
        }
    }

    /// `float_to_bits` is `f64::to_bits`, read as an `i64` (5.0 spec §5.4).
    #[test]
    fn float_to_bits_is_rusts_to_bits() {
        assert_eq!(nova_rt_float_to_bits(0.0), 0);
        assert_eq!(nova_rt_float_to_bits(-0.0), i64::MIN);
        assert_eq!(nova_rt_float_to_bits(1.0), 0x3FF0_0000_0000_0000);
        assert_eq!(nova_rt_float_to_bits(f64::from_bits(1)), 1);
        assert_eq!(nova_rt_float_to_bits(f64::MAX), 0x7FEF_FFFF_FFFF_FFFF);
        assert_eq!(nova_rt_float_to_bits(f64::INFINITY), 0x7FF0_0000_0000_0000);
        assert_eq!(
            nova_rt_float_to_bits(f64::NEG_INFINITY),
            0xFFF0_0000_0000_0000_u64 as i64
        );
        assert_eq!(nova_rt_float_to_bits(f64::NAN), 0x7FF8_0000_0000_0000);
    }

    /// A negative `places` has no meaning and must never reach `format!`'s
    /// precision argument, which would panic.
    #[test]
    fn negative_places_clamps_to_zero() {
        unsafe {
            assert_eq!(to_string(nova_rt_float_fixed(1.75, -1)), "2");
            assert_eq!(to_string(nova_rt_float_fixed(1.75, -1000)), "2");
        }
    }

    /// Beyond 17 digits an `f64` carries no further information.
    #[test]
    fn places_above_seventeen_clamps() {
        unsafe {
            let at_limit = to_string(nova_rt_float_fixed(1.0 / 3.0, 17));
            let beyond = to_string(nova_rt_float_fixed(1.0 / 3.0, 40));
            assert_eq!(at_limit, beyond, "places above 17 must clamp to 17");
            assert_eq!(at_limit.len(), 19, "0. plus 17 digits");
        }
    }

    /// A formatter that fails on a value its type permits is worse than one that
    /// shows it, so the non-finite values render as Rust renders them.
    #[test]
    fn non_finite_values_render_like_rust() {
        unsafe {
            assert_eq!(to_string(nova_rt_float_fixed(f64::NAN, 2)), "NaN");
            assert_eq!(to_string(nova_rt_float_fixed(f64::INFINITY, 2)), "inf");
            assert_eq!(to_string(nova_rt_float_fixed(f64::NEG_INFINITY, 2)), "-inf");
        }
    }
}
