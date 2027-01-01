# 20 — Standard Library Specification

> Phase: 2 (core), 4 (frontend)
> Location: `std/` (written in Nova, with FFI to `nova-runtime` Rust crate)

---

## 1. Module Index (v1.0)

```
std/core         primitives, Option, Result, traits
std/fmt          formatting (Display, Debug, write)
std/io           I/O abstractions
std/fs           filesystem
std/bytes        immutable byte buffers
std/net          TCP/UDP/Unix sockets
std/http         HTTP client + server
std/json         JSON parse/serialize (codec-based)
std/crypto       hashing, AEAD, random
std/time         Instant, Duration, sleep
std/log          structured logging
std/test         test framework
std/collections  Vec, Map, Set, Queue
std/strings      Unicode-aware string ops
std/regex        PCRE-compatible
std/process      spawn, env, args
std/sync         Mutex, RwLock, channel, atomic
std/task         async runtime primitives
```

**AMENDED 2026-08-12 (branch `byte-type`):** `std/bytes` shipped as a `STD_MODULES` entry this branch
(`docs/superpowers/specs/2026-08-12-byte-type-design.md`) but this index still listed only the six
prior entries — added above. Like `std/strings`, `std/regex`, `std/process` and `std/net`, it has no
dedicated numbered section below yet.

**AMENDED 2026-08-16 (branch `io-poller-std-net`): the paragraph above is now
stale for one of its four names.** `std/net` gained a dedicated section, §16,
appended after §15 rather than inserted in module-index order (see §16's own
opening note for why). `std/bytes`, `std/strings`, `std/regex` and
`std/process` still have no dedicated numbered section below.

**AMENDED 2026-10-05 (branch `examples-04-todo-cli`): `std/process` now has one,
§17,** appended after §16 for the reason §16's opening note gives. Only `args`
ships, with `exit`; `spawn` and `env` do not exist.

**AMENDED 2026-10-06 (branch `phase-2-closeout`): §18 and §19 now cover
`std/strings` and `std/bytes`,** appended after §17 for the same reason.
`std/regex` alone has no section, and is not built. How much of each module
in this index shipped by `v0.2.0` is recorded in
`docs/adr/0025-phase-2-boundary.md`'s inventory table.
`std/regex`: now §20 (2026-12-06, ADR 0066).

**AMENDED 2026-10-16 (branch `claude/loving-archimedes-frtf5q`): `std/dom`**,
a WASM build's only, is std's first module outside the prelude: a program
imports it with `import dom`, and natively that import is E0092. The names
`dom` and `ui` are std's: no package may take them, and a project module
under either that an `import` reaches is E0093.
Its functions are listed in
`docs/superpowers/specs/2026-10-16-phase-4-2-std-dom-and-the-shim-design.md`
§6 (ADR 0041).

**Amended 2026-10-29 (branch `claude/loving-archimedes-frtf5q-50c`):** of
`std/process`'s "spawn, env, args", `env` ships, and `run` and `status`
stand in for `spawn`, beside `current_exe` (`docs/superpowers/specs/2026-10-26-phase-5-0-the-language-and-std-a-compiler-needs-design.md` §5.7, §5.8;
`docs/adr/0050-the-std-a-compiler-needs.md`). They are native only, as
the rest of the module is: on WASM, naming one is E0092. `std/collections`
gains `OrderedMap` (§5.6) beside `Map`, on both targets; `Queue` is still
not built. §17 and §12 have the details.

**AMENDED 2026-10-17 (branch `claude/loving-archimedes-frtf5q-43`): `std/ui`
and `std/ui/html`**, on both targets, are imported too: `import ui` for
reactivity and views, `import ui::html` for the element builders, std's
only nested import path. Their functions are listed in
`docs/superpowers/specs/2026-10-17-phase-4-3-std-ui-reactivity-and-views-design.md`
§5 to §7 (ADR 0042).

**Amended 2026-10-19 (branch `claude/loving-archimedes-frtf5q-46`):
`std/ui/ssr`**, a native build's only, is imported with `import ui::ssr`,
and on WASM that import is E0092, as `import dom` is natively. It holds
`Page`, `page`, `page_with` and `document`, which render the page at a
location to a string, and `Site` and `serve`, which serve a built `dist/`
and render each other `GET` as a page, or, given `--ssg <dir>`, write the
static routes' pages. `std/ui` gains `render_hydratable`, `hydrate` and
`hydrate_with`; `std/ui/router` gains `with_location`, `found` and
`static_paths`; and `std/dom` gains `console_error`. They are listed in
`docs/superpowers/specs/2026-10-19-phase-4-6-ssr-hydration-and-ssg-design.md`
§3 to §6 and §8 (ADR 0045).

**Amended 2026-10-21 (branch `claude/loving-archimedes-frtf5q-47`):
`std/ui/ssr`** gains `Dist`, the built site a server written by hand
serves beside routes of its own: `Dist::open(dir)` reads
`<dir>/index.html` and `<dir>/manifest.json` once, with every check and
error `serve` makes on them; `file(req)` answers a request for a file the
manifest lists, or returns `None` for the program to answer; and
`respond(status, page)` answers with the page put into the template, as
`document` puts it, with `status`. `serve` is built on it, and does what
it did. They are listed in
`docs/superpowers/specs/2026-10-21-phase-4-7-fullstack-blog-design.md` §4
(ADR 0046).

**Amended 2026-12-06 (branch `claude/loving-archimedes-frtf5q-64`,
ADR 0066): `std/regex`**, on both targets, is built and imported, with
`import regex` or `import regex::{Regex}`. In place of
"PCRE-compatible" it takes a documented subset, §20: Perl's syntax as
Rust's `regex` crate reads it, without backreferences, look-around,
atomic groups, possessive quantifiers, recursion, conditionals,
Unicode classes, verbose mode or POSIX classes, each an error that
names it; `\d`, `\w`, `\s`, `\b` and `(?i)` are ASCII; without `m`,
`$` matches only at the end, not before a final newline as PCRE's
does; and matching takes time linear in the text. The name `regex` is
std's, as `dom` and `ui` are.

**Amended 2026-12-10 (branch `claude/loving-archimedes-frtf5q-65a`,
ADR 0067): `std/http`'s client** is built, over plain HTTP: `get`, `post`
and `ClientRequest`, native only, as the server is; an `https` URL is
refused, and HTTPS waits for 6.5b. The index's line for `std/http`,
"HTTP client + server", stays as written. A handler now awaits, `fn(Request)
-> Future<Response>`. §6 has the details.

**Amended 2026-12-13 (branch `claude/loving-archimedes-frtf5q-65b`,
ADR 0068): `std/http`'s client speaks HTTPS.** An `https` URL is sent
over TLS 1.3 or 1.2, by `rustls` in the runtime, the server's
certificate checked against Mozilla's root certificates, which each
program carries; a redirect from `https` to `http` is refused. No
signature changes, and the client stays native only. The 2026-12-10
note's "an `https` URL is refused" stays as written, true until this
one. §6 has the details.

---

## 2. `std/core` — Foundational Types

```nova
module std.core

// === Result === //
pub type Result<T, E> =
  | Ok(T)
  | Err(E)

impl<T, E> Result<T, E> {
    pub fn is_ok(self) -> Bool { match self { Ok(_) => true, Err(_) => false } }
    pub fn is_err(self) -> Bool { !self.is_ok() }
    pub fn map<U>(self, f: fn(T) -> U) -> Result<U, E> { ... }
    pub fn map_err<F>(self, f: fn(E) -> F) -> Result<T, F> { ... }
    pub fn and_then<U>(self, f: fn(T) -> Result<U, E>) -> Result<U, E> { ... }
    pub fn unwrap(self) -> T { ... }   // panics if Err
    pub fn unwrap_or(self, default: T) -> T { ... }
}

// === Option === //
pub type Option<T> =
  | Some(T)
  | None

impl<T> Option<T> {
    pub fn is_some(self) -> Bool { ... }
    pub fn is_none(self) -> Bool { ... }
    pub fn map<U>(self, f: fn(T) -> U) -> Option<U> { ... }
    pub fn unwrap_or(self, default: T) -> T { ... }
    pub fn ok_or<E>(self, err: E) -> Result<T, E> { ... }
}

// === Foundational Traits === //
pub trait Display {
    fn fmt(self) -> String
}

pub trait Debug {
    fn dbg(self) -> String
}

pub trait Eq {
    fn eq(self, other: Self) -> Bool
    fn ne(self, other: Self) -> Bool { !self.eq(other) }
}

pub trait Ord: Eq {
    fn cmp(self, other: Self) -> Ordering
}

pub type Ordering = | Less | Equal | Greater

pub trait Clone { fn clone(self) -> Self }
pub trait Copy: Clone {}      // marker
pub trait Default { fn default() -> Self }

pub trait Hash {
    fn hash<H: Hasher>(self, h: H)
}

pub trait Iterator {
    type Item
    fn next(mut self) -> Option<Self::Item>   // `::`, not `.` — see docs/adr/0006
    // `mut self`, not `self`: the mutable-receiver rule now covers trait
    // methods (ADR 0005 §1's migration path is complete), and `next` is the
    // first such method — it is what forced that gap closed. Load-bearing, not
    // stylistic: with plain `self` on both sides, `VecIter::next`'s body does
    // not compile (`E0060`, cannot assign to a field of immutable self). The
    // consequence for callers is that an iterator must be held in a `mut`
    // binding or arrive as a `mut` parameter.
    //
    // `next` is the ONLY `mut self` method here, and the note above applies to
    // it alone. The six defaults below take plain `self` — see ADR 0007 §2 for
    // why, and for what that gives up.

    // Adapters: lazy, nothing is consumed until a consumer runs.
    fn map<U>(self, f: fn(Self::Item) -> U) -> MapIter<Self, U>
    fn filter(self, keep: fn(Self::Item) -> Bool) -> FilterIter<Self>

    // Consumers: each drives the iterator to exhaustion, or short-circuits.
    fn fold<A>(self, init: A, f: fn(A, Self::Item) -> A) -> A
    fn count(self) -> Int
    fn any(self, p: fn(Self::Item) -> Bool) -> Bool
    fn collect(self) -> Vec<Self::Item>
}

// The adapters `map` and `filter` return, in std/core beside the trait. Each
// carries a bound on its type parameter purely so the field type may name
// `I::Item` — a resolution scope, not a constraint (ADR 0007 §1).
pub record MapIter<I: Iterator, U> { it: I, f: fn(I::Item) -> U }
pub record FilterIter<I: Iterator> { it: I, keep: fn(I::Item) -> Bool }

// === Primitives have inherent impls === //
// Int, Float, Bool, Char, String all impl: Display, Debug, Eq, Clone, Hash
```

**Amended 2026-10-29 (branch `claude/loving-archimedes-frtf5q-50c`):**
`std/core` converts between `Char` and `Int`, and gives a `Float`'s bits
(`docs/superpowers/specs/2026-10-26-phase-5-0-the-language-and-std-a-compiler-needs-design.md`
§5.2, §5.4):

```nova
impl Char { pub fn to_int(self) -> Int }
pub fn char_from_int(n: Int) -> Option<Char>
impl Float { pub fn to_bits(self) -> Int }
```

`to_int` is the scalar value, a register move. `char_from_int` is `None`
below 0, above `0x10FFFF` and for the surrogates `0xD800` to `0xDFFF`; it
checks the range in Nova, then the std-only builtin `int_to_char` makes the
`Char`, a register move with no runtime symbol. `to_bits` is Rust's
`f64::to_bits` read as a signed `Int`, through the std-only builtin
`float_to_bits`: a runtime call natively and a shim entry on WASM, each
giving the bits of the value it is handed, though a NaN made by arithmetic
can differ by backend (`0.0 / 0.0` is `0xFFF8…` under `nova run` and
`0x7FF8…` built `--release`, where LLVM folds it); there is no `from_bits`.
The shim's
`str_to_float` keeps a `-nan`'s sign bit, as Rust's parser does, so
`"-nan".parse_float()` has the same bits on WASM: it reads the NaN from a
one-element `Float64Array` made from the bits `0xFFF8000000000000`, since
V8's optimising tiers turn an expression `-NaN`, or any whose every value
is a NaN, into the positive NaN once the code is hot.

---

## 3. `std/fmt`

```nova
module std.fmt

pub fn print(s: String) { ... }
pub fn println(s: String) { ... }
pub fn eprint(s: String) { ... }
pub fn eprintln(s: String) { ... }

// Format builder for Display impls
pub record Formatter { ... }

// String interpolation desugars to call:
pub fn format(parts: [FormatPart]) -> String { ... }

pub type FormatPart = | Lit(String) | Val(String)
```

**AMENDED 2026-08-19 (branch `std-fmt`): this section's four print functions
and `Formatter` remain unshipped as declared, but position 2 in
`00-MASTER-SPEC.md` §3's build order is now closed rather than skipped a
third time** (see `docs/adr/0014-stdlib-build-order-deviations.md` and
`docs/adr/0015-std-fmt-scope.md`). `std/fmt` shipped as an eleventh
`STD_MODULES` entry (`STD_MODULES` 10 → 11) carrying four methods the code
block above never named: `Int::pad(width)`, `String::pad_left(width)`,
`String::pad_right(width)`, and `Float::fixed(places)`, backed by one new
runtime intrinsic, `float_fixed` (`Builtin::STD_ONLY` 64 → 65). These close
the module's one genuinely missing capability — Nova has no `Float`→`Int`
conversion at all, so fixed-place decimal rendering was inexpressible in the
language, not merely absent from the stdlib — while padding had already been
proven expressible and hand-rolled once, in `std/time`'s now-deleted
`pad2`/`pad3`. The four print functions above (`print`/`println`/`eprint`/
`eprintln`) remain what ADR 0014 already recorded them as: compiler builtins
(`Builtin::Print`/`Println`/`EPrint`/`EPrintln`), untouched by this
increment.

**`format(parts: [FormatPart]) -> String` and `Formatter` are not shipping,
and neither is pending work — both are specifications the compiler has
overtaken, not gaps still to fill.** `FormatPart`'s `Val(String)` arm means
`format`'s parts arrive **already stringified**, so `format` is
concatenation; the compiler already lowers string interpolation to
concatenation directly, and routing it through this Nova function instead
would allocate an array to do the identical work, via a compiler change,
with nothing visible to any user — a pessimization, not a feature.
`Formatter`'s body is elided above and described only as a "Format builder
for Display impls" — there is no specified behaviour there to implement.
`Display` is `fn fmt(self) -> String` (`std/core/lib.nova:220`) and returns
a whole string in one call regardless, so any builder reachable from it is
a longer, slower spelling of interpolation: a `mut self` accumulator (ADR
0005 §1 — ten uses in shipped `std/collections`) is buildable inside `fmt`
without changing `Display`'s shape at all, but each append copies the
string accumulated so far, so it is quadratic where interpolation is a
single compiler lowering. Neither item is deferred: `format` is a
pessimization of work the compiler already does, and `Formatter` has no
specification to implement in the first place.

**Amended 2026-10-01:** interpolation of three or more parts now lowers to
one array of the parts plus one `nova_rt_str_concat_n` call, so "would
allocate an array to do the identical work" no longer separates `format`
from interpolation, and interpolation was pairwise rather than one join when
this was written. The conclusion that `format` adds nothing visible stands.
ADR 0015 carries the same amendment.

**Separately, and not a `std/fmt` deviation:** the `module std.fmt` line
that opens the code block above does not parse, and this is true of every
section in this document — no std module source declares a `module` line at
all, measured across `grep -n "^module " std/*/lib.nova`, now twelve
`lib.nova` files (the eleven `STD_MODULES` entries plus `std/test`, held out
of that array and seeded only under `nova test`), all returning zero hits.
§10's own 2026-08-19 amendment already recorded this same fact at ten
`STD_MODULES` entries plus `std/test` (eleven total); `std/fmt` joining
`STD_MODULES` this increment moves that count to twelve — a shift in the
count, not in the underlying fact, and §10's paragraph is not itself wrong,
only now one behind. A reader checking only this section would otherwise
conclude `std/fmt` alone fails to conform; it does not stand out, and no
section here does.

---

## 4. `std/io`

```nova
module std.io

// AMENDED 2026-08-12 (branch `byte-type`): the `&mut [u8]`/`&[u8]` buffer
// parameters below are buffer-FILLING, which needs references -- `&Int` is
// `E0900`, measured, and Nova does not have them. This is not merely
// unimplemented: the byte-type design spec settles Nova's byte I/O as
// buffer-RETURNING instead, so references are off this roadmap permanently
// (docs/superpowers/specs/2026-08-12-byte-type-design.md §1, §6 -- nothing
// in the remaining increments needs them). `Bytes` (one GC leaf object, a
// `{len, ptr}` header followed inline by its bytes, `std/bytes`) is the
// concrete buffer type: `std/fs`'s `read`/`write` below in §5 already ship
// against it -- `Result<Bytes, IoError>` and `content: Bytes`, not the
// `[u8]` shown there -- and `open`/`File`/these two traits do too, now that
// all three are built (2026-08-14, both amendments below). See
// docs/adr/0011-io-error-kinds.md for the §5 deviation this left, since
// closed.
//
// AMENDED 2026-08-14 (branch `read-write-stdio`): neither trait below
// compiles exactly as declared, and neither do `stdin`/`stdout`/`stderr`'s
// return types further down. `async fn` in a trait *declaration* is
// `E0900`, measured directly, so `Read` and `Write` ship instead as
// `fn ... -> Future<T>`: calling an `async fn` without `.await` produces its
// `Future` without running it, so a plain, non-`async` `fn` can still
// return one, unawaited. Separately, `impl Trait` in return position does
// not parse at all (`P0001`), so `stdin`/`stdout`/`stderr` return the
// concrete, fieldless records `Stdin`/`Stdout`/`Stderr` instead of `impl
// Read`/`impl Write` -- each has a plain, lowercase-named `fn` constructor,
// not the trait-typed return shown below. See `std/io/lib.nova` for the
// shipped signatures and docs/adr/0011-io-error-kinds.md decision 2 for the
// deviation this narrowed at the time, to `open`/`File` only -- closed since,
// by the amendment §5 below records.
//
// AMENDED 2026-08-14 (branch `file-open-openoptions`): two clauses the note
// above left unstated, both true of what it shipped. First, `Write::write`'s
// `-> Result<Int, IoError>` implies a count without ever saying a *short*
// write is legal -- it is: `write` is plain `write`, not `write_all`, so a
// caller that needs every byte of `buf` sent must loop on the returned count
// itself (stated on the Nova side by `std/io/lib.nova`'s own doc comment on
// `Write::write`). Second, `nova_rt_io_stdin_read` allocates its caller's
// `max` eagerly, before any read happens, so a generous *ceiling* is charged
// in full even when the real read returns far fewer bytes or fails outright
// -- `read(max)` expresses an upper bound, not a request for exactly that
// many bytes, and paying for the bound up front was not stated anywhere a
// caller would read it before this note. `crates/nova-runtime/src/file.rs`'s
// `nova_rt_file_read` repeats the identical eager-allocation shape for
// `File::read` below, once `File` existed to have one.
//
// AMENDED 2026-08-16 (branch `io-poller-std-net`): after this increment,
// **`std/fs` suspends nowhere and `std/net` suspends everywhere** -- two
// different wrapper shapes are both live in this stdlib at once, and a
// reader who has only met one of them should know the other exists.
// `std/fs`'s `async fn`s (§5) call a plain, status-returning intrinsic with
// no `.await` inside them at all, so the underlying operation always runs to
// completion inside the first poll -- not merely because no poller existed
// yet, but because a regular file is not readiness-pollable on any of this
// project's three CI platforms the way a socket is; that is what a
// completion-based interface (IOCP, `io_uring`) exists for, and building one
// is a subsystem of its own, out of scope here (`docs/adr/0013-io-poller.md`).
// `std/net`'s wrappers (§16) instead call a *future-constructing* intrinsic
// and `.await` it -- `crates/nova-runtime/src/net.rs`'s `connect`, `read`,
// `write` and `read_timeout` are Rust-built futures with their own poll
// function, parked through the executor's new third wake source (socket
// readiness, `crates/nova-runtime/src/poll.rs`) exactly as `sleep` parks on
// a deadline -- so every one of them can genuinely suspend the calling task
// and let a sibling run, which `tests/runtime/net_interleave.nova` pins end
// to end. This is an honest consequence of files not being
// readiness-pollable, not an inconsistency to reconcile. Separately,
// `TimedOut` and `ConnectionRefused` below -- both already listed since the
// 2026-08-11 amendment, with no producer -- gain their first ones in
// `std/net`'s `connect` and `read_timeout`; see
// `crates/nova-runtime/src/fs.rs`'s own pinned-kinds comment for exactly
// which fixture pins which of the eight.
pub trait Read {
    async fn read(self, buf: &mut [u8]) -> Result<Int, IoError>
    async fn read_to_end(self, buf: &mut [u8]) -> Result<Int, IoError> { /* default */ }
}

pub trait Write {
    async fn write(self, buf: &[u8]) -> Result<Int, IoError>
    async fn flush(self) -> Result<(), IoError>
}

pub record IoError {
    pub kind: IoErrorKind
    pub message: String
}

// AMENDED 2026-08-11 (branch `std-fs-strings`): `AlreadyExists` and
// `InvalidData` added to the list below, which originally had six variants
// and was network-flavoured; on a filesystem, a `create_dir` on an existing
// path and a non-UTF-8 `read_to_string` would both otherwise collapse into
// `Other`, forcing user code to string-match the platform-specific `message`
// to tell them apart. See docs/adr/0011-io-error-kinds.md.
pub type IoErrorKind =
    | NotFound
    | PermissionDenied
    | AlreadyExists
    | InvalidData
    | Interrupted
    | TimedOut
    | ConnectionRefused
    | Other

pub fn stdin() -> impl Read
pub fn stdout() -> impl Write
pub fn stderr() -> impl Write
```

---

## 5. `std/fs`

```nova
module std.fs

pub async fn read(path: String) -> Result<[u8], IoError>
pub async fn read_to_string(path: String) -> Result<String, IoError>
pub async fn write(path: String, content: [u8]) -> Result<(), IoError>
pub async fn write_string(path: String, content: String) -> Result<(), IoError>
pub async fn exists(path: String) -> Bool
pub async fn create_dir(path: String) -> Result<(), IoError>
pub async fn create_dir_all(path: String) -> Result<(), IoError>
pub async fn remove_file(path: String) -> Result<(), IoError>
pub async fn remove_dir_all(path: String) -> Result<(), IoError>
pub async fn read_dir(path: String) -> Result<[DirEntry], IoError>

pub record DirEntry {
    pub name: String
    pub path: String
    pub is_file: Bool
    pub is_dir: Bool
}

// AMENDED 2026-08-14, reworded 2026-08-15 (branch `file-open-openoptions`):
// `OpenOptions` is `open`'s parameter type below and has been since this
// section first named it, but this document never declared it as a type
// until now. Declared here with no `pub` on any field -- Nova has no field
// privacy at all (`File` below is the identical case), so marking a field
// `pub` or not changes nothing about who can read or construct one; the
// declaration below simply doesn't. (The 2026-08-15 reword replaced a
// clause that grounded the missing `pub` in `std/fs/lib.nova`'s current
// bytes with the language rule stated above. The declaration below was not
// touched by that reword, but it is not from 2026-08-14 either: it was
// added on 2026-08-15 (`509834e`), the 2026-08-14 amendment above having
// named the type without ever declaring it.)
pub record OpenOptions {
    read: Bool
    write: Bool
    append: Bool
    truncate: Bool
    create: Bool
    create_new: Bool
}

// AMENDED 2026-08-15 (branch `file-open-openoptions`): the two `impl`
// blocks below are added to the declared surface. The prose further down
// has named `impl Default` and the three constructors as part of what
// `std/fs` ships since this section's 2026-08-14 note, but the fence
// showed only the record -- so the section described a surface it did not
// declare. Bodies are elided (`{ ... }`) in this section's own style, the
// way `File`'s trait impls below are. This closes a gap between the prose
// and the fence, not a gap in what the language allows: Nova has no field
// privacy, so a record literal could always build an `OpenOptions`.
impl Default for OpenOptions { ... }

impl OpenOptions {
    pub fn reading() -> OpenOptions { ... }
    pub fn writing() -> OpenOptions { ... }
    pub fn appending() -> OpenOptions { ... }
}

// `impl Default` sets every flag false; that value alone is not a legal
// `open` argument (`std::fs::OpenOptions` requires at least one of
// read/write/append), so it exists as a base for field assignment, not for
// direct use. Three named constructors cover the common cases instead:
// `reading()`, `writing()` (write + create + truncate) and `appending()`
// (append + create). There is no chainable builder: a receiver-mutating
// method cannot be called on a temporary (`E0060`, measured), so
// `OpenOptions::reading().with_write()` does not compile in this language --
// an exotic combination starts from `OpenOptions::default()` and assigns
// fields on a `let mut` binding instead.
//
// `File` below is written `{ /* opaque */ }` because nothing outside
// `std/fs` should rely on its shape, but it is not opaque to the language
// itself: it ships as `File { fd: Int }`, an `Int` key into a runtime-owned
// table of open OS handles (`crates/nova-runtime/src/file.rs`), not an OS
// file descriptor number. Nova has no destructors. The code block below
// shows no `close` at all -- it is inherent (`pub async fn close(self) ->
// Result<(), IoError>`), not a method of `Read` or `Write`, so it does not
// appear in either `impl` -- and it is the only release mechanism: a `File`
// that is never closed leaks its descriptor for the life of the process, on
// every platform, deliberately (docs/adr/0012-file-descriptor-lifecycle.md).
// `close` is idempotent, and any other operation on a closed, stale, or forged
// handle (Nova has no field privacy, so `File { fd: 9999 }`, naming no file
// this module ever opened, is ordinary, legal code) is an ordinary
// `IoError { kind: Other }`, never a panic: absence from the handle table is
// what closedness *is*, so a closed, a stale, and a forged handle all get
// identical treatment. See docs/adr/0011-io-error-kinds.md decision 2, whose
// deviation `open`/`File` were the last item of, now closed.
pub async fn open(path: String, options: OpenOptions) -> Result<File, IoError>

