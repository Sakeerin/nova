# ADR 0019 — The offset-table intrinsic boundary for `std/http`, and why hyper does not drive the server

**Numbering:** confirmed against `docs/adr/`'s actual contents rather than
trusted from the plan — `0001` through `0018` all exist with no gap, so
`0019` is next.

## Status

Accepted (2026-09-01). The `std/http` request-parsing increment, branch
`std-http-parsing`
(`docs/superpowers/specs/2026-09-01-std-http-request-parsing-design.md`).

**Amended 2026-09-02 (same branch, final fix wave): two corrections in
section 5, and one new consequence, none reversing a decision.** Section 5's
body-accumulation figures stated their bound in the wrong direction -- "up
to 256 concatenations" reads as a ceiling, and it is a floor, since a peer
handing back fewer bytes than asked for on any read only raises the count,
never lowers it. Separately, `read_request`'s body loop no longer reads a
fixed 4096 bytes per call: it now asks for exactly what is still wanted,
which removes the amplification from the common case while leaving the
worst case section 5 describes unchanged. Both are dated notes at the end of
section 5, not rewrites of the paragraph they correct, following this file's
own citation of the project's convention in its Consequences section below.
And a consequence neither this ADR nor the design spec named before this
review: neither `read` call in `read_request` carries a timeout. That is now
its own bullet in Consequences; the design spec carries the same disclosure
in its own section 6.

**Amended 2026-09-03 (branch `phase-2-gate-benchmark`, a separate later
increment): `docs/benchmarks/` now exists, which two sentences below still
deny.** No decision in this ADR moves. The corrections are inline, at the
Context section and at the Consequences bullet naming position 10, where the
stale sentences live.

**Amended 2026-09-03 (branch `std-crypto-hashes-hmac-random`, a separate later
increment again, sharing a date with the one above and told apart by branch):
`std/crypto` has started, so the Consequences bullet calling position 12 the
one Phase 2 module group this tree has not started is stale.** No decision in
this ADR moves. The correction is inline, at that bullet. The Context
section's own sentence about position 12 needs none: it is scoped to its
moment — "untouched here" — and stays true of the increment it describes.

## Context

`std/http` is Phase 2 position 10 of the thirteen listed in
`nova-spec/00-MASTER-SPEC.md` §3, and going into this increment it was one of
two module groups with nothing built — no `std/http/`, no HTTP-shaped
dependency in `Cargo.lock`. The other, `std/crypto` at position 12, is
untouched here and nothing in the Phase 2 gate depends on it. Position 11,
`std/json`, already shipped ahead of position 10
(`docs/adr/0018-std-json-scope-and-build-order.md`); this increment does not
reopen that ordering, it fills the gap ADR 0018 left recorded as "unstarted
and unblocked."

The gate itself is `examples/05-json-api` serving 10k+ req/sec
(`nova-spec/00-MASTER-SPEC.md:245`). Nothing in that chain exists yet — the
example isn't written and `docs/benchmarks/` doesn't exist — because the
piece everything else waits on, an HTTP/1.1 server that can parse a request
and write a response, did not exist either. This increment supplies that
piece: request-head parsing, backed by one runtime intrinsic, and response
serialisation, backed by none.

[Amended 2026-09-03, branch `phase-2-gate-benchmark`: `docs/benchmarks/` now
exists — its procedure is `docs/benchmarks/README.md` and its first recorded
number is `docs/benchmarks/http-fixed-response.md`, 11,940.0 req/sec against
`std/http`'s read-and-parse path, on one host and one run, excluding response
serialisation, on the Cranelift backend rather than the optimising LLVM one,
and against a one-header bodyless request; see
`docs/benchmarks/http-fixed-response.md` and `docs/benchmarks/README.md` for
what that figure does and does not cover. `examples/05-json-api` still does
not exist, so the gate itself is still unwritten regardless.]

