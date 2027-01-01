//! Fuzz targets on fixed seeds (spec
//! `docs/superpowers/specs/2026-12-13-phase-6-6-hardening-design.md` §3.7;
//! ADR 0069): six tests in one test binary, each one target, so that
//! libtest's `finished in` line for this binary is the time of all six
//! together.
//!
//! - **The front end, in process:** `nova_lexer::lex` and
//!   `nova_parser::parse` on a 64 MB thread, as `nova-parser`'s `depth.rs`
//!   runs them, each input under a 5 s deadline and a panic caught.
//! - **Five programs:** each target's inputs embedded in one generated Nova
//!   program that `nova run` runs once: `std/json`, `std/regex`, `std/http`'s
//!   request-head parser, and the client's response-head and URL parsers,
//!   the last two over loopback alone. A program prints `<index> <verdict>`
//!   for each input in order, so an abort is named by the index after the
//!   last line.
//!
//! **Seeds:** two a target, `0x0006_0006_5EED_0n01` and `_0n02` for the n-th,
//! each naming the same inputs on every system. `NOVA_FUZZ=TARGET:SEED:COUNT`
//! runs one target alone on SEED with COUNT as its drawn count, locally,
//! never in CI, as `NOVA_SELFHOST_FUZZ` does for the differential; TARGET is
//! one of [`TARGETS`], SEED decimal or `0x` hexadecimal.
//!
//! **A failure** is a panic, a crash, a hang past its bound (5 s an input in
//! process, [`CHILD_LIMIT`] a program) or a verdict an oracle refuses. It
//! names the target, the seed, the index and the input's first 300
//! characters, escaped, and writes the whole input to
//! `temp_dir()/nova-fuzz-<target>-<seed>-<index>.txt`, a fixed name, to
//! replay.
//!
//! **No input leaves the machine:** every program runs under
//! `NOVA_TEST_LOOPBACK_ONLY` (`crates/nova-runtime/src/resolve.rs`), under
//! which a connect's lookup of any name but `localhost`, and a connect to
//! any address outside loopback, fail at once with no DNS and no socket
//! (the listeners bind `127.0.0.1:0`, which needs no lookup). Each program
//! exits 2 before any input if the variable is not set, and the two that
//! connect first send a canary to `0.0.0.0`, which the connect rule must
//! refuse, and one to `canary.invalid`, which the lookup rule must refuse,
//! so a runtime without either rule stops them before any input.

#[allow(dead_code)]
#[path = "selfhost/fuzz.rs"]
mod gen;

use gen::SplitMix64;
use nova_diagnostics::FileId;
use nova_lexer::Token;
use std::fmt::Write as _;
use std::io::Read;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::{mpsc, Arc};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

/// A backslash, so that no escape spelled with one is written in this file
/// as a Rust escape by mistake.
const BS: &str = "\\";

/// The targets' names, as `NOVA_FUZZ` and the replay files write them.
const TARGETS: [&str; 6] = ["front-end", "json", "regex", "request", "response", "url"];

/// The seeds' common part: target n's are this plus `n * 0x100 + 1` and `+ 2`.
const SEED_BASE: u64 = 0x0006_0006_5EED_0000;

/// How long one program may run, compile included: about ten times the
/// slowest target's seconds here.
const CHILD_LIMIT: Duration = Duration::from_secs(60);

/// How long one input may take in process.
const INPUT_LIMIT: Duration = Duration::from_secs(5);

/// The parser's declared depth limit (ADR 0052), written out rather than
/// read from `nova_parser::MAX_DEPTH`, so that a change to it fails here.
const PARSER_DEPTH_LIMIT: usize = 128;

/// The runtime's lookup rule's words, after `cannot look up <host>: `.
const LOOKUP_WORDS: &str = "NOVA_TEST_LOOPBACK_ONLY is set, so only localhost is looked up";

/// The runtime's connect rule's words, after `cannot connect to <addr>: `.
const CONNECT_WORDS: &str =
    "NOVA_TEST_LOOPBACK_ONLY is set, so only loopback addresses are connected to";

/// Drawn inputs a seed, each target's (spec §3.7, §6 item 5): the front
/// end, in process and the binary's longest, at 4,000 soups (and 666
/// mutations), and the programs at twice the spec's starting counts, so
/// that the binary takes about 14 s on the prototype's machine (4 cores,
/// debug `nova`) and CI's slower systems stay within about 30 s.
const FRONT_END_SOUPS: usize = 4_000;
const JSON_DRAWN: usize = 2_000;
const REGEX_DRAWN: usize = 1_000;
const REQUEST_DRAWN: usize = 2_000;
const RESPONSE_DRAWN: usize = 300;
const URL_DRAWN: usize = 1_000;

// ---------------------------------------------------------------------------
// The harness.
// ---------------------------------------------------------------------------

/// The seeds `target`, the `number`-th, runs on, each with its drawn count:
/// its two fixed seeds, or under `NOVA_FUZZ=TARGET:SEED:COUNT` the named
/// target alone on SEED with COUNT, and the others none.
fn runs(target: &str, number: u64, count: usize) -> Vec<(u64, usize)> {
    let Ok(spec) = std::env::var("NOVA_FUZZ") else {
        return (1..=2)
            .map(|m| (SEED_BASE + number * 0x100 + m, count))
            .collect();
    };
    let parts: Vec<&str> = spec.split(':').collect();
    let seed = parts.get(1).and_then(|s| match s.strip_prefix("0x") {
        Some(hex) => u64::from_str_radix(&hex.replace('_', ""), 16).ok(),
        None => s.parse::<u64>().ok(),
    });
    let n = parts.get(2).and_then(|c| c.parse::<usize>().ok());
    match (parts.len(), seed, n) {
        (3, Some(seed), Some(n)) if parts[0] == target => vec![(seed, n)],
        (3, Some(_), Some(_)) if TARGETS.contains(&parts[0]) => Vec::new(),
        _ => panic!("NOVA_FUZZ is TARGET:SEED:COUNT, TARGET one of {TARGETS:?}"),
    }
}

/// A failure's report, with the whole input written to replay.
fn failure(target: &str, seed: u64, index: usize, what: &str, input: &[u8]) -> String {
    let file = std::env::temp_dir().join(format!("nova-fuzz-{target}-{seed:#x}-{index}.txt"));
    let _ = std::fs::write(&file, input);
    let shown: String = String::from_utf8_lossy(input).chars().take(300).collect();
    format!(
        "{target}, seed {seed:#x}, input {index}: {what}\n    input (first 300 characters): \
         {shown:?}\n    whole input: {}",
        file.display()
    )
}

/// Fails with every failure found, the first 20 shown in full.
fn report(target: &str, failures: &[String]) {
    if failures.is_empty() {
        return;
    }
    let shown: Vec<&str> = failures.iter().take(20).map(String::as_str).collect();
    panic!(
        "the {target} target: {} failure(s)\n{}",
        failures.len(),
        shown.join("\n")
    );
}

/// `n` of `total`, as a share.
fn share(n: usize, total: usize) -> String {
    format!(
        "{n}/{total} ({:.1}%)",
        100.0 * n as f64 / total.max(1) as f64
    )
}

/// A fresh, empty directory of this name under the system temp dir: fixed,
/// so each run replaces the last run's.
fn fresh(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create the test directory");
    dir
}

/// `cmd`'s output, as `Command::output` gives it, if it exits and its stdout
/// and stderr close within `limit`; otherwise it is killed and the error
/// names it by `what`, with what it printed so far. Copied from
/// `selfhost.rs`'s `output_within`, which says why each step is as it is;
/// the one change is the output kept after a kill, so a hang is named by
/// the index after the last line.
fn output_within(
    cmd: &mut Command,
    limit: Duration,
    what: &str,
) -> Result<Output, (String, Vec<u8>)> {
    fn drain<R: Read + Send + 'static>(pipe: Option<R>) -> JoinHandle<Vec<u8>> {
        std::thread::spawn(move || {
            let mut bytes = Vec::new();
            if let Some(mut pipe) = pipe {
                let _ = pipe.read_to_end(&mut bytes);
            }
            bytes
        })
    }
    let mut child = cmd
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| (format!("{what} could not start: {e}"), Vec::new()))?;
    let stdout = drain(child.stdout.take());
    let stderr = drain(child.stderr.take());
    let deadline = Instant::now() + limit;
    let killed = |child: &mut std::process::Child, why: String| {
        let _ = child.kill();
        let _ = child.wait();
        (why, Vec::new())
    };
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(5)),
            Ok(None) => {
                let (why, _) = killed(
                    &mut child,
                    format!("{what} did not finish within {limit:?}: killed"),
                );
                let printed = read_by([stdout, stderr], Instant::now() + Duration::from_secs(5))
                    .map(|[out, _]| out)
                    .unwrap_or_default();
                return Err((why, printed));
            }
            Err(e) => {
                return Err(killed(
                    &mut child,
                    format!("{what} could not be waited for: {e}: killed"),
                ))
            }
        }
    };
    let [stdout, stderr] = read_by([stdout, stderr], deadline).ok_or_else(|| {
        (
            format!(
                "{what} exited ({status}), but its stdout or stderr was still open at {limit:?}"
            ),
            Vec::new(),
        )
    })?;
    Ok(Output {
        status,
        stdout,
        stderr,
    })
}

/// What each of `readers` read, once both have finished, if they finish by
/// `deadline`; `None` if either is still reading then.
fn read_by(readers: [JoinHandle<Vec<u8>>; 2], deadline: Instant) -> Option<[Vec<u8>; 2]> {
    while readers.iter().any(|reader| !reader.is_finished()) {
        if Instant::now() >= deadline {
            return None;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    Some(readers.map(|reader| reader.join().expect("read a pipe")))
}

/// `s` as a Nova string literal: `\\`, `\"`, `\n`, `\t`, `\r`, and as its
/// scalar value's escape every other character outside printable ASCII
/// and `$`, which a normal string reads as the start of `${`. Extended from
/// the regex oracle's `nova_string` (`regex_oracle.rs`).
fn nova_string(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            ' '..='~' if c != '$' => out.push(c),
            c => {
                let _ = write!(out, "{BS}u{{{:x}}}", c as u32);
            }
        }
    }
    out.push('"');
    out
}

/// `b` as a Nova expression of type `Bytes`: hexadecimal, a run of 32 or
/// more of one byte written as `fill`, so a 64 KiB head stays short.
fn nova_bytes(b: &[u8]) -> String {
    let mut parts: Vec<String> = Vec::new();
    let mut hex = String::new();
    let mut i = 0;
    while i < b.len() {
        let mut j = i;
        while j < b.len() && b[j] == b[i] {
            j += 1;
        }
        if j - i >= 32 {
            if !hex.is_empty() {
                parts.push(format!("h(\"{hex}\")"));
                hex.clear();
            }
            parts.push(format!("fill(\"{:02x}\", {})", b[i], j - i));
        } else {
            for byte in &b[i..j] {
                let _ = write!(hex, "{byte:02x}");
            }
        }
        i = j;
    }
    if !hex.is_empty() || parts.is_empty() {
        parts.push(format!("h(\"{hex}\")"));
    }
    let mut expr = parts.remove(0);
    for part in parts {
        expr = format!("{expr}.concat({part})");
    }
    expr
}