pub record File { /* opaque */ }
impl Read for File { ... }
impl Write for File { ... }
```

**Amended 2026-10-21 (branch `claude/loving-archimedes-frtf5q-47`):**
`pub async fn rename(from: String, to: String) -> Result<(), IoError>`
exists, an `async fn` that never suspends, like its neighbours, over a
`fs_rename` builtin and Rust's `std::fs::rename`. It renames the file
`from` to `to`, replacing the file at `to` when there is one, on Windows as
on Unix, where the replacement is atomic: a file written whole beside its
target, then renamed over it, leaves the old file or the new one at `to`,
never half of one, if the program stops or its process dies in between.
Nothing flushes the new file to disk before the rename, and `std/fs` has
no call that would, so after a power loss or a crash of the system, a file
system that does not flush before a rename can leave the file at `to`
empty. Nothing at `from`, or no directory to hold `to`, is `NotFound`
(`docs/superpowers/specs/2026-10-21-phase-4-7-fullstack-blog-design.md`
§5; ADR 0046).

---

## 6. `std/http` (server + client)

**AMENDED 2026-09-01 (branch `std-http-parsing`): the code block below is
written in a Nova that does not exist, and v1 ships a narrower surface than
this section specifies.** `[u8]` is `E0001: cannot find type u8` — the byte
type is `Bytes` — and `pub type Handler = async fn(Request) -> Response` is
`P0001: expected type (in type alias), found async`, so neither the
`Request`/`Response` records nor the `Server`/`Handler` machinery below can
parse as written. What shipped instead, over `std/net` and one runtime
intrinsic (`docs/adr/0019-offset-table-intrinsic-boundary.md`), is the server
half with no router: `Method`, `Request`, `Response`, `Limits`, `HttpError`,
`read_request`, `write_response`, and `parse_offsets`. Not in v1: the client
(`get`, `post`, `Response::json`), the router (`Server`, `Handler`,
`Middleware`, path params), HTTPS, HTTP/2, chunked transfer-encoding, and
request pipelining. Keep-alive *is* in v1 — the caller loops
`read_request`/`write_response` over one connection. Header names are
lower-cased on insert; the original casing is not preserved.
`Content-Length` is the only body framing the parser understands. `Method`
gains an `Unknown(String)` arm this section does not have, carrying the raw
method token, and it is named `Unknown` rather than this section's `Other`
because `std/io` already exports an `Other` variant and every `STD_MODULES`
entry is glob-imported into every other module.

This section's own design assumed away something this tree now
demonstrates: **function types and closures both compile and run, capture
included** — `fn(Int) -> Int` as a parameter type, called, and a closure
over an enclosing binding, both verified against the compiler before v1
relied on either. That is what makes a future router possible without a
compiler change, provided its handlers stay synchronous; the async handler
type above is still `P0001`, and this amendment claims nothing more than
that one blocker is gone.

**Recorded 2026-10-04 (branch `examples-03-04-inventory`): the proviso
"provided its handlers stay synchronous" is narrower than what runs.** An async
handler held in a `fn(Request) -> Future<Response>` field, called and awaited at
dispatch, ran on this Windows host with no compiler change, though not served
over HTTP. The `async fn` type alias above and async
closures (`async |..|`) still do not exist. See
`docs/superpowers/specs/2026-10-04-examples-03-04-inventory.md` §3.1.

**Recorded 2026-10-04 (branch `examples-03-http-server`): the router ships,
narrower than the code block below.** `std/http` now has `Server` with
`new()`, `get(path, handler)`, `dispatch(req)` and `listen(addr)`, and
`Response::json(v: JsonValue)`, all written in Nova.
- `get` returns `Server`, not `Self`: `Self` as a type in an impl block is
  `E0001`. Handlers are typed `fn(Request) -> Response` inline, because the
  `Handler` alias below is still `P0001`, so a handler is synchronous.
- `listen` shuts down gracefully on the first SIGTERM or SIGINT (Ctrl+Break or
  Ctrl+C on Windows). It stops accepting within 100 ms and returns `Ok(())` as
  soon as accepting stops; each open connection then finishes the request it
  has started, within a 10 s deadline that also bounds the response's write.
  After the stop, a connection answers a pipelined request only if it has
  already arrived whole, then closes. A second signal ends the process. The first `listen` installs the signal
  handler, through the `STD_ONLY` builtin `shutdown_requested`, and it stays
  installed; see `docs/adr/0022-process-shutdown-signals.md`.
- `Server` answers pipelined requests in order. `read_request` still does not,
  so the "request pipelining" under "Not in v1" above now describes
  `read_request` only.
- `Response::json` is a constructor: status 200, `content-type:
  application/json`, `content-length`. It takes the name this section's client
  half gives a decoder, `json<T: FromJson>(self)`; one type cannot have both,
  and the client still does not ship.
- Not shipped: `post`, `put`, `delete`, `route`, `use_middleware`, path params,
  the `Handler` and `Middleware` aliases, and the client.

See `docs/superpowers/specs/2026-10-04-examples-03-http-server-design.md`.

**Amended 2026-10-19 (branch `claude/loving-archimedes-frtf5q-46`):**
`Server` gains two methods. `fallback(handler)` returns a copy of the
server whose `handler` answers each `GET` no route matches, in place of
`Response::not_found()`; any other method still gets `not_found`, and a
second `fallback` replaces the first. `listen_on(listener)` serves a
`TcpListener` the program has already bound, such as one on port 0 whose
`local_port` it prints first, with `listen`'s connections, limits and stop
on SIGTERM or SIGINT; `listen(addr)` is now `bind`, then `listen_on`, and
behaves as before. `ui::ssr`'s `serve` is built on both. `post`, cookies
and path parameters are still not shipped
(`docs/superpowers/specs/2026-10-19-phase-4-6-ssr-hydration-and-ssg-design.md`
§8.3; ADR 0045).

**Amended 2026-10-21 (branch `claude/loving-archimedes-frtf5q-47`):**
`Server` routes by method: `get`, `post`, `put` and `delete`, each
`(pattern, handler)`, and `route(method, pattern, handler)`, each returning
a copy of the server with one more route. A pattern's pieces are literal, or
`:name`, which matches any one piece; a request's path, its target before
any `?`, is split at `/`, its empty pieces dropped and each percent-decoded,
as `std/ui/router` reads a location, so `/posts/:id` matches `/posts/7`,
`/posts/7/` and `/posts/7?x=1`. `get` takes a pattern too, and the query no
longer takes part. `dispatch` tries the routes in the order they were added:
the first whose method and pattern match answers, and its handler finds what
the pattern took in `req.params`, a new field of `Request`, whose
`get("id")` returns an `Option`; otherwise, when a route's pattern matches
with another method, `405 Method Not Allowed`, with an `allow` header naming
those routes' methods and the body `method not allowed`; otherwise a `GET`
goes to the `fallback`, whose request has no `params`; otherwise `404`.
`HEAD` is a method like any other. `Request::query()` and `form()` decode a
query and a form's body as `application/x-www-form-urlencoded`, the last of
two names winning, `form` only for that `content-type`; `cookies()` reads
the `cookie` header, the first of two names winning. `Response` gains
`cookies`, which `with_cookie(c)` adds to and `to_bytes` writes, one
`set-cookie` line each, after the other headers. `Cookie::new(name, value)`
has `Path=/`, `HttpOnly` and `SameSite=Lax`, and `Cookie::expired(name)`
`Max-Age=0`; a cookie whose name is not a token, or whose value, path or
`same_site` holds what a cookie cannot carry, is left out.
`Response::html(status, s)` is `text`'s twin for HTML, and
`Response::redirect(location)` is `303 See Other`. The reason phrases gain
301, 302, 303, 401 and 403. A `Request` or `Response` literal must name the
new field. A handler is still synchronous, `fn(Request) -> Response`;
`use_middleware`, the `Handler` and `Middleware` aliases, and the client are
still not shipped
(`docs/superpowers/specs/2026-10-21-phase-4-7-fullstack-blog-design.md` §3;
ADR 0046).

**Amended 2026-12-10 (branch `claude/loving-archimedes-frtf5q-65a`, ADR
0067): the client over plain HTTP, and handlers that await.** A handler is
`fn(Request) -> Future<Response>`, and `Server` awaits it under the
request's one deadline; the client, `get`, `post` and `ClientRequest`,
sends a request over plain HTTP and returns the server's own `Response`.
Both are written in Nova in `std/http/lib.nova`, over `std/net` and two
runtime functions, `http_parse_response` and `net_connect_timeout`, and
are native only: on WASM `get` is E0092, as `Server` is
(`docs/superpowers/specs/2026-12-08-phase-6-5a-the-http-client-and-handlers-that-await-design.md`;
ADR 0067). The 2026-10-21 amendment's "A handler is still synchronous"
stays as it was written, true until this one.

```nova
// A router: each handler is an `async fn` from a `Request` to a `Response`, or a closure that calls one.
pub record Server { /* private: the routes, the fallback */ }
impl Server {
    // A server with no routes and no fallback.
    pub fn new() -> Server
    // A copy of this server with one more route: `GET` requests whose path matches `pattern` go to `handler`.
    pub fn get(self, pattern: String, handler: fn(Request) -> Future<Response>) -> Server
    // The same, for `POST`.
    pub fn post(self, pattern: String, handler: fn(Request) -> Future<Response>) -> Server
    // The same, for `PUT`.
    pub fn put(self, pattern: String, handler: fn(Request) -> Future<Response>) -> Server
    // The same, for `DELETE`.
    pub fn delete(self, pattern: String, handler: fn(Request) -> Future<Response>) -> Server
    // The same, for `method`.
    pub fn route(self, method: Method, pattern: String, handler: fn(Request) -> Future<Response>) -> Server
    // A copy of this server whose `handler` answers each `GET` request no route matches.
    pub fn fallback(self, handler: fn(Request) -> Future<Response>) -> Server
    // The response to `req`, from the handler that answers it, once that handler has finished.
    pub async fn dispatch(self, req: Request) -> Response
    // Serves HTTP on `addr` until the process is asked to stop, as before.
    pub async fn listen(self, addr: String) -> Result<(), IoError>
    // Serves HTTP on a listener already bound, as before.
    pub async fn listen_on(self, l: TcpListener) -> Result<(), IoError>
}

// Sends a `GET` request to `url` and returns the response, after any redirects.
pub async fn get(url: String) -> Result<Response, HttpError>
// Sends a `POST` request to `url` carrying `body`, sent as `content_type`, and returns the response, after any redirects.
pub async fn post(url: String, content_type: String, body: Bytes) -> Result<Response, HttpError>

// A request for the client to send: a method, a URL, headers and a body, and the limits it is sent within.
pub record ClientRequest { /* private: the method, the URL, the headers, the body, the deadline, the two limits */ }
impl ClientRequest {
    // A request for `method` to `url`, with no headers or body of its own, under the default limits.
    pub fn new(method: Method, url: String) -> ClientRequest
    // A copy of this request that sends the header `name` with `value`, in place of any value it gave that name before.
    pub fn header(self, name: String, value: String) -> ClientRequest
    // A copy of this request that sends `body`.
    pub fn body(self, body: Bytes) -> ClientRequest
    // A copy of this request that gives up once `ms` milliseconds have passed, from the start of `send` to the end of the response.
    pub fn timeout_ms(self, ms: Int) -> ClientRequest
    // A copy of this request that refuses a response whose body is longer than `n` bytes.
    pub fn max_body_bytes(self, n: Int) -> ClientRequest
    // A copy of this request that follows at most `n` redirects.
    pub fn max_redirects(self, n: Int) -> ClientRequest
    // Sends the request and returns the response, after any redirects.
    pub async fn send(self) -> Result<Response, HttpError>
}

impl Response {
    // The body parsed as JSON.
    pub fn json_body(self) -> Result<JsonValue, JsonError>
}

// Why reading or parsing a request failed, or why a request the client sent got no response it could read.
pub type HttpErrorKind =
    | HeadTooLarge | TooManyHeaders | BadRequestLine | BadHeader | BadNewline
    | IncompleteHeadFields | SliceOutOfBuffer | InvalidUtf8 | BodyTooLarge | Transport
    // The client's seven, appended after `Transport`.
    | InvalidUrl | Resolve | Connect | Timeout | Tls | TooManyRedirects | BadResponse
```

- **Handlers.** A handler is `fn(Request) -> Future<Response>`, the type a
  named `async fn` from a `Request` to a `Response` has: such an `async fn`,
  passed by its name, as in `.get("/", home)`, or, where it needs values
  from around it, a closure that calls one, as in `|req: Request|
  page(store, req)`. A closure's own body cannot await (`.await` in one is
  E0086), so a handler that awaits in its own body is a named `async fn`.
  `dispatch` is an `async fn`: it awaits the handler that answers, and its
  caller awaits it. The server awaits `dispatch` and the response's write
  as one future under the request's one deadline, 10 seconds from when it
  takes the request up, so the deadline covers every await of the handler:
  past it the connection closes without a response, and the handler is
  never resumed. A handler runs in turns: at each `.await` in it, the
  handlers of other connections run, so what they share, such as a store
  or a session table, can change between two lines of one handler. **A
  handler written as `fn(Request) -> Response` no longer compiles,** which
  `docs/stability.md`'s "Before 1.0.0" allows, this amendment's spec and
  ADR 0067 standing in for the RFC:

  > A handler is now `fn(Request) -> Future<Response>`: write it as an
  > `async fn` that takes a `Request` and returns a `Response`, and pass
  > its name, as in `.get("/", home)`; where it needs values from around
  > it, pass a closure that calls one, as in `|req: Request| page(store,
  > req)`. A closure that returns a `Response` itself, such as `|_|
  > Response::text(200, "hi")`, is now E0010. `dispatch` is awaited:
  > `app.dispatch(req).await`.

  The E0010 reads "argument has type `fn(Request) -> Response` but
  `fn(Request) -> Future<Response>` was expected".
- **The client.** `get(url)` is `ClientRequest::new(Get, url).send()`, and
  `post(url, content_type, body)` is `ClientRequest::new(Post,
  url).header("content-type", content_type).body(body).send()`.
  `ClientRequest`'s fields are private: it is built by `new`, and each of
  `header`, `body`, `timeout_ms`, `max_body_bytes` and `max_redirects`
  returns a copy and leaves the request it is called on as it was, so calls
  chain, and a redirect never changes the caller's request. `send` runs the
  exchange in a task of its own and waits for it, other tasks running
  meanwhile; abandoning the call, as a `timeout` around it or a server's
  request deadline does, leaves that task to finish within the request's
  own deadline and close its connection. A `main` that returns waits for
  that task, up to that deadline, before the program ends; `exit` ends the
  program at once. A response of any status is `Ok`, a `404` or a `500`
  among them; an `Err` is a request that got no response the client could
  read.
- **The `Response` the client returns** is the server's own record. Its
  header names are lower-cased, each value without the spaces and tabs
  around it; a name sent more than once has its values joined with `", "`
  in the order they came, except `set-cookie`, of which the last is kept;
  `connection`, `keep-alive` and `transfer-encoding` are removed; and
  `content-length` is set to the body's length, except in the answer to a
  `HEAD` and in a `304`, where it is kept as sent. Its `body` is decoded
  from its framing, and is empty in the answer to a `HEAD`, a `204` and a
  `304`. Its `cookies` are empty: `set-cookie` is not parsed. Which URL
  answered, after redirects, is not recorded.
- **`json_body()`** is `parse` of the body read as UTF-8; a body that is
  not UTF-8 is a `JsonError` whose `msg` is `the body is not valid UTF-8`,
  at 0. It does not look at `content-type`.
- **The request on the wire:** the request line, the method as written and
  the URL's target, then `host` from the URL's host and port, `user-agent:
  nova`, `connection: close`, and `content-length` for a body, and as `0`
  for a `POST` without one; then the request's own headers, each name
  lower-cased, a second `header` call with a name replacing the first; a
  blank line; and the body. A request's own `host` or `user-agent` is sent
  in place of the client's; its own `content-length` and `connection` are
  not sent. A method that is not an HTTP token is `BadRequestLine`; a
  header name that is not a token, or a value holding a carriage return
  or a line feed, is `BadHeader`, naming the header.
- **URLs:** `http://` or `https://`, the scheme in either case, then a
  host, an optional port from 1 to 65535, and an optional path and query.
  A host is made of ASCII letters, digits, `-` and `.`, or is an IPv6
  address in brackets: what is in brackets must hold a `:`, or the URL is
  refused (`the host is not a name or an address`), and is checked as an
  address only when it is connected to (`Connect`, `invalid socket
  address`). The target the request line carries is the path, `/` when it
  is empty, then the query as written; a fragment, after `#`, is dropped.
  Every character must be visible ASCII, `!` to `~`: the client encodes
  nothing, so a space or a character outside ASCII is refused, and so is
  user information, `name:password@`, before the host. An `https` URL is
  refused with `Tls`, `https is not supported yet`.
- **Framing,** in this order: the answer to a `HEAD`, a `204` and a `304`
  has no body, whatever its headers say. With `transfer-encoding`, a last
  coding of `chunked`, in any case, is chunked, and any other is read to
  the connection's close; `content-length` is then ignored. Otherwise
  `content-length`, digits only and at most 18 of them, gives exactly how
  many bytes are read, and bytes after them are left unread; a second
  `content-length` is `BadResponse`. Otherwise the body is read to the
  close. A chunk-size line is 1 to 15 hex digits, then any `;` extensions,
  which are dropped; its line, and every line of a chunked body, may end
  with a line feed alone; the trailers after the last chunk are read to an
  empty line, dropped, and count, with their line ends, against the head's
  65,536 bytes. Interim `1xx` heads, such as `100 Continue` and `103 Early
  Hints`, are skipped, and a `101` is `BadResponse`, as is a status under
  100, `the response's head is malformed`. The head is parsed from at most
  the first 65,536 bytes read, so body bytes read with it never count
  against it. A body arrives in pieces, joined once, pairwise, so its
  bytes are copied about `log2` of the number of pieces times, not once a
  piece.
- **Redirects:** a `301`, `302`, `303`, `307` or `308` with a `location`
  is followed, up to `max_redirects`, 10 by default; past them,
  `TooManyRedirects`, `more than <n> redirects`. With `max_redirects(0)`,
  or a negative `n`, none is followed, and a redirect is returned as any
  response is; another `3xx`, or one of these without `location`, is
  returned as it is. A redirect's body is not read, and its connection is
  closed. After a `303`, and after a `301` or `302` answering a `POST`,
  the request goes on as a `GET` (a `HEAD` stays a `HEAD`) without its
  body, `content-type` and `content-length`; otherwise, and always after a
  `307` or `308`, with its method and body. The location is resolved
  against the URL that answered, as RFC 3986 §5.2 resolves a reference: an
  absolute URL, its scheme in either case; `//` and an authority; a path; a
  query; anything else a relative path, merged with the current path up to
  its last `/`; then the path's `.` and `..` segments removed, in every
  form, and the fragment dropped. A location in another scheme, or one the
  URL rules refuse, is `BadResponse`, `a redirect's location cannot be
  followed`, and an `https` one is `Tls`. Once a redirect has led to
  another host or port, the request's own `authorization`, `cookie` and
  `host` are not sent again, on that hop or any later one; its other
  headers are.
- **The deadline and the limits.** One deadline per `send`, `timeout_ms`,
  from `send`'s start over every hop: the connect, which closes its socket
  in progress when the deadline passes, and every read each get what is
  left of it. Past it, `send` returns `Timeout`, `the request took longer
  than <ms> ms`, never before the time given; a `timeout_ms` below 1 is
  `Timeout`, its message giving one below 0 as 0. A response's head may be
  at most 65,536 bytes with at most 100 headers, the runtime's walls,
  which no setting changes (`HeadTooLarge`, `TooManyHeaders`); its body at
  most `max_body_bytes`, 10,485,760 bytes (10 MiB) by default, under every
  framing (`BodyTooLarge`), a `content-length` over it refused before the
  body is read; a negative `n` is taken as 0. One connection per request,
  with `connection: close`.
- **Errors.** `HttpErrorKind` gains seven kinds after `Transport`, and
  `HttpError`'s `message` says what failed; none holds more of the URL
  than its host and port:

  | Kind | When | Message |
  |---|---|---|
  | `InvalidUrl` | a URL the client cannot read | `invalid URL: ` and `the scheme is not http or https`, `no host`, `the host is not a name or an address`, `user information is not supported`, `the port is not a number from 1 to 65535` or `a character that is not visible ASCII` |
  | `Resolve` | the URL's host could not be looked up | the runtime's, `cannot look up <host>: ` and why |
  | `Connect` | no address took the connection, whatever each address's error | `cannot connect to <host>:<port>: ` and the last address's message |
  | `Timeout` | the deadline passed | `the request took longer than <ms> ms` |
  | `Tls` | an `https` URL or redirect, in 6.5a | `https is not supported yet` |
  | `TooManyRedirects` | more than `max_redirects` | `more than <n> redirects` |
  | `BadResponse` | a response the client cannot read | `the response's head is malformed`, `101 Switching Protocols was not asked for`, `content-length is not a whole number written in digits`, `duplicate Content-Length header`, `malformed chunked body`, `a redirect's location cannot be followed` |

  Reused for the client: `BadRequestLine`, `the method is not an HTTP
  token`; `BadHeader`, `the header name <n> is not an HTTP token` and `the
  header <n> holds a carriage return, a line feed or a NUL`;
  `HeadTooLarge`, `the response's head is longer than 65536 bytes` and
  `the response's trailers are longer than 65536 bytes`;
  `TooManyHeaders`, `the response has more than 100 headers`;
  `InvalidUtf8`, `header value is not valid UTF-8`; `BodyTooLarge`, `the
  response's body is longer than <n> bytes`; and `Transport`, `connection
  closed mid-head` and `connection closed mid-body`. The deadline's kind
  is `Timeout`, not `TimedOut`, which is `std/io`'s `IoErrorKind`'s in
  every module, `std/http` included: a bare `TimedOut` in a `match` on an
  `HttpError`'s kind is E0001, a compile error rather than a wrong match.
  A program that matches `HttpErrorKind` exhaustively needs the seven new
  arms, or `_`.
- **Name lookups.** A host name is looked up on a thread of the runtime's
  while other tasks run, and each address it gives is tried in turn, until
  one takes the connection; a numeric address is connected with no lookup.
  This is so for the client's connect, `net_connect_timeout`, and for
  `std/net`'s `connect`, which runs the same states with no deadline, its
  Nova code and signature unchanged (§16): it now looks a name up without
  stopping other tasks and tries every address, and reports a failed
  lookup as `NotFound`, where it was `Other`. A lookup still running at the
  deadline is abandoned, and the connect is `TimedOut`, `timed out looking
  up <host>`. `bind` is unchanged.
- **Not yet.** HTTPS waits for 6.5b. Not in 6.5a: keep-alive and
  connection pools, HTTP/2, and a `Client` with settings; proxies from the
  environment, internationalised host names, a deadline per address or
  "happy eyeballs", and `bind` off the executor's thread; `set-cookie`
  parsed into `cookies`, a cookie jar, `content-encoding` such as gzip,
  streaming bodies, and chunked requests, from the client or to the
  server; a public `Url` type, a typed JSON decoder, a `ready` helper, and
  UDP.

**Amended 2026-12-13 (branch `claude/loving-archimedes-frtf5q-65b`, ADR
0068): HTTPS for the client.** `get`, `post` and `ClientRequest`'s `send`
send an `https` URL over TLS. No signature changes, so this amendment has
no code block of its own: the 2026-12-10 amendment's stands for the API.
The TLS is `rustls`'s, on `ring`, in the runtime, behind one runtime
function, `net_tls_handshake`, which only std calls, and the client stays
native only
(`docs/superpowers/specs/2026-12-11-phase-6-5b-https-for-the-http-client-design.md`;
ADR 0068). The 2026-12-10 amendment's "An `https` URL is refused with
`Tls`", its `Tls` row, "an `https` one is `Tls`" among its redirects and
its "**Not yet.** HTTPS waits for 6.5b" stay as they were written, true
until this one.

- **HTTPS.** After the connect, the client runs a TLS handshake within
  what is left of the request's one deadline, then writes the request and
  reads the response over TLS by the 2026-12-10 amendment's rules: the
  same framing, redirects and limits. TLS 1.3 and 1.2; ALPN `http/1.1`;
  the host sent as SNI when it is a name, and none sent for an address;
  the server's certificate checked for the URL's host against Mozilla's
  root certificates, from `webpki-roots` 1.0.12, which each program
  carries from the `nova` that built it, so they are as new as that
  `nova`. No system store is read, no revocation is checked, and no
  client certificate is sent. A later handshake in the same run may
  resume an earlier one's session, kept in memory. Closing the
  connection makes one attempt to send TLS `close_notify` and never
  waits. Without a port, an `https` URL's port is 443. The roots are data
  under CDLA-Permissive-2.0, whose text, `LICENSE-CDLA-PERMISSIVE-2.0`,
  is in `nova`'s release archive.
