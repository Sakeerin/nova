//! Name lookups off the executor's thread, for `net.rs`'s two connect
//! futures (spec `docs/superpowers/specs/2026-12-08-phase-6-5a-the-http-client-and-handlers-that-await-design.md`
//! §3.4).
//!
//! # The thread, and why it is sound
//!
//! A host name is looked up on a thread of its own, named `nova-resolve`,
//! with Rust's default stack: it is given the host as an owned `String` and
//! the port, calls `std`'s `(host, port).to_socket_addrs()` -- `getaddrinfo`
//! on each system, as `std`'s own lookup is -- and stores every address, in
//! the order the system gave them, into a slot it shares with the executor,
//! an `Arc<Mutex<Option<io::Result<Vec<SocketAddr>>>>>`. Then it ends.
//!
//! ADR 0009 and ADR 0013 refused threads because the collector's heap and
//! every runtime table are `thread_local!`, so a second thread that saw a
//! Nova object would race the collector. This thread sees none: no Nova
//! pointer crosses either way (an owned `String` and a port in, a
//! `Vec<SocketAddr>` out); it runs only `std`'s lookup and calls nothing in
//! this runtime, so it touches no `thread_local!` of the executor's; it
//! allocates on the Rust heap alone, never through `gc::alloc`; and only the
//! executor's thread reads the answer and turns it into a status, a stash and
//! a socket in its own tables. So no thread but the executor's runs Nova code
//! or touches its heap.
//!
//! # How the waiting task learns the answer
//!
//! By polled deadlines, inside the runtime: a connect whose lookup has no
//! answer yet stages a bare deadline one interval ahead
//! (`task::stage_deadline_park`) and returns pending; woken, it looks again.
//! The interval starts at 1 ms and doubles to 16 ms, never past the
//! connect's own deadline. Nothing new is added to the executor or the
//! poller: a deadline is a wake source the executor already has, and no
//! descriptor joins the poller's set, so its one `#[cfg]` seam does not
//! change. The executor never waits on the slot either: it only ever
//! `try_lock`s it.
//!
//! The thread holds the slot's lock for the whole lookup, so the executor's
//! `try_lock` reads `WouldBlock` while the lookup runs, and **a poisoned
//! slot is exactly the mark of a lookup thread that panicked**: the poll
//! reads it as a failed lookup, `NotFound`, "the lookup failed", rather than
//! panicking itself.
//!
//! # The cap, and abandonment
//!
//! At most [`MAX_LOOKUP_THREADS`] lookup threads are alive at once, counted
//! per executor thread (a program runs one): a count raised before a thread
//! starts and lowered by the thread as it ends, unwinding included. A lookup
//! started at the cap waits, polled the same way, for a thread to end or for
//! its deadline. A thread that cannot be started fails its lookup,
//! `NotFound`, "cannot look up <host>: " and the error.
//!
//! A lookup cannot be cancelled. Past its deadline the connect returns
//! `TimedOut` and leaves it: the thread finishes `getaddrinfo`, stores into a
//! slot nobody reads, and ends, the slot freed with the thread's `Arc`. A
//! program exits without waiting for it.
//!
//! # The table
//!
//! [`LOOKUPS`] maps a connect's id, held in its state object, to an
//! [`Entry`]: the lookup (if any), the deadline, the addresses not yet tried
//! and the socket in progress, a `net.rs` table descriptor. An entry goes when
//! its connect finishes. One whose future was abandoned under `std/time`'s
//! `timeout` is swept by the next connect's start once its deadline has
//! passed ([`sweep`]), and `net.rs` closes its socket in progress. With no
//! deadline (`std/net`'s `connect`) an abandoned entry stays until the
//! program exits, as that connect's socket always has.
//!
//! # `NOVA_TEST_LOOPBACK_ONLY`: lookups but `localhost`'s, and connects outside loopback, off for tests
//!
//! Nova's own tests set this variable on the programs they run, so that no
//! lookup a connect of theirs makes reaches DNS and no connect of theirs
//! leaves the machine (spec
//! `docs/superpowers/specs/2026-12-13-phase-6-6-hardening-design.md`
//! §3.7). `bind`'s own lookup, `TcpListener::bind` in `net.rs`'s
//! `nova_rt_net_listen`, and listeners are outside both rules (spec §10);
//! Nova's fuzz programs bind `127.0.0.1:0`. It is on when set and not
//! empty, as `tls.rs` reads `NOVA_TEST_TLS_ROOTS`; unset or empty, nothing
//! here changes. One function reads it, [`loopback_only`], at each lookup's
//! start and at each address a connect tries, and two rules follow from it:
//!
//! - **The lookup rule,** in [`Entry::poll_lookup`], before a lookup thread
//!   starts or is counted against the cap: a host other than `localhost`
//!   (the whole name, ASCII case aside) fails at once, `NotFound`, `cannot
//!   look up <host>: NOVA_TEST_LOOPBACK_ONLY is set, so only localhost is
//!   looked up`, with no thread, no `getaddrinfo` and no DNS. `localhost`
//!   goes on to the system's lookup as before.
//! - **The connect rule,** [`may_connect_to`], which `net.rs`'s
//!   `open_connect` asks first, before its tests' seam and the socket, for
//!   every address a connect tries, numeric or looked up: an address that
//!   `IpAddr::is_loopback` refuses (anything but `127.0.0.0/8` and `::1`, so
//!   `0.0.0.0`, `::` and `::ffff:127.0.0.1` too) fails, `PermissionDenied`,
//!   `NOVA_TEST_LOOPBACK_ONLY is set, so only loopback addresses are
//!   connected to`, with no socket, no system call and no packet. The words
//!   name no address, as a system's connect error names none: `std/http`
//!   puts `cannot connect to <host>:<port>: ` in front. `PermissionDenied`,
//!   not `ConnectionRefused`, so the rule's refusal never reads as a real
//!   one from a loopback port.
//!
//! In this crate's tests a seam stands in for the variable on the test's
//! thread (`set_loopback_only_for_test`), as `tls.rs`'s does for its own,
//! since the test threads would share the process's environment. **It is not
//! promised**: like every `NOVA_` variable that serves Nova's own tests and
//! tools (`docs/stability.md`), it may change or go without notice, and it is
//! documented here, in ADR 0069 and in the threat model alone, not in the
//! docs that serve programs.
//!
//! # Panic-freedom
//!
//! Everything here but the thread's own body runs inside a connect's poll
//! function, reachable from a generated poll boundary with no landing pad, so
//! nothing in this file's production code may panic:
//! `no_resolve_function_can_panic` holds that the same way `net.rs`'s guard
//! holds its own.

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, VecDeque};
use std::io;
use std::net::{SocketAddr, ToSocketAddrs};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, TryLockError};
use std::time::{Duration, Instant};