/// What every program starts with: the check of the runtime's test variable,
/// and the byte helpers `nova_bytes` writes.
const PRELUDE: &str = r#"// Generated by crates/nova-cli/tests/fuzz.rs (spec 6.6 section 3.7): one
// line of output an input, `<index> <verdict>`, in order.

// Exit 2 before any input unless NOVA_TEST_LOOPBACK_ONLY is set and not
// empty, so a harness that forgot it makes no lookup and no connect.
fn loopback_only_or_exit() {
    let on = match env("NOVA_TEST_LOOPBACK_ONLY") {
        Some(v) => v != ""
        None => false
    }
    if !on {
        println("NOVA_TEST_LOOPBACK_ONLY is not set: no input is run")
        exit(2)
    }
}

fn h(hex: String) -> Bytes {
    match bytes_from_hex(hex) {
        Some(b) => b
        None => panic("the harness wrote bad hex")
    }
}

fn fill(hex: String, n: Int) -> Bytes { h(hex.repeat(n)) }

fn bit(b: Bool) -> String { if b { "1" } else { "0" } }
"#;

/// `std/http`'s error kinds by name, for the three `std/http` programs.
const KIND_NAMES: &str = r#"
fn kind_name(k: HttpErrorKind) -> String {
    match k {
        HeadTooLarge => "HeadTooLarge"
        TooManyHeaders => "TooManyHeaders"
        BadRequestLine => "BadRequestLine"
        BadHeader => "BadHeader"
        BadNewline => "BadNewline"
        IncompleteHeadFields => "IncompleteHeadFields"
        SliceOutOfBuffer => "SliceOutOfBuffer"
        InvalidUtf8 => "InvalidUtf8"
        BodyTooLarge => "BodyTooLarge"
        Transport => "Transport"
        InvalidUrl => "InvalidUrl"
        Resolve => "Resolve"
        Connect => "Connect"
        Timeout => "Timeout"
        Tls => "Tls"
        TooManyRedirects => "TooManyRedirects"
        BadResponse => "BadResponse"
    }
}
"#;

/// What the two programs that connect share: the writes, the listener and
/// the canary, which sends one request to `0.0.0.0` on the listener's port
/// and one to `canary.invalid` before any input, and exits 2 unless the
/// connect rule refuses the first and the lookup rule the second. The name
/// is reserved, so even a runtime without the lookup rule asks for no real
/// one.
const NET_PARTS: &str = r#"
async fn written(conn: TcpStream, wire: Bytes) {
    let mut at = 0
    while at < wire.len() {
        match conn.write(wire.slice(at, wire.len())).await {
            Ok(n) => { if n <= 0 { return } else { at = at + n } }
            Err(_) => return
        }
    }
}

fn listener() -> TcpListener {
    match bind("127.0.0.1:0") {
        Ok(l) => l
        Err(e) => panic("bind: ${e.message}")
    }
}

fn port_of(l: TcpListener) -> Int {
    match l.local_port() {
        Ok(p) => p
        Err(e) => panic("local_port: ${e.message}")
    }
}

async fn canary(port: Int) {
    let url = "http://0.0.0.0:${port}/canary"
    let want = "Connect cannot connect to 0.0.0.0:${port}: @WORDS@"
    let got = match ClientRequest::new(Get, url).timeout_ms(2000).max_redirects(0).send().await {
        Ok(r) => "ok ${r.status} ${r.body.len()}"
        Err(e) => "${kind_name(e.kind)} ${e.message}"
    }
    if got != want {
        println("canary: ${got}")
        exit(2)
    }
    let name = "http://canary.invalid/"
    let refused = "Resolve cannot look up canary.invalid: @LOOKUP@"
    let looked = match ClientRequest::new(Get, name).timeout_ms(2000).max_redirects(0).send().await {
        Ok(r) => "ok ${r.status} ${r.body.len()}"
        Err(e) => "${kind_name(e.kind)} ${e.message}"
    }
    if looked != refused {
        println("canary: ${looked}")
        exit(2)
    }
    println("canary ok")
}
"#;

/// One program's verdicts, `<index> <verdict>` with the index taken off, in
/// order, and its other lines; or a failure, named by the input after the
/// last verdict.
fn run_program(
    target: &str,
    seed: u64,
    source: &str,
    inputs: &dyn Fn(usize) -> Vec<u8>,
    n: usize,
) -> Result<(Vec<String>, Vec<String>), String> {
    let dir = fresh(&format!("nova-fuzz-{target}-{seed:#x}"));
    let home = fresh(&format!("nova-fuzz-{target}-{seed:#x}-home"));
    std::fs::write(dir.join("main.nova"), source).expect("write the program");
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_nova"));
    cmd.current_dir(&dir)
        .args(["run", "main.nova"])
        .env("NOVA_HOME", &home)
        .env("NO_COLOR", "1")
        .env("RUST_BACKTRACE", "0")
        .env("NOVA_TEST_LOOPBACK_ONLY", "1")
        .stdin(Stdio::null());
    let what = format!("the {target} program for seed {seed:#x}");
    let (printed, ended) = match output_within(&mut cmd, CHILD_LIMIT, &what) {
        Ok(out) => {
            let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
            let ended = if stderr.contains("nova: panic:") || !out.status.success() {
                Some(format!(
                    "{what} ended ({}): {}",
                    out.status,
                    stderr.trim_end()
                ))
            } else {
                None
            };
            (out.stdout, ended)
        }
        Err((why, printed)) => (printed, Some(why)),
    };
    let text = String::from_utf8_lossy(&printed).replace("\r\n", "\n");
    let mut verdicts = Vec::new();
    let mut other = Vec::new();
    for line in text.lines() {
        match line.split_once(' ') {
            Some((index, verdict)) if index.parse::<usize>() == Ok(verdicts.len()) => {
                verdicts.push(verdict.to_string());
            }
            _ => other.push(line.to_string()),
        }
    }
    if let Some(stop) = other
        .iter()
        .find(|l| l.starts_with("canary: ") || l.starts_with("NOVA_TEST_"))
    {
        return Err(format!(
            "{what} stopped before input {}: {stop}",
            verdicts.len()
        ));
    }
    let at = verdicts.len();
    if let Some(ended) = ended {
        let input = if at < n { inputs(at) } else { Vec::new() };
        return Err(failure(target, seed, at, &ended, &input));
    }
    if at != n {
        return Err(format!(
            "{what} printed {at} verdicts for {n} inputs; besides them: {other:?}"
        ));
    }
    if source.contains("canary(port).await") && !other.iter().any(|l| l == "canary ok") {
        return Err(format!("{what} printed no `canary ok`: {other:?}"));
    }
    Ok((verdicts, other))
}

/// A Nova program: the prelude, `parts`, then the input calls `calls`, a
/// function of a hundred each (`async` with `awaited`), and `main` running
/// `start`, every part in turn with `arg`, then `end`.
fn program(
    parts: &[&str],
    calls: &[String],
    awaited: bool,
    start: &str,
    arg: &str,
    end: &str,
) -> String {
    let mut s = String::from(PRELUDE);
    for part in parts {
        s.push_str(part);
    }
    let chunks: Vec<&[String]> = calls.chunks(100).collect();
    for (k, chunk) in chunks.iter().enumerate() {
        let (kw, param) = if awaited {
            ("async fn", "port: Int")
        } else {
            ("fn", "")
        };
        let _ = writeln!(s, "\n{kw} part{k}({param}) {{");
        for call in chunk.iter() {
            let _ = writeln!(s, "    {call}");
        }
        s.push_str("}\n");
    }
    s.push_str("\nasync fn main() {\n    loopback_only_or_exit()\n");
    s.push_str(start);
    for k in 0..chunks.len() {
        if awaited {
            let _ = writeln!(s, "    part{k}({arg}).await");
        } else {
            let _ = writeln!(s, "    part{k}()\n    yield_now().await");
        }
    }
    s.push_str(end);
    s.push_str("}\n");
    s
}

// ---------------------------------------------------------------------------
// 1. The lexer and the parser, in process.
// ---------------------------------------------------------------------------

/// What one input came to: what the oracle refuses, and how many P0002s.
type FrontEndFacts = (Vec<String>, usize);

/// `src` lexed and parsed, and what the oracle says of it: one `Eof`, last;
/// every token's and error's span within the source, the tokens' in order.
fn front_end_facts(src: &str) -> FrontEndFacts {
    let len = src.len() as u32;
    let mut wrong = Vec::new();
    let (tokens, lex_errors) = nova_lexer::lex(src, FileId::DUMMY);
    let eofs = tokens
        .iter()
        .filter(|t| matches!(t.value, Token::Eof))
        .count();
    if eofs != 1 || !matches!(tokens.last().map(|t| &t.value), Some(Token::Eof)) {
        wrong.push(format!(
            "{eofs} Eof tokens, the last {:?}",
            tokens.last().map(|t| &t.value)
        ));
    }
    let mut end = 0;
    for (k, t) in tokens.iter().enumerate() {
        let span = t.span;
        if span.start > span.end || span.end > len || span.start < end {
            wrong.push(format!(
                "token {k} {:?} spans {}..{} after {end}, in {len} bytes",
                t.value, span.start, span.end
            ));
            break;
        }
        end = span.end;
    }
    for e in &lex_errors {
        let span = e.span();
        if span.start > span.end || span.end > len {
            wrong.push(format!(
                "lex error {e:?} spans {}..{} in {len} bytes",
                span.start, span.end
            ));
        }
    }
    let (_, errors) = nova_parser::parse(&tokens, FileId::DUMMY);
    for e in &errors {
        let span = e.span();
        if span.start > span.end || span.end > len {
            wrong.push(format!(
                "{} spans {}..{} in {len} bytes",
                e.code(),
                span.start,
                span.end
            ));
        }
    }
    let p0002 = errors.iter().filter(|e| e.code() == "P0002").count();
    (wrong, p0002)
}

/// std's sources, every `.nova` file under `std/`, in path order: 26 (the
/// spec's `std/*/lib.nova` misses the five under `std/ui/`'s folders).
fn std_sources() -> Vec<String> {
    fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
        for entry in std::fs::read_dir(dir).expect("read a std folder") {
            let path = entry.expect("a std entry").path();
            if path.is_dir() {
                walk(&path, out);
            } else if path.extension().is_some_and(|e| e == "nova") {
                out.push(path);
            }
        }
    }
    let mut paths = Vec::new();
    walk(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../std"),
        &mut paths,
    );
    paths.sort();
    paths
        .iter()
        .map(|p| std::fs::read_to_string(p).expect("read a std source"))
        .collect()
}

