# ADR 0067 — The HTTP client, and handlers that await

## Status

Accepted (2026-12-10). Branch `claude/loving-archimedes-frtf5q-65a`
(`docs/superpowers/specs/2026-12-08-phase-6-5a-the-http-client-and-handlers-that-await-design.md`,
which the user approved on 2026-12-08 with H13 and H14 applied, and the
plan cut from its prototype,
`docs/superpowers/plans/2026-12-09-phase-6-5a-the-http-client-and-handlers-that-await.md`),
written as 6.5a's prototype was built, from
`main` at `a60cfacb` (6.4, #158, ADR 0066). It carries out the first half
of the plan's 6.5, "the client half of `std/http`, and handlers that
await" (`docs/phase-6-plan.md:638-663`), which the user split in two (H1):
this, 6.5a, the client over plain HTTP and handlers that await, with no
new crate; and 6.5b, HTTPS, with its own spec, prototype, plan and pull
request. There was no draft pull request, by the spec's own
recommendation; the figures here are local, each measured in the
prototype on Linux on 2026-12-08 and labelled with the part that took it
(§11), and name no CI run of this pull request (§14). It names `main`'s
commits only.

The user's decisions of 2026-12-07, after "เริ่ม 6.5 ได้เลย" ("start 6.5"),
quoted in the spec's §11; each option's name ends "(แนะนำ)",
"recommended", and the words after it say what was chosen:
- **H1** "6.5a แล้ว 6.5b (แนะนำ)": 6.5a, the client over plain HTTP and
  handlers that await, no new crate; then 6.5b, HTTPS with `rustls`, each
  with its own spec, prototype, plan and pull request; the Release
  workflow runs on 6.5b only. **H2** "async อย่างเดียว (แนะนำ)": handlers are
  `fn(Request) -> Future<Response>` only; every site moved; the spec and
  this ADR stand in for the RFC before `1.0.0` (§1). **H3**
  "runtime + dev-dep สำหรับ test (แนะนำ)": 6.5b's: `rustls` 0.23.45 (`ring`,
  `std`, `tls12`, no default features) and `webpki-roots` 1.0.9 for
  `nova-runtime`, `rustls` a dev-dependency of `nova-cli` for a TLS test
  server; recorded here only. **H4** "thread หา DNS + ลองทุก address (แนะนำ)":
  a resolver thread waking the executor; every address tried; `std/net`
  too (§5).
- **H5** "get, post + ClientRequest (แนะนำ)": `get(url)`, `post(url,
  content_type, body: Bytes)`, `ClientRequest::new(method, url)` with
  `header`, `body`, `timeout_ms`, `max_body_bytes`, `max_redirects`,
  `send().await`; all `Result<Response, HttpError>`; private fields (§2).
  **H6** "ใช้ Response เดิม + json_body() (แนะนำ)": the client returns the
  server's `Response`; `json_body() -> Result<JsonValue, JsonError>` (§2).
  **H7** "เพิ่ม kind ใน HttpErrorKind (แนะนำ)": `InvalidUrl`, `Resolve`,
  `Connect`, `TimedOut`, `Tls`, `TooManyRedirects`, `BadResponse`; `Tls`
  from 6.5a (§6; `TimedOut` renamed by H13, §9). **H8**
  "30 วิ / 10 redirect / 64 KiB / 10 MiB (แนะนำ)": total 30 s; 10 redirects,
  `authorization` and `cookie` dropped across hosts, `https` to `http`
  refused; head 64 KiB and 100 headers; body 10 MiB; one connection per
  request; no proxy from the environment (§3).
- **H9** "นับรวม deadline เดียว (แนะนำ)": the server's 10 s request deadline
  covers the handler's awaiting; past it the connection is cut; the
  client's sockets close on the client's own timeout (§1, §3). **H10**
  "ใน Rust ด้วย httparse (แนะนำ)": a twin intrinsic `http_parse_response`
  over `httparse::Response`, a new builtin in S0 and N (§4). **H11**
  "ยอมรับและวัดใน prototype (แนะนำ)": as 6.4's R4; a Selfhost line crossed on
  CI goes to the user with the figures, 6.2's choice first: accept the
  time, record it in the ledger, and look again at `main`'s next run
  (§13). **H12** "แค่เปลี่ยนรูป handler (แนะนำ)": in the blog only the
  handler's form changes; its saves stay as they are (§1).
- **The spec,** "อนุมัติ (แนะนำ)", approved with its 16 recommendations, H13
  and H14 applied; those two, of 2026-12-08, stand with the departures
  they make (§9), and H15, the user's ruling on the prototype's Selfhost
  figures, with the Selfhost lines (§13).

The prototype was built in six parts on one Linux machine: part 1 the
base's figures, `nova-bench-http` before and after, and the handlers
moved, N shown to check a stored async handler as S0 does; part 2 the
lookup thread, `net_connect_timeout` and `http_parse_response`, with
their tables and figures; part 3a the client and its framing; part 3b
redirects and the gate's case; part 4a the base and the tip measured side
by side, N's `.ll`, the bootstrap and the mutants; part 4b three test
fixes part 4a found, the docs and these records.

## Context

