//! TLS client sessions for `std/http`'s HTTPS: the configuration, the steps a
//! TLS entry of `net.rs`'s socket table takes when it is read, written and
//! closed, and the handshake that makes one (spec
//! `docs/superpowers/specs/2026-12-11-phase-6-5b-https-for-the-http-client-design.md`
//! §3.1 to §3.3, ADR 0068).
//!
//! # A session beside its stream, under the same descriptor
//!
//! A TLS entry is a [`TlsSock`]: the connected `TcpStream` and the
//! `rustls::ClientConnection` that speaks TLS over it. The handshake
//! ([`nova_rt_net_tls_handshake_future`]) makes one from a `Stream` entry
//! without changing its descriptor, so `std/net`'s `TcpStream { fd }` goes on
//! naming it, and the `read`, `write`, `read_timeout` and `close` intrinsics
//! serve it unchanged: `net.rs` looks the entry up and calls a TLS one's
//! [`TlsSession::read_step`], [`TlsSession::write_step`] or
//! [`TlsSession::close`]. Nothing here keeps a table of its own: the session
//! lives where every socket lives, in `net.rs`'s `thread_local!` table (ADR
//! 0009), and no Nova pointer lives in `rustls`'s state -- a write's
//! plaintext is copied into the session, and a read's is copied out into a
//! fresh `Bytes`.
//!
//! # A trait object, made by the handshake alone
//!
//! The table holds a TLS entry as a `Box<dyn TlsSession>`, and the one place
//! that makes one is `net.rs`'s `start_tls`, which only the handshake calls.
//! So `net.rs`'s read, write and close reach the steps below through the
//! entry's vtable, never by name, and a program that never calls the
//! handshake -- every program but those that reach `std/http`'s HTTPS --
//! references none of `rustls`'s record layer, which the link's
//! `--gc-sections` then leaves out (spec §3.6, H19). With the steps named
//! from `net.rs`'s plain paths instead, every program that reads, writes or
//! closes a socket linked them: about 300 KB of `std/http`'s plain client.
//!
//! # The steps, each one attempt at a time
//!
//! Every step makes one non-blocking attempt at each thing it needs and
//! either settles or names the one interest to park on, as `net.rs`'s steps
//! do, looping while it makes progress:
//!
//! - **The read** ([`TlsSession::read_step`]): the session's plaintext first -- bytes, or
//!   the end after the peer's `close_notify` (an empty read), or the end
//!   without it (`INVALID_DATA`, "the connection closed without TLS
//!   close_notify"); then a flush of what the session holds for the socket,
//!   parking on write readiness; then the socket, parking on read readiness,
//!   and the records it gave processed. So a read never parks while the
//!   session holds plaintext, which would wait for nothing, and never parks
//!   on the socket while an alert or a post-handshake message waits to go
//!   out (R10).
//! - **The write** ([`TlsSession::write_step`]): a flush of what is pending; the
//!   plaintext queued once, its count kept in the write future's third slot,
//!   so a write that parks while it flushes never queues it again (R9); then
//!   a flush until nothing is left. A TLS write is done when its bytes have
//!   reached the socket, as a stream's is.
//! - **The close** ([`TlsSession::close`]): `close_notify` queued once and one attempt to
//!   write it, whatever comes of it, then the socket closed (H27). It never
//!   waits.
//! - **The handshake** ([`nova_rt_net_tls_handshake_future`]): a flush, then
//!   done once the session is no longer handshaking, else the socket read
//!   and processed. Every park carries the handshake's deadline, kept in
//!   nanoseconds as a sleep keeps its own (R8), so a socket the poller cannot
//!   watch still ends at it; only an `ms` below 0, which the client never
//!   gives, means no deadline.
//!
//! The read's and the handshake's loops read the socket at most
//! [`READS_A_POLL`] times a poll without progress, then park on read
//! readiness, so a peer that sends without end what gives no plaintext
//! cannot hold a poll past its deadline. And every write to the socket -- a
//! flush, an alert's and the close's -- goes through [`Unsignalled`], so a
//! write to a connection the peer has reset is an error, never the
//! `SIGPIPE` that would end a program `nova build` links (ADR 0068 §15).
//!
//! A TLS failure is `INVALID_DATA` with `rustls`'s words -- alone in the
//! handshake, whose caller prefixes them, and after "TLS failed: " on a read
//! or a write -- once the alert `rustls` queued has had one attempt to go
//! out. The runtime's own words replace the two of `rustls`'s that are about
//! the socket rather than TLS: the end of the stream in a handshake and in a
//! read (R5). No status is new: the numbering is a contract with `std/io`
//! (R4).
//!
//! # The configuration, once a thread
//!
//! Built lazily at a thread's first handshake and kept for it (R11), as every
//! runtime table is kept per thread: `rustls`'s `ring` provider through
//! `builder_with_provider`, never `builder()`, whose process-wide provider
//! can panic when a build enables two (R14); TLS 1.3 and 1.2 (H25); Mozilla's
//! roots from `webpki-roots`, built in (H17), with no system store and no
//! revocation; no client certificate; ALPN `http/1.1` (H26); `rustls`'s
//! default resumption, in memory, so a thread's later handshakes to a server
//! may resume (H24), and no early data; SNI for a name, none for an address.
//!
//! # `NOVA_TEST_TLS_ROOTS`: the tests' CA, for loopback peers alone
//!
//! The variable names a PEM file of certificates the HTTPS tests trust (H20,
//! R11, R12). A handshake whose socket's peer is a loopback address
//! (`127.0.0.0/8` or `::1`) uses a second configuration, the first with the
//! file's certificates added to its roots; any other peer gets the first,
//! whatever the variable says, so the variable cannot make a remote server
//! trusted. It is the peer that is checked, not the host's spelling:
//! `localhost` reaches a loopback peer and is one. The variable is read once
//! a thread, when its first handshake to a loopback peer builds that second
//! configuration; unset or empty, loopback peers get the first. A file that
//! cannot be used -- unreadable, holding no certificate, or one its parser or
//! the root store refuses -- fails every handshake to a loopback peer on that
//! thread, `OTHER`, "NOVA_TEST_TLS_ROOTS: " and why, so a test set up wrong
//! says so. **It is not promised**: like every `NOVA_` variable that serves
//! Nova's own tests and tools (`docs/stability.md`), it may change or go
//! without notice, and it is documented here and in ADR 0068 alone, not in
//! the docs that serve programs.
//!
//! # No unwinding
//!
//! A poll function must not unwind (`task.rs`'s `PollFn`), and `rustls`
//! forbids unsafe code but is not panic-free by contract. So each step, the
//! configuration's build and the close run inside `catch_unwind` (R13): a
//! caught panic removes the entry, closing its socket, and is a TLS failure,
//! `OTHER`, "TLS failed: the TLS library panicked". The default panic hook
//! still prints the panic. `no_tls_intrinsic_can_panic` holds this file's
//! production text to the needles `net.rs`'s guard holds its own to.

use crate::fs::{fail, stash, Slot, OK};
use crate::net::{raw_socket_of, ReadStep, WriteStep};
use crate::poll::{Interest, RawSocket};
use crate::task::{
    build_future, stage_io_park, PollFn, POLL_PENDING, POLL_READY, STATE_MIN_SIZE,
    STATE_SLOT_OUTPUT, STATE_SLOT_TAG, STATE_SLOT_TEMPS,
};
use crate::NovaStr;
use rustls::pki_types::pem::PemObject;
use rustls::pki_types::{CertificateDer, ServerName};
use rustls::{ClientConfig, ClientConnection, RootCertStore};
use std::cell::OnceCell;
use std::io::{ErrorKind, Read, Write};
use std::net::{IpAddr, TcpStream};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// A TLS entry of `net.rs`'s socket table: the connected stream and the
/// client session over it, under the stream's own descriptor. The table
/// holds it as a [`TlsSession`], boxed by `net.rs`'s `start_tls` alone.
pub(crate) struct TlsSock {
    pub(crate) tcp: TcpStream,
    pub(crate) conn: ClientConnection,
}

/// What `net.rs`'s socket table holds for a TLS entry, and the steps its
/// read, write and close take through it: a trait object, so that only the
/// handshake, which makes it (`net.rs`'s `start_tls`), names the steps, and a
/// program that never shakes hands links none of them (this module's doc).
/// [`TlsSock`] is its one implementation. Each step runs inside
/// `catch_unwind`; a caught panic is [`Panicked`], and the caller removes
/// the entry once the table's borrow has ended.
pub(crate) trait TlsSession {
    /// The read (`net.rs`'s `try_read`) into `buf`, whose length is the
    /// read's maximum: this module doc's read step.
    fn read_step(&mut self, buf: &mut Vec<u8>) -> Result<ReadStep, Panicked>;
    /// The write (`net.rs`'s `try_write`) of `bytes`: this module doc's write
    /// step. `queued` is the write future's count queued, -1 until this
    /// queues the bytes.
    fn write_step(&mut self, bytes: &[u8], queued: &mut i64) -> Result<WriteStep, Panicked>;
    /// The close of an entry `net.rs`'s close has taken out of its table:
    /// `close_notify` queued once and one attempt to write it, then the
    /// socket closed (H27). Never waits.
    fn close(self: Box<Self>);
    /// The handshake's steps on one poll, after its first has made the
    /// session ([`handshake_steps`]).
    fn handshake_step(&mut self) -> Result<HandshakeStep, Panicked>;
    /// Test-only: the session itself, for the tests that look inside it.
    #[cfg(test)]
    fn conn_for_test(&mut self) -> &mut ClientConnection;
}

impl TlsSession for TlsSock {
    fn read_step(&mut self, buf: &mut Vec<u8>) -> Result<ReadStep, Panicked> {
        catch_unwind(AssertUnwindSafe(|| {
            #[cfg(test)]
            panic_if_asked_for_test();
            read_steps(self, buf)
        }))
        .map_err(|_| Panicked)
    }

    fn write_step(&mut self, bytes: &[u8], queued: &mut i64) -> Result<WriteStep, Panicked> {
        catch_unwind(AssertUnwindSafe(|| {
            #[cfg(test)]
            panic_if_asked_for_test();
            write_steps(self, bytes, queued)
        }))
        .map_err(|_| Panicked)
    }

    /// After a fatal alert, `rustls` queues nothing more, so a session that
    /// failed has sent its alert alone.
    fn close(mut self: Box<Self>) {
        let _ = catch_unwind(AssertUnwindSafe(|| {
            self.conn.send_close_notify();
            let _ = write_tls(&mut self);
        }));
    }