/// The most lookup threads alive at once, per executor thread.
pub(crate) const MAX_LOOKUP_THREADS: usize = 8;

/// The first interval a lookup with no answer waits before looking again.
const FIRST_INTERVAL: Duration = Duration::from_millis(1);

/// The longest interval: the first, doubled four times.
const LAST_INTERVAL: Duration = Duration::from_millis(16);

/// A lookup's answer: every address, in the order the system gave them.
type Answer = io::Result<Vec<SocketAddr>>;

/// Where a lookup thread leaves its answer for the executor.
type AnswerSlot = Arc<Mutex<Option<Answer>>>;

/// What a lookup thread calls: `std`'s own lookup in a build, or what a test
/// replaced it with (`set_resolver_for_test`).
#[cfg(not(test))]
type Resolver = fn(&str, u16) -> Answer;

/// What a lookup thread calls, in this crate's tests: shared, so a test's
/// replacement can capture what it needs (a gate to wait at, the addresses
/// to give).
#[cfg(test)]
pub(crate) type Resolver = Arc<dyn Fn(&str, u16) -> Answer + Send + Sync>;

thread_local! {
    /// Connects in progress on this executor thread, by id. `thread_local!`
    /// for the reason `net.rs`'s `SOCKETS` is: only the executor's thread
    /// reads or writes it.
    static LOOKUPS: RefCell<HashMap<i64, Entry>> = RefCell::new(HashMap::new());
    /// Never reused, so a stale id names nothing rather than another
    /// connect's entry.
    static NEXT_ID: Cell<i64> = const { Cell::new(1) };
    /// How many lookup threads this executor thread started are alive: raised
    /// here before a thread starts, lowered by the thread as it ends.
    static ALIVE: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
}

