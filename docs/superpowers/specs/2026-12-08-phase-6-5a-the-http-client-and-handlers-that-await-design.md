# Phase 6.5a: the HTTP client over plain HTTP, and handlers that await

- **Date:** 2026-12-08. **Status:** approved by the user (2026-12-08),
  with H13 and H14 applied.
- **The user's decisions** of 2026-12-07, H1 to H12, and of 2026-12-08,
  H13 and H14, are quoted in §11, with the spec's own recommendations.
  By H1, 6.5 is two sub-phases: this one, and 6.5b, HTTPS over
  `rustls`, with its own spec. H3, the crates, is 6.5b's, quoted here
  for the record only.
- **Branch:** `claude/loving-archimedes-frtf5q-65a`, from `main` at
  `a60cfacb` (6.4 merged, #158, ADR 0066). Nothing is pushed without the
  user's word.
- **The records' rule:** every record this pull request writes names
  `main`'s commits only, by 8 characters; pull request numbers are
  allowed; no local or scratch path, no person's name or email, no model
  identifier; the user is "the user".
- **Inputs:** `docs/phase-6-plan.md` §1's P8 and P9 (`:112-120`), §2
  items 6 and 9 (`:240-246`, `:254-257`), §3 decisions 5, 11 and 12
  (`:326-330`, `:360-375`), §4's 6.5 (`:638-664`) and 6.9 (`:740-756`),
  §5's testing, dependencies and CI time (`:795-819`), risks 3, 6, 7 and
  9 (`:851-854`, `:863-869`, `:873-875`); ADR 0062 decisions 5, 10 and
  12; ADR 0064, ADR 0065 (`:526-527`) and `docs/stability.md`; ADRs
  0009, 0012, 0013, 0019, 0022, 0045 and 0046; `nova-spec/20-STDLIB.md`
  §6; the research of 2026-12-07 at `a60cfacb`; the 6.3 and 6.4 specs,
  and what 6.4's prototype, fact-checks, review and CI taught. Facts
  about `httparse` were read from its 1.10.1 sources, the version
  `Cargo.lock` holds (`:744-746`), and are cited "crate", with the file
  and line in that crate.

## 1. What 6.5a delivers

The plan's 6.5 is "the client half of `std/http`, and handlers that
await", and "may split into 6.5a (the client over plain HTTP, and the
handlers) and 6.5b (HTTPS), as its spec decides"
(`docs/phase-6-plan.md:639-641`). H1 splits it. 6.5a delivers, with no
new crate:
1. **Handlers that await** (H2, H9): a handler is `fn(Request) ->
   Future<Response>`; `Server::dispatch` is an `async fn`; the server
   awaits the handler under the one 10-second request deadline; every
   handler in std, the examples, the blog and the tests moved to the
   new form, and the compiler refusing the old one (§3.1).
2. **The client over plain HTTP** (H5, H6, H8, H10): `get(url)`,
   `post(url, content_type, body)` and `ClientRequest`, sent by
   `send()`, returning the server's own `Response`, with
   `Response::json_body()`; responses framed by `Content-Length`,
   chunked or the connection's close; redirects; one total deadline;
   size limits; the response head parsed by a new runtime function,
   `http_parse_response`, over `httparse` (§3.2, §3.3).
3. **Name lookups off the executor's thread** (H4): a host name is
   looked up on a thread of the runtime's, which touches no Nova
   object, and every address found is tried in turn, for the client and
   for `std/net`'s `connect`; a connect that takes the client's deadline
   and closes its socket when the deadline passes (§3.4).
4. **Errors** (H7): `HttpErrorKind` gains seven kinds, `Tls` among them
   (§3.5).
5. **Docs and tests:** `20-STDLIB.md` §6 brought up to date, the
   module's docs and doc tests; goldens against servers each test
   starts on `127.0.0.1:0`, no host name and no internet; the gate's
   case, a handler that awaits the client (§3.6, §5). **The check cost
   measured** (H11); **ADR 0067** and the notes (§8).

6.5b will add HTTPS: `rustls` and `webpki-roots` in the runtime, the
handshake over the poller, the roots, a test certificate and a TLS test
server, each with its own spec, prototype and pull request, and the
Release workflow's run (H1, H3). What 6.5a leaves ready for it: the
`Tls` kind, an `https` URL parsed and refused with it (§3.3.1, §3.5),
and the deadline and limits that will cover the handshake.

No new crate, `Cargo.lock` change, CI job, CI tool or rustup target; no
new error code. Two new runtime functions, `http_parse_response` and
`net_connect_timeout`, each in S0's and N's tables (§3.3.3, §3.4.4).
The pull request breaks every handler written as `fn(Request) ->
Response` (H2): before `1.0.0` "an approved design spec and ADR ...
stand in for an RFC" (`docs/stability.md:197-202`; ADR 0062 decision 5,
`docs/adr/0062-phase-6-scope.md:152-156`; `docs/rfcs/README.md:28-30`),
so this spec and ADR 0067 are that RFC.

## 2. The starting point

Read at `a60cfacb`; nothing built. S0 is the Rust compiler under
`crates/`, N the Nova compiler under `selfhost/`, std `std/`, the
runtime `crates/nova-runtime/`.

### 2.1 The server and its handler type

- `std/http` is a server only: "A handler is a plain function from a
  `Request` to a `Response`, so it cannot await anything" and "There is
  no HTTP client" (`std/http/lib.nova:8-9`, `:13-14`). Its header says
  why: §6's `pub type Handler = async fn(Request) -> Response` does not
  parse, so each handler is typed inline (`:57-63`).
- `pub record Server { routes: Vec<Route>, unmatched: Option<fn(Request)
  -> Response> }` (`:1542`) and `record Route { method: Method, pattern:
  [String], handler: fn(Request) -> Response }` (`:1546`). The six
  methods that take a handler: `get` (`:1582`), `post` (`:1599`), `put`
  (`:1613`), `delete` (`:1627`), `route` (`:1658-1663`) and `fallback`
  (`:1705`). Each route method returns a copy of the server, so calls
  chain.
- The stability snapshot pins the six signatures and a synchronous
  `dispatch` (`crates/nova-cli/tests/snapshots/stability__std_http.snap:69-81`).

### 2.2 `dispatch`, `serve` and the deadline

- `pub fn dispatch(self, req: Request) -> Response` (`:1738`): the
  first route whose method and pattern match answers, through a local,
  since "calling a fn-typed field directly, `r.handler(req)`, is `E0014`"
  (`:1754-1765`); else `405` with `allow`; else the fallback for a
  `GET` (`:1790`); else `Response::not_found()`. It touches no socket,
  so tests call it with a `Request` they build.
- `listen` binds and calls `listen_on` (`:1851-1858`), which accepts
  under a 100 ms tick and spawns `serve(self, conn)` for each connection
  (`:1877-1898`, `:1887`). `serve` keeps one buffer per connection,
  answers pipelined requests in order, and bounds each request by
  `SERVER_REQUEST_MS`, 10,000 ms (`:1528`), from the moment it takes
  the request up (`:1921-1962`). The bound is built as
  `timeout(Duration::from_millis(left), write_response(conn,
  s.dispatch(f.req)))` (`:1942-1945`): `s.dispatch(f.req)` is an
  argument, evaluated before `timeout` runs, so the handler runs outside
  the deadline today and cannot wait.

### 2.3 `Response`, `HttpError` and its kinds

- `pub record Response { status, headers: Map<String, String>, body:
  Bytes, cookies: [Cookie] }` (`:740-753`), every field public; its doc
  says `Server` keeps the connection open after a response (`:733-739`).
  `ok`, `text`, `html`, `json`, `redirect` and `not_found` are
  constructors (`:756-875`). `Response::json(v: JsonValue)` "takes the
  name section 6 gives a client-side decoder (`json<T: FromJson>(self)`):
  there is no client, and one type cannot have both" (`:859-862`).
- `HttpErrorKind` has ten kinds, "Why reading or parsing a request
  failed" (`:155-185`): `HeadTooLarge`, `TooManyHeaders`,
  `BadRequestLine`, `BadHeader`, `BadNewline`, `IncompleteHeadFields`,
  `SliceOutOfBuffer`, `InvalidUtf8`, `BodyTooLarge`, `Transport`. The
  first seven pair with the runtime's `ERR_*` codes
  (`crates/nova-runtime/src/http.rs:55-61`) through
  `http_error_kind_of` (`std/http/lib.nova:230-239`). `HttpError {
  kind, message }` is "The error `read_request` and
  `parse_request_head` return" (`:187-195`).
- **Three goldens match the kinds exhaustively,** each in a
  `kind_name` (`tests/runtime/http_keepalive.nova:199-212`, and the
  same function in `http_limits.nova` and `http_malformed.nova`): a new
  kind makes each E0020, "non-exhaustive match"
  (`crates/nova-typeck/src/check.rs:7967-7969`). The research did not
  count them.
- **`TimedOut` is taken.** `std/io`'s `IoErrorKind` has a `TimedOut`
  (`std/io/lib.nova:97`). std's variants glob into every module, the
  first module to export a name winning (`std_globbed_variants`,
  `crates/nova-resolver/src/lib.rs:2700-2727`; `or_insert`, `:3009`),
  and `$std.io` (`:2839`) comes before `$std.http` (`:2850`) in
  `STD_MODULES`. So were H7's `TimedOut` added to `HttpErrorKind`, a
  bare `TimedOut` would be `IoErrorKind`'s in every module but
  `std/http`, and `std/http`'s own there. A variant pattern of another
  sum is E0001, "`TimedOut` is not a variant of the matched type"
  (`check.rs:8075-8124`; N `selfhost/src/typeck_pattern.nova:424`); one
  qualified by its type's name matches (`check.rs:8126-8150`; N
  `:448`). The research did not see this either. It is why H13 names
  the new kind `Timeout` (§3.5).

### 2.4 `std/net`: a blocking lookup and the first address

- `connect(addr: String) -> Result<TcpStream, IoError>` is an `async
  fn` (`std/net/lib.nova:109-113`): "A host name is looked up first,
  blocking every task, and only the first address found is tried", and
  "Abandoning a `connect` under `std/time`'s `timeout` leaves its socket
  open until the program exits" (`:101-108`; the module's doc,
  `:10-14`). `bind` is not `async` and looks a name up the same way
  (`:246-256`).
- In the runtime, `resolve_addr` keeps the first address
  `ToSocketAddrs` gives (`crates/nova-runtime/src/net.rs:476-500`), and
  "this module does not attempt to make that lookup itself
  non-blocking"; `listen`'s lookup tries each address
  (`:332-351`). The connect itself is two-phase and non-blocking:
  `start_connect` resolves and issues the syscall (`:800-834`),
  `poll_connect` parks on write readiness with no deadline (`:869-911`,
  `:882`), and `finish_connect` reads `SO_ERROR` (`:839-864`), all
  behind `nova_rt_net_connect_future` (`:918-929`).

### 2.5 The executor, the poller, timers and futures

- One cooperative single-threaded executor per thread, no Tokio, no
  pool (`docs/adr/0009-async-execution-model.md:54-67`), because the
  collector's heap is thread-local (`:71-87`); `spawn_blocking` is not
  provided, since "there is no other thread" (`:107-111`).
- A parked task waits on one `Wait`: a deadline, another task, or a
  socket with an optional deadline
  (`crates/nova-runtime/src/task.rs:171-190`). `net.rs` stages socket
  waits through `stage_io_park` (`:722`); `connect`, `read`, `write`
  and `accept` park with no deadline, `read_timeout` with one
  (`:712-721`); `poll_sleep` stages a bare deadline (`:1671-1683`).
  The poller is `select` on Unix and `WSAPoll` on Windows behind one
  `#[cfg]` seam, consulted only where the ready queue drains
  (`crates/nova-runtime/src/poll.rs:11-18`; ADR 0013 `:52-86`). A
  poller thread or worker pool was declined, since every runtime table
  and the collector are `thread_local!` (ADR 0013 `:99-112`). `select`
  refuses a descriptor at or above `FD_SETSIZE`, and a task parked on
  one with no deadline is never woken (`:195-214`).
- **The runtime starts no thread in production:** the two thread
  spawns are in tests (`gc.rs:1054`, under `mod tests` at `:661-662`;
  `poll.rs:928`, under `:655-656`), and no `#[global_allocator]` is set
  anywhere (`git grep`), so the runtime's Rust heap is the system's.
- `std/time`'s `timeout(d, fut)` abandons `fut` on expiry, not cancels
  it: "free ... for a `join` (the joined task runs on independently),
  and for a `read` or `write` (the caller still holds the `TcpStream`
  and can close it)", but not for `connect`, whose socket leaks
  (`std/time/lib.nova:250-257`, `:295-301`). `spawn` and `JoinHandle`'s
  `join` (`std/task/lib.nova:110`, `:146`, `:171`); natively no task
  runs except under `block_on`, which returns only once every task has
  finished (`:12-14`).
- `Future<T>` is a type a program can write (`std/net/lib.nova:60-63`).
  **There are no `async` closures:** a closure is checked as a
  non-async function (`check.rs:5669-5673`; lifted with `is_async:
  false`, `:5763-5765`), and `async |n| ...` is P0001
  (`docs/superpowers/specs/2026-10-04-examples-03-04-inventory.md:169-170`).
  A bare `async fn` used as a value gets a wrapper that forwards its
  `Future<_>` unchanged (`check.rs:5838-5842`), so a named `async fn
  h(r: Request) -> Response` has the type `fn(Request) ->
  Future<Response>`, and so does a closure whose body calls one.
- **A stored async handler ran once in S0,** 2026-10-04, not over HTTP:
  a named `async fn` in a `fn(Request) -> Future<Response>` field,
  called through a local and awaited, and a router whose `async fn
  dispatch` awaited it (`inventory.md:161-168`;
  `nova-spec/20-STDLIB.md:579-585`). No `.nova` file at `a60cfacb`
  holds the type `fn(..) -> Future<..>` (`git grep`), so nothing shows
  N checks the shape as S0 does (§6 item 1).

### 2.6 `httparse`, and `std/dom`'s `fetch`

- `http_parse_request(buf: Bytes) -> [Int]` is one `STD_ONLY` builtin
  over `httparse::Request`, returning a table of byte offsets into the
  caller's buffer, status first, length 1 on any status but 0
  (`crates/nova-runtime/src/http.rs:1-30`, `:132-222`; ADR 0019 §1). It
  is `extern "C"`, not `"C-unwind"`, and must not panic, which
  `no_http_intrinsic_can_panic` holds (`:368`). Its walls are 8 KiB and
  100 headers (`:41`, `:48`).
- The runtime's `httparse` is 1.10.1 (`crates/nova-runtime/Cargo.toml:36`);
  it has `Response`, with `version`, `code` and `reason` (crate
  `src/lib.rs:604-615`), `Response::parse` (`:630`) and
  `parse_chunk_size` (`:1263`).