[Amended 2026-09-10, branch `examples-05-json-api`: `examples/05-json-api` now
exists, so the marker above's closing clause — "the gate itself is still
unwritten regardless" — no longer holds. It was measured on 2026-09-10 at
**455.5 req/sec** against `/users` at a ten-user collection, on the Cranelift
backend with the release runtime profile; `00-MASTER-SPEC.md` §3's Phase 2 gate
asks for 10k+, so **the gate is still not reached** and nothing here claims it
is. That figure and the 11,940.0 above are **not comparable**:
`docs/benchmarks/server.nova` builds its response bytes once outside the accept
loop and the example builds every response from current state. See
`examples/05-json-api/BENCHMARK.md`.]
[Amended 2026-09-11: the 455.5 req/sec figure the marker above reports is
WITHDRAWN. That run measured a binary built by a debug `nova`, so the debug
runtime was linked -- the hazard `docs/benchmarks/README.md` names in its own
verdict table, in a procedure that had no step checking it. The stale binary
was still on disk and was re-measured at 258.9 and 386.7 req/sec, beside 2364.8
for the same source built by the release `nova`; a 2x2 over profile and source
revision established that binary size is a pure function of the `nova` profile.
Corrected, one fresh server process per data point: 1875.2 to 3108.5 req/sec at
ten users over six fresh-process runs, median 2328.2, with twelve
release-runtime runs in all spanning 1769.6 to 3108.5 -- short of 10k+ by
roughly 3x to 5x
rather than twenty-two. **The gate is still not reached and nothing here claims
it is.** Response construction is about a third of per-request cost rather than
the 7.6% the earlier record derived, so that record's advice against optimising
the body builder inverts. What this marker does NOT change: the incomparability
of the 11,940.0 figure, which holds for the reason already given; and the
refutation of quadratic accumulation, which is now supported from a second
direction, the isolated per-byte cost being flat across a factor of eight in
collection size. See `examples/05-json-api/BENCHMARK.md`. Wording above left as
written and superseded by this marker rather than edited, the convention this
file follows.]
[Amended 2026-09-12 (branch `remeasure-after-fast-path`): the
1875.2-to-3108.5 figure above is re-measured against a binary built from
`stringify`'s scalar fast path, shipped on a separate, earlier branch. One
fresh process per point, `json-api.exe` at 690,688 bytes (690,176 before),
equivalence re-checked first (all nine exchanges still match): 2868.2 to
3392.4 req/sec at ten users, short of 10k+ by roughly 2.9x to 3.5x rather
than 3x to 5x. What that change did to the server's own per-request cost,
and how it compares with the saving measured inside `users_json`, is
reported in `examples/05-json-api/BENCHMARK.md` and deliberately not
restated here: it is a comparison whose size depends on which readings each
side is drawn from, and repeating it in every record is how it would go
stale in every record. The gate is still not
reached and nothing here claims it is. See
`examples/05-json-api/BENCHMARK.md`. Wording above left as written and
superseded by this marker rather than edited, the convention this file
follows.]
[Amended 2026-10-02 (gate-remeasure): remeasured on `main` at `5efcc2e`
with the four-cell method of 2026-09-11. Pooled as above it is 8424.0 to
10382.4 req/sec at ten users, straddling 10k+. Split by pinning, it is
unpinned 10250.0 to 10382.4, above 10k by a thin margin on two readings,
and pinned 8424.0 to 8520.1, below. The ratio against Bun is 0.70 to 0.81,
still short of 1.0, so the gate is not met under any reading that counts
it. See `examples/05-json-api/BENCHMARK.md`, "AMENDMENT 2026-10-02
(gate-remeasure)".]
[Amended 2026-10-02 (gate-remeasure-2): remeasured on `main` at `cdaea7e`
with the same four-cell method, three replicates per cell. All six readings
clear 10k+ at ten users: pinned 10986.5 to 12403.2 req/sec, unpinned
10768.5 to 12126.4. The ratio against Bun is 0.854 to 0.976 unpinned, short
of 1.0, and 0.715 to 1.334 pinned, straddling it, so the gate is still not
met under any reading that counts it. See
`examples/05-json-api/BENCHMARK.md`, "AMENDMENT 2026-10-02 (gate-remeasure-2)".]
[Amended 2026-10-02 (gate-remeasure-3): remeasured on `main` at `012ca55`
with the same four-cell method. All six readings clear 10k+ at ten users, on
a run where every cell, Bun's included, ran much faster than before: pinned
17682.5 to
18528.1 req/sec, unpinned 17400.4 to 20014.4. The ratio against Bun is 0.886
to 0.993 pinned, short of 1.0, and 0.891 to 1.076 unpinned, straddling it,
so the gate is still not met under any reading that counts it. See
`examples/05-json-api/BENCHMARK.md`, "AMENDMENT 2026-10-02 (gate-remeasure-3)".]
[Amended 2026-10-03 (gate-remeasure-4): remeasured on `main` at `7f2b85e`
with the same four-cell method, six rounds per cell. All twelve Nova
readings clear 10k+ at ten users: pinned 12010.9 to 14557.6 req/sec,
unpinned 13200.4 to 15506.7. The ratio against Bun is 0.708 to 1.334
pinned and 0.822 to 1.279 unpinned, both straddling 1.0, so the gate is
still not met under any reading that counts it. See
`examples/05-json-api/BENCHMARK.md`, "AMENDMENT 2026-10-03 (gate-remeasure-4)".]

[Amended 2026-10-03 (gate-remeasure-5): the first run judged under
`docs/adr/0021-gate-ratio-paired-rounds.md`, on `main` at `1972b37`. All
24 Nova readings clear 10k+ at ten users: pinned 13086.8 to 25031.1
req/sec, unpinned 13463.0 to 24419.0. The ratio against Bun is
inconclusive: Nova cleared the 1.0547 byte margin in 8 of 12 pinned
rounds, where 10 are needed, though it was faster in plain req/sec in all
12. So the gate is still not met under any reading that counts it. See
`examples/05-json-api/BENCHMARK.md`, "AMENDMENT 2026-10-03 (gate-remeasure-5)".]

[Amended 2026-10-03 (gate-remeasure-6): the second run judged under
`docs/adr/0021-gate-ratio-paired-rounds.md`, on `main` at `b24379e`. All
24 Nova readings clear 10k+ at ten users: pinned 14455.1 to 22200.2
req/sec, unpinned 14589.1 to 22089.4. The ratio against Bun is
inconclusive: Nova cleared the 1.0547 byte margin in 7 of 12 pinned
rounds, where 10 are needed. So the gate is still not met under any
reading that counts it. See `examples/05-json-api/BENCHMARK.md`,
"AMENDMENT 2026-10-03 (gate-remeasure-6)".]

[Amended 2026-10-04 (gate-remeasure-7): the third run judged under
`docs/adr/0021-gate-ratio-paired-rounds.md`, on `main` at `6fda78b`. All
24 Nova readings clear 10k+ at ten users: pinned 14198.0 to 16277.5
req/sec, unpinned 15128.3 to 16301.7. The ratio against Bun is met:
Nova cleared the 1.0547 byte margin in all 12 pinned rounds, where 10
are needed. So, on this host, the gate is met under either of its
statements. See `examples/05-json-api/BENCHMARK.md`, "AMENDMENT 2026-10-04 (gate-remeasure-7)".]

Two design questions had to be answered before any Nova code could be
written, and both are architectural rather than local to `std/http`: how a
parsed request head crosses the Rust/Nova boundary, and whether the
project's own stated plan for that boundary — hyper — is actually available
on this runtime. Neither answer is obvious from the spec text alone; both
were measured against this tree.

## Decision

### 1. One intrinsic, and the table it returns

```
http_parse_request(buf: Bytes) -> [Int]
```

is the only new intrinsic this increment adds. It parses an HTTP/1.1 request
head out of a caller-owned buffer and returns a flat table of **byte offsets
into that same buffer** — no bytes copied, nothing allocated on the Rust
side beyond the returned array, and no state held between calls. The
encoding, stated exactly (`crates/nova-runtime/src/http.rs`,
`nova_rt_http_parse_request`'s own doc comment; pinned from the Rust side by
`parses_a_request_with_two_headers` and from the Nova side by
`tests/runtime/http_offsets.nova`):

```
[0]  status
[1]  method_start   [2]  method_len
[3]  path_start     [4]  path_len
[5]  minor_version                     (0 or 1, for HTTP/1.0 vs 1.1)
[6]  header_count   = n
[7 .. 7+4n)         four Ints per header, in wire order:
                      name_start, name_len, value_start, value_len
[7+4n]              body_start
```

`status` is `0` for a complete head, `1` for a partial one (the caller reads
more bytes and calls again), and negative for an error — the value is the
negation of an error kind, so the set of kinds can grow without changing the
table's shape. **On any non-zero status the array has length 1** and carries
nothing else. That is deliberate: a caller who forgets to check `status`
before reading an offset indexes out of bounds and fails loudly, rather than
reading whatever the last field of a differently-shaped table happens to
hold and treating it as a plausible offset. All offsets are byte offsets
from the start of `buf`; `body_start` points just past the terminating
CRLF CRLF, and the body's *length* is deliberately not in the table — it
comes from `Content-Length`, a header the caller has to read and validate
against its own limits regardless, so the table does not duplicate that
work.

This is the first intrinsic in the project to hand back a structured table
rather than a scalar or a single value, and the properties above are what a
future one in the same shape should copy: offsets into the caller's own
buffer rather than copies, so nothing has to be freed; no state held on the
Rust side between calls, so there is nothing to leak; a status word first,
checked before anything else in the table is read; and a length-1 array on
any non-zero status, so a caller that skips the check fails immediately
rather than reading garbage that happens to look like an offset. Whether
this is the *only* other intrinsic shaped this way is left for a reader to
check against the current `Builtin` roster rather than asserted here as a
closed count; the allocation choice in §3 below matches one specific
sibling, `nova_rt_bytes_to_ints`, which is a narrower and checkable claim.

**Amended 2026-12-10 (branch `claude/loving-archimedes-frtf5q-65a`, ADR
0067):** a second intrinsic takes this shape, for 6.5a's client:
`http_parse_response(buf: Bytes) -> [Int]`, the response head's twin of
`http_parse_request`, over `httparse::Response`, beside it in
`crates/nova-runtime/src/http.rs`, with the properties above: offsets into
the caller's buffer, nothing copied, no state, `extern "C"` and no panic,
a status first and a length-1 array on any status but `0`. Its table:
`[0]` the status, `[1]` the status code, `[2]` the number of headers `n`,
four `Int`s a header from `[3]`, and `[3 + 4n]` the body's start, `4 + 4n`
elements; neither the reason phrase nor the minor version, which
`Response` has no field for. Its walls are a head of 65,536 bytes,
`RESPONSE_MAX_HEAD_BYTES`, and the request's 100 headers; its errors the
request's numbering, 3 a malformed status line. It is pinned from Rust by
`parses_a_response_with_two_headers` and the tests beside it, and from
Nova by the client's goldens. No crate drives the client either: it is
Nova over `std/net`, as the server is.

### 2. Why one intrinsic, and not a handle table over a `static` map

The established shape for handing a Rust-side resource to Nova already
exists: `File`'s "call, then take" idiom
(`docs/adr/0012-file-descriptor-lifecycle.md`) — one call opens a resource
and returns a status, a second call retrieves a payload, and Nova assembles
the record from what comes back. Applied to a request head, that shape
needs roughly seven intrinsics — open, an accessor each for the method, the
path and the version, a header-count accessor, a per-header accessor, and a
release — and **two FFI crossings per header** rather than the single
crossing this design spends on the whole request. It also inherits `File`'s
defining hazard: **Nova has no destructors**, so a value that goes out of
scope without an explicit release leaves its Rust-side entry exactly where
it was. For a `File` that is an accepted, bounded cost — a program that
forgets to close a handle leaks one entry, and `docs/adr/0012` already
prices that in. A per-request table entry is not bounded the same way: it
would leak at the request rate, on the exact throughput path
`examples/05-json-api`'s 10k+ req/sec gate measures, so a caller who forgets
one release does not accumulate a fixed cost, they accumulate a growing one
under load — the shape of hazard the gate exists to catch, not the shape of
hazard `File`'s bound already tolerates.

The offset table sidesteps this rather than mitigating it: it holds no
Rust-side state at all, so there is nothing to release and therefore nothing
to leak. This is not a general answer to "how does a builtin return a
record" — it is available here specifically because every piece of data the
caller wants is already sitting in a buffer the caller already owns, and the
intrinsic only has to say where.

### 3. The offset block is allocated scanned, matching `nova_rt_bytes_to_ints`

Both allocations in `http.rs` — `status_only`'s one-word error block and the
full table — call `crate::gc::alloc(_, true)`, the same `true` ("scanned")
flag `nova_rt_bytes_to_ints` (`crates/nova-runtime/src/bytes.rs`) uses for
its own `[Int]` block. Looked at in isolation, an offset table holds no
pointers — every element is a plain integer — so an unscanned allocation
would be a cheaper, still-correct choice for this one intrinsic. It was not
made. Every other `[Int]`-shaped array the runtime allocates is scanned, and
picking a different flag for this one would be a decision about the
collector's tagging convention for arrays in general, not a decision about
HTTP parsing — a change worth making on its own measurement and its own
review if it is worth making at all, not one to smuggle in through a single
intrinsic that happens not to need it.

### 4. Why hyper does not drive the server

`nova-spec/00-MASTER-SPEC.md`'s Phase 2 list named this position "server
first, then client; use hyper internals at runtime layer"
(`:240`, narrowed by this increment's own record amendment — see
References). Hyper driving the server — accepting connections, holding the
request/response lifecycle, calling back into a Nova handler — is blocked by
three independent, separately measured properties of this runtime:

1. **The executor cannot be re-entered.** `crates/nova-runtime/src/task.rs`
   guards a thread-local `IN_BLOCK_ON` and calls `abort_with` if it is
   already set when a block is entered; `run_aborts_when_an_async_fn_calls_
   block_on` pins that behaviour with a running test. If hyper owned the
   accept loop and drove connections itself, a Nova handler that `.await`s
   would have to suspend inside one of hyper's own futures — re-entering
   this executor from inside hyper's poll, which aborts the process rather
   than suspending.
2. **There are no wakers.** `task.rs`'s own module documentation names a
   deadline and another task's completion as "the executor's only two wake
   sources," both "scheduled by the executor itself, not registered as an
   arbitrary callback the awaited resource invokes." Hyper's connection
   driver is built around registering a waker with whatever it is polling
   and being woken back up by that resource; there is no mechanism here to
   register one with.
3. **Hyper cannot have its own thread.** `docs/adr/0009-async-execution-model.md`
   makes single-threading a correctness requirement, not merely a
   simplification: the collector's heap is a `thread_local!`, so an object
   allocated on one thread is invisible to any other thread's collector and
   can be freed out from under a thread that still holds it live. A second
   thread running hyper's own runtime is exactly the case that breaks.

Any one of these is separately fixable. Together, making hyper drive the
server means rebuilding the executor around wakers and touching the frozen
poll ABI those wake sources are defined against — a larger increment than
this one, and a different one.

**What survives is the master spec's own wording.** It names hyper's
*internals*, and hyper's HTTP/1 internals are `httparse`: a standalone,
allocation-free parser with no async machinery and no runtime of its own.
This increment takes exactly that — `httparse` 1.10.1, with no dependencies
of its own (`Cargo.lock`'s new package block carries no `dependencies`
list) — and leaves hyper's own executor, connection driver and thread
model untouched, because none of the three is usable here.

### 5. The costs, recorded as risks rather than smoothed over

**Eager header materialisation.** Every header is turned into a `String`
pair on every request, immediately, whether or not the handler ever looks
at it. At this project's own measured ~900 ns per GC allocation, ten headers
cost roughly 20 allocations (a name and a value each) — about 18 µs per
request, which is roughly 18% of one core at 10k req/sec, **before**
parsing, I/O or the handler run at all. The design spec
(§7) records this and names the escape hatch, and it is worth restating
because it bears on this ADR's own §1: the escape hatch does not touch the
intrinsic. If eager materialisation turns out to dominate, `Request` can
keep the offset table instead of a `Map` and materialise a header only when
one is looked up — the intrinsic, its encoding and the wire behaviour are
unchanged; only `Request`'s internals move.

**Measured 2026-09-29, and the figure above is deliberately left as
written.** A header sweep against `docs/benchmarks/server.nova`, with the
same head parsing timed in isolation in a compiled harness, puts ten-header
materialisation at **21.3 to 22.1 microseconds** isolated. The ~18 µs
above, and the "three or more allocations per header" that reading
`parse_request_head` suggests instead, **bracket the measurement rather
than either matching it**, so neither allocation count is established by
it. Figures, method and limits are in `docs/benchmarks/README.md` under
"Differential decomposition, 2026-09-29"; they are not restated here. The
escape hatch this section names is still unimplemented.

No claim is made that the
10k req/sec gate is reached by this increment. It makes the number
**measurable**, which it was not before.

**Body accumulation is quadratic, and the design spec does not mention it —
recorded here so the cost picture it gives does not read as complete when it
is not.** `read_request`'s body loop (`std/http/lib.nova`) accumulates
what it has read with `Bytes::concat`, which copies everything accumulated
so far plus the new chunk on every call. At the 1 MiB `max_body_bytes`
default, reading in 4096-byte chunks takes up to 256 concatenations and
copies roughly 134,742,016 bytes to assemble 1,048,576 — about a 128x
amplification. `Read::read` may legally hand back fewer bytes than asked
for, so a peer that sends the same body in smaller pieces makes this worse,
not better: at 1024-byte reads, up to 1024 concatenations copy roughly
537,395,200 bytes, about 512x. This is bounded, since `max_body_bytes`
bounds it, but it is real work amplification on attacker-controlled input,
sitting on the same request path the throughput gate measures. No loop
restructuring, no different read size and no intrinsic is part of this
change; it is recorded, in full, at `read_request`'s own doc comment, and
recorded here as well because a reader who reads only the design spec's
cost section would otherwise conclude eager header materialisation is the
whole of the cost picture.

**2026-09-02 dated note, from the whole-branch review, correcting the two
paragraphs above rather than rewriting them.** Both "up to 256
concatenations" and "up to 1024 concatenations" state a floor as if it were
a ceiling: they hold only if every read returns exactly the chunk size
named, and `Read::read` may legally return fewer bytes than asked for on any
call, which raises the concatenation count and the bytes copied and never
lowers either. Separately, `read_request`'s body loop was changed to read
exactly `want - body.len()` bytes on each call rather than a fixed 4096, so
the two paragraphs above now describe only the worst case, not the typical
one: a peer able to deliver the remaining body in one read now costs this
loop exactly one concatenation, regardless of `want`. The worst case is
unchanged, for the same reason the bound was always a floor — a peer that
dribbles the body a few bytes at a time still forces one concatenation per
read no matter how many bytes this loop asks for. See `read_request`'s own
doc comment in `std/http/lib.nova` for the current, corrected account.

### 6. `Map<String, String>` inherits the per-process seeded string hash

`Request.headers` and `Response.headers` are `Map<String, String>`. Header
parsing is the canonical HashDoS vector — an attacker who controls the
header names controls what a naive hash table buckets them by — and the
mitigation is not new work this increment owed. `impl Hash for String` is
seeded once per process and finalised
(`docs/adr/0005-mutable-receivers-and-one-shot-hash.md` and its later
amendments), so a `Map` keyed by attacker-supplied header names resists a
precomputed collision set built by an attacker who has not observed this
process's own seed. That property is cited here, not re-derived: this
increment adds nothing to the mechanism and takes no new position on the
exclusions ADR 0005 already states — not claimed against an adversary who
can observe timing and adapt, and not claimed as cryptographic.

### 7. Three rulings, each with its reason

- **`Limits`' two head-related fields may only tighten the runtime's
  compiled-in walls (8 KiB, 100 headers), never loosen them.** The intrinsic
  takes exactly one argument, the buffer, so there is nowhere for a caller's
  own limit to reach across the FFI boundary — the runtime's ceiling is
  checked unconditionally before anything is allocated, and `std/http`'s
  `Limits` can only add a stricter check on the Nova side afterward.
  `max_body_bytes` has no runtime counterpart at all: the intrinsic never
  looks at the body, so that field is Nova-side alone.
- **`Method`'s catch-all is `Unknown(String)`, not the design spec's
  `Other`.** `std/io` already exports an `Other` variant
  (`IoErrorKind::Other`), every `STD_MODULES` entry is glob-imported into
  every other module, and whether two std modules may export one variant
  name under that scheme is not established anywhere on this tree. This
  increment is not the one that finds out; it names the arm `Unknown`
  instead, and keeps the raw method token as that arm's payload rather than
  discarding it, since a request may carry any token a peer invents and the
  parser must not abort on one it does not recognise.
- **The offset block is allocated scanned, matching `nova_rt_bytes_to_ints`**
  — the reasoning is §3 above; named again here because it is a ruling of
  the same kind as the other two, made once and meant to hold rather than
  be re-litigated per intrinsic.

## Consequences

- **Phase 2 position 10 is no longer wholly unstarted.** The server half —
  parsing a request head and serialising a response over `std/net` — ships.
  Still absent, all recorded in `nova-spec/20-STDLIB.md` §6's own dated
  amendment: the router, the client, HTTPS, HTTP/2, chunked
  transfer-encoding, and request pipelining (a pipelined second request is
  silently consumed and the connection deadlocks, which is a sharper claim
  than "unsupported").
  [Amended 2026-10-04, branch `examples-03-http-server`: the router now ships,
  as `Server` with `get` and `listen`, written in Nova over this module's own
  pieces, and `Server` answers pipelined requests. Its parsing needs no new
  intrinsic. `listen`'s graceful shutdown reads one new `STD_ONLY` builtin,
  `shutdown_requested` (`docs/adr/0022-process-shutdown-signals.md`). The
  pipelining deadlock above remains true of `read_request`. See
  `nova-spec/20-STDLIB.md` §6's 2026-10-04 note.]
- **Phase 2 is not complete, and this increment does not close it.**
  `examples/05-json-api` and `docs/benchmarks/` still do not exist, and
  position 12 `std/crypto` is the one Phase 2 module group this tree still
  has not started. Nothing here claims the 10k+ req/sec gate is reached;
  §5 above records two open costs against it instead.
  [Amended 2026-09-03, branch `phase-2-gate-benchmark`: `docs/benchmarks/`
  now exists — see the Status section above. `examples/05-json-api` still
  does not exist and nothing here claims the 10k+ req/sec gate is reached;
  see `docs/benchmarks/http-fixed-response.md` for the measured figure and
  what it does and does not establish.]
  [Amended 2026-09-03, branch `std-crypto-hashes-hmac-random`, a separate
  later increment sharing that date: position 12 `std/crypto` has started.
  SHA-256, SHA-512, HMAC-SHA-256, a constant-time HMAC tag check, random
  bytes and a bounded random integer ship over three intrinsics; `ring`
  0.17.14 is in `Cargo.lock`. So no Phase 2 module group is unstarted, and a
  sentence naming one is wrong — but the group is not complete either: AEAD
  is unbuilt and BLAKE3 is refused by the `ring` backing rather than
  deferred, so the successor sentence names what is missing inside
  `std/crypto` rather than which group is missing. `nova-spec/20-STDLIB.md`
  §8's own dated amendment carries that. `examples/05-json-api` still does
  not exist, so Phase 2's gate is still not reached and nothing here claims
  it is. The `docs/benchmarks/` half of this bullet is not restated as newly
  broken: the marker directly above already records that a prior merged
  increment created it. Wording left as written and superseded by this
  marker rather than edited, the convention this file's Consequences section
  cites for itself.]
  [Amended 2026-09-10, branch `examples-05-json-api`, a separate later
  increment: `examples/05-json-api` **exists**, so this bullet's own clause and
  the two markers above that restate it are false now. **Phase 2's gate is
  still not reached, and nothing here claims the 10k+ req/sec gate is
  reached** — measured 2026-09-10, the example serves **455.5 req/sec** against
  `/users` at a ten-user collection on the Cranelift backend with the release
  runtime profile, short of 10k+ by a factor of roughly twenty-two. The two
  open costs §5 above records against `std/http` — eager header materialisation
  and quadratic body accumulation — are **neither confirmed nor refuted** by
  that measurement: the generator sends one header and no body, so it reaches
  neither. A quadratic-accumulation hypothesis about the example's own
  `users_json` was tested separately and refuted; cost there is linear in
  response bytes. See `examples/05-json-api/BENCHMARK.md`. Wording above left as
  written and superseded by this marker rather than edited, the convention this
  file's Consequences section cites for itself.]
  [Amended 2026-09-11: the 455.5 req/sec figure the marker above reports is
  WITHDRAWN. That run measured a binary built by a debug `nova`, so the debug
  runtime was linked -- the hazard `docs/benchmarks/README.md` names in its
  own verdict table, in a procedure that had no step checking it. The stale
  binary was still on disk and was re-measured at 258.9 and 386.7 req/sec,
  beside 2364.8 for the same source built by the release `nova`; a 2x2 over
  profile and source revision established that binary size is a pure function
  of the `nova` profile. Corrected, one fresh server process per data point:
  1875.2 to 3108.5 req/sec at ten users over six fresh-process runs, median
  2328.2, with twelve release-runtime runs in all spanning 1769.6 to 3108.5 --
  short of 10k+ by roughly 3x to 5x rather than twenty-two. **The gate is
  still not reached and nothing here claims it is.** Response construction is
  about a third of per-request cost rather than the 7.6% the earlier record
  derived, so that record's advice against optimising the body builder
  inverts. What this marker does NOT change: the incomparability of the
  11,940.0 figure, which holds for the reason already given; and the
  refutation of quadratic accumulation, which is now supported from a second
  direction, the isolated per-byte cost being flat across a factor of eight
  in collection size. See `examples/05-json-api/BENCHMARK.md`. Wording above
  left as written and superseded by this marker rather than edited, the
  convention this file follows.]
- **2026-09-02, whole-branch review: neither `read` call in `read_request`
  carries a timeout, and nothing before this review said so.** Both calls
  (`std/http/lib.nova`) park with no deadline — `crates/nova-runtime/src/net.rs`'s
  `poll_read` stages `Interest::Read` with a `None` deadline argument — so a
  peer that connects and sends nothing holds the task handling it parked
  forever, which on this project's single-threaded executor is the cheapest
  available denial-of-service against this server. `std/net`'s
  `TcpStream::read_timeout` (`std/net/lib.nova:89`) already exists and
  documents EOF semantics identical to plain `read`'s; it was not used here.
  The design spec's own limits table (§6) has always been entirely
  byte-valued, so no task in this increment was ever asked for a temporal
  bound — recorded here as a gap in the increment's own spec, which now
  carries the same disclosure in that section, not an oversight the code
  silently carried. `Limits` gains no field for this as part of the record;
  implementing a timeout is later work.
- **Counts.** `STD_MODULES` **13 → 14** (`$std.http`, the array's last
  entry); `Builtin::STD_ONLY` **70 → 71** (`http_parse_request`);
  `RESERVED_TYPE_NAMES` unchanged at **7** — `Method`, `Request`,
  `Response`, `Limits` and `HttpError` are ordinary glob-imported
  `std/http` items, shadowable, the same standing `TcpStream` and `File`
  already have. One new Cargo dependency, `httparse` 1.10.1, with no
  dependencies of its own; `Cargo.lock` changes by exactly two hunks —
  `httparse`'s own package block, and `nova-runtime`'s dependency list
  gaining one line.
- **This ADR's own rulings reach forward.** Any later intrinsic returning a
  structured table has this one's four properties (§1) to match or to
  depart from with its own stated reason; any later `Limits`-shaped API
  crossing a single-argument intrinsic boundary has the same "tighten only"
  constraint for the same reason (§7); and any later std module adding a
  variant name already claimed by another std module's export meets the
  open question §7 declined to resolve, not a precedent that resolved it.
- **Records swept for staleness this ADR's own existence creates.** Several
  documents asserted, accurately at the time, that `std/http` was unstarted
  or that hyper was the plan for it; this increment's own commit corrects
  the ones the sweep found — `nova-spec/13-RUNTIME.md`,
  `docs/adr/0018-std-json-scope-and-build-order.md`,
  `docs/phase-2-plan.md`, `CHANGELOG.md` and one Rust test's doc comment —
  following the convention each of those documents already uses for a
  correction: a dated note added forward, not the original sentence
  rewritten.

## References

- Design: `docs/superpowers/specs/2026-09-01-std-http-request-parsing-design.md`
  (§2 the three blockers, measured; §4 the encoding and the handle-table
  rejection; §7 the eager-materialisation cost)
- Plan: `docs/superpowers/plans/2026-09-01-std-http-request-parsing.md`
- `nova-spec/00-MASTER-SPEC.md:240`: Phase 2 position 10, narrowed to
  parsing internals by this increment's record amendment; `:245`: the Phase
  2 gate; `:416`: the dependency table, recording `httparse` in place of
  the `hyper` line
- `nova-spec/20-STDLIB.md` §6: `std/http`'s specification, and this
  increment's dated amendment recording what shipped against it
- `docs/adr/0005-mutable-receivers-and-one-shot-hash.md`: the seeded,
  finalised string hash and its later amendments, cited rather than
  re-derived in §6 above
- `docs/adr/0009-async-execution-model.md`: single-threading as a
  correctness requirement, the reason hyper cannot have its own thread
- `docs/adr/0012-file-descriptor-lifecycle.md`: the `File` handle-table
  pattern, its accepted per-descriptor leak, and the alternative this ADR
  declines for a per-request-frequency resource
- `docs/adr/0018-std-json-scope-and-build-order.md`: position 11 shipped
  ahead of position 10, and the "unstarted and unblocked" record this
  increment closes the first half of
- `crates/nova-runtime/src/http.rs`: `nova_rt_http_parse_request`, the
  `ERR_*` kinds, `status_only`, `offset_within`, and the panic-freedom
  guard `no_http_intrinsic_can_panic`
- `crates/nova-runtime/src/task.rs`: `IN_BLOCK_ON`,
  `run_aborts_when_an_async_fn_calls_block_on`, and the module
  documentation naming the executor's two wake sources
- `crates/nova-runtime/src/bytes.rs`: `nova_rt_bytes_to_ints`, the
  scanned-allocation precedent §3 above matches
- `std/http/lib.nova`: `parse_offsets`, `parse_request_head`,
  `http_error_kind_of`, and `read_request`'s own doc comment, which carries
  the body-accumulation cost in full