- **The end of a body.** A TLS connection that ends without the server's
  `close_notify` may have been cut short. So a body read to the
  connection's close is `Transport`, `the connection closed without TLS
  close_notify`, unless `close_notify` came first; a body framed by
  `content-length`, or chunked, is read to its last byte and accepted,
  whether or not `close_notify` follows; and a connection that ends
  before such a body is whole is `Transport`, with those words when no
  `close_notify` came, and with `connection closed mid-head` or
  `connection closed mid-body` when it did.
- **Redirects.** From `http` to `https` is followed, as to another
  origin: the request's own `authorization`, `cookie` and `host` are not
  sent on that hop or any later one. From `https` to `https` is followed.
  From `https` to `http` is refused with `Tls`, `a redirect from https to
  http is refused`, before anything is connected.
- **Errors.** No kind is new. `Tls` is a failed TLS handshake or a
  refused redirect from `https` to `http`; `Transport` gains two
  messages:

  | Failure | Kind | Message |
  |---|---|---|
  | the server's certificate refused, or another TLS failure in the handshake | `Tls` | `TLS with <host>:<port> failed: ` and `rustls`'s words, such as `invalid peer certificate: UnknownIssuer` |
  | the connection ends during the handshake | `Tls` | `TLS with <host>:<port> failed: the connection closed during the TLS handshake` |
  | the socket fails during the handshake | `Tls` | `TLS with <host>:<port> failed: ` and the system's message |
  | a host `rustls` does not take as a name | `Tls` | `TLS with <host>:<port> failed: invalid dns name` |
  | a redirect from `https` to `http` | `Tls` | `a redirect from https to http is refused` |
  | the deadline, in the handshake as anywhere | `Timeout` | `the request took longer than <ms> ms` |
  | a TLS failure after the handshake, on a read or a write | `Transport` | `TLS failed: ` and `rustls`'s words |
  | the end without `close_notify` where it could cut a body short | `Transport` | `the connection closed without TLS close_notify` |

  `<host>:<port>` is the connect's, an IPv6 host in brackets, so no
  message holds more of the URL than its host and port. `rustls`'s words
  are those of the version the runtime pins, 0.23.45, and some carry the
  time of the check, such as an expired certificate's.
- **Not yet.** The 2026-12-10 amendment's list stands, HTTPS aside; and,
  for TLS: client certificates, roots a program chooses, the system's
  store or verifier, revocation, certificate pinning, and any way to skip
  verification; ALPN `h2`, and TLS versions or suites a program sets; a
  TLS server, `Server` over HTTPS, TLS streams in `std/net`, and TLS on
  WASM, where `std/dom`'s `fetch` serves; `HTTPS_PROXY` and `CONNECT`;
  early data (0-RTT), Encrypted Client Hello, a key log and post-quantum
  key exchange; and FIPS.

```nova
module std.http

// === Client === //
pub async fn get(url: String) -> Result<Response, HttpError>
pub async fn post(url: String, body: [u8]) -> Result<Response, HttpError>

pub record Request {
    pub method: Method
    pub url: String
    pub headers: Headers
    pub body: [u8]
}

pub record Response {
    pub status: Int
    pub headers: Headers
    pub body: [u8]
}

impl Response {
    pub fn json<T: FromJson>(self) -> Result<T, JsonError> { ... }
    pub fn text(self) -> Result<String, IoError> { ... }
    pub fn bytes(self) -> [u8] { self.body }
}

pub type Method = | Get | Post | Put | Delete | Patch | Head | Options

// === Server === //
pub record Server {
    /* opaque */
}

impl Server {
    pub fn new() -> Server
    pub fn get(self, path: String, handler: Handler) -> Self
    pub fn post(self, path: String, handler: Handler) -> Self
    pub fn put(self, path: String, handler: Handler) -> Self
    pub fn delete(self, path: String, handler: Handler) -> Self
    pub fn route(self, method: Method, path: String, handler: Handler) -> Self
    pub fn use_middleware(self, mw: Middleware) -> Self
    pub async fn listen(self, addr: String) -> Result<(), IoError>
}

// Handler is async fn(Request) -> Response (or Result)
pub type Handler = async fn(Request) -> Response

pub type Middleware = async fn(Request, Next) -> Response

// Path params: app.get("/users/:id", |req| { req.params.get("id") })

pub record HttpError { ... }
```

---

## 7. `std/json` (codec-based, type-safe)

```nova
module std.json

pub trait ToJson { fn to_json(self) -> JsonValue }
pub trait FromJson { fn from_json(v: JsonValue) -> Result<Self, JsonError> }

pub type JsonValue =
    | Null
    | Bool(Bool)
    | Number(Float)
    | String(String)
    | Array([JsonValue])
    | Object(Map<String, JsonValue>)

pub fn parse(s: String) -> Result<JsonValue, JsonError>
pub fn stringify(v: JsonValue) -> String
pub fn stringify_pretty(v: JsonValue, indent: Int) -> String

// Auto-derive
@derive(ToJson, FromJson)
record User {
    id: Int
    name: String
    email: String
}

let u = User { id: 1, name: "Deen", email: "x@y.z" }
let s = json.stringify(u.to_json())  // {"id":1,"name":"Deen","email":"x@y.z"}
let u2 = User::from_json(json.parse(s)?)?
```

`@derive` for ToJson/FromJson is implemented as a compiler builtin (Phase 2).

**AMENDED 2026-08-23 (branch `std-json`): most of this section shipped, and
the type declaration above needed no change at all.** `std/json` joined
`STD_MODULES` this increment (`STD_MODULES` **12 → 13**, `"$std.json"`),
built at `00-MASTER-SPEC.md` §3's position **11 ahead of position 10**. See
`docs/adr/0018-std-json-scope-and-build-order.md` for that ordering, the one
new intrinsic, and the codec's data-integrity rules.

**Shipped exactly as written above.** The `pub type JsonValue` declaration
compiles **verbatim** — including the variant names `Bool` and `String`,
which shadow builtin type names. Measured against this compiler, not
assumed: they are accepted, and `match` arms bind them unqualified. So are
`pub fn stringify(v: JsonValue) -> String`, `pub fn parse(s: String) ->
Result<JsonValue, JsonError>`, and both traits, with the signatures above.
`JsonError` — which this section names in the trait signatures without ever
declaring — is `pub record JsonError { msg: String, at: Int }`. `stringify`
is total **over values** — no `JsonValue` shape it cannot render, and no
error channel to report one with — but **not over nesting depth**; the two
**bounded** costs recorded below are the qualification, and they matter to a
reader deciding whether this module may face a socket. This sentence read "the
two **unbounded** costs recorded below" until 2026-08-25 (branch
`std-json-hardening`), and the word is replaced rather than annotated, because
this file states current behaviour: both costs are bounded now, one by a
declared cap in each direction and one by a buffer. `stringify` is still not
total over nesting depth — a declared cap refuses a value past it, instead of
the stack running out underneath it — and the block further down records what
replaced both costs, plus one exposure that no depth cap bounds. What `parse`
implements, and what `tests/runtime/`'s `json_parse_values.nova`,
`json_parse_strings.nova` and `json_parse_numbers.nova` execute, is this:
all six `JsonValue` forms; one value per document, with trailing content
rejected; RFC 8259 section 7's nine escape forms (its eight one-character
escapes, and `u` followed by four hexadecimal digits — both counted after
the backslash, which is how `std/json/lib.nova` and the strings fixture
count them, where the RFC counts the backslash too and calls them
two-character and six-character sequences); a high surrogate combined with
a following low surrogate, which is that section's own form for a character
outside the BMP; and JSON's number grammar, whose six rejections belong to
two mechanisms — `parse_value`'s dispatch refuses a leading `+` and a bare
leading `.` as `expected a value`, neither of which can begin a value, so
neither reaches the number scanner at all, while the scanner itself rejects
a leading zero before another digit, a `-` with no digit after it, a
fraction point with no digit after it and an exponent with no digits. The
`-` rejection is wider than "a lone `-`", which is how this read before:
`-a`, `-.5`, `-+1` and `-]` all land on it, since only a digit after the
sign gets past it.

**Two of those clauses are narrower than they sound.** *Requiring* the low
surrogate is this parser's decision rather than conformance: RFC 8259
section 8.2 notes that its own ABNF admits a lone unpaired surrogate, and
calls the behaviour of software that receives one unpredictable. And code
points from the hexadecimal escape are UTF-8 validated through
`Bytes::to_string`'s `Option`, but **nothing exercises a failure of it**:
the surrogate checks ahead of it leave every code point that reaches the
encoder a scalar value, so that `None` arm cannot fire as written — a
second line of defence, as `scan_hex_escape`'s own comment in
`std/json/lib.nova` records. One-character escapes and raw characters never
pass through that `Option` at all. So the list above is what is built, not
a conformance claim against the whole RFC.

**NOT shipped, so this section is not closed.** `stringify_pretty(v:
JsonValue, indent: Int)` has no implementation. `@derive(ToJson, FromJson)`
has none either — it remains this section's own deferral to "a compiler
builtin (Phase 2)", which is why the `record User` example above is still
unbuildable. And `ToJson`/`FromJson` ship with impls for **`Int`, `Float`,
`Bool` and `String` and nothing else**: no container impl, no blanket impl.
That was a decision rather than an omission — see ADR 0018 §2.

**Two behaviours this section does not specify, decided this increment and
documented at the code.** (1) JSON has no `NaN` and no `Infinity`, so
`stringify` renders a non-finite `Number` as `null`. That is deliberately
lossy and a live path, not a theoretical one: Nova can produce both kinds,
measured (`0.0 / 0.0`, `1.0 / 0.0`). (2) `Int::to_json` rounds silently
beyond ±2^53, because the trait above returns `JsonValue` and has no error
channel; `Int::from_json` rejects a fractional `Number` and rejects a
magnitude outside `i64::MIN..=i64::MAX`, rather than truncating or wrapping
either one.

**AMENDED 2026-08-25 (branch `std-json-hardening`): the two unbounded costs
this section disclosed are bounded now — one by a declared cap in each
direction, the other by a growable character buffer this section said the
language did not have — and a third exposure, which no depth cap bounds, is
recorded here for this module, its governing decision having been taken
elsewhere.** What follows replaces the 2026-08-23 text
at this position and quotes every claim it retracts, so the retraction is
legible without a `git log`; note the consequence, which is that a correct
retraction still *contains* the retracted sentence. Still recorded here rather
than only at the code, for the reason that text gave: the Phase 2 gate puts this
module in front of a socket. All numbers are from a debug build of this compiler
on Windows. Full reasoning, and the decision this reverses, in ADR 0018 §8 with
its 2026-08-25 amendment.

1. **Nesting depth is bounded in both directions, and the two directions are
   bounded differently.** RETRACTED: "Nesting depth is unbounded in both
   directions, and exceeding it kills the process", and with it "**A caller
   putting `std/json` on a socket must impose a depth limit above it.**"
   Neither holds. `parse` declares `MAX_DEPTH = 128`, and RFC 8259 section 9
   permits a depth limit, so this exercises that permission rather than merely
   noting it; exceeding the cap is an **ordinary `JsonError`** carrying
   `maximum nesting depth exceeded`, on the same channel as a syntax error and
   deliberately indistinguishable in shape from one, so a caller that must tell
   the two apart has to match on the message — a weak contract, named as one.
   `stringify` **does not recurse at all**: it walks a work list on the heap,
   and its own declared `MAX_RENDER_DEPTH = 100_000` is tested once per pop.
   Exceeding *that* is a **panic**, `stringify: nesting too deep or cyclic
   value`, not a `JsonError`, because `stringify` returns `String` and has no
   error channel. A caller may still want a limit smaller than 128 for reasons
   of its own; that is a choice now, not a repair. Declaring an input limit is
   not novel in `std` either — `std/time` declares `MAX_SECS`, `MAX_MILLIS`,
   `MAX_MICROS` and `MAX_NANOS` and clamps against them.

   **The parse-direction counting rule is asymmetric.** A leaf costs a depth
   level, because `parse_value` is what tests the depth and a leaf is a
   `parse_value` call; an empty innermost container costs none, because
   `scan_array`'s and `scan_object`'s empty-container fast paths return without
   re-entering it. So **128 containers wrapping a leaf is accepted and 129 is
   not, while 129 containers ending empty is accepted and 130 is not.** Both
   boundaries are pinned by fixtures, `json_depth_leaf.nova` and
   `json_depth_empty.nova`, because a single fixture asserting "129 is
   rejected" would be true of one shape and false of the other.

   **Scoped 2026-08-26, before merge: the rule is not parse-specific — only its
   two-fixture coverage is.** `MAX_RENDER_DEPTH` counts the same way, for the
   same reason in its own direction: the render walk tests the depth an item
   carries, and an empty container pushes no value onto the work list, so
   nothing on that shape carries the depth the guard would refuse. Measured
   against the shipped binary, arrays one deep per level: a chain ending in a
   leaf renders at 100000 containers, 200001 characters, and panics at 100001;
   a chain ending in an empty array renders at 100001, 200002 characters, and
   panics at 100002. The render direction pins the **leaf** shape only —
   `json_render_guard_under.nova` and `json_render_guard.nova` — and the
   empty-innermost boundary is pinned by nothing, so a change moving it by a
   level would pass the whole suite. It stays unpinned by ruling, render
   fixtures costing seconds each, and is disclosed at the guard in
   `std/json/lib.nova`.

   **The render cap refuses more than what it exists for, and that is not a
   footnote.** It exists for cycles: a cyclic `JsonValue` is constructible in
   ordinary Nova, since arrays are heap references, and it has no rendering.
   But the guard tests **depth alone** and cannot tell a cycle from a
   legitimate deep value, so it refuses **legitimate acyclic values** past
   `MAX_RENDER_DEPTH` as well. `stringify` is therefore not total over nesting
   depth, and the counterexample ships in the tree: `json_render_guard.nova`
   builds an acyclic value — a fresh array literal per level, no cycle — and it
   is refused. `json_render_guard_under.nova` renders at exactly the cap and
   `json_render_deep.nova` renders 20 000 levels, both far past where the
   recursive form this replaces overflowed the stack.

   **And the failure it gives is named for a narrow cycle, less so for a wide
   one (2026-08-26).** The work list gains about `2w` items per level for a
   container of width `w` — `w` children, `w - 1` separators, two brackets, one
   item removed — so both its peak size and the time to fire grow with the cap
   **times** the width, not with the cap alone. Measured, min of 3 after a
   warm-up: a cyclic array of width 1 fires the guard in 1.78 s, width 3 with
   the cycle at the last member in 4.71 s, width 10 at the last member in
   14.24 s, width 10 at the first member in 7.14 s. The absolutes are
   machine-specific — an earlier session measured the width-1 case at about 2 s
   — and the growth with width is the claim. `json_stringify_cycle.nova` builds
   a width-1 cycle and no fixture builds a wider one, a predicate to re-check by
   looking for a fixture that closes a cycle rather than a tally to trust; this
   passage said "both cycle fixtures" until 2026-08-26, and only that one closes
   a cycle. Past those widths it is reasoning rather than measurement:
   that peak is the same allocator pressure the guard was introduced to replace,
   so a wide enough cycle reaches `handle_alloc_error` — no `nova: panic:`
   prefix, no location — before it reaches the panic, and nothing here measures
   where the crossover sits.

   **The residuals, named rather than left to inference.** A cyclic value is
   refused by the cap; a legitimate acyclic value past the cap is refused by
   the same cap through the same mechanism; and **heap exhaustion still aborts
   the process without a `JsonError`**, because `gc::alloc` calls
   `handle_alloc_error` and no alloc-error hook is installed. There is no
   collect-and-retry on that path, and off Windows the collector is a no-op, so
   nothing is reclaimed until the process exits.

   **Amended 2026-10-05 (branch `gc-unix-stack-bounds`):** the collector is no
   longer a no-op on glibc Linux and macOS (`docs/adr/0024-gc-stack-bounds-on-unix.md`), only on other
   platforms. The rest stands: heap exhaustion still aborts, with no
   collect-and-retry.
2. **The string accumulators are linear in what they emit. Read the roster, not
   a count of it.** RETRACTED: "Nova has no growable string buffer (`String`
   has no `+`, `E0013`), so neither is fixable without a language change."
   That is true only of a growable `String` **type**, which Nova still lacks.
   It is false in the sense the sentence was used: `Vec<Char>` plus
   `str_from_chars` composes into exactly such a buffer, both already shipped,
   and both already called from `std/json/lib.nova` itself — `Vec` at
   `vec_to_array`, `str_from_chars` at `span`. The fix needed no language
   change. Also retracted: "**Four** string accumulators are quadratic, and the
   dominant pair is `stringify`'s" — a count is the part that goes stale when a
   later increment adds an accumulator, so the roster is what to read. `quote`
   and `scan_str` each build one string literal, and `stringify` has its own
   output buffer, which is what replaced the whole-document rebuild its `Array`
   and `Object` arms used to perform. Each of them appends into a `Vec<Char>`
   and drains once through `vec_chars_to_string`, so none is quadratic in what
   it emits. [Amended 2026-10-03: `quote` no longer accumulates at all; the
   runtime builtin `json_quote` writes its result once.] The
   mechanical check, which the module's own comment tells a reader to run
   rather than trust: `grep -n 'out = "${out}' std/json/lib.nova`
   must match nothing but text a comment quotes for illustration.

   **Measured 2026-08-25, in absolutes rather than growth ratios.** An array of
   4 000 / 8 000 / 16 000 one-character numbers — output of 8 001 / 16 001 /
   32 001 characters — **renders in 108 / 126 / 247 ms** net and **parses in
   112 / 121 / 164 ms** net. So the **~32 KB document that this section said
   takes about twelve seconds to render takes about a quarter of a second**,
   and rendering is now within a small factor of parsing instead of tens of
   times worse. Method, since one cold invocation is not a measurement here:
   two invocations discarded as warm-up, then the minimum of five `nova run`
   invocations minus the minimum of five `nova check` invocations of the same
   program, that compile baseline being 51-62 ms across every program timed.
   For the single-literal direction, `buf_push_str`'s comment in
   `std/json/lib.nova` records the buffer flat at 132-142 ms across an
   eightfold range of literal length, where interpolation grew from 164 to
   752 ms — **those four figures are baseline-INCLUSIVE**, that comment saying
   so in terms ("with a 129 ms compile baseline included"), so the buffer's own
   cost there is roughly 3-13 ms and not 132-142. Do not read them against the
   netted figures above without subtracting; unsubtracted, they would suggest
   that pushing 8 000 characters costs more than rendering a whole 32 KB
   document, which is an artefact of two conventions and not a measurement.

   **The before-evidence to quote, and one honest limit.** The strongest
   before-number in the tree is not the 2026-08-23 table this paragraph
   supersedes: it is
   `docs/superpowers/specs/2026-08-25-std-json-hardening-design.md`, which
   records the pre-change library measured **on this same build on 2026-08-25**
   at **231 / 1 239 / 9 482 ms net of a 129 ms baseline** for exactly these
   three sizes. Against that, rendering 32 001 characters went from **9 482 ms
   net to 247 ms net, a reduction of about 9.2 seconds** — the figure to cite,
   since both halves come from one build. The 2026-08-23 numbers
   (236 / 1 309 / 11 622 ms, ~180 ms baseline) are the older **corroborating**
   measurement: same shape, same order of magnitude, different session and
   different baseline. An earlier draft of this block leaned on those and
   claimed "over eleven seconds"; corrected here to ~9.2 s, which is what one
   build supports. What still crosses sessions is the after-measurement's own
   baseline, ~52 ms against that document's 129 ms, and no baseline gap of that
   size accounts for a multi-second change; a single controlled A/B in one
   sitting would need the pre-change `std/json/lib.nova` reinstated and the
   workspace rebuilt, since it is `include_str!`'d into the binary, and that
   was not done in the session that produced the after-numbers. And **do not
   restate any of this as a ratio per doubling.** The old text's own "growing
   5.5x then 8.9x per doubling" understates a quadratic, because memcpy
   throughput rises with block size; a ratio computed from the new numbers
   understates the improvement in the other direction, because a fixed per-run
   cost the netting does not remove flattens it at small N. What was measured
   in the same session as the after-numbers, on the retired idiom itself: the
   same text built in user space by rebuilding an accumulator with
   interpolation once per element cost 26 / 62 / 155 ms net at those three
   sizes — 6.0x the time for 4x the work, against 2.3x for the shipped path —
   and that is a **floor** under what the old `Array` arm paid rather than a
   reconstruction of it, since that arm rebuilt the whole accumulator twice per
   element, once for the separator and once for the element.
3. **Bounded by neither cap: adversarially chosen object keys make both
   directions quadratic in the number of keys.** The exposure is **not new and
   is not disclosed here for the first time** — an earlier draft of this item
   claimed it was, wrongly.
   `docs/adr/0005-mutable-receivers-and-one-shot-hash.md` already records that
   "**Hashes are not randomized per process**, so a `Map` is HashDoS-attackable
   by adversarial keys", that neither FNV-1a nor `mix64` is collision-resistant,
   and that this is "Acceptable for Phase 2.2a"; that ADR holds the governing
   decision and this item does not reopen it. What **is** new here is the
   `std/json`-specific consequence — the codec turns a `Map` exposure into a
   quadratic in *both* of its directions — and the gate ruling below. Stated
   now because a hardening increment invites exactly this question.
   `stringify`'s `Object`
   arm performs one `Map` lookup per member and `parse` one insert per key.
   `Map` selects buckets as `k.hash() & (cap - 1)` and probes **linearly**
   (`std/collections/lib.nova`, `slot_of` and the probe loops in `insert` and
   `find`), and `impl Hash for String` in `std/core` is `str_hash`, which was
   unseeded FNV-1a when this item was written and is, since 2026-08-26, seeded
   FNV-1a followed by splitmix64's finalizer — the amendment at the end of this
   item — and which the runtime documents at `nova_rt_str_hash`
   (`crates/nova-runtime/src/lib.rs`) as "*not* collision-resistant" and not to
   "be used for anything security-sensitive", which stays true of the seeded
   form. So keys chosen to collide grow
   one probe chain and every lookup or insert walks it: quadratic in the number
   of keys, **independently of `MAX_DEPTH`, of `MAX_RENDER_DEPTH` and of the
   buffer**, since neither cap counts keys and the buffer only makes emitting
   text linear. Depth is not the shape of this one; width is.

   **So Phase 2's throughput gate is not claimable on untrusted input on the
   strength of this increment.** NARROWED 2026-08-26 by a later increment — read
   the amendment at the end of this item before citing this sentence, which is
   now too broad rather than false. That gate (`00-MASTER-SPEC.md:245`) is
   `examples/05-json-api` serving 10k+ req/sec, which needs positions **10 and
   11 together** — this module reading object keys somebody else chose, behind
   an HTTP server that does not exist yet — so it is Phase 2's gate rather than
   either position's, and an earlier draft of this item that called it
   "position 10's throughput gate" is corrected. A depth cap and a linear
   buffer do not answer a collision attack, and nothing here should be read as
   saying they do.

   **What would fix it, and why it is not fixed here.** The remedy is the one
   ADR 0005 names, and an earlier draft of this item described it wrongly as
   needing "a new intrinsic first". That ADR frames it as a `Hasher`-shaped
   question — per-map hasher choice, or HashDoS resistance via a seed — reached
   through the accumulating-`Hasher` migration it describes, which it records
   as a breaking change with a deprecation cycle. It belongs to
   `std/collections` (`00-MASTER-SPEC.md` §3 position 3) rather than to
   `std/json`: every `Map<String, _>` in the language has this exposure, and
   `std/json` is where it happens to face untrusted input. A seed does need
   entropy, and the accurate statement about that is narrower than the draft's:
   **no runtime function exposes entropy to Nova**, and the durable form of
   that claim is the *check*, not the assertion.

   **AMENDED 2026-08-26: the check prescribed here was itself a false closed
   world, and a roster of routes replaces it.** It read: "Nova reaches the
   runtime **only** through a compiler-known `Builtin` paired with a
   `nova_rt_*` function and a line in `symbols()`, so the question 'can Nova
   obtain a random value?' is answered by grepping those lists rather than by
   trusting this sentence — which is a closed-world claim over a surface that
   grows, and which `std/crypto` shipping would falsify by design." The
   **only** is false, and the grep it prescribes cannot see the route it
   misses. Routes to check, each named with the code that decides what it
   admits:

   - a compiler-known `Builtin` paired with a `nova_rt_*` function and a
     `symbols()` entry — `Builtin` in `crates/nova-resolver`, `symbols()` in
     `crates/nova-runtime`; greppable, as the old sentence said;
   - an `extern "C"` declaration in any `.nova` file.
     `crates/nova-codegen-cranelift`'s `declare_externs` declares each one
     under its **raw** symbol name with `Linkage::Import`, satisfied by the
     JIT's dlsym fallback under `nova run` or by the system linker under `nova
     build`. `crates/nova-typeck`'s `collect_externs` refuses `main` and every
     `nova_`-prefixed name as reserved by the compiler (`E0900`, measured), so
     this route cannot alias a `nova_rt_*` symbol — but it reaches **the C
     runtime**, which is where the entropy question actually lands.

   Measured 2026-08-26 against a debug build of this compiler on Windows:
   `extern "C" { fn rand() -> Int }` compiles and runs under `nova run`,
   printing 41 then 18467; pairing it with `srand` and `time` needs `nova
   build` here, because the JIT could not resolve `time` (`E0902`), and the
   built program prints a `time(0)` that advances between runs. Nova's
   FFI-safe types are the scalars, which is all those three need.

   **So the present-tense answer is narrower than "no".** Through the
   compiler's own surface Nova cannot obtain a random value: `random_bytes`
   and `random_int` in §8 below are unstarted declarations, with no `ring` in
   `Cargo.lock` and no `std/crypto/` directory. Through the C runtime by FFI a
   Nova program already can. No `std` module declares an `extern` at all today
   — a grep for `extern` under `std/` matches only prose — which is why
   `std/collections` has no seed to hand a `Hasher`, and what that module
   needs is a decision about where a seed comes from and what it costs rather
   than the discovery that no source exists. Whether this roster of routes is
   complete is a question for `collect_externs`, `declare_externs` and the
   `Builtin` table, not for this sentence. The draft claimed instead that "there is no
   randomness source anywhere in the runtime", citing no `rand` or `getrandom`
   dependency; **that is retracted.** It is true only of the `Cargo.toml`s and
   false of the lockfile this section consults for `ring` — `getrandom` reaches
   `Cargo.lock` by way of `rand` under `proptest` — and the runtime process
   already draws OS entropy through `std` at no dependency cost, since every
   `std` `HashMap` it builds (`crates/nova-runtime/src/file.rs`) seeds a
   `RandomState`. The barrier is **exposure to Nova**, not availability to the
   process. Where a `DefaultHasher` appears in this workspace it fingerprints a
   path deterministically for a cache-directory name and is not an entropy
   source; that is a predicate to re-check by grepping the constructor, not a
   count of sites to trust from here.

   **AMENDED 2026-08-26 (`map-hashdos`, a later increment): the gate claim
   narrows, and the remedy this item names is not the remedy that shipped.**
   The corrections are the ones headed below; no count is given because the
   roster is what to read.

   **The gate.** The sentence above reads "**So Phase 2's throughput gate is not
   claimable on untrusted input on the strength of this increment**" — true of
   the hardening increment it was written about, and too broad as a standing
   statement now. What holds after `str_hash` became seeded and finalized:
   the gate is claimable **for string-keyed maps against a precomputing
   attacker**, one who must build a colliding key set before it can see the
   process it will send them to. It is **not** claimed against an adversary who
   can observe timing and adapt, and it is **not** claimed for `Int`, `Bool` or
   `Char` keys at all, because `mix64` is unseeded and those keys' buckets are
   still a function of the key alone. Anything stated more strongly than that is
   wrong; so is dropping the sentence, since two of its three cases survive.

   **The remedy.** "The remedy is the one ADR 0005 names ... reached through the
   accumulating-`Hasher` migration it describes, which it records as a breaking
   change with a deprecation cycle" describes the remedy for a **swappable
   seeded `Hasher` object**, which is still unbuilt and still needs that
   migration. It is not what this exposure needed. ADR 0005's own closing
   paragraph permits "replacing FNV-1a inside `nova_rt_str_hash` ... and seeding
   either from a process-start value" precisely because that touches no
   signature, and that is the route taken: `pub trait Hash { fn hash(self) ->
   Int }` is unchanged, no intrinsic was added, no `impl Hash` was edited, and
   there was no deprecation cycle. ADR 0005 carries a dated amendment recording
   which of its conflicting sentences governs. Reading the broader one as
   foreclosing
   the cheaper fix nearly produced the wrong increment here, which is why this
   correction is recorded rather than quietly applied.

   **On the entropy question the paragraphs above leave open:** the seed is a
   `OnceLock<u64>` drawn inside the runtime from
   `std::collections::hash_map::RandomState`, which is the source the amendment
   above already identified as available to the process — "the runtime process
   already draws OS entropy through `std` at no dependency cost". No new
   dependency and nothing above MSRV 1.78.

   **There IS a new route from Nova to entropy, and it is stated here rather
   than denied.** An earlier draft of this paragraph read "no new route from Nova
   to entropy", which is false: `str_hash` is the route. `("").hash()` returns
   splitmix64's finalizer applied to the raw seed — FNV's loop body never runs on
   an empty string — and that finalizer is a bijection with a published inverse,
   so a single call from ordinary Nova code recovers the per-process seed
   exactly. Measured on the seeding increment's own tree: one `("").hash()` was
   inverted to a seed, and that seed then predicted two further hashes from the
   same process exactly. The FFI route to the C runtime that the roster above
   records is a different one, was there before this increment, and is neither
   widened nor narrowed by it.

   **Both halves of what that costs.** Precomputation resistance holds: the seed
   is drawn per process, so an attacker cannot build a colliding key set offline
   before the process that will receive it exists — to recover the seed it must
   first obtain a hash *from the running process*. And the adaptive case is now
   concrete rather than a category: an attacker who can obtain one `String` hash
   from the process can recover the seed and construct collisions for that
   process. That is the mechanism behind the out-of-scope sentence the records
   already carry, not a new exposure. The channel is ADR 0005's one-shot
   `fn hash(self) -> Int` handing back a whole 64-bit result in one call, which
   predates the seeding; seeding did not open the channel, it made the value
   behind it worth recovering. `nova_rt_str_hash` in the runtime documents the
   same thing at itself.

   **FURTHER AMENDMENT 2026-08-27 (`hashdos-resistance-test`, a later
   increment): the gate claim's SCOPE does not move; its EVIDENCE does.**
   Nothing below licenses a stronger reading of the paragraph headed **The
   gate.** above; it is the same claim with a test behind it.

   That paragraph defines the precomputing attacker as "one who must build a
   colliding key set before it can see the process it will send them to", and
   `hashdos_precomputed_key_set_does_not_survive_a_new_process` in
   `crates/nova-cli/tests/run_tests.rs` now executes that definition rather
   than approximating it: one Nova process searches candidate keys for a set
   concentrating 32 of them in one bucket under its own seed, and a second,
   separately launched process — therefore a fresh seed — re-hashes that same
   set and is asserted to spread it. Until this increment the precomputing half
   rested on figures taken in a throwaway harness and written up in prose. The
   thresholds, their derived error rates, and the coverage this test does not
   give are in that test's own doc comment and are not restated here.

   **The exclusions in that paragraph stand unchanged, and neither of the
   things they exclude gains evidence here.** `Int`, `Bool` and `Char` keys are
   untouched, `mix64` still being unseeded. And the exclusion of "an adversary
   who can observe timing and adapt" is **still unaccompanied by any assertion
   in this increment**: the searching phase calls `.hash()` directly, which
   requires code running inside the target process and is a stronger capability
   than observing timing from outside, so that phase is not an instance of the
   adversary the exclusion names. Whether anything else in the test suite bears
   on that exclusion is a question for the suite, not for this sentence.

   **FURTHER AMENDMENT 2026-08-28 (`seeded-mix64`, a later increment): the gate
   claim's exclusion of `Int`, `Bool` and `Char` keys closes; its exclusion of
   the timing-adaptive adversary and its refusal of a cryptographic claim stand
   exactly as they read.** The governing record is
   `docs/adr/0005-mutable-receivers-and-one-shot-hash.md`'s 2026-08-28
   amendment, and it wins wherever this restatement and it diverge.

   **What closes.** This item excludes `Int`, `Bool` and `Char` keys in two
   places, and both are now false. The paragraph headed **The gate.** says the
   gate is "**not** claimed for `Int`, `Bool` or `Char` keys at all, because
   `mix64` is unseeded and those keys' buckets are still a function of the key
   alone", and the 2026-08-27 amendment above restates it as "`Int`, `Bool` and
   `Char` keys are untouched, `mix64` still being unseeded". `std/core`'s
   primitive `Hash` impls for those types compute
   `mix64(key ^ int_hash_seed())` over a
   per-process seed drawn in the runtime by a call separate from the string
   seed's, XORed into `mix64`'s **input** rather than its output — because
   `Map` consults the low bits, so a post-XOR would permute buckets without
   separating any colliding pair, looking like seeding and buying nothing.
   `mix64` itself is unchanged; what was unseeded and stays so is that
   module-private mixer, not a key type. The narrowed claim is pinned by
   `hashdos_precomputed_int_key_set_does_not_survive_a_new_process`
   (`crates/nova-cli/tests/run_tests.rs`), which builds a 32-key `Int` set
   colliding under one process's seed and asserts that a second, separately
   launched process spreads it — the same two-phase shape as the string test
   the 2026-08-27 amendment names, through a different seed.

   **What does not close, and its wording is unchanged on purpose.** The gate
   stays **not** claimed against "an adversary who can observe timing and
   adapt", and the result stays non-cryptographic. Both exclusions apply to the
   `Int`, `Bool` and `Char` path on the same terms as to the string path:
   `(0).hash()` is `mix64(seed)` and `mix64` is a bijection, so one call from
   ordinary Nova code recovers the int seed exactly, the way `("").hash()`
   recovers the string seed, and `tests/runtime/hash.nova` now performs that
   recovery rather than leaving it asserted. So that path is exactly as strong
   as the string path and no stronger. What the seeding buys is precomputation
   resistance; a version of this item stating only the improvement would be
   wrong.

   **One paragraph below this item narrows too.** The `Map::keys` note records
   that its order "can also differ between runs of one unchanged binary when
   the keys are `String`s"; §12's amendment chain carries the widened form, and
   that paragraph points at it.

   **FURTHER AMENDMENT 2026-09-03 (branch `std-crypto-hashes-hmac-random`, a
   later increment): this item's present-tense inventory of entropy routes is
   now false in several clauses — and the headline claim the item was built
   around was already false before this increment, so `std/crypto` is not the
   first breach of it.**

   **What was already false, and what already said so.** The claim "no runtime
   function exposes entropy to Nova", at the head of this item, did not survive
   to this increment. The paragraph headed **There IS a new route from Nova to
   entropy, and it is stated here rather than denied** above retracts it in
   those words and names `str_hash` as the route, because `("").hash()` returns
   splitmix64's finalizer over the raw per-process seed and that finalizer
   inverts; the 2026-08-28 amendment records `(0).hash()` recovering the int
   seed the same way. The `extern "C"` route to the C runtime, in the roster
   above, predates this increment as well. Nothing here should be read as
   saying `std/crypto` opened the first route from Nova to entropy; a marker
   claiming that would be a fresh false claim in the record correcting one.

   **What this increment adds is a different thing.** A deliberate, per-call
   entropy surface, as distinct from a seed recoverable as a side effect of
   hashing: `random_bytes(n)` and `random_int(min, max)` in
   `std/crypto/lib.nova`, each over its own `Builtin::STD_ONLY` intrinsic
   (`CryptoRandomBytes`, `CryptoRandomInt`) reaching `ring`'s `SecureRandom`.
   Inverting `("").hash()` yields one value per process lifetime by a route
   whose purpose is hashing; these return a fresh draw per call and are asked
   for as such. That distinction is the whole of what is new — not the
   existence of a route.

   **Which clauses of the inventory change.** The paragraph beginning **So the
   present-tense answer is narrower than "no".** says that through the
   compiler's own surface Nova cannot obtain a random value; that
   `random_bytes` and `random_int` in §8 below are unstarted declarations; that
   there is no `ring` in `Cargo.lock`; and that there is no `std/crypto/`
   directory. Each of those is now false. Its remaining clause — "Through the C
   runtime by FFI a Nova program already can" — stands unchanged and is not
   this increment's doing. The shipped signatures are `Result<Bytes,
   CryptoError>` and `Result<Int, CryptoError>`, not the infallible ones §8
   declares; §8's own dated amendment carries why.

   **The `std/collections` clause is separately stale, and not by this
   increment's hand.** "No `std` module declares an `extern` at all today ...
   which is why `std/collections` has no seed to hand a `Hasher`" keeps its
   measured half: a grep for `extern` under `std/` still matches only prose,
   and `std/crypto` crosses into Rust through intrinsics rather than an
   `extern`, so it declared none. The inference is what fails, and it failed
   before this increment — the seeding work recorded above put a per-process
   seed inside the runtime that ordinary Nova code recovers through `.hash()`.
   What this increment adds on top is a first-class source: every
   `STD_MODULES` entry is glob-imported into every module, std into std
   included (`import_std_module`, `crates/nova-resolver`), so `random_int` is
   in `std/collections`'s scope. A swappable seeded `Hasher` is still unbuilt,
   and for the reason the paragraph headed **The remedy.** above gives rather
   than for want of a source; the two reasons must not be merged.

   **Where randomness now sits in the dependency graph.** The retraction above
   says the draft's "there is no randomness source anywhere in the runtime" was
   "true only of the `Cargo.toml`s and false of the lockfile this section
   consults for `ring`". The `Cargo.toml` half no longer holds:
   `crates/nova-runtime/Cargo.toml` declares `ring` itself. Nor does
   `getrandom` still reach `Cargo.lock` only "by way of `rand` under
   `proptest`" — `ring` pulls 0.2.17 directly, and the pre-existing 0.3.4 was
   never `proptest`'s alone. The packages whose own `dependencies` list names
   `getrandom` in this increment's lockfile are `ring` 0.17.14, `rand_core`
   0.9.5 and `tempfile` 3.27.0, with `tempfile` pulled by `insta` and
   `rusty-fork` besides `proptest`. No count of routes is stated here,
   because that set moves with the dev-dependency graph; re-derive the parent
   set by searching `Cargo.lock`'s `dependencies` lists for `getrandom`.
   `untrusted` 0.9.0 and `wasi` 0.11.1 arrive behind `ring` too. The clauses
   about `RandomState` in
   `crates/nova-runtime/src/file.rs` and about `DefaultHasher` fingerprinting a
   path deterministically are untouched.

   **And the barrier this item named is gone rather than narrowed.** "The
   barrier is **exposure to Nova**, not availability to the process" was the
   conclusion the argument reached; `random_bytes` and `random_int` are that
   exposure, so availability to the process and exposure to Nova no longer come
   apart. What stands open in its place is not where a seed comes from but what
   a `Hasher`-shaped API should be, which is ADR 0005's question rather than
   this section's.

**This section is not closed by that amendment either, and its declared surface
needed no edit.** `stringify_pretty(v: JsonValue, indent: Int)` still has no
implementation and `@derive(ToJson, FromJson)` still has none, exactly as
recorded above — so the example block above is still unbuildable for the reasons
given there. And `JsonValue`, `JsonError`, `ToJson`, `FromJson` and both
`parse`/`stringify` signatures are **unchanged** by the hardening increment: the
caps, the guard and the buffer are all interior. The declaration block at the
head of this section still compiles verbatim.

**One new intrinsic**, `str_to_float(s: String) -> Float`
(`Builtin::STD_ONLY` **65 → 66**), the inverse of `float_fixed` and a
builtin for the same reason. `RESERVED_TYPE_NAMES` stays at **7**:
`JsonValue` and `JsonError` are ordinary glob-imported, shadowable
`std/json` items, not builtin types.

**One change outside this section**, recorded here because a reader of §7
will hit it: `Map::keys(self) -> [K]` was added to `std/collections` (§12,
`00-MASTER-SPEC.md` §3's position 3) by this position-11 increment, because
`Object(Map<String, JsonValue>)` cannot be serialised without enumerating
its keys. Its order is **table order, not insertion order**, and no caller
should assume otherwise. Since 2026-08-26 that order can also differ between
runs of one unchanged binary when the keys are `String`s, the hash being seeded
per process — see §12's 2026-08-26 amendment. NARROWED 2026-08-28: that
scoping to `String` is now too narrow — `Int`, `Bool` and `Char` keys are
seeded too, from a separate draw. See §12's 2026-08-28 further amendment
for the widened form.

**The example block above does not compile, and only part of that is
specific to this section.** The opening `module std.json` line does not
parse, which §13's 2026-08-20 (`std-sync-mutex`) amendment records as true
of every section in this document — no std module source declares a
`module` line. Two things are specific here: the `?` operator does not exist
yet (measured this increment, `error[E0900]`, whose own note says the
feature "arrives in a later milestone"), and `@derive` is unimplemented, as
above. Shipped call style is unqualified — `stringify(v)`,
`Bool::from_json(v)` — since every `STD_MODULES` entry is glob-imported into
every module.

**Amended 2026-10-26 (branch `claude/loving-archimedes-frtf5q-50`):** the
`?` operator exists, in 5.0a
(`docs/superpowers/specs/2026-10-26-phase-5-0-the-language-and-std-a-compiler-needs-design.md`
§3.3). It converts nothing, so a `?` on a `Result<T, JsonError>` needs a
function whose error type is `JsonError`, or a `map_err` first. `@derive`
and the `module` line still do not parse, so the example block still does
not compile as written.

**The amendment-marker set in this file, regrepped rather than copied
forward.** Before this increment there were **16**; this increment adds
**two** — this one, and §12's, recording `Map::keys` — for **18**. That is
**exhaustive** — every marker in the file as of 2026-08-23, not a
selection — and it distributes as §1 (2), §3 (1), §4 (5), §5 (2), §7 (1,
this one), §9 (3), §10 (1), §12 (1, also this increment), §13 (2). Markers
come in exactly two forms, each starting its own line: 11 prose ones
beginning `**AMENDED` and 7 in-code-block ones beginning `// AMENDED`.
There is no third form.