    fn handshake_step(&mut self) -> Result<HandshakeStep, Panicked> {
        catch_unwind(AssertUnwindSafe(|| {
            #[cfg(test)]
            panic_if_asked_for_test();
            handshake_steps(self)
        }))
        .map_err(|_| Panicked)
    }

    #[cfg(test)]
    fn conn_for_test(&mut self) -> &mut ClientConnection {
        &mut self.conn
    }
}

/// A TLS step panicked, and the panic was caught: its entry is to be removed
/// by the caller once the table's borrow has ended, and the step reported
/// with [`panicked`].
pub(crate) struct Panicked;

/// The status and message of a TLS step that panicked: `OTHER`, "TLS failed:
/// the TLS library panicked".
pub(crate) fn panicked() -> i64 {
    fail(&std::io::Error::other(
        "TLS failed: the TLS library panicked",
    ))
}

/// The variable naming the tests' extra roots (this module's doc).
const TEST_ROOTS_VAR: &str = "NOVA_TEST_TLS_ROOTS";

/// The runtime's words for a connection that ends without the peer's
/// `close_notify`, in place of `rustls`'s, which carry a URL (R5).
const NO_CLOSE_NOTIFY: &str = "the connection closed without TLS close_notify";

/// The runtime's words for a connection that ends during the handshake, in
/// place of the bare `UnexpectedEof` `rustls`'s own loop gives (R5).
const CLOSED_IN_HANDSHAKE: &str = "the connection closed during the TLS handshake";

/// The handshake's words at its deadline, which the client replaces with its
/// own.
const HANDSHAKE_TIMED_OUT: &str = "the TLS handshake took longer than its deadline";

/// `INVALID_DATA` with `message`: what TLS refuses.
fn invalid_data(message: String) -> i64 {
    fail(&std::io::Error::new(ErrorKind::InvalidData, message))
}

/// `INVALID_DATA`, "TLS failed: " and `words`: a TLS failure on a read or a
/// write, after the handshake.
fn tls_failed(words: &str) -> i64 {
    let mut message = String::with_capacity(words.len() + 12);
    message.push_str("TLS failed: ");
    message.push_str(words);
    invalid_data(message)
}

/// The socket as `rustls`' `write_tls` writes to it: `TcpStream`'s own
/// `write`, which sends with `MSG_NOSIGNAL` where the system has it, so a
/// write to a connection the peer has reset is `EPIPE`, never `SIGPIPE`. A
/// program `nova build` links runs from a C `main` that leaves `SIGPIPE`'s
/// default, which ends the program, and `write_tls` writes with
/// `write_vectored`, which for a `TcpStream` is `writev`, with no such flag:
/// that killed a program whose TLS peer had reset the connection, at the
/// close's `close_notify` (ADR 0068 §15, the review's first finding). This
/// type has `write` and `flush` alone, so `Write`'s own `write_vectored`
/// writes the first record through `write`, and the loops that call
/// [`write_tls`] write the rest. macOS has no `MSG_NOSIGNAL`: `net.rs` sets
/// `SO_NOSIGPIPE` on the sockets it connects and accepts. Windows has no
/// `SIGPIPE`.
struct Unsignalled<'a>(&'a mut TcpStream);

impl Write for Unsignalled<'_> {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0.write(buf)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.0.flush()
    }
}

/// One `write_tls` of `tls`'s session to its socket, through
/// [`Unsignalled`]: every write this module makes to a socket.
fn write_tls(tls: &mut TlsSock) -> std::io::Result<usize> {
    tls.conn.write_tls(&mut Unsignalled(&mut tls.tcp))
}

/// The most times one poll of a read or a handshake reads the socket
/// without progress -- plaintext for the read, the handshake's end for the
/// handshake -- before it parks on read readiness, the socket still
/// readable, so the poller wakes the task again at once: the deadline is
/// checked before that park, and every other task on the thread has its
/// turn. Without it, a peer that never stopped sending what gives no
/// plaintext, such as TLS 1.3 session tickets, which `rustls` takes without
/// limit, kept one poll reading past the deadline and the thread's other
/// tasks waiting (ADR 0068 §15, the review's second finding). Eight:
/// `rustls` reads the socket about 4 KiB a call, so the largest record TLS
/// allows, 16 KiB and its overhead, takes five, and a read that is making
/// progress never meets the bound; a handshake flight over 32 KiB parks
/// once more on its way.
const READS_A_POLL: usize = 8;

/// What one flush of the records a session holds for its socket came to.
enum Flushed {
    /// Nothing is left.
    Done,
    /// The socket took no more: park on its write readiness.
    Park(RawSocket),
    /// The socket failed, with this status.
    Failed(i64),
}

/// Write the records `tls`'s session holds to its socket until none is left
/// or the socket takes no more.
fn flush(tls: &mut TlsSock) -> Flushed {
    while tls.conn.wants_write() {
        match write_tls(tls) {
            Ok(_) => {}
            Err(e) if e.kind() == ErrorKind::WouldBlock => {
                return Flushed::Park(raw_socket_of(&tls.tcp));
            }
            Err(e) => return Flushed::Failed(fail(&e)),
        }
    }
    Flushed::Done
}

/// The read step: plaintext first, then the flush, then the socket, looping
/// while the socket gives records (spec §3.1, R10), at most
/// [`READS_A_POLL`] reads of it a poll.
fn read_steps(tls: &mut TlsSock, buf: &mut Vec<u8>) -> ReadStep {
    let mut reads = 0;
    loop {
        match tls.conn.reader().read(buf.as_mut_slice()) {
            Ok(n) => {
                buf.truncate(n);
                stash(Slot::Buffer, crate::bytes::gc_bytes(buf.as_slice()));
                return ReadStep::Done(OK);
            }
            Err(e) if e.kind() == ErrorKind::WouldBlock => {}
            Err(e) if e.kind() == ErrorKind::UnexpectedEof => {
                return ReadStep::Done(invalid_data(String::from(NO_CLOSE_NOTIFY)));
            }
            Err(e) => return ReadStep::Done(fail(&e)),
        }
        match flush(tls) {
            Flushed::Done => {}
            Flushed::Park(socket) => return ReadStep::WouldBlock(socket, Interest::Write),
            Flushed::Failed(status) => return ReadStep::Done(status),
        }
        if reads == READS_A_POLL {
            return ReadStep::WouldBlock(raw_socket_of(&tls.tcp), Interest::Read);
        }
        reads += 1;
        match tls.conn.read_tls(&mut tls.tcp) {
            Ok(_) => {}
            Err(e) if e.kind() == ErrorKind::WouldBlock => {
                return ReadStep::WouldBlock(raw_socket_of(&tls.tcp), Interest::Read);
            }
            Err(e) => return ReadStep::Done(fail(&e)),
        }
        if let Err(e) = tls.conn.process_new_packets() {
            let _ = write_tls(tls);
            return ReadStep::Done(tls_failed(&e.to_string()));
        }
    }
}

/// The write step: flush what is pending, queue the plaintext once, flush
/// until nothing is left (spec §3.1, R9).
fn write_steps(tls: &mut TlsSock, bytes: &[u8], queued: &mut i64) -> WriteStep {
    if *queued < 0 {
        match flush(tls) {
            Flushed::Done => {}
            Flushed::Park(socket) => return WriteStep::WouldBlock(socket),
            Flushed::Failed(status) => return WriteStep::Done(status),
        }
        match tls.conn.writer().write(bytes) {
            Ok(n) => *queued = n as i64,
            Err(e) => return WriteStep::Done(tls_failed(&e.to_string())),
        }
    }
    match flush(tls) {
        Flushed::Done => {}
        Flushed::Park(socket) => return WriteStep::WouldBlock(socket),
        Flushed::Failed(status) => return WriteStep::Done(status),
    }
    crate::net::stash_i64(*queued);
    WriteStep::Done(OK)
}

// ---------------------------------------------------------------------------
// The configuration (spec §3.3).
// ---------------------------------------------------------------------------

thread_local! {
    /// This thread's configuration with the bundled roots alone, built at its
    /// first handshake. A `Result` only so that a build `rustls` refused --
    /// which this configuration cannot meet -- is a failure, never a panic.
    static BUNDLED: OnceCell<Result<Arc<ClientConfig>, String>> = const { OnceCell::new() };
    /// The configuration loopback peers get: [`BUNDLED`]'s, or with
    /// `NOVA_TEST_TLS_ROOTS`'s certificates added, or why that file cannot
    /// be used. Built at this thread's first handshake to a loopback peer.
    static LOOPBACK: OnceCell<Result<Arc<ClientConfig>, String>> = const { OnceCell::new() };
}