#[cfg(test)]
thread_local! {
    /// How many lookup threads this thread has started, for the tests (a
    /// numeric address must start none).
    static STARTED_FOR_TEST: Cell<usize> = const { Cell::new(0) };
    /// The resolver the next lookup threads call in place of `std`'s, for
    /// the tests.
    static RESOLVER_FOR_TEST: RefCell<Option<Resolver>> = const { RefCell::new(None) };
    /// The tests' seam for `NOVA_TEST_LOOPBACK_ONLY`: `Some` stands in for
    /// the variable on this thread, on or off; `None` reads the variable.
    static LOOPBACK_ONLY_FOR_TEST: Cell<Option<bool>> = const { Cell::new(None) };
}

/// The variable both of the tests' rules read (the module doc's
/// `NOVA_TEST_LOOPBACK_ONLY`).
const LOOPBACK_ONLY_VAR: &str = "NOVA_TEST_LOOPBACK_ONLY";

/// The lookup rule's words, after `cannot look up <host>: `.
const LOOKUP_RULE: &str = "NOVA_TEST_LOOPBACK_ONLY is set, so only localhost is looked up";

/// The connect rule's words, a constant, so the rule formats nothing.
const CONNECT_RULE: &str =
    "NOVA_TEST_LOOPBACK_ONLY is set, so only loopback addresses are connected to";

/// Whether `NOVA_TEST_LOOPBACK_ONLY` is on: set and not empty, as `tls.rs`
/// reads `NOVA_TEST_TLS_ROOTS`; in a test, the seam's when it is set. Read
/// at each lookup's start and at each address a connect tries.
fn loopback_only() -> bool {
    #[cfg(test)]
    if let Some(on) = LOOPBACK_ONLY_FOR_TEST.with(Cell::get) {
        return on;
    }
    matches!(std::env::var_os(LOOPBACK_ONLY_VAR), Some(value) if !value.is_empty())
}

/// The connect rule: with `NOVA_TEST_LOOPBACK_ONLY` on, an address
/// `IpAddr::is_loopback` refuses is `PermissionDenied` with the rule's words;
/// any other, or any at all with the variable off, may be connected to.
/// Asked by `net.rs`'s `open_connect` before its socket, for every address a
/// connect tries.
pub(crate) fn may_connect_to(addr: SocketAddr) -> io::Result<()> {
    if loopback_only() && !addr.ip().is_loopback() {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            CONNECT_RULE,
        ));
    }
    Ok(())
}

/// A connect's address, as its string gives it.
pub(crate) enum Target<'a> {
    /// An address that parses as a socket address: connected at once.
    Numeric(SocketAddr),
    /// A host name and a port: looked up on a thread first.
    Name { host: &'a str, port: u16 },
}

/// What `addr` names: a socket address (`str::parse::<SocketAddr>`, an IPv4
/// address with a port, or an IPv6 one in brackets with a port), or a host
/// and a port, split at the last `:`. `InvalidInput`, which the status map
/// reports as `Other`, for a string with no `:` or a bracketed host that is
/// not an IPv6 address ("invalid socket address"), and for a port that is not
/// a number up to 65,535 ("invalid port value") -- the words `std`'s own
/// parse gives both.
pub(crate) fn target_of(addr: &str) -> io::Result<Target<'_>> {
    if let Ok(numeric) = addr.parse::<SocketAddr>() {
        return Ok(Target::Numeric(numeric));
    }
    let invalid = |what: &str| io::Error::new(io::ErrorKind::InvalidInput, what);
    let Some((host, port)) = addr.rsplit_once(':') else {
        return Err(invalid("invalid socket address"));
    };
    let Ok(port) = port.parse::<u16>() else {
        return Err(invalid("invalid port value"));
    };
    if host.starts_with('[') {
        return Err(invalid("invalid socket address"));
    }
    Ok(Target::Name { host, port })
}

/// A connect in progress: what [`LOOKUPS`] holds for it.
pub(crate) struct Entry {
    /// When the connect gives up, or `None` for `std/net`'s `connect`.
    pub(crate) deadline: Option<Instant>,
    /// The lookup, until it has given its addresses; `None` for a numeric
    /// address.
    lookup: Option<Lookup>,
    /// The addresses not yet tried, in the system's order.
    pub(crate) addrs: VecDeque<SocketAddr>,
    /// The socket in progress, as a `net.rs` table descriptor.
    pub(crate) sock: Option<i64>,
}

/// A name being looked up.
struct Lookup {
    host: String,
    port: u16,
    /// `None` until a thread has started: a lookup started at the cap waits.
    slot: Option<AnswerSlot>,
    /// How long the next wait for the answer is.
    interval: Duration,
}