**A plain `grep -c AMENDED` on this file returns 21, not 18, and this
paragraph and the one above it are the reason** — three of their lines
mention the word, four times in total, without being markers. (`grep -c`
counts matching *lines*, not occurrences: 18 marker lines plus those 3 is
21, while the occurrence count is 22.) The pattern that counts markers
rather than mentions is line-anchored:
`grep -cE '^(\*\*|// )AMENDED'`. Use that one, and regrep rather than
citing any of these numbers from here; all are facts about the file at one
date, and the plain count in particular moves whenever anyone writes
*about* the markers rather than adding one.

**AMENDED 2026-08-25 (branch `std-json-hardening`): the set moved again, twice
over, exactly as the paragraph above predicts.** It had already moved before
this increment touched the file, because a marker was added between 2026-08-23
and now; and this increment adds two more line-anchored ones, both in §7 — the
disclosure block above, and **this paragraph, which is itself a marker** — plus
a mid-paragraph pointer in §7 that *mentions* the word without being one, and so
moves the plain count by more than the marker count. No total is restated
here on purpose: replacing a stale number with a fresh one reproduces exactly
the hazard the paragraph above names. Run
`grep -cE '^(\*\*|// )AMENDED' nova-spec/20-STDLIB.md` for the marker count and
`grep -nE '^(\*\*|// )AMENDED' nova-spec/20-STDLIB.md` for the distribution.
Both forms and the two-forms claim are unchanged; this increment invented no
third one.

**The `lib.nova` count moves 13 → 14.** §13's 2026-08-20
(`std-sync-mutex`) amendment records "12 `STD_MODULES` entries plus
`STD_TEST_MODULE`" as **thirteen** files on disk; with `$std.json` it is 13
plus `STD_TEST_MODULE`, **fourteen**. That amendment is one behind rather
than wrong, exactly as it predicted of itself and as §3's and §10's
2026-08-19 amendments (twelve and eleven) were before it. This continues
that chain rather than editing them.

**Not closed by this increment, and not made any harder by it.** Position
**10 `std/http`** is unstarted (no `hyper` in `Cargo.lock`, no `std/http/`)
and unblocked. Position **12 `std/crypto`**, §8 below, is unstarted (no
`ring` in `Cargo.lock`, no `std/crypto/`). Phase 2's gate
(`00-MASTER-SPEC.md:245`) needs `examples/05-json-api`, which does not
exist, and benchmark methodology in `docs/benchmarks/`, which does not
exist either. **Phase 2 is not complete.**

**AMENDED 2026-09-01 (branch `std-http-parsing`): both paragraphs above are
one link further along than they knew, and one of the two claims in the
second no longer holds.** The `lib.nova` count continues the chain rather
than editing it: `$std.http` makes it **13 → 14** `STD_MODULES` entries,
**14 → 15** files on disk with `STD_TEST_MODULE`, measured directly
(`find std -name lib.nova`) rather than incremented on paper. **Position 10
`std/http` is no longer unstarted.** Its server half ships — request-head
parsing over one intrinsic and response serialisation over none — see
`docs/adr/0019-offset-table-intrinsic-boundary.md` and §6 above's own dated
amendment for what shipped and what did not (the router, the client, HTTPS,
HTTP/2, chunked encoding, and pipelining). **Position 12 `std/crypto` is
the one Phase 2 module group this tree still has not started** — a sentence
naming "the two missing module groups" together is wrong now; naming
`std/crypto` alone is not. Phase 2's gate still needs `examples/05-json-api`
and `docs/benchmarks/`, neither of which exists, so **Phase 2 is still not
complete** — true for a different reason than it was when the paragraph
above it was written.

**AMENDED 2026-09-03 (branch `phase-2-gate-benchmark`, a separate later
increment): the `docs/benchmarks/` clause in both paragraphs above is now
false.** `docs/benchmarks/` exists — `README.md` documents the measurement
procedure and `http-fixed-response.md` records one dated run: 11,940.0
req/sec against `std/http`'s read-and-parse path, excluding response
serialisation, against a 92,923.6 req/sec self-test ceiling. That figure
numerically clears the absolute 10k+ criterion in `00-MASTER-SPEC.md` §3's
Phase 2 gate, on one host, one run, the Cranelift backend rather
than the optimising LLVM one. `examples/05-json-api` still does not exist
and position 12 `std/crypto` is still the one Phase 2 module group this tree
has not started, so **Phase 2 is still not complete** — narrower now than
either paragraph above states, since the destination half of the gate's
methodology clause was the only part stale here. The ratio against Bun that
`nova-spec/60-EXAMPLES.md` §5 also asks for remains entirely unmeasured, and
no claim is made that the gate itself is passed.

**AMENDED 2026-09-03 (branch `std-crypto-hashes-hmac-random`, a different
increment from the `phase-2-gate-benchmark` one dated the same day — the two
share a date and are told apart by branch): the `std/crypto` clause in all
three paragraphs above is now false, and the `lib.nova` count moves one link
further.** The count continues the chain rather than editing it: `$std.crypto`
makes it **14 → 15** `STD_MODULES` entries and **15 → 16** files on disk with
`STD_TEST_MODULE`, measured with `find std -name lib.nova` rather than
incremented on paper. **Position 12 `std/crypto` is no longer unstarted**, so
the three clauses of "is unstarted (no `ring` in `Cargo.lock`, no
`std/crypto/`)" in the 2026-08-25 paragraph change together, and so do the
2026-09-01 amendment's "the one Phase 2 module group this tree still has not
started" and the 2026-09-03 `phase-2-gate-benchmark` amendment's restatement
of it. A sentence naming any Phase 2 module group as unstarted is wrong now;
the durable check is `ls std/` against `00-MASTER-SPEC.md` §3's numbered list,
not this sentence.

**AMENDED 2026-10-05 (branch `examples-04-todo-cli`): one link further.**
`$std.process` makes it **15 → 16** `STD_MODULES` entries and **16 → 17** files
on disk with `STD_TEST_MODULE`, measured with `find std -name lib.nova`. See
§17.

**Started is not complete, and the correct successor sentence names what is
missing inside the module rather than which group is missing.** What ships:
SHA-256, SHA-512, HMAC-SHA-256, a constant-time HMAC tag check, random bytes
and a bounded random integer, over three `Builtin::STD_ONLY` intrinsics
(`CryptoHash`, `CryptoRandomBytes`, `CryptoRandomInt`). What does not: AEAD,
and any streaming or incremental hasher. BLAKE3 is refused rather than
deferred — `ring` does not implement it, and §8 below names `ring` as the
backing. `ring` 0.17.14 is in `Cargo.lock`, with `untrusted` 0.9.0, `wasi`
0.11.1 and `getrandom` 0.2.17 behind it. §8's own dated amendment carries the
surface against what that section declared.

**Phase 2 is still not complete, and this increment did not break the
`docs/benchmarks/` clause.** `examples/05-json-api` still does not exist —
`examples/` holds `01-hello-world`, `02-fibonacci` and `03-producer-consumer`
— so the gate is still not reached and nothing here claims otherwise.
`docs/benchmarks/` had already existed since the `phase-2-gate-benchmark`
increment, which the paragraph immediately above records; restating that
clause as newly broken here would credit this increment with a sentence a
prior merged increment already broke.

**AMENDED 2026-09-10 (branch `examples-05-json-api`): the
`examples/05-json-api` absence claim in the four paragraphs this amendment
quotes is now false, and Phase 2 is still not complete.** The example
exists — `examples/05-json-api/src/main.nova`, with a `README.md` and a
`BENCHMARK.md` — so the 2026-08-25 paragraph's "which does not exist", the
2026-09-01 amendment's "Phase 2's gate still needs `examples/05-json-api`", the
`phase-2-gate-benchmark` amendment's "still does not exist" and the
`std-crypto-hashes-hmac-random` amendment's "still does not exist — `examples/`
holds `01-hello-world`, `02-fibonacci` and `03-producer-consumer`" all change
together. **Not every mention of the example above is one of those four, and
the HashDoS item earlier in this section is deliberately untouched here.** That
item names the gate as `examples/05-json-api` serving 10k+ req/sec in order to
*define* what the gate is; that is not a claim the example is missing, and the
example existing does not falsify it. Its ruling — that Phase 2's throughput
gate is not claimable on untrusted input — still stands, and nothing measured
in this increment bears on adversarially chosen keys. The separate stale clause
in the same sentence, "behind an HTTP server that does not exist yet", was
falsified by `std/http` on 2026-09-01 by a different increment rather than by
this one, and still has no successor note. **So the check before citing any of
these is per-site rather than a count:** search this section for the example's
path and read each hit for whether it asserts the example is absent or states
what the gate is. `examples/` now holds a fourth entry; the durable check for
that is `ls -d examples/*/` against `00-MASTER-SPEC.md` §2's tree, not any of
these sentences.