#[cfg(test)]
thread_local! {
    /// The tests' seam for `NOVA_TEST_TLS_ROOTS`, which the test threads
    /// would share through the process's environment: `Some` stands in for
    /// the variable on this thread, `Some(None)` for its being unset.
    static TEST_ROOTS_FOR_TEST: std::cell::Cell<Option<Option<PathBuf>>> =
        const { std::cell::Cell::new(None) };
    /// When set, every TLS step on this thread panics inside its
    /// `catch_unwind`, as a library panic would.
    static PANIC_FOR_TEST: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Test-only: stand in for `NOVA_TEST_TLS_ROOTS` on this thread, `None` for
/// its being unset. Read when this thread first builds the loopback
/// configuration, as the variable is.
#[cfg(test)]
pub(crate) fn set_test_roots_for_test(path: Option<&Path>) {
    TEST_ROOTS_FOR_TEST.with(|seam| seam.set(Some(path.map(Path::to_path_buf))));
}

/// Test-only: make every TLS step on this thread panic, or stop.
#[cfg(test)]
pub(crate) fn set_panic_for_test(on: bool) {
    PANIC_FOR_TEST.with(|seam| seam.set(on));
}

#[cfg(test)]
fn panic_if_asked_for_test() {
    if PANIC_FOR_TEST.with(std::cell::Cell::get) {
        std::panic::panic_any("a TLS step made to panic by its test");
    }
}

/// The configuration for a handshake whose socket's peer is `peer`: the
/// loopback one for a loopback address, the bundled one for any other, a
/// function of the address alone (R11). `Err` is why the test roots cannot
/// be used, for a loopback peer.
fn config_for(peer: IpAddr) -> Result<Arc<ClientConfig>, String> {
    if peer.is_loopback() {
        LOOPBACK.with(|cell| cell.get_or_init(loopback_config).clone())
    } else {
        bundled_config()
    }
}

/// This thread's configuration with the bundled roots alone.
fn bundled_config() -> Result<Arc<ClientConfig>, String> {
    BUNDLED.with(|cell| cell.get_or_init(|| config_with(bundled_roots())).clone())
}

/// The loopback configuration: the bundled one when `NOVA_TEST_TLS_ROOTS` is
/// unset or empty, else a second with its certificates added to the roots.
fn loopback_config() -> Result<Arc<ClientConfig>, String> {
    match test_roots_path() {
        None => bundled_config(),
        Some(path) => config_with(with_test_roots(&path)?),
    }
}

/// `NOVA_TEST_TLS_ROOTS`'s path, `None` when it is unset or empty; in a
/// test, the seam's when it is set.
fn test_roots_path() -> Option<PathBuf> {
    #[cfg(test)]
    {
        let seam = TEST_ROOTS_FOR_TEST.with(std::cell::Cell::take);
        TEST_ROOTS_FOR_TEST.with(|cell| cell.set(seam.clone()));
        if let Some(path) = seam {
            return path;
        }
    }
    match std::env::var_os(TEST_ROOTS_VAR) {
        Some(path) if !path.is_empty() => Some(PathBuf::from(path)),
        _ => None,
    }
}

/// Mozilla's roots, from `webpki-roots`.
fn bundled_roots() -> RootCertStore {
    RootCertStore {
        roots: webpki_roots::TLS_SERVER_ROOTS.to_vec(),
    }
}

/// The bundled roots with the certificates of the PEM file at `path` added,
/// or why the file cannot be used, after "NOVA_TEST_TLS_ROOTS: ".
fn with_test_roots(path: &Path) -> Result<RootCertStore, String> {
    let mut why = String::from(TEST_ROOTS_VAR);
    why.push_str(": ");
    let pem = match std::fs::read(path) {
        Ok(pem) => pem,
        Err(e) => {
            why.push_str("cannot read ");
            why.push_str(&path.to_string_lossy());
            why.push_str(": ");
            why.push_str(&e.to_string());
            return Err(why);
        }
    };
    let mut roots = bundled_roots();
    let mut added = 0usize;
    for cert in CertificateDer::pem_slice_iter(&pem) {
        let outcome = match cert {
            Ok(cert) => roots.add(cert).map_err(|e| e.to_string()),
            Err(e) => Err(e.to_string()),
        };
        if let Err(words) = outcome {
            why.push_str(&words);
            return Err(why);
        }
        added += 1;
    }
    if added == 0 {
        why.push_str(&path.to_string_lossy());
        why.push_str(" holds no certificate");
        return Err(why);
    }
    Ok(roots)
}

/// A client configuration over `roots`: the `ring` provider, never the
/// process-wide one (R14); TLS 1.3 and 1.2; no client certificate; ALPN
/// `http/1.1`; `rustls`'s default resumption and SNI.
fn config_with(roots: RootCertStore) -> Result<Arc<ClientConfig>, String> {
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let builder = ClientConfig::builder_with_provider(provider)
        .with_protocol_versions(rustls::ALL_VERSIONS)
        .map_err(|e| e.to_string())?;
    let mut config = builder.with_root_certificates(roots).with_no_client_auth();
    config.alpn_protocols = vec![b"http/1.1".to_vec()];
    Ok(Arc::new(config))
}

/// `host` as the name the server's certificate is checked against: a DNS
/// name, sent as SNI, or an IP address, for which none is sent. A name
/// `rustls` refuses is `INVALID_DATA`, "invalid dns name".
fn server_name_of(host: &str) -> Result<ServerName<'static>, i64> {
    match ServerName::try_from(host) {
        Ok(name) => Ok(name.to_owned()),
        Err(_) => Err(invalid_data(String::from("invalid dns name"))),
    }
}

/// The session for a handshake with `host` over `tcp`: its name, the
/// configuration for its peer, and the `ClientConnection`, which queues the
/// ClientHello. `Err` is the failure's status.
fn session_for(tcp: &TcpStream, host: &str) -> Result<ClientConnection, i64> {
    #[cfg(test)]
    panic_if_asked_for_test();
    let name = server_name_of(host)?;
    let peer = match tcp.peer_addr() {
        Ok(peer) => peer.ip(),
        Err(e) => return Err(fail(&e)),
    };
    let config = match config_for(peer) {
        Ok(config) => config,
        Err(why) => return Err(fail(&std::io::Error::other(why))),
    };
    ClientConnection::new(config, name).map_err(|e| invalid_data(e.to_string()))
}

// ---------------------------------------------------------------------------
// The handshake's future (spec §3.2).
// ---------------------------------------------------------------------------

/// The descriptor of the stream to make a TLS entry.
const HS_SLOT_FD: usize = STATE_SLOT_TEMPS;

/// The host's `NovaStr` pointer, in a scanned slot until the first poll has
/// read it, then zero, so the state keeps the string no longer than it needs.
const HS_SLOT_HOST: usize = STATE_SLOT_TEMPS + 1;

/// The `ms` argument until the first poll; then the deadline, in nanoseconds
/// since `crate::time::epoch()` as a sleep keeps its own, or
/// [`NO_DEADLINE`].
const HS_SLOT_DEADLINE: usize = STATE_SLOT_TEMPS + 2;

/// State size for a handshake future: the ABI minimum plus the three temp
/// slots above.
const HS_STATE_SIZE: usize = STATE_MIN_SIZE + 24;

const _: () = assert!(HS_STATE_SIZE >= (HS_SLOT_DEADLINE + 1) * 8);

/// The deadline slot's value for `ms` below 0: no deadline. A real deadline
/// is never negative, `now_nanos` being 0 or more.
const NO_DEADLINE: i64 = -1;

/// What one poll of a handshake came to.
enum Handshake {
    Pending,
    Done(i64),
}

/// What the handshake's steps came to, inside the table's borrow.
pub(crate) enum HandshakeStep {
    Done(i64),
    Park(RawSocket, Interest),
}

/// A handshake's poll function: [`handshake_poll`], its status written to
/// the output slot once it is done. Must not unwind: every `rustls` call is
/// inside `catch_unwind`, and every other fallible step returns a value.
unsafe extern "C-unwind" fn poll_handshake(state: *mut u8, _task_ctx: *mut u8) -> i64 {
    let slots = state as *mut i64;
    match handshake_poll(slots) {
        Handshake::Pending => POLL_PENDING,
        Handshake::Done(status) => {
            // SAFETY: `state` is the object the handshake's constructor built,
            // at least `HS_STATE_SIZE` bytes; this is its output slot.
            unsafe { slots.add(STATE_SLOT_OUTPUT).write(status) };
            POLL_READY
        }
    }
}

/// One poll of a handshake. The first fixes the deadline, reads the host and
/// makes the entry a TLS one ([`begin`]); each, the first included, then
/// runs [`handshake_steps`] and parks on the interest they name, with the
/// deadline, or reports `TIMED_OUT` when the deadline has passed by then.
fn handshake_poll(slots: *mut i64) -> Handshake {
    // SAFETY: `slots` is the handshake future's own state object, at least
    // `HS_STATE_SIZE` bytes, so every slot read and written here is in bounds.
    let (tag, fd) = unsafe {
        (
            slots.add(STATE_SLOT_TAG).read(),
            slots.add(HS_SLOT_FD).read(),
        )
    };
    let deadline = if tag == 0 {
        // SAFETY: same object; written at construction.
        let (ms, host) = unsafe {
            (
                slots.add(HS_SLOT_DEADLINE).read(),
                slots.add(HS_SLOT_HOST).read() as *const NovaStr,
            )
        };
        let deadline = deadline_from_now(ms);
        // SAFETY: `host` is the string the constructor was given, kept alive
        // by this state object's own scan until the slot is zeroed below.
        let started = begin(fd, unsafe { crate::as_str(host) });
        // SAFETY: same object; the host is read, and later polls read the
        // deadline and the tag.
        unsafe {
            slots.add(HS_SLOT_DEADLINE).write(deadline);
            slots.add(HS_SLOT_HOST).write(0);
            slots.add(STATE_SLOT_TAG).write(1);
        }
        if let Err(status) = started {
            return Handshake::Done(status);
        }
        deadline
    } else {
        // SAFETY: same object; the first poll wrote the deadline.
        unsafe { slots.add(HS_SLOT_DEADLINE).read() }
    };
    let step = crate::net::with_tls(fd, |tls| tls.handshake_step());
    match step {
        None => Handshake::Done(crate::net::closed_fd_error()),
        Some(Err(_)) => {
            crate::net::remove_socket(fd);
            Handshake::Done(panicked())
        }
        Some(Ok(HandshakeStep::Done(status))) => Handshake::Done(status),
        Some(Ok(HandshakeStep::Park(socket, interest))) => {
            let at = if deadline == NO_DEADLINE {
                None
            } else if crate::time::now_nanos() >= deadline {
                return Handshake::Done(fail(&std::io::Error::new(
                    ErrorKind::TimedOut,
                    HANDSHAKE_TIMED_OUT,
                )));
            } else {
                Some(crate::task::instant_from_deadline_nanos(deadline))
            };
            stage_io_park(socket, interest, at);
            Handshake::Pending
        }
    }
}

/// The deadline `ms` milliseconds from now, in nanoseconds since
/// `crate::time::epoch()`, saturating; [`NO_DEADLINE`] for `ms` below 0, so
/// 0 gives up at the first park (R25).
fn deadline_from_now(ms: i64) -> i64 {
    if ms < 0 {
        return NO_DEADLINE;
    }
    crate::time::now_nanos().saturating_add(ms.saturating_mul(1_000_000))
}

/// What stopped a handshake's first poll from making a session.
enum Refused {
    Status(i64),
    Panicked,
}

/// Make `fd`'s `Stream` entry a TLS entry for `host`: anything but a
/// `Stream` is "socket is not open" (R25); then the name, the configuration
/// and the session, inside `catch_unwind`. On a failure the entry stays as it
/// was, for the caller to close; after a panic it is removed.
fn begin(fd: i64, host: &str) -> Result<(), i64> {
    let started = crate::net::start_tls(
        fd,
        |tcp| match catch_unwind(AssertUnwindSafe(|| session_for(tcp, host))) {
            Ok(Ok(conn)) => Ok(conn),
            Ok(Err(status)) => Err(Refused::Status(status)),
            Err(_) => Err(Refused::Panicked),
        },
        || Refused::Status(crate::net::closed_fd_error()),
    );
    match started {
        Ok(()) => Ok(()),
        Err(Refused::Status(status)) => Err(status),
        Err(Refused::Panicked) => {
            crate::net::remove_socket(fd);
            Err(panicked())
        }
    }
}