/// Literals at the edges of what the lexer reads.
fn literal_edges() -> Vec<String> {
    let mut edges: Vec<String> = [
        "9223372036854775807",
        "9223372036854775808",
        "-9223372036854775808",
        "0x",
        "0xffffffffffffffffffff",
        "0b2",
        "0b12",
        "5i64",
        "1.5e+",
        "99999999999999999999x",
        "0o9",
        "1e999",
        "1e",
        "1.",
        ".5",
        "1__0",
        "1_",
        "'",
        "''",
        "'ab'",
        "\"unterminated",
        "\"${",
        "\"${}\"",
        "\"\\q\"",
        "r#\"raw\"#",
        "r#\"open",
        "/* open",
        "*/",
        "// a\r// b\r",
        "/* a\r",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    edges.push(format!("'{BS}u{{110000}}'"));
    edges.push(format!("\"{BS}u{{d800}}\""));
    edges.push(format!("\"{BS}u{{}}\""));
    edges.push(format!("\"{BS}u{{+41}}\""));
    edges
}

/// The research's hostile set (spec §3.7 item 1), and random bytes made
/// text by `from_utf8_lossy`.
fn hostile_sources(rng: &mut SplitMix64) -> Vec<String> {
    let mut out = vec![
        "(".repeat(50_000),
        "{".repeat(50_000),
        "\"${".repeat(5_000),
        "/*".repeat(20_000),
        format!("fn f() -> Int {{ {} }}\n", vec!["1"; 20_000].join(" + ")),
        format!("fn f() {{ a{} }}\n", ".b()".repeat(20_000)),
        format!("fn f() {{ let x = {}0 }}\n", "-".repeat(20_000)),
    ];
    for lit in literal_edges() {
        out.push(format!("fn f() {{ let x = {lit} }}\n"));
        out.push(lit);
    }
    for _ in 0..20 {
        let n = rng.below(2_000);
        let bytes: Vec<u8> = (0..n).map(|_| rng.next_u64() as u8).collect();
        out.push(String::from_utf8_lossy(&bytes).into_owned());
    }
    out
}

/// The front end's inputs for `seed`, each with the depth `gen::deep` gave
/// it, if any.
fn front_end_inputs(seed: u64, soups: usize, sources: &[String]) -> Vec<(String, Option<usize>)> {
    let mut rng = SplitMix64::new(!seed);
    let mut inputs: Vec<(String, Option<usize>)> = gen::soups(seed, soups)
        .into_iter()
        .map(|s| (s, None))
        .collect();
    for _ in 0..soups / 6 {
        let source = rng.pick(sources).clone();
        inputs.push((gen::mutate(&mut rng, &source), None));
    }
    for kind in gen::DEEP_KINDS {
        for depth in [127, 128, 129, 1_000, 20_000] {
            inputs.push((gen::deep(&mut rng, kind, depth), Some(depth)));
        }
    }
    inputs.extend(gen::edges().into_iter().map(|s| (s, None)));
    inputs.extend(hostile_sources(&mut rng).into_iter().map(|s| (s, None)));
    inputs
}

/// The panic's message, from its payload.
fn panic_message(payload: &(dyn std::any::Any + Send)) -> String {
    payload
        .downcast_ref::<&str>()
        .map(|s| s.to_string())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| String::from("a panic"))
}

/// Every input of `seed` through the front end on a 64 MB worker thread,
/// one at a time, each waited for at most [`INPUT_LIMIT`]; the index about
/// to run written first to `temp_dir()/nova-fuzz-front-end.current`, so a
/// crash of this binary still names it.
fn front_end_run(seed: u64, inputs: Vec<(String, Option<usize>)>, failures: &mut Vec<String>) {
    let current = std::env::temp_dir().join("nova-fuzz-front-end.current");
    let inputs = Arc::new(inputs);
    let (to_worker, work) = mpsc::channel::<usize>();
    let (done, from_worker) = mpsc::channel::<Result<FrontEndFacts, String>>();
    let theirs = Arc::clone(&inputs);
    let _worker = std::thread::Builder::new()
        .name(String::from("fuzz-front-end"))
        .stack_size(64 << 20)
        .spawn(move || {
            for i in work {
                let src = &theirs[i].0;
                let facts = std::panic::catch_unwind(|| front_end_facts(src))
                    .map_err(|payload| panic_message(payload.as_ref()));
                if done.send(facts).is_err() {
                    return;
                }
            }
        })
        .expect("start the front end's thread");
    for (i, (src, depth)) in inputs.iter().enumerate() {
        let _ = std::fs::write(&current, format!("seed {seed:#x} input {i}\n"));
        let fail = |what: &str| failure("front-end", seed, i, what, src.as_bytes());
        to_worker
            .send(i)
            .expect("the front end's thread takes input");
        match from_worker.recv_timeout(INPUT_LIMIT) {
            Ok(Ok((wrong, p0002))) => {
                if !wrong.is_empty() {
                    failures.push(fail(&wrong.join("; ")));
                }
                if let Some(depth) = depth {
                    let want = usize::from(*depth > PARSER_DEPTH_LIMIT);
                    if p0002 != want {
                        failures.push(fail(&format!("{p0002} P0002 at depth {depth}, not {want}")));
                    }
                }
            }
            Ok(Err(message)) => failures.push(fail(&format!("panicked: {message}"))),
            Err(_) => {
                failures.push(fail(&format!(
                    "did not finish within {INPUT_LIMIT:?}: its thread is left behind"
                )));
                return;
            }
        }
    }
}

#[test]
fn the_lexer_and_the_parser_survive_their_fuzz_inputs() {
    let sources = std_sources();
    assert_eq!(
        sources.len(),
        26,
        "std's sources: the mutations' starting points"
    );
    let mut failures = Vec::new();
    for (seed, soups) in runs("front-end", 1, FRONT_END_SOUPS) {
        let started = Instant::now();
        let inputs = front_end_inputs(seed, soups, &sources);
        let n = inputs.len();
        front_end_run(seed, inputs, &mut failures);
        println!(
            "fuzz front-end seed {seed:#x}: {n} inputs, {:.2} s",
            started.elapsed().as_secs_f64()
        );
    }
    report("front-end", &failures);
}

// ---------------------------------------------------------------------------
// 2. std/json.
// ---------------------------------------------------------------------------

/// A character of its own, by its scalar value.
fn ch(n: u32) -> String {
    char::from_u32(n).map(String::from).unwrap_or_default()
}