**Measured, and the gate is not reached — for a sharper reason than absence.**
455.5 req/sec against `/users` at a ten-user collection, 2026-09-10, Cranelift
backend and release runtime profile, 200 connections, 30s after a 5s warmup.
`00-MASTER-SPEC.md` §3's Phase 2 gate asks for 10k+, so that is short by a
factor of roughly twenty-two. The ratio against Bun that
`nova-spec/60-EXAMPLES.md` §5 also asks for remains unmeasured, though Bun
1.3.0 is installed on this project's development host, so that half is
measurable rather than blocked. **No claim is made that the gate is passed.**
`examples/05-json-api/BENCHMARK.md` carries the run lines and states why its
figure is not comparable to the 11,940.0 the amendment above reports: that
server builds its response bytes once outside the accept loop and the example
cannot.

**AMENDED 2026-09-11: the 455.5 req/sec figure above is WITHDRAWN.** That run
measured a binary built by a debug `nova`, so the debug runtime was linked --
the hazard `docs/benchmarks/README.md` names in its own verdict table, in a
procedure that had no step checking it. The stale binary was still on disk
and was re-measured at 258.9 and 386.7 req/sec, beside 2364.8 for the same
source built by the release `nova`. Binary size turned out to be a pure
function of the `nova` profile, and a 2x2 over profile and source revision is
what established that, rather than a single matching size.
**Corrected, with one fresh server process per data point: 1875.2 to 3108.5
req/sec at ten users over six fresh-process runs, median 2328.2 -- twelve
release-runtime runs in all, fresh and aged, span 1769.6 to 3108.5.** So the
shortfall
against 10k+ is roughly **3x to 5x**, not twenty-two. The derived claims
invert too: response construction is about a third of per-request cost rather
than 7.6%, the amplification over the isolated body-building cost is 2x to 3x
rather than 13x, and the unattributed residual is on the order of a fifth
rather than 92%. **The gate is still NOT met and nothing here claims
otherwise.** `examples/05-json-api/BENCHMARK.md` carries the amendment, both
identification tables, the corrected runs, and two confounds found in the
withdrawn methodology.

**AMENDED 2026-09-12 (branch `remeasure-after-fast-path`): the
1875.2-to-3108.5 figure above is re-measured against a binary built from
`stringify`'s scalar fast path.** That fast path, shipped on a separate,
earlier branch, left every `stringify`-affected figure in
`examples/05-json-api/BENCHMARK.md` measuring a superseded build.
Re-measured with one fresh process per point against `json-api.exe` at
**690,688 bytes** (690,176 before), the equivalence check re-run first
(all nine exchanges still match): **2868.2 to 3392.4 req/sec** at ten
users, short of 10k+ by roughly **2.9x to 3.5x** rather than 3x to 5x. What
that change did to the server's own per-request cost, and how it compares
with the saving measured inside `users_json`, is reported in
`examples/05-json-api/BENCHMARK.md` and deliberately not restated here: it
is a comparison whose size depends on which readings each side is drawn
from, and repeating it in every record is how it would go stale in every
record. **The gate is still NOT met and nothing here
claims otherwise.** Full account in `examples/05-json-api/BENCHMARK.md`.

**Amended 2026-10-02 (gate-remeasure):** remeasured on `main` at `5efcc2e`
with the four-cell method of 2026-09-11:
- **Pooled the way the figure above pooled them:** 8424.0–10382.4 req/sec at
  ten users, straddling 10k+.
- **Split by pinning:** unpinned 10250.0–10382.4, above 10k by a thin margin
  on two readings; pinned 8424.0–8520.1, below.
- **The ratio against Bun:** 0.70–0.81, still short of 1.0.

The gate is not met under any reading that counts the Bun ratio. See
`examples/05-json-api/BENCHMARK.md`, "AMENDMENT 2026-10-02
(gate-remeasure)".

**Amended 2026-10-02 (gate-remeasure-2):** remeasured on `main` at `cdaea7e`
with the same four-cell method, three replicates per cell:
- **Pooled:** 10768.5–12403.2 req/sec at ten users, all six readings above
  10k+.
- **Split by pinning:** pinned 10986.5–12403.2, unpinned 10768.5–12126.4,
  both above.
- **The ratio against Bun:** 0.854–0.976 unpinned, short of 1.0 with the
  ranges disjoint; 0.715–1.334 pinned, straddling it.

The gate is still not met under any reading that counts the Bun ratio. See
`examples/05-json-api/BENCHMARK.md`, "AMENDMENT 2026-10-02 (gate-remeasure-2)".

**Amended 2026-10-02 (gate-remeasure-3):** remeasured on `main` at `012ca55`
with the same four-cell method, three replicates per cell:
- **Pooled:** 17400.4–20014.4 req/sec at ten users, all six readings above
  10k+, on a run where every cell, Bun's included, ran much faster than
  before.
- **Split by pinning:** pinned 17682.5–18528.1, unpinned 17400.4–20014.4,
  both above.
- **The ratio against Bun:** 0.886–0.993 pinned, short of 1.0 with the
  ranges disjoint; 0.891–1.076 unpinned, straddling it.

The gate is still not met under any reading that counts the Bun ratio. See
`examples/05-json-api/BENCHMARK.md`, "AMENDMENT 2026-10-02 (gate-remeasure-3)".

**Amended 2026-10-03 (gate-remeasure-4):** remeasured on `main` at `7f2b85e`
with the same four-cell method, six rounds per cell:
- **Pooled:** 12010.9–15506.7 req/sec at ten users, all twelve Nova
  readings above 10k+, on a run where every cell, Bun's included, ran
  slower than in "(gate-remeasure-3)".
- **Split by pinning:** pinned 12010.9–14557.6, unpinned 13200.4–15506.7,
  both above.
- **The ratio against Bun:** 0.708–1.334 pinned and 0.822–1.279 unpinned,
  both straddling 1.0.

The gate is still not met under any reading that counts the Bun ratio. See
`examples/05-json-api/BENCHMARK.md`, "AMENDMENT 2026-10-03 (gate-remeasure-4)".

**Amended 2026-10-03 (gate-remeasure-5):** remeasured on `main` at `1972b37`,
the first run judged under `docs/adr/0021-gate-ratio-paired-rounds.md`:
- **Pooled:** 13086.8–25031.1 req/sec at ten users, all 24 Nova readings
  above 10k+. The upper end is from rounds 9 and 10, when every reading,
  Bun's included, ran faster.
- **Split by pinning:** pinned 13086.8–25031.1, unpinned 13463.0–24419.0,
  both above.
- **The ratio against Bun: inconclusive.** Nova cleared the 1.0547 byte
  margin in 8 of 12 pinned rounds, where 10 are needed, though it was
  faster in plain req/sec in all 12.

The gate is still not met under any reading that counts the Bun ratio. See
`examples/05-json-api/BENCHMARK.md`, "AMENDMENT 2026-10-03 (gate-remeasure-5)".

**Amended 2026-10-03 (gate-remeasure-6):** remeasured on `main` at `b24379e`,
the second run judged under `docs/adr/0021-gate-ratio-paired-rounds.md`:
- **Pooled:** 14455.1–22200.2 req/sec at ten users, all 24 Nova readings
  above 10k+.
- **Split by pinning:** pinned 14455.1–22200.2, unpinned 14589.1–22089.4,
  both above.
- **The ratio against Bun: inconclusive.** Nova cleared the 1.0547 byte
  margin in 7 of 12 pinned rounds, where 10 are needed. Unpinned, which
  does not decide, it cleared it in all 12.

The gate is still not met under any reading that counts the Bun ratio. See
`examples/05-json-api/BENCHMARK.md`, "AMENDMENT 2026-10-03 (gate-remeasure-6)".

**Amended 2026-10-04 (gate-remeasure-7):** remeasured on `main` at `6fda78b`,
the third run judged under `docs/adr/0021-gate-ratio-paired-rounds.md`:
- **Pooled:** 14198.0–16301.7 req/sec at ten users, all 24 Nova readings
  above 10k+.
- **Split by pinning:** pinned 14198.0–16277.5, unpinned 15128.3–16301.7,
  both above.
- **The ratio against Bun: met.** Nova cleared the 1.0547 byte margin in
  all 12 pinned rounds, where 10 are needed. Unpinned, which does not
  decide, it cleared it in all 12 too.

The `examples/05-json-api` benchmark gate is met on this host, under the
absolute reading and under the one that counts the Bun ratio.
`nova-spec/60-EXAMPLES.md` §3 (`03-http-server`) and §4 (`04-todo-cli`)
are also labelled Phase 2 gates; neither exists under `examples/` and
nothing here judges them, so this does not say Phase 2 is complete. See
`examples/05-json-api/BENCHMARK.md`, "AMENDMENT 2026-10-04 (gate-remeasure-7)".

**Recorded 2026-10-04 (branch `examples-03-http-server`):** `03-http-server`
now exists under `examples/`, and end-to-end tests of both of its gate
clauses run on all three CI operating systems; see `nova-spec/60-EXAMPLES.md`
§3. `04-todo-cli` still does not exist, so Phase 2 is still not complete.

**Recorded 2026-10-05 (branch `examples-04-todo-cli`):** `04-todo-cli` now
exists too, and end-to-end tests of its gate run on all three CI operating
systems; see `nova-spec/60-EXAMPLES.md` §4. Every example that file labels a
Phase 2 gate (§3, §4 and §5) now exists and passes. This note does not assess
whether Phase 2 is complete.

**This increment changed nothing in `std`, and the example routes around what
is missing rather than closing it.** `$std.*` entry counts are untouched.
`Map` still has `keys()` and no `values()`, so `users_json` walks ids ascending
from 1 and looks each up; §7's `stringify_pretty` and
`@derive(ToJson, FromJson)` are still unimplemented, and the example writes
`impl FromJson for User` out by hand for exactly that reason. **What the
example did establish about this section's surface**: `pub fn parse` plus
`impl FromJson for Int` is a working String-to-number route from ordinary user
code, which `nova-spec/60-EXAMPLES.md` §5 had recorded as absent from the
language. That route predates this increment; see §5's own 2026-09-10
amendment.

**Recorded 2026-10-06 (branch `phase-2-closeout`): Phase 2's boundary is
`docs/adr/0025-phase-2-boundary.md`.** Its inventory takes Phase 2's
promises item by item from the master spec's §3, `docs/phase-2-plan.md` and
`nova-spec/60-EXAMPLES.md` §3 to §5, adds the larger gaps in
`nova-spec/20-STDLIB.md`'s own sections, and says whether each shipped and
where it is recorded. Each item it lists as not built is on an unscheduled
backlog, or mapped to Phase 3 or Phase 6. With that ADR and
`nova-spec/20-STDLIB.md` §18 and §19, every item of the master spec's §7
Definition of Done is met but the last, the `v0.2.0` tag.

**Recorded 2026-10-06 (branch `release-0.2.0`): Phase 2 is complete as
`v0.2.0`.** With the tag this release carries, every item of the master
spec's §7 Definition of Done is met, within
`docs/adr/0025-phase-2-boundary.md`'s boundary.

---

## 8. `std/crypto`

**AMENDED 2026-09-03 (branch `std-crypto-hashes-hmac-random`): the code block
below is written in types this language does not have, it names a primitive
its own stated backing cannot supply, it uses a type it never declares, and
what shipped is narrower than it and fallible where it is not.** The block is
left as written and superseded by this marker rather than edited, the
convention this project's records use throughout.

**Written in a Nova that does not exist, probed on this tree rather than
inferred.** `u8` does not name a type: `fn take(x: [u8]) -> Int` gives
`error[E0001]: cannot find type u8`, and bare `u8` fails identically — the
array wrapper itself parses, so this is a type-resolution failure and not a
parse one. A fixed-length array type does not parse at all: `type Digest =
[Int; 4]` gives `error[P0001]: expected ] (in array type), found ;`, the
parser's array-type production having no length branch. So `[u8; 32]`,
`[u8; 64]` and `[u8; 12]` above are unwritable twice over, once for the
element type and once for the length. The byte type is `Bytes`, as §6's
2026-09-01 amendment already recorded for its own block. **This is the same
finding one module over, and the unwritability is a fact about the language
that predates this increment**; what this increment changes is that these
declarations no longer describe something pending, they misdescribe something
shipped.

**Digest lengths are therefore documented, not typed.** `sha256` returns a
`Bytes` whose 32-byte length is stated in a comment on the function, and
`sha512` a `Bytes` documented as 64; nothing in the type system can force a
caller to hold exactly that many bytes. `tests/runtime/crypto_hashes.nova`
prints `sha512`'s length as one of its golden lines, so the length is asserted
by a fixture that runs even though it is not carried by a type.

**`blake3` is refused by the backing this section names, not deferred.** The
closing line below says "Backed by `ring` in nova-runtime", and `ring` does
not implement BLAKE3. So `pub fn blake3(data: [u8]) -> [u8; 32]` cannot be
satisfied without a second dependency, and `blake3` appears nowhere in
`Cargo.lock`. Recorded as a contradiction inside this section rather than as a
gap in the implementation.

**`CryptoError` was used and never declared; it is declared now.** The `Aead`
constructors below return `Result<Aead, CryptoError>` and `decrypt` returns
`Result<[u8], CryptoError>`, with no declaration of that type or its variants
anywhere in this file. `std/crypto/lib.nova` declares it as a record carrying
a `CryptoErrorKind` sum — `EntropyUnavailable`, `InvalidLength`,
`RequestTooLarge`, `InvalidRange` — and a message. The `EntropyUnavailable`
arm is reachable only when the OS entropy source itself fails and is exercised
by nothing in this project; the gap is disclosed at the arm rather than
covered, in the comment on `crypto_error_kind_of` in `std/crypto/lib.nova`,
not in that module's header, which covers digest lengths and what the module
does not provide.

**A tag producer with no consumer, and a verifier ships anyway.** This section
declares `hmac_sha256` and nothing that checks a tag, which leaves a caller to
compare tags itself. The comparison available on the Nova side, `Bytes::eq`,
is exact but not constant-time — it returns early on a length mismatch and
then reaches `memcmp` — so a hand-written check leaks. `hmac_sha256_verify(key,
data, tag) -> Bool` ships for that reason. **Its constant-time property is
inherited from `ring::hmac::verify` and is not demonstrated by any test here**:
no test of the crypto module observes timing, which is the scope
`crates/nova-runtime/src/crypto.rs`'s own header states at itself ("No test
here observes timing") and is not a claim about the rest of the suite, which
does time things in `crates/nova-cli/tests/run_tests.rs`. And a mutation
replacing that call with a direct slice comparison passes the whole suite, the
correctness test for which tags are accepted included — both implementations
accept exactly the same tags, so no test asserting *which* tags are accepted
can tell them apart.

**Fallible where this section declares it infallible.** `random_bytes` and
`random_int` below return `[u8]` and `Int`; what ships returns
`Result<Bytes, CryptoError>` and `Result<Int, CryptoError>`. The OS entropy
source can fail, `n` can be negative or above the runtime's size cap, and a
range can be inverted — and no panic may cross a generated poll boundary, so
the alternative to a `Result` is ending the process. `min == max` is a valid
degenerate range returning `min`.

**AEAD remains unstarted.** `Aead`, `aes_gcm_256`, `chacha20_poly1305`,
`encrypt` and `decrypt` below are unbuilt, and nothing in this increment is a
step toward them. §7's own dated amendment above records what position 12 does
and does not close.

**Amended 2026-10-21 (branch `claude/loving-archimedes-frtf5q-47`):**
`pbkdf2_sha256(password, salt, iterations, length) -> Bytes` and
`pbkdf2_sha256_verify(password, salt, iterations, expected) -> Bool` ship,
where `password`, `salt` and `expected` are `Bytes`, and `iterations` and
`length` `Int`s: PBKDF2-HMAC-SHA-256 (RFC 8018) over `ring::pbkdf2`, through
two runtime intrinsics, so no crate is added. Each panics for an iteration
count outside 1 to 4,294,967,295, and `pbkdf2_sha256` for a length outside 1
to 65,536, `random_bytes`' cap. The verify derives a key of `expected`'s
length and compares in constant time, a property inherited from `ring` and
not demonstrated by a test, as `hmac_sha256_verify`'s is; so the start of
the right key passes too, and a caller keeps and checks the whole key and
its length. It runs on the calling task, and every other task waits: 600,000
rounds took about 2.6 s with the runtime built for debugging, and `ring`
built optimized took about 0.3 s
(`docs/superpowers/specs/2026-10-21-phase-4-7-fullstack-blog-design.md` §5;
ADR 0046).

```nova
module std.crypto

// Hashes
pub fn sha256(data: [u8]) -> [u8; 32]
pub fn sha512(data: [u8]) -> [u8; 64]
pub fn blake3(data: [u8]) -> [u8; 32]

// HMAC
pub fn hmac_sha256(key: [u8], data: [u8]) -> [u8; 32]

// AEAD
pub record Aead { /* opaque */ }
impl Aead {
    pub fn aes_gcm_256(key: [u8; 32]) -> Result<Aead, CryptoError>
    pub fn chacha20_poly1305(key: [u8; 32]) -> Result<Aead, CryptoError>
    pub fn encrypt(self, nonce: [u8; 12], aad: [u8], plaintext: [u8]) -> [u8]
    pub fn decrypt(self, nonce: [u8; 12], aad: [u8], ciphertext: [u8]) -> Result<[u8], CryptoError>
}

// Random
pub fn random_bytes(n: Int) -> [u8]
pub fn random_int(min: Int, max: Int) -> Int
```

Backed by `ring` in nova-runtime.

---

## 9. `std/time`

```nova
module std.time

pub record Instant { /* opaque */ }
impl Instant {
    pub fn now() -> Instant
    pub fn elapsed(self) -> Duration
    pub fn duration_since(self, earlier: Instant) -> Duration
}

pub record Duration { /* opaque */ }
impl Duration {
    pub fn from_secs(s: Int) -> Duration
    pub fn from_millis(ms: Int) -> Duration
    pub fn from_micros(us: Int) -> Duration
    pub fn as_secs(self) -> Int
    pub fn as_millis(self) -> Int
}

pub async fn sleep(d: Duration)
pub async fn timeout<T>(d: Duration, fut: Future<T>) -> Result<T, TimeoutError>
```

**AMENDED 2026-08-17 (branch `std-time`): `Instant` and `Duration` ship as
declared above** — `timeout`/`TimeoutError` followed in a later increment,
recorded in the 2026-08-18 amendment below — **and the `/* opaque */`
markers state an intent this language cannot enforce.** Both records are
`{ nanos: Int }` — nanoseconds since a single process-monotonic origin for
`Instant`, a nanosecond count for `Duration` — with no status-code boundary
at all, since neither performs I/O and `Instant::now()` is infallible.
`/* opaque */` above is aspirational, not enforced: Nova has no field
privacy (`check_record_literal` in `nova-typeck` never consults a field's
`pub` marker), so `Duration { nanos: -1_000_000_000 }` compiles from any
module and reaches `sleep` having bypassed every saturating constructor —
the identical situation `std/net`'s `TcpStream { fd: Int }` (§16) and
`std/fs`'s `File { fd: Int }` (§5) already document for their own records;
`/* opaque */` is not currently expressible in this language, for any
record. Separately, the "at least"
contract `sleep` already promises is platform-asymmetric in its
granularity, but not because the wait itself always rounds up: `select_timeout`
(Unix) and `wsapoll_timeout_ms` (Windows) truncate a remaining duration to
whole microseconds or whole milliseconds the ordinary way, and only lift a
result that truncated all the way to zero back up to one unit — never down
to zero, not always up. A 1.5µs remainder becomes 1µs; a 1.5ms remainder
becomes 1ms on Windows — both rounded down, just not past the point where a
real wait would collapse into a busy spin. What still makes "at least" true
is `task.rs`'s `wake_due`, which wakes a parked task only once its deadline
is `<=` the clock reading it is checked against: a platform wait that
returns early because its own timeout truncated short reports "nothing
ready," and the drive loop simply re-polls and re-parks on the same
deadline rather than waking the sleeper ahead of schedule
(`crates/nova-runtime/src/poll.rs`'s `select_timeout` and
`wsapoll_timeout_ms`; `crates/nova-runtime/src/task.rs`'s `wake_due`).

**AMENDED 2026-08-18 (branch `timeout-combinator`): `timeout<T>` and
`TimeoutError` now ship too, closing §9 entirely.** Delivered over one new
builtin, `task_timeout_future`, and one hand-written `PollFn`,
`poll_timeout`, which polls the inner future before checking the deadline,
so a future that already completed is never reported as timed out. Getting
here needed the executor to widen: a deadline may now accompany any wait
and two deadlines merge to the earlier by `min` (`Wait::Task` grew a
`deadline: Option<Instant>` field), and `poll_sleep` became level-triggered
like `poll_join` instead of edge-triggered, so a wake merged from an
unrelated deadline cannot make it fabricate a completion. **`timeout`
abandons its inner future; it does not cancel it** — the poll ABI has no
cancellation hook, so on timeout the inner is simply never polled again.
That costs nothing for `sleep` (GC reclaims its state), `join` (the joined
task runs on independently), or `read`/`write` (the caller still holds the
`TcpStream`), but it costs a socket for `connect`: `start_connect` registers
the socket in the poller's table and only `finish_connect` removes it, so a
`connect` abandoned mid-attempt leaves an entry nothing can reach or close,
leaking it until process exit — the same standing
`docs/adr/0012-file-descriptor-lifecycle.md` already accepts for any
unclosed descriptor. Design:
`docs/superpowers/specs/2026-08-18-timeout-combinator-design.md`.

**AMENDED 2026-08-19 (branch `std-log-core`): a new record, `SystemTime`,
ships in `std/time` — an addition to this section, not a correction of the
code block above, which still declares only `Instant` and `Duration`
correctly.** `SystemTime { nanos: Int }` counts nanoseconds since the
**Unix** epoch, read by a new intrinsic, `nova_rt_time_now_epoch_nanos`,
deliberately distinct from `crate::time::now_nanos()`/`epoch()`, which are
process-relative and answer a different question. It is a **separate
type** from `Instant`, not a method on it: `Instant`'s whole contract is
that it is monotonic and comparable by subtraction within one process, and
a wall clock is neither — it can jump backwards when NTP corrects it. Two
types that cannot be confused for one another is the point. `SystemTime::
to_iso8601()` renders fixed-width ISO-8601 to milliseconds
(`2026-08-19T02:40:13.123Z`), computed entirely in Nova over Hinnant's
civil-from-days algorithm. **UTC only, and permanently so**: `00-MASTER-
SPEC.md` §6's Rust crate list is FINAL and carries no date/time crate, so
there is no timezone database this stdlib could consult even if a local
offset were wanted, and it is not — a local-time rendering would be a guess
that is wrong twice a year in every DST zone, with no way to get it right.
This **discharges the wall-clock deferral** this section's own design
recorded (`docs/superpowers/specs/2026-08-17-std-time-design.md` §1): *"§9
specifies a monotonic `Instant` only. `std/log` will eventually want a
timestamp, which is a wall clock; adding one now is speculation, so it
waits for the increment that needs it."* `std/log` (§10) is that
increment, and the timestamp it needed is `SystemTime`.

---

## 10. `std/log`

```nova
module std.log

pub fn trace(msg: String)
pub fn debug(msg: String)
pub fn info(msg: String)
pub fn warn(msg: String)
pub fn error(msg: String)

pub fn init() { /* default logger to stderr, format: JSON or human based on TTY */ }
pub fn init_with(config: LogConfig) { ... }

pub record LogConfig {
    pub level: LogLevel
    pub format: LogFormat
    pub output: LogOutput
}

pub type LogLevel = | Trace | Debug | Info | Warn | Error
pub type LogFormat = | Human | Json
pub type LogOutput = | Stderr | Stdout | File(String)
```

**AMENDED 2026-08-19 (branch `std-log-core`): shipped, with one shape
deviation from the block above and two variants deferred rather than
missing.** The five level functions are **associated functions on an
empty record, `Log`** (`Log::info("...")`, `Log::error("...")`, and so
on) rather than the top-level `pub fn`s shown above. Nova has no import
statements and no qualified paths — every std module's public names are
glob-imported into every other module — and `import_std_module`
(`crates/nova-resolver/src/lib.rs:1305-1311`) resolves a name collision
between a std module and the importing module **silently, in the
importing module's favour**: "leaving any name a module already defines
or imports untouched." A top-level `pub fn error` would therefore make
`std/log`'s own `error` unreachable in any module that defined its own,
with no diagnostic anywhere — a logging call resolving to the wrong
function is a worse failure than one that fails to compile.
`std/strings/lib.nova:324-335` already declined this same trade for
`join`, for the identical reason, stated in the source: "a top-level `pub
fn` is glob-imported into every module and would take the name `join`
from all user code." `Log` itself is an ordinary, empty, glob-imported
record — Nova has no free-standing namespaces — so `RESERVED_TYPE_NAMES`
stays at 7 and `STD_MODULES` goes 9 → 10.

`LogFormat::Json`, `LogOutput::File(String)`, and the TTY detection that
would choose between `Human` and `Json` automatically are a **named next
increment, not gaps left by this one**: `LogConfig` already carries a
`format` field and `LogOutput` already has two of its eventual three
variants, specifically so that increment adds only variants, not fields —
adding a *variant* later breaks only exhaustive matches, where adding a
*field* to `LogConfig` would break every existing construction site.
`serde_json` is already on the FINAL crate list (`00-MASTER-SPEC.md` §6),
which is what makes that increment's escaping a choice rather than a
hand-rolling exercise. No TTY-detection facility (`isatty`, `is_terminal`,
`GetConsoleMode`) exists anywhere in `crates/` today.

**Every level function returns nothing and cannot fail.** `std/io`'s
`Write` trait is entirely `async`, and `.await`ing a log call would make
logging impossible from any synchronous function, including
`Display::fmt` and a panic path — so logging is built instead over the
existing synchronous `println`/`eprintln` builtins, which already write
without a `Result`. A logger has nowhere left to report a write failure on
stderr; propagating one would only move the same unanswerable question to
every call site.

**Separately, and not particular to this section:** the `module std.log`
line that opens this section's code block above does not parse — `grep -n
"^module " std/*/lib.nova` returns zero hits across all eleven std module
sources the glob matches (the ten in `STD_MODULES` plus `std/test`, which
is deliberately held out of it and seeded only under `nova test`), none of
which declares a `module` line at all. This is not a
`std/log` deviation; it is a pre-existing gap in this document that
predates this increment and reaches every one of `nova-spec`'s dotted
`module std.x` headers — `module std.core` (§2, :47), `std.fmt` (§3,
:146), `std.io` (§4, :219), `std.fs` (§5, :332), `std.http` (§6, :460),
`std.json` (§7, :518), `std.crypto` (§8), `std.time` (§9), `std.log`
(§10, above), `std.test` (§11), `std.collections` (§12), `std.sync` and
`std.task` (§13), and `std.net` (§16) — thirteen numbered sections in
all. A reader who checks only this section would otherwise conclude
`std/log` alone fails to conform; it does not stand out, and no section
here does. Recorded rather than fixed: correcting thirteen headers is a
documentation pass of its own and out of scope for a records-only task.

(The four line numbers above for `std.io`, `std.fs`, `std.http` and
`std.json` were re-measured and corrected as part of the `std-fmt`
branch's own edits, which inserted new text into §3 above them. This is
not the same case as the thirteen `module` headers just above, or as the
cross-file `.rs` citations elsewhere in this document that this project's
convention treats as a grep hint rather than a promise: these four are
intra-file pointers, in the very file the branch edited, that were exact
before the edit, so keeping them exact after it is the editor's job and
mechanically checkable, not a matter of judgment.)

(A second such re-measurement, 2026-09-01, branch `std-http-parsing`: this
branch's own §6 amendment inserts text above `module std.http`, moving two
of the four pointers again — `std.http` from `:430` to `:460`, `std.json`
from `:488` to `:518` — while `std.io` and `std.fs` above them, sitting
before the insertion, are untouched. Corrected in place above, the same way
the `std-fmt` branch's edit was, and for the same reason: these are
intra-file pointers in the file being edited, not a claim about the world
frozen at a date. Separately, and not an intra-file pointer: the paragraph
above this one counts "eleven std module sources" and "the ten in
`STD_MODULES`" — true when `std/log` was the increment adding its own
section, now stale twice over. `find std -name lib.nova` returns **fifteen**
files today, fourteen of them `STD_MODULES` entries — `$std.http` the most
recent addition — plus `std/test`, held out of the array for the reason
already given. Recorded here rather than corrected there, consistent with
this section's own "recorded rather than fixed" choice for the thirteen
header names in the same paragraph.)

(A third such re-measurement, 2026-09-03, branch
`std-crypto-hashes-hmac-random`: the figures in the parenthetical directly
above are stale in their turn, which is the behaviour that paragraph
predicted of them rather than a defect in it. `find std -name lib.nova`
returns **sixteen** files today, fifteen of them `STD_MODULES` entries —
`$std.crypto`, appended after `$std.http`, the most recent addition — plus
`std/test`, still held out of the array. What moved is the number of sources
the glob matches, not the paragraph's other count: `module std.crypto` was
already among the dotted headers it lists, and `std/crypto/lib.nova` declares
no `module` line either, so §8's header is nonconforming exactly as that
paragraph already had it. The durable form of both claims is the grep the
paragraph names rather than any number written here. Recorded rather than
corrected, for the reason the two parentheticals above give.)

---

## 11. `std/test`

```nova
module std.test

@test
fn add_works() {
    assert_eq(1 + 1, 2)
}

@test(should_panic)
fn out_of_bounds_panics() {
    let xs = [1, 2, 3]
    let _ = xs[9]
}

@bench
fn bench_fib() {
    fib(20)
}

pub fn assert(cond: Bool, msg: String) { if !cond { panic!(msg) } }
pub fn assert_eq<T: Eq + Debug>(a: T, b: T) { ... }
pub fn assert_ne<T: Eq + Debug>(a: T, b: T) { ... }
```

**`should_panic` needs a *checked* panic — integer division by zero is not
one.** An earlier revision of this example used `let _ = 1 / 0`. Measured on
this compiler, that is a hard trap (an illegal-instruction trap, with no
message and nothing written to stderr, that never reaches `abort()` at all),
not a call into the runtime's panic path. `@test(should_panic)` passes only when the test process both exits
nonzero *and* stderr contains a `nova: panic:` line; a division by zero
satisfies the first and not the second, so under this rule it **fails**
`should_panic` rather than passing it. Array-index-out-of-bounds panics
through a checked runtime path instead (`nova_rt_check_bounds`) and does
satisfy `should_panic`, which is why it replaces the earlier example above.
See `docs/adr/0008-attributes-and-test-isolation.md` §2 for the full
classification rule and the measurement behind it.

**Amended 2027-01-01 (branch `claude/loving-archimedes-frtf5q-67c0`, ADR
0073):** an integer division by zero is a checked panic now, on every
backend: it writes `nova: panic: divide by zero` (`remainder by zero` for
`%`, and `divide overflow` for the smallest `Int` by -1), and satisfies
`should_panic`. The rule is as it was; what does not satisfy it is a hard
trap, such as C's `abort` called through an `extern` block.

`assert_throws` is **not implemented, and cannot be, under this compiler's
test isolation.** The runtime has no unwinding anywhere — a panic calls
`std::process::abort()` directly (`nova_rt_panic_str`) — so there is no way
to catch one, inspect its value, and resume the calling test.
`@test(should_panic)` is the only supported way to assert that a test
panics; there is no supported way to assert *what* it panics with. See
`docs/adr/0008-attributes-and-test-isolation.md` §2.

`nova test` discovers `@test` functions by walking the entry file's
(`src/main.nova`) `import` graph — the same set of modules an ordinary build
of that entry point would pull in — **not** by scanning the package for
every file that defines one. A `@test` function that lives in a module
nothing imports is therefore never discovered: it does not run, is not
counted, and `nova test` still reports `test result: ok` having executed
zero of it (`docs/adr/0008-attributes-and-test-isolation.md` §1 records this
as a known gap). Each discovered test runs to completion, in its own
process, before starting the next — **not in parallel**. Isolation, not
speed, is why: a panic aborts its process with no
unwinding, so a runner sharing one process across tests (concurrently or
not) could not survive one failing test to report on the rest.

---

## 12. `std/collections`

```nova
module std.collections

// Growable array
pub record Vec<T> { /* opaque */ }
impl<T> Vec<T> {
    pub fn new() -> Vec<T>
    pub fn with_capacity(n: Int) -> Vec<T>
    pub fn push(self, value: T)
    pub fn pop(self) -> Option<T>
    pub fn len(self) -> Int
    pub fn get(self, index: Int) -> Option<&T>
    pub fn iter(self) -> impl Iterator<Item = &T>
    // ... etc
}