- WASM programs keep `std/dom`'s `fetch(url)` and `fetch_with(url,
  init)` (`std/dom/lib.nova:199-235`), an imported module; `std/http`
  is not compiled for WASM (`crates/nova-resolver/src/lib.rs:2902-2920`).
  The plan leaves the client native only (`docs/phase-6-plan.md:642`).

### 2.7 Who serves HTTP: every handler site

Counted by a script over the files (each `.get("/`, `.post("/`,
`.put("/`, `.delete("/`, `.route(<Method>` and `.fallback(`, the
pattern possibly on the next line; and each `.dispatch(`):

| File | Handlers registered | `dispatch` calls | Notes |
|---|---|---|---|
| `std/http/lib.nova` | 15, all in doc examples | 12 in doc examples, 1 in `serve` | 8 code sites of the type: `Server`, `Route`, the six methods |
| `std/ui/ssr/lib.nova` | 1 in code (`:308`), 5 in `ignore` doc blocks (`:339-345`, `:396-398`) | 0 | `answer` is a sync `fn` (`:317-326`) |
| `examples/03-http-server/src/main.nova` | 2 (`:32-34`) | 0 | inline closures |
| `examples/07-fullstack-blog/src/server.nova` | 20 (`:482-569`) | 0 | 19 routes and a fallback: 13 inline closures, `nowhere` six times, one fallback closure |
| `tests/runtime/http_listen_on.nova` | 2 | 0 | |
| `tests/runtime/http_routes.nova` | 23 | 2 | one `fn(Request) -> Response` local type |
| `tests/runtime/http_server_dispatch.nova` | 9 | 16 | |
| `tests/runtime/http_server_wire.nova` | 4 | 0 | one closure with a block body |

81 registrations and 31 `dispatch` calls in eight files; the research's
"about 75" was a grep that missed calls whose pattern is on the next
line. Besides: the snapshot (§2.1); the three goldens of §2.3; prose
in `nova-spec/20-STDLIB.md` §6, `examples/03-http-server/README.md:7-8`
("handlers written as closures") and the five `ignore` blocks above.
The blog's five functions the route closures call, `home` (`:283`),
`post_page` (`:291`), `login_page` (`:305`), `checked` (`:261`) and
`for_admin` (`:319`), have no other caller; `save` spawns its write
because a handler cannot await (`:224`; ADR 0046 `:48-50`).

### 2.8 `std/http` in the prelude: what its growth costs

`std/http` is in `STD_MODULES` (`crates/nova-resolver/src/lib.rs:2850`),
not `IMPORTED_STD`, so every native module sees its names, a module's
own item winning (`:2276-2296`). Every native program parses and
type-checks all of std, imported or prelude, with only code generation
skipping what `main` does not reach (the 6.4 spec's §2.2, re-verified
in 6.4's prototype); N's driver does the same. WASM programs and the
playground do not check `std/http`, but the playground parses every
native-only module on each compile, for E0092's names
(`crates/nova-resolver/src/lib.rs:2778-2800`). 6.4's figures: native
std's code from 4,920 to 6,492 lines, S0's check of hello world +31%,
N's +30%, `selfhost.rs` +2.65% in the plan's replay
(`docs/adr/0066-std-regex.md:467-473`). The Selfhost job's lines are
80, 100 and 110 s (ADR 0057 `:1476-1478`; ADR 0061 `:204-205`); on
#158 it took 76.87, 97.17 and 96.42 s, margins of 3.13, 2.83 and 13.58
s, and on `main` after the merge 73.75, 33.81 and 86.99 s (the CI runs'
logs).

## 3. The design

### 3.1 Handlers that await (H2, H9)

**The type.** One form, `fn(Request) -> Future<Response>`, the type a
named `async fn` taking a `Request` and returning a `Response` has
(§2.5). In `std/http/lib.nova`:

```nova
pub record Server { routes: Vec<Route>, unmatched: Option<fn(Request) -> Future<Response>> }
record Route { method: Method, pattern: [String], handler: fn(Request) -> Future<Response> }

impl Server {
    pub fn get(self, pattern: String, handler: fn(Request) -> Future<Response>) -> Server
    pub fn post(self, pattern: String, handler: fn(Request) -> Future<Response>) -> Server
    pub fn put(self, pattern: String, handler: fn(Request) -> Future<Response>) -> Server
    pub fn delete(self, pattern: String, handler: fn(Request) -> Future<Response>) -> Server
    pub fn route(self, method: Method, pattern: String, handler: fn(Request) -> Future<Response>) -> Server
    pub fn fallback(self, handler: fn(Request) -> Future<Response>) -> Server
    pub async fn dispatch(self, req: Request) -> Response
}
```

The six methods' bodies do not change. `dispatch`'s two calls await:
`return h(Request { ... }).await` (`:1757-1765`) and `Some(h) =>
h(req).await` (`:1790`); its doc's first line becomes "Returns the
response to `req`, from the handler that answers it, once that handler
has finished." `new`, `listen` and `listen_on` keep their signatures.

**`serve` awaits the handler under the one deadline (H9).** A private
`async fn` makes the handler and the write one future:

```nova
// The response to `req`, written to `conn`: one future, so the request's
// deadline bounds the handler and the write together.
async fn answered(s: Server, conn: TcpStream, req: Request) -> Result<Int, IoError> {
    let resp = s.dispatch(req).await
    write_response(conn, resp).await
}
```

and `serve`'s call (`:1942-1945`) becomes `timeout(Duration::from_millis(left),
answered(s, conn, f.req))`. The deadline still starts when `serve`
takes the request up; it now covers reading the rest of the request,
every await of the handler, and the write. Past it the connection
closes without a response, as for a stalled client today, and the
handler's future is abandoned: it is never resumed, and nothing tells
it (§2.5). A handler cut off while it awaits the client leaves the
client's own task to finish: the client sends each request from a task
of its own, which an abandoned `join` leaves running, and that task
closes its socket by the client's own deadline (§3.3.6). `serve`'s
`TimedOut =>` arm on an `IoError` (`:1930`) stays as written: the new
kind being `Timeout` (H13), a bare `TimedOut` in `std/http` is still
`std/io`'s, and needs no qualification (§3.5). `listen`'s doc says "a
malformed or oversized request, or one not read, handled and answered
within 10 seconds of the server starting on it, closes its connection
without a response"; shutdown is unchanged, a request in flight
finishing within its deadline.

**What awaiting changes in a server.** A handler now runs in turns: at
each `.await` other connections' handlers run, so what they share, such
as the blog's store and sessions, can change between two lines of one
handler. Before, a handler ran to its end without interleaving.
`Server`'s doc and §6 of `20-STDLIB.md` say so.

**Every site moved** (§2.7's table):
1. **`std/http/lib.nova`:** the eight code sites and `dispatch` above;
   `serve`; the module's `//!` text (`:8-9`, `:13-14`) and its example
   (`:26-47`); each of the 15 doc examples' handlers made a small named
   `async fn` in its example, and each of the 12 doc `dispatch` calls
   awaited in an `async fn main`, which std's doc tests run under
   `block_on` (`crates/nova-doc/src/doctest.rs:272-279`); the header's
   comment (`:57-67`) and the router's (`:1514-1519`) saying what ships.
2. **`std/ui/ssr/lib.nova`:** `answer` becomes `async fn answer(s:
   Served, req: Request) -> Response`, its body unchanged, so `serve`'s
   line `:308`, a closure that calls it, stays as written. `Dist::file`
   and `Dist::respond` stay synchronous, and the site's files are still
   read through `std/fs`'s builtins (ADR 0045 `:297-298` stays true of
   that code; awaiting the reads is a later change). The five `ignore`
   blocks call small `async fn`s, written so each would check.
3. **`examples/03-http-server/src/main.nova`:** `async fn home(req:
   Request) -> Response` and `async fn health(req: Request) ->
   Response` (Nova warns of no unused parameter), and `.get("/", home).get("/health", health)`; its
   README's "with handlers written as closures" (`:7-8`) becomes "with
   handlers written as `async fn`s". Its tests (`run_tests.rs:10974-11360`)
   do not change.
4. **The blog** (H12): `home`, `post_page`, `login_page`, `checked` and
   `for_admin` become `async fn`s, their bodies unchanged; `nowhere`
   becomes `|req: Request| unrouted(b, req)` over `async fn unrouted(b:
   Blog, req: Request) -> Response`, which returns `missing(b, visit(b,
   req), req)`; the fallback's body moves into `async fn from_dist(b:
   Blog, req: Request) -> Response`. The closures `checked` and
   `for_admin` take stay synchronous, `missing` and the pages too, and
   `save` still spawns its write (`:224`): only the handler form
   changes.
5. **The four goldens:** `http_listen_on`'s two handlers and
   `http_server_wire`'s four, `log_in` (`:82`) and the block-bodied
   closure (`:101-110`) among them, become `async fn`s;
   `http_routes`' `fn named(name: String) -> fn(Request) -> Response`
   (`:45`) returns `fn(Request) -> Future<Response>`, a closure calling
   an `async fn`, and its `main` and `ask`, and `http_server_dispatch`'s
   `main` and `status_of`, become `async`, each `dispatch` awaited.
   **Their `.stdout` files do not change:** what a request gets is the
   same.
6. **The three goldens of §2.3** gain the seven new kinds' arms (§3.5).
7. **The snapshot** (§5 item 7).

**What a program with a synchronous handler sees.** `.get("/", |_|
Response::text(200, "hi"))` is E0010, a type mismatch between
`fn(Request) -> Response` and `fn(Request) -> Future<Response>`, or
the closure body's form of it, "closure body has type `Response` but
its declared return type is `Future<Response>`" (`check.rs:3717-3722`,
`:5686-5690`), whichever S0 reports first; the prototype records the
exact words, and a check case holds them in both compilers (§3.7). A
named `fn h(r: Request) -> Response` passed as a handler is the same
E0010. A `dispatch` result used as a `Response` without `.await` is
E0010 too, `Future<Response>` against `Response`.

**The migration sentence,** in the CHANGELOG, §6's note and the
module's docs:

> A handler is now `fn(Request) -> Future<Response>`: write it as an
> `async fn` that takes a `Request` and returns a `Response`, and pass
> its name, as in `.get("/", home)`; where it needs values from around
> it, pass a closure that calls one, as in `|req: Request| page(store,
> req)`. A closure that returns a `Response` itself, such as `|_|
> Response::text(200, "hi")`, is now E0010. `dispatch` is awaited:
> `app.dispatch(req).await`.

**Closures.** Nova has no `async` closures (§2.5), so a closure's body
cannot await. A closure serves as a handler when its body calls an
`async fn` (or any function returning `Future<Response>`): its type is
then `fn(Request) -> Future<Response>`. That is the blog's and
`ui::ssr`'s form. A handler that awaits in its own body is a named
`async fn`. **No helper** such as `ready(v)`, an `async fn` returning
its argument, is added (the spec's recommendation): one more prelude
name, frozen at `1.0.0`, to save a line; it can be added later without
a break.

**N must check the same:** a record field and an `Option` of type
`fn(Request) -> Future<Response>`; a call through a local, awaited,
inside a `match` inside a `while`; a closure whose body calls an `async
fn`; an `async fn` used as a value; and E0010 for the old form. std's
bodies are dumped by both compilers in the HIR differential (§3.7), so
`std/http`'s new bodies must check alike; the prototype shows it first
(§6 item 1).

**The cost per request.** Each request now builds a state object for
`dispatch` and one for its handler, each polled (ADR 0009 `:61-65`).
The prototype measures `nova-bench-http` before and after; ADR 0067
records the figures for 6.9, with no limit set here.

### 3.2 The client's API (H5, H6)

Every public item, with its signature and its doc comment's first
line; each has a doc example that runs, against a server the example
starts on `127.0.0.1:0` (§3.6):

```nova
/// Sends a `GET` request to `url` and returns the response, after any redirects.
pub async fn get(url: String) -> Result<Response, HttpError>

/// Sends a `POST` request to `url` carrying `body`, sent as `content_type`, and returns the response, after any redirects.
pub async fn post(url: String, content_type: String, body: Bytes) -> Result<Response, HttpError>

/// A request for the client to send: a method, a URL, headers and a body, and the limits it is sent within.
pub record ClientRequest {
    method: Method,
    url: String,
    fields: Map<String, String>,
    content: Bytes,
    deadline_ms: Int,
    body_limit: Int,
    redirect_limit: Int,
}

impl ClientRequest {
    /// Returns a request for `method` to `url`, with no headers or body of its own, under the default limits.
    pub fn new(method: Method, url: String) -> ClientRequest
    /// Returns a copy of this request that sends the header `name` with `value`, in place of any value it gave that name before.
    pub fn header(self, name: String, value: String) -> ClientRequest
    /// Returns a copy of this request that sends `body`.
    pub fn body(self, body: Bytes) -> ClientRequest
    /// Returns a copy of this request that gives up once `ms` milliseconds have passed, from the start of `send` to the end of the response.
    pub fn timeout_ms(self, ms: Int) -> ClientRequest
    /// Returns a copy of this request that refuses a response whose body is longer than `n` bytes.
    pub fn max_body_bytes(self, n: Int) -> ClientRequest
    /// Returns a copy of this request that follows at most `n` redirects.
    pub fn max_redirects(self, n: Int) -> ClientRequest
    /// Sends the request and returns the response, after any redirects.
    pub async fn send(self) -> Result<Response, HttpError>
}

impl Response {
    /// Returns the body parsed as JSON.
    pub fn json_body(self) -> Result<JsonValue, JsonError>
}
```

- **`get(url)`** is `ClientRequest::new(Get, url).send().await`;
  **`post(url, content_type, body)`** is `ClientRequest::new(Post,
  url).header("content-type", content_type).body(body).send().await`.
- **`ClientRequest`'s fields are private** (H5), named apart from its
  methods, so no question arises of a field and a method sharing
  `body`; it is built only by `new`, as `Server` is (`:1542`), and a
  field added later breaks nothing (`docs/stability.md:108-110` names
  only a record whose fields are all public). Each builder returns a
  copy and leaves `self` unchanged, so calls chain, as `Server`'s do.
  `new`'s defaults are H8's: `timeout_ms` 30,000, `max_body_bytes`
  10,485,760 (10 MiB), `max_redirects` 10.
- **`header(name, value)`** lower-cases `name`; a second call with the
  same name replaces the first. It copies the map before inserting, as
  `route` copies the route table, a `Vec` being shared on assignment
  (`std/http/lib.nova:1631-1634`), so a request built from a shared base
  leaves the base as it was. A name that is not an HTTP token, or a
  value holding a carriage return, a line feed or a NUL, makes `send`
  return `BadHeader` naming the header, before anything is sent. A
  `host` or `user-agent` header replaces the client's own (the wire, below); a
  `content-length`, `transfer-encoding` or `connection` header is not
  sent, the client writing its own framing; the doc says so.
- **`timeout_ms(ms)`:** a value below 1 makes `send` return `Timeout`
  at once, before connecting. **`max_body_bytes(n)`:** a negative `n`
  is taken as 0. **`max_redirects(n)`:** a negative `n` is taken as 0;
  0 turns following off, a redirect then being returned as any response
  is (§3.3.5). A method that is not an HTTP token, such as
  `Unknown("MY METHOD")`, makes `send` return `BadRequestLine`.
- **`send()`** runs the exchange in a task of its own and joins it,
  `spawn(exchange(self)).join().await` (§3.3.6). A response of any
  status is `Ok`, a `404` or a `500` included; `Err` is a request that
  got no response it could read, as `std/dom`'s `fetch` says of its own
  (`std/dom/lib.nova:203-204`).
- **The `Response` the client returns** is the server's own type (H6):
  `status`; `headers`, names lower-cased, each value without the spaces
  and tabs around it, a name sent twice or more joined with `", "` in
  the order received (RFC 9110 §5.3), except `set-cookie`, of which the
  last is kept; the hop-by-hop fields `connection`, `keep-alive` and
  `transfer-encoding` removed, and `content-length` set to the body's
  length, except in the answer to a `HEAD` and in a `304`, where it is
  kept as sent, so that a handler may return what the client got and
  `to_bytes` writes a response whose framing is true; `body`, decoded
  from its framing; `cookies` empty: the response's `set-cookie` is not
  parsed into `Cookie`s, which the doc says. Which URL answered, after
  redirects, is not recorded (§9).
- **`json_body()`:** `parse` of the body read as UTF-8; a body that is
  not UTF-8 is `JsonError { msg: "the body is not valid UTF-8", at: 0 }`
  (`std/json/lib.nova:67-73`, `:642`). It does not look at
  `content-type`. §6 names a decoder `json<T: FromJson>(self)`, but
  `json` is the constructor (§2.3), `to_json` would read as `ToJson`'s
  method, and `FromJson` has impls for `Bool`, `String`, `Float` and
  `Int` only (`std/json/lib.nova:1395`, `:1429`, `:1444`, `:1458`, `:1568`), so H6 returns a
  `JsonValue`; a typed decoder can come later under another name.

**Three names join the prelude:** `get`, `post` and `ClientRequest`
(`json_body` is a method). No std module exports any of them, and no
std module has a top-level `get` or `post` (`git grep`). std's glob is
the lowest-priority binding, so a program's own item or import of the
name wins without an error (`crates/nova-resolver/src/lib.rs:2276-2296`;
test `:5171-5185`), as `tests/runtime/panic_unwrap.nova:1`'s own `fn
get` and several selfhost cases' do; a new prelude name is not
breaking (`docs/stability.md:114-117`). On WASM each is E0092, a name
of `std/http`, which WASM does not compile, as `Server` is today
(`crates/nova-resolver/src/lib.rs:2778-2800`).

**The request on the wire.** For `ClientRequest::new(Post,
"http://127.0.0.1:8080/items?x=1").body(b)`, the client writes:

```text
POST /items?x=1 HTTP/1.1\r\n
host: 127.0.0.1:8080\r\n
user-agent: nova\r\n
connection: close\r\n
content-length: <b's length>\r\n
<each header the request set, as name: value>\r\n
\r\n
<b>
```

- The request line: the method as written, the target (§3.3.1), and
  `HTTP/1.1`.
- **`host`:** the URL's host, lower-cased, with `:port` when the port
  is not the scheme's default, and an IPv6 address in brackets.
- **`user-agent: nova`,** with no version, so that no output moves when
  the version does (decided by H14; a request may set its own).
- **`connection: close`:** one connection per request (H8).
- **`content-length`:** when the body is not empty, and as `0` for a
  `POST`, `PUT` or `PATCH` without one. No `transfer-encoding`: the
  client never sends chunked.
- **No `accept-encoding`:** std has no gzip; a body a server encodes
  anyway is returned as sent.
- The request's own headers come after these, in its `Map`'s order,
  which can change from one run to the next, as a response's headers
  do (`std/http/lib.nova:744-746`). The whole request is written under
  the deadline (§3.3.6).

### 3.3 The protocol (H8, H10)

#### 3.3.1 URLs

A private parser, about 100 lines of Nova; no public `Url`, which would
freeze at `1.0.0`. ASCII only:

```text
url       = scheme "://" authority [ path ] [ "?" query ] [ "#" fragment ]
scheme    = "http" / "https"                  ; letters in either case
authority = host [ ":" port ]
host      = name / "[" address6 "]"
name      = 1*( letter / digit / "-" / "." )  ; an IPv4 address is one
address6  = 1*( hexdigit / ":" / "." )
port      = 1*5digit                          ; 1 to 65535
path      = "/" *( visible but "?" and "#" )
query     = *( visible but "#" )
```

- Every character must be visible ASCII, `!` to `~`: a space, a control
  character or a character outside ASCII is `InvalidUrl`; the client
  encodes nothing for the program. A host outside ASCII is therefore
  refused: IDN is out (§10).
- An `@` in the authority is `InvalidUrl`: user information is refused,
  so a password never travels in a URL.
- No port: 80 for `http`, 443 for `https`. A `:` with no digits, 0, or
  more than 65,535 is `InvalidUrl`.
- The target the request line carries is the path, `/` when it is
  empty, then `?` and the query as written. The fragment is dropped.
- The host is lower-cased. An `address6` that is not an IPv6 address
  fails when it is connected to, as `Connect`, the runtime's "invalid
  socket address" (§3.4).
- **`https` in 6.5a:** parsed, then refused with `Tls`, "https is not
  supported yet", before any lookup. 6.5b turns it on. The spec
  recommends `Tls` over `InvalidUrl`: the URL is not malformed, and a
  program that branches on the kind now branches where 6.5b's TLS
  failures will land. `Tls`'s one producer in 6.5a is this refusal.

#### 3.3.2 The exchange, step by step

`send` spawns `exchange(r)`, a private `async fn`, and joins it.
`exchange`:
1. Reads the clock (`Instant::now()`); a `timeout_ms` below 1 is
   `Timeout` at once. Checks the method and every header
   (`BadRequestLine`, `BadHeader`, §3.2), and parses the URL (§3.3.1).
2. For each hop: connects with `net_connect_timeout("host:port", left)`
   (§3.4.4), where `left` is what is left of the deadline (§3.3.6); a
   failed lookup is `Resolve` and any other failure `Connect`, each
   with the runtime's message, and a passed deadline `Timeout`, with
   §3.5's.
3. Writes the request (§3.2) as one `Bytes`, `conn.write` in a loop
   under `std/time`'s `timeout` with what is left; a failed write is
   `Transport`, with the stream's message.
4. Reads until `http_parse_response` finds a whole head (§3.3.3). A
   `100`, `102` or `103` head is dropped and the next head read from
   the bytes after it; a `101` is `BadResponse`, "101 Switching
   Protocols was not asked for". The connection closing before a whole
   head is `Transport`, "connection closed mid-head", as
   `read_request`'s words are.
5. Reads the body by its framing (§3.3.4), closes the connection, and,
   for a redirect it follows (§3.3.5), goes back to step 2 with the next
   URL; otherwise returns the response.

Every path closes the connection it opened: success, each error, and
the deadline.

#### 3.3.3 The response head: `http_parse_response` (H10)

A twin of `http_parse_request`, beside it in
`crates/nova-runtime/src/http.rs`, over `httparse::Response` (crate
`src/lib.rs:604-630`), with the same properties: `extern "C"`, no
panic, no Rust-side state, nothing copied, a status first and a table
of length 1 on any status but 0, the two passes before one scanned
allocation (`http.rs:132-222`).

- **The builtin:** `http_parse_response(buf: Bytes) -> [Int]`,
  `STD_ONLY`, native only; the symbol `nova_rt_http_parse_response`,
  MIR signature `(Ptr) -> Ptr`.
- **The table:** `[0]` the status, 0 for a whole head, 1 for a partial
  one, otherwise a negated error code; `[1]` the status code; `[2]` the
  number of headers, `n`; `[3 + 4i]` to `[6 + 4i]` header `i`'s name's
  start and length, then its value's; `[3 + 4n]` the offset where the
  body starts. `4 + 4n` elements, every offset counting bytes from the
  start of `buf`. Neither the reason phrase nor the minor version is
  carried: `Response` has no field for either, and the client closes
  the connection whatever the version.
- **The walls:** a head of at most 65,536 bytes, `RESPONSE_MAX_HEAD_BYTES
  = 64 * 1024`, and at most 100 headers, the request's
  `MAX_HEADER_COUNT` (`http.rs:48`) (H8). The client passes at most the
  first 65,536 bytes it has read, as `serve`'s `head_window` does
  (`std/http/lib.nova:2045-2048`), so body bytes read with the head do
  not count against the wall.
- **The errors,** the request's numbering (`http.rs:55-61`): 1 a head
  over the wall, 2 over 100 headers, 3 a malformed status line
  (`httparse`'s `Status`, `Token`, `Version` and any other), 4 a
  malformed header, 5 a bad line end, 6 a head without its version or
  code, 7 an offset outside the buffer. The client maps 1 to
  `HeadTooLarge`, 2 to `TooManyHeaders`, any other to `BadResponse`,
  "the response's head is malformed"; a header value that is not UTF-8
  is `InvalidUtf8`, as for a request (`:698-703`).
- **Pinned from both sides:** from Rust by unit tests beside
  `parses_a_request_with_two_headers` (`http.rs:248`), a whole head, a
  partial one, each error, the 65,536 wall, a value with bytes over
  `0x7F`, and `no_http_intrinsic_can_panic` (`:368`) taking the new
  function; from Nova through the client's goldens (§5), the function
  being private to `std/http`.

**Every place a runtime function is listed,** for this builtin and for
`net_connect_timeout` (§3.4.4), in one commit each (ADR 0065 §14), as
`HttpParseRequest` and `NetReadTimeout` are listed:
- **S0:** in `crates/nova-resolver/src/lib.rs`, the `Builtin` variant
  with its doc (as `:609-618`, `:830-843`), `name()` (`:1157`, `:1178`),
  `STD_ONLY`, from `[Builtin; 100]` to `[Builtin; 102]` (`:1245`), and,
  for `NetConnectTimeout`, the roster `the_net_builtins_are_std_only`
  (`:5058-5070`); in `crates/nova-typeck/src/check.rs`,
  `check_builtin_call`'s exhaustive hint match (`:4637`, as `:4701`,
  `:4716`), `builtin_signature` (`:9145`, as `:9261`, `:9279`) and the
  test `builtin_signatures_are_what_the_std_call_sites_use` (`:17323`,
  as `:17599`, `:17666`); in `crates/nova-mir/src/lib.rs`, the `RtFunc`
  variant (as `:418`, `:499`), its symbol (`:662`, `:677`), its MIR
  signature (`:865`, `:880`) and its WASM status, `Unavailable`
  (`:1068`, `:1072`); its lowering in `crates/nova-mir/src/lower.rs`
  (`:769`, `:786`); the JIT's symbol table in
  `crates/nova-runtime/src/lib.rs` (`:1186-1187`, `:1231-1232`); and
  the `extern` function. `RtFunc::ALL` is generated by the `rt_funcs!`
  macro (`crates/nova-mir/src/lib.rs:141-169`), which the Cranelift and
  LLVM backends iterate.
- **N:** in `selfhost/src/builtins.nova`, `BUILTIN_VARIANTS` (as `:84`,
  `:99`), `BUILTIN_NAMES` (`:206`, `:221`) and `STD_ONLY` (`:326`,
  `:341`); the signature in `selfhost/src/typeck_call.nova` (`:761`,
  `:776`); `BUILTIN_LOWERING` in `selfhost/src/lower_call.nova`
  (`:102`, `:117`); `RT_FUNC_VARIANTS` and `RT_FUNC_SIGNATURES` in
  `selfhost/src/mir.nova` (`:144`, `:159`; `:264`, `:279`), which the
  `.ll` emitter reads.
- **What follows by itself:** S0's `no_std_only_builtin_is_callable_from_user_code`
  iterates `STD_ONLY` (`check.rs:10334-10348`). The differential's 100
  numbered `check__no_std_only_builtin_is_callable_from_user_code_*`
  cases and its reserved-word case are a fixed harvest; two of each are
  added for the new names, so N is held to the same (§3.7).

#### 3.3.4 Framing

In this order (RFC 9112 §6.3):
1. **No body:** the answer to a `HEAD`, a `204` and a `304` have none,
   whatever their headers say; nothing more is read.
2. **`transfer-encoding`:** when present, its last coding, after the
   last comma, trimmed and in any case, `chunked`, is chunked; any
   other is close-delimited. `content-length` is then ignored.
3. **`content-length`:** digits only, at most 18 of them, or
   `BadResponse`, "content-length is not a whole number written in
   digits"; a second `content-length` header is `BadResponse`,
   "duplicate Content-Length header", as the request parser refuses any
   repeat (`std/http/lib.nova:630-632`); over `max_body_bytes`,
   `BodyTooLarge` before a byte of the body is read. Exactly that many
   bytes are read; the connection closing first is `Transport`,
   "connection closed mid-body"; bytes after them are ignored.
4. **Otherwise close-delimited:** read to the end of the stream.

**Chunked:** a size line of 1 to 15 hex digits, then any `;`
extensions, discarded, then a line end; that many bytes; a line end. A
line end is CRLF or LF alone, as `httparse` accepts for heads. The
size `0` ends the body; the trailer lines after it are read to an empty
line and discarded, counting against the 65,536-byte wall
(`HeadTooLarge`). A size line over 4,096 bytes, more than 15 digits, a
digit that is not hex, or a chunk not followed by a line end is
`BadResponse`, "malformed chunked body"; the stream ending before the
last chunk is `Transport`, "connection closed mid-body". Chunk
extensions and trailers are discarded, never returned.

**The body limit** holds for every framing: the sum of the chunks, or
the bytes read to the close, over `max_body_bytes` is `BodyTooLarge`,
checked before each chunk and after each read.

**Reading without quadratic copying.** Each read asks for at most
65,536 bytes, or what a `content-length` body still lacks, through
`read_timeout`. The pieces are kept in a `Vec<Bytes>` and joined once,
pairwise, so a body of `n` bytes in `k` pieces is copied about `log2 k`
times; `std/io`'s `read_all` concatenates each 4,096-byte read onto the
whole (`std/io/lib.nova:359-382`), which at 10 MiB would copy about 13
GB. The chunked decoder keeps a cursor into what it has buffered and
finds line ends with `byte_at`, never re-slicing the whole. The
prototype times a 10 MiB body under each framing (§6).

#### 3.3.5 Redirects

- **Followed:** `301`, `302`, `303`, `307` and `308` with a `location`
  header. Any other status, or one of these without `location`, is
  returned as it is.
- **How many (H8):** `max_redirects`, 10 by default. With 0 a redirect
  is returned as any response is; with `n` above 0, after `n` have been
  followed a further one is `TooManyRedirects`, "more than <n>
  redirects". A redirect's body is not read; its connection is closed.
- **The method:** after a `303`, and after a `301` or `302` answering a
  `POST`, the next request is a `GET` (a `HEAD` stays a `HEAD`) without
  the body, `content-type` and `content-length` dropped, as browsers
  and curl's `-L` do (RFC 9110 §15.4.2 to §15.4.4 allow it); otherwise,
  and always after a `307` or `308`, the method and the body are kept.
- **The location** is resolved against the request's URL as RFC 3986
  §5.2 resolves a reference: an absolute `http` or `https` URL, the
  scheme in either case; `//authority/...`, taking the current scheme;
  `/path`, the current authority; `?query`, the current path; anything
  else a relative path, merged with the current path up to its last
  `/`, then its `.` and `..` segments removed (§5.2.4). Its fragment is
  dropped. A location in another scheme, or one §3.3.1's rules refuse,
  is `BadResponse`, "a redirect's location cannot be followed"; an
  `https` one is 6.5a's `Tls` refusal (§3.3.1).
- **To another host:** when the next URL's scheme, host or port differs
  from the current one's, the request's own `authorization`, `cookie`
  and `host` headers are dropped, for that hop and every later one (H8).
- **`https` to `http` is refused** (H8). It cannot arise in 6.5a, which
  sends no `https` request; 6.5b refuses it, and this spec recommends
  `Tls` for it, for 6.5b to confirm.
- Each hop is a new connection, under the one deadline (§3.3.6).

#### 3.3.6 The deadline, the limits and the connection

- **One deadline per `send` (H8):** `timeout_ms`, 30,000 by default,
  from `send`'s start, over every hop: lookup, connect, write and every
  read. Each wait gets what is left: `net_connect_timeout(addr, left)`
  (§3.4.4), `timeout(Duration::from_millis(left), conn.write(..))`,
  `conn.read_timeout(max, left)`. When nothing is left the result is
  `Timeout`, "the request took longer than <ms> ms". No wait of the
  client is without a deadline, so even a socket `select` cannot watch
  (§2.5) ends as `Timeout`, not as a task that never wakes.
- **No socket leaks:** a connect cut off by the deadline is closed by
  the runtime (§3.4.4), not abandoned under `timeout` (§2.4); a write
  or read cut off leaves the stream to the client, which closes it, the
  case `std/time` calls free (`std/time/lib.nova:251-254`).
- **The client's own task** (the spec's recommendation): `send` is
  `spawn(exchange(self)).join().await`. When the caller is abandoned,
  by the server's deadline (H9, §3.1) or a program's own `timeout`
  around `get`, the joined task runs on, as `std/time` says of a join,
  until it finishes or its deadline passes, and closes its socket. The
  program does not end before it has, since natively `block_on` returns
  only once every task has finished (`std/task/lib.nova:12-14`); the
  doc says so. Without the task, an abandoned `send` would never run
  its close, and what H9 means, that the client's sockets close on the
  client's own deadline, would not hold. The docs advise a handler that calls an
  upstream to set `timeout_ms` under the server's 10 seconds.
- **Limits (H8):** a head of 65,536 bytes with at most 100 headers, the
  runtime's walls, with no setting; a body of `max_body_bytes`, 10 MiB
  by default, for every framing.
- **One connection per request,** `connection: close` sent, closed
  after the response; no pool, no keep-alive (§10).
- **Proxies are ignored:** `HTTP_PROXY`, `HTTPS_PROXY` and `NO_PROXY`
  are not read, which the docs say.

### 3.4 Name lookups (H4)

A new runtime module, `crates/nova-runtime/src/resolve.rs`, holds the
lookup table and starts the threads; `net.rs`'s two connect futures use
it.

#### 3.4.1 The resolver thread

A connect's first poll reads its `"host:port"` string.
- **A numeric address skips the thread:** a string that parses as a
  socket address (`str::parse::<SocketAddr>`: an IPv4 address with a
  port, or an IPv6 one in brackets with a port) is connected at once,
  with no lookup.
- **A name is looked up on a thread:** the string is split at its last
  `:` into a host and a port (no `:`, or a port that is not a number up
  to 65,535, fails at once, as today, "invalid socket address", kind
  `Other`); then `std::thread::Builder::new().name("nova-resolve")`
  starts a thread, with Rust's default stack, given the host as an
  owned `String`, the port, and an `Arc<Mutex<Option<io::Result<Vec<SocketAddr>>>>>`.
  The thread calls `(host, port).to_socket_addrs()`, `getaddrinfo` on
  each system as `std`'s own lookup is, keeps every address in the
  order the system gave, stores the result, and ends.

#### 3.4.2 How the waiting task learns the result

The research's two options: deadlines polled, or a wake through a
socket the poller watches. **This spec chooses polled deadlines, inside
the runtime:** the connect's poll function, finding the slot empty,
stages a bare deadline (`Wait::Deadline`) one interval ahead and
returns pending; woken, it looks again. The interval starts at 1 ms
and doubles to 16 ms, never past the connect's own deadline. Why:
- **Nothing new in the executor:** a deadline is a wake source the
  executor already has (`task.rs:171-190`); no descriptor is added, and
  the poller and its one `#[cfg]` seam (ADR 0013 `:52-86`) do not
  change. `task.rs` gains one narrow seam, `pub(crate) fn
  stage_deadline_park(at: Instant)`, beside `stage_io_park` (`:722`),
  so `net.rs` never builds a `Wait`, the module's rule (`:704-712`).
- **The same on three systems:** a wake needs a socket pair per
  executor, which Windows lacks for `WSAPoll`; a loopback TCP pair in
  its place is a listening socket other processes can reach.
- **Its cost is small and bounded:** a lookup ends at most 16 ms later
  than it could, with about 60 wakeups a second while it runs, each a
  lock and a look; a name in the hosts file is found in well under a
  millisecond, a DNS round trip takes milliseconds to tens of them, and
  a numeric host takes no lookup. Between checks the executor waits on
  its other sockets or sleeps, as before.
- A wake can replace it later without changing any Nova API.

H4's gloss, "a resolver thread waking the executor", is met this way:
the executor wakes on the interval and the task reads the thread's
answer.

#### 3.4.3 Every address, the cap, and abandonment

- **Every address,** in the order the system returns them, IPv6 and
  IPv4 alike, is connected in turn, each with all that is left of the
  deadline: a refused or failed address has its socket closed and the
  next is tried; when every one has failed, the last failure is the
  result. There is no share of the deadline per address and no "happy
  eyeballs" racing: an address that never answers can use the whole
  deadline, which the docs say (§10).
- **The cap:** at most 8 lookup threads alive at once, a count each
  thread lowers as it ends. A lookup started at the cap waits, polled
  as above, for a thread to end or for its deadline. A thread that
  cannot be started (`Builder::spawn` returning `Err`) fails the
  lookup, `NotFound`, "cannot look up <host>: " and the error.
- **Not cancellable, abandoned at the deadline:** past it the connect
  returns `TimedOut` and the lookup is left: its thread finishes
  `getaddrinfo`, stores into a slot nobody reads, and ends, the slot
  freed with the thread's `Arc`. A program exits without waiting for
  it.
- **The table:** `LOOKUPS`, a `thread_local!` map on the executor's
  thread from a lookup's id, held in the connect's state object, to its
  slot, its deadline, the addresses not yet tried and the socket in
  progress. An entry goes when its connect finishes. One whose future
  was abandoned under `std/time`'s `timeout` (a program's own, around
  `std/net`'s `connect`) is swept by the next connect's start once its
  deadline has passed, its socket in progress closed. With no deadline
  (`std/net`'s `connect`), an abandoned entry stays until the program
  exits, as that connect's socket does today.

#### 3.4.4 The connect with a deadline: `net_connect_timeout`

- **The builtin:** `net_connect_timeout(addr: String, ms: Int) ->
  Future<Int>`, `STD_ONLY`, native only; the symbol
  `nova_rt_net_connect_timeout_future`, MIR signature `(Ptr, I64) ->
  Ptr`; listed in every place §3.3.3 names. Its result is `net_connect`'s:
  0 with the new descriptor stashed, read with
  `decode_count(fs_take_bytes())`, or an `IoErrorKind` code with a
  message (`std/net/lib.nova:109-113`).
- **Its states:** on the first poll a deadline `ms` from now (`ms`
  below 0: none); a numeric address goes to connecting, a name starts
  a lookup (§3.4.1) and parks (§3.4.2). **Looking up:** the result
  taken, it goes to connecting with the first address; a failed lookup
  is `NotFound`, "cannot look up <host>: " and the system's message;
  the deadline passed, `TimedOut`, "timed out looking up <host>".
  **Connecting** (`platform_connect`, `net.rs:554`, `:676`): would-block
  registers the socket in the table and parks on write readiness **with
  the deadline**, `stage_io_park(sock, Interest::Write, Some(deadline))`;
  a synchronous failure moves to the next address. **Woken:** a socket
  error (`take_error`, as `finish_connect`, `:839-864`) closes the
  socket and moves to the next address; a connected socket
  (`peer_addr` answers) is the result; one still connecting is closed
  and `TimedOut`, "timed out connecting to <host>:<port>", once the
  deadline has passed, or parked again.
- **The addresses not yet tried** live in the table's entry, so the
  reason `resolve_addr` gave for trying one, "no place to hold the
  addresses not tried yet across a suspension" (`net.rs:485-486`), is
  met. `resolve_addr` (`:476-500`) goes, with its doc's caveats.
- **`net_connect` uses the same states with no deadline:** its symbol,
  its signature and both compilers' tables are unchanged;
  `nova_rt_net_connect_future` builds the state with `ms` of -1. So
  `std/net`'s `connect` looks a name up off the executor's thread and
  tries every address (H4), with its Nova code unchanged. Its docs
  change: the module's (`std/net/lib.nova:10-14`) and `connect`'s
  (`:101-108`) say "A host name is looked up on a thread of the
  runtime's while other tasks run, and each address it gives is tried
  in turn; the error is the last address's, or one of kind `NotFound`
  if the name cannot be looked up." A failed lookup was `Other` (the
  status map, `crates/nova-runtime/src/fs.rs:404-416`) and is now
  `NotFound` (§3.8). Abandoning a `connect` under `timeout` still
  leaves its socket open, `connect` having no deadline.
- **`bind` keeps its lookup on the executor's thread** (the spec's
  recommendation): it is not `async` (`std/net/lib.nova:252`), so it
  cannot wait for a thread without a signature change, a break for
  every caller; binding to a name is rare, and its doc already says the
  lookup blocks. `listen`'s runtime doc (`net.rs:332-351`) says `bind`
  alone still does.

#### 3.4.5 Why the first thread in production is sound

ADR 0009 and ADR 0013 refused threads because the collector's heap and
every runtime table are `thread_local!`, so a second thread that saw a
Nova object would race the collector (ADR 0009 `:71-87`; ADR 0013
`:99-112`). The resolver thread sees none:
- it is given a `String` it owns and a port, and gives back
  `Vec<SocketAddr>` through a `Mutex`: no Nova pointer crosses, either
  way;
- it runs only `std`'s `to_socket_addrs` and calls nothing in the
  runtime, so it touches no `thread_local!` (one it touched would be
  its own, empty, never the executor's);
- it allocates on the Rust heap alone, the system's allocator (§2.5),
  never through `gc::alloc`;
- only the executor's thread reads the result and turns it into a
  status, a stash and a socket in its own tables.

So ADR 0009's "there is no other thread" (`:107-111`) reads, in a
dated note, "no other thread runs Nova code or touches its heap"; ADR
0013's declined poller thread stays declined, for its reason, which
this does not touch; `spawn_blocking` stays unprovided, since a Nova
function on another thread is exactly what is unsound. Poll functions
stay panic-free (`net.rs:860-868`): a poisoned `Mutex`, the mark of a
thread that panicked, reads as a failed lookup, `NotFound`, "the lookup
failed".

#### 3.4.6 The three systems

Linux's and macOS's `getaddrinfo` are thread-safe, and on Windows
`std`'s lookup starts Winsock itself (general knowledge, for the
prototype and CI to confirm); the runtime's `ensure_wsa_started`
(`net.rs:655`) already runs before a connect. The order of `localhost`'s
addresses is each system's: the research could not read CI's runners',
and with every address tried a listener on `127.0.0.1` answers either
order. The prototype runs the thread on Linux; macOS and Windows first
run it in the pull request's CI (§6). The thread's name, stack, cap and
interval are not promised.

### 3.5 Errors (H7)

`HttpErrorKind` gains seven kinds, appended after `Transport` in H7's
order, each with a `///` line, and the type's doc becomes "Why reading
or parsing a request failed, or why a request the client sent got no
response it could read"; `HttpError`'s becomes "The error
`read_request`, `parse_request_head` and the client return", its
`message` doc naming the client's messages:

| Kind | When | Message |
|---|---|---|
| `InvalidUrl` | the URL breaks §3.3.1 | `invalid URL: ` and what: `the scheme is not http or https`, `no host`, `user information is not supported`, `the port is not a number from 1 to 65535`, `a character that is not visible ASCII` |
| `Resolve` | the host could not be looked up | the runtime's, `cannot look up <host>: ` and the system's message |
| `Connect` | no address took the connection | `cannot connect to <host>:<port>: ` and the last address's message |
| `Timeout` | the deadline passed | `the request took longer than <ms> ms` |
| `Tls` | in 6.5a, an `https` URL or redirect | `https is not supported yet` |
| `TooManyRedirects` | over `max_redirects` | `more than <n> redirects` |
| `BadResponse` | a response the client cannot read | `the response's head is malformed`, `101 Switching Protocols was not asked for`, `content-length is not a whole number written in digits`, `duplicate Content-Length header`, `malformed chunked body`, `a redirect's location cannot be followed` |

**Reused:** `BadRequestLine`, a method that is not a token; `BadHeader`,
a header the request cannot send; `HeadTooLarge`, a head or trailers
over 65,536 bytes; `TooManyHeaders`; `InvalidUtf8`, a header value;
`BodyTooLarge`; `Transport`, a write or read that fails or a connection
closed early. `BadNewline`, `IncompleteHeadFields` and
`SliceOutOfBuffer` stay the server's, the client's malformed heads
being `BadResponse`. The messages hold no part of the URL past its
host, so a token in a query does not reach a log through them.

**`Tls` unused but for one producer:** 6.5a's refusal of `https`
(§3.3.1); 6.5b adds the handshake's and the certificate's failures. The
kind is there now because a variant added after `1.0.0` breaks
(`docs/stability.md:110-111`).

**`Timeout`, not H7's `TimedOut`** (H13): `std/io`'s `IoErrorKind` has
a `TimedOut`, which every module sees first (§2.3), so the HTTP kind is
named `Timeout` and no std variant name is shared. A bare `TimedOut`
stays `std/io`'s in every module, `std/http` included, and a bare
`Timeout` is `HttpErrorKind`'s. So no qualification is needed in
`std/http`, and none is written: `serve`'s `TimedOut =>` arm on an
`IoError` (`:1930`) stays as it is, and the client matches `std/io`'s
`TimedOut` bare when it maps the runtime's statuses, the two names
reading apart. A program that writes `match e.kind { TimedOut => ... }`
on an `HttpError` by mistake still gets E0001, "`TimedOut` is not a
variant of the matched type", a compile error rather than a wrong
match. The docs show `Timeout`; the three `kind_name` goldens write it
(§3.1 item 6), and a check case holds the bare `TimedOut`'s E0001 and
the bare `Timeout`'s match (§3.7). None of the seven names is a
variant of another std type, `Timeout` included (`git grep`).

**The break:** a program that matches `HttpErrorKind` exhaustively,
such as the three goldens, is E0020 until it covers the seven kinds or
adds `_`; none outside `tests/runtime/` does in the repository (`git
grep`). Before `1.0.0` this is allowed by the same RFC as the handler
change (§1).

### 3.6 The docs

1. **`nova-spec/20-STDLIB.md` §6:** a dated amendment after
   2026-10-21's (`:627-658`), before the old code block, which stays as
   history: "**Amended 2026-12-.. (branch
   `claude/loving-archimedes-frtf5q-65a`, ADR 0067): the client over
   plain HTTP, and handlers that await.**" Then a `nova` block of §3.1's
   and §3.2's signatures, each with a one-line comment, and bullets:
   **Handlers** (the type, `dispatch` awaited, the one deadline,
   interleaving, the migration sentence); **The client** (`get`,
   `post`, `ClientRequest`, `send` in a task of its own, the `Response`
   it returns, `json_body`, the request on the wire); **URLs**;
   **Framing**; **Redirects**; **The deadline and the limits**;
   **Errors** (the seven kinds, `Timeout` among them, and the reused);
   **Name lookups** (the thread, every address, `std/net`'s `connect`
   too, `bind` not); **Not yet** (HTTPS in 6.5b; §10's list). The
   2026-10-21 amendment's "A handler is still synchronous" stays as it
   was written. A dated note under §1's index, after 6.4's (`:101-111`), the index
   line `std/http HTTP client + server` (`:17`) left as history: the
   client is built over plain HTTP, HTTPS waits for 6.5b.
2. **The module's `//!` docs** (`std/http/lib.nova:1-48`): a handler is
   an `async fn` from a `Request` to a `Response`, or a closure calling
   one; the client paragraph; chunked responses read, chunked requests
   still not (`:17-19` stays true of the server); "There is no HTTP
   client" goes. The example, a doc test, dispatches a request to an
   `async fn` handler, awaited, and `get`s from a one-request server
   built from `bind`, `accept`, `read_request` and `write_response`, as
   `read_request`'s own example is (`:1236-1256`), so it needs no
   listening loop and no `exit`.
3. **Every public item documented, with examples where std's tests ask:**
   `std_is_documented` fails on a public item, method or field without
   `///` docs (`crates/nova-doc/tests/std_docs.rs:7-27`),
   `every_std_module_has_an_example` on a module whose `//!` docs have
   no example that runs (`:29-46`), and
   `doc_std_runs_stds_doc_tests_inside_a_project_or_not` runs std's
   examples, `http` among its modules (`crates/nova-cli/tests/doc_test.rs:368-378`);
   the rule is the 3.5a spec's §12.2 and plan decision 6
   (`docs/phase-6-plan.md:331-338`). Each of the seven kinds and eleven
   client items has its `///` line; `get`, `post`, `ClientRequest::new`
   with `header` and `timeout_ms`, `send` and `json_body` carry
   examples against a server they start on `127.0.0.1:0`; `dispatch`'s
   and the route methods' examples await.
4. **Elsewhere:** `std/net`'s module doc and `connect`'s (§3.4.4);
   `std/ui/ssr`'s five `ignore` blocks (§3.1); `Response`'s doc on the
   client's responses (§3.2); `examples/03-http-server/README.md:7-8`;
   a dated note in `nova-spec/60-EXAMPLES.md` after its 2026-10-04 note
   (`:382-393`): `std/http`'s handlers are `fn(Request) ->
   Future<Response>` from 6.5a, and the listing's `async |..|` closures
   still do not exist. The runtime's own docs: `http.rs`'s module doc
   (two intrinsics), `net.rs`'s (lookups off the thread, every
   address), `stage_io_park`'s count of production sites (`task.rs:712-721`),
   `resolve.rs`'s.
5. **No doc claims more than the code does** (6.4's V2): each claim of
   §6's amendment and of the module docs is held by a golden line, a
   doc test or a unit test, which the review checks (§7).
6. **The CHANGELOG** (§8).

### 3.7 N and the differential

- **std's bodies, checked by both:** the HIR differential dumps every
  std body in its three parts, check, WASM and test, on both sides,
  byte for byte (`the_hir_dumps_agree_on_std_the_corpus_and_the_cases`,
  `crates/nova-cli/tests/selfhost.rs:4484`), so `std/http`'s new and
  changed bodies must check alike; P4's
  `n_checks_stds_bodies_beside_a_programs_impls_as_s0_does` (`:8199`)
  runs N's whole check with std; `s1_builds_the_golden_suite` (`:7013`,
  Linux) builds each new golden with N, equal to S0's `--release` byte
  for byte, so N compiles the client and the awaiting handler end to
  end; the token and AST dumps take the goldens as corpus files.
- **The tables:** the two builtins in N's six places (§3.3.3), in the
  commit that adds them to S0's (ADR 0065 §14). Nothing else both
  compilers have changes: the type checker, the async transform and MIR
  lowering are untouched in both. If the prototype finds N checking the
  stored async handler unlike S0 (§6 item 1), that is a bug in N, fixed
  in N in this pull request; one that needs S0 changed goes to the user.
- **New cases:** in `cases/check/`, `a_sync_closure_as_a_handler_is_e0010.nova`,
  `a_named_sync_fn_as_a_handler_is_e0010.nova`,
  `an_async_fn_and_a_closure_calling_one_are_handlers.nova`,
  `an_unawaited_dispatch_is_e0010.nova` and
  `a_bare_timedout_on_an_http_error_is_e0001_and_a_bare_timeout_matches.nova`;
  in `cases/mir/`, `a_dispatch_awaits_its_stored_handler.nova`; in
  `cases/resolve-wasm/`, `get_on_wasm_is_e0092.nova`; and the harvest's
  two numbered `no_std_only_builtin_is_callable_from_user_code` cases
  and two lines of the reserved-word case, for the two builtins.
- **The bootstrap:** N's own source changes in its four table files,
  so **N's `.ll` changes by those tables alone**, as 6.4's amendment
  found for its (item 2: 13,023,224 to 13,026,170 bytes); N calls
  neither `std/http` nor `std/net`'s `connect` (`git grep`), so the
  client adds nothing to it, and S1 == S2 == S3 holds
  (`the_bootstrap_holds_s1_s2_s3`, `:8696`). Expected: the same number
  of functions, the size up by the two entries' tables and strings; the
  prototype gives the figure and the plan's replay confirms it.

### 3.8 Departures, in one place

Each is recorded in ADR 0067 (§8):
1. **The handler type breaks before `1.0.0`** (H2): every
   `fn(Request) -> Response` handler stops compiling (§3.1). The plan's
   decision 5 named the break (`docs/phase-6-plan.md:326-330`); ADR
   0065's "6.5 may deprecate rather than break" (`:526-527`) is not
   taken; this spec and ADR 0067 stand in for the RFC (§1). ADR 0046's
   "handlers stay synchronous" (`:386-389`) gets a note.
2. **`post(url, content_type, body: Bytes)`** against §6's `post(url,
   body: [u8])` (`20-STDLIB.md:664`): a server needs the content type,
   and the byte type is `Bytes`.
3. **`json_body() -> Result<JsonValue, JsonError>`** against §6's
   `json<T: FromJson>(self)` (`:681`), and no `text()` or `bytes()`
   (`:682-683`): `json` and `text` are constructors, the body is a
   public field, and text is `body.to_string()` (§3.2).
4. **The first thread in production** (H4), against ADR 0009's "there
   is no other thread" (`:107-111`): sound for §3.4.5's reasons; dated
   notes on ADRs 0009 and 0013.
5. **`std/net`'s `connect` changes behaviour:** a name looked up off
   the thread, every address tried, a failed lookup `NotFound` where it
   was `Other`; `bind` does not change (§3.4.4).
6. **The kind is named `Timeout`, not H7's `TimedOut`** (H13):
   `std/io`'s `IoErrorKind` has a `TimedOut`, which every module sees
   first (§2.3), so no two std sum types share a variant name, and
   whether two may, "not established on this tree"
   (`std/http/lib.nova:114-115`), stays unasked, as `Method`'s
   `Unknown` left it (§3.5).
7. **`Tls` has a producer in 6.5a,** the refusal of `https` (§3.3.1),
   where it might have stayed unused until 6.5b.
8. **A client response is not written "as given":** its names are
   lower-cased, repeated ones joined, hop-by-hop fields removed and
   `content-length` set (§3.2); `Response`'s doc (`:744-746`) says
   which responses that is.
9. **Size:** 6.5a alone is estimated at 2,500 to 3,800 lines, against
   the plan's 1,500 to 3,000 for all of 6.5 (`:657-658`), as 6.4 went
   over (`:630-631`).

## 4. CI

**No new job, step, tool, crate, rustup target or `Cargo.lock` change**
in 6.5a: the thread is `std::thread`, the lock a `std::sync::Mutex`,
the parser the runtime's `httparse`. **The Release workflow does not
run:** it runs on a pull request that changes a manifest, the lock, a
build script or the release's scripts (`.github/workflows/release.yml:13-26`),
and 6.5a changes none; 6.5b will (H1).

**What each job runs newly:**
- **Test** (three systems; `.github/workflows/ci.yml:24`): in `cargo
  test` (`:73-78`), the client's goldens under `run`, `build` and GC
  stress, the moved server goldens, the deadline and diagnostic tests
  of §5, std's doc tests with the client's, the runtime's unit tests
  (the response parser, the resolver thread, the connect with a
  deadline), the snapshot; on Linux the release walk builds the new
  goldens with `clang-18`; `nova fmt --check std examples selfhost`
  (`:84-85`) the moved files.
- **Selfhost** (three systems; `:164`): the corpus with the new
  goldens, std's three HIR parts with the larger `std/http`, the new
  cases, P4's check; on Linux S1 builds the new goldens (`:215`) and
  the bootstrap checks the larger std with N's new tables (`:233`).
- **Browser** (`:281`): SSR and the blog in Chromium (`:320`, `:322`),
  on the moved handlers, unchanged in what they serve.
- **Playground** (`:375`): unchanged in what it compiles; it parses the
  larger `std/http` for E0092's names (§2.8), so hello world's compile
  time is measured (§6).
- **Clippy** (`:434`), **MSRV** (`:454`): the runtime's new Rust, on
  stable and on 1.78 (`std::thread::Builder`, `Mutex` and
  `AtomicUsize` are older than 1.78). **Installed and Packaged nova**
  (`:542`, `:602`): the runtime and std as before, no manifest change.
- **VS Code** as before; **Benchmarks** on `main` after the merge.

**The Selfhost job's lines (H11):** 80, 100 and 110 s (§2.8). On #158
the margins were 3.13 s on Linux and 2.83 s on macOS. The client and
the handler change grow the code every program checks (§2.8), N's
differential among them; the research's extrapolation from 6.4 is +1%
to +1.5% on `selfhost.rs`, about 1.2 s on Linux, within the margins but
not by much. The prototype measures it (§6); if this pull request's run
crosses a line, the user gets the figures with the merge question, and
the first choice offered is 6.2's (H11).

## 5. Testing

Test first: each test seen to fail before its code. **No test touches
the internet or names a host:** every server is the test's own, on
`127.0.0.1:0`, its port read back with `local_port`; the one lookup of
a name, `localhost`, is in a runtime unit test that passes with either
order of its addresses (§3.4.6). Fixed temporary names,
`nova-http-test-<name>`; a fresh `NOVA_HOME` where a test runs `nova`
in a project; `NO_COLOR` set wherever a diagnostic's lines are read
(6.3's Windows lesson); stdout's CRLF normalised, as
`run_with_and_without_stress` does (`crates/nova-cli/tests/run_tests.rs:9863-9877`).
**Time bounds are wide** (6.4's lesson): a test that waits for a
deadline asserts it was not met early and that it ended within about
ten times its length or 60 s, never a tight window.

1. **The client's goldens,** `tests/runtime/http_client_*.nova` with
   `.stdout`, each run by `golden_three_ways` (`run_tests.rs:12891-12913`),
   with GC stress but for `http_client_large`, built with `--release` by the walk and by S1, and
   listed in WASM's `LEFT_OUT` as "std/http, std/net"
   (`crates/nova-cli/tests/wasm_tests.rs:3081-3092`, held by `:3116`).
   Each program starts its servers in itself and ends with `exit(0)`,
   as `http_listen_on` does:
   - `http_client_api`: `get`, `post` and `ClientRequest` against a
     `Server` in the same program whose handlers echo the method, the
     target, the `host`, `user-agent`, `content-type` and
     `content-length` they got and the body; `header`, `body`,
     `timeout_ms`, `max_body_bytes`, `max_redirects`; a `404` and a
     `500` as `Ok`; `HEAD`; `json_body` on JSON and on a non-UTF-8
     body; every `InvalidUrl` of §3.5, an `https` URL as `Tls`, a bad
     method as `BadRequestLine`, a header with a line feed as
     `BadHeader`; a connect to a port the program bound and closed, as
     `Connect` (a refusal takes about 2 s on Windows,
     `run_tests.rs:10951-10953`).
   - `http_client_framing`: servers over a raw `TcpListener` that write
     each response by hand: `content-length`; chunked with extensions
     and trailers; close-delimited; `100 Continue` and `103` before a
     `200`; `101` as `BadResponse`; `204` and `304` with a
     `content-length` and no body; `HEAD`; a repeated header joined and
     two `set-cookie`s, the last kept; the hop-by-hop fields removed
     and `content-length` set; a duplicate `content-length`, a
     non-digit one, a malformed chunk size, each `BadResponse`; the
     stream ending mid-body, `Transport`; a head of 70,000 bytes,
     `HeadTooLarge`, and one of 60,000 bytes followed by a 100,000-byte
     body, accepted; 101 headers, `TooManyHeaders`; a header value
     with a byte over `0x7F` that is not UTF-8, `InvalidUtf8`; a body
     over `max_body_bytes` under each framing, `BodyTooLarge`.
   - `http_client_redirects`: `301`, `302`, `303`, `307` and `308` after
     a `POST`, the echo showing each method and body; every form of
     location (absolute, `//`, `/`, `?`, relative, `..`); a redirect to
     the second of two listeners, so another port, without
     `authorization` and `cookie`, and back to the first without them
     still; `max_redirects(0)` returning the `302`; a chain of 11,
     `TooManyRedirects`, and of 10, followed; an `https` location,
     `Tls`; an `ftp:` one, `BadResponse`.
   - `http_client_timeouts`: a server that accepts and never answers,
     a head sent in part, a body that trickles past the deadline, each
     `Timeout` with `timeout_ms(300)`, elapsed checked against the
     wide bounds above and printed only as `bounded true`.
   - `http_client_large`, without GC stress, since it allocates tens of
     megabytes: a large `max_body_bytes` with a 10 MiB `content-length`
     body, a 10 MiB chunked one in 4 KiB chunks and a 10 MiB
     close-delimited one, each read whole within the bound (§3.3.4).
   - **`http_handler_awaits`, the gate's case:** two servers in one
     program; the second's handler awaits `get` to the first and
     answers with what it got; the program, as a client, `get`s the
     second and prints the first's body. Another route's handler awaits
     `sleep` while a second request to the server is answered, showing
     the interleaving.
2. **The server's goldens moved** (§3.1 items 5 and 6): their runs
   (`run_tests.rs:9808-9925`) unchanged, their `.stdout` unchanged.
3. **The deadline covers the handler (H9),** `http_handler_deadline` in
   `run_tests.rs`, its program written to `nova-http-test-deadline`
   (not a golden, so neither walk waits for it): a handler awaits
   `ClientRequest::new(Get, upstream).timeout_ms(11000).send()` to a
   server that never answers; the outer client sees the connection
   closed with no response at about 10 s, and the upstream sees its
   connection closed at about 11 s, the client's own deadline. Bounds:
   at least 9.5 s and 10.5 s, at most 60 s each. Run once, under `nova
   run`.
4. **The sync handler's error:** a `run_tests.rs` test checks a program
   with `.get("/", |_| Response::text(200, "hi"))` and reads E0010 and
   its words (`NO_COLOR` set), and §3.7's check cases hold it in both
   compilers.
5. **The runtime's unit tests:** `http.rs`'s, of §3.3.3; in `resolve.rs`
   and `net.rs`, a numeric address starting no thread (a counter the
   tests read); `localhost` connecting to a listener on `127.0.0.1`;
   with a resolver replaced for the test, a name giving a refused
   address then a live one, connected to the second; a lookup that
   never ends, `TimedOut` at its deadline and its entry swept; nine
   lookups that never end, the ninth waiting at the cap; a poisoned
   slot, `NotFound`; and, with the connect syscall's outcome replaced
   for the test, a connect still pending at its deadline closed and
   `TimedOut`. A loopback connect settles at once, so only such a seam
   can hold the deadline's path without a network.
6. **std's doc tests** (§3.6 item 3), on three systems.
7. **The stability snapshot** `stability__std_http.snap` changes,
   written by `INSTA_UPDATE=always cargo test -p nova-cli --test
   stability` (`crates/nova-cli/tests/stability.rs:1-7`): a page for
   `ClientRequest`, `(private fields)` then its seven methods by name;
   `HttpErrorKind`'s seventeen kinds; `json_body` among `Response`'s
   methods; `Server`'s six handler types and `pub async fn dispatch`;
   `get` and `post` among the functions. `std/net`'s signatures and the
   other 21 std snapshots do not change.
8. **Counts that move:** `crates/nova-driver/tests/index_complete.rs:261`'s
   196 programs becoming 202, by the six new goldens, its comment
   (`:243-260`) naming them; `STD_ONLY`'s 100 (§3.3.3); the selfhost module counts, 22, 17
   and 23 (`crates/nova-cli/tests/selfhost.rs:3148-3153`, `:3204-3207`),
   do not, no module being added.
9. **The differential's cases** (§3.7).
10. **Example 03's tests, `blog_tests.rs` and `ssr_tests.rs`** pass
    unchanged on the moved handlers, as does the Browser job.

**Mutants,** once in the prototype, recorded in ADR 0067, each caught
by the test named. **Handlers:** `serve` awaiting `dispatch` before
`timeout` (`http_handler_deadline`); `send` awaiting `exchange` without
its own task (`http_handler_deadline`, the upstream never seeing its
connection closed); `dispatch` not awaiting the fallback (`http_routes`,
`http_listen_on`). **The wire and framing** (`http_client_api`,
`http_client_framing`): no `host` header; `content-length` ignored, the
body read to the close; chunk extensions kept in the size; trailers
kept in the body; a `100` returned as the response; a body read after a
`HEAD`, `204` or `304`; a repeated header's last value kept; body bytes
counted against the head's wall; the runtime's response wall at 8,192
(also `http.rs`'s unit test); no body limit for a close-delimited body.
**Redirects** (`http_client_redirects`): a `303` keeping the `POST`; a
`307` turned into a `GET`; `authorization` kept across hosts; an
eleventh redirect followed; a relative location resolved against `/`.
**Errors and deadlines:** `https` refused as `InvalidUrl`
(`http_client_api`); a client read without a deadline
(`http_client_timeouts`); pieces concatenated one by one
(`http_client_large`'s bodies, sized in the prototype to pass the bound only when joined
pairwise). **The runtime:** the connect parked with no deadline (the
seam test); only the first address tried (the two-address test); a
numeric address sent through the thread (the counter test); the
lookup's deadline ignored (the never-ending lookup). **N:** the
signature of `http_parse_response` wrong in `typeck_call.nova` (std's
HIR differential); `net_connect_timeout`'s `RT_FUNC_SIGNATURES` entry
wrong (`s1_builds_the_golden_suite`).

## 6. The prototype

A local branch from the spec's commit, never pushed, before the plan,
as 6.3's and 6.4's. It finds out, first:
1. **N checks a stored async handler as S0 does** (the research's open
   question): the handler change alone, `std/http` and the eight files
   moved; std's three HIR parts equal; P4's check; S1 builds the four
   moved goldens byte for byte; the check cases of §3.7 agree. If N
   differs, that is fixed in N before anything else (§3.7).
2. **The check cost (H11),** at `a60cfacb` and after each part, as 6.4
   measured (`docs/adr/0066-std-regex.md:467-473`): `cargo test
   --workspace`'s time; `selfhost.rs`'s; S0's `nova check` of hello
   world, debug and release, and N's, median of five, after a `cargo
   build` so like is compared with like; the playground's compile of
   hello world under Node, first and median of five; native std's code
   lines. Each figure goes to ADR 0067 and the plan's note.
3. **The resolver thread on Linux:** `localhost` and a numeric host;
   a lookup past its deadline; the cap; the thread count seen from
   `/proc`. On macOS and Windows it first runs in the pull request's
   CI; what the prototype cannot run is listed for the review.
4. **The twin intrinsic:** the table pinned from Rust, the walls, a
   10 MiB body under each framing in debug and release, and the pieces'
   join against one-by-one concatenation (the size the concatenation mutant needs, fixed).
5. **Every moved site:** the eight files of §2.7 build and their tests
   pass; the blog and SSR in Chromium if the machine has it (else the
   Browser job first); example 03's tests; the doc tests.
6. **The gate's case** and `http_handler_deadline` (§5 items 1 and 3).
7. **The connect with a deadline:** its seam test, and that no socket
   stays in the table after a timed-out connect (`SOCKETS` read in the
   test).
8. **`nova-bench-http`** before and after the handler change, for
   ADR 0067 and 6.9 (§3.1).
9. **N's `.ll`** (§3.7), the bootstrap, the snapshots, `nova fmt
   --check`, Clippy on stable and `cargo check` on 1.78, and §5's
   mutants.

**No draft pull request** (recommended): every part runs on Linux; the
first macOS and Windows runs are the pull request's CI, fixed in the
review's fixes if they differ, as 6.3 and 6.4 did. If a decision cannot
hold (N unlike S0 in a way that needs S0 changed, a Selfhost line
crossed by far, the thread unworkable on a system), the user is asked
before the plan.

## 7. The cut

One pull request, "Phase 6.5a: the HTTP client over plain HTTP, and
handlers that await", in tasks, test first, each a commit, merged by
rebase on the user's word:
1. `docs: the Phase 6.5a spec is approved`;
2. `Plan Phase 6.5a: the HTTP client and handlers that await, and the
   spec's dated amendment`;
3. `std/http: handlers that await, under the request's one deadline`
   (§3.1: the type, `dispatch`, `serve`, every site of §2.7, the
   snapshot, the check and MIR cases, `http_handler_deadline`'s server
   half with a handler that sleeps);
4. `runtime: name lookups on a thread, every address tried, and
   net_connect_timeout` (§3.4: `resolve.rs`, the connect's states, the
   builtin in S0's and N's tables, `std/net`'s docs, the unit tests);
5. `runtime: http_parse_response, in S0's and N's tables` (§3.3.3, its
   unit tests);
6. `std/http: the client: URLs, ClientRequest, get, post and framing`
   (§3.2, §3.3.1 to §3.3.4, §3.3.6, §3.5: the seven kinds, the three
   goldens' arms, `json_body`; `http_client_api`, `http_client_framing`,
   `http_client_timeouts`, `http_client_large`; the snapshot; the doc
   tests);
7. `std/http: redirects` (§3.3.5; `http_client_redirects`);
8. `std/http: a handler that awaits the client` (`http_handler_awaits`,
   `http_handler_deadline` whole);
9. `docs: the client and the handlers in 20-STDLIB.md, and the READMEs`
   (§3.6);
10. `docs: ADR 0067, the client and handlers that await, and the notes
    for 6.5a` (§8), before the review, so the review reads the records
    too;
11. `6.5a: the review's fixes`.

Each commit leaves the workspace's tests, the differential and `nova
fmt --check` passing, std documented and the snapshot current. About
2,500 to 3,800 lines (the research's estimate): the client 1,000 to
1,800 in `std/http` with its docs, the handler change about 300 across
the sites, the runtime 500 to 850 with its tests, tables about 30, tests
900 to 1,500.

## 8. Records

- **ADR 0067, `docs/adr/0067-the-http-client-and-handlers-that-await.md`:**
  H1 to H14 quoted; the handler type and the deadline; the client's API,
  wire, framing, redirects, limits and errors; the resolver thread, why
  it is sound, the polled wake, the cap; the two builtins; §3.8's
  departures; the check cost before and after, `nova-bench-http`'s
  figures, N's `.ll`; the mutants. Consequences: 6.5b adds HTTPS over
  this deadline and these limits; 6.6's threat model gains the client
  and the resolver thread; 6.9 builds on the async handler; §10's items
  are additions.
- **`CHANGELOG.md`'s `[Unreleased]`,** after 6.4's lines, each ending
  "(6.5a, ADR 0067)". **Added:** the HTTP client, `get`, `post` and
  `ClientRequest`, over plain HTTP, with `Response::json_body`,
  redirects, one total deadline and size limits; `std/net`'s `connect`
  looking a name up without stopping other tasks, and trying every
  address. **Changed:** **a handler is now `fn(Request) ->
  Future<Response>`,** with the migration sentence (§3.1), and
  `Server::dispatch` is `async`; `HttpErrorKind` gains seven kinds, so
  an exhaustive `match` on it needs seven arms; `std/net`'s `connect`
  reports a failed lookup as `NotFound`.
- **`nova-spec/20-STDLIB.md`** §6 and §1's note (§3.6).
- **The plan:** a dated note after 6.5's entry (`docs/phase-6-plan.md:664`):
  6.5 split into 6.5a and 6.5b (H1), what 6.5a built, its figures and
  departures, 6.5b to come; "This plan's `path:line`s stay `4fe11d55`'s."
- **The master spec:** a dated note under Phase 6, after 6.4's
  (`nova-spec/00-MASTER-SPEC.md:1007-1018`): P9's client, over plain
  HTTP, with handlers that await.
- **Dated notes, not edits:** ADR 0009 (`:107-111`) and ADR 0013
  (`:99-112`), the resolver thread (§3.4.5); ADR 0046's synchronous
  handlers (`:386-389`) and "Handlers that await" left out (`:469`);
  ADR 0047's backlog line (`:444`); ADR 0019, the response's twin of
  its boundary; `nova-spec/60-EXAMPLES.md` (§3.6). ADR 0045's
  `:297-298` stays true and is not noted. `docs/stability.md` does not
  change: its "Before 1.0.0" covers the break.

Each note and the ADR take the day of the commit that writes them; the
user's decisions stay 2026-12-07 (H1 to H12) and 2026-12-08 (H13 and
H14).

## 9. Risks

1. **The check cost** (H11): every native program, N's differential
   and the playground's parse pay for the larger `std/http`; the
   Selfhost job's margins were 3% to 4% on #158. Measured; a line
   crossed goes to the user.
2. **N and the stored async handler:** never shown (§2.5); the
   prototype's first item.
3. **The first thread:** `getaddrinfo` differs by system and can hang
   for its own timeouts; the thread is abandoned at the deadline, the
   cap bounds how many hang, and std/net's `connect`, with no deadline,
   waits as long as the system's lookup does.
4. **Interleaving:** handlers that await see shared state change
   between two lines (§3.1); documented, the blog's saves unchanged
   (H12).
5. **Frozen at `1.0.0`:** the handler type; the client's API; the
   `Response` the client returns, whose fields are all public, so no
   field for the final URL or a reason phrase can be added without a
   break; joined headers; the seventeen kinds.
6. **No HTTPS until 6.5b,** and none in 1.0 if the user declines its
   crates (plan risk 3, `docs/phase-6-plan.md:851-854`).
7. **Slow runners:** deadline tests with wide bounds (§5); the 11 s
   deadline test runs once.
8. **TechEmpower** (6.9): each request gains two state objects;
   measured, not limited (§6 item 8). One core and `FD_SETSIZE` remain
   6.9's (ADR 0013 `:195-214`).

## 10. Not in 6.5a

- HTTPS, `rustls`, `webpki-roots`, roots, test certificates and a TLS
  test server: 6.5b (H1, H3).
- Keep-alive and connection pools; HTTP/2; a `Client` with settings.
- Proxies from the environment; IDN; per-address deadlines or "happy
  eyeballs"; `bind` off the thread.
- `set-cookie` parsed into `cookies`, a cookie jar; gzip or any
  `content-encoding`; streaming bodies; chunked requests, from the
  client or to the server.
- A public `Url`; a typed JSON decoder; a `ready` helper; UDP.

## 11. Decisions

The user's, H1 to H12 of 2026-12-07, after "เริ่ม 6.5 ได้เลย" ("start 6.5"),
and H13 and H14 of 2026-12-08, on this draft, quoted as given: each
option's name in Thai ends "(แนะนำ)", "recommended"; the text after it
says what was chosen.

- **H1** "6.5a แล้ว 6.5b (แนะนำ)": 6.5 splits: 6.5a, the client over
  plain HTTP and handlers that await, no new crate, this spec; then
  6.5b, HTTPS with `rustls`, with its own spec, prototype, plan and pull
  request; the Release workflow runs on 6.5b only (§1, §4).
- **H2** "async อย่างเดียว (แนะนำ)": handlers are `fn(Request) ->
  Future<Response>` only; every site moved; this spec and ADR 0067 stand
  in for the RFC before `1.0.0` (§3.1, §3.8).
- **H3** "runtime + dev-dep สำหรับ test (แนะนำ)": 6.5b's: `rustls`
  0.23.45 (`ring`, `std`, `tls12`, no default features) and
  `webpki-roots` 1.0.9 for `nova-runtime`, `rustls` a dev-dependency of
  `nova-cli` for a TLS test server. Recorded here only.
- **H4** "thread หา DNS + ลองทุก address (แนะนำ)": a host name is looked
  up on a runtime thread that touches no Nova object, every address
  tried in turn, for the client and `std/net`'s `connect`; the task
  learns the answer by polled deadlines, the spec's choice (§3.4).
- **H5** "get, post + ClientRequest (แนะนำ)": `get(url)`, `post(url,
  content_type, body: Bytes)` and `ClientRequest::new(method, url)` with
  `header`, `body`, `timeout_ms`, `max_body_bytes`, `max_redirects` and
  `send().await`, each giving `Result<Response, HttpError>`; private
  fields (§3.2).
- **H6** "ใช้ Response เดิม + json_body() (แนะนำ)": the client returns
  the server's `Response`; `json_body() -> Result<JsonValue, JsonError>`
  (§3.2).
- **H7** "เพิ่ม kind ใน HttpErrorKind (แนะนำ)": `HttpErrorKind` gains
  `InvalidUrl`, `Resolve`, `Connect`, `Timeout` (H7's `TimedOut`,
  renamed by H13), `Tls`, `TooManyRedirects` and `BadResponse`, `Tls`
  from 6.5a (§3.5).
- **H8** "30 วิ / 10 redirect / 64 KiB / 10 MiB (แนะนำ)": a total
  deadline of 30 s; 10 redirects, the `authorization` and `cookie`
  headers dropped across hosts, `https` to `http` refused; a head of 64
  KiB with 100 headers; a body of 10 MiB; one connection per request; no
  proxy from the environment (§3.3).
- **H9** "นับรวม deadline เดียว (แนะนำ)": the server's 10 s request
  deadline covers the handler's awaiting; past it the connection is cut;
  the client's sockets close on the client's own deadline (§3.1,
  §3.3.6).
- **H10** "ใน Rust ด้วย httparse (แนะนำ)": the response head is parsed
  in Rust, by `http_parse_response` over `httparse::Response`, a new
  builtin in S0 and N (§3.3.3).
- **H11** "ยอมรับและวัดใน prototype (แนะนำ)": as 6.4's R4: the check
  cost measured in the prototype; a Selfhost line crossed goes to the
  user with the figures, 6.2's choice offered first (accept the time,
  record it in the ledger, and look again at `main`'s next run), then
  the alternatives; nothing in CI changes without the user's word (§4, §6).
- **H12** "แค่เปลี่ยนรูป handler (แนะนำ)": in the blog only the handler
  form changes; its saves stay as they are (§3.1).
- **H13** "เปลี่ยนเป็น Timeout (แนะนำ)" (2026-12-08): H7's `TimedOut` clashed with
  `std/io`'s `IoErrorKind::TimedOut` (§2.3), so the new kind is
  `HttpErrorKind::Timeout`, a departure from H7's name, recorded; a bare
  `TimedOut` stays `std/io`'s in every module, `std/http` included
  (§3.5, §3.8).
- **H14** "รับทั้งสองจุด (แนะนำ)" (2026-12-08): both changes of behaviour are
  taken: `std/net`'s `connect` returns `IoErrorKind::NotFound` for a
  failed lookup, every address tried; the client sends `user-agent:
  nova` by default, which a request's `header` replaces (§3.2, §3.4.4,
  §3.8).

**Made in this spec, each the spec's recommendation, approved with it:**

1. The file names: `...-phase-6-5a-the-http-client-and-handlers-that-await-design.md`,
   ADR 0067 `the-http-client-and-handlers-that-await`.
2. `serve`'s private `answered`, the handler and the write one future
   under the deadline (§3.1).
3. No `ready` helper; handlers as `async fn`s or closures calling one
   (§3.1). The blog's two small `async fn`s, `unrouted` and
   `from_dist`; `ui::ssr`'s `answer` made `async` with its reads
   unchanged (§3.1).
4. `ClientRequest`'s private field names, apart from its methods; the
   rules for a bad method (`BadRequestLine`), a bad header
   (`BadHeader`), framing headers a request sets, and values below 1 or
   0 (§3.2).
5. `send` in a task of its own, so H9's abandoned callers leak no
   socket (§3.3.6).
6. The client's `Response`: names lower-cased, repeated headers joined
   but `set-cookie`, hop-by-hop fields removed, `content-length` set,
   `cookies` empty (§3.2).
7. The request on the wire: `user-agent: nova` (decided by H14),
   `connection: close`, `content-length` for a body or a `POST`, `PUT`
   or `PATCH`, no `accept-encoding` (§3.2).
8. `https` refused with `Tls` in 6.5a; `Tls` recommended for 6.5b's
   refusal of `https` to `http` (§3.3.1, §3.3.5).
9. The name of the kind for a passed deadline: decided by H13 (above),
   `Timeout` (§3.5).
10. The URL grammar; the table of `http_parse_response`, without the
    reason or the version; the framing order; chunked's limits; reads
    of 64 KiB joined pairwise (§3.3).
11. Redirects: `max_redirects(0)` returning the redirect, the method
    rules, RFC 3986's resolution, `host` dropped too across hosts, a
    redirect's body unread (§3.3.5).
12. Polled deadlines for the lookup (1 ms doubling to 16 ms), the cap
    of 8, `LOOKUPS` and its sweep, `stage_deadline_park`; one builtin,
    `net_connect_timeout`, with `net_connect` reusing its states and
    unchanged in the tables (§3.4).
13. A failed lookup `NotFound` for `std/net`'s `connect`, every address
    tried: decided by H14 (above); `bind` unchanged (§3.4.4).
14. The error messages of §3.5, none holding more of the URL than its
    host.
15. The goldens, the deadline test, the runtime's seams, the
    differential's cases and the mutants (§5, §3.7).
16. No draft pull request; the eleven commits in their order; §8's
    records, dated notes where history stands (§6 to §8).

## 12. Gate

6.5a is done when its pull request is merged by rebase on the user's
word, CI green on it and on `main`'s merged commit, and:
- **the plan's gate, as it applies to 6.5a**
  (`docs/phase-6-plan.md:652-654`): the tests pass on three systems
  with no internet; in a test, a handler that awaits the client serves
  a request (`http_handler_awaits`); the golden suite, the WASM suite
  and the Browser job still pass, the blog and SSR on async handlers;
  `20-STDLIB.md` §6 up to date and an ADR (`:649-651`). The plan's
  checked-in test certificate is 6.5b's;
- **what H1 to H14 add:** no new crate and no `Cargo.lock` change, the
  Release workflow not run (H1); every site on `fn(Request) ->
  Future<Response>` and the old form refused (H2); the resolver thread,
  every address, `std/net`'s `connect` on it (H4); §3.2's API as the
  snapshot holds it (H5, H6); the seven kinds, `Timeout` among them
  (H7, H13); H8's defaults,
  held by the goldens; `http_handler_deadline` passing (H9);
  `http_parse_response` in both compilers (H10); the check cost
  measured and recorded, the Selfhost job within its lines or as the
  user rules (H11); the blog's saves unchanged (H12); `std/net`'s
  failed lookup `NotFound` and the default `user-agent: nova` (H14);
- fmt, Clippy, MSRV 1.78 and the package gate pass; the differential
  holds on three systems and the bootstrap holds, S1 == S2 == S3;
- **ADR 0067 and §8's notes are merged.** Then 6.5b waits for the
  user's word.

## Amendment (2026-12-09)

Dated, with the plan
`docs/superpowers/plans/2026-12-09-phase-6-5a-the-http-client-and-handlers-that-await.md`,
after the prototype's six parts, of 2026-12-08; the user's ruling H15
on its Selfhost figures, of 2026-12-08; the main session's check of the
last part and its rulings (a) to (g) on the records and the split, with
their forward fixes, of 2026-12-09, which the plan carries out (items 39
to 45); the plan's split, replay and mutants, of 2026-12-09 (items 46 to
52); and the plan's first fact-check and its fixes, of 2026-12-09 (items
53 to 56), of which items 54 and 55 were corrected in place after the
plan's second fact-check, of 2026-12-09. Where this
section and the text above differ, this section holds; ADR 0067 records
each point. It names `main`'s commits only, and the plan's tasks where it
names where a change lands. Line numbers are this spec's own, as
approved.

### Where the spec is wrong

1. **The check cases' names** (§3.7, :1127-1132, and §11 item 15). The
   names `a_sync_closure_as_a_handler_is_e0010.nova` and the four
   others cannot hold: `n_checks_std_for_each_program_when_std_gives_a_body_diagnostic`
   (`selfhost.rs`) takes the first eight loose cases of `cases/check/`
   by name and compares N's check, with a function added to std's core
   (every later std definition one higher), with S0's modulo the mark;
   names starting `a_` or `an_` sort first, and these name `std/http`'s
   types, so the mark's shift shows (`s380` against `s381`). The cases
   take the directory's topic prefix: `http_a_sync_closure_as_a_handler_is_e0010.nova`,
   `http_a_named_sync_fn_as_a_handler_is_e0010.nova`,
   `http_an_async_fn_and_a_closure_calling_one_are_handlers.nova`,
   `http_an_unawaited_dispatch_is_e0010.nova` (the plan's Task 1) and
   `http_a_bare_timedout_on_an_http_error_is_e0001_and_a_bare_timeout_matches.nova`
   (Task 4). The MIR case keeps its name,
   `a_dispatch_awaits_its_stored_handler.nova` (that test asks only
   `checked=false` of N for MIR cases).
2. **E0010's words** (§3.1, :396-402: the type mismatch "or the closure
   body's form ... whichever S0 reports first"). The argument's form, in
   both compilers: for a route method, "argument has type `fn(Request) ->
   Response` but `fn(Request) -> Future<Response>` was expected"
   (`run_tests.rs`'s `a_synchronous_handler_is_e0010` asserts it); for a
   free function, "argument to `add` has type ..."; a named synchronous
   `fn`, the same; a `dispatch` used as a `Response` without `.await`,
   "type mismatch: expected `Response`, found `Future<Response>`".
3. **N's `.ll`** (§3.7, :1135-1143: "N's `.ll` changes by those tables
   alone"). 13,026,170 bytes at the base, 2,107 functions, becomes
   13,035,726 with the same 2,107: +9,452 bytes are N's own tables (228
   lines) and +104 are S0's two new `declare`s, which every program's
   `.ll` carries (every `.ll` declares every runtime function), with
   std's definition ids one higher past Task 1's `answered`. Read: "N's
   `.ll` changes by N's tables and by S0's two `declare`s". The plan's
   Expected is the replay's figure, 13,035,726 bytes.
4. **What follows by itself** (§3.3.3, :717-719). One more test holds
   the builtins: `every_form_the_emitter_handles_occurs_in_the_compared_ll`
   (`selfhost.rs`) asks that every runtime function be called in some
   compared `.ll`, or be listed in `LL_UNREACHABLE` with its reason, and
   that no listed one occur. No std code calls either builtin before the
   client, and a program's call is E0001, so Tasks 2 and 3 each add an
   entry (the array 7, 8, 9) and Task 4 removes both (9 to 7), its
   goldens calling both; the test passes at every code commit.
5. **The bad port's message** (§3.4.1, :844-846: "invalid socket
   address", kind `Other`). No `:`, or a host in brackets that is not an
   address, is "invalid socket address"; a port that does not parse is
   "invalid port value", `std`'s own wording (`resolve.rs`'s `target_of`).
6. **The WASM gate's reason** (§5 item 1, :1243). `LEFT_OUT`'s entry for
   each client golden reads "std/http, std/net, std/process": each ends
   with `exit(0)`, as `http_listen_on`'s entry already says.
7. **10 MiB bodies** (§5 item 1, :1283-1287, §3.3.4 and §6 item 4).
   `http_client_large` reads 16 MiB, 4,096 chunks of 4 KiB, against a
   5,000 ms bound, by §5's own rule ("sized in the prototype to pass the
   bound only when joined pairwise"): joined, each body takes under 0.2 s
   every way; one by one, the chunked one 13.2 to 17.9 s; at 10 MiB the
   bound would have been near 1.5 s, about eleven times the joined time.
8. **Counts that move** (§5 item 8, :1328-1331). `index_complete.rs` has
   a second count, the files, 231 to 237, beside the programs, 196 to 202;
   each task's tests block moves both (Task 4: 200 and 235; Task 5: 201
   and 236; Task 6: 202 and 237).
9. **The chunked decoder** (§3.3.4, :762-763: it "finds line ends with
   `byte_at`"). `Bytes::byte_at` returns an `Option`, which allocates
   once a byte; under `NOVA_GC_STRESS` each allocation collects, and
   `http_client_framing` timed out past 30 s on its 70,000-byte trailers.
   The decoder reads with the `bytes_at` builtin inside bounds it checks,
   as `std/strings` and `std/regex` do.
10. **Dot segments** (§3.3.5, :783-786: removed from "a relative path").
    RFC 3986 §5.2.2, which the spec cites, removes them from the path of
    every reference form: an absolute URL's and a `/path`'s too
    (`http_client_redirects`' `/r/dots-in-path`, location
    `/a/./b/../echo`, is sent as `/a/echo`).
11. **The cap** (§3.4.3, :891: "at most 8 lookup threads alive at
    once"). At most 8 per executor thread: the count is a `thread_local!`
    `Arc<AtomicUsize>` each lookup thread lowers in a `Drop` guard, so a
    process with several executor threads (the tests' own) could have 8
    each. A program has one executor thread, so the figure holds there;
    the review decides.
12. **`InvalidUrl`'s messages** (§3.5's table, :1008). Six, not five: a
    host that is neither a name nor an address (a character outside the
    grammar, a bracket left open) is "invalid URL: the host is not a name
    or an address".

### Where the spec is silent, and what the prototype chose

13. **The benchmark's target** (§6 item 8, :1394, §3.1, :438).
    `nova-bench-http`'s README target, `docs/benchmarks/server.nova`,
    uses no `Server`, so the handler change cannot move it; a second
    target, a `Server` with one route served by `listen_on`, carried the
    figure, 42,720 to 39,967 requests a second (-6.4%, medians of four
    rounds), the README's target the control, unchanged.
14. **N's pinned counts.** N's test pins `RT_FUNC_VARIANTS.len()`
    (`selfhost/src/mir_tests.nova`), 111 to 113, and `builtins.nova`'s
    comment names S0's "118-variant" enum, now 120 (Tasks 2 and 3; the
    count in each tests block, the comment in each code block).
15. **Where in `STD_ONLY`** (§3.3.3, :695). The harvest's 100 numbered
    cases are numbered by `STD_ONLY`'s position, so both builtins are
    appended (101, 102) in S0 and N, while the enum, `BUILTIN_VARIANTS`
    and `RtFunc` put each beside its sibling (`NetConnectTimeout` after
    `NetAccept`, `HttpParseResponse` after `HttpParseRequest`),
    `RT_FUNC_VARIANTS` in `RtFunc::ALL`'s order.
16. **`read_timeout` can give up early** (§5, :1237, "not met early";
    §3.3.6). It keeps its deadline in whole milliseconds of the runtime's
    clock, so it can return `TimedOut` up to about 1 ms before the time
    given (3 in 300 tries); the client's `read_within` checks a
    `TimedOut` against the exchange's own clock and reads again with what
    is left, so `Timeout` never comes early. `std/net`'s `read_timeout`
    doc and the server's `read_more` keep the same gap, as they were.
17. **Interim heads** (§3.3.2 step 4). Every `1xx` but `101` is skipped,
    not only `100`, `102` and `103`; `101` is `BadResponse`.
18. **The chunk-size line** (§3.3.4). Spaces and tabs after the hex
    digits are accepted before a `;` or the line's end; the connection
    closing during the trailers is `Transport`, "connection closed
    mid-body".
19. **A duplicate `content-length`** (§3.3.4, :734). Refused only where
    `content-length` frames the body: not under `transfer-encoding`, nor
    in a response without a body.
20. **The reused kinds' messages** (§3.5). "the method is not an HTTP
    token" (`BadRequestLine`); "the header name <n> is not an HTTP token"
    and "the header <n> holds a carriage return, a line feed or a NUL"
    (`BadHeader`); "the response's head is longer than 65536 bytes" and
    "the response's trailers are longer than 65536 bytes"
    (`HeadTooLarge`); "the response has more than 100 headers"
    (`TooManyHeaders`); "the response's body is longer than <n> bytes"
    (`BodyTooLarge`); "connection closed mid-head" and "mid-body"
    (`Transport`).
21. **The lookup's edges** (§3.4.3, §3.4.4). An answer with no address is
    `NotFound`, "cannot look up <host>: no addresses found"; `ms` 0 times
    out at once and an `ms` too large for an `Instant` is no deadline;
    every connect, a numeric one too, has a `LOOKUPS` entry while it is
    pending.
22. **Redirect edges** (§3.3.5). `TooManyRedirects` is decided before the
    location is resolved; an empty `location` resolves to the current URL
    (and so ends in `TooManyRedirects`); a scheme is recognised strictly
    (RFC 3986 §3.1), so `data:,hello` and `http:///echo` are
    `BadResponse`; a redirect's body is left unread only when the client
    follows it; "another host" compares the scheme, the lower-cased host
    and the numeric port.
23. **`send`'s doc: "the program does not end before it has"** (§3.3.6).
    Untrue of a program that calls `exit`: a `main` that abandons a `send`
    and returns waits for its task, up to the request's deadline (the
    probe's client closed at 2,005 ms, the process ended at 2,006 ms,
    built and under `nova run`), but `exit` ends the program at once (204
    ms), and every client golden ends with `exit(0)`. The doc now says
    both, and a test holds both (item 36).
24. **`http_handler_deadline`** (§5 item 3). The test keeps a route that
    sleeps beside the one that awaits the client, five lines asserted
    (`slow` and `relay` closed at about 10,000 ms, the upstream at about
    11,000 ms): Task 1 gives its server half, Task 6 makes it whole.
25. **`std/ui/ssr`** (§3.1 item 2). Besides the five `ignore` blocks, two
    `//` comments saying a handler cannot await were reworded.
26. **`nova fmt`.** It puts a blank line between consecutive `const`s
    (the client's constants); `http_server_dispatch` was not fmt-clean at
    the base (its line 74 changed when Task 1 formatted it), and
    `http_keepalive` and `http_malformed` were not either: their seven new
    `kind_name` arms are formatted, their old long lines left (these
    goldens are outside `nova fmt --check std examples selfhost`).
27. **The redirects golden's time under GC stress** (§4). 17.5 to 18 s
    under `NOVA_GC_STRESS` against 0.99 s plainly: no std loop allocates
    per byte (a redirect hop allocates what any hop does); the time is the
    golden's 91 hops at about 465 allocations each, about half of them its
    own servers'. Item 37 takes about 5% off.

### The mutants of §5

28. **"Body bytes counted against the head's wall"** (:1347) was caught
    by no test: `http_client_framing`'s 60,000-byte head and 100,000-byte
    body arrive in the client's first read, so the window is the buffer.
    Item 35's line catches it (mutant M11 of the plan).
29. **"`net_connect_timeout`'s `RT_FUNC_SIGNATURES` entry wrong"**
    (:1361-1362): the main session's ruling (f). Not caught by
    `s1_builds_the_golden_suite`, which passes (a `declare`'s parameters
    do not reach the object code: the call site carries its own types);
    caught by the `.ll` differential,
    `the_mir_dumps_agree_on_the_corpus_and_the_cases`, in the Selfhost
    job's main step: "line 78 of its .ll, outside any define: S0 declare
    ptr @nova_rt_net_connect_timeout_future(ptr, i64) / N declare ptr
    @nova_rt_net_connect_timeout_future(ptr)". The plan's M27 runs both
    tests and expects that one alone to fail.
30. **Two mutants as written** (ruling (f)). "`dispatch` not awaiting the
    fallback" (:1341): dropping the `.await` alone is E0010 ("match arms
    have incompatible types: expected `Future<Response>`, found
    `Response`"), so it runs as the fallback's future made and dropped
    and `not_found` answered (M3). "Chunk extensions kept in the size":
    run as the size line read whole, so a line with an extension is not a
    size (M6). "A body read after a `HEAD`, `204` or `304`": one mutant
    for the three (M9).
31. **"`content-length` ignored, the body read to the close" hangs
    `http_client_api`** (ruling (f)): std's `Server` keeps a connection
    open after a response, so each request waits on the client's 30 s
    deadline; `http_client_framing` catches the mutant in under a second
    ("length: 200 [helloEXTRA]"). The plan's M5 runs framing alone, so no
    batch hangs past its `timeout`.

### Figures against the spec's expectations

32. **The Selfhost job's time** (§4, :1218-1223, §9 risk 1, H11: "+1% to
    +1.5% on `selfhost.rs`, about 1.2 s on Linux"). The prototype's
    part 4a, base and tip side by side, four interleaved runs each:
    medians 185.0 to 210.4 s, +13.7%, the pairs +8.0% to +17.3%; the
    plan's replay, the same way: 230.32 to 257.96 s, +12.0%, the pairs
    +7.5% to +13.9% (item 50). By #158's 76.87, 97.17 and 96.42 s, +12.0%
    gives about 86, 109 and 108 s against the lines of 80, 100 and 110 s:
    Linux's and macOS's crossed, Windows' not. The user's H15,
    "ทำตาม H11 ให้ CI ตัดสิน (แนะนำ)" ("follow H11, let CI decide", recommended), of
    2026-12-08: the pull request's run decides, and a line crossed goes
    to the user with the figures, 6.2's choice first.
33. **The size** (§3.8 item 9, :1179, §7, :1441-1445: "2,500 to 3,800
    lines"). The code and its tests, the plan's Tasks 1 to 6: 5,795 lines
    added and 573 removed, the tests about 2,260, the runtime with its
    unit tests about 1,810, `std/http` about 1,540, S0's tables 86 and N's
    18.
34. **The bootstrap** (§3.7, "the same number of functions, the size up
    by the two entries' tables and strings"). The functions stay 2,107;
    the size, item 3; S1 == S2 == S3, 14,882,824 bytes each in the
    replay with the debug runtime (14,341,152 at 6.4), the growth being
    the runtime, which every native program links whole.

### The prototype's part 4b

35. **The split head** (§5 item 1, `http_client_framing`). A line serves
    the same 60,000-byte head as `/big-head`, its first 30,000 bytes, a
    pause of 100 ms, then the rest and a 100,000-byte body:
    "/huge-ok-split: 200 body 100000". With item 28's mutant it reads
    `HeadTooLarge`, "the response's head is longer than 65536 bytes".
    Task 4's tests block carries it.
36. **`send`'s claim and its test** (item 23). `send`'s doc says "A
    `main` that returns waits for that task, up to that deadline, before
    the program ends; `exit` ends the program at once", and
    `run_tests.rs`'s `http_abandoned_send` holds both halves, under `nova
    run` and built, in `nova-http-test-abandoned-send` (not a golden, for
    H15's time): a program that abandons a 300 ms `send` after 50 ms and
    returns, whose own server sees the connection closed at the deadline,
    and one that abandons a 60 s `send` and calls `exit`, which ends
    within 30 s. With `send` awaiting `exchange` without its task it
    fails. Task 4 carries the doc and the test.
37. **The redirects golden's lookups.** Its servers find a target in a
    `Map` built once, in place of about 30 string comparisons a request:
    the output the same, its GC-stress run about 5% shorter (17.52 to
    16.73 and 16.41 s, interleaved), within one run's spread. Task 5's
    tests block carries it.
38. **The claims of the docs** (§3.6 item 5, 6.4's V2: no doc claims more
    than the code; the main session's ruling (g)). Of `20-STDLIB.md` §6's
    amendment, 126 claims: 121 held by a golden line, a doc test or a unit
    test, 5 in part, and 11 that nothing holds left out of §6: the
    default deadline of 30,000 ms, the default port 80, `host` without the
    scheme's own port, a host name through the client's URL,
    `content-length: 0` for a `PUT` or `PATCH`, a request's own
    `transfer-encoding` not sent, a NUL in a value as `BadHeader`, the
    write under the deadline, a failed write's or read's `Transport`, the
    close after an ordinary response, and a timed-out lookup as the
    client's `Timeout`. The 5 in part, kept: `Resolve`'s row; "none holds
    more of the URL than its host and port"; the bare `TimedOut`'s E0001
    and the named `fn`'s and the unawaited `dispatch`'s E0010, held by the
    differential's cases; and "Not yet". The plan's `claims67.py` checks
    the eleven out and the five in, at Tasks 7 and 8; its Review Focus
    names the five. `max_body_bytes`' doc gained an example that holds its
    10 MiB default.

### The main session's rulings, and the plan's cut

39. **The records' own dates:** ruling (a). ADR 0067's Status and every
    dated note (ADRs 0009, 0013, 0019, 0046 twice and 0047; the Phase 6
    plan; the master spec; `20-STDLIB.md`'s §6 amendment and §1 note;
    `60-EXAMPLES.md`'s note) carry the day of the commit that writes them,
    set by the plan's `redate.sh` in that commit's task and checked
    against that day: three places in Task 7, nine in Task 8. The split
    carries the placeholder `2026-12-..` in each. History stays: H1 to H12
    (2026-12-07); H13, H14, the spec's approval and H15 (2026-12-08); the
    prototype's runs. `redate.sh` finds each date by its words.
40. **No pending CI section:** ruling (b). ADR 0067 §14 keeps what this
    pull request's CI runs first (macOS and Windows, the lookup thread on
    both, the Browser job's `ssr.mjs` under Playwright 1.56.1 and
    `blog.mjs --release` with `wasm-opt`, the Selfhost job's lines under
    H15) and says those figures are the pull request's, not the record's.
41. **The plan's path:** ruling (c). ADR 0067's Status and References
    name it; so does this section's opening.
42. **Folding:** ruling (d). The prototype's three test fixes go to
    their items: the split head and `http_abandoned_send` with `send`'s
    doc to the client's (Task 4), the `Map` to the redirects' (Task 5);
    the docs commit's `std/http` changes where they are first true, the
    `Response` doc's `HEAD` and `304` clause and `max_body_bytes`' doc and
    example in the client's task (Task 4), and its `task.rs` doc in the
    lookups' (Task 2), whose code it describes; each task's tests block
    holds its own `index_complete` counts. Where a test cannot fail before
    its code in a meaningful way, the task says so and a mutant shows its
    red; where none does, the plan says so plainly (item 55).
43. **The Selfhost job:** ruling (e), H11, H15. The plan's CI Expected
    gives the job's times scaled by the replay's own ratio (item 32), and
    its verification task puts a time past its line to the user with the
    figures and the merge question, 6.2's choice first; it is not a
    failure the executor fixes.
44. **The mutants' named tests:** ruling (f), items 29 to 31.
45. **The tests that hold the docs:** ruling (g), item 38.

### The plan's replay

46. **The split** (§7): items 3 to 10 are the plan's Tasks 1 to 8, Tasks
    1 to 5 test first, a tests patch failing for its stated reason and a
    code patch passing; Task 6 is its tests alone, their code being Task
    4's (`send`'s own task), so they pass at once, and M2 shows
    `http_handler_deadline`'s red; Tasks 7 and 8 are one patch each.
    The runtime's unit tests live in the files they test, so Tasks 2 and
    3's tests patches fail to compile (`E0425`, `E0433`, `E0599`), and
    the mutants M12, M22 to M25 and M29 to M38 show each of the seventeen
    tests' own red (item 53); the differential's new cases pass on both
    sides alike before their code (both refuse, or both accept), and item
    54 says what the mutants show of them; the three old goldens' `kind_name`
    arms warn (E0104) rather than fail before the client. The split's
    last tree is the prototype's fixed tip; no `Cargo.toml` or
    `Cargo.lock` line changes.
47. **What the replay found in the prototype's records,** fixed forward
    there: the size of item 33, 5,795 lines where the records gave
    5,764 (the prototype's commits before the docs, not the plan's
    tasks); and ADR 0067's citation of the Phase 6 plan's 6.5 entry,
    `docs/phase-6-plan.md:638-664`, whose last line is the blank before
    6.6, now `:638-663` (this spec's Inputs, :19, cite the same range,
    as approved).
48. **The suite** at each code commit, in three runs: `2924 1 9`, `2934 1
    9`, `2941 1 9`, `2946 1 9`, `2947 1 9` and `2948 1 9` at Tasks 1 to 6,
    `2922 1 9` at the base, 117 result lines each, the one failure an
    IPv6 test the machine cannot run: 26 new tests, 17 of the runtime's
    and 9 in `run_tests.rs`, none with a `cfg` or an `ignore`, so each of
    CI's Test jobs counts 26 more and no new result line. `selfhost.rs`
    73 passed each time; `cargo fmt`, both clippy commands and `nova fmt
    --check std examples selfhost` clean.
49. **The disk:** `S`'s third run took up to 2,516 MiB, so the plan asks
    at least 9,000 MiB before it, not 6.4's 8,950 (8,950 less 2,516 is
    6,434, under the 6,451 floor).
50. **The Selfhost ratio** (item 32): `selfhost.rs` at the base and the
    tip, four runs each, interleaved as part 4a ran them, on one day:
    225.60, 224.02, 235.04 and 238.21 s against 242.56, 248.18, 267.74 and
    269.27 s.
51. **The playground and the check cost** at the tip: `PGW`'s
    `nova_playground.wasm` 2,305,322 to 2,367,227 bytes raw (+2.69%) and
    714,866 to 731,477 under `gzip -9` (+2.32%), under ADR 0062's limit of
    5,000,000 bytes gzipped; its Node and Chromium tests pass. S0's check
    of hello world 0.159 and 0.158 s to 0.173 and 0.175 s, N's 0.830 and
    0.825 s to 0.966 and 0.916 s (medians of two sets of interleaved
    runs, the base's binaries beside the tip's), the playground's compile
    68.8 ms to 71.8 ms (the median of ten processes' medians).
52. **The mutants:** 43, §5's 27 as the prototype ran them, part 4b's on
    `max_body_bytes`' default and the fifteen of items 53 and 54, all
    caught at the plan's last commit by exactly the tests each names.

### The plan's first fact-check

53. **A red for each of the runtime's unit tests** (§5, :1337-1362, and
    item 46). §5's mutants show four of `net.rs`'s seven new tests failing,
    none of `resolve.rs`'s three and one of `http.rs`'s seven. The plan adds
    ten, each a slip in the code: a partial response head's status negated
    (M29: the partial head's test); a response's minor version required to
    be 1 (M30: the head without a reason, HTTP/1.0 and LF line ends); every
    response error read as a malformed status line (M31: the malformed
    heads and the 101 headers); a header's value length written as its
    name's (M32: the two headers' table, the wall's test and the value over
    `0x7F`); the cap at nine (M33: the nine lookups); a poisoned slot read
    as a lookup still running (M34: `TimedOut` at the 10 s deadline in
    place of `NotFound`); the system lookup given the host without its
    port (M35: the `localhost` test; "only the first address tried" leaves
    it passing on a machine whose `localhost` is `127.0.0.1` alone); a
    wake past the deadline, the deadline compared with the time now (M36:
    the interval's test); a bracketed host taken as a name (M37:
    `target_of`'s); a failed lookup's message made with `format!` (M38:
    `no_resolve_function_can_panic`). Each fails exactly the tests named.
54. **N's tables** (§3.3.3, §5, :1359-1362). §5's two N mutants touch two
    of N's seven tables. The plan adds one in each of the other five, the
    two builtins taken in turn, each run on the resolution, HIR and MIR
    differentials: `NetConnectTimeout` listed in `GLOBAL` rather than
    `STD_ONLY` (M39) and, each left out, `HttpParseResponse` of
    `BUILTIN_VARIANTS` (M40) and `net_connect_timeout` of `BUILTIN_NAMES`
    (M41), each failing all three; `HttpParseResponse` of
    `BUILTIN_LOWERING` (M42) and `NetConnectTimeout` of `RT_FUNC_VARIANTS`
    (M43), each failing the MIR differential alone. Left out of every list,
    a builtin is visible nowhere in N, std's own call included: the
    differentials then fail at std's own part, and `_101`'s own call is
    refused alike (E0001 on both sides); M39 is the slip that lets a
    program see it. A differential names only the first file where its
    sides part, so each new case was also run alone through S0 and an N
    built from a copy of `selfhost/` under each of N's seven edits:
    `_101`'s own red (S0's E0001 against N's "`net_connect_timeout` takes
    2 arguments but 0 were supplied") and the reserved-word case's
    `net_connect_timeout` line show under M39 alone; the others agree, or
    differ only by what every program's dump carries: std's diagnostics,
    which N adds to each program's dump when its check of std fails (M26,
    M40 and M41: in `_101`, `_102` and the five check cases, and as
    `checked=false` in the MIR dumps of the MIR case and the clean check
    case); the `.ll`'s `declare` (M27) and N aborting (M43), in those two;
    and, in the WASM case `get_on_wasm_is_e0092.nova`, the resolution
    dump's listing of the builtins in scope, which names
    `net_connect_timeout` under M39, and N aborting under M41. M42 changes
    no new case.
55. **Where no mutant shows a test's red** (ruling (d), as revised by the
    main session after the plan's first fact-check: where a test cannot
    fail before its code in a meaningful way, the task says so and the
    mutants show its red, "or say that none does"). The plan names each
    such test: `_102`'s own call, the reserved-word case's
    `http_parse_response` line, the five check cases' and the MIR case's
    own verdicts, and the WASM case's E0092 (the type checker's, which
    that case's resolution dump does not carry), none of which N needed a
    change to give; `http_handler_awaits` (its red the prototype's, before
    the client); `std/net`'s doc lines.
56. **The Browser job's Lighthouse gate** (§4, :1205-1206, which names
    SSR and the blog in Chromium). The job also runs Lighthouse three
    times on 06's `/` and the blog's `/`, `/posts/1` and `/login`, and
    fails a page whose median Performance score is under 95. It has never
    measured the blog on its async handlers (Lighthouse is not installed
    where the prototype and the plan ran), so this pull request's CI is
    its first run; ADR 0067 §14 says so.

57. **The review's fixes** (2026-12-10; the plan's Task 9, Step 8). The
    review of the branch found five places where the code now refines or
    departs from this spec's text, each fixed test first where a test can
    show it. V1 (§3.3.3, :662, "`[1]` the status code"): `httparse` takes
    any three digits, so `http_parse_response` refuses a code under 100 as a
    malformed status line, which the client gives as `BadResponse`, "the
    response's head is malformed". V2 (§3.3.1, :612-614, which says an
    `address6` that is not an IPv6 address fails when it is connected to): a
    bracketed host without a `:`, such as `[127.0.0.1]`, is refused when the
    URL is read, `InvalidUrl`, "the host is not a name or an address", and
    is never connected to or looked up, while one with a `:` is still
    checked when it is connected to. V3 (§3.3.2 step 2, :628-632, and §3.5's
    table, :1010-1011): the runtime's `TimedOut` is `Timeout` only once the
    deadline has passed on the exchange's own clock, and before then, the
    system's own connect timeout, it is `Connect` with the system's message,
    as any failed connect is, which no test can show without an address that
    never answers. V6 (§3.3.6, :803-804): `Timeout`'s message gives a
    deadline below 0 as 0, as `BodyTooLarge`'s gives a limit below 0. V8
    (§3.3.4, :744-745, the trailers "counting against the 65,536-byte
    wall"): each trailer line counts with its own line end, one byte for a
    line feed and two for a carriage return and a line feed, as the head's
    65,536 bytes count the head as sent.