/// What looking at a lookup found.
pub(crate) enum LookupStep {
    /// The addresses are in the entry's `addrs`: connect to them.
    Found,
    /// The lookup failed, or could not start: `NotFound`, with its message.
    Failed(io::Error),
    /// No answer yet: wake at this instant and look again.
    Wait(Instant),
    /// The deadline passed first.
    TimedOut,
}

impl Entry {
    /// A connect to `addr` itself, with no lookup.
    pub(crate) fn numeric(addr: SocketAddr, deadline: Option<Instant>) -> Entry {
        let mut addrs = VecDeque::new();
        addrs.push_back(addr);
        Entry {
            deadline,
            lookup: None,
            addrs,
            sock: None,
        }
    }

    /// A connect to `host`'s addresses on `port`, which a thread looks up
    /// first, started on the entry's first poll.
    pub(crate) fn named(host: &str, port: u16, deadline: Option<Instant>) -> Entry {
        Entry {
            deadline,
            lookup: Some(Lookup {
                host: host.to_owned(),
                port,
                slot: None,
                interval: FIRST_INTERVAL,
            }),
            addrs: VecDeque::new(),
            sock: None,
        }
    }

    /// Whether this connect still waits for its lookup.
    pub(crate) fn looking_up(&self) -> bool {
        self.lookup.is_some()
    }

    /// Whether the deadline has passed at `now`.
    pub(crate) fn past_deadline(&self, now: Instant) -> bool {
        matches!(self.deadline, Some(at) if now >= at)
    }

    /// Look at the lookup once: start its thread if none has started and the
    /// cap allows, take its answer if there is one, and otherwise say when to
    /// look again, or that the deadline has passed. An answer that arrived by
    /// the deadline is taken, even if this look comes after it.
    pub(crate) fn poll_lookup(&mut self, now: Instant) -> LookupStep {
        let deadline = self.deadline;
        let Some(lookup) = self.lookup.as_mut() else {
            return LookupStep::Found;
        };
        // The lookup rule of `NOVA_TEST_LOOPBACK_ONLY` (the module doc), at
        // the lookup's start: before a thread starts or is counted.
        if lookup.slot.is_none()
            && loopback_only()
            && !lookup.host.eq_ignore_ascii_case("localhost")
        {
            return LookupStep::Failed(cannot_look_up(&lookup.host, LOOKUP_RULE));
        }
        if lookup.slot.is_none() && alive() < MAX_LOOKUP_THREADS {
            match start(&lookup.host, lookup.port) {
                Ok(slot) => lookup.slot = Some(slot),
                Err(e) => return LookupStep::Failed(cannot_look_up(&lookup.host, &e.to_string())),
            }
        }
        let answer = match &lookup.slot {
            Some(slot) => match slot.try_lock() {
                Ok(mut held) => held.take(),
                Err(TryLockError::WouldBlock) => None,
                Err(TryLockError::Poisoned(_)) => Some(Err(io::Error::other("the lookup failed"))),
            },
            None => None,
        };
        match answer {
            Some(Ok(addrs)) if !addrs.is_empty() => {
                self.addrs = addrs.into();
                self.lookup = None;
                LookupStep::Found
            }
            Some(Ok(_)) => LookupStep::Failed(cannot_look_up(&lookup.host, "no addresses found")),
            Some(Err(e)) => LookupStep::Failed(cannot_look_up(&lookup.host, &e.to_string())),
            None if matches!(deadline, Some(at) if now >= at) => LookupStep::TimedOut,
            None => {
                let at = next_wake(now, lookup.interval, deadline);
                lookup.interval = lookup.interval.saturating_mul(2).min(LAST_INTERVAL);
                LookupStep::Wait(at)
            }
        }
    }

    /// Whether this entry's lookup waits at the cap, no thread started yet.
    #[cfg(test)]
    fn waiting_at_the_cap(&self) -> bool {
        matches!(&self.lookup, Some(lookup) if lookup.slot.is_none())
    }
}

/// When to look again: `interval` from `now`, but never past `deadline`.
fn next_wake(now: Instant, interval: Duration, deadline: Option<Instant>) -> Instant {
    let at = now.checked_add(interval).unwrap_or(now);
    match deadline {
        Some(deadline) if deadline < at => deadline,
        _ => at,
    }
}

/// A failed lookup's error: `NotFound`, "cannot look up <host>: " and why.
fn cannot_look_up(host: &str, why: &str) -> io::Error {
    let mut message = String::with_capacity(host.len() + why.len() + 18);
    message.push_str("cannot look up ");
    message.push_str(host);
    message.push_str(": ");
    message.push_str(why);
    io::Error::new(io::ErrorKind::NotFound, message)
}