/// JSON's atoms, good and bad (spec §3.7 item 2).
fn json_atoms() -> Vec<String> {
    let mut atoms: Vec<String> = [
        "{",
        "}",
        "[",
        "]",
        ":",
        ",",
        "\"",
        "\"a\"",
        "\"k\":",
        "1",
        "-0",
        "0.5",
        "1e400",
        "-1e-400",
        "1.",
        ".5",
        "+1",
        "01",
        "-",
        "1234567890123456789012345",
        "true",
        "false",
        "null",
        "nul",
        " ",
        "\t",
        "\n",
        "\r",
        "\x01",
        "\x7f",
        "\"\x01\"",
        "\"a\tb\"",
        "é",
        "中",
        "😀",
        "/",
        "\\",
        "1E5",
        "0e0",
        "-0.0e-0",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    for escape in [
        "u0041", "ud800", "udc00", "u0000", "uZZZZ", "u12", "x", "n", "\"", "/", "b",
    ] {
        atoms.push(format!("\"{BS}{escape}\""));
    }
    atoms.push(format!("\"{BS}ud83d{BS}ude00\""));
    atoms.push(ch(0xFEFF));
    atoms.push(ch(0x2028));
    atoms
}

/// Documents the mutations start from.
fn json_seeds() -> Vec<String> {
    vec![
        r#"{"a":[1,2,{"b":null}],"c":"x\"y","d":-0.5e3}"#.to_string(),
        r#"[true,false,null,"é",1E-7,0,-0,0.0,123456789012]"#.to_string(),
        r#"{"k":{"k":{"k":[[],{}]}}}"#.to_string(),
        format!(
            r#"["a\nb","{BS}u00e9{BS}ud83d{BS}ude00","{BS}"{BS}{BS}{BS}/{BS}b{BS}f{BS}r{BS}t"]"#
        ),
        "123".to_string(),
        "\"s\"".to_string(),
        r#"{"a":1,"a":2}"#.to_string(),
        format!("{}[1]", ch(0xFEFF)),
        "  [ 1 , 2 ]  ".to_string(),
    ]
}

/// `doc`, edited one to three times: an atom inserted, characters deleted,
/// one replaced by an atom, or a run doubled.
fn json_mutate(rng: &mut SplitMix64, doc: &str, atoms: &[String]) -> String {
    let mut cs: Vec<char> = doc.chars().collect();
    for _ in 0..1 + rng.below(3) {
        let at = rng.below(cs.len() + 1);
        match rng.below(4) {
            0 => {
                let atom: Vec<char> = rng.pick(atoms).chars().collect();
                cs.splice(at..at, atom);
            }
            1 => {
                let end = (at + 1 + rng.below(3)).min(cs.len());
                cs.drain(at..end);
            }
            2 if at < cs.len() => {
                let atom: Vec<char> = rng.pick(atoms).chars().collect();
                cs.splice(at..at + 1, atom);
            }
            _ => {
                let end = (at + 1 + rng.below(8)).min(cs.len());
                let run: Vec<char> = cs[at..end].to_vec();
                cs.splice(at..at, run);
            }
        }
    }
    cs.into_iter().collect()
}

/// JSON's inputs for `seed`, each with its nesting when the family knows
/// it: the depth, and whether every level is closed.
fn json_inputs(seed: u64, drawn: usize) -> Vec<(String, Option<(usize, bool)>)> {
    let mut rng = SplitMix64::new(seed);
    let atoms = json_atoms();
    let seeds = json_seeds();
    let mut inputs: Vec<(String, Option<(usize, bool)>)> = Vec::new();
    for _ in 0..drawn / 2 {
        let n = 1 + rng.below(30);
        let soup: String = (0..n).map(|_| rng.pick(&atoms).as_str()).collect();
        inputs.push((soup, None));
    }
    for _ in 0..drawn - drawn / 2 {
        let doc = rng.pick(&seeds).clone();
        inputs.push((json_mutate(&mut rng, &doc, &atoms), None));
    }
    for depth in [127, 128, 129, 130, 500, 5_000] {
        for shape in 0..3 {
            let level = |k: usize| match (shape, k % 2) {
                (0, _) | (2, 0) => ("[", "]"),
                _ => ("{\"a\":", "}"),
            };
            let opens: String = (0..depth).map(|k| level(k).0).collect();
            let closes: String = (0..depth).rev().map(|k| level(k).1).collect();
            inputs.push((format!("{opens}1{closes}"), Some((depth, true))));
            inputs.push((format!("{opens}1"), Some((depth, false))));
        }
    }
    inputs.extend(atoms.iter().chain(seeds.iter()).map(|s| (s.clone(), None)));
    inputs
}

const JSON_CHECK: &str = r#"
fn check(i: Int, s: String) {
    match parse(s) {
        Err(e) => println("${i} err ${e.at}")
        Ok(v) => {
            let t = stringify(v)
            match parse(t) {
                Err(e) => println("${i} unread ${e.at} ${t}")
                Ok(w) => {
                    let u = stringify(w)
                    if u == t { println("${i} ok") } else { println("${i} differs ${t} ${u}") }
                }
            }
        }
    }
}
"#;

/// A value as `stringify` writes it, for the round trip's comparison: a
/// number, a string or a literal kept as its exact text (no number read,
/// no escape undone), an array's items in order, and an object's members
/// sorted by their keys' texts, since `stringify` documents its member
/// order as one that can change from one run to the next.
#[derive(Debug, PartialEq)]
enum JsonTree {
    Text(String),
    Array(Vec<JsonTree>),
    Object(Vec<(String, JsonTree)>),
}

/// How deep the comparison reads: past std's 128 levels with room to
/// spare, and shallow enough for a test thread's stack.
const JSON_TREE_DEPTH: usize = 1_000;

/// The value at `at` in `s`, `at` moved past it.
fn json_tree(s: &str, at: &mut usize, depth: usize) -> Result<JsonTree, String> {
    let b = s.as_bytes();
    if depth > JSON_TREE_DEPTH {
        return Err(format!("nested past {JSON_TREE_DEPTH} levels"));
    }
    let close = match b.get(*at) {
        Some(b'[') => b']',
        Some(b'{') => b'}',
        Some(b'"') => return json_string(s, at).map(JsonTree::Text),
        _ => {
            let start = *at;
            while b
                .get(*at)
                .is_some_and(|c| c.is_ascii_alphanumeric() || b"+-.".contains(c))
            {
                *at += 1;
            }
            if *at == start {
                return Err(format!("no value at byte {start}"));
            }
            return Ok(JsonTree::Text(s[start..*at].to_string()));
        }
    };
    *at += 1;
    let mut items = Vec::new();
    let mut members = Vec::new();
    if b.get(*at) != Some(&close) {
        loop {
            if close == b'}' {
                let key = json_string(s, at)?;
                if b.get(*at) != Some(&b':') {
                    return Err(format!("no `:` at byte {}", *at));
                }
                *at += 1;
                members.push((key, json_tree(s, at, depth + 1)?));
            } else {
                items.push(json_tree(s, at, depth + 1)?);
            }
            match b.get(*at) {
                Some(b',') => *at += 1,
                Some(c) if *c == close => break,
                _ => return Err(format!("no `,` or `{}` at byte {}", close as char, *at)),
            }
        }
    }
    *at += 1;
    if close == b']' {
        return Ok(JsonTree::Array(items));
    }
    members.sort_by(|x, y| x.0.cmp(&y.0));
    if let Some(pair) = members.windows(2).find(|pair| pair[0].0 == pair[1].0) {
        return Err(format!("the key {} twice", pair[0].0));
    }
    Ok(JsonTree::Object(members))
}

/// The string at `at` in `s`, its quotes and escapes kept as written.
fn json_string(s: &str, at: &mut usize) -> Result<String, String> {
    let b = s.as_bytes();
    let start = *at;
    if b.get(start) != Some(&b'"') {
        return Err(format!("no string at byte {start}"));
    }
    let mut i = start + 1;
    loop {
        match b.get(i) {
            Some(b'"') => break,
            Some(b'\\') => i += 2,
            Some(_) => i += 1,
            None => return Err(format!("the string at byte {start} is not closed")),
        }
    }
    *at = i + 1;
    Ok(s[start..*at].to_string())
}

/// `s` read as one value and nothing after it.
fn json_whole(s: &str) -> Result<JsonTree, String> {
    let mut at = 0;
    let tree = json_tree(s, &mut at, 0).map_err(|why| format!("{why} in {s}"))?;
    if at != s.len() {
        return Err(format!("text after the value at byte {at} in {s}"));
    }
    Ok(tree)
}

/// The verdict `differs <t> <u>`'s two texts: `t`, read as a value, up to
/// the one space between them (`stringify` writes none of its own outside
/// a string).
fn json_texts(both: &str) -> Result<(&str, &str), String> {
    let mut at = 0;
    json_tree(both, &mut at, 0).map_err(|why| format!("{why} in {both}"))?;
    match both.as_bytes().get(at) {
        Some(b' ') => Ok((&both[..at], &both[at + 1..])),
        _ => Err(format!(
            "no space after the first text at byte {at} in {both}"
        )),
    }
}

/// `t` and `u` compared as values with member order free: `Ok` when they
/// are one value; a key twice in either fails.
fn json_same(t: &str, u: &str) -> Result<(), String> {
    if json_whole(t)? != json_whole(u)? {
        return Err(String::from("not one value, member order aside"));
    }
    Ok(())
}

/// The verdict `differs <t> <u>` judged: `Ok` when its two texts are one
/// value with its members in another order. The same text twice fails
/// too, since the program found them different.
fn json_round_trip(both: &str) -> Result<(), String> {
    let (t, u) = json_texts(both)?;
    if t == u {
        return Err(String::from("the program found the same text different"));
    }
    json_same(t, u)
}

#[test]
fn the_json_round_trip_compares_values_with_member_order_free() {
    let same = [
        (r#"{"a":1,"b":[1,2]}"#, r#"{"b":[1,2],"a":1}"#),
        (
            r#"[{"x":{"p":1,"q":"2"}},[]]"#,
            r#"[{"x":{"q":"2","p":1}},[]]"#,
        ),
        (
            r#"{"中c":"x\"y","d":-500,"a":[1,2,{"b":null}]}"#,
            r#"{"d":-500,"a":[1,2,{"b":null}],"中c":"x\"y"}"#,
        ),
        (r#"{"":2,"a":1}"#, r#"{"a":1,"":2}"#),
        ("-0.5", "-0.5"),
        ("{}", "{}"),
    ];
    let differ = [
        (r#"{"a":1,"b":2}"#, r#"{"b":2,"a":1.0}"#),
        (r#"{"a":-0}"#, r#"{"a":0}"#),
        (r#"{"a":"x\"y"}"#, r#"{"a":"x\"z"}"#),
        (r#"{"a":"1"}"#, r#"{"a":1}"#),
        ("[1,2]", "[2,1]"),
        (r#"[{"a":1},{"b":2}]"#, r#"[{"b":2},{"a":1}]"#),
        (r#"{"a":1,"b":2}"#, r#"{"a":1}"#),
        (r#"{"a":1}"#, r#"{"b":1,"a":1}"#),
        (r#"{"a":1,"a":1}"#, r#"{"a":1,"a":1}"#),
        (r#"{"a":1,"a":2}"#, r#"{"a":2}"#),
        (r#"{"b":0,"a":1}"#, r#"{"a":1,"b":0,"a":1}"#),
        ("[]", "{}"),
        ("[1]", "[1"),
        (r#"["a]"#, r#"["a]"#),
        ("[1]x", "[1]x"),
    ];
    let mut wrong = Vec::new();
    for (t, u) in same {
        if let Err(why) = json_same(t, u) {
            wrong.push(format!("{t} and {u}: unequal ({why}), but one value"));
        }
    }
    for (t, u) in differ {
        if json_same(t, u).is_ok() {
            wrong.push(format!("{t} and {u}: equal, but not one value"));
        }
    }
    let both = r#"{"a b":" "} [" ",{"c d":1}]"#;
    match json_texts(both) {
        Ok((t, u)) if t == r#"{"a b":" "}"# && u == r#"[" ",{"c d":1}]"# => {}
        other => wrong.push(format!("{both} split as {other:?}")),
    }
    for (both, ok) in [
        (r#"{"b":[1],"a":2} {"a":2,"b":[1]}"#, true),
        (r#"{"a":2,"b":[1]} {"a":2,"b":[1]}"#, false),
        (r#"{"a":2,"b":[1]} {"b":[1]}"#, false),
        (r#"{"a":2}"#, false),
    ] {
        if json_round_trip(both).is_ok() != ok {
            wrong.push(format!(
                "the round trip on {both}: {:?}",
                json_round_trip(both)
            ));
        }
    }
    // 130 levels, past `serde_json`'s 128, read; 5,000 refused, not overflowed.
    let nested = |n: usize| format!("{}1{}", "[{\"a\":".repeat(n / 2), "}]".repeat(n / 2));
    if let Err(why) = json_same(&nested(130), &nested(130)) {
        wrong.push(format!("130 levels: {why}"));
    }
    if json_same(&nested(5_000), &nested(5_000)).is_ok() {
        wrong.push(String::from(
            "5,000 levels read, past the comparison's limit",
        ));
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn std_json_survives_its_fuzz_inputs() {
    let mut failures = Vec::new();
    for (seed, drawn) in runs("json", 2, JSON_DRAWN) {
        let started = Instant::now();
        let inputs = json_inputs(seed, drawn);
        let calls: Vec<String> = inputs
            .iter()
            .enumerate()
            .map(|(i, (s, _))| format!("check({i}, {})", nova_string(s)))
            .collect();
        let source = program(&[JSON_CHECK], &calls, false, "", "", "");
        let input = |i: usize| inputs[i].0.as_bytes().to_vec();
        let verdicts = match run_program("json", seed, &source, &input, inputs.len()) {
            Ok((verdicts, _)) => verdicts,
            Err(e) => {
                failures.push(e);
                continue;
            }
        };
        let (mut parsed, mut reordered) = (0, 0);
        for (i, ((s, nesting), verdict)) in inputs.iter().zip(&verdicts).enumerate() {
            let fail = |what: String| failure("json", seed, i, &what, s.as_bytes());
            let chars = s.chars().count();
            // The round trip compares values, member order free: `differs`
            // passes when its two texts are one value.
            let trip = verdict.strip_prefix("differs ").map(json_round_trip);
            let ok = verdict == "ok" || matches!(trip, Some(Ok(())));
            parsed += usize::from(ok);
            reordered += usize::from(matches!(trip, Some(Ok(()))));
            match verdict.strip_prefix("err ").map(str::parse::<usize>) {
                Some(Ok(at)) if at <= chars => {}
                Some(_) => failures.push(fail(format!(
                    "{verdict}: not within its {chars} characters"
                ))),
                None if ok => {}
                None => failures.push(fail(match trip {
                    Some(Err(why)) => format!("the round trip: {verdict}: {why}"),
                    _ => format!("the round trip: {verdict}"),
                })),
            }
            match nesting {
                Some((depth, _)) if *depth > 128 && ok => {
                    failures.push(fail(format!("nested {depth} deep, past 128, and parsed")))
                }
                Some((depth, true)) if *depth <= 128 && !ok => failures.push(fail(format!(
                    "nested {depth} deep, within 128, and refused: {verdict}"
                ))),
                _ => {}
            }
        }
        println!(
            "fuzz json seed {seed:#x}: {} inputs, parsed {}, {reordered} of them read \
             back in another member order, {:.2} s",
            inputs.len(),
            share(parsed, inputs.len()),
            started.elapsed().as_secs_f64()
        );
    }
    report("json", &failures);
}

// ---------------------------------------------------------------------------
// 3. std/regex.
// ---------------------------------------------------------------------------

/// The research's hostile atoms (spec §3.7 item 3): look-around,
/// back-references, counts past the limits, flags, Unicode and POSIX
/// classes, set operations and escapes.
fn regex_hostile() -> Vec<String> {
    let mut atoms: Vec<String> = [
        "(?=a)",
        "(?!a)",
        "(?<=a)",
        "(?<!a)",
        "a{1001}",
        "x{99999999999999999999}",
        "a{2,1}",
        "a{,3}",
        "(?i)",
        "(?-i)",
        "(?i:ab)",
        "(?x)",
        "(?U)",
        "(?R)",
        "(?#c)",
        "[[:alpha:]]",
        "[[:^digit:]]",
        "[a-z&&[^b]]",
        "[a--b]",
        "[]",
        "[^]",
        "(",
        ")",
        "[",
        "]",
        "{",
        "}",
        "*",
        "a**",
        "a+?",
        "a??",
        "(?P=n1)",
        "(?P<n1>a)",
        "(?<n1>b)",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    for escape in [
        "1",
        "2",
        "k<n1>",
        "p{L}",
        "P{L}",
        "pL",
        "p{Greek}",
        "x{110000}",
        "x{41}",
        "Q",
        "E",
        "z",
        "Z",
        "G",
        "",
    ] {
        atoms.push(format!("{BS}{escape}"));
    }
    atoms
}

/// A pattern after the regex oracle's grammar (`regex_oracle.rs`'s `Gen`):
/// an alternation of concatenations of atoms, groups four deep at most, a
/// hostile atom one time in seven.
fn regex_pattern(rng: &mut SplitMix64, hostile: &[String], depth: usize) -> String {
    let n = if rng.one_in(4) { 2 + rng.below(2) } else { 1 };
    let branches: Vec<String> = (0..n)
        .map(|_| {
            let pieces = rng.below(4) + usize::from(depth == 0);
            (0..pieces)
                .map(|_| regex_piece(rng, hostile, depth))
                .collect()
        })
        .collect();
    branches.join("|")
}

fn regex_piece(rng: &mut SplitMix64, hostile: &[String], depth: usize) -> String {
    let atom = match rng.below(if depth < 4 { 14 } else { 11 }) {
        0..=3 => rng
            .pick(&["a", "b", "c", "x", "A", "0", "1", "_", " ", "-"])
            .to_string(),
        4 => ".".to_string(),
        5 => rng
            .pick(&[
                "[abc]", "[^a]", "[a-x]", "[-a]", "[a-]", "[]a]", "[\\d_]", "[A-c]",
            ])
            .to_string(),
        6 => rng
            .pick(&["\\d", "\\D", "\\w", "\\W", "\\s", "\\S"])
            .to_string(),
        7 => rng
            .pick(&["^", "$", "\\A", "\\z", "\\b", "\\B"])
            .to_string(),
        8 => rng
            .pick(&["\\.", "\\*", "\\(", "\\n", "\\t", "\\x61", "\\-"])
            .to_string(),
        9 | 10 => rng.pick(hostile).clone(),
        11 => format!("({})", regex_pattern(rng, hostile, depth + 1)),
        12 => format!("(?:{})", regex_pattern(rng, hostile, depth + 1)),
        _ => format!("(?P<g{depth}>{})", regex_pattern(rng, hostile, depth + 1)),
    };
    if rng.one_in(3) {
        let q = rng.pick(&["*", "+", "?", "{2}", "{1,}", "{0,3}", "*?", "+?", "{1,2}?"]);
        format!("{atom}{q}")
    } else {
        atom
    }
}

/// The regex oracle's soup: 1 to 10 characters, metacharacters among them.
fn regex_soup(rng: &mut SplitMix64) -> String {
    const SOUP_CHARS: [char; 36] = [
        'a', 'b', 'x', '(', ')', '[', ']', '{', '}', '|', '*', '+', '?', '.', '^', '$', '\\', '-',
        ',', ':', '<', '>', '=', '!', 'P', '0', '1', '2', 'i', 's', 'm', 'd', 'w', '#', '&', '~',
    ];
    let n = 1 + rng.below(10);
    (0..n).map(|_| *rng.pick(&SOUP_CHARS)).collect()
}

/// One regex input: the pattern, three ASCII texts, one that is not, and a
/// replacement.
struct RegexCase {
    pattern: String,
    ascii: Vec<String>,
    other: String,
    replacement: String,
}

fn regex_inputs(seed: u64, drawn: usize) -> Vec<RegexCase> {
    const TEXT_CHARS: [char; 15] = [
        'a', 'b', 'c', 'x', 'A', 'B', '0', '1', '_', ' ', '-', '.', '\n', 'a', 'b',
    ];
    let mut rng = SplitMix64::new(seed);
    let hostile = regex_hostile();
    let mut patterns: Vec<String> = (0..drawn)
        .map(|_| {
            if rng.one_in(3) {
                regex_soup(&mut rng)
            } else {
                regex_pattern(&mut rng, &hostile, 0)
            }
        })
        .collect();
    patterns.extend(hostile.iter().cloned());
    patterns.push(format!("{}a{}", "(".repeat(300), ")".repeat(300)));
    patterns.push(format!("{}a{}", "(?:".repeat(300), ")".repeat(300)));
    patterns
        .into_iter()
        .map(|pattern| {
            let ascii = (0..3)
                .map(|_| (0..rng.below(13)).map(|_| *rng.pick(&TEXT_CHARS)).collect())
                .collect();
            let other = rng
                .pick(&["aé中😀x", "ééé\n中文", "😀😀b", "xé", "ſK"])
                .to_string();
            let replacement = rng
                .pick(&[
                    "$0", "${1}", "$n1", "${g0}", "x", "$$", "${", "$", "é", "", "$1$2",
                ])
                .to_string();
            RegexCase {
                pattern,
                ascii,
                other,
                replacement,
            }
        })
        .collect()
}

const REGEX_CHECK: &str = r#"
import regex::{Regex}

fn used(re: Regex, t: String, r: String) -> Int {
    let n = re.find_all(t).len() + re.captures_all(t).len() + re.split(t).len()
    n + re.replace_all(t, r).len()
}

fn check(i: Int, p: String, ascii: [String], other: String, r: String) {
    match Regex::new(p) {
        Err(e) => println("${i} err ${e.at}")
        Ok(re) => {
            let mut bits = ""
            let mut n = used(re, other, r)
            for t in ascii {
                bits = bits + bit(re.is_match(t))
                n = n + used(re, t, r)
            }
            println("${i} ok ${bits} ${n}")
        }
    }
}
"#;

#[test]
fn std_regex_survives_its_fuzz_inputs() {
    let mut failures = Vec::new();
    for (seed, drawn) in runs("regex", 3, REGEX_DRAWN) {
        let started = Instant::now();
        let cases = regex_inputs(seed, drawn);
        let calls: Vec<String> = cases
            .iter()
            .enumerate()
            .map(|(i, c)| {
                let ascii: Vec<String> = c.ascii.iter().map(|t| nova_string(t)).collect();
                format!(
                    "check({i}, {}, [{}], {}, {})",
                    nova_string(&c.pattern),
                    ascii.join(", "),
                    nova_string(&c.other),
                    nova_string(&c.replacement)
                )
            })
            .collect();
        let source = program(&[REGEX_CHECK], &calls, false, "", "", "");
        let input = |i: usize| cases[i].pattern.as_bytes().to_vec();
        let verdicts = match run_program("regex", seed, &source, &input, cases.len()) {
            Ok((verdicts, _)) => verdicts,
            Err(e) => {
                failures.push(e);
                continue;
            }
        };
        let (mut compiled, mut too_big) = (0, 0);
        for (i, (case, verdict)) in cases.iter().zip(&verdicts).enumerate() {
            let fail = |what: String| failure("regex", seed, i, &what, case.pattern.as_bytes());
            if let Some(at) = verdict.strip_prefix("err ") {
                let chars = case.pattern.chars().count();
                if !matches!(at.parse::<usize>(), Ok(at) if at <= chars) {
                    failures.push(fail(format!(
                        "err at {at}: not within its {chars} characters"
                    )));
                }
                continue;
            }
            compiled += 1;
            let bits = verdict.split(' ').nth(1).unwrap_or("");
            match regex::RegexBuilder::new(&case.pattern)
                .nest_limit(1_000)
                .build()
            {
                Ok(re) => {
                    let want: String = case
                        .ascii
                        .iter()
                        .map(|t| if re.is_match(t) { '1' } else { '0' })
                        .collect();
                    if bits != want {
                        failures.push(fail(format!(
                            "is_match on {:?}: Nova {bits}, the regex crate {want}",
                            case.ascii
                        )));
                    }
                }
                Err(regex::Error::CompiledTooBig(_)) => too_big += 1,
                Err(e) => failures.push(fail(format!(
                    "Nova accepts a pattern the regex crate refuses: {e}"
                ))),
            }
        }
        println!(
            "fuzz regex seed {seed:#x}: {} patterns, compiled {} ({too_big} too big for the crate to compare), {:.2} s",
            cases.len(),
            share(compiled, cases.len()),
            started.elapsed().as_secs_f64()
        );
    }
    report("regex", &failures);
}

// ---------------------------------------------------------------------------
// 4. std/http's request heads.
// ---------------------------------------------------------------------------

/// A head's first part, as `httparse` reads it: empty lines before the
/// first line skipped, then lines to the first empty one (a CR before each
/// LF optional). Its byte length through that empty line, or the whole
/// input's if there is none, and its header lines, each name and value.
fn head_of(b: &[u8]) -> (usize, Vec<(String, String)>) {
    let mut lines = Vec::new();
    let mut start = 0;
    let mut first = true;
    while let Some(nl) = b[start..].iter().position(|&c| c == b'\n') {
        let line = &b[start..start + nl];
        let line = line.strip_suffix(b"\r").unwrap_or(line);
        start += nl + 1;
        if line.is_empty() {
            if first {
                continue;
            }
            return (start, lines);
        }
        if !first {
            let text = String::from_utf8_lossy(line);
            let (name, value) = text.split_once(':').unwrap_or((&text, ""));
            lines.push((
                name.to_ascii_lowercase(),
                value.trim_matches([' ', '\t']).to_string(),
            ));
        }
        first = false;
    }
    (b.len(), lines)
}

/// Whether `headers` hold two `Content-Length`s that differ.
fn two_lengths(headers: &[(String, String)]) -> bool {
    let mut lengths = headers
        .iter()
        .filter(|(n, _)| n == "content-length")
        .map(|(_, v)| v);
    match lengths.next() {
        Some(first) => lengths.any(|v| v != first),
        None => false,
    }
}

/// Bytes the request and response heads are edited and made of: the
/// protocol's atoms (spec §3.7 items 4 and 5).
fn http_atoms(response: bool) -> Vec<Vec<u8>> {
    let mut atoms: Vec<Vec<u8>> = [
        &b"\r"[..],
        b"\n",
        b"\r\n",
        b"\t",
        b"\0",
        &[0x80u8],
        &[0xffu8],
        b"%zz",
        b" ",
        b":",
        b"/",
        b"Content-Length: -1\r\n",
        b"Content-Length: 1234567890123456789012345\r\n",
        b"Content-Length: 5\r\n",
        b"Content-Length: 6\r\n",
        b"content-length: 0\r\n",
        b"Transfer-Encoding: chunked\r\n",
        b"Host: a\r\n",
        b"\r\n\r\n",
        b"x-a: b\r\n",
        b" folded\r\n",
        b"HTTP/1.1",
        b"HTTP/1.0",
    ]
    .iter()
    .map(|a| a.to_vec())
    .collect();
    let mut long = b"X-Long: ".to_vec();
    long.extend(std::iter::repeat(b'v').take(9_000));
    long.extend(b"\r\n");
    atoms.push(long);
    if response {
        for a in [
            &b"HTTP/1.1 200 OK\r\n"[..],
            b"HTTP/1.1 301 Moved\r\n",
            b"HTTP/1.1 100 Continue\r\n\r\n",
            b"location: http://example.com/x\r\n",
            b"location: /elsewhere\r\n",
            b"5\r\nhello\r\n",
            b"0\r\n\r\n",
            b"zz\r\n",
            b"ffffffffffffffffff\r\n",
            b"-1\r\n",
            b"1;ext\r\n",
        ] {
            atoms.push(a.to_vec());
        }
    } else {
        for a in [
            &b"GET "[..],
            b"POST ",
            b"GET / HTTP/1.1\r\n",
            b"?q=1",
            b"#f",
        ] {
            atoms.push(a.to_vec());
        }
    }
    atoms
}

/// `b`, edited one to four times: an atom inserted, bytes deleted, a byte
/// replaced, or a run doubled.
fn bytes_mutate(rng: &mut SplitMix64, b: &[u8], atoms: &[Vec<u8>]) -> Vec<u8> {
    let mut b = b.to_vec();
    for _ in 0..1 + rng.below(4) {
        let at = rng.below(b.len() + 1);
        match rng.below(4) {
            0 => {
                let atom = rng.pick(atoms).clone();
                b.splice(at..at, atom);
            }
            1 => {
                let end = (at + 1 + rng.below(6)).min(b.len());
                b.drain(at..end);
            }
            2 if at < b.len() => b[at] = *rng.pick(b"\r\n\t\0 :/;%\x80\xff0aZ"),
            _ => {
                let end = (at + 1 + rng.below(16)).min(b.len());
                let run = b[at..end].to_vec();
                b.splice(at..at, run);
            }
        }
    }
    b
}

/// A head of `n` headers after `first`, `last` the final one if any.
fn with_headers(first: &str, n: usize, last: &str) -> Vec<u8> {
    let mut s = String::from(first);
    for i in 0..n {
        let _ = write!(s, "x-h{i}: v\r\n");
    }
    s.push_str(last);
    s.push_str("\r\n");
    s.into_bytes()
}

/// A head of exactly `n` bytes: `first`, a header padded to fit, `last`.
fn sized_head(first: &str, n: usize, last: &str) -> Vec<u8> {
    let fixed = first.len() + "x-pad: \r\n".len() + last.len() + 2;
    let mut s = format!("{first}x-pad: {}\r\n{last}\r\n", "a".repeat(n - fixed));
    assert_eq!(s.len(), n);
    s.shrink_to_fit();
    s.into_bytes()
}

fn request_inputs(seed: u64, drawn: usize) -> Vec<Vec<u8>> {
    let mut rng = SplitMix64::new(seed);
    let atoms = http_atoms(false);
    let seeds: Vec<&[u8]> = vec![
        b"GET / HTTP/1.1\r\nHost: a\r\n\r\n",
        b"POST /submit?x=1 HTTP/1.1\r\nHost: shop\r\nContent-Length: 5\r\nContent-Type: text/plain\r\n\r\nhello",
        b"PUT /a%20b HTTP/1.0\r\nTransfer-Encoding: chunked\r\nX-Long: vvv\r\n\r\n",
        b"GET /x HTTP/1.1\nHost: lf\n\n",
        b"DELETE /items/7 HTTP/1.1\r\nHost: h\r\nCookie: a=b; c=d\r\nAccept: */*\r\n\r\n",
        b"\r\nGET /after-blank HTTP/1.1\r\nHost: a\r\n\r\n",
    ];
    let mut inputs: Vec<Vec<u8>> = Vec::new();
    for _ in 0..drawn / 2 {
        let from = *rng.pick(&seeds);
        inputs.push(bytes_mutate(&mut rng, from, &atoms));
    }
    for _ in 0..drawn - drawn / 2 {
        let mut b = b"GET / HTTP/1.1\r\n".to_vec();
        for _ in 0..rng.below(12) {
            b.extend(rng.pick(&atoms));
        }
        if !rng.one_in(4) {
            b.extend(b"\r\n");
        }
        inputs.push(b);
    }
    for n in [99, 100, 101, 1_000] {
        inputs.push(with_headers("GET / HTTP/1.1\r\n", n, ""));
    }
    for n in [8_191, 8_192, 8_193] {
        inputs.push(sized_head("GET / HTTP/1.1\r\n", n, "Host: a\r\n"));
    }
    inputs.push(b"POST / HTTP/1.1\r\nContent-Length: 1\r\nContent-Length: 2\r\n\r\nab".to_vec());
    inputs.push(b"POST / HTTP/1.1\r\nContent-Length: 2\r\ncontent-length: 2\r\n\r\nab".to_vec());
    inputs.extend(seeds.iter().map(|s| s.to_vec()));
    inputs
}

const REQUEST_CHECK: &str = r#"
fn verdict(r: Result<Option<Request>, HttpError>) -> String {
    match r {
        Ok(Some(_)) => "some"
        Ok(None) => "none"
        Err(e) => kind_name(e.kind)
    }
}

fn check(i: Int, b: Bytes) {
    let strict = Limits { max_head_bytes: 1024, max_header_count: 100, max_body_bytes: 1048576 }
    let wide = verdict(parse_request_head(b, Limits::default()))
    println("${i} ${wide} ${verdict(parse_request_head(b, strict))}")
}
"#;

#[test]
fn std_http_parses_its_fuzz_request_heads() {
    let mut failures = Vec::new();
    for (seed, drawn) in runs("request", 4, REQUEST_DRAWN) {
        let started = Instant::now();
        let inputs = request_inputs(seed, drawn);
        let calls: Vec<String> = inputs
            .iter()
            .enumerate()
            .map(|(i, b)| format!("check({i}, {})", nova_bytes(b)))
            .collect();
        let source = program(&[KIND_NAMES, REQUEST_CHECK], &calls, false, "", "", "");
        let input = |i: usize| inputs[i].clone();
        let verdicts = match run_program("request", seed, &source, &input, inputs.len()) {
            Ok((verdicts, _)) => verdicts,
            Err(e) => {
                failures.push(e);
                continue;
            }
        };
        let mut accepted = 0;
        for (i, (b, verdict)) in inputs.iter().zip(&verdicts).enumerate() {
            let fail = |what: String| failure("request", seed, i, &what, b);
            let (wide, strict) = verdict.split_once(' ').unwrap_or((verdict, ""));
            let (_, headers) = head_of(b);
            accepted += usize::from(wide == "some");
            if wide == "some" && b.len() > 8_192 {
                failures.push(fail(format!("accepted at {} bytes, over 8,192", b.len())));
            }
            if wide == "some" && headers.len() > 100 {
                failures.push(fail(format!(
                    "accepted with {} headers, over 100",
                    headers.len()
                )));
            }
            if wide == "some" && two_lengths(&headers) {
                failures.push(fail(String::from(
                    "accepted with two different Content-Lengths",
                )));
            }
            if strict == "some" && (wide != "some" || b.len() > 1_024) {
                failures.push(fail(format!(
                    "the stricter limits accept {} bytes the default gives {wide}",
                    b.len()
                )));
            }
        }
        println!(
            "fuzz request seed {seed:#x}: {} heads, accepted {}, {:.2} s",
            inputs.len(),
            share(accepted, inputs.len()),
            started.elapsed().as_secs_f64()
        );
    }
    report("request", &failures);
}

// ---------------------------------------------------------------------------
// 5. The client's response heads, over loopback.
// ---------------------------------------------------------------------------

/// One response the server writes: its bytes, the verdict it must get when
/// it is a seed as written, and whether its body is cut short.
struct ResponseCase {
    wire: Vec<u8>,
    exact: Option<&'static str>,
    cut: bool,
}

fn response_inputs(seed: u64, drawn: usize) -> Vec<ResponseCase> {
    let mut rng = SplitMix64::new(seed);
    let atoms = http_atoms(true);
    let seeds: [(&'static [u8], &'static str); 7] = [
        (b"HTTP/1.1 200 OK\r\ncontent-length: 5\r\n\r\nhello", "ok 200 5"),
        (
            b"HTTP/1.1 200 OK\r\ntransfer-encoding: chunked\r\n\r\n4\r\nWiki\r\n5\r\npedia\r\n0\r\n\r\n",
            "ok 200 9",
        ),
        (b"HTTP/1.1 200 OK\r\ncontent-type: text/plain\r\n\r\nall of it", "ok 200 9"),
        (b"HTTP/1.1 204 No Content\r\ncontent-length: 5\r\n\r\nhello", "ok 204 0"),
        (b"HTTP/1.1 304 Not Modified\r\ncontent-length: 5\r\n\r\nhello", "ok 304 0"),
        (
            b"HTTP/1.1 301 Moved Permanently\r\nlocation: http://example.com/next\r\ncontent-length: 0\r\n\r\n",
            "ok 301 0",
        ),
        (b"HTTP/1.1 302 Found\r\nlocation: /elsewhere\r\ncontent-length: 0\r\n\r\n", "ok 302 0"),
    ];
    let case =
        |wire: Vec<u8>, exact: Option<&'static str>, cut: bool| ResponseCase { wire, exact, cut };
    let mut inputs = Vec::new();
    for _ in 0..drawn / 2 {
        let (from, _) = *rng.pick(&seeds);
        inputs.push(case(bytes_mutate(&mut rng, from, &atoms), None, false));
    }
    for _ in 0..drawn - drawn / 2 {
        let mut b = Vec::new();
        for _ in 0..1 + rng.below(10) {
            b.extend(rng.pick(&atoms));
        }
        inputs.push(case(b, None, false));
    }
    for n in [99, 100, 101, 1_000] {
        inputs.push(case(
            with_headers("HTTP/1.1 200 OK\r\n", n - 1, "content-length: 0\r\n"),
            None,
            false,
        ));
    }
    for n in [65_535, 65_536, 65_537] {
        inputs.push(case(
            sized_head("HTTP/1.1 200 OK\r\n", n, "content-length: 0\r\n"),
            None,
            false,
        ));
    }
    for bad in [
        &b"HTTP/1.1 2000 OK\r\ncontent-length: 0\r\n\r\n"[..],
        b"HTTP/1.1 20 OK\r\ncontent-length: 0\r\n\r\n",
        b"HTTP/1.1 abc OK\r\ncontent-length: 0\r\n\r\n",
        b"HTTP/2 200 OK\r\ncontent-length: 0\r\n\r\n",
        b"HTTP/1.1 200\r\ncontent-length: 0\r\n\r\n",
        b"HTTP/1.1 200 OK\ncontent-length: 2\n\nhi",
        b"HTTP/1.1 200 OK\r\nx-a: b\r\n  c\r\ncontent-length: 0\r\n\r\n",
        b"HTTP/1.1 200 OK\r\ntransfer-encoding: chunked\r\n\r\nzz\r\nab\r\n0\r\n\r\n",
        b"HTTP/1.1 200 OK\r\ntransfer-encoding: chunked\r\n\r\n-1\r\nab\r\n0\r\n\r\n",
        b"HTTP/1.1 200 OK\r\ntransfer-encoding: chunked\r\n\r\nffffffffffffffffff\r\nab\r\n0\r\n\r\n",
    ] {
        inputs.push(case(bad.to_vec(), None, false));
    }
    inputs.push(case(
        b"HTTP/1.1 200 OK\r\ncontent-length: 10\r\n\r\nabcd".to_vec(),
        None,
        true,
    ));
    inputs.push(case(
        b"HTTP/1.1 200 OK\r\ntransfer-encoding: chunked\r\n\r\n5\r\nab".to_vec(),
        None,
        true,
    ));
    inputs.extend(
        seeds
            .iter()
            .map(|&(wire, exact)| case(wire.to_vec(), Some(exact), false)),
    );
    inputs
}

const RESPONSE_PARTS: &str = r#"
fn index_of(path: String) -> Int {
    let mut n = 0
    let cs = path.chars()
    let mut k = 1
    if cs.len() < 2 || cs[0] != '/' { return -1 }
    while k < cs.len() {
        let d = cs[k].to_int() - 48
        if d < 0 || d > 9 { return -1 }
        n = n * 10 + d
        k = k + 1
    }
    n
}

async fn answer(conn: TcpStream, wire: Vec<Bytes>, mut log: Vec<Int>) {
    log.push(1)
    match read_request(conn, Limits::default()).await {
        Ok(req) => {
            let k = index_of(req.path)
            let none = bytes_from_string("HTTP/1.1 404 Not Found\r\ncontent-length: 0\r\n\r\n")
            let out = if k >= 0 && k < wire.len() { wire.get(k).unwrap_or(none) } else { none }
            written(conn, out).await
        }
        Err(_) => {}
    }
    let _ = conn.close().await
}

async fn serve(l: TcpListener, wire: Vec<Bytes>, log: Vec<Int>) {
    let mut open = true
    while open {
        match l.accept().await {
            Ok(conn) => { let _ = spawn(answer(conn, wire, log)) }
            Err(_) => open = false
        }
    }
}

async fn fetched(i: Int, port: Int) {
    let started = Instant::now()
    let url = "http://127.0.0.1:${port}/${i}"
    let r = ClientRequest::new(Get, url).timeout_ms(2000).max_redirects(0).max_body_bytes(65536).send().await
    let ms = started.elapsed().as_millis()
    match r {
        Ok(resp) => println("${i} ${ms} ok ${resp.status} ${resp.body.len()}")
        Err(e) => println("${i} ${ms} err ${kind_name(e.kind)}")
    }
}
"#;

#[test]
fn the_client_reads_its_fuzz_response_heads() {
    let mut failures = Vec::new();
    for (seed, drawn) in runs("response", 5, RESPONSE_DRAWN) {
        let started = Instant::now();
        let cases = response_inputs(seed, drawn);
        let mut loads: Vec<String> = cases
            .iter()
            .map(|c| format!("w.push({})", nova_bytes(&c.wire)))
            .collect();
        // The loads go first, in functions of their own, before the listener.
        let mut parts = String::new();
        for (k, chunk) in loads.chunks(100).enumerate() {
            let _ = writeln!(
                parts,
                "\nfn load{k}(mut w: Vec<Bytes>) {{\n    {}\n}}",
                chunk.join("\n    ")
            );
        }
        let mut start = String::from("    let wire: Vec<Bytes> = Vec::new()\n");
        for k in 0..loads.len().div_ceil(100) {
            let _ = writeln!(start, "    load{k}(wire)");
        }
        start.push_str(
            "    let l = listener()\n    let port = port_of(l)\n    let log: Vec<Int> = Vec::new()\n    \
             let _ = spawn(serve(l, wire, log))\n    canary(port).await\n",
        );
        loads = (0..cases.len())
            .map(|i| format!("fetched({i}, port).await"))
            .collect();
        let net = NET_PARTS
            .replace("@WORDS@", CONNECT_WORDS)
            .replace("@LOOKUP@", LOOKUP_WORDS);
        let source = program(
            &[KIND_NAMES, net.as_str(), RESPONSE_PARTS, parts.as_str()],
            &loads,
            true,
            &start,
            "port",
            "    println(\"connections ${log.len()}\")\n    exit(0)\n",
        );
        let input = |i: usize| cases[i].wire.clone();
        let (verdicts, other) = match run_program("response", seed, &source, &input, cases.len()) {
            Ok(run) => run,
            Err(e) => {
                failures.push(e);
                continue;
            }
        };
        let mut ok = 0;
        let mut slowest = 0;
        for (i, (c, line)) in cases.iter().zip(&verdicts).enumerate() {
            let fail = |what: String| failure("response", seed, i, &what, &c.wire);
            let (ms, verdict) = line.split_once(' ').unwrap_or(("0", line));
            slowest = slowest.max(ms.parse::<u64>().unwrap_or(u64::MAX));
            let (head, headers) = head_of(&c.wire);
            let is_ok = verdict.starts_with("ok ");
            ok += usize::from(is_ok);
            if is_ok && head > 65_536 {
                failures.push(fail(format!(
                    "{verdict} with a head of {head} bytes, over 64 KiB"
                )));
            }
            if is_ok && headers.len() > 100 {
                failures.push(fail(format!(
                    "{verdict} with {} headers, over 100",
                    headers.len()
                )));
            }
            if is_ok && c.cut {
                failures.push(fail(format!("{verdict} with its body cut short")));
            }
            if let Some(exact) = c.exact {
                if verdict != exact {
                    failures.push(fail(format!("{verdict}, not {exact}")));
                }
            }
        }
        let count = format!("connections {}", cases.len());
        if !other.contains(&count) {
            failures.push(format!(
                "response, seed {seed:#x}: the server's count is not {count} (one an input, no Location followed): {other:?}"
            ));
        }
        println!(
            "fuzz response seed {seed:#x}: {} responses, ok {}, slowest {slowest} ms, {:.2} s",
            cases.len(),
            share(ok, cases.len()),
            started.elapsed().as_secs_f64()
        );
    }
    report("response", &failures);
}

// ---------------------------------------------------------------------------
// 6. The client's URLs, under the runtime's test variable.
// ---------------------------------------------------------------------------

/// The port a generated URL names the listener by: the program puts the
/// listener's own in its place.
const SENTINEL: u16 = 54_321;

/// A URL as the model reads it (6.5a spec §3.3.1, as `url_of` implements it,
/// `std/http/lib.nova`): where its scheme ends, its scheme and host
/// lowercased, its port, its target, and whether its host was bracketed.
struct ModelUrl {
    scheme_end: usize,
    scheme: String,
    host: String,
    port: u16,
    target: String,
    bracketed: bool,
}

/// The model of the URL grammar: `None` where `url_of` refuses.
fn url_model(url: &str) -> Option<ModelUrl> {
    if !url.bytes().all(|b| (33..=126).contains(&b)) {
        return None;
    }
    let scheme_end = url.find("://")?;
    let scheme = url[..scheme_end].to_ascii_lowercase();
    if scheme != "http" && scheme != "https" {
        return None;
    }
    let rest = &url[scheme_end + 3..];
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let authority = &rest[..end];
    if authority.contains('@') {
        return None;
    }
    let bracketed = authority.starts_with('[');
    let (host, port_text) = if bracketed {
        let close = authority.find(']')?;
        let after = &authority[close + 1..];
        let port = match after {
            "" => None,
            _ => Some(after.strip_prefix(':')?),
        };
        let host = &authority[1..close];
        let ok = |c: char| c.is_ascii_hexdigit() || c == ':' || c == '.';
        if host.is_empty() || !host.chars().all(ok) || !host.contains(':') {
            return None;
        }
        (host, port)
    } else {
        let (host, port) = match authority.split_once(':') {
            Some((host, port)) => (host, Some(port)),
            None => (authority, None),
        };
        let ok = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '.';
        if host.is_empty() || !host.chars().all(ok) {
            return None;
        }
        (host, port)
    };
    let port = match port_text {
        None if scheme == "https" => 443,
        None => 80,
        Some(text) => {
            let digits =
                !text.is_empty() && text.len() <= 5 && text.bytes().all(|b| b.is_ascii_digit());
            match text.parse::<u16>() {
                Ok(port) if digits && port >= 1 => port,
                _ => return None,
            }
        }
    };
    let tail = &rest[end..];
    let tail = &tail[..tail.find('#').unwrap_or(tail.len())];
    let target = if tail.starts_with('/') {
        tail.to_string()
    } else {
        format!("/{tail}")
    };
    Some(ModelUrl {
        scheme_end,
        scheme,
        host: host.to_ascii_lowercase(),
        port,
        target,
        bracketed,
    })
}

/// What the client must do with a URL, by what the model says of it, its
/// host read with its port by Rust's `SocketAddr` parser as the runtime's
/// `target_of` reads it (spec §3.7 item 6).
enum UrlKind {
    /// `InvalidUrl`, and nothing reaches the listener.
    Refused,
    /// `Resolve`: `cannot look up <host>: ` and the lookup rule's words.
    Name(String),
    /// `Connect`: `cannot connect to <addr>: ` and the connect rule's words.
    Outside(String),
    /// `http` to `127.0.0.1` on the listener's port: the listener gets the
    /// target, which it answers with. The URL's text before and after the
    /// port.
    Listener(String, String, String),
    /// Never written into the program: why.
    Dropped(&'static str),
}

fn url_kind(url: &str) -> UrlKind {
    let Some(u) = url_model(url) else {
        return UrlKind::Refused;
    };
    let shown = if u.host.contains(':') {
        format!("[{}]", u.host)
    } else {
        u.host.clone()
    };
    let addr = format!("{shown}:{}", u.port);
    match addr.parse::<SocketAddr>() {
        Ok(at) if !at.ip().is_loopback() => UrlKind::Outside(addr),
        Ok(_) if u.scheme == "http" && u.host == "127.0.0.1" && u.port == SENTINEL => {
            let before = u.scheme_end + 3 + "127.0.0.1:".len();
            let after = before + SENTINEL.to_string().len();
            UrlKind::Listener(
                url[..before].to_string(),
                url[after..].to_string(),
                u.target,
            )
        }
        Ok(_) if u.scheme == "https" => UrlKind::Dropped("https to loopback"),
        Ok(_) => UrlKind::Dropped("loopback, not the listener"),
        Err(_) if u.bracketed => UrlKind::Dropped("bracketed, not an address"),
        Err(_) if u.host == "localhost" => UrlKind::Dropped("localhost"),
        Err(_) => UrlKind::Name(u.host),
    }
}

/// URL atoms (spec §3.7 item 6).
const URL_ATOMS: [&str; 38] = [
    "://",
    ":",
    "@",
    "[",
    "]",
    "::1",
    "%",
    "?",
    "#",
    ".",
    "-",
    "/",
    "Example",
    "EXAMPLE.COM",
    "localhost",
    "LocalHost",
    " ",
    "\t",
    "\x01",
    "\x7f",
    "é",
    "0",
    "65535",
    "65536",
    "99999",
    "00080",
    "54321",
    "HTTPS",
    "https",
    "http",
    "ftp",
    "127.0.0.1",
    "192.0.2.7",
    "[2001:db8::7]",
    "x",
    "1",
    "a.b",
    "::",
];

/// `url`, edited one to three times: an atom inserted, characters deleted,
/// one replaced by an atom, one's case changed, or a run doubled.
fn url_mutate(rng: &mut SplitMix64, url: &str) -> String {
    let mut cs: Vec<char> = url.chars().collect();
    for _ in 0..1 + rng.below(3) {
        let at = rng.below(cs.len() + 1);
        match rng.below(5) {
            0 => {
                let atom: Vec<char> = rng.pick(&URL_ATOMS).chars().collect();
                cs.splice(at..at, atom);
            }
            1 => {
                let end = (at + 1 + rng.below(3)).min(cs.len());
                cs.drain(at..end);
            }
            2 if at < cs.len() => {
                let atom: Vec<char> = rng.pick(&URL_ATOMS).chars().collect();
                cs.splice(at..at + 1, atom);
            }
            3 if at < cs.len() => {
                let c = cs[at];
                cs[at] = if c.is_ascii_lowercase() {
                    c.to_ascii_uppercase()
                } else {
                    c.to_ascii_lowercase()
                };
            }
            _ => {
                let end = (at + 1 + rng.below(6)).min(cs.len());
                let run: Vec<char> = cs[at..end].to_vec();
                cs.splice(at..at, run);
            }
        }
    }
    cs.into_iter().collect()
}

fn url_inputs(seed: u64, drawn: usize) -> Vec<String> {
    let mut rng = SplitMix64::new(seed);
    let seeds = [
        format!("http://127.0.0.1:{SENTINEL}/path?q#f"),
        String::from("http://example.com/a?b"),
        String::from("http://192.0.2.7:81/"),
        String::from("http://[2001:db8::7]/"),
    ];
    let mut urls: Vec<String> = seeds.to_vec();
    // Half the mutations start from the listener's URL, so that a fair
    // share of the inputs reach it and the target is checked there too.
    for k in 0..drawn / 2 {
        let from = if k % 2 == 0 {
            seeds[0].clone()
        } else {
            rng.pick(&seeds).clone()
        };
        urls.push(url_mutate(&mut rng, &from));
    }
    for _ in 0..drawn - drawn / 2 {
        let mut s = String::new();
        if !rng.one_in(4) {
            s.push_str(rng.pick(&["http", "https", "HTTP", "HTTPS", "ftp", "", "Http"]));
            s.push_str("://");
        }
        for _ in 0..rng.below(8) {
            s.push_str(rng.pick(&URL_ATOMS));
        }
        urls.push(s);
    }
    urls
}

const URL_PARTS: &str = r#"
async fn answer(conn: TcpStream, mut log: Vec<Int>) {
    log.push(1)
    match read_request(conn, Limits::default()).await {
        Ok(req) => {
            let body = req.path
            let head = "HTTP/1.1 200 OK\r\ncontent-length: ${bytes_from_string(body).len()}\r\n\r\n"
            written(conn, bytes_from_string("${head}${body}")).await
        }
        Err(_) => written(conn, bytes_from_string("HTTP/1.1 400 Bad\r\ncontent-length: 0\r\n\r\n")).await
    }
    let _ = conn.close().await
}

async fn serve(l: TcpListener, log: Vec<Int>) {
    let mut open = true
    while open {
        match l.accept().await {
            Ok(conn) => { let _ = spawn(answer(conn, log)) }
            Err(_) => open = false
        }
    }
}

async fn sent(i: Int, url: String) {
    let started = Instant::now()
    let r = ClientRequest::new(Get, url).timeout_ms(2000).max_redirects(0).send().await
    let ms = started.elapsed().as_millis()
    match r {
        Ok(resp) => {
            let body = match resp.body.to_string() {
                Some(s) => s
                None => "(not UTF-8)"
            }
            println("${i} ${ms} ok ${resp.status} ${body}")
        }
        Err(e) => println("${i} ${ms} ${kind_name(e.kind)} ${e.message}")
    }
}

async fn sent_here(i: Int, before: String, port: Int, after: String) {
    sent(i, "${before}${port}${after}").await
}
"#;

#[test]
fn the_client_reads_its_fuzz_urls() {
    let mut failures = Vec::new();
    for (seed, drawn) in runs("url", 6, URL_DRAWN) {
        let started = Instant::now();
        let mut kinds = [0usize; 5];
        let mut dropped: std::collections::BTreeMap<&str, usize> = Default::default();
        let mut sent: Vec<(String, UrlKind)> = Vec::new();
        for url in url_inputs(seed, drawn) {
            let kind = url_kind(&url);
            let k = match &kind {
                UrlKind::Refused => 0,
                UrlKind::Name(_) => 1,
                UrlKind::Outside(_) => 2,
                UrlKind::Listener(..) => 3,
                UrlKind::Dropped(why) => {
                    *dropped.entry(why).or_default() += 1;
                    4
                }
            };
            kinds[k] += 1;
            if k != 4 {
                sent.push((url, kind));
            }
        }
        let calls: Vec<String> = sent
            .iter()
            .enumerate()
            .map(|(i, (url, kind))| match kind {
                UrlKind::Listener(before, after, _) => {
                    format!(
                        "sent_here({i}, {}, port, {}).await",
                        nova_string(before),
                        nova_string(after)
                    )
                }
                _ => format!("sent({i}, {}).await", nova_string(url)),
            })
            .collect();
        let start = "    let l = listener()\n    let port = port_of(l)\n    let log: Vec<Int> = Vec::new()\n    \
                     let _ = spawn(serve(l, log))\n    canary(port).await\n";
        let net = NET_PARTS
            .replace("@WORDS@", CONNECT_WORDS)
            .replace("@LOOKUP@", LOOKUP_WORDS);
        let source = program(
            &[KIND_NAMES, net.as_str(), URL_PARTS],
            &calls,
            true,
            start,
            "port",
            "    println(\"connections ${log.len()}\")\n    exit(0)\n",
        );
        let input = |i: usize| sent[i].0.as_bytes().to_vec();
        let (verdicts, other) = match run_program("url", seed, &source, &input, sent.len()) {
            Ok(run) => run,
            Err(e) => {
                failures.push(e);
                continue;
            }
        };
        let mut slowest_refused = 0;
        for (i, ((url, kind), line)) in sent.iter().zip(&verdicts).enumerate() {
            let fail = |what: String| failure("url", seed, i, &what, url.as_bytes());
            let (ms, verdict) = line.split_once(' ').unwrap_or(("0", line));
            let ms = ms.parse::<u64>().unwrap_or(u64::MAX);
            let want = match kind {
                UrlKind::Refused => {
                    if !verdict.starts_with("InvalidUrl ") {
                        failures.push(fail(format!("{verdict}, where the model refuses it")));
                    }
                    continue;
                }
                UrlKind::Name(host) => format!("Resolve cannot look up {host}: {LOOKUP_WORDS}"),
                UrlKind::Outside(addr) => {
                    format!("Connect cannot connect to {addr}: {CONNECT_WORDS}")
                }
                UrlKind::Listener(_, _, target) => format!("ok 200 {target}"),
                UrlKind::Dropped(_) => unreachable!("dropped URLs are not sent"),
            };
            if verdict != want {
                failures.push(fail(format!("{verdict}, where the model says {want}")));
            }
            if matches!(kind, UrlKind::Name(_) | UrlKind::Outside(_)) {
                slowest_refused = slowest_refused.max(ms);
                if ms >= 1_000 {
                    failures.push(fail(format!("refused after {ms} ms, not at once")));
                }
            }
        }
        let count = format!("connections {}", kinds[3]);
        if !other.contains(&count) {
            failures.push(format!(
                "url, seed {seed:#x}: the listener's count is not {count}, the model's: {other:?}"
            ));
        }
        let total = kinds.iter().sum::<usize>();
        println!(
            "fuzz url seed {seed:#x}: {total} URLs: refused {}, names {}, outside loopback {}, \
             the listener {}, dropped {} {dropped:?}; a name or an address outside loopback refused in {slowest_refused} ms at most; {:.2} s",
            share(kinds[0], total),
            share(kinds[1], total),
            share(kinds[2], total),
            share(kinds[3], total),
            share(kinds[4], total),
            started.elapsed().as_secs_f64()
        );
    }
    report("url", &failures);
}