// Hash map
pub record Map<K, V> { /* opaque */ }
impl<K: Hash + Eq, V> Map<K, V> {
    pub fn new() -> Map<K, V>
    pub fn insert(self, key: K, value: V) -> Option<V>
    pub fn get(self, key: K) -> Option<&V>
    pub fn remove(self, key: K) -> Option<V>
    pub fn contains_key(self, key: K) -> Bool
    pub fn len(self) -> Int
    pub fn iter(self) -> impl Iterator<Item = (&K, &V)>
    // ... etc
}

pub record Set<T> { /* opaque */ }
impl<T: Hash + Eq> Set<T> {
    pub fn new() -> Set<T>
    // ... etc
}

pub record Queue<T> { /* opaque */ }
pub record Deque<T> { /* opaque */ }
```

`Map`'s and `Set`'s `Hash + Eq` requirement is written on the **`impl` block**,
not on the record's own type parameters. A trait bound on a *sum* type
parameter is rejected with `E0900`; on a **record** type parameter it is
**accepted** — measured, a record with a bounded type parameter compiles and
runs — but it constrains nothing, because Phase 2.2d made that position a
**resolution scope** for projections in field types rather than a constraint
(`docs/adr/0007-record-parameter-bounds.md` §1). Either way, bounds are
discharged at monomorphization, which walks function and impl instances, so a
bound in that position enforces nothing. Writing it on the `impl` is not a
workaround but the enforced spelling — it is what `std/collections` does, and
its own comments record the same correction.

The enforcement is per method instantiation, not on the type itself. Nova has
no field privacy, so a record literal reaches the type without going through
any method: `let m: Map<NotHashable, Int> = Map { len: 0, used: 0, keys: [],
vals: [], state: [] }` compiles and runs. What the bound on the `impl` actually
rejects, with `E0013` at monomorphization, is instantiating a *method* —
`Map::new()`, `insert`, `get`, … — with a key that is not `Hash + Eq`.

**AMENDED 2026-08-23 (branch `std-json`): `Map` gained an enumeration
method, and it is not the one written above.** `pub fn keys(self) -> [K]`
shipped in `std/collections/lib.nova` — added by the position-11 `std/json`
increment, because `Object(Map<String, JsonValue>)` cannot be serialised
without visiting its keys, and until then `Map`'s whole public API was
`new`, `insert`, `get`, `contains_key`, `remove`, `len` and `is_empty`:
every operation except one that enumerates. See
`docs/adr/0018-std-json-scope-and-build-order.md` §4 for why this was taken
as a `std/collections` change rather than a private `std/json` helper.

**`Map::iter` as written above is still unwritten, and its signature is
unwritable today on two counts already settled elsewhere in this
document.** `impl Iterator<Item = (&K, &V)>` needs references — `&K`, `&V`
— and §4's 2026-08-12 amendment records references as off this roadmap
**permanently**, not merely unimplemented (`&Int` is `E0900`, measured).
Its item type is also a **tuple**, and tuple types are rejected with
`E0900` — measured, and recorded at §13's 2026-08-21 amendment and in
`docs/adr/0017-std-sync-channel-shape.md`, which redesigned `channel<T>`
around exactly that. So `keys() -> [K]` is a substitute for part of `iter`,
not a step toward the signature above; enumerating *values* or *pairs*
still has no API at all.

**Amended 2026-10-27 (branch `claude/loving-archimedes-frtf5q-50b`):** tuple types
exist now (`docs/superpowers/specs/2026-10-26-phase-5-0-the-language-and-std-a-compiler-needs-design.md`
§4.1), so the second count no longer holds: `(K, V)` is a type. The first
does, and `Map` is unchanged in 5.0, which has no `Map::entries` or `iter`
over tuples (that spec's §11). A tuple has no impls, so no tuple is a `Map`
key.

Two properties of `keys()` are documented at the method and are
deliberately **not** guarantees: it returns **table order, not insertion
order**, and its `[fill; n]` seed is forced rather than stylistic, since
allocating a `[K]` needs a `K` in hand and Nova has no null.

The first is stronger than a `grow` caveat: **`keys()` order is not a
function of the key set alone.** Hash order alone reverses insertion order
with **no growth at all** — measured: inserting `"a"`, `"c"`, `"e"` into a
fresh map returns `"e"`, `"c"`, `"a"`, three entries in a cap-8 table that
never reaches the 3/4 threshold — and linear probing makes slot order
depend on arrival sequence, so re-inserting the same keys in a different
order can change what `keys()` returns. A `grow` reinserting every entry is
a further reordering on top of that, not the only one. Stating only the
`grow` case would let a reader infer that a map which never grows preserves
insertion order; that inference is false.

**AMENDED 2026-08-26: for `String` keys the statement above is no longer the
strongest one.** When it was written, `keys()` order was fixed by the key set
and the insertion sequence together, so one unchanged binary run twice returned
the same order both times, and the measured `"e"`, `"c"`, `"a"` above was
reproducible. `str_hash` is now seeded once per process, so for
`String` keys the order **can differ between runs of one unchanged binary**. Not
must: a different seed may land on the same layout, and a single-key map has one
order either way. The consequence for callers is that an observed order must not
be treated as reproducible — sort, or assert per key rather than on sequence.
The technique a fixture needs is to build one key, or to accept every ordering.
`tests/runtime/json_parse_values.nova` takes the second road, building
`{"a":[],"b":{}}` and passing both orderings to its own `either(...)` helper,
while §7 fixtures such as `json_round_trip.nova` and `json_stringify.nova` take
the first. Where those build a single key the reason is older than this
increment: table order was not insertion order then either. The method's own
note in
`std/collections/lib.nova` carries this too.

That also scopes the measurement quoted above. `"e"`, `"c"`, `"a"` was measured
under the unseeded hash; what it demonstrates survives and is why it is quoted —
reordering needs no growth, so a never-growing map does not preserve insertion
order — but the sequence itself is no longer reproducible, and should be read as
an instance of the property rather than as an order to expect from those keys.
The statement it supports, that order is not a function of the key set alone, is
if anything more true than when it was written.

**FURTHER AMENDMENT 2026-08-28 (`seeded-mix64`): the amendment above is scoped
to `String` keys, and that scoping is now too narrow.** It reads "for `String`
keys the order **can differ between runs of one unchanged binary**". The same
now holds for `Int`, `Bool` and `Char` keys: `std/core` XORs a per-process seed
into `mix64`'s input in its primitive `Hash` impls for those types, from a draw
separate from `str_hash`'s. So the amendment above covers `String` keys and, since
`int_hash_seed` reached the primitive impls, `Int`, `Bool` and `Char` keys as
well; what is left outside it is a user `Hash` impl that reaches no seeded hash,
for which the paragraph before it covers the whole of the case. Everything the
amendment says about the consequence carries over word for word — not must,
since a different seed may land on the same layout and a single-key map has one
order either way; an observed order must not be treated as reproducible; sort,
or assert per key rather than on sequence.

That also settles which record was ahead of which. The amendment above closes
"The method's own note in `std/collections/lib.nova` carries this too", and that
note now states the wider form at the method, naming `String`, `Int`, `Bool` and
`Char` and naming the user-impl case as what falls outside. The note was brought
up to date by the increment that seeded the impls; this paragraph brings §12
level with it. The governing decision is
`docs/adr/0005-mutable-receivers-and-one-shot-hash.md`'s 2026-08-28 amendment.

**This is not §12's only deviation, and every other one is older than this
increment** — the list is what follows, not a single item: `Vec::get` and
`Map::get` return `Option<T>`/`Option<V>` **by value** rather than the
`Option<&T>`/`Option<&V>` written above, for the same permanent
no-references reason. `CHANGELOG.md`'s Phase 2.2a `std/collections` entry
records that for **`Vec::get` only** — its `Map` bullet describes the
probing, the tombstones and the growth and never mentions the return shape
— so this paragraph is the only place `Map::get`'s half is written down,
and neither method carries a note at its own definition. `Vec::iter` did
ship, but as a concrete `VecIter<T>` rather than the `impl
Iterator<Item = &T>` above. And `with_capacity`, `Queue` and `Deque` have
no implementation at all — grepped, not assumed, and corroborated
independently by `std/sync/lib.nova`'s ring buffer, whose comment explains
that it built its own because this module "has no `Queue` to borrow".

**Amended 2026-10-29 (branch `claude/loving-archimedes-frtf5q-50c`):** arrays
have methods, and `Vec` converts to and from them
(`docs/superpowers/specs/2026-10-26-phase-5-0-the-language-and-std-a-compiler-needs-design.md`
§5.5):

```nova
impl<T> [T] {
    pub fn iter(self) -> ArrayIter<T>
    pub fn slice(self, start: Int, end: Int) -> [T]
}
pub record ArrayIter<T> { /* private */ }   // impl<T> Iterator for ArrayIter<T>

impl<T> Vec<T> {
    pub fn to_array(self) -> [T]
    pub fn from_array(a: [T]) -> Vec<T>
    pub fn at(self, i: Int) -> T
    pub fn last(self) -> T
}
```

An array's type head is `TyHead::Array`, so std writes `impl<T> [T]`, and
an array's methods are looked up after its built-in `len`; a program may
write an inherent impl on arrays as on `String`, and one that defines
`iter` or `slice` again, or the built-in `len`, is E0074, while a trait
impl on an array stays E0010. `iter` shares the array; `slice` copies
its range, and panics when a bound is out of range or `start > end`.
`to_array` and `from_array` copy, so neither shares storage. `at` and
`last` read without an `Option`, panicking where `get` and `pop` give
`None`, since `get` allocates a `Some` per read.

**Amended 2026-10-29 (branch `claude/loving-archimedes-frtf5q-50c`):**
`OrderedMap`, a map that keeps its keys in the order they were first
inserted, beside `Map`, which does not change (`docs/superpowers/specs/2026-10-26-phase-5-0-the-language-and-std-a-compiler-needs-design.md` §5.6;
`docs/adr/0050-the-std-a-compiler-needs.md`):

```nova
pub record OrderedMap<K, V> { /* private */ }

impl<K: Hash + Eq, V> OrderedMap<K, V> {
    pub fn new() -> OrderedMap<K, V>
    pub fn len(self) -> Int
    pub fn is_empty(self) -> Bool
    pub fn insert(mut self, k: K, v: V) -> Option<V>
    pub fn get(self, k: K) -> Option<V>
    pub fn contains_key(self, k: K) -> Bool
    pub fn remove(mut self, k: K) -> Option<V>
    pub fn keys(self) -> [K]
    pub fn values(self) -> [V]
    pub fn entries(self) -> [(K, V)]
    pub fn iter(self) -> OrderedMapIter<K, V>   // yields (K, V)
}
pub record OrderedMapIter<K, V> { /* private */ }
```

- **Order:** updating a key keeps its place; removing it and inserting it
  again puts it last. `keys`, `values` and `entries` are copies in that
  order, and `iter` walks it, the same on every run, where `Map`'s order
  is unspecified and seeded per process. `Map`'s docs point here.
- **Inside:** three `Vec`s, keys, values and a live flag, one slot per key
  in insertion order, and a `Map<K, Int>` from key to slot, used for
  lookups only. `remove` marks its slot dead, leaving a gap.
- **Compaction:** only `insert`, before it appends a new key's slot, and
  only when the gaps are at least half the slots, rebuilds the three
  `Vec`s from the live slots and moves each position in the `Map`. So the
  slots stay within twice the entries plus one after any insertion, `Vec`'s
  own slack, `insert` and `remove` are amortized constant time, and a
  removal never moves an entry, so removing while an iterator runs skips
  nothing else. A map that only shrinks keeps its slots until it grows.
- **WASM:** Nova over `Vec` and `Map`, so std/collections has it on both
  targets. A key type without `Hash` and `Eq` is E0013 when a method is
  instantiated, as for `Map`.

---

## 13. `std/sync` & `std/task`

```nova
module std.sync

pub record Mutex<T> { /* opaque */ }
impl<T> Mutex<T> {
    pub fn new(value: T) -> Mutex<T>
    pub async fn lock(self) -> MutexGuard<T>
}

pub record Channel<T> { /* opaque */ }
pub fn channel<T>(buffer: Int) -> (Sender<T>, Receiver<T>)

module std.task

pub fn spawn<T>(fut: Future<T>) -> JoinHandle<T>
pub fn spawn_blocking<T>(f: fn() -> T) -> JoinHandle<T>

pub record JoinHandle<T> { ... }
impl<T> JoinHandle<T> {
    pub async fn join(self) -> T
    pub fn cancel(self)
}
```

**AMENDED 2026-08-20 (branch `std-sync-mutex`): position 8 above is now
partially closed.** `Mutex<T> { locked: Bool, value: T }` and
`MutexGuard<T> { owner: Mutex<T>, released: Bool }` shipped as part of
`std/sync` (`STD_MODULES` 11 → 12): `Mutex::new`, private `Mutex::take`,
`Mutex::try_lock -> Option<MutexGuard<T>>`, `async fn Mutex::lock ->
MutexGuard<T>`, `MutexGuard::get`, `MutexGuard::set`,
`MutexGuard::release` — see `docs/adr/0016-std-sync-partial-close.md` for
the decision and its consequences. `channel<T>`, `spawn_blocking`, and
`JoinHandle::cancel`, the other three items in the code block above, did
not ship.

**Two members of that surface were added on 2026-08-21, after this
increment's own review, and are recorded here because a reader has no
other way to tell them from the original draft.** `MutexGuard`'s
`released: Bool` is what makes `release`'s documented idempotence true
rather than merely stated: `release` was an unconditional
`self.owner.locked = false` on a guard that carried no released-state, so
a second `release` on a guard whose mutex had since been reacquired freed
a lock another task was holding. `MutexGuard::set(mut self, v: T)` is the
write half of the pair `std/collections`' `Vec` already ships (`get` at
`std/collections/lib.nova:117`, `set` at `:125`): `get` returns the value,
so for a `T` with no assignable interior — `Int`, `Bool`, `Float`, `Char`,
`String` — the guard was a read-only view, which is why
`sync_mutex_two_tasks_serialise.nova` wraps its counter in a
`Counter { n: Int }` record. `set` is a no-op on a released guard, for the
same reason `release` is. Both are pure Nova: zero new intrinsics,
`Builtin::STD_ONLY` still 65. Each use of the flag has its own fixture:
`tests/runtime/sync_mutex_stale_guard_cannot_steal.nova` for `release`,
`sync_mutex_stale_guard_cannot_write.nova` for `set`.

**Neither flag reaches tampering, and the root of that is one fact: Nova
enforces no field privacy.** `released` is an ordinary readable and
writable field, so it closes mistakes rather than attacks, by two measured
routes of unequal reach. *Forgery:* `MutexGuard { owner: m, released:
false }` is ordinary legal code and its `release` frees a lock a real
guard holds — measured; it needs a `Mutex<T>` to name. *Resurrection:*
writing `g.released = false` on a guard that was genuinely obtained and
genuinely released makes its next `release` free a lock a different task
now holds — also measured, and **strictly weaker**, because it needs
nothing but the stale guard. An earlier version of this amendment named
forgery alone, which understated the reach; corrected 2026-08-21. Both are
the unenforceable shape ADR 0012 records for `File { fd: 9999 }`, with one
difference: a forged `fd` safely misses a table lookup, whereas a forged
or resurrected guard writes straight to the live mutex. `get` is
deliberately *not* guarded, and not for want of the state — it returns a
`T`, `T` is generic, so an early return has no value to hand back;
`Option<T>` would change the signature; and a Nova panic aborts rather
than unwinds across a poll boundary. A stale read also cannot corrupt the
mutex, where a stale `set` or `release` writes to it.

**Release is explicit, and this is not a shortcut a future increment should
undo.** `Drop` appears in three spec files —
`12-TYPESYSTEM.md:192`, `13-RUNTIME.md:96`, `14-CODEGEN.md:24` — and is
implemented in none of them: no handling in `nova-typeck`, `nova-resolver`
or `nova-mir`, and no `trait Drop` in `std/core`. Releasing a guard is pure
Nova (`self.owner.locked = false`), so RAII here would need the *language*
feature, and no runtime mechanism substitutes for it. **ADR 0012 is cited
only as precedent for the response, not as the reason.** An earlier
version of this project's own design doc for this increment claimed ADR
0012 shows the collector "offers no per-object hook" — **ADR 0012 says the
opposite**, in bold: "The collector has a per-object notification hook,"
and goes on to warn that a reader who finds it will reasonably ask why
`File` does not register with it. ADR 0012's actual argument is that the
hook reports the *freed object's own address*, never a field value read out
of it, which tells an `fd`-keyed table nothing — an argument about a
runtime-managed handle, and it does not transfer to a `MutexGuard`, whose
release never touches the collector at all. What does transfer is the
*shape* of the decision: explicit, idempotent release (`release` is a
no-op on a second call) over a collector-based backstop, accepting a
uniform documented leak — a guard never released leaves its mutex locked
for the life of the process, the same trade ADR 0012 made for an unclosed
`File`.

**Amended 2026-10-01 (gc-page-heap):** the hook ADR 0012 names no longer
exists. The collector now prunes the executor's state map once per
collection instead of notifying per freed object (ADR 0020). The conclusion
about `MutexGuard` is unchanged.

**Of those other three items, two remain deferrals with named blockers,
not oversights**, and neither is a matter of merely not having gotten to
it yet. **The third, `channel<T>`, shipped on 2026-08-21 (branch
`std-sync-channel`) — see this section's own amendment of that date below,
and `docs/adr/0017-std-sync-channel-shape.md`.** Be precise about which
half of this paragraph went stale. Its *premise* is still true:
`channel<T>(buffer: Int) -> (Sender<T>, Receiver<T>)` does name a tuple,
Nova still has no tuple types, and that signature still produces
`error[E0900]: tuple types are not supported yet` today. What is false is
the *conclusion* drawn from it — that the channel is therefore a deferral.
The signature moved instead: `channel` now returns `Channel<T>`, the
record this section's original code block declares immediately above the
function and never returns. **The blocker was not lifted; it was routed
around.** Nothing in this paragraph should be read as saying `channel` is
unbuilt. (Amended 2026-10-27, branch
`claude/loving-archimedes-frtf5q-50b`: tuple types exist now, so that
signature compiles; `channel` stays as ADR 0017 left it, returning
`Channel<T>`, and reverting it is optional, not owed.) The two that do
remain are unchanged by that
increment, and both are `std/task` items rather than `std/sync` ones.
`spawn_blocking<T>(f: fn() -> T) ->
JoinHandle<T>` needs a thread pool to run `f` on — `nova-runtime`'s
`task.rs` opens with "A single-threaded cooperative executor," and the only
`std::thread::spawn` anywhere in the runtime is a test helper in `poll.rs`,
not a pool a std module could dispatch onto. `JoinHandle::cancel(self)`
needs a mechanism this runtime does not have: nothing unwinds and the poll
ABI has no interrupt hook, so there is no way to stop a task mid-flight.
**That is a deferral with a named blocker, not a decision against
cancellation** — `13-RUNTIME.md` §4.4 specifies structured cancellation and
`docs/adr/0009-async-execution-model.md` files "No cancellation" as an
**open residual gap** (`:365`), naming "a future `JoinHandle` drop or
cancellation" as the natural fix point (`:405`). What ADR 0009 settles is
narrower: because the poll ABI has no cancellation hook, `timeout<T>`
**abandons** its inner future rather than cancelling it (`:328-329`).
Building the hook is its own increment. **An earlier version of this
sentence said `cancel` "would contradict the abandonment, not cancellation
contract that ADR 0009 already settled"; ADR 0009 settles no such thing
about `cancel`, and this is corrected here (2026-08-21).**

**Separately, and not a `std/sync` deviation:** the `module std.sync` line
that opens the code block above does not parse, and this is true of every
section in this document — no std module source declares a `module` line
at all. `std/sync` also introduces a second, related fact worth recording
here for the first time: `$std.test` is not simply another entry held out
of `STD_MODULES`, the way this note has described it before — it has its
own named constant, `STD_TEST_MODULE`
(`crates/nova-resolver/src/lib.rs:1293`), separate from the `STD_MODULES`
array precisely so that array's length does not depend on whether `nova
test` is the subcommand running. Counting both: 12 `STD_MODULES` entries
plus `STD_TEST_MODULE` is **thirteen** `lib.nova` files on disk, up from
twelve before this increment. Two earlier amendments record the same fact
at their own dates, and they do **not** record the same number: §3's
2026-08-19 amendment records **twelve** total (eleven `STD_MODULES`
entries plus `std/test`), and §10's earlier 2026-08-19 amendment records
**eleven** (ten plus `std/test`), correct as of its own date and written
before `std/fmt` joined the array — §3's own text says so explicitly.
`std/sync` joining `STD_MODULES` this increment moves the count to
thirteen. That is a shift in the count, not in the underlying fact:
neither earlier paragraph is wrong, each is simply one or two behind,
exactly as §10's was when `std/fmt` landed. A reader checking only this section
would otherwise conclude `std/sync` alone fails to conform; it does not
stand out, and no section here does.

**The concurrency control this module buys is real, and so is its cost.**
Contention is handled by yielding and retrying
(`while !self.take() { yield_now().await }`) rather than by parking on a
dedicated wait condition: no executor change, no fourth `Wait` variant
alongside `Deadline`/`Task`/`Io` (`crates/nova-runtime/src/task.rs:162`),
no arm added to `wake_due`'s `retain` match, whose existing arms end in a
wildcard rather than an exhaustive list. The cost is that a waiter spinning
on `try_lock` stays *runnable* the whole time it waits, so `report_deadlock`
— which only ever sees tasks that are parked — cannot see it: a mutex that
is locked and never released does not deadlock visibly, it spins forever
instead. This `Mutex` is also **not re-entrant** (a task that calls `lock`
while already holding the same mutex spins against itself, forever) and
makes **no fairness guarantee** (which waiter acquires the lock next, when
several are spinning, is unspecified).

**AMENDED 2026-08-21 (branch `std-sync-channel`): the bounded channel
shipped, and it does not have the signature this section writes.** The
paragraph above listing it among the deferrals is corrected in place at
its own location; this is the record of what was actually built. Shipped
in `std/sync/lib.nova`, pure Nova, **zero new intrinsics**
(`Builtin::STD_ONLY` stays at 65) and no `STD_MODULES` change (still 12 —
`std/sync` joined the array last increment):

```nova
pub record Channel<T> { ring: Ring<T>, cap: Int, closed: Bool }
pub record Sender<T> { ch: Channel<T> }
pub record Receiver<T> { ch: Channel<T> }

