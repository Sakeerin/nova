# Phase 6.5b: HTTPS for the HTTP client, with rustls

- **Date:** 2026-12-11. **Status:** approved by the user on 2026-12-11, with their
  answers H28 to H30 on the draft (§11).
- **The user's decisions** that bind 6.5b: of 2026-12-07, H1, H3, H7,
  H8, H9 and H11; of 2026-12-08, H15; and of 2026-12-11, from 6.5b's
  brainstorm, H16 to H27, and on the draft, H28 to H30. Each is quoted
  in §11, with this spec's own
  recommendations, R1 to R26, for the user to approve or change. H2, H4
  to H6, H10 and H12 to H14 were 6.5a's alone.
- **Branch:** `claude/loving-archimedes-frtf5q-65b` (R1), from `main` at
  `1a332917` (6.5a merged, #159, ADR 0067). Nothing is pushed without
  the user's word.
- **The records' rule:** every record this pull request writes names
  `main`'s commits only, by 8 characters; pull request numbers are
  allowed; no local or scratch path, no person's name or email, no model
  identifier; the user is "the user".
- **Inputs:** `docs/phase-6-plan.md` §4's 6.5 and its 2026-12-10 note
  (`:638-705`), decision 11 (`:361-364`), decision 12's row for 6.5
  (`:372`) and risk 3 (`:893-896`); the 6.5a spec, §1 to §12 and its
  amendment, and ADR 0067; ADRs 0009, 0013, 0059 (N's link), 0060 (the
  bootstrap) and 0062's decision 12; `docs/stability.md`;
  `nova-spec/20-STDLIB.md` §6 and `nova-spec/14-CODEGEN.md` §10.3 and
  §11; the research of 2026-12-11 at `1a332917`, with its probe (a
  non-blocking `rustls` client stepped as the runtime steps a socket,
  against a `rustls` server thread, 16 cases), a measuring copy of the
  runtime with TLS in it, and the lock simulated in copies. Facts about
  the crates are read from the sources of the versions H16 picks,
  `rustls` 0.23.45, `rustls-pki-types` 1.15.1 (both the lock's) and
  `webpki-roots` 1.0.12, and cited "crate", with the crate's file and
  line. The research's probe ran `rustls` 0.23.48; where a fact comes
  from that run (the error texts), the spec says so, the source of
  0.23.45 reads the same, and the prototype measures again on 0.23.45.

## 1. What 6.5b delivers

The plan's 6.5 asks for "HTTPS through `rustls` on `ring` with
`webpki-roots`, on the user's word, over the runtime's poller" and
"tests against servers the tests start, plain and with a checked-in test
certificate" (`docs/phase-6-plan.md:645-650`). H1 made that 6.5b, with
its own spec, prototype, plan and pull request, and the Release
workflow's run. 6.5b delivers:
1. **HTTPS in the client** (H18, H22 to H27): `get`, `post` and
   `ClientRequest`'s `send` take an `https` URL. After the connect, a
   TLS handshake runs under what is left of the request's one deadline
   (H9); TLS 1.3 and 1.2, ALPN `http/1.1`, resumption as `rustls` sets
   it, `close_notify` sent on close; the server's certificate checked
   against Mozilla's roots from `webpki-roots` 1.0.12, built into the
   runtime (H17); a redirect from `http` to `https` followed, one from
   `https` to `http` refused with `Tls` (H8, H22); every handshake and
   certificate failure `Tls` (H22). No public API is added or changed,
   so the `std_http` snapshot stays as it is (§3.9).
2. **The runtime** (H3, H16, H18): `rustls` 0.23.45 on `ring`, and
   `webpki-roots` 1.0.12; a TLS session kept beside its `TcpStream` in
   the socket table, which `read`, `write`, `read_timeout` and `close`
   serve with their builtins unchanged; and one new runtime function,
   `net_tls_handshake(fd, host, ms)`, in S0's and N's tables (§3.1 to
   §3.3, §3.7).
3. **Every native program linked without the code it never reaches**
   (H19): `-Wl,--gc-sections` on Linux and `-Wl,-dead_strip` on macOS in
   the driver's link, S0's and N's alike, so TLS costs only the programs
   that reach the client, and every program shrinks: hello world with
   the release runtime from 8.27 MB to 6.24 MB in the research, its code
   from 1.86 MB to 0.34 MB (§3.6).
4. **Tests with no internet** (H3, H20, H21): a TLS test server in the
   Rust harness, with `rustls` a dev-dependency of `nova-cli`; a test CA
   and its leaf, valid for 100 years, ECDSA P-256, as PEM files under
   `tests/`, with the script that made them; their roots trusted by the
   runtime for loopback peers only, through a `NOVA_` variable outside
   the promise; two goldens, the runtime's unit tests over a `rustls`
   server thread, and the link's tests (§5).
5. **The Release workflow's run** on this pull request, which changes
   two manifests and the lock (H1, §4); **ADR 0068** and the notes (§8).

**What changes, and what does not.** Two dependency lines in
`nova-runtime`, one dev-dependency in `nova-cli`; in `Cargo.lock`, three
dependency-list lines and `webpki-roots` from 1.0.9 to 1.0.12, to which
`ureq`, and so `nova`'s own downloads, move as well (H16); no new
package (§3.8). No new public API, error kind, error code, CI job, CI
tool or rustup target. One new runtime function. One change of
behaviour: an `https` URL, refused since 6.5a with `Tls`, "https is not
supported yet", is sent. Before `1.0.0` the promise is not in force
(`docs/stability.md:197-202`); this spec and ADR 0068 record the change.

## 2. The starting point

Read at `1a332917`; nothing built in the repository. S0 is the Rust
compiler under `crates/`, N the Nova compiler under `selfhost/`, std
`std/`, the runtime `crates/nova-runtime/`.

### 2.1 The client's frame

- **One connection per request,** `connection: close`, closed on every
  path; **one deadline** over the whole exchange, each wait getting what
  is left of it: the connect through `net_connect_timeout`, the write
  under `std/time`'s `timeout`, each read through `read_timeout`, "So no
  wait of the client is without a deadline"; the exchange in a task of
  its own, which `send` joins (`std/http/lib.nova:2313-2328`; 6.5a spec
  §3.3.6).
- **`exchange`** (`:2737-2789`) checks the deadline, the method and the
  headers, reads the URL with `url_of`, **refuses `https` at `:2761`**
  (`if u.scheme == "https" { return Err(no_tls()) }`), and runs one hop
  for the request and one for each redirect followed.
- **`hop_to`** (`:2794-2825`): `left` from the one deadline; `addr`, the
  host in brackets if it is an IPv6 address, and the port (`:2797`);
  "Straight-line from the await to the slot reads" (`:2798-2799`);
  `net_connect_timeout(addr, left).await` (`:2800`); status 1 `Resolve`,
  status 6 with nothing left `Timeout`, else `Connect` (`:2801-2813`);
  the descriptor taken with `decode_count(fs_take_bytes())` into a
  `TcpStream` (`:2814`); an `Incoming` built; `exchanged` run;
  `conn.close()` on every result (`:2823`).
- **`exchanged`** (`:2829-2843`) writes the request with `written`
  (`:2888-2900`) under `timeout(Duration::from_millis(left), ...)`, a
  failed write `Transport`, the deadline `Timeout`, and reads the
  response.
- **Every read** goes through `read_within` (`:3218-3233`):
  `c.conn.read_timeout(max, left)`, a `TimedOut` tried again with what
  is left, any other `IoError` `Transport` with the stream's message
  (`:3226`). It sees `std/net`'s `IoError`, never the runtime's status.
  Only `body_to_close` (`:3061-3082`) reads to the end of the stream: a
  `content-length` body stops at its length, a chunked one after its
  last chunk's trailers, and no body is read after a `HEAD`, a `204`, a
  `304` or a redirect the client follows (6.5a spec §3.3.4, §3.3.5).
- **URLs** (`url_of`, `:3259-3327`): `http` or `https` (`:3266`); the
  host lower-cased, an IPv6 address without its brackets; **443 the
  default port for `https`** (`:3313`); `request_bytes` leaves `:443`
  out of `host` (`:2850`).
- **Redirects:** `redirect_url` (`:3381-3409`) **refuses an `https`
  location with `no_tls()` at `:3406`**, as its comment says
  (`:3373-3380`); `redirected` (`:3469-3481`) drops `authorization`,
  `cookie` and `host` when the scheme, the host or the port differs, so
  `http` to `https` already counts as another origin. The 6.5a spec:
  "**`https` to `http` is refused** (H8). It cannot arise in 6.5a, which
  sends no `https` request; 6.5b refuses it, and this spec recommends
  `Tls` for it, for 6.5b to confirm"
  (`...-phase-6-5a-...-design.md:792-794`).
- **`no_tls()`** (`:3510`): `HttpError { kind: Tls, message: "https is
  not supported yet" }`.

### 2.2 Every place `Tls` and `https` appear

- `std/http/lib.nova`: the module doc, "a client that sends requests
  over plain HTTP" (`:3`) and "It speaks plain HTTP only: an `https` URL
  is refused" (`:22`); the header comment, "`https` waits for 6.5b"
  (`:109-111`); `Tls`'s doc, "The client does not support `https` yet,
  and refuses an `https` URL, or a redirect to one, with this kind"
  (`:258-260`); `HttpError.message`'s doc, naming `https is not
  supported yet` (`:279`), and its rule, "None holds more of the URL
  than its host and port" (`:280-281`); `ClientRequest`'s doc, "An
  `https` URL is refused: TLS is not supported yet" (`:2454-2455`);
  `send`'s errors, `Tls` for an `https` URL and for a redirect to one
  (`:2665`, `:2673-2674`); the code at `:2761`, `:2850`, `:3313`,
  `:3406` and `:3510`.
- `nova-spec/20-STDLIB.md`: §1's note (`:113-118`), the kinds (`:739`),
  URLs (`:818-819`), redirects (`:854`), the `Tls` row, "an `https` URL
  or redirect, in 6.5a" (`:880`), and "**Not yet.** HTTPS waits for
  6.5b" (`:908`).
- ADR 0067: H3 (`:29-34`), the kinds' table (`:398`), departure 7
  (`:516`), the mutant "`https` refused as `InvalidUrl`" (`:692`), and
  its Consequences: "6.5b adds HTTPS ... `Tls` gaining the handshake's
  and the certificate's failures, `https` to `http` refused with `Tls`
  as the spec recommends" (`:837-842`).
- Goldens: `tests/runtime/http_client_api.nova:259-260`
  (`https://127.0.0.1/` and `HTTPS://127.0.0.1:PORT/`) and its
  `.stdout:47-48`; `tests/runtime/http_client_redirects.nova:97`
  (`/r/https`), its loop at `:366-374` and `.stdout:88-89`; the
  `kind_name` arm `Tls => "Tls"` in seven goldens
  (`http_client_framing.nova:173` among them), which stays;
  `crates/nova-cli/tests/run_tests.rs:10282`, `http_client_api_runs`'s
  doc, "`https` as `Tls`".
- `crates/nova-cli/tests/snapshots/stability__std_http.snap:44`, `Tls`
  as a variant, which stays; `CHANGELOG.md:108-109`.

### 2.3 The runtime's socket table and its futures

- **The table** (`crates/nova-runtime/src/net.rs`): `enum Sock {
  Stream(TcpStream), Listener(TcpListener) }` (`:155-158`); a
  `thread_local!` `SOCKETS: RefCell<HashMap<i64, Sock>>` and `NEXT_FD`
  from 1, never reused (`:160-171`); "absence from the table is
  closedness" (`:25-30`); `with_stream` runs a closure on a `Stream`
  entry, `try_borrow_mut` with an `abort_with` backstop, a missing entry
  and a wrong kind being one `None` (`:181-191`); `register_new_socket`
  (`:224-237`); `remove_socket` drops the entry and so closes its socket
  (`:252-259`); `nova_rt_net_close` is `remove_socket` and `OK`
  (`:331-334`); a closed, stale, forged or wrong-kind descriptor is
  `OTHER`, "socket is not open" (`closed_fd_error`, `:312-314`).
- **Reads and writes:** `try_read(fd, max)` makes one non-blocking
  `Read::read` and stashes what it read in `Slot::Buffer`, empty at the
  end of the stream, or returns `ReadStep::WouldBlock(raw_socket)`
  (`:1157-1210`); `try_write` likewise, stashing the count
  (`:1214-1242`). `poll_read` (`:1267-1284`) and `poll_write`
  (`:1329-1351`) make the same call on every poll and on `WouldBlock`
  stage `stage_io_park(socket, Interest::Read` or `Interest::Write,
  None)`. `poll_read_timeout` (`:1465-1518`) fixes an absolute deadline
  in whole milliseconds since its own clock origin on its first poll,
  its tag telling the first from the rest, and parks with it, or returns
  `TIMED_OUT`, "read_timeout: the deadline passed before any data was
  available". The write future keeps its `Bytes` in a scanned slot; its
  state has two temp slots (`WRITE_STATE_SIZE`, `:1322`).
- **Statuses** (`crates/nova-runtime/src/fs.rs:121-129`): `OK` 0,
  `NOT_FOUND` 1, `PERMISSION_DENIED` 2, `ALREADY_EXISTS` 3,
  `INVALID_DATA` 4, `INTERRUPTED` 5, `TIMED_OUT` 6, `CONNECTION_REFUSED`
  7, `OTHER` 8; `fail(e)` stashes `e.to_string()` and maps the kind
  (`:404-417`); `std/io`'s `io_error_kind_of` maps 1 to 7 and every
  other code to `Other` (`std/io/lib.nova:153-162`). The numbering is
  "one half of a wire contract" between `fs.rs` (`:48`) and `std/io`
  (`:128`), and adding a status is "a wire-contract change across
  `fs.rs` and `std/io` together" (`net.rs:146-149`, `:309-310`).
- **Parks** (`crates/nova-runtime/src/task.rs`): a parked task waits on
  one `Wait` (`:171-190`) with one interest; staging two in one poll
  ends the process (`stage_park`, `:691-699`); `stage_io_park(socket,
  interest, deadline)` and `stage_deadline_park(at)` are `net.rs`'s only
  seams (`:725-743`), and the first's doc counts its six production
  sites (`:714`). A socket the poller cannot watch is woken by its
  deadline alone (`crates/nova-runtime/src/poll.rs:88-108`), which is
  why every wait of the client carries one.
- **No unwinding:** a `PollFn` is `extern "C-unwind"`, and a panic must
  not cross a generated frame (`task.rs:56-71`);
  `no_net_intrinsic_can_panic` (`net.rs:4602-4620`) and
  `no_http_intrinsic_can_panic`
  (`crates/nova-runtime/src/http.rs:661-699`) refuse `.borrow_mut()`,
  `.borrow()`, `unwrap()`, `.expect(`, `panic!` and `format!` in their
  files' production text. Panics unwind in this build:
  `nova_rt_task_block_on` catches one (`task.rs:1406`).

### 2.4 `rustls` is in `nova` already

`nova` links `rustls` 0.23.45 and `webpki-roots` 1.0.9 already, through
`nova-index`'s `ureq` 3.2.1 with its `rustls` feature: "rustls on the
`ring` already locked, with Mozilla's roots from webpki-roots, so no
system TLS library is needed" (`crates/nova-index/Cargo.toml:32-37`). So
`Cargo.lock` holds every package the runtime's TLS needs: `rustls`
0.23.45 (`:1619-1631`), `rustls-pki-types` 1.15.1, `rustls-webpki`
0.103.15, `webpki-roots` 1.0.9 (`:2212-2218`), `ring` 0.17.14, `zeroize`
1.8.2, `subtle`, `once_cell` and `untrusted`, of 255 packages. `ring` is
a runtime dependency already, for `std/crypto`
(`crates/nova-runtime/Cargo.toml:38-44`), so its C and assembly build
runs in every CI job and release target.

### 2.5 The link

- **S0:** `link_cc` runs `$CC` or `cc` as `-o OUT OBJ RUNTIME -lpthread
  -ldl -lm` on every Unix (`crates/nova-driver/src/link.rs:195-204`),
  with no flag that removes unreferenced sections; `link_msvc` runs
  `link.exe /NOLOGO /OUT: /SUBSYSTEM:CONSOLE OBJ RUNTIME` and nine
  system libraries (`:154-187`), with neither `/OPT` nor `/DEBUG`
  (`:180-186`). Every native program links the runtime's static library
  whole.
- **N ports that line,** which the research did not list:
  `selfhost/src/driver.nova:527-539` runs `cc` with the same arguments,
  and N knows Windows only by its executable's path, where it refuses to
  build (`:263-280`). `s1_builds_the_golden_suite` asserts that each
  golden N builds equals S0's `--release` build byte for byte
  (`crates/nova-cli/tests/selfhost.rs:7013`), and a probe of
  `n_build_answers_as_s0_does_with_clang`, "cc's command line", compares
  the two sides' `cc` arguments as a recording `cc` writes them
  (`CC_ARGS`, `:7504`; `:8311-8313`). Both run on CI's Linux leg alone
  (`.github/workflows/ci.yml:210-215`). `nova-spec/14-CODEGEN.md`'s §11
  amendment says N's link line "on macOS ... has not yet run"
  (`:429-437`).

### 2.6 What the research measured

On one Linux machine (x86_64, 4 cores, rustc 1.97.0, `gcc` as `cc`, no
IPv6):
- **The probe,** a non-blocking `rustls` client whose every step makes
  one attempt and settles or names one interest, as the runtime's poll
  functions do: 16 cases against a `rustls` server thread over
  `127.0.0.1`, each as expected; every loopback handshake took one park;
  a silent server under 300 ms gave up at 300 ms; each failure took 0 to
  6 ms. It ran `rustls` 0.23.48 with `webpki-roots` 1.0.12.
- **Size,** hello world with the release runtime, from a measuring copy
  of the runtime on the lock's `rustls` 0.23.45 and `webpki-roots`
  1.0.9: TLS in the runtime **adds 2,061,960 bytes (+24.9%) to every
  program** linked as today (code +1,457,047 bytes; stripped +78.6%),
  whether the program reaches it or not, and 13.8 MB (+99%) with the
  debug runtime. With `-Wl,--gc-sections` it adds 2,440 bytes, and the
  program itself falls from 8,270,872 to 6,243,144 bytes, its code from
  1,858,921 to 340,825; hello world ran in every variant. The roots cost
  about 57 KB.
- **Link time** (best of five): with the release runtime 105 ms, 154 ms
  with TLS, 96 and 123 ms with `--gc-sections`; with the debug runtime
  194 ms, 354 ms with TLS.
- **The nested runtime build** (release) from 8.1-8.6 s to 14.0-14.3 s;
  the gzipped embedded payload from 7,510,542 to 8,580,392 bytes, so
  `nova` grows by about 1.07 MB.
- **Memory:** a configuration with the roots about 32 KB; a connection
  about 8 KB after its handshake; 2.3 KB a server name in the resumption
  cache.
- **The lock:** the runtime's two lines add two dependency-list lines
  and no package; a `nova-cli` dev-dependency with default features does
  not resolve offline ("no matching package named `aws-lc-rs` found")
  and would bring `aws-lc-rs` into the build.

## 3. The design

### 3.1 The TLS session in the socket table (H18)

**The entry.** `Sock` gains a third variant, `Tls(Box<TlsSock>)`, with
`struct TlsSock { tcp: TcpStream, conn: rustls::ClientConnection }`,
boxed because a `ClientConnection` is 1,056 bytes (research). A stream's
descriptor does not change when it becomes TLS, so std's `TcpStream { fd
}` keeps naming it. The TLS code lives in a new private module,
`crates/nova-runtime/src/tls.rs` (R3): the configuration, the steps
below, the handshake's future and its `extern` function; `net.rs` keeps
the table and dispatches on the variant.

**Dispatch.** `try_read`, `try_write` and close look the entry up once
and take its variant: `Stream` as today, `Tls` through the TLS step.
`with_stream` stays `Stream`-only, so `local_port`, a connect's `settle`
and every other stream accessor treat a `Tls` entry as a wrong kind,
"socket is not open". So `nova_rt_net_read_future`,
`nova_rt_net_write_future`, `nova_rt_net_read_timeout_future` and
`nova_rt_net_close` serve a TLS descriptor with their symbols,
signatures and tables unchanged, and std's `TcpStream` reads, writes and
closes it as any other (H18).

**The read step** (`try_read`'s `Tls` arm), on each poll, looping while
it makes progress:
1. **Plaintext first:** `conn.reader().read` into a buffer of `max`
   bytes. Bytes: done, stashed as `try_read` stashes them. `Ok(0)`: the
   peer sent `close_notify`, so the end of the stream, an empty result.
   `ErrorKind::UnexpectedEof`, the socket ended without `close_notify`
   (crate `rustls-0.23.45/src/conn.rs:180-195`): `INVALID_DATA`, with
   the runtime's words, "the connection closed without TLS close_notify"
   (§3.4). `WouldBlock`: nothing yet, go on. So a read never parks while
   `rustls` holds plaintext, which would wait for nothing: the
   research's first invariant.
2. **Flush:** while `conn.wants_write()`, `write_tls` to the socket;
   `WouldBlock` parks on **write** readiness. An alert or a
   post-handshake message that `rustls` queued goes out before the read
   waits: the second invariant.
3. **The socket:** `read_tls`; `WouldBlock` parks on **read** readiness;
   `Ok(0)` records the end of the stream in `rustls`, which step 1 then
   reports; another error is `fail`'s status. Then
   `process_new_packets`: an error is the alert `rustls` queued, written
   once, best effort, and `INVALID_DATA`, "TLS failed: " and `rustls`'s
   `Display`; else back to step 1.

The probe flushed before step 1; this order keeps both invariants and
never parks with plaintext waiting (R10). `ReadStep::WouldBlock` gains
the interest the step parks on, `Read` for every `Stream`, so
`poll_read` and `poll_read_timeout` stage what the step names, one
interest a park, and `poll_read_timeout` keeps its deadline in every
park.

**The write step** (`try_write`'s `Tls` arm):
1. **Flush what is pending first,** as above; `WouldBlock` parks on
   write readiness, nothing queued yet.
2. **Queue once:** `conn.writer().write(bytes)` takes up to `rustls`'s
   64 KiB outgoing limit (crate `src/common_state.rs:1065`) and returns
   its count `n`, kept in a third slot of the write future's state,
   `WRITE_SLOT_QUEUED`, -1 until set; `WRITE_STATE_SIZE` grows from 16
   to 24 bytes past the minimum (R9). Step 1 has emptied the buffer, so
   `n` is above 0 for bytes that are not empty.
3. **Flush** until nothing is left; `WouldBlock` parks on write
   readiness, and the next poll skips step 2, the slot being set. Done:
   `n`, stashed as `try_write` stashes a count.

An error from `writer().write` is `INVALID_DATA`, "TLS failed: " and its
words; one from `write_tls` is `fail`'s status, as a plain write's is.

So a write's plaintext is queued exactly once however many polls it
takes, the third invariant, and a write is done when its bytes have
reached the socket, as a `TcpStream`'s is. A `Stream` ignores the new
slot. `written` loops on the counts as before
(`std/http/lib.nova:2888-2900`).

**Close** (H27): `nova_rt_net_close` takes the entry out of the table,
the table's borrow ended; for a `Tls` entry it calls
`send_close_notify()` once and makes one `write_tls` attempt on the
non-blocking socket, its result ignored; then the entry is dropped and
its socket closed. It never waits: a peer that does not read, or a full
send buffer, loses the alert. After a fatal alert `send_close_notify`
does nothing (crate `src/common_state.rs:575-589`), so a connection that
failed sends its alert alone. Closing stays idempotent: a second close
finds nothing.

**Panics** (R13): `rustls` forbids unsafe code but is not panic-free by
contract, and a poll function must not unwind (§2.3). Each TLS step, the
configuration's build and the close run inside
`std::panic::catch_unwind`; a caught panic removes the entry, closing
its socket, and is a TLS failure, `OTHER`, "TLS failed: the TLS library
panicked". `tls.rs` has its own `no_tls_intrinsic_can_panic`, with
`net.rs`'s six needles, and builds every message without `format!`. The
default panic hook still prints the panic on standard error.

**The collector:** no Nova pointer lives in `rustls`'s state.
`writer().write` copies the plaintext; a read copies into a `Bytes` with
`gc_bytes`, as `try_read` does; the write future keeps its `Bytes` in
its scanned state; and the session lives in the `thread_local!` table,
as every socket does (ADR 0009).

### 3.2 `net_tls_handshake` (H18, H9)

**The builtin:** `net_tls_handshake(fd: Int, host: String, ms: Int) ->
Future<Int>`, `STD_ONLY`, native only; the symbol
`nova_rt_net_tls_handshake_future`, MIR signature `(I64, Ptr, I64) ->
Ptr`. Its state holds the descriptor, the host's pointer in a scanned
slot until the first poll has read it, the deadline, and the tag.

**The first poll:**
1. **The deadline,** `ms` from now, kept exactly, as nanoseconds since
   the runtime's clock origin, as `sleep` keeps its own
   (`SLEEP_SLOT_DEADLINE_NANOS`, `task.rs:1810`;
   `deadline_nanos_from_now`, `:1707`), not in the whole milliseconds
   `read_timeout` keeps, which can give up about a millisecond early
   (6.5a amendment item 16). The client computes `left` from a clock
   read before the call, so this deadline is never earlier than the
   exchange's (R8). `ms` below 0 is no deadline and 0 gives up at once,
   as `net_connect_timeout`'s `ms` does (R25); the client always passes
   1 or more.
2. **The entry** must be a `Stream`; anything else, a missing, listening
   or already-TLS entry, is `OTHER`, "socket is not open", as every
   wrong kind is (R25).
3. **The name:** `ServerName::try_from(host)` (crate
   `rustls-pki-types-1.15.1/src/server_name.rs:91-125`), a DNS name,
   sent as SNI, or an IP address, for which no SNI is sent. The client
   gives the host lower-cased and an IPv6 address without its brackets,
   so `localhost`, `127.0.0.1` and `::1` read as the research measured.
   A name `rustls` refuses is `INVALID_DATA`, "invalid dns name";
   `url_of` lets some through (`a..b`, `-a.example`, `1.2.3`), which
   reach the lookup first, where most fail.
4. **The configuration** for the peer (§3.3), built at this thread's
   first handshake; a test-roots file that cannot be used fails here,
   for a loopback peer alone.
5. **The session:** `ClientConnection::new(config, name)` (crate
   `src/client/client_conn.rs:736`), which queues the ClientHello; the
   entry's `TcpStream` is taken out and put back as a `Tls` entry under
   the same descriptor; the tag set.

**Then, on that poll and every later one,** the handshake steps, looping
while it makes progress:
1. **Flush:** while `wants_write()`, `write_tls`; `WouldBlock` parks on
   write readiness.
2. **Done** once `!is_handshaking()`: `OK`, no payload. The client's
   last flight went out in step 1, so the first write finds nothing
   pending.
3. **Read:** `read_tls`; `WouldBlock` parks on read readiness; `Ok(0)`,
   the end of the stream, is `OTHER`, "the connection closed during the
   TLS handshake" (`rustls`'s own `complete_io` gives a bare
   `UnexpectedEof`, crate `src/conn.rs:701`); a socket error is `fail`'s
   status, with the system's message. Then `process_new_packets`: an
   error is the alert `rustls` queued, written once, best effort, and
   `INVALID_DATA` with `rustls`'s `Display` alone, which the client
   prefixes (§3.4).

**Parks:** one interest each, read or write, and **the deadline in every
park**, `stage_io_park(socket, interest, Some(deadline))`, so a socket
the poller cannot watch still ends at the deadline (`poll.rs:88-108`).
Before a park, a deadline that has passed is `TIMED_OUT`, "the TLS
handshake took longer than its deadline", whose words the client
replaces with its own (§3.4); a step that settles at the deadline wins,
as in `poll_read_timeout`.

**Statuses** (R4): `OK`; `TIMED_OUT` at the deadline; and for a failure,
the numbering `fs.rs` has: `INVALID_DATA` for what TLS refuses (the
certificate, the protocol, an alert, a name), as `rustls` itself wraps
its errors in `ErrorKind::InvalidData` (crate `src/conn.rs:677`); the
socket's own status for what the socket does; `OTHER` for the end of the
stream mid-handshake, a wrong kind, a caught panic and a test-roots file
that cannot be used. No new status code: the numbering is a contract
with `std/io` (§2.3), and `std/http` reads the handshake's raw status as
`hop_to` reads the connect's, every status but 0 and 6 being `Tls`. The
message is stashed for `fs_last_error_message`, as for every status
but 0. On a failure the entry stays in the table, `Stream` or `Tls`, for
the client to close.

**Neither cancelled nor abandoned:** the client awaits the handshake
under no `timeout` of its own; the handshake's deadline is the one it is
given. A program cannot call it (`STD_ONLY`).

### 3.3 The configuration and the roots (H17, H20, H24 to H26)

**Built once per executor thread,** lazily, at the thread's first
handshake, in a `thread_local!` (R11): every runtime table is per thread
(ADR 0009), and so the resumption cache is per thread, as H24's gloss
says. A program has one executor thread.

**How** (R14):
`ClientConfig::builder_with_provider(Arc::new(rustls::crypto::ring::default_provider()))`
(crate `src/client/client_conn.rs:354-363`), never `builder()`, whose
process-wide provider `expect`s that exactly one of `ring` and
`aws-lc-rs` is enabled and panics otherwise (research §2). In 0.23.45,
`ring::default_provider` carries no deprecation (crate
`src/crypto/ring/mod.rs:29-40`), so the MSRV job's and Clippy's `-D
warnings` need no `allow`. Then:
- **TLS 1.3 and 1.2** (H25):
  `with_protocol_versions(rustls::ALL_VERSIONS)` (crate
  `src/versions.rs:35`), the `tls12` feature on: the ring provider's
  three TLS 1.3 suites and six TLS 1.2 ECDHE suites, its groups X25519,
  P-256 and P-384 (crate `src/crypto/ring/mod.rs:72-91`, `:180-182`).
- **The roots** (H17): a `RootCertStore` holding
  `webpki_roots::TLS_SERVER_ROOTS` (crate
  `webpki-roots-1.0.12/src/lib.rs:38`), 112 anchors, as `ureq` builds
  its own; no revocation checking; no system store.
- **No client certificate:** `with_no_client_auth()`.
- **ALPN** (H26): `alpn_protocols = vec![b"http/1.1".to_vec()]`. A
  server that answers no protocol is accepted; one it did not offer,
  `rustls` refuses.
- **Resumption** (H24): `rustls`'s default, in memory, up to 256 server
  names (crate `src/client/client_conn.rs:531-535`); `enable_early_data`
  stays `false`, so no 0-RTT.
- **SNI** for names, `rustls`'s default.

**The test roots** (H20, R11, R12): `NOVA_TEST_TLS_ROOTS`, the path of a
PEM file of certificates.
- **For loopback peers only:** when the connected socket's peer address
  is a loopback address (`127.0.0.0/8` or `::1`: `IpAddr::is_loopback`
  of `peer_addr()`), the handshake uses a second configuration, the
  first with the file's certificates added to its roots. Any other peer
  gets the first, whatever the variable says, so the variable cannot
  make a remote server trusted. The check is of the socket's peer, not
  of the host's spelling: `localhost` reaches a loopback peer and is
  one. `NOVA_GITHUB_API`, the analogy H20 names, is checked as a URL's
  literal host (`crates/nova-index/src/github.rs:232-246`) (§3.10 item
  3).
- **When it is read:** once per executor thread, when the first
  handshake to a loopback peer builds the second configuration; the
  environment changed later is not seen. Unset or empty, loopback peers
  get the first configuration.
- **A file that cannot be used,** because it cannot be read, a PEM block
  does not parse, it holds no certificate, or `RootCertStore::add`
  refuses one, fails every handshake to a loopback peer on that thread,
  `OTHER`, "NOVA_TEST_TLS_ROOTS: " and what is wrong (`cannot read
  <path>: ` and the system's message, `<path> holds no certificate`, or
  the parser's words), so a test set up wrong says why; other peers are
  unaffected. The PEM reader is `rustls-pki-types`' `PemObject` (crate
  `src/pem.rs:16-68`).
- **Not promised:** "Other `NOVA_` environment variables, which serve
  Nova's own tests and tools" (`docs/stability.md:77-78`). Documented in
  `tls.rs`'s module doc and ADR 0068, not in `20-STDLIB.md` or the
  module's docs, which serve programs (R12).
- **The unit tests** give the loopback configuration its file through a
  thread-local seam, not the process's environment, which the test
  threads share (§5 item 3).

**Memory:** about 32 KB a configuration, the roots included, and a
second when the variable is set; about 8 KB a connection after its
handshake and 9.4 KB with a small body; 2.3 KB a server name in the
cache, up to 256 (research). `rustls`'s buffers bound the rest: 16 KiB
of received plaintext, 64 KiB outgoing (crate
`src/common_state.rs:1064-1065`).

### 3.4 The client in `std/http` (H8, H9, H22, H23)

**The handshake in `hop_to`,** when `u.scheme == "https"`, after the
connect has succeeded and the `TcpStream` is made (`:2814`):

```nova
let left = r.deadline_ms - started.elapsed().as_millis()
if left < 1 {
    let _ = conn.close().await
    return Err(too_late(r.deadline_ms))
}
// Straight-line from the await to the slot read, as the connect's is.
let shook = net_tls_handshake(conn.fd, u.host, left).await
if shook != 0 {
    let why = fs_last_error_message()
    let _ = conn.close().await
    if shook == 6 { return Err(too_late(r.deadline_ms)) }
    return Err(HttpError { kind: Tls, message: "TLS with ${addr} failed: ${why}" })
}
```

`addr` is the connect's `"host:port"`, an IPv6 host in brackets
(`:2797`), so the message holds no more of the URL than its host and
port (`:280-281`; R6); `u.host` is the URL's host, lower-cased and
without brackets, the name the certificate is checked against. Then
`exchanged` as before: the write and the reads go through the same
`TcpStream`, whose descriptor now names a `Tls` entry, under the same
deadline (H9), and `conn.close()` sends `close_notify` (H27).

**`exchange`:** the refusal at `:2761` goes, and with it `no_tls()`
(`:3510`). **The port** of `https` stays 443 (`:3313`), and `host`
leaves `:443` out (`:2850`).

**Redirects:**
- `redirect_url`'s refusal of `https` (`:3406`) becomes the refusal of a
  downgrade: when `from.scheme` is `https` and the location's scheme is
  `http`, `Tls`, "a redirect from https to http is refused", before
  anything is connected (H8, H22; R7). `http` to `https`, and `https` to
  `https`, are followed.
- `redirected` is unchanged: `http` to `https` is another origin by its
  scheme, so `authorization`, `cookie` and `host` are dropped for it as
  for another host (`:3477-3479`; R24).
- `TooManyRedirects` is still decided before the location is read (6.5a
  amendment item 22).

**`close_notify` and the end of a body (H23).** The runtime reports a
socket that ended without `close_notify` as a read error,
`INVALID_DATA`, "the connection closed without TLS close_notify", and
the end after `close_notify` as an empty read, the end of the stream
(§3.1). std sees the first as an `IoError` of kind `InvalidData` and the
second as empty bytes: so it tells them apart with no new status.
`read_within` maps the error to `Transport` with that message, unchanged
(`:3226`). For each framing:
- **Read to the close** (`body_to_close`, the one reader that reads past
  a framing): without `close_notify`, `Transport`, "the connection
  closed without TLS close_notify", since a cut cannot be seen
  otherwise; with it, the body as read.
- **`content-length` and chunked:** the client stops at the body's last
  byte, or after the last chunk's trailers, and never reads again, so an
  end without `close_notify` after a whole body is never seen, and the
  body is accepted. A connection that ends before the body is whole is
  `Transport` as before: "connection closed mid-body" after
  `close_notify`, the runtime's words without it (R5).
- **No body** (`HEAD`, `204`, `304`, a redirect followed): nothing is
  read.
- **Mid-head:** as mid-body, with 6.5a's "connection closed mid-head"
  after `close_notify`.

**What each failure is** (H22):

| Failure | Kind | Message |
|---|---|---|
| the server's certificate refused, or any TLS failure in the handshake | `Tls` | `TLS with <host>:<port> failed: ` and `rustls`'s words, such as `invalid peer certificate: UnknownIssuer` |
| the connection ends during the handshake | `Tls` | `TLS with <host>:<port> failed: the connection closed during the TLS handshake` |
| the socket fails during the handshake | `Tls` | `TLS with <host>:<port> failed: ` and the system's message |
| a host `rustls` cannot name | `Tls` | `TLS with <host>:<port> failed: invalid dns name` |
| a redirect from `https` to `http` | `Tls` | `a redirect from https to http is refused` |
| the deadline, in the handshake as anywhere | `Timeout` | `the request took longer than <ms> ms` |
| a TLS failure after the handshake, on a read or a write | `Transport` | `TLS failed: ` and `rustls`'s words |
| the end without `close_notify` before a body is whole, or in a body read to the close | `Transport` | `the connection closed without TLS close_notify` |
| a lookup or a connect that fails | `Resolve`, `Connect` | as in 6.5a |

`rustls`'s `Display` (crate `src/error.rs:958-1012`, `:662-753`) is
fixed for a pinned version but not across versions, and some of it
changes from run to run: the expired and not-yet-valid texts carry the
time of the check, `CaUsedAsEndEntity` shows as
`Other(OtherError(CaUsedAsEndEntity))`, and the end-of-stream text
carries a URL. So goldens pin only texts that are stable at 0.23.45
(§5), and the runtime's own words replace the two of `rustls`'s that are
about the socket rather than TLS: the end of the stream in a handshake
and in a read (R5).

**The module's docs** (`std/http/lib.nova`): the module doc (`:1-24`):
the client sends requests over HTTP and HTTPS; an `https` request goes
over TLS 1.3 or 1.2, the server's certificate checked against Mozilla's
roots, which each program carries from the `nova` that built it; "It
speaks plain HTTP only" goes. The header comment (`:105-115`). `Tls`'s
doc (`:258-260`): "TLS failed: the handshake or the server's
certificate, or a redirect from `https` to `http`".
`HttpError.message`'s (`:270-281`): `TLS with <host>:<port> failed: `
and why, and `a redirect from https to http is refused`, in place of
`https is not supported yet`, and `Transport`'s `the connection closed
without TLS close_notify`. `ClientRequest`'s (`:2445-2455`): "Without a
port, the port is 80 for `http` and 443 for `https`"; the refusal goes.
`send`'s errors (`:2660-2676`): `Tls` for a TLS failure and for a
redirect from `https` to `http`; `Transport` also for a TLS connection
that ends without `close_notify` where that can cut a body short. The
client's header comment (`:2313-2330`) adds the handshake to the waits
under the deadline; `redirect_url`'s comment (`:3373-3380`). No new doc
test (R22).

### 3.5 Errors (H7, H22)

No new kind: `Tls`, there since 6.5a (H7), gains its producers, and
`Transport` gains two messages. "https is not supported yet" goes; a
program that matched it, the only `Tls` 6.5a gave, no longer sees it.
§3.4's table becomes `20-STDLIB.md`'s `Tls` row and `Transport`'s
addition (§3.9). The `kind_name` arms of the goldens that match every
kind stay as they are.

### 3.6 The link (H19)

**The flags:**
- **S0's `link_cc`** (`crates/nova-driver/src/link.rs:195-204`):
  `-Wl,-dead_strip` when `cfg!(target_os = "macos")`, else
  `-Wl,--gc-sections`, after `-lm` (R18): `cc -o OUT OBJ RUNTIME
  -lpthread -ldl -lm -Wl,--gc-sections`. "Else" is Linux, the one other
  Unix S0 builds for; GNU `ld`, `gold` and `lld` take the flag, and
  `gcc` and `clang` as `$CC` pass a `-Wl,` argument on.
- **S0's `link_msvc`:** unchanged. `link.exe` applies `/OPT:REF` by
  default when `/DEBUG` is not given (general knowledge, for CI to show
  through `gate.sh`'s size line, §4), and the driver gives no `/DEBUG`
  (`:180-186`), so a Windows program leaves out unreferenced functions
  already; H19 notes it and adds nothing.
- **N's `compile_and_link`** (`selfhost/src/driver.nova:527-539`): the
  same flag in the same place, or the programs N builds would differ
  from S0's and `s1_builds_the_golden_suite`, the cc probe and the
  bootstrap would fail (§2.5). N has no `cfg`: it passes
  `-Wl,-dead_strip` when `uname -s` prints `Darwin` and
  `-Wl,--gc-sections` otherwise, `uname` run once a build through
  `std/process`'s `run`, and a `uname` that cannot run counting as
  "otherwise" (R17). On Windows N still refuses before it links. A
  ported part changes in S0 and N in one pull request (the plan's
  decision 11, `docs/phase-6-plan.md:361-364`).

**Why it is safe.** Each flag lets the linker drop a section that
nothing reachable from the entry point refers to, and keep the rest:
- **What a program needs of the runtime is referenced:** its object
  calls each `nova_rt_*` function it uses by name, and the poll
  functions, the collector (`gc_stack.c` too) and the executor are
  reached from those. The JIT's table, `symbols()`
  (`crates/nova-runtime/src/lib.rs:1037`), refers to every runtime
  function, but no linked program calls it, so it is dropped with what
  only it reaches: a program loses only what it never calls.
- **Nothing is looked up by name in a linked program:** the runtime's
  `dlsym` is the JIT's, under `nova run`
  (`crates/nova-runtime/src/jit.rs:1-14`); a Nova `extern` function is
  resolved by the link. No runtime source uses `#[used]`, `link_section`
  or a constructor section, and the collector reads no symbol the linker
  makes (`git grep`).
- **What linkers keep by rule** (general knowledge): `.init_array` and
  `.fini_array` sections, which GNU `ld`'s default script keeps;
  exception tables, which follow the code they describe; thread-local
  sections that are referenced.
- **Rust links its own executables so** (general knowledge): `rustc`
  passes `-Wl,--gc-sections` on Linux and `-Wl,-dead_strip` on macOS, so
  Rust's `std` and the crates the runtime is built from are made to be
  linked this way. The prototype shows the first from `rustc --print
  link-args` (§6).
- **The program's own object:** Cranelift's object puts a program's
  functions in one text section (`cranelift-object`'s
  `per_function_section` is off by default, crate
  `cranelift-object-0.105.4/src/backend.rs:123`, and
  `crates/nova-codegen-cranelift/src/lib.rs:156` does not set it), and so
  does `clang -O2 -c` without `-ffunction-sections` (general knowledge;
  `link.rs`'s `compile_ir_to_object` passes neither): that section is
  kept whole, so the flags change nothing of the program's own code.

**What changes for every program:**
- **Size:** hello world with the release runtime from 8,270,872 to
  6,243,144 bytes, its code from 1,858,921 to 340,825 bytes, stripped
  from 1,918,344 to 365,408 (research); with TLS in the runtime,
  6,245,584 bytes, 2,440 more, with no `rustls` symbol. A program that
  uses the client links TLS; its size is the prototype's to measure.
  `14-CODEGEN.md` §10.3's "Stripped release hello world: < 5 MB" holds
  either way.
- **The release walk** (`release_golden_suite`), **S1's walk** and **the
  bootstrap** link with the flag: smaller binaries; S1 == S2 == S3 still
  holds, since N links as S0 does; their sizes change (ADR 0067 §11:
  14,882,816 bytes each with the debug runtime). The prototype gives the
  figures.
- **Link time** falls (research: 105 to 96 ms with the release runtime,
  154 to 123 ms with TLS); with the debug runtime, the prototype
  measures.
- **Unchanged:** `nova` itself, which `rustc` links; WASM, which has no
  native link.

The flags land first, in a commit of their own before TLS (§7), so every
program's change is tested apart from TLS's (R23).

### 3.7 S0, N and the differential

**Every place one builtin is listed,** as 6.5a listed
`net_connect_timeout` and `http_parse_response` (its spec's §3.3.3; its
amendment's items 4, 14 and 15), each in the one commit that adds the
builtin (ADR 0065 §14), `NetTlsHandshake` placed after
`NetConnectTimeout` and appended to `STD_ONLY`:
- **S0, `crates/nova-resolver/src/lib.rs`:** the `Builtin` variant with
  its doc, after `NetConnectTimeout` (`:723-739`); `name()`,
  `"net_tls_handshake"`, after `:1190`; `STD_ONLY` from `[Builtin; 102]`
  to `[Builtin; 103]` (`:1276`), appended after `HttpParseResponse`
  (`:1377-1381`, whose comment says why: the differential's numbered
  cases follow the array); the roster `the_net_builtins_are_std_only`
  (`:5095-5112`) and its comment (`:5078-5080`).
- **S0, `crates/nova-typeck/src/check.rs`:** `check_builtin_call`'s
  exhaustive hint match (beside `:4705`); `builtin_signature`,
  `(vec![Ty::Int, Ty::String, Ty::Int], Ty::Future(Box::new(Ty::Int)))`
  (beside `:9271`); `builtin_signatures_are_what_the_std_call_sites_use`
  (beside `:17627-17632`), naming "`net_tls_handshake(conn.fd, u.host,
  left).await` in `std/http`'s `hop_to` (6.5b)".
- **S0, `crates/nova-mir/src/lib.rs`:** the `RtFunc` variant (after
  `:476`), its symbol (after `:679`), its MIR signature,
  `(vec![MirTy::I64, MirTy::Ptr, MirTy::I64], MirTy::Ptr)` (after
  `:884`), its WASM status, `Unavailable` (`:1089`); `rt_funcs!` makes
  `RtFunc::ALL` (`:156`); its lowering in `crates/nova-mir/src/lower.rs`
  (after `:773`).
- **The runtime:** `symbols()` (`crates/nova-runtime/src/lib.rs:1037`,
  after `:1204-1205`), held by
  `every_rt_func_symbol_is_registered_with_the_jit`
  (`crates/nova-codegen-cranelift/src/lib.rs:1133`); the `extern
  "C-unwind"` function in `tls.rs`; `mod tls;` and its doc in `lib.rs`.
- **N's seven tables** (`selfhost/src/`): `builtins.nova`'s
  `BUILTIN_VARIANTS` (after `:88`), `BUILTIN_NAMES` (after `:212`) and
  `STD_ONLY` (after `:375`); `typeck_call.nova`'s signature (after
  `:765`); `lower_call.nova`'s `BUILTIN_LOWERING` (after `:106`);
  `mir.nova`'s `RT_FUNC_VARIANTS` (after `:148`, in `RtFunc::ALL`'s
  order) and `RT_FUNC_SIGNATURES`, `("nova_rt_net_tls_handshake_future",
  "(I64, Ptr, I64) -> Ptr")` (after `:270`). N's pinned counts:
  `RT_FUNC_VARIANTS.len()` from 113 to 114
  (`selfhost/src/mir_tests.nova:63`), and `builtins.nova`'s
  "120-variant" comment to 121 (`:10`).
- **The harvest** (`crates/nova-cli/tests/selfhost/cases/`):
  `check/check__no_std_only_builtin_is_callable_from_user_code_103.nova`,
  `fn main() { net_tls_handshake() }`; and line 104 of
  `resolve/resolver__no_std_only_builtin_is_a_reserved_word.nova`, `fn
  net_tls_handshake(a: Int, b: Int) -> Int { a + b }`.
- **`LL_UNREACHABLE`** (`crates/nova-cli/tests/selfhost.rs:6199`):
  `every_form_the_emitter_handles_occurs_in_the_compared_ll` needs every
  runtime function called in some compared `.ll` or listed with a
  reason. The builtin lands before `std/http` calls it, so its commit
  adds an entry, 7 to 8, "no std code calls it before the client's
  HTTPS", and the client's commit removes it, 8 to 7, `hop_to`'s call
  being in every client golden's `.ll` (as 6.5a's amendment item 4).
- **WASM:** the `RtFunc` is `Unavailable` there; `std/http` is not
  compiled for WASM, and `get` there stays E0092
  (`crates/nova-cli/tests/selfhost/cases/resolve-wasm/get_on_wasm_is_e0092.nova`).

**std's bodies** are checked by both compilers and compared
(`the_hir_dumps_agree_on_std_the_corpus_and_the_cases`), so `hop_to`'s
and `redirect_url`'s new bodies must check alike. The two new goldens
are corpus files for the token, AST, HIR, MIR and `.ll` differentials;
S1's walk leaves them out, as it leaves out what
`RELEASE_GOLDEN_EXCLUDED` names (§5).

**N's `.ll`** grows by S0's new `declare`, which every `.ll` carries, by
N's seven entries, and by N's driver's flag and `uname` (§3.6). The
bootstrap's S1 == S2 == S3 holds, its size falling with the flag; the
prototype gives both figures.

### 3.8 The dependencies and the lock (H3, H16)

**`crates/nova-runtime/Cargo.toml`,** after `ring` (`:44`), with a
comment naming this spec and ADR 0068 and why each is pinned (R2):

```toml
rustls = { version = "=0.23.45", default-features = false, features = ["ring", "std", "tls12"] }
webpki-roots = "=1.0.12"
```

- **`rustls` 0.23.45** (H16), the lock's, whose `ring::default_provider`
  carries no deprecation; 0.23.48 deprecates it, "no support for
  post-quantum algorithms" (crate
  `rustls-0.23.48/src/crypto/ring/mod.rs:32`), which the MSRV job's
  `RUSTFLAGS: -D warnings` (`.github/workflows/ci.yml:525-527`) and
  Clippy's `-D warnings` would refuse without an `allow`.
  `default-features = false` keeps out `aws_lc_rs`,
  `prefer-post-quantum` and `logging` (crate `Cargo.toml:70-76`); `ring`
  is the provider the plan names; `std` gives the I/O of §3.1; `tls12`
  is H25's.
- **`webpki-roots` 1.0.12** (H16) asks `rustls-pki-types` 1.8 or later
  (crate `Cargo.toml:41-44`), which the lock's 1.15.1 is, and declares
  Rust 1.71 (`:14`). One `webpki-roots` serves both its dependents, so
  `ureq`'s moves with it: `ureq` asks `rustls` 0.23.22 or later and
  `webpki-roots` 1.0.0 or later (crate `ureq-3.2.1/Cargo.toml:192-198`,
  `:247-250`), which the exact pins meet.
- **Exact pins** are the workspace's habit where a minimum Rust version
  or a fixed behaviour matters: `ureq` `=3.2.1`
  (`crates/nova-index/Cargo.toml:37`), `regex` `=1.13.1`
  (`crates/nova-cli/Cargo.toml:85`), `lsp-server` and `pulldown-cmark`
  (`Cargo.toml:124`, `:136`). Here they keep `rustls` from a version
  that deprecates its provider and changes its texts, and the roots from
  moving without a record (R2).

**`crates/nova-cli/Cargo.toml`'s dev-dependencies** (H3), after `regex`
(`:85`), for the TLS test server of §5:

```toml
rustls = { version = "=0.23.45", default-features = false, features = ["ring", "std", "tls12"] }
```

Default features would not do. Offline the lock does not resolve ("no
matching package named `aws-lc-rs` found ... required by package `rustls
v0.23.45`", research §7); online they would add `aws-lc-rs`, a C and
CMake build, to the lock and, by feature unification in `cargo test`,
give `rustls` two providers, so that `ClientConfig::builder()` would
panic (research §2). The runtime builds with `builder_with_provider`
(§3.3), which a stray feature cannot break, and this line keeps the
stray feature out. `tls12` lets the test server speak TLS 1.2 alone
(§5).

**`Cargo.lock`** (expected; the prototype confirms it, R2): three
dependency-list lines, `"rustls"` and `"webpki-roots"` in
`nova-runtime`'s list (`:1225-1236`) and `"rustls"` in `nova-cli`'s; and
`webpki-roots` from 1.0.9 to 1.0.12, its checksum from `7dcd9d09...` to
`7265c9301c16a8711c992c2d8da90ee77ef54b1ed51482d6dfeb00dc756b1297`, the
SHA-256 of the 1.0.12 crate (checked against the registry's cached
file). No package is added, 255 still; `rustls`, `rustls-pki-types`,
`rustls-webpki`, `ring`, `zeroize` 1.8.2 and every other version stay;
`version = 3`. The plan makes the change with `cargo update -p
webpki-roots --precise 1.0.12` after the manifests and checks that the
diff is exactly these lines.

**Rust 1.78:** `rustls` 0.23.45 declares 1.71, and the MSRV job checks
it already, through `ureq` (ADR 0067 §11: "1.78's `cargo check --locked
--workspace` under `-D warnings` clean"); `webpki-roots` 1.0.12 declares
1.71. `tls.rs` uses nothing past 1.78: `std::cell::OnceCell` (1.70) for
a lazy value, not `LazyLock` (1.80). **The `zeroize` pin:** `zeroize`
1.9 is edition 2024 and declares 1.85; the lock's 1.8.2 does not move,
and `.cargo/config.toml`'s `incompatible-rust-versions = "fallback"`
(`:1-7`) keeps a stable `cargo update` on versions 1.78 can build, as in
the research's simulations ("Locking 2 packages to latest Rust 1.78
compatible versions"). Every CI job passes `--locked`.

**The nested runtime build** (`crates/nova-cli/build.rs:62-105`) builds
the runtime with no features, `--locked` in place and `--offline` from a
packaged copy; it now compiles `rustls` and `webpki-roots` for the
runtime, about 6 s more in release (research). The package gate's
comparison of each packaged lock with the workspace's
(`.github/scripts/package-gate.sh:82-110`) holds, the pins being the
lock's versions.

**Licences** (R21): `rustls` is `Apache-2.0 OR ISC OR MIT`;
`rustls-webpki` and `untrusted` `ISC`; `rustls-pki-types`, `zeroize` and
`once_cell` `MIT OR Apache-2.0`; `subtle` `BSD-3-Clause`; `ring`
`Apache-2.0 AND ISC`: each already in `nova`. `webpki-roots` is
`CDLA-Permissive-2.0`, whose §2.1 lets the data be shared "so long as
the Data Recipient makes available the text of this agreement with the
shared Data" (the crate's `LICENSE`). `nova` has carried that data since
3.3b, through `ureq`, and its release archive holds `README.md`,
`LICENSE-MIT` and `LICENSE-APACHE` alone
(`.github/workflows/release.yml:104`); from 6.5b every native program
carries the 112 roots too. No licence check runs before 6.6's
(`docs/phase-6-plan.md:716-719`). By H28 the agreement's text ships
now: `LICENSE-CDLA-PERMISSIVE-2.0` at the repository's root, the
crate's `LICENSE` as it is, added to the release archive by
`release.yml`'s pack step (`:104`), and named in ADR 0068 and §6's
amendment.

### 3.9 The docs

1. **`nova-spec/20-STDLIB.md` §6:** a dated amendment after 6.5a's
   (`:667-677`), before its code block, which stays: "**Amended
   2026-12-.. (branch `claude/loving-archimedes-frtf5q-65b`, ADR 0068):
   HTTPS for the client.**" No API block, no signature having changed;
   bullets: **HTTPS** (an `https` URL is sent over TLS 1.3 or 1.2 by
   `rustls` on `ring`, after the connect and within the request's one
   deadline; ALPN `http/1.1`; SNI for a name, none for an address; the
   server's certificate checked against Mozilla's roots from
   `webpki-roots` 1.0.12, which each program carries from the `nova`
   that built it, so they are as new as that `nova`; no system store; no
   client certificate; `close_notify` sent on close; sessions resumed
   within a run); **Redirects** (`http` to `https` followed, `https` to
   `http` refused, `Tls`); **Errors** (§3.4's table: the `Tls` row and
   `Transport`'s two messages); **Not yet** (§10's list). 6.5a's
   amendment, with "An `https` URL is refused" and "**Not yet.** HTTPS
   waits for 6.5b" (`:818-819`, `:854`, `:880`, `:908`), stays as
   written, true until this one. A dated note in §1 after 6.5a's
   (`:113-118`).
2. **`std/http/lib.nova`'s docs** (§3.4).
3. **`docs/stability.md`: no change.** No public API changes, so
   `stability__std_http.snap` and every other stability snapshot (44,
   22 of them std's modules) stay: `crates/nova-cli/tests/stability.rs`
   passes without `INSTA_UPDATE`,
   and the pull request's diff holds no `.snap` file. Binary size and
   `NOVA_` variables are already outside the promise (`:74`, `:77-78`).
4. **The READMEs: no change.** None names the client, TLS or the link
   (`git grep` of `README.md`, `crates/*/README.md` and
   `examples/*/README.md`).
5. **`nova-spec/14-CODEGEN.md` §11:** a dated amendment after
   2026-11-20's (`:429-437`): S0 and N link with `-Wl,--gc-sections` on
   Linux and `-Wl,-dead_strip` on macOS; MSVC's `/OPT:REF` default; N
   knows macOS by `uname`.
6. **The runtime's own docs:** `net.rs`'s module doc (a third kind of
   entry) and `Sock`'s, `try_read`'s and `try_write`'s;
   `stage_io_park`'s count of production sites (`task.rs:714`), with the
   handshake's two and the TLS read's write park; `tls.rs`'s module doc
   (the steps, the invariants, the configuration, the test roots and why
   they are loopback-only and unpromised); `lib.rs`'s module list.
7. **No doc claims more than the code does** (6.4's V2; 6.5a's amendment
   item 38): each claim of §6's amendment and of the module's docs is
   held by a golden line, a unit test or a run test (§5), or named in
   ADR 0068 as unheld. One is unheld from the start: "443 for `https`",
   no test being able to listen on 443, as 6.5a left "80 for `http`" out
   (R22).
8. **The CHANGELOG** (§8).

### 3.10 Departures, in one place

Each is recorded in ADR 0068 (§8):
1. **`webpki-roots` 1.0.12, not 1.0.9** (H16, against H3's gloss in
   6.5a's spec and the plan's decision 12, `docs/phase-6-plan.md:372`):
   112 roots, nine fewer (Buypass Class 2 and Class 3 Root CA, Certigna
   Root CA, DigiCert Trusted Root G4, QuoVadis Root CA 1 G3 and 3 G3,
   emSign ECC Root CA C3 and G3, emSign Root CA C1; none added). `ureq`
   moves too, so `nova`'s own index and downloads trust the same 112.
2. **N's driver changes too** (H19's gloss names "the driver's link"): N
   ports S0's link, so its line gains the flag in this pull request, and
   N learns macOS from `uname` (§3.6). ADR 0059 and `14-CODEGEN.md` §11
   get notes.
3. **The test roots follow the peer, not the host's spelling** (H20's
   analogy with `NOVA_GITHUB_API`, which checks a URL's literal
   `127.0.0.1` or `[::1]`): any loopback peer, `localhost` included
   (§3.3, R11).
4. **More than a CA and a leaf** (H21): the failure goldens need a leaf
   with another name and a leaf of a second CA, and one unit test an
   expired leaf, each with its key (§5, R15).
5. **The deadline in a handshake is `Timeout`, not `Tls`** (H22's "every
   handshake ... failure `Tls`"), as H8's one deadline gives `Timeout`
   for every wait; a socket's failure or end during the handshake is
   `Tls` (§3.4).
6. **`Transport`'s words for a TLS connection that ends early without
   `close_notify`** are the runtime's, not 6.5a's "connection closed
   mid-head" or "mid-body", which stay for an end after `close_notify`
   and for plain HTTP (§3.4, R5).
7. **`https` lines leave two 6.5a goldens:** `http_client_api`'s
   `https://127.0.0.1/` would now connect to port 443, and its
   `HTTPS://127.0.0.1:PORT/` would speak TLS to a plain server;
   `http_client_redirects`' `/r/https` would follow to one. They go; the
   new goldens hold `HTTPS://`, the redirect to `https` and a plain
   server answering TLS (§5). ADR 0067's mutant "`https` refused as
   `InvalidUrl`" (`:692`) has nothing left to catch.
8. **The write future gains a slot, and `ReadStep` an interest** (§3.1):
   inside the runtime; the builtins' signatures stay, so H18's "reads,
   writes and close unchanged for std" holds.
9. **Size:** estimated at 2,000 to 3,000 lines with their tests (§7);
   6.5a estimated 2,500 to 3,800 and added 5,795 (ADR 0067 §9).

## 4. CI

**No new job, step, tool or rustup target.** One script line: `gate.sh`
prints the size of the program it builds (R19), the way this pull
request learns macOS's and Windows' sizes. Two manifests and the lock
change, so **the Release workflow runs** (H1).

**The Release workflow** (`.github/workflows/release.yml`) runs on a
pull request that changes `Cargo.toml`, `Cargo.lock`,
`crates/nova-runtime/Cargo.toml`, `crates/nova-cli/Cargo.toml` or
`.github/scripts/**` (`:15-26`). It runs `cargo build --release --locked
--target T -p nova-cli` (`:72`) for `x86_64-unknown-linux-gnu` on
ubuntu-22.04, `x86_64-apple-darwin` (built on macos-latest, not run),
`aarch64-apple-darwin` and `x86_64-pc-windows-msvc` (`:40-58`), each
embedding the runtime with TLS in it; holds the Linux `nova` to glibc
2.35 (`:78-94`), which pure-Rust `rustls` and the `ring` already there
should not raise; packs the archive (`:95-114`); runs the smoke test,
`gate.sh`, on the three runnable targets (`:116-127`), which builds and
runs a program with that `nova`: the first link with `-dead_strip` by an
installed macOS `nova`, and with TLS in the runtime on all three, with
its size printed; then `install.ps1` on Windows, the `.vsix`, std's docs
and `prepare`. **Publishing runs on a `v*` tag only** (`:375`).
Expected: green; each archive larger by the runtime's TLS, about 1.07 MB
gzipped on Linux (research); the figures for ADR 0068 from the run.

**What each job runs newly** (`.github/workflows/ci.yml`):
- **Test** (three systems, `:24-163`): the flag on every program the
  tests link; the runtime's TLS unit tests; the two goldens under `nova
  run`, `nova build` and GC stress, and on Linux, under
  `NOVA_REQUIRE_CLANG=1`, `--release` too; §5 item 2's run tests; on
  Windows over `WSAPoll` and MSVC's link, on macOS over `select` and
  `-dead_strip`; `nova fmt --check` (`:84-85`) on the changed
  `std/http`.
- **Selfhost** (three systems, `:164-280`): the two goldens in the
  corpus, std's changed bodies, `_103` and the reserved word; on Linux
  S1's walk and the cc probe with N's flag, and the bootstrap with it;
  the nested release runtime build, TLS in it, under
  `NOVA_EMBED_RUNTIME` (`:179`).
- **Clippy** (three systems, `:434-453`) and **MSRV** (`:454-541`):
  `tls.rs`, the harness's server and N's driver; on 1.78 with `-D
  warnings`, `rustls` 0.23.45 with no deprecation.
- **Installed nova** (three systems, `:542-601`) and **Packaged nova**
  (`:602-621`): the nested runtime build with TLS; `gate.sh` building
  and running a program with the flag, and its size line; the package
  gate's lock comparison with the new lines.
- **Playground** (`:375-412`): unchanged; its graph reaches neither
  `ring` nor the runtime (research: `cargo tree -p nova-playground
  --target wasm32-unknown-unknown -e normal` names neither), and it
  parses the slightly larger `std/http`.
- **Browser**, **Rustfmt**, **VS Code:** as before.

**Expected counts,** found as 6.5a found them, by the plan's replay at
each commit (6.5a's amendment item 48): the Test job counts the new
runtime and run tests on each system alike, but for the one test marked
Unix-only (§5 item 2), which Windows does not count; `selfhost.rs` keeps
its count of tests, the new cases being data; `RELEASE_GOLDEN_EXCLUDED`
goes from 9 to 11, so the release walk reads "164 passed, 11 excluded";
`index_complete`'s programs from 202 to 204 and files from 237 to 239.
The plan writes each figure as its replay finds it.

**The Selfhost job's lines (H11, H15):** 80, 100 and 110 s (ADR 0067
§13). 6.5a measured `selfhost.rs` at +13.7% locally, mostly from six
large goldens joining the corpus and std's larger check; #159's own run
is in its checks, not in the repository. 6.5b adds about 20 lines of
`std/http` code and two client goldens to the corpus, whose `.ll`s are
large (6.5a's were 1.7 to 2.9 MB each); the prototype measures the base
and the tip side by side (§6). If this pull request's run crosses a
line, the user gets the figures with the merge question, 6.2's choice
first: accept the time, record it in the ledger, and look again at
`main`'s next run (H11, H15).

**macOS and Windows:**
- **macOS:** `-Wl,-dead_strip` runs first in the Test job (every golden
  under `nova build`), the Selfhost job's N on the release runtime,
  Installed and Packaged `nova`, and the Release smoke test. N's `uname`
  path has no test there, N's builds running on Linux alone (§9 risk
  15).
- **Windows:** MSVC's link unchanged; whether `/OPT:REF` leaves TLS out
  of a program that does not use the client shows in `gate.sh`'s size
  line (R19). `ring` builds there already, with its pregenerated
  objects; `rustls`, `rustls-webpki`, `rustls-pki-types`,
  `webpki-roots`, `subtle`, `zeroize`, `once_cell` and `untrusted` are
  pure Rust, and `rustls`'s build script does nothing on stable (crate
  `build.rs:1-13`).
- **The test files on Windows:** a CRLF checkout would rewrite the PEM
  files. `rustls-pki-types`' PEM reader skips carriage returns (crate
  `src/pem.rs:174`, `:290`, `:544`), and `.gitattributes` gains `*.pem
  text eol=lf` beside its `*.sh` line, so the files are the same bytes
  on every system (R15). `gen.sh` falls under `*.sh text eol=lf`
  already.
- **Addresses:** `127.0.0.1:0` everywhere; no IPv6 in the goldens (the
  research's machine had none); `::1` is held by a unit test of the name
  alone.

## 5. Testing

Test first: each test seen to fail before its code, or, where it cannot
fail meaningfully first, a mutant shows its red, or the plan says that
none does (6.5a's amendment item 55). **No test touches the internet:**
every TLS server is the test's own on `127.0.0.1:0`, every certificate
one of `tests/tls/`'s, and no host is named but `localhost`. Fixed
temporary names (`nova_<golden>_ports.txt`, `nova-https-test-<name>`); a
fresh `NOVA_HOME` where `nova` runs in a project; `NO_COLOR` set
wherever a diagnostic's lines are read; standard output's CR LF
normalised (6.3's Windows lesson; `run_tests.rs:9863-9877`); wide time
bounds, a deadline asserted not met early and ended within about ten
times its length or 60 s (6.4's lesson); a test that polls a future by
hand drains the park it staged before `block_on` (`1a332917`'s lesson).

**The test certificates** (H21, R15): `tests/tls/`, made by
`tests/tls/gen.sh` with OpenSSL and committed with what it made; CI does
not run it. ECDSA P-256 keys in PKCS#8, each certificate valid for
36,500 days from the day it is made:
- `ca.pem` (`CA:TRUE`, `keyCertSign`, `cRLSign`); `server.pem` and
  `server-key.pem`, its leaf (`CA:FALSE`, `digitalSignature`,
  `serverAuth`, SAN `DNS:localhost`, `IP:127.0.0.1`, `IP:::1`);
- `wrong-name.pem` and its key, the CA's leaf for `DNS:example.test`;
  `other-ca.pem`, and `untrusted.pem` and its key, a second CA's leaf;
  `expired.pem` and its key, valid from 2020-01-01 to 2021-01-01, for
  one unit test.
The keys are public by design, for these tests alone, as `gen.sh`'s
header says. Webpki checks no maximum validity, and dates past 2049
parse (research §4.3).

1. **Two goldens,** run by a helper in `run_tests.rs`,
   `https_golden(name, gc_stress)`, as `golden_three_ways` runs a golden
   (`:13316`), with the harness's TLS servers around it. The helper
   starts them, each a thread serving `rustls` `ServerConnection`s over
   blocking sockets on `127.0.0.1:0`; writes their ports to
   `temp_dir()/nova_<name>_ports.txt` for the program to read, as
   `EchoServer` writes its port (`:7788-7807`); and sets
   `NOVA_TEST_TLS_ROOTS` to `tests/tls/ca.pem`'s absolute path on every
   run: `nova run`; `nova build` and the binary; `nova run` under
   `NOVA_GC_STRESS`; and, under `NOVA_REQUIRE_CLANG=1`, `nova build
   --release` and the binary. Both goldens are in
   `RELEASE_GOLDEN_EXCLUDED`, "its test serves the TLS ports it connects
   to" (`crates/nova-cli/tests/golden/shared.rs:19-34`), so neither walk
   runs them without their servers, and in WASM's `LEFT_OUT`, "std/fs,
   std/http, std/net, std/process". Each program ends with `exit(0)`,
   and prints a message's port as `PORT`.
   - **`http_client_https`:** `get` and `post` over TLS to the trusted
     server, by `127.0.0.1` and by `localhost`, once as `HTTPS://`; the
     server's echo of what it saw: the TLS version (`TLSv1_3`), ALPN
     (`http/1.1`), SNI (none for the address, `localhost` for the name),
     `host` (`127.0.0.1:PORT`), the method and the body; a
     `content-length` body, a chunked one, one read to the close after
     `close_notify`; a `content-length` body followed by an end without
     `close_notify`, accepted; a body read to the close without
     `close_notify`, `Transport`, "the connection closed without TLS
     close_notify"; a body of 1 MiB, in many records; the TLS-1.2-only
     server (`TLSv1_2`); a redirect from the program's own plain
     `Server` to the TLS server, followed, without `authorization`; the
     TLS server's redirect to another path on itself, followed; and its
     redirect to `http://127.0.0.1:1/`, `Tls`, "a redirect from https to
     http is refused", nothing connected to port 1.
   - **`http_client_https_failures`:** the server with the second CA's
     leaf, `Tls`, "TLS with 127.0.0.1:PORT failed: invalid peer
     certificate: UnknownIssuer"; the `example.test` leaf asked for
     `localhost`, `Tls`, "TLS with localhost:PORT failed: invalid peer
     certificate: certificate not valid for name \"localhost\";
     certificate is only valid for DnsName(\"example.test\")"; the
     program's own listener answering with a plain HTTP response and
     reading until the client closes, `Tls`, "... received corrupt
     message of type InvalidContentType"; its own listener closing once
     it has read the ClientHello, `Tls`, "... the connection closed
     during the TLS handshake"; its own listener that accepts and says
     nothing, under `timeout_ms(300)`, `Timeout`, "the request took
     longer than 300 ms", the time taken printed as `bounded true`; and
     each server seeing its connection closed. The texts are the
     research's, on 0.23.48; the prototype reads them again on 0.23.45.
2. **Run tests** in `run_tests.rs`:
   - `https_without_the_test_roots_is_unknown_issuer`: a `get` to the
     trusted server, the variable unset, is `Tls`, `UnknownIssuer`: the
     bundled roots alone do not trust the test CA.
   - `https_with_a_bad_test_roots_file_is_tls`: the variable naming a
     missing file, then a file with no certificate: `Tls`, the message
     naming the variable.
   - `programs_are_linked_without_dead_code`, Unix only: `CC` set to a
     `cc` that records its arguments, as `selfhost.rs`'s `CC_ARGS`
     (`:7504`); `nova build` of hello world; the arguments hold
     `-Wl,--gc-sections` on Linux and `-Wl,-dead_strip` on macOS, and
     the program runs.
3. **The runtime's unit tests,** in `tls.rs`, over a `rustls` server
   thread on `127.0.0.1:0` presenting `tests/tls/`'s files, read at test
   time; the park each poll stages read back with `staged_io_for_test`
   (`task.rs:303`):
   - the handshake by address and by name, one interest a park, each
     park with the deadline; a TLS-1.2-only server; ALPN `http/1.1` seen
     by the server; a second handshake to the same server resumed
     (`handshake_kind`, crate `src/common_state.rs:188`);
   - the deadline: a silent server under 50 ms is `TIMED_OUT`, never
     before 50 ms in 20 tries, and its descriptor closes;
   - the failures: an unknown issuer, a wrong name, an expired leaf (the
     start of its message only, the rest carrying the time), a
     plain-text server, an end after the ClientHello, a descriptor that
     is not a stream, each with its status and message;
   - `ServerName`: `localhost` a name, `127.0.0.1` and `::1` addresses,
     `a..b` "invalid dns name", with no socket;
   - reads: two reads of 4 bytes from one record of 10, the second with
     no park; a read flushing what the session holds before it reads
     (plaintext queued by the test, unflushed, its echo arriving);
     `close_notify` and then the end, an empty read; the end alone,
     `INVALID_DATA` with the runtime's words; a read of the bytes a
     `content-length` gives, then the end without `close_notify`: the
     bytes first, the error only on a further read;
   - writes: 1 MiB to a server that reads late, the sum of the counts
     equal to the bytes it received, so nothing is queued twice; a write
     done with nothing left to flush;
   - close: the server reads a clean end, `close_notify`; close returns
     at once against a server that never reads;
   - the configuration: built once a thread; a loopback peer
     (`127.0.0.1`, `127.1.2.3`, `::1`) choosing the test roots'
     configuration and any other (`192.0.2.1`, `2001:db8::1`) the
     bundled one, a function of the address alone; a missing file, one
     with no certificate and one of garbage, each the failure naming the
     variable, given through the thread-local seam;
   - a step made to panic by a test seam: the TLS failure, no unwind,
     the entry gone;
   - `no_tls_intrinsic_can_panic`, which also asserts the `extern`
     function's name is in the production text, as
     `no_http_intrinsic_can_panic` does (`http.rs:661-699`).
4. **S0's and N's tables** (§3.7): the roster, the signature test, the
   JIT's registration test, N's counts, the harvest and the reserved
   word; `LL_UNREACHABLE` at 8, then 7.
5. **The link** (§3.6): every golden built by `nova build` on three
   systems; the `--release` walk on Linux; S1's walk and the cc probe on
   Linux; the bootstrap; `gate.sh`'s size line in three jobs.
6. **What does not change:** the stability snapshots; the WASM suite;
   the Browser job; 6.5a's goldens but for their `https` lines (§3.10
   item 7); the server's goldens.

**Mutants,** once in the prototype, recorded in ADR 0068, each caught by
the test named:
- `hop_to` skipping the handshake for `https` (`http_client_https`: the
  server reads plain text, the client gets `Transport` or
  `BadResponse`);
- certificates not checked, a verifier that takes any
  (`http_client_https_failures`' first two lines; the unit tests);
- the test roots used for every peer (the configuration's unit test);
  never used (`http_client_https`, every line `UnknownIssuer`);
- `https` to `http` followed (`http_client_https`: `Connect` to port 1);
  `http` to `https` refused (`http_client_https`);
- ALPN not set (`http_client_https`'s echo); TLS 1.3 alone (its
  TLS-1.2-only line);
- a read that reads the socket before the session's plaintext (the
  two-reads unit test, which then times out); a read that does not flush
  first (the flush unit test); a write that queues on every poll (the 1
  MiB unit test);
- close without `close_notify` (the close unit test); a close that waits
  on the socket (the never-reading server's unit test, bounded);
- an end without `close_notify` read as the end of the stream
  (`http_client_https`'s line for a body read to the close);
- the handshake parked without its deadline
  (`http_client_https_failures`' silent line, run under a `timeout` so
  no batch hangs, as 6.5a ran its own, amendment item 31);
- the handshake's status 6 read as `Tls` (the same line);
- the flag left out of S0 (`programs_are_linked_without_dead_code`); out
  of N alone (the cc probe and `s1_builds_the_golden_suite`, on Linux);
- each of N's seven tables in turn, as 6.5a's M39 to M43 (its amendment
  item 54), and `RT_FUNC_SIGNATURES`' entry wrong
  (`the_mir_dumps_agree_on_the_corpus_and_the_cases`, as its item 29);
- a message built with `format!` in `tls.rs`
  (`no_tls_intrinsic_can_panic`).
A slip that no test shows, such as the handshake's deadline floored to
the millisecond, is tried in the prototype and, if nothing catches it,
named in ADR 0068 as uncaught.

## 6. The prototype

A local branch from the spec's commit, never pushed, before the plan, as
6.4's and 6.5a's were; **no draft pull request** (R20): what Linux
cannot run is first run by the pull request's CI and fixed in the
review's fixes, as in 6.3, 6.4 and 6.5a. It finds out, in this order:
1. **The link (H19),** before any TLS: S0's and N's lines; every golden
   under `nova build` and `--release` on Linux; S1's walk, the cc probe
   and the bootstrap, with their sizes; hello world and a client golden
   built before and after, with the release and the debug runtime, whole
   and stripped; link times, best of five; `cargo test --workspace`'s
   time with the debug runtime; `rustc --print link-args` for a Rust
   executable, to show `-Wl,--gc-sections` in Rust's own link. If a
   program breaks, the user is asked before the plan.
2. **The runtime:** `tls.rs`, the dispatch and the builtin; the unit
   tests and their mutants; the handshake's cost on loopback, full and
   resumed (the median of many runs, and the parks each takes); memory a
   connection; each failure's text on 0.23.45 against the research's on
   0.23.48.
3. **The client and the goldens:** each golden's time under `nova run`,
   `nova build`, GC stress and `--release`; a GC-stress run over about
   20 s goes to the user with the figure, and that golden may leave GC
   stress, as `http_client_large` did.
4. **The check cost (H11),** the base and the tip side by side, as
   6.5a's part 4a (ADR 0067 §11): S0's `nova check` of hello world,
   debug and release, and N's, medians of interleaved runs;
   `selfhost.rs`, four interleaved runs each; `cargo test --workspace`;
   native std's code lines; the playground's size.
5. **N's `.ll`** and **the bootstrap,** S1 == S2 == S3 and their size.
6. **`nova` and its archive:** the release `nova` with its payload; the
   nested build's time.
7. **The lock:** the diff exactly §3.8's lines; `cargo +1.78 check
   --locked --workspace` under `-D warnings` where the machine has 1.78
   and the crates (the research's 1.78 cache lacked the workspace's);
   `cargo fmt`, both Clippy commands and `nova fmt --check std examples
   selfhost`; the snapshots unchanged.
8. **What it cannot run:** macOS (`-dead_strip`, N's `uname`), Windows
   (MSVC's sizes, `WSAPoll` under TLS, the PEM files' line ends), IPv6.
   The pull request's CI runs them first, and ADR 0068 lists them; the
   sizes on macOS and Windows come from `gate.sh`'s line in that CI's
   Installed nova, Packaged nova and Release smoke jobs (R19).

## 7. The cut

One pull request, "Phase 6.5b: HTTPS for the HTTP client, with rustls",
in tasks, test first, each a commit, merged by rebase on the user's word
(R23):
1. `docs: the Phase 6.5b spec is approved`;
2. `Plan Phase 6.5b: HTTPS for the HTTP client, and the spec's dated
   amendment`;
3. `driver: link programs without the code they never reach, in S0 and
   N` (§3.6: `link_cc`, N's `compile_and_link` and its `uname`,
   `programs_are_linked_without_dead_code`, `gate.sh`'s size line);
4. `runtime: rustls and webpki-roots, TLS sessions in the socket table,
   and net_tls_handshake in S0's and N's tables` (§3.1 to §3.3, §3.7,
   §3.8: the manifest and the lock, `tls.rs`, `net.rs`'s dispatch, the
   tables, `_103` and line 104, `LL_UNREACHABLE` 7 to 8, N's counts,
   `tests/tls/` with `gen.sh` and `.gitattributes`, the unit tests,
   `LICENSE-CDLA-PERMISSIVE-2.0` and `release.yml`'s pack step (H28)), one
   commit, since the steps without their builtin would be dead code
   under Clippy's `-D warnings`;
5. `std/http: HTTPS in the client` (§3.4: `hop_to`, `exchange`,
   `redirect_url` and the module's docs; `nova-cli`'s dev-dependency and
   its lock line; the harness's TLS server and `https_golden`; the two
   goldens and the run tests; 6.5a's `https` lines; `LL_UNREACHABLE` 8
   to 7; `RELEASE_GOLDEN_EXCLUDED`, `LEFT_OUT` and `index_complete`);
6. `docs: HTTPS in 20-STDLIB.md, and the link in 14-CODEGEN.md` (§3.9);
7. `docs: ADR 0068, HTTPS for the HTTP client, and the notes for 6.5b`
   (§8), before the review, so that the review reads the records too;
8. `6.5b: the review's fixes`.

Each commit leaves the workspace's tests, the differential, `nova fmt
--check` and the snapshots passing. About 2,000 to 3,000 lines: `tls.rs`
500 to 800 and its unit tests 700 to 1,000; `net.rs`'s dispatch 80 to
150; the tables about 40; `std/http` about 30 of code and 60 of docs;
the harness's server and run tests 400 to 600; the goldens 300 to 450;
`gen.sh` about 80; the link about 30. 6.5a went over its estimate by
half (ADR 0067 §9).

## 8. Records

- **ADR 0068, `docs/adr/0068-https-for-the-http-client.md`** (R1):
  Status, with H1, H3, H7, H8, H9, H11, H15 and H16 to H30 quoted, and
  the spec's approval; Context; Decision: the session in the table and
  its steps, the handshake, the configuration and the roots, the test
  roots, the client's changes and its errors, `close_notify`, the link,
  the tables, the dependencies, the lock and the licences, the docs,
  §3.10's departures, the figures, the mutants, the Selfhost job's lines
  (H11, H15), what CI runs first, and the rule; Consequences: 6.6's
  threat model gains the handshake, the roots, the test variable and the
  link; the roots go stale in built programs; 6.6's licence check meets
  CDLA-Permissive-2.0, its text already in the archive (H28); §10's
  items are additions; References.
- **`CHANGELOG.md`'s `[Unreleased]`,** after 6.5a's lines (`:95-152`),
  each ending "(6.5b, ADR 0068)". **Added:** **HTTPS for the HTTP
  client**: an `https` URL is sent over TLS 1.3 or 1.2, the server's
  certificate checked against Mozilla's roots, which each program
  carries; a redirect from `http` to `https` followed, one from `https`
  to `http` refused with `Tls`. **Changed:** **every native program is
  linked without the code it never calls** (`-Wl,--gc-sections` on
  Linux, `-Wl,-dead_strip` on macOS), hello world with the release
  runtime from about 8.3 MB to about 6.2 MB (the prototype's figures in
  the end); **`Tls` is a TLS failure,** no longer "https is not
  supported yet"; **`nova` trusts `webpki-roots` 1.0.12's 112 roots**
  for its own downloads, nine fewer.
- **`nova-spec/20-STDLIB.md`** §6 and §1's note, and
  **`nova-spec/14-CODEGEN.md`** §11 (§3.9).
- **The plan:** a dated note after 6.5's note of 2026-12-10
  (`docs/phase-6-plan.md:705`): 6.5 done with 6.5b, what it built, its
  figures and departures, H16's `webpki-roots` 1.0.12 against decision
  12's 1.0.9 (`:372`), and risk 3 (`:893-896`) answered; "This plan's
  `path:line`s stay `4fe11d55`'s."
- **The master spec:** a dated note under Phase 6 after 6.5a's
  (`nova-spec/00-MASTER-SPEC.md:1020-1028`): the client speaks HTTPS.
- **Dated notes, not edits:** ADR 0067's Consequences (`:837-842`), 6.5b
  done, `Tls`'s producers, and `https` to `http` refused as `Tls`, as
  recommended; ADR 0059, N's link line with the flag; ADR 0060, the
  bootstrap's sizes with it; ADR 0062's decision 12 (`:189`), the
  versions. `docs/stability.md` does not change.

Each note and the ADR take the day of the commit that writes them, by
the plan's `redate.sh` (6.5a's amendment item 39); the user's decisions
keep theirs.

## 9. Risks

1. **The link change reaches every program** (H19): measured on Linux
   for hello world alone; macOS's `-dead_strip` and Windows' sizes
   unmeasured here. Rust's own link uses the same flags (general
   knowledge; the prototype shows it on Linux); every golden runs under
   `nova build` on three systems and `--release` on Linux, and the
   Release smoke test on three. A breakage found on macOS goes to the
   user before any fix that drops the flag there.
2. **Without the flag,** every program would grow by about 2.06 MB
   (+24.9%) with the release runtime and 13.8 MB with the debug one
   (research): the plan's risk 3 (`docs/phase-6-plan.md:893-896`).
3. **The Selfhost job's lines** (H11, H15): two large goldens join the
   corpus; measured; a line crossed goes to the user.
4. **Panics across the poll boundary:** caught, and made TLS failures
   (§3.1); the panic still prints, and its session is dropped, never
   reused.
5. **The roots go stale in built programs**
   (`docs/stability.md:177-178`): a program keeps the roots of the
   `nova` that built it; 1.0.9 to 1.0.12 alone removed nine. No system
   store, by H17.
6. **The test certificates:** valid until 2126; the expired leaf's dates
   fixed; committed private keys may trip a secret scanner (general
   knowledge, unverified for this repository's settings); if a push is
   refused, the user decides.
7. **`rustls`'s texts** change with its version, and some with every
   run: goldens pin the stable ones, and a version move shows in them.
8. **Memory:** about 8 KB a connection; about 32 KB a configuration per
   thread, and a second with the test roots; up to 256 names cached.
9. **Licences:** `webpki-roots`' CDLA-Permissive-2.0 asks that its text
   go with the data; `nova` has shipped the data without it since 3.3b,
   and 6.5b puts it in every program; by H28 the text ships with the
   release archive from 6.5b on (§3.8).
10. **A test variable in every program's runtime:** honoured for
    loopback peers alone and unpromised; misusing it needs code already
    running on the machine.
11. **Names `rustls` refuses** pass `url_of`; most fail their lookup
    first, and the rest are `Tls`, "invalid dns name".
12. **Feature unification** could bring `aws-lc-rs`: `default-features =
    false` on both lines, and `builder_with_provider` (§3.3, §3.8).
13. **A version move** of `rustls` would bring 0.23.48's deprecation and
    new texts: the exact pins hold it.
14. **CI time:** about 6 s more for each nested release runtime build;
    the Release workflow on this pull request; links with the debug
    runtime, which the flag should shorten.
15. **N on macOS:** its `uname` path and its `-dead_strip` link have no
    test, N's builds running on Linux alone (`14-CODEGEN.md:429-437`).
16. **IPv6:** `::1` is tested as a name alone.
17. **The poller's blind spot:** every handshake park carries the
    deadline; a TLS read's write park carries `read_timeout`'s.

## 10. Not in 6.5b

- Client certificates; roots a program chooses; the system's store or
  verifier (`rustls-native-certs`, `rustls-platform-verifier`);
  revocation (CRLs, OCSP); certificate pinning; any way to skip
  verification.
- HTTP/2 and ALPN `h2`; keep-alive and pools; a `Client` with settings,
  TLS versions and suites among them.
- A TLS server, `Server` over HTTPS; TLS streams in `std/net`; TLS on
  WASM, where `std/dom`'s `fetch` serves.
- Proxies, `HTTPS_PROXY` and `CONNECT`; 0-RTT; Encrypted Client Hello; a
  key log (`SSLKEYLOGFILE`); post-quantum key exchange, which the `ring`
  provider lacks; FIPS.
- IDN; `NOVA_TEST_TLS_ROOTS` as a promise.

## 11. Decisions

The user's, quoted as given: each option's name in Thai ends "(แนะนำ)",
"recommended"; the text after it says what was chosen. H1 to H12 are of
2026-12-07 (6.5's brainstorm), H13 to H15 of 2026-12-08, and H16 to H27
of 2026-12-11 (6.5b's brainstorm). Those that bind 6.5b:

- **H1** "6.5a แล้ว 6.5b (แนะนำ)": 6.5b is HTTPS with `rustls`, with its
  own spec, prototype, plan and pull request; the Release workflow runs
  on 6.5b's pull request (§1, §4).
- **H3** "runtime + dev-dep สำหรับ test (แนะนำ)": `rustls` (`ring`,
  `std`, `tls12`, no default features) and `webpki-roots` for
  `nova-runtime`; `rustls` as a dev-dependency of `nova-cli` for a TLS
  test server (§3.8, §5).
- **H7** "เพิ่ม kind ใน HttpErrorKind (แนะนำ)": `Tls` among the kinds,
  from 6.5a (§3.5).
- **H8** "30 วิ / 10 redirect / 64 KiB / 10 MiB (แนะนำ)": 6.5a's
  defaults, `https` to `http` refused on a redirect among them, and one
  connection per request (§3.4).
- **H9** "นับรวม deadline เดียว (แนะนำ)": one deadline; the handshake
  runs under what is left of it (§3.2, §3.4).
- **H11** "ยอมรับและวัดใน prototype (แนะนำ)", and
  **H15** "ทำตาม H11 ให้ CI ตัดสิน (แนะนำ)": the check cost measured in
  the prototype; a Selfhost line crossed on CI goes to the user with the
  figures, 6.2's choice first: accept, record, look again at `main`'s
  next run (§4, §6).
- **H16** "rustls 0.23.45 + roots 1.0.12 (แนะนำ)": `rustls` at the
  lock's 0.23.45, no deprecation; `webpki-roots` moved to 1.0.12,
  `ureq`'s with it (§3.8; §3.10 item 1).
- **H17** "webpki-roots ฝังใน runtime (แนะนำ)": the roots built into the
  runtime (§3.3).
- **H18** "ใน socket table + handshake builtin เดียว (แนะนำ)": the
  `rustls` session beside its `TcpStream` in the runtime's socket table;
  one builtin, `net_tls_handshake(fd, host, ms)`; reads, writes and
  close unchanged for std (§3.1, §3.2).
- **H19** "ใส่ gc-sections/dead_strip ใน 6.5b (แนะนำ)":
  `-Wl,--gc-sections` on Linux and `-Wl,-dead_strip` on macOS in the
  driver's link; MSVC's `/OPT:REF` default noted (§3.6).
- **H20** "env var ที่ใช้เฉพาะ loopback (แนะนำ)": a `NOVA_` variable
  naming a PEM file whose roots are added only for loopback hosts, as
  `NOVA_GITHUB_API` is honoured only for loopback; outside the stability
  promise (§3.3).
- **H21** "CA + leaf, อายุ 100 ปี, ไฟล์ PEM ใน tests/ (แนะนำ)": ECDSA
  P-256; SAN `localhost`, `127.0.0.1` and `::1`; the generating script
  committed; the test key public by design (§5).
- **H22** "Tls + ข้อความของ rustls (แนะนำ)": every handshake and
  certificate failure `Tls`, "TLS with <host>:<port> failed: <rustls's
  Display>"; goldens pin only stable texts; a TLS failure mid-body
  `Transport`; a redirect from `https` to `http` `Tls` (§3.4).
- **H23** "Error เฉพาะ body แบบอ่านจนปิด (แนะนำ)": a missing
  `close_notify` is an error only for a close-delimited body, where
  truncation cannot otherwise be seen; with `content-length` or chunked
  framing complete, the end is accepted (§3.4).
- **H24** "เปิดตามค่าตั้งต้นของ rustls (แนะนำ)": resumption as `rustls`
  sets it, an in-memory cache of 256 names, per executor thread; no
  0-RTT (§3.3).
- **H25** "TLS 1.3 และ 1.2 (แนะนำ)": both versions (§3.3).
- **H26** "ส่ง http/1.1 (แนะนำ)": ALPN `http/1.1` (§3.3).
- **H27** "ส่งแบบไม่รอ (แนะนำ)": `close_notify` once, without waiting,
  then the socket closes (§3.1).

**The user's answers on this draft** (2026-12-11), with the approval
of the spec and of R1 to R26 (R21 as H28 changes it):

- **H28** "ใส่ใน 6.5b เลย (แนะนำ)": the CDLA-Permissive-2.0 text ships
  now, `LICENSE-CDLA-PERMISSIVE-2.0` in the repository and in the
  release archive by `release.yml`'s pack step (§3.8), in place of R21's
  "in 6.6".
- **H29** "เรียก uname -s ตอน build (แนะนำ)": R17 as written (§3.6).
- **H30** "ตาม address ที่ต่อจริงเป็น loopback (แนะนำ)": R11 as written,
  the test roots chosen by the peer's address (§3.3).

**Made in this spec, each a recommendation for the user to approve or
change,** with its alternatives and their costs:

- **R1. Names:** this spec,
  `docs/superpowers/specs/2026-12-11-phase-6-5b-https-for-the-http-client-design.md`;
  ADR 0068, `https-for-the-http-client`; the branch
  `claude/loving-archimedes-frtf5q-65b`. *Alternatives:* any; no cost.
- **R2. Exact pins,** `=0.23.45` and `=1.0.12` in `nova-runtime` and
  `=0.23.45` in `nova-cli`'s dev-dependency; the lock moved by `cargo
  update -p webpki-roots --precise 1.0.12`. *Alternative:* caret
  requirements, `"0.23.45"` and `"1.0.12"`: a later `cargo update` could
  take `rustls` 0.23.48, with its deprecation and new texts, or new
  roots, silently. *Alternative:* one `[workspace.dependencies]` entry
  for `rustls`, which both crates take: one line kept in step, but a
  third place that names it.
- **R3. A new module, `tls.rs`,** for the configuration, the steps and
  the handshake, `net.rs` keeping the table and dispatching;
  `Sock::Tls(Box<TlsSock>)`. *Alternative:* all in `net.rs`, 4,621 lines
  already, whose no-panic guard would then cover it.
- **R4. No new status code:** `INVALID_DATA` for what TLS refuses and
  for an end without `close_notify`, the socket's own statuses, `OTHER`
  for the rest; std makes every handshake status but 0 and 6 `Tls`.
  *Alternative:* a new code, 9: one more constant in a numbering shared
  with `std/io`, which would read it as `Other` anyway, and a change to
  a documented wire contract (`net.rs:146-149`).
- **R5. The runtime's own words** where `rustls`'s are about the socket:
  "the connection closed during the TLS handshake"; "the connection
  closed without TLS close_notify", in place of a text with a URL in it;
  "TLS failed: " before `rustls`'s words on a read or a write; "the TLS
  handshake took longer than its deadline"; the test roots' messages;
  and, for a TLS connection that ends without `close_notify` before a
  body is whole, those words rather than 6.5a's "connection closed
  mid-body". *Alternative:* a framing flag passed to `read_within` to
  keep 6.5a's words there: more Nova, and a status std cannot tell from
  other `InvalidData` without R4's alternative.
- **R6. std's message,** "TLS with <host>:<port> failed: " and the
  runtime's, with the connect's `addr`, an IPv6 host in brackets. From
  H22; no alternative weighed.
- **R7. The downgrade's words:** `Tls`, "a redirect from https to http
  is refused", decided before anything is connected. *Alternative:*
  `BadResponse`, as another scheme is; H22 chose `Tls`.
- **R8. The handshake's deadline kept exactly,** in nanoseconds since
  the runtime's clock origin, so it never gives up before the exchange's
  own, and status 6 is `Timeout`. *Alternative:* `read_timeout`'s whole
  milliseconds and a retry loop in std, which would need the handshake
  to go on from a second call.
- **R9. A third slot in the write future** for the count queued, so
  plaintext is queued once and a write ends when flushed. *Alternative:*
  a write that ends once its plaintext is queued, the next read flushing
  it: no slot, but a write that counts bytes not yet sent, and a failure
  that shows on the read.
- **R10. The read's order:** plaintext, then the flush, then the socket
  (§3.1). *Alternative:* the probe's flush first: a read could park on
  write readiness with plaintext waiting.
- **R11. A configuration per executor thread, a second when the test
  roots are set, chosen by the peer's address being loopback.**
  *Alternative:* by the host's spelling (`127.0.0.1`, `::1`,
  `localhost`), as `NOVA_GITHUB_API` checks a URL: `localhost` would
  need its own rule, and the spelling says nothing of the socket it
  reached. *Alternative:* one configuration and a verifier of our own
  that consults the peer: more code over `rustls`'s verifier.
- **R12. The variable `NOVA_TEST_TLS_ROOTS`,** read once a thread at the
  first loopback handshake; a bad file fails each loopback handshake as
  `Tls`, naming the variable; documented in `tls.rs` and ADR 0068 alone.
  *Alternatives:* a bad file ignored (a test then fails as
  `UnknownIssuer` without saying why); a bad file aborting the program
  (a test variable would end programs).
- **R13. `catch_unwind` around each TLS step,** a panic a TLS failure
  and its entry dropped. *Alternative:* `abort_with`, the runtime's way
  for a broken contract: a server whose answer panics `rustls` would end
  the program.
- **R14. `builder_with_provider(ring::default_provider())`,** never
  `builder()` (§3.3). No alternative weighed: `builder()` can panic.
- **R15. `tests/tls/`:** `gen.sh` (OpenSSL); `ca.pem`, `server.pem` and
  its key; `wrong-name.pem`; `other-ca.pem` and `untrusted.pem`;
  `expired.pem`; the keys; `*.pem text eol=lf` in `.gitattributes`.
  *Alternatives:* certificates made at test time (a new crate, `rcgen`,
  not in the lock); PEM text inside the Rust tests (which the goldens'
  variable cannot name).
- **R16. The goldens** `http_client_https` and
  `http_client_https_failures`, their helper, ports in a fixed temporary
  file, `--release` inside the helper under `NOVA_REQUIRE_CLANG=1`, both
  left out of the two walks; 6.5a's `https` lines removed (§3.10 item
  7). *Alternative:* success paths tested in Rust alone (the research's
  option 3): no golden would hold the client's success.
- **R17. N knows macOS by `uname -s`.** *Alternatives:* a std function
  that names the system (a public API, a snapshot change); `cc
  -dumpmachine` (asks the compiler whose linker takes the flag, but its
  output's form varies); the flag on Linux alone and none for N on macOS
  (S1 on macOS would then differ from S0, where no test looks).
- **R18. The flags after `-lm`,** in the same place in S0 and N. No
  alternative weighed: the place does not change their effect.
- **R19. `gate.sh` prints the size of the program it builds,** the way
  this pull request learns macOS's and Windows' sizes, which every later
  run's log keeps. *Alternatives:* a draft pull request before the plan;
  Linux's figures alone.
- **R20. No draft pull request;** macOS and Windows first in the pull
  request's CI, as in 6.5a. *Alternative:* a draft, to see `-dead_strip`
  and MSVC first: a CI run before the plan, and a branch pushed before
  the user's word on it.
- **R21. The CDLA text** (§3.8): recorded in ADR 0068 and in §6's
  amendment ("each program carries Mozilla's root certificates, from
  `webpki-roots`, under CDLA-Permissive-2.0"), the agreement's text
  added to the release archive in 6.6 with its licence check.
  *Alternative:* the text in the archive now, a
  `LICENSE-CDLA-PERMISSIVE-2.0` file in `release.yml`'s pack step, in a
  pull request that runs the Release workflow already. **The user chose
  the alternative (H28):** the text ships in 6.5b.
- **R22. "443 for `https`" left unheld,** as 6.5a left "80": no test can
  listen on 443, and §6's amendment states it as the module's docs do,
  ADR 0068 naming it among the claims no test holds. **No new doc
  test:** a doc test cannot trust a server it starts (the test roots are
  unset there and unpromised), and one against the internet would not
  run offline.
- **R23. The cut** (§7): the link first, then the runtime with its
  builtin in one commit, then the client. *Alternative:* the link last:
  TLS would grow every program for two commits.
- **R24. `http` to `https` drops `authorization`, `cookie` and `host`,**
  as 6.5a's `redirected` does for any change of scheme. *Alternative:*
  keep them when the same host moves to `https`: a change to 6.5a's
  rule.
- **R25. The handshake's arguments:** a descriptor that is not a plain
  stream is "socket is not open"; `ms` below 0 is no deadline and 0
  gives up at once, as `net_connect_timeout`'s. No alternative weighed.
- **R26. The records** of §8, dated notes where history stands.

## 12. Gate

6.5b is done when its pull request is merged by rebase on the user's
word, CI green on it and on `main`'s merged commit, and:
- **the plan's gate for 6.5** (`docs/phase-6-plan.md:652-654`): the
  tests pass on three systems with no internet, against servers the
  tests start, plain and with a checked-in test certificate
  (`:648-650`); the golden suite, the WASM suite and the Browser job
  still pass; `20-STDLIB.md` §6 up to date, and an ADR;
- **what the decisions add:** the Release workflow green on this pull
  request (H1); the two dependencies and the dev-dependency as §3.8 has
  them, and the lock's diff exactly its lines (H3, H16); `Tls` with its
  producers and no new kind (H7, H22); H8's defaults unchanged and
  `https` to `http` refused; the handshake under the one deadline (H9);
  the check cost measured, and the Selfhost job within its lines or as
  the user rules (H11, H15); the roots built in (H17); one builtin, in
  S0 and N (H18); the flags in S0's and N's links, and sizes recorded
  for three systems (H19); the test roots for loopback peers alone
  (H20); the certificates as H21 has them; `close_notify` as H23 and H27
  have it; resumption, TLS 1.3 and 1.2, and ALPN as H24 to H26 have
  them;
- the CDLA-Permissive-2.0 text at the repository's root and in the
  release archive (H28);
- fmt, Clippy, MSRV 1.78 and the package gate pass; the differential
  holds on three systems, and the bootstrap, S1 == S2 == S3;
- **ADR 0068 and §8's notes are merged.**

**The user's answers on this draft** (2026-12-11): H28, the CDLA text
now; H29, R17 as written; H30, R11 as written; and the spec approved
with R1 to R26, R21 as H28 changes it (§11).

## Amendment (2026-12-13)

Dated, with the plan
`docs/superpowers/plans/2026-12-12-phase-6-5b-https-for-the-http-client.md`,
after the prototype's six parts, of 2026-12-11 and 2026-12-12; the user's
H31 to H33 on its part 4a's figures, of 2026-12-12; the main session's
check of each part and its rulings (a) to (j) and (l) on the records,
the split, the reds, Rust 1.78's check and the goldens' times, of
2026-12-12, which the plan carries out (items 11, 18, 28 and 32 to 39);
and the plan's split, of 2026-12-12,
and its replay, of 2026-12-12 and 2026-12-13 (items 40 to 43). Where
this section and the text above differ, this section holds; ADR 0068
records each point.
It names `main`'s commits only, and the plan's tasks where it names where
a change lands. Line numbers are this spec's own, as approved.

### Where the spec is wrong

1. **The TLS entry is a trait object** (§3.1, :299-306 and :308-316; R3,
   :1546-1549: `Sock::Tls(Box<TlsSock>)`, `try_read` and `try_write`
   calling the TLS steps by name). Built so in the prototype's part 2,
   every program that reads, writes or closes a socket linked `rustls`'
   record layer, which the link's flag cannot drop while a plain path
   names it: `http_client_api`, with no HTTPS in std yet, grew from
   6,712,272 bytes with the flag to 7,028,944 (+316,672; stripped
   +237,568), 376 of `rustls`' symbols in it. The entry is
   `Sock::Tls(Box<dyn TlsSession>)`, boxed in one place, `net.rs`'s
   `start_tls`, by the handshake's first poll; the read, the write and the
   close reach the steps through the trait, so only the handshake names
   them: 6,727,152 bytes (stripped 734,280, against the flag's 726,088), 6
   of `rustls`' symbols, hello world within 112 bytes. The session stays
   in the socket table under its stream's descriptor, and there is one
   builtin: within H18 (the main session's ruling (f)). `TlsSock` keeps
   §3.1's two fields and is the trait's one implementation.
2. **`handshake_step` on the trait** (§3.2, :432-446). The handshake's
   later polls reach the session through the table as a trait object, so
   the trait carries the handshake's steps beside the read, the write and
   the close (`crates/nova-runtime/src/tls.rs:145-163`); a test-only
   `conn_for_test` looks inside the session.
3. **`with_tls` and `start_tls`** (§3.1, :310-316, which keeps
   `with_stream` `Stream`-only and names no accessor for a TLS entry).
   `with_tls(fd, f)` (`crates/nova-runtime/src/net.rs:277-290`) hands `f`
   a `&mut dyn TlsSession` inside the table's borrow, a missing entry or
   another kind being `None`, as `with_stream` does; `f` must not touch
   the table again, and a step that panics is caught inside it, its entry
   removed by the caller once the borrow has ended. `start_tls(fd, begin,
   not_a_stream)` (`:302-322`) turns a `Stream` entry into a `Tls` one
   under the same descriptor, `begin` making the session from the stream,
   whose peer it reads; any other entry is "socket is not open" (R25).
4. **`ms` 0** (§3.2, :410-412; R25, :1652-1654: "0 gives up at once"). It
   gives up at the first park, the first poll having made its attempt;
   the client never gives 0.
5. **`stage_io_park`'s production sites** (§3.9 item 6, :947-952, "with the
   handshake's two and the TLS read's write park"). Seven, not eight: the
   handshake's poll function stages whichever interest its step names at
   one site, and a TLS read's write park goes through `poll_read`'s and
   `poll_read_timeout`'s own sites (`crates/nova-runtime/src/task.rs:713-726`).
6. **A handshake can settle with no park** (§2.6, :269: "every loopback
   handshake took one park"; §5 item 3, :1188: "one interest a park").
   In part 2's measures a plain HTTP server that answered at once failed
   the handshake in its first poll, with no park; a full TLS 1.2
   handshake took two parks, and a full TLS 1.3 handshake or a resumed
   one took one; and once in ten runs a loopback TLS server's flight
   arrived within the first poll. So the park test's server waits 50 ms
   before it answers, and no test asserts a park for a failure.
7. **The ClientHello is read whole before a close** (§5 item 1,
   :1165-1166: "its own listener closing once it has read the
   ClientHello"; §5 item 3, :1196). A server that closes with part of the
   ClientHello unread resets the connection, and the client then gets the
   system's reset, not the end of the stream that "the connection closed
   during the TLS handshake" names. The ClientHello is one record, 233
   bytes by address here; the golden's server
   (`tests/runtime/http_client_https_failures.nova:87-114`) and the unit
   test's read it to its last byte, by its header's length, and then
   close.
8. **Tickets, and closes that reset** (§5 item 3, :1207-1211). A TLS 1.3
   server's session tickets that the client has not read make the
   client's close a reset, which cut the server's reading short; so the
   unit tests' servers send no tickets where the client writes a large
   body or closes, and the harness's servers shut their write side and
   read to the end before they close.

### Where the spec is silent, and what the prototype chose

9. **The debug runtime's size, and H31** (§2.6, :276-277; §3.8, :814-911,
   which changes no profile). With TLS in the runtime, the programs
   linked with the debug runtime nearly doubled despite the flag: hello
   world from 10,179,992 bytes (the flag alone) to 19,549,400, the
   bootstrap's S1 from 12,005,848 to 21,408,152, by the debug info of the
   archive members the link keeps (`rustls` 2.91 MB of `.debug_info`,
   `rustls-webpki` 0.43, `rustls-pki-types` 0.11, `nova_runtime` 0.29
   more, `.debug_str` 3.6 more; `ring`'s unchanged). Part 4a measured four
   variants; the user's H31 (2026-12-12) took `[profile.dev.package.<name>]
   debug = false` for `rustls`, `rustls-webpki` and `webpki-roots` in the
   workspace's `Cargo.toml`: hello world 10,970,944 bytes, S1 12,825,360,
   hello's link 357 to 259 ms, and a backtrace still naming the runtime's
   frames with file and line. Cargo reads the tables only where this
   workspace is the root (`cargo test`, CI), not for an installed
   `nova`'s release runtime or the packaged crates. The plan's Task 2.
10. **`install_scripts.rs`'s `pack`** (§7 item 4, :1322-1329, which names
    `release.yml`'s step alone). The test's `pack` mirrors `release.yml`'s
    pack step, so it copies `LICENSE-CDLA-PERMISSIVE-2.0` too; without the
    file, 7 of its 9 tests fail (part of Task 2's red).
11. **The harness's four servers and one ports file** (§5 item 1,
    :1126-1141). `TLS_SERVERS` (`crates/nova-cli/tests/run_tests.rs:10425-10430`):
    the trusted server, one speaking TLS 1.2 alone, one with the second
    CA's leaf and one with the `example.test` leaf, all four started for
    each golden by `https_golden` (`:10713`) and for each run test, their
    ports written in that order to one file, `nova_<name>_ports.txt`, from
    which each golden reads the two it uses. `https_golden` returns what
    the servers saw, and the tests assert it: every connection served for
    `http_client_https`, and for `http_client_https_failures` the client's
    alerts, `UnknownCA` and `BadCertificate`, once a run. The failures
    golden's own servers hold a connection 15 s at most; `https_golden`
    prints each run's time on standard error.
12. **The goldens' lines beyond §5's list** (§5 item 1, :1142-1156). In
    `http_client_https`: `put`, a `PUT` with `authorization` and a body
    through `ClientRequest`; `by its length`, a `content-length` body of
    its own beside the echo's; and the echo's `auth` field, which shows
    `authorization` dropped from `http` to `https` and kept on the TLS
    server's redirect to itself (R24).
13. **The missing roots file's message** (§5 item 2, :1176-1178).
    `https_with_a_bad_test_roots_file_is_tls` checks it up to `cannot read
    <path>: `, the system's words after it differing by system; the file
    with no certificate is checked whole.
14. **The certificates and `.gitattributes`** (§4, :1086-1091; §7 item 4).
    The plan's split puts `tests/tls/` in Task 2's tests block and
    `.gitattributes`' `*.pem text eol=lf` line, with its comment, in its
    code block; the task's one commit holds both, so no commit of `main`
    holds the certificates without the line. They were made on
    2026-12-12, valid 36,500 days, the expired leaf from 2020-01-01 to
    2021-01-01, as §5 has them.

### The reds, and the plan's cut

15. **The reds' shape** (§5, :1098-1100: each test seen to fail before its
    code, or a mutant showing its red, or the plan saying that none does).
    Task 1's tests block fails at `programs_are_linked_without_dead_code`,
    `cc`'s arguments ending at `-lm`. Task 2's fails to compile (`E0599`,
    `E0061`, `E0023`): the runtime's unit tests are `tls.rs`', a file the
    task makes whole and its code block holds, and `net.rs`' test hunks use
    the code's new forms; `install_scripts` (item 10),
    `every_form_the_emitter_handles_occurs_in_the_compared_ll` (the new
    `LL_UNREACHABLE` entry names no form) and N's count of runtime
    functions fail beside it. Each of `tls.rs`' 23 tests' own red is a
    mutant's or the prototype's run with the steps stubbed (22 of 23
    failing, the 23rd, `no_tls_intrinsic_can_panic`, by a mutant); four
    are failed by no mutant aimed at them, and the plan names them. Task
    3's: by the main session's ruling (h), `nova-cli`'s `rustls`
    dev-dependency and its lock line are test infrastructure and come in
    the tests block, so the block builds and its red is the four new run
    tests' "Tls https is not supported yet", not `E0433` for a crate the
    harness cannot find. The differential's new cases pass before their
    code, both compilers refusing `_103`'s call and taking the reserved
    word alike; WASM's gate and `index_complete` pass before Task 3's
    code, counting files its tests block adds.
16. **The runtime's item in two blocks** (§7 item 4, :1322-1329): still one
    commit, the plan's Task 2, its tests block and its code block applied
    before it, so nothing of the runtime's TLS is committed without its
    builtin.
17. **The lock** (§3.8, :873-875: "The plan makes the change with `cargo
    update -p webpki-roots --precise 1.0.12`"). The prototype made it so,
    offline, and the plan's blocks carry the lines it made; `--locked`
    refuses any other, and each task checks the lock's SHA-256. The diff
    is §3.8's exactly: the three dependency-list lines (two at Task 2, one
    at Task 3) and `webpki-roots` 1.0.9 to 1.0.12 with the checksum §3.8
    gives; 255 packages before and after.

### Figures against the spec's expectations

18. **The size** (§3.10 item 9, :999-1000; §7, :1340-1346: "about 2,000 to
    3,000 lines"). The plan's Tasks 1 to 3 add 3,630 lines and remove 173
    between the spec's commit and Task 3's tree, as ADR 0068 and the
    Phase 6 plan's note now say (the main session's ruling (i)), and 3,638
    and 181 as commits (`LL_UNREACHABLE`'s entry and its count, which Task
    2 adds and Task 3 takes out, counting in both): `tls.rs` 1,847 (732 of
    production and 1,115 of unit tests, against 500 to 800 and 700 to
    1,000), `run_tests.rs` 562 (the link's test, the harness's servers and
    the run tests; 400 to 600), the two goldens and their outputs 344 (300
    to 450), `net.rs` 298 added and 81 removed (80 to 150), `gen.sh` 105
    (about 80) and the certificates 92, `std/http` 78 and 47 (about 90),
    the CDLA text 61, and the link 52 with `gate.sh`'s line (about 30).
    Between this spec's commit and the prototype's tree before its docs
    commit, the prototype's net diff added 3,612 lines and removed 163,
    without the docs commit's comment lines in `net.rs` and `tls.rs`,
    which the plan's Task 2 holds. 6.5a, too, went past its estimate (ADR
    0067 §9).
19. **Every program's size** (§2.6, :272-280; §3.6, :723-735). Hello
    world with the release runtime from 8,270,872 bytes to 6,243,152 with
    the flag (the research's 6,243,144), stripped 1,918,344 to 365,408;
    6,245,184 with TLS in the runtime and 6,245,296 behind the trait
    object, stripped unchanged; measured in one session with the base's
    runtime beside the tip's, TLS adds 2,144 bytes to it, none stripped
    (the research's 2,440). A program that uses the client links TLS:
    `http_client_api` 8,406,144 to 8,524,960 bytes (+1.4%), stripped +9.0%,
    `rustls`' 985 symbols and 456 KB in it. `14-CODEGEN.md` §10.3's
    "Stripped release hello world: < 5 MB" holds. Rust's own link
    (:709-713): `rustc --print link-args` for a Rust executable shows
    `-Wl,--gc-sections`.
20. **Link time and the suite's time** (§3.6, :736-738; §6 item 1,
    :1275-1282). Hello world's link, best of five, with the release
    runtime 117 to 104 ms with the flag (the research's 105 to 96), 139
    ms with TLS; with the debug runtime 207 to 177 ms with the flag, 377
    with TLS, 357 behind the trait object and 259 with H31's tables.
    `cargo test --workspace` with the debug runtime, 399.9 s at the base
    and 379.0 s with the flag, one run each.
21. **The bootstrap and N's `.ll`** (§3.6, :731-735; §3.7, :809-812). S1 ==
    S2 == S3 with the debug runtime: 14,887,040 bytes at `1a332917` (§3.6
    cites ADR 0067 §11's 14,882,816, 6.5a's own figure), 12,005,848 with
    the flag, 21,408,152 with TLS (item 9), 21,275,608 behind the trait
    object, 12,825,360 with H31's tables, and 12,825,376 in the plan's
    split, with the runtime's doc-comment lines; N's `.ll` 13,035,726 to
    13,041,229 bytes (+5,503, N's flag and `uname`) and 13,046,383
    (+5,154, N's seven entries and S0's new `declare`).
22. **The nested build and `nova`** (§2.6, :284-286; §3.8, :888-894). The
    nested release runtime rebuild, best of three, 2.21 s at the base and
    3.84 s at the tip; the release `nova` 28,473,656 to 29,734,096 bytes
    (+1,260,440), its gzipped runtime payload 7,571,215 to 8,642,534
    (+1,071,319; the research's "about 1.07 MB").
23. **Memory** (§3.3, :538-543; §9 risk 8). A configuration with the
    bundled roots 24,088 bytes, the loopback one with the test CA 32,347;
    a connection 2,450 bytes made, 8,045 after its handshake and 8,194
    after a 53-byte body (8,468 with tickets), 1,095 kept after its drop
    (part 2, a test-only measuring module, since removed).
24. **The handshake's cost** (§6 item 2, :1283-1287). On loopback, 300
    each, medians: TLS 1.3 full by address 1,228 µs (one park), resumed by
    name 1,342 µs (one); TLS 1.2 full 1,303 µs (two), resumed 456 µs
    (one). A resumed TLS 1.3 handshake took no less time here than a full
    one.
25. **The words on 0.23.45** (§5 item 1, :1170-1171; §3.4, :627-635). None
    of the goldens' and unit tests' texts differs from the research's on
    0.23.48. Each handshake failure took 0 or 1 ms and at most one park.
26. **The goldens' times** (§6 item 3, :1288-1291). `http_client_https`
    0.70 to 0.76 s under `nova run` and 2.73 to 2.83 s under GC stress;
    `http_client_https_failures` 0.80 to 0.86 s each way, its silent
    server's 300 ms among them: neither nears 20 s, so both keep GC
    stress.
27. **The suite and `selfhost.rs`** (§4, :1053-1071; §6 item 4,
    :1292-1296). 28 new tests, 23 in `tls.rs` and 5 run tests (one Unix
    only): `cargo test --workspace` 2,948 to 2,976 passed, 117 result
    lines; the release walk "164 passed, 11 excluded"; `index_complete`
    204 programs and 239 files; `selfhost.rs` 73 passed throughout. Base
    and tip side by side, four interleaved runs each, `selfhost.rs` took
    +2.5% (medians 233.5 and 239.4 s, the pairs +1.5% to +3.9%), not
    6.5a's +13.7%: 14 lines of `std/http` code (1,533 to 1,547; §4's
    "about 20") and two goldens join the corpus. N's check of hello world
    +2.2% and +1.2%; S0's within its spread.
28. **Rust 1.78** (§6 item 7, :1300-1304). Offline, the 1.78 cargo could
    not read the registry's index the newer cargo wrote ("no matching
    package named `smol_str` found"); online, `cargo check --locked
    --workspace` under `-D warnings` was clean in 28 s, the lock
    unchanged. That check filled 1.78's cache, and the same check with
    `--offline` then ran clean in 19 s at the plan's split (the main
    session's ruling (j)). The plan runs it once more at its last commit,
    offline; if 1.78 cannot read the index there, CI's MSRV job settles it,
    and no step goes online for it.

### The prototype's measures beyond §6

29. **The playground** (§6 item 4, :1292-1296). Part 4a could not build
    it, the machine having no `wasm32-unknown-unknown` target; the user's
    H33 (2026-12-12) installed it, and part 4b measured the base beside
    the tip: 732,855 to 733,405 bytes gzipped (+550), hello world's first
    compile 114.1 to 114.05 ms, the median of ten medians of five 70.75 to
    71.15 ms.
30. **`nova-bench-http`** (not in §6; H32). Part 4a's first command was
    refused by a safety check, holding a removal by an unguarded path, and
    nothing of it ran; by the user's H32 part 4b ran it with guarded
    paths, the base's server beside the tip's, four rounds: medians
    50,182.8 and 51,042.7 requests a second, +1.7%, errors 0. The third
    kind of socket entry costs a plain server nothing measurable.
31. **ADR 0067's mutant "`https` refused as `InvalidUrl`"** (§3.10 item 7,
    :989-995). With 6.5a's `https` lines out of `http_client_api` and
    `http_client_redirects`, it has nothing left to catch; ADR 0067's
    dated note says so (the plan's Task 5), and the plan's mutants do not
    carry it.

### The main session's rulings, and the plan's cut

32. **The records' own dates:** ruling (a). ADR 0068's Status and every
    dated note (`20-STDLIB.md`'s §1 note and §6 amendment,
    `14-CODEGEN.md`'s §11 amendment; the Phase 6 plan's, the master
    spec's, and ADRs 0059's, 0060's, 0062's and 0067's) carry the day of
    the commit that writes them, set by the plan's `redate.sh` in that
    commit's task and checked against that day: three places in Task 4,
    seven in Task 5. The split carries the placeholder `2026-12-..` in
    each. History stays, each date found by its words: the user's
    decisions, the research's day, the prototype's runs, the certificates'
    days, 6.5a's amendment of 2026-12-10, and file names.
33. **No pending CI section:** ruling (b). ADR 0068 §14 keeps what this
    pull request's CI runs first (macOS, Windows, IPv6, a `localhost`
    that gives `::1` first, the Release workflow, the counts, the Selfhost
    lines) and says those figures are the pull request's, not the
    record's.
34. **The plan's path:** ruling (c). ADR 0068's Status and References
    name it; so does this section's opening.
35. **Folding:** ruling (d). The trait object (items 1 to 3),
    `install_scripts.rs`'s `pack` (item 10), H31's tables (item 9) and the
    docs commit's doc-comment lines in `net.rs` and `tls.rs` go to the
    runtime's item, the plan's Task 2.
36. **The Selfhost job:** ruling (e), H11, H15. The plan's CI Expected
    gives the job's times scaled by item 27's ratio, ×1.025 (the largest
    pair ×1.039), against the lines of 80, 100 and 110 s: about 62, 92
    and 74 s from `main`'s run at `1a332917`, each under its line; a time
    past its line goes to the user with the figures and the merge
    question, 6.2's choice first.
37. **The trait object:** ruling (f), item 1.
38. **The claims that hold the docs:** ruling (g). As 6.5a's, a list of
    `20-STDLIB.md` §6's amendment's claims, each held by a golden line, a
    unit test or a run test, or named as held in part or by none ("443 for
    `https`", R22), checked at the plan's Tasks 4 and 5.
39. **The client's dev-dependency:** ruling (h), item 15.

### The plan's split and replay

40. **The split** (§7): items 3 to 7 are the plan's Tasks 1 to 5, Tasks 1
    to 3 a tests block and a code block each, one commit a task, Tasks 4
    and 5 one block each; 60 files, 4,929 lines added and 173 removed, the
    prototype's last tree; no added line holds a CR, a NUL, trailing
    whitespace or a local path.
41. **The suite at each code commit:** `2949 1 9`, `2972 1 9` and `2976 1
    9` at Tasks 1 to 3, `2948 1 9` at the spec's commit, 117 result lines
    each, the one failure an IPv6 test the machine cannot run; so the
    replay found them, the plan followed step by step on a local branch
    from this spec's commit, each task's tree the split's: `selfhost.rs`
    73 passed and 3 ignored each time; the `clang-18` command 3 passed,
    S1 == S2 == S3 12,005,848 bytes at Task 1 and 12,825,376 at Tasks 2
    and 3 (the debug runtime), N's `.ll` 13,041,229 and then 13,046,383
    bytes; the release walk "164 passed, 9 excluded" at Tasks 1 and 2 and
    "164 passed, 11 excluded" at Task 3; and each tests block's red as the
    plan gives it: Task 1's `programs_are_linked_without_dead_code`, "cc's
    arguments end with -Wl,--gc-sections after -lm"; Task 2's compile
    errors (`E0599` in the resolver's tests, `E0061` and `E0023` in
    `net.rs`'), `install_scripts` failing 7 of 9 on the missing CDLA file,
    `LL_UNREACHABLE`'s entry that names no form and N's 113 runtime
    functions; Task 3's four run tests, every line "Tls https is not
    supported yet", and "no compared .ll holds" the builtin's call.
42. **The mutants:** 30, §5's list as the prototype ran it, each caught by
    the tests it names, M15 (the handshake's deadline floored to the
    millisecond) among them, so no slip of §5's is left uncaught; M22 (N's
    signature) is caught only once `std/http` calls the builtin, at Task
    3; at the plan's last commit, in its replay, all 30 were caught, each
    by exactly the tests the plan names for it, the tree clean after
    each.
43. **At the last commit,** in the plan's replay, on 2026-12-13:
    `cargo test --workspace` under `RUST_BACKTRACE=1`, `2976 1 9`, 117
    result lines; `selfhost.rs` 73 passed, 3 ignored; `cargo fmt`, both
    Clippy commands, the Playground job's wasm32 Clippy and `nova fmt
    --check std examples selfhost` clean; Rust 1.78's `cargo check
    --locked --workspace --offline` under `-D warnings` clean (item 28),
    the index read offline; against this spec's commit, the manifests and
    the lock `4 files changed, 48 insertions(+), 2 deletions(-)`, the
    lock's diff §3.8's lines (item 17); the bootstrap S1 == S2 == S3,
    12,825,376 bytes each with the debug runtime, and N's `.ll` 13,046,383
    bytes from each; the release walk "164 passed, 11 excluded" and the
    two new goldens under `--release` (at Task 3, `http_client_https`
    3.02 s under GC stress, far from §6 item 3's 20 s); the playground
    2,370,437 bytes raw and 733,405 gzipped without `wasm-opt` (item 29),
    its Node and Chromium tests passing, hello world's first compile 111.1
    ms in Chromium; the Browser job's `blog.mjs` passing, and `ssr.mjs`
    failing as at 6.5a's base under the machine's Playwright 1.63
    ("route.continue: Route is already handled!"), which CI's pinned
    1.56.1 decides. What the replay found was the plan's own text (its
    times, a disk check before the release walk, the few seconds a narrow
    test run spends building, the lock's share of the manifests' count, a
    count of processes that counted its own shell, and `RUST_BACKTRACE`
    for `selfhost.rs` as CI sets it), and a second replay of the last
    commit's `selfhost.rs`, `clang-18`, release and browser steps, as
    the plan then wrote them, found a count that ran before the server it
    had stopped had ended; each was fixed in the plan, and none changes
    this spec.