/// The handshake's steps: flush; done once the session is no longer
/// handshaking, its last flight flushed; else read the socket and process
/// what it gave, looping while it gives, at most [`READS_A_POLL`] reads of
/// it a poll.
fn handshake_steps(tls: &mut TlsSock) -> HandshakeStep {
    let mut reads = 0;
    loop {
        match flush(tls) {
            Flushed::Done => {}
            Flushed::Park(socket) => return HandshakeStep::Park(socket, Interest::Write),
            Flushed::Failed(status) => return HandshakeStep::Done(status),
        }
        if !tls.conn.is_handshaking() {
            return HandshakeStep::Done(OK);
        }
        if reads == READS_A_POLL {
            return HandshakeStep::Park(raw_socket_of(&tls.tcp), Interest::Read);
        }
        reads += 1;
        match tls.conn.read_tls(&mut tls.tcp) {
            Ok(0) => {
                return HandshakeStep::Done(fail(&std::io::Error::other(CLOSED_IN_HANDSHAKE)));
            }
            Ok(_) => {}
            Err(e) if e.kind() == ErrorKind::WouldBlock => {
                return HandshakeStep::Park(raw_socket_of(&tls.tcp), Interest::Read);
            }
            Err(e) => return HandshakeStep::Done(fail(&e)),
        }
        if let Err(e) = tls.conn.process_new_packets() {
            let _ = write_tls(tls);
            return HandshakeStep::Done(invalid_data(e.to_string()));
        }
    }
}