At `a60cfacb`, `std/http` was a server: "A handler is a plain function
from a `Request` to a `Response`, so it cannot await anything", and
"There is no HTTP client" (`std/http/lib.nova`'s module docs). Its
`Server` held each handler as `fn(Request) -> Response`, `dispatch` was
synchronous, and `serve` evaluated the handler as an argument of the
`timeout` that bounded the write, so the handler ran outside the
10-second deadline and could not wait. `std/net`'s `connect` looked a
host name up on the executor's thread, blocking every task, and tried
only the first address. The runtime started no thread in production
(ADR 0009, ADR 0013). The plan's P9 puts the client before the freeze,
with handlers that await, the gate a handler that awaits the client
serving a request in a test with no internet
(`docs/phase-6-plan.md:112-120`, `:638-663`).

## Decision

### 1. Handlers that await (H2, H9, H12)

A handler is `fn(Request) -> Future<Response>`, the type a named `async
fn` from a `Request` to a `Response` has. `Server`'s fields, `Route`'s
handler, and the six methods that take one (`get`, `post`, `put`,
`delete`, `route`, `fallback`) carry that type; `dispatch` is `pub async
fn dispatch(self, req: Request) -> Response`, awaiting the route's handler
and the fallback. `serve` awaits a private `async fn answered(s, conn,
req)`, `dispatch` and `write_response` as one future, under `timeout`
with what is left of `SERVER_REQUEST_MS`, 10,000 ms from when `serve`
takes the request up: the deadline now covers reading the rest of the
request, every await of the handler and the write. Past it the connection
closes without a response, and the handler's future is abandoned, never
resumed. A handler runs in turns: at each `.await` the handlers of other
connections run, so what they share can change between two lines of one
handler; `Server`'s doc and `20-STDLIB.md` §6 say so.

Nova has no `async` closures (a closure's `.await` is E0086), so a
handler that awaits in its own body is a named `async fn`, and a closure
serves by calling one, `|req: Request| page(store, req)`. No `ready`
helper is added. The old form is refused: a closure returning a
`Response`, passed to a route method, is E0010, "argument has type
`fn(Request) -> Response` but `fn(Request) -> Future<Response>` was
expected", and so is a named synchronous `fn`; a `dispatch` used as a
`Response` without `.await` is E0010, "type mismatch: expected
`Response`, found `Future<Response>`". The migration sentence, in the
CHANGELOG, §6 and the docs:

> A handler is now `fn(Request) -> Future<Response>`: write it as an
> `async fn` that takes a `Request` and returns a `Response`, and pass
> its name, as in `.get("/", home)`; where it needs values from around
> it, pass a closure that calls one, as in `|req: Request| page(store,
> req)`. A closure that returns a `Response` itself, such as `|_|
> Response::text(200, "hi")`, is now E0010. `dispatch` is awaited:
> `app.dispatch(req).await`.

**Every site moved,** 81 handler registrations and 31 `dispatch` calls in
eight files: `std/http` (its eight type sites, `dispatch`, `serve`, its
docs, its doc examples' 15 handlers made small `async fn`s and its 12
`dispatch` calls awaited in an `async fn main`); `std/ui/ssr` (`answer`
an `async fn`, its body unchanged, the site's files still read through
`std/fs`'s builtins; its two `ignore` blocks' five handlers); example
03's two handlers, `home` and `health`, and its README; the blog, where
`home`, `post_page`, `login_page`, `checked` and `for_admin` became
`async fn`s with their bodies unchanged, `nowhere` and the fallback call
two small ones, `unrouted` and `from_dist`, and `save` still spawns its
write (H12); and four goldens, `http_listen_on`, `http_routes`,
`http_server_dispatch` and `http_server_wire`, whose `.stdout` files did
not change. The stability snapshot `stability__std_http.snap` shows the
six handler types and `pub async fn dispatch`.

**N checks the stored async handler as S0 does,** never shown for N
before 6.5a: a record field and an `Option` of the type, a call through a local
awaited inside a `match` inside a `while`, a closure calling an `async
fn`, an `async fn` as a value, and the E0010 forms, each with equal HIR
dumps, and std's three HIR parts, P4's check and S1's build of the moved
goldens equal with `std/http` moved. Nothing in N changed for it.

**The cost per request:** each request builds a state object for
`dispatch` and one for its handler. `nova-bench-http` measures it (§11).

### 2. The client's API (H5, H6, H14)

```nova
pub async fn get(url: String) -> Result<Response, HttpError>
pub async fn post(url: String, content_type: String, body: Bytes) -> Result<Response, HttpError>
pub record ClientRequest { /* private fields */ }
impl ClientRequest {
    pub fn new(method: Method, url: String) -> ClientRequest
    pub fn header(self, name: String, value: String) -> ClientRequest
    pub fn body(self, body: Bytes) -> ClientRequest
    pub fn timeout_ms(self, ms: Int) -> ClientRequest
    pub fn max_body_bytes(self, n: Int) -> ClientRequest
    pub fn max_redirects(self, n: Int) -> ClientRequest
    pub async fn send(self) -> Result<Response, HttpError>
}
impl Response { pub fn json_body(self) -> Result<JsonValue, JsonError> }
```

`get` is `ClientRequest::new(Get, url).send()`, and `post` adds
`content-type` and the body. `ClientRequest`'s fields, `method`, `url`,
`fields`, `content`, `deadline_ms`, `body_limit` and `redirect_limit`,
are private and named apart from its methods; it is built by `new`, with
H8's defaults (30,000 ms, 10,485,760 bytes, 10 redirects), and each
builder returns a copy, through a private `copied`, leaving the request
it is called on as it was, since a record and a `Map` are shared on
assignment. `header` lower-cases the name and replaces an earlier value
of it; a request's own `host` or `user-agent` replaces the client's;
its own `content-length`, `transfer-encoding` and `connection` are not
sent. A method that is not an HTTP token is `BadRequestLine`; a header
name that is not a token, or a value with a carriage return, a line feed
or a NUL, `BadHeader`; `timeout_ms` below 1 is `Timeout`, its message
giving a negative one as 0; a negative `max_body_bytes` or `max_redirects`
is 0.

**`send` runs the exchange in a task of its own and joins it,**
`spawn(exchange(self)).join().await`. A caller abandoned under a
`timeout`, such as a handler past the server's deadline, leaves that
task to finish within the request's own deadline and close its
connection, so H9's client sockets close on the client's deadline. A
`main` that returns waits for that task, up to its deadline, as for
every task, and `exit` ends the program at once: part 4a found the doc's
first wording, "the program does not end before it has", untrue of a
program that calls `exit`, and part 4b corrected it and holds both
halves with `http_abandoned_send` (§12).

**The `Response` it returns** is the server's own (H6): names
lower-cased, values trimmed, a repeated name's values joined with `", "`
in order, but `set-cookie`, of which the last is kept; `connection`,
`keep-alive` and `transfer-encoding` removed; `content-length` set to the
body's length, but kept as sent in the answer to a `HEAD` and in a
`304`, so a handler can return what the client got and `to_bytes`
frames it truly; `cookies` empty. `json_body` is `parse` of the body
read as UTF-8, `the body is not valid UTF-8` at 0 for one that is not,
and ignores `content-type`. A response of any status is `Ok`.

**The request on the wire:** the request line, then `host` (the URL's
host, with its port unless it is the scheme's own, an IPv6 address in
brackets), `user-agent: nova` (H14), `connection: close`, and
`content-length` for a body or a `POST`, `PUT` or `PATCH` without one;
the request's own headers; the body. No `transfer-encoding` and no
`accept-encoding`. **Three names join the prelude,** `get`, `post` and
`ClientRequest`; a program's own `fn get` wins without an error, as
`tests/runtime/panic_unwrap.nova`'s does; on WASM each is E0092, as
`Server` is.

### 3. URLs, framing, redirects, the deadline and the limits (H8)

**URLs** (a private parser, `url_of`): `http` or `https` in either case,
`://`, a host of ASCII letters, digits, `-` and `.` or an IPv6 address in
brackets, what the brackets hold having a `:` (else `the host is not a
name or an address`, so no IPv4 address or name in brackets is connected
to or looked up), an optional port from 1 to 65535, a path and a query;
the fragment dropped; every character visible ASCII; user information
refused; no port, 80 or 443. Six `InvalidUrl` messages, each `invalid URL:
` and what: `the scheme is not http or https`, `no host`, `the host is not
a name or an address`, `user information is not supported`, `the port is
not a number from 1 to 65535`, `a character that is not visible ASCII`. An
`https` URL is parsed, then refused with `Tls`, `https is not supported
yet`, before any lookup.

**The exchange** (`exchange`, `hop_to`, `exchanged`, `response_of`): the
deadline, the method and every header checked, the URL read; for each
hop a connect with `net_connect_timeout` (§5) and what is left of the
deadline, the request written under `timeout`, heads read until a final
one (an interim `1xx` skipped, a `101` refused), the body by its
framing, the connection closed on every path.

**Framing,** RFC 9112 §6.3's order: no body after a `HEAD`, a `204` or a
`304`; `transfer-encoding` whose last coding is `chunked`, in any case,
chunked, any other read to the close, `content-length` then ignored;
`content-length` of 1 to 18 digits, exactly that many bytes, a second
one `BadResponse`; otherwise to the close. Chunked: a size of 1 to 15 hex
digits, spaces or tabs, any `;` extensions dropped, a line end of CRLF or
LF alone, a size line at most 4,096 bytes; the trailers read to an empty
line and dropped, counting, with each line's own line end, against 65,536
bytes. The body limit holds for every framing, a `content-length` over it
refused before the body is read. The head is parsed from at most the first
65,536 bytes read (`head_window`). Each read asks for at most 65,536
bytes, or what a `content-length` body lacks; the pieces are kept in a
`Vec<Bytes>` and joined once, pairwise (`joined`). The chunked decoder
reads bytes with the `bytes_at` builtin, not `Bytes::byte_at`, whose
`Option` allocates once a byte (part 3a found it timing out under GC
stress).

**Redirects** (`redirect_url`, `redirected`): `301`, `302`, `303`, `307`
and `308` with a `location`, up to `max_redirects`, then
`TooManyRedirects`, `more than <n> redirects`, decided before the
location is resolved; with 0 a redirect is returned as any response, its
body read. A followed redirect's body is not read and its connection is
closed. After a `303`, and a `301` or `302` answering a `POST`, a `GET`
(a `HEAD` stays a `HEAD`) without the body, `content-type` and
`content-length`; otherwise the method and body kept. The location is
resolved as RFC 3986 §5.2 resolves a reference, its scheme recognised as
§3.1 writes one, the dot segments removed from the path of every form,
the fragment dropped, then read by `url_of`; another scheme, or one
`url_of` refuses, is `BadResponse`, `a redirect's location cannot be
followed`; `https` is `Tls`. To another scheme, host or port, the
request's own `authorization`, `cookie` and `host` are dropped, for that
hop and every later one; the caller's request never changes.

**One deadline per `send`** (H8, H9): `timeout_ms` from `send`'s start
over every hop, the connect, the write and every read each getting what
is left; past it, `Timeout`, `the request took longer than <ms> ms`. No
wait of the client is without a deadline. `read_timeout` keeps its
deadline in whole milliseconds of the runtime's clock and can give up up
to a millisecond early, so `read_within` checks a `TimedOut` against the
exchange's own clock and reads again with what is left: `Timeout` never
comes early. The connect's own `TimedOut` is checked the same way: the
runtime counts its deadline from the connect's first poll, so its
`TimedOut` for that deadline always finds the exchange's deadline passed,
and is `Timeout`; a `TimedOut` before then is the system's own connect
timeout, which is `Connect`, `cannot connect to <host>:<port>: ` and the
system's message, as any failed connect is. No test reaches a system's
connect timeout, which needs an address that never answers: this is
reasoned from the code. **The limits:** a head of 65,536 bytes and 100
headers, the runtime's walls, with no setting; a body of `max_body_bytes`.
One connection per request, `connection: close` sent, no pool and no
keep-alive; `HTTP_PROXY`, `HTTPS_PROXY` and `NO_PROXY` are not read.

### 4. The response head: `http_parse_response` (H10)

`http_parse_response(buf: Bytes) -> [Int]`, `STD_ONLY` and native only,
the symbol `nova_rt_http_parse_response`, MIR `(Ptr) -> Ptr`, beside
`http_parse_request` in `crates/nova-runtime/src/http.rs` and with its
properties: `extern "C"`, no panic, no state, nothing copied, the two
passes before one scanned allocation. The table: `[0]` the status, 0 a
whole head, 1 a partial one, else a negated error; `[1]` the status code;
`[2]` the number of headers `n`; four `Int`s per header from `[3]`;
`[3 + 4n]` the body's start; length 1 on any status but 0. No reason
phrase and no minor version. The walls: `RESPONSE_MAX_HEAD_BYTES = 64 *
1024` and the request's `MAX_HEADER_COUNT`, 100. The errors are the
request's numbering, 3 a malformed status line, a code under 100 among
them, which `httparse` takes; the client maps 1 to `HeadTooLarge`, 2 to
`TooManyHeaders` and any other to `BadResponse`, `the response's head is
malformed`. The request parser and its twin share `error_status` and
`headers_within`, the request's behaviour unchanged. Seven unit tests pin
it: a whole head with two headers, a partial one, no reason and LF line
ends, the 65,536-byte wall at and one over, 100 and 101 headers, each
malformed head's status, and a value with bytes over `0x7F` carried as it
is; `no_http_intrinsic_can_panic` scans both. ADR 0019 has a dated note.

### 5. Name lookups off the executor's thread (H4, H14)

A new module, `crates/nova-runtime/src/resolve.rs`, holds the lookups;
`net.rs`'s two connects run one state machine through it.
- **A numeric address skips the thread:** a string that parses as a
  `SocketAddr` is connected at once.
- **A name is looked up on a thread,** `nova-resolve`, with Rust's
  default stack, given the host as an owned `String` and the port; it
  calls `(host, port).to_socket_addrs()` and stores every address, in the
  system's order, into an `Arc<Mutex<Option<io::Result<Vec<SocketAddr>>>>>`,
  holding the lock for the whole lookup, so the executor's `try_lock`
  reads `WouldBlock` while it runs and a poisoned slot is the mark of a
  thread that panicked: `NotFound`, `the lookup failed`, never a panic.
  An answer with no address is `NotFound`, `cannot look up <host>: no
  addresses found`.
- **The waiting task learns the answer by polled deadlines:** the
  connect stages a bare deadline one interval ahead, through `task.rs`'s
  new `stage_deadline_park`, beside `stage_io_park`, the interval 1 ms
  doubling to 16 ms, never past the connect's deadline. Nothing in the
  executor or the poller changes, and no descriptor is added (§3.4.2 of
  the spec gives why a wake through a socket was not chosen).
- **The cap:** at most 8 lookup threads alive at once, counted per
  executor thread, a count each thread lowers in a `Drop` guard as it
  ends; a lookup at the cap waits, polled, for a thread to end or its
  deadline. A thread that cannot be started fails its lookup,
  `NotFound`.
- **Abandonment:** a lookup cannot be cancelled. Past the deadline the
  connect is `TimedOut`, `timed out looking up <host>`, and the thread
  finishes into a slot nobody reads. `LOOKUPS`, a `thread_local!` table
  on the executor's thread, holds each pending connect's lookup, deadline,
  addresses not yet tried and socket in progress; an entry abandoned
  under `timeout` is swept by the next connect's start once its deadline
  has passed, its socket closed. Every connect, a numeric one too, has an
  entry while it is pending.
- **Every address** is connected in turn, each with all that is left of
  the deadline, a failed one's socket closed; the last failure is the
  result. `resolve_addr`, which kept the first, is gone.
- **`net_connect_timeout(addr: String, ms: Int) -> Future<Int>`,**
  `STD_ONLY`, native only, the symbol `nova_rt_net_connect_timeout_future`,
  MIR `(Ptr, I64) -> Ptr`, its result `net_connect`'s: a socket in
  progress parks on write readiness **with the deadline**, and one still
  connecting at the deadline is closed and `TimedOut`, `timed out
  connecting to <host>:<port>`, leaving no socket in the table.
  `net_connect` builds the same state with no deadline, its symbol,
  signature and tables unchanged, so `std/net`'s `connect` looks a name up
  off the executor's thread and tries every address, its Nova code
  unchanged, and reports a failed lookup as `NotFound` where it was
  `Other` (H14). A port that does not parse is `invalid port value`,
  `std`'s own words. `bind` keeps its lookup on the executor's thread: it
  is not `async`.
- **Why the first thread in production is sound** (spec §3.4.5): the
  thread is given an owned `String` and a port and gives back
  `Vec<SocketAddr>` through a `Mutex`, so no Nova pointer crosses; it
  runs only `std`'s lookup and touches no `thread_local!` of the
  executor's; it allocates on the Rust heap alone, never through the
  collector; only the executor's thread turns its answer into a status,
  a stash and a socket. ADR 0009's "there is no other thread" now reads
  "no other thread runs Nova code or touches its heap"; ADR 0013's
  declined poller thread stays declined; `spawn_blocking` stays
  unprovided. Both have dated notes.

Seven unit tests in `net.rs` and three in `resolve.rs` hold it, the
lookup replaced through a test-only resolver and the connect syscall's
outcome through a test-only seam (`never_writable_for_test`, a listening
socket standing for a connect that never settles): a numeric address
starting no thread; `localhost` connecting to a listener on `127.0.0.1`
in either order of its addresses, the one real lookup in the tests; a
refused address then a live one; a lookup that never ends, `TimedOut` at
its deadline and its abandoned twin swept; nine such lookups, eight
threads and the ninth waiting; a poisoned slot; a connect still pending
at its deadline, closed and `TimedOut`, no socket left; the interval;
`target_of`; and `no_resolve_function_can_panic`.

### 6. Errors (H7, H13)

`HttpErrorKind` gains seven kinds after `Transport`, in H7's order but
`Timeout`:

| Kind | When | Message |
|---|---|---|
| `InvalidUrl` | a URL the client cannot read | §3's six |
| `Resolve` | the host could not be looked up | the runtime's, `cannot look up <host>: ` and why |
| `Connect` | no address took the connection, a system's own connect timeout before the deadline among them (§3) | `cannot connect to <host>:<port>: ` and the last address's message |
| `Timeout` | the deadline passed, on the exchange's own clock | `the request took longer than <ms> ms`, a negative deadline given as 0 |
| `Tls` | an `https` URL or redirect, in 6.5a | `https is not supported yet` |
| `TooManyRedirects` | over `max_redirects` | `more than <n> redirects` |
| `BadResponse` | a response the client cannot read | `the response's head is malformed`, `101 Switching Protocols was not asked for`, `content-length is not a whole number written in digits`, `duplicate Content-Length header`, `malformed chunked body`, `a redirect's location cannot be followed` |

Reused, with the client's messages: `BadRequestLine` (`the method is not
an HTTP token`); `BadHeader` (`the header name <n> is not an HTTP
token`, `the header <n> holds a carriage return, a line feed or a NUL`);
`HeadTooLarge` (`the response's head is longer than 65536 bytes`, `the
response's trailers are longer than 65536 bytes`); `TooManyHeaders` (`the
response has more than 100 headers`); `InvalidUtf8`; `BodyTooLarge` (`the
response's body is longer than <n> bytes`); `Transport` (`connection
closed mid-head`, `connection closed mid-body`, or the stream's own).
`BadNewline`, `IncompleteHeadFields` and `SliceOutOfBuffer` stay the
server's. No message holds more of the URL than its host and port. `Tls`
has one producer in 6.5a, the refusal of `https`; 6.5b adds the
handshake's. The type's doc is "Why reading or parsing a request failed,
or why a request the client sent got no response it could read".

### 7. The two builtins in both compilers, and the differential

Each builtin is listed, in the commit that adds it, in S0's places (the
`Builtin` variant, `name()`, `STD_ONLY`, the net roster test; the type
checker's hint match, `builtin_signature` and its test; the MIR's
`RtFunc`, its symbol, signature and WASM status `Unavailable`; `lower.rs`;
the JIT's symbol table; the `extern` function) and N's seven tables in
four files (`builtins.nova`'s `BUILTIN_VARIANTS`, `BUILTIN_NAMES` and
`STD_ONLY`; `typeck_call.nova`'s signature; `lower_call.nova`'s
`BUILTIN_LOWERING`; `mir.nova`'s `RT_FUNC_VARIANTS` and
`RT_FUNC_SIGNATURES`). `STD_ONLY` goes from 100 to 102 in both, the two
**appended**, since the differential's harvested cases are numbered by
their position, which gains its `_101` and `_102` and two lines of the
reserved-word case, while the enums put each beside its sibling. N's
test pinning `RT_FUNC_VARIANTS.len()` goes from 111 to 113.
`every_form_the_emitter_handles_occurs_in_the_compared_ll` holds that
every runtime function is called in some compared `.ll` or listed in
`LL_UNREACHABLE` with its reason: each builtin's commit adds an entry, as
no std code calls it yet, and the client's commit removes both, its
goldens calling both. The new cases: in `cases/check/`,
`http_a_sync_closure_as_a_handler_is_e0010`,
`http_a_named_sync_fn_as_a_handler_is_e0010`,
`http_an_async_fn_and_a_closure_calling_one_are_handlers`,
`http_an_unawaited_dispatch_is_e0010` and
`http_a_bare_timedout_on_an_http_error_is_e0001_and_a_bare_timeout_matches`;
in `cases/mir/`, `a_dispatch_awaits_its_stored_handler`; in
`cases/resolve-wasm/`, `get_on_wasm_is_e0092`. N needed no change to
check the client or the awaiting handler: std's three HIR parts, P4's
check and S1's build of the six new goldens agree.

### 8. The docs (spec §3.6)

`nova-spec/20-STDLIB.md` §6 has a dated amendment after 2026-10-21's: a
`nova` block of the signatures and bullets on the handlers, the client,
its `Response`, `json_body`, the wire, URLs, framing, redirects, the
deadline and limits, the errors, name lookups and what is not yet built;
§1 a dated note, its index line "HTTP client + server" left as history.
The module's docs say a handler is an `async fn` or a closure calling
one, describe the client, and their example dispatches to an `async fn`
and `get`s from a one-request server. Every claim of §6's amendment was
checked against a golden line, a doc test or a unit test in part 4b (6.4's
V2): 126 claims in §6, 121 held and 5 held in part (`Resolve`'s row, which
no test reaches without a name the system cannot find; "no message holds
more of the URL than its host and port"; the bare `TimedOut`'s E0001 and
the named `fn`'s E0010, held by the differential's cases; and the list of
what is not built), and 11 that nothing held left out of §6 for the plan
to hold: the default deadline and port, `host` without the default port, a
host name in a URL, `content-length: 0` for a `PUT` or `PATCH`, a
request's own `transfer-encoding`, a NUL in a value, a stalled write, a
failing write's `Transport`, the close after an ordinary response, and a
timed-out lookup's `Timeout`. The module's own docs keep those 11. After
the review, `http_client_api` holds three of them: a NUL in a value as
`BadHeader`, `content-length: 0` for a `PUT` and a `PATCH` with no body,
and a request's own `transfer-encoding` not sent. The module's docs keep
the other eight without a test: the default deadline and port, `host`
without the default port, a host name in a URL, a stalled write, a failing
write's `Transport`, the close after an ordinary response, and a timed-out
lookup's `Timeout`. The review's fixes changed §6 where the code changed:
a bracketed host without a `:` refused, a status under 100, the trailers
counted with their line ends and a negative deadline's message, each held
by a golden line; and `Connect` whatever each address's error, held by the
refused connect's line for one error and reasoned from the code for the
system's own connect timeout, which no test reaches (§3).
`max_body_bytes`'s doc gained an example that holds the 10 MiB default.
`std/net`'s, `std/ui/ssr`'s, example 03's README,
`nova-spec/60-EXAMPLES.md` (a dated note) and the runtime's module docs
say what changed.

### 9. Departures

From the spec's §3.8, each as the spec records it:
1. **The handler type breaks before `1.0.0`** (H2): every `fn(Request)
   -> Response` handler stops compiling. The plan's decision 5 named the
   break (`docs/phase-6-plan.md:326-330`); ADR 0065's "6.5 may deprecate
   rather than break" is not taken; the spec and this ADR stand in for
   the RFC (`docs/stability.md`'s "Before 1.0.0"). ADR 0046's "handlers
   stay synchronous" has a dated note.
2. **`post(url, content_type, body: Bytes)`** against §6's `post(url,
   body: [u8])`: a server needs the content type, and the byte type is
   `Bytes`.
3. **`json_body() -> Result<JsonValue, JsonError>`** against §6's
   `json<T: FromJson>(self)`, and no `text()` or `bytes()`: `json` and
   `text` are constructors, `FromJson` has impls for four scalar types,
   the body is a public field.
4. **The first thread in production** (H4), against ADR 0009's "there is
   no other thread": sound for §5's reasons; dated notes on ADRs 0009 and
   0013.
5. **`std/net`'s `connect` changes behaviour:** a name looked up off the
   thread, every address tried, a failed lookup `NotFound`; `bind` does
   not change. The user took both changes, and the client's default
   `user-agent: nova`: **H14** "รับทั้งสองจุด (แนะนำ)" (2026-12-08): `std/net`'s
   `connect` returns `IoErrorKind::NotFound` for a failed lookup, every
   address tried; the client sends `user-agent: nova` by default,
   overridable by `header()`.
6. **The kind is `Timeout`, not H7's `TimedOut`:** `std/io`'s
   `IoErrorKind` has a `TimedOut`, which every module sees first, so a
   bare `TimedOut` is `std/io`'s in every module, `std/http` included, a
   bare `Timeout` is `HttpErrorKind`'s, and no two std sum types share a
   variant name. **H13** "เปลี่ยนเป็น Timeout (แนะนำ)" (2026-12-08):
   `HttpErrorKind::Timeout`, a departure from H7's name, recorded.
7. **`Tls` has a producer in 6.5a,** the refusal of `https`.
8. **A client response is not written "as given":** names lower-cased,
   repeated ones joined, hop-by-hop fields removed, `content-length` set;
   `Response`'s doc says which responses that is.
9. **Size:** the code and its tests, before the docs and the records,
   add 5,795 lines and remove 573: the runtime with its unit tests about
   1,800, `std/http` about 1,500, the tests about 2,300, S0's tables 86
   and N's 18; the spec estimated 2,500 to 3,800, and the plan 1,500 to
   3,000 for all of 6.5.

**From the prototype,** where the spec proved wrong, each to be recorded
in the spec's dated amendment:
- **The check cases' names** take an `http_` prefix:
  `n_checks_std_for_each_program_when_std_gives_a_body_diagnostic` takes
  the first eight cases of `cases/check/` by name and shifts std's later
  definitions by one, so cases named `a_` or `an_` that name `std/http`'s
  types failed it. The MIR case keeps the spec's name.
- **E0010's words** are the argument's form (§1), not the closure body's
  the spec guessed.
- **N's `.ll` changes by more than N's tables:** +9,452 bytes are N's
  tables and +104 S0's two new `declare`s, which every program's `.ll`
  carries, with std's definition ids one higher past `answered` (§11).
- **`every_form_the_emitter_handles_occurs_in_the_compared_ll`** is a
  count the spec missed (§7).
- **A port that does not parse** is `invalid port value`, not `invalid
  socket address`.
- **WASM's `LEFT_OUT` reason** for each client golden is "std/http,
  std/net, std/process": each ends with `exit(0)`.
- **`http_client_large`'s bodies are 16 MiB,** not 10, by the spec's own
  rule, sized so that pieces joined one by one miss its 5,000 ms bound
  (§11).
- **`index_complete` has a second count,** the files, 231 to 237, beside
  the programs, 196 to 202.
- **The chunked decoder reads with `bytes_at`,** not `byte_at` (§3).
- **Dot segments are removed in every reference form,** as RFC 3986
  §5.2.2 does, not for a relative path alone.
- **The lookup cap is per executor thread,** which is one in a program.
- **`InvalidUrl` has a sixth message,** `the host is not a name or an
  address`.
- **Two mutants' named tests change** (§12): "body bytes counted against
  the head's wall" was caught by no test until part 4b's `/huge-ok-split`
  line, and "`net_connect_timeout`'s `RT_FUNC_SIGNATURES` entry wrong" is
  caught by `the_mir_dumps_agree_on_the_corpus_and_the_cases`, not by
  `s1_builds_the_golden_suite`.
- **The Selfhost job's time** grew far more than the spec's +1% to +1.5%
  (§13).

### 10. Decisions the spec does not settle

Each cheap to change: `nova-bench-http`'s README target, which uses no
`Server`, is a control, and a second target, a `Server` with one route,
carries the handler's cost (§11); every `1xx` but `101` is skipped, not
only `100`, `102` and `103`; spaces and tabs after a chunk size are
accepted, and a close during the trailers is `Transport`, `connection
closed mid-body`; a duplicate `content-length` is refused only where it
frames the body; the reused kinds' messages (§6); an empty `location`
resolves to the current URL; `data:,hello` and `http:///echo` are
refused as `BadResponse`, a scheme recognised strictly; "another host"
compares the scheme, the lower-cased host and the numeric port;
`http_handler_deadline` keeps a sleeping route beside the one that awaits
the client, five lines asserted; `std/ui/ssr`'s two comments saying a
handler cannot await were reworded; `ms` 0 times out at once and an `ms`
too large for an `Instant` means no deadline; the redirects golden's
servers find a target in a `Map` built once (part 4b), and its time under
GC stress is its own, about 465 allocations a hop, half of them its
servers', no std loop allocating per byte (part 4a).

### 11. The figures

Measured in the prototype on Linux on 2026-12-08 (4 cores, Rust 1.97.0,
Node v22.23.4, `clang-18` 18.1.3, no `wasm-opt`). **The check cost,
before and after** (H11), from part 4a, the base (`a60cfacb`'s code)
checked out beside the tip and each figure measured in turn in one
session, the like-for-like comparison:

| Figure | Base | Tip | Change |
|---|---|---|---|
| S0's `nova check` of hello world, debug, median of 21 interleaved runs, two sets | 0.119 / 0.111 s | 0.126 / 0.125 s | +6% / +13% (minimums +12% / +14%) |
| the same, release | 0.045 / 0.047 s | 0.049 / 0.050 s | +9% / +6% |
| N's check of hello world, median of 15 interleaved, two sets | 0.585 / 0.599 s | 0.668 / 0.678 s | +14% / +13% |
| native std's code (lines neither blank nor `//`) | 6,492 | 7,230 | +11.4%; `std/http` 790 to 1,528 of 2,093 to 3,474 lines; WASM's std 6,556, unchanged |
| `nova_playground.wasm`, gzipped (raw) | 716,545 B (2,305,322) | 732,124 B (2,365,691) | +2.2%, `std/http`'s text, parsed for E0092's names; the limit 5,000,000 |
| the playground's hello world, first compile, median of 10 fresh processes | 103.6 ms | 106.3 ms | within the spread |
| the same, median of five | 53.9 ms | 60.3 ms | +12%, against its 2 s line |
| `cargo test --workspace` (three parts) | 2,922 passed, 1 failed, 9 ignored; 371.9 s | 2,947, 1, 9; 425.3 s | +25 tests, +14%; the failure the IPv6 test, no IPv6 here |
| `selfhost.rs`, four runs each, interleaved | 179.00, 187.79, 198.21, 182.24 s | 207.01, 202.76, 228.17, 213.81 s | medians 185.0 to 210.4 s, **+13.7%**; the pairs +8.0% to +17.3% (§13) |

The parts' figures add where each change came from: the handler change
(part 1) moved no check measurably; the client (part 3a) moved S0's check
by +10% and N's by +8.9%, as std's code grew 9.3%; redirects (part 3b)
by +3.2% and +1.8% to +2.7%.

**`nova-bench-http`** (part 1; `docs/benchmarks/README.md`'s procedure:
a release `nova`, the Cranelift backend, 200 connections, 30 s after a 5
s warm-up, loopback, the generator's `--self-test` ceiling first): a
`Server` with one route, served by `listen_on`, 42,720 requests a second
before (a synchronous closure) and 39,967 after (an `async fn`), medians
of four rounds, the base's binary run beside the tip's: **-6.4%**, the
rounds -1.9% to -15.7%; the README's own target, which uses no `Server`,
unchanged at 53,000 to 55,000; errors 0 in every run.

**N's `.ll` and the bootstrap** (parts 2 and 4a): N's `.ll` 13,026,170
bytes to 13,035,726, the same 2,107 functions, 113 `declare`s to 115:
+9,452 N's tables, +104 S0's two `declare`s; commits after the tables
change nothing in it. **S1 == S2 == S3,** 14,882,816 bytes each with the
debug runtime (6.4: 14,341,152), N's `.ll` the same from S0, S1 and S2,
in 50.01 s; S1 linked with the base's runtime is 14,341,160 bytes, so the
growth is the runtime, which every native program links whole. These are
the prototype's tip's figures; the plan's Task 9, at the last commit
before the review's fixes, measured S1 == S2 == S3 at 14,882,824 bytes
each, and the suite at 2,948 passed, 1 failed and 9 ignored, +26 against
the base's 2,922. The review's fixes add no test of their own, their lines
joining tests already counted, so the count after them is 2,948 too.

**What every program links:** hello world built `--release` with the
release runtime, as an installed `nova` links it, **8,222,960 bytes to
8,270,656 (+47,696, +0.58%)**, its code 1,825,497 to 1,858,921 bytes
(+33,424); 203 new symbols, 29,406 bytes, of which `resolve.rs` 16,481,
`net.rs`'s connect states 3,729, `std`'s thread and lock code 1,671 and
`http_parse_response` 848 (part 4a). The release `nova` grows from
28,142,352 to 28,463,008 bytes.

**The lookup thread on Linux** (part 2): a numeric address connects in
0.011 ms with no thread; `localhost` through the thread in 1.243 ms
(`getaddrinfo` itself 0.002 ms); a lookup that never ends is `TimedOut`
at 50.2, 300.2 and 1,000.3 ms for deadlines of 50, 300 and 1,000; nine
such lookups hold 8 threads, `/proc` showing 10 tasks, the ninth waiting;
a 200 ms wait polls 17 times.

**Bodies, joined and not** (part 3a): 16 MiB of 4 KiB chunks take under
0.2 s joined pairwise, under `nova run`, `nova build` and `--release`,
with either runtime, and 13.2 to 17.9 s joined one by one; at 10 MiB the
release runtime reads each framing in 38 to 77 ms; the built program's
peak is 494 MiB at 16 MiB.

**The goldens** (part 4b, at the tip; `nova run` / `nova build` and the
binary / `nova run` under GC stress): `http_client_api` 0.88 / 1.04 /
8.15 s; `http_client_framing` 0.70 / 0.92 / 6.33 s; `http_client_timeouts`
1.41 / 1.65 / 1.45 s; `http_client_redirects` 0.96 / 1.18 / 17.45 s;
`http_handler_awaits` 0.69 / 0.82 / 1.02 s; `http_client_large` 1.42 /
1.60 s, without GC stress (part 3a). The redirects golden's servers
looking a target up in a `Map` took its stress run from 17.52 s to 16.73
s and 16.41 s in two interleaved rounds, about 5%, inside a single run's
spread. `http_handler_deadline` takes 14.6 s, its program waiting to 14
s; `http_abandoned_send` 3.4 s, its programs 0.31 s built.

**Elsewhere at the tip:** `s1_builds_the_golden_suite` and
`n_build_answers_as_s0_does_with_clang` with `clang-18`, 2 passed, the
six goldens built by N equal to S0's `--release`; the release walk "164
passed, 9 excluded"; 1.78's `cargo check --locked --workspace` under `-D
warnings` clean; `cargo fmt`, both of CI's Clippy commands and `nova fmt
--check std examples selfhost` clean; the stability snapshots current,
`stability__std_http.snap` alone changed; no `Cargo.toml` or
`Cargo.lock` change.

### 12. The mutants

The spec's §5, 27, each a throwaway edit, `nova` rebuilt, the named
tests run, the tree restored and clean after each (parts 1 to 4b):

| Mutant | Caught by |
|---|---|
| `serve` awaiting `dispatch` before `timeout` | `http_handler_deadline`: the handler resumed, 87 response bytes, closed at 42 s |
| `send` awaiting `exchange` without a task of its own | `http_handler_deadline`: "upstream: not closed after ms 30032"; and part 4b's `http_abandoned_send`: "server: closed by the client at its deadline false" |
| `dispatch` not awaiting the fallback: dropping the `.await` alone is E0010 ("match arms have incompatible types: expected `Future<Response>`, found `Response`"), so run as the fallback's future made and dropped and `not_found` answered | `http_routes_run` ("404 not found" for "404 fallback /nope?x=1 (0 params)"), `http_listen_on_run` |
| no `host` header | `http_client_api_runs` ("host -") |
| `content-length` ignored, the body read to the close | `http_client_framing_runs` (`[helloEXTRA]`; `/short-length` 200); `http_client_api` hangs instead, std's `Server` keeping its connection open |
| chunk extensions kept in the size: a size line with anything after its digits refused | `http_client_framing_runs` |
| trailers kept in the body | `http_client_framing_runs` |
| a `100` returned as the response | `http_client_framing_runs` |
| a body read after a `HEAD`, `204` or `304` (one mutant) | `http_client_framing_runs`, `http_client_api_runs` |
| a repeated header's last value kept | `http_client_framing_runs` (`x-multi=c`) |
| body bytes counted against the head's wall (the whole buffer to the parser) | **no test in part 4a**: `/big-head`'s head and body arrive in one read; part 4b's `/huge-ok-split` line catches it, "HeadTooLarge the response's head is longer than 65536 bytes" |
| the runtime's response wall at 8,192 | `http_client_framing_runs`; `a_response_head_at_its_byte_ceiling_parses_and_one_byte_over_is_rejected` |
| no body limit for a close-delimited body | `http_client_framing_runs` |
| a `303` keeping the `POST`; a `307` turned into a `GET`; `authorization` kept across hosts; an eleventh redirect followed; a relative location resolved against `/` | `http_client_redirects_runs`, each |
| `https` refused as `InvalidUrl` | `http_client_api_runs` |
| a client read without a deadline | `http_client_timeouts_runs` ("Transport connection closed mid-head bounded false") |
| pieces concatenated one by one | `http_client_large_runs` ("/chunked: 200 same true bounded false") |
| the connect parked with no deadline | `a_connect_still_pending_at_its_deadline_is_closed_and_timed_out_leaving_no_socket` |
| only the first address tried | `a_name_giving_a_refused_address_then_a_live_one_connects_to_the_second` |
| a numeric address sent through the thread | `a_numeric_address_starts_no_lookup_thread` |
| the lookup's deadline ignored | `a_lookup_that_never_ends_times_out_at_its_deadline_and_an_abandoned_one_is_swept` (at the gate's 60 s, a wrong status, not a hang) |
| `http_parse_response`'s signature wrong in N's `typeck_call.nova` | `the_hir_dumps_agree_on_std_the_corpus_and_the_cases` (std's check and test parts differ) |
| `net_connect_timeout`'s `RT_FUNC_SIGNATURES` entry wrong in N's `mir.nova` | **not `s1_builds_the_golden_suite`,** which passes, a `declare`'s parameters not reaching the object code; caught by `the_mir_dumps_agree_on_the_corpus_and_the_cases`: "S0 declare ptr @nova_rt_net_connect_timeout_future(ptr, i64) / N declare ptr @nova_rt_net_connect_timeout_future(ptr)" |

All 27 are caught, 25 by the tests the spec named, one by a line part
4b added, and one by the `.ll` differential in place of the spec's test.
Part 4b ran one more for the doc example it added: the default body limit
at 20 MiB fails `max_body_bytes`'s doc test ("connection closed mid-body"
for its message).

The plan cut from this prototype adds fifteen more, for what no mutant
above shows failing, each run at its last commit by its own commands.
Ten are for the runtime's unit tests, so that each of the seventeen new
ones fails under some mutant: a partial response head's status negated
(`a_partial_response_head_is_status_one_and_carries_nothing_else`); a
response's minor version required to be 1, refusing an HTTP/1.0 head
(`a_response_head_without_a_reason_or_with_lf_line_ends_parses`); every
response error read as a malformed status line
(`each_malformed_response_head_is_its_errors_status_of_length_one` and
`more_response_headers_than_the_ceiling_is_error_two_and_the_ceiling_parses`);
a header's value length written as its name's
(`parses_a_response_with_two_headers`, the wall's test and
`a_response_header_value_with_bytes_over_0x7f_is_carried_as_it_is`); the
cap at nine
(`nine_lookups_that_never_end_start_eight_threads_and_the_ninth_waits_at_the_cap`);
a poisoned slot read as a lookup still running
(`a_poisoned_slot_is_a_failed_lookup_not_a_panic`, `TimedOut` at its
10 s deadline in place of `NotFound`); the system lookup given the host
without its port
(`localhost_connects_to_a_listener_on_127_0_0_1_in_either_order_of_its_addresses`;
"only the first address tried" leaves that test passing on a machine
whose `localhost` is `127.0.0.1` alone); a wake past the deadline, the
deadline compared with the time now rather than with the wake
(`the_interval_doubles_to_16_ms_and_a_wake_never_passes_the_deadline`);
a bracketed host taken as a name (`a_target_is_numeric_a_name_or_invalid`);
and a failed lookup's message made with `format!`
(`no_resolve_function_can_panic`). Five are for N's tables that no
mutant above touches, each a slip in one table, the two builtins taken in
turn: `NetConnectTimeout` listed in `GLOBAL` rather than `STD_ONLY`,
`HttpParseResponse` left out of `BUILTIN_VARIANTS` and
`net_connect_timeout` out of `BUILTIN_NAMES`, each failing the
resolution, HIR and MIR differentials; `HttpParseResponse` left out of
`BUILTIN_LOWERING` and `NetConnectTimeout` out of `RT_FUNC_VARIANTS`,
each failing the MIR differential alone. A differential names only the
first file where its two sides part, so each new case was also run alone
through S0 and through an N built from a copy of `selfhost/` under each
of N's seven edits. Two show their own subject, under the `GLOBAL` edit
alone: `_101` (S0's E0001 against N's "`net_connect_timeout` takes 2
arguments but 0 were supplied") and the reserved-word case's
`net_connect_timeout` line (S0's own function against N's builtin). The
others agree, or differ only by what every program's dump carries. Where
N's check of std fails (the `typeck_call.nova` signature,
`BUILTIN_VARIANTS`, `BUILTIN_NAMES`), `_101`, `_102` and the five check
cases differ by std's diagnostics, which N then adds to each program's
dump, and the MIR case's and the clean check case's MIR dumps by
`checked=false`. Those two `.ll`s differ by their `declare` under the
`RT_FUNC_SIGNATURES` edit, and N aborts on both under the
`RT_FUNC_VARIANTS` one. The WASM case, `get_on_wasm_is_e0092`, differs
under the `GLOBAL` edit by the resolution dump's listing of the builtins
in scope, which then names `net_connect_timeout` in every program's,
and under the `BUILTIN_NAMES` edit by N aborting (std's `WASM_ONLY`
builtins, seeded on WASM alone, the last of them named past the
shortened list's end). The `BUILTIN_LOWERING` edit changes none of the
new cases, none of which calls `http_parse_response`; the corpus shows
it. So these own verdicts, which N needed no change to give, no mutant
shows: `_102`'s own call, the reserved-word case's
`http_parse_response` line, the check and MIR cases' verdicts, and the
WASM case's E0092, which is the type checker's and which that case's
resolution dump does not carry.

### 13. The Selfhost job's lines (H11, H15)

The Selfhost job's lines are 80, 100 and 110 s on Linux, macOS and
Windows; on #158 it took 76.87, 97.17 and 96.42 s. The spec expected +1%
to +1.5% from 6.5a. Locally `selfhost.rs` grew **+13.7%** (§11's
interleaved runs), the pairs +8.0% to +17.3%; the sum of its tests' times
grew 692.6 s to 828.6 s (+19.6%), led by
`every_form_the_emitter_handles_occurs_in_the_compared_ll`, 63.4 to 114.2
s, which runs S0's and N's MIR and `.ll` of the whole corpus, the body
fuzzers, 36.2 to 50.4 s, and `n_build_and_check_answer_as_s0_does`, 18.7
to 28.1 s. Two causes show: every N invocation checks all of std, whose
check grew 14%, and the six new goldens are large corpus programs, their
S0 MIR and `.ll` 1.7 to 2.9 MB each. Applied to #158's times, +13.7%
gives about 87, 110 and 110 s: the Linux and macOS lines crossed and
Windows' at its line, and even the lowest pair, +8.0%, gives 83 and
105 s. Locally S0 runs at opt-level 0 and N on the debug runtime, where
the job runs S0 at opt-level 1 and N on the release runtime, which does
not remove either cause.

The user's ruling of 2026-12-08 on these figures: **H15**
"ทำตาม H11 ให้ CI ตัดสิน (แนะนำ)" ("follow H11, let CI decide",
recommended), over reducing the time first in another part of the
prototype or raising the lines here. So the plan goes on, these local
figures are recorded here, and this pull request's CI settles it: if its
Selfhost job crosses a line, the figures go to the user again, 6.2's
choice first, to accept the time, record it in the ledger and look again
at `main`'s next run.

### 14. What the prototype could not run, and what this pull request's CI runs first

Every part ran on one Linux machine. Not run there, so first run by this
pull request's CI: **macOS and Windows** altogether, the lookup thread
on both (`getaddrinfo`'s thread safety, and Winsock started by `std`'s
lookup, are general knowledge for CI to confirm), the order of
`localhost`'s addresses there, and the connect seam's `#[cfg(windows)]`
half, written and read, not built; the client's goldens and the 11 s
deadline test on slow runners, with wide bounds; **the Browser job's
`ssr.mjs`,** which fails here identically at the base and the tip, under
Playwright 1.63 where CI pins 1.56.1, while `blog.mjs` passes in
Chromium on the moved handlers; **`blog.mjs --release`,** which needs
`wasm-opt`, not installed here; **the Browser job's Lighthouse gate,** a
median Performance score of at least 95 over three runs on each page it
measures, the blog's on its async handlers among them, which no run has
measured since the handlers moved (Lighthouse is not installed here);
the MSRV job's `wasm32` step, which needs
1.78's `wasm32` target; the IPv6 connect test, which fails at the base
too on a machine without IPv6; and **the Selfhost job's lines** under
H15 (§13).
The Release workflow does not run: 6.5a changes no manifest, lock, build
script or release script. Its figures are the pull request's, not this
record's: they are in its body and its checks.

### 15. The rule

A handler is `fn(Request) -> Future<Response>`, and the server's request
deadline bounds the handler and the write together. The client's every
wait has a deadline, and its own task closes its socket by it. No
thread but the executor's runs Nova code or touches its heap; a runtime
thread is given owned Rust values and hands back owned Rust values. A
new runtime function is listed in S0's and N's tables in one commit,
appended to `STD_ONLY`. Every claim of a std module's `20-STDLIB.md`
section is held by a golden line, a doc test or a unit test, or left out
of it until one holds it; a claim of the module's own docs that no test
holds yet is named in its record, as §8 names `std/http`'s eight. The
records name `main`'s commits only, by 8 characters, and pull request
numbers; no local path, no person's name or email, no model identifier.

## Consequences

- **6.5b adds HTTPS** over this deadline and these limits: `rustls` and
  `webpki-roots` (H3), the handshake over the poller, the roots, a test
  certificate and a TLS test server, `Tls` gaining the handshake's and
  the certificate's failures, `https` to `http` refused with `Tls` as
  the spec recommends, and the Release workflow's run; on the user's
  word.
  **Amended 2026-12-13 (branch `claude/loving-archimedes-frtf5q-65b`, ADR
  0068):** 6.5b adds it so, on the user's H16 to H33, with `rustls`
  0.23.45 and `webpki-roots` 1.0.12, not the 1.0.9 H3's gloss named.
  `Tls` gains its producers: a failed handshake or a refused certificate,
  `TLS with <host>:<port> failed: ` and `rustls`'s words, and a redirect
  from `https` to `http`, refused with `Tls`, `a redirect from https to
  http is refused`, as the 6.5a spec recommended; `https is not supported
  yet`, its one producer here, goes. `http_client_api`'s two `https`
  lines and `http_client_redirects`' `/r/https` leave those goldens, so
  §12's mutant "`https` refused as `InvalidUrl`" has nothing left to
  catch.
- **6.6's threat model gains the client and the lookup thread:** the
  URL parser, the response parser and its walls, redirects across
  hosts, the deadline, and the thread's soundness argument (§5).
  **Amended 2026-12-18 (branch `claude/loving-archimedes-frtf5q-66`, ADR
  0069):** it does (`docs/security/threat-model.md`), and
  6.6 fuzzes the URL and response-head parsers through the client, under a
  test-only variable, `NOVA_TEST_LOOPBACK_ONLY`, that keeps every lookup a
  connect makes but `localhost`'s and every connect outside loopback away,
  beside `NOVA_TEST_TLS_ROOTS` and as unpromised.
- **6.9 builds on the awaiting handler:** each request builds two state
  objects, about 6% fewer requests a second here; one core and
  `FD_SETSIZE` remain 6.9's (ADR 0013).
- **The Selfhost job** is settled by this pull request's CI under H15
  (§13).
- **The 11 claims left out of §6** (§8): `http_client_api` now holds
  three, which §6 can take; the other eight wait for tests that hold
  them.
- **The spec's §10 items are additions:** keep-alive and pools, HTTP/2,
  a `Client` with settings, proxies from the environment, IDN, a
  deadline per address or "happy eyeballs", `bind` off the thread,
  `set-cookie` parsed into `cookies`, a cookie jar, `content-encoding`,
  streaming bodies, chunked requests, a public `Url`, a typed JSON
  decoder, a `ready` helper, UDP.
- **Frozen at `1.0.0`:** the handler type; the client's API; the
  `Response` the client returns, whose fields are all public, so no field
  for the final URL or a reason phrase can be added without a break;
  joined headers; the seventeen kinds.
- **Found, outside 6.5a:** std's `Server` writes a body in answer to a
  `HEAD`, which RFC 9110 §9.3.2 forbids, at the base too; and every
  evaluation of a string literal allocates, natively and under `nova
  run`. Each is for a later phase.

## References

- Spec: `docs/superpowers/specs/2026-12-08-phase-6-5a-the-http-client-and-handlers-that-await-design.md`,
  and the plan cut from this prototype,
  `docs/superpowers/plans/2026-12-09-phase-6-5a-the-http-client-and-handlers-that-await.md`
- `docs/phase-6-plan.md` §1's P8 and P9, §3 decisions 5, 11 and 12, §4's
  6.5, §5's CI time
- ADRs 0009 and 0013 (the thread), 0019 (the offset table), 0045 and 0046
  (`ui::ssr` and the blog), 0047 (the backlog), 0062 (decision 5), 0064
  (`docs/stability.md`'s "Before 1.0.0"), 0065, 0066
- `nova-spec/20-STDLIB.md` §6 and §16; `nova-spec/60-EXAMPLES.md` §5
- `httparse` 1.10.1; RFC 9110, RFC 9112 §6.3, RFC 3986 §5.2