pub fn channel<T>(buffer: Int) -> Channel<T>

impl<T> Channel<T> {
    pub fn sender(self) -> Sender<T>
    pub fn receiver(self) -> Receiver<T>
}
impl<T> Sender<T> {
    pub fn try_send(mut self, v: T) -> Bool
    pub async fn send(mut self, v: T) -> Bool
    pub fn close(mut self)
}
impl<T> Receiver<T> {
    pub fn try_recv(mut self) -> Option<T>
    pub async fn recv(mut self) -> Option<T>
}
```

**The `mut self` receivers are part of the surface, not decoration.** Per
`docs/adr/0005-mutable-receivers-and-one-shot-hash.md`, `mut` is a
permission on the *binding*, so a `mut self` method can only be called
through a binding that is itself `mut`. Every call site therefore reads
`let mut tx = ch.sender()`, and `let tx = ch.sender()` followed by
`tx.try_send(1)` does not compile — measured:
``error[E0060]: `Sender_T.try_send` mutates its receiver, but `tx` is
immutable``. `sender()` and `receiver()` take a
plain `self` and `channel` is a free function, so the annotated `let ch:
Channel<Int> = channel(2)` needs no `mut` — only the two handles do. An
earlier version of this amendment omitted every receiver, which made the
block read as though `let tx = ch.sender()` were enough; §13's own style
carries receivers (`pub async fn lock(self) -> MutexGuard<T>`) and this
now matches it.

**The deviation is confined to the return type, and it moved *to* a type
this section already declares.** The specified
`-> (Sender<T>, Receiver<T>)` cannot be compiled: tuples are
`error[E0900]: tuple types are not supported yet`
(`crates/nova-typeck/src/check.rs:2505`), whose own note says the feature
"arrives in a later milestone". So `channel` returns `Channel<T>` — the
record declared on the line above it in the code block at the top of this
section, which that block then never returns, never gives an `impl`, and
never mentions again — and the pair is reached through `ch.sender()` and
`ch.receiver()`. `Sender<T>` and `Receiver<T>` are named in the specified
signature but declared nowhere in that block, and are declared here for
the first time. All three of the channel type names that block uses are
therefore built; `Ring<T>` (private) is the only name in the shipped
module that the block does not have. **Every claim in this paragraph about
what §13 "never" does is scoped to that original code block, not to §13
as a whole** — this amendment is itself part of §13 now, and it returns
`Channel<T>`, declares all three types, and names `Ring<T>`.
**Reverting to the tuple when Nova gains tuples is optional, not owed** —
the accessor form gives the pair an identity that can carry future
accessors without changing `channel`'s signature, which a tuple return
cannot. See `docs/adr/0017-std-sync-channel-shape.md`.

**Semantics, and what pins each.** The `channel_*` fixtures in
`tests/runtime/` cover the clauses below. Two of them were added only
after this amendment was first written, because an earlier version of this
sentence claimed each clause was "pinned by its own fixture" when two were
pinned by nothing: the `buffer < 1` clamp, which no test exercised (no
`channel(0)` or negative argument existed in the repo at all), and the
async `send`'s refusal on a closed channel, which no test called.
`channel_clamps_buffer_below_one` and `channel_send_refuses_when_closed`
close both. A third fixture, `channel_enqueue_wraps_after_dequeue`, was
added on 2026-08-22 for a gap of a different kind, found by review rather
than by writing a record: the ring's *enqueue* modulo was executed by no
test in a state where it wraps, and no record had claimed it covered **or**
recorded it as missing. `docs/adr/0017-std-sync-channel-shape.md` carries
the measured detector counts. `try_send` returns `false`
when the channel is **full or closed**; the async `send` returns `false`
**only** when closed, waiting out a full channel. `try_recv` returns
`None` when **empty**; the async `recv` returns `None` **only when closed
and drained**, never merely empty — every iteration tries the dequeue
before reading `closed`, so buffered values drain before a close is
reported, and a consumer loop therefore has a termination condition at
all. `close` is idempotent and leaves buffered values readable, so a
producer may close the instant it stops producing. `buffer < 1` **clamps
to 1** rather than panicking: a zero-capacity rendezvous channel needs a
handoff protocol yield-and-retry cannot express without a second wait
state, and clamping follows `Int::pad`'s precedent
(`std/fmt/lib.nova:62`, `if len >= width { return s }`; `:59` is that
function's signature) of an early return over a panic.

**Every call site must annotate, and this is forced rather than chosen.**
`let ch: Channel<Int> = channel(2)` is the only available call form: `T`
appears only in the return type, so no argument infers it, and Nova has
no turbofish — `channel<Int>(2)` is not a call but
`error[P0001]: chained comparison operators are not allowed (use
parentheses)`, the parser reading `channel < Int > (2)`. Both obvious
escapes were refused and the reasons are recorded in ADR 0017: a seed
parameter would make `T` inferable but promotes an implementation detail
(`[fill; n]` needs a value of `T`) to permanent API, and `Channel::new`
has the identical inference problem while moving further from this
section's `channel` free function.

**The field-privacy hazards are documented, not prevented, and ranked by
reach the way `MutexGuard`'s are above** — the same standing that guard has
and `File { fd: 9999 }` has under ADR 0012, except that here the
enforcement is *unavailable* rather than merely absent: a record field's
`vis` is dropped at AST→HIR lowering
(`crates/nova-hir/src/lib.rs:918-923`), so `check_field_set`
(`crates/nova-typeck/src/check.rs:6214-6272`) has no visibility left to
check. *Forgery grants nothing:* `Sender { ch: c }` is ordinary legal code,
so the producer/consumer split carries intent and not enforcement — but the
literal needs a `Channel<T>` to name and `sender()`/`receiver()` are `pub`
and take a plain `self`, so whoever can name the channel already holds both
handles legitimately. *Reopening is the strongest route:*
`ch.closed = false`, reachable from any legitimately-held handle, destroys
the one property that gives a consumer loop a termination condition — that
`recv`'s `None` means closed **and** drained — and `close` only ever sets
the flag true, so no API path reaches it. *Writes through the ring:*
`ch.ring.head` and `ch.ring.len` break the `head >= 0`, `len >= 0`,
`cap >= 1` invariant the truncating `%` depends on, without ever naming the
non-`pub` `Ring<T>`. An earlier version of this amendment named forgery
alone — the identical understatement corrected for `MutexGuard` above on
2026-08-21; corrected here 2026-08-22. *Invisible spin:* contention is
handled by yielding and retrying, exactly as `Mutex` above, with the same
consequence — a waiter stays **runnable**, and `report_deadlock`
(`crates/nova-runtime/src/task.rs:1243`) is reached from one place only
(`:1007`) and only when the ready queue is empty, so it cannot see a
channel nobody drains. Such a channel does not deadlock visibly; it spins
forever. This was not merely predicted but **observed**: a mutation making
`recv` answer `None` on an empty-but-open channel truncated its fixture's
output and then hung indefinitely, costing a suite timeout. No fairness
guarantee is made either.

**`RwLock` and `atomic` remain, and three documents disagree about
whether they were ever specified.** §1's module index (`:27`) names four
things for `std/sync` — `Mutex, RwLock, channel, atomic`;
`00-MASTER-SPEC.md:238`'s position 8 names three, omitting `RwLock`; and
**this section specifies two**, `Mutex` and `Channel`, and is the only one
of the three that gives any signature at all. So the accurate claim is
that `channel` **completes this section's own specification of
`std/sync`** — not that it closes position 8, which stays partial.
`RwLock` and `atomic` are named only in index lines that no section
specifies: neither has a signature, a semantic, or a section anywhere in
`nova-spec/`, so neither is a matter of not having gotten to it. The two
`std/task`/position-7 items above, `spawn_blocking` and
`JoinHandle::cancel`, are unaffected by this increment and unchanged.

---

## 14. Implementation Strategy

For each module:
1. Define API in Nova (`std/<module>/lib.nova`)
2. Implement runtime hooks in `crates/nova-runtime/src/<module>.rs` exposed as `extern "C"`
3. Nova code calls runtime via `extern "nova-rt"` declarations
4. Write tests in `std/<module>/tests/`

Order (from `00-MASTER-SPEC.md` Phase 2):
core → fmt/io → collections → strings → fs → time/log → task → sync → net → http → json → crypto → test

---

## 15. Documentation

- Every public item has `///` doc comment
- Examples in doc comments are tested by `nova test --doc`
- `nova doc` generates a static HTML site like rustdoc

**Amended 2026-10-11 (branch `claude/loving-archimedes-frtf5q`):** std's
examples run under `nova test --doc --std`, inside a project or not;
`nova test --doc` runs those of the library of the package around the
current directory (ADR 0035).

---

## 16. `std/net`

**Numbered out of the module-index order above** (§1 lists `std/net`
immediately after `std/fs`/`std/bytes`), the same way `std/bytes`,
`std/strings`, `std/regex` and `std/process` have no dedicated section at
all. Appended here rather than inserted between §5 and §6 so no existing
numbered section — several of which are cross-referenced by number
elsewhere in this repository — has to be renumbered.

**AMENDED 2026-10-05 (branch `examples-04-todo-cli`):** `std/process` now has
a section, §17, appended after this one for the same reason.

**AMENDED 2026-10-06 (branch `phase-2-closeout`):** `std/strings` and
`std/bytes` now have sections too, §18 and §19, appended for the same reason.
`std/regex` alone has none, and is not built.
Now §20 (2026-12-06, ADR 0066).

```nova
module std.net

pub record TcpStream { /* opaque */ }

pub async fn connect(addr: String) -> Result<TcpStream, IoError>

impl TcpStream {
    pub async fn close(self) -> Result<(), IoError>
    pub async fn read_timeout(self, max: Int, ms: Int) -> Result<Bytes, IoError>
}

impl Read for TcpStream { ... }
impl Write for TcpStream { ... }
```

`addr` is `"host:port"`, resolved through the identical mechanism
`std::net::TcpStream::connect` itself uses, taking the first resolved
address for a multi-address name (`crates/nova-runtime/src/net.rs`'s own
`resolve_addr`). `TcpStream` is written `{ /* opaque */ }` for the same
reason `File` is in §5: nothing outside this module should rely on its
shape, but it is not opaque to the language itself — it ships as
`TcpStream { fd: Int }`, an `Int` key into a runtime-owned table of open
sockets, not an OS socket handle. Nova has no field privacy, so
`TcpStream { fd: 9999 }`, naming no connection this module ever opened, is
ordinary, legal code; `close` is idempotent and any other operation on a
closed, stale, or forged handle is an ordinary `IoError { kind: Other }`,
never a panic — absence from the socket table is what closedness *is*,
identically to `File` in §5.

`read_timeout` has no `std/fs` analogue (nothing there takes a deadline), so
it ships as a second inherent method beside `close` rather than folded into
`Read`, which has no room for a third argument. It reports `TimedOut` if
`ms` milliseconds pass with nothing to read first; otherwise it behaves
exactly like `Read::read` below it, including EOF/short-read semantics — an
**empty** result is end of stream, and a **short** one is not.

`impl Read for TcpStream` and `impl Write for TcpStream` reuse §4's traits
unchanged — `read`/`write`/`flush`, the `Future<T>`-returning spelling those
trait methods already require. `Write::write` may write fewer bytes than
given — one non-blocking attempt, not a `write_all` loop — identically to
§4's own contract for the trait, and deliberately unlike `std/fs`'s
top-level, count-less, write-all `write` function in §5 (`File`'s own
`impl Write`, sharing this same trait, already carries the same
short-write contract `TcpStream` does here). `flush` always returns
`Ok(())` immediately, with no runtime call at all: one `write` call against
a `TcpStream` is already one unbuffered syscall, so there is no userspace
write buffer for a flush to push anything out of — the same reasoning
`std::io::Write for std::net::TcpStream` in Rust's own standard library
rests on.

**`connect`, `read`, `write`, and `read_timeout` genuinely suspend the
calling task rather than blocking the whole executor**, per §4's 2026-08-16
amendment and `docs/adr/0013-io-poller.md` — the property this module exists
to add. `close` and `flush` do not: `close` calls a plain status-returning
intrinsic with no `.await`, and `flush` never calls a runtime intrinsic at
all, for the reasons given above. `bind`/`accept`/`TcpListener` (a server
side), UDP, and Unix sockets are all named in §1's module-index line for
`std/net`, but none of the three is built by this section; each remains a
future increment's to add.


**AMENDED 2026-08-24 (branch `std-net-listener`): the paragraph above is now
partly false, and it overstated what §1 says even when it was written.**
(This read "two-thirds false" until the final whole-branch review. The
retracted sentence sets its own denominator — "none of the three is built"
over the server side, UDP and Unix sockets — and exactly one of the three
shipped, so the fraction was one third. No fraction is given now: the
sentence below names which of the three moved, which is the whole truth and
cannot go stale the way a ratio does. The stamp read 2026-08-23 for the same
reason it was wrong elsewhere — the amendment landed on the 24th.)
`bind`, `accept` and `TcpListener` shipped this increment; UDP and Unix
sockets remain unbuilt. And the claim that all three were "named in §1's
module-index line" was never right: that line reads
`std/net          TCP/UDP/Unix sockets`, which names UDP and Unix sockets
explicitly and leaves the server side implied by "TCP" alone.

The surface added, verbatim:

```nova
pub record TcpListener { fd: Int }

pub fn bind(addr: String) -> Result<TcpListener, IoError>
pub fn local_port(self) -> Result<Int, IoError>        // on TcpListener
pub async fn accept(self) -> Result<TcpStream, IoError>
pub async fn close(self) -> Result<(), IoError>        // on TcpListener
```

`accept` yields a `TcpStream` carrying the accepted fd, indistinguishable from
a connected one, so every `Read`, `Write`, `read_timeout` and `close` above
works on it unchanged. Three runtime intrinsics back it — `net_listen`,
`net_local_port` and `net_accept` — of which only `net_accept` suspends and so
has a poll function. `close` needed no fourth: the runtime removes a table
entry by key regardless of which kind it holds, so `TcpListener::close` calls
the same `net_close` a stream does.

**`bind` and `local_port` are plain `fn`, and that is a rule with one
deliberate exception.** Neither can suspend, so neither takes `async fn` —
forcing `.await` would misstate the cost. `TcpListener::close` is declared
`async fn` **anyway**, matching the `TcpStream::close` above it, because a
server closes both handles in sequence and a reader should not have to
remember which of two identically named socket methods needs `.await`. The
exception is named here rather than left for a reader to notice, because a
rule with a silent exception is worse than either.

**Two error collapses, both deliberate and neither distinguishable by kind.**
`IoErrorKind` has eight variants and **`AddrInUse` is not among them**, so an
address already in use — the most likely `bind` failure, and the first one a
user meets — arrives as `IoError { kind: Other }`, separable only by the
operating system's own `message` text. Wrong-kind access collapses the same
way: `read` on a listener fd, or `accept` on a stream fd, is `Other` too,
because one kind-checked table reports absent and wrong-kind through the same
`None`. Adding a variant is a wire-contract change across the runtime's `fail`
and `std/io`'s `io_error_kind_of` together, and was deliberately not made.

**What this increment did not do, each recorded rather than left silent.**
Concurrency is **not proven at scale**, which is narrower than what this
paragraph first claimed. It said "no fixture parks two sockets at once", and
this increment's own `tests/runtime/net_listener_accept.nova` falsifies that:
`accept` parks the server task on the listener, the spawned client's first
poll then parks on its own socket unconditionally — `platform_connect` folds
a synchronous loopback `connect` into would-block as well, so there is no
schedule in which the client settles without parking — and the executor
reaches its poller only once the ready queue has drained, so **two tasks are
parked on two sockets simultaneously on every run**. That is exactly what
shows the park path works at all. What stays unproven is **many** concurrent
connections: nothing adds `select`/`race`/`join_all`, and one socket wait per
task is enforced by **process abort** — staging two `Wait::Io` in a single
poll aborts — so a server needs at least two tasks and has no way to avoid
that. The
non-blocking mode of the listening and accepted sockets is pinned by
assertions that are **platform-conditional**: a kernel-calibrated probe
decides at run time whether the read-back observes what `std` actually sets,
and where it cannot, coverage falls back to the operation hanging. **A skip is
silent**, so on a platform where the probe declines, coverage of that property
is *unknown* rather than claimed. UDP and Unix sockets stay unbuilt, and
`IoErrorKind` gains no variant.

---

## 17. `std/process`

**Added 2026-10-05 (branch `examples-04-todo-cli`), numbered out of the
module-index order** for the reason §16's opening note gives. Of that index's
"spawn, env, args", only `args` ships, with an `exit`; `spawn` and `env` do not
exist.

```nova
// The program's arguments. Index 0 is the program itself: under
// `nova run [FILE] -- ARGS` it is FILE as written (`src/main.nova` when
// defaulted); in a built executable, whatever the OS reports.
pub fn args() -> Vec<String>

// Ends the process now with `code`, after flushing stdout. Running tasks are
// not joined. The OS truncates `code`: Unix keeps its low 8 bits.
pub fn exit(code: Int)
```

- `nova run [FILE] -- ARGS` passes ARGS to the program. Without `--`, `args()`
  is `[FILE]`.
- An argument that is not valid Unicode arrives with U+FFFD in place of its bad
  bytes.
- Both are glob-imported like every std module, and a program's own `args` or
  `exit` shadows them.
- Three `STD_ONLY` builtins back them, `process_arg_count`, `process_arg` and
  `process_exit`, so `STD_ONLY` grows from 78 to 81.
- See `docs/adr/0023-program-arguments.md`.

**Amended 2026-10-29 (branch `claude/loving-archimedes-frtf5q-50c`):**
`std/process` runs other programs and reads the environment (`docs/superpowers/specs/2026-10-26-phase-5-0-the-language-and-std-a-compiler-needs-design.md`
§5.7; `docs/adr/0050-the-std-a-compiler-needs.md`). In place of the index's
`spawn`, `run` and `status` are plain functions that block:

```nova
pub record ProcessOutput {
    pub status: Int,
    pub stdout: Bytes,
    pub stderr: Bytes,
}

pub fn run(program: String, args: [String]) -> Result<ProcessOutput, IoError>
pub fn status(program: String, args: [String]) -> Result<Int, IoError>
pub fn env(name: String) -> Option<String>
pub fn current_exe() -> Result<String, IoError>
```

- **`run`** starts `program` with `args`, its standard input empty, waits
  for it, and captures its standard output and error whole, reading both
  at once so neither pipe can stall the child. **`status`** does the same
  with the three streams inherited, after flushing the program's standard
  output, so what it printed before comes first. Both block the thread,
  executor included, though `std/fs` is `async`: a compiler's driver runs
  `clang` and waits.
- **`program`** is a path, or a name searched for on `PATH`, as Rust's
  `Command` does, `.exe` added on Windows. Each argument is passed as it
  is, with no shell; Rust's `Command` quotes it for Windows. The child
  inherits the environment and the working directory, less
  `NOVA_TEST_INDEX`: under `nova test` the running executable is a test
  binary that picks its test from it, so a test that runs `current_exe()`
  would start the same test again, without end; without it a test binary
  prints its list of tests and ends.
- **The status** is the exit code; a death by signal on Unix is
  `128 + signal`, as shells report it, so a child's panic, an abort, gives
  134. Windows always has a code.
- **Errors** follow `std/fs`'s mapping: a missing program is `NotFound`,
  one that cannot be run `PermissionDenied`. A program that runs and fails
  is not an error.
- **`env(name)`** is `None` when the variable is unset, its value is not
  UTF-8, or `name` is empty or holds `=` or NUL, which is not asked of the
  system. **`current_exe()`** is the running executable's path, `nova`
  itself under `nova run`; a path that is not Unicode is `InvalidData`.
- **The wire contract** is `std/fs`'s: six `STD_ONLY` builtins,
  `process_run(program, args, capture) -> Int`, a status code, then
  `process_take_status`, `process_take_stdout` and `process_take_stderr`,
  whose payload the runtime holds, as Rust bytes, until taken;
  `process_env(name) -> Bool` and `process_current_exe() -> Int`, whose
  text waits for `fs_take_string`; a failure's message waits for
  `fs_last_error_message`. `STD_ONLY` grows from 94 to 100.
- **The names are glob-imported** into every module, as `args` is, and a
  program's own `run`, `status`, `env` or `current_exe` shadows them,
  silently. The record is `ProcessOutput`, not `Output`.
- **Not built:** a `Command` builder with a working directory, an
  environment or standard input; asynchronous processes; processes on
  WASM (§11 of the spec).

---

## 18. `std/strings`

**Added 2026-10-06 (branch `phase-2-closeout`), numbered out of the
module-index order** for the reason §16's opening note gives. `std/strings`
shipped in Phase 2.2b
(`docs/superpowers/specs/2026-07-27-phase-2-2b-strings-design.md`) with no
section here. Its whole surface is one `impl String` block in
`std/strings/lib.nova`, glob-imported into every module.

**Amended 2026-10-26 (branch `claude/loving-archimedes-frtf5q-50`):**
`String + String` is a new `String`, `a` then `b`, and `s += t` follows, on
a local, a field or an element
(`docs/superpowers/specs/2026-10-26-phase-5-0-the-language-and-std-a-compiler-needs-design.md`
§3.6). It is a call of the runtime's concatenation, which copies both, so
appending in a loop is quadratic, as interpolation is; 5.0c's
`StringBuilder` is the linear way. `String + Char` and `String + Int` stay
errors, whose note suggests interpolation.