/// How many lookup threads this executor thread started are alive.
fn alive() -> usize {
    ALIVE.with(|alive| alive.load(Ordering::Acquire))
}

/// Lowers the count of live lookup threads when the thread holding it ends,
/// unwinding included, so a thread that panicked does not hold a place under
/// the cap for ever.
struct Alive(Arc<AtomicUsize>);

impl Drop for Alive {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::AcqRel);
    }
}

/// `std`'s own lookup: every address `getaddrinfo` gives `host` on `port`, in
/// its order.
fn system_lookup(host: &str, port: u16) -> Answer {
    (host, port).to_socket_addrs().map(|addrs| addrs.collect())
}

/// What the next lookup thread calls.
#[cfg(not(test))]
fn resolver() -> Resolver {
    system_lookup
}

/// What the next lookup thread calls: a test's replacement if it set one.
#[cfg(test)]
fn resolver() -> Resolver {
    RESOLVER_FOR_TEST
        .with(|r| r.try_borrow().ok().and_then(|r| r.clone()))
        .unwrap_or_else(|| Arc::new(system_lookup))
}

/// Start a lookup thread for `host` on `port`, counted against the cap, and
/// return the slot it will answer in. The thread takes the slot's lock before
/// it looks up and holds it until it has stored the answer, so a panic in the
/// lookup poisons the slot. `Err` if the thread could not be started.
fn start(host: &str, port: u16) -> io::Result<AnswerSlot> {
    let count = ALIVE.with(Arc::clone);
    count.fetch_add(1, Ordering::AcqRel);
    let slot: AnswerSlot = Arc::new(Mutex::new(None));
    let theirs = Arc::clone(&slot);
    let theirs_count = Arc::clone(&count);
    let host = host.to_owned();
    let lookup = resolver();
    let spawned = std::thread::Builder::new()
        .name(String::from("nova-resolve"))
        .spawn(move || {
            let _alive = Alive(theirs_count);
            let Ok(mut answer) = theirs.lock() else {
                return;
            };
            *answer = Some(lookup(&host, port));
        });
    match spawned {
        Ok(_detached) => {
            #[cfg(test)]
            STARTED_FOR_TEST.with(|n| n.set(n.get() + 1));
            Ok(slot)
        }
        Err(e) => {
            count.fetch_sub(1, Ordering::AcqRel);
            Err(e)
        }
    }
}

/// Run `f` on this thread's table, with the fallible borrow every runtime
/// table here takes: a `RefCell` failure would otherwise cross a generated
/// poll boundary.
fn with_lookups<R>(f: impl FnOnce(&mut HashMap<i64, Entry>) -> R) -> R {
    LOOKUPS.with(|table| {
        let Ok(mut table) = table.try_borrow_mut() else {
            crate::task::abort_with("nova_rt_resolve: the lookup table is already borrowed")
        };
        f(&mut table)
    })
}

/// Put `entry` in the table under a fresh id, and return the id.
pub(crate) fn insert(entry: Entry) -> i64 {
    let id = NEXT_ID.with(|next| {
        let id = next.get();
        next.set(id + 1);
        id
    });
    with_lookups(|table| table.insert(id, entry));
    id
}

/// Take entry `id` out of the table for one poll; `None` if it is gone,
/// swept past its deadline.
pub(crate) fn take(id: i64) -> Option<Entry> {
    with_lookups(|table| table.remove(&id))
}

/// Put entry `id` back after a poll that left its connect pending.
pub(crate) fn put_back(id: i64, entry: Entry) {
    with_lookups(|table| table.insert(id, entry));
}

/// Remove every entry whose deadline has passed at `now`, and return their
/// sockets in progress for `net.rs` to close. Run at each connect's start.
///
/// **Closing such a socket cannot pull it from under a task that still waits
/// on it.** A connect parks with a wake no later than its entry's deadline,
/// and the executor wakes every task whose deadline has passed after each
/// poll, before it next waits on any socket; so a task whose entry this
/// sweeps is already queued, or is queued as soon as the poll running now
/// returns. Polled, it finds its entry gone, which can only mean its deadline
/// passed, and reports `TimedOut`.
pub(crate) fn sweep(now: Instant) -> Vec<i64> {
    with_lookups(|table| {
        let mut closed = Vec::new();
        table.retain(|_, entry| {
            if !entry.past_deadline(now) {
                return true;
            }
            if let Some(fd) = entry.sock {
                closed.push(fd);
            }
            false
        });
        closed
    })
}