/// A fresh `Future<Int>` that makes the connected stream behind `fd` a TLS
/// client session for `host` and runs its handshake, giving up `ms`
/// milliseconds after its first poll: `std/http`'s `net_tls_handshake`
/// (spec §3.2).
///
/// `OK` once the handshake is done, with no payload; `TIMED_OUT` at the
/// deadline, "the TLS handshake took longer than its deadline";
/// `INVALID_DATA` for what TLS refuses (the certificate, the protocol, an
/// alert, a name), with `rustls`'s words; the socket's own status for what
/// the socket does; `OTHER` for the end of the stream mid-handshake, a
/// descriptor that is not a plain stream ("socket is not open"), a caught
/// panic, and a test-roots file that cannot be used. On a failure the entry
/// stays in the table for the caller to close. `ms` below 0 is no deadline,
/// and 0 gives up at the first park.
///
/// # Safety
/// `host` must point to a live `NovaStr`.
#[no_mangle]
pub unsafe extern "C-unwind" fn nova_rt_net_tls_handshake_future(
    fd: i64,
    host: *const NovaStr,
    ms: i64,
) -> *mut u8 {
    let poll: PollFn = poll_handshake;
    build_future(poll, HS_STATE_SIZE, |slots| {
        // SAFETY: `slots` addresses a live `HS_STATE_SIZE` block, and all
        // three slots are in bounds by the assertion above. Stores the host
        // pointer itself, kept alive by this state object's own scan.
        unsafe {
            slots.add(HS_SLOT_FD).write(fd);
            slots.add(HS_SLOT_HOST).write(host as i64);
            slots.add(HS_SLOT_DEADLINE).write(ms);
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fs::{INVALID_DATA, OTHER, TIMED_OUT};
    use crate::net::{
        entry_kind_for_test, nova_rt_net_close, nova_rt_net_listen, nova_rt_net_read_future,
        nova_rt_net_read_timeout_future, nova_rt_net_write_future, register_stream_for_test,
        with_tls,
    };
    use rustls::crypto::cipher::{OutboundChunks, OutboundPlainMessage};
    use rustls::pki_types::PrivateKeyDer;
    use rustls::{
        ConnectionTrafficSecrets, ContentType, HandshakeKind, ProtocolVersion, ServerConfig,
        ServerConnection, SupportedCipherSuite,
    };
    use std::net::{SocketAddr, TcpListener};
    use std::sync::mpsc;
    use std::thread::JoinHandle;
    use std::time::{Duration, Instant};

    // -----------------------------------------------------------------------
    // The harness: `tests/tls/`'s files, a `rustls` server thread on
    // 127.0.0.1:0, and the runtime's futures driven through the executor or
    // by hand (spec 6.5b §5 item 3). No test names a host but `localhost`.
    // -----------------------------------------------------------------------

    /// `tests/tls/NAME`, read at test time.
    fn tls_file(name: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/tls")
            .join(name)
    }

    fn certs(name: &str) -> Vec<CertificateDer<'static>> {
        let pem = std::fs::read(tls_file(name)).expect("a test certificate");
        CertificateDer::pem_slice_iter(&pem)
            .collect::<Result<Vec<_>, _>>()
            .expect("the certificate's PEM")
    }

    fn key(name: &str) -> PrivateKeyDer<'static> {
        let pem = std::fs::read(tls_file(name)).expect("a test key");
        PrivateKeyDer::from_pem_slice(&pem).expect("the key's PEM")
    }

    /// A server configuration presenting `tests/tls/LEAF.pem`, speaking
    /// `versions`, offering ALPN `http/1.1`, with `rustls`'s default session
    /// cache and tickets.
    fn server_config(
        leaf: &str,
        versions: &[&'static rustls::SupportedProtocolVersion],
    ) -> Arc<ServerConfig> {
        let provider = Arc::new(rustls::crypto::ring::default_provider());
        let mut config = ServerConfig::builder_with_provider(provider)
            .with_protocol_versions(versions)
            .expect("the versions")
            .with_no_client_auth()
            .with_single_cert(
                certs(&format!("{leaf}.pem")),
                key(&format!("{leaf}-key.pem")),
            )
            .expect("the leaf and its key");
        config.alpn_protocols = vec![b"http/1.1".to_vec()];
        Arc::new(config)
    }

    /// [`server_config`] for `server.pem`, both versions, sending no TLS 1.3
    /// tickets: for a client that writes and never reads, whose close would
    /// otherwise find the tickets unread and reset the connection, cutting
    /// short what the server has still to read.
    fn ticketless_server_config() -> Arc<ServerConfig> {
        let mut config = server_config("server", &both_versions());
        Arc::get_mut(&mut config)
            .expect("a fresh configuration")
            .send_tls13_tickets = 0;
        config
    }

    fn both_versions() -> Vec<&'static rustls::SupportedProtocolVersion> {
        vec![&rustls::version::TLS13, &rustls::version::TLS12]
    }

    /// What the server saw of a handshake.
    #[derive(Debug)]
    struct Seen {
        sni: Option<String>,
        alpn: Option<Vec<u8>>,
        version: Option<ProtocolVersion>,
    }

    type Served<T> = JoinHandle<Result<(Seen, T), String>>;

    /// A `rustls` server on 127.0.0.1:0, on a thread of its own, for one
    /// connection over a blocking socket: the handshake, then `after`. `Err`
    /// is the server's failure, such as the client's alert.
    fn tls_server<T: Send + 'static>(
        config: Arc<ServerConfig>,
        after: impl FnOnce(&mut ServerConnection, &mut TcpStream) -> T + Send + 'static,
    ) -> (SocketAddr, Served<T>) {
        slow_tls_server(config, Duration::ZERO, after)
    }

    /// [`tls_server`], waiting `delay` after it accepts before it answers.
    fn slow_tls_server<T: Send + 'static>(
        config: Arc<ServerConfig>,
        delay: Duration,
        after: impl FnOnce(&mut ServerConnection, &mut TcpStream) -> T + Send + 'static,
    ) -> (SocketAddr, Served<T>) {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        tls_server_on(listener, config, delay, after)
    }

    /// [`slow_tls_server`] on `listener`, bound and set up by the caller.
    fn tls_server_on<T: Send + 'static>(
        listener: TcpListener,
        config: Arc<ServerConfig>,
        delay: Duration,
        after: impl FnOnce(&mut ServerConnection, &mut TcpStream) -> T + Send + 'static,
    ) -> (SocketAddr, Served<T>) {
        let addr = listener.local_addr().expect("local_addr");
        let served = std::thread::spawn(move || {
            let (mut tcp, _) = listener.accept().map_err(|e| e.to_string())?;
            std::thread::sleep(delay);
            let _ = tcp.set_read_timeout(Some(Duration::from_secs(20)));
            let _ = tcp.set_write_timeout(Some(Duration::from_secs(20)));
            let mut conn = ServerConnection::new(config).map_err(|e| e.to_string())?;
            while conn.is_handshaking() {
                conn.complete_io(&mut tcp).map_err(|e| e.to_string())?;
            }
            let seen = Seen {
                sni: conn.server_name().map(str::to_string),
                alpn: conn.alpn_protocol().map(<[u8]>::to_vec),
                version: conn.protocol_version(),
            };
            Ok((seen, after(&mut conn, &mut tcp)))
        });
        (addr, served)
    }

    /// A server that only holds what it accepts: `then` gets the socket.
    fn plain_server<T: Send + 'static>(
        then: impl FnOnce(TcpStream) -> T + Send + 'static,
    ) -> (SocketAddr, JoinHandle<T>) {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        let addr = listener.local_addr().expect("local_addr");
        let served = std::thread::spawn(move || {
            let (tcp, _) = listener.accept().expect("accept");
            let _ = tcp.set_read_timeout(Some(Duration::from_secs(20)));
            then(tcp)
        });
        (addr, served)
    }

    /// Write all of `data` as the server, and flush it.
    fn send(conn: &mut ServerConnection, tcp: &mut TcpStream, data: &[u8]) {
        conn.writer().write_all(data).expect("queue");
        while conn.wants_write() {
            conn.write_tls(tcp).expect("write_tls");
        }
    }

    /// Read as the server until the peer's end: `Ok(bytes)` after its
    /// `close_notify`, `Err` with the bytes read so far after an end without
    /// it.
    fn read_to_end(
        conn: &mut ServerConnection,
        tcp: &mut TcpStream,
    ) -> Result<Vec<u8>, (Vec<u8>, String)> {
        let mut got = Vec::new();
        let mut buf = vec![0u8; 65536];
        loop {
            match conn.reader().read(&mut buf) {
                Ok(0) => return Ok(got),
                Ok(n) => {
                    got.extend_from_slice(&buf[..n]);
                    continue;
                }
                Err(e) if e.kind() == ErrorKind::WouldBlock => {}
                Err(e) => return Err((got, e.to_string())),
            }
            match conn.read_tls(tcp) {
                Ok(_) => {}
                Err(e) => return Err((got, e.to_string())),
            }
            if let Err(e) = conn.process_new_packets() {
                return Err((got, e.to_string()));
            }
        }
    }

    /// Trust `tests/tls/ca.pem` for loopback peers on this thread.
    fn trust_the_test_ca() {
        set_test_roots_for_test(Some(&tls_file("ca.pem")));
    }

    /// A `Stream` entry connected to `addr`.
    fn connect(addr: SocketAddr) -> i64 {
        register_stream_for_test(TcpStream::connect(addr).expect("connect"))
    }

    fn handshake_future(fd: i64, host: &str, ms: i64) -> *mut u8 {
        // SAFETY: the host is a live string `gc_str` just made.
        unsafe { nova_rt_net_tls_handshake_future(fd, crate::gc_str(host), ms) }
    }

    fn with_test_current<R>(task_id: i64, f: impl FnOnce() -> R) -> R {
        let previous = crate::task::current_task();
        crate::task::set_current_for_test(Some(task_id));
        let result = f();
        crate::task::set_current_for_test(previous);
        result
    }

    fn poll_fn_and_state(fut: *mut u8) -> (PollFn, *mut u8) {
        let words = fut as *mut usize;
        // SAFETY: `fut` is a `{ poll_code, state }` future this crate built.
        let poll_code = unsafe { words.add(crate::task::FUTURE_SLOT_POLL).read() };
        let state = unsafe { words.add(crate::task::FUTURE_SLOT_STATE).read() } as *mut u8;
        // SAFETY: `poll_code` is a `PollFn` by `fut`'s construction.
        let poll: PollFn = unsafe { std::mem::transmute(poll_code) };
        (poll, state)
    }

    unsafe extern "C-unwind" fn poll_ready_now(state: *mut u8, _task_ctx: *mut u8) -> i64 {
        // SAFETY: `state` is at least `STATE_MIN_SIZE`, built below.
        unsafe { (state as *mut i64).add(STATE_SLOT_OUTPUT).write(0) };
        POLL_READY
    }

    /// Pump this thread's executor with a future that is ready at once: it
    /// drains a park a poll by hand staged, and drives every task spawned.
    fn pump() {
        let poll: PollFn = poll_ready_now;
        let fut = build_future(poll, STATE_MIN_SIZE, |_| {});
        // SAFETY: a well-formed future built just above.
        assert_eq!(unsafe { crate::task::nova_rt_task_block_on(fut) }, 0);
    }

    fn taken(slot: Slot) -> Vec<u8> {
        let ptr = crate::fs::take_for_test(slot) as *const NovaStr;
        if ptr.is_null() {
            return Vec::new();
        }
        // SAFETY: the payload a poll of this test stashed, nothing allocated
        // since.
        unsafe { crate::bytes::as_bytes(ptr) }.to_vec()
    }

    /// A future's status, its `Slot::Buffer` payload and its message, once
    /// driven to its end through the executor.
    struct Outcome {
        status: i64,
        bytes: Vec<u8>,
        message: String,
    }

    fn outcome(fut: *mut u8) -> Outcome {
        // SAFETY: a well-formed future of this crate's.
        let id = unsafe { crate::task::spawn_kept_for_test(fut) };
        pump();
        // SAFETY: as above.
        assert_ne!(unsafe { crate::task::nova_rt_task_is_done(fut) }, 0);
        let (_, state) = poll_fn_and_state(fut);
        // SAFETY: the future's state object, its output slot.
        let status = unsafe { (state as *mut i64).add(STATE_SLOT_OUTPUT).read() };
        let (bytes, message) =
            with_test_current(id, || (taken(Slot::Buffer), taken(Slot::Message)));
        Outcome {
            status,
            bytes,
            message: String::from_utf8_lossy(&message).into_owned(),
        }
    }

    /// A future driven by hand, each poll in a borrowed task context, each
    /// park it stages read back, drained and waited for with the poller;
    /// `on_park` runs at each.
    struct Driven {
        status: i64,
        bytes: Vec<u8>,
        message: String,
        parks: Vec<(Interest, Option<Instant>)>,
    }

    fn drive_by_hand(fut: *mut u8, mut on_park: impl FnMut()) -> Driven {
        let (poll, state) = poll_fn_and_state(fut);
        let mut parks = Vec::new();
        let give_up = Instant::now() + Duration::from_secs(30);
        loop {
            let (result, staged) = with_test_current(0, || {
                // SAFETY: the pair inside `fut`; `task_ctx` is null, as the
                // executor passes it.
                let result = unsafe { poll(state, std::ptr::null_mut()) };
                (result, crate::task::staged_io_for_test())
            });
            if result == POLL_READY {
                pump();
                // SAFETY: the future's state object, its output slot.
                let status = unsafe { (state as *mut i64).add(STATE_SLOT_OUTPUT).read() };
                let (bytes, message) =
                    with_test_current(0, || (taken(Slot::Buffer), taken(Slot::Message)));
                return Driven {
                    status,
                    bytes,
                    message: String::from_utf8_lossy(&message).into_owned(),
                    parks,
                };
            }
            let (socket, interest, deadline) =
                staged.expect("a poll that pends stages an I/O park");
            pump();
            parks.push((interest, deadline));
            on_park();
            assert!(
                Instant::now() < give_up,
                "driven by hand for 30 s: {parks:?}"
            );
            let until = deadline.map_or(give_up, |d| d.min(give_up));
            crate::poll::wait(&[(socket, interest)], Some(until));
        }
    }

    /// One poll by hand, in a borrowed task context, its park drained.
    fn poll_once(fut: *mut u8) -> i64 {
        let (poll, state) = poll_fn_and_state(fut);
        // SAFETY: as in `drive_by_hand`.
        let result = with_test_current(0, || unsafe { poll(state, std::ptr::null_mut()) });
        pump();
        result
    }

    /// A trusted handshake with a fresh server, by `host`, the server then
    /// running `after`; the client's fd and the server's thread.
    fn shaken<T: Send + 'static>(
        host: &str,
        after: impl FnOnce(&mut ServerConnection, &mut TcpStream) -> T + Send + 'static,
    ) -> (i64, Served<T>) {
        shaken_by(server_config("server", &both_versions()), host, after)
    }

    fn shaken_by<T: Send + 'static>(
        config: Arc<ServerConfig>,
        host: &str,
        after: impl FnOnce(&mut ServerConnection, &mut TcpStream) -> T + Send + 'static,
    ) -> (i64, Served<T>) {
        trust_the_test_ca();
        let (addr, served) = tls_server(config, after);
        let fd = connect(addr);
        let shook = outcome(handshake_future(fd, host, 10_000));
        assert_eq!((shook.status, shook.message.as_str()), (OK, ""));
        (fd, served)
    }

    fn read(fd: i64, max: i64) -> Outcome {
        // SAFETY: no pointer argument.
        outcome(unsafe { nova_rt_net_read_future(fd, max) })
    }

    fn write_future(fd: i64, data: &[u8]) -> *mut u8 {
        // SAFETY: the bytes are a live `Bytes` just made.
        unsafe { nova_rt_net_write_future(fd, crate::gc_bytes_for_test(data)) }
    }

    fn count_of(bytes: &[u8]) -> i64 {
        i64::from_le_bytes(<[u8; 8]>::try_from(bytes).expect("an 8-byte count"))
    }

    fn close(fd: i64) {
        // SAFETY: no pointer argument.
        assert_eq!(unsafe { nova_rt_net_close(fd) }, OK);
    }

    // -----------------------------------------------------------------------
    // The handshake.
    // -----------------------------------------------------------------------

    /// By address: no SNI, ALPN `http/1.1` and TLS 1.3 as the server saw
    /// them; one interest a park, each park carrying the one deadline, about
    /// `ms` after the first poll; the entry a TLS one under the same fd. The
    /// server waits 50 ms before it answers, so the handshake parks at least
    /// once: on loopback a server can answer within the first poll.
    #[test]
    fn a_handshake_by_address_parks_on_one_interest_at_a_time_each_with_its_deadline() {
        trust_the_test_ca();
        let config = server_config("server", &both_versions());
        let (addr, served) = slow_tls_server(config, Duration::from_millis(50), |_, _| ());
        let fd = connect(addr);
        let before = Instant::now();
        let driven = drive_by_hand(handshake_future(fd, "127.0.0.1", 10_000), || {});
        assert_eq!((driven.status, driven.message.as_str()), (OK, ""));
        assert!(
            !driven.parks.is_empty(),
            "a loopback handshake parks for the server"
        );
        let deadline = driven.parks[0].1.expect("every park carries the deadline");
        assert!(deadline >= before + Duration::from_millis(10_000));
        assert!(deadline <= Instant::now() + Duration::from_millis(10_000));
        for (interest, at) in &driven.parks {
            assert!(matches!(interest, Interest::Read | Interest::Write));
            assert_eq!(*at, Some(deadline), "the same deadline in every park");
        }
        assert_eq!(entry_kind_for_test(fd), "tls");
        let (seen, ()) = served.join().expect("server").expect("server's handshake");
        assert_eq!(seen.sni, None, "no SNI for an address");
        assert_eq!(seen.alpn.as_deref(), Some(&b"http/1.1"[..]));
        assert_eq!(seen.version, Some(ProtocolVersion::TLSv1_3));
        close(fd);
    }

    /// By name: `localhost` sent as SNI, and its certificate checked for it.
    #[test]
    fn a_handshake_by_name_sends_it_as_sni() {
        let (fd, served) = shaken("localhost", |_, _| ());
        let (seen, ()) = served.join().expect("server").expect("server's handshake");
        assert_eq!(seen.sni.as_deref(), Some("localhost"));
        assert_eq!(seen.alpn.as_deref(), Some(&b"http/1.1"[..]));
        close(fd);
    }

    /// A server that speaks TLS 1.2 alone is answered in TLS 1.2.
    #[test]
    fn a_tls_1_2_only_server_is_answered() {
        trust_the_test_ca();
        let (addr, served) = tls_server(
            server_config("server", &[&rustls::version::TLS12]),
            |_, _| (),
        );
        let fd = connect(addr);
        let shook = outcome(handshake_future(fd, "127.0.0.1", 10_000));
        assert_eq!((shook.status, shook.message.as_str()), (OK, ""));
        let (seen, ()) = served.join().expect("server").expect("server's handshake");
        assert_eq!(seen.version, Some(ProtocolVersion::TLSv1_2));
        assert_eq!(seen.alpn.as_deref(), Some(&b"http/1.1"[..]));
        close(fd);
    }

    /// A second handshake to the same server name on this thread resumes the
    /// first's session, once the first has read the server's tickets.
    #[test]
    fn a_second_handshake_to_the_same_server_is_resumed() {
        trust_the_test_ca();
        let config = server_config("server", &both_versions());
        let mut kinds = Vec::new();
        for _ in 0..2 {
            let (addr, served) = tls_server(Arc::clone(&config), |conn, tcp| {
                send(conn, tcp, b"hi");
                read_to_end(conn, tcp).map(|_| ()).map_err(|(_, why)| why)
            });
            let fd = connect(addr);
            let shook = outcome(handshake_future(fd, "localhost", 10_000));
            assert_eq!((shook.status, shook.message.as_str()), (OK, ""));
            kinds.push(
                with_tls(fd, |tls| tls.conn_for_test().handshake_kind()).expect("a TLS entry"),
            );
            let got = read(fd, 64);
            assert_eq!((got.status, got.bytes.as_slice()), (OK, &b"hi"[..]));
            close(fd);
            let (_, clean) = served.join().expect("server").expect("server's handshake");
            assert_eq!(clean, Ok(()));
        }
        assert_eq!(
            kinds,
            [Some(HandshakeKind::Full), Some(HandshakeKind::Resumed)]
        );
    }

    /// A server that never answers: `TIMED_OUT` at a 50 ms deadline, never
    /// before it, twenty times; the descriptor then closes, and the server
    /// reads the end. `ms` of 0 gives up at the first park; below 0 parks
    /// with no deadline.
    #[test]
    fn a_silent_server_times_the_handshake_out_never_before_its_deadline() {
        for _ in 0..20 {
            let (addr, served) = plain_server(|mut tcp| {
                let mut all = Vec::new();
                tcp.read_to_end(&mut all).map(|_| all.len())
            });
            let fd = connect(addr);
            let started = Instant::now();
            let shook = outcome(handshake_future(fd, "127.0.0.1", 50));
            let took = started.elapsed();
            assert_eq!(
                (shook.status, shook.message.as_str()),
                (TIMED_OUT, "the TLS handshake took longer than its deadline")
            );
            assert!(took >= Duration::from_millis(50), "early: {took:?}");
            assert!(took < Duration::from_secs(5), "late: {took:?}");
            close(fd);
            assert_eq!(entry_kind_for_test(fd), "none");
            let read = served
                .join()
                .expect("server")
                .expect("the server reads the end");
            assert!(read > 0, "the server read the ClientHello before the end");
        }
        let (addr, held) = plain_server(|tcp| {
            std::thread::sleep(Duration::from_millis(500));
            drop(tcp);
        });
        let fd = connect(addr);
        let at_once = outcome(handshake_future(fd, "127.0.0.1", 0));
        assert_eq!(
            (at_once.status, at_once.message.as_str()),
            (TIMED_OUT, "the TLS handshake took longer than its deadline"),
            "0 gives up at the first park"
        );
        close(fd);
        let _ = held.join();
        let (addr, held) = plain_server(|tcp| {
            std::thread::sleep(Duration::from_millis(500));
            drop(tcp);
        });
        let fd = connect(addr);
        let fut = handshake_future(fd, "127.0.0.1", -1);
        assert_eq!(
            poll_once_staging(fut),
            Some(None),
            "below 0: no deadline in the park"
        );
        close(fd);
        let _ = held.join();
    }

    /// One poll by hand; the deadline of the park it staged, if it staged one.
    fn poll_once_staging(fut: *mut u8) -> Option<Option<Instant>> {
        let (poll, state) = poll_fn_and_state(fut);
        let staged = with_test_current(0, || {
            // SAFETY: as in `drive_by_hand`.
            let _ = unsafe { poll(state, std::ptr::null_mut()) };
            crate::task::staged_io_for_test()
        });
        pump();
        staged.map(|(_, _, deadline)| deadline)
    }

    /// The failures, each with its status and message: an unknown issuer, a
    /// wrong name, an expired leaf (the start of its message alone, the rest
    /// carrying the time), a plain-text server, an end after the
    /// ClientHello. The entry stays for the caller to close.
    #[test]
    fn each_handshake_failure_has_its_status_and_words() {
        trust_the_test_ca();
        let cases: [(&str, &str, i64, &str); 3] = [
            (
                "untrusted",
                "127.0.0.1",
                INVALID_DATA,
                "invalid peer certificate: UnknownIssuer",
            ),
            (
                "wrong-name",
                "localhost",
                INVALID_DATA,
                "invalid peer certificate: certificate not valid for name \"localhost\"; \
                 certificate is only valid for DnsName(\"example.test\")",
            ),
            (
                "expired",
                "127.0.0.1",
                INVALID_DATA,
                "invalid peer certificate: certificate expired",
            ),
        ];
        for (leaf, host, status, words) in cases {
            let (addr, served) = tls_server(server_config(leaf, &both_versions()), |_, _| ());
            let fd = connect(addr);
            let shook = outcome(handshake_future(fd, host, 10_000));
            assert_eq!(shook.status, status, "{leaf}: {}", shook.message);
            assert!(
                shook.message.starts_with(words),
                "{leaf}: {}",
                shook.message
            );
            assert_eq!(
                entry_kind_for_test(fd),
                "tls",
                "{leaf}: left for the caller"
            );
            close(fd);
            assert!(
                served.join().expect("server").is_err(),
                "{leaf}: the server saw the alert"
            );
        }

        let (addr, served) = plain_server(|mut tcp| {
            let mut hello = [0u8; 512];
            let _ = tcp.read(&mut hello);
            let _ = tcp.write_all(b"HTTP/1.1 200 OK\r\ncontent-length: 2\r\n\r\nhi");
            let mut rest = Vec::new();
            tcp.read_to_end(&mut rest).is_ok()
        });
        let fd = connect(addr);
        let shook = outcome(handshake_future(fd, "127.0.0.1", 10_000));
        assert_eq!(
            (shook.status, shook.message.as_str()),
            (
                INVALID_DATA,
                "received corrupt message of type InvalidContentType"
            )
        );
        close(fd);
        assert!(
            served.join().expect("server"),
            "the plain server read to the client's close"
        );

        let (addr, served) = plain_server(|mut tcp| {
            // The whole ClientHello record, so that the close leaves nothing
            // unread to turn the end into a reset.
            let mut header = [0u8; 5];
            let mut body = vec![0u8; 0];
            let whole = tcp.read_exact(&mut header).is_ok() && {
                body.resize(usize::from(u16::from_be_bytes([header[3], header[4]])), 0);
                tcp.read_exact(&mut body).is_ok()
            };
            whole && header[0] == 22
        });
        let fd = connect(addr);
        let shook = outcome(handshake_future(fd, "127.0.0.1", 10_000));
        assert_eq!(
            (shook.status, shook.message.as_str()),
            (OTHER, "the connection closed during the TLS handshake")
        );
        assert!(
            served.join().expect("server"),
            "the server read the ClientHello"
        );
        close(fd);
    }

    /// Without the test roots, the bundled roots alone do not trust the test
    /// CA: `UnknownIssuer`.
    #[test]
    fn without_the_test_roots_the_test_ca_is_an_unknown_issuer() {
        set_test_roots_for_test(None);
        let (addr, served) = tls_server(server_config("server", &both_versions()), |_, _| ());
        let fd = connect(addr);
        let shook = outcome(handshake_future(fd, "localhost", 10_000));
        assert_eq!(
            (shook.status, shook.message.as_str()),
            (INVALID_DATA, "invalid peer certificate: UnknownIssuer")
        );
        close(fd);
        assert!(served.join().expect("server").is_err());
    }

    /// A descriptor that is not a plain stream -- absent, a listener, or a
    /// TLS entry already -- is "socket is not open" (R25).
    #[test]
    fn a_handshake_on_what_is_not_a_plain_stream_is_socket_is_not_open() {
        let absent = outcome(handshake_future(999_999, "localhost", 1_000));
        assert_eq!(
            (absent.status, absent.message.as_str()),
            (OTHER, "socket is not open")
        );

        let listener = with_test_current(0, || {
            // SAFETY: a live string `gc_str` just made.
            assert_eq!(
                unsafe { nova_rt_net_listen(crate::gc_str("127.0.0.1:0")) },
                OK
            );
            count_of(&taken(Slot::Buffer))
        });
        assert_eq!(entry_kind_for_test(listener), "listener");
        let refused = outcome(handshake_future(listener, "localhost", 1_000));
        assert_eq!(
            (refused.status, refused.message.as_str()),
            (OTHER, "socket is not open")
        );
        assert_eq!(entry_kind_for_test(listener), "listener");
        close(listener);

        let (fd, served) = shaken("localhost", |_, _| ());
        let again = outcome(handshake_future(fd, "localhost", 1_000));
        assert_eq!(
            (again.status, again.message.as_str()),
            (OTHER, "socket is not open")
        );
        close(fd);
        let _ = served.join();
    }

    /// `ServerName`: a name, two addresses, and a name `rustls` refuses, with
    /// no socket at all.
    #[test]
    fn a_host_is_a_name_or_an_address_and_a_bad_one_is_invalid_dns_name() {
        assert!(matches!(
            server_name_of("localhost"),
            Ok(ServerName::DnsName(_))
        ));
        assert!(matches!(
            server_name_of("127.0.0.1"),
            Ok(ServerName::IpAddress(_))
        ));
        assert!(matches!(
            server_name_of("::1"),
            Ok(ServerName::IpAddress(_))
        ));
        let refused = with_test_current(0, || {
            let status = server_name_of("a..b").err();
            (status, taken(Slot::Message))
        });
        assert_eq!(refused, (Some(INVALID_DATA), b"invalid dns name".to_vec()));
    }

    // -----------------------------------------------------------------------
    // Reads.
    // -----------------------------------------------------------------------

    /// Two reads of 4 bytes from one record of 10: the second is served from
    /// the session's plaintext on its first poll, with no park, the server
    /// having sent nothing more.
    #[test]
    fn two_reads_of_4_from_one_record_of_10_the_second_with_no_park() {
        let (go, wait) = mpsc::channel::<()>();
        let (fd, served) = shaken("127.0.0.1", move |conn, tcp| {
            send(conn, tcp, b"0123456789");
            let _ = wait.recv_timeout(Duration::from_secs(20));
        });
        let first = read(fd, 4);
        assert_eq!((first.status, first.bytes.as_slice()), (OK, &b"0123"[..]));
        // SAFETY: no pointer argument.
        let second = unsafe { nova_rt_net_read_future(fd, 4) };
        assert_eq!(
            poll_once(second),
            POLL_READY,
            "the session's plaintext, no park"
        );
        let rest = with_test_current(0, || taken(Slot::Buffer));
        assert_eq!(rest, b"4567");
        let _ = go.send(());
        close(fd);
        let _ = served.join();
    }

    /// A read flushes what the session holds before it reads: plaintext
    /// queued by the test and not flushed reaches the server, whose echo the
    /// read then returns.
    #[test]
    fn a_read_flushes_what_the_session_holds_before_it_reads() {
        let (fd, served) = shaken("127.0.0.1", |conn, tcp| {
            let mut got = Vec::new();
            let mut buf = [0u8; 16];
            while got.len() < 4 {
                if let Ok(n) = conn.reader().read(&mut buf) {
                    got.extend_from_slice(&buf[..n]);
                    continue;
                }
                if conn.read_tls(tcp).is_err() || conn.process_new_packets().is_err() {
                    return got;
                }
            }
            send(conn, tcp, &got);
            got
        });
        with_tls(fd, |tls| {
            tls.conn_for_test()
                .writer()
                .write_all(b"ping")
                .expect("queue")
        })
        .expect("a TLS entry");
        // SAFETY: no pointer argument.
        let echo = outcome(unsafe { nova_rt_net_read_timeout_future(fd, 64, 5_000) });
        assert_eq!(
            (echo.status, echo.bytes.as_slice()),
            (OK, &b"ping"[..]),
            "{}",
            echo.message
        );
        close(fd);
        let (_, got) = served.join().expect("server").expect("server's handshake");
        assert_eq!(got, b"ping");
    }

    /// The server's `close_notify` and then the end: the bytes, then an
    /// empty read, the end of the stream.
    #[test]
    fn close_notify_and_then_the_end_is_an_empty_read() {
        let (fd, served) = shaken("127.0.0.1", |conn, tcp| {
            send(conn, tcp, b"abc");
            conn.send_close_notify();
            while conn.wants_write() {
                let _ = conn.write_tls(tcp);
            }
        });
        served.join().expect("server").expect("server's handshake");
        let bytes = read(fd, 64);
        assert_eq!((bytes.status, bytes.bytes.as_slice()), (OK, &b"abc"[..]));
        let end = read(fd, 64);
        assert_eq!(
            (end.status, end.bytes.len(), end.message.as_str()),
            (OK, 0, "")
        );
        close(fd);
    }

    /// The end with no `close_notify` and no bytes before it: `INVALID_DATA`,
    /// in the runtime's words.
    #[test]
    fn the_end_alone_is_invalid_data_in_the_runtimes_words() {
        let (fd, served) = shaken("127.0.0.1", |_, _| ());
        served.join().expect("server").expect("server's handshake");
        let end = read(fd, 64);
        assert_eq!(
            (end.status, end.message.as_str()),
            (
                INVALID_DATA,
                "the connection closed without TLS close_notify"
            )
        );
        close(fd);
    }

    /// The bytes a `content-length` gives, then the end without
    /// `close_notify`, both already arrived: the bytes first, the error only
    /// on a further read.
    #[test]
    fn bytes_before_an_end_without_close_notify_come_first() {
        let (fd, served) = shaken("127.0.0.1", |conn, tcp| send(conn, tcp, b"hello"));
        served.join().expect("server").expect("server's handshake");
        let bytes = read(fd, 5);
        assert_eq!((bytes.status, bytes.bytes.as_slice()), (OK, &b"hello"[..]));
        let end = read(fd, 5);
        assert_eq!(
            (end.status, end.message.as_str()),
            (
                INVALID_DATA,
                "the connection closed without TLS close_notify"
            )
        );
        close(fd);
    }

    /// A TLS 1.3 server that, once its handshake is done, sends session
    /// tickets without end and no application data, until its peer is gone
    /// or 60 s have passed: each a `NewSessionTicket` record sealed with
    /// the server's own traffic key, which `rustls` hands out once the
    /// session has nothing left to send. Its count of tickets sent.
    fn endless_tickets_server() -> (SocketAddr, JoinHandle<Result<u64, String>>) {
        let mut config = ticketless_server_config();
        Arc::get_mut(&mut config)
            .expect("a fresh configuration")
            .enable_secret_extraction = true;
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        let addr = listener.local_addr().expect("local_addr");
        let served = std::thread::spawn(move || {
            let (mut tcp, _) = listener.accept().map_err(|e| e.to_string())?;
            let _ = tcp.set_read_timeout(Some(Duration::from_secs(20)));
            let _ = tcp.set_write_timeout(Some(Duration::from_secs(20)));
            let mut conn = ServerConnection::new(config).map_err(|e| e.to_string())?;
            while conn.is_handshaking() {
                conn.complete_io(&mut tcp).map_err(|e| e.to_string())?;
            }
            while conn.wants_write() {
                conn.write_tls(&mut tcp).map_err(|e| e.to_string())?;
            }
            let Some(SupportedCipherSuite::Tls13(suite)) = conn.negotiated_cipher_suite() else {
                return Err("not TLS 1.3".to_string());
            };
            let secrets = conn
                .dangerous_extract_secrets()
                .map_err(|e| e.to_string())?;
            let (mut seq, (key, iv)) = match secrets.tx {
                (seq, ConnectionTrafficSecrets::Aes128Gcm { key, iv })
                | (seq, ConnectionTrafficSecrets::Aes256Gcm { key, iv })
                | (seq, ConnectionTrafficSecrets::Chacha20Poly1305 { key, iv }) => (seq, (key, iv)),
                _ => return Err("an AEAD this test does not know".to_string()),
            };
            let mut seal = suite.aead_alg.encrypter(key, iv);
            // A NewSessionTicket of 46 bytes: a lifetime of 3600 s, an
            // age_add of 0, a nonce of one byte, a ticket of 32 and no
            // extensions.
            let mut ticket = vec![4, 0, 0, 46];
            ticket.extend_from_slice(&3600u32.to_be_bytes());
            ticket.extend_from_slice(&[0, 0, 0, 0, 1, 0, 0, 32]);
            ticket.extend_from_slice(&[7; 32]);
            ticket.extend_from_slice(&[0, 0]);
            let give_up = Instant::now() + Duration::from_secs(60);
            let mut sent = 0u64;
            while Instant::now() < give_up {
                let mut records = Vec::new();
                for _ in 0..64 {
                    let message = OutboundPlainMessage {
                        typ: ContentType::Handshake,
                        version: ProtocolVersion::TLSv1_3,
                        payload: OutboundChunks::Single(&ticket),
                    };
                    let sealed = seal.encrypt(message, seq).map_err(|e| e.to_string())?;
                    records.extend_from_slice(&sealed.encode());
                    seq += 1;
                }
                if tcp.write_all(&records).is_err() {
                    break;
                }
                sent += 64;
            }
            Ok(sent)
        });
        (addr, served)
    }

    /// A server that sends session tickets without end and no application
    /// data: a read with a 50 ms deadline is `TIMED_OUT` at it, the tickets
    /// read and processed meanwhile, never one poll spinning on them past
    /// the deadline (ADR 0068 §15, the review's second finding). Run on a
    /// thread of its own, so a read that spins fails this test rather than
    /// hanging it.
    #[test]
    fn tickets_without_end_leave_a_read_its_deadline() {
        let (done, finished) = mpsc::channel();
        std::thread::spawn(move || {
            trust_the_test_ca();
            let (addr, served) = endless_tickets_server();
            let fd = connect(addr);
            let shook = outcome(handshake_future(fd, "127.0.0.1", 10_000));
            assert_eq!((shook.status, shook.message.as_str()), (OK, ""));
            let started = Instant::now();
            // SAFETY: no pointer argument.
            let read = outcome(unsafe { nova_rt_net_read_timeout_future(fd, 64, 50) });
            let took = started.elapsed();
            let tickets = with_tls(fd, |tls| tls.conn_for_test().tls13_tickets_received());
            close(fd);
            let sent = served.join().expect("server");
            let _ = done.send((read.status, read.message, took, tickets, sent));
        });
        let (status, message, took, tickets, sent) = finished
            .recv_timeout(Duration::from_secs(20))
            .expect("the read returned within 20 s");
        assert_eq!(
            (status, message.as_str()),
            (
                TIMED_OUT,
                "read_timeout: the deadline passed before any data was available"
            )
        );
        assert!(took < Duration::from_secs(5), "the read took {took:?}");
        assert!(sent.is_ok(), "the server: {sent:?}");
        assert!(
            tickets.is_some_and(|n| n >= 100),
            "tickets read: {tickets:?}"
        );
    }

    // -----------------------------------------------------------------------
    // Writes.
    // -----------------------------------------------------------------------

    /// A server that reads late: the client writes until a write parks, the
    /// server then starts reading, and the client goes on to 1 MiB at least.
    /// The counts add up to exactly what the server received before the
    /// client's `close_notify`, so no poll queued its bytes twice.
    #[test]
    fn a_large_write_to_a_server_that_reads_late_queues_each_byte_once() {
        let (go, wait) = mpsc::channel::<()>();
        let (fd, served) = shaken_by(ticketless_server_config(), "127.0.0.1", move |conn, tcp| {
            let _ = wait.recv_timeout(Duration::from_secs(20));
            read_to_end(conn, tcp)
                .map(|got| got.len())
                .map_err(|(got, why)| (got.len(), why))
        });
        let data = vec![7u8; 1 << 20];
        let mut sent = 0i64;
        let mut parks = 0usize;
        while sent < (1 << 20) || parks == 0 {
            assert!(sent < (256 << 20), "256 MiB written and no write parked");
            let driven = drive_by_hand(write_future(fd, &data), || {
                let _ = go.send(());
            });
            assert_eq!(driven.status, OK, "{}", driven.message);
            parks += driven.parks.len();
            let count = count_of(&driven.bytes);
            assert!(count > 0);
            sent += count;
        }
        close(fd);
        let (_, received) = served.join().expect("server").expect("server's handshake");
        assert_eq!(received, Ok(sent as usize), "{parks} parks");
    }

    /// A write is done with nothing left to flush: its bytes have reached
    /// the socket.
    #[test]
    fn a_write_is_done_with_nothing_left_to_flush() {
        let (fd, served) = shaken_by(ticketless_server_config(), "127.0.0.1", |conn, tcp| {
            read_to_end(conn, tcp)
        });
        let wrote = outcome(write_future(fd, b"hello"));
        assert_eq!((wrote.status, count_of(&wrote.bytes)), (OK, 5));
        assert_eq!(
            with_tls(fd, |tls| tls.conn_for_test().wants_write()),
            Some(false)
        );
        close(fd);
        let (_, got) = served.join().expect("server").expect("server's handshake");
        assert_eq!(got.map_err(|(_, why)| why), Ok(b"hello".to_vec()));
    }

    // -----------------------------------------------------------------------
    // Close.
    // -----------------------------------------------------------------------

    /// Close sends `close_notify`: the server reads a clean end. A second
    /// close finds nothing and is still `OK`.
    #[test]
    fn close_sends_close_notify_and_the_server_reads_a_clean_end() {
        let (fd, served) = shaken_by(ticketless_server_config(), "127.0.0.1", |conn, tcp| {
            read_to_end(conn, tcp)
        });
        close(fd);
        assert_eq!(entry_kind_for_test(fd), "none");
        close(fd);
        let (_, got) = served.join().expect("server").expect("server's handshake");
        assert_eq!(got.map_err(|(_, why)| why), Ok(Vec::new()));
    }

    /// Close returns at once against a server that never reads, with records
    /// still waiting for the socket: one attempt, never a wait. The client
    /// writes until a write has stayed parked for 200 ms, so the socket has
    /// no room left for what the session holds: a first refusal alone can
    /// pass, the kernel making room again a moment later. On Unix the
    /// client's send buffer and the server's receive buffer are set small
    /// first (H34), so what the two can hold is far less than what the
    /// session holds, and no room the kernel makes again lets a close that
    /// waits finish, as it once did with the system's sizes (ADR 0068 §15).
    /// Run on a thread of its own, so a close that waits fails this test
    /// rather than hanging it.
    #[test]
    fn close_returns_at_once_against_a_server_that_never_reads() {
        let (done, finished) = mpsc::channel();
        std::thread::spawn(move || {
            let (stop, hold) = mpsc::channel::<()>();
            let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
            #[cfg(unix)]
            shrink_for_test(&listener, libc::SO_RCVBUF);
            let config = server_config("server", &both_versions());
            let (addr, served) = tls_server_on(listener, config, Duration::ZERO, move |_, _| {
                let _ = hold.recv_timeout(Duration::from_secs(30));
            });
            trust_the_test_ca();
            let tcp = TcpStream::connect(addr).expect("connect");
            #[cfg(unix)]
            shrink_for_test(&tcp, libc::SO_SNDBUF);
            let fd = register_stream_for_test(tcp);
            let shook = outcome(handshake_future(fd, "127.0.0.1", 10_000));
            assert_eq!((shook.status, shook.message.as_str()), (OK, ""));
            let data = vec![7u8; 1 << 20];
            let give_up = Instant::now() + Duration::from_secs(10);
            let mut fut = write_future(fd, &data);
            let mut parked_since: Option<Instant> = None;
            loop {
                assert!(Instant::now() < give_up, "the socket never stayed full");
                if poll_once(fut) == POLL_READY {
                    with_test_current(0, || taken(Slot::Buffer));
                    fut = write_future(fd, &data);
                    parked_since = None;
                    continue;
                }
                let since = *parked_since.get_or_insert_with(Instant::now);
                if since.elapsed() >= Duration::from_millis(200) {
                    break;
                }
                std::thread::sleep(Duration::from_millis(20));
            }
            assert_eq!(
                with_tls(fd, |tls| tls.conn_for_test().wants_write()),
                Some(true)
            );
            let started = Instant::now();
            close(fd);
            let took = started.elapsed();
            let _ = stop.send(());
            let _ = served.join();
            let _ = done.send(took);
        });
        let took = finished
            .recv_timeout(Duration::from_secs(20))
            .expect("close returned within 20 s");
        assert!(took < Duration::from_secs(1), "close took {took:?}");
    }

    /// Test-only, Unix: `socket`'s buffer `option`, `SO_SNDBUF` or
    /// `SO_RCVBUF`, set to 4 KiB (Linux doubles it and keeps it from
    /// growing), for a test that needs a socket to stay full (H34). A
    /// listener's passes to the connections it accepts.
    #[cfg(unix)]
    fn shrink_for_test(socket: &impl std::os::unix::io::AsRawFd, option: libc::c_int) {
        let size: libc::c_int = 4096;
        // SAFETY: a live socket's descriptor, a `SOL_SOCKET` option that
        // takes an `int`, and a pointer to one with its size, read during the
        // call alone.
        let rc = unsafe {
            libc::setsockopt(
                socket.as_raw_fd(),
                libc::SOL_SOCKET,
                option,
                std::ptr::addr_of!(size).cast(),
                std::mem::size_of::<libc::c_int>() as libc::socklen_t,
            )
        };
        assert_eq!(rc, 0, "setsockopt: {}", std::io::Error::last_os_error());
    }

    // -----------------------------------------------------------------------
    // The configuration.
    // -----------------------------------------------------------------------

    /// Built once a thread: each kind of peer gets the same configuration
    /// every time.
    #[test]
    fn the_configuration_is_built_once_a_thread() {
        trust_the_test_ca();
        let loopback: IpAddr = "127.0.0.1".parse().expect("an address");
        let remote: IpAddr = "192.0.2.1".parse().expect("an address");
        let first = config_for(loopback).expect("the loopback configuration");
        assert!(Arc::ptr_eq(&first, &config_for(loopback).expect("again")));
        let bundled = config_for(remote).expect("the bundled configuration");
        assert!(Arc::ptr_eq(&bundled, &config_for(remote).expect("again")));
        assert_eq!(bundled.alpn_protocols, [b"http/1.1".to_vec()]);
    }

    /// A loopback peer, of either family, gets the test roots'
    /// configuration, and any other peer the bundled one: a function of the
    /// address alone. Unset, loopback peers get the bundled one too.
    #[test]
    fn a_loopback_peer_gets_the_test_roots_and_any_other_peer_the_bundled_roots() {
        trust_the_test_ca();
        let bundled = bundled_config().expect("the bundled configuration");
        let test = config_for("127.0.0.1".parse().expect("an address")).expect("test roots");
        assert!(
            !Arc::ptr_eq(&test, &bundled),
            "the test roots make a second configuration"
        );
        for peer in ["127.0.0.1", "127.1.2.3", "::1"] {
            let config = config_for(peer.parse().expect("an address")).expect(peer);
            assert!(Arc::ptr_eq(&config, &test), "{peer} is a loopback peer");
        }
        for peer in ["192.0.2.1", "2001:db8::1", "10.0.0.1", "::ffff:127.0.0.1"] {
            let config = config_for(peer.parse().expect("an address")).expect(peer);
            assert!(
                Arc::ptr_eq(&config, &bundled),
                "{peer} is not a loopback peer"
            );
        }
        std::thread::spawn(|| {
            set_test_roots_for_test(None);
            let bundled = bundled_config().expect("the bundled configuration");
            let loopback = config_for("127.0.0.1".parse().expect("an address")).expect("bundled");
            assert!(Arc::ptr_eq(&loopback, &bundled), "unset: the bundled roots");
        })
        .join()
        .expect("the unset thread");
    }

    /// A test-roots file that cannot be used fails every loopback handshake
    /// on its thread, `OTHER`, naming the variable and why; other peers are
    /// unaffected. Each file on a thread of its own, as each thread reads
    /// the variable once.
    #[test]
    fn a_test_roots_file_that_cannot_be_used_names_the_variable_and_why() {
        let dir = std::env::temp_dir();
        let garbage = dir.join("nova-https-test-garbage.pem");
        std::fs::write(&garbage, b"\x00\x01 not PEM at all \xff").expect("write");
        let broken = dir.join("nova-https-test-broken.pem");
        std::fs::write(
            &broken,
            "-----BEGIN CERTIFICATE-----\n!!!!\n-----END CERTIFICATE-----\n",
        )
        .expect("write");
        let missing = dir.join("nova-https-test-missing.pem");
        let _ = std::fs::remove_file(&missing);
        let cases = [
            (
                missing.clone(),
                "cannot read ".to_string() + &missing.to_string_lossy() + ": ",
            ),
            (
                tls_file("server-key.pem"),
                tls_file("server-key.pem").to_string_lossy().into_owned() + " holds no certificate",
            ),
            (
                garbage.clone(),
                garbage.to_string_lossy().into_owned() + " holds no certificate",
            ),
            (broken.clone(), "base64 decode error".to_string()),
        ];
        for (path, why) in cases {
            std::thread::spawn(move || {
                set_test_roots_for_test(Some(&path));
                let refused = config_for("127.0.0.1".parse().expect("an address"))
                    .expect_err("an unusable file");
                let expected = format!("NOVA_TEST_TLS_ROOTS: {why}");
                assert!(
                    refused.starts_with(&expected),
                    "{refused:?} for {expected:?}"
                );
                assert!(config_for("192.0.2.1".parse().expect("an address")).is_ok());
                let (addr, _served) = plain_server(|tcp| tcp);
                let fd = connect(addr);
                let shook = outcome(handshake_future(fd, "127.0.0.1", 1_000));
                assert_eq!(shook.status, OTHER);
                assert_eq!(shook.message, refused);
                assert_eq!(entry_kind_for_test(fd), "stream", "left for the caller");
                close(fd);
            })
            .join()
            .expect("the case's thread");
        }
        let _ = std::fs::remove_file(&garbage);
        let _ = std::fs::remove_file(&broken);
    }

    // -----------------------------------------------------------------------
    // Panics.
    // -----------------------------------------------------------------------

    /// A step made to panic is a TLS failure: no unwind reaches the caller,
    /// and the entry is gone, its socket closed. In a read, and in a
    /// handshake's first poll.
    #[test]
    fn a_step_made_to_panic_is_a_tls_failure_and_its_entry_is_gone() {
        let (fd, served) = shaken("127.0.0.1", read_to_end);
        set_panic_for_test(true);
        let failed = read(fd, 64);
        set_panic_for_test(false);
        assert_eq!(
            (failed.status, failed.message.as_str()),
            (OTHER, "TLS failed: the TLS library panicked")
        );
        assert_eq!(entry_kind_for_test(fd), "none");
        let (_, got) = served.join().expect("server").expect("server's handshake");
        assert!(got.is_err(), "the socket closed with no close_notify");

        let (addr, _held) = plain_server(|tcp| tcp);
        let fd = connect(addr);
        set_panic_for_test(true);
        let failed = outcome(handshake_future(fd, "127.0.0.1", 1_000));
        set_panic_for_test(false);
        assert_eq!(
            (failed.status, failed.message.as_str()),
            (OTHER, "TLS failed: the TLS library panicked")
        );
        assert_eq!(entry_kind_for_test(fd), "none");
    }

    /// This module's panic-freedom claim, pinned as `net.rs`'s
    /// `no_net_intrinsic_can_panic` pins its own: nothing in this file's
    /// production code may panic outside a `catch_unwind`, since its steps
    /// are reached from a generated poll boundary with no landing pad. Scans
    /// the part before this `mod tests` block; the intrinsic must be in it.
    #[test]
    fn no_tls_intrinsic_can_panic() {
        let source = include_str!("tls.rs");
        let production = source.split("mod tests {").next().unwrap_or(source);
        assert!(
            production.contains("fn nova_rt_net_tls_handshake_future("),
            "the intrinsic must be in the production code this guard scans"
        );
        for needle in [
            ".borrow_mut()",
            ".borrow()",
            "unwrap()",
            ".expect(",
            "panic!",
            "format!",
        ] {
            assert!(
                !production.contains(needle),
                "a TLS intrinsic must not panic: `{needle}` found in this file's \
                 production code, which is reachable from a generated poll \
                 boundary with no landing pad to unwind through"
            );
        }
    }
}