```nova
impl String {
    // Whether this is "". Cheaper than `len() == 0`, which decodes the
    // whole string.
    pub fn is_empty(self) -> Bool

    // The number of codepoints, not bytes. O(n).
    pub fn len(self) -> Int

    // The codepoints, in order. Index this array rather than calling
    // `char_at` in a loop.
    pub fn chars(self) -> [Char]

    // The codepoint at `i`, or `None` when `i` is outside `0..len()`,
    // negative indexes included.
    pub fn char_at(self, i: Int) -> Option<Char>

    // Codepoints `start..end`, `end` exclusive. Panics when `start` is
    // negative, `end` is past the end, or `start` is after `end`.
    pub fn slice(self, start: Int, end: Int) -> String

    // The codepoints in reverse order.
    pub fn reverse(self) -> String

    // Whether `self` begins with `prefix`, codepoint for codepoint. An
    // empty `prefix` always matches.
    pub fn starts_with(self, prefix: String) -> Bool

    // Whether `self` ends with `suffix`, codepoint for codepoint. An empty
    // `suffix` always matches.
    pub fn ends_with(self, suffix: String) -> Bool

    // The codepoint index of the first occurrence of `needle`, or `None`.
    // An empty `needle` is found at 0.
    pub fn index_of(self, needle: String) -> Option<Int>

    // Whether `needle` occurs anywhere in `self`. An empty `needle` always
    // does.
    pub fn contains(self, needle: String) -> Bool

    // The pieces between non-overlapping occurrences of `sep`, left to
    // right.
    pub fn split(self, sep: String) -> [String]

    // `parts`, with `self` between each two.
    pub fn join(self, parts: [String]) -> String

    // `self` without leading or trailing whitespace.
    pub fn trim(self) -> String

    // `self` without leading whitespace.
    pub fn trim_start(self) -> String

    // `self` without trailing whitespace.
    pub fn trim_end(self) -> String

    // `n` copies of `self`. Panics when `n` is negative.
    pub fn repeat(self, n: Int) -> String

    // Uppercase, by full Unicode case mapping.
    pub fn to_upper(self) -> String

    // Lowercase, by full Unicode case mapping.
    pub fn to_lower(self) -> String
}
```

- **Counting.** Every index and length is in codepoints, Unicode scalar
  values, never bytes: `"café".len()` is 4, though the string is 5 bytes.
  Nothing is grapheme-aware, so `reverse` separates a combining accent from
  its letter.
- **Cost.** Most methods decode the whole string into a `[Char]` first, so
  `char_at` is O(n), and calling it for each index is quadratic. Call
  `chars()` once and index the array. `index_of`, `contains` and `join` work
  on the bytes, in the runtime.
- **Out-of-range indexes.** `char_at` returns `None`, for a negative index
  too. `slice` panics instead, as `Vec::set` does, because an index that must
  be valid is the caller's bug. `slice(i, i)` gives "" for any `i` from 0 to
  `len()`.
- **`split`.** When `sep` does not occur, the result is one piece, the whole
  string. Adjacent, leading and trailing separators each give an empty piece;
  nothing is collapsed or trimmed. An empty `sep` splits into single
  codepoints, and `"".split("")` is `[]`.
- **`join` is called on the separator:** `",".join(parts)`, rather than
  being a free function glob-imported into every module.
- **Whitespace,** for the `trim` family, is an explicit list rather than
  Unicode's White_Space property: space, tab, line feed, carriage return,
  U+00A0, U+2002, U+2003 and U+3000. A string of only whitespace trims to "".
- **Case.** `to_upper` and `to_lower` use full Unicode case mapping, so the
  codepoint count can change: `"ß".to_upper()` is `"SS"`, and
  `"İ".to_lower()` is 2 codepoints.
- **Builtins.** Eight `STD_ONLY` builtins back the module: `str_len_chars`,
  `str_chars`, `str_from_chars`, `str_index_of`, `str_join`, `str_to_upper`,
  `str_to_lower` and `char_to_int`.
- **Tests.** `tests/runtime/strings.nova` runs under `nova run`,
  `nova build` and `NOVA_GC_STRESS=1` (`strings_run`,
  `strings_build_standalone`, `strings_under_gc_stress`). `slice`'s three
  panics and `repeat`'s each have their own test:
  `string_slice_negative_start_panics`, `string_slice_end_past_len_panics`,
  `string_slice_start_after_end_panics` and
  `string_repeat_negative_count_panics`.

**Amended 2026-10-29 (branch `claude/loving-archimedes-frtf5q-50c`):**
`std/strings` gains a builder, byte access, number parsing and
`string_from_chars`
(`docs/superpowers/specs/2026-10-26-phase-5-0-the-language-and-std-a-compiler-needs-design.md`
§5.1 to §5.3), each in the module's one `impl String` block but the free
function and the record:

```nova
impl String {
    pub fn byte_len(self) -> Int
    pub fn byte_at(self, i: Int) -> Int
    pub fn byte_slice(self, start: Int, end: Int) -> String
    pub fn parse_int(self) -> Option<Int>
    pub fn parse_int_radix(self, radix: Int) -> Option<Int>
    pub fn parse_float(self) -> Option<Float>
}
pub fn string_from_chars(cs: [Char]) -> String

pub record StringBuilder { /* private: parts: Vec<String>, bytes: Int */ }
impl StringBuilder {
    pub fn new() -> StringBuilder
    pub fn push(mut self, s: String)
    pub fn push_char(mut self, c: Char)
    pub fn byte_len(self) -> Int
    pub fn is_empty(self) -> Bool
    pub fn clear(mut self)
    pub fn to_string(self) -> String
}
impl Display for StringBuilder
```

- **Bytes, in constant time.** These three count bytes, unlike every other
  index here. The std-only builtin `str_as_bytes` reads a `String` as a
  `Bytes`, a register move, since the two share one layout and neither
  changes, so they are `Bytes`' builtins on the string's own bytes.
  `byte_at` panics past the end, and `byte_slice` when a bound is out of
  range, `start > end`, or a bound falls inside a character; neither
  allocates an `Option`.
- **Numbers.** `parse_int` takes an optional sign and one or more ASCII
  digits, nothing else, and is `None` outside `Int`'s range, its least
  value included as text. `parse_int_radix` is the same in radix 2 to 36,
  letters of either case, no prefix, and panics on any other radix.
  `parse_float` takes the text Rust's `f64::from_str` takes, `inf`,
  `infinity` and `nan` in any case included, and gives its value: the
  std-only builtin `str_is_float` says whether, and `str_to_float` what.
- **`StringBuilder`.** `push` is a `Vec` push, constant time amortised;
  `to_string` copies the parts into an array of their count, then joins
  them in one copy through `str_join`, so building n bytes is linear,
  where `+` or interpolation in a loop is quadratic. It leaves the builder
  as it was. `byte_len` is kept as parts are pushed; there is no `len`,
  which would count characters by walking every part.
- **Builtins.** `str_as_bytes`, `str_is_float`, `int_to_char` and
  `float_to_bits` join the module's `STD_ONLY` builtins.

---

## 19. `std/bytes`

**Added 2026-10-06 (branch `phase-2-closeout`), numbered out of the
module-index order** for the reason §16's opening note gives. `std/bytes`
shipped on 2026-08-12
(`docs/superpowers/specs/2026-08-12-byte-type-design.md`) with no section
here. It is the index's "immutable byte buffers": no method changes a
`Bytes`, and `slice` and `concat` return new ones.

```nova
impl Bytes {
    // The number of bytes. `Bytes` has no encoding, so this is never a
    // character count.
    pub fn len(self) -> Int

    // These bytes as a `String`, or `None` when they are not valid UTF-8.
    pub fn to_string(self) -> Option<String>

    // The byte at `i`, as an `Int` in `0..=255`, or `None` when `i` is
    // outside `0..len()`, negative indexes included.
    pub fn byte_at(self, i: Int) -> Option<Int>

    // The bytes `start..end`, `end` exclusive, with both bounds clamped to
    // `0..=len()`. Bounds that cross give empty bytes. Never panics.
    pub fn slice(self, start: Int, end: Int) -> Bytes

    // These bytes followed by `other`'s.
    pub fn concat(self, other: Bytes) -> Bytes

    // Each byte as an `Int` in `0..=255`.
    pub fn to_ints(self) -> [Int]

    // The index of the first occurrence of `needle`, or `None`. An empty
    // `needle` is found at 0.
    pub fn index_of(self, needle: Bytes) -> Option<Int>

    // Whether `needle` occurs anywhere in these bytes.
    pub fn contains(self, needle: Bytes) -> Bool
}

// A `Bytes` holding `s`'s UTF-8 bytes.
pub fn bytes_from_string(s: String) -> Bytes

// A `Bytes` holding each element of `ints` as one byte. Aborts the process
// when an element is outside `0..=255`.
pub fn bytes_from_ints(ints: [Int]) -> Bytes

// Equal when both hold the same bytes in the same order.
impl Eq for Bytes {
    fn eq(self, other: Bytes) -> Bool
}
```

- **Representation.** A `Bytes` value has `String`'s representation, one GC
  object with its bytes inline, but carries no encoding guarantee. Nothing
  converts between the two implicitly: `to_string` and `bytes_from_string`
  are the ways across.
- **`slice` clamps where `String::slice` panics.** A `Bytes` length often
  comes from outside the program, such as a file's contents, so a bad bound
  gives a shorter result rather than ending the process. The byte-type design
  keeps the difference on purpose, and records the inconsistency between the
  two as debt to revisit.
- **Indexes.** `byte_at` returns `None` out of range, for a negative index
  too, as `String::char_at` does.
- **`bytes_from_ints`** aborts with `nova: panic: nova_rt_bytes_from_ints:
  element out of range 0..=255` on a value outside the range.
- **`Bytes` is a compiler-owned type name:** declaring `record Bytes` is
  `E0089`.
- **Builtins.** Ten `STD_ONLY` builtins back the module: `bytes_len`,
  `bytes_is_utf8`, `bytes_to_string_unchecked`, `bytes_at`, `bytes_slice`,
  `bytes_concat`, `bytes_to_ints`, `bytes_from_string_intrinsic`,
  `bytes_from_ints_intrinsic` and `bytes_eq`. The two free functions call the
  `_intrinsic` builtins because a builtin of their own name would collide
  with them (`E0002`).
- **Tests.** `tests/runtime/bytes_api.nova` runs under `nova run`,
  `nova build` and `NOVA_GC_STRESS=1` (`bytes_api_run`,
  `bytes_api_build_standalone`, `bytes_api_under_gc_stress`). The other
  end-to-end tests are `bytes_basics_run`,
  `bytes_from_ints_rejects_a_value_above_the_range`,
  `bytes_from_ints_rejects_a_value_below_the_range` and
  `bytes_reserved_declaration_is_rejected`.

**Amended 2026-10-21 (branch `claude/loving-archimedes-frtf5q-47`):**
`Bytes::to_hex(self) -> String` writes bytes as hexadecimal, two lower-case
digits each, and `bytes_from_hex(s: String) -> Option<Bytes>` reads them
back, taking the digits in either case and returning `None` for an odd
length or any other character. Both are written in Nova, with no builtin,
on both targets; `tests/runtime/bytes_hex.nova` runs natively, under
`NOVA_GC_STRESS=1`, and in the WASM gate
(`docs/superpowers/specs/2026-10-21-phase-4-7-fullstack-blog-design.md` §5;
ADR 0046).

---

## 20. `std/regex`

**Added 2026-12-06 (branch `claude/loving-archimedes-frtf5q-64`), numbered
out of the module-index order** for the reason §16's opening note gives.
`std/regex` is regular expressions written in Nova, a parser, a compiler
and a Pike VM in `std/regex/lib.nova`, with no builtin and no runtime
function, on both targets and in the playground
(`docs/superpowers/specs/2026-12-05-phase-6-4-std-regex-design.md`; ADR
0066). In place of the index's "PCRE-compatible" it takes a documented
subset of Perl's syntax as Rust's `regex` crate reads it.

```nova
// A compiled pattern, checked once, then matched against any number of texts.
pub record Regex { /* private: the pattern, the program, the group names */ }
impl Regex {
    // Compiles `pattern`, or returns a `RegexError` saying what is wrong and where.
    pub fn new(pattern: String) -> Result<Regex, RegexError>
    // `text` with every character a pattern gives a meaning escaped.
    pub fn escape(text: String) -> String
    // The pattern this `Regex` was compiled from, as given.
    pub fn as_str(self) -> String
    // Whether the pattern matches anywhere in `text`.
    pub fn is_match(self, text: String) -> Bool
    // The first match in `text`, or `None`.
    pub fn find(self, text: String) -> Option<Match>
    // Every match in `text`, left to right, none overlapping another.
    pub fn find_all(self, text: String) -> [Match]
    // The first match in `text` with its groups, or `None`.
    pub fn captures(self, text: String) -> Option<Captures>
    // Every match in `text` with its groups, left to right.
    pub fn captures_all(self, text: String) -> [Captures]
    // `text` with its first match replaced by `replacement`, its `$` forms expanded.
    pub fn replace(self, text: String, replacement: String) -> String
    // `text` with every match replaced by `replacement`, as `replace` does one.
    pub fn replace_all(self, text: String, replacement: String) -> String
    // The pieces of `text` between the matches, left to right.
    pub fn split(self, text: String) -> [String]
}

// A match: where it starts and ends, in characters, and the text it covers.
pub record Match { /* private: start, end, text */ }
impl Match {
    // The index of the match's first character in the text, from 0.
    pub fn start(self) -> Int
    // The index just past the match's last character.
    pub fn end(self) -> Int
    // The text the match covers.
    pub fn text(self) -> String
}

// A match with its groups: group 0 is the whole match, then each `(` in order.
pub record Captures { /* private: each group's match, the names */ }
impl Captures {
    // Group `i`'s match, or `None` if it did not take part or does not exist.
    pub fn get(self, i: Int) -> Option<Match>
    // The match of the group named `name`, or `None`, as `get`.
    pub fn name(self, name: String) -> Option<Match>
    // The number of groups, group 0 included.
    pub fn len(self) -> Int
}

// The error `Regex::new` returns for a pattern it does not accept.
pub record RegexError {
    // What is wrong, such as `unclosed group`; the words may change in any release.
    pub message: String,
    // Where in the pattern the problem was found, in characters from 0.
    pub at: Int,
}
```

- **Importing.** A program imports the module, as it imports `ui`; it is
  glob-imported into no module. `import regex::{Regex}` binds the names it
  lists, and is the form the documentation shows first: `import regex`
  binds every public name, `Regex`, `Match`, `Captures` and `RegexError`,
  and a module that also has an item or another import of one of those
  names, or of a name a later release adds, stops building with E0002
  (`docs/stability.md`). The name `regex` is std's, as `dom` and `ui` are:
  a project module of that name that an `import` reaches is E0093, and
  `nova new regex`, a package named `regex` and a dependency of that name
  are refused.
- **Syntax.** A pattern is read character by character, every character a
  Unicode scalar value:

  | Form | Meaning |
  |---|---|
  | any other character | itself: whitespace and `#` too, as there is no verbose mode, and `]` and `}` outside a class |
  | `\.`, `\\`, `\ `, `\#` | a `\` before an ASCII character that is not a letter, a digit, `<` or `>` stands for that character |
  | `\a` `\f` `\t` `\n` `\r` `\v` | U+0007, U+000C, U+0009, U+000A, U+000D, U+000B |
  | `\x7F`, `\x{1F600}` | the character of that hexadecimal value, two digits, or one or more in braces; a scalar value |
  | `.` | any character but `\n`; under `s`, any character |
  | `[abc]`, `[a-z]`, `[^,]` | a class: its characters and ranges, or, after `^`, every other character; the escapes and Perl classes may stand inside; `-` first or last, and `]` first, are literal; a range's first end is not after its second |
  | `\d` `\w` `\s`, `\D` `\W` `\S` | `[0-9]`, `[0-9A-Za-z_]`, `[\t\n\v\f\r ]`, and each one's complement over every character |
  | `^`, `$` | the text's start and end; under `m`, also just after and just before each `\n` |
  | `\A`, `\z` | the text's start and end, whatever the flags |
  | `\b`, `\B` | where one side is an ASCII word character and the other is not, the text's ends counting as not; and where both sides agree |
  | `*`, `+`, `?` | 0 or more, 1 or more, 0 or 1, greedy; lazy with a `?` after |
  | `{n}`, `{n,}`, `{n,m}` | exactly `n`, at least `n`, `n` to `m`: counts of 0 to 1,000, written without spaces; lazy with a `?` after; a `{` always starts one |
  | `(...)` | a group that captures, numbered from 1 by its `(` |
  | `(?<name>...)`, `(?P<name>...)` | a group that captures, with a name: an ASCII letter or `_`, then letters, digits and `_`; each name once |
  | `(?:...)` | a group that captures nothing |
  | `(?ims-ims)`, `(?ims-ims:...)` | the flags `i` (ASCII case-insensitive), `m` (multi-line anchors) and `s` (`.` matches `\n`) set, or cleared after `-`, from there to the end of the enclosing group, across later `\|` branches, or for the group alone |
  | `x\|y` | `x` or `y`, `x` preferred; a branch may be empty |

  A quantifier may follow any atom but a flag group, an anchor included.
  `Regex::escape` puts a `\` before each of `\ . + * ? ( ) | [ ] { } ^ $ #
  & - ~`, as Rust's crate does, so the pattern matches the text alone.
- **Reserved forms.** Each form the subset leaves out is an error that
  names it, so it can be added later without changing what a pattern
  that compiles means: backreferences, `\0` to `\9`, `\k<n>`, `\g1` and
  `(?P=n)` (`backreferences are not supported`); look-around, `(?=`,
  `(?!`, `(?<=` and `(?<!` (`look-around, including look-ahead and
  look-behind, is not supported`); atomic groups, `(?>...)` (`atomic groups
  are not supported`); possessive quantifiers, `a*+`, `a++`, `a?+` and
  `a{2}+` (`possessive quantifiers are not supported`); a quantifier after
  a quantifier, `a**` (`a quantifier cannot follow another quantifier`);
  recursion, `(?R)`, `(?1)`, `(?+1)`, `(?-1)`, `(?&n)` and `(?P>n)`
  (`recursion is not supported`); conditionals, `(?(1)a)` (`conditionals
  are not supported`); comments, `(?#...)` (`comments (?#...) are not
  supported`); verbose mode, `(?x)` (`verbose mode (?x) is not
  supported`); any other flag, such as `(?U)` (`the flag U is not
  supported; the flags are i, m and s`); Unicode classes, `\pL`,
  `\p{Greek}` and `\P{L}` (`Unicode classes are not supported`); special
  word boundaries, `\b{start}` (`special word boundaries are not
  supported`); POSIX classes, `[[:alpha:]]` (`POSIX classes such as
  [:alpha:] are not supported`); a `[` inside a class (`nested classes are
  not supported; escape the [ as \[`); class set operations, `&&`, `--`
  and `~~` (`class set operations (&&, --, ~~) are not supported`); and
  every other escape, such as `\G`, `\Z`, `\K`, `\R`, `\X`, `\h`, `\e`,
  `\u`, `\<` and `\>` (`unrecognized escape sequence`).
- **Semantics.** Leftmost-first: of the matches that start leftmost, the
  one the pattern prefers, an alternation's first branch that matches, a
  greedy quantifier's longest and a lazy one's shortest, in the order an
  engine that backtracks tries them, as Perl and PCRE do, not POSIX's
  leftmost-longest, but for one class: an iteration of a repetition that
  matches the empty text is skipped and the next alternative tried, as
  Rust's crate and RE2 do, where Perl and PCRE end the repetition, so
  `(a*|b)*` on `aab` matches `0..3` here and `0..2` in Perl and PCRE.
  Rust's crate departs from that order where an alternation's branches
  share a first part that can match in more than one way: `a?ab|a?bc` on
  `abc` gives `0..2` here, `0..3` there.
  **Without `m`, `$` matches only at the text's end,** not before a final
  `\n` as PCRE's does: Rust's and RE2's reading. A group that took part
  holds where it last matched, so in `(a)*` on `aa` group 1 is `1..2`; one
  that did not is `None`. Successive matches, those of `find_all`,
  `captures_all`, `split` and `replace_all`, follow Rust's rule: each
  search starts where the last match ended, and an empty match where the
  last one ended is skipped, the search going on one character later, so
  `a*` on `baaa` gives `0..0` and `1..4`, and `""` on `ab` gives `0..0`,
  `1..1` and `2..2`. Assertions see the whole text: a later search's `^`
  does not match at its start.
- **Unicode.** `\d`, `\w`, `\s` and `\b` are ASCII, and `(?i)` folds the
  ASCII letters alone, a class folded before it is negated, so `(?i)[^a]`
  matches neither `a` nor `A`. Every other character matches only itself:
  `(?i)é` does not match `É`, `(?i)k` does not match U+212A, and `\w` does
  not match `é`, where Rust's crate, by Unicode, would. A non-ASCII
  character in a pattern, a class or a range is one character, and no
  match splits one.
- **Offsets.** A `Match`'s `start` and `end` and a `RegexError`'s `at`
  count characters, as every index of `std/strings` does (§18); `end` is
  exclusive. A `Match` holds its text, so `text()` needs no `slice`, which
  decodes the whole string.
- **`split`** gives the text before the first match, between each two and
  after the last, each kept even when empty, as Rust's crate does:
  `\s*,\s*` on `a , b,` gives `["a", "b", ""]`, `,` on `""` gives `[""]`,
  and `""` on `ab` gives `["", "a", "b", ""]`. It differs from
  `String::split` (§18) on an empty separator, where `"ab".split("")` gives
  `["a", "b"]` and `"".split("")` gives `[]`.
- **Replacement.** In `replace`'s and `replace_all`'s `replacement`, `$1`
  and `${1}` stand for group 1's text, `$name` and `${name}` for the named
  group's, `$0` for the whole match, and `$$` for one `$`. A reference
  without braces is the longest run of ASCII letters, digits and `_` after
  the `$`, so `$1a` names a group `1a`, and `${1}a` is group 1 then `a`;
  `${+1}` is group 1, as Rust reads it. A group that does not exist or
  took no part, and a name no group has, give the empty text; an unclosed
  `${`, and a `$` before any other character or at the end, stand for
  themselves. No replacement is an error: these are Rust's crate's rules.
  **In a normal string, `${` starts an interpolation:** `"${1}"` is the
  string `1`, and `"${name}"` interpolates a variable `name` or fails with
  E0001. Write a braced form in a raw string, `r"${m}/${y}"`; the forms
  without braces, such as `"$2/$1"`, mean the same in either.
- **Errors.** `Regex::new` stops at the first problem it finds and returns
  `RegexError`: `message` says what is wrong, in Rust's crate's words for
  the mistakes the two share (`unclosed group`, `unopened group`,
  `repetition operator missing expression` and the like) and in Nova's
  own for the reserved forms and the limits; `at` is the index, in
  characters, of the character the problem is about, such as the `(` of a
  group never closed. The words are outside the stability promise and may
  change in any release; `tests/runtime/regex_errors.stdout` holds every
  one. `RegexError` has no `kind`, and, as no std error does, implements
  neither `Display` nor `Debug`.
- **Limits.** Groups nest at most 128 deep: the 129th open `(` is `groups
  nest too deeply: the limit is 128`. A count is at most 1,000: `a{1001}`
  is `repetition count too large: the limit is 1,000`, at its first digit,
  however many digits follow. A pattern compiles to at most 10,000
  instructions: past it, `the pattern is too large: it compiles to more
  than 10,000 instructions`, at the start of the smallest part past the
  cap. Sizes are known before anything is emitted, so
  `(?:(?:a{1000}){1000}){1000}` is refused at once. Realistic patterns
  compile to tens or hundreds of instructions; only counted forms reach
  thousands. `Regex::new` returns an error for every pattern it refuses
  and never panics on one.
- **Time and memory.** Matching takes time linear in the text: one search,
  as `is_match`, `find` and `captures` run, takes time proportional to the
  pattern's compiled size times the text's length, whatever the pattern,
  since no path is ever tried twice; `(a+)+$` on 100,000 `a`s and a `!`
  takes milliseconds. `find_all`, `captures_all`, `split` and
  `replace_all` run one search per match, and a search may read to the
  text's end before it settles on a match near its start, so they can
  take time proportional to the number of matches times the text's length
  (`.*[^A-Z]|[A-Z]` on `AAAA`, Rust's own caveat). `captures` keeps two
  positions per group for each path it follows, so on a pattern with many
  groups it can take up to about 12 times as long as `find`, as it did at
  the 10,000-instruction cap. This is how the engine behaves, not a
  promise of speed (`docs/stability.md`). Each call allocates its working
  arrays once, before its first step, about the program's size times the
  positions it keeps (up to about 10 MB for `captures` at the cap), and
  nothing in its step loop; the text is walked by its UTF-8 bytes, never
  decoded whole. On WASM a synchronous `main` never collects (ADR 0040),
  so a loop of calls there grows by each call's arrays; an `async fn main`
  that yields lets the collector run.
- **Targets.** Both, the same module, with no builtin; and the
  playground, whose ninth example, "Regular expressions", is
  `tests/runtime/regex_tour.nova`. Every program checks the module, as it
  checks every std module, imported or not; only a program that calls it
  emits its code.
- **Tests.** The goldens `regex_syntax`, `regex_semantics`, `regex_api`,
  `regex_replace`, `regex_errors`, `regex_limits`, `regex_linear` and
  `regex_tour` in `tests/runtime/` run under `nova run`, `nova build`,
  `--release` and `--target wasm` under Node, `regex_linear` within a time
  bound (`regex_linear_runs_within_its_bound`).
  `crates/nova-cli/tests/regex_oracle.rs` compares every operation's
  answers with those of the `regex` crate 1.13.1, a dev-dependency, on a
  corpus drawn from fixed seeds, natively and under Node.
  `regex_searches_a_long_text_in_a_synchronous_main_within_memory` searches
  2,000,000 characters in a synchronous `main` on WASM, and std's
  documentation tests run the module's examples.