/// Replace the resolver this thread's next lookups call, or with `None` go
/// back to `std`'s.
#[cfg(test)]
pub(crate) fn set_resolver_for_test(resolver: Option<Resolver>) {
    RESOLVER_FOR_TEST.with(|r| {
        if let Ok(mut r) = r.try_borrow_mut() {
            *r = resolver;
        }
    });
}

/// Stand in for `NOVA_TEST_LOOPBACK_ONLY` on this thread, on or off, or with
/// `None` go back to reading the variable.
#[cfg(test)]
pub(crate) fn set_loopback_only_for_test(on: Option<bool>) {
    LOOPBACK_ONLY_FOR_TEST.with(|seam| seam.set(on));
}

/// How many lookup threads this thread has started.
#[cfg(test)]
pub(crate) fn started_for_test() -> usize {
    STARTED_FOR_TEST.with(Cell::get)
}

/// How many lookup threads this thread started are alive.
#[cfg(test)]
pub(crate) fn alive_for_test() -> usize {
    alive()
}

/// How many entries this thread's table holds.
#[cfg(test)]
pub(crate) fn entries_for_test() -> usize {
    with_lookups(|table| table.len())
}

/// Whether entry `id` waits at the cap for a thread; `None` if it is gone.
#[cfg(test)]
pub(crate) fn waiting_at_the_cap_for_test(id: i64) -> Option<bool> {
    with_lookups(|table| table.get(&id).map(Entry::waiting_at_the_cap))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The interval doubles from 1 ms to 16 ms and stays there, and a wake is
    /// never past the deadline (spec 6.5a §3.4.2).
    #[test]
    fn the_interval_doubles_to_16_ms_and_a_wake_never_passes_the_deadline() {
        let now = Instant::now();
        let mut entry = Entry::named("localhost", 1, Some(now + Duration::from_millis(20)));
        // A lookup that has not started, at the cap: hold this thread's count
        // at the cap for every look, so no thread starts and no answer comes.
        let count = ALIVE.with(Arc::clone);
        count.fetch_add(MAX_LOOKUP_THREADS, Ordering::AcqRel);
        let mut waits = Vec::new();
        for _ in 0..6 {
            match entry.poll_lookup(now) {
                LookupStep::Wait(at) => waits.push(at - now),
                _ => panic!("a lookup with no thread and no answer waits"),
            }
        }
        let ms = |n| Duration::from_millis(n);
        assert_eq!(waits, [ms(1), ms(2), ms(4), ms(8), ms(16), ms(16)]);
        assert!(matches!(
            entry.poll_lookup(now + ms(15)),
            LookupStep::Wait(at) if at == now + ms(20)
        ));
        assert!(matches!(
            entry.poll_lookup(now + ms(20)),
            LookupStep::TimedOut
        ));
        assert_eq!(started_for_test(), 0, "the cap held: no thread started");
        count.fetch_sub(MAX_LOOKUP_THREADS, Ordering::AcqRel);
    }

    /// What a connect's string names (spec 6.5a §3.4.1, §3.3.1).
    #[test]
    fn a_target_is_numeric_a_name_or_invalid() {
        assert!(matches!(target_of("127.0.0.1:80"), Ok(Target::Numeric(_))));
        assert!(matches!(target_of("[::1]:80"), Ok(Target::Numeric(_))));
        assert!(matches!(
            target_of("localhost:8080"),
            Ok(Target::Name {
                host: "localhost",
                port: 8080
            })
        ));
        for (addr, why) in [
            ("localhost", "invalid socket address"),
            ("[zz]:80", "invalid socket address"),
            ("localhost:70000", "invalid port value"),
            ("localhost:x", "invalid port value"),
        ] {
            match target_of(addr) {
                Err(e) => {
                    assert_eq!(e.kind(), io::ErrorKind::InvalidInput, "{addr}");
                    assert_eq!(e.to_string(), why, "{addr}");
                }
                Ok(_) => panic!("{addr} must be refused"),
            }
        }
    }

    /// `NOVA_TEST_LOOPBACK_ONLY`'s lookup rule's words, after `cannot look up
    /// <host>: `, written out so a change to them fails here.
    const LOOKUP_RULE_WORDS: &str =
        "NOVA_TEST_LOOPBACK_ONLY is set, so only localhost is looked up";

    /// `NOVA_TEST_LOOPBACK_ONLY`'s connect rule's words, written out.
    const CONNECT_RULE_WORDS: &str =
        "NOVA_TEST_LOOPBACK_ONLY is set, so only loopback addresses are connected to";

    /// What a look at a lookup came to, for a failure's message.
    fn described(step: &LookupStep) -> String {
        match step {
            LookupStep::Found => String::from("found"),
            LookupStep::Failed(e) => format!("failed: {:?}: {e}", e.kind()),
            LookupStep::Wait(_) => String::from("waiting for its thread's answer"),
            LookupStep::TimedOut => String::from("timed out"),
        }
    }

    /// Look at `entry`'s lookup until it is no longer waiting, at most 10 s.
    fn looked_up_to_its_end(entry: &mut Entry) -> LookupStep {
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            match entry.poll_lookup(Instant::now()) {
                LookupStep::Wait(_) if Instant::now() < deadline => {
                    std::thread::sleep(Duration::from_millis(1));
                }
                step => return step,
            }
        }
    }

    /// Wait, at most 10 s, until no lookup thread this thread started is
    /// alive.
    fn no_lookup_thread_left() {
        let deadline = Instant::now() + Duration::from_secs(10);
        while alive() != 0 {
            assert!(Instant::now() < deadline, "lookup threads still alive");
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    /// The tests' resolver for the variable's tests: every lookup that
    /// reaches it is answered at once with `127.0.0.1`, so not even a broken
    /// rule sends a name to the system.
    fn answering_resolver() -> Resolver {
        Arc::new(|_host: &str, port: u16| Ok(vec![SocketAddr::from(([127, 0, 0, 1], port))]))
    }

    /// The lookup rule, through the seam (spec 6.6 §3.7, §5 item 3): on,
    /// every name but `localhost` (the whole name, ASCII case aside) fails at
    /// its first poll, `NotFound`, with no thread started; `localhost` in any
    /// case starts its thread; off, any name does.
    #[test]
    fn only_localhost_is_looked_up_under_the_test_variable() {
        set_resolver_for_test(Some(answering_resolver()));
        set_loopback_only_for_test(Some(true));
        for host in [
            "example.com",
            "localhost.",
            "localhost.example",
            "xlocalhost",
            "LOCALHOST.example",
        ] {
            let before = started_for_test();
            let mut entry = Entry::named(host, 80, None);
            let step = entry.poll_lookup(Instant::now());
            let started = started_for_test() - before;
            match step {
                LookupStep::Failed(e) => {
                    assert_eq!(e.kind(), io::ErrorKind::NotFound, "{host}");
                    assert_eq!(
                        e.to_string(),
                        format!("cannot look up {host}: {LOOKUP_RULE_WORDS}")
                    );
                }
                other => panic!(
                    "{host}: on, a name but localhost fails at its first poll, but the \
                     lookup is {} with {started} thread(s) started",
                    described(&other)
                ),
            }
            assert_eq!(started, 0, "{host}: no lookup thread");
        }
        for (host, on) in [
            ("localhost", true),
            ("LocalHost", true),
            ("example.com", false),
        ] {
            set_loopback_only_for_test(Some(on));
            let before = started_for_test();
            let mut entry = Entry::named(host, 80, None);
            let step = looked_up_to_its_end(&mut entry);
            assert_eq!(
                started_for_test() - before,
                1,
                "{host}, the variable {}: its thread starts",
                if on { "on" } else { "off" }
            );
            assert!(
                matches!(step, LookupStep::Found),
                "{host}: {}",
                described(&step)
            );
        }
        set_loopback_only_for_test(None);
        set_resolver_for_test(None);
        no_lookup_thread_left();
    }

    /// The connect rule, through the seam, on `may_connect_to` alone, which
    /// makes no socket (spec 6.6 §3.7, §5 item 3): on, an address
    /// `IpAddr::is_loopback` refuses is `PermissionDenied` with the rule's
    /// words, a loopback one allowed; off, every one allowed.
    #[test]
    fn only_loopback_addresses_may_be_connected_to_under_the_test_variable() {
        let refused = [
            "192.0.2.1:80",
            "0.0.0.0:80",
            "[2001:db8::1]:80",
            "[::]:80",
            "[::ffff:127.0.0.1]:80",
        ];
        let allowed = ["127.0.0.1:80", "127.1.2.3:80", "[::1]:80"];
        let parsed = |addr: &str| addr.parse::<SocketAddr>().unwrap();
        set_loopback_only_for_test(Some(true));
        for addr in refused {
            match may_connect_to(parsed(addr)) {
                Err(e) => {
                    assert_eq!(e.kind(), io::ErrorKind::PermissionDenied, "{addr}");
                    assert_eq!(e.to_string(), CONNECT_RULE_WORDS, "{addr}");
                }
                Ok(()) => panic!("{addr}: on, an address outside loopback is refused"),
            }
        }
        for addr in allowed {
            assert!(
                may_connect_to(parsed(addr)).is_ok(),
                "{addr}: on, loopback is allowed"
            );
        }
        set_loopback_only_for_test(Some(false));
        for addr in refused.iter().chain(allowed.iter()) {
            assert!(
                may_connect_to(parsed(addr)).is_ok(),
                "{addr}: off, every address is allowed"
            );
        }
        set_loopback_only_for_test(None);
    }

    /// The variable itself, read from the environment by a child run of this
    /// test binary, since the test threads share the process's environment
    /// (spec 6.6 §3.7, §5 item 3; as `nova-driver`'s
    /// `unpack_as_a_child_process`). The child's output is piped, so its own
    /// `test result:` line stays out of this run's.
    #[test]
    fn the_test_variable_is_read_from_the_environment() {
        let me = std::env::current_exe().unwrap();
        let output = std::process::Command::new(me)
            .args([
                "--exact",
                "resolve::tests::the_test_variable_as_a_child_process",
                "--nocapture",
                "--test-threads=1",
            ])
            .env("NOVA_TEST_LOOPBACK_ONLY", "1")
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .output()
            .unwrap();
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            output.status.success(),
            "the child failed:\n{stdout}\n{stderr}"
        );
        assert!(
            stdout.contains("the child checked both rules") && stdout.contains("1 passed"),
            "the child must run its checks:\n{stdout}\n{stderr}"
        );
    }

    /// Does nothing unless `NOVA_TEST_LOOPBACK_ONLY` is set, which only the
    /// test above sets, for its child. Set, with no seam: a lookup of
    /// `example.com` fails at once with the lookup rule's error and no thread,
    /// and `192.0.2.1:80` is refused by the connect rule. The lookup is
    /// answered by the tests' resolver, so a read that is broken sends no name
    /// to the system.
    #[test]
    fn the_test_variable_as_a_child_process() {
        if std::env::var_os("NOVA_TEST_LOOPBACK_ONLY").is_none() {
            return;
        }
        set_resolver_for_test(Some(Arc::new(|host: &str, _port: u16| {
            Err(io::Error::other(format!(
                "the tests' resolver was asked for {host}"
            )))
        })));
        let before = started_for_test();
        let mut entry = Entry::named("example.com", 80, None);
        let step = looked_up_to_its_end(&mut entry);
        let started = started_for_test() - before;
        match step {
            LookupStep::Failed(e) => {
                assert_eq!(e.kind(), io::ErrorKind::NotFound);
                assert_eq!(
                    e.to_string(),
                    format!("cannot look up example.com: {LOOKUP_RULE_WORDS}")
                );
            }
            other => panic!("example.com: the lookup is {}", described(&other)),
        }
        assert_eq!(started, 0, "no lookup thread for example.com");
        match may_connect_to("192.0.2.1:80".parse().unwrap()) {
            Err(e) => {
                assert_eq!(e.kind(), io::ErrorKind::PermissionDenied);
                assert_eq!(e.to_string(), CONNECT_RULE_WORDS);
            }
            Ok(()) => panic!("192.0.2.1:80 must be refused with the variable set"),
        }
        set_resolver_for_test(None);
        no_lookup_thread_left();
        println!("the child checked both rules");
    }

    /// This module's panic-freedom claim, pinned the same mechanical way
    /// `net.rs`'s `no_net_intrinsic_can_panic` pins its own: nothing in this
    /// file's production code may panic, since it runs inside a connect's
    /// poll function. Scans only the part of this file before its own
    /// `mod tests` block, as that guard does.
    #[test]
    fn no_resolve_function_can_panic() {
        let source = include_str!("resolve.rs");
        let production = source.split("mod tests {").next().unwrap_or(source);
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
                "a lookup function must not panic: `{needle}` found in this \
                 file's production code, which runs inside a connect's poll \
                 function with no landing pad to unwind through"
            );
        }
    }
}
