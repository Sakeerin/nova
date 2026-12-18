# ADR 0068 — HTTPS for the HTTP client

## Status

Accepted (2026-12-13). Branch `claude/loving-archimedes-frtf5q-65b`
(`docs/superpowers/specs/2026-12-11-phase-6-5b-https-for-the-http-client-design.md`,
which the user approved on 2026-12-11 with H28 to H30 applied, and the
plan cut from its prototype,
`docs/superpowers/plans/2026-12-12-phase-6-5b-https-for-the-http-client.md`),
written as 6.5b's prototype was built, from
`main` at `1a332917` (6.5a, Sakeerin/nova#159, ADR 0067). It carries out
the second half of the plan's 6.5, "HTTPS through `rustls` on `ring` with
`webpki-roots`, on the user's word, over the runtime's poller"
(`docs/phase-6-plan.md:645-646`), which the user's H1 made a sub-phase of
its own, with its own spec, prototype, plan and pull request, and the
Release workflow's run. There was no draft pull request, by the spec's
R20; the figures here are local, each measured in the prototype on one
Linux machine on 2026-12-11 and 2026-12-12 and labelled with the part
that took it (§11), with those of the review's fixes from the plan's
last checks on the same machine (§15), and name no CI run of this pull
request (§14). It names `main`'s commits only.

The user's decisions, quoted as the spec's §11 quotes them; each option's
name ends "(แนะนำ)", "recommended", and the words after it say what was
chosen:
- **Of 2026-12-07** (6.5's brainstorm), those that bind 6.5b: **H1**
  "6.5a แล้ว 6.5b (แนะนำ)": 6.5b is HTTPS with `rustls`, with its own
  spec, prototype, plan and pull request, and the Release workflow runs
  on its pull request (§14). **H3** "runtime + dev-dep สำหรับ test
  (แนะนำ)": `rustls` (`ring`, `std`, `tls12`, no default features) and
  `webpki-roots` for `nova-runtime`, and `rustls` a dev-dependency of
  `nova-cli` for a TLS test server (§8). **H7** "เพิ่ม kind ใน
  HttpErrorKind (แนะนำ)": `Tls` among the kinds, from 6.5a (§5). **H8**
  "30 วิ / 10 redirect / 64 KiB / 10 MiB (แนะนำ)": 6.5a's defaults,
  `https` to `http` refused on a redirect among them, and one connection
  per request (§5). **H9** "นับรวม deadline เดียว (แนะนำ)": one deadline,
  the handshake under what is left of it (§2, §5). **H11** "ยอมรับและวัดใน
  prototype (แนะนำ)": the check cost measured in the prototype (§11).
- **Of 2026-12-08:** **H15** "ทำตาม H11 ให้ CI ตัดสิน (แนะนำ)": a Selfhost
  line crossed on CI goes to the user with the figures, 6.2's choice
  first: accept the time, record it in the ledger, and look again at
  `main`'s next run (§13).
- **Of 2026-12-11,** 6.5b's brainstorm, after "เริ่ม 6.5b ได้เลย" ("start
  6.5b"): **H16** "rustls 0.23.45 + roots 1.0.12 (แนะนำ)": `rustls` at the
  lock's 0.23.45, with no deprecation, and `webpki-roots` moved to 1.0.12,
  `ureq`'s with it (§8, §10). **H17** "webpki-roots ฝังใน runtime
  (แนะนำ)": the roots built into the runtime (§3). **H18** "ใน socket
  table + handshake builtin เดียว (แนะนำ)": the `rustls` session beside
  its `TcpStream` in the runtime's socket table, and one builtin,
  `net_tls_handshake(fd, host, ms)`; reads, writes and close unchanged for
  std (§1, §2). **H19** "ใส่ gc-sections/dead_strip ใน 6.5b (แนะนำ)":
  `-Wl,--gc-sections` on Linux and `-Wl,-dead_strip` on macOS in the
  driver's link, MSVC's `/OPT:REF` default noted (§6). **H20** "env var
  ที่ใช้เฉพาะ loopback (แนะนำ)": a `NOVA_` variable naming a PEM file whose
  roots are added for loopback alone, outside the stability promise (§4).
  **H21** "CA + leaf, อายุ 100 ปี, ไฟล์ PEM ใน tests/ (แนะนำ)": ECDSA
  P-256, SAN `localhost`, `127.0.0.1` and `::1`, the generating script
  committed, the test key public by design (§4). **H22** "Tls + ข้อความของ
  rustls (แนะนำ)": every handshake and certificate failure `Tls`, `TLS
  with <host>:<port> failed: ` and `rustls`'s `Display`, the goldens
  pinning only stable texts, a TLS failure mid-body `Transport`, and a redirect
  from `https` to `http` `Tls` (§5). **H23** "Error เฉพาะ body
  แบบอ่านจนปิด (แนะนำ)": a missing `close_notify` an error only for a
  body read to the close (§5). **H24** "เปิดตามค่าตั้งต้นของ rustls
  (แนะนำ)": resumption as `rustls` sets it, in memory, per executor
  thread, and no 0-RTT (§3). **H25** "TLS 1.3 และ 1.2 (แนะนำ)". **H26**
  "ส่ง http/1.1 (แนะนำ)": ALPN `http/1.1`. **H27** "ส่งแบบไม่รอ (แนะนำ)":
  `close_notify` once, without waiting, then the socket closed (§1).
- **On the spec's draft, 2026-12-11:** **H28** "ใส่ใน 6.5b เลย (แนะนำ)":
  the CDLA-Permissive-2.0 text ships now, in the repository and in the
  release archive, in place of R21's "in 6.6" (§8). **H29** "เรียก uname
  -s ตอน build (แนะนำ)": N knows macOS by `uname -s` (§6). **H30** "ตาม
  address ที่ต่อจริงเป็น loopback (แนะนำ)": the test roots chosen by the
  connected peer's address (§4). And the spec, "อนุมัติ (แนะนำ)", approved
  with its 26 recommendations, R1 to R26, R21 as H28 changes it.
- **Of 2026-12-12,** on part 4a's figures, "ทำตามที่แนะนำทั้ง 3 ข้อ" ("do as
  recommended, all three"): **H31**, `[profile.dev.package.<name>] debug
  = false` for `rustls`, `rustls-webpki` and `webpki-roots` in the
  workspace's `Cargo.toml` (§8); **H32**, `nova-bench-http` run with the
  base beside the tip, which part 4a had not done (§11);
  **H33**, the `wasm32-unknown-unknown` target installed on the
  prototype's machine, to measure the playground (§11). The rest of that
  answer concerned the machine alone, not the repository.

The prototype was built in six parts on one Linux machine, on a local
branch from the spec's commit, never pushed: part 1 the link, before any
TLS, with the base's figures; part 2 the runtime's TLS, its builtin in
both compilers, the dependencies and the lock, the test certificates, and
the unit tests with their mutants; part 3 the TLS steps put behind a trait
object (§10), then the client, its goldens and run tests, with their
mutants; part 4a the base and the tip measured side by side, and the debug
runtime's size; part 4b H31's tables, the final tree's runs, and the
playground and `nova-bench-http` with the base beside the tip; part 4c the
docs and these records.

## Context

At `1a332917` the client spoke plain HTTP: an `https` URL, and a redirect
to one, was refused with `Tls`, "https is not supported yet", before any
lookup (ADR 0067 §3, §6). `nova` itself already linked `rustls` 0.23.45
and `webpki-roots` 1.0.9 through `nova-index`'s `ureq` 3.2.1, for its own
downloads (`crates/nova-index/Cargo.toml:33-37`), so the lock held every
package the runtime's TLS needs, and `ring` was in the runtime already,
for `std/crypto`. Every native program linked the runtime's archive
whole: S0's `link_cc` and N's `compile_and_link` ran `cc -o OUT OBJ
RUNTIME -lpthread -ldl -lm`, with no flag that drops unreferenced
sections. So the research of 2026-12-11 measured that TLS in the runtime
would add 2,061,960 bytes (+24.9%) to every program, hello world
included, and 13.8 MB with the debug runtime: the plan's risk 3
(`docs/phase-6-plan.md:934-937`). The plan asks for "tests against
servers the tests start, plain and with a checked-in test certificate"
(`:649-650`), with no internet.

## Decision

### 1. The TLS session in the socket table, and its steps (H18, H27)

**The entry.** The runtime's socket table, `net.rs`'s `thread_local!` map
from a descriptor to a `Sock`, gains a third kind of entry,
`Sock::Tls(Box<dyn TlsSession>)` (`crates/nova-runtime/src/net.rs:192-196`):
the connected `TcpStream` and the `rustls::ClientConnection` over it, a
`TlsSock`, under the stream's own descriptor, so std's `TcpStream { fd }`
goes on naming it. The TLS code is a new private module,
`crates/nova-runtime/src/tls.rs`; `net.rs` keeps the table. The box is
made in one place, `start_tls` (`net.rs:302`), which only the
handshake's first poll calls; `try_read`, `try_write` and
`nova_rt_net_close` look the entry up once and reach a TLS entry's steps
through the trait's vtable, never by name, so a program that never shakes
hands links none of them (§10, the prototype's item 1). `with_stream`
stays a `Stream`'s alone, so `local_port`, a connect's settling and every
other stream accessor find a TLS entry the wrong kind, "socket is not
open". So `nova_rt_net_read_future`, `nova_rt_net_write_future`,
`nova_rt_net_read_timeout_future` and `nova_rt_net_close` serve a TLS
descriptor with their symbols, signatures and tables unchanged, as H18
asks.

**The read step** (`read_steps`, `tls.rs:332`), looping while it makes
progress, at most eight reads of the socket a poll (§15): the session's
plaintext first, `reader().read` into a buffer of the read's maximum,
whose bytes are stashed as a plain read's are; `Ok(0)`, the peer's
`close_notify`, is an empty read, the end of the stream; and
`UnexpectedEof`, the end without it, is `INVALID_DATA`, "the connection
closed without TLS close_notify". Then a flush of what the session holds
for the socket, parking on **write** readiness; then `read_tls` from the
socket, parking on **read** readiness, and `process_new_packets`, whose
error, after one attempt to send the alert `rustls` queued, is
`INVALID_DATA`, "TLS failed: " and `rustls`'s words. So a read never parks
while the session holds plaintext, which would wait for nothing, and never
parks on the socket while an alert or a post-handshake message waits to go
out (R10). `ReadStep::WouldBlock` carries the interest it parks on
(`net.rs:1364`), `Interest::Read` for every stream, and `poll_read` and
`poll_read_timeout` stage it, `poll_read_timeout` with its deadline in
every park.

**The write step** (`write_steps`, `tls.rs:372`): a flush of what is
pending, parking on write readiness; the plaintext queued once,
`writer().write`, its count kept in the write future's third slot,
`WRITE_SLOT_QUEUED`, -1 until set, the state now 24 bytes past the
minimum where it was 16 (`net.rs:1559-1563`); then a flush until nothing
is left. A later poll skips the queueing, so no byte is queued twice, and
a TLS write is done when its bytes have reached the socket, as a stream's
is (R9). A stream's write ignores the slot.

**Close** (H27): `nova_rt_net_close` takes the entry out of the table, the
table's borrow ended (`take_socket`, `net.rs:375`); a TLS entry then
queues `close_notify` once and makes one `write_tls` attempt on the
non-blocking socket, through the writer every write of `tls.rs` goes
through (§15), its result ignored, and is dropped, closing the socket
(`tls.rs:194-199`). It never waits: a peer that does not read, or a full
send buffer, loses the alert. After a fatal alert `rustls` queues nothing
more, so a session that failed sends its alert alone. Close stays
idempotent: a second close finds nothing.

**No unwinding** (R13): `rustls` forbids unsafe code but is not panic-free
by contract, and a poll function must not unwind. Each step, the
configuration's build and the close run inside `catch_unwind`; a caught
panic removes the entry, closing its socket, and is `OTHER`, "TLS failed:
the TLS library panicked", the default hook still printing the panic.
`no_tls_intrinsic_can_panic` holds `tls.rs`'s production text to the six
needles `net.rs`'s guard holds its own to (`.borrow_mut()`, `.borrow()`,
`unwrap()`, `.expect(`, `panic!`, `format!`), and asserts that the
`extern` function is in that text.

**The collector:** no Nova pointer lives in `rustls`'s state. A write's
plaintext is copied into the session and a read's copied out into a fresh
`Bytes`; the write future keeps its `Bytes` in its scanned state; the
session lives in the `thread_local!` table, as every socket does (ADR
0009).

**Parks:** `task.rs`'s `stage_io_park` keeps its six production sites in
`net.rs`, `poll_read` and `poll_read_timeout` now staging the interest the
read step names, and `tls.rs` adds a seventh, in the handshake's poll
function (`crates/nova-runtime/src/task.rs:713-729`).

### 2. The handshake, `net_tls_handshake` (H18, H9)

`net_tls_handshake(fd: Int, host: String, ms: Int) -> Future<Int>`,
`STD_ONLY` and native only, the symbol `nova_rt_net_tls_handshake_future`
(`tls.rs:781`), MIR `(I64, Ptr, I64) -> Ptr`. Its state holds the
descriptor, the host's pointer in a scanned slot until the first poll has
read it, the deadline and the tag.

**The first poll** fixes the deadline, `ms` from now in nanoseconds since
the runtime's clock origin, as `sleep` keeps its own, not in the whole
milliseconds `read_timeout` keeps, which can give up about a millisecond
early (R8); `ms` below 0 is no deadline, and 0 gives up at the first park
(R25). The client always gives 1 or more, computed from a clock read
before the call, so the handshake's deadline is never earlier than the
exchange's. Then `start_tls`: the entry must be a `Stream`, a missing,
listening or already-TLS one being `OTHER`, "socket is not open" (R25);
the host as a `ServerName`, a DNS name, sent as SNI, or an IP address, for
which none is sent, a name `rustls` refuses being `INVALID_DATA`, "invalid
dns name"; the configuration for the socket's peer (§3, §4); and
`ClientConnection::new`, which queues the ClientHello. The entry becomes a
TLS one under the same descriptor.

**Each poll, the first included** (`handshake_steps`, `tls.rs:731`),
looping while it makes progress, at most eight reads of the socket a poll
as the read (§15): a flush, parking on write readiness; done, `OK` with no
payload, once the session is no longer handshaking, its last flight
flushed; else `read_tls`, parking on read readiness, the end of the stream
being `OTHER`, "the connection closed during the TLS handshake", and a
socket error the socket's own status and message; then
`process_new_packets`, whose error, after one attempt to send the queued
alert, is `INVALID_DATA` with `rustls`'s words alone, which the client
prefixes. **Every park carries the deadline** (`tls.rs:681`), so a socket
the poller cannot watch still ends at it; a park due once the deadline has
passed is `TIMED_OUT` instead, "the TLS handshake took longer than its
deadline", words the client replaces with its own.

**Statuses** (R4), with no new code, the numbering being a contract with
`std/io`: `OK`; `TIMED_OUT` at the deadline; `INVALID_DATA` for what TLS
refuses (the certificate, the protocol, an alert, a name), as `rustls`
itself wraps its errors; the socket's own status for what the socket
does; and `OTHER` for the end of the stream mid-handshake, a wrong kind, a
caught panic and a test-roots file that cannot be used. The message is
stashed for `fs_last_error_message`. On a failure the entry stays in the
table, a `Stream` or a TLS entry, for the client to close; after a caught
panic it is gone. The client awaits the handshake under no `timeout` of
its own, so it is never abandoned between steps.

### 3. The configuration and the roots (H17, H24, H25, H26)

**Built once per executor thread,** lazily, at its first handshake, in a
`thread_local!` `OnceCell` (`tls.rs:401-405`), as every runtime table is
per thread (ADR 0009), so the resumption cache is a thread's; a program
has one executor thread. `config_with` (`tls.rs:530-538`):
`ClientConfig::builder_with_provider` over
`rustls::crypto::ring::default_provider()`, never `builder()`, whose
process-wide provider panics when a build enables two (R14);
`with_protocol_versions(rustls::ALL_VERSIONS)`, TLS 1.3 and 1.2 with the
`ring` provider's three TLS 1.3 suites and six TLS 1.2 ECDHE suites (H25);
a `RootCertStore` of `webpki_roots::TLS_SERVER_ROOTS`, 112 anchors, built
in (`tls.rs:487`), with no system store and no revocation check (H17); no
client certificate; ALPN `http/1.1`, a server that names no protocol
being accepted (H26); `rustls`'s default resumption, in memory, up to 256
server names, and no early data (H24); SNI for a name, as `rustls` sends
it. In 0.23.45 `ring::default_provider` carries no deprecation, so
Clippy's and the MSRV job's `-D warnings` need no `allow`.

**Memory** (part 2): the bundled configuration 24,088 bytes, and the one
with the test CA 32,347; a session 2,450 bytes new and 7,003 to 8,045
after its handshake; 1,095 to 1,369 bytes kept for a server name once its
connection is gone (§11).

### 4. The test roots, `NOVA_TEST_TLS_ROOTS`, and the test certificates (H20, H21, H30)

**The variable** names a PEM file of certificates the HTTPS tests trust. A
handshake whose socket's **peer** is a loopback address (`127.0.0.0/8` or
`::1`: `IpAddr::is_loopback` of `peer_addr()`) uses a second
configuration, the first with the file's certificates added to its roots;
any other peer gets the first, whatever the variable says, so the variable
cannot make a remote server trusted (`config_for`, `tls.rs:445-451`). It
is the peer that is checked, not the host's spelling: `localhost` reaches
a loopback peer and is one (H30). It is read once a thread, when the first
handshake to a loopback peer builds that configuration; unset or empty,
loopback peers get the first. A file that cannot be used, because it
cannot be read, holds no certificate, or holds one its PEM parser or the
root store refuses, fails every handshake to a loopback peer on that
thread, `OTHER`, "NOVA_TEST_TLS_ROOTS: " and why: `cannot read <path>: `
and the system's message, `<path> holds no certificate`, or the parser's
words (`with_test_roots`, `tls.rs:493`). Other peers are unaffected. It
is **not promised**: "Other `NOVA_` environment variables, which serve
Nova's own tests and tools" are outside the promise
(`docs/stability.md:77-78`), and it is documented in `tls.rs`'s module doc
and here alone, not in `20-STDLIB.md` or the module's docs, which serve
programs (R12). The unit tests give it through a thread-local seam,
`set_test_roots_for_test`, not the process's environment, which the test
threads share.

**The certificates,** `tests/tls/`, made by `tests/tls/gen.sh` with
OpenSSL and committed with what it made; CI does not run it. ECDSA P-256
keys in PKCS#8, each certificate valid for 36,500 days from 2026-12-12, so
until 2126-11-18: `ca.pem`, and its leaf `server.pem` with
`server-key.pem`, for `DNS:localhost`, `IP:127.0.0.1` and `IP:::1`;
`wrong-name.pem` and its key, the CA's leaf for `example.test` alone;
`other-ca.pem`, and `untrusted.pem` with its key, a second CA's leaf; and
`expired.pem` with its key, valid from 2020-01-01 to 2021-01-01. The CAs'
own keys are thrown away, so a new leaf means running the script again.
The keys are public by design, for these tests alone, as `gen.sh`'s
header says. `.gitattributes` gains `*.pem text eol=lf`
(`.gitattributes:6`), so the files are the same bytes on every system.

### 5. The client (H7, H8, H9, H22, H23)

**The handshake in `hop_to`** (`std/http/lib.nova:2826-2848`), for an
`https` URL, once the connect has given a `TcpStream`: what is left of the
deadline, `Timeout` when nothing is; `net_tls_handshake(conn.fd, u.host,
left).await`, straight-line from the await to the slot read, as the
connect's is; on a status other than 0 the message read and the connection
closed, status 6 being `Timeout`, `the request took longer than <ms> ms`,
once the exchange's deadline has passed on its clock, as the connect's
guard reads it (§15), and any other `Tls`, `TLS with <host>:<port> failed:
` and the runtime's message. `<host>:<port>` is the connect's `addr`, an
IPv6 host in brackets (`:2808`), so no message holds more of the URL than
its host and port (R6); `u.host`, lower-cased and without brackets, is the
name the certificate is checked against. Then `exchanged` as before: the
write and the reads go through the same `TcpStream`, whose descriptor now
names a TLS entry, under the same deadline (H9), and `conn.close()` sends
`close_notify` (H27).

**`exchange`** loses its refusal of `https`, and `no_tls()` goes. The port
of `https` stays 443, and `host` leaves `:443` out, as since 6.5a
(`:2884`, `:3347`).

**Redirects** (H8, H22; R7, R24): `redirect_url`'s refusal of an `https`
location becomes the refusal of a downgrade: from `https` to `http`,
`Tls`, "a redirect from https to http is refused", before anything is
connected (`:3441-3443`). From `http` to `https`, and from `https` to
`https`, a redirect is followed. `redirected` is unchanged: `http` to
`https` is another origin by its scheme, so the request's own
`authorization`, `cookie` and `host` are dropped for it, as for another
host. `TooManyRedirects` is still decided before the location is read.

**`close_notify` and the end of a body** (H23; R5): the runtime reports an
end without `close_notify` as an `IoError` of kind `InvalidData`, "the
connection closed without TLS close_notify", and the end after it as an
empty read, so std tells them apart with no new status, and `read_within`
maps the first to `Transport` with those words, unchanged. So a body read
to the close (`body_to_close`) without `close_notify` is `Transport`, a
cut being otherwise invisible, and with it is the body as read; a
`content-length` or chunked body is read to its last byte and never past
it, so an end after a whole body is never seen and the body is accepted;
and an end before a body or a head is whole is `Transport`, with the
runtime's words when no `close_notify` came and 6.5a's "connection closed
mid-head" or "mid-body" when one did.

**What each failure is** (H22):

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
| a lookup or a connect that fails | `Resolve`, `Connect` | as in 6.5a |

`rustls`'s `Display` is fixed for a pinned version but not across
versions, and some of it changes from run to run: an expired
certificate's words carry the time of the check, `CaUsedAsEndEntity`
shows as `Other(OtherError(CaUsedAsEndEntity))`, and its end-of-stream
words carry a URL. So the goldens pin only words that are stable at
0.23.45, and the runtime's own words replace the two of `rustls`'s that
are about the socket rather than TLS: the end of the stream in a
handshake and in a read.

**No new kind and no new API** (H7): `Tls`, there since 6.5a, gains its
producers, and "https is not supported yet", the only `Tls` 6.5a gave,
goes; `Transport` gains two messages. `stability__std_http.snap` and every
other stability snapshot are unchanged. The module's docs say what changed
(§9).

### 6. The link (H19, H29)

- **S0's `link_cc`** (`crates/nova-driver/src/link.rs:206-221`) gives `cc`
  one argument more, after `-lm` (R18): `-Wl,-dead_strip` when
  `cfg!(target_os = "macos")`, else `-Wl,--gc-sections`, Linux being the
  one other Unix S0 links for, so the line is `cc -o OUT OBJ RUNTIME
  -lpthread -ldl -lm -Wl,--gc-sections`.
- **S0's `link_msvc`** is unchanged but for a doc comment
  (`link.rs:166-168`): `link.exe` applies `/OPT:REF` by default when
  `/DEBUG` is not given, and the driver gives none, so a Windows program
  leaves out unreferenced functions already (general knowledge, for
  Windows' `gate.sh` line to show, §14).
- **N's `compile_and_link`** (`selfhost/src/driver.nova:533-546`) gives
  `cc` the same line, as the plan's decision 11 requires of a ported part.
  N has no `cfg`, so `dead_code_flag` (`:553-559`) runs `uname -s` once a
  build, through `std/process`'s `run`: `-Wl,-dead_strip` when it prints
  `Darwin`, and `-Wl,--gc-sections` otherwise, a `uname` that fails or
  cannot run included (H29). On Windows N still refuses before it links.
- **Why it is safe** (the spec's §3.6): what a program needs of the
  runtime is referenced by name from its object, and the poll functions,
  the collector and the executor from those; the JIT's table, `symbols()`,
  refers to every runtime function, but no linked program calls it;
  nothing is looked up by name in a linked program; no runtime source uses
  `#[used]`, `link_section` or a constructor section; `.init_array`,
  exception tables and referenced thread-local sections are kept by rule;
  and Cranelift's object, like `clang -O2 -c` without
  `-ffunction-sections`, puts a program's own functions in one text
  section, kept whole. Rust links its own executables so: part 1 found
  `-Wl,--gc-sections` in `rustc --print link-args` for a Rust executable,
  with Rust 1.97 on Linux.
- **The tests:** `programs_are_linked_without_dead_code`
  (`crates/nova-cli/tests/run_tests.rs:2028`), Unix only: `CC` set to a
  `cc` that records its arguments, as `selfhost.rs`'s `CC_ARGS` does;
  hello world built; its arguments end with `-lpthread`, `-ldl`, `-lm` and
  the flag; and the program runs. N's line is held by
  `n_build_answers_as_s0_does_with_clang`'s `cc` command-line probe and by
  `s1_builds_the_golden_suite`, which hold N's binaries equal to S0's, on
  Linux.
- **`gate.sh`** prints the size of the program `nova build` wrote
  (`.github/scripts/gate.sh:81-89`; R19), so each system's Installed nova,
  Packaged nova and Release smoke-test logs keep it.

The flag touches neither `nova` itself, which `rustc` links, nor WASM,
which has no native link. Every program's figures are §11's.

### 7. The builtin in both compilers, and the differential

`NetTlsHandshake` is listed, in the runtime's commit, everywhere one
builtin is (ADR 0067 §7), placed after `NetConnectTimeout` and appended to
`STD_ONLY`, which goes from 102 to 103 in both compilers, since the
differential's harvested cases follow its order:
- **S0:** the `Builtin` variant and its doc
  (`crates/nova-resolver/src/lib.rs:740-759`), its name (`:1211`),
  `STD_ONLY` (`:1297`, `:1403`) and the roster
  `the_net_builtins_are_std_only` (`:5118`); the type checker's hint
  match, `builtin_signature`, `(Int, String, Int) -> Future<Int>`, and its
  call-site test (`crates/nova-typeck/src/check.rs:4706`, `:9273`,
  `:17638`); the MIR's `RtFunc`, its symbol, its signature and its WASM
  status `Unavailable` (`crates/nova-mir/src/lib.rs:487`, `:691`, `:897`,
  `:1103`), and its lowering (`crates/nova-mir/src/lower.rs:774`); the
  JIT's table (`crates/nova-runtime/src/lib.rs:1217`), held by
  `every_rt_func_symbol_is_registered_with_the_jit`; and `mod tls;` with
  its doc (`lib.rs:121`).
- **N's seven tables:** `builtins.nova`'s `BUILTIN_VARIANTS`,
  `BUILTIN_NAMES` and `STD_ONLY` (`selfhost/src/builtins.nova:89`, `:214`,
  `:378`), its comment's count of S0's variants 120 to 121;
  `typeck_call.nova`'s signature (`selfhost/src/typeck_call.nova:766`);
  `lower_call.nova`'s `BUILTIN_LOWERING` (`selfhost/src/lower_call.nova:107`);
  and `mir.nova`'s `RT_FUNC_VARIANTS` and `RT_FUNC_SIGNATURES`
  (`selfhost/src/mir.nova:149`, `:272`). N's pinned count of
  `RT_FUNC_VARIANTS` goes from 113 to 114
  (`selfhost/src/mir_tests.nova:63`).
- **The harvest:**
  `check/check__no_std_only_builtin_is_callable_from_user_code_103.nova`,
  `fn main() { net_tls_handshake() }`, and line 104 of the reserved-word
  case, `fn net_tls_handshake(a: Int, b: Int) -> Int { a + b }`.
- **`LL_UNREACHABLE`** (`crates/nova-cli/tests/selfhost.rs:6199`) went from
  7 to 8 in the runtime's commit, "no std code calls it before the
  client's HTTPS", and back to 7 in the client's, `hop_to`'s call being in
  every client golden's `.ll`.
- **WASM:** the `RtFunc` is `Unavailable`, and `get` there stays E0092.

std's new bodies are checked by both compilers and compared. The two new
goldens join the corpus of the token, AST, HIR, MIR and `.ll`
differentials, and both walks leave them out, as
`RELEASE_GOLDEN_EXCLUDED` says, "its test serves the TLS ports it
connects to" (`crates/nova-cli/tests/golden/shared.rs:29-36`), and as
WASM's `LEFT_OUT` does, "std/fs, std/http, std/net, std/process". N needed
no change for the client but its tables and its driver's flag.

### 8. The dependencies, the lock and the licences (H3, H16, H28, H31)

**`crates/nova-runtime/Cargo.toml`** (`:46-58`), after `ring`, with a
comment naming the spec and this ADR and why each is pinned (R2):

```toml
rustls = { version = "=0.23.45", default-features = false, features = ["ring", "std", "tls12"] }
webpki-roots = "=1.0.12"
```

`rustls` 0.23.45 is the lock's, for `ureq`, and its `ring` provider
carries no deprecation, which 0.23.48 adds ("no support for post-quantum
algorithms") and which the MSRV job's and Clippy's `-D warnings` would
refuse; its words, which the client's messages carry, change between
versions. `default-features = false` keeps out `aws-lc-rs`,
`prefer-post-quantum` and `logging`. `webpki-roots` 1.0.12 is H16's: one
`webpki-roots` serves both its dependents, so `ureq`'s moves too, and
`nova`'s own index and downloads trust the same 112 roots (§10).

**`crates/nova-cli/Cargo.toml`'s dev-dependencies** (`:86-93`), for the
harness's TLS servers: the same `rustls` line. Default features would not
resolve offline, and online would bring `aws-lc-rs`, a C and CMake build,
and by feature unification give `rustls` two providers in a test build,
so that `builder()` would panic; the runtime's `builder_with_provider`
cannot be broken by a stray feature, and this line keeps it out.

**`Cargo.lock`:** three dependency-list lines, `"rustls"` and
`"webpki-roots"` in `nova-runtime`'s list and `"rustls"` in `nova-cli`'s,
and `webpki-roots` from 1.0.9 to 1.0.12, its checksum
`7265c9301c16a8711c992c2d8da90ee77ef54b1ed51482d6dfeb00dc756b1297`; no
package added, 255 still; `rustls`, `rustls-pki-types` 1.15.1,
`rustls-webpki` 0.103.15, `ring` 0.17.14, `zeroize` 1.8.2 and every other
version unchanged; `version = 3`. The prototype moved it offline, by
`cargo update -p webpki-roots --precise 1.0.12` after the runtime's lines
and by a resolve after the dev-dependency's, and checked each diff line
by line.

**Rust 1.78:** `rustls` 0.23.45 and `webpki-roots` 1.0.12 declare 1.71;
`tls.rs` uses `std::cell::OnceCell` (1.70), not `LazyLock` (1.80);
`zeroize` stays at 1.8.2, 1.9 needing 1.85, and `.cargo/config.toml`'s
`incompatible-rust-versions = "fallback"` keeps a later update there. The
MSRV job's command, 1.78's `cargo check --locked --workspace` under `-D
warnings`, was clean at part 3's tip.

**The nested runtime build** (`crates/nova-cli/build.rs`) now compiles
`rustls` and `webpki-roots` into the runtime it embeds, its time in §11;
the package gate's comparison of each packaged lock with the workspace's
holds, the pins being the lock's versions.

**The dev profile** (H31; the workspace's `Cargo.toml:153-172`): three
tables, `[profile.dev.package.rustls]`,
`[profile.dev.package.rustls-webpki]` and
`[profile.dev.package.webpki-roots]`, each `debug = false`. The link's
flag drops the TLS code a program does not reach but keeps the debug
sections of the archive members it pulls in, so with the debug runtime,
which `cargo test` and the Selfhost job link, hello world grew from
10,179,992 bytes to 19,416,848 and S1 from 12,005,848 to 21,275,608;
without these crates' debug info they are 10,970,944 and 12,825,360
(§11). Cargo reads these tables only where this workspace is the root,
`cargo test` and CI, so an installed `nova`, whose runtime is built in
release, and the packaged crates are untouched; `nova-runtime` keeps its
own debug info, so a backtrace still names the runtime's frames with file
and line.

**Licences** (H28): `rustls` is `Apache-2.0 OR ISC OR MIT`;
`rustls-webpki` and `untrusted` `ISC`; `rustls-pki-types`, `zeroize` and
`once_cell` `MIT OR Apache-2.0`; `subtle` `BSD-3-Clause`; `ring`
`Apache-2.0 AND ISC`: each already in `nova`. `webpki-roots` is
`CDLA-Permissive-2.0`, whose §2.1 lets the data be shared "so long as the
Data Recipient makes available the text of this agreement with the shared
Data". `nova` has carried that data since 3.3b, through `ureq`, and from
6.5b every program that uses the client carries it too. So the
agreement's text ships now: `LICENSE-CDLA-PERMISSIVE-2.0` at the
repository's root, the crate's `LICENSE` byte for byte, copied into the
release archive by `release.yml`'s pack step
(`.github/workflows/release.yml:104-108`) and by `install_scripts.rs`'s
`pack`, the tests' copy of that step
(`crates/nova-cli/tests/install_scripts.rs:147-166`).

### 9. The docs

- **`nova-spec/20-STDLIB.md`:** §6 has a dated amendment after
  2026-12-10's, before the section's code block, which stays, and §1 a
  dated note. 6.5a's "An `https` URL is refused", its `Tls` row and its
  "**Not yet.** HTTPS waits for 6.5b" stay as written, true until it. No
  code block, no signature having changed: bullets on HTTPS, the end of a
  body, redirects, the errors' table, and what is not yet built.
- **Every claim of that amendment is held by a golden line, a unit test
  or a run test, or named here** (the spec's §3.9 item 7). Held:
  `https` URLs sent by `get`, `post` and `send`, TLS 1.3 and 1.2, ALPN,
  SNI for a name and none for an address, `host`, every framing with
  `close_notify`, a `content-length` body accepted without it, a body
  read to the close refused without it, 1 MiB in many records, and the
  three redirects (`http_client_https`); the certificate refused for its
  issuer and for its name, a plain-text server, an end after the
  ClientHello and the deadline as `Timeout` (`http_client_https_failures`);
  the bundled roots not trusting the test CA
  (`https_without_the_test_roots_is_unknown_issuer`); resumption, the
  close's `close_notify` and its never waiting, and the runtime's words
  (`tls.rs`'s unit tests); `STD_ONLY` (`the_net_builtins_are_std_only`);
  no signature changed (the stability snapshots); native only
  (`get_on_wasm_is_e0092`). **Held in part:** "Mozilla's root
  certificates, from `webpki-roots` 1.0.12" (that they do not trust the
  test CA is held, that they are Mozilla's 112 is the crate's); the
  CDLA text in the release archive (`install_scripts.rs`'s `pack` copies
  the file, and `release.yml`'s step runs in the Release workflow alone);
  "the same framing, redirects and limits" over TLS (framing and
  redirects held, the limits through the same `exchanged` unheld over
  TLS); a chunked body accepted without `close_notify` (the
  `content-length` one is held); an end before a body is whole (held at
  the runtime by `the_end_alone_is_invalid_data_in_the_runtimes_words`,
  not through the client, and after `close_notify` by 6.5a's goldens over
  plain HTTP alone); `cookie` and `host` dropped from `http` to `https`
  (`authorization` is held, the rest by the same `redirected` rule, held
  for another host by 6.5a's goldens); "invalid dns name" (held at the
  runtime by `a_host_is_a_name_or_an_address_and_a_bad_one_is_invalid_dns_name`;
  such a host reaches its lookup first through the client); `<host>:<port>`
  with an IPv6 host in brackets (IPv4 held; no IPv6 here); the socket's
  own failure during the handshake (a reset held, by
  `a_built_program_outlives_a_reset_in_the_handshake`, since the review's
  fixes; a socket's own timeout, which they made `Tls`, by none: §15);
  and the list of what is not built. **Held by none, true of the code:**
  "443 for `https`", no test being able to listen on 443 (R22); each
  program carrying the roots of the `nova` that built it; no system
  store, no revocation check and no client certificate (the
  configuration's code); a TLS failure after the handshake,
  `TLS failed: ` and `rustls`'s words, on a read or a write;
  and the pinned version's words carrying the time of the check (the
  expired leaf's unit test checks the start of its message alone).
- **`std/http`'s module docs** (part 3; the spec's §3.4): the module doc,
  the client sending over HTTP and HTTPS, TLS 1.3 or 1.2, the
  certificate checked against Mozilla's roots carried from the `nova`
  that built the program; `Tls`'s doc; `HttpError.message`'s, with
  `TLS with <host>:<port> failed: `, `a redirect from https to http is
  refused` and `the connection closed without TLS close_notify`;
  `ClientRequest`'s, "the port is 80 for `http` and 443 for `https`";
  `send`'s errors; the client's header comment, the handshake among the
  waits under the deadline; and `redirect_url`'s comment. No new doc test
  (R22). Their claims are the amendment's; unheld among them: 443, the
  roots being Mozilla's and carried from the `nova` that built the
  program, and a `content-length` or chunked body cut short without
  `close_notify`.
- **`nova-spec/14-CODEGEN.md`:** §11 has a dated amendment after
  2026-11-20's: S0's and N's flag, MSVC's `/OPT:REF` default, and N
  knowing macOS by `uname -s`. Held: S0's flag on Linux
  (`programs_are_linked_without_dead_code`) and N's line equal to S0's on
  Linux (the `cc` probe and `s1_builds_the_golden_suite`). Held by none:
  `-Wl,-dead_strip` on macOS until CI runs it there (§14); N's `Darwin`
  path, which part 1 checked by hand with a `uname` that printed `Darwin`
  (GNU `ld` then refused the flag, as it should off macOS), with one that
  exited 1 and with one that could not run; and `/OPT:REF`, general
  knowledge, for Windows' `gate.sh` line to show.
- **The runtime's own docs,** checked against the code after the trait
  object and H31: `net.rs`'s module doc (a third kind of entry, the trait
  object), `Sock`'s, `try_read`'s and `try_write`'s; `stage_io_park`'s
  count of production sites (six in `net.rs` and a seventh in `tls.rs`,
  true); `tls.rs`'s module doc (the steps, the invariants, the
  configuration, the test roots and why they are loopback-only and
  unpromised); and `lib.rs`'s module list. The docs' commit corrected
  four passages, in doc comments alone, changing no code: `net.rs`'s
  module doc still called the listener "the table's other kind of entry",
  and said that every accessor names its kind, which `with_entry`, taking
  any entry for the read and the write, does not; `Sock`'s first line
  still read "either a connected stream or a listening socket", with "both
  kinds" and a two-kind list of accessors below it; and `tls.rs`'s module
  doc said every handshake park carries the deadline, which none does for
  an `ms` below 0.
- **`docs/stability.md`:** no change, and no stability snapshot changes.
  **The READMEs:** no change; none names the client, TLS or the link.
- **The CHANGELOG:** `[Unreleased]`'s Added and Changed, each line ending
  "(6.5b, ADR 0068)".

### 10. Departures

From the spec's §3.10, each as the spec records it:
1. **`webpki-roots` 1.0.12, not 1.0.9** (H16), against H3's gloss in
   6.5a's spec and the plan's decision 12 (`docs/phase-6-plan.md:372`):
   112 roots, nine fewer (Buypass Class 2 and Class 3 Root CA, Certigna
   Root CA, DigiCert Trusted Root G4, QuoVadis Root CA 1 G3 and 3 G3,
   emSign ECC Root CA C3 and G3, and emSign Root CA C1; none added).
   `ureq`'s moves too, so `nova`'s own index and downloads trust the same
   112. ADR 0062's decision 12 has a dated note.
2. **N's driver changes too** (H19's gloss names "the driver's link"): N
   ports S0's link, so its line gains the flag in this pull request, and
   N learns macOS from `uname`. ADR 0059 and `14-CODEGEN.md` §11 have
   notes.
3. **The test roots follow the peer, not the host's spelling** (H20's
   analogy with `NOVA_GITHUB_API`, which checks a URL's literal
   `127.0.0.1` or `[::1]`): any loopback peer, `localhost` included.
4. **More than a CA and a leaf** (H21): the failure goldens need a leaf
   with another name and a leaf of a second CA, and one unit test an
   expired leaf, each with its key.
5. **The deadline in a handshake is `Timeout`, not `Tls`** (H22's "every
   handshake ... failure `Tls`"), as H8's one deadline gives `Timeout`
   for every wait; a socket's failure or end during the handshake is
   `Tls`, a socket's own timeout before the deadline among them since the
   review's third fix (§15).
6. **`Transport`'s words for a TLS connection that ends early without
   `close_notify`** are the runtime's, not 6.5a's "connection closed
   mid-head" or "mid-body", which stay for an end after `close_notify`
   and for plain HTTP.
7. **`https` lines leave two 6.5a goldens:** `http_client_api`'s
   `https://127.0.0.1/`, which would now connect to port 443, and its
   `HTTPS://127.0.0.1:PORT/`, which would speak TLS to a plain server;
   and `http_client_redirects`' `/r/https`, which would follow to one.
   They go, and the new goldens hold `HTTPS://`, the redirect to `https`
   and a plain server answering TLS. ADR 0067's mutant "`https` refused
   as `InvalidUrl`" has nothing left to catch; ADR 0067 has a dated note.
8. **The write future gains a slot, and `ReadStep` an interest:** inside
   the runtime; the builtins' signatures stay, so H18's "reads, writes and
   close unchanged for std" holds.
9. **Size:** the spec estimated 2,000 to 3,000 lines with their tests.
   This plan's Tasks 1 to 3, the code, its tests, the certificates and
   the manifests, add 3,630 lines and remove 173: `tls.rs` 1,847 (732 of
   production and 1,115 of unit tests, against the spec's 500 to 800 and
   700 to 1,000), `run_tests.rs` 562, the two goldens and their outputs
   344, `net.rs` 298, `gen.sh` and the certificates 197, `std/http` 78,
   and the CDLA text 61.

**From the prototype,** where the spec proved wrong or was silent, each
for the spec's dated amendment at plan time:
1. **The TLS steps behind a trait object made by the handshake alone,**
   within H18: `Sock::Tls(Box<dyn TlsSession>)`, boxed in `start_tls`
   alone, in place of the spec's `Sock::Tls(Box<TlsSock>)` with `try_read`
   and `try_write` calling the steps by name. Part 2 built the spec's
   enum and found that every program that reads, writes or closes a socket
   then linked `rustls`'s record layer, which the flag cannot drop while a
   plain path names it: `http_client_api`, with no HTTPS in std yet, grew
   from 6,712,272 bytes to 7,028,944 (+316,672; stripped +237,568), 376 of
   `rustls`'s symbols in it. Behind the trait object only the handshake
   names the steps: 6,727,152 bytes (stripped 734,280, against the flag's
   726,088), 6 of `rustls`'s symbols left; hello world within 112 bytes.
   The session stays in the socket table, and there is still one builtin.
   This was decided in the prototype after part 2's figures, and is
   recorded here for the user.
2. **`handshake_step` on the trait:** the handshake's later polls reach
   the session through the table as a trait object (`with_tls`,
   `net.rs:277`), so the trait carries the handshake's steps too, beside
   the read, the write and the close (`tls.rs:153-171`); a test-only
   `conn_for_test` looks inside the session.
3. **The dev-profile tables** (H31) in the workspace's `Cargo.toml`, which
   the spec's §3.8 left alone: part 2 found the debug runtime's programs
   nearly doubled by `rustls`'s debug info, part 4a measured four variants
   (§11), and the user took the three crates without debug info.
4. **`install_scripts.rs`'s `pack` copies the CDLA text** as
   `release.yml`'s step does; the spec's cut named the step alone.
5. **The harness's four servers and one ports file:** `TLS_SERVERS`
   (`crates/nova-cli/tests/run_tests.rs:10425-10430`), the trusted server,
   one speaking TLS 1.2 alone, one with the second CA's leaf and one with
   the `example.test` leaf, all four started for each golden by
   `https_golden` (`:10713`), their ports written in that order to one
   file, `nova_<name>_ports.txt`, from which each golden reads the two it
   uses. `https_golden` returns what the servers saw, and the tests assert
   it: every connection served for `http_client_https`, and for
   `http_client_https_failures` the client's alerts, `UnknownCA` and
   `BadCertificate`, once a run. The servers shut their write side and
   read to the end before they close, since a socket closed with bytes
   unread resets its connection, which cut the client's reading short in
   part 2; the failures golden's own servers hold a connection 15 s at
   most. `https_golden` prints each run's time on standard error, to keep
   or drop at plan time.
6. **The goldens' lines beyond the spec's list,** in `http_client_https`:
   `put`, a `PUT` with `authorization` and a body through `ClientRequest`;
   `by its length`, a `content-length` body of its own beside the echo's;
   and the echo's `auth` field, which shows `authorization` dropped from
   `http` to `https` and kept on the TLS server's redirect to itself.
7. **`https_with_a_bad_test_roots_file_is_tls` checks only the start of
   the missing file's message,** up to `cannot read <path>: `, the
   system's words after it differing by system; the file with no
   certificate is checked whole.
8. **`ms` 0 gives up at the first park,** where the spec said "at once";
   the client never gives 0.
9. **`stage_io_park` has seven production sites, not eight:** the
   handshake's poll function stages whichever interest its step names, at
   one site, and the TLS read's write park goes through `poll_read`'s and
   `poll_read_timeout`'s own sites.
10. **The unit tests' servers send no TLS 1.3 tickets where the client
    writes a large body or closes:** a ticket the client has not read
    makes its close a reset, which cut the server's reading short. And
    the handshake's park test has its server wait 50 ms, a loopback server
    having once answered within the first poll, leaving no park to
    inspect.

### 11. The figures

Measured in the prototype on one Linux machine (x86_64, 4 cores, Rust
1.97.0, `gcc` 13.3 as `cc`, `clang-18` 18.1.3, Node v22, no `wasm-opt`,
no IPv6), on 2026-12-11 and 2026-12-12. Parts 4a and 4b each measured the
base and the tip in one session, so compare figures within a session; the
machine ran slower in part 4a's session than in part 3's.

**The check cost, before and after** (H11), from part 4a: the base,
`1a332917`, checked out beside the tip of parts 1 to 3, each figure
measured in turn in one session, as ADR 0067 §11 measured 6.5a's:

| Figure | Base | Tip | Change |
|---|---|---|---|
| S0's `nova check` of hello world, debug, median of 21 interleaved runs, two sets | 0.165 / 0.163 s | 0.164 / 0.164 s | -1% / +1%, within the spread |
| the same, release | 0.055 / 0.054 s | 0.055 / 0.055 s | 0% / +2% |
| N's check of hello world, median of 15 interleaved, two sets | 0.908 / 0.929 s | 0.928 / 0.940 s | +2.2% / +1.2% |
| native std's code (lines neither blank nor `//`) | 7,235 | 7,249 | +14; `std/http` 1,533 to 1,547, of 3,524 to 3,555 lines |
| `cargo test --workspace`, CI's three parts | 2,948 passed, 1 failed, 9 ignored; 475.9 s | 2,976, 1, 9; 499.6 s | +28 tests, +5.0%; the failure the IPv6 test, no IPv6 here |
| `selfhost.rs`, four runs each, interleaved | 228.98, 232.73, 236.54, 234.20 s | 237.84, 236.31, 244.67, 240.93 s | medians 233.5 to 239.4 s, **+2.5%**; the pairs +1.5% to +3.9% (§13) |

**The playground** (H33), from part 4b, after the `wasm32-unknown-unknown`
target was installed, the base's tree beside the tip's, the page built by
its `build.mjs` without `wasm-opt`: `nova_playground.wasm` 732,855 bytes
gzipped (2,368,379 raw) at the base and 733,405 (2,370,437) at the tip,
+550 bytes, `std/http`'s text parsed for E0092's names; hello world's
first compile, the median of ten fresh processes run in turn, 114.1 ms
and 114.05 ms; the median of ten medians of five, 70.75 ms and 71.15 ms.
The playground's graph reaches neither `ring` nor the runtime (the
research's `cargo tree`).

**`nova-bench-http`** (H32), from part 4b, by
`docs/benchmarks/README.md`'s procedure (a release `nova`, the Cranelift
backend, 200 connections, 30 s after a 5 s warm-up, loopback, the
generator's `--self-test` ceiling first, 321,315 requests a second),
against its server, which reads and writes through `std/http`'s
`read_request` and `write_response` over `std/net`, the base's beside the
tip's, a fresh server each round, four rounds:
the base 50,154, 51,261, 49,037 and 50,211 requests a second, median
50,182.8; the tip 50,601, 51,461, 50,901 and 51,184, median 51,042.7:
**+1.7%**, each round +0.4% to +3.8%, errors 0 in every run. The servers
were 8,300,200 and 6,444,368 bytes. So the third kind of entry costs a
plain server's reads and writes nothing measurable.

**What every program links,** from part 4a: each tree's release `nova`,
built with its runtime embedded, building `--release` with `clang-18`, as
an installed `nova` links a program:

| Program | Base | Tip | Change |
|---|---|---|---|
| hello world | 8,270,848 B; stripped 1,918,344; `.text` 1,267,183 | 6,245,280; 365,408; 258,930 | **-2,025,568 (-24.5%)**; stripped -81% |
| hello world, the tip's driver and the base's runtime | | 6,243,136; 365,408 | TLS in the runtime adds 2,144 bytes to it, none stripped |
| `http_client_api` | 8,406,144; stripped 2,041,224 | 8,524,960; 2,225,240 | +118,816 (+1.4%); stripped +9.0%: `rustls` 985 symbols and 456,038 bytes, `rustls-webpki` 61,122, `rustls-pki-types` 33,538 added; 831 of `std`'s symbols and 279 of `ring`'s dropped, among others |
| the release `nova` | 28,473,656 | 29,734,096 | +1,260,440 |
| its gzipped runtime payload | 7,571,215 | 8,642,534 | +1,071,319 |
| the nested release runtime build, three rounds | 2.88, 2.89, 2.21 s | 3.84, 4.11, 4.22 s | best of three 2.21 to 3.84 s |

With the tip's driver and the base's runtime `http_client_api` does not
link, `std/http` calling `nova_rt_net_tls_handshake_future`.

**The link, step by step** (parts 1 to 3), each part's tree building with
`nova build` and the release runtime from its own nested build, sizes in
bytes, whole and stripped:

| Step | hello world | `http_client_api` |
|---|---|---|
| the base (part 1) | 8,270,872; 1,918,344 | 8,431,712; 2,057,608 |
| the flag (part 1) | 6,243,152; 365,408 | 6,712,272; 726,088 |
| TLS in the runtime, the steps named (part 2) | 6,245,184; 365,408 | 7,028,944; 963,656 |
| the steps behind the trait object (part 3) | 6,245,296; 365,408 | 6,727,152; 734,280 |
| the client over HTTPS (part 3) | 6,245,296; 365,408 | 8,546,432; 2,237,528 |

The two HTTPS goldens built so are 8,455,472 and 8,421,488 bytes. Hello
world's link, best of five, with the release runtime and the debug one:
117 and 207 ms at the base, 104 and 177 ms with the flag (part 1); 139
and 377 ms with TLS in the runtime (part 2); with the debug runtime 357 ms
as parts 2 and 3 left it and 259 ms with H31's tables (part 4a), 272 ms
in part 4b's session. `http_client_api`'s: 124 and 214 ms at the base,
110 and 194 ms with the flag. `gate.sh`'s program, with an embedded
release runtime, was 8,270,904 bytes at the base and 6,243,192 with the
flag (part 1).

**The debug runtime** (the runtime `cargo test` and the Selfhost job
link), from part 4a: hello world's `.debug_*` sections grew from 9.5 MB
to 18.7 MB with TLS, `rustls` 2.91 MB of `.debug_info`, `rustls-webpki`
0.43 MB, `nova_runtime` 0.29 MB more, `rustls-pki-types` 0.11 MB, and
`.debug_str` 3.6 MB more; `ring`'s did not change, so no variant took
`ring`. The variants, each on the tip, restored after:

| Variant | hello world, debug runtime | S1 == S2 == S3 | hello's link, best of five |
|---|---|---|---|
| parts 2 and 3, all debug info | 19,416,848 | 21,275,608 | 357 ms |
| `rustls` `debug = false` | 12,168,968 | 14,023,632 | 272 ms |
| **the three crates `debug = false`** (H31) | **10,970,944** | **12,825,360** | **259 ms** |
| `rustls` `debug = "line-tables-only"` | 13,796,344 | 15,646,696 | 291 ms |
| the three `line-tables-only` | 12,905,512 | 14,760,176 | 281 ms |

In every variant a backtrace named the runtime's own frames with file and
line. For comparison: 13,728,992 bytes for hello world at the base, and
10,179,992 with the flag alone (part 1). Part 4b checked H31's tables
committed: the build recompiled nothing and warned of nothing, hello
world 10,970,944 bytes, and a test's backtrace still named the runtime's
frames with file and line.

**The bootstrap and N's `.ll`,** with the debug runtime, from the clang
command: S1 == S2 == S3 at 14,887,040 bytes at the base and 12,005,848
with the flag (part 1), N's `.ll` 13,035,726 to 13,041,229 (+5,503, N's
flag and `uname`); 21,408,152 with TLS (part 2), N's `.ll` 13,046,383
(+5,154, N's seven entries and S0's new `declare`, which every `.ll`
carries); 21,275,608 behind the trait object (part 3); in part 4a's
session 14,887,112 at the base and 21,275,608 at the tip, in 60.96 and
60.93 s; and with H31's tables **12,825,360**, N's `.ll` unchanged at
13,046,383, in 85.09 s (part 4b).

**The handshake on loopback** (part 2, `rustls` 0.23.45 on both sides,
300 handshakes each, a test-only measuring module, since removed):

| Handshake | Median | p10 to p90 | Parks |
|---|---|---|---|
| TLS 1.3, full, by address | 1,228 µs | 1,165 to 1,380 µs | 1 |
| TLS 1.3, resumed, by name | 1,342 µs | 1,261 to 2,001 µs | 1 |
| TLS 1.2, full, by address | 1,303 µs | 1,226 to 1,523 µs | 2 |
| TLS 1.2, resumed, by name | 456 µs | 415 to 508 µs | 1 |

A resumed TLS 1.3 handshake took no less time here than a full one; a
resumed TLS 1.2 one took about a third of a full one's.

**The words on 0.23.45** (part 2), each failure's text as the runtime
reports it: `invalid peer certificate: UnknownIssuer`; `invalid peer
certificate: certificate not valid for name "localhost"; certificate is
only valid for DnsName("example.test")`; for an IP address the
certificate does not name, `... certificate is only valid for
DnsName("localhost"), IpAddress(127.0.0.1) or IpAddress(0::1)`; an expired
leaf, `invalid peer certificate: certificate expired: verification time
...`, the time of the check in it; one not yet valid, `certificate not
valid yet: ...`, likewise; a CA as the leaf, `invalid peer certificate:
Other(OtherError(CaUsedAsEndEntity))`; a leaf for client authentication
alone, `invalid peer certificate: certificate does not allow extended key
usage for server authentication, allows client authentication`; a plain
HTTP server, `received corrupt message of type InvalidContentType`; an end
after the ClientHello, the runtime's `the connection closed during the TLS
handshake`; and an end after a body without `close_notify`, the runtime's
`the connection closed without TLS close_notify`. Each handshake failure
took 0 or 1 ms and at most one park. The goldens' and unit tests' words
are the spec's, which the research read on 0.23.48: none differs.

**The goldens** (part 3, three runs each; `nova run` / `nova build` /
the binary / `nova run` under GC stress / `nova build --release` / its
binary): `http_client_https` 0.70 to 0.76 / 0.96 to 1.05 / 0.12 to 0.13 /
2.73 to 2.83 / 1.14 to 1.33 / 0.13 s; `http_client_https_failures` 0.80
to 0.83 / 0.83 to 0.88 / 0.33 / 0.84 to 0.86 / 0.95 to 1.08 / 0.33 s,
its silent server's 300 ms deadline among them. Neither nears 20 s under
GC stress, so both keep it.

**The suites:** `cargo test --workspace` with the debug runtime, 2,948
passed, 1 failed and 9 ignored at the base in 399.9 s, and 2,949, 1, 9
with the flag in 379.0 s (part 1, one run each); 2,972 with the runtime's
TLS (part 2); 2,976 with the client (part 3). The release walk "164
passed, 9 excluded" at the base and "164 passed, 11 excluded" from part 3
on. `selfhost.rs` 73 passed and 3 ignored throughout. The suite's count
grows by 28: 23 unit tests in `tls.rs` and 5 run tests; with the review's
fixes, by 31: 24 and 7 (§15).

**Elsewhere at the tip** (part 4b, with H31's tables): `cargo test
--workspace` 2,976 passed, 1 failed (the IPv6 test) and 9 ignored, in
507.0 s; `selfhost.rs` 73 passed, 3 ignored, in 239.14 s;
`s1_builds_the_golden_suite`, `n_build_answers_as_s0_does_with_clang`
and `the_bootstrap_holds_s1_s2_s3` with `clang-18`, 3 passed; the release
walk "164 passed, 11 excluded"; `cargo fmt`, both of CI's Clippy commands,
CI's `wasm32` Clippy command, the playground's build and `nova fmt
--check std examples selfhost` clean; the stability snapshots current,
none changed; `Cargo.lock` as §8 has it.

### 12. The mutants

Each a throwaway edit, the named tests run, the tree restored and checked
after each. Parts 1 to 3:

| Mutant | Caught by |
|---|---|
| the flag left out of S0 (part 1's red, the base's `link_cc`) | `programs_are_linked_without_dead_code`: `cc`'s arguments end at `-lm` |
| the flag left out of N alone (part 1) | `n_build_answers_as_s0_does_with_clang` (4 of 16 probes: the binaries differ), `s1_builds_the_golden_suite` (164 of 164 differ) and the bootstrap (S2 14,887,040 bytes, S1 12,005,800) |
| a verifier that takes any certificate | `each_handshake_failure_has_its_status_and_words`, `without_the_test_roots_the_test_ca_is_an_unknown_issuer` (part 2); `http_client_https_failures_runs`, its first two lines `200` (part 3) |
| the test roots for every peer | `a_loopback_peer_gets_the_test_roots_and_any_other_peer_the_bundled_roots`, `a_test_roots_file_that_cannot_be_used_names_the_variable_and_why` |
| the test roots never used | 18 of the 23 unit tests (part 2); `http_client_https_runs`, every line `UnknownIssuer` (part 3) |
| ALPN not set | four unit tests, the configuration's among them (part 2); `http_client_https_runs`, `alpn -` (part 3) |
| TLS 1.3 alone | `a_tls_1_2_only_server_is_answered` (part 2); `http_client_https_runs`, its TLS 1.2 line `received fatal alert: ProtocolVersion` (part 3) |
| a read that reads the socket before the session's plaintext | `two_reads_of_4_from_one_record_of_10_the_second_with_no_park` (parts 2 and 3) |
| a read that does not flush first | `a_read_flushes_what_the_session_holds_before_it_reads`, at its read's 5 s deadline (parts 2 and 3) |
| a write that queues on every poll | `a_large_write_to_a_server_that_reads_late_queues_each_byte_once` (parts 2 and 3) |
| close without `close_notify` | `close_sends_close_notify_and_the_server_reads_a_clean_end` and three others (parts 2 and 3) |
| a close that waits on the socket | **not at first:** `close_returns_at_once_against_a_server_that_never_reads` passed, writing until one write parked, the kernel making room again within microseconds; the test now writes until a write has stayed parked 200 ms, and catches it at its 20 s bound (parts 2 and 3); it passed once more at the plan's last check, and since H34 the test shrinks both sockets' buffers on Unix, so that it catches it every run (§15) |
| an end without `close_notify` read as the end of the stream | `bytes_before_an_end_without_close_notify_come_first`, `the_end_alone_is_invalid_data_in_the_runtimes_words` (parts 2 and 3); `http_client_https_runs`, "to the close, no close_notify: 200" (part 3) |
| the handshake parked without its deadline | the by-address handshake test and `a_silent_server_times_the_handshake_out_never_before_its_deadline`, at their 20 s bound (part 2); `http_client_https_failures_runs`, "a silent server: Tls ... the connection closed during the TLS handshake bounded false", after its server's 15 s hold (part 3) |
| the handshake's deadline floored to the millisecond | the by-address handshake test (its park's deadline before 10 s from its start) and the silent server's test: caught, so no slip is left to name as uncaught |
| the handshake's status 6 read as `Tls` | `http_client_https_failures_runs`, "a silent server: Tls ... the TLS handshake took longer than its deadline" (part 3) |
| a message built with `format!` in `tls.rs` | `no_tls_intrinsic_can_panic` |
| no `catch_unwind` around the read step | `a_step_made_to_panic_is_a_tls_failure_and_its_entry_is_gone` (parts 2 and 3) |
| `NetTlsHandshake` left out of S0's `STD_ONLY` | `the_net_builtins_are_std_only` |
| N: `NetTlsHandshake` out of `BUILTIN_VARIANTS` | `the_selfhost_tests_pass` (N's count of runtime functions), and the resolution, HIR and MIR differentials |
| N: out of `BUILTIN_NAMES` | the resolution, HIR and MIR differentials |
| N: in `GLOBAL`, not `STD_ONLY` | the resolution, HIR and MIR differentials |
| N: `typeck_call.nova`'s signature wrong | **none in part 2,** no std code calling the builtin yet; in part 3, with `hop_to`'s call, the HIR and MIR differentials, N's diagnostics on std |
| N: out of `BUILTIN_LOWERING` | `the_selfhost_tests_pass` and the MIR differential |
| N: out of `RT_FUNC_VARIANTS` | `the_selfhost_tests_pass` (three of N's tests) and the MIR differential |
| N: `RT_FUNC_SIGNATURES`' entry wrong | `the_mir_dumps_agree_on_the_corpus_and_the_cases` |
| `hop_to` skipping the handshake for `https` | `http_client_https_runs`: every line `BadResponse the response's head is malformed` |
| `https` to `http` followed | `http_client_https_runs`: `Connect cannot connect to 127.0.0.1:1` |
| `http` to `https` refused | `http_client_https_runs`: "from http to https: Tls ..." |
| `LL_UNREACHABLE` keeping its entry once `hop_to` calls the builtin | `every_form_the_emitter_handles_occurs_in_the_compared_ll`: "occur, yet LL_UNREACHABLE lists them" |

Part 2 ran 24 (16 of the runtime, the close that waits twice, one of S0's
and seven of N's); part 3 ran 19, part 2's seven of the read, the write
and the close again on the trait object, and twelve of the client's
commit, seven of them part 2's again, at the goldens or, for N's
signature, at the differentials. All are caught, but for
the close that waits on its first run, caught once its test was tightened,
and N's wrong signature, which has nothing to catch before std calls the
builtin. The plan ran them all again at the last commit, and the close
that waits passed once more; §15 has that, H34 and the review's two new
mutants. The spec's last slip, the handshake's deadline floored to the
millisecond, is caught.

### 13. The Selfhost job's lines (H11, H15)

The Selfhost job's lines are 80, 100 and 110 s on Linux, macOS and
Windows (ADR 0067 §13). On `main`'s run at `1a332917` it took 60.59,
89.41 and 72.62 s; on Sakeerin/nova#159's last run, 67.34, 115.84 and
91.17 s, the macOS line crossed and accepted under 6.2's choice. Locally
`selfhost.rs` grew **+2.5%** (§11's interleaved runs, the pairs +1.5% to
+3.9%), against 6.5a's +13.7%: 14 lines of `std/http` code and two
client goldens join the corpus, and N's check of hello world grew +2.2%
and +1.2%. Applied to `main`'s run at `1a332917`, +2.5% gives about 62,
92 and 74 s, and the largest pair, +3.9%, 63, 93 and 75 s: each under its
line, macOS by less than the 26 s between two runs of one tree, 89.41 s
on `main` and 115.84 s on the pull request. By H15
this pull request's CI settles it: if its Selfhost job crosses a line,
the figures go to the user, 6.2's choice first, to accept the time,
record it in the ledger and look again at `main`'s next run.

### 14. What the prototype could not run, and what this pull request's CI runs first

Every part ran on one Linux machine. Not run there, so first run by this
pull request's CI:
- **macOS:** `-Wl,-dead_strip`, for the first time, in the Test job (every
  golden under `nova build`, `programs_are_linked_without_dead_code`), the
  Selfhost job's N on the release runtime, Installed and Packaged nova's
  `gate.sh` and the Release smoke test, whose `nova` is the first
  installed macOS `nova` to link so; `select` under TLS. N's `uname` path
  has no test there, N's builds running on Linux alone.
- **Windows:** MSVC's link, unchanged, and whether `/OPT:REF` leaves
  `rustls` out of a program that never calls the client, which `gate.sh`'s
  size line shows; `WSAPoll` under TLS, in the unit tests and the
  goldens; and the PEM files' line ends on a checkout that would give them
  CR LF, which `*.pem text eol=lf` prevents and `rustls-pki-types`'
  reader would skip anyway. `programs_are_linked_without_dead_code` is
  Unix only.
- **IPv6:** this machine has none; `::1` is held as a name alone, and
  TLS over IPv6, and `<host>:<port>` with a bracketed host in a TLS
  message, have never run.
- **`localhost` resolving to `::1` first** on a runner whose test servers
  listen on `127.0.0.1` alone: the goldens' `localhost` lines would then
  find `::1` refused and connect to `127.0.0.1`, as the client tries
  every address (ADR 0067 §5), and the handshake then sees a loopback
  peer either way; here `localhost` is `127.0.0.1` alone, so that path is
  untested.
- **The Release workflow,** which runs on this pull request because it
  changes `Cargo.toml`, `Cargo.lock` and two crates' manifests (H1): the
  four targets built with TLS in the embedded runtime, the Linux `nova`
  held to glibc 2.35, the archive packed with
  `LICENSE-CDLA-PERMISSIVE-2.0`, and the smoke test with its size line on
  the three runnable targets. Its figures are the pull request's, in its
  body and its checks.
- **The counts:** the Test job should count 31 tests more on Linux and
  macOS and 28 on Windows, where `programs_are_linked_without_dead_code`
  and the two reset tests of §15 do not run; `selfhost.rs` keeps its
  count, the new cases being data; the release walk reads "164 passed, 11
  excluded"; and `index_complete` counts 204 programs and 239 files. The
  plan writes each as its replay finds it.
- **The Selfhost job's lines** under H15 (§13).

The figures of those first runs are the pull request's, not this
record's: they are in its body and its checks.

### 15. The review's findings and their fixes

The plan's one fresh review of this branch's whole diff found five
things, numbered here as it numbered them: one blocking, one to fix and
three small. Each was fixed in the smallest way, test first where a test
could show it, in one commit after the records, and the mutants the
fixes touch ran again on that commit. The figures are the plan's last
checks', on the prototype's machine.

1. **A program `nova build` links died of `SIGPIPE` when its TLS peer
   reset the connection** (blocking). `rustls`' `write_tls` writes with
   `write_vectored`, which for a `TcpStream` is `writev`, with no
   `MSG_NOSIGNAL`, where the stream's own `write`, which the plain path
   uses, sends with it. A built program runs from a C `main` and never
   ignores `SIGPIPE`, as `nova` itself does, so once a read had met the
   reset, the close's `close_notify` killed the program with no line
   printed, where `get` should have returned `Tls` or `Transport`; `nova
   run` was not affected. **The tests:** two run tests, Unix only, each a
   program built by `nova build`:
   `a_built_program_outlives_a_reset_in_the_handshake`, whose server
   reads the ClientHello's record header and closes with the rest unread
   (the spec's amendment, item 7), and
   `a_built_program_outlives_a_reset_while_it_reads`, whose server shakes
   hands over TLS 1.2, waits for the request and closes with it unread
   (over TLS 1.3 the server's last read of its handshake can take the
   request in, leaving nothing unread to reset the connection). Each
   program must exit 0 having printed `Tls TLS with 127.0.0.1:<port>
   failed: Connection reset by peer` or `Transport Connection reset by
   peer`, with the system's error number after it. Before the fix both
   died, "the built program: signal: 13 (SIGPIPE); it printed """, every
   run. **The fix:** every write of `tls.rs` to a socket, the flush, the
   two alerts and the close, goes through one function, `write_tls`, and
   a writer, `Unsignalled`, that has `write` and `flush` alone
   (`crates/nova-runtime/src/tls.rs:271-287`), so `Write`'s own
   `write_vectored` writes the first record through the stream's
   `write`, and the loops write the rest. The close still makes one
   attempt: it writes the first record the session holds, `close_notify`
   itself whenever nothing else waits, as after every exchange the client
   finishes. macOS has no `MSG_NOSIGNAL`: `net.rs` now sets
   `SO_NOSIGPIPE` (`net.rs:689-712`) on the sockets `platform_connect`
   makes with `libc::socket`, which std's own setting of it does not
   reach, and on those `accept` returns, rather than count on the system
   passing the listener's on. That arm was compiled here only through a
   stand-in, so this pull request's macOS jobs run it first. Windows has
   no `SIGPIPE`. Both tests then passed, five runs of five.
2. **A read's loop had no bound** (to fix). The read step looped while
   the socket gave records and no plaintext came, the deadline being
   checked only before a park, and `rustls` takes TLS 1.3 session tickets
   without limit, so a server that sent tickets without end held one poll
   past the read's deadline, the thread's other tasks waiting. **The
   test:** `tickets_without_end_leave_a_read_its_deadline`, whose server
   seals `NewSessionTicket` records with its own traffic key, 64 a write,
   without end; a `read_timeout` with a 50 ms deadline must be
   `TIMED_OUT` within 5 s, the client having read at least 100 tickets.
   Before the fix the read never returned: "the read returned within 20
   s: Timeout". **The fix:** `READS_A_POLL` (`tls.rs:302`), eight reads of
   the socket a poll without plaintext, or in the handshake without its
   end, after which the step parks on read readiness: the deadline is
   checked before the park, and the poller wakes the task again at once.
   `rustls` reads about 4 KiB a call, so the largest record TLS allows
   takes five, and a read that is making progress never meets the bound.
   The handshake has the same bound and no test that fails without it, a
   handshake that never ends needing a peer that `rustls`'s counters do
   not stop.
3. **A socket's own timeout in the handshake was read as the deadline**
   (small). The runtime gives a socket's `ETIMEDOUT` status 6, as it gives
   the handshake's deadline, and `hop_to` read every 6 as `Timeout`, so a
   dead peer's timeout before the deadline, about 20 s on Windows, would
   have said "took longer than" a deadline not reached, against `send`'s
   "never before" and §5's row for a socket's failure. Now 6 is `Timeout`
   only once the exchange's deadline has passed on its clock, as the
   connect's guard reads it, and `Tls` with the socket's message before
   (`std/http/lib.nova:2843-2845`); the handshake's deadline is never
   earlier than the exchange's (§2), so the silent server's line is still
   `Timeout`. No test can show it, for it needs a socket's own timeout,
   which no test here can make; so it has no mutant, which would survive.
4. **`poll_write`'s safety comment** said "both slots" of the three it
   reads; it says three.
5. **A comment line of `tests/runtime/http_client_redirects.nova`** was
   left unwrapped; it is wrapped, the golden's output unchanged.

**H34**, the user's, of 2026-12-13, on the mutant of a close that waits:
"แก้ test ให้จับได้ทุกครั้ง (แนะนำ)" ("fix the test so that it catches it
every time"). That mutant survived the plan's run at the last commit:
`close_returns_at_once_against_a_server_that_never_reads` passed, the
kernel having again made room for what the session held within the test's
20 s bound, as on part 2's first run (§12). The test now sets, on Unix,
the client's send buffer and the never-reading server's receive buffer to
4 KiB, which Linux doubles and keeps from growing, so the two hold far
less than the session's records and a close that waits never finishes;
Windows as before.

**The mutants, again.** Before the commit, by hand on the working tree:
the close that waits, with H34's change, caught twice at the test's 20 s
bound; `write_tls` given the `TcpStream` itself rather than
`Unsignalled`, both reset tests' programs killed by `SIGPIPE`, three
runs of three; and without the bound, the tickets test's red above. On
the commit, the plan's script runs the mutants the fixes touch: two new
ones, `write_tls` given the `TcpStream` and the bound removed; the close
that waits, five times or more; and the read, write, close and handshake
mutants of §12, from the read that reads the socket before the session's
plaintext to no `catch_unwind` around the read step, each with the tests
it must fail. The test roots never used has the tickets test added to
the set it must fail.

**The counts:** `cargo test --workspace` 2,979 passed, 1 failed (the
IPv6 test) and 9 ignored, three more than §11's 2,976: the 24th unit
test and the two reset tests. `selfhost.rs` 73 passed and 3 ignored; the
`clang-18` tests 3 passed, S1 == S2 == S3 at 12,852,304 bytes with the
debug runtime, 26,928 more than at the plan's earlier checks, and N's
`.ll` unchanged at 13,046,383; the release walk "164 passed, 11
excluded". The fixes' code and tests add 399 lines and remove 24:
`tls.rs` 238 and 10 (72 of production added), `run_tests.rs` 107 and 5,
`net.rs` 45 and 4, `std/http` 7 and 3, and the redirects golden's
comment 2 and 2.

### 16. The rule

A TLS session lives in the runtime's socket table under its stream's
descriptor, made by the handshake alone and reached by the read, the write
and the close through a trait object, so a program that never shakes hands
links none of `rustls`. Every wait of the handshake carries the request's
deadline, and no TLS step unwinds into a poll. Every native program is
linked without the code it never reaches, in S0 and N alike. `rustls` and
the roots move only with a record, by exact pins, and a dependency's debug
info that the debug runtime's programs would carry is left out of dev
builds. A test variable that changes what a program trusts is honoured for
loopback peers alone and stays outside the promise. No write of the
runtime's to a socket can raise `SIGPIPE`, and no TLS step reads its
socket without bound in one poll. Every claim of a std module's
`20-STDLIB.md` amendment is held by a golden line, a unit test or a run
test, or named in its record as held in part or by none. The records name
`main`'s commits only, by 8 characters, and pull request numbers; no local
path, no person's name or email, no model identifier.

## Consequences

- **6.5 is done** once this pull request merges: the client over HTTP and
  HTTPS, and handlers that await (ADR 0067), its tests passing with no
  internet, against servers the tests start, plain and with a checked-in
  test certificate.
- **6.6's threat model gains** the handshake (`rustls` over the poller,
  its panics caught, its failures `Tls`), the roots (built in, and stale
  in built programs), the test variable (loopback peers alone,
  unpromised; misusing it needs code already running on the machine) and
  the link (what a program carries, and what it no longer does).
  **Amended 2026-12-18 (branch `claude/loving-archimedes-frtf5q-66`, ADR
  0069):** it does (`docs/security/threat-model.md`),
  with a second test-only variable beside `NOVA_TEST_TLS_ROOTS`,
  `NOVA_TEST_LOOPBACK_ONLY`, for lookups and connects (K20, K24). `rustls`
  moved to 0.23.47 and `rustls-webpki` to 0.103.17, off RustSec's
  advisories (K25, K26), 0.23.47 the newest whose `ring` provider carries
  no deprecation, as H16's reason asks.
- **The roots go stale in built programs:** a program keeps the roots of
  the `nova` that built it (`docs/stability.md:177-178`), and 1.0.9 to
  1.0.12 alone removed nine. There is no system store, by H17; a program
  rebuilt with a later `nova` gets that `nova`'s roots.
- **6.6's licence check meets CDLA-Permissive-2.0,** its text already in
  the release archive (H28).
  **Amended 2026-12-18 (branch `claude/loving-archimedes-frtf5q-66`, ADR
  0069):** it does: `deny.toml` allows it to `webpki-roots`
  alone, as a one-crate exception with its reason, and
  `THIRD-PARTY-NOTICES` names `LICENSE-CDLA-PERMISSIVE-2.0` rather than
  repeating it.
- **Every native program that does not use the client is smaller,**
  hello world by about 2 MB with the release runtime; one that does
  carries about 0.55 MB of `rustls`, `rustls-webpki` and
  `rustls-pki-types`, and is about as large as before, `http_client_api`
  +1.4%.
- **H31's tables hold only where this workspace is the root,** `cargo
  test` and CI: a dev build of the runtime from the packaged crates would
  carry `rustls`'s debug info again.
- **The Selfhost job** is settled by this pull request's CI under H15
  (§13).
- **The spec's §10 items are additions:** client certificates, roots a
  program chooses, the system's store or verifier, revocation, pinning,
  any way to skip verification; HTTP/2 and ALPN `h2`, keep-alive and
  pools, a `Client` with settings; a TLS server, TLS streams in
  `std/net`, TLS on WASM; proxies, `HTTPS_PROXY` and `CONNECT`; 0-RTT,
  Encrypted Client Hello, a key log, post-quantum key exchange; FIPS;
  IDN; and `NOVA_TEST_TLS_ROOTS` as a promise.
- **Frozen at `1.0.0`:** nothing new: the API is 6.5a's, and `Tls` keeps
  its place among the seventeen kinds, now meaning a failed TLS handshake
  or a refused redirect from `https` to `http`.

## References

- Spec: `docs/superpowers/specs/2026-12-11-phase-6-5b-https-for-the-http-client-design.md`,
  and the plan cut from this prototype,
  `docs/superpowers/plans/2026-12-12-phase-6-5b-https-for-the-http-client.md`
- `docs/phase-6-plan.md` §3 decisions 11 and 12, §4's 6.5, §6's risk 3
- ADRs 0009 (the thread-local tables), 0013 (the poller), 0059 (N's link),
  0060 (the bootstrap), 0062 (decision 12), 0064 (`docs/stability.md`),
  0067 (the client over plain HTTP)
- `nova-spec/20-STDLIB.md` §1 and §6; `nova-spec/14-CODEGEN.md` §10.3 and
  §11
- `rustls` 0.23.45, `rustls-pki-types` 1.15.1, `rustls-webpki` 0.103.15,
  `webpki-roots` 1.0.12, `ring` 0.17.14; the Community Data License
  Agreement, Permissive, Version 2.0
- RFC 8446 (TLS 1.3), RFC 5246 (TLS 1.2), RFC 7301 (ALPN), RFC 6066 (SNI)
